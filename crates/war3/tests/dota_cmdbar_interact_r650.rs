//! 命令面板真实语料交互链核验（DOTA-CMDBAR-INTERACT-W，2026-12-21）。
//!
//! 覆盖本窗新增消费面：
//! - `cmd_prices`：DotA 地图包 `Units\UnitBalance.slk` 整档替换装载（价格/
//!   库存字段），与 `unit_cost_from_table` 读侧对齐。
//! - `cmd_tooltip`：六种族字符串/Func 安装链＋地图包覆盖、`war3map.wts`
//!   展开、`UI\MiscUI.txt` `[FontHeights]` 三行字号、`TipFrame::row_set`
//!   帧构建文本/费用格/显隐旗。
//! - `WorldEntryChain::purchase_for_entity_gated`：资源可负担门（E-0256
//!   增补十一 `FUN_6f3dc780`：金不足→8、木不足→9、金先于木）经真实 DotA
//!   车道驱动：拒绝零产出零扣款；达价完成扣款＋产出归购买者。
//!
//! # 证据契约（在库，零新 REA job）
//!
//! - **地图覆盖语义**：E-0323 OPENING-A B `unitui_for_map` 先例（地图档在档
//!   ＝整档替换，缺＝安装生效链）；DotA 地图 UnitBalance 603,499B 稀疏全量
//!   导出（`Hmbr` 行仅 `goldcost=250`，无 `lumbercost` 格）。
//! - **可负担门码**：E-0256 增补十一 `FUN_6f3dc780`（`< 金价 → 8`，`< 木价
//!   → 9`，否则 0；金先于木；显示量＝存储/10）。
//! - **地图字符串**：DotA 地图包六档 `Units\*UnitStrings.txt` 覆盖
//!   （`Hmbr Name="Lord of Olympus"`、`UberTip` 大写 T 变体；`n008` 建筑
//!   `Name="Intelligence (Sentinel - 1)"`/`Tip=Build Tavern`/`Description=
//!   Allows you to hire various Heroes.`）。
//! - **字号**：War3Patch `UI\MiscUI.txt` `[FontHeights]` ToolTipName/
//!   ToolTipDesc/ToolTipCost = 0.011（E-0334 面）。
//! - **库存门**：单位售卖臂引擎语义未证（e0309 物品侧不外推）——库存字段
//!   只核读数，不设产品门。
//!
//! # 边界
//!
//! 只验数据装载/帧构建文本与产品购买门；窗口像素发射与悬停状态由
//! `game_client` 运行期日志（`CMD-TIP`/`CMDBAR-BUY`）承载，不在本套件。

#![allow(dead_code)]

mod common;

#[path = "../src/bin/game_client/script_bootstrap.rs"]
mod script_bootstrap;

#[path = "../src/bin/game_client/cmd_prices.rs"]
mod cmd_prices;

#[path = "../src/bin/game_client/cmd_tooltip.rs"]
mod cmd_tooltip;

#[path = "dota_lane/mod.rs"]
mod dota_lane;

#[path = "dota_purchase/mod.rs"]
mod purchase;

use std::path::Path;

use cmd_tooltip::{build_tip_frame, CommandTipData};
use purchase::harness::*;
use war3::objtxt::TxtObjectTable;
use war3::script_runtime::tick_exec::{PurchaseOutcome, PurchasePrices, PurchaseRejection};
use war3::world_entry::unit_cost_from_table;

const DOTA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/DotA v6.83d.w3x"
);
const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// E-0323 OPENING-A 摘要 `NEUTRAL n008` 行 Sellunits 12 项（机械读出）。
fn n008_sell_ids() -> Vec<String> {
    let text = std::fs::read_to_string(OPENING_A_SUMMARY).expect("读 E-0323 OPENING-A 摘要");
    let line = text
        .lines()
        .find(|l| l.starts_with("NEUTRAL n008 "))
        .expect("摘要应有 NEUTRAL n008 行");
    line.split("sellunits=Sellunits=")
        .nth(1)
        .expect("n008 行应有 Sellunits 清单")
        .split(',')
        .map(|s| s.to_string())
        .collect()
}

/// 真档读数：UnitBalance 整档替换→12 售出英雄 250 金 0 木、库存字段在档；
/// n008 工具提示名/描述/行映射；字号 0.011；帧文本/费用格/显隐旗成立。
#[test]
fn real_dota_prices_and_tooltip_texts_r650() {
    let map_path = dota_lane::dota_path();
    if let Some(missing) = dota_lane::missing_corpus(Path::new(CORPUS), &map_path) {
        dota_lane::skip_or_fail(missing);
        return;
    }
    let map = DOTA;
    let ids = n008_sell_ids();
    assert_eq!(ids.len(), 12, "n008 售表 12 项（摘要机械读出）");
    for expect in ["Hmbr", "Hjai", "H004", "Hblm", "N00B", "N0EG"] {
        assert!(ids.iter().any(|id| id == expect), "售表应含 {expect}");
    }

    // 价格/库存表：地图档在档＝整档替换。
    let (costs, install_rows, map_rows) = cmd_prices::load_balance_table(Path::new(CORPUS), map);
    assert_eq!(
        install_rows, 0,
        "地图 UnitBalance 在档→不读安装档（整档替换）"
    );
    assert!(
        map_rows > 100,
        "地图 UnitBalance 行数应覆盖全表：{map_rows}"
    );
    for id in &ids {
        let (gold, lumber) = cmd_prices::gold_lumber(&costs, id);
        assert_eq!(gold, 250, "{id} 地图 UnitBalance goldcost=250");
        assert_eq!(lumber, 0, "{id} 地图整档替换后 lumbercost 缺格=0");
        assert_eq!(
            cmd_prices::numeric_key(&costs, id, "StockMax"),
            Some(1),
            "{id} stockMax=1"
        );
        assert_eq!(
            cmd_prices::numeric_key(&costs, id, "StockRegen"),
            Some(6),
            "{id} stockRegen=6"
        );
        assert_eq!(
            cmd_prices::numeric_key(&costs, id, "StockStart"),
            Some(15),
            "{id} stockStart=15"
        );
    }
    // 与 world_entry::unit_cost_from_table 键域对齐（合并表）。
    let mut merged = TxtObjectTable::new();
    merged.set("Hmbr", "Name", "Lord of Olympus");
    merged.merge(costs.clone());
    assert_eq!(
        unit_cost_from_table(Some(&merged), "Hmbr"),
        (250, 0),
        "unit_cost_from_table 读 SLK 并入键 Goldcost/Lumbercost"
    );

    // 工具提示数据包（安装链＋地图覆盖＋wts＋字号）。
    let data = CommandTipData::load(Path::new(CORPUS), map);
    assert!(
        data.strings.ids().count() > 100,
        "六档字符串表并入（{} 节）",
        data.strings.ids().count()
    );
    assert!(
        data.funcs.ids().count() > 100,
        "六档 Func 表并入（{} 节）",
        data.funcs.ids().count()
    );
    assert!(
        data.costs.ids().count() > 100,
        "价格/库存表并入（{} 节）",
        data.costs.ids().count()
    );
    assert!(
        data.wts.len() > 0,
        "地图 war3map.wts 展开表非空（{} 条）",
        data.wts.len()
    );
    for (label, h) in [
        ("name", data.heights.name),
        ("desc", data.heights.desc),
        ("cost", data.heights.cost),
    ] {
        assert!(
            (h - 0.011).abs() < 1e-6,
            "MiscUI [FontHeights] ToolTip{label} 应为 0.011，得 {h}"
        );
    }

    // Hmbr：名/Lord of Olympus；UberTip 大写 T 变体；Tip 与名同→无行2；
    // 有行3（utip 旗置位）；帧宽高>0、费用格=250、显隐旗=1。
    let hmbr = data.tip_text("Hmbr");
    assert_eq!(hmbr.name, "Lord of Olympus");
    assert_eq!(hmbr.tip, "Lord of Olympus");
    assert!(!hmbr.ubertip.is_empty(), "Hmbr UberTip 变体已解析");
    assert!(
        hmbr.ubertip.len() > hmbr.name.len(),
        "Hmbr 扩展描述应长于标题（非空文本面）"
    );
    // 真档 `Hmbr UberTip` 为 Profile 逗号多值（首段 Zeus 描述后跟
    // Mountain King 残段）；弹窗只取首段，不得拼入后续残段。
    {
        let mut archive = war3::mapload::MapArchive::open(Path::new(map)).expect("地图包可开");
        let raw = archive
            .read(b"Units\\CampaignUnitStrings.txt")
            .expect("真档 CampaignUnitStrings 在包");
        let raw_text = String::from_utf8_lossy(&raw);
        assert!(
            raw_text.contains(
                "Movement speed of 295.\",\" adept at offensive combat and disrupting enemy troops."
            ),
            "真档 Hmbr UberTip 原行确含逗号引号残段"
        );
    }
    assert!(
        hmbr.ubertip.ends_with("Movement speed of 295."),
        "Hmbr 描述止于首段原文：{:?}",
        hmbr.ubertip
    );
    for stray in [
        "adept at offensive combat",
        "Thunder Clap",
        "Bash and Avatar",
        "Attacks land units",
    ] {
        assert!(
            !hmbr.ubertip.contains(stray),
            "Hmbr 描述不应混入后续逗号引号段 {stray:?}：{:?}",
            hmbr.ubertip
        );
    }
    let tip = build_tip_frame(&data, "Hmbr").expect("Hmbr 应构建 tooltip 帧");
    assert_eq!(tip.gold, 250);
    assert_eq!(tip.lumber, 0);
    assert_eq!(tip.stock_max, Some(1));
    assert_eq!(tip.line1, "Lord of Olympus");
    assert_eq!(tip.line2, None, "Tip 与 Name 相同→无第二行");
    assert_eq!(tip.line3.as_deref(), Some(hmbr.ubertip.as_str()));
    assert_eq!(tip.frame.render1.text(), Some(tip.line1.as_bytes()));
    assert_eq!(tip.frame.costs[0].text(), Some(&b"250"[..]));
    assert_eq!(tip.frame.costs[1].text(), None, "木价 0 不写成本格");
    assert_eq!(tip.frame.show_flag, 1);
    assert!(tip.frame.utip_flag != 0, "行3 非空→utip 旗置位");
    assert!(tip.frame.width > 0.0 && tip.frame.height > 0.0);
    assert_eq!(tip.frame.render1.height, data.heights.name);
    assert_eq!(tip.frame.render2.height, data.heights.desc);
    assert_eq!(tip.frame.render3.height, data.heights.desc);
    assert_eq!(tip.frame.costs[0].height, data.heights.cost);

    // n008：建筑名/Tip/Description 三行映射。
    let n008 = data.tip_text("n008");
    assert_eq!(n008.name, "Intelligence (Sentinel - 1)");
    assert_eq!(n008.tip, "Build Tavern");
    assert!(
        n008.ubertip.contains("hire various Heroes"),
        "n008 Description 作为行3：{:?}",
        n008.ubertip
    );
    let n008_tip = build_tip_frame(&data, "n008").expect("n008 应构建 tooltip 帧");
    assert_eq!(n008_tip.line1, "Intelligence (Sentinel - 1)");
    assert_eq!(n008_tip.line2.as_deref(), Some("Build Tavern"));
    assert_eq!(n008_tip.line3.as_deref(), Some(n008.ubertip.as_str()));
    assert_eq!(
        n008_tip.frame.render1.text(),
        Some(n008_tip.line1.as_bytes())
    );
    assert_eq!(
        n008_tip.frame.render2.text(),
        Some(b"Build Tavern".as_slice())
    );

    // 全部 12 售出英雄均可构建 tooltip（名非空、费用格 250）。
    for id in &ids {
        let t = build_tip_frame(&data, id)
            .unwrap_or_else(|| panic!("{id} 应构建 tooltip 帧（树/costs 在档）"));
        assert!(!t.text.name.is_empty(), "{id} Name 非空");
        assert_eq!(t.gold, 250, "{id} tooltip 金价=250");
        assert_eq!(t.lumber, 0, "{id} tooltip 木价=0");
        assert_eq!(t.frame.costs[0].text(), Some(&b"250"[..]));
        assert_eq!(
            t.text.ubertip,
            t.line3.clone().unwrap_or_default(),
            "{id} ubertip 行"
        );
    }

    // 安装链热键：halt Hotkey=A（Tip 色标 |cffffcc00A|r 同源）。
    let halt = data.tip_text("halt");
    assert_eq!(halt.hotkey, Some('A'), "halt Hotkey=A");
    assert!(data.hotkey_matches("halt", 'a'));
    assert!(!data.hotkey_matches("halt", 'b'));
    // 售出英雄 Hue 热键空字段 → 无热键（不误取 Name 首字母）。
    assert_eq!(hmbr.hotkey, None, "Hmbr Hotkey 空、无色标→无热键");
}

/// 真实 DotA 车道的资源门购买：Install 档安装价格表→chain.txt_tables→
/// `purchase_for_entity_gated`。金不足(码8)/木不足(码9)→Rejected(SellGate)
/// 零产出零扣款；达价→Completed、扣金木、售出英雄归购买者。
#[test]
fn dota_gated_purchase_rejects_and_completes_r650() {
    let map_path = dota_lane::dota_path();
    if let Some(missing) = dota_lane::missing_corpus(Path::new(CORPUS), &map_path) {
        dota_lane::skip_or_fail(missing);
        return;
    }
    let map = DOTA.to_string();
    let mut lane = match purchase_lane() {
        Ok(lane) => lane,
        Err(missing) => {
            dota_lane::skip_or_fail(missing);
            unreachable!("严格模式缺语料应已失败")
        }
    };
    let tavern = lane.tavern;
    let table = summary_sellunits();
    let hmbr = fourcc(b"Hmbr");
    assert!(table.contains(&hmbr), "n008 售表含 Hmbr");
    register_sell_table(&mut lane, tavern, &table);

    // 价格表整档替换并入 chain.txt_tables。
    let (install_rows, map_rows) =
        cmd_prices::install_costs(&mut lane.chain, Path::new(CORPUS), &map);
    assert_eq!(install_rows, 0);
    assert!(map_rows > 100);
    assert_eq!(
        unit_cost_from_table(lane.chain.txt_tables(), "Hmbr"),
        (250, 0),
        "chain.txt_tables 携带 Hmbr 地图价 (250,0)"
    );

    // 所选酒馆的落世界实体锚（purchase_for_entity_gated 的实体→句柄反查）。
    let entity = {
        let exec = lane.chain.script_exec_mut().expect("车道在场");
        exec.core
            .world_entity_of(tavern)
            .expect("酒馆 n008 应已落世界实体锚")
    };
    let local_slot = {
        let exec = lane.chain.script_exec_mut().expect("车道在场");
        exec.core.map_host().local_slot.expect("脚本车道应设本地槽")
    };
    assert_eq!(local_slot, LOCAL_SLOT, "车道本地槽＝台架 LOCAL_SLOT");

    // ① 金不足：249 < 250（金先于木；木 0 够）→ 码 8 拒绝。
    set_player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_GOLD, 249);
    set_player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_LUMBER, 0);
    let gold_before = player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_GOLD);
    let units_before = alive_unit_count(&mut lane);
    {
        let exec = lane.chain.script_exec_mut().expect("车道在场");
        exec.core.clear_trigger_journal();
    }
    let report = lane
        .chain
        .purchase_for_entity_gated(entity, hmbr)
        .expect("已登记售表实体应返回报告");
    assert_eq!(
        report.outcome,
        PurchaseOutcome::Rejected(PurchaseRejection::SellGate),
        "金不足→vt+0x300 门拒"
    );
    assert_eq!(report.gate_code, 8, "金不足门码=8（FUN_6f3dc780）");
    assert_eq!(report.sold, 0, "拒绝零产出");
    assert!(report.charged.is_none(), "拒绝零扣款");
    assert!(report.emission.is_none(), "拒绝零发射");
    assert_eq!(report.stations, Vec::new(), "拒绝无站序");
    assert_eq!(alive_unit_count(&mut lane), units_before, "拒绝零新增单位");
    assert_eq!(
        player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_GOLD),
        gold_before,
        "拒绝金不变"
    );
    {
        let exec = lane.chain.script_exec_mut().expect("车道在场");
        let journal: Vec<_> = exec.core.trigger_journal().iter().cloned().collect();
        assert_eq!(sell_fire_core_count(&journal), 0, "拒绝零售卖激发核边");
        assert!(
            !journal.iter().any(|e| matches!(
                e.op,
                war3::script_runtime::tick_exec::TriggerJournalOp::SellUnitEmitted { .. }
            )),
            "拒绝零 SellUnitEmitted"
        );
    }

    // ② 木不足（显式改价 Lumbercost=5，金 1000 足）→ 码 9 拒绝。
    {
        let mut t = lane.chain.txt_tables().cloned().unwrap_or_default();
        t.set("Hmbr", "Lumbercost", "5");
        lane.chain.set_txt_tables(t);
    }
    assert_eq!(
        unit_cost_from_table(lane.chain.txt_tables(), "Hmbr"),
        (250, 5)
    );
    set_player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_GOLD, 1_000);
    set_player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_LUMBER, 4);
    let gold_before = player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_GOLD);
    let lumber_before = player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_LUMBER);
    let report = lane
        .chain
        .purchase_for_entity_gated(entity, hmbr)
        .expect("报告");
    assert_eq!(
        report.outcome,
        PurchaseOutcome::Rejected(PurchaseRejection::SellGate),
        "木不足→vt+0x300 门拒"
    );
    assert_eq!(report.gate_code, 9, "木不足门码=9");
    assert_eq!(alive_unit_count(&mut lane), units_before, "拒绝零新增单位");
    assert_eq!(
        player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_GOLD),
        gold_before
    );
    assert_eq!(
        player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_LUMBER),
        lumber_before
    );

    // ③ 达价（边界：金恰 250、木恰 5 显式价）→ Completed，扣款、产出归买家。
    set_player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_GOLD, 250);
    set_player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_LUMBER, 5);
    let report = lane
        .chain
        .purchase_for_entity_gated(entity, hmbr)
        .expect("报告");
    assert_eq!(report.outcome, PurchaseOutcome::Completed, "达价完成");
    assert_eq!(report.gate_code, 0, "放行门码 0");
    assert_eq!(
        report.charged,
        Some(PurchasePrices {
            gold: 250,
            lumber: 5
        })
    );
    assert_ne!(report.sold, 0);
    assert_eq!(
        player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_GOLD),
        0,
        "金恰扣 250"
    );
    assert_eq!(
        player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_LUMBER),
        0,
        "木恰扣 5"
    );
    let sold = unit_view(&mut lane, report.sold);
    assert_eq!(sold.unit_id, hmbr, "售出类型=订单 id");
    assert_eq!(sold.owner, LOCAL_SLOT, "售出英雄归本地买家");
    assert!(sold.is_hero, "Hmbr 为英雄单位");
    assert_eq!(
        alive_unit_count(&mut lane),
        units_before + 1,
        "恰新增一名英雄"
    );

    // ④ 还原真实木价 0：金 249 拒、金 250 完成且仅扣 250 金。
    {
        let mut t = lane.chain.txt_tables().cloned().unwrap_or_default();
        t.set("Hmbr", "Lumbercost", "0");
        lane.chain.set_txt_tables(t);
    }
    set_player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_GOLD, 249);
    let report = lane
        .chain
        .purchase_for_entity_gated(entity, hmbr)
        .expect("报告");
    assert_eq!(
        report.outcome,
        PurchaseOutcome::Rejected(PurchaseRejection::SellGate)
    );
    assert_eq!(report.gate_code, 8);
    set_player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_GOLD, 250);
    let report = lane
        .chain
        .purchase_for_entity_gated(entity, hmbr)
        .expect("报告");
    assert_eq!(report.outcome, PurchaseOutcome::Completed);
    assert_eq!(
        report.charged,
        Some(PurchasePrices {
            gold: 250,
            lumber: 0
        })
    );
    assert_eq!(
        player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_GOLD),
        0,
        "真实价扣 250 金"
    );
    assert_eq!(
        player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_LUMBER),
        0,
        "木价 0 不扣木"
    );
}
