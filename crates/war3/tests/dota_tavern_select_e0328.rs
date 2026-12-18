//! game_client DotA v6.83d「点选酒馆」世界态侧核验（DOTA-TAVERN-W 第三刀，
//! 2026-12-17）。
//!
//! 对应 `docs/DOTA_STATUS.md` §3 行「点选酒馆」的**世界态**部分：出售事件的登记
//! 面、酒馆进入本地选表后到世界态投影的记录链。信息栏、可售英雄与命令卡的 UI
//! 接线面不取（E-0333 域）。先例 `dota_initial_selection_e0328`；台架
//! `tests/dota_lane/mod.rs`（本地槽＝1）。
//!
//! # 证据契约（在库，零新取证）
//!
//! - **E-0328 增补（Q4 落档段）**：普通开局的选人出售经 `EVENT_PLAYER_UNIT_SELL`
//!   处理；「YB2/KV2/L72 体内无 UI native」。脚本原文（原版文件解析数据）：
//!   `UMI(t,ev)` 对 16 个玩家各调一次
//!   `TriggerRegisterPlayerUnitEvent(t,Player(i),ev,Condition(function ULI))`；main 内
//!   三处 `UMI(t,EVENT_PLAYER_UNIT_SELL)`——L93461–93465（动作 `UO1`、条件
//!   `U11`＝`IsUnitType(GetSoldUnit(),UNIT_TYPE_HERO)==true`、句柄存 `EV0`）、
//!   L93476–93479（条件 `UD1`）、L97118–97121（条件 `ENO`）。
//! - **E-0211 增补（注册族 21 名）**：`TriggerRegisterPlayerUnitEvent`＝注册核，事件
//!   键＝`KEY_BASE`(0x80200)＋枚举值；`EVENT_PLAYER_UNIT_SELL`＝
//!   `ConvertPlayerUnitEvent(269)`→键 0x8030D。
//! - **E-0328 §2.1 选择族**：`SelectUnit 0x6f1f3d10` 的可选旗门与加选；
//!   `ClearSelection 0x6f1db310` 清空并通知刷新。
//! - 产品承载：`TriggerEventRegistry`（`TickExecCore::registry`）、
//!   `SelectionState`（`misc_ui_flow().selection`）、`ScriptLane::sync_selection`
//!   （选表修订→`WorldStateSnapshot.selection`／`selected_unit_vitals`，提交点＝
//!   帧首）。
//!
//! # 验收输入/预期
//!
//! 输入：DotA 样本（哈希门）→世界启动→main（完成码 1）。
//!
//! - 脚本对拍：`UMI`／`ULI`／`U11`／`UO1` 四函数体与 main 内三处出售登记块逐行
//!   等于钉值。
//! - 登记面：main 后键 0x8030D 的注册恰 48 条＝3 个触发器×16 个玩家，全部经
//!   `TriggerRegisterPlayerUnitEvent`；开走时门后 8 帧内不变。该注册族在产品里
//!   不绑定源玩家槽（`whichPlayer`）与过滤条件（脚本传的 `ULI`），是登记族通用臂
//!   的沿守面（「源对象挂接未建模」），只记读数。
//! - 记录链：**显式供给可选旗后**（见下），`SelectUnit(酒馆,true)` 把酒馆加进
//!   本地槽选表，下一帧世界态选集与选中单位数值投影同步；`ClearSelection` 后
//!   清空。
//!
//! # 已登记缺口
//!
//! - **缺口 C（已闭合，2026-12-18 创建期可选旗供给）**：供给承载＝
//!   `create_unit_world` 产品缺省置位（`UnitRecord::flags_20` bit1——旧
//!   `class_bits_248 & 2` 站位退役）。E-0278 R529 定谳④勘正：引擎创建链尾站
//!   `FUN_6f88e130` 尾段 `push 1; call FUN_6f6608c0(unit,1)` 走订单记录链为
//!   no-op＝引擎创建链不置可选旗，本供给＝产品显式缺省承载（非引擎等价
//!   声明；真供给机制＝e0278 R529 沿留⑤未取证）。验收位
//!   `dota_tavern_selection_via_select_unit` 去除 `#[ignore]` 翻面。
//!   开局能量圈同链经 main 一清一加入表——选集断言相应以成员资格/先清选
//!   表达（见各测试注记）。
//! - **缺口 D（出售事件无发射面）**：产品没有引擎的单位商店购买路径（命令卡
//!   按钮→售卖→fire），`EVENT_PLAYER_UNIT_SELL` 只有登记面；在 VM 不在场的宿主层
//!   显式分发得 `EvalBlocked`（条件函数须同步调码）。没有可写的验收测试，只在
//!   DOTA_STATUS 与 e0328.md 登记。
//!
//! # 边界
//!
//! 只验世界态：不验信息栏／可售英雄／命令卡、不验鼠标命中到选择的生产接线
//! （`WorldEntryChain::select_entity` 是模型层簿记，不映射引擎选择状态）、不宣称
//! 可购买。`--nocapture` 输出 `SCRIPT`／`REG`／`SELECT` 行。

#![allow(dead_code)]

mod common;

#[path = "../src/bin/game_client/script_bootstrap.rs"]
mod script_bootstrap;

#[path = "dota_lane/mod.rs"]
mod dota_lane;

use std::collections::BTreeSet;

use dota_lane::{
    boot_dota_lane, boot_dota_lane_with, open_tick_gate, push_frame, read_dota_script,
    skip_or_fail, FRAME_MS, TERRAIN_BASE_FILES,
};
use war3::game_session::LoadPolicy;
use war3::jass::slot_kind;
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::TickExecCore;
use war3::script_runtime::trigger_events::KEY_BASE;

/// 酒馆类型 `n008`（E-0323 事实 B 表首行 EI0，Intelligence (Sentinel - 1)）。
const TAVERN_N008: i32 = 0x6e_30_30_38;
/// `EVENT_PLAYER_UNIT_SELL = ConvertPlayerUnitEvent(269)`。
const EVENT_PLAYER_UNIT_SELL: u32 = 269;
/// 台架本地槽＝脚本的 `Player(1)`。
const LOCAL_SLOT: i32 = 1;
/// `UMI` 的玩家数（`exitwhen MLI==16`）。
const UMI_PLAYERS: usize = 16;
/// main 内三处 `UMI(t,EVENT_PLAYER_UNIT_SELL)` 的行号。
const MAIN_SELL_LINES: [usize; 3] = [93462, 93478, 97119];
/// 开门后的走时窗帧数（产品固定步 25ms）。
const WINDOW_FRAMES: usize = 8;

fn slot(kind: u8, value: i32) -> Slot {
    Slot { kind, value }
}

/// 函数体行（去首尾空白）。
fn body<'a>(
    funcs: &'a std::collections::BTreeMap<String, Vec<String>>,
    name: &str,
) -> Vec<&'a str> {
    funcs
        .get(name)
        .unwrap_or_else(|| panic!("脚本应有函数 {name}"))
        .iter()
        .map(String::as_str)
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect()
}

/// 脚本对拍：出售事件登记的四个函数与 main 内三处登记块。
fn check_script(script: &str) {
    let funcs = common::jass_corpus::jass_functions(script);
    let umi = body(&funcs, "UMI");
    assert!(
        umi.contains(
            &"call TriggerRegisterPlayerUnitEvent(t,Player(MLI),UNI,Condition(function ULI))"
        ),
        "UMI 逐玩家登记：{umi:?}"
    );
    assert!(umi.contains(&"exitwhen MLI==16"), "UMI 玩家数 16");
    assert_eq!(body(&funcs, "ULI"), ["return true"], "ULI 恒真过滤");
    assert_eq!(
        body(&funcs, "U11"),
        ["return IsUnitType(GetSoldUnit(),UNIT_TYPE_HERO)==true"],
        "U11 条件：售出单位是英雄"
    );
    assert_eq!(
        body(&funcs, "UO1"),
        [
            "local unit SFI=GetSoldUnit()",
            "local player T4I=GetOwningPlayer(SFI)",
            "call TFI(T4I)",
        ],
        "UO1 动作"
    );
    let lines: Vec<&str> = script.lines().collect();
    // 只取 `main` 函数体内的行（模式函数 YM2／J02 等另有同形的出售登记）。
    let main_head = lines
        .iter()
        .position(|l| l.starts_with("function main takes"))
        .expect("main");
    let main_tail = main_head
        + lines[main_head..]
            .iter()
            .position(|l| *l == "endfunction")
            .expect("main endfunction");
    let mut sell_lines = Vec::new();
    for (i, line) in lines
        .iter()
        .enumerate()
        .take(main_tail + 1)
        .skip(main_head + 1)
    {
        if line.trim() == "call UMI(t,EVENT_PLAYER_UNIT_SELL)" {
            sell_lines.push(i + 1);
        }
    }
    assert_eq!(sell_lines, MAIN_SELL_LINES, "main 内出售登记行号");
    for (n, (head, tail)) in MAIN_SELL_LINES.iter().zip([
        (
            &["set t=CreateTrigger()"][..],
            &[
                "call TriggerAddAction(t,function UO1)",
                "call TriggerAddCondition(t,Condition(function U11))",
                "set EV0=t",
            ][..],
        ),
        (
            &[
                "set t=CreateTrigger()",
                "call TriggerRegisterTimerEvent(t,0.5,true)",
            ][..],
            &["call TriggerAddCondition(t,Condition(function UD1))"][..],
        ),
        (
            &["set t=CreateTrigger()"][..],
            &[
                "call TriggerAddCondition(t,Condition(function ENO))",
                "set t=null",
            ][..],
        ),
    ]) {
        for (k, want) in head.iter().enumerate() {
            let at = n - head.len() + k;
            assert_eq!(lines[at - 1].trim(), *want, "L{at}");
        }
        for (k, want) in tail.iter().enumerate() {
            assert_eq!(lines[n + k].trim(), *want, "L{}", n + k + 1);
        }
    }
    eprintln!(
        "SCRIPT umi_players={} main_sell_lines={sell_lines:?}",
        UMI_PLAYERS
    );
}

/// 登记面读数：键 0x8030D 的（注册条数，触发器集合，各触发器条数，全经
/// `TriggerRegisterPlayerUnitEvent`，带源玩家绑定的条数，带过滤条件的条数）。
fn registration_reading(
    core: &TickExecCore,
) -> (usize, BTreeSet<i32>, Vec<usize>, bool, usize, usize) {
    let key = KEY_BASE + EVENT_PLAYER_UNIT_SELL;
    let regs: Vec<_> = core
        .registry
        .registrations()
        .iter()
        .filter(|r| r.key == Some(key))
        .collect();
    let triggers: BTreeSet<i32> = regs.iter().map(|r| r.trigger).collect();
    let per: Vec<usize> = triggers
        .iter()
        .map(|t| regs.iter().filter(|r| r.trigger == *t).count())
        .collect();
    let all_native = regs
        .iter()
        .all(|r| r.native.name == "TriggerRegisterPlayerUnitEvent");
    let player_bound = regs.iter().filter(|r| r.player.is_some()).count();
    let filter_bound = regs.iter().filter(|r| r.filter.is_some()).count();
    (
        regs.len(),
        triggers,
        per,
        all_native,
        player_bound,
        filter_bound,
    )
}

fn assert_registration(core: &TickExecCore, phase: &str) {
    let (count, triggers, per, all_native, player_bound, filter_bound) = registration_reading(core);
    eprintln!(
        "REG {phase} key={:#x} count={count} triggers={triggers:?} per={per:?} player_bound={player_bound} filter_bound={filter_bound}",
        KEY_BASE + EVENT_PLAYER_UNIT_SELL
    );
    assert_eq!(
        count,
        MAIN_SELL_LINES.len() * UMI_PLAYERS,
        "{phase} 出售登记条数"
    );
    assert_eq!(
        triggers.len(),
        MAIN_SELL_LINES.len(),
        "{phase} 登记触发器数"
    );
    assert!(
        per.iter().all(|n| *n == UMI_PLAYERS),
        "{phase} 每触发器 16 玩家：{per:?}"
    );
    assert!(all_native, "{phase} 全经 TriggerRegisterPlayerUnitEvent");
}

fn tavern_handle(core: &TickExecCore) -> i32 {
    core.units()
        .iter()
        .find(|(_, r)| r.unit_id == TAVERN_N008 && !r.removed)
        .map(|(h, _)| *h)
        .expect("酒馆 n008 活性实例")
}

fn selected(core: &TickExecCore) -> Vec<i32> {
    core.misc_ui_flow().selection.selected_units(LOCAL_SLOT)
}

/// 脚本对拍：`UMI`／`ULI`／`U11`／`UO1` 与 main 内三处出售登记块逐行等于钉值。
#[test]
fn dota_tavern_sell_trigger_blocks_match_script() {
    let script = match read_dota_script() {
        Ok(s) => s,
        Err(missing) => {
            skip_or_fail(missing);
            return;
        }
    };
    check_script(&script);
}

/// 登记面：main 后键 0x8030D 恰 48 条（3 触发器×16 玩家，全经
/// `TriggerRegisterPlayerUnitEvent`），走时窗内不变。源玩家绑定与过滤条件绑定在该
/// 注册族上是产品沿守面（读数行 `player_bound`／`filter_bound`，不断言）；发射面见
/// 模块头缺口 D。
#[test]
fn dota_tavern_sell_event_registered_for_sixteen_players() {
    let dota_lane::Booted {
        mut chain,
        mut host,
        script,
    } = match boot_dota_lane() {
        Ok(b) => b,
        Err(missing) => {
            skip_or_fail(missing);
            return;
        }
    };
    check_script(&script);
    {
        let exec = chain.script_exec_mut().expect("车道在场");
        assert_registration(&exec.core, "at-main");
    }
    open_tick_gate(&mut chain, &mut host);
    for i in 1..=WINDOW_FRAMES {
        push_frame(&mut chain, &mut host, i as i32 * FRAME_MS);
        let exec = chain.script_exec_mut().expect("车道在场");
        assert_registration(&exec.core, &format!("window-{i}"));
    }
}

/// 记录链（创建链可选旗供给）：开局能量圈已由 main 一清一加入本地槽选表
/// （E-0328）；本链先 `ClearSelection`（引擎点选＝换选语义）再
/// `SelectUnit(酒馆,true)`——过可选门（创建漏斗供给旗）入表，下一帧世界态
/// 选集与选中单位数值投影同步；`ClearSelection` 后下一帧清空。
#[test]
fn dota_tavern_selection_records_given_selectable_flag() {
    let dota_lane::Booted {
        mut chain,
        mut host,
        ..
    } = match boot_dota_lane() {
        Ok(b) => b,
        Err(missing) => {
            skip_or_fail(missing);
            return;
        }
    };
    let (tavern, entity) = {
        let exec = chain.script_exec_mut().expect("车道在场");
        let tavern = tavern_handle(&exec.core);
        let entity = exec.core.world_entity_of(tavern).expect("酒馆实体");
        (tavern, entity)
    };
    open_tick_gate(&mut chain, &mut host);
    let local = {
        let exec = chain.script_exec_mut().expect("车道在场");
        exec.core
            .try_call("ClearSelection", &[])
            .expect("ClearSelection 应过桥");
        exec.core
            .try_call(
                "SelectUnit",
                &[slot(slot_kind::HANDLE, tavern), slot(slot_kind::BOOLEAN, 1)],
            )
            .expect("SelectUnit 应过桥");
        let local = selected(&exec.core);
        assert_eq!(local, vec![tavern], "本地槽选表入表");
        local
    };
    eprintln!(
        "SELECT after-native local={local:?} projected={:?}",
        chain.world_state().selection
    );
    push_frame(&mut chain, &mut host, FRAME_MS);
    let ws = chain.world_state();
    eprintln!(
        "SELECT after-frame projected={:?} from_script={} vitals_keys={:?}",
        ws.selection,
        ws.selection_from_script,
        ws.selected_unit_vitals.keys().collect::<Vec<_>>()
    );
    assert_eq!(ws.selection, vec![entity], "世界态选集投影＝酒馆");
    assert!(ws.selection_from_script, "选集投影来自脚本选表");
    // 数值投影只记读数不断言：酒馆单位记录没有生命/法力供给时投影为空（归
    // 选中单位数值域，见 DOTA_STATUS §3「点选酒馆」行）。
    {
        let exec = chain.script_exec_mut().expect("车道在场");
        exec.core
            .try_call("ClearSelection", &[])
            .expect("ClearSelection 应过桥");
        assert!(selected(&exec.core).is_empty(), "本地槽选表已清");
    }
    push_frame(&mut chain, &mut host, 2 * FRAME_MS);
    let ws = chain.world_state();
    assert!(
        ws.selection.is_empty(),
        "清选后世界态选集为空：{:?}",
        ws.selection
    );
    assert!(ws.selected_unit_vitals.is_empty(), "清选后数值投影为空");
}

/// 缺口 C 验收位翻面（2026-12-18 创建链可选旗供给）：不注入旗，
/// `SelectUnit(酒馆,true)` 过可选门把酒馆加进本地槽选集并投影到世界态。
/// 开局能量圈同链经 main 一清一加在册——选集断言以酒馆成员资格表达。
#[test]
fn dota_tavern_selection_via_select_unit() {
    let dota_lane::Booted {
        mut chain,
        mut host,
        ..
    } = match boot_dota_lane() {
        Ok(b) => b,
        Err(missing) => {
            skip_or_fail(missing);
            return;
        }
    };
    let (tavern, entity) = {
        let exec = chain.script_exec_mut().expect("车道在场");
        let tavern = tavern_handle(&exec.core);
        let entity = exec.core.world_entity_of(tavern).expect("酒馆实体");
        exec.core
            .try_call(
                "SelectUnit",
                &[slot(slot_kind::HANDLE, tavern), slot(slot_kind::BOOLEAN, 1)],
            )
            .expect("SelectUnit 应过桥");
        (tavern, entity)
    };
    open_tick_gate(&mut chain, &mut host);
    push_frame(&mut chain, &mut host, FRAME_MS);
    let ws = chain.world_state();
    eprintln!(
        "SELECT raw projected={:?} local={:?}",
        ws.selection,
        chain
            .script_exec_mut()
            .map(|e| e.core.misc_ui_flow().selection.selected_units(LOCAL_SLOT))
    );
    assert!(
        ws.selection.contains(&entity),
        "世界态选集应含酒馆（创建链可选旗供给）：{:?}",
        ws.selection
    );
    assert!(ws.selection_from_script, "选集投影来自脚本选表");
    let exec = chain.script_exec_mut().expect("车道在场");
    assert!(
        exec.core
            .misc_ui_flow()
            .selection
            .selected_units(LOCAL_SLOT)
            .contains(&tavern),
        "本地槽选表应含酒馆"
    );
    assert_eq!(exec.core.world_entity_of(tavern), Some(entity));
}

/// 窗口点选拾取接线（E-0335 Q4 产品接线面＝`WorldEntryChain::
/// pick_script_unit_at`，2026-12-18）：酒馆投影到屏幕中心→光标近选命中
/// 酒馆实体→`select_entity` 写选集（host 语义，`from_script` 翻 false）；
/// 可选门清位→拾取拒；半径外光标→None（空点清选面由 windowed 承载）。
/// 车道＝会话带地形（`TERRAIN_BASE_FILES`——缺口 A 修复面：无地形时负坐标
/// 被钳 0、四座酒馆同叠 `unit_position` 读数，近选场景退化；带地形＝表值
/// 互异，先例 `dota_ncop_circle_positions_...`）。投影阵＝平移缩放阵（酒馆
/// →屏幕中心；z 行恒 0＝与地面采样无关的测试承载；相机真值面＝bin
/// `game_camera::from_state`，本测以单源投影函数直接供阵）。
#[test]
fn dota_window_pick_selects_tavern_at_cursor() {
    let dota_lane::Booted {
        mut chain, host: _, ..
    } = match boot_dota_lane_with(LoadPolicy {
        base_files: TERRAIN_BASE_FILES,
    }) {
        Ok(b) => b,
        Err(missing) => {
            skip_or_fail(missing);
            return;
        }
    };
    let (tavern, entity, pos) = {
        let exec = chain.script_exec_mut().expect("车道在场");
        let tavern = tavern_handle(&exec.core);
        let entity = exec.core.world_entity_of(tavern).expect("酒馆实体");
        let pos = exec.core.unit_position(tavern).expect("酒馆现行位");
        (tavern, entity, pos)
    };
    // 平移缩放投影阵（列主序）：ndc=(world−t)/s，酒馆→屏幕中心；z 行清零
    // ＝clip z 恒 0（近平面），与地面采样值无关。
    let s = 1000.0f32;
    let mut view_proj = [0.0f32; 16];
    view_proj[0] = 1.0 / s;
    view_proj[5] = 1.0 / s;
    view_proj[12] = -pos[0] / s;
    view_proj[13] = -pos[1] / s;
    view_proj[15] = 1.0;
    let viewport = [800.0f32, 600.0f32];
    let center = [400.0f32, 300.0f32];
    let picked = chain.pick_script_unit_at(
        center,
        &view_proj,
        viewport,
        war3::world_entry::PICK_RADIUS_PX,
    );
    assert_eq!(
        picked,
        Some(entity),
        "光标中心近选＝酒馆（可选门经创建链供给）"
    );
    assert!(chain.select_entity(entity), "写选集（host 模型语义）");
    let ws = chain.world_state();
    assert_eq!(ws.selection, vec![entity], "host 选集＝酒馆");
    assert!(!ws.selection_from_script, "host 选集非脚本来源");
    // 可选门拒：SetSelectable(false)（FUN_6f67a8c0 产品面）→拾取 None
    // （同位邻座酒馆在带地形车道坐标互异、均在半径外）。
    {
        let exec = chain.script_exec_mut().expect("车道在场");
        exec.core.set_unit_selectable(tavern, false);
    }
    let picked = chain.pick_script_unit_at(
        center,
        &view_proj,
        viewport,
        war3::world_entry::PICK_RADIUS_PX,
    );
    assert_eq!(picked, None, "可选门清位→拾取拒");
    // 半径外光标（屏幕角）＝None。
    let picked = chain.pick_script_unit_at(
        [5.0, 5.0],
        &view_proj,
        viewport,
        war3::world_entry::PICK_RADIUS_PX,
    );
    assert_eq!(picked, None, "半径外光标＝None");
}
