//! 特效采样与绘制（R5）：PRE2 粒子 + RIBB 飘带 → 混合趟的面片。
//!
//! **「不自播」纪律的落点**：本模块只回答「时刻 t 长什么样」——`t` 由调用方
//! 给（CLI 的 `--sequence --time`，或未来的服务器事件链）。EVTS 的事件对象在
//! `w3assets` 侧只提供时刻表（`fires_between`），触发权不归渲染层。
//!
//! 采样是**纯函数**：粒子用「稳态环」——第 k 个粒子的年龄
//! `age = (t + k/rate) mod (N/rate)`，只画 `age ≤ life_span` 的；方向/落点由
//! FNV-1a(object_id, k) 哈希派生。同一帧两次采样逐位相同，无随机态。
//!
//! 假设档（真机截图对照前记档，都是一处常量/一个分支）：
//! - 粒子 quad 基准尺寸 `PARTICLE_BASE_SIZE`：PRE2 静态块**没有**尺寸字段
//!   （171 B 已被字段清单填满），基准尺寸 × `segment_scaling` 按生命三段取值
//! - 发射轴 = 节点局部 +Z（MDL 竖轴），锥半角 = latitude 度
//! - 重力沿模型 -Z，单位 u/s²；尾粒子（headOrTail 1/2 的 tail 份）v1 不画
//! - UV 集取 `head_intervals[0]` 的 start 槽（动画帧序 v1 未接）
//! - 飘带按段龄线性淡出；贴图沿长度整铺（rows/columns 分格 v1 未接）

use w3assets::mdx::particle::{ParticleBlend, ParticleEmitter};
use w3assets::mdx::{Mdx, RibbonEmitter};

use super::pose::{transform_point, Mat4, Pose, IDENTITY};
use super::tri::{Blend, Target, Vertex};
use super::{ModelTexture, View};

/// 粒子 quad 基准边长（世界单位）——见模块注释的假设档
const PARTICLE_BASE_SIZE: f32 = 16.0;
/// 飘带相机朝向的兜底轴长（方向向量退化时）
const EPS: f32 = 1e-6;

/// 采样出的一个粒子面片（模型空间；绘制时才投屏幕）
#[derive(Debug, Clone, Copy)]
struct ParticleQuad {
    center: [f32; 3],
    half: f32,
    tint: [f32; 3],
    alpha: f32,
    /// UV 集左上角（uv 右下角由集宽高推）
    cell_u: f32,
    cell_v: f32,
    cell_w: f32,
    cell_h: f32,
}

/// 采样出的一条飘带段（模型空间四角 + 着色参数）
#[derive(Debug, Clone, Copy)]
struct RibbonSeg {
    corners: [[f32; 3]; 4],
    tint: [f32; 3],
    alpha: f32,
    u0: f32,
    u1: f32,
}

/// 特效层统计（进 [`super::Stats`]）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct FxStats {
    pub particles: usize,
    pub ribbons: usize,
    /// 采样期被跳过的发射器（不可见/零发射率/无贴图）
    pub skipped: usize,
}

/// 粒子/飘带的完整采样结果（`sample` 与 `draw` 之间的总线）
pub(super) struct FxSample {
    particles: Vec<ParticleQuad>,
    /// 每个粒子面片对应的混合模式与 TEXS 下标（与 particles 同长）
    particle_meta: Vec<(Blend, i32)>,
    ribbons: Vec<RibbonSeg>,
    /// 每条飘带段对应的（材质下标, 层透明度）；绘制时展开材质层
    ribbon_meta: Vec<(i32, f32)>,
    /// 采样面片的投影包围盒（纯特效模型的取景依据）
    pub bounds: ([f32; 2], [f32; 2]),
    pub stats: FxStats,
}

/// FNV-1a：确定性哈希（与模拟层的 tick 哈希同族，但这里只为派生伪随机）
fn fnv(seed: u64, bytes: &[u8]) -> u64 {
    let mut h = seed;
    for b in bytes {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// 从哈希流里取 [0,1) 均匀值
fn unit(h: &mut u64) -> f32 {
    *h = fnv(*h, &[0x9e]);
    ((*h >> 11) as f32) / (1u64 << 53) as f32
}

/// 发射器（或其父）的世界矩阵。
///
/// 父解析按 **object_id 反查**而非下标推算：探针实证父只指向 BONE|HELP、
/// 同类发射器或根（3286 模型零例外），未解析对象（LITE/ATCH）不需要处理。
fn object_world(mdx: &Mdx, pose: Option<&Pose>, object_id: i32, depth: usize, frame: f32) -> Mat4 {
    if depth > 8 {
        return IDENTITY;
    }
    let (base, parent_id) = if let Some(i) = mdx.nodes.iter().position(|n| n.object_id == object_id)
    {
        // 骨骼/辅助节点：姿势层已算好世界矩阵（含 billboard/继承旗标）
        let world = pose.and_then(|p| p.matrix(i).copied());
        return world.unwrap_or(IDENTITY);
    } else if let Some(e) = mdx
        .particles
        .iter()
        .find(|e| e.base.object_id == object_id)
        .map(|e| (&e.base, e.base.parent_id))
    {
        e
    } else if let Some(e) = mdx
        .ribbons
        .iter()
        .find(|e| e.base.object_id == object_id)
        .map(|e| (&e.base, e.base.parent_id))
    {
        e
    } else {
        return IDENTITY;
    };
    let local = local_matrix(mdx, base, object_id, frame);
    let parent = if parent_id < 0 {
        IDENTITY
    } else {
        object_world(mdx, pose, parent_id, depth + 1, frame)
    };
    super::pose::mul(&parent, &local)
}

/// 节点局部矩阵：`T(pivot)·T(trans)·R·S·T(-pivot)`（与姿势层同式）
fn local_matrix(mdx: &Mdx, base: &w3assets::mdx::NodeBase, object_id: i32, frame: f32) -> Mat4 {
    let pivot = mdx
        .pivots
        .get(object_id.max(0) as usize)
        .copied()
        .unwrap_or([0.0, 0.0, 0.0]);
    let t = base.translation.eval(frame).unwrap_or([0.0, 0.0, 0.0]);
    let r = base.rotation.eval(frame).unwrap_or([0.0, 0.0, 0.0, 1.0]);
    let s = base.scaling.eval(frame).unwrap_or([1.0, 1.0, 1.0]);
    super::pose::node_local(pivot, t, r, s)
}

/// 特效采样入口。`frame` 为模型毫秒时间；`pose` 为同帧姿势（飘带要用）。
pub(super) fn sample(mdx: &Mdx, pose: Option<&Pose>, frame: f32, view: &View) -> FxSample {
    let mut out = FxSample {
        particles: Vec::new(),
        particle_meta: Vec::new(),
        ribbons: Vec::new(),
        ribbon_meta: Vec::new(),
        bounds: ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]),
        stats: FxStats::default(),
    };
    for e in &mdx.particles {
        sample_emitter(mdx, pose, frame, e, view, &mut out);
    }
    for r in &mdx.ribbons {
        sample_ribbon(mdx, pose, frame, r, view, &mut out);
    }
    out
}

/// 把一个模型空间点扩进投影包围盒
fn extend(bounds: &mut ([f32; 2], [f32; 2]), view: &View, p: [f32; 3]) {
    let q = view.project(p);
    bounds.0[0] = bounds.0[0].min(q[0]);
    bounds.0[1] = bounds.0[1].min(q[1]);
    bounds.1[0] = bounds.1[0].max(q[0]);
    bounds.1[1] = bounds.1[1].max(q[1]);
}

/// 这里用了 `sin/cos`，与 `model.rs::View::new` 同一先例：确定性纪律管的是
/// 模拟层，渲染不承担（w3render 的 crate 注释有整段说明）。
#[allow(clippy::disallowed_methods)]
#[allow(clippy::too_many_arguments)]
fn sample_emitter(
    mdx: &Mdx,
    pose: Option<&Pose>,
    frame: f32,
    e: &ParticleEmitter,
    view: &View,
    out: &mut FxSample,
) {
    if e.visible_at(frame) <= 0.002 || e.squirt != 0 {
        // 一次性喷射（squirt）不走稳态环——它是事件触发型，等事件链来点名
        out.stats.skipped += 1;
        return;
    }
    if e.head_or_tail == 1 {
        // 纯尾粒子：v1 不画（headOrTail 1/2 时尾份也暂缺，记档）
        out.stats.skipped += 1;
        return;
    }
    let rate = e.emission_at(frame);
    let life = e.life_span;
    if rate <= 0.0 || life <= 0.0 {
        out.stats.skipped += 1;
        return;
    }
    let n = ((rate * life).ceil() as usize).clamp(1, w3assets::mdx::particle::MAX_PARTICLES);
    let dt = 1.0 / rate;
    let cycle = n as f32 * dt;
    let t_sec = frame / 1000.0;
    let world = object_world(mdx, pose, e.base.object_id, 0, frame);
    let speed = e.speed_at(frame);
    let latitude = e.latitude_at(frame).clamp(0.0, 180.0).to_radians();
    let gravity = e.gravity_at(frame);
    let width = e.width_at(frame);
    let length = e.length_at(frame);
    // UV 集矩形（rows/columns 图集；cell 越界按全集兜底）
    let (cell_u, cell_v, cell_w, cell_h) = uv_cell(e.head_intervals[0][0], e.rows, e.columns);

    for k in 0..n {
        let age = (t_sec + k as f32 * dt) % cycle;
        if age > life {
            continue;
        }
        let mut h = fnv(0xcbf2_9ce4_8422_2325, &e.base.object_id.to_le_bytes());
        h = fnv(h, &(k as u32).to_le_bytes());
        let u1 = unit(&mut h);
        let u2 = unit(&mut h);
        let u3 = unit(&mut h);
        let u4 = unit(&mut h);

        // 生命三段（假设档：等分；timeMiddle 参与 v2）
        let t = (age / life).clamp(0.0, 1.0);
        let seg = ((t * 3.0) as usize).min(2);
        let fade = 1.0 - t;
        let alpha = e.segment_alphas[seg] as f32 / 255.0 * fade.max(0.0);
        if alpha <= 0.004 {
            continue;
        }

        // 发射区（宽×长的局部矩形）+ 锥向速度，过世界矩阵。
        // 位置基准是 **pivot 而非原点**：局部式 T(pivot)·…·T(-pivot) 只在 pivot
        // 点抵消，乘原点会让 KGRT 把 -pivot（可达千单位）甩出模型宇宙
        // （RainOfFire 的坠星拖尾首刀实证）。
        let pivot = mdx
            .pivots
            .get(e.base.object_id.max(0) as usize)
            .copied()
            .unwrap_or([0.0, 0.0, 0.0]);
        let area = [
            pivot[0] + width * (u3 - 0.5),
            pivot[1] + length * (u4 - 0.5),
            pivot[2],
        ];
        let theta = u1 * std::f32::consts::TAU;
        let phi = u2 * latitude;
        let sin_phi = phi.sin();
        let dir = [sin_phi * theta.cos(), sin_phi * theta.sin(), phi.cos()];
        let origin = transform_point(&world, area);
        let rot_dir = super::pose::transform_dir(&world, dir);
        let dist = speed * age;
        let center = [
            origin[0] + rot_dir[0] * dist,
            origin[1] + rot_dir[1] * dist,
            origin[2] + rot_dir[2] * dist - 0.5 * gravity * age * age,
        ];
        extend(&mut out.bounds, view, center);
        out.particles.push(ParticleQuad {
            center,
            half: PARTICLE_BASE_SIZE * e.segment_scaling[seg].max(0.0) * 0.5,
            tint: e.segment_colors[seg],
            alpha,
            cell_u,
            cell_v,
            cell_w,
            cell_h,
        });
        out.particle_meta.push((blend_of(e.blend), e.texture_id));
    }
}

fn sample_ribbon(
    mdx: &Mdx,
    pose: Option<&Pose>,
    frame: f32,
    r: &RibbonEmitter,
    view: &View,
    out: &mut FxSample,
) {
    if r.visible_at(frame) <= 0.002 || r.emission_rate == 0 || r.life_span <= 0.0 {
        out.stats.skipped += 1;
        return;
    }
    let Some(pose) = pose else {
        // 绑定姿势没有运动历史，飘带退化成零长——不画
        out.stats.skipped += 1;
        return;
    };
    let rate = r.emission_rate as f32;
    let count = ((rate * r.life_span) as usize).clamp(2, w3assets::mdx::ribbon::MAX_SEGMENTS);
    let above = r.height_above_at(frame);
    let below = r.height_below_at(frame);
    let alpha = r.alpha_at(frame);
    let tint = r.color_at(frame);

    // 脊线：过去 count 个等距时刻的挂点世界位置（逐时刻采姿势——离线渲染付得起）
    let mut spine = Vec::with_capacity(count + 1);
    for i in 0..=count {
        let t = frame - i as f32 / rate * 1000.0;
        let world = object_world(mdx, Some(pose), r.base.object_id, 0, t);
        let pivot = mdx
            .pivots
            .get(r.base.object_id.max(0) as usize)
            .copied()
            .unwrap_or([0.0, 0.0, 0.0]);
        spine.push(transform_point(&world, pivot));
    }

    for i in 0..count {
        let a = spine[i];
        let b = spine[i + 1];
        let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        if len < EPS {
            continue;
        }
        let fade = 1.0 - (i as f32 / count as f32);
        let seg_alpha = alpha * fade;
        if seg_alpha <= 0.004 {
            continue;
        }
        let (side_a, side_b) = ribbon_sides(d, len, above, below);
        for c in [
            [a[0] + side_a[0], a[1] + side_a[1], a[2] + side_a[2]],
            [b[0] + side_a[0], b[1] + side_a[1], b[2] + side_a[2]],
            [a[0] - side_b[0], a[1] - side_b[1], a[2] - side_b[2]],
            [b[0] - side_b[0], b[1] - side_b[1], b[2] - side_b[2]],
        ] {
            extend(&mut out.bounds, view, c);
        }
        out.ribbons.push(RibbonSeg {
            corners: [
                [a[0] + side_a[0], a[1] + side_a[1], a[2] + side_a[2]],
                [a[0] - side_b[0], a[1] - side_b[1], a[2] - side_b[2]],
                [b[0] - side_b[0], b[1] - side_b[1], b[2] - side_b[2]],
                [b[0] + side_a[0], b[1] + side_a[1], b[2] + side_a[2]],
            ],
            tint,
            alpha: seg_alpha,
            u0: 1.0 - i as f32 / count as f32,
            u1: 1.0 - (i + 1) as f32 / count as f32,
        });
        out.ribbon_meta.push((r.material_id, 1.0));
    }
}

/// 飘带段的两侧偏移：段方向 × 视线方向的单位向量，各乘上方/下方高度
fn ribbon_sides(d: [f32; 3], len: f32, above: f32, below: f32) -> ([f32; 3], [f32; 3]) {
    // 视线方向由调用方注入不便，正交静帧下用固定的模型 +Z 做叉积轴即可：
    // 飘带始终"竖着"面向斜上方的相机，与原版观感一致（假设档）。
    let nd = [d[0] / len, d[1] / len, d[2] / len];
    let side = [
        -nd[1], // nd × (0,0,1) = (nd.y·1 - 0, 0 - nd.x·1, 0) 的归一化形
        nd[0], 0.0,
    ];
    let sl = (side[0] * side[0] + side[1] * side[1]).sqrt().max(EPS);
    let s = [side[0] / sl, side[1] / sl, 0.0];
    (
        [s[0] * above, s[1] * above, s[2] * above],
        [s[0] * below, s[1] * below, s[2] * below],
    )
}

/// PRE2 混合模式 → 光栅混合路径
fn blend_of(mode: ParticleBlend) -> Blend {
    match mode {
        ParticleBlend::Blend => Blend::Alpha,
        ParticleBlend::Additive => Blend::Add,
        ParticleBlend::Modulate => Blend::Modulate,
        ParticleBlend::Modulate2x => Blend::Modulate2x,
        ParticleBlend::AlphaKey => Blend::Opaque,
        ParticleBlend::Other(_) => Blend::Alpha,
    }
}

/// 图集单元矩形（越界 cell 按全集兜底）
fn uv_cell(cell: u32, rows: u32, columns: u32) -> (f32, f32, f32, f32) {
    let (rows, columns) = (rows.max(1), columns.max(1));
    let c = (cell % columns) as f32;
    let r = (cell / columns) as f32;
    let w = 1.0 / columns as f32;
    let h = 1.0 / rows as f32;
    (c * w, r * h, w, h)
}

/// 绘制：把采样结果投进画布（混合路径，不写深度——特效不挡后面的几何）
#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    sample: &FxSample,
    mdx: &Mdx,
    textures: &[Option<ModelTexture>],
    view: &View,
    scale: f32,
    ox: f32,
    oy: f32,
    target: &mut Target,
    stats: &mut FxStats,
) {
    let to_screen = |p: [f32; 3]| {
        let q = view.project(p);
        Vertex {
            x: q[0] * scale + ox,
            y: oy - q[1] * scale,
            z: q[2],
            u: 0.0,
            v: 0.0,
            shade: 1.0,
            a: 1.0,
        }
    };
    // 粒子：面向相机的 quad
    for (q, &(blend, tex_id)) in sample.particles.iter().zip(&sample.particle_meta) {
        let Some(tex) = (tex_id >= 0)
            .then(|| textures.get(tex_id as usize))
            .flatten()
            .and_then(|t| t.as_ref())
        else {
            continue;
        };
        let half = q.half;
        let (r, u) = (view.right, view.up);
        let corner = |a: f32, b: f32, uv: [f32; 2]| {
            let mut v = to_screen([
                q.center[0] + (r[0] * a + u[0] * b) * half,
                q.center[1] + (r[1] * a + u[1] * b) * half,
                q.center[2] + (r[2] * a + u[2] * b) * half,
            ]);
            v.u = uv[0];
            v.v = uv[1];
            v
        };
        let (cu, cv, cw, ch) = (q.cell_u, q.cell_v, q.cell_w, q.cell_h);
        let v00 = corner(-1.0, 1.0, [cu, cv]);
        let v10 = corner(1.0, 1.0, [cu + cw, cv]);
        let v01 = corner(-1.0, -1.0, [cu, cv + ch]);
        let v11 = corner(1.0, -1.0, [cu + cw, cv + ch]);
        target.triangle([v00, v10, v11], tex, blend, q.alpha, q.tint, true);
        target.triangle([v00, v11, v01], tex, blend, q.alpha, q.tint, true);
        stats.particles += 1;
    }
    // 飘带：走材质层（混合/贴图/层透明度与网格同一条路）
    for (seg, &(material_id, layer_alpha)) in sample.ribbons.iter().zip(&sample.ribbon_meta) {
        let Some(mat) = (material_id >= 0)
            .then(|| mdx.materials.get(material_id as usize))
            .flatten()
        else {
            continue;
        };
        for layer in &mat.layers {
            let Some(tex) = (layer.texture_id >= 0)
                .then(|| textures.get(layer.texture_id as usize))
                .flatten()
                .and_then(|t| t.as_ref())
            else {
                continue;
            };
            let blend = super::blend_of(layer.filter_mode);
            let a = seg.alpha * layer_alpha * layer.alpha;
            let c = [to_screen(seg.corners[0]), to_screen(seg.corners[1])];
            let d = [to_screen(seg.corners[3]), to_screen(seg.corners[2])];
            let (u0, u1) = (seg.u0, seg.u1);
            let with_uv = |mut v: Vertex, u: f32, vv: f32| {
                v.u = u;
                v.v = vv;
                v
            };
            let v0 = with_uv(c[0], u0, 0.0);
            let v1 = with_uv(c[1], u0, 1.0);
            let v2 = with_uv(d[0], u1, 1.0);
            let v3 = with_uv(d[1], u1, 0.0);
            target.triangle([v0, v1, v2], tex, blend, a, seg.tint, true);
            target.triangle([v0, v2, v3], tex, blend, a, seg.tint, true);
        }
        stats.ribbons += 1;
    }
}
