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
//!   [`crate::session_runtime`] 槽位选址）。**触发源未证**（E-0231 新沿留：回调
//!   所属 CNetEvent 类名未定）——显式注入不自治，与 live_state 观测门同纪律；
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
//!   经既有 WorldTickHost 钩显式供给（写方未证=E-0231 未决⑧）。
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
//!    链级显式动作（原版站内极性=asm 定谳，per-caller 极性未证不自动接线）。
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
    "开跑站 FUN_6f310900 触发源：已闭合=记录流 0x1c GameReady（类键 0x4009007f）；net_event_playing 保留为同站显式注入面",
    "命令缓冲信用：记录链到达节奏=引擎外域（事实H 闭环；供给=WorldTickHost::command_chain_step）",
    "Phase::Live：外部观测注入纪律（live_state；E-0206 断点+E-0104 判据证伪）——本链不经世界态映射；记录流路=0x1b GameStart+启动成功+UI 已建+[0x610] latch 门",
    "世界模拟本体（E-0231 未决①）：GameTick 消费方未开——无单位/规则行为",
    "观察者读数：分发体门（FUN_6f30df40/6f30e060/6f249330——ae 定谳语义）+Save 臂读数（FUN_6f30e090 可存档门等五钩）=引擎外域显式供给；fire→站/Save 臂链均已解禁接线（事实L+e0231ad），发送者 0xff=UI 本地支不调站；0x80303 GameEvent 消费方未建模",
    "定时器域读数与注册面：四族结构/最小堆/fire 形状已建模（事实J 刀11）——[timer+0x4c] 暂停位与 +0x48 值源=WorldTickHost 读数、节点注册面（TimerCreate 带）未开=模型输入；族2/3/4 业务身份未开零行为",
    "JASS tick 执行：链级已接线（ScriptLane 执行域车道——GameTick→门→四步→族1 fire→分发站→点火→动作环→帧栈真实执行，E-0231 事实G/J/K+E-0211 增补P/Q 消费；无独立执行站=事实K 定谳承载）；条件评估受 E-0211 P②/P③ 约束（boolexpr 子树求值体/kind↔ctor 映射未闭——触发器带条件在档时结构化停，双 kind 字段=显式输入）；native 覆盖面=触发器域+Timer 五体+GetHandleId 恒等，其余一律 Unsupported{fn_va} 禁静默；TimerGetElapsed 计算体 FUN_6f2148d0 未逐=结构化拒；车道读数 now/gate/paused=WorldTickHost 显式供给（+0x48 值源写方未证=未决⑧）",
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

/// 记录流 join 参数接缝（0x10/0x15 站体入参；事件 +0x34/+0x18/+0x19 布局
/// 未证——调用方显式供给，缺失=结构化拒）。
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
    /// 载荷<4 字节（kind 缺席——解析失败站形，不回调）。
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
    /// 脚本执行车道（None=未安装——GameTick 走 tick_runtime 形状面）。
    script: Option<ScriptLane>,
    /// AI 三文件编译单元供给面（E-0330 G12；宿主按 E-0130 生效覆盖序装入，
    /// 脚本车道重装时自动绑定到新执行域 `ai_drive`，不随旧域重置而丢失）。
    ai_script_source: Option<std::sync::Arc<dyn AiScriptUnitSource + Send + Sync>>,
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
}

impl WorldEntryChain {
    /// 采纳一个已装载会话（`LoadSession` 产物；`slots`/`local_slot_0610` 语义=
    /// [`WorldRuntime::new`]——玩家表长未证=调用方给定，slot 0=env 同体记录）。
    ///
    /// 构造时施加 **CNetData ctor 速度初值 1/1**（事实I①：FUN_6f3011e0 位点
    /// 0x6f301482/8c；callers=boot 段网络会话初始化 FUN_6f30fb20——env 构造
    /// 先于一切走时）。[`crate::worldclock::WorldClock`] 默认=CRT 零初值，本处
    /// 按 ctor 位形校正；如需非 1/1 档位，用 [`WorldEntryChain::world_mut`]
    /// 显式改写（setter 面=事实I② clamp(1..8)/(1..2)）。
    pub fn new(session: GameSession, slots: NonZeroUsize, local_slot_0610: i32) -> Self {
        let mut world = WorldRuntime::new(slots, local_slot_0610);
        world.clock.speed_num_22b4 = 1;
        world.clock.speed_den_22b8 = 1;
        // 命令泵默认门读数=正常对局带（[env+0x2a8]==0——封锁位非零才拦
        // {0x01,0x02,0x06}；装载/封锁期由调用方显式改写）。
        let mut pump = CommandPump::new(crate::netcmd::PumpMode::Gated);
        pump.set_gate_env(GateEnv {
            idle: true,
            ..GateEnv::default()
        });
        // 观察者成员订阅（刀9 解禁：泵 fire→观察者对=FUN_6f30ada0 产品面
        // 同步收集；站体施加=帧尾路由）。成员位形未证（沿留 1）——产品面选
        // MemberB（this+0x10）注记；handled 位恒不拦截。
        let observer_pending = std::rc::Rc::new(std::cell::RefCell::new(
            crate::cmd_observer::PauseFamilyPending::default(),
        ));
        pump.observers_mut().subscribe(
            crate::netcmd::ObserverSlot::MemberB,
            Box::new(crate::netcmd::SharedObserver(std::rc::Rc::clone(
                &observer_pending,
            ))),
        );
        // 单位命令消费带（MemberA=观察者对 +4 成员位；FUN_6f30ada0 两成员
        // 恒皆调——与 MemberB 站族并存；成员位形=E-0284 增补二 G6 销案：
        // +4/+0x10 内嵌 CObserver vt+0x10 虚调〔E-0231 增补af 互证〕）。
        let unit_order_band = std::rc::Rc::new(std::cell::RefCell::new(
            crate::world_runtime::motion_chain::UnitOrderBandPending::default(),
        ));
        pump.observers_mut().subscribe(
            crate::netcmd::ObserverSlot::MemberA,
            Box::new(crate::netcmd::SharedObserver(std::rc::Rc::clone(
                &unit_order_band,
            ))),
        );
        // 单位行走运行时（增补六 C18）；位置读穿源与其共享同一实例（C20）。
        let unit_walk = std::rc::Rc::new(std::cell::RefCell::new(
            crate::world_runtime::motion_walk::UnitWalkRuntime::new(),
        ));
        let unit_walk_source: std::rc::Rc<
            dyn crate::script_runtime::tick_exec::UnitPositionSource,
        > = std::rc::Rc::new(crate::world_runtime::motion_walk::WalkPositionSource(
            std::rc::Rc::clone(&unit_walk),
        ));
        WorldEntryChain {
            unit_commands: crate::world_runtime::motion_chain::UnitCommandRuntime::new(),
            unit_order_band,
            motion_wire: crate::world_runtime::motion_wire::MotionWireState::default(),
            unit_walk,
            unit_walk_source,
            session,
            world,
            ticks: TickRuntime::new(),
            input: InputCommandBus::new(),
            chain: CommandRecordChain::new(),
            pump,
            sender_map: BTreeMap::new(),
            last_drive: None,
            chain_pump_errors: 0,
            observer_pending,
            prelude: None,
            selection: crate::world_state::SelectionModel::default(),
            script: None,
            ai_script_source: None,
            script_ticks: Vec::new(),
            chain_routes: Vec::new(),
            in_game_0610: 0,
            world_start_requests: Vec::new(),
            chain_join: None,
            state_tag_reading: None,
        }
    }

    // ── 部件访问面（显式输入与审计单一出口） ──────────────────────────

    pub fn session(&self) -> &GameSession {
        &self.session
    }

    pub fn session_mut(&mut self) -> &mut GameSession {
        &mut self.session
    }

    pub fn world(&self) -> &WorldRuntime {
        &self.world
    }

    pub fn world_mut(&mut self) -> &mut WorldRuntime {
        &mut self.world
    }

    pub fn ticks(&self) -> &TickRuntime {
        &self.ticks
    }

    // ── 消费者生命周期/暂停旗标层（链级收口面，刀8；持久源单一，见模块头
    //    边界 7——帧内草稿不外露可变访问） ──────────────────────────────

    /// 三键 handler 注册站 `FUN_6f3551a0`（ECX!=0 支：三连 FUN_6f30ed20；
    /// 原版 callers=会话生命周期编排 FUN_6f1c1f20/终止提交 FUN_6f1c2a10/
    /// 暂停·ESC 恢复 UI 站 FUN_6f284b10/6f284c60——per-caller 站内极性未证
    /// 〔仅 UI 站=重挂已定谳〕，故**不自动接线**，本面=显式动作）。
    /// 注册后三事件进各自下游（事实G）：GameTick→定时器管理器域 tap、
    /// Idle/AsyncIdle→CGameUI 闲置累加器域；未注册=事件仍入记录链
    /// （EventDispatched 照发）但零 handler 链边。
    pub fn register_tick_handlers(&mut self) {
        self.ticks.register_tick_handlers();
    }

    /// 三键 handler 注销站（同站 ECX==0 支：FUN_6f30f9a0×3）。
    pub fn unregister_tick_handlers(&mut self) {
        self.ticks.unregister_tick_handlers();
    }

    /// JASS 会话挂点登记（FUN_6f7e3200 双回调，E-0231 事实A 第 11 段；
    /// 重复登记=后到覆盖。执行面=Pending 不承载钩）。
    pub fn set_script_hook(&mut self, hook: crate::tick_runtime::ScriptHook) {
        self.ticks.set_script_hook(hook);
    }

    // ── 脚本执行车道（tick_exec 接线泵刀；见模块头「脚本执行车道接缝」） ──

    /// 安装脚本执行车道：编译产物所有权件入链（装载遍校验=symref 侧表解析，
    /// 失败面结构化透出）+ 新建执行域（native 桥+四域状态+VM 会话域）。
    /// 重复安装=后到覆盖（**执行域状态重置**——已注册触发器/timer/全局表/
    /// AI VM 与驱动注记不迁移，set_script_hook 先例；已通过
    /// [`Self::set_ai_script_source`] 登记的链级 AI 供给面会自动绑定到新执行
    /// 域，避免重装后静默回退为 `ScriptSourceUnavailable`）。安装后 `frame` 的
    /// GameTick 子步走真实执行链（单一定时器管理器域——tick_runtime 形状域不
    /// 双步）。
    pub fn install_script_lane(
        &mut self,
        words: Vec<u32>,
        symbol_names: Vec<String>,
    ) -> Result<(), StreamLoadError> {
        let loaded = load_stream(&words, &|k| symbol_names.get(k as usize).cloned())?;
        let mut domain = TickExecDomain::new();
        // 位置读穿源装配（增补六 C20）：执行域的位置读侧经行走链 provider 现位
        // 作答——与 `unit_walk` 共享同一实例，不存副本。
        domain
            .core
            .set_unit_position_source(Some(std::rc::Rc::clone(&self.unit_walk_source)));
        // AI 三文件编译单元供给面（E-0330 G12）：链级供给随车道装入/重装自动绑定。
        if let Some(source) = &self.ai_script_source {
            domain
                .ai_drive
                .set_source(Box::new(SharedAiScriptSource(std::sync::Arc::clone(
                    source,
                ))));
        }
        // 世界活跃门（E-0330 增补二 §3.3）：本车道执行域在世界建成后才推进，
        // `[0x6fbe4238]∧[+0x3e0]!=0` 恒真——线程定时事件可投递。
        domain.set_ai_world_active(true);
        self.script = Some(ScriptLane {
            words,
            loaded,
            symbol_names,
            domain,
        });
        self.script_ticks.clear();
        Ok(())
    }

    /// 安装 AI 三文件编译单元供给面（E-0330 G12）。
    ///
    /// - 车道尚未安装：保存于链级，待后续 [`Self::install_script_lane`] 自动装入；
    /// - 车道已在场：保存于链级并立即装入当前执行域 `ai_drive`（沿
    ///   `AiThreadDrive::set_source` 语义，迟装不丢在册启动请求）；
    /// - 后续重装车道时沿用当前链级供给面，旧域 AI VM/注记则随车道重置清空。
    pub fn set_ai_script_source(&mut self, source: Box<dyn AiScriptUnitSource + Send + Sync>) {
        let shared: std::sync::Arc<dyn AiScriptUnitSource + Send + Sync> =
            std::sync::Arc::from(source);
        if let Some(lane) = self.script.as_mut() {
            lane.domain
                .ai_drive
                .set_source(Box::new(SharedAiScriptSource(std::sync::Arc::clone(
                    &shared,
                ))));
        }
        self.ai_script_source = Some(shared);
    }

    /// 链级 AI 三文件编译单元供给面是否已安装。
    pub fn ai_script_source_installed(&self) -> bool {
        self.ai_script_source.is_some()
    }

    /// 车道是否已安装。
    pub fn script_lane_installed(&self) -> bool {
        self.script.is_some()
    }

    /// 执行域可变访问（车道未安装=None）。显式输入面（先例=`world_mut`/
    /// `session_mut`）：eval kind 双字段（E-0211 P③——kind↔ctor 映射未闭=
    /// 显式输入）、触发器/timer 对象域对账等宿主侧操作单一出口。
    pub fn script_exec_mut(&mut self) -> Option<&mut TickExecDomain> {
        self.script.as_mut().map(|lane| &mut lane.domain)
    }

    /// 编译产物 symref 侧表（串 id→文本解析用，车道未安装=None）。
    pub fn script_symbols(&self) -> Option<&[String]> {
        self.script
            .as_ref()
            .map(|lane| lane.symbol_names.as_slice())
    }

    /// **config 引导**（引擎形：run_init=true——〈init〉链先行各
    /// [`BOOT_OP_LIMIT`]，E-0211 J3 FUN_6f1e99f0 建 Instance+跑 config 于装载
    /// 核期）。车道未安装=None。引擎在装载核/世界启动编排内自跑——本面=
    /// 显式宿主动作（自动序接线沿留，计划未决⑤）。
    pub fn script_boot_config(&mut self) -> Option<RunOutcome> {
        self.script_run_named(CONFIG_FUNC_NAME, true)
    }

    /// **main 运行**（世界启动期 FUN_6f1ef710，E-0211 J3；run_init=false——
    /// 不重跑 init 链）。车道未安装=None。
    pub fn script_run_main(&mut self) -> Option<RunOutcome> {
        self.script_run_named(MAIN_FUNC_NAME, false)
    }

    /// 按名运行（宿主推进面——arming 函数等；与泵共用执行域会话域〔全局
    /// 表/串堆/native 桥〕，跨泵持久）。车道未安装=None。
    pub fn script_run_named(&mut self, name: &str, run_init: bool) -> Option<RunOutcome> {
        let lane = self.script.as_mut()?;
        let ScriptLane {
            words,
            loaded,
            symbol_names,
            domain,
        } = lane;
        let program = CompiledProgram {
            words,
            loaded,
            symbol_names,
        };
        let outcome = domain.run_named_full(&program, name, run_init, BOOT_OP_LIMIT);
        // 落世界对账（脚本单位进世界单位集的同一站→运动链；装配期挂接接缝）。
        self.wire_motion_units();
        Some(outcome)
    }

    /// 运动链装配期挂接的对账站（见模块头「运动链装配期挂接接缝」）：车道
    /// 活性单位集 ⇄ 运动链⇄单位行走链（[`crate::world_runtime::motion_wire::reconcile`]
    /// 单一源，幂等）；地图域矩形随同供给（会话地形→
    /// [`terrain_rect_input`]，不新增阶段）。车道未装=单位侧零效果（矩形仍
    /// 供给）。调用站三处＝[`Self::script_run_named`] 尾／帧内脚本 tick 钩／
    /// [`Self::frame`] 帧首。
    fn wire_motion_units(&mut self) {
        let Self {
            session,
            script,
            unit_commands,
            motion_wire,
            unit_walk,
            ..
        } = self;
        let terrain = terrain_rect_input(session.terrain());
        if let Some(lane) = script.as_mut() {
            crate::world_runtime::motion_wire::reconcile(
                unit_commands,
                motion_wire,
                &mut lane.domain.core,
                terrain,
                &mut unit_walk.borrow_mut(),
            );
        } else {
            crate::world_runtime::motion_wire::supply_map_domain(unit_commands, terrain);
        }
    }

    /// 对象库供给站（运动链装配期挂接的速度源）：从对象库装配单位速度表
    /// （`umvs` 标准值＋会话对象档 `.w3u` 覆盖，E-0229／E-0250 事实C）并对
    /// 账一次（已挂接而速度未解的单位回填）。[`Self::assemble_prelude`] 在
    /// 同一站供给。对象库未供给时挂接照常，只是速度＝0、订单接收门关（审计
    /// `speed_unresolved` 可见）。幂等重装。
    pub fn install_unit_object_db(&mut self, db: &UnitObjDb) {
        let map = self.session.object_data().loaded(".w3u");
        let speeds = crate::world_runtime::motion_wire::UnitSpeedTable::from_objdb(db, map);
        self.motion_wire.install_speeds(speeds);
        self.wire_motion_units();
    }

    /// 最近一次 `frame` 的逐子步执行报告（车道侧审计面——fires/dispatch/
    /// 动作帧栈执行明细；每帧整体替换。journal 侧=[`crate::tick_runtime::
    /// JournalOp::ScriptTick`] 摘要）。
    pub fn last_script_ticks(&self) -> &[TickExecReport] {
        &self.script_ticks
    }

    /// 暂停旗标层翻转 `FUN_6f30eb20`（`[env+0x22bc] = ([env+0x22bc]==0)`；
    /// 与状态机并行的另一层，E-0213 面二/E-0231 勘正③——只阻断预算累加，
    /// turn 消耗与 GAME_STATE 不受此旗标影响）。
    ///
    /// **持久源单一**：翻转按 `world.clock`（帧间持久副本）计算——`ticks`
    /// 侧 clock 是 `drive_tick` 帧内草稿，直写会被下帧入口对齐冲掉且草稿
    /// 滞后时极性错误；journal 落档+草稿对齐由 [`crate::tick_runtime::
    /// TickRuntime::apply_pause_flag`] 承载。
    pub fn flip_pause_flag(&mut self) {
        let before = self.world.clock.paused_22bc;
        let after = i32::from(before == 0);
        self.world.clock.paused_22bc = after;
        self.ticks.apply_pause_flag(before, after);
    }

    /// 暂停旗标读取（FUN_6f30e3c0 对应面；持久源读数）。
    pub fn pause_flag(&self) -> i32 {
        self.world.clock.paused_22bc
    }

    /// tick journal 清理（长跑压面；时钟域/记录/consumers 状态不动）。
    pub fn clear_tick_journal(&mut self) {
        self.ticks.clear_journal();
    }

    pub fn input_bus(&self) -> &InputCommandBus {
        &self.input
    }

    pub fn input_bus_mut(&mut self) -> &mut InputCommandBus {
        &mut self.input
    }

    /// HUD 消费面（既有 [`GameSession::hud_snapshot`] 只读透传——HUD/预览侧
    /// 不必持有会话本体）。
    pub fn hud_snapshot(&self) -> HudSnapshot {
        self.session.hud_snapshot()
    }

    // ── 状态链投影 ───────────────────────────────────────────────────

    /// 入口链相位（两域派生只读；见模块头状态链图）。世界编排与走时门的先后
    /// 投影沿 world_runtime 口径（初始化优先排序，不声称序）。
    pub fn chain_phase(&self) -> ChainPhase {
        match self.session.phase() {
            Phase::Glue | Phase::Loading => ChainPhase::Loading,
            Phase::WaitWorld | Phase::Live => match self.world.phase() {
                WorldPhase::WaitWorld => ChainPhase::WaitWorld,
                WorldPhase::WorldInitialized => ChainPhase::WorldInitialized,
                WorldPhase::Playing => ChainPhase::Playing,
                WorldPhase::Paused => ChainPhase::Paused,
            },
            Phase::Ending | Phase::ScoreScreen | Phase::BackToGlue => ChainPhase::Exited,
        }
    }

    // ── 接缝①：装载 → 世界初始化 ────────────────────────────────────

    /// 世界启动编排（FUN_6f1c5bb0 十三段，经 `WorldRuntime::world_start`
    /// 单一源；成功=终门过+速率档施加到时钟域）。
    ///
    /// 前置（模型层，交接边证据=五问题①）：会话在对局相位（WaitWorld/Live）且
    /// 未退出。**不触碰 glue 相位机**——相位机侧的 Live 仍只经 live_state
    /// 观测门。
    pub fn begin_world(
        &mut self,
        host: &mut dyn WorldStartHost,
        flag_0x80000: bool,
        hidden_ecx: u32,
        hidden_edx: u32,
    ) -> Result<(), EntryStartError> {
        if self.session.exit_state().is_some() {
            return Err(EntryStartError::SessionExited);
        }
        if !self.session.phase().is_in_game() {
            return Err(EntryStartError::NotInGame);
        }
        self.world
            .world_start(host, flag_0x80000, hidden_ecx, hidden_edx)
            .map_err(EntryStartError::Failed)
    }

    /// 会话 WaitWorld → **Live 观测门注入**（2026-11-16 P2 世界模拟刀面）。
    ///
    /// 契约单一源=[`crate::live_state::enter_live`]：来源纪律（本机/模型自观测
    /// 拒——E-0206 断点+E-0104 判据证伪）+三引擎判据门（objects_ready/
    /// +0x610/+0x2288）→ glue 相位机 `world_start`（转移单一源）。
    ///
    /// 与 [`WorldEntryChain::begin_world`] **正交**：本面不推进世界编排
    /// （WorldRuntime），世界态 Playing 也不推导 Live（边界 1 两域分立）。
    /// 返回记录含注入前后相位与世界相位快照——**审计面**，不是序声明
    /// （world_start 与到 Live 的先后序静态未闭）。
    pub fn enter_live(
        &mut self,
        obs: crate::live_state::LiveObservation,
    ) -> Result<LiveChainRecord, crate::live_state::LiveEntryError> {
        let session_phase_before = self.session.phase();
        let world_phase_at_entry = self.world.phase();
        let live = self.session.advance_to_live(obs)?;
        Ok(LiveChainRecord {
            live,
            observation: obs,
            session_phase_before,
            world_phase_at_entry,
        })
    }

    // ── 记录流开战链：WaitWorld → 世界启动 → Live（e0231n 消费） ──────

    /// 记录流在局 latch 读数（`[env+0x610]`；0=未 latch）。
    pub fn in_game_0610(&self) -> i32 {
        self.in_game_0610
    }

    /// 待消费世界启动请求数（0x1b GameStart 入队）。
    pub fn world_start_requests(&self) -> usize {
        self.world_start_requests.len()
    }

    /// join 参数接缝（0x10/0x15 站体入参；事件 +0x34 布局未证）。
    pub fn set_chain_join(&mut self, join: ChainJoin) {
        self.chain_join = Some(join);
    }

    /// 状态 tag 读数（`[env+0x2288]`；来源未证——None=未观测）。
    pub fn set_state_tag_reading(&mut self, tag: Option<u32>) {
        self.state_tag_reading = tag;
    }

    /// 记录流站路由审计（帧尾逐事件；保序累计）。
    pub fn chain_routes(&self) -> &[ChainRoute] {
        &self.chain_routes
    }

    /// **记录流世界启动**（0x1b GameStart 真输入链的产品面）：先走
    /// [`WorldEntryChain::begin_world`]（FUN_6f1c5bb0 十三段），再求链级
    /// Live 门（[`crate::live_state::enter_live_from_chain`]：世界初始化成功
    /// ∧ UI 已建 ∧ `[env+0x610]==1` ∧ tag 若已观测须活）→ glue 相位机 Live。
    ///
    /// 世界启动与 Live 正交：latch 未置时世界照常启动、Live 门结构化拒
    /// （引擎侧世界启动不要求 +0x610——walkers 段 B 只写该字段）。
    pub fn start_world_from_chain(
        &mut self,
        host: &mut dyn WorldStartHost,
        t_ms: u32,
        flag_0x80000: bool,
        hidden_ecx: u32,
        hidden_edx: u32,
    ) -> Result<ChainLiveChainRecord, ChainStartError> {
        self.begin_world(host, flag_0x80000, hidden_ecx, hidden_edx)
            .map_err(ChainStartError::Entry)?;
        let session_phase_before = self.session.phase();
        let world_phase_at_entry = self.world.phase();
        let obs = crate::live_state::ChainObservation {
            t_ms,
            world_initialized: self.world.world_started(),
            ui_built: self.session.lifecycle().ui_built(),
            in_game_0610: self.in_game_0610,
            state_tag: self.state_tag_reading,
        };
        let live = self
            .session
            .advance_to_live_from_chain(obs)
            .map_err(ChainStartError::Live)?;
        Ok(ChainLiveChainRecord {
            live,
            observation: obs,
            session_phase_before,
            world_phase_at_entry,
            world_initialized: obs.world_initialized,
        })
    }

    /// 消费一条世界启动请求（两段式第二段；None=无请求）。
    pub fn service_world_start_request(
        &mut self,
        host: &mut dyn WorldStartHost,
        flag_0x80000: bool,
        hidden_ecx: u32,
        hidden_edx: u32,
    ) -> Option<Result<ChainLiveChainRecord, ChainStartError>> {
        if self.world_start_requests.is_empty() {
            return None;
        }
        let t_ms = self.world_start_requests.remove(0);
        Some(self.start_world_from_chain(host, t_ms, flag_0x80000, hidden_ecx, hidden_edx))
    }

    // ── 接缝②：世界初始化 → 走时门开（F3 站显式事件输入） ─────────────

    /// 加入站 FUN_6f3107d0/6f310870（→JOINED；双形=`full`）。
    pub fn net_join(
        &mut self,
        host: &mut dyn WorldTickHost,
        slot: usize,
        event_kind: i32,
        full: bool,
        descriptor: &[u32; DESCRIPTOR_DWORDS],
        net_a: u8,
        net_b: u32,
    ) -> Result<bool, SlotAccessError> {
        let mut bridge = SessionHostBridge { host };
        self.world.session.join(
            &mut bridge,
            slot,
            event_kind,
            full,
            descriptor,
            net_a,
            net_b,
        )
    }

    /// 状态 3 站 FUN_6f310990（→状态 3，名表无专名）。
    pub fn net_event_state3(
        &mut self,
        host: &mut dyn WorldTickHost,
        slot: usize,
        event_kind: i32,
    ) -> Result<bool, SlotAccessError> {
        let mut bridge = SessionHostBridge { host };
        self.world
            .session
            .on_event_state3(&mut bridge, slot, event_kind)
    }

    /// **开跑站** FUN_6f310900（回调 kind==1 直置 PLAYING=走时门打开；合法链
    /// NONE→JOINED→3→PLAYING，转移表单一源=netsession）。
    pub fn net_event_playing(
        &mut self,
        host: &mut dyn WorldTickHost,
        slot: usize,
        event_kind: i32,
    ) -> Result<bool, SlotAccessError> {
        let mut bridge = SessionHostBridge { host };
        self.world
            .session
            .on_event_playing(&mut bridge, slot, event_kind)
    }

    /// 暂停站 FUN_6f30d880（→PAUSING；PAUSED 在时钟泵 turn 边界推进）。
    pub fn pause_station(
        &mut self,
        host: &mut dyn WorldTickHost,
        slot: usize,
        who: u8,
        count: bool,
    ) -> Result<bool, SlotAccessError> {
        let mut bridge = SessionHostBridge { host };
        self.world
            .session
            .pause_request(&mut bridge, slot, who, count)
    }

    /// 恢复站 FUN_6f30d910（存档预算非零挡恢复）。
    pub fn unpause_station(
        &mut self,
        host: &mut dyn WorldTickHost,
        slot: usize,
    ) -> Result<bool, SlotAccessError> {
        let mut bridge = SessionHostBridge { host };
        self.world.session.unpause(&mut bridge, slot)
    }

    // ── 接缝③：GameTick 推进 ────────────────────────────────────────

    /// 一次世界帧（显式时间戳；经 `WorldRuntime::drive_tick` 别名桥单一源推进
    /// 时钟泵——GameTick 5ms 子步/IdleTick/turn 尾状态回落/下游消费者/journal
    /// 落档）。**命令缓冲补给钩直供槽 0 信用**（刀6 接线）：泵补给步由本链
    /// 持有的 [`CommandRecordChain`] 步进作答（事实H 闭环），其余 host 钩透传。
    ///
    /// 拒绝面：退出链完成（世界随会话终结）/未入对局/速度分母零（未决⑨守卫）。
    /// 退出拒绝=runtime_host 宿主级镜像先例（结构级簿记，非引擎时序断言）。
    pub fn frame(
        &mut self,
        host: &mut dyn WorldTickHost,
        ts_ms: i32,
    ) -> Result<DriveReport, FrameBlocked> {
        if self.session.exit_state().is_some()
            || matches!(
                self.session.phase(),
                Phase::Ending | Phase::ScoreScreen | Phase::BackToGlue
            )
        {
            return Err(FrameBlocked::SessionExited);
        }
        if !self.session.phase().is_in_game() {
            return Err(FrameBlocked::NotInGame);
        }
        let Self {
            world,
            ticks,
            chain,
            pump,
            sender_map,
            last_drive,
            chain_pump_errors,
            observer_pending,
            script,
            script_ticks,
            chain_routes,
            in_game_0610,
            world_start_requests,
            chain_join,
            state_tag_reading,
            session,
            unit_commands,
            unit_order_band,
            motion_wire,
            unit_walk,
            selection,
            ..
        } = self;
        let local_slot = world.session.local_slot_0610.clamp(0, u8::MAX as i32) as u8;
        // 地图域矩形（会话地形→地形点表首/末记录角坐标；增补五 C11）：帧首对账
        // 与帧内脚本 tick 钩后的对账共用同一份输入。
        let terrain = terrain_rect_input(session.terrain());
        // 存档预算帧头同步（FUN_6f310c80 预算支输入=[slot+0x2e0]；持久源=
        // SessionRecord 单域，产品站约定 slot 0——drain_save_arm 同约定；
        // 引擎位形=[env+0x610] 槽位记录=chain.rs 预算支注记）。草稿每帧
        // 整体重同步，防跨帧漂移。
        chain.sync_save_budget(world.session.records[0].save_budget_02e0);
        // 分发门读数帧头快照（[env+slot*0x304+0x278]；站写在帧尾，帧内读数
        // 恒定——引擎同步序的产品面一帧偏移注记）。
        let slot_states: Vec<u32> = world
            .session
            .records
            .iter()
            .map(|r| r.state_0278.max(0) as u32)
            .collect();
        // 落世界对账（帧首兜底：宿主在帧间经显式推进面造/删单位；帧内脚本
        // tick 钩后另有同一对账——装配期挂接接缝；地图域矩形随同供给；增补六
        // C18 行走链并行挂接／C22 钳制后写回）。
        if let Some(lane) = script.as_mut() {
            crate::world_runtime::motion_wire::reconcile(
                unit_commands,
                motion_wire,
                &mut lane.domain.core,
                terrain,
                &mut unit_walk.borrow_mut(),
            );
        } else {
            crate::world_runtime::motion_wire::supply_map_domain(unit_commands, terrain);
        }
        let mut bridge = ChainHostBridge {
            host,
            chain,
            pump,
            unit_commands,
            unit_order_band,
            motion_wire,
            unit_walk,
            selection,
            sender_map: sender_map.clone(),
            local_slot,
            pump_errors: chain_pump_errors,
            lane: script.as_mut(),
            script_ticks: Vec::new(),
            slot_states,
            state_tag: *state_tag_reading,
            terrain,
        };
        // 帧前事件走查（FUN_6f30ade0(env,0)；走时门早退前的站事件分发——
        // 0x10/0x15/0x1b/0x1c 不依赖门，0x1e/0x1f 仍归门内信用环）。
        bridge.walk_event_records();
        let report = world
            .drive_tick(ticks, &mut bridge, ts_ms)
            .map_err(|e| match e {
                crate::world_runtime::AdvanceBlocked::SpeedDenominatorZero => {
                    FrameBlocked::SpeedDenominatorZero
                }
            })?;
        // 车道侧逐子步执行报告（本帧整体替换；journal 摘要已随泵落档）。
        let script_ticks_taken = std::mem::take(&mut bridge.script_ticks);
        let pump_errors_snapshot = *bridge.pump_errors;
        drop(bridge);
        *script_ticks = script_ticks_taken;
        *chain_pump_errors = pump_errors_snapshot;
        // 预算支帧尾（FUN_6f310c80 归零→FUN_6f30b460）：草稿写回持久源
        // **先于**观察者排空——Save 臂本帧新布防的预算不被本帧草稿覆盖
        // （同帧互斥：预算 0 帧内布防则本帧预算支未跑、无归零请求，见
        // chain.rs 预算支注）；随后归零请求排空→站路由（SessionRuntime
        // 单一源；CNetEventSaveComplete 0x40090096 经 host 钩派发）。
        world.session.records[0].save_budget_02e0 = chain.save_budget_after();
        let completions = chain.take_save_completions();
        // 观察者→站路由（刀9 解禁，事实L）：泵步内收集的 fire 0x01/0x02 在
        // 帧尾经分发体 FUN_6f354240 决策后施加站体（一帧内偏移注记见模块头）。
        Self::drain_observer_pending(ticks, world, observer_pending, host);
        // 单位命令消费带排空（FUN_6f216530 消费带→CGroup 广播→接单+装载；
        // AsyncIdle 钩内已排空过本帧早段 fire——此处兜底无 AsyncIdle 帧，
        // 引擎=fire 同步消费，产品帧内偏移注记同观察者面先例）。
        Self::drain_unit_order_band(unit_commands, unit_order_band, selection);
        // 记录流站路由（e0231n）：latch 排空→[env+0x610] 写会话槽位域；
        // 0x10/0x15/0x1b/0x1c 事件→站体（引擎=泵步内同步，产品面帧尾
        // 一帧内偏移注记同观察者面）。
        Self::drain_chain_events(
            chain,
            world,
            host,
            chain_routes,
            in_game_0610,
            world_start_requests,
            chain_join,
            ts_ms.max(0) as u32,
        );
        for trigger_slot in completions {
            let state_before = world.session_gate_state();
            let mut sbridge = SessionHostBridge { host };
            let _ = world.session.save_complete(&mut sbridge, 0, 0);
            let state_after = world.session_gate_state();
            ticks.note_save_complete(trigger_slot, state_before, state_after);
        }
        *last_drive = Some(report);
        Ok(report)
    }

    /// 单位命令消费带帧尾排空（无 AsyncIdle 帧的兜底；桥内
    /// `motion_due_batch` 先行排空——两处共用 [`ChainHostBridge::drain_band_into`]）。
    fn drain_unit_order_band(
        unit_commands: &mut crate::world_runtime::motion_chain::UnitCommandRuntime,
        band: &std::rc::Rc<
            std::cell::RefCell<crate::world_runtime::motion_chain::UnitOrderBandPending>,
        >,
        selection: &crate::world_state::SelectionModel,
    ) {
        ChainHostBridge::drain_band_into(unit_commands, band, selection);
    }

    /// 记录流站路由排空（FUN_6f3098d0 跳表产品面）：latch→`[env+0x610]` 写
    /// 会话槽位域；0x10/0x15 join（参数接缝缺席=结构化拒）、0x1b 状态 3+
    /// 世界启动请求入队（类键 0x4009007e）、0x1c 开跑站、余帧 Unsupported、
    /// 载荷<4 字节=ParseError 形（不回调）。每条落档 [`ChainRoute`]。
    #[allow(clippy::too_many_arguments)]
    fn drain_chain_events(
        chain: &mut CommandRecordChain,
        world: &mut WorldRuntime,
        host: &mut dyn WorldTickHost,
        routes: &mut Vec<ChainRoute>,
        in_game_0610: &mut i32,
        world_start_requests: &mut Vec<u32>,
        join: &Option<ChainJoin>,
        ts_ms: u32,
    ) {
        if let Some(latch) = chain.take_latch_0610() {
            *in_game_0610 = latch;
            // [env+0x610] 唯一已证写方（0x6f309c07）：时钟泵局部槽读数随之。
            world.session.local_slot_0610 = latch;
        }
        for ev in chain.take_events() {
            let state_before = world.session_gate_state();
            // 站体槽=0：走查体回调实参 `cb(event, 0)` 第二参为字面 0（e0231n
            // raw）；事件 +0x10 泵槽（[`ChainEvent::pump_slot`]）仅记录流槽
            // 选择/计量审计，不作站体槽。
            let slot = 0usize;
            let kind = ev.kind.unwrap_or(0) as i32;
            let outcome = match ev.outcome {
                ChainEventOutcome::Station(ChainStation::Join { full }) => match join {
                    None => ChainRouteOutcome::JoinParamsMissing,
                    Some(j) => {
                        let mut bridge = SessionHostBridge { host };
                        match world.session.join(
                            &mut bridge,
                            slot,
                            kind,
                            full,
                            &j.descriptor,
                            j.net_a,
                            j.net_b,
                        ) {
                            Ok(accepted) => ChainRouteOutcome::Join { full, accepted },
                            Err(_) => ChainRouteOutcome::SlotError,
                        }
                    }
                },
                ChainEventOutcome::Station(ChainStation::State3) => {
                    let mut bridge = SessionHostBridge { host };
                    let accepted = world
                        .session
                        .on_event_state3(&mut bridge, slot, kind)
                        .unwrap_or(false);
                    // 世界启动真输入=GameStart 类键（观察者分发面，E-0212 raw j）：
                    // 两段式入队，调用方 service_world_start_request 消费。
                    let world_start_queued = ev.event_key == Some(EVENT_KEY_START);
                    if world_start_queued {
                        world_start_requests.push(ts_ms);
                    }
                    ChainRouteOutcome::State3 {
                        accepted,
                        world_start_queued,
                    }
                }
                ChainEventOutcome::Station(ChainStation::State4) => {
                    let mut bridge = SessionHostBridge { host };
                    let accepted = world
                        .session
                        .on_event_playing(&mut bridge, slot, kind)
                        .unwrap_or(false);
                    ChainRouteOutcome::Playing { accepted }
                }
                ChainEventOutcome::Unsupported => ChainRouteOutcome::Unsupported,
                ChainEventOutcome::ParseError { len } => ChainRouteOutcome::ParseError { len },
            };
            let state_after = world.session_gate_state();
            routes.push(ChainRoute {
                frame: ev.frame,
                class: ev.class,
                kind: ev.kind,
                slot: ev.pump_slot,
                outcome,
                state_before,
                state_after,
            });
        }
    }

    /// Save 观察者臂执行面（FUN_6f251820 逐段）：可存档门→存档暂停站
    /// （netsession 单一源；返 was_paused）→ret==0∧CGameUI→分发体 UI 本地
    /// 回退 (1,0xff,1,0,0)（judgment=1 形状——0xff 分支不调站，折入 journal
    /// 字段不另发 ObserverDispatch 边）→game∧001c→`world.game.timer_03e8=0`
    /// 真写+0x80303 发射形状（消费方未建模）→在局门==0→0x104 面形状→
    /// 簿记门→尾体形状。
    fn drain_save_arm(
        ticks: &mut TickRuntime,
        world: &mut WorldRuntime,
        sender: u8,
        host: &mut dyn WorldTickHost,
    ) {
        let state_before = world.session_gate_state();
        let readings = crate::cmd_observer::SaveArmReadings {
            save_gate: host.save_arm_gate(),
            game_present: host.game_singleton_present(),
            game_001c_present: host.game_001c_present(),
            in_game_mode: host.in_game_mode_0610(),
            sender_record_ok: host.sender_record_ok(sender),
            gate_2a8_sender: host.observer_gate_2a8(sender),
        };
        let mut save_pause_ret = 0;
        if readings.save_gate {
            let mut sbridge = SessionHostBridge { host };
            save_pause_ret = world
                .session
                .save_pause(&mut sbridge, 0, sender)
                .unwrap_or(0);
        }
        let plan =
            crate::cmd_observer::save_arm_plan(&readings, save_pause_ret, host.cgameui_present());
        if plan.timer_emission {
            // FUN_6f266b00：[game+0x3e8]=0+GameEvent 0x80303（发射原语消费方
            // 未建模——计时域清零=真写，发射=journal 形状）。
            world.game.timer_03e8 = 0;
        }
        let state_after = world.session_gate_state();
        ticks.note_observer_save_arm(
            sender,
            plan.proceed,
            save_pause_ret,
            plan.fallback_ui_pause,
            plan.timer_emission,
            plan.session_gate_104,
            plan.sender_bookkeeping,
            state_before,
            state_after,
        );
    }

    /// 观察者 pending 排空（FUN_6f354240 形状级执行面）：CGameUI 在场门→
    /// [`crate::cmd_observer::dispatch_plan`] 逐分支决策→站体路由
    /// （SessionRuntime slot 0——站体 this 口径=泵内同体〔turn 尾 5→6〕
    /// 注记；站拒绝=剩余尾段跳过〔LAB_6f354662〕）。每条 journal 落档。
    fn drain_observer_pending(
        ticks: &mut TickRuntime,
        world: &mut WorldRuntime,
        pending: &std::rc::Rc<std::cell::RefCell<crate::cmd_observer::PauseFamilyPending>>,
        host: &mut dyn WorldTickHost,
    ) {
        let commands = std::mem::take(&mut *pending.borrow_mut()).commands;
        for (subcode, sender) in commands {
            if subcode == crate::cmd_observer::SUBCODE_SAVE {
                Self::drain_save_arm(ticks, world, sender, host);
                continue;
            }
            let state_before = world.session_gate_state();
            let body_ran = host.cgameui_present();
            let mut judgment = 0;
            let mut proceed = false;
            let mut station_called = false;
            let mut station_accepted = false;
            if body_ran {
                // 读数采集序=引擎伪码序：选发送者记录→门读（local_170）→
                // 发起者字节（6f30df40）→恢复支才选发起者槽记录读第二门。
                let gate_sender = host.observer_gate_2a8(sender);
                let pauser = host.observer_pauser_02dd();
                let gate_pauser = if pauser >= 0 {
                    host.observer_gate_2a8(pauser as u8)
                } else {
                    0
                };
                let readings = crate::cmd_observer::DispatchReadings {
                    gate_2a8_sender: gate_sender,
                    gate_2a8_pauser: gate_pauser,
                    pauser_02dd: pauser,
                    rate_tier_gate: host.observer_rate_tier_gate(),
                    cgameui_0260: host.cgameui_0260(),
                    minimap_present: host.cgameui_minimap_present(),
                    tail_228: host.cgameui_tail_228(),
                };
                let plan = crate::cmd_observer::dispatch_plan(
                    subcode == crate::cmd_observer::SUBCODE_PAUSE,
                    sender,
                    false, // param_3（调用方实参未证=沿留 1；Save 臂在档值参照）
                    false, // param_5
                    &readings,
                );
                proceed = plan.proceed;
                judgment = plan.judgment_0258;
                if let Some(call) = plan.station {
                    station_called = true;
                    let mut sbridge = SessionHostBridge { host };
                    station_accepted = match call {
                        crate::cmd_observer::StationCall::Pause { count } => world
                            .session
                            .pause_request(&mut sbridge, 0, sender, count)
                            .unwrap_or(false),
                        crate::cmd_observer::StationCall::Unpause => {
                            world.session.unpause(&mut sbridge, 0).unwrap_or(false)
                        }
                    };
                }
            }
            let state_after = world.session_gate_state();
            ticks.note_observer_dispatch(
                subcode,
                sender,
                body_ran,
                proceed,
                judgment,
                station_called,
                station_accepted,
                state_before,
                state_after,
            );
        }
    }

    // ── 输入接缝：输入 → 三队列 ──────────────────────────────────────

    /// 喂入一条来源化输入（经 [`InputCommandBus::feed`] 单一链：会话命令面
    /// submit+出站缓冲镜像+镜头暂存+总线 ledger）。`send_readings`=发送门
    /// 读数（宿主显式供给——引擎外域）。
    pub fn feed_input(
        &mut self,
        src: SourcedInput,
        send_readings: &SendGateReadings,
    ) -> CommandRecord {
        let Self { session, input, .. } = self;
        input.feed(session, src, send_readings)
    }

    // ── 命令队列环回接缝：出站缓冲 → 记录链 →（frame 内）时钟泵信用 ──

    /// 出站缓冲装配为一条链记录并入链（[`crate::netcmd::CommandOutbox::
    /// flush_frame`] 显式装配面；0x1e/0x1f 帧文法=E-0219 定谳①②）。
    ///
    /// `sender_key`=批头键字节（记录载荷内）；`sender`=该键解析出的发送者
    /// 字节（FUN_6f30c590 机制未证——**调用方解析**，本链只记映射）；空缓冲
    /// /非法帧=None（零效果）。环回=宿主显式装配（边界 5），引擎侧供给三路
    /// 见事实H。
    pub fn flush_outbox(
        &mut self,
        frame: u8,
        sender_key: u8,
        sender: u8,
        pump_flag: bool,
    ) -> Option<ChainRecord> {
        let slot = sender; // 记录 +0x14 slot=发送者槽位（归一在 ChainRecord::new）
        let rec = self
            .input
            .outbox()
            .flush_frame(frame, sender_key, slot, pump_flag)?;
        self.sender_map.insert(sender_key, sender);
        self.chain.push(rec.clone());
        Some(rec)
    }

    /// 命令记录链（审计面：待步进记录/计量域/journal）。
    pub fn command_chain(&self) -> &CommandRecordChain {
        &self.chain
    }

    /// 单位命令与运动运行时可变访问（接单/驱动/复位/暂停面；E-0250 持续
    /// 执行链单一源=本链 `unit_commands` 域——消费带/AsyncIdle 驱动在
    /// `frame` 内自动接线）。
    ///
    /// 装配期挂接后，车道活性单位已在链内（模块头「运动链装配期挂接接缝」）；
    /// 宿主/测试不要再经本面 `attach_unit` 挂脚本单位——`attach_unit` 是整体
    /// 覆写，会把走动过的单位拉回放置事实。
    pub fn unit_commands_mut(
        &mut self,
    ) -> &mut crate::world_runtime::motion_chain::UnitCommandRuntime {
        &mut self.unit_commands
    }

    /// 运行期 cell 组供给（BSS/运行期值显式输入；`MotionChainCells` 档）。
    /// 缺省＝静态初值（E-0250 增补四 C1），入口不调。**地图域矩形
    /// `map_lo_x/y`／`map_hi_x/y` 由对账站随同供给**（E-0250 增补五 C11／C13：
    /// 会话地形→地形点表首／末记录角坐标；`reconcile` 调用站三处）——本面整体
    /// 覆写后，下一次对账站按会话地形重新供给矩形四字段（其余 cell 不动）；
    /// 地形缺席（无 w3e／原点缺席／零尺寸）时不供给＝缺省 `(0,0)`、上界
    /// `None`，[`Self::motion_wire_audit`] 明示。
    pub fn set_motion_cells(
        &mut self,
        cells: crate::world_runtime::motion_chain::MotionChainCells,
    ) {
        self.unit_commands.set_cells(cells);
    }

    /// 运动域面供给（格面+格映射+环回退+编队布点；None=缺席零修正）。入口无
    /// 域面装配面＝缺席（[`Self::motion_wire_audit`] 的 `domain_face`）。
    pub fn set_motion_domain_face(
        &mut self,
        face: Option<crate::world_runtime::motion_chain::MotionDomainFace>,
    ) {
        self.unit_commands.set_domain_face(face);
    }

    /// 单位命令 journal 只读（审计面）。
    pub fn unit_commands_journal(&self) -> &[crate::world_runtime::motion_chain::MotionChainRow] {
        self.unit_commands.journal()
    }

    /// 单位命令运行时只读（订单记录/速度/位置审计面）。
    pub fn unit_commands_ref(&self) -> &crate::world_runtime::motion_chain::UnitCommandRuntime {
        &self.unit_commands
    }

    /// 单位位置单一源读面（provider 对解；t=当前世界帧时钟）。
    ///
    /// **位置读穿（E-0250 增补六 C20，2026-12-01 对局线写码窗）**：接过行走
    /// 订单的单位（行走链「在管」——[`Self::unit_walk_mut`] 的 `issue_move`）
    /// 由单位行走链 provider 现位实时算（`FUN_6f03d790` 的读穿：
    /// `pos(now)·32+下界`，无缓存副本）；其余单位沿旧承载由弹道步进链 provider
    /// 作答（放置位＝挂接位过地图域钳制——钳制后坐标已写回单位记录，C22）。
    /// 脚本读侧（GetUnitX/Y/Loc、范围枚举、实体快照、HUD）另经
    /// `TickExecCore::unit_position`：同一批在管单位读行走链 provider 现位，未接单
    /// 单位回退放置事实（逐位不变）。禁旁路改坐标。
    pub fn unit_position(&self, unit: u32) -> Option<[f32; 2]> {
        {
            let walk = self.unit_walk.borrow();
            if walk.is_engaged(unit) {
                return walk.position_world(unit);
            }
        }
        self.unit_commands.position(unit)
    }

    /// 单位行走运行时可变访问（E-0250 增补六 C18；订单面 `issue_move`／速度
    /// 与半径供给／暂停位）。`RefMut` 借用期间不要再读本链的位置读面（同一
    /// `Rc<RefCell<>>`）。
    pub fn unit_walk_mut(
        &self,
    ) -> std::cell::RefMut<'_, crate::world_runtime::motion_walk::UnitWalkRuntime> {
        self.unit_walk.borrow_mut()
    }

    /// 单位行走运行时只读（provider 域状态／簇记录／计数审计面）。
    pub fn unit_walk_ref(
        &self,
    ) -> std::cell::Ref<'_, crate::world_runtime::motion_walk::UnitWalkRuntime> {
        self.unit_walk.borrow()
    }

    /// 运动链装配期挂接审计（数据形：世界单位集⇄运动链⇄行走链的覆盖读数、
    /// 速度源、地图域矩形、读穿两数——[`crate::world_runtime::motion_wire::audit`]
    /// 单一源）。车道未装＝世界单位集 0。行文本见 [`Self::motion_wire_audit_lines`]。
    pub fn motion_wire_audit(&self) -> crate::world_runtime::motion_wire::MotionWireAudit {
        crate::world_runtime::motion_wire::audit(
            &self.unit_commands,
            &self.motion_wire,
            self.script.as_ref().map(|lane| &lane.domain.core),
            &self.unit_walk.borrow(),
        )
    }

    /// 装配期挂接审计两行（对局入口审计行）：首行＝世界里单位数／可移动单位数、
    /// 运动链里单位数／可移动单位数、行走链里单位数／可移动单位数（增补六 C18：
    /// 可移动三数相等即覆盖完整）与位置读穿两数（增补六 C20），次行＝地图域
    /// 矩形——已供给给出下界与上界四值（增补五 C11）；地形缺席时明示占位（负
    /// 坐标目标会被钳到 0，不是引擎值）。
    pub fn motion_wire_audit_lines(&self) -> String {
        crate::world_runtime::motion_wire::audit_lines(&self.motion_wire_audit())
    }

    /// **单位命令提交接缝**（E-0210 0x10/0x11 载荷；见 [`crate::world_order`]）。
    ///
    /// 编码 → 出站门（发送门三条件+0x400 数据量门，`netcmd` 单一源）→ 出站
    /// 缓冲。上线仍由调用方显式 [`WorldEntryChain::flush_outbox`]（帧文法
    /// 0x1e/0x1f）并在 [`WorldEntryChain::frame`] 内过泵——本面**零执行**：
    /// 帧内经泵观察者 MemberA 消费带→CGroup 广播（本地选择快照）→接单
    /// （`crate::world_runtime::unit_orders`）→装载→到期批处理逐帧（E-0250
    /// 持续执行链；单位由装配期挂接入链，模块头「运动链装配期挂接接缝」）；
    /// 寻路=可走性查询面（pathing）+主算法
    /// Pending；战斗/AI=Unsupported 在册。选择族 0x16/0x17 因 ArrayPrep 编解码
    /// 沿留不提供编码。
    pub fn submit_unit_order(
        &mut self,
        order: crate::world_order::UnitOrder,
        readings: &SendGateReadings,
    ) -> Result<crate::world_order::OrderReceipt, crate::world_order::OrderSubmitError> {
        use crate::world_order::OrderSubmitError;
        let payload = order.encode().map_err(OrderSubmitError::Wire)?;
        let entry = self
            .input
            .outbox()
            .enqueue(
                order.subcode(),
                &payload,
                crate::world_order::ORDER_ORIGIN,
                crate::world_order::ORDER_PATH,
                crate::netcmd::FN_SEND,
                readings,
            )
            .map_err(OrderSubmitError::Outbox)?;
        Ok(crate::world_order::OrderReceipt {
            seq: entry.seq,
            subcode: entry.subcode,
            code: entry.code,
            name: entry.name,
            payload: entry.payload,
        })
    }

    /// 直装供给面（刀10；E-0231 事实H 供给三路的产品面通用化——出站缓冲
    /// 路 `flush_outbox` 之外的宿主显式装配：回放/文件流或活网消息带的
    /// 记录由调用方构造直入链）。空效果=调用方自理（本面零校验零改写）。
    pub fn push_command_record(&mut self, record: ChainRecord) {
        self.chain.push(record);
    }

    /// 批头键→发送者字节注册（直装路配套面；与 [`WorldEntryChain::
    /// flush_outbox`] 的 `sender` 参数同语义——FUN_6f30c590 解析机制未证
    /// =调用方解析本链只记映射；未映射键=SENDER_UNSET(0xff)→泵 fire 尾
    /// 门拒〔E-0210 语义〕）。
    pub fn set_command_sender(&mut self, key: u8, sender: u8) {
        self.sender_map.insert(key, sender);
    }

    /// 命令泵门读数改写（E-0210 失败门语义单一源=netcmd；封锁位 0x2a8/
    /// admit_all/强弃带读数由调用方显式供给）。
    pub fn set_pump_gate_env(&mut self, env: GateEnv) {
        self.pump.set_gate_env(env);
    }

    /// 补给钩内泵错误计数（装配面畸形审计；正常环回路径不可达）。
    pub fn chain_pump_errors(&self) -> u32 {
        self.chain_pump_errors
    }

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
        crate::world_state::assemble(
            &self.session,
            &self.world,
            self.chain_phase(),
            self.prelude.as_ref(),
            &self.selection,
            script_units,
        )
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
    /// 跨仓 EntityId 数值撞号（两仓各自从 0 分配=另立面并立事实）的消解
    /// 序=HUD 读侧 [`crate::game_hud::data::world_data`]（doo 先）同口径，
    /// 选择模型来源域=接口未决（U-D3-a，归选择域后续刀）。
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
    /// [`Self::install_unit_object_db`]）：库侧输入在此交给链，运动链接线随之
    /// 就位——不新增供给阶段。
    pub fn assemble_prelude(&mut self, db: &UnitObjDb, families: &DooFamilyBands) -> &WorldPrelude {
        self.install_unit_object_db(db);
        self.prelude = Some(crate::world_prelude::assemble(&self.session, db, families));
        self.prelude.as_ref().expect("刚装配")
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

/// `frame` 内的信用直供桥（刀6）：`command_chain_step` 由本链持有的记录链
/// 作答（事实H 闭环——信用=FUN_6f3086a0 消费字节数经 FUN_6f310c80 入账
/// `[slot×0x304+0x284]`；产品面=`CommandRecordChain` 单步），其余钩透传
/// 调用方 host（含事实G 消费者门读数）。
struct ChainHostBridge<'a> {
    host: &'a mut dyn WorldTickHost,
    chain: &'a mut CommandRecordChain,
    pump: &'a mut CommandPump,
    /// 单位命令与运动运行时（AsyncIdle 到期批处理钩驱动面）。
    unit_commands: &'a mut crate::world_runtime::motion_chain::UnitCommandRuntime,
    /// 消费带收集柄（钩内排空→选择广播→接单）。
    unit_order_band: &'a std::rc::Rc<
        std::cell::RefCell<crate::world_runtime::motion_chain::UnitOrderBandPending>,
    >,
    /// 本地选择模型（CGroup 广播成员=选择快照；E-0262 选择域本地槽承载）。
    selection: &'a crate::world_state::SelectionModel,
    /// 运动链装配期挂接状态（帧内脚本 tick 钩后的对账用）。
    motion_wire: &'a mut crate::world_runtime::motion_wire::MotionWireState,
    /// 单位行走运行时（帧内对账站挂接；`motion_due_batch` 钩推进时钟与簇
    /// 步进——增补六 C18）。
    unit_walk:
        &'a std::rc::Rc<std::cell::RefCell<crate::world_runtime::motion_walk::UnitWalkRuntime>>,
    sender_map: BTreeMap<u8, u8>,
    local_slot: u8,
    pump_errors: &'a mut u32,
    /// 脚本执行车道（None=未安装——钩答 None，回落形状面）。
    lane: Option<&'a mut ScriptLane>,
    /// 本帧逐子步执行报告（车道侧收集，frame 收口整体回写链）。
    script_ticks: Vec<TickExecReport>,
    /// 分发段 B 门读数快照（帧头；index=slot）。
    slot_states: Vec<u32>,
    /// 状态 tag 显式读数（None=未观测）。
    state_tag: Option<u32>,
    /// 地图域矩形输入（会话地形摘要；帧首已取，帧内对账站复用——增补五 C11）。
    terrain: Option<crate::world_runtime::motion_mapdomain::TerrainRectInput>,
}

impl ChainHostBridge<'_> {
    /// 消费带排空→CGroup 广播→接单（`FUN_6f2110e0` 选组广播模型层：
    /// 选择快照逐句柄→`FUN_6f216530` 读订单 id/目标点→`FUN_6f680620` 推入；
    /// 选择域=[player+0x34] 本地槽承载〔E-0262〕——多发送者选择域=后续面，
    /// 当前广播恒走本地选择）。
    fn drain_band_into(
        unit_commands: &mut crate::world_runtime::motion_chain::UnitCommandRuntime,
        band: &std::rc::Rc<
            std::cell::RefCell<crate::world_runtime::motion_chain::UnitOrderBandPending>,
        >,
        selection: &crate::world_state::SelectionModel,
    ) {
        let cmds = std::mem::take(&mut band.borrow_mut().point_commands);
        if cmds.is_empty() {
            return;
        }
        let members: Vec<u32> = selection.ids().iter().map(|id| id.get()).collect();
        for c in cmds {
            unit_commands.consume_point_command(c.order_id, c.point[0], c.point[1], &members);
        }
    }

    /// 泵首记录链走查（`FUN_6f30ade0(env,0)` 产品面，tick_runtime
    /// `WorldTickHost::record_walk` 注）：步进队首**非帧族**记录（0x10/0x15/
    /// 0x1b/0x1c 等站事件）——该族 consumed 恒 0、不补命令缓冲，故不走走时门
    /// 内补给环；0x1e/0x1f 计量记录仍归 [`ChainHostBridge::command_chain_step`]
    /// 信用环（走时门开才步）。帧前调用=引擎序（走时门早退前已完成事件分发）。
    fn walk_event_records(&mut self) {
        let map = self.sender_map.clone();
        while self
            .chain
            .records()
            .first()
            .is_some_and(|r| r.mode().is_none())
        {
            let env = ChainDispatchEnv {
                slot_states: &self.slot_states,
                state_tag: self.state_tag,
            };
            let r = self
                .chain
                .step_gated(&mut *self.pump, self.local_slot, &env, &|k| {
                    map.get(&k).copied().unwrap_or(crate::netcmd::SENDER_UNSET)
                });
            if r.is_err() {
                *self.pump_errors += 1;
                break;
            }
        }
    }
}

impl crate::tick_runtime::WorldTickHost for ChainHostBridge<'_> {
    fn command_chain_step(&mut self) -> Option<i32> {
        // 装配兼容：记录链无待步进记录时回落调用方 host 钩（刀4 信用外域面）
        // ——引擎位形=枯竭即断环；装配层在未接环回（零 flush）时以宿主钩
        // 兼容既有驱动，接链后（记录在链）以链为准。
        if self.chain.is_empty() {
            return self.host.command_chain_step();
        }
        let map = self.sender_map.clone();
        let env = ChainDispatchEnv {
            slot_states: &self.slot_states,
            state_tag: self.state_tag,
        };
        let r = self
            .chain
            .step_gated(&mut self.pump, self.local_slot, &env, &|k| {
                map.get(&k).copied().unwrap_or(crate::netcmd::SENDER_UNSET)
            });
        r.map_or_else(
            |_| {
                // 装配面畸形（流/解码错）——审计计数+枯竭语义（不中止帧，
                // 帧内泵语义=信用供给失败断环——E-0231 暂停语义同通路）。
                *self.pump_errors += 1;
                None
            },
            |report| report.map(|r| r.local_credit as i32),
        )
    }
    fn record_walk(&mut self) {
        self.host.record_walk()
    }
    fn slot_result(&mut self) -> i32 {
        self.host.slot_result()
    }
    fn provider_pump(&mut self) {
        self.host.provider_pump()
    }
    fn outbound_flush(&mut self) {
        self.host.outbound_flush()
    }
    fn rate_factor(&mut self) -> i32 {
        self.host.rate_factor()
    }
    fn game_tick_payload(&self) -> f32 {
        self.host.game_tick_payload()
    }
    fn now_wall(&mut self) -> u32 {
        self.host.now_wall()
    }
    fn can_pause(&mut self, who: u8) -> bool {
        self.host.can_pause(who)
    }
    fn bump_pause_counter(&mut self, who: u8) {
        self.host.bump_pause_counter(who)
    }
    fn net_slot(&mut self, a: u8, b: u32) -> u8 {
        self.host.net_slot(a, b)
    }
    fn state3_prelude(&mut self) {
        self.host.state3_prelude()
    }
    fn clear_pending_arrays(&mut self) {
        self.host.clear_pending_arrays()
    }
    fn dispatch_save_complete(&mut self, slot: i32, param: u32, resumed: i32) {
        self.host.dispatch_save_complete(slot, param, resumed)
    }
    fn reject_log(&mut self, from: i32, to: i32) {
        self.host.reject_log(from, to)
    }
    fn event_else(&mut self) {
        self.host.event_else()
    }
    fn reset_tail(&mut self) {
        self.host.reset_tail()
    }
    fn command_pump(&mut self, event: crate::worldclock::ClockEvent) {
        self.host.command_pump(event)
    }
    fn motion_due_batch(&mut self, seconds: f32) {
        // FUN_6f02eef0 到期批处理（E-0250 事实H/L）：先排空本帧早段 fire 的
        // 消费带（接单+装载即时首施加），再以帧增量驱动运动队列。
        Self::drain_band_into(self.unit_commands, self.unit_order_band, self.selection);
        self.unit_commands.drive(0, seconds);
        // 单位行走链（增补六 C18）：同一帧增量推进行走链时钟（FUN_6f036fb0）
        // 与簇步进（FUN_6f1188a0）——同一驱动站、不新增阶段。
        self.unit_walk.borrow_mut().advance(seconds);
    }
    fn hud_refresh(&mut self, cause: crate::tick_runtime::HudRefreshCause) {
        self.host.hud_refresh(cause)
    }
    fn cgameui_present(&mut self) -> bool {
        self.host.cgameui_present()
    }
    fn idle_second_hop_armed(&mut self) -> bool {
        self.host.idle_second_hop_armed()
    }
    fn cgameui_258_zero(&mut self) -> bool {
        self.host.cgameui_258_zero()
    }
    fn timer_batch_gate_3c(&mut self) -> bool {
        self.host.timer_batch_gate_3c()
    }
    fn timer_gate_38(&mut self) -> bool {
        self.host.timer_gate_38()
    }
    fn game_word_028(&mut self) -> u16 {
        self.host.game_word_028()
    }
    fn timer_pause_bit_04c(&mut self) -> bool {
        self.host.timer_pause_bit_04c()
    }
    fn timer_refresh_048(&mut self) -> f32 {
        self.host.timer_refresh_048()
    }
    fn script_game_tick(&mut self, paused: bool, now: f32) -> Option<ScriptTickSummary> {
        // 执行域车道（E-0231 事实G/J/K）：门已由 tick_runtime tap 单一读过
        // （gate_open 恒 true 入泵）；单一定时器管理器域=执行域内步进。
        let lane = self.lane.as_deref_mut()?;
        let ScriptLane {
            words,
            loaded,
            symbol_names,
            domain,
        } = lane;
        let program = CompiledProgram {
            words,
            loaded,
            symbol_names,
        };
        let report = domain.on_game_tick(&program, true, paused, now);
        // 落世界对账（脚本 tick 造/删单位→运动链⇄行走链；装配期挂接接缝——单位
        // 进世界单位集的同一站；地图域矩形随同供给）。
        crate::world_runtime::motion_wire::reconcile(
            self.unit_commands,
            self.motion_wire,
            &mut domain.core,
            self.terrain,
            &mut self.unit_walk.borrow_mut(),
        );
        let summary = summarize_script_tick(&report);
        self.script_ticks.push(report);
        Some(summary)
    }
    fn observer_gate_2a8(&mut self, selected: u8) -> i32 {
        self.host.observer_gate_2a8(selected)
    }
    fn observer_pauser_02dd(&mut self) -> i8 {
        self.host.observer_pauser_02dd()
    }
    fn observer_rate_tier_gate(&mut self) -> bool {
        self.host.observer_rate_tier_gate()
    }
    fn cgameui_0260(&mut self) -> i32 {
        self.host.cgameui_0260()
    }
    fn cgameui_minimap_present(&mut self) -> bool {
        self.host.cgameui_minimap_present()
    }
    fn cgameui_tail_228(&mut self) -> bool {
        self.host.cgameui_tail_228()
    }
    fn save_arm_gate(&mut self) -> bool {
        self.host.save_arm_gate()
    }
    fn game_singleton_present(&mut self) -> bool {
        self.host.game_singleton_present()
    }
    fn game_001c_present(&mut self) -> bool {
        self.host.game_001c_present()
    }
    fn in_game_mode_0610(&mut self) -> bool {
        self.host.in_game_mode_0610()
    }
    fn sender_record_ok(&mut self, sender: u8) -> bool {
        self.host.sender_record_ok(sender)
    }
}

struct SessionHostBridge<'a> {
    host: &'a mut dyn WorldTickHost,
}

impl SessionHost for SessionHostBridge<'_> {
    fn can_pause(&mut self, who: u8) -> bool {
        self.host.can_pause(who)
    }
    fn bump_pause_counter(&mut self, who: u8) {
        self.host.bump_pause_counter(who)
    }
    fn net_slot(&mut self, a: u8, b: u32) -> u8 {
        self.host.net_slot(a, b)
    }
    fn state3_prelude(&mut self) {
        self.host.state3_prelude()
    }
    fn clear_pending_arrays(&mut self) {
        self.host.clear_pending_arrays()
    }
    fn dispatch_save_complete(&mut self, slot: i32, param: u32, resumed: i32) {
        self.host.dispatch_save_complete(slot, param, resumed)
    }
    fn reject_log(&mut self, from: i32, to: i32) {
        self.host.reject_log(from, to)
    }
    fn event_else(&mut self) {
        self.host.event_else()
    }
    fn reset_tail(&mut self) {
        self.host.reset_tail()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_inputs_cover_seam_gaps() {
        // 缺口清单锚词机械核对（证据 VA/域随文案演进即红，提示同步）。
        let joined = MISSING_INPUTS.join("\n");
        assert!(joined.contains("FUN_6f14cd40"), "时间戳源（未决②）");
        assert!(joined.contains("0x22b4"), "速度分子分母（事实I）");
        assert!(joined.contains("FUN_6f310900"), "开跑站触发源（新沿留）");
        assert!(joined.contains("Live"), "观测门纪律");
        assert!(joined.contains("未决①"), "世界模拟本体");
        assert!(
            joined.contains("FUN_6f30df40"),
            "观察者读数（分发体门 ae 定谳）"
        );
        assert!(joined.contains("6f30e090"), "Save 臂读数（刀10 五钩）");
        assert!(
            joined.contains("解禁"),
            "fire→站/Save 臂链已接（事实L 解禁注记在档）"
        );
        assert!(
            joined.contains("TimerDomainTap") || joined.contains("定时器域"),
            "定时器域形状面（事实J 建模后读数/注册缺口）"
        );
        assert!(joined.contains("JASS tick"), "JASS tick 落点（E-0211 M②）");
        assert!(!joined.is_empty());
    }

    #[test]
    fn playability_never_true_while_pending_unsupported() {
        let audit = PlayabilityAudit {
            game_tick_consumers: world_events::consumers_for(crate::worldclock::key::GAME_TICK),
            missing_inputs: MISSING_INPUTS,
        };
        assert_eq!(
            audit.status_of("world-simulation-body"),
            Some(ConsumerStatus::Pending)
        );
        for name in ["combat-damage", "ai"] {
            assert_eq!(audit.status_of(name), Some(ConsumerStatus::Unsupported));
        }
        // E-0250 消费刀（2026-11-17）：unit-movement/pathing 升 Pending（证据
        // 面在档+执行模型在册；可玩性缺口仍在册）。
        for name in ["unit-movement", "pathing"] {
            assert_eq!(audit.status_of(name), Some(ConsumerStatus::Pending));
        }
        assert!(!audit.playable(), "缺口在册即不可玩");
    }
}
