//! 全径性能浸泡（capacity §7 批二，2026-11-07）：solo 整局走**完整服务器
//! 面**——裸组装 → w3net 传输（真 TCP 十客户端）→ `Match::tick` 全函数
//! （命令生效+迷雾可见集+泵推进+按玩家 diff/编码）——量 192 刀批一
//! （bridge 进程内 `g.step()`，无 TCP/帧编码/会话面）没量的那半边。
//!
//! 两颗钉：
//! - **逐 tick 墙钟分布**：`w3server::TickProbe`（`with_tick_probe` 挂载，
//!   只进报告不进模拟——§5.5）在局末 `snapshot()`；快进档（1ms/tick +
//!   burst 20）下 tick 预算恒被追平，逐拍墙钟 ≈ 纯服务器工作，无空闲
//!   掺水；
//! - **MB/局 RSS**：采样线程 200ms 周期读本进程 `GetProcessMemoryInfo`
//!   PrivateUsage（commit charge，与 Linux RSS 同族的"进程独占内存"
//!   口径）。**注意口径**：测试进程 = 服务器 + 组装 + 十客户端驱动 +
//!   台账写盘一体，读数是 P1 生产进程（一进程一局）+ 驱动侧的上界，
//!   记档时如实标注（生产单进程形态的净数要等部署侧实机测）。
//!
//! 轨迹 = serve_map_solo 整局同构（9 bot 驱动 + AFK 人类，锚 winner 与
//! 台账同源），锚：winner=0@16389（SOLO S1 整局验收）。观测数随提交
//! 记档进 capacity-and-performance.md（标注机器/档位/口径），后续语义
//! 刀挪动分布属预期、连数记档。
//!
//! 非 Windows 环境：RSS 采样缺席（probe 分布照测）——钉子以 Windows
//! dev 盒口径为准（192 同款声明）。

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use w3net::Client;
use w3net::Server;
use w3server::{Match, TickProbe};
use w3sim::World;

const MAP: &str = "../../testdata/DotA v6.83d.w3x";
const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";
/// 快进档（serve_map_solo 同款）：1ms/tick + burst 20
const TICK_MS: u64 = 1;
const BURST: u32 = 20;
const WALL_CAP: Duration = Duration::from_secs(300);
/// RI2 选人门（solo.rs 同锚）
const RANDOM_GATE_TICK: u32 = 350;
/// RSS 采样周期（200ms——对局快进分钟级，300~1000 个样本足够钉峰值）
const RSS_SAMPLE_PERIOD: Duration = Duration::from_millis(200);

/// 本进程内存（PrivateUsage，字节）。非 Windows 或 API 失败 = None。
/// 采样是纯读面，失败即降级不炸测量主链。
#[cfg(windows)]
fn process_private_bytes() -> Option<u64> {
    use windows_sys::Win32::System::ProcessStatus::{
        GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let mut pmc: PROCESS_MEMORY_COUNTERS_EX = unsafe { std::mem::zeroed() };
    pmc.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
    let ok =
        unsafe { GetProcessMemoryInfo(GetCurrentProcess(), &mut pmc as *mut _ as *mut _, pmc.cb) };
    if ok != 0 {
        Some(pmc.PrivateUsage as u64)
    } else {
        None
    }
}

#[cfg(not(windows))]
fn process_private_bytes() -> Option<u64> {
    None
}

/// RSS 采样线程句柄：join 时回收（峰值 + 末值）。进程整体口径
/// （服务器+驱动一体——见模块头「注意口径」）。
struct RssSampler {
    stop: Arc<std::sync::atomic::AtomicBool>,
    peak: Arc<AtomicU64>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl RssSampler {
    fn start() -> RssSampler {
        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let peak = Arc::new(AtomicU64::new(0));
        let (stop_t, peak_t) = (stop.clone(), peak.clone());
        let thread = std::thread::spawn(move || {
            while !stop_t.load(Ordering::Relaxed) {
                if let Some(b) = process_private_bytes() {
                    peak_t.fetch_max(b, Ordering::Relaxed);
                }
                std::thread::sleep(RSS_SAMPLE_PERIOD);
            }
        });
        RssSampler {
            stop,
            peak,
            thread: Some(thread),
        }
    }

    /// 停采样并返回 (峰值 MiB, 采样成功与否)
    fn finish(self) -> (f64, bool) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread {
            let _ = t.join();
        }
        let p = self.peak.load(Ordering::Relaxed);
        (p as f64 / (1024.0 * 1024.0), p > 0)
    }
}

/// 即时点样（MiB）——装载态地板数（服务器已组装、零客户端）取这口井
fn sample_now_mib() -> Option<f64> {
    process_private_bytes().map(|b| b as f64 / (1024.0 * 1024.0))
}

/// 十英雄落座判定（serve_map_solo 同款——seat = owner 反查活体英雄）
fn hero_of_seat(w: &World, seat: u8) -> bool {
    w.entities.iter().any(|e| {
        e.is_alive()
            && e.owner == Some(seat)
            && e.unit_definition
                .is_some_and(|d| d.base.class.is_some_and(|c| c.is_hero))
    })
}

async fn wait_until<T>(started: Instant, mut pred: impl FnMut() -> Option<T>) -> Option<T> {
    let deadline = started + WALL_CAP;
    loop {
        if let Some(v) = pred() {
            return Some(v);
        }
        if Instant::now() > deadline {
            return None;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// 服务器 + 裸组装 + **探针挂载**（make 闭包内 attach——组装层零签名
/// 改动）+ 组装回执（world 句柄经通道送出——serve_map_solo 同款让出式
/// 轮询）+ Stats 句柄（带宽计费读面，capacity §7 批三）。
async fn spawn_solo_server_probed(
    spectator_cap: usize,
) -> (
    String,
    Arc<Mutex<World>>,
    tokio::task::JoinHandle<()>,
    Arc<w3net::Stats>,
    Arc<TickProbe>,
) {
    let base = Path::new(env!("CARGO_MANIFEST_DIR"));
    let map = base.join(MAP);
    let game = base.join(GAME);
    if !map.is_file() || !game.is_dir() {
        panic!(
            "缺少 {} 或 {}（全径浸泡需真图语料）",
            map.display(),
            game.display()
        );
    }
    let (tx, rx) = std::sync::mpsc::channel::<w3cli::serve::ScriptedServeInfo>();
    let probe = Arc::new(TickProbe::new());
    let probe_make = probe.clone();
    let make: Box<dyn FnOnce() -> Match + Send> =
        Box::new(
            move || match w3cli::serve::scripted_match_raw(&map, &game) {
                Ok(Some((m, info))) => {
                    let _ = tx.send(info);
                    m.with_tick_probe(probe_make)
                }
                Ok(None) => panic!("地图不存在：{}", map.display()),
                Err(e) => panic!("裸组装失败：{e}"),
            },
        );
    let srv = Server::bind_tuned("127.0.0.1:0", TICK_MS, BURST)
        .await
        .unwrap()
        .with_sim(make)
        .with_spectator_cap(spectator_cap);
    let stats = srv.stats();
    let addr = srv.local_addr().unwrap().to_string();
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });
    // 组装回执：**让出式轮询**（阻塞 recv 会卡死 current_thread runtime——
    // serve_map_solo 首版 120s 超时实抓的同款坑）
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
    (addr, info.world, h, stats, probe)
}

#[tokio::test]
#[ignore = "全径性能浸泡（release 快进 ~5min；真图语料 + 十客户端）"]
async fn solo_full_path_performance_soak() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR"));
    let map = base.join(MAP);
    let game = base.join(GAME);
    if !map.is_file() || !game.is_dir() {
        eprintln!("跳过：缺少真图语料（全径浸泡需要 testdata）");
        return;
    }
    let rss = RssSampler::start();
    let total_start = Instant::now();
    let (addr, world, srv, _stats, probe) = spawn_solo_server_probed(4).await;
    // 装载态地板数：组装回执已到 = 图+SLK 全量装载完成、零客户端连接
    // ——进程内存此刻的即时点样 ≈ 静态装载足迹（含测试壳，口径同上）
    let rss_loaded_mib = sample_now_mib();

    // bots 先连占 0..8，人类后连得第 9 座（solo 生产形态）
    let mut bots = w3cli::solo::connect_bots(&addr, 9, Duration::from_secs(60))
        .await
        .expect("bot 军团应连上");
    let human = Client::connect(&addr, "soak-human")
        .await
        .expect("人类客户端应连上");
    assert_eq!(human.player, 9, "先到先得：9 bot 后人类得第 10 座");

    // 驱动器上线 + 人类自主选人（-ap → RI2 门 → -random）→ 十英雄落座
    let world_drv = world.clone();
    let drv = tokio::spawn(async move {
        let opts = w3cli::solo::SoloOpts {
            wall_cap: Some(WALL_CAP),
            ..Default::default()
        };
        w3cli::solo::drive_with(&mut bots, &world_drv, &opts).await
    });
    let started = Instant::now();
    human.chat(0, "-ap").await.expect("人类 -ap 应发出");
    wait_until(started, || {
        (world.lock().unwrap().tick >= RANDOM_GATE_TICK).then_some(())
    })
    .await
    .expect("RI2 门应打开");
    human.chat(0, "-random").await.expect("人类 -random 应发出");
    wait_until(started, || {
        let w = world.lock().unwrap();
        (0..10u8).all(|s| hero_of_seat(&w, s)).then_some(())
    })
    .await
    .expect("十英雄应落座（9 bot + AFK 人类）");
    let settled = started.elapsed();

    // 跑到终局（驱动器返回 = winner 已定）
    let outcome = tokio::time::timeout(WALL_CAP, drv)
        .await
        .expect("驱动器应在墙钟界内返回")
        .expect("驱动任务不应 panic")
        .expect("单人局应打到终局");
    let end_tick = world.lock().unwrap().tick;
    drop(human);
    srv.abort();
    let total = total_start.elapsed();

    // 两颗钉 + 对局画像
    let stats = probe.snapshot();
    let (rss_peak_mib, rss_ok) = rss.finish();
    eprintln!(
        "OBS soak-full: winner={:?} tick={} sent={} 落座={:.1}s 总墙钟={:.1}s | \
         tick_us avg={:.0} p50={} p90={} p99={} max={} (n={}) | \
         RSS loaded={:?} MiB peak={:.1} MiB (sampled={})",
        outcome.winner,
        end_tick,
        outcome.sent,
        settled.as_secs_f64(),
        total.as_secs_f64(),
        stats.avg_us,
        stats.p50_us,
        stats.p90_us,
        stats.p99_us,
        stats.max_us,
        stats.ticks,
        rss_loaded_mib,
        rss_peak_mib,
        rss_ok
    );

    // 锚（SOLO S1 整局同源：winner=0；终局 tick 不硬钉——solo 走真 TCP，
    // 聊天令到达拍随连接时序抖动、轨迹不逐位可比，serve_map_solo 整局
    // 同款纪律：锚 winner 与行为面，tick 观测记档）
    assert_eq!(outcome.winner, Some(0), "solo 整局锚：近卫胜");
    // 预算护栏：任何一拍不得越过 20Hz 的 50ms 预算（部署硬上限）
    assert!(
        stats.max_us < 50_000,
        "全径单拍 {}µs 超 50ms 预算——容量红线",
        stats.max_us
    );
    assert!(stats.ticks > end_tick as u64 / 2, "探针应覆盖绝大多数拍");
}

/// 带宽钉 + 观战负载上探（capacity §7 批三）：solo 整局 + 2 观察位
/// （全量无迷雾视图）= 12 连接同局。`Stats.sent_bytes`（真出网计费——
/// 只在 sink 接受成功时计）÷ 时长 → 每连接 KB/s。
///
/// **两个口径**（快进档 1ms/tick 把 819s 的实时局压进 ~15s，墙钟速率
/// 虚增 ~50 倍）：
/// - **真时等效** = `sent_bytes ÷ (ticks/20)` —— 20Hz 实时局的部署带宽，
///   capacity §2 公式的实数就是它；
/// - 快进墙钟速率照实附记（压测管道容量口径）。
///
/// 排水：观察位/人类各起持续 recv 任务（bots 由 drive_with 自带的
/// best-effort 冲刷排水）——`lagged_frames` 照实记档（快进下 8 深队列
/// 的背压丢帧如实反映，丢帧不计字节）。观察位与玩家同帧 v1：观察位帧
/// 是全量无迷雾视图，含 2 观察位的每连接均值口径如实标注（逐连接分账
/// 记余量——需 per-player 字节计数器）。
#[tokio::test]
#[ignore = "带宽/观战上探（release 快进 ~30s；12 连接排水 + 真图语料）"]
async fn solo_full_bandwidth_spectator_soak() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR"));
    let map = base.join(MAP);
    let game = base.join(GAME);
    if !map.is_file() || !game.is_dir() {
        eprintln!("跳过：缺少真图语料（带宽浸泡需要 testdata）");
        return;
    }
    let total_start = Instant::now();
    let (addr, world, srv, stats_handle, probe) = spawn_solo_server_probed(4).await;

    // bots 先连占 0..8，人类后连得第 9 座；2 观察位走独立池
    let mut bots = w3cli::solo::connect_bots(&addr, 9, Duration::from_secs(60))
        .await
        .expect("bot 军团应连上");
    let mut human = Client::connect(&addr, "bw-human")
        .await
        .expect("人类客户端应连上");
    assert_eq!(human.player, 9, "先到先得：9 bot 后人类得第 10 座");
    let mut observers = Vec::new();
    for i in 0..2u8 {
        let mut o = Client::connect_spectate(&addr, &format!("bw-obs{i}"))
            .await
            .expect("观察位应连上");
        assert!(o.spectator, "观察位握手应带回 spectator 标记");
        observers.push(tokio::spawn(async move {
            while o.recv().await.is_some() {} // 持续排水到连接关闭
        }));
    }
    // 人类持续排水（AFK 但队列满丢帧会污染计数字节——照常收）
    let human_drain = tokio::spawn(async move { while human.recv().await.is_some() {} });

    // 驱动器上线 + 人类自主选人（与 soak 主件同序）
    let world_drv = world.clone();
    let drv = tokio::spawn(async move {
        let opts = w3cli::solo::SoloOpts {
            wall_cap: Some(WALL_CAP),
            ..Default::default()
        };
        w3cli::solo::drive_with(&mut bots, &world_drv, &opts).await
    });
    let started = Instant::now();
    // 人类排水任务已持有 human，令经客户端发送面不再可用——选人令由
    // bots 侧驱动器代发不冒充真人（本测的锚是带宽不是座位行为，AFK 人
    // 类零令与 S1 冒烟锁不冲突：这里没有行为断言）
    wait_until(started, || {
        (world.lock().unwrap().tick >= RANDOM_GATE_TICK).then_some(())
    })
    .await
    .expect("RI2 门应打开");
    wait_until(started, || {
        let w = world.lock().unwrap();
        (0..9u8).all(|s| hero_of_seat(&w, s)).then_some(())
    })
    .await
    .expect("9 bot 英雄应落座（人类 AFK 零令无英雄——S1 语义保持）");

    let outcome = tokio::time::timeout(WALL_CAP, drv)
        .await
        .expect("驱动器应在墙钟界内返回")
        .expect("驱动任务不应 panic")
        .expect("单人局应打到终局");
    let end_tick = world.lock().unwrap().tick;
    srv.abort();
    drop(observers);
    human_drain.abort();
    let total = total_start.elapsed();

    let tick_stats = probe.snapshot();
    let sent = stats_handle.get(&stats_handle.sent_bytes);
    let lagged = stats_handle.get(&stats_handle.lagged_frames);
    let joins = stats_handle.get(&stats_handle.joins);
    // 逐连接分账（capacity §7 批六）：玩家座位 0..9（迷雾过滤帧），
    // 观察位座位 ≥10（全景帧）——两族均值之差 = 迷雾过滤省下的带宽
    let by_conn = stats_handle.sent_bytes_by_conn();
    let players_b: Vec<u64> = by_conn
        .iter()
        .filter(|(p, _)| **p < 10)
        .map(|(_, b)| *b)
        .collect();
    let observers_b: Vec<u64> = by_conn
        .iter()
        .filter(|(p, _)| **p >= 10)
        .map(|(_, b)| *b)
        .collect();
    let avg = |v: &[u64]| v.iter().sum::<u64>() as f64 / v.len().max(1) as f64;
    let obs_avg = avg(&observers_b);
    let plr_avg = avg(&players_b);
    // 真时等效：实时 20Hz 局的时长 = ticks/20 秒；12 连接（10 玩家 + 2 观察）
    let realtime_secs = end_tick as f64 / 20.0;
    let per_conn_kbps_rt = sent as f64 / 1024.0 / realtime_secs / 12.0;
    let per_conn_kbps_wall = sent as f64 / 1024.0 / total.as_secs_f64() / 12.0;
    eprintln!(
        "OBS bw-full: winner={:?} tick={} joins={} 下行合计={:.1} MiB | \
         真时等效 {:.1} KB/s/连接（实时 {:.0}s 口径）| 快进墙钟 {:.1} KB/s/连接 \
        （{:.1}s）| 分账：玩家均值 {:.1} MiB vs 观察位均值 {:.1} MiB（{:.2}×）| \
         lagged={} n={}",
        outcome.winner,
        end_tick,
        joins,
        sent as f64 / (1024.0 * 1024.0),
        per_conn_kbps_rt,
        realtime_secs,
        per_conn_kbps_wall,
        total.as_secs_f64(),
        plr_avg / (1024.0 * 1024.0),
        obs_avg / (1024.0 * 1024.0),
        obs_avg / plr_avg.max(1.0),
        lagged,
        tick_stats.ticks
    );

    assert_eq!(outcome.winner, Some(0), "solo 整局锚：近卫胜");
    assert_eq!(joins, 12, "10 玩家 + 2 观察位应全部入局");
    assert!(sent > 0, "字节计费面应工作");
    // 分账结构性断言（批六主命题）：12 连接全在册 + 全景观察位 ≥ 迷雾玩家
    // ——迷雾过滤只会省带宽，观察位收到的是它的超集（同帧 v1 口径下两族
    // 同节拍，差值即迷雾裁剪量）
    assert_eq!(by_conn.len(), 12, "分账表应覆盖全部 12 连接");
    assert!(
        observers_b.iter().all(|&b| b > 0) && players_b.iter().all(|&b| b > 0),
        "每连接都应有下行字节（分账零缺席）"
    );
    assert!(
        obs_avg >= plr_avg,
        "全景观察位均值（{obs_avg}B）应 ≥ 迷雾玩家均值（{plr_avg}B）"
    );
}

/// 某座位的活体英雄（id, team）——满编驱动的发令对位面（死亡如实跳过）
fn hero_id_team_of(w: &World, seat: u8) -> Option<(u32, u8)> {
    w.entities.iter().find_map(|e| {
        (e.is_alive()
            && e.owner == Some(seat)
            && e.unit_definition
                .is_some_and(|d| d.base.class.is_some_and(|c| c.is_hero)))
        .then_some((e.id, e.team))
    })
}

/// 敌方古树位置（发令目标——187 模板同款）
fn ancient_pos_of(w: &World, enemy_team: u8) -> Option<(f32, f32)> {
    const ANCIENT: [i32; 2] = [i32::from_be_bytes(*b"etol"), i32::from_be_bytes(*b"unpl")];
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

/// 满编十真人全径浸泡（capacity §7 批五）：187 模板同构——裸组装 → 真 TCP
/// 十客户端 → -ap/-random 选人 → 座位对位 AttackMove（每 DRIVE_EVERY tick
/// 一窗）→ GameOver。与批二 solo（AFK 人类低战斗密度）对偶：本测的负载
/// 画像 = 十 AI 英雄队战 + 全量兵线（192 进程内记档峰值 322 实体的全径
/// 版）——**p99/max 满编尾部**与满编带宽是本刀主问题。
///
/// 锚纪律（serve_map_tenhumans 同款）：winner==0（TCP 类 2026-11-06 重钉，
/// 与 bridge/solo 类同侧）；终局 tick 不钉（外驱落拍抖动 ±20）；50ms 预算
/// 护栏照挂——满编 p99 若破线即容量红线发现，正是本刀要测的。
const DRIVE_EVERY: u32 = 40;
const SLOT_COUNT: usize = 10;

#[tokio::test]
#[ignore = "满编十真人全径浸泡（release 快进 ~40s；十客户端队战 + 真图语料）"]
async fn tenhumans_full_path_performance_soak() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR"));
    let map = base.join(MAP);
    let game = base.join(GAME);
    if !map.is_file() || !game.is_dir() {
        eprintln!("跳过：缺少真图语料（满编浸泡需要 testdata）");
        return;
    }
    let total_start = Instant::now();
    let (addr, world, srv, stats_handle, probe) = spawn_solo_server_probed(4).await;

    // 十真人客户端连入（占满对局槽）
    let mut clients = Vec::new();
    for i in 0..SLOT_COUNT {
        let c = Client::connect(&addr, &format!("soak{i}"))
            .await
            .unwrap_or_else(|e| panic!("第 {i} 客户端应连上：{e:?}"));
        clients.push(c);
    }

    // ① 模式 + ② 选人（176 链同序）
    let started = Instant::now();
    for c in &clients {
        c.chat(0, "-ap").await.expect("-ap 应发出");
    }
    let ents0 = world.lock().unwrap().entities.len();
    wait_until(started, || {
        (world.lock().unwrap().entities.len() >= ents0 + 10).then_some(())
    })
    .await
    .expect("-ap 应点亮选择圈");
    wait_until(started, || {
        (world.lock().unwrap().tick >= RANDOM_GATE_TICK).then_some(())
    })
    .await
    .expect("RI2 门应打开");
    for c in &clients {
        c.chat(0, "-random").await.expect("-random 应发出");
    }
    wait_until(started, || {
        let w = world.lock().unwrap();
        (0..SLOT_COUNT as u8)
            .all(|s| hero_id_team_of(&w, s).is_some())
            .then_some(())
    })
    .await
    .expect("十英雄应落座");

    // ③ 驱动：窗推进判定（轮询步长会丢整除拍——tenhumans 首版教训）+
    //    座位对位发令（英雄经自家客户端，死英雄如实跳过）
    let mut sent = 0u64;
    let mut last_driven = 0u32;
    let outcome = loop {
        for c in clients.iter_mut() {
            while let Ok(Some(_)) = tokio::time::timeout(Duration::from_millis(0), c.recv()).await {
            }
        }
        if let Some(w) = world.lock().unwrap().winner {
            break w;
        }
        assert!(
            started.elapsed() < WALL_CAP,
            "{WALL_CAP:?} 内无终局（满编浸泡应正常收敛）"
        );
        let tick = world.lock().unwrap().tick;
        if tick >= last_driven + DRIVE_EVERY {
            last_driven = tick;
            let orders: Vec<(usize, u32, f32, f32)> = {
                let w = world.lock().unwrap();
                (0..SLOT_COUNT as u8)
                    .filter_map(|s| hero_id_team_of(&w, s).map(|h| (s, h)))
                    .filter_map(|(seat, (id, team))| {
                        ancient_pos_of(&w, 1 - team).map(|(ax, ay)| (seat as usize, id, ax, ay))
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
    let end_tick = world.lock().unwrap().tick;
    srv.abort();
    drop(clients);
    let total = total_start.elapsed();

    // 两颗观测：满编分布 + 满编带宽（真时等效 = 字节 ÷ (ticks/20)，10 连接）
    let stats = probe.snapshot();
    let sent_bytes = stats_handle.get(&stats_handle.sent_bytes);
    let lagged = stats_handle.get(&stats_handle.lagged_frames);
    let rejects = stats_handle.get(&stats_handle.rejected_cmds);
    let realtime_secs = end_tick as f64 / 20.0;
    let per_conn_kbps_rt = sent_bytes as f64 / 1024.0 / realtime_secs / 10.0;
    eprintln!(
        "OBS soak-ten: winner={outcome:?} tick={end_tick} sent={sent} 实体≈{} 总墙钟={:.1}s | \
         tick_us avg={:.0} p50={} p90={} p99={} max={} (n={}) | \
         带宽 {:.1} KB/s/连接（真时 {:.0}s）下行 {:.1} MiB | lagged={lagged} rejects={rejects}",
        world.lock().unwrap().entities.len(),
        total.as_secs_f64(),
        stats.avg_us,
        stats.p50_us,
        stats.p90_us,
        stats.p99_us,
        stats.max_us,
        stats.ticks,
        per_conn_kbps_rt,
        realtime_secs,
        sent_bytes as f64 / (1024.0 * 1024.0),
    );

    // 锚（TCP 类重钉同源）+ 预算护栏 + 命令面
    assert_eq!(outcome, 0, "TCP 类终局阵营（与 bridge/solo 类同侧 0）");
    assert!(end_tick < 288_000, "快进下应正常收敛");
    assert!(
        stats.max_us < 50_000,
        "满编单拍 {}µs 超 20Hz 预算",
        stats.max_us
    );
    assert_eq!(rejects, 0, "座位对位发令不应有硬拒");
    assert!(sent >= 100, "真人 AttackMove 流应有足量提交（{sent}）");
}

/// 观察位池上量缩放（capacity §7 批七）：solo 整局 + **10 观察位**
/// （`with_spectator_cap(12)` 上量——v1 默认 4 座装不下）。三问：
/// ① 每观察位带宽是否随池规模持平（线性外推的合法性）；
/// ② 观察位/玩家分账比值在 10 座口径下是否仍 1.3× 附近（批六 2 座口径互证）；
/// ③ 每观察位的编码 CPU 增量（TickProbe 均值 vs 批二 solo 无观察位基线
///   0.84–0.98ms 的位移 ÷ 观察位数——观战计费的 CPU 侧）。
#[tokio::test]
#[ignore = "观察位缩放上探（release 快进 ~30s；20 连接排水 + 真图语料）"]
async fn spectator_scaling_ten_observer_soak() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR"));
    let map = base.join(MAP);
    let game = base.join(GAME);
    if !map.is_file() || !game.is_dir() {
        eprintln!("跳过：缺少真图语料（缩放上探需要 testdata）");
        return;
    }
    let total_start = Instant::now();
    let (addr, world, srv, stats_handle, probe) = spawn_solo_server_probed(12).await;

    // bots + AFK 人类（带宽件同构）+ 10 观察位全排水
    let mut bots = w3cli::solo::connect_bots(&addr, 9, Duration::from_secs(60))
        .await
        .expect("bot 军团应连上");
    let mut human = Client::connect(&addr, "scale-human")
        .await
        .expect("人类客户端应连上");
    assert_eq!(human.player, 9);
    let mut obs_drains = Vec::new();
    for i in 0..10u8 {
        let mut o = Client::connect_spectate(&addr, &format!("scale-obs{i}"))
            .await
            .unwrap_or_else(|e| panic!("观察位 {i} 应连上（cap 12）：{e:?}"));
        assert!(o.spectator);
        obs_drains.push(tokio::spawn(
            async move { while o.recv().await.is_some() {} },
        ));
    }
    let human_drain = tokio::spawn(async move { while human.recv().await.is_some() {} });

    let world_drv = world.clone();
    let drv = tokio::spawn(async move {
        let opts = w3cli::solo::SoloOpts {
            wall_cap: Some(WALL_CAP),
            ..Default::default()
        };
        w3cli::solo::drive_with(&mut bots, &world_drv, &opts).await
    });
    let started = Instant::now();
    wait_until(started, || {
        (world.lock().unwrap().tick >= RANDOM_GATE_TICK).then_some(())
    })
    .await
    .expect("RI2 门应打开");
    wait_until(started, || {
        let w = world.lock().unwrap();
        (0..9u8)
            .all(|s| hero_id_team_of(&w, s).is_some())
            .then_some(())
    })
    .await
    .expect("9 bot 英雄应落座（人类 AFK 零令）");

    let outcome = tokio::time::timeout(WALL_CAP, drv)
        .await
        .expect("驱动器应在墙钟界内返回")
        .expect("驱动任务不应 panic")
        .expect("局应打到终局");
    let end_tick = world.lock().unwrap().tick;
    srv.abort();
    for d in obs_drains {
        d.abort();
    }
    human_drain.abort();
    let total = total_start.elapsed();

    // 分账与缩放读数
    let by_conn = stats_handle.sent_bytes_by_conn();
    let players_b: Vec<u64> = by_conn
        .iter()
        .filter(|(p, _)| **p < 10)
        .map(|(_, b)| *b)
        .collect();
    let observers_b: Vec<u64> = by_conn
        .iter()
        .filter(|(p, _)| **p >= 12)
        .map(|(_, b)| *b)
        .collect();
    let avg = |v: &[u64]| v.iter().sum::<u64>() as f64 / v.len().max(1) as f64;
    let (plr_avg, obs_avg) = (avg(&players_b), avg(&observers_b));
    let (obs_min, obs_max) = (
        *observers_b.iter().min().unwrap_or(&0),
        *observers_b.iter().max().unwrap_or(&0),
    );
    let realtime_secs = end_tick as f64 / 20.0;
    let obs_kbps = obs_avg / 1024.0 / realtime_secs;
    let tick_stats = probe.snapshot();
    let joins = stats_handle.get(&stats_handle.joins);
    eprintln!(
        "OBS scale: winner={:?} tick={} joins={} 总墙钟={:.1}s | \
         观察位 10 座：均值 {:.1} MiB（{:.1} KB/s 真时）min/max {:.2} | \
         比值 {:.2}×玩家 | tick avg {:.0}µs p50={} p99={}（10 座 vs 批二无观察位 0.84–0.98ms 基线）",
        outcome.winner,
        end_tick,
        joins,
        total.as_secs_f64(),
        obs_avg / (1024.0 * 1024.0),
        obs_kbps,
        obs_min as f64 / obs_max.max(1) as f64,
        obs_avg / plr_avg.max(1.0),
        tick_stats.avg_us,
        tick_stats.p50_us,
        tick_stats.p99_us,
    );

    assert_eq!(outcome.winner, Some(0), "solo 整局锚");
    assert_eq!(joins, 20, "10 玩家 + 10 观察位应全部入局");
    assert_eq!(observers_b.len(), 10, "10 观察位分账全在册");
    assert!(
        observers_b.iter().all(|&b| b > 0),
        "观察位零缺席（每座都有全景流）"
    );
    // 线性外推的合法性：座间差异 <5%（同帧同视图下每座成本应一致）
    assert!(
        obs_min as f64 / obs_max.max(1) as f64 > 0.95,
        "观察位座间带宽差应 <5%：min {obs_min} max {obs_max}"
    );
}
