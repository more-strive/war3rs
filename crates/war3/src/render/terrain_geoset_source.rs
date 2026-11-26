//! w3e 装载形态→Terrain geoset 输入的单一装配源（E-0300 增补三 J2/增补四
//! P 消费·w42 第②轮；w43① 契约 3/4——字母路径 tile 表+角型链全加成 z；
//! 零新 REA job）。
//!
//! # 证据契约（逐段对应）
//!
//! - **tile 表**（w43① 契约 3，FUN_6f733230 装载带）：`tileset_flag==0`（字母
//!   路径）→FUN_6f72f640：表=`Terrain.slk` 同首字母（tileID 行键首字节）
//!   行收集序（FUN_6f6d1860 线性扫+FUN_6f6d18d0 收集），且 FUN_6f722f80
//!   自动判选须合法（表 fourCC 首字母直方图 argmax→同字母行收集与表逐项
//!   全等→ctx+0x1cc=0）；对合断言=表与 w3e `tileset_ids` 全等（FUN_6f73d020
//!   表=输入列表序+角低 nibble 重映射环的恒等对合——不等=结构化拒，不静默
//!   换路径）。`tileset_flag≠0`（逐 id 路径）→FUN_6f713e40 append 序=
//!   `tileset_ids` 原序。
//! - **tile 字节**（+8）：低 nibble=w3e `flag&0xf` 经装载钳制（FUN_6f733490：
//!   `ctx+0xf0 ≤ nibble`→清 0）；高 nibble=`FUN_6f741980` 重建终段（w44②
//!   契约 2 定稿落码——[`crate::render::terrain_cliff_types::rebuild_corner_nibbles`]，
//!   E-0300 增补六 O 节：cliff/water/bit3 三支分类→ref 行 fourCC〔+0x1c=
//!   groundTile/+0x20=upperTile 槽〕→FUN_6f722f10 查插→`(idx&0xf)<<4|低`；
//!   'NOTH'→`|0xf0`；越界/未分类→`0xe0|低`；读域全装载态 ⇒ 序无关——
//!   增补五 W「序依赖」读法作废）。`refs=[]` ⇒ 全角 `0xe0|低`（声明输入形）。
//! - **位置**（FUN_6f740ac0，J2 asm）：`x=f32(rec0>>9&0x7fc000|0x47800000)
//!   −98304`、`y=f32(rec0&0x7fc000|0x47800000)−98304`（E-0300 J2 与第①轮
//!   `decode_x/decode_y` 同式）、`z=FUN_6f727a80(rec,7)`（w43① 链式全加成
//!   ——[`crate::render::terrain_normal::full_z_pass`]：基面+bit0 水层+
//!   bit1 角型加成〔'R'→64、'H' PUSH 0 站→0、'S' 三档〕+bit2 空集形态）。
//! - **法线**（rec+0x10 三浮点直拷）：源=`FUN_6f73cd30` 装载尾部全图刷新环
//!   （E-0298 事实②③）——第①轮逐角坐标重写后的
//!   [`crate::render::terrain_normal::loadtail_normal_pass`]（内部角
//!   dx≡dy≡256、装载期即真值；边界角跳过保持零初值；角型加成同链式 z）。
//! - **变体/层字节**（+9/+0xa）：w3e byte9/byte10 直传（FUN_6f743820 直存）。
//! - **层号上限** `layer_cap`=引擎 ctx+0x988（FUN_6f72d1d0 min 初值；写方
//!   不在档=显式入参——三图域内 cap≥图内最大层不敏感，探针
//!   `e0300-band2-consume-probe` 钉值）。
//!
//! # 边界声明
//!
//! 本层=装载形态（v11、原点在 128 网格）的确定性装配；不建模装载钳制前的
//! v<11 支与编辑带改写。特殊格谓词/UV 参数等仍为
//! [`crate::render::terrain_geoset::GeosetBuildInput`] 的显式入参（注册表
//! 口径）——本层只供角网格与 tile 表。

use crate::mapload::w3e::W3eTileV11;
use crate::render::terrain_cliff_types::{rebuild_corner_nibbles, CliffTypesRow};
use crate::render::terrain_geoset::CornerGrid;
use crate::render::terrain_normal::{full_z_pass, loadtail_normal_pass, CornerRecordLoad};
use crate::slk::parse_slk;

/// 装载钳制后角 tile 字节（FUN_6f733490 钳制+FUN_6f741980 终段 0xe0 支）。
///
/// `tileset_count`=w3e tileset_ids 计数（=引擎 ctx+0xf0）。
pub fn corner_tile_byte(tileset_count: usize, tile: &W3eTileV11) -> u8 {
    let nib = if tileset_count <= usize::from(tile.level_nibble()) {
        0
    } else {
        tile.level_nibble()
    };
    0xe0 | nib
}

// ── tile 表装载（w43① 契约 3；FUN_6f733230 双路径） ──

/// Terrain.slk tileID 行键序（物理行序；FUN_6f6d1860 行表同序）。
fn terrain_slk_ids(terrain_slk: &[u8]) -> Result<Vec<[u8; 4]>, GeosetSourceError> {
    let doc = parse_slk(terrain_slk).map_err(|e| GeosetSourceError::SlkParse(e.to_string()))?;
    let (max_row, max_col) = doc.extent();
    let mut col_tile = None;
    for c in 0..=max_col {
        if doc.column_name(c).map(|n| n == b"tileID").unwrap_or(false) {
            col_tile = Some(c);
            break;
        }
    }
    let col_tile = col_tile.ok_or(GeosetSourceError::SlkParse("缺 tileID 列".into()))?;
    let mut out = Vec::new();
    for r in 1..=max_row {
        if let Some(cell) = doc.cell(col_tile, r) {
            let mut id = [0u8; 4];
            if cell.value.len() == 4 {
                id.copy_from_slice(cell.value);
                out.push(id);
            }
        }
    }
    Ok(out)
}

/// 字母路径表（FUN_6f72f640→FUN_6f6d1860+FUN_6f6d18d0）：Terrain.slk 行键
/// 首字节==`letter` 的行收集序（表下标=收集序）。
pub fn letter_path_ids(terrain_slk: &[u8], letter: u8) -> Result<Vec<[u8; 4]>, GeosetSourceError> {
    Ok(terrain_slk_ids(terrain_slk)?
        .into_iter()
        .filter(|id| id[0] == letter)
        .collect())
}

/// 自动判选（FUN_6f722f80 转录为断言形）：表 fourCC 行键首字母直方图
/// argmax（首个最大组）→同字母行收集与表**逐项全等且计数相等**→合法
/// （引擎 ctx+0x1cc=0）。
pub fn letter_path_auto_select_legal(
    terrain_slk: &[u8],
    table_ids: &[[u8; 4]],
) -> Result<bool, GeosetSourceError> {
    let rows = terrain_slk_ids(terrain_slk)?;
    // 行组下标=每首字母首次出现的行位置（argmax 域）。
    let mut first_row: Vec<(u8, usize)> = Vec::new();
    for (i, id) in rows.iter().enumerate() {
        if !first_row.iter().any(|&(l, _)| l == id[0]) {
            first_row.push((id[0], i));
        }
    }
    let mut hist = vec![0usize; rows.len()];
    for id in table_ids {
        if let Some(&(_, gi)) = first_row.iter().find(|&&(l, _)| l == id[0]) {
            hist[gi] += 1;
        }
    }
    let mut best = 0usize;
    for (i, &v) in hist.iter().enumerate() {
        if hist[best] < v {
            best = i;
        }
    }
    let letter = rows
        .get(best)
        .map(|id| id[0])
        .ok_or(GeosetSourceError::SlkParse("空表无行组".into()))?;
    let collected = letter_path_ids(terrain_slk, letter)?;
    Ok(collected.len() == table_ids.len()
        && table_ids.iter().zip(collected.iter()).all(|(a, b)| a == b))
}

/// w3e 头→tile 表 fourCC 序（FUN_6f733230 双路径；w43① 契约 3）。
///
/// - `tileset_flag==0`（字母路径）：字母路径收集序+自动判选合法+**对合
///   断言**（表==`tileset_ids`——FUN_6f73d020 表=输入列表序+重映射环的
///   恒等对合；不等=结构化拒，不静默换路径）。
/// - `tileset_flag≠0`（逐 id 路径）：FUN_6f713e40 append 序=`tileset_ids`
///   原序（表=输入列表序）。
pub fn tile_table_ids(
    tileset_flag: u32,
    tileset_letter: u8,
    tileset_ids: &[[u8; 4]],
    terrain_slk: &[u8],
) -> Result<Vec<[u8; 4]>, GeosetSourceError> {
    if tileset_flag == 0 {
        let lp = letter_path_ids(terrain_slk, tileset_letter)?;
        if !letter_path_auto_select_legal(terrain_slk, &lp)? {
            return Err(GeosetSourceError::LetterPathIllegal {
                letter: tileset_letter,
            });
        }
        if lp != tileset_ids {
            return Err(GeosetSourceError::LetterPathMismatch {
                letter: tileset_letter,
                got: lp.len(),
                expect: tileset_ids.len(),
            });
        }
        Ok(lp)
    } else {
        Ok(tileset_ids.to_vec())
    }
}

/// 装载形态角网格装配错误面。
#[derive(Debug, Clone, PartialEq)]
pub enum GeosetSourceError {
    /// 原点不在 128 网格（量化式 `(origin+col×128)/128+256` 的无损域前提；
    /// E-0300 增补四 P 逐角坐标式在非整倍原点上截断——偏离语料事实，拒）。
    OriginOffGrid([f32; 2]),
    /// 角网格构造不变量（[`CornerGrid::new`]）。
    Grid(String),
    /// 宽或高为 0（DIV 除数=0）。
    EmptyDims,
    /// Terrain.slk 解析失败（w43① 契约 3 字母路径装载）。
    SlkParse(String),
    /// 字母路径自动判选不合法（FUN_6f722f80 断言形失败——表⇔同字母行
    /// 不全等，引擎 ctx+0x1cc≠0 支=逐 id 装载，未落码域=结构化拒）。
    LetterPathIllegal { letter: u8 },
    /// 字母路径与 w3e tileset_ids 不全等（FUN_6f73d020 对合断言失败——
    /// 重映射环非恒等=装载序不闭合，拒）。
    LetterPathMismatch {
        letter: u8,
        got: usize,
        expect: usize,
    },
}

impl std::fmt::Display for GeosetSourceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::OriginOffGrid(o) => write!(f, "原点 {o:?} 不在 128 网格（非整倍量化未证）"),
            Self::Grid(e) => write!(f, "角网格构造失败：{e}"),
            Self::EmptyDims => write!(f, "w3e 宽/高为 0（DIV 除数=0）"),
            Self::SlkParse(e) => write!(f, "Terrain.slk 解析失败：{e}"),
            Self::LetterPathIllegal { letter } => {
                write!(f, "字母路径自动判选不合法（letter={}）", *letter as char)
            }
            Self::LetterPathMismatch {
                letter,
                got,
                expect,
            } => write!(
                f,
                "字母路径（letter={}）与 w3e tileset_ids 不全等：{got} vs {expect}",
                *letter as char
            ),
        }
    }
}

impl std::error::Error for GeosetSourceError {}

/// `W3eTerrain` 装载形态→[`CornerGrid`]（E-0300 增补三 J2 + 增补四 P；
/// w43① z=链式全加成；w44② tile 高 nibble=FUN_6f741980 重建〔契约 2〕）。
///
/// `layer_cap`=角型链层号上限（引擎 ctx+0x988；写方不在档=显式入参——
/// 三图域内 cap≥图内最大层不敏感）。`refs`=w3e ref_ids 的 CliffTypes 行序
/// （[`crate::render::terrain_cliff_types::CliffTypesTable::ref_rows`]；空集 ⇒
/// 全角 `0xe0|低`=既有声明输入形）。`tile_table`=tile 表（引擎 ctx+0xf4；
/// find-or-insert 可增长——重建插入的 fourCC 由调用方按增长后表解析纹理）。
/// 输出域：tile_byte（重建后）、variant_byte（byte9）、layer_byte（byte10）、
/// position（decode_x/y 位域+链式 full_z）、normal（法线刷新环，边界角=零初值）。
/// 原点须 128 网格（语料事实断言；非整倍=量化截断形未证——显式拒，不静默）。
pub fn corner_grid_from_w3e(
    width: u32,
    height: u32,
    origin: (f32, f32),
    tileset_count: usize,
    tiles: &[W3eTileV11],
    layer_cap: u8,
    refs: &[&CliffTypesRow],
    tile_table: &mut Vec<[u8; 4]>,
) -> Result<CornerGrid, GeosetSourceError> {
    if width == 0 || height == 0 {
        return Err(GeosetSourceError::EmptyDims);
    }
    for o in [origin.0, origin.1] {
        if (o / 128.0).fract() != 0.0 {
            return Err(GeosetSourceError::OriginOffGrid([origin.0, origin.1]));
        }
    }
    let count = width as usize * height as usize;
    if tiles.len() != count {
        return Err(GeosetSourceError::Grid(format!(
            "tile 簇长度 {} ≠ w×h={count}",
            tiles.len()
        )));
    }
    // 装载形态记录（第①轮逐角坐标量化：X9/Y10=DIV 余数/商→截断量化）。
    let records: Vec<CornerRecordLoad> = tiles
        .iter()
        .enumerate()
        .map(|(i, t)| CornerRecordLoad::from_w3e(i as u32, width, t, origin))
        .collect();
    // FUN_6f727a80(rec,7) 全图（w43① 链式角型加成）。
    let z_full = full_z_pass(&records, width as usize, layer_cap);
    // FUN_6f73cd30 装载尾部全图刷新（边界角跳过=零初值；角型加成同链式 z）。
    let normals = loadtail_normal_pass(&records, width as usize, height as usize, layer_cap);
    let mut tile_byte = Vec::with_capacity(count);
    let mut variant_byte = Vec::with_capacity(count);
    let mut layer_byte = Vec::with_capacity(count);
    let mut position = Vec::with_capacity(count);
    for (i, (rec, t)) in records.iter().zip(tiles).enumerate() {
        tile_byte.push(corner_tile_byte(tileset_count, t));
        variant_byte.push(t.byte9);
        layer_byte.push(t.byte10);
        // FUN_6f740ac0：x/y=位域解码（≡origin+128×col/row——第①轮位级断言）、
        // z=FUN_6f727a80(rec,7) 全加成（链式：基面+bit0 水层+bit1 角型+bit2 空）。
        position.push([rec.decode_x(), rec.decode_y(), z_full[i]]);
    }
    // FUN_6f741980 高 nibble 重建（契约 2 定稿——w44②；`refs=[]` ⇒ 全角
    // `0xe0|低`=既有声明输入形）。tile 表 find-or-insert 可增长（引擎 ctx+0xf4）。
    rebuild_corner_nibbles(
        &records,
        width,
        height,
        layer_cap,
        refs,
        &mut tile_byte,
        tile_table,
    );
    CornerGrid::new(
        width,
        height,
        tile_byte,
        variant_byte,
        layer_byte,
        position,
        normals,
    )
    .map_err(|e| GeosetSourceError::Grid(e.to_string()))
}
