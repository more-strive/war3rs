//! 地形几何：地块四边形、水面、法线、荒芜调色。
//!
//! 从 [`super`] 分出来的原因很直白：那一个文件同时管「出图流程」与「几何构造」，
//! 两件事的读者不同——改取景/绘制顺序的人不该先翻过两百行法线与调色。
//!
//! 坐标约定与 [`w3formats::w3e`] 一致：`world_xy` 是 tilepoint 的世界坐标，
//! z 用 `Terrain::z_world_at`（三源定案口径：raw/4 + 层项 + 坡道半层抬升）。

use w3formats::w3e::{Terrain, TILE_SIZE};

use crate::color::Rgba;
use crate::model::ModelTexture;

use super::{Gv, WATER_BANDS};

/// 地面地块的四个角。`alpha` 是 R4.3 过渡层的角权重（基准层恒 `[1.0; 4]`，
/// overlay 层是各类型自己的角指示值——三角形上双线性=线性，角上的 1 会
/// 沿对角线性衰减成软过渡）
#[allow(clippy::too_many_arguments)]
pub(super) fn ground_quad(
    t: &Terrain,
    col: usize,
    row: usize,
    uv: ([f32; 2], [f32; 2]),
    alpha: [f32; 4],
    z_lo: f32,
    z_span: f32,
    fallback: bool,
) -> [Gv; 4] {
    let (u0, v0) = (uv.0[0], uv.0[1]); // 块左上（西北）
    let (u1, v1) = (uv.1[0], uv.1[1]); // 块右下（东南）
    let (x0, y0) = t.world_xy(col, row);
    let (x1, y1) = t.world_xy(col + 1, row + 1);

    // 坐标显式给，不从 uv 反推：右半页的块 u0 就大于 0.5，
    // 拿"u 是不是小"判断东西边会把整个右半页的地块铺反
    let at = |c: usize, r: usize, x: f32, y: f32, u: f32, v: f32, ai: usize| -> Gv {
        let z = t.z_world_at(c, r);
        let mut shade = lambert(normal_at(t, c, r));
        // 回退配色没有贴图花纹，高度只能靠明暗表达；有贴图时不动，
        // 否则会把暴雪贴图的原色染成败色
        if fallback {
            shade *= 0.78 + 0.42 * ((z - z_lo) / z_span).clamp(0.0, 1.0);
        }
        Gv {
            p: [x, y, z],
            uv: [u, v],
            shade,
            a: alpha[ai],
        }
    };
    [
        at(col, row, x0, y0, u0, v1, 0),         // 西南 → 块左下
        at(col + 1, row, x1, y0, u1, v1, 1),     // 东南 → 块右下
        at(col, row + 1, x0, y1, u0, v0, 2),     // 西北 → 块左上
        at(col + 1, row + 1, x1, y1, u1, v0, 3), // 东北 → 块右上
    ]
}

/// 阴影贴花相对落点的抬升（世界单位）：与地面同高会 z-fight
pub(super) const SHADOW_EPS: f32 = 0.6;

/// 阴影贴花的四个角：贴着落点平铺一块全幅 UV 的 quad。
///
/// z 取落点 + [`SHADOW_EPS`]：影与地面同高会 z-fight，抬高一点让深度测试
/// 稳定放行；坡上的树影会被上坡地形正确遮住远端（这正是想要的）
pub(super) fn shadow_quad(center: [f32; 3], radius: f32) -> [Gv; 4] {
    let (x, y, z) = (center[0], center[1], center[2] + SHADOW_EPS);
    let r = radius.max(1.0);
    [
        Gv {
            p: [x - r, y - r, z],
            uv: [0.0, 1.0],
            shade: 1.0,
            a: 1.0,
        },
        Gv {
            p: [x + r, y - r, z],
            uv: [1.0, 1.0],
            shade: 1.0,
            a: 1.0,
        },
        Gv {
            p: [x - r, y + r, z],
            uv: [0.0, 0.0],
            shade: 1.0,
            a: 1.0,
        },
        Gv {
            p: [x + r, y + r, z],
            uv: [1.0, 0.0],
            shade: 1.0,
            a: 1.0,
        },
    ]
}

/// 一个地块的水面（无水返回 None）
pub(super) fn water_quad(t: &Terrain, col: usize, row: usize, deepest: f32) -> Option<WaterQuad> {
    let pos = [
        (col, row),
        (col + 1, row),
        (col, row + 1),
        (col + 1, row + 1),
    ];
    let cs = pos.map(|(c, r)| t.cell(c, r));
    if !cs.iter().any(|c| c.is_water()) {
        return None;
    }
    // 非水的角用水底高度：水面顺着岸线收窄，而不是给岸边糊一层水膜
    // （地面侧用 `z_world_at`——含坡道半层抬升的完整口径）
    let wz = |i: usize| {
        if cs[i].is_water() {
            cs[i].water_z_world()
        } else {
            t.z_world_at(pos[i].0, pos[i].1)
        }
    };
    let (mut acc, mut n) = (0.0, 0.0);
    for i in 0..4 {
        if cs[i].is_water() {
            acc += cs[i].water_z_world() - t.z_world_at(pos[i].0, pos[i].1);
            n += 1.0;
        }
    }
    if n == 0.0 {
        return None;
    }
    let depth01 = ((acc / n) / deepest).clamp(0.0, 1.0);
    let band = (depth01 * (WATER_BANDS - 1) as f32).round() as u8;
    let (x0, y0) = t.world_xy(col, row);
    let (x1, y1) = t.world_xy(col + 1, row + 1);
    // 逐角深度（**世界单位**）：岸角是 0（水线正好落在岸上），水角按自己的
    // 水深。原版的水色/不透明度阈值是绝对量（10 / 64 / 72 世界单位），
    // 所以这里**不**按全图最深归一化——同一片浅滩在哪张图上都一样浅
    let depth_at = |i: usize| {
        if cs[i].is_water() {
            (cs[i].water_z_world() - t.z_world_at(pos[i].0, pos[i].1)).max(0.0)
        } else {
            0.0
        }
    };
    // 水面贴图按地块整块铺一次（128 世界单位一个重复），
    // 与地表贴图同一套 uv 约定：v=0 在北
    let v = |x: f32, y: f32, i: usize, u: f32, vv: f32| Gv {
        p: [x, y, wz(i)],
        uv: [u, vv],
        shade: 1.0,
        a: 1.0,
    };
    Some(WaterQuad {
        band,
        depth: [depth_at(0), depth_at(1), depth_at(2), depth_at(3)],
        corners: [
            v(x0, y0, 0, 0.0, 1.0), // 西南 → 左下
            v(x1, y0, 1, 1.0, 1.0), // 东南 → 右下
            v(x0, y1, 2, 0.0, 0.0), // 西北 → 左上
            v(x1, y1, 3, 1.0, 0.0), // 东北 → 右上
        ],
    })
}

pub(super) struct WaterQuad {
    /// 回退配色用的深度档（有贴图时不看它）
    pub(super) band: u8,
    /// 四个角的深度（**世界单位**，岸角 = 0），供
    /// [`crate::water_art::WaterArt::color_at`] 查水色与不透明度
    pub(super) depth: [f32; 4],
    pub(super) corners: [Gv; 4],
}

/// 一个地块的过渡层：角上出现了**与基准（西南角）不同**的地表类型时，
/// 每个这样的类型一层，角权重 = 该类型在各角上的指示值（是它 = 1，不是 = 0）。
///
/// 与俯视采样器（`terrain::sampler`）同一套纪律：同类型不混（基准层已覆盖）、
/// 跨悬崖层不混（崖壁立面不该被抹糊，坡道 RAMP 放开）、代表角取扫描序
/// （SW→SE→NW→NE）第一个同类型角——三条都对着 2D 烘焙逐字复刻。
pub(super) fn corner_overlays(t: &Terrain, col: usize, row: usize) -> Vec<(u8, u8, [f32; 4])> {
    let cs = [
        t.cell(col, row),
        t.cell(col + 1, row),
        t.cell(col, row + 1),
        t.cell(col + 1, row + 1),
    ];
    // 崖壁闸门：层高有跳变且无坡道 → 硬边
    let any_ramp = cs.iter().any(|c| c.is_ramp());
    let mut lo = u8::MAX;
    let mut hi = u8::MIN;
    for c in &cs {
        let l = c.layer_height();
        lo = lo.min(l);
        hi = hi.max(l);
    }
    if hi > lo && !any_ramp {
        return Vec::new();
    }

    let base = cs[0].ground_texture() & 0x0F;
    let mut out: Vec<(u8, u8, [f32; 4])> = Vec::new();
    for (i, c) in cs.iter().enumerate() {
        let key = c.ground_texture() & 0x0F;
        if key == base {
            continue;
        }
        match out.iter_mut().find(|(k, _, _)| *k == key) {
            Some((_, _, w)) => w[i] = 1.0,
            None => {
                let mut w = [0.0f32; 4];
                w[i] = 1.0;
                out.push((key, c.ground_variation(), w));
            }
        }
    }
    out
}

/// 该地块用哪一类地表：取**西南角** tilepoint（与 `bake` 的代表角约定一致，
/// 与"整块显示西南角变体"这条实测对齐）
pub(super) fn tile_key(t: &Terrain, col: usize, row: usize) -> u8 {
    t.cell(col, row).ground_texture() & 0x0F
}

pub(super) fn variation(t: &Terrain, col: usize, row: usize) -> u8 {
    t.cell(col, row).ground_variation()
}

/// 顶点法线：中心差分。地形是高度场，法线的 x/y 分量就是坡度的负值——
/// 比逐三角形平面法线平滑（后者会让整张图出低多边形棱线）
pub(super) fn normal_at(t: &Terrain, col: usize, row: usize) -> [f32; 3] {
    let x = |c: usize| t.z_world_at(c, row);
    let y = |r: usize| t.z_world_at(col, r);
    let (cl, cr) = (col.saturating_sub(1), (col + 1).min(t.width - 1));
    let (rl, rr) = (row.saturating_sub(1), (row + 1).min(t.height - 1));
    let step = TILE_SIZE.max(1.0);
    let dx = (x(cr) - x(cl)) / (step * (cr - cl) as f32);
    let dy = (y(rr) - y(rl)) / (step * (rr - rl) as f32);
    normalize([-dx, -dy, 1.0])
}

/// 半兰伯特：背面不至于全黑（与模型渲染同一套"能用就行"的光照）。
///
/// 基值取 0.88 而不是模型那边的 0.55：地形贴图是给带全局光的引擎画的，
/// 原色本来就偏沉；再按模型的 0.55 起跳，整张图会暗到看不清地表明暗。
/// 上限留 1.18 是给朝光的坡面一点呼吸空间，再高会过曝成白斑。
pub(super) fn lambert(n: [f32; 3]) -> f32 {
    const LIGHT: [f32; 3] = [-0.42, -0.55, 0.72];
    let d = n[0] * LIGHT[0] + n[1] * LIGHT[1] + n[2] * LIGHT[2];
    0.88 + 0.30 * ((d + 1.0) * 0.5).clamp(0.0, 1.0)
}

pub(super) fn height_range(t: &Terrain) -> (f32, f32) {
    let mut lo = f32::MAX;
    let mut hi = f32::MIN;
    for c in &t.cells {
        let z = c.z_world();
        lo = lo.min(z);
        hi = hi.max(z);
    }
    (lo, hi)
}

/// 全图最深的水：拿它当水深归一化基准，不用魔法数
pub(super) fn deepest_water(t: &Terrain) -> f32 {
    let mut d: f32 = 0.0;
    for c in &t.cells {
        if c.is_water() {
            d = d.max(c.water_z_world() - c.z_world());
        }
    }
    d.max(1.0)
}

/// 荒芜地块的调色：与俯视烘焙同一配方（往灰褐压 35%），两条路径的
/// 天灾领地才会是同一个颜色，而不是"俯视看着是土、3D 看着是草"
pub(super) fn blight_mix(c: Rgba) -> Rgba {
    Rgba::lerp(c, Rgba::rgb(0x6a, 0x62, 0x48), 0.35)
}

/// 整页贴图逐像素荒芜调色（只在真有一块荒芜地块时才复制一次页）
pub(super) fn blight_texture(px: &[u8], w: u32, h: u32) -> ModelTexture {
    let mut out = px.to_vec();
    for c in out.as_chunks_mut::<4>().0 {
        let shaded = blight_mix(Rgba::rgba(c[0], c[1], c[2], c[3]));
        c[0] = shaded.r;
        c[1] = shaded.g;
        c[2] = shaded.b;
    }
    ModelTexture::new(w, h, out)
}

/// 该地块荒芜与否：四角多数决（与俯视路径的"像素处荒芜占比 > 0.5"同一口径）
pub(super) fn tile_blight(t: &Terrain, col: usize, row: usize) -> bool {
    let n = [
        t.cell(col, row),
        t.cell(col + 1, row),
        t.cell(col, row + 1),
        t.cell(col + 1, row + 1),
    ]
    .iter()
    .filter(|c| c.is_blight())
    .count();
    n >= 3
}

pub(super) fn solid(c: Rgba) -> ModelTexture {
    ModelTexture::new(1, 1, vec![c.r, c.g, c.b, 255])
}

pub(super) fn normalize(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6);
    [v[0] / len, v[1] / len, v[2] / len]
}
