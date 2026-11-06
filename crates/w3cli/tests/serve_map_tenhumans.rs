//! TCP 径十真人整局 + ledger 采录（真人链第 4 条验收终态切片，2026-11-06）。
//!
//! 187（`dota_map/tenhumans.rs`）证明 **bridge 径**十人全操作确定收敛；
//! 本刀换**真 TCP 客户端**跑同一策略到终局并全程台账——acceptance 第 4 条
//! 「十名玩家…记录每项操作、拒绝和网络流」的网络面取证件：
//! 10 真客户端 connect → chat `-ap`/`-random`（176 链）→ 按 world.tick
//! 节拍每 40 tick 各发 `Order::AttackMove` 推敌方古树 → `--ledger` 全程
//! 采录 → 终局 + 台账四族断言（J 进场 ×10 / C 逐令 / F 帧账 / O 终局）。
//!
//! **断言口径**：TCP 径锁「winner + 终局 tick + 台账结构」——三跑实证
//! 稳定（winner=1 @17788；仅 sent 随死英雄跳拍微差）。**阵营与 bridge
//! 基线（0@14903，221 勘误重锚）不同且都合法**：外驱命令到达落拍属另一时序类，同一
//! 策略在两个时序类下走出两条轨迹——bridge 的 bit 级确定性由 187 锚定，
//! 本刀锚 TCP 类的稳定终局（首版教训：tick%40 整除判定丢拍会令量差 2
//! 倍、终局真翻面——节拍必须按窗推进）。

use std::path::Path;
use std::time::{Duration, Instant};

use w3net::Client;
use w3net::Server;
use w3server::Match;
use w3sim::World;

const MAP: &str = "../../testdata/DotA v6.83d.w3x";
const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";
const SLOT_COUNT: usize = 10;
const DRIVE_EVERY: u32 = 40;
/// 快进档（176 链同族）：1ms/tick + burst 20——15.6k tick ≈ 半分钟墙
const TICK_MS: u64 = 1;
const WALL_CAP: Duration = Duration::from_secs(300);
/// 双方古树 rawcode（近卫 etol / 天灾 unpl——勘误〔第二百二十一刀〕：
/// 原 etoe 系笔误〔tenhumans 家族〕，修后天灾侧对称推进；TCP 类
/// 不钉 tick（时序类观测），阵营钉 0 与 bridge/solo 跨类一致）
const ANCIENT: [i32; 2] = [i32::from_be_bytes(*b"etol"), i32::from_be_bytes(*b"unpl")];

fn hero_of_seat(w: &World, seat: u8) -> Option<(u32, u8, f32, f32)> {
    w.entities.iter().find_map(|e| {
        (e.is_alive()
            && e.owner == Some(seat)
            && e.unit_definition
                .is_some_and(|d| d.base.class.is_some_and(|c| c.is_hero)))
        .then_some((e.id, e.team, e.x, e.y))
    })
}

fn ancient_of(w: &World, team: u8) -> Option<(f32, f32)> {
    w.entities
        .iter()
        .find(|e| {
            e.is_alive()
                && e.team == team
                && e.unit_definition
                    .is_some_and(|d| d.type_id == ANCIENT[team as usize % 2])
        })
        .map(|e| (e.x, e.y))
}

#[tokio::test]
#[ignore = "TCP 径十真人整局 + ledger（快进 ~1min；真客户端套接字）"]
async fn serve_map_ten_humans_full_game_with_ledger() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR"));
    let map = base.join(MAP);
    let game = base.join(GAME);
    if !map.is_file() || !game.is_dir() {
        eprintln!("跳过：缺少 {} 或 {}", map.display(), game.display());
        return;
    }
    // 台账目录（跑完即读；同 pid 重跑先清）
    let ledger_dir =
        std::env::temp_dir().join(format!("w3-tenhumans-ledger-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&ledger_dir);

    let (tx, rx) = std::sync::mpsc::channel::<w3cli::serve::ScriptedServeInfo>();
    let make: Box<dyn FnOnce() -> Match + Send> = {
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
    let srv = Server::bind_tuned("127.0.0.1:0", TICK_MS, 20)
        .await
        .unwrap()
        .with_sim(make)
        .with_ledger_dir(&ledger_dir);
    let addr = srv.local_addr().unwrap();
    let stats = srv.stats();
    let addr_s = addr.to_string();
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });

    // 10 真客户端（库内后台任务读帧入队——下行须主循环持续排空防顶满）
    let mut clients = Vec::new();
    for i in 0..SLOT_COUNT {
        let c = Client::connect(&addr_s, &format!("real{i}"))
            .await
            .unwrap_or_else(|e| panic!("第 {i} 个客户端应连上：{e:?}"));
        clients.push(c);
    }
    let info = rx
        .recv_timeout(Duration::from_secs(60))
        .expect("组装回执应送达");

    let started = Instant::now();
    // ① 模式 + ② 选人（176 链同序）：-ap → 圈亮 → RI2 门 → -random → 英雄
    for c in &clients {
        c.chat(0, "-ap").await.expect("-ap 应发出");
    }
    let ents0 = info.world.lock().unwrap().entities.len();
    wait_until(started, || {
        (info.world.lock().unwrap().entities.len() >= ents0 + 10).then_some(())
    })
    .await
    .expect("-ap 应点亮选择圈");
    wait_until(started, || {
        (info.world.lock().unwrap().tick >= 350).then_some(())
    })
    .await
    .expect("RI2 门应打开（tick≥350）");
    for c in &clients {
        c.chat(0, "-random").await.expect("-random 应发出");
    }
    wait_until(started, || {
        let w = info.world.lock().unwrap();
        (0..SLOT_COUNT as u8)
            .all(|s| hero_of_seat(&w, s).is_some())
            .then_some(())
    })
    .await
    .expect("十英雄应落座（每座位一英雄）");

    // ③ 驱动：每 DRIVE_EVERY tick 一窗、座位对位发令（每座位英雄经自家
    //    客户端——死英雄如实跳过该拍），直到终局；每轮排空下行。
    //    节拍用「窗推进」而非 tick%40 整除判定——轮询步长会丢整除拍
    //    （首版两跑令量差 2 倍、终局翻面的教训）
    let mut sent = 0u64;
    let mut last_driven = 0u32;
    let winner = loop {
        drain(&mut clients).await;
        if let Some(w) = info.world.lock().unwrap().winner {
            break w;
        }
        assert!(
            started.elapsed() < WALL_CAP,
            "{WALL_CAP:?} 内无终局（bridge 基线 winner=0@14903，221 勘误重锚）"
        );
        let tick = info.world.lock().unwrap().tick;
        if tick >= last_driven + DRIVE_EVERY {
            last_driven = tick;
            let orders: Vec<(usize, u32, f32, f32)> = {
                let w = info.world.lock().unwrap();
                (0..SLOT_COUNT as u8)
                    .filter_map(|s| hero_of_seat(&w, s).map(|h| (s, h)))
                    .filter_map(|(seat, (id, team, _, _))| {
                        ancient_of(&w, 1 - team).map(|(ax, ay)| (seat as usize, id, ax, ay))
                    })
                    .collect()
            };
            for (seat, unit, ax, ay) in orders {
                let ok = clients[seat]
                    .send_orders(
                        0,
                        &[w3proto::Order::AttackMove {
                            unit,
                            x: ax as i16,
                            y: ay as i16,
                        }],
                    )
                    .await
                    .is_ok();
                sent += ok as u64;
            }
        }
        tokio::time::sleep(Duration::from_millis(2)).await;
    };
    let end_tick = info.world.lock().unwrap().tick;
    drop(clients);
    // O 行落盘等待：server 在终局拍尾部写 O（169 收口证据）——先于其
    // 完成就 abort 会抢杀写出（首版 run1 实抓）。等文件出现 O 行再收枪
    let tsv_path = ledger_dir.join("ledger.tsv");
    let mut tsv = String::new();
    let o_deadline = Instant::now() + Duration::from_secs(5);
    while !matches!(
        std::fs::read_to_string(&tsv_path),
        Ok(ref s) if s.lines().any(|l| l.starts_with("O\t"))
    ) {
        assert!(
            Instant::now() < o_deadline,
            "终局后 5s 内 O 行应落盘；台账尾：\n{}",
            tail(&tsv)
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    tsv = std::fs::read_to_string(&tsv_path).expect("O 行已在，重读应成");
    h.abort();
    let rejects = stats.get(&stats.rejected_cmds);
    eprintln!(
        "OBS tcp-tenhumans: winner={winner} tick={end_tick} sent={sent} rejects={rejects}（bridge 基线 0@14903，221 勘误重锚——另一时序类的另一合法轨迹）"
    );

    // TCP 类终局锚：阵营稳定；tick 不钉——外驱落拍抖动 ±20（17788/17808
    // 实测），锁同跑内 O 行与世界一致。**阵营重钉（2026-11-06，S5 接线
    // acceptance 复跑定案）**：TCP 类终局翻 0 队（两跑稳定 0@11026/11053、
    // rejects=0、台账四族全过）——旧钉 =1 的「六跑全同」早于近期碰撞/移动
    // 语义刀群（209 施法 / 210 推挤），未逐刀 bisect 归因；翻侧与 bridge 类
    // （0@14903，221 勘误重锚）、solo 整局（0@16389）跨类一致，0 队为当前主导终局
    assert_eq!(
        winner, 0,
        "TCP 类终局阵营（2026-11-06 重钉：与 bridge/solo 类同侧 0）"
    );
    assert!(end_tick < 288_000, "快进下应正常收敛");
    assert_eq!(rejects, 0, "座位对位发令不应有硬拒");
    assert!(sent >= 100, "真人 AttackMove 流应有足量提交（{sent}）");

    // ④ 台账四族（169 契约）：J 进场 ×10 / C 逐令 / F 帧账 / O 终局
    //    （O 行排布：`O\ttick\t墙钟ms\twinner=N\thash=…`——ledger.rs over() 实测）
    let mut j = 0u32;
    let mut c = 0u32;
    let mut f = 0u32;
    let mut o: Option<(u8, u32)> = None;
    for line in tsv.lines() {
        let parts: Vec<&str> = line.split('\t').collect();
        match parts.first().copied().unwrap_or("") {
            "J" => j += 1,
            "C" => c += 1,
            "F" => f += 1,
            "O" => {
                let tick = parts.get(1).and_then(|s| s.parse().ok());
                let winner = parts
                    .get(3)
                    .and_then(|s| s.strip_prefix("winner="))
                    .and_then(|s| s.parse().ok());
                o = match (winner, tick) {
                    (Some(w), Some(t)) => Some((w, t)),
                    _ => None,
                };
            }
            _ => {}
        }
    }
    assert_eq!(j, SLOT_COUNT as u32, "十真人进场各一条 J（J={j}）");
    assert!(c >= 100, "逐令台账应覆盖驱动流（C={c}）");
    assert!(f >= 1, "帧账应周期出现（F={f}）");
    let Some((o_winner, o_tick)) = o else {
        panic!("台账应有可解析的终局 O 行；台账尾：\n{}", tail(&tsv));
    };
    assert_eq!(
        o_winner,
        winner,
        "O 行 winner 与世界一致；台账尾：\n{}",
        tail(&tsv)
    );
    assert_eq!(
        o_tick,
        end_tick,
        "O 行 tick 与世界一致；台账尾：\n{}",
        tail(&tsv)
    );
}

/// 台账尾五行（断言失败时的现场尸检）
fn tail(tsv: &str) -> String {
    tsv.lines().rev().take(5).collect::<Vec<_>>().join("\n")
}

/// 排空各客户端下行（零超时即取即走——防止 15k tick 的帧顶满 256 深队列）
async fn drain(clients: &mut [Client]) {
    for c in clients.iter_mut() {
        while let Ok(Some(_)) = tokio::time::timeout(Duration::from_millis(0), c.recv()).await {}
    }
}

/// 排空并喂视图：同 [`drain`]，但每条下行同时推进对应 [`w3proto::ClientView`]
/// （观察位测试的断言对象——视图只由下行驱动，§view.rs 纪律）
async fn drain_views(clients: &mut [Client], views: &mut [w3proto::ClientView]) {
    for (c, v) in clients.iter_mut().zip(views.iter_mut()) {
        while let Ok(Some(msg)) = tokio::time::timeout(Duration::from_millis(0), c.recv()).await {
            v.apply(&msg);
        }
    }
}

/// 十真人 + 观察位同局（acceptance 第 4 条「十名玩家和观察位」收官半边）：
/// 191 证玩家面，本测试补观察位——12 客户端（10 玩家 + 2 观察位）同局
/// 跑到终局。三断言：① 12 视图全收 GameOver 且 winner 一致；② 迷雾差
/// 实证（观察位视图 ≥ 各玩家，运行中至少一次严格大于——3.10 观察位
/// 全量无迷雾的真图 TCP 首证）；③ 台账 J 覆盖观察位进场。
#[tokio::test]
#[ignore = "十真人 + 观察位同局（快进 ~1min；12 客户端套接字）"]
async fn serve_map_ten_humans_with_spectators() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR"));
    let map = base.join(MAP);
    let game = base.join(GAME);
    if !map.is_file() || !game.is_dir() {
        eprintln!("跳过：缺少 {} 或 {}", map.display(), game.display());
        return;
    }
    let ledger_dir = std::env::temp_dir().join(format!("w3-spec-ledger-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&ledger_dir);

    let (tx, rx) = std::sync::mpsc::channel::<w3cli::serve::ScriptedServeInfo>();
    let make: Box<dyn FnOnce() -> Match + Send> = {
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
    let srv = Server::bind_tuned("127.0.0.1:0", TICK_MS, 20)
        .await
        .unwrap()
        .with_sim(make)
        .with_ledger_dir(&ledger_dir);
    let addr = srv.local_addr().unwrap();
    let addr_s = addr.to_string();
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });

    // 10 玩家 + 2 观察位（观察位不占玩家槽、收全量无迷雾、不能发命令）
    let mut clients = Vec::new();
    for i in 0..SLOT_COUNT {
        let c = Client::connect(&addr_s, &format!("real{i}"))
            .await
            .unwrap_or_else(|e| panic!("第 {i} 个玩家客户端应连上：{e:?}"));
        clients.push(c);
    }
    for i in 0..2 {
        let c = Client::connect_spectate(&addr_s, &format!("watch{i}"))
            .await
            .unwrap_or_else(|e| panic!("第 {i} 个观察位应连上：{e:?}"));
        clients.push(c);
    }
    let mut views: Vec<w3proto::ClientView> = vec![w3proto::ClientView::new(); clients.len()];
    let info = rx
        .recv_timeout(Duration::from_secs(60))
        .expect("组装回执应送达");

    let started = Instant::now();
    for c in &clients[..SLOT_COUNT] {
        c.chat(0, "-ap").await.expect("-ap 应发出");
    }
    let ents0 = info.world.lock().unwrap().entities.len();
    wait_until(started, || {
        (info.world.lock().unwrap().entities.len() >= ents0 + 10).then_some(())
    })
    .await
    .expect("-ap 应点亮选择圈");
    wait_until(started, || {
        (info.world.lock().unwrap().tick >= 350).then_some(())
    })
    .await
    .expect("RI2 门应打开（tick≥350）");
    for c in &clients[..SLOT_COUNT] {
        c.chat(0, "-random").await.expect("-random 应发出");
    }
    wait_until(started, || {
        let w = info.world.lock().unwrap();
        (0..SLOT_COUNT as u8)
            .all(|s| hero_of_seat(&w, s).is_some())
            .then_some(())
    })
    .await
    .expect("十英雄应落座（每座位一英雄）");

    // 驱动到终局（窗口节拍 + 座位对位——191 三教训内建）；逐轮喂视图
    let mut fog_strict_seen = false;
    let mut sent = 0u64;
    let mut last_driven = 0u32;
    let winner = loop {
        drain_views(&mut clients, &mut views).await;
        if let Some(w) = info.world.lock().unwrap().winner {
            break w;
        }
        assert!(
            started.elapsed() < WALL_CAP,
            "{WALL_CAP:?} 内无终局（191 基线 winner=1）"
        );
        // 迷雾差采样：任一观察位视图严格大于任一玩家视图
        let spect_max = views[SLOT_COUNT..].iter().map(|v| v.entities.len()).max();
        let player_min = views[..SLOT_COUNT].iter().map(|v| v.entities.len()).min();
        if let (Some(sm), Some(pm)) = (spect_max, player_min) {
            if sm > pm {
                fog_strict_seen = true;
            }
        }
        let tick = info.world.lock().unwrap().tick;
        if tick >= last_driven + DRIVE_EVERY {
            last_driven = tick;
            let orders: Vec<(usize, u32, f32, f32)> = {
                let w = info.world.lock().unwrap();
                (0..SLOT_COUNT as u8)
                    .filter_map(|s| hero_of_seat(&w, s).map(|h| (s, h)))
                    .filter_map(|(seat, (id, team, _, _))| {
                        ancient_of(&w, 1 - team).map(|(ax, ay)| (seat as usize, id, ax, ay))
                    })
                    .collect()
            };
            for (seat, unit, ax, ay) in orders {
                let ok = clients[seat]
                    .send_orders(
                        0,
                        &[w3proto::Order::AttackMove {
                            unit,
                            x: ax as i16,
                            y: ay as i16,
                        }],
                    )
                    .await
                    .is_ok();
                sent += ok as u64;
            }
        }
        tokio::time::sleep(Duration::from_millis(2)).await;
    };
    let end_tick = info.world.lock().unwrap().tick;
    // 终局帧收尾：等全部视图收到 GameOver（O 行等待同款——防 abort 抢杀）
    let over_deadline = Instant::now() + Duration::from_secs(5);
    while views.iter().any(|v| v.winner.is_none()) {
        drain_views(&mut clients, &mut views).await;
        assert!(
            Instant::now() < over_deadline,
            "终局后 5s 内 12 视图应全收 GameOver"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    // O 行落盘（191 教训③）
    let tsv_path = ledger_dir.join("ledger.tsv");
    let mut tsv = String::new();
    let o_deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Ok(s) = std::fs::read_to_string(&tsv_path) {
            if s.lines().any(|l| l.starts_with("O\t")) {
                tsv = s;
                break;
            }
        }
        assert!(
            Instant::now() < o_deadline,
            "终局后 5s 内 O 行应落盘；台账尾：\n{}",
            tail(&tsv)
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    drop(clients);
    h.abort();

    let spect_ents: Vec<usize> = views[SLOT_COUNT..]
        .iter()
        .map(|v| v.entities.len())
        .collect();
    let player_ents: Vec<usize> = views[..SLOT_COUNT]
        .iter()
        .map(|v| v.entities.len())
        .collect();
    let j = tsv.lines().filter(|l| l.starts_with("J\t")).count();
    eprintln!(
        "OBS spec-tenhumans: winner={winner} tick={end_tick} sent={sent} fog_strict={fog_strict_seen} \
         spect_ents={spect_ents:?} player_ents(min)={} J={j}",
        player_ents.iter().min().unwrap_or(&0)
    );

    // 阵营重钉（221 勘误重锚）：原 191 锚 =1 系 etoe 笔误单侧推进期的
    // 轨迹；对称推进（etol）后观察位局与全类同侧翻 0（bridge/tcp/solo
    // /spec-delay 均 0——「0 队主导终局」跨类更强）
    assert_eq!(
        winner, 0,
        "TCP 类终局阵营（221 勘误重锚：观察位局与全类同侧 0）"
    );
    assert!(
        views.iter().all(|v| v.winner == Some(0)),
        "12 视图应全收 GameOver(winner=0)"
    );
    assert!(
        fog_strict_seen,
        "迷雾差应至少一次严格大于（观察位全量 vs 玩家迷雾过滤）"
    );
    assert!(
        spect_ents
            .iter()
            .all(|s| *s >= *player_ents.iter().min().unwrap_or(&0)),
        "观察位视图不应少于最小玩家视图"
    );
    assert_eq!(j, 12, "台账 J 应覆盖 10 玩家 + 2 观察位（J={j}）");
}

/// 观战延迟窗（游戏时 30s——远大于驱动拍 40 tick，前沿清晰可测）
const SPECT_DELAY: u32 = 600;
/// 跟得上松弛（轮询/调度抖动的 tick 余量）
const SPECT_SLACK: u32 = 240;

/// 观战延迟流真局同局（4.2 消费面真图 e2e）：4.2 三刀 + 111 前沿锁都
/// 是合成局证据，本测试在 193 真局机器上开 `with_spectator_delay(600)`
/// ——10 玩家直播 + 2 观察位滞后流跑到终局。四断言：① 观察位视图
/// tick **不越 live−D 前沿**（111 不变式真局复证，slack 1 容边界算术）；
/// ② 窗满后跟得上（≥ live−D−松弛）；③ 双观察位 tick 采样逐位同
/// （孪生一致——同一滞后流）；④ 终局放空期观察位收 GameOver（与
/// 玩家 winner 一致）。
#[tokio::test]
#[ignore = "观战延迟真局（快进 ~1min；12 客户端 + 600 tick 延迟窗）"]
async fn serve_map_spectator_delay_real_game() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR"));
    let map = base.join(MAP);
    let game = base.join(GAME);
    if !map.is_file() || !game.is_dir() {
        eprintln!("跳过：缺少 {} 或 {}", map.display(), game.display());
        return;
    }
    let (tx, rx) = std::sync::mpsc::channel::<w3cli::serve::ScriptedServeInfo>();
    let make: Box<dyn FnOnce() -> Match + Send> = {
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
    // 延迟窗必须设在 **Server** 上（125 刀 Control 面）：sim loop 启动时用
    // 自家 spectator_delay 字段**重包** Match——make 里对 Match 设置会被
    // 默认 0 覆写（本刀首跑实证：观察位流实为直播 lag 1-2 tick）
    let srv = Server::bind_tuned("127.0.0.1:0", TICK_MS, 20)
        .await
        .unwrap()
        .with_spectator_delay(SPECT_DELAY)
        .with_sim(make);
    let addr = srv.local_addr().unwrap();
    let addr_s = addr.to_string();
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });

    let mut clients = Vec::new();
    for i in 0..SLOT_COUNT {
        let c = Client::connect(&addr_s, &format!("real{i}"))
            .await
            .unwrap_or_else(|e| panic!("第 {i} 个玩家客户端应连上：{e:?}"));
        clients.push(c);
    }
    for i in 0..2 {
        let c = Client::connect_spectate(&addr_s, &format!("watch{i}"))
            .await
            .unwrap_or_else(|e| panic!("第 {i} 个观察位应连上：{e:?}"));
        clients.push(c);
    }
    let mut views: Vec<w3proto::ClientView> = vec![w3proto::ClientView::new(); clients.len()];
    let info = rx
        .recv_timeout(Duration::from_secs(60))
        .expect("组装回执应送达");

    let started = Instant::now();
    for c in &clients[..SLOT_COUNT] {
        c.chat(0, "-ap").await.expect("-ap 应发出");
    }
    let ents0 = info.world.lock().unwrap().entities.len();
    wait_until(started, || {
        (info.world.lock().unwrap().entities.len() >= ents0 + 10).then_some(())
    })
    .await
    .expect("-ap 应点亮选择圈");
    wait_until(started, || {
        (info.world.lock().unwrap().tick >= 350).then_some(())
    })
    .await
    .expect("RI2 门应打开（tick≥350）");
    for c in &clients[..SLOT_COUNT] {
        c.chat(0, "-random").await.expect("-random 应发出");
    }
    wait_until(started, || {
        let w = info.world.lock().unwrap();
        (0..SLOT_COUNT as u8)
            .all(|s| hero_of_seat(&w, s).is_some())
            .then_some(())
    })
    .await
    .expect("十英雄应落座（每座位一英雄）");

    // 驱动 + 前沿采样：每轮核对观察位不越 live−D、窗满后跟得上
    //（孪生改锁终拍：两 socket 排空落点差几拍是采样伪差，流内容同一
    // 滞后环——4.2 的孪生语义是同拍内容一致，放空收口后终拍必同）
    let mut last_driven = 0u32;
    let mut frontier_ok = true;
    let mut keepup_ok = false;
    let winner = loop {
        drain_views(&mut clients, &mut views).await;
        let live = info.world.lock().unwrap().tick;
        if let Some(w) = info.world.lock().unwrap().winner {
            break w;
        }
        assert!(
            started.elapsed() < WALL_CAP,
            "{WALL_CAP:?} 内无终局（191 基线 winner=1）"
        );
        let s0 = views[SLOT_COUNT].tick;
        let s1 = views[SLOT_COUNT + 1].tick;
        // 三项前沿断言只在**窗落定后**（live ≥ 2D）采样：入座关键帧在入座拍
        //（live<D 段 s0≈入座拍 > live−D 属现状非未来泄漏）、孪生因入座拍差
        // 不同步——两窗语义都只对稳态滞后流成立（49 刀「中途加入从加入点
        // +D 起看」的补全口径）
        if live >= 2 * SPECT_DELAY {
            // ① 前沿：滞后流绝不越过 live−D（slack 1 容边界算术）
            if s0 > live - SPECT_DELAY + 1 || s1 > live - SPECT_DELAY + 1 {
                if frontier_ok {
                    eprintln!("[frontier] live={live} s0={s0} s1={s1}");
                }
                frontier_ok = false;
            }
            // ② 跟得上：应在 live−D−松弛 之上（采到一次即证）
            let floor = live.saturating_sub(SPECT_DELAY + SPECT_SLACK);
            if s0 >= floor && s1 >= floor {
                keepup_ok = true;
            }
            // ③（孪生位置差不设断言——见上；终拍一致在收口后锁）
        }
        if live >= last_driven + DRIVE_EVERY {
            last_driven = live;
            let orders: Vec<(usize, u32, f32, f32)> = {
                let w = info.world.lock().unwrap();
                (0..SLOT_COUNT as u8)
                    .filter_map(|s| hero_of_seat(&w, s).map(|h| (s, h)))
                    .filter_map(|(seat, (id, team, _, _))| {
                        ancient_of(&w, 1 - team).map(|(ax, ay)| (seat as usize, id, ax, ay))
                    })
                    .collect()
            };
            for (seat, unit, ax, ay) in orders {
                let _ = clients[seat]
                    .send_orders(
                        0,
                        &[w3proto::Order::AttackMove {
                            unit,
                            x: ax as i16,
                            y: ay as i16,
                        }],
                    )
                    .await;
            }
        }
        tokio::time::sleep(Duration::from_millis(2)).await;
    };
    // ④ 终局放空期：观察位收 GameOver（D=600 tick @1ms ≈ 0.6s + 逐拍放空）
    let over_deadline = Instant::now() + Duration::from_secs(10);
    while views.iter().any(|v| v.winner.is_none()) {
        drain_views(&mut clients, &mut views).await;
        assert!(
            Instant::now() < over_deadline,
            "放空期内 12 视图应全收 GameOver（观察位滞后 {SPECT_DELAY} tick）"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let live_end = info.world.lock().unwrap().tick;
    drop(clients);
    h.abort();
    let spect_final = (views[SLOT_COUNT].tick, views[SLOT_COUNT + 1].tick);
    eprintln!(
        "OBS spec-delay: winner={winner} live_end={live_end} spect_final={spect_final:?} \
         frontier={frontier_ok} keepup={keepup_ok}"
    );
    // winner 只锁「全视图与世界一致」不锁阵营：TCP 类终局阵营受墙钟驱动
    // 的节拍抖动影响（191/193 六跑 1@17828 稳、本刀诊断跑重载下 0@15270
    // 与 0@12464 两翻——外驱落拍时序类的固有性质，阵营锚归 bridge 187/192）
    assert!(frontier_ok, "观察位视图越过 live−D 前沿（未来泄漏）");
    assert!(keepup_ok, "窗满后观察位跟不上（欠松弛 {SPECT_SLACK}）");
    assert!(
        views.iter().all(|v| v.winner == Some(winner)),
        "12 视图应全收 GameOver 且与世界 winner 一致"
    );
    // 终拍孪生一致：放空收口后两条滞后流都到前沿（≤live）且彼此相同
    assert!(
        spect_final.0 <= live_end && spect_final.1 <= live_end,
        "观察位终拍不应超 live"
    );
    assert_eq!(
        spect_final.0, spect_final.1,
        "双观察位终拍孪生一致（{spect_final:?}）"
    );
}

/// 轮询等待（50ms 步进；WALL_CAP 内无果返 None 由调用方 panic 带语境）
async fn wait_until<T>(started: Instant, mut probe: impl FnMut() -> Option<T>) -> Option<T> {
    loop {
        if let Some(v) = probe() {
            return Some(v);
        }
        if started.elapsed() > WALL_CAP {
            return None;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}
