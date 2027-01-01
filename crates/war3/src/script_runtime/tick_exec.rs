//! GameTick 执行域——JASS/Trigger/Timer 三面真实消费链接线
//! （E-0231 事实G/J/K+E-0211 增补P/Q 消费，2026-11-16 刀2，纯消费零新取证）。
//!
//! **执行链（每一环证据闭合，全锚）**：
//! JASS 脚本 0x15 native（[`TickExecCore`] 桥）→ CreateTrigger/
//! TriggerAddAction（E-0211 增补M 对象域）→ TriggerRegisterTimerEvent
//! （FUN_6f25cce0→FUN_6f0437e0(timeout,**0x80204**,trigger,periodic,0)=源
//! 代理订阅原语——增补P M②）/CreateTimer/TimerStart（FUN_6f22c070 双通道：
//! handlerFunc 登记+[timer+0x44] 排程+**0x80204 自订阅**——E-0231 事实K）→
//! 族1 节点（due=now+timeout、periodic=bit0、[node+0x18]=分发站宿主）→
//! **GameTick 泵** [`TickExecDomain::on_game_tick`]（桩 FUN_6f34d430→门
//! FUN_6f02efc0 `[DAT_6fbb82bc+0x38]==0`→四步 walker→步进体四族同形→
//! 族1 fire 体 FUN_6f0370f0 `[node+0x18] vt+0xc 槽3`——E-0231 事实G/J、
//! walker 定谳=E-0211 增补Q）→ 分发站 FUN_6f27b0b0（ctx 四压
//! {2,4,**5=源句柄**,6=键−0x80200}）→ 点火体 FUN_6f27c020（++→+0x64 kind
//! 门→聚合器→TEST→++→动作环）→ 条件聚合（M① 真执行——见
//! [`crate::script_runtime::trigger_host::TriggerHost::aggregate`]）→
//! 动作环 FUN_6f27a5e0（链表走序+虚调槽 7 同步执行+返回值不收集——M④）→
//! JASS 函数经**帧栈**（0x16/0x27/0x08——增补L）真实执行（每调用独立
//! op 预算=FUN_6f7f1a20 调用局部计数同形）；动作内 GetExpiredTimer 经
//! **ctx 槽 5 读回**（0x6f1e2410 双路的会话参槽路——E-0231 事实K）。
//!
//! **注册族 21 全桥（增补P M②）**：其余 20 名走 registry 注册链 ①型门/
//! ③值域门（枚举实参位按 NATIVE_TABLE 签名机械定位——`enum_arg_index`）/
//! ⑤记录，返回 Hevent 句柄（`FUN_6f2651d0` 产品面=基+注册序）；②④步源
//! 对象挂接（`FUN_6f0437e0` 源 vt 槽2——源域未建模）不实现=注册记录形。
//! GameStateEvent 固定键 0x80268（E-0231 §8：VM 写监视回调 B 激发）与
//! TimerEvent 0x80204 同构配对；其余对象参数族键=源侧对象。分发仍
//! **只显式**（无自主触发面）；TriggerExecuteWait 与 TriggerExecute 同体
//! （wait 位参落 [会话+0x6c]，消费方 FUN_6f27a190 未逐=沿留）。
//!
//! **无独立 JASS tick 执行站**（E-0231 事实K 四问之二定谳）——本域即该
//! 结论的产品承载：定时器执行完全骑 GameTick→四族→族1 fire 链。
//!
//! **红线沿守**：泵只被显式调用（tick_runtime/world_entry 接线=下一窗，
//! 本窗文件白名单不含）；族2/3/4=非 JASS 面（WS3 勘误定名：族2=Relation
//! main／族3=Behavior main／族4=PrMaps Optimizer，族1=外部指针槽队列——
//! E-0231 增补（WSIM-EV）§WS3——形状记账不执行）；未支持 native 一律结构化 [`NativeUnsupported`]（禁
//! 静默 0 槽）；playability/不可玩审计不因本域翻真。
//!
//! **读数边界（引擎侧写方未证——显式输入不推导）**：`gate_open`=[管理器
//! +0x38]==0、`paused`=[族对象+0x4c]&1、`now`=族 +0x48 值源（秒域——
//! GameTick 载荷同域，worldclock::PAYLOAD_SCALE 单位族）；分发站源有效
//! 性门（`[[源+0xc]+0x28]&[+0x24]==0xffffffff`）=本域注册源在档即 true。

//! **Convert* 恒等族+CreateGroup（E-0211 增补T/U，2026-11-16）**：块
//! 0x6f1db6d0..0x6f1db9f0 连续 44 native 全域 `return param_1`（字节形
//! `55 8B EC 8B 45 08 5D C3` ×0x10 对齐+44 伪码全等）——枚举句柄值=实参
//! 整值（无界检查=如实转录）；CreateGroup=池对象+FUN_6f2651d0 注册的产品
//! 句柄。解锁〈init〉全局常量带（common.j 33 名 Convert 引用面+blizzard.j
//! bj_lastCreatedGroup）——Booty Bay 〈init〉结构化停（ConvertPlayerColor）
//! 解除。

//! **触发器事件 journal+回放（2026-11-16 刀16 触发器事件源班）**：执行域
//! =事件链唯一落档点——注册（注册链⑤ Hevent）/族1 监听挂载（FUN_6f0437e0
//! 双通道）/GameTick 泵入口（门/暂停/时刻读数）/族 fire（四族到期序）/
//! 分发站逐门/动作环逐条（fire 通路+TimerStart handlerFunc 通路+0x15 尾
//! 嵌套重入排空）/宿主按名运行——[`TriggerJournalEntry`] 单调 seq 逐边；
//! [`replay`] 输入带（宿主运行+泵读数全显式=不自驱沿守）同程序同带 ⇒ 同
//! journal=回放确定性断言面。**顺序纪律只按证据序**：族最小堆（到期时刻
//! [node+4]+注册序 [node+0x14] 平键——E-0231 事实J）+动作添加序——不以
//! JASS API 名序断言。源侧三态登记档=[`crate::world_events::trigger_sources`]
//! （TimerEvent=唯一 Closed 源；GameState/GameEvent/玩家/对话域=Pending
//! 无自主激发；单位/区域/交互域=Unsupported 红线）。

//! **config/main 体面十一名（E-0211 增补V，2026-11-16 JASS native 扩展刀）**：
//! 宿主单例 DAT_6fbe4238 五体共域定谳（+0x30 地图信息对象〔name@+0x4/
//! description@+0x10/placement@+0x48 byte〕/+0x44 玩家数 dword 直写/
//! +0x58 玩家槽数组/+0x98 队伍数组子域〔FUN_6f1cbb20 重定尺寸器〕/起始
//! 位置记录 host+index*0x2c〔x@+0xac/y@+0xb0/已定义旗@+0xd0〕）；Player=
//! 槽表读（无门）+FUN_6f1c3200（句柄表惰建 getter）+**FUN_6f2651d0 幂等
//! 句柄注册**（哈希查同对象返既有句柄——同槽恒同句柄；引擎句柄值基=
//! 0x100000，产品=身份分域基维持）；GetCameraMargin=偏好 int
//! ("CameraMargins",left/right/top/bottom,缺省 0)×128.0（四键串带读
//! 0x6f967050 定谳+跳表四项+常量 0x6f95d80c=128.0f；t>3 default 臂 EAX=0
//! →0.0）；SetCameraBounds=8 输入浮点记录面（四角变换 FUN_6f347ae0→
//! FUN_6f347b80=**运行期角度矩阵覆写**〔DAT_6fb696f8=π/2−θ_运行期〕
//! 静态不可折算——min/max 折叠沿留）；SetDayNightModels/SetMapMusic=
//! 呈现域记录面（FUN_6f366f10 光照回调族/FUN_6f33ce60=DAT_6fbe5d80
//! fadeRate 直写+播放链 E-0129 域——运行期域不建模；SetMapMusic
//! random≠0→fade 位型 0xFFFFFFFF〔asm CMOVNZ〕）。Booty Bay e2e 停点：
//! config SetMapName→**SetPlayerStartLocation@0x6f1f6300**
//! （SetPlayerSlotAvailable 不在 1291 表=负观察）；main GetCameraMargin→
//! SetCameraBounds/SetDayNightModels 全量执行后停 **CreateMIDISound@
//! 0x6f1de400**（blizzard.j `SetAmbientDaySound` 包装函数内首个表内
//! native——BJ 函数非 native 面；SetMapMusic 其后未及）。

//! **InitBlizzard 四族容器（E-0245 消费，2026-11-17 写码窗）**：联盟域=
//! 玩家+0x38 域根→+0x38+type·0x10 CAgentPtr 单元→对象+0x78 位掩码（写位
//! 原语携旧值释放；type∈{5,9} 聚合重建+type∈{0,6,7} 特例支=界外依赖登记
//! 不实现）；槽状态双读 +0x270/+0x268（fail=5）+SetPlayerState {0xf,0x10}×10
//! 与 {1,2}×10+10⁷ 钳；Rect=min/max 折叠+{+0x24..+0x30} 四读（miss 0.0）；
//! Force=域代理 +0x78 位掩码容器+清零重建枚举（槽状态门；null 过滤器免疫；
//! 过滤式经 is-a `bExp` 门置空全收、无叶臂内精确求值、含叶 VM 在场逐候选同步
//! 调码〔`native/nested.rs` 续体通道〕、无 VM 在场结构化拒）；Filter=code-id 缓存（E-0211S 同表
//! 二次互证）+每次新实例新句柄；科技 GetOrAdd+[记录+0x18]+零科技缺省
//! false；四读侧 gamespeed host+0x30+0x47/雾 host+0x34+0x14·0x10/version
//! [0x6fb592f0] 静态 -1 如实。Booty Bay main 推进：
//! SetPlayerAlliance@0x6f1f6030→联盟域/Filter×7/Force×17 执行后**码 6 退**
//! （ForceEnumPlayers(ALL_PLAYERS,null) 的 null 字面量实参压栈被 0x13 槽
//! 有效性门拒——K⑥ NodeNull 语境型注入方未决=消费发现的第十项界外依赖；
//! melee 动作体传递面 272 调用/71 名在消费闭包扫描在档——K⑥ 补证后解锁）。

//! **E-0253 首批消费·世界成型（2026-11-17 P2 写码班线B）**：melee 71 名
//! 契约表首批核心子集落桥——①世界成型面：CreateUnit 记录面升级=世界单位集
//! （+removed 旗=RemoveUnit 记录形/能力记录域=UnitAddAbility 查重门+
//! UnitMakeAbilityPermanent +0x38 计数）+CreateUnitAtLoc 薄包装+location 容器
//! 新分域（LOCATION_HANDLE_BASE——Location{+0x24,+0x28}/GetLocationX·Y/
//! GetUnitLoc/GetStartLocationLoc 四产生/读侧）；②资源域对偶：GetPlayerState
//! 值域门 <0x1a+÷10 {1,2,0xf,0x10}（写×10/读÷10 三站同约定）；③开局位族：
//! GetPlayerStartLocation(+0x274)/GetStartLocationX·Y·Loc（i>0xb 门+
//! [host+0xac+i*0x2c]）；④玩家杂读：GetPlayerRace(+0x260，miss→1)/
//! GetLocalPlayer(word[host+0x2a]，⑮张力沿引)/IsMapFlagSet([host+0x30]+0x38)/
//! GetPlayerTechMaxAllowed(miss 0，全局上限折叠沿留)；⑤沿留记录面：
//! SetCameraPosition·QuickPosition/Preloader/GetLocalizedString(miss→null)/
//! CreateTimerDialog(null timer 收纳)/TimerDialogSetTitle。
//! **沿留 Unsupported（禁静默）**：GroupEnumUnitsInRange·OfLoc/ForGroup/
//! DestroyGroup（E-0253 未决③枚举核+vt+0x5c 槽族）+Atan2/Cos/Sin（软浮点
//! 核沿留）+71 名闭包外回调体 natives（GetEnumUnit/IsUnitType/
//! DistanceBetweenPoints/RemoveLocation）——Booty Bay melee 链新停点=
//! GroupEnumUnitsInRange（MeleeClearNearbyUnits 首查）。**main 码 1=真空
//! 完成**（TriggerEvaluate 零条件 kind-0=false→melee 触发器未武装——P③
//! kind↔ctor 写值映射未证沿守；melee 动作体=宿主 run_named 显式推进面，
//! 实证与登记见 .zcode/plans/dev-p2-melee-world-e0253-20261117.md）。

//! **E-0253 U-B6 世界成型消费刀（2026-11-17 W2 线D，纯消费零新 job）**：
//! 脚本造单位落世界——`create_unit_world` 单一源补登记第三源实体
//! （[`crate::entity_store::EntityStore::instantiate_script_unit`]，源=
//! [`crate::world_entities::EntitySource::ScriptUnit`]——JASS 工厂调用面，
//! 与 w3u/doo 两源另立面不混同）；放置事实五域（handle/owner/x/y/face）=
//! [`crate::world_entities::ScriptUnitFacts`] 契约级直证（E-0250 C1）。仓=
//! 落世界放置账本（每调用每实例）；活性集口径仍=removed 旗行（引擎移除
//! 写方⑨沿留=记录形）。objdb 有效定义快照未集成=沿留（U-D1）；世界侧
//! （WorldStateSnapshot/world_runtime）消费落世界仓=独立窗（U-D3）。

use std::collections::BTreeMap;

use crate::script_runtime::trigger_events::TriggerEventRegistry;
use crate::script_runtime::trigger_host::TriggerHost;
use crate::script_runtime::variable_events::{GameStateEventRegistry, GameStateStore};
use crate::tick_consumers::{ExpiredTimerRegistration, TimerDomain};
use crate::world_runtime::world_sim_sub::prmaps_patrol::{PatrolEntities, PrMapsPatrol};

mod access;
/// 域层触发器 realm（E-0211 增补Z：fire 条件函数同步调码＋槽 2 窗口）。
mod boolexpr_eval;
mod chat;
mod events;
mod journal;
mod native;
/// WSIM 池域 (l) 伴队 → tick 域执行位接线（E-0231 §WS10/WS12/WS3 消费；
/// TICK-HOOK-W 接线窗）。
mod pool_fire;
/// 售卖单位购买执行域（'Aneu' 售表＋事件核 `FUN_6f407f90` 站序；E-0256
/// 增补十/十一 dump 消费；DOTA-PURCHASE-W 2026-12-17）。
mod purchase;
mod records;
/// 区域检测结果→enter/leave 事件→trigger 执行域接线（E-0267 消费；
/// REGION-EVENT-W 接线刀）。
mod region_wire;
mod runtime;
/// E-0342 `FUN_6f282510` 槽状态装填产品投影（9B 槽记录带→MapHostState）。
mod slot_record_band;
mod state;

pub use chat::{PlayerChatDispatch, PlayerChatError, PlayerChatReport};
pub use events::{
    ConstructEmissionReport, DeathBucket, DeathEmissionReport, DeathKeyReport,
    InteractionEmissionReport, ItemBucket, ItemEmissionReport, ItemKeyReport, PayloadKeyReport,
    RegionEmissionReport, RegionKeyReport, UnitInteractionKind, KEY_PLAYER_UNIT_ATTACKED,
    KEY_PLAYER_UNIT_CONSTRUCT_FINISH, KEY_PLAYER_UNIT_RESCUED, KEY_UNIT_ATTACKED,
    KEY_UNIT_CONSTRUCT_FINISH, KEY_UNIT_RESCUED,
};
pub use journal::{replay, ReplayStep, TriggerJournalEntry, TriggerJournalOp};
pub use native::blight_goldmine::{
    BASE_CREATE_SITE, BASE_MINE_ID, BASE_MINE_SLOT, BODY_BYTES, CALL_SITES_6F1DD900,
    FN_ABILITY_KEY_BUILD, FN_ABILITY_RECORD_FIND, FN_HAUNTED_LINK, FN_PLAYER_RESOLVE,
    HAUNTED_CREATE_SITE, HAUNTED_MINE_ID, HIDE_BASE_SITE, RAW_WINDOW_BYTES, VT_SLOT_HIDE,
};
pub(crate) use native::collections::{
    FilterVerdict, ForceEnumStation, ForceFinish, GroupEnumStation, GroupFinish,
};
pub(crate) use native::nested::{EnumStation, FireStation, Gate};
pub use native::units::{
    GuardChainRecord, GuardFlagsWalkRecord, GuardRefreshRecord, GuardRegistrationRecord,
    OwnerChangeEvent, OwnerTransferRecord,
};
pub use native::{is_convert_identity, sig_argc, sig_ret, CONVERT_BLOCK_HI, CONVERT_BLOCK_LO};
pub use pool_fire::{
    pool_lane_exec, PoolFireExec, PoolFireRecord, PoolFireTickReport, PoolLaneExec,
    ASYNC_IDLE_L_QUEUE_ROWS, FAMILY_PAIR_ROW, POOL_FAMILY1_L_TARGET_DOMAIN_UNWIRED,
    POOL_FIRE_ORDER_NOTE, POOL_LANE_FAMILY,
};
pub use purchase::{
    affordability_sell_gate, PurchaseOutcome, PurchasePrices, PurchaseRejection, PurchaseReport,
    PurchaseRequest, PurchaseStation, SellEmissionReport, SellKeyReport, SellStock,
    SellStockDefaults, SellUnitsAbility, SELL_GATE_GOLD_INSUFFICIENT,
    SELL_GATE_LUMBER_INSUFFICIENT, SELL_TABLE_SLOTS,
};
pub use records::{
    AgentPtrPair, CameraMarginsPrefs, DialogButtonRecord, DialogRecord, FilterFuncRecord,
    FireTarget, ForceRecord, ForforcePlan, ForgroupMemberRun, ForgroupPlan, GroupRecord,
    LocationRecord, MapHostState, MapMusicState, PlayerSlotRecord, PresentationState, RectRecord,
    SoundRecord, StartLocationRecord, TechTreeRecord, TechTreeReg, TimedTextRecord,
    TimerDialogRecord, TimerObject, UnitRecord, DIALOG_BUTTON_HANDLE_BASE, DIALOG_HANDLE_BASE,
    FILTER_HANDLE_BASE, FORCE_HANDLE_BASE, GROUP_HANDLE_BASE, HEVENT_HANDLE_BASE,
    LOCATION_HANDLE_BASE, PLAYER_HANDLE_BASE, RECT_HANDLE_BASE, SOUND_HANDLE_BASE,
    TIMERDIALOG_HANDLE_BASE, TIMER_HANDLE_BASE, UNIT_HANDLE_BASE,
};
pub use slot_record_band::{
    SlotRecordBand, SlotRecordBandApply, SlotRecordBandBranch, SlotRecordBandEntry,
    PLAYER_ID_UNMATCHED, PLAYER_SLOT_STATE_EMPTY, PLAYER_SLOT_STATE_LEFT,
    PLAYER_SLOT_STATE_PLAYING,
};
pub use region_wire::{
    RegionCellReport, RegionPositionReport, RegionPositionTracking, RegionTrackedUnit,
    RegionWireDelivery, RegionWireGates, RegionWireReport, RegionWireSkip,
};
pub use runtime::{
    family_dispatch_lane, FamilyDispatchLane, FamilyDispatchShape, FireExecRecord, TickExecDomain,
    TickExecReport,
};

/// common.j `PLAYER_STATE_OBSERVER`，对应玩家容器 `+0xf0`（E-0333）。
pub const PLAYER_STATE_OBSERVER: i32 = 11;

/// 执行链锚（Game.dll 1.27，sha256 e04d1716…；单一源=tick_consumers::va
/// 复用+本域独有体）。
pub mod va {
    /// TriggerRegisterTimerEvent 订阅体 `FUN_6f25cce0`（单行转发订阅原语）。
    pub const FN_SUB_TIMER_EVENT: u32 = 0x6f25_cce0;
    /// TimerStart 双通道注册体 `FUN_6f22c070`（惰建/回调登记/排程/自订阅）。
    pub const FN_TIMERSTART_DUAL: u32 = 0x6f22_c070;
    /// GetExpiredTimer `FUN_6f1e2410`（96B 手工解码——E-0231 K）。
    pub const FN_GET_EXPIRED_TIMER: u32 = 0x6f1e_2410;
    /// TimerGetElapsed elapsed 计算体 `FUN_6f2148d0`（E-0231 增补（JGAP-EV）
    /// Q3 定谳；读数核＝`native::timers::timer_elapsed_e0231`）。
    pub const FN_TIMER_ELAPSED_BODY: u32 = 0x6f21_48d0;
    /// 槽23 共享体 `FUN_6f0385d0`（E-0292 定谳：PrRelation 请求登记
    /// 薄壳非销毁体——「销毁」旧读法勘误；Destroy* 家族同槽全继承）。
    pub const FN_SLOT23_DESTROY: u32 = 0x6f03_85d0;
    /// GetExpiredTimer 到期上下文查询 `FUN_6f1e5d70`（[域+0x20] 写方未证
    /// ——产品恒走 ctx 槽 5 路）。
    pub const FN_EXPIRED_CONTEXT: u32 = 0x6f1e_5d70;
    /// 族1 fire 体 `FUN_6f0370f0`（E-0211 增补Q：源侧 walker 定谳）。
    pub const FN_FAMILY1_FIRE: u32 = 0x6f03_70f0;
}

/// 单位位置读穿源（E-0250 增补六落码契约 C20；2026-12-01 B6 写码窗）。
///
/// 引擎无「单位记录位置」缓存副本：GetUnitX/Y 核 `FUN_6f03d790` 每次读都由
/// 单位位置提供者的仿射外插现位实时算（事实AH）。产品把提供者（对局线单位
/// 行走链）经本trait接进执行域：**所有位置消费方经
/// [`TickExecCore::unit_position`] 同一函数取位，不存副本**；提供者不作答的
/// 单位（`None`＝未在管：未挂接或未接行走订单）回退单位记录的放置事实
/// `UnitRecord.x/y`（逐位不变）。执行域不依赖 world_runtime——实现方在入口侧
/// 装配。
pub trait UnitPositionSource: std::fmt::Debug {
    /// 单位（落世界实体锚）现行世界位；`None`＝不在提供者管理下（调用方回退）。
    fn unit_position(&self, unit: crate::world_entities::EntityId) -> Option<[f32; 2]>;
}

/// ctx 槽 3 三态（E-0211 增补Z-2 C12 消费，2026-12-06；Z-2§5 定谳面）。
///
/// 引擎槽 3 的压栈体只有两处：激发核 `0x6f245080`（压 `this`）与 PEVT 通知
/// `0x6f25ef50`（压播放器；特族三槽序 7→0→3）——分发站四压 {2,4,5,6} **槽 3
/// 全程零压**（F6.disp）。读方 `GetTriggerPlayer 0x6f1e5df0`＝`FUN_6f26b670(vm,3)`
/// 读顶：空槽返 0（F6.gettp2）、已压读该值（F6.gettp）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum CtxSlot3 {
    /// 无事件窗（槽栈空）——读顶返 0（F6.gettp2）。缺省态（纯 JASS 执行、
    /// TriggerExecute 动作窗、臂内 fire 窗〔分发站不压不清〕）。
    #[default]
    Empty,
    /// 已压（激发核/PEVT 通知窗——读顶＝该值）。宿主/测试显式注入面
    /// （[`TickExecCore::set_ctx_slot3`]；产品内压栈体的值面未钉的窗不用此态）。
    Pushed(i32),
    /// 来源未定——引擎在该窗**确实压槽 3**（形状在档：fire 核 FUN_6f26b980、
    /// 区域通知尾 FUN_6f2483c0〔E-0263〕；Z-2§5 压 `this`／压播放器）而产品
    /// 未钉该窗压的是什么值。读＝结构化拒（红线：禁静默 0）。
    Undetermined,
}

impl CtxSlot3 {
    /// 已定值：`Empty`＝`None`（读侧 `unwrap_or(0)`＝空槽 0）、`Pushed(v)`＝
    /// `Some(v)`；`Undetermined` 不经此（读方先行拒）。
    pub(crate) fn resolved(self) -> Option<i32> {
        match self {
            CtxSlot3::Empty => None,
            CtxSlot3::Pushed(v) => Some(v),
            CtxSlot3::Undetermined => None,
        }
    }
}

/// GameTick 执行域核心（native 桥+四域状态）。
#[derive(Debug, Default)]
pub struct TickExecCore {
    /// 触发器对象域（增补M/M⑤）。
    pub host: TriggerHost,
    /// 事件注册族（增补P M②——注册侧）。
    pub registry: TriggerEventRegistry,
    /// 定时器管理器域四族（E-0231 事实J——族1=JASS 面）。
    pub timer_domain: TimerDomain,
    /// WSIM 池域三 (l) 伴队泵（E-0231 §WS12 泵 `FUN_6f02eef0` 产品承载＝
    /// `world_sim_sub::async_idle::AsyncIdlePump`：族1(l)=`mgr+0x44`／
    /// 族2(l)=`+0x68`／族3(l)=`+0x110` 三队堆态＋纪元钟；族4 无 (l) 伴队）。
    /// **tick 侧执行位接线＝[`TickExecDomain::on_async_idle_pump`]**
    /// （TICK-HOOK-W 窗：触发点＝AsyncIdle handler 链，与主队
    /// [`Self::timer_domain`] 的 GameTick 泵分立——两个时钟事件各持一域，
    /// 本域不跨驱）。泵步供给（门/暂停/值源/量子推进量/dt）全显式。
    pub async_idle_pump: crate::world_runtime::world_sim_sub::async_idle::AsyncIdlePump,
    /// 族4 PrMaps Optimizer 巡检域（GAME-TICK-W R226 接线：族4 fire 体
    /// `FUN_6f0371e0` **直调**分发器 `FUN_6f0fa680` 的执行域实例＝
    /// `world_runtime::world_sim_sub::prmaps_patrol` 转录核；WS8 全形＝
    /// 代计数回绕守卫→组环×位图→逐置位位巡检→走查后位图清零＝**一次性变更
    /// 旗语义**）。变更旗位图 `[+0x98]` 写方＝E-0267 注册侧（rect→空间写）
    /// 沿留＝宿主/测试显式输入面（[`TickExecCore::prmaps_mark_dirty_tile`]）；
    /// 族4 fire 即消费（每 fire 一趟分发；旗清后同 tick 后续族4 fire=空趟，
    /// WS8 引擎形）。
    pub prmaps_patrol: PrMapsPatrol,
    /// 族4 巡检实体观察面（`[ent+0x38]` 代数／`[ent+0x3c]` 引用显式输入承载；
    /// 退役 vt+0x10 虚调=形状计数，产品不执行实体回收——prmaps_patrol 模块
    /// 头边界注记）。
    pub prmaps_entities: PatrolEntities,
    /// 「当前到期定时器」全局登记写站（`[0x6fb59828]=到期值(node+0x1c)`／
    /// `[0x6fb59830]=Extended`——E-0231 增补（TIMER-ELAPSED-EV）关联面；
    /// 写站=`execute_family1_fire` 的 `FireTarget::Timer` 分支〔TimerStart
    /// 通道 Extended 槽3 fire 体 0x6f043b70 @0x6f043c20/25〕；引擎全局槽为
    /// 持续寄存器形＝fire 窗外沿用上次登记，产品同形；读方（GetExpiredTimer
    /// 非槽5 通道）沿留未接线）。
    pub expired_timer_registration: Option<ExpiredTimerRegistration>,
    /// timer 对象表（CreateTimer 产物）。
    pub(crate) timers: BTreeMap<i32, TimerObject>,
    /// 族1 节点序号→订阅目标（[node+0x18] 宿主的产品面）。
    targets: BTreeMap<u32, FireTarget>,
    /// AI 线程让步旗标（解释器 `inst+0x34`／`inst+0x3c` 的产品面；E-0330
    /// 增补二 S7.4）。`Sleep` 臂**先**置挂起旗**后**写 `[thread+0x28]`（严格
    /// 写序，P01–P03 实测），VM 于 `0x15` 返回后取走并返 3／4。
    pub(crate) ai_suspend: bool,
    /// 同步等待旗标（`inst+0x3c`；VM 0x15 后取走返 4）。
    pub(crate) ai_sync_wait: bool,
    /// 待同步直跑的子线程队列（`StartThread@0x6f89dc10`→`Init@0x6f891030`
    /// 尾 `Run`；元素=(code 进入字, 子线程槽号)）。
    pub(crate) ai_spawn_queue: std::collections::VecDeque<(u32, usize)>,
    /// 子线程上下文保存栈（父 `[+0x29c]`——嵌套 StartThread 栈式复原，S04）。
    pub(crate) ai_spawn_saved_idx: Vec<i32>,
    /// 子线程返回码回抛队（运行窗外补做排程；元素=(子线程槽号, 结果)——
    /// 由 `AiThreadDrive` 在运行窗收口时消费）。
    pub(crate) ai_spawn_exits: Vec<(usize, crate::script_runtime::stream_vm::SpawnedThreadExit)>,
    /// 世界活跃门读数（`[0x6fbe4238]∧[+0x3e0]!=0`——`CAiThread::OnTimer`
    /// 的首门，T07 实测：世界未建时 OnTimer 零执行零重排）。宿主在世界建
    /// 成后置真（stopmap 车道 F_WORLD 站）。
    pub(crate) ai_world_active: bool,
    /// 分发站 ctx 四压的槽 5（源句柄）——fire 期间置、泵收口清
    /// （GetExpiredTimer 读回面，E-0231 事实K）。
    ctx_slot5: Option<i32>,
    /// fire 核事件源槽（CScriptEvent{+0x10=source}+FUN_6f2651d0(source,1)
    /// 源句柄注册的产品面=GetTriggerUnit 族底座，E-0263 §5）：death fire
    /// 窗口置、回收位清（FUN_6f2662e0 对应面）。与 ctx_slot5 分立——timer
    /// fire 的槽 5=timer 句柄域，不与脚本事件源混同。无 fire 上下文=None。
    ctx_event_source: Option<i32>,
    /// fire 窗口当前事件键（E-0269 §8：GetTrainedUnit/GetSoldUnit 字节
    /// 直读=`CALL 0x6f1e5d90 取当前键→+0x80200→减段键→JZ 匹配臂→返源`
    /// ——与源槽同窗同置同清）。
    pub(crate) ctx_event_key: Option<u32>,
    /// 死亡 fire 窗口击杀源槽（E-0318 增补 BATTLE-DEADARM-EV R444＋
    /// BATTLE-DEADTAILS-EV R447 消费：`GetKillingUnit 0x6f1e2dc0` 匹配臂
    /// 读侧＝死亡发射侧 killer 对供给——killer 句柄在发射时已知，不复刻
    /// 引擎槽 5/解析链（R447 消费语义收口）；None=无 killer，读侧返 0
    /// 非拒（引擎 pair{-1,-1}→解析 0→wrap(0) 同型）。与
    /// ctx_event_key/ctx_event_source 同窗同置同清。
    pub(crate) ctx_event_killer: Option<i32>,
    /// ctx 槽 3 三态（E-0211 增补Z-2 C12 消费，2026-12-06）：无事件窗＝空槽
    /// [`CtxSlot3::Empty`]（读顶返 0，F6.gettp2）；激发核/PEVT 通知窗压栈＝
    /// [`CtxSlot3::Pushed`]（读顶＝该值，F6.gettp）；fire 核/区域通知压槽 3 形状
    /// 在档〔E-0263 FUN_6f26b980/FUN_6f2483c0；Z-2§5 压 this/压播放器〕而**值面
    /// 未钉**＝[`CtxSlot3::Undetermined`]（读＝结构化拒——禁静默 0）。臂内 fire
    /// 窗不压不清（分发站槽 3 零压——空槽仍空、外层已压沿读）。
    pub(crate) ctx_slot3: CtxSlot3,
    /// ctx 事件数据 `[+0x20]` 载荷（E-0278 面③：锦标赛双读 asm 手解——
    /// 键门〔ctx_event_key==0x80302/0x80301〕+事件有效性门
    /// 〔FUN_6f1e5dd0=`FUN_6f1d1410()`→`[+0x5c]`≠0〕后 `mov eax,[eax+0x20]`
    /// 返事件数据字段；与 ctx_event_key 同窗同置同清）。
    ctx_event_field20: Option<i32>,
    /// ctx 事件数据 `[+0x2c]` 载荷（E-0328 M2-W：`GetClickedButton` 经
    /// `0x6f25ba90(evt)`＝`[evt+0x2c]`；`GetResearched` `0x80248..0x8024a` 臂同
    /// 字段读科技 id——事件别同偏移异义，同一产品面）。写方=fire 核；本域
    /// 为宿主/测试显式注入面（[`Self::set_event_ctx_field2c`]），缺省缺席＝0。
    ctx_event_field2c: Option<i32>,
    /// ctx 事件数据 `[+0x44]` 载荷（E-0328 M2-W：`GetResearched` `0x80223..0x80225`
    /// 臂读 `[evt+0x44]`）。显式注入面（[`Self::set_event_ctx_field44`]）。
    ctx_event_field44: Option<i32>,
    /// ctx 事件数据 `[+0x2c/+0x30]` 的 `CAgentPtr` 对（E-0328 增补二 Q1：
    /// `GetAttacker` 键 `0x8023e`／`GetRescuer` 键 `0x8023f` 臂读**单位级**
    /// 交互方两 dword——`mov eax,[evt+0x2c]`／`[evt+0x30]`，判空
    /// `(lo & hi) == -1` 后解析为源对象）。低字 `lo` 与既有
    /// [`Self::ctx_event_field2c`] 同源同值（`GetClickedButton`/`GetResearched`
    /// 单字读面不变），`hi` 为伴字。写方=fire 核；显式注入面
    /// [`Self::set_event_ctx_agent_2c`]。
    ctx_event_agent_2c: Option<AgentPtrPair>,
    /// ctx 事件数据 `[+0x38/+0x3c]` 的 `CAgentPtr` 对（E-0328 增补二 Q1：
    /// `GetAttacker` 键 `0x80212`／`GetRescuer` 键 `0x80213` 臂读**玩家级**
    /// 交互方两 dword）。语义同上，[`Self::set_event_ctx_agent_38`] 注入。
    ctx_event_agent_38: Option<AgentPtrPair>,
    /// 作弊门 flags 字节（E-0278 面④：IsNoVictoryCheat 0x6f1e7fe0/
    /// IsNoDefeatCheat 0x6f1e7fb0 手解 30B×2——`mov ecx,0xd; call 解析器`
    /// →`[eax+0x10]`→`[eax]`→flags 字节 `+4` 位测：**bit0x80=NoVictory/
    /// bit0x40=NoDefeat**；解析器身份=未决①，写方未证=显式输入缺省 0）。
    cheat_flags: u8,
    /// 玩家 `[player+0x328]` 暴露掩码域（E-0278 面⑥：CripplePlayer
    /// 0x6f1df100——player+force 双门→`FUN_6f039860()` 掩码→FUN_6f241240
    /// 核写 0x328=掩码/0+stat 广播对〔E-0264 双播同族〕；E-0266「视野
    /// 暴露非败」脚本侧互证；视野恢复 FUN_6f511f30 域沿留）。
    player_cripple_masks: BTreeMap<i32, u16>,
    /// 限时文本记录（E-0278 面②：追加序=调用序；HUD 写对深体沿留）。
    timed_texts: Vec<TimedTextRecord>,
    /// dialog 容器（E-0278 面①：DialogCreate 工厂产物，键=dialog 句柄）。
    dialogs: BTreeMap<i32, DialogRecord>,
    /// 按钮句柄→(dialog 句柄, 添加序)（E-0278 面①）。
    dialog_buttons: BTreeMap<i32, (i32, usize)>,
    /// GetLocalizedHotkey 显式输入表（E-0278 面⑥：键=串 id；引擎=
    /// `FUN_6f02a380` 偏好域 int getter——缺省 0）。
    localized_hotkeys: BTreeMap<i32, i32>,
    /// 玩家科技树计数域（E-0278 增补二 R9/R10：[player+0x2d0]=CTechTree
    /// ——CPlayerWar3 ctor FUN_6f2387b0 安装，内嵌 TTechTreeReg 128 桶
    /// 哈希；**聚合四计数器 +0x54(在建结构)/+0x58(完成结构)/+0x5c·+0x60
    /// (第二族)**；写方四体=FUN_6f211a10（增：[reg+0x28]++/状态转换
    /// +0x54--·+0x58++ bit4 门）/FUN_6f21d400（删：total--·+0x58--）/
    /// FUN_6f20b240（队列转换：+0x54--）；GetOrAdd FUN_6f211930 分类门
    /// =配置对象键读 FUN_6f327020()[+0xb4]≠0→bit4 结构族/能力表
    /// FUN_6f66ec30→bit8。**分类器键值面与生灭接线未转录**=显式注入域
    /// （同 ai_difficulties 先例；CreateUnit 不自动登记——引擎分类=配置
    /// 表逐型查，产品误分类=行为分叉禁）。
    tech_trees: BTreeMap<i32, TechTreeRecord>,
    /// 类型名→fourCC（E-0278m：FUN_6f1c2870=FUN_6f1c8450 objdb 名查→
    /// [rec+0x18]——objdb 有效定义快照未集成〔U-D1〕=显式供给面）。
    typed_unit_names: BTreeMap<String, i32>,
    /// 锦标赛分走查逐单位「双 stat」贡献显式输入域（E-0278 未决②定谳：visitor
    /// FUN_6f24d610 逐员累加 `FUN_6f66a020()`＋`FUN_6f671380()`——两体查库未入档
    /// ＝依赖接口显式输入沿留（ECX=unit thiscall；语义候选 HP/双 stat 等**不
    /// 落码不猜**）；键=单位句柄，值=(FUN_6f66a020 贡献, FUN_6f671380 贡献)；
    /// 缺行=0 贡献（GetLocalizedHotkey 缺省 0 同形）。
    tournament_unit_stats: BTreeMap<i32, (i32, i32)>,
    /// 类型树子关系（E-0278m：config+0x16c/+0x170 子列表——FUN_6f323bd0
    /// 计数/FUN_6f323bf0 取子；显式供给面）。
    typed_children: BTreeMap<i32, Vec<i32>>,
    /// 第二族关系（config+0x178/+0x17c stride 0xc——FUN_6f3272e0 计数/
    /// FUN_6f327320 取项；显式供给面）。
    typed_second_family: BTreeMap<i32, Vec<i32>>,
    /// 字面量串表快照（编译产物 symtab——桥内串 id 解析面）。
    literal_strings: Vec<String>,
    /// 运行期串堆（E-0211 增补R）。原=VmSession 会话级承载；2026-12-11 迁
    /// core＝引擎进程级 CStringManager 单例 `DAT_6fbb8748` 共享同形——闭
    /// 「运行期串堆不达桥」沿留：native 返回串（`out_string`）与 VM 拼接
    /// 产物（0x20 臂）经同一堆内容寻址 intern（字面量同内容同 id 由调用
    /// 侧先查字面量域保证）。
    pub strings: crate::script_runtime::stream_vm::StringHeap,
    next_dialog_handle: i32,
    next_button_handle: i32,
    next_seq: u32,
    next_timer_handle: i32,
    /// CreateGroup 产物序（GROUP_HANDLE_BASE 起；〈init〉blizzard.j 全局带
    /// bj_lastCreatedGroup 等消费）。
    next_group_handle: i32,
    /// 组容器（E-0269 §5 消费：CreateGroup 建+枚举重建+DestroyGroup 回收）。
    pub(crate) groups: BTreeMap<i32, GroupRecord>,
    /// ForGroup 待驱动计划队列（同窗消费——native 登记/宿主排空两步分
    /// 解，引擎同步语义的顺序分解形）。
    forgroup_pending: Vec<ForgroupPlan>,
    /// ForForce 待驱动计划队列（同上分解形；驱动压槽 11）。
    forforce_pending: Vec<ForforcePlan>,
    /// ctx 槽 10（枚举单位：FUN_6f26b980(10,member,0) 压/FUN_6f26b710(10,1)
    /// 弹——E-0269 §5 GetEnumUnit=FUN_6f26b670(ctx,10) 读回；与槽 5
    /// GetExpiredTimer 同族分立）。
    ctx_slot10: Option<i32>,
    /// ctx 槽 11（枚举玩家：GetEnumPlayer 0x6f1e2190 字节直读
    /// `MOV ECX,[0x6fbe4238]; CALL 6f1c3200; PUSH 0xB; CALL 6f26b670`
    /// ——与槽 10 GetEnumUnit 同族；**写入方=ForForce 每成员跳板体
    /// 未档**→产品恒缺省 0+宿主注入面）。
    ctx_slot11: Option<i32>,
    /// JASS RNG 单例产品面（`*0x6fbc5fb0`；E-0253 §7+E-0269 §6 消费——
    /// 种子=运行期未证域，缺省零态显式口径，宿主可注入）。
    rng: crate::script_runtime::jass_rng::JassRng,
    /// 玩家观察者标志（IsPlayerObserver 0x6f1e8170：player 解析→
    /// `[player+0xf0]` 嵌入 IntMiini kind 读〔FUN_6f039860→+0x78〕——
    /// E-0269 增补段 asm；IntMini 运行期挂接=未决①同族→产品=显式输入
    /// 缺省 false〔非观察者〕）。
    player_observers: BTreeMap<i32, bool>,
    /// 玩家名串 id 域（`[player+0x24]` RCString——E-0327 A5 写侧
    /// `SetPlayerName 0x6f1f6240→0x6f051310(player+0x24, name)` 钉位；
    /// 读侧=`GetPlayerName 0x6f1e3d40` 同字段〔链尾调体未逐 e0269 补记八
    /// ——读写对同域承载〕。产品=槽→串 id 原样〔与 map_host `name_id` 同型〕；
    /// 缺席=null 串 id 0〔引擎会话初始化名字链未证，未决项登记任务记录〕）。
    pub(crate) player_names: BTreeMap<i32, i32>,
    /// 触发器事件 journal（刀16——执行链逐边落档，seq 单调）。
    journal: Vec<TriggerJournalEntry>,
    /// 会话宿主单例产品面（增补V——config 体面写域）。
    pub(crate) map_host: MapHostState,
    /// GetCameraMargin 偏好输入（增补V——显式输入，缺省全 None→0.0）。
    camera_margins: CameraMarginsPrefs,
    /// 呈现域记录面（增补V——main 体面写域）。
    presentation: PresentationState,
    /// CGameUI 单例在场读数（增补V——SetDayNightModels 的 FUN_6f34f3a0(1,0)
    /// TEST/JZ 零门：创建形参 (1,0)=缺则建，零返仅分配失败域；生命周期
    /// 静态未钉=显式输入，缺省 true）。
    game_ui_alive: bool,
    /// 声音域记录面（增补X——键=句柄）。
    sounds: BTreeMap<i32, SoundRecord>,
    /// NewSoundEnvironment 0x6f1f15b0 记录面（E-0269 §7）：两调用薄包装
    /// （FUN_6f0516f0 串访问+FUN_6f33afa0 声音环境施加域），无门无返回；
    /// 产品=最近环境串 id（深体=audio 域沿留，E-0182）。
    sound_environment: Option<i32>,
    /// CreateMIDISound/CreateSoundFromLabel 产物序（SOUND_HANDLE_BASE 起）。
    next_sound_handle: i32,
    /// 单位域记录面（增补Y——键=句柄）。
    pub(crate) units: BTreeMap<i32, UnitRecord>,
    /// E-0229 `uhpm` from the effective UnitBalance and the map object modifications.
    pub(crate) unit_spawn_hp: std::sync::Arc<BTreeMap<[u8; 4], i32>>,
    /// Effective E-0340 building flag and E-0264 structure shadow name by unit type.
    pub(crate) structure_shadow_types: std::sync::Arc<crate::objdb::StructureShadowTypes>,
    #[cfg(feature = "render")]
    pub(crate) structure_shadows: Option<crate::render::terrain_fog_mask::WorldStructureShadows>,
    /// Shared unit data for GetUnitName (E-0318 Q4).
    pub(crate) unit_name_profile: Option<(
        std::sync::Arc<crate::objdb::UnitObjDb>,
        std::sync::Arc<crate::objtxt::TxtObjectTable>,
    )>,
    /// CreateUnit 产物序（UNIT_HANDLE_BASE 起）。
    next_unit_handle: i32,
    /// 落世界放置账本（2026-11-17 W2 线D=U-B6：脚本造单位实体仓——第三源
    /// [`crate::world_entities::EntitySource::ScriptUnit`]；每 CreateUnit/
    /// CreateUnitAtLoc 产物每实例。活性集口径=removed 旗行，见
    /// [`Self::world_unit_count`]；移除写方⑨沿留故账本不移除实例）。
    world_store: crate::entity_store::EntityStore,
    /// 单位句柄→落世界实体锚（落世界边单一源映射；读面=
    /// [`Self::world_entity_of`]）。
    unit_entity: BTreeMap<i32, crate::world_entities::EntityId>,
    /// 单位位置读穿源（增补六 C20——[`Self::unit_position`]；`None`＝未接，
    /// 一切读数走放置事实）。
    unit_position_source: Option<std::rc::Rc<dyn UnitPositionSource>>,
    /// GetFloatGameState 0x6f1e2500：**param==2 特例**（GAME_STATE_TIME_OF_DAY
    /// =ConvertFGameState(2)——common.j 常量对合）→FUN_6f2676d0(2) 槽取
    /// +FUN_6f03adf0 float 读；param≠2 恒 0。值源=运行期游戏状态——显式
    /// 输入（缺省 miss→0.0）。
    float_game_states: BTreeMap<i32, f32>,
    /// GetCameraBoundMinY/MinX/MaxY/MaxX 0x6f1e1810..8a0：相机管理器
    /// 〔CGameUI+0x254〕**+0x4cc=MinY/+0x4d0=MinX/+0x4d4=MaxY/+0x4d8=MaxX**
    /// （=SetCameraBounds min/max 折叠域四字段——增补V「折叠沿留」的布局
    /// 钉定）。折叠值=四角运行期角度矩阵变换后 min/max（FUN_6f347b80 静态
    /// 不可折算）——显式输入；缺省 None→各 0.0（管理器 ctor 初值未证 W-⑤）。
    camera_bound_folds: Option<[f32; 4]>,
    // ===== E-0309 物品域消费状态（I1–I6＋增补一；2026-12-02 I2-W） =====
    /// 物品表（键=物品句柄，`ITEM_HANDLE_BASE` 域；`CreateItem_core@0x6f63a040` 产品面）。
    pub(crate) items: BTreeMap<i32, crate::world_runtime::item::ItemState>,
    /// CreateItem 产物序（`item_natives::ITEM_HANDLE_BASE` 起）。
    pub(crate) next_item_handle: i32,
    /// 物品池表（键=itempool 句柄，`ITEMPOOL_HANDLE_BASE` 域）。
    pub(crate) item_pools: BTreeMap<i32, crate::world_runtime::item::pool::ItemPool>,
    /// 物品池产物序（`item_natives::ITEMPOOL_HANDLE_BASE` 起）。
    pub(crate) next_item_pool_handle: i32,
    /// `Units\ItemData.slk` 的 `abilList` 列（键=物品 fourCC；`CItemDB` 条目 `+0x98`
    /// ＝`CItem_Activate` 解析源；其余装载规则未证＝E-0309 U-I5）。
    pub(crate) item_abil_lists: BTreeMap<u32, String>,
    /// 加成类能力数值表（键=能力 fourCC——'AIab'/'Aamk' 等；`Unit_CollectHeroBonuses`
    /// 遍历读数源，E-0309 I5）。
    pub(crate) item_bonus_abilities: BTreeMap<u32, crate::world_runtime::item::bonus::BonusAbility>,
    /// 物品事件发射序（`Unit_Emit{Drop,Pickup,UseItem}` 键对；玩家键先、单位键后）。
    pub(crate) item_event_log: Vec<crate::world_runtime::item::inventory::ItemEventRecord>,
    /// fire 窗口被操作物品槽（`GetManipulatedItem@0x6f1e32e0` 读回面；物品事件发射
    /// 置、回收位清；宿主 `set_event_ctx_item` 注入）。
    pub(crate) ctx_event_item: Option<i32>,
    // ===== E-0245 四族容器域 =====
    /// 联盟域记录承载（键=(源玩家槽, alliancetype)——引擎写域=[源玩家+0x38
    /// 域根]+0x38+type·0x10 CAgentPtr 单元→解析对象**+0x78 玩家位掩码**；
    /// bit=目标玩家槽〔[目标+0x30]&31〕。写原语携旧值释放〔FUN_6f10d5d0
    /// 体未逐〕=AGILE 值槽引用管理，产品=位掩码值承载）。
    alliances: BTreeMap<(i32, i32), u32>,
    /// SetPlayerState 写面值表（键=(玩家槽, state)——引擎=[玩家→state 代理]
    /// 寻址未逐〔未决③，Ghidra 吞实参〕+FUN_6f039900 写 +0x78 值槽；产品=
    /// 值表承载）。
    player_states: BTreeMap<(i32, i32), i32>,
    /// force 容器（键=句柄）。
    pub(crate) forces: BTreeMap<i32, ForceRecord>,
    /// CreateForce 产物序（FORCE_HANDLE_BASE 起）。
    next_force_handle: i32,
    /// +0xf0 胜负布尔格（FUN_6f24cf30 写面 {0,1}；键=玩家槽——E-0255
    /// 增补B/E-0266 §1）。
    verdict_cells: BTreeMap<i32, bool>,
    /// filterfunc code-id 缓存节点表（键=code_id——引擎=[ctx+0x210] 哈希
    /// 缓存=E-0211S 同表第二次互证；值=节点序）。
    filter_code_nodes: BTreeMap<i32, u32>,
    /// filterfunc 容器（键=句柄——每次 Filter() 新实例新句柄）。
    filterfuncs: BTreeMap<i32, FilterFuncRecord>,
    /// Filter 产物序（FILTER_HANDLE_BASE 起）。
    next_filter_handle: i32,
    /// rect 容器（键=句柄；四字段=min/max 折叠后）。
    pub(crate) rects: BTreeMap<i32, RectRecord>,
    /// Rect 产物序（RECT_HANDLE_BASE 起）。
    next_rect_handle: i32,
    /// 科技 per-tech 记录（键=(玩家槽, techId)——FUN_6f211930(techId,1)
    /// GetOrAdd 产物〔节点 {+0 hash,+0x14 techId,+0x30 旗标}〕**[记录+0x18]
    /// =max** 写；objdb/网域旗标支=界外依赖，产品=记录承载）。
    tech_max_allowed: BTreeMap<(i32, i32), i32>,
    /// 科技等级查询域（GetPlayerTechResearched→FUN_6f215f40=E-0229 objdb
    /// 域依赖接口〔体未取〕——显式注入面，缺省=零科技〔main 期 level 0〕）。
    pub(crate) tech_levels: BTreeMap<(i32, i32), i32>,
    /// GameState 格容器（E-0248：格选择器 id*0x10+this+0x3c/+8 的产品面；
    /// 整数/浮点双线分表，[格+0x78] 值+差报带）。
    game_states: GameStateStore,
    /// GameStateEvent 注册表（E-0242/E-0248：TriggerRegisterGameStateEvent
    /// 0x6f1f9650 值域门 {0,1}/{2}/双桶挂接的产品面）。
    game_state_events: GameStateEventRegistry,
    // ===== E-0253 首批消费域 =====
    /// location 容器（键=句柄；Location/GetUnitLoc/GetStartLocationLoc 共用
    /// 产生侧）。
    pub(crate) locations: BTreeMap<i32, LocationRecord>,
    /// Location 产物序（LOCATION_HANDLE_BASE 起）。
    next_location_handle: i32,
    /// timerdialog 容器（键=句柄）。
    timer_dialogs: BTreeMap<i32, TimerDialogRecord>,
    /// CreateTimerDialog 产物序（TIMERDIALOG_HANDLE_BASE 起）。
    next_timer_dialog_handle: i32,
    // ===== E-0308 英雄域消费状态（H1–H6） =====
    pub(crate) hero_constants: crate::world_runtime::hero::xp::MiscGameHeroConstants,
    pub(crate) hero_xp_tables: crate::world_runtime::hero::xp::HeroXpTables,
    pub(crate) player_hero_caches:
        BTreeMap<i32, crate::world_runtime::hero::revive::PlayerHeroCache>,
    pub(crate) player_revivable_heroes: BTreeMap<i32, Vec<i32>>,
    pub(crate) reserved_local_hero_buttons: i32,
    pub(crate) hero_event_log: Vec<(i32, u32)>,
    /// 英雄初始状态对象数据表（E-0308 Q1/Q5 消费；宿主供给面，键=fourCC
    /// 大端 u32）。`None`＝未供给，创建站回退 [`HeroState::default`] 占位。
    pub(crate) hero_setup_table: Option<crate::world_runtime::hero::setup::HeroSetupTable>,
    pub(crate) gameplay_misc: Option<crate::world_runtime::receive_damage::GameplayMisc>,
    // ===== E-0311 任务/排行榜/多面板域（Q1–Q6） =====
    /// 域聚合根（三容器＋HUD 仲裁状态机）——桥 `quest_board_natives` 唯一读写面。
    pub(crate) quest_board: crate::world_runtime::quest_board::QuestBoardState,
    // ===== E-0310 技能/施法/订单域消费状态（S1–S6；2026-12-02 S2-W） =====
    /// `AbilityData.slk` 构建出的 def 表（键=实例 alias fourCC）。
    pub(crate) spell_defs:
        std::collections::BTreeMap<u32, crate::world_runtime::spell::data::AbilityDefData>,
    /// 每单位 `CAbility` 容器（键=单位句柄；与 `UnitRecord.abilities` 记录面经
    /// `spell_ensure_ability` 惰性同步）。
    pub(crate) spell_abilities:
        std::collections::BTreeMap<i32, crate::world_runtime::spell::ability::UnitAbilities>,
    /// 玩家技能可用表（未登记默认=1）。
    pub(crate) player_ability_avail:
        crate::world_runtime::spell::ability::PlayerAbilityAvailability,
    /// 348 条静态订单表（真字节 `0x6f46a570`）。
    pub(crate) spell_orders: crate::world_runtime::spell::orders::OrderTable,
    /// 每单位订单队列（`Unit_SubmitOrder@0x6f662bf0`）。
    pub(crate) spell_order_queues:
        std::collections::BTreeMap<i32, crate::world_runtime::spell::orders::OrderQueue>,
    pub(crate) pending_movement_orders:
        Vec<(i32, crate::world_runtime::spell::issue_core::CtorArgs)>,
    /// 当前订单事件码（`GetIssuedOrderId` fire 窗口）。
    pub(crate) ctx_order_event: Option<i32>,
    /// 当前施法事件现场（`GetSpell*` fire 窗口）。
    pub(crate) spell_event_ctx: Option<crate::world_runtime::spell::events::SpellEventContext>,
    /// 施法事件发射序（模型层记录）。
    pub(crate) spell_event_log: Vec<crate::script_runtime::spell_natives::SpellEventRecord>,
    /// `UnitResetCooldown` 的显式剩余冷却时间输入（缺省 0→跳过重排）。
    pub(crate) spell_reset_remaining: f32,
    // ===== E-0314 地形通行与形变＋Widget 生命与坐标域（T1–T5；2026-12-02 T2-W） =====
    /// 域聚合根（地形角点＋共享 `PathGrid`＋形变管理器＋四类 Widget 记录）。
    pub(crate) terrain_widget: crate::world_runtime::terrain_widget::TerrainWidgetState,
    // ===== E-0313 视觉环境与特效域（E1–E6；2026-12-02 E2-W） =====
    /// 域聚合根（昼夜/天空＋闪电＋特效＋天气＋图像/贴花＋漂浮文字池）。
    pub(crate) fx_env: crate::world_runtime::fx_env::FxEnvState,
    // ===== E-0319 游戏缓存/同步存储/哈希表＋存档句柄序列化域（H1–H6；2026-12-02 G2-W） =====
    /// 域聚合根（hashtable 容器＋gamecache 容器/名字注册＋SyncStored* 发包队列＋存档交界事件）。
    pub(crate) cache_hashtable: crate::world_runtime::cache_hashtable::CacheHashtableState,
    // ===== E-0318 单位状态与属性 140 native 域（U1–U8；2026-12-02 U2-W） =====
    /// 域聚合根（CUnit 扩展字段面＋型别数据面＋商店/单位池＋事件泵＋边界事件流）。
    pub(crate) unit_attrs: crate::world_runtime::unit_attrs::UnitAttrState,
    /// 真实 SLK `init 块` 类型表（E-0336 增补（UANIM-EV6）面⑤ C-EV6-5；消费注记五沿留⑤
    /// 接线，2026-12-09 UNIT-ATTR-AEGM-W）：`TickExecCore` 直接持有——创建站
    /// （[`Self::mark_creation_station`]）与直调无尾站（[`Self::mark_direct_birth_station`]）
    /// 登记时按单位型别填充 SLK 真值（`UnitData.slk` `movetp`＋`UnitUI.slk`
    /// `walk`/`run`/`scaleBull`＋K5 门 `spd`），仅 `unit_id` 未命中类型表时退
    /// `0`/`0.0f`（F5-3/E4-1）。`None`＝宿主未供给（登记载荷退缺省零＝EV6 前现状）。
    /// 安装面＝[`Self::install_unit_init_table`]（供给站=`WorldEntryChain::assemble_prelude`
    /// 库侧输入站，先例=运动链速度表 `install_unit_object_db`）。
    unit_init_table: Option<crate::world_runtime::unit_anim::init_slk::UnitInitTable>,
    // ===== E-0323 镜头 37 ＋ 战争迷雾/可见性 24 ＝ 61 native 域（C1–C5；2026-12-03 C2-W） =====
    /// 域聚合根（CCameraWar3＋CCameraSetup＋CFogOfWarMap＋CFogModifier＋场景雾＋战役按钮）。
    pub(crate) camera_fog: crate::world_runtime::camera_fog::CameraFogState,
    // ===== E-0324 可破坏物/装饰物/可跟踪物 33 ＋ 声音/音乐 37 ＋ 跨族 4 域（D1–D5；2026-12-03 D2-W） =====
    /// 域聚合根（CDestructable＋CDoodads＋CTrackable＋CSound＋堆叠音＋音乐栈＋音量组＋技能音效＋等待帧）。
    pub(crate) doodad_audio: crate::world_runtime::doodad_audio::DoodadAudioState,
    /// Waygate 槽句柄表（键=单位句柄；值=能力实例 `[abil+0x6c]` 槽）。E-0328 M2-W。
    pub(crate) waygate_slots: BTreeMap<i32, i32>,
    /// 作弊命令已知集合（E-0221 静态表产品面；E-0328 M2-W）。
    pub(crate) cheat_commands: std::collections::BTreeSet<String>,
    /// 联机门显式注入（`0x6f30e910()`＝`CNetSession+0x2288 ∈ {'LOOP','NONE'}`；
    /// 缺省 false＝单机；E-0328 M2-W）。
    pub(crate) multiplayer: bool,
    /// 录像回放门显式注入（`0x6f30e9a0()`；缺省 false＝非录像；E-0328 M2-W 续作）。
    pub(crate) replay: bool,
    /// `PreloadGen` GetTickCount 注入钟（`0x6f154d30` thunk 的产品显式输入面；
    /// E-0221 2026-12-07 增补：Start 站 `0x6f1f2148` 存 `[mgr+0xC]`、End 站写支内
    /// `0x6f212632` 取时。缺省 `None`＝宿主未接线——`PreloadGenStart`/`PreloadGenEnd`
    /// 非空名结构化拒（禁静默 0）；空名门先于取时站，早退不需钟）。
    pub(crate) preload_clock_ms: Option<u32>,
    // ===== E-0327 玩家 22/24 ＋ 触发器/条件/事件 32 ＋ 组/点/矩形/区域 25 ＋ 计时器/时间 8 域（P1–P5；2026-12-03 P2-W） =====
    /// 域聚合根（玩家障碍/税率/25 臂得分/计数枚举＋触发器与 13 事件门控＋协程同步帧＋Region/Blight＋TimedLife/单位转向）。
    pub(crate) player_trig_geom: crate::world_runtime::player_trig_geom::PlayerTrigGeomState,
    // ===== E-0330 AI 脚本域 130 native（AI1–AI8；2026-12-03 AI2-W）=====
    /// 域聚合根（每玩家 AiPlayerState＋攻防队长＋成本簿/升级簿＋世界反馈探针）。
    pub(crate) ai: crate::world_runtime::ai::AiWorldState,
    // ===== E-0328 非 AI 剩余六族 152/153 native 域（M1–M5；2026-12-03 M2-W） =====
    /// 域聚合根（选择双表＋对话/文本/电影滤镜/过场 UI＋世界辅助交互＋数学串＋科技＋
    /// 对局流程/存读档/战役/地图标志/作弊/预载）。
    pub(crate) misc_ui_flow: crate::world_runtime::misc_ui_flow::MiscUiFlowState,
    // ===== E-0269 增补（JGAP-EV）Q4 owner 写原语消费状态（2026-12-07 JGAP-Q4-W） =====
    /// SetUnitOwner 所有权转移站登记面（FUN_6f67b5b0 体级消费；每次跨主转移
    /// 恰一条——①同主快路=零副作用零登记，emu E6a）。
    pub(crate) owner_transfers: Vec<native::units::OwnerTransferRecord>,
    /// `[player+0x80]` AGILE 格值（food made 掩码域产品面，键=玩家槽；
    /// FUN_6f039860/6f039900 同原语对——E-0245 M① 读/E-0245 置清写互证）。
    /// 引擎侧写方=会话/运行域沿留＝显式输入缺省 0。
    player_food_made_cells: BTreeMap<i32, i32>,
    /// `[player+0x248]` 掩码上限维护格（只升不降——Q4 ⑥⑧ `cmp/jbe` 无符号
    /// max 门；键=玩家槽）。写方沿留＝显式输入缺省 0。
    player_food_made_caps: BTreeMap<i32, i32>,
    /// 本机槽 **`[host+0x28]` u16** 显式输入（Q4 ⑨门 `==旧槽`＋FUN_6f1ccf30
    /// 实参＋FUN_6f1c3330 本机玩家解析三站的同值载体）。与 `map_host.local_slot`
    /// （`[host+0x2a]` word——GetLocalPlayer 面，E-0253）邻位并存＝既有张力
    /// 注记（裁决归 E-0245/E-0211 归属窗）；本窗按载体显式分立不混同。
    /// 与 `[host+0x80]` AGILE 格双载体恒等亦未单证＝产品单源，缺省 None
    /// （非本机/未接线）。
    local_slot_host28: Option<i32>,
    /// Q4 ⑤′ 能力记录 `[rec+0xe0]` 型别顶替显式输入（键=单位句柄；vt+0x368
    /// 门=依赖接口沿留，命中面显式——缺省无顶替=基型 [unit+0x30]）。
    owner_transfer_type_override: BTreeMap<i32, i32>,
    // ===== E-0278 增补（JGAP-EV）Q6 AI guard 域消费状态（2026-12-07 JGAP-Q5-W） =====
    /// 玩家域 guard 链（`[玩家+0x2d4/0x2d8]` 双掩码对＋FUN_6f044150 容器首取
    /// 实体；键=玩家槽）。引擎写方=AI guard 域本体沿留＝显式供给
    ///（walker 序内部读数不可见——`FindAbilityEntry` 先例形）。
    pub(crate) guard_chains: BTreeMap<i32, native::units::GuardChainRecord>,
    /// FUN_6f6698f0 单位侧实体查询显式输入（键=单位句柄；深体未逐＝缺省 0
    /// miss；emu E9a「链空仍命中」读面）。
    pub(crate) unit_side_entities: BTreeMap<i32, i32>,
    /// 单位侧实体子链（`[ebx+0x30/0x34]` 双掩码对＋首取实体；键=单位句柄；
    /// FUN_6f893810 ⑤门与 FUN_6f8aa520 第二注册站实参）。
    pub(crate) unit_side_subchains: BTreeMap<i32, native::units::GuardChainRecord>,
    /// FUN_6f5c6050(1,0,1,1) 构造键显式输入（体未逐＝e0253 未决②沿留——
    /// fourCC 定值不猜，缺省 None=FUN_6f46f440 miss）。
    pub(crate) guard_ability_key: Option<i32>,
    /// FUN_6f88e130 门③ `vt+0x114` 返值 bit0x10 显式输入（键=单位句柄；
    /// vt 槽语义未证＝缺省 false 门通过，cheat_flags 先例形）。
    pub(crate) vt114_flag10: BTreeMap<i32, bool>,
    /// FUN_6f893810 guard 注册站登记面（FUN_6f89ea30/6f8aa520 深体沿留＝
    /// 门命中面承载；emu E9a/E9b 对拍）。
    pub(crate) guard_registrations: Vec<native::units::GuardRegistrationRecord>,
    /// FUN_6f6608c0 能力订单记录旗走查站登记面（E-0278 R529 定谳①域勘正＝
    /// 订单记录域；vt+0xc4/0xc8 通知槽深体沿留）。
    pub(crate) guard_flags_walks: Vec<native::units::GuardFlagsWalkRecord>,
    /// FUN_6f88e130 guard 刷新/中立招募站登记面（FUN_6f88ca30/6f88cb10/
    /// 6f898560/6f635580 深体沿留＝门序与站命中面承载）。
    pub(crate) guard_refreshes: Vec<native::units::GuardRefreshRecord>,
    // ===== E-0256 增补十一 售卖单位购买域（DOTA-PURCHASE-W 2026-12-17） =====
    /// `'Aneu'` 能力售表面（键=售卖方单位句柄；装载方=HUD 命令卡窗/宿主
    /// 显式登记——售表源=单位数据 `Sellunits`，profile 带未装载）。
    pub(crate) sell_abilities: purchase::SellAbilityRegistry,
    /// `'Aneu'` 单位售卖 12 槽库存（键=售卖方句柄；E-0309 `SellItem_PostSale`
    /// 与 `0x6f3d92f0` 上架的产品承载，复用 `ShopStock` 同构模型）。
    pub(crate) sell_stocks: purchase::SellStockRegistry,
    /// 单位售卖库存默认值（键=出售单位类型 id；宿主 `UnitBalance.slk`
    /// `StockMax`/`StockRegen`/`StockStart` 列显式供给）。
    pub(crate) unit_stock_defaults: BTreeMap<u32, purchase::SellStockDefaults>,
    /// `[player+0x258]` 计数站承载（键=玩家槽；机械增量=E-0256 增补十一
    /// dump；语义未证如实承载）。
    pub(crate) player_counters_600: purchase::PlayerCounter600,
    // ===== native 臂内同步嵌套 VM 调用（E-0211 增补Z 未接项 U1／U4 消费）=====
    /// 续体通道状态（VM 在场旗＋挂起帧栈——`native/nested.rs`；字段私有＝仅
    /// tick_exec 模块树内访问，站侧一律经 `vm_attended()` 等方法择路）。
    nested: native::nested::NestedState,
}

impl TickExecCore {
    pub fn new() -> Self {
        TickExecCore {
            host: TriggerHost::new(),
            registry: TriggerEventRegistry::new(),
            timer_domain: TimerDomain::default(),
            async_idle_pump:
                crate::world_runtime::world_sim_sub::async_idle::AsyncIdlePump::default(),
            prmaps_patrol: PrMapsPatrol::default(),
            prmaps_entities: PatrolEntities::default(),
            expired_timer_registration: None,
            timers: BTreeMap::new(),
            targets: BTreeMap::new(),
            ai_suspend: false,
            ai_sync_wait: false,
            ai_spawn_queue: std::collections::VecDeque::new(),
            ai_spawn_saved_idx: Vec::new(),
            ai_spawn_exits: Vec::new(),
            ai_world_active: false,
            ctx_slot5: None,
            ctx_event_source: None,
            ctx_event_key: None,
            ctx_event_killer: None,
            ctx_slot3: CtxSlot3::Empty,
            ctx_event_field20: None,
            ctx_event_field2c: None,
            ctx_event_field44: None,
            ctx_event_agent_2c: None,
            ctx_event_agent_38: None,
            cheat_flags: 0,
            player_cripple_masks: BTreeMap::new(),
            timed_texts: Vec::new(),
            dialogs: BTreeMap::new(),
            dialog_buttons: BTreeMap::new(),
            localized_hotkeys: BTreeMap::new(),
            tech_trees: BTreeMap::new(),
            typed_unit_names: BTreeMap::new(),
            typed_children: BTreeMap::new(),
            typed_second_family: BTreeMap::new(),
            literal_strings: Vec::new(),
            strings: crate::script_runtime::stream_vm::StringHeap::new(),
            next_dialog_handle: 1,
            next_button_handle: 1,
            next_seq: 0,
            next_timer_handle: TIMER_HANDLE_BASE,
            next_group_handle: GROUP_HANDLE_BASE,
            groups: BTreeMap::new(),
            forgroup_pending: Vec::new(),
            forforce_pending: Vec::new(),
            ctx_slot10: None,
            ctx_slot11: None,
            rng: crate::script_runtime::jass_rng::JassRng::default(),
            player_observers: BTreeMap::new(),
            player_names: BTreeMap::new(),
            journal: Vec::new(),
            map_host: MapHostState::default(),
            camera_margins: CameraMarginsPrefs::default(),
            presentation: PresentationState::default(),
            game_ui_alive: true,
            sounds: BTreeMap::new(),
            sound_environment: None,
            next_sound_handle: SOUND_HANDLE_BASE,
            units: BTreeMap::new(),
            tournament_unit_stats: BTreeMap::new(),
            next_unit_handle: UNIT_HANDLE_BASE,
            world_store: crate::entity_store::EntityStore::for_script_units(),
            unit_entity: BTreeMap::new(),
            unit_position_source: None,
            unit_name_profile: None,
            unit_spawn_hp: Default::default(),
            structure_shadow_types: Default::default(),
            #[cfg(feature = "render")]
            structure_shadows: None,
            float_game_states: BTreeMap::new(),
            camera_bound_folds: None,
            items: BTreeMap::new(),
            next_item_handle: crate::script_runtime::item_natives::ITEM_HANDLE_BASE,
            item_pools: BTreeMap::new(),
            next_item_pool_handle: crate::script_runtime::item_natives::ITEMPOOL_HANDLE_BASE,
            item_abil_lists: BTreeMap::new(),
            item_bonus_abilities: BTreeMap::new(),
            item_event_log: Vec::new(),
            ctx_event_item: None,
            alliances: BTreeMap::new(),
            player_states: BTreeMap::new(),
            forces: BTreeMap::new(),
            next_force_handle: FORCE_HANDLE_BASE,
            verdict_cells: BTreeMap::new(),
            filter_code_nodes: BTreeMap::new(),
            filterfuncs: BTreeMap::new(),
            next_filter_handle: FILTER_HANDLE_BASE,
            rects: BTreeMap::new(),
            next_rect_handle: RECT_HANDLE_BASE,
            tech_max_allowed: BTreeMap::new(),
            tech_levels: BTreeMap::new(),
            game_states: GameStateStore::new(),
            game_state_events: GameStateEventRegistry::new(),
            locations: BTreeMap::new(),
            next_location_handle: LOCATION_HANDLE_BASE,
            timer_dialogs: BTreeMap::new(),
            next_timer_dialog_handle: TIMERDIALOG_HANDLE_BASE,
            hero_constants: crate::world_runtime::hero::xp::MiscGameHeroConstants::default(),
            hero_xp_tables: crate::world_runtime::hero::xp::HeroXpTables::default(),
            player_hero_caches: BTreeMap::new(),
            player_revivable_heroes: BTreeMap::new(),
            reserved_local_hero_buttons: 0,
            hero_event_log: Vec::new(),
            hero_setup_table: None,
            gameplay_misc: None,
            quest_board: crate::world_runtime::quest_board::QuestBoardState::new(),
            spell_defs: std::collections::BTreeMap::new(),
            spell_abilities: std::collections::BTreeMap::new(),
            player_ability_avail:
                crate::world_runtime::spell::ability::PlayerAbilityAvailability::default(),
            spell_orders: crate::world_runtime::spell::orders::OrderTable::default(),
            spell_order_queues: std::collections::BTreeMap::new(),
            pending_movement_orders: Vec::new(),
            ctx_order_event: None,
            spell_event_ctx: None,
            spell_event_log: Vec::new(),
            spell_reset_remaining: 0.0,
            terrain_widget: crate::world_runtime::terrain_widget::TerrainWidgetState::default(),
            fx_env: crate::world_runtime::fx_env::FxEnvState::new(),
            cache_hashtable: crate::world_runtime::cache_hashtable::CacheHashtableState::new(),
            unit_attrs: crate::world_runtime::unit_attrs::UnitAttrState::new(),
            unit_init_table: None,
            camera_fog: crate::world_runtime::camera_fog::CameraFogState::new(),
            doodad_audio: crate::world_runtime::doodad_audio::DoodadAudioState::new(),
            player_trig_geom: crate::world_runtime::player_trig_geom::PlayerTrigGeomState::new(),
            ai: crate::world_runtime::ai::AiWorldState::new(),
            waygate_slots: BTreeMap::new(),
            cheat_commands: std::collections::BTreeSet::new(),
            multiplayer: false,
            replay: false,
            preload_clock_ms: None,
            misc_ui_flow: crate::world_runtime::misc_ui_flow::MiscUiFlowState::new(),
            owner_transfers: Vec::new(),
            player_food_made_cells: BTreeMap::new(),
            player_food_made_caps: BTreeMap::new(),
            local_slot_host28: None,
            owner_transfer_type_override: BTreeMap::new(),
            guard_chains: BTreeMap::new(),
            unit_side_entities: BTreeMap::new(),
            unit_side_subchains: BTreeMap::new(),
            guard_ability_key: None,
            vt114_flag10: BTreeMap::new(),
            guard_registrations: Vec::new(),
            guard_flags_walks: Vec::new(),
            guard_refreshes: Vec::new(),
            sell_abilities: BTreeMap::new(),
            sell_stocks: BTreeMap::new(),
            unit_stock_defaults: BTreeMap::new(),
            player_counters_600: BTreeMap::new(),
            nested: native::nested::NestedState::default(),
        }
    }
}
