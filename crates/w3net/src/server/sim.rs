//! 模拟任务域：固定步长推进 + 会话/命令交接 + 有界下发 + 终局录像落盘。
//! 在独立 OS 线程的 current_thread runtime 上跑（ADR-0010 A：脚本泵持有
//! 单线程 VM，不许跨 tokio 线程池漂移）——线程的拉起在 [`super::Server::run`]。

use std::collections::{BTreeMap, BTreeSet};
use std::io::{Error as IoError, Result as IoResult};
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::mpsc;
use w3proto::{Order, PlayerId, ServerMsg, Tick};
use w3server::{Match, SessionSlots};

use super::{ledger::Ledger, Ctrl, Stats, SLOT_COUNT};

/// 模拟任务的参数束（8 参压 4——clippy too_many_arguments，语义分组：
/// 节奏/配额/录像/观战延迟）
pub(super) struct SimOpts {
    pub(super) tick_ms: u64,
    pub(super) burst: u32,
    pub(super) replay_dir: Option<PathBuf>,
    /// 验收台账目录（None = 不记录）——真人链第 4 条「记录每项操作、
    /// 拒绝和网络流」的取证件（事件族见 [`Ledger`] 文档）
    pub(super) ledger_dir: Option<PathBuf>,
    /// 终局一次性回调（P1-d1）：winner 首现触发
    pub(super) on_over: Option<Box<dyn FnOnce(super::OverInfo) + Send>>,
    /// 分配名单（P1-d2）：非空 = 进房按名对槽
    pub(super) roster: Vec<(PlayerId, String)>,
    /// 进房窗秒数（None = 不判）
    pub(super) join_timeout: Option<u32>,
    pub(super) on_absent: Option<Box<dyn FnOnce(Vec<PlayerId>) + Send>>,
    pub(super) checkpoint_every: Tick,
    pub(super) spectator_delay: Tick,
    /// 观察位池容量（capacity §7 批七：默认 [`SPECTATOR_COUNT`]，运营
    /// 可上调——观察位 id 不进 VM/台账/录像，扩容零耦合，仅影响
    /// `free_spec` 池的分配范围与下行编码成本）
    pub(super) spectator_cap: usize,
}

/// 模拟任务：固定步长推进 + 会话/命令交接 + 有界下发
pub(super) async fn sim_loop(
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
        ledger_dir,
        checkpoint_every,
        spectator_delay,
        spectator_cap,
        on_over,
        roster,
        join_timeout,
        on_absent,
    } = opts;
    let mut on_over = on_over;
    let mut on_absent = on_absent;
    // 名册：槽位来自平台名单（空表 = 旧先到先得行为）
    let roster_of: BTreeMap<String, PlayerId> =
        roster.iter().map(|(p, n)| (n.clone(), *p)).collect();
    let deadline =
        join_timeout.map(|s| std::time::Instant::now() + Duration::from_secs(u64::from(s)));
    let mut m = m.with_spectator_delay(spectator_delay);
    if replay_dir.is_some() {
        m.set_hash_checkpoints(checkpoint_every);
    }
    let mut replay_written = false;
    let mut free: BTreeSet<PlayerId> = if roster.is_empty() {
        (0..SLOT_COUNT as PlayerId).collect()
    } else {
        roster.iter().map(|(p, _)| *p).collect()
    };
    // 观察槽池：id 从 SLOT_COUNT 起连续分配（默认 4 与 VM 16 槽合满；
    // 批七起容量可配——观察位不进 Match::slots/VM/台账/录像，扩容仅
    // 影响本池与下行编码成本）。观察位不进 Match::slots（无所有权/
    // 录像/bots），视图在 Match 内部走全量无迷雾分支，命令照常
    // submit → NotInMatch
    let spec_cap = spectator_cap.max(1) as PlayerId;
    let mut free_spec: BTreeSet<PlayerId> =
        (SLOT_COUNT as PlayerId..(SLOT_COUNT as PlayerId + spec_cap)).collect();
    let mut sinks: BTreeMap<PlayerId, mpsc::Sender<Vec<u8>>> = BTreeMap::new();
    // 座位名册（4.1 断线重连 + 鉴权）：离线**不删**——同名重连按它认回
    // 原座，且**令牌必须相符**（None==None 兼容无鉴权；带令牌占的座，
    // 无令牌/异令牌一律拒——闭「同名即本人」冒名洞）。与 sinks 的区别：
    // sinks 只含在线连接，names 是"这个座曾经是谁"的记忆（含其令牌）
    let mut names: BTreeMap<PlayerId, (String, Option<[u8; 16]>)> = BTreeMap::new();
    // 送不出去的终局消息（客户端队列满），逐 tick 重试直到送达
    let mut pending_over: BTreeMap<PlayerId, u8> = BTreeMap::new();
    // 验收台账（169 刀）：全部采点在本循环既有汇流处旁听，零判定逻辑
    let mut ledger = Ledger::open(ledger_dir.as_deref());
    let mut ledger_over_written = false;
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
                    token,
                    sink,
                    reply,
                }) => {
                    // P1-d2 名册闸：非观察位须在分配名单里，槽位由名册定
                    // （不在册 → 拒；槽已被他人占 → 拒）——先于认座判断：
                    // 名册里的名字才可能认回
                    let roster_slot: Option<PlayerId> = if spectator || roster_of.is_empty() {
                        // 观察位不受名册限；空名册 = 旧行为（自由分配）
                        None
                    } else {
                        match roster_of.get(&name) {
                            Some(&p) => {
                                if sinks.contains_key(&p) {
                                    stats.refused.fetch_add(1, Ordering::Relaxed);
                                    println!("拒绝加入：{name}（名册槽 {p} 已被占用）");
                                    ledger.join_refused(&name, "名册槽被占");
                                    let _ = reply.send(None);
                                    continue;
                                }
                                Some(p)
                            }
                            None => {
                                stats.refused.fetch_add(1, Ordering::Relaxed);
                                println!("拒绝加入：{name}（不在本局名册）");
                                ledger.join_refused(&name, "不在名册");
                                let _ = reply.send(None);
                                continue;
                            }
                        }
                    };
                    // 4.1 断线重连·认座优先：同名离线座直接认回（原座重挂），
                    // 否则才从空闲池按 id 升序分配（确定性）。
                    // 座位口径：观察位 id ≥ SLOT_COUNT，玩家槽 <——按请求侧别对号
                    let reclaim = names.iter().find(|(p, (n, seat_tok))| {
                        **n == name
                            && !sinks.contains_key(p)
                            && (**p as usize >= SLOT_COUNT) == spectator
                            // 鉴权：占座令牌与来件令牌相符（None==None 兼容
                            // 无鉴权档；Some≠None / Some≠Some 一律不认）
                            && *seat_tok == token
                    });
                    // 令牌不符的同名座存在但不可认——区分「满员」与「鉴权拒」
                    // 的拒绝原因（日志面），对连接的结果同为关连接
                    if reclaim.is_none()
                        && names.iter().any(|(p, (n, seat_tok))| {
                            *n == name
                                && !sinks.contains_key(p)
                                && (*p as usize >= SLOT_COUNT) == spectator
                                && *seat_tok != token
                        })
                    {
                        stats.refused.fetch_add(1, Ordering::Relaxed);
                        println!("拒绝加入：{name}（同名座令牌不符）");
                        ledger.join_refused(&name, "令牌不符");
                        let _ = reply.send(None);
                        continue;
                    }
                    let p = match reclaim.map(|(p, _)| *p) {
                        Some(p) => p,
                        None if roster_slot.is_some() => {
                            let p = roster_slot.expect("分支已判 Some");
                            free.remove(&p);
                            p
                        }
                        None => {
                            let pool = if spectator { &mut free_spec } else { &mut free };
                            let Some(p) = pool.iter().next().copied() else {
                                stats.refused.fetch_add(1, Ordering::Relaxed);
                                println!(
                                    "拒绝加入：{name}（{}满员）",
                                    if spectator { "观察位" } else { "" }
                                );
                                ledger.join_refused(&name, "满员");
                                let _ = reply.send(None);
                                continue;
                            };
                            pool.remove(&p);
                            p
                        }
                    };
                    // 2.6 组局刀·哑座收口：传输池容量（SLOT_COUNT=12）与对局
                    // 槽数（Match::slots，由组装工厂决定——默认 5v5 = 10）解耦后，
                    // 池里有座但局里无槽的座位此前会连上却永远收不到 Welcome
                    // （reset_outbox 对无槽座不发）——哑座还池 + 如实拒，与满员
                    // 同径。认回不受影响：曾入座的座位当时必已过此闸（对局槽
                    // 只增不减）。观察位走独立池，不经此闸
                    if !spectator && m.slot_of(p).is_none() {
                        free.insert(p);
                        stats.refused.fetch_add(1, Ordering::Relaxed);
                        println!("拒绝加入：{name}（对局无槽位 {p}）");
                        ledger.join_refused(&name, "对局无此槽位");
                        let _ = reply.send(None);
                        continue;
                    }
                    // reset_outbox / join_observer 就是"重连恢复"钩子：
                    // Welcome 重发 + 强制关键帧 + seq 清零，离线期积压不继承
                    if spectator {
                        m.join_observer(p);
                    } else {
                        m.reset_outbox(p);
                    }
                    let rejoin = names.insert(p, (name.clone(), token)).is_some();
                    ledger.join(m.world().tick, p, &name, spectator, rejoin);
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
                    if let Some((n, _)) = names.get(&p) {
                        ledger.leave(m.world().tick, p, n);
                    }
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
                        ledger.future_ack(m.world().tick, player, ack);
                        continue;
                    }
                    cmds.push((player, seq, orders));
                }
                Ok(Ctrl::SetSpectateDelay(ticks)) => {
                    // 4.2 余量：下一拍封口即生效（不重建 Match；帧账语义见
                    // Match::set_spectator_delay）
                    m.set_spectator_delay(ticks);
                }
                Err(mpsc::error::TryRecvError::Empty) => break,
                Err(mpsc::error::TryRecvError::Disconnected) => return,
            }
        }

        // —— 定序应用：seq 由本层按连接自增，排序与"到达顺序"的脱钩在 Match 内部生效 ——
        for (p, seq, orders) in &cmds {
            // 台账 C 行：逐令一行（「记录每项操作」的原子单位）
            let tick_now = m.world().tick;
            for o in orders.iter() {
                ledger.cmd(tick_now, *p, *seq, o);
            }
            let sim_orders: Vec<w3server::SimOrder> =
                orders.iter().map(w3server::order_from_wire).collect();
            let rejects = m.submit_seq(*p, *seq, &sim_orders);
            for r in &rejects {
                ledger.reject(tick_now, *p, r);
            }
            if !rejects.is_empty() {
                // 迟到目标族（七十一刀起合并容忍计数）：目标在命令落地前
                // 已亡且被清（NoSuchUnit）或存活但不可见（UnseenTarget）——
                // bot 按旧帧选目标，真实碰撞散开 + 飞行时间下是常态事件，
                // 与通道健康（配额/seq/越权）正交
                let unseen = rejects
                    .iter()
                    .filter(|r| {
                        matches!(
                            r,
                            w3server::Reject::UnseenTarget(_) | w3server::Reject::NoSuchUnit(_)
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
                        let enc = ServerMsg::Rejected { code: r.code() }.encode();
                        let n = enc.len() as u64;
                        if sink.try_send(enc).is_ok() {
                            stats.sent_bytes.fetch_add(n, Ordering::Relaxed);
                            stats.record_conn(*p, n);
                        }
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
                let tick_now = m.world().tick;
                for (_, p, e) in &late {
                    ledger.apply_err(tick_now, *p, w3server::apply_error_code(*e));
                    if let Some(sink) = sinks.get(p) {
                        let code = w3server::apply_error_code(*e);
                        let enc = ServerMsg::Rejected { code }.encode();
                        let n = enc.len() as u64;
                        if sink.try_send(enc).is_ok() {
                            stats.sent_bytes.fetch_add(n, Ordering::Relaxed);
                            stats.record_conn(*p, n);
                        }
                    }
                }
            }
            deliver(&mut m, &sinks, &mut pending_over, &stats, &mut ledger);
        }

        // 周期帧账（F 行 = 常规 flush 点）
        ledger.maybe_frames(m.world().tick);

        // 终局观察面（P1-d1）：winner 首现即触发一次性回调（战报管道的
        // 数据源）。回调自建小 runtime 上报——不阻塞对局收尾路径。
        // **锁纪律**：scruitinee 里的 world() 守卫活到整个 if 体（83 刀
        // 死锁四型①）——先在独立语句取值再判
        // 进房窗到期（P1-d2）：名册槽仍未入册 → 一次性报缺席（架构 §5 ⑤
        // 「join_timeout 未到齐 → gs 报缺席 → lobby 判负/回队列」）
        if let Some(dl) = deadline {
            if std::time::Instant::now() >= dl {
                // 到期即封口：全齐 = 静默收枪（不空报缺席）
                if let Some(f) = on_absent.take() {
                    let missing: Vec<PlayerId> = roster
                        .iter()
                        .map(|(p, _)| *p)
                        .filter(|p| !names.contains_key(p))
                        .collect();
                    if !missing.is_empty() {
                        f(missing);
                    }
                }
            }
        }
        let over_winner = m.world().winner;
        // 台账 O 行（终局收口证据）：winner 首现即写，与 on_over 回调独立
        if let Some(winner) = over_winner {
            if !ledger_over_written {
                ledger_over_written = true;
                let (tick, hash) = {
                    let w = m.world();
                    (w.tick, w.hash())
                };
                ledger.over(tick, winner, hash);
            }
        }
        if let (Some(f), Some(winner)) = (on_over.take(), over_winner) {
            let (tick, hash) = {
                let w = m.world();
                (w.tick, w.hash())
            };
            f(super::OverInfo { winner, tick, hash });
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
    ledger: &mut Ledger,
) {
    for (player, sink) in sinks {
        // GameOver 丢不得：上一轮没送出去的，先补
        if let Some(winner) = pending_over.get(player).copied() {
            let enc = ServerMsg::GameOver { winner }.encode();
            let n = enc.len() as u64;
            if sink.try_send(enc).is_ok() {
                stats.sent_bytes.fetch_add(n, Ordering::Relaxed);
                stats.record_conn(*player, n);
                pending_over.remove(player);
            }
        }
        for msg in m.drain(*player) {
            let over = match msg {
                ServerMsg::GameOver { winner } => Some(winner),
                _ => None,
            };
            ledger.frame_sent();
            let enc = msg.encode();
            let n = enc.len() as u64;
            if sink.try_send(enc).is_ok() {
                // 字节计费（capacity §7 批三全局 + 批六分账）：只在真入队时计
                stats.sent_bytes.fetch_add(n, Ordering::Relaxed);
                stats.record_conn(*player, n);
            } else {
                stats.lagged_frames.fetch_add(1, Ordering::Relaxed);
                ledger.frame_lagged();
                // 丢帧即失同步：让模拟端下一帧改发全量关键帧自愈
                m.mark_needs_keyframe(*player);
                ledger.frame_keyframe();
                if let Some(w) = over {
                    pending_over.insert(*player, w);
                }
            }
        }
    }
}
