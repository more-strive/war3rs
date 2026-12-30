//! E-0318 Q4（36 名）外观、动画、数据、视野、库存、商店与池管理 JASS 分发。

use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::TickExecCore;
use crate::world_runtime::hero::xp::get_hero_level;
use crate::world_runtime::unit_anim::jass;
use crate::world_runtime::unit_attrs::appearance;

use super::{
    bool_arg, handle_slot, int_arg, int_slot, null_slot, player_slot, real_arg, string_null_slot,
    string_result, text_arg, unit_exists, unsupported, RALLY_POINT_PENDING, UNIT_NAME_PENDING,
};

pub(super) fn dispatch_q4(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    match name {
        "GetUnitUserData" => {
            let u = int_arg(args, 0);
            let v = if unit_exists(core, u) {
                appearance::get_unit_user_data(&core.unit_attrs, u)
            } else {
                0
            };
            Some(Ok(int_slot(v)))
        }
        "SetUnitUserData" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                appearance::set_unit_user_data(&mut core.unit_attrs, u, int_arg(args, 1));
            }
            Some(Ok(null_slot()))
        }
        "SetUnitVertexColor" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                appearance::set_unit_vertex_color(
                    &mut core.unit_attrs,
                    u,
                    int_arg(args, 1),
                    int_arg(args, 2),
                    int_arg(args, 3),
                    int_arg(args, 4),
                );
            }
            Some(Ok(null_slot()))
        }
        "UnitAddIndicator" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                appearance::unit_add_indicator(
                    &mut core.unit_attrs,
                    u,
                    int_arg(args, 1),
                    int_arg(args, 2),
                    int_arg(args, 3),
                    int_arg(args, 4),
                );
            }
            Some(Ok(null_slot()))
        }
        "SetUnitColor" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                appearance::set_unit_color(&mut core.unit_attrs, u, int_arg(args, 1));
            }
            Some(Ok(null_slot()))
        }
        "SetUnitScale" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                appearance::set_unit_scale(
                    &mut core.unit_attrs,
                    u,
                    real_arg(args, 1),
                    real_arg(args, 2),
                    real_arg(args, 3),
                );
            }
            Some(Ok(null_slot()))
        }
        "SetUnitAnimation" => {
            let u = int_arg(args, 0);
            let anim = match text_arg(core, name, args, 1) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            if unit_exists(core, u) {
                appearance::set_unit_animation_common(
                    &mut core.unit_attrs,
                    u,
                    anim,
                    jass::NATIVE_FLAG_SET,
                );
            }
            Some(Ok(null_slot()))
        }
        "QueueUnitAnimation" => {
            let u = int_arg(args, 0);
            let anim = match text_arg(core, name, args, 1) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            if unit_exists(core, u) {
                appearance::set_unit_animation_common(
                    &mut core.unit_attrs,
                    u,
                    anim,
                    jass::NATIVE_FLAG_QUEUE,
                );
            }
            Some(Ok(null_slot()))
        }
        "SetUnitAnimationWithRarity" => {
            let u = int_arg(args, 0);
            let anim = match text_arg(core, name, args, 1) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            if unit_exists(core, u) {
                appearance::set_unit_animation_common(
                    &mut core.unit_attrs,
                    u,
                    anim,
                    jass::rarity_flag(int_arg(args, 2)),
                );
            }
            Some(Ok(null_slot()))
        }
        "SetUnitAnimationByIndex" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                appearance::set_unit_animation_by_index(&mut core.unit_attrs, u, int_arg(args, 1));
            }
            Some(Ok(null_slot()))
        }
        "AddUnitAnimationProperties" => {
            let u = int_arg(args, 0);
            let prop = match text_arg(core, name, args, 1) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            if unit_exists(core, u) {
                appearance::add_unit_animation_properties(
                    &mut core.unit_attrs,
                    u,
                    prop,
                    bool_arg(args, 2),
                );
            }
            Some(Ok(null_slot()))
        }
        "SetUnitLookAt" => {
            let u = int_arg(args, 0);
            let bone = match text_arg(core, name, args, 1) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            let target = int_arg(args, 2);
            if unit_exists(core, u) && unit_exists(core, target) {
                appearance::set_unit_look_at(
                    &mut core.unit_attrs,
                    u,
                    bone,
                    target,
                    [real_arg(args, 3), real_arg(args, 4), real_arg(args, 5)],
                );
            }
            Some(Ok(null_slot()))
        }
        "ResetUnitLookAt" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                appearance::reset_unit_look_at(&mut core.unit_attrs, u);
            }
            Some(Ok(null_slot()))
        }
        "ShowUnit" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                appearance::show_unit(&mut core.unit_attrs, u, bool_arg(args, 1));
            }
            Some(Ok(null_slot()))
        }
        "GetUnitName" => {
            let u = int_arg(args, 0);
            let Some(unit) = core.units.get(&u).filter(|unit| !unit.removed) else {
                return Some(Ok(string_null_slot()));
            };
            if let Some(text) = core
                .unit_attrs
                .record(u)
                .and_then(|r| r.unit_name_override.clone())
            {
                return Some(string_result(core, name, &text));
            }
            let Some((db, profile)) = &core.unit_name_profile else {
                return Some(Err(unsupported(name, UNIT_NAME_PENDING)));
            };
            let text =
                crate::objinfo::resolve_unit_obj_name(&unit.unit_id.to_be_bytes(), db, profile);
            Some(string_result(
                core,
                name,
                text.as_deref()
                    .unwrap_or(crate::world_runtime::misc_ui_flow::DEFAULT_OBJECT_NAME),
            ))
        }
        "UnitId" => {
            let s = match text_arg(core, name, args, 0) {
                Ok(s) => s,
                Err(e) => return Some(Err(e)),
            };
            let id = core.typed_unit_id(&s).unwrap_or(0);
            Some(Ok(int_slot(id)))
        }
        "UnitId2String" => {
            let id = int_arg(args, 0);
            let found = core
                .unit_attrs
                .id_to_string
                .get(&id)
                .cloned()
                .or_else(|| core.typed_unit_name_of_id(id).map(str::to_string));
            match found {
                Some(s) if !s.is_empty() => Some(string_result(core, name, &s)),
                _ => Some(Ok(string_null_slot())),
            }
        }
        "GetUnitPointValue" => {
            let u = int_arg(args, 0);
            let v = match core.units.get(&u) {
                Some(rec) => {
                    let uid = rec.unit_id;
                    appearance::get_unit_point_value_by_type(&mut core.unit_attrs, uid)
                }
                None => 0,
            };
            Some(Ok(int_slot(v)))
        }
        "GetUnitPointValueByType" => {
            let v =
                appearance::get_unit_point_value_by_type(&mut core.unit_attrs, int_arg(args, 0));
            Some(Ok(int_slot(v)))
        }
        "GetUnitFoodMade" => {
            let u = int_arg(args, 0);
            let v = match core.units.get(&u) {
                Some(rec) => {
                    let uid = rec.unit_id;
                    appearance::get_unit_food_made(&mut core.unit_attrs, u, uid)
                }
                None => 0,
            };
            Some(Ok(int_slot(v)))
        }
        "GetUnitFoodUsed" => {
            let u = int_arg(args, 0);
            let v = match core.units.get(&u) {
                Some(rec) => {
                    let uid = rec.unit_id;
                    appearance::get_unit_food_used(&mut core.unit_attrs, u, uid)
                }
                None => 0,
            };
            Some(Ok(int_slot(v)))
        }
        "GetUnitLevel" => {
            let u = int_arg(args, 0);
            let v = match core.units.get(&u) {
                Some(rec) => {
                    let (uid, f5c) = (rec.unit_id, rec.flags_5c);
                    let class_byte = core.unit_attrs.record(u).and_then(|r| r.main_class_byte);
                    let hero_lv = rec.hero.as_ref().map(get_hero_level);
                    appearance::get_unit_level(
                        &mut core.unit_attrs,
                        u,
                        uid,
                        class_byte,
                        f5c,
                        hero_lv,
                    )
                }
                None => 0,
            };
            Some(Ok(int_slot(v)))
        }
        "GetUnitRace" => {
            let u = int_arg(args, 0);
            let v = core.units.get(&u).map_or(0, |r| {
                appearance::get_unit_race(&core.unit_attrs, r.unit_id)
            });
            Some(Ok(handle_slot(v)))
        }
        "GetUnitRallyPoint" => {
            let u = int_arg(args, 0);
            if !unit_exists(core, u) {
                return Some(Ok(handle_slot(0)));
            }
            match core.unit_attrs.record(u).and_then(|r| r.rally_point) {
                Some([x, y]) => Some(Ok(handle_slot(core.create_location(x, y)))),
                None => Some(Err(unsupported(name, RALLY_POINT_PENDING))),
            }
        }
        "GetUnitRallyUnit" => {
            let u = int_arg(args, 0);
            if !unit_exists(core, u) {
                return Some(Ok(handle_slot(0)));
            }
            let rally = core.unit_attrs.record(u).and_then(|r| r.rally_unit);
            let Some(obj) = rally else {
                return Some(Ok(handle_slot(0)));
            };
            Some(Ok(handle_slot(core.unit_attrs.rally_ctx_chain(u, obj))))
        }
        "UnitShareVision" => {
            let u = int_arg(args, 0);
            if let Some(slot) = player_slot(int_arg(args, 1)) {
                if unit_exists(core, u) {
                    appearance::unit_share_vision(&mut core.unit_attrs, u, slot, bool_arg(args, 2));
                }
            }
            Some(Ok(null_slot()))
        }
        "UnitInventorySize" => {
            let u = int_arg(args, 0);
            let v = match core.units.get(&u) {
                Some(rec) => {
                    let f5c = rec.flags_5c;
                    let inv = rec.inventory.clone();
                    appearance::unit_inventory_size(&mut core.unit_attrs, u, f5c, inv.as_ref())
                }
                None => 0,
            };
            Some(Ok(int_slot(v)))
        }
        "AddUnitToStock" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                let unit_type = int_arg(args, 1);
                let current = int_arg(args, 2);
                let max = int_arg(args, 3);
                appearance::add_unit_to_stock(&mut core.unit_attrs, u, unit_type, current, max);
                // `0x6f1da610`→`0x6f3d92f0`：宿主酒馆 `'Aneu'` 售表面在册时
                // 同步上架 12 槽单位库存（缺省默认值退 0，同未装载先例）。
                let defaults = core
                    .unit_stock_default(unit_type as u32)
                    .unwrap_or_default();
                core.add_sell_stock_unit(u, unit_type as u32, current, max, defaults);
            }
            Some(Ok(null_slot()))
        }
        "AddUnitToAllStock" => {
            appearance::add_unit_to_all_stock(
                &mut core.unit_attrs,
                int_arg(args, 0),
                int_arg(args, 1),
                int_arg(args, 2),
            );
            Some(Ok(null_slot()))
        }
        "RemoveUnitFromStock" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                appearance::remove_unit_from_stock(&mut core.unit_attrs, u, int_arg(args, 1));
            }
            Some(Ok(null_slot()))
        }
        "RemoveUnitFromAllStock" => {
            appearance::remove_unit_from_all_stock(&mut core.unit_attrs, int_arg(args, 0));
            Some(Ok(null_slot()))
        }
        "SetUnitTypeSlots" => {
            let u = int_arg(args, 0);
            if unit_exists(core, u) {
                appearance::set_unit_type_slots(&mut core.unit_attrs, u, int_arg(args, 1));
            }
            Some(Ok(null_slot()))
        }
        "CreateUnitPool" => Some(Ok(handle_slot(core.unit_attrs.create_unit_pool()))),
        "DestroyUnitPool" => {
            appearance::destroy_unit_pool(&mut core.unit_attrs, int_arg(args, 0));
            Some(Ok(null_slot()))
        }
        "UnitPoolAddUnitType" => {
            appearance::unit_pool_add_unit_type(
                &mut core.unit_attrs,
                int_arg(args, 0),
                int_arg(args, 1),
                real_arg(args, 2),
            );
            Some(Ok(null_slot()))
        }
        "UnitPoolRemoveUnitType" => {
            appearance::unit_pool_remove_unit_type(
                &mut core.unit_attrs,
                int_arg(args, 0),
                int_arg(args, 1),
            );
            Some(Ok(null_slot()))
        }
        _ => None,
    }
}
