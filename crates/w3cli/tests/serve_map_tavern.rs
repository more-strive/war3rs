//! 真人酒馆选人 e2e（第一百八十刀）：acceptance 真人链第 2 条「选人
//! 输入」收官——零宿主注入下真客户端经 **BuyItem 酒馆购买**完成选人。
//! 全链：`-ap`（真人聊天）→ 门开 → 真人选人令 `Order::BuyItem` →
//! authorize 预检（单位货架分流）→ `engine_buy_unit`（金查扣 + Sellunits
//! 静态货架扣减 + 售出单位@商店位 + 269 事件带 GetSoldUnit/
//! GetSellingUnit 上下文）→ 脚本确认 handler 即买即删、自建真英雄归
//! 买主。175 引擎半边 × 173/176 聊天链 × 180 静态货架的合流验收。
//!
//! 酒馆发现走客户端视角 ShopCatalog（180 起 units 面下行）：条目 4CC
//! 首字节大写 = DotA 英雄族（E0xx/H0xx）；物品/信使族小写开头
//! （oeye/phea/h014）——6.83d 语料锁。buyer = 距酒馆最近的己方单位
//! （DotA 给每玩家的酒馆区交互代理，探针实证每座位 3 只己方单位其一
//! 恒在酒馆 600 码交互圈内）。语料缺席跳过（serve_map.rs 先例）。

use std::time::{Duration, Instant};

use w3net::Client;
use w3net::{Server, SLOT_COUNT};
use w3proto::ClientView;

const MAP: &str = "../../testdata/DotA v6.83d.w3x";
const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";

/// 4CC 首字节是否大写 ASCII 字母（酒馆英雄族判定，见模块注释）
fn is_hero_code(item: i32) -> bool {
    let b = (item >> 24) as u8;
    b.is_ascii_uppercase()
}

#[tokio::test]
async fn real_clients_tavern_hero_selection() {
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
                Ok(None) => panic!("地图不存在：{}", map.display()),
                Err(e) => panic!("裸组装失败：{e}"),
            },
        )
    };
    let srv = Server::bind_tuned("127.0.0.1:0", 5, 20)
        .await
        .unwrap()
        .with_sim(make);
    let addr = srv.local_addr().unwrap();
    let stats = srv.stats();
    let addr_s = addr.to_string();
    let h = tokio::spawn(async move {
        let _ = srv.run().await;
    });

    let mut clients = Vec::new();
    for i in 0..SLOT_COUNT {
        clients.push(
            Client::connect(&addr_s, &format!("tavern{i}"))
                .await
                .unwrap_or_else(|e| panic!("第 {i} 客户端：{e:?}")),
        );
    }
    let info = rx.recv_timeout(Duration::from_secs(60)).expect("组装回执");
    let mut views: Vec<ClientView> = (0..SLOT_COUNT).map(|_| ClientView::new()).collect();

    // ① 模式：全座位真人 -ap（聊天链——与 176 进场链同径）
    for c in &clients {
        c.chat(0, "-ap").await.expect("-ap 应发出");
    }
    // ② 门开（RI2 14s = 280 tick，余量到 400）+ 视图追帧（含 ShopCatalog）
    let deadline = Instant::now() + Duration::from_secs(120);
    loop {
        for (i, c) in clients.iter_mut().enumerate() {
            while let Some(msg) = c.try_recv() {
                views[i].apply(&msg);
            }
        }
        if views[0].tick >= 400 || Instant::now() > deadline {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    // ②b 客户端归属面（PlayerUnits 定向下行）：每座位应收到自己的
    //     活体己方单位列表（选人 buyer 的客户端归属源；探针实证每座 3 只）
    for (i, v) in views.iter().enumerate() {
        assert!(
            v.units.len() >= 3,
            "座位 {i} 应经 PlayerUnits 收到 ≥3 只己方单位（实得 {}）",
            v.units.len()
        );
    }

    // ③ 酒馆发现：客户端视角商店目录里卖英雄族条目的店（≥3 家语料锚）
    let taverns: Vec<(u32, Vec<i32>)> = views[0]
        .shops
        .iter()
        .filter(|(_, es)| es.iter().any(|e| is_hero_code(e.item)))
        .map(|(shop, es)| {
            (
                *shop,
                es.iter()
                    .filter(|e| is_hero_code(e.item))
                    .map(|e| e.item)
                    .collect(),
            )
        })
        .collect();
    assert!(
        taverns.len() >= 3,
        "应发现多家卖英雄的酒馆（ShopCatalog units 面），实得 {}",
        taverns.len()
    );

    // ④ 选人：每座位取「距目标酒馆最近的己方单位」为 buyer 买入英雄
    //    （酒馆轮转、未成重试下一家）。(1,1) 唯一——同一英雄条目他人
    //    不得复选（DotA -ap 语义）
    let hero_of = |seat: u8| -> Option<u32> {
        let w = info.world.lock().unwrap();
        w.entities
            .iter()
            .find(|e| {
                e.is_alive()
                    && e.owner == Some(seat)
                    && e.unit_definition
                        .is_some_and(|d| d.base.class.is_some_and(|c| c.is_hero))
            })
            .map(|e| e.id)
    };
    let nearest_own = |shop: u32, seat: u8| -> Option<u32> {
        let w = info.world.lock().unwrap();
        let (sx, sy) = w.entity(shop).map(|s| (s.x, s.y))?;
        w.entities
            .iter()
            .filter(|e| e.is_alive() && e.owner == Some(seat))
            .min_by(|a, b| {
                // §5.5：模拟代码不用超越函数——平方手写
                let da = (a.x - sx) * (a.x - sx) + (a.y - sy) * (a.y - sy);
                let db = (b.x - sx) * (b.x - sx) + (b.y - sy) * (b.y - sy);
                da.partial_cmp(&db).expect("距离可比")
            })
            .map(|e| e.id)
    };
    // 每座位实际买到的 (酒馆, 英雄 4CC)——⑤ 复验用
    let mut bought_from: Vec<Option<(u32, i32)>> = vec![None; SLOT_COUNT];
    // 买前查视图库存（已售罄条目跳过——(1,1) 唯一，他人复选必拒）
    let view_stock = |view: &ClientView, shop: u32, item: i32| -> Option<u8> {
        view.shops
            .get(&shop)?
            .iter()
            .find(|e| e.item == item)
            .map(|e| e.stock)
    };
    for seat in 0..SLOT_COUNT as u8 {
        'tavern: for (shop, items) in taverns.iter() {
            if hero_of(seat).is_some() {
                break;
            }
            // 追一次帧再选（前一座位的购买已反映到货架）
            while let Some(msg) = clients[seat as usize].try_recv() {
                views[seat as usize].apply(&msg);
            }
            for &item in items.iter() {
                if view_stock(&views[seat as usize], *shop, item).is_none_or(|s| s == 0) {
                    continue;
                }
                let Some(buyer) = nearest_own(*shop, seat) else {
                    continue;
                };
                clients[seat as usize]
                    .send_orders(
                        0,
                        &[w3proto::Order::BuyItem {
                            unit: buyer,
                            shop: *shop,
                            item,
                        }],
                    )
                    .await
                    .expect("选人令应发出");
                // 等生效（快进下 <1s；购买拍在桥泵内）
                let wait = Instant::now() + Duration::from_millis(800);
                while Instant::now() < wait {
                    while let Some(msg) = clients[seat as usize].try_recv() {
                        views[seat as usize].apply(&msg);
                    }
                    if hero_of(seat).is_some() {
                        break;
                    }
                    tokio::time::sleep(Duration::from_millis(40)).await;
                }
                if hero_of(seat).is_some() {
                    eprintln!(
                        "座位 {seat}：酒馆 {shop} 买入 {:#010x} → 英雄 {:?}",
                        item,
                        hero_of(seat)
                    );
                    bought_from[seat as usize] = Some((*shop, item));
                    break 'tavern;
                }
            }
        }
    }
    let missing: Vec<u8> = (0..SLOT_COUNT as u8)
        .filter(|&s| hero_of(s).is_none())
        .collect();
    let rejects = stats.get(&stats.rejected_cmds);
    assert!(
        missing.is_empty(),
        "十座位应全部经酒馆买入英雄（未选上：{missing:?}；成功 {}/{SLOT_COUNT}，硬拒 {rejects}）",
        SLOT_COUNT - missing.len()
    );

    // ⑤ 静态货架唯一性：座位 0 已买的英雄条目扣减到 0（视图 cur 锚），
    //    座位 1 二买同英雄须 BuyRejected（生效期拒——硬拒桶不动）
    let Some((shop0, item0)) = bought_from[0] else {
        panic!("座位 0 应有买点记录");
    };
    let stock_now = |view: &ClientView| view_stock(view, shop0, item0);
    let wait = Instant::now() + Duration::from_millis(600);
    while Instant::now() < wait {
        while let Some(msg) = clients[0].try_recv() {
            views[0].apply(&msg);
        }
        if stock_now(&views[0]).is_some_and(|s| s == 0) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(40)).await;
    }
    assert_eq!(
        stock_now(&views[0]),
        Some(0),
        "已购英雄的货架条目应扣减为 0（(1,1) 唯一语义）"
    );
    let Some(buyer1) = nearest_own(shop0, 1) else {
        panic!("座位 1 应有 buyer");
    };
    let view1_before = views[1].rejected;
    clients[1]
        .send_orders(
            0,
            &[w3proto::Order::BuyItem {
                unit: buyer1,
                shop: shop0,
                item: item0,
            }],
        )
        .await
        .expect("二买令应发出");
    let wait = Instant::now() + Duration::from_millis(800);
    while Instant::now() < wait {
        while let Some(msg) = clients[1].try_recv() {
            views[1].apply(&msg);
        }
        tokio::time::sleep(Duration::from_millis(40)).await;
    }
    assert!(
        views[1].rejected > view1_before,
        "已售罄英雄的二买应被拒（BuyRejected）"
    );
    assert_eq!(rejects, 0, "选人全程不应有硬拒");
    drop(clients);
    h.abort();
    eprintln!("真人酒馆选人：-ap(真) → BuyItem(真) → 十英雄归座，货架唯一性复验过，硬拒 {rejects}");
}
