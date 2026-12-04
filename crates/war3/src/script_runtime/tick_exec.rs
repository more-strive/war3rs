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
//! 本窗文件白名单不含）；族2/3/4=非 JASS 面（Relation (l)/Behavior (l)——
//! 形状记账不执行）；未支持 native 一律结构化 [`NativeUnsupported`]（禁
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
//! Force=域代理 +0x78 位掩码容器+清零重建枚举（槽状态门；null 过滤器免疫
//! ——非空=vt+0x78 求值域界外结构化拒）；Filter=code-id 缓存（E-0211S 同表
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

use crate::jass::{self, slot_kind};
use crate::script_runtime::boot::{CompiledProgram, BOOT_OP_LIMIT};
use crate::script_runtime::stream_vm::{
    NativeBridge, NativeUnsupported, Slot, StreamVm, StringHeap, VarCell, VmError, VmSession,
};
use crate::script_runtime::trigger_events::{
    self, dispatch, enum_arg_index, registration_native, DispatchOutcome, EvalInput,
    TriggerEventRegistry, TriggerEventReject, KEY_TIMER_EVENT,
};
use crate::script_runtime::trigger_host::TriggerHost;
use crate::script_runtime::variable_events::{
    GameStateEventRegistry, GameStateLine, GameStateStore, KEY_STATE_EVENT_SECOND_STAGE,
};
use crate::tick_consumers::{
    create_timer_e0231, get_expired_timer_e0231, timer_start_e0231, FireReport,
    GetExpiredTimerOutcome, TimerDomain,
};

/// 执行链锚（Game.dll 1.27，sha256 e04d1716…；单一源=tick_consumers::va
/// 复用+本域独有体）。
pub mod va {
    /// TriggerRegisterTimerEvent 订阅体 `FUN_6f25cce0`（单行转发订阅原语）。
    pub const FN_SUB_TIMER_EVENT: u32 = 0x6f25_cce0;
    /// TimerStart 双通道注册体 `FUN_6f22c070`（惰建/回调登记/排程/自订阅）。
    pub const FN_TIMERSTART_DUAL: u32 = 0x6f22_c070;
    /// GetExpiredTimer `FUN_6f1e2410`（96B 手工解码——E-0231 K）。
    pub const FN_GET_EXPIRED_TIMER: u32 = 0x6f1e_2410;
    /// TimerGetElapsed elapsed 计算体 `FUN_6f2148d0`（**体未逐**——结构化拒锚）。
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

/// Timer 对象句柄基（产品面区分：0x1000 起为触发器域句柄——引擎句柄=
/// 对象指针位型，产品=不透明身份分域）。
pub const TIMER_HANDLE_BASE: i32 = 0x4000_0000;

/// 事件句柄基（注册链第⑤步 `FUN_6f2651d0` Hevent 注册的产品面身份）：
/// 值=`基+注册序`（注册序=registry 记录 seq——HandleId 语义下仅需不透明
/// 唯一）。
pub const HEVENT_HANDLE_BASE: i32 = 0x5000_0000;

/// group 句柄基（CreateGroup 产品面身份——引擎=池对象〔FUN_6f1012b0(1)
/// →+0x54〕+`FUN_6f2651d0(obj,0)` 注册〔E-0211 增补U 体读〕；产品=不透明
/// 唯一身份，与 timer/hevent 分域；组操作族未实现=结构化拒）。
pub const GROUP_HANDLE_BASE: i32 = 0x6000_0000;

/// 组对象产品面（E-0269 §5 消费）：CreateGroup 产物=句柄+成员集；枚举
/// native（GroupEnumUnitsInRange 族）重建成员（引擎=组代理掩码重建）；
/// ForGroup 消费快照（FUN_6f275d90 成员链→动态数组+引用计数对）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroupRecord {
    /// 成员单位句柄（枚举收集序；产品=世界单位集线性扫描序——引擎
    /// CProximityMap 空间序=E-0269 未决② 深体沿留，集合语义一致面）。
    pub members: Vec<i32>,
    /// E-0292 勘误对齐（w36 R16）：vt+0x5c=延迟关系解除请求登记槽——
    /// DestroyGroup=置一次性旗标（幂等静默），不立即除名容器（引擎真
    /// 回收=请求泵沿留未决①；已请求组后续枚举/ForGroup 仍命中=泵未跑
    /// 行为）。
    pub destroy_requested: bool,
}

/// ForGroup 待驱动计划（E-0269 §5 消费）：native 层登记（引擎=同步逐
/// 成员跳板 FUN_6f2123d0；产品=宿主 [`TickExecDomain::drive_forgroup`]
/// 显式排空——TimerStart handlerFunc 泵驱动同形先例）。
#[derive(Debug, Clone, PartialEq)]
pub struct ForgroupPlan {
    pub group: i32,
    /// 回调进入字（C 型 code 实参——FUN_6f269690 解析产物=0x0f 函数
    /// 引用槽值直用）。
    pub entry: u32,
    /// 成员快照（枚举时点事实；驱动时逐成员 AGILE 活性复检）。
    pub snapshot: Vec<i32>,
}

/// ForForce 待驱动计划（E-0269 补记九：ForForce 0x6f1e0c30=force 门→
/// FUN_6f2121a0(code)——ForGroup 6f2122a0 同形计划面；成员=force 掩码
/// 槽句柄；驱动压 ctx 槽 11〔GetEnumPlayer 字节直证读侧〕——**E-0245
/// 「压槽 8」张力注记维持**，压侧跳板体未档）。
#[derive(Debug, Clone, PartialEq)]
pub struct ForforcePlan {
    pub force: i32,
    pub entry: u32,
    /// 成员玩家句柄快照（掩码槽序 PLAYER_HANDLE_BASE+slot）。
    pub snapshot: Vec<i32>,
}

/// 一次 ForGroup 成员回调执行记录。
#[derive(Debug, Clone, PartialEq)]
pub struct ForgroupMemberRun {
    pub group: i32,
    pub entry: u32,
    pub member: i32,
    pub outcome: Result<crate::script_runtime::stream_vm::VmExit, VmError>,
}

/// sound 句柄基（E-0211 增补X：CreateMIDISound 0x6f1de400/
/// CreateSoundFromLabel 0x6f1de980——会话域→声音系统派发→工厂
/// （FUN_6f21a980/6f21a720=E-0129 Miles 运行期域不建模）→`FUN_6f2651d0`
/// 句柄注册〔同幂等原语〕；产品=不透明唯一身份，与 timer/hevent/group
/// 分域）。
pub const SOUND_HANDLE_BASE: i32 = 0x7000_0000;

/// unit 句柄基（E-0211 增补Y：CreateUnit 0x6f1deef0——玩家解析
/// 〔FUN_6f1d03d0〕→单位工厂 FUN_6f630f20→`FUN_6f2651d0(uVar2,0)` 句柄
/// 注册；setter 族解析器=`FUN_6f1d1550`。产品=不透明唯一身份新分域；
/// 世界实体域=另立面〔E-0229/E-0231〕不混同）。
pub const UNIT_HANDLE_BASE: i32 = 0x8000_0000_u32 as i32;

/// location 句柄基（E-0253 事实面E：Location 0x6f1f0c10——AGILE 借出链→
/// `[obj+0x24]=x、[obj+0x28]=y` 直写→`FUN_6f2651d0(obj,1)` 句柄注册
/// **借出形第二实参=1**；解析器=FUN_6f1d0010。产品=不透明唯一身份新分域）。
pub const LOCATION_HANDLE_BASE: i32 = 0xC000_0000_u32 as i32;

/// timerdialog 句柄基（E-0253 事实面E：CreateTimerDialog 0x6f1deb90——timer
/// 解析器 FUN_6f1d0dd0→AGILE 借出→FUN_6f21a770 绑定→句柄注册→借出归还；
/// 产品=不透明唯一身份新分域。深体=timerdialog UI 域沿留）。
pub const TIMERDIALOG_HANDLE_BASE: i32 = 0xD000_0000_u32 as i32;

/// dialog 句柄基（E-0278 面①：DialogCreate 0x6f1dfa60——安全帧→
/// `FUN_6f0219f0()[+0x70]` 分配上下文→工厂 `FUN_6f1012b0(1)[+0x54]`→
/// **vt+0x1c ctor 虚调**→`[obj+4]` 引用计数+1→**vt+0x78 第二虚调**→
/// `FUN_6f1c3200+FUN_6f2651d0(obj,0)` 句柄注册——对象工厂+句柄借出形
/// （Location/TimerDialog 同制）；产品=不透明唯一身份新分域）。
pub const DIALOG_HANDLE_BASE: i32 = 0xE000_0000_u32 as i32;

/// dialog 按钮句柄基（E-0278 面①：DialogAddButton 0x6f1df9a0/
/// DialogAddQuitButton 0x6f1df9f0→按钮创建核 FUN_6f209cc0（FUN_6f21a300
/// 装配+FUN_6f220700 按钮对象取出）+句柄注册——**quit 旗=第三参 1/计分
/// 旗=第四参（AddQuitButton 形）**；产品=不透明唯一身份新分域）。
pub const DIALOG_BUTTON_HANDLE_BASE: i32 = 0xE100_0000_u32 as i32;

/// 单位对象记录面（E-0211 增补Y——工厂+四 setter 全记录承载；世界模拟
/// 域=Pending/Unsupported 红线不越）。
///
/// **E-0253 消费刀世界成型升级**：记录面=世界单位集承载（产品世界单位=
/// 本表非 removed 行；E-0250 位置提供者 +0x70/+0x74=现行 x/y、E-0253
/// 类型 id +0x30/owner vt+0xec 读侧全消费）。**落世界边已接线（2026-11-17
/// W2 线D=U-B6）**：每 CreateUnit 产物同步登记第三源实体
/// （[`crate::world_entities::EntitySource::ScriptUnit`]，账本=[`TickExecCore::
/// world_store`]；句柄→实体锚=[`TickExecCore::unit_entity`]）；活性集=
/// 本表 removed 旗口径（引擎移除写方⑨沿留）。objdb 有效定义快照未集成=
/// 沿留（U-D1——模板=零字段共享）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct UnitRecord {
    /// CreateUnit 实参（owner=玩家槽；unit_id=fourCC 位型；x/y/face）。
    pub owner: i32,
    pub unit_id: i32,
    pub x: f32,
    pub y: f32,
    pub face: f32,
    /// SetUnitAcquireRange 0x6f1f7210（FUN_6f1d1550 解析→FUN_6f67a770）。
    pub acquire_range: Option<f32>,
    /// SetUnitState 0x6f1f7a80（**param<4 门**〔unitstate 枚举域〕→
    /// FUN_6f67c2b0(state,value)）；键=state 枚举值。
    pub states: BTreeMap<i32, f32>,
    /// SetResourceAmount 0x6f1f65e0（单位解析+会话 tag 门+FUN_6f66e8f0
    /// 类型门→FUN_6f67bc50）；E-0253 定谳=能力记录 **+0x6c dword**（
    /// FUN_6f46f440 GetOrAdd 同原语；**Harvest 族限定**——E-0256 勘误候选①
    /// ：BaseBuild 族 +0x6c=进度浮点域，异类同偏移），GetResourceAmount
    /// 同格读侧对偶。
    pub resource_amount: Option<i32>,
    /// IssueImmediateOrder 0x6f1e9080（FUN_6f1f1900 串→单查 miss 返 0→
    /// FUN_6f1e90a0=ById 尾）——产品记录 {串 id, 返值}；订单表域=E-0210
    /// 边界（查表 miss 面未建模 Y-③，恒 true 注记）。
    pub immediate_orders: Vec<(i32, bool)>,
    /// IssueTargetOrder 0x6f1e96a0（E-0278 面⑦：串查同上→FUN_6f1e96c0=
    /// unit+widget 双门→vt+0x64 位上下文虚调→FUN_6f1e9710 下发核〔CGameUI
    /// 门+FUN_6f399290 旗分流+FUN_6f680830/6f680620 入队+FUN_6f67e640/
    /// 6f662bf0 发射对〕）——产品记录 {串 id, 目标 widget 句柄, 返值}；
    /// 下发核深体=E-0210/E-0250 域沿留（同 Y-③ 恒 true 注记）。
    pub target_orders: Vec<(i32, i32, bool)>,
    /// RemoveUnit 0x6f1f2f80（E-0253：vt+0x84 槽+FUN_6f676f60(1,1)——
    /// **移除域写方⑨沿留**=记录形：标记移除；读侧语义未逐=沿留注记，
    /// 世界单位集口径=本旗 false 行）。
    pub removed: bool,
    /// 单位类型旗标域（IsUnitType 0x6f1e8cc0 case3/4：[unit+0x1fc]&2/&0xd
    /// ——E-0269 增补段 asm；缺省 0=全位清〔非建筑等〕，写方=objdb 有效
    /// 定义集成〔U-D1 沿留〕+运行期族）。
    pub type_flags_1fc: u32,
    /// [+0x158]/[+0x15c] 域（IsUnitType case 0x19/0x1a 的 >0 判）。
    pub field_158: i32,
    pub field_15c: i32,
    /// [unit+0x5c] 旗标域（E-0269f：IsUnitType case2 STRUCTURE=bit16、
    /// case0 HERO 排除位=bit30——job e0269f 体级；缺省 0，写方=objdb
    /// 集成沿留 U-D1+运行期族）。
    pub flags_5c: u32,
    /// [unit+0x248] 分类位掩码（E-0269f：IsUnitType 分类组 case
    /// 9/10/14..20=表 0x6f966448 映射位测——9 项 dump 在档；缺省 0）。
    pub class_bits_248: u32,
    /// 能力记录域（键=abilityId fourCC）：UnitAddAbility 0x6f1fa510
    /// （FUN_6f46f440 查重——**已有→false 不重复施加门**；miss→添加链→
    /// 记录创建≠0）与 UnitMakeAbilityPermanent 0x6f1fafa0（miss→0；
    /// 命中 `[rec+0x38] += permanent?1:-1`——E-0253 permanent 引用计数）
    /// 的产品承载；值=permanent 计数（AddAbility 恒 0）。
    pub abilities: BTreeMap<i32, i32>,
    /// 英雄状态容器（E-0308 H1：`is_hero_unit_id(unit_id)` 为真时创建）。
    pub hero: Option<crate::world_runtime::hero::HeroState>,
    /// 英雄已学技能等级表（键=fourCC，值=1-based 等级，E-0308 H4）。
    pub hero_learned_abilities: BTreeMap<u32, u32>,
    /// 物品栏能力（E-0309 I2：`[CUnit+0x1f8]`＝'AInv' 快表槽的产品面；`None`＝
    /// 无库存——写方=objdb 集成沿留 U-D1，宿主/测试显式挂接）。
    pub inventory: Option<crate::world_runtime::item::inventory::AbilityInventory>,
}

/// 声音对象记录面（E-0211 增补X——创建侧两工厂+运行侧三派发全为记录
/// 承载；Miles 播放链=E-0129 域不建模）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct SoundRecord {
    /// 工厂二态（FUN_6f21a980=MIDI/FUN_6f21a720=Label）。
    pub midi: bool,
    /// label 串 id（FUN_6f0516f0 RCString→cstr 消费链——产品存实参 id）。
    pub label_id: i32,
    /// fadeIn/fadeOut（MIDI 双参/Label 后二参同位）。
    pub fade_in: i32,
    pub fade_out: i32,
    /// Label 工厂三旗（SBBBII 中三 B）。
    pub looping: bool,
    pub is_3d: bool,
    pub stop_when_done: bool,
    /// StartSound 0x6f1f8180（FUN_6f1d0b50 解析成功→FUN_6f30ee60 门→
    /// FUN_6f222a00 派发）——记录面。
    pub started: bool,
    /// StopSound 0x6f1f8200（解析成功→FUN_6f22c100(fadeout, kill)）。
    pub stop_fadeout: bool,
    pub stop_kill: bool,
    /// KillSoundWhenDone 0x6f1efcb0（解析→FUN_6f21d3d0）。
    pub kill_when_done: bool,
}

// ===== E-0245 InitBlizzard 四族容器域（联盟/槽状态/Rect/Force+Filter）=====

/// force 句柄基（E-0245 事实面D：CreateForce 0x6f1ddfa0——AGILE 实例借出链
/// （E-0239 同链第五次互证）→`FUN_6f2651d0(实例,0)` 句柄注册〔幂等原语〕；
/// 产品=不透明唯一身份新分域，与 timer/hevent/group/sound/unit 分域）。
pub const FORCE_HANDLE_BASE: i32 = 0x9000_0000_u32 as i32;

/// filterfunc 句柄基（E-0245 事实面F：Filter 0x6f1e0720——code-id 哈希缓存
/// 命中同 wrapper 节点〔[ctx+0x210] 表=E-0211S Condition 叶缓存第二次互证〕
/// +每次调用新借出实例交换〔vt+0x7c 装码〕→`FUN_6f2651d0(实例,0)` 注册
/// ——**每次 Filter() 调用产新句柄**（新实例=新对象）；产品分域同上）。
pub const FILTER_HANDLE_BASE: i32 = 0xA000_0000_u32 as i32;

/// rect 句柄基（E-0245 事实面C：Rect 0x6f1ef590——借出链取 rect 实例+min/max
/// 折叠+`FUN_6f2651d0(实例,0)` 注册；产品分域同上）。
pub const RECT_HANDLE_BASE: i32 = 0xB000_0000_u32 as i32;

/// force 容器记录面（E-0245 事实面D：成员承载=force 联盟域代理 **+0x78 位掩码**
/// 〔bit=玩家槽〕——FUN_6f209e10 置位/`FUN_6f227050` 清位/`FUN_6f21cd80` 位测
/// 三体同掩码；枚举=清零重建〔`FUN_6f211290`〕门=[player+0x270]≠0）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ForceRecord {
    /// 成员位掩码（16 槽域——bit=玩家槽）。
    pub mask: u32,
    /// 当前过滤器域〔代理+0x38〕（ForceEnumPlayers 非空 filter 装入——
    /// 求值 vt+0x78=界外依赖，产品=记录承载）。
    pub filter: Option<i32>,
}

/// filterfunc 包装记录面（E-0245 事实面F：code-id 哈希缓存节点
/// node{+0 code_id, node[6] 当前实例}——同 code_id 重复调用命中同节点）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct FilterFuncRecord {
    /// JASS 函数进入字（code-id——vt+0x7c 装码实参）。
    pub code_id: i32,
    /// 缓存节点序（同 code_id 重复调用复用——引擎=node 复用+实例交换）。
    pub node_seq: u32,
}

/// rect 容器记录面（E-0245 事实面C：对象布局定谳 {+0x24 minY, +0x28 minX,
/// +0x2c maxY, +0x30 maxX} f32×4——构造体+四读侧对合；四输入先 min/max
/// 双对折叠再直写）。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct RectRecord {
    pub min_y: f32,
    pub min_x: f32,
    pub max_y: f32,
    pub max_x: f32,
}

/// location 容器记录面（E-0253 事实面E：Location 0x6f1f0c10——AGILE 借出
/// 实例 `{+0x24 x, +0x28 y}` f32×2 直写+句柄注册（借出形第二实参=1）；四
/// 读侧 GetLocationX/Y 0x6f1e3240/60 同偏移对偶，GetUnitLoc/GetStartLocation
/// Loc 复用同构）。解析失败四读恒返 0.0f（E-0253 §5 读侧定值）。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct LocationRecord {
    pub x: f32,
    pub y: f32,
    /// E-0292 勘误对齐（w36 R16）：RemoveLocation=延迟关系解除请求登记
    /// （同 vt+0x5c 槽族），不立即除名容器。
    pub destroy_requested: bool,
}

/// timerdialog 容器记录面（E-0253 事实面E：CreateTimerDialog 0x6f1deb90
/// timer 门→绑定 FUN_6f21a770→句柄注册；**null timer 收纳**=BJ 用法面
/// 〔MeleeInitVictoryDefeat `CreateTimerDialog(null)`——无 timer 对话框；
/// E-0251 M1 AGILE 门 null 静默零崩溃注记〕；TimerDialogSetTitle 0x6f1f8ec0
/// 串域解析→FUN_6f3b44c0 UI 写方沿留=记录承载）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct TimerDialogRecord {
    /// 绑定 timer 句柄（None=null timer 用法面）。
    pub timer: Option<i32>,
    /// 标题串 id（Set 实参原样；None=未设置/null 串）。
    pub title_id: Option<i32>,
    /// 显示旗（E-0278 面⑤：TimerDialogDisplay 0x6f1f8de0——解析器
    /// FUN_6f1d0c90→显示核 FUN_6f22bea0：绑定 timer `FUN_6f214810()`≠0
    /// 门→`[ECX+0x34]=flag`+显/隐对 FUN_6f34d020/6f3553e0；**timer 未绑=
    /// 门不写**；UI 链沿留=记录承载）。
    pub displayed: Option<bool>,
    /// 剩余时间（E-0278 面⑤：TimerDialogSetRealTimeRemaining 0x6f1f8e00
    /// ——解析门+绑定 timer 门→FUN_6f3b2d90 核：>0.0→`[+0x198]=1,
    /// [+0x19c]=值`；≤0.0→双清零。None=未置或清零面）。
    pub real_time_remaining: Option<f32>,
}

/// JASS dialog 记录面（E-0278 面①：DialogCreate 工厂 vt+0x1c ctor+句柄
/// 注册；DialogSetMessage 0x6f1dfbe0→FUN_6f22b910(dialog,串)＝
/// `FUN_6f2147e0()`≠0 门→FUN_6f3b1c30 UI 文本框写；DialogDisplay
/// 0x6f1dfb70＝**本地玩家门**〔`FUN_6f1c3330(*(u16*)(DAT_6fbe4238+0x28))`
/// 本地槽句柄≠解析句柄即静默〕+FUN_6f30e9a0()==0 门→显示核 FUN_6f22be40
/// ——UI 链〔FUN_6f357250 显示帧/销毁 thunk〕=glue 域沿留，产品=记录承载）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct DialogRecord {
    /// 消息串 id（SetMessage 实参原样；None=未设置）。
    pub message_id: Option<i32>,
    /// 按钮（添加序——AddButton/AddQuitButton 逐条 push）。
    pub buttons: Vec<DialogButtonRecord>,
    /// 显示旗（DialogDisplay 实参——本地玩家门后记录面；UI 链沿留）。
    pub displayed: Option<bool>,
}

/// dialog 按钮记录（E-0278 面①：AddButton=热键 param_3；AddQuitButton=
/// 热键 param_4+quit 旗（核第三参 1）+计分旗（核第四参=param_2））。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct DialogButtonRecord {
    /// 热键 int 实参。
    pub hotkey: i32,
    /// quit 按钮旗（AddQuitButton 恒 true）。
    pub quit: bool,
    /// 计分旗（AddQuitButton param_2；AddButton=None）。
    pub score_flag: Option<bool>,
}
/// 玩家科技树记录（E-0278 增补二 R10：CTechTree 域模型——per-fourCC
/// TTechTreeReg + 聚合计数器）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct TechTreeRecord {
    /// per-fourCC 登记（reg{+0x1c 活跃,+0x20 队列,+0x24 异态,+0x28 总数,
    /// +0x30 族旗 bit4 结构/bit8 第二}——FUN_6f211a10/21d400/20b240 域）。
    pub regs: BTreeMap<i32, TechTreeReg>,
    /// +0x54 在建结构数（bit4 族队列态——FUN_6f20b240/211a10 转换写）。
    pub queued_structures: i32,
    /// +0x58 完成结构数（bit4 族完成态）。
    pub done_structures: i32,
    /// +0x5c 第二族在建（bit8）。
    pub queued_second: i32,
    /// +0x60 第二族完成（bit8）。
    pub done_second: i32,
}

/// 单类型登记行（TTechTreeReg 形状）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TechTreeReg {
    /// +0x30 族旗（bit4=结构/bit8=第二族——GetOrAdd 分类门产物）。
    pub flags: u32,
    /// +0x1c 活跃数（211a10 param_2==0 转换 ++）。
    pub active_1c: i32,
    /// +0x20 队列数（211a10/20b240 -- 域）。
    pub queued_20: i32,
    /// +0x24 异态数。
    pub other_24: i32,
    /// +0x28 总数（211a10 ++/21d400 --）。
    pub total_28: i32,
}

impl TechTreeRecord {
    /// FUN_6f211a10（增/状态转换）：reg.total++；complete=true→
    /// [queued_20]--·[active_1c]++ 且 bit4→agg 54--·58++ / bit8→5c--·60++；
    /// false→[other_24]--（异态回收域）。聚合按 reg 族旗分族（FUN_6f211a10
    /// 对 +0x54/58 与 +0x5c/60 的 if/else 非互斥对偶——两族各自独立门，
    /// 此处按同形转录）。
    pub fn add_unit(&mut self, fourcc: i32, complete: bool) {
        let reg = self.regs.entry(fourcc).or_default();
        reg.total_28 += 1;
        let bit4 = reg.flags & 4 != 0;
        let bit8 = reg.flags & 8 != 0;
        if complete {
            reg.queued_20 -= 1;
            reg.active_1c += 1;
            if bit4 {
                self.queued_structures -= 1;
                self.done_structures += 1;
            }
            if bit8 {
                self.queued_second -= 1;
                self.done_second += 1;
            }
        } else {
            reg.other_24 -= 1;
        }
    }

    /// FUN_6f21d400（删）：reg.total--；bit4→58--/bit8→60--。
    pub fn remove_unit(&mut self, fourcc: i32) {
        let Some(reg) = self.regs.get_mut(&fourcc) else {
            return;
        };
        reg.total_28 -= 1;
        let bit4 = reg.flags & 4 != 0;
        let bit8 = reg.flags & 8 != 0;
        if bit4 {
            self.done_structures -= 1;
        }
        if bit8 {
            self.done_second -= 1;
        }
    }
}

/// 限时文本记录面（E-0278 面②：DisplayTimedTextFromPlayer 0x6f1dfd90＝
/// player 门→**玩家名前缀格式化**〔`FUN_6f24a890(1)+Ordinal_578(buf,0x400,
/// 串,1)`〕→`FUN_6f34f3a0(x,y,text,dur,-1)+FUN_6f357640` **HUD 控制台写对**
/// ；DisplayTimedTextToPlayer 0x6f1dfe70＝player 门+**本地玩家门**
/// FUN_6f249300（本地槽==player 槽比对）→同写对（无前缀）。写对深体=
/// HUD 域沿留，产品=记录承载；JASS real 按址传实参位=x/y/duration）。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct TimedTextRecord {
    /// 投递玩家槽（解析成功面；ToPlayer=本地命中面）。
    pub player_slot: i32,
    /// 位置/时长实参。
    pub x: f32,
    pub y: f32,
    pub duration: f32,
    /// 文本串 id。
    pub text_id: i32,
    /// 玩家名前缀（FromPlayer=true；ToPlayer=false）。
    pub prefix_player_name: bool,
}

// ===== 触发器事件 journal（刀16：执行链逐边落档+回放断言面） =====

/// journal 行（单调 seq——[`crate::tick_runtime`] 世界 journal 的执行域
/// 细粒度配对：注册→监听→fire→分发站→点火→动作环→帧栈执行全链）。
#[derive(Debug, Clone, PartialEq)]
pub struct TriggerJournalEntry {
    pub seq: u32,
    pub op: TriggerJournalOp,
}

/// journal 边（每条=一个可观察事件；行序=证据序：泵读数→族到期序（堆
/// 平键=注册序 tiebreak，E-0231 事实J）→分发站逐门→动作添加序）。
#[derive(Debug, Clone, PartialEq)]
pub enum TriggerJournalOp {
    /// 注册族 native 过桥成功（注册链⑤ `FUN_6f2651d0` Hevent 记录）：
    /// native/事件键（对象参数族 None=源侧承载）/目标触发器/返回句柄
    /// （TimerEvent=源句柄·timer 域；其余=Hevent 基+注册序）。
    Registered {
        native: &'static str,
        key: Option<u32>,
        trigger: i32,
        handle: i32,
    },
    /// GameState 格写差报（E-0248：SetIntegerGameState 整数差报
    /// FUN_6f10d5d0/SetFloatGameState float 差报 FUN_6f10e2c0——**值变化
    /// 门**后落边；同值写零边）。
    GameStateWritten {
        line: GameStateLine,
        state: i32,
        old: f32,
        new: f32,
    },
    /// 注册族结构化拒（①型门 FUN_6f1d1410/③值域门——锚=native fn VA；
    /// 引擎侧失败返面未取证=产品结构化拒）。
    RegistrationRejected { native: &'static str, va: u32 },
    /// 族1 监听挂载（`FUN_6f0437e0` 源代理订阅两通道——TimerStart ④自
    /// 订阅/TriggerRegisterTimerEvent 订阅体 FUN_6f25cce0）：节点序/到期
    /// （=族当前时刻+timeout）/周期位。
    Family1Armed {
        node_seq: u32,
        due: f32,
        periodic: bool,
    },
    /// GameTick 泵入口（桩 FUN_6f34d430→FUN_6f02efc0 门读数三参数）。
    Tick {
        gate_open: bool,
        paused: bool,
        now: f32,
    },
    /// 族 fire（四族到期序；family 0=族1 Relation Dispatch=JASS 面，
    /// 2/3/4=非 JASS 面形状行）。
    TimerFire {
        family: u8,
        node_seq: u32,
        due: f32,
        rearmed: bool,
        freed: bool,
    },
    /// 分发站 `FUN_6f27b0b0` 逐门结果（键+目标触发器+完整 outcome——
    /// Disabled/PendingDecrement/SourceInvalid/Fired/EvalBlocked）。
    Dispatched {
        trigger: i32,
        key: u32,
        outcome: DispatchOutcome,
    },
    /// 动作环单条执行（`FUN_6f279d80(0)`→`FUN_6f27a5e0` 虚调槽 7——fire
    /// 通路的 pending 弹取执行；进入字→结果）。
    ActionRun {
        entry: u32,
        outcome: Result<crate::script_runtime::stream_vm::VmExit, VmError>,
    },
    /// TimerStart 通路 handlerFunc 直执行（E-0231 事实K：timer 对象域
    /// 分发站/fire 门未转录〔未决⑨〕→handler 直执行=动作环等位）。
    TimerHandlerRun {
        handle: i32,
        entry: u32,
        outcome: Result<crate::script_runtime::stream_vm::VmExit, VmError>,
    },
    /// VM 0x15 尾重入排空（嵌套 TriggerExecute 动作环——引擎嵌套动作
    /// 环形；条目成功与否由外层运行结果承载〔失败传播〕）。
    ReentrantDrain { entries: Vec<u32> },
    /// 宿主侧按名运行（`run_named` 面——〈init〉/config/main/arming）。
    HostRun {
        name: String,
        /// Ran=false=FuncNotFound（引擎返回码 5）。
        ran: bool,
        /// 运行结果（Ran 时 Some；Err=结构化失败——NativeUnsupported 等）。
        outcome: Option<Result<crate::script_runtime::stream_vm::VmExit, VmError>>,
    },
    /// 组枚举收集（E-0269 §5 消费：GroupEnumUnitsInRange 重建完成——
    /// 组代理掩码重建的组域对账面）。
    GroupEnumCollected { group: i32, radius: f32, count: i32 },
    /// ForGroup 计划登记（E-0269 §5 消费：快照收集+code 存代理——宿主
    /// drive_forgroup 排空）。
    ForGroupPlanned {
        group: i32,
        entry: u32,
        members: i32,
    },
    /// ForGroup 单成员回调执行（E-0269 §5：跳板 FUN_6f2123d0=压槽 10→
    /// JASS 调用→弹槽 10→恒返 1 不早退）。
    ForGroupMemberRun {
        group: i32,
        entry: u32,
        member: i32,
        outcome: Result<crate::script_runtime::stream_vm::VmExit, VmError>,
    },
    /// 死亡事件发射（E-0263 消费：FUN_6f65e170 死亡发射体面——前提=死亡
    /// 跨越已由世界域裁定〔E-0247 单一源 death_gate/receive_damage 管线；
    /// 管线 journal 零死亡发射键=E-0240 消费注记：真实分发=trigger_events
    /// 域〕。垂死单位+击杀源读数显式输入）。
    DeathEmitted {
        /// 垂死单位句柄（单位自桶宿主）。
        unit: i32,
        /// 击杀源（None=无归因——产品读数显式输入）。
        killer: Option<i32>,
    },
    /// 死亡链单键激发核（FUN_6f245080(key,source) 转录，E-0263 §5 体级：
    /// CScriptEvent{+8=key,+0x10=source} 构造+ctx 压槽3（FUN_6f26b980）+
    /// 源句柄注册（FUN_6f2651d0(source,1)=GetTriggerUnit 族底座）+tag
    /// "dcsw" 源活性门→this->vt slot4 分发→FUN_6f2662e0 回收）。在册门
    /// FUN_6f0566d0 零注册短路=不发本边（引擎序：gate 先于 AGILE 借出）。
    DeathFireCore {
        /// 激发键（死亡族三键序见 [`death_emission_keys`]——E-0247 发射链）。
        key: u32,
        /// CScriptEvent 源（+0x10——垂死单位句柄）。
        source: i32,
        /// 源活性门读数（"dcsw" vt+0x1c——显式输入）。
        source_valid: bool,
        /// 分发宿主桶（E-0263 §5 asm 钉三桶——勘正 E-0247「全域带」）。
        bucket: DeathBucket,
    },
    /// 区域事件发射（E-0267 消费：跨格检测站→白名单转发→region 路由→
    /// 静态单例派发的**火面入边**——检测链模型=`world_runtime::
    /// region_detect`，本边=region 树槽5 桶走查下游〔E-0263 §3〕）。
    RegionEmitted {
        /// 事件键（0x80205=enter/0x80206=leave——drain 体栈构 CScriptEvent
        /// `键=0x80206-(flag!=0)`）。
        key: u32,
        /// region（静态单例 +0x14 extra 槽承载）。
        region: i32,
        /// 进/出单位（source=provider 链解析）。
        unit: i32,
    },
    /// 区域链单键激发核（E-0267 消费：pending 键 0x80275→drain
    /// FUN_6f259b80 的产品面——CScriptEvent{键,source} 构造+region 绑定门
    /// 〔注册行 [reg+0x34]〕+filter 门〔[reg+0x38] vt+0x78——评价结果=
    /// 调用方显式输入，filterfunc VM 调用接线=下一刀〕）。
    RegionFireCore {
        /// 激发键（0x80205/0x80206）。
        key: u32,
        /// CScriptEvent 源（进/出单位句柄）。
        source: i32,
        /// region 绑定门读数。
        region: i32,
        /// filter 门读数（None=无 filter 注册；Some=评价结果）。
        filter_pass: Option<bool>,
    },
    /// 玩家结果裁决发射（E-0266 消费：RemovePlayer→FUN_6f24bee0——写格+
    /// fire+出站命令广播+容器+0x270=2 的入边；解析失败静默=零边）。
    PlayerResultEmitted {
        /// 玩家槽。
        slot: i32,
        /// 结果码（PLAYER_GAME_RESULT {VICTORY=0,DEFEAT=1,TIE=2,NEUTRAL=3}）。
        result: i32,
    },
    /// 玩家结果链激发核（result 1→键 0x8020d/2→0x8020e；NEUTRAL/其他零
    /// fire；源玩家绑定门=registered_for_player）。
    PlayerResultFireCore {
        /// 激发键。
        key: u32,
        /// 源玩家槽。
        slot: i32,
    },
    /// else 支清格（槽非 PLAYING 时读格非零双检→FUN_6f24cf30(0)）。
    PlayerResultCleared { slot: i32 },
    /// 物品事件发射（E-0309 消费：`Unit_Emit{Drop,Pickup,UseItem}@0x6f65c8b0/0x6f65d5c0/
    /// 0x6f660470`——玩家带 wrapper＋单位自桶原语两键序，玩家键先）。
    ItemEmitted {
        /// 事件种类（玩家键 Drop=0x80230／Pickup=0x80231／Use=0x80232）。
        kind: crate::world_runtime::item::ItemEventKind,
        /// 持有单位句柄（wrapper `FUN_6f24d3c0(unit)` 填充——E-0263 raw）。
        unit: i32,
        /// 被操作物品句柄（wrapper `FUN_6f24ce50(item)` 填充——E-0263 raw）。
        item: i32,
    },
    /// 物品事件单键激发核（玩家键＝`FUN_6f245080(键, ctx)`〔E-0263 §5；物品三键
    /// wrapper `0x6f243290/0x6f2437b0/0x6f244e90` 同形：gate→借出→三填充→fire 核〕；
    /// 单位键＝`FUN_6f65d6e0` 单位自桶发射原语）。在册门 `FUN_6f0566d0` 零注册短路
    /// ＝不发本边（引擎序：gate 先于 AGILE 借出/fire 核）。
    ItemFireCore {
        key: u32,
        unit: i32,
        item: i32,
        /// 源活性门读数（"dcsw" vt+0x1c——显式输入）。
        source_valid: bool,
        /// 分发宿主桶（玩家键＝owner 玩家对象桶／单位键＝单位自桶）。
        bucket: ItemBucket,
    },
}

// ===== config/main 体面状态域（E-0211 增补V） =====

/// player 句柄基（Player native 产品面身份——引擎=host+0x58 槽表读+FUN_6f2651d0
/// 幂等注册：同对象返既有句柄〔哈希查体级钉定〕，句柄值基 0x100000；产品=
/// 稳定身份分域，同槽幂等=PLAYER_HANDLE_BASE+index）。
pub const PLAYER_HANDLE_BASE: i32 = 0x3000_0000;

/// 起始位置记录（FUN_6f1cd480 体：记录基=host+index*0x2c——x@+0xac/
/// y@+0xb0（real 位型间接读）/已定义旗@+0xd0=1）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StartLocationRecord {
    pub x: f32,
    pub y: f32,
    /// `[base+0xd0]=1`（DefineStartLocation 写 1——"已定义"旗如实承载）。
    pub defined: bool,
    /// 记录 +0xbc prio 数组条目数（SetStartLocPrioCount 0x6f1f6b40→
    /// FUN_6f1cbf10〔ECX 折叠〕→FUN_6f1cb550 重定尺寸器——容器机械沿留
    /// W-③，产品=计数承载，同 SetTeams 重定尺寸器先例）。
    pub prio_count: Option<i32>,
    /// 记录 +0xbc 指针数组 8B 条目 {对方槽, 优先级}（FUN_6f1cbf30：
    /// entry=[rec+0xbc]+index*8；native 级门=四参 <0xc,<0xc,<0xc,<3）。
    pub prio: Vec<(i32, i32)>,
}

/// 玩家槽对象写域记录面（E-0211 增补W B 表：FUN_6f1d03d0 解析成功前提
/// 下的对象偏移承载；解析失败=静默 no-op——产品=玩家句柄域判别近似 W-④）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct PlayerSlotRecord {
    /// 对象 +0x274（SetPlayerStartLocation 0x6f1f6300）。
    pub start_location: i32,
    /// 对象 +0x264（SetPlayerColor 0x6f1f60d0）。
    pub color: i32,
    /// 对象 +0x268（SetPlayerController 0x6f1f60f0；尾调 FUN_6f24d8a0
    /// 会话聚合位掩码源未取=W-② 沿留不建模）。
    pub controller: i32,
    /// 对象 +0x25c（SetPlayerRacePreference 0x6f1f62a0 位合并
    /// `(old^new)&0x40^new`——bit6=RACE_PREF_USER_SELECTABLE(64) 取旧值
    /// 保留；SetPlayerRaceSelectable 0x6f1f62d0 独占写 bit6）。
    pub race_flags: u32,
    /// SetPlayerTeam 0x6f1f63e0→FUN_6f1bf6b0(team, 槽字节)——队伍成员
    /// 登记容器体沿留 W-③，产品=记录承载。
    pub team: Option<i32>,
}

/// 会话宿主单例 `DAT_6fbe4238` 产品面（增补V 五体共域定谳：SetPlayers/
/// Player/SetTeams/DefineStartLocation/SetMapName 族同宿主 thiscall）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct MapHostState {
    /// host+0x44 dword（SetPlayers 0x6f1f64a0 直写——字节消歧 24B）。
    pub players: Option<i32>,
    /// host+0x98 队伍数组子域计数（SetTeams 0x6f1f6b70→FUN_6f1cbb20 重定
    /// 尺寸器 this[1]——增=新槽 0x10 步进清零/减=FUN_6f1bbec0 逐槽析构；
    /// 产品=计数承载，容器机械不建模）。
    pub teams: Option<i32>,
    /// 地图信息对象（*(host+0x30)）+0x48 **byte**（SetGamePlacement
    /// 0x6f1f56a0：`mov al,[ebp+8]; mov [ecx+0x48],al`——低字节承载）。
    pub placement: Option<i32>,
    /// 地图信息对象+0x4（SetMapName 0x6f1f5f20：串 id→FUN_6f1fba20 解析链
    /// →FUN_6f051310 RCString 引用赋值 setter）。**产品=实参串 id 原样**：
    /// 引擎存解析后节点（TRIGSTR_ 前缀→FUN_6f6d0fa0 atoi 后缀→FUN_6f6d0ca0
    /// wts 表查，miss→DAT_6f950d90=空串；非 TRIGSTR→原 cstr）——解析链与
    /// wts 表域归 mapload 串表面（本刀白名单外），文本经
    /// [`TickExecDomain::string_text`] 消费侧解析。
    pub name_id: Option<i32>,
    /// 地图信息对象+0x10（SetMapDescription 0x6f1f5e90 同形双体）。
    pub description_id: Option<i32>,
    /// 起始位置记录表（FUN_6f1cd480——无界检查如实：引擎索引越界=host
    /// 域外原始写 UB，产品=BTreeMap 承载任意 index）。
    pub start_locations: BTreeMap<i32, StartLocationRecord>,
    /// 玩家槽写域（E-0211 增补W：键=槽号；FUN_6f1d03d0 解析+对象偏移记录面）。
    pub players_state: BTreeMap<i32, PlayerSlotRecord>,
    /// host+0x30 地图信息对象+0x34（GetGameTypeSelected 0x6f1e2790 字节
    /// 直读：`mov eax,[host]; mov eax,[eax+0x30]; mov eax,[eax+0x34];
    /// and eax,~8`——GAME_TYPE_BLIZ=8 位被剥；+0x34 写方=map load
    /// 域未取 W-①，产品=显式输入，缺省 0〔六分支无一命中→InitGenericPlayerSlots
    /// else 空〕）。
    pub game_type_selected: Option<i32>,
    // ===== E-0245 会话域读面（写方均沿留=显式输入先例 game_type_selected） =====
    /// 玩家对象 **+0x270** 槽状态（GetPlayerSlotState 0x6f1e3fe0 dword 原样
    /// 返回；ForceEnumPlayers 枚举门≠0 同字段双消费互证）。写方=会话/大厅
    /// 运行域未取（未决④）——显式输入，缺省=空槽 EMPTY(0)（解析失败返 0
    /// 同值）。
    pub slot_states: BTreeMap<i32, i32>,
    /// 玩家对象 **+0x268** 会话注入面（GetPlayerController 0x6f1e3cc0 dword
    /// 返回；SetPlayerController 写域已建模=players_state 记录。对象初值/
    /// 会话写方未证〔未决④〕——显式输入；读序=players_state 记录优先
    /// 〔config 带后写覆盖〕，缺省=5〔MAP_CONTROL_NONE，与解析失败返面
    /// 同值——注记近似〕）。
    pub session_controllers: BTreeMap<i32, i32>,
    /// host+0x30 地图信息对象 **+0x47 byte**（GetGameSpeed 0x6f1e2780 字节
    /// 直读；V 档 placement@+0x48 邻位）。写方=装载/大厅域沿留——显式输入
    /// 缺省 0（MAP_SPEED_SLOWEST）。
    pub game_speed: Option<i32>,
    /// **host+0x34 对象**（雾旗域第四对象——新事实）+0x14 dword
    /// （IsFogEnabled 0x6f1e7960）。写方=会话域沿留——显式输入缺省 0
    /// （返回原 dword，JASS B 非 0 即真）。
    pub fog_enabled: Option<i32>,
    /// 同对象 **+0x10 dword**（IsFogMaskEnabled 0x6f1e7970）。
    pub fog_mask_enabled: Option<i32>,
    /// 全局版本 dword **[0x6fb592f0]**（VersionGet 0x6f1fb6d0 单 mov 读）。
    /// **静态镜像=0xffffffff（-1 哨兵）如实**；运行期写方=版本/模式域沿留
    /// ——显式注入面（Booty Bay TFT 会话预期注入 1；-1≠0 同走 V1 分支）。
    pub version: Option<i32>,
    /// 版本支持表 **`[ver*4 + 0x6fbb80e0]`**（VersionSupported 0x6f1fb6e0 直读两
    /// 格）。该址落 `.data` **原始数据之外**（加载为零的未初始化尾段），运行期
    /// 写方未取证——显式注入面，缺省未知（native 结构化拒）。
    pub version_supported: Option<[i32; 2]>,
    /// SetAllItemTypeSlots 0x6f1f3e60（单 callee 转发 FUN_6f412550——物品栏
    /// 槽布局域体未取=依赖接口；产品=记录形）。
    pub item_type_slots: Option<i32>,
    /// SetAllUnitTypeSlots 0x6f1f3e70（转发 FUN_6f4125a0——库存槽布局域）。
    pub unit_type_slots: Option<i32>,
    // ===== E-0253 读侧显式输入面（写方=会话/大厅域沿留——先例 slot_states） =====
    /// 玩家对象 **+0x260** race（GetPlayerRace 0x6f1e3d70 dword 读；缺省
    /// **0**=显式输入缺省注记——引擎对象初值/会话写方未证；解析失败缺省
    /// =1（RACE_HUMAN 非零缺省，E-0253 §6 体级）。玩家表 race pref 对齐
    /// 值由宿主注入（Booty Bay={0:1,1:2}）。
    pub races: BTreeMap<i32, i32>,
    /// 玩家对象 **+0x26c** AI 难度（GetAIDifficulty 0x6f1e1500 dword 读；
    /// 解析失败=0，E-0253 §6 体级）。对象初值/会话写方未证——显式输入，
    /// 缺省=空表（读 miss→0 同解析失败面；melee 图配置不写此域，仅 AI
    /// 槽消费——Blizzard.j MeleeAI 难度分档三值驱动）。
    pub ai_difficulties: BTreeMap<i32, i32>,
    /// host+0x30 地图信息对象 **+0x38 位域 dword**（IsMapFlagSet 0x6f1e7e50
    /// 位测——E-0253 新域事实）。写方=map load/会话域沿留——显式输入缺省 0
    /// （无旗置位：MAP_RANDOM_HERO 等全 unset）。
    pub map_flags: Option<u32>,
    /// **[host+0x2a] word**（GetLocalPlayer 0x6f1e3150=FUN_6f30e990→word 读
    /// ——E-0253 字节直读）。**⑮ 张力沿引**：与 E-0245 §2「本机槽 ushort
    /// [host+0x28]」邻位双 word 并存候选，裁决归 E-0245/E-0211 归属窗——
    /// 产品取 +0x2a 面（本档字节直读优先）。写方=会话域沿留——显式输入
    /// 缺省 0。
    pub local_slot: Option<i32>,
}

/// GetCameraMargin 偏好输入（FUN_6f02a380 偏好 int getter 双路的产品面：
/// 内存覆盖表路 FUN_6f022250/偏好读路 FUN_6f18aff0——运行期用户配置，
/// 静态无值=显式输入；缺省 0〔asm `PUSH 0x0`〕）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CameraMarginsPrefs {
    /// 键 "left"@0x6f967050（t=0 臂——common.j CAMERA_MARGIN_LEFT=0）。
    pub left: Option<i32>,
    /// 键 "right"@0x6f967068（t=1）。
    pub right: Option<i32>,
    /// 键 "top"@0x6f967070（t=2）。
    pub top: Option<i32>,
    /// 键 "bottom"@0x6f967074（t=3）。
    pub bottom: Option<i32>,
}

impl CameraMarginsPrefs {
    /// GetCameraMargin(t)（0x6f1e1a20）：四臂跳表@0x6f1e1a74 读键串→
    /// FUN_6f02a380(section="CameraMargins"@0x6f967058, 键, 缺省 0)→
    /// `CVTDQ2PS × MULSS [0x6f95d80c=128.0f]`；t>3 default 臂 EAX=0（XOR
    /// 先行）→0.0。
    pub fn margin(self, margin_type: i32) -> f32 {
        let v = match margin_type {
            0 => self.left,
            1 => self.right,
            2 => self.top,
            3 => self.bottom,
            _ => Some(0), // default 臂：EAX 已 XOR 清零——×128.0=0.0。
        }
        .unwrap_or(0);
        (v as f32) * 128.0
    }
}

/// SetMapMusic 记录（0x6f1f5ef0→JMP FUN_6f33ce60：`DAT_6fbe5d80=fadeRate`
/// 直写+Ordinal_501("Music") 域 intern；播放链=E-0129 事实④ FUN_6f33b540
/// 环——运行期域不建模）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MapMusicState {
    /// music 串 id（FUN_6f0516f0 访问前实参）。
    pub music_id: i32,
    /// random 位（`CMP [EBP+0xc],0`）。
    pub random: bool,
    /// fadeRate **位型**（random≠0→`CMOVNZ ESI,-1`=0xFFFFFFFF；否则=
    /// fadeInInterval 实参位型——DAT_6fbe5d80 直写值）。
    pub fade_bits: u32,
}

/// 呈现域记录面（SetDayNightModels/SetMapMusic/SetCameraBounds——引擎
/// 深层域=光照回调族/播放链/相机运行期矩阵，均不建模=记录面沿守）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct PresentationState {
    /// day 模型串 id（FUN_6f366f10 param_1 非 0 支——[game+0x3bc] 光照域
    /// [+0x338] 惰建+回调对 FUN_6f18ed70/6f18ecb0 安装）。
    pub day_model_id: Option<i32>,
    /// night 模型串 id（对称支 [+0x33c]）。
    pub night_model_id: Option<i32>,
    pub music: Option<MapMusicState>,
    /// SetCameraBounds 8 输入浮点（FUN_6f345420：四角 FUN_6f347ae0 变换→
    /// min/max 折叠存 +0x4cc..+0x4d8+四角 +0x550..+0x56c——变换=运行期
    /// 角度矩阵〔FUN_6f347b80：π/2−θ 覆写〕静态不可折算，产品=输入记录）。
    pub camera_bounds: Option<[f32; 8]>,
    // ===== E-0253 相机写方/Preloader 沿留记录面 =====
    /// SetCameraPosition 0x6f1f4200（CGameUI 双门→FUN_6f346440——相机主
    /// 写方体未逐=沿留归 camstate/camctx 窗；产品=输入记录）。
    pub camera_position: Option<(f32, f32)>,
    /// SetCameraQuickPosition 0x6f1f4250（无门直调 FUN_6f34da20+FUN_6f346210
    /// 第二写方——实参形吞警戒，业务语义沿留；产品=输入记录）。
    pub camera_quick_position: Option<(f32, f32)>,
    /// Preloader 0x6f1f2190 串 id 序（FUN_6f048c10 装载原语双调+关联装载带
    /// ——E-0221 Preload 域沿留；产品=实参串 id 记录；null/空串静默不入表）。
    pub preloads: Vec<i32>,
}

/// Convert* 恒等族块界（E-0211 增补T：0x6f1db6d0..0x6f1db9f0 连续 44 个
/// native 全域 `return param_1`——块字节读 `55 8B EC 8B 45 08 5D C3` 每
/// 0x10 对齐 0xCC 填充 + 44 体伪码全等；块界内 NATIVE_TABLE 条目即本族）。
pub const CONVERT_BLOCK_LO: u32 = 0x6f1d_b6d0;
/// 块尾开区间（0x6f1db9f0=CopySaveGame，非本族）。
pub const CONVERT_BLOCK_HI: u32 = 0x6f1d_b9f0;

/// 名→块内恒等族判定（机械推导=NATIVE_TABLE fn_va 落块界；表内该带 44 条
/// sig 全形 `(I)H*;`——枚举句柄值即整值本身）。
pub fn is_convert_identity(name: &str) -> bool {
    jass::native(name).is_some_and(|e| e.fn_va >= CONVERT_BLOCK_LO && e.fn_va < CONVERT_BLOCK_HI)
}

/// 族1 订阅目标（[node+0x18] 分发站宿主对象的产品面——E-0231 事实J：
/// 族1 fire 虚调 vt 槽3=CTriggerWar3 分发站同槽）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FireTarget {
    /// TriggerRegisterTimerEvent 订阅：目标触发器+隐式源句柄（订阅缺省源
    /// this[2] 计数共享——E-0231 x..y；产品=隐式源句柄，ctx 槽 5 读回面）。
    Trigger { trigger: i32, source_handle: i32 },
    /// TimerStart 自订阅：timer 对象（handlerFunc 通道——E-0231 事实K）。
    Timer { handle: i32 },
    /// AI 线程定时（`CAiThread::ScheduleTimer@0x6f892360`→E-0231 族 1 的
    /// 一次性 `0xd01bf` 投递；E-0330 增补二 §3.2／T01–T07）。`slot`=拥有者
    /// 玩家槽、`thread`=线程槽号——fire 时投到 `CAiThread::OnTimer@0x6f8924a0`
    /// （世界活跃门＋暂停门），不是 JASS 订阅面。
    AiThread { slot: i32, thread: usize },
}

/// Timer 对象（FUN_6f20d9a0 惰建于 [timer+0x40] 子对象+FUN_6f1f5650
/// handlerFunc 落 [子对象+0x24]——ae/af..ai 轮布局勘正后的产品面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimerObject {
    /// FUN_6f1f5650 登记的 JASS 回调进入字（None=未登记）。
    pub handler_entry: Option<u32>,
    /// [timer+0x40] 惰建+排程已发生（TimerStart ①③ 步幂等面）。
    pub started: bool,
    /// PauseTimer 0x6f1f1b00（E-0269 补记十：核 6f2227f0=vt+0x4c(node,1)
    /// 队列挂起虚调——产品=到期抑制旗；引擎=先于到期挂起，产品=到期抑制
    /// ——观察面一致〔无 ResumeTimer native，重挂=TimerStart 重排〕；
    /// **周期重臂抑制=沿留**，需 timer_domain 深集成）。
    pub paused: bool,
    /// DestroyTimer 0x6f1df790（E-0292 定谳）：解析门三重静默门（句柄
    /// miss/代理桶 {+0xc,+0x10} null·≠lga+·+0x20 已设）→尾跳
    /// [CTimerWar3 vt+0x5c]=0x6f0385d0（槽23 全族继承基表——CTimerWar3/
    /// CForce/CRectWar3 三表直证）→0x6f10a830 登记一次性
    /// CSiRequest\<VPrRelation\> 延迟关系解除请求（幂等门=桶+0x20）。
    /// **引擎无立即容器除名/排程取消**（真回收=请求泵，未取证=
    /// E-0292 未决①）——产品=一次性旗标，不除名 timers（后续
    /// TimerGetElapsed/PauseTimer 仍命中=泵未跑行为）；重复
    /// DestroyTimer 静默（幂等）。
    pub destroy_requested: bool,
}

/// sig 参数数（与 jass_runtime/jass_trigger 测试同口径的机械解析：`;` 跳过、
/// `H`+小写串=handle 单参、`B/C/I/R/S/V` 单字母各一参——E-0211 消费注记
/// 「签名参数文法第四形态」全扫描规则）。
pub fn sig_argc(sig: &str) -> usize {
    let body = &sig[1..sig.find(')').unwrap()];
    let b = body.as_bytes();
    let mut n = 0;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b';' | b' ' => i += 1,
            b'H' => {
                i += 1;
                while i < b.len() && b[i].is_ascii_lowercase() {
                    i += 1;
                }
                n += 1;
            }
            b'B' | b'C' | b'I' | b'R' | b'S' | b'V' => {
                i += 1;
                n += 1;
            }
            _ => i += 1,
        }
    }
    n
}

/// sig 返回槽型（`)` 后首字母——尾分号变体同解析；H/C→handle 型）。
pub fn sig_ret(sig: &str) -> u8 {
    let r = &sig[sig.find(')').unwrap() + 1..];
    match r.as_bytes().first() {
        Some(b'B') => slot_kind::BOOLEAN,
        Some(b'I') => slot_kind::INTEGER,
        Some(b'R') => slot_kind::REAL,
        Some(b'S') => slot_kind::STRING,
        Some(b'H') | Some(b'C') => slot_kind::HANDLE,
        _ => 0,
    }
}

/// 触发器域 native 名集（增补M 对象域——经 [`TriggerHost::call`] 单一分派）。
const TRIGGER_DOMAIN: &[&str] = &[
    "CreateTrigger",
    "Condition",
    "And",
    "Or",
    "Not",
    "TriggerAddCondition",
    "TriggerAddAction",
    "TriggerExecute",
    "TriggerExecuteWait",
    "TriggerEvaluate",
    "DestroyTrigger",
    "TriggerClearActions",
];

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

/// GameTick 执行域核心（native 桥+四域状态）。
#[derive(Debug, Default)]
pub struct TickExecCore {
    /// 触发器对象域（增补M/M⑤）。
    pub host: TriggerHost,
    /// 事件注册族（增补P M②——注册侧）。
    pub registry: TriggerEventRegistry,
    /// 定时器管理器域四族（E-0231 事实J——族1=JASS 面）。
    pub timer_domain: TimerDomain,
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
    /// ctx 槽 3（trigger player：GetTriggerPlayer 0x6f1e5df0 字节直读
    /// 17B=`session; PUSH 3; CALL 6f26b670`——与槽 10/11 同族；fire 窗
    /// 置位语义=player 事件桶〔E-0263 压槽3=源——桶型定源产品面待证〕，
    /// 宿主/测试显式注入，缺省缺席=结构化拒〔GetTriggerUnit 同策〕）。
    pub(crate) ctx_slot3: Option<i32>,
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
    /// 类型树子关系（E-0278m：config+0x16c/+0x170 子列表——FUN_6f323bd0
    /// 计数/FUN_6f323bf0 取子；显式供给面）。
    typed_children: BTreeMap<i32, Vec<i32>>,
    /// 第二族关系（config+0x178/+0x17c stride 0xc——FUN_6f3272e0 计数/
    /// FUN_6f327320 取项；显式供给面）。
    typed_second_family: BTreeMap<i32, Vec<i32>>,
    /// 字面量串表快照（编译产物 symtab——桥内串 id 解析面；运行期串堆
    /// =会话域不达桥，运行期拼串名解析沿留注记）。
    literal_strings: Vec<String>,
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
}

impl TickExecCore {
    pub fn new() -> Self {
        TickExecCore {
            host: TriggerHost::new(),
            registry: TriggerEventRegistry::new(),
            timer_domain: TimerDomain::default(),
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
            ctx_slot3: None,
            ctx_event_field20: None,
            ctx_event_field2c: None,
            ctx_event_field44: None,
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
            journal: Vec::new(),
            map_host: MapHostState::default(),
            camera_margins: CameraMarginsPrefs::default(),
            presentation: PresentationState::default(),
            game_ui_alive: true,
            sounds: BTreeMap::new(),
            sound_environment: None,
            next_sound_handle: SOUND_HANDLE_BASE,
            units: BTreeMap::new(),
            next_unit_handle: UNIT_HANDLE_BASE,
            world_store: crate::entity_store::EntityStore::new(),
            unit_entity: BTreeMap::new(),
            unit_position_source: None,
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
            quest_board: crate::world_runtime::quest_board::QuestBoardState::new(),
            spell_defs: std::collections::BTreeMap::new(),
            spell_abilities: std::collections::BTreeMap::new(),
            player_ability_avail:
                crate::world_runtime::spell::ability::PlayerAbilityAvailability::default(),
            spell_orders: crate::world_runtime::spell::orders::OrderTable::default(),
            spell_order_queues: std::collections::BTreeMap::new(),
            ctx_order_event: None,
            spell_event_ctx: None,
            spell_event_log: Vec::new(),
            spell_reset_remaining: 0.0,
            terrain_widget: crate::world_runtime::terrain_widget::TerrainWidgetState::default(),
            fx_env: crate::world_runtime::fx_env::FxEnvState::new(),
            cache_hashtable: crate::world_runtime::cache_hashtable::CacheHashtableState::new(),
            unit_attrs: crate::world_runtime::unit_attrs::UnitAttrState::new(),
            camera_fog: crate::world_runtime::camera_fog::CameraFogState::new(),
            doodad_audio: crate::world_runtime::doodad_audio::DoodadAudioState::new(),
            player_trig_geom: crate::world_runtime::player_trig_geom::PlayerTrigGeomState::new(),
            ai: crate::world_runtime::ai::AiWorldState::new(),
            waygate_slots: BTreeMap::new(),
            cheat_commands: std::collections::BTreeSet::new(),
            multiplayer: false,
            replay: false,
            misc_ui_flow: crate::world_runtime::misc_ui_flow::MiscUiFlowState::new(),
        }
    }

    /// AI 脚本域只读视图（E-0330 AI1–AI8）。
    pub fn ai(&self) -> &crate::world_runtime::ai::AiWorldState {
        &self.ai
    }

    /// AI 脚本域可变视图（E-0330 AI1–AI8；宿主/测试显式注入面）。
    pub fn ai_mut(&mut self) -> &mut crate::world_runtime::ai::AiWorldState {
        &mut self.ai
    }

    /// 单位状态与属性域只读视图（E-0318 U1–U8）。
    pub fn unit_attrs(&self) -> &crate::world_runtime::unit_attrs::UnitAttrState {
        &self.unit_attrs
    }

    /// 单位状态与属性域可变视图（E-0318 U1–U8）。
    pub fn unit_attrs_mut(&mut self) -> &mut crate::world_runtime::unit_attrs::UnitAttrState {
        &mut self.unit_attrs
    }

    /// 镜头与战争迷雾域只读视图（E-0323 C1–C5）。
    pub fn camera_fog(&self) -> &crate::world_runtime::camera_fog::CameraFogState {
        &self.camera_fog
    }

    /// 镜头与战争迷雾域可变视图（E-0323 C1–C5）。
    pub fn camera_fog_mut(&mut self) -> &mut crate::world_runtime::camera_fog::CameraFogState {
        &mut self.camera_fog
    }

    /// 可破坏物/装饰物/可跟踪物＋声音/音乐域只读视图（E-0324 D1–D5）。
    pub fn doodad_audio(&self) -> &crate::world_runtime::doodad_audio::DoodadAudioState {
        &self.doodad_audio
    }

    /// 可破坏物/装饰物/可跟踪物＋声音/音乐域可变视图（E-0324 D1–D5）。
    pub fn doodad_audio_mut(
        &mut self,
    ) -> &mut crate::world_runtime::doodad_audio::DoodadAudioState {
        &mut self.doodad_audio
    }

    /// 玩家/触发器/几何/计时器域只读视图（E-0327 P1–P5）。
    pub fn player_trig_geom(&self) -> &crate::world_runtime::player_trig_geom::PlayerTrigGeomState {
        &self.player_trig_geom
    }

    /// 玩家/触发器/几何/计时器域可变视图（E-0327 P1–P5）。
    pub fn player_trig_geom_mut(
        &mut self,
    ) -> &mut crate::world_runtime::player_trig_geom::PlayerTrigGeomState {
        &mut self.player_trig_geom
    }

    /// 触发指定单位 `CBuffTimedLife` 到期致死链（E-0327 D4.7：`0xd01c4 -> vt+0x1a8 -> SetWidgetLife(0.0f)`）。
    pub fn expire_unit_timed_life(&mut self, unit: i32) -> bool {
        crate::script_runtime::player_trig_geom_natives::expire_unit_timed_life(self, unit)
    }

    pub(crate) fn alloc_rect_crate(&mut self, rec: RectRecord) -> i32 {
        let h = self.next_rect_handle;
        self.next_rect_handle = self.next_rect_handle.wrapping_add(1);
        self.rects.insert(h, rec);
        h
    }

    pub(crate) fn family_now_crate(&self) -> f32 {
        self.family_now()
    }

    /// 族1 节点序号分配（与 JASS 定时器共用一处计数器——同一族堆内 seq 必须
    /// 唯一，`targets` 键域不得撞车）。
    pub(crate) fn next_node_seq_crate(&mut self) -> u32 {
        self.next_node_seq()
    }

    /// 登记族1 订阅目标（AI 线程定时器面：`FireTarget::AiThread`）。
    pub(crate) fn set_fire_target(&mut self, seq: u32, target: FireTarget) {
        self.targets.insert(seq, target);
    }

    /// 除名族1 订阅目标（作废/回收）。
    pub(crate) fn clear_fire_target(&mut self, seq: u32) {
        self.targets.remove(&seq);
    }

    /// 作废族1 堆内某 seq 的节点（`[node+0x10] |= 0x10000`——T04 真字节：
    /// 旧节点留在堆里直到被弹出，弹出时使能门不过＝零 fire 零重臂）。
    pub(crate) fn cancel_family1_seq(&mut self, seq: u32) -> bool {
        let mut hit = false;
        for node in self
            .timer_domain
            .families[0]
            .heap
            .iter_mut()
            .filter(|n| n.seq_014 == seq)
        {
            node.flags_010 |= crate::tick_consumers::NODE_CANCELLED_FLAG_010;
            hit = true;
        }
        hit
    }

    /// 世界活跃门读数（`CAiThread::OnTimer` 首门）。
    pub(crate) fn ai_world_active(&self) -> bool {
        self.ai_world_active
    }

    /// 世界活跃门写面（宿主在世界建成后置真——stopmap 车道 F_WORLD 站）。
    pub fn set_ai_world_active(&mut self, active: bool) {
        self.ai_world_active = active;
    }

    /// 取走桥内字面量串表（AI 线程运行窗切表用；调用点负责复原）。
    pub(crate) fn take_literal_strings(&mut self) -> Vec<String> {
        std::mem::take(&mut self.literal_strings)
    }

    pub(crate) fn rearm_timer_node_crate(&mut self, handle: i32, duration: f32, periodic: bool) {
        let seq = self.next_node_seq();
        let face = timer_start_e0231(self.family_now(), duration, periodic, seq, true);
        let due = face.node.due_04;
        self.targets.insert(seq, FireTarget::Timer { handle });
        self.timer_domain.insert(0, face.node);
        self.journal_push(TriggerJournalOp::Family1Armed {
            node_seq: seq,
            due,
            periodic,
        });
    }

    /// 统一声音句柄分配（与既有 `CreateMIDISound`/`CreateSoundFromLabel` 共用 `SOUND_HANDLE_BASE` 序）。
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn alloc_sound_handle(
        &mut self,
        midi: bool,
        label_id: i32,
        looping: bool,
        is_3d: bool,
        stop_when_done: bool,
        fade_in: i32,
        fade_out: i32,
    ) -> i32 {
        let h = self.next_sound_handle;
        self.next_sound_handle += 1;
        self.sounds.insert(
            h,
            SoundRecord {
                midi,
                label_id,
                looping,
                is_3d,
                stop_when_done,
                fade_in,
                fade_out,
                ..SoundRecord::default()
            },
        );
        h
    }

    pub(crate) fn adjust_player_food_used(&mut self, slot: i32, delta: i32) {
        let entry = self
            .player_states
            .entry((
                slot,
                crate::world_runtime::economy::player_state::RESOURCE_FOOD_USED,
            ))
            .or_insert(0);
        *entry = entry.wrapping_add(delta);
    }

    pub(crate) fn typed_unit_id(&self, name: &str) -> Option<i32> {
        self.typed_unit_names.get(name).copied()
    }

    pub(crate) fn typed_unit_name_of_id(&self, fourcc: i32) -> Option<&str> {
        self.typed_unit_names
            .iter()
            .find(|(_, &v)| v == fourcc)
            .map(|(k, _)| k.as_str())
    }

    pub(crate) fn groups_contains(&self, g: i32) -> bool {
        self.groups.contains_key(&g)
    }

    pub(crate) fn group_add_member(&mut self, g: i32, u: i32) {
        if let Some(grp) = self.groups.get_mut(&g) {
            if !grp.members.contains(&u) {
                grp.members.push(u);
            }
        }
    }

    pub(crate) fn group_remove_member(&mut self, g: i32, u: i32) {
        if let Some(grp) = self.groups.get_mut(&g) {
            grp.members.retain(|&m| m != u);
        }
    }

    pub(crate) fn group_replace_members(&mut self, g: i32, members: Vec<i32>) {
        self.groups.insert(
            g,
            GroupRecord {
                members,
                destroy_requested: false,
            },
        );
    }

    pub(crate) fn journal_push_crate(&mut self, op: TriggerJournalOp) {
        self.journal_push(op);
    }

    pub(crate) fn create_unit_world_crate(
        &mut self,
        owner_slot: Option<i32>,
        unit_id: i32,
        x: f32,
        y: f32,
        face: f32,
    ) -> i32 {
        self.create_unit_world(owner_slot, unit_id, x, y, face)
    }

    /// 视觉环境与特效域只读视图（E-0313 E1–E6）。
    pub fn fx_env(&self) -> &crate::world_runtime::fx_env::FxEnvState {
        &self.fx_env
    }

    /// 视觉环境与特效域可变视图（E-0313 E1–E6）。
    pub fn fx_env_mut(&mut self) -> &mut crate::world_runtime::fx_env::FxEnvState {
        &mut self.fx_env
    }

    /// 游戏缓存/同步存储/哈希表＋存档句柄序列化域只读视图（E-0319 H1–H6）。
    pub fn cache_hashtable(&self) -> &crate::world_runtime::cache_hashtable::CacheHashtableState {
        &self.cache_hashtable
    }

    /// 游戏缓存/同步存储/哈希表＋存档句柄序列化域可变视图（E-0319 H1–H6）。
    pub fn cache_hashtable_mut(
        &mut self,
    ) -> &mut crate::world_runtime::cache_hashtable::CacheHashtableState {
        &mut self.cache_hashtable
    }

    pub(crate) fn rect_of(&self, handle: i32) -> Option<RectRecord> {
        self.rects.get(&handle).copied()
    }

    pub(crate) fn game_ui_alive(&self) -> bool {
        self.game_ui_alive
    }

    /// 地形通行与形变＋Widget 域只读视图（E-0314 T1–T5）。
    pub fn terrain_widget(&self) -> &crate::world_runtime::terrain_widget::TerrainWidgetState {
        &self.terrain_widget
    }

    /// 地形通行与形变＋Widget 域可变视图（E-0314 T1–T5）。
    pub fn terrain_widget_mut(
        &mut self,
    ) -> &mut crate::world_runtime::terrain_widget::TerrainWidgetState {
        &mut self.terrain_widget
    }

    /// `SetReservedLocalHeroButtons` headless 占位读面（E-0308 H6）。
    pub fn reserved_local_hero_buttons(&self) -> i32 {
        self.reserved_local_hero_buttons
    }

    /// 任务/排行榜/多面板域读面（E-0311 Q1–Q6：三容器＋HUD 仲裁状态）。
    pub fn quest_board(&self) -> &crate::world_runtime::quest_board::QuestBoardState {
        &self.quest_board
    }

    /// 任务/排行榜/多面板域写面（HUD 线显式输入：任务框开合 `[gui+0x1b4]==[gui+0x240]`、
    /// `[gui+0x1ac]` 阻塞门读数等）。
    pub fn quest_board_mut(&mut self) -> &mut crate::world_runtime::quest_board::QuestBoardState {
        &mut self.quest_board
    }

    /// wts 串表条目供给（E-0311 Q1 TRIGSTR 展开的表查面——`FUN_6f6d7e70` 装载体未落码）。
    pub fn set_wts_entry(&mut self, index: i32, text: &str) {
        self.quest_board.wts.insert(index, text.to_string());
    }

    /// 玩家队色供给（`FUN_6f3266a0` 读取体未入档——`LeaderboardAddItem` 缺省双色的显式供给面）。
    pub fn set_player_team_color(&mut self, slot: i32, argb: u32) {
        self.quest_board.team_colors.insert(slot, argb);
    }

    /// 字面量串表取文本（`S` 实参桥内解析面；越界/运行期串 id＝`None`）。
    pub(crate) fn literal_text(&self, id: i32) -> Option<&str> {
        usize::try_from(id)
            .ok()
            .and_then(|i| self.literal_strings.get(i))
            .map(String::as_str)
    }

    /// 字面量串表同内容 id（native 返回串的 intern 面）。
    pub(crate) fn literal_string_id(&self, text: &str) -> Option<usize> {
        self.literal_strings.iter().position(|t| t == text)
    }

    /// 会话宿主单例读面（config 体面写域——players/teams/placement/
    /// name/description/起始位置表）。
    pub fn map_host(&self) -> &MapHostState {
        &self.map_host
    }

    /// 呈现域读面（main 体面写域——day/night 模型/music/camera bounds）。
    pub fn presentation(&self) -> &PresentationState {
        &self.presentation
    }

    /// GetCameraMargin 偏好输入写面（显式输入——运行期用户配置的产品注入口）。
    pub fn camera_margins_mut(&mut self) -> &mut CameraMarginsPrefs {
        &mut self.camera_margins
    }

    /// 声音域读面（增补X——创建/运行记录）。
    pub fn sounds(&self) -> &BTreeMap<i32, SoundRecord> {
        &self.sounds
    }

    /// NewSoundEnvironment 记录读面（E-0269 §7——最近环境串 id）。
    pub fn sound_environment(&self) -> Option<i32> {
        self.sound_environment
    }

    /// 单位域读面（增补Y——创建/四 setter 记录）。
    pub fn units(&self) -> &BTreeMap<i32, UnitRecord> {
        &self.units
    }

    /// GetFloatGameState 显式输入注入口（增补X——键=fgamestate 枚举值，
    /// 引擎仅 param==2 特例 wired）。
    pub fn set_float_game_state(&mut self, state: i32, value: f32) {
        self.float_game_states.insert(state, value);
        if state == 2 {
            self.fx_env.daynight.time_of_day = value;
        }
    }

    /// GameState 格容器只读面（E-0248——差报带/双线格值对账）。
    pub fn game_states(&self) -> &GameStateStore {
        &self.game_states
    }

    /// GetCameraBound* 折叠域显式输入注入口（增补X——[MinY,MinX,MaxY,MaxX]
    /// 对应管理器 +0x4cc/+0x4d0/+0x4d4/+0x4d8）。
    pub fn set_camera_bound_folds(&mut self, folds: [f32; 4]) {
        self.camera_bound_folds = Some(folds);
    }

    // ===== E-0245 四族容器域读写面 =====

    /// 联盟域读面（键=(源玩家槽, alliancetype)→+0x78 位掩码）。
    pub fn alliance_mask(&self, source: i32, alliancetype: i32) -> u32 {
        self.alliances
            .get(&(source, alliancetype))
            .copied()
            .unwrap_or(0)
    }

    /// 联盟域记录数（惰建面：首次写=域根+per-type 单元建）。
    pub fn alliances_len(&self) -> usize {
        self.alliances.len()
    }

    /// 会话宿主写面（E-0245 读侧显式注入：slot_states/session_controllers/
    /// game_speed/fog 双/version）。
    pub fn map_host_mut(&mut self) -> &mut MapHostState {
        &mut self.map_host
    }

    /// +0xf0 胜负布尔格读面（FUN_6f24cf30 写域）。
    pub fn verdict_cell(&self, slot: i32) -> bool {
        self.verdict_cells.get(&slot).copied().unwrap_or(false)
    }

    /// 玩家 state 值读面（SetPlayerState 写域——state 代理寻址未逐③，
    /// 产品=值表）。
    pub fn player_state(&self, slot: i32, state: i32) -> Option<i32> {
        self.player_states.get(&(slot, state)).copied()
    }

    /// force 容器读面（键=句柄）。
    pub fn forces(&self) -> &BTreeMap<i32, ForceRecord> {
        &self.forces
    }

    /// filterfunc 容器读面（键=句柄）。
    pub fn filterfuncs(&self) -> &BTreeMap<i32, FilterFuncRecord> {
        &self.filterfuncs
    }

    /// rect 容器读面（键=句柄）。
    pub fn rects(&self) -> &BTreeMap<i32, RectRecord> {
        &self.rects
    }

    /// 科技 per-tech 记录读面（[记录+0x18]=max——键=(玩家槽, techId)）。
    pub fn tech_max_allowed(&self, slot: i32, tech_id: i32) -> Option<i32> {
        self.tech_max_allowed.get(&(slot, tech_id)).copied()
    }

    /// 科技等级查询域注入面（GetPlayerTechResearched 的 E-0229 objdb 依赖
    /// 接口注入——键=(玩家槽, techId)→等级）。
    pub fn set_tech_level(&mut self, slot: i32, tech_id: i32, level: i32) {
        self.tech_levels.insert((slot, tech_id), level);
    }

    // ===== E-0253 首批消费域读写面 =====

    /// location 容器读面（键=句柄）。
    pub fn locations(&self) -> &BTreeMap<i32, LocationRecord> {
        &self.locations
    }

    /// timerdialog 容器读面（键=句柄）。
    pub fn timer_dialogs(&self) -> &BTreeMap<i32, TimerDialogRecord> {
        &self.timer_dialogs
    }

    /// dialog 容器读面（E-0278 面①：键=dialog 句柄）。
    pub fn dialogs(&self) -> &BTreeMap<i32, DialogRecord> {
        &self.dialogs
    }

    /// timer 容器读面（E-0292 消费：键=timer 句柄；destroy_requested
    /// 一次性旗标观测）。
    pub fn timers(&self) -> &BTreeMap<i32, TimerObject> {
        &self.timers
    }

    /// 按钮句柄→(dialog 句柄, 添加序) 读面（E-0278 面①）。
    pub fn dialog_buttons(&self) -> &BTreeMap<i32, (i32, usize)> {
        &self.dialog_buttons
    }

    /// 限时文本记录读面（E-0278 面②：追加序=调用序）。
    pub fn timed_texts(&self) -> &[TimedTextRecord] {
        &self.timed_texts
    }

    /// 玩家暴露掩码读面（E-0278 面⑥：[player+0x328] 域）。
    pub fn player_cripple_masks(&self) -> &BTreeMap<i32, u16> {
        &self.player_cripple_masks
    }

    /// 世界单位集计数（removed=false 行——RemoveUnit 承载旗后口径；引擎
    /// 对应面=句柄表活性，写方⑨沿留=记录形注记）。
    pub fn world_unit_count(&self) -> usize {
        self.units.values().filter(|u| !u.removed).count()
    }

    /// 落世界放置账本读面（第三源实体仓——ScriptUnit 路径；U-B6）。
    /// 每调用每实例（活性剔除不发生：removed 旗只动记录面——移除写方⑨
    /// 沿留，账本=落世界时点事实）。
    pub fn world_store(&self) -> &crate::entity_store::EntityStore {
        &self.world_store
    }

    /// 单位句柄→落世界实体锚（U-B6 落世界边读面；未登记/域外 None）。
    pub fn world_entity_of(&self, handle: i32) -> Option<crate::world_entities::EntityId> {
        self.unit_entity.get(&handle).copied()
    }

    /// 位置读穿源装配（增补六 C20；入口对账站调用，幂等覆盖同一个共享源）。
    pub fn set_unit_position_source(&mut self, src: Option<std::rc::Rc<dyn UnitPositionSource>>) {
        self.unit_position_source = src;
    }

    /// 单位现行世界位——**位置消费方的唯一取位函数**（增补六 C20）：在提供者
    /// 管理下的单位（接过行走订单）由提供者现位作答（`FUN_6f03d790` 的读穿：
    /// `pos(now)·32+下界`）；其余（未在管：未挂接／未接行走订单／已摘除）回退
    /// 单位记录的放置事实。句柄无记录＝`None`。
    pub fn unit_position(&self, handle: i32) -> Option<[f32; 2]> {
        let rec = self.units.get(&handle)?;
        if let (Some(src), Some(entity)) =
            (&self.unit_position_source, self.unit_entity.get(&handle))
        {
            if let Some(p) = src.unit_position(*entity) {
                return Some(p);
            }
        }
        Some([rec.x, rec.y])
    }

    /// 放置链第⑤步「终值写回描述块」（增补六事实 AL／契约 C22：放置体
    /// `FUN_6f635de0` 末 `*a2=pt.x; *a3=pt.y`——0x6f635ebc／0x6f635ec2）：
    /// 钳制后的放置位才是单位位置的来源。句柄无记录＝零效果。
    pub fn write_back_unit_position(&mut self, handle: i32, pos: [f32; 2]) {
        if let Some(rec) = self.units.get_mut(&handle) {
            rec.x = pos[0];
            rec.y = pos[1];
        }
    }

    /// Location 产生侧单一源（E-0253 §5：AGILE 借出→{+0x24,+0x28} 写→
    /// `FUN_6f2651d0(obj,1)` 注册——Location/GetUnitLoc/GetStartLocationLoc
    /// 三产生站同构）。
    pub(crate) fn create_location(&mut self, x: f32, y: f32) -> i32 {
        let h = self.next_location_handle;
        self.next_location_handle = self.next_location_handle.wrapping_add(1);
        self.locations.insert(
            h,
            LocationRecord {
                x,
                y,
                destroy_requested: false,
            },
        );
        h
    }

    /// location 句柄解析（FUN_6f1d0010 产品近似=句柄域判别——W-④ 同法；
    /// 域外=None ⇒ 读侧 0.0f/写侧静默）。
    fn location_of(&self, handle: i32) -> Option<LocationRecord> {
        self.locations.get(&handle).copied()
    }

    /// CreateUnit 世界成型体单一源（E-0211Y 三段+E-0253 §3 工厂调用面：
    /// 玩家解析失败返 null 短路→工厂 FUN_6f630f20→`FUN_6f2651d0(unit,0)`
    /// 注册。CreateUnit/CreateUnitAtLoc 两产生站共用）。**落世界边（W2
    /// 线D=U-B6）**：句柄记录面同步登记第三源实体（ScriptUnit 源——放置
    /// 事实五域原值；账本=[`Self::world_store`]）。
    fn create_unit_world(
        &mut self,
        owner_slot: Option<i32>,
        unit_id: i32,
        x: f32,
        y: f32,
        face: f32,
    ) -> i32 {
        let Some(owner) = owner_slot else {
            return 0;
        };
        let h = self.next_unit_handle;
        self.next_unit_handle += 1;
        let hero = if crate::world_runtime::hero::is_hero_unit_id(unit_id as u32) {
            Some(crate::world_runtime::hero::HeroState::default())
        } else {
            None
        };
        self.units.insert(
            h,
            UnitRecord {
                owner,
                unit_id,
                x,
                y,
                face,
                hero,
                ..UnitRecord::default()
            },
        );
        let entity = self.world_store.instantiate_script_unit(
            unit_id,
            crate::world_entities::ScriptUnitFacts {
                handle: h,
                owner,
                x,
                y,
                face,
            },
        );
        self.unit_entity.insert(h, entity);
        h
    }

    /// 折叠域读（缺省 0.0——管理器 ctor 初值未证 W-⑤）。
    fn camera_fold(&self, idx: usize) -> f32 {
        self.camera_bound_folds.map(|f| f[idx]).unwrap_or(0.0)
    }

    /// rect 四读（E-0245 事实面C：+0x24 minY/+0x28 minX/+0x2c maxY/+0x30
    /// maxX——句柄解析失败四读恒返 0.0f）。
    fn rect_field(&self, handle: i32, which: usize) -> f32 {
        self.rects
            .get(&handle)
            .map(|r| match which {
                0 => r.min_y,
                1 => r.min_x,
                2 => r.max_y,
                _ => r.max_x,
            })
            .unwrap_or(0.0)
    }

    /// 触发器事件 journal（只读视图——seq 单调；tick_runtime 世界 journal
    /// 的执行域细粒度配对）。
    pub fn trigger_journal(&self) -> &[TriggerJournalEntry] {
        &self.journal
    }

    /// 清空 journal（长跑压面用；状态域不动）。
    pub fn clear_trigger_journal(&mut self) {
        self.journal.clear();
    }

    /// 落档一 edge（本模块内私有——domain 与桥共用）。
    fn journal_push(&mut self, op: TriggerJournalOp) {
        let seq = self.journal.len() as u32 + 1;
        self.journal.push(TriggerJournalEntry { seq, op });
    }

    fn alloc_timer_handle(&mut self) -> i32 {
        let h = self.next_timer_handle;
        self.next_timer_handle += 1;
        h
    }

    fn next_node_seq(&mut self) -> u32 {
        let s = self.next_seq;
        self.next_seq += 1;
        s
    }

    /// 族1 当前时刻（TimerStart/注册的 due 基——引擎=注册时读族时刻）。
    fn family_now(&self) -> f32 {
        self.timer_domain.families[0].now_040
    }

    /// ctx 槽 5 读回面（fire 期间=Some(源句柄)）。
    pub fn ctx_slot5(&self) -> Option<i32> {
        self.ctx_slot5
    }

    /// JASS 流状态注入（宿主/测试固定口径）。引擎写方只有 init 与 step：进程
    /// 启动 `init(0x69707365)`（＝缺省态）、`SetRandomSeed`、开局补料（后置）。
    pub fn set_rng_state(&mut self, value: i32, index_word: u32) {
        self.rng = crate::script_runtime::jass_rng::JassRng::new(value, index_word);
    }

    /// ctx 槽 10 读面（枚举窗观察）。
    pub fn ctx_slot10(&self) -> Option<i32> {
        self.ctx_slot10
    }

    /// ctx 槽 11 读面（ForForce 枚举窗观察）。
    pub fn ctx_slot11(&self) -> Option<i32> {
        self.ctx_slot11
    }

    /// RNG 当前值读面（步进对账——测试/宿主观察）。
    pub fn rng_debug_value(&self) -> i32 {
        self.rng.value()
    }

    /// RNG 当前索引字读面（`SetRandomSeed` K-5 打包对账）。
    pub fn rng_debug_index_word(&self) -> u32 {
        self.rng.index_word()
    }

    /// 单位类型旗标域直注（IsUnitType case3/4 测试/宿主面——写方=objdb
    /// 集成沿留 U-D1）。
    pub fn set_unit_type_flags(&mut self, unit: i32, flags: u32) {
        if let Some(rec) = self.units.get_mut(&unit) {
            rec.type_flags_1fc = flags;
        }
    }

    /// +0x5c 旗标域直注（IsUnitType case0 排除位/case2 STRUCTURE 位）。
    pub fn set_unit_flags_5c(&mut self, unit: i32, flags: u32) {
        if let Some(rec) = self.units.get_mut(&unit) {
            rec.flags_5c = flags;
        }
    }

    /// +0x248 分类位掩码直注（IsUnitType 分类组测试面）。
    pub fn set_unit_class_bits(&mut self, unit: i32, bits: u32) {
        if let Some(rec) = self.units.get_mut(&unit) {
            rec.class_bits_248 = bits;
        }
    }

    /// fire 窗口 ctx 对（键+源）注入（GetTrainedUnit/GetSoldUnit 消费面
    /// ——宿主/测试显式供给；引擎=fire 核窗口置位）。
    /// ctx 槽 3 注入（GetTriggerPlayer 宿主面——fire 桶型定源产品面待
    /// 证，先例=显式注入面）。
    pub fn set_ctx_slot3(&mut self, player: i32) {
        self.ctx_slot3 = Some(player);
    }

    /// ctx 槽 11 注入（GetEnumPlayer 宿主面——ForForce 跳板体未档）。
    pub fn set_ctx_slot11(&mut self, player: i32) {
        self.ctx_slot11 = Some(player);
    }

    pub fn set_event_ctx(&mut self, key: u32, source: i32) {
        self.ctx_event_key = Some(key);
        self.ctx_event_source = Some(source);
    }

    /// ctx 事件数据 `[+0x20]` 载荷注入（E-0278 面③：锦标赛双读键门后的
    /// 返值域——`mov eax,[eax+0x20]`；与 set_event_ctx 同窗）。
    pub fn set_event_ctx_field20(&mut self, value: i32) {
        self.ctx_event_field20 = Some(value);
    }

    /// 作弊门 flags 字节注入（E-0278 面④：bit0x80=NoVictory/bit0x40=
    /// NoDefeat；写方未证=显式输入，缺省 0=双作弊门关）。
    pub fn set_cheat_flags(&mut self, flags: u8) {
        self.cheat_flags = flags;
    }

    /// 科技树登记注入（E-0278 增补二 R10：GetOrAdd 分类门=配置键读
    /// FUN_6f327020()[+0xb4]→bit4 结构族/能力表 FUN_6f66ec30→bit8——
    /// 分类器键值面未转录=宿主显式供给；生灭接线=FUN_6f211a10/21d400/
    /// 20b240 形的 add/remove 入口）。
    pub fn techtree_register(&mut self, slot: i32, fourcc: i32, flags: u32) {
        let reg = self
            .tech_trees
            .entry(slot)
            .or_default()
            .regs
            .entry(fourcc)
            .or_default();
        reg.flags = flags;
    }

    /// 科技树增登记（FUN_6f211a10 形）。
    pub fn techtree_add(&mut self, slot: i32, fourcc: i32, complete: bool) {
        if let Some(tree) = self.tech_trees.get_mut(&slot) {
            tree.add_unit(fourcc, complete);
        }
    }

    /// 科技树删登记（FUN_6f21d400 形）。
    pub fn techtree_remove(&mut self, slot: i32, fourcc: i32) {
        if let Some(tree) = self.tech_trees.get_mut(&slot) {
            tree.remove_unit(fourcc);
        }
    }

    /// 科技树读面（计数器四域——B8/e2e 观测）。
    pub fn tech_tree(&self, slot: i32) -> Option<&TechTreeRecord> {
        self.tech_trees.get(&slot)
    }

    /// 类型名登记（E-0278m：FUN_6f1c2870 objdb 名查面的显式供给——
    /// objdb 快照 U-D1 未集成的宿主注入域）。
    pub fn typed_unit_name_register(&mut self, name: &str, fourcc: i32) {
        self.typed_unit_names.insert(name.to_string(), fourcc);
    }

    // ===== E-0328 M2-W 桥辅助面 =====

    /// 非 AI 剩余六族域只读视图。
    pub fn misc_ui_flow(&self) -> &crate::world_runtime::misc_ui_flow::MiscUiFlowState {
        &self.misc_ui_flow
    }

    /// 非 AI 剩余六族域可变视图。
    pub fn misc_ui_flow_mut(
        &mut self,
    ) -> &mut crate::world_runtime::misc_ui_flow::MiscUiFlowState {
        &mut self.misc_ui_flow
    }

    /// 非联网门（`0x6f30e910()==0`，`CNetSession+0x2288 ∈ {'LOOP','NONE'}`）。
    ///
    /// 会话域无网络会话模型——按「单机」承载（与 `map_host.local_slot` 缺省面一致）；
    /// 联机同步域归 U-M1，宿主可用 [`Self::set_multiplayer`] 显式覆盖。
    pub(crate) fn session_not_networked(&self) -> bool {
        !self.multiplayer
    }

    /// 联机门显式注入（`IsUnitSelected` 本地表回落/`DisplayLoadDialog`/`ReloadGame`/
    /// `SaveGame` 共用）。
    pub fn set_multiplayer(&mut self, on: bool) {
        self.multiplayer = on;
    }

    /// 非录像回放门（`0x6f30e9a0()==0`；`DisplayLoadDialog`/`SaveGame` 与非联网门并用）。
    pub(crate) fn session_not_replay(&self) -> bool {
        !self.replay
    }

    /// 录像回放门显式注入。
    pub fn set_replay(&mut self, on: bool) {
        self.replay = on;
    }

    /// fire 窗口 ctx 对（键+源）读面（E-0328 事件取值/存读档事件窗门共用）。
    pub(crate) fn event_ctx_pair(&self) -> (Option<u32>, Option<i32>) {
        (self.ctx_event_key, self.ctx_event_source)
    }

    /// 事件数据字段 `[evt+0x20]` 读面（`GetClickedDialog` 同窗——与 E-0278 面③
    /// 锦标赛双读同一字段，`ctx_event_source` 是 `CScriptEvent+0x10` 源句柄，异域）。
    pub(crate) fn event_ctx_field20(&self) -> Option<i32> {
        self.ctx_event_field20
    }

    /// 事件数据字段 `[evt+0x2c]` 读面（`GetClickedButton`/`GetResearched`）。
    pub(crate) fn event_ctx_field2c(&self) -> Option<i32> {
        self.ctx_event_field2c
    }

    /// 事件数据字段 `[evt+0x44]` 读面（`GetResearched`）。
    pub(crate) fn event_ctx_field44(&self) -> Option<i32> {
        self.ctx_event_field44
    }

    /// ctx 事件数据 `[+0x2c]` 载荷注入（与 `set_event_ctx` 同窗）。
    pub fn set_event_ctx_field2c(&mut self, value: i32) {
        self.ctx_event_field2c = Some(value);
    }

    /// ctx 事件数据 `[+0x44]` 载荷注入（与 `set_event_ctx` 同窗）。
    pub fn set_event_ctx_field44(&mut self, value: i32) {
        self.ctx_event_field44 = Some(value);
    }

    /// `DialogClear`：清 `tick_exec.dialogs` 的按钮链表（E-0278 核 0x6f20bed0）。
    pub(crate) fn dialog_clear_buttons(&mut self, dialog: i32) {
        if let Some(rec) = self.dialogs.get_mut(&dialog) {
            rec.buttons.clear();
        }
    }

    /// `IsTimerDialogDisplayed` 读面（`tick_exec.timer_dialogs` 侧）。
    pub(crate) fn timer_dialog_displayed(&self, handle: i32) -> Option<bool> {
        self.timer_dialogs.get(&handle).and_then(|r| r.displayed)
    }

    /// Waygate 槽位（`'Awrp'` 能力 `[abil+0x6c]` 句柄，合法域 `1..=255`）。
    ///
    /// 能力记录域=`UnitRecord.abilities`（键=fourCC）；值=permanent 计数，
    /// 不含 `[abil+0x6c]` 槽句柄。槽句柄由宿主经 [`Self::set_waygate_slot`] 显式注入
    /// （能力实例槽域归 E-0310 域；本域只按合法域门读取）。
    pub(crate) fn waygate_slot(&self, unit: i32) -> Option<i32> {
        let rec = self.units.get(&unit)?;
        if rec.removed {
            return None;
        }
        // `'Awrp'` 能力在册？在册才允许查槽（0x6f46f440 FindAbility）——
        // 「无能力实例」面返 None。
        let awrp = crate::world_runtime::misc_ui_flow::FOURCC_AWRP as i32;
        if !rec.abilities.contains_key(&awrp) {
            return None;
        }
        let slot = self.waygate_slots.get(&unit).copied()?;
        crate::world_runtime::misc_ui_flow::WaygateTable::slot_ok(slot).then_some(slot)
    }

    /// Waygate 能力槽句柄显式注入（能力实例 `[abil+0x6c]` 域——宿主/桥注入面）。
    pub fn set_waygate_slot(&mut self, unit: i32, slot: i32) {
        self.waygate_slots.insert(unit, slot);
    }

    /// `WaygateActivate` 同步单位能力 bit `0xb`（`0x6f1112c0` 侧写）。
    pub(crate) fn set_waygate_ability_bit(&mut self, unit: i32, on: bool) {
        if let Some(rec) = self.units.get_mut(&unit) {
            if on {
                rec.flags_5c |= 1 << 0xb;
            } else {
                rec.flags_5c &= !(1 << 0xb);
            }
        }
    }

    /// 作弊命令已知集合注入（`Cheat 0x6fbe3c8c` 静态命令表的产品面；表内容未逐条
    /// 转录，缺省空＝全未命中——不猜表内容）。
    pub fn register_cheat_command(&mut self, cmd: &str) {
        self.cheat_commands.insert(cmd.to_string());
    }

    /// 单位可选旗（`byte[unit+0x20] & 2`——`SelectUnit` 加选门）。
    pub(crate) fn unit_selectable_flag(&self, unit: i32) -> bool {
        // `byte[unit+0x20]` 的 bit1 与 `UnitRecord.class_bits_248` 非同域；
        // 证据未给该字节的字段名（`+0x20` 是 CUnit 首字段域，`+0x248` 才是分类位）。
        // 产品面以 `class_bits_248 & 2` 承载可选旗（宿主显式注入），缺省不可选。
        self.units
            .get(&unit)
            .map(|r| r.class_bits_248 & 2 != 0)
            .unwrap_or(false)
    }

    /// 消息区单条投递（`DisplayTextToPlayer` 与既有 `DisplayTimedTextToPlayer` 同入
    /// `timed_texts`——消息区单一真相；E-0328 M2-W 续作）。
    pub(crate) fn timed_text_push(&mut self, rec: TimedTextRecord) {
        self.timed_texts.push(rec);
    }

    /// `ClearTextMessages`：清空消息区（`[CGameUI+0x3e8]->0x6f0c2340`）。
    pub(crate) fn timed_texts_clear(&mut self) {
        self.timed_texts.clear();
    }

    /// `DestroyFilter`：移除 `filterfuncs` 记录（`0x6f26c5f0` 释放体）；返是否在册。
    pub(crate) fn filterfunc_remove(&mut self, handle: i32) -> bool {
        self.filterfuncs.remove(&handle).is_some()
    }

    /// 荒地格集写（E-0328 `SetBlight` 圆域/`SetBlightPoint` 单格；复用 E-0327
    /// `geom_region.blight_cells` 与共享寻路格网 `bit 0x20` 写核——单一真相，
    /// **不**经 `apply_blight_rect`：那是 `SetBlightRect` 专属写日志）。
    ///
    /// `cells`＝128 格整数坐标 `(gx, gy)`（`gx = floor(x/128)`）；逐格：域集插删＋
    /// 该格 4×4 通行子格高字节 `0x20` 位写。返写入格数。
    pub(crate) fn apply_blight_cells(
        &mut self,
        cells: impl Iterator<Item = (i32, i32)>,
        add: bool,
    ) -> usize {
        let step =
            crate::world_runtime::player_trig_geom::geom_region::BLIGHT_STEP;
        let mut written = 0usize;
        for (gx, gy) in cells {
            if add {
                self.player_trig_geom.geom.blight_cells.insert((gx, gy));
            } else {
                self.player_trig_geom.geom.blight_cells.remove(&(gx, gy));
            }
            // `[min_y, min_x, max_y, max_x]`（`CRect` 布局）＝整格半开区间。
            let aligned = [
                gy as f32 * step,
                gx as f32 * step,
                (gy + 1) as f32 * step,
                (gx + 1) as f32 * step,
            ];
            crate::script_runtime::player_trig_geom_natives::apply_blight_pathing_bit(
                self, aligned, add,
            );
            written += 1;
        }
        written
    }

    /// 类型树子关系登记（config+0x16c/+0x170 域的显式供给）。
    pub fn typed_children_register(&mut self, fourcc: i32, children: &[i32]) {
        self.typed_children.insert(fourcc, children.to_vec());
    }

    /// 第二族关系登记（config+0x178/+0x17c 域的显式供给）。
    pub fn typed_second_family_register(&mut self, fourcc: i32, items: &[i32]) {
        self.typed_second_family.insert(fourcc, items.to_vec());
    }

    /// 字面量串表快照接线（编译产物 symtab——桥内串 id 解析面）。
    pub fn set_literal_strings(&mut self, names: &[String]) {
        self.literal_strings = names.to_vec();
    }

    /// FUN_6f215f40（E-0278m asm 定谳）：类型树递归计数。per 节点计数
    /// =旗选 reg 域之和——bit0→[+0x1c]（互斥基值）else bit4→[+0x28]；
    /// bit1→+= [+0x20]；bit2→+= [+0x24]；子项（config+0x16c/+0x170 列）
    /// 同旗递归（bit5=停子递归）；bit3→第二族（config+0x178/+0x17c）
    /// 逐项旗|2 递归；返回=子树和（EAX=ESI 累加）。
    /// 节点 `[+0x28]` 值由 `node_28` 供给（`None`＝该节点无 `[+0x28]` 域记录）。
    fn typed_count(
        &self,
        slot: i32,
        fourcc: i32,
        flags: u32,
        node_28: impl Fn(&Self, i32, i32) -> Option<i32> + Copy,
    ) -> i32 {
        let mut total = 0i32;
        let reg = self
            .tech_trees
            .get(&slot)
            .and_then(|tree| tree.regs.get(&fourcc));
        let val_28 = node_28(self, slot, fourcc);
        if reg.is_some() || val_28.is_some() {
            if flags & 1 != 0 {
                total += reg.map_or(0, |r| r.active_1c);
            } else if flags & 0x10 != 0 {
                total += val_28.unwrap_or(0);
            }
            if flags & 2 != 0 {
                total += reg.map_or(0, |r| r.queued_20);
            }
            if flags & 4 != 0 {
                total += reg.map_or(0, |r| r.other_24);
            }
        }
        if flags & 0x20 == 0 {
            if let Some(children) = self.typed_children.get(&fourcc) {
                for child in children {
                    total += self.typed_count(slot, *child, flags, node_28);
                }
            }
        }
        if flags & 8 != 0 {
            if let Some(items) = self.typed_second_family.get(&fourcc) {
                for item in items {
                    total += self.typed_count(slot, *item, flags | 2, node_28);
                }
            }
        }
        total
    }

    fn typed_unit_count(&self, slot: i32, fourcc: i32, flags: u32) -> i32 {
        self.typed_count(slot, fourcc, flags, |c, s, f| {
            c.tech_trees
                .get(&s)
                .and_then(|t| t.regs.get(&f))
                .map(|r| r.total_28)
        })
    }

    /// 科技树递归计数（E-0328 `GetPlayerTechCount`/`SetPlayerTechResearched` 的
    /// `FUN_6f2486d0 → FUN_6f215f40`）：节点 `[+0x28]`＝`tech_levels` 已研究等级，
    /// 依赖表/第二族复用宿主注入的 `typed_children`/`typed_second_family`。
    pub(crate) fn tech_tree_count(&self, slot: i32, tech: i32, flags: u32) -> i32 {
        self.typed_count(slot, tech, flags, |c, s, f| {
            c.tech_levels.get(&(s, f)).copied()
        })
    }

    /// dialog 按钮登记（E-0278 面①：AddButton/AddQuitButton 共核——
    /// 解析 miss=0 句柄静默返；quit/计分旗按 AddQuitButton 形）。
    fn dialog_add_button(
        &mut self,
        dialog: i32,
        hotkey: i32,
        quit: bool,
        score_flag: Option<bool>,
    ) -> i32 {
        let Some(rec) = self.dialogs.get_mut(&dialog) else {
            return 0;
        };
        rec.buttons.push(DialogButtonRecord {
            hotkey,
            quit,
            score_flag,
        });
        let idx = rec.buttons.len() - 1;
        let bh = DIALOG_BUTTON_HANDLE_BASE.wrapping_add(self.next_button_handle);
        self.next_button_handle += 1;
        self.dialog_buttons.insert(bh, (dialog, idx));
        bh
    }

    /// 玩家观察者标志注入（IsPlayerObserver 显式输入面）。
    pub fn set_player_observer(&mut self, slot: i32, observer: bool) {
        self.player_observers.insert(slot, observer);
    }

    /// 组容器读面（枚举结果对账）。
    pub fn group_members(&self, group: i32) -> Option<&[i32]> {
        self.groups.get(&group).map(|g| g.members.as_slice())
    }

    /// 组容器读面（E-0292 勘误对齐 w36 R16——destroy_requested 审计）。
    pub fn groups(&self) -> &BTreeMap<i32, GroupRecord> {
        &self.groups
    }

    /// 族1 订阅目标对账面。
    pub fn fire_target(&self, seq: u32) -> Option<FireTarget> {
        self.targets.get(&seq).copied()
    }
}

/// 玩家句柄→槽号（E-0211 增补W：FUN_6f1d03d0 解析器=句柄表查找+tag 门
/// 0x2b61676c——产品近似=PLAYER_HANDLE_BASE+slot 稳定句柄域判别〔W-④〕；
/// 域外=None ⇒ setter 静默 no-op / GetPlayerId 返 0，与解析失败返 0 同形）。
fn player_slot_of(handle: i32) -> Option<i32> {
    let slot = handle.checked_sub(PLAYER_HANDLE_BASE)?;
    (0..0x1000).contains(&slot).then_some(slot)
}

fn real_arg(args: &[Slot], idx: usize) -> f32 {
    args.get(idx)
        .map(|s| f32::from_bits(s.value as u32))
        .unwrap_or(0.0)
}

fn handle_arg(args: &[Slot], idx: usize) -> i32 {
    args.get(idx).map(|s| s.value).unwrap_or(0)
}

fn handle_slot(h: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: h,
    }
}

fn null_slot() -> Slot {
    Slot { kind: 0, value: 0 }
}

fn unsupported(name: &str, what: &'static str, anchor: u32) -> NativeUnsupported {
    NativeUnsupported {
        name: name.to_string(),
        what,
        anchor,
    }
}

impl NativeBridge for TickExecCore {
    fn info(&self, name: &str) -> Option<(u8, u8)> {
        jass::native(name).map(|e| (sig_argc(e.sig) as u8, sig_ret(e.sig)))
    }

    fn try_call(&mut self, name: &str, args: &[Slot]) -> Result<Slot, NativeUnsupported> {
        // 物品域已证 native（E-0309 I1–I6＋增补一消费；2026-12-02 I2-W）。
        if let Some(res) = crate::script_runtime::item_natives::try_call_item(self, name, args) {
            return res;
        }
        // 触发器域（增补M）：单一分派经 TriggerHost::call；同步跟踪 AddCondition/AddAction 包装句柄供 E-0327 Remove* 卸载。
        if TRIGGER_DOMAIN.contains(&name) {
            return match self.host.call(name, args) {
                Ok(slot) => {
                    let out = slot.unwrap_or_else(null_slot);
                    if name == "TriggerAddCondition" {
                        crate::script_runtime::player_trig_geom_natives::sync_legacy_add_condition(
                            self,
                            handle_arg(args, 0),
                            handle_arg(args, 1),
                            out.value,
                        );
                    } else if name == "TriggerAddAction" {
                        let entry = args.get(1).map(|s| s.value as u32).unwrap_or(0);
                        crate::script_runtime::player_trig_geom_natives::sync_legacy_add_action(
                            self,
                            handle_arg(args, 0),
                            entry,
                            out.value,
                        );
                    }
                    Ok(out)
                }
                Err(e) => Err(unsupported(name, e.what, e.anchor)),
            };
        }
        // 英雄域 20 个已证 native（E-0308 H1–H6）。
        if let Some(res) = crate::script_runtime::hero_natives::try_call_hero(self, name, args) {
            return res;
        }
        // 任务/排行榜/多面板域 75 native（E-0311 Q1–Q6）。
        if let Some(res) =
            crate::script_runtime::quest_board_natives::try_call_quest_board(self, name, args)
        {
            return res;
        }
        // 技能/施法/订单域已证 native（E-0310 S1–S6；2026-12-02 S2-W）。
        if let Some(res) = crate::script_runtime::spell_natives::try_call_spell(self, name, args) {
            return res;
        }
        // 地形通行与形变＋Widget 生命与坐标 16 native（E-0314 T1–T5；2026-12-02 T2-W）。
        if let Some(res) =
            crate::script_runtime::terrain_widget_natives::try_call_terrain_widget(self, name, args)
        {
            return res;
        }
        // 视觉环境与特效 61 native（E-0313 E1–E6；2026-12-02 E2-W）。
        if let Some(res) = crate::script_runtime::fx_env_natives::try_call_fx_env(self, name, args)
        {
            return res;
        }
        // 游戏缓存/同步存储/哈希表＋存档句柄序列化 122 native（E-0319 H1–H6；2026-12-02 G2-W）。
        if let Some(res) = crate::script_runtime::cache_hashtable_natives::try_call_cache_hashtable(
            self, name, args,
        ) {
            return res;
        }
        // 单位状态与属性 140 native（E-0318 U1–U8；2026-12-02 U2-W；UnitResetCooldown 由 spell_natives 先接管）。
        if let Some(res) =
            crate::script_runtime::unit_attrs_natives::try_call_unit_attrs(self, name, args)
        {
            return res;
        }
        // 镜头 37 ＋ 战争迷雾/可见性 24 ＝ 61 native（E-0323 C1–C5；2026-12-03 C2-W）。
        if let Some(res) =
            crate::script_runtime::camera_fog_natives::try_call_camera_fog(self, name, args)
        {
            return res;
        }
        // 可破坏物/装饰物/可跟踪物 33 ＋ 声音/音乐 37 ＋ 跨族 4 ＝ 74 native（E-0324 D1–D5；2026-12-03 D2-W）。
        if let Some(res) =
            crate::script_runtime::doodad_audio_natives::try_call_doodad_audio(self, name, args)
        {
            return res;
        }
        // 玩家 24 ＋ 触发器/条件/事件 32 ＋ 组/点/矩形/区域 23 ＋ 计时器/时间 8 ＝ 87 native（E-0327 P1–P5；2026-12-03 P2-W）。
        if let Some(res) =
            crate::script_runtime::player_trig_geom_natives::try_call_player_trig_geom(
                self, name, args,
            )
        {
            return res;
        }
        // AI 脚本域 130 native（E-0330 AI1–AI8；2026-12-03 AI2-W）。
        if let Some(res) = crate::script_runtime::ai_natives::try_call_ai(self, name, args) {
            return res;
        }
        // 非 AI 剩余六族 152/153 native（E-0328 M1–M5；2026-12-03 M2-W）。
        if let Some(res) =
            crate::script_runtime::misc_ui_flow_natives::try_call_misc_ui_flow(self, name, args)
        {
            return res;
        }
        match name {
            // FUN_6f1e27a0→FUN_6f1e6ec0=`return param_1`（面2 定案——句柄值
            // 恒等；返回型按 sig=I）。
            "GetHandleId" => Ok(Slot {
                kind: slot_kind::INTEGER,
                value: args.first().map(|s| s.value).unwrap_or(0),
            }),
            // Convert* 恒等族（E-0211 增补T）：块 0x6f1db6d0..0x6f1db9f0
            // 44 体全 `return param_1`（cdecl 字节形 55 8B EC 8B 45 08 5D C3
            // ×0x10 对齐）——枚举句柄值=实参整值原样；返回型按 sig=H*。
            // 〈init〉common.j 全局常量带（PLAYER_COLOR_RED..=BROWN 等 33 名
            // 引用面）由此解锁；无界检查（引擎体无界检查=如实转录）。
            _ if is_convert_identity(name) => Ok(handle_slot(handle_arg(args, 0))),
            // CreateGroup（E-0211 增补U 体读）：池对象+FUN_6f2651d0 注册——
            // 产品=新 group 句柄（组操作族未实现=结构化拒；blizzard.j 全局
            // 带 bj_lastCreatedGroup 消费）。
            "CreateGroup" => {
                let h = self.next_group_handle;
                self.next_group_handle += 1;
                // E-0269 §5 组域容器消费：句柄+空成员集（引擎=池对象+
                // FUN_6f2651d0 注册；blizzard.j 全局带 bj_lastCreatedGroup
                // 等消费）。
                self.groups.insert(h, GroupRecord::default());
                Ok(handle_slot(h))
            }
            // ——E-0269 §5 消费：组域枚举/回调/读回/回收 + RNG 双 native
            // +SquareRoot（E-0253 §7 契约+E-0269 §5/§6 机械）——
            // FUN_6f1e6960→FUN_6f211410：组门 FUN_6f1cfb10 miss→静默；
            // boolexpr 门 FUN_6f1cec10 **null 免疫**（全收）；非 null
            // filter=vt+0x78 求值体未取（E-0211 P② 沿留）=结构化拒
            // （E-0245 ForceEnumPlayers 同策）。空间查询 FUN_6f02f3c0
            // （CProximityMap）深体=E-0269 未决②沿留——产品=世界单位集
            // 线性扫描：AGILE 活性（removed 旗行=活性集口径）+2D 距离
            // 含闭；类型过滤 mask（[代理+0x44]==−1→mask=0）null filter
            // 路径全过。组重建=清旧收新（组代理掩码重建）。
            "GroupEnumUnitsInRange" => {
                let g = handle_arg(args, 0);
                let x = real_arg(args, 1);
                let y = real_arg(args, 2);
                let radius = real_arg(args, 3);
                let filter = handle_arg(args, 4);
                if !self.groups.contains_key(&g) {
                    return Ok(null_slot());
                }
                if filter != 0 {
                    return Err(unsupported(
                        name,
                        "boolexpr vt+0x78 求值体未取（E-0211 P② 沿留——非空 filter 枚举界外）",
                        0x6f1e_6960,
                    ));
                }
                let r2 = radius * radius;
                let members: Vec<i32> = self
                    .units
                    .iter()
                    .filter(|(_, r)| !r.removed)
                    .filter(|(h, r)| {
                        // 位置经读穿函数取（增补六 C20）；不在提供者里回退放置事实。
                        let [ux, uy] = self.unit_position(**h).unwrap_or([r.x, r.y]);
                        let dx = ux - x;
                        let dy = uy - y;
                        dx * dx + dy * dy <= r2
                    })
                    .map(|(h, _)| *h)
                    .collect();
                let count = members.len() as i32;
                self.journal_push(TriggerJournalOp::GroupEnumCollected {
                    group: g,
                    radius,
                    count,
                });
                self.groups.insert(
                    g,
                    GroupRecord {
                        members,
                        destroy_requested: false,
                    },
                );
                Ok(null_slot())
            }
            // FUN_6f1e0c50→FUN_6f2122a0：组门 miss→静默；code 存
            // [代理+0x3c]；FUN_6f2110e0(跳板,0xffffffff=全量) 快照收集
            // FUN_6f275d90——产品=native 层登记计划（宿主
            // drive_forgroup 排空：逐成员压槽 10→run entry→弹；跳板
            // FUN_6f2123d0 恒返 1 不早退=全成员必执行）。
            "ForGroup" => {
                let g = handle_arg(args, 0);
                let entry = args.get(1).map(|s| s.value as u32).unwrap_or(0);
                if !self.groups.contains_key(&g) {
                    return Ok(null_slot());
                }
                let snapshot = self
                    .groups
                    .get(&g)
                    .map(|r| r.members.clone())
                    .unwrap_or_default();
                self.journal_push(TriggerJournalOp::ForGroupPlanned {
                    group: g,
                    entry,
                    members: snapshot.len() as i32,
                });
                self.forgroup_pending.push(ForgroupPlan {
                    group: g,
                    entry,
                    snapshot,
                });
                Ok(null_slot())
            }
            // FUN_6f1e21b0（E-0269 §5 job f 字节直读 17B）：ctx 槽 10 读
            // 回（FUN_6f26b670(ctx,10)——GetExpiredTimer 槽 5 同族）；非
            // 枚举窗=0。
            "GetEnumUnit" => Ok(handle_slot(self.ctx_slot10.unwrap_or(0))),
            // GetEnumPlayer 0x6f1e2190（E-0269 增补段补记三 字节直读
            // 17B 同形）：ctx 槽 11 读回（FUN_6f26b670(ctx,11)）；非枚举
            // 窗=0。**E-0245 §5「压槽 8」与读侧 11 不对称=压侧读法待
            // ForForce 跳板体复核（勘误候选注记）**。
            "GetEnumPlayer" => Ok(handle_slot(self.ctx_slot11.unwrap_or(0))),
            // FUN_6f1e69d0（E-0253 §3/§7 薄包装形）：FUN_6f1d0010 loc 解析
            // →null→静默；解包 Location{+0x24=x,+0x28=y}→尾调 InRange
            // 主形（filter/count 预置同 native 层——非空 filter 同拒）。
            "GroupEnumUnitsInRangeOfLoc" => {
                let g = handle_arg(args, 0);
                let loc = handle_arg(args, 1);
                let radius = real_arg(args, 2);
                let filter = handle_arg(args, 3);
                let Some(rec) = self.locations.get(&loc) else {
                    return Ok(null_slot());
                };
                let (x, y) = (rec.x, rec.y);
                if !self.groups.contains_key(&g) {
                    return Ok(null_slot());
                }
                if filter != 0 {
                    return Err(unsupported(
                        name,
                        "boolexpr vt+0x78 求值体未取（E-0211 P② 沿留——非空 filter 枚举界外）",
                        0x6f1e_69d0,
                    ));
                }
                let r2 = radius * radius;
                let members: Vec<i32> = self
                    .units
                    .iter()
                    .filter(|(_, r)| !r.removed)
                    .filter(|(h, r)| {
                        // 位置经读穿函数取（增补六 C20）；不在提供者里回退放置事实。
                        let [ux, uy] = self.unit_position(**h).unwrap_or([r.x, r.y]);
                        let dx = ux - x;
                        let dy = uy - y;
                        dx * dx + dy * dy <= r2
                    })
                    .map(|(h, _)| *h)
                    .collect();
                let count = members.len() as i32;
                self.journal_push(TriggerJournalOp::GroupEnumCollected {
                    group: g,
                    radius,
                    count,
                });
                self.groups.insert(
                    g,
                    GroupRecord {
                        members,
                        destroy_requested: false,
                    },
                );
                Ok(null_slot())
            }
            // FUN_6f1df640（E-0253 §7+E-0269 §8+E-0292 勘误对齐 w36 R16）：
            // vt+0x5c=延迟关系解除请求登记槽（槽族×4 共享——Rect/Force/
            // Group/Location 同槽23 0x6f0385d0→0x6f10a830 CSiRequest
            // <VPrRelation> 一次性幂等）——产品=置 destroy_requested 旗标，
            // 不立即除名容器（真回收=请求泵沿留未决①；已请求组后续
            // 枚举/ForGroup 仍命中=泵未跑行为）；miss→静默。
            "DestroyGroup" => {
                if let Some(rec) = self.groups.get_mut(&handle_arg(args, 0)) {
                    rec.destroy_requested = true;
                }
                Ok(null_slot())
            }
            // ForceClear 0x6f1e0cf0（E-0269 补记九 体级）：force 门
            // FUN_6f1cf750 miss→静默→**FUN_6f039900(0) 掩码清零**
            // （E-0245 同原语直证）；filter 域不清（体仅掩码写）。
            "ForceClear" => {
                if let Some(rec) = self.forces.get_mut(&handle_arg(args, 0)) {
                    rec.mask = 0;
                }
                Ok(null_slot())
            }
            // GroupEnumUnitsOfPlayer 0x6f1e6b10（E-0269 补记九 体级）：
            // group 门+player 门双解析 miss→静默；filter null 免疫（非
            // null=vt+0x78 界外拒——InRange 同策）；**FUN_6f2114c0
            // ([player+0x30]=槽字节, filter, 0xffffffff 全量)**=owner 位
            // 掩码枚举变体——产品=owner==slot 活性集扫描（集合语义一致
            // 面注记同 InRange）。
            "GroupEnumUnitsOfPlayer" => {
                let g = handle_arg(args, 0);
                let slot = player_slot_of(handle_arg(args, 1));
                let filter = handle_arg(args, 2);
                if !self.groups.contains_key(&g) {
                    return Ok(null_slot());
                }
                let Some(slot) = slot else {
                    return Ok(null_slot());
                };
                if filter != 0 {
                    return Err(unsupported(
                        name,
                        "boolexpr vt+0x78 求值体未取（E-0211 P② 沿留——非空 filter 枚举界外）",
                        0x6f1e_6b10,
                    ));
                }
                let members: Vec<i32> = self
                    .units
                    .iter()
                    .filter(|(_, r)| !r.removed && r.owner == slot)
                    .map(|(h, _)| *h)
                    .collect();
                let count = members.len() as i32;
                self.journal_push(TriggerJournalOp::GroupEnumCollected {
                    group: g,
                    radius: 0.0,
                    count,
                });
                self.groups.insert(
                    g,
                    GroupRecord {
                        members,
                        destroy_requested: false,
                    },
                );
                Ok(null_slot())
            }
            // ForForce 0x6f1e0c30（E-0269 补记九 体级）：force 门→
            // FUN_6f2121a0(code)（ForGroup 6f2122a0 同形——code 存代理+
            // 计划登记）；成员=掩码槽序；驱动=宿主 drive_forforce
            // （压槽 11——读侧字节直证；压侧张力注记）。
            "ForForce" => {
                let f = handle_arg(args, 0);
                let entry = args.get(1).map(|s| s.value as u32).unwrap_or(0);
                let Some(rec) = self.forces.get(&f) else {
                    return Ok(null_slot());
                };
                let snapshot: Vec<i32> = (0..16)
                    .filter(|slot| rec.mask & (1 << slot) != 0)
                    .map(|slot| PLAYER_HANDLE_BASE + slot)
                    .collect();
                let members = snapshot.len() as i32;
                self.journal_push(TriggerJournalOp::ForGroupPlanned {
                    group: f,
                    entry,
                    members,
                });
                self.forforce_pending.push(ForforcePlan {
                    force: f,
                    entry,
                    snapshot,
                });
                Ok(null_slot())
            }
            // RemoveLocation 0x6f1f2d80（E-0269 §8+E-0292 勘误对齐 w36
            // R16）：FUN_6f1d0010 门→vt+0x5c=延迟关系解除请求登记槽
            //（槽族×4 共享）——产品=置 destroy_requested 旗标不立即除名
            //（已请求 location 后续 GetLocationX/Y 仍命中=泵未跑行为）；
            // miss→静默。PauseTimer 0x6f1f1b00=FUN_6f2227f0 暂停核沿留
            // =结构化拒维持。
            "RemoveLocation" => {
                if let Some(rec) = self.locations.get_mut(&handle_arg(args, 0)) {
                    rec.destroy_requested = true;
                }
                Ok(null_slot())
            }
            // PauseTimer 0x6f1f1b00（E-0269 补记九/十：门 FUN_6f1d0dd0
            // miss→静默；核 6f2227f0=vt+0x4c(node,1) 队列挂起——产品=
            // paused 旗+到期抑制〔fire 路径门〕；周期重臂抑制=沿留）。
            "PauseTimer" => {
                let h = handle_arg(args, 0);
                if let Some(t) = self.timers.get_mut(&h) {
                    t.paused = true;
                    crate::script_runtime::player_trig_geom_natives::sync_legacy_timer_pause(
                        self, h,
                    );
                }
                Ok(null_slot())
            }
            // FUN_6f1e43e0（E-0253 增补二·6，真字节逐句）：a==b→a（不步进）；
            // 否则 span＝按有符号大小择一的 32 位回绕差（a>b 取 a−b，否则 b−a）；
            // ECX=[0x6fbc5fb0]、INC ESI、call 0x6f199400、MUL ESI 取高 32
            // （EDX）＋LEA EAX,[EDI+EDX]＝a＋EDX。基址恒为首参 a——倒序实参的
            // 值域＝[a, a+|a−b|]（非「双序含端点 [low,high]」）。
            "GetRandomInt" => {
                let a = args.get(0).map(|s| s.value).unwrap_or(0);
                let b = args.get(1).map(|s| s.value).unwrap_or(0);
                if a == b {
                    return Ok(Slot {
                        kind: slot_kind::INTEGER,
                        value: a,
                    });
                }
                let span = if a > b {
                    a.wrapping_sub(b)
                } else {
                    b.wrapping_sub(a)
                } as u32;
                let rand = self.rng.next() as u32;
                let high = (u64::from(rand) * u64::from(span.wrapping_add(1)) >> 32) as u32;
                Ok(Slot {
                    kind: slot_kind::INTEGER,
                    value: a.wrapping_add(high as i32),
                })
            }
            // FUN_6f1e4420（E-0253 增补二·6，真字节逐句；实参 float*）：
            // ① d=soft_sub(*a,*b)；|d| < [0x6fb59468]（2.0e-7f）→返 *a（退化门，
            //    不步进）——comiss 阈,|d|; jbe 继续；
            // ② span＝*a>*b 取 d，否则 soft_sub(*b,*a)（只选算式，不交换基址）；
            // ③ r=step()；frac=(r&0x7fffff)|0x3f800000∈[1,2)；u=soft_add(frac,
            //    [0x6fbb81d0])——该槽运行期＝−1.0f（CRT 初始化器 0x6f001d80，
            //    文件镜像为零）⇒ u∈[0,1)；t=soft_mul(span,u)；结果＝soft_add(*a,t)，
            //    值域 [*a,*a+span)。全程软浮点（截断式，非 IEEE）。
            "GetRandomReal" => {
                let a = real_arg(args, 0);
                let b = real_arg(args, 1);
                let diff = crate::world_runtime::softfloat::soft_sub(a, b);
                if f32::from_bits(diff.to_bits() & 0x7fff_ffff) < 2.0e-7 {
                    return Ok(Slot {
                        kind: slot_kind::REAL,
                        value: a.to_bits() as i32,
                    });
                }
                let span = if a > b {
                    diff
                } else {
                    crate::world_runtime::softfloat::soft_sub(b, a)
                };
                let rand = self.rng.next() as u32;
                let frac = f32::from_bits((rand & 0x7f_ffff) | 0x3f80_0000);
                let unit = crate::world_runtime::softfloat::soft_add(frac, -1.0);
                let out = crate::world_runtime::softfloat::soft_add(
                    a,
                    crate::world_runtime::softfloat::soft_mul(span, unit),
                );
                Ok(Slot {
                    kind: slot_kind::REAL,
                    value: out.to_bits() as i32,
                })
            }
            // FUN_6f1f80a0（E-0253 §7+E-0269 §6）：|x| 门
            // DAT_6fb59398（0x3a83126f≈1.0e-3——e0253「6.4e-5」标注与位值不符勘正候选）∧x≥0.0f→FUN_6f054290
            // （soft_sqrt——softfloat 转录在库）；否则 0.0f。
            "SquareRoot" => {
                let x = real_arg(args, 0);
                let abs_bits = x.to_bits() & 0x7fff_ffff;
                let v = if abs_bits >= 0x3a83_126f && x >= 0.0 {
                    crate::world_runtime::softfloat::soft_sqrt(x)
                } else {
                    0.0
                };
                Ok(Slot {
                    kind: slot_kind::REAL,
                    value: v.to_bits() as i32,
                })
            }
            // ——E-0269 增补段消费：数学双 native+玩家/单位类型面——
            // Sin 0x6f1f8070/Cos 0x6f1dbb40：纯尾跳至核 6f054090/6f0535a0
            //（jass_math 位级转录——表+定标+子核证据闭合）。
            "Sin" => {
                let v = crate::script_runtime::jass_math::soft_sin(real_arg(args, 0));
                Ok(Slot {
                    kind: slot_kind::REAL,
                    value: v.to_bits() as i32,
                })
            }
            "Cos" => {
                let v = crate::script_runtime::jass_math::soft_cos(real_arg(args, 0));
                Ok(Slot {
                    kind: slot_kind::REAL,
                    value: v.to_bits() as i32,
                })
            }
            // Atan2 native 0x6f1da850 全链（E-0253 §7+E-0269 增补段补证
            // job b7f2：零门或门→中间层 0x6f053340→比值核；DAT_6fbb81d8
            // 运行期 1.0f=八点数值机械证明——jass_math soft_atan2 转录）。
            "Atan2" => {
                let v = crate::script_runtime::jass_math::soft_atan2(
                    real_arg(args, 0),
                    real_arg(args, 1),
                );
                Ok(Slot {
                    kind: slot_kind::REAL,
                    value: v.to_bits() as i32,
                })
            }
            // IsPlayerObserver 0x6f1e8170（E-0253 未决⑯收口/E-0269 增补段
            // asm）：player 解析 FUN_6f1d03d0→null→false→[player+0xf0] 嵌入
            // IntMiini kind 读（FUN_6f039860）。产品=观察者标志显式输入
            // 缺省 false（IntMini 运行期挂接=未决①同族）。
            "IsPlayerObserver" => {
                let v = match player_slot_of(handle_arg(args, 0)) {
                    Some(slot) => self.player_observers.get(&slot).copied().unwrap_or(false),
                    None => false,
                };
                Ok(Slot {
                    kind: slot_kind::BOOLEAN,
                    value: i32::from(v),
                })
            }
            // IsUnitType 0x6f1e8cc0（E-0269 增补段+e0269f 十五体批：
            // unit 解析 FUN_6f1d1550→null→false）。**枚举勘误**（common.j
            // 567..591 对齐）：case2=STRUCTURE（6f66ea60：+0x5c bit16）、
            // case3=FLYING（+0x1fc&2）、case4=GROUND（&0xd）——刀3 注记
            // 「case4=STRUCTURE」笔误。落码臂=直读域七组：0 HERO（+0x33
            // ∈A..Z〔=obj_id 首字母〕∧+0x5c bit30==0）、2 STRUCTURE
            //（+0x5c bit16）、3/4 位测、9/10/14..20 分类组（表
            // 0x6f966448 九项映射+0x248 位测——dump 在档）、0x19/0x1a。
            // 结构化拒维持：1 DEAD（vt+0x13c 虚调）、5..8（攻击旗标槽
            // [+0x218] 走查）、0xb..0xd/0x15..0x18（库存/增益走查族
            // 6f470xxx——体在档，内部结构未集成）。
            "IsUnitType" => {
                let ut = args.get(1).map(|s| s.value).unwrap_or(0);
                let Some(rec) = self.units.get(&handle_arg(args, 0)) else {
                    return Ok(Slot {
                        kind: slot_kind::BOOLEAN,
                        value: 0,
                    });
                };
                // 分类映射表（0x6f966448 九项 dump：{mask@+0, unittype@+4}×9）。
                const CLASS_TABLE: [(i32, u32); 9] = [
                    (9, 0x1),
                    (10, 0x4),
                    (14, 0x2),
                    (15, 0x8),
                    (16, 0x10),
                    (17, 0x20),
                    (18, 0x40),
                    (19, 0x80),
                    (20, 0x800),
                ];
                let first_char = ((rec.unit_id as u32) >> 24) as u8;
                match ut {
                    0 => Ok(Slot {
                        kind: slot_kind::BOOLEAN,
                        value: i32::from(
                            first_char.is_ascii_uppercase()
                                && rec.flags_5c & 0x4000_0000 == 0,
                        ),
                    }),
                    2 => Ok(Slot {
                        kind: slot_kind::BOOLEAN,
                        value: i32::from(rec.flags_5c & 0x1_0000 != 0),
                    }),
                    3 => Ok(Slot {
                        kind: slot_kind::BOOLEAN,
                        value: i32::from(rec.type_flags_1fc & 2 != 0),
                    }),
                    4 => Ok(Slot {
                        kind: slot_kind::BOOLEAN,
                        value: i32::from(rec.type_flags_1fc & 0xd != 0),
                    }),
                    9 | 10 | 14..=20 => {
                        let mask = CLASS_TABLE
                            .iter()
                            .find(|(v, _)| *v == ut)
                            .map(|(_, m)| *m)
                            .unwrap_or(0);
                        Ok(Slot {
                            kind: slot_kind::BOOLEAN,
                            value: i32::from(rec.class_bits_248 & mask != 0),
                        })
                    }
                    0x19 => Ok(Slot {
                        kind: slot_kind::BOOLEAN,
                        value: i32::from(rec.field_158 > 0),
                    }),
                    0x1a => Ok(Slot {
                        kind: slot_kind::BOOLEAN,
                        value: i32::from(rec.field_15c > 0),
                    }),
                    _ => Err(unsupported(
                        name,
                        "IsUnitType 该 unittype 臂=虚调/走查族（case 1/5..8/0xb..0xd/0x15..0x18——体在档 e0269f，内部结构未集成）",
                        0x6f1e_8cc0,
                    )),
                }
            }
            // FUN_6f25cce0→FUN_6f0437e0(timeout,0x80204,trigger,periodic,0)
            // （增补P M②）：注册链五步中的①型门/③值域门经 registry；
            // ②④步=引擎源对象挂接——产品面=族1 节点+隐式源句柄（注册产物
            // Hevent=源句柄承载）。
            "TriggerRegisterTimerEvent" => {
                let t = handle_arg(args, 0);
                let timeout = real_arg(args, 1);
                let periodic = args.get(2).map(|s| s.value != 0).unwrap_or(false);
                let rec = match self.registry.register(&self.host, name, t, None, None, None) {
                    Ok(rec) => rec,
                    Err(_) => {
                        // 拒因映射沿既有文案（本名恒在表——UnknownNative 不可达；
                        // 引擎侧失败返面未取证=结构化拒）。
                        self.journal_push(TriggerJournalOp::RegistrationRejected {
                            native: "TriggerRegisterTimerEvent",
                            va: va::FN_SUB_TIMER_EVENT,
                        });
                        return Err(unsupported(
                            name,
                            "注册链门拒（型门 FUN_6f1d1410/值域门——引擎侧失败返面未取证）",
                            va::FN_SUB_TIMER_EVENT,
                        ));
                    }
                };
                let source = self.alloc_timer_handle();
                let seq = self.next_node_seq();
                let face = timer_start_e0231(self.family_now(), timeout, periodic, seq, true);
                let due = face.node.due_04;
                self.targets.insert(
                    seq,
                    FireTarget::Trigger {
                        trigger: t,
                        source_handle: source,
                    },
                );
                self.timer_domain.insert(0, face.node);
                self.journal_push(TriggerJournalOp::Registered {
                    native: "TriggerRegisterTimerEvent",
                    key: rec.key,
                    trigger: t,
                    handle: source,
                });
                self.journal_push(TriggerJournalOp::Family1Armed {
                    node_seq: seq,
                    due,
                    periodic,
                });
                Ok(handle_slot(source))
            }
            // 注册族其余 20 名（e0211p §2 五步同构）：①型门/③值域门经
            // FUN_6f1fa060（Htrigger;Hunit;Hunitevent)Hevent：型门（单位解析
            // FUN_6f1d1550 失败返 0 面=世界单位域缺席不建模 Y-②——源句柄
            // 不验证，与 catch-all 其余注册族记录面同形）
            // FUN_6f1d1410+单位解析 FUN_6f1d1550（失败**返 0 非错**）→
            // **unitevent 值域门**（0x34..=0x58 ∪ 0x119..=0x129——体级范围
            // 转录；common.j EVENT_UNIT_DEATH=53/ATTACKED=62 域内对合）→
            // FUN_6f25ce40(trigger,unit,**event+0x80200**,0)（=M② 注册族
            // 同构键式）→FUN_6f278a00+FUN_6f2651d0(0,1)——返事件句柄。
            "TriggerRegisterUnitEvent" => {
                let t = handle_arg(args, 0);
                let u = handle_arg(args, 1);
                let event = handle_arg(args, 2);
                let _ = u;
                let in_domain = (0x34..=0x58).contains(&event) || (0x119..=0x129).contains(&event);
                if !in_domain {
                    return Ok(handle_slot(0));
                }
                match self
                    .registry
                    .register(&self.host, name, t, Some(event as u32), None, None)
                {
                    Ok(rec) => {
                        let handle = HEVENT_HANDLE_BASE + rec.seq as i32;
                        self.journal_push(TriggerJournalOp::Registered {
                            native: "TriggerRegisterUnitEvent",
                            key: rec.key,
                            trigger: t,
                            handle,
                        });
                        Ok(handle_slot(handle))
                    }
                    Err(_) => {
                        self.journal_push(TriggerJournalOp::RegistrationRejected {
                            native: "TriggerRegisterUnitEvent",
                            va: va::FN_SUB_TIMER_EVENT,
                        });
                        Err(unsupported(
                            name,
                            "注册链门拒（型门 FUN_6f1d1410——触发器句柄未解析）",
                            va::FN_SUB_TIMER_EVENT,
                        ))
                    }
                }
            }
            // registry（枚举实参按签名机械定位——enum_arg_index，缺参
            // 以 0xFFFF_FFFF 落值域外拒）；⑤记录；②④步=源对象挂接
            // （FUN_6f0437e0 源 vt 槽2——源域未建模）→产品面=注册记录+
            // Hevent 句柄（FUN_6f2651d0）。无自主触发面（沿守）。
            _ if registration_native(name).is_some() => {
                let nat = registration_native(name).expect("守内");
                let t = handle_arg(args, 0);
                let enum_value = enum_arg_index(nat)
                    .map(|i| args.get(i).map(|s| s.value as u32).unwrap_or(u32::MAX));
                // 区域族实参（TriggerRegisterEnter/LeaveRegion(trigger,region,
                // filter)——[reg+0x34]/[reg+0x38] 落位面=E-0267 §6）；PlayerEvent
                // 三族 whichPlayer(args[1])=源玩家槽绑定（E-0266 RemovePlayer
                // 火面按玩家过滤）。
                let mut binds = trigger_events::EventBinds::default();
                if name == "TriggerRegisterEnterRegion" || name == "TriggerRegisterLeaveRegion" {
                    binds.region = Some(handle_arg(args, 1));
                    binds.filter = Some(handle_arg(args, 2));
                }
                if matches!(
                    name,
                    "TriggerRegisterPlayerEvent"
                        | "TriggerRegisterPlayerStateEvent"
                        | "TriggerRegisterPlayerAllianceChange"
                ) {
                    binds.player = player_slot_of(handle_arg(args, 1));
                }
                let reg_result =
                    self.registry
                        .register_binds(&self.host, name, t, enum_value, binds);
                // 区域族缺席即返（FUN_6f25cbd0 region=0 不注册——E-0267 §6）：
                // 静默返空句柄（JASS native 无异常面；缺席即返≠失败中止——
                // 引擎侧返值未逐句=空句柄承载）。
                if matches!(reg_result, Err(TriggerEventReject::RegionAbsent)) {
                    self.journal_push(TriggerJournalOp::RegistrationRejected {
                        native: nat.name,
                        va: nat.va,
                    });
                    return Ok(handle_slot(0));
                }
                let rec = match reg_result {
                    Ok(rec) => {
                        // E-0242/E-0248：GameStateEvent 注册面双登记（专属
                        // Registry 值域门/双桶模型+记录面沿桥）；失败=结构化拒
                        // 与记录面同形（引擎侧失败返面未取证）。
                        if name == "TriggerRegisterGameStateEvent" {
                            let which = handle_arg(args, 1);
                            let limitop = handle_arg(args, 2) as u32;
                            if let Err(e) = self.game_state_events.register(
                                &self.host,
                                t,
                                which,
                                limitop,
                                real_arg(args, 3),
                            ) {
                                let what = match e {
                                    crate::script_runtime::variable_events::GameStateEventReject::TriggerNotResolved => {
                                        "GameStateEvent 型门拒（FUN_6f1d1410）"
                                    }
                                    crate::script_runtime::variable_events::GameStateEventReject::OutOfDomain { .. } => {
                                        "GameStateEvent 值域门拒（whichState>2——引擎侧失败返面未取证）"
                                    }
                                };
                                self.journal_push(TriggerJournalOp::RegistrationRejected {
                                    native: nat.name,
                                    va: 0x6f1f_9650,
                                });
                                return Err(unsupported(name, what, 0x6f1f_9650));
                            }
                        }
                        rec
                    }
                    Err(e) => {
                        self.journal_push(TriggerJournalOp::RegistrationRejected {
                            native: nat.name,
                            va: nat.va,
                        });
                        return Err(unsupported(
                            name,
                            match e {
                                TriggerEventReject::UnknownNative => "注册族表缺名（不造面）",
                                TriggerEventReject::TriggerNotResolved => {
                                    "注册链①型门拒（FUN_6f1d1410——引擎侧失败返面未取证）"
                                }
                                TriggerEventReject::Domain(_) => {
                                    "注册链③值域门拒（枚举实参在值域外/缺失——引擎侧失败返面未取证）"
                                }
                                TriggerEventReject::RegionAbsent => {
                                    "区域族缺席即返（FUN_6f25cbd0 region=0 不注册——E-0267 §6）"
                                }
                            },
                            nat.va,
                        ));
                    }
                };
                let handle = HEVENT_HANDLE_BASE + rec.seq as i32;
                self.journal_push(TriggerJournalOp::Registered {
                    native: nat.name,
                    key: rec.key,
                    trigger: t,
                    handle,
                });
                Ok(handle_slot(handle))
            }
            // FUN_6f1deab0（E-0231 K）：生成器槽7+句柄注册类型 1。
            "CreateTimer" => {
                let h = self.alloc_timer_handle();
                let _face = create_timer_e0231(h as u32);
                self.timers.insert(
                    h,
                    TimerObject {
                        handler_entry: None,
                        started: false,
                        paused: false,
                        destroy_requested: false,
                    },
                );
                Ok(handle_slot(h))
            }
            // FUN_6f1f8fe0→FUN_6f22c070 四步（E-0231 K）：①惰建 ②handlerFunc
            // 登记 ③[timer+0x44](timeout,1) 排程 ④0x80204 自订阅。
            "TimerStart" => {
                let h = handle_arg(args, 0);
                let timeout = real_arg(args, 1);
                let periodic = args.get(2).map(|s| s.value != 0).unwrap_or(false);
                let entry = args.get(3).map(|s| s.value as u32).unwrap_or(0);
                let Some(timer) = self.timers.get_mut(&h) else {
                    // 解析门 FUN_6f1d0dd0 失败面：引擎返 0——产品同形。
                    return Ok(null_slot());
                };
                let already = timer.started;
                timer.handler_entry = Some(entry);
                timer.started = true;
                timer.paused = false;
                let seq = self.next_node_seq();
                let face = timer_start_e0231(self.family_now(), timeout, periodic, seq, already);
                let due = face.node.due_04;
                self.targets.insert(seq, FireTarget::Timer { handle: h });
                self.timer_domain.insert(0, face.node);
                crate::script_runtime::player_trig_geom_natives::sync_legacy_timer_start(
                    self, h, timeout, periodic,
                );
                // 监听挂载落档（④自订阅通道——FUN_6f0437e0 同原语）。
                self.journal_push(TriggerJournalOp::Family1Armed {
                    node_seq: seq,
                    due,
                    periodic,
                });
                Ok(null_slot())
            }
            // FUN_6f1e2410 双路（E-0231 K）：到期域路 [域+0x20] 写方未证
            // （va::FN_EXPIRED_CONTEXT）——产品恒走会话参槽 5 路（=分发站
            // ctx 四压的槽 5）；无 fire 上下文=0。
            "GetExpiredTimer" => {
                let slot5 = self.ctx_slot5;
                let outcome = get_expired_timer_e0231(
                    None,
                    slot5.map(|v| v as u32).unwrap_or(0),
                    slot5.is_some(),
                );
                match outcome {
                    GetExpiredTimerOutcome::ExpiredContext { timer, .. } => {
                        Ok(handle_slot(timer as i32))
                    }
                    GetExpiredTimerOutcome::SessionSlot5 { value } => Ok(handle_slot(value as i32)),
                }
            }
            // FUN_6f1f8f50→FUN_6f2148d0：计算体未逐——结构化拒（不产 elapsed）。
            "TimerGetElapsed" => Err(unsupported(
                name,
                "FUN_6f2148d0 elapsed 计算体未取（E-0231 K 沿留）",
                va::FN_TIMER_ELAPSED_BODY,
            )),
            // FUN_6f1e5e10：fire 核事件源读面（E-0263 §5——FUN_6f245080 内
            // FUN_6f2651d0(source,1) 源句柄注册=GetTriggerUnit 族底座）。
            // 产品=读 fire 窗口事件源槽 [`TickExecCore::ctx_event_source`]；
            // 无 fire 上下文=引擎读事件 ctx 缺席面未取证=结构化拒（不猜
            // 缺席返回值）。GetDyingUnit/GetKillingUnit（0x6f1e2110/0x6f1e2dc0）
            // 实现体未取证=沿 catch-all 结构化拒（击杀源对 FUN_6f67b560
            // [evt+0x2c/0x30] 填充锚在档、读侧体未逐——沿留）。
            "GetTriggerUnit" => match self.ctx_event_source {
                Some(h) => Ok(handle_slot(h)),
                None => Err(unsupported(
                    name,
                    "fire 事件源槽缺席（CScriptEvent ctx 生命周期=fire 核窗口——FUN_6f2662e0 回收位）",
                    trigger_events::va_e0263::FN_FIRE_CORE,
                )),
            },
            // GetTrainedUnit 0x6f1e5b70/GetSoldUnit 0x6f1e4b60（E-0269 §8
            // 字节直读 48B×2）：CALL 0x6f1e5d90 取当前键→+0x80200→减段键
            // {Trained:0x80222=EVENT_PLAYER_UNIT_TRAIN_FINISH〔与 melee 测试
            // TRAIN_FINISH=34→0x80222 互证〕/Sold:0x8030d}→JZ 匹配臂→
            // 解析返源单位；**不匹配臂→0**（非结构化拒——asm 明确返 0）。
            "GetTrainedUnit" => Ok(handle_slot(
                match (self.ctx_event_key, self.ctx_event_source) {
                    (Some(0x80222), Some(h)) => h,
                    _ => 0,
                },
            )),
            "GetSoldUnit" => Ok(handle_slot(
                match (self.ctx_event_key, self.ctx_event_source) {
                    (Some(0x8030d), Some(h)) => h,
                    _ => 0,
                },
            )),
            // GetTriggerPlayer 0x6f1e5df0（E-0269 补记七 字节直读 17B）：
            // ctx 槽 3 读回（session+PUSH 3+6f26b670——GetEnumUnit/Player
            // 同族）；缺席=结构化拒（GetTriggerUnit 同策——引擎读 ctx 缺
            // 席面未取证不猜 0）。
            "GetTriggerPlayer" => match self.ctx_slot3 {
                Some(h) => Ok(handle_slot(h)),
                None => Err(unsupported(
                    name,
                    "ctx 槽 3 缺席（trigger-player 窗口——fire 桶型定源产品面待证，宿主 set_ctx_slot3 注入）",
                    0x6f1e_5df0,
                )),
            },
            // GetDyingUnit 0x6f1e2110（E-0269 补记七 字节全臂）：键∈
            // {0x80214,0x80235}（死亡双桶——SUB 0x80214 JZ / SUB 0x21
            // JZ 双臂）→共享源解析器（JMP 0x6f1e4e5f=GetTrainedUnit 族
            // 同目标）→返源单位；不匹配→**0**（asm XOR/RET 直证）。
            "GetDyingUnit" => Ok(handle_slot(
                match (self.ctx_event_key, self.ctx_event_source) {
                    (Some(0x80214) | Some(0x80235), Some(h)) => h,
                    _ => 0,
                },
            )),
            // GetKillingUnit 0x6f1e2dc0（E-0269 补记七 字节全臂）：键门
            // 同 {0x80214,0x80235}（不匹配→0 同上）——**匹配臂=killer
            // 解析体**（evt+0x2c/0x30 击杀源对——E-0240 填充锚在档、读
            // 侧尾调体未逐）=结构化拒（禁猜）。
            "GetKillingUnit" => match self.ctx_event_key {
                Some(0x80214) | Some(0x80235) => Err(unsupported(
                    name,
                    "killer 解析体未逐（匹配臂尾调——evt+0x2c/0x30 击杀源对读侧，E-0240 填充锚在档）",
                    0x6f1e_2dc0,
                )),
                _ => Ok(handle_slot(0)),
            },
            // GetConstructingStructure 0x6f1e1db0（E-0269 补记八 字节
            // 48B）：键 {0x8021a} 单臂（CMP 直比）→共享源解析器；不匹
            // 配→0（XOR/RET 直证）。
            "GetConstructingStructure" => Ok(handle_slot(
                match (self.ctx_event_key, self.ctx_event_source) {
                    (Some(0x8021a), Some(h)) => h,
                    _ => 0,
                },
            )),
            // GetCancelledStructure 0x6f1e1ba0（E-0269 补记八 字节 48B）：
            // 键 {0x8021b,0x80240} 双臂→共享源解析器；不匹配→0。
            "GetCancelledStructure" => Ok(handle_slot(
                match (self.ctx_event_key, self.ctx_event_source) {
                    (Some(0x8021b) | Some(0x80240), Some(h)) => h,
                    _ => 0,
                },
            )),
            // GetPlayerName 0x6f1e3d40（E-0269 补记八 字节 48B）：player
            // 解析门（FUN_6f1d03d0）→null→**返 0**（EAX 残留直证）；命中
            // →串 getter 链尾调（6f1ea930/6f1ea4x 体未逐）=结构化拒。
            "GetPlayerName" => {
                if player_slot_of(handle_arg(args, 0)).is_none() {
                    return Ok(Slot {
                        kind: slot_kind::INTEGER,
                        value: 0,
                    });
                }
                Err(unsupported(
                    name,
                    "串 getter 链尾调体未逐（player 对象名字域——e0269 补记八）",
                    0x6f1e_3d40,
                ))
            }
            // SetUnitOwner 0x6f1f7870（E-0269 补记九 体级）：unit/player
            // 双解析门→FUN_6f67b5b0([player+0x30]=槽字节, flag, 1)——写
            // 原语体未逐（生效条件未证）=结构化拒（禁猜 owner 写效果）。
            "SetUnitOwner" => Err(unsupported(
                name,
                "ownership 写原语 FUN_6f67b5b0 体未逐（双解析门+槽字节实参形状在档——e0269 补记九）",
                0x6f1f_7870,
            )),
            // FUN_6f1df790（E-0292 定谳，拒面解锁）：解析门 FUN_6f1d0dd0
            // 三重静默门（句柄 miss→静默；句柄表 [ctx+0x19c] 12B/句柄基
            // 0x100000→条目 vt+0x1c 借出失败→静默；代理桶 {+0xc,+0x10}
            // null/≠lga+/+0x20 已设→静默）→尾跳 [CTimerWar3 vt+0x5c]=
            // 0x6f0385d0（槽23 全族继承基表非销毁体）→0x6f10a830 登记
            // 一次性 CSiRequest\<VPrRelation\> 延迟关系解除请求。**引擎
            // 无立即容器除名/排程取消**（真回收=请求泵 E-0292 未决①）
            // ——产品=destroy_requested 一次性旗标（幂等静默）。
            "DestroyTimer" => {
                if let Some(t) = self.timers.get_mut(&handle_arg(args, 0)) {
                    t.destroy_requested = true;
                }
                Ok(null_slot())
            }
            // ===== E-0211 增补V：config/main 体面（宿主单例+呈现域记录） =====
            // FUN_6f1f5f20：ECX=串 id→FUN_6f1fba20 解析链→地图信息对象
            // （[host+0x30]）+0x4 经 FUN_6f051310 RCString 引用赋值。产品=
            // 实参串 id 原样（TRIGSTR/wts 解析链归 mapload 窗——锚注记）。
            "SetMapName" => {
                self.map_host.name_id = Some(handle_arg(args, 0));
                Ok(null_slot())
            }
            // FUN_6f1f5e90 同形双体：+0x10（Description 字段 setter）。
            "SetMapDescription" => {
                self.map_host.description_id = Some(handle_arg(args, 0));
                Ok(null_slot())
            }
            // FUN_6f1f64a0：`mov eax,[0x6fbe4238]; mov [eax+0x44],ecx`
            // ——host+0x44 dword 直写（24B 字节消歧）。
            "SetPlayers" => {
                self.map_host.players = Some(handle_arg(args, 0));
                Ok(null_slot())
            }
            // FUN_6f1f6b70：`mov ecx,[host]; lea ecx,[ecx+0x98];
            // call FUN_6f1cbb20(param)`——队伍数组重定尺寸器（增=清零新
            // 槽/减=逐槽析构，终途 this[1]=param）。产品=计数承载。
            "SetTeams" => {
                self.map_host.teams = Some(handle_arg(args, 0));
                Ok(null_slot())
            }
            // FUN_6f1f56a0：`mov al,[ebp+8]; mov [ecx+0x48],al`——地图
            // 信息对象+0x48 **byte** 写（低 8 位承载）。
            "SetGamePlacement" => {
                self.map_host.placement = Some(handle_arg(args, 0) & 0xff);
                Ok(null_slot())
            }
            // FUN_6f1df300→FUN_6f1cd480（host thiscall）：记录基=host+
            // index*0x2c；x@+0xac/y@+0xb0（间接读 real 位型）、旗@+0xd0=1。
            // 无界检查如实（引擎越界=域外原始写 UB；产品=BTreeMap 任意 index）。
            "DefineStartLocation" => {
                let index = handle_arg(args, 0);
                self.map_host.start_locations.insert(
                    index,
                    StartLocationRecord {
                        x: real_arg(args, 1),
                        y: real_arg(args, 2),
                        defined: true,
                        ..StartLocationRecord::default()
                    },
                );
                Ok(null_slot())
            }
            // FUN_6f1f1e70：`mov ecx,[host]; push index; call FUN_6f1c3330`
            // （=`*(host+0x58+index*4)` 槽表读，无门）→FUN_6f1c3200（句柄表
            // 惰建 getter）→FUN_6f2651d0(obj,0) **幂等**注册（同对象返既有
            // 句柄——体级钉定）。产品=PLAYER_HANDLE_BASE+index 稳定句柄。
            // RemovePlayer(player, result)（FUN_6f1f2db0——E-0266 §2a：解析→
            // 失败静默→FUN_6f24bee0(result)；纯 JASS 通道唯一入口〔唯一
            // caller=注册带〕）。6f24bee0 主支（容器+0x270==1 PLAYING）：
            // 结果码落 PLAYER_STATE_GAME_RESULT=0 子格（容器+0x0 经 state
            // 原语）+布尔格 FUN_6f24cf30(result!=0)（+0xf0）+fire
            // {1→0x8020d,2→0x8020e}（源玩家绑定门）+出站命令广播（net
            // 面=journal）+容器+0x270=2；else 支：读格非零双检→清格。
            "RemovePlayer" => {
                let Some(slot) = player_slot_of(handle_arg(args, 0)) else {
                    return Ok(null_slot()); // 解析失败静默（asm 直证）
                };
                let result = handle_arg(args, 1);
                self.journal_push(TriggerJournalOp::PlayerResultEmitted { slot, result });
                if self.map_host.slot_states.get(&slot).copied().unwrap_or(0) == 1 {
                    self.player_states.insert((slot, 0), result);
                    self.verdict_cells.insert(slot, result != 0);
                    let key = match result {
                        1 => Some(trigger_events::KEY_PLAYER_DEFEAT),
                        2 => Some(trigger_events::KEY_PLAYER_VICTORY),
                        _ => None, // NEUTRAL(3)/TIE(0)=零 fire（§3 fire 键集）
                    };
                    if let Some(key) = key {
                        self.journal_push(TriggerJournalOp::PlayerResultFireCore { key, slot });
                        let targets: Vec<i32> = self
                            .registry
                            .registered_for_player(key, slot)
                            .iter()
                            .map(|r| r.trigger)
                            .collect();
                        for t in targets {
                            let outcome = trigger_events::dispatch(
                                &mut self.host,
                                t,
                                key,
                                true,
                                EvalInput::Real,
                            );
                            self.journal_push(TriggerJournalOp::Dispatched {
                                trigger: t,
                                key,
                                outcome: outcome.clone(),
                            });
                            if let DispatchOutcome::Fired(r) = &outcome {
                                if r.eval_passed {
                                    // 入队（引擎=同步 fire→动作环 FUN_6f27a5e0
                                    // =TriggerExecute 嵌套协议同形；产品面=pending
                                    // 0x15 尾排空，fire ring 归泵不混）。
                                    self.host.enqueue_nested_actions(t);
                                }
                            }
                        }
                    }
                    self.map_host.slot_states.insert(slot, 2);
                } else if self.verdict_cell(slot) {
                    self.verdict_cells.insert(slot, false);
                    self.journal_push(TriggerJournalOp::PlayerResultCleared { slot });
                }
                Ok(null_slot())
            }
            "Player" => Ok(handle_slot(
                PLAYER_HANDLE_BASE.wrapping_add(handle_arg(args, 0)),
            )),
            // ===== E-0211 增补W config 路径十名（2026-11-16 JASS 执行闭环
            // 班；体级取证 e0211w-cfgpath-callees.txt；公共前缀=FUN_6f1d03d0
            // 玩家句柄解析器——解析失败静默 no-op，产品=玩家句柄域判别）=====
            // FUN_6f1f6300：解析→obj+0x274 = startLocIndex。
            "SetPlayerStartLocation" => {
                if let Some(slot) = player_slot_of(handle_arg(args, 0)) {
                    self.map_host
                        .players_state
                        .entry(slot)
                        .or_default()
                        .start_location = handle_arg(args, 1);
                }
                Ok(null_slot())
            }
            // FUN_6f1f60d0：obj+0x264 = color。
            "SetPlayerColor" => {
                if let Some(slot) = player_slot_of(handle_arg(args, 0)) {
                    self.map_host.players_state.entry(slot).or_default().color =
                        handle_arg(args, 1);
                }
                Ok(null_slot())
            }
            // FUN_6f1f60f0：obj+0x268 = control；尾调 FUN_6f24d8a0（会话
            // +0x20 bit1 聚合——掩码源 FUN_6f039860/6f215590 未取 W-② 沿留）。
            "SetPlayerController" => {
                if let Some(slot) = player_slot_of(handle_arg(args, 0)) {
                    self.map_host
                        .players_state
                        .entry(slot)
                        .or_default()
                        .controller = handle_arg(args, 1);
                }
                Ok(null_slot())
            }
            // FUN_6f1f62a0：obj+0x25c = (old^new)&0x40 ^ new——bit6（=
            // RACE_PREF_USER_SELECTABLE 64）取旧值保留，余位=新值。
            "SetPlayerRacePreference" => {
                if let Some(slot) = player_slot_of(handle_arg(args, 0)) {
                    let new = handle_arg(args, 1) as u32;
                    let rec = self.map_host.players_state.entry(slot).or_default();
                    rec.race_flags = (rec.race_flags ^ new) & 0x40 ^ new;
                }
                Ok(null_slot())
            }
            // FUN_6f1f62d0：+0x25c bit6 独占写（真→|=0x40 / 假→&=!0x40）。
            "SetPlayerRaceSelectable" => {
                if let Some(slot) = player_slot_of(handle_arg(args, 0)) {
                    let rec = self.map_host.players_state.entry(slot).or_default();
                    if args.get(1).map(|s| s.value != 0).unwrap_or(false) {
                        rec.race_flags |= 0x40;
                    } else {
                        rec.race_flags &= !0x40;
                    }
                }
                Ok(null_slot())
            }
            // FUN_6f1f63e0：FUN_6f1bf6b0(team, obj+0x30 槽字节)——队伍成员
            // 登记容器体沿留 W-③，产品=记录面。
            "SetPlayerTeam" => {
                if let Some(slot) = player_slot_of(handle_arg(args, 0)) {
                    self.map_host.players_state.entry(slot).or_default().team =
                        Some(handle_arg(args, 1));
                }
                Ok(null_slot())
            }
            // FUN_6f1e3d20：读 obj+0x30 槽字节（解析失败返 0）。
            "GetPlayerId" => Ok(Slot {
                kind: slot_kind::INTEGER,
                value: player_slot_of(handle_arg(args, 0)).unwrap_or(0),
            }),
            // FUN_6f1e2790（Ghidra 未分析体——字节直读定谳）：host+0x30 地图
            // 信息对象+0x34 清 bit3（GAME_TYPE_BLIZ=8）。+0x34 写方=map load
            // 域未取 W-①——显式输入缺省 0。
            "GetGameTypeSelected" => Ok(handle_slot(
                self.map_host.game_type_selected.unwrap_or(0) & !0x8,
            )),
            // FUN_6f1f6b40：门=host≠0 ∧ which<0xc ∧ count<0xc →FUN_6f1cbf10
            // →FUN_6f1cb550 重定尺寸（容器沿留 W-③——计数承载+数组同步）。
            "SetStartLocPrioCount" => {
                let (which, count) = (handle_arg(args, 0), handle_arg(args, 1));
                if (0..0xc).contains(&which) && (0..0xc).contains(&count) {
                    let rec = self.map_host.start_locations.entry(which).or_default();
                    rec.prio_count = Some(count);
                    rec.prio.resize(count as usize, (0, 0));
                }
                Ok(null_slot())
            }
            // FUN_6f1f6b00→FUN_6f1cbf30：门=which<0xc ∧ index<0xc ∧ other<0xc
            // ∧ prio<3；entry=[rec+0xbc]+index*8={other, prio}（原生数组越
            // 界写形态=容量外写由 Count 先行保证，产品=Vec 索引安全承载）。
            "SetStartLocPrio" => {
                let (which, index, other, prio) = (
                    handle_arg(args, 0),
                    handle_arg(args, 1),
                    handle_arg(args, 2),
                    handle_arg(args, 3),
                );
                if (0..0xc).contains(&which)
                    && (0..0xc).contains(&index)
                    && (0..0xc).contains(&other)
                    && (0..3).contains(&prio)
                {
                    let rec = self.map_host.start_locations.entry(which).or_default();
                    if rec.prio.len() <= index as usize {
                        rec.prio.resize(index as usize + 1, (0, 0));
                    }
                    rec.prio[index as usize] = (other, prio);
                }
                Ok(null_slot())
            }
            // ===== E-0211 增补X 音频+相机界面（2026-11-16 JASS 执行闭环班·
            // 刀二；体级取证见 e0211x 摘要；Miles 播放链=E-0129 域不建模，
            // 全记录面）=====
            // FUN_6f1de400（SII)Hsound：会话域→声音系统〔session+0x54〕
            // vt+0x1c 派发→FUN_6f02fbf0 门→FUN_6f0516f0(label)→工厂
            // FUN_6f21a980→FUN_6f2651d0 注册——产品=新声音句柄+MIDI 记录。
            "CreateMIDISound" => {
                let label_id = handle_arg(args, 0);
                let fade_in = handle_arg(args, 1);
                let fade_out = handle_arg(args, 2);
                let h = self.alloc_sound_handle(true, label_id, false, false, false, fade_in, fade_out);
                crate::script_runtime::doodad_audio_natives::sync_legacy_create_midi(
                    self, h, label_id, fade_in, fade_out,
                );
                Ok(handle_slot(h))
            }
            // FUN_6f1de980（SBBBII)Hsound：同形（工厂 FUN_6f21a720+三旗）。
            "CreateSoundFromLabel" => {
                let label_id = handle_arg(args, 0);
                let looping = args.get(1).map(|s| s.value != 0).unwrap_or(false);
                let is_3d = args.get(2).map(|s| s.value != 0).unwrap_or(false);
                let stop_when_done = args.get(3).map(|s| s.value != 0).unwrap_or(false);
                let fade_in = handle_arg(args, 4);
                let fade_out = handle_arg(args, 5);
                let h = self.alloc_sound_handle(
                    false,
                    label_id,
                    looping,
                    is_3d,
                    stop_when_done,
                    fade_in,
                    fade_out,
                );
                crate::script_runtime::doodad_audio_natives::sync_legacy_create_from_label(
                    self,
                    h,
                    label_id,
                    looping,
                    is_3d,
                    stop_when_done,
                    fade_in,
                    fade_out,
                );
                Ok(handle_slot(h))
            }
            // FUN_6f1f8180：FUN_6f1d0b50 解析（声音句柄域）→FUN_6f30ee60
            // 门→FUN_6f222a00 派发——记录面 started（域外句柄静默 no-op）。
            "StartSound" => {
                let h = handle_arg(args, 0);
                if let Some(rec) = self.sounds.get_mut(&h) {
                    rec.started = true;
                }
                crate::script_runtime::doodad_audio_natives::sync_legacy_start_sound(self, h);
                Ok(null_slot())
            }
            // FUN_6f1f8200：解析→FUN_6f22c100(fadeout, kill)——记录面。
            "StopSound" => {
                let h = handle_arg(args, 0);
                let fade_out = args.get(1).map(|s| s.value != 0).unwrap_or(false);
                let kill = args.get(2).map(|s| s.value != 0).unwrap_or(false);
                if let Some(rec) = self.sounds.get_mut(&h) {
                    rec.stop_fadeout = fade_out;
                    rec.stop_kill = kill;
                }
                crate::script_runtime::doodad_audio_natives::sync_legacy_stop_sound(
                    self, h, fade_out, kill,
                );
                Ok(null_slot())
            }
            // FUN_6f1efcb0：解析→FUN_6f21d3d0——记录面。
            "KillSoundWhenDone" => {
                let h = handle_arg(args, 0);
                if let Some(rec) = self.sounds.get_mut(&h) {
                    rec.kill_when_done = true;
                }
                crate::script_runtime::doodad_audio_natives::sync_legacy_kill_when_done(self, h);
                Ok(null_slot())
            }
            // FUN_6f1f15b0（E-0269 §7 体级）：两调用薄包装
            // FUN_6f0516f0（RCString 串访问）+FUN_6f33afa0（声音环境施加域
            // =audio 域记录面）——**无门无返回**；静态 callers=[]（注册带
            // 唯一引用形）。产品=最近环境串 id 记录；混合/混响深体=audio
            // 域沿留（E-0182，不在此伪造）。
            "NewSoundEnvironment" => {
                self.sound_environment = Some(handle_arg(args, 0));
                Ok(null_slot())
            }
            // ===== E-0248 GameState 写读四臂 =====
            // FUN_6f1f5ac0（Higamestate;I)V：格选择器 FUN_6f2676f0（id*0x10+
            // this+0x3c）→FUN_6f039900 直存 [格+0x78]+整数差报 FUN_6f10d5d0
            // （**值变化门**：同值零差报零通知）。整数线二段通知=差报→
            // notify→槽30 比较→CScriptEvent{[obj+0x34]}→分发站（E-0242/E-0248
            // 整数线全环——与 VariableEvent notify_string_write 同形）。
            "SetIntegerGameState" => {
                let state = handle_arg(args, 0);
                let value = handle_arg(args, 1);
                if let Some(diff) = self.game_states.set_integer(state, value) {
                    let old = diff.old as i32;
                    self.journal_push(TriggerJournalOp::GameStateWritten {
                        line: GameStateLine::Integer,
                        state,
                        old: diff.old,
                        new: diff.new,
                    });
                    // 整数线二段（E-0242/E-0248 全环）：差报→notify→槽30
                    // 比较→CScriptEvent{[obj+0x34]}→分发站；逐到达落
                    // Dispatched 边（dispatch 纯函数不自记）。
                    for rec in self.game_state_events.notify_integer_write(
                        &mut self.host,
                        state,
                        old,
                        value,
                    ) {
                        self.journal_push(TriggerJournalOp::Dispatched {
                            trigger: rec.subscription.trigger,
                            key: KEY_STATE_EVENT_SECOND_STAGE,
                            outcome: rec.outcome,
                        });
                    }
                }
                Ok(null_slot())
            }
            // FUN_6f1e2b30（Higamestate;)I：FUN_6f043d80 按 gamestate 索引
            // 取格值对——miss 恒 0。
            "GetIntegerGameState" => Ok(Slot {
                kind: slot_kind::INTEGER,
                value: self.game_states.integer(handle_arg(args, 0)),
            }),
            // FUN_6f1f4da0（Hfgamestate;R)V：格选择器 FUN_6f2676d0（id*0x10+
            // this+0x8）→FUN_6f03afb0 通用 float 属性 setter→FUN_6f10e2c0
            // float 差报（值变化门）。浮线承接=tvfg CFloatEventReg slot3 域
            // （发射沿留）——通知不自动。
            "SetFloatGameState" => {
                let state = handle_arg(args, 0);
                let value = real_arg(args, 1);
                if state == 2 {
                    self.fx_env.daynight.time_of_day = value;
                }
                if let Some(diff) = self.game_states.set_float(state, value) {
                    self.journal_push(TriggerJournalOp::GameStateWritten {
                        line: GameStateLine::Float,
                        state,
                        old: diff.old,
                        new: diff.new,
                    });
                }
                Ok(null_slot())
            }
            // FUN_6f1f9650 注册面=E-0242/E-0248 GameStateEventRegistry 专属
            // 模型（值域门 {0,1}/{2}/双桶挂接）；记录面沿 catch-all（桥测
            // 21 全桥语义护栏——rec/handle 序不变）。
            // FUN_6f1e2500（Hfgamestate)R：**param==2 特例**（=
            // GAME_STATE_TIME_OF_DAY）→槽取+float 读；param≠2 恒 0.0。
            // ==2 值源=会话注入面（增补X）优先、miss 落格面（SetFloat 写
            // ToD 格后可读回——两面同格域产品承载）。
            "GetFloatGameState" => {
                let state = handle_arg(args, 0);
                let v = if state == 2 {
                    self.float_game_states
                        .get(&state)
                        .copied()
                        .unwrap_or_else(|| self.game_states.float_(state))
                } else {
                    0.0
                };
                Ok(Slot {
                    kind: slot_kind::REAL,
                    value: v.to_bits() as i32,
                })
            }
            // FUN_6f1e18a0/870/840/810：相机管理器 +0x4cc/+0x4d0/+0x4d4/
            // +0x4d8（=SetCameraBounds 折叠域四字段布局钉定）——折叠值=
            // 运行期矩阵后 min/max 静态不可折算，显式输入缺省 0.0（W-⑤）。
            "GetCameraBoundMinY" => Ok(Slot {
                kind: slot_kind::REAL,
                value: self.camera_fold(0).to_bits() as i32,
            }),
            "GetCameraBoundMinX" => Ok(Slot {
                kind: slot_kind::REAL,
                value: self.camera_fold(1).to_bits() as i32,
            }),
            "GetCameraBoundMaxY" => Ok(Slot {
                kind: slot_kind::REAL,
                value: self.camera_fold(2).to_bits() as i32,
            }),
            "GetCameraBoundMaxX" => Ok(Slot {
                kind: slot_kind::REAL,
                value: self.camera_fold(3).to_bits() as i32,
            }),
            // ===== E-0211 增补Y 单位面（2026-11-16 JASS 执行闭环班·刀三；
            // 体级取证 e0211y-unit-callees）+E-0253 世界成型升级 =====
            // FUN_6f1deef0（Hplayer;IRRR)Hunit：FUN_6f1fba70 门→玩家解析
            // 〔FUN_6f1d03d0，ECX 折叠〕失败**返 null**（无单位无错——
            // nullgate 窗 ddef6c33 M1 互证）→FUN_6f0527e0(fourCC 键)→工厂
            // FUN_6f630f20(x,y,face)→FUN_6f2651d0(unit,0) 句柄注册——产品=
            // 新单位句柄+世界单位集行（工厂内层①=E-0210 域沿留承接，
            // 产品面=宿主注入形同 tick_exec 先例）。
            "CreateUnit" => {
                let owner = player_slot_of(handle_arg(args, 0));
                let h = self.create_unit_world(
                    owner,
                    handle_arg(args, 1),
                    real_arg(args, 2),
                    real_arg(args, 3),
                    real_arg(args, 4),
                );
                Ok(handle_slot(h))
            }
            // FUN_6f1def50（Hplayer;IHlocation;R→Hunit）：location 解析器
            // FUN_6f1d0010→null→返 null（EAX=0 残留）→读 `[loc+0x24]=x/
            // [loc+0x28]=y`→**尾调 FUN_6f1deef0(player,unitid,&x,&y,face)=
            // CreateUnit 本体**（E-0253 §3 契约=薄包装转发）。
            "CreateUnitAtLoc" => {
                let loc = self.location_of(handle_arg(args, 2));
                let Some(loc) = loc else {
                    return Ok(handle_slot(0));
                };
                let owner = player_slot_of(handle_arg(args, 0));
                let h = self.create_unit_world(
                    owner,
                    handle_arg(args, 1),
                    loc.x,
                    loc.y,
                    real_arg(args, 3),
                );
                Ok(handle_slot(h))
            }
            // FUN_6f1f7210：FUN_6f1d1550 单位解析→FUN_6f67a770(range)。
            "SetUnitAcquireRange" => {
                if let Some(rec) = self.units.get_mut(&handle_arg(args, 0)) {
                    rec.acquire_range = Some(real_arg(args, 1));
                }
                Ok(null_slot())
            }
            // FUN_6f1f7a80：**param<4 门**（unitstate 枚举域 0..3）→解析→
            // FUN_6f67c2b0(state,value)。
            "SetUnitState" => {
                let state = handle_arg(args, 1);
                if (0..4).contains(&state) {
                    if let Some(rec) = self.units.get_mut(&handle_arg(args, 0)) {
                        rec.states.insert(state, real_arg(args, 2));
                    }
                }
                Ok(null_slot())
            }
            // FUN_6f1f65e0：解析+会话 tag 门+FUN_6f66e8f0 类型门→
            // FUN_6f67bc50(amount)——门体产品面=记录承载（类型域沿留 Y-②）。
            "SetResourceAmount" => {
                if let Some(rec) = self.units.get_mut(&handle_arg(args, 0)) {
                    rec.resource_amount = Some(handle_arg(args, 1));
                }
                Ok(null_slot())
            }
            // FUN_6f1e9080（Hunit;S)B：FUN_6f1f1900 串→单查（miss 返 0）→
            // FUN_6f1e90a0（=IssueImmediateOrderById 尾）——订单查表域=
            // E-0210 边界未建模（Y-③）：产品记录 (串 id, 恒 true)。
            "IssueImmediateOrder" => {
                let order_id = handle_arg(args, 1);
                if let Some(rec) = self.units.get_mut(&handle_arg(args, 0)) {
                    rec.immediate_orders.push((order_id, true));
                }
                Ok(Slot {
                    kind: slot_kind::INTEGER,
                    value: 1,
                })
            }
            // FUN_6f1e1a20：四臂跳表@0x6f1e1a74→键串 {left,right,top,bottom}
            // →FUN_6f02a380(section "CameraMargins", 键, 缺省 0)→int×128.0f
            // （0x6f95d80c）；t>3 default 臂=0.0。返回 real 位型。
            "GetCameraMargin" => Ok(Slot {
                kind: slot_kind::REAL,
                value: (self.camera_margins.margin(handle_arg(args, 0)).to_bits()) as i32,
            }),
            // FUN_6f1f4090：8 参按 `*param_N` 间接读（real 位型）拷 8×4B 栈块
            // →FUN_6f34f3a0(CGameUI getter)→FUN_6f34da20（[+0x254] 相机
            // 管理器）→FUN_6f345420 bounds 方法（四角变换+min/max 折叠存
            // +0x4cc..0x4d8——E-0213 体）→[CGameUI+0x3c0]≠0→FUN_6f3913b0
            // （监听器复位带）。变换=运行期角度矩阵（FUN_6f347b80：
            // DAT_6fb696f8=π/2−θ 覆写）静态不可折算——产品=8 输入记录面。
            "SetCameraBounds" => {
                let mut bounds = [0.0f32; 8];
                for (i, b) in bounds.iter_mut().enumerate() {
                    *b = real_arg(args, i);
                }
                self.presentation.camera_bounds = Some(bounds);
                Ok(null_slot())
            }
            // FUN_6f1f4940：FUN_6f34f3a0(1,0) 游戏对象门（TEST/JZ——零返仅
            // 分配失败域=显式输入 game_ui_alive）→[game+0x3bc] 光照域
            // FUN_6f366f10(day,night)：各自 [+0x338]/[+0x33c] 惰建+回调对
            // 安装（FUN_6f36ea90/6f362650 体未取=光照运行期域不建模）。
            "SetDayNightModels" => {
                if self.game_ui_alive {
                    let day_id = handle_arg(args, 0);
                    let night_id = handle_arg(args, 1);
                    self.presentation.day_model_id = Some(day_id);
                    self.presentation.night_model_id = Some(night_id);
                    let day_s = args
                        .first()
                        .filter(|s| s.kind == slot_kind::STRING)
                        .and_then(|s| self.literal_text(s.value))
                        .map(str::to_string);
                    let night_s = args
                        .get(1)
                        .filter(|s| s.kind == slot_kind::STRING)
                        .and_then(|s| self.literal_text(s.value))
                        .map(str::to_string);
                    self.fx_env.daynight.game_ui_alive = true;
                    self.fx_env
                        .daynight
                        .set_day_night_models(day_s.as_deref(), night_s.as_deref());
                } else {
                    self.fx_env.daynight.game_ui_alive = false;
                }
                Ok(null_slot())
            }
            // FUN_6f1f5ef0：`ECX=串 id; CMP random,0; CMOVNZ fade,-1;
            // CALL FUN_6f0516f0; JMP FUN_6f33ce60`（=DAT_6fbe5d80=fadeRate
            // 直写+Ordinal_501("Music") 域 intern——播放链 E-0129 域不建模）。
            "SetMapMusic" => {
                let random = args.get(1).map(|s| s.value != 0).unwrap_or(false);
                let fade_bits = if random {
                    0xFFFF_FFFF
                } else {
                    args.get(2).map(|s| s.value as u32).unwrap_or(0)
                };
                self.presentation.music = Some(MapMusicState {
                    music_id: handle_arg(args, 0),
                    random,
                    fade_bits,
                });
                Ok(null_slot())
            }
            // ===== E-0245 InitBlizzard 四族容器（联盟/槽状态/Rect/Force+
            // Filter/科技/四读侧；界外依赖=登记不实现——e0245.md §9）=====
            // FUN_6f1f6030（assembly 消歧）：源/目标玩家 FUN_6f1d03d0 双解析
            // （任一失败**静默返**）→flag==0 清位支 FUN_6f226de0 / ≠0 置位支
            // FUN_6f209b80——共用写原语 FUN_6f039900(mask|bit / mask&~bit)。
            // 写域=[源玩家+0x38 域根]+0x38+type·0x10 CAgentPtr 单元→对象
            // **+0x78 位掩码**（bit=目标玩家槽）。type∈{5,9} 追加两侧聚合
            // 重建+type∈{0,6,7} 分支特例（通知/UI/游戏结果/共享反查支=界外
            // 依赖接口未闭合，登记不实现）；无 type 值域门（无界如实）。
            "SetPlayerAlliance" => {
                let (Some(src), Some(dst)) = (
                    player_slot_of(handle_arg(args, 0)),
                    player_slot_of(handle_arg(args, 1)),
                ) else {
                    return Ok(null_slot());
                };
                let which = handle_arg(args, 2);
                let set = args.get(3).map(|s| s.value != 0).unwrap_or(false);
                let bit = 1u32 << (dst & 31);
                let mask = self.alliances.entry((src, which)).or_insert(0);
                *mask = if set { *mask | bit } else { *mask & !bit };
                Ok(null_slot())
            }
            // FUN_6f1e3c50（联盟域布局定谳体）：双解析（失败返 false）→
            // per-type 单元对象+0x78 掩码测位（NEG/SBB/NEG 归一 0/1）。
            "GetPlayerAlliance" => {
                let v = match (
                    player_slot_of(handle_arg(args, 0)),
                    player_slot_of(handle_arg(args, 1)),
                ) {
                    (Some(src), Some(dst)) => {
                        (self.alliance_mask(src, handle_arg(args, 2)) & (1u32 << (dst & 31))) != 0
                    }
                    _ => false,
                };
                Ok(Slot {
                    kind: slot_kind::BOOLEAN,
                    value: v as i32,
                })
            }
            // FUN_6f1f6320（assembly 定谳）：解析门（失败静默）+**param_2<0x1a
            // （26）值域门**（门外无写）→{0xf,0x10}=GOLD/LUMBER_GATHERED 值×10
            // （汇编写死两支同乘）→FUN_6f1cbea0(state,value)：{1,2}=GOLD/
            // LUMBER 再×10 且>10⁷ 钳 10⁷→写 +0x78 值槽（state 代理寻址
            // 实参形 Ghidra 吞=未决③，产品=值表）。
            "SetPlayerState" => {
                if let Some(slot) = player_slot_of(handle_arg(args, 0)) {
                    let state = handle_arg(args, 1);
                    if (0..0x1a).contains(&state) {
                        let mut v = handle_arg(args, 2)
                            .wrapping_mul(if state == 0xf || state == 0x10 { 10 } else { 1 });
                        if (1..=2).contains(&state) {
                            v = v.wrapping_mul(10);
                            if v > 10_000_000 {
                                v = 10_000_000;
                            }
                        }
                        self.player_states.insert((slot, state), v);
                    }
                }
                Ok(null_slot())
            }
            // FUN_6f1e3fe0：解析→**[player+0x270] dword 原样返回**；失败返
            // 0（=PLAYER_SLOT_STATE_EMPTY）。写方=会话/大厅域沿留（未决④）
            // ——显式输入，缺省空槽 EMPTY。
            "GetPlayerSlotState" => {
                let v = match player_slot_of(handle_arg(args, 0)) {
                    Some(slot) => self.map_host.slot_states.get(&slot).copied().unwrap_or(0),
                    None => 0,
                };
                Ok(handle_slot(v))
            }
            // FUN_6f1e3cc0：解析→**[player+0x268] dword**；**失败返 5**
            // （=MAP_CONTROL_NONE——common.j 值域闭环互证）。读序=config 带
            // SetPlayerController 写域记录优先（后写覆盖会话注入），次=
            // session_controllers 注入面，缺省 5（对象初值未证④——注记
            // 近似取解析失败返面同值）。
            "GetPlayerController" => {
                let v = match player_slot_of(handle_arg(args, 0)) {
                    Some(slot) => self
                        .map_host
                        .players_state
                        .get(&slot)
                        .map(|r| r.controller)
                        .or_else(|| self.map_host.session_controllers.get(&slot).copied())
                        .unwrap_or(5),
                    None => 5,
                };
                Ok(handle_slot(v))
            }
            // FUN_6f1e2780（字节直读）：`mov eax,[0x6fbe4238]; mov eax,
            // [eax+0x30]; movzx eax,byte[eax+0x47]`——byte(host+0x30 地图信息
            // 对象+0x47)。写方=装载/大厅域沿留——显式输入缺省 0。
            "GetGameSpeed" => Ok(handle_slot(self.map_host.game_speed.unwrap_or(0))),
            // FUN_6f1e7960：`dword([host+0x34 对象]+0x14)`——雾旗域第四对象
            // （写方=会话域沿留）；返回原 dword（JASS B 非 0 即真）。
            "IsFogEnabled" => Ok(Slot {
                kind: slot_kind::BOOLEAN,
                value: self.map_host.fog_enabled.unwrap_or(0),
            }),
            // FUN_6f1e7970：同链 **+0x10**。
            "IsFogMaskEnabled" => Ok(Slot {
                kind: slot_kind::BOOLEAN,
                value: self.map_host.fog_mask_enabled.unwrap_or(0),
            }),
            // FUN_6f1fb6d0：`mov eax,[0x6fb592f0]; ret`——全局版本 dword，
            // **静态镜像=0xffffffff（-1 哨兵）如实**；运行期写方沿留
            // （Booty Bay TFT 会话预期注入 1；-1≠0 同走非 ROC 分支）。
            "VersionGet" => Ok(handle_slot(self.map_host.version.unwrap_or(-1))),
            // FUN_6f1ef590（RRRR→Hrect）：四输入解引→min/max 双对折叠（x 对
            // 与 y 对各自 min/max）→FUN_6f21a6f0(miny,minx,maxy,maxx) 直写
            // 四字段→FUN_6f2651d0(实例,0) 句柄注册。布局={+0x24 minY,
            // +0x28 minX, +0x2c maxY, +0x30 maxX}。
            "Rect" => {
                let (x1, y1, x2, y2) = (
                    real_arg(args, 0),
                    real_arg(args, 1),
                    real_arg(args, 2),
                    real_arg(args, 3),
                );
                let h = self.next_rect_handle;
                self.next_rect_handle = self.next_rect_handle.wrapping_add(1);
                self.rects.insert(
                    h,
                    RectRecord {
                        min_y: y1.min(y2),
                        min_x: x1.min(x2),
                        max_y: y1.max(y2),
                        max_x: x1.max(x2),
                    },
                );
                Ok(handle_slot(h))
            }
            // FUN_6f1e45f0/45d0/45b0/4590：解析→+0x24/+0x28/+0x2c/+0x30；
            // **解析失败四读恒返 0.0f**（read_bytes 定值）。
            "GetRectMinY" => Ok(Slot {
                kind: slot_kind::REAL,
                value: self.rect_field(handle_arg(args, 0), 0).to_bits() as i32,
            }),
            "GetRectMinX" => Ok(Slot {
                kind: slot_kind::REAL,
                value: self.rect_field(handle_arg(args, 0), 1).to_bits() as i32,
            }),
            "GetRectMaxY" => Ok(Slot {
                kind: slot_kind::REAL,
                value: self.rect_field(handle_arg(args, 0), 2).to_bits() as i32,
            }),
            "GetRectMaxX" => Ok(Slot {
                kind: slot_kind::REAL,
                value: self.rect_field(handle_arg(args, 0), 3).to_bits() as i32,
            }),
            // FUN_6f1ddfa0（()Hforce）：AGILE 实例借出链（E-0239 同链）→
            // FUN_6f2651d0(实例,0) 注册——产品=新 force 句柄。
            "CreateForce" => {
                let h = self.next_force_handle;
                self.next_force_handle = self.next_force_handle.wrapping_add(1);
                self.forces.insert(h, ForceRecord::default());
                Ok(handle_slot(h))
            }
            // FUN_6f1e0c70：force+玩家双解析门（任一失败静默）→
            // FUN_6f209e10：`mask |= 1<<(玩家槽&31)`——成员=force 联盟域
            // 代理 +0x78 位掩码。
            "ForceAddPlayer" => {
                if let (Some(rec), Some(slot)) = (
                    self.forces.get_mut(&handle_arg(args, 0)),
                    player_slot_of(handle_arg(args, 1)),
                ) {
                    rec.mask |= 1u32 << (slot & 31);
                }
                Ok(null_slot())
            }
            // FUN_6f1e0e50：同构→FUN_6f227050：`mask & ~(1<<槽)` 清位。
            "ForceRemovePlayer" => {
                if let (Some(rec), Some(slot)) = (
                    self.forces.get_mut(&handle_arg(args, 0)),
                    player_slot_of(handle_arg(args, 1)),
                ) {
                    rec.mask &= !(1u32 << (slot & 31));
                }
                Ok(null_slot())
            }
            // FUN_6f1e8140（Hplayer;Hforce)B：双解析门→FUN_6f21cd80 位测；
            // 失败返 0。
            "IsPlayerInForce" => {
                let v = match (
                    player_slot_of(handle_arg(args, 0)),
                    self.forces.get(&handle_arg(args, 1)),
                ) {
                    (Some(slot), Some(rec)) => (rec.mask & (1u32 << (slot & 31))) != 0,
                    _ => false,
                };
                Ok(Slot {
                    kind: slot_kind::BOOLEAN,
                    value: v as i32,
                })
            }
            // FUN_6f1e0d90（Hforce,Hboolexpr）：枚举重建核 FUN_6f211290：
            // ①FUN_6f039900(0) 清掩码；②filter 非空→boolexpr 父检查+
            // [代理+0x38]=filter；③[代理+0x3c] 预设门（沿留⑤）；④i∈0..15：
            // **[player+0x270]≠0 槽状态门**→无过滤器∨过滤器 vt+0x78 求值
            // ≠0→置位。null 过滤器免疫（InitBlizzard 主带全 null）；非空
            // filter 求值域=界外依赖→结构化拒（E-0242 P② 同策）。
            "ForceEnumPlayers" => {
                if handle_arg(args, 1) != 0 {
                    return Err(unsupported(
                        name,
                        "boolexpr/过滤器求值域未取证（vt+0x78 界外依赖）",
                        0x6f1e_0d90,
                    ));
                }
                if let Some(rec) = self.forces.get_mut(&handle_arg(args, 0)) {
                    rec.mask = 0;
                    for i in 0..16i32 {
                        if self.map_host.slot_states.get(&i).copied().unwrap_or(0) != 0 {
                            rec.mask |= 1u32 << i;
                        }
                    }
                }
                Ok(null_slot())
            }
            // FUN_6f1e0720（C→Hfilterfunc）：FUN_6f266f90 解析核——[ctx+0x210]
            // code-id 哈希缓存查（E-0211S 同表第二次互证；hit=同 wrapper 节点
            // 复用）→新借出实例交换 node[6]+vt+0x7c(code_id) 装码→
            // FUN_6f2651d0(实例,0) 注册=**每次调用新句柄**。过滤器求值
            // （vt+0x78）=界外依赖——产品=包装缓存+记录形。
            "Filter" => {
                let code_id = handle_arg(args, 0);
                let node_seq = match self.filter_code_nodes.get(&code_id) {
                    Some(s) => *s,
                    None => {
                        let s = self.next_node_seq();
                        self.filter_code_nodes.insert(code_id, s);
                        s
                    }
                };
                let h = self.next_filter_handle;
                self.next_filter_handle = self.next_filter_handle.wrapping_add(1);
                self.filterfuncs
                    .insert(h, FilterFuncRecord { code_id, node_seq });
                Ok(handle_slot(h))
            }
            // FUN_6f1e4200：解析门→FUN_6f215f40(techId,flags)=E-0229 objdb
            // 域依赖接口（体未取）→返回 **等级阈 1≤level**（param_3=(具体
            // only?0:8)|0x10）。等级查询域=显式注入面（缺省零科技——main
            // 期 level 0→false）。
            "GetPlayerTechResearched" => {
                let v = match player_slot_of(handle_arg(args, 0)) {
                    Some(slot) => {
                        let tech = handle_arg(args, 1);
                        let level = self.tech_levels.get(&(slot, tech)).copied().unwrap_or(0);
                        1 <= level
                    }
                    None => false,
                };
                Ok(Slot {
                    kind: slot_kind::BOOLEAN,
                    value: v as i32,
                })
            }
            // FUN_6f1f6410：解析门→FUN_6f211930(techId,1)=per-tech 记录
            // GetOrAdd（fourCC 哈希=E-0229 族互证；miss 建链=objdb/网域
            // 依赖界外）→**[记录+0x18]=max**；尾 CGameUI 门→FUN_6f354fc0
            // （UI 刷新=界外依赖注记）。
            "SetPlayerTechMaxAllowed" => {
                if let Some(slot) = player_slot_of(handle_arg(args, 0)) {
                    self.tech_max_allowed
                        .insert((slot, handle_arg(args, 1)), handle_arg(args, 2));
                }
                Ok(null_slot())
            }
            // FUN_6f1f3e60/3e70：单 callee 转发（FUN_6f412550/6f4125a0——
            // 物品栏/库存槽布局域体未取=依赖接口；产品=记录形）。
            "SetAllItemTypeSlots" => {
                self.map_host.item_type_slots = Some(handle_arg(args, 0));
                Ok(null_slot())
            }
            "SetAllUnitTypeSlots" => {
                self.map_host.unit_type_slots = Some(handle_arg(args, 0));
                Ok(null_slot())
            }
            // ===== E-0253 melee 71 名首批消费（2026-11-17 世界成型刀；全表=
            // docs/evidence/e0253.md §9——逐名锚内注；未列名走 catch-all
            // 结构化拒）=====
            // ——开局位置族（事实面E：值域门 i>0xb→0；开局位表=[host+0xac
            // +i*0x2c]{+0x00 x,+0x04 y} stride 0x2c——E-0211V DefineStartLocation
            // 写侧同表；未定义槽读=引擎原始内存读，产品缺省 0.0f=显式注记）——
            // FUN_6f1e4000：解析→[player+0x274]（SetPlayerStartLocation 写侧
            // E-0211W 同域对偶）；失败返 0。
            "GetPlayerStartLocation" => {
                Ok(handle_slot(match player_slot_of(handle_arg(args, 0)) {
                    Some(slot) => self
                        .map_host
                        .players_state
                        .get(&slot)
                        .map(|r| r.start_location)
                        .unwrap_or(0),
                    None => 0,
                }))
            }
            // FUN_6f1e5650：i>0xb→0；[host+0xac+i*0x2c]。
            "GetStartLocationX" => {
                let i = handle_arg(args, 0);
                Ok(Slot {
                    kind: slot_kind::REAL,
                    value: if (0..=0xb).contains(&i) {
                        self.map_host
                            .start_locations
                            .get(&i)
                            .map(|r| r.x)
                            .unwrap_or(0.0)
                            .to_bits() as i32
                    } else {
                        0
                    },
                })
            }
            // FUN_6f1e5670：同门；[host+0xb0+i*0x2c]。
            "GetStartLocationY" => {
                let i = handle_arg(args, 0);
                Ok(Slot {
                    kind: slot_kind::REAL,
                    value: if (0..=0xb).contains(&i) {
                        self.map_host
                            .start_locations
                            .get(&i)
                            .map(|r| r.y)
                            .unwrap_or(0.0)
                            .to_bits() as i32
                    } else {
                        0
                    },
                })
            }
            // FUN_6f1e5600：同门→Location(x,y)（双读→产生侧单一源）。
            "GetStartLocationLoc" => {
                let i = handle_arg(args, 0);
                if !(0..=0xb).contains(&i) {
                    return Ok(handle_slot(0));
                }
                let (x, y) = match self.map_host.start_locations.get(&i) {
                    Some(r) => (r.x, r.y),
                    None => (0.0, 0.0),
                };
                Ok(handle_slot(self.create_location(x, y)))
            }
            // FUN_6f1f0c10（RR→Hlocation）：AGILE 借出→{+0x24,+0x28} 写→
            // 注册（借出形第二实参=1）——产生侧单一源。
            "Location" => Ok(handle_slot(
                self.create_location(real_arg(args, 0), real_arg(args, 1)),
            )),
            // FUN_6f1e3240/6f1e3260：FUN_6f1d0010 门→[+0x24]/[+0x28]；
            // 解析失败恒返 0.0f（E-0253 §5 读侧定值）。
            "GetLocationX" => Ok(Slot {
                kind: slot_kind::REAL,
                value: self
                    .location_of(handle_arg(args, 0))
                    .map(|l| l.x)
                    .unwrap_or(0.0)
                    .to_bits() as i32,
            }),
            "GetLocationY" => Ok(Slot {
                kind: slot_kind::REAL,
                value: self
                    .location_of(handle_arg(args, 0))
                    .map(|l| l.y)
                    .unwrap_or(0.0)
                    .to_bits() as i32,
            }),
            // ——资源域读写对偶（事实面B：playerstate 值域门 <0x1a=26 与
            // SetPlayerState 同门；×10 存储约定三站：写×10〔E-0245 §6〕/
            // 读÷10/事件阈÷10 装配）——
            // FUN_6f1e4080：解析→param_2>0x19→0→FUN_6f039860 读→÷10 折算：
            // state∈{1,2}（GOLD/LUMBER）∨{0xf,0x10}（GOLD/LUMBER_GATHERED）→
            // 值÷10；其余恒等。产品=player_states 值表读（miss=0——引擎
            // +0x78 值槽未写读面）。未决③ state 代理寻址 Ghidra 吞=沿引。
            "GetPlayerState" => {
                let slot = player_slot_of(handle_arg(args, 0));
                let state = handle_arg(args, 1);
                if slot.is_none() || !(0..0x1a).contains(&state) {
                    return Ok(Slot {
                        kind: slot_kind::INTEGER,
                        value: 0,
                    });
                }
                let raw = self
                    .player_states
                    .get(&(slot.expect("守内"), state))
                    .copied()
                    .unwrap_or(0);
                let v = if (1..=2).contains(&state) || (0xf..=0x10).contains(&state) {
                    raw / 10
                } else {
                    raw
                };
                Ok(Slot {
                    kind: slot_kind::INTEGER,
                    value: v,
                })
            }
            // ——玩家杂读（事实面D）——
            // FUN_6f1e1500：player 解析→null→0；[player+0x26c] dword
            // （aidifficulty 读侧；写方沿留=显式输入）。
            "GetAIDifficulty" => {
                let v = match player_slot_of(handle_arg(args, 0)) {
                    Some(slot) => self
                        .map_host
                        .ai_difficulties
                        .get(&slot)
                        .copied()
                        .unwrap_or(0),
                    None => 0,
                };
                Ok(Slot {
                    kind: slot_kind::INTEGER,
                    value: v,
                })
            }
            // FUN_6f1e3d70：解析→null→**1（缺省 RACE_HUMAN 非零缺省）**；
            // [player+0x260] dword=显式注入面（会话写方沿留，缺省 0 注记）。
            "GetPlayerRace" => {
                let v = match player_slot_of(handle_arg(args, 0)) {
                    Some(slot) => self.map_host.races.get(&slot).copied().unwrap_or(0),
                    None => 1,
                };
                Ok(handle_slot(v))
            }
            // FUN_6f1e3150：host 门→FUN_6f30e990→**word[host+0x2a]**→尾段
            // 句柄化（FUN_6f1c3330 形）。产品=Player(local_slot)（缺省 0；
            // ⑮ +0x28/+0x2a 双 word 张力沿引=归属窗核）。
            "GetLocalPlayer" => Ok(handle_slot(
                PLAYER_HANDLE_BASE.wrapping_add(self.map_host.local_slot.unwrap_or(0)),
            )),
            // FUN_6f1e7e50（mapflag→bool）：[host+0x30]+0x38 位测 `& flag`；
            // 无值域门（任意 flag 直测）；缺省 0=无旗置位（写方沿留）。
            "IsMapFlagSet" => {
                let flags = self.map_host.map_flags.unwrap_or(0);
                Ok(Slot {
                    kind: slot_kind::BOOLEAN,
                    value: i32::from(flags & (handle_arg(args, 0) as u32) != 0),
                })
            }
            // ——世界单位读侧族（事实面A/E-0250 位置提供者对偶）——
            // FUN_6f1e6670：[unit+0x30] dword=fourCC 单位类型 id；失败返 0。
            "GetUnitTypeId" => Ok(handle_slot(match self.units.get(&handle_arg(args, 0)) {
                Some(rec) => rec.unit_id,
                None => 0,
            })),
            // FUN_6f1e66b0/6f1e66f0（E-0250）：vt+0xb8 位置提供者→运动管理器
            // 单例→提供者 +0x70/+0x74=现行 x/y。产品＝位置读穿函数
            // （增补六 C20：提供者现位实时算，不在提供者里回退放置事实）。
            "GetUnitX" => Ok(Slot {
                kind: slot_kind::REAL,
                value: self
                    .unit_position(handle_arg(args, 0))
                    .map(|p| p[0])
                    .unwrap_or(0.0)
                    .to_bits() as i32,
            }),
            "GetUnitY" => Ok(Slot {
                kind: slot_kind::REAL,
                value: self
                    .unit_position(handle_arg(args, 0))
                    .map(|p| p[1])
                    .unwrap_or(0.0)
                    .to_bits() as i32,
            }),
            // FUN_6f1e6280（Hunit→Hlocation）：unit 解析→null→null；vt+0xb8
            // （槽46 位置提供者——E-0250 读侧同槽互证）→FUN_6f03b720→buf 拷
            // →尾调 Location(x,y)。
            "GetUnitLoc" => {
                let Some([x, y]) = self.unit_position(handle_arg(args, 0)) else {
                    return Ok(handle_slot(0));
                };
                Ok(handle_slot(self.create_location(x, y)))
            }
            // FUN_6f1e3ba0：unit 解析→null→null；vt+0xec（槽59）→owner 对象
            // →FUN_6f1c3330 句柄化（E-0245 §5 槽位→玩家句柄原语复用互证）。
            "GetOwningPlayer" => {
                let v = self
                    .units
                    .get(&handle_arg(args, 0))
                    .map(|r| PLAYER_HANDLE_BASE.wrapping_add(r.owner))
                    .unwrap_or(0);
                Ok(handle_slot(v))
            }
            // FUN_6f1e47b0：双门（+agl 五件套+6f66e8f0）→同键 GetOrAdd→
            // miss 0/[rec+0x6c] 读返——Set/Get 读写对偶闭环。产品=resource_
            // amount 读（miss=0——引擎能力记录 miss 建链读零同值面）。
            "GetResourceAmount" => Ok(handle_slot(match self.units.get(&handle_arg(args, 0)) {
                Some(rec) => rec.resource_amount.unwrap_or(0),
                None => 0,
            })),
            // FUN_6f1f2f80：unit 解析→null 静默→vt+0x84+FUN_6f676f60(1,1)。
            // **移除域写方⑨沿留=记录形**：removed 旗承载（世界单位集口径
            // =旗 false 行）；引擎移除后句柄读侧语义未逐=沿留注记。落世界
            // 账本（U-B6）不移除实例——账本=落世界时点事实，移除面只在
            // 本记录旗（写方未证不猜账本删除语义）。
            "RemoveUnit" => {
                if let Some(rec) = self.units.get_mut(&handle_arg(args, 0)) {
                    rec.removed = true;
                }
                Ok(null_slot())
            }
            // ——能力记录域（事实面A：FUN_6f46f440 GetOrAdd 同原语三用）——
            // FUN_6f1fa510（Hunit;I→bool）：解析→null→false；**已有该记录→
            // 立即返 false（不重复施加门）**；miss→添加链→返 记录创建!=0。
            "UnitAddAbility" => {
                let unit_handle = handle_arg(args, 0);
                let ability = handle_arg(args, 1);
                let Some(rec) = self.units.get_mut(&unit_handle) else {
                    return Ok(Slot {
                        kind: slot_kind::BOOLEAN,
                        value: 0,
                    });
                };
                let added = !rec.abilities.contains_key(&ability);
                if added {
                    rec.abilities.insert(ability, 0);
                }
                drop(rec);
                // E-0310 S2：同步 spell 域 CAbility 容器（单一源）。
                if added {
                    self.spell_ensure_ability(unit_handle, ability);
                }
                Ok(Slot {
                    kind: slot_kind::BOOLEAN,
                    value: i32::from(added),
                })
            }
            // FUN_6f1fafa0（Hunit;BI→bool）：解析（null→0 静默）；miss→0；
            // 命中→`[rec+0x38] += permanent?1:-1`（permanent 引用计数）返 1。
            "UnitMakeAbilityPermanent" => {
                let unit = handle_arg(args, 0);
                let ability = handle_arg(args, 2);
                let permanent = args.get(1).map(|s| s.value != 0).unwrap_or(false);
                let ok = match self.units.get_mut(&unit) {
                    Some(rec) => match rec.abilities.get_mut(&ability) {
                        Some(count) => {
                            *count += if permanent { 1 } else { -1 };
                            true
                        }
                        None => false,
                    },
                    None => false,
                };
                if ok {
                    // E-0310 S2：spell 域 `perm_38` 引用计数单源同步。
                    self.spell_make_permanent(unit, ability, permanent);
                }
                return Ok(Slot {
                    kind: slot_kind::BOOLEAN,
                    value: i32::from(ok),
                });
            }
            // ——相机写方/Preloader 沿留记录面（事实面E）——
            // FUN_6f1f4200（RR）：FUN_6f34f3a0≠0 ∧ FUN_6f34da20()≠0 双门→
            // FUN_6f346440(x,y)（相机主写方体未逐=沿留归 camstate/camctx 窗；
            // 产品门=game_ui_alive 显式输入）→输入记录。
            "SetCameraPosition" => {
                if self.game_ui_alive {
                    self.presentation.camera_position =
                        Some((real_arg(args, 0), real_arg(args, 1)));
                }
                Ok(null_slot())
            }
            // FUN_6f1f4250：无门直调 FUN_6f34da20(x,y)+FUN_6f346210(x,y)
            // （第二写方；实参形吞警戒=业务语义沿留 camstate 窗裁定）→输入记录。
            "SetCameraQuickPosition" => {
                self.presentation.camera_quick_position =
                    Some((real_arg(args, 0), real_arg(args, 1)));
                Ok(null_slot())
            }
            // FUN_6f1f2190（S）：FUN_6f0516f0 串解析→null/空串→静默；
            // FUN_6f048c10(buf,1) 装载原语双调+关联装载带（E-0221 Preload 域
            // 沿留）——产品=非 null 串 id 记录（空串字面量判别=串表面未建模，
            // 核无串解析面——注记沿留）。
            "Preloader" => {
                let id = handle_arg(args, 0);
                if id != 0 {
                    self.presentation.preloads.push(id);
                }
                Ok(null_slot())
            }
            // ——timerdialog UI 记录面（事实面E；UI 写方沿留）——
            // FUN_6f1deb90（Htimer→Htimerdialog）：timer 解析器 FUN_6f1d0dd0→
            // AGILE 借出→FUN_6f21a770 绑定→句柄注册→借出归还。**null timer
            // 收纳**（BJ 用法面 CreateTimerDialog(null)——E-0251 M1 AGILE 门
            // null 静默零崩溃注记）。
            "CreateTimerDialog" => {
                let timer = handle_arg(args, 0);
                let bound = if timer == 0 {
                    None
                } else if self.timers.contains_key(&timer) {
                    Some(timer)
                } else {
                    return Ok(handle_slot(0));
                };
                let h = self.next_timer_dialog_handle;
                self.next_timer_dialog_handle = self.next_timer_dialog_handle.wrapping_add(1);
                self.timer_dialogs.insert(
                    h,
                    TimerDialogRecord {
                        timer: bound,
                        title_id: None,
                        displayed: None,
                        real_time_remaining: None,
                    },
                );
                Ok(handle_slot(h))
            }
            // FUN_6f1f8ec0（Htimerdialog;S）：timerdialog 解析器 FUN_6f1d0c90→
            // null 静默→FUN_6f214810 门→FUN_6f1fba20 串域→FUN_6f3b44c0(title)
            // （UI 写方沿留）——产品=标题串 id 记录。
            "TimerDialogSetTitle" => {
                if let Some(rec) = self.timer_dialogs.get_mut(&handle_arg(args, 0)) {
                    rec.title_id = Some(handle_arg(args, 1));
                }
                Ok(null_slot())
            }
            // FUN_6f1e31d0（S→S）：FUN_6f1fba20 串域解析→miss→null；命中→
            // FUN_6f090b00(0x800)（E-0246 按名取串原语复用互证——键槽 0x800）。
            // 产品=会话无 UI 串表装载⇒全 miss 面→null（0）——取值核沿留
            // 注记（任务记录 U-B4 相邻）。
            "GetLocalizedString" => Ok(Slot {
                kind: slot_kind::STRING,
                value: 0,
            }),
            // FUN_6f1e41c0：解析门→min(FUN_6f6ad2e0 全局上限, FUN_6f2486e0
            // 记录值)——**核未逐沿留**：产品=tech_max_allowed 记录值读
            // （miss=0；全局上限折叠未建模=沿留注记，E-0253 §9 #4）。
            "GetPlayerTechMaxAllowed" => {
                let v = match player_slot_of(handle_arg(args, 0)) {
                    Some(slot) => self
                        .tech_max_allowed
                        .get(&(slot, handle_arg(args, 1)))
                        .copied()
                        .unwrap_or(0),
                    None => 0,
                };
                Ok(handle_slot(v))
            }
            // FUN_6f1df620/FUN_6f1f2dd0：解析→**vt+0x5c 析构槽**（jumptable
            // 警告=Ghidra 恢复失败非语义——未决⑦ 逐类语义未证=结构化拒
            // 沿守，与 DestroyTimer/DestroyTrigger 同策）。
            "DestroyForce" => Err(unsupported(
                name,
                "vt+0x5c 析构槽体未转录（E-0245 未决⑦）",
                0x6f1d_f620,
            )),
            "RemoveRect" => Err(unsupported(
                name,
                "vt+0x5c 析构槽体未转录（E-0245 未决⑦）",
                0x6f1f_2dd0,
            )),
            // ===== E-0278 melee 残 25 名臂（dialog/限时文本/锦标赛/作弊门/
            // TimerDialog/杂读——真实现与带证据结构化拒两类）=====
            // FUN_6f1dfa60：工厂（FUN_6f1012b0(1)[+0x54]→vt+0x1c ctor→
            // [obj+4] 引用计数+1→vt+0x78→句柄注册 FUN_6f2651d0(obj,0)）。
            "DialogCreate" => {
                let h = DIALOG_HANDLE_BASE.wrapping_add(self.next_dialog_handle);
                self.next_dialog_handle += 1;
                self.dialogs.insert(h, DialogRecord::default());
                Ok(handle_slot(h))
            }
            // FUN_6f1dfbe0：FUN_6f1d08d0 解析门（miss 静默）→FUN_6f1fba20
            // 串→FUN_6f22b910 核（FUN_6f2147e0 门→FUN_6f3b1c30 UI 文本框
            // 写——glue 域沿留=记录承载）。
            "DialogSetMessage" => {
                if let Some(rec) = self.dialogs.get_mut(&handle_arg(args, 0)) {
                    rec.message_id = Some(handle_arg(args, 1));
                }
                Ok(null_slot())
            }
            // FUN_6f1df9a0/FUN_6f1df9f0：解析门→FUN_6f1fba20 串→
            // FUN_6f209cc0 核（AddButton=热键 param_3/quit=0/计分=0；
            // AddQuitButton=热键 param_4/**quit 旗=1**/计分=param_2）→
            // 句柄注册返 button 句柄（miss 解析=0 句柄静默返）。
            "DialogAddButton" => {
                let bh = self.dialog_add_button(handle_arg(args, 0), handle_arg(args, 2), false, None);
                Ok(handle_slot(bh))
            }
            "DialogAddQuitButton" => {
                let bh = self.dialog_add_button(
                    handle_arg(args, 0),
                    handle_arg(args, 3),
                    true,
                    Some(handle_arg(args, 1) != 0),
                );
                Ok(handle_slot(bh))
            }
            // FUN_6f1dfb70：player 解析门→**本地玩家门**（本地槽句柄化
            // FUN_6f1c3330(*(u16*)(DAT_6fbe4238+0x28))≠解析句柄即静默）→
            // dialog 解析门→FUN_6f30e9a0()==0 门→FUN_6f22be40(flag) 显示核
            // （glue 域沿留=记录承载）。
            "DialogDisplay" => {
                let local = PLAYER_HANDLE_BASE.wrapping_add(self.map_host.local_slot.unwrap_or(0));
                if handle_arg(args, 0) == local {
                    if let Some(rec) = self.dialogs.get_mut(&handle_arg(args, 1)) {
                        rec.displayed = Some(handle_arg(args, 2) != 0);
                    }
                }
                Ok(null_slot())
            }
            // FUN_6f1dfd90：player 门→玩家名前缀格式化
            // （FUN_6f24a890(1)+Ordinal_578(buf,0x400,串,1)）→
            // FUN_6f34f3a0/FUN_6f357640 HUD 写对（-1 通道全播；深体沿留
            // =记录承载；JASS real 按址传——x/y/duration 实参位）。
            "DisplayTimedTextFromPlayer" => {
                if let Some(slot) = player_slot_of(handle_arg(args, 0)) {
                    self.timed_texts.push(TimedTextRecord {
                        player_slot: slot,
                        x: real_arg(args, 1),
                        y: real_arg(args, 2),
                        duration: real_arg(args, 3),
                        text_id: handle_arg(args, 4),
                        prefix_player_name: true,
                    });
                }
                Ok(null_slot())
            }
            // FUN_6f1dfe70：player 门+**本地玩家门** FUN_6f249300
            // （本地槽==player 槽比对）→同写对（无前缀）。
            "DisplayTimedTextToPlayer" => {
                if let Some(slot) = player_slot_of(handle_arg(args, 0)) {
                    if slot == self.map_host.local_slot.unwrap_or(0) {
                        self.timed_texts.push(TimedTextRecord {
                            player_slot: slot,
                            x: real_arg(args, 1),
                            y: real_arg(args, 2),
                            duration: real_arg(args, 3),
                            text_id: handle_arg(args, 4),
                            prefix_player_name: false,
                        });
                    }
                }
                Ok(null_slot())
            }
            // FUN_6f1e5ae0（asm 手解 26B）：CALL FUN_6f1e5d90（ctx 键读者）
            // →`add eax,0x80200; cmp eax,0x80302`＝键 0x80302 门（不匹配
            // →xor eax→0）→FUN_6f1e5dd0（事件有效性 [+0x5c]≠0）→
            // `mov eax,[eax+0x20]` 返事件数据字段。产品=ctx_event_key 域
            // 挂接（GetTrainedUnit 同制）；锦标赛事件不 fire ⇒ 键不匹配
            // ⇒ 0（引擎非锦标赛期同面）。
            "GetTournamentFinishNowRule" => Ok(Slot {
                kind: slot_kind::INTEGER,
                value: match (self.ctx_event_key, self.ctx_event_field20) {
                    (Some(0x80302), Some(v)) => v,
                    _ => 0,
                },
            }),
            // FUN_6f1e5b10（asm 手解 26B）：同形；键 0x80301 门；返
            // [事件+0x20]（real 位型——返值 dword 直转）。
            "GetTournamentFinishSoonTimeRemaining" => Ok(Slot {
                kind: slot_kind::REAL,
                value: match (self.ctx_event_key, self.ctx_event_field20) {
                    (Some(0x80301), Some(v)) => v,
                    _ => 0,
                },
            }),
            // FUN_6f1e5b40：player 门→FUN_6f24d5e0 核=FUN_6f661060 walker
            // 走查累加（visitor FUN_6f24d610 体未逐=未决②）。
            "GetTournamentScore" => Err(unsupported(
                name,
                "锦标赛分走查 visitor FUN_6f24d610 体未逐（E-0278 面③）",
                0x6f1e_5b40,
            )),
            // FUN_6f1e7fb0（asm 手解 30B）：mov ecx,0xd; call 解析器→
            // [eax+0x10]→[eax]→test→**flags 字节+4 bit0x40**（jz→0）。
            "IsNoDefeatCheat" => Ok(Slot {
                kind: slot_kind::BOOLEAN,
                value: (self.cheat_flags & 0x40 != 0) as i32,
            }),
            // FUN_6f1e7fe0（asm 手解 30B）：同形；**bit0x80**。
            "IsNoVictoryCheat" => Ok(Slot {
                kind: slot_kind::BOOLEAN,
                value: (self.cheat_flags & 0x80 != 0) as i32,
            }),
            // FUN_6f1f8de0：FUN_6f1d0c90 解析门（miss 静默）→FUN_6f22bea0
            // 核：绑定 timer FUN_6f214810()≠0 门→[+0x34]=flag+显/隐对
            // （**timer 未绑=门不写**；UI 链沿留=记录承载）。
            "TimerDialogDisplay" => {
                if let Some(rec) = self.timer_dialogs.get_mut(&handle_arg(args, 0)) {
                    if rec.timer.is_some() {
                        rec.displayed = Some(handle_arg(args, 1) != 0);
                    }
                }
                Ok(null_slot())
            }
            // FUN_6f1f8e00：解析门+绑定 timer 门→FUN_6f3b2d90 核：>0.0→
            // {shown=1,值}；≤0.0→双清零（None=清零/未置面）。
            "TimerDialogSetRealTimeRemaining" => {
                if let Some(rec) = self.timer_dialogs.get_mut(&handle_arg(args, 0)) {
                    if rec.timer.is_some() {
                        let v = real_arg(args, 1);
                        rec.real_time_remaining = if v > 0.0 { Some(v) } else { None };
                    }
                }
                Ok(null_slot())
            }
            // FUN_6f1df100：player 门（FUN_6f1d03d0）+force 门
            // （FUN_6f1cf750——E-0245 同体）→FUN_6f039860() 掩码（E-0263
            // 同体算子取）→FUN_6f241240(flag,掩码) 核：flag≠0→
            // [player+0x328]=掩码+stat 广播对；flag==0→[player+0x328]=0+
            // 视野恢复（FUN_6f511f30 域沿留）。产品=暴露掩码域记录。
            "CripplePlayer" => {
                if let (Some(slot), Some(force)) = (
                    player_slot_of(handle_arg(args, 0)),
                    self.forces.get(&handle_arg(args, 1)),
                ) {
                    let mask = if handle_arg(args, 2) != 0 {
                        (force.mask & 0xffff) as u16
                    } else {
                        0
                    };
                    self.player_cripple_masks.insert(slot, mask);
                }
                Ok(null_slot())
            }
            // FUN_6f1da970：player 门→FUN_6f23e390 英雄数据数组重建
            // （[player+0x2e4/0x2e8/0x2ec] CAgentPtr<CUnit> 表——RTTI
            // __AUBestHeroData__）+FUN_6f23e570 惰性分缓存（+0x32c/0x330）。
            "CachePlayerHeroData" => Err(unsupported(
                name,
                "英雄数据域深体未逐（[player+0x2e4..0x2ec] 数组+0x32c/0x330 缓存——E-0278 面⑥）",
                0x6f1d_a970,
            )),
            // FUN_6f1e31a0：FUN_6f0516f0 串解析→ptr≠0∧非空门→
            // FUN_6f02a380(0) 偏好域 int getter（ECX=键串——GetCameraMargin
            // 同体）；空串/miss→0。产品=显式输入表（miss→0；串文本非空
            // 门=StringHeap 域沿留注记）。
            "GetLocalizedHotkey" => {
                let sid = handle_arg(args, 0);
                if sid == 0 {
                    return Ok(Slot {
                        kind: slot_kind::INTEGER,
                        value: 0,
                    });
                }
                Ok(Slot {
                    kind: slot_kind::INTEGER,
                    value: self.localized_hotkeys.get(&sid).copied().unwrap_or(0),
                })
            }
            // FUN_6f1e40e0：player 门∧[player+0x2d0]≠0 计数器容器门→
            // FUN_6f215f20(flag)=[容器+0x58]+(flag?[容器+0x54]:0)。计数器
            // 写方未证（未决③）=结构化拒（禁从 EntityStore 派生发明计数口径）。
            // FUN_6f1e40e0：player 门∧[player+0x2d0] CTechTree 门→
            // FUN_6f215f20(flag)=[树+0x58]+(flag?[树+0x54]:0)（R10 计数
            // 器写方四体已闭——E-0278 增补二）。产品=科技树计数域真读；
            // 分类器（配置键读 +0xb4）与生灭接线未转录=显式注入域（缺树
            // =门不过返 0——与引擎空树同面）。
            "GetPlayerStructureCount" => {
                let v = match player_slot_of(handle_arg(args, 0)) {
                    Some(slot) => match self.tech_trees.get(&slot) {
                        Some(tree) => {
                            let done = tree.done_structures;
                            let queued = if handle_arg(args, 1) != 0 {
                                tree.queued_structures
                            } else {
                                0
                            };
                            done + queued
                        }
                        None => 0,
                    },
                    None => 0,
                };
                Ok(Slot {
                    kind: slot_kind::INTEGER,
                    value: v,
                })
            }
            // FUN_6f1e4230（E-0278 面⑥+E-0278m asm）：player 门→
            // [ctx+0x2d0] 树门→host DAT 门（产品=会话装载恒开面注记）→
            // 串 id 解析→FUN_6f1c2870 名查（objdb 快照 U-D1 未集=
            // typed_unit_names 显式供给；miss→0）→旗装配 param_3?0x16:
            // 0x10（param_4→|8）→FUN_6f215f40 递归计数（旗选域/bit5 停/
            // bit3 第二族+旗|2——见 typed_unit_count）。
            "GetPlayerTypedUnitCount" => {
                let v = match player_slot_of(handle_arg(args, 0)) {
                    Some(slot) if self.tech_trees.contains_key(&slot) => {
                        let text = self
                            .literal_strings
                            .get(handle_arg(args, 1) as usize)
                            .cloned();
                        match text
                            .as_deref()
                            .and_then(|n| self.typed_unit_names.get(n).copied())
                        {
                            Some(fourcc) => {
                                let mut flags =
                                    if handle_arg(args, 2) != 0 { 0x16 } else { 0x10 };
                                if handle_arg(args, 3) != 0 {
                                    flags |= 8;
                                }
                                self.typed_unit_count(slot, fourcc, flags)
                            }
                            None => 0,
                        }
                    }
                    _ => 0,
                };
                Ok(Slot {
                    kind: slot_kind::INTEGER,
                    value: v,
                })
            }
            // FUN_6f1f8150：player 门→串解析→FUN_6f1fbb70(1) 核（AI 管理器
            // FUN_6f2877b0+脚本档 FUN_6f287680(0x104) 双门→FUN_6f895040 AI
            // 脚本装载）——AI 脚本域后置。
            "StartMeleeAI" => Err(unsupported(
                name,
                "AI 脚本装载域 FUN_6f895040 后置（双门链在档——E-0278 面⑥）",
                0x6f1f_8150,
            )),
            // FUN_6f1f2980（e0253 §5）：unit 门→FUN_6f892d20=真体非桩
            // （FUN_6f893810+FUN_6f6608c0(0)+FUN_6f88e130——AI guard 域
            // 6f89* 高段）——AI 域后置。
            "RecycleGuardPosition" => Err(unsupported(
                name,
                "AI guard 域 FUN_6f892d20 三调用体未逐（E-0278 面⑥）",
                0x6f1f_2980,
            )),
            // FUN_6f1f3f80（e0253 §6）：player+loc 双门→slot byte→
            // FUN_6f472160 写方（softfloat 坐标对+FUN_6f473180 blight tile
            // 核+FUN_6f02f3c0 事件布防 0x4fb0000）——blight 地形域深体。
            "SetBlightLoc" => Err(unsupported(
                name,
                "blight 地形写方 FUN_6f473160/6f473180 域未逐（E-0278 面⑦）",
                0x6f1f_3f80,
            )),
            // FUN_6f1fa700（e0253 §3）：unit 门→位置读→FUN_6f63a040 物品
            // 创建→双门→[item+0x20]|=0x100→句柄——CItem 域深体沿留。
            "UnitAddItemById" => Err(unsupported(
                name,
                "CItem 域深体未逐（创建链在档——e0253 §3）",
                0x6f1f_a700,
            )),
            // FUN_6f1e96a0（e0253 §3+E-0278 面⑦）：FUN_6f1f1900 串查
            // （miss→0）→FUN_6f1e96c0（unit+widget 双门→vt+0x64→
            // FUN_6f1e9710 下发核）——产品记录 {串 id,目标,恒 true}（同
            // IssueImmediateOrder Y-③ 注记：查表 miss 面未建模）。
            "IssueTargetOrder" => {
                if let Some(rec) = self.units.get_mut(&handle_arg(args, 0)) {
                    rec.target_orders
                        .push((handle_arg(args, 1), handle_arg(args, 2), true));
                }
                Ok(Slot {
                    kind: slot_kind::BOOLEAN,
                    value: 1,
                })
            }
            // FUN_6f1dd900（e0253 §3+E-0278 面⑦ 288B 字节）：player 门
            // （miss→0）→缺省朝向 DAT_6fb5943c（0.01746 rad）→**mov edx,
            // 0x6E676F6C='ngol' fourCC**（e0253「四CC 形吞」收口）→工厂
            // FUN_6f630f20 族（CreateUnit 同体）→vt+0x84 槽→能力记录链
            // FUN_6f4b88a0(0,0,1,1)+FUN_6f46f440（fourCC 仍形吞=未决④）+
            // FUN_6f4c7090 施加→句柄。产品=CreateUnit 记录面（缺省朝向
            // 装载形与能力链不建模=注记）。
            "CreateBlightedGoldmine" => {
                let owner = player_slot_of(handle_arg(args, 0));
                let h = self.create_unit_world(
                    owner,
                    0x6E676F6C_i32,
                    real_arg(args, 1),
                    real_arg(args, 2),
                    real_arg(args, 3),
                );
                Ok(handle_slot(h))
            }
            _ => {
                // 表内其余 native：fn 在档但实现体未取证——结构化拒（fn_va
                // 透出）；表外=未注册名。
                match jass::native(name) {
                    Some(e) => Err(unsupported(
                        name,
                        if e.ai_only {
                            "仅 AI 块注册（fn=空桩 0x6f70a0c0）"
                        } else {
                            "注册 fn 在档，实现体未取证/未转录"
                        },
                        e.fn_va,
                    )),
                    None => Err(unsupported(
                        name,
                        "native 名不在注册表（NATIVE_TABLE 1291）",
                        0,
                    )),
                }
            }
        }
    }

    fn call(&mut self, name: &str, args: &[Slot]) -> Slot {
        self.try_call(name, args).unwrap_or_else(|_| null_slot())
    }

    fn take_reentrant_calls(&mut self) -> Vec<u32> {
        let entries = self.host.take_pending_action_entries();
        if !entries.is_empty() {
            // 0x15 尾重入排空（嵌套 TriggerExecute 动作环）——非空才落档
            // （每次 native 调用尾都会询问，空=零边）。
            self.journal_push(TriggerJournalOp::ReentrantDrain {
                entries: entries.clone(),
            });
        }
        entries
    }

    // ===== E-0330 增补二：线程让步／子线程（S7.4／S01–S04）=====

    fn take_thread_yield(&mut self) -> Option<crate::script_runtime::stream_vm::ThreadYield> {
        if std::mem::take(&mut self.ai_suspend) {
            return Some(crate::script_runtime::stream_vm::ThreadYield::Suspend);
        }
        if std::mem::take(&mut self.ai_sync_wait) {
            return Some(crate::script_runtime::stream_vm::ThreadYield::SyncWait);
        }
        None
    }

    fn clear_thread_yield(&mut self) {
        // 解释器入口清 `+0x34/+0x38/+0x3c`（S7.4 实测）。
        self.ai_suspend = false;
        self.ai_sync_wait = false;
    }

    fn next_spawned_thread(&mut self) -> Option<u32> {
        let (code, idx) = self.ai_spawn_queue.pop_front()?;
        // 当前线程上下文切到子槽（`[+0x29c]`），父槽入栈待复原。
        let saved = self
            .ai
            .current_slot
            .map(|s| self.ai.player(s).cur_thread_idx)
            .unwrap_or(-1);
        self.ai_spawn_saved_idx.push(saved);
        if let Some(slot) = self.ai.current_slot {
            self.ai.player(slot).cur_thread_idx = idx as i32;
        }
        Some(code)
    }

    fn finish_spawned_thread(&mut self) {
        // 栈式复原父 `[+0x29c]`（S04：嵌套 StartThread 严格逆序复原）。
        let saved = self.ai_spawn_saved_idx.pop().unwrap_or(-1);
        if let Some(slot) = self.ai.current_slot {
            self.ai.player(slot).cur_thread_idx = saved;
        }
    }

    fn record_spawned_exit(&mut self, exit: crate::script_runtime::stream_vm::SpawnedThreadExit) {
        // 子线程槽号＝本层子线程（`next_spawned_thread` 已切好上下文）。
        let idx = self
            .ai
            .current_slot
            .map(|s| self.ai.player(s).cur_thread_idx)
            .filter(|i| *i >= 0)
            .map(|i| i as usize)
            .unwrap_or(0);
        self.ai_spawn_exits.push((idx, exit));
    }
}

/// 一次族 fire 的执行记录（分发站→点火→动作帧栈执行全链可观察面）。
#[derive(Debug, Clone, PartialEq)]
pub struct FireExecRecord {
    /// 所属族（0=族1 JASS 面；2/3/4 数值=Relation (l)/Behavior (l) 非 JASS 面）。
    pub family: u8,
    /// 到期节点序号。
    pub seq: u32,
    /// 到期时刻（秒域）。
    pub due: f32,
    /// 周期重臂（族1 周期位——FUN_6f036450 形状）。
    pub rearmed: bool,
    /// 订阅目标（None=裸节点〔宿主直注形状面〕——无执行）。
    pub target: Option<FireTarget>,
    /// 触发器通路的分发站结果（目标=触发器才有值）。
    pub dispatch: Option<DispatchOutcome>,
    /// 动作执行记录（进入字→退出；M④ 引擎形：返回值不收集/无条件续跑）。
    pub action_runs: Vec<(
        u32,
        Result<crate::script_runtime::stream_vm::VmExit, VmError>,
    )>,
}

/// 一次 GameTick 子步泵报告。
#[derive(Debug, Clone, PartialEq)]
pub struct TickExecReport {
    /// FUN_6f02efc0 门读数（false=[DAT_6fbb82bc+0x38]!=0 拦截——零步进）。
    pub gate_open: bool,
    /// 四族 fire 序（族序/到期序）。
    pub fires: Vec<FireExecRecord>,
}

/// GameTick 执行域（core=桥+四域状态；globals/strings=跨泵持久的 VM 会话域
/// ——Instance +0x285c 全局表/运行期串堆同位）。
pub struct TickExecDomain {
    /// 桥+四域状态（fire 期间被会话借用）。
    pub core: TickExecCore,
    globals: BTreeMap<String, VarCell>,
    strings: StringHeap,
    /// AI 线程驱动（E-0330 Q2.3 直跑部分；调用点＝[`Self::run_named_full`] 尾与
    /// [`Self::on_game_tick`] 尾）。
    pub ai_drive: crate::world_runtime::ai::drive::AiThreadDrive,
}

impl Default for TickExecDomain {
    fn default() -> Self {
        Self::new()
    }
}

impl TickExecDomain {
    pub fn new() -> Self {
        TickExecDomain {
            core: TickExecCore::new(),
            globals: BTreeMap::new(),
            strings: StringHeap::new(),
            ai_drive: crate::world_runtime::ai::drive::AiThreadDrive::new(),
        }
    }

    /// AI 线程驱动一步（宿主 run／帧泵尾调用点；宿主亦可显式再调）：为在册启动
    /// 请求装三文件单元并首跑待跑的 `"main"` 线程。AI 单元运行窗内桥读该单元的
    /// 字面量串表，返回后恢复宿主表。
    pub fn drive_ai_threads(&mut self) -> crate::world_runtime::ai::drive::DriveReport {
        let host_literals = std::mem::take(&mut self.core.literal_strings);
        let report = self.ai_drive.drive(&mut self.core);
        self.core.set_literal_strings(&host_literals);
        report
    }

    /// `0xd01bf` 线程定时事件显式入口（`CAiThread::OnTimer@0x6f8924a0`；A12 暂停门）。
    pub fn ai_thread_timer(
        &mut self,
        slot: i32,
        thread_idx: usize,
    ) -> crate::script_runtime::ai_natives::entry::ThreadTimerAction {
        let host_literals = std::mem::take(&mut self.core.literal_strings);
        let action = self.ai_drive.thread_timer(&mut self.core, slot, thread_idx);
        self.core.set_literal_strings(&host_literals);
        action
    }

    /// 世界活跃门写面（`CAiThread::OnTimer@0x6f8924a0` 首门——宿主在世界
    /// 建成后置真；世界未建时线程定时事件零执行零重排，T07）。
    pub fn set_ai_world_active(&mut self, active: bool) {
        self.core.set_ai_world_active(active);
    }

    /// 全局变量读面（〈init〉产物对账：PLAYER_COLOR_RED 等常量带；未初始化
    /// 单元照原样透出——调用方按 `initialized` 判）。
    pub fn global(&self, name: &str) -> Option<&VarCell> {
        self.globals.get(name)
    }

    /// 串 id→文本（增补V 消费面）：字面量域=编译器 symref 侧表（intern 表
    /// =字面量串表同体——增补R；[`StreamVm`] 私有 `string_text` 同形公共化，
    /// symtab 由调用方〔编译产物〕供给）；运行期域=会话串堆。引擎侧
    /// SetMapName 存 FUN_6f1fba20 解析后节点（TRIGSTR→wts 表）——解析链
    /// 归 mapload 窗，本面=产品消费侧文本解析。
    pub fn string_text(&self, symtab: &[String], id: i32) -> Option<String> {
        if id >= crate::script_runtime::stream_vm::RUNTIME_STRING_BASE {
            self.strings.get(id).map(str::to_string)
        } else {
            symtab.get(id as usize).cloned()
        }
    }

    /// 会话形态按名运行（宿主推进面——`<init>`/config/main/arming 函数；
    /// 与泵共用会话域〔全局表/串堆/桥〕——take/restore 分域保持跨泵持久）。
    pub fn run_named(
        &mut self,
        program: &CompiledProgram<'_>,
        name: &str,
    ) -> crate::script_runtime::boot::RunOutcome {
        self.run_named_full(program, name, false, BOOT_OP_LIMIT)
    }

    /// 按名运行全参形（run_init/op_limit 参数化——`config` 走 run_init=true
    /// 引擎形：〈init〉链先行各 [`BOOT_OP_LIMIT`]，E-0211 J3 FUN_6f1e99f0）。
    pub fn run_named_full(
        &mut self,
        program: &CompiledProgram<'_>,
        name: &str,
        run_init: bool,
        op_limit: u32,
    ) -> crate::script_runtime::boot::RunOutcome {
        // 桥内串 id 解析面：字面量 symtab 快照接线（E-0278m 消费——
        // 引擎 native 自读 VM 串域的产品对应面）。
        self.core.set_literal_strings(program.symbol_names);
        let mut session = VmSession {
            globals: std::mem::take(&mut self.globals),
            strings: std::mem::take(&mut self.strings),
            bridge: Some(&mut self.core),
        };
        let out = crate::script_runtime::boot::run_named_in(
            program,
            name,
            run_init,
            op_limit,
            &mut session,
        );
        let VmSession {
            globals, strings, ..
        } = session;
        self.globals = globals;
        self.strings = strings;
        // 宿主运行落档（journal——刀16）。
        let (ran, outcome) = match &out {
            crate::script_runtime::boot::RunOutcome::Ran { result, .. } => {
                (true, Some(result.clone()))
            }
            crate::script_runtime::boot::RunOutcome::FuncNotFound { .. } => (false, None),
        };
        self.core.journal_push(TriggerJournalOp::HostRun {
            name: name.to_string(),
            ran,
            outcome,
        });
        // AI 线程驱动调用点（宿主 run 返回后——native 臂内不可重入第二个 VM）。
        self.drive_ai_threads();
        out
    }

    /// GameTick 子步泵（FUN_6f34d430 桩→FUN_6f02efc0 门→四步 walker→四族
    /// 步进体→族1 fire→分发站→点火→动作环→JASS 帧栈执行）。
    ///
    /// 读数：`gate_open`=[管理器+0x38]==0；`paused`=[族+0x4c]&1（四族同读
    /// ——步进体同形）；`now`=族 +0x48 值源（秒域，GameTick 载荷同域——
    /// 写方未证=显式输入）。族1 fire→订阅目标解析（seq）；**族2/3/4=非
    /// JASS 面**（形状记账零执行）。
    pub fn on_game_tick(
        &mut self,
        program: &CompiledProgram<'_>,
        gate_open: bool,
        paused: bool,
        now: f32,
    ) -> TickExecReport {
        // 泵入口落档（门/暂停/时刻读数三参数——含门关帧）。
        self.core.journal_push(TriggerJournalOp::Tick {
            gate_open,
            paused,
            now,
        });
        if !gate_open {
            return TickExecReport {
                gate_open: false,
                fires: Vec::new(),
            };
        }
        let mut fires = Vec::new();
        for family in 0..4usize {
            let step = self.core.timer_domain.step_family(family, paused, now);
            for f in step.fired {
                // 族 fire 落档（到期序——堆平键=注册序 tiebreak，事实J）。
                self.core.journal_push(TriggerJournalOp::TimerFire {
                    family: family as u8,
                    node_seq: f.seq,
                    due: f.due,
                    rearmed: f.rearmed,
                    freed: f.freed_to_freelist,
                });
                if family == 0 {
                    // execute_family1_fire 内建 family=0（族1 JASS 面）。
                    fires.push(self.execute_family1_fire(program, &f));
                } else {
                    // 族2/3/4（Relation (l)/Behavior (l)——非 JASS 面）：形状记账。
                    fires.push(FireExecRecord {
                        family: family as u8,
                        seq: f.seq,
                        due: f.due,
                        rearmed: f.rearmed,
                        target: None,
                        dispatch: None,
                        action_runs: Vec::new(),
                    });
                }
            }
        }
        // AI 线程驱动调用点（帧泵尾；重启/排程 Pending——只推进未跑过线程的首跑）。
        self.drive_ai_threads();
        TickExecReport {
            gate_open: true,
            fires,
        }
    }

    /// 族1 fire 执行（FUN_6f0370f0→[node+0x18] vt 槽3=分发站）。
    fn execute_family1_fire(
        &mut self,
        program: &CompiledProgram<'_>,
        fire: &FireReport,
    ) -> FireExecRecord {
        let seq = fire.seq;
        let target = self.core.targets.get(&seq).copied();
        let mut record = FireExecRecord {
            family: 0,
            seq,
            due: fire.due,
            rearmed: fire.rearmed,
            target,
            dispatch: None,
            action_runs: Vec::new(),
        };
        if fire.freed_to_freelist {
            // 单发回收：目标映射随节点回收（周期位重臂保留=续订）。
            self.core.targets.remove(&seq);
        }
        match target {
            Some(FireTarget::Trigger {
                trigger,
                source_handle,
            }) => {
                // ctx 四压 {2,trig,0}/{4,源,1}/{5,源句柄,1}/{6,键−0x80200}
                // ——槽 5 读回面：fire 期间置、收口清。
                self.core.ctx_slot5 = Some(source_handle);
                let outcome = dispatch(
                    &mut self.core.host,
                    trigger,
                    KEY_TIMER_EVENT,
                    true, // 源有效性门读数：本域注册源在档（引擎内部域未建模）。
                    EvalInput::Real,
                );
                // 分发站逐门结果落档（journal——刀16）。
                self.core.journal_push(TriggerJournalOp::Dispatched {
                    trigger,
                    key: KEY_TIMER_EVENT,
                    outcome,
                });
                if let DispatchOutcome::Fired(report) = &outcome {
                    if report.eval_passed {
                        record.action_runs = self.drain_action_entries(program);
                    }
                }
                self.core.ctx_slot5 = None;
                record.dispatch = Some(outcome);
            }
            Some(FireTarget::Timer { handle }) => {
                // E-0231 事实K 执行链：族1 fire→分发站→fire→动作环——timer
                // 对象域的分发站/fire 门（timer 类布局）未转录（未决⑨）→
                // handlerFunc 直执行（K 链动作环等位）。
                // PauseTimer 到期抑制门（E-0269 补记十：paused 旗→handler
                // 不执行——引擎先于到期挂起 vs 产品到期抑制=观察面一致；
                // 周期重臂抑制沿留）。
                let paused = self
                    .core
                    .timers
                    .get(&handle)
                    .map(|t| t.paused)
                    .unwrap_or(false);
                if paused {
                    return record;
                }
                let entry = self
                    .core
                    .timers
                    .get(&handle)
                    .and_then(|t| t.handler_entry)
                    .unwrap_or(0);
                self.core.ctx_slot5 = Some(handle);
                if entry != 0 {
                    let r = self.run_entry(program, entry);
                    // handlerFunc 直执行落档（TimerStart 通路——与 fire 通路
                    // ActionRun 分边可辨）。
                    self.core.journal_push(TriggerJournalOp::TimerHandlerRun {
                        handle,
                        entry,
                        outcome: r.clone(),
                    });
                    record.action_runs.push((entry, r));
                }
                self.core.ctx_slot5 = None;
            }
            Some(FireTarget::AiThread { slot, thread }) => {
                // AI 线程定时（`ScheduleTimer@0x6f892360`→族 1 一次性
                // `0xd01bf`）：先分块推进（中间段零 fire 重排），末段才投
                // `CAiThread::OnTimer`（世界活跃门＋暂停门＋Run）。
                if !self.core.ai_world_active() {
                    // T07：世界未活跃→零执行零重排（事件被吞，计划丢弃）。
                    self.ai_drive.timers.discard(seq);
                    return record;
                }
                let fired = self.ai_drive.on_thread_timer_expiry(&mut self.core, seq, fire.due);
                if fired {
                    self.ai_drive.thread_timer(&mut self.core, slot, thread);
                }
            }
            None => {
                // 裸节点（宿主直注——tick_runtime 形状测试面）：无执行。
            }
        }
        record
    }

    /// 排空动作进入字（动作环 FUN_6f27a5e0 引擎形：链表走序、虚调槽 7 同步
    /// 执行、**返回值不收集/无条件续跑**——M④）。逐条弹取：嵌套
    /// TriggerExecute 在条内 0x15 尾即时排空（重入协议=嵌套动作环形）。
    fn drain_action_entries(
        &mut self,
        program: &CompiledProgram<'_>,
    ) -> Vec<(
        u32,
        Result<crate::script_runtime::stream_vm::VmExit, VmError>,
    )> {
        let mut runs = Vec::new();
        while let Some(entry) = self.core.host.pop_pending_action_entry() {
            let r = self.run_entry(program, entry);
            // 动作环单条执行落档（journal——刀16）。
            self.core.journal_push(TriggerJournalOp::ActionRun {
                entry,
                outcome: r.clone(),
            });
            runs.push((entry, r));
        }
        runs
    }

    /// 单条进入字执行（帧栈面：压运行边界帧+独立 op 预算=FUN_6f7f1a20 调用
    /// 局部计数同形；会话域〔全局表/串堆〕跨泵持久——take/restore 借用分域）。
    fn run_entry(
        &mut self,
        program: &CompiledProgram<'_>,
        entry: u32,
    ) -> Result<crate::script_runtime::stream_vm::VmExit, VmError> {
        self.core.set_literal_strings(program.symbol_names);
        let mut session = VmSession {
            globals: std::mem::take(&mut self.globals),
            strings: std::mem::take(&mut self.strings),
            bridge: Some(&mut self.core),
        };
        let result = {
            let mut vm = StreamVm::new(program.words, program.loaded, entry as usize)
                .with_symbols(&program.symbol_names)
                .with_session(&mut session);
            vm.run(BOOT_OP_LIMIT)
        };
        let VmSession {
            globals, strings, ..
        } = session;
        self.globals = globals;
        self.strings = strings;
        result
    }

    /// ForGroup 计划排空（E-0269 §5 消费：跳板 FUN_6f2123d0 逐成员等位
    /// ——压 ctx 槽 10→run entry→弹槽 10；恒返 1 不早退=全成员必执行；
    /// 驱动时 AGILE 活性复检=removed 旗行跳过〔引擎 FUN_6f2110e0 逐成员
    /// 复检形〕；嵌套 ForGroup=新计划入队尾，本循环自然排空）。
    pub fn drive_forgroup(&mut self, program: &CompiledProgram<'_>) -> Vec<ForgroupMemberRun> {
        let mut runs = Vec::new();
        while !self.core.forgroup_pending.is_empty() {
            let plan = self.core.forgroup_pending.remove(0);
            for member in plan.snapshot {
                let alive = self
                    .core
                    .units
                    .get(&member)
                    .map(|r| !r.removed)
                    .unwrap_or(false);
                if !alive {
                    continue;
                }
                self.core.ctx_slot10 = Some(member);
                let outcome = self.run_entry(program, plan.entry);
                self.core.ctx_slot10 = None;
                self.core.journal_push(TriggerJournalOp::ForGroupMemberRun {
                    group: plan.group,
                    entry: plan.entry,
                    member,
                    outcome: outcome.clone(),
                });
                runs.push(ForgroupMemberRun {
                    group: plan.group,
                    entry: plan.entry,
                    member,
                    outcome,
                });
            }
        }
        runs
    }

    /// ForForce 计划排空（E-0269 补记九：逐成员压 ctx 槽 11→run entry→
    /// 弹——GetEnumPlayer 字节直证读侧；E-0245「压槽 8」张力注记维持）。
    pub fn drive_forforce(&mut self, program: &CompiledProgram<'_>) -> Vec<ForgroupMemberRun> {
        let mut runs = Vec::new();
        while !self.core.forforce_pending.is_empty() {
            let plan = self.core.forforce_pending.remove(0);
            for member in plan.snapshot {
                self.core.ctx_slot11 = Some(member);
                let outcome = self.run_entry(program, plan.entry);
                self.core.ctx_slot11 = None;
                self.core.journal_push(TriggerJournalOp::ForGroupMemberRun {
                    group: plan.force,
                    entry: plan.entry,
                    member,
                    outcome: outcome.clone(),
                });
                runs.push(ForgroupMemberRun {
                    group: plan.force,
                    entry: plan.entry,
                    member,
                    outcome,
                });
            }
        }
        runs
    }

    /// 单位死亡事件发射（E-0263 消费，2026-11-17 写码窗 W2 线A——纯消费
    /// 零新 job；档=`docs/evidence/e0263.md`+`e0247.md`）。
    ///
    /// **发射面**（FUN_6f65e170 死亡发射体转录）：前提=死亡跨越已由世界域
    /// 裁定（E-0247 单一源 `death_gate`/receive_damage 管线——管线 journal
    /// 零死亡发射键=E-0240 消费注记「真实分发=trigger_events 域」；本函数
    /// 零世界模拟零跨越判定——调用方持跨越事实后显式调用）。
    ///
    /// 键序=`trigger_events::death_emission_keys(true)` 引擎序（E-0247 发射
    /// 链单一源）：0x80214（owner 玩家桶——FUN_6f242e80 键专用 wrapper）→
    /// 0x80235（单位自桶——FUN_6f65d6e0）→0x80259（widget 面——
    /// FUN_6f633650 素 CEvent→dedw notify FUN_6f25e6d0 归因转换→sub 桶）。
    /// 每键=在册门 FUN_6f0566d0 零注册短路（gate 先于 AGILE 借出）→
    /// FUN_6f245080 激发核转录（journal `DeathFireCore`）→按注册序逐触发器
    /// 走分发站 [`trigger_events::dispatch`]（journal `Dispatched`）→
    /// Fired+eval_passed 弹动作环（journal `ActionRun`——execute_family1_fire
    /// 同形）。
    ///
    /// `source_valid`=tag "dcsw" 源活性门读数（FUN_6f25bc60 vt+0x1c——显式
    /// 输入）；fire 窗口置事件源槽（GetTriggerUnit 底座）、收口清（回收）。
    pub fn emit_unit_death(
        &mut self,
        program: &CompiledProgram<'_>,
        unit: i32,
        killer: Option<i32>,
        source_valid: bool,
    ) -> DeathEmissionReport {
        self.core
            .journal_push(TriggerJournalOp::DeathEmitted { unit, killer });
        let mut keys = Vec::new();
        for key in trigger_events::death_emission_keys(true) {
            // 在册门（FUN_6f0566d0=[this+8]!=0 桶查询——零注册短路，引擎
            // gate 先于 AGILE 借出/FUN_6f245080）。
            let targets = self.core.registry.registered_for(*key);
            if targets.is_empty() {
                keys.push(DeathKeyReport {
                    key: *key,
                    bucket: death_bucket(*key),
                    gate_short_circuit: true,
                    source_valid,
                    dispatched: Vec::new(),
                    action_runs: Vec::new(),
                });
                continue;
            }
            self.core.journal_push(TriggerJournalOp::DeathFireCore {
                key: *key,
                source: unit,
                source_valid,
                bucket: death_bucket(*key),
            });
            // fire 核窗口：事件源槽=CScriptEvent{+0x10}（FUN_6f2651d0
            // (source,1) 源句柄注册面——GetTriggerUnit 读回；ctx 压槽3=
            // 分发宿主对象=形状登记不落地）。
            self.core.ctx_event_source = Some(unit);
            self.core.ctx_event_key = Some(*key);
            let mut dispatched = Vec::new();
            let mut action_runs = Vec::new();
            for trigger in targets {
                let outcome = trigger_events::dispatch(
                    &mut self.core.host,
                    trigger,
                    *key,
                    source_valid,
                    EvalInput::Real,
                );
                self.core.journal_push(TriggerJournalOp::Dispatched {
                    trigger,
                    key: *key,
                    outcome: outcome.clone(),
                });
                if let DispatchOutcome::Fired(report) = &outcome {
                    if report.eval_passed {
                        action_runs.extend(self.drain_action_entries(program));
                    }
                }
                dispatched.push((trigger, outcome));
            }
            // 回收位（FUN_6f2662e0 对应面——窗口收口清）。
            self.core.ctx_event_source = None;
            self.core.ctx_event_key = None;
            keys.push(DeathKeyReport {
                key: *key,
                bucket: death_bucket(*key),
                gate_short_circuit: false,
                source_valid,
                dispatched,
                action_runs,
            });
        }
        DeathEmissionReport { unit, killer, keys }
    }

    /// 区域事件发射（E-0267 消费：enter/leave 火面——检测链
    /// `world_runtime::region_detect` 产出经 region 绑定门/filter 门入
    /// 分发站；镜像 [`TickExecDomain::emit_unit_death`] 单键版）。
    ///
    /// 序：journal `RegionEmitted`→键=`kind.script_key()`→region 绑定门
    /// （`registered_for_region`——他 region 行拒）→filter 门（带 filter 行
    /// 过 `filter_eval(handle)`——评价面=调用方供给，filterfunc VM 调用
    /// 接线=下一刀）→零目标短路→`RegionFireCore`+ctx 事件源槽（进/出
    /// 单位=GetTriggerUnit 族底座）→`trigger_events::dispatch` 逐触发器→
    /// Fired+eval_passed 弹动作→窗口收口清。
    pub fn emit_region_event(
        &mut self,
        program: &CompiledProgram<'_>,
        kind: crate::world_runtime::region_detect::RegionEventKind,
        region: i32,
        unit: i32,
        filter_eval: &dyn Fn(i32) -> bool,
        source_valid: bool,
    ) -> RegionEmissionReport {
        let key = kind.script_key();
        self.core
            .journal_push(TriggerJournalOp::RegionEmitted { key, region, unit });
        let bound = self.core.registry.registered_for_region(key, region);
        let region_gate_rejected = self
            .core
            .registry
            .registered_for(key)
            .len()
            .saturating_sub(bound.len());
        let after_filter: Vec<i32> = bound
            .iter()
            .filter(|r| match r.filter {
                None => true,
                Some(fh) => fh == 0 || filter_eval(fh),
            })
            .map(|r| r.trigger)
            .collect();
        let filter_gate_rejected = bound.len() - after_filter.len();
        if after_filter.is_empty() {
            return RegionEmissionReport {
                key,
                region,
                unit,
                report: RegionKeyReport {
                    key,
                    gate_short_circuit: true,
                    region_gate_rejected,
                    filter_gate_rejected,
                    dispatched: Vec::new(),
                    action_runs: Vec::new(),
                },
            };
        }
        self.core.journal_push(TriggerJournalOp::RegionFireCore {
            key,
            source: unit,
            region,
            filter_pass: if filter_gate_rejected > 0 {
                Some(false)
            } else {
                bound.iter().any(|r| r.filter.is_some()).then_some(true)
            },
        });
        self.core.ctx_event_source = Some(unit);
        let mut dispatched = Vec::new();
        let mut action_runs = Vec::new();
        for trigger in after_filter {
            let outcome = trigger_events::dispatch(
                &mut self.core.host,
                trigger,
                key,
                source_valid,
                EvalInput::Real,
            );
            self.core.journal_push(TriggerJournalOp::Dispatched {
                trigger,
                key,
                outcome: outcome.clone(),
            });
            if let DispatchOutcome::Fired(report) = &outcome {
                if report.eval_passed {
                    action_runs.extend(self.drain_action_entries(program));
                }
            }
            dispatched.push((trigger, outcome));
        }
        self.core.ctx_event_source = None;
        RegionEmissionReport {
            key,
            region,
            unit,
            report: RegionKeyReport {
                key,
                gate_short_circuit: false,
                region_gate_rejected,
                filter_gate_rejected,
                dispatched,
                action_runs,
            },
        }
    }
}

/// 死亡链分发宿主桶（E-0263 §5 asm 钉三桶——**勘正 E-0247「全域带」读法：
/// 玩家单位带实=owner 玩家对象桶分发**；单位线=单位自桶；widget 面=dedw
/// sub 桶）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeathBucket {
    /// 0x80214——FUN_6f668890（GetOwningPlayer 核）返回值直入 ECX→
    /// FUN_6f242e80（键专用 wrapper，唯一 caller=FUN_6f65e170）。
    OwnerPlayer,
    /// 0x80235——FUN_6f65d6e0 单位自桶（45 callers 连片发射原语）。
    UnitSelf,
    /// 0x80259——FUN_6f633650 素 CEvent{0xd01a0}→dedw notify FUN_6f25e6d0
    /// 归因→CScriptEvent{0x80259}→sub 桶（FUN_6f0562e0 CObserver 槽4 纯
    /// 转发→FUN_6f056340 桶走查——E-0263 §5 体级补链）。
    WidgetDedwSub,
}

/// 激发键→分发宿主桶（E-0263 §5 asm 钉）。
fn death_bucket(key: u32) -> DeathBucket {
    match key {
        trigger_events::KEY_PLAYER_UNIT_DEATH => DeathBucket::OwnerPlayer,
        trigger_events::KEY_UNIT_DEATH => DeathBucket::UnitSelf,
        _ => DeathBucket::WidgetDedwSub,
    }
}

/// 死亡链单键报告（激发核→分发站→动作环逐门结果）。
#[derive(Debug, Clone, PartialEq)]
pub struct DeathKeyReport {
    /// 激发键。
    pub key: u32,
    /// 分发宿主桶。
    pub bucket: DeathBucket,
    /// 在册门短路（FUN_6f0566d0 零注册——gate 先于 AGILE 借出/FUN_6f245080）。
    pub gate_short_circuit: bool,
    /// 源活性门读数（"dcsw"——显式输入回显）。
    pub source_valid: bool,
    /// 分发站逐触发器结果（注册序）。
    pub dispatched: Vec<(i32, DispatchOutcome)>,
    /// 动作执行（Fired+eval_passed 弹取——进入字→退出）。
    pub action_runs: Vec<(
        u32,
        Result<crate::script_runtime::stream_vm::VmExit, VmError>,
    )>,
}

/// 死亡事件发射报告（FUN_6f65e170 三键序逐键——键序=
/// [`trigger_events::death_emission_keys`] 引擎序）。
#[derive(Debug, Clone, PartialEq)]
pub struct DeathEmissionReport {
    /// 垂死单位句柄。
    pub unit: i32,
    /// 击杀源（显式输入回显）。
    pub killer: Option<i32>,
    /// 逐键报告（0x80214→0x80235→0x80259）。
    pub keys: Vec<DeathKeyReport>,
}

/// 区域链单键报告（E-0267 消费：region 绑定门/filter 门→分发站→动作环）。
#[derive(Debug, Clone, PartialEq)]
pub struct RegionKeyReport {
    /// 激发键（0x80205/0x80206）。
    pub key: u32,
    /// 在册门短路（键零注册或 region 绑定门全拒）。
    pub gate_short_circuit: bool,
    /// region 绑定门外计数（他 region 注册行——[reg+0x34] 不匹配）。
    pub region_gate_rejected: usize,
    /// filter 门拒计数（带 filter 且评价 false 的注册行——[reg+0x38]）。
    pub filter_gate_rejected: usize,
    /// 分发站逐触发器结果（注册序）。
    pub dispatched: Vec<(i32, DispatchOutcome)>,
    /// 动作执行（Fired+eval_passed 弹取——进入字→退出）。
    pub action_runs: Vec<(
        u32,
        Result<crate::script_runtime::stream_vm::VmExit, VmError>,
    )>,
}

/// 区域事件发射报告（E-0267 消费：单键〔enter/leave〕发射）。
#[derive(Debug, Clone, PartialEq)]
pub struct RegionEmissionReport {
    /// 事件键。
    pub key: u32,
    /// region 句柄。
    pub region: i32,
    /// 进/出单位句柄。
    pub unit: i32,
    /// 单键报告。
    pub report: RegionKeyReport,
}

// ===== 回放面（刀16：输入带→journal 确定性断言） =====

/// 回放输入带步骤（确定性驱动面）：宿主推进（按名运行）+泵推进（门/暂停/
/// 时刻读数）+产品侧显式输入三类——时间戳与读数全显式=不自驱红线沿守。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ReplayStep<'a> {
    /// 宿主侧按名运行（〈init〉/config/main/arming 函数——`run_named` 面，
    /// journal 落 [`TriggerJournalOp::HostRun`]）。
    Call { name: &'a str },
    /// GameTick 泵（`on_game_tick` 三读数——journal 落
    /// [`TriggerJournalOp::Tick`]）。
    Tick {
        gate_open: bool,
        paused: bool,
        now: f32,
    },
    /// 产品侧显式输入（P③/P④ 边界：+0x64 门 kind/+0x48 折算 kind 的引擎
    /// 写方未证——宿主/测试显式供给不推导；非引擎事件=不落 journal）。
    SetEvalKinds {
        trigger: i32,
        gate_kind_064: u8,
        eval_kind_048: u8,
    },
}

/// 回放：全新 [`TickExecDomain`] 顺序消费输入带，返回执行域（调用方经
/// [`TickExecCore::trigger_journal`] 取全量 journal 对账）。
///
/// **回放契约**：同程序+同带 ⇒ 同 journal（逐行相等）+同域状态——域内
/// 无墙钟/无随机/无隐式输入（时间戳/门/暂停/时刻/双 kind=带内显式值），
/// 回放测试以此断言（与 tick_runtime「会话状态确实变化」同审计口径的
/// 执行域版）。带内非法位形（门关帧/暂停帧/结构化拒）照实落档不中止。
pub fn replay(program: &CompiledProgram<'_>, tape: &[ReplayStep<'_>]) -> TickExecDomain {
    let mut domain = TickExecDomain::new();
    for step in tape {
        match *step {
            ReplayStep::Call { name } => {
                domain.run_named(program, name);
            }
            ReplayStep::Tick {
                gate_open,
                paused,
                now,
            } => {
                domain.on_game_tick(program, gate_open, paused, now);
            }
            ReplayStep::SetEvalKinds {
                trigger,
                gate_kind_064,
                eval_kind_048,
            } => domain
                .core
                .host
                .set_eval_kinds(trigger, gate_kind_064, eval_kind_048),
        }
    }
    domain
}

// ===== 物品事件发射（E-0309 契约 I3 消费；2026-12-02 I2-W 写码窗） =====

/// 物品事件两键的分发宿主桶（E-0263 §5 asm 钉：玩家单位带＝owner 玩家对象桶
/// 〔物品键 wrapper thiscall ECX＝owner〕；单位线＝单位自桶 `FUN_6f65d6e0`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemBucket {
    /// 玩家键 `0x80230..232`（`EVENT_PLAYER_UNIT_{DROP,PICKUP,USE}_ITEM`）。
    OwnerPlayer,
    /// 单位键 `0x80255..257`（`EVENT_UNIT_{DROP,PICKUP,USE}_ITEM`）。
    UnitSelf,
}

/// 物品事件单键报告（激发核→分发站→动作环逐门结果）。
#[derive(Debug, Clone, PartialEq)]
pub struct ItemKeyReport {
    /// 激发键。
    pub key: u32,
    /// 分发宿主桶。
    pub bucket: ItemBucket,
    /// 在册门短路（`FUN_6f0566d0` 零注册——gate 先于 AGILE 借出/fire 核）。
    pub gate_short_circuit: bool,
    /// 源活性门读数（"dcsw"——显式输入回显）。
    pub source_valid: bool,
    /// 分发站逐触发器结果（注册序）。
    pub dispatched: Vec<(i32, DispatchOutcome)>,
    /// 动作执行（Fired+eval_passed 弹取——进入字→退出）。
    pub action_runs: Vec<(
        u32,
        Result<crate::script_runtime::stream_vm::VmExit, VmError>,
    )>,
}

/// 物品事件发射报告（两键序＝玩家键→单位键，[`crate::world_runtime::item::ItemEventKind::emission_keys`]）。
#[derive(Debug, Clone, PartialEq)]
pub struct ItemEmissionReport {
    pub kind: crate::world_runtime::item::ItemEventKind,
    /// 持有单位句柄。
    pub unit: i32,
    /// 被操作物品句柄。
    pub item: i32,
    /// 逐键报告。
    pub keys: Vec<ItemKeyReport>,
}

impl TickExecCore {
    /// fire 窗口当前事件键读面（`GetManipulatedItem` 跳表分路用；与
    /// [`TickExecCore::ctx_event_key`] 同窗同置同清）。
    pub(crate) fn event_ctx_key(&self) -> Option<u32> {
        self.ctx_event_key
    }
}

impl TickExecDomain {
    /// 物品事件发射（E-0309 I3：`Unit_Emit{Drop,Pickup,UseItem}`——玩家键 wrapper
    /// ＋单位自桶原语；两键序＝[`crate::world_runtime::item::ItemEventKind::emission_keys`]）。
    ///
    /// 每键：journal `ItemFireCore`→在册门（`registered_for` 空＝短路，引擎 gate
    /// `FUN_6f0566d0` 先于借出）→fire 窗口置事件源槽（单位——wrapper
    /// `FUN_6f24d3c0(unit)` 填充）、事件键、被操作物品槽（`GetManipulatedItem`
    /// 读回面）→`trigger_events::dispatch` 逐触发器→Fired+eval_passed 弹动作→窗口
    /// 收口清。镜像 [`TickExecDomain::emit_unit_death`]。两键均按注册表全量分发
    /// （owner 玩家桶／单位自桶的过滤面未建模——与死亡发射同口径）。
    pub fn emit_item_event(
        &mut self,
        program: &CompiledProgram<'_>,
        kind: crate::world_runtime::item::ItemEventKind,
        unit: i32,
        item: i32,
        source_valid: bool,
    ) -> ItemEmissionReport {
        self.core
            .journal_push(TriggerJournalOp::ItemEmitted { kind, unit, item });
        let mut keys = Vec::new();
        for key in kind.emission_keys() {
            let bucket = if key == kind.player_key() {
                ItemBucket::OwnerPlayer
            } else {
                ItemBucket::UnitSelf
            };
            let targets = self.core.registry.registered_for(key);
            if targets.is_empty() {
                keys.push(ItemKeyReport {
                    key,
                    bucket,
                    gate_short_circuit: true,
                    source_valid,
                    dispatched: Vec::new(),
                    action_runs: Vec::new(),
                });
                continue;
            }
            self.core.journal_push(TriggerJournalOp::ItemFireCore {
                key,
                unit,
                item,
                source_valid,
                bucket,
            });
            self.core.ctx_event_source = Some(unit);
            self.core.ctx_event_key = Some(key);
            self.core.ctx_event_item = Some(item);
            let mut dispatched = Vec::new();
            let mut action_runs = Vec::new();
            for trigger in targets {
                let outcome = trigger_events::dispatch(
                    &mut self.core.host,
                    trigger,
                    key,
                    source_valid,
                    EvalInput::Real,
                );
                self.core.journal_push(TriggerJournalOp::Dispatched {
                    trigger,
                    key,
                    outcome: outcome.clone(),
                });
                if let DispatchOutcome::Fired(report) = &outcome {
                    if report.eval_passed {
                        action_runs.extend(self.drain_action_entries(program));
                    }
                }
                dispatched.push((trigger, outcome));
            }
            self.core.ctx_event_source = None;
            self.core.ctx_event_key = None;
            self.core.ctx_event_item = None;
            keys.push(ItemKeyReport {
                key,
                bucket,
                gate_short_circuit: false,
                source_valid,
                dispatched,
                action_runs,
            });
        }
        self.core
            .item_event_log
            .push(crate::world_runtime::item::inventory::ItemEventRecord {
                kind,
                unit,
                item,
                keys: kind.emission_keys(),
            });
        ItemEmissionReport {
            kind,
            unit,
            item,
            keys,
        }
    }
}
