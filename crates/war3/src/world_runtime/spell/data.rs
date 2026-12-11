//! S1 数据层：`CAbilityDefData` stride-0x68 逐级参数表与四档覆盖序 SLK 行视图
//! （E-0310 Q1；2026-12-02 S2-W 写码窗，纯消费零新取证）。
//!
//! 证据（`docs/evidence/e0310.md` Q1 + `evidence/summaries/e0310-spell-static.txt` §3）：
//! - `CAbilityDefData` 头 `+0x2c` 有效、`+0x30` code fourCC、`+0x3c` levels、
//!   `+0x50` 等级数组长度、`+0x54` 等级数组指针（步长 `0x68=104B`）；
//! - 逐级 getter 读 `level_rec+0x00 targs/+0x04 Cast/+0x08 Dur/+0x0c HeroDur/
//!   +0x10 Cost/+0x14 Cool/+0x18 Area/+0x1c Rng/+0x20..0x40 DataA..I/
//!   +0x44 UnitID/+0x4c BuffID/+0x5c EfctID`；
//! - `GetMaxLevel@0x6f3f86c0`：无效/空 def → 1；越界等级读 → 0/0.0f
//!   （真字节 `evidence/summaries/e0310-spell-emu.txt` §1 16/16 对拍）。
//!
//! 覆盖序：`War3Patch > War3xLocal > War3x > war3`（E-0130/E-0229）——复用
//! [`crate::objdb::EffectChain`]；生效档 `Units\AbilityData.slk`（799 行×95 列）、
//! `Units\AbilityMetaData.slk`（748 行）。行键＝列 0 alias（**非** `code` 列——
//! E-0309 消费注记一同型教训：`code` 是能力类 fourCC，如 'AIab'）。

use std::collections::BTreeMap;

use crate::slk::{parse_slk, SlkCell, SlkDoc, SlkError};

/// `CAbilityDefData` 等级记录步长 `0x68`（104 字节）。
pub const DEF_LEVEL_STRIDE: usize = 0x68;
/// 无效/空 def 的 `GetMaxLevel` 返回（`null_def maxLevel=1` 真字节锚）。
pub const DEF_NULL_MAX_LEVEL: i32 = 1;

/// 逐级参数记录（stride-0x68 的 Rust 承载；字段顺序＝引擎偏移顺序）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LevelRecord {
    /// level_rec+0x00 targs 位掩码。
    pub targs: u32,
    /// +0x04 Cast（施法前导延迟）。
    pub cast: f32,
    /// +0x08 Dur（持续）。
    pub dur: f32,
    /// +0x0c HeroDur（英雄持续）。
    pub hero_dur: f32,
    /// +0x10 Cost（法力消耗）。
    pub cost: i32,
    /// +0x14 Cool（冷却）。
    pub cool: f32,
    /// +0x18 Area（作用范围）。
    pub area: f32,
    /// +0x1c Rng（施法距离）。
    pub rng: f32,
    /// +0x20..0x40 DataA..DataI（9 项）。
    pub data: [f32; 9],
    /// +0x44 UnitID（召唤单位 fourCC）。
    pub unit_id: u32,
    /// +0x4c BuffID[0]、+0x50 BuffID[1]。
    pub buff_ids: [u32; 2],
    /// +0x5c EfctID[0]、+0x60 EfctID[1]。
    pub efct_ids: [u32; 2],
}

/// `CAbilityDefData`：头字段＋等级数组（越界读返 0/0.0f）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AbilityDefData {
    /// +0x2c 有效标志。
    pub valid: bool,
    /// +0x30 code fourCC（能力类，如 'AHbz'/'AIab'）。
    pub code: u32,
    /// 行键 alias fourCC（实例别名，如 'AHbz'）。
    pub alias: u32,
    /// +0x3c 最大等级（无效/空 → [`DEF_NULL_MAX_LEVEL`]）。
    pub levels: i32,
    /// 逐级记录（长度＝+0x50）。
    pub records: Vec<LevelRecord>,
}

impl AbilityDefData {
    /// `GetMaxLevel@0x6f3f86c0`：无效 flag 或空数组 → 1。
    pub fn max_level(&self) -> i32 {
        if !self.valid && self.records.is_empty() {
            return DEF_NULL_MAX_LEVEL;
        }
        if self.levels <= 0 {
            return DEF_NULL_MAX_LEVEL;
        }
        self.levels
    }

    /// 0-based 等级记录（越界 None）。
    fn rec(&self, level: i32) -> Option<&LevelRecord> {
        if level < 0 {
            return None;
        }
        self.records.get(level as usize)
    }

    /// `targs getter@0x6f3fa750`（越界 0）。
    pub fn targs(&self, level: i32) -> u32 {
        self.rec(level).map(|r| r.targs).unwrap_or(0)
    }
    /// `Cost getter@0x6f3f7380`（越界 0）。
    pub fn cost(&self, level: i32) -> i32 {
        self.rec(level).map(|r| r.cost).unwrap_or(0)
    }
    /// `Cool getter@0x6f3f6fd0`（越界 0.0f）。
    pub fn cool(&self, level: i32) -> f32 {
        self.rec(level).map(|r| r.cool).unwrap_or(0.0)
    }
    /// `Rng getter@0x6f3fa330`（越界 0.0f）。
    pub fn rng(&self, level: i32) -> f32 {
        self.rec(level).map(|r| r.rng).unwrap_or(0.0)
    }
    /// `Cast getter@0x6f3f6dd0`（越界 0.0f）。
    pub fn cast(&self, level: i32) -> f32 {
        self.rec(level).map(|r| r.cast).unwrap_or(0.0)
    }
    /// `Dur getter@0x6f3f78b0`（越界 0.0f）。
    pub fn dur(&self, level: i32) -> f32 {
        self.rec(level).map(|r| r.dur).unwrap_or(0.0)
    }
    /// `HeroDur getter@0x6f3f7e30`（越界 0.0f）。
    pub fn hero_dur(&self, level: i32) -> f32 {
        self.rec(level).map(|r| r.hero_dur).unwrap_or(0.0)
    }
    /// `Area getter@0x6f3f6920`（越界 0.0f）。
    pub fn area(&self, level: i32) -> f32 {
        self.rec(level).map(|r| r.area).unwrap_or(0.0)
    }
    /// `DataA..DataI getter@0x6f3f7410..0x6f3f7710`（越界 0.0f）。
    pub fn data(&self, level: i32, index: usize) -> f32 {
        self.rec(level)
            .and_then(|r| r.data.get(index))
            .copied()
            .unwrap_or(0.0)
    }
    /// `UnitID getter@0x6f3fad70`（越界 0）。
    pub fn unit_id(&self, level: i32) -> u32 {
        self.rec(level).map(|r| r.unit_id).unwrap_or(0)
    }
    /// `BuffID getter@0x6f3f6c10`（越界 0）。
    pub fn buff_id(&self, level: i32, index: usize) -> u32 {
        self.rec(level)
            .and_then(|r| r.buff_ids.get(index))
            .copied()
            .unwrap_or(0)
    }
    /// `EfctID getter@0x6f3f79d0`（越界 0）。
    pub fn efct_id(&self, level: i32, index: usize) -> u32 {
        self.rec(level)
            .and_then(|r| r.efct_ids.get(index))
            .copied()
            .unwrap_or(0)
    }
}

/// fourCC 串→u32（大端四字符，`'AHbz'`＝`0x4148627a`）。
pub fn fourcc(s: &str) -> u32 {
    let b = s.as_bytes();
    if b.len() != 4 {
        return 0;
    }
    u32::from_be_bytes([b[0], b[1], b[2], b[3]])
}

/// `Units\AbilityData.slk` 行视图（零拷贝；行键＝列 0 alias，列名＝行 0）。
#[derive(Debug)]
pub struct AbilityDataSlk<'a> {
    doc: SlkDoc<'a>,
    columns: Vec<&'a str>,
    col_of: BTreeMap<&'a str, usize>,
    row_ids: Vec<&'a str>,
}

impl<'a> AbilityDataSlk<'a> {
    /// 解析档字节（引擎错误码原样透出）。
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
        Ok(AbilityDataSlk {
            doc,
            columns,
            col_of,
            row_ids,
        })
    }

    pub fn row_count(&self) -> usize {
        self.row_ids.len()
    }
    pub fn column_count(&self) -> usize {
        self.columns.len()
    }
    pub fn column_names(&self) -> &[&'a str] {
        &self.columns
    }
    pub fn row_ids(&self) -> &[&'a str] {
        &self.row_ids
    }

    /// 行键→行视图（首匹配）。
    pub fn row(&self, alias: &str) -> Option<AbilityRow<'_, 'a>> {
        let r = self.row_ids.iter().position(|k| *k == alias)? + 1;
        Some(AbilityRow { slk: self, row: r })
    }

    fn cell(&self, row: usize, col: &str) -> Option<SlkCell<'a>> {
        let c = *self.col_of.get(col)?;
        self.doc.cell(c, row)
    }

    /// 把全部行装成 `alias fourCC → AbilityDefData`（供 `install_ability_data`）。
    pub fn build_defs(&self) -> BTreeMap<u32, AbilityDefData> {
        let mut out = BTreeMap::new();
        for alias in &self.row_ids {
            let row = match self.row(alias) {
                Some(r) => r,
                None => continue,
            };
            let levels = row.cell_int("levels").unwrap_or(0);
            let code = row.cell_str("code").unwrap_or("");
            let mut def = AbilityDefData {
                valid: levels > 0,
                code: fourcc(code),
                alias: fourcc(alias),
                levels,
                records: Vec::with_capacity(levels.max(0) as usize),
            };
            for lv in 1..=levels.max(0) {
                let mut rec = LevelRecord::default();
                rec.targs = row.cell_int_ix("targs", lv).unwrap_or(0) as u32;
                rec.cast = row.cell_float_ix("Cast", lv).unwrap_or(0.0);
                rec.dur = row.cell_float_ix("Dur", lv).unwrap_or(0.0);
                rec.hero_dur = row.cell_float_ix("HeroDur", lv).unwrap_or(0.0);
                rec.cost = row.cell_int_ix("Cost", lv).unwrap_or(0);
                rec.cool = row.cell_float_ix("Cool", lv).unwrap_or(0.0);
                rec.area = row.cell_float_ix("Area", lv).unwrap_or(0.0);
                rec.rng = row.cell_float_ix("Rng", lv).unwrap_or(0.0);
                for (i, k) in ["A", "B", "C", "D", "E", "F", "G", "H", "I"]
                    .iter()
                    .enumerate()
                {
                    rec.data[i] = row.cell_float_ix(&format!("Data{k}"), lv).unwrap_or(0.0);
                }
                rec.unit_id = fourcc(row.cell_str_ix("UnitID", lv).unwrap_or(""));
                def.records.push(rec);
            }
            out.insert(def.alias, def);
        }
        out
    }
}

/// `AbilityData.slk` 单行。
#[derive(Debug, Clone, Copy)]
pub struct AbilityRow<'d, 'a> {
    slk: &'d AbilityDataSlk<'a>,
    row: usize,
}

impl<'d, 'a> AbilityRow<'d, 'a> {
    pub fn id(&self) -> &'a str {
        self.slk.row_ids[self.row - 1]
    }
    fn cell(&self, col: &str) -> Option<SlkCell<'a>> {
        self.slk.cell(self.row, col)
    }
    pub fn cell_str(&self, col: &str) -> Option<&'a str> {
        self.cell(col)
            .and_then(|c| std::str::from_utf8(c.value).ok())
    }
    pub fn cell_int(&self, col: &str) -> Option<i32> {
        self.cell(col).map(|c| c.as_int())
    }
    fn ix_name(base: &str, lv: i32) -> String {
        format!("{base}{lv}")
    }
    pub fn cell_str_ix(&self, base: &str, lv: i32) -> Option<&'a str> {
        self.cell_str(&Self::ix_name(base, lv))
    }
    pub fn cell_int_ix(&self, base: &str, lv: i32) -> Option<i32> {
        self.cell_int(&Self::ix_name(base, lv))
    }
    pub fn cell_float_ix(&self, base: &str, lv: i32) -> Option<f32> {
        let c = self.cell(&Self::ix_name(base, lv))?;
        let v = std::str::from_utf8(c.value).ok()?;
        v.parse::<f32>().ok().or_else(|| Some(c.as_int() as f32))
    }
}

/// `Units\AbilityMetaData.slk` 行视图（748 行；仅列名/行键寻址，字段映射未证面保留原格）。
#[derive(Debug)]
pub struct AbilityMetaDataSlk<'a> {
    /// 字段映射未证面保留原格（列名/行键寻址外的取值归未来消费）。
    #[allow(dead_code)]
    doc: SlkDoc<'a>,
    columns: Vec<&'a str>,
    row_ids: Vec<&'a str>,
}

impl<'a> AbilityMetaDataSlk<'a> {
    pub fn parse(bytes: &'a [u8]) -> Result<Self, SlkError> {
        let doc = parse_slk(bytes)?;
        let (max_row, max_col) = doc.extent();
        let columns = (0..=max_col)
            .map(|c| {
                doc.column_name(c)
                    .and_then(|b| std::str::from_utf8(b).ok())
                    .unwrap_or("")
            })
            .collect();
        let row_ids = (1..=max_row)
            .filter_map(|r| doc.row_key(r))
            .filter_map(|b| std::str::from_utf8(b).ok())
            .collect();
        Ok(AbilityMetaDataSlk {
            doc,
            columns,
            row_ids,
        })
    }
    pub fn row_count(&self) -> usize {
        self.row_ids.len()
    }
    pub fn column_count(&self) -> usize {
        self.columns.len()
    }
    pub fn column_names(&self) -> &[&'a str] {
        &self.columns
    }
    pub fn row_ids(&self) -> &[&'a str] {
        &self.row_ids
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn level_record_stride_and_oob() {
        assert_eq!(DEF_LEVEL_STRIDE, 0x68);
        let def = AbilityDefData {
            valid: true,
            levels: 3,
            records: vec![
                LevelRecord {
                    targs: 0x11,
                    cost: 75,
                    cool: 10.0,
                    rng: 600.0,
                    ..Default::default()
                },
                LevelRecord {
                    targs: 0x33,
                    cost: 90,
                    cool: 8.5,
                    rng: 700.0,
                    ..Default::default()
                },
                LevelRecord {
                    targs: 0x77,
                    cost: 110,
                    cool: 7.0,
                    rng: 800.0,
                    ..Default::default()
                },
            ],
            ..Default::default()
        };
        assert_eq!(def.max_level(), 3);
        assert_eq!(
            (def.targs(0), def.cost(0), def.cool(0), def.rng(0)),
            (0x11, 75, 10.0, 600.0)
        );
        assert_eq!(
            (def.targs(2), def.cost(2), def.cool(2), def.rng(2)),
            (0x77, 110, 7.0, 800.0)
        );
        assert_eq!(
            (def.targs(3), def.cost(3), def.cool(3), def.rng(3)),
            (0, 0, 0.0, 0.0)
        );
        assert_eq!((def.targs(-1), def.cost(-1)), (0, 0));
        assert_eq!(AbilityDefData::default().max_level(), DEF_NULL_MAX_LEVEL);
    }

    #[test]
    fn fourcc_encoding() {
        assert_eq!(fourcc("AHbz"), 0x4148_627a);
        assert_eq!(fourcc("abil"), 0x6162_696c);
        assert_eq!(fourcc("x"), 0);
    }
}
