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

/// 基准 UV 表（`0x6fb68a00`）。
const BASE_UVS: [[f32; 2]; 4] = [[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]];
/// 基准角点表（`0x6fb68a2c`）。
const BASE_CORNERS: [[f32; 2]; 4] = [[-1.0, 1.0], [-1.0, -1.0], [1.0, 1.0], [1.0, -1.0]];
/// 绕 Z 轴 `+π/2` 右手旋转矩阵（列主序，`0x6f77dcaf` 调 `0x6f1aae00` 产物）。
const ROT_Z_POS_90: Mat4 = [
    0.0, 1.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

/// 粒子发射器 Storm PRNG（`0x6f1ae7e0` 初始化 + `0x6f199400` 步进）——核＝单源
/// [`TableRng`]；字段保持粒子面的公开形状（`seed` 即当前值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StormRng {
    pub seed: u32,
    pub idx_packed: u32,
}

impl StormRng {
    /// 按 `0x6f1ae7e0` 初始化 4 字节表偏移状态。
    pub fn new(seed: u32) -> Self {
        let core = TableRng::from_seed(seed);
        Self {
            seed: core.value,
            idx_packed: core.index_word,
        }
    }

    /// 按 `0x6f199400` 步进一步并返回新 `u32`。
    pub fn next_u32(&mut self) -> u32 {
        let mut core = TableRng {
            value: self.seed,
            index_word: self.idx_packed,
        };
        let out = core.next_u32();
        self.seed = core.value;
        self.idx_packed = core.index_word;
        out
    }

    /// `0x6f19f64e..0x6f19f66b`：`[0.0, 1.0)` 均匀浮点。
    pub fn rand01(&mut self) -> f32 {
        let u = self.next_u32();
        f32::from_bits((u & 0x007f_ffff) | 0x3f80_0000) - 1.0
    }

    /// `0x6f19f694..0x6f19f6ca`：`[-1.0, 1.0]` 对称均匀浮点。
    pub fn rand_m1_p1(&mut self) -> f32 {
        let u = self.next_u32();
        let f = f32::from_bits((u & 0x007f_ffff) | 0x3f80_0000);
        if (u as i32) < 0 {
            2.0 - f
        } else {
            f - 2.0
        }
    }
}

/// PRE2 `filterMode`（`0x6f13e774` 五项跳表）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Particle2FilterMode {
    Blend = 0,
    Additive = 1,
    Modulate = 2,
    Modulate2x = 3,
    AlphaKey = 4,
}

impl Particle2FilterMode {
    pub fn from_raw(v: u32) -> Self {
        match v {
            0 => Self::Blend,
            1 => Self::Additive,
            2 => Self::Modulate,
            3 => Self::Modulate2x,
            4 => Self::AlphaKey,
            _ => Self::Blend,
        }
    }

    /// 设备混合档（E-0234/E-0303：1=Transparent/AlphaKey, 2=Blend, 3=Additive, 4=Modulate, 5=Modulate2x）。
    pub fn device_blend_mode(self) -> u32 {
        match self {
            Self::Blend => 2,
            Self::Additive => 3,
            Self::Modulate => 4,
            Self::Modulate2x => 5,
            Self::AlphaKey => 1,
        }
    }

    /// 安装体 `0x6f13e33a..0x6f13e375` 写入渲染态记录的附加旗标（bit1=关雾，bit3=关深度写）。
    pub fn state_flags(self) -> u32 {
        match self {
            Self::Blend => 0x8,
            Self::Additive | Self::Modulate | Self::Modulate2x => 0xa,
            Self::AlphaKey => 0x0,
        }
    }

    pub fn depth_write(self) -> bool {
        self.state_flags() & 0x8 == 0
    }

    pub fn fog_allowed(self) -> bool {
        self.state_flags() & 0x2 == 0
    }
}

/// PRE2 `headOrTail`（`0x6f13e2a9..0x6f13e2f4`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Particle2HeadOrTail {
    Head = 0,
    Tail = 1,
    Both = 2,
}

impl Particle2HeadOrTail {
    pub fn from_raw(v: u32) -> Self {
        match v {
            0 => Self::Head,
            1 => Self::Tail,
            2 => Self::Both,
            _ => Self::Head,
        }
    }

    pub fn has_head(self) -> bool {
        matches!(self, Self::Head | Self::Both)
    }

    pub fn has_tail(self) -> bool {
        matches!(self, Self::Tail | Self::Both)
    }
}

/// 粒子生命段（对应引擎 `0x54` 字节结构 `[+0xb4]`/`[+0x108]`，`0x6f1a0f50`..`0x6f1a1380`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Particle2Segment {
    pub t_start: f32,
    pub t_end: f32,
    pub inv_dur: f32,
    pub repeat: f32,
    /// 起止 RGBA（0..255）。
    pub color_start: [u8; 4],
    pub color_end: [u8; 4],
    pub scale_start: f32,
    pub scale_end: f32,
    pub head_start: u32,
    pub head_end: u32,
    pub tail_start: u32,
    pub tail_end: u32,
}

/// 单段插值输出（`0x6f1a1040`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SegmentSample {
    pub rgba: [u8; 4],
    pub scale: f32,
    pub head_cell: u32,
    pub tail_cell: u32,
}

impl Particle2Segment {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        t_start: f32,
        t_end: f32,
        repeat: u32,
        color_start: [u8; 4],
        color_end: [u8; 4],
        scale_start: f32,
        scale_end: f32,
        head_range: (u32, u32),
        tail_range: (u32, u32),
    ) -> Self {
        let dur = t_end - t_start;
        let inv_dur = if dur.abs() > 1e-12 { 1.0 / dur } else { 0.0 };
        Self {
            t_start,
            t_end,
            inv_dur,
            repeat: (repeat.max(1)) as f32,
            color_start,
            color_end,
            scale_start,
            scale_end,
            head_start: head_range.0,
            head_end: head_range.1,
            tail_start: tail_range.0,
            tail_end: tail_range.1,
        }
    }

    /// 精确复刻 `0x6f1a1040`：`u = clamp(u_raw, 0, 1) * 0.99 + 0.005`。
    pub fn eval(&self, age: f32) -> SegmentSample {
        let u_raw = ((age - self.t_start) * self.inv_dur).clamp(0.0, 1.0);
        let u = u_raw * 0.99 + 0.005;
        let lerp_u8 = |a: u8, b: u8| -> u8 {
            let v = f32::from(a) + (f32::from(b) - f32::from(a)) * u;
            v.round().clamp(0.0, 255.0) as u8
        };
        let rgba = [
            lerp_u8(self.color_start[0], self.color_end[0]),
            lerp_u8(self.color_start[1], self.color_end[1]),
            lerp_u8(self.color_start[2], self.color_end[2]),
            lerp_u8(self.color_start[3], self.color_end[3]),
        ];
        let scale = self.scale_start + (self.scale_end - self.scale_start) * u;
        let u_uv = if (self.repeat - 1.0).abs() > 1e-6 {
            (u * self.repeat).rem_euclid(1.0)
        } else {
            u
        };
        let eval_cell = |start: u32, end: u32| -> u32 {
            if end >= start {
                let delta = (end - start + 1) as f32;
                let c = (start as f32 + delta * u_uv).floor().max(0.0) as u32;
                c.min(end)
            } else {
                let span = (start - end + 1) as f32;
                let c = ((start + 1) as f32 - span * u_uv).floor().max(0.0) as u32;
                c.clamp(end, start)
            }
        };
        SegmentSample {
            rgba,
            scale,
            head_cell: eval_cell(self.head_start, self.head_end),
            tail_cell: eval_cell(self.tail_start, self.tail_end),
        }
    }
}

/// 带预计算序列范围的标量动画轨。
#[derive(Debug, Clone)]
pub struct ScalarTrackSlot {
    pub track: KeyTrackF32,
    pub ranges: Vec<TrackRange>,
}

impl ScalarTrackSlot {
    fn from_opt(track: &Option<KeyTrackF32>, sequences: &[(u32, u32)]) -> Option<Self> {
        let t = track.as_ref()?.clone();
        let ranges = if t.global_seq_id == 0xffff_ffff {
            frame_ranges(&t.frames, sequences)
        } else {
            Vec::new()
        };
        Some(Self { track: t, ranges })
    }

    fn sample(
        &self,
        sequences: &[(u32, u32)],
        seq_time: Option<&SeqTime>,
        t_abs_ms: f32,
        default: f32,
    ) -> Option<f32> {
        if let Some(ctx) = seq_time {
            sample_scalar(&self.track, &self.ranges, sequences, ctx, default)
        } else {
            crate::render::anima::sample_track(&self.track, t_abs_ms)
                .first()
                .copied()
        }
    }
}

fn particle_texture_slot(
    model: &MdlxModel,
    texture_id: u32,
    texture_paths: &mut Vec<String>,
) -> Option<usize> {
    let tex = model.textures.get(texture_id as usize)?;
    if tex.path.is_empty() {
        return None;
    }
    if let Some(i) = texture_paths
        .iter()
        .position(|p| p.eq_ignore_ascii_case(&tex.path))
    {
        return Some(i);
    }
    let idx = texture_paths.len();
    texture_paths.push(tex.path.clone());
    Some(idx)
}

/// 节点旗标常量（`0x6f13e26b..0x6f13e410`）。
pub const PRE2_FLAG_UNSHADED: u32 = 0x0000_8000;
pub const PRE2_FLAG_SORT_PRIMITIVES_FAR_Z: u32 = 0x0001_0000;
pub const PRE2_FLAG_LINE_EMITTER: u32 = 0x0002_0000;
pub const PRE2_FLAG_UNFOGGED: u32 = 0x0004_0000;
pub const PRE2_FLAG_MODEL_SPACE: u32 = 0x0008_0000;
pub const PRE2_FLAG_XY_QUAD: u32 = 0x0010_0000;

/// 解码后的 PRE2 发射器描述（E-0322 C1）。
#[derive(Debug, Clone)]
pub struct Particle2Desc {
    pub node_name: String,
    pub node_object_id: u32,
    pub pivot: [f32; 3],
    pub speed: f32,
    pub variation: f32,
    pub latitude_deg: f32,
    pub gravity: f32,
    pub lifespan: f32,
    pub emission_rate: f32,
    pub width: f32,
    pub length: f32,
    pub filter_mode: Particle2FilterMode,
    pub rows: u32,
    pub cols: u32,
    pub head_or_tail: Particle2HeadOrTail,
    pub tail_length: f32,
    pub mid_time: f32,
    pub segments: [Particle2Segment; 2],
    pub texture_id: u32,
    pub texture_slot: Option<usize>,
    pub texture_wrap: u8,
    pub squirt: bool,
    pub priority_plane: i32,
    pub unshaded: bool,
    pub sort_far_z: bool,
    pub line_emitter: bool,
    pub unfogged: bool,
    pub model_space: bool,
    pub xy_quad: bool,
    pub track_variation: Option<ScalarTrackSlot>,
    pub track_latitude: Option<ScalarTrackSlot>,
    pub track_emission_rate: Option<ScalarTrackSlot>,
    pub track_gravity: Option<ScalarTrackSlot>,
    pub track_length: Option<ScalarTrackSlot>,
    pub track_speed: Option<ScalarTrackSlot>,
    pub track_width: Option<ScalarTrackSlot>,
    pub track_visibility: Option<ScalarTrackSlot>,
}

impl Particle2Desc {
    /// 从 `MdlxModel` 中的 `ParticleEmitter2` 按 E-0322 事实② 精确解码。
    pub fn from_model_emitter(
        e: &ParticleEmitter2,
        model: &MdlxModel,
        texture_paths: &mut Vec<String>,
    ) -> Self {
        let sequences: Vec<(u32, u32)> = model.sequences.iter().map(|s| s.interval).collect();
        let speed = e.floats8[0];
        let variation = e.floats8[1];
        let latitude_deg = e.floats8[2];
        let gravity = e.floats8[3];
        let lifespan = e.floats8[4];
        let emission_rate = e.floats8[5].max(0.0);
        // 0x6f8368ff → +0x150 (width) / 0x6f836910 → +0x134 (length)
        let width = e.floats8[6];
        let length = e.floats8[7];
        let filter_mode = Particle2FilterMode::from_raw(e.dwords4[0]);
        let rows = e.dwords4[1].max(1);
        let cols = e.dwords4[2].max(1);
        let head_or_tail = Particle2HeadOrTail::from_raw(e.dwords4[3]);
        let tail_length = e.floats11[0];
        let mid_time = e.floats11[1].clamp(0.0, 1.0);

        let pack_rgba = |rgb: &[f32], a: u8| -> [u8; 4] {
            let f2u = |c: f32| (c * 255.0).clamp(0.0, 255.0) as u8;
            [f2u(rgb[0]), f2u(rgb[1]), f2u(rgb[2]), a]
        };
        let c0 = pack_rgba(&e.floats11[2..5], e.bytes3[0]);
        let c1 = pack_rgba(&e.floats11[5..8], e.bytes3[1]);
        let c2 = pack_rgba(&e.floats11[8..11], e.bytes3[2]);

        let max_cells = rows.saturating_mul(cols);
        let clamp_uv = |s: u32, end: u32| -> (u32, u32) {
            if s > max_cells || end > max_cells {
                (0, 0)
            } else {
                (s, end)
            }
        };
        let head_life = clamp_uv(e.dwords12[0], e.dwords12[1]);
        let head_life_rep = e.dwords12[2];
        let head_decay = clamp_uv(e.dwords12[3], e.dwords12[4]);
        let head_decay_rep = e.dwords12[5];
        let tail_life = clamp_uv(e.dwords12[6], e.dwords12[7]);
        let tail_decay = clamp_uv(e.dwords12[9], e.dwords12[10]);

        let t_mid = mid_time * lifespan;
        let seg0 = Particle2Segment::new(
            0.0,
            t_mid,
            head_life_rep,
            c0,
            c1,
            e.floats3[0],
            e.floats3[1],
            head_life,
            tail_life,
        );
        let seg1 = Particle2Segment::new(
            t_mid,
            lifespan,
            head_decay_rep,
            c1,
            c2,
            e.floats3[1],
            e.floats3[2],
            head_decay,
            tail_decay,
        );

        let texture_id = e.dwords4b[0];
        let squirt = e.dwords4b[1] != 0;
        let priority_plane = e.dwords4b[2] as i32;
        let texture_slot = particle_texture_slot(model, texture_id, texture_paths);
        let texture_wrap = model
            .textures
            .get(texture_id as usize)
            .map(|t| (t.flags & 3) as u8)
            .unwrap_or(0);

        let flags = e.node.flags;
        let pivot = model
            .pivots
            .get(e.node.object_id as usize)
            .copied()
            .unwrap_or([0.0; 3]);

        Self {
            node_name: e.node.name.clone(),
            node_object_id: e.node.object_id,
            pivot,
            speed,
            variation,
            latitude_deg,
            gravity,
            lifespan,
            emission_rate,
            width,
            length,
            filter_mode,
            rows,
            cols,
            head_or_tail,
            tail_length,
            mid_time,
            segments: [seg0, seg1],
            texture_id,
            texture_slot,
            texture_wrap,
            squirt,
            priority_plane,
            unshaded: flags & PRE2_FLAG_UNSHADED != 0,
            sort_far_z: flags & PRE2_FLAG_SORT_PRIMITIVES_FAR_Z != 0,
            line_emitter: flags & PRE2_FLAG_LINE_EMITTER != 0,
            unfogged: flags & PRE2_FLAG_UNFOGGED != 0,
            model_space: flags & PRE2_FLAG_MODEL_SPACE != 0,
            xy_quad: flags & PRE2_FLAG_XY_QUAD != 0,
            track_variation: ScalarTrackSlot::from_opt(&e.variation, &sequences),
            track_latitude: ScalarTrackSlot::from_opt(&e.latitude, &sequences),
            track_emission_rate: ScalarTrackSlot::from_opt(&e.emission_rate, &sequences),
            track_gravity: ScalarTrackSlot::from_opt(&e.gravity, &sequences),
            track_length: ScalarTrackSlot::from_opt(&e.length, &sequences),
            track_speed: ScalarTrackSlot::from_opt(&e.speed, &sequences),
            track_width: ScalarTrackSlot::from_opt(&e.width, &sequences),
            track_visibility: ScalarTrackSlot::from_opt(&e.visibility, &sequences),
        }
    }

    /// 粒子是否施加场景雾（记录 bit1 清：`filter_mode.fog_allowed() && !unfogged`）。
    pub fn receives_fog(&self) -> bool {
        self.filter_mode.fog_allowed() && !self.unfogged
    }
}

/// 单颗存活粒子实例（`0x20` 字节槽：`pos`, `seg_idx`, `vel`, `age`）。
#[derive(Debug, Clone, Copy)]
pub struct Particle2Instance {
    pub pos: [f32; 3],
    pub seg_index: usize,
    pub vel: [f32; 3],
    pub age: f32,
}

/// 粒子 GPU 顶点（36B：`pos3` 视空间、`uv2`、`color4` 线性 RGBA）。
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Particle2Vertex {
    pub pos: [f32; 3],
    pub uv: [f32; 2],
    pub color: [f32; 4],
}

pub const PARTICLE_VERTEX_STRIDE: u64 = 36;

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

impl Particle2Emitter {
    pub fn new(desc: Particle2Desc, seed: u32) -> Self {
        let latitude_rad = desc.latitude_deg * std::f32::consts::PI / 180.0;
        let longitude_rad = if desc.line_emitter {
            0.0
        } else {
            std::f32::consts::TAU
        };
        let mut init_mat = IDENTITY;
        init_mat[12] = desc.pivot[0];
        init_mat[13] = desc.pivot[1];
        init_mat[14] = desc.pivot[2];
        let world_mat = mat_mul(&init_mat, &ROT_Z_POS_90);
        let rate = desc.emission_rate.max(0.0);
        let cap = compute_pool_capacity(rate, desc.lifespan, desc.squirt);
        Self {
            speed: desc.speed,
            variation: desc.variation,
            latitude_rad,
            longitude_rad,
            gravity: desc.gravity,
            emission_rate: rate,
            width: desc.width,
            length: desc.length,
            density_scale: crate::prefs::PARTICLE_DENSITY_UNAPPLIED_INIT,
            desc,
            rng: StormRng::new(seed),
            particles: Vec::with_capacity(cap.min(256)),
            capacity: cap,
            emit_accum: 0.0,
            prev_rate: 0.0,
            squirt_pending: false,
            visible: false,
            // 0x6f19ce73: 基类构造默认 bit1(0x2) 置位
            emit_enabled: true,
            world_mat,
            xy_u_axis: [1.0, 0.0, 0.0],
            xy_r_axis: [0.0, -1.0, 0.0],
            xy_basis_valid: false,
        }
    }

    /// 设置全局粒子密度系数（`FUN_6f19a2c0` `[0.0, 1.0]` 守卫，越界返回 `false` 保留旧值）。
    pub fn set_density_scale(&mut self, val: f32) -> bool {
        if !(0.0..=1.0).contains(&val) {
            return false;
        }
        self.density_scale = val;
        true
    }

    /// 按 E-0322 事实③④ 推进一帧：`KP2*` 采样 → `mat * R_z(+π/2)` → `0x6f19f390`/`0x6f19d9c0`。
    pub fn step(
        &mut self,
        dt_secs: f32,
        node_world: &Xform,
        t_abs_ms: f32,
        sequences: &[(u32, u32)],
        seq_time: Option<&SeqTime>,
    ) {
        // 1. 0x6f77ec10 采样 8 条 KP2* 轨
        let vis_val = self
            .desc
            .track_visibility
            .as_ref()
            .and_then(|s| s.sample(sequences, seq_time, t_abs_ms, 1.0))
            .unwrap_or(1.0);
        self.visible = vis_val > 0.0 && !self.desc.squirt;

        if let Some(v) = self
            .desc
            .track_variation
            .as_ref()
            .and_then(|s| s.sample(sequences, seq_time, t_abs_ms, self.desc.variation))
        {
            self.variation = v;
        }
        if let Some(v) = self
            .desc
            .track_speed
            .as_ref()
            .and_then(|s| s.sample(sequences, seq_time, t_abs_ms, self.desc.speed))
        {
            self.speed = v;
        }
        if let Some(v) = self
            .desc
            .track_emission_rate
            .as_ref()
            .and_then(|s| s.sample(sequences, seq_time, t_abs_ms, self.desc.emission_rate))
        {
            let clamped = v.max(0.0);
            if self.desc.squirt && clamped > 0.0 && self.prev_rate <= 0.0 && vis_val > 0.0 {
                self.squirt_pending = true;
            }
            self.prev_rate = clamped;
            self.emission_rate = clamped;
        }
        if let Some(v) = self
            .desc
            .track_gravity
            .as_ref()
            .and_then(|s| s.sample(sequences, seq_time, t_abs_ms, self.desc.gravity))
        {
            self.gravity = v;
        }
        if let Some(v) = self
            .desc
            .track_latitude
            .as_ref()
            .and_then(|s| s.sample(sequences, seq_time, t_abs_ms, self.desc.latitude_deg))
        {
            self.latitude_rad = v * std::f32::consts::PI / 180.0;
        }
        if let Some(v) = self
            .desc
            .track_length
            .as_ref()
            .and_then(|s| s.sample(sequences, seq_time, t_abs_ms, self.desc.length))
        {
            self.length = v;
        }
        if let Some(v) = self
            .desc
            .track_width
            .as_ref()
            .and_then(|s| s.sample(sequences, seq_time, t_abs_ms, self.desc.width))
        {
            self.width = v;
        }

        // 2. 0x6f77dcaf: 节点世界矩阵右乘 R_z(+π/2)
        self.world_mat = mat_mul(node_world, &ROT_Z_POS_90);

        // 3. 0x6f19f3e4: |dt| < 2^-22 零步门
        if dt_secs.abs() < EPS_2_NEG_22 {
            return;
        }
        let dt = dt_secs.clamp(0.0, DT_CAP_SECS);
        if self.desc.lifespan <= 0.0 {
            self.particles.clear();
            return;
        }

        // 4. 0x6f19f1d0: 池容量刷新
        let want_cap =
            compute_pool_capacity(self.emission_rate, self.desc.lifespan, self.desc.squirt);
        if want_cap > self.capacity {
            self.capacity = want_cap;
        }

        // 5. 0x6f19da14 / 0x6f19da1f: Squirt 突发喷射（乘 0x6f199e10 密度系数，初始 age=0）
        if self.squirt_pending {
            let count =
                ((self.density_scale * self.emission_rate).floor() as usize).min(self.capacity);
            for _ in 0..count {
                if self.particles.len() >= self.capacity {
                    break;
                }
                let p = self.emit_particle(0.0);
                self.particles.push(p);
            }
            self.squirt_pending = false;
        }

        // 6. 0x6f19daa3 / 0x6f19dac9: 连续发射（乘 0x6f199e10 密度系数；bit0 可见 && bit1 使能）
        if self.visible && self.emit_enabled && self.emission_rate > 0.0 {
            self.emit_accum += self.density_scale * self.emission_rate * dt;
            let n = self.emit_accum.floor() as usize;
            if n > 0 {
                self.emit_accum -= n as f32;
                for _ in 0..n {
                    if self.particles.len() >= self.capacity {
                        break;
                    }
                    let p = self.emit_particle(dt);
                    self.particles.push(p);
                }
            }
        }

        // 7. 0x6f19dbf7 / 0x6f19dde0: 步进存活粒子、切换生命段、重力积分与回收
        let lifespan = self.desc.lifespan;
        let gravity = self.gravity;
        let seg0_end = self.desc.segments[0].t_end;
        let seg1_end = self.desc.segments[1].t_end;
        let half_g_dt2 = 0.5 * gravity * dt * dt;
        let g_dt = gravity * dt;

        let mut i = 0;
        while i < self.particles.len() {
            let p = &mut self.particles[i];
            p.age += dt;
            if p.seg_index == 0 && p.age > seg0_end {
                p.seg_index = 1;
            }
            if p.seg_index == 1 && p.age > seg1_end {
                p.seg_index = 2;
            }
            if p.age >= lifespan || p.seg_index >= 2 {
                self.particles.swap_remove(i);
                continue;
            }
            p.pos[0] += p.vel[0] * dt;
            p.pos[1] += p.vel[1] * dt;
            p.pos[2] += p.vel[2] * dt - half_g_dt2;
            p.vel[2] -= g_dt;
            i += 1;
        }
        // 0x6f19dd1a: 步尾清 bit0
        self.visible = false;
    }

    /// `CPlaneParticleEmitter::EmitParticle`（`0x6f19f640`）。
    fn emit_particle(&mut self, dt: f32) -> Particle2Instance {
        let age = self.rng.rand01() * dt;
        let r_y = self.rng.rand_m1_p1();
        let r_x = self.rng.rand_m1_p1();
        let lx = 0.5 * self.length * r_x;
        let ly = 0.5 * self.width * r_y;
        let pos = if self.desc.model_space {
            [lx, ly, 0.0]
        } else {
            mul_point_mat4(&self.world_mat, [lx, ly, 0.0])
        };

        let theta = self.latitude_rad * self.rng.rand_m1_p1();
        let phi = self.longitude_rad * self.rng.rand_m1_p1();
        let spd = self.speed * (1.0 + self.variation * self.rng.rand_m1_p1());
        let r_xy = spd * theta.sin();
        let vz = spd * theta.cos();
        let vy = r_xy * phi.sin();
        let vx = r_xy * phi.cos();
        let vel = if self.desc.model_space {
            [vx, vy, vz]
        } else {
            mul_vec_mat4(&self.world_mat, [vx, vy, vz])
        };
        Particle2Instance {
            pos,
            seg_index: 0,
            vel,
            age,
        }
    }

    /// 发射本发射器的视空间粒子网格（`0x6f19dff0` → `0x6f19ebf0` → `0x6f19e1d0`）。
    ///
    /// `view_mat` 为左手 `look_at_d3d_z_up`（`+Z` 朝前，远大近小）；`SortPrimitivesFarZ`
    /// 按 `view_pos.z` 降序发射（与 `0x6f19d7f0`/`0x6f19d6c0` 大根堆逐项等价）。
    pub fn build_mesh(
        &mut self,
        view_mat: &Mat4,
        selected_lights: &[EngineLight],
        shading_on: bool,
        out_verts: &mut Vec<Particle2Vertex>,
        out_indices: &mut Vec<u32>,
    ) {
        if self.particles.is_empty() {
            return;
        }
        let xform = if self.desc.model_space {
            mat_mul(view_mat, &self.world_mat)
        } else {
            *view_mat
        };

        // 构造绘制序（SortPrimitivesFarZ 按视空间 +Z 降序＝远→近）。
        let mut order: Vec<(usize, f32)> = self
            .particles
            .iter()
            .enumerate()
            .map(|(idx, p)| {
                let vz =
                    xform[2] * p.pos[0] + xform[6] * p.pos[1] + xform[10] * p.pos[2] + xform[14];
                (idx, vz)
            })
            .collect();
        if self.desc.sort_far_z {
            order.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        }

        let inv_cols = 1.0 / (self.desc.cols as f32);
        let inv_rows = 1.0 / (self.desc.rows as f32);
        let cols = self.desc.cols;
        let has_head = self.desc.head_or_tail.has_head();
        let has_tail = self.desc.head_or_tail.has_tail();
        let lit_mode = shading_on && !self.desc.unshaded && !selected_lights.is_empty();
        // 视空间朝向法线（0x6f19e603: 法线恒 (0,0,1)，转回世界空间的视线方向近似用于点光 N·L）。
        let view_fwd_world = [-view_mat[2], -view_mat[6], -view_mat[10]];

        for (p_idx, _) in order {
            let p = self.particles[p_idx];
            if p.seg_index >= 2 {
                continue;
            }
            let sample = self.desc.segments[p.seg_index].eval(p.age);
            let mut color = [
                f32::from(sample.rgba[0]) / 255.0,
                f32::from(sample.rgba[1]) / 255.0,
                f32::from(sample.rgba[2]) / 255.0,
                f32::from(sample.rgba[3]) / 255.0,
            ];
            if lit_mode {
                let wp = if self.desc.model_space {
                    mul_point_mat4(&self.world_mat, p.pos)
                } else {
                    p.pos
                };
                let lv = vertex_light_e0304(wp, view_fwd_world, selected_lights);
                for k in 0..3 {
                    color[k] = (color[k] * lv[k]).clamp(0.0, 1.0);
                }
            }

            let vp = mul_point_mat4(&xform, p.pos);
            let scale = sample.scale;

            if self.desc.xy_quad {
                let u_raw = mul_vec_mat4(&xform, [p.vel[0], p.vel[1], 0.0]);
                let r_raw = mul_vec_mat4(&xform, [p.vel[1], -p.vel[0], 0.0]);
                let u_len2 = u_raw[0] * u_raw[0] + u_raw[1] * u_raw[1] + u_raw[2] * u_raw[2];
                if u_len2 >= EPS_2_NEG_22 {
                    let inv_u = 1.0 / u_len2.sqrt();
                    let r_len2 = r_raw[0] * r_raw[0] + r_raw[1] * r_raw[1] + r_raw[2] * r_raw[2];
                    let inv_r = if r_len2 > 0.0 {
                        1.0 / r_len2.sqrt()
                    } else {
                        0.0
                    };
                    self.xy_u_axis = [u_raw[0] * inv_u, u_raw[1] * inv_u, u_raw[2] * inv_u];
                    self.xy_r_axis = [r_raw[0] * inv_r, r_raw[1] * inv_r, r_raw[2] * inv_r];
                    self.xy_basis_valid = true;
                } else if !self.xy_basis_valid {
                    // 首颗粒子零水平速度时用节点局部 XY 基兜底，避免零面积退化。
                    let u_fb = mul_vec_mat4(&xform, [1.0, 0.0, 0.0]);
                    let r_fb = mul_vec_mat4(&xform, [0.0, -1.0, 0.0]);
                    let ul = (u_fb[0] * u_fb[0] + u_fb[1] * u_fb[1] + u_fb[2] * u_fb[2]).sqrt();
                    let rl = (r_fb[0] * r_fb[0] + r_fb[1] * r_fb[1] + r_fb[2] * r_fb[2]).sqrt();
                    if ul > 0.0 && rl > 0.0 {
                        self.xy_u_axis = [u_fb[0] / ul, u_fb[1] / ul, u_fb[2] / ul];
                        self.xy_r_axis = [r_fb[0] / rl, r_fb[1] / rl, r_fb[2] / rl];
                        self.xy_basis_valid = true;
                    }
                }
            }

            if has_head {
                let col = (sample.head_cell % cols) as f32 * inv_cols;
                let row = (sample.head_cell / cols) as f32 * inv_rows;
                let base_v = out_verts.len() as u32;
                for k in 0..4 {
                    let [cx, cy] = BASE_CORNERS[k];
                    let pos = if self.desc.xy_quad {
                        [
                            vp[0]
                                + (cy * scale) * self.xy_u_axis[0]
                                + (cx * scale) * self.xy_r_axis[0],
                            vp[1]
                                + (cy * scale) * self.xy_u_axis[1]
                                + (cx * scale) * self.xy_r_axis[1],
                            vp[2]
                                + (cy * scale) * self.xy_u_axis[2]
                                + (cx * scale) * self.xy_r_axis[2],
                        ]
                    } else {
                        [vp[0] + cx * scale, vp[1] + cy * scale, vp[2]]
                    };
                    let uv = [
                        col + BASE_UVS[k][0] * inv_cols,
                        row + BASE_UVS[k][1] * inv_rows,
                    ];
                    out_verts.push(Particle2Vertex { pos, uv, color });
                }
                out_indices.extend_from_slice(&[
                    base_v,
                    base_v + 1,
                    base_v + 2,
                    base_v + 3,
                    base_v + 2,
                    base_v + 1,
                ]);
            }

            if has_tail {
                let col = (sample.tail_cell % cols) as f32 * inv_cols;
                let row = (sample.tail_cell / cols) as f32 * inv_rows;
                let nv = mul_vec_mat4(&xform, [-p.vel[0], -p.vel[1], -p.vel[2]]);
                let tx = nv[0] * self.desc.tail_length;
                let ty = nv[1] * self.desc.tail_length;
                let tz = nv[2] * self.desc.tail_length;
                let tail_end = [vp[0] + tx, vp[1] + ty, vp[2] + tz];
                // 0x6f19f4e0: max(tx^2 + ty^2, 1.0)
                let len = (tx * tx + ty * ty).max(1.0).sqrt();
                let inv_len = scale / len;
                let px = ty * inv_len;
                let py = tx * inv_len;

                let base_v = out_verts.len() as u32;
                let positions = [
                    [vp[0] - px, vp[1] + py, vp[2]],
                    [vp[0] + px, vp[1] - py, vp[2]],
                    [tail_end[0] - px, tail_end[1] + py, tail_end[2]],
                    [tail_end[0] + px, tail_end[1] - py, tail_end[2]],
                ];
                for k in 0..4 {
                    let uv = [
                        col + BASE_UVS[k][0] * inv_cols,
                        row + BASE_UVS[k][1] * inv_rows,
                    ];
                    out_verts.push(Particle2Vertex {
                        pos: positions[k],
                        uv,
                        color,
                    });
                }
                out_indices.extend_from_slice(&[
                    base_v,
                    base_v + 1,
                    base_v + 2,
                    base_v + 3,
                    base_v + 2,
                    base_v + 1,
                ]);
            }
        }
    }
}

fn compute_pool_capacity(rate: f32, lifespan: f32, squirt: bool) -> usize {
    let continuous = (rate.max(0.0) * POOL_CAPACITY_FACTOR * lifespan.max(0.0)).ceil() as usize;
    let burst = if squirt {
        rate.max(0.0).ceil() as usize
    } else {
        0
    };
    continuous.max(burst).clamp(1, MAX_PARTICLES_PER_EMITTER)
}

fn mul_point_mat4(m: &Mat4, p: [f32; 3]) -> [f32; 3] {
    [
        m[0] * p[0] + m[4] * p[1] + m[8] * p[2] + m[12],
        m[1] * p[0] + m[5] * p[1] + m[9] * p[2] + m[13],
        m[2] * p[0] + m[6] * p[1] + m[10] * p[2] + m[14],
    ]
}

fn mul_vec_mat4(m: &Mat4, v: [f32; 3]) -> [f32; 3] {
    [
        m[0] * v[0] + m[4] * v[1] + m[8] * v[2],
        m[1] * v[0] + m[5] * v[1] + m[9] * v[2],
        m[2] * v[0] + m[6] * v[1] + m[10] * v[2],
    ]
}

/// 单发射器本帧绘制批。
#[derive(Debug, Clone)]
pub struct Particle2DrawBatch {
    pub emitter_index: usize,
    pub index_start: u32,
    pub index_count: u32,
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

impl Particle2System {
    /// 从已解析的 `MdlxModel` 构建全部 `PRE2` 发射器（单模型单系统；世界场景
    /// 每实体宿主走 [`Self::from_template`]）。
    pub fn from_model(model: &MdlxModel) -> Self {
        let mut texture_paths = Vec::new();
        let mut descs = Vec::with_capacity(model.particle_emitters2.len());
        for raw in &model.particle_emitters2 {
            descs.push(Particle2Desc::from_model_emitter(
                raw,
                model,
                &mut texture_paths,
            ));
        }
        Self::from_template(
            &descs,
            texture_paths,
            model.sequences.iter().map(|s| s.interval).collect(),
            model.global_sequences.clone(),
            0,
        )
    }

    /// 由共享只读模板为**单个实体**新建状态对象（E-0326 增补二 事实⑧：渲染对象
    /// 每具自持 holder，PRNG／发射累计器／粒子池逐实体独立，互不渗漏）。
    ///
    /// `seed_salt`=产品实体盐（同一实体确定性；引擎 61 词 PRNG 种子源＝沿留⑥，
    /// 本盐不冒充引擎种子）。`seed_salt=0` 与 [`Self::from_model`] 逐位同构。
    pub fn from_template(
        descs: &[Particle2Desc],
        texture_paths: Vec<String>,
        sequences: Vec<(u32, u32)>,
        global_durs: Vec<u32>,
        seed_salt: u32,
    ) -> Self {
        let mut emitters = Vec::with_capacity(descs.len());
        for (i, desc) in descs.iter().enumerate() {
            let seed = 0x1234_5678u32
                .wrapping_add((i as u32).wrapping_mul(0x9e37_79b9))
                .wrapping_add(seed_salt);
            emitters.push(Particle2Emitter::new(desc.clone(), seed));
        }
        let mut draw_order: Vec<usize> = (0..emitters.len()).collect();
        draw_order.sort_by_key(|&i| (emitters[i].desc.priority_plane, i));
        Self {
            emitters,
            texture_paths,
            sequences,
            global_durs,
            draw_order,
        }
    }

    /// holder 重建（`FUN_6f135340` 语义·E-0326 增补二 事实⑨）：`min(旧,新)` 个
    /// 发射器状态（粒子池/PRNG/累计器）原样保留为前缀，尾部按新模板新建，
    /// 多余旧发射器释放；新记录数 0＝清空（三清零空支，零发射器零绘制）。
    ///
    /// 池回收时序（沿留⑤）不在本函数承载：状态对象随 `Vec` 丢弃由 Rust 侧回收。
    pub fn rebuild_preserving_prefix(
        &mut self,
        descs: &[Particle2Desc],
        texture_paths: Vec<String>,
        sequences: Vec<(u32, u32)>,
        global_durs: Vec<u32>,
        seed_salt: u32,
    ) {
        let fresh = Self::from_template(descs, texture_paths, sequences, global_durs, seed_salt);
        let keep = self.emitters.len().min(fresh.emitters.len());
        let mut prefix: Vec<Particle2Emitter> = self.emitters.drain(..keep).collect();
        let mut tail = fresh.emitters;
        for (dst, src) in tail.iter_mut().zip(prefix.drain(..)) {
            *dst = src;
        }
        self.emitters = tail;
        self.texture_paths = fresh.texture_paths;
        self.sequences = fresh.sequences;
        self.global_durs = fresh.global_durs;
        self.draw_order = fresh.draw_order;
    }

    pub fn is_empty(&self) -> bool {
        self.emitters.is_empty()
    }

    /// 活跃粒子总数（审计与测试面）。
    pub fn total_alive(&self) -> usize {
        self.emitters.iter().map(|e| e.particles.len()).sum()
    }

    /// 广播全局粒子密度系数至全部 `PRE2` 发射器（`FUN_6f19a2c0` `[0.0, 1.0]` 守卫）。
    pub fn set_density_scale(&mut self, val: f32) -> bool {
        if !(0.0..=1.0).contains(&val) {
            return false;
        }
        for e in &mut self.emitters {
            e.density_scale = val;
        }
        true
    }

    /// 按 `pref_id=11 ("particles")` 档位更新全部 `PRE2` 发射器密度（`0→0.25/1→0.50/2→0.90/_→1.0`）。
    pub fn apply_particles_pref(&mut self, pref_val: i32) -> f32 {
        let scale = crate::prefs::particles_scale(pref_val);
        let ok = self.set_density_scale(scale);
        debug_assert!(ok);
        scale
    }

    /// 步进全部发射器。`node_world_of(object_id)` 解析节点当前世界矩阵（无骨架时回落枢轴平移矩阵）。
    pub fn step_all(
        &mut self,
        dt_secs: f32,
        t_abs_ms: f32,
        seq_time: Option<&SeqTime>,
        node_world_of: impl Fn(u32) -> Option<Xform>,
    ) {
        self.step_all_with_base(dt_secs, t_abs_ms, seq_time, None, node_world_of);
    }

    /// 步进全部发射器·带实例基矩阵（世界场景实体宿主：`base`=实例放置矩阵，
    /// 节点矩阵= `base × 节点世界矩阵`／`base × 枢轴矩阵`；E-0326 增补二 事实⑨⑩
    /// 的 `[+0x198]` 发射矩阵世界域承载）。
    pub fn step_all_with_base(
        &mut self,
        dt_secs: f32,
        t_abs_ms: f32,
        seq_time: Option<&SeqTime>,
        base: Option<&Xform>,
        node_world_of: impl Fn(u32) -> Option<Xform>,
    ) {
        let seqs = &self.sequences;
        for e in &mut self.emitters {
            let local = node_world_of(e.desc.node_object_id).unwrap_or_else(|| {
                let mut m = IDENTITY;
                m[12] = e.desc.pivot[0];
                m[13] = e.desc.pivot[1];
                m[14] = e.desc.pivot[2];
                m
            });
            let mat = match base {
                Some(b) => mat_mul(b, &local),
                None => local,
            };
            e.step(dt_secs, &mat, t_abs_ms, seqs, seq_time);
        }
    }

    /// 按 `(priority_plane, 声明序)` 生成全部发射器的视空间顶点与索引流。
    pub fn build_frame(
        &mut self,
        view_mat: &Mat4,
        lights: &[EngineLight],
        shading_on: bool,
    ) -> (Vec<Particle2Vertex>, Vec<u32>, Vec<Particle2DrawBatch>) {
        let selected = if shading_on && !lights.is_empty() {
            select_lights_e0304(lights, [0.0; 3], LIGHT_CAP_E0304)
        } else {
            Vec::new()
        };
        let mut verts = Vec::new();
        let mut indices = Vec::new();
        let mut batches = Vec::new();
        for &ei in &self.draw_order {
            let start = indices.len() as u32;
            self.emitters[ei].build_mesh(view_mat, &selected, shading_on, &mut verts, &mut indices);
            let count = indices.len() as u32 - start;
            if count > 0 {
                batches.push(Particle2DrawBatch {
                    emitter_index: ei,
                    index_start: start,
                    index_count: count,
                });
            }
        }
        (verts, indices, batches)
    }
}

// ---------------------------------------------------------------------------
// GPU 粒子通道（wgpu；与 Model3dRenderer 共享深度缓冲、同 pass 尾段绘制）
// ---------------------------------------------------------------------------

const PARTICLE_SHADER: &str = r#"
struct ParticleUniforms {
    proj: mat4x4f,
    // (start, end, density, mode)
    fog: vec4f,
    // (r, g, b, fog_on)
    fog_color: vec4f,
    // (alpha_ref, 0, 0, 0)
    params: vec4f,
};

@group(0) @binding(0) var<uniform> u: ParticleUniforms;
@group(0) @binding(1) var tex: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;

struct VsOut {
    @builtin(position) pos: vec4f,
    @location(0) uv: vec2f,
    @location(1) color: vec4f,
    @location(2) depth: f32,
};

@vertex
fn vs(@location(0) position: vec3f, @location(1) uv: vec2f, @location(2) color: vec4f) -> VsOut {
    var out: VsOut;
    let clip = u.proj * vec4f(position, 1.0);
    out.pos = clip;
    out.uv = uv;
    out.color = color;
    out.depth = clip.w;
    return out;
}

@fragment
fn fs(in: VsOut) -> @location(0) vec4f {
    let texel = textureSample(tex, samp, in.uv);
    var rgb = clamp(in.color.rgb * texel.rgb, vec3f(0.0), vec3f(1.0));
    let alpha = clamp(in.color.a * texel.a, 0.0, 1.0);
    if (u.fog_color.w > 0.5) {
        var f: f32;
        if (u.fog.w < 0.5) {
            f = (u.fog.y - in.depth) / (u.fog.y - u.fog.x);
        } else if (u.fog.w < 1.5) {
            f = exp(-u.fog.z * in.depth);
        } else {
            let d = u.fog.z * in.depth;
            f = exp(-d * d);
        }
        f = clamp(f, 0.0, 1.0);
        rgb = f * rgb + (1.0 - f) * u.fog_color.rgb;
    }
    if (alpha <= u.params.x) {
        discard;
    }
    return vec4f(rgb, alpha);
}
"#;

const PARTICLE_UNIFORM_BYTES: usize = 112;

fn particle_uniform_bytes(
    proj: &Mat4,
    alpha_ref: f32,
    fog: Option<&SceneFog>,
    fog_on: bool,
) -> [u8; PARTICLE_UNIFORM_BYTES] {
    let mut out = [0u8; PARTICLE_UNIFORM_BYTES];
    let mut off = 0usize;
    let mut push = |f: f32| {
        out[off..off + 4].copy_from_slice(&f.to_le_bytes());
        off += 4;
    };
    for &m in proj {
        push(m);
    }
    if let Some(f) = fog {
        push(f.start);
        push(f.end);
        push(f.density);
        push(f.mode as f32);
        push(f.color[0]);
        push(f.color[1]);
        push(f.color[2]);
        push(if fog_on { 1.0 } else { 0.0 });
    } else {
        for _ in 0..8 {
            push(0.0);
        }
    }
    push(alpha_ref);
    push(0.0);
    push(0.0);
    push(0.0);
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct ParticlePipeKey {
    device_blend_mode: u32,
    depth_write: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct ParticleUniformKey {
    device_blend_mode: u32,
    receives_fog: bool,
}

/// 挂载在 `Model3dRenderer` 上的 GPU 粒子渲染状态（E-0322 C4）。
pub struct Particle2Gpu {
    pub system: Particle2System,
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipelines: Vec<(ParticlePipeKey, wgpu::RenderPipeline)>,
    uniform_keys: Vec<ParticleUniformKey>,
    uniform_buffers: Vec<wgpu::Buffer>,
    emitter_pipeline: Vec<usize>,
    emitter_binds: Vec<wgpu::BindGroup>,
    vertex_buffer: wgpu::Buffer,
    vertex_cap: usize,
    index_buffer: wgpu::Buffer,
    index_cap: usize,
    batches: Vec<Particle2DrawBatch>,
    /// 上次步进时刻（毫秒，用于计算实时 `dt`）。
    last_time_ms: Option<i64>,
    /// 当前投影矩阵（`Model3dRenderer::set_camera` 同步）。
    proj: Mat4,
    fog: Option<SceneFog>,
    shading_on: bool,
}

impl Particle2Gpu {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        system: Particle2System,
        textures: &[TexturePayload],
        proj: Mat4,
        fog: Option<SceneFog>,
        shading_on: bool,
    ) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("war3-particle2"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(PARTICLE_SHADER)),
        });
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-particle2-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pll = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("war3-particle2-pll"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });

        let gl_factor = |c: u32| match c {
            0x1 => wgpu::BlendFactor::One,
            0x302 => wgpu::BlendFactor::SrcAlpha,
            0x303 => wgpu::BlendFactor::OneMinusSrcAlpha,
            0x300 => wgpu::BlendFactor::Src,
            0x306 => wgpu::BlendFactor::Dst,
            _ => wgpu::BlendFactor::Zero,
        };

        let make_pipeline = |key: ParticlePipeKey| -> wgpu::RenderPipeline {
            let blend =
                blend_pair_e0234(key.device_blend_mode)
                    .ok()
                    .map(|(s, d)| wgpu::BlendState {
                        color: wgpu::BlendComponent {
                            src_factor: gl_factor(s),
                            dst_factor: gl_factor(d),
                            operation: wgpu::BlendOperation::Add,
                        },
                        alpha: wgpu::BlendComponent {
                            src_factor: gl_factor(s),
                            dst_factor: gl_factor(d),
                            operation: wgpu::BlendOperation::Add,
                        },
                    });
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("war3-particle2-pipe"),
                layout: Some(&pll),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some("vs"),
                    compilation_options: Default::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: PARTICLE_VERTEX_STRIDE,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &[
                            wgpu::VertexAttribute {
                                format: wgpu::VertexFormat::Float32x3,
                                offset: 0,
                                shader_location: 0,
                            },
                            wgpu::VertexAttribute {
                                format: wgpu::VertexFormat::Float32x2,
                                offset: 12,
                                shader_location: 1,
                            },
                            wgpu::VertexAttribute {
                                format: wgpu::VertexFormat::Float32x4,
                                offset: 20,
                                shader_location: 2,
                            },
                        ],
                    })],
                },
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    front_face: wgpu::FrontFace::Ccw,
                    cull_mode: Some(wgpu::Face::Back),
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth24Plus,
                    depth_write_enabled: Some(key.depth_write),
                    depth_compare: Some(wgpu::CompareFunction::LessEqual),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some("fs"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };

        // 上传粒子贴图（与 1×1 白兜底）。
        let upload_tex = |w: u32, h: u32, rgba: &[u8]| -> wgpu::TextureView {
            let t = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("war3-particle2-tex"),
                size: wgpu::Extent3d {
                    width: w.max(1),
                    height: h.max(1),
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &t,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                rgba,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(w.max(1) * 4),
                    rows_per_image: Some(h.max(1)),
                },
                wgpu::Extent3d {
                    width: w.max(1),
                    height: h.max(1),
                    depth_or_array_layers: 1,
                },
            );
            t.create_view(&wgpu::TextureViewDescriptor::default())
        };
        let fallback_view = upload_tex(1, 1, &[255, 255, 255, 255]);
        let tex_views: Vec<wgpu::TextureView> = textures
            .iter()
            .map(|p| upload_tex(p.width, p.height, &p.rgba))
            .collect();

        // 4 档 wrap 采样器（同 E-0303 TEXS flags）。
        let samplers: [wgpu::Sampler; 4] = std::array::from_fn(|bits| {
            let mode = |b: usize| {
                if bits & b != 0 {
                    wgpu::AddressMode::Repeat
                } else {
                    wgpu::AddressMode::ClampToEdge
                }
            };
            device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("war3-particle2-sampler"),
                address_mode_u: mode(1),
                address_mode_v: mode(2),
                address_mode_w: wgpu::AddressMode::ClampToEdge,
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::MipmapFilterMode::Nearest,
                ..Default::default()
            })
        });

        let mut pipe_map: HashMap<ParticlePipeKey, usize> = HashMap::new();
        let mut pipelines = Vec::new();
        let mut uniform_map: HashMap<ParticleUniformKey, usize> = HashMap::new();
        let mut uniform_keys = Vec::new();
        let mut uniform_buffers = Vec::new();
        let mut emitter_pipeline = Vec::with_capacity(system.emitters.len());
        let mut emitter_binds = Vec::with_capacity(system.emitters.len());

        for e in &system.emitters {
            let mode = e.desc.filter_mode.device_blend_mode();
            let pkey = ParticlePipeKey {
                device_blend_mode: mode,
                depth_write: e.desc.filter_mode.depth_write(),
            };
            let pidx = *pipe_map.entry(pkey).or_insert_with(|| {
                let idx = pipelines.len();
                pipelines.push((pkey, make_pipeline(pkey)));
                idx
            });
            emitter_pipeline.push(pidx);

            let ukey = ParticleUniformKey {
                device_blend_mode: mode,
                receives_fog: e.desc.receives_fog(),
            };
            let uidx = *uniform_map.entry(ukey).or_insert_with(|| {
                let idx = uniform_buffers.len();
                let buf = device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("war3-particle2-uniform"),
                    size: PARTICLE_UNIFORM_BYTES as u64,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                let alpha_ref = ALPHA_REF_E0234[mode as usize] as f32 / 255.0;
                let data = particle_uniform_bytes(
                    &proj,
                    alpha_ref,
                    fog.as_ref(),
                    shading_on && fog.is_some() && ukey.receives_fog,
                );
                queue.write_buffer(&buf, 0, &data);
                uniform_keys.push(ukey);
                uniform_buffers.push(buf);
                idx
            });

            let view = e
                .desc
                .texture_slot
                .and_then(|s| tex_views.get(s))
                .unwrap_or(&fallback_view);
            let samp = &samplers[(e.desc.texture_wrap & 3) as usize];
            let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("war3-particle2-bg"),
                layout: &bgl,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: uniform_buffers[uidx].as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(samp),
                    },
                ],
            });
            emitter_binds.push(bg);
        }

        let init_vcap = 256usize;
        let init_icap = 384usize;
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-particle2-vb"),
            size: (init_vcap as u64) * PARTICLE_VERTEX_STRIDE,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-particle2-ib"),
            size: (init_icap as u64) * 4,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Self {
            system,
            device: device.clone(),
            queue: queue.clone(),
            pipelines,
            uniform_keys,
            uniform_buffers,
            emitter_pipeline,
            emitter_binds,
            vertex_buffer,
            vertex_cap: init_vcap,
            index_buffer,
            index_cap: init_icap,
            batches: Vec::new(),
            last_time_ms: None,
            proj,
            fog,
            shading_on,
        }
    }

    /// 同步投影矩阵与雾参数到全部档位 uniform。
    pub fn sync_uniforms(&mut self, proj: Mat4, fog: Option<SceneFog>, shading_on: bool) {
        self.proj = proj;
        self.fog = fog;
        self.shading_on = shading_on;
        for (i, ukey) in self.uniform_keys.iter().enumerate() {
            let alpha_ref = ALPHA_REF_E0234[ukey.device_blend_mode as usize] as f32 / 255.0;
            let data = particle_uniform_bytes(
                &self.proj,
                alpha_ref,
                self.fog.as_ref(),
                self.shading_on && self.fog.is_some() && ukey.receives_fog,
            );
            self.queue.write_buffer(&self.uniform_buffers[i], 0, &data);
        }
    }

    /// 按显式 `dt_secs` 步进全部发射器并上传视空间网格到 GPU 缓冲。
    pub fn step_and_upload(
        &mut self,
        dt_secs: f32,
        t_abs_ms: f32,
        seq_time: Option<&SeqTime>,
        view_mat: &Mat4,
        lights: &[EngineLight],
        node_world_of: impl Fn(u32) -> Option<Xform>,
    ) {
        self.system
            .step_all(dt_secs, t_abs_ms, seq_time, node_world_of);
        self.upload_frame(view_mat, lights);
    }

    /// 按帧钟自动计算 `dt` 并步进（首次调用 `dt=0`，后续按时间差步进，回绕或负差按 `dt=0` 守卫）。
    pub fn advance_to_ms(
        &mut self,
        now_ms: i64,
        t_abs_ms: f32,
        seq_time: Option<&SeqTime>,
        view_mat: &Mat4,
        lights: &[EngineLight],
        node_world_of: impl Fn(u32) -> Option<Xform>,
    ) {
        let dt_secs = match self.last_time_ms {
            Some(prev) if now_ms > prev => ((now_ms - prev) as f32) * 0.001,
            _ => 0.0,
        };
        self.last_time_ms = Some(now_ms);
        self.step_and_upload(dt_secs, t_abs_ms, seq_time, view_mat, lights, node_world_of);
    }

    /// 重置上次时间游标（预热结束或切换序列后对齐时刻）。
    pub fn reset_clock(&mut self, now_ms: i64) {
        self.last_time_ms = Some(now_ms);
    }

    /// 仅按当前存活粒子状态重建并上传本帧视空间网格（用于预热结束或相机变更后的重绘）。
    pub fn upload_frame(&mut self, view_mat: &Mat4, lights: &[EngineLight]) {
        let (verts, indices, batches) = self.system.build_frame(view_mat, lights, self.shading_on);
        if verts.len() > self.vertex_cap {
            self.vertex_cap = verts.len().next_power_of_two();
            self.vertex_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("war3-particle2-vb"),
                size: (self.vertex_cap as u64) * PARTICLE_VERTEX_STRIDE,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        if indices.len() > self.index_cap {
            self.index_cap = indices.len().next_power_of_two();
            self.index_buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("war3-particle2-ib"),
                size: (self.index_cap as u64) * 4,
                usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        if !verts.is_empty() {
            let mut vb_bytes = Vec::with_capacity(verts.len() * PARTICLE_VERTEX_STRIDE as usize);
            for v in &verts {
                for f in [
                    v.pos[0], v.pos[1], v.pos[2], v.uv[0], v.uv[1], v.color[0], v.color[1],
                    v.color[2], v.color[3],
                ] {
                    vb_bytes.extend_from_slice(&f.to_le_bytes());
                }
            }
            self.queue.write_buffer(&self.vertex_buffer, 0, &vb_bytes);
        }
        if !indices.is_empty() {
            let mut ib_bytes = Vec::with_capacity(indices.len() * 4);
            for &idx in &indices {
                ib_bytes.extend_from_slice(&idx.to_le_bytes());
            }
            self.queue.write_buffer(&self.index_buffer, 0, &ib_bytes);
        }
        self.batches = batches;
    }

    /// 在调用方已开启的 `RenderPass` 尾部绘制全部粒子批（共享模型深度缓冲）。
    ///
    /// 借用不绑 `RenderPass` 生命周期（wgpu 30 `set_pipeline`/`set_bind_group`
    /// 均不要求 pass 同寿）：世界场景逐实体宿主在同一 pass 内多对象发射。
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>) {
        if self.batches.is_empty() {
            return;
        }
        pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        for b in &self.batches {
            let p_idx = self.emitter_pipeline[b.emitter_index];
            pass.set_pipeline(&self.pipelines[p_idx].1);
            pass.set_bind_group(0, &self.emitter_binds[b.emitter_index], &[]);
            pass.draw_indexed(b.index_start..b.index_start + b.index_count, 0, 0..1);
        }
    }

    pub fn active_batch_count(&self) -> usize {
        self.batches.len()
    }
}
