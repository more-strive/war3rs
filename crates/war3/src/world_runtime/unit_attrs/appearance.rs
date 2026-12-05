//! E-0318 Q4（36 名）：外观、动画、数据、视野、库存、商店与单位池管理（U6）。

use crate::world_runtime::item::inventory::{unit_has_inventory, AbilityInventory};
use crate::world_runtime::unit_anim;

use super::{
    unit_attrs_va, unit_field_bits, unit_flags_5c, UnitAttrState, UnitBoundaryEvent, UnitLookAt,
};

/// K-2 / T07：四通道有符号入参无符号钳位 `0..=255` 打包为 ARGB (`0xAARRGGBB`)。
///
/// 真字节对拍：`(10, 20, 30, 40) -> 0x280A_141E`；`(-1, 300, 256, 0) -> 0x0000_FFFF`。
pub fn pack_argb_clamped(r: i32, g: i32, b: i32, a: i32) -> u32 {
    let cr = r.clamp(0, 255) as u32;
    let cg = g.clamp(0, 255) as u32;
    let cb = b.clamp(0, 255) as u32;
    let ca = a.clamp(0, 255) as u32;
    (ca << 24) | (cr << 16) | (cg << 8) | cb
}

/// `GetUnitUserData`（`0x6f1e6690`，U6）：读 `[+0x27c]`。
pub fn get_unit_user_data(state: &UnitAttrState, unit: i32) -> i32 {
    state.records.get(&unit).map_or(0, |r| r.user_data_27c)
}

/// `SetUnitUserData`（`0x6f1f7bb0`，U6）：写 `[+0x27c]`。
pub fn set_unit_user_data(state: &mut UnitAttrState, unit: i32, data: i32) {
    state.record_or_default_mut(unit).user_data_27c = data;
}

/// `SetUnitVertexColor`（`0x6f1f7bd0`，U6 / K-2 / T07）：
/// 打包 ARGB 写 `[+0x2d4]`，尾跳 `vt+0xb4(ecx=unit)`。
pub fn set_unit_vertex_color(
    state: &mut UnitAttrState,
    unit: i32,
    r: i32,
    g: i32,
    b: i32,
    a: i32,
) -> u32 {
    let argb = pack_argb_clamped(r, g, b, a);
    state.push_trace("model_fetch", unit_attrs_va::MODEL_FETCH, unit, &[]);
    state.record_or_default_mut(unit).vertex_color_2d4 = argb;
    state.push_trace("vt_b4", 0xb4, unit, &[argb]);
    state.push_event(UnitBoundaryEvent::VertexColorNotify { unit, argb });
    argb
}

/// `UnitAddIndicator`（`0x6f1fa580`，U6 / T16）：
/// tag 门 → `0x6f34f3a0(ecx=1, edx=0)` → `0x6f364120(unit, 0, &argb)`。
pub fn unit_add_indicator(
    state: &mut UnitAttrState,
    unit: i32,
    r: i32,
    g: i32,
    b: i32,
    a: i32,
) -> Option<u32> {
    if !state.check_tag_gate(unit) {
        return None;
    }
    let argb = pack_argb_clamped(r, g, b, a);
    state.push_trace("indicator_ctx", unit_attrs_va::INDICATOR_CTX, 1, &[0]);
    state.push_trace(
        "indicator_add",
        unit_attrs_va::INDICATOR_ADD,
        unit,
        &[unit as u32, 0, argb],
    );
    state.push_event(UnitBoundaryEvent::AddIndicator { unit, argb });
    Some(argb)
}

/// `SetUnitColor`（`0x6f1f7410`，U6 / T25）：
/// `vt+0x64(color_id)` → `0x6f6a1200` → 尾跳 `0x6f3599b0(ecx=unit, edx=1)`。
pub fn set_unit_color(state: &mut UnitAttrState, unit: i32, color_id: i32) {
    state.push_trace("vt_64", 0x64, unit, &[color_id as u32]);
    state.push_trace(
        "color_set",
        unit_attrs_va::COLOR_SET_HANDLE,
        unit,
        &[color_id as u32],
    );
    state.push_trace(
        "color_notify_tail",
        unit_attrs_va::COLOR_NOTIFY_TAIL,
        unit,
        &[1],
    );
    state.record_or_default_mut(unit).team_color = Some(color_id);
    state.push_event(UnitBoundaryEvent::SetColor { unit, color_id });
}

/// `SetUnitScale`（`0x6f1f7a40`，U6 / T26）：
/// `0x6f6a0ad0` → `0x6f18ed50(ecx=model, edx=2, x_bits)`。
pub fn set_unit_scale(state: &mut UnitAttrState, unit: i32, x: f32, y: f32, z: f32) {
    state.push_trace("model_fetch", unit_attrs_va::MODEL_FETCH, unit, &[]);
    state.push_trace(
        "scale_set",
        unit_attrs_va::SCALE_SET,
        unit,
        &[2, x.to_bits()],
    );
    state.record_or_default_mut(unit).scale = [x, y, z];
    state.push_event(UnitBoundaryEvent::SetScale { unit, x, y, z });
}

/// 动画四式共核 `0x6f1f7280` 的稀有度标志映射（U2-W 落码；E-0332 勘误候选 6 勘正极性）：
/// `SetUnitAnimationWithRarity 0x6f1f73c0`＝`dec [rarity]; mov eax,0x10; jne; mov eax,0x20` ⇒
/// **rarity 1 → `0x20`（留最小权重），其余 → `0x10`（留最大权重）**（E-0332 事实⑨、S3 pins 6＋D 节 0／1／2／5 四例执行）。
/// 旧读法「1→0x10、其余→0x20」反向，不作前提。
pub const fn animation_rarity_flag(rarity: i32) -> u32 {
    crate::world_runtime::unit_anim::jass::rarity_flag(rarity)
}

/// `SetUnitAnimation` / `QueueUnitAnimation` / `SetUnitAnimationWithRarity` 共核 `FUN_6f1f7280`（U6；E-0332 事实⑨）。
///
/// `flag`＝请求旗：`SetUnitAnimation` 0、`QueueUnitAnimation` 2、稀有度 native 取 [`animation_rarity_flag`]。
/// 请求 id 向量＝JASS 侧分词 id（表外词取 4）后接对象数据 animProps 词，**直交请求体、不写标签表**
/// （载荷经 [`UnitBoundaryEvent::AnimRequest`] 交媒体在场侧 `world_runtime::unit_anim`）。
pub fn set_unit_animation_common(
    state: &mut UnitAttrState,
    unit: i32,
    anim_name: String,
    flag: u32,
) {
    unit_anim::jass::common_core(state, unit, &anim_name, flag);
    let rec = state.record_or_default_mut(unit);
    if flag & unit_anim::ring::FLAG_QUEUE_BITS != 0 {
        rec.queued_animations.push(anim_name.clone());
    } else {
        rec.animation_name = Some(anim_name.clone());
        rec.animation_rarity_flag = (flag & 0x30 != 0).then_some(flag & 0x30);
    }
    state.push_event(UnitBoundaryEvent::Animation {
        unit,
        queued: flag & unit_anim::ring::FLAG_QUEUE_BITS != 0,
        name: Some(anim_name),
        index: None,
        rarity_flag: flag & 0x30,
    });
}

/// `SetUnitAnimationByIndex`（`0x6f1f7250`，U6；E-0332 事实④⑨）：`0x6f6a0ad0`→`FUN_6f186820(精灵, idx, 0)`
/// （记录首 id −2、候选 `[idx]`；`idx ≥ 序列数` 无符号比较 ⇒ 记录弹出、返 0.0）。
pub fn set_unit_animation_by_index(state: &mut UnitAttrState, unit: i32, index: i32) {
    state.push_trace("model_fetch", unit_attrs_va::MODEL_FETCH, unit, &[]);
    state.push_trace(
        "anim_by_index",
        unit_attrs_va::ANIM_BY_INDEX,
        unit,
        &[index as u32],
    );
    unit_anim::jass::by_index(state, unit, index as u32);
    state.record_or_default_mut(unit).animation_index = Some(index);
    state.push_event(UnitBoundaryEvent::Animation {
        unit,
        queued: false,
        name: None,
        index: Some(index),
        rarity_flag: 0,
    });
}

/// `AddUnitAnimationProperties`（`0x6f1da540`，U6；E-0332 事实①⑨）：逐空格词查词表（表外→stand 4），`add` 真加次标签、
/// 假撤；**每处理一词即经 CUnit 槽 `+0x8c` 以主标签重发请求**（载荷＝当时整张标签表）。
pub fn add_unit_animation_properties(
    state: &mut UnitAttrState,
    unit: i32,
    prop: String,
    add: bool,
) {
    state
        .record_or_default_mut(unit)
        .animation_props
        .push((prop.clone(), add));
    let _requests = unit_anim::jass::add_properties(state, unit, &prop, add);
    state.push_event(UnitBoundaryEvent::AnimationProperty { unit, prop, add });
}

/// `SetUnitLookAt`（`0x6f1f76e0`，U6）。
pub fn set_unit_look_at(
    state: &mut UnitAttrState,
    unit: i32,
    bone: String,
    target_unit: i32,
    offset: [f32; 3],
) {
    state.push_trace("model_fetch", unit_attrs_va::MODEL_FETCH, unit, &[]);
    state.record_or_default_mut(unit).look_at = Some(UnitLookAt {
        bone: bone.clone(),
        target_unit,
        offset,
    });
    state.push_event(UnitBoundaryEvent::LookAt {
        unit,
        bone,
        target_unit,
        offset,
    });
}

/// `ResetUnitLookAt`（`0x6f1f3180`，U6）。
pub fn reset_unit_look_at(state: &mut UnitAttrState, unit: i32) {
    state.push_trace("model_fetch", unit_attrs_va::MODEL_FETCH, unit, &[]);
    state.record_or_default_mut(unit).look_at = None;
    state.push_event(UnitBoundaryEvent::ResetLookAt { unit });
}

/// `ShowUnit`（`0x6f1f7e70`，U6 / V5 两趟槽序）：
/// tag 门 → 更新 `flags_20` bit0（hidden）。
/// - 隐藏支：仅 `vt+0x84`（无收集/刷新/显示）。
/// - 显示支：`0x6f634510(unit, &vec, 0, 1)` 收集 → 第一趟逐元素 `vt+0xd0(&1)`
///   → `vt+0x80`（本体刷新）→ 第二趟注册表 `0x6fbe40a8` 侧逐元素 `vt+0xd0(&0)`
///   → `0x6f1205ce(向量, 0x6fb830b4, -2, 0)` 释放。
pub fn show_unit(state: &mut UnitAttrState, unit: i32, show: bool) {
    if !state.check_tag_gate(unit) {
        return;
    }
    if show {
        let elements = {
            let rec = state.record_or_default_mut(unit);
            rec.flags_20 &= !unit_field_bits::FLAGS_20_HIDDEN;
            rec.show_elements.clone()
        };
        state.push_trace(
            "show_collect",
            unit_attrs_va::SHOW_COLLECT,
            unit,
            &[elements.len() as u32],
        );
        for elem in &elements {
            state.push_trace("vt_d0", 0xd0, unit, &[*elem as u32, 1]);
        }
        state.push_trace("vt_80", 0x80, unit, &[]);
        let registry = state
            .records
            .get(&unit)
            .map(|r| r.show_registry_elements.clone())
            .unwrap_or_default();
        state.push_trace(
            "show_registry",
            unit_attrs_va::SHOW_REGISTRY,
            0,
            &[registry.len() as u32],
        );
        for elem in &registry {
            state.push_trace("vt_d0", 0xd0, unit, &[*elem as u32, 0]);
        }
        state.push_trace(
            "show_release",
            unit_attrs_va::SHOW_RELEASE,
            unit,
            &[0x6fb8_30b4, (-2i32) as u32, 0],
        );
    } else {
        state.record_or_default_mut(unit).flags_20 |= unit_field_bits::FLAGS_20_HIDDEN;
        state.push_trace("vt_84", 0x84, unit, &[]);
    }
    state.push_event(UnitBoundaryEvent::ShowUnit { unit, show });
}

/// `GetUnitPointValueByType`（`0x6f1e6390`，K-3 无单位门）与 `GetUnitPointValue`（`0x6f1e6370`）共尾跳 `0x6f673a80`。
pub fn get_unit_point_value_by_type(state: &mut UnitAttrState, unit_id: i32) -> i32 {
    let val = state.type_data_of(unit_id).map_or(0, |t| t.point_value);
    state.push_trace(
        "point_value_tail",
        unit_attrs_va::POINT_VALUE_TAIL,
        unit_id,
        &[val as u32],
    );
    val
}

/// `GetUnitFoodMade`（`0x6f1e61c0`，T18）：尾跳 `0x6f662900`（ecx=`[unit+0x30]`）。
pub fn get_unit_food_made(state: &mut UnitAttrState, unit: i32, unit_id: i32) -> i32 {
    let val = state.type_data_of(unit_id).map_or(0, |t| t.food_made);
    state.push_trace(
        "food_made_tail",
        unit_attrs_va::FOOD_MADE_TAIL,
        unit_id,
        &[unit as u32, val as u32],
    );
    val
}

/// `GetUnitFoodUsed`（`0x6f1e61e0`，T18）：尾跳 `0x6f662960`（ecx=`[unit+0x30]`）。
pub fn get_unit_food_used(state: &mut UnitAttrState, unit: i32, unit_id: i32) -> i32 {
    let val = state.type_data_of(unit_id).map_or(0, |t| t.food_used);
    state.push_trace(
        "food_used_tail",
        unit_attrs_va::FOOD_USED_TAIL,
        unit_id,
        &[unit as u32, val as u32],
    );
    val
}

/// `GetUnitLevel`（`0x6f1e6210`，U6 / V1 / E-0308 同源）：
/// tag 门 → 英雄体门槛＝`byte[+0x33] ∈ 'A'..='Z'` **且** `[+0x5c]&0x40000000==0`
/// → 英雄等级（`AGILE(+0x6c)+1`；`[+0x1f0]==0` 的体内回退由调用方 `hero_level=None`
/// 承载 → 夹取体 `base_level`）；门槛外一律夹取体。
pub fn get_unit_level(
    state: &mut UnitAttrState,
    unit: i32,
    unit_id: i32,
    main_class_byte: Option<u8>,
    flags_5c: u32,
    hero_level: Option<i32>,
) -> i32 {
    if !state.check_tag_gate(unit) {
        return 0;
    }
    let class_byte = main_class_byte.unwrap_or(((unit_id as u32) >> 24) as u8);
    let hero_class = class_byte.is_ascii_uppercase();
    let is_illusion = (flags_5c & unit_flags_5c::ILLUSION) != 0;
    if hero_class && !is_illusion {
        if let Some(lv) = hero_level {
            return lv;
        }
    }
    state.type_data_of(unit_id).map_or(0, |t| t.base_level)
}

/// `GetUnitRace`（`0x6f1e63d0`，U6）：尾跳 `0x6f668e40`。
pub fn get_unit_race(state: &UnitAttrState, unit_id: i32) -> i32 {
    state.type_data_of(unit_id).map_or(0, |t| t.race_id)
}

/// `UnitShareVision`（`0x6f1fb340`，E-0259 `unit+0x24` 位图与引用计数门）。
pub fn unit_share_vision(state: &mut UnitAttrState, unit: i32, player_slot: i32, share: bool) {
    if !(0..32).contains(&player_slot) {
        return;
    }
    let bit = 1_u32 << (player_slot as u32);
    let rec = state.record_or_default_mut(unit);
    if share {
        rec.vision_share_24 |= bit;
    } else if rec.vision_share_refs[player_slot as usize] == 0 {
        rec.vision_share_24 &= !bit;
    }
}

/// `UnitInventorySize`（`0x6f1faee0`，T19 / E-0309 6 格背包）：
/// `0x6f6518d0`（`unit_has_inventory`）通过时尾跳 `0x6f66dfe0` 返回格数，否则 0。
pub fn unit_inventory_size(
    state: &mut UnitAttrState,
    unit: i32,
    flags_5c: u32,
    inventory: Option<&AbilityInventory>,
) -> i32 {
    let has = unit_has_inventory(flags_5c, inventory);
    state.push_trace(
        "inventory_pred",
        unit_attrs_va::INVENTORY_PRED,
        unit,
        &[u32::from(has)],
    );
    if !has {
        return 0;
    }
    let size = inventory.map_or(0, |inv| inv.get_size() as i32);
    state.push_trace(
        "inventory_size_tail",
        unit_attrs_va::INVENTORY_SIZE_TAIL,
        unit,
        &[size as u32],
    );
    size
}

/// `AddUnitToStock`（`0x6f1da610`）。
pub fn add_unit_to_stock(
    state: &mut UnitAttrState,
    unit: i32,
    unit_id: i32,
    current_stock: i32,
    stock_max: i32,
) {
    state
        .record_or_default_mut(unit)
        .stock_units
        .insert(unit_id, (current_stock, stock_max));
    state.push_event(UnitBoundaryEvent::StockOp {
        unit: Some(unit),
        unit_id,
        current: current_stock,
        max: stock_max,
        remove: false,
    });
}

/// `AddUnitToAllStock`（`0x6f1da5f0`）。
pub fn add_unit_to_all_stock(
    state: &mut UnitAttrState,
    unit_id: i32,
    current_stock: i32,
    stock_max: i32,
) {
    state.all_stock.insert(unit_id, (current_stock, stock_max));
    state.push_event(UnitBoundaryEvent::StockOp {
        unit: None,
        unit_id,
        current: current_stock,
        max: stock_max,
        remove: false,
    });
}

/// `RemoveUnitFromStock`（`0x6f1f2fc0`）。
pub fn remove_unit_from_stock(state: &mut UnitAttrState, unit: i32, unit_id: i32) {
    state
        .record_or_default_mut(unit)
        .stock_units
        .remove(&unit_id);
    state.push_event(UnitBoundaryEvent::StockOp {
        unit: Some(unit),
        unit_id,
        current: 0,
        max: 0,
        remove: true,
    });
}

/// `RemoveUnitFromAllStock`（`0x6f1f2fb0`）。
pub fn remove_unit_from_all_stock(state: &mut UnitAttrState, unit_id: i32) {
    state.all_stock.remove(&unit_id);
    state.push_event(UnitBoundaryEvent::StockOp {
        unit: None,
        unit_id,
        current: 0,
        max: 0,
        remove: true,
    });
}

/// `SetUnitTypeSlots`（`0x6f1f7b00`）。
pub fn set_unit_type_slots(state: &mut UnitAttrState, unit: i32, slots: i32) {
    state.record_or_default_mut(unit).type_slots = Some(slots);
    state.push_event(UnitBoundaryEvent::TypeSlots { unit, slots });
}

/// `DestroyUnitPool`（`0x6f1df810`，E-0292 `vt+0x5c` 延迟销毁标记）。
pub fn destroy_unit_pool(state: &mut UnitAttrState, pool: i32) -> bool {
    if let Some(rec) = state.unit_pool_mut(pool) {
        rec.destroy_requested = true;
        state.push_trace("vt_5c", 0x5c, pool, &[]);
        true
    } else {
        false
    }
}

/// `UnitPoolAddUnitType`（`0x6f1fb070`）。
pub fn unit_pool_add_unit_type(
    state: &mut UnitAttrState,
    pool: i32,
    unit_id: i32,
    weight: f32,
) -> bool {
    if let Some(rec) = state.unit_pool_mut(pool) {
        if let Some(existing) = rec.entries.iter_mut().find(|(id, _)| *id == unit_id) {
            existing.1 = weight;
        } else {
            rec.entries.push((unit_id, weight));
        }
        true
    } else {
        false
    }
}

/// `UnitPoolRemoveUnitType`（`0x6f1fb090`）。
pub fn unit_pool_remove_unit_type(state: &mut UnitAttrState, pool: i32, unit_id: i32) -> bool {
    if let Some(rec) = state.unit_pool_mut(pool) {
        rec.entries.retain(|(id, _)| *id != unit_id);
        true
    } else {
        false
    }
}
