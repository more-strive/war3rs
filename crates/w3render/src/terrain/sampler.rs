//! 烘焙采样器：世界坐标 → 基色/高度/水面采样值。
//!
//! 两个采样器一个关注点：
//! - 程序配色（[`Sampler`]）：高度/水面双线性 + 地表类型众数去噪 +
//!   有限差分坡度光照；
//! - 真贴图（[`ArtSampler`]）：单地块硬取 + 跨类型四角混合。
//!
//! 仅供 [`super::bake_inner`] 消费（`pub(super)` 面），行为契约见各条目注释。

use w3formats::w3e::{Terrain, TILE_SIZE};

use crate::color::{tile_color, Rgba};
use crate::terrain_art::VARIATIONS;

/// 高度分位拉伸：返回 (p1, p99)，保证 `hi > lo`。
///
/// 1024 桶直方图足够——底图本身才 1024 px 宽，更细的分桶没有像素去表达。
pub(super) fn stretched_range(t: &Terrain) -> (f32, f32) {
    const BUCKETS: usize = 1024;
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for c in &t.cells {
        let z = c.z_world();
        lo = lo.min(z);
        hi = hi.max(z);
    }
    // 全平地图（或数据里混进 NaN）：给个非零区间，后面除法才不会变 NaN
    if hi
        .partial_cmp(&lo)
        .is_none_or(|o| o != std::cmp::Ordering::Greater)
    {
        return (lo, lo + 1.0);
    }
    let span = hi - lo;
    let mut hist = vec![0u32; BUCKETS];
    for c in &t.cells {
        let b = (((c.z_world() - lo) / span) * (BUCKETS - 1) as f32) as usize;
        hist[b.min(BUCKETS - 1)] += 1;
    }
    let total = t.cells.len() as u32;
    let pick = |q: f32| -> f32 {
        let target = ((total as f32 * q) as u32).max(1);
        let mut acc = 0u32;
        for (i, n) in hist.iter().enumerate() {
            acc += n;
            if acc >= target {
                return lo + span * i as f32 / (BUCKETS - 1) as f32;
            }
        }
        hi
    };
    let (p1, p99) = (pick(0.01), pick(0.99));
    // 分位区间仍然窄得离谱（>95% 的地面在同一高度）：这就是张平图，
    // 拉伸只会把量化噪声放大成色块，老实回退到全量程。
    if p99 - p1 < span * 0.05 {
        (lo, hi)
    } else {
        (p1, p99)
    }
}

/// 地表类型去噪：对 tilepoint 网格做 3×3 众数滤波。
///
/// 原始 `ground_texture` 是 **tilepoint 级**（DotA 是 129×129，即每 8 px 一格），
/// 作者刷地表时会在交界处留下大量孤立点。直接上色就是满屏 8 px 的彩色雪花——
/// 真实客户端靠纹理变体和过渡贴图把这些糊掉了，我们没有那层，只能先滤。
///
/// 众数滤波只吃孤立点、保留成片区域：一条 1 格宽的小径会被抹掉，
/// 这是已知取舍——宁可少一条小径，也不要整张图看着像电视雪花。
///
/// **只为程序配色路径服务**：真贴图路径（[`ArtSampler`]）不做这个滤波，
/// 用原始 tilepoint 类型——平色+硬切的图上孤立类型点是雪花，必须滤；
/// 而类型噪声经四角混合自然糊成软斑，变体噪声本来就是材质多样性
/// （真客户端也这样），滤了反而假。
fn smooth_tiles(t: &Terrain) -> Vec<u8> {
    let (w, h) = (t.width, t.height);
    let mut out = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            // 索引只有低 4 位（0..=15），16 个桶足够
            let mut counts = [0u8; 16];
            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    let nx = (x as i32 + dx).clamp(0, w as i32 - 1) as usize;
                    let ny = (y as i32 + dy).clamp(0, h as i32 - 1) as usize;
                    counts[t.cell(nx, ny).ground_texture() as usize & 0x0F] += 1;
                }
            }
            let center = t.cell(x, y).ground_texture() & 0x0F;
            let mut best = center;
            let mut best_n = 0u8;
            for (idx, n) in counts.iter().enumerate() {
                // 严格大于：平票时保留中心原值，避免整片区域被邻居带偏
                if *n > best_n {
                    best_n = *n;
                    best = idx as u8;
                }
            }
            out[y * w + x] = best;
        }
    }
    out
}

/// 双线性采样器：缓存高度范围，避免逐像素重复统计
pub(super) struct Sampler<'a> {
    t: &'a Terrain,
    z_min: f32,
    z_max: f32,
    /// 去噪后的地表类型（与 `t.cells` 同形）
    tiles: Vec<u8>,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Sample {
    /// 归一化高度 0..=1
    pub(super) h01: f32,
    /// 水占比 0..=1（双线性，岸边是渐变的）
    pub(super) water: f32,
    /// 水深（世界单位，无水为 0）
    pub(super) depth: f32,
    /// 荒芜占比（仅用于轻微调色）
    pub(super) blight: f32,
    /// 地表类型索引（**最近邻**，不插值：纹理类型是分类量，
    /// 在两个类型之间插值只会得到不存在的第三种地表）
    pub(super) tile: u8,
}

impl<'a> Sampler<'a> {
    pub(super) fn new(t: &'a Terrain) -> Self {
        // 用 1%/99% 分位而不是 min/max：真实地图（DotA）的高度直方图有长尾，
        // 极少数尖峰会把线性映射压成一条窄带，整张图就成了一块单色。
        // 分位数拉伸让"大多数地面"落到满量程，代价是极端高度被 clamp——
        // 对俯视图来说这是赚的：没人靠 0.5% 的山尖辨认地形。
        let (lo, hi) = stretched_range(t);
        Self {
            t,
            z_min: lo,
            z_max: hi,
            tiles: smooth_tiles(t),
        }
    }

    /// 世界坐标 → tilepoint 网格浮点坐标（0 在西南角）
    fn grid_of(&self, w: [f32; 2]) -> (f32, f32) {
        (
            (w[0] - self.t.offset_left) / TILE_SIZE,
            (w[1] - self.t.offset_bottom) / TILE_SIZE,
        )
    }

    pub(super) fn sample(&self, w: [f32; 2]) -> Sample {
        let (gx, gy) = self.grid_of(w);
        let max_x = (self.t.width - 2) as f32;
        let max_y = (self.t.height - 2) as f32;
        let gx = gx.clamp(0.0, max_x);
        let gy = gy.clamp(0.0, max_y);
        let (x0, y0) = (gx.floor() as usize, gy.floor() as usize);
        let (fx, fy) = (gx - x0 as f32, gy - y0 as f32);

        let c00 = self.t.cell(x0, y0);
        let c10 = self.t.cell(x0 + 1, y0);
        let c01 = self.t.cell(x0, y0 + 1);
        let c11 = self.t.cell(x0 + 1, y0 + 1);

        let w00 = (1.0 - fx) * (1.0 - fy);
        let w10 = fx * (1.0 - fy);
        let w01 = (1.0 - fx) * fy;
        let w11 = fx * fy;

        let z = self.t.z_world_at(x0, y0) * w00
            + self.t.z_world_at(x0 + 1, y0) * w10
            + self.t.z_world_at(x0, y0 + 1) * w01
            + self.t.z_world_at(x0 + 1, y0 + 1) * w11;

        let water = c00.is_water() as u8 as f32 * w00
            + c10.is_water() as u8 as f32 * w10
            + c01.is_water() as u8 as f32 * w01
            + c11.is_water() as u8 as f32 * w11;

        // 无水格子的 water_z 是垃圾值，只在有水时参与，避免岸边出现假深水
        let depth = if water > 0.01 {
            let wz = c00.water_z_world() * w00
                + c10.water_z_world() * w10
                + c01.water_z_world() * w01
                + c11.water_z_world() * w11;
            (wz - z).max(0.0)
        } else {
            0.0
        };

        let bl = |c: &w3formats::w3e::TilePoint| c.is_blight() as u8 as f32;
        let blight = bl(c00) * w00 + bl(c10) * w10 + bl(c01) * w01 + bl(c11) * w11;

        Sample {
            h01: (z - self.z_min) / (self.z_max - self.z_min),
            water,
            depth,
            blight,
            // 取像素所在格的地表类型（x0,y0 就是它）；用去噪后的表
            tile: self.tiles[y0 * self.t.width + x0],
        }
    }

    /// 光照系数：光从西北高处打来，朝光的坡面提亮、背光的压暗。
    /// 用有限差分求坡度，不引入三角函数——**斜率已经足够表达立体感**，
    /// 而 sin/cos 在这个 crate 的邻居们那里是明令禁止的。
    pub(super) fn shade(&self, w: [f32; 2]) -> f32 {
        const D: f32 = TILE_SIZE * 0.5;
        let here = self.sample(w).h01;
        let east = self.sample([w[0] + D, w[1]]).h01;
        let north = self.sample([w[0], w[1] + D]).h01;
        let dzdx = east - here;
        let dzdy = north - here;
        // 系数是调出来的：地图高差只有十几个世界单位，
        // 归一化后一格的落差约 0.01~0.05，不放大看不出坡
        let k = 1.0 - (dzdx + dzdy) * 26.0;
        k.clamp(0.62, 1.45)
    }
}

/// 真贴图采样器：单地块硬取 + 跨类型四角混合。
///
/// 引擎的地表过渡靠预烘混合贴图（12/3/6 点钟旋转那套），复刻成本高；
/// 这里用**像素级双线性**逼近：像素落在四个 tilepoint 之间，每个角各持
/// 自己的地表类型，按角权重把各类型的变体块颜色混起来，得到 ~1 地块宽
/// 的软过渡（引擎约半地块，观感等价）。三条纪律：
///
/// - **同类型不混**：变体块之间的硬切换是材质本性（同一张泥地换块泥地），
///   混了反而把纹理糊成重影；混合只发生在类型不同的角之间
/// - **跨悬崖层不混**：崖壁是立面，混了会把草地抹上崖顶；坡道（RAMP）
///   是斜坡连接两层，必须放开
/// - **缺图类型回退程序色相**：参与混合的角若缺贴图，用 `tile_color`
///   顶上——美术缺席只降级不阻断（与单地块路径同一纪律）
pub(super) struct ArtSampler<'a> {
    t: &'a Terrain,
    /// (地表索引 × 32 变体) → ppt×ppt 块
    a: &'a [Option<Vec<u8>>],
    ppt: usize,
}

impl<'a> ArtSampler<'a> {
    pub(super) fn new(t: &'a Terrain, atlas: &'a [Option<Vec<u8>>], ppt: usize) -> Self {
        Self { t, a: atlas, ppt }
    }

    /// 像素基色；`None` = 该处完全无图可用，调用方走程序配色
    pub(super) fn base_color(&self, p: [f32; 2]) -> Option<Rgba> {
        let t = self.t;
        let fx = (p[0] - t.offset_left) / TILE_SIZE;
        let fy = (p[1] - t.offset_bottom) / TILE_SIZE;
        let x0 = (fx.floor() as i64).clamp(0, t.tile_width() as i64 - 1) as usize;
        let y0 = (fy.floor() as i64).clamp(0, t.tile_height() as i64 - 1) as usize;
        let u = fx - x0 as f32;
        let v = fy - y0 as f32; // 0 = 南缘

        let cs = [
            t.cell(x0, y0),
            t.cell(x0 + 1, y0),
            t.cell(x0, y0 + 1),
            t.cell(x0 + 1, y0 + 1),
        ];
        let ws = [(1.0 - u) * (1.0 - v), u * (1.0 - v), (1.0 - u) * v, u * v];

        // 崖壁闸门：层高有跳变且无坡道 → 硬边（崖壁立面不该被抹糊）
        let any_ramp = cs.iter().any(|c| c.is_ramp());
        let layered = cs
            .iter()
            .map(|c| c.layer_height())
            .fold(None::<(u8, u8)>, |acc, l| match acc {
                None => Some((l, l)),
                Some((lo, hi)) => Some((lo.min(l), hi.max(l))),
            })
            .is_some_and(|(lo, hi)| hi > lo);
        let blendable = !layered || any_ramp;

        // 按类型聚合角权重；代表角 = 该类型在扫描序（SW→SE→NW→NE）中的
        // 第一个角。SW 先扫，故西南角自己的类型总由西南角代表——与
        // "地块整块显示西南角的变体"这条实测约定对齐（确定性）
        let mut types: [(usize, &w3formats::w3e::TilePoint, f32); 4] = [
            (0, cs[0], 0.0),
            (0, cs[1], 0.0),
            (0, cs[2], 0.0),
            (0, cs[3], 0.0),
        ];
        let mut n_types = 0usize;
        for (c, w) in cs.iter().zip(ws) {
            let key = c.ground_texture() as usize;
            match types[..n_types].iter().position(|(k, _, _)| *k == key) {
                Some(i) => types[i].2 += w,
                None => {
                    types[n_types] = (key, c, w);
                    n_types += 1;
                }
            }
        }

        // 单类型（或崖壁闸门落下）→ 硬取代表角；多类型 → 按权重混
        let mix = blendable && n_types > 1;
        let mut acc = [0f32; 3];
        let mut acc_w = 0f32;
        for (key, corner, w) in types[..n_types].iter().copied() {
            if mix && w < 1.0 / 256.0 {
                continue; // 尾重贡献不足一个色阶，省一次查表
            }
            match self.block(key, corner.ground_variation(), u, v) {
                Some(c) => {
                    acc[0] += w * c.r as f32;
                    acc[1] += w * c.g as f32;
                    acc[2] += w * c.b as f32;
                    acc_w += w;
                }
                None if mix => {
                    // 混合路径缺图：程序色相顶上（保持过渡连续，不让缺口变成硬缝）
                    let c = tile_color(key as u8);
                    acc[0] += w * c.r as f32;
                    acc[1] += w * c.g as f32;
                    acc[2] += w * c.b as f32;
                    acc_w += w;
                }
                // 硬取路径缺图：整像素让位程序配色（与单地块时代行为逐像素一致）
                None => return None,
            }
            if !mix {
                break; // 硬取只需代表角（第一个 = 权重聚到 SW 的那个）
            }
        }
        if acc_w == 0.0 {
            return None;
        }
        let c = [acc[0] / acc_w, acc[1] / acc_w, acc[2] / acc_w];
        Some(Rgba::rgb(
            c[0].round().clamp(0.0, 255.0) as u8,
            c[1].round().clamp(0.0, 255.0) as u8,
            c[2].round().clamp(0.0, 255.0) as u8,
        ))
    }

    /// 变体块内取色：`u` 从西向东、块行 0 在北（与图像行向一致，`v` 用 1−南缘分数）
    fn block(&self, key: usize, variation: u8, u: f32, v: f32) -> Option<Rgba> {
        let m = self
            .a
            .get(key * VARIATIONS as usize + variation as usize)?
            .as_deref()?;
        let ppt = self.ppt;
        let tx = ((u * ppt as f32) as usize).min(ppt - 1);
        let ty = (((1.0 - v) * ppt as f32) as usize).min(ppt - 1);
        let i = (ty * ppt + tx) * 4;
        Some(Rgba::rgba(m[i], m[i + 1], m[i + 2], m[i + 3]))
    }
}
