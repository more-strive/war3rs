//! PRE2 粒子·发射器描述面：filterMode/headOrTail/segment/键轨槽/PRE2 旗标/实例与顶点
//! （E-0322 C1–C5；2026-12-11 自 `particle2.rs` 外移）。

use super::*;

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

    /// filter 级深度写视面（E-0322 事实②；合并记录字＝[`Particle2Desc::render_state_record`]）。
    pub fn depth_write(self) -> bool {
        self.state_flags() & 0x8 == 0
    }

    /// filter 级关雾视面（E-0322 事实②；合并记录字含 Unfogged bit1＝记录级视面）。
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
    /// 由解析轨与序列表构槽（E-0322 C2 采样载体；`global_seq_id!=0xffffffff`＝
    /// GLBS 域轨不取序列区间）。pub 面＝序列钟向量构造（R-EV3-2）。
    pub fn from_opt(track: &Option<KeyTrackF32>, sequences: &[(u32, u32)]) -> Option<Self> {
        let t = track.as_ref()?.clone();
        let ranges = if t.global_seq_id == 0xffff_ffff {
            frame_ranges(&t.frames, sequences)
        } else {
            Vec::new()
        };
        Some(Self { track: t, ranges })
    }

    pub(super) fn sample(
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

pub(super) fn particle_texture_slot(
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
        // dwords4b = [texture_id, squirt, priority_plane, replaceable_id]（事实②）。
        // R-EV3-3 负结论维持：replaceable_id=`[record+0x210]`（安装体 `[ebx+0x150]`）
        // 安装体全 `[ebx+disp]` 读集 42 项零命中（摘要 `Q4_replaceable_150_zero_reads`）
        // ＝安装时不消费——本解码不读 `dwords4b[3]`，模板贴图仅按 texture_id→TEXS。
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

    /// 24B 渲染态记录旗字（E-0326 增补三 事实⑮·R-EV3-3；`FUN_6f19efc0` 随 24B
    /// 记录拷入 `[emitter+0x16c..0x183]`——旧 `[+0x18c]` 纹理引用 `04f1a0` 释放→
    /// 新 tex `04f200` 挂引用→记录拷贝，真站链 `0x6f13e3c6 FUN_6f197450`→
    /// `0x6f13e427 FUN_6f19efc0`）。
    ///
    /// 组态序＝安装体 `0x6f13e3a0..0x6f13e410`：filter_mode 附加旗标（事实②
    /// 跳表 `{0x8,0xa,0xa,0xa,0x0}`）→ node flags `0x8000`(Unshaded)→`or 1`
    /// （关光照，`0x6f13e3e8/e3f0`）→ `0x40000`(Unfogged)→`or 2`（关雾，
    /// `0x6f13e3f6/e3fe`）。bit0=关光照／bit1=关雾（Unfogged 或加色/调制档）／
    /// bit3=关深度写；`0x10000`(SortFarZ)→`FUN_6f19f060(1)` 排序门（不进本字）。
    pub fn render_state_record(&self) -> u32 {
        let mut rec = self.filter_mode.state_flags();
        if self.unshaded {
            rec |= 1;
        }
        if self.unfogged {
            rec |= 2;
        }
        rec
    }

    /// 粒子是否施加场景雾（记录 bit1 清：R-EV3-3 单源——Unfogged 或加色/调制档
    /// 均置 bit1）。
    pub fn receives_fog(&self) -> bool {
        self.render_state_record() & 0x2 == 0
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
