//! E-0102 产品锚：屏事件号全表（glue::events）对摘要活档互证 + 断言面。
//!
//! 证据：E-0102（摘要 `evidence/summaries/e0102-screen-events.txt`，探针断言
//! 119/119 双跑同哈希；事实①③⑤⑥⑦）、E-0090（builders/vtables 跨表锚）。
//!
//! 活档 = 仓库内 git 管理的探针摘要（不依赖 testdata）：静态表与摘要
//! B/B2/B3/C/D/D2 节逐屏逐对互证；「注册事件 ⊆ 槽3 case 集」（E-0102
//! 核心断言）在产品面复现。

use std::path::Path;

use war3::glue::builders::BUILDERS;
use war3::glue::events::{
    expand_events, registered_subset_of_cases, screen_events, slot3_cases, EventChannel, RegForm,
    Slot3Cases, SubsetCheck, KEY_COLUMN_FAMILY, KEY_CONTROL_STANDARD, KEY_SECOND_LOOKUP,
    KEY_TEAM_COLOR, KEY_TITLE_PAIR_A, KEY_TITLE_PAIR_B, REG_HELPER_NO_SET_ADD, REG_HELPER_ORIGIN,
    REG_HELPER_THREE_PARAM, REG_HELPER_VAS, SCREEN_EVENTS, TEAM_SETUP_GLOBAL_VA, TEAM_SETUP_PAIRS,
};
use war3::glue::vtables::SCREEN_VTABLES;

fn summary() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../evidence/summaries/e0102-screen-events.txt");
    std::fs::read_to_string(&path).expect("读 E-0102 摘要活档（git 管理档，应在仓库内）")
}

/// A 节行 → (index, frame_def, class, s3, s55, regs, cases_count)。
/// 行式：`   0 Title  CTitle  s3=0x6f2d30c0 s55=0x6f0a1960 regs=0 cases=0`。
fn parse_a(text: &str) -> Vec<(usize, String, String, u32, u32, usize, usize)> {
    let mut out = Vec::new();
    let mut in_a = false;
    for line in text.lines() {
        let t = line.trim_start();
        if t.starts_with("== A.") {
            in_a = true;
            continue;
        }
        if in_a && t.starts_with("== B.") {
            break;
        }
        if !in_a {
            continue;
        }
        let mut parts = t.split_whitespace();
        let parsed = (
            parts.next().and_then(|s| s.parse::<usize>().ok()),
            parts.next().map(str::to_string),
            parts.next().map(str::to_string),
            parts
                .next()
                .and_then(|s| s.strip_prefix("s3=0x"))
                .and_then(|s| u32::from_str_radix(s, 16).ok()),
            parts
                .next()
                .and_then(|s| s.strip_prefix("s55=0x"))
                .and_then(|s| u32::from_str_radix(s, 16).ok()),
            parts
                .next()
                .and_then(|s| s.strip_prefix("regs="))
                .and_then(|s| s.parse::<usize>().ok()),
            parts
                .next()
                .and_then(|s| s.strip_prefix("cases="))
                .and_then(|s| s.parse::<usize>().ok()),
        );
        match parsed {
            (
                Some(index),
                Some(frame_def),
                Some(class),
                Some(s3),
                Some(s55),
                Some(regs),
                Some(cases),
            ) => out.push((index, frame_def, class, s3, s55, regs, cases)),
            _ => {}
        }
    }
    out
}

/// B 节：屏号 → 有序注册对 (name, event_str, primitive_str)。
fn parse_b(text: &str) -> Vec<(usize, Vec<(String, String, String)>)> {
    let mut out: Vec<(usize, Vec<(String, String, String)>)> = Vec::new();
    let mut in_b = false;
    for line in text.lines() {
        let t = line.trim_start();
        if t.starts_with("== B.") {
            in_b = true;
            continue;
        }
        if in_b && t.starts_with("== B2.") {
            break;
        }
        if !in_b {
            continue;
        }
        if let Some(rest) = t.strip_prefix('[') {
            if let Some((idx, _)) = rest.split_once(']') {
                if let Ok(index) = idx.trim().parse::<usize>() {
                    out.push((index, Vec::new()));
                }
            }
        } else if let Some((name, rhs)) = t.split_once('=') {
            if let Some(last) = out.last_mut() {
                let event = rhs.split(',').next().unwrap_or("").trim().to_string();
                let name = name.trim().to_string();
                if let Some(p) = name
                    .strip_prefix("<direct:")
                    .and_then(|s| s.strip_suffix('>'))
                {
                    last.1.push((String::new(), event, format!("0x{p}")));
                } else {
                    // 名对的原语=标准通道助手册（E-0102 B 节口径）。
                    last.1.push((
                        name,
                        event,
                        format!("0x{:x}", EventChannel::ControlStandard.primitive_va()),
                    ));
                }
            }
        }
    }
    out
}

/// B2 节：循环注册行（原语, 变量式, 通道键）+ loop bound 行序。
fn parse_b2(text: &str) -> (Vec<(String, String, u32)>, Vec<u32>) {
    let mut regs = Vec::new();
    let mut bounds = Vec::new();
    let mut in_b2 = false;
    for line in text.lines() {
        let t = line.trim_start();
        if t.starts_with("== B2.") {
            in_b2 = true;
            continue;
        }
        if in_b2 && t.starts_with("== B3.") {
            break;
        }
        if !in_b2 {
            continue;
        }
        if let Some(rest) = t.strip_prefix("reg: FUN_") {
            // 形如 6f0bf020(iVar6,in_ECX,1)  [0x40090064通道]
            if let Some((fun, tail)) = rest.split_once('(') {
                let arg = tail.split(',').next().unwrap_or("").trim().to_string();
                // 通道键恒在行尾方括号（实参也可能带 0x 前缀，如 "0xb,"），取最后一个。
                let key = tail
                    .rfind("0x")
                    .and_then(|i| tail.get(i + 2..i + 10))
                    .and_then(|s| u32::from_str_radix(s, 16).ok())
                    .unwrap_or(0);
                regs.push((fun.to_string(), arg, key));
            }
        } else if let Some(rest) = t.strip_prefix("loop bound: iVar6 < ") {
            if let Ok(b) = rest.trim().parse::<u32>() {
                bounds.push(b);
            }
        }
    }
    (regs, bounds)
}

/// C 节解析结果（测试内枚举）。
#[derive(Debug, PartialEq)]
enum CEntry {
    Known(Vec<u32>),
    NotInvestigated,
    NoSwitch,
}

/// C 节：屏号 → case 集形态。
fn parse_c(text: &str) -> Vec<(usize, CEntry)> {
    let mut out = Vec::new();
    let mut in_c = false;
    for line in text.lines() {
        let t = line.trim_start();
        if t.starts_with("== C.") {
            in_c = true;
            continue;
        }
        if in_c && t.starts_with("== D.") {
            break;
        }
        if !in_c {
            continue;
        }
        if let Some(rest) = t.strip_prefix('[') {
            let Some((idx, rest)) = rest.split_once(']') else {
                continue;
            };
            let Ok(index) = idx.trim().parse::<usize>() else {
                continue;
            };
            let entry = if t.contains("cases=（体未投）") {
                CEntry::NotInvestigated
            } else if t.contains("cases=（体在档,无switch case）") {
                CEntry::NoSwitch
            } else if let Some((_head, bracket)) = rest.split_once("cases=[") {
                let list = bracket
                    .trim_end_matches(']')
                    .split(',')
                    .filter_map(|n| n.trim().parse::<u32>().ok())
                    .collect();
                CEntry::Known(list)
            } else {
                continue;
            };
            out.push((index, entry));
        }
    }
    out
}

/// A 节活档互证：24 屏 frame_def/class/s3/s55/regs 计数逐项相等。
#[test]
fn screen_table_matches_summary_section_a() {
    let text = summary();
    let rows = parse_a(&text);
    assert_eq!(rows.len(), 24, "A 节 24 行");
    for (index, frame_def, class, s3, s55, regs, _cases) in rows {
        let e = &SCREEN_EVENTS[index];
        assert_eq!(e.frame_def, frame_def, "[{index}] frame_def");
        assert_eq!(e.class, class, "[{index}] class");
        assert_eq!(e.slot3_va, s3, "[{index}] 槽3 VA");
        assert_eq!(e.slot55_va, s55, "[{index}] 槽55 VA");
        assert_eq!(
            e.registrations.len(),
            regs,
            "[{index}] regs 计数（含 direct/循环条目）"
        );
    }
}

/// 摘要事件号字面量 → u32（十进制或 0x 十六进制——B 节混用两进制）。
fn parse_event_literal(s: &str) -> Option<u32> {
    let s = s.trim();
    if let Some(hex) = s.strip_prefix("0x") {
        u32::from_str_radix(hex, 16).ok()
    } else {
        s.parse().ok()
    }
}

/// B/B2 节活档互证：逐屏逐对（名/事件/原语通道）+ ScoreScreen 循环展开。
#[test]
fn registrations_match_summary_sections_b_b2() {
    let text = summary();
    let b = parse_b(&text);
    let (b2_regs, b2_bounds) = parse_b2(&text);
    for (index, pairs) in b {
        let e = screen_events(index).unwrap_or_else(|| panic!("[{index}] 越界"));
        assert_eq!(e.registrations.len(), pairs.len(), "[{index}] 注册对计数");
        for (reg, (name, event_str, primitive)) in e.registrations.iter().zip(pairs.iter()) {
            assert_eq!(reg.name, name.as_str(), "[{index}] 注册名");
            assert_eq!(
                format!("0x{:x}", reg.channel.primitive_va()),
                *primitive,
                "[{index}] {name} 通道原语"
            );
            match reg.form {
                RegForm::Named | RegForm::Direct => {
                    let expect = parse_event_literal(event_str)
                        .unwrap_or_else(|| panic!("[{index}] {name} 事件号字面量 {event_str}"));
                    assert_eq!(reg.event, expect, "[{index}] {name} 事件号");
                }
                RegForm::Loop { base, bound } => {
                    // 变量式：iVar6 → base 0；iVar6 + 5 → base 5（B2 节口径）。
                    let expect = if event_str == "iVar6" {
                        0
                    } else if event_str == "iVar6 + 5" {
                        5
                    } else {
                        panic!("[{index}] 未知循环变量式 {event_str}");
                    };
                    assert_eq!(base, expect, "[{index}] 循环基值");
                    assert!(
                        b2_bounds.contains(&bound),
                        "循环界 {bound} 在 B2 loop bound 行"
                    );
                }
            }
        }
    }
    // B2 reg 行数与循环界（E-0102：tab 界 4 + 列界 5；两个列循环共享界 5——
    // 第二循环界逐句核对未定案=E-0102 未决⑤，按摘要两行原文）。
    assert_eq!(b2_regs.len(), 7, "B2 reg 行数");
    assert_eq!(b2_bounds, vec![4, 5], "loop bound 原文两行");
    // B2 键注记与通道原语对合。
    for (fun, _arg, key) in &b2_regs {
        let ch = match fun.as_str() {
            "6f0bf020" => EventChannel::ControlStandard,
            "6f0ac5f0" => EventChannel::ColumnFamily,
            other => panic!("未知原语 {other}"),
        };
        assert_eq!(*key, ch.key(), "B2 {fun} 通道键");
    }
}

/// C 节活档互证：case 集逐屏逐值 + 形态枚举。
///
/// 超取代注记（E-0126 事实⑩）：E-0102 C 节 `[0] Title cases=（体未投）`
/// 反映取证时点状态；E-0126 已投该体（126B 无 switch，单事件 1→SetScreen），
/// 产品表 [`Slot3Cases::NoSwitch`]——活档行 NotInvestigated + 表 NoSwitch
/// 的组合仅对 [0] 合法，其余屏仍逐值全等。
#[test]
fn slot3_cases_match_summary_section_c() {
    let text = summary();
    let rows = parse_c(&text);
    assert_eq!(rows.len(), 24, "C 节 24 行");
    for (index, entry) in rows {
        let cases = slot3_cases(index).unwrap();
        match (entry, cases) {
            (CEntry::Known(v), Slot3Cases::Known(s)) => {
                assert_eq!(v, s.to_vec(), "[{index}] case 全集");
            }
            (CEntry::NotInvestigated, Slot3Cases::NotInvestigated) => {}
            (CEntry::NotInvestigated, Slot3Cases::NoSwitch) if index == 0 => {}
            (CEntry::NoSwitch, Slot3Cases::NoSwitch) => {}
            (got, want) => panic!("[{index}] case 形态不符：活档 {got:?} vs 表 {want:?}"),
        }
    }
}

/// E-0102 核心断言产品面复现：注册事件 ⊆ 槽3 case 集（有 case 表的屏零违例）。
#[test]
fn registered_events_subset_of_slot3_cases() {
    let mut known = 0;
    let mut no_table = 0;
    for index in 0..24 {
        match registered_subset_of_cases(index) {
            SubsetCheck::Subset => known += 1,
            SubsetCheck::Violation { index: i, event } => {
                panic!("[{i}] 注册事件 {event} 越出 case 集（E-0102 断言零违例）")
            }
            SubsetCheck::NoCaseTable => no_table += 1,
        }
    }
    // 闭合算术：24 屏 = 17（`Known` 有号集）+ 7（`NoSwitch`：0/1/17/18/21/22/23）。
    // `NoCaseTable`=7 不是「7 屏未查」：6 屏是体在档但无 switch，Title 走单事件
    // 1→SetScreen（E-0126 事实⑩）。17 + 7 = 24 是等式，不是约数。
    assert_eq!(known, 17, "有 case 号集且子集成立的屏数");
    assert_eq!(no_table, 7, "无 case 号集屏数（7 屏 NoSwitch）");
}

/// ScoreScreen 循环展开（E-0102 B2：tab 0..3 + 列双循环 5..9 ×2 + 单发）。
#[test]
fn score_screen_loop_expansion() {
    let e = screen_events(12).unwrap();
    let events = expand_events(e.registrations);
    assert_eq!(
        events,
        vec![
            0, 1, 2, 3, // tab 循环
            5, 6, 7, 8, 9, // 4Column 列循环
            5, 6, 7, 8, 9, // 5Column 列循环
            10, 0xb, 0xd, 0xe, // 单发
        ]
    );
}

/// 跨表对齐：builders（E-0013 frame_def）与 vtables（E-0064 RTTI class）。
#[test]
fn cross_table_alignment_with_builders_and_vtables() {
    for (i, e) in SCREEN_EVENTS.iter().enumerate() {
        assert_eq!(
            BUILDERS[i].frame_def, e.frame_def,
            "[{i}] frame_def 与 E-0013 构建器表不一致"
        );
        assert_eq!(BUILDERS[i].index as usize, i, "[{i}] 构建器 index");
    }
    for (i, e) in SCREEN_EVENTS.iter().enumerate() {
        assert_eq!(
            SCREEN_VTABLES[i].class, e.class,
            "[{i}] class 与 E-0064 vtable 表不一致"
        );
    }
}

/// 键族 / 助手册 / TeamSetup 十对值锚（E-0102 D/D2/B3 节）。
#[test]
fn key_family_helpers_and_team_setup_anchors() {
    assert_eq!(KEY_CONTROL_STANDARD, 0x4009_0064);
    assert_eq!(KEY_COLUMN_FAMILY, 0x400c_0064);
    assert_eq!(KEY_TEAM_COLOR, 0x4009_006b);
    assert_eq!(KEY_SECOND_LOOKUP, 0x400a_00c8);
    assert_eq!(KEY_TITLE_PAIR_A, 0x4006_0064);
    assert_eq!(KEY_TITLE_PAIR_B, 0x4005_00c8);
    assert_eq!(EventChannel::ControlStandard.primitive_va(), 0x6f0b_f020);
    assert_eq!(EventChannel::ColumnFamily.primitive_va(), 0x6f0a_c5f0);
    assert_eq!(EventChannel::TeamColorList.primitive_va(), 0x6f0b_f290);

    assert_eq!(REG_HELPER_VAS.len(), 13);
    assert_eq!(REG_HELPER_VAS[0], REG_HELPER_ORIGIN);
    assert!(REG_HELPER_VAS.contains(&REG_HELPER_NO_SET_ADD));
    assert!(REG_HELPER_VAS.contains(&REG_HELPER_THREE_PARAM));
    // 连续块 0x6f2c3590..=0x6f2c3940 内 12 成员（E-0102 D 节）。
    let block: Vec<u32> = REG_HELPER_VAS[1..]
        .iter()
        .copied()
        .filter(|va| (0x6f2c_3590..=0x6f2c_3940).contains(va))
        .collect();
    assert_eq!(block.len(), 12);

    assert_eq!(TEAM_SETUP_GLOBAL_VA, 0x6fbe_4fe0);
    assert_eq!(
        TEAM_SETUP_PAIRS,
        [
            (0, 0),
            (1, 1),
            (2, 2),
            (8, 3),
            (9, 4),
            (10, 5),
            (0xb, 6),
            (0xc, 7),
            (0xd, 8),
            (4, 9)
        ]
    );

    // 摘要 D 节助手册文本锚（0x6f2c3590 行与变体注记在场）。
    let text = summary();
    assert!(
        text.contains("0x6f2c3590: 6f09ef40+6f0bf020"),
        "无集加挂变体行"
    );
    assert!(
        text.contains("0x6f2c3840=三参(名,事件,使能态)"),
        "三参变体注记"
    );
    assert!(text.contains("vt+8(0xb,6)"), "B3 十对行");
}

/// 表自洽：索引连续、注册通道原语与键一一对应。
#[test]
fn table_internal_consistency() {
    for (i, e) in SCREEN_EVENTS.iter().enumerate() {
        assert_eq!(e.index as usize, i, "[{i}] index 连续");
    }
    for e in SCREEN_EVENTS.iter() {
        for reg in e.registrations {
            match reg.form {
                RegForm::Named => assert!(!reg.name.is_empty(), "[{}] Named 对须有名", e.index),
                RegForm::Direct => assert!(reg.name.is_empty(), "[{}] Direct 对无名", e.index),
                RegForm::Loop { base, .. } => assert_eq!(reg.event, base),
            }
            assert_ne!(reg.channel.key(), 0);
        }
    }
}
