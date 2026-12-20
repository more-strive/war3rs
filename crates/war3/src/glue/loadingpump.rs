//! CLoading 装载帧泵执行面（U-NAV-4 消费建模；E-0271 事实③④+E-0238⑦＋
//! E-0287 增补二 MENU-E0287-EV2 消费＝C-E0287B-3/4/5，写码窗
//! MENU-E0287B-W 2026-12-09）。
//!
//! 证据契约（写码前置——体级判读的消费端形状转录，运行期输入显式化）：
//! - **帧泵**：槽55 装载进度回调体 FUN_6f2b4fd0（132B 泵，每装载帧驱动；
//!   E-0271③——E-0238 未决①「帧推进体到达面」销案=该回调）。
//! - **+0x1e4 三写站**（EV2 事实⑫＝地图自带装载屏资产在场旗，勘误候选 3 的
//!   产品承载读法）：①ctor 清零 0x6f2a7b7d；②槽55 清零 0x6f2bd63b；③槽55
//!   条件赋值 0x6f2bd664＝`FUN_6f76e060(host,0,0,&路径缓冲)` 命中且缓冲无内容
//!   →0 否则→1。
//! - **槽3 三分支**（0x6f2d1f00；EV2 事实⑬⑮ 触发源补全）：
//!   - case0→`FUN_6f2da460`：**PlayerReady 事件 `0x4009007b`**（构造站
//!     `FUN_6f2f7ed0`＝CNetEventPlayerReady{+0x10=记录下标,+0x14=标识字节}）→
//!     `FUN_6f30e020` 换槽号→**+0x1d0 就绪字节流去重 append**（量子=2 幂
//!     ≤0x100 内联式）→`FUN_6f2e7960` 投递广播；
//!   - case1→`FUN_6f2d58b0` 预算消费（GameStart 事件 `0x4009007e` 触发，先
//!     `FUN_6f30fa20` 注销）：`+0x168==4` 早退→`FUN_6f0a3300([+0x18c])` 非零
//!     时**装载条媒体预滚**（`FUN_6f18ed50(1.0)`+`FUN_6f184f00(0,0)`）→
//!     `remaining = +0x1f0 − (now − +0x1ec)`→主链门序（`+0x1e4==0`→块 D；
//!     mode 读 `FUN_6f30e910()`==0→复核段三级失效门）——**失效路三分**
//!     （R522·SEQ-EV2 机读，每路恰一次投递(2)或零投递）：①非装载中路＝块 D
//!     直投(2)（push 2 站 0x6f2d59a9）+完成体（门关直尾·不二次投递不通知）；
//!     ②会话结束路（装载中·mode==0 稳定）＝零延迟 arm 站 0x6f2d5996＝
//!     `FUN_6f2ed9d0(0)`（fullscale(1)+激活链·无 timer·无直投(2)·无完成体）；
//!     ③remaining≤0 路（装载中·会话活）＝完成体直调（跳过 case1 直投(2)，
//!     投递(2)由完成体条件门承载一次）；装载中∧会话活∧remaining>0→
//!     `FUN_6f2ed9d0(remaining)`（[`arm_wait`] 接线：state←1＋捕获 setter＋
//!     槽7＋`FUN_6f7c0480(this+0x16c, remaining, 2, this, 0)` 起 tag2 定时）；
//!   - case2→预算定时器到期（tag 2）：到期 thunk `FUN_6f7c0560` 写事件载荷
//!     {+8=tag,+0x10=delay}（模板类＝RTTI CEventTimerEvent——「CKeyEvent」系
//!     非正式称谓，R520·SEQ-EV 静态面补钉）→`cmp [edx+0xc],0`：param==0→
//!     `FUN_6f7c0420` 拆支＝**单发**；param≠0→`FUN_6f7c0500` 重布防（R520·
//!     SEQ-EV 勘正：case1 机读 param=0⇒单发形）→obj 槽3（vt+0xc）收事件→
//!     `FUN_6f2cdba0` 完成体（`FUN_6f7c0420` 拆布防→装载门 `+0x1e4`→mode 门
//!     `FUN_6f30e910()!=0`→`FUN_6f2e72b0(2)` 满标度→`FUN_6f30ecf0([+0x1f4])`
//!     通知；门关＝拆布防后直尾·不投递不通知——R522·SEQ-EV2 tcomplete 门序
//!     join，双投机械形注记撤销＝各路恰一次投递(2)）。
//! - **预算初值**（+0x1f0，槽55 初始化算式 E-0238⑦）：`clamp(Σ(文本长×
//!   0.1)+3.0, ≤300)` 秒。
//! - **带门**（EV2 事实⑫）：game_type_flags（stat+0xa0，E-0331 Q10b）
//!   **bit9（0x200）＝存档局位**——==0 才建玩家槽带＋注册就绪观察者
//!   `FUN_6f2e1bb0`（事件 `0x4009007b`，case 0）。
//! - **槽11 轮询路**（EV2 事实⑬ 写站 2）：`FUN_6f2d82e0` 门（`+0x1e4==0`）→
//!   `FUN_6f30f170(this+0x1d0)`→回调 `FUN_6f30eb80` 读同一 `0x4009007b` 载荷
//!   字节→同一 `FUN_6f30e020` 换槽号→同一向量去重 append（无即时投递——广播
//!   走每帧 [`LoadingBand::consume_ready`]）。
//!
//! **同源定谳**（EV2 事实⑬，R149 未决 1 闭合）：E-0271③「标识队列」＝
//! E-0287D「就绪 id 流」＝同一 `+0x1d0` 四元向量，元素=1 字节会话槽号、去重
//! 幂等；本面原 `LoadingQueue`（`u32` 元素、2 的幂扩容形状）随证撤销——就绪
//! 流本体在 [`crate::fdf::slot55::loading_band::LoadingBand`]（`+0x1bc..+0x1dc`
//! 簇模型），w37 时代的 `LOAD_TASK_MAP` 入队占位随 E-0338 装载会话执行链落码
//! 撤销——装载请求现为类型化 [`LoadRequestRecord`]（[`LoadingScreenRt::
//! load_request`]），GameStart 键 `0x4009007e` 布防/完成尾通知见
//! [`LoadingScreenRt::arm_game_start_observer`]/[`LoadingScreenRt::
//! slot55_completion_notify`]，通道本体=`glue::session_channel`（E-0338 G1
//! 64 桶键注册表），均不入 +0x1d0。
//!
//! 不建模面（E-0271 增补·MENU-EV3 后余量）：`FUN_6f30e020`/`6f2e7960`/
//! `6f2e72b0`/`6f30ecf0` 内部细体仍形状级（转换本体已在
//! [`crate::fdf::slot55::ready_route`] 逐向量落码）；`FUN_6f154da0` 时间域已证
//! （GetTickCount→有符号 dword→{0.0,2^32} 符号修正→×0.001f→f32 秒，
//! `lansession::time_source_secs`）——`now` 显式输入与 `+0x1ec` 同域自洽
//! （差值即扣减）口径不变。

use crate::fdf::slot55::ready_route::PumpRecordHashRow;

/// GameStart 事件键（EV2 事实⑬：`FUN_6f2f7a40` 构造站 imm @0x6f2f7a73；
/// E-0338 G2 十站表同键，桶号 62＝键&0x3f）。
pub const EVENT_KEY_GAME_START: u32 = 0x4009_007e;
/// PlayerReady 事件键（观察者注册实参与分发跳表 frame 0x18 臂同键）。
pub const EVENT_KEY_PLAYER_READY: u32 = 0x4009_007b;
/// 带门位：game_type_flags bit9＝存档局位（EV2 事实⑫；stat+0xa0=E-0331 Q10b）。
pub const GAME_TYPE_FLAGS_SAVED_GAME: u32 = 0x200;

/// 装载请求记录（w37 `LOAD_TASK_MAP`/`load_request_placeholder` 占位随
/// E-0338 装载会话执行链落码撤销——类型化具名域投影）。
///
/// 具名域（E-0229 面2⑤ `FUN_6f2d8970` 9 参族中本链消费面；其余 7 参
/// UNPROVEN 不猜——raw 字段族表单一源=`crate::glue::cases`）：
/// - `map_path`＝请求对象 `+0x14` 路径缓冲（容量 0x104）；
/// - `flags`＝`param_3` 原值（落 `+0xc`；位 0x200=装载门位，跨模块对合锚
///   `game_session::PLAY_REQUEST_GATE_BIT`）；
/// - `adv_flags`＝旗标打包器 `FUN_6f2c1510` 产物（落 `+0x10`；E-0316 C5＋
///   E-0321 C1）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadRequestRecord {
    /// 地图路径（`+0x14` 缓冲投影）。
    pub map_path: String,
    /// `param_3` 原值（`+0xc`）。
    pub flags: u32,
    /// `FUN_6f2c1510` 打包旗标（`+0x10`）。
    pub adv_flags: u32,
}

// ─────────────────────────
// 静态锚（EV2 事实⑫⑬⑮；摘要 §1；消费窗常量钉档——体在原版）
// ─────────────────────────

/// `+0x1e4` 三写站（事实⑫）：ctor 清零 0x6f2a7b7d／槽55 清零 0x6f2bd63b／
/// 槽55 条件赋值 0x6f2bd664（路径查询缓冲空→0 否则→1）。
pub const GATE_WRITER_CTOR: u32 = 0x6f2a_7b7d;
pub const GATE_WRITER_SLOT55_CLEAR: u32 = 0x6f2b_d63b;
pub const GATE_WRITER_SLOT55_COND: u32 = 0x6f2b_d664;
/// 带构造门读站（stat+0xa0=game_type_flags，0x6f2bd879-88f）与建带/注册站。
pub const BAND_GATE_READ: u32 = 0x6f2b_d879;
pub const BAND_CTOR_CALL: u32 = 0x6f2b_d92b;
pub const OBSERVER_REG_CALL: u32 = 0x6f2b_d940;
/// 就绪观察者注册/注销站（事件 `0x4009007b` case0）。
pub const READY_OBSERVER_REG: u32 = 0x6f2e_1bb0;
pub const READY_OBSERVER_UNREG: u32 = 0x6f2e_fab0;
/// CNetEventPlayerReady 构造站与 vtable（RTTI `.?AVCNetEventPlayerReady@@`）
/// ；分发跳表 frame 0x18 臂基 0x6f30a30a。
pub const PLAYER_READY_EVENT_CTOR: u32 = 0x6f2f_7ed0;
pub const PLAYER_READY_EVENT_VT: u32 = 0x6f98_698c;
pub const DISPATCH_JT_ARM23: u32 = 0x6f30_a30a;
/// GameStart 事件构造站（E-0231 班廿一 frame 0x1b 臂同体）。
pub const GAME_START_EVENT_CTOR: u32 = 0x6f2f_7a40;
/// 槽3/槽11/预算臂/完成体（E-0271③④ 原锚；EV2 事实⑮ 寄存器级复钉）。
pub const SLOT3_DISPATCH: u32 = 0x6f2d_1f00;
pub const SLOT11_GATE: u32 = 0x6f2d_82e0;
pub const CASE1_BUDGET_ARM: u32 = 0x6f2d_58b0;
pub const CASE2_COMPLETION: u32 = 0x6f2c_dba0;
/// CEventTimer 族六体（事实⑮）：ctor/析构/拆布防/起定时/重布防/到期 thunk。
pub const TIMER_CTOR: u32 = 0x6f7c_0290;
pub const TIMER_DTOR: u32 = 0x6f7c_02e0;
pub const TIMER_DISARM: u32 = 0x6f7c_0420;
pub const TIMER_ARM: u32 = 0x6f7c_0480;
pub const TIMER_REARM: u32 = 0x6f7c_0500;
pub const TIMER_EXPIRY_THUNK: u32 = 0x6f7c_0560;
/// CKeyEvent 载荷（thunk 写站 tag=0x6fb6a96c／delay=0x6fb6a974；事件对象基
/// 0x6fb6a964）偏移：+8=tag、+0x10=delay。R520·SEQ-EV 静态面补钉＝模板类
/// RTTI `.?AVCEventTimerEvent@@`（0x6fa5d8e0·静态模板 tag=−1——「CKeyEvent」
/// 系非正式称谓机读钉；本臂布防时 tag 2 经 arm 站写入）。
pub const CKEV_EVENT_BASE: u32 = 0x6fb6_a964;
pub const CKEV_TAG_OFF: u32 = 0x8;
pub const CKEV_DELAY_OFF: u32 = 0x10;
/// case1 媒体预滚站（`FUN_6f0a3300([+0x18c])`→`FUN_6f18ed50(1.0)`+
/// `FUN_6f184f00(0,0)`；EV2 事实⑮）。
pub const MEDIA_PREHOOK: u32 = 0x6f0a_3300;

/// case1 双 arm 站（R520 增补·SEQ-EV 补钉；[`CASE1_BUDGET_ARM`]＝FUN_6f2d58b0
/// 〔0x6f2d58b0,0x6f2d59bf) 271B/81 内 FUN_6f2ed9d0 恰 2 站）：
/// 0x6f2d5954＝**正延迟支**（remaining>[`CASE1_REMAINING_GATE_ADDR`]=0.0f 门
/// 〔0x6f2d5943 comiss/jbe〕后·延迟=xmm0=remaining）；0x6f2d5996＝**零延迟支**
/// （FUN_6f30e910()==0 支·[esp]=eax=0——零延迟 arm 入 FUN_6f2ed9d0 后 comiss
/// 门 0x6f2eda0a jae＝三步激活链执行、定时器不建）。两站后各自
/// `mov eax,1; ret 4`。零延迟承载形＝[`arm_wait`] 以 remaining≤0 调用（steps
/// 照跑、timer=None）；pump_case1 会话结束路（R522·SEQ-EV2 三分 a·复核段
/// 三级失效门后落本站）现经此承载。
pub const CASE1_ARM_SITE_POSITIVE_DELAY: u32 = 0x6f2d_5954;
pub const CASE1_ARM_SITE_ZERO_DELAY: u32 = 0x6f2d_5996;
/// 正延迟支门常量地址（[0x6f950d84]=0.0f；remaining>0 才走延迟 arm——
/// comiss/jbe 0x6f2d5943；R520·SEQ-EV）。
pub const CASE1_REMAINING_GATE_ADDR: u32 = 0x6f95_0d84;
/// arm 站窗（FUN_6f2ed9d0 体内 0x6f2eda0c..0x6f2eda1d；R520·SEQ-EV）：栈构
/// {push 0/push esi/push 2/push ecx→lea ecx,[esi+0x16c]→movss [esp],xmm1→
/// call FUN_6f7c0480}＝实参 {delay=remaining, tag=2, obj=this=CLoading,
/// param=0}（e0287 事实⑮ 写域五字段 {+8 obj,+0xc param,+0x10 delay,+0x14 柄,
/// +0x18 tag} 逐位 join）。
pub const ARM_STATION_WINDOW: (u32, u32) = (0x6f2e_da0c, 0x6f2e_da1d);
/// arm_wait 屏绑定钉值（R520·SEQ-EV）：CLoading 主 vt 0x6f9836d0（RTTI
/// '.?AVCLoading@@' 机读直证）；到期 thunk 0x6f7c0560 直投 obj vt+0xc 槽3＝
/// [`CLOADING_SLOT3_VT_CELL`]＝0x6f2d1f00——与 [`crate::glue::events::
/// SCREEN_EVENTS`][1].slot3_va 同值（跨源对合）＝**obj 槽即屏、屏 1 承载
/// 合法化**（evtrt::CaseTimer.screen=1 同名位）。
pub const CLOADING_MAIN_VT: u32 = 0x6f98_36d0;
pub const CLOADING_SLOT3_VT_CELL: u32 = 0x6f98_36dc;
/// `arm_wait` 定时器屏绑定＝屏 1（CLoading＝SCREEN_EVENTS[1]；[`ArmTimer::
/// screen`] 与 evtrt CaseTimer.screen 同名位）。
pub const ARM_WAIT_SCREEN: u8 = 1;

/// 装载屏运行时（CLoading 槽3/槽55 域——帧泵驱动的状态面）。
#[derive(Debug, Clone, PartialEq)]
pub struct LoadingScreenRt {
    /// 装载时间预算（`+0x1f0`，秒；槽55 算式写入——[`budget_from_texts`]）。
    pub budget: f32,
    /// 预算上次时间戳（`+0x1ec`；与 `now` 输入同域）。
    pub last_time: f32,
    /// `+0x1e4` 地图自带装载屏资产在场旗（EV2 事实⑫ 三写站读法，勘误候选 3
    /// 的产品承载；非 0＝自定义路，就绪广播门关）。
    pub loading_active: bool,
    /// `+0x18c` 装载条媒体帧（case1 预滚门：非零→`FUN_6f18ed50(1.0)`+
    /// `FUN_6f184f00(0,0)`；EV2 事实⑮。绑定源=E-0165 §B2 屏 1 帧树）。
    pub bar_media_present: bool,
    /// `+0x16c` 内嵌 CEventTimer（EV2 事实⑮ 族六体；tag 2=case 号位）。
    pub budget_timer: Option<BudgetTimer>,
    /// 就绪观察者注册态（`FUN_6f2e1bb0` 注册事件 `0x4009007b` case0；带门过
    /// 才置位——EV2 事实⑫「建带＋注册观察者」同门）。
    pub ready_observer_armed: bool,
    /// 完成态（FUN_6f2cdba0 已执行）。
    pub completed: bool,
    /// 屏 22 玩家槽带宿主（E-0287D：CLoading 属主，`+0x1b8` 容器＝屏 1
    /// `LoadingMeleePlayerContainer`；`None`＝容器缺/带门拒/未接）。
    ///
    /// `+0x1d4`/`+0x1d8` 就绪字节流按 EV2 事实⑬ 同源定谳承载（逐字节读＋去重
    /// append），与本面不再是两套模型。
    pub band: Option<crate::fdf::slot55::loading_band::LoadingBand>,
    /// 装载请求记录（E-0338 装载会话执行链类型化投影；w37 `LOAD_TASK_MAP`
    /// 占位与 u32 标记随证撤销——`+0x1d0` 只收就绪槽号不变）。
    pub load_request: Option<LoadRequestRecord>,
    /// GameStart 观察者已布防（E-0338 G2：会话编排尾面板键 `0x4009007e`→
    /// 启动体 `FUN_6f2848d0` 注册＝`register_session_panel` 对合；本旗=注册
    /// 结构化事实）。
    pub game_start_observer_armed: bool,
    /// 事件日志（执行序）。
    pub log: Vec<LoadingEvent>,
}

/// `+0x16c` 内嵌 CEventTimer 运行态（EV2 事实⑮：起定时 `FUN_6f7c0480`＝
/// {+8 obj,+0xc param,+0x10 delay,+0x14 节点,+0x18 tag}；布防 thunk=
/// `FUN_6f7c0560`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BudgetTimer {
    /// `+0x18` tag（case 号位；case1 起 tag=2）。
    pub tag: u32,
    /// `+0x10` delay（真实延迟秒数）。
    pub armed_duration: f32,
    /// 到期墙钟时刻（秒：`now + remaining`，f64 域合成——与 evtrt CaseTimer
    /// deadline 同式）。
    pub deadline: f64,
    /// `+0xc` param 非零（到期 thunk `cmp [edx+0xc],0`：==0→`FUN_6f7c0420`
    /// 拆支＝**单发定时器**；param≠0 才走 `FUN_6f7c0500` 重布防）。case1 机读
    /// param=+0xc=**0**（arm 站栈构第 4 参 push 0；`this` 是 obj 槽 +0x8 第 3
    /// 参——R520·SEQ-EV 勘正：M-MISC-W1「case1 以 `this` 为 param⇒恒非零形」
    /// 读法反转·历史节原文不回改）⇒ 本臂承载恒 `false`（到期＝单发，不重布防）。
    pub param_nonzero: bool,
}

/// 帧泵事件（FUN_ 族形状级承载——细体未证以日志代；f32/f64 载荷域故只
/// PartialEq）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LoadingEvent {
    /// case0：PlayerReady 载荷换槽号后去重 append（`slot_byte`=`FUN_6f30e020`
    /// 出参；投递序随附带侧事件）。
    PlayerReadyAppended { slot_byte: u8 },
    /// case0：同槽号已在流内，去重跳过（事实⑬ 幂等）。
    PlayerReadyDeduped { slot_byte: u8 },
    /// case0：带未建（带门拒/容器缺）——事件载荷不落地（结构化拒绝）。
    PlayerReadyNoBand { identifier: u8 },
    /// case1：`FUN_6f30fa20(event+0x10)` 注销（GameStart `0x4009007e` 先注销）。
    BudgetUnregister,
    /// case1：`+0x168==4` 早退。
    BudgetEarlyExit,
    /// case1：`FUN_6f0a3300([+0x18c])` 非零→装载条媒体预滚
    /// （`FUN_6f18ed50(1.0)`+`FUN_6f184f00(0,0)`；EV2 事实⑮）。
    MediaPreRoll,
    /// case1：等待臂 `FUN_6f2ed9d0(remaining)`（R522·SEQ-EV2 双 arm 站：
    /// 正延迟支 0x6f2d5954 remaining>0／零延迟支 0x6f2d5996 [esp]=eax=0＝
    /// 会话结束路承载·delay=0 不建 timer）。
    BudgetWait { remaining_ms: i64 },
    /// case1：arm_wait 接线取数（`FUN_6f7c0480(this+0x16c, remaining, 2, this,
    /// 0)` 起 tag2 定时；EV2 事实⑮；`screen`＝屏绑定钉值〔R520·SEQ-EV：
    /// obj=CLoading＝SCREEN_EVENTS[1]＝屏 1〕）。
    WaitTimerArmed {
        screen: u8,
        tag: u32,
        armed_duration: f32,
        deadline_secs: f64,
    },
    /// 满标度投递 `FUN_6f2e72b0(2)`（R522·SEQ-EV2 三分：case1 非装载中路
    /// 直投〔块 D push 2 站 0x6f2d59a9〕／完成体条件门〔装载中∧mode!=0〕内
    /// 投递——各路恰一次；会话结束路不走满标度(2)＝零延迟 arm 走 fullscale(1)
    /// 音频参数）。
    FullScaleSubmitted,
    /// case2 到期 thunk：param≠0→重布防（`FUN_6f7c0500`）。
    TimerRearmed { tag: u32, delay: f32 },
    /// case2 到期 thunk：obj 槽3（vt+0xc）收 CKeyEvent{+8=tag,+0x10=delay}。
    KeyEventDelivered { tag: u32, delay: f32 },
    /// case2：FUN_6f7c0420 拆 timer。
    TimerDisarmed,
    /// case2：`FUN_6f30ecf0` 完成通知（完成体条件门后站——装载中∧mode!=0
    /// 才达；门关＝不通知·R522·SEQ-EV2 三分 c 机读）。
    Completed,
    /// 槽11 轮询路门关（`+0x1e4!=0`：`FUN_6f2d82e0` 不调 `FUN_6f30f170`）。
    PollGateClosed,
    /// 带门拒：game_type_flags bit9（0x200）＝存档局——不建带、不注册观察者
    /// （EV2 事实⑫；0x6f2bd88d `xor edi,edi` 支）。
    BandGateSavedGameSkipped { game_type_flags: u32 },
    /// 装载请求登记（E-0338 类型化链；路径/旗标在 [`LoadingScreenRt::
    /// load_request`] 字段，事件只记执行序标记）。
    LoadRequestRegistered,
    /// GameStart 观察者布防（键 `0x4009007e`→启动体注册；E-0338 G2
    /// `register_session_panel` 对合）。
    GameStartObserverArmed,
    /// 槽55 完成尾通知 GameStart（`FUN_6f2bd430` 尾段 0x6f2bd9a3 字节裁决：
    /// `mov [ebx+0x1f4],eax; mov ecx,0x4009007e; call FUN_6f30eda0`；载荷=+0x610 域显式输入）。
    GameStartNotified { payload: u32 },
    /// 近战路门臂带填装（E-0287 增补 E 事实㉑生产站 [`BAND_CTOR_CALL`]
    /// 0x6f2bd92b 挂接＝R200 生产接线：`fill_band` 产出记录；站序在观察者
    /// 注册 0x6f2bd940 之前）。
    BandFilled {
        flag: bool,
        titles: usize,
        rows: usize,
    },
}

/// `arm_wait` 一步激活链记录（FUN_6f2ed9d0 激活链序＝§L3 activate 行）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArmWaitStep {
    /// FUN_6f2e72b0(1)：state←1（音频）。
    StateSet1,
    /// FUN_6f09c6f0：捕获 setter。
    CaptureSetter,
    /// `[vt+0x1c](this,1)`：槽7 激活。
    Slot7Activate,
}

/// `arm_wait` 定时器记录（FUN_6f7c0480(this+0x16c, remaining, 2, this, 0)
/// ＝CEventTimer 起定时；R520·SEQ-EV 屏绑定钉值升格四字段：`screen`＝obj 槽
/// 即屏——obj=CLoading（主 vt 0x6f9836d0·RTTI '.?AVCLoading@@'）＝SCREEN_EVENTS
/// [1]＝屏 1，到期 thunk 0x6f7c0560 直投 obj vt+0xc 槽3 无表查；与 evtrt
/// CaseTimer{screen,tag,armed_duration,deadline} 字段序同名位单源对齐）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArmTimer {
    /// 屏绑定（+8 obj 的模型位＝屏 1；[`ARM_WAIT_SCREEN`]）。
    pub screen: u8,
    /// tag＝2（到期回投 case 号位）。
    pub tag: u32,
    /// 写入 +0x10 的真实延迟秒数（＝remaining）。
    pub armed_duration: f32,
    /// 到期墙钟时刻（秒：`now + remaining`，f64 域合成——与 evtrt CaseTimer
    /// deadline 同式）。
    pub deadline: f64,
}

/// `arm_wait` 结果（双门过＝Some：三步激活链序＋remaining>0 时的定时器）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArmWaitOutcome {
    /// 激活链三步（依序：StateSet1→CaptureSetter→Slot7Activate）。
    pub steps: [ArmWaitStep; 3],
    /// remaining>0 才有（`comiss 0,remaining; jae 出`＝0<remaining 才起）。
    pub timer: Option<ArmTimer>,
}

/// remaining 消费臂纯核（FUN_6f2ed9d0(remaining)，E-0271 增补·MENU-EV3
/// §L3；静态钉级）：双门 `[this+0x1e4]`（装载中）≠0 ∧ `[this+0x168]`≠4
/// 不过→无动作（None）；过→依序产出「state←1」「捕获 setter」「槽7(1)」
/// 三步，remaining>0 再起 CEventTimer{screen=1, tag 2, armed_duration=
/// remaining, deadline=now+remaining}。
///
/// **case1 双 arm 站注记**（R520·SEQ-EV；[`CASE1_ARM_SITE_POSITIVE_DELAY`]/
/// [`CASE1_ARM_SITE_ZERO_DELAY`]）：FUN_6f2d58b0 内 FUN_6f2ed9d0 恰 2 站——
/// 正延迟支（remaining>0.0f 门后·延迟=remaining）与零延迟支（FUN_6f30e910()
/// ==0 时 [esp]=eax=0＝零延迟 arm：三步激活链照跑、定时器不建〔comiss 门
/// 0x6f2eda0a jae〕）。本纯核以 remaining≤0 调用即承载零延迟形（steps 照跑、
/// timer=None）。arm 站窗 [`ARM_STATION_WINDOW`] 栈构＝实参 {delay=remaining,
/// tag=2, obj=this=CLoading, param=0}——屏绑定 [`ARM_WAIT_SCREEN`]=1。
///
/// **接线注记**（EV2 消费窗更新；R522·SEQ-EV2 三分补）：本纯核现接进
/// [`LoadingScreenRt::pump_case1`] 事件日志——BudgetWait 之后追加
/// [`LoadingEvent::WaitTimerArmed`] 取数记录并写 [`LoadingScreenRt::
/// budget_timer`]（EV2 事实⑮「起 tag2 定时」落码）；会话结束路（三分 a）
/// 以 `arm_wait(装载中, slot168, 0.0, now)` 承载零延迟 arm 站 0x6f2d5996
/// （三步激活链照跑·timer=None·`fullscale(1)` 音频参数≠满标度(2)）。NaN
/// remaining 未钉（comiss 无序支）——模型按正常值域承载（Rust `>` 对 NaN 为假
/// ＝不起表）。门失败路返回值未置（R522 §234 机读注记·寄存器残留）——模型
/// None 承载无动作语义。
pub fn arm_wait(
    loading_active: bool,
    state: u32,
    remaining: f32,
    now_secs: f32,
) -> Option<ArmWaitOutcome> {
    if !loading_active || state == 4 {
        return None;
    }
    let timer = if remaining > 0.0 {
        Some(ArmTimer {
            screen: ARM_WAIT_SCREEN,
            tag: 2,
            armed_duration: remaining,
            deadline: f64::from(now_secs) + f64::from(remaining),
        })
    } else {
        None
    };
    Some(ArmWaitOutcome {
        steps: [
            ArmWaitStep::StateSet1,
            ArmWaitStep::CaptureSetter,
            ArmWaitStep::Slot7Activate,
        ],
        timer,
    })
}

/// 槽55 预算初始化算式（E-0238⑦：`clamp(Σ(len×0.1)+3.0, ≤300)`）。
pub fn budget_from_texts(texts: &[&str]) -> f32 {
    let sum = texts.iter().map(|t| t.len() as f32 * 0.1).sum::<f32>() + 3.0;
    if sum > 300.0 {
        300.0
    } else {
        sum
    }
}

impl LoadingScreenRt {
    pub fn new(budget: f32) -> Self {
        Self {
            budget,
            last_time: 0.0,
            loading_active: false,
            bar_media_present: false,
            budget_timer: None,
            ready_observer_armed: false,
            completed: false,
            band: None,
            load_request: None,
            game_start_observer_armed: false,
            log: Vec::new(),
        }
    }

    /// 挂屏 22 玩家槽带宿主（`container`＝屏 1 `LoadingMeleePlayerContainer` 帧，
    /// `+0x1b8`；`None`＝FDF 帧缺——带仍建但无可挂容器，创建行会失败，结构化
    /// 行由调用方打印，不静默补容器）。
    ///
    /// 无带门显式入口（R149 形；带门过 `attach_band_gated`）。
    pub fn attach_band(&mut self, container: Option<crate::fdf::cframe::FrameId>) {
        self.band = Some(crate::fdf::slot55::loading_band::LoadingBand::new(
            container,
        ));
    }

    /// 带门挂带（EV2 事实⑫：`game_type_flags` bit9（0x200）＝存档局位——
    /// ==0 才建带＋注册就绪观察者；≠0→结构化拒绝不建）。返回是否建带。
    pub fn attach_band_gated(
        &mut self,
        container: Option<crate::fdf::cframe::FrameId>,
        game_type_flags: u32,
    ) -> bool {
        if game_type_flags & GAME_TYPE_FLAGS_SAVED_GAME != 0 {
            self.log
                .push(LoadingEvent::BandGateSavedGameSkipped { game_type_flags });
            return false;
        }
        self.attach_band(container);
        self.ready_observer_armed = true;
        true
    }

    /// 近战路门臂全序生产挂带（E-0287 增补 E 事实㉑＝R199「fill_band 零生产
    /// 调用点」成因定性补承，R200 接线）：会话查询门（`FUN_6f283400(&stat)`
    /// 成功形——`game_type_flags`＝`[stat+0xa0]` 显式输入承载）→
    /// `edi=~(stat+0xa0>>9)&1`（[`BAND_GATE_READ`] 0x6f2bd879-88f）≠0→
    /// **带构造填装站 [`BAND_CTOR_CALL`] 0x6f2bd92b**（站字节
    /// `e8 70 d7 02 00`→`FUN_6f2eb0a0`＝[`crate::fdf::slot55::
    /// loading_band_fill::fill_band`]）→就绪观察者注册
    /// [`OBSERVER_REG_CALL`] 0x6f2bd940（**填装后序**——站序钉值）。门拒＝
    /// 结构化拒绝（不建带/不填装/不注册），返回 `None`。
    ///
    /// 臂序形状注记（C2）：站前序 `call SetText`→`test edi,edi`→`jz +7`→
    /// `mov ecx,ebx`→call——SetText 实参域未逐句＝沿留不建模。
    ///
    /// 与 [`Self::attach_band_gated`]（R149 门形）并存：本入口为生产接线形
    /// （填装→注册序按站序；R149 形观察者随门即置位，保持不动）。
    /// `arena`/`lobby`/`params`/`l10n`/`advance`＝[`fill_band`] 契约输入面。
    #[allow(clippy::too_many_arguments)]
    pub fn attach_band_filled_gated(
        &mut self,
        arena: &mut crate::fdf::cframe::FrameArena,
        container: Option<crate::fdf::cframe::FrameId>,
        lobby: &crate::fdf::slot55::loading_band_fill::BandLobby,
        params: &crate::fdf::slot55::loading_band_fill::BandFillParams,
        l10n: &dyn Fn(&str) -> Option<String>,
        advance: &dyn Fn(char) -> f32,
        game_type_flags: u32,
    ) -> Option<crate::fdf::slot55::loading_band_fill::FillReport> {
        // 门（EV2 事实⑫ bit9＝存档局位；与 ~(flags>>9)&1≠0 同谓词）。
        if game_type_flags & GAME_TYPE_FLAGS_SAVED_GAME != 0 {
            self.log
                .push(LoadingEvent::BandGateSavedGameSkipped { game_type_flags });
            return None;
        }
        self.attach_band(container);
        // 生产站 0x6f2bd92b：带构造＋行填装（FUN_6f2eb0a0 全序）。
        let report = {
            let band = self.band.as_mut()?;
            crate::fdf::slot55::loading_band_fill::fill_band(
                arena, band, lobby, params, l10n, advance,
            )
        };
        self.log.push(LoadingEvent::BandFilled {
            flag: report.flag,
            titles: report.titles.len(),
            rows: report.rows.len(),
        });
        // 观察者注册 0x6f2bd940（填装后序——站序钉值）。
        self.ready_observer_armed = true;
        Some(report)
    }

    /// 槽3 case0：PlayerReady 事件观察者路（EV2 事实⑬ `FUN_6f2da460` 全序）。
    ///
    /// 标识字节→`FUN_6f30e020` 换槽号（`route`＝泵记录哈希行显式输入）→去重
    /// append `+0x1d0`→`FUN_6f2e7960` 投递广播（门＝`+0x1e4` 本面旗）。带未建
    /// →结构化拒绝（事件载荷不落地）。返回是否落地。
    pub fn player_ready_event(&mut self, identifier: u8, route: &PumpRecordHashRow) -> bool {
        let Some(band) = self.band.as_mut() else {
            self.log
                .push(LoadingEvent::PlayerReadyNoBand { identifier });
            return false;
        };
        let gate = u32::from(self.loading_active);
        let slot_byte =
            crate::fdf::slot55::ready_route::convert_ready_identifier(route, identifier);
        match band.append_ready_identifier(route, identifier) {
            Some(crate::fdf::slot55::loading_band::BandEvent::ReadyDeduped { .. }) => self
                .log
                .push(LoadingEvent::PlayerReadyDeduped { slot_byte }),
            Some(_) => self
                .log
                .push(LoadingEvent::PlayerReadyAppended { slot_byte }),
            None => {}
        }
        // 投递广播（FUN_6f2e7960；带侧事件由调用方经 report 通道取）。
        let _ = band.consume_ready(gate);
        true
    }

    /// 槽11 轮询路（EV2 事实⑬ 写站 2：`FUN_6f2d82e0` 门 `+0x1e4==0`→
    /// `FUN_6f30f170`→回调逐字节读同事件载荷→同转换→同向量去重 append；无
    /// 即时投递——广播走每帧 [`LoadingBand::consume_ready`]）。门关→结构化
    /// 事件不 append。返回门是否放行。
    pub fn poll_ready_route(&mut self, identifiers: &[u8], route: &PumpRecordHashRow) -> bool {
        if self.loading_active {
            self.log.push(LoadingEvent::PollGateClosed);
            return false;
        }
        let Some(band) = self.band.as_mut() else {
            return false;
        };
        for &id in identifiers {
            let slot_byte = crate::fdf::slot55::ready_route::convert_ready_identifier(route, id);
            match band.append_ready_identifier(route, id) {
                Some(crate::fdf::slot55::loading_band::BandEvent::ReadyDeduped { .. }) => self
                    .log
                    .push(LoadingEvent::PlayerReadyDeduped { slot_byte }),
                Some(_) => self
                    .log
                    .push(LoadingEvent::PlayerReadyAppended { slot_byte }),
                None => {}
            }
        }
        true
    }

    /// 装载请求登记（E-0338 装载会话执行链；类型化记录入
    /// [`LoadingScreenRt::load_request`]，事件只记执行序标记。一次 Play 恰
    /// 一次——E-0229 面2⑤；`+0x1d0` 就绪流不受影响，EV2 事实⑬ 口径不变）。
    pub fn register_load_request(&mut self, req: LoadRequestRecord) {
        self.load_request = Some(req);
        self.log.push(LoadingEvent::LoadRequestRegistered);
    }

    /// GameStart 观察者布防（E-0338 G2：会话编排尾面板键 `0x4009007e`→
    /// 启动体注册；`game_session::loadchain::register_session_panel` 同键表
    /// 对合。布防=结构化事实，通道本体=`glue::session_channel`）。
    pub fn arm_game_start_observer(&mut self) {
        self.game_start_observer_armed = true;
        self.log.push(LoadingEvent::GameStartObserverArmed);
    }

    /// 槽55 完成尾通知 GameStart（`FUN_6f2bd430` 尾段；E-0338 G2 字节裁决
    /// 0x6f2bd9a3：`mov [ebx+0x1f4],eax; mov ecx,0x4009007e;
    /// call FUN_6f30eda0`）。`payload`＝`FUN_6f30f560()` +0x610 域显式输入
    /// （生产值源=世界相位会话柄——接线沿留，模型不造）。
    ///
    /// **边界（UNPROVEN 不猜）**：完成尾的触发条件（slot55 体哪条分支进尾段）
    /// 未逐支钉（E-0124/E-0165 消费面）——本入口为显式输入驱动，调用方按
    /// 装载会话拆除时机调用；与 case2 完成体（`FUN_6f2cdba0`）是两站，不并。
    pub fn slot55_completion_notify(&mut self, payload: u32) {
        self.log.push(LoadingEvent::GameStartNotified { payload });
    }

    /// case1：预算消费（FUN_6f2d58b0）。`now`=FUN_6f154da0() 同域显式输入；
    /// `session_loading`=FUN_6f30e910() 读数；`slot168`=+0x168 域（==4 早退）。
    ///
    /// 体内序（EV2 事实⑮＋R522·SEQ-EV2 机读三分）：注销→早退（`+0x168==4`→
    /// 合流尾 ret 1）→`+0x18c` 非零媒体预滚→remaining→主链门序——**失效路
    /// 三分**（每路恰一次投递(2)或零投递）：
    /// ①非装载中（`+0x1e4==0`→0x6f2d5933）＝块 D 直投(2)+完成体（完成体门关
    /// ＝拆布防后直尾·不二次投递不通知）；
    /// ②会话结束路（装载中·mode==0 稳定→复核段三级失效门→零延迟 arm 站
    /// 0x6f2d5996）＝`arm_wait(…, 0.0, …)`（fullscale(1)+激活链·无 timer·
    /// 无直投(2)·无完成体）；
    /// ③remaining≤0 路（装载中·会话活→复核段一 0x6f2d597c jae）＝完成体直调
    /// （跳过 case1 直投(2)·投递(2)由完成体条件门承载一次）；
    /// 装载中∧会话活∧remaining>0＝正延迟 arm 站 0x6f2d5954（等待+起 tag2
    /// 定时，不变）。
    ///
    /// 复核段 flap 微路（mode/`+0x1e4` 逐站翻转→块 D 余三入口 0x6f2d596a/
    /// 0x6f2d5985/0x6f2d598e）承单读数显式输入边界不建模（沿留域窗；R523
    /// 任务记录未决①）。
    pub fn pump_case1(&mut self, now: f32, session_loading: bool, slot168: u32) {
        self.log.push(LoadingEvent::BudgetUnregister);
        if slot168 == 4 {
            self.log.push(LoadingEvent::BudgetEarlyExit);
            return;
        }
        if self.bar_media_present {
            self.log.push(LoadingEvent::MediaPreRoll);
        }
        let elapsed = now - self.last_time;
        let remaining = self.budget - elapsed;
        // 三分 c：非装载中（主链 +0x1e4==0 je 0x6f2d5933→块 D）——case1 直投
        // (2)（push 2 站 0x6f2d59a9）+完成体（装载门关＝拆布防后直尾·单投·
        // 不通知；R522·SEQ-EV2 三分 c）。
        if !self.loading_active {
            self.log.push(LoadingEvent::FullScaleSubmitted);
            self.pump_case2(session_loading);
            return;
        }
        // 三分 a：会话结束路（装载中·mode==0 稳定——复核段三级失效门后落零
        // 延迟 arm 站 0x6f2d5996 [esp]=eax=0；块 C 机读无投递(2)无完成体；
        // R522·SEQ-EV2 三分 a）。
        if !session_loading {
            self.log.push(LoadingEvent::BudgetWait { remaining_ms: 0 });
            let _ = arm_wait(self.loading_active, slot168, 0.0, now);
            return;
        }
        if remaining > 0.0 {
            // 正延迟支（0x6f2d5954）：等待+起 tag2 定时（EV2 事实⑮不变）。
            self.log.push(LoadingEvent::BudgetWait {
                remaining_ms: (remaining * 1000.0) as i64,
            });
            // arm_wait 接线（EV2 事实⑮）：起 tag2 定时＋取数记录。
            if let Some(outcome) = arm_wait(self.loading_active, slot168, remaining, now) {
                if let Some(t) = outcome.timer {
                    self.budget_timer = Some(BudgetTimer {
                        tag: t.tag,
                        armed_duration: t.armed_duration,
                        deadline: t.deadline,
                        // R520·SEQ-EV 勘正：机读 param=+0xc=0（this 是 obj 槽
                        // +0x8）——到期＝单发（FUN_6f7c0420 拆支），不重布防。
                        param_nonzero: false,
                    });
                    self.log.push(LoadingEvent::WaitTimerArmed {
                        screen: t.screen,
                        tag: t.tag,
                        armed_duration: t.armed_duration,
                        deadline_secs: t.deadline,
                    });
                }
            }
            return;
        }
        // 三分 b：remaining≤0 路（装载中·会话活——复核段一 comiss 反序
        // 0x6f2d5978/jae 0x6f2d597c→完成体直调 0x6f2d59ae＝跳过 case1 直投
        // (2)；投递(2)由完成体条件门承载一次；R522·SEQ-EV2 三分 b）。
        self.pump_case2(session_loading);
    }

    /// 预算定时器到期（EV2 事实⑮ case2 触发源）：到期 thunk `FUN_6f7c0560`
    /// `cmp [edx+0xc],0`：param==0→`FUN_6f7c0420` 拆支＝单发（R520·SEQ-EV
    /// 勘正——case1 机读 param=0，本臂恒此支）；param≠0→重布防
    /// `FUN_6f7c0500`。随后 obj 槽3（vt+0xc）收事件{+8=tag,+0x10=delay}→
    /// case2（完成体；其内亦先 `FUN_6f7c0420`＝双拆幂等）。
    ///
    /// `session_loading`＝到期时刻 `FUN_6f30e910()` 读数（完成体 mode 门显式
    /// 输入——R522·SEQ-EV2 tcomplete 门序：装载门→mode 门）。
    pub fn budget_timer_expired(&mut self, session_loading: bool) {
        let (tag, delay) = match self.budget_timer {
            Some(t) => (t.tag, t.armed_duration),
            None => (2, 0.0),
        };
        if self.budget_timer.as_ref().is_some_and(|t| t.param_nonzero) {
            self.log.push(LoadingEvent::TimerRearmed { tag, delay });
        } else {
            // param==0：thunk 拆支（FUN_6f7c0420）＝单发定时器。
            self.log.push(LoadingEvent::TimerDisarmed);
        }
        self.log
            .push(LoadingEvent::KeyEventDelivered { tag, delay });
        self.pump_case2(session_loading);
    }

    /// case2：完成体（FUN_6f2cdba0——拆布防+条件满标度+完成通知）。
    ///
    /// **条件门两段**（R522·SEQ-EV2 tcomplete 门序 join：拆布防→装载门→
    /// mode 门→投递(2)→通知）：装载门＝`+0x1e4`（[`LoadingScreenRt::
    /// loading_active`]）→mode 门＝`FUN_6f30e910()!=0`（`session_loading`
    /// 显式输入）——两门皆过→满标度投递(2)＋通知（`FUN_6f30ecf0`）；门关＝
    /// 拆布防后直尾·不二次投递不通知（R522 三分 c 机读），完成态仍置位
    /// （本体已执行）。`session_loading`＝完成体执行时刻读数（case1 三分路
    /// 传本臂读数；case2 到期路传到期时刻读数）。
    ///
    /// **双投机械形注记撤销**（R522·SEQ-EV2 勘正）：case1 失效路三分各恰
    /// 一次投递(2)——旧「case1 直投+完成体复投」双投读法随旧 else 支一并
    /// 撤销（历史节原文不回改）。
    pub fn pump_case2(&mut self, session_loading: bool) {
        // 拆布防（FUN_6f7c0420；tcomplete 门序第一站）。
        self.log.push(LoadingEvent::TimerDisarmed);
        // 条件门两段：装载门→mode 门→投递(2)→通知（门关＝直尾）。
        if self.loading_active && session_loading {
            self.log.push(LoadingEvent::FullScaleSubmitted);
            self.log.push(LoadingEvent::Completed);
        }
        self.budget_timer = None;
        self.completed = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 槽55 算式钉值（E-0238⑦）。
    #[test]
    fn budget_formula_pins() {
        // 空：3.0。
        assert_eq!(budget_from_texts(&[]), 3.0);
        // 单文本 10 字符：10×0.1+3.0=4.0。
        assert_eq!(budget_from_texts(&["0123456789"]), 4.0);
        // 钳 300：Σ≥2970 字符。
        let big = vec!["x"; 4000];
        assert_eq!(budget_from_texts(&big), 300.0);
    }

    /// case0 观察者路：换槽号→去重 append→投递（EV2 事实⑬；转换向量复用
    /// ready_route 单源自检，此处钉面级序）。
    #[test]
    fn player_ready_route_order() {
        let mut rt = LoadingScreenRt::new(3.0);
        let mut arena = crate::fdf::cframe::FrameArena::new();
        let c = arena.frame_new(
            None,
            0,
            0,
            crate::fdf::cframe::targets::CFRAME_VT_MAIN,
            crate::fdf::cframe::targets::CFRAME_VT_SUB,
            None,
        );
        rt.attach_band(Some(c));
        let route = PumpRecordHashRow::initialized(true, &[(0, 3)]);
        assert!(rt.player_ready_event(0, &route));
        assert_eq!(
            rt.log.first(),
            Some(&LoadingEvent::PlayerReadyAppended { slot_byte: 3 }),
            "换槽号后 append"
        );
        // 同事件再投：去重幂等（双路由不重复 append）。
        assert!(rt.player_ready_event(0, &route));
        assert_eq!(
            rt.log.get(1),
            Some(&LoadingEvent::PlayerReadyDeduped { slot_byte: 3 }),
        );
        // 带未建：结构化拒绝。
        let mut rt2 = LoadingScreenRt::new(3.0);
        assert!(!rt2.player_ready_event(4, &route));
        assert_eq!(
            rt2.log.first(),
            Some(&LoadingEvent::PlayerReadyNoBand { identifier: 4 }),
        );
    }

    /// 槽11 轮询路门（`+0x1e4==0` 才 append；无即时投递）。
    #[test]
    fn poll_route_gate() {
        let mut rt = LoadingScreenRt::new(3.0);
        let mut arena = crate::fdf::cframe::FrameArena::new();
        let c = arena.frame_new(
            None,
            0,
            0,
            crate::fdf::cframe::targets::CFRAME_VT_MAIN,
            crate::fdf::cframe::targets::CFRAME_VT_SUB,
            None,
        );
        rt.attach_band(Some(c));
        let route = PumpRecordHashRow::uninitialized(true);
        assert!(rt.poll_ready_route(&[3, 3, 5], &route));
        let appends = rt
            .log
            .iter()
            .filter(|e| matches!(e, LoadingEvent::PlayerReadyAppended { .. }))
            .count();
        let dedups = rt
            .log
            .iter()
            .filter(|e| matches!(e, LoadingEvent::PlayerReadyDeduped { .. }))
            .count();
        assert_eq!((appends, dedups), (2, 1), "3/5 append、重复 3 去重");
        let band = rt.band.as_ref().unwrap();
        assert_eq!(band.ready_count(), 2);
        assert_eq!(band.cursor, 0, "轮询路无即时投递");
        // 门关：不 append。
        rt.loading_active = true;
        assert!(!rt.poll_ready_route(&[7], &route));
        assert!(matches!(rt.log.last(), Some(LoadingEvent::PollGateClosed)));
        assert_eq!(rt.band.as_ref().unwrap().ready_count(), 2);
    }

    /// 带门（EV2 事实⑫：bit9 存档局位拒建＋观察者注册态同门）。
    #[test]
    fn band_gate_saved_game() {
        let mut rt = LoadingScreenRt::new(3.0);
        assert!(!rt.attach_band_gated(None, 0x200));
        assert!(matches!(
            rt.log.last(),
            Some(LoadingEvent::BandGateSavedGameSkipped {
                game_type_flags: 0x200
            })
        ));
        assert!(rt.band.is_none());
        assert!(!rt.ready_observer_armed);
        assert!(rt.attach_band_gated(None, 0x0));
        assert!(rt.band.is_some());
        assert!(rt.ready_observer_armed, "带门过→注册观察者态");
    }

    /// case1 三支＋失效路三分（R522·SEQ-EV2 机读三分·每路恰一次投递(2)或
    /// 零投递）。
    #[test]
    fn budget_tick_branches() {
        // ① +0x168==4 早退（注销后零动作；预滚在早退支之后不入）。
        let mut rt = LoadingScreenRt::new(10.0);
        rt.bar_media_present = true;
        rt.pump_case1(0.0, true, 4);
        assert!(matches!(rt.log.last(), Some(LoadingEvent::BudgetEarlyExit)));
        assert!(!rt.completed);
        // ② 装载中 remaining>0 → 预滚（+0x18c 非零）→等待→arm_wait 取数
        // （正延迟支 0x6f2d5954，不变）。
        let mut rt = LoadingScreenRt::new(10.0);
        rt.bar_media_present = true;
        rt.last_time = 0.0;
        rt.loading_active = true;
        rt.pump_case1(4.0, true, 0);
        let tail: Vec<_> = rt.log.iter().rev().take(2).collect();
        assert!(matches!(
            tail[1],
            LoadingEvent::BudgetWait { remaining_ms: 6000 }
        ));
        assert!(
            matches!(
                tail[0],
                LoadingEvent::WaitTimerArmed {
                    screen: 1,
                    tag: 2,
                    armed_duration: 6.0,
                    ..
                }
            ),
            "EV2 事实⑮：tag2 定时取数记录（R520·SEQ-EV 屏绑定 screen=1）"
        );
        assert_eq!(
            rt.budget_timer,
            Some(BudgetTimer {
                tag: 2,
                armed_duration: 6.0,
                deadline: 10.0,
                // R520·SEQ-EV 勘正：机读 param=+0xc=0（单发）。
                param_nonzero: false
            })
        );
        assert!(!rt.completed);
        // ③ 三分 b：remaining≤0（装载中·会话活）→完成体直调＝跳过 case1
        // 直投(2)（0x6f2d597c jae→0x6f2d59ae）；投递(2)由完成体条件门承载
        // 一次（TimerDisarmed→FullScale→Completed）。
        rt.pump_case1(11.0, true, 0);
        assert!(rt.completed);
        let tail: Vec<_> = rt.log.iter().rev().take(3).collect();
        assert!(matches!(tail[0], LoadingEvent::Completed));
        assert!(matches!(tail[1], LoadingEvent::FullScaleSubmitted));
        assert!(matches!(tail[2], LoadingEvent::TimerDisarmed));
        assert_eq!(
            rt.log
                .iter()
                .filter(|e| matches!(e, LoadingEvent::FullScaleSubmitted))
                .count(),
            1,
            "三分 b 单投（R522·SEQ-EV2：直投(2)位移到完成体内）"
        );
        // ④ 三分 a：会话结束路（装载中·mode==0 稳定）→零延迟 arm（0x6f2d5996
        // ＝FUN_6f2ed9d0(0)：fullscale(1)+激活链·无 timer·无直投(2)·无完成体
        // ——块 C 机读，R522·SEQ-EV2）。
        let mut rt2 = LoadingScreenRt::new(300.0);
        rt2.loading_active = true;
        rt2.pump_case1(0.0, false, 0);
        assert!(!rt2.completed, "会话结束路不调完成体");
        assert_eq!(
            rt2.log
                .iter()
                .filter(|e| matches!(e, LoadingEvent::FullScaleSubmitted))
                .count(),
            0,
            "会话结束路无满标度(2)（fullscale(1)≠投递(2)）"
        );
        assert_eq!(
            rt2.log.last(),
            Some(&LoadingEvent::BudgetWait { remaining_ms: 0 }),
            "零延迟 arm 站记录（[esp]=eax=0）"
        );
        assert!(
            !rt2.log
                .iter()
                .any(|e| matches!(e, LoadingEvent::WaitTimerArmed { .. })),
            "comiss 0x6f2eda0a jae＝不建 timer"
        );
        assert!(rt2.budget_timer.is_none());
        // ⑤ 三分 c：非装载中→块 D 直投(2)+完成体（完成体装载门关＝拆布防后
        // 直尾·不二次投递不通知；R522·SEQ-EV2）。
        let mut rt3 = LoadingScreenRt::new(3.0);
        rt3.pump_case1(1.0, true, 0);
        assert!(rt3.completed);
        assert_eq!(
            rt3.log
                .iter()
                .filter(|e| matches!(e, LoadingEvent::FullScaleSubmitted))
                .count(),
            1,
            "非装载中路单投（完成体门关不复投）"
        );
        assert!(
            !rt3.log.iter().any(|e| matches!(e, LoadingEvent::Completed)),
            "完成体门关＝不通知（FUN_6f30ecf0 门后站）"
        );
        assert_eq!(
            rt3.log.last(),
            Some(&LoadingEvent::TimerDisarmed),
            "直尾＝拆布防后无门后站"
        );
        // ⑥ 媒体缺席（+0x18c=0）：无预滚事件。
        let mut rt4 = LoadingScreenRt::new(10.0);
        rt4.loading_active = true;
        rt4.pump_case1(1.0, true, 0);
        assert!(!rt4
            .log
            .iter()
            .any(|e| matches!(e, LoadingEvent::MediaPreRoll)));
    }

    /// case2 到期触发源（EV2 事实⑮＋R520·SEQ-EV 勘正：case1 机读 param=0→
    /// thunk `cmp [edx+0xc],0`==0→FUN_6f7c0420 拆支＝单发——零重布防；随后
    /// 事件投递→完成体（tcomplete 门序：拆布防→装载门→mode 门→投递(2)→
    /// 通知——R522·SEQ-EV2；门关形 V6/V8 同测）。
    #[test]
    fn budget_timer_expiry_case2() {
        let mut rt = LoadingScreenRt::new(10.0);
        rt.last_time = 0.0;
        rt.loading_active = true;
        rt.pump_case1(4.0, true, 0);
        assert!(rt.budget_timer.is_some());
        // 到期（会话活）：param=0→拆支（单发·无 TimerRearmed）→事件投递→
        // 完成体（拆布防→装载门→mode 门→投递(2)→通知）。
        rt.budget_timer_expired(true);
        let idx_disarm = rt
            .log
            .iter()
            .position(|e| matches!(e, LoadingEvent::TimerDisarmed))
            .expect("thunk 拆支记录（param=0 单发）");
        assert!(
            matches!(
                rt.log[idx_disarm + 1],
                LoadingEvent::KeyEventDelivered { tag: 2, delay: 6.0 }
            ),
            "拆支后紧接事件投递"
        );
        assert!(
            !rt.log
                .iter()
                .any(|e| matches!(e, LoadingEvent::TimerRearmed { .. })),
            "param=0⇒零重布防（R520·SEQ-EV 勘正）"
        );
        assert!(matches!(rt.log.last(), Some(LoadingEvent::Completed)));
        assert!(rt.completed);
        assert_eq!(rt.budget_timer, None, "完成体拆布防");
        // 双拆幂等形状：thunk 拆支＋完成体拆布防＝恰两条 TimerDisarmed。
        assert_eq!(
            rt.log
                .iter()
                .filter(|e| matches!(e, LoadingEvent::TimerDisarmed))
                .count(),
            2,
            "thunk 拆支＋完成体拆布防（产品链一致）"
        );
        // 装载中∧会话活：完成体门两段皆过＝单投。
        assert_eq!(
            rt.log
                .iter()
                .filter(|e| matches!(e, LoadingEvent::FullScaleSubmitted))
                .count(),
            1,
            "case2 到期路单投（R522·SEQ-EV2）"
        );
        // V6 mode 门关（会话结束于等待期）：完成体门关＝拆布防后直尾——
        // 不投递(2)不通知，完成态仍置位（本体已执行）。
        let mut rt2 = LoadingScreenRt::new(10.0);
        rt2.last_time = 0.0;
        rt2.loading_active = true;
        rt2.pump_case1(4.0, true, 0);
        assert!(rt2.budget_timer.is_some());
        rt2.budget_timer_expired(false);
        assert!(rt2.completed, "完成体已执行（完成态不受门影响）");
        assert_eq!(rt2.budget_timer, None);
        assert_eq!(
            rt2.log
                .iter()
                .filter(|e| matches!(e, LoadingEvent::TimerDisarmed))
                .count(),
            2,
            "双拆仍幂等（拆布防在门外）"
        );
        assert_eq!(
            rt2.log
                .iter()
                .filter(|e| matches!(e, LoadingEvent::FullScaleSubmitted))
                .count(),
            0,
            "mode 门关＝不投递(2)"
        );
        assert!(
            !rt2.log.iter().any(|e| matches!(e, LoadingEvent::Completed)),
            "mode 门关＝不通知"
        );
        // V7/V8 case2 直达路双门形：门开＝单投+通知；门关（装载门）＝直尾。
        let mut rt3 = LoadingScreenRt::new(3.0);
        rt3.loading_active = true;
        rt3.pump_case2(true);
        assert_eq!(
            rt3.log
                .iter()
                .filter(|e| matches!(e, LoadingEvent::FullScaleSubmitted))
                .count(),
            1,
            "case2 直达门开=单投"
        );
        assert!(matches!(rt3.log.last(), Some(LoadingEvent::Completed)));
        let mut rt4 = LoadingScreenRt::new(3.0);
        rt4.pump_case2(true);
        assert_eq!(
            rt4.log
                .iter()
                .filter(|e| matches!(e, LoadingEvent::FullScaleSubmitted))
                .count(),
            0,
            "case2 直达门关（装载门）＝不投递"
        );
        assert!(
            !rt4.log.iter().any(|e| matches!(e, LoadingEvent::Completed)),
            "case2 直达门关＝不通知"
        );
        assert!(rt4.completed);
    }

    /// R520·SEQ-EV 屏绑定钉值＋case1 双 arm 站常量钉（V5）＋零延迟承载形
    /// （V2）＋跨源对合（CLOADING_SLOT3_VT_CELL 槽3 值＝SCREEN_EVENTS[1].
    /// slot3_va 单源同值）。
    #[test]
    fn arm_wait_screen_binding_and_dual_arm_sites() {
        // 常量钉值（e0271 增补·SEQ-EV 机械转录）。
        assert_eq!(CASE1_ARM_SITE_POSITIVE_DELAY, 0x6f2d_5954, "正延迟支站");
        assert_eq!(CASE1_ARM_SITE_ZERO_DELAY, 0x6f2d_5996, "零延迟支站");
        assert_eq!(
            CASE1_REMAINING_GATE_ADDR, 0x6f95_0d84,
            "remaining>0 门常量址"
        );
        assert_eq!(
            ARM_STATION_WINDOW,
            (0x6f2e_da0c, 0x6f2e_da1d),
            "arm 站窗（栈构 12B）"
        );
        assert_eq!(CLOADING_MAIN_VT, 0x6f98_36d0, "CLoading 主 vt");
        assert_eq!(CLOADING_SLOT3_VT_CELL, 0x6f98_36dc, "vt+0xc 槽3 存放位");
        assert_eq!(ARM_WAIT_SCREEN, 1, "屏绑定＝屏 1");
        // 跨源对合：obj vt+0xc 槽3 值（机读 0x6f2d1f00）＝SCREEN_EVENTS[1].
        // slot3_va 单源同值（obj 槽即屏＝屏绑定合法化锚）。
        assert_eq!(
            crate::glue::events::SCREEN_EVENTS[1].slot3_va,
            0x6f2d_1f00,
            "SCREEN_EVENTS[1] 槽3 既档"
        );
        assert_eq!(
            crate::glue::events::SCREEN_EVENTS[1].class,
            "CLoading",
            "obj=CLoading＝SCREEN_EVENTS[1]"
        );
        // V1 正延迟形：screen=1 随表（evtrt CaseTimer 字段序同名位）。
        let out = arm_wait(true, 1, 5.0, 100.0).expect("双门过");
        assert_eq!(
            out.timer,
            Some(ArmTimer {
                screen: ARM_WAIT_SCREEN,
                tag: 2,
                armed_duration: 5.0,
                deadline: 105.0
            })
        );
        // V2 零延迟承载形（0x6f2d5996 支）：三步激活链照跑、定时器不建。
        let zero = arm_wait(true, 1, 0.0, 100.0).expect("零延迟 arm＝激活链照跑");
        assert_eq!(zero.steps.len(), 3);
        assert_eq!(zero.timer, None, "comiss 门 jae＝不建柄");
        let neg = arm_wait(true, 1, -1.5, 100.0).expect("负延迟同形");
        assert_eq!(neg.timer, None);
    }

    /// 装载请求登记/GameStart 布防与完成尾通知不入就绪流（EV2 事实⑬ 口径在
    /// 类型化链下不变；E-0338 G2 完成尾显式输入驱动）。
    #[test]
    fn load_request_stays_out_of_stream() {
        let mut rt = LoadingScreenRt::new(3.0);
        rt.register_load_request(LoadRequestRecord {
            map_path: "Maps\\X.w3x".into(),
            flags: 0x200,
            adv_flags: 0,
        });
        assert_eq!(
            rt.load_request.as_ref().map(|r| r.map_path.as_str()),
            Some("Maps\\X.w3x")
        );
        assert!(matches!(
            rt.log.last(),
            Some(LoadingEvent::LoadRequestRegistered)
        ));
        rt.arm_game_start_observer();
        assert!(rt.game_start_observer_armed);
        rt.slot55_completion_notify(0x610);
        assert!(matches!(
            rt.log.last(),
            Some(&LoadingEvent::GameStartNotified { payload: 0x610 })
        ));
        assert!(rt.band.is_none() || rt.band.as_ref().unwrap().ready_count() == 0);
    }
}
