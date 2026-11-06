//! -random 选人 → HeroPanel 下行 → 客户端绑定链的端到端定位锁
//! （第二百二十九刀诊断件）：225 冒烟暴露 demo `-random` 后 `hero -`
//! 不绑定——本测试把链路按「客户端视角」分层锁死：
//!
//! - 引擎侧（215 e2e 已证）：`-random` → 脚本建英雄 → 世界落座；
//! - **发射侧（本测首证）**：桥 panels 活体扫描 → HeroPanel 定向下行
//!   → `ClientView.panel` 到达（含 hero 实体 id）；
//! - **数据侧（顺带锁）**：`ClientView.rawcodes` 含该英雄（225 头像
//!   真图的取数面）。
//!
//! 面板到 → 客户端绑定归 w3render（216 面板认领已单测）；面板不到 →
//! 归 w3server/w3bridge 发射侧——断言失败信息即归因结论。
//!
//! 语料缺席跳过（serve_map.rs 先例）；快进档同 solo 家族（1ms/拍 ×20）。

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use w3net::Client;
use w3net::Server;
use w3server::Match;
use w3sim::World;

const MAP: &str = "../../testdata/DotA v6.83d.w3x";
const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";
const TICK_MS: u64 = 1;
const BURST: u32 = 20;
/// RI2 选人门（solo.rs 同锚：初始化后 ~14s≈280 tick，350 起稳妥）
const RANDOM_GATE_TICK: u32 = 350;
/// 面板到达等待上限（墙钟——快进档下选人应秒级完成）
const PANEL_WAIT: Duration = Duration::from_secs(30);

fn fixtures() -> Option<(PathBuf, PathBuf)> {
    let base = Path::new(env!("CARGO_MANIFEST_DIR"));
    let map = base.join(MAP);
    let game = base.join(GAME);
    if map.is_file() && game.is_dir() {
        Some((map, game))
    } else {
        eprintln!("跳过：缺少 {} 或 {}", map.display(), game.display());
        None
    }
}

/// 起裸组装服务器（solo.rs 同构；回执通道让出式轮询——阻塞 recv 会
/// 卡死 current_thread runtime）
async fn spawn_server(
    map: &Path,
    game: &Path,
) -> (String, Arc<Mutex<World>>, tokio::task::JoinHandle<()>) {
    let (tx, rx) = std::sync::mpsc::channel::<w3cli::serve::ScriptedServeInfo>();
    let make: Box<dyn FnOnce() -> Match + Send> = {
        let (map, game) = (map.to_path_buf(), game.to_path_buf());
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
    let srv = Server::bind_tuned("127.0.0.1:0", TICK_MS, BURST)
        .await
        .unwrap()
        .with_sim(make);
    let addr = srv.local_addr().unwrap().to_string();
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });
    let deadline = Instant::now() + Duration::from_secs(300);
    let info = loop {
        match rx.try_recv() {
            Ok(info) => break info,
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                assert!(Instant::now() < deadline, "组装回执 300s 内未送达");
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                panic!("组装通道关闭（make 已跑但发信失败？）")
            }
        }
    };
    (addr, info.world, h)
}

/// 窗口冒烟宿主（#[ignore]，手动跑）：进程内起裸组装服务器占住固定
/// 端口 3 分钟——镜像名非 w3cli.exe（外部 watch 进程对它无干扰，也
/// 不受多窗测试突发期清理影响）。外部 `w3cli watch --demo --shot` 连
/// 入即复现 225 冒烟形态；stdout 的 OBS 行供人肉核对 tick/面板时序。
#[tokio::test]
#[ignore = "窗口冒烟宿主（占端口 3 分钟，配外部 watch 用）"]
async fn window_smoke_host_on_fixed_port() {
    let Some((map, game)) = fixtures() else {
        eprintln!("跳过：语料缺席");
        return;
    };
    let (tx, rx) = std::sync::mpsc::channel::<w3cli::serve::ScriptedServeInfo>();
    let make: Box<dyn FnOnce() -> Match + Send> =
        Box::new(
            move || match w3cli::serve::scripted_match_raw(&map, &game) {
                Ok(Some((m, info))) => {
                    let _ = tx.send(info);
                    m
                }
                Ok(None) => panic!("地图不存在"),
                Err(e) => panic!("裸组装失败：{e}"),
            },
        );
    let srv = Server::bind_tuned("127.0.0.1:29400", TICK_MS, BURST)
        .await
        .expect("29400 应可绑（被占=上一宿主未退）")
        .with_sim(make);
    // run() 先起 + **让出式**等回执——阻塞 recv 会卡死 current_thread
    // runtime（srv.run() 不被 poll、make 永不执行——solo.rs 首版实坑）
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });
    let deadline = Instant::now() + Duration::from_secs(300);
    let world = loop {
        match rx.try_recv() {
            Ok(info) => break info.world,
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                assert!(Instant::now() < deadline, "组装回执 300s 内未送达");
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
            Err(_) => panic!("组装通道关闭"),
        }
    };
    let t0 = Instant::now();
    eprintln!("OBS smoke-host: 29400 已监听，宿主存活 180s");
    while t0.elapsed() < Duration::from_secs(180) {
        tokio::time::sleep(Duration::from_secs(5)).await;
        let w = world.lock().unwrap();
        // 座位 0 英雄落座观测（-random 是否生效的服务器侧证据）
        let hero0 = w.entities.iter().find_map(|e| {
            (e.is_alive()
                && e.owner == Some(0)
                && e.unit_definition
                    .is_some_and(|d| d.base.class.is_some_and(|c| c.is_hero)))
            .then_some(e.id)
        });
        eprintln!(
            "OBS smoke-host: tick={} entities={} hero0={:?} winner={:?}",
            w.tick,
            w.entities.len(),
            hero0,
            w.winner
        );
    }
    h.abort();
}

/// 冒烟时序复现变体：9 bot 门后**立即**全选（solo 驱动器节奏），人类
/// `-random` 迟到 ~250 tick（demo 的 RI2 门 +20s 假设档）——若人类面板
/// 不至而 bot 面板至，归因＝**脚本选人窗对迟到令的语义**（非客户端缺陷）；
/// 若两者皆至，归因回窗口链（w3game/w3render）。
#[tokio::test]
async fn late_random_after_bots_all_picked() {
    let Some((map, game)) = fixtures() else {
        return;
    };
    let (addr, world, _srv) = spawn_server(&map, &game).await;
    let started = Instant::now();

    let mut bots: Vec<Client> = Vec::new();
    for i in 0..9 {
        let c = Client::connect(&addr, &format!("bot{i}"))
            .await
            .expect("bot 应连上");
        c.chat(0, "-ap").await.unwrap();
        bots.push(c);
    }
    let mut human = Client::connect(&addr, "late-human")
        .await
        .expect("人类应连上");
    human.chat(0, "-ap").await.unwrap();
    loop {
        if world.lock().unwrap().tick >= RANDOM_GATE_TICK {
            break;
        }
        assert!(started.elapsed() < Duration::from_secs(60), "RI2 门未开");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    // bots 立即全选（solo 驱动器节奏）
    for c in bots.iter_mut() {
        c.chat(0, "-random").await.unwrap();
    }
    // 人类迟到 ~250 tick（demo 假设档：门后 20s≈400 tick，压到 250 复现）
    loop {
        if world.lock().unwrap().tick >= RANDOM_GATE_TICK + 250 {
            break;
        }
        assert!(started.elapsed() < Duration::from_secs(90), "迟到窗未到");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    human.chat(0, "-random").await.unwrap();

    // 人类视角等面板（30s）
    let mut view = w3proto::ClientView::new();
    let deadline = started + PANEL_WAIT + Duration::from_secs(30);
    while view.panel.is_none() {
        assert!(
            Instant::now() < deadline,
            "人类面板未到达——迟到 -random 被吞（归因＝脚本选人窗语义；世界 tick={}）",
            world.lock().unwrap().tick
        );
        while let Ok(Some(msg)) = tokio::time::timeout(Duration::from_millis(0), human.recv()).await
        {
            view.apply(&msg);
        }
        if view.panel.is_none() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }
    eprintln!(
        "OBS late-random: human hero={} @tick={}",
        view.panel.as_ref().unwrap().hero,
        world.lock().unwrap().tick
    );
    assert!(view.panel.as_ref().unwrap().hero != 0);
}

#[tokio::test]
async fn random_pick_reaches_client_as_panel() {
    let Some((map, game)) = fixtures() else {
        return;
    };
    let (addr, world, _srv) = spawn_server(&map, &game).await;
    let started = Instant::now();

    let mut client = Client::connect(&addr, "panel-human")
        .await
        .expect("客户端应连上");
    client.chat(0, "-ap").await.expect("-ap 应发出");
    // RI2 门（世界句柄轮询——快进档下秒级）
    loop {
        let tick = world.lock().unwrap().tick;
        if tick >= RANDOM_GATE_TICK {
            break;
        }
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "RI2 门 60s 内未开（tick={tick}）"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    client.chat(0, "-random").await.expect("-random 应发出");

    // 客户端视角轮询：面板到达即分层结论「发射侧通」
    let mut view = w3proto::ClientView::new();
    let mut got_panel: Option<w3proto::HeroPanel> = None;
    let deadline = started + PANEL_WAIT;
    while got_panel.is_none() {
        assert!(
            Instant::now() < deadline,
            "PANEL_WAIT 内 HeroPanel 未到达——**发射侧归因**（桥 panels 扫描/Match 定向下行；世界侧 tick={}）",
            world.lock().unwrap().tick
        );
        while let Ok(Some(msg)) =
            tokio::time::timeout(Duration::from_millis(0), client.recv()).await
        {
            view.apply(&msg);
            if let Some(p) = view.panel.clone() {
                got_panel = Some(p);
            }
        }
        if got_panel.is_none() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }
    let panel = got_panel.expect("面板应到达");
    assert!(panel.hero != 0, "面板主应是英雄实体（非 0 占位）");

    // 数据侧：rawcodes 旁路含该英雄（225 头像真图取数面）
    assert!(
        view.rawcodes.contains_key(&panel.hero),
        "rawcodes 应含英雄（头像素材键）——rawcode 面：{:?} 的前 8 键",
        view.rawcodes.keys().take(8).collect::<Vec<_>>()
    );
    // 英雄实体本体也在视图（HP/位置可见）
    assert!(
        view.entities.contains_key(&panel.hero),
        "英雄实体应在视野内（自家恒可见）"
    );
    eprintln!(
        "OBS random-panel: hero={} @tick={}（panel 到达 {:.1}s，rawcodes={}）",
        panel.hero,
        world.lock().unwrap().tick,
        started.elapsed().as_secs_f32(),
        view.rawcodes.len()
    );
}
