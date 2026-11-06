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
use w3net::Server;
use w3proto::ClientView;

const MAP: &str = "../../testdata/DotA v6.83d.w3x";
const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";

/// scripted 5v5 对局的 Match 槽位数（serve_map.rs 同款：199 组局刀后
/// 传输 SLOT_COUNT=12 ≠ 对局容量 10，第 11/12 客户端撞哑座收口被拒；
/// serve 换装 12 槽归组局后续刀）
const MATCH_PLAYERS: usize = 10;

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
    for i in 0..MATCH_PLAYERS {
        clients.push(
            Client::connect(&addr_s, &format!("tavern{i}"))
                .await
                .unwrap_or_else(|e| panic!("第 {i} 客户端：{e:?}")),
        );
    }
    let info = rx.recv_timeout(Duration::from_secs(60)).expect("组装回执");
    let mut views: Vec<ClientView> = (0..MATCH_PLAYERS).map(|_| ClientView::new()).collect();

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
    let mut bought_from: Vec<Option<(u32, i32)>> = vec![None; MATCH_PLAYERS];
    // 买前查视图库存（已售罄条目跳过——(1,1) 唯一，他人复选必拒）
    let view_stock = |view: &ClientView, shop: u32, item: i32| -> Option<u8> {
        view.shops
            .get(&shop)?
            .iter()
            .find(|e| e.item == item)
            .map(|e| e.stock)
    };
    for seat in 0..MATCH_PLAYERS as u8 {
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
    let missing: Vec<u8> = (0..MATCH_PLAYERS as u8)
        .filter(|&s| hero_of(s).is_none())
        .collect();
    let rejects = stats.get(&stats.rejected_cmds);
    assert!(
        missing.is_empty(),
        "十座位应全部经酒馆买入英雄（未选上：{missing:?}；成功 {}/{MATCH_PLAYERS}，硬拒 {rejects}）",
        MATCH_PLAYERS - missing.len()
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
    // 已购条目不可复选：售罄（Some(0)，静态货架扣减）或清场（None——
    // 192 刀相机边界修复后 QP1 进场流复活，全员选完脚本会清酒馆目录，
    // 条目随之消失；两形态都阻断复选）
    assert!(
        matches!(stock_now(&views[0]), None | Some(0)),
        "已购英雄条目应售罄或随清场消失（实得 {:?}）",
        stock_now(&views[0])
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

/// 真图 repick 流 e2e（第一百九十二刀）：185 记档余量兑现——静态货架
/// 与脚本清架语义互通的验收。链路：`-ap`（真人聊天）→ 酒馆买英雄 A
/// （静态货架 (1,1) 扣减）→ 真人打 `-repick` → 脚本 G82 闸（金 ≥100/
/// 满血满蓝/一次性）→ GA2（脚本扣 100 金 + `Q5I` 删旧英雄 + 重造选圈
/// n00C）→ 再买英雄 B（A 条目已售罄不可复选，B 归座）。全程零宿主注入。
/// 依赖 native（AdjustPlayerStateBJ/RemoveUnit/CreateUnitAtLoc/hashtable/
/// ExecuteFunc）均已实现——本 e2e 同时是「换英雄流首次被引擎打到」的
/// 回归锚。语料缺席跳过。
#[tokio::test]
async fn real_client_repick_then_buy_another_hero() {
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
    for i in 0..MATCH_PLAYERS {
        clients.push(
            Client::connect(&addr_s, &format!("rp{i}"))
                .await
                .unwrap_or_else(|e| panic!("第 {i} 客户端：{e:?}")),
        );
    }
    let info = rx.recv_timeout(Duration::from_secs(60)).expect("组装回执");
    let mut view = ClientView::new();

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
                // §5.5：距离平方比较，不开方
                let da = (a.x - sx) * (a.x - sx) + (a.y - sy) * (a.y - sy);
                let db = (b.x - sx) * (b.x - sx) + (b.y - sy) * (b.y - sy);
                da.partial_cmp(&db).expect("距离可比")
            })
            .map(|e| e.id)
    };
    // ① -ap + 门开
    for c in &clients {
        c.chat(0, "-ap").await.expect("-ap 应发出");
    }
    let deadline = Instant::now() + Duration::from_secs(120);
    loop {
        while let Some(msg) = clients[0].try_recv() {
            view.apply(&msg);
        }
        if view.tick >= 400 || Instant::now() > deadline {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    // ② 酒馆发现 + 买 A（第一家首条在架的英雄）
    let taverns: Vec<(u32, Vec<i32>)> = view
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
    assert!(taverns.len() >= 3, "酒馆发现（≥3 家）");
    // S2（酒馆货架英雄名）：units 面条目带 Name=（183 刀侧表 → 桥自留 →
    // ShopCatalog 下行）——真人选人窗「4CC 天书 → 英雄名」的数据面锁
    let mut named = 0usize;
    let mut unnamed: Vec<String> = Vec::new();
    for e in view.shops.values().flatten() {
        if !is_hero_code(e.item) {
            continue;
        }
        if !e.name.is_empty() && e.name.is_ascii() {
            named += 1;
        } else {
            unnamed.push(
                String::from_utf8_lossy(&e.item.to_be_bytes())
                    .trim()
                    .to_string(),
            );
        }
    }
    assert!(
        named > 0,
        "酒馆英雄条目应带 ASCII 名（一个都没有——名字链断）"
    );
    assert!(
        unnamed.is_empty(),
        "6.83d 图内段应全量英文名（缺席 {unnamed:?}）"
    );
    let (shop0, items0) = &taverns[0];
    let hero_a_item = items0[0];
    let buyer = nearest_own(*shop0, 0).expect("座位 0 应有 buyer");
    clients[0]
        .send_orders(
            0,
            &[w3proto::Order::BuyItem {
                unit: buyer,
                shop: *shop0,
                item: hero_a_item,
            }],
        )
        .await
        .expect("买 A 应发出");
    let mut hero_a = None;
    let wait = Instant::now() + Duration::from_secs(2);
    while Instant::now() < wait {
        while let Some(msg) = clients[0].try_recv() {
            view.apply(&msg);
        }
        if let Some(id) = hero_of(0) {
            hero_a = Some(id);
            break;
        }
        tokio::time::sleep(Duration::from_millis(40)).await;
    }
    let hero_a = hero_a.expect("英雄 A 应归座");

    // ②b 其余九座位也买（G82 的 A3 闸 = **全员选完**才开——O91 逐玩家
    //     轮询确认；只买一座位 A3 永不 true，repick 必拒）。串行快等：
    //     并发同条目会撞生效期库存竞争（A 桶静默），且快进 ~20x 下
    //     墙钟即游戏时——串行 9 座 ×300ms ≈ 3s 墙，窗口（tick<2400）内
    for seat in 1..MATCH_PLAYERS as u8 {
        'seat: for attempt in 0..4u8 {
            if hero_of(seat).is_some() {
                break 'seat;
            }
            while let Some(msg) = clients[seat as usize].try_recv() {
                view.apply(&msg);
            }
            for (shop, items) in taverns.iter().skip((attempt as usize) % taverns.len()) {
                for &item in items.iter() {
                    let in_stock = view
                        .shops
                        .get(shop)
                        .and_then(|es| es.iter().find(|e| e.item == item))
                        .is_some_and(|e| e.stock > 0);
                    if !in_stock {
                        continue;
                    }
                    let Some(b) = nearest_own(*shop, seat) else {
                        continue;
                    };
                    clients[seat as usize]
                        .send_orders(
                            0,
                            &[w3proto::Order::BuyItem {
                                unit: b,
                                shop: *shop,
                                item,
                            }],
                        )
                        .await
                        .expect("买令应发出");
                    let wait = Instant::now() + Duration::from_millis(300);
                    while Instant::now() < wait {
                        while let Some(msg) = clients[seat as usize].try_recv() {
                            view.apply(&msg);
                        }
                        if hero_of(seat).is_some() {
                            break;
                        }
                        tokio::time::sleep(Duration::from_millis(30)).await;
                    }
                    if hero_of(seat).is_some() {
                        break 'seat;
                    }
                }
            }
        }
    }
    let missing: Vec<u8> = (1..MATCH_PLAYERS as u8)
        .filter(|&s| hero_of(s).is_none())
        .collect();
    assert!(
        missing.is_empty(),
        "十座位应全员买入（缺 {missing:?}——A3 闸要全员选完；tick {}）",
        view.tick
    );

    // ③ repick 窗口：A3（全员选完轮询）之后、H3 锁（main+120s = tick
    //    2400）之前——取 tick ≥800（轮询余量）且 <2400
    let wait = Instant::now() + Duration::from_secs(120);
    loop {
        while let Some(msg) = clients[0].try_recv() {
            view.apply(&msg);
        }
        if view.tick >= 800 || Instant::now() > wait {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(
        view.tick >= 800 && view.tick < 2400,
        "repick 窗口应落在 [800, 2400)（实际 tick {}）",
        view.tick
    );
    clients[0].chat(0, "-repick").await.expect("-repick 应发出");
    let mut gone = false;
    let wait = Instant::now() + Duration::from_secs(4);
    while Instant::now() < wait {
        while let Some(msg) = clients[0].try_recv() {
            view.apply(&msg);
        }
        if hero_of(0).is_none() {
            gone = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(gone, "repick 后旧英雄应被脚本删除");

    // ④ A 条目已售罄不可复选（视图库存锚）；买 B（同家第二在架条目）
    let stock_of = |v: &ClientView, item: i32| -> Option<u8> {
        v.shops
            .get(shop0)?
            .iter()
            .find(|e| e.item == item)
            .map(|e| e.stock)
    };
    let wait = Instant::now() + Duration::from_millis(800);
    while Instant::now() < wait {
        while let Some(msg) = clients[0].try_recv() {
            view.apply(&msg);
        }
        tokio::time::sleep(Duration::from_millis(40)).await;
    }
    assert_eq!(
        stock_of(&view, hero_a_item),
        Some(0),
        "已购条目保持售罄（不可 repick 回同一英雄）"
    );
    let hero_b_item = *items0
        .iter()
        .find(|&&it| it != hero_a_item && stock_of(&view, it).is_some_and(|s| s > 0))
        .expect("应有第二条在架英雄");
    let buyer = nearest_own(*shop0, 0).expect("repick 后座位 0 仍有 buyer（重造的 n00C）");
    clients[0]
        .send_orders(
            0,
            &[w3proto::Order::BuyItem {
                unit: buyer,
                shop: *shop0,
                item: hero_b_item,
            }],
        )
        .await
        .expect("买 B 应发出");
    let mut hero_b = None;
    let wait = Instant::now() + Duration::from_secs(3);
    while Instant::now() < wait {
        while let Some(msg) = clients[0].try_recv() {
            view.apply(&msg);
        }
        if let Some(id) = hero_of(0) {
            hero_b = Some(id);
            break;
        }
        tokio::time::sleep(Duration::from_millis(40)).await;
    }
    let hero_b = hero_b.expect("repick 后应能再买英雄 B");
    assert_ne!(hero_a, hero_b, "两只英雄应是不同实体");

    let rejects = stats.get(&stats.rejected_cmds);
    drop(clients);
    h.abort();
    assert_eq!(rejects, 0, "repick 全程不应有硬拒");
    eprintln!(
        "repick e2e：买 A {hero_a} → -repick（脚本删旧+重造圈）→ 买 B {hero_b}，A 条目售罄不可复选，硬拒 {rejects}"
    );
}
