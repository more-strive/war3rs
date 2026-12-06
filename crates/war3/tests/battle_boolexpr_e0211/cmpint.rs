//! 比较包装钉值（E-0211 增补Z-2 Z-2§5 F0.jt／F6.cmpops／cmpfloat／cmpint／
//! cmpint2／int2f＋U-VE-2 消费，2026-12-06）：比较核 0x6f1e0540 六 op 跳表
//! 0x6f1e0618（索引=op−0x80101、越界 ja→0）；EQ=|a−b|<ε2 严格、NE=|a−b|≥ε1
//! 含等；整数线包装 CMP_INT 0x6f259e60＝int→float 经 INT2F 0x6f053b90 在包装
//! 内转换、**op==0x80106 早退恒真**（不转换不比较）。
//!
//! 预期值＝`evidence/summaries/e0211-boolexpr-ev2-emu.txt` §F0/§F6 行机械解析；
//! 向量之外的输入（大数舍入、NaN 域）未取证——不加断言（登记）。串线写监视
//! 整线仍无产品调用方（E-0242 U-VE-3 沿留）——不动。

use war3::script_runtime::variable_events::{
    compare, compare_int_wrapped, EPS_EQUAL, EPS_NOT_EQUAL,
};

/// F6.cmpops：六 op 于 (值 6.0, 阈 5.0)→[0,0,0,1,1,1]；0x80100 越界（索引 −1
/// ja）→0。
#[test]
fn f6_cmpops_six_ops_and_out_of_range() {
    let (v, b) = (6.0f32, 5.0f32);
    let got: Vec<bool> = (0x80101u32..=0x80106).map(|op| compare(op, v, b)).collect();
    assert_eq!(
        got,
        vec![false, false, false, true, true, true],
        "LT,LE,EQ·ε2,GE,GT,NE·ε1"
    );
    assert!(
        !compare(0x80100, v, b),
        "越界 op→0（switch 无 default 直落）"
    );
}

/// F0.eps／F6.cmpfloat：EQ＝|a−b|<ε2 严格——差 1e-9→1、2.5e-7→0；
/// ε2 位型钉 0x3456BF95。
#[test]
fn f6_cmpfloat_eq_strict_epsilon2() {
    assert_eq!(EPS_EQUAL, f32::from_bits(0x3456_BF95), "ε2 位型钉");
    assert!(compare(0x80103, 5.0 + 1e-9, 5.0), "diff=1e-9<ε2 ⇒ EQ=1");
    assert!(
        !compare(0x80103, 5.0 + 2.5e-7, 5.0),
        "diff=2.5e-7≥ε2 ⇒ EQ=0"
    );
    assert!(compare(0x80103, 5.0, 5.0), "diff=0 → EQ=1");
}

/// F6.cmpfloat：NE＝|a−b|≥ε1 含等——0.002f32−0.001f32 邻值差精确＝ε1 →1、
/// 差 1e-7／1e-4→0；ε1 位型钉 0x3A83126F。
#[test]
fn f6_cmpfloat_ne_ge_epsilon1() {
    assert_eq!(EPS_NOT_EQUAL, f32::from_bits(0x3A83_126F), "ε1 位型钉");
    // 软浮点减 0x6f0528b0 邻值差精确：0.002f32−0.001f32＝ε1（f32 可精确表示）。
    let diff = 0.002f32 - 0.001f32;
    assert_eq!(diff, EPS_NOT_EQUAL, "邻值差精确＝ε1");
    assert!(compare(0x80106, 0.002, 0.001), "diff==ε1 ⇒ NE=1（≥ 含等）");
    assert!(!compare(0x80106, 5.0 + 1e-7, 5.0), "diff=1e-7<ε1 ⇒ NE=0");
    assert!(!compare(0x80106, 5.0 + 1e-4, 5.0), "diff=1e-4<ε1 ⇒ NE=0");
    assert!(!compare(0x80106, 5.0, 5.0), "diff=0<ε1 ⇒ NE=0");
}

/// F6.cmpint：CMP_INT(reg{op=GT}, 值 6) ⇒ INT2F(6)=6.0f 后同核＝1（int→float
/// 转换站在包装内）；LT 同形为假。
#[test]
fn f6_cmpint_converts_then_compares() {
    assert!(
        compare_int_wrapped(0x80105, 6, 5.0),
        "INT2F(6)=6.0 → GT(6.0,5.0)=1"
    );
    assert!(
        !compare_int_wrapped(0x80101, 6, 5.0),
        "INT2F(6)=6.0 → LT(6.0,5.0)=0"
    );
    assert!(compare_int_wrapped(0x80104, 6, 5.0), "GE 同核面");
}

/// F6.cmpint2：op==0x80106 ⇒ 不转换不比较恒返 1（真体 [esi+0x34]==0x80106
/// 早退）——整数线 NE 订阅对任意写入恒命中。
#[test]
fn f6_cmpint2_ne_early_return_one() {
    assert!(
        compare_int_wrapped(0x80106, 7, 7.0),
        "值=阈：恒 1（不比较）"
    );
    assert!(compare_int_wrapped(0x80106, 0, 0.0), "恒 1（早退在转换前）");
    assert!(compare_int_wrapped(0x80106, -42, 0.0), "恒 1");
}

/// F6.int2f（U-VE-2 位型定谳）：INT2F 0→0x00000000、6→0x40C00000、−3→
/// 0xC0400000——产品 `new as f32` 三条位级钉（量级归一 FUN_6f052b50＝标准
/// int→float；大数舍入未取证不加断言）。
#[test]
fn f6_int2f_bit_patterns() {
    assert_eq!((0i32 as f32).to_bits(), 0x0000_0000);
    assert_eq!((6i32 as f32).to_bits(), 0x40C0_0000);
    assert_eq!((-3i32 as f32).to_bits(), 0xC040_0000);
}

/// 产品路径钉：GameStateEventRegistry::integer_write_hits 经 CMP_INT 包装——
/// NE 订阅（含 gs==2 覆写例键 0x80106）对任意写入命中；GT 订阅值=阈不命中
/// （转换后同核）。
#[test]
fn integer_write_hits_routes_through_cmp_int_wrapper() {
    use war3::script_runtime::trigger_host::TriggerHost;
    use war3::script_runtime::variable_events::GameStateEventRegistry;

    let mut host = TriggerHost::new();
    let t = host
        .call("CreateTrigger", &[])
        .unwrap_or_else(|e| panic!("CreateTrigger: {e:?}"))
        .expect("CreateTrigger 属触发器域")
        .value;
    let mut reg = GameStateEventRegistry::new();
    // limitop 五=NOT_EQUAL → op_key=0x80106。
    let ne = reg.register(&host, t, 0, 5, 5.0).expect("在域注册");
    assert_eq!(ne.op_key, 0x80106);
    // 值=阈（旧 compare 面=假；CMP_INT 早退面=真）。
    let hits: Vec<_> = reg.integer_write_hits(0, 5).collect();
    assert_eq!(hits.len(), 1, "NE 订阅经 CMP_INT 早退恒命中");
    assert_eq!(hits[0].seq, ne.seq);

    // GT 订阅（limitop 四 → 0x80105）：值 5（=阈 5.0）不命中、值 6 命中。
    let gt = reg.register(&host, t, 0, 4, 5.0).expect("在域注册");
    assert!(
        reg.integer_write_hits(0, 5).collect::<Vec<_>>().len() == 1,
        "仅 NE 面"
    );
    let hits: Vec<_> = reg.integer_write_hits(0, 6).collect();
    assert_eq!(hits.len(), 2, "GT 命中＋NE 恒命中（注册序）");
    assert_eq!(hits[0].op_key, ne.op_key, "保序＝注册序（NE 先注册）");
    assert_eq!(hits[1].op_key, gt.op_key, "保序＝注册序（GT 后注册）");
}
