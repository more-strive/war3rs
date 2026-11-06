//! 十真人整局 v0（真人链第 4 条「十人全操作」首切片，2026-11-06）。
//!
//! 前置链：终局内核自足（168/winner 锚 17588）+ 输入链四刀（UseItem/
//! LearnSkill/Chat/进场全聊天化）+ 升级赠点（179——出生 1 点）。realpush
//! （a9dd9c5）证明 **1 个真人**能扭转胜负；本刀把操作面铺满**十人**：
//! 十英雄全部「真人」驱动（`world.apply` 与 server 受理后同一入口）——
//! ①进场即见出生技能点（179 首次真图实战观测）；②每 20 tick 按面板
//! 学技能（最低级优先——`Order::LearnSkill` 真径，升级批赠点续学）；
//! ③每 40 tick 各自 AttackMove 推**敌方**古树（realpush slot 0 模式
//! 推广到双方十人）。断言钉观测常数（winner 锚同纪律：双跑逐位一致，
//! 预期内语义变化连常数提交记档）。
//!
//! 与 realpush 的分工：它证「真人能赢」，本刀证「十人全操作下整局
//! 仍确定收敛」——学技/推进双方对称，胜负归引擎兵线动力学（无 AI）。

use super::load_bridged_game;
use super::MAP;
use w3sim::Order;

/// 双方古树 rawcode（近卫 etol 世界树 / 天灾 unpl 冰封王座）。
/// **勘误（第二百二十一刀）**：原锚 `etoe` 系笔误——真图实存锚
/// etol（215 刀 Solo S1 冒烟现场实抓 133=etol@team0，与 132 刀记档
/// 互证）。笔误的实际效果 = 天灾侧 `ancient_pos` 恒 None → **天灾五英雄
/// 从未推进**（旧观测常数 15632 即近卫单侧推进下的产物——「十人全操作」
/// 名不副实）；勘误后双方对称推进，整局轨迹重锚（见 OBS_* 新值）。
const ANCIENT: [i32; 2] = [i32::from_be_bytes(*b"etol"), i32::from_be_bytes(*b"unpl")];
const DRIVE_EVERY: u32 = 40;
const LEARN_EVERY: u32 = 20;
const TICK_CAP: u32 = 288_000;
// —— 观测常数（双跑逐位一致；改动须在提交信息记档）——
// 勘误重锚（第二百二十一刀）：etoe→etol 对称推进后整局轨迹重锚——
// tick 15632→14903（天灾侧压力下近卫更早破塔）、final_sp 25→38、
// learns 0→1（天灾英雄参战升级 → 真径学成 1 级——旧「AInv 满级闸
// 恒拒」记档随刀翻新）
const OBS_WINNER: u8 = 0;
const OBS_WINNER_TICK: u32 = 14_903;
/// 终局面板技能点总和（出生 10 + 升级批赠点累积——179 的真图总量锚）
const OBS_FINAL_SP: i32 = 38;
const OBS_SPAWN_POINTS: i32 = 1;

fn heroes_of(w: &w3sim::World) -> Vec<(u8, u32, u8, f32, f32)> {
    // (slot, id, team, x, y)：id 序（§5.5）
    let mut v: Vec<_> = w
        .entities
        .iter()
        .filter(|e| {
            e.is_alive()
                && e.unit_definition
                    .is_some_and(|d| d.base.class.is_some_and(|c| c.is_hero))
        })
        .filter_map(|e| e.owner.map(|s| (s, e.id, e.team, e.x, e.y)))
        .collect();
    v.sort_unstable_by_key(|(slot, id, ..)| (*slot, *id));
    v.dedup_by_key(|(slot, ..)| *slot);
    v
}

fn ancient_pos(w: &w3sim::World, enemy_team: u8) -> Option<(f32, f32)> {
    w.entities
        .iter()
        .find(|e| {
            e.is_alive()
                && e.team == enemy_team
                && e.unit_definition
                    .is_some_and(|d| d.type_id == ANCIENT[enemy_team as usize % 2])
        })
        .map(|e| (e.x, e.y))
}

#[test]
#[ignore = "十真人整局 v0（release ~20s；确定性常数断言）"]
fn dota_ten_humans_full_operation_v0() {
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
    // 辅助选人进场（realpush 同链）：十英雄带 owner 0..9 落世界，无 AI
    w3cli::serve::enter_assisted_heroes(&mut g).expect("脚本选人及槽位映射");

    // 179 出生点首观测：进场即十行面板、每行 ≥1 点（出生 1 点）
    let panels0 = g.hero_panels();
    assert_eq!(panels0.len(), 10, "十英雄十面板");
    for p in &panels0 {
        let (slot, sp, abilities) = (&p.slot, &p.skill_points, &p.abilities);
        assert_eq!(*sp, OBS_SPAWN_POINTS, "slot {slot} 出生技能点");
        eprintln!("[spawn] slot={slot} sp={sp} book={abilities:?}");
    }
    // 册级总和基线（AInv 1 级 × 10）：真图 v0 下 AInv 即满级（catalog
    // levels=1），学技真径被引擎满级闸如实拒——点数只累积不消耗，
    // 英雄真技能册归酒馆选人落地后的脚本 UnitAddAbility 链（记档）
    let mut level_sum: i64 = panels0
        .iter()
        .flat_map(|p| p.abilities.iter().map(|(_, lv)| i64::from(*lv)))
        .sum();

    let mut learn_attempts: u64 = 0;
    let mut learns: u64 = 0;
    let mut drives: u64 = 0;
    let mut winner = None;
    for i in 0..TICK_CAP {
        g.step().unwrap_or_else(|e| panic!("泵第 {i} tick: {e:?}"));
        let tick = i + 1;
        for _ in g.take_step_events() {} // v0 不按事件归因——伤害统计归 realpush
        if let Some(w) = g.winner() {
            winner = Some(w);
            break;
        }
        // 学技拍：先读面板（上拍申请的泵内消费已生效），按级总和增量记
        // 引擎侧成功数；再对点数 > 0 者提交 LearnSkill（最低级优先——
        // 引擎闸挡满级/缺行，拒不耗点）
        if tick % LEARN_EVERY == 0 {
            let panels = g.hero_panels();
            let next: i64 = panels
                .iter()
                .flat_map(|p| p.abilities.iter().map(|(_, lv)| i64::from(*lv)))
                .sum();
            if next > level_sum {
                learns += (next - level_sum) as u64;
                level_sum = next;
            }
            {
                let mut world = g.world();
                for p in &panels {
                    let (id, sp, abilities) = (&p.hero, p.skill_points, &p.abilities);
                    if sp <= 0 || abilities.is_empty() {
                        continue;
                    }
                    // 最低级优先（并列取首）——面板无 max 列，靠引擎满级闸收口
                    let (ability, _) = abilities
                        .iter()
                        .min_by_key(|(_, lv)| *lv)
                        .expect("非空已查");
                    let _ = world.apply(Order::LearnSkill {
                        unit: *id,
                        ability: *ability,
                    });
                    learn_attempts += 1;
                }
            }
        }
        // 推进拍：十英雄各自 AttackMove 推敌方古树（古树亡则无从寻位，跳过）
        if tick % DRIVE_EVERY == 0 {
            let targets: Vec<(u32, f32, f32)> = {
                let w = g.world();
                heroes_of(&w)
                    .into_iter()
                    .filter_map(|(_slot, id, team, _, _)| {
                        ancient_pos(&w, 1 - team).map(|(ax, ay)| (id, ax, ay))
                    })
                    .collect()
            };
            let mut world = g.world();
            for (id, ax, ay) in targets {
                let _ = world.apply(Order::AttackMove {
                    unit: id,
                    x: ax,
                    y: ay,
                });
                drives += 1;
            }
        }
        // 普查（红时考古用）
        if tick % 2400 == 0 {
            let panels = g.hero_panels();
            let total_sp: i32 = panels.iter().map(|p| p.skill_points).sum();
            eprintln!(
                "[census {tick}] heroes={} sp_total={total_sp} learns={learns} level_sum={level_sum} drives={drives}",
                panels.len()
            );
        }
    }

    let tick = g.world().tick;
    // 终局面板：技能点总量 = 出生 10 + 升级批累积（179 真图总量锚——
    // 数值变化即升级/赠点语义漂移，连常数记档）
    let final_panels = g.hero_panels();
    let final_sp: i32 = final_panels.iter().map(|p| p.skill_points).sum();
    eprintln!(
        "OBS tenhumans: winner={winner:?} tick={tick} final_sp={final_sp} learns={learns} attempts={learn_attempts} drives={drives}（1 真人基线：近卫胜 @16989）"
    );
    let team = winner.unwrap_or_else(|| panic!("{TICK_CAP} tick 内无 winner"));
    assert_eq!(team, OBS_WINNER, "十人对推终局阵营漂移");
    assert_eq!(
        tick, OBS_WINNER_TICK,
        "终局 tick 漂移——语义变化须连常数记档"
    );
    assert_eq!(final_sp, OBS_FINAL_SP, "技能点总量漂移（升级/赠点语义）");
    // 册级增长记档（勘误重锚）：对称推进后天灾英雄参战升级，真径学成
    // 1 级（面板 level_sum 0→11 里的一次 0→1 增量）——「提交不炸不
    // 伪装」锁的语义不变：learns 只数引擎侧真实成功
    assert_eq!(learns, 1, "册级增长数 = 引擎侧成功数（如实记）");
    assert!(learn_attempts > 0, "学技真径应有提交");
    assert!(drives > 0, "十人推进应有提交");
}
