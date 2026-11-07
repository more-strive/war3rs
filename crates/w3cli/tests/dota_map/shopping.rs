//! 真人购买装备整局链（真人链第 4 条「购买/使用」的购买半边）。
//!
//! 237（S3 端到端）断言止于「世界实体 +1」（dummy 落地）；本刀钉**全链**：
//! BuyItem dummy → authorize 预检 → 世界旁路 → 泵内 `engine_buy_unit`
//! （269）→ **脚本 SELL/PAWN handler 换真物品**（`UnitAddItemById` 同径
//! 入包）→ `sync_item_abilities` → 世界 `speed_bonus` 生效（+50 移速
//! = 2.5/tick，第一百八十六刀量化口径）——**同拍完成**（购买拍内
//! handler 即时执行，探针实证）。
//!
//! 探针定案（2026-11-07，probe_shopping.rs 定案即删）：
//! - 双方基地各有 Boots 店（近卫 shop@(-6944,-7200) / 天灾
//!   shop@(6816,5984)），进场英雄距店 458/约 500 码——600 码闸天然
//!   满足，无需走位；
//! - dummy = `h011`（价 450）→ 真物品 **`I02O`**（速度之靴族，AIms
//!   +50 直挂基座码——186 记档的 9 件载体之一）；
//! - 库存形状：每店 `cur=1 max=1`（Sellunits 静态出生素，185 语义）——
//!   **全图 Boots 总库存 4 双**（双方基地 + 上下边路各一）。「家商店
//!   无限库存」的原版语义未实证，(1,1) 如实记档归 S3 余量；十人各买
//!   一双因此不可行，本刀双阵营各买一双 + 售罄反证。
//!
//! 反证面（已由 153/175 闸测锁定，不重复）：金不足/距离越界/异阵营——
//! 本刀的售罄反证锁「购买后库存扣减的跨请求可见性」。

use super::{load_bridged_game_full, MAP};
use w3sim::Order;

/// 速度之靴真码（dummy h011 的映射目标，探针实证）。
const BOOTS_REAL: i32 = i32::from_be_bytes(*b"I02O");
/// AIms +50 移速的 tick 量化（50/20，186 刀口径）。
const BOOTS_SPEED_BONUS: f32 = 2.5;

fn alive_count(g: &w3bridge::ScriptedGame<'static>) -> usize {
    g.world().entities.iter().filter(|e| e.is_alive()).count()
}

/// 距英雄最近、在货（cur>0）的 Boots 条目：`(店 id, dummy 码)`。
/// 阵营侧自动正确（双方基地各一家，英雄进场即在圈內）
fn nearest_stocked_boots(g: &w3bridge::ScriptedGame<'static>, hero: u32) -> Option<(u32, i32)> {
    let (hx, hy) = {
        let w = g.world();
        let h = w.entity(hero)?;
        (h.x, h.y)
    };
    g.shop_catalogs()
        .iter()
        .filter_map(|(shop, entries)| {
            let (sx, sy) = {
                let w = g.world();
                let s = w.entity(*shop)?;
                (s.x, s.y)
            };
            let d2 = (hx - sx) * (hx - sx) + (hy - sy) * (hy - sy);
            let e = entries
                .iter()
                .find(|e| e.4.contains("Boots of Speed") && e.2 > 0)?;
            Some((*shop, e.0, d2))
        })
        .min_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(shop, item, _)| (shop, item))
}

#[test]
#[ignore = "真人购买装备 e2e（release ~10s；双阵营买靴全链 + 售罄反证）"]
fn real_players_buy_boots_full_chain() {
    let Some(mut g) = load_bridged_game_full() else {
        eprintln!("跳过：缺少 {MAP}");
        return;
    };
    g.call("config").expect("config");
    g.call("main").expect("main");
    g.step().expect("聊天注册预热 1");
    g.step().expect("聊天注册预热 2");
    for player in 0..10u8 {
        let native = g.player_layout().native(player).expect("原生玩家槽");
        g.chat(native, "-ap").expect("模式输入");
    }
    let heroes = w3cli::serve::enter_assisted_heroes(&mut g).expect("十人进场");
    // 近卫 slot0 / 天灾 slot5：双方阵营各证一路（进场位即家商店圈内）
    let picks = [heroes[0], heroes[5]];

    for round in 0..2 {
        let (slot, hero) = picks[round];
        let hero_world = g.vm().world_id_of(hero).expect("英雄世界映射");
        let (shop, dummy) = nearest_stocked_boots(&g, hero_world)
            .unwrap_or_else(|| panic!("slot {slot} 应有在货 Boots 店"));
        let order = Order::BuyItem {
            unit: hero_world,
            shop,
            item: dummy,
        };
        g.authorize_player_order(order)
            .unwrap_or_else(|e| panic!("slot {slot} 购买预检应过：{e:?}"));
        let before = alive_count(&g);
        let sb_before = g.world().entity(hero_world).expect("英雄").speed_bonus;
        assert_eq!(sb_before, 0.0, "slot {slot} 买前应无移速加成");
        g.world().apply(order).expect("购买令世界旁路受理");
        g.step().expect("购买拍泵（269 → 脚本换真物品 → 属性同步）");

        // 全链三证据（同拍完成——探针实证 handler 即时）
        let inv = g.vm().inventory_of(hero);
        assert!(
            inv.iter().any(|(_, code, _)| *code == BOOTS_REAL),
            "slot {slot} 背包应出现真靴 I02O（实得 {inv:?}）"
        );
        let sb = g.world().entity(hero_world).expect("英雄").speed_bonus;
        assert_eq!(
            sb, BOOTS_SPEED_BONUS,
            "slot {slot} 世界移速加成应 +50（2.5/tick）"
        );
        assert_eq!(
            alive_count(&g),
            before + 1,
            "slot {slot} 卖出 dummy 应落地（脚本即买即删前的引擎侧证据）"
        );

        // 售罄反证：同店第二双被库存闸拒（cur 1→0 跨请求可见）
        let second = heroes[if round == 0 { 1 } else { 6 }];
        let (slot2, hero2) = second;
        let hero2_world = g.vm().world_id_of(hero2).expect("队友世界映射");
        let dist_ok = {
            let w = g.world();
            let (hx, hy) = {
                let h = w.entity(hero2_world).expect("队友");
                (h.x, h.y)
            };
            let (sx, sy) = {
                let s = w.entity(shop).expect("店");
                (s.x, s.y)
            };
            (hx - sx) * (hx - sx) + (hy - sy) * (hy - sy) <= 600.0 * 600.0
        };
        if dist_ok {
            let retry = Order::BuyItem {
                unit: hero2_world,
                shop,
                item: dummy,
            };
            let rejected = g.authorize_player_order(retry).is_err();
            assert!(
                rejected,
                "slot {slot2} 售罄后二买应被库存闸拒（cur=1 max=1）"
            );
            let ents = alive_count(&g);
            g.world()
                .apply(retry)
                .expect("二买令世界旁路受理（闸在泵内）");
            g.step().expect("二买拍泵");
            assert!(
                g.vm().inventory_of(hero2).is_empty(),
                "slot {slot2} 被拒后不应有物品入包"
            );
            let sb2 = g.world().entity(hero2_world).expect("队友").speed_bonus;
            assert_eq!(sb2, 0.0, "slot {slot2} 被拒后移速不应变化");
            assert_eq!(alive_count(&g), ents, "被拒购买不应落 dummy");
        }
    }
}
