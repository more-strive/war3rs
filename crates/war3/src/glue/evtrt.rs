//! 事件链运行期+偏好接入（`glue::evtrt`，P1 线一刀⑤）。
//!
//! 证据：E-0101（起源链契约：注册对三步链〔查子控件→CControlSet 集挂→
//! FUN_6f0bf020〕/观察者记录 AUObserverEventReg〔键=类别键/观察者=屏/
//! 载荷=事件号〕/fire 守卫 this+8 门+this+4 ++--/槽3=观察者回调/槽7 激活/
//! 槽66 传播）+ E-0102（fire 链定案：槽4=FUN_6f056300 纯虚槽入口，0x40090064
//! 全库 35 位点无一 fire 本体；每屏注册对全表）+ E-0136 [`events`]（24 屏
//! 注册对静态表只读装载）+ E-0144/E-0114/E-0120/E-0121 [`cases`]（屏级 case
//! 语义表只读消费：MainMenu 34/Options 24 全表、OK=写偏好+音频应用、
//! Cancel=重读反转、延迟切屏字段）+ E-0127 [`prefs`]（应用分发逐 id 29/50
//! 分支/装载 FUN_6f023240/批量/对局三路径——只读消费产品面）+ E-0127/E-0032
//! （读写缓存面）+ [`evtchain`]（fire/槽7/槽66 模型零重实现复用）+
//! [`window::observer`]（观察者哈希模型零重实现复用）+ [`ctrlrt`]（控件
//! 运行体挂接）。
//!
//! 全链（headless 纯模型）：
//! ```text
//! 注册：events::SCREEN_EVENTS[i].registrations
//!   └─ Named: 查子帧（cframe 纯查）→ CControlSet 集挂（+4 计数++/node[3]=门）
//!       → 观察者表 register_or_replace(类别键, 事件号, 屏)
//!   └─ Direct: 屏帧自身表注册（体内直发原语形态）
//! 点击：activate（槽7 双侧通知）→ fire（守卫/计数/observer::walk 载荷覆写）
//!   └─ 屏槽3 = 观察者回调：载荷=case 号 → dispatch_case（cases 语义表）
//!       └─ 动作：SetScreen/延迟切屏/音频形状/偏好写+应用分发/退场形状
//! ```
//!
//! **未证处不实现**：E-0101 未决②③④⑥（槽36/37 体内容、槽65 体、
//! AUObserverEventReg 摘链析构次序、fire 虚调用位枚举——鼠标点击→槽4 的具体
//! 虚调用位）；E-0127 未决⑥（Options OK 内层 FUN_6f29b260 逐项应用序——模型
//! 以「写缓存→FUN_6f023310 逐 id 分发」形状承载并显式登记）；E-0121 未决②③
//! （FUN_6f057830 退场终结语义、MainMenu case0x14/0x1b 支路）；E-0120 未决①
//! （设备枚举体）；对局内 Esc Panel 45 case（归 P0 班 e0192 面）；netsetup/
//! bnet 运行期（TR-NET 边界）。cases 语义表**只读消费**：未列执行面的 case
//! 以 `ActionEvent::Recorded` 登记不冒充执行。

use std::collections::{BTreeMap, VecDeque};

use crate::fdf::cframe::FrameId;
use crate::glue::cases;
use crate::glue::ctrlrt::{self, Control};
use crate::glue::events::{self, EventRegistration, RegForm};
use crate::glue::evtchain;
use crate::glue::screenmgr::GlueMgr;
use crate::prefs::{apply_dispatch, EngineProbe, RuntimePreferences};
use crate::window::observer::{self, ObserverTable, TableInit};
use crate::window::pump::GlueEvent;

// ─────────────────────────
// 活档锚常量
// ─────────────────────────

/// 事件链运行期锚（E-0101/E-0102/E-0120/E-0121）。
pub mod targets {
    /// fire 公共入口（CControl 槽4 vt+0x10；纯虚槽入口零直接调用方）。
    pub const FIRE_ENTRY: u32 = crate::glue::evtchain::targets::FIRE_ENTRY;
    /// fire 唯一下游桶走查。
    pub const FIRE_WALK: u32 = crate::glue::evtchain::targets::FIRE_WALK;
    /// 控件标准类别键（观察者桶键；0x40090064）。
    pub const KEY_CONTROL: u32 = crate::glue::events::KEY_CONTROL_STANDARD;
    /// 槽7 激活基体（this≠全局活动控件三步）。
    pub const SLOT7_BODY: u32 = crate::glue::evtchain::targets::SLOT7_BODY;
    /// Options OK=写偏好+音频应用（体 134B；E-0120② 定案）。
    pub const OPTIONS_OK_HANDLER: u32 = crate::glue::cases::OPTIONS_OK_HANDLER;
    /// OK 偏好大清单（FUN_6f29b260 3006B；逐项应用序=未决⑥沿留）。
    pub const OPTIONS_OK_PREF_BODY: u32 = 0x6f29_b260;
    /// OK 音频应用入口（FUN_6f29b6b0）→ 音效（FUN_6f3225f0）。
    pub const OPTIONS_OK_AUDIO: u32 = 0x6f29_b6b0;
    pub const AUDIO_APPLY: u32 = 0x6f32_25f0;
    /// Cancel=放弃并回读（体 2093B；FUN_6f023e00 比较读+FUN_6f023240 条件重读
    /// +FUN_6f0e3290 刷新；E-0120②/E-0121④）。
    pub const OPTIONS_CANCEL_HANDLER: u32 = crate::glue::cases::OPTIONS_CANCEL_HANDLER;
    pub const CANCEL_REFRESH: u32 = 0x6f0e_3290;
    /// 退出链首体（MainMenu case0xc；终结语义=E-0121 未决②沿留）。
    pub const EXIT_CHAIN: u32 = 0x6f05_7820;
    /// 三 tab 核心（FUN_6f29cb60；E-0120③）。
    pub const OPTIONS_TAB_CORE: u32 = 0x6f29_cb60;
    /// 模式选择入口（SinglePlayer FUN_6f2e4580；E-0122②）。
    pub const SP_MODE_SELECT: u32 = crate::glue::cases::FN_MODE_SELECT;
    /// 点击音（E-0029 锚；Cancel 携点击音，E-0122）。
    pub const CLICK_SOUND: u32 = crate::glue::cases::FN_CLICK_SOUND;
    /// 注册对三步链（集挂/查名/分流——[`evtchain::targets`] 同值交叉锚）。
    pub const CONTROL_SET_ADD: u32 = crate::glue::evtchain::targets::CONTROL_SET_ADD;
    pub const FIND_CHILD: u32 = crate::glue::evtchain::targets::FIND_CHILD;
    pub const FAMILY_ROUTER: u32 = crate::glue::evtchain::targets::FAMILY_ROUTER;
    /// 观察者节点池/真表池全局（模型以单池承载）。
    pub const NODE_POOL_GLOBAL: usize = crate::window::observer::targets::NODE_POOL;
    /// 真表初值打包字（0x400；FUN_6f055d30 定案）。
    pub const TABLE_INIT_PACKED: u32 = crate::window::observer::targets::TABLE_INIT_PACKED;
}

// ─────────────────────────
// 屏运行时（控件集 + 观察者表）
// ─────────────────────────

/// 一个已注册控件（注册对三步链产物）。
#[derive(Debug, Clone)]
pub struct ControlNode {
    /// FDF 名（Direct 通道无名为空串——挂屏帧自身表）。
    pub name: String,
    /// 控件帧（arena 句柄；Direct=屏帧）。
    pub frame: FrameId,
    /// 控件运行体（通知域状态；家族契约按 FDF 类型路由，未知=八类外不猜）。
    pub control: Option<Control>,
    /// 控件观察者哈希表（懒建 FUN_6f0565e0 形；Direct=屏帧自身表）。
    pub observer: ObserverTable,
    /// CControlSet 节点 [3] 可见门控（控件 +0xb0&3；模型 flags_c 低 2 位）。
    pub gate: u32,
    /// 已注册事件号集（载荷域）。
    pub events: Vec<u32>,
}

/// 一屏的事件链运行时（注册对装载产物）。
#[derive(Debug, Clone)]
pub struct ScreenRuntime {
    pub index: u8,
    /// 观察者 handler 身份（屏对象 id 模型；注册时引用计数++）。
    pub screen_id: u32,
    /// CControlSet 集挂产物（screen+4 双向控件集链模型）。
    pub control_set: Vec<ControlNode>,
    /// Direct 通道（屏帧自身观察者表；MainMenu/SP/BNMain/Options 直发对）。
    pub direct: Vec<ControlNode>,
}

impl ScreenRuntime {
    /// 按控件名取节点（Named 通道）。
    pub fn node(&self, name: &str) -> Option<&ControlNode> {
        self.control_set.iter().find(|n| n.name == name)
    }

    fn node_mut(&mut self, name: &str) -> Option<&mut ControlNode> {
        self.control_set.iter_mut().find(|n| n.name == name)
    }
}

// ─────────────────────────
// 动作事件（断言面）
// ─────────────────────────

/// 事件链/偏好动作事件。
#[derive(Debug, Clone, PartialEq)]
pub enum ActionEvent {
    /// 注册对三步链完成（集挂+表注册；携带注册后表计数）。
    Registered {
        screen: u8,
        name: String,
        event: u32,
        table_count: u16,
    },
    /// 查名未命中（装载序短路；与 slot55 NameMiss 同口径）。
    NameMissed { screen: u8, name: String },
    /// 槽7 激活（双侧通知全序；[`evtchain::ActivationCall`] 载体）。
    Activated(evtchain::ActivationCall),
    /// fire 守卫/计数/走查全序（[`evtchain::FireCall`] 载体）。
    Fired(evtchain::FireCall),
    /// 屏槽3 case 分发（载荷=case 号；E-0101 事实③）。
    Dispatched { screen: u8, case: u32 },
    /// SetScreen 切换完成。
    ScreenSwitched { from: Option<u8>, to: u8 },
    /// 延迟切屏写（MainMenu case0/4/0x16/0x1c → FUN_6f2e4470 形）。
    DelayedWrite { screen: u8, value: u32 },
    /// Options 三 tab（case0/1/2 → FUN_6f29cb60(0/1/2) + 音效形状）。
    TabSwitched { tab: u32 },
    /// SinglePlayer 模式选择（case0..4/6 → FUN_6f2e4580(id)；E-0122②）。
    ModeSelected { id: u32 },
    /// 偏好缓存写（FUN_6f025a70 形；OK 写集）。
    PrefWritten { id: u32, value: i32 },
    /// 偏好应用分发（FUN_6f023310 逐 id 形状；E-0127 产品面直译）。
    PrefApplied { id: u32, returned: bool },
    /// Cancel 比较读+条件重读（FUN_6f023ed0/6f023240 形；回滚集）。
    RollbackRead {
        id: u32,
        stored: i32,
        reapplied: bool,
    },
    /// UI 刷新形状（FUN_6f0e3290；Cancel 尾）。
    UiRefreshed,
    /// 音频调用形状（E-0120②：OK→FUN_6f29b6b0(2)+FUN_6f3225f0；tab 音效）。
    AudioCall { va: u32, arg: i32 },
    /// 退场形状（MainMenu case0xc/0xd → FUN_6f057820；终结语义沿留）。
    ExitRequested { va: u32 },
    /// SUSPEND 旗标（case0x01 BN 初始化等置位）。
    SuspendSet,
    /// 语义登记（cases 语义表只读消费——执行面未列/沿留的 case）。
    Recorded {
        screen: u8,
        case: u32,
        handler_va: u32,
        note: &'static str,
    },
}

/// 注册失败原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegError {
    /// 屏枚举不在注册表。
    UnknownScreen(u8),
    /// 屏运行时已装载（重复装载拒绝；去重重注册=表内 DedupUpdated 形）。
    AlreadyLoaded(u8),
}

// ─────────────────────────
// 事件运行时
// ─────────────────────────

/// 事件链运行时（headless 全链：注册→fire→观察者→槽3→动作→偏好）。
#[derive(Debug)]
pub struct EventRuntime {
    /// 屏幕管理器（刀③；arena/切屏/延迟字段宿主）。
    pub mgr: GlueMgr,
    /// 观察者节点池（全局池单例模型）。
    pub pool: observer::NodePool,
    /// handler 引用计数面（屏对象注册 ++）。
    pub handlers: observer::Handlers,
    /// 全局活动控件（DAT_6fbb9d90；槽7）。
    pub active: evtchain::ActiveControlGlobal,
    /// 偏好运行时缓存（E-0032/E-0036 产品面）。
    pub prefs: RuntimePreferences,
    /// 引擎查询替身（E-0127 形状级输入；菜单面 gameplay 对象缺席）。
    pub probe: EngineProbe,
    /// 屏运行时（24 槽）。
    pub screens: [Option<ScreenRuntime>; 24],
    /// Options 控件态（OK 写回源：复选位/滑值/三态 id→值；装配面由调用方给）。
    pub ok_values: BTreeMap<u32, i32>,
    pub log: Vec<ActionEvent>,
}

impl Default for EventRuntime {
    fn default() -> Self {
        Self::new()
    }
}

impl EventRuntime {
    pub fn new() -> Self {
        EventRuntime {
            mgr: GlueMgr::new(),
            pool: observer::NodePool::default(),
            handlers: observer::Handlers::default(),
            active: evtchain::ActiveControlGlobal::default(),
            prefs: RuntimePreferences::new(),
            probe: EngineProbe {
                texcolordepth_32bit: false,
                gameplay_object_present: false,
            },
            screens: Default::default(),
            ok_values: BTreeMap::new(),
            log: Vec::new(),
        }
    }

    /// 注册对装载（E-0101 事实①三步链 × [`events`] 静态表；`screen_frame`
    /// 为刀③已构建屏帧——Direct 通道挂其自身表）。
    pub fn register_screen(&mut self, index: u8, screen_frame: FrameId) -> Result<(), RegError> {
        let Some(row) = events::screen_events(index as usize) else {
            return Err(RegError::UnknownScreen(index));
        };
        if self.screens[index as usize].is_some() {
            return Err(RegError::AlreadyLoaded(index));
        }
        let screen_id = index as u32;
        let mut rt = ScreenRuntime {
            index,
            screen_id,
            control_set: Vec::new(),
            direct: Vec::new(),
        };
        // E-0102 核心断言前置：注册事件 ⊆ 槽3 case 集（不满足拒载）。
        assert!(
            matches!(
                events::registered_subset_of_cases(index as usize),
                events::SubsetCheck::Subset | events::SubsetCheck::NoCaseTable
            ),
            "注册⊆case 违例（E-0102 探针核心断言）"
        );
        for reg in row.registrations {
            match reg.form {
                RegForm::Named => self.register_named(&mut rt, screen_frame, reg),
                RegForm::Direct => self.register_direct(&mut rt, screen_frame, reg),
                RegForm::Loop { base, bound } => {
                    // Loop 展开（ScoreScreen 族；机制同 Named 通道——屏未在首批
                    // 构建面，注册面先以直接表注册承载）。
                    for i in 0..bound {
                        let r = EventRegistration {
                            name: "",
                            event: base + i,
                            channel: reg.channel,
                            form: RegForm::Direct,
                        };
                        self.register_direct(&mut rt, screen_frame, &r);
                    }
                }
            }
        }
        self.screens[index as usize] = Some(rt);
        Ok(())
    }

    fn register_named(
        &mut self,
        rt: &mut ScreenRuntime,
        _screen_frame: FrameId,
        reg: &EventRegistration,
    ) {
        let screen_id = rt.screen_id;
        let Some(frame) = self.mgr.arena.find_child(reg.name) else {
            self.log.push(ActionEvent::NameMissed {
                screen: rt.index,
                name: reg.name.to_string(),
            });
            return;
        };
        // 三步②：CControlSet 集挂（控件 +4 计数++、node[3]=+0xb0&3 门；
        // 0x14B 节点挂 screen+4 链——模型以 control_set 承载）。
        let gate = self.mgr.arena.body(frame).flags_c & evtchain::targets::CONTROL_VISIBLE_MASK;
        self.mgr.arena.ref_inc(frame);
        let control = self
            .mgr
            .arena
            .body(frame)
            .fdf_kind
            .as_deref()
            .and_then(glue_class_of_kind)
            .and_then(ctrlrt::Control::by_class)
            .map(Control::new);
        let mut control = control;
        if let Some(c) = control.as_mut() {
            c.frame = Some(frame);
        }
        let mut node = ControlNode {
            name: reg.name.to_string(),
            frame,
            control,
            observer: ObserverTable::new(TableInit::DEFAULT),
            gate,
            events: Vec::new(),
        };
        // 三步③：类别键分流（正路径 slot2(键,事件号,屏)——handler=屏；
        // 观察者表写入序内含 handler 引用计数++〔E-0115 写序〕，不另行 inc）。
        let outcome = observer::register_or_replace(
            &mut node.observer,
            &mut self.pool,
            &mut self.handlers,
            reg.channel.key(),
            reg.event,
            Some(screen_id),
        );
        let _ = outcome;
        node.events.push(reg.event);
        let count = node.observer.count;
        self.log.push(ActionEvent::Registered {
            screen: rt.index,
            name: reg.name.to_string(),
            event: reg.event,
            table_count: count,
        });
        rt.control_set.push(node);
    }

    fn register_direct(
        &mut self,
        rt: &mut ScreenRuntime,
        screen_frame: FrameId,
        reg: &EventRegistration,
    ) {
        // Direct：体内直发原语（无控件名查找）——挂屏帧自身观察者表
        //（handler 计数由表写入序承担）。
        let mut node = ControlNode {
            name: String::new(),
            frame: screen_frame,
            control: None,
            observer: ObserverTable::new(TableInit::DEFAULT),
            gate: 0,
            events: Vec::new(),
        };
        observer::register_or_replace(
            &mut node.observer,
            &mut self.pool,
            &mut self.handlers,
            reg.channel.key(),
            reg.event,
            Some(rt.screen_id),
        );
        node.events.push(reg.event);
        rt.direct.push(node);
    }

    /// 控件点击全链（E-0101④/E-0102⑤：激活→fire 守卫/计数→桶走查载荷覆写
    /// →屏槽3 分发→动作）。`name` 为 Named 通道控件名。
    pub fn click_control(&mut self, index: u8, name: &str) {
        // 槽7 激活（this≠全局活动控件：双侧通知三步）。
        let control_id = self
            .screens
            .get(index as usize)
            .and_then(|s| s.as_ref())
            .and_then(|rt| rt.node(name))
            .map(|n| n.frame.0);
        if let Some(id) = control_id {
            for call in evtchain::activate(&mut self.active, id) {
                self.log.push(ActionEvent::Activated(call));
            }
        }
        self.fire_control(index, name);
    }

    /// fire（E-0102⑤：守卫 this+8 门 → this+4 ++ → FUN_6f056340 走查
    /// （载荷覆写 event+8 先于回调）→ 计数 -- → 归零自删）。
    pub fn fire_control(&mut self, index: u8, name: &str) {
        let Some(rt) = self
            .screens
            .get_mut(index as usize)
            .and_then(|s| s.as_mut())
        else {
            return;
        };
        let Some(node) = rt.node_mut(name) else {
            return;
        };
        // 守卫：this+8（观察者真表宿主域）恒在场（注册过）→ 门开。
        let mut state = evtchain::ControlFireState {
            refcount: self.mgr.arena.body(node.frame).refcount,
            has_observer_table: true,
        };
        let mut ev = GlueEvent {
            key: targets::KEY_CONTROL,
            ..GlueEvent::default()
        };
        let calls_before = node.observer.calls.len();
        let mut script: VecDeque<observer::WalkOutcome> = VecDeque::new();
        let calls = evtchain::fire_chain(
            &mut state,
            &mut node.observer,
            &mut self.pool,
            &mut ev,
            &mut script,
        );
        for c in calls {
            self.log.push(ActionEvent::Fired(c));
        }
        // 观察者回调记录（载荷=case 号，回写先于回调——E-0115②）→ 屏槽3 分发
        //（先取载荷集，借还后分发）。
        let payloads: Vec<u32> = node.observer.calls[calls_before..]
            .iter()
            .filter_map(|c| match c {
                observer::Call::HandlerCallback(_, seen) => Some(*seen),
                _ => None,
            })
            .collect();
        // 计数回落回写（fire 守卫 this+4 --，evtchain 模型已改 state）。
        self.mgr.arena.body_mut(node.frame).refcount = state.refcount;
        let mut dispatched = ev.key;
        for seen in payloads {
            dispatched = seen;
            self.dispatch_case(index, seen, 0);
        }
        let _ = dispatched;
    }

    /// 屏槽3 case 分发→动作执行（[`cases`] 语义表只读消费；kind=事件结构
    /// +0x10 门控字段形状——case0x1c 分流输入）。
    pub fn dispatch_case(&mut self, index: u8, case: u32, kind: u32) {
        self.log.push(ActionEvent::Dispatched {
            screen: index,
            case,
        });
        match index {
            0 => self.dispatch_title(case),
            2 => self.dispatch_main_menu(case, kind),
            3 => self.dispatch_options(case, kind),
            4 => self.dispatch_single_player(case),
            screen => {
                let (va, note) = cases_note(screen, case);
                self.log.push(ActionEvent::Recorded {
                    screen,
                    case,
                    handler_va: va,
                    note,
                });
            }
        }
    }

    /// Title 槽3：无 switch，单事件 1→SetScreen（E-0126 事实⑩/E-0063 常量点
    /// 0x6f2d30d1→2）。
    fn dispatch_title(&mut self, case: u32) {
        if case == 1 {
            self.mgr.set_ready();
            if self.mgr.screen(2).is_none() {
                // 屏未构建：切屏要求在场（模型两步承载——构建归集成装配面）。
                self.log.push(ActionEvent::Recorded {
                    screen: 0,
                    case,
                    handler_va: 0x6f2d_30c0,
                    note: "Title case1→SetScreen(2)；屏未在场（装配面）",
                });
                return;
            }
            let from = self.mgr.current;
            if self.mgr.switch_screen(2).is_ok() {
                self.log.push(ActionEvent::ScreenSwitched { from, to: 2 });
            }
            return;
        }
        self.log.push(ActionEvent::Recorded {
            screen: 0,
            case,
            handler_va: 0x6f2d_30c0,
            note: "Title 无 switch（E-0126⑩）",
        });
    }

    /// MainMenu 槽3（E-0114/E-0121 34 case；执行面=切屏族/退场形状，余登记）。
    fn dispatch_main_menu(&mut self, case: u32, kind: u32) {
        match case {
            0x00 => {
                self.log.push(ActionEvent::DelayedWrite {
                    screen: 2,
                    value: 4,
                });
                let _ = self.mgr.request_delayed_main_menu(4);
            }
            0x04 => {
                self.log.push(ActionEvent::DelayedWrite {
                    screen: 2,
                    value: 3,
                });
                let _ = self.mgr.request_delayed_main_menu(3);
            }
            0x16 => {
                // 卸载+全局切屏请求 2+延迟切屏 1（开始游戏装载路；E-0121 A）。
                self.mgr.write_global_request(2);
                self.log.push(ActionEvent::DelayedWrite {
                    screen: 2,
                    value: 1,
                });
                let _ = self.mgr.request_delayed_main_menu(1);
            }
            0x19 => {
                let from = self.mgr.current;
                if self.mgr.consume_delayed_main_menu().is_ok() {
                    let to = self.mgr.current;
                    if let Some(to) = to {
                        self.log.push(ActionEvent::ScreenSwitched { from, to });
                    }
                }
            }
            0x0c | 0x0d => {
                self.log.push(ActionEvent::ExitRequested {
                    va: targets::EXIT_CHAIN,
                });
            }
            0x1c if kind == 1 => {
                self.log.push(ActionEvent::DelayedWrite {
                    screen: 2,
                    value: 8,
                });
                let _ = self.mgr.request_delayed_main_menu(8);
            }
            other => {
                let (va, note) = cases_note(2, other);
                self.log.push(ActionEvent::Recorded {
                    screen: 2,
                    case: other,
                    handler_va: va,
                    note,
                });
            }
        }
    }

    /// OptionsMenu 槽3（E-0120/E-0121 24 case；OK/Cancel 反转定案执行）。
    fn dispatch_options(&mut self, case: u32, kind: u32) {
        match case {
            0x00 | 0x01 | 0x02 => {
                self.log.push(ActionEvent::TabSwitched { tab: case });
                self.log.push(ActionEvent::AudioCall {
                    va: targets::AUDIO_APPLY,
                    arg: 0,
                });
            }
            0x03 => self.options_ok(),
            0x04 => self.options_cancel(),
            0x16 => {
                let from = self.mgr.current;
                if self.mgr.consume_delayed_options().is_ok() {
                    if let Some(to) = self.mgr.current {
                        self.log.push(ActionEvent::ScreenSwitched { from, to });
                    }
                }
            }
            // 设备族复选/滑值/三态（E-0121④ 写集；值源=控件态 ok_values）。
            0x06 | 0x07 | 0x08 | 0x09 | 0x0b | 0x0c | 0x0e => {
                let ids: &[u32] = match case {
                    0x06 => &[0x1a],
                    0x07 => &[0x1b],
                    0x08 => &[0x1c],
                    0x09 => &[0x1d],
                    0x0b => &[0x1e],
                    0x0c => &[5],
                    _ => &[9, 10],
                };
                let _ = kind;
                for &id in ids {
                    if let Some(v) = self.ok_values.get(&id).copied() {
                        self.write_and_apply_pref(id, v);
                    }
                }
            }
            other => {
                let (va, note) = cases_note(3, other);
                self.log.push(ActionEvent::Recorded {
                    screen: 3,
                    case: other,
                    handler_va: va,
                    note,
                });
            }
        }
    }

    /// SinglePlayer 槽3（E-0122：五模式选择族；余登记）。
    fn dispatch_single_player(&mut self, case: u32) {
        match case {
            0x00..=0x04 => {
                let id = match case {
                    0 => 7,
                    1 => 0xe,
                    2 => 0xd,
                    3 => 5,
                    _ => 6,
                };
                self.log.push(ActionEvent::ModeSelected { id });
            }
            0x06 => {
                self.log.push(ActionEvent::AudioCall {
                    va: targets::CLICK_SOUND,
                    arg: 0,
                });
                self.log.push(ActionEvent::ModeSelected { id: 2 });
            }
            other => {
                let (va, note) = cases_note(4, other);
                self.log.push(ActionEvent::Recorded {
                    screen: 4,
                    case: other,
                    handler_va: va,
                    note,
                });
            }
        }
    }

    /// 偏好缓存写+应用分发（FUN_6f025a70 写形 + FUN_6f023310 逐 id 分发形状；
    /// OK 内层逐项应用序=未决⑥沿留，模型显式登记）。
    fn write_and_apply_pref(&mut self, id: u32, value: i32) {
        if self.prefs.write_int(id, value) {
            self.log.push(ActionEvent::PrefWritten { id, value });
        }
        let record = apply_dispatch(&self.probe, id as i32, value);
        self.log.push(ActionEvent::PrefApplied {
            id,
            returned: record.returned,
        });
    }

    /// Options OK（E-0120② 定案：写偏好 FUN_6f29b260+音频应用 FUN_6f29b6b0(2)
    /// +清 SUSPEND+延迟切屏 +0x180=2 MainMenu；E-0121②）。
    pub fn options_ok(&mut self) {
        // 写集 {0x1a,0x1b,0x1c,0x1d,0x1e,5,9,10}（E-0121④）。
        let write_set = cases::OPTIONS_PREF_WRITE_SET;
        let mut wrote = Vec::new();
        for &id in write_set.iter() {
            if let Some(v) = self.ok_values.get(&id).copied() {
                self.write_and_apply_pref(id, v);
                wrote.push(id);
            }
        }
        let _ = wrote;
        self.log.push(ActionEvent::AudioCall {
            va: targets::OPTIONS_OK_AUDIO,
            arg: 2,
        });
        self.log.push(ActionEvent::AudioCall {
            va: targets::AUDIO_APPLY,
            arg: 0,
        });
        self.mgr.suspend = false; // 清 SUSPEND（FUN_6f29b6b0(2) 内）
        let _ = self.mgr.write_options_ok_delayed();
    }

    /// Options Cancel（E-0120②/E-0121④：重读存储偏好+刷新——放弃修改=
    /// 回读存储值；FUN_6f023ed0 比较读+FUN_6f023240 条件重读+FUN_6f0e3290）。
    pub fn options_cancel(&mut self) {
        for &id in cases::OPTIONS_PREF_ROLLBACK_SET.iter() {
            let stored = self.prefs.read_int(id); // FUN_6f023ed0 形
                                                  // 条件重读：控件态与存储不同才重读（9/10 挂偏好 8 比较支=E-0121④）。
            let differs = self.ok_values.get(&id).map(|v| *v != stored);
            let reapplied = differs.unwrap_or(false);
            if reapplied {
                let record = apply_dispatch(&self.probe, id as i32, stored);
                self.log.push(ActionEvent::PrefApplied {
                    id,
                    returned: record.returned,
                });
            }
            self.log.push(ActionEvent::RollbackRead {
                id,
                stored,
                reapplied,
            });
        }
        self.log.push(ActionEvent::UiRefreshed);
    }
}

/// FDF 类型 → 控件契约类名路由（E-0108⑤：GLUE* 派生表兜底；ToolTip/SGF/
/// CScreenFrame 无派生表行=Callers 路，不在按钮装配通道）。
fn glue_class_of_kind(kind: &str) -> Option<&'static str> {
    controls_class(kind)
}

fn controls_class(kind: &str) -> Option<&'static str> {
    match kind {
        "GLUEBUTTON" => Some("CGlueButtonWar3"),
        "GLUETEXTBUTTON" => Some("CGlueTextButtonWar3"),
        "GLUECHECKBOX" => Some("CGlueCheckBoxWar3"),
        "GLUEPOPUPMENU" => Some("CGluePopupMenuWar3"),
        "GLUEEDITBOX" => Some("CGlueEditBoxWar3"),
        _ => None,
    }
}

/// cases 语义表登记（执行面外的 case：handler VA + 语义注记原样）。
fn cases_note(screen: u8, case: u32) -> (u32, &'static str) {
    match screen {
        2 => cases::main_menu_case(case)
            .map(|c| (c.handler_va, c.summary))
            .unwrap_or((0, "case 语义表外")),
        3 => cases::options_menu_case(case)
            .map(|c| (c.handler_va, c.summary))
            .unwrap_or((0, "case 语义表外")),
        4 => cases::single_player_case(case)
            .map(|c| (c.handler_va, c.summary))
            .unwrap_or((0, "case 语义表外")),
        _ => (0, "屏级语义表未覆盖（沿留）"),
    }
}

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
    /// ESC 槽21 路由（E-0167 ⑥；executed=执行面已落，否则仅登记）。
    EscRouted {
        screen: u8,
        handler_va: u32,
        executed: bool,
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
    /// →槽21 路由。Options=Cancel 同体（cases::OPTIONS_SLOT21_CANCEL_HANDLER
    /// +点击音 FUN_6f33b500，E-0121 B 尾）；MainMenu 四路共享动作
    /// （cases::MainMenuSlot21Route，E-0121 ③——路由输入=realm 态/栈尾值
    /// 宿主读数由调用方给，Exit 路=case 0xc 同函数→退场形状执行面）。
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
                    executed: true,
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
                        executed,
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
                        executed: false,
                    });
                    self.log.push(ActionEvent::Recorded {
                        screen: 2,
                        case: 0,
                        handler_va: va,
                        note: "MainMenu 槽21 多路分流输入未给（realm 态/栈尾值=宿主态，沿留⑤）",
                    });
                }
            },
            screen => {
                out.push(KbdNavEvent::EscRouted {
                    screen,
                    handler_va: 0,
                    executed: false,
                });
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fdf::cframe::DefNode;

    fn boot_menu_chain() -> EventRuntime {
        let mut rt = EventRuntime::new();
        rt.mgr.set_ready();
        rt
    }

    fn mm_defs() -> DefNode {
        let frame = |name: &str, kind: &str| DefNode {
            fdf_kind: Some(kind.to_string()),
            name: Some(name.to_string()),
            children: vec![],
        };
        DefNode {
            fdf_kind: None,
            name: None,
            children: [
                ("SinglePlayerButton", "GLUETEXTBUTTON"),
                ("BattleNetButton", "GLUETEXTBUTTON"),
                ("OptionsButton", "GLUETEXTBUTTON"),
            ]
            .iter()
            .map(|(n, k)| frame(n, k))
            .collect(),
        }
    }

    fn options_defs() -> DefNode {
        let frame = |name: &str, kind: &str| DefNode {
            fdf_kind: Some(kind.to_string()),
            name: Some(name.to_string()),
            children: vec![],
        };
        DefNode {
            fdf_kind: None,
            name: None,
            children: [
                ("GameplayButton", "GLUETEXTBUTTON"),
                ("VideoButton", "GLUETEXTBUTTON"),
                ("SoundButton", "GLUETEXTBUTTON"),
                ("OKButton", "GLUETEXTBUTTON"),
                ("CancelButton", "GLUETEXTBUTTON"),
            ]
            .iter()
            .map(|(n, k)| frame(n, k))
            .collect(),
        }
    }

    /// 注册对装载（E-0101 三步链）：Named 8+Direct 1 → control_set 3 节点
    /// （合成树只含 3 名，其余 NameMiss 如实登记）+ Direct 表 1 载荷。
    #[test]
    fn register_main_menu_three_step_chain() {
        let mut rt = boot_menu_chain();
        let frame = rt.mgr.build_screen(2, Some(&mm_defs())).expect("MM 构建");
        rt.register_screen(2, FrameId(frame as u32)).expect("装载");
        let s = rt.screens[2].as_ref().unwrap();
        // 三步链产物：3 Named 命中（合成树）+5 NameMiss + Direct 1。
        assert_eq!(s.control_set.len(), 3);
        assert_eq!(
            rt.log
                .iter()
                .filter(|e| matches!(e, ActionEvent::NameMissed { .. }))
                .count(),
            5
        );
        assert_eq!(s.direct.len(), 1);
        assert_eq!(s.direct[0].events, vec![2]);
        // 观察者表：桶键=类别键 0x40090064、载荷=事件号（E-0101 事实②）。
        let sp = s.node("SinglePlayerButton").unwrap();
        assert_eq!(sp.events, vec![0]);
        assert_eq!(sp.observer.count, 1);
        assert_eq!(
            sp.observer.buckets[sp.observer.bucket_index(targets::KEY_CONTROL)][0].value,
            0
        );
        assert_eq!(
            sp.observer.buckets[sp.observer.bucket_index(targets::KEY_CONTROL)][0].key,
            targets::KEY_CONTROL
        );
        // 三步②：控件 +4 计数++（集挂）。
        let sp_frame = sp.frame;
        assert_eq!(
            rt.mgr.arena.body(sp_frame).refcount,
            3,
            "树挂1+槽55字段域挂1（MAIN_MENU_TABLE +0x224）+CControlSet集挂1"
        );
        // handler（屏）引用计数：3 Named 命中 + 1 Direct（表写入序内各 ++）。
        assert_eq!(rt.handlers.counts.get(&2), Some(&4));
    }

    /// 点击全链：SinglePlayerButton（事件0）→ 槽7 激活 → fire → 屏槽3 case0
    /// → 延迟写 4 → case0x19 消费 → SetScreen(4)（E-0101④/E-0102⑤/E-0114）。
    #[test]
    fn click_to_screen_switch_full_chain() {
        let mut rt = boot_menu_chain();
        let mm = rt.mgr.build_screen(2, Some(&mm_defs())).unwrap();
        rt.register_screen(2, FrameId(mm)).unwrap();
        let sp_defs = DefNode {
            fdf_kind: None,
            name: None,
            children: (0..1)
                .map(|_| DefNode {
                    fdf_kind: Some("GLUETEXTBUTTON".into()),
                    name: Some("SkirmishButton".into()),
                    children: vec![],
                })
                .collect(),
        };
        let sp = rt.mgr.build_screen(4, Some(&sp_defs)).unwrap();
        rt.register_screen(4, FrameId(sp)).unwrap();
        rt.mgr.set_screen(2, 0).unwrap();
        rt.click_control(2, "SinglePlayerButton");
        // 槽7 激活双侧通知（全局写+激活通知；首激活无旧失活）。
        assert!(rt.log.contains(&ActionEvent::Activated(
            evtchain::ActivationCall::GlobalSwitch {
                control: rt.active.current.unwrap(),
            }
        )));
        // fire 全序（守卫开/计数/走查/计数回落）。
        assert!(rt
            .log
            .iter()
            .any(|e| matches!(e, ActionEvent::Fired(evtchain::FireCall::Gate(true)))));
        assert!(rt
            .log
            .iter()
            .any(|e| matches!(e, ActionEvent::Dispatched { screen: 2, case: 0 })));
        // 延迟写 4 → 消费 → 切屏 4。
        assert_eq!(
            rt.mgr
                .screen(2)
                .unwrap()
                .delayed_value(crate::glue::screenmgr::targets::DELAYED_FIELD_MAIN),
            Some(4)
        );
        rt.dispatch_case(2, 0x19, 0);
        assert_eq!(rt.mgr.current, Some(4));
        assert!(rt.log.contains(&ActionEvent::ScreenSwitched {
            from: Some(2),
            to: 4,
        }));
    }

    /// OptionsButton（事件4）→ case4 → 延迟 3 → Options OK/Cancel 反转闭环
    /// （E-0120②/E-0121④ + E-0127 应用分发）。
    #[test]
    fn options_ok_cancel_inversion() {
        let mut rt = boot_menu_chain();
        let mm = rt.mgr.build_screen(2, Some(&mm_defs())).unwrap();
        rt.register_screen(2, FrameId(mm)).unwrap();
        let opt = rt.mgr.build_screen(3, Some(&options_defs())).unwrap();
        rt.register_screen(3, FrameId(opt)).unwrap();
        rt.mgr.set_screen(2, 0).unwrap();
        // 主菜单 → Options。
        rt.click_control(2, "OptionsButton");
        rt.dispatch_case(2, 0x19, 0);
        assert_eq!(rt.mgr.current, Some(3));
        // OK：写集 8 项（控件态给齐）→ 写+应用分发 → 音频形状 → 清 SUSPEND
        // → +0x180=2 → case0x16 消费 → SetScreen(2)。
        for (id, v) in [
            (0x1a, 1),
            (0x1b, 80),
            (0x1c, 1),
            (0x1d, 70),
            (0x1e, 0),
            (5, 30),
            (9, 1),
            (10, 0),
        ] {
            rt.ok_values.insert(id, v);
        }
        rt.mgr.set_suspend();
        rt.click_control(3, "OKButton");
        assert_eq!(rt.prefs.cached_int(0x1a), Some(1));
        assert_eq!(rt.prefs.cached_int(0x1b), Some(80));
        assert!(rt.log.iter().any(
            |e| matches!(e, ActionEvent::AudioCall { va, .. } if *va == targets::OPTIONS_OK_AUDIO)
        ));
        assert!(!rt.mgr.suspend, "OK 清 SUSPEND");
        assert_eq!(
            rt.mgr
                .screen(3)
                .unwrap()
                .delayed_value(crate::glue::screenmgr::targets::DELAYED_FIELD_OPTIONS),
            Some(2)
        );
        rt.dispatch_case(3, 0x16, 0);
        assert_eq!(rt.mgr.current, Some(2), "OK→MainMenu 切回");
        // Cancel：回滚集 14 项比较读+条件重读（写值≠存储才重读）。
        rt.ok_values.insert(0x1a, 0); // 控件态翻转
        rt.click_control(3, "CancelButton");
        // 存储值 1 ≠ 控件态 0 → 重读应用。
        assert!(rt.log.contains(&ActionEvent::RollbackRead {
            id: 0x1a,
            stored: 1,
            reapplied: true,
        }));
        assert_eq!(
            rt.prefs.cached_int(0x1a),
            Some(1),
            "存储偏好不被 Cancel 改写"
        );
        assert!(rt.log.contains(&ActionEvent::UiRefreshed));
    }

    /// Options 设备族 case6 → 写偏好 0x1a+应用分发（E-0121④/E-0127）。
    #[test]
    fn options_device_family_pref_write() {
        let mut rt = boot_menu_chain();
        let opt = rt.mgr.build_screen(3, Some(&options_defs())).unwrap();
        rt.register_screen(3, FrameId(opt)).unwrap();
        rt.ok_values.insert(0x1a, 1);
        rt.dispatch_case(3, 0x06, 0);
        assert_eq!(rt.prefs.cached_int(0x1a), Some(1));
        assert!(rt
            .log
            .iter()
            .any(|e| matches!(e, ActionEvent::PrefApplied { id: 0x1a, .. })));
    }

    /// Title case1 → SetScreen(2)（E-0126⑩/E-0063 常量点）。
    #[test]
    fn title_case1_switches_to_main_menu() {
        let mut rt = boot_menu_chain();
        let t = rt.mgr.build_screen(0, None).unwrap();
        rt.register_screen(0, FrameId(t)).unwrap();
        let mm = rt.mgr.build_screen(2, Some(&mm_defs())).unwrap();
        rt.register_screen(2, FrameId(mm)).unwrap();
        rt.dispatch_case(0, 1, 0);
        assert_eq!(rt.mgr.current, Some(2));
        assert!(rt
            .log
            .contains(&ActionEvent::ScreenSwitched { from: None, to: 2 }));
    }

    /// 重复装载拒绝 + 未知屏显式错。
    #[test]
    fn registration_errors() {
        let mut rt = boot_menu_chain();
        let mm = rt.mgr.build_screen(2, Some(&mm_defs())).unwrap();
        rt.register_screen(2, FrameId(mm)).unwrap();
        assert_eq!(
            rt.register_screen(2, FrameId(mm)),
            Err(RegError::AlreadyLoaded(2))
        );
        assert_eq!(
            rt.register_screen(30, FrameId(mm)),
            Err(RegError::UnknownScreen(30))
        );
    }

    /// 首批四屏注册⊆case 不变式（E-0102 核心断言产品面复现）。
    #[test]
    fn registered_subset_of_cases_first_batch() {
        for i in [0usize, 2, 3, 4] {
            assert!(
                matches!(
                    events::registered_subset_of_cases(i),
                    events::SubsetCheck::Subset | events::SubsetCheck::NoCaseTable
                ),
                "屏 {i} 注册⊆case"
            );
        }
    }
}
