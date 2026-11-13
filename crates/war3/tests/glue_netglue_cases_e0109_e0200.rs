//! E-0109 事实⑥ × e0109-keybodies + E-0200 全谱产品锚：两屏 slot3 case→分发体
//! 逐语义落名（glue::netglue 第十三面）对摘要活档互证。
//!
//! 证据：`evidence/summaries/e0109-netglue-family.txt`（§1/§2 逐槽 VA）、
//! `evidence/summaries/e0109-keybodies.txt`（GS/TGS case 槽体伪码——分发体
//! switch 尾跳 + 逐槽施加包装消费原语）、`evidence/summaries/e0199-tu-struct.txt`
//! （E-0199/E-0200 零桥确定性 RTTI 清单三段）。三份均 git 管理档。

use std::path::Path;

use war3::glue::netglue::{
    find_class, gs_case_slot, tgs_case_slot, GS_CASE_SLOTS, NET_COMMAND_RTTI_NAMES,
    NET_EVENT_RTTI_NAMES, NET_MESSAGE_GAME_CTORS, NET_MESSAGE_RTTI_NAMES, TGS_CASE_SLOTS,
};

fn keybodies() -> String {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../evidence/summaries/e0109-keybodies.txt");
    std::fs::read_to_string(&path).expect("读 e0109-keybodies（git 管理档）")
}

fn tu_struct() -> String {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../evidence/summaries/e0199-tu-struct.txt");
    std::fs::read_to_string(&path).expect("读 e0199-tu-struct（git 管理档）")
}

#[test]
fn gs_tgs_case_slots_match_family_vtables() {
    let gs = find_class("CNetGlueGameSetup").unwrap();
    let tgs = find_class("CNetGlueTeamGameSetup").unwrap();
    for (i, s) in GS_CASE_SLOTS.iter().enumerate() {
        assert_eq!(s.slot_va, gs.slots[6 + i]);
    }
    for (i, s) in TGS_CASE_SLOTS.iter().enumerate() {
        assert_eq!(s.slot_va, tgs.slots[6 + i]);
    }
    assert_eq!(GS_CASE_SLOTS.len(), 10, "GS 10 路");
    assert_eq!(TGS_CASE_SLOTS.len(), 4, "TGS 4 路");
    assert_eq!(gs_case_slot(4).unwrap().slot_va, 0x6f28_4140);
    assert!(gs_case_slot(5).is_none(), "case5..9 无逐 case 记录");
    assert_eq!(tgs_case_slot(3).unwrap().slot_va, 0x6f28_54f0);
}

/// 摘要体段：`--- 0xVA（raw …行）---` 起至下一个 `--- 0x` 止。
fn body_span(text: &str, va: u32) -> String {
    let marker = format!("--- 0x{va:x}（");
    let start = text
        .find(&marker)
        .unwrap_or_else(|| panic!("keybodies 缺体段 0x{va:x}"));
    let rest = &text[start..];
    let end = rest[10..]
        .find("--- 0x")
        .map(|i| i + 10)
        .unwrap_or(rest.len());
    rest[..end].to_string()
}

#[test]
fn gs_apply_wrappers_consume_apply_bodies() {
    let kb = keybodies();
    // GS 末四槽包装体逐个消费对应施加原语（e0109-keybodies 伪码直证）。
    for (wrapper, apply, name) in [
        (0x6f28_5530u32, "FUN_6f286670", "team 施加包装"),
        (0x6f28_5430, "FUN_6f286030", "color 施加包装"),
        (0x6f28_54b0, "FUN_6f286260", "race 施加包装"),
        (0x6f28_5470, "FUN_6f286190", "handicap 施加包装"),
    ] {
        let span = body_span(&kb, wrapper);
        assert!(
            span.contains(&format!("{}(", apply)),
            "{name} 体（0x{wrapper:x}）未消费 {apply}"
        );
    }
    // TGS case3 racePref@TGS 施加包装消费 FUN_6f2863a0；case1 失败支 FUN_6f83fcd0。
    assert!(body_span(&kb, 0x6f28_54f0).contains("FUN_6f2863a0("));
    let tgs1 = body_span(&kb, 0x6f28_52f0);
    assert!(tgs1.contains("FUN_6f280210("));
    assert!(tgs1.contains("FUN_6f83fcd0("), "case1 失败支");
    // GS +0x28 槽（无 case 号记录）=进度批量施加（FUN_6f286ec0 消费）。
    let progress = body_span(&kb, 0x6f28_4300);
    assert!(progress.contains("FUN_6f286ec0("));
    assert!(progress.contains("param_1 + 0x1c"), "计数域 +0x1c");
    assert!(progress.contains("param_1 + 0x20"), "数组域 +0x20");
    // GS case2/TGS case2 会话门 FUN_6f30e890。
    assert!(body_span(&kb, 0x6f28_53a0).contains("FUN_6f30e890("));
    assert!(body_span(&kb, 0x6f28_53d0).contains("FUN_6f30e890("));
    // TGS 分发体 4 路尾跳公式（case k → vt+0x18+4k）。
    let dispatch = body_span(&kb, 0x6f28_4470);
    for off in ["0x18", "0x1c", "0x20", "0x24"] {
        assert!(dispatch.contains(off), "TGS 分发尾跳 +{off}");
    }
}

#[test]
fn e0200_name_tables_match_tu_struct_summary() {
    let s = tu_struct();
    // 摘要三段：`- RTTI CNetMessage*: 9 类: [...]` 等（Python list 直记）。
    let grab = |tag: &str| -> Vec<String> {
        let start = s.find(tag).unwrap_or_else(|| panic!("摘要缺 {tag}"));
        let rest = &s[start..];
        let open = rest.find('[').expect("list 开括");
        let close = rest.find(']').expect("list 闭括");
        rest[open + 1..close]
            .split(',')
            .filter_map(|x| {
                let x = x.trim().trim_matches('\'');
                (!x.is_empty()).then(|| x.to_string())
            })
            .collect()
    };
    let msgs = grab("RTTI CNetMessage*");
    let cmds = grab("RTTI CNetCommand*");
    let evts = grab("RTTI CNetEvent*");
    // TD 名串 `.?AVCNetMessageBase@@` → 类名前缀剥离后与产品表全等。
    let strip = |v: Vec<String>| -> Vec<String> {
        v.iter()
            .map(|n| {
                n.trim_start_matches(".?AV")
                    .trim_end_matches("@@")
                    .to_string()
            })
            .collect()
    };
    assert_eq!(strip(msgs), NET_MESSAGE_RTTI_NAMES, "CNetMessage 9 类");
    assert_eq!(strip(cmds), NET_COMMAND_RTTI_NAMES, "CNetCommand 77 类");
    assert_eq!(strip(evts), NET_EVENT_RTTI_NAMES, "CNetEvent 51 类");
    // Game 侧消息构造对（E-0109 事实⑫第二族）。
    assert_eq!(
        NET_MESSAGE_GAME_CTORS,
        [
            (0x6f30_2020, "CNetMessageGameBase"),
            (0x6f30_2060, "CNetMessageGameChat")
        ]
    );
}
