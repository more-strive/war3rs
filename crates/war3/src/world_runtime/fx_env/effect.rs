//! E3 特效与技能特效（E-0313 Q2；`e0313-fx-env-emu.txt` B7–B9 全量对拍）。
//!
//! 关键证据锚：
//! - `AddSpecialEffect`：`path=null` **不设门**照建；地面高 `FUN_6f6320b0`；域门（`'lga+' ∧ [+0x20]==0`）；
//! - `AddSpecialEffectTarget`：空格切段 `attach`（**空串/0 段直接返 null**）＋追加部件附加名表；
//! - `effecttype` 跳表 `FUN_6f1e1520`（`0x6f1e1584`）：`1..=6` 各臂，`0` 与 `>=7` 走缺省臂 `FUN_6f323c60`；
//! - 名称变体 `AddSpellEffect/Loc`/`GetAbilityEffect` 对码 `0` 设门返 null，**`AddSpellEffectTarget`
//!   例外：门比较 `-1`（`FUN_6f1d9b60` 永不返 `-1`），未知名以码 `0` 进入取值臂**；
//! - `DestroyEffect` 句柄门（`h==0 || h<0x100000`）与三分支（立即销毁 / `dur` 旗 1 / `EffectDeathTime` 旗 0）
//!   ＋ `CEffectImageFogged` 宿主通知链。

use std::collections::BTreeMap;

/// 句柄下界门（`FUN_6f268380`：`h < 0x100000` 拒绝）。
pub const EFFECT_HANDLE_BASE: i32 = 0x10_0001;
/// 定时销毁事件码（`FUN_6f043700(..., 0xd01c4, ...)`）。
pub const EFFECT_DESTROY_TIMER_EVENT: u32 = 0x000D_01C4;
/// 合法域 tag `'lga+'`（`0x2b61676c`）。
pub const DOMAIN_TAG_AGL: u32 = 0x2B61_676C;

/// `effecttype` 跳表 `FUN_6f1e1520`（`0x6f1e1584`）目标臂。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EffectTypeArm {
    /// `type == 0` 或 `>= 7` → `FUN_6f323c60`（缺省臂）。
    Default0x6f323c60,
    /// `type == 1` → `FUN_6f3265e0`（Target）。
    Arm1Target0x6f3265e0,
    /// `type == 2` → `FUN_6f323430`（Caster）。
    Arm2Caster0x6f323430,
    /// `type == 3` → `FUN_6f326340`（Special）。
    Arm3Special0x6f326340,
    /// `type == 4` → `FUN_6f322e60`（AreaEffect）。
    Arm4Area0x6f322e60,
    /// `type == 5` → `FUN_6f324730`（Missile）。
    Arm5Missile0x6f324730,
    /// `type == 6` → `FUN_6f3244a0`（Lightning）。
    Arm6Lightning0x6f3244a0,
}

impl EffectTypeArm {
    /// 对应 `FUN_6f1e1520`：`dec edx; cmp edx, 5; ja default`。
    pub fn from_effect_type(effect_type: i32) -> Self {
        match (effect_type as u32).wrapping_sub(1) {
            0 => Self::Arm1Target0x6f3265e0,
            1 => Self::Arm2Caster0x6f323430,
            2 => Self::Arm3Special0x6f326340,
            3 => Self::Arm4Area0x6f322e60,
            4 => Self::Arm5Missile0x6f324730,
            5 => Self::Arm6Lightning0x6f3244a0,
            _ => Self::Default0x6f323c60,
        }
    }

    pub const fn target_va(self) -> u32 {
        match self {
            Self::Default0x6f323c60 => 0x6F32_3C60,
            Self::Arm1Target0x6f3265e0 => 0x6F32_65E0,
            Self::Arm2Caster0x6f323430 => 0x6F32_3430,
            Self::Arm3Special0x6f326340 => 0x6F32_6340,
            Self::Arm4Area0x6f322e60 => 0x6F32_2E60,
            Self::Arm5Missile0x6f324730 => 0x6F32_4730,
            Self::Arm6Lightning0x6f3244a0 => 0x6F32_44A0,
        }
    }
}

/// `AbilityData` / 技能美术字符串表（`FUN_6f1e1520` 与 `FUN_6f1d9b60` 的数据供给面）。
#[derive(Debug, Clone, Default)]
pub struct AbilityEffectTable {
    /// `FUN_6f1d9b60` 名称→能力码（未命中返 `0`，永不返 `-1`）。
    pub name_to_id: BTreeMap<String, i32>,
    /// `(ability_id, arm, index) -> 路径`。
    pub paths: BTreeMap<(i32, EffectTypeArm, i32), String>,
}

impl AbilityEffectTable {
    pub fn resolve_name(&self, name: &str) -> i32 {
        self.name_to_id.get(name).copied().unwrap_or(0)
    }

    pub fn lookup(&self, ability_id: i32, effect_type: i32, index: i32) -> Option<&str> {
        let arm = EffectTypeArm::from_effect_type(effect_type);
        self.paths
            .get(&(ability_id, arm, index))
            .map(String::as_str)
            .filter(|s| !s.is_empty())
    }
}

/// 域状态快照（`FUN_6f6ba440`/`FUN_6f6ba9b0`/`FUN_6f6baa70` 的 `'lga+'` 域门）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectDomainGate {
    pub valid_ptr: bool,
    pub tag: u32,
    pub flags_20: u32,
    pub state_14: u32,
}

impl Default for EffectDomainGate {
    fn default() -> Self {
        Self {
            valid_ptr: true,
            tag: DOMAIN_TAG_AGL,
            flags_20: 0,
            state_14: 0,
        }
    }
}

impl EffectDomainGate {
    #[inline]
    pub const fn passes(&self) -> bool {
        self.valid_ptr && self.tag == DOMAIN_TAG_AGL && self.flags_20 == 0
    }

    #[inline]
    pub const fn host_dead(&self) -> bool {
        self.passes() && ((self.state_14 >> 31) == 1)
    }
}

/// `DestroyEffect` 执行动作（B8 三分支）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EffectDestroyAction {
    /// 句柄/域门不通过，无操作。
    Ignored,
    /// `hostDead && dur == 0.0`：取消定时器＋立即销毁（`vt+0x5c`）。
    ImmediateDestroy,
    /// `hostDead && dur != 0.0`（含 NaN/负值）：以 `dur` 定时销毁、旗 1。
    TimedDeathAnim { duration: f32, flag: u32 },
    /// `!hostDead`：以 `Units\MiscData.txt` `EffectDeathTime`（5.0）定时销毁、旗 0。
    TimedEffectDeath { duration: f32, flag: u32 },
}

/// 特效实例记录（`CEffectImagePos` / `CEffectImageFogged` 数据面）。
#[derive(Debug, Clone, PartialEq)]
pub struct EffectRecord {
    pub handle: i32,
    pub path: Option<String>,
    pub pos: [f32; 3],
    pub target_widget: Option<i32>,
    pub attach_tokens: Vec<String>,
    pub death_anim_duration: f32,
    pub domain: EffectDomainGate,
    /// Fogged 变体宿主键对（`(-1, -1)` 跳过通知；`(x, -1)` 仍查询）。
    pub fogged_host_keys: Option<(u32, u32)>,
    pub fogged_host_domain: EffectDomainGate,
    pub fogged_host_notified: bool,
    pub destroy_action: Option<EffectDestroyAction>,
    pub destroy_revision: u32,
}

/// 特效管理器（E3）。
#[derive(Debug, Clone)]
pub struct EffectManager {
    pub next_handle: i32,
    pub records: BTreeMap<i32, EffectRecord>,
    pub ability_effects: AbilityEffectTable,
    pub default_domain: EffectDomainGate,
    /// 部件额外附加名表（`[widget+0x30] → FUN_6f323020`）。
    pub widget_extra_attaches: BTreeMap<i32, Vec<String>>,
    /// 审计轨迹：`effecttype` 跳表查询 `(target_va, ability_id, index)`。
    pub arm_log: Vec<(u32, i32, i32)>,
}

impl Default for EffectManager {
    fn default() -> Self {
        Self::new()
    }
}

impl EffectManager {
    pub fn new() -> Self {
        Self {
            next_handle: EFFECT_HANDLE_BASE,
            records: BTreeMap::new(),
            ability_effects: AbilityEffectTable::default(),
            default_domain: EffectDomainGate::default(),
            widget_extra_attaches: BTreeMap::new(),
            arm_log: Vec::new(),
        }
    }

    /// `AddSpecialEffect@0x6f1da240`（`path=None` 不设门，域门失败则不登记返回 0）。
    pub fn add_special_effect(&mut self, path: Option<&str>, x: f32, y: f32, ground_z: f32) -> i32 {
        if !self.default_domain.passes() {
            return 0;
        }
        let h = self.next_handle;
        self.next_handle += 1;
        self.records.insert(
            h,
            EffectRecord {
                handle: h,
                path: path.map(str::to_string),
                pos: [x, y, ground_z],
                target_widget: None,
                attach_tokens: Vec::new(),
                death_anim_duration: 0.0,
                domain: self.default_domain,
                fogged_host_keys: None,
                fogged_host_domain: EffectDomainGate::default(),
                fogged_host_notified: false,
                destroy_action: None,
                destroy_revision: 0,
            },
        );
        h
    }

    /// `AddSpecialEffectTarget@0x6f1da2a0`：
    /// 空格切段 `attach`；**段数为 0 立即返 0**；非零则追加部件附加名表。
    pub fn add_special_effect_target(
        &mut self,
        path: Option<&str>,
        widget_handle: i32,
        widget_has_pos: bool,
        attach_point: &str,
    ) -> i32 {
        if widget_handle == 0 || !widget_has_pos {
            return 0;
        }
        let mut tokens: Vec<String> = attach_point
            .split(' ')
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .collect();
        if tokens.is_empty() {
            return 0;
        }
        if let Some(extra) = self.widget_extra_attaches.get(&widget_handle) {
            tokens.extend(extra.iter().cloned());
        }
        if !self.default_domain.passes() {
            return 0;
        }
        let h = self.next_handle;
        self.next_handle += 1;
        self.records.insert(
            h,
            EffectRecord {
                handle: h,
                path: path.map(str::to_string),
                pos: [0.0, 0.0, 0.0],
                target_widget: Some(widget_handle),
                attach_tokens: tokens,
                death_anim_duration: 0.0,
                domain: self.default_domain,
                fogged_host_keys: None,
                fogged_host_domain: EffectDomainGate::default(),
                fogged_host_notified: false,
                destroy_action: None,
                destroy_revision: 0,
            },
        );
        h
    }

    /// `FUN_6f1e1520` 查表＋记审计日志。
    pub fn lookup_spell_effect_path(
        &mut self,
        ability_id: i32,
        effect_type: i32,
        index: i32,
    ) -> Option<String> {
        let arm = EffectTypeArm::from_effect_type(effect_type);
        self.arm_log.push((arm.target_va(), ability_id, index));
        self.ability_effects
            .lookup(ability_id, effect_type, index)
            .map(str::to_string)
    }

    /// `GetAbilityEffect@0x6f1e15a0`（未知名码 0 设门返 `None`）。
    pub fn get_ability_effect(
        &mut self,
        ability_name: &str,
        effect_type: i32,
        index: i32,
    ) -> Option<String> {
        let id = self.ability_effects.resolve_name(ability_name);
        if id == 0 {
            return None;
        }
        self.lookup_spell_effect_path(id, effect_type, index)
    }

    /// `GetAbilityEffectById@0x6f1e15d0`。
    pub fn get_ability_effect_by_id(
        &mut self,
        ability_id: i32,
        effect_type: i32,
        index: i32,
    ) -> Option<String> {
        self.lookup_spell_effect_path(ability_id, effect_type, index)
    }

    /// `AddSpellEffectById@0x6f1da2f0`。
    pub fn add_spell_effect_by_id(
        &mut self,
        ability_id: i32,
        effect_type: i32,
        x: f32,
        y: f32,
        ground_z: f32,
    ) -> i32 {
        let Some(path) = self.lookup_spell_effect_path(ability_id, effect_type, 0) else {
            return 0;
        };
        self.add_special_effect(Some(&path), x, y, ground_z)
    }

    /// `AddSpellEffect@0x6f1da2d0`（对码 0 设门返 0）。
    pub fn add_spell_effect(
        &mut self,
        ability_name: &str,
        effect_type: i32,
        x: f32,
        y: f32,
        ground_z: f32,
    ) -> i32 {
        let id = self.ability_effects.resolve_name(ability_name);
        if id == 0 {
            return 0;
        }
        self.add_spell_effect_by_id(id, effect_type, x, y, ground_z)
    }

    /// `AddSpellEffectTargetById@0x6f1da3e0`。
    pub fn add_spell_effect_target_by_id(
        &mut self,
        ability_id: i32,
        effect_type: i32,
        widget_handle: i32,
        widget_has_pos: bool,
        attach_point: &str,
    ) -> i32 {
        if widget_handle == 0 || !widget_has_pos {
            return 0;
        }
        let Some(path) = self.lookup_spell_effect_path(ability_id, effect_type, 0) else {
            return 0;
        };
        self.add_special_effect_target(Some(&path), widget_handle, widget_has_pos, attach_point)
    }

    /// `AddSpellEffectTarget@0x6f1da3c0`：
    /// **原版怪癖（B9 真字节实证）**：门比较的是 `id == -1`，而 `resolve_name` 永不返 `-1`，
    /// 因此未知名以 `ability_id = 0` 进入取值臂 `FUN_6f1e1520`！
    pub fn add_spell_effect_target(
        &mut self,
        ability_name: &str,
        effect_type: i32,
        widget_handle: i32,
        widget_has_pos: bool,
        attach_point: &str,
    ) -> i32 {
        let id = self.ability_effects.resolve_name(ability_name);
        if id == -1 {
            return 0;
        }
        self.add_spell_effect_target_by_id(
            id,
            effect_type,
            widget_handle,
            widget_has_pos,
            attach_point,
        )
    }

    /// `DestroyEffect@0x6f1df5b0 → FUN_6f6ba9b0 / FUN_6f6baa70`（B8 8/8 边界＋Fogged 宿主通知链）。
    pub fn destroy_effect(&mut self, handle: i32, effect_death_time: f32) -> EffectDestroyAction {
        if handle == 0 || (handle as u32) < 0x10_0000 {
            return EffectDestroyAction::Ignored;
        }
        let Some(rec) = self.records.get_mut(&handle) else {
            return EffectDestroyAction::Ignored;
        };
        if !rec.domain.passes() {
            return EffectDestroyAction::Ignored;
        }
        // CEffectImageFogged::vt+0x9c (FUN_6f6baa70): (k0 & k1) != u32::MAX 时取宿主并过域门通知 vt+0x98
        rec.fogged_host_notified = false;
        if let Some((k0, k1)) = rec.fogged_host_keys {
            if (k0 & k1) != u32::MAX && rec.fogged_host_domain.passes() {
                rec.fogged_host_notified = true;
            }
        }
        let dur = rec.death_anim_duration;
        let host_dead = rec.domain.host_dead();
        // ucomiss dur, 0.0: 仅当 dur == 0.0 (非 NaN) 且 host_dead 才立即销毁
        let action = if host_dead && dur == 0.0 {
            EffectDestroyAction::ImmediateDestroy
        } else if host_dead {
            EffectDestroyAction::TimedDeathAnim {
                duration: dur,
                flag: 1,
            }
        } else {
            EffectDestroyAction::TimedEffectDeath {
                duration: effect_death_time,
                flag: 0,
            }
        };
        rec.destroy_action = Some(action);
        rec.destroy_revision = rec.destroy_revision.wrapping_add(1);
        action
    }
}
