//! 单人组局 e2e（轨道⑩ S1，docs/SOLO.md）：9 bot（驱动器）+ 1「人类」
//! 客户端同局——单人可玩形态的取证件。
//!
//! **冒烟（常驻）**：bots 先连占 0..8 座 → 人类后连得第 9 座（w3net 先到
//! 先得）→ 驱动器上线（-ap → RI2 门 → -random → 窗驱动）→ 人类自打
//! -ap/-random → 十英雄落座 → 人类发一令零硬拒 → **驱动器不冒充真人**
//! （台账 C 行归因：player=9 的 AttackMove 恰一条 = 人类自发那令；
//! bots 各 ≥ 一条）。
//!
//! **整局（#[ignore]）**：同构跑到终局——AFK 人类（-ap/-random 后零令）
//! 加 9 bot 驱动 = 「1 真人 + 9 AI」的最小可玩局：winner 与台账 J×10、
//! C 归因、O 终局行（190 契约同款）。
//!
//! 锚定案：DotA 6.83d 近卫古树 = **etol**（冒烟现场实抓 id=133@team0，
//! 与 132 刀记档互证）；tenhumans 锚的 etoe 系笔误已勘误（第二百二十一刀）。

use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use w3net::Client;
use w3net::Server;
use w3server::Match;
use w3sim::World;

const MAP: &str = "../../testdata/DotA v6.83d.w3x";
const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";
/// 快进档（190 同族）：1ms/tick + burst 20
const TICK_MS: u64 = 1;
const BURST: u32 = 20;
const WALL_CAP: Duration = Duration::from_secs(300);
/// RI2 选人门（solo.rs 同锚）
const RANDOM_GATE_TICK: u32 = 350;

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
    // 近卫 etol / 天灾 unpl（solo.rs 同锚；tenhumans 的 etoe 笔误已勘误〔221 刀〕）
    const ANCIENT: [i32; 2] = [i32::from_be_bytes(*b"etol"), i32::from_be_bytes(*b"unpl")];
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

/// 轮询等待（世界谓词形；deadline 超时 None）
async fn wait_until<T>(started: Instant, mut pred: impl FnMut() -> Option<T>) -> Option<T> {
    loop {
        if let Some(v) = pred() {
            return Some(v);
        }
        assert!(
            started.elapsed() < WALL_CAP,
            "{WALL_CAP:?} 内谓词未满足（选人/驱动段）"
        );
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
}

/// 台账尾五行（断言失败时的现场尸检）
fn tail(tsv: &str) -> String {
    tsv.lines().rev().take(5).collect::<Vec<_>>().join("\n")
}

/// player 的 C 行计数；`needle` 给定时仅数 order 串含它的行
/// （C 行：`C\t{tick}\t{wall}\tplayer={p}\tseq={n}\torder={...}`）
fn c_lines(tsv: &str, player: u8, needle: Option<&str>) -> usize {
    tsv.lines()
        .filter(|l| {
            let parts: Vec<&str> = l.split('\t').collect();
            if parts.first().copied() != Some("C") {
                return false;
            }
            let mine = parts.iter().any(|p| *p == format!("player={player}"));
            match needle {
                Some(n) => {
                    mine && parts
                        .iter()
                        .any(|p| p.starts_with("order=") && p.contains(n))
                }
                None => mine,
            }
        })
        .count()
}

/// 服务器 + 裸组装 + 台账 + 组装回执（tenhumans 同构；solo 生产形态）
async fn spawn_solo_server(
    ledger_dir: &std::path::PathBuf,
) -> (
    String,
    Arc<Mutex<World>>,
    tokio::task::JoinHandle<()>,
    std::sync::Arc<w3net::Stats>,
) {
    let base = Path::new(env!("CARGO_MANIFEST_DIR"));
    let map = base.join(MAP);
    let game = base.join(GAME);
    if !map.is_file() || !game.is_dir() {
        panic!(
            "缺少 {} 或 {}（单人 e2e 需真图语料）",
            map.display(),
            game.display()
        );
    }
    let (tx, rx) = std::sync::mpsc::channel::<w3cli::serve::ScriptedServeInfo>();
    let make: Box<dyn FnOnce() -> Match + Send> =
        Box::new(
            move || match w3cli::serve::scripted_match_raw(&map, &game) {
                Ok(Some((m, info))) => {
                    let _ = tx.send(info);
                    m
                }
                Ok(None) => panic!("地图不存在：{}", map.display()),
                Err(e) => panic!("裸组装失败：{e}"),
            },
        );
    let srv = Server::bind_tuned("127.0.0.1:0", TICK_MS, BURST)
        .await
        .unwrap()
        .with_sim(make)
        .with_ledger_dir(ledger_dir);
    let stats = srv.stats();
    let addr = srv.local_addr().unwrap().to_string();
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });
    // 组装回执：**让出式轮询**（阻塞 recv 会卡死 current_thread runtime，
    // srv.run() 任务不被 poll、模拟线程永不启动——首版 120s 超时实抓）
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
    (addr, info.world, h, stats)
}

/// 冒烟前段共用：起服 → bots 连入（占 0..8）→ 人类连入（第 9 座）→
/// 驱动器上线 → 人类 -ap → 门后 -random → 十英雄落座
async fn solo_prologue(
    ledger_dir: &std::path::PathBuf,
) -> (
    tokio::task::JoinHandle<Result<w3cli::solo::SoloOutcome, String>>,
    Client,
    Arc<Mutex<World>>,
    tokio::task::JoinHandle<()>,
    std::sync::Arc<w3net::Stats>,
) {
    let (addr, world, srv, stats) = spawn_solo_server(ledger_dir).await;
    let started = Instant::now();
    // bots 先连（solo.rs 连接段——占 0..8 座）；人类后连 = 第 9 座
    let mut bots = w3cli::solo::connect_bots(&addr, 9, Duration::from_secs(60))
        .await
        .expect("bot 军团应连上");
    let human = Client::connect(&addr, "solo-human")
        .await
        .expect("人类客户端应连上");
    assert_eq!(human.player, 9, "先到先得：9 bot 后人类得第 10 座");
    // 驱动器上线（-ap → 门 → -random → 窗驱动）；墙钟界防挂
    let world_drv = world.clone();
    let drv = tokio::spawn(async move {
        let opts = w3cli::solo::SoloOpts {
            wall_cap: Some(WALL_CAP),
            ..Default::default()
        };
        w3cli::solo::drive_with(&mut bots, &world_drv, &opts).await
    });
    // 人类自主参与（176 链同序）：-ap → RI2 门 → -random
    human.chat(0, "-ap").await.expect("人类 -ap 应发出");
    wait_until(started, || {
        (world.lock().unwrap().tick >= RANDOM_GATE_TICK).then_some(())
    })
    .await
    .expect("RI2 门应打开");
    human.chat(0, "-random").await.expect("人类 -random 应发出");
    wait_until(started, || {
        let w = world.lock().unwrap();
        (0..10u8)
            .all(|s| hero_of_seat(&w, s).is_some())
            .then_some(())
    })
    .await
    .expect("十英雄应落座（9 bot + 人类）");
    let _ = &addr;
    (drv, human, world, srv, stats)
}

#[tokio::test]
async fn solo_smoke_nine_bots_one_human() {
    let ledger_dir =
        std::env::temp_dir().join(format!("w3-solo-smoke-ledger-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&ledger_dir);
    let started = Instant::now();
    let (drv, mut human, world, srv, stats) = solo_prologue(&ledger_dir).await;

    // 驱动窗跑几轮（bots 开拔）后，人类发一令（推敌方古树）——零硬拒
    wait_until(started, || {
        (world.lock().unwrap().tick >= RANDOM_GATE_TICK + 600).then_some(())
    })
    .await
    .expect("驱动窗应已跑数轮");
    // 锁纪律：guard 域内不 panic（毒化世界锁会连带桥线程）——先取值再断言
    let hero = {
        let w = world.lock().unwrap();
        hero_of_seat(&w, 9).map(|(id, team, _, _)| (id, team))
    };
    let (unit, team) = hero.expect("人类英雄应在场");
    let enemy_ancient = {
        let w = world.lock().unwrap();
        ancient_of(&w, 1 - team)
    };
    let (ax, ay) = enemy_ancient.expect("敌方古树应在场（近卫 etol / 天灾 unpl）");
    human
        .send_orders(
            0,
            &[w3proto::Order::AttackMove {
                unit,
                x: ax as i16,
                y: ay as i16,
            }],
        )
        .await
        .expect("人类令应发出");
    // 令已提交后再跑一段，保证落在 F 行冲刷周期（200 tick）之后
    wait_until(started, || {
        let w = world.lock().unwrap();
        (w.tick >= RANDOM_GATE_TICK + 1000).then_some(())
    })
    .await
    .expect("冲刷窗应到达");
    while let Ok(Some(_)) = tokio::time::timeout(Duration::from_millis(0), human.recv()).await {}
    let rejects = stats.get(&stats.rejected_cmds);
    srv.abort();
    // 台账读回（abort 后 BufWriter drop 冲刷；F 周期已过双重保险）
    tokio::time::sleep(Duration::from_millis(200)).await;
    let tsv = std::fs::read_to_string(ledger_dir.join("ledger.tsv"))
        .unwrap_or_else(|e| panic!("台账应可读：{e}"));

    assert_eq!(rejects, 0, "bot/人类令同径受理，不应有硬拒");
    // 驱动器不冒充真人：player=9 的 AttackMove 恰 1 条（人类自发），
    // bots 各 ≥ 1 条（驱动窗）
    assert_eq!(
        c_lines(&tsv, 9, Some("AttackMove")),
        1,
        "人类座位的 AttackMove 应恰为自发那一条；台账尾：\n{}",
        tail(&tsv)
    );
    for seat in 0..9u8 {
        assert!(
            c_lines(&tsv, seat, Some("AttackMove")) >= 1,
            "bot 座位 {seat} 应有驱动令；台账尾：\n{}",
            tail(&tsv)
        );
    }
    drv.abort(); // 冒烟不要求终局——驱动器仍在运行即健康（崩溃会由整局测抓）
}

/// 整局：AFK 人类（-ap/-random 后零令）+ 9 bot 驱动 = 「1 真人 + 9 AI」
/// 最小可玩局——单人组局的终局取证件
#[tokio::test]
#[ignore = "单人整局（快进 ~1min；10 客户端套接字 + 真图组装）"]
async fn solo_full_game_afk_human() {
    let ledger_dir =
        std::env::temp_dir().join(format!("w3-solo-full-ledger-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&ledger_dir);
    let (drv, human, world, srv, stats) = solo_prologue(&ledger_dir).await;

    // 人类 AFK：零令。等终局（驱动器任务返回 SoloOutcome）
    let outcome = tokio::time::timeout(WALL_CAP, drv)
        .await
        .expect("驱动器应在墙钟界内返回")
        .expect("驱动任务不应 panic")
        .expect("单人局应打到终局");
    let end_tick = {
        let w = world.lock().unwrap();
        assert_eq!(w.winner, outcome.winner, "驱动器与世界终局一致");
        w.tick
    };
    drop(human);
    // O 行落盘等待（169 收口证据：终局拍尾部写 O，先等再收枪）
    let tsv_path = ledger_dir.join("ledger.tsv");
    let o_deadline = Instant::now() + Duration::from_secs(5);
    let tsv = loop {
        if let Ok(s) = std::fs::read_to_string(&tsv_path) {
            if s.lines().any(|l| l.starts_with("O\t")) {
                break s;
            }
        }
        assert!(
            Instant::now() < o_deadline,
            "终局后 5s 内 O 行应落盘；台账尾：\n{}",
            tail(&std::fs::read_to_string(&tsv_path).unwrap_or_default())
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    };
    srv.abort();

    eprintln!(
        "OBS solo-full: winner={:?} tick={} sent={}（AFK 人类 + 9 bot）",
        outcome.winner, end_tick, outcome.sent
    );
    assert!(outcome.winner.is_some(), "单人局应有胜方");
    assert!(
        outcome.sent >= 100,
        "bot 驱动流应有足量提交（{}）",
        outcome.sent
    );
    assert_eq!(
        stats.get(&stats.rejected_cmds),
        0,
        "bot 令全程零硬拒（人类零令）"
    );
    // 台账四族（190 契约同款）+ 驱动器不冒充（人类座位零 AttackMove）
    assert_eq!(tsv.lines().filter(|l| l.starts_with("J\t")).count(), 10);
    assert_eq!(
        c_lines(&tsv, 9, Some("AttackMove")),
        0,
        "AFK 人类座位应零驱动令；台账尾：\n{}",
        tail(&tsv)
    );
    let o_line = tsv
        .lines()
        .find(|l| l.starts_with("O\t"))
        .expect("O 行应在");
    assert!(
        o_line.contains(&format!("winner={}", outcome.winner.unwrap())),
        "O 行 winner 与世界一致：{o_line}"
    );
}
