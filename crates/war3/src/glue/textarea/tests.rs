//! CTextArea 多行文本区单测（2026-12-11 第三轮拆分班自根文件外移；`use super::*` 语义不变）。

use super::*;

#[test]
fn ctor_terminal_state_matches_summary_e() {
    let s = TextAreaState::new();
    assert_eq!(s.line_height.to_bits(), 0x3c75_c28f);
    assert_eq!(s.line_gap.to_bits(), 0.0f32.to_bits());
    assert_eq!(s.inset.to_bits(), 0x3c23_d70a);
    assert_eq!(s.max_lines, 0);
    assert_eq!(s.scroll_tail_gate, 1);
    assert_eq!(s.line_count(), 0);
    assert_eq!(s.ring_write_pos(), 0);
    assert!(!s.dirty && !s.pending_parse && !s.pending_scroll_tail);
    assert_eq!(s.cache_text(), None);
    assert_eq!(s.font, TextAreaFont::Unset);
}

#[test]
fn apply24_bit_table_joins_mask_setters_by_bit_and_def_off() {
    // 单源对合：位门/定义槽与 fdf::fields::masks 的 TextArea setter 面一致
    // （该表 attr 标签的 LineHeight/Inset 名位对调＝勘误候选，本测不对标签）。
    let setters: Vec<(u32, u32)> = crate::fdf::fields::masks::mask_setters_of("TextArea")
        .map(|s| (s.bit, s.value_offs[0]))
        .collect();
    let mut mine: Vec<(u32, u32)> = APPLY24_FIELDS
        .iter()
        .map(|f| (f.bit as u32, f.def_off))
        .collect();
    mine.sort_unstable();
    let mut theirs = setters;
    theirs.sort_unstable();
    assert_eq!(mine, theirs);
    assert_eq!(def_mask_of_sample(), 0x0f);
}

fn def_mask_of_sample() -> u8 {
    TextAreaDef {
        scrollbar_name: None,
        scrollbar_subframe: None,
        line_height: Some(0.01),
        line_gap: Some(0.0015),
        inset: Some(0.0),
        max_lines: Some(128),
    }
    .mask()
}
