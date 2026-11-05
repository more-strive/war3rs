//! native 分派：地形/寻格/物品使用/写侧地形/指令族——全部经 [`super::SimBackend`]
//! 落到世界；backend 缺席或未接的名字返回 None 交给后续域。

use crate::value::{Handle, Value};
use crate::{ExecError, Interp};

/// 域分派。None = 不受理（backend 缺席或本域未接的名字——直通后续域）
pub(crate) fn native(
    it: &mut Interp<'_>,
    name: &str,
    args: &[Value],
    _line: u32,
) -> Option<Result<Value, ExecError>> {
    // ConvertPathingType 是纯 VM memo（players/events Convert 族同款）——
    // 必须在 backend 门**之前**：真图 PATHING_TYPE_* 全局常量在 init_globals
    // 期初始化，彼时桥尚未挂（顺序：load → init_globals → set_sim_backend
    // → config/main）；门后放会令常量全 null
    if name == "ConvertPathingType" {
        let code = match args.first() {
            Some(Value::Int(v)) => *v,
            _ => 0,
        };
        let h = match it.sim.pathing_h.get(&code) {
            Some(&h) => Handle(h),
            None => {
                let h = it.alloc_handle();
                it.sim.pathing_h.insert(code, h.0);
                it.sim.pathing_c.insert(h.0, code);
                h
            }
        };
        return Some(Ok(Value::Handle(h)));
    }

    it.sim.backend.as_ref()?; // backend 缺席 = 本域不受理（借用即弃，只做判空）
                              // 地形读三件套（写侧 SetTerrainType/SetBlight 是后续刀，仍是零值桩）：
                              // 真值在 backend（w3bridge 持 w3e 数据）；签名 x,y 两实参
    if matches!(
        name,
        "GetTerrainType" | "GetTerrainVariance" | "IsPointBlighted"
    ) {
        let (x, y) = (
            args.first().map_or(0.0, Value::as_num),
            args.get(1).map_or(0.0, Value::as_num),
        );
        let mut backend = it.sim.backend.take().expect("checked above");
        let v = match name {
            "GetTerrainType" => Value::Int(backend.terrain_type_at(x, y)),
            "GetTerrainVariance" => Value::Int(backend.terrain_variance_at(x, y)),
            _ => Value::Bool(backend.point_blighted(x, y)),
        };
        it.sim.backend = Some(backend);
        return Some(Ok(v));
    }

    // —— 寻格三件（2.5 收官件）：ConvertPathingType memo（同码同柄，==
    // 常量本体惯用法）+ IsTerrainPathable 读 + SetTerrainPathable 写。
    // 码经 memo 反查；坏柄/解码不出 → WALKABILITY(1) 假设档（零值桩时代
    // pathingtype 恒 null，脚本传进来的只有真常量柄——解码不出属异常输入）
    if matches!(
        name,
        "ConvertPathingType" | "IsTerrainPathable" | "SetTerrainPathable"
    ) {
        let num = |i: usize| args.get(i).map_or(0.0, Value::as_num);
        let flag = |i: usize| args.get(i).is_some_and(Value::as_bool);
        match name {
            "IsTerrainPathable" => {
                let code = args
                    .get(2)
                    .and_then(Value::as_handle)
                    .and_then(|h| it.sim.pathing_c.get(&h.0).copied())
                    .unwrap_or(1);
                let mut backend = it.sim.backend.take().expect("checked above");
                let v = backend.terrain_pathable(num(0), num(1), code);
                it.sim.backend = Some(backend);
                return Some(Ok(Value::Bool(v)));
            }
            _ => {
                let code = args
                    .get(2)
                    .and_then(Value::as_handle)
                    .and_then(|h| it.sim.pathing_c.get(&h.0).copied())
                    .unwrap_or(1);
                let mut backend = it.sim.backend.take().expect("checked above");
                backend.set_terrain_pathable(num(0), num(1), code, flag(3));
                it.sim.backend = Some(backend);
                return Some(Ok(Value::Null));
            }
        }
    }

    // —— 物品主动使用（3.4 收尾）：UnitUseItem×3——物品 4CC 查名册**首技能**
    // （v1 假设档：多技能取首个、等级恒 1——DotA 物品主动皆 1 级；充能不
    // 消费、在包性不查，记档）→ 直入 3.3 世界施法闸 cast_ability（不经
    // 技能册等级闸——物品授予不走 UnitAddAbility，技能册查不到是常态而非
    // 未学）。目标为 widget 基型：非单位句柄无世界映射 → None（如实不施）
    if matches!(
        name,
        "UnitUseItem" | "UnitUseItemPoint" | "UnitUseItemTarget"
    ) {
        let handle = |i: usize| args.get(i).and_then(Value::as_handle);
        let num = |i: usize| args.get(i).map_or(0.0, Value::as_num);
        let ability = handle(1)
            .and_then(|h| it.item.type_id_of(h))
            .and_then(|t| it.item.info_of(t))
            .and_then(|i| i.ability_ids.first().copied());
        let unit = handle(0).and_then(|u| it.sim.world_of.get(&u.0).copied());
        if let (Some(unit), Some(ability)) = (unit, ability) {
            let (target, point) = match name {
                "UnitUseItem" => (None, None),
                "UnitUseItemPoint" => (None, Some((num(2), num(3)))),
                _ => (
                    handle(2).and_then(|t| it.sim.world_of.get(&t.0).copied()),
                    None,
                ),
            };
            let mut backend = it.sim.backend.take().expect("checked above");
            backend.cast_ability(unit, ability, 1, target, point);
            it.sim.backend = Some(backend);
        }
        return Some(Ok(Value::Null));
    }

    // —— 写侧地形（2.5）：SetTerrainType 六参（x,y,terrainType,variation,
    // area,shape——common.j 实证）+ SetBlight 族四变体（owner 形参不分层：
    // 单荒芜层，IsPointBlighted 无主问询记档；Loc/Rect 变体借几何域句柄
    // 取位）。SetTerrainPathable（wpm 寻路面）与 SetWaterBaseColor（interp
    // 壳面）仍留桩记档——v1 范围外
    if matches!(
        name,
        "SetTerrainType" | "SetBlight" | "SetBlightPoint" | "SetBlightLoc" | "SetBlightRect"
    ) {
        let int = |i: usize| match args.get(i) {
            Some(Value::Int(v)) => *v,
            _ => 0,
        };
        let num = |i: usize| args.get(i).map_or(0.0, Value::as_num);
        let flag = |i: usize| args.get(i).is_some_and(Value::as_bool);
        let handle = |i: usize| args.get(i).and_then(Value::as_handle);
        let mut backend = it.sim.backend.take().expect("checked above");
        match name {
            "SetTerrainType" => {
                backend.set_terrain_type(num(0), num(1), int(2), int(3), int(4), int(5))
            }
            "SetBlight" => backend.set_blight(num(1), num(2), num(3), flag(4)),
            "SetBlightPoint" => backend.set_blight_cell(num(1), num(2), flag(3)),
            "SetBlightLoc" => {
                // loc 句柄取位（2.5 首个 loc 消费面；null/坏柄落 (0,0) 假设档）
                let (x, y) = handle(1)
                    .and_then(|h| it.geom.loc_get(h))
                    .unwrap_or((0.0, 0.0));
                backend.set_blight(x, y, num(2), flag(3));
            }
            _ => {
                if let Some(r) = handle(1).and_then(|h| it.geom.rect_get(h)) {
                    backend.set_blight_rect(r.minx, r.miny, r.maxx, r.maxy, flag(2));
                }
            }
        }
        it.sim.backend = Some(backend);
        return Some(Ok(Value::Null));
    }

    // —— 指令族（命令上下文 2.3，v1 = 四个字符串变体；ById/Instant/Build
    // 留零值桩——诚实留在桩册）。参数序：单位句柄、指令串、（点/位置/目标）。
    // 指令串大小写敏感、未识指令如实 false（war3 对单位不能接受的指令亦
    // 返 false——假设档：未逐一逆向，按字面匹配）。
    if let Some(order) = name.strip_prefix("Issue").and_then(|n| {
        // IssuePointOrder / IssuePointOrderLoc / IssueTargetOrder / IssueImmediateOrder
        // （ById 后缀的整型指令变体不在此列——仍在桩册）
        match n {
            "PointOrder" | "PointOrderLoc" | "TargetOrder" | "ImmediateOrder" => Some(n),
            _ => None,
        }
    }) {
        let handle = args.first().and_then(Value::as_handle);
        let unit = handle.and_then(|h| it.sim.world_of.get(&h.0).copied());
        let order_str = match args.get(1) {
            Some(Value::Str(s)) => s.as_ref(),
            _ => "",
        };
        // 点坐标：PointOrder 直接实参；PointOrderLoc 从几何域位置表读
        // （对齐 units 域 CreateUnitAtLoc 的 loc_get 读法；坏柄 → (0,0)）
        let point = if order == "PointOrder" {
            Some((
                args.get(2).map_or(0.0, Value::as_num),
                args.get(3).map_or(0.0, Value::as_num),
            ))
        } else if order == "PointOrderLoc" {
            args.get(2)
                .and_then(Value::as_handle)
                .and_then(|l| it.geom.loc_get(l))
        } else {
            None
        };
        let target = if order == "TargetOrder" {
            args.get(2).and_then(Value::as_handle).and_then(|h| {
                // 目标是 widget 基型：非单位句柄（物品/可破坏物）无世界映射 → None
                it.sim.world_of.get(&h.0).copied()
            })
        } else {
            None
        };
        let Some(unit) = unit else {
            return Some(Ok(Value::Bool(false))); // 未桥接单位（backend 后挂/摆件）
        };
        let mut backend = it.sim.backend.take().expect("checked above");
        let ok = match order {
            _ if order_str == "stop" && order == "ImmediateOrder" => backend.order_stop(unit),
            _ if (order_str == "attack" || order_str == "smart") && order == "TargetOrder" => {
                match target {
                    Some(t) => backend.order_attack(unit, t),
                    None => false,
                }
            }
            _ if (order_str == "attack" || order_str == "smart")
                && (order == "PointOrder" || order == "PointOrderLoc") =>
            {
                match point {
                    Some((x, y)) => backend.order_attack_move(unit, x, y),
                    None => false,
                }
            }
            _ if order_str == "move" && (order == "PointOrder" || order == "PointOrderLoc") => {
                match point {
                    Some((x, y)) => backend.order_move(unit, x, y),
                    None => false,
                }
            }
            // 技能 order 串路由（3.11b）：基础命令四串之外，查单位技能册的
            // 已学技能 × 注入的 order 串表（aord=Order 真值，如 "thunderbolt"），
            // 命中即施法——真图脚本施法惯用入口（字符串形态；数字 ById 的
            // order id 表在引擎二进制，留桩诚实记档）。等级 = 技能册等级；
            // 同一串多技能取「技能添加序首个」（假设档）
            _ => {
                let skill = handle.and_then(|h| {
                    it.units.get(h).and_then(|u| {
                        u.abilities
                            .iter()
                            .find(|entry| {
                                it.sim
                                    .ability_orders
                                    .get(&entry.code)
                                    .is_some_and(|s| s == order_str)
                            })
                            .map(|entry| (entry.code, entry.level))
                    })
                });
                match skill {
                    Some((ability, level)) if level > 0 => backend.cast_ability(
                        unit,
                        ability,
                        level.clamp(0, i32::from(u8::MAX)) as u8,
                        target,
                        point,
                    ),
                    _ => false,
                }
            }
        };
        it.sim.backend = Some(backend);
        // 发令事件族（2.3 余量）：受理（true）即点火三形（假设档：拒令
        // 是否发事件未证，v1 不发）；同拍记账 current_order（GetUnitCurrentOrder）
        if ok {
            if let Some(h) = handle {
                let (uc, pc) = match order {
                    "ImmediateOrder" => (
                        super::super::orderev::UNIT_ISSUED_ORDER,
                        super::super::orderev::PLAYER_ISSUED_ORDER,
                    ),
                    "PointOrder" | "PointOrderLoc" => (
                        super::super::orderev::UNIT_ISSUED_POINT_ORDER,
                        super::super::orderev::PLAYER_ISSUED_POINT_ORDER,
                    ),
                    _ => (
                        super::super::orderev::UNIT_ISSUED_TARGET_ORDER,
                        super::super::orderev::PLAYER_ISSUED_TARGET_ORDER,
                    ),
                };
                let ctx = super::super::sched::OrderCtx {
                    id: super::super::orderev::order_id_of(order_str),
                    x: point.map_or(0.0, |p| p.0),
                    y: point.map_or(0.0, |p| p.1),
                    target: (order == "TargetOrder")
                        .then(|| args.get(2).and_then(Value::as_handle))
                        .flatten(),
                };
                if let Some(u) = it.units.get_mut(h) {
                    u.current_order = ctx.id;
                }
                if let Err(e) = super::super::orderev::fire(it, h, uc, pc, ctx) {
                    return Some(Err(e));
                }
            }
        }
        return Some(Ok(Value::Bool(ok)));
    }
    None
}
