//! 隐身族测试——自 tests.rs 迁出（体量门禁刀：821 行超 800 硬上限）。
//! 出生永隐/隐身位入哈希/索敌阻断/破隐交互（出手·施法破隐、挥击中止
//! 不破、重隐计时归零）。

use super::*;

/// 影袭者（每队 3 号英雄）出生即永隐，双方镜像对称；其余单位不隐身。
/// 隐身位进哈希：翻转必须可分辨，否则"谁能看见谁"的变化从录像校验里漏掉
#[test]
fn strikers_spawn_invisible_and_hash_covers_the_bit() {
    let w = World::new_single_lane_3v3();
    let inv: Vec<EntityId> = w
        .entities
        .iter()
        .filter(|e| e.invisible)
        .map(|e| e.id)
        .collect();
    assert_eq!(inv, vec![7, 8], "西 7 / 东 8 两位影袭者，别的不隐身");

    let mut b = World::new_single_lane_3v3();
    b.entity_mut(3).unwrap().invisible = true;
    let a = World::new_single_lane_3v3();
    assert_ne!(a.hash(), b.hash(), "隐身位必须进哈希");
}

/// 小兵没有真视：隐身英雄贴脸也不进索敌（对照：同距离下可见英雄立刻被咬）
#[test]
fn creeps_do_not_aggro_invisible_units() {
    let mut w = World::new_single_lane_3v3();
    run(&mut w, FIRST_WAVE + 1); // 快进到首波兵在场
    let full = def(Kind::Hero).max_hp;
    // 西影袭者 7 传送到东小兵身旁 20 单位（远小于索敌 500 / 射程 40）
    let (cx, cy) = w
        .entities
        .iter()
        .find(|e| e.kind == Kind::Melee && e.team == 1)
        .map(|e| (e.x, e.y))
        .unwrap();
    {
        let h = w.entity_mut(7).unwrap();
        h.x = cx + 20.0;
        h.y = cy;
    }
    run(&mut w, 5);
    assert_eq!(w.entity(7).unwrap().hp, full, "隐身贴脸不应挨打");

    // 对照组：同位置关掉隐身，5 tick 内必被咬掉血
    w.entity_mut(7).unwrap().invisible = false;
    run(&mut w, 5);
    assert!(
        w.entity(7).unwrap().hp < full,
        "可见目标在同距离应被索敌攻击"
    );
}

/// 破隐交互（3.8 v1）：出手/施法破隐，重隐计时归零回隐；挥击中止不破隐
#[test]
fn attacking_breaks_invisibility_then_recloaks() {
    let mut w = World::new_single_lane_3v3();
    let striker = w.entities.iter().find(|e| e.invisible).unwrap().id; // 西 7
    let foe = w
        .entities
        .iter()
        .find(|e| e.team == 1 && e.kind == Kind::Hero)
        .unwrap()
        .id;
    // 贴身 + 攻击令：即时近战画像 → 下一拍出手破隐
    let (sx, sy) = (w.entity(striker).unwrap().x, w.entity(striker).unwrap().y);
    let f = w.entity_mut(foe).unwrap();
    f.x = sx + 60.0;
    f.y = sy;
    assert!(w
        .apply(Order::Attack {
            unit: striker,
            target: foe
        })
        .is_ok());
    for _ in 0..3 {
        run(&mut w, 1);
        if !w.entity(striker).unwrap().invisible {
            break;
        }
    }
    let e = w.entity(striker).unwrap();
    assert!(!e.invisible, "出手应破隐");
    assert_eq!(e.recloak, Some(CLOAK_FADE_TICKS));
    assert_eq!(
        CLOAK_FADE_TICKS, 8,
        "数据锚：InvisSpeed=0.4s × 20Hz（底表两档）"
    );
    // 窗口内可见性由 server 侧 fog 测试对拍；这里验计时归零重隐
    for _ in 0..CLOAK_FADE_TICKS {
        run(&mut w, 1);
    }
    assert!(w.entity(striker).unwrap().invisible, "倒计时归零应重隐");
    assert_eq!(w.entity(striker).unwrap().recloak, None);
}

#[test]
fn cancelled_windup_does_not_break_invisibility() {
    let mut w = World::new_single_lane_3v3();
    let striker = w.entities.iter().find(|e| e.invisible).unwrap().id;
    let foe = w
        .entities
        .iter()
        .find(|e| e.team == 1 && e.kind == Kind::Hero)
        .unwrap()
        .id;
    // 目标 windup 中途死亡（出手判定失败 → 取消，不破隐）
    let (sx, sy) = (w.entity(striker).unwrap().x, w.entity(striker).unwrap().y);
    let f = w.entity_mut(foe).unwrap();
    f.x = sx + 60.0;
    f.y = sy;
    f.hp = 1;
    assert!(w
        .apply(Order::Attack {
            unit: striker,
            target: foe
        })
        .is_ok());
    w.entity_mut(foe).unwrap().hp = 0; // windup 前已死 → 判定失败取消
    run(&mut w, 3);
    assert!(
        w.entity(striker).unwrap().invisible,
        "挥击中止不破隐（DotA 同构）"
    );
}

#[test]
fn casting_breaks_invisibility_at_order() {
    let (mut w, a, b) = crate::world::cast::tests::world_pair();
    let _ = (a, b);
    w.entity_mut(a).unwrap().invisible = true; // 手工造隐身施法者
    w.register_spell_profile(0x4142_4344, 1, crate::SpellProfile::default());
    assert!(w.order_cast(a, 0x41424344, 1, None, None));
    let e = w.entity(a).unwrap();
    assert!(!e.invisible, "施法受令即破隐（起手就是交互）");
    assert_eq!(e.recloak, Some(CLOAK_FADE_TICKS));
    for _ in 0..CLOAK_FADE_TICKS + 2 {
        run(&mut w, 1);
    }
    assert!(w.entity(a).unwrap().invisible, "施法后同样重隐");
}
