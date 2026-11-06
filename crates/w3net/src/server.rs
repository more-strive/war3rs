//! 服务端侧：连接接受 + 20Hz 模拟任务 + 有界下发（`server` 特性，默认开启）
//!
//! 只有这里链接 `w3server`/`w3sim`。客户端（`client` 特性路径）不链接模拟核心。
//! 职责分域（第一百零八刀按职责四拆，纯重构）：[`stats`]（观测面：计数器 +
//! 槽台账句柄）/ [`sim`]（模拟任务：固定步长推进 + 会话交接 + 下发 + 录像落盘）/
//! [`conn`]（连接会话：首帧 Join → 读循环 + 写任务）。本文件是壳：公共 API
//! 与会话控制协议（[`Ctrl`]）。

mod conn;
mod ledger;
mod sim;
mod stats;

pub use stats::{SlotLedger, Stats};

use std::io::Result as IoResult;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use tokio::net::TcpListener;
use tokio::sync::{mpsc, oneshot};

use w3proto::{Order, PlayerId, Tick, TICK_RATE_HZ};
use w3server::{Match, SessionSlots};

use crate::OUTBOX_DEPTH;

/// 控制通道深度（会话事件 + 命令批）
const CTRL_DEPTH: usize = 256;
/// 对局玩家槽位数 = war3 最大 12 人形（2.6 组局刀：10→12——传输容量
/// 与对局容量解耦：**对局槽数由组装工厂的 Match::slots 决定**，本常数
/// 只是传输层愿意发多少张座。默认 5v5 工厂的局，第 11/12 张座会在
/// Join 时被「对局无此槽位」如实拒掉（server/sim.rs 哑座收口））
pub const SLOT_COUNT: usize = 12;
/// 观察位容量：id 从 SLOT_COUNT 起连续分配（12..=15），与玩家槽不重叠
/// ——12 玩家 + 4 观察位 = 16，与 VM 的 16 槽空间（VM_SLOTS）合满
pub const SPECTATOR_COUNT: usize = 4;

/// 正常运行的模拟步长（毫秒）：20Hz
fn default_tick_ms() -> u64 {
    (1000 / TICK_RATE_HZ.max(1)).max(1) as u64
}

// ---------------------------------------------------------------- 会话控制

/// 对局终局三件（P1-d1 终局观察面）：战报上报的数据源——
/// winner = 队号、tick = 终局 tick、hash = 终局世界哈希（确定性信任根，
/// §7「这局没被篡改是确定性函数」）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverInfo {
    pub winner: u8,
    pub tick: Tick,
    pub hash: u64,
}

/// 连接任务与模拟任务之间的控制协议（[`conn`] 产、[`sim`] 消费）
enum Ctrl {
    Join {
        name: String,
        /// 观察位加入（观察槽池 + 全量视图；false = 玩家槽）
        spectator: bool,
        /// 4.1 鉴权令牌：`None` = 老无令牌 Join；`Some` = JoinTok。
        /// 认座时与名册逐位比对（None==None 兼容；不符一律拒）
        token: Option<[u8; 16]>,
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
    /// 运行时调节观战延迟窗（4.2 余量，M6 运营面）：模拟任务在下一拍
    /// 封口时应用——不重建 Match，语义见 `Match::set_spectator_delay`
    SetSpectateDelay(Tick),
}

/// 运行时控制句柄（[`Server::control`] 取）：可跨线程/在 `run` 之后存活。
/// **best-effort**——控制通道满或服务已结束时静默丢弃（控制面不阻塞
/// 对局，也不该把运维指令丢进命令/回执通道）
#[derive(Clone)]
pub struct Control {
    tx: mpsc::Sender<Ctrl>,
}

impl Control {
    /// 调节观战延迟窗（tick；0 = 直播）。语义：调小快进、调大冻结到新
    /// 窗填满、调 0 冲完积压再直播（见 `w3server::Match::set_spectator_delay`）
    pub fn set_spectator_delay(&self, ticks: Tick) {
        let _ = self.tx.try_send(Ctrl::SetSpectateDelay(ticks));
    }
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
    /// 验收台账目录（`None` = 不记录，默认）：`<dir>/ledger.tsv` 全量
    /// 事件流（进出场/逐令/拒绝/帧账/终局——真人链第 4 条取证件）
    ledger_dir: Option<PathBuf>,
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
    /// 终局一次性回调（P1-d1）：winner 首现时在模拟线程触发——宿主
    /// 接战报上报（回调内自建小 runtime，别阻塞对局收尾）
    on_over: Option<Box<dyn FnOnce(OverInfo) + Send>>,
    /// 分配名单（P1-d2：lobby 定槽）——非空 = 进房须按名对槽，匿名者拒；
    /// 空 = 旧行为（先到先得，transport 测试口径）
    roster: Vec<(PlayerId, String)>,
    /// 进房窗（秒；到期未齐 → on_absent 报缺席）。None = 不判
    join_timeout: Option<u32>,
    on_absent: Option<Box<dyn FnOnce(Vec<PlayerId>) + Send>>,
    /// 控制通道两端（4.2 运行时调节）：`run` 把 rx 交给模拟线程、tx 留在
    /// 连接循环里保活；[`Server::control`] 克隆 tx 给外部运维面
    ctrl_tx: mpsc::Sender<Ctrl>,
    ctrl_rx: mpsc::Receiver<Ctrl>,
    /// 观察位池容量（capacity §7 批七）：默认 [`SPECTATOR_COUNT`]，
    /// [`Server::with_spectator_cap`] 上调——观察位不进 VM/台账/录像，
    /// 仅影响池范围与下行编码成本（缩放实证见 capacity §2 批七条目）
    spectator_cap: usize,
}

impl Server {
    pub async fn bind(addr: &str) -> IoResult<Self> {
        Self::bind_tuned(addr, default_tick_ms(), 1).await
    }

    /// 指定步长与每次唤醒推进的 tick 数（测试/压测用）
    pub async fn bind_tuned(addr: &str, tick_ms: u64, burst: u32) -> IoResult<Self> {
        let listener = TcpListener::bind(addr).await?;
        // 控制通道在 bind 时建立：外部可在 run 之前/之后拿句柄调参
        let (ctrl_tx, ctrl_rx) = mpsc::channel::<Ctrl>(CTRL_DEPTH);
        Ok(Self {
            listener,
            stats: Arc::new(Stats::default()),
            tick_ms: tick_ms.max(1),
            burst: burst.max(1),
            replay_dir: None,
            ledger_dir: None,
            checkpoint_every: w3server::HASH_CHECKPOINT_EVERY,
            spectator_delay: 0,
            slots: Arc::new(Mutex::new(SessionSlots::new(SLOT_COUNT))),
            sim_factory: None,
            on_over: None,
            roster: Vec::new(),
            join_timeout: None,
            on_absent: None,
            ctrl_tx,
            ctrl_rx,
            spectator_cap: SPECTATOR_COUNT,
        })
    }

    /// 对局结束时把录像写到 `dir`（目录不存在会自动创建）。
    ///
    /// 默认不落盘：无人值守的服务端不该悄悄往磁盘里写文件。
    pub fn with_replay_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.replay_dir = Some(dir.into());
        self
    }

    /// 验收台账（真人链第 4 条基建）：把全量事件流写进 `<dir>/ledger.tsv`
    /// （进出场/逐令提交/受理与生效期拒绝/周期帧账/终局——报告面，IO
    /// 失败降级空台账不影响对局）。默认不记录
    pub fn with_ledger_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.ledger_dir = Some(dir.into());
        self
    }

    /// 观察位池容量（capacity §7 批七）：默认 [`SPECTATOR_COUNT`]（4）。
    /// 观察位不进 VM 16 槽/台账/录像——扩容零耦合，代价只是每观察位
    /// 一份全景帧的下行编码（缩放曲线见 capacity-and-performance.md）
    pub fn with_spectator_cap(mut self, cap: usize) -> Self {
        self.spectator_cap = cap;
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

    /// 终局回调（P1-d1）：对局 winner 首现时带 [`OverInfo`]（终局 tick/
    /// 哈希/胜者）触发一次——宿主在这里接战报上报（4.5 战报管道）。
    /// best-effort：回调 panic 不影响对局（模拟线程收尾前 take 出调）
    pub fn with_on_over(mut self, f: Box<dyn FnOnce(OverInfo) + Send>) -> Self {
        self.on_over = Some(f);
        self
    }

    /// 分配名单（P1-d2）：lobby 建局时把「槽位 → 玩家名」一次定死——
    /// 进房按名对槽（不在名册拒、槽被占拒），槽位布局 = 平台名单，
    /// 不再是先到先得。观察位不受限
    pub fn with_roster(mut self, roster: Vec<(PlayerId, String)>) -> Self {
        self.roster = roster;
        self
    }

    /// 进房窗（P1-d2，架构 §5 ⑤「join_timeout 未到齐 → 报缺席」）：
    /// `secs` 后仍未入册的槽位经回调一次上报（墙钟只在控制面——模拟
    /// 路径零接触）
    pub fn with_join_timeout(
        mut self,
        secs: u32,
        on_absent: Box<dyn FnOnce(Vec<PlayerId>) + Send>,
    ) -> Self {
        self.join_timeout = Some(secs);
        self.on_absent = Some(on_absent);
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

    /// 运行时控制句柄（4.2 余量）：观战延迟等运营参数可在对局中途调节。
    /// 句柄可与模拟线程并存——持有它不会阻止 `run` 返回；全部句柄与
    /// Server 都 drop 后控制通道关闭，模拟线程随之退出
    pub fn control(&self) -> Control {
        Control {
            tx: self.ctrl_tx.clone(),
        }
    }

    /// 接受连接直到出错（测试里 `spawn` + `abort` 收尾）
    pub async fn run(self) -> IoResult<()> {
        let Server {
            listener,
            stats,
            tick_ms,
            burst,
            replay_dir,
            ledger_dir,
            checkpoint_every,
            spectator_delay,
            spectator_cap,
            slots,
            sim_factory,
            on_over,
            roster,
            join_timeout,
            on_absent,
            ctrl_tx,
            ctrl_rx,
        } = self;
        let stats = stats.clone();
        let stats_sim = Arc::clone(&stats);
        let slots = Arc::clone(&slots);
        let replay_dir = replay_dir.clone();
        let ledger_dir = ledger_dir.clone();
        // 模拟线程（ADR-0010 A）：独立 OS 线程 + current_thread runtime——
        // 脚本宿主的泵持有单线程 VM（ScriptedGame），不许跨 tokio 线程池
        // 漂移（Pump 因此不要求 Send）。连接处理仍在 tokio 线程池。
        // 线程生命周期：ctrl_tx 全部 drop（run 返回 / 调用方 abort）即
        // 循环退出——不 join，避免在 async 上下文里阻塞
        let mut factory = sim_factory;
        std::thread::spawn(move || {
            // 对局在模拟线程内构造（脚本泵不可跨线程——见 with_sim 注）
            let m = factory.take().map_or_else(Match::new_5v5, |f| f());
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("模拟线程 runtime");
            rt.block_on(sim::sim_loop(
                m,
                ctrl_rx,
                stats_sim,
                slots,
                sim::SimOpts {
                    tick_ms,
                    burst,
                    replay_dir,
                    ledger_dir,
                    checkpoint_every,
                    spectator_delay,
                    spectator_cap,
                    on_over,
                    roster,
                    join_timeout,
                    on_absent,
                },
            ));
        });

        loop {
            let (stream, _peer) = match listener.accept().await {
                Ok(v) => v,
                Err(e) => {
                    drop(ctrl_tx);
                    return Err(e);
                }
            };
            let tx = ctrl_tx.clone();
            let st = stats.clone();
            // 快进模式下（burst > 1）一次下发可能连出 burst 帧，队列深度要跟得上，
            // 否则每轮都在丢帧——那是快进造成的失真，不是背压该证明的东西
            let depth = (burst as usize).max(OUTBOX_DEPTH);
            tokio::spawn(async move {
                if let Err(e) = conn::handle_conn(stream, tx, st, depth).await {
                    // 连接级错误不是服务级错误：坏客户端只死自己
                    let _ = e;
                }
            });
        }
    }
}

/// 阻塞式入口（CLI 用）：内部建 runtime。`replay_dir` 为 `None` 则不落盘；
/// `tick_ms`/`burst` = 节奏（50/1 = 实时 20Hz，e2e 快进形 bind_tuned(5, 20)）
pub fn run_blocking(
    addr: &str,
    replay_dir: Option<PathBuf>,
    spectator_delay: Tick,
    tick_ms: u64,
    burst: u32,
) -> IoResult<()> {
    run_blocking_with_sim(
        addr,
        replay_dir,
        None,
        spectator_delay,
        tick_ms,
        burst,
        None,
    )
}

/// 同 [`run_blocking`] + 对局构造器注入（ADR-0010，serve --map：组装层
/// 的脚本 Match 在模拟线程内构造——构造器闭包捕获装载参数，必须是 Send）
/// `ledger_dir` = 验收台账目录（`None` 不记录——见 [`Server::with_ledger_dir`]）
pub fn run_blocking_with_sim(
    addr: &str,
    replay_dir: Option<PathBuf>,
    ledger_dir: Option<PathBuf>,
    spectator_delay: Tick,
    tick_ms: u64,
    burst: u32,
    make: Option<Box<dyn FnOnce() -> Match + Send>>,
) -> IoResult<()> {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    rt.block_on(async {
        let mut srv = Server::bind_tuned(addr, tick_ms, burst).await?;
        if let Some(dir) = &replay_dir {
            srv = srv.with_replay_dir(dir);
        }
        if let Some(dir) = &ledger_dir {
            srv = srv.with_ledger_dir(dir);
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
        if tick_ms != default_tick_ms() || burst != 1 {
            println!(
                "节奏     : 每 {tick_ms}ms 推 {burst} tick（快进档，模拟语义不变——回放/对拍与实时同径）"
            );
        }
        println!(
            "录像     : {}",
            replay_dir
                .as_ref()
                .map(|d| format!("对局结束后写入 {}", d.display()))
                .unwrap_or_else(|| "不落盘（--replay-dir 可开启）".to_string())
        );
        println!(
            "验收台账 : {}",
            ledger_dir
                .as_ref()
                .map(|d| format!("全程写入 {}", d.join("ledger.tsv").display()))
                .unwrap_or_else(|| "不记录（--ledger 可开启）".to_string())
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
