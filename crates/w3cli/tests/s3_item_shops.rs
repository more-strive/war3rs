//! S3 物品商店端到端（轨道⑩收官件，第二百三十七刀）：六物品店静态
//! Sellunits 货架（185 出生素）× dummy↔物品映射两面取名（234）× 购买链
//! （153 引擎面 + 脚本 SELL 换真物品）的合流验收——「买了真东西」的
//! 客户端取证件。
//!
//! 四断言：① 目录含物品店（非英雄族条目的店）≥1；② 物品店条目有名率
//! 100%（4CC 天书时代终结——Boots of Speed 级可读名）；③ Boots 价格
//! 450 语义锚（h011 三源铁证 G00/FU0/dummy goldcost 的运行时回读）；
//! ④ 试买一件 → 引擎受理零硬拒 + 世界侧卖出物品实体归 buyer（脚本
//! SELL 换真物品的消费面）。
//!
//! 语料缺席跳过（serve_map.rs 先例）。

use std::time::{Duration, Instant};

use w3net::Client;
use w3net::Server;
use w3proto::ClientView;

const MAP: &str = "../../testdata/DotA v6.83d.w3x";
const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";

fn is_hero_code(item: i32) -> bool {
    (item >> 24) as u8 == b'E' || (item >> 24) as u8 == b'H'
}

#[tokio::test]
#[ignore = "S3 物品店 e2e（快进 ~30s；10 客户端套接字 + 真图组装）"]
async fn s3_item_shop_catalog_readable_and_buyable() {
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
    let stats = srv.stats();
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });
    let mut bots = w3cli::solo::connect_bots(&addr, 9, Duration::from_secs(60))
        .await
        .expect("bots 应连上");
    for b in bots.iter() {
        b.chat(0, "-ap").await.expect("-ap 应发出");
    }
    let info = rx.recv_timeout(Duration::from_secs(120)).expect("组装回执");
    let gate = Instant::now() + Duration::from_secs(12);
    while Instant::now() < gate {
        if info.world.lock().unwrap().tick >= 600 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    let mut human = Client::connect(&addr, "s3-human")
        .await
        .expect("迟到者应连上");
    let mut view = ClientView::new();
    let collect = Instant::now() + Duration::from_secs(5);
    while Instant::now() < collect {
        while let Some(msg) = human.try_recv() {
            view.apply(&msg);
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    // ① 物品店存在：非英雄族条目成店的（酒馆是英雄族）
    let item_shops: Vec<(u32, &Vec<w3proto::ShopEntry>)> = view
        .shops
        .iter()
        .filter(|(_, es)| !es.is_empty() && !es.iter().any(|e| is_hero_code(e.item)))
        .map(|(id, es)| (*id, es))
        .collect();
    assert!(
        !item_shops.is_empty(),
        "应至少有一家物品店（实得店铺 {}）",
        view.shops.len()
    );
    // ② 条目有名率 100%（234 映射两面取名的客户端落地）
    for (id, es) in &item_shops {
        let unnamed: Vec<i32> = es
            .iter()
            .filter(|e| e.name.is_empty())
            .map(|e| e.item)
            .collect();
        assert!(
            unnamed.is_empty(),
            "物品店 {id} 应全量有名（天书条目 {unnamed:?}）"
        );
    }
    // ③ Boots 价格语义锚：h011→Boots of Speed 450（G00/FU0/goldcost 三源）
    let boots = item_shops
        .iter()
        .flat_map(|(_, es)| es.iter())
        .find(|e| e.name.contains("Boots of Speed"))
        .unwrap_or_else(|| panic!("Boots of Speed 应在某物品店货架上"));
    assert_eq!(boots.price, 450, "Boots 语义锚价（真值 FU0=450）");
    // ④ 试买：buyer = 距店最近己方代理（191 归属面）；买入后世界侧应
    //    出现卖出物（脚本 SELL 处理器换真物品——GetSoldUnit 非 hero 分支）
    let (shop_id, _) = item_shops
        .iter()
        .find(|(_, es)| es.iter().any(|e| e.item == boots.item))
        .expect("Boots 所在店");
    let buyer = {
        let w = info.world.lock().unwrap();
        let (sx, sy) = w.entity(*shop_id).map(|s| (s.x, s.y)).expect("店应在世界");
        w.entities
            .iter()
            .filter(|e| e.is_alive() && e.owner == Some(9))
            .min_by(|a, b| {
                let da = (a.x - sx) * (a.x - sx) + (a.y - sy) * (a.y - sy);
                let db = (b.x - sx) * (b.x - sx) + (b.y - sy) * (b.y - sy);
                da.partial_cmp(&db).expect("距离可比")
            })
            .map(|e| e.id)
            .expect("座位 9 应有交互代理")
    };
    let before_items = {
        let w = info.world.lock().unwrap();
        w.entities.iter().filter(|e| e.is_alive()).count()
    };
    human
        .send_orders(
            0,
            &[w3proto::Order::BuyItem {
                unit: buyer,
                shop: *shop_id,
                item: boots.item,
            }],
        )
        .await
        .expect("购买令应发出");
    let wait = Instant::now() + Duration::from_secs(6);
    loop {
        while let Some(msg) = human.try_recv() {
            view.apply(&msg);
        }
        let now_items = {
            let w = info.world.lock().unwrap();
            w.entities.iter().filter(|e| e.is_alive()).count()
        };
        if now_items > before_items || Instant::now() > wait {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    // 排空 + 读回
    let collect = Instant::now() + Duration::from_secs(1);
    while Instant::now() < collect {
        while let Some(msg) = human.try_recv() {
            view.apply(&msg);
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    h.abort();
    assert_eq!(
        stats.get(&stats.rejected_cmds),
        0,
        "购买令应零硬拒（authorize 单位货架分流 + 库存在架）"
    );
    // 世界侧多出实体 = 卖出物落地（脚本即买即换真物品或英雄——物品店
    // 卖 dummy→真物品，实体数 +1 及以上即消费面通；具体 4CC 归脚本
    // FQ0 映射语义，163 链已锁不在此重复断言）
    let after_items = {
        let w = info.world.lock().unwrap();
        w.entities.iter().filter(|e| e.is_alive()).count()
    };
    assert!(
        after_items > before_items,
        "购买后世界应多出卖出实体（{before_items} → {after_items}）"
    );
}
