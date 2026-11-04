//! 服务端侧：连接接受 + 20Hz 模拟任务 + 有界下发（`server` 特性，默认开启）
//!
//! 只有这里链接 `w3server`/`w3sim`。客户端（`client` 特性路径）不链接模拟核心。

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Error as IoError, ErrorKind, Result as IoResult};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::io::AsyncWriteExt;
use tokio::net::tcp::OwnedWriteHalf;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, oneshot};

use w3proto::{ClientMsg, Order, PlayerId, ServerMsg, Tick, TICK_RATE_HZ};
use w3server::{Match, SessionSlots};

use crate::frame::{read_frame, write_frame};
use crate::OUTBOX_DEPTH;

/// 控制通道深度（会话事件 + 命令批）
const CTRL_DEPTH: usize = 256;
/// 对局玩家槽位数（DotA 10 人局 = 5v5；DoD「12 槽」的另两位是
/// 裁判观察位——观察位走下方独立池）。2.6 组局刀：6→10
pub const SLOT_COUNT: usize = 10;
/// 观察位容量：id 从 SLOT_COUNT 起连续分配（10..=13），与玩家槽不重叠
pub const SPECTATOR_COUNT: usize = 4;

/// 正常运行的模拟步长（毫秒）：20Hz
fn default_tick_ms() -> u64 {
    (1000 / TICK_RATE_HZ.max(1)).max(1) as u64
}

// ---------------------------------------------------------------- 统计

/// 服务端计数器（运维/测试用；全部原子，无锁读）
#[derive(Debug, Default)]
pub struct Stats {
    pub joins: AtomicU64,
    pub leaves: AtomicU64,
    /// 被拒绝的槽位申请（满员）
    pub refused: AtomicU64,
    /// 被拒绝的命令（越权/不合法的 ack_tick/过期 seq/生效期失败）
    pub rejected_cmds: AtomicU64,
    /// 生效期迟到拒绝（目标已死/越界——命令合法但落地时失效；七十一刀起
    /// 与硬拒分账：真实碰撞散开后攻击有飞行时间，mid-flight 死亡是常态）
    pub apply_late_cmds: AtomicU64,
    /// 其中"目标不可见"的拒绝（UnseenTarget）。lawful 客户端也会偶发：
    /// 依据最新帧选中的目标，在命令落地前阵亡/出雾——这是新迷雾语义下的
    /// 合法现象，与越权/配额等硬拒绝分开统计，测试各断言各的
    pub unseen_target_rejects: AtomicU64,
    /// 因下行队列满被丢弃的帧（背压信号）
    pub lagged_frames: AtomicU64,
    /// 坏帧/坏负载（超长、垃圾、非 Join 首帧）
    pub bad_frames: AtomicU64,
}

impl Stats {
    pub fn get(&self, v: &AtomicU64) -> u64 {
        v.load(Ordering::Relaxed)
    }
}

// ---------------------------------------------------------------- 会话槽台账

/// 会话槽台账的观测句柄（2.6）：读「会话槽→VM 16 槽布局」推导。
/// 与 [`Stats`] 同款 Arc 共享——sim_loop 事件馈线写、句柄侧读快照；
/// 生产消费（喂 VM 注入）归组局刀 glue，本面只出观测
#[derive(Clone)]
pub struct SlotLedger(Arc<Mutex<SessionSlots>>);

impl SlotLedger {
    /// 当前 16 槽布局快照（逐槽有真值；码 = common.j 常量，见 w3server）
    pub fn layout(&self) -> [w3server::SlotInfo; w3server::VM_SLOTS] {
        self.0.lock().expect("槽台账锁中毒").layout()
    }
}

// ---------------------------------------------------------------- 会话控制

enum Ctrl {
    Join {
        name: String,
        /// 观察位加入（观察槽池 + 全量视图；false = 玩家槽）
        spectator: bool,
        sink: mpsc::Sender<Vec<u8>>,
        reply: oneshot::Sender<Option<PlayerId>>,
    },
    Leave(PlayerId),
    Cmds {
        player: PlayerId,
        seq: u64,
        ack: Tick,
        orders: Vec<Order>,
    },
}

// ---------------------------------------------------------------- 服务端

/// 已绑定的服务端：先 `bind` 拿端口（测试用 0 端口），再 `run`
pub struct Server {
    listener: TcpListener,
    stats: Arc<Stats>,
    /// 模拟步长（毫秒）。正常运行取 [`TICK_RATE_HZ`] 的倒数；
    /// 集成测试调小它，就能在几秒内跑完一整局而不必真等 55 秒
    tick_ms: u64,
    /// 每次定时器唤醒推进的 tick 数（默认 1 = 实时）。
    ///
    /// 测试快进用：Windows 的定时器粒度约 15.6 ms，光靠把 `tick_ms` 调到 1
    /// 并不能变快；一次唤醒连推 N 个 tick 才能让"跑完一局"落到秒级。
    /// **模拟语义不变**——下发仍逐 tick 做，背压/丢帧/关键帧逻辑照旧。
    burst: u32,
    /// 录像输出目录（`None` = 不落盘）。对局结束时写一份 `.w3r`
    replay_dir: Option<PathBuf>,
    /// 录像哈希检查点间隔（tick）
    checkpoint_every: Tick,
    /// 观战延迟窗（tick；0 = 直播）——传给 Match::with_spectator_delay（4.2）
    spectator_delay: Tick,
    /// 会话槽台账（2.6）：座位事件 → VM 槽位真值推导。观测走
    /// [`SlotLedger`] 句柄（`stats()` 同款共享）；容量 = 玩家槽数，
    /// 观察位 id ≥ 容量天然不落台账
    slots: Arc<Mutex<SessionSlots>>,
    /// 对局构造器（ADR-0010）：在**模拟线程内**调用（返回的 Match 可含
    /// 非 Send 的脚本泵——不跨线程）。None = 合成 3v3 默认
    sim_factory: Option<Box<dyn FnOnce() -> Match + Send>>,
}

impl Server {
    pub async fn bind(addr: &str) -> IoResult<Self> {
        Self::bind_tuned(addr, default_tick_ms(), 1).await
    }

    /// 指定步长与每次唤醒推进的 tick 数（测试/压测用）
    pub async fn bind_tuned(addr: &str, tick_ms: u64, burst: u32) -> IoResult<Self> {
        let listener = TcpListener::bind(addr).await?;
        Ok(Self {
            listener,
            stats: Arc::new(Stats::default()),
            tick_ms: tick_ms.max(1),
            burst: burst.max(1),
            replay_dir: None,
            checkpoint_every: w3server::HASH_CHECKPOINT_EVERY,
            spectator_delay: 0,
            slots: Arc::new(Mutex::new(SessionSlots::new(SLOT_COUNT))),
            sim_factory: None,
        })
    }

    /// 对局结束时把录像写到 `dir`（目录不存在会自动创建）。
    ///
    /// 默认不落盘：无人值守的服务端不该悄悄往磁盘里写文件。
    pub fn with_replay_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.replay_dir = Some(dir.into());
        self
    }

    /// 调整录像的哈希检查点间隔（0 = 不记；定位疑难 bug 时设 1）
    pub fn with_checkpoint_every(mut self, every: Tick) -> Self {
        self.checkpoint_every = every;
        self
    }

    /// 观战延迟窗（4.2）：观察位看到的帧恒滞后实况 N tick。0 = 直播（默认）
    pub fn with_spectator_delay(mut self, ticks: Tick) -> Self {
        self.spectator_delay = ticks;
        self
    }

    /// 注入对局构造器（ADR-0010 A，serve --map 组装用）：在模拟线程内
    /// 调用——脚本泵（`ScriptedGame`，单线程 VM）可在其中构造，w3net
    /// 不依赖 w3bridge（组装函数由 w3cli 提供）
    pub fn with_sim(mut self, make: Box<dyn FnOnce() -> Match + Send>) -> Self {
        self.sim_factory = Some(make);
        self
    }

    pub fn local_addr(&self) -> IoResult<SocketAddr> {
        self.listener.local_addr()
    }

    pub fn stats(&self) -> Arc<Stats> {
        self.stats.clone()
    }

    /// 会话槽台账观测句柄（2.6）：`run` 消费 Server 前先取（`stats()` 同款）
    pub fn slot_ledger(&self) -> SlotLedger {
        SlotLedger(Arc::clone(&self.slots))
    }

    /// 接受连接直到出错（测试里 `spawn` + `abort` 收尾）
    pub async fn run(self) -> IoResult<()> {
        let (ctrl_tx, ctrl_rx) = mpsc::channel::<Ctrl>(CTRL_DEPTH);
        let stats = self.stats.clone();
        let slots = Arc::clone(&self.slots);
        let tick_ms = self.tick_ms;
        let burst = self.burst;
        let replay_dir = self.replay_dir.clone();
        let checkpoint_every = self.checkpoint_every;
        let spectator_delay = self.spectator_delay;
        // 模拟线程（ADR-0010 A）：独立 OS 线程 + current_thread runtime——
        // 脚本宿主的泵持有单线程 VM（ScriptedGame），不许跨 tokio 线程池
        // 漂移（Pump 因此不要求 Send）。连接处理仍在 tokio 线程池。
        // 线程生命周期：ctrl_tx 全部 drop（run 返回 / 调用方 abort）即
        // 循环退出——不 join，避免在 async 上下文里阻塞
        let mut factory = self.sim_factory;
        std::thread::spawn(move || {
            // 对局在模拟线程内构造（脚本泵不可跨线程——见 with_sim 注）
            let m = factory.take().map_or_else(Match::new_5v5, |f| f());
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_time()
                .build()
                .expect("模拟线程 runtime");
            rt.block_on(sim_loop(
                m,
                ctrl_rx,
                stats,
                slots,
                SimOpts {
                    tick_ms,
                    burst,
                    replay_dir,
                    checkpoint_every,
                    spectator_delay,
                },
            ));
        });

        loop {
            let (stream, _peer) = match self.listener.accept().await {
                Ok(v) => v,
                Err(e) => {
                    drop(ctrl_tx);
                    return Err(e);
                }
            };
            let tx = ctrl_tx.clone();
            let st = self.stats.clone();
            // 快进模式下（burst > 1）一次下发可能连出 burst 帧，队列深度要跟得上，
            // 否则每轮都在丢帧——那是快进造成的失真，不是背压该证明的东西
            let depth = (self.burst as usize).max(OUTBOX_DEPTH);
            tokio::spawn(async move {
                if let Err(e) = handle_conn(stream, tx, st, depth).await {
                    // 连接级错误不是服务级错误：坏客户端只死自己
                    let _ = e;
                }
            });
        }
    }
}

/// 阻塞式入口（CLI 用）：内部建 runtime。`replay_dir` 为 `None` 则不落盘
pub fn run_blocking(
    addr: &str,
    replay_dir: Option<PathBuf>,
    spectator_delay: Tick,
) -> IoResult<()> {
    run_blocking_with_sim(addr, replay_dir, spectator_delay, None)
}

/// 同 [`run_blocking`] + 对局构造器注入（ADR-0010，serve --map：组装层
/// 的脚本 Match 在模拟线程内构造——构造器闭包捕获装载参数，必须是 Send）
pub fn run_blocking_with_sim(
    addr: &str,
    replay_dir: Option<PathBuf>,
    spectator_delay: Tick,
    make: Option<Box<dyn FnOnce() -> Match + Send>>,
) -> IoResult<()> {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    rt.block_on(async {
        let mut srv = Server::bind(addr).await?;
        if let Some(dir) = &replay_dir {
            srv = srv.with_replay_dir(dir);
        }
        if spectator_delay > 0 {
            srv = srv.with_spectator_delay(spectator_delay);
        }
        if let Some(make) = make {
            srv = srv.with_sim(make);
        }
        println!(
            "监听     : {}（{}Hz，{} 槽位 + {} 观察位）",
            srv.local_addr()?,
            TICK_RATE_HZ,
            SLOT_COUNT,
            SPECTATOR_COUNT
        );
        println!(
            "录像     : {}",
            replay_dir
                .as_ref()
                .map(|d| format!("对局结束后写入 {}", d.display()))
                .unwrap_or_else(|| "不落盘（--replay-dir 可开启）".to_string())
        );
        println!(
            "观战延迟 : {}",
            if spectator_delay > 0 {
                format!(
                    "{spectator_delay} tick（{:.1} s）",
                    spectator_delay as f32 / w3proto::TICK_RATE_HZ as f32
                )
            } else {
                "直播（--spectate-delay 可开启）".to_string()
            }
        );
        srv.run().await
    })
}

/// 模拟任务的参数束（8 参压 4——clippy too_many_arguments，语义分组：
/// 节奏/配额/录像/观战延迟）
struct SimOpts {
    tick_ms: u64,
    burst: u32,
    replay_dir: Option<PathBuf>,
    checkpoint_every: Tick,
    spectator_delay: Tick,
}

/// 模拟任务：固定步长推进 + 会话/命令交接 + 有界下发
async fn sim_loop(
    m: Match,
    mut ctrl: mpsc::Receiver<Ctrl>,
    stats: Arc<Stats>,
    slots: Arc<Mutex<SessionSlots>>,
    opts: SimOpts,
) {
    let SimOpts {
        tick_ms,
        burst,
        replay_dir,
        checkpoint_every,
        spectator_delay,
    } = opts;
    let mut m = m.with_spectator_delay(spectator_delay);
    if replay_dir.is_some() {
        m.set_hash_checkpoints(checkpoint_every);
    }
    let mut replay_written = false;
    let mut free: BTreeSet<PlayerId> = (0..SLOT_COUNT as PlayerId).collect();
    // 观察槽池：id 6..=9。观察位不进 Match::slots（无所有权/录像/bots），
    // 视图在 Match 内部走全量无迷雾分支，命令照常 submit → NotInMatch
    let mut free_spec: BTreeSet<PlayerId> =
        (SLOT_COUNT as PlayerId..(SLOT_COUNT + SPECTATOR_COUNT) as PlayerId).collect();
    let mut sinks: BTreeMap<PlayerId, mpsc::Sender<Vec<u8>>> = BTreeMap::new();
    // 座位名册（4.1 断线重连）：离线**不删**——同名重连按它认回原座。
    // 与 sinks 的区别：sinks 只含在线连接，names 是"这个座曾经是谁"的记忆
    let mut names: BTreeMap<PlayerId, String> = BTreeMap::new();
    // 送不出去的终局消息（客户端队列满），逐 tick 重试直到送达
    let mut pending_over: BTreeMap<PlayerId, u8> = BTreeMap::new();
    let tick_ms = tick_ms.max(1);
    let mut interval = tokio::time::interval(Duration::from_millis(tick_ms));
    interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);

    loop {
        interval.tick().await;

        // —— 收集本 tick 窗口内的全部控制消息（非阻塞；到点即封口）——
        let mut cmds: Vec<(PlayerId, u64, Vec<Order>)> = Vec::new();
        loop {
            match ctrl.try_recv() {
                Ok(Ctrl::Join {
                    name,
                    spectator,
                    sink,
                    reply,
                }) => {
                    // 4.1 断线重连·认座优先：同名离线座直接认回（原座重挂），
                    // 否则才从空闲池按 id 升序分配（确定性）。
                    // 座位口径：观察位 id ≥ SLOT_COUNT，玩家槽 <——按请求侧别对号
                    let reclaim = names.iter().find(|(p, n)| {
                        **n == name
                            && !sinks.contains_key(p)
                            && (**p as usize >= SLOT_COUNT) == spectator
                    });
                    let p = match reclaim.map(|(p, _)| *p) {
                        Some(p) => p,
                        None => {
                            let pool = if spectator { &mut free_spec } else { &mut free };
                            let Some(p) = pool.iter().next().copied() else {
                                stats.refused.fetch_add(1, Ordering::Relaxed);
                                println!(
                                    "拒绝加入：{name}（{}满员）",
                                    if spectator { "观察位" } else { "" }
                                );
                                let _ = reply.send(None);
                                continue;
                            };
                            pool.remove(&p);
                            p
                        }
                    };
                    // reset_outbox / join_observer 就是"重连恢复"钩子：
                    // Welcome 重发 + 强制关键帧 + seq 清零，离线期积压不继承
                    if spectator {
                        m.join_observer(p);
                    } else {
                        m.reset_outbox(p);
                    }
                    let rejoin = names.insert(p, name.clone()).is_some();
                    sinks.insert(p, sink);
                    // 2.6 会话槽台账：玩家入座/认回 → PLAYING（观察位不在
                    // 玩家槽空间，id ≥ 台账容量天然 no-op，不馈）
                    if !spectator {
                        slots.lock().expect("槽台账锁中毒").mark_online(p as usize);
                    }
                    stats.joins.fetch_add(1, Ordering::Relaxed);
                    println!(
                        "{}：{name} → {}{p}",
                        if rejoin { "重连" } else { "加入" },
                        if spectator { "观察位 " } else { "槽位 " }
                    );
                    let _ = reply.send(Some(p));
                }
                Ok(Ctrl::Leave(p)) => {
                    // 2.6 台账：离座 → LEFT（座按名保留；观察位 id 超容量 no-op）
                    slots.lock().expect("槽台账锁中毒").mark_left(p as usize);
                    sinks.remove(&p);
                    pending_over.remove(&p);
                    m.drain(p); // 丢弃该玩家积压，避免重连者继承旧包
                                // 4.1：**不还池**——座位按名保留到对局结束（names 台账），
                                // 同名可认回、异名不可顶替。代价：中途退出的座烧死
                                // （新对局才回收）——与 DotA 语义同构（离线玩家的英雄
                                // 留在场地上，座位不容冒名者）
                    stats.leaves.fetch_add(1, Ordering::Relaxed);
                }
                Ok(Ctrl::Cmds {
                    player,
                    seq,
                    ack,
                    orders,
                }) => {
                    // ack 来自"未来"= 坏客户端；越权/过期 seq 由 Match 拒
                    if ack > m.world().tick {
                        stats.rejected_cmds.fetch_add(1, Ordering::Relaxed);
                        continue;
                    }
                    cmds.push((player, seq, orders));
                }
                Err(mpsc::error::TryRecvError::Empty) => break,
                Err(mpsc::error::TryRecvError::Disconnected) => return,
            }
        }

        // —— 定序应用：seq 由本层按连接自增，排序与"到达顺序"的脱钩在 Match 内部生效 ——
        for (p, seq, orders) in &cmds {
            let sim_orders: Vec<w3server::SimOrder> =
                orders.iter().map(w3server::order_from_wire).collect();
            let rejects = m.submit_seq(*p, *seq, &sim_orders);
            if !rejects.is_empty() {
                // 迟到目标族（七十一刀起合并容忍计数）：目标在命令落地前
                // 已亡且被清（NoSuchUnit）或存活但不可见（UnseenTarget）——
                // bot 按旧帧选目标，真实碰撞散开 + 飞行时间下是常态事件，
                // 与通道健康（配额/seq/越权）正交
                let unseen = rejects
                    .iter()
                    .filter(|r| {
                        matches!(
                            r.code(),
                            w3proto::RejectCode::UnseenTarget | w3proto::RejectCode::NoSuchUnit
                        )
                    })
                    .count() as u64;
                if unseen > 0 {
                    stats
                        .unseen_target_rejects
                        .fetch_add(unseen, Ordering::Relaxed);
                }
                stats
                    .rejected_cmds
                    .fetch_add(rejects.len() as u64 - unseen, Ordering::Relaxed);
                // 拒因回执。**可丢**：它只影响客户端的一行提示，不影响状态机，
                // 所以走 try_send 而不是 await——不能为了报错把 tick 卡住
                if let Some(sink) = sinks.get(p) {
                    for r in &rejects {
                        let _ = sink.try_send(ServerMsg::Rejected { code: r.code() }.encode());
                    }
                }
            }
        }

        // 一次唤醒推进 burst 个 tick（正常 = 1）。下发仍逐 tick 做：
        // 背压、丢帧、关键帧自愈的路径与实时完全一致，只是时钟被快进了
        for _ in 0..burst {
            m.tick();
            // 生效期拒绝（目标已死/越界）也计入拒绝数：命令合法不等于能执行
            let late = m.take_apply_errors();
            if !late.is_empty() {
                stats
                    .apply_late_cmds
                    .fetch_add(late.len() as u64, Ordering::Relaxed);
                for (_, p, e) in &late {
                    if let Some(sink) = sinks.get(p) {
                        let code = w3server::apply_error_code(*e);
                        let _ = sink.try_send(ServerMsg::Rejected { code }.encode());
                    }
                }
            }
            deliver(&mut m, &sinks, &mut pending_over, &stats);
        }

        // 对局结束就落一份录像（只写一次）。写盘失败不影响对局，只打日志
        if !replay_written {
            if let Some(dir) = &replay_dir {
                if m.world().winner.is_some() {
                    replay_written = true;
                    match write_replay(&m, dir) {
                        Ok(path) => println!("录像：{}", path.display()),
                        Err(e) => eprintln!("录像写入失败：{e}"),
                    }
                }
            }
        }
    }
}

/// 把当前对局的录像写进 `dir`，文件名带终局 tick 与哈希（同一局重复跑会得到同名文件）
fn write_replay(m: &Match, dir: &std::path::Path) -> IoResult<PathBuf> {
    let doc = m
        .replay_doc()
        .ok_or_else(|| IoError::other("对局未结束或录像被截断，拒绝写出半份录像"))?;
    std::fs::create_dir_all(dir)?;
    let tick = m.world().tick;
    let name = format!("replay-{tick:06}-{:016x}.w3r", m.world().hash());
    let path = dir.join(name);
    doc.save(&path).map_err(|e| IoError::other(e.to_string()))?;
    Ok(path)
}

/// 把一个 tick 的下行消息推给各连接：`try_send`，满了丢帧，绝不 await
fn deliver(
    m: &mut Match,
    sinks: &BTreeMap<PlayerId, mpsc::Sender<Vec<u8>>>,
    pending_over: &mut BTreeMap<PlayerId, u8>,
    stats: &Stats,
) {
    for (player, sink) in sinks {
        // GameOver 丢不得：上一轮没送出去的，先补
        if let Some(winner) = pending_over.get(player).copied() {
            if sink
                .try_send(ServerMsg::GameOver { winner }.encode())
                .is_ok()
            {
                pending_over.remove(player);
            }
        }
        for msg in m.drain(*player) {
            let over = match msg {
                ServerMsg::GameOver { winner } => Some(winner),
                _ => None,
            };
            if sink.try_send(msg.encode()).is_err() {
                stats.lagged_frames.fetch_add(1, Ordering::Relaxed);
                // 丢帧即失同步：让模拟端下一帧改发全量关键帧自愈
                m.mark_needs_keyframe(*player);
                if let Some(w) = over {
                    pending_over.insert(*player, w);
                }
            }
        }
    }
}

/// 单连接：首帧必须 Join → 申请槽位 → 读循环 + 写任务
async fn handle_conn(
    stream: TcpStream,
    ctrl: mpsc::Sender<Ctrl>,
    stats: Arc<Stats>,
    sink_depth: usize,
) -> IoResult<()> {
    stream.set_nodelay(true)?;
    let (mut rd, wr) = stream.into_split();
    let mut buf = Vec::new();

    // 首帧：Join 或 JoinSpectate（其余一律视为协议违规）
    let n = match read_frame(&mut rd, &mut buf).await {
        Ok(n) => n,
        Err(e) => {
            stats.bad_frames.fetch_add(1, Ordering::Relaxed);
            return Err(e);
        }
    };
    let (name, spectator) = match ClientMsg::decode(&buf[..n]) {
        Ok(ClientMsg::Join { name }) => (name, false),
        Ok(ClientMsg::JoinSpectate { name }) => (name, true),
        Ok(_) => {
            stats.bad_frames.fetch_add(1, Ordering::Relaxed);
            return Err(IoError::new(
                ErrorKind::InvalidData,
                "首帧必须是 Join/JoinSpectate",
            ));
        }
        Err(e) => {
            stats.bad_frames.fetch_add(1, Ordering::Relaxed);
            return Err(IoError::new(ErrorKind::InvalidData, e.to_string()));
        }
    };

    let (sink_tx, mut sink_rx) = mpsc::channel::<Vec<u8>>(sink_depth.max(1));
    let (reply_tx, reply_rx) = oneshot::channel();
    if ctrl
        .send(Ctrl::Join {
            name,
            spectator,
            sink: sink_tx,
            reply: reply_tx,
        })
        .await
        .is_err()
    {
        return Ok(());
    }
    let Some(player) = reply_rx.await.unwrap_or(None) else {
        // 满员：直接关连接（不占槽位、不占队列）
        return Ok(());
    };

    let writer: tokio::task::JoinHandle<()> = tokio::spawn(async move {
        let mut wr: OwnedWriteHalf = wr;
        while let Some(frame) = sink_rx.recv().await {
            if write_frame(&mut wr, &frame).await.is_err() {
                break;
            }
        }
        let _ = wr.shutdown().await;
    });

    // 读循环：命令批转交模拟任务；坏负载只影响本连接
    let mut seq = 0u64;
    let mut close_reason: Option<IoError> = None;
    loop {
        let n = match read_frame(&mut rd, &mut buf).await {
            Ok(n) => n,
            Err(e) => {
                close_reason = Some(e);
                break;
            }
        };
        match ClientMsg::decode(&buf[..n]) {
            Ok(ClientMsg::Commands { ack_tick, orders }) => {
                seq += 1;
                let sent = ctrl
                    .send(Ctrl::Cmds {
                        player,
                        seq,
                        ack: ack_tick,
                        orders,
                    })
                    .await;
                if sent.is_err() {
                    break;
                }
            }
            Ok(ClientMsg::Join { .. }) | Ok(ClientMsg::JoinSpectate { .. }) => {
                stats.bad_frames.fetch_add(1, Ordering::Relaxed); // 重复 Join：忽略
            }
            Err(_) => {
                stats.bad_frames.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    let _ = ctrl.send(Ctrl::Leave(player)).await;
    writer.abort();
    match close_reason {
        // 正常断开（对端关闭/坏帧）不算服务错误
        None => Ok(()),
        Some(e) if e.kind() == ErrorKind::UnexpectedEof => Ok(()),
        Some(e) if e.kind() == ErrorKind::InvalidData => Ok(()),
        Some(e) => Err(e),
    }
}
