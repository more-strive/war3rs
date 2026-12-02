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
//! 边界：`CItem_InitFromType@0x6f63b4e0` 把行字段转成实例标志位的规则未逐
//! （U-I5）——本模块只提供行的原始格读取与列名寻址，不做行→实例装载。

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

    /// `class` 列经 [`item_class_from_str`]（`CItemDB+0x3c`＝`ItemType`，未命中返 7）。
    pub fn class(&self) -> Option<u8> {
        Some(item_class_from_str(self.cell_str("class")))
    }

    /// `Level` 列（`CItemDB+0x38`；`atoi` 词法语义）。
    pub fn level(&self) -> Option<i32> {
        self.slk.cell(self.row, "Level").map(|c| c.as_int())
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
}
