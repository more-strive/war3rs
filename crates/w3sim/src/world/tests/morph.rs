//! 变身形态域测试（幻象/变身勘察切片③）：Effect 相位换装 → 寿命拍 →
//! 回归快照。数据列语义（UnitID/DataA/HeroDur）的语料锁在 w3objdata
//! 侧（tests/morph_corpus.rs）——本文件锁世界行为。

use crate::entity::{Def, UnitDefinition};
use crate::world::morph::MorphProfile;
use crate::{Arena, Kind, SimEvent, World};

use super::run;

/// 与 combat/tests.rs 的 fighter_def 同骨架——type_id/血魔上限可参数化
pub(super) fn def_of(type_id: i32, max_hp: u32, max_mana: f32) -> UnitDefinition {
    UnitDefinition {
        type_id,
        base: Def {
            max_hp,
            speed: 0.0,
            damage: 100,
            range: 300.0,
            cooldown: 20,
            aggro: 0.0,
            vision: 0.0,
            true_sight: 0.0,
            collision: 0.0,
            class: None,
            crit: None,
        },
        armor: 0.0,
        max_mana,
        initial_mana: 0.0,
        damage_max: 100,
        night_vision: 0.0,
        damage_dice: 0,
        damage_sides: 0,
        attack_type: crate::AttackType::Normal,
        armor_type: crate::ArmorType::Unarmored,
        hp_regen: 0.0,
        mana_regen: 0.0,
    }
}

/// Effect 相位换装 → 寿命递减 → 归零回归快照；血魔按新上限钳位
#[test]
fn morph_swaps_definition_and_reverts_after_duration() {
    let mut w = crate::World::new_single_lane_3v3();
    let hero = w
        .entities
        .iter()
        .find(|e| e.kind == crate::Kind::Hero)
        .unwrap()
        .id;
    w.entity_mut(hero).unwrap().unit_definition = Some(def_of(111, 500, 100.0));
    w.entity_mut(hero).unwrap().hp = 400;
    w.entity_mut(hero).unwrap().mana = 80.0;

    let ab = i32::from_be_bytes(*b"AEme");
    w.register_morph_profile(
        ab,
        1,
        MorphProfile {
            def: def_of(222, 300, 50.0),
            duration: 3,
        },
    );
    // 未注册 spell 画像的技能照走缺席画像（免费/无冷却）——Effect 相位
    // 照发，morph 画像在效果拍换装
    assert!(w.order_cast(hero, ab, 1, None, None));
    run(&mut w, 1);
    let e = w.entity(hero).unwrap();
    assert_eq!(e.unit_definition.unwrap().type_id, 222, "Effect 拍即换装");
    assert_eq!(e.hp, 300, "血钳新上限（400 → 300）");
    assert_eq!(e.mana, 50.0, "魔钳新上限（80 → 50）");
    assert_eq!(e.morph.unwrap().remaining, 3);

    // 寿命拍：3 tick 后回归
    run(&mut w, 3);
    let e = w.entity(hero).unwrap();
    assert!(e.morph.is_none(), "寿命尽");
    assert_eq!(e.unit_definition.unwrap().type_id, 111, "回归施法前快照");
    assert_eq!(e.hp, 300, "回归不回血（钳位口径）");
    assert_eq!(e.mana, 50.0, "回归不回魔");
}

/// 链式变身：第二次施法把快照更新为「当时的形态」（B），回归取最近
/// 快照而非最初形（DataA 列不消费——勘察记档的 v1 语义）
#[test]
fn chained_morph_reverts_to_latest_snapshot() {
    let mut w = crate::World::new_single_lane_3v3();
    let hero = w
        .entities
        .iter()
        .find(|e| e.kind == crate::Kind::Hero)
        .unwrap()
        .id;
    w.entity_mut(hero).unwrap().unit_definition = Some(def_of(111, 500, 100.0));
    let a1 = i32::from_be_bytes(*b"AEme");
    let a2 = i32::from_be_bytes(*b"A0JU");
    w.register_morph_profile(
        a1,
        1,
        MorphProfile {
            def: def_of(222, 300, 50.0),
            duration: 10,
        },
    );
    w.register_morph_profile(
        a2,
        1,
        MorphProfile {
            def: def_of(333, 400, 60.0),
            duration: 2,
        },
    );
    assert!(w.order_cast(hero, a1, 1, None, None));
    run(&mut w, 1);
    assert!(w.order_cast(hero, a2, 1, None, None));
    run(&mut w, 1);
    assert_eq!(
        w.entity(hero).unwrap().unit_definition.unwrap().type_id,
        333
    );
    // 第二次寿命 2 拍尽 → 回归快照 = B 形（非最初 111）
    run(&mut w, 2);
    let e = w.entity(hero).unwrap();
    assert!(e.morph.is_none());
    assert_eq!(
        e.unit_definition.unwrap().type_id,
        222,
        "回归最近快照（链式）"
    );
}

/// 换装可观测：哈希在「同血同位」下仍可分（定义哈希 + 寿命桶）
#[test]
fn morph_state_changes_hash() {
    let mut w1 = crate::World::new_single_lane_3v3();
    let mut w2 = crate::World::new_single_lane_3v3();
    let setup = |w: &mut crate::World| -> crate::EntityId {
        let hero = w
            .entities
            .iter()
            .find(|e| e.kind == crate::Kind::Hero)
            .unwrap()
            .id;
        w.entity_mut(hero).unwrap().unit_definition = Some(def_of(111, 500, 100.0));
        w.entity_mut(hero).unwrap().hp = 300;
        hero
    };
    let h1 = setup(&mut w1);
    let h2 = setup(&mut w2);
    let ab = i32::from_be_bytes(*b"AEme");
    w2.register_morph_profile(
        ab,
        1,
        MorphProfile {
            def: def_of(222, 300, 50.0),
            duration: 5,
        },
    );
    assert!(w2.order_cast(h2, ab, 1, None, None));
    run(&mut w2, 1);
    // w1 的英雄静置一拍对齐 tick
    run(&mut w1, 1);
    // 两个世界 hp 同为 300（w2 钳位后）——差异只剩形态
    assert_eq!(w1.entity(h1).unwrap().hp, w2.entity(h2).unwrap().hp);
    assert_ne!(w1.hash(), w2.hash(), "换装必须哈希可分");
}

// ———— 幻象复制核（幻象刀，勘察 5e6e74d 切片①） ————————————

/// 复制对拍：新 id、全字段镜像（位置/HP/队伍/归属/定义）、幻象标记
/// + 寿命/吸收率落位；源施法态/冷却不继承
#[test]
fn create_illusion_clones_source_fields() {
    let mut w = World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64]));
    let src = w.spawn(Kind::Hero, 0, Some(0), (128.0, 128.0));
    // 源造状态：半血 + 移动目标
    w.entities.iter_mut().find(|e| e.id == src).unwrap().hp = 300;
    w.entities.iter_mut().find(|e| e.id == src).unwrap().goal = Some((200.0, 200.0));

    let id = w.create_illusion(src, 40, 0.5).expect("源在场");
    assert_ne!(id, src, "新 id");
    let (e, s) = (w.entity(id).unwrap(), w.entity(src).unwrap());
    assert!(e.illusion && !s.illusion);
    assert_eq!(e.illus_life, Some(40));
    assert!((e.illus_dmg_mult - 0.5).abs() < f32::EPSILON);
    assert_eq!((e.x, e.y), (s.x, s.y), "位置同源");
    assert_eq!(e.hp, 300, "继承源当前 HP（非满血）");
    assert_eq!(e.team, s.team);
    assert_eq!(e.owner, s.owner);
    assert_eq!(e.goal, None, "施法/移动指令态不复制");
    assert!(w.is_illusion(id) && !w.is_illusion(src));
    assert!(w.create_illusion(999, 1, 0.0).is_none(), "源不在场 None");
}

/// 寿命消散：timers 拍递减，归零 despawn（死亡事件抑制——不发 Died）
#[test]
fn illusion_expires_after_lifetime() {
    let mut w = World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64]));
    let src = w.spawn(Kind::Hero, 0, Some(0), (128.0, 128.0));
    let id = w.create_illusion(src, 3, 0.0).expect("在场");
    let _ = run(&mut w, 2);
    assert!(w.entity(id).is_some(), "寿命未到在场");
    assert!(w.is_illusion(id));
    let ev = run(&mut w, 1);
    assert!(w.entity(id).is_none(), "归零消散");
    assert!(
        !ev.iter()
            .any(|e| matches!(e, SimEvent::Died { unit, .. } if *unit == id)),
        "消散不发死亡事件（假设档记档）"
    );
}

/// 哈希可分：幻象位/寿命/吸收率翻转改哈希（可观测状态入哈希）
#[test]
fn illusion_state_changes_hash() {
    let mut w = World::empty(Arena::from_cells(64, 64, vec![1; 64 * 64]));
    let src = w.spawn(Kind::Hero, 0, Some(0), (128.0, 128.0));
    let h0 = w.hash();
    let id = w.create_illusion(src, 40, 0.5).expect("在场");
    let h1 = w.hash();
    assert_ne!(h0, h1, "幻象出现改哈希");
    run(&mut w, 1);
    let h2 = w.hash();
    assert_ne!(h1, h2, "寿命递减改哈希");
    let _ = id;
}
