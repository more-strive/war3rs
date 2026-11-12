//! E-0118 产品锚：Battle.net 屏族静态面（glue::bnet）对摘要活档互证。
//!
//! 证据：E-0118 两轮（类表摘要 `evidence/summaries/e0118-bnet-family.txt`
//! §1 59 表行〔33 主+26 次〕、case 语义摘要
//! `evidence/summaries/e0118-case-semantics.txt` 101 case）、E-0102（注册对
//! 交叉）、E-0052（CFadeTimer 勘误）。
//!
//! 互证面：33 类类头（TD/COL/vt/槽数）全量 + 屏板核心类全槽逐值 +
//! 101 case→handler VA 全量 + 次表 off 值 + 注册对交叉计数。

use std::path::Path;

use war3::glue::bnet::{
    find_class, CHATPANEL_CASES, CHATPANEL_SLOT3, CHATROOM_CASES, CHATROOM_EMPTY_CASES,
    CHATROOM_REG_COUNT, CHATROOM_SLOT3, CLASSES, MAIN_CASES, MAIN_REG_COUNT, MAIN_SLOT3,
    SLOT4_HOST_SET, SLOT5_FIRE_GUARD, SUBPANEL_SLOT3,
};

fn family() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../evidence/summaries/e0118-bnet-family.txt");
    std::fs::read_to_string(&path).expect("读 E-0118 类表摘要（git 管理档）")
}

fn semantics() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../evidence/summaries/e0118-case-semantics.txt");
    std::fs::read_to_string(&path).expect("读 E-0118 case 语义摘要（git 管理档）")
}

fn hex_after(s: &str, marker: &str) -> Option<u32> {
    let i = s.find(marker)?;
    let rest = &s[i + marker.len()..];
    let end = rest
        .find(|c: char| !c.is_ascii_hexdigit())
        .unwrap_or(rest.len());
    u32::from_str_radix(&rest[..end], 16).ok()
}

/// 摘要 §1 →（name, off, td, col, vt, slot_count, slots）。
fn parse_family(text: &str) -> Vec<(String, u32, u32, Option<u32>, u32, usize, Vec<u32>)> {
    let mut out: Vec<(String, u32, u32, Option<u32>, u32, usize, Vec<u32>)> = Vec::new();
    let mut cur: Option<usize> = None;
    for line in text.lines() {
        let t = line.trim_start();
        if t.starts_with('+') {
            if let Some(i) = cur {
                let parts = t[1..].split_whitespace().collect::<Vec<_>>();
                if parts.len() >= 2 {
                    if let Some(hex) = parts[1].strip_prefix("0x") {
                        if let Ok(va) = u32::from_str_radix(hex, 16) {
                            out[i].6.push(va);
                        }
                    }
                }
            }
            continue;
        }
        let Some(paren) = line.find('（') else {
            if !t.starts_with('+') {
                cur = None;
            }
            continue;
        };
        let slots_str = &line[paren + '（'.len_utf8()..];
        let Ok(n) = slots_str
            .split("槽）")
            .next()
            .unwrap_or("")
            .trim()
            .parse::<usize>()
        else {
            continue;
        };
        let head = &line[..paren];
        let (Some(td), Some(vt)) = (hex_after(head, "TD 0x"), hex_after(head, "vt 0x")) else {
            continue;
        };
        let col = hex_after(head, "COL 0x");
        let off = hex_after(head, "off=0x").unwrap_or(0);
        let raw = head.split(" TD ").next().unwrap_or("").trim_end();
        let name = raw.strip_suffix(".?AV").unwrap_or(raw).trim_end();
        if name.is_empty()
            || name.contains(' ') && !name.contains(" TD ") && off == 0 && col.is_none()
        {
            // 名称段含 @宿主 以外空格的行不属类行（防御）。
        }
        out.push((name.to_string(), off, td, col, vt, n, Vec::new()));
        cur = Some(out.len() - 1);
    }
    out
}

/// 33 类类头互证（主表行：TD/COL/vt/槽数；次表行存在性=产品表 sub_vtable）。
#[test]
fn class_heads_match_summary() {
    let rows = parse_family(&family());
    let mains: Vec<_> = rows.iter().filter(|r| r.1 == 0).collect();
    let subs: Vec<_> = rows.iter().filter(|r| r.1 != 0).collect();
    assert_eq!(mains.len(), 33, "主表 33 行");
    assert_eq!(subs.len(), 26, "次表 26 行");
    for (name, _off, td, col, vt, n, slots) in mains {
        let want = name.split_whitespace().collect::<String>();
        let c = find_class(&want).unwrap_or_else(|| panic!("缺类 {want}"));
        assert_eq!(c.td, *td, "{want} TD");
        assert_eq!(c.col, col.unwrap_or(0), "{want} COL");
        assert_eq!(c.vtable, *vt, "{want} vt");
        assert_eq!(c.slot_count as usize, *n, "{want} 槽数");
        // 全槽类逐值互证；控件族（探针截断）仅槽数。
        if !c.slots.is_empty() {
            assert_eq!(c.slots, slots.as_slice(), "{want} 全槽");
        } else {
            assert!(
                slots.len() <= 64,
                "{want} 非全槽类但摘要全量（{} 槽）——应升级为全槽转录",
                slots.len()
            );
        }
    }
    // 次表行：产品表 sub_vtable 与摘要一一对应。
    for (name, _off, _td, _col, vt, n, _s) in subs {
        let want = name.split_whitespace().collect::<String>();
        let c = find_class(&want).unwrap_or_else(|| panic!("缺次表类 {want}"));
        assert_eq!(c.sub_vtable, Some(*vt), "{want} 次表 vt");
        assert_eq!(*n, 9, "{want} 次表 9 槽");
    }
}

/// 101 case→handler VA 全量互证（case 语义摘要逐行）。
#[test]
fn case_tables_match_semantics_summary() {
    let text = semantics();
    let mut sections: Vec<(&str, Vec<(u32, u32)>)> = Vec::new();
    let mut cur: Option<usize> = None;
    for line in text.lines() {
        let t = line.trim();
        if t == "== Main ==" {
            sections.push(("Main", Vec::new()));
            cur = Some(0);
        } else if t == "== Chatroom ==" {
            sections.push(("Chatroom", Vec::new()));
            cur = Some(1);
        } else if t == "== ChatPanel ==" {
            sections.push(("ChatPanel", Vec::new()));
            cur = Some(2);
        } else if let Some(rest) = t.strip_prefix("case ") {
            let Some(i) = cur else { continue };
            let mut parts = rest.split_whitespace();
            let (Some(cid), Some(fun)) = (parts.next(), parts.next()) else {
                continue;
            };
            let Ok(cid) = u32::from_str_radix(cid, 16) else {
                continue;
            };
            let Some(hex) = fun.strip_prefix("FUN_") else {
                continue;
            };
            if let Ok(va) = u32::from_str_radix(hex, 16) {
                sections[i].1.push((cid, va));
            }
        }
    }
    let expect: [(&str, &[(u32, u32)]); 3] = [
        (
            "Main",
            &MAIN_CASES
                .iter()
                .map(|c| (c.case_id, c.handler))
                .collect::<Vec<_>>(),
        ),
        (
            "Chatroom",
            &CHATROOM_CASES
                .iter()
                .map(|c| (c.case_id, c.handler))
                .collect::<Vec<_>>(),
        ),
        (
            "ChatPanel",
            &CHATPANEL_CASES
                .iter()
                .map(|c| (c.case_id, c.handler))
                .collect::<Vec<_>>(),
        ),
    ];
    for ((name, got), (_, want)) in sections.iter().zip(expect.iter()) {
        assert_eq!(
            got.as_slice(),
            *want,
            "{name} case 全量（{} 路）",
            got.len()
        );
    }
    assert_eq!(sections[0].1.len(), 26);
    assert_eq!(sections[1].1.len(), 8);
    assert_eq!(sections[2].1.len(), 67);
}

/// 头 6 槽基座 + slot4 host-set 差异（与 netglue 直中转对比）。
#[test]
fn head_slots_and_dispatch_anchors() {
    let text = family();
    assert!(text.contains("0x6f0991f0"), "slot4 host-set 在类表摘要");
    let netglue_slot4 = 0x6f05_62e0u32;
    assert_ne!(
        SLOT4_HOST_SET, netglue_slot4,
        "bnet=host-set ≠ netglue=直中转"
    );
    assert_eq!(SLOT5_FIRE_GUARD, 0x6f05_6300);
    // 分发体：SubPanel=CControl 通用（E-0101 同值）。
    assert_eq!(SUBPANEL_SLOT3, 0x6f09_b470);
    assert_eq!(MAIN_SLOT3, 0x6f2d_0db0);
    assert_eq!(CHATROOM_SLOT3, 0x6f2d_0270);
    assert_eq!(CHATPANEL_SLOT3, 0x6f2c_fbc0);
}

/// 注册对交叉 + 空消费 + 勘误锚（E-0118 二轮/E-0102/E-0052）。
#[test]
fn registration_cross_and_erratum() {
    assert_eq!(MAIN_REG_COUNT, 10);
    assert_eq!(CHATROOM_REG_COUNT, 0, "Chatroom 零控件注册（上冒族承载）");
    // Chatroom 空 case 9/0xa/0xb 与 E-0064「槽3 事件 0-8」对合。
    assert_eq!(CHATROOM_EMPTY_CASES, [9, 0xa, 0xb]);
    // 勘误锚在案（E-0118 详情档自 record；E-0052 CFadeTimer 实证）。
    let doc = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/evidence/e0118.md");
    let doc_text = std::fs::read_to_string(&doc).expect("读 e0118 详情档");
    assert!(
        doc_text.contains("CFadeTimer"),
        "勘误锚（FUN_6f318130=CFadeTimer）在详情档"
    );
    // 语义摘要的注册对交叉注记。
    let sem = semantics();
    assert!(sem.contains("TOSButton"), "Main 九按钮直映注记");
    assert!(sem.contains("regs=10"), "E-0102 注册对交叉源注记");
}
