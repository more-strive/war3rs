//! 契约 2（CliffWaterNibbleRebuild）：角记录 +8 高 nibble 重建链落码
//! （E-0300 增补六 O 节定稿消费·w44② 写码窗；零新 REA job）。
//!
//! # 证据契约（逐体对应；判读 asm 先行）
//!
//! - **重建主环** `FUN_6f741980` 全尸（raw `e0249s-rebuild-ri9a` 在档）：
//!   逐角 cliff→water→bit3 三支分类→`uVar8 < ref 计数`→行 fourCC→查插→
//!   `byte8=(idx&0xf)<<4|低`；'NOTH'→`|0xf0`；越界/未分类→`0xe0|低`。
//!   扫描序=x 外环/y 内环（块界含端）——**读域全为装载态**
//!   （`FUN_6f725350` asm 0x6f725437 读 `[rec+0xa]` 非 `[rec+8]`；分类链
//!   读 byte10/byte9/+0xc 旗与角字符派生）⇒ **序无关**，本层全图单遍。
//!   〔勘误候选（归 E-0300 归属窗）：增补五 W/消费注记四「水支读已重建
//!   邻角 rec+8」与「重建序依赖排布」两读法作废——asm 读原始 byte10。〕
//! - **分类四体**（增补四 K 班 asm）：`FUN_6f72e390(c,r,mode)`=角邻 4 cell
//!   逐试（角偏移表相减序 (0,0),(−1,0),(0,−1),(−1,−1)；cell 域 `[0,W)×[0,H)`；
//!   cliff 门=`FUN_6f72e020`〔cell 四角任一 'R'/'S'〕∧mode≠0 加非复杂门
//!   `FUN_6f732fa0`〔方位串 'R'+1/'S'+2 计>1=复杂〕）；`FUN_6f72e210` 同环
//!   +水门 `FUN_6f72cf30`〔cell 角 0 层与 (x+1,y)/(x,y+1)/(x+1,y+1) 任一
//!   不等〕；`FUN_6f72e290` 同环+邻 cell 角 0 `+0xc bit3`（装载态=0 ⇒
//!   本层不可达，转录保留）；`FUN_6f7262b0` param_3=cell 四角层 min。
//! - **索引源**：`FUN_6f726c70(cell)`=自身+四正交邻（偏移 (0,0),(1,0),
//!   (−1,0),(0,1),(0,−1)——0x6f726c70 local_30/local_c 拼表）cliff cell 全角
//!   **层最大者**的 `byte10>>4`；`FUN_6f725350(cell)`=cell 四角序
//!   (0,0),(1,0),(0,1),(1,1) 首个 `byte10&0xf0≠0xf0` 的 `>>4`，回退=角标
//!   `[c−2..c+2]×[r−2..r+2]`（x 外环）同条件，再回退 0。
//! - **行域**（增补六 N/O 终裁）：CCliffDB 行=CliffTypes.slk 12 列
//!   （cliffID 键）；**`+0x1c=groundTile（field5）`、`+0x20=upperTile
//!   （field6，空/`_` 回落 groundTile）`**——水支槽选=本角层==cell 层 min→
//!   groundTile 槽、否则 upperTile 槽；cliff/bit3 支恒 groundTile 槽。
//!   组合纹理路径=FUN_6f6c8430：`texDir\%s%s` 三变参骑栈（".blp" 与首查
//!   结果）=**`texDir\texFile.blp`**（注册表覆盖支=声明不实现）。
//! - **查插** `FUN_6f722f10(fourcc,1)`：线性查 `ctx+0xf4` 表→miss append；
//!   fourCC=0→返 −1（`char<<4` 截断 ⇒ `0xf0|低`）。
//!
//! # 预期值（探针 `e0300-w45-rebuild-probe.py`，双跑 ALL-MATCH）
//!
//! 三图重建高 nibble 直方图：BootyBay `{4:4265, 14:14456}`、IceCrown
//! `{0:181, 5:4179, 14:32889}`、Forestwalk `{2:25, 14:25896}`；tile 表零增长
//! （ref 行 groundTile∈表）；分支构成 water 4145+cliff 120 / water 4360 /
//! water 25。〔勘误候选（归归属窗）：消费注记三「每图恰 1 角 <ref 计数」
//! 与实测原始 `byte10>>4` 分布（BootyBay {1:17978, 15:743} 等）不符。〕
//!
//! # 边界声明
//!
//! `refs=[]` ⇒ 全角 `0xe0|低`（=既有声明输入形——FUN_6f741980 的 ref 计数=0
//! 支）；行查找 miss=结构化拒（引擎 FUN_6f725520 miss 返 0 不写——语料三图
//! 全解析，不建模该悬空支）。bit3 支装载态不可达（NoGroundGateWriter 域）。

use crate::render::terrain_normal::{corner_char, CornerRecordLoad};
use crate::slk::parse_slk;

// ── 地址锚 ──

/// FUN_6f741980（角记录 +8 高 nibble 重建主环）。
pub const FN_REBUILD: u32 = 0x6f74_1980;
/// FUN_6f72e020（cliff 格：cell 四角任一 'R'/'S'）。
pub const FN_CLIFF_CELL: u32 = 0x6f72_e020;
/// FUN_6f732fa0（复杂 cliff：方位串 'R'+1/'S'+2 计>1）。
pub const FN_COMPLEX_CLIFF: u32 = 0x6f73_2fa0;
/// FUN_6f726e20（方位串：角 (c,r+1),(c+1,r+1),(c+1,r),(c,r) 四字符）。
pub const FN_ORIENTATION: u32 = 0x6f72_6e20;
/// FUN_6f72e390（角邻 cliff cell 逐试，mode≠0 加非复杂门）。
pub const FN_NEAR_CLIFF: u32 = 0x6f72_e390;
/// FUN_6f72e210（角邻水 cell 逐试）。
pub const FN_NEAR_WATER: u32 = 0x6f72_e210;
/// FUN_6f72e290（角邻 +0xc bit3 cell 逐试——装载态=0 不可达）。
pub const FN_NEAR_GATE3: u32 = 0x6f72_e290;
/// FUN_6f7262b0（cell 四角层 min/max；param_3=min）。
pub const FN_CELL_MINMAX: u32 = 0x6f72_62b0;
/// FUN_6f726c70（cliff 索引源：邻域层最大角的 byte10>>4）。
pub const FN_CLIFF_VARIANT: u32 = 0x6f72_6c70;
/// FUN_6f725350（水索引源：四角序首个非 0xf0 高 nibble+5×5 回退）。
pub const FN_WATER_TILE: u32 = 0x6f72_5350;
/// FUN_6f722f10（tile 表 find-or-insert）。
pub const FN_FIND_INSERT: u32 = 0x6f72_2f10;
/// FUN_6f725520（ref 条目→行获取：名哈希缓存→CCliffDB 行构造）。
pub const FN_ROW_GET: u32 = 0x6f72_5520;
/// FUN_6f7190b0（CliffTypes 行构造：+0x1c=groundTile/+0x20=upperTile）。
pub const FN_ROW_CTOR: u32 = 0x6f71_90b0;
/// FUN_6f6c8280（SLK 列访问器：字段号=6−(col≠0)；col=0 空/`_` 回落 col=1）。
pub const FN_SLK_FIELD: u32 = 0x6f6c_8280;
/// FUN_6f6c8430（组合纹理路径：`"%s\%s%s"` 三变参骑栈）。
pub const FN_COMBO_PATH: u32 = 0x6f6c_8430;

/// CliffTypes.slk 档内路径（CCliffDB ctor FUN_6f6bf6f0 开表键）。
pub const CLIFF_TYPES_SLK_PATH: &str = "TerrainArt\\CliffTypes.slk";

/// 'NOTH' fourCC（FUN_6f741980 终段 0x48544f4e 比较→`|0xf0`）。
pub const NOTCH: [u8; 4] = *b"NOTH";

/// 角偏移表 dx@0x6fa583c4/dy@0x6fa583d4（角序 (0,0),(1,0),(0,1),(1,1)）。
const CORNER_DXDY: [(i32, i32); 4] = [(0, 0), (1, 0), (0, 1), (1, 1)];
/// FUN_6f726c70 邻偏移表（自身+四正交邻；local_30[0..8]+local_c 拼表）。
const VARIANT_NEIGHBORS: [(i32, i32); 5] = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)];

// ── CliffTypes 行域 ──

/// CliffTypes.slk 行（FUN_6f7190b0 布局的消费子集；增补六 O 节）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliffTypesRow {
    /// cliffID 列（表键）。
    pub cliff_id: [u8; 4],
    /// `+0x1c`=groundTile 列（field5，col=1）——空/`_`=None（引擎返 0）。
    pub ground_tile: Option<[u8; 4]>,
    /// `+0x20`=upperTile 列（field6，col=0）——空/`_`=None（回落 groundTile）。
    pub upper_tile: Option<[u8; 4]>,
    /// `+0x24` 组合纹理路径=`texDir\texFile.blp`（注册表覆盖支=不实现）。
    pub combo_path: String,
    /// `+0x128`=cliffModelDir 列（field0）。
    pub cliff_model_dir: String,
    /// `+0x22c`=rampModelDir 列（field1）。
    pub ramp_model_dir: String,
    /// `+0x330`=cliffClass 列（field7）。
    pub cliff_class: String,
    /// `+0x434`=oldID 列（field8，int）。
    pub old_id: i32,
}

impl CliffTypesRow {
    /// 槽值（FUN_6f741980 终段）：`slot_ground=true`→`+0x1c`（groundTile）、
    /// `false`→`+0x20`（upperTile，空回落 groundTile——FUN_6f6c8280 col=0 支）。
    pub fn slot_fourcc(&self, slot_ground: bool) -> Option<[u8; 4]> {
        if slot_ground {
            self.ground_tile
        } else {
            self.upper_tile.or(self.ground_tile)
        }
    }
}

/// CliffTypes 表（行序=物理行序；12 列）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliffTypesTable {
    rows: Vec<CliffTypesRow>,
}

/// CliffTypes 域错误面。
#[derive(Debug, Clone, PartialEq)]
pub enum CliffTypesError {
    /// SLK 解析失败。
    SlkParse(String),
    /// 缺列（12 列契约）。
    MissingColumn(&'static str),
    /// ref_id 无对应行（FUN_6f725520→FUN_6f7190b0 miss；引擎悬空支=不写，
    /// 语料三图全解析——本层结构化拒）。
    RefRowMissing([u8; 4]),
}

impl std::fmt::Display for CliffTypesError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SlkParse(e) => write!(f, "CliffTypes.slk 解析失败：{e}"),
            Self::MissingColumn(c) => write!(f, "CliffTypes.slk 缺列 {c}"),
            Self::RefRowMissing(id) => write!(
                f,
                "ref id {} 无 CliffTypes 行（行查找悬空支=结构化拒）",
                String::from_utf8_lossy(id)
            ),
        }
    }
}

impl std::error::Error for CliffTypesError {}

impl CliffTypesTable {
    /// 解析（12 列契约；行键=cliffID）。
    pub fn parse(bytes: &[u8]) -> Result<Self, CliffTypesError> {
        let doc = parse_slk(bytes).map_err(|e| CliffTypesError::SlkParse(e.to_string()))?;
        let (max_row, max_col) = doc.extent();
        let col = |name: &'static str| -> Result<usize, CliffTypesError> {
            for c in 0..=max_col {
                if doc
                    .column_name(c)
                    .map(|n| n == name.as_bytes())
                    .unwrap_or(false)
                {
                    return Ok(c);
                }
            }
            Err(CliffTypesError::MissingColumn(name))
        };
        let (c_id, c_cmdir, c_rmdir) =
            (col("cliffID")?, col("cliffModelDir")?, col("rampModelDir")?);
        let (c_texdir, c_texfile) = (col("texDir")?, col("texFile")?);
        let (c_ground, c_upper, c_class, c_old) = (
            col("groundTile")?,
            col("upperTile")?,
            col("cliffClass")?,
            col("oldID")?,
        );
        let fourcc = |v: &[u8]| -> Option<[u8; 4]> {
            if v.len() == 4 {
                let mut id = [0u8; 4];
                id.copy_from_slice(v);
                Some(id)
            } else {
                None
            }
        };
        let text = |v: &[u8]| String::from_utf8_lossy(v).into_owned();
        let mut rows = Vec::new();
        for r in 1..=max_row {
            let Some(id_cell) = doc.cell(c_id, r) else {
                continue;
            };
            let Some(cliff_id) = fourcc(id_cell.value) else {
                continue;
            };
            let cell = |c: usize| doc.cell(c, r).map(|x| x.value).unwrap_or(&[][..]);
            let ground = fourcc(cell(c_ground));
            let upper = fourcc(cell(c_upper));
            let texdir = text(cell(c_texdir));
            let texfile = text(cell(c_texfile));
            rows.push(CliffTypesRow {
                cliff_id,
                ground_tile: ground,
                upper_tile: upper,
                combo_path: format!("{texdir}\\{texfile}.blp"),
                cliff_model_dir: text(cell(c_cmdir)),
                ramp_model_dir: text(cell(c_rmdir)),
                cliff_class: text(cell(c_class)),
                old_id: text(cell(c_old)).trim().parse().unwrap_or(0),
            });
        }
        Ok(Self { rows })
    }

    /// 行数。
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// 空表。
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// 按 cliffID 取行（首个命中）。
    pub fn row(&self, id: &[u8; 4]) -> Option<&CliffTypesRow> {
        self.rows.iter().find(|r| &r.cliff_id == id)
    }

    /// 全行（物理行序）。
    pub fn rows(&self) -> &[CliffTypesRow] {
        &self.rows
    }

    /// ref 集行序解析（FUN_6f733230 v>6 装载：w3e ref_ids→0x150B 条目序；
    /// FUN_6f725520 行获取=thiscall 条目→CCliffDB 行）。
    pub fn ref_rows(&self, ref_ids: &[[u8; 4]]) -> Result<Vec<&CliffTypesRow>, CliffTypesError> {
        ref_ids
            .iter()
            .map(|id| self.row(id).ok_or(CliffTypesError::RefRowMissing(*id)))
            .collect()
    }
}

// ── 重建链（FUN_6f741980 转录） ──

/// FUN_6f72e020：cliff 格（cell 四角任一 'R'/'S'）。
pub(crate) fn cell_is_cliff(
    records: &[CornerRecordLoad],
    width: usize,
    cx: i32,
    cy: i32,
    layer_cap: u8,
) -> bool {
    CORNER_DXDY.iter().any(|&(dx, dy)| {
        let ch = corner_char(
            records,
            width,
            (cx + dx) as usize,
            (cy + dy) as usize,
            layer_cap,
        );
        ch == b'R' || ch == b'S'
    })
}

/// FUN_6f732fa0：复杂 cliff（方位串 'R'+1/'S'+2 计>1；方位串=角
/// (c,r+1),(c+1,r+1),(c+1,r),(c,r) 的字符——FUN_6f726e20）。
pub(crate) fn cell_is_complex_cliff(
    records: &[CornerRecordLoad],
    width: usize,
    cx: i32,
    cy: i32,
    layer_cap: u8,
) -> bool {
    if !cell_is_cliff(records, width, cx, cy, layer_cap) {
        return false;
    }
    let chars = [(cx, cy + 1), (cx + 1, cy + 1), (cx + 1, cy), (cx, cy)]
        .map(|(x, y)| corner_char(records, width, x as usize, y as usize, layer_cap));
    let score: u32 = chars
        .iter()
        .map(|&c| match c {
            b'R' => 1,
            b'S' => 2,
            _ => 0,
        })
        .sum();
    score > 1
}

/// FUN_6f72cf30：水格（cell 角 0 层与 (x+1,y)/(x,y+1)/(x+1,y+1) 任一不等）。
pub(crate) fn cell_is_water_records(
    records: &[CornerRecordLoad],
    width: usize,
    cx: i32,
    cy: i32,
) -> bool {
    let base = records[cy as usize * width + cx as usize].layer();
    [(1, 0), (0, 1), (1, 1)]
        .iter()
        .any(|&(dx, dy)| records[(cy + dy) as usize * width + (cx + dx) as usize].layer() != base)
}

/// 角邻 cell 逐试环（FUN_6f72e390/6f72e210/6f72e290 同环：cells=
/// 角偏移表相减序 (0,0),(−1,0),(0,−1),(−1,−1)；cell 域 `[0,W)×[0,H)`）。
fn near_cell(
    cells_w: i32,
    cells_h: i32,
    c: i32,
    r: i32,
    test: impl Fn(i32, i32) -> bool,
) -> Option<(i32, i32)> {
    CORNER_DXDY.iter().find_map(|&(dx, dy)| {
        let (cx, cy) = (c - dx, r - dy);
        (0 <= cx && cx < cells_w && 0 <= cy && cy < cells_h && test(cx, cy)).then_some((cx, cy))
    })
}

/// FUN_6f7262b0 param_3：cell 四角层 min。
fn cell_min_layer(records: &[CornerRecordLoad], width: usize, cx: i32, cy: i32) -> u8 {
    CORNER_DXDY
        .iter()
        .map(|&(dx, dy)| records[(cy + dy) as usize * width + (cx + dx) as usize].layer())
        .min()
        .unwrap_or(0)
}

/// FUN_6f726c70：cliff 索引源（自身+四正交邻 cliff cell 全角**层最大者**的
/// `byte10>>4`；无候选=None——重建路径不可达〔入口已验 cliff∧非复杂〕）。
pub(crate) fn cliff_variant(
    records: &[CornerRecordLoad],
    width: usize,
    cells_w: i32,
    cells_h: i32,
    cx: i32,
    cy: i32,
    layer_cap: u8,
) -> Option<u8> {
    if !(cell_is_cliff(records, width, cx, cy, layer_cap)
        && !cell_is_complex_cliff(records, width, cx, cy, layer_cap))
    {
        return None;
    }
    let mut best_layer: i32 = -1;
    let mut best_high: Option<u8> = None;
    for &(ox, oy) in &VARIANT_NEIGHBORS {
        let (nx, ny) = (cx + ox, cy + oy);
        if !(0 <= nx && nx < cells_w && 0 <= ny && ny < cells_h)
            || !cell_is_cliff(records, width, nx, ny, layer_cap)
        {
            continue;
        }
        for &(dx, dy) in &CORNER_DXDY {
            let rec = &records[(ny + dy) as usize * width + (nx + dx) as usize];
            let lv = i32::from(rec.layer());
            if lv > best_layer {
                best_layer = lv;
                best_high = Some(rec.byte10 >> 4);
            }
        }
    }
    best_high
}

/// FUN_6f725350：水索引源（cell 四角序首个 `byte10&0xf0≠0xf0` 的 `>>4`；
/// 回退=角标 `[c−2..c+2]×[r−2..r+2]`（x 外环 y 内环）同条件；再回退 0）。
fn water_tile_no(
    records: &[CornerRecordLoad],
    width: usize,
    corner_w: i32,
    corner_h: i32,
    cx: i32,
    cy: i32,
) -> u8 {
    for &(dx, dy) in &CORNER_DXDY {
        let rec = &records[(cy + dy) as usize * width + (cx + dx) as usize];
        if rec.byte10 & 0xf0 != 0xf0 {
            return rec.byte10 >> 4;
        }
    }
    for xx in cx - 2..=cx + 2 {
        for yy in cy - 2..=cy + 2 {
            if 0 <= xx && xx <= corner_w && 0 <= yy && yy <= corner_h {
                let rec = &records[yy as usize * width + xx as usize];
                if rec.byte10 & 0xf0 != 0xf0 {
                    return rec.byte10 >> 4;
                }
            }
        }
    }
    0
}

/// FUN_6f725350 双出参形（w44④：斜坡模型索引源）：`(tile=byte10>>4,
/// variant=byte9>>5)`——两者取自**同一命中记录**；全 0xf0（含 5×5 回退）→`(0, 0)`。
pub(crate) fn water_index_source(
    records: &[CornerRecordLoad],
    width: usize,
    corner_w: i32,
    corner_h: i32,
    cx: i32,
    cy: i32,
) -> (u8, u8) {
    let pick = |rec: &CornerRecordLoad| (rec.byte10 >> 4, rec.byte9 >> 5);
    for &(dx, dy) in &CORNER_DXDY {
        let rec = &records[(cy + dy) as usize * width + (cx + dx) as usize];
        if rec.byte10 & 0xf0 != 0xf0 {
            return pick(rec);
        }
    }
    for xx in cx - 2..=cx + 2 {
        for yy in cy - 2..=cy + 2 {
            if 0 <= xx && xx <= corner_w && 0 <= yy && yy <= corner_h {
                let rec = &records[yy as usize * width + xx as usize];
                if rec.byte10 & 0xf0 != 0xf0 {
                    return pick(rec);
                }
            }
        }
    }
    (0, 0)
}

/// FUN_6f722f10(fourcc, 1)：tile 表 find-or-insert（fourCC=0→−1；
/// `char<<4` 截断语义由调用方 `(idx as u8) << 4` 承载）。
fn find_or_insert(tile_table: &mut Vec<[u8; 4]>, fourcc: Option<[u8; 4]>) -> i32 {
    let Some(id) = fourcc else { return -1 };
    if let Some(i) = tile_table.iter().position(|t| *t == id) {
        return i as i32;
    }
    tile_table.push(id);
    (tile_table.len() - 1) as i32
}

/// FUN_6f741980 全图单遍（读域全装载态 ⇒ 序无关；扫描序=x 外环/y 内环）。
///
/// `tile_bytes[i]` 入参=装载态（低 nibble 已钳制；高 nibble 任意——出参
/// 高 nibble=重建值）。`refs`=[`CliffTypesTable::ref_rows`] 序（w3e ref_ids）。
/// `tile_table`=引擎 ctx+0xf4 表（find-or-insert 可增长）。
pub fn rebuild_corner_nibbles(
    records: &[CornerRecordLoad],
    width: u32,
    height: u32,
    layer_cap: u8,
    refs: &[&CliffTypesRow],
    tile_bytes: &mut [u8],
    tile_table: &mut Vec<[u8; 4]>,
) {
    let (w, cells_w, cells_h) = (width as usize, width as i32 - 1, height as i32 - 1);
    let corner_w = cells_w; // 回退环界=角标 ≤ W（cells 数=末角标）
    let corner_h = cells_h;
    let ref_count = refs.len() as u32;
    for x in 0..width as i32 {
        for y in 0..height as i32 {
            let i = y as usize * w + x as usize;
            let rec = &records[i];
            // 三支分类（cliff→water→bit3；cliff mode0 命中后 mode1 失败不落水）。
            let (value, slot_ground) = if near_cell(cells_w, cells_h, x, y, |cx, cy| {
                cell_is_cliff(records, w, cx, cy, layer_cap)
            })
            .is_some()
            {
                match near_cell(cells_w, cells_h, x, y, |cx, cy| {
                    cell_is_cliff(records, w, cx, cy, layer_cap)
                        && !cell_is_complex_cliff(records, w, cx, cy, layer_cap)
                }) {
                    Some((cx, cy)) => (
                        cliff_variant(records, w, cells_w, cells_h, cx, cy, layer_cap),
                        true,
                    ),
                    None => (None, true),
                }
            } else if let Some((cx, cy)) = near_cell(cells_w, cells_h, x, y, |cx, cy| {
                cell_is_water_records(records, w, cx, cy)
            }) {
                let tile_no = water_tile_no(records, w, corner_w, corner_h, cx, cy);
                let slot_ground = rec.layer() == cell_min_layer(records, w, cx, cy);
                (Some(tile_no), slot_ground)
            } else if near_cell(cells_w, cells_h, x, y, |cx, cy| {
                records[cy as usize * w + cx as usize].flags12 & 0x8 != 0
            })
            .is_some()
            {
                (Some(rec.byte10 >> 4), true)
            } else {
                (None, true)
            };
            // 终段（uVar8 < ref 计数→行 fourCC→查插；否则 0xe0）。
            let matched = value.filter(|v| u32::from(*v) < ref_count);
            tile_bytes[i] = match matched {
                Some(v) => {
                    let row = refs[v as usize];
                    let fourcc = row.slot_fourcc(slot_ground);
                    if fourcc == Some(NOTCH) {
                        tile_bytes[i] | 0xf0
                    } else {
                        let idx = find_or_insert(tile_table, fourcc);
                        (idx as u8) << 4 | tile_bytes[i] & 0xf
                    }
                }
                None => 0xe0 | tile_bytes[i] & 0xf,
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anchors() {
        assert_eq!(FN_REBUILD, 0x6f741980);
        assert_eq!(FN_SLK_FIELD, 0x6f6c8280);
        assert_eq!(FN_COMBO_PATH, 0x6f6c8430);
        assert_eq!(NOTCH, *b"NOTH");
        assert_eq!(CLIFF_TYPES_SLK_PATH, "TerrainArt\\CliffTypes.slk");
        assert_eq!(
            VARIANT_NEIGHBORS,
            [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)]
        );
    }
}
