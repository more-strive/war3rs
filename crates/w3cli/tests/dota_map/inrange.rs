//! 入圈边沿实现（TriggerRegisterUnitInRange）的真图验收：兵线段二令
//! 出现——goal 逃逸三会合点集（endgame-analysis 定案根因的翻版探针，
//! acceptance.md 验收设计 ② 的有界版）。
//!
//! 零值桩时代两窗独立实证：全图兵线 goal 只有三会合点坐标
//! （BZ/ZZ/DZ），U0/II 深入令零出现——兵永不过会合点、塔链断在段二。
//! 本测试泵到首批兵入会合圈为止，断言 NUO/CL2 改令后的 goal 不再是
//! 三会合点（无英雄/无 AI，同 creep-chain-probe 设置；长程塔链归
//! endgame.rs 的 --ignored 长泵刀）。

use super::{load_bridged_game, MAP};

/// 三会合点（会合 marker 单位位；war3map.j:90855-90857 实证）
const CONVERGENCE: [(f32, f32); 3] = [
    (-6005.0, 5459.0), // BZ 左上
    (-562.0, -652.0),  // ZZ 图心
    (5902.0, -6199.0), // DZ 右下
];

/// 近战兵 rawcode（creep-chain-probe pile 画像实证：esen 近卫 / ugho 天灾）
fn is_melee_creep(e: &w3sim::Entity) -> bool {
    e.unit_definition.is_some_and(|d| {
        d.type_id == i32::from_be_bytes(*b"esen") || d.type_id == i32::from_be_bytes(*b"ugho")
    })
}

/// 兵线段二解锁：任一近战兵的 goal 远离全部三会合点（>800 码）——
/// NUO 改令 attack U0/II（敌方纵深）或 CL2 分档集结点都不是会合点。
fn goal_beyond_convergence(e: &w3sim::Entity) -> bool {
    let Some((gx, gy)) = e.goal else {
        return false;
    };
    CONVERGENCE.iter().all(|&(cx, cy)| {
        let (dx, dy) = (gx - cx, gy - cy);
        dx * dx + dy * dy > 800.0 * 800.0
    })
}

/// 泵至首批兵越过会合点改令（有界：9000 tick = 7.5 分钟游戏时；倒计时
/// ~90s + 首波兵行军 ~30s，实证余量充足），早退省墙钟
#[test]
fn dota_inrange_unlocks_creep_stage2_orders() {
    let Some(mut g) = load_bridged_game() else {
        eprintln!("跳过：缺少 {MAP}");
        return;
    };
    g.call("config").expect("config");
    g.call("main").expect("main");
    // 模式输入（同 endgame 骨架；不选人——倒计时自动 random 的英雄原地 AFK）
    g.step().expect("聊天注册预热 1");
    g.step().expect("聊天注册预热 2");
    for player in 0..10u8 {
        let native = g.player_layout().native(player).expect("原生玩家槽");
        g.chat(native, "-ap").expect("模式输入");
    }

    let mut creeps_seen = 0u32;
    let mut escaped_at: Option<(f32, f32)> = None;
    for tick in 0..9000 {
        g.step()
            .unwrap_or_else(|e| panic!("泵第 {tick} tick: {e:?}"));
        let w = g.world();
        let creeps: Vec<&w3sim::Entity> = w.entities.iter().filter(|e| is_melee_creep(e)).collect();
        if creeps.is_empty() {
            continue;
        }
        creeps_seen = creeps.len() as u32;
        if let Some(e) = creeps.iter().find(|e| goal_beyond_convergence(e)) {
            escaped_at = e.goal;
            break;
        }
    }
    assert!(creeps_seen > 0, "倒计时到期应有近战兵出生（esen/ugho）");
    let Some(goal) = escaped_at else {
        panic!(
            "兵线段二未解锁：{creeps_seen} 近战兵的 goal 应出现会合点之外的 \
             深入令（U0/II）——TriggerRegisterUnitInRange 入圈边沿失效？"
        );
    };
    eprintln!(
        "段二令出现：creeps={creeps_seen} 逃逸 goal=({:.0},{:.0})",
        goal.0, goal.1
    );
}
