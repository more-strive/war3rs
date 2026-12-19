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

pub mod realm_mode;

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
    /// 偏好全量落盘广播（`FUN_6f025550(0x50)` 尾站形；E-0337 增补 R141 §⑤
    /// ／契约 E2——Options OK 写站全部完成后单次全量保存，写侧哨兵 0x50
    /// =全 79 项循环，E-0032/E-0036 save 面）。
    PrefSaveBroadcast,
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
    PrefApplied {
        id: u32,
        returned: bool,
        audio: Option<crate::prefs::AudioToggle>,
    },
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
    /// Campaign 场景装载分派（case `0x13` 到期、mode≠−1——E-0191 事实①
    /// `FUN_6f2ce650` 非返回域三支；`mode`=+0x3d8 驻留值；逐支一条，Mission0
    /// 落穿时同批两条）。进度写（bit60 置位/bit59 清/难度回写）与待接装载
    /// 请求由消费层（[`crate::menuflow::campaign`]）按在库写序应用。
    CampaignScenarioLoad {
        mode: i32,
        branch: CampaignScenarioBranch,
    },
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

/// 屏 7 入场跟进布防站（`FUN_6f2e2690`——E-0149 事实④/E-0306：屏 7 入场
/// slot30 `FUN_6f2e37c0` 尾调；`DAT_6fb69018` else 分支〔mode∉{−3,−1}〕写
/// `glue+0x3d8=mode`+`FUN_6f2e5ca0`+arm tag 0x13）。
pub const FN_CAMPAIGN_ENTRY_FOLLOWUP: u32 = 0x6f2e_2690;

/// [`FN_CAMPAIGN_ENTRY_FOLLOWUP`] else 分支布防 tag 0x13 的固定延迟实参
/// （E-0149 事实④ raw `FUN_6f7c0480(0x3a83126f, 0x13, …)`——`0x3a83126f` =
/// f32 `0.001s`，即「下一拍」级延迟）。
pub const CAMPAIGN_ENTRY_ARM_DELAY_SECS: f32 = 0.001;

/// Campaign 屏（7）`[+0x3d4]` 淡入淡出精灵（FDF `SlidingDoors`＝`Campaign-Fade.mdl`；
/// E-0270 增补·MENU-CAMPLOAD-EV 事实⑥，menu 台账 R513）各站的序列请求 id。
///
/// 各站形＝`mov [ebp-X], N` → `lea edx,[ebp-X]` → `FUN_6f186590(精灵=ECX, EDX=&ids,
/// 栈=(个数=1, 旗=0))`（E-0306 事实⑦）——`{N}` 是**请求 id 数组内容**，按 E-0306 事实③
/// 胶合词表 birth=0／death=1／stand=2 经匹配核命中同名媒体序列，返回值＝首候选时长
/// （事实⑭㉑；媒体序列号≠胶合 id）。
///
/// 延迟退场路 `FUN_6f2ee7a0`（0x6f2ee968 `mov [ebp-0x76c],0`→0x6f2ee983 call）：
/// `{birth}` 返回时长 `fadd 0.2f`→arm tag 0x13——`(7,0x13)` 媒体时长源。
pub const CAMPAIGN_FADE_REQ_DELAY_PATH: [u32; 1] = [0];

/// Back 拆卸支 `FUN_6f2ce650`（0x6f2ce6ea `mov [ebp-0xd48],1`→0x6f2ce705 call）：
/// `{death}` 返回时长→arm tag 0x15——`(7,0x15)` 媒体时长源。
pub const CAMPAIGN_FADE_REQ_BACK_TEARDOWN: [u32; 1] = [1];

/// 进任务尾 `FUN_6f2ce650`（0x6f2ced22 `mov [ebp-0xd50],1`→0x6f2ced3d call）：
/// `{death}` 返回时长→arm tag 0x14——`(7,0x14)` 媒体时长源。
pub const CAMPAIGN_FADE_REQ_MISSION_TAIL: [u32; 1] = [1];

/// 入场跟进体 `FUN_6f2e2690`（0x6f2e26b6 `mov [ebp-4],2`→0x6f2e26cb call）：
/// `{stand}` 返回时长弃（0x6f2e26df `fstp st(0)`）——不入时长表；该站 arm 0x13 取字面
/// [`CAMPAIGN_ENTRY_ARM_DELAY_SECS`]（不随媒体）。登记供序列发射面与审计消费。
pub const CAMPAIGN_FADE_REQ_ENTRY_FOLLOWUP: [u32; 1] = [2];

/// Campaign 场景装载支（case `0x13` 到期、mode≠−1——E-0191 事实①
/// `FUN_6f2ce650` 三支；节读值/难度读数=显式输入快照载荷）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CampaignScenarioBranch {
    /// OpenCinematic 支（门序 `FUN_6f2affd0(idx)!=0 ∧ FUN_6f215210(idx)==0`；
    /// 节读→CModelCinematic 装载三连→bit60 置位〔消费侧〕——终局）。
    OpenCinematic { path: Option<String> },
    /// Mission0 自动启动支（bit59≠0；离场旗 `|=0xffff`→bit59 清→难度回写→
    /// 任务装载；`load_ok=false`＝`FUN_6f2afa40` 返 0＝落穿背景支）。
    Mission0 { path: Option<String>, load_ok: bool },
    /// 3D 背景装配支（兜底；`background_idx=None`=idx<0 ShowScreen 域
    /// 〔`FUN_6f215030`〕；`custom`=−3 自定义 w3f 域）。
    Background {
        background_idx: Option<usize>,
        custom: bool,
    },
}

/// Campaign 场景装载待决域快照（`glue+0x3d8` 非返回值驻留＋门读数显式输入
/// ——E-0191 事实①/E-0322 事实①；由持有 [`crate::glue::campaign::
/// CampaignProgress`]/`CampaignCatalog` 的消费层刷新）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CampaignScenarioPending {
    /// `glue+0x3d8` 驻留 mode（−2=BackButton 任务视图支/−3=自定义战役/≥0=战役紧凑下标）。
    pub mode: i32,
    /// `FUN_6f2affd0(idx)`：该战役节配置了 OpenCinematic。
    pub open_cine_present: bool,
    /// `FUN_6f215210(idx)`：bit60 OpenCinematic 已播放。
    pub open_cine_played: bool,
    /// `FUN_6f214a00(idx)`：bit59 Mission0 自动启动。
    pub mission0_autostart: bool,
    /// `FUN_6f76dd60()`：自定义 `.w3f` 解析成功旗（仅 `mode==-3` 咨询）。
    pub custom_w3f_parsed: bool,
    /// `FUN_6f2afa40` 装载结局显式输入（后端缺席缺省 `true`=装载请求成立）。
    pub mission_load_ok: bool,
    /// 节读 `"OpenCinematic"` 值（装载三连载荷）。
    pub open_cine_path: Option<String>,
    /// 节读 `"Mission0"` 值（任务装载载荷）。
    pub mission0_path: Option<String>,
    /// DifficultySelect 读数（`FUN_6f2c09e0` 官方映射输入，缺省 0=NORMAL 域）。
    pub difficulty_select_idx: usize,
}

impl CampaignScenarioPending {
    /// E-0191 raw 门序判支（纯函数；空=`−3∧¬parsed` 装配跳过门）。
    ///
    /// raw 直译：①`mode∉{-3,-2}` 进双门域；②OpenCinematic 支命中即终局
    /// （`goto END`，Mission0 门不再咨询）；③Mission0 支 `load_ok=false` 落穿
    /// 背景支（`FUN_6f2afa40` 返 0 不跳转）；④其余直落背景支。
    pub fn resolve_branches(&self) -> Vec<CampaignScenarioBranch> {
        let gates_domain = self.mode != -3 && self.mode != -2;
        if gates_domain && self.open_cine_present && !self.open_cine_played {
            return vec![CampaignScenarioBranch::OpenCinematic {
                path: self.open_cine_path.clone(),
            }];
        }
        if gates_domain && self.mission0_autostart {
            let mission = CampaignScenarioBranch::Mission0 {
                path: self.mission0_path.clone(),
                load_ok: self.mission_load_ok,
            };
            if self.mission_load_ok {
                return vec![mission];
            }
            return vec![
                mission,
                CampaignScenarioBranch::Background {
                    background_idx: (self.mode >= 0).then_some(self.mode as usize),
                    custom: false,
                },
            ];
        }
        if self.mode == -3 && !self.custom_w3f_parsed {
            return Vec::new();
        }
        vec![CampaignScenarioBranch::Background {
            background_idx: (self.mode >= 0).then_some(self.mode as usize),
            custom: self.mode == -3,
        }]
    }
}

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
    /// Campaign 场景装载待决域（`glue+0x3d8` 非返回值驻留＋门读数显式输入
    /// ——E-0191×E-0322×E-0149④；`None`=无已证写站语境（0x13 到期回落
    /// 既有路由承载）。**域驻留语义**：到期不清（E-0191 raw 无 +0x3d8 写站），
    /// 改写由写站（入场跟进 −2/≥0、BackButton −1/−2、自定义入场 −3）承载；
    /// 与 [`Self::campaign_back_armed`]（定时器处置语义，拆卸支消费）有意不对称。
    pub campaign_scenario_pending: Option<CampaignScenarioPending>,
    /// 已布防 CEventTimer 集（E-0270②⑤：FUN_6f7c0480 模型——{obj=屏, tag,
    /// armed_duration, deadline}；`pump_case_timers(now_secs)` 按 `deadline <= now` 到期回投）。
    pub case_timers: Vec<CaseTimer>,
    /// 定时器当前墙钟秒数（供 `dispatch_case` 内触发的布防站取当前时刻；由
    /// [`Self::set_timer_clock`] 与 [`Self::pump_case_timers`] 显式推进）。
    pub timer_clock_secs: f64,
    /// 按 `(screen, tag)` 登记的层媒体秒时长表（由角层序列请求 `SequenceQueue::submit`
    /// 真实返回值喂入；缺席返回 `0.0`——走 `FUN_6f7c0480` 媒体缺席停摆臂）。
    pub timer_media_durations: BTreeMap<(u8, u32), f32>,
    /// LAN 会话生成门读数（E-0271 增补·MENU-EV3：FUN_6f840080 门语义已证
    /// 〔六出口 {1,4,6}；`lansession::provider_attach` 纯核＋
    /// `lan_gate_from_attach` 折算〕；读数仍**显式输入**——menuflow 菜单
    /// 相位无网络栈→Failed 承载声明）。
    pub lan_gate: crate::glue::lansession::LanGate,
    /// BN init 网关序号读数（E-0273 事实④：`FUN_6f2c07c0()+FUN_6f2ebbd0()`
    /// 结果——**显式输入**；缺省 `-1`＝menuflow 菜单相位无网关档案承载声明
    /// →[`crate::glue::bnet_state::bn_init_case`] 走缺省网关串支）。
    pub bn_gateway_index: i32,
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

// ── 子模块注记：EventRuntime 的注册族、控制点火与 case 分发族、计时器族、Options 控件与偏好应用族以分文件 impl 承载；结构体、锚表与 cases 登记留根 ──
mod dispatch;
mod options;
mod register;
mod timers;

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
