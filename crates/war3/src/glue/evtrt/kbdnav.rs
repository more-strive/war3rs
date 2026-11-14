//! 键盘导航运行期（E-0094 面/E-0117/E-0167⑥/E-0169⑤：tab/return/space/escape 四键+焦点门+激活门+修饰键路由）。
use super::*;

// ─────────────────────────
// 键盘导航运行期追加段（P1 前端实装班续班·线四；既有面零改动）
// ─────────────────────────
//
// 证据链：E-0094 ④（TAB 双链体级+跳表激活路 type 集 {6,10,0x10,0x14}）+
// E-0117 ④（修饰键两段体 VK 0x11/0x10/0x12→GetKeyState&0xf000）+
// E-0072 ③/E-0146 ④（焦点门 sel2=前台窗）+ E-0169 ⑤（槽67 焦点位传播器
// 极性 param≠0→set(1)/param=0→clear(1)）+ E-0101 ④（槽7 激活双侧通知）+
// E-0108 ④（槽3 点击键族 0x40060064 param∈{0x20,0x201}/0x40090069）+
// E-0167 ⑥（ESC 键码域 0x200 三段接线：0x40060064 帧族键通道→FUN_6f09b490
// 键族分发器→vt+0x54=槽21 派发；E-0146 OS 链 FUN_6f14b7c0 为独立通路
// 不混用）+ E-0121 ③（MainMenu 槽21 四路共享动作）+ E-0114/E-0120
// （Options 槽21=Cancel 同体）。消费 [`crate::window::dispatch`]（TAB 双链
// 体级模型，只读）、[`ctrlrt::key_activate`]（键盘激活链组合）、
// [`evtchain::activate`]（槽7）、`pump::is_activate_type/modifier_vk`
// （分发器门/修饰键 VK 映射）——零重实现。
//
// **未证处不实现/沿留**：① `PostMessageA(this+4,0x28,…)` 接收侧语义
// （dispatch.rs SIBLING_POST_MSG「语义未证不命名」）——步进命中→槽67 焦点
// 传播的原始接线缺环，本段以「兄弟序命中→旧焦点槽67(0)→新焦点槽67(1)」
// 闭环形状承载并显式登记（clear 先于 set 为模型序，原始交错未证）；
// ② 列表步行帧焦点联动（E-0169 ⑤ 槽60 覆写→逐子项 vt[67]）宿主 Control
// 不在 ScreenRuntime 域——只承载调用序；③ Space 键盘 keydown→slot3 上游
// 接线未证（只承载 E-0108 ④ slot3 分发面）；④ ESC 键族分发器门
// （DAT_6fb662e8&1 离场旗）与键注册对象查找（FUN_6f099b30）为宿主读数，
// 本段按门开承载；⑤ MainMenu 槽21 四路分流输入（realm 态 +0x5d8/栈尾值）
// 为宿主态，路由由调用方给。

/// ESC 键码（事件 +0x10 域；glue 屏槽21 0x200 门——E-0167 ⑥/E-0114）。
pub const ESC_KEY_CODE: u32 = 0x200;

/// VK_SPACE（公开 SDK 值；E-0087 ③ wndproc 字面 + E-0108 ④ 载荷 0x20 同值）。
pub const VK_SPACE: u32 = 0x20;

/// TAB 修饰键路由选择（`pump::ui_dispatch` ④ 分支序转录；E-0094 ④/E-0117 ④）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabRoute {
    /// Ctrl 探针命中 → 列表内焦点步（FUN_6f14bca0；列表步返 0 落默认尾，
    /// 无兄弟回退——raw 分支序）。
    List,
    /// 非 Ctrl 非 Alt → 兄弟序遍历（FUN_6f14d190，backward=Shift 探针读数）。
    Sibling { backward: bool },
    /// Alt 探针命中或焦点门未过 → 不路由（分发器落默认尾 IsDialogMessageA）。
    None,
}

/// 屏级 TAB 兄弟序表行（FUN_6f14d190 项消费字段投影；OS 门/句柄读数由
/// 调用方供给——headless 无窗环境如实显式化，不冒充宿主读数）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SiblingRow {
    /// 控件帧 id（ControlNode.frame.0）。
    pub control: u32,
    /// 项 `+0x30` 序（-1=不参与）。
    pub order: i32,
    /// `IsWindowEnabled` 门读数（FUN_6f14afe0，项 +0x14）。
    pub enabled: bool,
    /// `IsWindowVisible` 门读数（FUN_6f14b1a0）。
    pub visible: bool,
    /// 项 `+0x14` 子窗句柄读数（PostMessage wparam 载体）。
    pub child_hwnd: u32,
}

/// 列表步输入（Ctrl 路；FUN_6f14bca0 消费读数，调用方供给）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListStepInput {
    /// type-0xF 项表投影（dispatch::TabItemRow；Some(child)=命中项）。
    pub items: Vec<Option<u32>>,
    /// 槽23（vt+0x5C）焦点索引读数。
    pub current_index: i32,
    /// 计数查询读数（SendMessageA(项+0x14, 0x1304, 0, 0)）。
    pub count: i32,
}

/// TAB 键运行期输入读数（宿主/OS 侧读数显式承载：GetKeyState 高位带
/// E-0117、前台窗 sel2=E-0146 ④、兄弟序表门=FUN_6f14d190 `this+0x60`）。
#[derive(Debug, Clone, Default)]
pub struct KbdNavInput {
    /// 焦点门比对侧一：分发器管理器 `+0x4` 字段读数。
    pub mgr_hwnd: u32,
    /// 焦点门比对侧二：`FUN_6f14d670(sel2)`=GetForegroundWindow 读数。
    pub foreground_hwnd: u32,
    /// GetKeyState(VK_CONTROL 0x11) 高位带读数（E-0117 两段体）。
    pub ctrl_down: bool,
    /// GetKeyState(VK_SHIFT 0x10) 高位带读数。
    pub shift_down: bool,
    /// GetKeyState(VK_MENU 0x12) 高位带读数。
    pub alt_down: bool,
    /// 兄弟遍历表门（FUN_6f14d190 `this+0x60` 读数；false=返 0 无副作用）。
    pub table_gate_open: bool,
    /// 兄弟序表行（门开时扫描域）。
    pub rows: Vec<SiblingRow>,
    /// 列表步输入（Ctrl 路；None=无列表宿主读数→NoTarget）。
    pub list: Option<ListStepInput>,
}

/// 激活门读数（`pump::ui_dispatch` ③ 消费字段；E-0094 ⑤ 帧族槽级——
/// 逐控件 type/flags 归属不在库，调用方供给读数）。
#[derive(Debug, Clone, Copy, Default)]
pub struct ActivateGate {
    /// UI 对象 `+0x4` 标志位（位 0x40=RETURN 不激活）。
    pub flags: u32,
    /// UI 对象 `+0x10` 类型字段（激活路 type∈{6,10,0x10,0x14}）。
    pub obj_type: u32,
}

/// 键盘事件键面归类（**只收已证键面**——E-0094 ④/E-0108 ④/E-0167 ⑥；
/// 不在库的键不造，返回 [`KeyFace::Unrouted`] 由调用方按原样登记）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyFace {
    /// TAB（VK_TAB 0x09+KEYDOWN；分发器焦点链路，无类别键——E-0094 ④）。
    Tab,
    /// Enter（VK_RETURN 0x0D+KEYDOWN；跳表激活路→槽7——E-0094 ④/E-0101 ④）。
    Return,
    /// Space（VK_SPACE 0x20；槽3 点击分发 0x40060064 param 0x20 面——
    /// E-0108 ④）。
    Space,
    /// ESC（键码域 0x200；0x40060064 帧族键通道→键族分发器→槽21——
    /// E-0167 ⑥）。
    Escape,
    /// 未在库键面（不造）。
    Unrouted,
}

/// 按键值归类键盘键面（vk=MSG.wParam 或键码域读数）。
pub fn key_face(vk: u32) -> KeyFace {
    match vk {
        crate::window::pump::vk::TAB => KeyFace::Tab,
        crate::window::pump::vk::RETURN => KeyFace::Return,
        VK_SPACE => KeyFace::Space,
        crate::window::pump::vk::ESCAPE => KeyFace::Escape,
        _ => KeyFace::Unrouted,
    }
}

/// ESC 槽21 路由结构化状态（每分支如实分档——「未实现/未证」不伪装执行；
/// 2026-11-15 导航路由闭合刀定案面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EscStatus {
    /// 槽21 执行面已落：Options=Cancel 同体（回滚+返回尾段）/SS=case0xd
    /// 哨兵退场路/N 表直切族（点击音+`FUN_6f2e4xx0(N)` 切屏）。
    Executed,
    /// 槽21 语义在册、共享动作执行面未在已证集（MainMenu RealmCancel/
    /// RealmRelaunch/BnClose 路——case 同函数但体语义沿留，登记不执行）。
    RoutedNotExecuted,
    /// MainMenu 四路分流输入未给（realm 态 +0x5d8/对话框栈尾值=宿主态，
    /// E-0121③ 沿留⑤）。
    HostInputPending,
    /// N 表直切目标屏未构建/未扩（[`crate::glue::screenmgr::UNSUPPORTED_SCREENS`]
    /// 或装配面未建——[`crate::glue::screenmgr::BuildError::UnimplementedScreen`]
    /// 结构化透传，不切屏）。
    TargetNotBuilt(u8),
    /// 屏无槽21 ESC 语义在册（Title 族基线重派发槽4 无 ESC 特化/摘要未列
    /// N 的屏〔Skirmish·Campaign·GameChatroom·BN 族〕/Loading 特例走 0x201
    /// 键码非 0x200 ESC 面——证据缺口如实承载，零效果）。
    NoSemantics,
}

/// 键盘导航运行期效果（断言面）。
#[derive(Debug, Clone, PartialEq)]
pub enum KbdNavEvent {
    /// 焦点门判定（FUN_6f14b050 形：this+4==前台窗读数）。
    FocusGate(bool),
    /// 修饰键探针（E-0117 两段体：which→VK→高位带读数）。
    ModifierProbe { which: u32, vk: u32, down: bool },
    /// TAB 路由选择。
    TabRoute(TabRoute),
    /// 兄弟遍历效果序（dispatch::sibling_walk 全体转录载体）。
    SiblingWalk(Vec<crate::window::dispatch::SiblingWalkCall>),
    /// 列表步效果序（dispatch::list_focus_step 全体转录载体）。
    ListStep(Vec<crate::window::dispatch::ListStepCall>),
    /// 槽67 焦点位传播（E-0169 ⑤ 极性；控件帧 id）。
    FocusTransfer { control: u32, set: bool },
    /// 步进无目标（表门关/参与表空/type-0xF 无命中/列表宿主读数缺——
    /// raw 返 0 无副作用）。
    NoTarget,
    /// 键盘激活链完成（press→release→click CtrlEvent 载体 + 键面）。
    Activated {
        control: u32,
        key: u32,
        param: u32,
        face: Vec<ctrlrt::CtrlEvent>,
    },
    /// 激活被分发器门拦（flags 0x40 / type 非激活路——落默认尾）。
    ActivateBlocked { control: u32, reason: &'static str },
    /// fire→屏槽3 分发已发生（载荷=case；既有 fire_control 链产物）。
    Dispatched { screen: u8, case: u32 },
    /// ESC 槽21 路由（E-0167 ⑥；状态分档见 [`EscStatus`]）。
    EscRouted {
        screen: u8,
        handler_va: u32,
        status: EscStatus,
    },
}

impl EventRuntime {
    /// 当前焦点控件帧 id（域A bit0 在位的 Named 控件；E-0169 ③ 焦点位）。
    fn focused_control_id(&self, index: u8) -> Option<u32> {
        let rt = self.screens.get(index as usize)?.as_ref()?;
        rt.control_set
            .iter()
            .find(|n| {
                n.control
                    .as_ref()
                    .map_or(false, |c| c.state.test_a(ctrlrt::domain_a::FOCUS))
            })
            .map(|n| n.frame.0)
    }

    /// 槽67 焦点位传播落地（E-0169 ⑤ 极性；仅 Named 控件域承载——
    /// Direct 通道/无控件运行体节点不承载域位）。
    fn focus_apply(&mut self, index: u8, control: u32, param: u32) -> bool {
        let Some(rt) = self
            .screens
            .get_mut(index as usize)
            .and_then(|s| s.as_mut())
        else {
            return false;
        };
        let Some(node) = rt.control_set.iter_mut().find(|n| n.frame.0 == control) else {
            return false;
        };
        let Some(c) = node.control.as_mut() else {
            return false;
        };
        ctrlrt::slot67_focus(c, param);
        true
    }

    fn with_control_mut(
        &mut self,
        index: u8,
        name: &str,
        f: impl FnOnce(&mut Control) -> Vec<ctrlrt::CtrlEvent>,
    ) -> Option<Vec<ctrlrt::CtrlEvent>> {
        let node = self
            .screens
            .get_mut(index as usize)?
            .as_mut()?
            .control_set
            .iter_mut()
            .find(|n| n.name == name)?;
        node.control.as_mut().map(f)
    }

    /// 键盘 TAB 事件运行期（追加段闭环第一环）：焦点门→修饰键路由→双链
    /// 步进（dispatch.rs 体级模型只读消费）→槽67 焦点传播。
    ///
    /// 路由分支序=`pump::ui_dispatch` ④ 转录（Ctrl→列表步；非 Alt→兄弟序
    /// backward=Shift；Alt/门外→默认尾不路由）。步进命中后的焦点传播为
    /// **闭环形状面**（沿留①）：`PostMessageA(0x28)` 接收侧语义未证。
    pub fn tab_key(&mut self, index: u8, nav: &KbdNavInput) -> Vec<KbdNavEvent> {
        use crate::window::dispatch as wdispatch;
        let mut out = Vec::new();
        // ① 焦点门（FUN_6f14b050 形；input::focus_gate_matches 零重实现）。
        let gate = crate::window::input::focus_gate_matches(nav.mgr_hwnd, nav.foreground_hwnd);
        out.push(KbdNavEvent::FocusGate(gate));
        // ② 修饰键路由（探针序=ui_dispatch ④；VK 映射=E-0117 两段体）。
        let route = if !gate {
            TabRoute::None
        } else if nav.ctrl_down {
            out.push(KbdNavEvent::ModifierProbe {
                which: 0,
                vk: crate::window::pump::modifier_vk(0),
                down: true,
            });
            TabRoute::List
        } else {
            out.push(KbdNavEvent::ModifierProbe {
                which: 0,
                vk: crate::window::pump::modifier_vk(0),
                down: false,
            });
            if nav.alt_down {
                out.push(KbdNavEvent::ModifierProbe {
                    which: 2,
                    vk: crate::window::pump::modifier_vk(2),
                    down: true,
                });
                TabRoute::None
            } else {
                out.push(KbdNavEvent::ModifierProbe {
                    which: 2,
                    vk: crate::window::pump::modifier_vk(2),
                    down: false,
                });
                out.push(KbdNavEvent::ModifierProbe {
                    which: 1,
                    vk: crate::window::pump::modifier_vk(1),
                    down: nav.shift_down,
                });
                TabRoute::Sibling {
                    backward: nav.shift_down,
                }
            }
        };
        out.push(KbdNavEvent::TabRoute(route));
        // ③ 双链步进（dispatch.rs 体级模型；未证不实现沿留①②）。
        let target = match route {
            TabRoute::None => None,
            TabRoute::List => {
                let stepped = nav.list.as_ref().and_then(|li| {
                    let items: Vec<Option<usize>> =
                        li.items.iter().map(|i| i.map(|v| v as usize)).collect();
                    wdispatch::list_focus_step(&items, li.current_index, li.count, nav.shift_down)
                });
                match stepped {
                    Some(calls) => {
                        // 行帧焦点联动=沿留②（宿主 Control 不在 ScreenRuntime 域）。
                        out.push(KbdNavEvent::ListStep(calls));
                        None
                    }
                    None => {
                        out.push(KbdNavEvent::NoTarget);
                        None
                    }
                }
            }
            TabRoute::Sibling { backward } => {
                let entries: Vec<wdispatch::SiblingEntry> = nav
                    .rows
                    .iter()
                    .map(|r| wdispatch::SiblingEntry {
                        id: r.control as usize,
                        order: r.order,
                        enabled: r.enabled,
                        visible: r.visible,
                        child_hwnd: r.child_hwnd,
                    })
                    .collect();
                let focused_order = self
                    .focused_control_id(index)
                    .and_then(|id| nav.rows.iter().find(|r| r.control == id).map(|r| r.order));
                match wdispatch::sibling_walk(
                    nav.table_gate_open,
                    focused_order,
                    &entries,
                    backward,
                ) {
                    Some(calls) => {
                        let t = calls.iter().find_map(|c| match c {
                            wdispatch::SiblingWalkCall::Target(id, _)
                            | wdispatch::SiblingWalkCall::WrapTarget(id, _) => Some(*id as u32),
                            _ => None,
                        });
                        out.push(KbdNavEvent::SiblingWalk(calls));
                        t
                    }
                    None => {
                        out.push(KbdNavEvent::NoTarget);
                        None
                    }
                }
            }
        };
        // ④ 槽67 焦点位传播（E-0169 ⑤ 极性；旧 clear→新 set 为模型序——沿留①）。
        if let Some(t) = target {
            let old = self.focused_control_id(index);
            if let Some(old) = old {
                if old != t && self.focus_apply(index, old, 0) {
                    out.push(KbdNavEvent::FocusTransfer {
                        control: old,
                        set: false,
                    });
                }
            }
            if self.focus_apply(index, t, 1) {
                out.push(KbdNavEvent::FocusTransfer {
                    control: t,
                    set: true,
                });
            }
        }
        out
    }

    /// 键盘激活运行期（追加段闭环第二环）：聚焦控件→分发器激活门→槽7
    /// 激活→press→release→click（[`ctrlrt::key_activate`] 既有链组合）→
    /// fire→屏槽3 case 分发（既有 [`EventRuntime::fire_control`] 链零重实现）。
    ///
    /// 门=`pump::ui_dispatch` ③（flags 0x40 位 + 跳表激活 type 集）；目标=
    /// 域A bit0 在位控件（E-0169 ③ 焦点位）。无聚焦控件→零效果（分发器
    /// 解析不中同形落默认尾）。
    fn key_activate_face(
        &mut self,
        index: u8,
        gate: &ActivateGate,
        key: u32,
        param: u32,
    ) -> Vec<KbdNavEvent> {
        let mut out = Vec::new();
        let Some(target) = self.focused_control_id(index) else {
            return out;
        };
        if gate.flags & crate::window::pump::targets::OBJ_FLAGS_NO_ACTIVATE != 0 {
            out.push(KbdNavEvent::ActivateBlocked {
                control: target,
                reason: "flags 0x40（RETURN 不激活位）",
            });
            return out;
        }
        if !crate::window::pump::is_activate_type(gate.obj_type) {
            out.push(KbdNavEvent::ActivateBlocked {
                control: target,
                reason: "type 非激活路（跳表字节非 0，落默认尾）",
            });
            return out;
        }
        // 槽7 激活双侧通知（evtchain::activate 零重实现；与 click_control 同序）。
        for call in evtchain::activate(&mut self.active, target) {
            self.log.push(ActionEvent::Activated(call));
        }
        // press→release→click 既有链组合（ctrlrt::key_activate；E-0108 ④ 键族门）。
        let name = self
            .screens
            .get(index as usize)
            .and_then(|s| s.as_ref())
            .and_then(|rt| rt.control_set.iter().find(|n| n.frame.0 == target))
            .map(|n| n.name.clone());
        let mut face = Vec::new();
        if let Some(name) = &name {
            if let Some(f) =
                self.with_control_mut(index, name, |c| ctrlrt::key_activate(c, key, param))
            {
                face = f;
            }
        }
        // fire→观察者→屏槽3（既有链；载荷=case）。
        let log_before = self.log.len();
        if let Some(name) = &name {
            self.fire_control(index, name);
        }
        let dispatched: Vec<(u8, u32)> = self.log[log_before..]
            .iter()
            .filter_map(|e| match e {
                ActionEvent::Dispatched { screen, case } => Some((*screen, *case)),
                _ => None,
            })
            .collect();
        for (screen, case) in dispatched {
            out.push(KbdNavEvent::Dispatched { screen, case });
        }
        out.push(KbdNavEvent::Activated {
            control: target,
            key,
            param,
            face,
        });
        out
    }

    /// Enter 激活（VK_RETURN 面）：槽3 点击键=0x40090069（激活族键，
    /// E-0108 ④ 在册契约键族）。
    pub fn return_key(&mut self, index: u8, gate: &ActivateGate) -> Vec<KbdNavEvent> {
        self.key_activate_face(index, gate, ctrlrt::targets::CLICK_KEY_ACTIVATE, 0)
    }

    /// Space 激活（VK_SPACE 面）：槽3 点击键=0x40060064 param 0x20
    /// （E-0108 ④ 槽3 分发面；keydown→slot3 上游接线未证沿留③）。
    pub fn space_key(&mut self, index: u8, gate: &ActivateGate) -> Vec<KbdNavEvent> {
        self.key_activate_face(
            index,
            gate,
            ctrlrt::targets::CLICK_KEY_SELF,
            ctrlrt::SPACE_PAYLOAD,
        )
    }

    /// ESC 运行期（追加段；E-0167 ⑥ 三段接线 glue 屏段）：键码域 0x200 门
    /// →槽21 路由。逐屏执行面（2026-11-15 导航路由闭合刀扩域——全部消费
    /// 已登记证据，零新取证）：
    /// - **Options(3)**=Cancel 同体（cases::OPTIONS_SLOT21_CANCEL_HANDLER
    ///   +点击音 FUN_6f33b500，E-0121 B 尾；Cancel 返回尾段=E-0121 raw
    ///   `FUN_6f295c20` 尾 `FUN_6f29b6b0(2)`——延迟切屏 `+0x180=2` 写入，
    ///   切屏归 case0x16 消费步）；
    /// - **MainMenu(2)** 四路共享动作（cases::MainMenuSlot21Route，E-0121 ③
    ///   ——路由输入=realm 态/栈尾值宿主读数由调用方给，Exit 路=case 0xc
    ///   同函数→退场形状执行面；E-0064 CANCEL_MAINMENU_DUAL {3,4} 首刀值由
    ///   E-0121 复验版四路收编沿留，不双消费）；
    /// - **ScoreScreen(12)**=点击音+FUN_6f2c6d60（=case0xd 同体，E-0126 ⑨
    ///   slot21 旁证——退场哨兵路经 [`GlueMgr::route_case`]，全局 0x11 哨兵
    ///   面；门 `(*(this+0x288)+0xb0)&3` 子帧可见族=宿主读数按门开承载）；
    /// - **N 表直切族**（`overrides::CANCEL_TARGETS` 7 行，E-0064 ③ 槽21
    ///   `FUN_6f2e4xx0(N)` 切屏族：SP→2/LMJoin→2/LMCreate→8/LMLoad→8/
    ///   VR→4/LS→4/CC→4——N 即目标屏枚举；点击音+[`GlueMgr::direct_switch`]，
    ///   目标未构建→[`EscStatus::TargetNotBuilt`] 结构化）。
    /// 其余屏（Title 族基线/Skirmish/Campaign/GameChatroom/BN 族/Loading
    /// 0x201 特例面）无槽21 ESC 语义在册→[`EscStatus::NoSemantics`] 零效果。
    /// 非 0x200 键码：0x200 门不过零效果（raw 槽21 早退）。键族分发器门
    /// （DAT_6fb662e8&1 离场旗）与键注册对象查找（FUN_6f099b30）为宿主
    /// 读数——本面按门开承载（沿留④）。ESC 走键族分发器→槽21，**不经**
    /// 槽4→槽3 观察者链（E-0167 ⑥ 域分流），不调 fire。
    pub fn escape_key(
        &mut self,
        index: u8,
        key_code: u32,
        main_menu_route: Option<cases::MainMenuSlot21Route>,
    ) -> Vec<KbdNavEvent> {
        let mut out = Vec::new();
        if key_code != ESC_KEY_CODE {
            return out;
        }
        match index {
            3 => {
                out.push(KbdNavEvent::EscRouted {
                    screen: 3,
                    handler_va: cases::SLOT21_OPTIONS_MENU,
                    status: EscStatus::Executed,
                });
                self.log.push(ActionEvent::AudioCall {
                    va: cases::FN_CLICK_SOUND,
                    arg: 0,
                });
                self.options_cancel();
            }
            2 => match main_menu_route {
                Some(route) => {
                    let va = route.shared_handler_va();
                    let executed = matches!(route, cases::MainMenuSlot21Route::Exit);
                    out.push(KbdNavEvent::EscRouted {
                        screen: 2,
                        handler_va: va,
                        status: if executed {
                            EscStatus::Executed
                        } else {
                            EscStatus::RoutedNotExecuted
                        },
                    });
                    if executed {
                        self.log.push(ActionEvent::ExitRequested {
                            va: targets::EXIT_CHAIN,
                        });
                    } else {
                        self.log.push(ActionEvent::Recorded {
                            screen: 2,
                            case: 0,
                            handler_va: va,
                            note: "MainMenu 槽21 共享动作=对应 case 同函数（E-0121 ③）；case 执行面未在已证集，登记",
                        });
                    }
                }
                None => {
                    let va = cases::SLOT21_MAIN_MENU;
                    out.push(KbdNavEvent::EscRouted {
                        screen: 2,
                        handler_va: va,
                        status: EscStatus::HostInputPending,
                    });
                    self.log.push(ActionEvent::Recorded {
                        screen: 2,
                        case: 0,
                        handler_va: va,
                        note: "MainMenu 槽21 多路分流输入未给（realm 态/栈尾值=宿主态，沿留⑤）",
                    });
                }
            },
            12 => {
                // SS 槽21（E-0126 ⑨）：点击音+FUN_6f2c6d60=case0xd 同体——
                // 退场哨兵路复用 route_case（0x11 哨兵写不切屏：SetScreen
                // 目标=GlobalMemory 形静态不定值，E-0063）。
                out.push(KbdNavEvent::EscRouted {
                    screen: 12,
                    handler_va: cases::SLOT21_SCORE_SCREEN,
                    status: EscStatus::Executed,
                });
                self.log.push(ActionEvent::AudioCall {
                    va: cases::FN_CLICK_SOUND,
                    arg: 0,
                });
                let _ = self.mgr.route_case(12, 0x0d);
            }
            screen => {
                // N 表直切族（E-0064 ③ CANCEL_TARGETS）：点击音+FUN_6f2e4xx0(N)。
                // 逐屏槽21 体 VA 未逐屏在册（仅 MM/Options/SS 三体有锚）——
                // handler_va=0 如实；N=目标屏枚举在册即切。
                if let Some(&(_, target)) = crate::glue::overrides::CANCEL_TARGETS
                    .iter()
                    .find(|(s, _)| *s == screen)
                {
                    self.log.push(ActionEvent::AudioCall {
                        va: cases::FN_CLICK_SOUND,
                        arg: 0,
                    });
                    let status = match self.mgr.direct_switch(screen, target as u8) {
                        Ok(()) => EscStatus::Executed,
                        Err(crate::glue::screenmgr::BuildError::UnimplementedScreen(t)) => {
                            EscStatus::TargetNotBuilt(t)
                        }
                        Err(other) => {
                            unreachable!("direct_switch 只出 UnimplementedScreen：{other:?}")
                        }
                    };
                    out.push(KbdNavEvent::EscRouted {
                        screen,
                        handler_va: 0,
                        status,
                    });
                } else {
                    out.push(KbdNavEvent::EscRouted {
                        screen,
                        handler_va: if screen == 0 {
                            // Title 槽21=族基线 0x6f09b9b0（E-0126 勘误定案）：
                            // 尾跳重派发槽4，无 ESC 特化语义——锚定+零效果。
                            cases::TITLE_SLOT21_BASELINE
                        } else {
                            0
                        },
                        status: EscStatus::NoSemantics,
                    });
                }
            }
        }
        out
    }
}
