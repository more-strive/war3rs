//! CGxDeviceD3d 收口面（槽映射表+形状；**不实现 D3D9 本体**）。
//!
//! 消费证据（全部在库，零桥）：
//! - **E-0174 事实3（D3）**：CGxDeviceD3d vtable=`0x6f95d87c`（ctor 0x6f0e80f8
//!   `MOV [ESI],0x6f95d87c` 六字节断言 + 表头−4 COL 双源）；45 槽全量 dump；
//!   表尾+0xb4 邻接=`devchain::D3D_FORMAT_TABLE_VA`（0x6f95d930 格式表首项
//!   0x16——E-0175 E3 落位定案：格式表=D3D 表尾内联数据，非独立表）。
//! - **E-0142**：CGxDeviceD3d=默认后端（断言串直名/对象 0x1ef8B/D3D9 动态装载
//!   链 `devchain::FN_D3D_LOAD`）；槽锚：槽3=总装/槽5=模式重应用（GL 对偶）/
//!   槽7=gamma 第二应用体（E-0106）/槽15=清屏（GL/D3D 同址）。
//! - **E-0175 E3**：构造器清零 in_ECX[0x15f/0x160/0x161]（=0x57c/0x580/0x584
//!   各 4B）——同偏移双布局（OGL=HDC/HGLRC/原始 ramp 缓冲；D3D=清零/
//!   IDirect3D9*/IDirect3DDevice9*）。
//!
//! 建模口径：本模块只落**槽映射表与形状**（E-0142 适用范围明记「D3D9 后端
//! 实跑未证」）——trait 方法面全部为收口标记，不冒充 D3D 接口调用。

use crate::devchain::{BackendKind, STATE_SLOTS};
use crate::render::device::{
    CGxDevice, SLOT_ASSEMBLE, SLOT_FRAME, SLOT_MODE_RESWITCH, SLOT_RENDER_STATE_APPLY,
    SLOT_TEX_UPLOAD,
};

// ---------------------------------------------------------------------------
// 表身份与全量 45 槽（E-0174 摘要 D3D 列机械转录；活档复核见测试）
// ---------------------------------------------------------------------------

/// CGxDeviceD3d 派生表 VA（ctor imm32 + 表头−4 COL 双源，E-0174）。
pub const D3D_VTABLE_VA: u32 = 0x6f95_d87c;
/// D3D 表 COL VA（signature 0/offset 0/td=[`D3D_TD_VA`]）。
pub const D3D_COL_VA: u32 = 0x6fa7_08ac;
/// D3D 表 TD VA（+8 名串 `.?AVCGxDeviceD3d@@`）。
pub const D3D_TD_VA: u32 = 0x6fb7_e484;
pub const D3D_TD_NAME: &str = ".?AVCGxDeviceD3d@@";
/// D3D 表尾内联格式表落位（=表基+0xb4；E-0175 E3 定案）。
pub const D3D_TAIL_FORMAT_TABLE_OFF: usize = 0xb4;
/// D3D 构造器（写表点；清零 0x57c/0x580/0x584，E-0175 E3）。
pub const D3D_CTOR: u32 = 0x6f0e_80f0;
/// D3D 析构带写回点（0x6f95d87c xrefs 第二引用，E-0174）。
pub const D3D_DTOR_WRITEBACK: u32 = 0x6f0e_8310;

/// CGxDeviceD3d 派生表 45 槽（E-0174 摘要对照表 D3D 列）。
///
/// 锚位：槽3=0x6f0ebf70 总装（callers 空=虚调定案）/槽5=0x6f0ec050 模式重应用
/// （GL 0x6f0e7670 对偶）/槽7=0x6f0ec0d0 gamma 第二应用体（E-0106；GL 0x6f0e7750
/// 对偶）/槽14=0x6f0ecb40（FUN_6f0ec6b0 caller，E-0175 E3）/槽15=0x6f0e66f0
/// 清屏（GL/D3D 同址共享）/槽17=0x6f0ed080 帧呈现（GL 0x6f0f0cc0 对偶）。
pub const D3D_VTABLE_SLOTS: [u32; 45] = [
    0x6f0f_02b0, // 0
    0x6f0e_f170, // 1  状态 apply（D3D 特化；GL=devchain::STATE_APPLY 对偶）
    0x6f0e_8320, // 2
    0x6f0e_bf70, // 3  设备总装（GL 总装体对偶）
    0x6f0e_bff0, // 4
    0x6f0e_c050, // 5  模式重应用（GL FN_MODE_RETRY 对偶）
    0x6f0e_c030, // 6
    0x6f0e_c0d0, // 7  gamma 第二应用体（=devchain::GAMMA_SECOND_BODY）
    0x6f0e_c210, // 8
    0x6f0e_c230, // 9
    0x6f0e_50d0, // 10 三表同值
    0x6f0e_5010, // 11 三表同值
    0x6f0e_cc50, // 12
    0x6f0e_cce0, // 13
    0x6f0e_cb40, // 14 （FUN_6f0ec6b0 caller，E-0175 E3）
    0x6f0e_66f0, // 15 清屏色落点（三表同值）
    0x6f0e_d000, // 16
    0x6f0e_d080, // 17 帧呈现（基表槽17 帧调度对偶）
    0x6f0e_da00, // 18
    0x6f0e_d510, // 19
    0x6f0e_d940, // 20
    0x6f0e_dc10, // 21
    0x6f0e_70e0, // 22 三表同值
    0x6f0e_d840, // 23
    0x6f0e_7050, // 24 三表同值
    0x6f0e_7030, // 25 三表同值
    0x6f0e_ea50, // 26
    0x6f0e_ec20, // 27
    0x6f0e_e9f0, // 28
    0x6f0e_eda0, // 29
    0x6f0e_eea0, // 30
    0x6f0e_ed00, // 31
    0x6f0e_edb0, // 32
    0x6f0e_5690, // 33 三表同值
    0x6f0e_5660, // 34 三表同值
    0x6f0e_5760, // 35 三表同值
    0x6f0e_5140, // 36 三表同值
    0x6f0e_57e0, // 37 三表同值
    0x6f0e_5840, // 38 三表同值
    0x6f0e_e6c0, // 39 （GL 沿用基表而 D3D 特化）
    0x6f0e_e890, // 40
    0x6f0e_e810, // 41
    0x6f0f_09b0, // 42
    0x6f0f_0a00, // 43
    0x6f0e_8620, // 44
];

/// D3D 能力初始化体（E-0174 D4/E-0175 E5：GetDeviceCaps(0,HAL,caps@this+0x588)
/// →caps 区散转存；0x594&0x20000=D3DCAPS2_FULLSCREENGAMMA 无游戏侧置位方）。
pub const D3D_CAPS_INIT: u32 = 0x6f0e_c240;
/// D3D 适配器 VendorId/DeviceId 探测体（E-0174 D4；经仅-D3D 门 0x6f0e2e40→
/// E-0161 硬件首配播种链）。
pub const D3D_ADAPTER_PROBE: u32 = 0x6f0e_8350;

// ---------------------------------------------------------------------------
// 同偏移双布局（E-0175 E3 终裁表；形状级——字段语义按类分立）
// ---------------------------------------------------------------------------

/// `this+0x57c`：GL=HDC（SetDeviceGammaRamp 直传）；D3D=构造清零（本刀未见
/// D3D 写方）。
pub const FIELD_57C_OFF: usize = 0x57c;
/// `this+0x580`：GL=HGLRC（释放链清零）；D3D=IDirect3D9*（装载链副作用写入）。
pub const FIELD_580_OFF: usize = 0x580;
/// `this+0x584`：GL=原始 gamma ramp 缓冲（0x300B）；D3D=IDirect3DDevice9*
/// （vt+0x54=SetGammaRamp 槽21 落 ramp）。
pub const FIELD_584_OFF: usize = 0x584;

// ---------------------------------------------------------------------------
// 后端形状
// ---------------------------------------------------------------------------

/// D3D 收口面事件（形状级；**非 D3D 接口调用还原**）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum D3dEvent {
    /// 槽位收口标记：槽语义已锚（E-0174 对照表），D3D9 本体不实现。
    SlotClosure(usize),
    /// 槽15 清屏色实参记录（GL/D3D 同址共享转发面）。
    ClearColor(u32),
    /// 槽7 gamma 标记（应用体语义落 gamma 模型刀消费 E-0106 §⑩/E-0175）。
    GammaApply,
}

/// CGxDeviceD3d 收口面形状（E-0142/E-0174 槽映射表+形状；D3D9 本体不实现）。
pub struct CGxDeviceD3d {
    /// 收口事件记录（形状级；消费方可据此核对槽位覆盖）。
    pub log: Vec<D3dEvent>,
    /// 派生表镜像（测试可见；值=[`D3D_VTABLE_SLOTS`]）。
    pub slots: [u32; 45],
    /// A 栈投影占位（同 GL 后端值源语义；D3D 特化体 0x6f0ef170 未开——仅容器）。
    pub a_stack: [crate::devchain::StateSlot; STATE_SLOTS],
}

impl CGxDeviceD3d {
    pub fn new() -> Self {
        Self {
            log: Vec::new(),
            slots: D3D_VTABLE_SLOTS,
            a_stack: [crate::devchain::StateSlot {
                d0: 0,
                d1: 0,
                d2: 0,
                dirty: false,
            }; STATE_SLOTS],
        }
    }
}

impl Default for CGxDeviceD3d {
    fn default() -> Self {
        Self::new()
    }
}

impl CGxDevice for CGxDeviceD3d {
    fn kind(&self) -> BackendKind {
        BackendKind::D3d
    }

    fn tex_upload(&mut self) {
        self.log.push(D3dEvent::SlotClosure(SLOT_TEX_UPLOAD));
    }

    fn render_state_apply(&mut self, idx: u32) {
        // D3D 特化体 0x6f0ef170 未开（E-0174 对照表止步）——收口标记，
        // 不冒充五态语义（GL 侧 switch 定案不外推到 D3D）。
        let _ = idx;
        self.log
            .push(D3dEvent::SlotClosure(SLOT_RENDER_STATE_APPLY));
    }

    fn assemble(&mut self) {
        // D3D 总装体 0x6f0ebf70（callers 空=虚调定案，E-0174）——收口标记。
        self.log.push(D3dEvent::SlotClosure(SLOT_ASSEMBLE));
    }

    fn mode_reswitch(&mut self) {
        // D3D 模式重应用体 0x6f0ec050（GL FN_MODE_RETRY 对偶）——收口标记。
        self.log.push(D3dEvent::SlotClosure(SLOT_MODE_RESWITCH));
    }

    fn gamma_apply(&mut self, _gamma_f: f32, _force: bool) {
        // 槽7=gamma 第二应用体（devchain::GAMMA_SECOND_BODY）；应用语义
        // （能力位门/this+0x584 vt+0x54 落 ramp）归 gamma 模型刀——收口标记。
        self.log.push(D3dEvent::GammaApply);
    }

    fn clear(&mut self, color: u32) {
        self.log.push(D3dEvent::ClearColor(color));
    }

    fn frame(&mut self) {
        // D3D 帧呈现 0x6f0ed080（GL 0x6f0f0cc0 对偶）——收口标记。
        self.log.push(D3dEvent::SlotClosure(SLOT_FRAME));
    }
}
