//! 双录像 desync 对拍（4.4 v1）：同一对局的两个 W3RP 文件逐记录比对，
//! 把"什么时候开始不一样"钉到具体 tick 与具体命令——与单录像回放
//! （[`Replay::play`](crate::Replay::play) 的"重放分叉"）互补：
//! 单录像对拍 = 录像 vs 本程序；本域 = 录像 vs 录像（两台服务器/两个版本/
//! 干预前后）。纯文件分析，零模拟依赖。
//!
//! 判读口径（按排障因果排序）：
//! - **命令差异先行**：首个命令不同（含一侧缺命令）→ 哈希分叉只是后果
//!   ——先查输入（网络定序/客户端版本/命令注入）；
//! - **命令流一致而哈希分叉**：同输入不同输出 = 模拟非确定性或版本漂移
//!   的铁证——查 §5.5 纪律（遍历序/浮点/RNG）；
//! - **前缀一致一份先完**：截断/写入中断形；
//! - 起始哈希/初始化/槽位/帧率不同 → 不可比（可能根本是两局）。

use crate::model::{OrderRecord, Record, Replay};
use w3proto::Tick;

mod w3g;

pub use w3g::{diff_w3g, W3gActionDiff, W3gActionRecord, W3gDiffReport};

/// 一处命令差异：两侧各自的首个不同命令记录（一侧缺 = None——
/// 典型形：一侧命令流提前结束，长侧多出的首条即差异点）
#[derive(Debug, Clone, PartialEq)]
pub struct OrderDiff {
    pub tick: Tick,
    pub a: Option<OrderRecord>,
    pub b: Option<OrderRecord>,
}

/// 一处检查点哈希分叉
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HashDivergence {
    pub tick: Tick,
    pub a: u64,
    pub b: u64,
}

/// desync 对拍报告；[`DesyncReport::identical`] 汇总判读
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DesyncReport {
    /// 可比性失败原因（帧率/初始化/起始哈希/槽位不同）——其余字段仍
    /// 尽力填到分叉为止，但解读无效
    pub incomparable: Option<String>,
    /// 首个命令差异（None = 命令流逐条一致）
    pub first_order_diff: Option<OrderDiff>,
    /// 首个检查点哈希分叉（None = 检查点逐个一致；End 终局哈希计入）
    pub first_hash_divergence: Option<HashDivergence>,
    /// 前缀一致而长度不同：后结束的一侧（'a'/'b'）
    pub longer_side: Option<char>,
    /// 共同前缀末 tick
    pub common_end_tick: Tick,
}

impl DesyncReport {
    /// 两份录像逐记录一致（Desync 命令以此定成败，可当门禁用）
    pub fn identical(&self) -> bool {
        self.incomparable.is_none()
            && self.first_order_diff.is_none()
            && self.first_hash_divergence.is_none()
            && self.longer_side.is_none()
    }
}

/// 命令流（文件顺序 = 定序后的规范序）
fn orders(r: &Replay) -> Vec<OrderRecord> {
    r.records
        .iter()
        .filter_map(|rec| match rec {
            Record::Order(o) => Some(*o),
            _ => None,
        })
        .collect()
}

/// 检查点形态（End 终局哈希算最后一个状态点）
fn checkpoints(r: &Replay) -> Vec<(Tick, u64)> {
    r.records
        .iter()
        .filter_map(|rec| match rec {
            Record::Checkpoint { tick, hash } => Some((*tick, *hash)),
            Record::End { tick, hash, .. } => Some((*tick, *hash)),
            Record::Order(_) => None,
        })
        .collect()
}

/// 对拍两份录像：可比性预检 → 命令流逐条对拍 → 检查点逐个对拍。
/// 各走到首个分叉即止（报告要的是第一处，不是全部）
pub fn diff(a: &Replay, b: &Replay) -> DesyncReport {
    let mut report = DesyncReport::default();
    if a.tick_rate != b.tick_rate {
        report.incomparable = Some(format!("帧率不同（{} vs {}）", a.tick_rate, b.tick_rate));
    } else if a.setup != b.setup {
        report.incomparable = Some(format!("初始化不同（{:?} vs {:?}）", a.setup, b.setup));
    } else if a.start_hash != b.start_hash {
        report.incomparable = Some(format!(
            "起始哈希不同（{:#018x} vs {:#018x}）——可能根本不是同一局",
            a.start_hash, b.start_hash
        ));
    } else if a.slots != b.slots {
        report.incomparable = Some("槽位表不同".into());
    }

    // 命令流：逐条对拍到首个差异；等长且全同才算一致，长度差 = 缺命令形
    let (va, vb) = (orders(a), orders(b));
    for (ra, rb) in va.iter().zip(vb.iter()) {
        if ra != rb {
            report.first_order_diff = Some(OrderDiff {
                tick: ra.tick.min(rb.tick),
                a: Some(*ra),
                b: Some(*rb),
            });
            break;
        }
    }
    if report.first_order_diff.is_none() && va.len() != vb.len() {
        let i = va.len().min(vb.len());
        let (extra, longer) = if va.len() > vb.len() {
            (&va[i], 'a')
        } else {
            (&vb[i], 'b')
        };
        report.first_order_diff = Some(OrderDiff {
            tick: extra.tick,
            a: (va.len() > vb.len()).then_some(*extra),
            b: (vb.len() > va.len()).then_some(*extra),
        });
        report.longer_side = Some(longer);
    }

    // 检查点（含终局）：逐个对拍到首个分叉；长度差归前缀一致形
    let (ca, cb) = (checkpoints(a), checkpoints(b));
    for ((ta, ha), (tb, hb)) in ca.iter().zip(cb.iter()) {
        if (ta, ha) != (tb, hb) {
            report.first_hash_divergence = Some(HashDivergence {
                tick: (*ta).min(*tb),
                a: *ha,
                b: *hb,
            });
            break;
        }
    }
    if report.first_hash_divergence.is_none() && ca.len() != cb.len() {
        report.longer_side = Some(if ca.len() > cb.len() { 'a' } else { 'b' });
    }

    report.common_end_tick = a.last_tick().min(b.last_tick());
    report
}

#[cfg(test)]
mod tests;
