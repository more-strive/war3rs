//! 场景相机记录 eye/up 源域公式纯函数核套件（CAM-FINISH-W 2026-12-12；
//! E-0323 增补 CAM-EV3 ②＋E-0295 事实⑲ 消费；消费窗零 REA job）。
//!
//! 权威面＝`docs/evidence/e0323.md` 增补 CAM-EV3「增补事实（④ eye 侧噪声
//! 应用段＝定谳）」第二钉：`FUN_6f18f9d0`＝mdx 相机记录眼球位公式（33 指令）
//! `out = at(rec+0x64/68/6c) − d(rec+0x8c)·(cosA6·cosA0, sinA6·cosA0,
//! sinA0)`；记录域 +0xf0/+0xf4＝cos/sin a0、+0x168/+0x16c＝cos/sin a6
//! ＝E-0295 事实⑲ 同一记录域读法；a0↔俯仰/AOA、a6↔偏航/ROTATION 记录
//! 路径钉死，a5↔ROLL 仅入 up 式。＋`docs/evidence/e0295.md` 事实⑲ up
//! 一般式（`FUN_6f190210` 浮点段符号演算，摘要 A18）：菜单相机
//! a0=a5=a6=0 ⇒ up=(0,0,1)=ẑ 精确。
//!
//! 钉值纪律：数值期望按证据公式手工推导（轴向量＝0/±1 精确三角走值、
//! f32 全程无舍入差），**不读产品输出**。取证摘要
//! `evidence/summaries/cam-ev3-static.txt`（probe_cam_ev3_static.py 86/86
//! PASS；--write/--check 双跑同哈希）为 FUN_6f18f9d0 记录域读锚
//! （sha256 钉见常量区）。
//!
//! 沿留声明（`camera_record.rs` 档注）：记录每帧同步方＝CAM-EV3 沿留㊀；
//! 符号掩码 [0x6f95a590] 逐分量角色＝显式未决；轨 id0/id6 关键帧绑定＝
//! E-0295 事实⑲ 沿留第 4 条原样；产品 `from_state` 维持域值投影＋up=ẑ
//! （E-0323 增补 CAM-EV3 落码契约④「同步方未定谳前不改」）——本套件只
//! 锁纯函数核，零行为接线。

mod common;

use common::sha256;
use war3::world_runtime::camera_fog::{camera_record_eye, camera_record_up};

/// CAM-EV3 取证摘要（8,115 B 纯 LF）。
const SUMMARY_PATH: &str = "evidence/summaries/cam-ev3-static.txt";
const SUMMARY_SHA256_LF: &str = "32642f1eb67aba9ae432b6bda7330f35407968589497b6d5e478e8f194a7a1fc";

fn repo_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// 摘要内容锚（LF 归一 sha256）。
#[test]
fn ev3_summary_content_anchor() {
    let raw = std::fs::read(repo_root().join(SUMMARY_PATH))
        .unwrap_or_else(|e| panic!("read {SUMMARY_PATH}: {e}"));
    let lf: Vec<u8> = raw.iter().copied().filter(|&b| b != b'\r').collect();
    assert_eq!(
        hex(&sha256(&lf)),
        SUMMARY_SHA256_LF,
        "CAM-EV3 摘要 sha256 钉（{SUMMARY_PATH}）"
    );
}

/// FUN_6f18f9d0 轴向量（CAM-EV3 ② 公式逐分量手工推导；at=(100,200,50)、
/// d=100；轴走值 0/±1 全程精确）：
/// - a0=0,a6=0 ⇒ out=at−d·(1,0,0)=(0,200,50)
/// - a6=π/2（c6=0,s6=1）⇒ out=at−d·(0,1,0)=(100,100,50)
/// - a0=π/2（c0=0,s0=1）⇒ out=at−d·(0,0,1)=(100,200,−50)
/// - a6=π（c6=−1,s6=0）⇒ out=at+d·(1,0,0)=(200,200,50)
/// - a0=π/2 ∧ a6=π/2 ⇒ out=at−d·(0,0,1)=(100,200,−50)
#[test]
fn ev3_eye_formula_axis_vectors() {
    let at = [100.0f32, 200.0, 50.0];
    let d = 100.0f32;
    let cases: [(&str, f32, f32, f32, f32, [f32; 3]); 5] = [
        ("a0=0,a6=0", 1.0, 0.0, 1.0, 0.0, [0.0, 200.0, 50.0]),
        ("a6=pi/2", 1.0, 0.0, 0.0, 1.0, [100.0, 100.0, 50.0]),
        ("a0=pi/2", 0.0, 1.0, 1.0, 0.0, [100.0, 200.0, -50.0]),
        ("a6=pi", 1.0, 0.0, -1.0, 0.0, [200.0, 200.0, 50.0]),
        ("a0=pi/2,a6=pi/2", 0.0, 1.0, 0.0, 1.0, [100.0, 200.0, -50.0]),
    ];
    for (tag, c0, s0, c6, s6, want) in cases {
        let got = camera_record_eye(at, d, c0, s0, c6, s6);
        for i in 0..3 {
            assert_eq!(
                got[i].to_bits(),
                want[i].to_bits(),
                "FUN_6f18f9d0 [{tag}] 分量 {i}（at=(100,200,50) d=100）"
            );
        }
    }
}

/// FUN_6f18f9d0 非轴走值分量接线核对（域走值直入——(0.5,0.5) 非真实角对
/// 亦为合法记录域输入；乘积/差全部 f32 精确）：
/// at=(10,20,30)、d=7、(c0,s0)=(0.5,0.5)、(c6,s6)=(0.5,0.5) ⇒
/// x=10−7·0.25=8.25、y=20−7·0.25=18.25、z=30−7·0.5=26.5。
#[test]
fn ev3_eye_formula_nonaxis_component_wiring() {
    let got = camera_record_eye([10.0, 20.0, 30.0], 7.0, 0.5, 0.5, 0.5, 0.5);
    let want = [8.25f32, 18.25, 26.5];
    for i in 0..3 {
        assert_eq!(
            got[i].to_bits(),
            want[i].to_bits(),
            "FUN_6f18f9d0 非轴分量 {i}（sin_a6→y、sin_a0→z 接线）"
        );
    }
}

/// E-0295 事实⑲ up 一般式轴向量（符号逐项手工推导）：
/// - a0=a5=a6=0 ⇒ (0,0,1)＝ẑ 精确（菜单相机 join；落码契约④ from_state
///   up=ẑ 维持的记录式依据）
/// - a5=π/2（s5=1,c5=0）⇒ (0,−1,0)
/// - a0=π/2（s0=1,c0=0）⇒ (−1,0,0)
/// - a0=π/2 ∧ a5=π/2 ∧ a6=0 ⇒ x=1·0−1·0·1=0、y=−1·1−1·0·0=−1、
///   z=0·0=0 ⇒ (0,−1,0)
/// - a6=π/2（s6=1,c6=0，a0=a5=0）⇒ (0,0,1)（绕 z 偏航不动 up——公式
///   内禀，手工推导核对）
///
/// 零符号注记：简并零输入下 ±0 符号＝求值序依赖（`−(0·1)−0·0` 形得
/// −0.0、`0−0` 形得 +0.0；位 0x80000000≠0x00000000）——证据钉值为符号
/// 演算公式形、FUN_6f190210 零退化路径字节序未钉＝沿留；本转录取
/// 「前项取负后相减」直写形，零分量断言按数值等价（±0 视同），非零
/// 分量维持位级。
#[test]
fn e0295_up_formula_axis_vectors() {
    let cases: [(&str, f32, f32, f32, f32, f32, f32, [f32; 3]); 5] = [
        ("all zero", 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, [0.0, 0.0, 1.0]),
        ("a5=pi/2", 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, [0.0, -1.0, 0.0]),
        ("a0=pi/2", 0.0, 1.0, 1.0, 0.0, 1.0, 0.0, [-1.0, 0.0, 0.0]),
        (
            "a0=pi/2,a5=pi/2",
            0.0,
            1.0,
            0.0,
            1.0,
            1.0,
            0.0,
            [0.0, -1.0, 0.0],
        ),
        ("a6=pi/2", 1.0, 0.0, 1.0, 0.0, 0.0, 1.0, [0.0, 0.0, 1.0]),
    ];
    for (tag, c0, s0, c5, s5, c6, s6, want) in cases {
        let got = camera_record_up(c0, s0, c5, s5, c6, s6);
        for i in 0..3 {
            assert_eq!(
                got[i], want[i],
                "E-0295 ⑲ up [{tag}] 分量 {i}（数值等价，±0 视同）"
            );
            if want[i] != 0.0 {
                assert_eq!(
                    got[i].to_bits(),
                    want[i].to_bits(),
                    "E-0295 ⑲ up [{tag}] 分量 {i} 非零位级"
                );
            }
        }
    }
}

/// 两式内部自洽（转录机械核对，非引擎行为断言）：a5=0 时 up ⊥ 视线方向
/// （视线=(c6·c0, s6·c0, s0)＝FUN_6f18f9d0 的 d 系向量）。轴值精确：
/// a0=π/2 ⇒ 视线=(0,0,1)、up=(−c6,−s6,0) ⇒ 点积恒 0。
#[test]
fn ev3_eye_up_orthogonality_transcription_check() {
    // a0=pi/2（c0=0,s0=1）、a6 走值 (0.5,0.5)（域直入）、a5=0。
    // at=0,d=1 ⇒ eye=−(视线方向 v)=(−c6·c0, −s6·c0, −s0)=(0,0,−1)；
    // dot(−v,up)=−dot(v,up)，零断言不受符号翻转影响。
    let eye = camera_record_eye([0.0, 0.0, 0.0], 1.0, 0.0, 1.0, 0.5, 0.5);
    let up = camera_record_up(0.0, 1.0, 1.0, 0.0, 0.5, 0.5);
    let dot = eye[0] * up[0] + eye[1] * up[1] + eye[2] * up[2];
    assert_eq!(
        dot, 0.0,
        "a5=0 up⊥视线（FUN_6f18f9d0×E-0295⑲ 转录自洽，at=0 d=1 轴值；±0 视同）"
    );
}
