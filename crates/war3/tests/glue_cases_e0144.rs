//! E-0144 F-SCREEN-CASE 屏级 case 语义产品化测试（主数据源 E-0121 复验摘要，
//! 兼证 E-0114/E-0120 首刀摘要；E-0102/E-0090 跨表）。
//!
//! 断言面（逐项指认见 docs/evidence/e0144.md「验收输入/预期」）：
//! - 活档直读互证：解析 `e0114-screen-event-semantics.txt` A/B 节逐 case 行，
//!   与 `glue::cases` 两屏全表逐条对（code/handler VA/来源；仓库 git 管理档，
//!   不依赖 testdata）；
//! - 跨表：注册集（glue::events SCREEN_EVENTS[2]/[3]）⊆ case 集；
//!   SCREEN_SLOT3_CASES Known 集与本表全集相等；延迟切屏写值↔BUILDERS 屏名；
//! - 机制断言：写集⊆回滚集、OK/Cancel 反转、落穿对、无 case5、计数、slot21 映射；
//! - 字面量锚（语料门后 Game.dll 在档性）。

mod common;

use war3::fdf::slot55;
use war3::glue::cases::{
    self, CaseSource, Confidence, MainMenuSlot21Route, MAIN_MENU_CASES, OPTIONS_MENU_CASES,
};
use war3::glue::{builders, events};
use war3::pe::PeImage;

const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn corpus(name: &str) -> String {
    format!(
        "{}/../../testdata/WarcraftIIIFrozenThrone/{name}",
        env!("CARGO_MANIFEST_DIR")
    )
}

/// 仓库内摘要档（git 管理，不依赖 testdata；路径同 glue_events_e0102 先例）。
fn summary(name: &str) -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../evidence/summaries/")
        .join(name);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("summary {name} unreadable: {e}"))
}

// ---------------------------------------------------------------------------
// ① 活档直读互证（E-0121 A/B 节逐 case 行 ↔ 常量表）
// ---------------------------------------------------------------------------

/// 解析一行 `  case 0xNN ( D) [来源] 名称 → 0xVA`（handler 为 `(inline)` 时 VA=0）。
fn parse_case_line(line: &str) -> Option<(u32, Option<u32>, String)> {
    let line = line.trim_start();
    let rest = line.strip_prefix("case ")?;
    let hexpart = rest.split_whitespace().next()?;
    let code = u32::from_str_radix(hexpart.strip_prefix("0x")?, 16).ok()?;
    // 取 `→` 之后
    let (_, tail) = line.split_once("→")?;
    let tail = tail.trim();
    let va = if tail.starts_with("(inline)") {
        Some(0u32)
    } else {
        let tok = tail.split_whitespace().next()?;
        let v = u32::from_str_radix(tok.strip_prefix("0x")?, 16).ok()?;
        Some(v)
    };
    // 来源标签：[FDF注册:名] / [直发:VA]（无 0x 前缀）/ [非FDF通道]
    let src = line
        .split_once('[')
        .and_then(|(_, r)| r.split_once(']'))
        .map(|(s, _)| s.to_string())?;
    Some((code, va, src))
}

/// 从摘要节提取 (code, handler_va, 来源标签) 表。
fn load_summary_cases(section_header: &str) -> Vec<(u32, Option<u32>, String)> {
    let text = summary("e0114-screen-event-semantics.txt");
    let mut out = Vec::new();
    let mut in_section = false;
    for line in text.lines() {
        if line.starts_with("== ") {
            in_section = line.contains(section_header);
            continue;
        }
        if !in_section {
            continue;
        }
        if let Some(parsed) = parse_case_line(line) {
            out.push(parsed);
        }
    }
    out
}

#[test]
fn main_menu_table_matches_summary() {
    let rows = load_summary_cases("A. MainMenuFrame");
    assert_eq!(rows.len(), 34, "summary A section has 34 case rows");
    for (code, va, src) in &rows {
        let entry = cases::main_menu_case(*code)
            .unwrap_or_else(|| panic!("case {code:#x} missing from MAIN_MENU_CASES"));
        assert_eq!(
            entry.handler_va,
            va.expect("summary rows carry VA"),
            "case {code:#x} handler VA"
        );
        // 来源标签互证：[FDF注册:名] / [直发:VA] / [非FDF通道]
        match (&entry.source, src.as_str()) {
            (CaseSource::Fdf(name), s) => {
                assert!(s.starts_with("FDF注册:"), "case {code:#x} source {s}");
                assert_eq!(&s["FDF注册:".len()..], *name, "case {code:#x} FDF name");
            }
            (CaseSource::Direct(prim), s) => {
                let want = u32::from_str_radix(s.strip_prefix("直发:").unwrap_or(""), 16)
                    .unwrap_or_else(|_| panic!("case {code:#x} source {s}"));
                assert_eq!(*prim, want, "case {code:#x} direct primitive VA");
            }
            (CaseSource::NonFdf, s) => assert_eq!(s, "非FDF通道", "case {code:#x} source {s}"),
        }
    }
    // 全集：0..0x21 无缺号。
    let codes: Vec<u32> = MAIN_MENU_CASES.iter().map(|c| c.code).collect();
    assert_eq!(
        codes,
        (0..=0x21u32).collect::<Vec<_>>(),
        "MainMenu case set 0..0x21"
    );
}

#[test]
fn options_menu_table_matches_summary() {
    let rows = load_summary_cases("B. OptionsMenu");
    assert_eq!(rows.len(), 24, "summary B section has 24 case rows");
    for (code, va, src) in &rows {
        let entry = cases::options_menu_case(*code)
            .unwrap_or_else(|| panic!("case {code:#x} missing from OPTIONS_MENU_CASES"));
        assert_eq!(
            entry.handler_va,
            va.expect("summary rows carry VA"),
            "case {code:#x} handler VA"
        );
        match (&entry.source, src.as_str()) {
            (CaseSource::Fdf(name), s) => {
                assert!(s.starts_with("FDF注册:"), "case {code:#x} source {s}");
                assert_eq!(&s["FDF注册:".len()..], *name);
            }
            (CaseSource::Direct(prim), s) => {
                let want = u32::from_str_radix(s.strip_prefix("直发:").unwrap(), 16).unwrap();
                assert_eq!(*prim, want);
            }
            (CaseSource::NonFdf, s) => assert_eq!(s, "非FDF通道"),
        }
    }
    // 全集：0..0x18 除 5（无 case5）。
    let codes: Vec<u32> = OPTIONS_MENU_CASES.iter().map(|c| c.code).collect();
    let want: Vec<u32> = (0..=0x18u32).filter(|c| *c != 5).collect();
    assert_eq!(codes, want, "Options case set 0..0x18 minus 5");
    assert!(!codes.contains(&5), "no case 5 in Options");
}

// ---------------------------------------------------------------------------
// ② 跨表断言（E-0102 注册集 / E-0090 屏枚举）
// ---------------------------------------------------------------------------

#[test]
fn registrations_subset_of_cases() {
    // MainMenu（屏 2）/Options（屏 3）：注册事件展开 ⊆ 本表 case 集；FDF 名对齐。
    for (index, table) in [(2usize, &MAIN_MENU_CASES[..]), (3, &OPTIONS_MENU_CASES[..])] {
        let se = events::screen_events(index).expect("screen events row");
        let reg_events = events::expand_events(se.registrations);
        for ev in &reg_events {
            assert!(
                table.iter().any(|c| c.code == *ev),
                "screen {index}: registered event {ev:#x} not in case table"
            );
        }
        // FDF 注册名 ↔ 表内 Fdf 来源逐名对齐。
        for reg in se.registrations {
            if let war3::glue::events::RegForm::Named = reg.form {
                assert!(
                    table.iter().any(|c| c.source == CaseSource::Fdf(reg.name)),
                    "screen {index}: FDF name {} not aligned in case table",
                    reg.name
                );
            }
        }
        // E-0102 case 集与本表全集相等。
        if let events::Slot3Cases::Known(known) = events::slot3_cases(index).unwrap() {
            let mut mine: Vec<u32> = table.iter().map(|c| c.code).collect();
            let mut theirs: Vec<u32> = known.to_vec();
            mine.sort_unstable();
            theirs.sort_unstable();
            assert_eq!(
                mine, theirs,
                "screen {index}: case set equals E-0102 Known set"
            );
        } else {
            panic!("screen {index}: expected Known slot3 cases");
        }
    }
}

#[test]
fn delayed_screen_targets_match_builders() {
    for (write_value, index, frame_def) in cases::DELAYED_SCREEN_TARGETS {
        let b = &builders::BUILDERS[index as usize];
        assert_eq!(b.frame_def, frame_def, "screen {index} frame_def");
        // 写值即屏枚举（SetScreen 实参=枚举，E-0121 C④）。
        assert_eq!(write_value, index as u32, "write value equals screen enum");
    }
}

// ---------------------------------------------------------------------------
// ③ 机制断言
// ---------------------------------------------------------------------------

#[test]
fn preference_write_set_subset_of_rollback() {
    assert!(
        cases::write_set_subset_of_rollback(),
        "Options write set ⊆ rollback set (E-0121 C②)"
    );
}

#[test]
fn ok_cancel_reversal_anchors() {
    let ok = cases::options_menu_case(3).expect("OK case");
    let cancel = cases::options_menu_case(4).expect("Cancel case");
    assert_eq!(ok.handler_va, cases::OPTIONS_OK_HANDLER);
    assert_eq!(cancel.handler_va, cases::OPTIONS_CANCEL_HANDLER);
    assert_eq!(ok.confidence, Confidence::Definite);
    // OK=写偏好+音频应用；Cancel=重读回滚（E-0120 事实②反转定案）。
    assert!(ok.summary.contains("应用"), "OK applies");
    assert!(cancel.summary.contains("回读"), "Cancel rolls back");
    // slot21 ESC 与 case 4 同函数（E-0121 B 节尾）。
    assert_eq!(cases::OPTIONS_SLOT21_CANCEL_HANDLER, cancel.handler_va);
}

#[test]
fn fallthrough_pairs_and_shared_handlers() {
    // MainMenu 两类落穿（E-0114/E-0121 分发结构）：
    // case2→0x12 = 空块直落（case2 无自身代码，**共体**同 handler FUN_6f2dac00）；
    // case0xf→0x1a = 条件落穿（+0x4ac==0 时 case0xf 自身代码 FUN_6f2e5ae0 执行后
    //   继续落入 0x1a 的 FUN_6f2b46c0——**不同 handler**）。
    let (from, to) = cases::FALLTHROUGH_MAIN_MENU[0];
    assert_eq!((from, to), (2, 0x12));
    let a = cases::main_menu_case(from).unwrap();
    let b = cases::main_menu_case(to).unwrap();
    assert_eq!(
        a.handler_va, b.handler_va,
        "case2→0x12 empty-block fallthrough shares handler"
    );

    let (from, to) = cases::FALLTHROUGH_MAIN_MENU[1];
    assert_eq!((from, to), (0x0f, 0x1a));
    let a = cases::main_menu_case(from).unwrap();
    let b = cases::main_menu_case(to).unwrap();
    assert_ne!(
        a.handler_va, b.handler_va,
        "case0xf→0x1a conditional fallthrough: distinct handlers"
    );
    assert_eq!(a.handler_va, 0x6f2e_5ae0, "case0xf own body runs first");
    assert_eq!(
        b.handler_va, 0x6f2b_46c0,
        "case0x1a is the fall-into target"
    );
    // Options：case0x10→0x11 空块直落。
    let (from, to) = cases::FALLTHROUGH_OPTIONS_MENU[0];
    assert_eq!((from, to), (0x10, 0x11));
    let a = cases::options_menu_case(from).unwrap();
    assert_eq!(a.handler_va, 0, "case 0x10 is inline (SUSPEND |= 1)");
    let b = cases::options_menu_case(to).unwrap();
    assert_eq!(b.handler_va, 0x6f7c_0e00);

    // slot21 分流共享动作（E-0121 事实③）：四路 VA 与对应 case 的 handler 相等。
    for (route, code) in [
        (MainMenuSlot21Route::RealmRelaunch, 0x21u32),
        (MainMenuSlot21Route::Exit, 0x0c),
        (MainMenuSlot21Route::RealmCancel, 0x13),
        (MainMenuSlot21Route::BnClose, 0x20),
    ] {
        let case = cases::main_menu_case(code).unwrap();
        assert_eq!(
            route.shared_handler_va(),
            case.handler_va,
            "slot21 route ↔ case {code:#x}"
        );
    }
}

#[test]
fn confidence_grading_preserved() {
    // 定性分级沿 E-0121（抽查锚）：case0x14=部分；case2/case0xe/案0x11=机制定；
    // 勘误三案（0x19/0xe/0x1e）复验后=定。
    assert_eq!(
        cases::main_menu_case(0x14).unwrap().confidence,
        Confidence::Partial
    );
    assert_eq!(
        cases::main_menu_case(0x02).unwrap().confidence,
        Confidence::Mechanism
    );
    assert_eq!(
        cases::main_menu_case(0x0e).unwrap().confidence,
        Confidence::Mechanism
    );
    assert_eq!(
        cases::options_menu_case(0x11).unwrap().confidence,
        Confidence::Mechanism
    );
    for code in [0x19u32, 0x0e, 0x1e] {
        let e = cases::main_menu_case(code).unwrap();
        assert!(
            e.summary.contains("勘误"),
            "case {code:#x} carries erratum note"
        );
    }
    assert!(cases::options_menu_case(0x16)
        .unwrap()
        .summary
        .contains("勘误"));
}

// ---------------------------------------------------------------------------
// ④ 字面量锚（语料门；E-0121 C⑤）
// ---------------------------------------------------------------------------

#[test]
fn literal_anchors_in_game_dll() {
    let path = corpus("Game.dll");
    if !std::path::Path::new(&path).exists() {
        panic!("missing corpus Game.dll — 语料缺失=红不跳过");
    }
    let data = std::fs::read(&path).expect("corpus read failed");
    assert_eq!(data.len(), 13_187_048);

    // 简版 sha 门（复用 common）。
    let digest = common::sha256(&data);
    let hexs: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(hexs, GAME_DLL_SHA256, "Game.dll identity");

    let image = PeImage::parse(&data).expect("PE parse");
    for needle in [
        "BNET_CONNECT_INIT",
        "BNET_CONNECT_DOWNLOAD",
        "Replay\\LastReplay.w3g",
        "Maps\\Test\\OrcVsOrc.w3m",
        "CreditsFile",
        "bnserver-WAR3.ini",
        "Battle.net Gateways",
        "Warcraft III.exe",
        "Frozen Throne.exe",
    ] {
        let raw = needle.as_bytes();
        let mut hits = 0;
        for section in image.sections() {
            let Some(blob) = image.read(section.virtual_address, section.raw_size as usize) else {
                continue;
            };
            let mut i = 0;
            while i + raw.len() < blob.len() {
                if &blob[i..i + raw.len()] == raw && blob[i + raw.len()] == 0 {
                    hits += 1;
                }
                i += 1;
            }
        }
        assert!(
            hits >= 1,
            "literal {needle:?} present in Game.dll (E-0121 C⑤)"
        );
    }
}

// ---------------------------------------------------------------------------
// ⑤ E-0148：CSinglePlayerMenu 27 case（E-0122 摘要活档互证 + 跨表 + 机制）
// ---------------------------------------------------------------------------

/// 解析 e0122-sp-cases.txt 事件号→业务动作表节的 case 行（`case <HEX> <rest>`）。
fn load_sp_case_lines() -> Vec<(u32, Option<u32>)> {
    let text = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../evidence/summaries/e0122-sp-cases.txt"),
    )
    .expect("summary e0122-sp-cases.txt unreadable");
    let mut out = Vec::new();
    let mut in_section = false;
    for line in text.lines() {
        if line.starts_with("== ") {
            in_section = line.contains("事件号→业务动作表");
            continue;
        }
        if !in_section {
            continue;
        }
        let t = line.trim_start();
        let Some(rest) = t.strip_prefix("case ") else {
            continue;
        };
        let Some(hexpart) = rest.split_whitespace().next() else {
            continue;
        };
        let Ok(code) = u32::from_str_radix(hexpart, 16) else {
            continue;
        };
        // handler 列：FUN_ 前缀才提取 VA（门控/离场旗标等中文词行不解析；
        // `FUN_6f2e4580(7)`/`FUN_6f33b500+选2` 带实参/后缀——截取前导十六进制段）。
        let va = rest.split_whitespace().nth(1).and_then(|tok| {
            tok.strip_prefix("FUN_").map(|_| {
                let digits: String = tok["FUN_".len()..]
                    .chars()
                    .take_while(|c| c.is_ascii_hexdigit())
                    .collect();
                u32::from_str_radix(&digits, 16).expect("FUN_ hex")
            })
        });
        out.push((code, va));
    }
    out
}

#[test]
fn single_player_table_matches_summary() {
    let rows = load_sp_case_lines();
    assert_eq!(rows.len(), 27, "summary carries 27 case rows");
    let mine: Vec<u32> = cases::SINGLE_PLAYER_MENU_CASES
        .iter()
        .map(|c| c.code)
        .collect();
    let theirs: Vec<u32> = {
        let mut v: Vec<u32> = rows.iter().map(|(c, _)| *c).collect();
        v.sort_unstable();
        v
    };
    let mut mine_sorted = mine.clone();
    mine_sorted.sort_unstable();
    assert_eq!(mine_sorted, theirs, "case code set equals summary rows");
    // 缺号 0xf/0x13（E-0102 Known 集一致；口径澄清见 e0148.md 契约⑥）。
    assert!(
        !mine.contains(&0x0f) && !mine.contains(&0x13),
        "no case 0xf/0x13"
    );

    // FUN_ 前缀行逐条对 VA（摘要行 → 常量表）。
    for (code, va) in &rows {
        let entry = cases::single_player_case(*code)
            .unwrap_or_else(|| panic!("case {code:#x} missing from table"));
        if let Some(v) = va {
            assert_eq!(entry.handler_va, *v, "case {code:#x} handler VA vs summary");
        }
    }
}

#[test]
fn single_player_cross_table() {
    // 屏 4：注册集 {0..4,6,7,8,9} ⊆ case 集；FDF 名逐名对齐；Known 集相等。
    let se = events::screen_events(4).expect("screen 4 events");
    let reg = events::expand_events(se.registrations);
    for ev in &reg {
        assert!(
            cases::SINGLE_PLAYER_MENU_CASES
                .iter()
                .any(|c| c.code == *ev),
            "registered event {ev:#x} not in case table"
        );
    }
    for r in se.registrations {
        if let war3::glue::events::RegForm::Named = r.form {
            assert!(
                cases::SINGLE_PLAYER_MENU_CASES
                    .iter()
                    .any(|c| c.source == CaseSource::Fdf(r.name)),
                "FDF name {} not aligned",
                r.name
            );
        }
    }
    if let events::Slot3Cases::Known(known) = events::slot3_cases(4).unwrap() {
        let mut mine: Vec<u32> = cases::SINGLE_PLAYER_MENU_CASES
            .iter()
            .map(|c| c.code)
            .collect();
        let mut theirs: Vec<u32> = known.to_vec();
        mine.sort_unstable();
        theirs.sort_unstable();
        assert_eq!(mine, theirs, "case set equals E-0102 Known set (screen 4)");
    }
}

#[test]
fn single_player_mechanics() {
    // 前五模式直入 FUN_6f2e4580(携 id)；Cancel（case 6）先发点击音再携 id 0x2（特例）。
    for (code, id, name) in cases::MODE_IDS.iter().take(5) {
        let entry =
            cases::single_player_case(*code).unwrap_or_else(|| panic!("mode case {code:#x}"));
        assert_eq!(
            entry.handler_va,
            cases::FN_MODE_SELECT,
            "mode case {code:#x} ({name})"
        );
        assert!(
            entry.summary.contains(&format!("id={id:#x}")),
            "case {code:#x} carries id {id:#x}"
        );
    }
    let cancel = cases::single_player_case(0x06).unwrap();
    assert_eq!(cancel.handler_va, cases::FN_CLICK_SOUND);
    assert!(
        cancel.summary.contains("id 0x2"),
        "Cancel carries id 0x2 in summary"
    );

    // 共块对 9/0xd 同 VA。
    let (a, b) = cases::SHARED_BLOCK_SELECT;
    assert_eq!(
        cases::single_player_case(a).unwrap().handler_va,
        cases::single_player_case(b).unwrap().handler_va,
        "case 9/0xd shared block"
    );

    // case0x5 门控 inline + 字段常量。
    let gate = cases::single_player_case(0x05).unwrap();
    assert_eq!(gate.handler_va, 0);
    assert_eq!(cases::MODE_ID_FIELD, 0x2c0);
    assert_eq!(cases::MODE_GATE_FIELD, 0x2c4);

    // 离场旗标跨屏统一：case0x1a 复用 SUSPEND_FLAG_VA（E-0120 同全局）。
    let leave = cases::single_player_case(0x1a).unwrap();
    assert_eq!(leave.handler_va, cases::FN_SETSCREEN);
    assert_eq!(cases::SUSPEND_FLAG_VA, 0x6fb6_62e8);
    assert!(leave.summary.contains("6fb662e8") || leave.summary.contains("同一全局"));

    // 分发体地址锚（E-0064 e64b）。
    assert_eq!(cases::DISPATCH_SINGLE_PLAYER, 0x6f2d_2a80);
    assert_eq!(cases::FN_MODE_APPLY, 0x6f2e_c620);
    assert_eq!(cases::FN_MODE_NOTIFY, 0x6f2e_c6b0);
    assert_eq!(cases::PROFILE_ADD_HANDLER, 0x6f2c_7060);
    assert_eq!(cases::PROFILE_DELETE_HANDLER, 0x6f2c_df80);
}

// ---------------------------------------------------------------------------
// ⑥ E-0123：对战与战役四屏 51 case（摘要活档互证 + 跨表 + 机制）
// ---------------------------------------------------------------------------

/// 解析 e0123-four-screens.txt 屏节 case 行（`case <hex> …`；按分发体 VA 定节，
/// 避开 Campaign/CustomCampaign 子串互含）。
fn load_e0123_case_lines(section_va: &str) -> Vec<(u32, String)> {
    let text = summary("e0123-four-screens.txt");
    let mut out = Vec::new();
    let mut in_section = false;
    for line in text.lines() {
        if line.starts_with("== ") {
            in_section = line.contains(section_va);
            continue;
        }
        if !in_section {
            continue;
        }
        let t = line.trim_start();
        let Some(rest) = t.strip_prefix("case ") else {
            continue;
        };
        let Some(hexpart) = rest.split_whitespace().next() else {
            continue;
        };
        let Ok(code) = u32::from_str_radix(hexpart, 16) else {
            continue;
        };
        out.push((code, line.to_string()));
    }
    out
}

/// 单屏对合：摘要行数=表长、case 号集全等、非零 handler VA 必须出现在摘要行。
fn check_e0123_screen(
    section_va: &str,
    expect_len: usize,
    table: &[cases::CaseEntry],
    lookup: fn(u32) -> Option<cases::CaseEntry>,
) {
    let rows = load_e0123_case_lines(section_va);
    assert_eq!(rows.len(), expect_len, "summary rows for {section_va}");
    assert_eq!(table.len(), expect_len, "table len for {section_va}");
    let mut mine: Vec<u32> = table.iter().map(|c| c.code).collect();
    mine.sort_unstable();
    let mut theirs: Vec<u32> = rows.iter().map(|(c, _)| *c).collect();
    theirs.sort_unstable();
    assert_eq!(mine, theirs, "case set vs summary rows for {section_va}");
    for (code, line) in &rows {
        let entry = lookup(*code).unwrap_or_else(|| panic!("case {code:#x} missing"));
        if entry.handler_va != 0 {
            let hex = format!("{:x}", entry.handler_va);
            assert!(
                line.contains(&hex),
                "case {code:#x} handler {hex} absent from summary line: {line}"
            );
        }
    }
}

#[test]
fn four_screens_case_sets_match_summary() {
    check_e0123_screen(
        "0x6f2d2ec0",
        15,
        &cases::SKIRMISH_CASES,
        cases::skirmish_case,
    );
    check_e0123_screen(
        "0x6f2d1770",
        11,
        &cases::CAMPAIGN_CASES,
        cases::campaign_case,
    );
    check_e0123_screen(
        "0x6f2d19e0",
        10,
        &cases::CUSTOM_CAMPAIGN_CASES,
        cases::custom_campaign_case,
    );
    check_e0123_screen(
        "0x6f2d1f40",
        15,
        &cases::LM_CREATE_CASES,
        cases::lm_create_case,
    );
}

#[test]
fn four_screens_cross_table() {
    // 屏 5/7/6/9：分发体锚 + 注册⊆case + Named 名⊆Fdf 源 + Known 集全等。
    let checks: [(usize, u32, &[cases::CaseEntry]); 4] = [
        (5, cases::DISPATCH_SKIRMISH, &cases::SKIRMISH_CASES),
        (7, cases::DISPATCH_CAMPAIGN, &cases::CAMPAIGN_CASES),
        (
            6,
            cases::DISPATCH_CUSTOM_CAMPAIGN,
            &cases::CUSTOM_CAMPAIGN_CASES,
        ),
        (9, cases::DISPATCH_LM_CREATE, &cases::LM_CREATE_CASES),
    ];
    for (idx, disp, table) in checks {
        let se = events::screen_events(idx).unwrap_or_else(|| panic!("screen {idx}"));
        assert_eq!(se.slot3_va, disp, "screen {idx} dispatch anchor");
        for ev in events::expand_events(se.registrations) {
            assert!(
                table.iter().any(|c| c.code == ev),
                "screen {idx} registered {ev:#x} not in case table"
            );
        }
        for r in se.registrations {
            if let war3::glue::events::RegForm::Named = r.form {
                assert!(
                    table.iter().any(|c| c.source == CaseSource::Fdf(r.name)),
                    "screen {idx} FDF name {} not aligned",
                    r.name
                );
            }
        }
        if let events::Slot3Cases::Known(known) = events::slot3_cases(idx).unwrap() {
            let mut mine: Vec<u32> = table.iter().map(|c| c.code).collect();
            let mut theirs: Vec<u32> = known.to_vec();
            mine.sort_unstable();
            theirs.sort_unstable();
            assert_eq!(mine, theirs, "screen {idx} case set equals E-0102 Known");
        }
    }
}

#[test]
fn four_screens_mechanics() {
    // ① 游戏模式三写点三值 {2,7,4}；全局=E-0144 GLOBAL_SCREEN_REQUEST_VA 同址；
    //    三写点 case 的 handler 均为配对卸载体 FUN_6f30fa20（MainMenu 行跨表对合）。
    assert_eq!(cases::GAME_MODE_WRITE_POINTS.map(|(_, _, v)| v), [2, 7, 4]);
    assert_eq!(cases::GLOBAL_SCREEN_REQUEST_VA, 0x6fb6_9028);
    assert_eq!(
        cases::main_menu_case(0x16).unwrap().handler_va,
        0x6f30_fa20,
        "MainMenu case0x16 paired unload body"
    );
    assert_eq!(cases::campaign_case(0x10).unwrap().handler_va, 0x6f30_fa20);
    assert!(cases::campaign_case(0x10).unwrap().summary.contains("=7"));
    assert_eq!(
        cases::custom_campaign_case(0x05).unwrap().handler_va,
        0x6f30_fa20
    );
    assert!(cases::custom_campaign_case(0x05)
        .unwrap()
        .summary
        .contains("=4"));

    // ② 离场旗标分档：8 项=轻退场 6 + 全清 2；Campaign 全清 {0x10,0x14}；
    //    旗标与 E-0144 SUSPEND_FLAG_VA 同址。
    assert_eq!(cases::LEAVE_FLAG_CASES.len(), 8);
    let full: Vec<u32> = cases::LEAVE_FLAG_CASES
        .iter()
        .filter(|(_, _, k)| *k == cases::LeaveKind::FullClear)
        .map(|(_, c, _)| *c)
        .collect();
    assert_eq!(full, vec![0x10, 0x14], "full-clear pair on Campaign");
    let light = cases::LEAVE_FLAG_CASES
        .iter()
        .filter(|(_, _, k)| *k == cases::LeaveKind::Light)
        .count();
    assert_eq!(light, 6);
    for (screen, code, kind) in cases::LEAVE_FLAG_CASES {
        if screen == "Campaign" {
            assert_eq!(kind, cases::LeaveKind::FullClear);
            assert!(code == 0x10 || code == 0x14);
        } else {
            assert_eq!(kind, cases::LeaveKind::Light, "{screen} case {code:#x}");
        }
    }
    assert_eq!(cases::SUSPEND_FLAG_VA, 0x6fb6_62e8, "same flag as E-0144");

    // ③ 孪生/共形 handler 对。
    assert_eq!(
        cases::skirmish_case(0x01).unwrap().handler_va,
        cases::FN_LEAVE_REBUILD
    );
    assert_eq!(
        cases::lm_create_case(0x07).unwrap().handler_va,
        cases::FN_LEAVE_REBUILD
    );
    assert_eq!(
        cases::skirmish_case(0x06).unwrap().handler_va,
        cases::FN_CONTROLSET_LEAVE
    );
    assert_eq!(
        cases::lm_create_case(0x0d).unwrap().handler_va,
        cases::FN_CONTROLSET_LEAVE
    );
    assert_eq!(
        cases::campaign_case(0x0f).unwrap().handler_va,
        cases::TWIN_POPUP_UNREGISTER.0
    );
    assert_eq!(
        cases::custom_campaign_case(0x04).unwrap().handler_va,
        cases::TWIN_POPUP_UNREGISTER.1
    );
    assert_eq!(
        cases::campaign_case(0x0e).unwrap().handler_va,
        cases::TWIN_PASSTHROUGH.0
    );
    assert_eq!(
        cases::custom_campaign_case(0x03).unwrap().handler_va,
        cases::TWIN_PASSTHROUGH.1
    );

    // ④ 难度分支/战役装载/认证图标/教程族常量。
    assert_eq!(
        cases::CAMPAIGN_DIFFICULTY_BRANCHES.map(|(v, _)| v),
        [1, 3, 4]
    );
    assert_eq!(cases::CAMPAIGN_DIFFICULTY_FIELD, 0x3f4);
    assert_eq!(cases::CAMPAIGN_DIFFICULTY_MODE_OFFSET, 0x48);
    assert_eq!(cases::CAMPAIGN_DIFFICULTY_GATE, 0x6f33_9cc0);
    assert_eq!(cases::FN_CAMPAIGN_MISSION_LOAD, 0x6f2c_e650);
    assert_eq!(cases::FN_MAP_ICON_FAMILY, 0x6f2d_b540);
    assert_eq!(cases::FN_TUTORIAL_CLEARED_WRITE, 0x6f22_bcf0);
    assert_eq!(cases::TUTORIAL_FLAG_VA, 0x6fb_e5388);
    assert!(cases::campaign_case(0x01)
        .unwrap()
        .summary
        .contains("TutorialCleared"));

    // ⑤ 76B 轻量体四件与分发体锚。
    assert_eq!(cases::FN_ADV_OPTIONS_SKIRMISH, 0x6f2c_7160);
    assert_eq!(cases::FN_MAP_INFO_SKIRMISH, 0x6f2d_9540);
    assert_eq!(cases::FN_ADV_OPTIONS_LM, 0x6f2c_7150);
    assert_eq!(cases::FN_MAP_INFO_LM, 0x6f2d_9530);
    assert_eq!(cases::DISPATCH_SKIRMISH, 0x6f2d_2ec0);
    assert_eq!(cases::DISPATCH_CAMPAIGN, 0x6f2d_1770);
    assert_eq!(cases::DISPATCH_CUSTOM_CAMPAIGN, 0x6f2d_19e0);
    assert_eq!(cases::DISPATCH_LM_CREATE, 0x6f2d_1f40);
}

// ---------------------------------------------------------------------------
// ⑦ E-0158：LMJoin+GameChatroom 两屏 33 case（E-0125 摘要活档互证+跨表+机制）
// ---------------------------------------------------------------------------

/// 解析 e0125-joinchat.txt 屏节 case 行（按分发体 VA 定节；行内 handler 以
/// `FUN_` 前缀首现提取——与 S 窗 check_e0123_screen 的「handler hex ∈ 行」互为
/// 反向校验）。
fn load_e0125_case_lines(section_va: &str) -> Vec<(u32, Option<u32>, String)> {
    let text = summary("e0125-joinchat.txt");
    let mut out = Vec::new();
    let mut in_section = false;
    for line in text.lines() {
        if line.starts_with("== ") {
            in_section = line.contains(section_va);
            continue;
        }
        if !in_section {
            continue;
        }
        let t = line.trim_start();
        let Some(rest) = t.strip_prefix("case ") else {
            continue;
        };
        let Some(hexpart) = rest.split_whitespace().next() else {
            continue;
        };
        let Ok(code) = u32::from_str_radix(hexpart, 16) else {
            continue;
        };
        // 行内首个 `FUN_` 子串（`|1+FUN_…` 粘连 token 也能命中；摘要行
        // handler 列居首，首现即 handler）。
        let va = rest.find("FUN_").map(|i| {
            let digits: String = rest[i + 4..]
                .chars()
                .take_while(|c| c.is_ascii_hexdigit())
                .collect();
            u32::from_str_radix(&digits, 16).expect("FUN_ hex")
        });
        out.push((code, va, line.to_string()));
    }
    out
}

/// 单屏对合：行数=表长、case 号集全等、行内 FUN_ VA 与表 handler 逐条相等
/// （无 FUN_ 行 → handler 必为 0=inline）。
fn check_e0125_screen(
    section_va: &str,
    expect_len: usize,
    table: &[cases::CaseEntry],
    lookup: fn(u32) -> Option<cases::CaseEntry>,
) {
    let rows = load_e0125_case_lines(section_va);
    assert_eq!(rows.len(), expect_len, "summary rows for {section_va}");
    assert_eq!(table.len(), expect_len, "table len for {section_va}");
    let mut mine: Vec<u32> = table.iter().map(|c| c.code).collect();
    mine.sort_unstable();
    let mut theirs: Vec<u32> = rows.iter().map(|(c, _, _)| *c).collect();
    theirs.sort_unstable();
    assert_eq!(mine, theirs, "case set vs summary rows for {section_va}");
    for (code, va, line) in &rows {
        let entry = lookup(*code).unwrap_or_else(|| panic!("case {code:#x} missing"));
        match va {
            Some(v) => assert_eq!(
                entry.handler_va, *v,
                "case {code:#x} handler vs summary line: {line}"
            ),
            None => assert_eq!(
                entry.handler_va, 0,
                "case {code:#x} no FUN_ in line => inline: {line}"
            ),
        }
    }
}

#[test]
fn lm_join_chatroom_match_summary() {
    check_e0125_screen("0x6f2d2140", 14, &cases::LM_JOIN_CASES, cases::lm_join_case);
    check_e0125_screen(
        "0x6f2d1b70",
        19,
        &cases::GAME_CHATROOM_CASES,
        cases::game_chatroom_case,
    );
}

#[test]
fn lm_join_chatroom_cross_table() {
    // 屏 8（LMJoin）与屏 11（GameChatroom）：slot3_va / 注册⊆case / FDF 名 /
    // Known 集全等。
    let screens: [(usize, u32, &[cases::CaseEntry]); 2] = [
        (8, cases::DISPATCH_LM_JOIN, &cases::LM_JOIN_CASES),
        (
            11,
            cases::DISPATCH_GAME_CHATROOM,
            &cases::GAME_CHATROOM_CASES,
        ),
    ];
    for (index, dispatch, table) in screens {
        let se = events::screen_events(index).unwrap_or_else(|| panic!("screen {index}"));
        assert_eq!(se.slot3_va, dispatch, "screen {index} slot3_va");
        let reg = events::expand_events(se.registrations);
        for ev in &reg {
            assert!(
                table.iter().any(|c| c.code == *ev),
                "screen {index}: registered event {ev:#x} not in case table"
            );
        }
        for r in se.registrations {
            if let war3::glue::events::RegForm::Named = r.form {
                assert!(
                    table.iter().any(|c| c.source == CaseSource::Fdf(r.name)),
                    "screen {index}: FDF name {} not aligned",
                    r.name
                );
            }
        }
        if let events::Slot3Cases::Known(known) = events::slot3_cases(index).unwrap() {
            let mut mine: Vec<u32> = table.iter().map(|c| c.code).collect();
            let mut theirs: Vec<u32> = known.to_vec();
            mine.sort_unstable();
            theirs.sort_unstable();
            assert_eq!(mine, theirs, "screen {index} case set vs E-0102 Known");
        }
    }
    // 分发体锚与 events.rs 屏 8/11 同值。
    assert_eq!(cases::DISPATCH_LM_JOIN, 0x6f2d_2140);
    assert_eq!(cases::DISPATCH_GAME_CHATROOM, 0x6f2d_1b70);
}

#[test]
fn lm_join_chatroom_mechanics() {
    // ③ 聊天色码格式串与两消费点（case9 接收显示 / case5 发送回显）。
    assert_eq!(cases::CHAT_COLOR_FORMAT, "|CFFFED312%s:|R %s");
    assert_eq!(
        cases::game_chatroom_case(0x09).unwrap().handler_va,
        cases::CHAT_COLOR_CONSUMERS[0]
    );
    assert_eq!(
        cases::game_chatroom_case(0x05).unwrap().handler_va,
        cases::CHAT_COLOR_CONSUMERS[1]
    );
    assert!(
        cases::game_chatroom_case(0x09)
            .unwrap()
            .summary
            .contains("聊天接收显示"),
        "case9 receiver semantics"
    );

    // ④ TeamSetup 接线（E-0102 事实⑦）：getter 体=case0xa handler，全局对象 VA。
    let ts = cases::game_chatroom_case(0x0a).unwrap();
    // case0xa handler=操作体 FUN_6f2ce600；FUN_6f2821e0=体内 getter（被调）。
    assert_eq!(ts.handler_va, 0x6f2c_e600);
    assert_eq!(cases::FN_TEAMSETUP_GETTER, 0x6f28_21e0);
    assert!(
        ts.summary.contains("FUN_6f2821e0"),
        "getter callee in summary"
    );
    assert_eq!(cases::TEAMSETUP_GLOBAL_VA, 0x6fbe_4fe0);
    assert!(ts.summary.contains("TeamSetup"));

    // ① 负断言：两屏 case 行均不写游戏模式全局（E-0125 事实①——与
    // E-0123 三写点互补；对战房不设模式）。
    for va in ["0x6f2d2140", "0x6f2d1b70"] {
        for (_, _, line) in load_e0125_case_lines(va) {
            assert!(
                !line.contains("6fb69028"),
                "screen {va} must not write game-mode global: {line}"
            );
        }
    }

    // ② 离场旗标 |=1 两屏在案（LMJoin case0xd / Chatroom case0x11、0x12 携带）。
    assert_eq!(
        cases::lm_join_case(0x0d).unwrap().handler_va,
        cases::FN_SETSCREEN
    );
    assert!(cases::lm_join_case(0x0d).unwrap().summary.contains("|=1"));
    assert_eq!(cases::game_chatroom_case(0x11).unwrap().handler_va, 0);
    assert!(cases::game_chatroom_case(0x11)
        .unwrap()
        .summary
        .contains("纯 |=1"));
    assert_eq!(
        cases::game_chatroom_case(0x12).unwrap().handler_va,
        cases::FN_NET_LOGOUT
    );

    // 装载准备/开档/开始游戏/聊天孪生对锚。
    assert_eq!(cases::FN_LOAD_PREPARE_LM, 0x6f2e_4350);
    assert_eq!(
        cases::lm_join_case(0x03).unwrap().handler_va,
        cases::FN_LOAD_PREPARE_LM
    );
    assert!(cases::lm_join_case(0x03).unwrap().summary.contains("(2)"));
    assert_eq!(cases::FN_JOIN_OPEN_LIST, 0x6f29_1ca0);
    assert_eq!(cases::lm_join_case(0x02).unwrap().handler_va, 0x6f2d_63f0);
    assert_eq!(cases::FN_START_GAME_CHAT, 0x6f2d_c570);
    assert_eq!(
        cases::game_chatroom_case(0x00).unwrap().handler_va,
        cases::FN_START_GAME_CHAT
    );
    assert_eq!(cases::TWIN_CHAT_370, (0x6f2d_a3d0, 0x6f2d_a340));
    assert_eq!(
        cases::game_chatroom_case(0x0d).unwrap().handler_va,
        cases::TWIN_CHAT_370.0
    );
    assert_eq!(
        cases::game_chatroom_case(0x0e).unwrap().handler_va,
        cases::TWIN_CHAT_370.1
    );
}

// ---------------------------------------------------------------------------
// ⑧ E-0126：ViewReplay+LoadSaved+ScoreScreen+Title 四屏（摘要活档互证+跨表+
// 机制+字面量锚；屏级语义第五刀）
// ---------------------------------------------------------------------------

/// 解析 e0126-screen-semantics.txt 屏节 case 行（按分发体 VA 定节；行格式
/// `case <hex> <handler列> <语义>`——handler 列第二 token：`FUN_…` 前缀取
/// 前导十六进制段=分发目标首调，`内联`/`同形(N)` → None=inline 块）。
fn load_e0126_case_lines(section_va: &str) -> Vec<(u32, Option<u32>, String)> {
    let text = summary("e0126-screen-semantics.txt");
    let mut out = Vec::new();
    let mut in_section = false;
    for line in text.lines() {
        if line.starts_with("== ") {
            in_section = line.contains(section_va);
            continue;
        }
        if !in_section {
            continue;
        }
        let t = line.trim_start();
        let Some(rest) = t.strip_prefix("case ") else {
            continue;
        };
        let mut it = rest.split_whitespace();
        let Some(hexpart) = it.next() else {
            continue;
        };
        let Ok(code) = u32::from_str_radix(hexpart, 16) else {
            continue;
        };
        let va = it.next().and_then(|tok| {
            tok.strip_prefix("FUN_").map(|tail| {
                let digits: String = tail.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
                u32::from_str_radix(&digits, 16).expect("FUN_ hex")
            })
        });
        out.push((code, va, line.to_string()));
    }
    out
}

/// 单屏对合：行数=表长、case 号集全等、行内 handler 列与表 handler_va
/// 逐条相等（`内联`/`同形` 行 → handler 必为 0）。
fn check_e0126_screen(
    section_va: &str,
    expect_len: usize,
    table: &[cases::CaseEntry],
    lookup: fn(u32) -> Option<cases::CaseEntry>,
) {
    let rows = load_e0126_case_lines(section_va);
    assert_eq!(rows.len(), expect_len, "summary rows for {section_va}");
    assert_eq!(table.len(), expect_len, "table len for {section_va}");
    let mut mine: Vec<u32> = table.iter().map(|c| c.code).collect();
    mine.sort_unstable();
    let mut theirs: Vec<u32> = rows.iter().map(|(c, _, _)| *c).collect();
    theirs.sort_unstable();
    assert_eq!(mine, theirs, "case set vs summary rows for {section_va}");
    for (code, va, line) in &rows {
        let entry = lookup(*code).unwrap_or_else(|| panic!("case {code:#x} missing"));
        match va {
            Some(v) => assert_eq!(
                entry.handler_va, *v,
                "case {code:#x} handler vs summary line: {line}"
            ),
            None => assert_eq!(
                entry.handler_va, 0,
                "case {code:#x} 内联/同形 => inline handler 0: {line}"
            ),
        }
    }
}

#[test]
fn e0126_screens_match_summary() {
    check_e0126_screen(
        "0x6f2d30e0",
        10,
        &cases::VIEW_REPLAY_CASES,
        cases::view_replay_case,
    );
    check_e0126_screen(
        "0x6f2d1d80",
        10,
        &cases::LOAD_SAVED_CASES,
        cases::load_saved_case,
    );
    check_e0126_screen(
        "0x6f2d2950",
        15,
        &cases::SCORE_SCREEN_CASES,
        cases::score_screen_case,
    );
    // VR 缺 case3（E-0102 Known 集同口径）。
    assert!(cases::view_replay_case(0x03).is_none(), "no case 3 on VR");
}

#[test]
fn e0194_ss_teardown_family_and_color_trigger() {
    // case 体与拆除主是两个体（0x6f2ef090 vs 0x6f2e9e70）。
    assert_eq!(cases::FN_SS_TEARDOWN, 0x6f2e_f090);
    assert_eq!(cases::SS_TEARDOWN_MAIN, 0x6f2e_9e70);
    assert_ne!(cases::FN_SS_TEARDOWN, cases::SS_TEARDOWN_MAIN);

    // 四内层 VA 互异，字节数与档内登记一致。
    let bodies = [
        (
            cases::SS_TEARDOWN_EMPTY_PRED,
            cases::SS_TEARDOWN_EMPTY_PRED_BYTES,
        ),
        (
            cases::SS_TEARDOWN_SWITCHER,
            cases::SS_TEARDOWN_SWITCHER_BYTES,
        ),
        (
            cases::SS_TEARDOWN_PLAYER_CLEAN,
            cases::SS_TEARDOWN_PLAYER_CLEAN_BYTES,
        ),
        (cases::SS_TEARDOWN_MAIN, cases::SS_TEARDOWN_MAIN_BYTES),
    ];
    assert_eq!(bodies.map(|(_, b)| b), [66, 188, 297, 964], "四内层字节数");
    for i in 0..bodies.len() {
        for j in (i + 1)..bodies.len() {
            assert_ne!(bodies[i].0, bodies[j].0, "内层体 {i} 与 {j} VA 重复");
        }
    }

    // 逐玩家清理的偏移与当前对象全局。
    assert_eq!(cases::SS_TEARDOWN_PLAYER_TABLE_OFF, 0x20c);
    assert_eq!(cases::SS_TEARDOWN_PLAYER_VT_OFF, 0xf4);
    assert_eq!(cases::SS_TEARDOWN_PLAYER_COUNT_OFF, 0x184);
    assert_eq!(cases::TEAM_COLOR_CURRENT_VA, 0x6fbe_61ec);

    // 触发源与槽55 装载表对合（E-0166 三元组：名→事件→字段）。
    let row = slot55::SCORE_SCREEN_TABLE
        .rows
        .iter()
        .flat_map(|r| r.expand())
        .find(|r| r.name == cases::SS_TEAM_COLOR_BUTTON)
        .expect("SCORE_SCREEN_TABLE 缺 ScoreScreenTeamColorButton");
    assert_eq!(row.event, Some(cases::SS_TEAM_COLOR_EVENT));
    assert_eq!(row.field, Some(cases::SS_TEAM_COLOR_FIELD));
    assert_eq!(row.kind, "GLUEBUTTON");
    assert_eq!(cases::SS_TEAM_COLOR_BUTTON_NAME_VA, 0x6f98_5afc);
    assert_eq!(cases::SS_TEAM_COLOR_DIRECT_KEY, 0x4009_0064);

    // case0xe 表项挂拆除族体、经直接注册原语进表。
    let entry = cases::score_screen_case(0x0e).unwrap();
    assert_eq!(entry.handler_va, cases::FN_SS_TEARDOWN);
    assert_eq!(entry.source, CaseSource::Direct(0x6f0b_f020));

    // 12/5/4 同值域：玩家行 12，列头 Overview 4 / 其余 5。
    assert_eq!(cases::SS_PLAYER_ROW_LIMIT, 12);
    assert_eq!(cases::SS_COLUMN_COUNT_OVERVIEW, 4);
    assert_eq!(cases::SS_COLUMN_COUNT_OTHER, 5);
    assert!(cases::SS_PLAYER_ROW_LIMIT > cases::SS_COLUMN_COUNT_OTHER);
}

#[test]
fn e0126_screens_cross_table() {
    // 屏 13（VR）/14（LS）/12（SS）：slot3_va / 注册⊆case / Named 名 /
    // Known 集全等。
    let screens: [(usize, u32, &[cases::CaseEntry]); 3] = [
        (13, cases::DISPATCH_VIEW_REPLAY, &cases::VIEW_REPLAY_CASES),
        (14, cases::DISPATCH_LOAD_SAVED, &cases::LOAD_SAVED_CASES),
        (12, cases::DISPATCH_SCORE_SCREEN, &cases::SCORE_SCREEN_CASES),
    ];
    for (index, dispatch, table) in screens {
        let se = events::screen_events(index).unwrap_or_else(|| panic!("screen {index}"));
        assert_eq!(se.slot3_va, dispatch, "screen {index} slot3_va");
        for ev in events::expand_events(se.registrations) {
            assert!(
                table.iter().any(|c| c.code == ev),
                "screen {index}: registered event {ev:#x} not in case table"
            );
        }
        for r in se.registrations {
            if let war3::glue::events::RegForm::Named = r.form {
                assert!(
                    table.iter().any(|c| c.source == CaseSource::Fdf(r.name)),
                    "screen {index}: FDF name {} not aligned",
                    r.name
                );
            }
        }
        if let events::Slot3Cases::Known(known) = events::slot3_cases(index).unwrap() {
            let mut mine: Vec<u32> = table.iter().map(|c| c.code).collect();
            let mut theirs: Vec<u32> = known.to_vec();
            mine.sort_unstable();
            theirs.sort_unstable();
            assert_eq!(mine, theirs, "screen {index} case set vs E-0102 Known");
        }
    }

    // SS 来源对齐（E-0102 注册通道原语 ↔ 表 Direct(prim) 双向；勘误候选
    // 口径：注册 13 件/未注册 {4,0xc}，见 e0126.md 认领块）。
    let se = events::screen_events(12).unwrap();
    let mut reg_prim: Vec<(u32, u32)> = Vec::new();
    for r in se.registrations {
        let prim = r.channel.primitive_va();
        match r.form {
            war3::glue::events::RegForm::Loop { base, bound } => {
                for ev in base..base + bound {
                    reg_prim.push((ev, prim));
                }
            }
            war3::glue::events::RegForm::Named | war3::glue::events::RegForm::Direct => {
                reg_prim.push((r.event, prim));
            }
        }
    }
    // 双循环 5..9 展开含重复行（4+5+5+4=18），去重后 13 件。
    let mut distinct: Vec<u32> = reg_prim.iter().map(|(ev, _)| *ev).collect();
    distinct.sort_unstable();
    distinct.dedup();
    assert_eq!(distinct.len(), 13, "SS registered events = 13 (E-0102)");
    for entry in &cases::SCORE_SCREEN_CASES[..] {
        match entry.source {
            CaseSource::Direct(prim) => {
                assert!(
                    reg_prim.contains(&(entry.code, prim)),
                    "SS case {:#x} Direct({prim:#x}) must be registered under same primitive",
                    entry.code
                );
            }
            CaseSource::NonFdf => {
                assert!(
                    !reg_prim.iter().any(|(ev, _)| *ev == entry.code),
                    "SS case {:#x} NonFdf must be unregistered",
                    entry.code
                );
            }
            CaseSource::Fdf(_) => panic!("SS has no FDF-named source"),
        }
    }
    let unreg: Vec<u32> = cases::SCORE_SCREEN_CASES
        .iter()
        .filter(|c| c.source == CaseSource::NonFdf)
        .map(|c| c.code)
        .collect();
    assert_eq!(unreg, vec![4, 0xc], "SS unregistered cases = {{4, 0xc}}");

    // 屏 0 Title（E-0126 事实⑩超取代）：分发体锚 + 槽3 集收口 NoSwitch +
    // 零注册（纯代码屏）。
    let title = events::screen_events(0).unwrap();
    assert_eq!(title.slot3_va, cases::DISPATCH_TITLE);
    assert!(title.registrations.is_empty());
    assert!(matches!(
        events::slot3_cases(0).unwrap(),
        events::Slot3Cases::NoSwitch
    ));
}

#[test]
fn e0126_mechanics() {
    // ① 游戏模式第四写点族：{VR c6=4, LS c5=4, SS 退场=0x11 哨兵}；0x11 为
    //    E-0123 三值之外的新值，4 与 CustomCampaign 同值复用。
    assert_eq!(
        cases::GAME_MODE_WRITE_POINTS_E0126,
        [
            ("ViewReplay", 0x06u32, 4u32),
            ("LoadSaved", 0x05, 4),
            ("ScoreScreenExit", 0x0d, 0x11)
        ]
    );
    assert_eq!(cases::GAME_MODE_SENTINEL_IDLE, 0x11);
    let e0123_values: Vec<u32> = cases::GAME_MODE_WRITE_POINTS
        .iter()
        .map(|(_, _, v)| *v)
        .collect();
    assert!(!e0123_values.contains(&0x11), "0x11 is new vs E-0123");
    assert!(e0123_values.contains(&4), "4 reuses CustomCampaign value");
    assert!(cases::view_replay_case(0x06)
        .unwrap()
        .summary
        .contains("DAT_6fb69028=4"));
    assert!(cases::load_saved_case(0x05)
        .unwrap()
        .summary
        .contains("DAT_6fb69028=4"));
    // SS 写点在退场族 FUN_6f2e2790（case0xd 收敛），不在分发器本体。
    assert_eq!(cases::FN_SS_EXIT_FAMILY, 0x6f2e_2790);
    let exit_case = cases::score_screen_case(0x0d).unwrap();
    assert_eq!(exit_case.handler_va, cases::FN_SS_EXIT_ROUTE);
    assert_eq!(cases::FN_SS_EXIT_ROUTE, 0x6f2c_6d60);
    assert!(
        exit_case.summary.contains("&=0xfffffffe"),
        "清位重置回置新形"
    );
    assert!(exit_case.summary.contains("0x11"));

    // ② 离场旗标轻退场 |=1 六处（VR {6,7,0xa}/LS {5,6,9}）。
    for (lookup, codes) in [
        (
            cases::view_replay_case as fn(u32) -> Option<cases::CaseEntry>,
            vec![0x06u32, 0x07, 0x0a],
        ),
        (
            cases::load_saved_case as fn(u32) -> Option<cases::CaseEntry>,
            vec![0x05u32, 0x06, 0x09],
        ),
    ] {
        for code in codes {
            assert!(
                lookup(code).unwrap().summary.contains("|=1"),
                "light-exit flag on case {code:#x}"
            );
        }
    }

    // ③ SetScreen 消费点四处（Title 事件1/VR case a/LS case 9/SS 退场族）；
    //    VR/LS 退场为 inline（handler=0）+E-0121 延迟切屏机制不在四屏。
    assert_eq!(cases::TITLE_SLOT3_EVENT_EXIT, 1);
    assert_eq!(cases::DISPATCH_TITLE, 0x6f2d_30c0);
    assert_eq!(cases::TITLE_SLOT3_SIZE, 126);
    for (lookup, code) in [
        (
            cases::view_replay_case as fn(u32) -> Option<cases::CaseEntry>,
            0x0au32,
        ),
        (
            cases::load_saved_case as fn(u32) -> Option<cases::CaseEntry>,
            0x09,
        ),
    ] {
        let e = lookup(code).unwrap();
        assert_eq!(e.handler_va, 0, "inline exit");
        assert!(e.summary.contains("6f2e6520"), "SetScreen in summary");
    }
    for va in ["0x6f2d30e0", "0x6f2d1d80"] {
        for (_, _, line) in load_e0126_case_lines(va) {
            assert!(
                !line.contains("+0x250") && !line.contains("+0x180"),
                "delayed-screen fields absent from VR/LS: {line}"
            );
        }
    }
    // Cancel 直切族参数 4（VR case1 handler 即直切体；LS case1 体含被调）。
    assert_eq!(cases::FN_CANCEL_SWITCH_VR, 0x6f2e_4650);
    assert_eq!(cases::FN_CANCEL_SWITCH_LS, 0x6f2e_4290);
    assert_eq!(cases::CANCEL_SWITCH_TARGET_SCREEN, 4);
    assert_eq!(
        cases::view_replay_case(0x01).unwrap().handler_va,
        cases::FN_CANCEL_SWITCH_VR
    );
    let ls_cancel = cases::load_saved_case(0x01).unwrap();
    assert_eq!(ls_cancel.handler_va, 0x6f2c_8cb0);
    assert!(ls_cancel.summary.contains("FUN_6f2e4290(4)"));

    // ④ 孪生对（VR4≡LS3 / VR5≡LS4）。
    assert_eq!(cases::TWIN_POPUP_CONFIRM_VR_LS, (0x6f2c_c180, 0x6f2c_b820));
    assert_eq!(cases::TWIN_POPUP_RESULT_VR_LS, (0x6f2d_3e60, 0x6f2d_3b90));
    assert_eq!(
        cases::view_replay_case(0x04).unwrap().handler_va,
        cases::TWIN_POPUP_CONFIRM_VR_LS.0
    );
    assert_eq!(
        cases::load_saved_case(0x03).unwrap().handler_va,
        cases::TWIN_POPUP_CONFIRM_VR_LS.1
    );
    assert_eq!(
        cases::view_replay_case(0x05).unwrap().handler_va,
        cases::TWIN_POPUP_RESULT_VR_LS.0
    );
    assert_eq!(
        cases::load_saved_case(0x04).unwrap().handler_va,
        cases::TWIN_POPUP_RESULT_VR_LS.1
    );

    // ⑤ 入场 thunk id+1 与音频 tag7/6。
    assert_eq!(cases::SLOT30_ENTRY_ID_VIEW_REPLAY, 9);
    assert_eq!(cases::SLOT30_ENTRY_ID_LOAD_SAVED, 8);
    assert_eq!(cases::FN_ENTRY_THUNK_E0126, 0x6f2e_9660);
    assert!(cases::view_replay_case(0x08)
        .unwrap()
        .summary
        .contains("(2,0,this,10)"));
    assert!(cases::load_saved_case(0x07)
        .unwrap()
        .summary
        .contains("(2,0,this,9)"));
    assert!(cases::view_replay_case(0x09)
        .unwrap()
        .summary
        .contains("tag7"));
    assert!(cases::load_saved_case(0x08)
        .unwrap()
        .summary
        .contains("tag6"));

    // ⑥ CSaveGame 槽75 IdReg 三锚（LS case0 装载失败路）。
    assert_eq!(cases::CSAVEGAME_VTABLE_VA, 0x6f96_5c60);
    assert_eq!(cases::CSAVEGAME_SLOT75_OFFSET, 0x12c);
    assert_eq!(cases::FN_IDREG_REGISTER, 0x6f1c_44f0);
    assert!(cases::load_saved_case(0x00)
        .unwrap()
        .summary
        .contains("vt+0x12c"));

    // ⑦ SS tab/列族与机制常量。
    assert_eq!(cases::FN_SS_TAB_SOUND, 0x6f33_bc20);
    assert_eq!(cases::FN_SS_TAB_SWITCH, 0x6f2e_7ed0);
    assert_eq!(cases::FN_SS_COLUMN_SOUND, 0x6f33_b410);
    assert_eq!(cases::FN_SS_COLUMN_SORT, 0x6f2e_cd30);
    assert_eq!(cases::SS_COLUMN_COUNT_OVERVIEW, 4);
    assert_eq!(cases::SS_COLUMN_COUNT_OTHER, 5);
    assert_eq!(
        cases::SS_COLUMN_HEADER_FORMAT,
        "ScoreScreen%dColumnHeader%d"
    );
    assert_eq!(
        cases::SS_TOURNAMENT_COLUMN_LITERAL,
        "OVERVIEW_COLUMN3_TOURNAMENT"
    );
    assert_eq!(cases::SS_NOTIFY_INTERVAL_F32_BITS, 0x3e19_999a);
    assert_eq!(cases::FN_SS_NOTIFY_TIMER, 0x6f7c_0480);
    assert_eq!(cases::FN_SS_SIXFRAME_TOGGLE, 0x6f2e_9800);
    assert_eq!(cases::SLOT21_SCORE_SCREEN, 0x6f2d_7970);
    assert_eq!(cases::FN_SS_TEARDOWN, 0x6f2e_f090);
    for code in [0x00u32, 0x01, 0x02, 0x03, 0x04] {
        assert_eq!(
            cases::score_screen_case(code).unwrap().handler_va,
            cases::FN_SS_TAB_SOUND,
            "tab case {code:#x} first call = tab sound"
        );
    }
    for code in [0x05u32, 0x0a] {
        assert_eq!(
            cases::score_screen_case(code).unwrap().handler_va,
            cases::FN_SS_COLUMN_SOUND,
            "column case {code:#x} first call = column sound"
        );
    }
    for code in [0x06u32, 0x07, 0x08, 0x09] {
        assert_eq!(
            cases::score_screen_case(code).unwrap().handler_va,
            0,
            "column cases 6..9 inline (同形)"
        );
    }
    assert_eq!(
        cases::score_screen_case(0x0b).unwrap().handler_va,
        cases::FN_SS_NOTIFY_TIMER
    );
    assert!(cases::score_screen_case(0x0c)
        .unwrap()
        .summary
        .contains("FUN_6f2e9800(1)"));
    assert_eq!(
        cases::score_screen_case(0x0e).unwrap().handler_va,
        cases::FN_SS_TEARDOWN
    );
}

#[test]
fn e0126_literal_anchors_in_game_dll() {
    let path = corpus("Game.dll");
    if !std::path::Path::new(&path).exists() {
        panic!("missing corpus Game.dll — 语料缺失=红不跳过");
    }
    let data = std::fs::read(&path).expect("corpus read failed");
    assert_eq!(data.len(), 13_187_048);
    let digest = common::sha256(&data);
    let hexs: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(hexs, GAME_DLL_SHA256, "Game.dll identity");

    let image = PeImage::parse(&data).expect("PE parse");
    // 常量↔needle 同源（编译期关联）；列头格式串为活档实名（摘要模板写法
    // `ScoreScreen{(param!=0)+4}ColumnHeader%d` 为组合形记法）。
    let needles = [
        "ScoreScreenTabButton%d",
        "ScoreScreenTabText%d",
        cases::SS_COLUMN_HEADER_FORMAT,
        cases::SS_TOURNAMENT_COLUMN_LITERAL,
        "Glue/CScoreScreen.cpp",
    ];
    for needle in needles {
        let raw = needle.as_bytes();
        let mut hits = 0;
        for section in image.sections() {
            let Some(blob) = image.read(section.virtual_address, section.raw_size as usize) else {
                continue;
            };
            let mut i = 0;
            while i + raw.len() < blob.len() {
                if &blob[i..i + raw.len()] == raw && blob[i + raw.len()] == 0 {
                    hits += 1;
                }
                i += 1;
            }
        }
        assert!(hits >= 1, "literal {needle:?} present in Game.dll (E-0126)");
    }
}
