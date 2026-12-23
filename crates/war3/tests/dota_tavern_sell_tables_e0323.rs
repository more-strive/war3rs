//! 生产站售表登记面全量钉值（P2-SALE-CLOSE2-W，2026-12-23）：lib
//! `WorldEntryChain::register_sell_tables`（DOTA-CMDBAR2-W 生产登记单一源）
//! ×真档 Func 合并表×E-0323 OPENING-A 摘要十二酒馆 `Sellunits` 清单逐馆
//! 对拍。收口窗补面：`dota_menu_sale_from_cursor` 只对拍首馆首记录，其余
//! 十一馆的生产登记内容此前无钉值。
//!
//! # 证据契约（在库，零新取证）
//!
//! - **权威面**：`evidence/summaries/e0323-opening-camera-a.txt` NEUTRAL 段
//!   恰 12 行（六 Sentinel＋六 Scourge），`sellunits=Sellunits=` 逗号 fourCC
//!   清单＝E-0323 事实 B（本套件逐字解析，不硬编码馆表）。
//! - **解析器**＝`war3::objtxt::{TxtObjectTable::sell_table, TxtObjectTable::
//!   merge}`（R528 单一源）；值形＝逗号分隔 4CC→fourCC 大端 i32。
//! - **登记面**＝`register_sell_tables`（活性脚本单位×`Sellunits` 行查表
//!   登记/覆盖幂等；返回登记数；DOTA-CMDBAR2-W）。
//! - **装载序**＝安装 EffectChain 带→地图包后表覆写（DOTA-CMDBAR3-W
//!   声明承载；本套件只合并 Func 半边＝`Sellunits` 载体档）。
//! - **bin 生产站**＝`command_card::install_sell_tables`（headless 读数
//!   `SELL-TABLE bands=18 sections_registered=38`＝地图另含非酒馆
//!   Sellunits 单位；本套件不钉总数，只钉十二酒馆逐馆相等）。
//!
//! # 显式边界
//!
//! bin 站的带装载序与 Strings/Art 面（`install_sell_tables` 十二带声明）归
//! bin 模块头与 `cmdbar_sell_art_r532`／`dota_menu_sale_from_cursor` 活性
//! 行为面；本套件不重钉。非酒馆 Sellunits 单位的 26 笔登记内容不在 E-0323
//! 摘要权威面内＝不猜不钉。

#![allow(dead_code)]

mod common;
#[path = "dota_lane/mod.rs"]
mod dota_lane;
#[path = "../src/bin/game_client/script_bootstrap.rs"]
mod script_bootstrap;

use std::path::Path;

use dota_lane::{boot_dota_lane, missing_corpus, skip_or_fail, CORPUS, DOTA_SHA256};
use war3::objtxt::{parse_txt_object_table, TxtObjectTable};
use war3::world_entry::WorldEntryChain;

/// E-0323 摘要路径（同 `dota_purchase/harness.rs::OPENING_A_SUMMARY` 单一
/// 源常量；本套件自持副本＝先例 `dota_buy_hero` 各套件自足口径）。
const OPENING_A_SUMMARY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0323-opening-camera-a.txt"
);

/// 安装 EffectChain 带（Func 半边；`install_sell_tables` 前六名同序）。
const INSTALL_FUNC_BANDS: [&str; 6] = [
    "Units\\CustomUnitFunc.txt",
    "Units\\HumanUnitFunc.txt",
    "Units\\OrcUnitFunc.txt",
    "Units\\NightElfUnitFunc.txt",
    "Units\\UndeadUnitFunc.txt",
    "Units\\NeutralUnitFunc.txt",
];

/// 地图包覆盖档（Func 半边；`install_sell_tables` 地图段 Func 六名同序；
/// 后表覆写安装带＝DOTA-CMDBAR3-W 沿留⑤勘正）。
const MAP_FUNC_BANDS: [&str; 6] = [
    "Units\\CampaignUnitFunc.txt",
    "Units\\HumanUnitFunc.txt",
    "Units\\OrcUnitFunc.txt",
    "Units\\UndeadUnitFunc.txt",
    "Units\\NightElfUnitFunc.txt",
    "Units\\NeutralUnitFunc.txt",
];

fn fourcc(name: &str) -> i32 {
    let b = name.as_bytes();
    assert_eq!(b.len(), 4, "fourCC 四字节：{name}");
    i32::from_be_bytes([b[0], b[1], b[2], b[3]])
}

/// E-0323 摘要 NEUTRAL 段逐行解析（恰 12 酒馆；行式＝`NEUTRAL <id> name=…
/// sellunits=Sellunits=<逗号清单>`）。
fn summary_taverns() -> Vec<(String, Vec<i32>)> {
    let text = std::fs::read_to_string(OPENING_A_SUMMARY).expect("读 E-0323 OPENING-A 摘要");
    let rows: Vec<(String, Vec<i32>)> = text
        .lines()
        .filter(|l| l.starts_with("NEUTRAL n") && l.contains("sellunits=Sellunits="))
        .map(|l| {
            let id = l
                .split_whitespace()
                .nth(1)
                .expect("NEUTRAL 行第二 token=馆 id");
            let list = l.split("sellunits=Sellunits=").nth(1).expect("清单段");
            let ids: Vec<i32> = list.trim_end().split(',').map(fourcc).collect();
            (id.to_string(), ids)
        })
        .collect();
    assert_eq!(rows.len(), 12, "E-0323 摘要 NEUTRAL 段恰十二酒馆");
    rows
}

/// 生产站同序 Func 合并表（安装带→地图包后表覆写）。
fn merged_func_table(root: &Path, map: &Path) -> TxtObjectTable {
    let mut table = TxtObjectTable::new();
    let mut chain_eff = war3::objdb::EffectChain::open(root).ok();
    for name in INSTALL_FUNC_BANDS {
        if let Some(hit) = chain_eff
            .as_mut()
            .and_then(|c| c.read_effective(name.as_bytes()))
        {
            if let Ok(t) = parse_txt_object_table(&hit.bytes) {
                table.merge(t);
            }
        }
    }
    let mut archive = war3::mapload::MapArchive::open(map).ok();
    if let Some(arc) = archive.as_mut() {
        for name in MAP_FUNC_BANDS {
            if let Ok(bytes) = arc.read(name.as_bytes()) {
                if let Ok(t) = parse_txt_object_table(&bytes) {
                    table.merge(t);
                }
            }
        }
    }
    table
}

fn handle_of(chain: &mut WorldEntryChain, id: i32) -> i32 {
    let exec = chain.script_exec_mut().expect("车道在场");
    *exec
        .core
        .units()
        .iter()
        .find(|(_, r)| r.unit_id == id && !r.removed)
        .unwrap_or_else(|| panic!("活性单位 {}", String::from_utf8_lossy(&id.to_be_bytes())))
        .0
}

/// 十二酒馆逐馆：生产登记面（`register_sell_tables`）登记的售表逐项等于
/// E-0323 摘要清单；重登记幂等（覆盖形，表不变）。地图包档为权威（安装带
/// 即使同名也遭后表覆写——装载序声明面）。
#[test]
fn register_sell_tables_matches_e0323_twelve_taverns() {
    let map = dota_lane::dota_path();
    if let Some(missing) = missing_corpus(Path::new(CORPUS), &map) {
        return skip_or_fail(missing);
    }
    {
        // 地图身份门（与各入口套件同集；sha256 单一源＝`war3::loader::
        // installroot::sha256_file`，menu_sale 同源）。
        let got = war3::loader::installroot::sha256_file(&map).expect("读图");
        assert_eq!(got, DOTA_SHA256, "DotA 样本身份");
    }
    let table = merged_func_table(Path::new(CORPUS), &map);
    let mut booted = match boot_dota_lane() {
        Ok(b) => b,
        Err(missing) => return skip_or_fail(missing),
    };
    let chain = &mut booted.chain;
    let first = chain.register_sell_tables(&table);
    eprintln!("REGISTER first={first}");
    assert!(
        first >= 12,
        "生产登记面至少登记十二酒馆（实 {first}；地图另含非酒馆 Sellunits 单位）"
    );
    for (tavern_id, want) in summary_taverns() {
        let id = fourcc(&tavern_id);
        let handle = handle_of(chain, id);
        let entity = {
            let exec = chain.script_exec_mut().expect("车道在场");
            exec.core.world_entity_of(handle).expect("酒馆实体")
        };
        let ability = chain
            .sell_ability_for_entity(entity)
            .unwrap_or_else(|| panic!("酒馆 {tavern_id} 应已登记售表"));
        assert_eq!(ability.owner, handle, "酒馆 {tavern_id} 登记宿主＝脚本句柄");
        let got: Vec<String> = ability
            .sell_table
            .iter()
            .map(|v| String::from_utf8_lossy(&v.to_be_bytes()).into_owned())
            .collect();
        let want_str: Vec<String> = want
            .iter()
            .map(|v| String::from_utf8_lossy(&v.to_be_bytes()).into_owned())
            .collect();
        assert_eq!(got, want_str, "酒馆 {tavern_id} 售表＝E-0323 摘要清单");
        eprintln!("TAVERN {tavern_id} sellunits={}", got.join(","));
    }
    // 幂等覆盖：重登记后表不变（register/覆盖形）。
    let second = chain.register_sell_tables(&table);
    assert_eq!(second, first, "重登记登记数幂等");
    let (tavern_id, want) = summary_taverns().remove(0);
    let handle = handle_of(chain, fourcc(&tavern_id));
    let entity = {
        let exec = chain.script_exec_mut().expect("车道在场");
        exec.core.world_entity_of(handle).expect("酒馆实体")
    };
    let ability = chain.sell_ability_for_entity(entity).expect("重登记后仍在");
    assert_eq!(ability.sell_table, want, "重登记后首馆售表不变");
}

/// 非售单位零订单：能量圈 `ncop`（world 活性、无 `Sellunits` 行）无登记
/// 售表，`purchase_for_entity` 返回 None（零订单零副作用）。
#[test]
fn circle_of_power_has_no_sell_table_and_purchase_is_none() {
    let map = dota_lane::dota_path();
    if let Some(missing) = missing_corpus(Path::new(CORPUS), &map) {
        return skip_or_fail(missing);
    }
    let table = merged_func_table(Path::new(CORPUS), &map);
    let mut booted = match boot_dota_lane() {
        Ok(b) => b,
        Err(missing) => return skip_or_fail(missing),
    };
    let chain = &mut booted.chain;
    chain.register_sell_tables(&table);
    let ncop = fourcc("ncop");
    let handle = handle_of(chain, ncop);
    let entity = {
        let exec = chain.script_exec_mut().expect("车道在场");
        exec.core.world_entity_of(handle).expect("能量圈实体")
    };
    assert!(
        chain.sell_ability_for_entity(entity).is_none(),
        "能量圈无 Sellunits 行＝不登记售表"
    );
    assert!(
        chain.purchase_for_entity(entity, fourcc("Hmbr")).is_none(),
        "未登记售表＝零订单"
    );
}
