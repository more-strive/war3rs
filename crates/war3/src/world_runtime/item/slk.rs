//! `Units\ItemData.slk` 行模型与 `CItemClass` 串→枚举（E-0309 契约 I1；
//! 2026-12-02 I2-W 写码窗，纯消费零新取证）。
//!
//! 证据：`docs/evidence/e0309.md` Q1——
//! - `CItemClass` 串→枚举 `0x6f63a8e0`（大小写不敏感 `SStrCmpI`；真字节 9/9）：
//!   `0='permanent'`、`1='charged'`、`2='powerup'`、`3='artifact'`、
//!   `4='purchasable'`、`5='campaign'`、`6='miscellanous'`（原版拼写少 `e`）、
//!   `7=ITEM_TYPE_ANY`（未知／空指针）；
//! - `CItemDB 0x6f6bfae0`＝`"Units\ItemData"`＋`itemID`（E-0229）；条目字段
//!   `+0x14=itemID`、`+0x38=Level`、`+0x3c=ItemType`、`+0x4c=powerup`、
//!   `+0x50=sellable`、`+0x54=pawnable`、`+0x70`（冷却组键）、`+0x98=abilList` 串；
//! - 四档 MPQ 覆盖序 `War3Patch > War3xLocal > War3x > war3`（E-0130；E-0229
//!   生效链读取器 [`crate::objdb::EffectChain`]）——`Units\ItemData.slk` 在
//!   `War3Patch.mpq` 胜出（130848B，273 行×35 列）。
//!
//! 增补（2026-12-03 HERO-ITEM-W 消费窗）：[`ItemDb`]——`CItemDB` 的**表序敏感**读侧
//! 快照（E-0309 增补二 事实三 `Item_ChooseRandomItemCore@0x6f639b20` 按 `[0x6fbec244]`
//! 表头／`[0x6fbec260]` 计数遍历全表，故顺序即语义），承载
//! [`crate::world_runtime::hero::tables::DomainTables::item_db`]。
//!
//! 边界：`CItem_InitFromType@0x6f63b4e0` 把行字段转成实例标志位的规则已由 E-0309
//! 增补三 U-I5 闭合，落于 [`crate::world_runtime::item::init`]；本模块只提供行的原始
//! 格读取、列名寻址与 `CItemDB` 条目快照。

use std::collections::BTreeMap;

use crate::slk::{parse_slk, SlkCell, SlkDoc, SlkError};

/// `'permanent'`。
pub const ITEM_CLASS_PERMANENT: u8 = 0;
/// `'charged'`。
pub const ITEM_CLASS_CHARGED: u8 = 1;
/// `'powerup'`。
pub const ITEM_CLASS_POWERUP: u8 = 2;
/// `'artifact'`。
pub const ITEM_CLASS_ARTIFACT: u8 = 3;
/// `'purchasable'`。
pub const ITEM_CLASS_PURCHASABLE: u8 = 4;
/// `'campaign'`。
pub const ITEM_CLASS_CAMPAIGN: u8 = 5;
/// `'miscellanous'`（原版拼写少 `e`，串地址 `0x6fa4a524`）。
pub const ITEM_CLASS_MISCELLANOUS: u8 = 6;
/// `ITEM_TYPE_ANY`（未知串／空指针的返回值；`ChooseRandomItem` 即以 7 调核）。
pub const ITEM_TYPE_ANY: u8 = 7;

/// `CItemClass` 七个类名串（static 摘要 §2：`[0]..[6]` 逐字）。
pub const ITEM_CLASS_STRINGS: [&str; 7] = [
    "permanent",
    "charged",
    "powerup",
    "artifact",
    "purchasable",
    "campaign",
    "miscellanous",
];

/// `CItemClass` 串→枚举（`0x6f63a8e0`）：`SStrCmpI` 逐序比对七串，未命中返 7；
/// `None`＝空指针→7。`SStrCmpI` 的非 ASCII 行为不在契约内（产品＝ASCII 大小写折叠）。
pub fn item_class_from_str(s: Option<&str>) -> u8 {
    let Some(s) = s else {
        return ITEM_TYPE_ANY;
    };
    let eq_ignore_ascii_case = |name: &str| {
        let a = s.as_bytes();
        let b = name.as_bytes();
        a.len() == b.len()
            && a.iter()
                .zip(b)
                .all(|(x, y)| x.to_ascii_lowercase() == y.to_ascii_lowercase())
    };
    ITEM_CLASS_STRINGS
        .iter()
        .position(|n| eq_ignore_ascii_case(n))
        .map(|i| i as u8)
        .unwrap_or(ITEM_TYPE_ANY)
}

/// `Units\ItemData.slk` 行视图（零拷贝；行键＝列 0，列名＝行 0——E-0229
/// 「行=列 0 'S' 格、列=行 0 'S' 格」寻址语义）。
#[derive(Debug)]
pub struct ItemDataSlk<'a> {
    doc: SlkDoc<'a>,
    /// 列号→列名（列序）。
    columns: Vec<&'a str>,
    /// 列名→列号（首列优先；表头空洞列无名）。
    col_of: BTreeMap<&'a str, usize>,
    /// 数据行行键（行 1..=max_row；表头行 0 不计）。
    row_ids: Vec<&'a str>,
}

impl<'a> ItemDataSlk<'a> {
    /// 解析档字节（`slk::parse_slk` 状态机；引擎错误码原样透出）。
    pub fn parse(bytes: &'a [u8]) -> Result<Self, SlkError> {
        let doc = parse_slk(bytes)?;
        let (max_row, max_col) = doc.extent();
        let mut columns = Vec::with_capacity(max_col + 1);
        let mut col_of = BTreeMap::new();
        for c in 0..=max_col {
            let name = doc
                .column_name(c)
                .and_then(|b| std::str::from_utf8(b).ok())
                .unwrap_or("");
            if !name.is_empty() {
                col_of.entry(name).or_insert(c);
            }
            columns.push(name);
        }
        let row_ids = (1..=max_row)
            .filter_map(|r| doc.row_key(r))
            .filter_map(|b| std::str::from_utf8(b).ok())
            .collect();
        Ok(ItemDataSlk {
            doc,
            columns,
            col_of,
            row_ids,
        })
    }

    /// 列数（含列 0 的 `itemID` 键列）。
    pub fn column_count(&self) -> usize {
        self.columns.len()
    }

    /// 列名（列序；表头空洞列＝空串）。
    pub fn column_names(&self) -> &[&'a str] {
        &self.columns
    }

    /// 数据行数（不含表头）。
    pub fn row_count(&self) -> usize {
        self.row_ids.len()
    }

    /// 数据行行键（档序）。
    pub fn row_ids(&self) -> &[&'a str] {
        &self.row_ids
    }

    /// 行键→数据行（首个匹配；未命中 None）。
    pub fn row(&self, id: &str) -> Option<ItemDataRow<'_, 'a>> {
        let r = self.row_ids.iter().position(|k| *k == id)? + 1;
        Some(ItemDataRow { slk: self, row: r })
    }

    fn cell(&self, row: usize, col: &str) -> Option<SlkCell<'a>> {
        let c = *self.col_of.get(col)?;
        self.doc.cell(c, row)
    }
}

/// `ItemData.slk` 单行。
#[derive(Debug, Clone, Copy)]
pub struct ItemDataRow<'d, 'a> {
    slk: &'d ItemDataSlk<'a>,
    row: usize,
}

impl<'d, 'a> ItemDataRow<'d, 'a> {
    /// 行键（`itemID`，列 0）。
    pub fn id(&self) -> &'a str {
        self.slk.row_ids[self.row - 1]
    }

    /// 格原值（列名寻址；未写格／列不存在＝None）。`"-"` 等占位原样透出。
    pub fn cell(&self, col: &str) -> Option<&'a [u8]> {
        self.slk.cell(self.row, col).map(|c| c.value)
    }

    /// 格原值（UTF-8 投影）。
    pub fn cell_str(&self, col: &str) -> Option<&'a str> {
        self.cell(col).and_then(|b| std::str::from_utf8(b).ok())
    }

    /// 整数格读（`SlkCell::as_int`＝`atoi` 前缀语义；带引号串＝0；未写格＝0）。
    pub fn cell_int(&self, col: &str) -> i32 {
        self.slk
            .cell(self.row, col)
            .map(|c| c.as_int())
            .unwrap_or(0)
    }

    /// `class` 列经 [`item_class_from_str`]（`CItemDB+0x3c`＝`ItemType`，未命中返 7）。
    pub fn class(&self) -> Option<u8> {
        Some(item_class_from_str(self.cell_str("class")))
    }

    /// `Level` 列（`CItemDB+0x38`；`atoi` 词法语义）。
    pub fn level(&self) -> Option<i32> {
        self.slk.cell(self.row, "Level").map(|c| c.as_int())
    }
}

/// `CItemDB` 节点字段偏移（E-0309 Q1 字段表＋增补二/三/四 逐条字段点）。
pub mod off {
    /// `+0x14` `itemID`（`ItemData.slk` 行键的 fourCC）。
    pub const ITEM_ID: u32 = 0x14;
    /// `+0x20` `goldcost`（金价；`Player_CanAffordItem@0x6f3dc780` 直读）。
    pub const GOLDCOST: u32 = 0x20;
    /// `+0x24` `lumbercost`（木价）。
    pub const LUMBERCOST: u32 = 0x24;
    /// `+0x28` 默认库存上限（`AddItemToStock` 的 `max∈{0,-1}` 兜底、`0x6f63da90` 读出）。
    pub const STOCK_MAX: u32 = 0x28;
    /// `+0x2c` 补货时长（秒；`0x6f63db10` 读出）。
    pub const STOCK_REGEN: u32 = 0x2c;
    /// `+0x30` 起始延迟（`0x6f63dba0` 读出；`==0.0` 时初值取上限）。
    pub const STOCK_START: u32 = 0x30;
    /// `+0x38` 等级键甲（`0x6f63bf90`；`itemType != 7` 时的等级门）。
    pub const LEVEL_KEY_A: u32 = 0x38;
    /// `+0x3c` `ItemType`（`CItemClass`；`0x6f639c60`，查无返 7）。
    pub const CLASS: u32 = 0x3c;
    /// `+0x40` 等级键乙（`0x6f63c980`；`itemType == 7`(ANY) 时的等级门）。
    pub const LEVEL_KEY_B: u32 = 0x40;
    /// `+0x44` 过滤位甲（`0x6f639420`；`arg2 == 0` 时须非零）。
    pub const FILTER_A: u32 = 0x44;
    /// `+0x48` 过滤位乙（`0x6f639480`；`arg3 == 0` 时须非零）。
    pub const FILTER_B: u32 = 0x48;
    /// `+0x4c` `powerup`（`0x6f63bc80`；`SellGate` 与 `Item_Create` 的 powerup 位源）。
    pub const POWERUP: u32 = 0x4c;
    /// `+0x50` `sellable`。
    pub const SELLABLE: u32 = 0x50;
    /// `+0x54` `pawnable`。
    pub const PAWN: u32 = 0x54;
    /// `+0x70` 冷却组键 fourCC（`FUN_6f639ed0`，E-0309 增补三 U-I7）。
    pub const COOLDOWN_ID: u32 = 0x70;
    /// `+0x98` `abilList` 串。
    pub const ABIL_LIST: u32 = 0x98;
}

/// 档内行键（`itemID` 四字）→ fourCC（`u32::from_be_bytes`；非 4 字节＝None）。
pub fn item_id_from_key(key: &str) -> Option<u32> {
    let b = key.as_bytes();
    (b.len() == 4).then(|| u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
}

/// `CItemDB` 单条目读侧快照（字段偏移见 [`off`]；`class` 缺省 [`ITEM_TYPE_ANY`]）。
#[derive(Debug, Clone, PartialEq)]
pub struct ItemStats {
    /// `+0x14`。
    pub item_id: u32,
    /// `+0x20`。
    pub goldcost: i32,
    /// `+0x24`。
    pub lumbercost: i32,
    /// `+0x28`。
    pub stock_max: f32,
    /// `+0x2c`。
    pub stock_regen: f32,
    /// `+0x30`。
    pub stock_start: f32,
    /// `+0x38`。
    pub level_key_a: i32,
    /// `+0x3c`。
    pub class: u8,
    /// `+0x40`。
    pub level_key_b: i32,
    /// `+0x44`。
    pub filter_a: u8,
    /// `+0x48`。
    pub filter_b: u8,
    /// `+0x4c`。
    pub powerup: bool,
    /// `+0x50`。
    pub sellable: bool,
    /// `+0x54`。
    pub pawnable: bool,
    /// `+0x70`。
    pub cooldown_id: u32,
    /// `+0x98`（原串；`CItem_InitFromType` 经 `0x6f04f160` 转 id 表）。
    pub abil_list: String,
}

impl Default for ItemStats {
    fn default() -> Self {
        ItemStats {
            item_id: 0,
            goldcost: 0,
            lumbercost: 0,
            stock_max: 0.0,
            stock_regen: 0.0,
            stock_start: 0.0,
            level_key_a: 0,
            class: ITEM_TYPE_ANY,
            level_key_b: 0,
            // 缺省「通过」：`ItemData.slk` 的 `pickRandom`/`usable` 列缺省为 1，
            // 列→偏移映射属 U-I16 残余（见 [`ItemStats::from_row`] 注）。
            filter_a: 1,
            filter_b: 1,
            powerup: false,
            sellable: false,
            pawnable: false,
            cooldown_id: 0,
            abil_list: String::new(),
        }
    }
}

impl ItemStats {
    /// 行→条目（`ItemData.slk` 列名寻址；未写格取缺省）。
    ///
    /// 列对应关系：
    /// - **已证**（证据档直给）：`goldcost`／`lumbercost`／`class`(`class` 列)／
    ///   `Level`／`powerup`／`sellable`／`pawnable`／`abilList`／`cooldownID`
    ///   （`+0x70`，E-0309 增补三 U-I7）；
    /// - **按名同序推定**（U-I16 残余：列→偏移未逐列证）：`stockMax`→`+0x28`、
    ///   `stockRegen`→`+0x2c`、`stockStart`→`+0x30`（E-0309 增补四 事实五的列名
    ///   集合与原版档三元组同序邻接）；
    /// - **无列可依**：两等级键暂同取 `Level`（`+0x38`／`+0x40`），过滤位甲／乙暂取
    ///   `pickRandom`／`usable` 列（缺失→1＝通过）。三者均属 U-I16 残余，宿主可
    ///   经字段直接覆写。
    pub fn from_row(row: &ItemDataRow<'_, '_>) -> Option<ItemStats> {
        let item_id = item_id_from_key(row.id())?;
        let int_col = |c: &str| row.cell_int(c);
        let real_col = |c: &str| {
            row.cell_str(c)
                .map(|s| s.trim().parse::<f32>().unwrap_or(0.0))
                .unwrap_or(0.0)
        };
        let flag_col = |c: &str| int_col(c) != 0;
        let level = int_col("Level");
        Some(ItemStats {
            item_id,
            goldcost: int_col("goldcost"),
            lumbercost: int_col("lumbercost"),
            stock_max: real_col("stockMax"),
            stock_regen: real_col("stockRegen"),
            stock_start: real_col("stockStart"),
            level_key_a: level,
            class: item_class_from_str(row.cell_str("class")),
            level_key_b: level,
            filter_a: if row.cell("pickRandom").is_some() {
                flag_col("pickRandom") as u8
            } else {
                1
            },
            filter_b: if row.cell("usable").is_some() {
                flag_col("usable") as u8
            } else {
                1
            },
            powerup: flag_col("powerup"),
            sellable: flag_col("sellable"),
            pawnable: flag_col("pawnable"),
            cooldown_id: item_id_from_key(row.cell_str("cooldownID").unwrap_or("")).unwrap_or(0),
            abil_list: row.cell_str("abilList").unwrap_or("").to_string(),
        })
    }
}

/// `CItemDB` 表序快照（引擎 `[0x6fbec244]` 表头／`[0x6fbec260]` 计数；E-0309 增补二）。
///
/// **表序即语义**：[`Self::iter`] 的产出顺序＝`Item_ChooseRandomItemCore` 的遍历
/// 顺序（候选数组下标由表序决定，随机下标落在其上）；[`Self::get`] 首命中。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ItemDb {
    rows: Vec<ItemStats>,
    index: BTreeMap<u32, usize>,
}

impl ItemDb {
    pub fn new() -> Self {
        Self::default()
    }

    /// 插入条目（同 id 覆写原位保序；新 id 追加表尾）。
    pub fn insert(&mut self, stats: ItemStats) -> Option<ItemStats> {
        match self.index.get(&stats.item_id).copied() {
            Some(i) => Some(std::mem::replace(&mut self.rows[i], stats)),
            None => {
                self.index.insert(stats.item_id, self.rows.len());
                self.rows.push(stats);
                None
            }
        }
    }

    /// 按 id 取（首命中）。
    pub fn get(&self, item_id: u32) -> Option<&ItemStats> {
        self.index.get(&item_id).map(|i| &self.rows[*i])
    }

    pub fn contains(&self, item_id: u32) -> bool {
        self.index.contains_key(&item_id)
    }

    /// 表序遍历（`Item_ChooseRandomItemCore` 的遍历面）。
    pub fn iter(&self) -> impl Iterator<Item = &ItemStats> + '_ {
        self.rows.iter()
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// 移除并返回（后续条目左移，表序保持）。
    pub fn remove(&mut self, item_id: u32) -> Option<ItemStats> {
        let i = self.index.remove(&item_id)?;
        let out = self.rows.remove(i);
        for v in self.index.values_mut() {
            if *v > i {
                *v -= 1;
            }
        }
        Some(out)
    }

    /// `ItemData.slk` 全行装载（行序＝表序；行键非四字者跳过）。
    pub fn from_slk(doc: &ItemDataSlk<'_>) -> Self {
        let mut db = ItemDb::new();
        for id in doc.row_ids() {
            if let Some(row) = doc.row(id) {
                if let Some(stats) = ItemStats::from_row(&row) {
                    db.insert(stats);
                }
            }
        }
        db
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn class_strings_case_insensitive_and_unknown() {
        for (i, name) in ITEM_CLASS_STRINGS.iter().enumerate() {
            assert_eq!(item_class_from_str(Some(name)), i as u8, "{name}");
            // 大小写不敏感（探针 'PowerUp'/'Miscellanous' 首字母大写形）。
            let cap = format!("{}{}", name[..1].to_ascii_uppercase(), &name[1..]);
            assert_eq!(item_class_from_str(Some(&cap)), i as u8, "{cap}");
        }
        assert_eq!(item_class_from_str(Some("PERMANENT")), 0);
        assert_eq!(item_class_from_str(Some("UnknownClass")), ITEM_TYPE_ANY);
        assert_eq!(item_class_from_str(Some("")), ITEM_TYPE_ANY);
        assert_eq!(
            item_class_from_str(Some("miscellaneous")),
            ITEM_TYPE_ANY,
            "正确拼写不命中原版少 e 串"
        );
        assert_eq!(item_class_from_str(None), ITEM_TYPE_ANY);
    }

    /// 最小 SLK 文本（两行两列；每格一行 `C;X;Y;K`——引擎按首字母分发，
    /// `X2;K…` 续行形被静默越过，原版 SLK 无续行语义）走通行视图寻址。
    #[test]
    fn row_view_addresses_by_header_and_key() {
        const SLK: &[u8] = b"ID;PWXL;N;E\r\nB;X2;Y2;D0\r\nC;X1;Y1;K\"itemID\"\r\nC;X2;Y1;K\"class\"\r\nC;X1;Y2;K\"ckng\"\r\nC;X2;Y2;K\"Artifact\"\r\nC;X1;Y3;K\"phea\"\r\nC;X2;Y3;K\"Purchasable\"\r\nE\r\n";
        let doc = ItemDataSlk::parse(SLK).expect("parse");
        assert_eq!((doc.row_count(), doc.column_count()), (2, 2));
        assert_eq!(doc.column_names(), &["itemID", "class"]);
        assert_eq!(doc.row_ids(), &["ckng", "phea"]);
        assert_eq!(doc.row("ckng").unwrap().class(), Some(ITEM_CLASS_ARTIFACT));
        assert_eq!(
            doc.row("phea").unwrap().cell_str("class"),
            Some("Purchasable")
        );
        assert!(
            doc.row("phea").unwrap().cell("Level").is_none(),
            "未写格=None"
        );
        assert!(doc.row("zzzz").is_none());
    }

    #[test]
    fn item_db_keeps_table_order_and_first_hit() {
        let mk = |id: &[u8; 4], cls: u8, level: i32| ItemStats {
            item_id: u32::from_be_bytes(*id),
            class: cls,
            level_key_a: level,
            level_key_b: level,
            ..ItemStats::default()
        };
        let mut db = ItemDb::new();
        db.insert(mk(b"phea", ITEM_CLASS_PURCHASABLE, 2));
        db.insert(mk(b"ckng", ITEM_CLASS_ARTIFACT, 5));
        db.insert(mk(b"ratc", ITEM_CLASS_CHARGED, 2));
        assert_eq!(
            db.iter().map(|s| s.item_id).collect::<Vec<_>>(),
            vec![
                u32::from_be_bytes(*b"phea"),
                u32::from_be_bytes(*b"ckng"),
                u32::from_be_bytes(*b"ratc")
            ],
            "表序＝插入序（过滤核按表序遍历）"
        );
        // 同 id 覆写原位保序。
        db.insert(mk(b"ckng", ITEM_CLASS_ARTIFACT, 7));
        assert_eq!(db.iter().nth(1).unwrap().level_key_a, 7);
        assert_eq!(db.len(), 3);
        // 移除后左移，表序仍连续。
        assert!(db.remove(u32::from_be_bytes(*b"phea")).is_some());
        assert_eq!(
            db.iter().map(|s| s.item_id).collect::<Vec<_>>(),
            vec![u32::from_be_bytes(*b"ckng"), u32::from_be_bytes(*b"ratc")]
        );
        assert_eq!(
            db.get(u32::from_be_bytes(*b"ratc")).unwrap().class,
            ITEM_CLASS_CHARGED
        );
        assert!(db.get(u32::from_be_bytes(*b"phea")).is_none());
        assert!(db.remove(0xdead_beef).is_none());
    }

    #[test]
    fn item_stats_from_row_maps_proven_columns() {
        // 数值格在 SLK 里是**裸数字**（`K2`），带引号者（`K"2"`）按 `atoi` 语义读 0。
        const SLK: &[u8] = b"ID;PWXL;N;E\r\nB;X10;Y2;D0\r\n\
C;X1;Y1;K\"itemID\"\r\nC;X2;Y1;K\"class\"\r\nC;X3;Y1;K\"Level\"\r\n\
C;X4;Y1;K\"goldcost\"\r\nC;X5;Y1;K\"lumbercost\"\r\nC;X6;Y1;K\"stockMax\"\r\n\
C;X7;Y1;K\"stockRegen\"\r\nC;X8;Y1;K\"cooldownID\"\r\nC;X9;Y1;K\"powerup\"\r\n\
C;X10;Y1;K\"abilList\"\r\n\
C;X1;Y2;K\"phea\"\r\nC;X2;Y2;K\"Purchasable\"\r\nC;X3;Y2;K2\r\nC;X4;Y2;K250\r\n\
C;X5;Y2;K40\r\nC;X6;Y2;K3\r\nC;X7;Y2;K5\r\nC;X8;Y2;K\"Adef\"\r\n\
C;X9;Y2;K1\r\nC;X10;Y2;K\"AItx,AIem\"\r\nE\r\n";
        let doc = ItemDataSlk::parse(SLK).expect("parse");
        let stats = ItemStats::from_row(&doc.row("phea").unwrap()).expect("4 字行键");
        assert_eq!(stats.item_id, u32::from_be_bytes(*b"phea"));
        assert_eq!(stats.class, ITEM_CLASS_PURCHASABLE);
        assert_eq!((stats.level_key_a, stats.level_key_b), (2, 2));
        assert_eq!((stats.goldcost, stats.lumbercost), (250, 40));
        assert_eq!((stats.stock_max, stats.stock_regen), (3.0, 5.0));
        assert_eq!(stats.cooldown_id, u32::from_be_bytes(*b"Adef"));
        assert!(stats.powerup);
        assert_eq!(stats.abil_list, "AItx,AIem");
        // 缺列过滤位取「通过」缺省。
        assert_eq!((stats.filter_a, stats.filter_b), (1, 1));

        let db = ItemDb::from_slk(&doc);
        assert_eq!(db.len(), 1);
        assert!(db.contains(u32::from_be_bytes(*b"phea")));
    }
}
