//! 视觉环境与特效 61 名 native 的 JASS 分发桥（E-0313 首批契约 E1–E6；2026-12-02 E2-W）。
//!
//! 覆盖 6 域（共 61 名主目标；10 名 `Save/Load*Handle` 归 E-0319 H4/H5 不越界）：
//! - **E1 昼夜与天空**（4 新臂＋`SetDayNightModels` 在 `tick_exec` 既有臂内同步 `fx_env.daynight`）：
//!   `GetTimeOfDayScale`/`SetTimeOfDayScale`/`SuspendTimeOfDay`/`SetSkyModel`；
//! - **E2 闪电**（10 臂）：`AddLightning`/`Ex`、`DestroyLightning`、`MoveLightning`/`Ex`、
//!   `GetLightningColorA/R/G/B`、`SetLightningColor`；
//! - **E3 特效与技能特效**（12 新臂＋`ConvertEffectType` 沿既有 `Convert*` 恒等块）：
//!   `AddSpecialEffect{,Loc,Target}`、`AddSpellEffect{,ById}{,Loc,Target}`、
//!   `DestroyEffect`、`GetAbilityEffect{,ById}`；
//! - **E4 天气**（3 臂）：`AddWeatherEffect`、`EnableWeatherEffect`、`RemoveWeatherEffect`；
//! - **E5 图像与地面贴花**（17 臂；U-5 安全口径）：`CreateImage`、`DestroyImage`、`ShowImage`、
//!   `SetImage{ConstantHeight,Position,Color,Render,RenderAlways,AboveWater,Type}`、
//!   `CreateUbersplat`、`DestroyUbersplat`、`ResetUbersplat`、`FinishUbersplat`、
//!   `ShowUbersplat`、`SetUbersplat{Render,RenderAlways}`；
//! - **E6 漂浮文字**（13 臂）：`CreateTextTag`、`DestroyTextTag`、
//!   `SetTextTag{Text,Pos,PosUnit,Color,Velocity,Visibility,Suspended,Permanent,Age,Lifespan,Fadepoint}`。

use crate::jass::slot_kind;
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::TickExecCore;

#[inline]
fn int_arg(args: &[Slot], idx: usize) -> i32 {
    args.get(idx).map_or(0, |s| s.value)
}

#[inline]
fn bool_arg(args: &[Slot], idx: usize) -> bool {
    args.get(idx).is_some_and(|s| s.value != 0)
}

#[inline]
fn real_arg(args: &[Slot], idx: usize) -> f32 {
    args.get(idx)
        .map(|s| f32::from_bits(s.value as u32))
        .unwrap_or(0.0)
}

#[inline]
fn null_slot() -> Slot {
    Slot { kind: 0, value: 0 }
}

#[inline]
fn bool_slot(b: bool) -> Slot {
    Slot {
        kind: slot_kind::BOOLEAN,
        value: i32::from(b),
    }
}

#[inline]
fn real_slot(v: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}

#[inline]
fn handle_slot(h: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: h,
    }
}

#[inline]
fn string_slot(id: i32) -> Slot {
    Slot {
        kind: slot_kind::STRING,
        value: id,
    }
}

/// 从 `S` 槽读取字面量文本；空参数／null 串槽（非 `STRING` 槽或越界 id）返回 `None`。
/// 注意 JASS 字面量串表为 0-based，`slot.kind == STRING && slot.value == 0` 是合法首串。
fn opt_str_arg(core: &TickExecCore, args: &[Slot], idx: usize) -> Option<String> {
    let slot = args.get(idx)?;
    if slot.kind != slot_kind::STRING {
        return None;
    }
    core.literal_text(slot.value).map(str::to_string)
}

/// 分发 E-0313 E1–E6 原生调用：`None` 表示非本域 native（交外层继续分派）。
pub fn try_call_fx_env(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    match name {
        // ══ E1 昼夜与天空（SetDayNightModels 留 tick_exec 同步写双域） ══
        "GetTimeOfDayScale" => Some(Ok(real_slot(core.fx_env.daynight.get_time_of_day_scale()))),
        "SetTimeOfDayScale" => {
            core.fx_env
                .daynight
                .set_time_of_day_scale(real_arg(args, 0));
            Some(Ok(null_slot()))
        }
        "SuspendTimeOfDay" => {
            core.fx_env.daynight.suspend_time_of_day(bool_arg(args, 0));
            Some(Ok(null_slot()))
        }
        "SetSkyModel" => {
            let sky = opt_str_arg(core, args, 0);
            core.fx_env.daynight.game_ui_alive = core.game_ui_alive();
            core.fx_env.daynight.set_sky_model(sky.as_deref());
            Some(Ok(null_slot()))
        }

        // ══ E2 闪电（10） ══
        "AddLightning" => {
            let code = opt_str_arg(core, args, 0);
            let h = core.fx_env.lightning.add_lightning(
                code.as_deref(),
                bool_arg(args, 1),
                real_arg(args, 2),
                real_arg(args, 3),
                real_arg(args, 4),
                real_arg(args, 5),
                |_, _| 0.0,
                |_, _| true,
            );
            Some(Ok(handle_slot(h)))
        }
        "AddLightningEx" => {
            let code = opt_str_arg(core, args, 0);
            let h = core.fx_env.lightning.add_lightning_ex(
                code.as_deref(),
                bool_arg(args, 1),
                real_arg(args, 2),
                real_arg(args, 3),
                real_arg(args, 4),
                real_arg(args, 5),
                real_arg(args, 6),
                real_arg(args, 7),
                |_, _| true,
            );
            Some(Ok(handle_slot(h)))
        }
        "DestroyLightning" => Some(Ok(bool_slot(
            core.fx_env.lightning.destroy_lightning(int_arg(args, 0)),
        ))),
        "MoveLightning" => {
            let ok = core.fx_env.lightning.move_lightning(
                int_arg(args, 0),
                bool_arg(args, 1),
                real_arg(args, 2),
                real_arg(args, 3),
                real_arg(args, 4),
                real_arg(args, 5),
                |_, _| 0.0,
                |_, _| true,
            );
            Some(Ok(bool_slot(ok)))
        }
        "MoveLightningEx" => {
            let ok = core.fx_env.lightning.move_lightning_ex(
                int_arg(args, 0),
                bool_arg(args, 1),
                real_arg(args, 2),
                real_arg(args, 3),
                real_arg(args, 4),
                real_arg(args, 5),
                real_arg(args, 6),
                real_arg(args, 7),
                |_, _| true,
            );
            Some(Ok(bool_slot(ok)))
        }
        "GetLightningColorA" => Some(Ok(real_slot(
            core.fx_env
                .lightning
                .get_lightning_color_a(int_arg(args, 0)),
        ))),
        "GetLightningColorR" => Some(Ok(real_slot(
            core.fx_env
                .lightning
                .get_lightning_color_r(int_arg(args, 0)),
        ))),
        "GetLightningColorG" => Some(Ok(real_slot(
            core.fx_env
                .lightning
                .get_lightning_color_g(int_arg(args, 0)),
        ))),
        "GetLightningColorB" => Some(Ok(real_slot(
            core.fx_env
                .lightning
                .get_lightning_color_b(int_arg(args, 0)),
        ))),
        "SetLightningColor" => Some(Ok(bool_slot(core.fx_env.lightning.set_lightning_color(
            int_arg(args, 0),
            real_arg(args, 1),
            real_arg(args, 2),
            real_arg(args, 3),
            real_arg(args, 4),
        )))),

        // ══ E3 特效与技能特效（12 新臂；ConvertEffectType 在 Convert* 块） ══
        "AddSpecialEffect" => {
            let path = opt_str_arg(core, args, 0);
            let h = core.fx_env.effects.add_special_effect(
                path.as_deref(),
                real_arg(args, 1),
                real_arg(args, 2),
                0.0,
            );
            Some(Ok(handle_slot(h)))
        }
        "AddSpecialEffectLoc" => {
            let Some(loc) = core.locations.get(&int_arg(args, 1)).copied() else {
                return Some(Ok(handle_slot(0)));
            };
            let path = opt_str_arg(core, args, 0);
            let h = core
                .fx_env
                .effects
                .add_special_effect(path.as_deref(), loc.x, loc.y, 0.0);
            Some(Ok(handle_slot(h)))
        }
        "AddSpecialEffectTarget" => {
            let wh = int_arg(args, 1);
            let has_pos = wh != 0
                && (core.unit_position(wh).is_some()
                    || core.terrain_widget.widgets.contains_key(&wh));
            let path = opt_str_arg(core, args, 0);
            let attach = opt_str_arg(core, args, 2).unwrap_or_default();
            let h = core.fx_env.effects.add_special_effect_target(
                path.as_deref(),
                wh,
                has_pos,
                &attach,
            );
            Some(Ok(handle_slot(h)))
        }
        "AddSpellEffect" => {
            let Some(aname) = opt_str_arg(core, args, 0) else {
                return Some(Ok(handle_slot(0)));
            };
            let h = core.fx_env.effects.add_spell_effect(
                &aname,
                int_arg(args, 1),
                real_arg(args, 2),
                real_arg(args, 3),
                0.0,
            );
            Some(Ok(handle_slot(h)))
        }
        "AddSpellEffectById" => {
            let h = core.fx_env.effects.add_spell_effect_by_id(
                int_arg(args, 0),
                int_arg(args, 1),
                real_arg(args, 2),
                real_arg(args, 3),
                0.0,
            );
            Some(Ok(handle_slot(h)))
        }
        "AddSpellEffectLoc" => {
            let Some(aname) = opt_str_arg(core, args, 0) else {
                return Some(Ok(handle_slot(0)));
            };
            let Some(loc) = core.locations.get(&int_arg(args, 2)).copied() else {
                return Some(Ok(handle_slot(0)));
            };
            let h =
                core.fx_env
                    .effects
                    .add_spell_effect(&aname, int_arg(args, 1), loc.x, loc.y, 0.0);
            Some(Ok(handle_slot(h)))
        }
        "AddSpellEffectByIdLoc" => {
            let Some(loc) = core.locations.get(&int_arg(args, 2)).copied() else {
                return Some(Ok(handle_slot(0)));
            };
            let h = core.fx_env.effects.add_spell_effect_by_id(
                int_arg(args, 0),
                int_arg(args, 1),
                loc.x,
                loc.y,
                0.0,
            );
            Some(Ok(handle_slot(h)))
        }
        "AddSpellEffectTarget" => {
            let aname = opt_str_arg(core, args, 0).unwrap_or_default();
            let wh = int_arg(args, 2);
            let has_pos = wh != 0
                && (core.unit_position(wh).is_some()
                    || core.terrain_widget.widgets.contains_key(&wh));
            let attach = opt_str_arg(core, args, 3).unwrap_or_default();
            let h = core.fx_env.effects.add_spell_effect_target(
                &aname,
                int_arg(args, 1),
                wh,
                has_pos,
                &attach,
            );
            Some(Ok(handle_slot(h)))
        }
        "AddSpellEffectTargetById" => {
            let wh = int_arg(args, 2);
            let has_pos = wh != 0
                && (core.unit_position(wh).is_some()
                    || core.terrain_widget.widgets.contains_key(&wh));
            let attach = opt_str_arg(core, args, 3).unwrap_or_default();
            let h = core.fx_env.effects.add_spell_effect_target_by_id(
                int_arg(args, 0),
                int_arg(args, 1),
                wh,
                has_pos,
                &attach,
            );
            Some(Ok(handle_slot(h)))
        }
        "DestroyEffect" => {
            let dt = core.fx_env.daynight.constants.effect_death_time;
            let _ = core.fx_env.effects.destroy_effect(int_arg(args, 0), dt);
            Some(Ok(null_slot()))
        }
        "GetAbilityEffect" => {
            let Some(aname) = opt_str_arg(core, args, 0) else {
                return Some(Ok(string_slot(0)));
            };
            let Some(path) =
                core.fx_env
                    .effects
                    .get_ability_effect(&aname, int_arg(args, 1), int_arg(args, 2))
            else {
                return Some(Ok(string_slot(0)));
            };
            let id = core.literal_string_id(&path).unwrap_or(0) as i32;
            Some(Ok(string_slot(id)))
        }
        "GetAbilityEffectById" => {
            let Some(path) = core.fx_env.effects.get_ability_effect_by_id(
                int_arg(args, 0),
                int_arg(args, 1),
                int_arg(args, 2),
            ) else {
                return Some(Ok(string_slot(0)));
            };
            let id = core.literal_string_id(&path).unwrap_or(0) as i32;
            Some(Ok(string_slot(id)))
        }

        // ══ E4 天气（3） ══
        "AddWeatherEffect" => {
            let rect = core
                .rect_of(int_arg(args, 0))
                .map(|r| [r.min_x, r.min_y, r.max_x, r.max_y]);
            let h = core
                .fx_env
                .weather
                .add_weather_effect(rect, int_arg(args, 1) as u32)
                .map(|v| v as i32)
                .unwrap_or(0);
            Some(Ok(handle_slot(h)))
        }
        "EnableWeatherEffect" => {
            let _ = core
                .fx_env
                .weather
                .enable_weather_effect(int_arg(args, 0) as u32, bool_arg(args, 1));
            Some(Ok(null_slot()))
        }
        "RemoveWeatherEffect" => {
            let _ = core
                .fx_env
                .weather
                .remove_weather_effect(int_arg(args, 0) as u32);
            Some(Ok(null_slot()))
        }

        // ══ E5 图像（10）与地面贴花（7） ══
        "CreateImage" => {
            let file = opt_str_arg(core, args, 0).unwrap_or_default();
            let h = core.fx_env.image_splat.create_image(
                &file,
                real_arg(args, 1),
                real_arg(args, 2),
                real_arg(args, 3),
                real_arg(args, 4),
                real_arg(args, 5),
                real_arg(args, 6),
                real_arg(args, 7),
                real_arg(args, 8),
                real_arg(args, 9),
                int_arg(args, 10),
            );
            Some(Ok(handle_slot(h)))
        }
        "DestroyImage" => {
            core.fx_env.image_splat.destroy_image(int_arg(args, 0));
            Some(Ok(null_slot()))
        }
        "ShowImage" => {
            core.fx_env
                .image_splat
                .show_image(int_arg(args, 0), bool_arg(args, 1));
            Some(Ok(null_slot()))
        }
        "SetImageConstantHeight" => {
            core.fx_env.image_splat.set_image_constant_height(
                int_arg(args, 0),
                bool_arg(args, 1),
                real_arg(args, 2),
            );
            Some(Ok(null_slot()))
        }
        "SetImagePosition" => {
            core.fx_env.image_splat.set_image_position(
                int_arg(args, 0),
                real_arg(args, 1),
                real_arg(args, 2),
                real_arg(args, 3),
            );
            Some(Ok(null_slot()))
        }
        "SetImageColor" => {
            core.fx_env.image_splat.set_image_color(
                int_arg(args, 0),
                int_arg(args, 1),
                int_arg(args, 2),
                int_arg(args, 3),
                int_arg(args, 4),
            );
            Some(Ok(null_slot()))
        }
        "SetImageRender" => {
            core.fx_env
                .image_splat
                .set_image_render(int_arg(args, 0), bool_arg(args, 1));
            Some(Ok(null_slot()))
        }
        "SetImageRenderAlways" => {
            core.fx_env
                .image_splat
                .set_image_render_always(int_arg(args, 0), bool_arg(args, 1));
            Some(Ok(null_slot()))
        }
        "SetImageAboveWater" => {
            // U-5 安全口径：JASS 桥默认 use_water_alpha=false，消除原版栈第 3 槽残留 UB
            core.fx_env
                .image_splat
                .set_image_above_water(int_arg(args, 0), bool_arg(args, 1));
            Some(Ok(null_slot()))
        }
        "SetImageType" => {
            core.fx_env
                .image_splat
                .set_image_type(int_arg(args, 0), int_arg(args, 1));
            Some(Ok(null_slot()))
        }
        "CreateUbersplat" => {
            let uname = opt_str_arg(core, args, 2).unwrap_or_default();
            let h = core.fx_env.image_splat.create_ubersplat(
                real_arg(args, 0),
                real_arg(args, 1),
                &uname,
                int_arg(args, 3),
                int_arg(args, 4),
                int_arg(args, 5),
                int_arg(args, 6),
                bool_arg(args, 7),
                bool_arg(args, 8),
            );
            Some(Ok(handle_slot(h)))
        }
        "DestroyUbersplat" => {
            core.fx_env.image_splat.destroy_ubersplat(int_arg(args, 0));
            Some(Ok(null_slot()))
        }
        "ResetUbersplat" => {
            core.fx_env.image_splat.reset_ubersplat(int_arg(args, 0));
            Some(Ok(null_slot()))
        }
        "FinishUbersplat" => {
            core.fx_env.image_splat.finish_ubersplat(int_arg(args, 0));
            Some(Ok(null_slot()))
        }
        "ShowUbersplat" => {
            core.fx_env
                .image_splat
                .show_ubersplat(int_arg(args, 0), bool_arg(args, 1));
            Some(Ok(null_slot()))
        }
        "SetUbersplatRender" => {
            core.fx_env
                .image_splat
                .set_ubersplat_render(int_arg(args, 0), bool_arg(args, 1));
            Some(Ok(null_slot()))
        }
        "SetUbersplatRenderAlways" => {
            core.fx_env
                .image_splat
                .set_ubersplat_render_always(int_arg(args, 0), bool_arg(args, 1));
            Some(Ok(null_slot()))
        }

        // ══ E6 漂浮文字 TextTag（13） ══
        "CreateTextTag" => Some(Ok(handle_slot(core.fx_env.texttags.create_text_tag()))),
        "DestroyTextTag" => {
            let _ = core.fx_env.texttags.destroy_text_tag(int_arg(args, 0));
            Some(Ok(null_slot()))
        }
        "SetTextTagText" => {
            let text = opt_str_arg(core, args, 1).unwrap_or_default();
            core.fx_env
                .texttags
                .set_text(int_arg(args, 0), &text, real_arg(args, 2));
            Some(Ok(null_slot()))
        }
        "SetTextTagPos" => {
            core.fx_env.texttags.set_pos(
                int_arg(args, 0),
                real_arg(args, 1),
                real_arg(args, 2),
                real_arg(args, 3),
                0.0,
            );
            Some(Ok(null_slot()))
        }
        "SetTextTagPosUnit" => {
            let uh = int_arg(args, 1);
            if let Some([ux, uy]) = core.unit_position(uh) {
                core.fx_env.texttags.set_pos_unit(
                    int_arg(args, 0),
                    [ux, uy, 0.0],
                    0.0,
                    real_arg(args, 2),
                );
            }
            Some(Ok(null_slot()))
        }
        "SetTextTagColor" => {
            core.fx_env.texttags.set_color(
                int_arg(args, 0),
                int_arg(args, 1),
                int_arg(args, 2),
                int_arg(args, 3),
                int_arg(args, 4),
            );
            Some(Ok(null_slot()))
        }
        "SetTextTagVelocity" => {
            core.fx_env.texttags.set_velocity(
                int_arg(args, 0),
                real_arg(args, 1),
                real_arg(args, 2),
            );
            Some(Ok(null_slot()))
        }
        "SetTextTagVisibility" => {
            core.fx_env
                .texttags
                .set_visibility(int_arg(args, 0), bool_arg(args, 1));
            Some(Ok(null_slot()))
        }
        "SetTextTagSuspended" => {
            core.fx_env
                .texttags
                .set_suspended(int_arg(args, 0), bool_arg(args, 1));
            Some(Ok(null_slot()))
        }
        "SetTextTagPermanent" => {
            core.fx_env
                .texttags
                .set_permanent(int_arg(args, 0), bool_arg(args, 1));
            Some(Ok(null_slot()))
        }
        "SetTextTagAge" => {
            core.fx_env
                .texttags
                .set_age(int_arg(args, 0), real_arg(args, 1));
            Some(Ok(null_slot()))
        }
        "SetTextTagLifespan" => {
            core.fx_env
                .texttags
                .set_lifespan(int_arg(args, 0), real_arg(args, 1));
            Some(Ok(null_slot()))
        }
        "SetTextTagFadepoint" => {
            core.fx_env
                .texttags
                .set_fadepoint(int_arg(args, 0), real_arg(args, 1));
            Some(Ok(null_slot()))
        }
        _ => None,
    }
}
