//! S5：10 枚施法事件双码与 9 个 `GetSpell*` 现场取值（E-0310 Q3；2026-12-02 S2-W）。
//!
//! 证据（`docs/evidence/e0310.md` Q3 + `evidence/summaries/e0310-spell-emu.txt` §7）：
//! - 5 阶段×双码：CHANNEL 玩家 `0x80310`(272)/单位 `0x80321`(289)、CAST `0x80311`/
//!   `0x80322`、EFFECT `0x80312`/`0x80323`、FINISH `0x80313`/`0x80324`、
//!   ENDCAST `0x80314`/`0x80325`（真字节 14/14：272..276→'AHbz'、289..293→'AHhb'、
//!   其余 0）；
//! - 5 发射站构造同一事件对象 `[ev+0x20/+0x24]` 施法单位、`[ev+0x2c/+0x30]` 技能；
//! - `GetSpellAbilityId@0x6f1e4dd0` 跳表仅接受 10 码，余返 0；`GetSpellAbility`/
//!   `GetSpellAbilityUnit` 验 `IsDerivedFrom('abil' 0x6f3f7ed0)`；
//!   `GetSpellTargetDestructable/Item/Unit/Loc/X/Y` 验 `IsDerivedFrom('AAsm' 0x6f3f8300)`
//!   → `vt+0x3c8`(widget)/`vt+0x3cc`(X)/`vt+0x3d0`(Y)；'AAsm' widget `[+0xe4/+0xe8]`、
//!   X `[+0xf8]`、Y `[+0x100]`（真字节 2/2）。

use super::data::fourcc;

/// CHANNEL 玩家事件码 `0x80310`（272）。
pub const EV_PLAYER_SPELL_CHANNEL: u32 = 0x80310;
/// CAST 玩家事件码 `0x80311`（273）。
pub const EV_PLAYER_SPELL_CAST: u32 = 0x80311;
/// EFFECT 玩家事件码 `0x80312`（274）。
pub const EV_PLAYER_SPELL_EFFECT: u32 = 0x80312;
/// FINISH 玩家事件码 `0x80313`（275）。
pub const EV_PLAYER_SPELL_FINISH: u32 = 0x80313;
/// ENDCAST 玩家事件码 `0x80314`（276）。
pub const EV_PLAYER_SPELL_ENDCAST: u32 = 0x80314;
/// CHANNEL 单位事件码 `0x80321`（289）。
pub const EV_UNIT_SPELL_CHANNEL: u32 = 0x80321;
/// CAST 单位事件码 `0x80322`（290）。
pub const EV_UNIT_SPELL_CAST: u32 = 0x80322;
/// EFFECT 单位事件码 `0x80323`（291）。
pub const EV_UNIT_SPELL_EFFECT: u32 = 0x80323;
/// FINISH 单位事件码 `0x80324`（292）。
pub const EV_UNIT_SPELL_FINISH: u32 = 0x80324;
/// ENDCAST 单位事件码 `0x80325`（293）。
pub const EV_UNIT_SPELL_ENDCAST: u32 = 0x80325;

/// 全部 10 枚施法事件码（`GetSpell*` 跳表唯一接受集）。
pub const SPELL_EVENT_CODES: [u32; 10] = [
    EV_PLAYER_SPELL_CHANNEL,
    EV_PLAYER_SPELL_CAST,
    EV_PLAYER_SPELL_EFFECT,
    EV_PLAYER_SPELL_FINISH,
    EV_PLAYER_SPELL_ENDCAST,
    EV_UNIT_SPELL_CHANNEL,
    EV_UNIT_SPELL_CAST,
    EV_UNIT_SPELL_EFFECT,
    EV_UNIT_SPELL_FINISH,
    EV_UNIT_SPELL_ENDCAST,
];

/// 段内增量形（真字节探针实参面）：玩家 272..276、单位 289..293。
///
/// 与键形（`0x80200 + 增量`）是同一批事件的两种表示——`0x80310 − 0x80200 = 272`。
/// `GetSpellAbilityId@0x6f1e4dd0` 跳表比较的是**增量**（真字节 14/14），而
/// `ctx_event_key` 域持有**键形**；[`is_spell_event`] 两形皆认，[`spell_event_delta`]
/// 提供键形→增量的显式换算。
pub const SPELL_EVENT_DELTAS: [u32; 10] = [272, 273, 274, 275, 276, 289, 290, 291, 292, 293];

/// 键形基址（`0x80200`）。
pub const SPELL_EVENT_KEY_BASE: u32 = 0x80200;

/// `GetSpell*` 事件跳表门（键形 `0x80310..0x80314`/`0x80321..0x80325` 与增量形
/// 272..276/289..293 皆接受——两集合互不重叠）。
pub fn is_spell_event(event: u32) -> bool {
    (272..=276).contains(&event)
        || (289..=293).contains(&event)
        || (0x80310..=0x80314).contains(&event)
        || (0x80321..=0x80325).contains(&event)
}

/// 键形→段内增量（非施法键/非键形返 `None`）。
pub fn spell_event_delta(key: u32) -> Option<u32> {
    if SPELL_EVENT_DELTAS.contains(&key) {
        return Some(key);
    }
    key.checked_sub(SPELL_EVENT_KEY_BASE)
        .filter(|d| SPELL_EVENT_DELTAS.contains(d))
}

/// 施法事件对象现场（`[ev+0x20]` unit / `[ev+0x2c]` ability；'AAsm' 目标槽）。
#[derive(Debug, Clone, Default)]
pub struct SpellEventContext {
    /// `[ev+0x2c/+0x30]` 施法技能 fourCC（`GetSpellAbilityId` 返回值）。
    pub ability_id: u32,
    /// 施法技能句柄（`GetSpellAbility` 返回值；0＝null）。
    pub ability_handle: i32,
    /// `[abil+0x30]` 施法单位句柄（`GetSpellAbilityUnit` 返回值）。
    pub caster_handle: i32,
    /// 技能 `IsDerivedFrom('abil' 0x6f3f7ed0)` 判定。
    pub derived_abil: bool,
    /// 技能 `IsDerivedFrom('AAsm' 0x6f3f8300)` 判定（目标取值门）。
    pub derived_aasm: bool,
    /// `vt+0x3c8` 目标 widget（`CAbilitySimpleSpell [+0xe4/+0xe8]`）。
    pub target_widget: i32,
    /// target widget 类型 fourCC（Destructable/Item/Unit 分流——`0x6f1d3600/
    /// 0x6f1d40a0/0x6f1b9690`，本窗以显式类型承载）。
    pub target_kind: u32,
    /// `vt+0x3cc` 目标 X（`[+0xf8]`）。
    pub target_x: f32,
    /// `vt+0x3d0` 目标 Y（`[+0x100]`）。
    pub target_y: f32,
}

/// `GetSpellAbilityId@0x6f1e4dd0`：非施法事件→0；否则返 `[abil+0x34]`。
pub fn get_spell_ability_id(ctx: &SpellEventContext, event: u32) -> u32 {
    if is_spell_event(event) {
        ctx.ability_id
    } else {
        0
    }
}

/// `GetSpellAbility@0x6f1e4c80`：事件门 + `IsDerivedFrom('abil')`，否则 null。
pub fn get_spell_ability(ctx: &SpellEventContext, event: u32) -> i32 {
    if is_spell_event(event) && ctx.derived_abil {
        ctx.ability_handle
    } else {
        0
    }
}

/// `GetSpellAbilityUnit@0x6f1e4e40`：事件门 + `IsDerivedFrom('abil')`，否则 null。
pub fn get_spell_ability_unit(ctx: &SpellEventContext, event: u32) -> i32 {
    if is_spell_event(event) && ctx.derived_abil {
        ctx.caster_handle
    } else {
        0
    }
}

/// `GetSpellTargetUnit@0x6f1e4f60`：事件门 + `IsDerivedFrom('AAsm')` + 目标类型。
pub fn get_spell_target_unit(ctx: &SpellEventContext, event: u32) -> i32 {
    if is_spell_event(event) && ctx.derived_aasm && ctx.target_kind == fourcc("unit") {
        ctx.target_widget
    } else {
        0
    }
}

/// `GetSpellTargetItem@0x6f1e5100`：事件门 + 'AAsm' + 目标类型。
pub fn get_spell_target_item(ctx: &SpellEventContext, event: u32) -> i32 {
    if is_spell_event(event) && ctx.derived_aasm && ctx.target_kind == fourcc("item") {
        ctx.target_widget
    } else {
        0
    }
}

/// `GetSpellTargetDestructable@0x6f1e4f60`：事件门 + 'AAsm' + 目标类型。
pub fn get_spell_target_destructable(ctx: &SpellEventContext, event: u32) -> i32 {
    if is_spell_event(event) && ctx.derived_aasm && ctx.target_kind == fourcc("dest") {
        ctx.target_widget
    } else {
        0
    }
}

/// `GetSpellTargetX/Y`：事件门 + 'AAsm'，非 AAsm 基类 `CAbilitySpell` 返 0.0f。
pub fn get_spell_target_x(ctx: &SpellEventContext, event: u32) -> f32 {
    if is_spell_event(event) && ctx.derived_aasm {
        ctx.target_x
    } else {
        0.0
    }
}
pub fn get_spell_target_y(ctx: &SpellEventContext, event: u32) -> f32 {
    if is_spell_event(event) && ctx.derived_aasm {
        ctx.target_y
    } else {
        0.0
    }
}

/// `GetSpellTargetLoc@0x6f1e5340`：事件门 + 'AAsm'（产品＝(X,Y) 对，location 句柄由宿主分配）。
pub fn get_spell_target_loc(ctx: &SpellEventContext, event: u32) -> Option<(f32, f32)> {
    if is_spell_event(event) && ctx.derived_aasm {
        Some((ctx.target_x, ctx.target_y))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> SpellEventContext {
        SpellEventContext {
            ability_id: fourcc("AHbz"),
            ability_handle: 42,
            caster_handle: 7,
            derived_abil: true,
            derived_aasm: true,
            target_widget: 99,
            target_kind: fourcc("unit"),
            target_x: -512.25,
            target_y: 1024.75,
        }
    }

    #[test]
    fn event_codes_and_null_gate() {
        let c = ctx();
        for ev in [271, 277, 288, 294] {
            assert_eq!(get_spell_ability_id(&c, ev), 0, "非施法事件 {ev}");
        }
        for ev in 272..=276 {
            assert_eq!(get_spell_ability_id(&c, ev), fourcc("AHbz"));
        }
        for ev in 289..=293 {
            assert_eq!(get_spell_ability_id(&c, ev), fourcc("AHbz"));
        }
        assert_eq!(get_spell_ability(&c, EV_PLAYER_SPELL_CAST), 42);
        assert_eq!(get_spell_ability_unit(&c, EV_UNIT_SPELL_EFFECT), 7);
        assert_eq!(get_spell_target_unit(&c, EV_PLAYER_SPELL_EFFECT), 99);
        assert_eq!(get_spell_target_x(&c, EV_PLAYER_SPELL_EFFECT), -512.25);
        assert_eq!(get_spell_target_y(&c, EV_PLAYER_SPELL_EFFECT), 1024.75);
        assert_eq!(
            get_spell_target_loc(&c, EV_PLAYER_SPELL_EFFECT),
            Some((-512.25, 1024.75))
        );
    }

    #[test]
    fn key_and_delta_forms() {
        for d in SPELL_EVENT_DELTAS {
            assert!(is_spell_event(d), "增量形 {d}");
            let key = d + SPELL_EVENT_KEY_BASE;
            assert!(is_spell_event(key), "键形 {key:#x}");
            assert_eq!(spell_event_delta(key), Some(d));
        }
        assert_eq!(spell_event_delta(0x80300), None);
        assert_eq!(spell_event_delta(271), None);
        assert!(!is_spell_event(271));
    }

    #[test]
    fn aasm_gate_and_non_spell() {
        let mut c = ctx();
        c.derived_aasm = false;
        assert_eq!(get_spell_target_x(&c, EV_PLAYER_SPELL_EFFECT), 0.0);
        assert_eq!(get_spell_target_unit(&c, EV_PLAYER_SPELL_EFFECT), 0);
        c.derived_aasm = true;
        c.target_kind = fourcc("item");
        assert_eq!(get_spell_target_unit(&c, EV_PLAYER_SPELL_EFFECT), 0);
        assert_eq!(get_spell_target_item(&c, EV_PLAYER_SPELL_EFFECT), 99);
        assert_eq!(get_spell_target_x(&c, 999), 0.0);
    }
}
