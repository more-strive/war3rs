//! CFrame 槽14 事件派发机械·合成事件族/层回调规范/层遍历/捕获与拖放步进/帧层进入离开/
//! 拆挂关闭锚（E-0333 HUD-EV8/EV10；2026-12-11 自 `frame_slot14.rs` 外移）。

use super::*;

// ─────────────────────────
// EV10 §C 八回调遍历消费体（C-EV10-3；S3＋emu E4）
// ─────────────────────────

/// 合成事件类虚表（S3.1：`0x6f95655c`=CCharEvent／`0x6f956550`=CKeyEvent／
/// `0x6f956574`=CMouseEvent（拷贝 ctor [`MOUSE_COPY_CTOR_VA`] 写表））。
pub const CHAR_EVENT_VT: u32 = 0x6f95_655c;
pub const KEY_EVENT_VT: u32 = 0x6f95_6550;
pub const MOUSE_EVENT_VT: u32 = 0x6f95_6574;
/// 鼠标拷贝 ctor（＝[`TREE_WALK_PREPROCESS_VA`] 同体；E-0313 FHDRV-EV5④
/// 互逆常数同体消费）。
pub const MOUSE_COPY_CTOR_VA: u32 = 0x6f05_8560;
/// 拷贝产物字节数（0x34B＝emu E4.8 真产物）。
pub const MOUSE_EVENT_BYTES: usize = 0x34b;
/// 源坐标缩放常数位型与 VA（`[0x6f97b49c]=0x3f4ccccd`=0.8f／
/// `[0x6f97b498]=0x3f19999a`=0.6f；E-0313 在档字节钉，施加于源 +0x14/+0x18）。
pub const MOUSE_COORD_SCALE_X_BITS: u32 = 0x3f4c_cccd;
pub const MOUSE_COORD_SCALE_Y_BITS: u32 = 0x3f19_999a;
pub const MOUSE_COORD_SCALE_X_VA: u32 = 0x6f97_b49c;
pub const MOUSE_COORD_SCALE_Y_VA: u32 = 0x6f97_b498;
/// 源事件 36B 存档槽字节数（`[top+0x8d4..0x8f4]`；＝[`EVENT_COPY_OFF`] 同槽）。
pub const TREE_ARCHIVE_BYTES: usize = 36;

/// 事件类（[`LAYER_CALLBACKS`] 规范域）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventClass {
    /// 层0：CCharEvent 合成（源前三 dword）。
    Char,
    /// 层1：CKeyEvent 合成（源前四 dword）。
    Key,
    /// 层2：树走查布防侧（36B 存档＋捕获帧换座）。
    TreeWalk,
    /// 层2：捕获帧布防臂（slot20）。
    CaptureArm,
    /// 层2：拖拽释放臂（slot21）。
    DragRelease,
    /// 层3：CMouseEvent 拷贝（0x34B＋键改写＋坐标缩放）。
    Mouse,
}

/// 八回调规范（层／体 VA／条数／帧侧虚槽偏移／事件键／事件类；条数＝
/// S3.2–S3.9 钉、虚槽＝S3.11–S3.18 站 `call [eax+off]`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayerCallbackSpec {
    pub layer: u8,
    pub body_va: u32,
    pub instr: usize,
    pub slot_vt_off: usize,
    pub key: u32,
    pub event: EventClass,
}

/// 八回调全表（布防站序）。
pub const LAYER_CALLBACKS: [LayerCallbackSpec; 8] = [
    LayerCallbackSpec {
        layer: 0,
        body_va: 0x6f0b_79a0,
        instr: 62,
        slot_vt_off: 0x40,
        key: 0x4006_0067,
        event: EventClass::Char,
    },
    LayerCallbackSpec {
        layer: 1,
        body_va: 0x6f0b_7a50,
        instr: 65,
        slot_vt_off: 0x44,
        key: 0x4006_0064,
        event: EventClass::Key,
    },
    LayerCallbackSpec {
        layer: 1,
        body_va: 0x6f0b_7b10,
        instr: 65,
        slot_vt_off: 0x48,
        key: 0x4006_0065,
        event: EventClass::Key,
    },
    LayerCallbackSpec {
        layer: 1,
        body_va: 0x6f0b_7bd0,
        instr: 65,
        slot_vt_off: 0x4c,
        key: 0x4006_0066,
        event: EventClass::Key,
    },
    LayerCallbackSpec {
        layer: 2,
        body_va: 0x6f0b_7fd0,
        instr: 85,
        slot_vt_off: 0x38,
        key: 0x4005_00ca,
        event: EventClass::TreeWalk,
    },
    LayerCallbackSpec {
        layer: 2,
        body_va: 0x6f0b_7f40,
        instr: 48,
        slot_vt_off: 0x50,
        key: 0x4005_00c8,
        event: EventClass::CaptureArm,
    },
    LayerCallbackSpec {
        layer: 2,
        body_va: 0x6f0b_80d0,
        instr: 48,
        slot_vt_off: 0x54,
        key: 0x4005_00c9,
        event: EventClass::DragRelease,
    },
    LayerCallbackSpec {
        layer: 3,
        body_va: 0x6f0b_8160,
        instr: 56,
        slot_vt_off: 0x58,
        key: 0x4005_00cd,
        event: EventClass::Mouse,
    },
];

/// 层0 合成 CCharEvent（0x20B 头域；E4.1 逐域）：`+0` vt／`+4` 0／`+8` 键
/// 0x40060067／`+0xc` 0／`+0x10..+0x20`＝源事件前三 dword。
pub fn synth_char_event(source: &[u32; 3]) -> [u32; 8] {
    [
        CHAR_EVENT_VT,
        0,
        0x4006_0067,
        0,
        source[0],
        source[1],
        source[2],
        0,
    ]
}

/// 层1 合成 CKeyEvent（0x24B 头域；E4.5–E4.7 逐域）：`+0` vt／`+4` 0／
/// `+8` 键／`+0xc` 0／`+0x10..+0x24`＝源前四 dword。
pub fn synth_key_event(key: u32, source: &[u32; 4]) -> [u32; 10] {
    [
        KEY_EVENT_VT,
        0,
        key,
        0,
        source[0],
        source[1],
        source[2],
        source[3],
        0,
        0,
    ]
}

/// CMouseEvent 拷贝（[`MOUSE_COPY_CTOR_VA`] 真产物 0x34B；`source`＝源事件
/// 字节 ≥[`MOUSE_EVENT_BYTES`]，不足 ⇒ None＝引擎界内读取、产品不越界
/// 产值）。头域重建（E4.8 逐域）：`+0` vt／`+4` 0／`+8` 键改写 0x400500cd／
/// `+0xc` 0／`+0x10..+0x24`＝**源头 5 dword**（源 `+0x0..+0x14` 平移）／
/// `+0x24`/`+0x28`＝源 `+0x14`/`+0x18` ×(0.8f,0.6f)（f32 位型施加；位级
/// 权威＝emu E4.8 模型逐字节相等在档）／`+0x2c/+0x30`＝源 `+0x1c/+0x20`
/// 平移／尾段 `+0x34..`＝源 `+0x34..` 平拷。
pub fn mouse_copy_event(key: u32, source: &[u8]) -> Option<Vec<u8>> {
    if source.len() < MOUSE_EVENT_BYTES {
        return None;
    }
    let mut out = vec![0u8; MOUSE_EVENT_BYTES];
    out[0..4].copy_from_slice(&MOUSE_EVENT_VT.to_le_bytes());
    out[8..12].copy_from_slice(&key.to_le_bytes());
    out[0x10..0x24].copy_from_slice(&source[0x00..0x14]);
    let sx = f32::from_bits(MOUSE_COORD_SCALE_X_BITS);
    let sy = f32::from_bits(MOUSE_COORD_SCALE_Y_BITS);
    let ox = f32::from_le_bytes(source[0x14..0x18].try_into().ok()?);
    let oy = f32::from_le_bytes(source[0x18..0x1c].try_into().ok()?);
    out[0x24..0x28].copy_from_slice(&(ox * sx).to_le_bytes());
    out[0x28..0x2c].copy_from_slice(&(oy * sy).to_le_bytes());
    out[0x2c..0x34].copy_from_slice(&source[0x1c..0x24]);
    out[0x34..].copy_from_slice(&source[0x34..]);
    Some(out)
}

/// 层槽遍历回调（层0/1/3 形；[`LAYER_CALLBACKS`] 规范；E4.1–E4.8）：按
/// 槽存储序逐帧调 `handler`（帧侧 `call [vt+slot]` 注入口），**首非零
/// 断链**；返回 `!handled`（`sete al`：有处理返 0／全零或空层返 1）。
pub fn layer_traverse(slot: &LayerSlotState, mut handler: impl FnMut(u32) -> u32) -> u32 {
    let mut handled = false;
    for node in &slot.data {
        if handler(node.0) != 0 {
            handled = true;
            break;
        }
    }
    if handled {
        0
    } else {
        1
    }
}

/// 捕获帧布防臂（FUN_6f0b7f40 逐式；E4.12–E4.14）：捕获帧存在 ∧ 无拖拽帧
/// ⇒ 捕获帧 slot20（键 0x400500c8）→ `[top+0x170]`=捕获帧、返 0；拖拽帧
/// 已存在 ⇒ 零调用返 1；无捕获帧 ⇒ 零调用返 1。
pub fn capture_arm_step(top: &mut SimpleTopState, handler: impl FnOnce(u32) -> u32) -> u32 {
    match (top.captured_frame, top.drag_frame) {
        (Some(cap), None) => {
            let _ = handler(cap);
            top.drag_frame = Some(cap);
            0
        }
        _ => 1,
    }
}

/// 拖拽释放臂（FUN_6f0b80d0 逐式；E4.15–E4.16）：拖拽帧存在 ⇒ 其 slot21
/// （键 0x400500c9）→ `[top+0x170]` 清零、返 0；空 ⇒ 零调用返 1。
pub fn drag_release_step(top: &mut SimpleTopState, handler: impl FnOnce(u32) -> u32) -> u32 {
    match top.drag_frame.take() {
        Some(drag) => {
            let _ = handler(drag);
            0
        }
        None => 1,
    }
}

// ─────────────────────────
// EV10 §C 帧侧进出层与 slot25/26 成对（S3.37–S3.46）
// ─────────────────────────

/// 帧进层（FUN_6f0b95d0 22 条 ret 8；S3.38）：位 `[frame+0x8c]` 未置 ∧
/// 已挂 top `[frame+0x94]` → 登记（[`LAYER_QUEUE_BODY_VA`]）→ 置位。
pub const FRAME_ENTER_LAYER_VA: u32 = 0x6f0b_95d0;
/// 帧离层（FUN_6f0b9570 22 条 ret 4 对偶出队清位；S3.39）。
pub const FRAME_LEAVE_LAYER_VA: u32 = 0x6f0b_9570;
/// 帧层兴趣位槽 `[frame+0x8c]`（＝[`TRIGGER_SLOT_LAYERS_OFF`] 同槽）。
pub const FRAME_LAYER_BITS_OFF: usize = 0x8c;
/// 挂接旗槽 `[frame+0x94]`（＝[`TRIGGER_SLOT_GATE94_OFF`] 同槽）。
pub const FRAME_ATTACHED_OFF: usize = 0x94;
/// 帧侧进出层 E8 宿主站（S3.41 在档 8 处；业务语义＝EV10 移交沿留）。
pub const FRAME_LAYER_HOST_SITES: [u32; 8] = [
    0x6f0b_b38d,
    0x6f0c_18b0,
    0x6f37_ec52,
    0x6f38_0e3f,
    0x6f38_0f19,
    0x6f38_3d92,
    0x6f38_4d22,
    0x6f39_221d,
];

/// 帧层位域（[`FRAME_LAYER_BITS_OFF`]/[`FRAME_ATTACHED_OFF`] 宿主侧镜像）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FrameLayerBits {
    pub layer_bits: u32,
    pub attached: bool,
}

/// 帧进层（真值＝已登记）；未挂 top／位已置 ⇒ 零副作用返 false。
pub fn frame_enter_layer(frame: &mut FrameLayerBits, layer: u8, register: impl FnOnce()) -> bool {
    if frame.attached && frame.layer_bits & (1 << layer) == 0 {
        register();
        frame.layer_bits |= 1 << layer;
        true
    } else {
        false
    }
}

/// 帧离层（真值＝已出队清位）；未挂 top／位未置 ⇒ 零副作用返 false。
pub fn frame_leave_layer(frame: &mut FrameLayerBits, layer: u8, dequeue: impl FnOnce()) -> bool {
    if frame.attached && frame.layer_bits & (1 << layer) != 0 {
        dequeue();
        frame.layer_bits &= !(1 << layer);
        true
    } else {
        false
    }
}

/// 摘离 top 槽体 slot25（FUN_6f0b96b0 42 条两出口各 ret，sha16
/// `d0319f4719c0c0a3`；四层位环出队→[`DETACH_CHILD_HELPER_VA`] 摘子对象→
/// slot12→挂接旗清零→子帧 slot25 级联→恒返 1；slot25 E8 零站＝S3.44）。
pub const DETACH_TOP_BODY_VA: u32 = 0x6f0b_96b0;
pub const DETACH_TOP_INSTR: usize = 42;
/// 摘子对象体（调用站钉＝EV10 移交沿留：体级未转录）。
pub const DETACH_CHILD_HELPER_VA: u32 = 0x6f0b_8980;
/// slot25 虚槽偏移（`[vt+0x64]`；52 表与 slot26 成对＝S3.45）。
pub const SLOT25_VT_OFF: usize = 0x64;
/// slot25/slot26 成对计数（52 张 RTTI 具名虚表 `[vt+0x64]`=
/// [`DETACH_TOP_BODY_VA`] ∧ `[vt+0x68]`=[`TRIGGER_SLOT_BODY_VA`]＝S3.45；
/// ＝[`SIMPLE_FRAME_SLOT26_VTS`] 同集）。
pub const SLOT25_26_PAIRED_VT_COUNT: usize = 52;
/// 新捕获帧通知虚槽（slot23＝`[vt+0x5c]`；树走查换座站 0x6f0b80a8）。
pub const NEW_CAPTURED_NOTIFY_VT_OFF: usize = 0x5c;
/// CSimpleFrame 关停体（0x6f0b8f30；写表 [`SHUTDOWN_FRAME_VT`]=
/// `.?AVCSimpleFrame@@`→四层位环出队→摘子对象→摘 +0x178 链→
/// `[frame+0x68]`=0；S3.46）。
pub const SIMPLE_FRAME_SHUTDOWN_BODY_VA: u32 = 0x6f0b_8f30;
pub const SHUTDOWN_FRAME_VT: u32 = 0x6f95_c8a4;
pub const SHUTDOWN_CHAIN_OFF: usize = 0x178;
pub const SHUTDOWN_ENABLED_OFF: usize = 0x68;
/// 挂 top 槽体（FUN_6f0ba100）挂接旗写站（0x6f0ba164 `[frame+0x94]=1`）；
/// 四层位环登记站＝[`TRIGGER_SLOT_LAYER_CALL_SITE`] 同站 0x6f0ba141。
pub const ATTACH_FLAG_SITE: u32 = 0x6f0b_a164;

/// 挂 top 体逐式（S3.42）：四层位环逐位以优先级 −1 重登记→挂接旗
/// `[frame+0x94]`=1。体条数两读并存：EV9 e0333j 形 [`TRIGGER_SLOT_INSTR`]
/// =52／EV10 e0333k S3.42 形 n=34（sha16 `a5027005040ef64d`）＝回扫边界
/// 判据差异，勘误候选归归属窗（两读并存不互删）。
pub const ATTACH_TOP_BODY_INSTR_E0333K: usize = 34;
pub const ATTACH_TOP_BODY_SHA16_E0333K: &str = "a5027005040ef64d";
