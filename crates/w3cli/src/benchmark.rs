//! 外部性能观测：不在 w3sim 中引入墙钟，不改变模拟推进或随机消费。
use std::{hint::black_box, path::Path, time::Instant};
use w3server::Match;

#[derive(Default)]
struct Samples(Vec<f64>);
impl Samples {
    fn measure<T>(&mut self, f: impl FnOnce() -> T) -> T {
        let start = Instant::now();
        let result = f();
        self.0.push(start.elapsed().as_secs_f64() * 1000.0);
        result
    }
    fn json(&mut self) -> String {
        self.0.sort_by(f64::total_cmp);
        let n = self.0.len();
        let p = |percent: usize| {
            self.0
                .get((n * percent).div_ceil(100).saturating_sub(1))
                .copied()
                .unwrap_or(0.0)
        };
        format!(
            r#"{{"count":{n},"p50_ms":{},"p95_ms":{},"p99_ms":{},"max_ms":{}}}"#,
            p(50),
            p(95),
            p(99),
            p(100)
        )
    }
}

pub fn run(
    map: Option<&Path>,
    game: &Path,
    warmup: u32,
    ticks: u32,
    out: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    if ticks == 0 {
        return Err("ticks 必须大于零".into());
    }
    let (mut session, initial_heroes) = if let Some(map) = map {
        let (session, info) =
            crate::serve::scripted_match_opts(map, game, true)?.ok_or("缺少地图")?;
        (session, info.heroes)
    } else {
        (Match::new_3v3(), Vec::new())
    };
    // 采样前锁住辅助选人的对象身份，不能以“可移动/低血量”推断英雄。
    let selection_snapshot = {
        let world = session.world();
        world
            .entities
            .iter()
            .filter_map(|e| {
                let d = e.unit_definition?;
                let is_hero = d.base.class.is_some_and(|c| c.is_hero);
                let slot = initial_heroes.iter().find(|(_, id)| *id == e.id).map(|(s, _)| *s);
                (is_hero || slot.is_some()).then(|| format!(
                    r#"{{"id":{},"type_id":{},"team":{},"owner":{},"catalog_hero":{is_hero},"assisted_slot":{}}}"#,
                    e.id, d.type_id, e.team,
                    e.owner.map_or_else(|| "null".into(), |p| p.to_string()),
                    slot.map_or_else(|| "null".into(), |p| p.to_string()),
                ))
            })
            .collect::<Vec<_>>()
            .join(",")
    };
    let mut tick = Samples::default();
    let mut view = Samples::default();
    let mut path = Samples::default();
    let mut peak_entities = 0;
    let mut peak_projectiles = 0;
    for i in 0..u64::from(warmup) + u64::from(ticks) {
        if session.world().winner.is_some() {
            break;
        }
        if map.is_none() {
            for (player, order) in w3server::bots::orders(
                &session,
                w3server::bots::Policy::Push,
                w3server::bots::Policy::Push,
            ) {
                session.submit(player, &[order]);
            }
        }
        if i < u64::from(warmup) {
            session.tick();
        } else {
            tick.measure(|| session.tick());
            view.measure(|| {
                black_box(session.visible_state(0));
                black_box(session.visible_state(1));
            });
            if (i - u64::from(warmup)).is_multiple_of(20) {
                let world = session.world();
                let arena = &world.arena;
                let pair = world.entities.first().zip(world.entities.last());
                if let Some((a, b)) = pair {
                    path.measure(|| {
                        black_box(w3sim::pathing::find_path(
                            &arena.path_grid(),
                            arena.cell_of(a.x, a.y),
                            arena.cell_of(b.x, b.y),
                        ))
                    });
                }
            }
        }
        {
            let world = session.world();
            peak_entities = peak_entities.max(world.entities.len());
            peak_projectiles = peak_projectiles.max(world.projectiles.len());
        }
        let players: Vec<_> = session.slots.iter().map(|s| s.player).collect();
        for player in players {
            black_box(session.drain(player));
        }
    }
    if tick.0.is_empty() {
        return Err("预热期间已经终局，没有有效性能样本".into());
    }
    let scenario = if map.is_some() {
        "real_map_assisted"
    } else {
        "builtin_3v3"
    };
    let (final_tick, winner, ancients, heroes) = {
        let world = session.world();
        (
            world.tick,
            world
                .winner
                .map_or_else(|| "null".into(), |v| v.to_string()),
            world
                .entities
                .iter()
                .filter(|e| e.kind == w3sim::Kind::Ancient)
                .map(|e| format!(r#"{{"id":{},"team":{},"life":{}}}"#, e.id, e.team, e.life()))
                .collect::<Vec<_>>()
                .join(","),
            initial_heroes
                .iter()
                .map(|(slot, id)| {
                    let state = world.entity(*id).map_or_else(
                        || "null".into(),
                        |e| format!(r#"{{"life":{},"x":{},"y":{}}}"#, e.life(), e.x, e.y),
                    );
                    format!(r#"{{"slot":{slot},"initial_id":{id},"current_entity":{state}}}"#)
                })
                .collect::<Vec<_>>()
                .join(","),
        )
    };
    let json = format!(
        r#"{{
  "schema":1,"scenario":"{scenario}","profile":"{}",
  "selection_assisted":{},"ownership_patch":false,"hero_ai":{},"human_match_verified":false,
  "requested_ticks":{ticks},"peak_entities":{peak_entities},"peak_projectiles":{peak_projectiles},
  "final_tick":{final_tick},"winner":{winner},"ancients":[{ancients}],
  "initial_heroes":[{heroes}],
  "selection_snapshot":[{selection_snapshot}],
  "tick":{},"view_projection_two_teams":{},"standalone_path_query":{}
}}
"#,
        if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        },
        map.is_some(),
        map.is_some(),
        tick.json(),
        view.json(),
        path.json()
    );
    if let Some(parent) = out.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(out, &json)?;
    println!("{json}");
    Ok(())
}
