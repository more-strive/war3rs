//! SLK（Microsoft Symbolic Link Interchange）—— Blizzard 的底表格式
//!
//! 游戏数据（AbilityData/UnitBalance/Doodads…）与字段元数据
//! （AbilityMetaData/UnitMetaData…）都是 SLK。样例（War3Patch.mpq 实测）：
//!
//! ```text
//! ID;PWXL;N;E            ← 头记录（PWXL = Excel 双字节族，仅作识别）
//! B;X26;Y749;D0          ← 维度声明（X/Y 可拆在多条 B 记录里）
//! C;X1;Y1;K"ID"          ← 单元格：列 X、行 Y、值 K
//! C;X2;K"field"          ← ★ 省略的 X/Y 结转上一格（行内省 Y、换列省 X 皆有）
//! C;X1;Y2;K"anam"        ← 第 2 行起是数据；首列是行键
//! C;X13;K1
//! E                      ← 结束标记
//! ```
//!
//! 值形态：`"带 "" 转义的字符串"`、整数/负数/科学计数（`KE2`）、`K"_"`（下划线
//! = 注释/停用，视为缺格）。P/F/NU/O/W 是打印/外观设置，跳过。
//! 每行是一条记录，`;` 分隔字段——除头记录外不以 `ID;` 开头。

use crate::{FormatError, Result};
use std::collections::BTreeMap;
use FormatError::Invalid;

/// 一个单元格：保留原文（确定性输出与诊断），按需取数
#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    /// 带引号字符串（已去引号、`""` 还原为 `"`）
    Str(String),
    /// 数值（整数/实数/科学计数，保留原文）
    Num(String),
}

impl Cell {
    /// 数值解释（None = 本格是字符串）
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Cell::Num(s) => s.parse::<f64>().ok(),
            Cell::Str(_) => None,
        }
    }
    /// 文本解释（数值格返回原文）
    pub fn as_str(&self) -> &str {
        match self {
            Cell::Str(s) => s,
            Cell::Num(s) => s,
        }
    }
}

/// 一张解析完的 SLK 表
///
/// 行列 1-based，与文件里的 X/Y 一致；`_` 注释格不存（= 缺格）。
#[derive(Debug, Clone, Default)]
pub struct Slk {
    /// 声明的列数（B 记录；0 = 未声明）
    pub cols: usize,
    /// 声明的行数（B 记录；0 = 未声明）
    pub rows: usize,
    /// (x, y) → 格；只存显式给出的格
    cells: BTreeMap<(u32, u32), Cell>,
    /// 实际出现过的最大 x/y（B 记录缺失/失真时兜底）
    max_x: u32,
    max_y: u32,
}

impl Slk {
    pub fn parse(data: &[u8]) -> Result<Self> {
        let text =
            std::str::from_utf8(data).map_err(|e| Invalid(format!("SLK 不是 UTF-8/ASCII：{e}")))?;
        let mut slk = Slk::default();
        // 当前格坐标（结转规则）
        let (mut cx, mut cy): (u32, u32) = (1, 1);
        let mut lines = text.lines().map(|l| l.trim_end_matches('\r'));
        let head = lines.next().unwrap_or("");
        if !head.starts_with("ID;PWXL") {
            return Err(Invalid(format!("未知 SLK 头：{head:?}（期望 ID;PWXL…）")));
        }
        for line in lines {
            let line = line.trim_end_matches(';');
            if line.is_empty() {
                continue;
            }
            let mut rec = line.split(';');
            let tag = rec.next().unwrap_or("");
            match tag {
                "B" => {
                    for part in rec {
                        if let Some(v) = part.strip_prefix('X') {
                            slk.cols = v
                                .parse()
                                .map_err(|_| Invalid(format!("B 记录 X 非数：{v}")))?;
                        } else if let Some(v) = part.strip_prefix('Y') {
                            slk.rows = v
                                .parse()
                                .map_err(|_| Invalid(format!("B 记录 Y 非数：{v}")))?;
                        }
                        // D0 等
                    }
                }
                "C" => {
                    let mut value: Option<Cell> = None;
                    for part in rec {
                        if let Some(v) = part.strip_prefix('X') {
                            cx = parse_coord(v)?;
                        } else if let Some(v) = part.strip_prefix('Y') {
                            cy = parse_coord(v)?;
                        } else if let Some(v) = part.strip_prefix('K') {
                            value = Some(parse_value(v));
                        }
                    }
                    if let Some(Cell::Str(s)) = &value {
                        if s == "_" {
                            continue; // 注释格（K"_"）不落表
                        }
                    }
                    if let Some(v) = value {
                        slk.max_x = slk.max_x.max(cx);
                        slk.max_y = slk.max_y.max(cy);
                        slk.cells.insert((cx, cy), v);
                    }
                }
                "E" => break,
                // P/F/NU/O/W：外观设置；其余未知记录跳过（前向兼容）
                _ => {}
            }
        }
        Ok(slk)
    }

    pub fn cell(&self, x: u32, y: u32) -> Option<&Cell> {
        self.cells.get(&(x, y))
    }

    pub fn cell_count(&self) -> usize {
        self.cells.len()
    }

    /// 实际出现过的数据范围（B 声明仅作参考，以此为准）
    pub fn extent(&self) -> (u32, u32) {
        (self.max_x, self.max_y)
    }

    /// 第 1 行（表头）：列号 → 列名（缺格跳过；数值列名按原文收）
    pub fn header(&self) -> Vec<(u32, String)> {
        (1..=self.max_x)
            .filter_map(|x| self.cell(x, 1).map(|c| (x, c.as_str().to_string())))
            .collect()
    }

    /// 转成「行键 → 列名 → 格」的字典（行键 = 首列的值；首列空的行跳过）。
    /// 行键或列名重名时以最后一次出现为准（Blizzard 表无重复，防御性约定）。
    pub fn by_key(&self) -> BTreeMap<String, BTreeMap<String, Cell>> {
        let col_names: BTreeMap<u32, String> = self.header().into_iter().collect();
        let mut out: BTreeMap<String, BTreeMap<String, Cell>> = BTreeMap::new();
        for y in 2..=self.max_y {
            let Some(key_cell) = self.cell(1, y) else {
                continue;
            };
            let key = key_cell.as_str();
            if key.is_empty() || key == "_" {
                continue;
            }
            let row = out.entry(key.to_string()).or_default();
            for (&(x, cy), cell) in &self.cells {
                if cy == y && x >= 2 {
                    if let Some(name) = col_names.get(&x) {
                        row.insert(name.clone(), cell.clone());
                    }
                }
            }
        }
        out
    }

    /// 同 [`by_key`]，但应用 WC3 数据文件的 **same-as-above 行继承**：
    /// 行内缺席的格承接文件序上一数据行的值（链式——上行也是继承来的），
    /// 自有格覆盖。跳过的行（首列空/`_`）不清链也不承接。
    ///
    /// 依据（2026-11-06，DotA 6.83d 导入改版 UnitBalance 实证）：稀疏行
    /// 只写差量——h03M 行无 goldcost、承接上行 h03L 的 1800；以此解出的
    /// 全货架 dummy 价格与图脚本的 Recipe_Definitions 价格表 **101/105
    /// 双源吻合**（4 失配为「配方总价 vs 组件价」语义差，非继承误伤）。
    /// 原版底表通常全格稠密，继承退化为 no-op——`by_key` 消费面不受
    /// 影响，需要该语义的调用方（w3objdata keyed）显式选本方法。
    pub fn by_key_inherited(&self) -> BTreeMap<String, BTreeMap<String, Cell>> {
        let col_names: BTreeMap<u32, String> = self.header().into_iter().collect();
        let mut out: BTreeMap<String, BTreeMap<String, Cell>> = BTreeMap::new();
        let mut prev: BTreeMap<String, Cell> = BTreeMap::new();
        for y in 2..=self.max_y {
            let Some(key_cell) = self.cell(1, y) else {
                continue;
            };
            let key = key_cell.as_str();
            if key.is_empty() || key == "_" {
                continue;
            }
            let mut row = prev.clone();
            for (&(x, cy), cell) in &self.cells {
                if cy == y && x >= 2 {
                    if let Some(name) = col_names.get(&x) {
                        row.insert(name.clone(), cell.clone());
                    }
                }
            }
            prev = row.clone();
            out.insert(key.to_string(), row);
        }
        out
    }
}

fn parse_coord(v: &str) -> Result<u32> {
    v.parse::<u32>()
        .map_err(|_| Invalid(format!("坐标非数：{v}")))
}

fn parse_value(v: &str) -> Cell {
    if let Some(q) = v.strip_prefix('"') {
        // 收尾引号可有可无（截断容忍），"" → "
        let inner = q.strip_suffix('"').unwrap_or(q);
        return Cell::Str(inner.replace("\"\"", "\""));
    }
    // SLK 规范里 E 前缀是科学计数格式标记（真表实测未出现，容忍处理）
    let v = v.strip_prefix('E').filter(|r| !r.is_empty()).unwrap_or(v);
    Cell::Num(v.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "ID;PWXL;N;E\r\nB;X4;Y3;D0\r\nC;X1;Y1;K\"alias\"\r\nC;X2;K\"Cool1\"\r\nC;X3;K\"Cool2\"\r\nC;X4;K\"area\"\r\nC;X1;Y2;K\"AHbz\"\r\nC;X2;K6\r\nC;X3;K6\r\nC;X1;Y3;K\"Aclf\"\r\nC;X2;K\"_\"\r\nC;X3;KE2\r\nE\r\n";

    #[test]
    fn parses_dims_header_and_cells() {
        let s = Slk::parse(SAMPLE.as_bytes()).unwrap();
        assert_eq!((s.cols, s.rows), (4, 3));
        assert_eq!(
            s.cell_count(),
            9,
            "表头 4 + Y2 3 + Y3 2（K\"_\" 注释格不计）"
        );
        let header = s.header();
        assert_eq!(header[0], (1, "alias".to_string()));
        assert_eq!(header.len(), 4);
        assert_eq!(s.cell(2, 2).unwrap().as_f64(), Some(6.0));
        assert_eq!(
            s.cell(3, 3).unwrap().as_f64(),
            Some(2.0),
            "KE2：E 前缀是格式标记"
        );
        assert_eq!(s.cell(2, 3), None, "注释格视为缺格");
        assert_eq!(s.extent(), (4, 3));
    }

    #[test]
    fn by_key_rows() {
        let s = Slk::parse(SAMPLE.as_bytes()).unwrap();
        let m = s.by_key();
        assert_eq!(m.len(), 2);
        let hbz = &m["AHbz"];
        assert_eq!(hbz["Cool1"].as_f64(), Some(6.0));
        assert!(!hbz.contains_key("area"), "未给出的格不应出现");
    }

    /// same-as-above 行继承（DotA 6.83d 导入改版表实证语义）：链式承接
    /// /自有覆盖/跳行不清链三面。样本行序 h03L（全值）→ 空注释行 →
    /// h03M（只写差量）→ h03X（自有 gold 覆盖承接值）
    #[test]
    fn by_key_inherited_rows() {
        let txt = concat!(
            "ID;PWXL;N;E\n",
            "B;X4;Y6\n",
            "C;X1;Y1;K\"unitID\"\n",
            "C;X2;K\"goldcost\"\n",
            "C;X3;K\"HP\"\n",
            "C;X4;K\"spd\"\n",
            "C;Y3;X1;K\"h03L\"\n",
            "C;X2;K1800\n",
            "C;X3;K220\n",
            "C;X4;K190\n",
            "C;Y4;X1;K\"_\"\n",
            "C;Y5;X1;K\"h03M\"\n",
            "C;X3;K1\n",
            "C;Y6;X1;K\"h03X\"\n",
            "C;X2;K775\n"
        );
        let s = Slk::parse(txt.as_bytes()).unwrap();
        let m = s.by_key_inherited();
        assert_eq!(m.len(), 3);
        // h03M：goldcost 承接 h03L（隔了注释行仍承接——跳行不清链）、
        // HP 自有覆盖 220→1、spd 承接 190
        let h03m = &m["h03M"];
        assert_eq!(h03m["goldcost"].as_f64(), Some(1800.0));
        assert_eq!(h03m["HP"].as_f64(), Some(1.0));
        assert_eq!(h03m["spd"].as_f64(), Some(190.0));
        // h03X：自有 goldcost 覆盖承接值（h03L 的 1800 → 775）
        assert_eq!(m["h03X"]["goldcost"].as_f64(), Some(775.0));
        // by_key 原语义不受影响：h03M 无 goldcost 格
        let plain = s.by_key();
        assert!(!plain["h03M"].contains_key("goldcost"));
    }

    #[test]
    fn quoted_string_escapes_and_split_b() {
        // B 记录拆两条 + 字符串内转义 + Y 前置的写法
        let txt = concat!(
            "ID;PWXL;N;E\n",
            "B;Y2\n",
            "B;X2\n",
            "C;Y1;X1;K\"name\"\n",
            "C;Y2;X1;K\"q\"\"x\"\"\"\n",
            "C;X2;K-1.5\n"
        );
        let s = Slk::parse(txt.as_bytes()).unwrap();
        assert_eq!((s.cols, s.rows), (2, 2));
        assert_eq!(s.cell(1, 2).unwrap().as_str(), "q\"x\"");
        assert_eq!(s.cell(2, 2).unwrap().as_f64(), Some(-1.5));
    }

    #[test]
    fn rejects_non_slk() {
        assert!(Slk::parse(b"hello world").is_err());
        assert!(Slk::parse(b"").is_err());
    }
}
