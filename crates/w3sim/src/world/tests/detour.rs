//! 寻路绕行族：墙障碍 detour 路径 + 双跑确定性——自 `tests.rs` 迁出
//! （体量门禁刀；Rng 导入随之迁移——壳面唯一消费者在此）。

use super::*;

use crate::rng::Rng;

/// 绕障寻路 e2e：竖墙封死中线、缺口在北端——显式 goal 必须绕行而非撞墙止步
#[test]
fn hero_detours_around_wall() {
    let (w, h) = (64usize, 64usize);
    let mut cells = vec![1u8; w * h];
    // 竖墙 x=32 全高，只留 y 0..4 的北端缺口
    for y in 4..h {
        cells[y * w + 32] = 0;
    }
    let arena = Arena::from_cells(w, h, cells);
    let mut world = World {
        tick: 0,
        arena,
        entities: Vec::new(),
        projectiles: Vec::new(),
        next_id: 1,
        next_projectile_seq: 1,
        next_wave: Tick::MAX, // 不出兵，聚焦单实体
        rng: Rng::new(),
        winner: None,
        spell_profiles: std::collections::HashMap::new(),
        spell_events: Vec::new(),
        buff_profiles: std::collections::HashMap::new(),
        buff_events: Vec::new(),
        morph_profiles: std::collections::HashMap::new(),
        order_events: Vec::new(),
        time_of_day: 8.0,
        day: crate::DayCycle::default(),
        recloak_ticks: crate::CLOAK_FADE_TICKS,
        buy_requests: Vec::new(),
        use_item_requests: Vec::new(),
        use_item_destruct_requests: Vec::new(),
        pickup_requests: Vec::new(),
        swap_item_requests: Vec::new(),
        drop_item_requests: Vec::new(),
        learn_requests: Vec::new(),
        night_regen: std::collections::BTreeSet::new(),
        destructibles: Vec::new(),
        destruct_dead: std::collections::BTreeSet::new(),
        destruct_born: std::collections::BTreeSet::new(),
        heal_over_time: std::collections::BTreeMap::new(),
        death_snapshots: std::collections::BTreeMap::new(),
        reincarnations: std::collections::BTreeMap::new(),
        destruct_blockers: std::collections::HashMap::new(),
    };
    let hero = world.spawn(Kind::Hero, 0, Some(0), (528.0, 1040.0));

    world
        .apply(Order::Move {
            unit: hero,
            x: 1552.0,
            y: 1040.0,
        })
        .unwrap();
    let mut min_y = f32::MAX;
    for _ in 0..2000 {
        world.step();
        let e = world.entity(hero).unwrap();
        min_y = min_y.min(e.y);
        // 墙列 x∈[1024,1056) 只许在北端缺口（y<128）穿越
        if e.x >= 1024.0 && e.x < 1056.0 {
            assert!(e.y < 128.0, "穿墙: x={} y={}", e.x, e.y);
        }
        if e.goal.is_none() {
            break;
        }
    }
    let e = world.entity(hero).unwrap();
    assert_eq!((e.x, e.y), (1552.0, 1040.0), "绕行后应精确到点");
    assert!(min_y < 128.0, "应从北端缺口绕行（min_y={min_y}）");
}

/// 寻路确定性：同一场绕障对局跑两遍，逐 50 tick 哈希序列相同
#[test]
fn detour_determinism_double_run() {
    let run_once = || {
        let (w, h) = (64usize, 64usize);
        let mut cells = vec![1u8; w * h];
        for y in 4..h {
            cells[y * w + 32] = 0;
        }
        let mut world = World {
            tick: 0,
            arena: Arena::from_cells(w, h, cells),
            entities: Vec::new(),
            projectiles: Vec::new(),
            next_id: 1,
            next_projectile_seq: 1,
            next_wave: Tick::MAX,
            rng: Rng::new(),
            winner: None,
            spell_profiles: std::collections::HashMap::new(),
            spell_events: Vec::new(),
            buff_profiles: std::collections::HashMap::new(),
            buff_events: Vec::new(),
            morph_profiles: std::collections::HashMap::new(),
            order_events: Vec::new(),
            time_of_day: 8.0,
            day: crate::DayCycle::default(),
            recloak_ticks: crate::CLOAK_FADE_TICKS,
            buy_requests: Vec::new(),
            use_item_requests: Vec::new(),
            use_item_destruct_requests: Vec::new(),
            pickup_requests: Vec::new(),
            swap_item_requests: Vec::new(),
            drop_item_requests: Vec::new(),
            learn_requests: Vec::new(),
            night_regen: std::collections::BTreeSet::new(),
            destructibles: Vec::new(),
            destruct_dead: std::collections::BTreeSet::new(),
            destruct_born: std::collections::BTreeSet::new(),
            heal_over_time: std::collections::BTreeMap::new(),
            death_snapshots: std::collections::BTreeMap::new(),
            reincarnations: std::collections::BTreeMap::new(),
            destruct_blockers: std::collections::HashMap::new(),
        };
        let hero = world.spawn(Kind::Hero, 0, Some(0), (528.0, 1040.0));
        world
            .apply(Order::Move {
                unit: hero,
                x: 1552.0,
                y: 1040.0,
            })
            .unwrap();
        let mut hashes = Vec::new();
        for _ in 0..600 {
            world.step();
            hashes.push(world.hash());
        }
        hashes
    };
    assert_eq!(run_once(), run_once(), "双跑哈希序列分叉");
}
