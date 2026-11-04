//! 桥的纯单元测试：退避表计算。重连路径本身走真 TCP 集成
//! （`tests/reconnect.rs`）——这里的对象只有 [`ReconnectPolicy::delay_at`]
//! 这一个纯函数。

use super::ReconnectPolicy;
use std::time::Duration;

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

#[test]
fn backoff_doubles_from_initial_until_cap() {
    let p = ReconnectPolicy {
        initial: ms(100),
        factor: 2,
        cap: ms(800),
        max_attempts: None,
    };
    assert_eq!(p.delay_at(1), ms(100), "首次等待 = initial");
    assert_eq!(p.delay_at(2), ms(200));
    assert_eq!(p.delay_at(3), ms(400));
    assert_eq!(p.delay_at(4), ms(800), "正好顶格");
    assert_eq!(p.delay_at(9), ms(800), "顶格后不再放大");
}

#[test]
fn backoff_saturates_instead_of_panicking() {
    // cap 给到 Duration::MAX 也不许溢出 panic：退避到巨大但有限的值
    let p = ReconnectPolicy {
        initial: ms(100),
        factor: 4,
        cap: Duration::MAX,
        max_attempts: None,
    };
    assert_eq!(
        p.delay_at(200),
        Duration::from_millis(u64::MAX),
        "饱和而非回绕"
    );
    // factor 0（病态策略）按不放大处理——不许打成零间隔热重试
    let p0 = ReconnectPolicy {
        initial: ms(50),
        factor: 0,
        cap: ms(60),
        max_attempts: None,
    };
    assert_eq!(p0.delay_at(7), ms(50));
    // attempt 0（防御面）：当作第 1 次
    assert_eq!(p0.delay_at(0), ms(50));
}

#[test]
fn default_policy_is_quiet_on_the_wire() {
    let p = ReconnectPolicy::default();
    assert_eq!(p.delay_at(1), ms(250), "首退避 250ms：服务器喘口气");
    assert!(p.delay_at(10) <= ms(4000), "4s 封顶");
    assert_eq!(
        p.max_attempts, None,
        "默认无限：座位保留到终局，回来就是原座"
    );
}
