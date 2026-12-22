//! 触发器执行记录与显式输入回放。

use crate::script_runtime::boot::CompiledProgram;
use crate::script_runtime::stream_vm::VmError;
use crate::script_runtime::trigger_events::DispatchOutcome;
use crate::script_runtime::variable_events::GameStateLine;
use crate::world_runtime::world_sim_sub::prmaps_patrol::PatrolError;

use super::{DeathBucket, ItemBucket, TickExecDomain};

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
    /// Accepted SetPlayerState write with the original argument and encoded cell.
    PlayerStateWritten {
        slot: i32,
        state: i32,
        argument: i32,
        raw: i32,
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
    /// 族 fire（四族到期序；family 0=族1 外部指针槽队列=JASS 面（分发站），
    /// 2/3/4=Relation main/Behavior main/PrMaps Optimizer 非 JASS 面形状行
    /// ——WS3 勘误定名，E-0231 增补（WSIM-EV）§WS3）。
    TimerFire {
        family: u8,
        node_seq: u32,
        due: f32,
        rearmed: bool,
        freed: bool,
    },
    /// 族2/3/4 派发执行位边（GAME-TICK-W R226 接线；蓝图=WS3_FIRE_CHAIN 有序
    /// 表×WS10 主队身份 const join——族2/3=`vt+0x48`（槽18）虚调，实现者恰两类
    /// （WS2＋WS8）：CBhPoBehavior ret4 空桩＝零可观察效应／CBhPoProjectile
    /// 真体＝委托 motion chain 单源；族4=直调 `FUN_6f0fa680`，真执行已接线
    /// （随后的 [`TriggerJournalOp::Family4Patrol`] 边））。
    FamilyDispatch {
        family: u8,
        walk_shell: u32,
        step_body: u32,
        fire_body: u32,
        queue_name: &'static str,
        queue_offset: u32,
        shape: super::runtime::FamilyDispatchShape,
    },
    /// 族4 变更旗位图分发执行结果（`FUN_6f0fa680` 50 条转录核
    /// `dispatch_dirty_tiles`——一次性变更旗：走查后位图清零；`patrolled`=
    /// 平铺 id 序（组<<5|位），逐节点明细=TickExecReport 族4 行 `patrol`）。
    Family4Patrol {
        patrolled: Vec<u32>,
        groups_cleared: u32,
        gen_wrapped: bool,
    },
    /// 族4 巡检结构化拒（转录核 [`PatrolError`] 通道：引擎对巡检体无错误通道
    /// （直接读内存）；产品中止剩余组并上抛＝未走查组位图不清＝旗保持＝该批
    /// 未消费，后续族4 fire 可再消费）。
    Family4PatrolRejected { family: u8, error: PatrolError },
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
    /// 条件函数单条执行（E-0211 增补Z C2：fire／折算环遇叶＝同步调 JASS 条件
    /// 函数——进入字→结果。非 1 状态码／产品面结构化失败照实落档＝叶计 0，
    /// 停点不抹）。
    ConditionRun {
        trigger: i32,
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
        /// 激发键（死亡族三键序见 [`crate::script_runtime::trigger_events::death_emission_keys`]——E-0247 发射链）。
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
    /// 售卖单位购买请求入边（`FUN_6f407f90` 事件核入站＝E-0256 增补十一体级
    /// 补钉＋dump `evidence/parsers/_dump/e0256-k/0x6f407f90.c`；evt+8=售表
    /// 槽值、[evt+0xc]=购买方代理〔产品=显式供给槽〕）。拒绝站不发本边后的
    /// 细目在 [`crate::script_runtime::tick_exec::PurchaseReport`]（引擎静默
    /// 返 0/1，journal 只钉入边与激发边）。
    PurchaseRequested {
        /// 售卖方单位句柄（'Aneu' 能力宿主＝酒馆）。
        seller: i32,
        /// 购买方玩家槽（[evt+0xc] 代理解析的产品供给形；None=解析空＝引擎
        /// `local_14==0` 早退面）。
        buyer_slot: Option<i32>,
        /// 购买订单 id＝售表槽值（evt+8）。
        unit_id: i32,
    },
    /// 售卖单位事件发射站（`FUN_6f65f1a0(落地单位, GetBuyer)`——E-0256
    /// 增补十一补钉尾站；buyer=FindAbility('Aneu') 缺席或 GetBuyer 空时=0，
    /// 发射照发〔dump `if (local_18 != 0)` 支内无条件调用〕）。
    SellUnitEmitted {
        /// 售出单位句柄（落地产物）。
        unit: i32,
        /// 购买方句柄（0=无）。
        buyer: i32,
    },
    /// 售卖事件单键激发核（键 0x8030d＝`trigger_events::KEY_PLAYER_UNIT_SELL`；
    /// fire 核
    /// FUN_6f245080 带键 unit 源臂同形〔E-0263 §5/§7：CScriptEvent{+8=键,
    /// +0x10=源}〕；发射体键序/双键面未逐＝单键承载见键常量注记）。在册门
    /// `FUN_6f0566d0` 零注册短路＝不发本边（与死亡/物品发射同序）。
    SellUnitFireCore {
        /// 激发键（0x8030d）。
        key: u32,
        /// CScriptEvent 源（+0x10——售出单位句柄）。
        source: i32,
        /// 源活性门读数（"dcsw" vt+0x1c——显式输入）。
        source_valid: bool,
    },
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
    /// 产品侧显式输入（C8：kind＝**类型级来源**——建触发器前给值，此后新建触发器
    /// 取初值；实值运行期未取＝宿主/测试显式供给不推导；非引擎事件=不落 journal）。
    SetKindSource { fold_kind: i32, gate_initial: i32 },
    /// 产品侧显式输入（fire 门统计值＝IntMini#2 单元——E-0327 ③
    /// Enable/DisableTrigger 写域；非引擎事件=不落 journal）。
    SetGateStat { trigger: i32, value: u8 },
}

/// 回放：全新 [`TickExecDomain`] 顺序消费输入带，返回执行域（调用方经
/// [`super::TickExecCore::trigger_journal`] 取全量 journal 对账）。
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
            ReplayStep::SetKindSource {
                fold_kind,
                gate_initial,
            } => domain.core.host.set_kind_source(
                crate::world_runtime::boolexpr::TriggerKindSource {
                    fold_kind,
                    gate_initial,
                },
            ),
            ReplayStep::SetGateStat { trigger, value } => {
                domain.core.host.set_gate_stat_064(trigger, value);
            }
        }
    }
    domain
}
