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
//! 追加段（2026-11-14 消费刀）：**次表薄件**（E-0169 ⑥ CSimpleTexture
//! 接口 + E-0198 ① 薄件四体定名）、**行帧数组**（E-0169 ⑦ CListBoxWar3
//! ctor 初始值/槽72 构建序 + E-0198 ② 扩容薄壳/行帧工厂实名）、**观察者
//! 注册对与粘滞字写方带**（E-0198 ③④）。
//!
//! **未证处不实现**（E-0169 未决② + E-0198 沿留）：域B bit8(0x100)/
//! bit4(0x10) 独立写站与粘滞字**运行期消费**（E-0198 ④ 只闭到站级）；
//! `FUN_6f09b830` 跳表分发体内部（jumptable 未恢复，E-0198 ① 如实记）；
//! `FUN_6f0c5f90`/`FUN_6f0c81e0`/`FUN_6f0c9230` 等被调体内部（调用形状
//! 承载）；行高算式逐式（E-0169 ⑦ 只证字段读 +0x80..0x83/+0x8c/+0x8d 与
//! CRT 转换锚，目标行数由宿主输入承载）；收缩迭代方向未证（事件序只承
//! 载逐超出行卸载语义）；tooltip 助手体内部（E-0108 未决⑥）；文本渲染
//! 细节（font 链归后置刀）；对局内控件族（CEscMenu 等归 P0 班消费窗语
//! 义面）。皮肤值 0x64/0x65 消费方未证（E-0163 沿留）——本面只记 hover
//! 位（域A bit4）运行态。

use crate::glue::controls::{self, ControlContract};
use crate::glue::evtchain;

// ─────────────────────────
// 活档锚常量
// ─────────────────────────

/// 通知域原语/交互体/全局锚（E-0169/E-0101/E-0108）。
pub mod targets;

/// 域A 位表（E-0169 ③；写侧 xrefs 97 set+97 clear 站立即数全集口径）。
pub mod domain_a;

/// 域B 位表（E-0169 ④；225 set 站口径）。
pub mod domain_b;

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
    /// 粘滞字段写方已由 E-0198 ④ 闭到站级（+0x1d8 主站 0x6f093xxx 带四
    /// 站，站表见 [`observer`] 段）；set/clear 两路只**读** sticky OR 回，
    /// 写入不在本原语）。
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
    /// 观察者挂接位宿主（域B bit3；挂接面=0x40090067 注册对本体
    /// `FUN_6f0bf060`，E-0198 ③——模型入口 [`observer_attach`]/
    /// [`observer_detach`]）。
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

// ─────────────────────────
// 次表薄件追加段（E-0169 ⑥ + E-0198 ①；2026-11-14 消费刀）
// ─────────────────────────

/// CSimpleTexture 次表薄件锚（次表宿主=this+0xb4 起，E-0004b/E-0055 双槽
/// 布局；E-0169 ⑥ + E-0198 ① 薄件四体定名）。
pub mod tex;

/// 次表薄件事件（FUN_6f0c0090 体序模型）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TexEvent {
    /// 释旧路径前置缓存查找（句柄非零 → `FUN_6f0c90d0()`）。
    OldHandleCacheLookup,
    /// 释旧 RCString（Ordinal_403(FILE_TAG,0x73,0)）+ 句柄清零。
    OldHandleReleased,
    /// 名非空 → Ordinal_507 intern（0x77）→ +0x84 落新句柄。
    Interned { handle: u32 },
    /// +0x88 = param。
    ParamStored { param: u32 },
    /// 尾调重复纹理警告体 `FUN_6f0c9060(param)`（E-0198 ① 定名）。
    DuplicateCheck { param: u32 },
}

/// CSimpleTexture 绑定态（+0x84 句柄 / +0x88 参数；E-0169 ⑥）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SimpleTexture {
    /// +0x84 纹理名 RCString 句柄（0=未绑定）。
    pub name_handle: u32,
    /// +0x88 纹理参数（卸载路径不写——名非空分支内落值）。
    pub param: u32,
}

impl SimpleTexture {
    /// SetTexture 体序（FUN_6f0c0090）：释旧（句柄非零→缓存查找→释放→
    /// 清零）→ 名非空（intern→+0x84→+0x88=param→重复警告体）。intern 结果
    /// 为宿主侧 RCString 产物，显式入参承载不冒充；`name=None` 即卸载形
    /// （次表槽60 `SetTexture(0,+0x88)`——只走释旧，+0x88 原值保留）。
    pub fn set_texture(
        &mut self,
        name: Option<&str>,
        intern_result: u32,
        param: u32,
    ) -> Vec<TexEvent> {
        let mut out = Vec::new();
        if self.name_handle != 0 {
            out.push(TexEvent::OldHandleCacheLookup);
            out.push(TexEvent::OldHandleReleased);
            self.name_handle = 0;
        }
        // 名非空门 = 原体 `name && *name`（空串与零同走纯释旧）。
        if name.is_some_and(|s| !s.is_empty()) {
            self.name_handle = intern_result;
            self.param = param;
            out.push(TexEvent::Interned {
                handle: intern_result,
            });
            out.push(TexEvent::ParamStored { param });
            out.push(TexEvent::DuplicateCheck { param });
        }
        out
    }

    /// 次表槽60 卸载（FUN_6f0c0190 = SetTexture(0,+0x88)：纯释旧形）。
    pub fn unload(&mut self) -> Vec<TexEvent> {
        self.set_texture(None, 0, self.param)
    }

    /// 析构（FUN_6f0bfea0：同调卸载）。
    pub fn drop_texture(&mut self) -> Vec<TexEvent> {
        self.unload()
    }
}

// ─────────────────────────
// 行帧数组追加段（E-0169 ⑦ + E-0198 ②；2026-11-14 消费刀）
// ─────────────────────────

/// CListBoxWar3 行帧数组锚（E-0169 ⑦ ctor 初始值/槽72 构建序 + E-0198 ②
/// 扩容薄壳与行帧工厂实名）。
pub mod rows;

/// 行帧数组事件（槽72 `FUN_6f28df10` 构建序模型；收缩迭代方向未证——
/// 事件只承载逐超出行卸载语义，序不冒充）。
#[derive(Debug, Clone, PartialEq)]
pub enum RowEvent {
    /// 目标>计数：扩容 `FUN_6f29c320(目标)` + 新槽清零。
    Grown { target: usize },
    /// 收缩：超出行逐个 vt[54](+0xd8)(1) 卸载（E-0101 槽54 同形）→槽置零。
    RowUnloaded { index: usize },
    /// 收缩尾：扩容体收缩调用。
    ShrinkTrimmed { target: usize },
    /// 空槽→行帧=vt[74] 工厂（`FUN_6f28d830`；CListBoxItem 域B 初始
    /// 0x111）。
    RowCreated { index: usize },
    /// 事件接线三体 (3/4/5) + vt[73](+0x124) + `FUN_6f0bea20` 挂接。
    RowWired { index: usize },
    /// 锚点装配三体（`FUN_6f0bd7c0/bd960/bd8a0`，E-0140 族）。
    RowAnchored { index: usize },
    /// 行帧 vt[52](+0xd0) 显示。
    RowShown { index: usize },
    /// 尾 +0x210=1（脏标；E-0163 槽68/槽90 SetData 三写点互证同字段）。
    DirtyMarked,
}

/// 行帧（CListBoxItem 级域状态 + 工厂产物帧句柄）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RowFrame {
    /// 工厂链行帧句柄（vt[74] 工厂产物）。
    pub frame: Option<crate::fdf::cframe::FrameId>,
    /// 行帧自身通知域（ctor 域B 初始 0x111 由 [`RowFrameArray::rebuild`]
    /// 落值）。
    pub domain: DomainState,
}

/// CListBoxWar3 行帧数组（+0x224 计数/+0x228 数组/+0x210 脏标）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RowFrameArray {
    pub rows: Vec<RowFrame>,
    /// +0x210 脏标（槽72 构建尾段置 1）。
    pub dirty: bool,
}

impl RowFrameArray {
    /// ctor 形（+0x224/+0x228 清零、+0x210=0；E-0169 ⑦）。
    pub fn new() -> Self {
        RowFrameArray {
            rows: Vec::new(),
            dirty: false,
        }
    }

    /// 槽72（重）构建体序：扩容/收缩 → 逐空槽「工厂→接线→挂接→锚点→显
    /// 示」→ 尾脏标。目标行数为宿主输入（行高算式字段读已证、逐式未证，
    /// CRT 转换锚 [`rows::FLOAT_TO_INT64`] 只作注记）；`factory` 承载
    /// vt[74] 行帧工厂产物。
    pub fn rebuild(
        &mut self,
        target_rows: usize,
        mut factory: impl FnMut() -> RowFrame,
    ) -> Vec<RowEvent> {
        let mut out = Vec::new();
        let count = self.rows.len();
        if target_rows > count {
            self.rows.resize_with(target_rows, || RowFrame::default());
            out.push(RowEvent::Grown {
                target: target_rows,
            });
        } else if target_rows < count {
            // 逐超出行卸载（序未证——降序承载，断言面按集合语义）。
            for index in (target_rows..count).rev() {
                out.push(RowEvent::RowUnloaded { index });
            }
            self.rows.truncate(target_rows);
            out.push(RowEvent::ShrinkTrimmed {
                target: target_rows,
            });
        }
        for (index, row) in self.rows.iter_mut().enumerate() {
            let empty = row.frame.is_none() && row.domain == DomainState::default();
            if empty {
                *row = factory();
                row.domain.b_cur |= rows::ROW_FRAME_INIT_DOMAIN_B;
                out.push(RowEvent::RowCreated { index });
                out.push(RowEvent::RowWired { index });
                out.push(RowEvent::RowAnchored { index });
                out.push(RowEvent::RowShown { index });
            }
        }
        self.dirty = true;
        out.push(RowEvent::DirtyMarked);
        out
    }

    /// 槽60 覆写焦点联动（`FUN_6f298bb0`：父 delta&1 → +0x224/+0x228 遍历
    /// 逐行 vt[67]——谓词实参为宿主输入，极性与槽67 基体同〔param≠0→
    /// set(1)/param=0→clear(1)，E-0169 ⑤〕）。
    pub fn focus_delta(&mut self, parent_delta: u32, predicate: u32) -> Vec<CtrlEvent> {
        if parent_delta & domain_a::FOCUS == 0 {
            return Vec::new();
        }
        let set = predicate != 0;
        let mut out = Vec::new();
        for row in self.rows.iter_mut() {
            let changed = if set {
                row.domain.set_a(domain_a::FOCUS)
            } else {
                row.domain.clear_a(domain_a::FOCUS)
            };
            out.push(CtrlEvent::DomainASet {
                mask: domain_a::FOCUS,
                changed: changed && set,
            });
            out.push(CtrlEvent::Slot67Focus {
                param: predicate,
                set,
            });
        }
        out
    }
}

// ─────────────────────────
// 观察者注册对与粘滞字写方带追加段（E-0198 ③④；2026-11-14 消费刀）
// ─────────────────────────

/// 0x40090067/0x40090068 注册对与粘滞字写方带锚（E-0198 ③④）。
pub mod observer;

/// 观察者注册对事件（`FUN_6f0bf060` 体序模型）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ObserverEvent {
    /// vt+8 虚调注册 `(0x40090067, p1, p2)`。
    Registered { key: u32, p1: u32, p2: u32 },
    /// 注册侧 set(8)（域B bit3 观察者挂接位）。
    DomainBSet { mask: u32, changed: bool },
    /// 摘尽 → `FUN_6f056e00` 注销。
    Unregistered,
    /// 摘尽侧 `FUN_6f0bf320(8)` 清域B。
    DomainBCleared { mask: u32, changed: bool },
}

/// 观察者挂接（FUN_6f0bf060 注册侧：vt+8 三参注册 + set(8)）。
pub fn observer_attach(c: &mut Control, p1: u32, p2: u32) -> Vec<ObserverEvent> {
    let changed = c.state.set_b(domain_b::OBSERVER_ATTACHED);
    c.observer_attached = true;
    vec![
        ObserverEvent::Registered {
            key: observer::KEY_OBSERVER,
            p1,
            p2,
        },
        ObserverEvent::DomainBSet {
            mask: domain_b::OBSERVER_ATTACHED,
            changed,
        },
    ]
}

/// 观察者摘除（摘尽门：挂接位在位 → `FUN_6f056e00` 注销 + clear(8)；
/// 未挂接为无操作——重复摘除语义未证不猜）。
pub fn observer_detach(c: &mut Control) -> Vec<ObserverEvent> {
    if !c.observer_attached {
        return Vec::new();
    }
    let changed = c.state.clear_b(domain_b::OBSERVER_ATTACHED);
    c.observer_attached = false;
    vec![
        ObserverEvent::Unregistered,
        ObserverEvent::DomainBCleared {
            mask: domain_b::OBSERVER_ATTACHED,
            changed,
        },
    ]
}

// ─────────────────────────
// ControlStyle 名表→旗标字→域B 装配位全链追加段（E-0325 增补十二事实㊿；
// MENU-FOCUS8-W R196 消费刀，2026-12-11）
// ─────────────────────────

/// ControlStyle 名表／解析向／序列化向／装配步纯核（E-0325 增补十二事实㊿；
/// 域B bit9/bit10＝装配链位的写方体）。
pub mod style;
#[cfg(test)]
mod tests;
