//! 终局内核 winner 回归锚（inrange-longrun 探针的常驻化收敛，2026-11-05）。
//!
//! 168 刀（8e2e4b6，TriggerRegisterUnitInRange 入圈边沿 + AcquireRange 双
//! 出桩）修复后，无英雄/无 AI 纯兵线局首次出现 winner：Some(1)（天灾）
//! @tick 17588，release 双跑逐位一致（唯一差异=墙钟行）。本锚把该确定性
//! 终局钉成常驻断言——终局链（兵线两段式令/塔链 AS2 解锁/古树/winner）
//! 上任何语义漂移都会挪动 tick 常数：预期内变化请连常数一起改并在提交
//! 信息记档（99 刀终局哈希对拍同纪律）；意外挪动 = 终局内核回归。
//!
//! 复现链与 creep-chain-probe 同：-ap 注入、不选人不开 AI（倒计时到期
//! 脚本自动 random 的英雄原地 AFK）。release ~13s / debug ~2min。

use super::{load_bridged_game, MAP};

/// 三会合点（段一令的目的地；段二令修复前全图 goal 仅此三值）
const RALLIES: [(f32, f32); 3] = [(5902.0, -6199.0), (-562.0, -652.0), (-6005.0, 5459.0)];
/// 回归锚常数（inrange-longrun 实证值；改动须在提交信息记档）
const WINNER_TICK: u32 = 17_588;
const WINNER_TEAM: u8 = 1;
/// 泵上限（4h 游戏时；正常终局在 ~17600，超限即失败而非卡死）
const TICK_CAP: u32 = 288_000;
/// 段二令采样闸：首波兵 ~2-3 分钟抵会合点，8 分钟游戏时是三倍余量
const SEG2_BY: u32 = 9_600;

/// goal 远离全部三会合点（>800 码）= NUO/CL2 段二令在驱动
fn beyond_convergence(e: &w3sim::Entity) -> bool {
    let Some((gx, gy)) = e.goal else {
        return false;
    };
    RALLIES.iter().all(|&(cx, cy)| {
        let (dx, dy) = (gx - cx, gy - cy);
        dx * dx + dy * dy > 800.0 * 800.0
    })
}

fn is_mobile_unit(e: &w3sim::Entity) -> bool {
    e.unit_definition
        .is_some_and(|d| !d.base.class.is_some_and(|c| c.is_building))
}

#[test]
#[ignore = "终局内核回归锚（release ~13s / debug ~2min；确定性 tick 断言）"]
fn dota_endgame_winner_kernel_anchor() {
    let Some(mut g) = load_bridged_game() else {
        eprintln!("跳过：缺少 {MAP}");
        return;
    };
    g.call("config").expect("config");
    g.call("main").expect("main");
    g.step().expect("聊天注册预热 1");
    g.step().expect("聊天注册预热 2");
    for player in 0..10u8 {
        let native = g.player_layout().native(player).expect("原生玩家槽");
        g.chat(native, "-ap").expect("模式输入");
    }

    let mut seg2_at: Option<u32> = None;
    let mut winner = None;
    for i in 0..TICK_CAP {
        g.step().unwrap_or_else(|e| panic!("泵第 {i} tick: {e:?}"));
        let tick = i + 1;
        if let Some(w) = g.winner() {
            winner = Some(w);
            break;
        }
        if seg2_at.is_none() && tick % 60 == 0 {
            let w = g.world();
            if w.entities
                .iter()
                .any(|e| e.is_alive() && is_mobile_unit(e) && beyond_convergence(e))
            {
                seg2_at = Some(tick);
            }
        }
    }
    let tick = g.world().tick;
    let Some(team) = winner else {
        panic!("终局内核回归：{TICK_CAP} tick 内无 winner（修复实证值 17588）");
    };
    assert_eq!(team, WINNER_TEAM, "胜方团队漂移（实证：天灾=1）");
    assert_eq!(
        tick, WINNER_TICK,
        "终局 tick 漂移（实证 {WINNER_TICK}）——终局链语义变化，若属预期请连本常数一起提交并记档"
    );
    assert!(
        seg2_at.is_some_and(|t| t <= SEG2_BY),
        "段二令未在 {SEG2_BY} tick 内出现（in-range 边沿失效?）"
    );
    eprintln!(
        "终局内核锚绿：winner={team} @tick {tick}（段二令首现 {:?}）",
        seg2_at
    );
}
