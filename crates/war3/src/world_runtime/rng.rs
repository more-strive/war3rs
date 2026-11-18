//! JASS RNG 核与随机 native（E-0253 ⑥⑦+E-0269 §6 消费；纯消费零新
//! 取证，2026-11-18）。
//!
//! 可执行转录（e0253.md §RNG 核/e0269.md §6 asm 全录）：**RNG 核
//! [`RngCore`]**（FUN_6f199400，thiscall ECX=状态单例 ***0x6fbc5fb0**
//! 〔GetRandomInt asm `MOV ECX,[0x6fbc5fb0]` 钉定〕）：状态={+0 dword
//! 值，+4 四字节索引 b24/b16/b8/b0}；每字节索引 −1 按各自回绕常量回卷
//! （b24: −4<0→+0xb8〔184〕；b16: −12<0→+0xc8〔200〕；b8: −24<0→
//! +0xd4〔212〕；b0: −28<0→+0xd8〔216〕）；**新值=旧值+
//! (rotl3(t[b8]) ^ rotl2(t[b16]) ^ t[b0] ^ rotl1_signed(t[b24]))**
//! （rotlN=移位或回卷；rotl1=算术左移+符号位入）→回写值与四索引→
//! 返回新值。表=DAT_6f964e48 dword×272（E-0269 job g read_bytes 1088B
//! 直读转录——回绕上界 217 项全覆盖）。
//!
//! **GetRandomInt**（0x6f1e43e0）：`low==high→low`；span=|high−low|；
//! `rand=RNG 核()→low + (u64)rand·(span+1) >> 32`——双序含端点
//! [low,high]。
//!
//! **GetRandomReal**（0x6f1e4420 asm 全录）：`|low|<1.6e-7
//! （0x3456bf95）→返 *low` 退化门→`high≤low ∧ ≠` 交换→
//! `frac=(rand & 0x7fffff) | 0x3f800000`（[1.0,2.0) 尾数装配）→
//! 软浮点 ×跨度+low 装回（FUN_6f0529d0/6f0527e0 复用
//! [`super::softfloat`]）。
//!
//! **SquareRoot**（0x6f1f80a0）：`|x|<6.4e-5（0x3a83126f）∧ x≥0`→
//! [`super::softfloat::soft_sqrt`]；负→0.0f。
//!
//! 未闭边界：状态**初值**（种子来源=运行期沿留）——调用方显式供给
//! （E-0269 验收注记：产品验收须固定种子口径并注记）。

use super::softfloat::{soft_add, soft_mul};

/// RNG 核（FUN_6f199400 转录）。
pub const FN_RNG_CORE: u32 = 0x6f19_9400;
/// RNG 状态单例地址（GetRandomInt asm 钉）。
pub const RNG_STATE_SINGLETON: u32 = 0x6fbc_5fb0;
/// 表基址（DAT_6f964e48——272 dword）。
pub const RNG_TABLE: u32 = 0x6f96_4e48;
/// GetRandomInt native。
pub const FN_GET_RANDOM_INT: u32 = 0x6f1e_43e0;
/// GetRandomReal native。
pub const FN_GET_RANDOM_REAL: u32 = 0x6f1e_4420;
/// SquareRoot native。
pub const FN_SQUARE_ROOT: u32 = 0x6f1f_80a0;
/// 四索引回绕常量（b24/b16/b8/b0）。
pub const WRAP: [u32; 4] = [0xb8, 0xc8, 0xd4, 0xd8];
/// 四索引步进（每轮 −1 的等差）。
pub const STEP: [i32; 4] = [-4, -12, -24, -28];
/// GetRandomReal 退化门（0x3456bf95≈1.6e-7）。
pub const REAL_DEGENERATE_EPS: f32 = f32::from_bits(0x3456_bf95);
/// SquareRoot 零门（0x3a83126f≈6.4e-5）。
pub const SQRT_EPS: f32 = f32::from_bits(0x3a83_126f);

/// DAT_6f964e48 表（272 dword——E-0269 job g read_bytes 0x6f964e48
/// 1088B 直读转录；sha256 前 16=4db896852656dbed）。
const TABLE: [u32; 272] = [
    0x9927148e, 0x08c7aafd, 0x1f3ee6d5, 0xda55bbf6, 0x6a4aa075, 0xff97bde8, 0x9fbc9bde, 0x46a18a81,
    0x63e30b6e, 0x5d6c7a76, 0xca69d388, 0x25b947c3, 0x3fa2ab83, 0xba7c41a6, 0x0195ace5, 0xc109cf7e,
    0x717062d9, 0x0205db8d, 0x54ef8724, 0x3037d4c6, 0x7bcb1bd0, 0xecd8e4b8, 0xdcadce49, 0xc494a913,
    0x0dae398f, 0x0edd5218, 0x85f5fa78, 0x6dafd258, 0x3b53b2a4, 0xbe50a551, 0x11f42dfc, 0xf1169848,
    0x663ddf86, 0x2f2e445e, 0x176b0736, 0xb64c298b, 0xe75f89e2, 0xe121a7cd, 0xed65c94d, 0x239ceefe,
    0x04b77d33, 0x402a9a9e, 0xf35b10b3, 0x921c7782, 0x571e4e20, 0x8c067222, 0xfb732c67, 0xbf0ac259,
    0x0cf95c79, 0x68121a28, 0x42193474, 0xf884c0b1, 0x9d15f038, 0x6f3af260, 0x91eb90b4, 0x61357f1d,
    0x5603325a, 0x932bc5a3, 0x434b0f80, 0x3ce0a8f7, 0x2664d196, 0x4fcc45d7, 0xb5e9b0c8, 0xea31d600,
    0xbf800000, 0xbf5de00d, 0xbf3bb98c, 0xbf19999a, 0xbeeef34d, 0xbeaaa64c, 0xbe4ccccd, 0xbd889a02,
    0x3d889a02, 0x3e4ccccd, 0x3eaaa64c, 0x3eeef34d, 0x3f19999a, 0x3f3bb98c, 0x3f5de00d, 0x3f800000,
    0xc0000000, 0xbfeef007, 0xbfdddcc6, 0xbfcccccd, 0xbfbbbcd3, 0xbfaaa993, 0xbf99999a, 0xbf8889a0,
    0xbf6eecc0, 0xbf4ccccd, 0xbf2aacda, 0xbf088659, 0xbecccccd, 0xbe888ce7, 0xbe087fcc, 0x00000000,
    0x3e087fcc, 0x3e888ce7, 0x3ecccccd, 0x3f088659, 0x3f2aacda, 0x3f4ccccd, 0x3f6eecc0, 0x3f8889a0,
    0x3f99999a, 0x3faaa993, 0x3fbbbcd3, 0x3fcccccd, 0x3fdddcc6, 0x3feef007, 0x40000000, 0x00000000,
    0xbf800000, 0xbf6eecc0, 0xbf5de00d, 0xbf4ccccd, 0xbf3bb98c, 0xbf2aacda, 0xbf19999a, 0xbf088659,
    0xbeeef34d, 0xbecccccd, 0xbeaaa64c, 0xbe888ce7, 0xbe4ccccd, 0xbe087fcc, 0xbd889a02, 0x00000000,
    0x3d889a02, 0x3e087fcc, 0x3e4ccccd, 0x3e888ce7, 0x3eaaa64c, 0x3ecccccd, 0x3eeef34d, 0x3f088659,
    0x3f19999a, 0x3f2aacda, 0x3f3bb98c, 0x3f4ccccd, 0x3f5de00d, 0x3f6eecc0, 0x3f800000, 0x00000000,
    0x00000000, 0x77073096, 0xee0e612c, 0x990951ba, 0x076dc419, 0x706af48f, 0xe963a535, 0x9e6495a3,
    0x0edb8832, 0x79dcb8a4, 0xe0d5e91e, 0x97d2d988, 0x09b64c2b, 0x7eb17cbd, 0xe7b82d07, 0x90bf1d91,
    0x1db71064, 0x6ab020f2, 0xf3b97148, 0x84be41de, 0x1adad47d, 0x6ddde4eb, 0xf4d4b551, 0x83d385c7,
    0x136c9856, 0x646ba8c0, 0xfd62f97a, 0x8a65c9ec, 0x14015c4f, 0x63066cd9, 0xfa0f3d63, 0x8d080df5,
    0x3b6e20c8, 0x4c69105e, 0xd56041e4, 0xa2677172, 0x3c03e4d1, 0x4b04d447, 0xd20d85fd, 0xa50ab56b,
    0x35b5a8fa, 0x42b2986c, 0xdbbbc9d6, 0xacbcf940, 0x32d86ce3, 0x45df5c75, 0xdcd60dcf, 0xabd13d59,
    0x26d930ac, 0x51de003a, 0xc8d75180, 0xbfd06116, 0x21b4f4b5, 0x56b3c423, 0xcfba9599, 0xb8bda50f,
    0x2802b89e, 0x5f058808, 0xc60cd9b2, 0xb10be924, 0x2f6f7c87, 0x58684c11, 0xc1611dab, 0xb6662d3d,
    0x76dc4190, 0x01db7106, 0x98d220bc, 0xefd5102a, 0x71b18589, 0x06b6b51f, 0x9fbfe4a5, 0xe8b8d433,
    0x7807c9a2, 0x0f00f934, 0x9609a88e, 0xe10e9818, 0x7f6a0dbb, 0x086d3d2d, 0x91646c97, 0xe6635c01,
    0x6b6b51f4, 0x1c6c6162, 0x856530d8, 0xf262004e, 0x6c0695ed, 0x1b01a57b, 0x8208f4c1, 0xf50fc457,
    0x65b0d9c6, 0x12b7e950, 0x8bbeb8ea, 0xfcb9887c, 0x62dd1ddf, 0x15da2d49, 0x8cd37cf3, 0xfbd44c65,
    0x4db26158, 0x3ab551ce, 0xa3bc0074, 0xd4bb30e2, 0x4adfa541, 0x3dd895d7, 0xa4d1c46d, 0xd3d6f4fb,
    0x4369e96a, 0x346ed9fc, 0xad678846, 0xda60b8d0, 0x44042d73, 0x33031de5, 0xaa0a4c5f, 0xdd0d7cc9,
    0x5005713c, 0x270241aa, 0xbe0b1010, 0xc90c2086, 0x5768b525, 0x206f85b3, 0xb966d409, 0xce61e49f,
    0x5edef90e, 0x29d9c998, 0xb0d09822, 0xc7d7a8b4, 0x59b33d17, 0x2eb40d81, 0xb7bd5c3b, 0xc0ba6cad,
];

/// rotl1 算术左移+符号位入（FUN_6f199400 内联形）。
const fn rotl1_signed(v: u32) -> u32 {
    (v << 1) | (v >> 31)
}

/// rotl2（移位 2 或回卷——表读形按字节宽回卷）。
const fn rotl2(v: u32) -> u32 {
    (v << 2) | (v >> 30)
}

/// rotl3。
const fn rotl3(v: u32) -> u32 {
    (v << 3) | (v >> 29)
}

/// RNG 状态机（单例域模型——状态={值,四索引}；初值=调用方显式供给）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RngCore {
    /// +0 dword 值。
    pub value: u32,
    /// +4 四字节索引 {b24,b16,b8,b0}。
    pub indices: [u32; 4],
}

impl RngCore {
    /// 构造（种子=显式输入——引擎运行期写方沿留）。
    pub fn new(seed_value: u32, seed_indices: [u32; 4]) -> Self {
        Self {
            value: seed_value,
            indices: seed_indices,
        }
    }

    /// 单步（FUN_6f199400 全式：四索引 −STEP 按回绕常量回卷→
    /// 新值=旧值+(rotl3(t[b8])^rotl2(t[b16])^t[b0]^rotl1(t[b24]))→
    /// 回写→返回）。
    pub fn next(&mut self) -> u32 {
        let mut idx = [0u32; 4];
        for i in 0..4 {
            // 索引 −STEP[i]（正步进）；负回卷按 WRAP[i]。
            let step = -STEP[i]; // 正数
            let sub = step as u32;
            let v = self.indices[i].wrapping_sub(sub);
            idx[i] = if self.indices[i] < sub {
                v.wrapping_add(WRAP[i]) // −N<0→+WRAP 回卷。
            } else {
                v
            };
        }
        self.indices = idx;
        let t24 = TABLE[idx[0] as usize % TABLE.len()];
        let t16 = TABLE[idx[1] as usize % TABLE.len()];
        let t8 = TABLE[idx[2] as usize % TABLE.len()];
        let t0 = TABLE[idx[3] as usize % TABLE.len()];
        let nv = self
            .value
            .wrapping_add(rotl3(t8) ^ rotl2(t16) ^ t0 ^ rotl1_signed(t24));
        self.value = nv;
        nv
    }
}

/// GetRandomInt（0x6f1e43e0：low==high→low；span=|high−low|；
/// `low + (u64)rand·(span+1) >> 32`——含端点双序）。
pub fn get_random_int(rng: &mut RngCore, low: i32, high: i32) -> i32 {
    if low == high {
        return low;
    }
    let (lo, hi) = if low < high { (low, high) } else { (high, low) };
    let span = (hi - lo) as u64;
    let rand = rng.next() as u64;
    lo + ((rand.wrapping_mul(span + 1)) >> 32) as i32
}

/// GetRandomReal（0x6f1e4420 asm 全录）。
pub fn get_random_real(rng: &mut RngCore, low: f32, high: f32) -> f32 {
    if low.abs() < REAL_DEGENERATE_EPS {
        return low; // 退化门（|low|<1.6e-7→返 *low）。
    }
    let (lo, hi) = if high <= low && low != high {
        (high, low) // high≤low ∧ ≠→交换。
    } else {
        (low, high)
    };
    let rand = rng.next();
    // frac=(rand & 0x7fffff) | 0x3f800000——[1.0,2.0) 尾数装配。
    let frac = f32::from_bits((rand & 0x007f_ffff) | 0x3f80_0000);
    // 软浮点装配：frac × 跨度 + low（FUN_6f0529d0 乘+6f0527e0 加——
    // asm 直读形；frac∈[1.0,2.0) 的 −1.0 折叠面未证=沿留注记，值域=
    // asm 字面读法 [lo+span, lo+2·span)）。
    let span = soft_add(hi, -lo);
    soft_add(soft_mul(frac, span), lo)
}

/// SquareRoot（0x6f1f80a0：|x|<6.4e-5 门∧x≥0→soft_sqrt；负→0）。
pub fn square_root(x: f32) -> f32 {
    if x >= 0.0 && x.abs() >= SQRT_EPS {
        super::softfloat::soft_sqrt(x)
    } else if x >= 0.0 {
        0.0f32 // 零门内小正值：引擎门内走 0 路径（|x|<6.4e-5）。
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rng() -> RngCore {
        // 种子=显式测试口径（引擎运行期值沿留——注记）。
        RngCore::new(0x1234_5678, [1, 2, 3, 4])
    }

    #[test]
    fn table_anchors() {
        assert_eq!(TABLE.len(), 272);
        assert_eq!(TABLE[0], 0x9927_148e);
        assert_eq!(TABLE[1], 0x08c7_aafd);
        assert_eq!(TABLE[271], 0xc0ba_6cad);
        // 回绕上界全覆盖（≥217 项）。
        assert!(WRAP.iter().all(|w| (*w as usize) < TABLE.len()));
    }

    #[test]
    fn rng_core_steps_deterministic() {
        // 同种子双跑同序列（跨机确定性算术）。
        let mut a = rng();
        let mut b = rng();
        for _ in 0..64 {
            assert_eq!(a.next(), b.next());
        }
        // 索引回卷（初值小于步进→+WRAP）。
        let mut small = RngCore::new(0, [1, 1, 1, 1]);
        small.next();
        // b24: 1−4<0→1−4+0xb8=0xb5。
        assert_eq!(small.indices[0], (1u32).wrapping_sub(4).wrapping_add(0xb8));
        // b0: 1−28<0→1−28+0xd8=0xbd。
        assert_eq!(small.indices[3], (1u32).wrapping_sub(28).wrapping_add(0xd8));
    }

    #[test]
    fn get_random_int_bounds_inclusive() {
        let mut r = rng();
        for _ in 0..200 {
            let v = get_random_int(&mut r, 1, 10);
            assert!((1..=10).contains(&v), "含端点双序：{v}");
        }
        // low==high 短路。
        assert_eq!(get_random_int(&mut r, 5, 5), 5);
        // 逆序供给（引擎形 span=|high−low|——归一 lo/hi）。
        for _ in 0..50 {
            let v = get_random_int(&mut r, 10, 1);
            assert!((1..=10).contains(&v));
        }
    }

    #[test]
    fn get_random_real_forms() {
        let mut r = rng();
        // 退化门。
        assert_eq!(get_random_real(&mut r, 0.0, 1.0), 0.0);
        // 值域=asm 字面读法 [lo+span, lo+2·span)=[15,25)（−1.0 折叠面
        // 未证沿留——字面口径钉形态非业务范围）。
        for _ in 0..200 {
            let v = get_random_real(&mut r, 5.0, 15.0);
            assert!((15.0..25.0).contains(&v), "{v}");
        }
    }

    #[test]
    fn square_root_forms() {
        assert_eq!(square_root(4.0), 2.0);
        assert_eq!(square_root(-4.0), 0.0, "负→0");
        assert_eq!(square_root(1.0e-9), 0.0, "零门内小值→0");
        assert_eq!(FN_RNG_CORE, 0x6f19_9400);
        assert_eq!(RNG_STATE_SINGLETON, 0x6fbc_5fb0);
        assert_eq!(FN_GET_RANDOM_INT, 0x6f1e_43e0);
        assert_eq!(FN_GET_RANDOM_REAL, 0x6f1e_4420);
        assert_eq!(FN_SQUARE_ROOT, 0x6f1f_80a0);
        assert_eq!(REAL_DEGENERATE_EPS.to_bits(), 0x3456_bf95);
        assert_eq!(SQRT_EPS.to_bits(), 0x3a83_126f);
    }
}
