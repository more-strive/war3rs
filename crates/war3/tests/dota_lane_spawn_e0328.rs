//! DotA v6.83d「三路出兵与防御塔」世界态链核验（DOTA-LANE-W，2026-12-17）。
//!
//! 对应 `docs/DOTA_STATUS.md` §5「三路出兵、推进、小兵仇恨、防御塔攻击｜待验证」
//! 行与 §7 建议验证顺序第 5 步后段（兵线、防御塔）；先例 `dota_firstattack_e0328`
//! ／`dota_castshop_e0328`；台架 `tests/dota_lane/mod.rs`（本地槽 1）。
//!
//! # 证据契约（在库，零新取证）
//!
//! - **脚本原文（原版文件解析数据，权威输入）**：DotA v6.83d `scripts\war3map.j`
//!   的出兵面——出兵触发器 `ZG`（main 内创建＋挂动作 `SPO`；事件注册在 `IU2`
//!   GameStart 分支：`TriggerRegisterTimerEventPeriodic(ZG,30.00)` ＋注册后立即
//!   `TriggerExecute(ZG)`＝首波即时生成，之后每 30 秒一波）；倒计时链 `VU2`
//!   （`OL`=`BL+1` 秒单发＋0.25 秒轮询条件 `IU2`，`TimerGetRemaining(OL)==0`
//!   即 GameStart）；波次构成 `NI`=3/`SI`=1、攻城兵=exec count 模 7；兵型
//!   fourCC 整型字面量与十二矩形字面（中心=生成点）逐行钉值。两 init 副本
//!   （`HB1`/`HC1` 链与 `main` 内联）行文相同，按行号分别钉。
//! - **路线模型（脚本钉值）**：五个锚点单位（`OZ`/`CZ`/`ZZ`/`BZ`/`DZ`，字面
//!   坐标）→`O2[1..5]` 点数组；区域进入触发器（六组，每组三矩形＋恒真条件
//!   `ULI`）与锚点 300 近距触发器（条件 `NUO`：近卫向 `U0`、天灾向 `II` 下发
//!   `"attack"` 点指令）；受击目标获取面 `O12`（900 范围枚举＋`OI2` 过滤）。
//! - **注册域语义**：TimerEvent 订阅键 0x80204（E-0211 M②/增补P）；main 后
//!   TimerEvent 在册 35 行＝TRIG 窗钉值（`dota_trig_callbacks_e0211` 九族分组
//!   交叉核对）——`ZG` 的 30 秒周期注册在 GameStart 才发生，故 main 后在册数
//!   不含它（负向现状面）。
//! - **执行通道**：`script_run_named`（宿主推进面，arming 函数同形）显式运行
//!   `SPO` 一次＝显式输入非引擎语义断言；`GetTriggerExecCount` 在无触发器语境
//!   返 0（E-0327 空句柄返 0 同语义）→ 攻城兵按 0%7==0 计入。**现状钉**：`SPO`
//!   首个前奏调用 `SXO(false)`（L23231）→`IC1`（L4484：`GetUnitTypeId(u)<1 or
//!   IsUnitType(u,UNIT_TYPE_DEAD)`）撞在档缺口 `IsUnitType` DEAD 臂（vt+0x13c
//!   虚调臂未集成，E-0318/e0269f 域沿留；沿首攻窗死亡处理器同款拒点）→结构化
//!   失败→事务回滚零兵；30 兵世界态为 `#[ignore]` 验收位。
//! - **世界态读数**：`ScriptUnitsFace`（E-0253 U-D3 接线）——obj_id/owner/x/y/
//!   face 单一数据源活记录，句柄升序=创建序。
//!
//! # 验收输入/预期
//!
//! - 脚本对拍：`pins::check_script` 二十四块逐行钉值。
//! - 首波世界态（显式运行 `SPO` 一次，地形在场策略＝负坐标不被钳 0）：恰 30 个
//!   新单位（六路×(3 近战+1 远程)＋六路攻城 1）；owner=`CO[0]`=槽 6（天灾）与
//!   `BO[0]`=槽 0（近卫，main 内 `Player(0)`/`Player(6)`）；位置=矩形中心精确
//!   相等；创建序=脚本 create 语句序——**现为验收位**（现状钉：`IsUnitType`
//!   DEAD 臂缺口使 `SPO` 在创建前结构化拒，见下）。
//! - 建筑世界态（main 后，无走时）：近卫/天灾防御塔、兵营、锚点单位在册；出兵
//!   兵型零在册（生成时刻未到＝GameStart 前无兵的现状面）。
//!
//! # 显式输入与已登记缺口
//!
//! - **生成时刻运行期面未验**：首波时刻=GameStart（`OL` 到期）与 30 秒周期是
//!   脚本钉值；运行期推帧验证被计时器重臂缺陷阻塞（E-0211/TRIG 窗现状钉①：
//!   周期重臂未承载注册值，0.39 秒窗 6,501 次到期）——推帧到 GameStart 会触发
//!   eps 重臂风暴，归定时器域窗；`BL` 普通开局分支值（90/120/150/180 哪支在
//!   普通开局生效）未决。
//! - **`IsUnitType` DEAD 臂缺口（现状钉，2026-12-17）**：`SPO` 显式运行在
//!   `SXO`→`IC1`（`GetUnitTypeId<1 or IsUnitType DEAD`，脚本 L4484/L23231）处
//!   `NativeUnsupported` 拒→回滚零兵（测试 `dota_lane_spawner_explicit_run_
//!   rejects_at_isunittype` 钉拒因）；30 兵世界态断言=验收位 `#[ignore]`，
//!   E-0318/e0269f 域窗集成虚调臂后去 ignore。
//! - **小兵推进/仇恨不取**：区域进入与近距触发的源侧通路在产品=Unsupported
//!   切片（E-0211 world_events trigger_sources）；订单面不下发（Y-③ 沿
//!   E-0210）；AI 驱动的推进/仇恨归 E-0330 G 系沿留（AI 线窗）。
//! - **塔攻击性行为**：脚本侧目标获取面已钉（`O12`/`OI2`）；引擎侧自动获取
//!   目标与攻击链接线未取证（E-0257 攻击链=显式驱动形；AI 目标域未证）——
//!   登记沿留不落码。
//! - **生命周期与死亡计分**：塔亡计分（`AJ2`）与兵营旗处理器（`T0O`/`T4O`）
//!   为脚本钉值；运行期死亡链触发归死亡/攻击域窗。
//! - **兵型分支语义**：`HI..LI` 旗 true/false 两支的兵型 id 逐行钉值；哪支是
//!   「升级」哪支是「基础」不命名（能力域语义未取证）。
//!
//! # 边界
//!
//! 只验世界态与脚本钉值：不验推进走位、不验塔/兵攻击执行、不验死亡链、不碰
//! 野怪刷新面（TRIG 窗）。`--nocapture` 输出 `SPAWN`、`STRUCT`、`REG` 行。

#![allow(dead_code)]

mod common;

#[path = "../src/bin/game_client/script_bootstrap.rs"]
mod script_bootstrap;

#[path = "dota_lane/mod.rs"]
mod dota_lane;

#[path = "dota_lane_spawn/mod.rs"]
mod lane_spawn;

use war3::game_session::LoadPolicy;
use war3::script_runtime::boot::RunOutcome;
use war3::world_state::ScriptUnitFace;

use dota_lane::{
    boot_dota_lane, boot_dota_lane_with, read_dota_script, skip_or_fail, TERRAIN_BASE_FILES,
};
use lane_spawn::pins::check_script;

/// 出兵兵型 fourCC 整型字面量（脚本 `CreateNUnitsAtLoc` 第二参）。
const UPG_MELEE: u32 = 1969711215; // 'ugho'
const BASE_MELEE: u32 = 1966092337; // 'u001'
const UPG_RANGED: u32 = 1970169187; // 'unec'
const BASE_RANGED: u32 = 1966092338; // 'u002'
const UPG_SIEGE: u32 = 1970107511; // 'umtw'
const BASE_SIEGE: u32 = 1966092370; // 'u00R'

/// 首波期望行（创建序）：owner 槽＋兵型＋位置（矩形中心，见 pins ⑤⑥）。
/// `CO[0]`=Player(6)（天灾，正坐标侧）；`BO[0]`=Player(0)（近卫，负坐标侧）。
fn expected_first_wave() -> Vec<(i32, [u8; 4], f32, f32)> {
    use lane_spawn::fourcc;
    let mut rows: Vec<(i32, [u8; 4], f32, f32)> = Vec::new();
    let push = |rows: &mut Vec<(i32, [u8; 4], f32, f32)>,
                owner: i32,
                id: u32,
                x: f32,
                y: f32,
                n: usize| {
        for _ in 0..n {
            rows.push((owner, fourcc(id), x, y));
        }
    };
    // 天灾（CO[0]=6）：近战 RI/TI/PI（N3/M3/L3 中心）＋远程 I1/QI/UI（I4/U3/Q3）
    // ＋攻城 I1/QI/UI。
    push(&mut rows, 6, UPG_MELEE, 2528.0, 5504.0, 3); // RI=N3
    push(&mut rows, 6, UPG_MELEE, 3744.0, 3728.0, 3); // TI=M3
    push(&mut rows, 6, UPG_MELEE, 6288.0, 3264.0, 3); // PI=L3
    push(&mut rows, 6, UPG_RANGED, 2896.0, 5520.0, 1); // I1=I4
    push(&mut rows, 6, UPG_RANGED, 4240.0, 3904.0, 1); // QI=U3
    push(&mut rows, 6, UPG_RANGED, 6176.0, 3600.0, 1); // UI=Q3
    push(&mut rows, 6, UPG_SIEGE, 2896.0, 5520.0, 1); // 攻城 I1
    push(&mut rows, 6, UPG_SIEGE, 4240.0, 3904.0, 1); // 攻城 QI
    push(&mut rows, 6, UPG_SIEGE, 6176.0, 3600.0, 1); // 攻城 UI
                                                      // 近卫（BO[0]=0）：近战 B1/O1/A1（B4/C4/A4 中心）＋远程 E1/C1/D1（R3/P3/T3）
                                                      // ＋攻城 E1/C1/D1。
    push(&mut rows, 0, 1702061422, -6160.0, -4064.0, 3); // 'esen' B1=B4
    push(&mut rows, 0, 1702061422, -4752.0, -5344.0, 3); // O1=C4
    push(&mut rows, 0, 1702061422, -3536.0, -6784.0, 3); // A1=A4
    push(&mut rows, 0, 1701081721, -6192.0, -4304.0, 1); // 'edry' E1=R3
    push(&mut rows, 0, 1701081721, -4832.0, -5648.0, 1); // C1=P3
    push(&mut rows, 0, 1701081721, -4096.0, -6720.0, 1); // D1=T3
    push(&mut rows, 0, 1700946284, -6192.0, -4304.0, 1); // 'ebal' 攻城 E1
    push(&mut rows, 0, 1700946284, -4832.0, -5648.0, 1); // 攻城 C1
    push(&mut rows, 0, 1700946284, -4096.0, -6720.0, 1); // 攻城 D1
    rows
}

/// 脚本对拍：出兵/路线/防御塔/倒计时链二十四块逐行钉值。
#[test]
fn dota_lane_spawn_script_blocks_match_script() {
    let script = match read_dota_script() {
        Ok(s) => s,
        Err(missing) => {
            skip_or_fail(missing);
            return;
        }
    };
    check_script(&script);
}

/// 现状钉：显式运行 `SPO` 在 `SXO`→`IC1`（`GetUnitTypeId<1 or
/// IsUnitType(u,UNIT_TYPE_DEAD)`，脚本 L4484；调用站=SPO L23231）撞在档缺口
/// `IsUnitType` DEAD 臂虚调未集成（E-0318/e0269f 域，沿首攻窗死亡处理器同款
/// 拒点）→结构化失败→事务回滚零兵。修复后改跑验收位。
#[test]
fn dota_lane_spawner_explicit_run_rejects_at_isunittype() {
    let mut lane = match boot_dota_lane_with(LoadPolicy {
        base_files: TERRAIN_BASE_FILES,
    }) {
        Ok(l) => l,
        Err(missing) => {
            skip_or_fail(missing);
            return;
        }
    };
    let pre = lane.chain.world_state().script_units;
    let outcome = lane.chain.script_run_named("SPO", false);
    match &outcome {
        Some(RunOutcome::Ran { result, .. }) => match result {
            Err(war3::script_runtime::stream_vm::VmError::NativeUnsupported {
                name, what, ..
            }) => {
                assert_eq!(name, "IsUnitType", "拒因 native 名");
                assert!(
                    what.starts_with("IsUnitType 该 unittype 臂"),
                    "拒因面（e0269f 在档缺口）：{what}"
                );
                eprintln!("SPAWN reject {name}: {what}");
            }
            other => panic!("SPO 应在 SXO→IC1 处结构化拒（现状钉），得 {other:?}"),
        },
        other => panic!("SPO 应按名运行，得 {other:?}"),
    }
    // 回滚面：零新单位、出兵兵型零在册。
    let post = lane.chain.world_state().script_units;
    assert_eq!(
        post.units.len(),
        pre.units.len(),
        "结构化拒→事务回滚零新单位"
    );
}

/// 首波世界态验收位（显式运行 `SPO` 一次）：恰 30 个新单位，创建序/owner/兵型/
/// 位置逐行对拍；face=`bj_UNIT_FACING` 统一值。当前红源=`IsUnitType` DEAD 臂
/// 缺口（现状钉测试）；域窗集成后去掉 `ignore`。
#[test]
#[ignore = "IsUnitType DEAD 臂未集成（E-0318/e0269f 域沿留）——SPO 在 SXO→IC1 结构化拒回滚，见现状钉测试"]
fn dota_lane_spawner_wave_explicit_run_world_state() {
    let mut lane = match boot_dota_lane_with(LoadPolicy {
        base_files: TERRAIN_BASE_FILES,
    }) {
        Ok(l) => l,
        Err(missing) => {
            skip_or_fail(missing);
            return;
        }
    };
    let pre = lane.chain.world_state().script_units;
    let pre_max = pre.units.iter().map(|u| u.handle).max().unwrap_or(0);

    // main 后无兵（生成时刻=GameStart 未到）。
    let creep_ids: Vec<[u8; 4]> = [
        UPG_MELEE,
        BASE_MELEE,
        UPG_RANGED,
        BASE_RANGED,
        UPG_SIEGE,
        BASE_SIEGE,
    ]
    .iter()
    .map(|id| lane_spawn::fourcc(*id))
    .collect();
    for id in &creep_ids {
        assert!(
            !pre.units.iter().any(|u| &u.obj_id == id),
            "main 后不应有出兵兵型 {id:?} 在册（GameStart 未到）"
        );
    }

    // 显式运行出兵动作一次（宿主推进面；显式输入非引擎语义断言）。
    let outcome = lane.chain.script_run_named("SPO", false);
    match &outcome {
        Some(RunOutcome::Ran { result, .. }) => match result {
            Ok(exit) => assert_eq!(
                exit.code, 1,
                "SPO 完成码==1（EXIT_COMPLETED）；return={:?} dispatched={}",
                exit.return_value, exit.dispatched
            ),
            Err(e) => panic!("SPO 结构化失败（应已由 IsUnitType 域窗修复）：{e:?}"),
        },
        Some(RunOutcome::FuncNotFound { name }) => {
            panic!("SPO 应在编译登记表，得 func-not-found {name}")
        }
        None => panic!("车道未安装"),
    }

    let post = lane.chain.world_state().script_units;
    let wave: Vec<&ScriptUnitFace> = post.units.iter().filter(|u| u.handle > pre_max).collect();
    eprintln!(
        "SPAWN delta={} ledger {}->{}",
        wave.len(),
        pre.ledger,
        post.ledger
    );
    let expected = expected_first_wave();
    assert_eq!(
        wave.len(),
        expected.len(),
        "首波新单位数（六路×(3 近战+1 远程)＋六路攻城）"
    );
    for (i, (u, want)) in wave.iter().zip(&expected).enumerate() {
        assert_eq!(
            u.owner, want.0,
            "第 {i} 行 owner（CO[0]=6 天灾/BO[0]=0 近卫）"
        );
        assert_eq!(u.obj_id, want.1, "第 {i} 行兵型 fourCC");
        assert_eq!(
            u.x.to_bits(),
            want.2.to_bits(),
            "第 {i} 行 x=矩形中心（脚本字面算术中点）"
        );
        assert_eq!(
            u.y.to_bits(),
            want.3.to_bits(),
            "第 {i} 行 y=矩形中心（脚本字面算术中点）"
        );
        assert_eq!(u.face, 270.0, "第 {i} 行 face=bj_UNIT_FACING");
    }
    for u in &wave {
        eprintln!(
            "SPAWN h={} o={} id={:?} x={} y={} f={}",
            u.handle, u.owner, u.obj_id, u.x, u.y, u.face
        );
    }
}

/// 建筑世界态（main 后）：防御塔/兵营/锚点单位在册多重集＋注册面（TimerEvent
/// 35=TRIG 钉值交叉核对，`ZG` 不在册）。
#[test]
fn dota_lane_structures_world_state_at_main() {
    let mut lane = match boot_dota_lane() {
        Ok(l) => l,
        Err(missing) => {
            skip_or_fail(missing);
            return;
        }
    };
    let face = lane.chain.world_state().script_units;
    let mut counts: std::collections::BTreeMap<(i32, [u8; 4]), usize> = Default::default();
    for u in &face.units {
        *counts.entry((u.owner, u.obj_id)).or_default() += 1;
    }
    let show = |keys: &[([u8; 4], &str)]| {
        for (id, name) in keys {
            let a = counts.get(&(0, *id)).copied().unwrap_or(0);
            let b = counts.get(&(6, *id)).copied().unwrap_or(0);
            eprintln!("STRUCT {name} ({id:?}) p0={a} p6={b}");
        }
    };
    show(&[
        (*b"e00R", "SENT_TOWER_A"),
        (*b"e011", "SENT_TOWER_B"),
        (*b"e00S", "SENT_TOWER_C"),
        (*b"e019", "SENT_TOWER_D"),
        (*b"eaom", "SENT_RAX_MELEE"),
        (*b"eaoe", "SENT_RAX_RANGED"),
        (*b"nfoh", "SENT_ANCIENT"),
        (*b"u00M", "SCG_TOWER_A"),
        (*b"u00D", "SCG_TOWER_B"),
        (*b"u00N", "SCG_TOWER_C"),
        (*b"u00T", "SCG_TOWER_D"),
        (*b"utod", "SCG_RAX_MELEE"),
        (*b"usep", "SCG_RAX_RANGED"),
        (*b"ndfl", "SCG_ANCIENT"),
        (*b"e001", "ANCHOR_NE"),
        (*b"e008", "ANCHOR_SW"),
        (*b"e00A", "ANCHOR_SE"),
        (*b"e00B", "ANCHOR_MID"),
        (*b"e00D", "ANCHOR_NW"),
    ]);
    eprintln!(
        "STRUCT total_active={} ledger={}",
        face.units.len(),
        face.ledger
    );

    // 塔与兵营在册（多副本行文在库；实际份数=main 执行路径实况，钉实测值）。
    let tower_ids: [[u8; 4]; 8] = [
        *b"e00R", *b"e011", *b"e00S", *b"e019", *b"u00M", *b"u00D", *b"u00N", *b"u00T",
    ];
    let mut towers = 0usize;
    for (&(owner, id), &n) in &counts {
        if (owner == 0 || owner == 6) && tower_ids.iter().any(|t| t == &id) {
            towers += n;
        }
    }
    eprintln!("STRUCT towers_total={towers}");
    assert!(towers >= 22, "两族防御塔合计应≥22（11+11），实测 {towers}");

    // 锚点单位五类各≥1（owner=脚本局部 `p` 槽，非两族首槽——打印实测）。
    for id in [*b"e001", *b"e008", *b"e00A", *b"e00B", *b"e00D"] {
        let owners: Vec<i32> = counts.keys().filter(|k| k.1 == id).map(|k| k.0).collect();
        let n: usize = counts
            .iter()
            .filter(|(k, _)| k.1 == id)
            .map(|(_, c)| *c)
            .sum();
        eprintln!("STRUCT anchor {id:?} n={n} owners={owners:?}");
        assert!(n >= 1, "路线锚点 {id:?} 应在册，实测 {n}");
    }

    // 出兵兵型零在册（同 wave 测试的现状面）。
    for id in [
        lane_spawn::fourcc(UPG_MELEE),
        lane_spawn::fourcc(BASE_MELEE),
        lane_spawn::fourcc(UPG_RANGED),
        lane_spawn::fourcc(BASE_RANGED),
        lane_spawn::fourcc(UPG_SIEGE),
        lane_spawn::fourcc(BASE_SIEGE),
    ] {
        assert!(
            !face.units.iter().any(|u| u.obj_id == id),
            "main 后不应有出兵兵型 {id:?} 在册"
        );
    }

    // 注册面：TimerEvent（键 0x80204）在册 35 行＝TRIG 窗钉值交叉核对；GameStart
    // 前不含 `ZG` 的 30 秒周期注册（负向现状面）。
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    let timer_rows = exec
        .core
        .registry
        .registrations()
        .iter()
        .filter(|r| r.key == Some(0x80204))
        .count();
    eprintln!("REG timer_event_rows={timer_rows}");
    assert_eq!(
        timer_rows, 35,
        "main 后 TimerEvent 在册行（TRIG 窗钉值交叉核对）"
    );
}
