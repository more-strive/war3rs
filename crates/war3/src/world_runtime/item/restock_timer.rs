//! `CAgentTimer` 四原语模型（E-0309 增补五 事实五，I24；闭合 `U-I15`）。
//!
//! vt `0x6f952aa0`；常数：分块基 `[0x6fbb8324] = 120.0f`、最小延迟下界
//! `[0x6fb59394] = 0.0001f`（`0x38d1b717`）。
//!
//! - **`Arm@0x6f0437e0 → vt+0x08@0x6f0430d0`**：已武装先 `Cancel`；`chunks = int(dur)/120`、
//!   `tail = fmod(dur,120.0f)`（`0x6f053df0`）；`chunks >= 1` 置 `bit4(0x10)` 并入队
//!   `max(120.0f, 1e-4f)`；`chunks == 0` 清 `bit4` 并入队 `max(tail, 1e-4f)`；
//! - **`Cancel@0x6f0434f0`**：节点非周期时置 `[node+0x10] |= 0x10000`；清武装、清
//!   `flags &= ~6`（保留 `bit4`）；
//! - **`GetDuration@0x6f043600`**：未武装 `0.0f`；`total_chunks != 0` →
//!   `软加(软乘(total_chunks,120.0f), rem_tail)`；否则读队列节点延迟 `[[+0xc]+8]`；
//! - **`GetRemaining@0x6f043900`**：未武装 `0.0f`；`total_chunks > 0` →
//!   `(rem_chunks > 1 ? 软乘(rem_chunks-1,120.0f) : 0.0f) +ₛ (expire −ₛ now)
//!    +ₛ (rem_chunks > 0 ? rem_tail : 0.0f)`；否则 `expire −ₛ now`。
//!
//! 证据缺口：`0x6f053df0`（`fmod` 近邻）的输入输出位型契约未取证——[`split_chunks`]
//! 是唯一落点，消费方按 `trunc(dur) / 120`＋`fmod` 的 IEEE 语义实现并在测试锁定；
//! 后续接入点＝[`AgentTimer::arm`]。`expire − now` 由计时器管理器给入
//! （[`AgentTimer::remaining`] 的参数），本模型不持有时钟。

use crate::world_runtime::softfloat::{soft_add, soft_mul, soft_sub};

/// 分块基（`[0x6fbb8324]`）。
pub const CHUNK_BASE: f32 = 120.0;
/// 最小延迟下界（`[0x6fb59394]`，`0x38d1b717`）。
pub const MIN_DELAY: f32 = 1.0e-4;
/// `flags +0x10` bit1：周期。
pub const TIMER_FLAG_PERIODIC: u32 = 0x02;
/// `flags +0x10` bit2：备选时钟队列。
pub const TIMER_FLAG_ALT_CLOCK: u32 = 0x04;
/// `flags +0x10` bit4：多分块。
pub const TIMER_FLAG_MULTI_CHUNK: u32 = 0x10;
/// 取消挂起位（`[node+0x10] |= 0x10000`）。
pub const TIMER_CANCEL_PENDING: u32 = 0x1_0000;

/// `0x6f053df0` 的输入输出契约（U 缺口）：把时长拆为满块数＋尾部。
///
/// 返 `(chunks, tail)`；`chunks = trunc(dur)/120`（整数除法），`tail = fmod(dur,120.0f)`。
/// IEEE 语义：`250.5 → (2, 10.5)`；`0.0 → (0, 0.0)`；`119.999 → (0, 119.999)`。
pub fn split_chunks(duration: f32) -> (u16, f32) {
    let chunks = (duration as i64).div_euclid(120) as u16;
    let tail = duration % CHUNK_BASE;
    (chunks, tail)
}

fn clamp_delay(d: f32) -> f32 {
    if d < MIN_DELAY {
        MIN_DELAY
    } else {
        d
    }
}

/// `CAgentTimer` 可观察状态。
#[derive(Debug, Clone, PartialEq)]
pub struct AgentTimer {
    /// `+0x0c != 0`（节点已武装）。
    pub armed: bool,
    /// `+0x10` flags（bit1 周期／bit2 备选时钟／bit4 多分块／`0x10000` 取消挂起）。
    pub flags_0x10: u32,
    /// 队列节点周期位 `([node+0x12] & 1)`（`Cancel` 的 `0x10000` 条件）。
    pub node_periodic: bool,
    /// `+0x14` 总块数。
    pub total_chunks_0x14: u16,
    /// `+0x16` 剩余块数。
    pub rem_chunks_0x16: u16,
    /// `+0x18` 尾段量。
    pub rem_tail_0x18: f32,
    /// 入队延迟（`[[+0xc]+8]`；`total_chunks == 0` 时 `GetDuration` 直接读它）。
    pub queued_delay: f32,
}

impl Default for AgentTimer {
    fn default() -> Self {
        AgentTimer {
            armed: false,
            flags_0x10: 0,
            node_periodic: false,
            total_chunks_0x14: 0,
            rem_chunks_0x16: 0,
            rem_tail_0x18: 0.0,
            queued_delay: 0.0,
        }
    }
}

impl AgentTimer {
    pub fn new() -> Self {
        Self::default()
    }

    /// `Arm@0x6f0437e0`：已武装先取消；满块 → `bit4`＋入队 120；无满块 → 清 `bit4`＋
    /// 入队 `max(tail, 1e-4)`（`0.0s → 0.0001f`）。
    pub fn arm(&mut self, duration: f32) {
        if self.armed {
            self.cancel();
        }
        let (chunks, tail) = split_chunks(duration);
        self.total_chunks_0x14 = chunks;
        self.rem_chunks_0x16 = chunks;
        self.rem_tail_0x18 = tail;
        if chunks >= 1 {
            self.flags_0x10 |= TIMER_FLAG_MULTI_CHUNK;
            self.queued_delay = clamp_delay(CHUNK_BASE);
            self.node_periodic = true;
        } else {
            self.flags_0x10 &= !TIMER_FLAG_MULTI_CHUNK;
            self.queued_delay = clamp_delay(tail);
            self.node_periodic = false;
        }
        self.armed = true;
    }

    /// `Cancel@0x6f0434f0`：非周期节点置 `0x10000`；清武装与 `bit1|bit2`（保留 `bit4`）。
    pub fn cancel(&mut self) {
        if self.armed && !self.node_periodic {
            self.flags_0x10 |= TIMER_CANCEL_PENDING;
        }
        self.armed = false;
        self.flags_0x10 &= !(TIMER_FLAG_PERIODIC | TIMER_FLAG_ALT_CLOCK);
        self.queued_delay = 0.0;
    }

    /// `GetDuration@0x6f043600`：未武装 `0.0f`；满块 → `软加(软乘(n,120),tail)`；
    /// 否则读节点延迟。
    pub fn duration(&self) -> f32 {
        if !self.armed {
            return 0.0;
        }
        if self.total_chunks_0x14 != 0 {
            soft_add(
                soft_mul(self.total_chunks_0x14 as f32, CHUNK_BASE),
                self.rem_tail_0x18,
            )
        } else {
            self.queued_delay
        }
    }

    /// `GetRemaining@0x6f043900`：`expire_minus_now`＝管理器给的 `expire −ₛ now`。
    pub fn remaining(&self, expire_minus_now: f32) -> f32 {
        if !self.armed {
            return 0.0;
        }
        if self.total_chunks_0x14 != 0 {
            let chunked = if self.rem_chunks_0x16 > 1 {
                soft_mul((self.rem_chunks_0x16 - 1) as f32, CHUNK_BASE)
            } else {
                0.0
            };
            let tail = if self.rem_chunks_0x16 > 0 {
                self.rem_tail_0x18
            } else {
                0.0
            };
            soft_add(soft_add(chunked, expire_minus_now), tail)
        } else {
            soft_sub(expire_minus_now, 0.0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_chunks_matches_fmod_contract() {
        assert_eq!(split_chunks(250.5), (2, 10.5));
        assert_eq!(split_chunks(0.0), (0, 0.0));
        assert_eq!(split_chunks(119.999), (0, 119.999));
        assert_eq!(split_chunks(120.0), (1, 0.0));
        assert_eq!(split_chunks(240.0), (2, 0.0));
    }

    #[test]
    fn arm_short_clamps_to_min_delay() {
        let mut t = AgentTimer::new();
        t.arm(0.0);
        assert!(t.armed);
        assert_eq!(t.total_chunks_0x14, 0);
        assert_eq!(t.queued_delay, MIN_DELAY, "0.0s → 0.0001f");
        assert_eq!(t.flags_0x10 & TIMER_FLAG_MULTI_CHUNK, 0);
        assert_eq!(t.duration(), MIN_DELAY);
        assert_eq!(t.remaining(0.35), 0.35, "无满块 → expire−now");
    }

    #[test]
    fn arm_long_sets_multi_chunk_and_duration() {
        let mut t = AgentTimer::new();
        t.arm(250.5);
        assert_eq!(t.total_chunks_0x14, 2);
        assert_eq!(t.rem_chunks_0x16, 2);
        assert_eq!(t.rem_tail_0x18, 10.5);
        assert_eq!(
            t.flags_0x10 & TIMER_FLAG_MULTI_CHUNK,
            TIMER_FLAG_MULTI_CHUNK
        );
        assert_eq!(t.queued_delay, CHUNK_BASE);
        assert_eq!(t.duration(), 250.5);
        // rem_chunks=2 → 120 + (expire−now) + tail；expire−now=120 时回满 250.5。
        assert_eq!(t.remaining(120.0), 250.5);
        assert_eq!(t.remaining(0.0), 130.5);
    }

    #[test]
    fn cancel_pending_only_for_short_timer_and_preserves_bit4() {
        let mut t = AgentTimer::new();
        t.arm(250.5);
        t.cancel();
        assert!(!t.armed);
        assert_eq!(
            t.flags_0x10 & TIMER_CANCEL_PENDING,
            0,
            "周期节点不置取消挂起"
        );
        assert_eq!(
            t.flags_0x10 & TIMER_FLAG_MULTI_CHUNK,
            TIMER_FLAG_MULTI_CHUNK,
            "cancel 保留 bit4"
        );
        assert_eq!(t.duration(), 0.0, "取消后时长 0");
        assert_eq!(t.remaining(5.0), 0.0);

        let mut s = AgentTimer::new();
        s.arm(0.5);
        s.cancel();
        assert_eq!(
            s.flags_0x10 & TIMER_CANCEL_PENDING,
            TIMER_CANCEL_PENDING,
            "非周期节点置 0x10000"
        );
    }

    #[test]
    fn rearm_cancels_previous() {
        let mut t = AgentTimer::new();
        t.arm(0.5);
        t.arm(300.0);
        assert!(t.armed);
        assert_eq!(t.total_chunks_0x14, 2);
        assert_eq!(t.queued_delay, CHUNK_BASE);
    }
}
