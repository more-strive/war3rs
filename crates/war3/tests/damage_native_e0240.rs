//! E-0240 伤害 native 入口契约测试（消费刀 2026-11-16；纯消费零新取证）。
//!
//! oracle 全部源自 E-0240 raw 钉值（班A 三入口反编译/班B 汇编与
//! FUN_6f685690 构造体/common.j 参数序原文），**非实现表达式回抄**：
//! - 门界：attacktype CMP 7 JA（asm 0x6f1faba4）/damagetype CMP 0x80000000
//!   JA（0x6f1fab9c，无符域）/weapontype CMP 0x18 JA（0x6f1fabb2）；
//! - flags：CMOVNZ 0x100+OR 0x1（0x6f1fabb7..ce）；
//! - dt 位掩码：MOV EAX,1; SHL EAX,CL（0x6f1fabd1..d6，x86 计数屏蔽低 5 位）；
//! - delay 分岔：COMISS 0.0,[delay]+JC（0x6f1faad4..e5；NaN unordered 置
//!   CF=1 亦走延迟）；
//! - 返回：成功恒 1（0x6f1fabfd MOV EAX,1——回执零耦合）。
//! 红线：零承伤数值断言（管线未证）、零 HP/死亡断言（未决①）、零空间枚举
//! 断言（未决⑤）、零延迟激发断言（未决⑥）。

use war3::world_runtime::damage::{
    damage_va, unit_damage_point, unit_damage_target, DamageHost, DeferredAreaRequest,
    ImmediateAreaRequest, ReceiveDamageCall, ReceiveDamageOutcome, UnitRef, WidgetRef,
};

/// 解析域固定句柄/引用（宿主域身份任意；与入口无耦合）。
const UNIT_HANDLE: u32 = 0x8000_0042;
const WIDGET_HANDLE: u32 = 0x8000_0099;
const UNIT_RAW: u32 = 0x0055_0100;
const WIDGET_RAW: u32 = 0x0066_0200;

/// 记录型宿主全调用账（参数门/短路序/调用序/packet 字段的验证载体）。
#[derive(Debug, Clone, PartialEq)]
enum Call {
    ResolveUnit {
        handle: u32,
        ok: bool,
    },
    ResolveWidget {
        handle: u32,
        ok: bool,
    },
    Receive {
        target: WidgetRef,
        call: ReceiveDamageCall,
    },
    Immediate(ImmediateAreaRequest),
    Deferred(DeferredAreaRequest),
}

/// 记录型宿主：解析成败可脚本化、承伤回执可注入（验零耦合）；无默认成功面
/// ——每面显式作答，全调用入 `log`。
struct ScriptedHost {
    fail_unit: bool,
    fail_widget: bool,
    receipt: ReceiveDamageOutcome,
    log: Vec<Call>,
}

impl ScriptedHost {
    fn new() -> Self {
        ScriptedHost {
            fail_unit: false,
            fail_widget: false,
            receipt: ReceiveDamageOutcome {
                out_after: f32::from_bits(damage_va::RECEIVE_OUT_INIT_BITS),
                applied: 0.0,
            },
            log: Vec::new(),
        }
    }

    fn receive_calls(&self) -> Vec<&ReceiveDamageCall> {
        self.log
            .iter()
            .filter_map(|c| match c {
                Call::Receive { call, .. } => Some(call),
                _ => None,
            })
            .collect()
    }

    fn area_calls(&self) -> usize {
        self.log
            .iter()
            .filter(|c| matches!(c, Call::Immediate(_) | Call::Deferred(_)))
            .count()
    }
}

impl DamageHost for ScriptedHost {
    fn resolve_unit(&mut self, handle: u32) -> Option<UnitRef> {
        let ok = !self.fail_unit;
        self.log.push(Call::ResolveUnit { handle, ok });
        ok.then(|| UnitRef::new(UNIT_RAW))
    }

    fn resolve_widget(&mut self, handle: u32) -> Option<WidgetRef> {
        let ok = !self.fail_widget;
        self.log.push(Call::ResolveWidget { handle, ok });
        ok.then(|| WidgetRef::new(WIDGET_RAW))
    }

    fn receive_damage(
        &mut self,
        target: WidgetRef,
        call: ReceiveDamageCall,
    ) -> ReceiveDamageOutcome {
        self.log.push(Call::Receive { target, call });
        self.receipt
    }

    fn damage_area_immediate(&mut self, request: ImmediateAreaRequest) {
        self.log.push(Call::Immediate(request));
    }

    fn damage_area_deferred(&mut self, request: DeferredAreaRequest) {
        self.log.push(Call::Deferred(request));
    }
}

/// T1 Target 门界（CMP/JA 钉值）：三门各自上下界逐例——域内返 true+恰一次
/// 承伤；域外返 false+零承伤。
#[test]
fn target_gate_boundaries() {
    // (attacktype, damagetype, weapontype)——含三门上界同过例。
    let in_bounds = [(0u32, 0u32, 0u32), (7, 0x8000_0000, 0x18)];
    for (at, dt, wt) in in_bounds {
        let mut host = ScriptedHost::new();
        let r = target_with(&mut host, at, dt, wt);
        assert!(
            r,
            "in-bounds must return true: at={at} dt={dt:#x} wt={wt:#x}"
        );
        assert_eq!(host.receive_calls().len(), 1, "exactly one receive");
    }
    let out_of_bounds = [
        (8u32, 0u32, 0u32),  // attacktype > 7（CMP 7 JA）
        (0, 0x8000_0001, 0), // damagetype > 0x80000000（无符）
        (0, 0xFFFF_FFFF, 0), // 无符上界外
        (0, 0, 0x19),        // weapontype > 0x18（CMP 0x18 JA）
    ];
    for (at, dt, wt) in out_of_bounds {
        let mut host = ScriptedHost::new();
        let r = target_with(&mut host, at, dt, wt);
        assert!(
            !r,
            "out-of-bounds must return false: at={at} dt={dt:#x} wt={wt:#x}"
        );
        assert!(host.receive_calls().is_empty(), "zero receive calls");
    }
}

/// T2 Target 解析失败短路序（asm 解析先行序）：单位失败→widget 解析不被调；
/// widget 失败→零承伤；双过→调用序=[单位解析, widget 解析, 承伤]。
#[test]
fn target_resolver_short_circuit() {
    // 单位解析失败（widget 句柄本身有效）：只发生单位解析，widget 解析零调用。
    let mut host = ScriptedHost::new();
    host.fail_unit = true;
    assert!(!target_with(&mut host, 0, 0, 0));
    assert_eq!(
        host.log,
        vec![Call::ResolveUnit {
            handle: UNIT_HANDLE,
            ok: false
        }]
    );

    // widget 解析失败（单位已过）：两解析都发生，零承伤。
    let mut host = ScriptedHost::new();
    host.fail_widget = true;
    assert!(!target_with(&mut host, 0, 0, 0));
    assert_eq!(
        host.log,
        vec![
            Call::ResolveUnit {
                handle: UNIT_HANDLE,
                ok: true
            },
            Call::ResolveWidget {
                handle: WIDGET_HANDLE,
                ok: false
            },
        ]
    );

    // 双过：调用序=解析对→承伤（无其他调用）。
    let mut host = ScriptedHost::new();
    assert!(target_with(&mut host, 0, 0, 0));
    assert_eq!(host.log.len(), 3);
    assert_eq!(
        host.log[0],
        Call::ResolveUnit {
            handle: UNIT_HANDLE,
            ok: true
        }
    );
    assert_eq!(
        host.log[1],
        Call::ResolveWidget {
            handle: WIDGET_HANDLE,
            ok: true
        }
    );
    assert!(matches!(host.log[2], Call::Receive { .. }));
}

/// T3 解析先于类型门（asm 0x6f1fab7a 解析在 CMP 前）：单位失败+attacktype=8
/// →仍发生单位解析、widget 解析不被调、返 false。
#[test]
fn target_resolvers_run_before_type_gates() {
    let mut host = ScriptedHost::new();
    host.fail_unit = true;
    assert!(!unit_damage_target(
        &mut host,
        UNIT_HANDLE,
        WIDGET_HANDLE,
        10.0,
        false,
        false,
        8,
        0,
        0,
    ));
    assert_eq!(
        host.log,
        vec![Call::ResolveUnit {
            handle: UNIT_HANDLE,
            ok: false
        }]
    );
}

/// T4 Target flags 四组合（CMOVNZ 0x100+OR 0x1）：(F,F)=0/(F,T)=1/
/// (T,F)=0x100/(T,T)=0x101——无其他位。
#[test]
fn target_flags_four_combos() {
    let expected = [
        (false, false, 0u32),
        (false, true, 0x1),
        (true, false, 0x100),
        (true, true, 0x101),
    ];
    for (attack, ranged, want) in expected {
        let mut host = ScriptedHost::new();
        assert!(unit_damage_target(
            &mut host,
            UNIT_HANDLE,
            WIDGET_HANDLE,
            10.0,
            attack,
            ranged,
            0,
            0,
            0,
        ));
        let calls = host.receive_calls();
        assert_eq!(calls.len(), 1);
        assert_eq!(
            calls[0].packet.flags, want,
            "attack={attack} ranged={ranged}"
        );
    }
}

/// T5 Target dt&31 移位（SHL EAX,CL+x86 计数屏蔽）：0→0x1/1→0x2/5→0x20/
/// 31→0x80000000/32→0x1（屏蔽回 0）/33→0x2/0x80000000（门内上界）→0x1。
#[test]
fn target_dt_bitmask_shift() {
    let expected = [
        (0u32, 0x1u32),
        (1, 0x2),
        (5, 0x20),
        (31, 0x8000_0000),
        (32, 0x1),
        (33, 0x2),
        (0x8000_0000, 0x1),
    ];
    for (dt, want) in expected {
        let mut host = ScriptedHost::new();
        assert!(
            target_with(&mut host, 0, dt, 0),
            "dt={dt:#x} in gate domain"
        );
        let calls = host.receive_calls();
        assert_eq!(calls[0].packet.dt_bitmask, want, "dt={dt:#x}");
    }
}

/// T6 Target packet 全字段（FUN_6f685690 构造+入口后写）：九域已证面逐字段
/// +调用形状三常量（attack 旗 false/附加 0.0/out 初值 dword 0x100）；amount
/// 负值/±0/NaN 指针形位拷贝原样入包（入口无 amount 门）。
#[test]
fn target_packet_fields() {
    let mut host = ScriptedHost::new();
    assert!(unit_damage_target(
        &mut host,
        UNIT_HANDLE,
        WIDGET_HANDLE,
        -75.5,
        true,
        true,
        3,
        4,
        2,
    ));
    let calls = host.receive_calls();
    assert_eq!(calls.len(), 1);
    let ReceiveDamageCall {
        packet,
        attack_flag,
        extra,
        out_init_bits,
    } = &calls[0];
    // 九域已证面（+0x08 未闭合不承载——结构上无该字段）。
    assert_eq!(packet.source, UnitRef::new(UNIT_RAW)); // +0x00 源=解析产物
    assert_eq!(packet.weapon_type, 2); // +0x04
    assert_eq!(packet.flags, 0x101); // +0x0c（T,T 组合）
    assert_eq!(packet.amount, -75.5); // +0x10（负值过门）
    assert_eq!(packet.dt_bitmask, 0x10); // +0x14（dt=4）
    assert_eq!(packet.slot_18, 0.0); // +0x18（DAT_6fbb81d4 钉值）
    assert_eq!(packet.slot_18.to_bits(), 0); // 钉值字节面
    assert_eq!(packet.slot_1c, 0); // +0x1c
    assert_eq!(packet.attack_type, 3); // +0x20（入口后写）
                                       // 调用形状（vt+0x120 四实参中入口可控三面）。
    assert!(!*attack_flag); // param_3 恒 false
    assert_eq!(*extra, 0.0); // param_4 恒 0.0
    assert_eq!(*out_init_bits, 0x100); // out 初值 dword 0x100（位型）
                                       // 目标=widget 解析产物。
    assert!(matches!(
        &host.log[2],
        Call::Receive { target, .. } if *target == WidgetRef::new(WIDGET_RAW)
    ));

    // amount 指针形位拷贝：+0.0/-0.0/NaN 原样入包（位级断言；f32::NAN 载荷
    // 跨平台不保证字面量——以输入位型对合；-0.0 钉字面 0x80000000）。
    assert_eq!((-0.0f32).to_bits(), 0x8000_0000);
    for amount in [0.0f32, -0.0, f32::NAN] {
        let mut host = ScriptedHost::new();
        assert!(unit_damage_target(
            &mut host,
            UNIT_HANDLE,
            WIDGET_HANDLE,
            amount,
            false,
            false,
            0,
            0,
            0,
        ));
        let got = host.receive_calls()[0].packet.amount;
        assert_eq!(
            got.to_bits(),
            amount.to_bits(),
            "amount bits preserved: {amount:?}"
        );
        assert!(got.is_nan() == amount.is_nan());
    }
}

/// T7 回执零耦合（asm 0x6f1fabfd MOV EAX,1 紧随 vt 调用）：宿主回执任意值
/// （含非有限）→native 返 true 不变、调用恰一次。
#[test]
fn target_receipt_zero_coupling() {
    let mut host = ScriptedHost::new();
    host.receipt = ReceiveDamageOutcome {
        out_after: f32::NEG_INFINITY,
        applied: -999.0,
    };
    assert!(target_with(&mut host, 0, 0, 0));
    assert_eq!(host.receive_calls().len(), 1);
}

/// T8 Point 门界+零 widget 解析（common.j 参数序原文无 widget 参）：同门矩阵
/// +单位失败短路；log 恒无 ResolveWidget。
#[test]
fn point_gates_and_no_widget_resolution() {
    let in_bounds = [(0u32, 0u32, 0u32), (7, 0x8000_0000, 0x18)];
    for (at, dt, wt) in in_bounds {
        let mut host = ScriptedHost::new();
        assert!(point_with(&mut host, -1.0, at, dt, wt));
        assert_eq!(host.area_calls(), 1, "exactly one area call");
        assert!(
            !host
                .log
                .iter()
                .any(|c| matches!(c, Call::ResolveWidget { .. })),
            "point entry never resolves widgets"
        );
    }
    let out_of_bounds = [
        (8u32, 0u32, 0u32),
        (0, 0x8000_0001, 0),
        (0, 0xFFFF_FFFF, 0),
        (0, 0, 0x19),
    ];
    for (at, dt, wt) in out_of_bounds {
        let mut host = ScriptedHost::new();
        assert!(!point_with(&mut host, -1.0, at, dt, wt));
        assert_eq!(host.area_calls(), 0, "zero area calls");
    }
    // 单位解析失败：只发生单位解析，零域调用。
    let mut host = ScriptedHost::new();
    host.fail_unit = true;
    assert!(!point_with(&mut host, -1.0, 0, 0, 0));
    assert_eq!(
        host.log,
        vec![Call::ResolveUnit {
            handle: UNIT_HANDLE,
            ok: false
        }]
    );
}

/// T9 delay 实际分支条件（COMISS 0.0,[delay]+JC）：CF=0（0.0≥delay，含
/// -0.0/-∞）→即时；CF=1（0.0<delay，**含 NaN unordered**）→延迟。
#[test]
fn point_delay_branch_conditions() {
    let immediate_cases = [0.0f32, -0.0, -1.0, f32::NEG_INFINITY];
    for delay in immediate_cases {
        let mut host = ScriptedHost::new();
        assert!(point_with(&mut host, delay, 0, 0, 0), "delay={delay:?}");
        assert_eq!(host.area_calls(), 1);
        assert!(
            matches!(host.log[1], Call::Immediate(_)),
            "delay={delay:?} must take immediate branch"
        );
    }
    let deferred_cases = [0.5f32, 1.0, f32::INFINITY, f32::NAN];
    for delay in deferred_cases {
        let mut host = ScriptedHost::new();
        assert!(point_with(&mut host, delay, 0, 0, 0), "delay={delay:?}");
        assert_eq!(host.area_calls(), 1);
        assert!(
            matches!(host.log[1], Call::Deferred(_)),
            "delay={delay:?} must take deferred branch (NaN=unordered CF=1)"
        );
    }
}

/// T10 Point 请求形状（参数序原文 delay,radius,x,y,amount 逐字段不串扰）+
/// 两域各自注入形状（即时无 delay 面/延迟含 delay 面；flags/dt/attacktype/
/// source 同契约）。
#[test]
fn point_request_shapes() {
    // 即时分支（delay=-1.0 强制）。
    let mut host = ScriptedHost::new();
    assert!(unit_damage_point(
        &mut host,
        UNIT_HANDLE,
        -1.0,
        250.0,
        100.0,
        -200.0,
        75.0,
        true,
        false,
        1,
        0,
        0,
    ));
    match &host.log[1] {
        Call::Immediate(req) => {
            assert_eq!(req.x, 100.0);
            assert_eq!(req.y, -200.0);
            assert_eq!(req.radius, 250.0);
            assert_eq!(req.amount, 75.0);
            assert_eq!(req.dt_bitmask, 0x1); // dt=0
            assert_eq!(req.flags, 0x100); // (T,F)
            assert_eq!(req.attack_type, 1);
            assert_eq!(req.source, UnitRef::new(UNIT_RAW));
        }
        other => panic!("expected Immediate, got {other:?}"),
    }

    // 延迟分支（delay=1.0>0）：位置不串扰（delay/radius/x/y/amount=1/2/3/4/5）。
    let mut host = ScriptedHost::new();
    assert!(unit_damage_point(
        &mut host,
        UNIT_HANDLE,
        1.0,
        2.0,
        3.0,
        4.0,
        5.0,
        false,
        true,
        6,
        31,
        0x18,
    ));
    match &host.log[1] {
        Call::Deferred(req) => {
            assert_eq!(req.delay, 1.0);
            assert_eq!(req.x, 3.0);
            assert_eq!(req.y, 4.0);
            assert_eq!(req.radius, 2.0);
            assert_eq!(req.amount, 5.0);
            assert_eq!(req.dt_bitmask, 0x8000_0000); // dt=31
            assert_eq!(req.flags, 0x1); // (F,T)
            assert_eq!(req.attack_type, 6);
            assert_eq!(req.source, UnitRef::new(UNIT_RAW));
        }
        other => panic!("expected Deferred, got {other:?}"),
    }
}

/// T11 Point flags 四组合+dt 移位（与 Target 独立计算面——防抄写漂移）。
#[test]
fn point_flags_and_dt_bitmask() {
    let flag_cases = [
        (false, false, 0u32),
        (false, true, 0x1),
        (true, false, 0x100),
        (true, true, 0x101),
    ];
    for (attack, ranged, want) in flag_cases {
        let mut host = ScriptedHost::new();
        assert!(unit_damage_point(
            &mut host,
            UNIT_HANDLE,
            0.0,
            1.0,
            0.0,
            0.0,
            1.0,
            attack,
            ranged,
            0,
            0,
            0,
        ));
        match &host.log[1] {
            Call::Immediate(req) => assert_eq!(req.flags, want),
            other => panic!("expected Immediate, got {other:?}"),
        }
    }
    let dt_cases = [(31u32, 0x8000_0000u32), (32, 0x1), (0x8000_0000, 0x1)];
    for (dt, want) in dt_cases {
        let mut host = ScriptedHost::new();
        assert!(point_with(&mut host, 0.0, 0, dt, 0));
        match &host.log[1] {
            Call::Immediate(req) => assert_eq!(req.dt_bitmask, want, "dt={dt:#x}"),
            other => panic!("expected Immediate, got {other:?}"),
        }
    }
}

/// T12 锚钉值（E-0240 班A/B/D raw 地址与常量对合）。
#[test]
fn anchors_pinned_to_evidence() {
    use damage_va::*;
    assert_eq!(UNIT_DAMAGE_TARGET, 0x6f1f_ab70); // 班A 入口
    assert_eq!(UNIT_DAMAGE_POINT, 0x6f1f_aa80); // 班A 入口
    assert_eq!(RESOLVE_UNIT, 0x6f1d_1550); // 班B 解析器对
    assert_eq!(RESOLVE_WIDGET, 0x6f1d_17d0);
    assert_eq!(WIDGET_DAMAGE_DATA_CTOR, 0x6f68_5690); // 班B 构造器
    assert_eq!(IMMEDIATE_AREA_DOMAIN, 0x6f6b_19e0); // 班B 即时域
    assert_eq!(DEFERRED_AREA_TRAMPOLINE, 0x6f1d_f4d0); // 班B 延迟跳板
    assert_eq!(DEFERRED_AREA_DOMAIN, 0x6f6b_3250); // 主摘要① 延迟域
    assert_eq!(DEFERRED_FILL, 0x6f6b_5b10); // 班D 填充体
    assert_eq!(DEFERRED_SUBSCRIBE, 0x6f04_3700); // 班D 订阅入队
    assert_eq!(DEFER_POOL_TAG, 0x6464_6d67); // FUN_6f6b47e0 返回值
    assert_eq!(DEFER_SUBSCRIBE_KEY, 0x000d_01c1); // 订阅键
    assert_eq!(VT_RECEIVE_DAMAGE, 0x120); // 承伤虚槽
    assert_eq!(RECEIVE_OUT_INIT_BITS, 0x100); // out 初值 dword
    assert_eq!(AREA_DOMAIN_CONST, 0xfdd1_f00e); // 两域注入常量
    assert_eq!(FLAG_ATTACK, 0x100);
    assert_eq!(FLAG_RANGED, 0x1);
}

/// Target 入口便捷壳（门测试固定 amount/attack/ranged）。
fn target_with(
    host: &mut ScriptedHost,
    attack_type: u32,
    damage_type: u32,
    weapon_type: u32,
) -> bool {
    unit_damage_target(
        host,
        UNIT_HANDLE,
        WIDGET_HANDLE,
        10.0,
        false,
        false,
        attack_type,
        damage_type,
        weapon_type,
    )
}

/// Point 入口便捷壳（门测试固定 delay<0=即时+几何参数）。
fn point_with(
    host: &mut ScriptedHost,
    delay: f32,
    attack_type: u32,
    damage_type: u32,
    weapon_type: u32,
) -> bool {
    unit_damage_point(
        host,
        UNIT_HANDLE,
        delay,
        100.0,
        0.0,
        0.0,
        10.0,
        false,
        false,
        attack_type,
        damage_type,
        weapon_type,
    )
}
