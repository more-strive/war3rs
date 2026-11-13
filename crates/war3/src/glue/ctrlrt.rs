//! 控件运行体（`glue::ctrlrt`，P1 线一刀④）。
//!
//! 证据：E-0169（通知面契约闭合：域A/域B 四原语对与逐位表、槽60 基体中段
//! `FUN_6f0be4f0` 类别键 0x40090068 fire、槽66 覆写=状态位驱动反应面、
//! 槽67 基体=焦点位传播器 param≠0→`FUN_6f0be2d0(1)`/param=0→`FUN_6f0bf2f0(1)`、
//! +0x224/+0x228 行帧数组=槽72、粘滞字恒 OR 回）+ E-0101（槽7 激活/
//! 槽66 可见性传播三路/fire 守卫）+ E-0074（槽60/61 分派 delta 面）+
//! E-0108（八类控件契约：槽3 点击分发键族/槽34/35 tooltip/槽59 点击音/
//! 按下抬起统一 tooltip 挂接/覆写集）+ E-0163（`FUN_6f0be360` 域A 谓词、
//! Hilighted/Disabled 装载表）+ [`controls`]（静态契约只读消费）+
//! [`evtchain`]（槽7/槽66 模型复用，零重实现）。
//!
//! 对象模型：`Control` = 家族契约（[`controls::CONTROL_FAMILY`] 行）+
//! 通知域状态（E-0169 ① 布局 `+0x1cc` 域B当前/`+0x1d0` 域B粘滞/`+0x1d4`
//! 域A当前/`+0x1d8` 域A粘滞）+ 绑定帧句柄（创建路径=刀③ 工厂链
//! [`crate::glue::screenmgr`]，本面只挂接）。创建侧按 E-0108⑤：
//! FDF `GLUE*` 经派生表工厂（Ordinal_401 分配+ctor）。
//!
//! **未证处不实现**（E-0169 未决①-⑤ 沿留）：粘滞字 +0x1d0/+0x1d8 写入方；
//! 域B bit8(0x100)/bit4(0x10) 独立写站；`FUN_6f0c9060/6f0c90d0/6f0c0b40/
//! 6f09b830` 薄件内部；`FUN_6f29c320` 扩容体/槽74 行帧工厂体；四新类别键
//! （0x40090067/0x40090068/0x400e0064/0x400e0065）注册面全景；tooltip 助手
//! 体内部（E-0108 未决⑥）；文本渲染细节（font 链归后置刀）；对局内控件族
//! （CEscMenu 等归 P0 班消费窗语义面）。皮肤值 0x64/0x65 消费方未证
//! （E-0163 沿留）——本面只记 hover 位（域A bit4）运行态。

use crate::glue::controls::{self, ControlContract};
use crate::glue::evtchain;

// ─────────────────────────
// 活档锚常量
// ─────────────────────────

/// 通知域原语/交互体/全局锚（E-0169/E-0101/E-0108）。
pub mod targets {
    /// 域A set `FUN_6f0be2d0`（new=(cur|sticky|p)，变则尾跳 vt[60]）。
    pub const DOM_A_SET: u32 = 0x6f0b_e2d0;
    /// 域A clear `FUN_6f0bf2f0`（new=(~p & cur)|sticky，同尾跳 vt[60]）。
    pub const DOM_A_CLEAR: u32 = 0x6f0b_f2f0;
    /// 域B set `FUN_6f0be300`（同形 +0x1cc/+0x1d0，尾跳 vt[61]）。
    pub const DOM_B_SET: u32 = 0x6f0b_e300;
    /// 域B clear `FUN_6f0bf320`（新锚，同形）。
    pub const DOM_B_CLEAR: u32 = 0x6f0b_f320;
    /// 域A 读谓词 `FUN_6f0be360`（`((+0x1d4 & p)==p)`）。
    pub const DOM_A_TEST: u32 = 0x6f0b_e360;
    /// 域B 读谓词 `FUN_6f0be380`（`((+0x1cc & p)==p)`；E-0163「写传播」定性
    /// 已由 E-0169 勘误为读谓词）。
    pub const DOM_B_TEST: u32 = 0x6f0b_e380;

    /// 按下位（域A bit2）set 体 `FUN_6f0bec20`（命中 set）。
    pub const PRESS_SET: u32 = 0x6f0b_ec20;
    /// 抬起位 clear 体 `FUN_6f0bedf0`。
    pub const RELEASE_CLEAR: u32 = 0x6f0b_edf0;
    /// 按住跟踪门 `FUN_6f0bedb0`（命中门 域B(8)∧域A(8)；抬起 clear）。
    pub const HOLD_GATE: u32 = 0x6f0b_edb0;
    /// MouseEnter `FUN_6f0beac0`（set 0x10 + fire 0x40090066 载荷1 +
    /// FUN_6f09b830 光标/背景子件 52/53）。
    pub const MOUSE_ENTER: u32 = 0x6f0b_eac0;
    /// MouseLeave `FUN_6f0beb10`（对）。
    pub const MOUSE_LEAVE: u32 = 0x6f0b_eb10;
    /// MouseEnter fire 类别键（0x40090066；载荷 1/0）。
    pub const HOVER_FIRE_KEY: u32 = 0x4009_0066;
    /// MouseEnter fire 静态事件件（PTR_vftable_6fb664ec；载荷 _DAT_6fb664fc）。
    pub const HOVER_FIRE_MIRROR: usize = 0x6fb6_64ec;
    /// 激活显示态（域A bit1）微件对 `FUN_6f0bec00`/`FUN_6f0bec10` +
    /// 公共包装 `FUN_6f0ae140`（汇编双分支立即数 2）；失活 clear 体
    /// `FUN_6f0beba0`。
    pub const ACTIVE_SET_A: u32 = 0x6f0b_ec00;
    pub const ACTIVE_SET_B: u32 = 0x6f0b_ec10;
    pub const ACTIVE_WRAPPER: u32 = 0x6f0a_e140;
    pub const ACTIVE_CLEAR: u32 = 0x6f0b_eba0;
    /// SetVisible(v,prop) `FUN_6f095350`（谓词→set/clear 域A 0x20）。
    pub const SET_VISIBLE: u32 = 0x6f09_5350;
    /// CEditBox 带内部位（域A bit6）体 `FUN_6f0b0660`。
    pub const EDITBOX_INNER: u32 = 0x6f0b_0660;

    /// 槽60 基体（E-0074 通知对基值）。
    pub const SLOT60_BASE: u32 = 0x6f0b_efd0;
    /// 槽61 基体。
    pub const SLOT61_BASE: u32 = 0x6f0b_f010;
    /// 槽60 基体中段 `FUN_6f0be4f0`（查询 `FUN_6f0566d0(0x40090068)` 非零 →
    /// `DAT_6fb664c4=0x40090068` → vt[4] fire——焦点位处理→fire→尾跳槽66）。
    pub const SLOT60_MID: u32 = 0x6f0b_e4f0;
    /// 槽60 fire 类别键（0x40090068）。
    pub const SLOT60_FIRE_KEY: u32 = 0x4009_0068;
    /// 槽60 fire 静态事件件（&PTR_vftable_6fb664bc）。
    pub const SLOT60_FIRE_MIRROR: usize = 0x6fb6_64bc;
    /// 观察者查询体（FUN_6f0566d0；E-0102 事实④）。
    pub const OBSERVER_QUERY: u32 = 0x6f05_66d0;
    /// 槽66 基体（E-0101 可见性传播；[`evtchain::targets::SLOT66_BASE`] 同值）。
    pub const SLOT66_BASE: u32 = crate::glue::evtchain::targets::SLOT66_BASE;
    /// 槽67 基体（焦点位传播器；param 门极性 E-0169⑤ 定案）。
    pub const SLOT67_BASE: u32 = crate::glue::evtchain::targets::SLOT67_BASE;
    /// 活动控件全局（DAT_6fbb9d90；槽7 语义）。
    pub const ACTIVE_CONTROL_GLOBAL: usize = crate::glue::evtchain::targets::ACTIVE_CONTROL_GLOBAL;

    /// tooltip 挂接（槽34 起 `FUN_6f29f460`/槽35 撤 `FUN_6f292290`；
    /// 内部体=E-0108 未决⑥，形状面）。
    pub const TOOLTIP_START: u32 = crate::glue::controls::behavior::TOOLTIP_START;
    pub const TOOLTIP_STOP: u32 = crate::glue::controls::behavior::TOOLTIP_STOP;
    /// 槽59 点击音（Button/TextButton）与复选音（CheckBox）。
    pub const CLICK_SOUND: u32 = crate::glue::controls::behavior::CLICK_SOUND;
    pub const CHECK_SOUND: u32 = crate::glue::controls::behavior::CHECK_SOUND;
    /// Button 槽3 状态写 `FUN_6f0be3a0(1)`（点击分发尾）。
    pub const CLICK_STATE_WRITE: u32 = 0x6f0b_e3a0;
    /// 槽3 点击分发键族（E-0108 事实④）。
    pub const CLICK_KEY_SELF: u32 = crate::glue::controls::event_key::BUTTON_BASE_SELF; // 0x40060064
    pub const CLICK_KEY_ACTIVATE: u32 = crate::glue::controls::event_key::CONTROL_ACTIVATE; // 0x40090069
    /// 槽7 激活双侧通知槽位（vt+0x90/0x94）。
    pub const SLOT36_ACTIVATE_VT: usize = crate::glue::evtchain::targets::SLOT36_ACTIVATE_VT;
    pub const SLOT37_DEACTIVATE_VT: usize = crate::glue::evtchain::targets::SLOT37_DEACTIVATE_VT;

    // ---- 通知域字段偏移（E-0169 ①） ----
    pub const OFF_DOM_B_CUR: usize = 0x1cc;
    pub const OFF_DOM_B_STICKY: usize = 0x1d0;
    pub const OFF_DOM_A_CUR: usize = 0x1d4;
    pub const OFF_DOM_A_STICKY: usize = 0x1d8;
    /// CListBoxWar3 行帧数组（+0x224/+0x228=槽72；E-0169 ⑦——列表框细节沿留）。
    pub const OFF_ROW_FRAMES: [usize; 2] = [0x224, 0x228];
    /// 装配链位 FDF 旗标字（+0x18c 的 0x200/0x400 条件置/清；域B bit9/10）。
    pub const OFF_FDF_FLAG_WORD: usize = 0x18c;
    /// Hilighted 高亮贴图名表锚（CListBoxWar3 槽63 DAT_6f95cbc4）。
    pub const HILIGHT_NAME_TABLE: u32 = 0x6f95_cbc4;
}

/// 域A 位表（E-0169 ③；写侧 xrefs 97 set+97 clear 站立即数全集口径）。
pub mod domain_a {
    /// bit0 焦点位（E-0074 三线+槽67 证）。
    pub const FOCUS: u32 = 1;
    /// bit1 active/激活显示态。
    pub const ACTIVE: u32 = 2;
    /// bit2 按下位。
    pub const PRESSED: u32 = 4;
    /// bit3 按住跟踪位（命中门 域B(8)∧域A(8)）。
    pub const HOLDING: u32 = 8;
    /// bit4 高亮/悬停位（MouseEnter/Leave + fire 0x40090066）。
    pub const HOVER: u32 = 0x10;
    /// bit5 可见位（SetVisible；80 set/82 clear 站=最大众位）。
    pub const VISIBLE: u32 = 0x20;
    /// bit6 CEditBox 带内部位。
    pub const EDITBOX_INNER: u32 = 0x40;
    /// bit7+ 无写站（E-0169 ③口径）。
    pub const NO_WRITER_ABOVE: u32 = !0x7f;
}

/// 域B 位表（E-0169 ④；225 set 站口径）。
pub mod domain_b {
    /// bit1/bit2 CScrollBar ctor 初始位+条件对。
    pub const SCROLLBAR_INIT_A: u32 = 2;
    pub const SCROLLBAR_INIT_B: u32 = 4;
    /// bit3 观察者挂接位（FUN_6f0bf060 挂 0x40090067→set(8)；摘尽 clear）。
    pub const OBSERVER_ATTACHED: u32 = 8;
    /// bit4 行插入态门（InsertItem/AddItem→clear(0x10)+set(0x200)）。
    pub const ROW_INSERT: u32 = 0x10;
    /// bit5 分层装配位（this+0x170 非零→set；槽66 0x20→卸载消费）。
    pub const LAYERED_ASSEMBLY: u32 = 0x20;
    /// bit7 模态/锁定位（133 站；焦点获取阻断门）。
    pub const MODAL_LOCK: u32 = 0x80;
    /// bit9/bit10 装配链位（FDF 旗标字 +0x18c 条件置/清）。
    pub const ASSEMBLY_BIT9: u32 = 0x200;
    pub const ASSEMBLY_BIT10: u32 = 0x400;
}

/// 槽60 delta 位测试表（E-0169 ⑤ 消费侧位测试；家族→基体/覆写掩码）。
/// 未列家族（Button/CheckBox）用基体 delta&1（无槽60 覆写，E-0108 事实③）。
pub const SLOT60_DELTA_MASKS: [(&str, u32); 5] = [
    ("CControl", 1),
    ("CGlueButtonWar3", 1),
    ("CGlueCheckBoxWar3", 1),
    ("CGlueTextButtonWar3", 4),
    ("CGlueEditBoxWar3", 0x40),
];

/// 槽66 状态位反应面（E-0169 ⑤ 消费侧位测试表：家族→(域A 位集, 域B 位集)；
/// 基体=域B {0x10,0x40,0x20} 可见性传播〔E-0101〕）。
pub const SLOT66_REACTION: [(&str, &[u32], &[u32]); 5] = [
    ("CControl", &[], &[0x10, 0x40, 0x20]),
    ("CGlueButtonWar3", &[1, 2, 4, 0x10], &[0x200]),
    ("CGlueCheckBoxWar3", &[1, 2, 4, 0x20], &[]),
    ("CGluePopupMenuWar3", &[1], &[]),
    ("CGlueEditBoxWar3", &[2, 0x20], &[]),
];

// ─────────────────────────
// 控件对象模型
// ─────────────────────────

/// 通知域状态（E-0169 ① 布局；粘滞位在 set/clear 两路恒 OR 回）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DomainState {
    /// +0x1d4 域A当前。
    pub a_cur: u32,
    /// +0x1d8 域A粘滞。
    pub a_sticky: u32,
    /// +0x1cc 域B当前。
    pub b_cur: u32,
    /// +0x1d0 域B粘滞。
    pub b_sticky: u32,
}

impl DomainState {
    /// 域A set（FUN_6f0be2d0：`new = cur|sticky|p`；变则尾跳 vt[60]。
    /// 粘滞字段写方=E-0169 未决①沿留——set/clear 两路只**读** sticky OR 回，
    /// 不冒充写入方）。
    pub fn set_a(&mut self, p: u32) -> bool {
        let new = self.a_cur | self.a_sticky | p;
        let changed = new != self.a_cur;
        self.a_cur = new;
        changed
    }

    /// 域A clear（FUN_6f0bf2f0：`new = (~p & cur)|sticky`；粘滞位不可摘除）。
    pub fn clear_a(&mut self, p: u32) -> bool {
        let new = (!p & self.a_cur) | self.a_sticky;
        let changed = new != self.a_cur;
        self.a_cur = new;
        changed
    }

    /// 域B set（FUN_6f0be300；尾跳 vt[61]）。
    pub fn set_b(&mut self, p: u32) -> bool {
        let new = self.b_cur | self.b_sticky | p;
        let changed = new != self.b_cur;
        self.b_cur = new;
        changed
    }

    /// 域B clear（FUN_6f0bf320；同形）。
    pub fn clear_b(&mut self, p: u32) -> bool {
        let new = (!p & self.b_cur) | self.b_sticky;
        let changed = new != self.b_cur;
        self.b_cur = new;
        changed
    }

    /// 域A 读谓词（FUN_6f0be360：`((a_cur & p)==p)`）。
    pub fn test_a(&self, p: u32) -> bool {
        (self.a_cur & p) == p
    }

    /// 域B 读谓词（FUN_6f0be380：`((b_cur & p)==p)`）。
    pub fn test_b(&self, p: u32) -> bool {
        (self.b_cur & p) == p
    }
}

/// 控件运行体（家族契约 + 通知域状态 + 工厂链绑定帧）。
#[derive(Debug, Clone, PartialEq)]
pub struct Control {
    /// 家族契约（[`controls::CONTROL_FAMILY`] 行索引）。
    pub contract: &'static ControlContract,
    /// 工厂链绑定帧（刀③ [`screenmgr`] 创建；None=未挂接）。
    pub frame: Option<crate::fdf::cframe::FrameId>,
    /// 通知域状态。
    pub state: DomainState,
    /// 观察者挂接位宿主（域B bit3 由挂接面维护）。
    pub observer_attached: bool,
}

impl Control {
    /// 按家族名取契约（未知名=None——八类之外不猜）。
    pub fn by_class(class: &str) -> Option<&'static ControlContract> {
        controls::CONTROL_FAMILY.iter().find(|c| c.class == class)
    }

    /// 从家族契约构造（帧挂接归工厂链）。
    pub fn new(contract: &'static ControlContract) -> Self {
        Control {
            contract,
            frame: None,
            state: DomainState::default(),
            observer_attached: false,
        }
    }

    fn slot60_mask(&self) -> u32 {
        SLOT60_DELTA_MASKS
            .iter()
            .find(|(c, _)| *c == self.contract.class)
            .map(|&(_, m)| m)
            .unwrap_or(1)
    }

    fn slot66_reaction(&self) -> (&'static [u32], &'static [u32]) {
        SLOT66_REACTION
            .iter()
            .find(|(c, _, _)| *c == self.contract.class)
            .map(|&(_, a, b)| (a, b))
            .unwrap_or((&[], &[]))
    }
}

/// 控件运行期事件（断言面/宿主接线面）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CtrlEvent {
    /// 域A set（携带位与新值；变则=true）。
    DomainASet { mask: u32, changed: bool },
    /// 域A clear。
    DomainAClear { mask: u32, changed: bool },
    /// 域B set。
    DomainBSet { mask: u32, changed: bool },
    /// 域B clear。
    DomainBClear { mask: u32, changed: bool },
    /// 按下（FUN_6f0bec20：域A bit2 set + 按下获焦 bit1 set）。
    Pressed,
    /// 抬起（FUN_6f0bedf0：域A bit2 clear）。
    Released,
    /// MouseEnter（set 0x10 + fire 0x40090066 载荷1 + 子件 52/53 面）。
    MouseEnter { fired_payload: u32 },
    /// MouseLeave（对：载荷 0）。
    MouseLeave { fired_payload: u32 },
    /// SetVisible（谓词→set/clear 域A 0x20）。
    VisibleSet { visible: bool },
    /// 槽60 通知：类别键 0x40090068 fire（观察者查询命中时）。
    Slot60Fired { key: u32 },
    /// 槽60 通知：焦点位 delta 处理（基体 delta&1）。
    Slot60FocusDelta { delta: u32 },
    /// 槽67 焦点位传播器（param≠0→set(1)/param=0→clear(1)；E-0169⑤ 极性）。
    Slot67Focus { param: u32, set: bool },
    /// 槽66 状态位反应（家族覆写消费的位集）。
    Slot66React { domain_a: u32, domain_b: u32 },
    /// 槽66 可见性传播（基体三路；委托 [`evtchain::propagate`]）。
    Slot66Propagate(evtchain::VisibilityPropagation),
    /// 槽3 点击：音效（槽59；Button/TextButton 点击音、CheckBox 复选音）。
    ClickSound { va: u32 },
    /// 槽3 点击：Button 侧状态写 FUN_6f0be3a0(1)。
    ClickStateWrite,
    /// tooltip 挂接（槽34/35；形状面——助手体内部未证）。
    TooltipToggle { start: bool, str_off: Option<u32> },
}

/// 按下（FUN_6f0bec20 + 按下获焦 bit1 set；E-0169 ③）。
pub fn press(c: &mut Control) -> Vec<CtrlEvent> {
    let mut out = Vec::new();
    let ch2 = c.state.set_a(domain_a::PRESSED);
    out.push(CtrlEvent::DomainASet {
        mask: domain_a::PRESSED,
        changed: ch2,
    });
    let ch1 = c.state.set_a(domain_a::ACTIVE);
    out.push(CtrlEvent::DomainASet {
        mask: domain_a::ACTIVE,
        changed: ch1,
    });
    out.push(CtrlEvent::Pressed);
    out
}

/// 抬起（FUN_6f0bedf0：域A bit2 clear；按住跟踪位 clear）。
pub fn release(c: &mut Control) -> Vec<CtrlEvent> {
    let mut out = Vec::new();
    let ch = c.state.clear_a(domain_a::PRESSED | domain_a::HOLDING);
    out.push(CtrlEvent::DomainAClear {
        mask: domain_a::PRESSED | domain_a::HOLDING,
        changed: ch,
    });
    out.push(CtrlEvent::Released);
    out
}

/// MouseEnter（FUN_6f0beac0：set 0x10 + fire 0x40090066 载荷1 +
/// FUN_6f09b830 光标/背景子件 52/53——子件面沿留不实现）。
pub fn mouse_enter(c: &mut Control) -> Vec<CtrlEvent> {
    let mut out = Vec::new();
    let ch = c.state.set_a(domain_a::HOVER);
    out.push(CtrlEvent::DomainASet {
        mask: domain_a::HOVER,
        changed: ch,
    });
    out.push(CtrlEvent::MouseEnter { fired_payload: 1 });
    out
}

/// MouseLeave（FUN_6f0beb10 对：clear 0x10 + fire 载荷 0）。
pub fn mouse_leave(c: &mut Control) -> Vec<CtrlEvent> {
    let mut out = Vec::new();
    let ch = c.state.clear_a(domain_a::HOVER);
    out.push(CtrlEvent::DomainAClear {
        mask: domain_a::HOVER,
        changed: ch,
    });
    out.push(CtrlEvent::MouseLeave { fired_payload: 0 });
    out
}

/// SetVisible(v)（FUN_6f095350：谓词→set/clear 域A 0x20；prop 参数=传播门
/// 面，E-0169 ③ 注记 FDF 旗标字 +0x190 非零→set——装配侧消费归刀③）。
pub fn set_visible(c: &mut Control, visible: bool) -> Vec<CtrlEvent> {
    let changed = if visible {
        c.state.set_a(domain_a::VISIBLE)
    } else {
        c.state.clear_a(domain_a::VISIBLE)
    };
    let domain = if visible {
        CtrlEvent::DomainASet {
            mask: domain_a::VISIBLE,
            changed,
        }
    } else {
        CtrlEvent::DomainAClear {
            mask: domain_a::VISIBLE,
            changed,
        }
    };
    vec![domain, CtrlEvent::VisibleSet { visible }]
}

/// 槽60 通知（基体 + E-0169 ⑤ 位测试）：
/// 家族 delta 位命中 → 焦点位处理 → 观察者查询 0x40090068 命中则 fire
/// （FUN_6f0be4f0 中段）→ 尾跳槽66（基体三路传播 + 家族状态位反应面）。
pub fn slot60_notify(c: &mut Control, delta: u32, obs_40090068: bool) -> Vec<CtrlEvent> {
    let mut out = Vec::new();
    let mask = c.slot60_mask();
    if delta & mask == 0 {
        return out;
    }
    out.push(CtrlEvent::Slot60FocusDelta { delta });
    if obs_40090068 {
        out.push(CtrlEvent::Slot60Fired {
            key: targets::SLOT60_FIRE_KEY,
        });
    }
    out.extend(slot66_notify(c, delta));
    out
}

/// 槽66（基体可见性传播 + 覆写反应面）：
/// 基体三路委托 [`evtchain::propagate`]（0x10/0x40/0x20）；家族覆写按
/// E-0169 ⑤ 位测试表列出消费的状态位（重布局/重绘反应面，非独立重绘槽）。
pub fn slot66_notify(c: &mut Control, delta: u32) -> Vec<CtrlEvent> {
    let mut out: Vec<CtrlEvent> = evtchain::propagate(delta)
        .into_iter()
        .map(CtrlEvent::Slot66Propagate)
        .collect();
    let (a_bits, b_bits) = c.slot66_reaction();
    let a_hit: u32 = a_bits.iter().filter(|b| delta & **b != 0).map(|&b| b).sum();
    let b_hit: u32 = b_bits.iter().filter(|b| delta & **b != 0).map(|&b| b).sum();
    if a_hit != 0 || b_hit != 0 {
        out.push(CtrlEvent::Slot66React {
            domain_a: a_hit,
            domain_b: b_hit,
        });
    }
    out
}

/// 槽67 焦点位传播器（FUN_6f0a95f0；param≠0→`FUN_6f0be2d0(1)` 子项置焦点位
/// /param=0→`FUN_6f0bf2f0(1)` 清除——E-0169 ⑤ 汇编立即数定案。装载器
/// vt+0x10c(enable) 同槽消费形状：E-0166 使能/禁用调用与 E-0120 tab 面入参）。
pub fn slot67_focus(c: &mut Control, param: u32) -> Vec<CtrlEvent> {
    let set = param != 0;
    let ch = if set {
        c.state.set_a(domain_a::FOCUS)
    } else {
        c.state.clear_a(domain_a::FOCUS)
    };
    vec![
        CtrlEvent::DomainASet {
            mask: domain_a::FOCUS,
            changed: ch && set,
        },
        CtrlEvent::Slot67Focus { param, set },
    ]
}

/// 槽3 点击分发（E-0108 事实④：键 0x40060064 param∈{0x20,0x201} 或键
/// 0x40090069 → 栈组 CMouseEvent → vt+0xec 槽59 音效 → Button 侧
/// FUN_6f0be3a0(1) 状态写）。`key`/`param` 为事件键与载荷。
pub fn click(c: &mut Control, key: u32, param: u32) -> Vec<CtrlEvent> {
    let mut out = Vec::new();
    let keys = c.contract.event_keys;
    let mut hit =
        keys.contains(&key) && (key != targets::CLICK_KEY_SELF || param == 0x20 || param == 0x201);
    if key == targets::CLICK_KEY_ACTIVATE && keys.contains(&key) {
        hit = true;
    }
    if !hit {
        return out;
    }
    if let Some(va) = c.contract.click_sound {
        out.push(CtrlEvent::ClickSound { va });
    }
    if c.contract.class == "CGlueButtonWar3" {
        out.push(CtrlEvent::ClickStateWrite);
    }
    out
}

/// tooltip 挂接形状面（槽34 起/槽35 撤；E-0108 事实④：五控件统一、
/// 串字段非空才起——助手体内部未证，调用形状承载）。
pub fn tooltip_toggle(c: &Control, start: bool) -> Vec<CtrlEvent> {
    vec![CtrlEvent::TooltipToggle {
        start,
        str_off: c.contract.tooltip_str_off,
    }]
}

// ─────────────────────────
// 键盘导航追加段（P1 前端实装班续班·线四；既有面零改动，纯组合面）
// ─────────────────────────

/// Space 激活载荷（E-0108 ④：键 0x40060064 param∈{0x20,0x201} 的 0x20 面
/// ——CMouseEvent 载荷字面；键盘 keydown→slot3 的上游接线不在库，本面只
/// 承载槽3 点击分发门槛）。
pub const SPACE_PAYLOAD: u32 = 0x20;

/// 键盘激活链（press→release→click 既有链**顺序组合**；三原语各自在证：
/// press=`FUN_6f0bec20` 命中 set+按下获焦 bit1、release=`FUN_6f0bedf0`
/// 抬起 clear、click=E-0108 ④ 槽3 点击分发键族门→槽59 音→Button 状态写）。
///
/// 组合序为运行期闭环面（编排窗核定刀面）：Enter 面 key=0x40090069
/// （激活族键，E-0108 ④ 在册契约键族）、Space 面 key=0x40060064
/// param=0x20（[`SPACE_PAYLOAD`]）。**不冒充体级转录**：原版键盘路径中
/// 域位写序与槽3 分派的逐指令交错未在库（`FUN_6f0bec20` 体只证到命中门
/// 与模态锁定位阻断门形状——E-0169 ④ bit7=域B 0x80 焦点获取阻断门，
/// 133 站），模态锁定位门为沿留未决，本组合不建模。
pub fn key_activate(c: &mut Control, key: u32, param: u32) -> Vec<CtrlEvent> {
    let mut out = press(c);
    out.extend(release(c));
    out.extend(click(c, key, param));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctrl(class: &str) -> Control {
        let contract = Control::by_class(class).expect("家族契约在册");
        Control::new(contract)
    }

    /// 域A/域B 四原语对：set 形 `cur|sticky|p`、clear 形 `(~p&cur)|sticky`、
    /// 粘滞位不可经 clear 摘除（E-0169 ①；粘滞字段写方=未决①沿留，测试
    /// 以直置粘滞字承载场景）。
    #[test]
    fn domain_primitives_and_sticky() {
        let mut s = DomainState::default();
        assert!(s.set_a(0x10));
        assert_eq!(s.a_cur, 0x10);
        assert!(!s.set_a(0x10), "同位再 set 无变化");
        // clear 未粘滞位生效。
        assert!(s.set_a(0x20));
        assert!(s.clear_a(0x20));
        assert!(!s.test_a(0x20));
        assert!(s.test_a(0x10));
        // 粘滞场景：sticky 置位后 clear 不可摘除（写方未证，直置承载）。
        s.a_sticky = 0x40;
        s.a_cur = 0;
        s.clear_a(0x40);
        assert_eq!(
            s.a_cur, 0x40,
            "粘滞位 OR 回：clear 不摘除（cur 回弹到 sticky）"
        );
        assert_eq!(s.clear_a(0x40), false, "已回弹态再 clear 无变化");
        // 域B 同形（尾跳目标 vt[61] 不同，模型同态承载）。
        assert!(s.set_b(8));
        assert!(s.test_b(8));
        assert!(s.clear_b(8));
        s.b_sticky = 8;
        s.clear_b(8);
        assert_eq!(s.b_cur, 8, "域B 粘滞位 OR 回");
        assert_eq!(s.clear_b(8), false, "已回弹态再 clear 无变化");
    }

    /// 按下/抬起序列（FUN_6f0bec20/6f0bedf0 + 按下获焦 bit1）。
    #[test]
    fn press_release_sequence() {
        let mut c = ctrl("CGlueButtonWar3");
        let out = press(&mut c);
        assert!(out.contains(&CtrlEvent::Pressed));
        assert!(c.state.test_a(domain_a::PRESSED));
        assert!(c.state.test_a(domain_a::ACTIVE), "按下获焦 bit1 set");
        let out = release(&mut c);
        assert!(out.contains(&CtrlEvent::Released));
        assert!(!c.state.test_a(domain_a::PRESSED));
        assert!(
            c.state.test_a(domain_a::ACTIVE),
            "激活显示态保持（失活体另路 clear）"
        );
    }

    /// MouseEnter/Leave + fire 载荷（FUN_6f0beac0/6f0beb10）。
    #[test]
    fn mouse_hover_events() {
        let mut c = ctrl("CGlueTextButtonWar3");
        let out = mouse_enter(&mut c);
        assert_eq!(
            out,
            vec![
                CtrlEvent::DomainASet {
                    mask: 0x10,
                    changed: true
                },
                CtrlEvent::MouseEnter { fired_payload: 1 },
            ]
        );
        let out = mouse_leave(&mut c);
        assert!(matches!(
            out.last(),
            Some(CtrlEvent::MouseLeave { fired_payload: 0 })
        ));
        assert!(!c.state.test_a(domain_a::HOVER));
    }

    /// SetVisible（FUN_6f095350：谓词→set/clear 域A 0x20）。
    #[test]
    fn visible_bit() {
        let mut c = ctrl("CGlueCheckBoxWar3");
        assert!(set_visible(&mut c, true)
            .iter()
            .any(|e| matches!(e, CtrlEvent::VisibleSet { visible: true })));
        assert!(c.state.test_a(domain_a::VISIBLE));
        set_visible(&mut c, false);
        assert!(!c.state.test_a(domain_a::VISIBLE));
    }

    /// 槽60：家族 delta 位测试（TextButton&4/EditBox&0x40/基体&1）+
    /// 0x40090068 fire + 尾跳槽66。
    #[test]
    fn slot60_family_masks_and_fire() {
        // TextButton：delta=1（基体位）不触发家族槽60 覆写位测试（&4 未中）。
        let mut tb = ctrl("CGlueTextButtonWar3");
        assert!(slot60_notify(&mut tb, 1, true).is_empty());
        // delta=4 命中 → fire + 槽66。
        let out = slot60_notify(&mut tb, 4, true);
        assert!(out.contains(&CtrlEvent::Slot60FocusDelta { delta: 4 }));
        assert!(out.contains(&CtrlEvent::Slot60Fired { key: 0x40090068 }));
        // EditBox delta&0x40。
        let mut eb = ctrl("CGlueEditBoxWar3");
        assert!(slot60_notify(&mut eb, 1, true).is_empty());
        assert!(slot60_notify(&mut eb, 0x40, false)
            .contains(&CtrlEvent::Slot60FocusDelta { delta: 0x40 }));
        // 观察者查询未命中 → 不 fire（FUN_6f0566d0 查询形）。
        let mut b = ctrl("CGlueButtonWar3");
        assert!(!slot60_notify(&mut b, 1, false)
            .iter()
            .any(|e| matches!(e, CtrlEvent::Slot60Fired { .. })));
    }

    /// 槽66 家族反应面（E-0169 ⑤ 位测试表：Button 域A{1,2,4,0x10}+域B{0x200}）。
    #[test]
    fn slot66_family_reactions() {
        let mut b = ctrl("CGlueButtonWar3");
        let out = slot66_notify(&mut b, 0x200);
        assert!(out.contains(&CtrlEvent::Slot66React {
            domain_a: 0,
            domain_b: 0x200,
        }));
        // 基体三路（域B 0x10/0x40/0x20）走 evtchain::propagate。
        let mut base = ctrl("CGlueCheckBoxWar3");
        let out = slot66_notify(&mut base, 0x20);
        assert!(out.iter().any(|e| matches!(
            e,
            CtrlEvent::Slot66Propagate(evtchain::VisibilityPropagation::UnloadRefs)
        )));
    }

    /// 槽67 焦点位传播器极性（param≠0→set/param=0→clear；E-0169 ⑤ 定案）
    /// 与装载器 vt+0x10c(enable) 同槽形状（E-0166 使能/禁用）。
    #[test]
    fn slot67_polarity() {
        let mut c = ctrl("CGlueButtonWar3");
        let out = slot67_focus(&mut c, 1);
        assert!(out.contains(&CtrlEvent::Slot67Focus {
            param: 1,
            set: true
        }));
        assert!(c.state.test_a(domain_a::FOCUS));
        let out = slot67_focus(&mut c, 0);
        assert!(out.contains(&CtrlEvent::Slot67Focus {
            param: 0,
            set: false
        }));
        assert!(!c.state.test_a(domain_a::FOCUS));
    }

    /// 槽3 点击分发（键族+param 门 → 槽59 音效 → Button 状态写）。
    #[test]
    fn click_dispatch_keys_and_sound() {
        let mut b = ctrl("CGlueButtonWar3");
        let out = click(&mut b, targets::CLICK_KEY_SELF, 0x20);
        assert_eq!(
            out,
            vec![
                CtrlEvent::ClickSound {
                    va: targets::CLICK_SOUND
                },
                CtrlEvent::ClickStateWrite,
            ]
        );
        // param 不在 {0x20,0x201} → 不命中。
        assert!(click(&mut b, targets::CLICK_KEY_SELF, 0x99).is_empty());
        // CheckBox 复选音。
        let mut cb = ctrl("CGlueCheckBoxWar3");
        assert_eq!(
            click(&mut cb, targets::CLICK_KEY_SELF, 0x201),
            vec![CtrlEvent::ClickSound {
                va: targets::CHECK_SOUND
            }]
        );
        // 激活族键 0x40090069（Button/CheckBox 契约键族在册）。
        assert!(!click(&mut b, targets::CLICK_KEY_ACTIVATE, 0).is_empty());
        // 键不在契约族 → 空。
        assert!(click(&mut b, 0x1234_5678, 0x20).is_empty());
    }

    /// tooltip 形状面（槽34/35；串字段偏移按契约）。
    #[test]
    fn tooltip_contract_shape() {
        let b = ctrl("CGlueButtonWar3");
        assert_eq!(
            tooltip_toggle(&b, true),
            vec![CtrlEvent::TooltipToggle {
                start: true,
                str_off: Some(0x1e4),
            }]
        );
        // ToolTip/SGF 无 tooltip 串字段（None 不猜）。
        let tt = ctrl("CGlueToolTipWar3");
        assert_eq!(
            tooltip_toggle(&tt, false),
            vec![CtrlEvent::TooltipToggle {
                start: false,
                str_off: None,
            }]
        );
    }
}
