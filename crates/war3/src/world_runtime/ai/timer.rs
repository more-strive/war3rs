//! AI 线程定时器（`CAiThread::ScheduleTimer@0x6f892360` → E-0231 族 1 的
//! 一次性 `0xd01bf` 投递；E-0330 增补二 §3.2 消费）。
//!
//! **证据面（`evidence/summaries/e0330-drive-emu.txt` T01–T07 真字节）**
//! - `T01`：`ScheduleTimer(2.5)`→ 族 1、timer 对象=`th+0x44`、事件
//!   `0xd01bf`、`due=now+2.5`、`target=本线程`（一次性）。
//! - `T02`：`dur=0.0/-5.0` 钳至 `0x38d1b717`（`0.0001f`）。
//! - `T03`：`dur>120.0f` 分块——`250.5s`→`chunks=2`、软浮点余量
//!   `0x4128000c`（`10.5000114s`）、首段 `120.0s`、`due=now+120`。
//! - `T04`：重排取消旧节点（`old_node+0x10 |= 0x10000`）。
//! - `T06`：分块到期逐段推进——第 1 次余 `chunks=1`（零 fire）、第 2 次
//!   `chunks=0` 排余量（零 fire），末段到期才真 fire。
//! - `T05`：末段到期→事件号 `0xd01bf`、timer 清零、vt+0xc 直调
//!   `CAiThread::OnTimer`→`Run`。
//!
//! **接线**：节点入 `TimerDomain.families[0]` 堆、`targets[seq]=
//! FireTarget::AiThread{slot,thread}`；`TickExecDomain::on_game_tick` 的族 1
//! fire 分派到 [`crate::world_runtime::ai::drive::AiThreadDrive::on_thread_timer`]。
//! **与玩家延迟单位订单定时器解耦**（G3 负证：`0x6f8a1ac0`＝`jmp
//! 0x6f8953d0` 只排空 `[CAiPlayer+0x2dc]`，零触碰线程——C4：不并入本路由）。
//!
//! **已知偏差 U-AIC1**：`0x6f053df0`（软浮点 `fmod`）体未转录；本模块用已
//! 转录软原语 `soft_sub(dur, soft_mul(chunks, 120.0))` 复算余量，与引擎钉值
//! 差 12 ulp（`0x41280000` vs `0x4128000c`）。段数与段序按证据，仅末位差。

use std::collections::BTreeMap;

use crate::script_runtime::tick_exec::{FireTarget, TickExecCore};
use crate::tick_consumers::{FamilyCallback, TimerNode};
use crate::world_runtime::softfloat::{soft_mul, soft_sub};

/// 线程定时事件号（`0xd01bf`——`CAiThread::OnTimer` 的入参事件；T01/T05）。
pub const AI_THREAD_TIMER_EVENT: u32 = 0x000D_01BF;
/// `dur<=0` 的钳位值位型（`0x38d1b717` = `0.0001f`；T02）。
pub const TIMER_MIN_SECONDS_BITS: u32 = 0x38d1_b717;
/// `dur<=0` 的钳位值。
pub const TIMER_MIN_SECONDS: f32 = f32::from_bits(TIMER_MIN_SECONDS_BITS);
/// 单段上限（`120.0f`；T03）。
pub const TIMER_CHUNK_SECONDS: f32 = 120.0;

/// 一条线程定时计划（`CAgentTimer` ＋ 分块簿记的产品面）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThreadTimerPlan {
    /// 族 1 节点序号（与 JASS 定时器共用计数器）。
    pub seq: u32,
    /// 拥有者玩家槽。
    pub slot: i32,
    /// 线程槽号 0..5。
    pub thread: usize,
    /// 本段到期时刻（族 1 时刻域）。
    pub due: f32,
    /// 本段时长（首段/中间段=120.0，末段=余量）。
    pub segment: f32,
    /// 剩余整 120s 段数（含本次已排的这段）。
    pub remaining_chunks: u32,
    /// 末段余量（软浮点复算；U-AIC1）。
    pub remainder: f32,
}

/// 一次到期处置。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TimerExpiry {
    /// 真到期→投 `0xd01bf` 给线程。
    Fire,
    /// 分块/余量中间段→零 fire 重排（T06）。
    Rearm { segment: f32 },
}

/// 线程定时队列（每 `(玩家, 线程)` 至多一条挂单——重排即作废旧单，T04）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ThreadTimers {
    /// seq → 计划（已作废的 seq 不在表内）。
    plans: BTreeMap<u32, ThreadTimerPlan>,
    /// `(slot, thread)` → 当前挂单 seq。
    current: BTreeMap<(i32, usize), u32>,
    /// 累计投递数。
    pub armed: u32,
    /// 累计作废数（重排覆盖旧单）。
    pub cancelled: u32,
    /// 累计中间段重排数（零 fire）。
    pub rearmed: u32,
    /// 累计真到期数。
    pub fires: u32,
}

impl ThreadTimers {
    pub fn new() -> Self {
        Self::default()
    }

    /// 该线程当前挂单。
    pub fn plan(&self, slot: i32, thread: usize) -> Option<&ThreadTimerPlan> {
        self.current
            .get(&(slot, thread))
            .and_then(|seq| self.plans.get(seq))
    }

    /// 是否有挂单。
    pub fn is_armed(&self, slot: i32, thread: usize) -> bool {
        self.current.contains_key(&(slot, thread))
    }

    /// `ScheduleTimer`（§3.2 全形）：作废旧单 → 钳非正时长 → 分块 → 入族 1 堆。
    ///
    /// 返回本次首段挂单计划（`due`/`segment`/`remaining_chunks`/`remainder`
    /// 即 T01/T03 的对账读面）。
    pub fn schedule(
        &mut self,
        core: &mut TickExecCore,
        slot: i32,
        thread: usize,
        now: f32,
        duration: f32,
    ) -> ThreadTimerPlan {
        // 重排取消旧节点（T04）。
        self.cancel(core, slot, thread);
        // `dur<=0` 钳 0.0001f（T02；NaN 亦落此支——引擎 `comiss` 判非正同形）。
        let dur = if duration > 0.0 {
            duration
        } else {
            TIMER_MIN_SECONDS
        };
        // 分块：整数商＝整段数，余量＝软浮点减法复核（U-AIC1）。
        let chunks = if dur > TIMER_CHUNK_SECONDS {
            (dur / TIMER_CHUNK_SECONDS).trunc() as u32
        } else {
            0
        };
        let remainder = if chunks == 0 {
            0.0
        } else {
            soft_sub(dur, soft_mul(chunks as f32, TIMER_CHUNK_SECONDS))
        };
        let segment = if chunks >= 1 {
            TIMER_CHUNK_SECONDS
        } else {
            dur
        };
        let seq = core.next_node_seq_crate();
        let plan = ThreadTimerPlan {
            seq,
            slot,
            thread,
            due: now + segment,
            segment,
            remaining_chunks: chunks,
            remainder,
        };
        self.push(core, plan);
        plan
    }

    /// 作废该线程的挂单（重排/线程收尾）；返回是否确有旧单。
    pub fn cancel(&mut self, core: &mut TickExecCore, slot: i32, thread: usize) -> bool {
        let Some(seq) = self.current.remove(&(slot, thread)) else {
            return false;
        };
        self.plans.remove(&seq);
        core.cancel_family1_seq(seq);
        core.clear_fire_target(seq);
        self.cancelled += 1;
        true
    }

    /// 到期处置（族 1 fire 分派面）：分块推进 → 末段 → 真 fire。
    ///
    /// 返回 `None` 表示该 seq 已不在册（作废或重复投递——引擎侧等同
    /// 「timer 已清零」，T05 末态）。
    pub fn on_expire(
        &mut self,
        core: &mut TickExecCore,
        seq: u32,
        now: f32,
    ) -> Option<TimerExpiry> {
        let plan = *self.plans.get(&seq)?;
        // 先扣本段。
        if plan.remaining_chunks >= 1 {
            let mut next = plan;
            next.remaining_chunks -= 1;
            if next.remaining_chunks >= 1 {
                next.segment = TIMER_CHUNK_SECONDS;
                next.due = now + TIMER_CHUNK_SECONDS;
                self.push(core, next);
                self.rearmed += 1;
                return Some(TimerExpiry::Rearm {
                    segment: TIMER_CHUNK_SECONDS,
                });
            }
            if next.remainder > 0.0 {
                next.segment = next.remainder;
                next.due = now + next.remainder;
                next.remainder = 0.0;
                self.push(core, next);
                self.rearmed += 1;
                return Some(TimerExpiry::Rearm {
                    segment: next.segment,
                });
            }
        }
        // 真到期（`0xd01bf`）。
        self.plans.remove(&seq);
        self.current.remove(&(plan.slot, plan.thread));
        self.fires += 1;
        Some(TimerExpiry::Fire)
    }

    /// 世界不活跃/线程已亡时的丢弃（`OnTimer` 首门拦截：零执行零重排，T07）。
    pub fn discard(&mut self, seq: u32) -> bool {
        let Some(plan) = self.plans.remove(&seq) else {
            return false;
        };
        self.current.remove(&(plan.slot, plan.thread));
        true
    }

    /// 入堆＋登记订阅目标。
    fn push(&mut self, core: &mut TickExecCore, plan: ThreadTimerPlan) {
        core.set_fire_target(
            plan.seq,
            FireTarget::AiThread {
                slot: plan.slot,
                thread: plan.thread,
            },
        );
        core.timer_domain.insert(
            0,
            TimerNode {
                due_04: plan.due,
                // 一次性：周期位清（T01 单发）。
                flags_010: 0,
                enabled_012: 1,
                seq_014: plan.seq,
                // 族 1=Relation Dispatch：回调形状同族（分派目标由
                // `FireTarget` 定，不走 JASS 分发站）。
                callback: FamilyCallback::DispatchStation,
                period: 0.0,
            },
        );
        self.plans.insert(plan.seq, plan);
        self.current.insert((plan.slot, plan.thread), plan.seq);
        self.armed += 1;
    }
}
