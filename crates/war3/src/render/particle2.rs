//! 粒子发射器 2（PRE2 / `CParticleEmitter2` / `CPlaneParticleEmitter`）模拟与 GPU 渲染（E-0322 契约 C1–C5）。
//!
//! 证据来源：`docs/evidence/e0322.md`（探针 `evidence/parsers/probe_e0322_pre2_particles.py` 80/80 PASS，
//! 摘要 `evidence/summaries/e0322-pre2-particles.txt` 双跑同 sha256 `e72e7ed4…88a806`）。
//!
//! - **C1 字段与状态**：`ParticleEmitter2` 171B 尾（`0x6f836840` 解析体：`floats8[6]=width`、
//!   `floats8[7]=length`、`segmentColor` 文件域 RGB 序）与安装体 `0x6f13e0f0`（`filter_mode 0..4 →`
//!   设备混合档 `{2,3,4,5,1}` 与状态旗标 `{0x8,0xa,0xa,0xa,0x0}`；`node_flags` 位 `0x8000..0x100000`）。
//! - **C2 确定性模拟**：8 条 `KP2*` 轨采样（含 `squirt` 上升沿门）、节点世界矩阵右乘 `R_z(+π/2)`
//!   （`0x6f77dcaf`）、61 词 Storm PRNG（`0x6f964e48` 表、`0x6f1ae7e0`/`0x6f199400`）、
//!   `dt ∈ [0, 0.5]` 与 `2^-22` 零步门、重力积分 `0x6f19dde0` 与 `CPlaneParticleEmitter::EmitParticle` `0x6f19f640`。
//! - **C3 插值与网格**：双生命段 `0x6f1a1040`（`u=u_raw*0.99+0.005`）、`SortPrimitivesFarZ` 远→近
//!   排序（左手视空间 `look_at_d3d_z_up` Z 降序 ≡ `0x6f19d7f0`/`0x6f19d6c0` 大根堆）、Head Billboard /
//!   Head XYQuad / Tail 四边形顶点与 `(0,1,2),(3,2,1)` 索引生成 `0x6f19e1d0`。
//! - **C4 GPU 绘制**：与模型几何集共享同一深度缓冲，在几何集之后按 `(priority_plane, 声明序)` 绘制；
//!   遵循 E-0303/E-0234 混合档与深度写门，非 `Unfogged` 且非加色/调制档施加同源场景雾（只混 RGB）。
//! - **E-0326 增补三承载（2026-12-10 PRE2DT-W 消费·R-EV3-1..3）**：dt 生产轨录
//!   [`AnimDtProducer`]＝`FUN_6f77a1e0` 转录（`(now−last)×scale`、bit5 squirt 自清零支、
//!   bit3 步门、写带门 bit7 内 ×0.001f）；序列钟＝KPEV/KP2 采样时间=序列带区间时间
//!   （`FUN_6f77d350` 尾段 `[anim+0x58]`→×0x8c+`[owner+0x18]` 序列记录带→轨区间
//!   `[seqrec+0]..[+4]`→`FUN_6f77a720`；序列步 `FUN_6f77ba30` wrap/loop 门——采样
//!   载体 [`crate::render::anima::SeqTime`]，激活面沿留）；纹理施加=`[+0x18c]` 纹理
//!   引用＋24B 渲染态 `[+0x16c..0x183]`（[`Particle2Desc::render_state_record`]
//!   单源），replaceable_id 安装体零消费。

use std::borrow::Cow;
use std::collections::HashMap;

use crate::model::{KeyTrackF32, MdlxModel, ParticleEmitter2};
use crate::render::anima::{frame_ranges, sample_scalar, SeqTime, TrackRange, Xform, IDENTITY};
use crate::render::device::submitband::{blend_pair_e0234, ALPHA_REF_E0234};
use crate::render::model3d::{mat_mul, Mat4, TexturePayload};
use crate::render::model_shading::{
    select_lights_e0304, vertex_light_e0304, EngineLight, SceneFog, LIGHT_CAP_E0304,
};
use crate::render::wgpu;
use crate::script_runtime::jass_rng::TableRng;

/// 61 词 Storm 粒子 PRNG 表（`Game.dll` `@0x6f964e48`，244B sha256 `6f63efe3…1e67eed`）
/// ——单源随机表 [`crate::script_runtime::jass_rng::RNG_TABLE`]（64 词）的前缀视图。
pub const RNG_TABLE_E0322: [u32; 61] = {
    let mut prefix = [0u32; 61];
    let mut i = 0;
    while i < 61 {
        prefix[i] = crate::script_runtime::jass_rng::RNG_TABLE[i];
        i += 1;
    }
    prefix
};

/// `0x6f95a884` = `2^-22`（零 dt 门与 XYQuad 基退化门）。
pub const EPS_2_NEG_22: f32 = 2.384_185_8e-7;
/// `0x6f950d88` = `0.5`（单步 dt 上限，秒）。
pub const DT_CAP_SECS: f32 = 0.5;
/// `0x6f964ce0` = `1.15`（粒子池容量系数 `rate * 1.15 * lifespan`）。
pub const POOL_CAPACITY_FACTOR: f32 = 1.15;
/// 安全上限（防止异常模型大发射率×长寿命 OOM）。
const MAX_PARTICLES_PER_EMITTER: usize = 16_384;

// ── 子模块注记：PRE2 粒子按职责分文件承载（2026-12-11 第三轮拆分班）——anim_dt（dt 生产轨录）、
// rng（Storm PRNG）、desc（filterMode/headOrTail/segment/键轨槽/PRE2 旗标/发射器描述）、
// emitter（发射器运行态 impl）、system（全发射器系统 impl 与池容量/矩阵小工具）、
// gpu（wgpu 粒子通道）；根常量、基准 UV/角/旋转矩阵、发射器与系统结构体留根（私有字段可见域不变）；
// 对外路径经 glob 再导出零变更；下沉一层后原私有项改 `pub(super)`（原 particle2 内私有等价） ──
mod anim_dt;
mod desc;
mod emitter;
mod gpu;
mod rng;
mod system;

pub use anim_dt::*;
pub use desc::*;
pub use gpu::*;
pub use rng::*;
pub use system::*;
/// 基准 UV 表（`0x6fb68a00`）。
const BASE_UVS: [[f32; 2]; 4] = [[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]];
/// 基准角点表（`0x6fb68a2c`）。
const BASE_CORNERS: [[f32; 2]; 4] = [[-1.0, 1.0], [-1.0, -1.0], [1.0, 1.0], [1.0, -1.0]];
/// 绕 Z 轴 `+π/2` 右手旋转矩阵（列主序，`0x6f77dcaf` 调 `0x6f1aae00` 产物）。
const ROT_Z_POS_90: Mat4 = [
    0.0, 1.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];
/// `CPlaneParticleEmitter` 运行期实例（E-0322 C2/C3）。
#[derive(Debug, Clone)]
pub struct Particle2Emitter {
    pub desc: Particle2Desc,
    pub rng: StormRng,
    pub particles: Vec<Particle2Instance>,
    pub capacity: usize,
    pub emit_accum: f32,
    pub prev_rate: f32,
    pub squirt_pending: bool,
    pub visible: bool,
    pub emit_enabled: bool,
    pub speed: f32,
    pub variation: f32,
    pub latitude_rad: f32,
    pub longitude_rad: f32,
    pub gravity: f32,
    pub emission_rate: f32,
    pub width: f32,
    pub length: f32,
    /// 全局粒子密度系数（`0x6f199e10` / `[0x6fb689ec]`，E-0326 增补一；未应用偏好初值 `1.0f`）。
    pub density_scale: f32,
    /// 当前节点世界矩阵右乘 `R_z(+π/2)`（列主序，`+0x198`）。
    pub world_mat: Mat4,
    /// XYQuad 最近有效正交基（`0x6fbe3f9c`/`0x6fbe3fac` 退化回退）。
    xy_u_axis: [f32; 3],
    xy_r_axis: [f32; 3],
    xy_basis_valid: bool,
}
/// 模型级 PRE2 粒子系统（全部发射器＋去重贴图路径表）。
#[derive(Debug, Clone)]
pub struct Particle2System {
    pub emitters: Vec<Particle2Emitter>,
    pub texture_paths: Vec<String>,
    pub sequences: Vec<(u32, u32)>,
    pub global_durs: Vec<u32>,
    /// 按 `(priority_plane 升序, 声明序)` 排好的发射器下标。
    draw_order: Vec<usize>,
}
