//! E-0118 case 语义摘要消费锚：ChatPanel 67 路深语义名表
//! （glue::bnet::CHATPANEL_CASE_SEMANTICS）对摘要活档逐行互证。
//!
//! 证据：`evidence/summaries/e0118-case-semantics.txt`（git 管理档；parse 脚本
//! 产物，行=case/VA/行数/定性/注/串/调）。断言面：
//! ① 67 行 case→handler VA 与 [`CHATPANEL_CASES`] 全等；
//! ② 语义表每行 shape 引用的 FUN 锚在该 case 摘要行内原样可溯；
//! ③ 串锚/实名消费锚行在摘要行内出现（BNET_*/CLAN_RANK、/w、/f、
//!    FUN_6f291d50=E-0160 选中 getter、FUN_6f7c0e00=E-0070 CControlSet、
//!    FUN_6f098390=E-0017 AddChild、FUN_6f0bd750=E-0140 装配体）。

use std::path::Path;

use war3::glue::bnet::{chatpanel_case_semantics, CHATPANEL_CASES, CHATPANEL_CASE_SEMANTICS};

fn summary() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../evidence/summaries/e0118-case-semantics.txt");
    std::fs::read_to_string(&path).expect("读 E-0118 case 语义摘要（git 管理档）")
}

/// 摘要 ChatPanel 节行集：case→整行文本（含 注/串/调 后续行的拼接）。
fn chatpanel_lines(text: &str) -> Vec<(u32, String)> {
    let start = text.find("== ChatPanel ==").expect("摘要含 ChatPanel 节");
    let section = &text[start + "== ChatPanel ==".len()..];
    let mut out: Vec<(u32, String)> = Vec::new();
    let mut cur: Option<(u32, String)> = None;
    for line in section.lines() {
        let t = line.trim_start();
        if t.starts_with("case ") {
            if let Some(prev) = cur.take() {
                out.push(prev);
            }
            let body = t.trim_start_matches("case ");
            let hex: String = body.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
            let id = u32::from_str_radix(&hex, 16).expect("case 号");
            cur = Some((id, t.to_string()));
        } else if !t.is_empty() && cur.is_some() {
            // 注/串/调 续行并入当前 case 行（"串:"/"调:" 前缀行）。
            let cur_mut = cur.as_mut().unwrap();
            cur_mut.1.push('\n');
            cur_mut.1.push_str(t);
        }
    }
    if let Some(prev) = cur {
        out.push(prev);
    }
    out
}

#[test]
fn chatpanel_case_va_pairs_match_summary() {
    let lines = chatpanel_lines(&summary());
    assert_eq!(lines.len(), CHATPANEL_CASES.len(), "ChatPanel 67 行");
    for (entry, (_, line)) in CHATPANEL_CASES.iter().zip(lines.iter()) {
        assert!(
            line.contains(&format!("{:x}", entry.case_id)),
            "行含 case 号"
        );
        let want = format!("FUN_{:x}", entry.handler);
        assert!(
            line.contains(&want),
            "case {:#x} handler {want}",
            entry.case_id
        );
    }
}

/// shape 文本内的 FUN_XXXXXXXX 锚全集（8 位十六进制段，小写）。
fn fun_anchors(shape: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = shape.char_indices().peekable();
    while let Some((i, _)) = chars.next() {
        if !shape[i..].starts_with("FUN_") {
            continue;
        }
        let hex: String = shape[i + 4..]
            .chars()
            .take_while(|c| c.is_ascii_hexdigit())
            .collect();
        if hex.len() == 8 {
            let anchor = format!("FUN_{}", hex.to_ascii_lowercase());
            if shape.contains(&anchor) && !out.contains(&anchor) {
                out.push(anchor);
            }
        }
    }
    out
}

#[test]
fn semantics_shape_anchors_trace_to_summary_lines() {
    let lines = chatpanel_lines(&summary());
    let mut checked_rows = 0usize;
    for (entry, (_, line)) in CHATPANEL_CASES.iter().zip(lines.iter()) {
        let sem = chatpanel_case_semantics(entry.case_id)
            .unwrap_or_else(|| panic!("语义表缺 case {:#x}", entry.case_id));
        assert_eq!(sem.case_id, entry.case_id);
        let anchors = fun_anchors(sem.shape);
        // shape 内显式 FUN 锚必须在摘要行（含 注/串/调 续行）内可溯。
        for anchor in anchors {
            let anchor_lc = anchor.to_ascii_lowercase();
            assert!(
                line.to_ascii_lowercase().contains(&anchor_lc),
                "case {:#x} 锚 {anchor} 不在摘要行",
                entry.case_id
            );
            checked_rows += 1;
        }
    }
    assert!(checked_rows >= 40, "FUN 锚互证数不足：{checked_rows}");
}

#[test]
fn named_rows_string_anchors_in_summary() {
    let lines = chatpanel_lines(&summary());
    let line_of = |id: u32| -> String {
        lines
            .iter()
            .find(|(c, _)| *c == id)
            .map(|(_, l)| l.clone())
            .unwrap_or_else(|| panic!("摘要缺 case {id:#x}"))
    };
    // 串锚行（E-0118 命令/状态串族）。
    for (id, anchor) in [
        (0x10, "BNET_STATUS_ANONSEARCH_CANCEL"),
        (0x1a, "/squelch %s"),
        (0x1b, "/f a %s"),
        (0x1f, "\"/w %s %s\""),
        (0x21, "CLAN_RANK_%d"),
        (0x22, "BNET_ANON_FIND_TITLE_SCHEDULED"),
        (0x23, "BNET_STATUS_ANONSEARCH_FOUND"),
        (0x24, "BNET_STATUS_ANONSEARCH_JOINWAIT"),
        (0x27, "/f a %s"),
        (0x33, "CLAN_RANK_%d"),
        (0x34, "BNET_ANON_FIND_TITLE_SCHEDULED"),
        (0x35, "BNET_STATUS_ANONSEARCH_FOUND"),
        (0x36, "BNET_STATUS_ANONSEARCH_JOINWAIT"),
    ] {
        let sem = chatpanel_case_semantics(id).expect("语义表行");
        assert!(sem.name.is_some(), "case {id:#x} 应具名");
        assert!(
            line_of(id).contains(anchor),
            "case {id:#x} 串锚 {anchor} 不在摘要行"
        );
    }
    // 实名消费锚行（跨 E-ID 定名消费）。
    for (id, anchor) in [
        (0x12, "FUN_6f291d50"), // E-0160 列表盒选中项 getter
        (0x20, "FUN_6f30eda0"), // E-0109 通道原语
        (0x3c, "FUN_6f7c0e00"), // E-0070 CControlSet 集加挂
        (0x40, "FUN_6f7c0e00"),
        (0x44, "FUN_6f7c0e00"),
        (0x3b, "FUN_6f098390"), // E-0017 AddChild
        (0x3d, "FUN_6f0bd750"), // E-0140 装配体
        (0x04, "FUN_6f025a70"), // E-0161 硬件首配播种体
        (0x07, "FUN_6f025a70"),
        (0x14, "FUN_6f0573d0"), // E-0059 工厂链
        (0x35, "FUN_6f14d670"), // E-0094 消息宿主族
    ] {
        assert!(
            line_of(id).contains(anchor),
            "case {id:#x} 消费锚 {anchor} 不在摘要行"
        );
    }
    // 具名/形状分布（快照级不变量：43 行具名/24 行形状级——登记口径见
    // e0153 尾注记；具名行逐行锚可溯由上测守卫）。
    let named = CHATPANEL_CASE_SEMANTICS
        .iter()
        .filter(|c| c.name.is_some())
        .count();
    assert_eq!(named, 43, "具名行数");
    assert_eq!(CHATPANEL_CASE_SEMANTICS.len() - named, 24, "形状级行数");
}
