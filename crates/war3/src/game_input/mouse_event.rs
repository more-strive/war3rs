//! `CMouseEvent`（`vt 0x6f956574`）、`slot46`/`slot48` 157 类普查模型与 `0x6fb66308` 52B
//! 静态镜像域（E-0313 增补 INPUT-FHDRV-EV2 C-EV2-4 / C-EV2-5 消费）。
//!
//! # 证据链（E-0313 增补 INPUT-FHDRV-EV2 §C/§D/§F/§G；摘要 `e0313j-fhdrv-ev2-static.txt` §3/§4）
//!
//! - **`CMouseEvent` 类身份**：`vt 0x6f956574`（COL `0x6fa6d008` / TD `0x6fb7b6d4`，
//!   `.?AVCMouseEvent@@`），2 槽：`slot0=0x6f031fb0`、`slot1=0x6f058930`（scalar deleting dtor，
//!   复位 `vt=0x6f95214c` `.?AVTRefCnt@@`）。初值 `ui_x = ui_y = 0.5f`（`0x3f000000`，勘正 R188
//!   `1.0f`），`event_id = 0xffffffff`（`-1`）。
//! - **配套助手**：`FUN_6f097310`（86 B，12 dword = `0x30 B` 布局输出结构体清零）；
//!   `FUN_6f097f10`（56 B，`CMouseEvent::operator=` 拷 `+0x04..+0x30` 12 dword，保持 `+0x00` vt）。
//! - **`CFrame` 族 157 张虚表 `slot46`/`slot48` 穷尽普查**：
//!   - `slot46 (+0xb8)` 恰 4 种：`0x6f0a20f0`（154 张，CFrame 基体）、`0x6f09b950`（1 张，
//!     `CLayer` `0x6f95a5c0` 恒返 0）、`0x6f2d72d0`（1 张，`CModelCinematic` `0x6f984bbc` thunk）、
//!     `0x6f3a2c80`（1 张，`CPortraitButton` `0x6f9922fc` thunk）。
//!   - `slot48 (+0xc0)` 恰 2 种：`0x6f09b940`（156 张，空桩恒返 0）、`0x6f0a3d00`（1 张，
//!     `CScrollFrame` `0x6f95a9d4` 唯一实装：读 `[+0x168]`/`[+0x16c]` 滚动偏移返 1）。
//! - **`0x6fb66308` 52 B 静态 `CMouseEvent` 镜像域**：`.data` `[0x6fb66308, 0x6fb6633c)` 13 dword，
//!   CRT atexit `0x6f002bf0 → 0x6f943b00` 退出时仅复位 `+0x00` vt；全 `.text` 恰 8 处引用——
//!   唯一数据写方＝`FUN_6f09bc10`（`ca` 移动臂整拷 `+0x04..+0x30` 12 dword，`c8/c9/cb/cc/cd`
//!   零写）；唯一读传址＝`FUN_6f09be30` `@0x6f09bf36`（帧尾传 `&0x6fb66308` 驱动 `FUN_6f0996e0`）。
//! - **OS→UI 缩放核 `FUN_6f78a2d0`**：固定乘 `(0.8f, 0.6f)`（`[0x6f97b49c]=0x3f4ccccd`、
//!   `[0x6f97b498]=0x3f19999a`）。
//!
//! # 边界（未证不实现）
//!
//! - `CMouseEvent` `+0x10/+0x1c/+0x20/+0x2c/+0x30` 五枚透传字段上游 Win32 WndProc 填充语义
//!   归窗口输入窗（INPUT-FHDRV-EV2 §H 未决③），本模块按原始 u32 透传承载。

use super::router_arms::mouse_codes;

/// `CMouseEvent` 与 `0x6fb66308` 镜像域锚常量。
pub mod anchors {
    pub const VT_CMOUSEEVENT: u32 = 0x6f95_6574;
    pub const COL_CMOUSEEVENT: u32 = 0x6fa6_d008;
    pub const TD_CMOUSEEVENT: u32 = 0x6fb7_b6d4;
    pub const VT_CMOUSEEVENT_SLOT0: u32 = 0x6f03_1fb0;
    pub const VT_CMOUSEEVENT_SLOT1_DTOR: u32 = 0x6f05_8930;
    pub const VT_TREFCNT: u32 = 0x6f95_214c;

    pub const FN_LAYOUT_OUT_CLEAR: u32 = 0x6f09_7310;
    pub const FN_CMOUSEEVENT_ASSIGN: u32 = 0x6f09_7f10;
    pub const FN_FRAME_TREE_DISPATCH: u32 = 0x6f09_96e0;
    pub const FN_FRAME_TAIL_FEED: u32 = 0x6f09_be30;
    pub const SITE_FRAME_TAIL_PUSH_MIRROR: u32 = 0x6f09_bf36;
    pub const FN_ATEXIT_REGISTER: u32 = 0x6f00_2bf0;
    pub const FN_ATEXIT_RESET_MIRROR_VT: u32 = 0x6f94_3b00;

    /// `0x6fb66308` 静态 `CMouseEvent` 起始 VA（52 B = 13 dword）。
    pub const STATIC_MIRROR_VA: u32 = 0x6fb6_6308;
    /// 全 `.text` 对 `[0x6fb66308, 0x6fb6633c)` 引用总数。
    pub const STATIC_MIRROR_TEXT_REFS: usize = 8;

    /// `FUN_6f78a2d0` OS→UI 缩放因子位型与地址。
    pub const FN_OS_TO_UI_SCALE: u32 = 0x6f78_a2d0;
    pub const SCALE_X_ADDR: u32 = 0x6f97_b49c;
    pub const SCALE_Y_ADDR: u32 = 0x6f97_b498;
    pub const SCALE_X_BITS: u32 = 0x3f4c_cccd; // 0.8f
    pub const SCALE_Y_BITS: u32 = 0x3f19_999a; // 0.6f

    /// 默认归一化坐标位型（`0.5f`，勘正 R188 `1.0f`）。
    pub const DEFAULT_UI_COORD_BITS: u32 = 0x3f00_0000;

    /// `CFrame` 族虚表普查总数（`slot9 = 0x6f099210`）。
    pub const CFRAME_VT_CENSUS_COUNT: usize = 157;

    /// `slot46 (+0xb8)` 四种实现。
    pub const SLOT46_CFRAME_BASE: u32 = 0x6f0a_20f0;
    pub const SLOT46_CLAYER_ZERO: u32 = 0x6f09_b950;
    pub const SLOT46_CMODEL_CINEMATIC_THUNK: u32 = 0x6f2d_72d0;
    pub const SLOT46_CPORTRAIT_BUTTON_THUNK: u32 = 0x6f3a_2c80;
    pub const VT_CLAYER: u32 = 0x6f95_a5c0;
    pub const VT_CMODEL_CINEMATIC: u32 = 0x6f98_4bbc;
    pub const VT_CPORTRAIT_BUTTON: u32 = 0x6f99_22fc;

    /// `slot48 (+0xc0)` 两种实现。
    pub const SLOT48_STUB_ZERO: u32 = 0x6f09_b940;
    pub const SLOT48_CSCROLLFRAME_IMPL: u32 = 0x6f0a_3d00;
    pub const VT_CSCROLLFRAME: u32 = 0x6f95_a9d4;
    pub const CSCROLLFRAME_OFF_X: u32 = 0x168;
    pub const CSCROLLFRAME_OFF_Y: u32 = 0x16c;
}

/// 52 B（13 dword）`CMouseEvent` 对象布局（`+0x00..+0x30`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CMouseEvent {
    /// `+0x00`：`CMouseEvent` vt (`0x6f956574`)；atexit 复位 `TRefCnt` (`0x6f95214c`)。
    pub vtable: u32,
    /// `+0x04`：`TRefCnt` 引用计数。
    pub ref_count: u32,
    /// `+0x08`：事件码（初值 `-1` = `0xffffffff`；ca 臂写入 `0x400500ca`）。
    pub event_id: u32,
    /// `+0x0c`：事件源/发送者指针。
    pub source: u32,
    /// `+0x10`：`raw_f0` (`← [os_pkt+0x00]`)。
    pub raw_f0: u32,
    /// `+0x14`：`btn_mask`（按键/兴趣掩码 `← [os_pkt+0x04]`）。
    pub btn_mask: u32,
    /// `+0x18`：`btn_state`（当前按键态位图 `← [os_pkt+0x08]`）。
    pub btn_state: u32,
    /// `+0x1c`：`raw_f3` (`← [os_pkt+0x0c]`)。
    pub raw_f3: u32,
    /// `+0x20`：`raw_f4` (`← [os_pkt+0x10]`)。
    pub raw_f4: u32,
    /// `+0x24`：`ui_x`（OS→UI 缩放 X；初值 `0.5f` = `0x3f000000`）。
    pub ui_x: f32,
    /// `+0x28`：`ui_y`（OS→UI 缩放 Y；初值 `0.5f` = `0x3f000000`）。
    pub ui_y: f32,
    /// `+0x2c`：`raw_f7` (`← [os_pkt+0x1c]`)。
    pub raw_f7: u32,
    /// `+0x30`：`raw_f8` (`← [os_pkt+0x20]`，`slot14` 读)。
    pub raw_f8: u32,
}

impl Default for CMouseEvent {
    fn default() -> Self {
        Self::new_default()
    }
}

impl CMouseEvent {
    /// 默认构造（与 `.data` `0x6fb66308` 初值及 `FUN_6f097220` / `FUN_6f0996e0` 局部构造一致）。
    pub const fn new_default() -> Self {
        Self {
            vtable: anchors::VT_CMOUSEEVENT,
            ref_count: 0,
            event_id: 0xffff_ffff,
            source: 0,
            raw_f0: 0,
            btn_mask: 0,
            btn_state: 0,
            raw_f3: 0,
            raw_f4: 0,
            ui_x: f32::from_bits(anchors::DEFAULT_UI_COORD_BITS),
            ui_y: f32::from_bits(anchors::DEFAULT_UI_COORD_BITS),
            raw_f7: 0,
            raw_f8: 0,
        }
    }

    /// `FUN_6f097f10`（56 B）：`CMouseEvent::operator=`（整拷 `+0x04..+0x30` 12 dword，
    /// 保持 `+0x00` `vtable` 不变）。
    pub fn assign_from(&mut self, rhs: &Self) {
        self.ref_count = rhs.ref_count;
        self.event_id = rhs.event_id;
        self.source = rhs.source;
        self.raw_f0 = rhs.raw_f0;
        self.btn_mask = rhs.btn_mask;
        self.btn_state = rhs.btn_state;
        self.raw_f3 = rhs.raw_f3;
        self.raw_f4 = rhs.raw_f4;
        self.ui_x = rhs.ui_x;
        self.ui_y = rhs.ui_y;
        self.raw_f7 = rhs.raw_f7;
        self.raw_f8 = rhs.raw_f8;
    }

    /// `0x6f943b00`（CRT atexit 回调）/ `slot1` dtor：仅复位 `+0x00` vt 为 `TRefCnt`。
    pub fn atexit_reset_vt(&mut self) {
        self.vtable = anchors::VT_TREFCNT;
    }

    /// 导出 13 dword 原生字节序镜像（`[+0x00..+0x30]`）。
    pub fn to_dwords(&self) -> [u32; 13] {
        [
            self.vtable,
            self.ref_count,
            self.event_id,
            self.source,
            self.raw_f0,
            self.btn_mask,
            self.btn_state,
            self.raw_f3,
            self.raw_f4,
            self.ui_x.to_bits(),
            self.ui_y.to_bits(),
            self.raw_f7,
            self.raw_f8,
        ]
    }
}

/// `FUN_6f097310`（86 B）：12 dword (`0x30 B`) 布局输出结构体清零。
pub fn clear_layout_out(buf: &mut [u32; 12]) {
    *buf = [0u32; 12];
}

/// `FUN_6f78a2d0` OS→UI 坐标缩放核：固定乘 `(0.8f, 0.6f)`（`0x3f4ccccd` / `0x3f19999a`）。
pub fn scale_os_to_ui(os_x: f32, os_y: f32) -> (f32, f32) {
    let sx = f32::from_bits(anchors::SCALE_X_BITS);
    let sy = f32::from_bits(anchors::SCALE_Y_BITS);
    (os_x * sx, os_y * sy)
}

/// `0x6fb66308` 52 B 静态 `CMouseEvent` 镜像域模型。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MouseEventMirror {
    pub event: CMouseEvent,
}

impl Default for MouseEventMirror {
    fn default() -> Self {
        Self {
            event: CMouseEvent::new_default(),
        }
    }
}

impl MouseEventMirror {
    /// 路由器鼠标臂写镜像域：`FUN_6f09bc10`（`ca` 移动臂）整拷 `+0x04..+0x30` 12 dword，
    /// 保持 `+0x00` vt 不变；`c8/c9/cb/cc/cd` 零写镜像域（返回 `false`）。
    pub fn apply_router_arm(&mut self, code: u32, incoming: &CMouseEvent) -> bool {
        if code != mouse_codes::CA_MOVE {
            return false;
        }
        self.event.assign_from(incoming);
        true
    }

    /// `FUN_6f09be30` `@0x6f09bf36`：帧尾传 `&0x6fb66308` 驱动 `FUN_6f0996e0`。
    pub const fn frame_tail_event(&self) -> &CMouseEvent {
        &self.event
    }
}

/// `CFrame` 族 157 张虚表 `slot46 (+0xb8)` 分类（恰 4 种实现）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot46Kind {
    /// 154 张：`CFrame::slot46` 基体 `0x6f0a20f0`。
    CFrameBase,
    /// 1 张：`CLayer` (`0x6f95a5c0`) `0x6f09b950` 恒返 0。
    CLayerZero,
    /// 1 张：`CModelCinematic` (`0x6f984bbc`) `0x6f2d72d0` thunk → `0x6f0a20f0`。
    CModelCinematicThunk,
    /// 1 张：`CPortraitButton` (`0x6f9922fc`) `0x6f3a2c80` thunk → `0x6f0a20f0`。
    CPortraitButtonThunk,
}

impl Slot46Kind {
    /// 除 `CLayer` 恒返 0 外，余 156 类均等价于 `CFrame::slot46`。
    pub const fn delegates_to_cframe_base(self) -> bool {
        !matches!(self, Self::CLayerZero)
    }

    /// 157 类普查计数。
    pub const fn census_count(self) -> usize {
        match self {
            Self::CFrameBase => 154,
            Self::CLayerZero => 1,
            Self::CModelCinematicThunk => 1,
            Self::CPortraitButtonThunk => 1,
        }
    }
}

/// `CFrame` 族 157 张虚表 `slot48 (+0xc0)` 分类（恰 2 种实现）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Slot48Kind {
    /// 156 张：空桩 `0x6f09b940`（`xor eax,eax; ret 4`）。
    StubZero,
    /// 1 张：`CScrollFrame` (`0x6f95a9d4`) `0x6f0a3d00`（唯一实装：读 `[+0x168/+0x16c]` 返 1）。
    CScrollFrameOffset { off_x: f32, off_y: f32 },
}

impl Slot48Kind {
    /// 执行 `slot48`：空桩返 `None`（0），`CScrollFrame` 返 `Some((off_x, off_y))`（1）。
    pub const fn query_scroll_offset(self) -> Option<(f32, f32)> {
        match self {
            Self::StubZero => None,
            Self::CScrollFrameOffset { off_x, off_y } => Some((off_x, off_y)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_cmouseevent_and_assign_preserves_vt() {
        let mut dst = CMouseEvent::default();
        assert_eq!(dst.vtable, anchors::VT_CMOUSEEVENT);
        assert_eq!(dst.event_id, 0xffff_ffff);
        assert_eq!(dst.ui_x.to_bits(), 0x3f00_0000);
        assert_eq!(dst.ui_y.to_bits(), 0x3f00_0000);

        let src = CMouseEvent {
            vtable: 0xdead_beef,
            event_id: mouse_codes::CA_MOVE,
            ui_x: 0.4,
            ui_y: 0.3,
            ..CMouseEvent::default()
        };
        dst.assign_from(&src);
        assert_eq!(
            dst.vtable,
            anchors::VT_CMOUSEEVENT,
            "operator= 保持 vt 不动"
        );
        assert_eq!(dst.event_id, mouse_codes::CA_MOVE);
        assert_eq!(dst.ui_x, 0.4);
        assert_eq!(dst.ui_y, 0.3);

        dst.atexit_reset_vt();
        assert_eq!(dst.vtable, anchors::VT_TREFCNT);
    }

    #[test]
    fn mirror_only_ca_writes_and_scale_os_to_ui() {
        let mut m = MouseEventMirror::default();
        let ev = CMouseEvent {
            event_id: mouse_codes::C9_PRESS,
            btn_mask: 1,
            ..CMouseEvent::default()
        };
        assert!(!m.apply_router_arm(mouse_codes::C8_GUARD, &ev));
        assert!(!m.apply_router_arm(mouse_codes::C9_PRESS, &ev));
        assert!(!m.apply_router_arm(mouse_codes::CB, &ev));
        assert!(!m.apply_router_arm(mouse_codes::CC, &ev));
        assert!(!m.apply_router_arm(mouse_codes::CD, &ev));
        assert_eq!(m.frame_tail_event().event_id, 0xffff_ffff);

        let move_ev = CMouseEvent {
            event_id: mouse_codes::CA_MOVE,
            ui_x: 0.8,
            ui_y: 0.6,
            ..CMouseEvent::default()
        };
        assert!(m.apply_router_arm(mouse_codes::CA_MOVE, &move_ev));
        assert_eq!(m.frame_tail_event().event_id, mouse_codes::CA_MOVE);
        assert_eq!(m.frame_tail_event().vtable, anchors::VT_CMOUSEEVENT);

        let (ux, uy) = scale_os_to_ui(1.0, 1.0);
        assert_eq!(ux.to_bits(), anchors::SCALE_X_BITS);
        assert_eq!(uy.to_bits(), anchors::SCALE_Y_BITS);
    }

    #[test]
    fn slot46_slot48_census_sums_to_157() {
        let s46_total = Slot46Kind::CFrameBase.census_count()
            + Slot46Kind::CLayerZero.census_count()
            + Slot46Kind::CModelCinematicThunk.census_count()
            + Slot46Kind::CPortraitButtonThunk.census_count();
        assert_eq!(s46_total, anchors::CFRAME_VT_CENSUS_COUNT);
        assert!(!Slot46Kind::CLayerZero.delegates_to_cframe_base());
        assert!(Slot46Kind::CModelCinematicThunk.delegates_to_cframe_base());
        assert_eq!(Slot48Kind::StubZero.query_scroll_offset(), None);
        assert_eq!(
            Slot48Kind::CScrollFrameOffset {
                off_x: 12.0,
                off_y: -4.0
            }
            .query_scroll_offset(),
            Some((12.0, -4.0))
        );
    }
}
