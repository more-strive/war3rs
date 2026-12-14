//! CSimpleButton 状态机（E-0209 增补二（HUD-PRESENT-EV2，2026-12-14·对局
//! 台账 R343）C2/C3 消费；HUD-PRESENT-W2 纯消费写码窗 R344；零 REA job、
//! 零 War3.exe 启动/attach、零运行期探针）。
//!
//! 证据锚（`docs/evidence/e0209.md`「增补二」节 C2/C3；验收向量＝
//! `evidence/summaries/e0333n-hud-present-ev2.txt` C3a..C3f 行；模型来源＝
//! ev60-c raw 伪码逐句）：
//! - **ctor [`CTOR_VA`] `FUN_6f0bb2a0`（262B）**：基构 `FUN_6f0b8c00` → 写
//!   vt `0x6f95c9a4` → `[+0x124]=0`／`[+0x12c]=0`／`[+0x138]=0`（当前态）／
//!   `[+0x13c]=0`（SetState 第二参槽）／`[+0x140]=0x10`（事件掩码）／
//!   `[+0x148]/[+0x14c]=0`；**默认按下文案偏移 `[+0x150]=0x3a83126f
//!   (+0.001f)`／`[+0x154]=0xba83126f (−0.001f)`**（与 FDF
//!   `ButtonPushedTextOffset 0.001 -0.001` 逐位对合，R343 C4）→ 三态贴图槽
//!   `[+0x158/+0x15c/+0x160]=0`、当前贴图 `[+0x164]=0` →
//!   `FUN_6f0bb4e0(1)` 置初始态 1（Normal）→ `FUN_6f0b95d0(2,0xffffffff)`
//!   挂事件层。
//! - **状态切换核 vt[28] [`SET_STATE_VA`] `FUN_6f0bb860(new_state, flag)`**
//!   （`new_state ∈ {0=Disabled, 1=Normal, 2=Pushed}`）：`[+0x13c]=flag`
//!   先行 → `new_state != [+0x138]` 才切换：当前贴图 `[+0x164]!=0` ∧ 新槽
//!   `[+0x158+state*4]!=0` → `FUN_6f0bf8d0` 隐旧＋`[+0x164]=0`；新槽非零 →
//!   `[+0x164]=新`＋`FUN_6f0bfa70` 显；`FUN_6f0bbc40(new_state)` 文本态同步
//!   → `[+0x138]=new_state`。
//! - **按下 vt[20] [`PRESS_VA`] `FUN_6f0bb6c0`**：`[+0x138]==0` → 返 0；
//!   掩码 `[+0x140] & (btn | btn<<4)` → vt+0x28 点命中 → 命中且
//!   `[+0x140] & btn` → `vt+0x6c(btn)` 发点击事件；`[+0x13c]==0 ∧
//!   `[+0x138]!=0` → `vt+0x70(2,0)` 切 Pushed；返 1（未命中返 0）。
//! - **释放 vt[21] [`RELEASE_VA`] `FUN_6f0bb760`**：`[+0x138]==0` → false；
//!   当前态==2 才处理：掩码 → vt+0x28 命中 → 命中且 `[+0x140] & btn<<4` →
//!   `vt+0x6c(btn)`；`[+0x13c]==0 ∧ [+0x138]!=0` → `vt+0x70(1,0)` 恢复
//!   Normal；返（原态==2）。
//! - **Hover 进 vt[23] [`HOVER_ENTER_VA`] / 离 vt[24] [`HOVER_LEAVE_VA]**：
//!   `[+0x138]!=0` 时高亮子帧 `[+0x70]` 置 `[+0x90]=1/0`＋`vt+0x68`(Show) /
//!   `vt+0x64`(Hide)＋悬停旗 `FUN_6f0b95b0(4)` / 清 `FUN_6f0b9550(4)`＋
//!   `FUN_6f0bbc40([+0x138])` 文本色切换；`[+0x12c]!=0` → 悬停/离焦事件
//!   （id=`[+0x130]`/`[+0x134]`，对应 UpperButtonBar case4/case5）经
//!   `[+0x12c]->vt+0xc` 派发。
//!
//! 转录口径：门序/位掩码/写序逐句；vt+0x28 点命中、`FUN_6f0bb560`（vt+0x6c
//! 发 `CSimpleButtonClickEvent`）、`FUN_6f0bbc40`（三态文本同步体）、
//! `FUN_6f0bb4e0`（SetEnabled/置态）＝显式输入（体未转录沿留）。验收＝
//! `tests/battle_hud_e0333n.rs`。

/// CSimpleButton vt（RTTI `.?AVCSimpleButton@@`）。
pub const VT: u32 = 0x6f95_c9a4;
/// ctor `FUN_6f0bb2a0`／基构。
pub const CTOR_VA: u32 = 0x6f0b_b2a0;
pub const BASE_CTOR_VA: u32 = 0x6f0b_8c00;
/// 状态切换核 vt[28]／按下 vt[20]／释放 vt[21]／Hover 进 vt[23]／离 vt[24]。
pub const SET_STATE_VA: u32 = 0x6f0b_b860;
pub const PRESS_VA: u32 = 0x6f0b_b6c0;
pub const RELEASE_VA: u32 = 0x6f0b_b760;
pub const HOVER_ENTER_VA: u32 = 0x6f0b_b5e0;
pub const HOVER_LEAVE_VA: u32 = 0x6f0b_b650;
/// 发点击事件（vt+0x6c）／三态文本同步／置态（显式输入）。
pub const FIRE_CLICK_VA: u32 = 0x6f0b_b560;
pub const TEXT_SYNC_VA: u32 = 0x6f0b_bc40;
pub const SET_ENABLED_VA: u32 = 0x6f0b_b4e0;
/// 悬停旗置/清（bit4）。
pub const HOVER_FLAG_SET_VA: u32 = 0x6f0b_95b0;
pub const HOVER_FLAG_CLEAR_VA: u32 = 0x6f0b_9550;
/// 贴图隐/显（SetState 内）。
pub const TEXTURE_HIDE_VA: u32 = 0x6f0b_f8d0;
pub const TEXTURE_SHOW_VA: u32 = 0x6f0b_fa70;

/// 状态域偏移（dword 槽）。
pub const STATE_OFF: u32 = 0x138;
pub const STATE_FLAG_OFF: u32 = 0x13c;
pub const EVENT_MASK_OFF: u32 = 0x140;
pub const PRESSED_DX_OFF: u32 = 0x150;
pub const PRESSED_DY_OFF: u32 = 0x154;
pub const TEXTURE_SLOTS_OFF: u32 = 0x158;
pub const TEXTURE_CURRENT_OFF: u32 = 0x164;
/// 高亮子帧槽／事件宿主槽／悬停事件 id 槽（Hover 臂）。
pub const HIGHLIGHT_CHILD_OFF: u32 = 0x70;
pub const EVENT_HOST_OFF: u32 = 0x12c;
pub const ENTER_EVENT_ID_OFF: u32 = 0x130;
pub const LEAVE_EVENT_ID_OFF: u32 = 0x134;
/// 高亮子帧 Show/Hide 位（`[child+0x90]`＝dword 索引 0x24）。
pub const CHILD_SHOW_OFF: u32 = 0x90;
/// ctor 默认按下文案偏移位型（+0.001f／−0.001f）与事件掩码。
pub const PRESSED_DX_BITS: u32 = 0x3a83_126f;
pub const PRESSED_DY_BITS: u32 = 0xba83_126f;
pub const EVENT_MASK_DEFAULT: u32 = 0x10;
/// 按下/释放掩码合成（`btn | btn<<4`——asm `shl 4 | or`）。
pub const MASK_SHIFT: u32 = 4;

/// 三态（SetState `new_state` 值域）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonState {
    Disabled = 0,
    Normal = 1,
    Pushed = 2,
}

impl ButtonState {
    /// 原版 dword 值。
    pub fn raw(self) -> u32 {
        self as u32
    }
    /// 从 dword 解（界外＝None）。
    pub fn from_raw(v: u32) -> Option<Self> {
        match v {
            0 => Some(ButtonState::Disabled),
            1 => Some(ButtonState::Normal),
            2 => Some(ButtonState::Pushed),
            _ => None,
        }
    }
}

/// CSimpleButton 状态带（ctor 域模型；贴图槽内容＝宿主装载显式输入）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SimpleButton {
    /// `[+0x138]` 当前态。
    pub state: u32,
    /// `[+0x13c]` SetState 第二参槽（门：`[+0x13c]==0` 才可自动切态）。
    pub state_flag: u32,
    /// `[+0x140]` 事件掩码。
    pub event_mask: u32,
    /// `[+0x158..+0x164]` 三态贴图槽（Disabled/Normal/Pushed 序）。
    pub textures: [u32; 3],
    /// `[+0x164]` 当前贴图。
    pub texture_current: u32,
    /// `[+0x70]` 高亮子帧在场。
    pub highlight_child: bool,
    /// 高亮子帧 `[+0x90]` 显位。
    pub highlight_shown: bool,
    /// 悬停旗（bit4 域）。
    pub hover_flag: bool,
    /// op 审计（顺序即原版调用序）。
    pub ops: Vec<&'static str>,
}

impl SimpleButton {
    /// ctor 域（[`CTOR_VA`] 写序逐句）：原始写 `[+0x138]=0` 后
    /// `FUN_6f0bb4e0(1)` 置初始态 1（Normal）——模型以后置态承载。
    pub fn new() -> Self {
        SimpleButton {
            state: ButtonState::Normal.raw(),
            state_flag: 0,
            event_mask: EVENT_MASK_DEFAULT,
            textures: [0; 3],
            texture_current: 0,
            highlight_child: false,
            highlight_shown: false,
            hover_flag: false,
            ops: vec![
                "base_ctor",
                "vt_write",
                "pressed_offset_pm_0.001f",
                "texture_slots_zero",
                "set_state_initial_normal",
                "event_layer_register",
            ],
        }
    }

    /// 状态切换核 vt[28]（[`SET_STATE_VA`] 逐句）：`[+0x13c]=flag` 先行；
    /// new != cur 才切（隐旧/显新/文本同步/尾写）。
    pub fn set_state(&mut self, new_state: u32, flag: u32, text_sync: bool) {
        self.state_flag = flag;
        if new_state != self.state {
            if self.texture_current != 0 && self.textures[new_state as usize & 3] != 0 {
                self.ops.push("texture_hide_old");
                self.texture_current = 0;
            }
            let slot = self.textures[new_state as usize & 3];
            if slot != 0 {
                self.texture_current = slot;
                self.ops.push("texture_show_new");
            }
            if text_sync {
                self.ops.push("text_sync");
            }
            self.state = new_state;
        }
    }

    /// 按下 vt[20]（[`PRESS_VA`] 逐句）：`hit`＝vt+0x28 点命中显式输入；
    /// 返回（是否发点击事件, 是否切 Pushed, 出口值）。
    pub fn press(&mut self, button: u32, hit: bool) -> (bool, bool, u32) {
        if self.state == 0 {
            return (false, false, 0);
        }
        let mask = button | (button << MASK_SHIFT);
        if self.event_mask & mask == 0 {
            return (false, false, 0);
        }
        if !hit {
            return (false, false, 0);
        }
        let fire = self.event_mask & button != 0;
        let push = self.state_flag == 0 && self.state != 0;
        if fire {
            self.ops.push("fire_click_event");
        }
        if push {
            self.set_state(ButtonState::Pushed.raw(), 0, true);
            self.ops.push("set_state_pushed");
        }
        (fire, push, 1)
    }

    /// 释放 vt[21]（[`RELEASE_VA`] 逐句）：仅原态==2 处理。
    pub fn release(&mut self, button: u32, hit: bool) -> bool {
        let prev = self.state;
        if prev == 0 {
            return false;
        }
        if prev == ButtonState::Pushed.raw() {
            let mask = button | (button << MASK_SHIFT);
            if self.event_mask & mask != 0 && hit && self.event_mask & (button << MASK_SHIFT) != 0 {
                self.ops.push("fire_click_event");
            }
            let restore = self.state_flag == 0 && self.state != 0;
            if restore {
                self.set_state(ButtonState::Normal.raw(), 0, true);
                self.ops.push("set_state_normal");
            }
        }
        prev == ButtonState::Pushed.raw()
    }

    /// Hover 进 vt[23]（[`HOVER_ENTER_VA`] 逐句；`enter_id/leave_id`＝
    /// `[+0x130]/[+0x134]` 槽内容）。
    pub fn hover_enter(&mut self, enter_id: u32, host_present: bool) -> Option<u32> {
        if self.state != 0 {
            if self.highlight_child {
                self.highlight_shown = true;
                self.ops.push("highlight_show_vt_68");
            }
            self.hover_flag = true;
            self.ops.push("hover_flag_set_4");
            self.ops.push("text_sync");
        }
        if host_present {
            self.ops.push("hover_event_dispatch_vt_0c");
            Some(enter_id)
        } else {
            None
        }
    }

    /// Hover 离 vt[24]（[`HOVER_LEAVE_VA`] 逐句）。
    pub fn hover_leave(&mut self, leave_id: u32, host_present: bool) -> Option<u32> {
        if self.state != 0 {
            if self.highlight_child {
                self.highlight_shown = false;
                self.ops.push("highlight_hide_vt_64");
            }
            self.hover_flag = false;
            self.ops.push("hover_flag_clear_4");
            self.ops.push("text_sync");
        }
        if host_present {
            self.ops.push("leave_event_dispatch_vt_0c");
            Some(leave_id)
        } else {
            None
        }
    }
}
