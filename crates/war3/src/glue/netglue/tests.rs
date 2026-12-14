use super::*;

#[test]
fn slot_table_invariants() {
    // 9B 字段表偏移 0..=8 全覆盖且唯一。
    let mut offs: Vec<u8> = SLOT_GS_LIVE_FIELDS.iter().map(|(o, _, _)| *o).collect();
    offs.sort_unstable();
    assert_eq!(offs, (0u8..=8).collect::<Vec<_>>());
    assert_eq!(SLOT_GS_LIVE_STRIDE, 9);
    // 默认记录与字段语义对合（+1=0xff 进度未开始/+4=0xc team 无主/
    // +5=0xc color 空/+6=0x20 随机/+7=0x01/+8=100 满 handicap）。
    assert_eq!(SLOT_GS_LIVE_DEFAULT[1], 0xff);
    assert_eq!(SLOT_GS_LIVE_DEFAULT[4], 0x0c);
    assert_eq!(SLOT_GS_LIVE_DEFAULT[5], 0x0c);
    assert_eq!(SLOT_GS_LIVE_DEFAULT[6], 0x20);
    assert_eq!(SLOT_GS_LIVE_DEFAULT[7], 0x01);
    assert_eq!(SLOT_GS_LIVE_DEFAULT[8], 100);
}

#[test]
fn class_table_invariants() {
    // 槽数=slots 长度；GS/TGS 恒等式（基座 6+case 槽）；基座四件套在位。
    for c in TOP_CLASSES.iter().chain(EVENT_CLASSES.iter()) {
        assert_eq!(c.slot_count as usize, c.slots.len(), "{} 槽数", c.name);
    }
    let gs = find_class("CNetGlueGameSetup").unwrap();
    assert_eq!(gs.slots.len(), 16);
    assert_eq!(gs.slots.len() - 6, 10, "GS = 基座 6 + case 槽 10");
    let tgs = find_class("CNetGlueTeamGameSetup").unwrap();
    assert_eq!(tgs.slots.len() - 6, 4, "TGS = 基座 6 + case 槽 4");
    // 基座槽 0/2/4/5（两屏同值）。
    for c in [gs, tgs] {
        assert_eq!(c.slots[0], SLOT0_SCALAR_DELETE);
        assert_eq!(c.slots[2], SLOT2_OBSERVER_REG);
        assert_eq!(c.slots[4], SLOT4_DISPATCH_RELAY);
        assert_eq!(c.slots[5], SLOT5_FIRE_GUARD);
    }
}

#[test]
fn case_semantics_are_vtable_members() {
    // case 体语义 VA 全部落 GS/TGS vtable 槽集（记录歧义规避面：按 VA 键）。
    let gs = find_class("CNetGlueGameSetup").unwrap();
    let tgs = find_class("CNetGlueTeamGameSetup").unwrap();
    for (va, _) in CASE_HANDLER_SEMANTICS {
        assert!(
            gs.slots.contains(&va) || tgs.slots.contains(&va),
            "case 体 {va:#x} 不在两屏 vtable 槽集"
        );
    }
}

#[test]
fn event_codes_complete() {
    assert_eq!(EVENT_CODES.len(), 14);
    // 码 0..13 连续且唯一。
    let codes: Vec<u32> = EVENT_CODES.iter().map(|(c, _)| *c).collect();
    assert_eq!(codes, (0u32..=13).collect::<Vec<_>>());
    assert_eq!(event_code_name(5), Some("DistFileComplete"));
    assert_eq!(event_code_name(11), Some("Color(0xb)"));
    assert_eq!(event_code_name(14), None);
}

#[test]
fn message_layout_anchors() {
    assert_eq!(NET_MSG_ID_CHAT, 0xb0010);
    assert_eq!(NET_MSG_FIELD_10, 2);
    assert_eq!(NET_MSG_SENDER_LOCAL, -1);
    let offs: Vec<u32> = NET_MSG_LAYOUT.iter().map(|(o, _)| *o).collect();
    assert_eq!(offs, vec![0, 4, 8, 0xc, 0x10, 0x14, 0x15, 0x18]);
}

#[test]
fn singleton_anchors() {
    assert_eq!(GS_OBJECT_SIZE, 0xb4);
    assert_eq!(TGS_OBJECT_SIZE, 0x58);
    assert_eq!(GLUEDATA_OBJECT_SIZE, 0x3cc);
    assert_eq!(GLUEDATA_HANGING_SIZE, 0x4b8);
    assert_eq!(DATACORE_OBJECT_SIZE, 0x44c);
    // 数据核构造体（CSaveGame 家族定案锚）。
    assert_eq!(DATACORE_CTOR, 0x6f1b_b0f0);
}

#[test]
fn case_slot_tables_are_vtable_members() {
    // GS 10 槽行恰对 vtable 槽 6..15（+0x18..+0x3c）；TGS 4 行恰对槽 6..9。
    let gs = find_class("CNetGlueGameSetup").unwrap();
    for (i, s) in GS_CASE_SLOTS.iter().enumerate() {
        assert_eq!(s.slot_va, gs.slots[6 + i], "GS 槽 {} 行", 6 + i);
    }
    let tgs = find_class("CNetGlueTeamGameSetup").unwrap();
    for (i, s) in TGS_CASE_SLOTS.iter().enumerate() {
        assert_eq!(s.slot_va, tgs.slots[6 + i], "TGS 槽 {} 行", 6 + i);
    }
    // case 号域：GS 显式 0..4（+0x28 槽无 case 号记录）；TGS 0..3 全录。
    for c in 0u32..=4 {
        assert_eq!(gs_case_slot(c).unwrap().case_id, Some(c));
    }
    assert_eq!(
        gs_case_slot(5),
        None,
        "case5..9 无逐 case 记录（E-0109 未决④）"
    );
    for c in 0u32..=3 {
        assert_eq!(tgs_case_slot(c).unwrap().case_id, Some(c));
    }
}

#[test]
fn e0200_spectrum_table_counts() {
    assert_eq!(NET_MESSAGE_RTTI_NAMES.len(), 9);
    assert_eq!(NET_COMMAND_RTTI_NAMES.len(), 77);
    assert_eq!(NET_EVENT_RTTI_NAMES.len(), 51);
    // Glue 六类已在 TOP_CLASSES（E-0109 面），Game 侧三类在名表（对合）。
    for glue in [
        "CNetMessageGlueBase",
        "CNetMessageGlueChat",
        "CNetMessageGluePlayerSelectColor",
        "CNetMessageGluePlayerSelectHandicap",
        "CNetMessageGluePlayerSelectRacePref",
        "CNetMessageGluePlayerSelectTeam",
    ] {
        assert!(NET_MESSAGE_RTTI_NAMES.contains(&glue));
        assert!(
            TOP_CLASSES.iter().any(|c| c.name == glue),
            "{glue} 应在顶层类表"
        );
    }
    // 分组机械计数自洽（族计数和≤全谱；余=单名族）。
    let total: usize = net_command_family_counts().iter().map(|(_, n)| n).sum();
    assert!(total < NET_COMMAND_RTTI_NAMES.len());
}
