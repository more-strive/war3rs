//! 调度时间统一为整数微秒；只在 JASS real 秒边界转换。
//! 微秒是本引擎的量化精度（非原版 parity 声明）：就近舍入，不足半微秒归零。
//! 20Hz 的 0.05、常见的 0.1/0.25/1 秒都可精确累计，不随运行时长丢低位。

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Time(u64);

impl Time {
    /// native 的非有限/负 timeout 防御性视为零；超大有限值饱和，永不回绕。
    pub(super) fn from_seconds(seconds: f32) -> Self {
        if !seconds.is_finite() || seconds <= 0.0 {
            return Self::default();
        }
        Self((f64::from(seconds) * 1_000_000.0 + 0.5) as u64)
    }

    pub(super) fn seconds(self) -> f32 {
        (self.0 as f64 / 1_000_000.0) as f32
    }

    pub(super) fn plus(self, duration: Self) -> Self {
        Self(self.0.saturating_add(duration.0))
    }

    pub(super) fn since(self, earlier: Self) -> Self {
        Self(self.0.saturating_sub(earlier.0))
    }
}

#[cfg(test)]
mod tests {
    use super::Time;

    #[test]
    fn quantization_and_extreme_values_are_explicit() {
        assert_eq!(Time::from_seconds(0.000_001_4), Time(1));
        assert_eq!(Time::from_seconds(0.000_001_6), Time(2));
        for seconds in [-1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(Time::from_seconds(seconds), Time::default());
        }
        assert_eq!(Time::from_seconds(f32::MAX).plus(Time(1)), Time(u64::MAX));
        assert_eq!(Time(1).since(Time(2)), Time::default());
    }
}
