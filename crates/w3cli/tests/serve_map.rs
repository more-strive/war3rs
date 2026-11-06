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
use w3net::Server;
use w3proto::ClientView;

const MAP: &str = "../../testdata/DotA v6.83d.w3x";
const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";

/// scripted 5v5 对局的 Match 槽位数。原写 `w3net::SLOT_COUNT`——199 组局
/// 刀把传输容量 10→12 后 serve 侧 `scripted_match` 仍是 5v5 十槽，第
/// 11/12 客户端撞「哑座收口」如实拒（连上即断）；serve 换装 12 槽归组局
/// 后续刀，本测试面钉回「真图 5v5 十人」语义（tenhumans 同款本地常量）
const MATCH_PLAYERS: usize = 10;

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
    for i in 0..MATCH_PLAYERS {
        let c = Client::connect(&addr_s, &format!("watcher{i}"))
            .await
            .unwrap_or_else(|e| panic!("第 {i} 个客户端应连上：{e:?}"));
        clients.push(c);
    }
    assert_eq!(
        stats.get(&stats.joins),
        MATCH_PLAYERS as u64,
        "10 客户端入座"
    );

    // 收帧 + 记录世界 tick 轨迹（脚本泵推进的证据在帧的 tick 字段上）
    let mut views: Vec<ClientView> = (0..MATCH_PLAYERS).map(|_| ClientView::new()).collect();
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
    assert_eq!(info.heroes.len(), 10, "每个网络座位须有脚本创建的英雄");
    {
        let world = info.world.lock().unwrap();
        for (player, id) in &info.heroes {
            let e = world.entity(*id).expect("进场英雄仍在场");
            assert_eq!((e.owner, e.team), (Some(*player), player / 5));
            assert!(
                e.unit_definition
                    .is_some_and(|d| d.base.class.is_some_and(|c| c.is_hero)),
                "#{id} 必须为目录英雄，禁止用普通单位替代"
            );
        }
    }
    // t0 位移基准在回执后立刻取（组装刚完成、英雄刚进场）：serve 是快进
    // 节奏（bind_tuned 5ms×20 tick），等客户端入座再采样会错过进场段
    let t0 = snapshot_heroes(&info);

    // 10 客户端连入（组装已完，入座即计）
    let mut clients = Vec::new();
    for i in 0..MATCH_PLAYERS {
        let c = Client::connect(&addr_s, &format!("player{i}"))
            .await
            .unwrap_or_else(|e| panic!("第 {i} 个客户端应连上：{e:?}"));
        clients.push(c);
    }
    assert_eq!(
        stats.get(&stats.joins),
        MATCH_PLAYERS as u64,
        "10 客户端入座"
    );

    // 快进收帧：等所有视图过进场锚 +2000（+80s 游戏时；85 刀直泵 3000
    // tick 位移 >1000——位移断言取保守档 >500）
    let mut views: Vec<ClientView> = (0..MATCH_PLAYERS).map(|_| ClientView::new()).collect();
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

/// M5 DoD 收口 e2e（第九十一刀，**四件套同局**）：10 玩家 + 2 观察位在
/// 6.83d 脚本世界的 serve 上陪打**完整一局到 GameOver over TCP**。
///
/// 四件在同一会话内同时过：
/// 1. **10 人 + 观察位整局**——12 端 GameOver 一致 + 败方古树归零
///    （88 刀桥线 GameOver @10 分钟游戏时的 serve 形态）；
/// 2. **命令延迟**——玩家 bot 对己方英雄发 Move 令（91 刀 owner 落位后
///    所有权闸放行），`w3game::LatencyLog` 口径 = 点击→首个可能生效帧；
///    localhost 只锁 sane 形状（count ≥ 1、max < 5s），≤150ms 绝对值归
///    真机验收（58 刀口径）；
/// 3. **同局录像**——`with_replay_dir` 落 W3RP，GameOver 后文件在册；
/// 4. **泄漏**——w3server leak 8/8 独立套件为前提门禁（本 e2e 的零硬拒
///    断言附带覆盖命令通道），不在线断言。
///
/// 墙钟预算：组装（装载 + 3240 tick 进场泵）~90s + 整局 ~12000 tick 快进
/// + 模拟步长（88 刀实测 ~15ms/tick 晚期）≈ 4-7 分钟——#[ignore] 显式跑
/// （74 刀长泵先例）：
/// `cargo test -p w3cli --test serve_map -- --ignored --nocapture`
#[tokio::test]
#[ignore = "DoD 四件套同局（墙钟可至 ~7min）——显式 --ignored 跑"]
async fn serve_map_dod_four_piece_full_game() {
    let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let map = base.join(MAP);
    let game = base.join(GAME);
    if !map.is_file() || !game.is_dir() {
        eprintln!("跳过：缺少 {} 或 {}", map.display(), game.display());
        return;
    }
    // 四件套之三：同局录像目录（tmp——留档供人工核查，测试打印路径）
    let replay_dir = std::env::temp_dir().join(format!("w3rs_dod4_{}", std::process::id()));
    std::fs::create_dir_all(&replay_dir).expect("建录像目录");

    // 组装回执经 mpsc 回送（89 刀同款闭包形状：工厂在模拟线程内执行）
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
        .with_sim(make)
        .with_replay_dir(&replay_dir);
    let addr = srv.local_addr().unwrap();
    let stats = srv.stats();
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });
    let addr_s = addr.to_string();

    let info = tokio::task::spawn_blocking(move || {
        rx.recv_timeout(Duration::from_secs(300))
            .expect("组装回执（英雄进场链完成）")
    })
    .await
    .expect("回执任务");

    // 所有权链实证（91 刀修复：spawn_script 此前恒丢 owner，脚本世界
    // 所有权闸全关）——逐进场英雄世界 owner == Some(槽)。DotA 选择圈
    // CreateUnitAtLoc(BO[x]) 带真玩家主，槽序与创建序一致（85 刀分槽）
    {
        let w = info.world.lock().unwrap();
        for (slot, id) in &info.heroes {
            if let Some(e) = w.entity(*id) {
                assert_eq!(
                    e.owner,
                    Some(*slot),
                    "英雄 #{id} 世界 owner 应为槽 {slot}（spawn_script 落位）"
                );
            }
        }
    }

    // 四件套之一：10 玩家 + 2 观察位（3.10 观察位池 10..=13）
    let mut clients = Vec::new();
    for i in 0..MATCH_PLAYERS {
        let c = Client::connect(&addr_s, &format!("player{i}"))
            .await
            .unwrap_or_else(|e| panic!("玩家 {i} 应连上：{e:?}"));
        clients.push(c);
    }
    for i in 0..2u8 {
        let c = Client::connect_spectate(&addr_s, &format!("spec{i}"))
            .await
            .unwrap_or_else(|e| panic!("观察位 {i} 应连上：{e:?}"));
        clients.push(c);
    }
    assert_eq!(stats.get(&stats.joins), 12, "10 玩家 + 2 观察位入局");

    let mut views: Vec<ClientView> = (0..12).map(|_| ClientView::new()).collect();
    let mut frames = 0u64;
    // 四件套之二：命令延迟账本（58 刀口径）
    let mut latency = w3game::LatencyLog::default();

    // 阶段一：12 端都过进场锚（观察位同享帧流——无雾全量）
    let anchor = info.entry_tick + 40;
    let deadline = Instant::now() + Duration::from_secs(120);
    while Instant::now() < deadline {
        for (i, c) in clients.iter_mut().enumerate() {
            while let Some(msg) = c.try_recv() {
                views[i].apply(&msg);
                frames += 1;
            }
        }
        if views.iter().all(|v| v.tick > anchor) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(2)).await;
    }
    assert!(
        views.iter().all(|v| v.tick > anchor),
        "12 端应都过进场锚 {anchor}（实际首端 {} 尾端 {}）",
        views[0].tick,
        views[11].tick
    );

    // 阶段二：命令与延迟——玩家 i 对己方英雄发 Move（近旁点；AI 20 tick
    // 内重摆姿态，对整局走向零干预）。进场即发：英雄在场且尚未首死，
    // 所有权闸按 91 刀落位放行（拒令会计入 rejected——断言零硬拒兜底）
    let mut sent = 0usize;
    for (i, c) in clients[..MATCH_PLAYERS].iter().enumerate() {
        let Some((_, id)) = info.heroes.iter().find(|(s, _)| *s as usize == i) else {
            continue;
        };
        let pos = {
            let w = info.world.lock().unwrap();
            w.entity(*id).filter(|e| e.is_alive()).map(|e| (e.x, e.y))
        };
        let Some((x, y)) = pos else { continue };
        let ack = views[i].tick;
        c.send_orders(
            ack,
            &[w3proto::Order::Move {
                unit: *id,
                x: w3proto::quant::encode_pos(x + 64.0),
                y: w3proto::quant::encode_pos(y),
            }],
        )
        .await
        .expect("发令");
        latency.note_send(ack);
        sent += 1;
    }
    assert!(sent >= 2, "两队都应有 bot 发令（实际 {sent}）");

    // 阶段三：陪打到 GameOver——12 端全部收到终局
    let deadline = Instant::now() + Duration::from_secs(8 * 60);
    loop {
        for (i, c) in clients.iter_mut().enumerate() {
            while let Some(msg) = c.try_recv() {
                views[i].apply(&msg);
                frames += 1;
            }
            // 发令者的视图过 ack 即结算（58 刀：帧号 > ack 严格大于）
            if i < MATCH_PLAYERS {
                latency.note_frame(views[i].tick);
            }
        }
        if views.iter().all(|v| v.winner.is_some()) {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "8 分钟墙钟内应到 GameOver（views tick {}）",
            views[0].tick
        );
        tokio::time::sleep(Duration::from_millis(5)).await;
    }

    // —— 四件套之一断言：整局终局 12 端一致 ——
    let winners: Vec<Option<u8>> = views.iter().map(|v| v.winner).collect();
    let first = winners[0];
    assert!(first.is_some(), "应有胜者");
    assert!(
        winners.iter().all(|w| *w == first),
        "12 端 GameOver 应一致：{winners:?}"
    );
    let winner = first.unwrap();
    // 世界读面：在册古树全在胜者方（败方古树已拆——死亡即 despawn）
    {
        let w = info.world.lock().unwrap();
        let alive: Vec<(u8, u32)> = w
            .entities
            .iter()
            .filter(|e| e.is_alive() && e.kind == w3sim::Kind::Ancient)
            .map(|e| (e.team, e.hp))
            .collect();
        assert!(
            alive.iter().all(|(t, _)| *t == winner),
            "存活古树应全在胜者 {winner} 方：{alive:?}"
        );
    }
    // —— 四件套之二断言：延迟 sane 形状 ——
    let report = latency.report();
    assert!(report.count >= 1, "应有已结算延迟样本（发令 {sent} 批）");
    assert!(
        report.max < Duration::from_secs(5),
        "localhost 延迟 sane 界（58 刀口径）：max {:?}",
        report.max
    );
    // —— 命令通道干净：零硬拒 ——
    assert_eq!(
        stats.get(&stats.rejected_cmds),
        0,
        "10 bot 对己方英雄的 Move 不应被拒"
    );
    // —— 四件套之三断言：同局录像落盘 ——
    h.abort();
    tokio::time::sleep(Duration::from_millis(300)).await;
    let replays: Vec<_> = std::fs::read_dir(&replay_dir)
        .expect("录像目录在册")
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().is_some_and(|x| x == "w3r"))
        .map(|e| e.path())
        .collect();
    assert!(
        replays
            .iter()
            .any(|p| p.metadata().is_ok_and(|m| m.len() > 0)),
        "GameOver 后应有非空 W3R 录像落盘：{}",
        replay_dir.display()
    );

    eprintln!(
        "DoD 四件套同局：winner={winner} 帧={frames} joins={} rejected={} \
         延迟 count={} mean={:?} p50={:?} max={:?} 录像={}",
        stats.get(&stats.joins),
        stats.get(&stats.rejected_cmds),
        report.count,
        report.mean,
        report.p50,
        report.max,
        replay_dir.display()
    );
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

/// M5 DoD 余量收口 e2e（第九十九刀）：真图整局落盘的 .w3r **精确重放对拍**。
/// 93 刀四件套已证「同局 .w3r 落盘 + 两跑同终局哈希」；本测试补最后一条腿：
/// 落盘录像在**无网络**侧由组装链重建世界、按录像命令流同径重放
/// （`w3cli::replay::replay_scripted`：submit_seq 走与实况同一道受理闸、
/// 逐拍 Match::tick、逐检查点比对世界哈希），终局哈希与胜者必须与录像一致
/// ——「网络→模拟」链路无污染的最终自证。
///
/// 阶段一：TCP serve 整局（10 bot 陪打到 GameOver → .w3r 落盘，93 刀编排
/// 的最小观测版）；阶段二：读回录像 → 断言 Setup::ScriptedDota（99 刀起
/// 的如实标记）→ `replay_scripted`（重新组装 ~90s + 整局重放）→ 对拍。
/// 墙钟 ≈ 6-10 分钟——#[ignore] 显式跑（74/93 刀先例）：
/// `cargo test -p w3cli --test serve_map -- --ignored --nocapture`
#[tokio::test]
#[ignore = "DoD 重放对拍（TCP 整局 + 无网络重放两遍，墙钟可至 ~10min）——显式 --ignored 跑"]
async fn dod_replay_parity_full_game() {
    let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let map = base.join(MAP);
    let game = base.join(GAME);
    if !map.is_file() || !game.is_dir() {
        eprintln!("跳过：缺少 {} 或 {}", map.display(), game.display());
        return;
    }
    let replay_dir = std::env::temp_dir().join(format!("w3rs_dodrp_{}", std::process::id()));
    std::fs::remove_dir_all(&replay_dir).ok();
    std::fs::create_dir_all(&replay_dir).expect("建录像目录");

    // —— 阶段一：TCP 整局落盘（93 刀四件套同款闭包形状，观测砍到最小）——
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
        .with_sim(make)
        .with_replay_dir(&replay_dir);
    let addr = srv.local_addr().unwrap();
    let stats = srv.stats();
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });
    let addr_s = addr.to_string();

    let info = tokio::task::spawn_blocking(move || {
        rx.recv_timeout(Duration::from_secs(300))
            .expect("组装回执（英雄进场链完成）")
    })
    .await
    .expect("回执任务");

    let mut clients = Vec::new();
    for i in 0..MATCH_PLAYERS {
        let c = Client::connect(&addr_s, &format!("player{i}"))
            .await
            .unwrap_or_else(|e| panic!("玩家 {i} 应连上：{e:?}"));
        clients.push(c);
    }
    assert_eq!(
        stats.get(&stats.joins),
        MATCH_PLAYERS as u64,
        "10 客户端入座"
    );

    // 过进场锚 + 各发一 Move（录像里要有真命令：所有权闸放行 = 93 刀落位）
    let mut views: Vec<ClientView> = (0..MATCH_PLAYERS).map(|_| ClientView::new()).collect();
    let anchor = info.entry_tick + 40;
    let deadline = Instant::now() + Duration::from_secs(120);
    while Instant::now() < deadline {
        for (i, c) in clients.iter_mut().enumerate() {
            while let Some(msg) = c.try_recv() {
                views[i].apply(&msg);
            }
        }
        if views.iter().all(|v| v.tick > anchor) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(2)).await;
    }
    assert!(
        views.iter().all(|v| v.tick > anchor),
        "10 端应都过进场锚 {anchor}（实际 {}）",
        views[0].tick
    );
    let mut sent = 0usize;
    for (i, c) in clients.iter_mut().enumerate() {
        let Some((_, id)) = info.heroes.iter().find(|(s, _)| *s as usize == i) else {
            continue;
        };
        let pos = {
            let w = info.world.lock().unwrap();
            w.entity(*id).filter(|e| e.is_alive()).map(|e| (e.x, e.y))
        };
        let Some((x, y)) = pos else { continue };
        let ack = views[i].tick;
        c.send_orders(
            ack,
            &[w3proto::Order::Move {
                unit: *id,
                x: w3proto::quant::encode_pos(x + 64.0),
                y: w3proto::quant::encode_pos(y),
            }],
        )
        .await
        .expect("发令");
        sent += 1;
    }
    assert!(sent >= 2, "两队都应有 bot 发令（实际 {sent}）");

    // 陪打到 GameOver（观察位不进录像，本测试不需要）
    let deadline = Instant::now() + Duration::from_secs(8 * 60);
    loop {
        for (i, c) in clients.iter_mut().enumerate() {
            while let Some(msg) = c.try_recv() {
                views[i].apply(&msg);
            }
        }
        if views.iter().all(|v: &ClientView| v.winner.is_some()) {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "8 分钟墙钟内应到 GameOver（views tick {}）",
            views[0].tick
        );
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    let live_winner = views[0].winner;
    assert_eq!(
        stats.get(&stats.rejected_cmds),
        0,
        "10 bot 对己方英雄的 Move 不应被拒"
    );
    h.abort();
    tokio::time::sleep(Duration::from_millis(300)).await;
    let replay_path = std::fs::read_dir(&replay_dir)
        .expect("录像目录在册")
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .find(|p| p.extension().is_some_and(|x| x == "w3r"))
        .expect("GameOver 后应有 W3R 录像落盘");

    // —— 阶段二：无网络重放对拍（组装链重建 + 命令流同径重放）——
    // serve 已 abort、连接已断：同步长跑只是占住测试线程，无任务饿死面
    let r = w3replay::Replay::open(&replay_path).expect("落盘录像应能解码");
    assert_eq!(
        r.setup,
        w3replay::Setup::ScriptedDota,
        "真图局录像应带脚本局标记（99 刀起如实导出）"
    );
    let (end_tick, end_winner, end_hash) = r.end().expect("录像应有终局记录");
    assert_eq!(end_winner, live_winner, "录像终局与实况一致（前提校验）");
    let started = Instant::now();
    let pb = w3cli::replay::replay_scripted(&r, &map, &game)
        .expect("真图局录像应从组装链精确重放（分叉/拒令即失败信息本身）");
    assert_eq!(pb.final_hash, end_hash, "重放终局哈希必须与录像一致");
    assert_eq!(pb.winner, end_winner, "重放胜者必须与录像一致");
    assert_eq!(pb.tick, end_tick, "重放终局 tick 必须与录像一致");
    assert!(
        pb.orders >= sent as u64,
        "录像命令都应被重放（{}）",
        pb.orders
    );
    assert!(
        pb.checkpoints > 10,
        "检查点应逐个比对（实际 {}）",
        pb.checkpoints
    );
    eprintln!(
        "DoD 重放对拍：组装锚 {} → 终局 tick {}，命令 {} / 检查点 {} 全过，\
         终局哈希 {:#018x}，胜者 {}（重放侧 {:.0}s，录像 {}）",
        pb.start_tick,
        pb.tick,
        pb.orders,
        pb.checkpoints,
        pb.final_hash,
        end_winner.unwrap_or(u8::MAX),
        started.elapsed().as_secs_f64(),
        replay_path.display()
    );
    std::fs::remove_dir_all(&replay_dir).ok();
}

/// 169 刀验收台账·真图冒烟：`serve --map`（脚本泵路径）+ `--ledger` 并跑，
/// 台账在真图对局上的事件族核验——J×10 入座 / C 逐令（一令一行）/ K
/// 未来 ack 门 / F 周期帧账（含 flush 落盘）。O 行属终局，本窗口不要求。
/// 语料缺席跳过（同文件先例）。
#[tokio::test]
async fn serve_map_ledger_records_scripted_flow() {
    let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let map = base.join(MAP);
    let game = base.join(GAME);
    if !map.is_file() || !game.is_dir() {
        eprintln!("跳过：缺少 {} 或 {}", map.display(), game.display());
        return;
    }
    let dir = std::env::temp_dir().join(format!("w3cli-ledger-smoke-{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    let make: Box<dyn FnOnce() -> w3server::Match + Send> = {
        let (map, game) = (map.clone(), game.clone());
        Box::new(move || match w3cli::serve::scripted_match(&map, &game) {
            Ok(Some(m)) => m,
            Ok(None) => panic!("地图不存在：{}", map.display()),
            Err(e) => panic!("脚本对局组装失败：{e}"),
        })
    };
    let srv = Server::bind_tuned("127.0.0.1:0", 5, 20)
        .await
        .unwrap()
        .with_sim(make)
        .with_ledger_dir(&dir);
    let addr = srv.local_addr().unwrap();
    let addr_s = addr.to_string();
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });

    let mut clients = Vec::new();
    for i in 0..MATCH_PLAYERS {
        let c = Client::connect(&addr_s, &format!("led{i}"))
            .await
            .unwrap_or_else(|e| panic!("第 {i} 个客户端应连上：{e:?}"));
        clients.push(c);
    }
    // 两条令：正常令（C 行）与未来 ack（K 门行——门内即弃，不产生 C 行，
    // K 行即其记录）；受理结果不做断言（选人期英雄未生，Stop 撞
    // NoSuchUnit 属正常 R/A 族证据）
    let hero = clients[0].hero;
    clients[0]
        .send_orders(0, &[w3proto::Order::Stop { unit: hero }])
        .await
        .unwrap();
    clients[0]
        .send_orders(999_999, &[w3proto::Order::Stop { unit: hero }])
        .await
        .unwrap();

    // 收帧到 tick > 400：至少一个 F 周期（200 tick）已写出并冲刷
    let mut views: Vec<ClientView> = (0..MATCH_PLAYERS).map(|_| ClientView::new()).collect();
    let deadline = Instant::now() + Duration::from_secs(60);
    while Instant::now() < deadline {
        for (i, c) in clients.iter_mut().enumerate() {
            while let Some(msg) = c.try_recv() {
                views[i].apply(&msg);
            }
        }
        if views.iter().all(|v| v.tick > 400) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(2)).await;
    }
    drop(clients);
    h.abort();

    // 台账随 F 行周期冲刷落盘；短暂重试覆盖冲刷时差
    let path = dir.join("ledger.tsv");
    let mut text = String::new();
    for _ in 0..50 {
        if let Ok(s) = std::fs::read_to_string(&path) {
            if s.contains("\nF\t") {
                text = s;
                break;
            }
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(
        !text.is_empty(),
        "台账应写出并含 F 帧账行：{}",
        path.display()
    );
    let sum = w3cli::ledger::summarize(&text);
    assert_eq!(sum.joins.len(), MATCH_PLAYERS, "十客户端各一行 J：{text}");
    let cmds: u64 = sum.cmds.values().sum();
    assert!(cmds >= 1, "正常令应留 C 行（实际 {cmds}）：{text}");
    assert!(
        sum.rejects.get(&'K').is_some_and(|m| !m.is_empty()),
        "未来 ack 应留 K 行：{text}"
    );
    assert_eq!(sum.unknown_lines, 0, "事件族应全部识别：{text}");
    eprintln!(
        "真图台账冒烟：{} 条令 / 拒绝 {:?} / 帧账 {:?}",
        cmds, sum.rejects, sum.frames
    );
    std::fs::remove_dir_all(&dir).ok();
}

/// 真人聊天链 e2e（第一百七十三刀）：**裸组装**（`scripted_match_raw`——
/// 无 `-ap` 注入、无辅助），模式选择完全交给真人聊天：10 真客户端各发
/// 一条 `-ap`（网络座位 → 原生槽 → VM 聊天触发器），DotA 脚本应点亮
/// 英雄选择圈（世界实体数跳升 ≥10）。这是「默认链仍注入 -ap，尚非
/// 完整真人基线」收口刀的第一腿。语料缺席跳过（同文件先例）。
#[tokio::test]
async fn real_client_chat_triggers_mode_selection() {
    let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let map = base.join(MAP);
    let game = base.join(GAME);
    if !map.is_file() || !game.is_dir() {
        eprintln!("跳过：缺少 {} 或 {}", map.display(), game.display());
        return;
    }
    let (tx, rx) = std::sync::mpsc::channel::<w3cli::serve::ScriptedServeInfo>();
    let make: Box<dyn FnOnce() -> w3server::Match + Send> = {
        let (map, game) = (map.clone(), game.clone());
        Box::new(
            move || match w3cli::serve::scripted_match_raw(&map, &game) {
                Ok(Some((m, info))) => {
                    let _ = tx.send(info);
                    m
                }
                Ok(None) => panic!("地图不存在：{}", map.display()),
                Err(e) => panic!("裸组装失败：{e}"),
            },
        )
    };
    let srv = Server::bind_tuned("127.0.0.1:0", 5, 20)
        .await
        .unwrap()
        .with_sim(make);
    let addr = srv.local_addr().unwrap();
    let addr_s = addr.to_string();
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });

    let mut clients = Vec::new();
    for i in 0..MATCH_PLAYERS {
        let c = Client::connect(&addr_s, &format!("chatty{i}"))
            .await
            .unwrap_or_else(|e| panic!("第 {i} 个客户端应连上：{e:?}"));
        clients.push(c);
    }
    // 等组装回执（世界句柄）+ 聊天触发器注册（0.01s 计时器 ≈ 2 tick——
    // 快进下瞬间），随后取基线实体数
    let info = rx
        .recv_timeout(Duration::from_secs(60))
        .expect("组装回执应送达");
    tokio::time::sleep(Duration::from_millis(300)).await;
    let ents0 = {
        let w = info.world.lock().unwrap();
        w.entities.len()
    };

    // 真人聊天：全座位各发一条 -ap（ack=0 与任意服务端 tick 相容）
    for c in &clients {
        c.chat(0, "-ap").await.expect("聊天应发出");
    }

    // 等选择圈出现：脚本收到 -ap → WS2 即刻 CreateUnitAtLoc×10 选圈单位
    let deadline = Instant::now() + Duration::from_secs(60);
    let mut ents = ents0;
    while Instant::now() < deadline {
        ents = {
            let w = info.world.lock().unwrap();
            w.entities.len()
        };
        if ents >= ents0 + 10 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    drop(clients);
    h.abort();
    assert!(
        ents >= ents0 + 10,
        "真人 -ap 应点亮选择圈（实体 {ents0} → {ents}，期望 +10）"
    );
    eprintln!(
        "真人聊天 e2e：-ap 经 Client::chat → Pump::chat → VM，选圈 +{} 实体（{ents0} → {ents}）",
        ents - ents0
    );
}

/// 真人进场链 e2e（第一百七十五刀）：acceptance 真人链第 4 条地基——
/// **零宿主注入**的完整进场：裸组装（无 `-ap` 注入/无辅助/AI 关）+ 10 真
/// 客户端自己打 `-ap`（模式）→ 门开后自己打 `-random`（选人）→ 脚本
/// 出生英雄 owner 落到各网络座位 → 真人令（Move）过所有权闸且真实生效。
/// 173 刀的聊天链 + b26dda5 的槽位映射在此合流验收。
#[tokio::test]
async fn real_clients_chat_entry_chain() {
    let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let map = base.join(MAP);
    let game = base.join(GAME);
    if !map.is_file() || !game.is_dir() {
        eprintln!("跳过：缺少 {} 或 {}", map.display(), game.display());
        return;
    }
    let (tx, rx) = std::sync::mpsc::channel::<w3cli::serve::ScriptedServeInfo>();
    let make: Box<dyn FnOnce() -> w3server::Match + Send> = {
        let (map, game) = (map.clone(), game.clone());
        Box::new(
            move || match w3cli::serve::scripted_match_raw(&map, &game) {
                Ok(Some((m, info))) => {
                    let _ = tx.send(info);
                    m
                }
                Ok(None) => panic!("地图不存在：{}", map.display()),
                Err(e) => panic!("裸组装失败：{e}"),
            },
        )
    };
    let srv = Server::bind_tuned("127.0.0.1:0", 5, 20)
        .await
        .unwrap()
        .with_sim(make);
    let addr = srv.local_addr().unwrap();
    let stats = srv.stats();
    let addr_s = addr.to_string();
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });

    let mut clients = Vec::new();
    for i in 0..MATCH_PLAYERS {
        let c = Client::connect(&addr_s, &format!("real{i}"))
            .await
            .unwrap_or_else(|e| panic!("第 {i} 个客户端应连上：{e:?}"));
        clients.push(c);
    }
    let info = rx
        .recv_timeout(Duration::from_secs(60))
        .expect("组装回执应送达");

    // ① 模式：全座位真人 -ap → 选择圈点亮
    for c in &clients {
        c.chat(0, "-ap").await.expect("-ap 应发出");
    }
    let ents0 = info.world.lock().unwrap().entities.len();
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let n = info.world.lock().unwrap().entities.len();
        if n >= ents0 + 10 || Instant::now() > deadline {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let ents_circle = info.world.lock().unwrap().entities.len();
    assert!(
        ents_circle >= ents0 + 10,
        "真人 -ap 应点亮选择圈（{ents0} → {ents_circle}）"
    );

    // ② 选人：等 RI2 门开（初始化后 14s = 280 tick，留余量）再发 -random
    loop {
        if info.world.lock().unwrap().tick >= 350 || Instant::now() > deadline {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    for c in &clients {
        c.chat(0, "-random").await.expect("-random 应发出");
    }

    // ③ 等脚本出生英雄：每网络座位一只有目录英雄标记的存活单位
    let hero_of = |seat: u8| -> Option<(u32, f32, f32)> {
        let w = info.world.lock().unwrap();
        w.entities.iter().find_map(|e| {
            (e.is_alive()
                && e.owner == Some(seat)
                && e.unit_definition
                    .is_some_and(|d| d.base.class.is_some_and(|c| c.is_hero)))
            .then_some((e.id, e.x, e.y))
        })
    };
    loop {
        let ready = (0..MATCH_PLAYERS as u8).all(|s| hero_of(s).is_some());
        if ready || Instant::now() > deadline {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let mut heroes = Vec::new();
    for seat in 0..MATCH_PLAYERS as u8 {
        let Some(h) = hero_of(seat) else {
            panic!("座位 {seat} 应有一只真人 -random 出的英雄");
        };
        heroes.push(h);
    }

    // ④ 真人令：各自 Move 自己的英雄（+64, +64——所有权闸 + 生效验证）
    for (i, c) in clients.iter().enumerate() {
        let (_, x, y) = heroes[i];
        c.send_orders(
            0,
            &[w3proto::Order::Move {
                unit: heroes[i].0,
                x: (x + 64.0) as i16,
                y: (y + 64.0) as i16,
            }],
        )
        .await
        .expect("真人令应发出");
    }
    // 等令生效（快进下几十 tick 即可；留余量到 1s 墙）
    tokio::time::sleep(Duration::from_millis(1000)).await;
    let moved = (0..MATCH_PLAYERS)
        .filter(|&i| {
            let (_, x0, y0) = heroes[i];
            let w = info.world.lock().unwrap();
            w.entity(heroes[i].0)
                .is_some_and(|e| (e.x - x0).abs() > 8.0 || (e.y - y0).abs() > 8.0)
        })
        .count();
    let rejects = stats.get(&stats.rejected_cmds);
    drop(clients);
    h.abort();
    assert_eq!(rejects, 0, "真人令不应有硬拒（hero owner=座位）");
    assert!(
        moved >= MATCH_PLAYERS - 1,
        "真人 Move 应真实生效（{moved}/{MATCH_PLAYERS} 英雄位移）"
    );
    eprintln!(
        "真人进场链：-ap(真) → -random(真) → 十英雄落座 → 真人令生效 {moved}/{MATCH_PLAYERS}，硬拒 {rejects}"
    );
}
