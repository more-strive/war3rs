//! 碰撞层语义锁：档位量化、重叠分离、占用检查/滑移、卡兵量化、
//! 墙边界、哈希覆盖、双跑确定性。调研实证分级见模块注释。

use crate::arena::Arena;
use crate::entity::Def;
use crate::{ArmorType, AttackType, Order, UnitDefinition, World};

/// 全开阔地（512×512），不出兵
fn field() -> World {
    World::empty(Arena::from_cells(16, 16, vec![1u8; 16 * 16]))
}

/// 速度可调、碰撞可调的定义（无骰恒伤，与 combat/tests 同款基调）
fn unit_def(speed: f32, collision: f32) -> UnitDefinition {
    UnitDefinition {
        type_id: 0,
        base: Def {
            max_hp: 1000,
            speed,
            damage: 100,
            range: 300.0,
            cooldown: u32::MAX, // 不出手：本文件只测碰撞，不测战斗
            aggro: 0.0,
            vision: 0.0,
            true_sight: 0.0,
            collision,
            class: None,
            crit: None,
        },
        armor: 0.0,
        max_mana: 0.0,
        initial_mana: 0.0,
        damage_max: 100,
        night_vision: 0.0,
        damage_dice: 0,
        damage_sides: 0,
        attack_type: AttackType::Normal,
        armor_type: ArmorType::Unarmored,
        hp_regen: 0.0,
        mana_regen: 0.0,
    }
}

fn spawn(world: &mut World, slot: u8, pos: (f32, f32), collision: f32) -> u32 {
    world.spawn_defined_script(slot, pos.0, pos.1, unit_def(10.0, collision))
}

fn pos(world: &World, id: u32) -> (f32, f32) {
    let e = world.entity(id).expect("实体应在表");
    (e.x, e.y)
}

fn dist(world: &World, a: u32, b: u32) -> f32 {
    let (ax, ay) = pos(world, a);
    let (bx, by) = pos(world, b);
    let (dx, dy) = (ax - bx, ay - by);
    (dx * dx + dy * dy).sqrt()
}

/// 社区最铁实证：16 与 31 同档（档位量化后游戏内等价）
#[test]
fn tiered_16_and_31_are_identical() {
    assert_eq!(super::tiered(0.0), 0.0);
    assert_eq!(super::tiered(15.99), 16.0);
    assert_eq!(super::tiered(16.0), super::tiered(31.99));
    assert_eq!(super::tiered(16.0), 32.0);
    assert_eq!(super::tiered(31.0), 32.0);
    assert_eq!(super::tiered(32.0), 48.0);
    assert_eq!(super::tiered(48.0), 48.0, "移动单位软上限");
    assert_eq!(super::tiered(144.0), 48.0, "超出部分不生效（社区实测）");
}

#[test]
fn spawned_overlapping_units_separate() {
    let mut w = field();
    let a = spawn(&mut w, 0, (200.0, 200.0), 31.0);
    let b = spawn(&mut w, 1, (210.0, 200.0), 31.0);
    // 初距 10 << 31+31：分离相位每 tick 推开至多 2×SEP_TICK
    for _ in 0..10 {
        w.step();
    }
    assert!(
        dist(&w, a, b) >= 64.0,
        "档位半径和 64 应清出，实际 {:.1}",
        dist(&w, a, b)
    );
}

#[test]
fn separation_is_deterministic_double_run() {
    fn run() -> Vec<u64> {
        let mut w = field();
        spawn(&mut w, 0, (200.0, 200.0), 31.0);
        spawn(&mut w, 0, (205.0, 203.0), 31.0);
        spawn(&mut w, 1, (208.0, 199.0), 32.0);
        (0..40).map(|_| w.step().len() as u64 ^ w.hash()).collect()
    }
    assert_eq!(run(), run(), "分离必须逐位确定");
}

/// 卡兵核心：堵路者站在直线路径上——移动者不能穿过（永不全叠），
/// 且最终能绕过并到达（滑移避让，非死锁）
#[test]
fn mover_detours_around_blocker_and_reaches_goal() {
    let mut w = field();
    let mover = spawn(&mut w, 0, (100.0, 256.0), 31.0);
    let blocker = spawn(&mut w, 1, (256.0, 256.0), 48.0); // 大碰撞堵路
    w.apply(Order::Move {
        unit: mover,
        x: 420.0,
        y: 256.0,
    })
    .unwrap();
    let mut min_gap = f32::MAX;
    for _ in 0..80 {
        w.step();
        min_gap = min_gap.min(dist(&w, mover, blocker));
    }
    // 不许深叠：占用检查档住常规步进，吸附拐点可短暂入圈（设计如此，
    // 分离相位随即推开）——下限取半径和 80 的七五折
    assert!(min_gap >= 60.0, "曾深叠到 {:.1}", min_gap);
    // 能到达：80 tick × 速 10 = 800 步长远超 320 直线距（绕行有余量）
    let (x, _) = pos(&w, mover);
    assert!(x >= 400.0, "应绕过堵路者到达，x = {x}");
}

/// 卡兵量化：同起点同终点，有堵路者的前进量严格少于无堵路者
#[test]
fn body_block_slows_progress() {
    fn run_with_blocker(blocker: bool) -> f32 {
        let mut w = field();
        let mover = spawn(&mut w, 0, (100.0, 256.0), 31.0);
        if blocker {
            spawn(&mut w, 0, (140.0, 256.0), 48.0); // 己方堵路（卡兵挡己方兵）
        }
        w.apply(Order::Move {
            unit: mover,
            x: 420.0,
            y: 256.0,
        })
        .unwrap();
        for _ in 0..20 {
            w.step();
        }
        pos(&w, mover).0
    }
    let free = run_with_blocker(false);
    let blocked = run_with_blocker(true);
    assert!(
        blocked < free - 10.0,
        "堵路者应显著拖慢（自由 {free} vs 被堵 {blocked}）"
    );
}

/// 零碰撞单位：互叠不分离、也不挡路（守卫/摆件语义）
#[test]
fn zero_collision_units_overlap_free() {
    let mut w = field();
    let a = spawn(&mut w, 0, (200.0, 200.0), 0.0);
    let b = spawn(&mut w, 1, (200.0, 200.0), 0.0);
    let walker = spawn(&mut w, 0, (100.0, 200.0), 31.0);
    for _ in 0..5 {
        w.step();
    }
    assert_eq!(dist(&w, a, b), 0.0, "零碰撞不分离");
    // 步行者径直穿过两个零碰撞单位（同点）
    w.apply(Order::Move {
        unit: walker,
        x: 300.0,
        y: 200.0,
    })
    .unwrap();
    for _ in 0..30 {
        w.step();
    }
    let (x, y) = pos(&w, walker);
    assert!(
        (x - 300.0).abs() < 1.0 && (y - 200.0).abs() < 1.0,
        "零碰撞不挡路"
    );
}

/// 分离不许把单位推进墙：32 宽走廊塞两个 48 档（半径和 96 > 走廊宽）——
/// 分离注定不完整，断言「推到墙即停、绝不越界、最终贴墙对峙」
#[test]
fn separation_respects_walls() {
    // 16×16 格：只有第 0 列可走（x ∈ [0,32) 的窄走廊），其余全墙
    let mut cells = vec![0u8; 16 * 16];
    for row in 0..16 {
        cells[row * 16] = 1;
    }
    let mut w = World::empty(Arena::from_cells(16, 16, cells));
    let a = spawn(&mut w, 0, (10.0, 256.0), 48.0);
    let b = spawn(&mut w, 1, (22.0, 256.0), 48.0);
    for _ in 0..15 {
        w.step();
        for id in [a, b] {
            let (x, _) = pos(&w, id);
            assert!((0.0..32.0).contains(&x), "不许推进墙（x = {x}）");
        }
    }
    assert!(
        dist(&w, a, b) >= 28.0,
        "应贴墙对峙拉开到走廊极限（实际 {:.1}）",
        dist(&w, a, b)
    );
}

/// 碰撞半径是定义语义：进 UnitDefinition 哈希（改值必变哈希）
#[test]
fn collision_enters_definition_hash() {
    let mut d1 = unit_def(10.0, 31.0);
    let d2 = unit_def(10.0, 32.0);
    assert_ne!(d1.hash(), d2.hash());
    d1.base.collision = 32.0;
    assert_eq!(d1.hash(), d2.hash(), "同值必同哈希");
}

/// v2 方形差分锁：对角位（|dx|=|dy|=0.75·sum）圆判不叠（d=1.06·sum）而
/// 方判相叠——分离相位必须发生（v1 圆近似在此不作为）；轴向恰好出界
/// （|dx|=sum）双方都不叠
#[test]
fn square_geometry_bites_where_circle_did_not() {
    // 31+31 → 半边长和 64；对角偏移 (48, 48)：0.75×64
    let mut w = field();
    let a = spawn(&mut w, 0, (200.0, 200.0), 31.0);
    let b = spawn(&mut w, 1, (248.0, 248.0), 31.0);
    for _ in 0..4 {
        w.step();
    }
    let (ax, ay) = pos(&w, a);
    let (bx, by) = pos(&w, b);
    assert!(
        (bx - ax).abs() >= 64.0 || (by - ay).abs() >= 64.0,
        "方形档位应在对角向推开（|dx|={:.1} |dy|={:.1}）",
        (bx - ax).abs(),
        (by - ay).abs()
    );
    // 轴向恰好出界：一步都不该推
    let mut w2 = field();
    let c = spawn(&mut w2, 0, (200.0, 200.0), 31.0);
    let d = spawn(&mut w2, 1, (264.0, 200.0), 31.0); // |dx| = 64 = sum
    for _ in 0..4 {
        w2.step();
    }
    assert_eq!(pos(&w2, c), (200.0, 200.0), "轴向恰好出界不动");
    assert_eq!(pos(&w2, d), (264.0, 200.0));
}

/// 3.7 v3 盟友让位（假设档）：同队每 tick 双遍解叠——2 tick 窗口内
/// （未饱和前）盟友间隙应严格大于敌方；双跑仍逐位确定
#[test]
fn ally_pairs_separate_faster_than_enemies() {
    fn gap_after(ticks: usize, same_team: bool) -> f32 {
        let mut w = field();
        let a = spawn(&mut w, 0, (200.0, 200.0), 31.0);
        // 队伍由槽位映射：slot 0..=4 → 队 0，5..=9 → 队 1（spawn_script）
        let b = spawn(&mut w, if same_team { 1 } else { 5 }, (200.0, 205.0), 31.0);
        for _ in 0..ticks {
            w.step();
        }
        dist(&w, a, b)
    }
    let ally = gap_after(2, true);
    let enemy = gap_after(2, false);
    assert!(
        ally > enemy,
        "盟友解叠应快于敌方（2 tick 后盟友 {ally:.1} vs 敌方 {enemy:.1}）"
    );
    // 双跑确定：同流程两次逐位相同
    assert_eq!(gap_after(2, true), ally);
    assert_eq!(gap_after(2, false), enemy);
}

// --------------------------------------------- 3.7 v4 推挤让路（pushing）

/// 东西向走廊（只有第 7、8 行可走，y ∈ [224,288)）：撞区半径和 80 >
/// 走廊宽 64——垂直向出界不可能，滑移四探针终将全撞（卡兵挡路的
/// 「围而不叠」死锁：初始距 90 > 80 不重叠，分离相位零触发——泉水
/// 堵死 realpush 链级事实一的最小复刻）
fn corridor() -> World {
    let mut cells = vec![0u8; 16 * 16];
    for col in 0..16 {
        cells[7 * 16 + col] = 1;
        cells[8 * 16 + col] = 1;
    }
    World::empty(Arena::from_cells(16, 16, cells))
}

/// 核心验收：走廊里静止盟友堵路 → 被推着让开（垂直侧移/前推），
/// 移动者保持行进穿过——推挤前该场景永久原地（goal 保留、位置零变化）
#[test]
fn corridor_ally_blocker_is_pushed_through() {
    let mut w = corridor();
    let mover = spawn(&mut w, 0, (40.0, 256.0), 31.0);
    let blocker = spawn(&mut w, 1, (130.0, 256.0), 48.0); // 同队（slot 1）静止堵路
    w.apply(Order::Move {
        unit: mover,
        x: 450.0,
        y: 256.0,
    })
    .unwrap();
    for _ in 0..250 {
        w.step();
    }
    let (mx, _) = pos(&w, mover);
    assert!(mx >= 420.0, "应推挤穿过走廊到达（x = {mx}）");
    let (bx, by) = pos(&w, blocker);
    assert!(
        bx > 130.0 || by != 256.0,
        "堵路盟友应被推动让位（blocker = ({bx},{by})）"
    );
}

/// 敌方照旧阻挡：推挤只对盟友让路——敌方堵路时移动者原地（阻挡
/// 语义不变，绕行/推挤都不越过敌人体型）
#[test]
fn corridor_enemy_blocker_still_walls_off() {
    let mut w = corridor();
    let mover = spawn(&mut w, 0, (40.0, 256.0), 31.0);
    let blocker = spawn(&mut w, 5, (130.0, 256.0), 48.0); // slot 5 → 敌队
    w.apply(Order::Move {
        unit: mover,
        x: 450.0,
        y: 256.0,
    })
    .unwrap();
    for _ in 0..150 {
        w.step();
    }
    let (mx, _) = pos(&w, mover);
    assert!(mx < 90.0, "敌方堵路不得推挤穿越（x = {mx}）");
    assert_eq!(pos(&w, blocker), (130.0, 256.0), "敌方不被推动");
}

/// 推挤不许把单位塞进墙：走廊右端封墙后，堵路盟友被前推至贴墙即停、
/// 移动者不得穿过（真死锁如实保持——推不动的挡路者仍是挡路者）
#[test]
fn push_cannot_shove_blocker_into_wall() {
    let mut cells = vec![0u8; 16 * 16];
    for row in [7, 8] {
        for col in 0..15 {
            cells[row * 16 + col] = 1; // 走廊 x ∈ [0,480)，右端 col 15 封墙
        }
    }
    let mut w = World::empty(Arena::from_cells(16, 16, cells));
    let mover = spawn(&mut w, 0, (360.0, 256.0), 31.0);
    let blocker = spawn(&mut w, 1, (460.0, 256.0), 48.0);
    w.apply(Order::Move {
        unit: mover,
        x: 476.0,
        y: 256.0,
    })
    .unwrap();
    for _ in 0..120 {
        w.step();
        let (bx, _) = pos(&w, blocker);
        assert!(bx < 480.0, "前推不得把盟友塞进墙（x = {bx}）");
    }
    let (mx, _) = pos(&w, mover);
    let (bx, _) = pos(&w, blocker);
    assert!(mx < bx, "贴墙对峙不得穿越（mover {mx} vs blocker {bx}）");
}

/// 链式堵路（开阔地）：两个静止盟友串联——前推第一环撞第二环时
/// **链式传递**（shove 递归先把第二环推开，一列堵路单位被依次推着
/// 走），限速多拍、最终到达。goal 收在 320：三单位（圈 80/96/96）
/// 到位序列 mover≤320 + b1≥400 + b2≥496 恰可排开——goal 再远则
/// 第二环被推顶到场界（512），贴墙对峙归墙界测试验收
#[test]
fn chained_blockers_clear_over_multiple_ticks() {
    let mut w = field();
    let mover = spawn(&mut w, 0, (40.0, 256.0), 31.0);
    let b1 = spawn(&mut w, 1, (130.0, 256.0), 48.0);
    let b2 = spawn(&mut w, 2, (210.0, 256.0), 48.0);
    w.apply(Order::Move {
        unit: mover,
        x: 320.0,
        y: 256.0,
    })
    .unwrap();
    for _ in 0..400 {
        w.step();
    }
    let (mx, _) = pos(&w, mover);
    // 到位稳态 ~311（链挤到极限后 b1/b2 贴距保持，mover 距 goal 一臂）——
    // 验收「明显挤过 b1 初始圈（210）」而非精确吸附
    assert!(mx >= 300.0, "链式堵路应多拍清开穿过（x = {mx}）");
    let (b2x, _) = pos(&w, b2);
    assert!(b2x > 300.0, "第二环应被链式推移（x = {b2x}）");
    let (b1x, _) = pos(&w, b1);
    assert!(mx < b1x && b1x < b2x, "推进不穿越（{mx} < {b1x} < {b2x}）");
}

/// 推挤全链双跑确定：同输入两轮逐 tick 哈希对拍（含推移副作用与
/// blocked 复验分支）
#[test]
fn pushing_is_deterministic_double_run() {
    fn run() -> Vec<u64> {
        let mut w = corridor();
        let mover = spawn(&mut w, 0, (40.0, 256.0), 31.0);
        spawn(&mut w, 1, (130.0, 256.0), 48.0);
        spawn(&mut w, 1, (210.0, 244.0), 31.0);
        w.apply(Order::Move {
            unit: mover,
            x: 450.0,
            y: 256.0,
        })
        .unwrap();
        (0..60).map(|_| w.step().len() as u64 ^ w.hash()).collect()
    }
    assert_eq!(run(), run(), "推挤路径必须逐位确定");
}
