use super::*;

#[test]
fn selection_model_is_local_only() {
    let mut sel = SelectionModel::default();
    assert!(sel.is_empty());
    sel.select_only(EntityId::new(3));
    assert!(sel.contains(EntityId::new(3)));
    assert!(sel.add(EntityId::new(5)));
    assert!(!sel.add(EntityId::new(5)));
    assert_eq!(sel.ids(), vec![EntityId::new(3), EntityId::new(5)]);
    assert!(sel.remove(EntityId::new(3)));
    assert!(!sel.remove(EntityId::new(3)));
    sel.select_only(EntityId::new(9));
    assert_eq!(sel.len(), 1);
    sel.clear();
    assert!(sel.is_empty());
}

#[test]
fn unit_vitals_keep_missing_and_non_finite_absent() {
    let states = BTreeMap::new();
    assert_eq!(UnitVitals::from_states(&states), None);
    let partial = BTreeMap::from([(0, 42.0f32)]);
    assert_eq!(
        UnitVitals::from_states(&partial),
        Some(UnitVitals {
            life: Some(42.0),
            ..Default::default()
        })
    );
    let pinned_zero = BTreeMap::from([(0, 0.0f32), (1, 0.0), (2, 0.0), (3, 0.0)]);
    assert_eq!(
        UnitVitals::from_states(&pinned_zero),
        Some(UnitVitals {
            life: Some(0.0),
            max_life: Some(0.0),
            mana: Some(0.0),
            max_mana: Some(0.0),
        })
    );
    let invalid = BTreeMap::from([
        (0, f32::NAN),
        (1, f32::INFINITY),
        (2, 12.0f32),
        (3, f32::NEG_INFINITY),
    ]);
    assert_eq!(
        UnitVitals::from_states(&invalid),
        Some(UnitVitals {
            mana: Some(12.0),
            ..Default::default()
        })
    );
    let all_invalid = BTreeMap::from([(0, f32::NAN), (1, f32::INFINITY)]);
    assert_eq!(UnitVitals::from_states(&all_invalid), None);
}

#[test]
fn model_declarations_cover_four_unsupported_areas() {
    let joined = MODEL_DECLARATIONS.join("\n");
    for k in [
        "选择集",
        "移动/寻路/战斗伤害/AI",
        "非可操作单位",
        "wpm",
        "[+4]==1",
    ] {
        assert!(joined.contains(k), "缺声明：{k}");
    }
}

#[test]
fn battle_summary_face_is_model_layer() {
    let empty = BattleSummary::empty();
    assert_eq!(
        (
            empty.alive,
            empty.dead,
            empty.removed,
            empty.journal_entries,
            empty.pending_events
        ),
        (0, 0, 0, 0, 0)
    );
    let with_pending = empty.with_battle_pending(4);
    assert_eq!(with_pending.pending_events, 4);
    // 声明单一源=entity_store::BATTLE_MODEL_DECLARATIONS（无公式红线在册）。
    let joined = with_pending.declarations.join("\n");
    for k in ["攻击间隔", "死亡判定=E-0247 证据驱动", "Pending"] {
        assert!(joined.contains(k), "缺声明：{k}");
    }
}
