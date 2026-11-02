//! 地形底图烘焙：把 w3e 的高度/水面网格压成一张 RGBA 位图。
//!
//! # 为什么不用暴雪贴图
//!
//! 真贴图在 MPQ 里是 BLP（自定义调色板 + 可选 DXT），解码头不小，而且
//! **本项目的目的是验证"服务端权威 + 客户端只见可见信息"这条链路**，
//! 不是复刻画面。一张按高度着色的底图已经足以让人看清走位、河道和坡地，
//! 还能让 `--no-default-features` 的 headless 测试直接断言像素。
//!
//! # 与 w3cli `map render` 的关系
//!
//! 那条路径要求 wpm/shd/doo/mmp 四层齐全，缺一层就报错——对离线出图合适，
//! 对**实时客户端**不行：保护图（DotA 6.83d 就是）本来就缺这些层，
//! 客户端不该因为拿不到装饰物而黑屏。本模块只读 w3e（必需段），
//! 其余层缺席时底图照出，只是少了细节。

use w3formats::w3e::{Terrain, TILE_SIZE};

use crate::camera::Bounds;
use crate::color::{ground_color, tile_color, water_color, Rgba};
use crate::terrain_art::{TileArt, VARIATIONS};

/// 烘焙参数
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BakeOptions {
    /// 每个地块边长的像素数。8 → 128×128 的地图得 1024²，约 4 MiB
    pub px_per_tile: u32,
    /// 是否叠加坡度光照（关掉可让视觉回归测试的断言更稳）
    pub shading: bool,
}

impl Default for BakeOptions {
    fn default() -> Self {
        Self {
            px_per_tile: 8,
            shading: true,
        }
    }
}

/// 烘焙结果：可直接上传为 GPU 贴图，也可直接写成 PNG
#[derive(Debug, Clone, PartialEq)]
pub struct TerrainImage {
    pub width: u32,
    pub height: u32,
    /// 行主序 RGBA，**行 0 = 地图最北**（与屏幕 y 向下一致）
    pub rgba: Vec<u8>,
    /// 这张图覆盖的世界范围，用于把世界坐标换成 UV
    pub bounds: Bounds,
}

impl TerrainImage {
    pub fn pixel(&self, x: u32, y: u32) -> Rgba {
        let i = ((y as usize * self.width as usize) + x as usize) * 4;
        Rgba::rgba(
            self.rgba[i],
            self.rgba[i + 1],
            self.rgba[i + 2],
            self.rgba[i + 3],
        )
    }

    /// 世界坐标 → 贴图 UV（0..1，v=0 在北边）。
    ///
    /// Bevy 的 sprite 默认锚点在中心，贴图需要按这个映射放到世界矩形上。
    pub fn world_to_uv(&self, w: [f32; 2]) -> [f32; 2] {
        let b = &self.bounds;
        [
            ((w[0] - b.min[0]) / b.width().max(f32::EPSILON)).clamp(0.0, 1.0),
            ((b.max[1] - w[1]) / b.height().max(f32::EPSILON)).clamp(0.0, 1.0),
        ]
    }
}

/// 高度分布诊断：`(min, p1, p99, max)`。
///
/// 底图色调取决于这四者的关系：p1..p99 才是真正被映射到调色板的区间，
/// 打出来能一眼判断"地形平"还是"归一化错了"。
pub fn height_stats(t: &Terrain) -> (f32, f32, f32, f32) {
    let (p1, p99) = stretched_range(t);
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for c in &t.cells {
        lo = lo.min(c.z_world());
        hi = hi.max(c.z_world());
    }
    (lo, p1, p99, hi)
}

/// 高度分位拉伸：返回 (p1, p99)，保证 `hi > lo`。
///
/// 1024 桶直方图足够——底图本身才 1024 px 宽，更细的分桶没有像素去表达。
fn stretched_range(t: &Terrain) -> (f32, f32) {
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
struct Sampler<'a> {
    t: &'a Terrain,
    z_min: f32,
    z_max: f32,
    /// 去噪后的地表类型（与 `t.cells` 同形）
    tiles: Vec<u8>,
}

#[derive(Debug, Clone, Copy)]
struct Sample {
    /// 归一化高度 0..=1
    h01: f32,
    /// 水占比 0..=1（双线性，岸边是渐变的）
    water: f32,
    /// 水深（世界单位，无水为 0）
    depth: f32,
    /// 荒芜占比（仅用于轻微调色）
    blight: f32,
    /// 地表类型索引（**最近邻**，不插值：纹理类型是分类量，
    /// 在两个类型之间插值只会得到不存在的第三种地表）
    tile: u8,
}

impl<'a> Sampler<'a> {
    fn new(t: &'a Terrain) -> Self {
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

    fn sample(&self, w: [f32; 2]) -> Sample {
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

        let z =
            c00.z_world() * w00 + c10.z_world() * w10 + c01.z_world() * w01 + c11.z_world() * w11;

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
    fn shade(&self, w: [f32; 2]) -> f32 {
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

/// 烘焙底图（程序配色）。`terrain` 必须是已解析的 w3e（`Map::load` 保证）。
pub fn bake(terrain: &Terrain, opts: BakeOptions) -> TerrainImage {
    bake_inner(terrain, opts, None)
}

/// 烘焙底图（真贴图版）：有图槽位直接铺暴雪地形贴图，缺图槽位回退程序配色。
///
/// 地块取其**西南角 tilepoint** 的地表索引与变体号（引擎同款约定）；
/// 后处理（荒芜调色/坡度光照/水面）与程序配色版完全一致——
/// 贴图管"长什么样"，高度与标志管"哪里高、哪里是水"
pub fn bake_with_art(terrain: &Terrain, art: &TileArt, opts: BakeOptions) -> TerrainImage {
    bake_inner(terrain, opts, Some(art))
}

fn bake_inner(terrain: &Terrain, opts: BakeOptions, art: Option<&TileArt>) -> TerrainImage {
    let ppt = opts.px_per_tile.clamp(1, 64);
    let width = (terrain.tile_width() as u32).saturating_mul(ppt).max(1);
    let height = (terrain.tile_height() as u32).saturating_mul(ppt).max(1);
    let bounds = Bounds::of_terrain(terrain);
    let s = Sampler::new(terrain);

    // 真贴图查表：(地表索引 × 32 变体) → ppt×ppt 块。None = 无图，走程序配色
    let atlas = art.map(|a| a.mini_atlas(ppt));
    let tile_cols = terrain.tile_width() as i64 - 1;
    let tile_rows = terrain.tile_height() as i64 - 1;

    // 水深归一化基准：取地图里最深处，避免用魔法数
    let mut deepest: f32 = 0.0;
    for c in &terrain.cells {
        if c.is_water() {
            deepest = deepest.max(c.water_z_world() - c.z_world());
        }
    }
    let deepest = deepest.max(0.05);

    let mut rgba = vec![0u8; width as usize * height as usize * 4];
    let (inv_w, inv_h) = (1.0 / width as f32, 1.0 / height as f32);

    for py in 0..height {
        // 图像行 0 在北 → 世界 y 从 max 递减
        let v = (py as f32 + 0.5) * inv_h;
        let wy = bounds.max[1] - v * bounds.height();
        for px in 0..width {
            let u = (px as f32 + 0.5) * inv_w;
            let wx = bounds.min[0] + u * bounds.width();
            let p = [wx, wy];

            let smp = s.sample(p);
            // 基色三档：真贴图 > （缺图时）程序配色。
            // 程序配色内部高度与类型各出一半（真实地图的平地高度几乎一致，
            // 只靠高度整张图会糊成一块单色；只用类型又会丢掉"哪里高"）
            let mut c = atlas
                .as_ref()
                .and_then(|a| {
                    // 地块坐标与块内 UV：u 从西往右；v 翻转（块顶行 = 地块北缘）
                    let fx = (p[0] - terrain.offset_left) / TILE_SIZE;
                    let fy = (p[1] - terrain.offset_bottom) / TILE_SIZE;
                    let col = (fx.floor() as i64).clamp(0, tile_cols.max(0)) as usize;
                    let row = (fy.floor() as i64).clamp(0, tile_rows.max(0)) as usize;
                    let corner = terrain.cell(col, row);
                    let m = a
                        .get(
                            corner.ground_texture() as usize * VARIATIONS as usize
                                + corner.ground_variation() as usize,
                        )
                        .and_then(|m| m.as_deref())?;
                    let tx = ((fx - col as f32) * ppt as f32) as usize % ppt as usize;
                    // 块内行 0 = 北：图像行 0 也在北，直接用块内相对行
                    let ty = (((1.0 - (fy - row as f32)) * ppt as f32) as usize) % ppt as usize;
                    let i = (ty * ppt as usize + tx) * 4;
                    Some(Rgba::rgba(m[i], m[i + 1], m[i + 2], m[i + 3]))
                })
                .unwrap_or_else(|| Rgba::lerp(ground_color(smp.h01), tile_color(smp.tile), 0.62));
            if smp.blight > 0.5 {
                // 荒芜地：往灰褐压一点，DotA 的野区靠这个区分
                c = Rgba::lerp(c, Rgba::rgb(0x6a, 0x62, 0x48), 0.35);
            }
            if opts.shading {
                c = c.shaded(s.shade(p));
            }
            if smp.water > 0.01 {
                let wc = water_color(smp.depth / deepest).shaded(if opts.shading {
                    // 水面自己也有深浅，压低一点避免和陆地抢视线
                    0.95
                } else {
                    1.0
                });
                c = Rgba::lerp(c, wc, smp.water.clamp(0.0, 1.0));
            }

            let i = ((py as usize * width as usize) + px as usize) * 4;
            rgba[i] = c.r;
            rgba[i + 1] = c.g;
            rgba[i + 2] = c.b;
            rgba[i + 3] = 255;
        }
    }

    TerrainImage {
        width,
        height,
        rgba,
        bounds,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use w3formats::w3e::TilePoint;

    /// 造一张 4×4 地块的小图：西半边平地，东半边抬高，中间一条水沟
    fn toy_terrain() -> Terrain {
        let (w, h) = (5usize, 5usize); // tilepoint = 地块 + 1
        let mut cells = Vec::with_capacity(w * h);
        for row in 0..h {
            for col in 0..w {
                let raised = col >= 2;
                let water = col == 2;
                let ground_height = if raised { 0x2400 } else { 0x2000 };
                let water_raw = if water { 0x2100 } else { 0 };
                let mut tp = TilePoint {
                    ground_height,
                    water_raw,
                    texture_flags: 0,
                    variations: 0,
                    layer_cliff: 0,
                };
                if water {
                    tp.texture_flags |= 0x40; // tp_flag::WATER
                }
                if row == 0 && col == 0 {
                    tp.texture_flags |= 0x20; // BLIGHT，验证调色分支被走到
                }
                cells.push(tp);
            }
        }
        Terrain {
            format_version: 11,
            base_tileset: b'A',
            custom_tileset: false,
            ground_tilesets: vec![*b"Adrt"],
            cliff_tilesets: vec![],
            width: w,
            height: h,
            offset_left: 0.0,
            offset_bottom: 0.0,
            cells,
        }
    }

    #[test]
    fn image_size_follows_px_per_tile() {
        let t = toy_terrain();
        let img = bake(&t, BakeOptions::default());
        assert_eq!((img.width, img.height), (32, 32)); // 4 地块 × 8
        let img4 = bake(
            &t,
            BakeOptions {
                px_per_tile: 4,
                shading: false,
            },
        );
        assert_eq!((img4.width, img4.height), (16, 16));
    }

    #[test]
    fn rgba_buffer_matches_dimensions() {
        let t = toy_terrain();
        let img = bake(&t, BakeOptions::default());
        assert_eq!(img.rgba.len(), (img.width * img.height * 4) as usize);
        // 全不透明
        assert!(img.rgba.chunks(4).all(|p| p[3] == 255));
    }

    #[test]
    fn row_zero_is_north() {
        // 高地必须在图像右侧（col 2..4），这是 x 方向；y 方向本轮不做区分，
        // 改为断言 world_to_uv 的 v 轴翻转
        let t = toy_terrain();
        let img = bake(&t, BakeOptions::default());
        let south = img.world_to_uv([0.0, t.offset_bottom]);
        let north = img.world_to_uv([0.0, t.offset_bottom + 4.0 * TILE_SIZE]);
        assert!((south[1] - 1.0).abs() < 1e-5, "南边界 v 应为 1");
        assert!(north[1].abs() < 1e-5, "北边界 v 应为 0");
    }

    #[test]
    fn raised_half_is_brighter_than_low_half() {
        let t = toy_terrain();
        let img = bake(
            &t,
            BakeOptions {
                px_per_tile: 8,
                shading: false, // 关光照，只比高度色
            },
        );
        let low = img.pixel(2, 16).r as i32;
        let high = img.pixel(30, 16).r as i32;
        assert!(high > low, "高地({high}) 应比低地({low}) 亮");
    }

    #[test]
    fn water_column_is_bluish() {
        let t = toy_terrain();
        let img = bake(&t, BakeOptions::default());
        // col 2 是水沟，像素 x ≈ 16..24
        let p = img.pixel(19, 16);
        assert!(p.b > p.g && p.b > p.r, "水应当偏蓝: {p:?}");
    }

    #[test]
    fn flat_map_does_not_produce_nan() {
        // 全部同高：归一化除零是这里最容易出的 panic/NaN 源
        let mut t = toy_terrain();
        for c in &mut t.cells {
            c.ground_height = 0x2000;
            c.water_raw = 0;
            c.texture_flags = 0;
        }
        let img = bake(&t, BakeOptions::default());
        // 整型缓冲区表达不了 NaN：它经 `as u8` 会塌成 0，表现为纯黑像素。
        // 所以这里查"没有任何像素的 RGB 全是 0"（alpha 恒为 255，不能拿它当依据）
        let black = img
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[0] == 0 && p[1] == 0 && p[2] == 0)
            .count();
        assert_eq!(black, 0, "平地不该出现纯黑像素（NaN 会塌成 0）");
        assert!(img.rgba[0] > 0, "平地底色不应为黑");
    }

    #[test]
    fn bake_is_deterministic() {
        let t = toy_terrain();
        let a = bake(&t, BakeOptions::default());
        let b = bake(&t, BakeOptions::default());
        assert_eq!(a, b);
    }

    /// 真贴图路径：有图槽位出贴图色，水面照盖，无图槽位回退程序配色
    #[test]
    fn bake_with_art_uses_texture_where_present() {
        use crate::terrain_art::TileArt;
        use w3formats::w3e::TilePoint;

        // 4×4 地块：西半干、东半成片水（比 toy_terrain 的 1 格水沟采得到强水色）
        let (w, h) = (5usize, 5usize);
        let cells = (0..h * w)
            .map(|i| {
                let col = i % w;
                let mut tp = TilePoint {
                    ground_height: 0x2000,
                    water_raw: 0,
                    texture_flags: 0,
                    variations: 0,
                    layer_cliff: 0,
                };
                if col >= 2 {
                    tp.texture_flags = 0x40; // WATER
                    tp.water_raw = 0x2100;
                }
                tp
            })
            .collect();
        let t = Terrain {
            format_version: 11,
            base_tileset: b'A',
            custom_tileset: false,
            ground_tilesets: vec![*b"Adrt", *b"Adrd"],
            cliff_tilesets: vec![],
            width: w,
            height: h,
            offset_left: 0.0,
            offset_bottom: 0.0,
            cells,
        };

        // 造一张 256² 页：16 个变体块各自纯色（变体 0 = 亮红）
        let (pw, ph) = (256u32, 256u32);
        let mut rgba = vec![0u8; (pw * ph * 4) as usize];
        for row in 0..4 {
            for col in 0..4 {
                for y in row * 64..(row + 1) * 64 {
                    for x in col * 64..(col + 1) * 64 {
                        let i = ((y * pw + x) * 4) as usize;
                        rgba[i] = 0xD0;
                        rgba[i + 1] = (col * 40) as u8;
                        rgba[i + 2] = (row * 40) as u8;
                        rgba[i + 3] = 255;
                    }
                }
            }
        }
        let art = TileArt::from_raw_pages(vec![Some((pw, ph, rgba)), None]); // 槽 1 故意缺图

        let opts = BakeOptions {
            px_per_tile: 8,
            shading: false,
        };
        let with_art = bake_with_art(&t, &art, opts);
        let plain = bake(&t, opts);

        // 干地（tile col 0）：应显出贴图红色块（变体 0 → RGB(0xD0,0,0)）
        let dry = with_art.pixel(3, 16);
        assert!(
            dry.r > 0xB0 && dry.g < 0x30 && dry.b < 0x30,
            "贴图色 {dry:?}"
        );
        assert_ne!(dry, plain.pixel(3, 16), "与程序配色应有分别");

        // 成片水中央（tile col 3）：水面盖过红贴图，蓝主导
        let water = with_art.pixel(27, 16);
        assert!(water.b > water.r, "水面盖过贴图 {water:?}");
    }
}
