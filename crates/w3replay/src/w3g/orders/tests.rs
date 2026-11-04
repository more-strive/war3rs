//! 语义层测试：五形解析 / ItemID 表（文档 §4.2 锚）/ APM 配对状态机。

use super::*;
use crate::w3g::parse_actions;

/// 造一个五形动作字节串（id + flags + ItemID + 填充）
fn ability(id: u8, flags: u16, item_id: u32, tail: u8) -> Vec<u8> {
    let mut b = vec![id];
    b.extend(flags.to_le_bytes());
    b.extend(item_id.to_le_bytes());
    b.extend(std::iter::repeat_n(
        tail,
        match id {
            0x10 => 8,
            0x11 => 16,
            0x12 => 24,
            0x13 => 32,
            0x14 => 37,
            _ => 0,
        },
    ));
    b
}

#[test]
fn numeric_order_table_matches_doc() {
    let cases = [
        (0x000D_0003u32, OrderKind::RightClick),
        (0x000D_0004, OrderKind::Stop),
        (0x000D_0008, OrderKind::Cancel),
        (0x000D_000C, OrderKind::SetRally),
        (0x000D_000F, OrderKind::Attack),
        (0x000D_0010, OrderKind::AttackGround),
        (0x000D_0012, OrderKind::Move),
        (0x000D_0016, OrderKind::Patrol),
        (0x000D_0019, OrderKind::Hold),
        (0x000D_0021, OrderKind::GiveItem),
        (0x000D_0022, OrderKind::SwapItemSlot(7)),
        (0x000D_0027, OrderKind::SwapItemSlot(2)),
        (0x000D_0028, OrderKind::UseItemSlot(7)),
        (0x000D_002D, OrderKind::UseItemSlot(2)),
        (0x000D_0031, OrderKind::ReturnResources),
        (0x000D_0032, OrderKind::Harvest),
        (0x000D_0099, OrderKind::NumericUnknown(0x000D_0099)),
        // 16 位码长尾（真语料形：0208/022E 在同族、原表 8 位装不下）
        (0x000D_0208, OrderKind::NumericUnknown(0x000D_0208)),
    ];
    for (raw, want) in cases {
        assert_eq!(order_kind(raw), want, "{raw:#010x}");
    }
    // 字符串形 4CC：AHbz 小端 = 7A 62 48 41
    assert_eq!(
        order_kind(u32::from_le_bytes(*b"AHbz")),
        OrderKind::Ability(*b"AHbz")
    );
}

/// 文档 §4.2 城镇大厅右键树例（0x14 形、ItemID 字节 03 00 0D 00 = 0x000D0003、Lordaeron 坐标）
#[test]
fn doc_townhall_rightclick_example_decodes() {
    // 14 00 03000D00 0000D8C4 00005044 ...（Lordaeron Summer 行）
    let mut b = ability(0x14, 0x00, 0x000D_0003, 0);
    // 覆写坐标段（payload 偏移 14/18 = 主目标点）
    let px = 0xC4D8_0000u32; // f32 bits ≈ -4276.0
    let py = 0x4450_0000u32; // f32 bits ≈ 848.0
    b[1 + 2 + 4 + 8..1 + 2 + 4 + 8 + 4].copy_from_slice(&px.to_le_bytes());
    b[1 + 2 + 4 + 8 + 4..1 + 2 + 4 + 8 + 8].copy_from_slice(&py.to_le_bytes());
    let acts = parse_actions(&b).expect("五形应解析");
    let info = order_of(&acts[0]).expect("0x14 应有语义投影");
    assert_eq!(info.kind, OrderKind::RightClick);
    assert_eq!(info.flags, 0);
    let (x, y) = info.point.expect("0x14 带点位");
    assert_eq!(x.to_bits(), px);
    assert_eq!(y.to_bits(), py);
    assert!(info.target.is_some(), "0x14 带对象对");
}

/// 形态梯度：0x10 无点位 → 0x11 点位 → 0x12 对象对 → 0x13 物品对
#[test]
fn form_gradient_fields() {
    let plain_b = ability(0x10, 0x42, 0x000D_0004, 0xFF);
    let plain = parse_actions(&plain_b).unwrap();
    let i0 = order_of(&plain[0]).unwrap();
    assert_eq!((i0.kind, i0.flags), (OrderKind::Stop, 0x42));
    assert!(i0.point.is_none() && i0.target.is_none() && i0.item.is_none());

    let point_b = ability(0x11, 0, 0x000D_000F, 0x11);
    let with_point = parse_actions(&point_b).unwrap();
    let i1 = order_of(&with_point[0]).unwrap();
    assert_eq!(i1.kind, OrderKind::Attack);
    assert!(i1.point.is_some() && i1.target.is_none());

    let target_b = ability(0x12, 0, 0x000D_0019, 0x22);
    let with_target = parse_actions(&target_b).unwrap();
    let i2 = order_of(&with_target[0]).unwrap();
    assert_eq!(i2.kind, OrderKind::Hold);
    assert!(i2.point.is_some() && i2.target.is_some() && i2.item.is_none());

    let item_b = ability(0x13, 0, 0x000D_0021, 0x33);
    let with_item = parse_actions(&item_b).unwrap();
    let i3 = order_of(&with_item[0]).unwrap();
    assert_eq!(i3.kind, OrderKind::GiveItem);
    assert!(i3.item.is_some());
}

/// 非技能形（改选/暂停/作弊）不产语义投影
#[test]
fn non_ability_forms_have_no_order() {
    let acts = parse_actions(&[0x01, 0x16, 0x01, 0x00, 0x00, 0x61]).unwrap();
    for a in &acts {
        assert!(order_of(a).is_none(), "id {:#x} 非指令", a.id);
    }
}

/// APM 口径（文档 §1.1）：五形计、配对规则、UI/作弊不计、0x19 记档不计
#[test]
fn apm_standard_rules() {
    let mk = |id: u8| {
        let len = match id {
            0x16 => 3, // mode + count(0)
            0x19 => 12,
            _ => 0,
        };
        let mut b = vec![id];
        b.extend(std::iter::repeat_n(0, len));
        b
    };
    // deselect→select 配对只计一
    let block = [
        mk(0x16),
        vec![0x16, 0x02, 0x00, 0x00],
        vec![0x16, 0x01, 0x00, 0x00],
    ];
    let raw = block.concat();
    let acts = parse_actions(&raw).unwrap();
    let mut c = ApmCounter::default();
    let v: Vec<bool> = acts.iter().map(|a| c.feed(a)).collect();
    assert_eq!(
        v,
        vec![true, true, false],
        "空选/deselect 计、紧邻 select 不计"
    );
    assert_eq!(c.counted(), 2);

    // 独立 select（非配对）计
    let solo_bytes = [0x16u8, 0x01, 0x00, 0x00];
    let solo = parse_actions(&solo_bytes).unwrap();
    let mut c2 = ApmCounter::default();
    assert!(c2.feed(&solo[0]));

    // 0x19/暂停不计；ESC 计
    let mut mixed = vec![0x19u8];
    mixed.extend(std::iter::repeat_n(0, 12));
    mixed.push(0x01); // 暂停
    mixed.push(0x61); // ESC
    let acts = parse_actions(&mixed).unwrap();
    let mut c3 = ApmCounter::default();
    let v: Vec<bool> = acts.iter().map(|a| c3.feed(a)).collect();
    assert_eq!(
        v,
        vec![false, false, true],
        "0x19 记档不计 / 暂停不计 / ESC 计"
    );
}

/// 配对是块内性质：其他动作打断 deselect→select 链
#[test]
fn pairing_broken_by_other_actions() {
    let raw = [
        vec![0x16u8, 0x02, 0x00, 0x00],
        vec![0x61u8],
        vec![0x16u8, 0x01, 0x00, 0x00],
    ]
    .concat();
    let acts = parse_actions(&raw).unwrap();
    let mut c = ApmCounter::default();
    let v: Vec<bool> = acts.iter().map(|a| c.feed(a)).collect();
    assert_eq!(
        v,
        vec![true, true, true],
        "ESC 打断配对——后续 select 独立计"
    );
}

// ————————————————————— 选区跟踪器（驱动器归因半） —————————————————————

/// 0x16 改选字节串：`1 模式 + 2 计数 + n×8 对象对`
fn select_block(mode: u8, pairs: &[(u32, u32)]) -> Vec<u8> {
    let mut b = vec![mode];
    b.extend((pairs.len() as u16).to_le_bytes());
    for (a, id) in pairs {
        b.extend(a.to_le_bytes());
        b.extend(id.to_le_bytes());
    }
    b
}

fn act(id: u8, payload: &[u8]) -> W3gAction<'_> {
    W3gAction { id, payload }
}

#[test]
fn tracker_deselect_select_pair_replaces_selection() {
    let mut t = SelectionTracker::default();
    let a = (0x1000_0001u32, 0x2000_0001u32);
    let b = (0x1000_0002u32, 0x2000_0002u32);
    // 引擎换选惯用法：deselect 旧 → select 新（同一动作串内紧邻）
    t.feed(&act(0x16, &select_block(0x02, &[a])));
    assert!(t.current().is_empty(), "去选后空选区");
    t.feed(&act(0x16, &select_block(0x01, &[b])));
    assert_eq!(t.primary(), Some(b), "换选后归因新单位");
}

#[test]
fn tracker_add_dedups_and_remove_only_listsed() {
    let mut t = SelectionTracker::default();
    let a = (1, 0x11);
    let b = (2, 0x22);
    t.feed(&act(0x16, &select_block(0x01, &[a, b])));
    assert_eq!(t.current(), &[a, b]);
    t.feed(&act(0x16, &select_block(0x01, &[a]))); // 重复增选不重复
    assert_eq!(t.current().len(), 2);
    t.feed(&act(0x16, &select_block(0x02, &[a]))); // 只去 a
    assert_eq!(t.primary(), Some(b));
}

#[test]
fn tracker_group_assign_then_select_group_roundtrip() {
    let mut t = SelectionTracker::default();
    let members = [(7u32, 0x77u32), (8, 0x88)];
    // 0x17 编组：1 组号 + 2 计数 + 对象对
    let mut grp = vec![3u8];
    grp.extend((members.len() as u16).to_le_bytes());
    for (a, id) in members {
        grp.extend(a.to_le_bytes());
        grp.extend(id.to_le_bytes());
    }
    t.feed(&act(0x17, &grp));
    assert!(t.current().is_empty(), "编组不动选区");
    // 0x18 选组：组号 + 恒 3
    t.feed(&act(0x18, &[3, 0x03]));
    assert_eq!(t.current(), members, "选组回放组内容");
    // 未知组号：清空（保守归因）
    t.feed(&act(0x18, &[9, 0x03]));
    assert!(t.current().is_empty());
}

#[test]
fn tracker_subgroup_focuses_single_unit() {
    let mut t = SelectionTracker::default();
    let a = (1, 0x11);
    let b = (2, 0x22);
    t.feed(&act(0x16, &select_block(0x01, &[a, b])));
    // 0x19 选子组：ItemID(4) + 对象对(8)
    let mut sub = vec![0u8; 4];
    sub.extend(b.0.to_le_bytes());
    sub.extend(b.1.to_le_bytes());
    t.feed(&act(0x19, &sub));
    assert_eq!(t.primary(), Some(b), "子组选择聚焦该单位");
}

#[test]
fn tracker_ignores_non_selection_actions() {
    let mut t = SelectionTracker::default();
    let a = (1, 0x11);
    t.feed(&act(0x16, &select_block(0x01, &[a])));
    // 命令/界面/聊天族全部穿过
    t.feed(&act(0x11, &[0u8; 22]));
    t.feed(&act(0x61, &[]));
    t.feed(&act(0x01, &[]));
    assert_eq!(t.primary(), Some(a));
}
