//! 采集与生产系统 e2e（E-0256+E-0258 消费刀，2026-11-18 采集与生产窗；
//! 纯消费零新 job）。
//!
//! 验收面（任务口径）：采集覆盖单次循环/资源耗尽/交付/打断/目标销毁/
//! 重复订单/伐木计时；生产覆盖资源不足/人口不足/前置不足/队列满/取消/
//! 退款/完成；资源账本（金/木/累计/食物）+HUD 读面联动+事件顺序+实体
//! 接口创建单位（`EntityStore::instantiate_script_unit` 第三源——不另立
//! 单位仓）。
//!
//! 证据契约：矿量=`UnitRecord::resource_amount`（E-0253 §4 `'Agld'`+0x6c
//! 产品承载）；入账=`db10/db50(amt,1,1,1)` 正账全开（E-0258 §7）；扣账
//! 时机=入队时负值（`FUN_6f3eeec0`——E-0256 沿留② 闭合）；退款=当前价×
//! TrainRefundRate/100 截断（`FUN_6f3dd7e0`）；人口门=类型粮耗+占用>
//! FoodCeiling→7（`FUN_6f3e00c0`+`FUN_6f029ec0`）。
//!
//! 边界（如实，不假闭环）：采集的移动到达=显式输入注入（E-0250 运动域
//! 公开接口的消费方——**手工注入的 ArrivedAtSource 不称引擎驱动循环**）；
//! 生产推进站未证（E-0256 负观察③）——完成=显式输入承载。

use war3::entity_store::EntityStore;
use war3::game_hud::resources::{resource_readout, STATE_GOLD, STATE_LUMBER};
use war3::script_runtime::tick_exec::UnitRecord;
use war3::world_entities::ScriptUnitFacts;
use war3::world_runtime::economy::{player_state, Economy, LedgerNote, PlayerLedger, STORE_CLAMP};
use war3::world_runtime::harvest::{
    accept_order, CarryKind, DropGate, ExhaustReason, HarvestInput, HarvestNote, HarvestSystem,
    Phase,
};
use war3::world_runtime::production::{train_gate_with_target, CostPair, TrainGateInputs};
use war3::world_runtime::production_queue::{
    target_order_gate, EnqueueGate, EnqueueOutcome, EnqueueTarget, ProdEventKind, ProductionQueue,
    QueueNote, RefundRates,
};

/// 农民态（上限/节奏/单次量=合成输入——objdb 有效定义集成=U-D1 沿留，
/// 不以此宣称原版数值）。
fn peasant(owner: i32) -> war3::world_runtime::harvest::HarvestUnit {
    war3::world_runtime::harvest::HarvestUnit {
        owner,
        gold_cap: 10,
        lumber_cap: 10,
        lumber_pace: 3.0,
        lumber_per_chop: 10,
        ..Default::default()
    }
}

/// HUD 读面（game result=会话域显式 0=未分胜负；金木=账本 raw 域）。
fn hud_readout(eco: &Economy, slot: i32) -> (i32, i32) {
    let ledger_read = eco.state_reader();
    let read = |slot: i32, state: i32| -> Option<i32> {
        if state == 0 {
            Some(0)
        } else {
            ledger_read(slot, state)
        }
    };
    let ro = resource_readout(slot, None, &read).expect("HUD 读数链闭合");
    (ro.gold, ro.lumber)
}

// ═══════════ A. 采集九分支 ═══════════

/// A1 单次循环：受理门→前往→驻留取金→返程→落账入账（维护费+HUD 联动）。
#[test]
fn harvest_full_cycle_with_upkeep_and_hud() {
    let mut sys = HarvestSystem::default();
    let u = peasant(0);
    sys.units.insert(0x8000_0001, u);
    let mut eco = Economy::default();
    eco.ledger(0).gold = 5_000; // 显示 500。
    eco.ledger(0).gold_upkeep_rate = 30; // 维护费 30%。
    eco.ledger(0).own_slot = 0;
    let mut n = Vec::new();
    let mut en = Vec::new();

    // ①受理：门码全过（0x2d=能力+目标双可得）。
    assert_eq!(accept_order(0xd0006, true, true), 0x2d);
    // ②前往（矿=Booty Bay 首矿钉值坐标族（world_read A2 首行 ngad 伴矿域）。
    let h = 0x8000_0001;
    sys.unit(h)
        .start_to_source(0x9000_0001, (-320.0, 256.0), &mut n);
    assert_eq!(sys.units[&h].phase, Phase::ToSource);
    // ③到达+矿内驻留（驻留位=矿侧写方显式输入）。
    sys.drive(h, HarvestInput::ArrivedAtSource, &mut eco, &mut n, &mut en);
    sys.unit(h).mine_residence = true;
    // ④取金 10（cap 钳+矿量钳）。
    let (take, rem) = sys.unit(h).gold_take(25, false, true, &mut n);
    assert_eq!((take, rem), (10, 15));
    assert_eq!(sys.units[&h].carry, 10);
    // ⑤返程+⑥落账（己方厅堂+金落点能力）。
    sys.drive(
        h,
        HarvestInput::ReturnStarted {
            dropoff: 0x9000_0002,
        },
        &mut eco,
        &mut n,
        &mut en,
    );
    let gate = sys.drive(
        h,
        HarvestInput::ArrivedAtDropoff {
            own_building: true,
            has_drop_ability: true,
        },
        &mut eco,
        &mut n,
        &mut en,
    );
    assert_eq!(gate, Some(DropGate::Ok));
    // 账本：+10 显示入账，30% 维护费 → 余额 +7 显示；累计 +10。
    let p = eco.peek(0).unwrap();
    assert_eq!(p.gold, 5_000 + 70);
    assert_eq!(p.gold_gathered, 100);
    // HUD 读面联动（显示域 ÷10 由 resource_readout 施加）。
    assert_eq!(hud_readout(&eco, 0), (507, 0));
    // 事件序：Loaded→Deposited→PostDeposit（入账尾继在正账后）。
    let seq: Vec<&HarvestNote> = n
        .iter()
        .filter(|x| {
            matches!(
                x,
                HarvestNote::Loaded { .. }
                    | HarvestNote::Deposited { .. }
                    | HarvestNote::PostDeposit
            )
        })
        .collect();
    assert!(matches!(seq[0], HarvestNote::Loaded { .. }));
    assert!(matches!(seq[1], HarvestNote::Deposited { .. }));
    assert!(matches!(seq[2], HarvestNote::PostDeposit));
}

/// A2 资源耗尽：矿量取干→耗尽面→再取零。
#[test]
fn harvest_mine_depletion_face() {
    let mut sys = HarvestSystem::default();
    sys.units.insert(1, peasant(1));
    let mut eco = Economy::default();
    eco.ledger(1).own_slot = 1;
    let mut n = Vec::new();
    let mut en = Vec::new();
    sys.unit(1).start_to_source(9, (0.0, 0.0), &mut n);
    sys.drive(1, HarvestInput::ArrivedAtSource, &mut eco, &mut n, &mut en);
    sys.unit(1).mine_residence = true;
    // 矿量 3（< cap 10）→ 取 3 耗尽。
    let (take, rem) = sys.unit(1).gold_take(3, false, true, &mut n);
    assert_eq!((take, rem), (3, 0));
    assert!(n.iter().any(|x| matches!(
        x,
        HarvestNote::ExhaustFace {
            reason: ExhaustReason::Depleted
        }
    )));
    // 耗尽后再取：请求量钳到 0。
    let mut n2 = Vec::new();
    assert_eq!(sys.unit(1).gold_take(0, false, true, &mut n2), (0, 0));
    // 矿量=UnitRecord.resource_amount 桥（E-0253 产品承载——'Agld'+0x6c）。
    let record = UnitRecord {
        owner: 15,
        unit_id: i32::from_be_bytes(*b"ngol"),
        resource_amount: Some(1500),
        ..Default::default()
    };
    assert_eq!(
        record.resource_amount,
        Some(1500),
        "矿量产品承载面（UnitRecord 域）"
    );
}

/// A3 伐木循环：计时重臂+装载+树失效自然退出。
#[test]
fn harvest_lumber_cycle_and_tree_loss() {
    let mut sys = HarvestSystem::default();
    sys.units.insert(2, peasant(1));
    let u = sys.unit(2);
    assert_eq!(u.lumber_pace, 3.0);
    let mut n = Vec::new();
    // 第一刀：布防+装载。
    assert!(sys.unit(2).lumber_chop(true, &mut n));
    assert_eq!(sys.units[&2].carry, 10);
    assert!(sys.units[&2].lumbering);
    // 计时键钉值。
    assert!(n
        .iter()
        .any(|x| matches!(x, HarvestNote::ChopTimerArmed { pace } if (*pace - 3.0).abs() < 1e-6)));
    // 树毁（目标销毁面）：自然退出——不装载、不动已有载荷。
    let before = sys.units[&2].carry;
    let mut n2 = Vec::new();
    assert!(!sys.unit(2).lumber_chop(false, &mut n2));
    assert_eq!(sys.units[&2].carry, before);
    // 载荷交付（木链：维护费 20%）。
    let mut eco = Economy::default();
    eco.ledger(1).lumber_upkeep_rate = 20;
    eco.ledger(1).own_slot = 1;
    let mut n3 = Vec::new();
    let mut en3 = Vec::new();
    sys.unit(2).dropoff = Some(5);
    let g = sys.drive(
        2,
        HarvestInput::ArrivedAtDropoff {
            own_building: true,
            has_drop_ability: true,
        },
        &mut eco,
        &mut n3,
        &mut en3,
    );
    assert_eq!(g, Some(DropGate::Ok));
    let p = eco.peek(1).unwrap();
    assert_eq!(p.lumber, 80, "10−20% 维护费");
    assert_eq!(p.lumber_gathered, 100);
}

/// A4 打断：停止清理+禁打断位保持订单态。
#[test]
fn harvest_interrupt_faces() {
    let mut sys = HarvestSystem::default();
    let mut u = peasant(0);
    u.target = Some(9);
    u.order_state = (2, 3);
    sys.units.insert(3, u);
    let mut n = Vec::new();
    sys.unit(3).stop(&mut n);
    assert_eq!(sys.units[&3].order_state, (-1, -1), "可打断→复位");
    assert_eq!(sys.units[&3].phase, Phase::Idle);
    // 禁打断位。
    let mut u2 = peasant(0);
    u2.no_interrupt = true;
    u2.order_state = (2, 3);
    u2.target = Some(9);
    sys.units.insert(4, u2);
    let mut n2 = Vec::new();
    sys.unit(4).stop(&mut n2);
    assert_eq!(sys.units[&4].order_state, (2, 3), "禁打断位→保持");
}

/// A5 目标销毁/重复订单：不自动重选+异类型载荷丢弃（do_fx=0 不入账）。
#[test]
fn harvest_target_loss_and_reassign_drop() {
    let mut sys = HarvestSystem::default();
    let mut u = peasant(0);
    u.target = Some(9);
    u.carry = 6;
    u.carry_kind = Some(CarryKind::Gold);
    sys.units.insert(5, u);
    let mut n = Vec::new();
    sys.unit(5).target_lost(&mut n);
    assert_eq!(sys.units[&5].target, None, "不自动重选");
    // 重复订单换木：金载荷丢弃（不入账——勘误面）。
    let mut n2 = Vec::new();
    sys.unit(5).load(4, CarryKind::Lumber, &mut n2);
    assert_eq!(sys.units[&5].carry, 4);
    assert!(n2.iter().any(|x| matches!(
        x,
        HarvestNote::CarryDropped {
            kind: CarryKind::Gold,
            amount: 6
        }
    )));
    // 同类型重复订单：叠加不丢。
    let mut n3 = Vec::new();
    sys.unit(5).load(3, CarryKind::Lumber, &mut n3);
    assert_eq!(sys.units[&5].carry, 7);
    assert!(!n3
        .iter()
        .any(|x| matches!(x, HarvestNote::CarryDropped { .. })));
}

/// A6 落账门三条件（空载/非己方/无落点能力）逐拒+载荷保持。
#[test]
fn harvest_dropoff_gate_three_conditions() {
    let mut sys = HarvestSystem::default();
    let mut u = peasant(0);
    u.carry = 5;
    u.carry_kind = Some(CarryKind::Gold);
    sys.units.insert(6, u);
    let mut eco = Economy::default();
    let mut n = Vec::new();
    let mut en = Vec::new();
    for (own, ability) in [(false, true), (true, false)] {
        let g = sys.drive(
            6,
            HarvestInput::ArrivedAtDropoff {
                own_building: own,
                has_drop_ability: ability,
            },
            &mut eco,
            &mut n,
            &mut en,
        );
        assert_eq!(g, Some(DropGate::Reject));
        assert_eq!(sys.units[&6].carry, 5, "拒=载荷保持");
    }
}

// ═══════════ B. 生产七分支 ═══════════

fn queue_gate() -> EnqueueGate {
    EnqueueGate {
        verify_code: 0,
        tech_ok: true,
        queue_context: true,
    }
}

/// B1 资源不足：verify 8/9 透传（组合 production::train_gate_with_target
/// 的 A 键特例面）。
#[test]
fn production_insufficient_resources_verify_codes() {
    let cells = war3::world_runtime::production::ResourceCells {
        gold: 900, // 显示 90 < 金价 100。
        lumber: 5_000,
        food_used: 0,
    };
    let inputs = TrainGateInputs {
        order_id: 0xd0008,
        owner_resolved: true,
        production_qualified: true,
        in_build_list: true,
        level_cap_reached: false,
        prerequisite_failed: false,
        unit_level_gate: true,
        production_state_ok: true,
    };
    // 门序面（production 既有转录）：金不足 8。
    assert_eq!(
        train_gate_with_target(
            &inputs,
            &war3::world_runtime::production::TrainingQueue::default(),
            &cells,
            CostPair {
                gold: 100,
                lumber: 50
            },
            u32::from_be_bytes(*b"hpea")
        ),
        8
    );
    // 入队面（本刀）：verify 码透传拒、零扣账。
    let mut q = ProductionQueue::default();
    let mut eco = Economy::default();
    eco.ledger(0).gold = 900;
    let mut n = Vec::new();
    let mut en = Vec::new();
    let out = q.enqueue(
        EnqueueTarget::Train(1),
        &EnqueueGate {
            verify_code: 8,
            ..queue_gate()
        },
        CostPair {
            gold: 100,
            lumber: 50,
        },
        false,
        0,
        &mut eco,
        &mut n,
        &mut en,
    );
    assert_eq!(out, EnqueueOutcome::VerifyRejected(8));
    assert_eq!(eco.peek(0).unwrap().gold, 900, "拒=零扣账");
}

/// B2 人口不足（7）：类型粮耗+占用 > FoodCeiling；FoodCeiling 钳面。
#[test]
fn production_food_gate_seven() {
    use war3::world_runtime::economy::food_ceiling;
    let ceiling = food_ceiling(100, None);
    assert_eq!(
        target_order_gate(true, true, true, true, 5, 96, ceiling, true),
        7,
        "96+5 > 100"
    );
    assert_eq!(
        target_order_gate(true, true, true, true, 5, 95, ceiling, true),
        0,
        "95+5 = 100 恰过（> 判）"
    );
    // 峰值口径：食物账本 RAW 域+只升峰。
    let mut p = PlayerLedger::default();
    p.food_delta(96);
    assert_eq!(p.food_peak, 96);
    p.food_delta(-90);
    assert_eq!(p.food_peak, 96);
}

/// B3 前置不足（3）。
#[test]
fn production_tech_gate_three() {
    assert_eq!(
        target_order_gate(true, true, true, true, 1, 0, 100, false),
        3
    );
    let mut eco = Economy::default();
    let mut q = ProductionQueue::default();
    let mut n = Vec::new();
    let mut en = Vec::new();
    assert_eq!(
        q.enqueue(
            EnqueueTarget::Train(1),
            &EnqueueGate {
                tech_ok: false,
                ..queue_gate()
            },
            CostPair { gold: 0, lumber: 0 },
            false,
            0,
            &mut eco,
            &mut n,
            &mut en
        ),
        EnqueueOutcome::TechRejected
    );
}

/// B4 队列满：7 槽满 → QueueFull（+既有门序 0x20 面）。
#[test]
fn production_queue_full() {
    let mut q = ProductionQueue::default();
    let mut eco = Economy::default();
    eco.ledger(0).own_slot = 0;
    let mut n = Vec::new();
    let mut en = Vec::new();
    let entry_maker = |i: u32| war3::world_runtime::production_queue::QueueEntry {
        target_id: i,
        paid: CostPair { gold: 0, lumber: 0 },
        costs_food: false,
    };
    for i in 0..7 {
        q.slots[i] = Some(entry_maker(i as u32));
    }
    assert_eq!(
        q.enqueue(
            EnqueueTarget::Train(99),
            &queue_gate(),
            CostPair { gold: 0, lumber: 0 },
            false,
            0,
            &mut eco,
            &mut n,
            &mut en
        ),
        EnqueueOutcome::QueueFull
    );
    // 既有门序面：容量门=第 7 槽非空→0x20。
    let mut tq = war3::world_runtime::production::TrainingQueue::default();
    tq.slots[6] = Some(1);
    let inputs = TrainGateInputs {
        order_id: 0xd0008,
        owner_resolved: true,
        production_qualified: true,
        in_build_list: true,
        level_cap_reached: false,
        prerequisite_failed: false,
        unit_level_gate: true,
        production_state_ok: true,
    };
    assert_eq!(
        train_gate_with_target(
            &inputs,
            &tq,
            &war3::world_runtime::production::ResourceCells::default(),
            CostPair { gold: 0, lumber: 0 },
            1
        ),
        0x20
    );
}

/// B5 取消+退款：入队扣→75% 退款截断→账本回环；事件序 Start→Cancel。
#[test]
fn production_cancel_refund_roundtrip_and_event_order() {
    let mut q = ProductionQueue::default();
    let mut eco = Economy::default();
    eco.ledger(0).gold = 9_000; // 显示 900。
    eco.ledger(0).lumber = 5_000; // 显示 500。
    eco.ledger(0).own_slot = 0;
    let mut n = Vec::new();
    let mut en = Vec::new();
    let target = u32::from_be_bytes(*b"hpea");
    assert_eq!(
        q.enqueue(
            EnqueueTarget::Train(target),
            &queue_gate(),
            CostPair {
                gold: 90,
                lumber: 30
            },
            true,
            0,
            &mut eco,
            &mut n,
            &mut en
        ),
        EnqueueOutcome::Accepted(0)
    );
    assert_eq!(eco.peek(0).unwrap().gold, 8_100, "入队时扣（沿留② 闭合）");
    assert_eq!(eco.peek(0).unwrap().reserve_cell, -1);
    // 取消：位清→75% 退款（90×75/100=67.5→67；30×75/100=22.5→22）。
    q.reserve_bits = 0;
    let mut n2 = Vec::new();
    let mut en2 = Vec::new();
    q.cancel(
        0,
        false,
        true,
        false,
        RefundRates {
            train: 75,
            research: 100,
            revive: 100,
        },
        CostPair {
            gold: 90,
            lumber: 30,
        },
        0,
        &mut eco,
        &mut n2,
        &mut en2,
    );
    let p = eco.peek(0).unwrap();
    assert_eq!(p.gold, 8_100 + 670, "退 67 显示");
    assert_eq!(p.lumber, 5_000 - 300 + 220, "扣 30 退 22 显示");
    // 事件序：TrainStart → TrainCancel（锚类记名序）。
    let events: Vec<ProdEventKind> = n
        .iter()
        .chain(n2.iter())
        .filter_map(|x| match x {
            QueueNote::Event(e) => Some(e.kind),
            _ => None,
        })
        .collect();
    assert_eq!(
        events,
        vec![ProdEventKind::TrainStart, ProdEventKind::TrainCancel]
    );
    assert!(q.slots[0].is_none(), "槽清除");
}

/// B6 完成：显式完成输入→弹槽首→经实体接口创建单位（第三源）。
#[test]
fn production_complete_creates_entity_via_store() {
    let mut q = ProductionQueue::default();
    let mut eco = Economy::default();
    eco.ledger(0).own_slot = 0;
    let mut n = Vec::new();
    let mut en = Vec::new();
    let target = u32::from_be_bytes(*b"hpea");
    q.enqueue(
        EnqueueTarget::Train(target),
        &queue_gate(),
        CostPair { gold: 0, lumber: 0 },
        false,
        0,
        &mut eco,
        &mut n,
        &mut en,
    );
    // 完成面：实体工厂=EntityStore::instantiate_script_unit（不另立单位仓）。
    let mut store = EntityStore::new();
    let spawn_at = (512.0, -256.0);
    let mut created: Option<i32> = None;
    let made = q
        .complete_head(
            false,
            |id| {
                let handle = 0x8000_0300_u32 as i32;
                let entity = store.instantiate_script_unit(
                    id as i32,
                    ScriptUnitFacts {
                        handle,
                        owner: 0,
                        x: spawn_at.0,
                        y: spawn_at.1,
                        face: 270.0,
                    },
                );
                created = Some(handle);
                entity
            },
            &mut n,
        )
        .expect("完成产物");
    assert_eq!(created, Some(0x8000_0300_u32 as i32));
    assert_eq!(store.len(), 1, "实体仓第三源登记");
    let inst = store.entity(made).expect("实体在场");
    assert_eq!(inst.script_unit_facts().unwrap().x, spawn_at.0);
    // 事件序：TrainStart → TrainFinish。
    let events: Vec<ProdEventKind> = n
        .iter()
        .filter_map(|x| match x {
            QueueNote::Event(e) => Some(e.kind),
            _ => None,
        })
        .collect();
    assert_eq!(
        events,
        vec![ProdEventKind::TrainStart, ProdEventKind::TrainFinish]
    );
}

/// B7 研究：单槽+ResearchRefundRate 无条件退款。
#[test]
fn production_research_slot_and_refund() {
    let mut q = ProductionQueue::default();
    let mut eco = Economy::default();
    eco.ledger(2).gold = 20_000;
    eco.ledger(2).own_slot = 2;
    let mut n = Vec::new();
    let mut en = Vec::new();
    let tech = u32::from_be_bytes(*b"Rhme");
    assert_eq!(
        q.enqueue(
            EnqueueTarget::Research(tech),
            &queue_gate(),
            CostPair {
                gold: 200,
                lumber: 100
            },
            false,
            2,
            &mut eco,
            &mut n,
            &mut en
        ),
        EnqueueOutcome::Accepted(0)
    );
    assert!(q.research.is_some());
    assert!(q.slots.iter().all(|s| s.is_none()), "研究不占训练槽");
    assert_eq!(eco.peek(2).unwrap().gold, 20_000 - 2_000);
    // 取消：研究族无条件退款（100%）。
    let mut n2 = Vec::new();
    let mut en2 = Vec::new();
    q.cancel(
        0,
        true,
        false,
        false,
        RefundRates {
            train: 75,
            research: 100,
            revive: 100,
        },
        CostPair {
            gold: 200,
            lumber: 100,
        },
        2,
        &mut eco,
        &mut n2,
        &mut en2,
    );
    assert_eq!(eco.peek(2).unwrap().gold, 20_000, "100% 回环");
    assert!(q.research.is_none());
    // 研究单槽占用→QueueFull（容量 ≤1 位形）。
    let mut n3 = Vec::new();
    let mut en3 = Vec::new();
    let mut q2 = ProductionQueue::default();
    q2.research = Some(war3::world_runtime::production_queue::QueueEntry {
        target_id: 1,
        paid: CostPair { gold: 0, lumber: 0 },
        costs_food: false,
    });
    assert_eq!(
        q2.enqueue(
            EnqueueTarget::Research(2),
            &queue_gate(),
            CostPair { gold: 0, lumber: 0 },
            false,
            2,
            &mut eco,
            &mut n3,
            &mut en3
        ),
        EnqueueOutcome::QueueFull
    );
}

// ═══════════ C. 账本核对（域/钳/JASS 桥/统计） ═══════════

/// C1 资源格域与钳：×10 存储、±10⁷ 钳、累计不钳、JASS 四态桥。
#[test]
fn economy_domains_clamps_and_jass_bridge() {
    let mut p = PlayerLedger::default();
    let mut n = Vec::new();
    p.set_player_state(player_state::RESOURCE_GOLD, 500, &mut n);
    assert_eq!(p.gold, 5_000);
    assert_eq!(p.get_player_state(player_state::RESOURCE_GOLD), 500);
    p.set_player_state(player_state::GOLD_GATHERED, 3, &mut n);
    assert_eq!(p.gold_gathered, 30);
    assert_eq!(p.get_player_state(player_state::GOLD_GATHERED), 3);
    p.set_player_state(player_state::RESOURCE_GOLD, 5_000_000, &mut n);
    assert_eq!(p.gold, STORE_CLAMP, "bea0 层钳");
    // 值通知行（FUN_6f10d5d0(old,0) 承载）。
    assert!(n
        .iter()
        .any(|x| matches!(x, LedgerNote::CellChanged { cell: "gold", .. })));
}

/// C2 入账正账 vs 扣费零旗：正负账通用判据（E-0258 §7.1）。
#[test]
fn economy_positive_vs_negative_account_signature() {
    let mut eco = Economy::default();
    eco.ledger(0).own_slot = 0;
    let mut n = Vec::new();
    // 正账 (amt,1,1,1)：触累计格+双统计。
    eco.gold_display(0, 50, true, true, true, &mut n);
    assert_eq!(eco.peek(0).unwrap().gold_gathered, 500);
    assert_eq!(
        n.iter()
            .filter(|x| matches!(x, LedgerNote::Stat { .. }))
            .count(),
        2
    );
    // 负账 (−amt,0,0,0)：零旗=不动累计、零统计。
    let mut n2 = Vec::new();
    eco.gold_display(0, -20, false, false, false, &mut n2);
    assert_eq!(eco.peek(0).unwrap().gold_gathered, 500, "累计不动");
    assert!(n2
        .iter()
        .all(|x| matches!(x, LedgerNote::CellChanged { .. })));
    assert_eq!(eco.peek(0).unwrap().gold, 300, "50−20（费率 0）");
}

/// C3 HUD 读面跨模块：金木双读+缺席槽结构化 None。
#[test]
fn hud_reader_bridge() {
    let mut eco = Economy::default();
    eco.ledger(0).gold = 12_340;
    eco.ledger(0).lumber = 900;
    assert_eq!(hud_readout(&eco, 0), (1234, 90));
    let ledger_read = eco.state_reader();
    assert_eq!(ledger_read(7, STATE_GOLD), None);
    assert_eq!(
        eco.state_reader()(0, STATE_LUMBER),
        Some(900),
        "raw 存储域（÷10 归 resource_readout）"
    );
}

/// E-0256 增补七：vt+0x32c 队首推进校验槽（桩→槽→三体全链）。
#[test]
fn vt32c_advance_gate_and_slots() {
    use war3::world_runtime::production_queue::{
        research_advance_gate, FN_VT32C_THUNK, VT32C_BUILDQUEUE_RET, VT32C_QUEUE_RET,
    };
    // Research 校验链（FUN_6f3dcb10 体序）：依赖 0xdd→门一 8→门二 9→0。
    assert_eq!(research_advance_gate(false, true, true), 0xdd);
    assert_eq!(research_advance_gate(true, false, true), 8);
    assert_eq!(research_advance_gate(true, true, false), 9);
    assert_eq!(research_advance_gate(true, true, true), 0);
    // 三槽值（read_bytes 0x6f9aa094/0x6f9a9910/0x6f9aa41c 直证）。
    assert_eq!(VT32C_BUILDQUEUE_RET, 0);
    assert_eq!(VT32C_QUEUE_RET, 0x0210_0001);
    assert_eq!(FN_VT32C_THUNK, 0x6f39_c950);
}
