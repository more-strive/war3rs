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
//! - 重力沿模型 -Z，单位 u/s²
//!
//! 曾列为「v1 未接」、实际已接的三项（2026-11-06 R5.8 核账，此前注释漏更新）：
//! - **尾粒子**：`head_or_tail` 1（纯尾）与 2（头尾都有）都出图——尾份按
//!   `tail_length` 秒前的旧位置拉成拖尾条，宽度取运动方向 × 视线的侧向量。
//!   语料 1993 个发射器里 **433 个是纯尾**（只靠这条才有像素）。
//! - **UV 帧序**：`cell_span` 吃 `head_intervals[0]`（头）/`tail_intervals[0]`
//!   （尾）。`start==end` 恒取该格；否则第三字段 `repeat` 按「生命期内播几遍」
//!   解释（`<=1` 即随生命进度走一遍，`9` 即播九遍）——**不是毫秒**，见函数注释。
//! - **贴图集格**：`uv_cell(cell, rows, columns)` 把格号拆成行列——语料
//!   **777 个发射器 / 334 个模型** rows×columns>1（8×8 占 665、2×2 85、4×4 26），
//!   帧号基本都落在 `rows*columns` 内（格号 = 集内格，非贴图坐标）；23 处
//!   建筑烟囱写 `0..25` 却只声明 2×2/4×4，由 `cell_span` 钳住。
//!   飘带侧 163 条**全部 1×1**，所以沿长度整铺单格，不是欠接。
//!
//! 验收在 `model/fx_tests.rs`（合成：集格/帧序/钳位）与
//! `tests/particle_uv_corpus.rs`（真语料：计数锁 + 格号上界 + 纯尾出图）。

use w3assets::mdx::material::layer_flags;
use w3assets::mdx::particle::{ParticleBlend, ParticleEmitter};
use w3assets::mdx::{Mdx, RibbonEmitter};

use super::pose::{transform_point, Mat4, Pose, IDENTITY};
use super::tri::{Blend, LayerState, Target, Vertex};
use super::{ModelTexture, View};

/// 粒子 quad 基准边长（世界单位）——见模块注释的假设档。
///
/// **2026-11-05 校准（R5.3 岸浪带出）**：原值 16.0 是拍的，没有任何对照。
/// 拿 268 个「既有网格又有粒子」的单位/技能模型做量纲检验：粒子边长
/// （= 基准 × `segment_scaling`）与模型自身包围盒对角线之比，基准取 1.0 时
/// 中位数 0.10、p90 0.34、最大 3.47（最大的是 46 单位长的炮弹，粒子比
/// 弹体还大一圈）；取 16.0 时中位数 1.6、p90 5.4、最大 55——等于说"火焰
/// 比施法者大 5 倍"，与游戏里任何一个特效都不符。
/// 岸浪是第一个把这条错误照出来的：80 的缩放 × 16 = 1280 世界单位（10 个
/// 地块）的面片，整条河直接糊成白色。
const PARTICLE_BASE_SIZE: f32 = 1.0;
/// 飘带相机朝向的兜底轴长（方向向量退化时）
const EPS: f32 = 1e-6;

/// 采样出的一个粒子面片（模型空间四角 + 逐角 UV；绘制时才投屏幕）。
///
/// R5.1 起头/尾共用这一形状：头粒子是 billboard 方块（right/up 轴），
/// 尾粒子是沿速度方向拉伸的拖尾条（运动方向 × 视线的侧向量）。
/// 角序 `[头端左, 头端右, 尾端左, 尾端右]`，三角形 (0,1,3)/(0,3,2)。
/// `pub(crate)` 字段：W7 GPU 岸浪帧（terrain3d::gpu）直接吃四角烘
/// 3D mesh，与 fx::draw 光栅同一份采样结果
#[derive(Debug, Clone, Copy)]
pub(crate) struct ParticleQuad {
    pub(crate) corners: [[f32; 3]; 4],
    pub(crate) uvs: [[f32; 2]; 4],
    pub(crate) tint: [f32; 3],
    pub(crate) alpha: f32,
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
pub(crate) struct FxStats {
    pub particles: usize,
    pub ribbons: usize,
    /// 采样期被跳过的发射器（不可见/零发射率/无贴图）
    pub skipped: usize,
}

/// 粒子/飘带的完整采样结果（`sample` 与 `draw` 之间的总线）。
/// `pub(crate)`：W7 GPU 岸浪帧同吃这一份（模块头「两侧同一采样器」纪律）
pub(crate) struct FxSample {
    pub(crate) particles: Vec<ParticleQuad>,
    /// 每个粒子面片对应的混合模式与 TEXS 下标（与 particles 同长）
    pub(crate) particle_meta: Vec<(Blend, i32)>,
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
///
/// `outer` 是**摆放矩阵**（世界摆放：平移 + 绕 Z 朝向 + 缩放），落在这里而不是
/// 发射器节点链里：节点链算的是"粒子相对模型"的轨迹，摆放算的是"模型相对世界"
/// 的位置，两者相乘才对得上网格那条路（R5.2 把特效接进 3D 场的支点）。
/// 静态肖像路径传 [`IDENTITY`]，行为逐位不变。
pub(crate) fn sample(
    mdx: &Mdx,
    pose: Option<&Pose>,
    frame: f32,
    view: &View,
    outer: &Mat4,
) -> FxSample {
    let mut out = FxSample {
        particles: Vec::new(),
        particle_meta: Vec::new(),
        ribbons: Vec::new(),
        ribbon_meta: Vec::new(),
        bounds: ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]),
        stats: FxStats::default(),
    };
    for e in &mdx.particles {
        sample_emitter(mdx, pose, frame, e, view, outer, &mut out);
    }
    for r in &mdx.ribbons {
        sample_ribbon(mdx, pose, frame, r, view, outer, &mut out);
    }
    out
}

/// 四角过摆放矩阵（模型空间 → 世界空间）。逐点乘 4 次，比在发射器里做省事：
/// 头/尾/飘带三处入队点共用同一个漏斗
fn place_quad(outer: &Mat4, corners: [[f32; 3]; 4]) -> [[f32; 3]; 4] {
    [
        transform_point(outer, corners[0]),
        transform_point(outer, corners[1]),
        transform_point(outer, corners[2]),
        transform_point(outer, corners[3]),
    ]
}

/// 把一个**世界空间**点扩进投影包围盒（摆放变换在调用点做，见 [`place_quad`]）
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
    outer: &Mat4,
    out: &mut FxSample,
) {
    if e.visible_at(frame) <= 0.002 || e.squirt != 0 {
        // 一次性喷射（squirt）不走稳态环——它是事件触发型，等事件链来点名
        out.stats.skipped += 1;
        return;
    }
    // headOrTail：0 只头 1 只尾 2 都有（语料：纯尾 716 / 带尾 1037 / 3790）
    let draw_head = e.head_or_tail != 1;
    let draw_tail = e.head_or_tail != 0;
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
        // 弹道位置（秒）：origin + dir·speed·t − ½·g·t²（模型空间，g 沿 −Z）
        let pos = |t: f32| {
            let t = t.max(0.0);
            [
                origin[0] + rot_dir[0] * speed * t,
                origin[1] + rot_dir[1] * speed * t,
                origin[2] + rot_dir[2] * speed * t - 0.5 * gravity * t * t,
            ]
        };
        let half = PARTICLE_BASE_SIZE * e.segment_scaling[seg].max(0.0) * 0.5;
        let tint = e.segment_colors[seg];

        if draw_head {
            let c = pos(age);
            let (cu, cv, cw, ch) = cell_span(e.head_intervals[0], t, e.rows, e.columns);
            let (r, u) = (view.right, view.up);
            let corners = [
                [
                    c[0] - r[0] * half - u[0] * half,
                    c[1] - r[1] * half - u[1] * half,
                    c[2] - r[2] * half - u[2] * half,
                ],
                [
                    c[0] + r[0] * half - u[0] * half,
                    c[1] + r[1] * half - u[1] * half,
                    c[2] + r[2] * half - u[2] * half,
                ],
                [
                    c[0] - r[0] * half + u[0] * half,
                    c[1] - r[1] * half + u[1] * half,
                    c[2] - r[2] * half + u[2] * half,
                ],
                [
                    c[0] + r[0] * half + u[0] * half,
                    c[1] + r[1] * half + u[1] * half,
                    c[2] + r[2] * half + u[2] * half,
                ],
            ];
            push_quad(
                out,
                view,
                outer,
                corners,
                cu,
                cv,
                cw,
                ch,
                tint,
                alpha,
                blend_of(e.blend),
                e.texture_id,
            );
        }
        if draw_tail && e.tail_length > 0.0 {
            // 尾粒子：头端在此刻位置，尾端在 tail_length 秒之前的位置——
            // 沿运动方向拉伸的拖尾条，侧向量 = 运动 × 视线（面向相机）
            let head = pos(age);
            let tail = pos(age - e.tail_length);
            let motion = [head[0] - tail[0], head[1] - tail[1], head[2] - tail[2]];
            let mlen =
                (motion[0] * motion[0] + motion[1] * motion[1] + motion[2] * motion[2]).sqrt();
            if mlen > 1e-4 {
                let side = normalize(cross(motion, view.fwd));
                let (cu, cv, cw, ch) = cell_span(e.tail_intervals[0], t, e.rows, e.columns);
                let corners = [
                    [
                        head[0] + side[0] * half,
                        head[1] + side[1] * half,
                        head[2] + side[2] * half,
                    ],
                    [
                        head[0] - side[0] * half,
                        head[1] - side[1] * half,
                        head[2] - side[2] * half,
                    ],
                    [
                        tail[0] + side[0] * half,
                        tail[1] + side[1] * half,
                        tail[2] + side[2] * half,
                    ],
                    [
                        tail[0] - side[0] * half,
                        tail[1] - side[1] * half,
                        tail[2] - side[2] * half,
                    ],
                ];
                // u 沿拖尾方向铺整个集格（头端 u0、尾端 u1），v 跨宽度
                let uvs = [[cu, cv], [cu, cv + ch], [cu + cw, cv], [cu + cw, cv + ch]];
                let corners = place_quad(outer, corners);
                for c in corners {
                    extend(&mut out.bounds, view, c);
                }
                out.particles.push(ParticleQuad {
                    corners,
                    uvs,
                    tint,
                    alpha,
                });
                out.particle_meta.push((blend_of(e.blend), e.texture_id));
            }
        }
    }
}

/// 头粒子的 billboard 方块入队（角 UV 按集格四角）
#[allow(clippy::too_many_arguments)]
fn push_quad(
    out: &mut FxSample,
    view: &View,
    outer: &Mat4,
    corners: [[f32; 3]; 4],
    cu: f32,
    cv: f32,
    cw: f32,
    ch: f32,
    tint: [f32; 3],
    alpha: f32,
    blend: Blend,
    tex: i32,
) {
    let corners = place_quad(outer, corners);
    for c in corners {
        extend(&mut out.bounds, view, c);
    }
    let uvs = [[cu, cv + ch], [cu + cw, cv + ch], [cu, cv], [cu + cw, cv]];
    out.particles.push(ParticleQuad {
        corners,
        uvs,
        tint,
        alpha,
    });
    out.particle_meta.push((blend, tex));
}

fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn normalize(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6);
    [v[0] / len, v[1] / len, v[2] / len]
}

/// UV 集动画：`[start, end, repeat]`——集格从 start 走到 end。
///
/// **`repeat` 是「生命期内的循环次数」，不是毫秒周期**（2026-11-06 R5.8 实测定案）：
/// 全语料 1993 个发射器的第三字段只取 `{1:1894, 2:23, 4:1, 6:29, 9:46}`——若按
/// 毫秒理解，1 ms/帧等于 1000 fps，且 862 个「跨度>0」的发射器会算出
/// `(age_ms % 1)/1 ≈ 0`，永远停在首帧（火焰不卷、辉光不闪）。按「播几遍」解释时
/// `repeat==1` 与「随生命进度走一遍」完全同解，语料里占 92%，两种读法在该档一致，
/// 分歧只出现在 rep=2/4/6/9 的 99 个发射器上（6/9 那两组的跨度恰好是 3，即
/// 4 帧贴图播 6/9 遍）。真机截图对照前记假设档。
///
/// 另有一条数据兜底：23 个建筑烟囱（`CentaurTent`/`Tent`/`HarpyNest` 等）写着
/// `0..25` 却只声明 2×2 / 4×4 集——帧号越出集外。这里按 `rows*columns-1` 钳住，
/// 否则采样会跑到贴图外面（语料实测 23 处，见 `tests/particle_uv_corpus.rs`）。
fn cell_span(iv: [u32; 3], t01: f32, rows: u32, columns: u32) -> (f32, f32, f32, f32) {
    let (start, end, repeat) = (iv[0], iv[1], iv[2]);
    let span = end.saturating_sub(start);
    let t = t01.clamp(0.0, 1.0);
    let cell = if span == 0 {
        start
    } else {
        // 循环次数 ≤1 时走「整条命一遍」（端点必须能落到 end，不能用 fract）
        let cycles = repeat.max(1) as f32;
        let p = if cycles <= 1.0 {
            t
        } else {
            (t * cycles).fract()
        };
        start + (p * span as f32).round().clamp(0.0, span as f32) as u32
    };
    // 越界帧号钳进集内：越界是素材数据问题，不该变成采样到贴图外
    let cells = (rows.max(1)).saturating_mul(columns.max(1));
    uv_cell(cell.min(cells.saturating_sub(1)), rows, columns)
}

fn sample_ribbon(
    mdx: &Mdx,
    pose: Option<&Pose>,
    frame: f32,
    r: &RibbonEmitter,
    view: &View,
    outer: &Mat4,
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
        // 角序与 [`RibbonSeg::corners`] 一致：[a+侧, a−侧, b−侧, b+侧]
        let corners = place_quad(
            outer,
            [
                [a[0] + side_a[0], a[1] + side_a[1], a[2] + side_a[2]],
                [a[0] - side_b[0], a[1] - side_b[1], a[2] - side_b[2]],
                [b[0] - side_b[0], b[1] - side_b[1], b[2] - side_b[2]],
                [b[0] + side_a[0], b[1] + side_a[1], b[2] + side_a[2]],
            ],
        );
        for c in corners {
            extend(&mut out.bounds, view, c);
        }
        out.ribbons.push(RibbonSeg {
            corners,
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
    // 粒子：头（billboard 方块）与尾（速度向拖尾条）共用四角绘制
    for (q, &(blend, tex_id)) in sample.particles.iter().zip(&sample.particle_meta) {
        let Some(tex) = (tex_id >= 0)
            .then(|| textures.get(tex_id as usize))
            .flatten()
            .and_then(|t| t.as_ref())
        else {
            continue;
        };
        let mut v: [Vertex; 4] = std::array::from_fn(|i| {
            let mut sv = to_screen(q.corners[i]);
            sv.u = q.uvs[i][0];
            sv.v = q.uvs[i][1];
            sv
        });
        // 角序 [头端左, 头端右, 尾端左, 尾端右]：对角切分与网格同款
        v.swap(1, 2); // → [左下, 左上, 右下, 右上] 的屏幕序
                      // 粒子自带 alpha/染色，材质层旗标不适用；顶点 shade 恒 1（不吃光照）
        let st = LayerState {
            blend,
            alpha: q.alpha,
            tint: q.tint,
            two_sided: true,
            ..LayerState::default()
        };
        target.triangle([v[0], v[2], v[3]], tex, st);
        target.triangle([v[0], v[3], v[1]], tex, st);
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
            // 飘带层与网格层是同一份材质层记录，旗标同口径
            let st = LayerState {
                blend,
                alpha: a,
                tint: seg.tint,
                two_sided: true,
                unshaded: layer.shading_flags & layer_flags::UNSHADED != 0,
                unfogged: layer.shading_flags & layer_flags::UNFOGGED != 0,
                depth_test: layer.shading_flags & layer_flags::NO_DEPTH_TEST == 0,
                depth_write: layer.shading_flags & layer_flags::NO_DEPTH_WRITE == 0,
            };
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
            target.triangle([v0, v1, v2], tex, st);
            target.triangle([v0, v2, v3], tex, st);
        }
        stats.ribbons += 1;
    }
}

#[cfg(test)]
#[path = "fx_tests.rs"]
mod fx_tests;
