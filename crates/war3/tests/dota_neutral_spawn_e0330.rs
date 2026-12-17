//! DotA v6.83d 野怪刷新与营地世界态链验收（DOTA-TRIG-W 续棒，2026-12-17）。
//!
//! 对应 `docs/DOTA_STATUS.md` §7 建议验证顺序第 5 步「验证地图玩法」的首件＝
//! §5 行「野怪刷新、追击、脱战、回营、拉野、叠野」（待验证）中的**世界态侧**：
//! 营地查询、刷新时刻、单位生成。先例=`dota_trig_callbacks_e0211`（开局回调
//! 链逐项面——本测在其读数上把 owner-12 布怪面钉到逐类型）。
//!
//! # 证据契约（在库，零新取证）
//!
//! - **E-0330 增补一 Q1.3（GetCreepCamp `0x6f88fad0→0x6f88f940` 选择核）**：
//!   过滤核＝`world_runtime::ai::tactical::select_creep_camp`（ignore 判定＋
//!   `min<=level<=max`＋空中旗＋距离滞回 `0xc8/0x1388`；空表/全滤返 0——
//!   G01/G03）。native 臂＝`script_runtime::ai_natives::tactical::GetCreepCamp`
//!   （营地事实源=`AiWorldState.creep_camps`）。过滤核与臂的合成 core 行为
//!   已由 `battle_ai_e0330` G 组钉住——本测只钉**真实 DotA 会话上的臂接线**
//!   （车道在场＋布怪世界态在档＋真单位句柄往返），不重测核。
//! - **E-0330 委派沿留**：引擎营地数组（`[0x6fbf17e4]` 计数×`[0x6fbf1834]`）
//!   的**填充方未转录**（melee 刷野系统属世界模拟层，AiTacticalWorld 反馈
//!   接口交接面）⇒ 本测的营地事实（level/is_air/distance）＝宿主显式供给
//!   （产品组合根同形），**非引擎语义断言**；等级表来源未取证＝未决。
//! - **E-0231 事实J/K＋E-0211 增补Q**＝开局窗口的回调驱动面（0:00 布怪由
//!   脚本回调创建——`dota_trig_callbacks_e0211` STATE 读数：窗口新增 470
//!   全归玩家 12）。
//!
//! # 脚本侧依据（war3map.j 机械解析）
//!
//! - 玩家 12 绑定站：L7444／L92700 `set DO=Player(12)`。
//! - owner-12 **保留型**创建站（创建后不被 RemoveUnit 包装）：KEEP 59 站
//!   （`SetUnitPosition(CreateUnit(DO,<id>,x,y,0))` 形，L23611–23716 一带的
//!   R5O..RKO 函数群＝每站一只）＋ASSIGN 6 站（`set N0=CreateUnitAtLoc(
//!   Player(12),<id>,BFO,…)` 形）——静态站数≠产品只数（循环展开多对一），
//!   只作**类型存在性**对照；逐类型只数＝产品实跑读数（回归锁）。
//! - 预载面（创建即移除）：R0O 34 站等 67 站 `RemoveUnit(CreateUnit…)` 形——
//!   不入活性集（removed 旗），与本测无关。
//!
//! # 边界（证据不闭合＝登记未决，不写猜测）
//!
//! - **营地结构**（每营地构成/等级/归属聚合）无引擎侧证据：营地数组的填充
//!   方与 DotA 营地等级表均未转录——本测不聚合营地、不钉营地数。
//! - **刷新时刻**（原版每分钟刷无人营地）＝引擎 melee 刷野系统未取证、产品
//!   未建模：本测只钉「开局窗口（0.39s）内布怪单波完成、零二次生成」的
//!   实跑读数；窗口外的刷新行为不在断言面。
//! - 类型语义（36 类型中哪些是野怪/哪些是系统占位）＝脚本注释与对象表
//!   未查证——不猜，按类型名机械对拍。
//!
//! 语料门与台架＝`tests/dota_lane/mod.rs`；读数供给同走时纪律（显式注入）。

#![allow(dead_code)]

mod common;

#[path = "../src/bin/game_client/script_bootstrap.rs"]
mod script_bootstrap;

#[path = "dota_lane/mod.rs"]
mod dota_lane;

use std::collections::BTreeMap;

use dota_lane::{boot_dota_lane, open_tick_gate, push_frame, skip_or_fail, FRAME_MS};
use war3::jass::slot_kind;
use war3::script_runtime::stream_vm;
use war3::script_runtime::stream_vm::NativeBridge;
use war3::world_runtime::ai::tactical::CreepCampFacts;

/// 门关基线帧数／门开窗口（同 `dota_trig_callbacks_e0211`：24 帧＝0.39s）。
const CLOSED_FRAMES: usize = 3;
const GATED_FRAMES: usize = 24;

/// 窗口后 owner-12 活性集逐类型只数（实跑读数；脚本侧锚＝BE 整数 id——
/// KEEP 形 `CreateUnit(DO,<id>,x,y,0)`／n0LC＝ASSIGN 形
/// `CreateUnitAtLoc(Player(12),<id>,BFO,bj_UNIT_FACING)`）。
#[rustfmt::skip]
const EXPECT_NEUTRAL_TYPES: [(&str, u32, i32); 36] = [
    ("n00S", 12, 1848651859),
    ("n026", 26, 1848652342),
    ("n0HW",  6, 1848658007),
    ("n0HX",  3, 1848658008),
    ("n0LC",  8, 1848659011), // ASSIGN 站锚
    ("n0LD", 16, 1848659012),
    ("nbdk", 14, 1851941995),
    ("nbdo",  4, 1851941999),
    ("nbds",  2, 1851942003),
    ("nbwm",  7, 1851946861),
    ("ncen", 12, 1852007790),
    ("ncnk", 12, 1852010091),
    ("ndtr", 24, 1852077170),
    ("ndtw", 12, 1852077175),
    ("nfpc", 11, 1852207203),
    ("nfpu", 11, 1852207221),
    ("nfsh",  4, 1852207976),
    ("nftb", 20, 1852208226),
    ("nggr",  8, 1852270450),
    ("ngh1",  4, 1852270641),
    ("ngns", 27, 1852272243),
    ("ngst", 16, 1852273524),
    ("njg1", 14, 1852466993),
    ("njga",  7, 1852467041),
    ("nkob", 18, 1852534626),
    ("nkol", 12, 1852534636),
    ("nkot",  6, 1852534644),
    ("nogm", 22, 1852794733),
    ("nomg", 11, 1852796263),
    ("nowb", 16, 1852798818),
    ("nowe",  8, 1852798821),
    ("npfl",  8, 1852860012),
    ("nsat", 27, 1853055348),
    ("nsth", 11, 1853060200),
    ("nstl", 27, 1853060204),
    ("nwlg", 24, 1853320295),
];

/// owner-12 活性集逐类型只数（removed 旗行口径；类型＝BE fourCC 名）。
fn neutral_types(exec: &war3::script_runtime::tick_exec::TickExecDomain) -> BTreeMap<String, u32> {
    let mut out: BTreeMap<String, u32> = BTreeMap::new();
    for (_, rec) in exec.core.units().iter() {
        if rec.removed || rec.owner != 12 {
            continue;
        }
        let kind = String::from_utf8_lossy(&rec.unit_id.to_be_bytes()).to_string();
        *out.entry(kind).or_default() += 1;
    }
    out
}

fn owner12_alive(exec: &war3::script_runtime::tick_exec::TickExecDomain) -> u32 {
    exec.core
        .units()
        .values()
        .filter(|r| !r.removed && r.owner == 12)
        .count() as u32
}

/// 0:00 布怪面逐项：36 类型只数与脚本侧保留型创建站一一在档；总只数 470、
/// 全归玩家 12；脚本侧玩家 12 绑定站与布怪函数群在档。
#[test]
fn dota_initial_neutral_spawn_types_match_script() {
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
    // 脚本侧存在性：玩家 12 绑定站（L7444/L92700 同文本两站）。
    let binds = script.matches("set DO=Player(12)").count();
    assert!(binds >= 2, "脚本 DO=Player(12) 绑定站应≥2（得 {binds}）");
    // 36 类型的保留型创建站锚逐项在档。
    for (kind, count, id) in EXPECT_NEUTRAL_TYPES {
        let keep = format!("CreateUnit(DO,{id},x,y,0)");
        let assign = format!("CreateUnitAtLoc(Player(12),{id},BFO,bj_UNIT_FACING)");
        assert!(
            script.contains(&keep) || script.contains(&assign),
            "类型 {kind}（id={id}）应有 owner-12 保留型创建站"
        );
        assert!(count > 0, "{kind} 只数>0");
    }
    let _ = &mut host;
    // 产品实跑：开门＋窗口。
    open_tick_gate(&mut chain, &mut host);
    for ts in (CLOSED_FRAMES as i32 * FRAME_MS..)
        .step_by(FRAME_MS as usize)
        .take(GATED_FRAMES)
    {
        push_frame(&mut chain, &mut host, ts);
    }
    let exec = chain.script_exec_mut().expect("车道在场");
    let types = neutral_types(&exec);
    let total = types.values().sum::<u32>();
    eprintln!(
        "SPAWN types={} total={} per-type={types:?}",
        types.len(),
        total
    );
    // main 期已存在的 owner-12 单位（ASSIGN 站创建面；窗口回调不创建 n00L）。
    assert_eq!(
        types.get("n00L").copied(),
        Some(1),
        "main 期 n00L 单位（ASSIGN 站）"
    );
    assert_eq!(
        types.len(),
        37,
        "owner-12 类型数＝布怪 36＋main 期 1（实跑读数）"
    );
    assert_eq!(
        total, 471,
        "owner-12 活性总数＝布怪 470＋main 期 1（实跑读数）"
    );
    for (kind, count, _) in EXPECT_NEUTRAL_TYPES {
        assert_eq!(
            types.get(kind).copied(),
            Some(count),
            "类型 {kind} 活性只数（实跑读数）"
        );
    }
}

/// 刷新面现状读数：窗口内布怪单波完成、其后零二次生成（实跑读数）。
///
/// 「每分钟刷野」＝引擎 melee 刷野系统未取证、产品未建模（E-0330 委派沿留）
/// ——本测只钉窗口内现状；窗口外的刷新行为不在断言面。
#[test]
fn dota_neutral_spawn_single_wave_in_window() {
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
    open_tick_gate(&mut chain, &mut host);
    let mut per_frame: Vec<u32> = Vec::new();
    for ts in (CLOSED_FRAMES as i32 * FRAME_MS..)
        .step_by(FRAME_MS as usize)
        .take(GATED_FRAMES)
    {
        push_frame(&mut chain, &mut host, ts);
        let exec = chain.script_exec_mut().expect("车道在场");
        per_frame.push(owner12_alive(&exec));
    }
    eprintln!("SPAWN-WAVE per_frame={per_frame:?}");
    // 逐帧整表（实跑读数）：前 8 帧＝main 期基线 1 只；第 9 帧起回调布怪
    // 逐帧递增至第 24 帧 471（布怪 470＋基线 1）。回归锁＝确定性回调序。
    const EXPECT_FRAME: [u32; 24] = [
        1, 1, 1, 1, 1, 1, 1, 1, 35, 63, 91, 119, 147, 176, 203, 233, 264, 296, 325, 354, 380, 413,
        441, 471,
    ];
    assert_eq!(
        per_frame, EXPECT_FRAME,
        "窗口逐帧 owner-12 活性（布怪递增序；实跑读数）"
    );
    // 单波：布怪期间零回落（逐帧差分全非负＝窗口内零移除/零死亡；「每
    // 分钟刷野」的引擎面未取证＝窗口外刷新行为不在断言面，见模块头边界）。
    let diffs: Vec<i64> = per_frame
        .windows(2)
        .map(|w| w[1] as i64 - w[0] as i64)
        .collect();
    assert!(
        diffs.iter().all(|&d| d >= 0),
        "窗口内 owner-12 集零回落（单波/零移除读数）：diffs={diffs:?}"
    );
}

/// 营地查询＝GetCreepCamp native 臂在真实 DotA 会话上的接线（显式供给面）。
///
/// 营地事实（level/is_air/distance/unit）＝`AiWorldState.creep_camps` 宿主
/// 供给（引擎营地数组填充方未转录——E-0330 委派沿留）：本测以布怪世界态的
/// 真单位句柄构造营地事实，钉臂的 G01/G03/命中三面在真实会话上的行为；
/// 过滤核与臂的合成行为已由 `battle_ai_e0330` G 组钉住，不重测。
#[test]
fn dota_get_creep_camp_arm_on_real_session() {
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
    open_tick_gate(&mut chain, &mut host);
    for ts in (CLOSED_FRAMES as i32 * FRAME_MS..)
        .step_by(FRAME_MS as usize)
        .take(GATED_FRAMES)
    {
        push_frame(&mut chain, &mut host, ts);
    }
    // 真单位句柄（布怪样本 nkob 的活性实例）＋独立第二只（距离判优面）。
    let (nkob_a, nkob_b) = {
        let exec = chain.script_exec_mut().expect("车道在场");
        let mut ids = exec
            .core
            .units()
            .iter()
            .filter(|(_, r)| {
                !r.removed && r.owner == 12 && r.unit_id == i32::from_be_bytes(*b"nkob")
            })
            .map(|(h, _)| *h);
        (
            ids.next().expect("nkob 活性实例"),
            ids.next().expect("nkob 第二实例"),
        )
    };
    let int_slot = |v: i32| stream_vm::Slot {
        kind: slot_kind::INTEGER,
        value: v,
    };
    let bool_slot = |v: bool| stream_vm::Slot {
        kind: slot_kind::BOOLEAN,
        value: i32::from(v),
    };
    let exec = chain.script_exec_mut().expect("车道在场");
    // AI 上下文在场（[0x6fbf1854] 读方＝current_slot；空上下文＝G10 ④
    // 引擎崩溃面→产品结构化拒——battle_ai_e0330 G 组同法）。
    exec.core.ai_mut().current_slot = Some(0);
    // G01（空表返 0）。
    exec.core.ai_mut().creep_camps = Vec::new();
    let r = exec
        .core
        .try_call(
            "GetCreepCamp",
            &[int_slot(1), int_slot(5), bool_slot(false)],
        )
        .expect("GetCreepCamp 过桥");
    assert_eq!(r.value, 0, "空营地表返 0（G01，真实会话）");
    // 命中：真句柄、滞回带内 [200,5000]、等级域内——返布怪单位句柄（透传面）。
    exec.core.ai_mut().creep_camps = vec![
        CreepCampFacts {
            level: 1,
            is_air: false,
            ignored: false,
            has_unit: true,
            distance: 500.0,
            unit: nkob_a,
        },
        CreepCampFacts {
            level: 1,
            is_air: false,
            ignored: false,
            has_unit: true,
            distance: 1000.0,
            unit: nkob_b,
        },
    ];
    let r = exec
        .core
        .try_call(
            "GetCreepCamp",
            &[int_slot(1), int_slot(5), bool_slot(false)],
        )
        .expect("GetCreepCamp 过桥");
    assert_eq!(r.value, nkob_a, "命中返最近营地单位句柄（滞回带内）");
    // G03（全滤返 0）：等级域外全滤。
    let r = exec
        .core
        .try_call(
            "GetCreepCamp",
            &[int_slot(6), int_slot(10), bool_slot(false)],
        )
        .expect("GetCreepCamp 过桥");
    assert_eq!(r.value, 0, "等级域全滤返 0（G03，真实会话）");
    // 空中旗过滤面：want_air=false 滤掉空中营地（对照营地）。
    exec.core.ai_mut().creep_camps = vec![CreepCampFacts {
        level: 1,
        is_air: true,
        ignored: false,
        has_unit: true,
        distance: 300.0,
        unit: nkob_a,
    }];
    let r = exec
        .core
        .try_call(
            "GetCreepCamp",
            &[int_slot(1), int_slot(5), bool_slot(false)],
        )
        .expect("GetCreepCamp 过桥");
    assert_eq!(r.value, 0, "空中营地被 want_air=false 过滤");
}
