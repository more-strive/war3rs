//! game_client DotA v6.83d 开局初始选择世界态核验（DOTA-TAVERN-W 第二刀，
//! 2026-12-17）。
//!
//! 对应 `docs/DOTA_STATUS.md` §3 行「初始选择」的**世界态**部分：main 内 10 个用户槽
//! 各自的能量圈 `ncop` 是否在世界态里、本地槽的选择请求是否落到本地槽的选表、
//! 以及本地槽选集的实际内容。先例 `game_client_dota_entry_e0211`／
//! `dota_tick_e0231`／`dota_tavern_world_e0323`；台架=`tests/dota_lane/mod.rs`
//! （本地槽＝1，走时测试同值）。
//!
//! # 证据契约（在库，零新取证）
//!
//! - **E-0328 增补（Q4 落档段）**：config 有 10 个 `MAP_CONTROL_USER` 槽
//!   Player(1..5)／Player(7..11)；main L93211–93293 共 10 组
//!   `CreateUnit(Player(n),'ncop',…)` → `UnitAddAbility(A141／A1WI)` →
//!   `ClearSelectionForPlayer` → `SelectUnitAddForPlayer`；本地 alpha 255、远端 25
//!   （`Z01=25`）。War3Patch.mpq 的 `Scripts\Blizzard.j` 对这两名的调用者做本地
//!   玩家判断；「已有选择请求，首个可操作帧的真实选集待查」。
//! - **E-0328 §2.1 选择族**：`ClearSelection 0x6f1db310` 取本地玩家的
//!   `CSelectionWar3` 清空并通知刷新；`SelectUnit 0x6f1f3d10` 只操作本地玩家的
//!   `CSelectionWar3`，`flag!=0` 支先过 `byte[unit+0x20] & 2`（可选旗）再加选
//!   （上限 12），两支末尾都调 `Realize(0)`＋`0x6f3599f0(0)`。
//! - **E-0253 §3／E-0211 增补Y**：`CreateUnit` 落世界五域事实；**E-0250 增补五
//!   C11／增补六 C22**：对账站的地图域钳制与写回（见 `dota_tavern_world_e0323`
//!   模块头缺口 A）。
//! - 产品承载：`world_runtime::misc_ui_flow::selection::SelectionState`
//!   （同步表／本地表每槽一份，`realize_calls`／`refresh_calls` 计数）；可选旗＝
//!   `TickExecCore::unit_selectable_flag`（`class_bits_248 & 2`，宿主显式注入，
//!   缺省不可选）。
//!
//! # 验收输入/预期
//!
//! 输入：DotA 样本（哈希门）→世界启动→main（完成码 1）→开走时门推 8 帧。
//!
//! - 脚本对拍：main 内 10 组能量圈块的行号、owner、能力、清选／加选调用逐项等于
//!   钉值；坐标变量回溯到占位单位（`n01F`）的创建坐标后等于钉值表。
//! - 世界态：10 个 `ncop` 各归属一个用户槽，落世界事实坐标＝表值；会话带地形时
//!   现行坐标＝表值。
//! - 选择请求：只有本地槽（1）的同步选表被触碰，`Realize` 与刷新各 2 次＝一次
//!   `ClearSelection` 加一次 `SelectUnit`；其余 9 个槽零触碰；走时窗内不变。
//!
//! # 已闭合产品缺口（2026-12-18 创建期可选旗供给·R529 勘正重述）
//!
//! - **缺口 C（选集为空，已闭合）**：`SelectUnit(能量圈,true)` 曾被可选旗门
//!   拒绝（产品无可选旗运行期供给）。E-0278 R529 定谳③闭合单位域读方与
//!   写方（`SetSelectable`/`FUN_6f67a8c0`＝`byte[unit+0x20]` bit1 单位域；
//!   加选门 `test byte ptr [esi+0x20],2` @0x6f1f3d6e；同字节 bit0＝
//!   `IsUnitHidden`〔E-0264/E-0259〕），2026-12-18 用户裁定方向 1 落产品
//!   创建期供给（`create_unit_world` 产品缺省置位；承载域＝
//!   `UnitRecord::flags_20` bit1，旧 `class_bits_248` 站位退役；R529 定谳④
//!   ＝引擎创建链不置可选旗，本供给为产品显式缺省非引擎等价）。验收位
//!   `dota_local_slot_selection_is_own_ncop_circle` 去除 `#[ignore]` 翻面。
//!
//! # 边界
//!
//! 只验世界态：不验信息栏与命令卡的呈现和驱动（E-0333 域）、不验本地／远端的
//! 顶点色（`SetUnitVertexColor`，渲染域）、不宣称可玩。能量圈朝向与负坐标钳制
//! 同 `dota_tavern_world_e0323` 的缺口 A／B，本测不重复登记。
//!
//! `--nocapture` 输出 `SCRIPT`／`CIRCLES`／`FACTS`／`SELECTION`／`WINDOW` 行。

#![allow(dead_code)]

mod common;

#[path = "../src/bin/game_client/script_bootstrap.rs"]
mod script_bootstrap;

#[path = "dota_lane/mod.rs"]
mod dota_lane;

use std::collections::BTreeMap;

use dota_lane::{
    boot_dota_lane, boot_dota_lane_with, open_tick_gate, push_frame, read_dota_script,
    skip_or_fail, DotATickHost, FRAME_MS, TERRAIN_BASE_FILES,
};
use war3::game_session::LoadPolicy;
use war3::script_runtime::tick_exec::TickExecCore;
use war3::world_entities::{EntitySource, ScriptUnitFacts};
use war3::world_entry::WorldEntryChain;

/// 能量圈类型 `ncop`（main 内脚本十进制字面量 1852010352）。
const NCOP: i32 = 1852010352;
/// 坐标来源占位类型 `n01F`（脚本十进制字面量 1848652102）。
const PLACEHOLDER: i32 = 1848652102;
/// 台架本地槽（`WorldEntryChain::new` 第三参）＝脚本的 `Player(1)`。
const LOCAL_SLOT: i32 = 1;
/// 钉值表：（owner，x，y，`UnitAddAbility` 实参，main 内 `CreateUnit` 行号）；行序=
/// 脚本块序。坐标由脚本回溯得出（见 [`derive_from_script`]）。
const CIRCLES: [(i32, f32, f32, i32, usize); 10] = [
    (1, -7424.0, -6976.0, 1093743665, 93209),
    (2, -7424.0, -6848.0, 1093743665, 93218),
    (3, -7424.0, -6720.0, 1093743665, 93227),
    (4, -7424.0, -6592.0, 1093743665, 93236),
    (5, -7424.0, -6464.0, 1093743665, 93245),
    (7, 7040.0, 6272.0, 1093752649, 93254),
    (8, 7040.0, 6144.0, 1093752649, 93263),
    (9, 7040.0, 6016.0, 1093752649, 93272),
    (10, 7040.0, 5888.0, 1093752649, 93281),
    (11, 7040.0, 5760.0, 1093752649, 93290),
];
/// 一次 `ClearSelection` 与一次 `SelectUnit` 各一次 `Realize(0)`＋一次刷新。
const LOCAL_REALIZE_CALLS: u32 = 2;
const LOCAL_REFRESH_CALLS: u32 = 2;
/// 开门后的走时窗帧数（产品固定步 25ms）。
const WINDOW_FRAMES: usize = 8;

fn same_f32(a: f32, b: f32) -> bool {
    a.to_bits() == b.to_bits()
}

/// `set <变量>=CreateUnit(<5 实参>)` 行的（行号，变量，实参原文）。
fn unit_creates(script: &str) -> Vec<(usize, &str, Vec<&str>)> {
    script
        .lines()
        .enumerate()
        .filter_map(|(i, line)| {
            let head = line.split_once("CreateUnit(")?.0;
            let assigned = head.trim().rsplit_once("set ")?.1;
            let assigned = assigned.trim().trim_end_matches('=').trim();
            let args = common::jass_corpus::call_args_on_line(line, "CreateUnit");
            (args.len() == 5).then(|| (i + 1, assigned, args))
        })
        .collect()
}

/// `set <变量>=GetUnitX/Y(<单位>)` 行的（行号，变量，单位）。
fn unit_reads(script: &str) -> Vec<(usize, &str, &str)> {
    script
        .lines()
        .enumerate()
        .filter_map(|(i, line)| {
            let head = line.split_once("GetUnit")?.0;
            let assigned = head.trim().rsplit_once("set ")?.1;
            let assigned = assigned.trim().trim_end_matches('=').trim();
            let native = if line.contains("GetUnitX(") {
                "GetUnitX"
            } else if line.contains("GetUnitY(") {
                "GetUnitY"
            } else {
                return None;
            };
            let args = common::jass_corpus::call_args_on_line(line, native);
            (args.len() == 1).then(|| (i + 1, assigned, args[0]))
        })
        .collect()
}

/// 脚本回溯：main 内 10 个能量圈块的（owner，x，y，能力实参，`CreateUnit` 行号，
/// 清选行号，加选行号）。坐标变量取使用点之前最近一次赋值，再回溯到占位单位
/// （读点之前最近一次创建）的创建坐标。
fn derive_from_script(script: &str) -> Vec<(i32, f32, f32, i32, usize, usize, usize)> {
    // 只取 `main` 函数体内的行（`HD1`／`InitTrig_Circle_of_Power` 另有一组同形
    // 的 10 对，L7968 起，E-0328：不参与开局）。
    let lines: Vec<&str> = script.lines().collect();
    let main_head = lines
        .iter()
        .position(|l| l.starts_with("function main takes"))
        .expect("main");
    let main_tail = main_head
        + lines[main_head..]
            .iter()
            .position(|l| *l == "endfunction")
            .expect("main endfunction");
    let in_main = |n: usize| n >= main_head + 2 && n <= main_tail + 1;
    let creates: Vec<(usize, &str, Vec<&str>)> = unit_creates(script)
        .into_iter()
        .filter(|(n, _, _)| in_main(*n))
        .collect();
    let reads: Vec<(usize, &str, &str)> = unit_reads(script)
        .into_iter()
        .filter(|(n, _, _)| in_main(*n))
        .collect();
    let mut out = Vec::new();
    for (n, var, a) in creates.iter().filter(|(_, _, a)| a[1] == NCOP.to_string()) {
        assert_eq!(a[4], "270", "能量圈朝向实参 L{n}");
        let owner: i32 = a[0]
            .trim_start_matches("Player(")
            .trim_end_matches(')')
            .parse()
            .expect("owner");
        let player = format!("Player({owner})");
        // 块内三行：能力 → 清选 → 加选。
        let ability = common::jass_corpus::call_args_on_line(lines[*n], "UnitAddAbility");
        assert_eq!(ability.len(), 2, "L{} UnitAddAbility", n + 1);
        assert_eq!(ability[0], *var, "L{} 能力宿主=能量圈变量", n + 1);
        let clear = common::jass_corpus::call_args_on_line(lines[n + 1], "ClearSelectionForPlayer");
        assert_eq!(clear, vec![player.as_str()], "L{} 清选", n + 2);
        let select = common::jass_corpus::call_args_on_line(lines[n + 2], "SelectUnitAddForPlayer");
        assert_eq!(select, vec![*var, player.as_str()], "L{} 加选", n + 3);
        let mut xy = [0.0f32; 2];
        for (axis, src) in [a[2], a[3]].into_iter().enumerate() {
            let (read_line, _, unit) = reads
                .iter()
                .filter(|(rn, rv, _)| *rn < *n && *rv == src)
                .last()
                .unwrap_or_else(|| panic!("L{n} 坐标变量 {src} 无此前赋值"));
            let (_, _, ca) = creates
                .iter()
                .filter(|(cn, cv, _)| *cv == *unit && cn + 4 <= *read_line)
                .last()
                .unwrap_or_else(|| panic!("占位单位 {unit} 无创建行"));
            assert_eq!(ca[1], PLACEHOLDER.to_string(), "坐标来源应为占位 n01F");
            xy[axis] = ca[2 + axis].parse().expect("占位坐标");
        }
        out.push((
            owner,
            xy[0],
            xy[1],
            ability[1].parse().expect("能力"),
            *n,
            n + 2,
            n + 3,
        ));
    }
    out
}

fn check_script(script: &str) {
    let derived = derive_from_script(script);
    assert_eq!(derived.len(), 10, "main 内能量圈块数（E-0328：10 组）");
    for (d, (owner, x, y, ability, line)) in derived.iter().zip(CIRCLES) {
        assert_eq!(
            (d.0, d.3, d.4),
            (owner, ability, line),
            "块 {} 的 owner/能力/行号",
            d.4
        );
        assert!(
            same_f32(d.1, x) && same_f32(d.2, y),
            "块 {} 坐标 ({},{})",
            d.4,
            d.1,
            d.2
        );
    }
    eprintln!(
        "SCRIPT circles={} clear_lines={:?} select_lines={:?}",
        derived.len(),
        derived.iter().map(|d| d.5).collect::<Vec<_>>(),
        derived.iter().map(|d| d.6).collect::<Vec<_>>()
    );
}

/// 句柄的落世界五域事实（非脚本工厂实体＝None）。
fn creation_facts(core: &TickExecCore, handle: i32) -> Option<ScriptUnitFacts> {
    let entity = core.world_entity_of(handle)?;
    core.world_store()
        .entities()
        .find(|e| e.entity_id == entity)
        .and_then(|e| match &e.source {
            EntitySource::ScriptUnit { facts } => Some(*facts),
            _ => None,
        })
}

/// 10 个能量圈：各归属一个用户槽、落世界事实坐标＝表值。返回 owner→句柄。
fn assert_circles(core: &TickExecCore, phase: &str) -> BTreeMap<i32, i32> {
    let mut by_owner: BTreeMap<i32, Vec<i32>> = BTreeMap::new();
    for (handle, rec) in core.units().iter() {
        if rec.unit_id == NCOP && !rec.removed {
            by_owner.entry(rec.owner).or_default().push(*handle);
        }
    }
    eprintln!("CIRCLES {phase} {by_owner:?}");
    assert_eq!(by_owner.len(), 10, "{phase} 活性能量圈覆盖 10 个用户槽");
    let mut out = BTreeMap::new();
    for (owner, want_x, want_y, ..) in CIRCLES {
        let handles = &by_owner[&owner];
        assert_eq!(handles.len(), 1, "{phase} owner {owner} 能量圈恰 1");
        let handle = handles[0];
        let facts = creation_facts(core, handle).expect("能量圈应有落世界五域事实");
        let rec = core.units().get(&handle).expect("能量圈记录");
        eprintln!(
            "FACTS {phase} owner={owner} handle={handle} x={} y={} current=({},{})",
            facts.x, facts.y, rec.x, rec.y
        );
        assert_eq!(facts.owner, owner, "{phase} {handle} 事实 owner");
        assert!(
            same_f32(facts.x, want_x) && same_f32(facts.y, want_y),
            "{phase} {handle} 落世界事实坐标 ({},{})≠表值 ({want_x},{want_y})",
            facts.x,
            facts.y
        );
        out.insert(owner, handle);
    }
    out
}

/// 现行坐标逐位等于表值。
fn assert_positions(core: &TickExecCore, phase: &str, by_owner: &BTreeMap<i32, i32>) {
    for (owner, want_x, want_y, ..) in CIRCLES {
        let rec = core.units().get(&by_owner[&owner]).expect("能量圈记录");
        assert!(
            same_f32(rec.x, want_x) && same_f32(rec.y, want_y),
            "{phase} owner {owner} 现行坐标 ({},{})≠表值 ({want_x},{want_y})",
            rec.x,
            rec.y
        );
    }
}

/// 选择域读数：有同步选表的槽、本地槽的 `Realize`／刷新计数、本地表数。
#[derive(Debug, PartialEq, Eq)]
struct SelectionReading {
    slots: Vec<i32>,
    realize: u32,
    refresh: u32,
    local_tables: usize,
}

fn selection_reading(core: &TickExecCore) -> SelectionReading {
    let sel = &core.misc_ui_flow().selection;
    let mut slots: Vec<i32> = sel.synced.keys().copied().collect();
    slots.sort_unstable();
    let local = sel.synced.get(&LOCAL_SLOT);
    SelectionReading {
        slots,
        realize: local.map_or(0, |t| t.realize_calls),
        refresh: local.map_or(0, |t| t.refresh_calls),
        local_tables: sel.local.len(),
    }
}

/// main 后零帧与开走时门后 8 帧（帧时间戳 25…200ms）逐帧调 `check`。
fn run_window(
    chain: &mut WorldEntryChain,
    host: &mut DotATickHost,
    mut check: impl FnMut(&mut WorldEntryChain, &str),
) {
    check(chain, "at-main");
    open_tick_gate(chain, host);
    for i in 1..=WINDOW_FRAMES {
        push_frame(chain, host, i as i32 * FRAME_MS);
        check(chain, &format!("window-{i}"));
    }
}

/// 选择请求链：只有本地槽的同步选表被建表，`Realize` 与刷新各 2 次（一清一加），
/// 本地表零建表，世界态投影来自脚本选表；走时窗内不变。
fn assert_request(chain: &mut WorldEntryChain, phase: &str) {
    let reading = {
        let exec = chain.script_exec_mut().expect("车道在场");
        selection_reading(&exec.core)
    };
    let from_script = chain.world_state().selection_from_script;
    let game_ms = chain.hud_face().game_ms;
    eprintln!("SELECTION {phase} {reading:?} from_script={from_script} game_ms={game_ms}");
    assert_eq!(
        reading,
        SelectionReading {
            slots: vec![LOCAL_SLOT],
            realize: LOCAL_REALIZE_CALLS,
            refresh: LOCAL_REFRESH_CALLS,
            local_tables: 0,
        },
        "{phase} 选择请求只落到本地槽选表（一清一加）"
    );
    assert!(from_script, "{phase} 选集投影来自脚本选表");
}

/// 脚本对拍：main 内 10 组能量圈块的行号／owner／能力／清选／加选与坐标回溯逐项
/// 等于钉值表。
#[test]
fn dota_ncop_selection_block_matches_script() {
    let script = match read_dota_script() {
        Ok(s) => s,
        Err(missing) => {
            skip_or_fail(missing);
            return;
        }
    };
    check_script(&script);
}

/// 菜单 Play 交接同策略（产品路径）：10 个能量圈各归属一个用户槽、落世界事实坐标
/// ＝表值；本地槽的选择请求只落到本地槽选表（一清一加），走时窗内不变。本地槽
/// 选集的实际内容见下方验收位（缺口 C 已闭合翻面）。
#[test]
fn dota_ncop_circles_and_local_selection_request() {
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
    run_window(&mut chain, &mut host, |chain, phase| {
        {
            let exec = chain.script_exec_mut().expect("车道在场");
            assert_circles(&exec.core, phase);
        }
        assert_request(chain, phase);
    });
}

/// 会话带地形：10 个能量圈现行坐标逐位等于表值（坐标来源＝占位单位创建位）。
#[test]
fn dota_ncop_circle_positions_equal_script_table_when_map_domain_supplied() {
    let dota_lane::Booted {
        mut chain,
        mut host,
        script,
    } = match boot_dota_lane_with(LoadPolicy {
        base_files: TERRAIN_BASE_FILES,
    }) {
        Ok(b) => b,
        Err(missing) => {
            skip_or_fail(missing);
            return;
        }
    };
    check_script(&script);
    run_window(&mut chain, &mut host, |chain, phase| {
        let game_ms = chain.hud_face().game_ms;
        let exec = chain.script_exec_mut().expect("车道在场");
        let by_owner = assert_circles(&exec.core, phase);
        assert_positions(&exec.core, phase, &by_owner);
        eprintln!("WINDOW {phase} game_ms={game_ms}");
    });
}

/// 缺口 C 验收位翻面（DOTA-TAVERN-W 登记 2026-12-17；2026-12-18 创建链可选
/// 旗供给落码后去除 ignore）：main 后本地槽选集恰为本地玩家的能量圈（脚本
/// `SelectUnitAddForPlayer` 的对象）并投影到世界态。
#[test]
fn dota_local_slot_selection_is_own_ncop_circle() {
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
    run_window(&mut chain, &mut host, |chain, phase| {
        let (want, selected, entity) = {
            let exec = chain.script_exec_mut().expect("车道在场");
            let by_owner = assert_circles(&exec.core, phase);
            let want = by_owner[&LOCAL_SLOT];
            let selected = exec
                .core
                .misc_ui_flow()
                .selection
                .selected_units(LOCAL_SLOT);
            let entity = exec.core.world_entity_of(want).expect("能量圈实体");
            (want, selected, entity)
        };
        let projected = chain.world_state().selection.clone();
        eprintln!("SELECTION {phase} local={selected:?} projected={projected:?} want={want}");
        assert_eq!(
            selected,
            vec![want],
            "{phase} 本地槽选集应恰为本地玩家能量圈"
        );
        assert_eq!(projected, vec![entity], "{phase} 世界态选集");
    });
}
