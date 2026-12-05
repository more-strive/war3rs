//! E-0211 增补P M② 消费验收（刀6，lib 面）：TriggerRegister 21 注册族
//! （键算术 0x80200+枚举+值域门）+ 分发站 `FUN_6f27b0b0`（使能门/特例键
//! 0x80274/点火计数/kind 门/动作环）。**源侧 per-tick walker 未证**——无
//! 自主触发面（GameTick 驱动不点火，红线测试钉死）。
//!
//! 证据（在库，零新取证）：`evidence/summaries/e0211p-trigger2.txt` §2
//! （注册族五步/键值域表/分发站/点火体）+M⑤ 字段表；E-0231 未决①（源侧
//! walker=世界模拟本体同体——取证班移交 1）。

use war3::jass::slot_kind;
use war3::script_runtime::stream_vm::Slot;
use war3::script_runtime::trigger_events::{
    dispatch, enum_arg_index, event_key, registration_native, DispatchOutcome, DomainReject,
    EvalInput, EventDomain, TriggerEventRegistry, TriggerEventReject, KEY_BASE,
    KEY_GAME_STATE_EVENT, KEY_PENDING_DECREMENT, KEY_SPECIAL_020C, KEY_TIMER_EVENT,
    KEY_WIDGET_DEATH, REGISTRATION_FAMILY,
};
use war3::script_runtime::trigger_host::{TrigObj, TriggerHost};

fn handle_slot(h: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: h,
    }
}

fn code_slot(entry: u32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: entry as i32,
    }
}

/// 建触发器并挂一个动作（进入字=0x77）。
fn trigger_with_action(host: &mut TriggerHost) -> i32 {
    let t = match host.call("CreateTrigger", &[]).unwrap() {
        Some(s) => s.value,
        _ => panic!("CreateTrigger 句柄"),
    };
    host.call("TriggerAddAction", &[handle_slot(t), code_slot(0x77)])
        .unwrap();
    t
}

// ===== 注册族 21 全表 =====

/// 表钉死：21 行、名字/VA/值域（e0211-natives.txt E1 fn 列×摘要 §2 值域表）。
#[test]
fn registration_family_table_pinned() {
    assert_eq!(REGISTRATION_FAMILY.len(), 21);
    // 名字唯一。
    let mut names: Vec<_> = REGISTRATION_FAMILY.iter().map(|n| n.name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), 21);
    // VA 抽查（natives 表 fn 列）。
    assert_eq!(
        registration_native("TriggerRegisterTimerEvent").unwrap().va,
        0x6f1f_9d60
    );
    assert_eq!(
        registration_native("TriggerRegisterGameEvent").unwrap().va,
        0x6f1f_9570
    );
    assert_eq!(
        registration_native("TriggerRegisterPlayerUnitEvent")
            .unwrap()
            .va,
        0x6f1f_9c60
    );
    assert!(registration_native("TriggerRegisterNope").is_none());
    // 值域分布：七个枚举域族+对象参数族。
    let gated = REGISTRATION_FAMILY
        .iter()
        .filter(|n| n.domain != EventDomain::ObjectParam)
        .count();
    assert_eq!(gated, 7);
}

/// 键算术+值域门（摘要 §2 键/值域表逐行）。
#[test]
fn event_key_arithmetic_and_domains() {
    let ek = |name: &str, v: Option<u32>| event_key(registration_native(name).unwrap(), v);
    // GameEvent：{0..=0xa, 0x100..=0x104} → 0x80200+enum。
    assert_eq!(
        ek("TriggerRegisterGameEvent", Some(0)).unwrap(),
        Some(0x80200)
    );
    assert_eq!(
        ek("TriggerRegisterGameEvent", Some(0xa)).unwrap(),
        Some(0x8020a)
    );
    assert_eq!(
        ek("TriggerRegisterGameEvent", Some(0x100)).unwrap(),
        Some(0x80300)
    );
    assert_eq!(
        ek("TriggerRegisterGameEvent", Some(0x104)).unwrap(),
        Some(0x80304)
    );
    assert_eq!(
        ek("TriggerRegisterGameEvent", Some(0xb)).unwrap_err(),
        DomainReject::OutOfDomain {
            domain: EventDomain::GameEvent,
            value: 0xb
        }
    );
    // 特引键 0x8020c（enum 0xc=域外特支锚——值域不含，键常量在档）。
    assert_eq!(KEY_SPECIAL_020C, KEY_BASE + 0xc);
    // PlayerEvent：{0xb..=0x11}∪{0x105..=0x10c}（E-0263 §5 体级直读勘正
    // /E-0253 同值✓——M② 摘要「enum<0x100」过宽；13..17=DEFEAT..END_
    // CINEMATIC 语料对合带+261..268 高带）。
    assert_eq!(
        ek("TriggerRegisterPlayerEvent", Some(0xb)).unwrap(),
        Some(0x8020b)
    );
    assert_eq!(
        ek("TriggerRegisterPlayerEvent", Some(0xd)).unwrap(),
        Some(0x8020d)
    );
    assert_eq!(
        ek("TriggerRegisterPlayerEvent", Some(0x11)).unwrap(),
        Some(0x80211)
    );
    assert_eq!(
        ek("TriggerRegisterPlayerEvent", Some(0x105)).unwrap(),
        Some(0x80305)
    );
    assert_eq!(
        ek("TriggerRegisterPlayerEvent", Some(0x10c)).unwrap(),
        Some(0x8030c)
    );
    assert!(ek("TriggerRegisterPlayerEvent", Some(0xa)).is_err());
    assert!(ek("TriggerRegisterPlayerEvent", Some(0x12)).is_err());
    assert!(ek("TriggerRegisterPlayerEvent", Some(0x100)).is_err());
    assert!(ek("TriggerRegisterPlayerEvent", Some(0x10d)).is_err());
    // PlayerUnitEvent：{0x12..=0x33}∪{0x10d..=0x118}（E-0263 §5 体级直读
    // 勘正——FUN_6f25ef50 带键门 0x33 互证/native 体 `<=`；M② 表尾差一）。
    assert_eq!(
        ek("TriggerRegisterPlayerUnitEvent", Some(0x12)).unwrap(),
        Some(0x80212)
    );
    assert_eq!(
        ek("TriggerRegisterPlayerUnitEvent", Some(0x33)).unwrap(),
        Some(0x80233)
    );
    assert_eq!(
        ek("TriggerRegisterPlayerUnitEvent", Some(0x117)).unwrap(),
        Some(0x80317)
    );
    assert_eq!(
        ek("TriggerRegisterPlayerUnitEvent", Some(0x118)).unwrap(),
        Some(0x80318)
    );
    assert!(ek("TriggerRegisterPlayerUnitEvent", Some(0x11)).is_err());
    assert!(ek("TriggerRegisterPlayerUnitEvent", Some(0x34)).is_err());
    assert!(ek("TriggerRegisterPlayerUnitEvent", Some(0x119)).is_err());
    // UnitEvent/FilterUnitEvent：{0x34..=0x58, 0x119..=0x129}（E-0211 增补Y
    // 体级勘正 0x6f1fa060 直读——M② 表扫域过窄）。
    for name in ["TriggerRegisterUnitEvent", "TriggerRegisterFilterUnitEvent"] {
        assert_eq!(ek(name, Some(0x34)).unwrap(), Some(0x80234));
        assert_eq!(ek(name, Some(0x129)).unwrap(), Some(0x80329));
        assert_eq!(ek(name, Some(0x58)).unwrap(), Some(0x80258));
        assert!(ek(name, Some(0x33)).is_err());
        assert!(ek(name, Some(0x59)).is_err());
        assert!(ek(name, Some(0x118)).is_err());
        assert!(ek(name, Some(0x12a)).is_err());
    }
    // PlayerStateEvent：state<0x1a。
    assert_eq!(
        ek("TriggerRegisterPlayerStateEvent", Some(0x19)).unwrap(),
        Some(0x80219)
    );
    assert!(ek("TriggerRegisterPlayerStateEvent", Some(0x1a)).is_err());
    // UnitStateEvent：limitop<0x80106。
    assert_eq!(
        ek("TriggerRegisterUnitStateEvent", Some(0x80105)).unwrap(),
        Some(KEY_BASE + 0x80105)
    );
    assert!(ek("TriggerRegisterUnitStateEvent", Some(0x80106)).is_err());
    // TimerEvent=固定键 0x80204（FUN_6f0437e0 第 2 参——GameEvent enum 4 槽位）。
    assert_eq!(KEY_TIMER_EVENT, 0x80204);
    assert_eq!(KEY_TIMER_EVENT, KEY_BASE + 4);
    assert_eq!(
        ek("TriggerRegisterTimerEvent", None).unwrap(),
        Some(KEY_TIMER_EVENT)
    );
    // E-0247 消费：widget 死亡线=对象参数族第三枚固定键 0x80259。
    assert_eq!(
        ek("TriggerRegisterDeathEvent", None).unwrap(),
        Some(KEY_WIDGET_DEATH)
    );
    // 枚举域族缺实参=拒绝。
    assert_eq!(
        ek("TriggerRegisterGameEvent", None).unwrap_err(),
        DomainReject::MissingEnum
    );
}

// ===== 固定键第二枚 + 枚举实参位（2026-11-16 刀：21 名全桥消费） =====

/// GameStateEvent 固定键 0x80268（E-0231 §8：VM 写监视回调 B 激发；订阅带
/// FUN_6f25c6f0←native 0x6f1f9650）——不随 gamestate 枚举算术。
#[test]
fn game_state_event_fixed_key() {
    assert_eq!(KEY_GAME_STATE_EVENT, 0x80268);
    let nat = registration_native("TriggerRegisterGameStateEvent").unwrap();
    assert_eq!(nat.va, 0x6f1f_9650, "natives #193");
    assert_eq!(nat.domain, EventDomain::ObjectParam);
    assert_eq!(event_key(nat, None).unwrap(), Some(KEY_GAME_STATE_EVENT));
    // 其余对象参数族仍无键承载（TriggerRegisterDeathEvent 已升第三枚
    // 固定键=E-0247，移出本清单）。
    for name in [
        "TriggerRegisterTimerExpireEvent",
        "TriggerRegisterVariableEvent",
        "TriggerRegisterDialogEvent",
    ] {
        assert_eq!(
            event_key(registration_native(name).unwrap(), None).unwrap(),
            None,
            "{name}"
        );
    }
}

// ===== 固定键 3→7 枚扩张（2026-11-17 E-0263 §5 消费：对象参数族四枚新钉） =====

/// 对象参数族固定键七枚全表（E-0263 §5 定谳「均不随 0x80200 算术」）：
/// TimerEvent 0x80204/GameStateEvent 0x80268/DeathEvent 0x80259（库内）+
/// EnterRegion 0x80205/LeaveRegion 0x80206/UnitInRange 0x8023d/
/// PlayerAllianceChange 0x8020c（本刀 event_key 同步）；PlayerStateEvent
/// 0x8020b=常量钉值承载、键算术模型未同步（KEY_PLAYER_STATE_EVENT 注记——
/// 归 E-0211/E-0253 归属窗未决）。区域键=登记面钉值，激发=Pending 红线
/// （region_internal_keys——禁伪造点火）。
#[test]
fn object_param_fixed_keys_expansion_e0263() {
    use war3::script_runtime::trigger_events::{
        region_internal_keys, KEY_ENTER_REGION, KEY_LEAVE_REGION, KEY_PLAYER_STATE_EVENT,
        KEY_UNIT_IN_RANGE,
    };
    let ek = |name: &str, v: Option<u32>| event_key(registration_native(name).unwrap(), v);
    assert_eq!(KEY_ENTER_REGION, 0x80205);
    assert_eq!(KEY_LEAVE_REGION, 0x80206);
    assert_eq!(KEY_UNIT_IN_RANGE, 0x8023d);
    assert_eq!(KEY_PLAYER_STATE_EVENT, 0x8020b);
    // event_key 映射四枚（对象参数族 None 实参——注册面键值钉定）。
    assert_eq!(
        ek("TriggerRegisterEnterRegion", None).unwrap(),
        Some(KEY_ENTER_REGION)
    );
    assert_eq!(
        ek("TriggerRegisterLeaveRegion", None).unwrap(),
        Some(KEY_LEAVE_REGION)
    );
    assert_eq!(
        ek("TriggerRegisterUnitInRange", None).unwrap(),
        Some(KEY_UNIT_IN_RANGE)
    );
    assert_eq!(
        ek("TriggerRegisterPlayerAllianceChange", None).unwrap(),
        Some(KEY_SPECIAL_020C)
    );
    // 区域链内部键结构化登记（E-0263 §8——Pending 红线：零点火面）。
    assert_eq!(region_internal_keys::ATTACH_ENTER, 0x4019_00c8);
    assert_eq!(region_internal_keys::ATTACH_LEAVE, 0x4019_00c9);
    assert_eq!(region_internal_keys::PENDING_NOTIFY, 0x80275);
    assert_eq!(
        region_internal_keys::PENDING_NOTIFY,
        war3::script_runtime::trigger_events::KEY_PENDING_DECREMENT + 1,
        "0x80275=分发站特例键 0x80274 相邻族（E-0263 §8）"
    );
}

/// 枚举实参位（注册链第②步）按 NATIVE_TABLE 签名 token 机械定位——
/// GameEvent@1；Player/PlayerUnit/Unit/PlayerState/UnitState 全@2；
/// 对象参数族=None。
#[test]
fn enum_arg_index_from_signature() {
    let idx = |name: &str| enum_arg_index(registration_native(name).unwrap());
    assert_eq!(idx("TriggerRegisterGameEvent"), Some(1));
    assert_eq!(idx("TriggerRegisterPlayerEvent"), Some(2));
    assert_eq!(idx("TriggerRegisterPlayerUnitEvent"), Some(2));
    assert_eq!(idx("TriggerRegisterUnitEvent"), Some(2));
    assert_eq!(idx("TriggerRegisterFilterUnitEvent"), Some(2));
    assert_eq!(idx("TriggerRegisterPlayerStateEvent"), Some(2));
    assert_eq!(idx("TriggerRegisterUnitStateEvent"), Some(2));
    // 对象参数族（含两枚固定键族）。
    for name in [
        "TriggerRegisterTimerEvent",
        "TriggerRegisterGameStateEvent",
        "TriggerRegisterDeathEvent",
        "TriggerRegisterUnitInRange",
    ] {
        assert_eq!(idx(name), None, "{name}");
    }
    // 7 枚域族恰有实参位；14 枚对象参数族无。
    let gated = REGISTRATION_FAMILY
        .iter()
        .filter(|n| enum_arg_index(n).is_some())
        .count();
    assert_eq!(gated, 7);
    // 实参位与签名 argc 自洽（位序 < 参数数）。
    for nat in REGISTRATION_FAMILY.iter() {
        if let Some(i) = enum_arg_index(nat) {
            let sig = war3::jass::native(nat.name).unwrap().sig;
            let argc = war3::script_runtime::tick_exec::sig_argc(sig);
            assert!(i < argc, "{}", nat.name);
        }
    }
}

// ===== 注册流程（①型门→③值域门→⑤记录） =====

#[test]
fn registration_flow_with_type_gate() {
    let mut host = TriggerHost::new();
    let mut reg = TriggerEventRegistry::new();
    let t = trigger_with_action(&mut host);

    // TimerEvent 注册（对象参数族；键=0x80204 固定）。
    let r = reg
        .register(&host, "TriggerRegisterTimerEvent", t, None, None, None)
        .unwrap();
    assert_eq!(r.key, Some(KEY_TIMER_EVENT));
    assert_eq!(r.trigger, t);
    assert_eq!(r.seq, 1);
    // 按键对账：键 0x80204 下恰该触发器。
    assert_eq!(reg.registered_for(KEY_TIMER_EVENT), vec![t]);

    // GameEvent enum 4 → 同键 0x80204（同一槽位两族可并存）。
    reg.register(&host, "TriggerRegisterGameEvent", t, Some(4), None, None)
        .unwrap();
    assert_eq!(reg.registered_for(KEY_TIMER_EVENT), vec![t, t]);

    // 型门：句柄空/非触发器对象（boolexpr 句柄）。
    let bx = host
        .call("Condition", &[code_slot(9)])
        .unwrap()
        .unwrap()
        .value;
    assert_eq!(
        reg.register(&host, "TriggerRegisterGameEvent", bx, Some(0), None, None)
            .unwrap_err(),
        TriggerEventReject::TriggerNotResolved
    );
    assert_eq!(
        reg.register(
            &host,
            "TriggerRegisterGameEvent",
            0xdead,
            Some(0),
            None,
            None
        )
        .unwrap_err(),
        TriggerEventReject::TriggerNotResolved
    );
    // 值域门透传。
    assert_eq!(
        reg.register(&host, "TriggerRegisterGameEvent", t, Some(0xb), None, None)
            .unwrap_err(),
        TriggerEventReject::Domain(DomainReject::OutOfDomain {
            domain: EventDomain::GameEvent,
            value: 0xb
        })
    );
    // 未在族表。
    assert_eq!(
        reg.register(&host, "GetHandleId", t, None, None, None)
            .unwrap_err(),
        TriggerEventReject::UnknownNative
    );
}

// ===== 分发站（FUN_6f27b0b0→FUN_6f27c020） =====

/// 分发站逐门：未解析→使能门→特例键→源门→kind 门→评估门→动作环；
/// 计数持久（M⑤ +0x58/+0x5c）。
#[test]
fn dispatch_station_gates_and_fire() {
    let mut host = TriggerHost::new();
    let t = trigger_with_action(&mut host);

    // 未解析（句柄空）。
    assert_eq!(
        dispatch(
            &mut host,
            0xdead,
            KEY_TIMER_EVENT,
            true,
            EvalInput::Reading {
                gate_kind: 1,
                result: true
            }
        ),
        DispatchOutcome::TriggerNotResolved
    );
    // 使能门（[trig+0x20]!=0）。
    if let Some(TrigObj::Trigger { flag_020, .. }) = host.trigger_mut(t) {
        *flag_020 = 1;
    }
    assert_eq!(
        dispatch(
            &mut host,
            t,
            KEY_TIMER_EVENT,
            true,
            EvalInput::Reading {
                gate_kind: 1,
                result: true
            }
        ),
        DispatchOutcome::Disabled
    );
    if let Some(TrigObj::Trigger { flag_020, .. }) = host.trigger_mut(t) {
        *flag_020 = 0;
    }
    // 特例键 0x80274：待决计数递减 clamp≥0、不点火。
    assert_eq!(KEY_PENDING_DECREMENT, 0x80274);
    if let Some(TrigObj::Trigger { pending_060, .. }) = host.trigger_mut(t) {
        *pending_060 = 2;
    }
    assert_eq!(
        dispatch(
            &mut host,
            t,
            KEY_PENDING_DECREMENT,
            true,
            EvalInput::Reading {
                gate_kind: 1,
                result: true
            }
        ),
        DispatchOutcome::PendingDecrement { remaining: 1 }
    );
    assert_eq!(
        dispatch(
            &mut host,
            t,
            KEY_PENDING_DECREMENT,
            true,
            EvalInput::Reading {
                gate_kind: 1,
                result: true
            }
        ),
        DispatchOutcome::PendingDecrement { remaining: 0 }
    );
    assert_eq!(
        dispatch(
            &mut host,
            t,
            KEY_PENDING_DECREMENT,
            true,
            EvalInput::Reading {
                gate_kind: 1,
                result: true
            }
        ),
        DispatchOutcome::PendingDecrement { remaining: 0 } // clamp≥0
    );
    // 计数未动（不点火路径）。
    match host.object(t) {
        Some(TrigObj::Trigger {
            eval_count_058,
            exec_count_05c,
            ..
        }) => {
            assert_eq!(*eval_count_058, 0);
            assert_eq!(*exec_count_05c, 0);
        }
        _ => panic!("触发器在档"),
    }
    // 源有效性门（读数供给=false）。
    assert_eq!(
        dispatch(
            &mut host,
            t,
            KEY_TIMER_EVENT,
            false,
            EvalInput::Reading {
                gate_kind: 1,
                result: true
            }
        ),
        DispatchOutcome::SourceInvalid
    );
    // kind==0：+0x64 单元算子码 0 → 不评估不执行（求值计数已 ++）。
    assert_eq!(
        dispatch(
            &mut host,
            t,
            KEY_TIMER_EVENT,
            true,
            EvalInput::Reading {
                gate_kind: 0,
                result: true
            }
        ),
        DispatchOutcome::Fired(war3::script_runtime::trigger_events::FireReport {
            eval_count_058: 1,
            kind_gate_open: false,
            evaluated: false,
            eval_passed: false,
            exec_count_05c: 0,
            actions_queued: 0,
        })
    );
    // kind≠0 ∧ 评估读数=true：执行计数 ++→动作环推入（fire 环可弹走——
    // 刀16 两队列勘正：fire 环与 TriggerExecute 嵌套环分立）。
    assert_eq!(
        dispatch(
            &mut host,
            t,
            KEY_TIMER_EVENT,
            true,
            EvalInput::Reading {
                gate_kind: 2,
                result: true
            }
        ),
        DispatchOutcome::Fired(war3::script_runtime::trigger_events::FireReport {
            eval_count_058: 2,
            kind_gate_open: true,
            evaluated: true,
            eval_passed: true,
            exec_count_05c: 1,
            actions_queued: 1,
        })
    );
    assert_eq!(host.pop_pending_action_entry(), Some(0x77));
    assert_eq!(host.pop_pending_action_entry(), None, "fire 环取尽");
    // kind≠0 ∧ 评估读数=false：评估但不执行。
    assert_eq!(
        dispatch(
            &mut host,
            t,
            KEY_TIMER_EVENT,
            true,
            EvalInput::Reading {
                gate_kind: 2,
                result: false
            }
        ),
        DispatchOutcome::Fired(war3::script_runtime::trigger_events::FireReport {
            eval_count_058: 3,
            kind_gate_open: true,
            evaluated: true,
            eval_passed: false,
            exec_count_05c: 1,
            actions_queued: 0,
        })
    );
    assert!(
        host.pop_pending_action_entry().is_none(),
        "评估不过→fire 环零推入"
    );
}

// ===== 红线：无自主触发面 =====

/// **源侧 per-tick walker 未证**（E-0231 未决①同体）：注册+挂动作后，
/// GameTick 驱动（tick_runtime 全链、下游消费者全开）不点火任何触发器——
/// 零计数零 pending。jass-tick-execution 在 world_events 登记档恒 Pending。
#[test]
fn no_auto_fire_from_game_tick_drive() {
    use war3::tick_runtime::{TickRuntime, WorldTickHost};
    use war3::world_events::{consumers_for, ConsumerStatus};
    use war3::worldclock::key;

    let mut host = TriggerHost::new();
    let mut reg = TriggerEventRegistry::new();
    let t = trigger_with_action(&mut host);
    reg.register(&host, "TriggerRegisterTimerEvent", t, None, None, None)
        .unwrap();

    // tick 链全开驱动（handler 注册+门读数开+信用充足）。
    #[derive(Default)]
    struct OpenHost;
    impl WorldTickHost for OpenHost {
        fn command_chain_step(&mut self) -> Option<i32> {
            Some(25)
        }
        fn cgameui_present(&mut self) -> bool {
            true
        }
        fn timer_gate_38(&mut self) -> bool {
            true
        }
    }
    let mut rt = TickRuntime::new();
    let mut setup = OpenHost;
    rt.join(
        &mut setup,
        1,
        true,
        &[0u32; war3::netsession::DESCRIPTOR_DWORDS],
        1,
        0,
    );
    rt.on_event_state3(&mut setup, 1);
    rt.on_event_playing(&mut setup, 1);
    rt.clock.speed_num_22b4 = 1;
    rt.clock.speed_den_22b8 = 1;
    rt.clock.local_slot_0610 = 1;
    rt.register_tick_handlers();
    let mut oh = OpenHost;
    let rep = rt.drive(&mut oh, 25);
    assert_eq!(rep.cause.game_ticks, 3);

    // 红线：触发器零点火（源侧 walker 不存在）。
    match host.object(t) {
        Some(TrigObj::Trigger {
            eval_count_058,
            exec_count_05c,
            ..
        }) => {
            assert_eq!(*eval_count_058, 0);
            assert_eq!(*exec_count_05c, 0);
        }
        _ => panic!("触发器在档"),
    }
    assert!(
        host.pop_pending_action_entry().is_none(),
        "零点火→fire 环空"
    );
    // 登记档：jass-tick-execution=Closed（tick_exec 接线泵刀——链级已接线真
    // 执行，执行域归 world_entry 车道）；本测试红线沿守=无车道驱动零点火。
    let entry = consumers_for(key::GAME_TICK)
        .iter()
        .find(|e| e.name == "jass-tick-execution")
        .unwrap();
    assert_eq!(entry.status, ConsumerStatus::Closed);
}

// ===== Real 评估通道（M① 折算环+聚合器真执行——2026-11-16 刀1） =====

/// 七槽表全谱（空条件表：fold=kind∈{2,6}?AND(1):OR(0)；first=首火）+
/// acc 持久化 + 叶条件宿主层结构化停 + kind==0 门。
#[test]
fn dispatch_real_evaluation_seven_slot_table() {
    // (kind, 首火 out, 次火 out)——次火时 acc=首火 fold。
    let table: &[(u8, bool, bool)] = &[
        (0, false, false), // kind==0：门关不评估（evaluated=false 面）
        (1, true, true),   // 取反：fold=0→!0=1
        (2, true, true),   // 直返 AND fold=1
        (3, false, false), // !first∧acc≠fold：首火 first=true→0；次火 first=false,acc=0=fold→0
        (4, false, false), // result∧(first∨acc==0)：fold=0→0
        (5, true, false),  // !result∧(first∨acc≠0)：首火 first→1；次火 first=false,acc=0==fold→0
        (6, true, false),  // AND 族升（上升沿）：首火 fold=1∧first→1；次火 acc=1≠0 且 first=false→0
        (7, false, false), // 默认臂=0（域外 kind）
    ];
    for &(kind, first_out, second_out) in table {
        let mut host = TriggerHost::new();
        // E-0211 增补Z C8（勘误候选 17）：kind＝类型级来源——原逐触发器
        // `set_eval_kinds(t, kind, kind)` 写面撤销，初值须在建触发器前给。
        host.set_kind_source(war3::world_runtime::boolexpr::TriggerKindSource {
            fold_kind: i32::from(kind),
            gate_initial: i32::from(kind),
        });
        let t = trigger_with_action(&mut host);
        let expect = |out: bool, n: u32, exec_before: u32| {
            if kind == 0 {
                DispatchOutcome::Fired(war3::script_runtime::trigger_events::FireReport {
                    eval_count_058: n,
                    kind_gate_open: false,
                    evaluated: false,
                    eval_passed: false,
                    exec_count_05c: exec_before,
                    actions_queued: 0,
                })
            } else {
                DispatchOutcome::Fired(war3::script_runtime::trigger_events::FireReport {
                    eval_count_058: n,
                    kind_gate_open: true,
                    evaluated: true,
                    eval_passed: out,
                    exec_count_05c: exec_before + u32::from(out),
                    actions_queued: usize::from(out),
                })
            }
        };
        let exec0 = u32::from(kind != 0 && first_out);
        assert_eq!(
            dispatch(&mut host, t, KEY_TIMER_EVENT, true, EvalInput::Real),
            expect(first_out, 1, 0),
            "kind={kind} 首火"
        );
        assert_eq!(
            dispatch(&mut host, t, KEY_TIMER_EVENT, true, EvalInput::Real),
            expect(second_out, 2, exec0),
            "kind={kind} 次火（acc=首火 fold）"
        );
        // 聚合器全支写 [+0x74]=fold（kind≠0 面皆评估皆写）。
        if kind != 0 {
            let fold = matches!(kind, 2 | 6);
            match host.object(t) {
                Some(TrigObj::Trigger {
                    last_result_074, ..
                }) => assert_eq!(*last_result_074, i32::from(fold)),
                _ => panic!("触发器在档"),
            }
        }
        if kind != 0 {
            host.take_pending_action_entries();
        }
    }
}

/// 叶条件宿主层结构化停 → EvalBlocked；计数 ++ 已按引擎序先行落账；动作不点火。
///
/// **旧锚改注（E-0211 增补Z 消费，2026-12-05）**：原断言「P② boolexpr vt+0x78
/// 子树求值体未取／锚=折算环 0x6f278bb0」被证据推翻——求值体已闭；现停因＝
/// 叶须同步调 JASS 条件函数而宿主层无 VM 在场（未接项 U1），锚＝
/// CFilterFunc::eval 0x6f1e04c0。域层（VM 外 fire）同一条件＝真求值，见
/// `battle_boolexpr_e0211::domain`。
#[test]
fn dispatch_real_condition_blocked_p2() {
    let mut host = TriggerHost::new();
    let t = trigger_with_action(&mut host);
    // 挂一个叶条件（宿主层不可调码＝结构化停）。
    let cond = host
        .call(
            "Condition",
            &[Slot {
                kind: slot_kind::CODE,
                value: 0x99,
            }],
        )
        .unwrap()
        .unwrap();
    host.call(
        "TriggerAddCondition",
        &[
            Slot {
                kind: slot_kind::HANDLE,
                value: t,
            },
            cond,
        ],
    )
    .unwrap();
    assert_eq!(
        dispatch(&mut host, t, KEY_TIMER_EVENT, true, EvalInput::Real),
        DispatchOutcome::EvalBlocked {
            what: war3::script_runtime::trigger_host::LEAF_NEEDS_VM,
            anchor: 0x6f1e_04c0,
        }
    );
    // 引擎序：点火头 ++ 先于评估——计数已落账。
    match host.object(t) {
        Some(TrigObj::Trigger {
            eval_count_058,
            exec_count_05c,
            ..
        }) => {
            assert_eq!(*eval_count_058, 1);
            assert_eq!(*exec_count_05c, 0, "评估停→不执行");
        }
        _ => panic!("触发器在档"),
    }
    assert!(
        host.pop_pending_action_entry().is_none(),
        "评估停→fire 环零推入"
    );
}

/// TriggerEvaluate native（FUN_6f2798b0→聚合器真执行）：空条件+kind=2 →
/// true；叶条件 → 宿主层结构化拒（未接项 U1）；句柄不解析 → false。
#[test]
fn trigger_evaluate_native_real() {
    let mut host = TriggerHost::new();
    let t = host.call("CreateTrigger", &[]).unwrap().unwrap().value;
    // E-0269 §4 消费桥：新触发器=AND 族初值（ctor 2/2）→零条件折算=1
    // （旧断言「kind 默认 0→OR 空=0」=U-B1 缺陷根因读法，勘正）。
    let v = host
        .call(
            "TriggerEvaluate",
            &[Slot {
                kind: slot_kind::HANDLE,
                value: t,
            }],
        )
        .unwrap()
        .unwrap();
    assert_eq!(v.value, 1, "默认 AND 族：零条件折空表=1（melee 武装门）");
    // 显式关 fire 门统计值（+0x64 kind=0；E-0327 ③ 写域——折算 kind 仍取
    // 类型级来源=2）：评估照跑但 fire 门关（dispatch 面）。
    host.set_gate_stat_064(t, 0);
    let v = host
        .call(
            "TriggerEvaluate",
            &[Slot {
                kind: slot_kind::HANDLE,
                value: t,
            }],
        )
        .unwrap()
        .unwrap();
    assert_eq!(v.value, 1, "eval kind=2：AND 折空表=1（gate 关不碍评估）");
    // 句柄不解析 → false（FUN_6f1d1410 失败路）。
    let v = host
        .call(
            "TriggerEvaluate",
            &[Slot {
                kind: slot_kind::HANDLE,
                value: 0xdead,
            }],
        )
        .unwrap()
        .unwrap();
    assert_eq!(v.value, 0);
}
