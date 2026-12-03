//! AI5 队长族 + AI6–AI8 战术深层 native 分派。
//!
//! 真字节验收：`e0330-ai-natives-emu.txt` D20–D23 与
//! `e0330-ai-deep-emu.txt` A/B/C/M/T/P/Z/S/E/W/G/D/R/X/L 全组。

use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::TickExecCore;
use crate::world_runtime::ai::captain::AiCaptain;
use crate::world_runtime::ai::tactical as tac;
use crate::world_runtime::ai::TacticalWorldAdapter;

use super::{
    bool_arg, bool_slot, current_ai_slot, handle_arg, int_arg, int_slot, null_slot, real_arg,
};

pub fn dispatch(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    let slot: Slot = match name {
        // ===== AI5 队长族 =====
        // CreateCaptains (): 建 Attack/Defense 双队长。
        "CreateCaptains" => {
            let s = current_ai_slot(core);
            core.ai.attack_captain = AiCaptain::new(s);
            core.ai.defense_captain = AiCaptain::new(s);
            core.ai.player(s).attack_captain = Some(s);
            core.ai.player(s).defense_captain = Some(s);
            null_slot()
        }
        // InitAssault (): 置 CAPTAIN_FULL（D21）。
        "InitAssault" => {
            core.ai.attack_captain.init_assault();
            null_slot()
        }
        // AddAssault (II)B / AddDefenders (II)B：变形别名招募（e0330.md 事实：
        // 两入口**分别选 Attack/Defense 队长**；InitAssault 置 FULL；招募
        // **缺员才清 FULL 并返 0**）。招募执行交世界层（未接线）：qty<=0 可判
        // 缺员——清本队长 FULL、返 0；qty>0 的招募结果未证，不触碰 FULL
        // （保留 InitAssault 置位）、按已请求返 1——世界层接线后按真招募结果
        // 改判（R79 首版极性写反且两入口同写 Attack 队长，本刀按证据勘正）。
        "AddAssault" | "AddDefenders" => {
            let qty = int_arg(args, 1);
            let defense = matches!(name, "AddDefenders");
            if qty <= 0 {
                let ai = &mut core.ai;
                let captain = if defense {
                    &mut ai.defense_captain
                } else {
                    &mut ai.attack_captain
                };
                captain.set_flag(crate::world_runtime::ai::CAPTAIN_FLAG_FULL, false);
            }
            bool_slot(qty > 0)
        }
        // SetCaptainHome (IRR)V：写 home_move（+0xf8/+0x100）与 home_notify 分离。
        "SetCaptainHome" => {
            let which = int_arg(args, 0);
            let x = real_arg(args, 1);
            let y = real_arg(args, 2);
            core.ai.attack_captain.set_captain_home(which, x, y);
            null_slot()
        }
        // SetStagePoint (RR)V：+0xe8/+0xf0。
        "SetStagePoint" => {
            let x = real_arg(args, 0);
            let y = real_arg(args, 1);
            core.ai.attack_captain.set_stage_point(x, y);
            null_slot()
        }
        // CaptainGoHome (): 阶段内半数退却 / 阶段外 0xd0012（T01–T03）。
        "CaptainGoHome" => {
            let at_stage = core.ai.stage_active;
            let cap = &mut core.ai.attack_captain;
            if !cap.go_home_in_stage(at_stage) {
                if let Some((_order, _code, move_pt, notify_pt)) = cap.go_home_out_of_stage() {
                    // 编队移动/广播交世界层；此仅落字段（home_move 与 home_notify 分列）。
                    let _ = (move_pt, notify_pt);
                }
            }
            null_slot()
        }
        // CaptainAttack (RR)V：撤定时器、置 2、清退却、广播（P01）。
        "CaptainAttack" => {
            let x = real_arg(args, 0);
            let y = real_arg(args, 1);
            core.ai.attack_captain.timer_98 = None;
            core.ai.attack_captain.captain_attack(x, y);
            null_slot()
        }
        // AttackMoveXY (II)V：置 2、清退却、广播、ping（X01）。
        "AttackMoveXY" => {
            let x = real_arg(args, 0);
            let y = real_arg(args, 1);
            core.ai.attack_captain.attack_move_xy(x, y);
            null_slot()
        }
        // CaptainVsPlayer / CaptainVsUnits (Hplayer)V：共用 AttackPlayer（世界层）。
        "CaptainVsPlayer" | "CaptainVsUnits" => {
            let target = handle_arg(args, 0);
            core.ai.attack_captain.suicide_player = Some(target);
            null_slot()
        }
        // CaptainIsHome (): +0x64 阶段外且订单回城。
        "CaptainIsHome" => bool_slot(core.ai.attack_captain.current_order == 0xD0012),
        // CaptainAtGoal (): 同源（tactical 兜住与 flags 同义）。
        "CaptainAtGoal" => bool_slot(core.ai.attack_captain.current_order == 0xD0012),
        // TeleportCaptain (RR)V：世界层编队传送。
        "TeleportCaptain" => null_slot(),
        // ShiftTownSpot (RR)V：城镇点移位（世界层）。
        "ShiftTownSpot" => null_slot(),
        // ResetCaptainLocs (): 复位阶段点/回城点。
        "ResetCaptainLocs" => {
            core.ai.attack_captain.stage_point = (0.0, 0.0);
            core.ai.attack_captain.home_move = (0.0, 0.0);
            core.ai.attack_captain.home_notify = (0.0, 0.0);
            null_slot()
        }
        // ClearCaptainTargets (): 清目标表（-1 复位）。
        "ClearCaptainTargets" => {
            core.ai.attack_captain.target_table = [-1; 12];
            core.ai.attack_captain.dist_table = [0xF423F; 12];
            null_slot()
        }
        // AttackMoveKill (Hunit)V：世界层攻击移动。
        "AttackMoveKill" => null_slot(),
        // ===== AI6：选址/扩张/野营 =====
        // GetNextExpansion：economy 已兜。
        // GetCreepCamp (IIB)Hunit：等级/空中/滞回过滤（G01–G03）。
        "GetCreepCamp" => {
            let min_l = int_arg(args, 0);
            let max_l = int_arg(args, 1);
            let want_air = bool_arg(args, 2);
            let filter = tac::CampFilter {
                min_level: min_l,
                max_level: max_l,
                want_air,
            };
            let camps = core.ai.creep_camps.clone();
            match tac::select_creep_camp(&camps, filter) {
                Some(unit) => super::handle_slot(core.ai.handle_for_unit(unit)),
                None => int_slot(0),
            }
        }
        // ===== AI7：运输链 =====
        // LoadZepWave (II)V：空组返 -1、否则上船单 0xd004b（L01）。
        "LoadZepWave" => {
            let cap = &core.ai.attack_captain;
            let ok = tac::load_zep_wave_guard(cap.group_head.is_some(), cap.group_size > 0);
            if ok {
                null_slot()
            } else {
                int_slot(-1)
            }
        }
        // PurchaseZeppelin (): 构造/绑定 +0x22c + 'lseA' 能力 + 'nzep' + 运输单（Z01/Z02）。
        "PurchaseZeppelin" => {
            let cap = &mut core.ai.attack_captain;
            if cap.zeppelin.is_none() {
                let _args = tac::zeppelin_factory_args(cap.type_68, 0, cap.type_34);
                cap.zeppelin = Some(core.ai.next_zeppelin_handle);
                core.ai.next_zeppelin_handle += 1;
            }
            // 技能/订单下发交世界层（Z02：已存在时跳过创建仍装技能下单）。
            null_slot()
        }
        // ===== AI8：心跳/守卫/合并/敌基地/自杀 =====
        // FillGuardPosts (): 缺员门 + AddProduce(id,0,-1)（B01–B03）。
        "FillGuardPosts" => {
            let s = current_ai_slot(core);
            let rep = core.ai.player(s).replacement_count;
            let posts = core.ai.player(s).guard_posts.clone();
            for unit_id in tac::fill_guard_posts(&posts, rep) {
                // 原版语义：对缺口守卫点下发 `AddProduce(unit_id, 0, -1)`；不改写
                // 链表本身（招募结果由世界层回填 subagent，`0x6f89adf0` 只发单）。
                core.ai.produce_calls.push((s, unit_id, 0, -1));
            }
            null_slot()
        }
        // ReturnGuardPosts (): subagent 有效且 [unit+0x194]==0 → 回单（C01/C02）。
        "ReturnGuardPosts" => {
            let s = current_ai_slot(core);
            let posts = core.ai.player(s).guard_posts.clone();
            let triples: Vec<(i32, i32, i32)> = posts
                .iter()
                .map(|p| (p.unit_id, p.subagent.unwrap_or(0), p.return_marker))
                .collect();
            for (subagent, unit_id) in tac::return_guard_posts(&triples) {
                core.ai.return_orders.push((s, subagent, unit_id));
            }
            null_slot()
        }
        // StartGetEnemyBase (): 清表 + +0x2ec=1 + 槽复位（E01）。
        "StartGetEnemyBase" => {
            let s = current_ai_slot(core);
            let mut world = TacticalWorldAdapter;
            let _ = tac::start_get_enemy_base(core.ai.player(s), &mut world);
            null_slot()
        }
        // SuicidePlayer (Hplayer;B)B：旗位 + 目标（S01/S02）。
        "SuicidePlayer" | "SuicidePlayerUnits" => {
            let target = handle_arg(args, 0);
            let arg3 = i32::from(bool_arg(args, 1));
            let plan = tac::suicide_plan(target, arg3);
            let cap = &mut core.ai.attack_captain;
            cap.suicide_player = Some(plan.target);
            cap.set_flag(plan.set_bit, true);
            cap.set_flag(plan.clear_bit, false);
            cap.target_table = [-1; 12];
            cap.dist_table = [0xF423F; 12];
            bool_slot(true)
        }
        // ===== 其余 AI 专属（世界层委派；门/返回值已证） =====
        // SuicideUnit/SuicideUnitEx (II/III)：count<=0 早退，否则下发 0xd000e 自杀单。
        "SuicideUnit" | "SuicideUnitEx" => {
            let count = int_arg(args, 0);
            if count <= 0 {
                null_slot()
            } else {
                let s = current_ai_slot(core);
                core.ai
                    .produce_calls
                    .push((s, crate::world_runtime::ai::ORDER_SUICIDE, count, 0));
                null_slot()
            }
        }
        // GetExpansionPeon / GetEnemyExpansion / GetEnemyBase / GetMegaTarget /
        // GetExpansionFoe / GetBuilding (H*): 句柄查询——世界层供给表，缺省 0。
        "GetExpansionPeon" | "GetEnemyExpansion" | "GetEnemyBase" | "GetMegaTarget"
        | "GetExpansionFoe" | "GetBuilding" => {
            let s = current_ai_slot(core);
            let h = core.ai.handle_query(s, name).unwrap_or(0);
            super::handle_slot(h)
        }
        // SetExpansion (Hunit;I)B：peon 非空 → 扩张登记（世界层选址）。
        "SetExpansion" => {
            let has_peon = handle_arg(args, 0) != 0;
            bool_slot(has_peon)
        }
        // ConvertUnits (II)B：worker 订单组（world：0xd00ad/0xd021b）——委派。
        "ConvertUnits" => {
            let s = current_ai_slot(core);
            let a = int_arg(args, 0);
            let b = int_arg(args, 1);
            core.ai
                .order_requests
                .push((s, crate::world_runtime::ai::ORDER_MERGE_A, a, b));
            bool_slot(true)
        }
        // Unsummon (Hunit)V：反召唤（世界层移除）。
        "Unsummon" => {
            let u = handle_arg(args, 0);
            if u != 0 {
                if let Some(rec) = core.units.get_mut(&u) {
                    rec.removed = true;
                }
            }
            null_slot()
        }
        // AddGuardPost (IRR)V：追加守卫点（+0x1c8 链表；world 补坐标）。
        "AddGuardPost" => {
            let s = current_ai_slot(core);
            let unit_id = int_arg(args, 0);
            core.ai
                .player(s)
                .guard_posts
                .push(crate::world_runtime::ai::GuardPost {
                    unit_id,
                    subagent: None,
                    assigned: 0,
                    return_marker: 0,
                });
            null_slot()
        }
        // CreepsOnMap (): 中立敌对单位存在性（world 供给）。
        "CreepsOnMap" => bool_slot(core.ai.creeps_on_map),
        // RemoveInjuries / RemoveSiege (): 队内伤兵/攻城单位剔除（world 委派）。
        "RemoveInjuries" | "RemoveSiege" => {
            let s = current_ai_slot(core);
            core.ai.order_requests.push((s, 0, 0, 0));
            null_slot()
        }
        // IgnoredUnits (I)I：忽略单位计数（world 供给）。
        "IgnoredUnits" => {
            let s = current_ai_slot(core);
            int_slot(core.ai.ignored_units.get(&s).copied().unwrap_or(0))
        }
        // ===== 兜底：Stage/半径谓词等无独立 native 名 =====
        _ => return None,
    };
    Some(Ok(slot))
}

/// 供测试/宿主：AI6 选址放行门（`0x6f89e180` 结果 → `0x6f8a06c0` 语义）。
pub fn build_gate(a: bool) -> tac::BuildGate {
    tac::place_building_gate(a)
}
