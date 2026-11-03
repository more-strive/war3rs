//! 确定性字节变异引擎（splitmix64，零依赖纯位运算）。
//!
//! 设计目标见 crate 根文档；本模块只关心"从一个种子字节序列产出一个
//! 变体"且**同种子同输出**——失败复现不依赖环境。七种操作覆盖经典
//! 解析器攻击面：位翻转/字节覆写/u32 长度字段覆写/短段清零/段内拼接/
//! 截断/尾部生长。

/// 变体相对种子的最大增长（字节）——分配守卫：变异不得制造巨大分配
pub const DEFAULT_MAX_GROWTH: usize = 4096;

pub struct Mutator {
    st: u64,
}

impl Mutator {
    pub fn new(seed: u64) -> Self {
        Mutator { st: seed }
    }

    /// splitmix64（与 `interp/rng.rs` 2.2b port 前身同规格）
    fn next_u64(&mut self) -> u64 {
        self.st = self.st.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.st;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            0
        } else {
            (self.next_u64() % n as u64) as usize
        }
    }

    /// 变异位点：一半均匀全长，一半偏向前 1 KiB（结构头部——
    /// magic/版本/长度字段的所在）。返回值恒 < len
    fn site(&mut self, len: usize) -> usize {
        let zone = if len <= 1024 || self.next_u64() & 1 == 0 {
            len
        } else {
            1024
        };
        self.below(zone)
    }

    /// 从种子产出一个变体：1..=ops_max 次随机操作。
    /// 总增长不超过 max_growth（截断允许缩短）
    pub fn variant(&mut self, seed: &[u8], ops_max: usize, max_growth: usize) -> Vec<u8> {
        let mut out = seed.to_vec();
        let ops = 1 + self.below(ops_max);
        for _ in 0..ops {
            match self.below(7) {
                // 位翻转
                0 => {
                    let at = self.site(out.len());
                    out[at] ^= 1u8 << (self.next_u64() % 8) as u8;
                }
                // 字节覆写
                1 => {
                    let at = self.site(out.len());
                    out[at] = self.next_u64() as u8;
                }
                // u32 LE 覆写（长度字段攻击）
                2 => {
                    if out.len() >= 4 {
                        let at = self.site(out.len() - 3);
                        out[at..at + 4].copy_from_slice(&(self.next_u64() as u32).to_le_bytes());
                    }
                }
                // 短段清零（1..=16 字节，n 钳到尾部）
                3 => {
                    let at = self.site(out.len());
                    let n = (1 + self.below(16)).min(out.len() - at);
                    out[at..at + n].fill(0);
                }
                // 段内拼接（1..=64 字节 源→目的，n 钳到两侧尾部，重叠安全）
                4 => {
                    if out.len() >= 2 {
                        let src = self.below(out.len());
                        let dst = self.site(out.len());
                        let n = (1 + self.below(64))
                            .min(out.len() - src)
                            .min(out.len() - dst);
                        out.copy_within(src..src + n, dst);
                    }
                }
                // 截断
                5 => {
                    if out.len() > 1 {
                        let at = 1 + self.site(out.len() - 1);
                        out.truncate(at);
                    }
                }
                // 尾部生长（≤64 字节，受 max_growth 守卫）
                _ => {
                    let room = max_growth.saturating_sub(out.len().saturating_sub(seed.len()));
                    let n = (1 + self.below(64)).min(room);
                    for _ in 0..n {
                        out.push(self.next_u64() as u8);
                    }
                }
            }
        }
        out
    }

    /// 纯随机小缓冲（网络帧形状：长度 0..=max_len 均匀分布）
    pub fn small_buffer(&mut self, max_len: usize) -> Vec<u8> {
        let n = self.below(max_len + 1);
        (0..n).map(|_| self.next_u64() as u8).collect()
    }
}

#[cfg(test)]
mod tests;
