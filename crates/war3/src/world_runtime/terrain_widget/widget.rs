//! Widget 四类虚槽生命与坐标链（E-0314 契约 T4 / T5；Q4 60 读＋190 写＋180 坐标全闭）。
//!
//! 勘正边界（K-1）：本模块严格按 `Game.dll` 盘面常量 `DAT_6fb593e0 = 0.4f`（`0x3ecccccd`）＋
//! `DAT_6fb59398 = 0.001f`（`0x3a83126f`）实现 `CDestructable`/`CItem` 致死门，**不越界修改**
//! `e0247.md` 及 `receive_damage.rs`/`entity_store.rs`/`trigger_events.rs` 的既有 `0.1f`。

use crate::world_runtime::softfloat::{soft_add, soft_mul, soft_sub};

use super::{clamp3, grow32};

/// `GetWidgetLife` JASS 入口。
pub const FN_GET_WIDGET_LIFE: u32 = 0x6F1E_6730;
/// `SetWidgetLife` JASS 入口。
pub const FN_SET_WIDGET_LIFE: u32 = 0x6F1F_7DB0;
/// `GetWidgetX` JASS 入口。
pub const FN_GET_WIDGET_X: u32 = 0x6F1E_6760;
/// `GetWidgetY` JASS 入口。
pub const FN_GET_WIDGET_Y: u32 = 0x6F1E_67A0;
/// 句柄解析门 `FUN_6f1d17d0`。
pub const FN_RESOLVE_WIDGET: u32 = 0x6F1D_17D0;
/// `DAT_6fb593e0`：dstr/item 致死门阈值（`0.4f`）。
pub const DEATH_GATE_LIFE: f32 = f32::from_bits(0x3ECC_CCCD);
/// `DAT_6fb59398`：dstr/item 致死门容差带（`0.001f`）。
pub const DEATH_GATE_EPS: f32 = f32::from_bits(0x3A83_126F);

/// 四类 Widget 虚表类别（RTTI 钉值见 `e0314.md` Q4）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WidgetKind {
    /// `CUnit`（vt `0x6fa4a704`；无 0.4 致死门）。
    Unit,
    /// `CDestructable`（vt `0x6fa4ffbc`；致死门→`FUN_6f6a3bb0`，每次 Set 发 `FUN_6f6337a0`）。
    Destructable,
    /// `CItem`（vt `0x6fa4a2ec`；致死门→`FUN_6f63a1f0`，不发 `FUN_6f6337a0`）。
    Item,
    /// `CWidget` 基类（vt `0x6fa49f4c`；Get 返 0.0f，Set 空体，位置返 0.0f）。
    Base,
}

/// 生命写链事件序列（与 `probe_e0314_terrain_widget_emu.py::EV_OF` 逐项对应）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WidgetEvent {
    /// 属性修正链取值 `FUN_6f108e10`。
    Scale,
    /// 属性修正链复位 `FUN_6f108e40`。
    Reset,
    /// 差报分发 `FUN_6f10e820`。
    Diff,
    /// 生命变化事件 `FUN_6f6337a0`（键 `0xd01e6`）。
    Event,
    /// 致死处理（dstr `FUN_6f6a3bb0` / item `FUN_6f63a1f0`）。
    Death,
}

/// `CUnit` 生命 stat 块（`+0x78 base / +0x7c bonus / +0x80 lo / +0x84 hi`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnitLifeStat {
    pub base: f32,
    pub bonus: f32,
    pub lo: f32,
    pub hi: f32,
    /// 修正链倍数（`FUN_6f108e10`；U-5 默认 `1.0f`）。
    pub scale: f32,
}

/// `CDestructable`/`CItem` 生命域 `FloatMiniB`（`+4 life / +8 lo / +0xc hi`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MiniFloatLife {
    pub life: f32,
    pub lo: f32,
    pub hi: f32,
}

/// 位置代理 provider 现位（`FUN_6f03ebf0`：`pos(v) = base + vel * v`）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WidgetPosAgent {
    pub bx: f32,
    pub by: f32,
    pub vx: f32,
    pub vy: f32,
}

/// 单个 Widget 对象记录（覆盖 Q4 四类虚槽）。
#[derive(Debug, Clone, PartialEq)]
pub struct WidgetRecord {
    pub kind: WidgetKind,
    pub unit_stat: UnitLifeStat,
    pub mini: MiniFloatLife,
    pub agent: WidgetPosAgent,
    pub last_events: Vec<WidgetEvent>,
}

impl WidgetRecord {
    pub fn new(
        kind: WidgetKind,
        life: f32,
        lo: f32,
        hi: f32,
        bonus: f32,
        pos: (f32, f32),
        vel: (f32, f32),
    ) -> Self {
        Self {
            kind,
            unit_stat: UnitLifeStat {
                base: life,
                bonus,
                lo,
                hi,
                scale: 1.0f32,
            },
            mini: MiniFloatLife { life, lo, hi },
            agent: WidgetPosAgent {
                bx: pos.0,
                by: pos.1,
                vx: vel.0,
                vy: vel.1,
            },
            last_events: Vec::new(),
        }
    }

    #[inline]
    fn unit_eff(&self) -> f32 {
        soft_add(
            self.unit_stat.base,
            soft_mul(self.unit_stat.bonus, self.unit_stat.scale),
        )
    }

    /// `GetWidgetLife`（`vt+0x12c`）：
    /// - `Unit`：夹取 `clamp(base + bonus * scale, lo, hi)`；
    /// - `Destructable`/`Item`：原值直读不夹取；
    /// - `Base`：`0.0f`。
    pub fn get_life(&self) -> f32 {
        match self.kind {
            WidgetKind::Unit => clamp3(self.unit_eff(), self.unit_stat.lo, self.unit_stat.hi),
            WidgetKind::Destructable | WidgetKind::Item => self.mini.life,
            WidgetKind::Base => 0.0f32,
        }
    }

    /// `SetWidgetLife`（`vt+0x124`），返回本次调用产生的事件序列。
    pub fn set_life(&mut self, v: f32) -> Vec<WidgetEvent> {
        let mut ev = Vec::new();
        match self.kind {
            WidgetKind::Unit => {
                // `comiss new, 0; cmova`：NaN 与非正值均归 0。
                let v2 = if v > 0.0f32 { v } else { 0.0f32 };
                let cur = clamp3(self.unit_eff(), self.unit_stat.lo, self.unit_stat.hi);
                let delta = soft_sub(v2, cur);
                let baked = clamp3(self.unit_eff(), self.unit_stat.lo, self.unit_stat.hi);
                self.unit_stat.base =
                    clamp3(soft_add(baked, delta), self.unit_stat.lo, self.unit_stat.hi);
                ev.extend_from_slice(&[
                    WidgetEvent::Scale,
                    WidgetEvent::Scale,
                    WidgetEvent::Reset,
                    WidgetEvent::Diff,
                    WidgetEvent::Event,
                ]);
            }
            WidgetKind::Destructable | WidgetKind::Item => {
                // Item：`comiss 0, new; cmovbe`（NaN 保留，仅负值夹到 0）；Destructable 直通。
                let v2 = if self.kind == WidgetKind::Destructable {
                    v
                } else if !(0.0f32 > v) {
                    v
                } else {
                    0.0f32
                };
                let old = self.mini.life;
                self.mini.life = clamp3(v2, self.mini.lo, self.mini.hi);
                let d_bits = soft_sub(self.mini.life, DEATH_GATE_LIFE).to_bits() & 0x7FFF_FFFF;
                let d = f32::from_bits(d_bits);
                if (!(self.mini.life > DEATH_GATE_LIFE) || !(DEATH_GATE_EPS <= d))
                    && !(DEATH_GATE_LIFE >= old)
                {
                    ev.push(WidgetEvent::Death);
                }
                if self.kind == WidgetKind::Destructable {
                    ev.push(WidgetEvent::Event);
                }
            }
            WidgetKind::Base => {}
        }
        self.last_events = ev.clone();
        ev
    }

    /// `GetWidgetX/Y`（`vt+0xb8 → FUN_6f03b720 → FUN_6f03d790`）：
    /// `pos(v) = base + vel*v` → 指数域非零才 ×32 → 软加域原点 `(min_x, min_y)`，`z = 0.0`。
    pub fn get_pos(&self, min_x: f32, min_y: f32) -> (f32, f32, f32) {
        if self.kind == WidgetKind::Base {
            return (0.0f32, 0.0f32, 0.0f32);
        }
        let v = self.unit_stat.scale;
        let xr = soft_add(self.agent.bx, soft_mul(self.agent.vx, v));
        let yr = soft_add(self.agent.by, soft_mul(self.agent.vy, v));
        let x = soft_add(f32::from_bits(grow32(xr.to_bits())), min_x);
        let y = soft_add(f32::from_bits(grow32(yr.to_bits())), min_y);
        (x, y, 0.0f32)
    }
}
