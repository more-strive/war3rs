//! E-0224② / E-0236 消费验收：TEXT 帧字体属性「定义侧→运行侧」字段写入表
//! （`fdf::fields::text_apply`）。
//!
//! 三向机械核对（零真档依赖）：
//! 1. 表行 ↔ E-0085 事实④ 152 行位掩码 setter 表（`MASK_SETTERS`）——同 VA 行
//!    的掩码位与值槽必须逐值一致（两表独立转录，交叉验证）；
//! 2. 表行 ↔ E-0079 属性 token 名单（`ATTR_TOKEN_NAMES`）——token 与关键字名互证；
//! 3. APPLY 序（E-0224②）覆盖全表**恰缺 `FontColor`**——缺口即「rt+0x1f4 的
//!    APPLY 专条未见」的未决项表达，该行状态必须为 `Pending`。

use war3::fdf::fields::masks::MASK_SETTERS;
use war3::fdf::fields::text_apply::{
    text_apply_sequence, text_font_field, ApplyGate, FieldStatus, TextDefWrite, TEXT_APPLY_FN,
    TEXT_APPLY_ORDER, TEXT_DEF_MASK_OFF, TEXT_FONT_FIELDS,
};
use war3::framedef::attr_token_name;

/// 表行 ↔ 位掩码 setter 表：同 VA 行逐值一致（掩码位 + 值槽）。
#[test]
fn rows_cross_check_mask_setter_table() {
    // 非掩码 setter 体（handler 内直写，152 行表无对应行）——显式登记。
    let handler_only = ["FontCharSpacing", "FontFlags"];
    for row in TEXT_FONT_FIELDS {
        let setter = MASK_SETTERS
            .iter()
            .find(|s| s.face == "TextFrame" && s.va == row.setter_va);
        match setter {
            Some(s) => {
                assert_eq!(s.bit, row.mask_bit, "{} 掩码位应与 152 行表一致", row.attr);
                assert_eq!(
                    s.value_offs, row.def_off,
                    "{} 定义侧值槽应与 152 行表一致",
                    row.attr
                );
            }
            None => {
                assert!(
                    handler_only.contains(&row.attr),
                    "{}（VA {:#x}）在两张表里都必须有出处",
                    row.attr,
                    row.setter_va
                );
                assert_eq!(row.mask_bit, 0, "{} 无掩码位", row.attr);
            }
        }
    }
    assert_eq!(handler_only.len(), 2);
}

/// 表行 ↔ 属性 token 名单（E-0079 154 名）互证。
#[test]
fn rows_cross_check_attr_token_names() {
    for row in TEXT_FONT_FIELDS {
        assert_eq!(
            attr_token_name(row.token),
            Some(row.attr),
            "{} token {:#x} 名不符",
            row.attr,
            row.token
        );
    }
    // 抽样钉住词法域（E-0079 名单域）。
    assert_eq!(
        text_font_field("FontHeight").expect("FontHeight").token,
        0x16d
    );
    assert_eq!(text_font_field("Text").expect("Text").token, 0x1d8);
    assert_eq!(TEXT_DEF_MASK_OFF, 0x190);
    assert_eq!(TEXT_APPLY_FN, 0x6f09_2fd0);
}

/// APPLY 序覆盖全表，缺口恰为 `FontColor`（未决表达）。
#[test]
fn apply_order_misses_exactly_font_color() {
    let ordered: Vec<&str> = TEXT_APPLY_ORDER.to_vec();
    for attr in &ordered {
        assert!(
            TEXT_FONT_FIELDS.iter().any(|r| r.attr == *attr),
            "序表项 {attr} 必须在表内"
        );
    }
    let mut missing: Vec<&str> = TEXT_FONT_FIELDS
        .iter()
        .map(|r| r.attr)
        .filter(|a| !ordered.contains(a))
        .collect();
    missing.sort_unstable();
    assert_eq!(missing, ["FontColor"], "APPLY 专条缺失行唯一");

    // 缺口行的状态必须是 Pending（不许悄悄当成已闭合）。
    let color = text_font_field("FontColor").expect("FontColor 行");
    match color.status {
        FieldStatus::Pending(reason) => assert!(reason.contains("0x1f4")),
        other => panic!("FontColor 应为 Pending，实得 {other:?}"),
    }
}

/// APPLY 触发门：掩码位/定义侧非零，且序即原版应用序。
#[test]
fn apply_sequence_order_and_gates() {
    // 全位 + 三非零 → 序表全量顺序（FontColor 不在内）。
    let all = TextDefWrite {
        mask: 0x1 | 0x2 | 0x4 | 0x8 | 0x10 | 0x20 | 0x40 | 0x80 | 0x100,
        text_set: true,
        flags_set: true,
        char_spacing_set: true,
    };
    let seq: Vec<&str> = text_apply_sequence(all).iter().map(|r| r.attr).collect();
    assert_eq!(seq, TEXT_APPLY_ORDER.to_vec());

    // 空写入 → 无应用项。
    assert!(text_apply_sequence(TextDefWrite::default()).is_empty());

    // 单字号位。
    let size_only = TextDefWrite {
        mask: 1,
        ..TextDefWrite::default()
    };
    assert_eq!(
        text_apply_sequence(size_only)
            .iter()
            .map(|r| r.attr)
            .collect::<Vec<_>>(),
        ["FontHeight"]
    );

    // 影色支共门 0x90：影色与 JustOffset 同行触发（E-0224② 单支两写）。
    let shadow = TextDefWrite {
        mask: 0x10,
        ..TextDefWrite::default()
    };
    assert_eq!(
        text_apply_sequence(shadow)
            .iter()
            .map(|r| r.attr)
            .collect::<Vec<_>>(),
        ["FontShadowColor", "FontJustificationOffset"],
        "0x90 门共支"
    );

    // 非掩码三行：各自非零门。
    let text_only = TextDefWrite {
        text_set: true,
        ..TextDefWrite::default()
    };
    assert_eq!(
        text_apply_sequence(text_only)
            .iter()
            .map(|r| r.attr)
            .collect::<Vec<_>>(),
        ["Text"]
    );
    let spacing_only = TextDefWrite {
        char_spacing_set: true,
        ..TextDefWrite::default()
    };
    assert_eq!(
        text_apply_sequence(spacing_only)
            .iter()
            .map(|r| r.attr)
            .collect::<Vec<_>>(),
        ["FontCharSpacing"]
    );
}

/// 门编码：掩码 / 定义侧非零两态（无第三态——未证门不得发明）。
#[test]
fn gate_encoding_is_two_state() {
    for row in TEXT_FONT_FIELDS {
        match row.gate {
            ApplyGate::Mask(bit) => {
                assert_ne!(bit, 0);
                assert!(
                    row.mask_bit == 0 || row.mask_bit & bit == row.mask_bit,
                    "{} APPLY 门须覆盖自身掩码位",
                    row.attr
                );
            }
            ApplyGate::DefNonZero(off) => {
                assert_eq!(row.mask_bit, 0, "{} 非掩码行", row.attr);
                assert!(
                    matches!(off, 0x1e8 | 0x1ec | 0x1f0),
                    "{} 非零门偏移 {off:#x} 须为三属性之一",
                    row.attr
                );
            }
        }
    }
}

/// 未闭合字段保留 Pending；闭合字段与注记齐备。
#[test]
fn field_statuses_keep_unclosed_as_pending() {
    let mut pending: Vec<&str> = TEXT_FONT_FIELDS
        .iter()
        .filter(|r| !r.status.is_closed())
        .map(|r| r.attr)
        .collect();
    pending.sort_unstable();
    assert_eq!(
        pending,
        [
            "FontColor",
            "FontDisabledColor",
            "FontHighlightColor",
            "FontJustificationOffset"
        ],
        "运行态门/APPLY 落点未核的行必须留 Pending"
    );
    for row in TEXT_FONT_FIELDS {
        assert!(!row.note.is_empty(), "{} 缺注记", row.attr);
        assert!(!row.rt_off.is_empty(), "{} 缺运行侧落点", row.attr);
        assert!(!row.def_off.is_empty(), "{} 缺定义侧值槽", row.attr);
        let mut sorted = row.def_off.to_vec();
        sorted.sort_unstable();
        assert_eq!(sorted, row.def_off, "{} 值槽须升序", row.attr);
        assert!(
            !matches!(row.status, FieldStatus::Unsupported(_)),
            "{} 本表无 Unsupported 行（FrameFont 不在表内）",
            row.attr
        );
    }
    // FrameFont 属 FRAME 型、走 SetFont 链而非 APPLY——不得混入本表。
    assert!(text_font_field("FrameFont").is_none());
}
