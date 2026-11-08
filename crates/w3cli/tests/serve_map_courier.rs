//! G6 真图信使链 e2e（轨道⑪ G6 续刀——1b09f14 探针 + 319 natives 的
//! 运行时证据）：真图组装（进场链）→ 脚本 init 上架（运行时普查面）
//! → hero 对候选实体暴力 BuyItem 'h014'（诚实闸拒非上架者/缺金者）→
//! 世界出现 h014 信使（归买主）。**静态追踪已发散**（war3map.j 的
//! FP0=UI 目录表、ZS=60 物品表均不含 h014——上架面运行时才见真，
//! 1b09f14 记档），本测即运行时普查面。语料缺席跳过。

use std::path::Path;

use w3sim::Order;

const MAP: &str = "../../testdata/DotA v6.83d.w3x";
const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";

#[test]
fn courier_purchase_spawns_on_real_map() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR"));
    let map = base.join(MAP);
    let game = base.join(GAME);
    if !map.is_file() || !game.is_dir() {
        eprintln!("跳过：缺少 {} 或 {}", map.display(), game.display());
        return;
    }
    let (mut m, info) = w3cli::serve::scripted_match_opts(&map, &game, true)
        .expect("脚本世界组装失败")
        .unwrap_or_else(|| panic!("地图缺席：{}", map.display()));
    // 进场链完成后推 30 拍：脚本 init 的商店上架面运行到位
    for _ in info.entry_tick..info.entry_tick + 30 {
        m.tick();
    }
    let hero_w = info
        .heroes
        .iter()
        .find(|(s, _)| *s == 0)
        .map(|(_, id)| *id)
        .expect("槽 0 英雄在场");
    let h014 = i32::from_be_bytes(*b"h014");
    let has_courier = |m: &w3server::Match| {
        m.world()
            .entities
            .iter()
            .any(|e| e.unit_definition.is_some_and(|d| d.type_id == h014))
    };
    assert!(!has_courier(&m), "购买前世界无信使");

    // 暴力普查：对全部非自方实体逐个试买（诚实闸拒非上架者/超距/缺金
    // ——拒令走 apply_errors 不炸局）。成功判据 = 世界出现 h014 信使
    let candidates: Vec<u32> = {
        let w = m.world();
        w.entities.iter().map(|e| e.id).collect()
    };
    let mut tried = 0usize;
    for shop_w in candidates {
        if shop_w == hero_w {
            continue;
        }
        let order = Order::BuyItem {
            unit: hero_w,
            shop: shop_w,
            item: h014,
        };
        let _ = m.world().apply(order);
        m.tick();
        tried += 1;
        if has_courier(&m) {
            eprintln!("信使购买走通：第 {} 个候选商店", tried);
            let w = m.world();
            let c = w
                .entities
                .iter()
                .find(|e| e.unit_definition.is_some_and(|d| d.type_id == h014))
                .unwrap();
            assert_eq!(c.owner, Some(0), "信使归买主");
            return;
        }
    }
    panic!(
        "全实体试买 {} 次后 h014 仍未上架——真图信使购买链未走通（上架面勘察归 GAMEPLAY G6 行补记）",
        tried
    );
}
