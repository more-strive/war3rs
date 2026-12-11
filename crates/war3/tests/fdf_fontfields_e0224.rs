//! E-0224② / E-0236 消费验收：TEXT 帧字体属性「定义侧→运行侧」字段写入表
//! （`fdf::fields::text_apply`）。
//!
//! 三向机械核对（零真档依赖）：
//! 1. 表行 ↔ E-0085 事实④ 152 行位掩码 setter 表（`MASK_SETTERS`）——同 VA 行
//!    的掩码位与值槽必须逐值一致（两表独立转录，交叉验证）；
//! 2. 表行 ↔ E-0079 属性 token 名单（`ATTR_TOKEN_NAMES`）——token 与关键字名互证；
//! 3. APPLY 序（E-0224② + **E-0275④ 勘误一补 `&2` 主色支**）覆盖全表 12 行——
//!    FontColor 位在 JustV 之后、高亮色之前（体序掩码段单调递增互证），全表
//!    状态 `Closed`。
//!
//! E-0275 消费刀（2026-11-18）改面：原「缺口恰为 FontColor」未决表达撤销——
//! `&2` 支＝`FUN_6f0aa210` 变值才写 `rt+0x1f4`+脏 0x23c（无域B 位）。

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

/// APPLY 序覆盖全表 12 行；`FontColor` 位＝JustV 之后、高亮色之前（E-0275④）。
#[test]
fn apply_order_covers_full_table_with_font_color() {
    let ordered: Vec<&str> = TEXT_APPLY_ORDER.to_vec();
    assert_eq!(ordered.len(), 12);
    for attr in &ordered {
        assert!(
            TEXT_FONT_FIELDS.iter().any(|r| r.attr == *attr),
            "序表项 {attr} 必须在表内"
        );
    }
    let missing: Vec<&str> = TEXT_FONT_FIELDS
        .iter()
        .map(|r| r.attr)
        .filter(|a| !ordered.contains(a))
        .collect();
    assert_eq!(
        missing,
        Vec::<&str>::new(),
        "APPLY 序无缺口（E-0275④ 补支）"
    );

    // 位序钉值：…JustV → FontColor → Highlight → Disabled → Height（体序掩码段
    // &0x40 → &2 → &4 → &0x100 → &1 单调递增，e0275a 伪码互证）。
    let pos = |name: &str| ordered.iter().position(|a| *a == name).unwrap();
    assert!(pos("FontJustificationV") < pos("FontColor"));
    assert!(pos("FontColor") < pos("FontHighlightColor"));
    assert!(pos("FontHighlightColor") < pos("FontDisabledColor"));
    assert!(pos("FontDisabledColor") < pos("FontHeight"));

    // 补支行闭合一并钉死（撤销原 Pending 表达）。
    let color = text_font_field("FontColor").expect("FontColor 行");
    assert_eq!(color.status, FieldStatus::Closed);
    assert!(color.note.contains("6f0aa210"), "主色 setter 名入注记");
}

/// APPLY 触发门：掩码位/定义侧非零，且序即原版应用序。
#[test]
fn apply_sequence_order_and_gates() {
    // 全位 + 三非零 → 序表全量顺序（E-0275④ 后含 FontColor，12 项）。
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

    // 影色支共门 0x90：影色与 FontShadowOffset 同行触发（E-0224② 单支两写；
    // 属性名归属 E-0339 勘正——该支位移对＝token 0x174，非 FontJustificationOffset）。
    let shadow = TextDefWrite {
        mask: 0x10,
        ..TextDefWrite::default()
    };
    assert_eq!(
        text_apply_sequence(shadow)
            .iter()
            .map(|r| r.attr)
            .collect::<Vec<_>>(),
        ["FontShadowColor", "FontShadowOffset"],
        "0x90 门共支"
    );

    // 原点位移支单独触发（掩码 8＝FontJustificationOffset，E-0339 事实①②）：
    // 序位在 FontFlags 之后、JustH 之前。
    let justoff = TextDefWrite {
        mask: 0x8,
        ..TextDefWrite::default()
    };
    assert_eq!(
        text_apply_sequence(justoff)
            .iter()
            .map(|r| r.attr)
            .collect::<Vec<_>>(),
        ["FontJustificationOffset"],
        "&8 支＝FontJustificationOffset"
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

/// 字段闭合度（E-0275 消费刀后）：全表 12 行 `Closed`，注记/落点齐备。
#[test]
fn field_statuses_all_closed_after_e0275() {
    let pending: Vec<&str> = TEXT_FONT_FIELDS
        .iter()
        .filter(|r| !r.status.is_closed())
        .map(|r| r.attr)
        .collect();
    assert_eq!(
        pending,
        Vec::<&str>::new(),
        "E-0275④⑤⑥ 闭四行后全表无 Pending"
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

/// E-0339 勘正（2026-12-11）：两浮点对属性的 token↔写站↔def 槽↔APPLY 门↔运行侧
/// 落点逐值钉（`FUN_6f081e90` 分派字节＋apply 两支＋两 setter 真字节；旧
/// 「名效倒挂」两行对调系 E-0275 ⑥ 错案）。
#[test]
fn offset_pair_rows_follow_e0339_name_semantics() {
    let just = text_font_field("FontJustificationOffset").expect("FontJustificationOffset 行");
    assert_eq!(
        (just.token, just.setter_va, just.mask_bit),
        (0x172, 0x6f08_2060, 8)
    );
    assert_eq!(just.def_off, &[0x1e0, 0x1e4]);
    assert_eq!(just.gate, ApplyGate::Mask(8));
    assert_eq!(just.rt_off, &[0x208, 0x20c], "整段文本原点位移对");

    let shadow = text_font_field("FontShadowOffset").expect("FontShadowOffset 行");
    assert_eq!(
        (shadow.token, shadow.setter_va, shadow.mask_bit),
        (0x174, 0x6f08_20b0, 0x80)
    );
    assert_eq!(shadow.def_off, &[0x1d8, 0x1dc]);
    assert_eq!(shadow.gate, ApplyGate::Mask(0x90), "与影色共支");
    assert_eq!(shadow.rt_off, &[0x210, 0x214], "阴影拷贝位移对");

    let color = text_font_field("FontShadowColor").expect("FontShadowColor 行");
    assert_eq!(
        (color.token, color.mask_bit, color.gate),
        (0x173, 0x10, ApplyGate::Mask(0x90))
    );
    assert_eq!(color.rt_off, &[0x200]);

    // 运行侧字段常量随归属勘正（font::statecolor）。
    assert_eq!(war3::font::statecolor::RT_JUSTOFF_OFFS, [0x208, 0x20c]);
    assert_eq!(
        war3::font::statecolor::RT_SHADOW_OFFSET_OFFS,
        [0x210, 0x214]
    );
    assert_eq!(war3::font::statecolor::SET_ORIGIN_OFFSET_FN, 0x6f0a_9fe0);
    assert_eq!(war3::font::statecolor::SET_SHADOW_COPY_FN, 0x6f0a_9390);

    // 位掩码 setter 表两行的属性名随 VA（0x6f082060＝token 0x172 写站）。
    for (va, name) in [
        (0x6f08_2060, "FontJustificationOffset"),
        (0x6f08_20b0, "FontShadowOffset"),
    ] {
        let s = MASK_SETTERS
            .iter()
            .find(|s| s.face == "TextFrame" && s.va == va)
            .unwrap_or_else(|| panic!("setter {va:#x}"));
        assert!(s.attr.starts_with(name), "{va:#x} attr={}", s.attr);
    }
}
