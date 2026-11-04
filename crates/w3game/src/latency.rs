//! 命令延迟记账（M5 DoD「命令延迟 ≤150ms」的测量面）。
//!
//! 客户端口径：**点击 → 首个可能含生效结果的帧到达**。实现为在收发点
//! 记两笔账——发包时记 `(当时的 ack 帧号, 时刻)`；收到帧号 **> ack** 的
//! 下行帧即结算（服务器把带 ack=T 的命令应用在 T 之后的第一批 tick，
//! 帧号 >T 的帧是第一个可能看见结果的帧）。这是玩家体感延迟的忠实
//! 下界（不含渲染与输入采样），也是 DoD 数字的取值面。
//!
//! §5.5：墙钟只进报告不进模拟——本件不触碰任何模拟路径；
//! 本机 localhost 数字只作形状断言（count/sane 界），≤150ms 判定归
//! 真机验收。

use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// 一段对局的命令延迟汇总（报告用）
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct LatencyReport {
    /// 已结算的发包数（命令批）
    pub count: usize,
    /// 算术平均
    pub mean: Duration,
    /// 中位（偶数取下中位——报告口径，不装精确）
    pub p50: Duration,
    /// 最大值
    pub max: Duration,
}

/// 收发两侧共用的延迟账本：发侧 [`Self::note_send`]，收侧 [`Self::note_frame`]
#[derive(Debug, Default)]
pub struct LatencyLog {
    /// 发出未结算的批：(发包时的 ack 帧号, 时刻)
    pending: VecDeque<(u32, Instant)>,
    samples: Vec<Duration>,
}

impl LatencyLog {
    /// 发出一批命令（`ack` = 本批随行的最新已知帧号）
    pub fn note_send(&mut self, ack: u32) {
        self.pending.push_back((ack, Instant::now()));
    }

    /// 收到一帧下行（`tick` = 帧号）：所有 ack < tick 的挂起批在此刻结算。
    /// 同一帧号重复到达（重连重放等）不结算（tick 须严格大于）
    pub fn note_frame(&mut self, tick: u32) {
        let now = Instant::now();
        while self.pending.front().is_some_and(|&(ack, _)| ack < tick) {
            let (_, sent) = self.pending.pop_front().expect("front 已确认存在");
            self.samples.push(now - sent);
        }
    }

    /// 观察位/未发包的会话 → count = 0
    pub fn report(&self) -> LatencyReport {
        let n = self.samples.len();
        if n == 0 {
            return LatencyReport::default();
        }
        // 中位需要有序账本：报告是低频冷路径，克隆排序可接受
        let mut sorted = self.samples.clone();
        sorted.sort();
        let sum: Duration = self.samples.iter().sum();
        LatencyReport {
            count: n,
            mean: sum / n as u32,
            p50: sorted[(n - 1) / 2],
            max: sorted[n - 1],
        }
    }

    /// 挂起未结算的批数（诊断：连接断开时残留 = 收不到回帧）
    pub fn unresolved(&self) -> usize {
        self.pending.len()
    }
}

#[cfg(test)]
mod tests;
