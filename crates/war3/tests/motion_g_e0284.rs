//! E-0284 G 清单消费验收（w25 R12；运动链 G1/G2/G4/G7/G9/G10 六面）。
//!
//! 证据=e0284.md+summaries/e0284a-motion-g.txt（asm 权威）。G6/G8/G11
//! 沿留、G12 归 B7 不动（本测试不含）。

use war3::world_runtime::motion_exec::{
    clamp_bits, clamp_pentad, ensure_scheduled, load_setup_b, load_setup_reset, prestep_detach,
    set_anchor_current, tail_dispatch, AgileAnchorObj, MotionCells, MotionComp, MotionQueue,
    QueueEntry, ANCHOR_INVALID_BITS, CUNIT_VT_118, CUNIT_VT_E4, DISPATCH_KEY_40190065,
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
#[test]
fn g4a_prestep_detach() {
    let mut queue = MotionQueue::default();
    queue.entries.push(QueueEntry {
        due: 1.0,
        serial: 7,
        comp: 0x11,
        flags: 0x2_0000,
    });
    let mut comp = MotionComp::default();
    comp.queue_entry = Some(0);
    assert!(prestep_detach(&mut comp, &mut queue), "非空→摘链");
    assert_eq!(comp.queue_entry, None, "comp+0x1c 置空");
    assert_eq!(queue.entries[0].flags, 0x3_0000, "|=0x10000 挂起旗");
    assert!(!prestep_detach(&mut comp, &mut queue), "空→无操作");
}

/// G4 预步 b：sched_link==0→惰建请求（zero cell+fourCC 0x706a7e65）；
/// ≠0→None。
#[test]
fn g4b_ensure_sched() {
    let cells = MotionCells {
        zero_cell: 0.5,
        ..Default::default()
    };
    let mut comp = MotionComp::default();
    let req = ensure_scheduled(&comp, &cells).expect("+0x20==0→惰建");
    assert_eq!(req.key, 0x706a_7e65);
    assert_eq!(req.zero_cell, 0.5, "BSS 零镜像经 cells 供给");
    comp.sched_link = 1;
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
/// 失败勘误承载）；+0x118=0x6f66b120（未档）。
#[test]
fn g10_cunit_vt_slots() {
    assert_eq!(CUNIT_VT_E4, 0x6f65_0050);
    assert_eq!(CUNIT_VT_118, 0x6f66_b120);
}
