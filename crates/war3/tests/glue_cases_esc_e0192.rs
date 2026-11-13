//! E-0192/E-0167 产品锚：对局内选项三 Panel（CEscMenu 族）case 表与状态机
//! 业务名域（glue::cases 第十二面）对摘要活档互证。
//!
//! 证据：E-0167（总装摘要 `evidence/summaries/e0167-escdlg.txt` A2-5 case
//! 机械表 / A2-3 slot55 字段名 ×FDF 互证 / A2 伪码摘录）、E-0192（45 case
//! 调用形状全表+状态 setter FUN_6f3b1ea0 全体；raw `evidence/raw/
//! out-20261112061106-e192a-esc-cases-d5eg.json`）。两份证据均 git 管理，
//! 测试内确定性文本解析（workspace 零第三方 JSON 依赖门——按 harness 同款
//! 口径不引 serde_json，raw 内层伪码经转义归一后做包含断言）。

use std::path::Path;

use war3::glue::cases::{
    esc_main_case, esc_main_state, esc_options_case, esc_options_tab_state, esc_savegame_case,
    CaseEntry, CaseSource, ESC_MAIN_CASES, ESC_MAIN_PANEL_FRAMES, ESC_MAIN_STATES,
    ESC_OPTIONS_CASES, ESC_ROUTE_BY_STATE, ESC_SAVEGAME_CASES,
};

fn summary() -> String {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../evidence/summaries/e0167-escdlg.txt");
    std::fs::read_to_string(&path).expect("读 E-0167 总装摘要（git 管理档）")
}

fn raw_unescaped() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../evidence/raw/out-20261112061106-e192a-esc-cases-d5eg.json");
    let raw = std::fs::read_to_string(&path).expect("读 E-0192 raw（git 管理档）");
    // JSON 转义归一：raw 内 result 的 text 与 normalized_result 存在多层转义
    // （JSON-in-JSON），做不动点迭代还原（伪码内换行/引号），供包含断言。
    let mut cur = raw;
    for _ in 0..4 {
        let next = cur
            .replace("\\r\\n", "\n")
            .replace("\\n", "\n")
            .replace("\\\"", "\"");
        if next == cur {
            break;
        }
        cur = next;
    }
    cur
}

/// A2-5 行 `CEscMenuXxxPanel/FUN_…： 0→FUN_a, 1→FUN_b, …` → (case, VA) 序表。
fn parse_case_lines(text: &str, marker: &str) -> Vec<(u32, u32)> {
    let line = text
        .lines()
        .find(|l| l.trim_start().starts_with(marker))
        .unwrap_or_else(|| panic!("摘要缺 {marker} 行"));
    let body = line.split('：').nth(1).expect("case 行格式");
    body.split(',')
        .filter_map(|seg| {
            let seg = seg.trim();
            if seg.is_empty() {
                return None;
            }
            let (c, v) = seg.split_once("→")?;
            let case = u32::from_str_radix(c.trim(), 16).ok()?;
            let va = u32::from_str_radix(v.trim().trim_start_matches("FUN_"), 16).ok()?;
            Some((case, va))
        })
        .collect()
}

/// A2-3 字段行 `+0x18c  MainPanel  evt=0x0  inFDF=过` → (offset, 名, Option<evt>)。
fn parse_fields(text: &str, header: &str) -> Vec<(u32, String, Option<u32>)> {
    let start = text
        .find(header)
        .unwrap_or_else(|| panic!("摘要缺 {header}"));
    let rest = &text[start + header.len()..];
    let end = rest.find("-- ").unwrap_or(rest.len());
    rest[..end]
        .lines()
        .filter_map(|l| {
            let mut toks = l.trim_start().split_whitespace();
            let off_tok = toks.next()?;
            if !off_tok.starts_with("+0x") {
                return None;
            }
            let off = u32::from_str_radix(off_tok.trim_start_matches("+0x"), 16).ok()?;
            let name = toks.next()?.to_string();
            let evt = toks
                .next()
                .and_then(|t| t.strip_prefix("evt=0x"))
                .and_then(|t| u32::from_str_radix(t, 16).ok());
            Some((off, name, evt))
        })
        .collect()
}

fn table_pairs(t: &[CaseEntry]) -> Vec<(u32, u32)> {
    t.iter().map(|c| (c.code, c.handler_va)).collect()
}

#[test]
fn esc_case_tables_match_a2_5() {
    let s = summary();
    assert_eq!(
        table_pairs(&ESC_MAIN_CASES),
        parse_case_lines(&s, "CEscMenuMainPanel/FUN_6f39fd80"),
        "MainPanel 18 case"
    );
    assert_eq!(
        table_pairs(&ESC_OPTIONS_CASES),
        parse_case_lines(&s, "CEscMenuOptionsPanel/FUN_6f39feb0"),
        "OptionsPanel 11 case"
    );
    assert_eq!(
        table_pairs(&ESC_SAVEGAME_CASES),
        parse_case_lines(&s, "CEscMenuSaveGamePanel/FUN_6f39ffe0"),
        "SaveGamePanel 16 case"
    );
    // 查询函数与表一致。
    for c in &ESC_MAIN_CASES {
        assert_eq!(esc_main_case(c.code).unwrap().handler_va, c.handler_va);
    }
    for c in &ESC_OPTIONS_CASES {
        assert_eq!(esc_options_case(c.code).unwrap().handler_va, c.handler_va);
    }
    for c in &ESC_SAVEGAME_CASES {
        assert_eq!(esc_savegame_case(c.code).unwrap().handler_va, c.handler_va);
    }
}

#[test]
fn esc_main_panel_frames_match_a2_3() {
    let s = summary();
    let fields = parse_fields(&s, "-- CEscMenuMainPanel/FUN_6f3940e0");
    // 五面板帧字段→FDF 实名逐一互证（E-0167 A2-3 inFDF=过）。
    for (off, name) in ESC_MAIN_PANEL_FRAMES {
        let hit = fields
            .iter()
            .find(|(o, _, _)| *o == off)
            .unwrap_or_else(|| panic!("MainPanel 字段表缺 +{off:#x}"));
        assert_eq!(hit.1, name, "+{off:#x} 名");
    }
    // 状态机所显面板字段均在 MainPanel 字段表内且名同源（态名=FDF 实名）。
    for (_, _, _, panel_off, panel_name, _) in ESC_MAIN_STATES {
        if panel_off == 0 {
            assert!(panel_name.is_empty(), "态 0 无面板");
            continue;
        }
        let hit = fields
            .iter()
            .find(|(o, _, _)| *o == panel_off)
            .unwrap_or_else(|| panic!("状态面板字段 +{panel_off:#x} 不在 MainPanel 表"));
        assert_eq!(hit.1, panel_name);
    }
}

#[test]
fn esc_case_fdf_names_match_a2_3() {
    let s = summary();
    let main = parse_fields(&s, "-- CEscMenuMainPanel/FUN_6f3940e0");
    let options = parse_fields(&s, "-- CEscMenuOptionsPanel/FUN_6f394700");
    let save = parse_fields(&s, "-- CEscMenuSaveGamePanel/FUN_6f395480");
    for (fields, table) in [
        (&main, &ESC_MAIN_CASES[..]),
        (&options, &ESC_OPTIONS_CASES[..]),
        (&save, &ESC_SAVEGAME_CASES[..]),
    ] {
        for c in table {
            let CaseSource::Fdf(fdf_names) = &c.source else {
                continue;
            };
            // 复合名（"A/B"）=两按钮共 case（evt 同号，A2-3 原样）。
            for nm in fdf_names.split('/') {
                let hit = fields
                    .iter()
                    .find(|(_, n, _)| n == nm)
                    .unwrap_or_else(|| panic!("{nm} 不在 FDF 字段名集"));
                let evt = hit.2.unwrap_or_else(|| panic!("{nm} 无 evt 列"));
                assert_eq!(evt, c.code, "{nm} evt≠case 号");
            }
        }
    }
}

#[test]
fn options_tab_states_have_fdf_panel_anchors() {
    let s = summary();
    let fields = parse_fields(&s, "-- CEscMenuOptionsPanel/FUN_6f394700");
    // E-0167 A2-3：四 tab 面板帧实名在表（FDF 互证过的业务名域锚）。
    for want in ["GameplayPanel", "VideoPanel", "SoundPanel", "NetworkPanel"] {
        assert!(
            fields.iter().any(|(_, n, _)| n == want),
            "OptionsPanel 缺 {want}"
        );
    }
    // 状态名域：态 2/3/4/5 业务名逐态可查；态 1 保持形状级。
    assert_eq!(esc_options_tab_state(2).unwrap().1, "Gameplay");
    assert_eq!(esc_options_tab_state(3).unwrap().1, "Video");
    assert_eq!(esc_options_tab_state(4).unwrap().1, "Sound");
    assert_eq!(esc_options_tab_state(5).unwrap().1, "Network");
    assert!(esc_options_tab_state(1).unwrap().1.contains("形状级"));
    assert_eq!(esc_options_tab_state(6), None);
}

#[test]
fn main_state_machine_matches_setter_body() {
    let body = raw_unescaped();
    assert!(body.contains("FUN_6f3b1ea0"), "setter 体名在 raw");
    assert!(body.contains("+ 0x168"), "状态域字段");
    // 每态矩形对/面板偏移（setter case 支内字段偏移原样在体）。
    for (state, rx, ry, panel, _, _) in ESC_MAIN_STATES {
        assert!(
            body.contains(&format!("case {state}:")),
            "态 {state} 分支缺失"
        );
        assert!(
            body.contains(&format!("+ 0x{rx:x}")),
            "态 {state} 矩形X +{rx:#x}"
        );
        assert!(
            body.contains(&format!("+ 0x{ry:x}")),
            "态 {state} 矩形Y +{ry:#x}"
        );
        if panel != 0 {
            assert!(
                body.contains(&format!("+ 0x{panel:x}")),
                "态 {state} 面板 +{panel:#x}"
            );
        }
    }
    // 五面板隐藏带 + 态 2/6 的 0x400 弹窗锚（E-0192 setter 全体）。
    for (off, _) in ESC_MAIN_PANEL_FRAMES {
        assert!(body.contains(&format!("+ 0x{off:x}")), "隐藏带 +{off:#x}");
    }
    assert!(body.contains("FUN_6f090b00(0x400)"), "态 2/6 弹窗锚");
    // 值域 {0..7} 与表一致。
    let states: Vec<u32> = ESC_MAIN_STATES.iter().map(|s| s.0).collect();
    assert_eq!(states, vec![0, 1, 2, 3, 4, 5, 6, 7]);
    assert_eq!(esc_main_state(7).unwrap().4, "ConfirmQuitPanel");
    assert_eq!(esc_main_state(9), None);
}

/// 顺序对断言：body 内存在 `case {state}:` 且其后近邻出现 `FUN_{va:x}();`。
fn branch_pair_exists(body: &str, state: u32, va: u32) -> bool {
    let needle = format!("case {state}:");
    let call = format!("FUN_{va:x}();");
    let mut from = 0usize;
    while let Some(i) = body[from..].find(&needle) {
        let abs = from + i;
        let end = (abs + 100).min(body.len());
        if body[abs..end].contains(&call) {
            return true;
        }
        from = abs + 1;
    }
    false
}

#[test]
fn apply_dispatch_families_match_raw() {
    let body = raw_unescaped();
    // c9 读侧派发体（FUN_6f3a5100）与 c0xa 写侧派发体（FUN_6f39f220）
    // 逐支顺序对（raw 多副本转义层下，case→FUN 近邻序不随层变化）。
    assert!(body.contains("FUN_6f3a5100"), "c9 读侧派发体在 raw");
    assert!(body.contains("FUN_6f39f220"), "c0xa 写侧派发体在 raw");
    for (state, va) in ESC_OPTIONS_APPLY_LOAD {
        assert!(
            branch_pair_exists(&body, state, va),
            "读侧支 态{state}→{va:#x}"
        );
    }
    for (state, va) in ESC_OPTIONS_APPLY_WRITE {
        assert!(
            branch_pair_exists(&body, state, va),
            "写侧支 态{state}→{va:#x}"
        );
    }
    // 写侧派发体窗口内无态 5 支（Network 无写侧重应用=四 tab 对合锚）。
    let mut write_window_checked = false;
    let mut from = 0usize;
    while let Some(i) = body[from..].find("FUN_6f39f220(void)") {
        let abs = from + i;
        let end = (abs + 700).min(body.len());
        let window = &body[abs..end];
        if window.contains("case 2:") {
            assert!(!window.contains("case 5:"), "写侧派发体出现态 5 支");
            write_window_checked = true;
        }
        from = abs + 1;
    }
    assert!(write_window_checked, "写侧派发体窗口未定位");
    // 读侧派发体窗口含态 5 支。
    let mut load_window_checked = false;
    let mut from = 0usize;
    while let Some(i) = body[from..].find("FUN_6f3a5100(void)") {
        let abs = from + i;
        let end = (abs + 700).min(body.len());
        let window = &body[abs..end];
        if window.contains("case 5:") {
            load_window_checked = true;
            break;
        }
        from = abs + 1;
    }
    assert!(load_window_checked, "读侧派发体窗口未定位");
}

#[test]
fn esc_route_targets_match_summary_body() {
    let s = summary();
    let start = s
        .find("-- A2 MainPanel 0x40060064 支=FUN_6f3a1d30")
        .expect("摘要含 ESC 分流体段");
    let rest = &s[start..];
    let end = rest.find("-- A2 Confirm").unwrap_or(rest.len());
    let body = &rest[..end];
    assert!(body.contains("0x200"), "ESC 键 0x200");
    assert!(body.contains("0x309"), "ESC 第二键 0x309");
    for (state, target) in ESC_ROUTE_BY_STATE {
        assert!(
            body.contains(&format!("iVar2 == {state}")),
            "分流态 {state}"
        );
        assert!(
            body.contains(&format!("FUN_{target:x}()")),
            "分流支 {target:#x}"
        );
    }
}

use war3::glue::cases::{ESC_OPTIONS_APPLY_LOAD, ESC_OPTIONS_APPLY_WRITE};
