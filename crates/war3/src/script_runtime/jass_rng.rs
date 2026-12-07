//! 引擎随机表核（`FUN_6f1ae7e0` 初始化＋`FUN_6f199400` 步进）与 JASS 流。
//!
//! 证据：E-0253 增补二（RNG-EV 终裁，2026-12-04；摘要
//! `evidence/summaries/e0328-um18-rng-{static,emu}.txt`）——·1 定谳、·4 核逐句、
//! ·5 初始化、·6 包装。E-0253 §7 的元素下标读法与 E-0269 §6 的「1088 B＝272 dword」
//! 表长已作废（增补二·7 勘误候选 #1／#2／#6／#7）。
//!
//! 机械（真字节逐句）：
//! - 状态＝`{+0 值，+4 索引字}`；索引字四字节 b24/b16/b8/b0 各减步长
//!   4/0xc/0x18/0x1c，差值为负则加回绕常量 0xbc/0xd4/0xec/0xf4——回绕后的值是
//!   **字节偏移**（位移寻址、无 `*4` 比例，可非对齐）；
//! - `mixed = rol1(t[o24]) ^ rol2(t[o16]) ^ rol3(t[o8]) ^ t[o0]`；`new = old + mixed`；
//!   回写值与索引字 `b24'<<24 | b16'<<16 | b8'<<8 | b0'`，返回新值；
//! - 表＝`Game.dll@0x6f964e48` 起 64 词（核可达前缀 61 词；初始化态最大偏移 0xf0）；
//! - `init(seed) = {seed, (seed%61)<<2 | (seed%59)<<10 | (seed%53)<<18 | (seed%47)<<26}`。
//!
//! 同表同核的三个取用方都委托本模块（单一实现）：JASS 流 [`JassRng`]、粒子发射器
//! `render::particle2::StormRng`、精灵选序 `crate::seqreq::SpriteRng`。

/// 随机表 `Game.dll@0x6f964e48`（64 词 256 B，小端；sha256
/// `ab809fa11d38d2f59a23157edec2c1cea21e74e2ae53b2f1fc0b76c9aaba129f`）。
pub const RNG_TABLE: [u32; 64] = [
    0x9927_148e,
    0x08c7_aafd,
    0x1f3e_e6d5,
    0xda55_bbf6,
    0x6a4a_a075,
    0xff97_bde8,
    0x9fbc_9bde,
    0x46a1_8a81,
    0x63e3_0b6e,
    0x5d6c_7a76,
    0xca69_d388,
    0x25b9_47c3,
    0x3fa2_ab83,
    0xba7c_41a6,
    0x0195_ace5,
    0xc109_cf7e,
    0x7170_62d9,
    0x0205_db8d,
    0x54ef_8724,
    0x3037_d4c6,
    0x7bcb_1bd0,
    0xecd8_e4b8,
    0xdcad_ce49,
    0xc494_a913,
    0x0dae_398f,
    0x0edd_5218,
    0x85f5_fa78,
    0x6daf_d258,
    0x3b53_b2a4,
    0xbe50_a551,
    0x11f4_2dfc,
    0xf116_9848,
    0x663d_df86,
    0x2f2e_445e,
    0x176b_0736,
    0xb64c_298b,
    0xe75f_89e2,
    0xe121_a7cd,
    0xed65_c94d,
    0x239c_eefe,
    0x04b7_7d33,
    0x402a_9a9e,
    0xf35b_10b3,
    0x921c_7782,
    0x571e_4e20,
    0x8c06_7222,
    0xfb73_2c67,
    0xbf0a_c259,
    0x0cf9_5c79,
    0x6812_1a28,
    0x4219_3474,
    0xf884_c0b1,
    0x9d15_f038,
    0x6f3a_f260,
    0x91eb_90b4,
    0x6135_7f1d,
    0x5603_325a,
    0x932b_c5a3,
    0x434b_0f80,
    0x3ce0_a8f7,
    0x2664_d196,
    0x4fcc_45d7,
    0xb5e9_b0c8,
    0xea31_d600,
];

/// JASS 流的进程启动种子（CIpse 会话管理器 ctor `0x6f103d60` 以 `'ipse'` 创建，
/// `0x6f031ce0` 传入；增补二·5）。
pub const JASS_STREAM_BOOT_SEED: u32 = 0x6970_7365;

/// 随机表核状态（`{+0 值，+4 索引字}`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TableRng {
    /// `[+0]` 当前值（步进时回绕加 `mixed`）。
    pub value: u32,
    /// `[+4]` 索引字（b24/b16/b8/b0，最高字节＝b24）。
    pub index_word: u32,
}

impl TableRng {
    /// `FUN_6f1ae7e0`：`init(seed)`。
    pub const fn from_seed(seed: u32) -> Self {
        Self {
            value: seed,
            index_word: ((seed % 61) << 2)
                | ((seed % 59) << 10)
                | ((seed % 53) << 18)
                | ((seed % 47) << 26),
        }
    }

    /// 显式状态（宿主/测试注入；引擎写方只有 init 与 step）。
    pub const fn from_state(value: u32, index_word: u32) -> Self {
        Self { value, index_word }
    }

    /// `FUN_6f199400`：步进一次，返回新值（＝`[+0]`）。
    pub fn next_u32(&mut self) -> u32 {
        let w = self.index_word;
        let o24 = step_back(w >> 24, 4, 0xbc);
        let o16 = step_back((w >> 16) & 0xff, 0xc, 0xd4);
        let o8 = step_back((w >> 8) & 0xff, 0x18, 0xec);
        let o0 = step_back(w & 0xff, 0x1c, 0xf4);
        let mixed = table_read(o24).rotate_left(1)
            ^ table_read(o16).rotate_left(2)
            ^ table_read(o8).rotate_left(3)
            ^ table_read(o0);
        self.value = self.value.wrapping_add(mixed);
        self.index_word = (o24 << 24) | (o16 << 16) | (o8 << 8) | o0;
        self.value
    }
}

/// 四计数器减步长，差值为负则加回绕常量（`0x6f19942d..0x6f19946f`）。
///
/// 任意索引字节下的结果上界＝251（b24＝255−4），4 字节读恒落在 256 B 表内。
fn step_back(byte: u32, step: u32, modulus: u32) -> u32 {
    let v = byte as i32 - step as i32;
    if v < 0 {
        (v + modulus as i32) as u32
    } else {
        v as u32
    }
}

/// 表读 `[reg + 0x6f964e48]`：字节偏移处取小端 4 字节（可非 4 对齐）。
fn table_read(byte_off: u32) -> u32 {
    let word = (byte_off >> 2) as usize;
    let shift = (byte_off & 3) * 8;
    if shift == 0 {
        return RNG_TABLE[word];
    }
    (RNG_TABLE[word] >> shift) | (RNG_TABLE[word + 1] << (32 - shift))
}

/// JASS 流——`GetRandomInt`／`GetRandomReal` 的熵源。原版是进程级单例（CIpse 会话
/// 管理器对象 `[0x6fbc5fb0]` 的首 8 字节，同进程所有 VM 共用）；产品按
/// `TickExecCore` 实例各承载一份。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JassRng(TableRng);

impl Default for JassRng {
    /// 进程启动初态：会话管理器 ctor 的 `init(0x69707365)`（增补二·5）。
    fn default() -> Self {
        Self::from_seed(JASS_STREAM_BOOT_SEED)
    }
}

impl JassRng {
    /// 显式状态注入（宿主/测试固定口径）。
    pub fn new(value: i32, index_word: u32) -> Self {
        Self(TableRng::from_state(value as u32, index_word))
    }

    /// 流置 `init(seed)`（`FUN_6f1ae7e0`）。
    pub fn from_seed(seed: u32) -> Self {
        Self(TableRng::from_seed(seed))
    }

    /// `SetRandomSeed@0x6f1f64b0` 调后状态：`init(seed)` 步进一次——首抽值被
    /// `0x6f675fe0` 取去补 45 条引擎流，不进 `GetRandom*` 序列。
    pub fn after_set_random_seed(seed: u32) -> Self {
        let mut rng = Self::from_seed(seed);
        rng.next();
        rng
    }

    /// 当前值（无步进）。
    pub fn value(&self) -> i32 {
        self.0.value as i32
    }

    /// 索引字（无步进）。
    pub fn index_word(&self) -> u32 {
        self.0.index_word
    }

    /// `FUN_6f199400` 步进。
    pub fn next(&mut self) -> i32 {
        self.0.next_u32() as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 钉值取 `evidence/summaries/e0328-um18-rng-emu.txt`（uc_emu32 执行通道真字节）。
    #[test]
    fn core_matches_true_bytes() {
        // E1：init 两钉。
        let init = TableRng::from_seed(0x5370_5269);
        assert_eq!((init.value, init.index_word), (0x5370_5269, 0x387c_2070));
        let init = TableRng::from_seed(0x1234_5678);
        assert_eq!((init.value, init.index_word), (0x1234_5678, 0x7c74_6084));
        // E2／E-0322 Q6：seed 0x12345678 前四步。
        let mut rng = TableRng::from_seed(0x1234_5678);
        let got: Vec<u32> = (0..4).map(|_| rng.next_u32()).collect();
        assert_eq!(got, [0x28ea_c7b8, 0xccbc_2deb, 0x2889_ad69, 0x0e71_8081]);
        // E2 末状态：seed 0x7fffffff 32 步。
        let mut rng = TableRng::from_seed(0x7fff_ffff);
        for _ in 0..32 {
            rng.next_u32();
        }
        assert_eq!((rng.value, rng.index_word), (0x7dc5_89dd, 0x8c78_9c44));
        // E3：非对齐注入态 {deadbeef, 01020304}——读址 +0xb9/+0xca/+0xd7/+0xdc。
        let mut rng = TableRng::from_state(0xdead_beef, 0x0102_0304);
        assert_eq!(rng.next_u32(), 0x6b30_f14c);
        assert_eq!(rng.index_word, 0xb9ca_d7dc);
    }

    /// `GetRandomReal` 用的两个常数按值定义，位型只在此断言（`0x3456bf95`＝门、
    /// `0xbf800000`＝运行期 `[0x6fbb81d0]`）。
    #[test]
    fn by_value_constants_have_banked_bit_patterns() {
        assert_eq!(2.0e-7_f32.to_bits(), 0x3456_bf95);
        assert_eq!((-1.0_f32).to_bits(), 0xbf80_0000);
    }
}
