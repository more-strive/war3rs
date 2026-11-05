//! w3g（原版 Warcraft III 录像）对拍（4.4 余量——4.3 三件 [36 走读 +
//! 41/104 长度表 + 110 驱动] 解锁后落地）。
//!
//! 与 [`super::diff`]（W3RP 对拍：录像 vs 录像，含世界哈希检查点）互补：
//! 原版 w3g 没有我们的检查点/终局哈希，可比面是**命令流本身**——
//! 同一局的两份录制（如两个客户端各自落盘）命令流应逐条一致；不一致
//! 即录制侧分叉（客户端版本/写盘中断/文件损坏），解析侧任何漂移也会
//! 在这里现形（长度表/时间线走读是同一条链）。
//!
//! 判读口径（对齐 W3RP 版）：
//! - **可比性预检**：版本/build/初始化种子/槽数不同 → 不可比（种子是
//!   房主 war3.exe 运行毫秒——同局必同值，见 [`crate::w3g`] 模块注释）；
//! - **动作流逐条对拍**（全局流序 = 文件序：TimeSlot → 命令块 → 动作，
//!   引擎的确定序）：首条差异钉到 流序号/玩家/时刻/动作 id+载荷快照；
//!   一侧先尽 = 命令流截断形；
//! - **单侧独有玩家**：一侧有动作另一侧整玩家缺席（玩家表/槽位漂移形）；
//! - 聊天流不一致只记信息位（不入 [`W3gDiffReport::identical`]——聊天
//!   非模拟输入，先于命令差异报警会造成误读）。

use std::collections::BTreeSet;

use crate::w3g::{parse_seed, parse_timeline, walk_actions, TimedAction, W3gError};

/// 差异点的动作侧写（id + 载荷快照——报告要能脱离原文件自持）
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W3gActionRecord {
    pub ms: u32,
    pub player: u8,
    pub id: u8,
    pub payload: Vec<u8>,
}

impl W3gActionRecord {
    fn of(t: &TimedAction<'_>) -> Self {
        Self {
            ms: t.ms,
            player: t.player,
            id: t.action.id,
            payload: t.action.payload.to_vec(),
        }
    }
}

/// 一处动作流差异：全局流序 index 处两侧各自的动作（一侧缺 = None
/// ——命令流先尽形）
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W3gActionDiff {
    /// 全局动作流序号（0 基；文件序 = TimeSlot→命令块→动作的展开序）
    pub index: usize,
    pub a: Option<W3gActionRecord>,
    pub b: Option<W3gActionRecord>,
}

/// w3g 对拍报告；[`W3gDiffReport::identical`] 汇总判读
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct W3gDiffReport {
    /// 可比性失败原因（版本/种子/槽数不同）——其余字段仍尽力填到
    /// 分叉为止，但解读无效
    pub incomparable: Option<String>,
    /// 动作流首个差异（None = 逐条一致）
    pub first_action_diff: Option<W3gActionDiff>,
    /// 只在 A / B 出过动作的玩家（玩家表漂移形；升序）
    pub players_only_a: Vec<u8>,
    pub players_only_b: Vec<u8>,
    /// 两侧动作总数（诊断）
    pub action_counts: (usize, usize),
    /// 两侧最后 TimeSlot 累计时刻（毫秒）
    pub end_ms: (u32, u32),
    /// 聊天流不一致（信息位，不入 identical——见模块注释）
    pub chat_differs: bool,
}

impl W3gDiffReport {
    /// 两份录像动作流逐条一致（Desync 命令以此定成败，可当门禁用）
    pub fn identical(&self) -> bool {
        self.incomparable.is_none()
            && self.first_action_diff.is_none()
            && self.players_only_a.is_empty()
            && self.players_only_b.is_empty()
    }
}

/// 对拍两份原版 w3g 录像（字节入字节出；任一侧解析失败整对 Err——
/// 宁拒不硬解，与 w3g 走读同纪律）
pub fn diff_w3g(a: &[u8], b: &[u8]) -> Result<W3gDiffReport, W3gError> {
    let (sa, sb) = (parse_seed(a)?, parse_seed(b)?);
    let (ta, tb) = (walk_actions(a)?, walk_actions(b)?);
    let (la, lb) = (parse_timeline(a)?, parse_timeline(b)?);

    let mut report = W3gDiffReport::default();
    if sa.game_version != sb.game_version || sa.build != sb.build {
        report.incomparable = Some(format!(
            "版本不同（1.{}/build {} vs 1.{}/build {}）",
            sa.game_version, sa.build, sb.game_version, sb.build
        ));
    } else if sa.seed != sb.seed {
        report.incomparable = Some(format!(
            "初始化种子不同（{} vs {}）——可能根本不是同一局",
            sa.seed, sb.seed
        ));
    } else if sa.slot_count != sb.slot_count {
        report.incomparable = Some(format!(
            "槽数不同（{} vs {}）——槽位表不一致",
            sa.slot_count, sb.slot_count
        ));
    }

    // 动作流：全局文件序逐条对拍（同时刻跨玩家的发布序由引擎定死，
    // 文件序即规范序）。等长且全同才算一致；长度差 = 命令流先尽形
    let (na, nb) = (ta.len(), tb.len());
    report.action_counts = (na, nb);
    for i in 0..na.min(nb) {
        let (ra, rb) = (ta.get(i).expect("下标在建表时已核"), tb.get(i).expect("同"));
        let same = ra.ms == rb.ms
            && ra.player == rb.player
            && ra.action.id == rb.action.id
            && ra.action.payload == rb.action.payload;
        if !same {
            report.first_action_diff = Some(W3gActionDiff {
                index: i,
                a: Some(W3gActionRecord::of(&ra)),
                b: Some(W3gActionRecord::of(&rb)),
            });
            break;
        }
    }
    if report.first_action_diff.is_none() && na != nb {
        let (longer_a, i) = (na > nb, na.min(nb));
        let t = if longer_a { &ta } else { &tb }
            .get(i)
            .expect("长侧多出的首条");
        report.first_action_diff = Some(W3gActionDiff {
            index: i,
            a: longer_a.then(|| W3gActionRecord::of(&t)),
            b: (!longer_a).then(|| W3gActionRecord::of(&t)),
        });
    }

    // 玩家集合（只看动作出现面——槽位表是启动段声明，动作缺席的空槽
    // 不构成对拍信号）
    let (pa, pb): (BTreeSet<u8>, BTreeSet<u8>) = (
        (0..na).map(|i| ta.get(i).expect("同上").player).collect(),
        (0..nb).map(|i| tb.get(i).expect("同上").player).collect(),
    );
    report.players_only_a = pa.difference(&pb).copied().collect();
    report.players_only_b = pb.difference(&pa).copied().collect();
    report.end_ms = (la.end_ms, lb.end_ms);
    report.chat_differs = la.chat != lb.chat;
    Ok(report)
}

#[cfg(test)]
mod tests;
