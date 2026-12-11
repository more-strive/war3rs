//! PRE2 粒子·发射器 Storm PRNG（`0x6f1ae7e0` 初始化＋`0x6f199400` 步进；2026-12-11 自 `particle2.rs` 外移）。

use super::*;

/// 粒子发射器 Storm PRNG（`0x6f1ae7e0` 初始化 + `0x6f199400` 步进）——核＝单源
/// [`TableRng`]；字段保持粒子面的公开形状（`seed` 即当前值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StormRng {
    pub seed: u32,
    pub idx_packed: u32,
}

impl StormRng {
    /// 按 `0x6f1ae7e0` 初始化 4 字节表偏移状态。
    pub fn new(seed: u32) -> Self {
        let core = TableRng::from_seed(seed);
        Self {
            seed: core.value,
            idx_packed: core.index_word,
        }
    }

    /// 按 `0x6f199400` 步进一步并返回新 `u32`。
    pub fn next_u32(&mut self) -> u32 {
        let mut core = TableRng {
            value: self.seed,
            index_word: self.idx_packed,
        };
        let out = core.next_u32();
        self.seed = core.value;
        self.idx_packed = core.index_word;
        out
    }

    /// `0x6f19f64e..0x6f19f66b`：`[0.0, 1.0)` 均匀浮点。
    pub fn rand01(&mut self) -> f32 {
        let u = self.next_u32();
        f32::from_bits((u & 0x007f_ffff) | 0x3f80_0000) - 1.0
    }

    /// `0x6f19f694..0x6f19f6ca`：`[-1.0, 1.0]` 对称均匀浮点。
    pub fn rand_m1_p1(&mut self) -> f32 {
        let u = self.next_u32();
        let f = f32::from_bits((u & 0x007f_ffff) | 0x3f80_0000);
        if (u as i32) < 0 {
            2.0 - f
        } else {
            f - 2.0
        }
    }
}
