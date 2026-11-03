//! 确定性 RNG 域——脚本随机数的唯一种子流（原版 1.26 parity）。
//!
//! 第 2.2 刀以 splitmix64 占位修复 R1O 死循环（燃料探针实证 749 万次调用，
//! w3cli e2e 第二波挂起根因）；第 2.2b 刀按 **ADR-0007** 换成原版算法
//! 逐位复刻（逆向自 game.dll v1.26.0.6401，与语料同版；独立重实现对拍
//! 真机金标准通过）。真图 GetRandomInt×108 / GetRandomReal×68 调用点。
//!
//! 算法（ADR-0007「定案的算法」节，规格以 ADR 为准）：
//! - 状态 = `seed_bits`（四字节 b3..b0 打包）+ `current`（u32 加法累加器）；
//! - 步进：四字节各减固定步长（4/12/24/28，负回卷 +184/+200/+212/+216，
//!   字节周期 47/53/59/61 全素数，**原始流总周期 lcm = 8,974,009**——
//!   parity 意味继承，不做「改良」）；各结果作字节偏移查 256B 常数表
//!   （非对齐读），旋转异或混合后累加；
//! - `SetRandomSeed(s)`：位域播种（s%{61,59,53} 与 (s/47)·17+s 各占 6bit
//!   ×4 错位）后**立即步进一次**；
//! - `GetRandomInt(lo,hi)`：lo==hi→lo；span=|hi−lo|；
//!   lo + (u64(raw)·(span+1) >> 32)——乘法移位取高字，**lo>hi 不交换**
//!   （返回可越 hi——原版语义，2.2b 修正旧「交换」假设档）；
//! - `GetRandomReal(lo,hi)`：|lo−hi| < 1.09e-4 → lo；u ∈ [0,1) 取尾数位；
//!   lo + |hi−lo|·u。当前为 IEEE f32 近似档（原版 soft-float 截断/次正规
//!   清零的位差 ≤ ulp 级，bit-exact 三件套 4.3 前按需补——ADR-0007 决策 3）。
//!
//! 常数表即 ADR-0007 附录 A（256 字节恰 64×u32；PyJASSPrng 仓库尾部的
//! 13 字节 ASCII 署名不属于游戏数据，已剔除）。索引上界 248 → 读取至多
//! 偏移 252，永不出界。
//!
//! 确定性纪律不变：同脚本同结果；对局级种子同步走 SetRandomSeed（宿主
//! 将来把 w3replay 头 0x1E 块的种子喂进来——ADR-0007 决策 4；RNG 状态
//! 属初始化参数，不进逐 tick 世界哈希，与 VM 其余容器状态同等待遇）。

use crate::value::Value;
use crate::ExecError;

/// 默认种子（固定 = 确定性；取旧 splitmix64 占位常数低 32 位当血缘，
/// 值本身无意义——任意固定 u32 皆可）
const DEFAULT_SEED: u32 = 0x7F4A_7C15;

/// game.dll v1.26.0.6401 常数表（ADR-0007 附录 A；按字节偏移非对齐读取）
const TABLE: [u8; 256] = [
    0x8e, 0x14, 0x27, 0x99, 0xfd, 0xaa, 0xc7, 0x08, 0xd5, 0xe6, 0x3e, 0x1f, 0xf6, 0xbb, 0x55, 0xda,
    0x75, 0xa0, 0x4a, 0x6a, 0xe8, 0xbd, 0x97, 0xff, 0xde, 0x9b, 0xbc, 0x9f, 0x81, 0x8a, 0xa1, 0x46,
    0x6e, 0x0b, 0xe3, 0x63, 0x76, 0x7a, 0x6c, 0x5d, 0x88, 0xd3, 0x69, 0xca, 0xc3, 0x47, 0xb9, 0x25,
    0x83, 0xab, 0xa2, 0x3f, 0xa6, 0x41, 0x7c, 0xba, 0xe5, 0xac, 0x95, 0x01, 0x7e, 0xcf, 0x09, 0xc1,
    0xd9, 0x62, 0x70, 0x71, 0x8d, 0xdb, 0x05, 0x02, 0x24, 0x87, 0xef, 0x54, 0xc6, 0xd4, 0x37, 0x30,
    0xd0, 0x1b, 0xcb, 0x7b, 0xb8, 0xe4, 0xd8, 0xec, 0x49, 0xce, 0xad, 0xdc, 0x13, 0xa9, 0x94, 0xc4,
    0x8f, 0x39, 0xae, 0x0d, 0x18, 0x52, 0xdd, 0x0e, 0x78, 0xfa, 0xf5, 0x85, 0x58, 0xd2, 0xaf, 0x6d,
    0xa4, 0xb2, 0x53, 0x3b, 0x51, 0xa5, 0x50, 0xbe, 0xfc, 0x2d, 0xf4, 0x11, 0x48, 0x98, 0x16, 0xf1,
    0x86, 0xdf, 0x3d, 0x66, 0x5e, 0x44, 0x2e, 0x2f, 0x36, 0x07, 0x6b, 0x17, 0x8b, 0x29, 0x4c, 0xb6,
    0xe2, 0x89, 0x5f, 0xe7, 0xcd, 0xa7, 0x21, 0xe1, 0x4d, 0xc9, 0x65, 0xed, 0xfe, 0xee, 0x9c, 0x23,
    0x33, 0x7d, 0xb7, 0x04, 0x9e, 0x9a, 0x2a, 0x40, 0xb3, 0x10, 0x5b, 0xf3, 0x82, 0x77, 0x1c, 0x92,
    0x20, 0x4e, 0x1e, 0x57, 0x22, 0x72, 0x06, 0x8c, 0x67, 0x2c, 0x73, 0xfb, 0x59, 0xc2, 0x0a, 0xbf,
    0x79, 0x5c, 0xf9, 0x0c, 0x28, 0x1a, 0x12, 0x68, 0x74, 0x34, 0x19, 0x42, 0xb1, 0xc0, 0x84, 0xf8,
    0x38, 0xf0, 0x15, 0x9d, 0x60, 0xf2, 0x3a, 0x6f, 0xb4, 0x90, 0xeb, 0x91, 0x1d, 0x7f, 0x35, 0x61,
    0x5a, 0x32, 0x03, 0x56, 0xa3, 0xc5, 0x2b, 0x93, 0x80, 0x0f, 0x4b, 0x43, 0xf7, 0xa8, 0xe0, 0x3c,
    0x96, 0xd1, 0x64, 0x26, 0xd7, 0x45, 0xcc, 0x4f, 0xc8, 0xb0, 0xe9, 0xb5, 0x00, 0xd6, 0x31, 0xea,
];

/// 字节计数器递减：b < k 则回卷加 wrap（各字节周期 47/53/59/61，素数）
#[inline]
fn dec(b: u8, k: u8, wrap: u8) -> u8 {
    if b < k {
        b + wrap
    } else {
        b - k
    }
}

/// 常数表非对齐小端读（索引 ≤ 248，读至偏移 252，不出界）
#[inline]
fn const_at(i: u8) -> u32 {
    let i = i as usize;
    u32::from_le_bytes([TABLE[i], TABLE[i + 1], TABLE[i + 2], TABLE[i + 3]])
}

/// 种子流状态（原版 1.26：四字节计数器 + 加法累加器，ADR-0007）
pub(crate) struct Rng {
    seed_bits: u32,
    current: u32,
}

impl Rng {
    pub(crate) fn new() -> Self {
        let mut r = Self {
            seed_bits: 0,
            current: 0,
        };
        r.set_seed(DEFAULT_SEED);
        r
    }

    /// SetRandomSeed 语义：位域播种 + current = s + 立即步进一次（原版同）
    fn set_seed(&mut self, seed: u32) {
        self.seed_bits = (seed % 61) << 2
            | (seed % 59) << 10
            | (seed % 53) << 18
            | (((seed / 47) * 17 + seed) & 0x3F) << 26;
        self.current = seed;
        self.step();
    }

    /// 步进：四字节递减 → 查表旋转异或 → 累加（返回新 current）
    fn step(&mut self) -> u32 {
        let (b3, b2, b1, b0) = (
            (self.seed_bits >> 24) as u8,
            (self.seed_bits >> 16) as u8,
            (self.seed_bits >> 8) as u8,
            self.seed_bits as u8,
        );
        let i0 = dec(b3, 4, 184);
        let i1 = dec(b2, 12, 200);
        let i2 = dec(b1, 24, 212);
        let i3 = dec(b0, 28, 216);
        let mix = const_at(i2).rotate_left(3)
            ^ const_at(i1).rotate_left(2)
            ^ const_at(i3)
            ^ const_at(i0).rotate_left(1);
        self.current = self.current.wrapping_add(mix);
        self.seed_bits =
            (u32::from(i0) << 24) | (u32::from(i1) << 16) | (u32::from(i2) << 8) | u32::from(i3);
        self.current
    }

    /// [lo, hi] 闭区间整数（lo == hi 恒等；lo > hi 不交换——原版返回可越 hi）
    fn int_in(&mut self, lo: i32, hi: i32) -> i32 {
        if lo == hi {
            return lo;
        }
        let span = (hi as i64 - lo as i64).unsigned_abs(); // |hi-lo|，≤ 2^32-1
        let t = ((self.step() as u64) * (span + 1)) >> 32; // 乘法移位取高字（原版）
        lo.wrapping_add(t as u32 as i32) // t ≤ span；JASS int 32 位回绕
    }

    /// [lo, hi] 实数——原版 soft-float 位运算路径（ADR-0007 决策 3 收尾，
    /// 见模块注释：与 PyJASSPrng 参考逐位一致；真机 ±1ulp 残差记录在案）
    fn real_in(&mut self, lo: f32, hi: f32) -> f32 {
        let (u_min, u_max) = (lo.to_bits(), hi.to_bits());
        // 原版早退：|min - max|（软浮点 sub）< ~1.09e-4（0x3456BF95）回 min
        let mut width = softfloat::sub(u_min, u_max);
        if f32::from_bits(width).abs() < f32::from_bits(0x3456_BF95) {
            return f32::from_bits(u_min);
        }
        width = if lo <= hi {
            softfloat::sub(u_max, u_min)
        } else {
            softfloat::sub(u_min, u_max)
        };
        // u ∈ [0,1)：尾数位拼 [1,2)，软浮点加 -1.0f
        let one_to_two = (self.step() & 0x007F_FFFF) | 0x3F80_0000;
        let u = softfloat::add(one_to_two, 0xBF80_0000);
        // result = min + width·u（恒加原 min——lo>hi 同不对称，与 int 侧同规）
        f32::from_bits(softfloat::add(u_min, softfloat::mult(width, u)))
    }
}

impl Default for Rng {
    fn default() -> Self {
        Self::new()
    }
}

/// WC3 游戏逻辑软浮点三件套（ADR-0007：GetRandomReal 的真引擎语义——
/// **截断不进位、次正规数清零、无 NaN/Inf 处理**，纯整数位运算 §5.5 合规）。
/// 逐行移植自 PyJASSPrng 参考实现（game.dll v1.26 逆向），经独立参考
/// 脚本对拍逐位一致；真机显示残差（±1ulp，源自游戏侧逐位取数显示链）
/// 记录于 tests 金标准注释——终审挂 4.3 真机探针
mod softfloat {
    /// 有符号尾数×2（含隐藏位，符号并入两补形状）：加法对齐用
    fn signed_sig_x2(u: u32) -> i32 {
        let m2 = ((u & 0x007F_FFFF) | 0x0080_0000) * 2;
        let s = u as i32 >> 31; // 0 或 -1
        let v = (m2 ^ s as u32) as i32;
        v.wrapping_sub(s)
    }

    /// 加法：次正规/零输入直通 → 指数对齐（算术右移截断）→ 有符号和 →
    /// 分支重归一化（移位量 = 8 - clz，指数差 = (7 - clz)·0x800000）
    pub(super) fn add(a: u32, b: u32) -> u32 {
        let exp_a = a & 0x7F80_0000;
        if exp_a == 0 {
            return b;
        }
        let exp_b = b & 0x7F80_0000;
        if exp_b == 0 {
            return a;
        }
        let (sig_a, sig_b) = (signed_sig_x2(a), signed_sig_x2(b));
        let diff = exp_b.wrapping_sub(exp_a);
        let (sig_a, sig_b, exp_big) = if (diff as i32) < 1 {
            if (diff as i32) < -0x0B7F_FFFF {
                return a; // 指数差过大：小边被移没
            }
            let sh = (exp_a.wrapping_sub(exp_b) >> 23) & 0x1F;
            (sig_a, sig_b >> sh, exp_a)
        } else {
            if (diff as i32) > 0x0B7F_FFFF {
                return b;
            }
            let sh = (diff >> 23) & 0x1F;
            (sig_a >> sh, sig_b, exp_b)
        };
        let sum = sig_a.wrapping_add(sig_b);
        if sum == 0 {
            return 0;
        }
        let sign = if sum < 0 { 0x8000_0000u32 } else { 0 };
        let mag = sum.unsigned_abs();
        let clz = mag.leading_zeros() as i32;
        let shift = 8 - clz;
        let mag = if shift < 0 {
            mag << (-shift) as u32
        } else {
            ((mag as i32) >> (shift & 0x1F)) as u32
        };
        (((-clz + 7) * 0x0080_0000) as u32)
            .wrapping_add(exp_big)
            | (mag & 0x007F_FFFF)
            | sign
    }

    /// 减法：b 取反符号后走加法
    pub(super) fn sub(op1: u32, op2: u32) -> u32 {
        add(op1, op2 ^ 0x8000_0000)
    }

    /// 乘法：24×24 位积取高 23 位（截断不进位），指数和 - bias（0xC0800000
    /// = -0x3F800000 mod 2^32），≥2.0 时补一档指数；下溢出清零
    pub(super) fn mult(a: u32, b: u32) -> u32 {
        let sign = (a ^ b) & 0x8000_0000;
        let (ea, eb) = (a & 0x7F80_0000, b & 0x7F80_0000);
        if ea == 0 || eb == 0 {
            return 0; // 次正规/零：积清零
        }
        let ma1 = (1 << 23) | (a & 0x007F_FFFF);
        let mb1 = (1 << 23) | (b & 0x007F_FFFF);
        let p = ma1 as u64 * mb1 as u64; // < 2^48，无截断
        let topbit = (p >> 47) & 1;
        let mant = (p >> (23 + topbit)) as u32 & 0x007F_FFFF;
        let mut e = ea.wrapping_add(eb).wrapping_add(0xC080_0000);
        if topbit == 1 {
            e = e.wrapping_add(0x0080_0000);
        }
        if e.wrapping_sub(0x0080_0000) >> 31 == 1 {
            0 // 下溢（含指数下溢出的"次正规"）：清零
        } else {
            sign | (e & 0x7F80_0000) | mant
        }
    }
}

/// 命中 RNG 域 native → Some；None = 不是本域的，交给下一层分发
pub(crate) fn native(
    it: &mut super::Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    let int = |i: usize| match args.get(i) {
        Some(Value::Int(v)) => *v,
        _ => 0,
    };
    let real = |i: usize| args.get(i).map_or(0.0, Value::as_num);
    match name {
        "GetRandomInt" => Some(Ok(Value::Int(it.rng.int_in(int(0), int(1))))),
        "GetRandomReal" => Some(Ok(Value::Real(it.rng.real_in(real(0), real(1))))),
        "SetRandomSeed" => {
            it.rng.set_seed(int(0) as u32); // i32 位型保留（符号位入流）
            Some(Ok(Value::Null))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests;
