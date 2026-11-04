//! serve --map 真图整局 e2e（ADR-0010 最后一站，第八十六刀）：
//! 10 客户端连入 **6.83d 脚本世界**的 serve——组装链（`scripted_match`：
//! 装载/config+main/逐槽 -ap）→ sim 线程内构造 → 快进泵 → 客户端视图流。
//!
//! 本件验收 v1 范围（GameOver 可达性归英雄进场链 v2 之后——84 刀实证
//! 选人事件泵内不可达）：连接 → Welcome → 关键帧/增量流 → 世界 tick
//! 随脚本泵推进 → 无命令硬拒。语料缺席（无地图/安装目录）→ 跳过。

use std::time::{Duration, Instant};

use w3net::Client;
use w3net::{Server, SLOT_COUNT};
use w3proto::ClientView;

const MAP: &str = "../../testdata/DotA v6.83d.w3x";
const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";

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
    for i in 0..SLOT_COUNT {
        let c = Client::connect(&addr_s, &format!("watcher{i}"))
            .await
            .unwrap_or_else(|e| panic!("第 {i} 个客户端应连上：{e}"));
        clients.push(c);
    }
    assert_eq!(stats.get(&stats.joins), SLOT_COUNT as u64, "10 客户端入座");

    // 收帧 + 记录世界 tick 轨迹（脚本泵推进的证据在帧的 tick 字段上）
    let mut views: Vec<ClientView> = (0..SLOT_COUNT).map(|_| ClientView::new()).collect();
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
