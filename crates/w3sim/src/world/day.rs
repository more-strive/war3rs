//! 昼夜时钟（3.8/夜视闭账刀）：世界钟按固定速率推进，夜判据 = 引擎
//! 口径 18:00–06:00。数据真值 = 底表 `Units\MiscData.txt` 三键
//! **DayLength=480 / Dawn=6 / Dusk=18**（1.27 war3.mpq 与 War3Patch.mpq
//! 两档一致，DotA 未覆盖——图内 war3mapMisc 只有 HeroFactorXP）。
//!
//! 消费面：server 雾视野（[`crate::Def::sight`]——`night_vision` 自
//! 3.1 接线起是死数据，本刀起生效）；objdata 的 `RegenType::night/blight`
//! 门跨 crate 消费归后续刀（时钟在 sim、门在 objdata，桥侧换算）。
//!
//! 确定性：f32 定率累加 + 脚本跳变（SetTimeOfDay）都是世界的确定函数，
//! 钟入世界哈希（跳变是模拟输入，先例：buff 施加）。

use crate::entity::UnitDefinition;

/// 模拟步长（秒）——20Hz。w3sim 首个秒基常量：是**速率常量**而非墙钟
/// 读数（§5.5「墙钟只进报告」不冲突），与 w3bridge/w3net 的 TICK 同源
pub const TICK_SECONDS: f32 = 0.05;
/// 一整个昼夜的现实秒数（底表 DayLength=480）
pub const DEFAULT_DAY_SECS: f32 = 480.0;
/// 黎明小时（底表 Dawn=6）
pub const DEFAULT_DAWN: f32 = 6.0;
/// 黄昏小时（底表 Dusk=18）
pub const DEFAULT_DUSK: f32 = 18.0;
/// 开局钟位（小时）。**假设档**：社区口径 8:00 待真机探针；真图自证
/// ——DotA 脚本在 init 期 `SetFloatGameState(TIME_OF_DAY, 6.00)` 跳到 6:00
pub const START_HOUR: f32 = 8.0;

/// 昼夜周期参数（misc 三键；默认 = 底表真值）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DayCycle {
    /// 一整个昼夜的现实秒数（480）
    pub day_secs: f32,
    /// 黎明小时（`t < dawn` 为夜）
    pub dawn: f32,
    /// 黄昏小时（`t >= dusk` 为夜）
    pub dusk: f32,
}

impl Default for DayCycle {
    fn default() -> Self {
        Self {
            day_secs: DEFAULT_DAY_SECS,
            dawn: DEFAULT_DAWN,
            dusk: DEFAULT_DUSK,
        }
    }
}

impl DayCycle {
    /// 每 tick 的钟推进（小时）= 24 × 步长 / 日长。日长非正/非有限 → 0
    /// （时钟静止——防御，正常数据不会走到）
    pub fn per_tick(&self) -> f32 {
        if self.day_secs.is_finite() && self.day_secs > 0.0 {
            24.0 * TICK_SECONDS / self.day_secs
        } else {
            0.0
        }
    }

    /// 夜判定：`t >= dusk || t < dawn`（war3 夜 = 18:00–06:00）
    pub fn is_night(&self, t: f32) -> bool {
        t >= self.dusk || t < self.dawn
    }
}

impl UnitDefinition {
    /// 当前视野半径（昼夜消费面）：夜 = `night_vision`（usight 列），
    /// 昼 = `base.vision`。夜视小于昼视是常态（hfoo 1400/800）——夜战雾收窄
    pub fn sight(&self, night: bool) -> f32 {
        if night {
            self.night_vision
        } else {
            self.base.vision
        }
    }
}

#[cfg(test)]
mod tests;
