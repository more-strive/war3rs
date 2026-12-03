//! M3 数学 / 字符串 / 转换纯函数面（E-0328 §4；入口 VA 取静态摘要 §1 名表；
//! 2026-12-03 M2-W 首发，同日续作窗按真值位级对拍定稿）。
//!
//! 位级对拍口径（`evidence/summaries/e0328-misc-ui-flow-emu.txt` 98 向量，另引查库
//! 命中的 S2R 核 `0x6f053bf0` 十条静态常量真值——E-0250 `e0250j-pathclose-asm.txt`
//! 串表、E-0247 `"0.005"@0x6f9612c0`）：
//! - `Deg2Rad`/`Rad2Deg`：`soft_mul`（`0x3c8efa35`/`0x4265_2ee1`）——7 向量位级一致；
//! - `Acos`：位级转录核 [`motion_angle::soft_acos`]——5 向量位级一致；越界
//!   `|x| > 1.0f` 严格返 `0.0f`（非 NaN）；
//! - `Asin`、`Pow`：门控有证，数值支为**产品近似**（见各自注，偏差由
//!   `battle_misc_ui_flow_e0328` 偏差钉锁住）；
//! - `Atan`＝`soft_atan2(x, 1.0)`、`Tan`＝`soft_div(sin, cos)`——位级一致；
//! - `I2R`＝截断式 [`int_to_f32`]（`FUN_6f053b90`）、`R2I` 向零截断＋饱和；
//! - `S2R`：整数尾数（至多 9 位）→ 截断式 `int_to_f32` → 软乘 `10^exp`——15 向量
//!   位级一致；
//! - `R2SW`：`>= 2^31` 面按 K-3 走 `soft_div(x, 10.0)` 缩放（`R2SW-11`）。

use crate::script_runtime::jass_math::{soft_atan2, soft_cos, soft_sin};
use crate::world_runtime::motion_angle::soft_acos;
use crate::world_runtime::softfloat::{int_to_f32, soft_div, soft_mul, soft_rcp, soft_sub};

/// `Deg2Rad` 系数（`0x6fb5943c = 0x3c8efa35`）。
pub const DEG2RAD: f32 = f32::from_bits(0x3c8e_fa35);
/// `Rad2Deg` 系数（`0x6fb59460 = 0x42652ee1`）。
pub const RAD2DEG: f32 = f32::from_bits(0x4265_2ee1);
/// `Pow` 的 `|x|`/`|y|` 小量门（`0.001`）。
pub const POW_EPS: f32 = 0.001;
/// π/2（`0x3fc90fdb`）。
const HALF_PI: f32 = f32::from_bits(0x3fc9_0fdb);

/// `Deg2Rad(x)`：乘 `0x3c8efa35`。
#[inline]
pub fn deg2rad(x: f32) -> f32 {
    soft_mul(x, DEG2RAD)
}

/// `Rad2Deg(x)`：乘 `0x42652ee1`。
#[inline]
pub fn rad2deg(x: f32) -> f32 {
    soft_mul(x, RAD2DEG)
}

/// `Acos(x)`（`0x6f1d9b90`）：`|x| > 1.0f` 严格返 `0.0f`；否则 [`soft_acos`]。
#[inline]
pub fn acos(x: f32) -> f32 {
    if x.abs() > 1.0 {
        return 0.0;
    }
    soft_acos(x)
}

/// `Asin(x)`（`0x6f1da810`）：`|x| > 1.0f` 严格返 `0.0f`。
///
/// **产品近似（U-M13）**：证据只记「与 `Acos` 共用查表 `0x6f954fd0`＋近 `±1` 尾表
/// `0x6f955fd8`」与 `M-ASIN1..5` 真值，`Asin` 核体的下标变换未转写。本实现取
/// `π/2 − acos(x)`（软减）：`M-ASIN1/4/5` 位级一致；`Asin(0)` 得 `0x34000000`
/// （真值 `0x00000000`）、`Asin(0.5)` 得 `0x3f060a94`（真值 `0x3f060a91`）——偏差钉
/// 锁住，核体增补落位后翻钉。
#[inline]
pub fn asin(x: f32) -> f32 {
    if x.abs() > 1.0 {
        return 0.0;
    }
    soft_sub(HALF_PI, soft_acos(x))
}

/// `Atan(x)`（`0x6f1da8d0` → `0x6f0533c0`）：`soft_atan2(x, 1.0)`。
#[inline]
pub fn atan(x: f32) -> f32 {
    soft_atan2(x, 1.0)
}

/// `Tan(x)`（`0x6f1f8ac0`）：`soft_div(sin, cos)`（`0x6f054150`）。
#[inline]
pub fn tan(x: f32) -> f32 {
    soft_div(soft_sin(x), soft_cos(x))
}

/// `Pow(x, y)`（`0x6f1f1f70`）。
///
/// 有证的门：`|x| < 0.001 && y < 0 → 0.0f`（`M-POW3`）；`|x| >= 0.001 && |y| < 0.001
/// → 1.0f`（`M-POW2`）。
///
/// **产品近似（U-M14）**：非负整 `y` 的快速幂 `0x6f053f90` 与一般实数幂的
/// `exp2(y * log2(x))` 核体均未逐句转录。本实现整数支走软乘平方取幂、其余走 IEEE
/// `powf`：`M-POW1/5` 位级一致；`M-POW4: Pow(9, 0.5)` 得 `0x40400000`，真值
/// `0x403ffffc`——偏差钉锁住，不宣称位级等价。
pub fn pow(x: f32, y: f32) -> f32 {
    if x.abs() < POW_EPS && y < 0.0 {
        return 0.0;
    }
    if x.abs() >= POW_EPS && y.abs() < POW_EPS {
        return 1.0;
    }
    if y >= 0.0 && y.fract() == 0.0 && y <= 1024.0 {
        let mut n = y as u32;
        let mut base = x;
        let mut acc = 1.0f32;
        while n > 0 {
            if n & 1 == 1 {
                acc = soft_mul(acc, base);
            }
            base = soft_mul(base, base);
            n >>= 1;
        }
        return acc;
    }
    x.powf(y)
}

/// `I2R(i)`（`0x6f1e7230` → `0x6f053b90`）：截断式 int32→f32。
#[inline]
pub fn i2r(i: i32) -> f32 {
    int_to_f32(i)
}

/// `R2I(x)`（`0x6f1f2710` → `0x6f052f80`）：向零截断，溢出饱和至 `i32::MAX`/`i32::MIN`。
#[inline]
pub fn r2i(x: f32) -> i32 {
    if x.is_nan() {
        return 0;
    }
    let t = x.trunc();
    if t >= 2147483647.0 {
        i32::MAX
    } else if t <= -2147483648.0 {
        i32::MIN
    } else {
        t as i32
    }
}

/// `SetRandomSeed(seed)`（`0x6f1f6e30` → `0x6f1ae7e0`）的 4 素数状态打包（**K-5**）。
///
/// 返回 `(s0, s1)`：`s0 = seed`；`s1 = ((seed%47)*4 << 24) | ((seed%53)*4 << 16) |
/// ((seed%59)*4 << 8) | ((seed%61)*4)`。`RNG-1..3` 真字节：`Seed(0)` → `(0, 0)`、
/// `Seed(12345)` → `(0x00003039, 0x7cc4385c)`、`Seed(0x7fffffff)` →
/// `(0x7fffffff, 0x5050d8e8)`。
///
/// 仅此打包面有证：其后 `0x6f675fe0` 对 45 组引擎 RNG 流的查表重填（表
/// `0x6f964e48`）未转录，宿主 rand 面不随种子复位（U-M10）。`RNG-1..3` 的首抽
/// `step0`（真字节 `0x16be8aa9`/`0xa04d0406`/`0x7736e4c0`）与
/// [`crate::render::particle2::StormRng`]（E-0322 的 61 词表＋字节单位模数模型）
/// 逐位一致，而与产品 JASS 流 [`crate::script_runtime::jass_rng::JassRng`]（E-0253
/// 转录）全部不符——U-M18（阻塞）。
#[inline]
pub fn set_random_seed(seed: i32) -> (i32, u32) {
    let m47 = (seed % 47) * 4;
    let m53 = (seed % 53) * 4;
    let m59 = (seed % 59) * 4;
    let m61 = (seed % 61) * 4;
    let s1 = (((m47 as u32) & 0xff) << 24)
        | (((m53 as u32) & 0xff) << 16)
        | (((m59 as u32) & 0xff) << 8)
        | ((m61 as u32) & 0xff);
    (seed, s1)
}

/// `StringHash(s)`（`0x6f1f8450`）：null/空串返 `0`；非空走 Storm!590
/// （[`crate::storm::string_hash_storm_590`]：ASCII 大写＋`/`→`\`＋1023 截断＋
/// Jenkins `lookup2`）。
#[inline]
pub fn string_hash(s: &str) -> i32 {
    if s.is_empty() {
        return 0;
    }
    crate::storm::string_hash_storm_590(s.as_bytes()) as i32
}

/// `SubString(src, start, end)`（`0x6f1f8770` → `0x6f0524f0`，**K-2**）。
///
/// - `start`/`end` 截断为有符号 `i16`；`len` 同取 `(i16)len`；`len == 0` 或
///   `(i16)start > (i16)len` → `""`；
/// - `end' = min_i16((i16)end, (i16)len)`；原版未检 `start <= end`——原地写 NUL 哨兵
///   于 `src[end']` 后自 `src[start]` 读至首个 NUL，故 `0 <= end < start <= len` 返回
///   `src[start..len]`（`SUB-4`）；
/// - `start < 0` 原版属越界前读（U-M6）——消费侧安全门返 `""`。
///
/// 串模型限：产品串为 UTF-8 `String`，字节切片落在多字节序列中间时以 U+FFFD
/// 替代（原版按字节原样拷贝）。
pub fn substring(src: &str, start: i32, end: i32) -> String {
    let bytes = src.as_bytes();
    let len16 = bytes.len() as i16;
    let s = start as i16;
    let e = end as i16;
    if len16 == 0 || s > len16 {
        return String::new();
    }
    if s < 0 {
        return String::new();
    }
    let e2 = e.min(len16);
    let begin = s as usize;
    // 哨兵在 `src[e2]`、读取自 `src[start]` 起至首个 NUL：
    // - `e2 >= begin`：NUL 落在读取域内 → 读到 `e2` 止（`e2 == begin` 即空串）；
    // - `e2 < begin`（`start > end`）：NUL 在起点之前，读取越过它一直到串尾。
    let stop = if e2 as i32 >= begin as i32 {
        e2 as usize
    } else {
        bytes.len()
    };
    if begin >= bytes.len() || stop <= begin {
        return String::new();
    }
    String::from_utf8_lossy(&bytes[begin..stop.min(bytes.len())]).into_owned()
}

/// `R2SW(x, width, prec)`（`0x6f1f2760` → `0x6f052fe0`，**K-3**）。
///
/// - 负号独立前置（`-0.0f` 不写负号）；
/// - `|x| >= FLT_MAX`（含无穷）写 `"inf"`/`"-inf"`；
/// - `|x|` 指数域 `>= 0x4f000000`（`>= 2^31`）：反复 `soft_div(x, 10.0f)` 缩放到
///   `int32` 域，整数段后补相应个数的 `'0'`（`R2SW-11: 2^31 → "2147483840.000"`）；
/// - `prec < 0` 启用去尾零且置 `prec = 6`（至少留 1 位小数）；`prec >= 0` 夹上限 9；
/// - 小数段四舍五入（半进），进位时 `int_part += 1; frac -= 10^prec`（`R2SW-6`）；
/// - 整数段按 `max(1, width - prec)` 右对齐（**不减小数点 1 字符**，`R2SW-7`），
///   小数段 `%0*d`。
///
/// 未逐句面（U-M15）：定点化的舍入算术（引擎 f32/整数路径）产品以 f64 实现；
/// 缩放面仅 `R2SW-11` 一向量——缩放次数 > 1、`width > 0` 与补零的先后未取证。
pub fn r2sw(x: f32, width: i32, prec: i32) -> String {
    const FLT_MAX_BITS: u32 = 0x7f7f_ffff;
    const EXP_2P31: u32 = 0x4f00_0000;
    let neg = x.is_sign_negative() && x != 0.0;
    let abs = x.abs();

    if abs.is_infinite() || abs.to_bits() >= FLT_MAX_BITS {
        return if neg {
            "-inf".to_string()
        } else {
            "inf".to_string()
        };
    }

    let (mut prec, strip) = if prec < 0 {
        (6i32, true)
    } else {
        (prec.min(9), false)
    };

    let mut scaled = abs;
    let mut scale_pow = 0usize;
    while scaled.to_bits() & 0x7f80_0000 >= EXP_2P31 {
        scaled = soft_div(scaled, 10.0);
        scale_pow += 1;
    }

    let int_part = scaled.trunc() as i64;
    let frac_x = f64::from(scaled - int_part as f32);
    let pow10 = 10i64.pow(prec as u32);
    let mut frac = (frac_x * 10f64.powi(prec) + 0.5).trunc() as i64;
    let mut int_i = int_part;
    if frac >= pow10 {
        int_i += 1;
        frac -= pow10;
    }

    let mut frac_str = format!("{frac:0width$}", width = prec as usize);
    if strip {
        while frac_str.len() > 1 && frac_str.ends_with('0') {
            frac_str.pop();
        }
        prec = frac_str.len() as i32;
    }

    let int_pad = (width - prec).max(1) as usize;
    let int_str = format!("{int_i}");
    let mut body = if int_str.len() < int_pad {
        format!("{}{}", " ".repeat(int_pad - int_str.len()), int_str)
    } else {
        int_str
    };
    body.push_str(&"0".repeat(scale_pow));
    if !frac_str.is_empty() {
        body.push('.');
        body.push_str(&frac_str);
    }
    if neg {
        format!("-{body}")
    } else {
        body
    }
}

/// `R2S(x)`（`0x6f1f2720`）＝`R2SW(x, 0, 3)`。
#[inline]
pub fn r2s(x: f32) -> String {
    r2sw(x, 0, 3)
}

/// `S2R(s)`（`0x6f1f33f0` → `0x6f053bf0`，**K-4**）。
///
/// - 不跳过前导空白（`S2R(" 12.3") = 0.0`）；可选 `'+'`/`'-'`；遇 `' '`/`';'`/`'\t'`
///   或其他非数字即停（`S2R("12.5;99")`＝`12.500001`）；
/// - 尾数按**整数**累加至多 9 位，小数点后的尾数位每位十进制指数 −1；满 9 位后
///   整数段数字只递增十进制指数（`S2R("1234567899")`＝`123456789 × 10`），小数段
///   数字丢弃；
/// - 定值＝截断式 [`int_to_f32`]（尾数）再软乘 `10^exp`：正指数逐位 `soft_mul(·,
///   10.0)`，负指数 `soft_mul(·, soft_rcp(10^n))`。
///
/// 真值对拍 15 条位级一致：E-0328 `S2R-1..6`（`"123.456"→0x42f6e979`、
/// `"-0.125"→0xbe000000`、`"12.5;99"→0x41480001`、`"1234567899"→0x4e932c05`）与
/// E-0250/E-0247 静态常量（`"0.95"→0x3f733334`、`"0.33"→0x3ea8f5c3`、
/// `"5.5"→0x40b00001`、`"2.5"→0x40200000`、`"0.005"→0x3ba3d70a`）。小数位 > 3 的
/// 缩放取法与「有效位是否跳过前导零」无向量（U-M16）——本实现按累计位数计。
pub fn s2r(s: &str) -> f32 {
    let b = s.as_bytes();
    let mut i = 0usize;
    let mut neg = false;
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
        neg = b[i] == b'-';
        i += 1;
    }
    let mut mantissa: u32 = 0;
    let mut digits = 0u32;
    let mut exp10: i32 = 0;
    let mut seen_dot = false;
    let mut any = false;
    while i < b.len() {
        match b[i] {
            b'0'..=b'9' => {
                any = true;
                if digits < DIGITS_MAX {
                    mantissa = mantissa * 10 + u32::from(b[i] - b'0');
                    if seen_dot {
                        exp10 -= 1;
                    }
                    digits += 1;
                } else if !seen_dot {
                    exp10 += 1;
                }
                i += 1;
            }
            b'.' if !seen_dot => {
                seen_dot = true;
                any = true;
                i += 1;
            }
            _ => break,
        }
    }
    if !any {
        return 0.0;
    }
    let v = scale_pow10(int_to_f32(mantissa as i32), exp10);
    if neg {
        -v
    } else {
        v
    }
}

/// 尾数累计上限／`10^n` 的 `int32` 可精确容纳最大幂位数。
const DIGITS_MAX: u32 = 9;

/// `v × 10^exp10`（软浮点）：正指数逐位软乘 10；负指数按至多 [`DIGITS_MAX`] 位一段
/// 取 `soft_rcp(int_to_f32(10^n))` 软乘。
fn scale_pow10(v: f32, exp10: i32) -> f32 {
    if exp10 >= 0 {
        let mut r = v;
        for _ in 0..exp10 {
            r = soft_mul(r, 10.0);
        }
        r
    } else {
        let mut n = (-exp10) as u32;
        let mut r = v;
        while n > 0 {
            let step = n.min(DIGITS_MAX);
            r = soft_mul(r, soft_rcp(int_to_f32(10i32.pow(step))));
            n -= step;
        }
        r
    }
}

/// `I2S(i)`（`0x6f1e7250`）：`sprintf("%d")`。
#[inline]
pub fn i2s(i: i32) -> String {
    i.to_string()
}

/// `S2I(s)`（`0x6f1f3390`）：null/空返 `0`，否则 `MSVCR120.dll!atoi` 语义——前导
/// 空白（C `isspace` 集）＋可选符号＋十进制数字。
///
/// 溢出面无向量（U-M16）：`atoi` 溢出行为未取证，产品钳至 `i32` 域。
pub fn s2i(s: &str) -> i32 {
    let b = s.as_bytes();
    let mut i = 0usize;
    while i < b.len() && matches!(b[i], b' ' | b'\t' | b'\n' | 0x0B | 0x0C | b'\r') {
        i += 1;
    }
    let mut neg = false;
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
        neg = b[i] == b'-';
        i += 1;
    }
    let mut v: i64 = 0;
    let mut any = false;
    while i < b.len() && b[i].is_ascii_digit() {
        any = true;
        v = (v * 10 + i64::from(b[i] - b'0')).clamp(i64::from(i32::MIN), i64::from(i32::MAX));
        i += 1;
    }
    if !any {
        return 0;
    }
    (if neg { -v } else { v }) as i32
}

/// `StringLength(s)`（`0x6f1f8490` → Storm.dll!#506）：字节长。
#[inline]
pub fn string_length(s: &str) -> i32 {
    s.len() as i32
}

/// `StringCase(s, upper)`（`0x6f1f83e0`）：ASCII 大小写折叠（`_strupr`/`_strlwr`，
/// `"C"` locale），上限 1023 字节（`0x400` 栈缓冲）。
pub fn string_case(s: &str, upper: bool) -> String {
    let bytes = s.as_bytes();
    let n = bytes.len().min(0x3ff);
    let mut out = Vec::with_capacity(n);
    for &b in &bytes[..n] {
        out.push(if upper {
            b.to_ascii_uppercase()
        } else {
            b.to_ascii_lowercase()
        });
    }
    String::from_utf8_lossy(&out).into_owned()
}
