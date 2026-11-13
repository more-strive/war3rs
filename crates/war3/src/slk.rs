//! SLK 文本格式状态机解析 + .db 二进制读侧（E-0229 面1②③，对象数据班·刀F1）。
//!
//! 证据：`docs/evidence/e0229.md`——FUN_6f17ad10 状态机体级定案（头门
//! `ID;PWXL;N;E`@0x6f9644a0 全库唯一、B/C/F/E 记录分发、行切分器
//! FUN_6f17c740 CR/LF 双兼容、K 值解析 FUN_6f17c610 单元格布局、错误码
//! -1000/-1001/-1002/-1005/-1006、单元格取值 getter 0x6f17bff0 三型
//! {S,I,F}）+ 增补面1（FUN_6f17c020 失败面汇编钉定/K 值错误码补全/
//! .db 翼 'S' 重定基补语）。
//!
//! 产品语义分界（不猜原则）：
//! - 文本侧单元格**类型标签写侧未证**（E-0229 未决2：'S' 写侧已闭，
//!   'I'/'F' 写侧未取）——本面以 `quoted: bool` 记录词法形态（起始
//!   `"` 跳过/终止 `"` 剥离），不伪造引擎类型标签；typed 取值走
//!   词法层解析（`as_int`/`as_float`），与 getter 0x6f17bff0 的
//!   tag 三型分野显式分离。
//! - .db 侧 tag 显式三型随文件携带（8B stride 首 4B），'S' 值=文件基
//!   相对偏移（装载重定基语义：读侧解引用为文件内偏移）。
//! - 行 stride=**0x61（97 列上限）**为引擎硬布局（K 值 `(行*0x61+列)*4`
//! 寻址）；列索引 ≥97 引擎行为未证，本面显式 `ColOverflow` 报错。
//! - B 记录非 X/Y 子键（语料 `;D0` 全族在档）=引擎仅按 X/Y 消费的
//!   旁路子键，跳过（语料事实，引擎侧逐子键扫描语义未证=沿留注记）。

/// 引擎错误码（FUN_6f17ad10 / FUN_6f17c610；i32 负值随体）。
pub mod engine_code {
    /// 空入参（-1000）。
    pub const EMPTY: i32 = -1000;
    /// 头不符（-1001，"ID;PWXL;N;E" 串比对失败）。
    pub const BAD_HEADER: i32 = -1001;
    /// 记录无 ';'（-1002）。
    pub const MISSING_SEMICOLON: i32 = -1002;
    /// K 值列游标未置（-1005）。
    pub const BAD_COL_CURSOR: i32 = -1005;
    /// K 值行游标未置（-1006）。
    pub const BAD_ROW_CURSOR: i32 = -1006;
}

/// SLK 头门串（0x6f9644a0，全库唯一 PWXL 串）。
pub const HEADER_SIGNATURE: &[u8] = b"ID;PWXL;N;E";
/// 单元格矩阵行 stride：0x61=97 列上限（K 值寻址 `(行*0x61+列)*4`）。
pub const ROW_STRIDE: usize = 0x61;

/// SLK 解析错误（引擎码映射 + 产品侧显式错误；未证行为不静默）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlkError {
    /// 空入参（引擎 -1000）。
    Empty,
    /// 头不符（引擎 -1001）。
    BadHeader,
    /// 记录无 ';'（引擎 -1002）。
    MissingSemicolon { line: usize },
    /// K 值出现在列游标置位前（引擎 -1005；游标 i32 负值判）。
    BadColCursor { line: usize },
    /// K 值出现在行游标置位前（引擎 -1006）。
    BadRowCursor { line: usize },
    /// 列索引 ≥97（0x61 stride 域外；引擎越界写行为未证，显式拒绝）。
    ColOverflow { line: usize, col: u32 },
    /// 未知首字母记录（分发面 {'E','N','B','C','F'} 之外；引擎行为未证）。
    UnknownRecord { line: usize, record: u8 },
    /// 同一 C 记录出现第二个 K 子键（引擎覆写语义未证，显式拒绝）。
    DuplicateValueKey { line: usize },
    /// 截断输入：有记录内容但头行不完整（早于头门的行界截断）。
    TruncatedHeader,
}

impl SlkError {
    /// 引擎错误码映射（产品侧错误无引擎码→None）。
    pub fn engine_code(&self) -> Option<i32> {
        match self {
            SlkError::Empty => Some(engine_code::EMPTY),
            SlkError::BadHeader | SlkError::TruncatedHeader => Some(engine_code::BAD_HEADER),
            SlkError::MissingSemicolon { .. } => Some(engine_code::MISSING_SEMICOLON),
            SlkError::BadColCursor { .. } => Some(engine_code::BAD_COL_CURSOR),
            SlkError::BadRowCursor { .. } => Some(engine_code::BAD_ROW_CURSOR),
            SlkError::ColOverflow { .. }
            | SlkError::UnknownRecord { .. }
            | SlkError::DuplicateValueKey { .. } => None,
        }
    }
}

impl core::fmt::Display for SlkError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            SlkError::Empty => write!(f, "空入参（引擎 {}）", engine_code::EMPTY),
            SlkError::BadHeader => write!(f, "头不符（引擎 {}）", engine_code::BAD_HEADER),
            SlkError::TruncatedHeader => write!(f, "头行截断（引擎 {}）", engine_code::BAD_HEADER),
            SlkError::MissingSemicolon { line } => write!(
                f,
                "第 {line} 行记录无 ';'（引擎 {}）",
                engine_code::MISSING_SEMICOLON
            ),
            SlkError::BadColCursor { line } => write!(
                f,
                "第 {line} 行 K 值列游标未置（引擎 {}）",
                engine_code::BAD_COL_CURSOR
            ),
            SlkError::BadRowCursor { line } => write!(
                f,
                "第 {line} 行 K 值行游标未置（引擎 {}）",
                engine_code::BAD_ROW_CURSOR
            ),
            SlkError::ColOverflow { line, col } => {
                write!(
                    f,
                    "第 {line} 行列索引 {col}≥{ROW_STRIDE}（0x61 stride 域外）"
                )
            }
            SlkError::UnknownRecord { line, record } => {
                write!(
                    f,
                    "第 {line} 行未知记录 '{}'（分发面 E/N/B/C/F 外）",
                    *record as char
                )
            }
            SlkError::DuplicateValueKey { line } => {
                write!(f, "第 {line} 行 C 记录重复 K 子键（引擎覆写语义未证）")
            }
        }
    }
}

impl std::error::Error for SlkError {}

/// SLK 单元格（文本侧；词法形态承载，不伪造引擎类型标签——见模块注）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlkCell<'a> {
    /// 值字节（起始/终止 `"` 已剥离；终止引号 NUL 化语义=就地剥，产品侧零拷贝切片）。
    pub value: &'a [u8],
    /// 词法形态：true=带引号串（引擎 'S' 形候选）；false=裸值（数值形候选）。
    /// 引擎 tag 写侧未证（E-0229 未决2），词法形态≠引擎标签。
    pub quoted: bool,
}

impl<'a> SlkCell<'a> {
    /// 整型读（引擎 getter 'I' 支路=+4 直读的产品侧词法等价：裸值按
    /// C `atoi` 前缀解析；非数字前缀=0——atoi 语义）。
    pub fn as_int(&self) -> i32 {
        if self.quoted {
            return 0;
        }
        atoi_prefix(self.value)
    }

    /// 浮点读（引擎 getter 'F' 支路 `cvttss2si`：f32 截断转 i32 的
    /// 产品侧词法等价；解析失败/带引号=0）。
    pub fn as_float_trunc_i32(&self) -> i32 {
        if self.quoted {
            return 0;
        }
        core::str::from_utf8(self.value)
            .ok()
            .and_then(|s| s.trim_start().parse::<f32>().ok())
            .map(|f| f as i32)
            .unwrap_or(0)
    }
}

/// C `atoi` 语义：跳过前导空白、可选符号、十进制前缀；无有效前缀=0。
fn atoi_prefix(b: &[u8]) -> i32 {
    let mut i = 0;
    while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
        i += 1;
    }
    let neg = if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
        let n = b[i] == b'-';
        i += 1;
        n
    } else {
        false
    };
    let mut v: i64 = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        v = (v * 10 + (b[i] - b'0') as i64).min(i32::MAX as i64 + 1);
        i += 1;
    }
    let v = if neg { -v } else { v };
    v.clamp(i32::MIN as i64, i32::MAX as i64) as i32
}

/// SLK 文档（文本翼）。单元格按 `(行*0x61+列)` 引擎寻址语义铺平；
/// 未写格=None。
#[derive(Debug)]
pub struct SlkDoc<'a> {
    /// B 记录声明列数（X 值原样；未声明=None）。
    pub declared_cols: Option<u32>,
    /// B 记录声明行数（Y 值原样；未声明=None）。
    pub declared_rows: Option<u32>,
    /// 行数组（B 记录扩容语义：按 Y 动态增长；每行 0x61 列宽=引擎
    /// `(行*0x61+列)` 寻址的行内 stride）。
    rows: Vec<[Option<SlkCell<'a>>; ROW_STRIDE]>,
    max_row: usize,
    max_col: usize,
    /// 是否经 'E' 记录终止（false=EOF 流界终止；产品侧观测，
    /// 引擎两态行为差异未证）。
    pub e_terminated: bool,
}

impl<'a> SlkDoc<'a> {
    /// 取单元格（零基列/行索引；X1;Y1 ↔ (0,0)——引擎 atoi 零基化；
    /// 列域 [0,0x61)、行域动态无界）。
    pub fn cell(&self, col: usize, row: usize) -> Option<SlkCell<'a>> {
        if col >= ROW_STRIDE {
            return None;
        }
        self.rows.get(row).and_then(|r| r[col])
    }

    /// 列名（行 0 的格值——语料惯例 `C;X<n>;Y1;K"..."` 表头行）。
    pub fn column_name(&self, col: usize) -> Option<&'a [u8]> {
        self.cell(col, 0).map(|c| c.value)
    }

    /// 行键（列 0 的格值——语料惯例条目名列）。
    pub fn row_key(&self, row: usize) -> Option<&'a [u8]> {
        self.cell(0, row).map(|c| c.value)
    }

    /// 已触及的最大行/列索引（零基）。
    pub fn extent(&self) -> (usize, usize) {
        (self.max_row, self.max_col)
    }
}

/// 解析 SLK 文本（状态机：头门→行切分→首字母分发→B/C/F 记录→E 终止）。
///
/// 输入为档字节（引擎读档后原地解析，不做编码假设；值以字节切片透出）。
pub fn parse_slk(input: &[u8]) -> Result<SlkDoc<'_>, SlkError> {
    if input.is_empty() {
        return Err(SlkError::Empty);
    }
    // 头门：首行与 "ID;PWXL;N;E" 串比对（Ordinal_508==0 门）。
    let first_end = input
        .iter()
        .position(|&b| b == b'\r' || b == b'\n')
        .unwrap_or(input.len());
    let first = &input[..first_end];
    if first.len() > HEADER_SIGNATURE.len() {
        return Err(SlkError::BadHeader);
    }
    if first != HEADER_SIGNATURE {
        // 行界截断（无换行且短于签名）与内容不符同归头门失败；行内区分
        // 仅产品侧诊断用。
        if first_end == input.len() && first.len() < HEADER_SIGNATURE.len() {
            return Err(SlkError::TruncatedHeader);
        }
        return Err(SlkError::BadHeader);
    }

    let mut rows: Vec<[Option<SlkCell>; ROW_STRIDE]> = Vec::new();
    let mut col_cursor: i32 = -1;
    let mut row_cursor: i32 = -1;
    let mut declared_cols: Option<u32> = None;
    let mut declared_rows: Option<u32> = None;
    let mut max_row = 0usize;
    let mut max_col = 0usize;

    // 行切分器语义：\r/\n 皆为界；\r\n 双前移；连续分隔产生的空段=无记录。
    // 头行终止符先越过（头门行本身不计入记录行号；\r\n 单界双前移）。
    let mut body_start = first_end;
    let mut seps0 = 0;
    while body_start < input.len() && (input[body_start] == b'\r' || input[body_start] == b'\n') {
        body_start += 1;
        seps0 += 1;
        if seps0 == 2 {
            break;
        }
    }
    let body = &input[body_start..];
    let mut line_no = 1usize;
    let mut pos = 0usize;
    while pos < body.len() {
        // 取一段记录。
        let seg_start = pos;
        let seg_end = body[pos..]
            .iter()
            .position(|&b| b == b'\r' || b == b'\n')
            .map(|off| pos + off)
            .unwrap_or(body.len());
        let line = &body[seg_start..seg_end];
        // 双前移：\r\n 连续两分隔只算一界。
        pos = seg_end;
        let mut seps = 0;
        while pos < body.len() && (body[pos] == b'\r' || body[pos] == b'\n') {
            pos += 1;
            seps += 1;
            if seps == 2 {
                break;
            }
        }
        line_no += 1;
        if line.is_empty() {
            continue;
        }
        // 首字母分发先于分号检查：'E' 终止/'N' 跳过不要求 ';'（语料终止
        // 记录=裸 `E`；-1002 门作用面=需令牌化的 B/C/F 记录——e0229 ②
        // 行循分发序 + 引擎码位注读法）。
        match line[0] {
            b'E' => {
                return Ok(finish_doc(
                    rows,
                    declared_cols,
                    declared_rows,
                    max_row,
                    max_col,
                    true,
                ))
            }
            b'N' => {}
            b'B' | b'C' | b'F' if !line.contains(&b';') => {
                return Err(SlkError::MissingSemicolon { line: line_no })
            }
            b'B' => {
                // X/Y 子键消费；非 X/Y 子键（语料 ";D0"）旁路跳过。
                for part in line.split(|&b| b == b';').skip(1) {
                    if let Some(n) = strip_atoi(part, b'X') {
                        col_cursor = n - 1;
                        declared_cols = Some(n.max(0) as u32);
                    } else if let Some(n) = strip_atoi(part, b'Y') {
                        row_cursor = n - 1;
                        declared_rows = Some(n.max(0) as u32);
                    }
                }
            }
            b'C' => {
                let mut had_k = false;
                for part in line.split(|&b| b == b';').skip(1) {
                    if let Some(n) = strip_atoi(part, b'X') {
                        col_cursor = n - 1;
                    } else if let Some(n) = strip_atoi(part, b'Y') {
                        row_cursor = n - 1;
                    } else if part.first() == Some(&b'K') {
                        if had_k {
                            return Err(SlkError::DuplicateValueKey { line: line_no });
                        }
                        had_k = true;
                        if col_cursor < 0 {
                            return Err(SlkError::BadColCursor { line: line_no });
                        }
                        if row_cursor < 0 {
                            return Err(SlkError::BadRowCursor { line: line_no });
                        }
                        let cu = col_cursor as u32;
                        let ru = row_cursor as u32;
                        if cu as usize >= ROW_STRIDE {
                            return Err(SlkError::ColOverflow {
                                line: line_no,
                                col: cu,
                            });
                        }
                        // 行数组扩容（B 记录扩容语义的按需等价；行域无界）。
                        while rows.len() <= ru as usize {
                            rows.push([None; ROW_STRIDE]);
                        }
                        let mut v = &part[1..];
                        let mut quoted = false;
                        if v.first() == Some(&b'"') {
                            quoted = true;
                            v = &v[1..];
                            // 终止引号剥离（引擎原地 NUL 化=就地剥；截断引号
                            // 保持原样，产品侧不补）。
                            if v.last() == Some(&b'"') {
                                v = &v[..v.len() - 1];
                            }
                        }
                        rows[ru as usize][cu as usize] = Some(SlkCell { value: v, quoted });
                        max_row = max_row.max(ru as usize);
                        max_col = max_col.max(cu as usize);
                    }
                }
            }
            b'F' => {
                for part in line.split(|&b| b == b';').skip(1) {
                    if let Some(n) = strip_atoi(part, b'X') {
                        col_cursor = n - 1;
                    } else if let Some(n) = strip_atoi(part, b'Y') {
                        row_cursor = n - 1;
                    }
                }
            }
            other => {
                return Err(SlkError::UnknownRecord {
                    line: line_no,
                    record: other,
                })
            }
        }
    }
    // 流界终止（无 E 记录到 EOF；引擎循环出口侧未证，按流界处理）。
    Ok(finish_doc(
        rows,
        declared_cols,
        declared_rows,
        max_row,
        max_col,
        false,
    ))
}

fn finish_doc<'a>(
    rows: Vec<[Option<SlkCell<'a>>; ROW_STRIDE]>,
    declared_cols: Option<u32>,
    declared_rows: Option<u32>,
    max_row: usize,
    max_col: usize,
    e_terminated: bool,
) -> SlkDoc<'a> {
    SlkDoc {
        declared_cols,
        declared_rows,
        rows,
        max_row,
        max_col,
        e_terminated,
    }
}

/// 子键 `X<n>`/`Y<n>` 解析（C `atoi` 语义；无前缀数字=不属该子键）。
fn strip_atoi(part: &[u8], prefix: u8) -> Option<i32> {
    if part.first() != Some(&prefix) {
        return None;
    }
    Some(atoi_prefix(&part[1..]))
}

// ---------------------------------------------------------------------------
// .db 二进制翼（CDBDatabase ctor FUN_6f17aa40 读侧）
// ---------------------------------------------------------------------------

/// .db 单元格 tag（8B stride 首 4B；getter 0x6f17bff0 三型 + 引擎 else→0）。
pub mod db_tag {
    /// 'S'（0x53）：字符串型——+4 为文件基相对偏移（装载重定基）。
    pub const STRING: u32 = b'S' as u32;
    /// 'I'（0x49）：整型直读。
    pub const INT: u32 = b'I' as u32;
    /// 'F'（0x46）：浮点（cvttss2si 截断转整）。
    pub const FLOAT: u32 = b'F' as u32;
}

/// .db 头双 u32（列、行）。
pub const DB_HEADER_SIZE: usize = 8;
/// .db 单元格 stride（8B：{tag u32, value u32}）。
pub const DB_CELL_SIZE: usize = 8;

/// .db 解析错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DbError {
    /// 截断：文件短于头 8B。
    TruncatedHeader,
    /// 截断：单元格区不足 头声明 cols*rows*8B。
    TruncatedCells { expect: usize, got: usize },
    /// 列计数超 0x61 stride 域（引擎行内 stride 97 列上限约束 .db 列宽；
    /// 行域无界不设门）。
    GridOverflow { cols: u32 },
}

impl core::fmt::Display for DbError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            DbError::TruncatedHeader => write!(f, ".db 截断：短于头 {DB_HEADER_SIZE}B"),
            DbError::TruncatedCells { expect, got } => {
                write!(f, ".db 截断：单元格区期望 {expect}B 实得 {got}B")
            }
            DbError::GridOverflow { cols } => {
                write!(f, ".db 列宽 {cols} 超 0x61 stride 域")
            }
        }
    }
}

impl std::error::Error for DbError {}

/// .db 单元格（原样 tag+值；'S' 值=文件内相对偏移）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DbCell {
    pub tag: u32,
    pub value: u32,
}

/// .db 表（读侧；零语料=合成样本自洽验证——E-0229 未决12 口径沿留）。
#[derive(Debug, PartialEq, Eq)]
pub struct DbTable {
    pub cols: u32,
    pub rows: u32,
    cells: Vec<DbCell>,
}

impl DbTable {
    /// 解析 .db 字节：头 {u32 列, u32 行} LE + 单元格区 8B stride。
    pub fn parse(file: &[u8]) -> Result<DbTable, DbError> {
        if file.len() < DB_HEADER_SIZE {
            return Err(DbError::TruncatedHeader);
        }
        let cols = u32::from_le_bytes([file[0], file[1], file[2], file[3]]);
        let rows = u32::from_le_bytes([file[4], file[5], file[6], file[7]]);
        if cols as usize > ROW_STRIDE {
            return Err(DbError::GridOverflow { cols });
        }
        let count = cols as usize * rows as usize;
        let expect = DB_HEADER_SIZE + count * DB_CELL_SIZE;
        if file.len() < expect {
            return Err(DbError::TruncatedCells {
                expect,
                got: file.len(),
            });
        }
        let mut cells = Vec::with_capacity(count);
        for i in 0..count {
            let off = DB_HEADER_SIZE + i * DB_CELL_SIZE;
            cells.push(DbCell {
                tag: u32::from_le_bytes(file[off..off + 4].try_into().unwrap()),
                value: u32::from_le_bytes(file[off + 4..off + 8].try_into().unwrap()),
            });
        }
        Ok(DbTable { cols, rows, cells })
    }

    /// 取单元格（零基列/行；寻址=引擎 `(行*0x61+列)`？——.db 侧文件序
    /// 铺排为行主序 cols 宽矩阵，按文件序取）。
    pub fn cell(&self, col: usize, row: usize) -> Option<DbCell> {
        if col >= self.cols as usize || row >= self.rows as usize {
            return None;
        }
        self.cells.get(row * self.cols as usize + col).copied()
    }

    /// 'S' 格字符串解引用（'S' 重定基语义：值=文件内偏移，读至 NUL；
    /// 非 'S' 格或偏移越界=None）。
    pub fn string_at<'a>(&self, file: &'a [u8], cell: DbCell) -> Option<&'a [u8]> {
        if cell.tag != db_tag::STRING {
            return None;
        }
        let start = cell.value as usize;
        if start >= file.len() {
            return None;
        }
        let end = file[start..]
            .iter()
            .position(|&b| b == 0)
            .map(|off| start + off)
            .unwrap_or(file.len());
        Some(&file[start..end])
    }

    /// 整型读（引擎 getter：'I'→+4 直读；else 0）。
    pub fn int_at(&self, cell: DbCell) -> i32 {
        if cell.tag == db_tag::INT {
            cell.value as i32
        } else {
            0
        }
    }

    /// 浮点读（引擎 getter：'F'→cvttss2si 截断转整；else 0）。
    /// 'F' 格 +4 位型按 f32 位解释（引擎 [eax+4] 位读语义）。
    pub fn float_trunc_i32(&self, cell: DbCell) -> i32 {
        if cell.tag == db_tag::FLOAT {
            f32::from_bits(cell.value) as i32
        } else {
            0
        }
    }
}
