use super::*;

fn unit() -> HarvestUnit {
    HarvestUnit {
        owner: 0,
        gold_cap: 10,
        lumber_cap: 10,
        lumber_pace: 3.5,
        lumber_per_chop: 10,
        ..HarvestUnit::default()
    }
}

fn new_eco() -> Economy {
    Economy::default()
}

#[test]
fn accept_gate_code_table() {
    // FUN_6f3e8220 返码四态+0xd0003 直拒。
    assert_eq!(accept_order(0xd0003, true, true), 0xdd);
    assert_eq!(accept_order(0xd0006, true, true), 0x2d);
    assert_eq!(accept_order(0xd0006, true, false), 0x2c);
    assert_eq!(accept_order(0xd0006, false, true), 0x63);
    assert_eq!(accept_order(0xd0006, false, false), 0xdd);
    // 类型门：能力缺→0xdd；过→游戏类型门透传。
    assert_eq!(type_gate(false, true), 0xdd);
    assert_eq!(type_gate(true, false), 0);
    assert_eq!(type_gate(true, true), 1);
}

#[test]
fn load_single_cell_stacking_and_cap() {
    // 单格模型：同型叠加、cap 钳位、异型丢弃（勘误面）。
    let mut u = unit();
    let mut n = Vec::new();
    assert!(!u.load(6, CarryKind::Gold, &mut n), "6<10 未满");
    assert_eq!(u.carry, 6);
    let full = u.load(9, CarryKind::Gold, &mut n);
    assert!(full, "6+9>10 → 满");
    assert_eq!(u.carry, 10, "钳到 cap");
    // 0 装载短路。
    assert!(!u.load(0, CarryKind::Gold, &mut n));
    // 异类型：先丢弃（无入账）。
    let mut n = Vec::new();
    u.load(4, CarryKind::Lumber, &mut n);
    assert!(n.iter().any(|x| matches!(
        x,
        HarvestNote::CarryDropped {
            kind: CarryKind::Gold,
            amount: 10
        }
    )));
    assert_eq!(u.carry, 4);
    assert_eq!(u.carry_kind, Some(CarryKind::Lumber));
}

#[test]
fn gold_take_double_clamp_and_exhaustion() {
    // 两道钳位：请求量=min(cap,矿量)；装载再钳 cap。
    let mut u = unit();
    u.mine_residence = true;
    u.target = Some(1);
    let mut n = Vec::new();
    // 矿量 5 < cap 10 → 取 5。
    let (take, rem) = u.gold_take(5, false, true, &mut n);
    assert_eq!((take, rem), (5, 0));
    assert_eq!(u.carry, 5);
    assert!(n.iter().any(|x| matches!(
        x,
        HarvestNote::ExhaustFace {
            reason: ExhaustReason::Depleted
        }
    )));
    // 矿量 100 > cap 10 → 取 10（cap 钳）。
    let mut u2 = unit();
    u2.mine_residence = true;
    u2.target = Some(1);
    let mut n2 = Vec::new();
    let (take, rem) = u2.gold_take(100, false, true, &mut n2);
    assert_eq!((take, rem), (10, 90));
    assert!(n2.iter().any(|x| matches!(
        x,
        HarvestNote::ExhaustFace {
            reason: ExhaustReason::RhythmMismatch
        }
    )));
    // 矿内驻留门：未驻留零取。
    let mut u3 = unit();
    let mut n3 = Vec::new();
    assert_eq!(u3.gold_take(50, false, true, &mut n3), (0, 50));
    // 单位化旗→请求量 1。
    let mut u4 = unit();
    u4.mine_residence = true;
    u4.target = Some(1);
    let mut n4 = Vec::new();
    assert_eq!(u4.gold_take(50, true, true, &mut n4).0, 1);
}

#[test]
fn lumber_chop_pace_clamp_and_tree_invalid_natural_exit() {
    let mut u = unit();
    u.lumber_pace = 0.001; // 硬钳到 0.01。
    let mut n = Vec::new();
    assert!(u.lumber_chop(true, &mut n));
    assert!(n
        .iter()
        .any(|x| matches!(x, HarvestNote::ChopTimerArmed { pace } if (pace - 0.01).abs() < 1e-9)));
    assert_eq!(u.carry, 10);
    assert!(u.lumbering, "bit14 伐木位");
    // 树失效：自然退出（不装载、提示 0x10）。
    let mut n2 = Vec::new();
    let before = u.carry;
    assert!(!u.lumber_chop(false, &mut n2));
    assert_eq!(u.carry, before, "树失效不装载");
    assert!(n2
        .iter()
        .any(|x| matches!(x, HarvestNote::Prompt { id: 0x10 })));
}

#[test]
fn full_cycle_gold_deposit_and_ledger() {
    // 单次循环：受理→前往→驻留取金→返程→落账入账（正账全开）。
    let mut sys = HarvestSystem::default();
    let mut u = unit();
    u.owner = 2;
    sys.units.insert(7, u);
    let mut eco = new_eco();
    eco.ledger(2).own_slot = 2;
    let mut n = Vec::new();
    let mut en = Vec::new();
    // ②起步。
    sys.unit(7).start_to_source(0x9001, (-320.0, 256.0), &mut n);
    assert_eq!(sys.units[&7].phase, Phase::ToSource);
    assert!(sys.units[&7].subscribed.contains(&SUBSCRIBE_GOLD_START[0]));
    // ③到达+驻留。
    sys.drive(7, HarvestInput::ArrivedAtSource, &mut eco, &mut n, &mut en);
    sys.unit(7).mine_residence = true;
    // ④取金 8。
    let (take, rem) = sys.unit(7).gold_take(8, false, true, &mut n);
    assert_eq!((take, rem), (8, 0));
    // ⑤返程。
    sys.drive(
        7,
        HarvestInput::ReturnStarted { dropoff: 0x2001 },
        &mut eco,
        &mut n,
        &mut en,
    );
    // ⑥落账（己方+有金落点能力）。
    let gate = sys.drive(
        7,
        HarvestInput::ArrivedAtDropoff {
            own_building: true,
            has_drop_ability: true,
        },
        &mut eco,
        &mut n,
        &mut en,
    );
    assert_eq!(gate, Some(DropGate::Ok));
    assert_eq!(sys.units[&7].carry, 0, "清 carry");
    let p = eco.peek(2).unwrap();
    assert_eq!(p.gold, 80, "入账 +8 显示（×10 存储）");
    assert_eq!(p.gold_gathered, 80, "累计 +8");
    assert!(n.iter().any(|x| matches!(x, HarvestNote::PostDeposit)));
    assert!(n.iter().any(|x| matches!(
        x,
        HarvestNote::Deposited {
            kind: CarryKind::Gold,
            amount: 8
        }
    )));
}

#[test]
fn dropoff_gate_rejects_and_resets() {
    // 三条件逐拒：空载/非己方/无落点能力 → 0xdd+复位+退订/重订阅。
    let mut sys = HarvestSystem::default();
    sys.units.insert(7, unit());
    let mut eco = new_eco();
    let mut n = Vec::new();
    let mut en = Vec::new();
    // 空载拒。
    let g = sys.drive(
        7,
        HarvestInput::ArrivedAtDropoff {
            own_building: true,
            has_drop_ability: true,
        },
        &mut eco,
        &mut n,
        &mut en,
    );
    assert_eq!(g, Some(DropGate::Reject));
    assert_eq!(sys.units[&7].order_state, (-1, -1), "订单态复位");
    assert!(!sys.units[&7].subscribed.contains(&0xd0150), "退订 0xd0150");
    assert!(sys.units[&7].subscribed.contains(&0xd0186), "重订阅落账键");
    // 非己方建筑拒。
    let mut u = unit();
    u.carry = 5;
    u.carry_kind = Some(CarryKind::Gold);
    sys.units.insert(8, u);
    let g = sys.drive(
        8,
        HarvestInput::ArrivedAtDropoff {
            own_building: false,
            has_drop_ability: true,
        },
        &mut eco,
        &mut n,
        &mut en,
    );
    assert_eq!(g, Some(DropGate::Reject));
    assert_eq!(sys.units[&8].carry, 5, "拒=不清载荷");
    // 无落点能力拒。
    sys.unit(8).dropoff = Some(0x2001);
    let g = sys.drive(
        8,
        HarvestInput::ArrivedAtDropoff {
            own_building: true,
            has_drop_ability: false,
        },
        &mut eco,
        &mut n,
        &mut en,
    );
    assert_eq!(g, Some(DropGate::Reject));
}

#[test]
fn stop_interrupt_and_no_interrupt_bit() {
    let mut sys = HarvestSystem::default();
    let mut u = unit();
    u.target = Some(1);
    u.order_state = (3, 4);
    sys.units.insert(7, u);
    let mut n = Vec::new();
    sys.units.get_mut(&7).unwrap().stop(&mut n);
    let u = &sys.units[&7];
    assert_eq!(u.order_state, (-1, -1), "可打断→复位");
    assert!(!u.subscribed.contains(&0xd0166), "退订四键");
    assert!(u.subscribed.contains(&0xd0191), "有目标→重订阅");
    // 禁打断位：不复位订单态。
    let mut u2 = unit();
    u2.target = None;
    u2.no_interrupt = true;
    u2.order_state = (3, 4);
    u2.target_pos = (12.0, 34.0);
    sys.units.insert(9, u2);
    let mut n2 = Vec::new();
    sys.units.get_mut(&9).unwrap().stop(&mut n2);
    let u2 = &sys.units[&9];
    assert_eq!(u2.order_state, (3, 4), "禁打断位→订单态保持");
    assert!(n2
        .iter()
        .any(|x| matches!(x, HarvestNote::ReturnOrderPushed)));
    assert!(n2
        .iter()
        .any(|x| matches!(x, HarvestNote::EventPushed { key: KEY_RETURN_PUSH, pos } if *pos == (12.0, 34.0))));
}

#[test]
fn target_lost_no_auto_retarget_and_reassign_drop() {
    let mut u = unit();
    u.target = Some(1);
    u.carry = 5;
    u.carry_kind = Some(CarryKind::Gold);
    let mut n = Vec::new();
    u.target_lost(&mut n);
    assert_eq!(u.target, None, "不自动重选");
    assert_eq!(u.order_state, (-1, -1));
    // 重复订单/换类型：载荷丢弃面（do_fx=0 路径——load 内清）。
    let mut n = Vec::new();
    u.load(3, CarryKind::Lumber, &mut n);
    assert_eq!(u.carry, 3, "旧金载荷被丢弃后装木");
    assert!(n.iter().any(|x| matches!(
        x,
        HarvestNote::CarryDropped {
            kind: CarryKind::Gold,
            amount: 5
        }
    )));
}

#[test]
fn lumber_deposit_with_upkeep_via_economy() {
    // 木入账走 db50(amt,1,1,1)：维护费+累计格联动（Economy 全链）。
    let mut u = unit();
    u.owner = 1;
    u.carry = 10;
    u.carry_kind = Some(CarryKind::Lumber);
    let mut eco = new_eco();
    eco.ledger(1).lumber_upkeep_rate = 25;
    eco.ledger(1).own_slot = 1;
    let mut n = Vec::new();
    let mut en = Vec::new();
    u.deposit(&mut eco, false, true, &mut n, &mut en);
    let p = eco.peek(1).unwrap();
    assert_eq!(p.lumber, 75, "10−25% 维护费");
    assert_eq!(p.lumber_gathered, 100);
    assert_eq!(u.carry, 0);
    // do_fx=0：不入账（勘误面——载荷丢弃）。
    let mut u2 = unit();
    u2.carry = 7;
    u2.carry_kind = Some(CarryKind::Gold);
    let mut eco2 = new_eco();
    let mut n2 = Vec::new();
    let mut en2 = Vec::new();
    u2.deposit(&mut eco2, false, false, &mut n2, &mut en2);
    assert_eq!(u2.carry, 0);
    assert_eq!(eco2.peek(0).map(|p| p.gold).unwrap_or(0), 0, "不入账");
    assert!(!n2
        .iter()
        .any(|x| matches!(x, HarvestNote::Deposited { .. })));
}
