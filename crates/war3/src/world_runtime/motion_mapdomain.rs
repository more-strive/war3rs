//! 地图域矩形与地图域钳制（E-0250 增补五事实 Z；落码契约 C11／C13 消费，
//! 2026-11-30 B4 写码窗，纯消费零新取证）。
//!
//! asm 权威＝`evidence/summaries/e0250g-agile-asm.txt`（判读摘要
//! `e0250g-agile-judgement.txt` 二节）：
//!
//! - **对象**：`[Agile+0x6c/0x70/0x74/0x78]`＝宿主单例 `UAGILE_DATA`（指针槽
//!   [`AGILE_SLOT`]）的地图矩形 `{x_min, y_min, x_max, y_max}`（世界坐标）。
//!   写方恰两处：地图装载 [`FN_AGILE_WRITE_MAP_LOAD`]、读档
//!   [`FN_AGILE_WRITE_LOADGAME`]（存档侧矩形随档保持、读档后不从地形表重推）。
//!   构造器只写 +0x6c/+0x70＝零元（未装载地图时的静态缺省）；`+0x7c/+0x80`
//!   装载时另写、语义未判读＝本模块不承载。
//! - **取值来源**（写方甲头段 0x6f02f6b9..0x6f02f6d3）：矩形＝
//!   [`FN_TERRAIN_BOUNDS_GETTER`]（经 [`FN_TERRAIN_BOUNDS_DISPATCH`] 的 EDX==0
//!   支）——`+0x6c=T(Xfirst)`、`+0x70=T(Yfirst)`、`+0x74=T(Xlast)`、
//!   `+0x78=T(Ylast)`。角坐标取地形点表首／末记录 dword0：`X=dword0>>23`、
//!   `Y=(dword0>>14)&0x1ff`；表记录步长 0x1c。
//! - **角坐标→世界** [`corner_to_world`]＝`FUN_6f7203e0`：`bits=(n|0x11e00)<<14`
//!   再软加常量 C（cell 0x6fbede8c＝Float(−98304)）⇒ `T(n)=128·(n−256)`（n 的
//!   9 位域内逐位等价；与地形管理器原点同源）。
//! - **记录 dword0 的角坐标** [`corner_coords`]＝`FUN_6f733490` 逐 tile 循环内
//!   打包（0x6f73358b..0x6f733626）：行＝idx÷宽、列＝idx%宽；
//!   `X=trunc((f32(col)·128.0+origin_x+32768.0)·0.0078125)`，Y 同构——与
//!   `render::terrain_normal::quantize_corner_axis`／`CornerRecordLoad::from_w3e`
//!   同一 asm 的两处承载（对局线不依赖 render 特性门；两者逐位同值由
//!   `tests/motion_mapdomain_e0250.rs` 锁定）。
//! - **地图域钳制** [`clamp_axis`]＝`FUN_6f02f150`（52 条）：每轴
//!   `hi=soft_sub(max, 余量)`，`v=(min>v)?min:(v>hi?hi:v)`（COMISS 正向式，
//!   NaN 两支皆不入）；余量 cell 0x6fbb8238 静态初值 Float(32)
//!   （增补四事实U）。
//!
//! 未闭（原样保留）：读档写方（存档线面）；`[Agile+0x7c/+0x80]` 语义；零记录
//! 地形表上 `FUN_6f724e60` 读 `表[count−1]` 越界——产品 [`rect_of_terrain`]
//! 返 `None`，不伪造取值。上界未供给是产品态（引擎矩形四字段同时写）：
//! [`clamp_axis`] 的 `hi=None` 只钳下界，审计行明示。

use super::softfloat::{soft_add, soft_sub};

// ===== VA/常量锚（E-0250 增补五事实Z；只锚证据面） =====

/// `UAGILE_DATA` 宿主指针槽（vftable 0x6f95221c→RTTI `.?AUAGILE_DATA@@`）。
pub const AGILE_SLOT: u32 = 0x6fbb_82bc;
/// 矩形族字段：`[Agile+0x6c]` x_min。
pub const AGILE_OFF_X_MIN: u32 = 0x6c;
/// `[Agile+0x70]` y_min。
pub const AGILE_OFF_Y_MIN: u32 = 0x70;
/// `[Agile+0x74]` x_max。
pub const AGILE_OFF_X_MAX: u32 = 0x74;
/// `[Agile+0x78]` y_max。
pub const AGILE_OFF_Y_MAX: u32 = 0x78;
/// 写方甲＝地图装载（直接站唯一 0x6f76ebe7@[`FN_MAP_LOAD_FLOW`] 的 param_2≠0 支）。
pub const FN_AGILE_WRITE_MAP_LOAD: u32 = 0x6f02_f680;
/// 写方乙＝读档（直接站唯一 0x6f1c5d8e@`FUN_6f1c5bb0`；流读写穿、往返保持）。
pub const FN_AGILE_WRITE_LOADGAME: u32 = 0x6f02_fcf0;
/// 地图装载流程（串锚 `war3map`／`.w3e`／`.wpm`／`Path.tga`）。
pub const FN_MAP_LOAD_FLOW: u32 = 0x6f76_e960;
/// 界族分派器（EDX==0→地形表四界；≠0→配置读取版，本调用站不走；拷 16 字节）。
pub const FN_TERRAIN_BOUNDS_DISPATCH: u32 = 0x6f76_d960;
/// 地形表四界 getter（表＝`[mgr+0xe4]`、记录数＝`[mgr+0xe0]`；输出
/// `{T(Yfirst), T(Xfirst), T(Ylast), T(Xlast)}`）。
pub const FN_TERRAIN_BOUNDS_GETTER: u32 = 0x6f72_4e60;
/// 角坐标 n→世界坐标（`Float(128·n)` 再软加常量 C）。
pub const FN_CORNER_TO_WORLD: u32 = 0x6f72_03e0;
/// 地形点表逐 tile 打包循环（dword0 角坐标量化）。
pub const FN_TILE_PACK_LOOP: u32 = 0x6f73_3490;
/// 地形点表记录步长（`lea ecx,[eax*8]; sub ecx,eax` 再 `×4`）。
pub const TERRAIN_RECORD_STRIDE: u32 = 0x1c;
/// 角坐标→世界的加数常量 cell（写站 thunk 0x6f017d60，_initterm 指针槽
/// 0x6f95086c）。
pub const CELL_CORNER_OFFSET_VA: u32 = 0x6fbe_de8c;
/// 同上的位型＝Float(−98304)。
pub const CELL_CORNER_OFFSET_BITS: u32 = 0xc7c0_0000;
/// 地图域余量 cell（写站 thunk 0x6f001c20＝Float(32)；增补四事实U）。
pub const CELL_MAP_MARGIN_VA: u32 = 0x6fbb_8238;
/// 角坐标位宽（dword0 的 X 窗 bits23-31、Y 窗 bits14-22）。
pub const CORNER_BITS: u32 = 9;

/// 逐角坐标量化标度 cell 0x6f952108（=1/128）。
const CONST_QUANT_SCALE: f32 = 0.0078_125;
/// 逐角坐标量化偏置 cell 0x6fa5954c。
const CONST_QUANT_BIAS: f32 = 32_768.0;
/// 水平格步进 cell 0x6f95d80c。
const CONST_STEP_128: f32 = 128.0;

// ===== 角坐标 → 世界坐标（FUN_6f7203e0，16 条） =====

/// `FUN_6f7203e0`：`bits=(n|0x11e00)<<14`→f32→软加常量 C。9 位域内
/// `T(n)=128·(n−256)`（产物六节自检 d：两种位构造对 n=0..511 逐位相等）。
pub fn corner_to_world(n: u32) -> f32 {
    let a = f32::from_bits(((n | 0x11e00) << 14) & 0xffff_ffff);
    soft_add(a, f32::from_bits(CELL_CORNER_OFFSET_BITS))
}

// ===== 地形点表记录 dword0 的角坐标（FUN_6f733490 循环内打包） =====

/// `FUN_6f733490` 循环内单轴坐标量化（X 轴 0x6f733594..0x6f7335c9／Y 轴
/// 0x6f7335ce..0x6f733619 同构）：无符号 dword→double（`CVTDQ2PD`＋修正表
/// `[0x6f9517c0]={0,2^32}`：`SHR EDX,0x1f` 选表项）→f32（`CVTPD2PS`）→
/// `MULSS 128.0`→`ADDSS origin`→`ADDSS 32768.0`→`MULSS 0.0078125`→
/// `CALL FUN_6f7712e0`＝float→int64 **向零截断**。
///
/// `offset`＝列（`DIV [宽]` 余数）或行（商）。NaN/±inf 走 `FUN_6f7712e0` 的
/// 0x6f77146b 门＝`0x8000000000000000`（asm 直读）；越界阈 `[0x6fa5aad8]`／
/// `[0x6fa5aad0]` 未在档字节读——`|v|<2^63` 域内不达，沿留（Rust `as` 饱和与
/// 引擎门仅在该未读阈外有差）。
pub fn quantize_corner_axis(offset: u32, origin: f32) -> i64 {
    let v = (offset as f64) as f32 * CONST_STEP_128 + origin + CONST_QUANT_BIAS;
    let v = v * CONST_QUANT_SCALE;
    if v.is_finite() {
        v as i64
    } else {
        i64::MIN
    }
}

/// 地形点表一条记录 dword0 的角坐标 `{X, Y}`（`X=dword0>>23`、
/// `Y=(dword0>>14)&0x1ff`，即 `FUN_6f724e60` 的两个提取窗）。
///
/// 打包按 asm 次序：`ESI=X9<<23 | h14`→`AND 0xff803fff`（清 Y 窗、X 取低 9
/// 位）→`OR Y10<<14`。X9/Y10 为 9 位域 `[0,512)` 时无损；越界＝引擎同形位
/// 混叠（X9 高位丢弃、Y10≥512 的高位串入 X 窗），如实转录不修正。`h14` 只占
/// bits0-13，不入两窗，故此处不带。
pub fn corner_coords(col: u32, row: u32, origin: (f32, f32)) -> [u32; 2] {
    let x9 = quantize_corner_axis(col, origin.0) as u32;
    let y10 = quantize_corner_axis(row, origin.1) as u32;
    let rec0 = ((x9 << 23) & 0xff80_3fff) | (y10 << 14);
    let mask = (1 << CORNER_BITS) - 1;
    [rec0 >> 23, (rec0 >> 14) & mask]
}

// ===== 地图域矩形（[Agile+0x6c..+0x78]） =====

/// 地图域矩形（`UAGILE_DATA` +0x6c/+0x70/+0x74/+0x78，世界坐标）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MapDomainRect {
    /// `[Agile+0x6c]` x_min＝T(Xfirst)。
    pub x_min: f32,
    /// `[Agile+0x70]` y_min＝T(Yfirst)。
    pub y_min: f32,
    /// `[Agile+0x74]` x_max＝T(Xlast)。
    pub x_max: f32,
    /// `[Agile+0x78]` y_max＝T(Ylast)。
    pub y_max: f32,
}

impl MapDomainRect {
    /// 写方甲头段（0x6f02f6b9..0x6f02f6d3）：`first`＝地形点表首记录 dword0 的
    /// `{X, Y}`、`last`＝末记录的。
    pub fn from_corner_coords(first: [u32; 2], last: [u32; 2]) -> Self {
        Self {
            x_min: corner_to_world(first[0]),
            y_min: corner_to_world(first[1]),
            x_max: corner_to_world(last[0]),
            y_max: corner_to_world(last[1]),
        }
    }

    /// 两轴地图域钳制（[`clamp_axis`]）。
    pub fn clamp(&self, target: [f32; 2], margin: f32) -> [f32; 2] {
        [
            clamp_axis(target[0], self.x_min, Some(self.x_max), margin),
            clamp_axis(target[1], self.y_min, Some(self.y_max), margin),
        ]
    }
}

/// 地图域矩形来源的输入面：地形点表的宽、高（tile 数）与 w3e 头部原点
/// （`mapload::W3eTerrain::tail10`＝v>10 的双 float 原点 x/y，E-0249 事实；
/// v≤10 缺席）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TerrainRectInput {
    /// 宽（w3e 头 raw；记录数＝宽×高）。
    pub width: u32,
    /// 高。
    pub height: u32,
    /// 文件原点 (x, y)；缺席＝不可推导。
    pub origin: Option<(f32, f32)>,
}

impl TerrainRectInput {
    /// 原点以位型给（`W3eTerrain::tail10`／会话地形摘要的原样形）。
    pub fn from_bits(width: u32, height: u32, origin: Option<(u32, u32)>) -> Self {
        Self {
            width,
            height,
            origin: origin.map(|(x, y)| (f32::from_bits(x), f32::from_bits(y))),
        }
    }

    /// 地图域矩形（[`rect_of_terrain`]）。
    pub fn rect(&self) -> Option<MapDomainRect> {
        rect_of_terrain(self.width, self.height, self.origin)
    }
}

/// 地形点表→地图域矩形（`FUN_6f724e60` 的首／末记录取法＋写方甲头段）。
///
/// 首记录＝表[0]（行 0 列 0）；末记录＝表[`[mgr+0xe0]`−1]（行 高−1、列 宽−1）。
/// 原点缺席、或宽／高为 0（引擎在零记录表上读 `表[−1]` 越界——产品不伪造）
/// →`None`。
pub fn rect_of_terrain(
    width: u32,
    height: u32,
    origin: Option<(f32, f32)>,
) -> Option<MapDomainRect> {
    let origin = origin?;
    if width == 0 || height == 0 {
        return None;
    }
    Some(MapDomainRect::from_corner_coords(
        corner_coords(0, 0, origin),
        corner_coords(width - 1, height - 1, origin),
    ))
}

// ===== 地图域钳制（FUN_6f02f150） =====

/// `FUN_6f02f150` 单轴（x 轴 0x6f02f177..0x6f02f197；y 轴 0x6f02f1a5..0x6f02f1cd
/// 同构）：`v=(lo>v)?lo:(v>hi?hi:v)`，`hi=soft_sub(hi_max, 余量)`。
///
/// 比较是 COMISS＋JA／CMOVA 正向式：无序（NaN）两支皆不入，原值落回。
/// `hi_max=None`＝上界未供给（产品态）——不做上界比较与软减。
pub fn clamp_axis(v: f32, lo: f32, hi_max: Option<f32>, margin: f32) -> f32 {
    if lo > v {
        return lo;
    }
    if let Some(hi_max) = hi_max {
        let hi = soft_sub(hi_max, margin);
        if v > hi {
            return hi;
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corner_to_world_pinned_bits() {
        // 产物六节推导行：T(0)／T(511) 两端。
        assert_eq!(corner_to_world(0).to_bits(), 0xc700_0000);
        assert_eq!(corner_to_world(511).to_bits(), 0x46ff_0000);
        assert_eq!(corner_to_world(256), 0.0, "T(256)=0");
        assert_eq!(CELL_CORNER_OFFSET_VA, 0x6fbe_de8c);
    }

    #[test]
    fn clamp_axis_comiss_positive_form() {
        let (lo, hi, m) = (-12544.0f32, Some(12032.0f32), 32.0f32);
        assert_eq!(clamp_axis(0.0, lo, hi, m), 0.0);
        assert_eq!(clamp_axis(-20000.0, lo, hi, m), lo);
        assert_eq!(clamp_axis(20000.0, lo, hi, m), 12000.0);
        assert_eq!(clamp_axis(12000.5, lo, hi, m), 12000.0);
        assert!(clamp_axis(f32::NAN, lo, hi, m).is_nan());
        assert_eq!(clamp_axis(f32::NEG_INFINITY, lo, hi, m), lo);
        assert_eq!(clamp_axis(f32::INFINITY, lo, hi, m), 12000.0);
    }

    #[test]
    fn corner_coords_booty_bay_anchors() {
        // E-0249 探针锚：原点 (−12544,−6400) → X9=158／Y10=206。
        assert_eq!(corner_coords(0, 0, (-12544.0, -6400.0)), [158, 206]);
        assert_eq!(corner_coords(1, 0, (-12544.0, -6400.0)), [159, 206]);
        assert_eq!(corner_coords(0, 1, (-12544.0, -6400.0)), [158, 207]);
        assert_eq!(
            rect_of_terrain(1, 1, Some((0.0, 0.0))).map(|r| r.x_min),
            Some(0.0)
        );
    }
}
