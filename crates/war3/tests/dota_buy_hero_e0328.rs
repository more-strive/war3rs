//! game_client DotA v6.83d「购买英雄」世界态链核验（DOTA-BUY-W，2026-12-17）。
//!
//! 对应 `docs/DOTA_STATUS.md` §3 行「购买英雄」的世界态部分，以及 §7 建议验证顺序
//! 第 2 步「选出英雄」里的购买事件、英雄归属与后续选择。先例
//! `dota_tavern_select_e0328`；台架 `tests/dota_lane/mod.rs`（本地槽＝1）。信息栏、
//! 可售英雄与命令卡的 UI 接线不取（E-0333 域）；镜头只记读数不断言。
//!
//! # 证据契约（在库，零新取证）
//!
//! - **出售事件读侧**：E-0269 §8——`GetSoldUnit 0x6f1e4b60`：当前事件键为
//!   `0x8030D` 时返回事件源单位，否则返回 0。E-0263 §5／§7 事实C——fire 核
//!   `FUN_6f245080(key,source)` 建 `CScriptEvent{+8=键,+0x10=源}`；带键
//!   `0x8030d..0x80318` 走 unit 源臂。E-0211 增补——`EVENT_PLAYER_UNIT_SELL`＝
//!   `ConvertPlayerUnitEvent(269)`，键＝`KEY_BASE`＋269；增补Z——分发站→点火→动作环
//!   的域层 realm，条件函数真求值（产品面＝`TickExecDomain::fire_trigger`）。
//! - **售卖方读侧**：E-0318 Q6——事件取值 19 名经事件泵 `0x6f1e5d90`；「事件对象→
//!   字段偏移」未决⑦，产品面＝显式槽注入。
//! - **售出类型**：E-0323 OPENING-A 事实B 与摘要
//!   `evidence/summaries/e0323-opening-camera-a.txt`（酒馆 `n008` 的 Sellunits 清单）。
//! - **英雄判据**：E-0308 H1／E-0269 增补段——`byte[+0x33]∈'A'..'Z'`（`IsUnitType`
//!   case 0 另要求 `+0x5c` bit30 为 0）。
//! - **引擎单位售卖路径**：E-0309 增补四事实一（`UnitSaleAggroRange=600` 距离门）、
//!   E-0250／E-0310 订单表（`0xd000b` purchase 仅静态站注册）、`CAbilitySellUnit`
//!   只有 RTTI／虚表锚——**「造售出单位→fire 0x8030D」没有体级证据**（缺口 D）。
//! - **脚本原文（原版文件解析数据）**：main L93461–93479 与 L97118–97121 三处出售
//!   登记；`UO1`→`TFI`（L3278–3295：`TK` 为真时对 `DC0[DE0..DF0]`、`DC0[DG0..DH0]`
//!   逐项 `SetPlayerTechMaxAllowed(拥有者,类型,0)`）；`ENO`（L16198–16234：`SS` 为假
//!   时按 `GetUnitPointValue(售出单位)>=200` 分 `EMO()`／`D7O()`，恒返假）；`EMO`
//!   （L16162–16197：尾段 `UnitAddAbility(u,'Aloc')`→`ShowUnit(u,false)`→
//!   `UnitApplyTimedLife(u,'BTLF',2)`）；`DN`（main L93456–93460：
//!   `TriggerRegisterEnterRectSimple(t,bj_mapInitialPlayableArea)`，条件 `QX1`、动作
//!   `QP1`——新英雄的清选、加选、镜头、`K1` 登记与移位在此，不在出售处理体内）。
//!
//! # 验收输入/预期
//!
//! 输入全部是显式供给（见下），预期由脚本原文推出：
//!
//! - 脚本对拍：上述函数体、登记块、登记站归属与全局初值逐行等于钉值；摘要的
//!   Sellunits 清单逐项等于钉值。
//! - 出售发射：键 `0x8030D` 在册的三个触发器各点火一次，条件函数真求值——`EV0`
//!   （条件 `U11`）在售出单位是英雄时通过并执行动作 `UO1`，另两个（`UD1`、`ENO`）
//!   求值为假、零动作；售出单位不是英雄时 `EV0` 也不执行。
//! - 缺省支（产品未装载地图单位数据，点值读 0＜200）：`ENO` 走 `D7O()` 对普通英雄
//!   无动作；购买者的 112 个英雄类型科技上限被置 0，其他玩家不受影响；售出英雄
//!   原地不动、仍归购买者、未被隐藏；本地槽选表与世界态选集发射前后相同。
//! - 点值 ≥200 支（显式型表注入）：`ENO→EMO` 执行尾段——售出单位加 `Aloc`、隐藏、
//!   挂 `BTLF` 限时生命。
//! - 英雄登记：对售出英雄显式发射区域进入事件，`DN` 的条件 `QX1` 求值为真，动作
//!   `QP1` 越过 `IsUnitInRegion`（E-0318 Q5），登记 `K1` 并读取地图中的单位名。
//!
//! # 显式输入与已登记缺口
//!
//! - **缺口 D（引擎单位商店购买路径未建模）**：产品没有「命令卡按钮→订单→造售出
//!   单位→fire」的路径。本套件里售出单位由测试经 `CreateUnit` 创建（引擎售卖产物的
//!   替身），出售事件由测试经域层 `fire_trigger` 发射（与产品 `emit_unit_death`
//!   等同一发射形：fire 窗口置事件键与事件源槽）。**显式输入非引擎语义断言**。
//! - **点值**：地图单位数据来源未接通（DOTA_STATUS §2），`GetUnitPointValue` 缺省读
//!   0；≥200 支的型表由测试显式注入。售出英雄在原版数据里的真实点值未取证，两支
//!   只各自验证门后的链，不裁定普通开局走哪一支。
//! - **限时生命实参**：`UnitApplyTimedLife(u,…,2)` 的整数字面量 `2` 按 E-0211
//!   增补 K⑥ 转实数，`dota_sold_unit_timed_life_lasts_two_seconds` 核验记录为 2 秒。
//! - **英雄登记**：显式区域进入后 `QP1` 完成，公告使用地图对象显示名。缺口 C（可选旗）已由 R529（2026-12-18
//!   创建期可选旗供给，e0328 消费注记）闭合——main 的 `ClearSelection`＋
//!   `SelectUnit` 已入本地槽选表（开局选集＝脚本供给，`dota_initial_selection_e0328`
//!   验收位翻面钉值）；本套件走时窗选集断言据此改为「投影来自脚本选表且与
//!   开火前恒等」（原「选集为空」期望随缺口 C 闭合退役）。
//!
//! # 边界
//!
//! 只验世界态：不验信息栏、可售英雄与命令卡，不验鼠标命中，不宣称可购买。车道私有的
//! 编译产物不可借，测试另编译一份同源三文件单元供 `fire_trigger` 使用——两份编译的
//! 一致性由「journal 进入字＝函数入口字」的对拍断言承载。子模块
//! `tests/dota_buy_hero/`：`pins`＝脚本侧钉值对拍，`harness`＝显式发射车道。
//! `--nocapture` 输出 `SCRIPT`、`SUMMARY`、`FIRE`、`TECH`、`SOLD`、`ENTER` 行。

#![allow(dead_code)]

mod common;

use war3::script_runtime::script_bootstrap;

#[path = "dota_lane/mod.rs"]
mod dota_lane;

#[path = "dota_buy_hero/mod.rs"]
mod buy_hero;

use buy_hero::harness::*;
use buy_hero::pins::{check_script, first_sold_type};
use dota_lane::{push_frame, read_dota_script, skip_or_fail, FRAME_MS};
use war3::jass::{slot_kind, EXIT_COMPLETED};
use war3::script_runtime::stream_vm::NativeBridge;
use war3::script_runtime::tick_exec::TriggerJournalOp;
use war3::script_runtime::trigger_events::KEY_ENTER_REGION;
use war3::world_runtime::player_trig_geom::UNIT_TYPE_SUMMONED_BIT;

/// 脚本对拍＋摘要对拍：出售处理体、登记块、登记站归属、全局初值与 n008 的 Sellunits。
#[test]
fn dota_sell_handlers_and_registration_blocks_match_script() {
    let script = match read_dota_script() {
        Ok(s) => s,
        Err(missing) => {
            skip_or_fail(missing);
            return;
        }
    };
    check_script(&script);
    let first = first_sold_type();
    assert!(
        war3::world_runtime::hero::is_hero_unit_id(first as u32),
        "n008 首个售出类型 {} 按英雄判据是英雄（byte[+0x33]∈'A'..'Z'）",
        cc(first)
    );
}

/// 出售事件按注册序逐触发器真求值：英雄售出单位让 `EV0`（`U11`）通过并执行 `UO1`，
/// 另两个触发器求值为假、零动作；窗口内零结构化失败。进入字＝二次编译的函数入口字
/// （两份编译一致性的断言面）。
#[test]
fn dota_sell_event_fires_registered_triggers_with_real_conditions() {
    let first = first_sold_type();
    let mut lane = lane_or_skip(first, LOCAL_SLOT, None);
    {
        let exec = lane.chain.script_exec_mut().expect("车道在场");
        let view = sold_view(exec, lane.sold);
        eprintln!("SOLD created {view:?}");
        assert!(view.is_hero, "售出单位按英雄类型建英雄状态（E-0308 H1）");
        assert_sold_untouched(&view, first, LOCAL_SLOT, lane.at, "created");
        let caps = tech_caps(exec, &hero_types(exec), &[LOCAL_SLOT, 2]);
        assert!(caps.is_empty(), "发射前无科技上限登记：{caps:?}");
    }
    let journal = fire_sell(&mut lane);

    let program = &lane.program;
    let ev0 = ev0(lane.chain.script_exec_mut().expect("车道在场"));
    let conds = condition_runs(&journal);
    let dispatches = dispatched(&journal);
    let actions = action_runs(&journal);
    eprintln!("FIRE ev0={ev0} conds={conds:?} dispatches={dispatches:?} actions={actions:?}");
    assert!(!has_failure(&journal), "发射窗内零结构化失败");
    assert_eq!(conds.len(), 3, "三个在册触发器各求值一次");
    assert_eq!(dispatches.len(), 3, "三个在册触发器各到分发站一次");
    assert_eq!(
        conds.iter().map(|(t, _, _)| *t).collect::<Vec<_>>(),
        dispatches.iter().map(|(t, _, _, _)| *t).collect::<Vec<_>>(),
        "求值序＝分发序（注册序）"
    );
    let others: Vec<i32> = dispatches
        .iter()
        .map(|(t, _, _, _)| *t)
        .filter(|t| *t != ev0)
        .collect();
    assert_eq!(others.len(), 2, "除 EV0 外恰两个出售触发器");

    let expect_cond = |trigger: i32, func: &'static str, ret: i32| {
        let got: Vec<_> = conds.iter().filter(|(t, _, _)| *t == trigger).collect();
        assert_eq!(got.len(), 1, "触发器 {trigger} 恰一次条件求值");
        assert_eq!(
            got[0].1,
            program.entry(func),
            "{trigger} 条件进入字＝{func}"
        );
        assert_eq!(got[0].2, Ok(ret), "{trigger} 条件 {func} 返回值");
    };
    expect_cond(ev0, "U11", 1);
    expect_cond(others[0], "UD1", 0);
    expect_cond(others[1], "ENO", 0);

    for (trigger, passed, queued, eval_count) in &dispatches {
        assert_eq!(
            *eval_count, 1,
            "触发器 {trigger} 点火求值计数（点火头 ++ 先行）"
        );
        assert_eq!(*passed, *trigger == ev0, "触发器 {trigger} 评估结果");
        assert_eq!(
            *queued,
            usize::from(*trigger == ev0),
            "触发器 {trigger} 入队动作数"
        );
    }
    assert_eq!(
        actions,
        vec![(program.entry("UO1"), Ok(EXIT_COMPLETED))],
        "恰一条动作边＝UO1 跑完"
    );
}

/// 缺省支（点值读 0＜200）：`EV0` 动作把购买者 112 个英雄类型的科技上限置 0，其他
/// 玩家不受影响；`ENO` 对普通英雄无动作；售出英雄原地不动、仍归购买者；本地槽选表
/// 与世界态选集发射前后相同；走时窗内不变。
#[test]
fn dota_sold_hero_keeps_buyer_and_gets_tech_cap_zero() {
    let first = first_sold_type();
    let mut lane = lane_or_skip(first, LOCAL_SLOT, None);
    let kinds = {
        let exec = lane.chain.script_exec_mut().expect("车道在场");
        assert_eq!(scalar(exec, "TK"), 1, "main 后 TK 为真（TFI 两段循环都跑）");
        assert_eq!(scalar(exec, "SS"), 0, "main 后 SS 为假（ENO 外门开）");
        hero_types(exec)
    };
    assert_eq!(kinds.len(), 112, "英雄类型数");
    assert!(kinds.contains(&first), "科技表含售出类型 {}", cc(first));
    let point_value = {
        let exec = lane.chain.script_exec_mut().expect("车道在场");
        exec.core
            .try_call("GetUnitPointValue", &[slot(slot_kind::HANDLE, lane.sold)])
            .expect("GetUnitPointValue 过桥")
            .value
    };
    eprintln!("SOLD point_value={point_value}");
    assert!(
        point_value < POINT_VALUE_THRESHOLD,
        "地图单位数据未装载时点值读 0，低于 ENO 的阈"
    );
    let projected_before = lane.chain.world_state().selection.clone();
    let selection_before = selection_of(lane.chain.script_exec_mut().expect("车道在场"));
    let journal = fire_sell(&mut lane);
    assert!(!has_failure(&journal), "发射窗内零结构化失败");
    let (selection_after_fire, facts) = {
        let exec = lane.chain.script_exec_mut().expect("车道在场");
        let caps = tech_caps(exec, &kinds, &[LOCAL_SLOT, 2, 7]);
        eprintln!("TECH after caps={}", caps.len());
        assert_eq!(caps.len(), kinds.len(), "恰 112 条科技上限登记");
        assert!(
            caps.iter().all(|(s, _, cap)| *s == LOCAL_SLOT && *cap == 0),
            "全部是购买者槽、上限 0"
        );
        for id in &kinds {
            assert!(
                exec.core.tech_max_allowed(2, *id).is_none()
                    && exec.core.tech_max_allowed(7, *id).is_none(),
                "其他玩家未登记 {}",
                cc(*id)
            );
        }
        let view = sold_view(exec, lane.sold);
        eprintln!("SOLD after-fire {view:?}");
        assert_sold_untouched(&view, first, LOCAL_SLOT, lane.at, "after-fire");
        assert_eq!(hero_of(exec, LOCAL_SLOT), 0, "出售处理不登记 K1");
        let facts = creation_facts(exec, lane.sold).expect("售出英雄应有落世界事实");
        (selection_of(exec), facts)
    };
    assert_eq!(
        selection_after_fire, selection_before,
        "发射前后选表（同步＋本地，含修订号）相同——出售处理不发选择请求"
    );
    assert_eq!(facts.owner, LOCAL_SLOT, "落世界事实归属＝购买者");
    assert!(
        same_f32(facts.x, lane.at[0]) && same_f32(facts.y, lane.at[1]),
        "落世界事实坐标＝创建位"
    );
    let (chain, host, sold) = (&mut lane.chain, &mut lane.host, lane.sold);
    for i in 1..=WINDOW_FRAMES {
        push_frame(chain, host, i as i32 * FRAME_MS);
        let projected = chain.world_state().selection.clone();
        let exec = chain.script_exec_mut().expect("车道在场");
        assert_sold_untouched(
            &sold_view(exec, sold),
            first,
            LOCAL_SLOT,
            lane.at,
            &format!("window-{i}"),
        );
        assert_eq!(projected, projected_before, "window-{i} 世界态选集不变");
        // 旧期望「选集为空」＝缺口 C（可选旗无运行期供给）时代产物；R529
        // （e0328 消费注记 2026-12-18）落创建期可选旗供给后，main 的
        // ClearSelection+SelectUnitAdd 已入本地槽选表（dota_initial_selection_e0328
        // 验收位翻面钉值）。本测不变量收窄为「出售处理不自动选中」：选集投影
        // 仍来自脚本开局供给且与开火前逐帧恒等（上一断言）。
        assert!(
            chain.world_state().selection_from_script,
            "window-{i} 选集投影仍来自脚本选表（R529 可选旗供给后的开局供给态）"
        );
    }
}

/// 售出单位不是英雄时 `U11` 求值为假：`EV0` 不执行（零科技上限登记），另两个条件
/// 照常求值为假。
#[test]
fn dota_non_hero_sold_unit_skips_tech_cap_action() {
    let other = 2;
    let kind = fourcc(b"n0EO");
    let mut lane = lane_or_skip(kind, other, None);
    let journal = fire_sell(&mut lane);
    let program = &lane.program;
    let conds = condition_runs(&journal);
    let dispatches = dispatched(&journal);
    let ev0 = ev0(lane.chain.script_exec_mut().expect("车道在场"));
    eprintln!("FIRE conds={conds:?} dispatches={dispatches:?}");
    assert!(!has_failure(&journal), "发射窗内零结构化失败");
    assert_eq!(conds.len(), 3, "三个在册触发器各求值一次");
    let u11: Vec<_> = conds.iter().filter(|(t, _, _)| *t == ev0).collect();
    assert_eq!(u11.len(), 1, "EV0 恰一次条件求值");
    assert_eq!(u11[0].1, program.entry("U11"), "EV0 条件进入字＝U11");
    assert_eq!(u11[0].2, Ok(0), "非英雄售出单位让 U11 返回假");
    assert!(
        dispatches
            .iter()
            .all(|(_, passed, queued, _)| !passed && *queued == 0),
        "三触发器评估均未过、零动作"
    );
    assert!(action_runs(&journal).is_empty(), "零动作边");
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    let caps = tech_caps(exec, &hero_types(exec), &[other, LOCAL_SLOT]);
    assert!(caps.is_empty(), "零科技上限登记：{caps:?}");
    let view = sold_view(exec, lane.sold);
    eprintln!("SOLD after-fire {view:?}");
    assert!(!view.is_hero, "n0EO 不是英雄类型");
    assert_sold_untouched(&view, kind, other, lane.at, "after-fire");
}

/// 点值 ≥200 支（显式型表注入）：`ENO→EMO` 跑尾段——售出单位加 `Aloc`、隐藏、挂
/// `BTLF` 限时生命；归属不变、`K1` 不登记、选表不变。
#[test]
fn dota_sold_unit_hidden_with_timed_life_when_point_value_at_least_200() {
    let first = first_sold_type();
    let mut lane = lane_or_skip(first, LOCAL_SLOT, Some(POINT_VALUE_THRESHOLD));
    let selection_before = {
        let exec = lane.chain.script_exec_mut().expect("车道在场");
        let got = exec
            .core
            .try_call("GetUnitPointValue", &[slot(slot_kind::HANDLE, lane.sold)])
            .expect("GetUnitPointValue 过桥")
            .value;
        assert_eq!(got, POINT_VALUE_THRESHOLD, "显式注入的点值可读回");
        selection_of(exec)
    };
    let journal = fire_sell(&mut lane);
    assert!(!has_failure(&journal), "发射窗内零结构化失败");
    assert_eq!(action_runs(&journal).len(), 1, "EV0 的 UO1 照常执行");
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    let view = sold_view(exec, lane.sold);
    eprintln!("SOLD after-fire {view:?}");
    assert!(!view.removed, "EMO 不移除售出单位");
    assert!(view.hidden, "ShowUnit(u,false) 置隐藏旗");
    assert_eq!(
        view.abilities,
        vec![fourcc(b"Aloc")],
        "UnitAddAbility(u,'Aloc')"
    );
    assert_ne!(
        view.class_bits_248 & UNIT_TYPE_SUMMONED_BIT,
        0,
        "UnitApplyTimedLife 置召唤位"
    );
    assert_eq!(
        view.timed_life,
        Some((BUFF_BTLF, true)),
        "限时生命 buff＝BTLF 且已 arm"
    );
    assert_sold_common(&view, first, LOCAL_SLOT, lane.at, "after-fire");
    assert_eq!(
        hero_of(exec, LOCAL_SLOT),
        0,
        "售出类型不在英雄占位表（FO1 无命中），EMO 不建英雄、不登记 K1"
    );
    let zk = exec.global("ZK").expect("全局 ZK");
    assert!(!zk.initialized && zk.value == 0, "EDO 未被调用（ZK 未写）");
    assert_eq!(
        selection_of(exec),
        selection_before,
        "发射前后选表相同——EMO 不发选择请求"
    );
}

/// 显式发射区域进入事件后，真实地图的 `DN→QX1→QP1` 登记并选中售出英雄。
#[test]
fn dota_new_hero_is_registered_after_explicit_region_enter() {
    let first = first_sold_type();
    let mut lane = lane_or_skip(first, LOCAL_SLOT, None);
    dota_lane::bind_unit_profile(&mut lane.chain);
    fire_sell(&mut lane);
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    let name = exec
        .core
        .try_call("GetUnitName", &[slot(slot_kind::HANDLE, lane.sold)])
        .expect("GetUnitName should use the map Profile");
    assert_eq!(
        exec.core.runtime_string_text(name.value).as_deref(),
        Some("Lord of Olympus")
    );
    assert_eq!(hero_of(exec, LOCAL_SLOT), 0, "出售阶段尚未登记 K1");
    assert!(!selection_of(exec)
        .selected_units(LOCAL_SLOT)
        .contains(&lane.sold));
    let (region, journal) = emit_enter(&mut lane);
    let program = &lane.program;
    let dn = scalar(lane.chain.script_exec_mut().expect("车道在场"), "DN");
    assert!(
        journal.iter().any(|e| matches!(
            &e.op,
            TriggerJournalOp::RegionEmitted { key, unit, region: r }
                if *key == KEY_ENTER_REGION && *unit == lane.sold && *r == region
        )),
        "区域进入发射边"
    );
    let conds = condition_runs(&journal);
    assert_eq!(
        conds
            .iter()
            .copied()
            .filter(|(t, _, _)| *t == dn)
            .collect::<Vec<_>>(),
        vec![(dn, program.entry("QX1"), Ok(1))],
        "DN 条件 QX1 真求值为真"
    );
    assert!(conds.iter().all(|(_, _, result)| result.is_ok()));
    let dispatches = dispatched(&journal);
    assert_eq!(
        dispatches,
        vec![(dn, true, 1, 1)],
        "DN 分发站：评估过、入队 1 个动作"
    );
    let actions = action_runs(&journal);
    eprintln!("ENTER actions={actions:?}");
    assert_eq!(actions.len(), 1, "QP1 恰一条动作边");
    let (entry, outcome) = actions[0];
    assert_eq!(entry, program.entry("QP1"), "动作进入字＝QP1");
    assert_eq!(outcome, Ok(EXIT_COMPLETED), "QP1 动作结果");
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    let view = sold_view(exec, lane.sold);
    assert_sold_untouched(&view, first, LOCAL_SLOT, lane.at, "after-enter");
    assert_eq!(hero_of(exec, LOCAL_SLOT), lane.sold, "K1[购买者]＝新英雄");
    assert_eq!(
        selection_of(exec).selected_units(LOCAL_SLOT),
        vec![lane.sold],
        "QP1 清选并选中售出英雄"
    );
    assert_eq!(
        exec.core.camera_fog().camera.target_pos[..2],
        lane.at,
        "QP1 将镜头目标移到英雄位置"
    );

    lane.chain
        .set_txt_tables(war3::objtxt::TxtObjectTable::new());
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    let args = [slot(slot_kind::HANDLE, lane.sold)];
    let fallback = exec.core.try_call("GetUnitName", &args).unwrap();
    assert_eq!(
        exec.core.runtime_string_text(fallback.value).as_deref(),
        Some("Default string")
    );
    for handle in [0, lane.sold] {
        if handle != 0 {
            exec.core.try_call("RemoveUnit", &args).unwrap();
        }
        let value = exec
            .core
            .try_call("GetUnitName", &[slot(slot_kind::HANDLE, handle)])
            .unwrap();
        assert_eq!(value, slot(slot_kind::STRING, 0));
    }
}

#[test]
fn dota_hero_pick_notice_uses_map_profile_name() {
    const ENEMY_SLOT: i32 = 7;
    let mut lane = lane_or_skip(first_sold_type(), LOCAL_SLOT, None);
    dota_lane::bind_unit_profile(&mut lane.chain);
    fire_sell(&mut lane);
    // QZ1 sends the notice to enemies of the buyer. Supply an active enemy
    // slot explicitly because this fixture omits the original session setup.
    lane.chain.set_script_local_player_slot(ENEMY_SLOT);
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    exec.core.map_host_mut().slot_states.insert(ENEMY_SLOT, 1);
    let previous = exec.core.timed_texts().len();
    let (_, journal) = emit_enter(&mut lane);
    assert_eq!(
        action_runs(&journal),
        vec![(lane.program.entry("QP1"), Ok(EXIT_COMPLETED))]
    );
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    let delivered = &exec.core.timed_texts()[previous..];
    let has_notice = delivered.iter().any(|notice| {
        notice.player_slot == ENEMY_SLOT
            && notice.duration == 40.0
            && exec
                .core
                .runtime_string_text(notice.text_id)
                .is_some_and(|text| text.ends_with("Lord of Olympus."))
    });
    assert!(
        has_notice,
        "expected 40-second enemy pick notice: {delivered:?}"
    );
}

/// `UnitApplyTimedLife(u,'BTLF',2)` 在调用位置把 `2` 转成实数 2.0。
#[test]
fn dota_sold_unit_timed_life_lasts_two_seconds() {
    let first = first_sold_type();
    let mut lane = lane_or_skip(first, LOCAL_SLOT, Some(POINT_VALUE_THRESHOLD));
    fire_sell(&mut lane);
    let exec = lane.chain.script_exec_mut().expect("车道在场");
    let state = exec
        .core
        .player_trig_geom()
        .timers_units
        .timed_lives
        .get(&lane.sold)
        .expect("售出单位应有限时生命");
    eprintln!("SOLD timed_life duration={}", state.duration);
    assert_eq!(state.duration, 2.0, "限时生命时长＝2 秒");
}
