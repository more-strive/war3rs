//! WSIM 池域 (l) 伴队 → tick 域执行位接线（E-0231 增补（WSIM-EV4·R230）§WS12
//! 泵与三 (l) 队体级 ＋ §WS10 七队列×走查宿主全景 ＋ §WS3 四族全链有序表在档
//! 证据消费；TICK-HOOK-W 纯消费写码窗 2026-12-12（台账轮号归台账窗，本窗零触碰）——零 REA job、
//! 零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读）。
//!
//! # 证据契约
//!
//! 权威面＝`docs/evidence/e0231.md`「增补（WSIM-EV4·R230）」§WS12（泵
//! `FUN_6f02eef0` 699B 全形／三中继壳／walker 族体／三 (l) 队身份表）＋
//! §WS10（七队列走查宿主全景：族1(l)=`mgr+0x44`、族2(l)=`+0x68`、
//! 族3(l)=`+0x110`）＋§WS3（四族 walk/步进/fire 有序表——族2=0x6f037190、
//! 族3=0x6f037140 消歧）；期望值源＝`evidence/summaries/e0231-ws12-static.txt`
//! （sha256 `2b3ee3b2…dbc272`，93/93 双跑同哈希）＋`e0231-ev3-static` 系四
//! 中继/步进族站表；探针 `evidence/parsers/probe_e0231ws12_static.py`。目标
//! `Game.dll` sha256 `e04d1716…0c3a`。
//!
//! # 接线面（本刀落码范围）
//!
//! 泵的产品承载＝`world_sim_sub::async_idle::AsyncIdlePump`（R231 WSIM-W2 体级
//! 转录；走查力学＝[`crate::tick_consumers::TimerDomain`] 单源步进核复用）。
//! R231 模块头「无运行期生产方接线＝执行域沿留」的本刀收口＝**tick 侧执行位**：
//!
//! 1. 泵状态挂 [`super::TickExecCore::async_idle_pump`]（三 (l) 队堆态＝引擎
//!    `[AGILE_DATA+0x44]`/`+0x68`/`+0x110` 三队对象的单源产品承载——主队四族
//!    在 [`super::TickExecCore::timer_domain`] 同形对称，单一持有者不双写）。
//! 2. 触发点＝**AsyncIdle handler 链**（E-0231 事实G `FUN_6f34d3d0`→
//!    `FUN_6f3617d0` 累加→`>3.0` 周期回调→`[CGameUI+0x258]==0`→`FUN_6f02eef0`；
//!    [`Self::on_async_idle_pump`] 的 `cgameui_258_zero` 参数即该 handler 门）。
//!    泵体内门 `[mgr+0x3c]==0` 与暂停位/值源/推进量为显式供给面（async_idle
//!    模块档既有口径）。
//! 3. **lane→族执行位 join**（[`pool_lane_exec`]）：WS12 walker 是族身份体、
//!    队列是 ECX 选择（§WS12 定谳）⇒ (l) 队 fire 走**同族 fire 门**
//!    （[`FIRE_GATE_FAMILIES`] 弹环＝WS12 弹环同址）与同族派发槽：族1(l)＝
//!    `vt+0xc` 槽3 分发站（同族1 main）、族2/3(l)＝`vt+0x48` 槽18（同族2/3
//!    main）。join 三源＝[`WS12_LANE_BODIES`]×[`WS3_FIRE_CHAIN`]×
//!    [`WS10_QUEUE_WALK_HOSTS`] (l) 行，测试锁逐值（零复制）。
//!
//! # 未接线（沿留，零伪造）
//!
//! - **族1(l) 的派发执行**：分发站 `FUN_6f27b0b0` 的点火目标＝`[node+0x18]`
//!   订阅对象，其解析域为**每队列 seq→订阅者**（引擎序号计数器在队列对象内，
//!   WS12/WSIM-EV8 定谳）；产品订阅映射
//!   （[`super::TickExecCore`] 族1 `targets`）是主队域单表——(l) 队 seq 与主队
//!   seq 可撞值，撞值解析＝证据不支持的跨队误配 ⇒ 本域对族1(l) fire **只落
//!   记录与到期边，零派发**（`target=None` 同形语义〔裸节点＝宿主直注形状面〕）。
//!   每队订阅目标域＝沿留未决项。
//! - **族2/3(l) 的 vt+0x48 真体**：唯一真体 `CBhPoProjectile::slot18`
//!   ＝`FUN_6f120440`，执行域单源＝`world_runtime::motion_dispatch`（GAME-TICK-W
//!   R226 同口径：(l) 队同形走委托登记，本域零 vt48 执行）。
//! - **泵调用实参 dt 的引擎来源**：handler 体 `0x6f34d3d0` 无 Ghidra 过程
//!   （反编译 invalid_request），其向 `FUN_6f02eef0` 传递的实参值未逐句——
//!   dt/推进量/门/暂停一律显式供给（不推导、不给缺省秒数）。
//! - 族4 无 (l) 伴队（§WS10 七行全景）——`fallback` 表恒空。
//! - 重建冲刷 `FUN_6f035f30`（§WS13，`world_sim_sub::rebuild_flush`）＝另一走查
//!   宿主，其执行域接线不在本刀面。

use crate::tick_consumers::{
    FamilyStepReport, TIMER_FAMILY_PAIRS, WS10_QUEUE_WALK_HOSTS, WS3_FIRE_CHAIN,
};
use crate::world_runtime::world_sim_sub::async_idle::{
    AsyncIdlePumpInput, AsyncIdlePumpReport, WS12_LANE_BODIES,
};
use crate::world_runtime::world_sim_sub::request_queue::FIRE_GATE_FAMILIES;

use super::{FamilyDispatchShape, TickExecCore, TickExecDomain, TriggerJournalOp};

/// (l) 伴队 lane 序 → 族索引（0=族1、1=族2、2=族3——§WS12 泵 call 序
/// `0x6f0325c0`→`0x6f032600`→`0x6f0325e0` ＝ 族1(l)→族2(l)→族3(l)）。
pub const POOL_LANE_FAMILY: [u8; 3] = [0, 1, 2];

/// (l) 伴队 lane 序 → [`WS10_QUEUE_WALK_HOSTS`] 行（行＝主队行+1：族1(l)=
/// 行1、族2(l)=行3、族3(l)=行5；族4 无 (l) 伴队）。
pub const ASYNC_IDLE_L_QUEUE_ROWS: [usize; 3] = [1, 3, 5];

/// 族索引 → [`TIMER_FAMILY_PAIRS`] 行（表按 WS20 体级定谳排布、非族序：
/// 行0=(0x6f035100,0x6f034f90) 族1／行1=(0x6f035150,0x6f034fd0) 族3／
/// 行2=(0x6f0351a0,0x6f035010) 族2——WS20「0x6f034f90 族1／0x6f034fd0 族3／
/// 0x6f035010 族2」四体字节级同构定谳）。
pub const FAMILY_PAIR_ROW: [usize; 3] = [0, 2, 1];

/// (l) 队 fire 的执行位形状。
///
/// 族1(l)/族2(l)/族3(l) 与主队同族火同槽（§WS12「walker 是族身份体、队列
/// （主队/伴队）是 ECX 选择」）——族1＝`vt+0xc` 槽3 分发站；族2/3＝`vt+0x48`
/// 槽18。本域对两者的**执行**均为委托/未建（见模块头「未接线」），此处只承载
/// 执行位身份，不出执行结论。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoolFireExec {
    /// 族1(l)：`[node+0x18]` vt+0xc 槽3＝CTriggerWar3 分发站同槽（族1 main
    /// 同形；点火目标域＝每队订阅映射，产品未建⇒本域零派发）。
    DispatchStation,
    /// 族2(l)/族3(l)：`vt+0x48`（槽18）虚调——真体单源
    /// `world_runtime::motion_dispatch`（委托登记零执行）。
    VtSlot48,
}

/// 单 (l) 伴队执行位（[`WS12_LANE_BODIES`]×[`WS3_FIRE_CHAIN`]×
/// [`WS10_QUEUE_WALK_HOSTS`]×[`FIRE_GATE_FAMILIES`]×[`TIMER_FAMILY_PAIRS`]
/// const join——零复制，测试锁逐值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PoolLaneExec {
    /// lane 序（0/1/2＝族1(l)/族2(l)/族3(l)）。
    pub lane: u8,
    /// 族索引（0/1/2——walker 族身份体所属族）。
    pub family: u8,
    /// 走查壳（§WS12 pump 体内 ECX 透传微壳 67B×3）。
    pub walk_shell: u32,
    /// walker＝同族步进体（族身份体，队列由 ECX 选择）。
    pub walker: u32,
    /// 弹环（＝[`FIRE_GATE_FAMILIES`] 同族弹环同址；弹环 callees 双联＝
    /// pop core＋fire 门）。
    pub pop_loop: u32,
    /// 重基体（＝[`TIMER_FAMILY_PAIRS`] 同族第二成员）。
    pub rebase_body: u32,
    /// fire 门续订支重插臂（＝[`FIRE_GATE_FAMILIES`] 同族 reinsert_arm）。
    pub rearm_arm: u32,
    /// 队槽/偏移（§WS10 (l) 行——族1(l)=0x44、族2(l)=0x68、族3(l)=0x110）。
    pub queue_offset: u32,
    /// 队名（§WS10 (l) 行名串）。
    pub queue_name: &'static str,
    /// fire 门体（同族；`FUN_6f0370f0/7190/7140`）。
    pub fire_gate: u32,
    /// 族 fire 体（[`WS3_FIRE_CHAIN`] 第三元）。
    pub fire_body: u32,
    /// 派发 vt 偏移（族1=0x0c 槽3／族2/3=0x48 槽18）。
    pub vt_dispatch_offset: u32,
    /// 执行位形状。
    pub exec: PoolFireExec,
}

/// lane → 执行位（lane≥3＝None；族4 无 (l) 伴队）。
pub fn pool_lane_exec(lane: usize) -> Option<PoolLaneExec> {
    let family = *POOL_LANE_FAMILY.get(lane)? as usize;
    let (walk_shell, walker, pop_loop, rebase_body, queue_offset) = *WS12_LANE_BODIES.get(lane)?;
    let row = *ASYNC_IDLE_L_QUEUE_ROWS.get(lane)?;
    let (queue_name, _, _) = *WS10_QUEUE_WALK_HOSTS.get(row)?;
    let (_, _, fire_body) = *WS3_FIRE_CHAIN.get(family)?;
    let gate = FIRE_GATE_FAMILIES.get(family)?;
    let (_, rebase_pin) = *TIMER_FAMILY_PAIRS.get(*FAMILY_PAIR_ROW.get(family)?)?;
    debug_assert_eq!(
        rebase_pin, rebase_body,
        "§WS12 重基列＝TIMER_FAMILY_PAIRS 同族"
    );
    Some(PoolLaneExec {
        lane: lane as u8,
        family: family as u8,
        walk_shell,
        walker,
        pop_loop,
        rebase_body,
        rearm_arm: gate.reinsert_arm,
        queue_offset,
        queue_name,
        fire_gate: gate.fire_gate,
        fire_body,
        vt_dispatch_offset: gate.vt_dispatch_offset,
        exec: if family == 0 {
            PoolFireExec::DispatchStation
        } else {
            PoolFireExec::VtSlot48
        },
    })
}

/// (l) 队 fire 记录（执行位可观察面；本域不产生 Dispatched/ActionRun 边——
/// 见模块头「未接线」）。
#[derive(Debug, Clone, PartialEq)]
pub struct PoolFireRecord {
    /// lane 序。
    pub lane: u8,
    /// 族索引（0=族1）。
    pub family: u8,
    /// 执行位形状。
    pub exec: PoolFireExec,
    /// 队名（§WS10 (l) 行——主队/(l) 队由此列区分）。
    pub queue_name: &'static str,
    /// 队槽/偏移。
    pub queue_offset: u32,
    /// 族 fire 体（[`WS3_FIRE_CHAIN`]）。
    pub fire_body: u32,
    /// 到期节点序号（`[node+0x14]`——**本队**序号域）。
    pub node_seq: u32,
    /// 到期时刻（`[node+4]`）。
    pub due: f32,
    /// 周期重臂（重臂体形状）。
    pub rearmed: bool,
    /// 单发入自由链（`[+0x38]` 头插／`[+0x3c]`−− 形状）。
    pub freed_to_freelist: bool,
}

/// 一次 AsyncIdle 泵步的 tick 域报告（泵形状报告＋(l) 队 fire 执行位记录）。
#[derive(Debug, Clone, PartialEq)]
pub struct PoolFireTickReport {
    /// `[CGameUI+0x258]==0` 门读数（false＝handler 门拦截，泵零步进）。
    pub cgameui_258_zero: bool,
    /// 泵形状报告（量子趟/尾段趟/门/推进缺席标记——async_idle 面原样）。
    pub pump: AsyncIdlePumpReport,
    /// (l) 队 fire 记录（量子趟轮序→尾段趟，内序族1(l)→族2(l)→族3(l)）。
    pub fires: Vec<PoolFireRecord>,
}

impl TickExecDomain {
    /// AsyncIdle 泵（`FUN_6f02eef0`）在 tick 域的显式入口＝tick 路钩接。
    ///
    /// 触发点（E-0231 事实G）：AsyncIdle handler `FUN_6f34d3d0` → 累加器
    /// `FUN_6f3617d0` → `>3.0` 周期回调 `FUN_6f36ffb0` → **`[CGameUI+0x258]==0`**
    /// → 泵体（泵内门 `[mgr+0x3c]==0` 由 [`AsyncIdlePumpInput::gate_mgr_3c_open`]
    /// 供给）。`cgameui_258_zero=false`＝handler 门拦截：泵零步进、零记录
    /// （与本域 `on_game_tick` 的门关早退同形）。
    ///
    /// 落档（证据序）：泵报告 → 每 (l) 队 fire 一条
    /// [`TriggerJournalOp::TimerFire`]（族索引/本队序号/到期/重臂/释放）＋
    /// 族2(l)/族3(l) 追加 [`TriggerJournalOp::FamilyDispatch`]（'(l)' 队身份
    /// 列＝主队/(l) 队可分）；**族1(l) 不发 FamilyDispatch**——族1 的派发执行
    /// 面是分发站（`execute_family1_fire`），{family}/shape 枚举无该值，且本域
    /// 对族1(l) 零派发（模块头「未接线」）。
    pub fn on_async_idle_pump(
        &mut self,
        cgameui_258_zero: bool,
        pump: AsyncIdlePumpInput,
    ) -> PoolFireTickReport {
        if !cgameui_258_zero {
            return PoolFireTickReport {
                cgameui_258_zero: false,
                pump: AsyncIdlePumpReport::default(),
                fires: Vec::new(),
            };
        }
        let pump_report = self.core.async_idle_pump.pump_step(pump);
        let mut fires = Vec::new();
        // 量子趟（轮序外层；内序＝三壳 call 序 0x6f0325c0→600→5e0）。
        for trio in &pump_report.quantum_walks {
            for (lane, step) in trio.iter().enumerate() {
                emit_lane_fires(&mut self.core, lane, step, &mut fires);
            }
        }
        // 尾段趟（`DAT_6fbb81d4(+0.0f)<=dt` 门开才有；同序单轮）。
        for (lane, step) in pump_report.tail_walks.iter().enumerate() {
            if let Some(step) = step {
                emit_lane_fires(&mut self.core, lane, step, &mut fires);
            }
        }
        PoolFireTickReport {
            cgameui_258_zero: true,
            pump: pump_report,
            fires,
        }
    }
}

/// 单 lane 步进报告的 fire 逐条落档＋记录（族2(l)/族3(l) 追加执行位边）。
fn emit_lane_fires(
    core: &mut TickExecCore,
    lane: usize,
    step: &FamilyStepReport,
    out: &mut Vec<PoolFireRecord>,
) {
    let Some(exec) = pool_lane_exec(lane) else {
        return;
    };
    for fire in &step.fired {
        core.journal_push(TriggerJournalOp::TimerFire {
            family: exec.family,
            node_seq: fire.seq,
            due: fire.due,
            rearmed: fire.rearmed,
            freed: fire.freed_to_freelist,
        });
        // 族2/3(l)＝vt+0x48 委托登记边（主队同形；'(l)' 队身份由 queue 列承载）。
        if let PoolFireExec::VtSlot48 = exec.exec {
            core.journal_push(TriggerJournalOp::FamilyDispatch {
                family: exec.family,
                walk_shell: exec.walk_shell,
                step_body: exec.walker,
                fire_body: exec.fire_body,
                queue_name: exec.queue_name,
                queue_offset: exec.queue_offset,
                shape: FamilyDispatchShape::VtSlot48,
            });
        }
        out.push(PoolFireRecord {
            lane: exec.lane,
            family: exec.family,
            exec: exec.exec,
            queue_name: exec.queue_name,
            queue_offset: exec.queue_offset,
            fire_body: exec.fire_body,
            node_seq: fire.seq,
            due: fire.due,
            rearmed: fire.rearmed,
            freed_to_freelist: fire.freed_to_freelist,
        });
    }
}

/// 族1(l) fire 未被派发的显式原因（审计/测试断言文案单源）。
pub const POOL_FAMILY1_L_TARGET_DOMAIN_UNWIRED: &str =
    "family1(l) dispatch target = per-queue seq->subscriber map (queue-scoped counter, WS12); product target map is main-queue single table -> cross-queue alias risk, no dispatch";

/// (l) 队 fire 记录内序（泵体内「推进支收割①/②」合并序＝到期序）。
pub const POOL_FIRE_ORDER_NOTE: &str =
    "fires follow pump order: quantum rounds (shell order 0x6f0325c0/600/5e0) then tail walks; within a lane, heap due order (seq tiebreak)";
