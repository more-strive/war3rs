//! 真图英雄推进与终局长跑；不将辅助 AI 作为真人验收。
use super::{load_bridged_game, MAP};

/// 与 serve 共用辅助选人：按脚本所有权查真英雄，不用普通单位与归属补丁。
fn enter_heroes(g: &mut w3bridge::ScriptedGame<'_>) -> Vec<(u8, w3jassvm::Handle)> {
    // 与 serve 一致：先让 0.01s 初始化计时器注册聊天入口，再发送模式输入。
    g.step().expect("聊天注册预热 1");
    g.step().expect("聊天注册预热 2");
    for player in 0..10u8 {
        let native = g.player_layout().native(player).expect("原生玩家槽");
        g.chat(native, "-ap").expect("模式输入");
    }
    w3cli::serve::enter_assisted_heroes(g).expect("脚本选人及原生/网络槽位映射")
}

/// DoD 终局链 v1 e2e：古树分流 + 英雄 AI——真图世界里 etol/unpl 以 Ancient
/// kind 在册；首英雄位移 >1000 且发生交战，无敌商店不可受伤。
/// 整局终局归 #[ignore] 长泵刀。
#[test]
fn dota_endgame_v1_ancients_and_hero_ai() {
    let Some(mut g) = load_bridged_game() else {
        eprintln!("跳过：缺少 {MAP}");
        return;
    };
    g.call("config").expect("config");
    g.call("main").expect("main");
    // 世界级断言：两古树以 Ancient kind 在册（分流生效）
    {
        let w = g.world();
        let ancients: Vec<_> = w
            .entities
            .iter()
            .filter(|e| e.kind == w3sim::Kind::Ancient)
            .collect();
        assert_eq!(ancients.len(), 2, "etol/unpl 应各一为 Ancient kind");
        let ccs: Vec<String> = ancients
            .iter()
            .map(|e| {
                String::from_utf8_lossy(&e.unit_definition.expect("定义").type_id.to_be_bytes())
                    .to_string()
            })
            .collect();
        assert!(ccs.contains(&"etol".to_string()) && ccs.contains(&"unpl".to_string()));
    }
    let circle = enter_heroes(&mut g);
    let first_t0 = circle.first().map(|(_, h)| *h);
    // v2 探针实证：AI 英雄真实开拔（-6112→-4263 向夜魇古树推进）。断言
    // 收口为「英雄位移 + 交战发生」——古树受击需跨图 ~10 分钟游戏时，
    // 归 #[ignore] 长泵刀（74 刀先例）
    let (etol_hp0, unpl_hp0) = ancient_hps(&g);
    assert!(etol_hp0 == 4250 && unpl_hp0 == 4250, "古树初血 4250");
    let hero_wid = g
        .vm()
        .world_id_of(first_t0.expect("圈非空"))
        .expect("首候补有世界映射");
    let (x0, y0) = {
        let w = g.world();
        let e = w.entity(hero_wid).unwrap();
        (e.x, e.y)
    };
    let combat0 = g.combat_events_total();
    let shops: Vec<_> = g
        .world()
        .entities
        .iter()
        .filter(|e| {
            e.unit_definition
                .is_some_and(|d| d.type_id.to_be_bytes() == *b"e025")
        })
        .map(|e| {
            assert!(e.invulnerable, "出生 Avul 须在世界生效");
            (e.id, e.life())
        })
        .collect();
    assert!(!shops.is_empty(), "必须验证真实 e025 对象，禁止空集通过");
    let (mut x1, mut y1) = (x0, y0);
    let mut died = false;
    g.set_hero_ai(true);
    for i in 0..3000 {
        if let Err(e) = g.step() {
            panic!("AI 泵第 {i} tick: {e:?}");
        }
        if let Some(e) = g.world().entity(hero_wid) {
            (x1, y1) = (e.x, e.y);
        }
        for event in g.take_step_events() {
            if let w3sim::SimEvent::Died { unit, x, y, .. } = event {
                if unit == hero_wid {
                    (x1, y1) = (x, y);
                    died = true;
                }
            }
        }
    }
    let moved = ((x1 - x0) * (x1 - x0) + (y1 - y0) * (y1 - y0)).sqrt();
    eprintln!(
        "首英雄 {hero_wid} 位移 {moved:.0}：({x0:.0},{y0:.0})->({x1:.0},{y1:.0})，died={died}"
    );
    assert!(
        moved > 1000.0,
        "AI 英雄应真实开拔（位移 {moved:.0}：({x0:.0},{y0:.0})->({x1:.0},{y1:.0})）"
    );
    assert!(
        g.combat_events_total() > combat0,
        "推进途中应发生交战（{} -> {}）",
        combat0,
        g.combat_events_total()
    );
    for (id, life) in shops {
        let w = g.world();
        let e = w.entity(id).expect("无敌商店不能被摧毁");
        assert!(e.invulnerable);
        assert_eq!(e.life(), life, "Avul 商店不可受普通攻击/脚本伤害");
    }
    let _ = g.winner();
}

/// DoD 终局长泵 v2（第八十八刀）：**整局 GameOver 可达**实证——
/// 进场链全册英雄 → AI 全册开拔（backend v2：逐槽全部驱动，非每队首个）
/// → 分段泵至世界 winner 置位。
///
/// 节奏：每段 2400 tick（2 分钟游戏时），段间打印两古树血量/交战/死亡
/// 轨迹（终局归因的第一手信号）。**防僵持护栏**：首次破防（血量和 <
/// 8500）后，每 10 分钟游戏时（5 段）必须刷新更低血量和——镜像对峙若
/// 僵持会在此红，把「等不到终局」从超时变成有位置的失败。
/// 墙钟闸 45 分钟（74 刀实测晚期泵速 ~44ms/tick，30 分钟游戏时单程
/// ~14 分钟墙钟；留余量给英雄阵亡→复活循环）。双跑确定性不在此刀
/// （74 刀 36 万 tick 双跑已锁同段语义，本刀单跑记档）。
/// 显式跑：`cargo test -p w3cli --test dota_map -- --ignored`。
#[test]
#[ignore = "DoD 终局长泵（墙钟可至 ~25min）——显式 --ignored 跑"]
fn dota_full_game_pump_v2_game_over() {
    let Some(mut g) = load_bridged_game() else {
        panic!("长泵须在场语料（{MAP}）");
    };
    g.call("config").expect("config");
    g.call("main").expect("main");
    let circle = enter_heroes(&mut g);
    eprintln!(
        "终局长泵：进场英雄 {} 名（槽 {:?}）",
        circle.len(),
        {
            let mut s: Vec<u8> = circle.iter().map(|(slot, _)| *slot).collect();
            s.sort_unstable();
            s
        }
    );
    assert!(
        circle.iter().any(|(s, _)| *s < 5) && circle.iter().any(|(s, _)| *s >= 5),
        "两队皆应有英雄进场（{:?}）",
        circle.iter().map(|(s, _)| *s).collect::<Vec<_>>()
    );

    g.set_hero_ai(true);
    let wall = std::time::Instant::now();
    const START_SUM: u32 = 4250 * 2;
    let mut min_sum = START_SUM;
    let mut min_phase = 0usize;
    let mut phase = 0usize;
    let winner = loop {
        for i in 0..2400 {
            if let Err(e) = g.step() {
                panic!("终局长泵第 {phase} 段第 {i} tick: {e:?}");
            }
        }
        phase += 1;
        if let Some(w) = g.winner() {
            break w;
        }
        let (etol, unpl) = ancient_hps(&g);
        let sum = etol.saturating_add(unpl);
        eprintln!(
            "终局长泵 [{phase:2}] {}s：etol={etol} unpl={unpl} min={min_sum} combat={} deaths={}",
            phase * 120,
            g.combat_events_total(),
            g.deaths_synced_total(),
        );
        if sum < min_sum {
            min_sum = sum;
            min_phase = phase;
        } else if min_sum < START_SUM && phase - min_phase >= 5 {
            panic!(
                "防僵持护栏：破防后 10 分钟游戏时未刷新更低古树血量\
                 （min={min_sum} @段{min_phase}，现段 {phase}）"
            );
        }
        assert!(
            wall.elapsed() < std::time::Duration::from_secs(45 * 60),
            "墙钟闸 45min（第 {phase} 段）"
        );
        assert!(
            phase < 25,
            "50 分钟游戏时内应达终局（现 {} 分钟）",
            phase * 2
        );
    };
    eprintln!(
        "终局：winner={winner} @ {} 分钟游戏时 / {}s 墙钟 / {} 段 / spawned={} deaths={}",
        phase * 2,
        wall.elapsed().as_secs(),
        phase,
        g.units_spawned_total(),
        g.deaths_synced_total(),
    );
    // 终局一致性：败方古树已拆（血量归零——despawn 后读面同报 0）
    let (etol, unpl) = ancient_hps(&g);
    assert!(
        etol == 0 || unpl == 0,
        "终局应有一方古树归零（winner={winner}：etol={etol} unpl={unpl}）"
    );
    assert!(g.combat_events_total() > 0, "整局应有交战");
    assert!(g.deaths_synced_total() > 0, "整局应有死亡同步");
}

/// 读两古树当前 hp（世界读面）
fn ancient_hps(g: &w3bridge::ScriptedGame<'_>) -> (u32, u32) {
    let w = g.world();
    let mut etol = 0;
    let mut unpl = 0;
    for e in &w.entities {
        if e.kind != w3sim::Kind::Ancient {
            continue;
        }
        if let Some(d) = e.unit_definition {
            let cc = String::from_utf8_lossy(&d.type_id.to_be_bytes()).to_string();
            if cc == "etol" {
                etol = e.hp;
            } else if cc == "unpl" {
                unpl = e.hp;
            }
        }
    }
    (etol, unpl)
}
