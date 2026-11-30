//! E-0284 G 清单消费验收（w25 R12 六面+w40 增补二 G8/G10vt118）。
//!
//! 证据=e0284.md+summaries/e0284a-motion-g.txt（asm 权威）+增补二
//! （job e0284b/c raw）。G6/G11/G12=销案/负观察注记（e0284.md 增补二），
//! 无行为面。
//!
//! 2026-11-26（E-0250 增补四消费，B2 写码窗）：comp+0x1c／+0x20 两指针槽改
//! 以条目 serial 身份承载（增补四事实W），`QueueEntry` 增 t′／argC／槽位
//! 三域——断言语义不变。
//!
//! 适用范围（E-0250 增补五事实 AD；2026-11-30 改标）：本文件各面（clamp 装配／
//! 锚域／预步／键分发／装载 setup）属**弹道／驱动体的运动步进**及其供给层，
//! 不是引擎单位行走的还原口径。G1 的 `clamp_bits` 六指令＝世界→provider 位形
//! （增补五事实 AA；换算原语与位级向量见 `motion_mapdomain_e0250`）。

use war3::world_runtime::motion_exec::{
    clamp_bits, clamp_pentad, deferred_step, ensure_scheduled, load_setup_b, load_setup_reset,
    prestep_detach, set_anchor_current, tail_dispatch, vt118_mixed_read, AgileAnchorObj,
    DeferredMotionState, DeferredOutcome, EntrySlot, MotionCells, MotionComp, MotionQueue,
    QueueEntry, Vt118Inputs, ANCHOR_INVALID_BITS, CUNIT_VT_118, CUNIT_VT_E4, DISPATCH_KEY_40190065,
};

/// G1 位级 clamp：手算位向量（公式同构复核——正正常数=指数域缩放、
/// 正次正规→0、负号位洗除）。
#[test]
fn g1_clamp_bits_vectors() {
    // 1.0 (0x3F800000)+0xfd800000=0x3D000000（2^-5）；t1^b 同号保留。
    assert_eq!(clamp_bits(1.0).to_bits(), 0x3d00_0000);
    // 0.5 → 0x3C800000（2^-6）。
    assert_eq!(clamp_bits(0.5).to_bits(), 0x3c80_0000);
    // 2.0 (0x40000000) → 0x3D800000（2^-4）。
    assert_eq!(clamp_bits(2.0).to_bits(), 0x3d80_0000);
    // 4.0 → 0x3E000000（2^-3）。
    assert_eq!(clamp_bits(4.0).to_bits(), 0x3e00_0000);
    // 8.0 → 0x3E800000（2^-2）。
    assert_eq!(clamp_bits(8.0).to_bits(), 0x3e80_0000);
    // 正次正规（bits<0x00800000）：t1=+0xfd000000 后符号位 1，与 b 异号
    // →掩码 0 → 0.0。
    let tiny = f32::from_bits(0x0000_0af0);
    assert_eq!(clamp_bits(tiny).to_bits(), 0, "正次正规归零");
    // -1.0 (0xBF800000)：t1=0xBC800000 同负号 →保留 t2=0xBD000000
    // （=−0.03125——负正常数同缩放、符号保留；asm 位型直录）。
    assert_eq!(clamp_bits(-1.0).to_bits(), 0xbd00_0000, "负正常数同缩放");
}

/// G1 五连装配：臂 1（v9=clamp(cfg70)）与臂 2（v9=clamp(p4)）分派。
#[test]
fn g1_pentad_two_arms() {
    let a1 = clamp_pentad(1.0, 0.5, 2.0, 4.0, 8.0, false);
    assert_eq!(a1.v9.to_bits(), 0x3d00_0000, "臂 1 v9=clamp(cfg70)");
    assert_eq!(a1.cfg70.to_bits(), 0x3d00_0000);
    assert_eq!(a1.cfg6c.to_bits(), 0x3c80_0000, "fba0 第三实参源");
    assert_eq!(a1.p4.to_bits(), 0x3d80_0000);
    assert_eq!(a1.p5.to_bits(), 0x3e00_0000);
    assert_eq!(a1.p1.to_bits(), 0x3e80_0000);
    let a2 = clamp_pentad(1.0, 0.5, 2.0, 4.0, 8.0, true);
    assert_eq!(a2.v9.to_bits(), 0x3d80_0000, "臂 2 v9=clamp(p4)");
}

/// G2 步进锚写：Some 对→位对直写；None→双槽 0xFFFFFFFF（NaN 位型无效
/// 锚）；返恒 1。
#[test]
fn g2_anchor_write_dual() {
    let mut comp = MotionComp::default();
    assert_eq!(set_anchor_current(&mut comp, Some([2.0, 3.0])), 1);
    assert_eq!(comp.anchor_current, [2.0f32.to_bits(), 3.0f32.to_bits()]);
    assert_eq!(set_anchor_current(&mut comp, None), 1);
    assert_eq!(comp.anchor_current, [ANCHOR_INVALID_BITS; 2]);
    assert!(
        f32::from_bits(comp.anchor_current[0]).is_nan(),
        "无效锚=NaN 位"
    );
}

/// G4 预步 a：队条目非空→|=0x10000 挂起旗+摘链；空→无操作。
/// （2026-11-26：comp+0x1c＝条目 serial 身份。）
#[test]
fn g4a_prestep_detach() {
    let mut queue = MotionQueue::default();
    queue.entries.push(QueueEntry {
        due: 1.0,
        interval: 1.0,
        serial: 7,
        comp: 0x11,
        argc: 0,
        flags: 0x2_0000,
        slot: EntrySlot::Timer,
    });
    let mut comp = MotionComp::default();
    comp.timer_entry = Some(7);
    assert!(prestep_detach(&mut comp, &mut queue), "非空→摘链");
    assert_eq!(comp.timer_entry, None, "comp+0x1c 置空");
    assert_eq!(queue.entries[0].flags, 0x3_0000, "|=0x10000 挂起旗");
    assert!(!prestep_detach(&mut comp, &mut queue), "空→无操作");
}

/// G4 预步 b：sched_entry 空→惰建请求（zero cell+fourCC 0x706a7e65）；
/// 已挂→None。
#[test]
fn g4b_ensure_sched() {
    let cells = MotionCells {
        zero_cell: 0.5,
        ..Default::default()
    };
    let mut comp = MotionComp::default();
    let req = ensure_scheduled(&comp, &cells).expect("+0x20==0→惰建");
    assert_eq!(req.key, 0x706a_7e65);
    assert_eq!(req.zero_cell, 0.5, "BSS 零元经 cells 供给");
    comp.sched_entry = Some(1);
    assert!(ensure_scheduled(&comp, &cells).is_none(), "已挂→无操作");
}

/// G7+G1 尾段：vt+0x14 结果→param_7 覆写→键 0x40190065 分发调用形。
#[test]
fn g7_tail_dispatch() {
    let d = tail_dispatch(7, None, 0x42);
    assert_eq!(d.key, DISPATCH_KEY_40190065);
    assert_eq!(d.target, 0x42);
    assert_eq!(d.result, 7, "vt 结果直传");
    let d2 = tail_dispatch(7, Some(9), 0x42);
    assert_eq!(d2.result, 9, "param_7≠0 覆写");
}

/// G9 装载 setup 双体：复位对；param_1==0 维持复位；AGILE 命中→
/// {+0x14,+0x18} 锚对；解析 miss→复位对。
#[test]
fn g9_load_setup_dual() {
    let invalid = [ANCHOR_INVALID_BITS; 2];
    assert_eq!(load_setup_reset(), invalid, "setup_a 复位");
    assert_eq!(load_setup_b(false, None), invalid, "param_1==0 维持复位");
    let obj = AgileAnchorObj { x: 1.0, y: 2.0 };
    assert_eq!(
        load_setup_b(true, Some(&obj)),
        [1.0f32.to_bits(), 2.0f32.to_bits()],
        "tag 0x2b61676c 命中→+0x14/+0x18 锚对"
    );
    assert_eq!(load_setup_b(true, None), invalid, "解析 miss→复位对");
}

/// G10 vt 槽值钉：+0xe4=0x6f650050（渲染位置同体=速度 getter 假说
/// 失败勘误承载）；+0x118=0x6f66b120（增补二定谳=混合双域读出器）。
#[test]
fn g10_cunit_vt_slots() {
    assert_eq!(CUNIT_VT_E4, 0x6f65_0050);
    assert_eq!(CUNIT_VT_118, 0x6f66_b120);
}

/// G10 vt+0x118 混合双域读出器（FUN_6f66b120 体序）：默认 +0x228；
/// GetOrAdd 命中→双覆写；门 0x1fc==0x20∧0x280&0x20→+0x22c 源，
/// 否则 +0x228 源（覆写后）。
#[test]
fn g10_vt118_mixed_read() {
    let base = Vt118Inputs {
        dom_228: 1.0,
        dom_22c: 2.0,
        get_or_add_hit: false,
        override_22c: 3.0,
        override_228: 4.0,
        dom_1fc: 0x20,
        dom_280: 0x20,
    };
    // 门过（0x1fc==0x20∧0x280&0x20）→+0x22c 源；未命中→初值 2.0。
    assert_eq!(
        vt118_mixed_read(&base),
        2.0,
        "门过→22c 源（GetOrAdd 未命中=初值）"
    );
    // 门过+命中→覆写 22c 值。
    let hit = Vt118Inputs {
        get_or_add_hit: true,
        ..base
    };
    assert_eq!(vt118_mixed_read(&hit), 3.0, "门过→22c 覆写值");
    // 门左败（0x1fc≠0x20）→+0x228 源。
    let gate_l = Vt118Inputs {
        dom_1fc: 0x10,
        ..hit
    };
    assert_eq!(vt118_mixed_read(&gate_l), 4.0, "门左败→228 覆写值");
    // 门右败（0x280&0x20==0）→+0x228 源。
    let gate_r = Vt118Inputs {
        dom_280: 0x10,
        ..hit
    };
    assert_eq!(vt118_mixed_read(&gate_r), 4.0, "门右败→228 覆写值");
    // 两门败+未命中→默认 +0x228 初值。
    let plain = Vt118Inputs {
        dom_1fc: 0x10,
        dom_280: 0x00,
        get_or_add_hit: false,
        ..base
    };
    assert_eq!(vt118_mixed_read(&plain), 1.0, "全败→228 初值");
}

/// G8 延迟体步进（FUN_6f6b2480 体序）：门关/计数归零/到达脱离/目标
/// miss→Finalize 四支；存活→Reapply（bit3 决定 cb_arg）+计数递减序。
#[test]
fn g8_deferred_step_gates() {
    let eps = 0.001f32;
    let mk = |count: u32, speed: f32, cb: f32, bit3: bool| DeferredMotionState {
        count,
        speed,
        callback_value: cb,
        flag8_bit3: bit3,
    };

    // 门关→Finalize（计数不动）。
    let mut st = mk(3, 1.0, 1.0, false);
    assert_eq!(
        deferred_step(&mut st, false, eps, true, 7),
        DeferredOutcome::Finalize
    );
    assert_eq!(st.count, 3, "门关不递减");

    // 计数归零→Finalize（3→2 存活；1→0 终局）。
    let mut st = mk(1, 1.0, 1.0, false);
    assert_eq!(
        deferred_step(&mut st, true, eps, true, 7),
        DeferredOutcome::Finalize
    );
    assert_eq!(st.count, 0, "归零支");

    // 到达脱离双门：|speed|≥ε ∧ |cb|<ε→Finalize。
    let mut st = mk(5, 1.0, 0.0, false);
    assert_eq!(
        deferred_step(&mut st, true, eps, true, 7),
        DeferredOutcome::Finalize
    );
    assert_eq!(st.count, 4, "递减先行");

    // |speed|<ε→跳过双门→按目标定。
    let mut st = mk(5, 0.0, 0.0, false);
    assert_eq!(
        deferred_step(&mut st, true, eps, false, 7),
        DeferredOutcome::Finalize,
        "低速+目标 miss→终局"
    );

    // 目标 miss→Finalize。
    let mut st = mk(5, 1.0, 1.0, false);
    assert_eq!(
        deferred_step(&mut st, true, eps, false, 7),
        DeferredOutcome::Finalize
    );

    // 存活+目标 hit→Reapply；bit3=false→cb_arg=None（体尾 uVar8=0）。
    let mut st = mk(2, 1.0, 1.0, false);
    assert_eq!(
        deferred_step(&mut st, true, eps, true, 0xAB),
        DeferredOutcome::Reapply { cb_arg: None }
    );
    assert_eq!(st.count, 1);

    // bit3=true→cb_arg=目标 vt+0xb8 返回值透传。
    let mut st = mk(2, 0.5, 2.0, true);
    assert_eq!(
        deferred_step(&mut st, true, eps, true, 0xAB),
        DeferredOutcome::Reapply { cb_arg: Some(0xAB) }
    );
}
