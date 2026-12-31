//! game_client DotA v6.83d「购买英雄」产品购买路径核验（DOTA-PURCHASE-W，
//! 2026-12-17）。
//!
//! 对应 `docs/DOTA_STATUS.md` §3 行「购买英雄」的缺口①（引擎的单位商店购买
//! 路径未建模）的产品路径部分：从（售卖方，购买方槽，订单 id）三元组经域层
//! `TickExecDomain::execute_purchase` 执行购买并触发地图的出售处理——
//! 无测试创建售出单位、无手工 `fire_trigger` 发射（对比先例
//! `dota_buy_hero_e0328` 的显式发射车道）。信息栏、可售英雄与命令卡的 UI
//! 接线、真实鼠标点击联调（依赖选择快照与按钮动作入口两上游面）不在本套件。
//!
//! # 证据契约（在库，零新取证）
//!
//! - **事件核站序**：`FUN_6f407f90`（E-0256 增补十/十一登记＋dump
//!   `evidence/parsers/_dump/e0256-k/0x6f407f90.c`）——售卖单位能力的事件核
//!   全文：售表扫描（12 槽 miss→返 0）→买家代理解析（空→返 0）→vt+0x300
//!   门（0 放行）→vt+0x310 门（≠0 放行）→产出（0→`FUN_6f3589e0(0)`、返 1
//!   不扣款）→取价→退款三连（先金后木＋第三）→落地→`FUN_6f5e35e0` 距离门→
//!   `[player+600]+=1`→PostSale→GetBuyer→`FUN_6f65f1a0(单位,buyer)` 发射。
//!   产品承载＝`script_runtime::tick_exec::purchase`（站序与拒绝面逐站对拍
//!   本套件）。
//! - **售表来源**：单位数据 `Sellunits` 字段（E-0308 字段清单；DotA
//!   `Units\NeutralUnitFunc.txt` 清单＝E-0323 OPENING-A 事实 B 摘要行）。
//!   产品 profile 带未装载（DOTA_STATUS §2 既有缺口）＝测试显式登记。
//! - **出售事件读侧**：E-0269 §8（`GetSoldUnit 0x6f1e4b60` 键 0x8030d 匹配
//!   臂）；E-0263 §5/§7 事实C（fire 核带键 unit 源臂）；E-0318 Q6（
//!   `GetSellingUnit`＝事件泵显式槽，未决⑦供给形）。
//! - **地图出售处理**（先例 `dota_buy_hero` pins 已钉，本套件核其由产品路径
//!   触发恰一次）：main 三处 `UMI(t,EVENT_PLAYER_UNIT_SELL)` 登记；`EV0`
//!   条件 `U11`（英雄判据）→动作 `UO1`→`TFI`（购买者 112 英雄类型科技上限
//!   置 0）；`UD1`/`ENO` 条件为假零动作。
//! - **退款原语**：E-0309 增补二 Y 系（先金后木）＋E-0245 §6（玩家资源 ×10
//!   存储约定——GetPlayerState 显示值=存储/10）。
//! - **创建漏斗**：E-0256 §8.2（产出/落地「完成动作体不再沿留」）＋E-0336
//!   面④（0x502 包装=CreateUnit 同漏斗）——产品=`create_unit_world` 单承载。
//!
//! # 验收输入/预期
//!
//! 输入显式项＝售表面登记（`Sellunits` 摘要清单）、单价（引擎取价体未转录
//! ＋地图单位数据未装载）、门载体缺省放行；其余全由产品路径驱动：
//!
//! - 完成路径：`execute_purchase`→报告 `Completed`、站序全表、售出英雄归
//!   购买者、位置＝酒馆现行位、英雄状态成立；journal 恰一条
//!   `PurchaseRequested`＋`SellUnitEmitted`＋`SellUnitFireCore`（键
//!   0x8030d）；三个在册触发器各真求值一次（`U11` 过、`UO1` 恰一条动作
//!   边、购买者 112 项科技上限归零；`UD1`/`ENO` 为假零动作）；购买方
//!   木材扣显式单价，黄金扣单价后计入 `QP1` 奖励；`[player+0x258]` 计数 +1。
//! - 拒绝面（售表 miss／无售表面／族门／买家空／vt+0x300 非 0／vt+0x310
//!   返 0／产出失败）：零产出、零扣款、零发射、零售卖事件激发核边。
//! - 非英雄售表项：产出非英雄单位、发射照发（引擎发射无条件——dump
//!   `if (local_18 != 0)` 支内无英雄判据）、`U11` 为假零动作。
//! - 购买落地尾的区域进入通知先于出售，`QP1` 登记并选中英雄，移动镜头。
//!
//! # 显式输入与已登记缺口
//!
//! - **单价**：`FUN_6f3e54f0` 取价体未转录、地图单位数据未装载（DOTA_STATUS
//!   §2）——价格由请求显式携带；DotA 英雄实价两支不裁定（先例 `dota_buy_hero`
//!   点值双支）。金木充足门未建模（单位臂未证——物品臂 SellGate/CanAfford
//!   契约不外推）。
//! - **门载体**：vt+0x300/0x310、族门、产出失败因、`FUN_6f65b3c0()==0x10`
//!   旗（疑复活判别）、距离门站、单位侧 PostSale、发射体双键面、
//!   GetBuyingUnit 载荷——全部显式载体或登记形（域模块头 ③/④）。
//! - **复活臂**未建模（DotA 酒馆买已死英雄＝复活，判别体未转录）。
//! - **上游接线**：选择快照（识别所选酒馆）与 HUD 命令按钮动作入口归上游
//!   两窗；真实鼠标点击联调待其落码后另验。
//!
//! # 边界
//!
//! 只验世界态与产品购买域：不验信息栏/命令卡 UI、不验鼠标命中、不验选择
//! 快照到售卖方的解析（上游窗）。子模块 `tests/dota_purchase/`：harness＝
//! 产品购买路径车道。`--nocapture` 输出 `SUMMARY`、`PURCHASE`、`VIEW`、
//! `ENTER` 行。

#![allow(dead_code)]

mod common;

use war3::script_runtime::script_bootstrap;

#[path = "dota_lane/mod.rs"]
mod dota_lane;

#[path = "dota_purchase/mod.rs"]
mod purchase;

use purchase::harness::*;
use war3::jass::EXIT_COMPLETED;
use war3::script_runtime::tick_exec::{
    PurchaseOutcome, PurchaseRejection, PurchaseRequest, PurchaseStation, TriggerJournalOp,
};
use war3::world_runtime::hero::is_hero_unit_id;

/// 产品购买路径完成面：购买方/售卖方/售出英雄/事件载荷一致，地图出售处理
/// 执行恰一次（验收 1+2 的世界态面；真实鼠标点击联调归上游两窗落码后）。
#[test]
fn dota_purchase_completes_and_map_sell_handling_runs_once() {
    let mut lane = lane_or_skip();
    dota_lane::bind_unit_profile(&mut lane.chain);
    let tavern = lane.tavern;
    let first = summary_sellunits()[0];
    assert!(
        is_hero_unit_id(first as u32),
        "n008 首个售出类型 {} 按英雄判据是英雄（byte[+0x33]∈'A'..'Z'）",
        cc(first)
    );
    let table = summary_sellunits();
    assert_eq!(
        cc_list(&table)
            .iter()
            .filter(|id| id.as_str() == "Hmbr")
            .count(),
        1,
        "n008 售表首项＝Hmbr（摘要机械读出）"
    );
    register_sell_table(&mut lane, tavern, &table);
    set_player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_GOLD, 5_000);
    set_player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_LUMBER, 500);
    let gold_before = player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_GOLD);
    let units_before = alive_unit_count(&mut lane);

    let mut request = PurchaseRequest::new(tavern, first, LOCAL_SLOT);
    request.prices.gold = PRICE_GOLD;
    request.prices.lumber = PRICE_LUMBER;
    request.buyer_resolved = Some(0);
    let (report, journal) = run_purchase(&mut lane, &request);

    // 购买完成与 journal 边（产品路径驱动——无测试创建售出单位、无手工发射）。
    assert_eq!(
        purchase_requested(&journal),
        vec![(tavern, Some(LOCAL_SLOT), first)],
        "购买请求入边＝（售卖方,购买方槽,订单 id）"
    );
    assert_eq!(
        sell_fire_core_count(&journal),
        1,
        "售卖事件激发核恰一条（产品路径发射）"
    );
    assert_eq!(report.outcome, PurchaseOutcome::Completed, "购买完成");
    assert_eq!(
        report.stations,
        vec![
            PurchaseStation::SellTableHit(0),
            PurchaseStation::PricesFetched(PRICE_GOLD, PRICE_LUMBER),
            PurchaseStation::Refunded(PRICE_GOLD, PRICE_LUMBER, 0),
            PurchaseStation::Landed(report.sold),
            PurchaseStation::DistanceGateRecorded,
            PurchaseStation::TailHelperRecorded,
            PurchaseStation::PlayerCounter600Bumped,
            PurchaseStation::PostSaleRecorded,
            PurchaseStation::EmitSellUnit(report.sold, 0),
        ],
        "完成路径站序全表（E-0256 增补十一 dump 站序对拍；buyer_resolved=Some(0)）"
    );
    assert_eq!(report.charged, Some(request.prices), "扣款面＝显式单价");

    // 售出英雄：归属购买者、位置＝酒馆现行位、英雄状态成立。
    let sold_view = unit_view(&mut lane, report.sold);
    assert_ne!(report.sold, 0, "售出单位句柄非零");
    assert_ne!(report.sold, tavern, "售出单位≠售卖方");
    assert_eq!(sold_view.unit_id, first, "售出单位类型＝订单 id");
    assert_eq!(sold_view.owner, LOCAL_SLOT, "售出英雄归属＝购买者");
    assert!(!sold_view.removed, "售出单位活性");
    assert!(sold_view.is_hero, "售出英雄状态成立（E-0308 H1）");
    let at = sold_view.at.expect("售出单位应有位置");
    assert!(
        same_f32(at[0], lane.at[0]) && same_f32(at[1], lane.at[1]),
        "售出单位位置 {at:?}＝酒馆现行位 {:?}",
        lane.at
    );

    // 此开局分支的 QP1 在 J2 为真、S0[玩家] 为假时奖励 175 金。
    assert_eq!(
        player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_GOLD),
        gold_before - PRICE_GOLD + 175,
        "购买方黄金按 E-0245 §6 读回，包含显式扣款和 QP1 奖励"
    );
    assert_eq!(
        player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_LUMBER),
        500 - PRICE_LUMBER,
        "购买方木可观察量差＝木价"
    );

    // TFI 把购买者的全部上限置零，QP1 → TCI 对其他玩家只禁售出类型。
    let kinds = hero_types(&mut lane);
    assert_eq!(kinds.len(), 112, "英雄类型数");
    let caps = tech_caps(&mut lane, &kinds, &[LOCAL_SLOT, 2, 7]);
    let expected: Vec<_> = kinds
        .iter()
        .map(|&kind| (LOCAL_SLOT, kind, 0))
        .chain([(2, first, 0), (7, first, 0)])
        .collect();
    assert_eq!(caps, expected);

    // 计数站与选表。
    let counter = {
        let exec = lane.chain.script_exec_mut().expect("车道在场");
        exec.core.player_counter_600(LOCAL_SLOT)
    };
    assert_eq!(counter, 1, "[player+0x258] 计数站 +1（机械增量）");
    assert_eq!(
        selection_of(&mut lane).selected_units(LOCAL_SLOT),
        vec![report.sold],
        "落地通知触发地图选中售出英雄"
    );
    assert_eq!(
        alive_unit_count(&mut lane),
        units_before + 1,
        "恰新增售出单位"
    );

    // 地图出售处理：三触发器各真求值一次，EV0（U11）过并执行 UO1 恰一次。
    let program = &lane.program;
    let ev0 = {
        let exec = lane.chain.script_exec_mut().expect("车道在场");
        exec.global("EV0")
            .filter(|c| c.initialized)
            .map(|c| c.value)
            .expect("全局 EV0 应已初始化")
    };
    let sell_start = journal
        .iter()
        .position(|entry| matches!(entry.op, TriggerJournalOp::SellUnitFireCore { .. }))
        .unwrap();
    let sell = &journal[sell_start..];
    let conds = condition_runs(sell);
    let dispatches = dispatched(sell);
    let actions = action_runs(sell);
    eprintln!("FIRE ev0={ev0} conds={conds:?} dispatches={dispatches:?} actions={actions:?}");
    assert!(!has_failure(&journal), "发射窗内零结构化失败");
    assert_eq!(conds.len(), 3, "三个在册触发器各求值一次");
    assert_eq!(
        conds.iter().map(|(t, _, _)| *t).collect::<Vec<_>>(),
        dispatches.iter().map(|(t, _, _)| *t).collect::<Vec<_>>(),
        "求值序＝分发序（注册序）"
    );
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
    let others: Vec<i32> = dispatches
        .iter()
        .map(|(t, _, _)| *t)
        .filter(|t| *t != ev0)
        .collect();
    assert_eq!(others.len(), 2, "除 EV0 外恰两个出售触发器");
    expect_cond(others[0], "UD1", 0);
    expect_cond(others[1], "ENO", 0);
    assert_eq!(
        actions,
        vec![(program.entry("UO1"), Ok(EXIT_COMPLETED))],
        "恰一条动作边＝UO1 跑完（地图出售处理执行一次）"
    );
}

/// 拒绝面矩阵：无效目标（售表 miss／无售表面）、不可用门（族门/vt+0x300/
/// vt+0x310）、买家缺席、产出失败——零产出、零扣款、零出售事件（验收 3）。
#[test]
fn dota_purchase_rejections_produce_no_unit_and_no_sell_event() {
    let mut lane = lane_or_skip();
    let tavern = lane.tavern;
    let table = summary_sellunits();
    let first = table[0];
    register_sell_table(&mut lane, tavern, &table);
    set_player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_GOLD, 5_000);
    let gold_before = player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_GOLD);
    let units_before = alive_unit_count(&mut lane);

    // ① 无效目标：订单 id 不在售表。
    let outsider = fourcc(b"zzz1");
    assert!(
        !table.contains(&outsider),
        "占位 id {} 不在 n008 售表",
        cc(outsider)
    );
    let request = PurchaseRequest::new(tavern, outsider, LOCAL_SLOT);
    let (report, journal) = run_purchase(&mut lane, &request);
    assert_rejected(
        &mut lane,
        &report,
        &journal,
        rejected(PurchaseRejection::SellTableMiss),
        units_before,
        gold_before,
    );

    // ② 无售表面：售卖方未登记能力面。
    let other_unit = {
        let exec = lane.chain.script_exec_mut().expect("车道在场");
        *exec
            .core
            .units()
            .iter()
            .find(|(_, r)| r.unit_id != TAVERN_N008 && !r.removed)
            .expect("应有一个非酒馆活性单位")
            .0
    };
    let request = PurchaseRequest::new(other_unit, first, LOCAL_SLOT);
    let (report, journal) = run_purchase(&mut lane, &request);
    assert_rejected(
        &mut lane,
        &report,
        &journal,
        rejected(PurchaseRejection::SellTableMiss),
        units_before,
        gold_before,
    );

    // ③ 族门未过（FUN_6f66ec30 显式载体）。
    let mut request = PurchaseRequest::new(tavern, first, LOCAL_SLOT);
    request.family_gate_ok = false;
    let (report, journal) = run_purchase(&mut lane, &request);
    assert_rejected(
        &mut lane,
        &report,
        &journal,
        rejected(PurchaseRejection::FamilyGate),
        units_before,
        gold_before,
    );

    // ④ 买家代理解析空（[evt+0xc] 缺席面）。
    let mut request = PurchaseRequest::new(tavern, first, LOCAL_SLOT);
    request.buyer_slot = None;
    let (report, journal) = run_purchase(&mut lane, &request);
    assert_rejected(
        &mut lane,
        &report,
        &journal,
        rejected(PurchaseRejection::BuyerUnresolved),
        units_before,
        gold_before,
    );

    // ⑤ vt+0x300 门非 0（码值透传进报告）。
    let mut request = PurchaseRequest::new(tavern, first, LOCAL_SLOT);
    request.sell_gate_code = 0x40;
    let (report, journal) = run_purchase(&mut lane, &request);
    assert_rejected(
        &mut lane,
        &report,
        &journal,
        rejected(PurchaseRejection::SellGate),
        units_before,
        gold_before,
    );
    assert_eq!(report.gate_code, 0x40, "vt+0x300 门码透传");

    // ⑥ vt+0x310 门返 0。
    let mut request = PurchaseRequest::new(tavern, first, LOCAL_SLOT);
    request.train_gate_pass = false;
    let (report, journal) = run_purchase(&mut lane, &request);
    assert_rejected(
        &mut lane,
        &report,
        &journal,
        rejected(PurchaseRejection::TrainGate),
        units_before,
        gold_before,
    );

    // ⑦ 产出失败（FUN_6f650cb0→0 面：返 1 不扣款无事件）。
    let mut request = PurchaseRequest::new(tavern, first, LOCAL_SLOT);
    request.prices.gold = PRICE_GOLD;
    request.production_blocked = true;
    let (report, journal) = run_purchase(&mut lane, &request);
    assert_eq!(
        report.outcome,
        PurchaseOutcome::ProductionFailed,
        "产出失败结果"
    );
    assert_eq!(report.sold, 0, "产出失败零产出");
    assert!(report.charged.is_none(), "产出失败不扣款");
    assert!(report.emission.is_none(), "产出失败零发射");
    assert_eq!(sell_fire_core_count(&journal), 0, "产出失败零激发核边");
    assert_eq!(
        alive_unit_count(&mut lane),
        units_before,
        "产出失败零新增单位"
    );
    assert_eq!(
        player_state(&mut lane, LOCAL_SLOT, PLAYER_STATE_GOLD),
        gold_before,
        "产出失败购买方金不变"
    );
}

/// 非英雄售表项：产出非英雄单位、发射照发（引擎发射无条件）、`U11` 为假
/// 零动作（先例 `dota_buy_hero` 非英雄支的产品路径版）。
#[test]
fn dota_purchase_non_hero_entry_fires_event_script_skips_hero_action() {
    let mut lane = lane_or_skip();
    // 非英雄宿主（能量圈）挂显式售表——n008 真表不动。
    let host = {
        let exec = lane.chain.script_exec_mut().expect("车道在场");
        *exec
            .core
            .units()
            .iter()
            .find(|(_, r)| r.unit_id == NCOP && !r.removed)
            .expect("能量圈活性实例")
            .0
    };
    register_sell_table(&mut lane, host, &[NON_HERO_KIND]);
    let mut request = PurchaseRequest::new(host, NON_HERO_KIND, LOCAL_SLOT);
    request.prices.gold = PRICE_GOLD;
    let (report, journal) = run_purchase(&mut lane, &request);
    let dn = scalar(&mut lane, "DN");

    assert_eq!(
        report.outcome,
        PurchaseOutcome::Completed,
        "非英雄项照常完成"
    );
    let sold_view = unit_view(&mut lane, report.sold);
    assert_eq!(sold_view.unit_id, NON_HERO_KIND, "售出单位类型＝订单 id");
    assert!(
        !sold_view.is_hero,
        "{} 不是英雄类型（byte[+0x33]∉'A'..'Z'）",
        cc(NON_HERO_KIND)
    );
    assert_eq!(sold_view.owner, LOCAL_SLOT, "售出单位归属＝购买者");
    assert_eq!(sell_fire_core_count(&journal), 1, "发射照发（引擎无条件）");
    let program = &lane.program;
    let ev0 = {
        let exec = lane.chain.script_exec_mut().expect("车道在场");
        exec.global("EV0")
            .filter(|c| c.initialized)
            .map(|c| c.value)
            .expect("全局 EV0 应已初始化")
    };
    let conds = condition_runs(&journal);
    assert_eq!(
        conds
            .iter()
            .copied()
            .filter(|(t, _, _)| *t == dn)
            .collect::<Vec<_>>(),
        vec![(dn, program.entry("QX1"), Ok(0))]
    );
    let u11: Vec<_> = conds.iter().filter(|(t, _, _)| *t == ev0).collect();
    assert_eq!(u11.len(), 1, "EV0 恰一次条件求值");
    assert_eq!(u11[0].1, program.entry("U11"), "EV0 条件进入字＝U11");
    assert_eq!(u11[0].2, Ok(0), "非英雄售出单位让 U11 返回假");
    assert!(
        dispatched(&journal)
            .iter()
            .all(|(_, passed, queued)| !passed && *queued == 0),
        "区域与出售触发器均未过、零动作"
    );
    assert!(action_runs(&journal).is_empty(), "零动作边");
    let kinds = hero_types(&mut lane);
    let caps = tech_caps(&mut lane, &kinds, &[LOCAL_SLOT]);
    assert!(caps.is_empty(), "零科技上限登记：{caps:?}");
}

/// 核验购买落地时自动发出的区域进入及脚本动作顺序。
#[test]
fn dota_purchase_registers_and_selects_hero_on_landing() {
    let mut lane = lane_or_skip();
    dota_lane::bind_unit_profile(&mut lane.chain);
    let tavern = lane.tavern;
    let first = summary_sellunits()[0];
    register_sell_table(&mut lane, tavern, &summary_sellunits());
    let mut request = PurchaseRequest::new(tavern, first, LOCAL_SLOT);
    request.prices.gold = PRICE_GOLD;
    let camera_before = {
        let exec = lane.chain.script_exec_mut().expect("车道在场");
        exec.core.camera_fog().camera.target_pos
    };
    let (report, journal) = run_purchase(&mut lane, &request);
    assert_eq!(report.outcome, PurchaseOutcome::Completed, "购买完成前置");

    let region = region_of_dn(&mut lane);
    let enter_key = war3::script_runtime::trigger_events::KEY_ENTER_REGION;
    let sell_start = journal
        .iter()
        .position(|entry| matches!(entry.op, TriggerJournalOp::SellUnitEmitted { .. }))
        .unwrap();
    let entries: Vec<_> = journal
        .iter()
        .enumerate()
        .filter_map(|(index, entry)| match entry.op {
            TriggerJournalOp::RegionEmitted {
                key,
                region: target,
                unit,
            } if key == enter_key && target == region && unit == report.sold => Some(index),
            _ => None,
        })
        .collect();
    assert_eq!(entries.len(), 1);
    assert!(entries[0] < sell_start);
    let dn = scalar(&mut lane, "DN");
    let program = &lane.program;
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
    let actions = action_runs(&journal[..sell_start]);
    eprintln!("ENTER actions={actions:?}");
    assert_eq!(actions.len(), 1, "QP1 恰一条动作边");
    let (entry, outcome) = actions[0];
    assert_eq!(entry, program.entry("QP1"), "动作进入字＝QP1");
    assert_eq!(outcome, Ok(EXIT_COMPLETED), "QP1 动作结果");
    assert_eq!(
        hero_of(&mut lane, LOCAL_SLOT),
        report.sold,
        "K1[购买者]＝新英雄"
    );
    assert_eq!(
        selection_of(&mut lane).selected_units(LOCAL_SLOT),
        vec![report.sold],
        "QP1 清选并选中售出英雄"
    );
    assert_eq!(
        unit_view(&mut lane, report.sold).at,
        Some(lane.at),
        "当前脚本分支保留售出英雄位置"
    );
    let camera_after_enter = {
        let exec = lane.chain.script_exec_mut().expect("车道在场");
        exec.core.camera_fog().camera.target_pos
    };
    assert_ne!(camera_after_enter, camera_before);
    assert_eq!(
        camera_after_enter[..2],
        lane.at,
        "QP1 将镜头目标移到英雄位置"
    );
}
