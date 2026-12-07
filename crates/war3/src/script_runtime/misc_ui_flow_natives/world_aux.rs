//! M2 世界辅助交互面（E-0328 §3；入口 VA 取静态摘要 §1 名表）。
//!
//! 状态体＝[`crate::world_runtime::misc_ui_flow::world_aux`]。跨域真相：小地图
//! 滤镜偏好/指示器/守卫位/密度/随机池在本域；荒地格集与寻路位在
//! `player_trig_geom`；资源量在 `UnitRecord.resource_amount`；人口占用在
//! `core.unit_attrs` 类型数据；队伍数/起始位优先级在 `core.map_host`。
//!
//! **E-0328 增补二 M6–M7 已闭**（U-M9／U-M11 由 R84 取证窗闭合）：事件读取三
//! 名按 `evtData` 两对 CAgentPtr 读（`+0x38/+0x3c` 玩家级、`+0x2c/+0x30` 单位
//! 级）＋键集门；枚举包装两名按 `0x6f211290` 核逐句（槽 `0..11` 升序、EMPTY
//! 跳过、filter 先于联盟判定、`IsPlayerAlly(cand, whichPlayer)` 单向）。

use super::{
    bool_arg, bool_slot, handle_arg, handle_slot, int_arg, int_slot, null_slot, out_string,
    player_slot, real_arg, real_slot, string_slot, text_arg, unsupported,
};
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::{
    AgentPtrPair, FilterVerdict, ForceEnumStation, ForceFinish, RectRecord, TickExecCore,
    PLAYER_HANDLE_BASE,
};
use crate::world_runtime::misc_ui_flow::world_aux::{
    self, corpse_facing_rad, CorpseRecord, UNIT_FLAG_RESOURCE,
};
use crate::world_runtime::player_trig_geom::PATHING_BIT_BLIGHT;
use crate::world_runtime::terrain_widget::TerrainDomain;

/// 建造完成两键（`0x8021c` 玩家级／`0x80241` 单位级，`GetConstructedStructure`
/// 键集）。
const CONSTRUCT_FINISH_KEYS: [u32; 2] = [0x8021c, 0x80241];
/// 攻击事件四键（`GetAttacker`：玩家级 `0x80212` 读 `+0x38`、单位级 `0x8023e`
/// 读 `+0x2c`）。
const ATTACK_PLAYER_KEY: u32 = 0x80212;
const ATTACK_UNIT_KEY: u32 = 0x8023e;
/// 救援事件四键（`GetRescuer`：玩家级 `0x80213`、单位级 `0x8023f`）。
const RESCUE_PLAYER_KEY: u32 = 0x80213;
const RESCUE_UNIT_KEY: u32 = 0x8023f;
/// 枚举核玩家槽上界（`0x6f211290` 循环 `cmp edi, 0xc; jb`——严格 `0..11`，
/// 中立槽 `12..15` 不进枚举）。
const FORCE_ENUM_SLOT_LIMIT: i32 = 12;

pub(super) fn dispatch(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    let slot = match name {
        // 0x6f364120：8 槽指示器数组（步长 0x18）；实参 red,green,blue,alpha。
        "AddIndicator" => {
            core.misc_ui_flow.world.add_indicator(
                handle_arg(args, 0),
                int_arg(args, 1),
                int_arg(args, 2),
                int_arg(args, 3),
                int_arg(args, 4),
            );
            null_slot()
        }
        // 检 [unit+0x5c]>>17 & 1 → 资源能力 [abil+0x6c] 累加 amount（与
        // SetResourceAmount/GetResourceAmount 同一格）。
        "AddResourceAmount" => {
            let (unit, amount) = (handle_arg(args, 0), int_arg(args, 1));
            if let Some(rec) = core.units.get_mut(&unit) {
                if rec.flags_5c & UNIT_FLAG_RESOURCE != 0 {
                    rec.resource_amount =
                        Some(rec.resource_amount.unwrap_or(0).wrapping_add(amount));
                }
            }
            null_slot()
        }
        // 0x6f655520：元数据链按等级/非英雄首字节/气候符过滤后 RNG 流 0x22 等权
        // 抽取——候选池宿主显式供给（U-M7），随机字取宿主 rand 面（与
        // ChooseRandomItem 同 RNG_RangeIndex@0x6f675f30；与 JASS 单例的关系
        // U-I18 沿留）。空池→0 且不取随机数。
        "ChooseRandomCreep" => {
            let level = int_arg(args, 0);
            let pool: Vec<i32> = core
                .misc_ui_flow
                .world
                .creep_pool
                .iter()
                .filter(|(id, lv)| world_aux::creep_candidate(*id, *lv, level))
                .map(|(id, _)| *id)
                .collect();
            let pick = pick_from_pool(core, &pool);
            int_slot(pick)
        }
        "ChooseRandomNPBuilding" => {
            let pool = core.misc_ui_flow.world.npc_building_pool.clone();
            let pick = pick_from_pool(core, &pool);
            int_slot(pick)
        }
        // 度转弧 0x3c8efa35（软浮点乘，E-0328 增补一 CORPSE-01..11）→ 创建单位
        // 0x6f630f20 → 状态事件 → 转尸体。
        // `UnitRecord.face` 沿 native 实参口径（度），弧度值落 `CorpseRecord`。
        "CreateCorpse" => {
            let owner = player_slot(handle_arg(args, 0));
            let (id, x, y, face_deg) = (
                int_arg(args, 1),
                real_arg(args, 2),
                real_arg(args, 3),
                real_arg(args, 4),
            );
            let h = core.create_unit_world_crate(owner, id, x, y, face_deg);
            core.misc_ui_flow.world.corpses.push(CorpseRecord {
                handle: h,
                player_slot: owner,
                unit_id: id,
                x,
                y,
                facing_rad: corpse_facing_rad(face_deg),
            });
            handle_slot(h)
        }
        // 偏好 0x38／0x39，读侧归一化 val != 0（返回型 I／B 各按名表）。
        "GetAllyColorFilterState" => {
            int_slot(i32::from(core.misc_ui_flow.minimap.get_ally_color_filter()))
        }
        "GetCreepCampFilterState" => bool_slot(core.misc_ui_flow.minimap.get_creep_camp_filter()),
        "SetAllyColorFilterState" => {
            core.misc_ui_flow
                .minimap
                .set_ally_color_filter(int_arg(args, 0));
            null_slot()
        }
        "SetCreepCampFilterState" => {
            core.misc_ui_flow
                .minimap
                .set_creep_camp_filter(i32::from(bool_arg(args, 0)));
            null_slot()
        }
        // 0x6f326ba0：查对象键 "name"，空/缺失回退 "Default string"；null 入口返 null。
        "GetObjectName" => {
            let id = int_arg(args, 0);
            if id == 0 {
                return Some(Ok(string_slot(0)));
            }
            let text = world_aux::object_name_or_default(
                core.unit_attrs.id_to_string.get(&id).map(String::as_str),
            )
            .to_string();
            return Some(out_string(core, name, &text));
        }
        // 0x6f76d960(0)：界族分派器 EDX==0 → 四界 getter（E-0298）——地图域四界
        // 构造 rect 句柄。
        "GetWorldBounds" => {
            let dom = core.terrain_widget.terrain.domain();
            let h = core.alloc_rect_crate(RectRecord {
                min_x: dom.min_x,
                min_y: dom.min_y,
                max_x: dom.max_x,
                max_y: dom.max_y,
                destroy_requested: false,
            });
            core.misc_ui_flow.world.world_bounds_rect = Some(h);
            handle_slot(h)
        }
        // 对象表 [entry+0x60]/[+0x5c]（unit_attrs 类型数据同位）。
        "GetFoodMade" => int_slot(
            core.unit_attrs
                .type_data_of(int_arg(args, 0))
                .map_or(0, |t| t.food_made),
        ),
        "GetFoodUsed" => int_slot(
            core.unit_attrs
                .type_data_of(int_arg(args, 0))
                .map_or(0, |t| t.food_used),
        ),
        // [CGameState+0x9c]（SetTeams 写同一面）。
        "GetTeams" => int_slot(core.map_host.teams.unwrap_or(0)),
        // 界检 i,j<12；记录 +0xbc 数组第 j 项 {+0 slot, +4 prio}（SetStartLocPrio 写）。
        "GetStartLocPrio" => int_slot(start_loc_prio(core, args).map_or(0, |(_, prio)| prio)),
        "GetStartLocPrioSlot" => int_slot(start_loc_prio(core, args).map_or(0, |(slot, _)| slot)),
        // [[CGameState+0x30]+0x49/+0x4a]（地图装载写方未接入——未写读 0）。
        "GetCreatureDensity" => int_slot(core.misc_ui_flow.world.creature_density.unwrap_or(0)),
        "SetCreatureDensity" => {
            core.misc_ui_flow.world.creature_density = Some(int_arg(args, 0));
            null_slot()
        }
        "GetResourceDensity" => int_slot(core.misc_ui_flow.world.resource_density.unwrap_or(0)),
        "SetResourceDensity" => {
            core.misc_ui_flow.world.resource_density = Some(int_arg(args, 0));
            null_slot()
        }
        // 键 0x80223..0x80225 读 [evt+0x44]、0x80248..0x8024a 读 [evt+0x2c]；失配→0。
        "GetResearched" => {
            let key = core.event_ctx_pair().0;
            let v = match key {
                Some(k) if (0x80223..=0x80225).contains(&k) => {
                    core.event_ctx_field44().unwrap_or(0)
                }
                Some(k) if (0x80248..=0x8024a).contains(&k) => {
                    core.event_ctx_field2c().unwrap_or(0)
                }
                _ => 0,
            };
            int_slot(v)
        }
        // 槽 4 门（`0x6f1e5db0` currentEventReg 非空——产品面＝ctx 键在场）＋键集：
        // 玩家级键读 `+0x38/+0x3c`、单位级键读 `+0x2c/+0x30`；不匹配→0；
        // 载荷对哨兵 `(lo&hi)==-1`／未登记／已销毁（`[agl+0x20]!=0`）→0。
        "GetAttacker" => handle_slot(event_unit_read(core, ATTACK_PLAYER_KEY, ATTACK_UNIT_KEY)),
        "GetRescuer" => handle_slot(event_unit_read(core, RESCUE_PLAYER_KEY, RESCUE_UNIT_KEY)),
        // 无槽 4 门：仅判键集，命中尾跳 `GetTriggerUnit@0x6f1e5e10`＝ctx 槽 0
        // 栈顶（空栈/顶为 0 → 0）；不做二次 `+agl` 活性复核（与族内同）。
        "GetConstructedStructure" => {
            let (key, top) = core.event_ctx_pair();
            let h = match key {
                Some(k) if CONSTRUCT_FINISH_KEYS.contains(&k) => top.unwrap_or(0),
                _ => 0,
            };
            handle_slot(h)
        }
        // null、非英雄（[unit+0x33]∉'A'..'Z'）、幻象（[unit+0x5c]&0x40000000）→1；
        // 真英雄下钻 [CAbilityHero+0xec]。
        "IsSuspendedXP" => {
            let h = handle_arg(args, 0);
            let rec = core.units.get(&h);
            let present = rec.is_some_and(|r| !r.removed);
            let top = rec.map(|r| (r.unit_id as u32 >> 24) as u8);
            let flags = rec.map(|r| r.flags_5c).unwrap_or(0);
            let hero_susp = rec
                .and_then(|r| r.hero.as_ref())
                .map(|hp| hp.suspend_xp)
                .unwrap_or(false);
            bool_slot(world_aux::is_suspended_xp(present, top, flags, hero_susp))
        }
        // 16 槽环；坐标变换/钳位体未转录——落原始实参。
        "PingMinimap" => {
            core.misc_ui_flow
                .minimap
                .ping(real_arg(args, 0), real_arg(args, 1), real_arg(args, 2));
            null_slot()
        }
        // 打包 0xFF000000|R<<16|G<<8|B（实参 x,y,duration,red,green,blue,extraEffects）。
        "PingMinimapEx" => {
            core.misc_ui_flow.minimap.ping_ex(
                real_arg(args, 0),
                real_arg(args, 1),
                real_arg(args, 2),
                int_arg(args, 3),
                int_arg(args, 4),
                int_arg(args, 5),
                bool_arg(args, 6),
            );
            null_slot()
        }
        // 0x6f3aedc0：图标宽须 16 px。
        "SetAltMinimapIcon" => {
            let (_t, id) = match text_arg(core, name, args, 0) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            let width = core
                .misc_ui_flow
                .world
                .alt_icon_width
                .unwrap_or(world_aux::ALT_MINIMAP_ICON_WIDTH);
            core.misc_ui_flow.minimap.set_alt_icon(id, width);
            null_slot()
        }
        // 0x6f030e80(x,y,0x20,0) → 0x6f030d70：查询寻路图荒地位。
        "IsPointBlighted" => bool_slot(blight_at(core, real_arg(args, 0), real_arg(args, 1))),
        // 0x6f1f3f20 → 0x6f02f150 域钳中心 → 0x6f472160（SetBlightLoc 共体）→
        // 0x6f473180。BLIGHT-W2 R160 C-B1 消费＝esi 分段：esi≤1/esi==2 走
        // tile 核定谳矩形（单格 2×2／十字盘五矩形），esi≥3 行窗表 FUN_6f231ea0
        // 生成式沿留＝U-M12 圆域近似（消费注记四）；radius≤0→esi=0→单格支。
        "SetBlight" => {
            if let Some(slot) = player_slot(handle_arg(args, 0)) {
                let (x, y, r, add) = (
                    real_arg(args, 1),
                    real_arg(args, 2),
                    real_arg(args, 3),
                    bool_arg(args, 4),
                );
                let dom = core.terrain_widget.terrain.domain();
                let (cx, cy) = dom.clamp_xy(x, y);
                let bounds = blight_bounds(&dom);
                use crate::world_runtime::player_trig_geom::blight_core as bc;
                use crate::world_runtime::player_trig_geom::geom_region::align_blight_coord;
                let mask32 = bc::blight_slot_mask(slot);
                let esi = bc::tile_core_esi(bc::align_blight_radius(r));
                let ax = align_blight_coord(cx);
                let ay = align_blight_coord(cy);
                let geom = bc::GridGeom {
                    origin: [0.0, 0.0],
                    inv_scale: [1.0 / 128.0, 1.0 / 128.0],
                    wh: (i32::MAX / 4, i32::MAX / 4),
                    log2_w: 0,
                };
                let outcome = bc::blight_tile_core_fill(
                    &geom,
                    (ax / 128.0) as i32,
                    (ay / 128.0) as i32,
                    esi,
                    add,
                    mask32 as u16,
                    None,
                );
                let mut cells = bc::tile_core_outcome_cells(&outcome);
                if outcome.branch == bc::TileBranch::RowWindow {
                    cells = world_aux::blight_disc_cells(
                        cx,
                        cy,
                        bc::align_blight_radius(r),
                        Some(bounds),
                    );
                }
                let (b0, b1, b2, b3) = bounds;
                cells.retain(|&(gx, gy)| gx >= b0 && gy >= b1 && gx <= b2 && gy <= b3);
                cells.sort_unstable();
                cells.dedup();
                core.apply_blight_cells(cells.into_iter(), add, mask32 as u16);
            }
            null_slot()
        }
        // 0x6f472320 → 0x6f0304f0：单格写 bit 0x20（无域钳——链上无 0x6f02f150）。
        // BLIGHT-W2 R160 C-B3 消费＝格量化对齐形（核先 ±64/128 对齐再
        // 0x6f1ce680 换算——E-0328 增补一在案＋R160 定谳；blight_cell_of
        // floor 直接量化语义不动＝fmod 分解测试锚）。
        "SetBlightPoint" => {
            if let Some(slot) = player_slot(handle_arg(args, 0)) {
                let (x, y, add) = (real_arg(args, 1), real_arg(args, 2), bool_arg(args, 3));
                let cell = world_aux::blight_cell_aligned(x, y);
                let mask32 =
                    crate::world_runtime::player_trig_geom::blight_core::blight_slot_mask(slot);
                core.apply_blight_cells(std::iter::once(cell), add, mask32 as u16);
            }
            null_slot()
        }
        // 外壳三步（`0x6f1e0d10`/`0x6f1e0d50`）：force 解析失败→直接返回；
        // player 解析失败→**早退且不清掩码**；filter 经 is-a `bExp` 门（E-0211
        // 增补Z C7／Z6——核 `0x6f211290` 首段「以 'bExp' 校验」）：null／不可达／非
        // bExp 族＝置空（恒真）；无叶复合式臂内精确求值；含叶→逐候选压槽 8 同步调
        // JASS 过滤函数——VM 在场走续体站、无 VM 在场结构化拒、零副作用（E-0211
        // 增补Z U1 闭合；旧注「求值体未取→非空即拒」作废）。
        "ForceEnumAllies" | "ForceEnumEnemies" => {
            match force_enum(core, args, name, name == "ForceEnumAllies") {
                Ok(()) => null_slot(),
                Err(msg) => return Some(Err(unsupported(name, msg))),
            }
        }
        // 清 [player+0x2d4] AI 守卫位表（解析门）。
        "RemoveAllGuardPositions" => {
            if let Some(slot) = player_slot(handle_arg(args, 0)) {
                core.misc_ui_flow.world.remove_all_guard_positions(slot);
            }
            null_slot()
        }
        "RemoveGuardPosition" => {
            let unit = handle_arg(args, 0);
            if unit != 0 && core.units.contains_key(&unit) {
                core.misc_ui_flow.world.remove_guard_position(unit);
            }
            null_slot()
        }
        // Waygate 五名：先取 'Awrp' 能力槽 [abil+0x6c]（1..=255）。
        "WaygateActivate" => {
            let unit = handle_arg(args, 0);
            let on = bool_arg(args, 1);
            if let Some(wg) = core.waygate_slot(unit) {
                core.misc_ui_flow.waygates.set_active(wg, on);
                core.set_waygate_ability_bit(unit, on);
            }
            null_slot()
        }
        "WaygateIsActive" => {
            let on = core
                .waygate_slot(handle_arg(args, 0))
                .is_some_and(|wg| core.misc_ui_flow.waygates.is_active(wg));
            bool_slot(on)
        }
        // floor 存整数格（换算中性模型）。
        "WaygateSetDestination" => {
            let unit = handle_arg(args, 0);
            let (x, y) = (real_arg(args, 1), real_arg(args, 2));
            if let Some(wg) = core.waygate_slot(unit) {
                core.misc_ui_flow
                    .waygates
                    .set_destination(wg, x.floor() as i32, y.floor() as i32);
            }
            null_slot()
        }
        // 读格中心（+0.5f）；无合法槽→0.0f。
        "WaygateGetDestinationX" => {
            let x = core
                .waygate_slot(handle_arg(args, 0))
                .and_then(|wg| core.misc_ui_flow.waygates.destination(wg))
                .map_or(0.0, |(x, _)| x);
            real_slot(x)
        }
        "WaygateGetDestinationY" => {
            let y = core
                .waygate_slot(handle_arg(args, 0))
                .and_then(|wg| core.misc_ui_flow.waygates.destination(wg))
                .map_or(0.0, |(_, y)| y);
            real_slot(y)
        }
        _ => return None,
    };
    Some(Ok(slot))
}

/// `GetAttacker`/`GetRescuer` 共用读体（E-0328 增补二 Q1：入口 `0x6f1e16b0`
/// /`0x6f1e4630` 检槽 4 非空＝产品面 ctx 键在场；匹配臂按键选载荷对，
/// `0x6f248390` 读 `[+0x38/+0x3c]`、`0x6f668640` 读 `[+0x2c/+0x30]`，
/// 再经 `0x6f044150`→`0x6f2651d0(unit,0)` 解析）。
///
/// 返 0 的四种情形（真字节 Q1-A2/A3/A4/A7/A8/A9/A10/A11）：键缺席（槽 4 空）、
/// 键不匹配、载荷对为 `(-1,-1)` 哨兵、对象已销毁或未登记。
fn event_unit_read(core: &TickExecCore, player_key: u32, unit_key: u32) -> i32 {
    let pair = match core.event_ctx_pair().0 {
        Some(k) if k == player_key => core.event_ctx_agent_38(),
        Some(k) if k == unit_key => core.event_ctx_agent_2c(),
        _ => None,
    };
    resolve_event_unit(core, pair)
}

/// 载荷对→存活单位句柄（哨兵/未登记/已销毁＝0）。判空式沿用引擎
/// `(lo & hi) == -1`（[`AgentPtrPair::is_null`]）。
fn resolve_event_unit(core: &TickExecCore, pair: Option<AgentPtrPair>) -> i32 {
    let Some(pair) = pair else { return 0 };
    if pair.is_null() {
        return 0;
    }
    match core.units.get(&pair.lo) {
        Some(rec) if !rec.removed => pair.lo,
        _ => 0,
    }
}

/// `ForceEnumAllies`/`ForceEnumEnemies` 体（E-0328 增补二 Q2：外壳三步＋
/// 统一核 `0x6f211290`）。
///
/// 序（逐句对齐核体）：
/// 1. `force` 无效（句柄不在 force 表）→ **直接返回**，零副作用；
/// 2. `whichPlayer` 无效（非 `PLAYER_HANDLE_BASE+0..15`）→ **早退**：掩码与
///    计数原样、`filter` 零调用（真字节 `Q2-*-null-player`）；
/// 3. `filter` 经 is-a `bExp` 门（E-0211 增补Z C7／Z6）：null／不可达／非 `bExp`
///    族＝置空（恒真）；无叶复合式臂内精确求值（假＝全候选出局→掩码 0／计数 0）；
///    **含叶** → 逐候选压 ctx 槽 8 同步调 JASS 过滤函数——VM 在场经
///    `ForceEnumStation` 续体站（压槽→求值→弹槽→联盟门→置位由站承载），无 VM
///    在场＝结构化拒、零副作用（E-0211 增补Z U1 闭合）；
/// 4. 清 `[force+0x24]` 掩码／`[force+0x40]` 计数、持久化 `filter` 至
///    `[force+0x38]`；
/// 5. 槽 `cand = 0..11` 升序（严格，不含中立 `12..15`）：槽状态 `== 0`
///    （`EMPTY`）跳过且**不调 filter**；否则压 ctx 槽 8＝候选玩家 → 求
///    filter（置空恒真）→ 弹槽 8（恢复原值）；再判
///    `IsPlayerAlly(cand, whichPlayer)`＝`alliance_mask(cand, 0)` 测
///    `1 << (ref_slot & 31)`（**单向**：候选者把参考玩家视盟友）；Allies
///    取真／Enemies 取假，命中则 `mask |= 1 << cand`、计数 +1。
///
/// 返 `Err(常量)`＝结构化拒消息；`Ok(())`＝已执行（含两步早退的零副作用路径）。
fn force_enum(
    core: &mut TickExecCore,
    args: &[Slot],
    name: &str,
    allies: bool,
) -> Result<(), &'static str> {
    let force = handle_arg(args, 0);
    let filter = handle_arg(args, 1);
    let which = handle_arg(args, 2);
    // 外壳 1：force 解析失败（`0x6f1cf750` 返 0）——无副作用直接返回。
    if !core.forces.contains_key(&force) {
        return Ok(());
    }
    // 外壳 2：player 解析失败（`0x6f1d03d0` 返 0）——早退，不清掩码。
    let Some(ref_slot) = player_slot(which) else {
        return Ok(());
    };
    // 外壳 3：filter 的 is-a `bExp` 门＋臂内判定（拒＝零副作用，掩码不动）。
    let pass = match core.filter_in_arm(filter) {
        FilterVerdict::Blocked(e) => return Err(e.what),
        // 含叶、VM 在场：逐候选「压槽 8→求值→弹槽 8→联盟门→置位」由站承载
        // （E-0211 增补Z U1 闭合）；挂起载体＝本站拒因（名／锚）。
        FilterVerdict::PerCandidate => {
            return core
                .enum_start_in_arm(
                    Box::new(ForceEnumStation::new(
                        name,
                        crate::jass::native(name).map_or(0, |e| e.fn_va),
                        force,
                        ForceFinish::Alliance { ref_slot, allies },
                    )),
                    filter,
                    (0..FORCE_ENUM_SLOT_LIMIT).collect(),
                )
                .map(|_| ())
                .map_err(|e| e.what);
        }
        FilterVerdict::Once(pass) => pass,
    };
    // 核体：清掩码/计数，filter(null→无) 持久化。
    let mut mask = 0u32;
    let mut count = 0u32;
    for cand in 0..FORCE_ENUM_SLOT_LIMIT {
        // 槽状态门：`[cand+0x270] == 0`（EMPTY）跳过——不压槽 8、不判联盟。
        if core.map_host.slot_states.get(&cand).copied().unwrap_or(0) == 0 {
            continue;
        }
        // filter 回调先行（在联盟判定之前）：压槽 8 → 求值 → 弹槽 8。
        if !force_filter_pass(core, cand) || !pass {
            continue;
        }
        // 联盟方向：候选者对参考玩家的 ALLIANCE_PASSIVE(type 0) 位。
        let allied = (core.alliance_mask(cand, 0) & (1u32 << (ref_slot & 31))) != 0;
        if allied == allies {
            mask |= 1u32 << cand;
            count += 1;
        }
    }
    if let Some(rec) = core.forces.get_mut(&force) {
        rec.mask = mask;
        rec.filter = None;
    }
    core.player_trig_geom
        .players
        .force_counts
        .insert(force, count);
    Ok(())
}

/// 压 ctx 槽 8（`GetFilterPlayer`）→ 求值 filter → 弹回原值。
///
/// 过滤式的判定在 [`force_enum`] 外壳 3 一次取定（置空恒真／无叶复合式精确求值；
/// 含叶＝VM 在场已于该处转逐候选续体站、不在场结构化拒），故本域求值体恒真；
/// 压/弹仍照核体次序执行，使「filter 先于联盟判定」与槽 8 嵌套恢复（调用后原值
/// 复原）在桥级可观测。
fn force_filter_pass(core: &mut TickExecCore, cand: i32) -> bool {
    let saved = core.player_trig_geom.triggers.event_ctx.slot8_filter_player;
    core.player_trig_geom.triggers.event_ctx.slot8_filter_player = PLAYER_HANDLE_BASE + cand;
    core.player_trig_geom.triggers.event_ctx.slot8_filter_player = saved;
    true
}

/// `RNG_RangeIndex@0x6f675f30` 抽取：空池→0 且不取随机数。
fn pick_from_pool(core: &mut TickExecCore, pool: &[i32]) -> i32 {
    if pool.is_empty() {
        return 0;
    }
    let rand = core.hero_constants.tables.next_rand();
    world_aux::range_index_pick(pool, rand)
}

/// `GetStartLocPrio*`：界检 `i,j < 12` → `map_host.start_locations[i].prio[j]`
/// `(对方槽, 优先级)`；界外/缺项 `None`（调用方返 0）。
fn start_loc_prio(core: &TickExecCore, args: &[Slot]) -> Option<(i32, i32)> {
    let (i, j) = (int_arg(args, 0), int_arg(args, 1));
    let limit = world_aux::START_LOC_PRIO_LIMIT;
    if !(0..limit).contains(&i) || !(0..limit).contains(&j) {
        return None;
    }
    core.map_host
        .start_locations
        .get(&i)
        .and_then(|rec| rec.prio.get(j as usize))
        .copied()
}

/// `IsPointBlighted`：寻路格查询荒地位（高字节 bit 0x20）。
fn blight_at(core: &TickExecCore, x: f32, y: f32) -> bool {
    let dom = core.terrain_widget.terrain.domain();
    let (c, r) = crate::world_runtime::terrain_widget::pathing_cell_of(x, y, dom.min_x, dom.min_y);
    if c < 0 || r < 0 {
        return false;
    }
    let mask = u32::from(PATHING_BIT_BLIGHT) << 24;
    core.terrain_widget
        .pathing
        .get_cell(c as u32, r as u32)
        .is_some_and(|v| v & mask != 0)
}

/// `SetBlight` 圆域的地图 128 格界（寻路格网只覆盖地图——界外格无可观测写）。
/// `pub(crate)`：SetBlightLoc 臂（tick_exec/native/units.rs）U-M12 圆域最小
/// 读法同源消费（JGAP-Q6-W）。
pub(crate) fn blight_bounds(dom: &TerrainDomain) -> (i32, i32, i32, i32) {
    let step = world_aux::BLIGHT_STEP;
    (
        (dom.min_x / step).floor() as i32 - 1,
        (dom.min_y / step).floor() as i32 - 1,
        (dom.max_x / step).ceil() as i32 + 1,
        (dom.max_y / step).ceil() as i32 + 1,
    )
}
