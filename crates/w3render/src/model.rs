//! 模型渲染（轨道⑧ R1/R2/R2.5）：MDX 网格 + 材质层 + 骨骼姿势 + 可见性动画 → RGBA 位图。
//!
//! 与 `scene`/`raster` 的关系：那两条是**俯视 2D 表现**（底图 + 精灵块），
//! 这里是**单个模型的正交静帧**（R1 的验收产物：一张 PNG 就能看出几何、UV、
//! 材质层对不对；R2 起还能看出骨骼姿势对不对；R2.5 起还能看出"这一块此刻
//! 该不该出现"）。R3 才把模型塞进 `Scene` 变成图元，两套路径并行存在，
//! 谁也没动谁的像素断言。
//!
//! 边界（写清楚，免得后刀顺手越界）：
//! - **动画时间轴由调用方给**：`Options::frame` 是模型时间（毫秒），
//!   序列的选择与推进在 CLI/表现层，渲染只负责「这个时刻长什么样」
//! - **不做粒子和飘带**：R5
//! - **不做投影阴影**：战3 的单位圆影是独立贴图，等有地面再说
//!
//! 光照是"能用就行"的 Lambert：战3 的真正观感来自每个材质的 ambient/diffuse
//! 与两层混合。材质动画（`KMTF`/`KMTA`）与网格动画（`GEOA`）已在 R2.5 接上：
//! 整块的 alpha/染色是乘法调制，不透明层在被淡出时改走混合路径——否则 alpha
//! 测试会把它当成"边缘"整块丢掉。

/// `pub(crate)`：W7 GPU 侧烘岸浪粒子帧（terrain3d::gpu 跨子树吃同一份
/// 采样器——离线 place::draw 与 GPU mesh 两侧不各算各的）
pub(crate) mod fx;
pub(crate) mod place;
mod pose;
mod tri;
pub(crate) mod uv;

#[cfg(test)]
mod mip_tests;

#[cfg(test)]
mod layer_flags_tests;

#[cfg(test)]
mod uv_tests;

#[cfg(test)]
mod tests;

use w3assets::mdx::material::{flags, layer_flags};
use w3assets::mdx::{FilterMode, Geoset, Mdx};

use crate::{Raster, Rgba};

pub use place::{Placement, Screen};
pub use pose::{skin, Camera, Mat4, Pose, Skinned};
pub use tri::{Blend, Fog, FogStyle, LayerState, Target, Vertex};

/// 全局光方向（从左上前方打下来，与地形 3D 同一朝向）
const LIGHT: [f32; 3] = [-0.42, -0.55, 0.72];

/// 半兰伯特：背光面不至于全黑（战3 的背面也是能看清的）。
/// `pub(crate)`：W7 GPU 侧烘道具顶点色与 place 光栅同吃这一份（亮度
/// 基值 0.55 与地形的 0.88 是两套刻度，混用会让树比地面白一截）
pub(crate) fn lambert(n: [f32; 3]) -> f32 {
    let d = n[0] * LIGHT[0] + n[1] * LIGHT[1] + n[2] * LIGHT[2];
    0.55 + 0.45 * ((d + 1.0) * 0.5).clamp(0.0, 1.0)
}

/// 一张贴图的一级 mip（2×2 盒式降采样）
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MipLevel {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// 一张已解码的贴图（RGBA8，行主序）+ mip 链
///
/// **mip 为什么不抄 BLP 自带的**：BLP1 的调色板变体确实带 1–10 级 mip
/// （R0 `blp scan` 全量实测），但 JPEG 变体那 5 033 张一级都没有；两套链
/// 混用会让「同一张贴图在不同图里锐度不同」。这里统一按 2×2 盒式自己降，
/// 与原版 mip 的生成方式同一族，且逐位可复现。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelTexture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    /// mip 1 起（不含级别 0，级别 0 就是上面三个字段）
    pub mips: Vec<MipLevel>,
}

impl ModelTexture {
    pub fn new(width: u32, height: u32, rgba: Vec<u8>) -> Self {
        let mips = build_mips(width, height, &rgba);
        Self {
            width,
            height,
            rgba,
            mips,
        }
    }

    /// 双线性采样（uv 按 repeat 环绕：战3 的贴图就是平铺设计的）
    pub fn sample(&self, u: f32, v: f32) -> Rgba {
        if self.width == 0 || self.height == 0 {
            return Rgba::rgb(255, 0, 255);
        }
        bilinear(self.width, self.height, &self.rgba, u, v)
    }

    /// 带 mip 选择的采样：`lod` 是「每屏幕像素跨多少纹素」的以 2 为底的对数。
    ///
    /// 0 = 原图；1 = 半分辨率…相邻两级之间做线性过渡（三线性），避免整块
    /// 三角形跨级时突然跳一下。`lod <= 0` 与 [`Self::sample`] 完全等价。
    pub fn sample_lod(&self, u: f32, v: f32, lod: f32) -> Rgba {
        if self.width == 0 || self.height == 0 {
            return Rgba::rgb(255, 0, 255);
        }
        let lod = if lod.is_finite() { lod } else { 0.0 };
        if lod <= 0.0 || self.mips.is_empty() {
            return self.sample(u, v);
        }
        let last = self.mips.len();
        let lo = (lod.floor() as usize).min(last);
        let hi = (lo + 1).min(last);
        let t = (lod - lod.floor()).clamp(0.0, 1.0);
        // 级别 0 在结构体自己身上，1.. 在 mips 里
        let at = |level: usize| -> (u32, u32, &[u8]) {
            if level == 0 {
                (self.width, self.height, &self.rgba)
            } else {
                let m = &self.mips[level - 1];
                (m.width, m.height, &m.rgba)
            }
        };
        let (w0, h0, d0) = at(lo);
        let a = bilinear(w0, h0, d0, u, v);
        if hi == lo || t <= 0.0 {
            return a;
        }
        let (w1, h1, d1) = at(hi);
        let b = bilinear(w1, h1, d1, u, v);
        Rgba::lerp(a, b, t)
    }

    /// mip 链总层数（含级别 0）
    pub fn level_count(&self) -> usize {
        self.mips.len() + 1
    }
}

/// 2×2 盒式降采样，一直降到 1×1（奇数边按边缘像素补齐）
fn build_mips(width: u32, height: u32, rgba: &[u8]) -> Vec<MipLevel> {
    let mut out = Vec::new();
    let (mut w, mut h, mut src) = (width, height, rgba.to_vec());
    if w == 0 || h == 0 || src.len() < (w as usize * h as usize) * 4 {
        return out;
    }
    while (w > 1 || h > 1) && out.len() < 16 {
        let nw = (w / 2).max(1);
        let nh = (h / 2).max(1);
        let mut dst = vec![0u8; (nw as usize * nh as usize) * 4];
        for y in 0..nh {
            for x in 0..nw {
                let x0 = (x * 2) as usize;
                let y0 = (y * 2) as usize;
                let x1 = ((x * 2 + 1) as usize).min(w as usize - 1);
                let y1 = ((y * 2 + 1) as usize).min(h as usize - 1);
                let px = |cx: usize, cy: usize| -> [u8; 4] {
                    let i = (cy * w as usize + cx) * 4;
                    [src[i], src[i + 1], src[i + 2], src[i + 3]]
                };
                let q = [px(x0, y0), px(x1, y0), px(x0, y1), px(x1, y1)];
                let o = (y as usize * nw as usize + x as usize) * 4;
                for c in 0..4 {
                    // 四个样本求和再除 4：整数运算是确定性的，不引浮点
                    let sum: u32 = q.iter().map(|p| p[c] as u32).sum();
                    dst[o + c] = ((sum + 2) / 4) as u8;
                }
            }
        }
        out.push(MipLevel {
            width: nw,
            height: nh,
            rgba: dst.clone(),
        });
        w = nw;
        h = nh;
        src = dst;
    }
    out
}

/// 一级贴图上的双线性采样（repeat 环绕）
fn bilinear(width: u32, height: u32, rgba: &[u8], u: f32, v: f32) -> Rgba {
    let w = width as f32;
    let h = height as f32;
    // 去整数部分再采样，避免大 uv 造成精度抖动
    let fx = (u * w - 0.5).rem_euclid(w);
    let fy = (v * h - 0.5).rem_euclid(h);
    let x0 = fx.floor();
    let y0 = fy.floor();
    let tx = fx - x0;
    let ty = fy - y0;
    let x1 = (x0 as u32 + 1) % width;
    let y1 = (y0 as u32 + 1) % height;
    let x0 = x0 as u32 % width;
    let y0 = y0 as u32 % height;

    let at = |x: u32, y: u32| {
        let i = ((y as usize * width as usize) + x as usize) * 4;
        Rgba::rgba(rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3])
    };
    let top = Rgba::lerp(at(x0, y0), at(x1, y0), tx);
    let bottom = Rgba::lerp(at(x0, y1), at(x1, y1), tx);
    Rgba::lerp(top, bottom, ty)
}

/// 出图参数
#[derive(Debug, Clone)]
pub struct Options {
    pub width: u32,
    pub height: u32,
    pub background: Rgba,
    /// 绕 Z 轴的观察方位角（0 = 从 +X 看向原点，即模型正面）
    pub yaw_deg: f32,
    /// 俯视角
    pub pitch_deg: f32,
    /// 是否按法线打光（关掉就是纯贴图原色，排查 UV 用）
    pub shade: bool,
    /// 全部双面（排查"面朝向反了"用）
    pub double_sided: bool,
    /// 只画指定下标的 geoset（排查用；None = 全画）
    pub only_geoset: Option<usize>,
    /// 骨骼动画时刻（模型时间，毫秒）；None = 绑定姿势
    pub frame: Option<f32>,
    /// 让 billboard 面片转向镜头（关掉是排查/对照用）
    pub billboard: bool,
    /// 画特效（R5：粒子/飘带；`--no-fx` 对照用）
    pub fx: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            width: 512,
            height: 512,
            background: Rgba::rgb(0x1a, 0x1d, 0x22),
            yaw_deg: 35.0,
            pitch_deg: 30.0,
            shade: true,
            double_sided: false,
            only_geoset: None,
            frame: None,
            billboard: true,
            fx: true,
        }
    }
}

/// 渲染统计：给验收断言用（比"看着像"可测）
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stats {
    pub geosets_drawn: usize,
    pub triangles_drawn: usize,
    pub layers_drawn: usize,
    /// 完全没有贴图的层数（战斗中不该出现，除纯色特效）
    pub layers_without_texture: usize,
    /// 被网格动画（GEOA）整块隐掉的 geoset 数
    pub geosets_hidden: usize,
    /// 转向镜头的 billboard 节点数（0 = 这个模型没有面片，或没开）
    pub billboarded_nodes: usize,
    /// 真正吃了贴图动画（TXAN）的层数（R5.6）
    pub layers_uv_animated: usize,
    /// 画上去的粒子面片数（R5）
    pub fx_particles: usize,
    /// 画上去的飘带段数（R5）
    pub fx_ribbons: usize,
    /// 采样期跳过的发射器数（不可见/零发射率/squirt/纯尾）
    pub fx_emitters_skipped: usize,
    /// 包围盒投影到屏幕后的像素范围（左上右下）
    pub bounds: Option<(u32, u32, u32, u32)>,
}

/// 渲染：把所有 geoset 按材质层画进一张位图
pub fn render_static(
    mdx: &Mdx,
    textures: &[Option<ModelTexture>],
    opts: &Options,
) -> (Raster, Stats) {
    let mut stats = Stats::default();
    let view = View::new(opts.yaw_deg, opts.pitch_deg);
    let frame = opts.frame;

    // 0) 有帧号就先算姿势与蒙皮顶点；没有就是绑定姿势（R1 的路径原样保留）
    //    billboard 要相机朝向，所以把视图的三根轴喂进姿势层
    let camera = opts.billboard.then_some(Camera {
        right: view.right,
        up: view.up,
        fwd: view.fwd,
    });
    let pose = frame.map(|f| Pose::sample_with(mdx, f, camera));
    if let Some(p) = &pose {
        stats.billboarded_nodes = p.billboarded;
    }
    let skinned: Vec<Option<Skinned>> = mdx
        .geosets
        .iter()
        .map(|g| pose.as_ref().map(|p| skin(g, p)))
        .collect();

    // 0.5) 网格动画（GEOA）：整块的不透明度与染色。
    //      `None` = 这一块在当前时刻根本不该出现（Knight 的血渍在 Stand 序列里
    //      就是 alpha 0），既不该画，也不该撑大取景包围盒。
    let geoset_state: Vec<Option<(f32, [f32; 3])>> = (0..mdx.geosets.len())
        .map(|gi| {
            let Some(ga) = mdx.geoset_anim(gi) else {
                return Some((1.0, [1.0, 1.0, 1.0]));
            };
            // 绑定姿势（无帧号）用静态值；有帧号才采样轨道
            let (alpha, color) = match frame {
                Some(f) => (ga.alpha_at(f), ga.color_at(f)),
                None => (ga.alpha, ga.color),
            };
            // 排查模式（指名看某块）时不隐藏，否则没法看清"它到底长什么样"
            if alpha <= 0.002 && opts.only_geoset != Some(gi) {
                None
            } else {
                Some((alpha, color))
            }
        })
        .collect();
    stats.geosets_hidden = geoset_state.iter().filter(|s| s.is_none()).count();

    // 1) 全部顶点投到视空间，同时求投影包围盒（取景用）
    let mut vs: Vec<Vec<[f32; 3]>> = Vec::with_capacity(mdx.geosets.len());
    let mut lo = [f32::INFINITY; 2];
    let mut hi = [f32::NEG_INFINITY; 2];
    for (gi, g) in mdx.geosets.iter().enumerate() {
        if geoset_state[gi].is_none() {
            vs.push(Vec::new());
            continue;
        }
        let positions = skinned[gi].as_ref().map_or(&g.vertices, |s| &s.positions);
        let mut pts = Vec::with_capacity(g.vertices.len());
        for v in positions {
            let p = view.project(*v);
            lo[0] = lo[0].min(p[0]);
            lo[1] = lo[1].min(p[1]);
            hi[0] = hi[0].max(p[0]);
            hi[1] = hi[1].max(p[1]);
            pts.push(p);
        }
        vs.push(pts);
    }
    // 1.5) R5 特效采样：纯函数先行——纯特效模型（无网格）的取景也要用粒子位置；
    //       有网格的模型取景仍以网格为准（特效溢出画面与原版观感一致）
    let fx_data = opts.fx.then(|| {
        fx::sample(
            mdx,
            pose.as_ref(),
            opts.frame.unwrap_or(0.0),
            &view,
            &pose::IDENTITY,
        )
    });
    if lo[0] > hi[0] {
        if let Some(f) = &fx_data {
            let (flo, fhi) = f.bounds;
            if flo[0] <= fhi[0] {
                lo = flo;
                hi = fhi;
            }
        }
        if lo[0] > hi[0] {
            return (Raster::new(opts.width, opts.height, opts.background), stats);
        }
    }

    // 2) 取景：等比缩放 + 居中，留 8% 边距
    let span_x = (hi[0] - lo[0]).max(1e-3);
    let span_y = (hi[1] - lo[1]).max(1e-3);
    let scale = 0.92 * (opts.width as f32 / span_x).min(opts.height as f32 / span_y);
    let cx = (lo[0] + hi[0]) * 0.5;
    let cy = (lo[1] + hi[1]) * 0.5;
    let ox = opts.width as f32 * 0.5 - cx * scale;
    let oy = opts.height as f32 * 0.5 + cy * scale;

    // 3) 两趟：先不透明（写深度），再混合（不写深度，靠已写入的深度遮挡）
    let mut target = Target::new(opts.width, opts.height, opts.background);
    for pass in [Pass::Opaque, Pass::Blended] {
        for (gi, g) in mdx.geosets.iter().enumerate() {
            if opts.only_geoset.is_some_and(|only| only != gi) {
                continue;
            }
            let Some((ga_alpha, ga_color)) = geoset_state[gi] else {
                continue;
            };
            let Some(mat) = mdx.materials.get(g.material_id as usize) else {
                continue;
            };
            let vertices = &vs[gi];
            for layer in &mat.layers {
                let mut blend = blend_of(layer.filter_mode);
                // 层透明度随时间变（KMTA）或整块在淡出（GEOA）时，不透明层
                // 必须改走混合路径——否则 alpha 测试会把它当成"边缘"整块丢掉
                let layer_alpha = match frame {
                    Some(f) => layer.alpha_at(f),
                    None => layer.alpha,
                } * ga_alpha;
                if blend == Blend::Opaque && layer_alpha < 0.999 {
                    blend = Blend::Alpha;
                }
                if !pass.matches(blend) {
                    continue;
                }
                // 贴图也会换（KMTF：同一层在序列里换张图）
                let tex_id = match frame {
                    Some(f) => layer.texture_at(f),
                    None => layer.texture_id,
                };
                // 没有可解析贴图的层直接跳过。战3 里这类层通常是"队伍辉光"或
                // 运行时注入的可替换贴图；画成白色会把整个模型糊掉（实测大法师）。
                let Some(tex) = usize_of(tex_id)
                    .and_then(|i| textures.get(i))
                    .and_then(|t| t.as_ref())
                else {
                    stats.layers_without_texture += 1;
                    continue;
                };
                stats.layers_drawn += 1;
                let two_sided = opts.double_sided
                    || layer.shading_flags & layer_flags::TWO_SIDED != 0
                    || mat.flags & flags::TWO_SIDED != 0;
                // R5.7：层旗标并行生效——光照/雾/深度三处都按位开关
                let st = LayerState {
                    blend,
                    alpha: layer_alpha,
                    tint: ga_color,
                    two_sided,
                    unshaded: layer.shading_flags & layer_flags::UNSHADED != 0,
                    unfogged: layer.shading_flags & layer_flags::UNFOGGED != 0,
                    depth_test: layer.shading_flags & layer_flags::NO_DEPTH_TEST == 0,
                    depth_write: layer.shading_flags & layer_flags::NO_DEPTH_WRITE == 0,
                };

                let normals = skinned[gi].as_ref().map_or(&g.normals, |s| &s.normals);
                let mut screen = screen_vertices(g, vertices, normals, scale, ox, oy, opts.shade);
                // R5.6：贴图动画（TXAN）——只改 UV，几何与光照不动
                let xform = uv::layer_uv(mdx, layer.texture_animation_id, frame);
                if !xform.is_identity() {
                    xform.apply_to(&mut screen);
                    stats.layers_uv_animated += 1;
                }
                for tri_idx in g.faces.as_chunks::<3>().0 {
                    let a = tri_idx[0] as usize;
                    let b = tri_idx[1] as usize;
                    let c = tri_idx[2] as usize;
                    if a >= screen.len() || b >= screen.len() || c >= screen.len() {
                        continue;
                    }
                    target.triangle([screen[a], screen[b], screen[c]], tex, st);
                    stats.triangles_drawn += 1;
                }
            }
            if pass == Pass::Opaque && !g.faces.is_empty() {
                stats.geosets_drawn += 1;
            }
        }
    }

    // 3.5) R5 特效绘制：网格两趟之后，混合路径、不写深度（发光不挡几何）
    if let Some(f) = &fx_data {
        let mut fs = fx::FxStats::default();
        fx::draw(f, mdx, textures, &view, scale, ox, oy, &mut target, &mut fs);
        stats.fx_particles = fs.particles;
        stats.fx_ribbons = fs.ribbons;
        stats.fx_emitters_skipped = f.stats.skipped;
    }

    // 4) 统计模型在画面里的实际占位（验收断言"包围盒在框内"）
    stats.bounds = Some((
        (lo[0] * scale + ox).max(0.0) as u32,
        (oy - hi[1] * scale).max(0.0) as u32,
        (hi[0] * scale + ox).min(opts.width as f32) as u32,
        (oy - lo[1] * scale).min(opts.height as f32) as u32,
    ));

    let raster = Raster {
        width: target.width,
        height: target.height,
        rgba: target.rgba,
    };
    (raster, stats)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Pass {
    Opaque,
    Blended,
}

impl Pass {
    fn matches(self, blend: Blend) -> bool {
        match self {
            Self::Opaque => matches!(blend, Blend::Opaque | Blend::Modulate | Blend::Modulate2x),
            Self::Blended => matches!(blend, Blend::Alpha | Blend::Add | Blend::AddAlpha),
        }
    }
}

/// FilterMode → 渲染混合语义（W7 GPU 侧同吃这一份映射——place 光栅与
/// bevy AlphaMode 不许各判各的）
pub(crate) fn blend_of(mode: FilterMode) -> Blend {
    match mode {
        FilterMode::None | FilterMode::Transparent => Blend::Opaque,
        FilterMode::Blend => Blend::Alpha,
        FilterMode::Additive => Blend::Add,
        FilterMode::AddAlpha => Blend::AddAlpha,
        FilterMode::Modulate => Blend::Modulate,
        FilterMode::Modulate2x => Blend::Modulate2x,
        FilterMode::Other(_) => Blend::Opaque,
    }
}

fn usize_of(i: i32) -> Option<usize> {
    (i >= 0).then_some(i as usize)
}

/// 一个顶点在屏幕上的落点 + 采样坐标 + 光照
fn screen_vertices(
    g: &Geoset,
    view_pts: &[[f32; 3]],
    normals: &[[f32; 3]],
    scale: f32,
    ox: f32,
    oy: f32,
    shade: bool,
) -> Vec<tri::Vertex> {
    let mut out = Vec::with_capacity(view_pts.len());
    for (i, p) in view_pts.iter().enumerate() {
        let uv = g.uvs.get(i).copied().unwrap_or([0.0, 0.0]);
        let k = if shade {
            normals.get(i).map_or(1.0, |n| lambert(*n))
        } else {
            1.0
        };
        out.push(tri::Vertex {
            x: p[0] * scale + ox,
            y: oy - p[1] * scale,
            z: p[2],
            u: uv[0],
            v: uv[1],
            shade: k,
            a: 1.0,
        });
    }
    out
}

/// 观察矩阵：绕 Z 转方位角、向上抬起俯视角。
///
/// `pub(crate)` 是给 [`crate::terrain3d`] 用的：地形与模型必须**同一个视图**，
/// 否则两套投影各转各的，把单位放进场景时会对不上。对外仍然不暴露——
/// 渲染层的相机语义只有 [`crate::camera::Camera`]（2D 正交）这一套。
pub(crate) struct View {
    pub(crate) right: [f32; 3],
    pub(crate) up: [f32; 3],
    pub(crate) fwd: [f32; 3],
}

impl View {
    /// 这里用了 `cos/sin`，是本 crate 唯一被 clippy 点名的地方，**故意放行**：
    /// 确定性纪律（ARCHITECTURE §5.5 / clippy.toml）管的是**模拟**——同输入必须
    /// 逐位同输出。渲染不承担这个义务（ARCHITECTURE §2：渲染允许"更好看"，
    /// 只要信息分发受控），相机方向差一个 ulp 只会让 PNG 差一个像素，
    /// 不会让录像分叉。真正需要确定性的是 `w3sim`，那边的禁令一条没动。
    #[allow(clippy::disallowed_methods)]
    pub(crate) fn new(yaw_deg: f32, pitch_deg: f32) -> Self {
        let yaw = yaw_deg.to_radians();
        let pitch = pitch_deg.to_radians();
        // fwd: 从眼睛指向模型
        let fwd = normalize([
            -yaw.cos() * pitch.cos(),
            yaw.sin() * pitch.cos(),
            -pitch.sin(),
        ]);
        let right = normalize(cross(fwd, [0.0, 0.0, 1.0]));
        let up = cross(right, fwd);
        Self { right, up, fwd }
    }

    /// 返回 (sx, sy, depth)：sx/sy 是未缩放的视空间坐标
    pub(crate) fn project(&self, p: [f32; 3]) -> [f32; 3] {
        [dot(p, self.right), dot(p, self.up), dot(p, self.fwd)]
    }
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn normalize(v: [f32; 3]) -> [f32; 3] {
    let len = dot(v, v).sqrt().max(1e-6);
    [v[0] / len, v[1] / len, v[2] / len]
}
