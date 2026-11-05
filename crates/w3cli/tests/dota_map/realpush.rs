//! 真人推进链整局 v1（acceptance 真人链第 4 条首切片，2026-11-05）。
//!
//! 前置已齐：终局内核自足（168 修复 + winner 锚 17588）+ 真实输入链
//! （167 UseItem / 170 LearnSkill / 173 Chat）。本测试证明**真人路径能
//! 打完一局并扭转胜负**：辅助进场链（enter_assisted_heroes，endgame.rs
//! 同链）十英雄落世界后，slot 0（近卫）英雄由「玩家」驱动——每 40 tick
//! 经 `World::apply(Order::AttackMove)`（w3server 校验后的同一入口）向
//! 天灾古树 unpl 动态位推进；其余九人原地 AFK、不开 AI；4 个近卫队友
//! 每 1200 tick 被挪往中路沿途（见下）。
//!
//! **无英雄基线**（winner 锚链）：天灾胜 @17588；本链：**近卫胜
//! @16989 + 英雄实拆建筑**（bld=591 / any=3244）——胜负被真人扭转且
//! 快于基线。双跑逐位一致。断言钉观测常数（winner 锚同纪律：预期内
//! 语义变化连常数提交记档）。
//!
//! 两个链级事实记档（acceptance 详录）：
//! 1. **泉水堵死**：复活英雄被 4 个 AFK 队友+泉体围死在角落——世界
//!    「单位堵死原地等待」三态（endgame-analysis 同款机理）让英雄
//!    永久冻结（goal 已设、移速 16、无任何门闸）。队友挪窝编排后
//!    英雄正常推进——真实对局队友不让路的等价场景是模拟保真余量
//!    （碰撞无推挤），不阻塞本刀。
//! 2. **辅助随机英雄册仅含 innate AInv（级 1、技能点 0）**——脚本侧
//!    授技流程不在此链，LearnSkill 无从发起；其真径验证归 170 刀
//!    自带 e2e，本刀不重复。

use super::{load_bridged_game, MAP};
use std::collections::HashSet;
use w3sim::Order;

/// 天灾古树（近卫 slot 0 的推进目标）
const ENEMY_ANCIENT: i32 = i32::from_be_bytes(*b"unpl");
const MY_SLOT: u8 = 0;
const DRIVE_EVERY: u32 = 40;
const CLEAR_EVERY: u32 = 1200;
const TICK_CAP: u32 = 288_000;
/// 观测常数（双跑逐位一致；改动须在提交信息记档）
const OBS_WINNER_TICK: u32 = 16_989;
const OBS_HERO_BLD_DMG: u64 = 591;
const OBS_HERO_ANY_DMG: u64 = 3244;

fn is_building(e: &w3sim::Entity) -> bool {
    e.unit_definition
        .is_some_and(|d| d.base.class.is_some_and(|c| c.is_building))
}

fn my_hero(w: &w3sim::World) -> Option<(u32, f32, f32)> {
    w.entities
        .iter()
        .filter(|e| e.is_alive() && e.owner == Some(MY_SLOT))
        .find(|e| {
            e.unit_definition
                .is_some_and(|d| d.base.class.is_some_and(|c| c.is_hero))
        })
        .map(|e| (e.id, e.x, e.y))
}

#[test]
#[ignore = "真人推进链整局 v1（release ~15s；确定性常数断言）"]
fn dota_real_player_push_v1() {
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
    // 辅助选人进场（endgame.rs 同链）：十英雄带 owner 0..9 落世界；
    // AI 不开（其余九人原地 AFK = 背景玩家）
    w3cli::serve::enter_assisted_heroes(&mut g).expect("脚本选人及槽位映射");

    // 建筑普查（伤害归因的目标集；id 不复用，全程维护）
    let buildings: HashSet<u32> = {
        let w = g.world();
        w.entities
            .iter()
            .filter(|e| is_building(e))
            .map(|e| e.id)
            .collect()
    };

    let mut current_hero: Option<u32> = None;
    let mut hero_building_dmg: u64 = 0;
    let mut hero_total_dmg: u64 = 0;
    let mut hero_deaths: u32 = 0;
    let mut drive_ticks = 0u32;
    let mut winner = None;
    for i in 0..TICK_CAP {
        g.step().unwrap_or_else(|e| panic!("泵第 {i} tick: {e:?}"));
        let tick = i + 1;
        // 事件先排（终局拍的事件不丢），再查 winner
        for ev in g.take_step_events() {
            match ev {
                w3sim::SimEvent::Damage {
                    source,
                    target,
                    amount,
                } => {
                    if Some(source) == current_hero {
                        hero_total_dmg += amount as u64;
                        if buildings.contains(&target) {
                            hero_building_dmg += amount as u64;
                        }
                    }
                }
                w3sim::SimEvent::Died { unit, .. } => {
                    if Some(unit) == current_hero {
                        hero_deaths += 1;
                    }
                }
            }
        }
        if let Some(w) = g.winner() {
            winner = Some(w);
            break;
        }
        // 诊断普查（红时考古用；单锁取齐）
        if tick % 2400 == 0 {
            let w = g.world();
            let ancient = w
                .entities
                .iter()
                .find(|e| {
                    e.is_alive()
                        && e.unit_definition
                            .is_some_and(|d| d.type_id == ENEMY_ANCIENT)
                })
                .map(|a| (a.x, a.y));
            // 距离用平方值（hypot 属违禁方法——确定性纪律 §5.5）
            let me = my_hero(&w)
                .map(|(id, x, y)| {
                    let dist2 = ancient
                        .map(|(ax, ay)| {
                            let (dx, dy) = (x - ax, y - ay);
                            (dx * dx + dy * dy) as u32
                        })
                        .unwrap_or(0);
                    format!("id={id} ({x:.0},{y:.0}) dist2={dist2}")
                })
                .unwrap_or_else(|| "无".into());
            eprintln!(
                "[census {tick}] me={me} deaths={hero_deaths} dmg_any={hero_total_dmg} dmg_bld={hero_building_dmg}"
            );
        }
        // 队友挪窝拍（背景编排）：4 个近卫 AFK 英雄 Move 向图心 600 码——
        // 复活点被队友+泉体「堵死原地等待」是三态机理（模块注释事实 1），
        // 真实对局队友不当墙；散在中路沿途不推线
        if tick % CLEAR_EVERY == 0 {
            let allies: Vec<(u32, f32, f32)> = {
                let w = g.world();
                w.entities
                    .iter()
                    .filter(|e| {
                        e.is_alive()
                            && e.team == 0
                            && e.owner.is_some_and(|s| (1..5).contains(&s))
                            && e.unit_definition
                                .is_some_and(|d| d.base.class.is_some_and(|c| c.is_hero))
                    })
                    .map(|e| (e.id, e.x, e.y))
                    .collect()
            };
            let mut world = g.world();
            for (id, x, y) in allies {
                let (dx, dy) = (-x - x, -y - y);
                let len = (dx * dx + dy * dy).sqrt().max(1.0);
                let _ = world.apply(Order::Move {
                    unit: id,
                    x: x + dx / len * 600.0,
                    y: y + dy / len * 600.0,
                });
            }
        }
        // 驱动拍：真径 AttackMove 向敌方古树（古树亡则 apply 拒、无碍）
        if tick % DRIVE_EVERY == 0 {
            let target = {
                let w = g.world();
                let ancient = w
                    .entities
                    .iter()
                    .find(|e| {
                        e.is_alive()
                            && e.unit_definition
                                .is_some_and(|d| d.type_id == ENEMY_ANCIENT)
                    })
                    .map(|e| (e.x, e.y));
                let hero = my_hero(&w);
                (hero, ancient)
            };
            if let (Some((hid, _, _)), Some((ax, ay))) = target {
                current_hero = Some(hid);
                let mut world = g.world();
                let _ = world.apply(Order::AttackMove {
                    unit: hid,
                    x: ax,
                    y: ay,
                });
                drive_ticks += 1;
            }
        }
    }

    let tick = g.world().tick;
    eprintln!(
        "OBS realpush: winner={winner:?} tick={tick} dmg_bld={hero_building_dmg} \
         dmg_any={hero_total_dmg} deaths={hero_deaths} drive={drive_ticks}（无英雄基线：天灾胜 @17588）"
    );
    let Some(team) = winner else {
        panic!("真人推进链 v1：{TICK_CAP} tick 内无 winner（无英雄基线天灾胜 @17588）");
    };
    assert_eq!(team, 0, "真人参与应扭转胜负为近卫（基线天灾胜）");
    assert_eq!(
        tick, OBS_WINNER_TICK,
        "终局 tick 漂移（观测 {OBS_WINNER_TICK}）——真人链语义变化，若属预期请连常数提交记档"
    );
    assert_eq!(
        hero_building_dmg, OBS_HERO_BLD_DMG,
        "英雄建筑伤害漂移（观测 {OBS_HERO_BLD_DMG}）"
    );
    assert_eq!(
        hero_total_dmg, OBS_HERO_ANY_DMG,
        "英雄总伤害漂移（观测 {OBS_HERO_ANY_DMG}）"
    );
    assert!(drive_ticks > 0, "真径 AttackMove 应有提交");
    eprintln!(
        "真人推进链 v1 绿：winner=近卫 @tick {tick}（基线天灾 @17588 被扭转且更快），\
         英雄伤害 bld={hero_building_dmg} any={hero_total_dmg} deaths={hero_deaths}"
    );
}
