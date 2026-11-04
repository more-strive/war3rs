//! serve --map 真图整局 e2e（ADR-0010 最后一站，第八十六刀）：
//! 10 客户端连入 **6.83d 脚本世界**的 serve——组装链（`scripted_match`：
//! 装载/config+main/逐槽 -ap）→ sim 线程内构造 → 快进泵 → 客户端视图流。
//!
//! 第二件（第八十九刀）：`scripted_match_opts(heroes)` 选人流程贯通——
//! 组装期走英雄进场链（-random → 选圈 select → AI），serve 出来的对局
//! 里有真英雄在推进（GameOver over TCP 归 88 刀长泵定案后的收口刀）。
//! 语料缺席（无地图/安装目录）→ 跳过。

use std::time::{Duration, Instant};

use w3net::Client;
use w3net::{Server, SLOT_COUNT};
use w3proto::ClientView;

const MAP: &str = "../../testdata/DotA v6.83d.w3x";
const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";

#[tokio::test]
async fn ten_clients_watch_scripted_serve_advance() {
    let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let map = base.join(MAP);
    let game = base.join(GAME);
    if !map.is_file() || !game.is_dir() {
        eprintln!("跳过：缺少 {} 或 {}", map.display(), game.display());
        return;
    }
    // 构造器在模拟线程内执行（装载 + config/main + -ap 全在那边）
    let make: Box<dyn FnOnce() -> w3server::Match + Send> = {
        let (map, game) = (map.clone(), game.clone());
        Box::new(move || match w3cli::serve::scripted_match(&map, &game) {
            Ok(Some(m)) => m,
            Ok(None) => panic!("地图不存在：{}", map.display()),
            Err(e) => panic!("脚本对局组装失败：{e}"),
        })
    };
    // 快进：每次唤醒 20 tick（模拟语义不变）
    let srv = Server::bind_tuned("127.0.0.1:0", 5, 20)
        .await
        .unwrap()
        .with_sim(make);
    let addr = srv.local_addr().unwrap();
    let stats = srv.stats();
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });
    let addr_s = addr.to_string();

    // 10 个玩家客户端连入（真图布局：0..=9 = 5v5）
    let mut clients = Vec::new();
    for i in 0..SLOT_COUNT {
        let c = Client::connect(&addr_s, &format!("watcher{i}"))
            .await
            .unwrap_or_else(|e| panic!("第 {i} 个客户端应连上：{e:?}"));
        clients.push(c);
    }
    assert_eq!(stats.get(&stats.joins), SLOT_COUNT as u64, "10 客户端入座");

    // 收帧 + 记录世界 tick 轨迹（脚本泵推进的证据在帧的 tick 字段上）
    let mut views: Vec<ClientView> = (0..SLOT_COUNT).map(|_| ClientView::new()).collect();
    let mut frames = 0u32;
    let deadline = Instant::now() + Duration::from_secs(90);
    while Instant::now() < deadline {
        let mut got = false;
        for (i, c) in clients.iter_mut().enumerate() {
            while let Some(msg) = c.try_recv() {
                views[i].apply(&msg);
                frames += 1;
                got = true;
            }
        }
        let _ = got;
        // 快进下约 20 tick/几 ms：等世界 tick 过 4000（>200s 游戏时，
        // 越过 DotA 的 151s GameStart——出兵/模式流程已走）
        if views.iter().all(|v| v.tick > 4000) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(2)).await;
    }

    eprintln!(
        "脚本 serve e2e：tick={} 帧={} joins={} rejected={}",
        views[0].tick,
        frames,
        stats.get(&stats.joins),
        stats.get(&stats.rejected_cmds)
    );
    // 每个客户端都收到真实帧流（脚本世界的世界状态经 Match 投影下发）
    assert!(frames > 0, "应有帧流");
    assert!(
        views.iter().all(|v| v.tick > 4000),
        "世界 tick 应由脚本泵推进过 4000（实际 {}）",
        views[0].tick
    );
    // 客户端未发命令（纯观察式连接）：硬拒必须为零——
    // 同时证明脚本泵的 Died/伤害事件没有把命令通道搅乱
    assert_eq!(stats.get(&stats.rejected_cmds), 0, "无客户端命令不应有硬拒");
    h.abort();
}

/// serve --map **英雄进场链** e2e（第八十九刀，选人流程贯通）：
/// `scripted_match_opts(heroes = true)` 组装（组装期 -random 选人 +
/// 选圈 select + AI 开拔）→ 10 客户端连入快进——serve 侧世界里的英雄
/// 真实推进（世界读面断言位移，雾不参与判定；两古树不受击的时窗内）。
/// GameOver over TCP 与四件套同局归 DoD 收口刀。
#[tokio::test]
async fn serve_map_heroes_march_over_tcp() {
    let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let map = base.join(MAP);
    let game = base.join(GAME);
    if !map.is_file() || !game.is_dir() {
        eprintln!("跳过：缺少 {} 或 {}", map.display(), game.display());
        return;
    }
    // 组装回执经 mpsc 回送：工厂在模拟线程内执行（87 刀同款闭包形状）
    let (tx, rx) = std::sync::mpsc::channel::<w3cli::serve::ScriptedServeInfo>();
    let make: Box<dyn FnOnce() -> w3server::Match + Send> = {
        let (map, game) = (map.clone(), game.clone());
        Box::new(
            move || match w3cli::serve::scripted_match_opts(&map, &game, true) {
                Ok(Some((m, info))) => {
                    let _ = tx.send(info);
                    m
                }
                Ok(None) => panic!("地图不存在：{}", map.display()),
                Err(e) => panic!("脚本对局组装失败：{e}"),
            },
        )
    };
    let srv = Server::bind_tuned("127.0.0.1:0", 5, 20)
        .await
        .unwrap()
        .with_sim(make);
    let addr = srv.local_addr().unwrap();
    let stats = srv.stats();
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });
    let addr_s = addr.to_string();

    // 组装含 ~3240 tick 泵程（选人段 160s 游戏时）——墙钟余量给足；
    // 阻塞收信走 spawn_blocking（current-thread runtime 上同步 recv 会
    // 饿死连接任务；客户端在组装完成后连入——87 刀同序）
    let info = tokio::task::spawn_blocking(move || {
        rx.recv_timeout(Duration::from_secs(300))
            .expect("组装回执（英雄进场链完成）")
    })
    .await
    .expect("回执任务");
    assert!(
        info.heroes.iter().any(|(s, _)| *s < 5) && info.heroes.iter().any(|(s, _)| *s >= 5),
        "进场英雄应覆盖两队（slots {:?}）",
        info.heroes.iter().map(|(s, _)| *s).collect::<Vec<_>>()
    );
    // t0 位移基准在回执后立刻取（组装刚完成、英雄刚进场）：serve 是快进
    // 节奏（bind_tuned 5ms×20 tick），等客户端入座再采样会错过进场段
    let t0 = snapshot_heroes(&info);

    // 10 客户端连入（组装已完，入座即计）
    let mut clients = Vec::new();
    for i in 0..SLOT_COUNT {
        let c = Client::connect(&addr_s, &format!("player{i}"))
            .await
            .unwrap_or_else(|e| panic!("第 {i} 个客户端应连上：{e:?}"));
        clients.push(c);
    }
    assert_eq!(stats.get(&stats.joins), SLOT_COUNT as u64, "10 客户端入座");

    // 快进收帧：等所有视图过进场锚 +2000（+80s 游戏时；85 刀直泵 3000
    // tick 位移 >1000——位移断言取保守档 >500）
    let mut views: Vec<ClientView> = (0..SLOT_COUNT).map(|_| ClientView::new()).collect();
    let mut frames = 0u32;
    let target = info.entry_tick + 2000;
    let deadline = Instant::now() + Duration::from_secs(180);
    while Instant::now() < deadline {
        for (i, c) in clients.iter_mut().enumerate() {
            while let Some(msg) = c.try_recv() {
                views[i].apply(&msg);
                frames += 1;
            }
        }
        if views.iter().all(|v| v.tick > target) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(2)).await;
    }
    assert!(
        views.iter().all(|v| v.tick > target),
        "世界 tick 应推进过进场锚 +2000（锚 {}，实际 {}）",
        info.entry_tick,
        views[0].tick
    );

    // 世界读面验收（拍间短暂加锁，ADR-0010 D 借用纪律）
    let t1 = snapshot_heroes(&info);
    let mut report = String::new();
    let (mut alive, mut max_moved) = (0u32, 0.0f32);
    for (slot, id, x1, y1) in &t1 {
        // 死亡/已移除占位不参与位移与存活计数（复活换 id——轨迹按同 id 配对）
        if *id == u32::MAX {
            report.push_str(&format!("\n  槽{slot}: t1 时不在场（死亡/已移除）"));
            continue;
        }
        alive += 1;
        let Some((_, _, x0, y0)) = t0.iter().find(|(s, i, _, _)| s == slot && i == id) else {
            report.push_str(&format!(
                "\n  槽{slot} #{id}: t0 后新 id（复活）——本轮不计位移"
            ));
            continue;
        };
        let (dx, dy) = (*x1 - *x0, *y1 - *y0);
        let moved = (dx * dx + dy * dy).sqrt();
        max_moved = max_moved.max(moved);
        report.push_str(&format!(
            "\n  槽{slot} #{id}: ({x0:.0},{y0:.0})->({x1:.0},{y1:.0}) 位移 {moved:.0}"
        ));
    }
    eprintln!(
        "英雄 serve e2e：entry_tick={} views tick={} 帧={} joins={} rejected={} heroes={}",
        info.entry_tick,
        views[0].tick,
        frames,
        stats.get(&stats.joins),
        stats.get(&stats.rejected_cmds),
        report
    );
    assert!(alive >= 2, "应有存活英雄（{alive}/{}）", info.heroes.len());
    assert!(
        max_moved > 500.0,
        "serve 侧英雄应真实开拔（最大位移 {max_moved:.0}）"
    );
    // 时窗内不应有终局动作：两古树原血在册
    {
        let w = info.world.lock().unwrap();
        let ancients: Vec<(String, u32)> = w
            .entities
            .iter()
            .filter(|e| e.kind == w3sim::Kind::Ancient)
            .map(|e| {
                (
                    e.unit_definition
                        .map(|d| String::from_utf8_lossy(&d.type_id.to_be_bytes()).to_string())
                        .unwrap_or_default(),
                    e.hp,
                )
            })
            .collect();
        assert_eq!(ancients.len(), 2, "两古树应在册：{ancients:?}");
        assert!(
            ancients.iter().all(|(_, hp)| *hp == 4250),
            "时窗内古树不应受击：{ancients:?}"
        );
    }
    assert_eq!(stats.get(&stats.rejected_cmds), 0, "无客户端命令不应有硬拒");
    h.abort();
}

/// 世界读面快照：逐进场英雄 (槽, 世界 id, x, y)；死亡/已移除以 id=u32::MAX
/// 占位（复活换 id，占位仅作轨迹报告——存活计数只认真 id）
fn snapshot_heroes(info: &w3cli::serve::ScriptedServeInfo) -> Vec<(u8, u32, f32, f32)> {
    let w = info.world.lock().unwrap();
    info.heroes
        .iter()
        .map(|(slot, id)| match w.entity(*id).filter(|e| e.is_alive()) {
            Some(e) => (*slot, *id, e.x, e.y),
            None => (*slot, u32::MAX, 0.0, 0.0),
        })
        .collect()
}
