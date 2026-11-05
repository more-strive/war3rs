//! attack-move 生命周期（交战→恢复行军）、索敌圈边界、姿态位哈希。

use crate::arena::Arena;
use crate::entity::{Def, UnitDefinition};
use crate::{ArmorType, AttackType, EntityId, Order, SimEvent, World};

fn world() -> World {
    World::empty(Arena::from_cells(16, 16, vec![1u8; 16 * 16]))
}

/// 索敌 250 / 射程 40 / 伤 50 / BAT 5 / 速 10 的行军者（无骰·Normal×Unarmored×0 甲
/// → 伤害恒 50，断言可精确）
fn marcher_def() -> UnitDefinition {
    UnitDefinition {
        type_id: 0,
        base: Def {
            max_hp: 1000,
            speed: 10.0,
            damage: 50,
            range: 40.0,
            cooldown: 5,
            aggro: 250.0,
            vision: 0.0,
            true_sight: 0.0,
            collision: 0.0, // 零碰撞：与 3.7 前行为逐位一致
            class: None,
            crit: None,
        },
        armor: 0.0,
        max_mana: 0.0,
        initial_mana: 0.0,
        damage_max: 50,
        night_vision: 0.0,
        damage_dice: 0,
        damage_sides: 0,
        attack_type: AttackType::Normal,
        armor_type: ArmorType::Unarmored,
        hp_regen: 0.0,
        mana_regen: 0.0,
    }
}

/// 不还手不采集的靶子
fn victim(world: &mut World, (x, y): (f32, f32), hp: u32) -> EntityId {
    let mut d = marcher_def();
    d.base.max_hp = hp;
    d.base.damage = 0;
    d.base.aggro = 0.0;
    world.spawn_defined_script(5, x, y, d)
}

/// 桥的 attack-move 组合：apply(Move) 成功后开姿态（顺序 = 标志存活）
fn attack_move(world: &mut World, id: EntityId, (x, y): (f32, f32)) {
    assert!(world.apply(Order::Move { unit: id, x, y }).is_ok());
    assert!(world.set_auto_acquire(id, true));
}

/// 全生命周期：行军 → 途经入圈 → 原地交战（不得穿行）→ 击杀 → 恢复行军到达
#[test]
fn attack_move_engages_then_resumes_march() {
    let mut w = world();
    let m = w.spawn_defined_script(0, 100.0, 256.0, marcher_def());
    let e = victim(&mut w, (250.0, 256.0), 100);
    attack_move(&mut w, m, (400.0, 256.0));

    let mut damages = 0u32;
    let mut died = false;
    let mut x_at_kill = None;
    for _ in 1..=80 {
        for ev in w.step() {
            match ev {
                SimEvent::Damage {
                    source,
                    target,
                    amount,
                } => {
                    assert_eq!((source, target, amount), (m, e, 50), "无骰 50 恒定");
                    damages += 1;
                }
                SimEvent::Died { unit, .. } => {
                    assert_eq!(unit, e);
                    died = true;
                    x_at_kill = Some(w.entity(m).unwrap().x);
                }
            }
        }
    }
    assert_eq!(damages, 2, "50×2 恰好击杀");
    assert!(died);
    let xk = x_at_kill.expect("击杀发生");
    assert!(
        (200.0..=250.0).contains(&xk),
        "交战发生在敌位附近（实测 x={xk}），AttackAt 不得穿行向 goal"
    );
    let m_ref = w.entity(m).unwrap();
    assert!(
        (m_ref.x - 400.0).abs() <= 10.0 && m_ref.goal.is_none(),
        "敌灭后恢复行军并到达 goal（实测 x={}）",
        m_ref.x
    );
}

/// 索敌圈外（垂直距离 300 > aggro 250）：全程不交战，直达 goal
#[test]
fn attack_move_ignores_enemies_beyond_aggro() {
    let mut w = world();
    let m = w.spawn_defined_script(0, 100.0, 256.0, marcher_def());
    let far = victim(&mut w, (250.0, 556.0), 100); // 距行进线全程 ≥300
    attack_move(&mut w, m, (400.0, 256.0));
    for _ in 0..60 {
        assert!(w.step().is_empty(), "圈外敌不得触发交战");
    }
    assert_eq!(w.entity(far).unwrap().hp, 100);
    let m_ref = w.entity(m).unwrap();
    assert!(
        (m_ref.x - 400.0).abs() <= 10.0 && m_ref.goal.is_none(),
        "直达 goal"
    );
}

/// 姿态位进哈希：仅 auto_acquire 不同的两个世界哈希不同；显式指令清位后复原
#[test]
fn auto_acquire_bit_enters_hash() {
    let mut w = world();
    let m = w.spawn_defined_script(0, 100.0, 256.0, marcher_def());
    w.apply(Order::Move {
        unit: m,
        x: 400.0,
        y: 256.0,
    })
    .unwrap();
    let base = w.hash();
    assert!(w.set_auto_acquire(m, true));
    assert_ne!(w.hash(), base, "attack-move 姿态必须进哈希");
    w.apply(Order::Stop { unit: m }).unwrap(); // 显式指令清姿态
    assert!(!w.entity(m).unwrap().auto_acquire);
    // Stop 清了 goal：与 base（有 goal）不同是预期——只断言位被清
}
