//! 世界入口链——「主菜单 → 地图装载 → 世界初始化 → GameTick」工程接缝的
//! 最小纵向组合（E-0231 刀5，纯消费零新取证；装配班接线请求②「宿主侧并行
//! 持有」形态——不修改 [`crate::game_session`] 本体）。
//!
//! # 当前状态链（本链的可审计投影=[`WorldEntryChain::chain_phase`]）
//!
//! ```text
//! Boot(Glue) ─▶ Loading ─▶ WaitWorld ─▶ WorldInitialized ─▶ Playing ⇄ Paused
//!   菜单/装载 = game_session::LoadSession   │                │          │
//!                                        begin_world      F3 开跑站    暂停站/turn 尾
//!                                        （接缝①）      （接缝②）    /恢复站（E-0231 事实F）
//!                                                                  │
//! Playing/Live/WaitWorld ──ExitToMenu──▶ Ending ─▶ ScoreScreen ─▶ BackToGlue（=Exited）
//! ```
//!
//! - 接缝①（装载→世界初始化）=[`WorldEntryChain::begin_world`]：前置=会话对局
//!   相位+未退出（E-0231 五问题①交接边：装载核→键 0x4009007e 派发→启动体
//!   FUN_6f2848d0→FUN_6f1c5bb0）；体= [`crate::world_runtime::WorldRuntime::
//! world_start`] 单一源（FUN_6f1c5bb0 十三段，事实A）。
//! - 接缝②（初始化→走时门开）=[`WorldEntryChain::net_join`]/
//!   [`net_event_state3`](WorldEntryChain::net_event_state3)/
//!   [`WorldEntryChain::net_event_playing`]：F3 三站显式事件输入（站体单一源=
//!   [`crate::session_runtime`] 槽位选址）。**触发源已闭合**（E-0231 沿留闭环：
//!   记录流 0x1c GameReady 类键 0x4009007f·回调类名=CNetEventGameReady）——显式注入不自治，与 live_state 观测门同纪律；
//!   与 world_start 的先后序静态未闭（world_runtime 档头口径），本链**不强制
//!   world_start 先行**。
//! - 接缝③（GameTick 推进）=[`WorldEntryChain::frame`]：显式时间戳输入（原版
//!   驱动=事实C 回调链 FUN_6f14cd40，体级未证=未决②），经
//!   [`crate::world_runtime::WorldRuntime::drive_tick`] 别名桥单一源推进
//!   GameTick/IdleTick（25ms turn/5ms 子步，事实D）。
//! - 输入接缝=[`WorldEntryChain::feed_input`]：经 [`crate::game_input::
//! InputCommandBus`] 单一链进三队列（会话命令面 submit / 出站缓冲镜像 /
//! 镜头暂存）。
//! - 命令队列环回接缝（刀6）=[`WorldEntryChain::flush_outbox`]→
//!   [`WorldEntryChain::frame`]：出站缓冲→记录链（E-0219 定谳①② 批文法，
//!   [`crate::netcmd::CommandRecordChain`]）→时钟泵补给钩**直供槽 0 信用**
//!   （E-0231 事实H 闭环：信用=泵消费字节数，写入站 `FUN_6f310c80
//!   [slot×0x304+0x284]`）→命令泵按 **E-0210 门面**（实时门/强弃带/发送者
//!   域——载荷字段与失败门语义单一源=netcmd，本链零复制零放宽）。
//! - 观察者→站接缝（刀9，事实L **解禁**）：泵 fire 0x01/0x02→观察者成员
//!   （[`crate::netcmd`] 泵真观察者对=FUN_6f30ada0 产品面同步 fire）→
//!   [`crate::cmd_observer`] 分发体 FUN_6f354240 逐分支决策→**站体路由**
//!   （SessionRuntime slot 0；仅发送者≠0xff 分支——0xff=UI 本地暂停只写
//!   CGameUI 域不进状态机，引擎分支转录）。施加点=帧尾（引擎=泵步内同步；
//!   借用约束的一帧内偏移注记——站写落 world.session，下一帧 drive 入口
//!   对齐生效）。观战判定/门读数经 WorldTickHost 显式供给（体未开=沿留 8）。
//! - 脚本执行车道接缝（tick_exec 接线泵刀，E-0231 事实G/J/K+E-0211 增补
//!   P/Q 消费）：[`WorldEntryChain::install_script_lane`]（编译产物所有权件+
//!   [`crate::script_runtime::tick_exec::TickExecDomain`] 执行域）→
//!   [`WorldEntryChain::script_boot_config`]/[`WorldEntryChain::script_run_main`]
//!   （宿主推进面——引擎在装载核/世界启动期内自跑，E-0211 J3；产品=显式
//!   动作，自动序接线沿留）→ `frame` 内 GameTick 子步经
//!   [`crate::tick_runtime::WorldTickHost::script_game_tick`] 车道钩真实驱动
//!   （门→四步→族1 fire→分发站→点火→动作环→JASS 帧栈；**单一定时器管理器
//!   域**——车道在场时 tick_runtime 形状域不双步）。读数（gate/paused/now）
//!   经既有 WorldTickHost 钩显式供给（写方未证=E-0231 未决⑧；E-0342 增补
//!   E1/E2 校正：原版 `+0x48`=ctor 周期阈值、`+0x40`=caller delta 累加器，
//!   0/0.1/299.0 皆只读常量，无全局钟写方）。
//! - 运动链装配期挂接接缝（2026-11-26 对局线整合窗，E-0250 消费注记四
//!   「登记给整合窗」消费；2026-11-30 增补五 C11／C13）：脚本单位落世界的
//!   同一站（[`WorldEntryChain::script_run_named`] 尾／帧内脚本 tick 钩／帧首
//!   兜底）经 [`crate::world_runtime::motion_wire::reconcile`] 对账进运动链——
//!   位置＝放置事实过地图域钳制、速度＝对象库 `umvs`（库侧输入供给站
//!   [`WorldEntryChain::assemble_prelude`]／
//!   [`WorldEntryChain::install_unit_object_db`]）；订单掩码＝工程承载（引擎
//!   创建时为门关）、死亡旗 bit8 初值＝引擎值；地图域矩形
//!   `[Agile+0x6c..+0x78]` 随同对账式供给（来源＝会话地形：宽高＋w3e 头部
//!   原点→地形点表首／末记录角坐标 `T(n)=128·(n−256)`；地形缺席＝未供给）。
//!   入口不调 `attach_unit`／`set_motion_cells`；审计=
//!   [`WorldEntryChain::motion_wire_audit`]。弹道步进链的步进核适用范围＝弹道／
//!   驱动体的运动步进（[`crate::world_runtime::motion_chain`] 模块头）。
//! - **单位行走链接缝**（2026-12-01 对局线写码窗，E-0250 增补六落码契约
//!   C18..C22）：同一批对账站把活性单位并行挂进单位行走链
//!   （[`crate::world_runtime::motion_walk::UnitWalkRuntime`]；挂接位＝同一
//!   钳制后放置位、速度＝同一 `umvs`），钳制后坐标写回单位记录（放置链第⑤
//!   步）；帧内 `motion_due_batch` 钩随同推进行走链时钟与簇步进（对账式，不
//!   新增阶段）。位置读穿（C20）：**接过行走订单的单位**由
//!   [`WorldEntryChain::unit_position`] 经行走链 provider 现位作答；脚本读侧
//!   （GetUnitX/Y/Loc、范围枚举、`world_state::script_units_face`）经
//!   `TickExecCore::unit_position` 对同一批单位读行走链 provider 现位，未接单
//!   单位回退放置事实（读数逐位不变）。审计行三数（世界里可移动／运动链里
//!   可移动／行走链里可移动）。**入口
//!   的 0x11 点单流仍由弹道步进链承载**（见 [`crate::world_runtime::motion_wire`]
//!   模块头边界 5）。
//! - HUD 快照接缝（刀6）=[`WorldEntryChain::hud_face`]：会话域
//!   [`GameSession::hud_snapshot`]（E-0209/E-0177/E-0193 的消费侧=game_hud
//!   既有动态层）+ 世界域 tick 面（GAME_STATE/[env+0x1c70] 游戏毫秒/CGameUI
//!   闲置累加器——E-0231 事实G）两域字段**并列透出**，不互相改写（Live
//!   纪律的同族口径：会话 paused 镜像≠世界 GAME_STATE）。
//! - 前置快照接缝=[`WorldEntryChain::assemble_prelude`]：世界初始化前的静态
//!   审计面（[`crate::world_prelude`]——地图快照+实体快照〔doo 放置记录→
//!   静态实例，**非可操作单位**〕+镜头初值/地图尺寸来源+输入链在档盘点）；
//!   库侧输入（对象库/族带）由调用方供给，快照不推进任何域。
//!
//! # 边界（勿越）
//!
//! 1. **两域分立（Live 纪律）**：glue 相位机（GameSession）与世界相位投影
//!    （WorldRuntime）互不映射——世界态 `Playing` 永不推导 `Phase::Live`；
//!    Live 只经 [`crate::live_state`] 两路门进入：外部观测注入（原纪律不变）
//!    或**记录流开战链**（0x1b GameStart 记录→世界启动成功+UI 已建+
//!    `[env+0x610]` latch——引擎内真实输入，e0231n 取证班廿一）。
//!    [`WorldEntryChain::chain_phase`] 是两域的**派生只读投影**，不回写任一域。
//! 2. **不宣称可玩**：[`WorldEntryChain::playability`] 审计恒列缺口（世界模拟
//!    本体=Pending〔未决①〕、单位移动/寻路/战斗伤害/AI=Unsupported 不实现）；
//!    实体快照（[`crate::world_entities`] 放置面）=静态审计对象，永不入 tick。
//! 3. 时间戳/开跑事件/速度分子分母/命令缓冲信用全部显式输入，本链不自驱、
//!    无墙钟（缺口清单=[`MISSING_INPUTS`]）。
//! 4. 不触 render/menu_preview/FDF/runtime_host/game_session 本体；HUD 消费面
//!    经既有 [`GameSession::hud_snapshot`] 只读投影（[`WorldEntryChain::
//! hud_snapshot`] 透传）。
//! 5. 出站→记录链环回（[`WorldEntryChain::flush_outbox`]）=**宿主显式装配面**
//!    （U3 原样保留）：引擎侧供给三路（事实H——回放/文件流、NetGameLoadSource、
//!    活网消息带），单机直连环回未证。批头键→发送者字节映射（FUN_6f30c590
//!    机制未证=e0219 u3）由调用方随 flush 供给；未映射键=SENDER_UNSET(0xff)
//!    →泵 fire 尾门拒（E-0210 语义，非本链发明）。
//! 6. 三事件下游消费者随 `frame` 接线（事实G）：idle 累加器域=Closed（门读数
//!    经 WorldTickHost 显式供给）；定时器管理器域=收窄 Pending（族对业务
//!    不实现）。handler 注册/注销面（FUN_6f3551a0 站）=
//!    [`WorldEntryChain::register_tick_handlers`]/[`WorldEntryChain::unregister_tick_handlers`]
//!    链级显式动作（原版站内极性已 asm 定谳：注册仅 `0x4009007f` 一次性回调
//!    `FUN_6f284b10/6f284c60`，注销在 `FUN_6f1c1f20`/`FUN_6f1c2a10`；产品未承载
//!    该通道与两提交映射，不自动接线，见 `world_entry/script.rs`）。
//! 7. **别名桥持久源纪律（刀8 收口）**：`world`（WorldRuntime）持有帧间
//!    持久副本（时钟域+slot 0 记录），`ticks` 的 clock/record 是 `drive_tick`
//!    帧内草稿（入口 world→ticks 对齐、出口整体回写）。链级写面（暂停旗标
//!    翻转 FUN_6f30eb20/速度档/handler 生命周期/脚本挂点/journal 清理）一律
//!    经链级方法收口——持久源单一，草稿不外露可变访问（`ticks()` 只读）。

use std::collections::BTreeMap;
use std::num::NonZeroUsize;

use crate::entity_store::DooFamilyBands;
use crate::game_input::source::SourcedInput;
use crate::game_input::{CommandRecord, InputCommandBus};
use crate::game_session::{GameSession, HudSnapshot};
use crate::glue::ingame::Phase;
use crate::jass::stream::{
    load_stream, LoadedStream, StreamLoadError, CONFIG_FUNC_NAME, MAIN_FUNC_NAME,
};
use crate::netcmd::{
    ChainDispatchEnv, ChainEventOutcome, ChainRecord, ChainStation, CommandPump,
    CommandRecordChain, GateEnv, SendGateReadings, EVENT_KEY_START,
};
use crate::netsession::{SessionHost, DESCRIPTOR_DWORDS};
use crate::objdb::UnitObjDb;
use crate::script_runtime::boot::{CompiledProgram, RunOutcome, BOOT_OP_LIMIT};
use crate::script_runtime::tick_exec::{FireTarget, TickExecDomain, TickExecReport};
use crate::session_runtime::SlotAccessError;
use crate::tick_runtime::{DriveReport, ScriptTickSummary, TickRuntime, WorldTickHost};
use crate::world_events::{self, ConsumerEntry, ConsumerStatus};
use crate::world_prelude::WorldPrelude;
use crate::world_runtime::ai::drive::{AiCompiledUnit, AiScriptUnitSource, AiUnitFailure};
use crate::world_runtime::{WorldPhase, WorldRuntime};
use crate::worldstart::{WorldStartFailure, WorldStartHost};

/// 接缝缺口清单（引擎侧输入/写方面未闭合项；审计面=[`WorldEntryChain::playability`]）。
pub const MISSING_INPUTS: &[&str] = &[
    "帧驱动时间戳：原版=事实C thunk 链 FUN_6f14cd40 值（体级未证，E-0231 未决②）——frame(ts_ms) 显式输入",
    "速度分子/分母 [env+0x22b4]/[0x22b8]：写方三站已定谳（事实I）但装载期初始化面未接——链构造按 CNetData ctor 施加 1/1 初值（事实I①）",
    "开跑站 FUN_6f310900：记录流 0x1c GameReady 来自 NetClient 全员装载检查（E-0342 D/F、E-0344 事实4）；local_ready 已消费本机报告与回执门，正式入口仍缺参与链、CLoading 回调、LOOP 收发和前置 STATE_3 记录源",
    "命令缓冲信用：记录链到达节奏=引擎外域（事实H 闭环；供给=WorldTickHost::command_chain_step）",
    "Phase::Live：外部观测注入纪律（live_state；E-0206 断点+E-0104 判据证伪）——本链不经世界态映射；记录流路=0x1b GameStart+启动成功+UI 已建+[0x610] latch 门",
    "世界模拟本体（E-0231 未决①）：GameTick 消费方未开——无单位/规则行为",
    "观察者读数：分发体门（FUN_6f30df40/6f30e060/6f249330——ae 定谳语义）+Save 臂读数（FUN_6f30e090 可存档门等五钩）=引擎外域显式供给；fire→站/Save 臂链均已解禁接线（事实L+e0231ad），发送者 0xff=UI 本地支不调站；0x80303 GameEvent 消费方未建模",
    "定时器域读数与注册面：四族结构/最小堆/fire 形状已建模（事实J 刀11）——[timer+0x4c] 暂停位与产品形状 src_048=WorldTickHost 读数、节点注册面（TimerCreate 带）未开=模型输入；原版 [timer+0x48] 为 ctor 周期阈值、[timer+0x40] 为 caller delta 累加器（E-0342 增补 E1/E2：0/0.1/299.0 皆只读常量，无全局钟）；族2/3/4 业务身份未开零行为",
    "JASS tick 执行：链级已接线（ScriptLane 执行域车道——GameTick→门→四步→族1 fire→分发站→点火→动作环→帧栈真实执行，E-0231 事实G/J/K+E-0211 增补P/Q 消费；无独立执行站=事实K 定谳承载）；条件评估受 E-0211 P②/P③ 约束（boolexpr 子树求值体/kind↔ctor 映射未闭——触发器带条件在档时结构化停，双 kind 字段=显式输入）；native 覆盖面=触发器域+Timer 五体+GetHandleId 恒等，其余一律 Unsupported{fn_va} 禁静默；TimerGetElapsed 读数=FUN_6f2148d0 核（E-0231 增补（JGAP-EV）Q3：运行支 soft_sub(timeout,soft_sub(due,now))、负值保留）；车道读数 now/gate/paused=WorldTickHost 显式供给（原版 +0x48=周期阈值/+0x40=累加器、0/0.1/299.0 常量，E-0342 增补 E1/E2）",
];

/// 入口链相位（两域派生只读投影；见模块头状态链图）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChainPhase {
    /// 会话装载前段（Glue/Loading——接缝未到达）。
    Loading,
    /// 会话在局、世界编排未过终门（FUN_6f1c5bb0 local_888）。
    WaitWorld,
    /// 世界编排终门已过、走时门（GAME_STATE≥PLAYING）未开。
    WorldInitialized,
    /// 走时门开（含 PAUSING——turn 边界前时钟照走，E-0231 事实F）。
    Playing,
    /// PAUSED（时钟泵 turn 边界推进至此；恢复站回 PLAYING）。
    Paused,
    /// 会话已退出（Ending/ScoreScreen/BackToGlue——离场链三段，E-0177）。
    Exited,
}

/// 接缝①（begin_world）结构化拒绝。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryStartError {
    /// 会话未入对局（Glue/Loading——装载完成是 world_start 的前置交接边）。
    NotInGame,
    /// 退出链已完成（对局已终结；runtime_host 宿主级镜像先例）。
    SessionExited,
    /// 世界编排短路（E-0231 事实A 六短路点透传；已执行段状态写保留）。
    Failed(WorldStartFailure),
}

/// Live 注入记录（观测门通过后的链级审计；不含任何世界推进声明）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveChainRecord {
    /// 会话 Live 登记（来源/时戳/状态 tag）。
    pub live: crate::live_state::LiveEntryRecord,
    /// 本次注入的完整观测（四判据字段+来源，审计可回溯）。
    pub observation: crate::live_state::LiveObservation,
    /// 注入前 glue 相位（门通过恒 WaitWorld）。
    pub session_phase_before: Phase,
    /// 注入时世界相位投影（审计快照；不参与门判定）。
    pub world_phase_at_entry: WorldPhase,
}

/// 四字节诊断记录和 0x15 的 join 参数接缝。完整 0x10 从载荷取值。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChainJoin {
    /// 加入描述符 0x2e dword（记录 +0x13c 域）。
    pub descriptor: [u32; DESCRIPTOR_DWORDS],
    /// 网槽字节入参 a（FUN_6f306e60 第一参）。
    pub net_a: u8,
    /// 网槽字节入参 b（FUN_6f306e60 第二参）。
    pub net_b: u32,
}

/// 记录流站路由结果（帧尾审计行；每条分发事件一行）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChainRouteOutcome {
    /// 加入站（full=0x10/!full=0x15）。
    Join { full: bool, accepted: bool },
    /// join 参数接缝缺席（站体未调，状态零变更）。
    JoinParamsMissing,
    /// 状态 3 站；`world_start_queued`=类键 0x4009007e 世界启动请求入队。
    State3 {
        accepted: bool,
        world_start_queued: bool,
    },
    /// 开跑站（→PLAYING）。
    Playing { accepted: bool },
    /// 站体未建模（结构化 Unsupported）。
    Unsupported,
    /// 载荷截断或 typed 字段越限（解析失败站形，不回调）。
    ParseError { len: usize },
    /// 槽位不在表内（站体选址失败）。
    SlotError,
}

/// 一条站路由审计（`frame/class/kind`+前后 GAME_STATE）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChainRoute {
    pub frame: u8,
    pub class: Option<&'static str>,
    pub kind: Option<u32>,
    /// 事件 +0x10 泵槽（审计读数；**站体槽恒 0**——走查体回调实参
    /// `cb(event, 0)` 第二参为字面 0，e0231n raw）。
    pub slot: u8,
    pub outcome: ChainRouteOutcome,
    pub state_before: i32,
    pub state_after: i32,
}

/// 记录流世界启动/链级 Live 的链记录（审计）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChainLiveChainRecord {
    /// 会话 Live 登记（来源=记录流开战链）。
    pub live: crate::live_state::LiveEntryRecord,
    /// 链级 Live 门读数。
    pub observation: crate::live_state::ChainObservation,
    /// 注入前 glue 相位。
    pub session_phase_before: Phase,
    /// 世界相位投影（审计）。
    pub world_phase_at_entry: WorldPhase,
    /// 世界启动编排是否过终门（begin_world 成功）。
    pub world_initialized: bool,
}

/// 记录流世界启动/链级 Live 结构化拒因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChainStartError {
    /// 世界启动编排拒绝（入口链前置/十三段短路）。
    Entry(EntryStartError),
    /// 链级 Live 门拒绝（世界未初始化/UI 未建/+0x610 未 latch/tag 非活/相位机）。
    Live(crate::live_state::ChainLiveError),
}

/// 接缝③（frame）结构化拒绝。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameBlocked {
    /// 会话未入对局。
    NotInGame,
    /// 退出链已完成，世界随会话终结（runtime_host 宿主级镜像先例）。
    SessionExited,
    /// 速度分母 [env+0x22b8]==0 位形（E-0231 未决⑨写方语境；原版 `DIV` 无零
    /// 保护——模型层拒绝，状态零变更；链构造已按 ctor 施加 1/1，此拒绝=调用
    /// 方显式改零后的守卫）。
    SpeedDenominatorZero,
}

/// 可玩性审计（缺口单一源聚合；「离真正可玩还缺什么」的产品面回答）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayabilityAudit {
    /// GAME_TICK 事件键消费方登记（单一源=[`world_events::consumers_for`]——
    /// 本结构零复制，登记档更新即联动）。
    pub game_tick_consumers: &'static [ConsumerEntry],
    /// 接缝缺口清单（=[`MISSING_INPUTS`]）。
    pub missing_inputs: &'static [&'static str],
}

impl PlayabilityAudit {
    /// 按名查消费项状态。
    pub fn status_of(&self, name: &str) -> Option<ConsumerStatus> {
        self.game_tick_consumers
            .iter()
            .find(|e| e.name == name)
            .map(|e| e.status)
    }

    /// 是否可宣称可玩：全部 GAME_TICK 消费项 Closed 且零缺口才真——当前恒假
    /// （世界模拟本体 Pending/Unsupported 在册），不随链推进翻真。
    pub fn playable(&self) -> bool {
        self.game_tick_consumers
            .iter()
            .all(|e| e.status == ConsumerStatus::Closed)
            && self.missing_inputs.is_empty()
    }
}

/// HUD 面（两域并列投影；刀6 接线，见模块头「HUD 快照接缝」）。
///
/// 会话域字段=[`HudSnapshot`] 单一源（game_hud 动态层既有消费面——E-0209/
/// E-0177/E-0193）；世界域字段=E-0231 事实D/G 观测面。**两域并列不互写**：
/// `snapshot.paused`≠`game_state`（暂停=命令对镜像 vs GAME_STATE 状态机，
/// E-0213 面②/E-0231 事实F 两层）。
#[derive(Debug, Clone, PartialEq)]
pub struct HudFace {
    /// 会话域 HUD 快照（[`GameSession::hud_snapshot`] 透传）。
    pub snapshot: HudSnapshot,
    /// 最近一次 frame 驱动报告（HUD 刷新通知成因；None=未驱动）。
    pub drive: Option<DriveReport>,
    /// 世界域 GAME_STATE（=slot0 记录 +0x278；名表 netsession::state_name）。
    pub game_state: i32,
    /// [env+0x1c70] 游戏毫秒计数（5ms/子步累加）。
    pub game_ms: i32,
    /// CGameUI 闲置累加器域（事实G idle-observers——UI 侧消费面）。
    pub idle: crate::tick_consumers::IdleUi,
}

/// `WorldEntryChain` 持有的共享 AI 供给面适配（重装 `ScriptLane` 时把链级
/// `Arc<dyn AiScriptUnitSource>` 重新绑定到新 `TickExecDomain::ai_drive`，同
/// `unit_walk_source` 生命周期先例）。
#[derive(Debug)]
struct SharedAiScriptSource(std::sync::Arc<dyn AiScriptUnitSource + Send + Sync>);

impl AiScriptUnitSource for SharedAiScriptSource {
    fn ai_script_unit(&self, script: &str) -> Result<AiCompiledUnit, AiUnitFailure> {
        self.0.ai_script_unit(script)
    }
}

/// 脚本执行车道（链侧组合件，tick_exec 接线泵刀）：编译产物**所有权件**
/// （指令字流/装载遍产物/symref 侧表——程序件 [`CompiledProgram`] 全借用形
/// 帧内零克隆装配）+ GameTick 执行域 [`TickExecDomain`]（native 桥+四域
/// 状态+VM 会话域——跨泵持久，E-0231 事实G/J/K+E-0211 增补P/Q）。
struct ScriptLane {
    words: Vec<u32>,
    loaded: LoadedStream,
    symbol_names: Vec<String>,
    domain: TickExecDomain,
    applied_selection: Option<(i32, u64)>,
}

impl ScriptLane {
    fn execute_purchase(
        &mut self,
        request: &crate::script_runtime::tick_exec::PurchaseRequest,
        selection: &mut crate::world_state::SelectionModel,
    ) -> crate::script_runtime::tick_exec::PurchaseReport {
        let program = CompiledProgram {
            words: &self.words,
            loaded: &self.loaded,
            symbol_names: &self.symbol_names,
        };
        let report = self.domain.execute_purchase(&program, request);
        if report.outcome == crate::script_runtime::tick_exec::PurchaseOutcome::Completed {
            // The landing trigger may replace the selection before the next input.
            self.sync_selection(selection);
        }
        report
    }

    /// 同步本地脚本选集，并在单位被移除后过滤失效句柄。
    fn sync_selection(&mut self, selection: &mut crate::world_state::SelectionModel) {
        let core = &self.domain.core;
        let Some((slot, table)) = core.map_host().local_slot.and_then(|slot| {
            core.misc_ui_flow()
                .selection
                .synced
                .get(&slot)
                .map(|table| (slot, table))
        }) else {
            if selection.is_from_script() {
                selection.clear();
            }
            self.applied_selection = None;
            return;
        };
        let revision = Some((slot, table.revision));
        let changed = self.applied_selection != revision && table.revision != 0;
        if changed || selection.is_from_script() {
            selection.replace_from_script(table.units.iter().filter_map(|&handle| {
                let unit = core.units().get(&handle)?;
                if unit.removed {
                    return None;
                }
                core.world_entity_of(handle)
            }));
        }
        self.applied_selection = revision;
    }
}

/// 一次 GameTick 子步执行报告→journal 摘要（tick_runtime 面零依赖）。
fn summarize_script_tick(report: &TickExecReport) -> ScriptTickSummary {
    let mut s = ScriptTickSummary::default();
    for f in &report.fires {
        if f.family == 0 {
            s.family1_fires += 1;
            match f.target {
                Some(FireTarget::Trigger { .. }) => s.trigger_fires += 1,
                Some(FireTarget::Timer { .. }) => s.timer_fires += 1,
                // AI 线程定时（E-0330 增补二）：族 1 面但非 JASS 订阅——
                // 单独计进 family1_fires，不计入触发器/定时器两桶。
                Some(FireTarget::AiThread { .. }) => {}
                None => {}
            }
        } else {
            s.other_family_fires += 1;
        }
        s.actions_run += f.action_runs.len() as u32;
        s.action_errors += u32::from(f.action_runs.iter().any(|(_, r)| r.is_err()));
    }
    s
}

// ── UI 树逐帧走查派发（E-0313 增补（FXENV-EV6）§A 消费，2026-12-07 FHDRV-W 窗）──

/// 走查体旗域位（`FUN_6f099210` 逐帧走查容器；e94a raw 伪码 `in_ECX[0x2c]`＝字节
/// 偏移 [this+0xb0]）。**&3/&4/&8 的引擎写方未证＝沿留**（EV6 §D）；&0x20 写方＝
/// walker 尾段首走 latch（`in_ECX[0x2c] |= 0x20` 伪码行在档）。
/// 位 0/1＝&3 走查态位（写方沿留；入口门与派发复门两读）。
pub const WALK_FLAG_STATE_MASK: u32 = 0x3;
/// 位 2＝&4 主门 A（`& 4U != 0` 伪码行）。同位＝slot46 查询有效性写位
/// （FHDRV-EV5 §D：取值链 slot46 在同一旗域 `xor [this+0xb0]` bit2——引擎旗域
/// 写方闭合一角；产品旗域常量面不扩＝零有效性写臂域）。
pub const WALK_FLAG_GATE_A: u32 = 0x4;
/// 位 3＝&8 主门 B（`& 8U != 0` 伪码行；&4∧&8 全开才入取值链/派发/子链/latch）。
/// 同位＝slot47 有效性写位＋slot47 bit3 置位站 `or [esi+0xb0],8`（FHDRV-EV5 §D）。
pub const WALK_FLAG_GATE_B: u32 = 0x8;
/// 位 5＝&0x20 首走 latch（walker 尾段 `| 0x20`＋槽 30 派发注册；置位持久）。
pub const WALK_FLAG_LATCH: u32 = 0x20;

/// 根实例旗域缺省＝**产品约定投影** 0x2C（&4|&8|&0x20、&3==0）：已证的每帧槽 11
/// 派发面（EV4 E 帧宿主体逐站＋EV2 B 帧尾清零 0x6f368a51 主支内）要求稳态满足
/// EV6 §A 三门；引擎稳态旗值未取证（写方沿留）——本值只作「使已证派发发生」的
/// 产品投影，不作引擎值主张（见 frame_walk 模块头）。
pub const WALKER_ROOT_FLAGS_CONVENTION: u32 = WALK_FLAG_GATE_A | WALK_FLAG_GATE_B | WALK_FLAG_LATCH;

/// CGameUI vt（0x6f98dcd0，EV5 §A 表首定谳）走查派发槽族——**只注记无臂域**
/// （EV6 §C 接入；宿主槽族 {0,1,4,5,7,8} 分立另表，见
/// `fx_env::daynight::MERGE_WRITE_WRAPPER_SLOT_DISTRIBUTION` 注记）。
pub const VT_SLOT_WALK_CONTAINER: usize = 9;
/// 槽 11（vt+0x2c）＝帧宿主 `FUN_6f368480`（全镜像 dword 引用恰 1＝CGameUI 独占
/// 覆写；产品臂挂此槽）。派发站 0x6f099446（`ff 52 2c`，EV6 摘要 §1）。
pub const VT_SLOT_FRAME_HOST: usize = 11;
/// 槽 12（vt+0x30）＝`FUN_6f3681c0`（引用恰 1＝独占；体未转录＝依赖接口；
/// EV5 §C[+0x390] 前置消费读站 0x6f36842c 在档）。站 0x6f099449/44d。
pub const VT_SLOT_12: usize = 12;
/// 槽 13（vt+0x34）＝`FUN_6f0a2270`（引用恰 156＝基类共享；体未转录＝依赖接口）。
/// 站 0x6f099450/454。
pub const VT_SLOT_13: usize = 13;
/// 走查容器 `FUN_6f099210` 全镜像 dword 引用恰 157＝157 个 UI 类 vt 共享安装槽 9
/// （EV6 摘要 §7 机械锁；CGameUI 槽 9=0x6f98dcf4 在集内）。
pub const WALKER_VT_SHARED_INSTALL_COUNT: usize = 157;

/// 视口换算除数：x `/0.8f`（[0x6f97b49c]=0x3F4CCCCD）、y `/0.6f`
/// （[0x6f97b498]=0x3F19999A；EV3 摘要 §5 FUN_6f78a1d0 体逐字）。理据（FHDRV-EV5
/// §C 升级）＝**UI 布局空间↔os/设备空间的固定逐轴互逆常数**（.rdata [0x6f97b498/9c]
/// 静态字面量·邻域浮点常数表；FUN_6f78a1d0 除向/FUN_6f78a2d0 乘向＝互逆对·比值
/// 4:3；0.8f 第三用法＝EV6 §C 槽 0 UI 全屏 quad 形写站旁证）——非「纯钉值换算」。
pub const VIEWPORT_RECT_X_DIVISOR: f32 = 0.8;
/// 视口换算除数：y `/0.6f`（同上）。
pub const VIEWPORT_RECT_Y_DIVISOR: f32 = 0.6;

/// 走查树节点（显式输入域；产品无 UI 树＝空子链缺省）。旗域语义同引擎
/// [this+0xb0]；子链=[this+0x1c] 链表的产品 Vec 承载（引擎节点 +8 next／+0xc
/// 子对象——EV6 §A 伪码行，节点结构不另建模）。取值链三读的返回值落
/// `flip_bit_c`/`boundary_rect`/`inner_rect`（e94a 伪码行 local_38/local_24/
/// iVar5；返回 0 即 None＝不换入）。三读 callee 行为语义（FHDRV-EV5 §D 转录
/// 定谳）见各字段档面——显式输入承载不变（产品零 callee 臂域）。
#[derive(Debug, Clone, PartialEq)]
pub struct FrameWalkNode {
    /// 本实例旗域 [this+0xb0]（显式输入；`WALKER_ROOT_FLAGS_CONVENTION` 缺省投影）。
    pub flags_b0: u32,
    /// 翻转位 `[this+0xc]` bit3（取值链第三读 `>>3&1`；1＝翻转支：param_1[0xb]
    /// 换入 node 位值＋基 A 全局换出、尾段换回）。同位同控取值链 46/47 行为支
    /// （FHDRV-EV5 §D：bit3 同时决定 slot46/slot47 走「直通委托/尺寸形」支还是
    /// 「子查询∪max 合并」支＝与走查翻转支交换源同一实例位）。
    pub flip_bit_c: bool,
    /// 槽 46（vt+0xb8）出参四值（`Some`＝返回非零，换入 param_1[2..6]；入参为
    /// 调用方零初始化局部）。slot46 合成形语义（FHDRV-EV5 §D）：bit3 置支＝
    /// **「子矩形∪rectB 四分量 max 合并＋rectA (y0,x0) 偏移」合成矩形**（非单纯
    /// 读）；bit3 清支＝直通委托内嵌布局对象 vt slot4（旗域 bit2(0x4)＝查询
    /// 有效性写）。
    pub boundary_rect: Option<[f32; 4]>,
    /// 槽 47（vt+0xbc）出参四值（`Some`＝返回非零，换入 param_1[6..10]；入参
    /// ＝槽 46 出参）。slot47 出参＝**尺寸形 (0,0,w,h)**（FHDRV-EV5 §D：bit3 置
    /// 支＝slot46 出参矩形取负平移——走查体矩形 B 支换入的即此尺寸形；bit3 清
    /// 支同 slot46 委托形，旗域 bit3(0x8)＝有效性写）。
    pub inner_rect: Option<[f32; 4]>,
    /// `[this+0xc]` bit1：本帧自身不作命中目标（hit-test 分发体尾自测门
    /// `test byte [edi+0xc],2`，e0334 执行台对照：置位→0、清位→返帧）。两走查
    /// （槽 9 容器走查／hit-test 分发）共用同一实例位域，此位只属 hit-test 面。
    pub no_self_hit: bool,
    /// 槽 48（vt+0xc0）出参（`Some`＝返回非零）：二维内容滚动偏移（CScrollFrame
    /// `0x6f0a3d00` 唯一实装读 `[+0x168/+0x16c]`，余 156 类空桩——157 类普查
    /// 单一源=[`crate::game_input::mouse_event::Slot48Kind`]）。hit-test 分发体
    /// 翻转支坐标归一减元；槽 9 容器走查不用此槽（其翻转支槽 48 桩零写）。
    pub scroll_offset: Option<(f32, f32)>,
    /// 子链（显式输入；子实例=同一走查体 157 vt 共享——门序逐级重入）。两走查
    /// 共用此序（引擎两走查子容器寻址分立：槽 9=[this+0x1c] 链表／hit-test=
    /// [edi+0x18] 容器头——EV6 §A/EV4 §D 各自在档，产品 Vec＝子帧序显式输入）。
    pub children: Vec<FrameWalkNode>,
}

impl Default for FrameWalkNode {
    fn default() -> Self {
        Self {
            flags_b0: WALKER_ROOT_FLAGS_CONVENTION,
            flip_bit_c: false,
            boundary_rect: None,
            inner_rect: None,
            no_self_hit: false,
            scroll_offset: None,
            children: Vec::new(),
        }
    }
}

/// 帧数据块 param_1（显式输入；宿主根槽 9 派发实参——上游派发站沿留不造）。
/// 子实例共用同一块指针：交换块逐级换入/换回，递减就地级联。p1/p2 两值写方
/// 定谳（FHDRV-EV5 §F＋摘要 §3d）＝FUN_6f09be30 层回调站 0x6f09be4a/0x6f09be5a
/// `movups [0x6fbb9dcc/9dd0]`（帧数据块 [0]/[1] 全镜像写站恰 2；上游载荷源沿留）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameWalkBlock {
    /// param_1[0]＝p1 派生 dtime（槽 11 首实参＝层回调写入的帧数据 [0]）。
    /// **施加体 p1 与此分立**（FHDRV-EV5 §A＋EV2 §F 字节窗）：帧宿主 FUN_6f0a2300
    /// 调用首实参＝帧头取出清零的 `[wf+0x23c]`（dt23c＝链式承载，落
    /// [`FrameHostFrameData::traversal_p1`]），非本值——本值只作槽 11 派发
    /// 实参快照（引擎写方＝FUN_6f09be30 层回调）。
    pub dt_p1: f32,
    /// param_1[1]＝p2 归一化分数（槽 11 次实参→帧宿主落 `[+0x13c]`；每节点
    /// `-= DAT_6fbb9e18` 沿途变负＝负分数插值消费者域，详见未决）。
    pub fraction_p2: f32,
    /// param_1[2..6]＝矩形 A（帧数据序 `[y0,x0,y1,x1]`；弹栈非退化门
    /// `y0<y1 ∧ x0<x1`）。
    pub rect_a: [f32; 4],
    /// param_1[6..10]＝矩形 B（槽 11 第三实参 `param_1+6` 所指；帧宿主落
    /// `[+0x12c]`）。
    pub rect_b: [f32; 4],
    /// param_1[0xb]＝翻转值（节点 bit3 换入/换出）。
    pub flip_2c: u32,
}

impl Default for FrameWalkBlock {
    fn default() -> Self {
        Self {
            dt_p1: 0.0,
            fraction_p2: 0.0,
            rect_a: [0.0; 4],
            rect_b: [0.0; 4],
            flip_2c: 0,
        }
    }
}

/// 槽 11 实参快照（`(*param_1, param_1[1], param_1+6)`；派发站 0x6f099427..446
/// 装载序：p2 `[esi+4]`→p3 `lea [esi+0x18]`→p1 `[esi]`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slot11Params {
    /// 首实参 p1＝块[dtime]。
    pub dt_p1: f32,
    /// 次实参 p2＝块归一化分数（当前值，递减前）。
    pub fraction_p2: f32,
    /// 第三实参 p3＝矩形 B 四值（B 支换入后的当前值）。
    pub rect_b_p3: [f32; 4],
}

/// 剪裁时基（FUN_6f098690 入参域：`[this+0x6c]`/`[this+0x70]`/FPS 轨
/// `[0x6fbb9e1c]`；显式输入，写方沿留）。FPS 轨恰 0.0＝等值早退（保留调用方
/// 预置 u=0.0,v=1.0）；NaN 落体（ucomiss 无序不跳，EV3 §5 逐字）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClipTimeSources {
    /// `[this+0x6c]` 基项（`v=(base+offset)*fps`）。
    pub clip_base_6c: f32,
    /// `[this+0x70]` 偏移项（`u=offset*fps`）。
    pub clip_offset_70: f32,
    /// FPS 轨 `[0x6fbb9e1c]`。
    pub fps_track_1c: f32,
}

impl Default for ClipTimeSources {
    fn default() -> Self {
        Self {
            clip_base_6c: 0.0,
            clip_offset_70: 0.0,
            fps_track_1c: 0.0,
        }
    }
}

/// 帧宿主施加体 FUN_6f0a2300 尾段落账（EV3 §9）：`p2→[+0x13c]`、
/// `p3 四值→[+0x12c..+0x13c]`、子件遍历实参=p1。**FUN_6f0a2300＝共享施加体**
/// （FHDRV-EV5 §E：E8 callers 恰 16〔帧宿主站 0x6f368577＝其一、施加+消费壳
/// 0x6f0a83e1＝另一〕·体内零析构触点＝五通道带界负结论·this=wf 勘误落定——
/// 产品建模其尾段落账面，非帧宿主私体）。产品只在根槽 11 执行（子控件类槽 11
/// 体未入档）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameHostFrameData {
    /// `[+0x13c]` ← p2 归一化分数（站 0x6f0a2324）。消费定谳（FHDRV-EV5 §B
    /// 死参）＝负分数在 FUN_6f0a27a0 主链**读入即弃**（FUN_6f190000 渲染变换体
    /// 死栈参＝居中矩形×0.5f 中点＋基 A 偏移平移＋FUN_6f0e3970 锚；负分数零
    /// 算术参与；EV3 §J「是否参与渲染插值」闭＝不参与）——本字段只承载写入
    /// 事实，消费语义不建模（traversal 承载不改）。
    pub fraction_13c: f32,
    /// `[+0x12c..+0x13c]` ← p3 矩形四值（站 0x6f0a2330 movdqu）。
    pub inner_rect_12c: [f32; 4],
    /// 子件遍历实参 ← p1＝**dt23c＝帧头取出清零的 `[wf+0x23c]`**（链式承载，
    /// FHDRV-EV5 §A 写方链闭合＝U-FH-4 闭；EV2 §F 字节窗 `movss [esp],xmm1`
    /// ＝施加体调用首实参）——**非槽 11 p1**（param_1[0]＝block.dt_p1，层回调
    /// 写站 0x6f09be4a）。FUN_6f190170(p1)→FUN_6f18f030 遍历本体不建模
    /// （EV3 §H「p1＝dt 值非负分数」）。
    ///
    /// **站参承载注记**（FHDRV-EV6 §C＝C-EV6-2：「站参不建模」升级为定谳承载
    /// 注记）：dt23c 暂存 `[ebp-0x78]`（0x6f3684c9）＝全部站参值源——⑤天空／⑫昼／
    /// ⑯夜站＝`FUN_6f184f00(ecx=模型, edx=inner, 栈=(dt23c,0))`（壳体 29 B＝参重排后
    /// `call [vt+0xc]` 透传、`ret 8`）；⑰三体＝`FUN_6f3702a0(wf,dt23c)`／
    /// `FUN_6f3b6600([+0x254],dt23c)`／`FUN_6f3b8760([+0x1a0],dt23c)`；⑳带三臂＝环臂
    /// （[+0x3b4] 计数／[+0x3b8] 数组步长 0x18／项门 `[+0x10]≠0∧[+8]≠0`）→
    /// `FUN_6f0caa90(ecx=[wf+0x16c], 栈=(项[+8],dt23c,inner,0))`、臂2 `test byte
    /// [wf+0x3ac],2`→实参 `[wf+0x588]`、臂3 `[wf+0x58c]≠0`；㉒＝
    /// `FUN_6f369370(wf,(dt23c,&inner))`＋尾随 `FUN_6f0a2aa0/6f0a2ae0(wf,(0,0,dt23c))`；
    /// ⑬⑭站参＝`[+0x238]`（IdleTick 累计，与 dt23c 分野）。产品 ⑤⑫⑯⑰⑳㉒ 消费臂
    /// 未建（渲染提交/带体域）＝只承载注记不造码；消费臂若建，站参按 dt23c 与
    /// 透传形/三臂门序转录。
    pub traversal_p1: f32,
}

impl Default for FrameHostFrameData {
    fn default() -> Self {
        Self {
            fraction_13c: 0.0,
            inner_rect_12c: [0.0; 4],
            traversal_p1: 0.0,
        }
    }
}

/// 走查派发 journal 事件（e94a raw 伪码 FUN_6f099210 体全形逐站投影；每帧
/// 整体替换）。事件序＝站序：取值链先于主门（伪码行 44-48 在主门行 49 之前）。
#[derive(Debug, Clone, PartialEq)]
pub enum FrameWalkEvent {
    /// 入口门关（&3≠0 ∧ &0x20≠0）＝本实例本帧走查全跳（伪码体入条件
    /// `(&3)==0 || (&0x20)==0` 的反德摩根）。
    EntryGateClosed,
    /// 取值链三读注册（槽 46 出参矩形→槽 47 出参矩形→`[this+0xc]` bit3；
    /// 主门之前）。槽 48（vt+0xc0）只在翻转支内调。
    GetterChainRegistered,
    /// 主门关（&4∧&8 不全）＝取值链已跑、交换块/自派发/子链/latch 全跳。
    MainGateClosed,
    /// 翻转支换入：`local_2c=param_1[0xb]; param_1[0xb]=node 位值`＋基 A 全局
    /// 换出（槽 48 桩零写→体内零值）。
    FlipStateEntered { node_flip: u32, saved_2c: u32 },
    /// 矩形 A 支换入：槽 46 出参四值→param_1[2..6]（原值存局部，尾段换回）。
    RectABoundarySwappedIn { rect: [f32; 4] },
    /// 剪裁推栈（FUN_6f098690→FUN_6f78a1d0→FUN_6f0e3980；A 支换入后）：
    /// u/v＝时基推导（FPS 恰 0 早退保留预置 0.0/1.0）；viewport＝列主序
    /// `[x0/0.8,y0/0.6,x1/0.8,y1/0.6]`；args＝推栈六实参
    /// `(vp0,vp2,vp1,vp3,1−v,1−u)`。
    ClipPushed {
        u: f32,
        v: f32,
        viewport: [f32; 4],
        args: [f32; 6],
    },
    /// 矩形 B 支换入：槽 47 出参四值→param_1[6..10]。
    RectBInnerSwappedIn { rect: [f32; 4] },
    /// 槽 11 自派发（站 0x6f099446；复门 &3==0）：三实参快照＝
    /// (param_1[0], param_1[1], param_1[6..10])。根实例=CGameUI：产品帧宿主臂
    /// 随派发执行（p2→[+0x13c]、p3→[+0x12c] 落账）；子控件=类槽 11 覆写未入档
    /// ＝仅注册。
    Slot11Dispatched {
        dt_p1: f32,
        fraction_p2: f32,
        rect_b_p3: [f32; 4],
    },
    /// 槽 12 自派发（站 0x6f099449/44d；CGameUI=FUN_6f3681c0，体未转录＝仅注册）。
    Slot12Dispatched,
    /// 槽 13 自派发（站 0x6f099450/454；CGameUI=FUN_6f0a2270，体未转录＝仅注册）。
    Slot13Dispatched,
    /// 派发复门关（派发时复读 &3≠0）＝槽 11/12/13 三自派发跳、递减/子链照走。
    DispatchGateClosed,
    /// 块分数递减站：`param_1[1] -= DAT_6fbb9e18`（自派发后、子链前；DAT＝显式
    /// 输入缺省 0.0，写方沿留；param_1 同块指针逐级级联）。
    BlockDtDecremented { before: f32, after: f32 },
    /// 子链槽 9 递归派发（[this+0x1c] 链；节点 +0xc 子对象；站 0x6f09947a）。
    /// depth=子实例深度（根=0，直接子=1）；index=同级序。
    ChildWalkDispatched { depth: usize, index: usize },
    /// 矩形 B 支换回：param_1[6..10] 复原（原档值）。
    RectBInnerRestored { rect: [f32; 4] },
    /// 矩形 A 支换回：param_1[2..6] 复原＋视口重算（FUN_6f78a1d0 第二站）。
    RectABoundaryRestored { rect: [f32; 4] },
    /// 剪裁弹栈（FUN_6f0e3980(视口…,0,1.0)）：非退化门全开时运行。
    ClipPopped { viewport: [f32; 4], args: [f32; 6] },
    /// 剪裁弹栈抑制：复原矩形不满足非退化门
    /// `y0<=y1 ∧ y1≠y0 ∧ x0<=x1 ∧ x1≠x0`（伪码行 156-157）＝不弹。
    ClipPopSuppressedDegenerate { rect: [f32; 4] },
    /// 翻转支换回：基 A 全局换回＋`param_1[0xb]=local_2c`。
    FlipStateRestored { value_2c: u32 },
    /// 首走 latch（尾段 &0x20==0→`|=0x20` 持久＋槽 30 派发注册；槽 30 体未转录）。
    FirstWalkLatch { slot30_registered: bool },
}

/// UI 树逐帧走查状态（显式输入域；链持有一份，帧驱动消费）。
///
/// 缺省=约定投影（见 [`WALKER_ROOT_FLAGS_CONVENTION`]）；上游根实例槽 9 派发站
/// ＝FUN_6f09be30 层回调根派发站 0x6f09bf29（FHDRV-EV5 §F 归属定谳；become-root
/// 全局 [0x6fbb9d88]＝根实例；挂接站 slot6 虚派发静态未定位〔带界维持〕＝全量站
/// 枚举形：全 .text `call [reg+0x18]` 499＋`jmp [reg+0x18]` 77 站、接收者三分类
/// 零配对、wrapper 引用面纯虚表〔FHDRV-EV6 §A〕——wrapper 语义定谳见 frame_walk
/// 模块头 ④，两模型账面沿留）——产品在 cgameui_present 门内直接入走查体，不造根
/// 派发站（EV6 §D.1 先例维持）；帧数据块（p1/p2/矩形 A/B/翻转）＝显式输入（p1/p2
/// 写方＝FUN_6f09be30 层回调站 0x6f09be4a/0x6f09be5a，上游载荷源沿留），缺省零值。
/// 帧宿主 dtime＝链式承载（帧头取出清零 [+0x23c]→dt23c，根派发站内随体走——见
/// [`FrameHostFrameData::traversal_p1`]）。帧宿主 3 秒门域四槽＝[`FrameHostGateState`]
/// （帧头双累加与 ⑱ 复位随根槽 11 派发走；见 frame_host_gate 模块头）。
#[derive(Debug, Clone, PartialEq)]
pub struct FrameWalkState {
    /// 根实例（＝CGameUI 单例产品承载；槽 11 帧宿主臂只挂根——子控件类槽 11
    /// 覆写未入档＝仅注册）。
    pub root: FrameWalkNode,
    /// 块分数递减全局 DAT_6fbb9e18（显式输入缺省 0.0；引擎写方沿留）。
    pub dt_consumed_6fbb9e18: f32,
    /// 帧数据块 param_1（显式输入；写回=本帧走查后终值——子链级联已复原交换项）。
    pub block: FrameWalkBlock,
    /// 剪裁时基（FUN_6f098690 入参域）。
    pub clip_time: ClipTimeSources,
    /// 视口四值 DAT_6fbb9e28..34（FUN_6f78a1d0 出参；内存序 9e28/9e2c/9e30/9e34
    /// ＝`[x0/0.8, y0/0.6, x1/0.8, y1/0.6]`，以当前块矩形 A 为准）。
    pub viewport_6fbb9e28: [f32; 4],
    /// 基 A 全局 DAT_6fbb9dfc/e00（翻转支换出/换回；产品槽 48 桩零写＝体内恒 0、
    /// 尾段复原）。
    pub base_a_globals: [u32; 2],
    /// 帧宿主 FUN_6f0a2300 尾段落账（根槽 11 派发时写）。
    pub frame_host: FrameHostFrameData,
    /// 帧宿主 3 秒门域四槽（`[wf+0x380]`/`[+0x388]`/`[+0x38c]`/`[+0x390]`；缺省＝wf
    /// 装配初态——旗 +0x388=1 装配即置位）。投影=`frame_host_gate`／
    /// `frame_host_gate_journal`。
    pub gate: frame_host_gate::FrameHostGateState,
    /// 本帧走查 journal（帧内整体替换；`frame_walk_journal` 投影）。
    pub journal: Vec<FrameWalkEvent>,
}

impl Default for FrameWalkState {
    fn default() -> Self {
        Self {
            root: FrameWalkNode::default(),
            dt_consumed_6fbb9e18: 0.0,
            block: FrameWalkBlock::default(),
            clip_time: ClipTimeSources::default(),
            viewport_6fbb9e28: [0.0; 4],
            base_a_globals: [0; 2],
            frame_host: FrameHostFrameData::default(),
            gate: frame_host_gate::FrameHostGateState::default(),
            journal: Vec::new(),
        }
    }
}

/// 世界入口链（组合持有；各部件语义单一源见对应模块，本链只做接缝与投影）。
pub struct WorldEntryChain {
    session: GameSession,
    world: WorldRuntime,
    ticks: TickRuntime,
    input: InputCommandBus,
    /// 命令记录链（[env+0xf40] 侧产品面；信用供给侧=事实H 闭环）。
    chain: CommandRecordChain,
    /// 命令泵（E-0210 门面单一源；门读数经 [`WorldEntryChain::set_pump_gate_env`]
    /// 显式供给——默认=正常对局带读数，封锁位 0x2a8=0）。
    pump: CommandPump,
    /// 批头键→发送者字节映射（FUN_6f30c590 机制未证=e0219 u3——调用方随
    /// flush 供给；未映射=SENDER_UNSET）。
    sender_map: BTreeMap<u8, u8>,
    /// 最近一次 `frame` 报告（HUD 面投影缓存；None=未驱动）。
    last_drive: Option<DriveReport>,
    /// 补给钩内泵错误计数（装配面畸形审计——正常环回路径不可达）。
    chain_pump_errors: u32,
    /// 观察者成员收集柄（订阅在 `pump` 观察者对上；drain 面=帧尾路由）。
    observer_pending: std::rc::Rc<std::cell::RefCell<crate::cmd_observer::PauseFamilyPending>>,
    /// 对局前置快照（None=未装配；经 [`WorldEntryChain::assemble_prelude`]）。
    prelude: Option<WorldPrelude>,
    /// 本地选择模型（模型层；`0x16/0x17` 数组域未逐句——不编码不上线）。
    selection: crate::world_state::SelectionModel,
    script_local_player_slot: i32,
    /// 脚本执行车道（None=未安装——GameTick 走 tick_runtime 形状面）。
    script: Option<ScriptLane>,
    /// txt 定义档合并表（DOTA-CMDBAR2-W 续刀：图标 Art 查取数据源；None=
    /// 未装载如实）。
    txt_tables: Option<std::sync::Arc<crate::objtxt::TxtObjectTable>>,
    /// 单位对象库供给面（SELINFO-PORTRAIT-W：选中对象数据字段解析域；
    /// `assemble_prelude` 库侧输入同源——宿主经 [`Self::set_unit_obj_db`]
    /// 装入，`world_state` 投影按 id 查取。None=未供给＝对象字段面恒缺席）。
    unit_obj_db: Option<std::sync::Arc<crate::objdb::UnitObjDb>>,
    /// E-0229/E-0250: effective `uhpm` rows, shared with each script lane at installation.
    unit_spawn_hp: std::sync::Arc<BTreeMap<[u8; 4], i32>>,
    structure_shadow_types: std::sync::Arc<crate::objdb::StructureShadowTypes>,
    #[cfg(feature = "render")]
    structure_shadow_supply: Option<crate::render::terrain_fog_mask::WorldStructureShadows>,
    /// 能力对象库供给面（CMD-CARD-W 2026-12-22：通用命令卡按钮域解析域
    /// ——宿主经 [`Self::set_ability_db`] 装入。None=未供给＝通用段空）。
    ability_db: Option<std::sync::Arc<crate::objability::AbilityObjDb>>,
    /// 能力 Profile txt 并档（CMD-CARD-W：Func/Strings 八族安装链＋地图包
    /// 覆盖档 merge——宿主经 [`Self::set_ability_profile`] 装入。None=未
    /// 装载＝通用段空）。
    ability_profile: Option<crate::objtxt::TxtObjectTable>,
    /// AI 三文件编译单元供给面（E-0330 G12；宿主按 E-0130 生效覆盖序装入，
    /// 脚本车道重装时自动绑定到新执行域 `ai_drive`，不随旧域重置而丢失）。
    ai_script_source: Option<std::sync::Arc<dyn AiScriptUnitSource + Send + Sync>>,
    /// 真实 SLK `init 块` 类型表供给面（E-0336 增补（UANIM-EV6）面⑤ C-EV6-5；消费注记五
    /// 沿留⑤接线，2026-12-09 UNIT-ATTR-AEGM-W）：`assemble_prelude` 库侧输入站构造装入
    /// （[`Self::install_unit_init_table`]），脚本车道在场即刻绑定、重装时自动绑定到新
    /// 执行域（先例=`ai_script_source`），不随旧域重置而丢失。`None`=未供给（登记载荷
    /// 退缺省零）。会话对象档 `.w3u` 对五列的单图覆写按 init_slk 模块头契约留上层
    /// 显式条目录入。
    unit_init_table_supply: Option<crate::world_runtime::unit_anim::init_slk::UnitInitTable>,
    /// 单位售卖库存默认值供给面（`UnitBalance.slk` `StockMax`/`StockRegen`/
    /// `StockStart` → 单位类型 fourCC：`SellItem_PostSale@0x6f3e80e0` 与
    /// `0x6f3d92f0` 上架的 `vt+0x330/0x334` 默认数据源；宿主经
    /// [`Self::install_unit_stock_defaults`] 装入，脚本车道在场即刻绑定、
    /// 重装自动绑定——`unit_init_table_supply` 同形）。
    unit_stock_defaults_supply:
        BTreeMap<u32, crate::script_runtime::tick_exec::SellStockDefaults>,
    /// 英雄初始状态对象数据表供给面（E-0308 Q1/Q5：`UnitBalance`/`UnitAbilities`
    /// 七族 + `AbilityData` → 创建站 `HeroState`；宿主经
    /// [`Self::install_hero_setup_table`] 装入，车道在场即刻绑定、重装自动绑定）。
    hero_setup_table_supply: Option<crate::world_runtime::hero::setup::HeroSetupTable>,
    /// 槽记录带供给面（E-0342 `FUN_6f282510` 产品投影：9B 槽记录带 → 玩家槽
    /// 状态/属性域）。宿主经 [`Self::install_slot_record_band`] 装入，车道在场
    /// 即刻投影、重装自动重放——`hero_setup_table_supply` 同形；`None`＝未供给
    /// （槽状态保持显式输入缺省 EMPTY，禁止由本地玩家句柄/地图玩家数/会话
    /// 状态代填）。
    slot_record_band_supply: Option<crate::script_runtime::tick_exec::SlotRecordBand>,
    /// 最近一次 `frame` 的逐子步执行报告（车道侧审计面；每帧整体替换）。
    script_ticks: Vec<TickExecReport>,
    /// 记录流站路由审计（帧尾逐事件落档，保序累计）。
    chain_routes: Vec<ChainRoute>,
    /// `[env+0x610]` latch 现值（走查体 0x10/0x15 段 B 写入；0=未 latch）。
    in_game_0610: i32,
    /// 世界启动请求（0x1b GameStart 类键 0x4009007e；ts 保序——两段式：
    /// 帧尾入队，调用方 `service_world_start_request` 显式消费）。
    world_start_requests: Vec<u32>,
    /// 记录流 join 参数接缝（None=未供给——0x10/0x15 站结构化拒）。
    chain_join: Option<ChainJoin>,
    /// 状态 tag `[env+0x2288]` 显式读数（None=未观测；0x10 段 B tag 分支与
    /// 链级 Live 审计共用——来源未证不猜）。
    state_tag_reading: Option<u32>,
    /// 单位命令与运动运行时（E-0250 持续执行链；2026-11-18 移动窗接线——
    /// [`crate::world_runtime::motion_chain`] 单一源）。
    unit_commands: crate::world_runtime::motion_chain::UnitCommandRuntime,
    /// 单位命令消费带收集柄（泵观察者对 MemberA 订阅；FUN_6f216530 消费带
    /// 产品面——观察者成员位形未证〔沿留⑱〕=两成员之一订阅注记）。
    unit_order_band:
        std::rc::Rc<std::cell::RefCell<crate::world_runtime::motion_chain::UnitOrderBandPending>>,
    /// 运动链装配期挂接状态（速度表＋自挂账＋累计计数；E-0250 消费注记四
    /// 「登记给整合窗」消费——[`crate::world_runtime::motion_wire`] 单一源）。
    motion_wire: crate::world_runtime::motion_wire::MotionWireState,
    /// 单位行走运行时（E-0250 增补六 C18..C21；2026-12-01 对局线写码窗——
    /// [`crate::world_runtime::motion_walk`] 单一源）。`Rc<RefCell<>>`＝与脚本
    /// 执行域的位置读穿源共享同一实例（先例＝`unit_order_band`），读数不存副本。
    unit_walk: std::rc::Rc<std::cell::RefCell<crate::world_runtime::motion_walk::UnitWalkRuntime>>,
    /// 位置读穿源适配（把 `unit_walk` 接进 `TickExecCore`；增补六 C20）。
    unit_walk_source: std::rc::Rc<dyn crate::script_runtime::tick_exec::UnitPositionSource>,
    /// UI 树逐帧走查状态（E-0313 EV6 §A；显式输入域——[`FrameWalkState`]，
    /// 缺省=约定投影。走查体与消费面=world_entry::frame_walk 分文件承载）。
    frame_walk: FrameWalkState,
    /// 场景对象批量同步状态（E-0313 INPUT-FHDRV-EV2 C-EV2-1 帧宿主面——
    /// [`SceneBatchSyncState`]，world_entry::scene_sync 分文件承载；槽 11 臂内
    /// 站序 @0x6f36884c）。
    scene_sync: SceneBatchSyncState,
    /// 世界帧 hover 状态承载（E-0313 INPUT-FHDRV-EV2 C-EV2-2/3 帧宿主面——
    /// [`WorldFrameHoverState`]，world_entry::hover 分文件承载；纯核单一源=
    /// game_input::world_pick/modes）。
    hover: WorldFrameHoverState,
    /// 帧尾鼠标分发状态（E-0313 INPUT-FHDRV-EV2 C-EV2-4/5 帧宿主面——
    /// [`FrameTailMouseState`]，world_entry::mouse_dispatch 分文件承载；
    /// FUN_6f09be30 尾窗 0x6f09bf36/3b＋接管者 0x6fbb9d8c）。
    frame_tail: FrameTailMouseState,
}

impl WorldEntryChain {
    // ── HUD 快照接缝（两域并列投影） ─────────────────────────────────

    /// HUD 面（会话域快照+世界域 tick 面并列；见模块头「HUD 快照接缝」）。
    ///
    /// `drive`=None 表示尚未 `frame`；两域字段不互相改写——`snapshot.paused`
    /// =会话生命周期镜像（E-0213 面② judge 口径），`game_state`=世界
    /// GAME_STATE（E-0231 事实F），消费方按域各取。
    pub fn hud_face(&self) -> HudFace {
        HudFace {
            snapshot: self.session.hud_snapshot(),
            drive: self.last_drive,
            game_state: self.world.session_gate_state(),
            // 持久源读数（world.clock；帧后与 ticks 草稿恒等——边界 7 纪律）。
            game_ms: self.world.clock.game_ms_1c70,
            idle: self.ticks.consumers.idle_ui,
        }
    }

    /// 最近一次 `frame` 报告（None=未驱动）。
    pub fn last_drive(&self) -> Option<DriveReport> {
        self.last_drive
    }

    // ── 世界状态快照接缝（P2 世界模拟刀面） ──────────────────────────

    /// 世界状态快照（[`crate::world_state::assemble`] 单一源）：HUD/时钟/
    /// 地形/玩家槽/实体/脚本单位/选择模型一表透出。纯读——不推进任何域。
    ///
    /// 实体面依赖 [`WorldEntryChain::assemble_prelude`] 产物（None=空档）；
    /// 脚本单位面（E-0253 U-D3）=车道 [`TickExecCore`] 活记录现算投影
    /// （[`crate::world_state::script_units_face`]——每次调用现取，无帧间
    /// 副本；车道未装=空面）。
    pub fn world_state(&self) -> crate::world_state::WorldStateSnapshot {
        let script_units = match self.script.as_ref() {
            Some(lane) => crate::world_state::script_units_face(&lane.domain.core),
            None => crate::world_state::ScriptUnitsFace::empty(),
        };
        let mut snapshot = crate::world_state::assemble(
            &self.session,
            &self.world,
            self.chain_phase(),
            self.prelude.as_ref(),
            &self.selection,
            script_units,
        );
        snapshot.player_states = self.script.as_ref().map(|lane| {
            crate::world_state::PlayerStateSnapshot::from_tick_core(&lane.domain.core)
        });
        if let Some(lane) = self.script.as_ref().filter(|_| !self.selection.is_empty()) {
            let core = &lane.domain.core;
            snapshot.selected_unit_vitals.extend(
                snapshot
                    .script_units
                    .units
                    .iter()
                    .filter(|face| self.selection.contains(face.entity))
                    .filter_map(|face| {
                        let unit = core.units().get(&face.handle)?;
                        let vitals = crate::world_state::UnitVitals::from_states(&unit.states)?;
                        Some((face.handle, vitals))
                    }),
            );
            // 运行期属性面投影（SELINFO-PORTRAIT-W：`unit_runtime_face` 活记录
            // 现算——无敌/名字覆写/英雄三围等级；`selected_unit_vitals` 同窗
            // 供域先例）。
            snapshot.selected_unit_attrs.extend(
                snapshot
                    .script_units
                    .units
                    .iter()
                    .filter(|face| self.selection.contains(face.entity))
                    .filter_map(|face| {
                        crate::world_state::unit_runtime_face(core, face.handle)
                            .map(|f| (face.handle, f))
                    }),
            );
        }
        // 选中对象数据字段面投影（SELINFO-PORTRAIT-W）：库/串表任一缺席＝
        // 空面如实；解析按对象 id 去重（同 id 只解析一次）。doo 对象 id 不在
        // 单位五带＝UnknownObject→面缺席（classify 走 doo 族判别不互扰）。
        if let Some(db) = self.unit_obj_db.as_deref() {
            let empty = crate::objtxt::TxtObjectTable::default();
            let txt = self.txt_tables().unwrap_or(&empty);
            let mut ids = Vec::new();
            for face in snapshot.script_units.units.iter() {
                if self.selection.contains(face.entity) {
                    ids.push(face.obj_id);
                }
            }
            if let Some(prelude) = self.prelude.as_ref() {
                for &id in &self.selection.ids() {
                    if let Some(inst) = prelude.entities.instance(id) {
                        ids.push(inst.obj_id);
                    }
                }
            }
            for id_bytes in ids {
                let key = i32::from_be_bytes(id_bytes);
                if snapshot.selected_obj_fields.contains_key(&key) {
                    continue;
                }
                if let Some(fields) = crate::objinfo::resolve_unit_obj_fields(&id_bytes, db, txt) {
                    snapshot.selected_obj_fields.insert(key, fields);
                }
            }
        }
        // 运行期能力投影（CMD-CARD-W 2026-12-22：`selected_unit_abilities`
        // ——spell_abilities 活记录现算，`selected_unit_vitals` 同窗供域先例
        // ；选中脚本单位逐面投影）。
        if let Some(lane) = self.script.as_ref().filter(|_| !self.selection.is_empty()) {
            let core = &lane.domain.core;
            snapshot.selected_unit_abilities.extend(
                snapshot
                    .script_units
                    .units
                    .iter()
                    .filter(|face| self.selection.contains(face.entity))
                    .filter_map(|face| {
                        let abilities = crate::world_state::unit_abilities_face(core, face.handle);
                        (!abilities.is_empty()).then_some((face.handle, abilities))
                    }),
            );
        }
        snapshot
    }

    /// 对局相机状态读面（CAM-W 刀 2026-12-12）：脚本车道在场＝执行域
    /// `CameraState`（E-0323 C1/C5 承载——域值/球坐标 eye/target 的单一
    /// 数据源）；`None`＝车道缺席（渲染侧保持既有承载，不猜缺省）。
    /// 纯读——补间到期回写未接线（CAM-EV 消费移交面），本面直读当前值。
    pub fn camera_state(&self) -> Option<&crate::world_runtime::camera_fog::CameraState> {
        self.script
            .as_ref()
            .map(|lane| &lane.domain.core.camera_fog().camera)
    }

    /// Snapshot of the script effects available to the world renderer.
    pub fn script_effects(&self) -> Option<&crate::world_runtime::fx_env::effect::EffectManager> {
        self.script.as_ref().map(|lane| &lane.domain.core.fx_env().effects)
    }

    /// Current terrain distance fog slots from the same script lane as the camera.
    pub fn terrain_fog_state(&self) -> Option<&crate::world_runtime::camera_fog::TerrainFogState> {
        self.script
            .as_ref()
            .map(|lane| &lane.domain.core.camera_fog().terrain_fog)
    }

    /// 对局相机地面 z 采样器接线（CAM-RIDE 刀 2026-12-12：九点核
    /// `FUN_6f341a70` 尾段 out.z=Σw·h/Σw 的采样器站 FUN_6f76fab0 结构在档
    /// ——e0323 增补节 ⑤；实现=产品地形面显式供给，引擎全局采样器当前值
    /// =运行期事实沿留）。车道缺席=如实 false（headless 既有契约保持）。
    pub fn set_camera_ground_z(
        &mut self,
        f: std::sync::Arc<crate::world_runtime::camera_fog::GroundZFn>,
    ) -> bool {
        match self.script.as_mut() {
            Some(lane) => {
                lane.domain.core.camera_fog_mut().camera.ground_z =
                    Some(crate::world_runtime::camera_fog::camera::GroundZSampler(f));
                true
            }
            None => false,
        }
    }

    /// 对局相机场写入（CAM-PANO 刀 2026-12-13 承载面＝SetCameraField native
    /// 同形——E-0323 C1 `set_field` 语义：度入弧出、钳位表、`|dur|<0.001`
    /// 立即；字段表/钳位界见 `clamp_camera_field`。车道缺席=如实 false）。

    /// 相机平移目标（HUD-MINIMAP-CLICK-W R345 命中域下游＝小地图点击
    /// 世界坐标消费；`camera.pan_to`＝PanCameraTo 产品面 FUN_6f344420
    /// 定速 3000 u/s——车道缺席=如实 false）。
    pub fn camera_pan_to(&mut self, x: f32, y: f32) -> bool {
        match self.script.as_mut() {
            Some(lane) => {
                lane.domain.core.camera_fog_mut().camera.pan_to(x, y, None);
                true
            }
            None => false,
        }
    }
    pub fn camera_set_field(&mut self, field: u32, raw_val: f32, dur: f32, is_deg: bool) -> bool {
        match self.script.as_mut() {
            Some(lane) => {
                lane.domain
                    .core
                    .camera_fog_mut()
                    .camera
                    .set_field(field, raw_val, dur, is_deg);
                true
            }
            None => false,
        }
    }

    /// 键盘方向键滚动位移施加（CAM-KEYSCROLL-EV R453 契约 3 消费·写码窗
    /// R454）：`(dx, dy)`＝本帧轴速度分量和 × 因子 × dt（[`camstate::
    /// key_scroll`] `KeyScrollState::frame_step` 产物），直写相机目标点
    /// `target_pos`（+0x1a4 域值态机单一源）；边界钳制与地面 z 合成在读面
    /// `tick_target_position` 既有链自动生效（boundary 显式域）。车道缺席
    /// ＝如实 false。
    pub fn camera_scroll_step(&mut self, dx: f32, dy: f32) -> bool {
        match self.script.as_mut() {
            Some(lane) => {
                let cam = &mut lane.domain.core.camera_fog_mut().camera;
                cam.target_pos[0] += dx;
                cam.target_pos[1] += dy;
                true
            }
            None => false,
        }
    }

    /// 对局相机 tick（CAM-TWEEN 刀 2026-12-12 补间推进＋CAM-TICK 刀
    /// 2026-12-12 扩展＝CAM-EV3 ①③④ 接线）：`dt_sec` 显式供给——原版
    /// 推进体 `FUN_6f11f280` 的 delta 精确帧位=沿留㊀（本域=显式输入非
    /// 引擎语义断言）。序＝字段补间推进→旋转角补间（+0x4ac 软加）→噪声
    /// 发生器各推一步（使能门内；每 tick 一次）。车道缺席=零推进（返回
    /// false 如实）。
    pub fn camera_step_dt(&mut self, dt_sec: f32) -> bool {
        match self.script.as_mut() {
            Some(lane) => {
                let cam = &mut lane.domain.core.camera_fog_mut().camera;
                cam.step_tweens(dt_sec);
                cam.step_rotate(dt_sec);
                cam.step_noise();
                true
            }
            None => false,
        }
    }

    /// 小地图迷雾查询面（MINIMAP-CONTENT-W 2026-12-22：E-0259 事实④ 小地图
    /// 渲染抑制站 `FUN_6f76d270` 的查询侧供给）。返回 `(fog_enabled, state)`
    /// ——`fog_enabled`＝网格 `FogEnable` 开关读数（关＝`FUN_6f76d270` 不查
    /// 询臂），`state`＝`FUN_6f1c3010` 查询值（4=可见）。车道缺席＝`None`
    /// 如实（内容侧 `GridAbsent`）。**车道迷雾写核零生产写方**（视野累加链
    /// `FUN_6f233e90` 未接线）＝查询值如实反映零写网格。
    pub fn minimap_fog_state_at(&self, x: f32, y: f32, slot: i32) -> Option<(bool, u32)> {
        let lane = self.script.as_ref()?;
        let fog = &lane.domain.core.camera_fog().fog_map;
        Some((fog.fog_enabled, fog.query_world_state(x, y, slot)))
    }

    /// 小地图迷雾网格只读（视口覆盖框/组点查询共用；车道缺席＝None 如实）。
    pub fn minimap_fog_grid(&self) -> Option<&crate::world_runtime::camera_fog::FogOfWarGrid> {
        self.script
            .as_ref()
            .map(|lane| &lane.domain.core.camera_fog().fog_map)
    }

    /// 小地图 ping 环投影（E-0259 事实⑥ `PingMinimap`/`PingMinimapEx` native
    /// →16 槽环产品承载现读；车道缺席＝空面）。
    pub fn minimap_ping_ring(
        &self,
    ) -> Vec<crate::world_runtime::misc_ui_flow::world_aux::MinimapPing> {
        self.script
            .as_ref()
            .map(|lane| lane.domain.core.misc_ui_flow.minimap.ring.clone())
            .unwrap_or_default()
    }

    /// 脚本英雄句柄集（E-0308 `UnitRecord::hero` 在册活性集投影；小地图英
    /// 雄标记消费——MINIMAP-CONTENT-W 2026-12-22）。车道缺席＝空集。
    pub fn script_hero_handles(&self) -> std::collections::BTreeSet<i32> {
        self.script
            .as_ref()
            .map(|lane| {
                lane.domain
                    .core
                    .units()
                    .iter()
                    .filter(|(_, rec)| !rec.removed && rec.hero.is_some())
                    .map(|(&h, _)| h)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// 脚本单位实体在活性集内的存在性（句柄↔锚比对——tick_exec 既有读面
    /// 零新访问器；removed 旗行=活性集口径，E-0253 注记二）。
    fn script_unit_active(&self, id: crate::world_entities::EntityId) -> bool {
        let Some(lane) = self.script.as_ref() else {
            return false;
        };
        let core = &lane.domain.core;
        core.units()
            .iter()
            .any(|(&h, rec)| !rec.removed && core.world_entity_of(h) == Some(id))
    }

    /// 本地选择模型：单选一实体（存在性门=前置快照 doo 实体仓 **或**
    /// 车道脚本单位活性集；未装配/未命中返回 false）。**模型层簿记**——
    /// 不编码 0x16/0x17、不映射引擎选择状态（数组域未逐句，E-0210 未决④）。
    /// 此接口保留数值 ID 入口的前置实体优先顺序。脚本选择通过自己的选表
    /// 同步并标记来源，避免同号脚本单位被解析成前置实体。
    pub fn select_entity(&mut self, id: crate::world_entities::EntityId) -> bool {
        let exists = self
            .prelude
            .as_ref()
            .is_some_and(|p| p.entities.instance(id).is_some())
            || self.script_unit_active(id);
        if exists {
            self.selection.select_only(id);
        }
        exists
    }

    /// 选择模型清空（模型层）。
    pub fn clear_selection(&mut self) {
        self.selection.clear();
    }

    /// 选择模型只读（模型层快照）。
    pub fn selection(&self) -> &crate::world_state::SelectionModel {
        &self.selection
    }

    /// 酒馆售表登记（txt 定义档解析面×售卖能力登记面接线；DOTA-CMDBAR2-W
    /// 2026-12-18——E-0323 OPENING-A 摘要 L130–L141 值形钉值×
    /// `TickExecCore::register_sell_ability` 既有产品面单一源接线；装载方
    /// ＝purchase.rs 头注指名的「HUD 命令卡窗/宿主」＝本面）。扫描活性脚本
    /// 单位：`unit_id` 四字 ASCII→表查 `Sellunits`→按句柄登记/覆盖
    /// （幂等）。**返回登记数**（表查命中＝有 `Sellunits` 行的活性单位）。
    /// 车道缺席＝0 如实。
    pub fn register_sell_tables(&mut self, table: &crate::objtxt::TxtObjectTable) -> usize {
        let Some(lane) = self.script.as_mut() else {
            return 0;
        };
        let core = &mut lane.domain.core;
        let mut registered = 0usize;
        let handles: Vec<i32> = core
            .units()
            .iter()
            .filter(|(_, rec)| !rec.removed)
            .map(|(h, _)| *h)
            .collect();
        for handle in handles {
            let Some(rec) = core.units.get(&handle) else {
                continue;
            };
            let b = rec.unit_id.to_be_bytes();
            let id = String::from_utf8_lossy(&b).to_string();
            let Some(sell) = table.sell_table(&id) else {
                continue;
            };
            core.register_sell_ability(crate::script_runtime::tick_exec::SellUnitsAbility {
                owner: handle,
                sell_table: sell,
            });
            registered += 1;
        }
        registered
    }

    /// Register stock for live units using the Profile supplied at load time.
    pub fn register_loaded_sell_tables(&mut self) -> usize {
        if let Some(table) = self.txt_tables.clone() {
            self.register_sell_tables(&table)
        } else {
            0
        }
    }

    /// 选集实体的售卖能力查取（HUD 命令卡数据面；实体→脚本单位句柄→
    /// 登记表）。非脚本实体/未登记＝None 如实。
    pub fn sell_ability_for_entity(
        &self,
        id: crate::world_entities::EntityId,
    ) -> Option<crate::script_runtime::tick_exec::SellUnitsAbility> {
        let lane = self.script.as_ref()?;
        let core = &lane.domain.core;
        core.units()
            .iter()
            .find(|(&h, rec)| !rec.removed && core.world_entity_of(h) == Some(id))
            .and_then(|(h, _)| core.sell_ability(*h).cloned())
    }

    /// txt 定义档合并表装载（DOTA-CMDBAR3-W：图标 Art 查取数据源；调用方
    /// 组装＝六种族 txt 覆盖序逐档＋地图包覆盖档后覆写——装载序真值序＝
    /// 沿留④）。幂等覆盖。
    pub fn set_txt_tables(&mut self, table: crate::objtxt::TxtObjectTable) {
        self.txt_tables = Some(std::sync::Arc::new(table));
        self.refresh_unit_name_profile();
    }

    /// txt 合并表只读（HUD 命令格图标 Art 查取面；未装载＝None 如实）。
    pub fn txt_tables(&self) -> Option<&crate::objtxt::TxtObjectTable> {
        self.txt_tables.as_deref()
    }

    /// 单位对象库供给（SELINFO-PORTRAIT-W：`world_state` 选中对象字段面
    /// 解析域；`assemble_prelude` 同一 `db` 输入的 Arc 转装——调用方在
    /// 装配后供给，零新增装载阶段）。幂等覆盖。
    pub fn set_unit_obj_db(&mut self, db: std::sync::Arc<crate::objdb::UnitObjDb>) {
        self.unit_obj_db = Some(db);
        self.refresh_unit_name_profile();
    }

    /// 单位对象库只读（选中对象字段面解析域；未供给＝None 如实）。
    pub fn unit_obj_db(&self) -> Option<&crate::objdb::UnitObjDb> {
        self.unit_obj_db.as_deref()
    }

    fn refresh_unit_name_profile(&mut self) {
        if let Some(lane) = self.script.as_mut() {
            lane.domain.core.unit_name_profile =
                self.unit_obj_db.clone().zip(self.txt_tables.clone());
        }
    }

    /// 能力对象库供给（CMD-CARD-W 2026-12-22：通用命令卡按钮域解析域）。
    /// 幂等覆盖。
    pub fn set_ability_db(&mut self, db: std::sync::Arc<crate::objability::AbilityObjDb>) {
        self.ability_db = Some(db);
    }

    /// 能力对象库只读（通用命令卡按钮域解析域；未供给＝None 如实）。
    pub fn ability_db(&self) -> Option<&crate::objability::AbilityObjDb> {
        self.ability_db.as_deref()
    }

    /// 能力 Profile txt 并档供给（CMD-CARD-W：Func/Strings 八族 merge 表）。
    /// 幂等覆盖。
    pub fn set_ability_profile(&mut self, table: crate::objtxt::TxtObjectTable) {
        self.ability_profile = Some(table);
    }

    /// 能力 Profile txt 只读（未装载＝None 如实）。
    pub fn ability_profile(&self) -> Option<&crate::objtxt::TxtObjectTable> {
        self.ability_profile.as_ref()
    }

    /// 选集实体的按钮图标 Art 路径查取（DOTA-CMDBAR3-W per-cell 图标面）：
    /// 实体→脚本句柄 `unit_id`→txt 合并表 `Art` 键。缺席＝None（调用方＝
    /// DefaultButton 兜底承载——B4k 兜底链在档 join）。
    pub fn sell_icon_art_for_entity(&self, id: crate::world_entities::EntityId) -> Option<String> {
        let lane = self.script.as_ref()?;
        let core = &lane.domain.core;
        let (&h, _) = core
            .units()
            .iter()
            .find(|(&h, rec)| !rec.removed && core.world_entity_of(h) == Some(id))?;
        let b = core.units.get(&h)?.unit_id.to_be_bytes();
        let id_str = String::from_utf8_lossy(&b).to_string();
        self.txt_tables
            .as_ref()
            .and_then(|t| t.art(&id_str).map(String::from))
    }

    /// 命令格点击→购买订单（DOTA-CMDBAR3-W 沿留②接线·R532）：所选实体
    /// （酒馆）→脚本句柄（已登记售表门）→[`TickExecDomain::execute_purchase`]
    /// 产品包装（purchase.rs 头注指名「按钮动作入口」上游面兑现）。门/旗＝
    /// `PurchaseRequest::new` 缺省放行形；单价＝[`unit_cost_from_table`] 语料
    /// 承载（`Goldcost`/`Lumbercost` 读侧；引擎取价体 `FUN_6f3e54f0` 数据源
    /// 未证＝沿留）；买家槽＝`map_host().local_slot`（None＝引擎
    /// `local_14==0` 早退面如实）。非脚本实体/未登记售表＝None＝零订单。
    pub fn purchase_for_entity(
        &mut self,
        id: crate::world_entities::EntityId,
        unit_id: i32,
    ) -> Option<crate::script_runtime::tick_exec::PurchaseReport> {
        use crate::script_runtime::tick_exec::{PurchasePrices, PurchaseRequest};
        let lane = self.script.as_mut()?;
        let core = &lane.domain.core;
        let handle = core
            .units()
            .iter()
            .find(|(&h, rec)| !rec.removed && core.world_entity_of(h) == Some(id))
            .map(|(h, _)| *h)?;
        if core.sell_ability(handle).is_none() {
            return None;
        }
        let id_str = String::from_utf8_lossy(&unit_id.to_be_bytes()).to_string();
        let (gold, lumber) = unit_cost_from_table(self.txt_tables.as_deref(), &id_str);
        let mut request = PurchaseRequest::new(handle, unit_id, 0);
        request.buyer_slot = core.map_host().local_slot;
        request.prices = PurchasePrices { gold, lumber };
        Some(lane.execute_purchase(&request, &mut self.selection))
    }

    // ── 前置快照接缝（世界初始化前的静态审计面） ─────────────────────

    /// 装配对局前置快照（[`crate::world_prelude::assemble`] 单一源；幂等重装）：
    /// 地图快照+实体快照+镜头初值/地图尺寸+输入链在档审计。
    ///
    /// 库侧输入（`db`=对象库、`families`=造物/装饰族带）由调用方供给——标准
    /// 带装载依赖安装根语料（[`crate::objdb::EffectChain`]），链本体不持有
    /// 环境。快照是**只读审计面**：不推进相位机/时钟/实体行为（实体≠可操作
    /// 单位，[`crate::world_prelude::EntitySnapshot::is_operational_units`]）。
    ///
    /// 同一站兼运动链装配期挂接的速度源供给（对象库→`umvs` 速度表，经
    /// [`Self::install_unit_object_db`]）与 SLK `init 块` 类型表供给
    /// （[`Self::install_unit_init_table`]，E-0336 EV6 面⑤ C-EV6-5 沿留⑤接线）：
    /// 库侧输入在此交给链，运动链/创建站载荷真值随之就位——不新增供给阶段。
    pub fn assemble_prelude(&mut self, db: &UnitObjDb, families: &DooFamilyBands) -> &WorldPrelude {
        self.install_unit_object_db(db);
        let mut init = crate::world_runtime::unit_anim::init_slk::UnitInitTable::from_objdb(db);
        if let Some(abilities) = self.ability_db() {
            init.bind_root_abilities(db, abilities);
        }
        self.install_unit_init_table(init);
        self.prelude = Some(crate::world_prelude::assemble(&self.session, db, families));
        self.prelude.as_ref().expect("刚装配")
    }

    /// 安装真实 SLK `init 块` 类型表供给面（E-0336 增补（UANIM-EV6）面⑤ C-EV6-5；消费注记五
    /// 沿留⑤接线，2026-12-09 UNIT-ATTR-AEGM-W）：幂等覆盖——车道在场即刻绑定到当前执行域，
    /// 未在场存链级待 [`Self::install_script_lane`] 自动装入（不随旧域重置丢失，
    /// `ai_script_source` 先例）。
    pub fn install_unit_init_table(
        &mut self,
        table: crate::world_runtime::unit_anim::init_slk::UnitInitTable,
    ) {
        if let Some(lane) = self.script.as_mut() {
            lane.domain.core.install_unit_init_table(table.clone());
        }
        self.unit_init_table_supply = Some(table);
    }

    /// 已安装的 SLK `init 块` 类型表只读视图（链级供给面；`None`=未供给）。
    pub fn unit_init_table(
        &self,
    ) -> Option<&crate::world_runtime::unit_anim::init_slk::UnitInitTable> {
        self.unit_init_table_supply.as_ref()
    }

    /// 安装单位售卖库存默认值供给面（`UnitBalance.slk` `StockMax`/
    /// `StockRegen`/`StockStart` → 单位类型 fourCC）。幂等覆盖：车道在场
    /// 即刻绑定到当前执行域，未在场存链级待 `install_script_lane` 自动装入。
    pub fn install_unit_stock_defaults(
        &mut self,
        defaults: BTreeMap<u32, crate::script_runtime::tick_exec::SellStockDefaults>,
    ) {
        if let Some(lane) = self.script.as_mut() {
            for (&unit_id, &value) in &defaults {
                lane.domain.core.set_unit_stock_default(unit_id, value);
            }
        }
        self.unit_stock_defaults_supply = defaults;
    }

    /// 已安装的单位售卖库存默认值只读视图。
    pub fn unit_stock_defaults(
        &self,
    ) -> &BTreeMap<u32, crate::script_runtime::tick_exec::SellStockDefaults> {
        &self.unit_stock_defaults_supply
    }

    /// 安装英雄初始状态对象数据表供给面（E-0308 Q1/Q5）：幂等覆盖，车道在
    /// 场即刻绑定到当前执行域，未在场存链级待 `install_script_lane` 自动装入。
    pub fn install_hero_setup_table(
        &mut self,
        table: crate::world_runtime::hero::setup::HeroSetupTable,
    ) {
        if let Some(lane) = self.script.as_mut() {
            lane.domain.core.install_hero_setup_table(table.clone());
        }
        self.hero_setup_table_supply = Some(table);
    }

    /// 已安装的英雄初始状态对象数据表只读视图。
    pub fn hero_setup_table(
        &self,
    ) -> Option<&crate::world_runtime::hero::setup::HeroSetupTable> {
        self.hero_setup_table_supply.as_ref()
    }

    /// 安装槽记录带供给面（E-0342 `FUN_6f282510` 槽状态装填）：幂等覆盖，
    /// 车道在场即刻投影到当前执行域（[`crate::script_runtime::tick_exec::TickExecCore::apply_slot_record_band`]），
    /// 未在场存链级待 [`Self::install_script_lane`] 自动装入。
    ///
    /// 供给来源须为有证据的槽记录带（NGS/CTeamSetup 9B 记录带 + 槽序数组 +
    /// 玩家关联查表）；本地入口 `PlayHandoff`/`LoadSession` 目前不携带该记录，
    /// 不得用本地玩家句柄、地图玩家数或会话 PLAYING 代填（见 E-0342 增补
    /// D/G 产品注记）。
    pub fn install_slot_record_band(
        &mut self,
        band: crate::script_runtime::tick_exec::SlotRecordBand,
    ) {
        if let Some(lane) = self.script.as_mut() {
            lane.domain.core.apply_slot_record_band(&band);
        }
        self.slot_record_band_supply = Some(band);
    }

    /// 已安装的槽记录带只读视图（链级供给面；`None`＝未供给）。
    pub fn slot_record_band(&self) -> Option<&crate::script_runtime::tick_exec::SlotRecordBand> {
        self.slot_record_band_supply.as_ref()
    }

    /// 前置快照（None=未装配）。
    pub fn prelude(&self) -> Option<&WorldPrelude> {
        self.prelude.as_ref()
    }

    // ── 可玩性审计 ───────────────────────────────────────────────────

    /// 缺口审计（「离真正可玩还缺哪些输入和模拟组件」；登记单一源=
    /// [`world_events::consumers_for`]，本链零复制）。
    pub fn playability(&self) -> PlayabilityAudit {
        PlayabilityAudit {
            game_tick_consumers: world_events::consumers_for(crate::worldclock::key::GAME_TICK),
            missing_inputs: MISSING_INPUTS,
        }
    }
}
/// 合并表取价纯核（DOTA-CMDBAR3-W 沿留②取价面·R532）：`Goldcost`/
/// `Lumbercost` 键值 → i32（trim；缺席/非数值＝0）。引擎取价体
/// `FUN_6f3e54f0` 数据源未证＝本面显式语料承载（DotA 十二售出 id 图档无
/// 两键＝(0,0)），非引擎链转录。
pub fn unit_cost_from_table(table: Option<&crate::objtxt::TxtObjectTable>, id: &str) -> (i32, i32) {
    let cost = |key: &str| -> i32 {
        table
            .and_then(|t| t.get(id, key))
            .and_then(|v| v.trim().parse::<i32>().ok())
            .unwrap_or(0)
    };
    (cost("Goldcost"), cost("Lumbercost"))
}
/// 会话地形摘要→地图域矩形输入（E-0250 增补五 C11：宽高＋w3e 头部原点位型
/// →地形点表首／末记录角坐标 `T(n)=128·(n−256)`）。对账站三处共用；无地形
/// ＝`None`（挂接面不供给，审计行明示）。
fn terrain_rect_input(
    terrain: Option<crate::game_session::TerrainInfo>,
) -> Option<crate::world_runtime::motion_mapdomain::TerrainRectInput> {
    terrain.map(|t| {
        crate::world_runtime::motion_mapdomain::TerrainRectInput::from_bits(
            t.width, t.height, t.origin,
        )
    })
}

/// SessionHost → WorldTickHost 桥（会话站外域调用路由到 tick 宿主钩；
/// tick_runtime 内部桥的同形转发，本链侧公开站面需要一份）。
impl std::fmt::Debug for WorldEntryChain {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WorldEntryChain")
            .field("session", &self.session)
            .field("world", &self.world)
            .field("ticks", &self.ticks)
            .field("input", &self.input.ledger().len())
            .field("chain", &self.chain.len())
            .field("pump", &"(观察者对不承 Debug)")
            .field("last_drive", &self.last_drive)
            .field("chain_pump_errors", &self.chain_pump_errors)
            .field("prelude", &self.prelude.is_some())
            .field("script", &self.script.is_some())
            .field("script_ticks", &self.script_ticks.len())
            .field("motion_wire", &self.motion_wire_audit())
            .finish()
    }
}

// ── 子模块注记：WorldEntryChain 的脚本通道、相位迁移、GameTick 推进（含帧内 host 桥）、UI 树逐帧走查与输入接缝以分文件 impl 承载；契约类型、链结构体、HUD/选择/序曲投影留根 ──
mod commands;
mod drive;
mod frame_host_gate;
mod frame_walk;
#[cfg(feature = "render")]
pub(crate) use frame_walk::viewport_quad;
mod hover;
pub mod local_ready;
pub mod local_start;
mod mouse_dispatch;
mod phase;
mod pick;
mod scene_sync;
mod script;

#[cfg(test)]
mod tests;

pub use crate::world_entry::frame_host_gate::{
    anchors as frame_host_gate_anchors, FrameHostGateEvent, FrameHostGateState, FIXED_STEP_5F,
    SLOT_SITE_SCAN,
};
pub use crate::world_entry::frame_walk::attach_site as root_attach_site;
pub use crate::world_entry::hover::{HoverJournalEvent, WorldFrameHoverState};
pub use crate::world_entry::mouse_dispatch::{
    mouse_hit_walk, FrameTailEvent, FrameTailMouseState, MouseHitEvent,
};
pub use crate::world_entry::pick::{project_world_to_screen, PICK_RADIUS_PX};
pub use crate::world_entry::scene_sync::{
    SceneBatchSyncState, SceneSyncEvent, SceneSyncKind, PENDING_CONSUMERS_RESIDUAL,
};
