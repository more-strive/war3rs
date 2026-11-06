//! `serve --map --solo` 的 bot 驱动器（轨道⑩ S1，docs/SOLO.md）：单人
//! 组局的「另外九个人」。9 个内置客户端按 tenhumans 已实证策略（187/190
//! 刀）走**真人 TCP 受理径**驱动——连入占 0..8 座（w3net 先到先得），
//! 全员 `-ap`、RI2 门后各 `-random`、每驱动窗一拍 `AttackMove` 己英雄推
//! 敌方古树（死英雄如实跳过）。
//!
//! 人类座位（bots 之后连入的第一个客户端）**零介入**：不代 `-random`、
//! 不发令——真人链纪律，辅助不冒充真人输入；bot 的令与真人的令走同一
//! 道受理闸（所有权/迷雾/序列校验），无任何 world 旁路。

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use w3net::Client;
use w3sim::World;

/// 双方古树 rawcode（**近卫 etol** / 天灾 unpl——真图实存锚：Solo S1 冒烟
/// 现场实抓 133=etol@team0 / 177=unpl@team1，与 132 刀「DotA 古树 etol/unpl」
/// 记档互证；tenhumans 测试锚的 etoe 系笔误已勘误〔第二百二十一刀，
/// etol 对称推进后其整局常数随刀重锚〕）
const ANCIENT: [i32; 2] = [i32::from_be_bytes(*b"etol"), i32::from_be_bytes(*b"unpl")];
/// RI2 选人门（176/190 实证窗：初始化后 ~14s≈280 tick，350 起稳妥）
const RANDOM_GATE_TICK: u32 = 350;
/// 驱动环步进（墙钟）：快进档下世界跑得比轮询快，2ms 足够跟窗
const POLL_MS: u64 = 2;

/// 驱动器参数（CLI 用缺省；测试按需收紧 wall_cap）
#[derive(Debug)]
pub struct SoloOpts {
    /// bot 数 = 占用的座位数（0..bots）；人类 = 其后第一个连入的客户端
    pub bots: usize,
    /// 驱动窗（tick）——**窗推进**而非 tick 整除判定（190 首版整除判定
    /// 撞轮询步长丢拍、令量差 2 倍的教训）
    pub drive_every: u32,
    /// 连接重试窗口：CLI 形态下驱动线程**先连后等**（237 刀调序）——
    /// 重试兜住「监听未起」拒绝窗与组装期（bots 在 accept 开启瞬间
    /// 落座 0..8，真人后连必得第 10 座），须覆盖组装全程（~30s 量级）
    pub connect_timeout: Duration,
    /// 选人段等待上限（RI2 门 + 英雄落座；超时如实继续——驱动环跳过
    /// 无英雄座，不阻塞局）
    pub pick_timeout: Duration,
    /// 运行墙钟上限（None = 直到终局，CLI 缺省；测试给界防挂）
    pub wall_cap: Option<Duration>,
}

impl Default for SoloOpts {
    fn default() -> Self {
        Self {
            bots: 9,
            drive_every: 40,
            connect_timeout: Duration::from_secs(120),
            pick_timeout: Duration::from_secs(120),
            wall_cap: None,
        }
    }
}

/// 驱动结果（CLI 控制台回显与测试断言共用）
#[derive(Debug, Clone, Copy)]
pub struct SoloOutcome {
    pub winner: Option<u8>,
    pub end_tick: u32,
    pub sent: u64,
}

/// 连接 bot 军团（占 0..bots-1 座）。服务器监听就绪前逐次重试直到
/// `connect_timeout`——CLI 形态下组装与监听先于 accept 是常态
pub async fn connect_bots(
    addr: &str,
    bots: usize,
    timeout: Duration,
) -> Result<Vec<Client>, String> {
    let deadline = Instant::now() + timeout;
    let mut clients = Vec::with_capacity(bots);
    for i in 0..bots {
        loop {
            match Client::connect(addr, &format!("bot{i}")).await {
                Ok(c) => {
                    clients.push(c);
                    break;
                }
                Err(e) => {
                    if Instant::now() >= deadline {
                        return Err(format!(
                            "bot{i} 连接 {addr} 失败（{e:?}；已连 {}/{bots}）",
                            clients.len()
                        ));
                    }
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            }
        }
    }
    Ok(clients)
}

// 原 `drive()`（连接+驱动一体便捷面）已拆除（第二百三十七刀）：一体面
// 会把调用方诱回「先拿世界再连」的旧序——那留出 listen→组装完成的
// 竞速窗，真人先连抢走 bot 座位（4308808 冒烟 E1 实证：人类得座 0，
// 6/9 bot 错位失驱动）。正确序 = `connect_bots`（重试兜住监听前窗）→
// 等组装回执 → `drive_with`；两段式也是测试面形态（先连 bots 再插
// 人类动作）。调用点 main.rs 已按正确序内联。

/// 驱动已连接的 bot 军团到终局（连接与驱动拆开——测试要先连 bots 再以
/// 「人类」客户端连入拿第 10 座，两段间插入人类动作；CLI 驱动线程
/// 同序：connect_bots 先行兜住监听窗，回执到后驱动）。
/// 三段：全员 `-ap` → RI2 门后各 `-random`（**仅 bot 座**）→ 每
/// `drive_every` tick 一窗、座位对位 `AttackMove` 推敌方古树
pub async fn drive_with(
    clients: &mut [Client],
    world: &Arc<Mutex<World>>,
    opts: &SoloOpts,
) -> Result<SoloOutcome, String> {
    let started = Instant::now();
    // ① 模式选择：全员冗余 `-ap`（首发后脚本关窗 PF0，冗余无害——
    //    辅助链 0..=12 全注入同款保守面）
    for c in clients.iter() {
        c.chat(0, "-ap")
            .await
            .map_err(|e| format!("-ap 发送失败：{e:?}"))?;
    }
    // ② RI2 门（初始化后 ~14s 才接受 -random；早发被 G52 拒）
    let pick_deadline = started + opts.pick_timeout;
    if !wait_world(world, |w| w.tick >= RANDOM_GATE_TICK, pick_deadline).await {
        return Err(format!(
            "选人门 {RANDOM_GATE_TICK} tick 未开（pick_timeout 内；tick={}）",
            world.lock().unwrap().tick
        ));
    }
    for c in clients.iter() {
        c.chat(0, "-random")
            .await
            .map_err(|e| format!("-random 发送失败：{e:?}"))?;
    }
    // ③ 英雄落座：尽力等待（超时继续——驱动环跳过无英雄座）
    let bots = clients.len() as u8;
    let _ = wait_world(
        world,
        |w| (0..bots).all(|s| hero_of_seat(w, s).is_some()),
        pick_deadline,
    )
    .await;
    // ④ 驱动环：窗推进 + 座位对位发令（每 bot 的令经自家客户端——
    //    所有权闸按连接归属校验，与真人令同径）
    let mut sent = 0u64;
    let mut last_driven = 0u32;
    let (mut last_tick, mut last_progress) = (0u32, Instant::now());
    loop {
        drain(clients).await;
        let (winner, tick) = {
            let w = world.lock().unwrap();
            (w.winner, w.tick)
        };
        if let Some(winner) = winner {
            return Ok(SoloOutcome {
                winner: Some(winner),
                end_tick: tick,
                sent,
            });
        }
        if let Some(cap) = opts.wall_cap {
            if started.elapsed() > cap {
                return Err(format!("墙钟 {cap:?} 内未终局（tick={tick}）"));
            }
        }
        // 服务器死亡守卫：世界长期无推进且无终局（Ctrl-C 由进程层收，
        // 这里只防「服务器异常退出后驱动线程空转」）
        if tick != last_tick {
            (last_tick, last_progress) = (tick, Instant::now());
        } else if last_progress.elapsed() > Duration::from_secs(30) {
            return Err(format!(
                "世界 30s 无推进且无终局（tick={tick}；服务器退出？）"
            ));
        }
        if tick >= last_driven + opts.drive_every {
            last_driven = tick;
            let orders: Vec<(usize, u32, f32, f32)> = {
                let w = world.lock().unwrap();
                (0..bots)
                    .filter_map(|s| {
                        let (id, team, _, _) = hero_of_seat(&w, s)?;
                        let (ax, ay) = ancient_of(&w, 1 - team)?;
                        Some((s as usize, id, ax, ay))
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
        tokio::time::sleep(Duration::from_millis(POLL_MS)).await;
    }
}

/// 座位英雄（tenhumans 同判据：存活 + 归属 + 目录英雄标记）——复活换 id
/// 的语义由逐窗重扫天然覆盖（不缓存）
fn hero_of_seat(w: &World, seat: u8) -> Option<(u32, u8, f32, f32)> {
    w.entities.iter().find_map(|e| {
        (e.is_alive()
            && e.owner == Some(seat)
            && e.unit_definition
                .is_some_and(|d| d.base.class.is_some_and(|c| c.is_hero)))
        .then_some((e.id, e.team, e.x, e.y))
    })
}

/// 敌方古树坐标（驱动目标；双方各一）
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

/// 轮询等待世界谓词（异步步进——不阻塞 runtime：服务器任务与驱动器
/// 常共享同一线程池）
async fn wait_world(
    world: &Arc<Mutex<World>>,
    pred: impl Fn(&World) -> bool,
    deadline: Instant,
) -> bool {
    while Instant::now() < deadline {
        if pred(&world.lock().unwrap()) {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    false
}

/// 排空各 bot 下行（零超时即取即走——防整局帧流顶满客户端 256 深队列，
/// tenhumans 同款）
async fn drain(clients: &mut [Client]) {
    for c in clients.iter_mut() {
        while let Ok(Some(_)) = tokio::time::timeout(Duration::from_millis(0), c.recv()).await {}
    }
}
