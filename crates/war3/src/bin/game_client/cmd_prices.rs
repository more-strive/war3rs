//! 命令卡价格/库存数据装载（DOTA-CMDBAR-INTERACT-W，2026-12-21）。
//!
//! 数据源＝单位平衡表 `Units\UnitBalance.slk`（地图包在档＝整档替换，缺档
//! ＝安装生效链；`objdb::unitui_for_map` 先例）。列名映射到 txt 对象表键域（与 `world_entry::unit_cost_from_table`
//! 的 `Goldcost`/`Lumbercost` 读取键对齐）：
//! - `goldcost` → `Goldcost`
//! - `lumbercost` → `Lumbercost`
//! - `fused` → `Foodcost`
//! - `stockMax` → `StockMax`
//! - `stockRegen` → `StockRegen`
//! - `stockStart` → `StockStart`
//!
//! 只做列值并入 [`war3::objtxt::TxtObjectTable`]，不改写既有字符串键；
//! 地图真档读数（DotA v6.83d）：十二售出英雄 `goldcost=250`、`lumbercost`
//! 缺格、`stockMax=1`/`stockRegen=6`/`stockStart=15`。库存列同时供给
//! `SellStock` 售后/上架默认值（`SellItem_PostSale@0x6f3e80e0` 的
//! `vt+0x330/0x334`、`SellItem_AddItemToStock2@0x6f3d92f0` 的默认上限），
//! 不私造库存预检门（购买核 0x6f407f90 无库存检查）。

use std::path::Path;
use war3::objtxt::TxtObjectTable;
use war3::script_runtime::tick_exec::SellStockDefaults;
use war3::slk::parse_slk;
use war3::world_entry::WorldEntryChain;

/// 单位平衡表档名（安装链＋地图包同路径）。
pub const BALANCE_PATH: &str = "Units\\UnitBalance.slk";

/// SLK 列名（小写）→ txt 对象表键名。匹配时列名按 ASCII 忽略大小写。
pub const COLUMN_KEYS: [(&str, &str); 6] = [
    ("goldcost", "Goldcost"),
    ("lumbercost", "Lumbercost"),
    ("fused", "Foodcost"),
    ("stockmax", "StockMax"),
    ("stockregen", "StockRegen"),
    ("stockstart", "StockStart"),
];

fn column_key(header: &[u8]) -> Option<&'static str> {
    let name = std::str::from_utf8(header).ok()?.trim();
    COLUMN_KEYS
        .iter()
        .find(|&&(col, _)| col.eq_ignore_ascii_case(name))
        .map(|&(_, key)| key)
}

/// 解析一份 `UnitBalance.slk` 并写入 `table`（覆盖既有键）。返回写到的
/// 行数（去重后）。
pub fn parse_balance_into(table: &mut TxtObjectTable, bytes: &[u8]) -> usize {
    let Ok(doc) = parse_slk(bytes) else {
        return 0;
    };
    let (max_row, max_col) = doc.extent();
    let mut cols: Vec<(usize, &'static str)> = Vec::new();
    for col in 0..=max_col {
        let Some(header) = doc.column_name(col) else {
            continue;
        };
        if let Some(key) = column_key(header) {
            cols.push((col, key));
        }
    }
    if cols.is_empty() {
        return 0;
    }
    let mut touched = 0usize;
    for row in 1..=max_row {
        let Some(key_bytes) = doc.row_key(row) else {
            continue;
        };
        let Ok(id) = std::str::from_utf8(key_bytes) else {
            continue;
        };
        let id = id.trim();
        if id.is_empty() {
            continue;
        }
        let mut wrote_any = false;
        for &(col, key) in &cols {
            let Some(cell) = doc.cell(col, row) else {
                continue;
            };
            if cell.value.is_empty() {
                continue;
            }
            // 数值列：带引号/非数值前缀按 SLK atoi 语义＝0；空值跳过（不
            // 用 0 覆盖已有键——缺格≠零价）。
            let value = cell.as_int().to_string();
            table.set(id, key, &value);
            wrote_any = true;
        }
        if wrote_any {
            touched += 1;
        }
    }
    touched
}

/// 装载 `UnitBalance.slk` 到新表：地图包在档＝**整档替换**（`objdb::
/// unitui_for_map` / `UnitObjDb::load_effective` 先例，E-0323 OPENING-A B；
/// DotA 地图档为稀疏全量导出——未写格＝默认 0，不与安装档字段合并，否则
/// 地图 `Hmbr` 只写 `goldcost=250` 会残留安装档 `lumbercost=100`）；缺档
/// ＝安装生效链。返回（安装行数，地图行数）——仅用于日志/诊断。
pub fn load_balance_table(root: &Path, map: &str) -> (TxtObjectTable, usize, usize) {
    let mut table = TxtObjectTable::new();
    let mut install_rows = 0usize;
    let mut map_rows = 0usize;
    let map_bytes = war3::mapload::MapArchive::open(Path::new(map))
        .ok()
        .and_then(|mut arc| arc.read(BALANCE_PATH.as_bytes()).ok());
    if let Some(bytes) = map_bytes {
        map_rows = parse_balance_into(&mut table, &bytes);
        return (table, install_rows, map_rows);
    }
    if let Ok(mut chain) = war3::objdb::EffectChain::open(root) {
        if let Some(hit) = chain.read_effective(BALANCE_PATH.as_bytes()) {
            install_rows = parse_balance_into(&mut table, &hit.bytes);
        }
    }
    (table, install_rows, map_rows)
}

/// 把价格/库存列并入 `chain.txt_tables`（保留前序装载的字符串/Func 键；
/// SLK 列后表覆盖同键）。返回（安装行数，地图行数）。
pub fn install_costs(chain: &mut WorldEntryChain, root: &Path, map: &str) -> (usize, usize) {
    let (balance, install_rows, map_rows) = load_balance_table(root, map);
    let mut table = chain.txt_tables().cloned().unwrap_or_default();
    // 只并数值键：balance 表只含 COLUMN_KEYS 键域，merge 不碰字符串键。
    table.merge(balance);
    let defaults = stock_defaults_from_table(&table);
    chain.set_txt_tables(table);
    chain.install_unit_stock_defaults(defaults);
    (install_rows, map_rows)
}

/// 从合并表抽单位库存默认值（`StockMax`/`StockRegen`/`StockStart` → 单位
/// 类型 fourCC 大端 id）。三键全缺的行跳过；缺键退 0（未装载先例）。
pub fn stock_defaults_from_table(table: &TxtObjectTable) -> std::collections::BTreeMap<u32, SellStockDefaults> {
    let mut out = std::collections::BTreeMap::new();
    for id in table.ids() {
        let bytes = id.as_bytes();
        if bytes.len() != 4 {
            continue;
        }
        let max = table.get(id, "StockMax");
        let regen = table.get(id, "StockRegen");
        let start = table.get(id, "StockStart");
        if max.is_none() && regen.is_none() && start.is_none() {
            continue;
        }
        let unit_id = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        let parse = |v: Option<&str>| {
            v.and_then(|s| s.trim().parse::<f32>().ok()).unwrap_or(0.0)
        };
        out.insert(
            unit_id,
            SellStockDefaults {
                stock_max: parse(max),
                stock_regen: parse(regen),
                stock_start: parse(start),
            },
        );
    }
    out
}

/// 从 TxtObjectTable 读金/木价（键 `Goldcost`/`Lumbercost`；缺键/非数＝0）。
pub fn gold_lumber(table: &TxtObjectTable, id: &str) -> (i32, i32) {
    (
        numeric_key(table, id, "Goldcost").unwrap_or(0),
        numeric_key(table, id, "Lumbercost").unwrap_or(0),
    )
}

/// 数值键读取（键名忽略大小写；值 trim 后 parse::<i32>；失败 None）。
pub fn numeric_key(table: &TxtObjectTable, id: &str, key: &str) -> Option<i32> {
    let sec = table.section(id)?;
    sec.iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(key))
        .and_then(|(_, v)| v.trim().parse::<i32>().ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic_slk() -> Vec<u8> {
        // 最小 SLK：头 + 表头行（goldcost/lumbercost/fused/stockMax/stockRegen/stockStart）
        // + 两数据行（Hmbr 有金木，H000 仅金）。
        let mut s = String::new();
        s.push_str("ID;PWXL;N;E\n");
        s.push_str("B;X7;Y3;D1\n");
        s.push_str("C;X1;Y1;K\"unitbalance\"\n");
        s.push_str("C;X2;Y1;K\"goldcost\"\n");
        s.push_str("C;X3;Y1;K\"lumbercost\"\n");
        s.push_str("C;X4;Y1;K\"fused\"\n");
        s.push_str("C;X5;Y1;K\"stockMax\"\n");
        s.push_str("C;X6;Y1;K\"stockRegen\"\n");
        s.push_str("C;X7;Y1;K\"stockStart\"\n");
        s.push_str("C;X1;Y2;K\"Hmbr\"\n");
        s.push_str("C;X2;Y2;K250\n");
        s.push_str("C;X3;Y2;K0\n");
        s.push_str("C;X4;Y2;K1\n");
        s.push_str("C;X5;Y2;K1\n");
        s.push_str("C;X6;Y2;K6\n");
        s.push_str("C;X7;Y2;K15\n");
        s.push_str("C;X1;Y3;K\"H000\"\n");
        s.push_str("C;X2;Y3;K425\n");
        s.push_str("C;X5;Y3;K3\n");
        s.push_str("E\n");
        s.into_bytes()
    }

    #[test]
    fn parses_balance_columns_into_txt_keys() {
        let mut table = TxtObjectTable::new();
        let n = parse_balance_into(&mut table, &synthetic_slk());
        assert_eq!(n, 2);
        assert_eq!(gold_lumber(&table, "Hmbr"), (250, 0));
        assert_eq!(numeric_key(&table, "Hmbr", "Foodcost"), Some(1));
        assert_eq!(numeric_key(&table, "Hmbr", "StockMax"), Some(1));
        assert_eq!(numeric_key(&table, "Hmbr", "StockRegen"), Some(6));
        assert_eq!(numeric_key(&table, "Hmbr", "StockStart"), Some(15));
        // 缺格不写零覆盖：H000 无 lumbercost 键。
        assert_eq!(numeric_key(&table, "H000", "Lumbercost"), None);
        assert_eq!(gold_lumber(&table, "H000"), (425, 0));
        assert_eq!(numeric_key(&table, "H000", "StockMax"), Some(3));
    }

    #[test]
    fn merge_preserves_existing_string_keys_and_later_slk_overwrites_cost() {
        let mut table = TxtObjectTable::new();
        table.set("Hmbr", "Name", "Lord of Olympus");
        table.set("Hmbr", "Goldcost", "425");
        let mut slk = TxtObjectTable::new();
        parse_balance_into(&mut slk, &synthetic_slk());
        // 后表覆写（地图覆盖安装语义）。
        table.merge(slk);
        assert_eq!(table.get("Hmbr", "Name"), Some("Lord of Olympus"));
        assert_eq!(gold_lumber(&table, "Hmbr"), (250, 0));
    }

    #[test]
    fn stock_defaults_from_table_reads_balance_columns() {
        let mut table = TxtObjectTable::new();
        parse_balance_into(&mut table, &synthetic_slk());
        let defaults = stock_defaults_from_table(&table);
        let hmbr = u32::from_be_bytes(*b"Hmbr");
        let h000 = u32::from_be_bytes(*b"H000");
        assert_eq!(
            defaults.get(&hmbr),
            Some(&SellStockDefaults {
                stock_max: 1.0,
                stock_regen: 6.0,
                stock_start: 15.0,
            })
        );
        assert_eq!(
            defaults.get(&h000),
            Some(&SellStockDefaults {
                stock_max: 3.0,
                stock_regen: 0.0,
                stock_start: 0.0,
            })
        );
    }

    #[test]
    fn empty_or_bad_bytes_yield_zero() {
        let mut table = TxtObjectTable::new();
        assert_eq!(parse_balance_into(&mut table, b""), 0);
        assert_eq!(parse_balance_into(&mut table, b"not an slk"), 0);
        assert!(table.ids().next().is_none());
    }
}
