//! E-0324 契约 D1：可破坏物 `CDestructable` 生命周期、创建参数钳制与属性核（21 native）。
//!
//! 严格按 `docs/evidence/e0324.md` §②／契约 D1 与 `evidence/summaries/e0324-doodad-audio-emu.txt`
//! Q2-A..E 实测真字节向量落码：
//! - 度转弧走 `world_runtime::softfloat::soft_mul(deg, f32::from_bits(0x3c8efa35))`（Q2-A1..A6）；
//! - `fixedRot >= 0.0f` 覆写传入 `face`（同乘 π/180）；
//! - `scale` 硬钳 `[0.1f, 10.0f]`；`variation` 无符号夹取 `min(u32(var), numVar - 1)`；
//! - 非 Z 采样层 `ground_z_tier(radius)`：`|r| < 0.001f → -2`，否则 `min(trunc(r * 0.0078125f), 3)`（Q2-B1..B5）；
//! - `GetDestructableLife` 先判 `is_dead()`（`0.0f >= life`），死态强制返 `0.0f`（Q2-C3）；
//! - `DestructableRestoreLife` 活态 no-op、死态 `|0 - req| < 0.001f → maxLife` 否则 `max(req, 0.5f)`、
//!   `birth` 播 `0` 排 `4` 否则直播 `4`（Q2-D1..D6）；
//! - `SetDestructableMaxLife` `delta == 0.0f` 早退，否则按 `life / oldMax` 比例缩放并夹下限
//!   `isDead ? 0.0f : 1.0f`（Q2-E1..E4）。

use std::collections::BTreeMap;

use crate::world_runtime::softfloat::soft_mul;

/// 度转弧常量位型（`0x6fb5943c = 0x3c8efa35 = π/180`）。
pub const DEG2RAD_BITS: u32 = 0x3c8e_fa35;
/// `scale` 下限（`0x6f96fc34 = 0x3dcccccd = 0.1f`）。
pub const SCALE_MIN: f32 = f32::from_bits(0x3dcc_cccd);
/// `scale` 上限（`0x6f97b4a0 = 0x41200000 = 10.0f`）。
pub const SCALE_MAX: f32 = f32::from_bits(0x4120_0000);
/// `DestructableRestoreLife` 零容差（`0x6fb59398 = 0x3a83126f = 0.001f`）。
pub const RESTORE_ZERO_EPS: f32 = f32::from_bits(0x3a83_126f);
/// `DestructableRestoreLife` 非零下限（`0x6fb593ec = 0x3f000000 = 0.5f`）。
pub const RESTORE_LIFE_FLOOR: f32 = f32::from_bits(0x3f00_0000);
/// `GetZ_2900` 零半径容差（`0x6f956678 = 0x3a83126f = 0.001f`）。
pub const GETZ_ZERO_EPS: f32 = f32::from_bits(0x3a83_126f);
/// `GetZ_2900` 倒数常量 `1/128`（`0x6f952108 = 0x3c000000 = 0.0078125f`）。
pub const GETZ_INV_128: f32 = f32::from_bits(0x3c00_0000);

/// `CDestructable +0x20` 位域：`bit0` = hidden（`Show` 清 / `Hide` 置）。
pub const DEST_FLAG_HIDDEN: u32 = 0x1;
/// `CDestructable +0x20` 位域：`bit3` = invulnerable（`SetInvulnerable` 读写）。
pub const DEST_FLAG_INVULNERABLE: u32 = 0x8;

/// 动画索引常量（`DestructableRestoreLife` / `CreateFull`）。
pub const DEST_ANIM_BIRTH: u32 = 0;
pub const DEST_ANIM_DEATH: u32 = 1;
pub const DEST_ANIM_STAND: u32 = 4;

/// 句柄域基址（独立于 unit/item/camera/fog 域）。
pub const DESTRUCTABLE_HANDLE_BASE: i32 = 0x2F40_0000;

/// 软浮点度转弧（`0x6f0527e0(deg, 0x6fb5943c)`；Q2-A1..A6）。
#[inline]
pub fn deg_to_rad_soft(deg: f32) -> f32 {
    soft_mul(deg, f32::from_bits(DEG2RAD_BITS))
}

/// `CDestructable_GetZ_2900`（`0x6f6a2900`）地形高度采样层号（Q2-B1..B5）。
#[inline]
pub fn ground_z_tier(radius: f32) -> i32 {
    if radius.abs() < GETZ_ZERO_EPS {
        -2
    } else {
        let scaled = (radius * GETZ_INV_128) as i32;
        scaled.min(3)
    }
}

/// `scale` 硬钳 `[0.1f, 10.0f]`。
#[inline]
pub fn clamp_scale(scale: f32) -> f32 {
    scale.clamp(SCALE_MIN, SCALE_MAX)
}

/// `variation` 无符号夹取 `min(u32(var), numVar - 1)`（负数回绕为最大变体）。
#[inline]
pub fn clamp_variation_unsigned(variation: i32, num_var: u32) -> u8 {
    if num_var == 0 {
        return 0;
    }
    let max_idx = num_var - 1;
    let clamped = (variation as u32).min(max_idx);
    clamped.min(u8::MAX as u32) as u8
}

/// `DestructableData.slk` 行元数据（供 `Create*Destructable*` / `GetDestructableName` 消费）。
#[derive(Debug, Clone, PartialEq)]
pub struct DestructableTypeInfo {
    /// SLK 缓存名（`0x6f6a5240`，`+0xb4`）。
    pub name: String,
    /// 活创默认最大生命（`[row+0x6c]`）。
    pub max_life: f32,
    /// `[row+0x90]`：`>= 0.0f` 时覆写传入 `face`（度）；`< 0.0f` 不覆写。
    pub fixed_rot: f32,
    /// 变体总数（用于无符号 `variation` 夹取）。
    pub num_var: u32,
    /// `[row+0x50]` 碰撞半径（非 Z 创建的 `ground_z_tier` 采样输入）。
    pub radius: f32,
    /// 默认视野遮挡高度（`+0x40`）。
    pub occluder_height: f32,
    /// 是否轻量装饰物（死创时非轻量才播 Death 动画）。
    pub lightweight: bool,
}

impl Default for DestructableTypeInfo {
    fn default() -> Self {
        Self {
            name: String::new(),
            max_life: 100.0,
            fixed_rot: -1.0,
            num_var: 1,
            radius: 0.0,
            occluder_height: 0.0,
            lightweight: false,
        }
    }
}

/// 可破坏物动画调用记录（headless 可观测面）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DestAnimOp {
    /// `vt+0x8c` (`SetAnimByIndex`)。
    SetIdx(u32),
    /// `vt+0x90` (`QueueAnimByIndex`)。
    QueueIdx(u32),
    /// `SetDestructableAnimation`（`mode = 0`，空白分词后的 token 列表）。
    SetNamed(Vec<String>),
    /// `QueueDestructableAnimation`（`mode = 2`，空白分词后的 token 列表）。
    QueueNamed(Vec<String>),
}

/// 单个 `CDestructable` 对象状态（对位 `e0324.md` §② 字段偏移）。
#[derive(Debug, Clone, PartialEq)]
pub struct DestructableRecord {
    pub handle: i32,
    /// `+0x30` 4CC `typeId`。
    pub type_id: u32,
    /// SLK 名缓存（`GetDestructableName`）。
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    /// 地面高度采样使用的层号（非 Z 版写入；显式 Z 版为 `None`）。
    pub sampled_z_tier: Option<i32>,
    /// 朝向弧度（`deg_to_rad_soft` 结果）。
    pub face_rad: f32,
    pub scale: f32,
    /// `+0x54` 变体号。
    pub variation: u8,
    /// `+0x20` 位域（`bit0`=hidden、`bit3`=invulnerable）。
    pub flags: u32,
    /// `+0x40` 视野遮挡高度。
    pub occluder_height: f32,
    /// `+0x5c` 动画速率。
    pub anim_speed: f32,
    /// `+0x64` 当前生命（`FloatMiniB`）。
    pub life: f32,
    /// `+0x6c` 最大生命。
    pub max_life: f32,
    /// `RemoveDestructable` (`vt+0x5c`) 销毁请求旗（置 true 后句柄解析失效）。
    pub removed: bool,
    /// 动画命令轨迹（供测试核对 Birth/Death/Stand 及 `Set/QueueDestructableAnimation`）。
    pub anim_log: Vec<DestAnimOp>,
    /// `SetDestructableOccluderHeight` 触发的视野树刷新次数（U2 钩子）。
    pub occluder_refresh_count: u32,
    /// 寻路脚印切换触发次数（U2 钩子，生死/复活时更新）。
    pub pathing_toggle_count: u32,
    /// `SetLife` / `SetMaxLifeRaw` 写入调用计次（对拍 Q2-E1..E4 `calls=0/2`）。
    pub life_write_calls: u32,
}

impl DestructableRecord {
    /// `CDestructable::IsDead`（`vt+0x13c = 0x6f635550`：`0.0f >= life`）。
    #[inline]
    pub fn is_dead(&self) -> bool {
        0.0f32 >= self.life
    }

    /// `GetDestructableLife`（`0x6f1e1f70`）：死态强制返回 `0.0f`（Q2-C3）。
    #[inline]
    pub fn life_for_jass(&self) -> f32 {
        if self.is_dead() {
            0.0
        } else {
            self.life
        }
    }

    /// `ShowDestructable`（Q2-C1：`show=true` 清 bit0，`show=false` 置 bit0）。
    pub fn set_visible(&mut self, show: bool) {
        if show {
            self.flags &= !DEST_FLAG_HIDDEN;
        } else {
            self.flags |= DEST_FLAG_HIDDEN;
        }
    }

    #[inline]
    pub fn is_visible(&self) -> bool {
        (self.flags & DEST_FLAG_HIDDEN) == 0
    }

    /// `SetDestructableInvulnerable`（Q2-C2：读写 `+0x20 bit3`）。
    pub fn set_invulnerable(&mut self, invuln: bool) {
        if invuln {
            self.flags |= DEST_FLAG_INVULNERABLE;
        } else {
            self.flags &= !DEST_FLAG_INVULNERABLE;
        }
    }

    /// `IsDestructableInvulnerable`（`(+0x20 >> 3) & 1`）。
    #[inline]
    pub fn is_invulnerable(&self) -> bool {
        ((self.flags >> 3) & 1) != 0
    }

    /// `SetDestructableOccluderHeight`（Q2-C6：写 `+0x40` 并递增视野树刷新计数）。
    pub fn set_occluder_height(&mut self, height: f32) {
        self.occluder_height = height;
        self.occluder_refresh_count = self.occluder_refresh_count.wrapping_add(1);
    }

    /// `SetDestructableAnimationSpeed`（Q2-C7：写 `+0x5c`）。
    pub fn set_anim_speed(&mut self, speed: f32) {
        self.anim_speed = speed;
    }

    /// `SetDestructableLife` / `KillDestructable`（`vt+0x124`）：
    /// 写当前生命并记录写入次数；若由活转死则更新寻路脚印计数。
    pub fn set_life(&mut self, value: f32) {
        let was_dead = self.is_dead();
        let clamped = if value.is_nan() {
            value
        } else {
            value.clamp(0.0, self.max_life.max(0.0))
        };
        self.life = clamped;
        self.life_write_calls = self.life_write_calls.wrapping_add(1);
        if !was_dead && self.is_dead() {
            self.pathing_toggle_count = self.pathing_toggle_count.wrapping_add(1);
        }
    }

    /// `KillDestructable`（`0x6f1efc90`：`vt+0x124(&0.0f)`，Q2-D7）。
    pub fn kill(&mut self) {
        self.set_life(0.0);
    }

    /// `DestructableRestoreLife`（`0x6f6a6050`，Q2-D1..D6）：
    /// - 活态直接 no-op 返 `false`；
    /// - 死态：`|0.0f - req| < 0.001f` 恢复 `max_life`，否则 `max(req, 0.5f)`；
    /// - `birth` 为真播 `ANIM_BIRTH(0)` 并排队 `ANIM_STAND(4)`，否则直播 `ANIM_STAND(4)`。
    pub fn restore_life(&mut self, req: f32, birth: bool) -> bool {
        if !self.is_dead() {
            return false;
        }
        let target = if (0.0f32 - req).abs() < RESTORE_ZERO_EPS {
            self.max_life
        } else if req < RESTORE_LIFE_FLOOR {
            RESTORE_LIFE_FLOOR
        } else {
            req
        };
        self.life = target.min(self.max_life.max(target));
        self.life_write_calls = self.life_write_calls.wrapping_add(1);
        self.pathing_toggle_count = self.pathing_toggle_count.wrapping_add(1);
        if birth {
            self.anim_log.push(DestAnimOp::SetIdx(DEST_ANIM_BIRTH));
            self.anim_log.push(DestAnimOp::QueueIdx(DEST_ANIM_STAND));
        } else {
            self.anim_log.push(DestAnimOp::SetIdx(DEST_ANIM_STAND));
        }
        true
    }

    /// `SetDestructableMaxLife`（`0x6f1f4b40 → 0x6f633000(delta, mode=1)`，Q2-E1..E4）：
    /// - `delta = new_max - old_max` 为 `0.0f` 时早退不写（返 `false`）；
    /// - 否则保留 `life / old_max` 比例，更新 `max_life` 后缩放 `life`，下限夹至
    ///   `is_dead ? 0.0f : 1.0f`（写两次：`SetMaxLifeRaw`＋`SetLife`）。
    pub fn set_max_life(&mut self, new_max: f32) -> bool {
        let old_max = self.max_life;
        let delta = new_max - old_max;
        if delta == 0.0 {
            return false;
        }
        let was_dead = self.is_dead();
        let ratio = if old_max != 0.0 {
            self.life / old_max
        } else {
            0.0
        };
        self.max_life = new_max;
        let floor = if was_dead { 0.0 } else { 1.0 };
        let scaled = (ratio * new_max).max(floor).min(new_max.max(floor));
        self.life = if was_dead { 0.0 } else { scaled };
        self.life_write_calls = self.life_write_calls.wrapping_add(2);
        true
    }

    /// `SetDestructableAnimation`（`mode = 0`，空格分词 `0x6f965c00`）。
    pub fn set_animation(&mut self, anim: &str) {
        let tokens: Vec<String> = anim
            .split(' ')
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
            .collect();
        self.anim_log.push(DestAnimOp::SetNamed(tokens));
    }

    /// `QueueDestructableAnimation`（`mode = 2`，空格分词 `0x6f965c00`）。
    pub fn queue_animation(&mut self, anim: &str) {
        let tokens: Vec<String> = anim
            .split(' ')
            .filter(|s| !s.is_empty())
            .map(ToString::to_string)
            .collect();
        self.anim_log.push(DestAnimOp::QueueNamed(tokens));
    }
}

/// 可破坏物容器与 SLK 类型表。
#[derive(Debug, Clone, PartialEq)]
pub struct DestructableStore {
    pub records: BTreeMap<i32, DestructableRecord>,
    pub next_handle: i32,
    /// 可选 `DestructableData.slk` 行元数据（按 4CC 键注册）。
    pub type_table: BTreeMap<u32, DestructableTypeInfo>,
}

impl DestructableStore {
    pub fn new() -> Self {
        Self {
            records: BTreeMap::new(),
            next_handle: DESTRUCTABLE_HANDLE_BASE,
            type_table: BTreeMap::new(),
        }
    }

    /// 登记 `DestructableData.slk` 类型元数据（供测试与装载期注入）。
    pub fn register_type(&mut self, type_id: u32, info: DestructableTypeInfo) {
        self.type_table.insert(type_id, info);
    }

    /// 四枚创建原语共用构造核（`0x6f6a3650`）：
    /// - `explicit_z == None` 为非 Z 版本（调用 `ground_z_tier` 与 `z_sampler`）；
    /// - `dead == true` 为 `CreateDeadDestructable{,Z}`（初血 `0.0f`）。
    #[allow(clippy::too_many_arguments)]
    pub fn create<F>(
        &mut self,
        type_id: u32,
        x: f32,
        y: f32,
        explicit_z: Option<f32>,
        face_deg: f32,
        scale: f32,
        variation: i32,
        dead: bool,
        z_sampler: F,
    ) -> i32
    where
        F: FnOnce(i32, f32, f32) -> f32,
    {
        let info = self.type_table.get(&type_id).cloned().unwrap_or_default();
        let eff_deg = if info.fixed_rot >= 0.0 {
            info.fixed_rot
        } else {
            face_deg
        };
        let face_rad = deg_to_rad_soft(eff_deg);
        let clamped_scale = clamp_scale(scale);
        let clamped_var = clamp_variation_unsigned(variation, info.num_var);
        let (z, sampled_z_tier) = match explicit_z {
            Some(zv) => (zv, None),
            None => {
                let tier = ground_z_tier(info.radius);
                (z_sampler(tier, x, y), Some(tier))
            }
        };
        let max_life = info.max_life;
        let life = if dead { 0.0 } else { max_life };
        let is_dead = 0.0f32 >= life;

        let mut anim_log = Vec::new();
        if is_dead {
            if !info.lightweight {
                anim_log.push(DestAnimOp::SetIdx(DEST_ANIM_DEATH));
            }
        } else {
            anim_log.push(DestAnimOp::SetIdx(DEST_ANIM_STAND));
        }

        let handle = self.next_handle;
        self.next_handle = self.next_handle.wrapping_add(1);
        self.records.insert(
            handle,
            DestructableRecord {
                handle,
                type_id,
                name: info.name,
                x,
                y,
                z,
                sampled_z_tier,
                face_rad,
                scale: clamped_scale,
                variation: clamped_var,
                flags: 0,
                occluder_height: info.occluder_height,
                anim_speed: 1.0,
                life,
                max_life,
                removed: false,
                anim_log,
                occluder_refresh_count: 0,
                pathing_toggle_count: 0,
                life_write_calls: 0,
            },
        );
        handle
    }

    /// 句柄解析（`0x6f1cefd0`：null / 未知 / 已 `RemoveDestructable` 均返 `None`）。
    pub fn get(&self, handle: i32) -> Option<&DestructableRecord> {
        self.records.get(&handle).filter(|r| !r.removed)
    }

    pub fn get_mut(&mut self, handle: i32) -> Option<&mut DestructableRecord> {
        self.records.get_mut(&handle).filter(|r| !r.removed)
    }

    /// `RemoveDestructable`（`vt+0x5c`）：置 `removed = true`。
    pub fn remove(&mut self, handle: i32) -> bool {
        if let Some(rec) = self.get_mut(handle) {
            rec.removed = true;
            true
        } else {
            false
        }
    }

    /// 矩形内未销毁可破坏物句柄列表（供 `EnumDestructablesInRect` 消费）。
    pub fn handles_in_rect(&self, min_x: f32, min_y: f32, max_x: f32, max_y: f32) -> Vec<i32> {
        self.records
            .values()
            .filter(|r| !r.removed && r.x >= min_x && r.x <= max_x && r.y >= min_y && r.y <= max_y)
            .map(|r| r.handle)
            .collect()
    }
}

impl Default for DestructableStore {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn q2_a_deg2rad_and_b_ground_z_tier() {
        for (deg, exp) in [
            (0.0, 0.0),
            (90.0, std::f32::consts::FRAC_PI_2),
            (180.0, std::f32::consts::PI),
            (270.0, 3.0 * std::f32::consts::FRAC_PI_2),
            (360.0, std::f32::consts::TAU),
            (-45.0, -std::f32::consts::FRAC_PI_4),
        ] {
            let got = deg_to_rad_soft(deg);
            assert!((got - exp).abs() < 1e-4, "deg={deg} got={got} exp={exp}");
        }
        assert_eq!(ground_z_tier(0.0), -2);
        assert_eq!(ground_z_tier(0.0005), -2);
        assert_eq!(ground_z_tier(0.002), 0);
        assert_eq!(ground_z_tier(128.0), 1);
        assert_eq!(ground_z_tier(512.0), 3);
    }

    #[test]
    fn q2_d_restore_life_and_e_set_max_life() {
        let mut st = DestructableStore::new();
        let h = st.create(
            0x4C54_6C74,
            0.0,
            0.0,
            Some(0.0),
            0.0,
            1.0,
            0,
            false,
            |_, _, _| 0.0,
        );
        let d = st.get_mut(h).unwrap();
        // Q2-D1: alive -> no-op
        d.life = 10.0;
        assert!(!d.restore_life(50.0, true));
        assert_eq!(d.life, 10.0);
        // Q2-D2..D6
        for (req, birth, exp_life, exp_len) in [
            (0.0, true, 100.0, 2),
            (0.0005, false, 100.0, 1),
            (0.002, false, 0.5, 1),
            (0.5, true, 0.5, 2),
            (37.5, false, 37.5, 1),
        ] {
            d.life = 0.0;
            d.anim_log.clear();
            assert!(d.restore_life(req, birth));
            assert!((d.life - exp_life).abs() < 1e-5);
            assert_eq!(d.anim_log.len(), exp_len);
        }
        // Q2-E1..E4
        d.life = 50.0;
        d.max_life = 100.0;
        assert!(d.set_max_life(200.0));
        assert!((d.life - 100.0).abs() < 1e-4 && (d.max_life - 200.0).abs() < 1e-4);
        d.life = 1.0;
        d.max_life = 100.0;
        assert!(d.set_max_life(10.0));
        assert!((d.life - 1.0).abs() < 1e-4);
        d.life = 0.0;
        d.max_life = 100.0;
        assert!(d.set_max_life(200.0));
        assert_eq!(d.life, 0.0);
        d.life = 50.0;
        d.max_life = 100.0;
        assert!(!d.set_max_life(100.0));
    }
}
