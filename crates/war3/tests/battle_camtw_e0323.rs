//! E-0323 增补 CAM-EV 补间引擎消费验收（CAM-W 纯消费写码窗 R225，对局线——
//! 零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读）。
//!
//! 权威面＝`docs/evidence/e0323.md`「增补 CAM-EV」（battle 台账 R223，61da56c1）
//! ⑴–⑾；预期值一律机械解析/机械转录（不手抄不取自产品输出）：
//! - `evidence/summaries/e0323-camtw-static.txt`（sha256 钉值，PASS=68）
//!   T4（2e-7 门/FLT_MAX 缺省链）／T5（桶键/'+agl' 门/复位体）／T6（求值核
//!   站链/eps）／T9（flag 门/sqrt）；
//! - `evidence/summaries/e0323-camtw-emu.txt`（sha256 钉值，PASS=28）
//!   B1 V1–V5 构造真字节／B2 W1–W6 求值核真字节／B5 R5–R7 旋转真字节；
//! - 探针 `evidence/parsers/probe_e0323_camtw_static.py`（`7af09ec0…5e49a`）/
//!   `probe_e0323_camtw_emu.py`（`4d2b0f7e…17ea34`）＝模型来源（W 向量布局、
//!   V 容差、R7 矩阵位值逐句转录自探针源）；
//! - 产品消费面＝`camstate::GameCamera`（set_field/advance 补间门——CAM-EV ⑴
//!   构造面补全：负时长反向步进非立断）＋`camstate::tween_registry`（注册表/
//!   求值核/FLT_MAX 哨兵门/旋转积分面转录）。
//! 声明：钉值机械引用／模型逐句转录；消费窗零 REA job。全量未跑（多窗口令
//! 2026-12-05）——本套件为定向套件。

mod common;

use std::path::Path;

use common::sha256;
use war3::camstate::{
    axis_angle_matrix_seed_z, dequantize_key, rotate_offset_compose, select_bucket,
    shortest_arc_diff_6f11fe70, tween_angle_delta, tween_attr_read,
    tween_offsets::{
        AGL_TYPE_TAG, ATTR_BIAS, ATTR_CLAMP_HI, ATTR_CLAMP_LO, ATTR_COMMITTED_KEY,
        ATTR_COMMITTED_VALUE, ATTR_SCALE, ATTR_SIGN, BUCKET_KEY_HI, BUCKET_KEY_LO, BUCKET_NEGATIVE,
        BUCKET_POSITIVE, CONTAINER_GLOBAL, SLOT_LIVE_KEY, SLOT_LIVE_VALUE, SLOT_RATE, SLOT_SEQ,
    },
    tween_store_duration, wrap_angle_0_2pi, wrap_angle_quirk_6f3426a0, AttrRecord, FieldOutcome,
    GameCamera, TweenBucket, TweenSlot, EVAL_EPS, FLT_MAX_SENTINEL_BITS, TWEEN_DURATION_MIN_ABS,
};

const SHA_SUMMARY_STATIC: &str = "8e83a4f6d80fe3b7dd72a007030ecaf5588743134a2adb3e6cf00ad43c7e786b";
const SHA_SUMMARY_EMU: &str = "9341ae362edde4862887600e443ca39dce603ee2ad3cf6df644d0a3d660ab901";
const SHA_PROBE_STATIC: &str = "7af09ec06c3d8451b26b043d5742ce53264a71efaf36536ec3888869bf35e49a";
const SHA_PROBE_EMU: &str = "4d2b0f7ececdfb449b6e24ecc825c80bc28f710e6bca9d739c2b19bcbb17ea34";
const SUMMARY_STATIC: &str = "evidence/summaries/e0323-camtw-static.txt";
const SUMMARY_EMU: &str = "evidence/summaries/e0323-camtw-emu.txt";
const PROBE_STATIC: &str = "evidence/parsers/probe_e0323_camtw_static.py";
const PROBE_EMU: &str = "evidence/parsers/probe_e0323_camtw_emu.py";

fn repo_root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_evidence(rel: &str) -> Vec<u8> {
    std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

fn sha256_lf_hex(bytes: &[u8]) -> String {
    // LF 归一后再哈希（e0231/e0264 同例）。
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    sha256(&lf).iter().map(|b| format!("{b:02x}")).collect()
}

fn evidence_text(rel: &str) -> String {
    String::from_utf8(read_evidence(rel)).unwrap()
}

fn approx(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

/// W 向量 attr 公共布局（emu 探针 §B2 new_eval_machine：scale=1/bias=0/钳
/// ±FLT_MAX=读侧恒等——W1–W5；W6 单独覆写 scale/bias/钳）。
fn w_attr(from_value: f32, from_key: i32) -> AttrRecord {
    AttrRecord {
        sign_field: 1.0,
        committed_value: from_value,
        committed_key: from_key,
        bias: 0.0,
        scale: 1.0,
        clamp_lo: -f32::MAX,
        clamp_hi: f32::MAX,
    }
}

// ===== 证据身份与摘要钉值行（消费前复读） =====

/// 摘要/探针 sha256 钉值＋PASS 计数＋T4/T5/T6/R7 钉值行复读。
#[test]
fn evidence_identity_pins() {
    assert_eq!(
        sha256_lf_hex(&read_evidence(SUMMARY_STATIC)),
        SHA_SUMMARY_STATIC
    );
    assert_eq!(sha256_lf_hex(&read_evidence(SUMMARY_EMU)), SHA_SUMMARY_EMU);
    assert_eq!(
        sha256_lf_hex(&read_evidence(PROBE_STATIC)),
        SHA_PROBE_STATIC
    );
    assert_eq!(sha256_lf_hex(&read_evidence(PROBE_EMU)), SHA_PROBE_EMU);
    let stat = evidence_text(SUMMARY_STATIC);
    let emu = evidence_text(SUMMARY_EMU);
    assert!(stat.contains("[Summary] PASS=68 FAIL=0"), "static 68/68");
    assert!(emu.contains("[Summary] PASS=28 FAIL=0"), "emu 28/28");
    // T4 钉值行：2e-7 常量与 FLT_MAX 哨兵位形。
    assert!(
        stat.contains("2e-7 常量 [0x6fb59468] == 2.0e-7f"),
        "T4 2e-7 行"
    );
    assert!(stat.contains("FLT_MAX(0x7f7fffff)"), "T4 哨兵行");
    assert_eq!(TWEEN_DURATION_MIN_ABS.to_bits(), 2.0e-7_f32.to_bits());
    assert_eq!(FLT_MAX_SENTINEL_BITS, 0x7f7f_ffff);
    // T6 钉值行：eps 常量。
    assert!(stat.contains("eps [0x6fb59394]==1e-4f"), "T6 eps 行");
    assert_eq!(EVAL_EPS.to_bits(), 1e-4_f32.to_bits());
    // T5 钉值行：桶键/'+agl' 门立即数。
    assert!(stat.contains("0x5e6d6f64 / 0x6072636d"), "T5 桶键行");
    assert!(stat.contains("0x2b61676c"), "T5 '+agl' 门行");
    assert_eq!(BUCKET_KEY_HI, 0x5e6d_6f64);
    assert_eq!(BUCKET_KEY_LO, 0x6072_636d);
    assert_eq!(AGL_TYPE_TAG, 0x2b61_676c);
    // 容器拓扑常量（⑷）。
    assert_eq!(CONTAINER_GLOBAL, 0x6fbc_5fb0);
    assert_eq!(BUCKET_POSITIVE, 0x14);
    assert_eq!(BUCKET_NEGATIVE, 0x68);
    assert_eq!(SLOT_LIVE_VALUE, 0x40);
    assert_eq!(SLOT_LIVE_KEY, 0x44);
    assert_eq!(SLOT_RATE, 0x48);
    assert_eq!(SLOT_SEQ, 0x50);
    assert_eq!(ATTR_SIGN, 0x14);
    assert_eq!(ATTR_COMMITTED_VALUE, 0x70);
    assert_eq!(ATTR_COMMITTED_KEY, 0x74);
    assert_eq!(ATTR_BIAS, 0x78);
    assert_eq!(ATTR_SCALE, 0x7c);
    assert_eq!(ATTR_CLAMP_LO, 0x80);
    assert_eq!(ATTR_CLAMP_HI, 0x84);
}

// ===== B1 构造面（set_field 补间门——CAM-EV ⑴ V1–V5） =====

/// V1：field0 cur=1650、SetCameraField(0,5000,dur=−1.0)——负时长进补间；
/// rate=(5000−1650)/(−1.0)=−3350.0 真字节除法；dur 原值透传无 abs 无钳；
/// from=1650（emu V1：tween=1、slot=1、代理槽装 carrier+0x10——模型
/// field_tweens[0] 承载）。
#[test]
fn b1_v1_negative_duration_enters_tween() {
    let mut cam = GameCamera::new([0.0; 3], 0, 0, None);
    cam.fields[0] = 1650.0;
    assert_eq!(cam.set_field(0, 5000.0, -1.0, false), FieldOutcome::Tween);
    let t = cam.field_tween(0).expect("V1 负时长走补间（tween=1）");
    assert_eq!(t.rate.to_bits(), (-3350.0_f32).to_bits(), "V1 rate 真字节");
    assert_eq!(t.duration.to_bits(), (-1.0_f32).to_bits(), "V1 dur 透传");
    assert_eq!(t.from.to_bits(), 1650.0_f32.to_bits(), "V1 from=cur");
}

/// V1 续：负时长反向步进非立断（CAM-EV ⑴ 定谳核心——旧模型
/// `elapsed>=duration` 门对 dur<0 立断与 V1 相抵，已按勘正收窄为 dur>0）。
#[test]
fn b1_v1_reverse_stepping_not_immediate_end() {
    let mut cam = GameCamera::new([0.0; 3], 0, 0, None);
    cam.fields[0] = 1650.0;
    cam.set_field(0, 5000.0, -1.0, false);
    cam.advance(0.1);
    assert!(cam.field_tween(0).is_some(), "负时长补间存续（非立断）");
    // 反向步进=建参运动学直推（rate=−3350/s）：1650+3350×(0.1/−1)。
    let expected = 1650.0_f32 + 3350.0_f32 * (0.1_f32 / -1.0_f32);
    assert_eq!(cam.fields[0].to_bits(), expected.to_bits(), "反向步进值");
    cam.advance(0.9);
    assert!(
        cam.field_tween(0).is_some(),
        "elapsed≥|dur| 亦不终止（终止面=复位体触发时序＝沿留 ㊀）"
    );
}

/// V2：角字段（field2）cur=304°、目标 10°、dur=−2——最短弧 Δ=+66°、
/// rate=Δ/(−2)<0（emu V2 同容差 2e-4）；dur 透传 −2.0。
#[test]
fn b1_v2_angle_field_negative_duration_shortest_arc() {
    let mut cam = GameCamera::new([0.0; 3], 0, 0, None);
    cam.fields[2] = 304.0_f32 * core::f32::consts::PI / 180.0;
    assert_eq!(cam.set_field(2, 10.0, -2.0, true), FieldOutcome::Tween);
    let t = cam.field_tween(2).unwrap();
    let exp_delta = 66.0_f32 * core::f32::consts::PI / 180.0;
    let exp_rate = exp_delta / -2.0_f32;
    assert!(
        (t.rate - exp_rate).abs() < 2e-4 && t.rate < 0.0,
        "V2 rate=Δ/(−2)<0（emu 容差 2e-4）：got={} exp={}",
        t.rate,
        exp_rate
    );
    assert_eq!(t.duration.to_bits(), (-2.0_f32).to_bits(), "V2 dur 透传");
}

/// V3：|dur|<0.001（0.0005）→ 立即写入且不建补间（emu V3：FUN_6f03afb0 站、
/// tween=0、fset=(stat,5000.0)）。
#[test]
fn b1_v3_sub_milli_duration_immediate() {
    let mut cam = GameCamera::new([0.0; 3], 0, 0, None);
    cam.fields[0] = 1650.0;
    assert_eq!(cam.set_field(0, 5000.0, 0.0005, false), FieldOutcome::Set);
    assert_eq!(cam.field_tween(0), None, "V3 零补间");
    assert_eq!(cam.fields[0].to_bits(), 5000.0_f32.to_bits(), "V3 直写");
}

/// V4：field6 正时长对照 rate=(100−0)/2=+50、dur=+2（真字节精确）。
#[test]
fn b1_v4_positive_duration_rate_control() {
    let mut cam = GameCamera::new([0.0; 3], 0, 0, None);
    cam.fields[6] = 0.0;
    assert_eq!(cam.set_field(6, 100.0, 2.0, false), FieldOutcome::Tween);
    let t = cam.field_tween(6).unwrap();
    assert_eq!(t.rate.to_bits(), 50.0_f32.to_bits(), "V4 rate 真字节");
    assert_eq!(t.duration.to_bits(), 2.0_f32.to_bits(), "V4 dur 透传");
}

/// V5：field5 cur=355°→5°、dur=−4——最短弧 Δ=+10°、rate=Δ/(−4)<0（emu V5）。
#[test]
fn b1_v5_wrapped_angle_negative_duration() {
    let mut cam = GameCamera::new([0.0; 3], 0, 0, None);
    cam.fields[5] = 355.0_f32 * core::f32::consts::PI / 180.0;
    assert_eq!(cam.set_field(5, 5.0, -4.0, true), FieldOutcome::Tween);
    let t = cam.field_tween(5).unwrap();
    let exp_rate = (10.0_f32 * core::f32::consts::PI / 180.0) / -4.0_f32;
    assert!(
        (t.rate - exp_rate).abs() < 2e-4 && t.rate < 0.0,
        "V5 rate=Δ/(−4)<0：got={} exp={}",
        t.rate,
        exp_rate
    );
    assert_eq!(t.duration.to_bits(), (-4.0_f32).to_bits(), "V5 dur 透传");
}

// ===== B2 求值核（tween_registry——CAM-EV ⑸ W1–W6 真字节） =====

/// W1：rate=0 → out==f32(live−from)==60.0（第一项真字节；Q 恒等域＋软加）。
#[test]
fn b2_w1_rate_zero_first_term() {
    let slot = TweenSlot {
        live_value: 100.0,
        live_key: 0,
        rate: 0.0,
        seq: 0,
    };
    let attr = w_attr(40.0, 0);
    assert_eq!(
        tween_attr_read(&slot, &attr).to_bits(),
        60.0_f32.to_bits(),
        "W1"
    );
}

/// W2/W3：rate=∓50 → out=60+deq(1000)×(∓50)=−49940/+50060（真字节）；
/// 镜像对拍 out(+50)+out(−50)==2×term1==120.0（第二项严格反号）；
/// deq 钉值 deq(1000)==1000.0f、deq(0)==0.0f。
#[test]
fn b2_w2_w3_negative_rate_mirror() {
    assert_eq!(
        dequantize_key(1000).to_bits(),
        1000.0_f32.to_bits(),
        "W2 deq 钉值"
    );
    assert_eq!(
        dequantize_key(0).to_bits(),
        0.0_f32.to_bits(),
        "deq(0) 钉值"
    );
    let attr = w_attr(40.0, 0);
    let neg = TweenSlot {
        live_value: 100.0,
        live_key: 1000,
        rate: -50.0,
        seq: 0,
    };
    let pos = TweenSlot {
        live_value: 100.0,
        live_key: 1000,
        rate: 50.0,
        seq: 0,
    };
    let out_neg = tween_attr_read(&neg, &attr);
    let out_pos = tween_attr_read(&pos, &attr);
    assert_eq!(out_neg.to_bits(), (-49940.0_f32).to_bits(), "W2 真字节");
    assert_eq!(out_pos.to_bits(), 50060.0_f32.to_bits(), "W3 真字节");
    // 镜像（emu W3 对拍断言同式）。
    let term1 = 100.0_f32 - 40.0_f32;
    assert_eq!(
        (out_neg + out_pos).to_bits(),
        (2.0_f32 * term1).to_bits(),
        "镜像"
    );
}

/// W4：键差 0＋live==from → out==0.0（|Q|<eps=1e-4 → 0.0f 钳＋键差直退）。
#[test]
fn b2_w4_zero_key_diff_eps_clamp() {
    let slot = TweenSlot {
        live_value: 7.0,
        live_key: 500,
        rate: 9.0,
        seq: 0,
    };
    let attr = w_attr(7.0, 500);
    assert_eq!(
        tween_attr_read(&slot, &attr).to_bits(),
        0.0_f32.to_bits(),
        "W4"
    );
}

/// W5：负值桶（attr+0x14=−1.0 → 容器+0x68）——select_bucket 位形判读＋
/// 负桶槽求值 out==f32(200−50)==150.0。
#[test]
fn b2_w5_negative_bucket() {
    assert_eq!(select_bucket(1.0), TweenBucket::Positive);
    assert_eq!(select_bucket(-1.0), TweenBucket::Negative);
    // test [x],0x80000000 位语义：−0.0 位形亦判负桶（非数值比较）。
    assert_eq!(select_bucket(-0.0), TweenBucket::Negative);
    let slot = TweenSlot {
        live_value: 200.0,
        live_key: 0,
        rate: 0.0,
        seq: 0,
    };
    let mut attr = w_attr(50.0, 0);
    attr.sign_field = -1.0;
    assert_eq!(
        tween_attr_read(&slot, &attr).to_bits(),
        150.0_f32.to_bits(),
        "W5"
    );
}

/// W6：scale/bias/钳制面——raw 100×2+1=201 → 钳上界 150.0（emu W6 真字节；
/// 探针注释「raw 200」系笔误，布局值 live=100/from=0 为准）。
#[test]
fn b2_w6_scale_bias_clamp() {
    let slot = TweenSlot {
        live_value: 100.0,
        live_key: 0,
        rate: 0.0,
        seq: 0,
    };
    let mut attr = w_attr(0.0, 0);
    attr.bias = 1.0;
    attr.scale = 2.0;
    attr.clamp_lo = 0.0;
    attr.clamp_hi = 150.0;
    assert_eq!(
        tween_attr_read(&slot, &attr).to_bits(),
        150.0_f32.to_bits(),
        "W6"
    );
}

/// eps 钳面：|第一项|=5e-5 < 1e-4 → 钳 0.0f（[0x6fbb81d4]；W4 钳规则面——
/// 边界等号支 UNPROVEN，见 tween_registry 档头 ④）。
#[test]
fn b2_eps_clamp_sub_threshold() {
    let live = 40.0_f32 + 5.0e-5_f32;
    let slot = TweenSlot {
        live_value: live,
        live_key: 0,
        rate: 0.0,
        seq: 0,
    };
    let attr = w_attr(40.0, 0);
    assert_eq!(
        tween_attr_read(&slot, &attr).to_bits(),
        0.0_f32.to_bits(),
        "eps 钳"
    );
}

// ===== ③ FLT_MAX 哨兵门（tween_store_duration——T4/⑶） =====

/// |dur|<2e-7 → FLT_MAX 哨兵（0x7f7fffff）；边界 2e-7 保留（cmovbe）；原值透传。
/// set_field 入口 0.001 门使域 tween 支不可达——构造契约照录（档头注）。
#[test]
fn flt_max_sentinel_gate() {
    assert_eq!(
        tween_store_duration(1.0e-7_f32).to_bits(),
        FLT_MAX_SENTINEL_BITS,
        "1e-7 → 哨兵"
    );
    assert_eq!(
        tween_store_duration(-1.0e-7_f32).to_bits(),
        FLT_MAX_SENTINEL_BITS,
        "负值按 |dur| 判"
    );
    assert_eq!(
        tween_store_duration(2.0e-7_f32).to_bits(),
        2.0e-7_f32.to_bits(),
        "边界 2e-7 保留"
    );
    assert_eq!(
        tween_store_duration(0.001_f32).to_bits(),
        0.001_f32.to_bits()
    );
    assert_eq!(
        tween_store_duration(-1.0_f32).to_bits(),
        (-1.0_f32).to_bits(),
        "负时长透传"
    );
}

// ===== ① 角度差链单元面（A3 系＋e0213 伪码数据流） =====

/// wrap 三函数与 quirk 可观测面：FUN_6f045760 严格回卷／FUN_6f3426a0 笔误
/// （x≥+2π 原样直返＝K-3②、x<−2π 加 2π 回卷）／FUN_6f11fe70 最短弧。
#[test]
fn angle_wrap_faces() {
    let tau = core::f32::consts::TAU;
    // FUN_6f045760 严格 [0,2π)。
    assert!(approx(wrap_angle_0_2pi(-1.0), tau - 1.0));
    assert!(approx(wrap_angle_0_2pi(7.0), 7.0 - tau));
    assert_eq!(wrap_angle_0_2pi(tau).to_bits(), 0.0_f32.to_bits(), "x=2π→0");
    assert_eq!(wrap_angle_0_2pi(1.0).to_bits(), 1.0_f32.to_bits());
    assert_eq!(wrap_angle_0_2pi(f32::NAN), 0.0, "非有限→0（转录先例）");
    // FUN_6f3426a0 笔误：x≥+2π 直返不回卷（K-3②）；x<−2π 加 2π 倍数。
    assert!(
        approx(wrap_angle_quirk_6f3426a0(tau + 0.5), tau + 0.5),
        "quirk bug 面"
    );
    assert!(approx(wrap_angle_quirk_6f3426a0(-7.0), -7.0 + tau));
    assert_eq!(wrap_angle_quirk_6f3426a0(1.0).to_bits(), 1.0_f32.to_bits());
    // FUN_6f11fe70 最短弧（V2/V5 的 Δ 面）：304°→10°=+66°、355°→5°=+10°。
    let cur304 = 304.0_f32 * core::f32::consts::PI / 180.0;
    let cur355 = 355.0_f32 * core::f32::consts::PI / 180.0;
    let tgt10 = 10.0_f32 * core::f32::consts::PI / 180.0;
    let tgt5 = 5.0_f32 * core::f32::consts::PI / 180.0;
    let d66 = shortest_arc_diff_6f11fe70(cur304, tgt10);
    assert!(
        (d66 - 66.0_f32 * core::f32::consts::PI / 180.0).abs() < 2e-4,
        "V2 Δ=+66°"
    );
    let d10 = shortest_arc_diff_6f11fe70(cur355, tgt5);
    assert!(
        (d10 - 10.0_f32 * core::f32::consts::PI / 180.0).abs() < 2e-4,
        "V5 Δ=+10°"
    );
}

/// tween_angle_delta：域 2/3/4/5 最短弧 vs 域 9 直接差（350°→10° 同起终点
/// +20°/−340°——与 camera_state_e0213 wrap 族向量互洽）＋quirk 可观测面
/// （域 9 直差路径：tgt=−7 rad quirk 回卷后差值可观测）。
#[test]
fn tween_angle_delta_field_families() {
    let cur350 = wrap_angle_0_2pi(350.0_f32 * core::f32::consts::PI / 180.0);
    let tgt10 = 10.0_f32 * core::f32::consts::PI / 180.0;
    let d_arc = tween_angle_delta(2, cur350, tgt10);
    assert!(
        (d_arc - 20.0_f32 * core::f32::consts::PI / 180.0).abs() < 2e-4,
        "域 2 最短弧 +20°"
    );
    let d_direct = tween_angle_delta(9, cur350, tgt10);
    assert!(
        (d_direct + 340.0_f32 * core::f32::consts::PI / 180.0).abs() < 2e-4,
        "域 9 直接差 −340°"
    );
    // quirk 施于两侧操作数（e0213 伪码）；域 9 直差路径可观测：
    // tgt=−7 → quirk 回卷 → delta=quirk(tgt)−quirk(cur)。
    let d_quirk = tween_angle_delta(9, 0.0, -7.0);
    let exp_quirk = -7.0_f32 + core::f32::consts::TAU;
    assert_eq!(
        d_quirk.to_bits(),
        exp_quirk.to_bits(),
        "域 9 quirk 可观测面"
    );
    // 域 2 弧路径 quirk 效应被 FUN_6f11fe70 内部严格回卷掩没（数学等价，照录）。
    let d_masked = tween_angle_delta(2, 0.0, -7.0);
    assert!((d_masked - exp_quirk).abs() < 1e-6, "弧路径掩没面");
}

/// A3.4 角度 stat 写面：immediate 施加经 FUN_6f045720 严格回卷 [0,2π)
/// （−90°→3π/2；plain 域 FUN_6f03afb0 直写无回卷）。
#[test]
fn immediate_angle_write_wraps() {
    let mut cam = GameCamera::new([0.0; 3], 0, 0, None);
    cam.set_field(2, -90.0, 0.0, true);
    assert!(
        approx(cam.fields[2], 3.0 * core::f32::consts::FRAC_PI_2),
        "−90°→3π/2（A3.4 写面回卷）"
    );
    cam.set_field(0, -5.0, 0.0, false);
    assert_eq!(
        cam.fields[0].to_bits(),
        (-5.0_f32).to_bits(),
        "plain 直写无回卷"
    );
}

// ===== ④ 旋转积分面（axis_angle_matrix_seed_z＋rotate_offset_compose——R5–R7） =====

/// R7 矩阵钉值域：angle=π/2、种子轴 (0,0,1)、flag≠0 免归一——
/// m=[cos,sin,0,−sin,cos,0,0,0,·]（前 8 位 emu 真字节；m8=1.0 绕 Z 形补全）。
#[test]
fn r7_axis_angle_matrix_seed_z() {
    let m = axis_angle_matrix_seed_z(core::f32::consts::FRAC_PI_2);
    // R7 摘要 m0=−4.371138828673793e-08（f64 位值→f32；引擎=CRT precise 双精度
    // 内核，产品 std trig 位级差 ≤1 ulp——容差 1e-14≈3 ulp）。
    let exp_c = -4.371_138_8e-8_f32;
    assert!((m[0] - exp_c).abs() < 1e-14, "R7 m0：got={:e}", m[0]);
    assert_eq!(m[1].to_bits(), 1.0_f32.to_bits(), "R7 m1=sin=1.0");
    assert_eq!(m[2].to_bits(), 0.0_f32.to_bits());
    assert!((m[3] + 1.0).abs() < 1e-14, "R7 m3=−sin=−1.0");
    assert_eq!(m[4].to_bits(), m[0].to_bits(), "R7 m4=cos");
    assert_eq!(m[5].to_bits(), 0.0_f32.to_bits());
    assert_eq!(m[6].to_bits(), 0.0_f32.to_bits());
    assert_eq!(m[7].to_bits(), 0.0_f32.to_bits());
    assert_eq!(
        m[8].to_bits(),
        1.0_f32.to_bits(),
        "m8=1.0（绕 Z 形补全注记）"
    );
}

/// R5/R6 合成真字节：target=center+Rz(90°)×offset——(1000,2000,0)+
/// M·(30,−40,0)=(1040,2030,0)；几何不变式 offset(30,−40,0)→(40,30,·)。
/// 中心加法吞没亚 ulp 残差（f32 精确断言；结合序 (m0·ox+m3·oy)+m6·oz）。
#[test]
fn r5_r6_rotation_compose() {
    let m = axis_angle_matrix_seed_z(core::f32::consts::FRAC_PI_2);
    let target = rotate_offset_compose([1000.0, 2000.0, 0.0], [30.0, -40.0, 0.0], &m);
    assert_eq!(target[0].to_bits(), 1040.0_f32.to_bits(), "R5 x");
    assert_eq!(target[1].to_bits(), 2030.0_f32.to_bits(), "R5 y");
    assert_eq!(target[2].to_bits(), 0.0_f32.to_bits(), "R5 z");
    assert_eq!(
        (target[0] - 1000.0).to_bits(),
        40.0_f32.to_bits(),
        "R6 rot x"
    );
    assert_eq!(
        (target[1] - 2000.0).to_bits(),
        30.0_f32.to_bits(),
        "R6 rot y"
    );
}
