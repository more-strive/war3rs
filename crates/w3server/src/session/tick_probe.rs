//! 全径逐 tick 墙钟探针（capacity §7 批二）：量的是**会话整拍**——
//! 命令生效 + 迷雾可见集 + 泵推进 + 按玩家 diff/编码入队（`Match::tick`
//! 全函数），与 192 刀 bridge 进程内 `g.step()` 口径互补：两者之差 =
//! 会话/迷雾/编码面的开销上界。**只进报告不进模拟**（§5.5）：探针在
//! tick 首尾取墙钟，不参与任何模拟决策、不改变遍历序；未挂载
//! （[`Match::with_tick_probe`] 缺席）= `Option` 空分支零开销。

use std::sync::Mutex;

/// 会话整拍耗时探针。写者只有模拟线程（w3net sim_loop 逐拍调
/// `Match::tick`），读者在局末快照——锁无竞争，20Hz 下开销可忽略。
pub struct TickProbe {
    inner: Mutex<ProbeInner>,
}

#[derive(Default)]
struct ProbeInner {
    /// 逐 tick 耗时（µs；饱和记 `u32::MAX` ≈ 71.6 min——分布照实含尾）
    samples_us: Vec<u32>,
    sum_us: u64,
}

/// [`TickProbe::snapshot`] 的读出面：分布统计（分位数对样本全排序取点，
/// 与 192 soak 的 `q()` 同口径）
#[derive(Debug, Clone)]
pub struct TickStats {
    pub ticks: u64,
    pub avg_us: f64,
    pub p50_us: u32,
    pub p90_us: u32,
    pub p99_us: u32,
    pub max_us: u32,
}

impl Default for TickProbe {
    fn default() -> Self {
        Self::new()
    }
}

impl TickProbe {
    pub fn new() -> Self {
        TickProbe {
            inner: Mutex::new(ProbeInner::default()),
        }
    }

    /// 一拍的耗时入册（`Match::tick` 首尾墙钟差）
    pub(crate) fn record_us(&self, d: std::time::Duration) {
        let us = d.as_micros().min(u32::MAX as u128) as u32;
        let mut inner = self.inner.lock().expect("tick probe 锁");
        inner.samples_us.push(us);
        inner.sum_us += us as u64;
    }

    /// 局末（或任意时刻）读分布：样本拷贝排序取分位点
    pub fn snapshot(&self) -> TickStats {
        let inner = self.inner.lock().expect("tick probe 锁");
        let ticks = inner.samples_us.len() as u64;
        if ticks == 0 {
            return TickStats {
                ticks: 0,
                avg_us: 0.0,
                p50_us: 0,
                p90_us: 0,
                p99_us: 0,
                max_us: 0,
            };
        }
        let mut sorted = inner.samples_us.clone();
        sorted.sort_unstable();
        let q = |p: f64| -> u32 {
            let i = ((sorted.len() as f64 - 1.0) * p).round() as usize;
            sorted[i.min(sorted.len() - 1)]
        };
        TickStats {
            ticks,
            avg_us: inner.sum_us as f64 / ticks as f64,
            p50_us: q(0.50),
            p90_us: q(0.90),
            p99_us: q(0.99),
            max_us: sorted[sorted.len() - 1],
        }
    }
}

/// 挂探针的装配面（impl Match 续块——123 拆法 host 先例；探针字段与
/// `tick()` 包裹住 session.rs，本文件是探针本体 + 挂载入口）。
impl super::Match {
    /// 挂逐 tick 墙钟探针（capacity §7 批二）：调用方持 `Arc` 克隆在局末
    /// [`TickProbe::snapshot`] 读分布
    pub fn with_tick_probe(mut self, probe: std::sync::Arc<TickProbe>) -> Self {
        self.tick_probe = Some(probe);
        self
    }
}

#[cfg(test)]
mod tests;
