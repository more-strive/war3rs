//! game_client DotA v6.83d 酒馆实例世界态核验（DOTA-TAVERN-W，2026-12-17）。
//!
//! 对应 `docs/DOTA_STATUS.md` §3 行「酒馆呈现」的**世界态**部分：世界启动后酒馆
//! 实例的存在性、位置（12 处脚本坐标）与可见性旗。先例
//! `game_client_dota_entry_e0211`／`dota_tick_e0231`；台架=`tests/dota_lane/mod.rs`
//! （两种装载策略，见其模块头）。
//!
//! # 证据契约（在库，零新取证）
//!
//! - **E-0323 增补 OPENING-A 事实 B**（原版依据＝地图脚本＋资源表；自足摘要
//!   `evidence/summaries/e0323-opening-camera-a.txt`）：`main` 内联 12 个 `n0EO`
//!   占位（`CreateUnit(p,1848657231,x,y,270.000)`，L91842…91882，owner
//!   `p=Player(15)`）→ L93347–93406 读占位坐标、原位移除并重建为 12 类酒馆
//!   （坐标＝`GetUnitX/Y(占位)` 经全局变量传参，owner `T4I=Player(15)`，朝向
//!   实参＝整数字面量 `270`），随后 `SetUnitColor(…, ConvertPlayerColor(n))`；
//!   逐单位替换表（类型／坐标／颜色）在档。`ZG1`（L10160）与
//!   `InitTrig_Tavern`（L10225）是另一份同形实现（未发现调用点）。
//! - **E-0328 §4.2 `ExecuteFunc`**（0x6f1e0650）：符号表命中则起独立 `'+tac'`
//!   线程（无参无返回，异常不中断调用者）。后续脚本改变——`X02`
//!   （`ShowUnit(false)`）／`XH2`（`UnitAddAbility`）／`XI2`（`PauseUnit(true)`）
//!   ——经 `PMI("X02",RD)`／`PMI("XH2",CD)`／`PMI("XI2",SD)` 以模式布尔门控
//!   （`PMI` L3966＝`if PSI then ExecuteFunc(PNI)`）；普通开局未输模式命令时
//!   不应预设已执行。RD/CD/SD 初值与投票时序未决。
//! - **E-0211 增补**（Convert* 族）：`ConvertPlayerColor(n)` 返回 n。
//! - **E-0318**：`ShowUnit` 0x6f1f7e70 隐藏旗／`SetUnitColor` 0x6f1f7410 队伍色／
//!   `PauseUnit` 0x6f1f1b20＝`[+0x5c]>>21&1`。产品承载＝`UnitAttrRecord.flags_20`
//!   bit0（`FLAGS_20_HIDDEN`）、`team_color`、`flags_5c` bit21（`PAUSED`）。
//! - **E-0253 §3／E-0211 增补Y**：`CreateUnit` 落世界＝调用形五域事实
//!   （handle/owner/x/y/face＝落世界时点事实，账本=`TickExecCore::world_store`）；
//!   `RemoveUnit`＝记录 removed 旗。
//! - **E-0250 增补五 C11／增补六 C22**：对账站放置链第①步地图域钳制
//!   （`FUN_6f02f150`：下界≤v≤上界−余量 32.0）＋第⑤步钳制后终值写回单位记录；
//!   地图域矩形 `[Agile+0x6c..+0x78]`＝地形点表首／末记录角坐标，**只在会话
//!   地形在场时供给**。
//! - **E-0211 增补K⑥**：NodeCall 语义检查体 `FUN_6f7eb970`——实参型 4（integer）
//!   ∧ 形参型 5（real）→插 NodeCast（`0x17`→`FUN_6f053b90` 截断式 i32→f32）。
//!
//! # 验收输入/预期
//!
//! 输入：DotA 样本（哈希门）→世界启动→main（完成码 1）→开走时门推 8 帧。
//!
//! - 脚本对拍（摘要钉的 main 行号区间）：占位行号与位置集合、重建行号与类型、
//!   着色行号与类型→颜色均等于证据表。
//! - 证据表 12 类酒馆各恰有 1 个活性实例、owner 15、队伍色等于表值；隐藏旗与
//!   暂停旗均未置位；12 个占位 `n0EO` 记录全部已移除；落世界五域事实的 x/y
//!   逐位等于表值（`CreateUnit` 实参链数值正确）；走时窗内保持不变。
//! - 位置：**会话地形在场**（地图域矩形已供给）时，12 个实例坐标逐位等于表值。
//!
//! # 两处已登记产品缺口（`#[ignore]` 测试＝其验收位，产品修复后去掉 ignore）
//!
//! - **缺口 A（位置）**：产品菜单 Play 交接路径（`MENU_PLAY_BASE_FILES` 仅 w3i）
//!   会话不带地形 → 地图域矩形未供给 → cell 下界缺省 0 → 对账站把负坐标钳到 0
//!   并写回记录（12 个酒馆 x 落 0）。台架同策略可复现；换
//!   [`dota_lane::TERRAIN_BASE_FILES`] 即逐位等于表值——偏差全部归因于「该路径
//!   main 前未供给地形」（原版＝地形恒在场）。修复归装载／世界入口域。
//! - **缺口 B（朝向）**：`CreateUnit(…,270)` 整数字面量传 real 形参，引擎按
//!   增补K⑥ 插 NodeCast；产品 call 语境 int→real 未落（E-0211 消费注记沿留项）
//!   → 记录朝向＝整数 270 的裸位型（3.78e-43）而非 270.0f。修复归编译器域。
//!
//! # 边界
//!
//! 只验世界态：不验绘制/呈现/可点击（渲染与小地图归渲染域）、不验酒馆库存与
//! 命令卡（E-0333 域）、不宣称可玩。走时窗只有游戏时间约 0.2 秒，模式布尔
//! 门控支（X02/XH2/XI2）的时序未验。开跑与读数供给同 `dota_tick_e0231`
//! （显式输入非引擎语义断言）。
//!
//! `--nocapture` 输出 `SCRIPT`／`TAVERNS`／`PLACEHOLDERS`／`FACTS`／`WINDOW`／
//! `TERRAIN`／`RECT` 行。

#![allow(dead_code)]

mod common;

#[path = "../src/bin/game_client/script_bootstrap.rs"]
mod script_bootstrap;

#[path = "dota_lane/mod.rs"]
mod dota_lane;

use std::collections::{BTreeMap, BTreeSet};

use dota_lane::{
    boot_dota_lane, boot_dota_lane_with, open_tick_gate, push_frame, read_dota_script,
    skip_or_fail, DotATickHost, FRAME_MS, TERRAIN_BASE_FILES,
};
use war3::game_session::LoadPolicy;
use war3::script_runtime::tick_exec::TickExecCore;
use war3::world_entities::{EntitySource, ScriptUnitFacts};
use war3::world_entry::WorldEntryChain;
use war3::world_runtime::motion_mapdomain::TerrainRectInput;
use war3::world_runtime::unit_attrs::{unit_field_bits, unit_flags_5c};
use war3::world_state::{script_units_face, ScriptUnitsFace, TerrainState};

/// E-0323 事实 B 逐单位替换表：（类型 fourCC，x，y，`SetUnitColor` 实参）；行序=
/// 证据表序。
const TAVERNS: [(&[u8; 4], f32, f32, i32); 12] = [
    (b"n008", -7360.0, 6464.0, 1),
    (b"n0GJ", -7168.0, 6464.0, 1),
    (b"n01D", -6848.0, 6464.0, 9),
    (b"n0LH", -6656.0, 6464.0, 9),
    (b"n01N", -7360.0, 6784.0, 6),
    (b"n007", -7168.0, 6784.0, 6),
    (b"n005", -6848.0, 6784.0, 10),
    (b"n0LI", -6656.0, 6784.0, 10),
    (b"n01B", -7360.0, 7104.0, 0),
    (b"n01P", -7168.0, 7104.0, 0),
    (b"n0GK", -6848.0, 7104.0, 11),
    (b"n0LJ", -6656.0, 7104.0, 11),
];

/// 占位类型 `n0EO`（摘要 PLACEHOLDER 行的脚本十进制字面量 1848657231）。
const PLACEHOLDER_TYPE: i32 = 1848657231;
/// 摘要钉的占位行号（`main` 内，L91842…91882）。
const PLACEHOLDER_LINES: [usize; 12] = [
    91842, 91845, 91849, 91851, 91857, 91865, 91867, 91870, 91872, 91878, 91880, 91882,
];
/// 摘要钉的 main 内重建行区间（`REBUILD L93383…L93394`）与着色行区间
/// （`COLOR L93395…L93406`）。
const REBUILD_LINES: std::ops::RangeInclusive<usize> = 93383..=93394;
const COLOR_LINES: std::ops::RangeInclusive<usize> = 93395..=93406;
/// owner：占位 `p=Player(15)`、重建 `T4I=Player(15)`（事实 B）。
const TAVERN_OWNER: i32 = 15;
/// 朝向：原版语义下 `270`（整数字面量）经 NodeCast＝270.0f（增补K⑥）。
const TAVERN_FACE: f32 = 270.0;
/// 开门后的走时窗帧数（稳定性复核用；产品固定步 25ms）。
const WINDOW_FRAMES: usize = 8;

fn fourcc(text: &[u8; 4]) -> i32 {
    i32::from_be_bytes(*text)
}

fn same_f32(a: f32, b: f32) -> bool {
    a.to_bits() == b.to_bits()
}

fn name(kind: &[u8; 4]) -> String {
    String::from_utf8_lossy(kind).into_owned()
}

/// `set <变量>=CreateUnit(<5 实参>)` 行的（行号，变量，实参原文）；其余行跳过。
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

/// 脚本侧机械对拍（原版文件解析数据；期望由脚本原文推出，与证据表互证）。
fn check_script(script: &str) {
    assert_eq!(
        fourcc(b"n0EO"),
        PLACEHOLDER_TYPE,
        "占位类型 fourCC 与摘要十进制字面量一致"
    );
    let creates = unit_creates(script);
    let tavern_types: BTreeSet<i32> = TAVERNS.iter().map(|(t, _, _, _)| fourcc(t)).collect();

    // ① 占位行：main 内 12 行（行号=摘要钉值），位置集合=证据表，朝向 270。
    let placeholders: Vec<&(usize, &str, Vec<&str>)> = creates
        .iter()
        .filter(|(_, _, a)| a[1] == PLACEHOLDER_TYPE.to_string())
        .collect();
    let placeholder_lines: BTreeSet<usize> = placeholders.iter().map(|(n, _, _)| *n).collect();
    assert_eq!(
        placeholder_lines,
        PLACEHOLDER_LINES.into_iter().collect(),
        "占位 n0EO 创建行号（摘要 PLACEHOLDER 行）"
    );
    let placeholder_positions: BTreeSet<(u32, u32)> = placeholders
        .iter()
        .map(|(_, _, a)| {
            (
                a[2].parse::<f32>().expect("占位 x").to_bits(),
                a[3].parse::<f32>().expect("占位 y").to_bits(),
            )
        })
        .collect();
    let table_positions: BTreeSet<(u32, u32)> = TAVERNS
        .iter()
        .map(|(_, x, y, _)| (x.to_bits(), y.to_bits()))
        .collect();
    assert_eq!(
        placeholder_positions, table_positions,
        "占位位置集合=证据表位置集合（坐标沿用占位原值）"
    );
    assert!(
        placeholders
            .iter()
            .all(|(_, _, a)| same_f32(a[4].parse().expect("占位朝向"), TAVERN_FACE)),
        "占位朝向 270.000"
    );

    // ② 重建行：main 区间内 12 行、类型集合=证据表、朝向实参=270；区间外的同形
    //    实现（ZG1）同变量类型须一致（不计数）。
    let rebuilds: Vec<(usize, &str, i32)> = creates
        .iter()
        .filter_map(|(n, var, a)| {
            let kind = a[1].parse::<i32>().ok()?;
            tavern_types.contains(&kind).then(|| (*n, *var, kind))
        })
        .collect();
    let in_main: Vec<&(usize, &str, i32)> = rebuilds
        .iter()
        .filter(|(n, _, _)| REBUILD_LINES.contains(n))
        .collect();
    assert_eq!(in_main.len(), 12, "main 内重建行数（摘要 REBUILD 行）");
    let mut var_to_kind: BTreeMap<&str, i32> = BTreeMap::new();
    for (n, var, kind) in &rebuilds {
        if let Some(prev) = var_to_kind.insert(var, *kind) {
            assert_eq!(prev, *kind, "重建变量 {var} 在 L{n} 与别处类型不一致");
        }
    }
    let main_types: BTreeSet<i32> = in_main.iter().map(|(_, _, k)| *k).collect();
    assert_eq!(
        main_types, tavern_types,
        "main 内重建类型集合=证据表类型集合"
    );
    let main_faces: Vec<&str> = creates
        .iter()
        .filter(|(n, _, _)| REBUILD_LINES.contains(n))
        .map(|(_, _, a)| a[4])
        .collect();
    assert_eq!(main_faces.len(), 12);
    assert!(
        main_faces
            .iter()
            .all(|f| same_f32(f.parse().expect("重建朝向"), TAVERN_FACE)),
        "main 内重建朝向实参 270"
    );

    // ③ 着色行：main 区间内 12 行 `SetUnitColor(<变量>,ConvertPlayerColor(<n>))`，
    //    变量→颜色经重建行的变量→类型折算后=证据表（类型→颜色）。
    let mut var_to_color: BTreeMap<&str, i32> = BTreeMap::new();
    let mut color_lines_in_main = 0;
    for (i, line) in script.lines().enumerate() {
        let head = line.split("//").next().unwrap_or("");
        if !head.contains("SetUnitColor(") || !head.contains("ConvertPlayerColor(") {
            continue;
        }
        let args = common::jass_corpus::call_args_on_line(head, "SetUnitColor");
        if args.len() != 2 || !var_to_kind.contains_key(args[0]) {
            continue;
        }
        let Ok(color) =
            common::jass_corpus::call_args_on_line(args[1], "ConvertPlayerColor")[0].parse::<i32>()
        else {
            continue;
        };
        if REBUILD_LINES.contains(&(i + 1)) || COLOR_LINES.contains(&(i + 1)) {
            color_lines_in_main += 1;
        }
        if let Some(prev) = var_to_color.insert(args[0], color) {
            assert_eq!(
                prev,
                color,
                "着色变量 {} 在 L{} 与别处颜色不一致",
                args[0],
                i + 1
            );
        }
    }
    assert_eq!(color_lines_in_main, 12, "main 内着色行数（摘要 COLOR 行）");
    let table_colors: BTreeSet<(i32, i32)> =
        TAVERNS.iter().map(|(t, _, _, c)| (fourcc(t), *c)).collect();
    let script_colors: BTreeSet<(i32, i32)> = var_to_kind
        .iter()
        .filter_map(|(var, kind)| var_to_color.get(var).map(|c| (*kind, *c)))
        .collect();
    assert_eq!(
        script_colors, table_colors,
        "重建类型→着色（ConvertPlayerColor 实参）=证据表"
    );
    eprintln!(
        "SCRIPT placeholders={} rebuild_lines_total={} rebuild_in_main={} color_in_main={} vars={}",
        placeholders.len(),
        rebuilds.len(),
        in_main.len(),
        color_lines_in_main,
        var_to_kind.len()
    );
}

/// 一个酒馆类型在运行期世界态的读数。
#[derive(Debug, Clone)]
struct TavernView {
    active: usize,
    removed: usize,
    /// 活性实例的（句柄，x，y，owner，face，hidden，paused，team_color）。
    live: Vec<(i32, f32, f32, i32, f32, bool, bool, Option<i32>)>,
}

impl TavernView {
    fn of(core: &TickExecCore, kind: &[u8; 4]) -> Self {
        let mut view = TavernView {
            active: 0,
            removed: 0,
            live: Vec::new(),
        };
        for (handle, rec) in core.units().iter() {
            if rec.unit_id.to_be_bytes() != *kind {
                continue;
            }
            if rec.removed {
                view.removed += 1;
                continue;
            }
            view.active += 1;
            let [x, y] = core.unit_position(*handle).unwrap_or([rec.x, rec.y]);
            let attrs = core.unit_attrs().record(*handle);
            view.live.push((
                *handle,
                x,
                y,
                rec.owner,
                rec.face,
                attrs.is_some_and(|a| a.flags_20 & unit_field_bits::FLAGS_20_HIDDEN != 0),
                rec.flags_5c & unit_flags_5c::PAUSED != 0,
                attrs.and_then(|a| a.team_color),
            ));
        }
        view
    }
}

/// 占位 `n0EO` 记录读数：（总数，已移除，活性）。
fn placeholder_counts(core: &TickExecCore) -> (usize, usize, usize) {
    let mut total = 0;
    let mut removed = 0;
    for rec in core.units().values() {
        if rec.unit_id == PLACEHOLDER_TYPE {
            total += 1;
            removed += usize::from(rec.removed);
        }
    }
    (total, removed, total - removed)
}

/// 句柄的落世界五域事实（`CreateUnit` 调用形原值；非脚本工厂实体＝None）。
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

/// 存在性／owner／队伍色／可见性旗＋占位移除＋落世界事实坐标（与位置钳制无关的
/// 世界态面，两种装载策略都成立）。
fn assert_presence(core: &TickExecCore, phase: &str) -> BTreeMap<[u8; 4], (i32, f32, f32)> {
    let mut live_positions = BTreeMap::new();
    for (kind, want_x, want_y, want_color) in TAVERNS {
        let view = TavernView::of(core, kind);
        eprintln!("TAVERNS {phase} {} {:?}", name(kind), view.live);
        assert_eq!(view.active, 1, "{phase} {} 活性实例恰 1", name(kind));
        assert_eq!(view.removed, 0, "{phase} {} 无已移除实例", name(kind));
        let (handle, x, y, owner, _face, hidden, paused, color) = view.live[0];
        assert_eq!(owner, TAVERN_OWNER, "{phase} {handle} owner");
        assert_eq!(color, Some(want_color), "{phase} {handle} 队伍色");
        assert!(
            !hidden,
            "{phase} {handle} 隐藏旗未置位（ShowUnit(false) 未执行）"
        );
        assert!(
            !paused,
            "{phase} {handle} 暂停旗未置位（PauseUnit(true) 未执行）"
        );
        let facts = creation_facts(core, handle)
            .unwrap_or_else(|| panic!("{phase} {handle} 应有落世界五域事实"));
        eprintln!(
            "FACTS {phase} {} handle={handle} x={} y={} owner={} face_bits={:#x}",
            name(kind),
            facts.x,
            facts.y,
            facts.owner,
            facts.face.to_bits()
        );
        assert_eq!(facts.handle, handle, "{phase} {handle} 事实句柄");
        assert_eq!(facts.owner, TAVERN_OWNER, "{phase} {handle} 事实 owner");
        assert!(
            same_f32(facts.x, want_x) && same_f32(facts.y, want_y),
            "{phase} {handle} 落世界事实坐标 ({},{})≠表值 ({want_x},{want_y})",
            facts.x,
            facts.y
        );
        live_positions.insert(*kind, (handle, x, y));
    }
    let counts = placeholder_counts(core);
    eprintln!(
        "PLACEHOLDERS {phase} total={} removed={} active={}",
        counts.0, counts.1, counts.2
    );
    assert_eq!(counts, (12, 12, 0), "{phase} 12 个占位 n0EO 全部已移除");
    live_positions
}

/// 12 个活性实例的现行坐标逐位等于证据表，且世界读面（HUD/场景消费的单一源）
/// 与活记录同值。
fn assert_positions(core: &TickExecCore, phase: &str, live: &BTreeMap<[u8; 4], (i32, f32, f32)>) {
    let ScriptUnitsFace { units, .. } = script_units_face(core);
    for (kind, want_x, want_y, _) in TAVERNS {
        let (handle, x, y) = live[kind];
        assert!(
            same_f32(x, want_x) && same_f32(y, want_y),
            "{phase} {handle} {} 位置 ({x},{y})≠表值 ({want_x},{want_y})",
            name(kind)
        );
        let rows: Vec<_> = units.iter().filter(|u| u.obj_id == *kind).collect();
        assert_eq!(
            rows.len(),
            1,
            "{phase} 脚本单位面 {} 活性行恰 1",
            name(kind)
        );
        assert_eq!(rows[0].handle, handle);
        assert!(
            same_f32(rows[0].x, want_x) && same_f32(rows[0].y, want_y),
            "{phase} 脚本单位面读数 ({},{})",
            rows[0].x,
            rows[0].y
        );
    }
}

/// 12 个活性实例的朝向＝270.0f（位型 0x43870000）。
fn assert_facing(core: &TickExecCore, phase: &str) {
    for (kind, ..) in TAVERNS {
        let view = TavernView::of(core, kind);
        assert_eq!(view.active, 1, "{phase} {} 活性实例恰 1", name(kind));
        let (handle, _x, _y, _owner, face, ..) = view.live[0];
        assert!(
            same_f32(face, TAVERN_FACE),
            "{phase} {handle} {} 朝向位型 {:#x}≠{:#x}",
            name(kind),
            face.to_bits(),
            TAVERN_FACE.to_bits()
        );
    }
}

/// 开门后推走时窗，逐帧复核 `check`（main 后零帧处先核一次）。帧时间戳自
/// 25ms 起（首帧 ts=0 的时钟增量为 0，不开回合）。
fn run_window(
    chain: &mut WorldEntryChain,
    host: &mut DotATickHost,
    mut check: impl FnMut(&TickExecCore, &str),
) {
    {
        let exec = chain.script_exec_mut().expect("车道在场");
        check(&exec.core, "at-main");
    }
    open_tick_gate(chain, host);
    for i in 1..=WINDOW_FRAMES {
        let ts = i as i32 * FRAME_MS;
        let drive = push_frame(chain, host, ts);
        {
            let exec = chain.script_exec_mut().expect("车道在场");
            check(&exec.core, &format!("window-{i}"));
        }
        eprintln!(
            "WINDOW {i} ts={ts} gate_open={} game_ticks={} game_ms={}",
            drive.gate_open,
            drive.cause.game_ticks,
            chain.hud_face().game_ms
        );
    }
}

/// 脚本对拍：证据表逐项等于地图脚本原文（占位/重建/着色三段行号与值）。
#[test]
fn dota_tavern_script_table_matches_evidence() {
    let script = match read_dota_script() {
        Ok(s) => s,
        Err(missing) => {
            skip_or_fail(missing);
            return;
        }
    };
    check_script(&script);
}

/// 菜单 Play 交接同策略（产品路径）：12 类酒馆各恰 1 个活性实例、owner 15、队伍
/// 色=表值、隐藏/暂停旗未置位、占位全部移除、落世界事实坐标=表值，走时窗内
/// 保持不变。现行位置与朝向的两个缺口见下方 `#[ignore]` 验收位。
#[test]
fn dota_tavern_instances_visible_in_menu_play_lane() {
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
    eprintln!("TERRAIN menu-play-lane {:?}", chain.world_state().terrain);
    run_window(&mut chain, &mut host, |core, phase| {
        assert_presence(core, phase);
    });
}

/// 会话带地形（地图域矩形＝DotA 地形点表首／末角坐标）：12 个实例坐标逐位等于
/// 证据表，走时窗内不变（钳制域包含全部表值——坐标对放置链第①步不变）。
#[test]
fn dota_tavern_positions_equal_script_table_when_map_domain_supplied() {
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
    let terrain = chain.world_state().terrain;
    eprintln!("TERRAIN terrain-lane {terrain:?}");
    assert_eq!(
        terrain,
        Some(TerrainState {
            w3e_version: 11,
            width: 129,
            height: 129,
            engine_width: 128,
            engine_height: 128,
            tiles: 129 * 129,
            tileset_letter: b'C',
            tileset_flag: 1,
        }),
        "DotA 地形摘要（w3e v11·129×129）"
    );
    // 地图域矩形输入＝w3e 头部宽高＋原点（E-0250 增补五事实Z）；余量 32.0＝
    // 增补四事实U 静态初值。表值全部落在钳制域内 ⇒ 第①步不改坐标。
    let mut map = war3::mapload::MapArchive::open(&dota_lane::dota_path()).expect("开地图档");
    let raw = map.read(b"war3map.w3e").expect("读 war3map.w3e");
    let w3e = war3::mapload::parse_w3e_terrain(&raw).expect("解析 w3e");
    let rect = TerrainRectInput::from_bits(w3e.width, w3e.height, w3e.tail10)
        .rect()
        .expect("地形原点在场");
    eprintln!("RECT terrain-lane {rect:?}");
    for (_, x, y, _) in TAVERNS {
        assert!(
            x >= rect.x_min && y >= rect.y_min && x <= rect.x_max - 32.0 && y <= rect.y_max - 32.0,
            "表值 ({x},{y}) 须在钳制域内：{rect:?}"
        );
    }
    run_window(&mut chain, &mut host, |core, phase| {
        let live = assert_presence(core, phase);
        assert_positions(core, phase, &live);
    });
}

/// 缺口 A 验收位（DOTA-TAVERN-W 登记，2026-12-17）：菜单 Play 交接路径现行坐标＝
/// 证据表。当前红——该路径会话不带地形，地图域矩形未供给，负坐标被钳到 0。
/// 产品在该路径 main 前供给地形后去掉 `ignore`。
#[test]
#[ignore = "缺口 A：菜单 Play 交接路径未供给地形，负坐标经地图域钳制落 0（见模块头）"]
fn dota_tavern_positions_in_menu_play_lane() {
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
    run_window(&mut chain, &mut host, |core, phase| {
        let live = assert_presence(core, phase);
        assert_positions(core, phase, &live);
    });
}

/// 缺口 B 验收位（DOTA-TAVERN-W 登记，2026-12-17）：12 个酒馆朝向＝270.0f。
/// 当前红——call 语境 int→real 隐式转换未落，记录朝向＝整数 270 裸位型。
/// 编译器域落地（E-0211 增补K⑥ NodeCast）后去掉 `ignore`。
#[test]
#[ignore = "缺口 B：call 语境 int→real 未落，朝向=整数 270 裸位型（见模块头）"]
fn dota_tavern_facing_270_degrees() {
    let dota_lane::Booted {
        mut chain,
        mut host,
        ..
    } = match boot_dota_lane_with(LoadPolicy {
        base_files: TERRAIN_BASE_FILES,
    }) {
        Ok(b) => b,
        Err(missing) => {
            skip_or_fail(missing);
            return;
        }
    };
    run_window(&mut chain, &mut host, |core, phase| {
        assert_presence(core, phase);
        assert_facing(core, phase);
    });
}
