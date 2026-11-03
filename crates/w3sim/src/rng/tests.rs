//! RNG 回归锁：真机金标准 + 确定性 + 骰值域。

use super::Rng;

/// ADR-0007 附录 B 真机金标准——算法/常数表/播种位域任何一处转写走样，
/// 此锁即红（与 jassvm 侧 rng/tests.rs 同源同值，两侧须同步改）
#[test]
fn original_parity_golden() {
    let mut r = Rng::new();
    r.set_seed(12345);
    assert_eq!(r.int_in(0, 1000000), 189832);
    assert_eq!(r.int_in(0, 1000000), 638801);
    assert_eq!(r.int_in(0, 1000000), 925099);
}

/// 同起点同流；种子可复现
#[test]
fn determinism_and_seed_reset() {
    let mut a = Rng::new();
    let mut b = Rng::new();
    for _ in 0..100 {
        assert_eq!(a.int_in(-1000, 1000), b.int_in(-1000, 1000));
    }
    let mut c = Rng::new();
    c.set_seed(42);
    let mut d = Rng::new();
    d.set_seed(42);
    for _ in 0..100 {
        assert_eq!(c.int_in(0, u32::MAX as i32), d.int_in(0, u32::MAX as i32));
    }
}

/// 骰值域：[1, sides] 全档可见；单面骰恒 1 且不消费流（紧随其后的取值
/// 与新建实例第一个值相同——证明 die(1) 没有步进）
#[test]
fn die_bounds_and_single_side_consumes_nothing() {
    let mut r = Rng::new();
    let mut seen = [false; 7]; // sides=7
    for _ in 0..2000 {
        let v = r.die(7);
        assert!((1..=7).contains(&v));
        seen[v as usize - 1] = true;
    }
    assert!(seen.iter().all(|&s| s), "七面骰 2000 掷应全档可见");

    let mut a = Rng::new();
    for _ in 0..10 {
        assert_eq!(a.die(1), 1);
    }
    let mut b = Rng::new();
    assert_eq!(a.int_in(0, 1_000_000), b.int_in(0, 1_000_000));
}
