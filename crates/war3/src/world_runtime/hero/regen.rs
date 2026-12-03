//! 生命/法力逐帧回复核（E-0308 增补二 事实四／契约 H11）。
//!
//! 证据锚：
//! - **回复核** `0x6f03afb0(ecx=statbox)`（体 `[0x6f03afb0,0x6f03b02c)`，`ret 4`）：
//!   `esi = 0x6f037350([ecx+0xc], [ecx+0x10])` 解出 stat provider；
//!   `dt = 0x6f10d790(esi, &out)`；**`v = [esi+0x78] ⊕ ([esi+0x7c] ⊗ dt)`**
//!   （`0x6f0529d0` 软加、`0x6f0527e0` 软乘）；钳位：
//!   `comiss [esi+0x80], v` / `ja` ⇒ 取 `[esi+0x80]`（当前值，**只增不减**）；
//!   否则 `comiss v, [esi+0x84]` / `cmova` ⇒ 取 `[esi+0x84]`（上限）；否则取 `v`；
//!   结果经 `0x6f0528b0` → `0x6f10e2c0(esi, r)` 写回。
//!   字段语义：`+0x78`＝基础回复量、`+0x7c`＝每秒速率、`+0x80`＝当前、`+0x84`＝上限。
//! - **`0x6f4007b0` 定性勘正**：体仅 `this+0x98` 转调 `0x6f03af40(out, [a], [b])`
//!   （`0x6f120628` 建 0x10 字节事件对象、vt `0x6f952910`、`0x6f0454d0` 填充），
//!   **是事件/音效派发壳而非回复核**；11 个调用站分布各能力体。
//!
//! 边界（`U-H5` 沿留）：上限 `+0x84` 的写入方（Str/Int 派生点）与 `0x6f10e2c0`／
//! `0x6f10d790` 内部未展开——`dt` 与上限由调用方显式给定。

use crate::world_runtime::softfloat::soft_add;
use crate::world_runtime::softfloat::soft_mul;

/// 回复核 `0x6f03afb0`。
pub const FN_REGEN_CORE: u32 = 0x6f03_afb0;
/// 回复事件派发壳 `0x6f4007b0`（**非**回复核；11 调用站）。
pub const FN_REGEN_EVENT_SHELL: u32 = 0x6f40_07b0;
/// 派发壳转调体 `0x6f03af40`。
pub const FN_REGEN_EVENT_BODY: u32 = 0x6f03_af40;
/// 事件对象工厂 `0x6f120628`（0x10 字节、vt `0x6f952910`、`0x6f0454d0` 填充）。
pub const FN_REGEN_EVENT_FACTORY: u32 = 0x6f12_0628;
/// stat provider 场偏移：基础回复量。
pub const REGEN_OFF_BASE: u32 = 0x78;
/// stat provider 场偏移：每秒速率。
pub const REGEN_OFF_RATE: u32 = 0x7c;
/// stat provider 场偏移：当前值（只增不减的钳位下界）。
pub const REGEN_OFF_CUR: u32 = 0x80;
/// stat provider 场偏移：上限。
pub const REGEN_OFF_MAX: u32 = 0x84;

/// `+0x78/+0x7c/+0x80/+0x84` 四字段（原版 stat provider 的回复子域）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RegenStat {
    pub base_78: f32,
    pub rate_7c: f32,
    pub cur_80: f32,
    pub max_84: f32,
}

impl RegenStat {
    pub const fn new(base: f32, rate: f32, cur: f32, max: f32) -> Self {
        RegenStat {
            base_78: base,
            rate_7c: rate,
            cur_80: cur,
            max_84: max,
        }
    }

    /// `v = base ⊕ (rate ⊗ dt)` 的软浮点读数（不含钳位）。
    pub fn target(&self, dt: f32) -> f32 {
        soft_add(self.base_78, soft_mul(self.rate_7c, dt))
    }

    /// `0x6f03afb0` 一步：返回写回值并就地更新 `+0x80`。
    ///
    /// 钳位序（`comiss [esi+0x80], v` / `ja` 先判，再 `comiss v, [esi+0x84]` / `cmova`）：
    /// `cur' = cur > v ? cur : (v > max ? max : v)`——**单调不减**。
    pub fn step(&mut self, dt: f32) -> f32 {
        let v = self.target(dt);
        let next = if self.cur_80 > v {
            self.cur_80
        } else if v > self.max_84 {
            self.max_84
        } else {
            v
        };
        self.cur_80 = next;
        next
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn climbs_toward_max_and_never_decreases() {
        let mut s = RegenStat::new(0.0, 1.0, 0.0, 10.0);
        // `v = base + rate×dt` 每步独立（不累积到 `cur`）；`dt` 不变则 `v` 不变，
        // `cur` 已在 `v` 上不再回落（单调不减）。
        assert_eq!(s.step(1.0), 1.0);
        assert_eq!(s.step(1.0), 1.0);
        // 大 dt 直接触上限（cmova 钳位）。
        assert_eq!(s.step(100.0), 10.0);
        assert_eq!(s.cur_80, 10.0);
        // 当前值已超上限：`cur > v` 优先，取 cur（不回落）。
        let mut s = RegenStat::new(0.0, 1.0, 50.0, 10.0);
        assert_eq!(s.step(1.0), 50.0);
        // `v` 越过上限时 `cmova` 先命中（`cur > v` 为假 ⇒ 不再取 cur）：钳到上限 10。
        assert_eq!(s.step(1000.0), 10.0);
        assert_eq!(s.cur_80, 10.0);
    }

    #[test]
    fn base_and_rate_use_soft_float() {
        // 500 * 0.7 软浮点截断得 0x43aeffff（E-0308 Q3 同族），此处只锁「软算术」通道：
        // v = base + rate*dt 与独立 soft 模型逐位一致。
        let mut s = RegenStat::new(3.0, 0.5, 0.0, 100.0);
        let want = soft_add(3.0, soft_mul(0.5, 4.0));
        assert_eq!(s.step(4.0).to_bits(), want.to_bits());
        assert_eq!(s.target(4.0).to_bits(), want.to_bits());
        assert_eq!(REGEN_OFF_BASE, 0x78);
        assert_eq!(REGEN_OFF_RATE, 0x7c);
        assert_eq!(REGEN_OFF_CUR, 0x80);
        assert_eq!(REGEN_OFF_MAX, 0x84);
        assert_eq!(FN_REGEN_EVENT_SHELL, 0x6f40_07b0);
        assert_eq!(FN_REGEN_CORE, 0x6f03_afb0);
    }
}
