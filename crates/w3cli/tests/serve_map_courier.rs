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

/// 买信使 → 杀信使 → 复活链实况（G6 sim 腿 e2e，335 刀台账的消费侧
/// 首个端到端）：信使册 A29M 挂载链在静态面已穷尽（abilList=[A04R
/// (Asph 空壳)]、w3a 无、脚本购买/升级链无 UnitAddAbility(A29M)——
/// GAMEPLAY G6 行勘察记档）——本测跑真图运行时裁决实况：杀后看
/// 重生台账（册有 AOre 技→140s×20；无→快照即释，引擎侧不重生）。
/// 2800 拍快进后按台账两态断言（行为记录式首跑定案）。
#[test]
fn courier_death_reincarnation_state_on_real_map() {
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

    // 暴力买（首测同径）
    let candidates: Vec<u32> = m.world().entities.iter().map(|e| e.id).collect();
    let mut courier_w = None;
    for shop_w in candidates {
        if shop_w == hero_w {
            continue;
        }
        let _ = m.world().apply(Order::BuyItem {
            unit: hero_w,
            shop: shop_w,
            item: h014,
        });
        m.tick();
        if let Some(c) = m
            .world()
            .entities
            .iter()
            .find(|e| e.unit_definition.is_some_and(|d| d.type_id == h014))
        {
            courier_w = Some(c.id);
            break;
        }
    }
    let courier_w = courier_w.expect("买信使（首测同径）");

    // 杀信使：世界伤害 → 死亡拍 → 裁决在泵内（step 泵序）
    let died = {
        let mut w = m.world();
        w.damage_unit(hero_w, courier_w, 9_999_999.0)
        // guard 在块尾释放——m.tick() 的泵拿锁不死锁
    };
    assert!(
        died.iter()
            .any(|e| matches!(e, w3sim::SimEvent::Died { unit, .. } if *unit == courier_w)),
        "一击致死（Died 事件在册）"
    );
    m.tick(); // 死亡拍过泵：裁决+清理+快照

    let ledger = m.world().reincarnation_of(courier_w);
    eprintln!("信使死亡裁决实况：重生台账 = {ledger:?}（Some(2800)=册有 AOre；None=无重生语义）");
    match ledger {
        Some(ticks) => {
            assert_eq!(ticks, 2800, "A29M 140s × 20 tick（真档锚）");
            for _ in 0..2800 {
                m.tick();
            }
            let w = m.world();
            let c = w
                .entities
                .iter()
                .find(|e| e.id == courier_w)
                .expect("2800 拍后信使重生（id 复用）");
            assert!(c.is_alive());
            assert!(c.hp > 0, "重生满血");
            eprintln!("信使已重生：hp={} 位置=({:.0},{:.0})", c.hp, c.x, c.y);
        }
        None => {
            // 册无 AOre（静态勘察的预期档）：快照即释、引擎侧不重生——
            // 「信使重生」在 6.83d 数据/脚本双面无挂载证据，BRO 倒数是
            // 纯 UI；玩家重买制。如实断言负档（复活链引擎语义由合成局
            // 与升级信使 A2XM 壳链覆盖）
            for _ in 0..2800 {
                m.tick();
            }
            assert!(
                !m.world().entities.iter().any(|e| e.id == courier_w),
                "无重生语义 2800 拍后不出表"
            );
            eprintln!("负档定案：基础信使 h014 无重生（重买制），A04R=Asph 空壳占位");
        }
    }
}
