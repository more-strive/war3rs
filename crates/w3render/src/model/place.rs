//! 世界摆放（轨道⑧ R4.1）：把一个模型按「位置 + 朝向 + 缩放」画进**已有的**目标。
//!
//! 与 [`super::render_static`] 的分工：
//!
//! | 路径 | 取景 | 用途 |
//! |---|---|---|
//! | `render_static` | 自己算，模型铺满画布 | 单模型肖像（R1/R2 的验收产物） |
//! | 本模块 | 用调用方给的 `Screen` | 地形 3D 里摆装饰物（R4.1） |
//!
//! 两条路径的**像素语义必须一致**（同一套光照、两趟混合、alpha 测试）。
//! 为了不让它们各改各的，这里留了 `screen: None` 的自适应取景模式——与
//! `render_static` 用的是同一套算法，于是「同一份输入必须给出同一张图」这条
//! 断言就能把两边钉在一起（见 `tests::matches_render_static`）。
//!
//! # 三个容易踩的点
//!
//! 1. **法线要跟着世界矩阵走**。模型绕 Z 转 90° 后，模型空间里的 `+X` 在世界里
//!    是 `+Y`；不转法线的话，光照会停在原地方向，整片树阴会跟太阳错开。
//! 2. **billboard 的相机轴要换到模型空间**。`0x8` 面片要转向镜头，但"镜头在哪"
//!    是世界的概念；摆放只绕 Z 转，所以相机轴转 `-yaw` 就回到模型空间。
//! 3. **屏幕外的模型整块跳过**。一张图和五千个装饰物，绝大多数在画布外或只占
//!    几个像素；先算包围盒再决定画不画，比逐三角形剔除便宜一个量级。

use w3assets::mdx::material::{flags as mat_flags, layer_flags};
use w3assets::mdx::{Geoset, Mdx};

use super::pose::{transform_dir, transform_point};
use super::{
    blend_of, fx, lambert, skin, usize_of, Blend, Camera, LayerState, Mat4, ModelTexture, Pass,
    Pose, Stats, Target, Vertex, View,
};

/// 屏幕映射：视空间 → 像素。
///
/// 与地形共用同一个类型，就是为了让"地形和模型一定在同一套投影下"这件事
/// 由类型系统保证，而不是靠两处代码各写一遍。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Screen {
    pub scale: f32,
    pub ox: f32,
    pub oy: f32,
}

/// 世界摆放：位置 + 绕 Z 的朝向 + 等比缩放
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    /// 世界坐标（与 w3e tilepoint 同一坐标系）
    pub at: [f32; 3],
    /// 弧度（doo 的 `angle` 存的就是弧度，不要当角度用）
    pub yaw: f32,
    /// 等比缩放（doo 的三个 scale 实际总是相同，取第一个）
    pub scale: f32,
}

impl Default for Placement {
    fn default() -> Self {
        Self {
            at: [0.0, 0.0, 0.0],
            yaw: 0.0,
            scale: 1.0,
        }
    }
}

impl Placement {
    /// 模型空间 → 世界空间
    pub fn matrix(&self) -> Mat4 {
        // 与 `View::new` 同一条理由放行 sin/cos：渲染不承担位级确定性义务
        #[allow(clippy::disallowed_methods)]
        let (sin, cos) = (self.yaw.sin(), self.yaw.cos());
        let s = self.scale;
        [
            [cos * s, -sin * s, 0.0, self.at[0]],
            [sin * s, cos * s, 0.0, self.at[1]],
            [0.0, 0.0, s, self.at[2]],
            [0.0, 0.0, 0.0, 1.0],
        ]
    }
}

/// 画一个摆好的模型。`screen` 为 `None` 时按模型自身投影包围盒自适应取景
/// （与 [`super::render_static`] 同一算法，用于两条路径的一致性断言）。
#[allow(clippy::too_many_arguments)]
pub fn draw(
    target: &mut Target,
    view: &View,
    screen: Option<Screen>,
    mdx: &Mdx,
    textures: &[Option<ModelTexture>],
    place: Placement,
    time: Option<f32>,
    shade: bool,
) -> (Stats, Screen) {
    let mut stats = Stats::default();
    // 摆放只绕 Z：相机轴转 -yaw 就回到模型空间（`up` 在 Z 旋转下不变）
    let inv_yaw = -place.yaw;
    let camera = Camera {
        right: rot_z(view.right, inv_yaw),
        up: rot_z(view.up, inv_yaw),
        fwd: rot_z(view.fwd, inv_yaw),
    };
    let pose = time.map(|f| Pose::sample_with(mdx, f, Some(camera)));
    if let Some(p) = &pose {
        stats.billboarded_nodes = p.billboarded;
    }
    // 世界变换先算：特效采样要用它把粒子落到世界空间（R5.2）
    let world = place.matrix();
    let skinned: Vec<Option<super::Skinned>> = mdx
        .geosets
        .iter()
        .map(|g| pose.as_ref().map(|p| skin(g, p)))
        .collect();

    // 网格动画（GEOA）：整块的不透明度与染色，与 `render_static` 同口径
    let geo_state: Vec<Option<(f32, [f32; 3])>> = (0..mdx.geosets.len())
        .map(|gi| {
            let Some(ga) = mdx.geoset_anim(gi) else {
                return Some((1.0, [1.0, 1.0, 1.0]));
            };
            let (alpha, color) = match time {
                Some(f) => (ga.alpha_at(f), ga.color_at(f)),
                None => (ga.alpha, ga.color),
            };
            (alpha > 0.002).then_some((alpha, color))
        })
        .collect();
    stats.geosets_hidden = geo_state.iter().filter(|s| s.is_none()).count();

    // 1) 世界变换 → 视空间，同时求投影包围盒
    let mut vs: Vec<Vec<[f32; 3]>> = Vec::with_capacity(mdx.geosets.len());
    let mut ns: Vec<Vec<[f32; 3]>> = Vec::with_capacity(mdx.geosets.len());
    let mut lo = [f32::INFINITY; 2];
    let mut hi = [f32::NEG_INFINITY; 2];
    for (gi, g) in mdx.geosets.iter().enumerate() {
        if geo_state[gi].is_none() {
            vs.push(Vec::new());
            ns.push(Vec::new());
            continue;
        }
        let (positions, normals) = match skinned[gi].as_ref() {
            Some(s) => (&s.positions, &s.normals),
            None => (&g.vertices, &g.normals),
        };
        let mut vp = Vec::with_capacity(positions.len());
        let mut vn = Vec::with_capacity(positions.len());
        for (i, p) in positions.iter().enumerate() {
            let v = view.project(transform_point(&world, *p));
            lo[0] = lo[0].min(v[0]);
            lo[1] = lo[1].min(v[1]);
            hi[0] = hi[0].max(v[0]);
            hi[1] = hi[1].max(v[1]);
            vp.push(v);
            let n = normals.get(i).copied().unwrap_or([0.0, 0.0, 1.0]);
            vn.push(normalize(transform_dir(&world, n)));
        }
        vs.push(vp);
        ns.push(vn);
    }
    // 1.5) 特效（R5.2）：**有动画时钟才吐粒子**——`time: None` 是绑定姿势，
    //      没有"正在播"这回事，也就不该自播（R5「不自播」纪律的延续）。
    //      粒子的角点由 `fx::sample` 连世界矩阵一起落好，这里只管取景与绘制
    let fx_data = time.map(|f| fx::sample(mdx, pose.as_ref(), f, view, &world));
    let fx_bounds = fx_data
        .as_ref()
        .map(|f| f.bounds)
        .filter(|b| b.0[0] <= b.1[0]);

    let mut empty = lo[0] > hi[0];
    // 纯粒子模型（岸浪 `Shoreline0.mdx` 就是：零 geoset、零材质）没有网格可算，
    // 取景只能靠粒子包围盒——否则这类模型永远"什么都没有"直接返回
    if empty {
        if let Some(b) = fx_bounds {
            lo = b.0;
            hi = b.1;
            empty = false;
        }
    }
    let screen = match screen {
        Some(s) => s,
        None if empty => Screen {
            scale: 1.0,
            ox: 0.0,
            oy: 0.0,
        },
        None => fit(&lo, &hi, target.width, target.height),
    };
    if empty {
        return (stats, screen);
    }

    // 2) 整块出画就整块跳过：一张图上千个装饰物，逐个三角形剔除太贵
    let (sx0, sy0) = (
        lo[0] * screen.scale + screen.ox,
        screen.oy - hi[1] * screen.scale,
    );
    let (sx1, sy1) = (
        hi[0] * screen.scale + screen.ox,
        screen.oy - lo[1] * screen.scale,
    );
    if sx1 < 0.0 || sy1 < 0.0 || sx0 > target.width as f32 || sy0 > target.height as f32 {
        stats.geosets_hidden += geo_state.iter().filter(|s| s.is_some()).count();
        return (stats, screen);
    }

    // 3) 两趟：不透明写深度，混合靠已写入的深度遮挡。趟序与 `render_static` 一致
    for pass in [Pass::Opaque, Pass::Blended] {
        for (gi, g) in mdx.geosets.iter().enumerate() {
            let Some((ga_alpha, ga_color)) = geo_state[gi] else {
                continue;
            };
            let Some(mat) = mdx.materials.get(g.material_id as usize) else {
                continue;
            };
            let vp = &vs[gi];
            let vn = &ns[gi];
            for layer in &mat.layers {
                let mut blend = blend_of(layer.filter_mode);
                let layer_alpha = match time {
                    Some(f) => layer.alpha_at(f),
                    None => layer.alpha,
                } * ga_alpha;
                if blend == Blend::Opaque && layer_alpha < 0.999 {
                    blend = Blend::Alpha;
                }
                if !pass.matches(blend) {
                    continue;
                }
                let tex_id = match time {
                    Some(f) => layer.texture_at(f),
                    None => layer.texture_id,
                };
                // 没有可解析贴图的层直接跳过（队伍辉光/运行时注入的可替换贴图）。
                // 画成白色会把整棵树糊成白块——与 `render_static` 同一条纪律
                let Some(tex) = usize_of(tex_id)
                    .and_then(|i| textures.get(i))
                    .and_then(|t| t.as_ref())
                else {
                    stats.layers_without_texture += 1;
                    continue;
                };
                stats.layers_drawn += 1;
                let two_sided = layer.shading_flags & layer_flags::TWO_SIDED != 0
                    || mat.flags & mat_flags::TWO_SIDED != 0;
                // R5.7：旗标与 `render_static` 同口径（两条路径像素语义必须一致）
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
                let mut screen_v = screen_vertices(g, vp, vn, screen, shade);
                // R5.6：贴图动画（TXAN）。`time` 已是"序列内"的模型时间
                // （R4.2 的风摆就是这么喂的），所以直接拿来采样轨道
                let xform = super::uv::layer_uv(mdx, layer.texture_animation_id, time);
                if !xform.is_identity() {
                    xform.apply_to(&mut screen_v);
                    stats.layers_uv_animated += 1;
                }
                for tri_idx in g.faces.as_chunks::<3>().0 {
                    let (a, b, c) = (
                        tri_idx[0] as usize,
                        tri_idx[1] as usize,
                        tri_idx[2] as usize,
                    );
                    if a >= screen_v.len() || b >= screen_v.len() || c >= screen_v.len() {
                        continue;
                    }
                    target.triangle([screen_v[a], screen_v[b], screen_v[c]], tex, st);
                    stats.triangles_drawn += 1;
                }
            }
            if pass == Pass::Opaque && !g.faces.is_empty() {
                stats.geosets_drawn += 1;
            }
        }
    }

    // 4) 特效最后画：混合路径不写深度，与 `render_static` 同一次序
    //   （火盆的光晕要盖在自己的铁架上，不能被 z-buffer 判"在后面"）
    if let Some(f) = &fx_data {
        let mut fs = fx::FxStats::default();
        fx::draw(
            f,
            mdx,
            textures,
            view,
            screen.scale,
            screen.ox,
            screen.oy,
            target,
            &mut fs,
        );
        stats.fx_particles = fs.particles;
        stats.fx_ribbons = fs.ribbons;
        stats.fx_emitters_skipped = fs.skipped;
    }
    (stats, screen)
}

/// 自适应取景：等比缩放 + 居中，留 8% 边距（与 `render_static` 一字不差）
fn fit(lo: &[f32; 2], hi: &[f32; 2], width: u32, height: u32) -> Screen {
    let span_x = (hi[0] - lo[0]).max(1e-3);
    let span_y = (hi[1] - lo[1]).max(1e-3);
    let scale = 0.92 * (width as f32 / span_x).min(height as f32 / span_y);
    let cx = (lo[0] + hi[0]) * 0.5;
    let cy = (lo[1] + hi[1]) * 0.5;
    Screen {
        scale,
        ox: width as f32 * 0.5 - cx * scale,
        oy: height as f32 * 0.5 + cy * scale,
    }
}

fn screen_vertices(
    g: &Geoset,
    view_pts: &[[f32; 3]],
    normals: &[[f32; 3]],
    screen: Screen,
    shade: bool,
) -> Vec<Vertex> {
    let mut out = Vec::with_capacity(view_pts.len());
    for (i, p) in view_pts.iter().enumerate() {
        let uv = g.uvs.get(i).copied().unwrap_or([0.0, 0.0]);
        out.push(Vertex {
            x: p[0] * screen.scale + screen.ox,
            y: screen.oy - p[1] * screen.scale,
            z: p[2],
            u: uv[0],
            v: uv[1],
            shade: if shade {
                normals.get(i).map_or(1.0, |n| lambert(*n))
            } else {
                1.0
            },
            a: 1.0,
        });
    }
    out
}

/// 绕 Z 轴旋转一个方向（摆放的逆变换）
#[allow(clippy::disallowed_methods)]
fn rot_z(v: [f32; 3], rad: f32) -> [f32; 3] {
    if rad == 0.0 {
        return v;
    }
    let (sin, cos) = (rad.sin(), rad.cos());
    [v[0] * cos - v[1] * sin, v[0] * sin + v[1] * cos, v[2]]
}

fn normalize(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6);
    [v[0] / len, v[1] / len, v[2] / len]
}

#[cfg(test)]
mod tests;
