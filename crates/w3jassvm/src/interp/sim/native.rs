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

    // —— 指令族（命令上下文 2.3；3.11b 整型半边落：串四变体 + ById 四变体
    // + Instant 四变体〔串两/ById 两〕；Build/Neutral 留零值桩——建造与
    // 中立商店购买语义世界侧未建，诚实留在桩册）。参数序：单位句柄、
    // 指令（串或 ById 的整型 order id）、（点/位置/目标）。
    // 指令串大小写敏感、未识指令如实 false（war3 对单位不能接受的指令亦
    // 返 false——假设档：未逐一逆向，按字面匹配）。
    if let Some((order, by_id)) = name.strip_prefix("Issue").and_then(|n| match n {
        "PointOrder" | "PointOrderLoc" | "TargetOrder" | "ImmediateOrder" | "InstantPointOrder"
        | "InstantTargetOrder" => Some((n, false)),
        "PointOrderById"
        | "PointOrderByIdLoc"
        | "TargetOrderById"
        | "ImmediateOrderById"
        | "InstantPointOrderById"
        | "InstantTargetOrderById" => Some((n, true)),
        _ => None,
    }) {
        let handle = args.first().and_then(Value::as_handle);
        let unit = handle.and_then(|h| it.sim.world_of.get(&h.0).copied());
        // ById：整型 order id → 串（OrderId2String 同源反查——id↔串全表
        // 350 行已落〔277 刀，orderev::orders〕：基础命令段 + 技能段（如
        // 852095 thunderbolt——ById 施法入口闭环）+ 4CC 兜底）。无串 id
        // （物品被动族，FF4 宝石 IssueImmediateOrderById(852625)=AItb
        // 显影尘）反查空串 → 第三级直连路由（278 刀）：引擎内表
        // id→ability + 单位技能册命中即施（不依赖 aord 串注入）
        let (order_str, order_id): (std::borrow::Cow<'_, str>, Option<i32>) = if by_id {
            match args.get(1) {
                Some(Value::Int(id)) => (
                    std::borrow::Cow::Owned(super::super::orderev::order_string_of(*id)),
                    Some(*id),
                ),
                _ => (std::borrow::Cow::Borrowed(""), None),
            }
        } else {
            (
                match args.get(1) {
                    Some(Value::Str(s)) => std::borrow::Cow::Borrowed(s.as_ref()),
                    _ => std::borrow::Cow::Borrowed(""),
                },
                None,
            )
        };
        let order_str = order_str.as_ref();
        // 形态：直 x,y 点（Point/InstantPoint 及 ById 同形）；Loc 从几何域
        // 位置表读（对齐 units 域 CreateUnitAtLoc 的 loc_get 读法；坏柄 → (0,0)）
        let point = if matches!(
            order,
            "PointOrder" | "InstantPointOrder" | "PointOrderById" | "InstantPointOrderById"
        ) {
            Some((
                args.get(2).map_or(0.0, Value::as_num),
                args.get(3).map_or(0.0, Value::as_num),
            ))
        } else if matches!(order, "PointOrderLoc" | "PointOrderByIdLoc") {
            args.get(2)
                .and_then(Value::as_handle)
                .and_then(|l| it.geom.loc_get(l))
        } else {
            None
        };
        // 目标是 widget 基型：单位句柄走 world_of；**破坏物句柄走
        // destruct_of**（G2 杀树令——脚本 `IssueTargetOrder(u,"attack",
        // tree)` 的标准写法，348 客户端点树同径）；物品句柄两表皆无 →
        // 两臂俱空（物品令 id 面另记余量）。Instant 两形的尾参
        // instantTargetWidget（即时效果目标）v1 忽略——「即时令不清令
        // 队列」的队列差异同记余量（世界侧令队列未建，同径入令是最接近
        // 现状的诚实行为）
        let target_widget = if matches!(
            order,
            "TargetOrder" | "InstantTargetOrder" | "TargetOrderById" | "InstantTargetOrderById"
        ) {
            args.get(2).and_then(Value::as_handle)
        } else {
            None
        };
        let target = target_widget.and_then(|h| it.sim.world_of.get(&h.0).copied());
        let target_tree = target_widget.and_then(|h| it.sim.destruct_of.get(&h.0).copied());
        let immediate = matches!(order, "ImmediateOrder" | "ImmediateOrderById");
        // Instant* 家族（分刀 2）：走即时分岔——效果同面、队列保留
        let instant = order.starts_with("Instant");
        let to_unit = matches!(
            order,
            "TargetOrder" | "InstantTargetOrder" | "TargetOrderById" | "InstantTargetOrderById"
        );
        let to_point = matches!(
            order,
            "PointOrder"
                | "PointOrderLoc"
                | "PointOrderById"
                | "PointOrderByIdLoc"
                | "InstantPointOrder"
                | "InstantPointOrderById"
        );
        let Some(unit) = unit else {
            return Some(Ok(Value::Bool(false))); // 未桥接单位（backend 后挂/摆件）
        };
        let mut backend = it.sim.backend.take().expect("checked above");
        let ok = match order {
            _ if order_str == "stop" && immediate => backend.order_stop(unit),
            _ if (order_str == "attack" || order_str == "smart") && to_unit => {
                match (target, target_tree) {
                    // 破坏物臂：目标树（与单位臂互斥——一个句柄只在一表）
                    (_, Some(d)) if !instant => backend.order_attack_destructible(unit, d),
                    (Some(t), _) if instant => backend.order_instant_attack(unit, t),
                    (Some(t), _) => backend.order_attack(unit, t),
                    // 即时形攻击树：world 侧无即时杀树语义，如实 false
                    _ => false,
                }
            }
            _ if (order_str == "attack" || order_str == "smart") && to_point => match point {
                Some((x, y)) if instant => backend.order_instant_attack_move(unit, x, y),
                Some((x, y)) => backend.order_attack_move(unit, x, y),
                None => false,
            },
            _ if order_str == "move" && to_point => match point {
                Some((x, y)) if instant => backend.order_instant_move(unit, x, y),
                Some((x, y)) => backend.order_move(unit, x, y),
                None => false,
            },
            // 技能 order 串路由（3.11b）：基础命令四串之外，查单位技能册的
            // 已学技能 × 注入的 order 串表（aord=Order 真值，如 "thunderbolt"），
            // 命中即施法——真图脚本施法惯用入口（串形态；ById 经全表反查
            // 归一到串，277 刀）。等级 = 技能册等级；同一串多技能取
            // 「技能添加序首个」（假设档）。
            // 第三级·直连（278 刀）：ById 且反查空串（无串 id——物品被动
            // 族，引擎内建表无 OrderId2String 行）→ 引擎 id→ability 内表
            // + 技能册按 code 命中即施（**不依赖 aord 串注入**——AItb 族
            // 的 Profile 段无 Order= 键，勘察实证）。FF4 宝石
            // IssueImmediateOrderById(dummy, 852625) → AItb 显影尘是真图
            // 调用点；被动族受理口径未证（假设档：同径入令）
            _ => {
                let skill = handle.and_then(|h| {
                    let u = it.units.get(h)?;
                    if let Some(id) = order_id.filter(|_| order_str.is_empty()) {
                        let want = super::super::orderev::order_ability_of(id)?;
                        u.abilities
                            .iter()
                            .find(|entry| entry.code == want)
                            .map(|entry| (entry.code, entry.level))
                    } else {
                        u.abilities
                            .iter()
                            .find(|entry| {
                                it.sim
                                    .ability_orders
                                    .get(&entry.code)
                                    .is_some_and(|s| s == order_str)
                            })
                            .map(|entry| (entry.code, entry.level))
                    }
                });
                match skill {
                    Some((ability, level)) if level > 0 => {
                        let level = level.clamp(0, i32::from(u8::MAX)) as u8;
                        if instant {
                            backend.cast_ability_instant(unit, ability, level, target, point)
                        } else {
                            backend.cast_ability(unit, ability, level, target, point)
                        }
                    }
                    _ => false,
                }
            }
        };
        it.sim.backend = Some(backend);
        // 发令事件族（141 单源化）：受理只记账 current_order——事件由
        // 世界 apply 入队、桥泵经 fire_world_order 回灌（脚本 Issue 与
        // 网络玩家令同径；139 期的 native 直接点火已删，防双发）
        if ok {
            if let Some(h) = handle {
                let id = super::super::orderev::order_id_of(order_str);
                if let Some(u) = it.units.get_mut(h) {
                    u.current_order = id;
                }
            }
        }
        return Some(Ok(Value::Bool(ok)));
    }
    None
}
