//! 变异引擎单元测试：确定性 / 增长守卫 / 形状面

use super::{Mutator, DEFAULT_MAX_GROWTH};

const SEED_BYTES: &[u8] =
    b"MPQ\x1a\x00\x00\x00\x20\x28\x00\x00\x00\x00\x00\x03\x00\x10\x00\x00\x00";

/// 同种子同输出（逐位）——复现契约的根基
#[test]
fn variant_is_deterministic() {
    let a = Mutator::new(0xD0C0_FFEE).variant(SEED_BYTES, 8, DEFAULT_MAX_GROWTH);
    let b = Mutator::new(0xD0C0_FFEE).variant(SEED_BYTES, 8, DEFAULT_MAX_GROWTH);
    assert_eq!(a, b, "同种子必须逐位相同");
}

/// 增长守卫：max_growth=0 时任何变体不比种子长
#[test]
fn growth_cap_is_hard() {
    for s in 0..64u64 {
        let v = Mutator::new(s).variant(SEED_BYTES, 8, 0);
        assert!(
            v.len() <= SEED_BYTES.len(),
            "seed={s} 增长越限：{} > {}",
            v.len(),
            SEED_BYTES.len()
        );
    }
}

/// 形状面：截断与生长都会出现（固定种子下确定性成立）
#[test]
fn truncation_and_growth_both_occur() {
    let mut shorter = false;
    let mut longer = false;
    for i in 0..64u64 {
        let v = Mutator::new(0x5000 + i).variant(SEED_BYTES, 8, 256);
        shorter |= v.len() < SEED_BYTES.len();
        longer |= v.len() > SEED_BYTES.len();
    }
    assert!(shorter, "64 个变体中应有截断");
    assert!(longer, "64 个变体中应有生长");
}

/// 小缓冲长度面上界
#[test]
fn small_buffer_respects_max() {
    for s in 0..32u64 {
        let mut m = Mutator::new(0xAB00 + s);
        for _ in 0..8 {
            assert!(m.small_buffer(48).len() <= 48);
        }
    }
}
