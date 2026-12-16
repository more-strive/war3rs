//! E-0310 增补二/三/四（S7–S16）验收：订单运行期表、20 名变体、追击/引导/效果核、
//! 订单与技能取值器、多盾与节流门（SPELL-CLOSURE-W 纯消费写码窗，2026-12-03；
//! 零 REA job、零 War3.exe 启动/attach）。
//!
//! 证据＝`docs/evidence/e0310.md` 消费注记二，及四份汇总：
//! `e0310-e0309-e0308-e0247-closure.txt` §Q1（1077/1077）、
//! `e0310-us1-us2-us4-{static,emu}.txt`（81/81、51/51）、
//! `e0256-e0310-prod-order-{static,emu}.txt`（158/158、78 向量/83 断言）。
//!
//! 四层对拍：
//! 1. **运行期表**（S7）：TS 哈希位型、`RegisterOrder` 首注册胜、33 处已知旗标站点；
//! 2. **两核与 20 变体**（S8/S9）：逐位路由与「已下发但返 false」等真字节返回值；
//! 3. **施法子链**（S10–S13）：追击三态、Phase3 `0.001f` 分岔、`vt+0x394` 门 vs
//!    `vt+0x3c0` 四路派发、IEEE-754 严格 `>0.01f` 重排；
//! 4. **桥面**（S9/S14/S15）：20 名变体与 11 名取值器的 JASS 分发实跑。

#![allow(dead_code)]

use war3::jass::slot_kind;
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::TickExecCore;
use war3::world_runtime::spell::channel::{
    apply_interrupt, blizzard_ai_autostop, blizzard_stop, flame_strike_finish, follow_through,
    on_channel, on_end_cast, on_interrupt, phase3_action, ChannelAction, Phase3Action,
    CHANNEL_CLASS_VTS,
};
use war3::world_runtime::spell::chase::{
    finish_or_rechase, plan_start_cast_chase, recovery_dispatch, validate_in_range, ChasePush,
    ChaseTarget, RangeCheck, ABIL_FLAG_RECHASE, FLT_MAX_TURN_ONLY_RANGE, ORDER_CHASE_POINT,
    ORDER_CHASE_WIDGET, ORDER_RECOVERY_A, ORDER_RECOVERY_B,
};
use war3::world_runtime::spell::command_bar::{
    install_known_flags, ts_hash4, CommandBar, ORDER_FLAG_BUILDING, ORDER_FLAG_POINT,
    ORDER_FLAG_SPECIAL_POINT,
};
use war3::world_runtime::spell::effect::{
    can_commit_effect, dispatch_simple_spell, dispatch_slot, holy_bolt_apply, target_kind_entry,
    EffectOp, SpellTarget, DEATH_COIL_TABLE, HOLY_BOLT_TABLE, REPRESENTATIVE_SPELLS,
    VT_394_CAN_COMMIT_EFFECT,
};
use war3::world_runtime::spell::order_getters::{
    get_order_point_loc, get_order_point_x, get_order_point_y, get_order_target,
    get_order_target_unit, get_ordered_unit, OrderEventCtx, EV_PLAYER_ISSUED_ORDER,
    EV_PLAYER_POINT_ORDER, EV_PLAYER_TARGET_ORDER, EV_UNIT_ISSUED_ORDER, EV_UNIT_POINT_ORDER,
    EV_UNIT_TARGET_ORDER,
};
use war3::world_runtime::spell::orders::OrderTable;
use war3::world_runtime::spell::precast::{reset_cooldown_at, timer_remaining};
use war3::world_runtime::spell::shield::{
    absorb_with_shields, apply_move_target_reset, PathThrottle, ShieldEntry, ShieldHit,
    SPELL_SHIELD_TYPE,
};
use war3::world_runtime::spell::skill::{
    get_learned_skill, get_learned_skill_level, SkillEventCtx, EV_PLAYER_HERO_SKILL,
    EV_UNIT_HERO_SKILL, SKILL_LETTER_MAX,
};

// ===========================================================================
// 0) 脚手架
// ===========================================================================

fn int_s(v: i32) -> Slot {
    Slot {
        kind: slot_kind::INTEGER,
        value: v,
    }
}
fn real_s(v: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}
fn h_s(v: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: v,
    }
}

/// 建核心＋两单位，并装好 348 条订单静态表。
fn core_with_units() -> (TickExecCore, i32, i32) {
    let mut core = TickExecCore::new();
    core.install_order_table();
    let p0 = core.try_call("Player", &[int_s(0)]).expect("Player").value;
    let mut mk = |x: f32| {
        core.try_call(
            "CreateUnit",
            &[
                h_s(p0),
                int_s(war3::world_runtime::spell::data::fourcc("hfoo") as i32),
                real_s(x),
                real_s(0.0),
                real_s(0.0),
            ],
        )
        .expect("CreateUnit")
        .value
    };
    let u1 = mk(100.0);
    let u2 = mk(200.0);
    (core, u1, u2)
}

// ===========================================================================
// 1) S7：CCommandBar 运行期表
// ===========================================================================

#[test]
fn command_bar_runtime_flags_match_true_bytes() {
    // 哈希位型：`move`(0xd0012) 的 Hash4 真字节 0x988bb146、桶位 2。
    assert_eq!(ts_hash4(0xD0012), 0x988B_B146);
    assert_eq!(ts_hash4(0xD0012) & 3, 2);

    let mut bar = CommandBar::default();
    install_known_flags(&mut bar);
    // F3/F4/F5：事实四终值 attack=0x28006、move=6、stop=1、未注册 id=0。
    assert_eq!(bar.get_order_flags(0xD000F), 0x0002_8006);
    assert_eq!(bar.get_order_flags(0xD0012), 6);
    assert_eq!(bar.get_order_flags(0xD0004), 1);
    assert_eq!(bar.get_order_flags(0xD0FFF), 0, "未注册 → 0");
    // 路由位抽查：`F&0x3ff` 后才比位——move=6（bit1+bit2）、entangle=4（仅 bit2）。
    assert_ne!(bar.get_order_flags(0xD0012) & ORDER_FLAG_POINT, 0);
    assert_ne!(bar.get_order_flags(0xD0012) & ORDER_FLAG_SPECIAL_POINT, 0);
    assert_eq!(
        bar.get_order_flags(0xD00B3) & ORDER_FLAG_POINT,
        0,
        "entangle F=0x8000004 无 bit1"
    );
    assert_ne!(bar.get_order_flags(0xD00B3) & ORDER_FLAG_SPECIAL_POINT, 0);
    // bit3（建筑位）在 33 处立即数站里无值（Build 类旗标走 `vt+0xNNN` 站，U-S10）——
    // 用合成注册钉住读取面：旗标原样入表、不位移、不被 `0x3ff` 截断。
    assert_eq!(bar.get_order_flags(0xD0202) & ORDER_FLAG_BUILDING, 0);
    bar.register_order(war3::world_runtime::spell::command_bar::RegisterArgs {
        a0: 0,
        order_id: 0xD0202,
        flags: 0x8,
        a3: 0,
        a4: 0,
        a5: 0,
        a6: 0,
        a7: 0,
        a8: 0,
    });
    assert_ne!(bar.get_order_flags(0xD0202) & ORDER_FLAG_BUILDING, 0);
    // R1j/R1k：90 个 id 连续注册后仍全部可查（桶表扩容后不丢节点）。
    for id in 0xD0100..0xD0100 + 90 {
        bar.register_order(war3::world_runtime::spell::command_bar::RegisterArgs {
            a0: 0,
            order_id: id,
            flags: 0x200,
            a3: 0,
            a4: 0,
            a5: 0,
            a6: 0,
            a7: 0,
            a8: 0,
        });
    }
    for id in 0xD0100..0xD0100 + 90 {
        assert_eq!(bar.get_order_flags(id), 0x200, "扩容后 id {id:#x} 仍可查");
    }
    // R1h：同 id 二次注册 → 订单类型表保持首值（首注册胜）。
    let first = bar.get_order_flags(0xD0012);
    bar.register_order(war3::world_runtime::spell::command_bar::RegisterArgs {
        a0: 9,
        order_id: 0xD0012,
        flags: 0x3000,
        a3: 0,
        a4: 0,
        a5: 0,
        a6: 0,
        a7: 0,
        a8: 0,
    });
    assert_eq!(bar.get_order_flags(0xD0012), first, "首注册胜");
}

// ===========================================================================
// 2) S9：20 名变体经桥实跑
// ===========================================================================

#[test]
fn issue_variants_through_bridge() {
    let (mut core, u1, u2) = core_with_units();
    core.set_literal_strings(&["hbar".to_string(), "move".to_string()]);

    // B：IssueBuildOrder（名形，4 字符 → fourCC 订单 id）→ 真。
    assert_eq!(
        core.try_call(
            "IssueBuildOrder",
            &[h_s(u1), int_s(0), real_s(1234.0), real_s(-567.0)]
        )
        .expect("IssueBuildOrder")
        .value,
        1
    );
    // B2：未知名（非 4 字符且不在表）→ 假、零调用。
    core.set_literal_strings(&["not-an-order".to_string()]);
    assert_eq!(
        core.try_call(
            "IssueBuildOrder",
            &[h_s(u1), int_s(0), real_s(0.0), real_s(0.0)]
        )
        .expect("IssueBuildOrder")
        .value,
        0
    );
    // P：即时点（move 已注册 6 → 有 bit1/bit2 → 走即时点核）→ 真。
    core.set_literal_strings(&["move".to_string()]);
    assert_eq!(
        core.try_call(
            "IssueInstantPointOrder",
            &[h_s(u1), int_s(0), real_s(1.0), real_s(2.0)]
        )
        .expect("IssueInstantPointOrder")
        .value,
        1
    );
    // T：即时目标（目标为单位）→ 真。
    assert_eq!(
        core.try_call("IssueInstantTargetOrder", &[h_s(u1), int_s(0), h_s(u2)])
            .expect("IssueInstantTargetOrder")
            .value,
        1
    );
    // N：中立立即（玩家存在、单位存在）→ 真。
    let p0 = core.try_call("Player", &[int_s(0)]).expect("Player").value;
    assert_eq!(
        core.try_call("IssueNeutralImmediateOrder", &[h_s(p0), h_s(u1), int_s(0)])
            .expect("IssueNeutralImmediateOrder")
            .value,
        1
    );
    // N1：玩家空（越界槽）→ 假。
    assert_eq!(
        core.try_call(
            "IssueNeutralImmediateOrderById",
            &[h_s(99), h_s(u1), int_s(0xD000F)]
        )
        .expect("IssueNeutralImmediateOrderById")
        .value,
        0
    );
    // Q/G：中立点/目标（未注册 id → 已下发但返 0）。
    assert_eq!(
        core.try_call(
            "IssueNeutralPointOrderById",
            &[
                h_s(p0),
                h_s(u1),
                int_s(0x7A65_726F),
                real_s(1.0),
                real_s(2.0)
            ]
        )
        .expect("IssueNeutralPointOrderById")
        .value,
        0,
        "未注册 id（flags=0）已下发但返 false"
    );
    assert_eq!(
        core.try_call(
            "IssueNeutralTargetOrderById",
            &[h_s(p0), h_s(u1), int_s(0xD0004), h_s(u2)]
        )
        .expect("IssueNeutralTargetOrderById")
        .value,
        1,
        "stop(F=1) 走尾段 → 真"
    );

    // 群组族：建组并入两单位。
    let g = core
        .try_call("CreateGroup", &[])
        .expect("CreateGroup")
        .value;
    core.try_call("GroupAddUnit", &[h_s(g), h_s(u1)])
        .expect("GroupAddUnit");
    core.try_call("GroupAddUnit", &[h_s(g), h_s(u2)])
        .expect("GroupAddUnit");
    // I：群组立即 → 每个成员各提交一次。
    assert_eq!(
        core.try_call("GroupImmediateOrderById", &[h_s(g), int_s(0xD000F)])
            .expect("GroupImmediateOrderById")
            .value,
        1
    );
    // PP：群组点（move）。
    assert_eq!(
        core.try_call(
            "GroupPointOrderById",
            &[h_s(g), int_s(0xD0012), real_s(10.0), real_s(20.0)]
        )
        .expect("GroupPointOrderById")
        .value,
        1
    );
    // PP8：定位器空 → 假。
    assert_eq!(
        core.try_call("GroupPointOrderByIdLoc", &[h_s(g), int_s(0xD0012), h_s(0)])
            .expect("GroupPointOrderByIdLoc")
            .value,
        0
    );
    // TT：群组目标（widget 为单位）。
    assert_eq!(
        core.try_call("GroupTargetOrderById", &[h_s(g), int_s(0xD0012), h_s(u2)])
            .expect("GroupTargetOrderById")
            .value,
        1
    );
    // TT1：目标空 → 假。
    assert_eq!(
        core.try_call("GroupTargetOrderById", &[h_s(g), int_s(0xD0012), h_s(0)])
            .expect("GroupTargetOrderById")
            .value,
        0
    );
    // I2：空组 → 假。
    let g2 = core
        .try_call("CreateGroup", &[])
        .expect("CreateGroup")
        .value;
    assert_eq!(
        core.try_call("GroupImmediateOrderById", &[h_s(g2), int_s(0xD000F)])
            .expect("GroupImmediateOrderById")
            .value,
        0
    );

    // 20 名变体全部可被分派（无 Unsupported、无 Unknown）。
    for name in [
        "IssueBuildOrder",
        "IssueBuildOrderById",
        "IssueInstantPointOrder",
        "IssueInstantPointOrderById",
        "IssueInstantTargetOrder",
        "IssueInstantTargetOrderById",
        "IssueNeutralImmediateOrder",
        "IssueNeutralImmediateOrderById",
        "IssueNeutralPointOrder",
        "IssueNeutralPointOrderById",
        "IssueNeutralTargetOrder",
        "IssueNeutralTargetOrderById",
        "GroupImmediateOrder",
        "GroupImmediateOrderById",
        "GroupPointOrder",
        "GroupPointOrderById",
        "GroupPointOrderLoc",
        "GroupPointOrderByIdLoc",
        "GroupTargetOrder",
        "GroupTargetOrderById",
    ] {
        assert!(core.info(name).is_some(), "native 表缺 {name}");
    }
}

// ===========================================================================
// 3) S10–S13：追击 / 引导 / 效果核 / 计时器
// ===========================================================================

#[test]
fn chase_chain_vectors() {
    let w = ChaseTarget::Widget {
        widget: 0x77,
        range: 600.0,
    };
    assert_eq!(
        plan_start_cast_chase(true, w, 9e3, false),
        None,
        "V03 即时直穿"
    );
    assert_eq!(
        plan_start_cast_chase(false, w, 700.0, true),
        Some(ChasePush::Widget {
            order_id: ORDER_CHASE_WIDGET,
            widget: 0x77,
            range: 600.0
        })
    );
    assert_eq!(
        plan_start_cast_chase(false, w, 10.0, false),
        Some(ChasePush::Widget {
            order_id: ORDER_CHASE_WIDGET,
            widget: 0x77,
            range: FLT_MAX_TURN_ONLY_RANGE
        }),
        "V05 只转身"
    );
    let p = ChaseTarget::Point {
        x: 1200.0,
        y: 800.0,
        range: 700.0,
    };
    assert_eq!(
        plan_start_cast_chase(false, p, 900.0, true),
        Some(ChasePush::Point {
            order_id: ORDER_CHASE_POINT,
            x: 1200.0,
            y: 800.0,
            range: 700.0
        })
    );
    // V09–V12：缓冲放行 / 超距置 bit18 / 迷雾与不可移动不置位。
    let base = RangeCheck {
        dist: 700.0,
        base_range: 600.0,
        buffer: 250.0,
        visible: true,
        can_move: true,
    };
    assert!(validate_in_range(base).in_range);
    let far = validate_in_range(RangeCheck {
        dist: 1600.0,
        ..base
    });
    assert!(!far.in_range && far.set_rechase);
    let fog = validate_in_range(RangeCheck {
        dist: 1600.0,
        visible: false,
        ..base
    });
    assert!(!fog.in_range && !fog.set_rechase);
    let root = validate_in_range(RangeCheck {
        dist: 1600.0,
        can_move: false,
        ..base
    });
    assert!(!root.in_range && !root.set_rechase);
    // V13/V14：bit18 重追 + 两条恢复事件；未置位清目标/威胁。
    let plan = finish_or_rechase(0x18000 | ABIL_FLAG_RECHASE, w);
    assert!(plan.rechase.is_some());
    assert_eq!(plan.recovery.len(), 2);
    assert!(!plan.clear_target_and_threat);
    let plan = finish_or_rechase(0x18000, w);
    assert!(plan.rechase.is_none());
    assert!(plan.clear_target_and_threat);
    // 恢复事件分派。
    assert_eq!(recovery_dispatch(ORDER_RECOVERY_A), Some(0x6F41_ADF0));
    assert_eq!(recovery_dispatch(ORDER_RECOVERY_B), Some(0x6F41_A200));
}

#[test]
fn channel_chain_vectors() {
    assert_eq!(phase3_action(0.0), Phase3Action::FinishOnce);
    assert_eq!(
        phase3_action(0.001),
        Phase3Action::FinishOnce,
        "严格大于 0.001"
    );
    assert_eq!(phase3_action(0.001_1), Phase3Action::Channel);
    assert!(on_channel(0).is_empty());
    assert_eq!(
        on_channel(1),
        vec![
            ChannelAction::LockSelf,
            ChannelAction::DisableOtherAbils(1, 1),
            ChannelAction::RefreshUi
        ]
    );
    assert_eq!(follow_through(5.5, 1.25), (5.5, Some(1.25)));
    assert_eq!(follow_through(3.0, 0.0), (3.0, None));
    assert_eq!(
        on_end_cast(),
        vec![
            ChannelAction::UnlockOtherAbils(1, 0),
            ChannelAction::CancelTimer(0x128),
            ChannelAction::BaseOnEndCast
        ]
    );
    assert!(on_interrupt(0x1000).is_some());
    assert_eq!(apply_interrupt(0x1000), 0);
    let s = blizzard_stop(1);
    assert!(!s.cancel_damage_timer, "在飞冲击保留");
    assert!(blizzard_stop(0).cancel_damage_timer);
    assert_eq!(blizzard_ai_autostop(3), Some(0x144));
    assert_eq!(blizzard_ai_autostop(2), None);
    assert!(flame_strike_finish(1));
    assert!(!flame_strike_finish(0));
    // 五个代表引导类槽位表（真字节换算校验：AHbz 0x418 == 0x6f4abf10）。
    assert_eq!(CHANNEL_CLASS_VTS.len(), 5);
    let ahbz = CHANNEL_CLASS_VTS
        .iter()
        .find(|(n, _, _)| *n == "AHbz")
        .unwrap();
    assert!(ahbz.2.contains(&(0x418, 0x6F4A_BF10)));
}

#[test]
fn effect_core_vectors() {
    // V25–V27：提交门。
    assert!(!can_commit_effect(0x100, true, true));
    assert!(!can_commit_effect(0, false, false));
    assert!(can_commit_effect(0, false, true));
    // V28–V31：四路派发（含盾拦截）。
    let d = dispatch_simple_spell(SpellTarget::Unit(0x77), false);
    assert!(d.shield_checked);
    assert_eq!(d.slot, Some(dispatch_slot::UNIT));
    assert_eq!(
        dispatch_simple_spell(SpellTarget::Unit(0x77), true).slot,
        None
    );
    assert_eq!(
        dispatch_simple_spell(SpellTarget::Point(320.0, -140.0), false).slot,
        Some(dispatch_slot::POINT)
    );
    assert_eq!(
        dispatch_simple_spell(SpellTarget::None, false).slot,
        Some(dispatch_slot::NONE)
    );
    // V32/V33：八组目标位表。
    assert_eq!(HOLY_BOLT_TABLE, [1, -1, 1, 0, 0, -1, 0, -1]);
    assert_eq!(DEATH_COIL_TABLE, [-1, 1, 0, 1, -1, 0, -1, 0]);
    assert_eq!(target_kind_entry(&HOLY_BOLT_TABLE, 8), 0);
    // V34–V36：治疗/伤害体（DOTA-SPECEFF-W 2026-12-17 按真字节修正：V36 探针目标
    // `+0x248=0` 非亡灵仍产 DataA/2 与第 2 栈参 0x2000＝dt 位掩码位 13，伤害支不读
    // 亡灵位，旧「非亡灵全额无旗」钉无证据已撤）。
    assert_eq!(
        holy_bolt_apply(1, false, 400.0, 1.66),
        EffectOp::Heal(400.0)
    );
    match holy_bolt_apply(1, true, 400.0, 1.66) {
        EffectOp::Heal(v) => assert!((v - 664.0).abs() < 0.01),
        other => panic!("{other:?}"),
    }
    assert_eq!(
        holy_bolt_apply(-1, false, 400.0, 1.66),
        EffectOp::Damage {
            amount: 200.0,
            dt_bitmask: 0x2000
        }
    );
    // 代表表：17 个 4CC，`vt+0x394` 全为通用门址。
    assert_eq!(REPRESENTATIVE_SPELLS.len(), 17);
    assert_eq!(VT_394_CAN_COMMIT_EFFECT, 0x6F3D_CCC0);
}

#[test]
fn timer_and_reset_cooldown_vectors() {
    // V39/V40：`expire - now`。
    assert_eq!(timer_remaining(None, 130.25), 0.0);
    assert_eq!(timer_remaining(Some(142.75), 130.25), 12.5);
    // V42–V44b：IEEE 严格 `> 0.01f`。
    let mut a = war3::world_runtime::spell::ability::CAbility::new(
        war3::world_runtime::spell::data::fourcc("AHbz"),
        None,
    );
    a.flags_20 |= 0x200;
    assert!(reset_cooldown_at(&a, Some(5.0), 0.0).is_some());
    assert_eq!(
        reset_cooldown_at(&a, Some(0.01), 0.0),
        None,
        "等于阈值不重排"
    );
    assert_eq!(reset_cooldown_at(&a, Some(0.005), 0.0), None);
    // f32(10.01)-f32(10.0) = 0.01000023 > 0.01 → 重排。
    assert!(reset_cooldown_at(&a, Some(10.01), 10.0).is_some());
}

// ===========================================================================
// 4) S14/S15：订单与技能取值器（模块层 ＋ 桥面）
// ===========================================================================

#[test]
fn order_getters_module_vectors() {
    let ctx = OrderEventCtx {
        event: EV_PLAYER_POINT_ORDER,
        point_x_48: 12.5,
        point_y_50: 9.25,
        target_widget: 0x5150,
        ordered_unit: 0x1000_0550,
    };
    assert_eq!(get_order_point_x(&ctx), 12.5);
    assert_eq!(get_order_point_y(&ctx), 9.25);
    assert_eq!(get_order_point_loc(&ctx), Some((12.5, 9.25)));
    // 失配 → 0。
    for ev in [
        EV_PLAYER_ISSUED_ORDER,
        EV_PLAYER_TARGET_ORDER,
        EV_UNIT_ISSUED_ORDER,
    ] {
        let c = OrderEventCtx { event: ev, ..ctx };
        assert_eq!(get_order_point_x(&c), 0.0);
        assert_eq!(get_order_point_loc(&c), None);
    }
    // 目标族。
    let c = OrderEventCtx {
        event: EV_UNIT_TARGET_ORDER,
        ..ctx
    };
    assert_eq!(get_order_target(&c), 0x5150);
    assert_eq!(get_order_target_unit(&c), 0x5150);
    let c = OrderEventCtx {
        event: EV_UNIT_POINT_ORDER,
        ..ctx
    };
    assert_eq!(get_order_target(&c), 0);
    // GetOrderedUnit 六键。
    for ev in [
        EV_PLAYER_ISSUED_ORDER,
        EV_PLAYER_POINT_ORDER,
        EV_PLAYER_TARGET_ORDER,
        EV_UNIT_ISSUED_ORDER,
        EV_UNIT_POINT_ORDER,
        EV_UNIT_TARGET_ORDER,
    ] {
        let c = OrderEventCtx { event: ev, ..ctx };
        assert_eq!(get_ordered_unit(&c), 0x1000_0550, "键 {ev:#x}");
    }
    let c = OrderEventCtx {
        event: 0x80241,
        ..ctx
    };
    assert_eq!(get_ordered_unit(&c), 0);
}

#[test]
fn order_and_skill_getters_through_bridge() {
    let (mut core, u1, _u2) = core_with_units();

    // S14：桥面读事件现场。
    core.set_order_event_ctx(OrderEventCtx {
        event: EV_PLAYER_POINT_ORDER,
        point_x_48: 12.5,
        point_y_50: 9.25,
        target_widget: 0x5150,
        ordered_unit: u1,
    });
    assert_eq!(
        core.try_call("GetOrderPointX", &[]).unwrap().value,
        12.5f32.to_bits() as i32
    );
    assert_eq!(
        core.try_call("GetOrderPointY", &[]).unwrap().value,
        9.25f32.to_bits() as i32
    );
    let loc = core.try_call("GetOrderPointLoc", &[]).unwrap();
    assert_eq!(loc.kind, slot_kind::HANDLE);
    assert_ne!(loc.value, 0);
    // 目标族在点位事件上失配 → null。
    assert_eq!(core.try_call("GetOrderTarget", &[]).unwrap().value, 0);
    // 切到目标事件 → 取目标句柄（恰一次取值由模块层保证）。
    core.set_order_event_ctx(OrderEventCtx {
        event: EV_UNIT_TARGET_ORDER,
        point_x_48: 12.5,
        point_y_50: 9.25,
        target_widget: 0x5150,
        ordered_unit: u1,
    });
    assert_eq!(core.try_call("GetOrderTarget", &[]).unwrap().value, 0x5150);
    assert_eq!(
        core.try_call("GetOrderTargetUnit", &[]).unwrap().value,
        0x5150
    );
    assert_eq!(core.try_call("GetOrderedUnit", &[]).unwrap().value, u1);
    // 失配键：点位族返 0.0、GetOrderedUnit 返 0。
    core.set_order_event_ctx(OrderEventCtx {
        event: 0x80241,
        point_x_48: 12.5,
        point_y_50: 9.25,
        target_widget: 0x5150,
        ordered_unit: u1,
    });
    assert_eq!(core.try_call("GetOrderPointX", &[]).unwrap().value, 0);
    assert_eq!(core.try_call("GetOrderedUnit", &[]).unwrap().value, 0);

    // S15：GetLearnedSkill(Level) 双键。
    let mut sc = SkillEventCtx {
        event: EV_PLAYER_HERO_SKILL,
        player_skill_id: 0xAABB_0002,
        player_skill_level: 5,
        unit_skill_id: 0xAABB_0001,
        unit_skill_level: 3,
    };
    core.set_skill_event_ctx(sc);
    assert_eq!(
        core.try_call("GetLearnedSkill", &[]).unwrap().value,
        0xAABB_0002u32 as i32
    );
    assert_eq!(core.try_call("GetLearnedSkillLevel", &[]).unwrap().value, 5);
    sc.event = EV_UNIT_HERO_SKILL;
    core.set_skill_event_ctx(sc);
    assert_eq!(
        core.try_call("GetLearnedSkill", &[]).unwrap().value,
        0xAABB_0001u32 as i32
    );
    assert_eq!(core.try_call("GetLearnedSkillLevel", &[]).unwrap().value, 3);
    sc.event = 0x80241;
    core.set_skill_event_ctx(sc);
    assert_eq!(core.try_call("GetLearnedSkill", &[]).unwrap().value, 0);
    assert_eq!(core.try_call("GetLearnedSkillLevel", &[]).unwrap().value, 0);
    // 字母域常量（'Z'-'A' = 0x19）。
    assert_eq!(SKILL_LETTER_MAX, 0x19);
    let _ = get_learned_skill(&SkillEventCtx::default());
    let _ = get_learned_skill_level(&SkillEventCtx::default());

    // AbilityId / AbilityId2String：未装 def 表 → 0（未命中门）。
    assert_eq!(
        core.try_call(
            "AbilityId",
            &[int_s(
                war3::world_runtime::spell::data::fourcc("AHbt") as i32
            )]
        )
        .unwrap()
        .value,
        0,
        "def 表空 → 未命中返 0"
    );
    core.set_literal_strings(&[String::new()]);
    assert_eq!(
        core.try_call("AbilityId2String", &[int_s(0)])
            .unwrap()
            .value,
        0,
        "空串门 → 0"
    );
    // UnitModifySkillPoints：单位存在 → 透传成功（返回 1）。
    assert_eq!(
        core.try_call("UnitModifySkillPoints", &[h_s(u1), int_s(3)])
            .unwrap()
            .value,
        1
    );
    // 句柄失配 → 0。
    assert_eq!(
        core.try_call("UnitModifySkillPoints", &[h_s(0x7FFF_0000), int_s(3)])
            .unwrap()
            .value,
        0
    );
}

// ===========================================================================
// 5) S13/S16：串驻留、多盾、移动目标与节流门
// ===========================================================================

#[test]
fn intern_table_and_order_id2string() {
    let mut table = OrderTable::default();
    table.install_static_table();
    // 命中 → 非零 id，同串恒同 id；未命中/空 → 0。
    let a = table.intern("thunderbolt");
    assert_ne!(a, 0);
    assert_eq!(table.intern("thunderbolt"), a);
    assert_ne!(table.intern("blizzard"), a);
    assert_eq!(table.intern(""), 0);
    assert_eq!(table.string_at(a), Some("thunderbolt"));
    assert_eq!(table.string_count(), 2);
    // V47–V50：OrderId2String 命中 → 非零驻留 id（同串恒同 id）；未命中 → 0。
    let (mut core, _u1, _u2) = core_with_units();
    let hit = core
        .try_call("OrderId2String", &[int_s(0xD0079)])
        .expect("OrderId2String");
    assert_eq!(hit.kind, slot_kind::STRING);
    assert_ne!(hit.value, 0, "命中 table['blizzard'] → 非零串 id");
    let again = core
        .try_call("OrderId2String", &[int_s(0xD0079)])
        .expect("OrderId2String");
    assert_eq!(again.value, hit.value, "同串恒同 id");
    let miss = core
        .try_call("OrderId2String", &[int_s(0xDEAD)])
        .expect("OrderId2String");
    assert_eq!(miss.value, 0, "未命中 → 0");
}

#[test]
fn multi_shield_vectors() {
    // V：域外类型根本不评估。
    let o = absorb_with_shields(
        &[ShieldEntry {
            kind: 0x33,
            active: true,
        }],
        ShieldHit::no_attacker(),
    );
    assert!(!o.absorbed);
    assert_eq!(o.evaluated, 0);
    // 单盾吸收 → 消耗恰一次。
    let o = absorb_with_shields(
        &[ShieldEntry {
            kind: SPELL_SHIELD_TYPE,
            active: true,
        }],
        ShieldHit::no_attacker(),
    );
    assert!(o.absorbed);
    assert_eq!(o.consumed, 1);
    assert_eq!(o.evaluated, 1);
    // 升序：0x2b 先于 0x32。
    let o = absorb_with_shields(
        &[
            ShieldEntry {
                kind: SPELL_SHIELD_TYPE,
                active: true,
            },
            ShieldEntry {
                kind: 0x2B,
                active: true,
            },
        ],
        ShieldHit::no_attacker(),
    );
    assert!(o.absorbed);
    assert_eq!(o.evaluated, 1);
    // 攻击者过滤不过 → 不消耗。
    let o = absorb_with_shields(
        &[ShieldEntry {
            kind: SPELL_SHIELD_TYPE,
            active: true,
        }],
        ShieldHit {
            attacker_present: true,
            attacker_passes: false,
            ..ShieldHit::no_attacker()
        },
    );
    assert!(!o.absorbed);
    assert_eq!(o.consumed, 0);
    // 移动目标重置（0xd0174）。
    let p = apply_move_target_reset(0x1000_0550);
    assert!(p.unsubscribe_90 && p.set_target);
    assert_eq!(p.owner_30, 0x1000_0550);
    // 寻路节流门（0x6f115060）。
    let mut t = PathThrottle::new();
    assert!(t.allow(10).allowed);
    let v = t.allow(11);
    assert!(!v.allowed);
    assert_eq!(v.elapsed, 1);
    assert!(t.allow(20).allowed);
    let v = t.allow(0x800);
    assert!(v.allowed && v.elapsed == 10);
}
