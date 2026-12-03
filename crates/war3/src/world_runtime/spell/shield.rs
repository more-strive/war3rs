//! S16：多盾吸收 `0x2b..0x32` 升序扫描、Spell Shield 最低优先级与
//! `0xd0174` 移动目标重置、寻路节流门（`U-S16-③` 结清）。
//!
//! 证据（`docs/evidence/e0310.md` 增补四 事实三；`e0256-e0310-prod-order-static.txt` §3
//! 18 条 + `e0256-e0310-prod-order-emu.txt` §5/§6 17 条）。
//!
//! **多盾扫描体 `0x6f46e2a0`**：盾表头 `lea ebx,[ecx+0x1dc]`，按类型 `0x2b..0x32`
//! （8 类）**升序**扫描；逐盾调 `vt+0x17c`（取类型）/ `vt+0x180`（吸收）；
//! 链沿 `[+0x24]/[+0x28]` 句柄对遍历。Spell Shield 的类型 `0x32` 是域内**最大**值，
//! 故**最后匹配＝最低优先级**。
//!
//! 吸收处理器先过 `0x6f66e610`（盾激活门），通过后调 `vt+0x378`（消耗体
//! `0x6f3ecdc0` → `0x6f5eb7c0` 冷却/耗蓝门，no-mana 旗 `0x2000000`）**恰一次**；
//! 攻击者侧过滤 `vt+0x1d8` / `vt+0x1f8`。
//!
//! 真字节门序（V 序列）：归属单位死亡位 → 拒且**不消耗**；能力禁用位 `[+0x20]&0x200`
//! → 拒且不消耗；盾未激活 → 拒且不消耗；攻击者存在但两过滤皆假 → 拒且不消耗；
//! 无攻击者或过滤通过 → 吸收并消耗**一次**。域外类型（如 `0x33`）**根本不评估**。
//!
//! **显式边界**：`vt+0x180` 的逐类吸收体与 `0x6f5eb7c0` 的耗蓝/冷却细节未展开
//! （`U-S21` 续）。

/// 盾类型域下界（`0x2b`）。
pub const SHIELD_TYPE_MIN: u32 = 0x2B;
/// 盾类型域上界（`0x32`，Spell Shield 占此值）。
pub const SHIELD_TYPE_MAX: u32 = 0x32;
/// Spell Shield 的盾类型（域内最大 → 最低优先级）。
pub const SPELL_SHIELD_TYPE: u32 = 0x32;
/// 能力 `+0x20` 的「禁用」位（`0x200`）。
pub const ABIL_FLAG_DISABLED: u32 = 0x200;
/// 消耗体的 no-mana 旗（`0x2000000`）。
pub const NO_MANA_FLAG: u32 = 0x200_0000;

/// 单面盾（顺序无关，扫描时按类型升序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShieldEntry {
    /// `vt+0x17c` 盾类型。
    pub kind: u32,
    /// `0x6f66e610` 激活门。
    pub active: bool,
}

/// 一次命中在盾链上的外部条件。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShieldHit {
    /// 归属单位死亡位（`[+0x5c] & 0x100`）。
    pub owner_dead: bool,
    /// 能力 `[+0x20] & 0x200`。
    pub ability_disabled: bool,
    /// 是否存在攻击者。
    pub attacker_present: bool,
    /// 攻击者过滤（`vt+0x1d8` 或 `vt+0x1f8`）。
    pub attacker_passes: bool,
}

impl ShieldHit {
    /// 常规命中（无攻击者）。
    pub fn no_attacker() -> Self {
        ShieldHit {
            owner_dead: false,
            ability_disabled: false,
            attacker_present: false,
            attacker_passes: false,
        }
    }
}

/// 吸收结论。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShieldOutcome {
    /// 是否吸收。
    pub absorbed: bool,
    /// `vt+0x378` 消耗次数（0 或 1）。
    pub consumed: u32,
    /// 被评估的盾数（域外不算）。
    pub evaluated: u32,
}

/// 多盾吸收（`0x6f46e2a0`）：升序扫描、首个可吸收即短路。
pub fn absorb_with_shields(shields: &[ShieldEntry], hit: ShieldHit) -> ShieldOutcome {
    let mut order: Vec<usize> = (0..shields.len()).collect();
    order.sort_by_key(|i| shields[*i].kind);
    let mut evaluated = 0;
    for idx in order {
        let s = shields[idx];
        if s.kind < SHIELD_TYPE_MIN || s.kind > SHIELD_TYPE_MAX {
            continue;
        }
        evaluated += 1;
        if hit.owner_dead || hit.ability_disabled || !s.active {
            return ShieldOutcome {
                absorbed: false,
                consumed: 0,
                evaluated,
            };
        }
        if hit.attacker_present && !hit.attacker_passes {
            return ShieldOutcome {
                absorbed: false,
                consumed: 0,
                evaluated,
            };
        }
        return ShieldOutcome {
            absorbed: true,
            consumed: 1,
            evaluated,
        };
    }
    ShieldOutcome {
        absorbed: false,
        consumed: 0,
        evaluated,
    }
}

/// `CAbilityMove` 的 `0xd0174` 移动目标重置（`vt+0x0c` ＝ `OnEvent@0x6f5e02f0`，
/// 分派臂 `0x6f5e0460` → 实现 `0x6f5e2190`）。
pub const ORDER_MOVE_TARGET: u32 = 0xD01_74;
/// `CAbilityMove::OnEvent` 入口。
pub const MOVE_ON_EVENT: u32 = 0x6F5E_02F0;
/// `0xd0174` 分派臂。
pub const MOVE_TARGET_ARM: u32 = 0x6F5E_0460;
/// `0xd0174` 落地体。
pub const MOVE_TARGET_IMPL: u32 = 0x6F5E_2190;

/// 移动目标重置的可观察动作。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoveTargetReset {
    /// 先注销 `[+0x90]` 订阅。
    pub unsubscribe_90: bool,
    /// 取 `[+0x30]` 归属单位。
    pub owner_30: i32,
    /// 设置新的移动目标。
    pub set_target: bool,
}

/// `0xd0174` 落地：注销旧订阅 → 取归属 → 设新目标。
pub fn apply_move_target_reset(owner: i32) -> MoveTargetReset {
    MoveTargetReset {
        unsubscribe_90: true,
        owner_30: owner,
        set_target: true,
    }
}

/// 寻路节流门的默认周期（`0x6f9612ec = 0x0000000a`）。
pub const PATH_THROTTLE_PERIOD: u32 = 0x0A;

/// 节流结论。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThrottleVerdict {
    /// 是否放行。
    pub allowed: bool,
    /// 距时基的经过量（放行时＝周期，节流时＝余隙）。
    pub elapsed: u32,
}

/// 寻路节流门 `0x6f115060`（纯时间门，零外部调用）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PathThrottle {
    /// 周期（毫秒）。
    pub period: u32,
    /// 上次放行时基。
    stored: Option<u32>,
}

impl PathThrottle {
    /// 以默认周期建门。
    pub fn new() -> Self {
        PathThrottle {
            period: PATH_THROTTLE_PERIOD,
            stored: None,
        }
    }

    /// 以指定周期建门。
    pub fn with_period(period: u32) -> Self {
        PathThrottle {
            period,
            stored: None,
        }
    }

    /// 当前时基。
    pub fn stored(&self) -> Option<u32> {
        self.stored
    }

    /// `allow(now)`：首帧放行并记时基；未满周期节流并输出余隙；
    /// 满周期放行并推进时基；时基回绕（`stored > now`）重算 `stored = now - period`
    /// 后**落穿主判**（`d = period ≥ period` → 放行且终值 `stored = now`，
    /// e0310.md §9.3 公式：`if (stored > now) stored = now - T; d = now - stored;
    /// if (d < T) return 0; stored = now; return 1`）。
    pub fn allow(&mut self, now: u32) -> ThrottleVerdict {
        let period = self.period;
        let Some(stored) = self.stored else {
            self.stored = Some(now);
            return ThrottleVerdict {
                allowed: true,
                elapsed: period,
            };
        };
        let stored = if stored > now {
            // 时基回绕：按 now-T 重算后落穿主判（非提前返回）。
            let s = now.wrapping_sub(period);
            self.stored = Some(s);
            s
        } else {
            stored
        };
        let elapsed = now.wrapping_sub(stored);
        if elapsed >= period {
            self.stored = Some(now);
            ThrottleVerdict {
                allowed: true,
                elapsed: period,
            }
        } else {
            ThrottleVerdict {
                allowed: false,
                elapsed,
            }
        }
    }
}

impl Default for PathThrottle {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shield(kind: u32) -> ShieldEntry {
        ShieldEntry { kind, active: true }
    }

    #[test]
    fn multi_shield_vectors() {
        // 空表 → 0、零评估。
        let o = absorb_with_shields(&[], ShieldHit::no_attacker());
        assert_eq!(
            o,
            ShieldOutcome {
                absorbed: false,
                consumed: 0,
                evaluated: 0
            }
        );
        // 单盾(0x32)吸收成功 → 1、评估 1、消耗 1。
        let o = absorb_with_shields(&[shield(SPELL_SHIELD_TYPE)], ShieldHit::no_attacker());
        assert!(o.absorbed);
        assert_eq!(o.consumed, 1);
        assert_eq!(o.evaluated, 1);
        // 盾未激活 → 拒且不消耗。
        let o = absorb_with_shields(
            &[ShieldEntry {
                kind: 0x32,
                active: false,
            }],
            ShieldHit::no_attacker(),
        );
        assert!(!o.absorbed);
        assert_eq!(o.consumed, 0);
        assert_eq!(o.evaluated, 1);
        // 0x2b 域内且命中（升序首类）。
        let o = absorb_with_shields(&[shield(SHIELD_TYPE_MIN)], ShieldHit::no_attacker());
        assert!(o.absorbed);
        assert_eq!(o.evaluated, 1);
        // 0x33 域外 → 不评估不吸收。
        let o = absorb_with_shields(&[shield(0x33)], ShieldHit::no_attacker());
        assert!(!o.absorbed);
        assert_eq!(o.evaluated, 0);
        // 升序：0x2b 先于 0x32 被评估（乱序输入亦然）。
        let o = absorb_with_shields(
            &[shield(SPELL_SHIELD_TYPE), shield(SHIELD_TYPE_MIN)],
            ShieldHit::no_attacker(),
        );
        assert!(o.absorbed);
        assert_eq!(o.evaluated, 1, "首个（最小类型）命中即短路");
    }

    #[test]
    fn shield_gate_vectors() {
        let s = [shield(SPELL_SHIELD_TYPE)];
        // 归属死亡 → 拒、不消耗。
        let o = absorb_with_shields(
            &s,
            ShieldHit {
                owner_dead: true,
                ..ShieldHit::no_attacker()
            },
        );
        assert!(!o.absorbed);
        assert_eq!(o.consumed, 0);
        // 能力禁用位。
        let o = absorb_with_shields(
            &s,
            ShieldHit {
                ability_disabled: true,
                ..ShieldHit::no_attacker()
            },
        );
        assert!(!o.absorbed);
        assert_eq!(o.consumed, 0);
        // 攻击者存在但两过滤皆假。
        let o = absorb_with_shields(
            &s,
            ShieldHit {
                attacker_present: true,
                attacker_passes: false,
                ..ShieldHit::no_attacker()
            },
        );
        assert!(!o.absorbed);
        assert_eq!(o.consumed, 0);
        // 攻击者 vt+0x1d8 为真 → 放行并消耗 1 次。
        let o = absorb_with_shields(
            &s,
            ShieldHit {
                attacker_present: true,
                attacker_passes: true,
                ..ShieldHit::no_attacker()
            },
        );
        assert!(o.absorbed);
        assert_eq!(o.consumed, 1);
    }

    #[test]
    fn move_target_reset_vector() {
        let p = apply_move_target_reset(0x1000_0550);
        assert!(p.unsubscribe_90);
        assert_eq!(p.owner_30, 0x1000_0550);
        assert!(p.set_target);
        assert_eq!(ORDER_MOVE_TARGET, 0xD0174);
        assert_eq!(MOVE_TARGET_IMPL, 0x6F5E_2190);
    }

    #[test]
    fn throttle_vectors() {
        let mut t = PathThrottle::new();
        assert_eq!(t.period, 10);
        // 首帧 now=10 → 放行、记时基 10。
        let v = t.allow(10);
        assert!(v.allowed);
        assert_eq!(v.elapsed, 10);
        assert_eq!(t.stored(), Some(10));
        // now=11 → 节流、输出余隙 1。
        let v = t.allow(11);
        assert!(!v.allowed);
        assert_eq!(v.elapsed, 1);
        assert_eq!(t.stored(), Some(10));
        // now=20 → 放行、推进时基 20。
        let v = t.allow(20);
        assert!(v.allowed);
        assert_eq!(v.elapsed, 10);
        assert_eq!(t.stored(), Some(20));
        // 回绕（now=15 < stored=20）：重算 stored=now-period=5 后落穿主判——
        // d=10 满周期放行、终值 stored=now（e0310.md §9.3 公式；真字节「时基
        // 回绕按 now-T 重算后仍满周期放行」）。
        let v = t.allow(15);
        assert!(v.allowed);
        assert_eq!(v.elapsed, 10);
        assert_eq!(t.stored(), Some(15));
        // 回绕后未满周期：now=20 对 stored=15 余隙 5 → 节流（锁终值语义）。
        let v = t.allow(20);
        assert!(!v.allowed);
        assert_eq!(v.elapsed, 5);
        assert_eq!(t.stored(), Some(15));
    }
}
