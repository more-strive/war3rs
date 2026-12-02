//! 模型动画步进（`FUN_6f77a360`）、精灵变换 `T·R·S`（`FUN_6f12e120`/`6f12f0a0`）与
//! 设备流包装边界（`FUN_6f0e34b0`/`6f0e35b0`）（E-0300 增补十四 A–C 节消费·w44⑱ W19-W）。
//!
//! 摘要：`evidence/summaries/e0300-w18-ribb-geoset-probe.txt`（sha256 `4f780574…`，`PASS=97 / FAIL=0`）。

use crate::render::ribbon::NodeMat3x4;

// ── 地址与常量锚（E-0300 增补十四 A–C） ──

/// `FUN_6f77a1e0`（模型动画内层步进体）。
pub const FN_MODEL_ANIM_STEP_INNER: u32 = 0x6f77_a1e0;
/// `FUN_6f77ba30`（单序列循环取模/非循环 bit31 钳位推进体）。
pub const FN_MODEL_SEQ_ADVANCE: u32 = 0x6f77_ba30;
/// `FUN_6f77be00`（循环序列欧氏取模助手）。
pub const FN_MODEL_SEQ_EUCLID_MOD: u32 = 0x6f77_be00;
/// `FUN_6f77b8a0`（全局序列取模步进体）。
pub const FN_MODEL_GLOBAL_SEQ_STEP: u32 = 0x6f77_b8a0;
/// `FUN_6f12f0a0`（精灵变换应用与看板相机参 `cam_eye`/`cam_target` 透传体）。
pub const FN_SPRITE_APPLY_XFORM: u32 = 0x6f12_f0a0;
/// `FUN_6f0e34b0`（设备材质绑定包装 → 虚表槽 38 `FUN_6f0e5840`）。
pub const FN_GX_BIND_MAT: u32 = 0x6f0e_34b0;
/// `FUN_6f0e5840`（设备槽 38：6-dword `CGxMat` 拷贝与影子对比置 `+0x520` 脏标）。
pub const FN_GX_DEV_SLOT38_MAT: u32 = 0x6f0e_5840;
/// `FUN_6f0e35b0`（设备 13 参顶点流包装 → 虚表槽 26 `FUN_6f0f17a0`）。
pub const FN_GX_SET_VERTEX_STREAM: u32 = 0x6f0e_35b0;
/// `FUN_6f0f17a0`（设备槽 26：写入流表 `0x6fbc5f74..a4` 并对空指针填固定哨兵）。
pub const FN_GX_DEV_SLOT26_STREAM: u32 = 0x6f0f_17a0;

/// `0x6fb66e34`：`CNullStatus` 全局空状态对象（勘误②：非「默认精灵模型」；RTTI `.?AUCNullStatus@@`）。
pub const CNULL_STATUS_GLOBAL_VA: u32 = 0x6fb6_6e34;
/// `CNullStatus` 虚表地址（`[0x6fb66e34]` = `0x6f96176c`）。
pub const CNULL_STATUS_VFT_VA: u32 = 0x6f96_176c;
/// `FUN_6f12e120` 旋转跳过阈值 `2^-22`（`0x34800000 @ 0x6f95a884`）。
pub const SPRITE_ANGLE_EPS: f32 = f32::from_bits(0x3480_0000);
/// `FUN_6f12f0a0` 非单位缩放判定阈值 `2^-20`（`0x35800000 @ 0x6f961838`）。
pub const SPRITE_SCALE_EPS: f32 = f32::from_bits(0x3580_0000);
/// `sprite+0x94 bit2`：非单位缩放标志位。
pub const SPRITE_FLAG_NON_UNIT_SCALE: u32 = 0x04;
/// 序列运行态 `state_flags` 首次越界完成位（`bit31`）。
pub const SEQ_STATE_FLAG_FINISHED_ONCE: u32 = 0x8000_0000;
/// 动画全局暂停/局部暂停位（`anim+0x54 bit3`）。
pub const ANIM_FLAG_PAUSED: u32 = 0x08;
/// 动画首步增量清零位（`anim+0x54 bit5`）。
pub const ANIM_FLAG_RESET_DT_ONCE: u32 = 0x20;
/// 动画发射器与全局序列活跃位（`anim+0x54 bit7`）。
pub const ANIM_FLAG_EMITTERS_ACTIVE: u32 = 0x80;
/// 设备槽 26 空指针缺省法线哨兵地址（`[0.0, 1.0, 0.0]`）。
pub const GX_STREAM_SENTINEL_NORM_VA: u32 = 0x6fb6_6da4;
/// 设备槽 26 空指针缺省法线值。
pub const GX_STREAM_SENTINEL_NORM: [f32; 3] = [0.0, 1.0, 0.0];
/// 设备槽 26 空指针缺省颜色哨兵地址（`0xffffffff`）。
pub const GX_STREAM_SENTINEL_COLOR_VA: u32 = 0x6fb6_6db0;
/// 设备槽 26 空指针缺省颜色值。
pub const GX_STREAM_SENTINEL_COLOR: u32 = 0xffff_ffff;
/// 设备槽 26 空指针缺省 UV0/UV1 哨兵地址。
pub const GX_STREAM_SENTINEL_UV_VA: u32 = 0x6fbc_5fa8;

// ── Q2-1：模型动画步进（FUN_6f77a360 → 6f77a1e0 → 6f77ba30） ──

/// 单条序列静态定义（`[model_data+0x18] + idx*0x8c`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelAnimSeqDef {
    pub start_ms: i32,
    pub end_ms: i32,
    /// `+0x0c bit0`：`true` = 非循环（钳位并置 `bit31`）；`false` = 循环（欧氏取模）。
    pub non_looping: bool,
}

/// 单条序列运行态（`[anim+0x08] + idx*0x10`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelAnimSeqState {
    pub cur_ms: i32,
    /// `state_flags & 0x7fff_ffff == 0` 表示未播放；`bit31` 为非循环首次越界完成标。
    pub state_flags: u32,
    /// `+0x08`：单序列回调标识（0 表示无回调）。
    pub per_seq_cb_id: u32,
    /// `+0x0c`：单序列回调用户参数。
    pub per_seq_ud: u32,
}

/// 模型动画实例运行态（`FUN_6f77a360` 消费对象）。
#[derive(Debug, Clone, PartialEq)]
pub struct ModelAnimState {
    /// `+0x3c`：动画级回调标识（0 表示无回调）。
    pub anim_cb_id: u32,
    /// `+0x40`：动画级回调用户参数。
    pub anim_cb_ud: u32,
    /// `+0x48`：实例动画倍速。
    pub speed: f32,
    /// `+0x4c`：内部毫秒时钟。
    pub clock_ms: i32,
    /// `+0x50`：最近一步四舍五入后的整数毫秒增量。
    pub last_scaled_dt: i32,
    /// `+0x54`：控制旗标（`bit3`=暂停、`bit5`=清一次 `raw_dt`、`bit7`=发射器/全局序列活跃）。
    pub flags: u32,
    /// `+0x58`：当前序列下标。
    pub cur_seq: u8,
    /// `+0x94/+0x98`：`PREM` 发射器动画态 `dt_sec (+0x7c)` 槽。
    pub prem_dt_secs: Vec<f32>,
    /// `+0x9c/+0xa0`：`PRE2` 发射器动画态 `dt_sec (+0x88)` 槽。
    pub pre2_dt_secs: Vec<f32>,
    /// `+0xa4/+0xa8`：`RIBB` 发射器动画态 `dt_sec (+0x70)` 槽。
    pub ribb_dt_secs: Vec<f32>,
}

/// `FUN_6f77a360 → FUN_6f77a1e0 → FUN_6f77ba30`：模型动画步进状态机。
///
/// 返回 `false` 表示序列越界触发的回调返回了 `false`（早退并跳过发射器 `dt_sec` 写入，
/// 即 `FUN_6f12ef70` 看到的早退信号）；否则广播 `dt_sec = raw_dt * 0.001f` 后返回 `true`。
#[allow(clippy::too_many_arguments)]
pub fn step_model_anim(
    anim: &mut ModelAnimState,
    seq_defs: &[ModelAnimSeqDef],
    seq_states: &mut [ModelAnimSeqState],
    dt_ms: i32,
    global_speed: f32,
    global_paused: bool,
    mut invoke_cb: impl FnMut(u32, u32) -> bool,
) -> bool {
    let new_clock_ms = anim.clock_ms.wrapping_add(dt_ms);
    let raw_dt = if anim.flags & ANIM_FLAG_RESET_DT_ONCE != 0 {
        anim.flags &= !ANIM_FLAG_RESET_DT_ONCE;
        0.0f32
    } else {
        (new_clock_ms.wrapping_sub(anim.clock_ms) as f32) * global_speed
    };
    anim.clock_ms = new_clock_ms;

    let paused = (anim.flags & ANIM_FLAG_PAUSED != 0) || global_paused;
    if paused {
        anim.last_scaled_dt = 0;
    } else {
        let scaled = raw_dt * anim.speed;
        let scaled_dt = scaled.round() as i32;
        anim.last_scaled_dt = scaled_dt;

        let idx = anim.cur_seq as usize;
        if let (Some(def), Some(st)) = (seq_defs.get(idx), seq_states.get_mut(idx)) {
            if st.state_flags & 0x7fff_ffff != 0 {
                let len = def.end_ms - def.start_ms;
                let rel = (st.cur_ms - def.start_ms).wrapping_add(scaled_dt);
                let out_of_range = len <= 0 || rel >= len || rel < 0;
                let mut fire_cb = false;
                if out_of_range {
                    if def.non_looping {
                        if st.state_flags & SEQ_STATE_FLAG_FINISHED_ONCE == 0 {
                            fire_cb = true;
                        }
                        st.state_flags |= SEQ_STATE_FLAG_FINISHED_ONCE;
                        st.cur_ms = if rel < 0 { def.start_ms } else { def.end_ms };
                    } else {
                        fire_cb = true;
                        st.cur_ms = if len > 0 {
                            def.start_ms + rel.rem_euclid(len)
                        } else {
                            def.start_ms
                        };
                    }
                } else {
                    st.cur_ms = def.start_ms + rel;
                }

                if fire_cb {
                    if anim.anim_cb_id != 0 && !invoke_cb(anim.anim_cb_id, anim.anim_cb_ud) {
                        return false;
                    }
                    if st.per_seq_cb_id != 0 && !invoke_cb(st.per_seq_cb_id, st.per_seq_ud) {
                        return false;
                    }
                }
            }
        }
    }

    if anim.flags & ANIM_FLAG_EMITTERS_ACTIVE != 0 {
        let dt_sec = raw_dt * 0.001f32;
        for slot in &mut anim.prem_dt_secs {
            *slot = dt_sec;
        }
        for slot in &mut anim.pre2_dt_secs {
            *slot = dt_sec;
        }
        for slot in &mut anim.ribb_dt_secs {
            *slot = dt_sec;
        }
    }
    true
}

// ── Q2-2：精灵变换 T·R·S（FUN_6f12e120 / 6f12f0a0） ──

/// `FUN_6f12e120(pos, axis, angle_rad, scale)`：精确构建列主 3×4 矩阵 **`T(pos)·R(axis, angle)·S(scale)`**。
///
/// 当 `|angle_rad| < 2^-22`（`0x34800000`）时跳过旋转直接输出 `T(pos)·S(scale)`。
pub fn build_sprite_trs_matrix(
    pos: [f32; 3],
    axis: [f32; 3],
    angle_rad: f32,
    scale: f32,
) -> NodeMat3x4 {
    if angle_rad.abs() < SPRITE_ANGLE_EPS {
        return NodeMat3x4 {
            cols: [[scale, 0.0, 0.0], [0.0, scale, 0.0], [0.0, 0.0, scale], pos],
        };
    }
    let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    let (ux, uy, uz) = if len > 0.0 {
        (axis[0] / len, axis[1] / len, axis[2] / len)
    } else {
        (0.0, 0.0, 1.0)
    };
    let (s, c) = angle_rad.sin_cos();
    let omc = 1.0 - c;
    // 右手 Rodrigues 旋转矩阵列主序，再右乘均匀缩放 S(scale)。
    let col0 = [
        (c + ux * ux * omc) * scale,
        (uy * ux * omc + uz * s) * scale,
        (uz * ux * omc - uy * s) * scale,
    ];
    let col1 = [
        (ux * uy * omc - uz * s) * scale,
        (c + uy * uy * omc) * scale,
        (uz * uy * omc + ux * s) * scale,
    ];
    let col2 = [
        (ux * uz * omc + uy * s) * scale,
        (uy * uz * omc - ux * s) * scale,
        (c + uz * uz * omc) * scale,
    ];
    NodeMat3x4 {
        cols: [col0, col1, col2, pos],
    }
}

/// `FUN_6f12f0a0`：按 `|scale - 1.0| >= 2^-20` 更新 `sprite+0x94 bit2` 并返回构建的 3×4 变换矩阵。
pub fn apply_sprite_xform_flags(sprite_flags: &mut u32, scale: f32) {
    if (scale - 1.0).abs() >= SPRITE_SCALE_EPS {
        *sprite_flags |= SPRITE_FLAG_NON_UNIT_SCALE;
    } else {
        *sprite_flags &= !SPRITE_FLAG_NON_UNIT_SCALE;
    }
}

// ── Q2-3：设备包装边界（FUN_6f0e34b0 / 6f0e5840 与 FUN_6f0e35b0 / 6f0f17a0） ──

/// `FUN_6f0e34b0` → 槽 38 `FUN_6f0e5840`：`CGxMat` 6-dword 影子比对与脏标状态（`+0x38c/+0x508/+0x520`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GxMatShadowState {
    /// `dev+0x38c`：当前绑定 6 dword `CGxMat`。
    pub current: [u32; 6],
    /// `dev+0x508`：影子 6 dword `CGxMat`。
    pub shadow: [u32; 6],
    /// `dev+0x520`：脏标（`0`=与影子一致，`1`=存在差异）。
    pub dirty: u32,
}

impl GxMatShadowState {
    /// `FUN_6f0e5840`：拷贝 6 dword 至 `current`，逐 dword 对比 `shadow`，全同置 `dirty=0` 否则 `1`。
    pub fn apply(&mut self, mat: [u32; 6]) -> u32 {
        self.current = mat;
        self.dirty = if self.current == self.shadow { 0 } else { 1 };
        self.dirty
    }
}

/// `FUN_6f0e35b0` 13 参顶点流输入（调用前原始指针与步幅）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GxVertexStreamInput {
    pub vert_count: u32,
    pub pos_ptr: u32,
    pub pos_stride: u32,
    pub norm_ptr: u32,
    pub norm_stride: u32,
    pub col_ptr: u32,
    pub col_stride: u32,
    pub unk_ptr: u32,
    pub unk_stride: u32,
    pub uv0_ptr: u32,
    pub uv0_stride: u32,
    pub uv1_ptr: u32,
    pub uv1_stride: u32,
}

/// `FUN_6f0e35b0` → 槽 26 `FUN_6f0f17a0` 转发后的标准化 13 参与空指针缺省哨兵绑定。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GxVertexStreamForwarded {
    /// 递增后的全局批计数（`[0x6fbc543c]`）。
    pub batch_counter: u32,
    /// 经空指针步幅清零后的 13 参精确序列（对齐 `Q2_emu_e35b0_null_stride_zero`）。
    pub args_13: [u32; 13],
    /// 槽 26 落盘后实际生效的法线/颜色/UV0/UV1 源地址（空指针替换为固定哨兵 VA）。
    pub resolved_norm_va: u32,
    pub resolved_col_va: u32,
    pub resolved_uv0_va: u32,
    pub resolved_uv1_va: u32,
}

/// `FUN_6f0e35b0`：递增批计数，对 5 组 `(norm/col/unk/uv0/uv1)` 执行 `ptr==0 ⇒ stride=0`，
/// 并给出槽 26 `FUN_6f0f17a0` 缺省哨兵绑定地址。
pub fn forward_gx_vertex_stream(
    batch_counter: &mut u32,
    inp: GxVertexStreamInput,
) -> GxVertexStreamForwarded {
    *batch_counter = batch_counter.wrapping_add(1);
    let norm_stride = if inp.norm_ptr == 0 {
        0
    } else {
        inp.norm_stride
    };
    let col_stride = if inp.col_ptr == 0 { 0 } else { inp.col_stride };
    let unk_stride = if inp.unk_ptr == 0 { 0 } else { inp.unk_stride };
    let uv0_stride = if inp.uv0_ptr == 0 { 0 } else { inp.uv0_stride };
    let uv1_stride = if inp.uv1_ptr == 0 { 0 } else { inp.uv1_stride };
    let args_13 = [
        inp.vert_count,
        inp.pos_ptr,
        inp.pos_stride,
        inp.norm_ptr,
        norm_stride,
        inp.col_ptr,
        col_stride,
        inp.unk_ptr,
        unk_stride,
        inp.uv0_ptr,
        uv0_stride,
        inp.uv1_ptr,
        uv1_stride,
    ];
    GxVertexStreamForwarded {
        batch_counter: *batch_counter,
        args_13,
        resolved_norm_va: if inp.norm_ptr == 0 {
            GX_STREAM_SENTINEL_NORM_VA
        } else {
            inp.norm_ptr
        },
        resolved_col_va: if inp.col_ptr == 0 {
            GX_STREAM_SENTINEL_COLOR_VA
        } else {
            inp.col_ptr
        },
        resolved_uv0_va: if inp.uv0_ptr == 0 {
            GX_STREAM_SENTINEL_UV_VA
        } else {
            inp.uv0_ptr
        },
        resolved_uv1_va: if inp.uv1_ptr == 0 {
            GX_STREAM_SENTINEL_UV_VA
        } else {
            inp.uv1_ptr
        },
    }
}

/// 三处 `FUN_6f0e35b0` 调用边界预设（E-0300 增补十四 C.3 对齐表）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GxStreamCallerBoundary {
    /// 地面 `6f7377b0@0x6f737828`：`pos(12) + norm(12) + uv0(8)`，其余空。
    Ground,
    /// 水体 `6f737960@0x6f737a01`：`pos(12) + const norm(0,0,1) stride=0 + col(4) + uv0(8)`。
    Water,
    /// 丝带 `6f19bc20@0x6f19bc65`：`pos(0x14) + uv0(pos+0xc, 0x14)`，其余空。
    Ribbon,
}

impl GxStreamCallerBoundary {
    /// 按调用方契约生成对应的步幅描述 `(pos, norm, col, unk, uv0, uv1)`。
    pub const fn expected_strides(self) -> [u32; 6] {
        match self {
            Self::Ground => [12, 12, 0, 0, 8, 0],
            Self::Water => [12, 0, 4, 0, 8, 0],
            Self::Ribbon => [0x14, 0, 0, 0, 0x14, 0],
        }
    }

    /// 对应 `Game.dll` 调用站点 VA。
    pub const fn call_site_va(self) -> u32 {
        match self {
            Self::Ground => 0x6f73_7828,
            Self::Water => 0x6f73_7a01,
            Self::Ribbon => 0x6f19_bc65,
        }
    }
}
