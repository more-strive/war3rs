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
// ===== 子模块（2026-11-14 规范一致性重构拆出；crate::glue::evtrt::* 经 re-export 路径零变） =====
pub mod kbdnav;

pub use kbdnav::*;

pub mod opttabs;

pub use opttabs::*;

pub mod optsedit;

pub use optsedit::*;

pub mod targets;

pub mod realmselect;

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
    /// 命名帧显隐（CFrame 槽53 显／槽52 隐落 arena `flags_c` 低 2 位；
    /// E-0177 极性——消费面＝[`realmselect`]）。
    FrameVisibility {
        screen: u8,
        frame: String,
        visible: bool,
        site_va: u32,
    },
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
    /// Options 控件编辑（`0x400c0064` 直发族 case→控件态落点；**只改控件
    /// 缓存 `ok_values`，零注册表写**——落盘归 OK 写集，见
    /// [`EventRuntime::options_control_edit`] 与未决②）。
    ControlEdited {
        screen: u8,
        case: u32,
        id: u32,
        value: i32,
    },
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
    /// CEventTimer 布防（E-0270②⑤：FUN_6f7c0480(delay,tag,obj,0)——
    /// `0.0 < delay` 建柄存 +0x14；同 (屏,tag) 重布防=FUN_6f7c0420 拆旧替换。
    /// `site_va`=布防站 handler VA；`armed_duration`=写入 +0x10 的真实秒时长
    /// （0x13 族含显式 `+ 0.2s`）；`deadline`=`now_secs + armed_duration`）。
    TimerArmed {
        screen: u8,
        tag: u32,
        site_va: u32,
        armed_duration: f32,
        deadline: f64,
    },
    /// CEventTimer 媒体缺席停摆臂（E-0270②⑤：`FUN_6f7c0480` 门 `!(0.0 < delay)`——
    /// 先拆同 (屏,tag) 旧柄、不建新柄，不伪造正延迟）。
    TimerMediaAbsent {
        screen: u8,
        tag: u32,
        site_va: u32,
        delay_secs: f32,
    },
    /// 定时器到期回投（E-0170 泵×E-0270⑤：墙钟 `deadline <= now_secs` 时弹出，
    /// 直调 obj 槽3 CKeyEvent{+8=tag}——tag 即 case 号；随后 [`ActionEvent::Dispatched`]）。
    TimerExpired { screen: u8, tag: u32 },
    /// 对话框栈 push（E-0271①：FUN_6f2b3110——`this+0x4c4` 深度++；首入
    /// （旧值 0）清离场旗 bit0〔执行〕+FUN_6f7c0f10/FUN_6f7c0c20(0)/
    /// FUN_6f09dd80〔形状级〕）。
    DialogStackPushed {
        screen: u8,
        depth: u32,
        first_entry: bool,
    },
    /// LAN 会话生成体结果（E-0271①：FUN_6f30e610——固定域写+FUN_6f840080
    /// 门两支；门读数=显式输入 [`EventRuntime::lan_gate`]）。
    LanSessionGen { attached: bool },
    /// 观看最近回放触发链结果（E-0277①：MM case8→FUN_6f2da7f0 门序链——
    /// 回放在场→双门→+0x254 名拷+三槽域初始化→版本门 {0x1b,0x17ab}→
    /// FUN_6f2b2480 Confirm 模态建链；门读数=显式输入
    /// [`EventRuntime::watch_replay_gates`]）。
    WatchReplayRun { built_confirm: bool },
    /// 网络事件投递落屏（E-0271①：FUN_6f2fda50→FUN_6f30ba60 入队→泵→
    /// 屏槽3；同步内联合成=网络泵异步性的模型承载——kind=事件结构 +0x14）。
    NetEventDelivered { screen: u8, case: u32, kind: u32 },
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

/// Campaign 延迟退场路（`FUN_6f2ee7a0` → tag `0x13`）显式叠加于媒体时长的秒偏移
/// （E-0270 事实⑤ / E-0286 增补四：`FUN_6f7c0480((float)(fVar4 + 0.2), 0x13, this, 0)`）。
pub const TIMER_TAG_013_EXTRA_SECS: f32 = 0.2;

/// 一枚已布防的 CEventTimer（E-0270②⑤：FUN_6f7c0480 写域 {+8 obj=回投目标,
/// +0xc param4, +0x10 delay, +0x14 柄, +0x18 tag}；`0.0 < delay` 建柄，到期经
/// E-0170 泵按墙钟 `deadline <= now_secs` 直调 obj 槽3 CKeyEvent{+8=tag}——
/// **tag 即 case 号**）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CaseTimer {
    /// 回投目标屏（+8 obj 的模型位）。
    pub screen: u8,
    /// 到期回投 case 号（+0x18 tag）。
    pub tag: u32,
    /// 写入 +0x10 的真实延迟秒数（层媒体时长；0x13 族含显式 `+ 0.2`）。
    pub armed_duration: f32,
    /// 到期墙钟时刻（秒：`now_secs + f64::from(armed_duration)`）。
    pub deadline: f64,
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
    /// Options Cancel 尾分支宿主读数（E-0121 raw e114b `FUN_6f295c20` 尾：
    /// 档案行索引 `(*(this+0x264)+row)` 与档案表计数 `(*(FUN_6f027ad0()+4))`
    /// 的界内判定 `(-1<row<count)` 通过才走 `FUN_6f29b6b0(2)`——常态 true；
    /// false=界外分支（不写延迟切屏，Cancel 停留本屏））。
    pub options_profile_row_in_range: bool,
    /// Options 三 tab 三段切换序（E-0167①② 消费面；case0/1/2 接线）。
    pub tab_seq: OptionsTabs,
    /// Campaign 返回路 mode 域（`glue+0x3d8`——FUN_6f2ee7a0(-1) 写 −1；
    /// E-0286b×E-0191 拆卸支门：case0x13 到期时 −1⇒拆卸+arm 0x15，否则
    /// 走战役场景装载路。bool 承载=「−1 返回态 vs 其余」两态门）。
    pub campaign_back_armed: bool,
    /// 已布防 CEventTimer 集（E-0270②⑤：FUN_6f7c0480 模型——{obj=屏, tag,
    /// armed_duration, deadline}；`pump_case_timers(now_secs)` 按 `deadline <= now` 到期回投）。
    pub case_timers: Vec<CaseTimer>,
    /// 定时器当前墙钟秒数（供 `dispatch_case` 内触发的布防站取当前时刻；由
    /// [`Self::set_timer_clock`] 与 [`Self::pump_case_timers`] 显式推进）。
    pub timer_clock_secs: f64,
    /// 按 `(screen, tag)` 登记的层媒体秒时长表（由角层序列请求 `SequenceQueue::submit`
    /// 真实返回值喂入；缺席返回 `0.0`——走 `FUN_6f7c0480` 媒体缺席停摆臂）。
    pub timer_media_durations: BTreeMap<(u8, u32), f32>,
    /// LAN 会话生成门读数（E-0271① 未决③：FUN_6f840080 门语义未证——
    /// **显式输入**；menuflow 菜单相位无网络栈→Failed 承载声明）。
    pub lan_gate: crate::glue::lansession::LanGate,
    /// 观看最近回放门读数（E-0277①：回放档在场/双门/版本对=环境事实
    /// **显式输入**；menuflow 菜单相位无回放档挂接→Default 全关承载）。
    pub watch_replay_gates: crate::glue::qrmodal::WatchReplayGates,
    /// LAN 会话生成体域驻留态（E-0271① 最小模型）。
    pub lan_session: crate::glue::lansession::LanSession,
    /// TeamSetup/PlayerSlot 屏族运行时（E-0277②：域+行带+装载序+门读；
    /// 缺省行数 0=行带重建门由装载序供给）。
    pub teamsetup: crate::glue::teamsetup::TeamSetupRt,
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
            options_profile_row_in_range: true,
            tab_seq: OptionsTabs::new(),
            campaign_back_armed: false,
            case_timers: Vec::new(),
            timer_clock_secs: 0.0,
            timer_media_durations: BTreeMap::new(),
            lan_gate: crate::glue::lansession::LanGate::default(),
            lan_session: crate::glue::lansession::LanSession::default(),
            watch_replay_gates: crate::glue::qrmodal::WatchReplayGates::default(),
            teamsetup: crate::glue::teamsetup::TeamSetupRt::default(),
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
            // TeamSetup 槽3（E-0277② FUN_6f296bb0 11 case——
            // [`crate::glue::teamsetup::TeamSetupRt::fire_teamsetup`]；
            // payload=该 case 运行载荷〔+0x10/+0x14 域，双载荷 case 承主载荷〕）。
            19 => {
                if self.teamsetup.fire_teamsetup(case, kind).is_none() {
                    self.log.push(ActionEvent::Recorded {
                        screen: 19,
                        case,
                        handler_va: crate::glue::teamsetup::FN_TEAMSETUP_SLOT3,
                        note: "TeamSetup case 表外（11 case 定谳表之外）",
                    });
                }
            }
            // PlayerSlot 槽3（E-0277② FUN_6f296ae0 6 case；default=屏族转发壳
            // FUN_6f09b470 形状级；zero_selected=case2 +0x8f 门显式输入缺省
            // false 承载）。
            20 => {
                let _ = self.teamsetup.fire_playerslot(case, kind, false);
            }
            // Campaign BackButton 两跳返回链（w37 R3·E-0286b×E-0191×E-0270②）：
            // case0=FUN_6f2ec5e0→FUN_6f2ee7a0(-1)（mode 写 glue+0x3d8 双站+
            // 屏乐淡出〔媒体时长+0.2s〕+arm tag0x13）；tag0x13 到期→
            // FUN_6f2ce650 入口门 +0x3d8==-1 ⇒**拆卸支**（四派生帧隐+首帧
            // sprite 对+arm tag0x15）；tag0x15→FUN_6f2e4170 直切（参数=
            // (教程旗!=0)*2+4——目标公式归 route 域）。非返回路 0x13（战役
            // 场景装载）回落既有路由承载。
            7 if case == 0x00 || case == 0x13 => self.dispatch_campaign_back(case),
            // 扩屏十页（5..15）槽3：**路由执行面归 screenmgr**
            // （[`GlueMgr::route_case`]——E-0123/E-0125/E-0126/E-0118 写点表/
            // 直切族/离场旗/模式写/退场武装；既有分工：evtrt 登记形状、
            // screenmgr 路由）。表外 case → [`ActionEvent::Recorded`] 带真
            // handler VA（不冒充执行）。
            //
            // 2026-11-19 菜单资源管线窗接线：此前该域仅 Recorded，鼠标点击
            // 到 case 后无路由副作用（Cancel/返回不可用）——本臂把既有
            // [`crate::glue::screenmgr::ROUTE_SCREENS`] 路由表接入运行期分发。
            screen if crate::glue::screenmgr::ROUTE_SCREENS.contains(&screen) => {
                match self.mgr.route_case(screen, case) {
                    Ok(()) => println!(
                        "CASE-ROUTED screen={screen} case={case:#x} current={}",
                        self.mgr
                            .current
                            .map(|c| c.to_string())
                            .unwrap_or_else(|| "-".into())
                    ),
                    Err(crate::glue::screenmgr::RouteError::UnknownCase { .. }) => {
                        let (va, note) = cases_note(screen, case);
                        self.log.push(ActionEvent::Recorded {
                            screen,
                            case,
                            handler_va: va,
                            note,
                        });
                    }
                    Err(e) => {
                        println!("CASE-ROUTE-ERROR screen={screen} case={case:#x} detail={e:?}")
                    }
                }
            }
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

    /// Campaign BackButton 两跳返回链（w37 R3：E-0286b callee×E-0191 入口门×
    /// E-0270② timer 回投）。
    ///
    /// - case0（BackButton）：`FUN_6f2ec5e0→FUN_6f2ee7a0(-1)`——mode −1 写
    ///   `glue+0x3d8` 双站（[Self::campaign_back_armed] 承载）+屏乐淡出
    ///   〔`FUN_6f3225f0`〔+0x3e0/+0x3e4〕×2——媒体时长域〕+arm tag 0x13
    ///   （媒体时长+0.2s；不建模墙钟=pump 步显式承载）。
    /// - case0x13（tag 到期）：`FUN_6f2ce650` 入口门 `+0x3d8`——**−1⇒拆卸支**
    ///   （FUN_6f2e9790+FUN_6f2e9640+四派生帧 vt+0xd0 隐+首帧 sprite 对+
    ///   arm tag 0x15+FUN_6f186d40(1)——形状级登记）；非 −1（战役场景装载
    ///   Mission%d/OpenCinematic 支）=回落既有路由承载（不冒充装载）。
    /// - tag0x15 到期→case0x15=FUN_6f2e4170 直切（目标公式
    ///   `(教程旗!=0)*2+4`——route 域 [`crate::glue::screenmgr::GlueMgr::
    ///   route_case`] 消费）。
    fn dispatch_campaign_back(&mut self, case: u32) {
        match case {
            0x00 => {
                self.campaign_back_armed = true;
                let media_dur = self.timer_media_duration(7, 0x13);
                self.arm_case_timer_013(
                    7,
                    cases::skirmish::campaign_back::CALLEE,
                    media_dur,
                    self.timer_clock_secs,
                );
                self.log.push(ActionEvent::Recorded {
                    screen: 7,
                    case,
                    handler_va: 0,
                    note: "BackButton→FUN_6f2ee7a0(-1)：mode 写 glue+0x3d8 双站+屏乐淡出〔媒体时长+0.2s〕+arm tag0x13（e0286b）",
                });
            }
            0x13 if self.campaign_back_armed => {
                // 拆卸支（E-0191 入口门 −1 分支）——清 mode 域+arm 0x15。
                self.campaign_back_armed = false;
                let media_dur = self.timer_media_duration(7, 0x15);
                self.arm_case_timer(
                    7,
                    0x15,
                    cases::skirmish::campaign_back::MISSION_GATE,
                    media_dur,
                    self.timer_clock_secs,
                );
                self.log.push(ActionEvent::Recorded {
                    screen: 7,
                    case,
                    handler_va: cases::skirmish::campaign_back::MISSION_GATE,
                    note: "拆卸支（+0x3d8==-1）：四派生帧隐+首帧 sprite 对+arm tag0x15（E-0191）",
                });
            }
            0x13 => {
                // 非返回路：战役场景装载（Mission%d/OpenCinematic）——回落路由。
                self.route_extended_case(7, case);
            }
            _ => unreachable!("守卫臂只放行 0x00/0x13"),
        }
    }

    /// 扩屏路由回落（ROUTE_SCREENS 域同体——[Self::dispatch_case] 主臂逻辑
    /// 复用；w37 R3 抽出供 case0x13 非返回支复用）。
    fn route_extended_case(&mut self, screen: u8, case: u32) {
        match self.mgr.route_case(screen, case) {
            Ok(()) => println!(
                "CASE-ROUTED screen={screen} case={case:#x} current={}",
                self.mgr
                    .current
                    .map(|c| c.to_string())
                    .unwrap_or_else(|| "-".into())
            ),
            Err(crate::glue::screenmgr::RouteError::UnknownCase { .. }) => {
                let (va, note) = cases_note(screen, case);
                self.log.push(ActionEvent::Recorded {
                    screen,
                    case,
                    handler_va: va,
                    note,
                });
            }
            Err(e) => println!("CASE-ROUTE-ERROR screen={screen} case={case:#x} detail={e:?}"),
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
            // BN 连接初始化（E-0121 raw 摘要 A 节 case1 行【定】：FUN_6f2c8120 =
            // vt+0x148 查询 + BNET_CONNECT_INIT 串 + 网关格式化 + 注册链
            // FUN_6f30eda0/6f30e610 + **SUSPEND|=1** + FUN_6f09c700——后续
            // case 0x1b/0x1f 状态机驱动）。已证执行面=SUSPEND 置位
            // （[`ActionEvent::SuspendSet`] 档注「case0x01 BN 初始化等置位」）；
            // 串/注册链/FUN_6f09c700 形状级沿留（Recorded 登记）。
            0x01 => {
                self.mgr.set_suspend();
                self.log.push(ActionEvent::SuspendSet);
                self.log.push(ActionEvent::Recorded {
                    screen: 2,
                    case,
                    handler_va: 0x6f2c_8120,
                    note: "BN 连接初始化：SUSPEND|=1 已执行；串/格式化/注册链形状级沿留（E-0121 A 节 case1）",
                });
            }
            0x04 => {
                self.log.push(ActionEvent::DelayedWrite {
                    screen: 2,
                    value: 3,
                });
                let _ = self.mgr.request_delayed_main_menu(3);
            }
            // LAN 面板事件通道（E-0271① 三段体终态——E-0114 未决③ 闭）：
            // ① FUN_6f2b3110 对话框栈 push（+0x4c4 深度++；首入清离场旗
            //    bit0〔执行〕+FUN_6f7c0f10/FUN_6f7c0c20(0)/FUN_6f09dd80
            //    〔形状级〕）；
            // ② FUN_6f30eda0(this,0) 观察者注册 thin（通用，形状级）；
            // ③ FUN_6f30e610 LAN 会话生成体（[`crate::glue::lansession`]
            //    最小模型）：FUN_6f840080 门语义未证（E-0271 未决③）——
            //    outcome=显式输入 [`EventRuntime::lan_gate`]；失败支
            //    FUN_6f2fda50(1,{5},1) 投递→网络泵→MM case0x15 kind=5
            //    （同步内联合成=泵异步性承载注记；成功支=挂接+下载回调对，
            //    后继事件族由网络域投递——逐消息映射=P3 Pending）。
            0x03 => {
                let (depth, first_entry) = self.mgr.push_main_menu_dialog_stack();
                self.log.push(ActionEvent::DialogStackPushed {
                    screen: 2,
                    depth,
                    first_entry,
                });
                if first_entry {
                    self.log.push(ActionEvent::Recorded {
                        screen: 2,
                        case,
                        handler_va: crate::glue::lansession::FN_MM_LAN_CASE3,
                        note: "首入清离场旗 bit0（已执行）+FUN_6f7c0f10/FUN_6f7c0c20(0)/FUN_6f09dd80+注册 thin FUN_6f30eda0(0)（形状级）",
                    });
                }
                let outcome = self.lan_session.generate(self.lan_gate);
                let attached = matches!(
                    outcome,
                    crate::glue::lansession::SessionGenOutcome::Attached { .. }
                );
                self.log.push(ActionEvent::LanSessionGen { attached });
                if let crate::glue::lansession::SessionGenOutcome::FailedDelivered(d) = outcome {
                    self.log.push(ActionEvent::NetEventDelivered {
                        screen: 2,
                        case: d.target_case,
                        kind: d.payload[0],
                    });
                    self.dispatch_case(2, d.target_case, d.payload[0]);
                }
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
            // 关闭一个对话框（E-0121 A 节 case0x1a：`+0x4c4--`——
            // [`GlueMgr::push_main_menu_dialog_stack`] 的对偶；case0xf 落穿
            // 入此）。
            0x1a => {
                self.mgr.pop_main_menu_dialog_stack();
                let (va, note) = cases_note(2, 0x1a);
                self.log.push(ActionEvent::Recorded {
                    screen: 2,
                    case: 0x1a,
                    handler_va: va,
                    note,
                });
            }
            0x0c | 0x0d => {
                self.log.push(ActionEvent::ExitRequested {
                    va: targets::EXIT_CHAIN,
                });
            }
            // kind 分流（E-0114/E-0121 case0x15 行 + E-0271① 后继链：
            // 注销×2〔形状级〕+`kind==1`→注册支；`0/5/其他`→取串 0x100+
            // FUN_6f29e8f0 回退——**kind=event+0x14 域**，LAN 失败投递 {5}
            // 落此）。弹窗请求=[`GlueMgr::request_popup`]（popupface 站点
            // buffer 0x100）；显示链沿留（DISPLAY_UI_RESIDUALS）。
            0x15 => {
                if kind == 1 {
                    self.log.push(ActionEvent::Recorded {
                        screen: 2,
                        case,
                        handler_va: 0x6f2d_3c80,
                        note: "kind==1 注册支（形状级；E-0121 A 节）",
                    });
                } else {
                    let _ = self.mgr.request_popup(2, Some(0x15));
                    self.log.push(ActionEvent::Recorded {
                        screen: 2,
                        case,
                        handler_va: 0x6f2d_3c80,
                        note: "kind 0/5/其他：取串 0x100+FUN_6f29e8f0 回退（popupface 站点在案）",
                    });
                }
            }
            0x1c if kind == 1 => {
                self.log.push(ActionEvent::DelayedWrite {
                    screen: 2,
                    value: 8,
                });
                let _ = self.mgr.request_delayed_main_menu(8);
            }
            // RealmSelect 子面显隐（E-0114 case 0xe/0xf 内联块＋E-0166 槽55 初始
            // 隐——[`crate::glue::evtrt::realmselect`]）：0xe＝`[EDI+0x220]` 槽53
            // 显示＋音频描述符 tag 0x1a；0xf＝对话框栈容器 resize
            // （`FUN_6f2e5ae0(+0x4b4−1)`，形状级）＋槽52 隐藏＋`+0x4ac==0` 落穿
            // case 0x1a（沿留）。
            0x0e | 0x0f => {
                let visible = case == 0x0e;
                match self.realm_select_visibility(case) {
                    Ok(Some(_)) => {}
                    Ok(None) => unreachable!("0x0e/0x0f 恒有可见性"),
                    Err(_) => {
                        self.log.push(ActionEvent::Recorded {
                            screen: 2,
                            case,
                            handler_va: if visible {
                                realmselect::realm_va::SHOW_CALL_SITE
                            } else {
                                realmselect::realm_va::HIDE_CALL_SITE
                            },
                            note: "RealmSelect 帧缺席（结构化拒绝；槽53/槽52 调用未执行）",
                        });
                        return;
                    }
                }
                if visible {
                    self.log.push(ActionEvent::AudioCall {
                        va: realmselect::realm_va::ENTER_DESC_VA,
                        arg: 0x1a,
                    });
                } else {
                    self.log.push(ActionEvent::Recorded {
                        screen: 2,
                        case,
                        handler_va: 0x6f2e_5ae0,
                        note: "对话框栈容器 resize(+0x4b4−1)＋+0x4ac==0 落穿 case 0x1a（形状级沿留；槽52 隐藏已执行）",
                    });
                }
            }
            // 观看最近回放（E-0277① 定谳：FUN_6f2da7f0 门序链——
            // Ordinal_503 "Replay\LastReplay.w3g"→FUN_6f30eab0 门→双门→
            // +0x254 名拷+三槽域初始化（+0x358/+0x35c/+0x360=1）→版本门
            // {0x1b,0x17ab}→FUN_6f2b2480 Confirm 模态建链；QR/Confirm=
            // **模态创建族非 SetScreen 描述符路径**，17..23 对话框族不经
            // SetScreen 入场（0x11 哨兵命名空间与屏枚举零冲突））。
            // 门读数=显式输入 [`EventRuntime::watch_replay_gates`]。
            0x08 => {
                let (outcome, _steps) =
                    crate::glue::qrmodal::watch_last_replay(&self.watch_replay_gates);
                let built = matches!(
                    outcome,
                    crate::glue::qrmodal::WatchReplayOutcome::ConfirmChainBuilt
                );
                self.log.push(ActionEvent::WatchReplayRun {
                    built_confirm: built,
                });
                self.log.push(ActionEvent::Recorded {
                    screen: 2,
                    case,
                    handler_va: crate::glue::qrmodal::FN_WATCH_LAST_REPLAY,
                    note: "观看最近回放：门序链已建模（qrmodal）；Confirm 建链=门读显式输入",
                });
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
                // E-0167①② 三段切换序（前缀 OKButton 显示→淡出→0xf/0x12/0x11）。
                self.tab_seq.select(case as u8);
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
            // 直发族复选/滑值（E-0121④ 写集；值源=控件态 ok_values）。
            //
            // case 体直证（raw e116a，w37 判读收口=未决②裁决）：
            // `FUN_6f023310(id, 控件读数)`——**编辑即运行期应用**，零注册表
            // 写/零落盘（落盘归 OK 写集；通道入口显式写值/鼠标入口
            // [`EventRuntime::options_control_click`] 已翻转）。
            0x06 | 0x07 | 0x08 | 0x09 | 0x0b | 0x0c => {
                let id = match case {
                    0x06 => 0x1a,
                    0x07 => 0x1b,
                    0x08 => 0x1c,
                    0x09 => 0x1d,
                    0x0b => 0x1e,
                    _ => 5,
                };
                let _ = kind;
                if let Some(v) = self.ok_values.get(&id).copied() {
                    self.apply_pref_only(id, v);
                }
            }
            // case0x0e=TextureQualityMenu 档位派生（FUN_6f298fe0 体级，w37
            // 判读收口=未决④销案）：档位（=偏好 8 控件态）→{9 miplevel,
            // 10 texcolordepth} 派生应用；档外 no-op（handler 返 1 形）。
            0x0e => {
                let (_, src, id_a, id_b) = optsedit::OPTIONS_EDIT_DERIVE;
                if let Some(sel) = self.ok_values.get(&src).copied() {
                    if let Some((va, vb)) = optsedit::texquality_derive(sel) {
                        self.apply_pref_only(id_a, va);
                        self.apply_pref_only(id_b, vb);
                    }
                }
            }
            // tab 三段切换序的 CEventTimer 相位回投（E-0167 事实②：相位即
            // slot3 case——淡出 tag0xf 到期→case 0xf 隐旧+布防 0x12→
            // case 0x12 thunk id2+布防 0x11→case 0x11 显新+入场 tag0x10；
            // E-0170① 到期 thunk→obj 槽3 &CKeyEvent{+8=tag} 定案：**tag 即
            // case 号**）。消费面=[`OptionsTabs::timer`] 既有相位机。
            0x0f | 0x11 | 0x12 => {
                self.tab_seq.timer(case);
            }
            // SUSPEND|=1（E-0121 raw 摘要 A/B 节【定】：case 0x10/0x14 共体
            // inline「SUSPEND|=1; return 1」——FALLTHROUGH_OPTIONS_MENU
            // (0x10→0x11) 表记录分发结构；0x11 相位续跑按「return 1」口径
            // 不自动执行，沿留注记）。
            0x10 | 0x14 => {
                self.mgr.set_suspend();
                self.log.push(ActionEvent::SuspendSet);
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

    /// SinglePlayer 槽3（E-0122：五模式选择族+0x1a 退场路；余登记）。
    ///
    /// 导航路由面（本刀收口）：五模式钮/Cancel → [`ActionEvent::ModeSelected`]
    /// + **模式字段写** `this+0x2c0=id`（[`GlueMgr::request_mode_select`]，
    /// FUN_6f2e4580 体级定案）；case 0x1a → 离场旗标 `|=1` +
    /// `SetScreen([esi+0x2c0])`（[`GlueMgr::consume_delayed_single_player`]，
    /// E-0063 CALLERS host 0x6f2d2a80 行）——模式 id 即目标屏枚举（E-0122
    /// 未决① 机械闭合，见 [`GlueMgr::request_mode_select`] 档注）。
    /// **case 0x1a 触发源定谳（E-0270③，E-0122⑤ 闭）**：case0x15/0x16 过渡
    /// 布防体 arm CEventTimer tag 0x1a，到期经 E-0170 泵回投槽3（tag 即
    /// case 号）——本面 0x14/0x15/0x16 布防臂 + [`EventRuntime::pump_case_timers`]
    /// 泵承载；入场布防=[`EventRuntime::arm_single_player_entry`]（分发时序
    /// 未证①注记）。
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
                self.log.push(ActionEvent::DelayedWrite {
                    screen: 4,
                    value: id,
                });
                let _ = self.mgr.request_mode_select(id);
            }
            0x06 => {
                self.log.push(ActionEvent::AudioCall {
                    va: targets::CLICK_SOUND,
                    arg: 0,
                });
                self.log.push(ActionEvent::ModeSelected { id: 2 });
                self.log.push(ActionEvent::DelayedWrite {
                    screen: 4,
                    value: 2,
                });
                let _ = self.mgr.request_mode_select(2);
            }
            // 过渡/退场布防体（E-0270 事实③勘正 E-0122⑤ 触发源定谳：case0x15
            // （FUN_6f2c8e30）隐藏 +0x2b8 后 arm tag 0x1a；case0x16
            // （FUN_6f2c8d60）隐藏 +0x2b8/+0x290 双对象后同式布防 0x1a；
            // case0x14（FUN_6f2d94a0）退场侧 arm tag 0x1b。隐藏对象步骤=
            // 子面板视觉面（形状级 Recorded）；**布防=可执行**（tag 0x1a 到期
            // →case0x1a→SetScreen([+0x2c0])——五模式屏切换的触发机构）。
            0x14 => {
                self.log.push(ActionEvent::Recorded {
                    screen: 4,
                    case,
                    handler_va: cases::SP_ARM_014_HANDLER,
                    note: "退场侧：隐藏 this+0x290（形状级）；布防 tag 0x1b（E-0270③）",
                });
                let dur = self.timer_media_duration(4, 0x1b);
                self.arm_case_timer(
                    4,
                    0x1b,
                    cases::SP_ARM_014_HANDLER,
                    dur,
                    self.timer_clock_secs,
                );
            }
            0x15 => {
                self.log.push(ActionEvent::Recorded {
                    screen: 4,
                    case,
                    handler_va: cases::SP_ARM_015_HANDLER,
                    note: "过渡布防体：隐藏 this+0x2b8（形状级）；FUN_6f2e9660(2,0,0,0) 查时长（E-0270③）",
                });
                let dur = self.timer_media_duration(4, cases::SP_EXIT_CASE);
                self.arm_case_timer(
                    4,
                    cases::SP_EXIT_CASE,
                    cases::SP_ARM_015_HANDLER,
                    dur,
                    self.timer_clock_secs,
                );
            }
            0x16 => {
                self.log.push(ActionEvent::Recorded {
                    screen: 4,
                    case,
                    handler_va: cases::SP_ARM_016_HANDLER,
                    note:
                        "过渡布防体：隐藏 +0x2b8/+0x290 双对象（形状级）；同式布防 0x1a（E-0270③）",
                });
                let dur = self.timer_media_duration(4, cases::SP_EXIT_CASE);
                self.arm_case_timer(
                    4,
                    cases::SP_EXIT_CASE,
                    cases::SP_ARM_016_HANDLER,
                    dur,
                    self.timer_clock_secs,
                );
            }
            cases::SP_EXIT_CASE => {
                let from = self.mgr.current;
                match self.mgr.consume_delayed_single_player() {
                    Ok(()) => {
                        if let Some(to) = self.mgr.current {
                            self.log.push(ActionEvent::ScreenSwitched { from, to });
                        }
                    }
                    Err(crate::glue::screenmgr::BuildError::FieldUnset { field, .. }) => {
                        // 模式字段未写：构造初值未证（不猜 SetScreen(0) 形）。
                        self.log.push(ActionEvent::Recorded {
                            screen: 4,
                            case,
                            handler_va: cases::FN_SETSCREEN,
                            note: "SP case0x1a：模式字段 +0x2c0 未写（构造初值未证，结构化跳过）",
                        });
                        let _ = field;
                    }
                    Err(crate::glue::screenmgr::BuildError::UnimplementedScreen(i)) => {
                        // 目标屏（或本屏）未构建——支持域门结构化透传。
                        self.log.push(ActionEvent::Recorded {
                            screen: 4,
                            case,
                            handler_va: cases::FN_SETSCREEN,
                            note: "SP case0x1a：SetScreen 目标屏未构建/未扩（装配面门）",
                        });
                        let _ = i;
                    }
                    Err(other) => {
                        let _ = other;
                        unreachable!(
                            "consume_delayed_single_player 只出 FieldUnset/UnimplementedScreen"
                        );
                    }
                }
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

    /// 显式推进/同步定时器墙钟时刻（秒）。
    pub fn set_timer_clock(&mut self, now_secs: f64) {
        self.timer_clock_secs = now_secs;
    }

    /// 登记 `(screen, tag)` 的层媒体时长（秒，源自 `SequenceQueue::submit` 真实返回）。
    pub fn set_timer_media_duration(&mut self, screen: u8, tag: u32, duration_secs: f32) {
        self.timer_media_durations
            .insert((screen, tag), duration_secs);
    }

    /// 读取 `(screen, tag)` 已登记的层媒体时长（缺席返回 `0.0`——如实落媒体缺席停摆臂）。
    pub fn timer_media_duration(&self, screen: u8, tag: u32) -> f32 {
        self.timer_media_durations
            .get(&(screen, tag))
            .copied()
            .unwrap_or(0.0)
    }

    /// CEventTimer 布防原语（E-0270②⑤：`FUN_6f7c0480(delay, tag, obj, 0)`——
    /// 先经 `FUN_6f7c0420` 拆同 `(screen, tag)` 旧柄；`0.0 < delay` 时建柄写
    /// `+0x10 = delay`、`deadline = now_secs + f64::from(delay)` 并返回 `true`；
    /// `delay <= 0.0`（含 `0.0` 媒体缺席、负值、`NaN`）时仅拆旧柄、不建新柄，记
    /// [`ActionEvent::TimerMediaAbsent`] 并返回 `false`）。
    pub fn arm_case_timer(
        &mut self,
        screen: u8,
        tag: u32,
        site_va: u32,
        delay_secs: f32,
        now_secs: f64,
    ) -> bool {
        // FUN_6f7c0420：无论新 delay 是否为正，先拆同 (screen, tag) 旧柄。
        self.case_timers
            .retain(|t| !(t.screen == screen && t.tag == tag));
        if delay_secs > 0.0 {
            let deadline = now_secs + f64::from(delay_secs);
            self.case_timers.push(CaseTimer {
                screen,
                tag,
                armed_duration: delay_secs,
                deadline,
            });
            self.log.push(ActionEvent::TimerArmed {
                screen,
                tag,
                site_va,
                armed_duration: delay_secs,
                deadline,
            });
            true
        } else {
            self.log.push(ActionEvent::TimerMediaAbsent {
                screen,
                tag,
                site_va,
                delay_secs,
            });
            false
        }
    }

    /// `0x13` 族布防站（E-0270 事实⑤ / E-0286 增补四 `FUN_6f2ee7a0` 延迟路）：
    /// 显式计算 `delay = media_duration_secs + TIMER_TAG_013_EXTRA_SECS`（`+ 0.2s`）后
    /// 转调 [`Self::arm_case_timer`]。
    pub fn arm_case_timer_013(
        &mut self,
        screen: u8,
        site_va: u32,
        media_duration_secs: f32,
        now_secs: f64,
    ) -> bool {
        let delay_secs = media_duration_secs + TIMER_TAG_013_EXTRA_SECS;
        self.arm_case_timer(screen, 0x13, site_va, delay_secs, now_secs)
    }

    /// 墙钟定时器泵（E-0170×E-0270⑤：主泵 `FUN_6f0603b0` 仅弹出并派发
    /// `deadline <= now_secs` 的条目，未到期保留；多条到期按 `deadline` 升序稳定派发，
    /// 回调内新布防以 `now_secs` 计算 `deadline` 且不抢跑本泵）。返回本泵派发数。
    pub fn pump_case_timers(&mut self, now_secs: f64) -> usize {
        self.timer_clock_secs = now_secs;
        let mut due = Vec::new();
        let mut pending = Vec::with_capacity(self.case_timers.len());
        for t in self.case_timers.drain(..) {
            if t.deadline <= now_secs {
                due.push(t);
            } else {
                pending.push(t);
            }
        }
        self.case_timers = pending;
        due.sort_by(|a, b| a.deadline.total_cmp(&b.deadline));
        let count = due.len();
        for t in due {
            self.log.push(ActionEvent::TimerExpired {
                screen: t.screen,
                tag: t.tag,
            });
            self.dispatch_case(t.screen, t.tag, 0);
        }
        count
    }

    /// SP 入场编排直达布防（E-0270③④⑤：入场链 槽30 case5 门控→…→过渡
    /// 布防体 arm tag 0x1a，接真实媒体时长 `delay_secs` 与当前墙钟 `now_secs`）。
    /// **0x15/0x16 分发触发序=运行期未证（E-0270 未决①）**：本面以 case0x16 布防体
    /// （`FUN_6f2c8d60`）为入场直达承载；`delay_secs <= 0.0` 如实走媒体缺席停摆臂。
    pub fn arm_single_player_entry(&mut self, delay_secs: f32, now_secs: f64) -> bool {
        self.arm_case_timer(
            4,
            cases::SP_EXIT_CASE,
            cases::SP_ARM_016_HANDLER,
            delay_secs,
            now_secs,
        )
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

    /// 偏好**应用**分发（无注册表写；Options 控件编辑面）。
    ///
    /// 语义分界（本窗登记，见 `optsedit` 未决②）：编辑只作用控件缓存
    /// `ok_values` 与运行期应用（设备/音量），注册表落盘只由 OK 写集触发；
    /// 依据=Cancel=重读存储放弃修改（E-0121④）——若编辑即落盘则 Cancel
    /// 无可恢复。
    fn apply_pref_only(&mut self, id: u32, value: i32) {
        let record = apply_dispatch(&self.probe, id as i32, value);
        self.log.push(ActionEvent::PrefApplied {
            id,
            returned: record.returned,
        });
    }

    /// Options 控件编辑入口（`0x400c0064` 直发族；E-0102 事实③ +
    /// E-0120 事实④ + E-0121④）。
    ///
    /// 状态序：控件态 `ok_values[id]=归一值` → [`ActionEvent::ControlEdited`]
    /// → 槽3 case 分发（case 体内按控件态应用：`PrefApplied`）。**零
    /// `PrefWritten`/零 `PREF-SAVED`**——落盘归 OK。
    ///
    /// 返回 `false`=通道外 case 或载荷形不匹配（结构化拒绝，不静默补零）。
    pub fn options_control_edit(&mut self, case: u32, value: OptionsControlValue) -> bool {
        let Some(edits) = optsedit::edits_for(case, value) else {
            return false;
        };
        for e in &edits {
            self.ok_values.insert(e.id, e.value);
            self.log.push(ActionEvent::ControlEdited {
                screen: 3,
                case: e.case,
                id: e.id,
                value: e.value,
            });
        }
        self.dispatch_case(3, case, 0);
        true
    }

    /// Options 直发控件**点击**前置语义（w37 判读收口：鼠标命中分发前的
    /// 控件侧行为——原版点击先翻转复选态再 fire，handler 读新态应用。
    /// 翻转=E-0289⑤ 选中/反选原语对 `FUN_6f0be2d0/6f0bf2f0(0x20)` 的
    /// 控件态承载）。滑条/菜单控件无前置值变（滑条拖动面未建模——
    /// 点击分发按原值应用；菜单选择变化归通道/OK 差异检测面）。
    ///
    /// 返回 `Some(case)`=命中直发编辑控件（供命中面诊断）；`None`=非
    /// 直发控件（名不在 [`optsedit::OPTIONS_CLICK_CONTROLS`]）。
    pub fn options_control_click(&mut self, name: &str) -> Option<u32> {
        let (case, kind) = optsedit::OPTIONS_CLICK_CONTROLS
            .iter()
            .find(|(n, _, _)| *n == name)
            .map(|&(_, c, k)| (c, k))?;
        if let EditKind::Checkbox = kind {
            let id = optsedit::OPTIONS_EDIT_SINGLE
                .iter()
                .find(|r| r.0 == case)
                .map(|r| r.1)
                .unwrap_or(0);
            let old = self.ok_values.get(&id).copied().unwrap_or(0);
            let new = 1 - old;
            self.ok_values.insert(id, new);
            self.log.push(ActionEvent::ControlEdited {
                screen: 3,
                case,
                id,
                value: new,
            });
        }
        Some(case)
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
        // 延迟切屏边沿账（E-0121② OK=+0x180 写 2——与 options_cancel 同边沿
        // 事件；2026-11-18 菜单流程交付窗补齐：此前只写 mgr 字段不记账，
        // 消费方〔menuflow pump〕零边沿=OK 后不切屏的接缝）。
        self.log.push(ActionEvent::DelayedWrite {
            screen: 3,
            value: 2,
        });
    }

    /// Options Cancel（E-0120②/E-0121④：重读存储偏好+刷新——放弃修改=
    /// 回读存储值；FUN_6f023ed0 比较读+FUN_6f023240 条件重读+FUN_6f0e3290）。
    ///
    /// **返回路尾段**（E-0121 raw e114b `FUN_6f295c20` 体尾收口——摘要 A/B
    /// 节行未录、raw 为准）：档案行界内分支 `(-1<row<count)` 通过 →
    /// `FUN_6f29b6b0(2)`（音频+清 SUSPEND+延迟切屏 `+0x180=2 MainMenu`）
    /// ——**Cancel 与 OK 同目标**（=2 MainMenu），case0x16 消费
    /// `SUSPEND|=1+SetScreen([esi+0x180])` 统一切回。界外分支（宿主读数
    /// [`EventRuntime::options_profile_row_in_range`]=false）不写延迟字段，
    /// Cancel 停留本屏（raw 界外支零后续，如实承载）。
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
                // 重读后控件态=存储值（「条件重读」的落点：控件显示被刷新为
                // 存储值，E-0121④ FUN_6f023240 条件重读 + FUN_6f0e3290 刷新）。
                self.ok_values.insert(id, stored);
            }
            self.log.push(ActionEvent::RollbackRead {
                id,
                stored,
                reapplied,
            });
        }
        self.log.push(ActionEvent::UiRefreshed);
        // 尾段：界内分支 → FUN_6f29b6b0(2)（OK 流同族三件：音频形+清
        // SUSPEND+延迟写 +0x180=2）。
        if self.options_profile_row_in_range {
            self.log.push(ActionEvent::AudioCall {
                va: targets::OPTIONS_OK_AUDIO,
                arg: 2,
            });
            self.mgr.suspend = false; // 清 SUSPEND（FUN_6f29b6b0(2) 内）
            self.log.push(ActionEvent::DelayedWrite {
                screen: 3,
                value: 2,
            });
            let _ = self.mgr.write_options_ok_delayed();
        }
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
///
/// 扩屏十屏（5..9/11..15）与 [`crate::glue::screenmgr::ROUTE_SCREENS`] 查表域
/// 同源消费既有 `cases::*_CASES` 物理/join 表（E-0123/E-0125/E-0126/E-0118）
/// ——Recorded 审计行携带真 handler VA+summary，路由执行面归
/// [`GlueMgr::route_case`]（既有分工：evtrt 登记形状、screenmgr 路由）。
fn cases_note(screen: u8, case: u32) -> (u32, &'static str) {
    let entry = match screen {
        2 => cases::main_menu_case(case),
        3 => cases::options_menu_case(case),
        4 => cases::single_player_case(case),
        5 => cases::skirmish_case(case),
        6 => cases::custom_campaign_case(case),
        7 => cases::campaign_case(case),
        8 => cases::lm_join_case(case),
        9 => cases::lm_create_case(case),
        10 => cases::lm_load_case(case),
        11 => cases::game_chatroom_case(case),
        12 => cases::score_screen_case(case),
        13 => cases::view_replay_case(case),
        14 => cases::load_saved_case(case),
        15 => cases::bnet_main_case(case),
        _ => None,
    };
    entry
        .map(|c| (c.handler_va, c.summary))
        .unwrap_or((0, "case 语义表外"))
}

#[cfg(test)]
mod tests;
