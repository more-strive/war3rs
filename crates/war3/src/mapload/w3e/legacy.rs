//! war3map.w3e 旧版 tile（v3..v10）记录级解码族（E-0300 增补十九 §A/§F 契约 SD-EV-1
//! 消费，W3ELEG-W，2026-12-10）。
//!
//! 证据锚：`FUN_6f7438d0`（v<11 tile 读体，143 条；raw
//! `out-20261113023843-e0212d15d-w3e-tilefields-rj0d.json`）＋`FUN_6f733490`
//! （主循环：宽高读→w−1/h−1→逐 tile〔模板 `FUN_6f72b110`＋读体＋rec[1] 低 18 位
//! 线性 idx 打包 @`0x6f733573`..82＋byte8 低半字节按 `[+0xf0]` 钳制
//! @`0x6f73362c`..40〕→28B 记录步长 0x1c 存储；raw
//! `out-20261113022611-e0212d15c-w3e-readers-lni3.json`）＋`FUN_6f7712e0`
//! （float→int 低双字）。权威面＝`docs/evidence/e0300.md` 增补十九 §A/§C/§F；
//! 验收向量＝`evidence/summaries/e0300-splat-defer-ev.txt` B1–B8（136/136 PASS，
//! LF sha256 `eae15f95…61805`；执行台＝真 `FUN_6f733490` 字节，独立模型＝探针
//! `model_tile_old`，双跑同哈希）。步长定谳表：ver 3..10 → 23/27/31/31/31/21/21/13 B。
//!
//! 机械转录说明：①Ghidra 伪码折叠未显示 v<8 三浮点打包的常量施加站（x87 折叠），
//! 公式与常量钉（`0x6fa5954c`/`0x6f952108`/`0x6fa59544`/`0x6f9618b0`）以增补十九
//! §A＋执行台 B5 真字节为准；每步单精度＝执行台模型验证口径（伪码 `in_XMM0`＝
//! SSE 输入域）。②byte14/15：模板 `FUN_6f72b110` 未写（伪码级），执行台观测 0
//! （unicorn 零初始化栈页）——产品取 0（U-LG1，证据面无读站，消费方禁读）。
//!
//! UNPROVEN 边界：v6/v9 步长由 §A 定谳表分支构成推出（摘要 B2 未单列，U-LG4）；
//! `FUN_6f7712e0` 的 [2^31,2^63) 带低双字行为沿伪码 i64 读法承载（该带无执行台
//! 向量，U-LG2）；旧版真图语料缺席（六图恒 v11，E-0212 刀15），运行期真图对拍归
//! 他机。本族不接线安装档 SLK／旧图原点／GPU／对局宿主（SD-EV-2/3 归渲染窗）；
//! v≥0xb 归 v11 径（`FUN_6f743820`/v7B 读法），入口显式拒绝。

use super::super::fmt::{FmtCursor, MapFmtError};
use super::{parse_w3e_terrain, W3eTerrain, W3E_VERSION_MAX};

/// 28B 角记录步长（`FUN_6f733490` 存储步长 0x1c；数组头 `[terrain+0xe0]` 计数
/// /`[+0xe4]` 数据——合成流执行台既档）。
pub const W3E_RECORD_SIZE: usize = 28;

/// 旧版 tile 流步长（增补十九 §A 定谳表）：ver 3..10 → 23/27/31/31/31/21/21/13 B。
///
/// 分支构成＝flag（v<10 读 u32 低字节参与、v≥10 读 u8）＋byte9 混入源（同版型）
/// ＋rec[0]（v<8：3×f32=12B；v≥8：u32+u16=6B）＋byte10 三字节（lo/hi/b9hi）恒 3B
/// ＋word12（v4..v9：4B 槽取低 word；v10：2B 直读；v3 不读）＋行号 f32（仅 v5..7，
/// 门＝`ver−5U < 3`）。
pub fn legacy_tile_stride(ver: u32) -> Option<usize> {
    if !(3..=10).contains(&ver) {
        return None;
    }
    let mut s = if ver < 10 { 4 + 4 } else { 1 + 1 };
    s += if ver < 8 { 12 } else { 6 };
    s += 3;
    if ver >= 4 {
        s += if ver == 10 { 2 } else { 4 };
    }
    if (5..8).contains(&ver) {
        s += 4;
    }
    Some(s)
}

/// 旧版解码显式错误面（fmt 单源错误的 w3e 旧版域包装；CONVENTIONS §4.2 域前缀）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum W3eLegacyError {
    /// 头段错误（魔法/版本门/头域——[`MapFmtError`] 单源透传）。
    Header(MapFmtError),
    /// 非 v<11 版本（引擎按版本分流 tile 读体：v<0xb→`FUN_6f7438d0`；
    /// v≥0xb→`FUN_6f743820` v11 径——旧版入口显式拒绝，v11 字节行为不变）。
    NotLegacyVersion { got: u32 },
    /// 旧版 tile 簇截断（引擎原语此处为软缺省不消费不写入；产品严格面沿 v11 例升错误）。
    TileTruncated { need: usize, at: usize, len: usize },
}

impl core::fmt::Display for W3eLegacyError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            W3eLegacyError::Header(e) => write!(f, "w3e 头段：{e}"),
            W3eLegacyError::NotLegacyVersion { got } => write!(
                f,
                "w3e 版本 {got} 非 v<11（v≥0xb 归 v11 径 FUN_6f743820，旧版入口拒绝）"
            ),
            W3eLegacyError::TileTruncated { need, at, len } => write!(
                f,
                "旧版 tile 簇截断 @ {at}：需 {need}B，仅余 {}B",
                len.saturating_sub(*at)
            ),
        }
    }
}

impl std::error::Error for W3eLegacyError {}

/// 旧版 tile 解码产物＝28B 角记录（`FUN_6f7438d0` 读体＋`FUN_6f733490` 主循环两步
/// 后终值；B5 验收字段面 rec0/rec1/byte8/byte9/byte10/word12＋模板常数面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct W3eTileLegacy {
    /// rec[0x00]：v<8 三浮点打包；v≥8 流 u32 直写（`FUN_6f04d490(in_EDX)`）。
    pub rec0: u32,
    /// rec[0x04]：v≥8 `(i16 符号扩展)<<18`；v<8 模板 0x80000000（v5..7 加行号
    /// `trunc((f+2048)·4)<<18`）；主循环低 18 位打线性 idx（全版本）。
    pub rec1: u32,
    /// rec[0x08]：`0xEF ^ ((0xEF ^ flag_byte) & 0xF)`（xor 自逆 ⇒ `0xE0|(flag&0xF)`）
    /// 经主循环钳制后值。
    pub byte8: u8,
    /// rec[0x09]：`((0 ^ b9src) & 0x1F) | ((b9hi << 5) & 0xFF)`（`0x6f743935/39/a1f`）。
    pub byte9: u8,
    /// rec[0x0a]：`(hi<<4)|(lo&0xF)` 直写（`0x6f743a10`；模板 0xF0 被覆盖）。
    pub byte10: u8,
    /// rec[0x0c..0x0e]：v4..v9 流 u32 槽低 word；v10 流 word 直读；v3 模板 0
    /// （B7：v10 位 0 可为 1——流值全保留含 byte13）。
    pub word12: u16,
}

impl W3eTileLegacy {
    /// 28B 记录模板（`FUN_6f72b110`：rec0=0x80402000／rec1=0x80000000／rec[8]=0xEF
    /// ／rec[9]=0／rec[10]=0xF0／rec[11]=0／rec[12..14]=0／rec[16]=rec[20]=0.0f
    /// ／rec[24]=1.0f）。
    pub const TEMPLATE: Self = Self {
        rec0: 0x80402000,
        rec1: 0x80000000,
        byte8: 0xEF,
        byte9: 0x00,
        byte10: 0xF0,
        word12: 0x0000,
    };

    /// rec[0x0b]（模板 0；读体与主循环零写站）。
    pub fn byte11(&self) -> u8 {
        0
    }

    /// rec[0x0d]＝word[0xc] 高字节（B5 对拍：v≥4=流值高字节；v3=模板 0）。
    pub fn byte13(&self) -> u8 {
        (self.word12 >> 8) as u8
    }

    /// rec[0x0e]/rec[0x0f]：模板未写＋执行台观测 0（U-LG1；证据面无读站，消费方禁读）。
    pub fn bytes14_15(&self) -> [u8; 2] {
        [0; 2]
    }

    /// rec[0x10] 模板 0.0f 位型（`FUN_6f72b110` qword 清零半）。
    pub fn rec16_bits(&self) -> u32 {
        0
    }

    /// rec[0x14] 模板 0.0f 位型（同上）。
    pub fn rec20_bits(&self) -> u32 {
        0
    }

    /// rec[0x18] 模板 1.0f 位型 0x3F800000（`param_1[6]`）。
    pub fn rec24_bits(&self) -> u32 {
        0x3F800000
    }

    /// 钳制后 tile nibble（byte8 低半字节；`FUN_6f719fa0` 可建判定等消费域读法）。
    pub fn tile_nibble(&self) -> u8 {
        self.byte8 & 0xF
    }

    /// 28B 记录镜像（`FUN_6f733490` 存储步长 0x1c 布局；byte14/15=0 承载见
    /// [`Self::bytes14_15`] 注记）。
    pub fn record_bytes(&self) -> [u8; 28] {
        let mut r = [0u8; W3E_RECORD_SIZE];
        r[0..4].copy_from_slice(&self.rec0.to_le_bytes());
        r[4..8].copy_from_slice(&self.rec1.to_le_bytes());
        r[8] = self.byte8;
        r[9] = self.byte9;
        r[10] = self.byte10;
        // r[11] 模板 0
        r[12..14].copy_from_slice(&self.word12.to_le_bytes());
        // r[14..16] 见 bytes14_15 注记
        // r[16..24] 模板 0.0f×2；r[24..28] 模板 1.0f
        r[24..28].copy_from_slice(&self.rec24_bits().to_le_bytes());
        r
    }
}

/// 主循环线性 idx 打包（`FUN_6f733490` @`0x6f733573`..82，全版本）：已证独立步骤。
///
/// `rec[1] = (rec[1] & 0xFFFC0000) | idx`——idx＝流序线性计数（引擎 uint 循环计数，
/// 本入口以 u32 承载）；行/列映射=消费端问题（E-0212 刀15 UNPROVEN）不在本步。
pub fn pack_linear_index(rec1: u32, idx: u32) -> u32 {
    (rec1 & 0xFFFC_0000) | idx
}

/// 主循环 tileset 钳制（@`0x6f73362c`..40）：已证独立步骤。
///
/// 上界 `≤` 低半字节 → 清低半字节（`byte8 &= 0xF0`）；上界＝`[terrain+0xf0]`
/// 地面 tileset 条目计数（增补十九 §C：自定义图=流 id 数、字母图=Terrain.slk
/// 该字母行数）——本入口以显式输入承载。
pub fn clamp_tile_nibble(byte8: u8, tileset_count: u32) -> u8 {
    if tileset_count <= (byte8 & 0xF) as u32 {
        byte8 & 0xF0
    } else {
        byte8
    }
}

/// `FUN_6f7712e0` 低双字语义转录（raw d15d 伪码；调用方取返回值低 32 位）。
///
/// 非有限 ∨ 出 ±2^63 门（上界开 `<`、下界闭 `≥`）→ 低双字 0x80000000；域内 →
/// 向零截断取 i64 低双字。与 crate 单源 `math::cvtt::cvttss2si_i32`（32 位 cvt
/// 语义）在 [2^31,2^63) 带不同——逐 FUN_ 转录不合并（CONVENTIONS §4.1 同例；
/// 该带无执行台向量，U-LG2）。
fn engine_f32_to_i32(v: f32) -> i32 {
    if !v.is_finite() {
        return i32::MIN;
    }
    let t = v.trunc();
    // 引擎门：(double)t < 2^63 && (double)t >= -2^63（2^63 在 f32 精确可表）。
    if !(t >= -9223372036854775808.0 && t < 9223372036854775808.0) {
        return i32::MIN;
    }
    (t as i64) as i32
}

/// `FUN_6f7438d0` 读体转录：从游标读该版本字段并落模板记录（不含主循环两步）。
fn read_legacy_tile_fields(
    ver: u32,
    c: &mut FmtCursor,
    base: usize,
    len: usize,
) -> Result<W3eTileLegacy, W3eLegacyError> {
    /// 结构必需读：软缺省升显式错误（绝对偏移=base+游标位；沿 v11 例）。
    macro_rules! need {
        ($read:expr, $need:expr) => {
            $read.ok_or(W3eLegacyError::TileTruncated {
                need: $need,
                at: base + c.position(),
                len,
            })?
        };
    }
    let mut rec = W3eTileLegacy::TEMPLATE;
    // flag＋byte9 混入源（v<10 读 u32 低字节参与、v≥10 读 u8；0x6f7438e0 版本分读）。
    let flag_byte = if ver < 10 {
        need!(c.u32(), 4) as u8
    } else {
        need!(c.u8(), 1)
    };
    let b9src = if ver < 10 {
        need!(c.u32(), 4) as u8
    } else {
        need!(c.u8(), 1)
    };
    rec.byte8 = rec.byte8 ^ ((rec.byte8 ^ flag_byte) & 0xF); // 0x6f743902 xor 自逆
    let mixed = rec.byte9 ^ b9src; // local_6（全字节 xor，0x6f743939）
    rec.byte9 = rec.byte9 ^ (mixed & 0x1F); // 0x6f743935 形
                                            // rec[0]/rec[1]：v<8 三浮点打包；v≥8 u32 直写＋u16 符号扩展 <<18。
    if ver < 8 {
        let f1 = f32::from_bits(need!(c.u32(), 4));
        let f2 = f32::from_bits(need!(c.u32(), 4));
        let f3 = f32::from_bits(need!(c.u32(), 4));
        let e1 = engine_f32_to_i32((f1 + 32768.0) * (1.0 / 128.0));
        let e2 = engine_f32_to_i32((f2 + 32768.0) * (1.0 / 128.0));
        let e3 = engine_f32_to_i32((f3 + 2048.0) * 4.0);
        rec.rec0 = ((((e1 as u32) << 9) | (e2 as u32)) << 14) | (e3 as u32);
    } else {
        rec.rec0 = need!(c.u32(), 4); // 0x6f7439d7 直写 rec[0]
        let s16 = need!(c.u16(), 2) as i16;
        rec.rec1 = (i32::from(s16) << 18) as u32;
    }
    // byte10 三字节（lo/hi/b9hi）＋byte9 高位或入。
    let b10_lo = need!(c.u8(), 1);
    let b10_hi = need!(c.u8(), 1);
    let b9_hi = need!(c.u8(), 1);
    rec.byte10 = (((b10_hi as u32) << 4 | (b10_lo as u32 & 0xF)) & 0xFF) as u8; // 0x6f743a10
    rec.byte9 = (rec.byte9 & 0x1F) | (((b9_hi as u32) << 5 & 0xFF) as u8); // 0x6f743a1f
                                                                           // word12：v4..v9 u32 槽取低 word（流值全保留含 byte13）；v10 word 直读。
    if ver >= 4 {
        rec.word12 = if ver < 10 {
            (need!(c.u32(), 4) & 0xFFFF) as u16
        } else {
            need!(c.u16(), 2)
        };
    }
    // 行号 f32（仅 v5..7；门＝ver−5U < 3）：`trunc((f+2048)·4)<<18` 或入 rec[1] 低 18 位。
    if (5..8).contains(&ver) {
        let fv = f32::from_bits(need!(c.u32(), 4));
        let ev = engine_f32_to_i32((fv + 2048.0) * 4.0);
        rec.rec1 = ((ev as u32) << 18) | (rec.rec1 & 0x3_FFFF);
    }
    Ok(rec)
}

/// 旧版 tile 全解析入口（SD-EV-1：`parse_w3e_terrain` 头语义单源复用＋
/// `FUN_6f7438d0`/主循环读序转录）。
///
/// `tileset_count`＝钳制上界显式输入（引擎 `[terrain+0xf0]` 地面 tileset 条目
/// 计数；增补十九 §C）。v≥0xb 显式拒绝（v11 字节行为归既有 v11 径不变）。
/// tile 簇截断为产品严格面（引擎原语软缺省沿 fmt 注记升错误）。流序线性 idx
/// ＝记录序（行/列映射=消费端问题，不在本族）。
pub fn parse_w3e_terrain_legacy(
    buf: &[u8],
    tileset_count: u32,
) -> Result<W3eTerrainLegacy, W3eLegacyError> {
    let head = parse_w3e_terrain(buf).map_err(W3eLegacyError::Header)?;
    if head.version >= W3E_VERSION_MAX {
        return Err(W3eLegacyError::NotLegacyVersion { got: head.version });
    }
    let stride = legacy_tile_stride(head.version)
        .expect("引擎版本门 [3,11] 内且 <0xb ⇒ [3,10] 步长表必有值");
    let base = head.tiles_offset;
    let mut c = FmtCursor::new(&buf[base..]);
    let total = head.width as usize * head.height as usize;
    let mut tiles = Vec::new();
    tiles.reserve(total);
    for i in 0..total {
        let mut rec = read_legacy_tile_fields(head.version, &mut c, base, buf.len())?;
        // 主循环两步（已证独立步骤）：线性 idx 打包 → tileset 钳制。
        rec.rec1 = pack_linear_index(rec.rec1, i as u32);
        rec.byte8 = clamp_tile_nibble(rec.byte8, tileset_count);
        tiles.push(rec);
    }
    Ok(W3eTerrainLegacy {
        consumed: base + c.position(),
        head,
        tileset_count,
        tiles,
    })
}

/// 旧版解析产物（头段单源透传＋28B 记录簇）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct W3eTerrainLegacy {
    /// 头段解析产物（[`parse_w3e_terrain`] 单源复用；v<11 其 `tiles` 恒空）。
    pub head: W3eTerrain,
    /// 钳制上界（显式输入承载＝引擎 `[terrain+0xf0]` 地面 tileset 条目计数）。
    pub tileset_count: u32,
    /// w×h 个 28B 角记录（主循环 idx 打包＋钳制后终值；序＝流序线性 idx）。
    pub tiles: Vec<W3eTileLegacy>,
    /// 头+簇消费字节数（良构流＝tiles_offset＋步长×w×h；head.consumed＝tiles_offset）。
    pub consumed: usize,
}

impl W3eTerrainLegacy {
    /// 旧版尺寸等式（v11 等式的步长对应面）：tiles_offset＋步长(ver)×w×h == consumed。
    pub fn legacy_size_equation(&self) -> bool {
        match legacy_tile_stride(self.head.version) {
            Some(s) => {
                self.head.tiles_offset + s * self.head.width as usize * self.head.height as usize
                    == self.consumed
            }
            None => false,
        }
    }
}
