//! E-0236⑤ + E-0224② CGxFont 度量面：请求高 → 像素高 → ascender 像素与 em 比。
//!
//! 证据（`docs/evidence/e0236.md` 事实⑤ + `docs/evidence/e0224.md` 事实②，
//! 本模块纯消费，零新取证）：
//! - **`FUN_6f0e1200` 度量初始化**（E-0224② 全伪码 + E-0236⑤ 汇编窗
//!   `0x6f0e1311..0x6f0e1336`）：`+0x1c0=max(+0x1bc 请求高, 2.0/DAT_6fbbd358)`；
//!   `+0xa4=min(round(+0x1c0), 0x20=32)`；OUTLINE 位（`+0x1b8&1`）→
//!   `+0xa8=+0xa4−2`；**`+0x1b0 ← +0xa4`**（da870/db5c0 分母即此）。
//! - **`+0x1b4` 定谳**（E-0236⑤）：`CALL 6f0d0430`（=±1.0 符号原语，返回走 x87
//!   st0）→ `FMUL float[0x6f950d88]`（**0.5f** 钉值）→ `FADD` → `FSTP` →
//!   `FUN_6f7712e0`（=`__ftol2`，E-0234g）→ `MOV [EDI+0x1b4],EAX`
//!   ——**+0x1b4 = ascender 比例 × 像素高 的半元（±0.5）取整整数**；伪码
//!   「返回值丢弃」＝x87 栈伪影。
//! - **`+0x1c4` 比例源**（E-0224②）：`*(ushort*)(*(face+0x58)+0xc) /
//!   *(ushort*)(face+0x44)`——FT 尺寸/unitsPerEm 比；`face=FUN_6f0e1bb0()`＝
//!   `CGxFont+0x24`，ascender@+0x46/descender@+0x48 短直读（E-0150 事实③）。
//!   [`FaceAspect`] 承载该两字段（units_per_em=+0x44、ascender=+0x46）。
//!
//! 消费边界：`+0x1b4` 的**布局消费端**未证（da870 推进链分母是 `+0x1b0`，
//! E-0224③）——本模块只产度量值，不改竖向锚（[`crate::render::frameui`] 的
//! 首基线仍按 E-0224① `−行高` 等价形）。

/// CGxFont+0x1c0：请求高（`max(请求, 2.0/Y缩放)` 落点）。
pub const CGX_REQUEST_HEIGHT_OFF: u32 = 0x1c0;

/// CGxFont+0xa4：像素高（`min(round(+0x1c0), 32)`）。
pub const CGX_PIXEL_HEIGHT_OFF: u32 = 0xa4;

/// CGxFont+0x1b0：像素高副本（推进链分母）。
pub const CGX_PIXEL_HEIGHT_MIRROR_OFF: u32 = 0x1b0;

/// CGxFont+0x1b4：ascender 像素（半元取整整数）。
pub const CGX_ASCENDER_PX_OFF: u32 = 0x1b4;

/// CGxFont+0x1c4：em 比（`size ascender / unitsPerEm`）。
pub const CGX_EM_RATIO_OFF: u32 = 0x1c4;

/// CGxFont+0xa8：OUTLINE 面高（`+0xa4−2`）。
pub const CGX_OUTLINE_HEIGHT_OFF: u32 = 0xa8;

/// CGxFont+0x1b8：度量旗标（bit0=OUTLINE）。
pub const CGX_FLAGS_OFF: u32 = 0x1b8;

/// 像素高上限（`0x20`=32，E-0224② 钳位）。
pub const CGX_HEIGHT_CAP: u16 = 0x20;

/// OUTLINE 面内缩（`+0xa8=+0xa4−2`）。
pub const CGX_OUTLINE_INSET: u16 = 2;

/// face unitsPerEm 字段（E-0150 事实③ 直读字段）。
pub const FACE_UNITS_PER_EM_OFF: u32 = 0x44;

/// face ascender 字段。
pub const FACE_ASCENDER_OFF: u32 = 0x46;

/// 半元取整常数（`0x6f950d88`=0.5f，E-0236⑤ 钉值）。
pub const HALF_UNIT_ROUND: f32 = 0.5;

/// 字号像素链：请求高 → `max(请求, 2.0/Y缩放)` → round → `min(…, 32)`。
///
/// `request_px`=已折算像素的请求高（FDF 相对值→像素为装载期工程换算，E-0224 未
/// 决 b 已由 E-0236② 收窄至 +0x30 写方、相对值换算仍属工程承载）。`.max(1.0)` 为
/// u16 承载护栏（原版链下限 ≥2）。
pub fn pixel_height_e0236(request_px: f32, y_scale: f32) -> u16 {
    let floored = request_px.max(2.0 / y_scale);
    floored.round().min(CGX_HEIGHT_CAP as f32).max(1.0) as u16
}

/// 半元（±0.5）取整：正域 `+0.5` 后截断、负域 `−0.5` 后截断（away from zero）。
///
/// E-0236⑤ 形：`sign(x)×0.5 + value` 后 `__ftol2`（向零截断）——`FUN_6f0d0430`＝
/// ±1.0 符号原语，乘 `0.5f` 即半元项。
pub fn round_half_away(v: f32) -> i32 {
    let half = if v < 0.0 {
        -HALF_UNIT_ROUND
    } else {
        HALF_UNIT_ROUND
    };
    (v + half) as i32
}

/// face 度量两字段（unitsPerEm/ascender，E-0150 事实③ 字段面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FaceAspect {
    /// `units_per_EM`（face+0x44）。
    pub units_per_em: u16,
    /// `ascender`（face+0x46；字体单位）。
    pub ascender_units: i16,
}

/// em 比（`+0x1c4` 形）：`ascender / units_per_EM`（unitsPerEm=0 → 0.0，防除零）。
pub fn em_ratio(aspect: FaceAspect) -> f32 {
    if aspect.units_per_em == 0 {
        0.0
    } else {
        aspect.ascender_units as f32 / aspect.units_per_em as f32
    }
}

/// CGxFont 度量面（`FUN_6f0e1200` 定谳字段的可执行形）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CgxFontMetrics {
    /// 请求高（像素，未钳）。
    pub request_px: f32,
    /// `+0xa4`＝`+0x1b0`：像素高（≤32）。
    pub pixel_height: u16,
    /// `+0x1b4`：ascender 像素（半元取整；无 face 度量时 0）。
    pub ascender_px: i32,
    /// `+0x1c4`：em 比（无 face 度量时 0）。
    pub em_ratio: f32,
    /// `+0xa8`：OUTLINE 面高（仅 OUTLINE 位置位）。
    pub outline_height: Option<u16>,
}

/// 度量初始化（E-0236⑤/E-0224② 链：请求高→像素高→ascender/em 比→OUTLINE 面）。
///
/// `outline`=FRAME 型 `FrameFont` 第三串 `"OUTLINE"` 词命中（E-0224②
/// `FUN_6f0727e0` 词扫描 → `+0x1b8` bit0）；`aspect`=`None` 表示 face 度量未供给
/// （不猜 ascender）。
pub fn cgxfont_metrics_e0236(
    request_px: f32,
    y_scale: f32,
    outline: bool,
    aspect: Option<FaceAspect>,
) -> CgxFontMetrics {
    let pixel_height = pixel_height_e0236(request_px, y_scale);
    let ratio = aspect.map(em_ratio).unwrap_or(0.0);
    CgxFontMetrics {
        request_px,
        pixel_height,
        ascender_px: round_half_away(ratio * pixel_height as f32),
        em_ratio: ratio,
        outline_height: if outline {
            Some(pixel_height.saturating_sub(CGX_OUTLINE_INSET))
        } else {
            None
        },
    }
}
