//! E-0109 产品锚：网上对战房间屏静态契约（glue::netglue）对摘要活档互证。
//!
//! 证据：E-0109 三轮（摘要 `evidence/summaries/e0109-netglue-family.txt`
//! §1/§2 逐类逐槽，git 管理档不依赖 testdata）、E-0013（24 屏反向锚）、
//! E-0076（SLOT 族/存档变体）、E-0102（fire 链基座互证）。
//!
//! 活档互证 = 静态表与摘要逐类（TD/COL/vtable/槽数/逐槽 VA）全量相等；
//! 记录歧义面（case 号↔槽偏移）按 VA 键规避（模块文档注记）。

use std::path::Path;

use war3::glue::events::SCREEN_EVENTS;
use war3::glue::netglue::{
    find_class, EVENT_CLASSES, OBSERVER_BASE_SLOTS, SLOT5_FIRE_GUARD, TOP_CLASSES,
};

fn summary() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../evidence/summaries/e0109-netglue-family.txt");
    std::fs::read_to_string(&path).expect("读 E-0109 摘要活档（git 管理档）")
}

/// 摘要 §1/§2 类行 →（name, td, col, vt, slot_count, 逐槽 VA）。
fn parse_classes(text: &str) -> Vec<(String, u32, u32, u32, usize, Vec<u32>)> {
    // 形如 `NAME  [.]?AV TD 0x… -> COL 0x… off=0x0 vt 0x…（N 槽）`（§1 带箭头，
    // §2 无箭头）。十六进制字面量统一剥离 0x 前缀解析。
    fn hex_after(s: &str, marker: &str) -> Option<u32> {
        // marker 含 "0x" 前缀（如 "TD 0x"），其后即裸十六进制数字。
        let i = s.find(marker)?;
        let hex = &s[i + marker.len()..];
        let end = hex
            .find(|c: char| !c.is_ascii_hexdigit())
            .unwrap_or(hex.len());
        u32::from_str_radix(&hex[..end], 16).ok()
    }
    let mut out: Vec<(String, u32, u32, u32, usize, Vec<u32>)> = Vec::new();
    for line in text.lines() {
        let Some(slot_part) = line.find("（") else {
            continue;
        };
        let slots_str = &line[slot_part + "（".len()..];
        let slots_str = slots_str.split("槽）").next().unwrap_or("");
        let Ok(slot_count) = slots_str.trim().parse::<usize>() else {
            continue;
        };
        let head = &line[..slot_part];
        let (Some(td), Some(col), Some(vt)) = (
            hex_after(head, "TD 0x"),
            hex_after(head, "COL 0x"),
            hex_after(head, "vt 0x"),
        ) else {
            continue;
        };
        // 类名 = " TD " 前整段去尾部空白与 ".?AV" 标记（§1 名后有大段对齐空格）。
        let raw_name = head.split(" TD ").next().unwrap_or("").trim_end();
        let name = raw_name
            .strip_suffix(".?AV")
            .unwrap_or(raw_name)
            .trim_end()
            .to_string();
        if name.is_empty() {
            continue;
        }
        out.push((name, td, col, vt, slot_count, Vec::new()));
    }
    // 第二遍：逐槽行归属最近的类块。
    let mut idx: Option<usize> = None;
    for line in text.lines() {
        let t = line.trim_start();
        if t.starts_with('+') {
            if let Some(i) = idx {
                if let Some(rest) = t.strip_prefix('+') {
                    if let Some((_off, va_str)) = rest.split_once("  ") {
                        if let Some(hex) = va_str.trim().strip_prefix("0x") {
                            if let Ok(va) = u32::from_str_radix(hex, 16) {
                                if let Some(entry) = out.get_mut(i) {
                                    entry.5.push(va);
                                }
                            }
                        }
                    }
                }
            }
        } else if t.contains(" TD 0x") && t.contains("（") {
            idx = out.iter().position(|e| t.starts_with(&e.0));
        } else if t.starts_with("== ") {
            idx = None; // 分节头后槽行不再归属（防御）
        }
    }
    out
}

/// 事件类名归一：摘要的对齐空格全部压掉（类名自身无空格；
/// `CEventX        @Host` ↔ 产品 `CEventX@Host`）。
fn normalize(name: &str) -> String {
    name.split_whitespace().collect::<Vec<_>>().join("")
}

/// §1/§2 活档互证：逐类 TD/COL/vt/槽数/逐槽 VA 全量相等。
#[test]
fn class_tables_match_summary_sections_1_2() {
    let text = summary();
    let rows = parse_classes(&text);
    // §1 顶层 10 + §2 事件 17 = 27 类。
    assert_eq!(rows.len(), 27, "摘要类行数");
    let mut matched_top = 0;
    let mut matched_event = 0;
    for (name, td, col, vt, slot_count, slots) in &rows {
        let want = normalize(name);
        let Some(c) = find_class(&want) else {
            panic!("静态表缺类 {want}");
        };
        assert_eq!(c.td, *td, "{want} TD");
        assert_eq!(c.col, Some(*col), "{want} COL");
        assert_eq!(c.vtable, Some(*vt), "{want} vtable");
        assert_eq!(c.slot_count as usize, *slot_count, "{want} 槽数");
        assert_eq!(c.slots, slots.as_slice(), "{want} 逐槽 VA");
        if EVENT_CLASSES.iter().any(|e| e.name == want) {
            matched_event += 1;
        } else {
            assert!(TOP_CLASSES.iter().any(|e| e.name == want), "{want} 归属");
            matched_top += 1;
        }
    }
    assert_eq!(matched_top, 10);
    assert_eq!(matched_event, 17);
}

/// 两屏基座槽与 E-0102 fire 链跨表互证（slot5=FUN_6f056300，E-0102 事实⑤
/// fire 公共入口定案值；摘要 F 节在档）。
#[test]
fn observer_base_matches_e0102_fire_chain() {
    assert_eq!(SLOT5_FIRE_GUARD, 0x6f05_6300, "E-0102 事实⑤ fire 公共入口");
    let text = summary();
    assert!(
        text.contains("0x6f056300") || text.contains("FUN_6f056300"),
        "摘要 fire 链锚（E-0109 事实①基座）"
    );
    assert_eq!(OBSERVER_BASE_SLOTS.len(), 4);
    for c in TOP_CLASSES.iter().take(2) {
        // GS/TGS 前 6 槽的 0/2/4/5 位=基座四件套。
        assert_eq!(c.slots[0], OBSERVER_BASE_SLOTS[0]);
        assert_eq!(c.slots[2], OBSERVER_BASE_SLOTS[1]);
        assert_eq!(c.slots[4], OBSERVER_BASE_SLOTS[2]);
        assert_eq!(c.slots[5], OBSERVER_BASE_SLOTS[3]);
    }
}

/// 反向锚：两屏不在 24 屏 FrameDef 表（E-0013 工厂表无 NetGlue 屏，
/// 非 FrameDef 装载面；E-0109 认领块口径）。
#[test]
fn netglue_screens_absent_from_framedef_screen_table() {
    let names: Vec<&str> = SCREEN_EVENTS.iter().map(|e| e.frame_def).collect();
    assert!(!names.contains(&"CNetGlueGameSetup"));
    assert!(!names.contains(&"NetGlueGameSetup"));
    assert!(!names.contains(&"NetGlueTeamGameSetup"));
    // 类名/单例域与 24 屏表类名零交集（防御性：事件系统走独立对象域）。
    let classes: Vec<&str> = SCREEN_EVENTS.iter().map(|e| e.class).collect();
    assert!(!classes.contains(&"CNetGlueGameSetup"));
    assert!(!classes.contains(&"CNetGlueTeamGameSetup"));
}

/// 摘要 §3/§3b SLOT 结构 TD 锚（纯数据结构「无 COL」）。
#[test]
fn slot_struct_tds_in_summary() {
    let text = summary();
    for td_line in [
        "SLOT@TEAMGAMESETUP_WAR3_0001@Net TD 0x6fb89014",
        "SLOT@GAMESETUP_WAR3_0001@Net   TD 0x6fb84bd0",
        "SLOT@GAMESETUP_WAR3_0002@Net   TD 0x6fb84bfc",
        "SLOT@GAMESETUP_WAR3_0003@Net   TD 0x6fb82784",
    ] {
        let Some(pos) = text.find(td_line) else {
            panic!("摘要缺 SLOT TD 行：{td_line}");
        };
        let line_end = text[pos..].find('\n').map(|i| &text[pos..pos + i]).unwrap();
        assert!(
            line_end.contains("无 COL"),
            "{td_line} 应为无 COL 纯数据结构"
        );
    }
}

/// 编译单元锚与 not_in_procedure 记录在场（E-0109 血缘面）。
#[test]
fn provenance_anchors_in_summary() {
    let text = summary();
    assert!(text.contains("Glue/NetGlue.cpp"), "NetGlue.cpp 锚串");
    assert!(
        text.contains("Glue/CBattleNetGlueData.cpp"),
        "GlueData 锚串"
    );
    assert_eq!(
        text.matches("-> not_in_procedure").count(),
        5,
        "not_in_procedure 5 点（E-0109 未决③）"
    );
    assert!(text.contains("batch_decompile 56/56 ok"), "e109b 血缘");
}
