//! 迟到玩家补充消息 e2e（第二百二十刀回归锁）：`serve --solo` 下 bots
//! 先连（0..8）跑过选人窗，人类客户端 **晚 12s** 连入（复刻真人开窗
//! 节奏）——三类按玩家定向下行里 ShopCatalog/PlayerUnits 必须照常到达。
//!
//! 病史（216 视觉冒烟抓的实病）：join 钩子 `reset_outbox` 清差分缓存漏
//! `units_sent`（191 刀入册未进钩子）→ 迟到者 `PlayerUnits` 永不重发 →
//! w3render 选人期相机锚（216）与 S2 点击选人的 buyer 归属面对迟到者
//! 全灭。机制锁见 w3server session/tests/latejoin.rs；本 e2e 锁真图
//! 真链路（裸组装 + 桥泵 + tenhumans 同形 bot 驱动）。

use std::time::{Duration, Instant};

use w3net::Client;
use w3net::Server;
use w3proto::ClientView;

const MAP: &str = "../../testdata/DotA v6.83d.w3x";
const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";
/// 迟到窗：bots 连入 + 泵跑起来、选人窗已开之后人类才进场
const LATE_SECS: u64 = 12;

#[tokio::test]
#[ignore = "迟到玩家 e2e（快进 ~30s；10 客户端套接字 + 真图组装）"]
async fn late_joiner_receives_player_units() {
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
                Ok(None) => panic!("地图不存在"),
                Err(e) => panic!("裸组装失败：{e}"),
            },
        )
    };
    let srv = Server::bind_tuned("127.0.0.1:0", 1, 20)
        .await
        .unwrap()
        .with_sim(make);
    let addr = srv.local_addr().unwrap().to_string();
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });

    // bots 军团占 0..8 座并自跑选人（solo 驱动同形：-ap → 门 → -random）
    let mut bots = w3cli::solo::connect_bots(&addr, 9, Duration::from_secs(60))
        .await
        .expect("bots 应连上");
    for b in bots.iter() {
        b.chat(0, "-ap").await.expect("-ap 应发出");
    }
    let info = rx.recv_timeout(Duration::from_secs(120)).expect("组装回执");
    // 迟到窗：等 RI2 门开过、bots 已选人（世界 tick ≥ 600 ≈ 门 350 + 余量）
    // 早到 bot 的对照视图从连接期就同步累积（差分缓存对稳态连接不重发
    // 历史——收尾才建视图会天然收不到，那是缓存语义不是回归）
    let mut bot_view = ClientView::new();
    let gate = Instant::now() + Duration::from_secs(LATE_SECS);
    while Instant::now() < gate {
        while let Some(msg) = bots[0].try_recv() {
            bot_view.apply(&msg);
        }
        if info.world.lock().unwrap().tick >= 600 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    let world_tick = info.world.lock().unwrap().tick;

    // 人类迟到连入 = 第 10 座（bots 之后第一个客户端）
    let mut human = Client::connect(&addr, "late-human")
        .await
        .expect("迟到者应连上");
    assert_eq!(human.player, 9, "bots 占 0..8，迟到人类得第 10 座");
    let mut view = ClientView::new();
    // 收 5s（快进档下数十拍，补偿重发必达）
    let collect = Instant::now() + Duration::from_secs(5);
    while Instant::now() < collect {
        while let Some(msg) = human.try_recv() {
            view.apply(&msg);
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    // 其余 bots 排空（连接缓冲纪律——tenhumans 同款）；对照 bot 顺带再收一轮
    let collect = Instant::now() + Duration::from_secs(2);
    while Instant::now() < collect {
        for b in bots.iter_mut().skip(1) {
            while let Some(msg) = b.try_recv() {
                let _ = &msg;
            }
        }
        while let Some(msg) = bots[0].try_recv() {
            bot_view.apply(&msg);
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    h.abort();

    eprintln!(
        "OBS late-joiner: world_tick={world_tick} 视图 tick={} shops={} units={} entities={}",
        view.tick,
        view.shops.len(),
        view.units.len(),
        view.entities.len()
    );
    // 三锁：迟到者照常拿到目录（点击开店）+ 归属面（选人 buyer / 相机锚
    // 输入源）+ 实体流；早到 bot 对照（列表语义未变）
    assert!(
        view.shops.len() >= 3,
        "迟到者应收到商店目录（实得 {}）",
        view.shops.len()
    );
    assert!(
        view.units.len() >= 3,
        "迟到者应收到 PlayerUnits（回归锁：reset_outbox 补 units_sent 清理；实得 {}）",
        view.units.len()
    );
    assert!(view.entities.len() > 50, "实体流照常（快照径）");
    assert!(
        bot_view.units.len() >= 3,
        "早到 bot 对照不受影响（实得 {}）",
        bot_view.units.len()
    );
}
