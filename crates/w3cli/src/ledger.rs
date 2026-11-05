//! `w3cli ledger <file>`：验收台账（第一百六十九刀 `serve --ledger`）的
//! 分析面——acceptance 真人链第 4 条「记录每项操作、拒绝和网络流」的
//! 「分析」半边。台账是 TSV 事件流（事件族文档见 `w3net/src/server/
//! ledger.rs`）；本模块只读解析、零状态、可单测。
//!
//! 输出四块：进出场时间线（含被拒加入）、逐玩家操作与命令形分布、
//! 拒绝三族分解（R 受理 / A 生效期 / K 未来 ack，按 code 聚合）、
//! 帧账（sent/lagged/keyframes 与丢帧率）+ 终局行。未识别行如实计数
//! （格式前向兼容的护栏——新增事件族不炸分析器）。

use std::collections::BTreeMap;
use std::fmt::Write as _;

/// 一份台账的分析结果（`summarize` 产出，`render` 消费）
#[derive(Debug, Default, PartialEq)]
pub struct Summary {
    /// (player, name, spectator, rejoin) → 入场 tick
    pub joins: Vec<(u8, String, bool, bool)>,
    /// 被拒加入：(name, reason)
    pub refused: Vec<(String, String)>,
    /// 离场：(player, name) → tick
    pub leaves: Vec<(u8, String)>,
    /// 逐玩家操作计数
    pub cmds: BTreeMap<u8, u64>,
    /// 命令形分布（order= 前缀到 `{`）：Move/Attack/Stop/…
    pub order_kinds: BTreeMap<String, u64>,
    /// 拒绝三族按 code 聚合：R/A/K
    pub rejects: BTreeMap<char, BTreeMap<String, u64>>,
    /// 帧账累计（sent, lagged, keyframes）
    pub frames: (u64, u64, u64),
    /// 终局行（winner, tick, hash 十六进制）——未终局为 None
    pub over: Option<(u8, u32, String)>,
    /// 未识别行数（护栏指标：新增事件族不该静默丢失）
    pub unknown_lines: u64,
}

/// 取 `载荷列` 里 `key=` 的值（到下一制表符；无该键 = None）
fn field<'a>(cols: &'a [&'a str], key: &str) -> Option<&'a str> {
    let p = format!("{key}=");
    cols.iter()
        .find(|c| c.starts_with(&p))
        .map(|c| &c[p.len()..])
}

/// 解析整份台账文本（`#` 头注释行跳过；kind 列后的列序无关）
pub fn summarize(text: &str) -> Summary {
    let mut s = Summary::default();
    for line in text.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        let (kind, tick) = (cols.first().copied().unwrap_or(""), cols.get(1));
        let _ = tick;
        match kind {
            "J" => {
                let (Ok(p), Some(name)) = (
                    field(&cols, "player").unwrap_or("0").parse::<u8>(),
                    field(&cols, "name"),
                ) else {
                    s.unknown_lines += 1;
                    continue;
                };
                s.joins.push((
                    p,
                    name.to_string(),
                    field(&cols, "spec").is_some_and(|v| v == "true"),
                    field(&cols, "rejoin").is_some_and(|v| v == "true"),
                ));
            }
            "Jf" => {
                if let (Some(name), Some(reason)) = (field(&cols, "name"), field(&cols, "reason")) {
                    s.refused.push((name.to_string(), reason.to_string()));
                } else {
                    s.unknown_lines += 1;
                }
            }
            "L" => {
                if let (Ok(p), Some(name)) = (
                    field(&cols, "player").unwrap_or("0").parse::<u8>(),
                    field(&cols, "name"),
                ) {
                    s.leaves.push((p, name.to_string()));
                } else {
                    s.unknown_lines += 1;
                }
            }
            "C" => {
                let Ok(p) = field(&cols, "player").unwrap_or("0").parse::<u8>() else {
                    s.unknown_lines += 1;
                    continue;
                };
                *s.cmds.entry(p).or_default() += 1;
                // order=Move { unit: … } → 形名取到 ' {' 或行尾
                if let Some(o) = field(&cols, "order") {
                    let kind = o.split(" {").next().unwrap_or(o).trim();
                    *s.order_kinds.entry(kind.to_string()).or_default() += 1;
                }
            }
            "R" | "A" | "K" => {
                let fam = kind.chars().next().expect("kind 非空");
                let code = field(&cols, "code")
                    .or_else(|| field(&cols, "ack"))
                    .unwrap_or("?")
                    .to_string();
                *s.rejects.entry(fam).or_default().entry(code).or_default() += 1;
            }
            "F" => {
                let g = |k: &str| {
                    field(&cols, k)
                        .and_then(|v| v.parse::<u64>().ok())
                        .unwrap_or(0)
                };
                s.frames.0 += g("sent");
                s.frames.1 += g("lagged");
                s.frames.2 += g("keyframes");
            }
            "O" => {
                let winner = field(&cols, "winner").unwrap_or("0").parse::<u8>().ok();
                let tick = cols.get(1).and_then(|t| t.parse::<u32>().ok());
                match (winner, tick) {
                    (Some(winner), Some(tick)) => {
                        s.over = Some((
                            winner,
                            tick,
                            field(&cols, "hash").unwrap_or("?").to_string(),
                        ));
                    }
                    _ => s.unknown_lines += 1,
                }
            }
            _ => s.unknown_lines += 1,
        }
    }
    s
}

/// 人读摘要（`w3cli ledger` 的 stdout 面）
pub fn render(s: &Summary) -> String {
    let mut out = String::new();
    let total_cmds: u64 = s.cmds.values().sum();
    let (r, a, k): (u64, u64, u64) = (
        s.rejects
            .get(&'R')
            .map(|m| m.values().sum::<u64>())
            .unwrap_or(0),
        s.rejects
            .get(&'A')
            .map(|m| m.values().sum::<u64>())
            .unwrap_or(0),
        s.rejects
            .get(&'K')
            .map(|m| m.values().sum::<u64>())
            .unwrap_or(0),
    );
    match &s.over {
        Some((w, tick, hash)) => {
            let _ = writeln!(out, "终局     : winner={w} @tick {tick} hash={hash}");
        }
        None => {
            let _ = writeln!(out, "终局     : 未终局（无 O 行）");
        }
    }
    let _ = writeln!(
        out,
        "进出场   : {} 入场 / {} 离场 / {} 被拒加入",
        s.joins.len(),
        s.leaves.len(),
        s.refused.len()
    );
    for (name, reason) in &s.refused {
        let _ = writeln!(out, "  拒入 {name}（{reason}）");
    }
    let _ = writeln!(out, "操作     : {total_cmds} 条（{} 名玩家）", s.cmds.len());
    for (p, n) in &s.cmds {
        let _ = writeln!(out, "  玩家{p}: {n}");
    }
    if !s.order_kinds.is_empty() {
        let mut kinds: Vec<_> = s.order_kinds.iter().collect();
        kinds.sort_by_key(|(_, n)| u64::MAX - **n);
        let top: Vec<String> = kinds
            .iter()
            .take(6)
            .map(|(k, n)| format!("{k}×{n}"))
            .collect();
        let _ = writeln!(out, "  命令形 : {}", top.join(", "));
    }
    let _ = writeln!(out, "拒绝     : 受理 {r} / 生效期 {a} / 未来ack {k}");
    for (fam, m) in &s.rejects {
        let mut codes: Vec<_> = m.iter().collect();
        codes.sort_by_key(|(_, n)| u64::MAX - **n);
        let top: Vec<String> = codes
            .iter()
            .take(5)
            .map(|(c, n)| format!("{c}×{n}"))
            .collect();
        let _ = writeln!(out, "  {fam} 族 : {}", top.join(", "));
    }
    let (sent, lagged, kf) = s.frames;
    let loss = if sent + lagged > 0 {
        lagged as f64 / (sent + lagged) as f64 * 100.0
    } else {
        0.0
    };
    let _ = writeln!(
        out,
        "帧账     : 送出 {sent} / 丢帧 {lagged}（{loss:.2}%）/ 关键帧自愈 {kf}"
    );
    if s.unknown_lines > 0 {
        let _ = writeln!(
            out,
            "⚠ 未识别行 {}（台账与分析器版本不齐）",
            s.unknown_lines
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 全事件族合成台账：解析/聚合/终局行三面锁定
    #[test]
    fn summarize_all_event_families() {
        let text = "# 头注释\n\
J\t10\t1200\tplayer=0\tname=甲\tspec=false\trejoin=false\n\
J\t20\t1500\tplayer=6\tname=观察\tspec=true\trejoin=false\n\
Jf\t0\t99\tname=乙\treason=满员\n\
L\t30\t2000\tplayer=0\tname=甲\n\
C\t100\t2000\tplayer=0\tseq=1\torder=Move { unit: 3, x: 1, y: 2 }\n\
C\t110\t2100\tplayer=0\tseq=2\torder=Stop { unit: 3 }\n\
C\t120\t2200\tplayer=1\tseq=1\torder=Attack { unit: 9, target: 4 }\n\
R\t130\t2300\tplayer=1\tcode=NotYourUnit\treject=NotYourUnit(9)\n\
A\t140\t2400\tplayer=1\tcode=NoSuchUnit\n\
K\t150\t2500\tplayer=0\tack=99999\n\
F\t200\t3000\tsent=42\tlagged=2\tkeyframes=1\n\
F\t400\t5000\tsent=40\tlagged=0\tkeyframes=0\n\
O\t6000\t7000\twinner=0\thash=0123456789abcdef\n";
        let s = summarize(text);
        assert_eq!(s.joins.len(), 2, "两行 J");
        assert!(s.joins[1].2, "观察位 spec 解析");
        assert_eq!(s.refused, vec![("乙".into(), "满员".into())]);
        assert_eq!(s.leaves.len(), 1);
        assert_eq!(s.cmds.get(&0), Some(&2), "玩家 0 两条令");
        assert_eq!(s.cmds.get(&1), Some(&1));
        assert_eq!(s.order_kinds["Move"], 1);
        assert_eq!(s.order_kinds["Stop"], 1);
        assert_eq!(s.order_kinds["Attack"], 1);
        assert_eq!(s.rejects[&'R']["NotYourUnit"], 1);
        assert_eq!(s.rejects[&'A']["NoSuchUnit"], 1);
        assert_eq!(s.rejects[&'K']["99999"], 1);
        assert_eq!(s.frames, (82, 2, 1), "F 行累计");
        assert_eq!(s.over, Some((0u8, 6000u32, "0123456789abcdef".to_string())));
        assert_eq!(s.unknown_lines, 0);
        // 摘要含关键面（终局行与拒因分解可见）
        let text = render(&s);
        assert!(text.contains("winner=0 @tick 6000"), "{text}");
        assert!(text.contains("NotYourUnit×1"), "{text}");
    }

    /// 未识别事件族：不炸、计数（前向兼容护栏）
    #[test]
    fn unknown_kinds_are_counted_not_fatal() {
        let s = summarize("X\t1\t2\tfoo=bar\nC\t5\t6\tplayer=2\tseq=1\torder=Stop { unit: 1 }\n");
        assert_eq!(s.unknown_lines, 1);
        assert_eq!(s.cmds.get(&2), Some(&1));
    }
}
