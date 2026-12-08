//! 小地图相机视口地面多边形 `FUN_6f0d2370`（E-0333 增补（HUD-EV3）Q4 消费；
//! HUD-W3 纯消费写码窗，2026-12-06；零 REA job、零 War3.exe）。
//!
//! **档位＝转录未对拍档**（308 条整函数钉 sha16 `53d3605ae25e7b1e`，emu 未
//! 对拍；静态站位钉六处：门读 `0x6f0d23af`／门阈 `0x6f0d23d7`／t1 除站
//! `0x6f0d25ae`／t2 除站 `0x6f0d25b2`／符号翻转 `0x6f0d25b6`／v7 存站
//! `0x6f0d2821`）。本模块只落**门、两路种子表、t1／t2 算术（f32 逐步）与
//! 顶点装配合同**——测试全部标「转录级、未对拍」。
//!
//! 签名 `(ecx=内建变换 ctx, edx=cam, 栈参 out)`；写 8 顶点×12B 于
//! out+0x00..+0x5c。**语义＝相机视口在地面上的投影多边形 8 顶点**（近路＝
//! 单位立方方向、远路＝视锥两深比方锥）；Draw 消费（E-0333 §Q2⑤ 静态读数）
//! ＝此多边形→裁剪→四角 min/max。
//!
//! - **门**＝`|[cam+0x3c] − 1.0| < 2^-23`（`[0x6f950d8c]`=1.0、
//!   `[0x6f95a884]`=2^-23）；门真 ⇒ 近路。
//! - **近路（七次变换）**：种子 A..G（[0x6f95d5c0/a0/90/80/60/50/70]）经
//!   `FUN_6f1abb40(ctx, 种子, out)` →v0..v5；**v6＝v5 复写**（0x6f0d27f0 双
//!   存）；种子 G 变换 →v7。
//! - **远路**：a=[cam+0x28]、b=[cam+0x38]，`t1=−b/(a+1.0)`、`t2=−b/(a−1.0)`
//!   （除后 xorps `[0x6f95a590]` 符号翻转）；种子 (t1,t1,t1)/(t1,−t1,t1)/
//!   (−t1,−t1,t1)/(−t1,t1,t1)/(t2,t2,−t2)/(t2,−t2,−t2)/(−t2,−t2,−t2)/
//!   (−t2,t2,−t2) →v0..v7（前四 z=+t1、后四 z=−t2）。
//!
//! **变换核 `FUN_6f1abb40` 与 ctx 构建＝证据洞（已于 HUD-W7/F1 闭合）**：
//! 真转录见 [`super::transform_ctx`]（五体＋头段四体序＋远路四分量种子
//! 修面）。本模块闭包面沿守为既有验收接口；**远路种子 [`far_seeds`] 的
//! 三分量读法（「前四 z=+t1」）与字节 listing 不符（引擎 w=±t1/±t2 且
//! xyz 取号相反）＝勘误候选 K15，消费以 [`super::transform_ctx::
//! far_seeds_v4`] 为准**。取负＝xorps 符号掩码（复用 [`super::neg`]）。
//! NaN 载荷与门的无序支未钉（不建模）。
//!
//! 验收＝`tests/battle_hud_e0333c.rs`（static §2 六站＋§4 种子/门常数；恒等
//! 变换钉装配序、自造变换钉调用序——一律「转录级、未对拍」）。

use super::{neg, Vec3};

/// 多边形体 `FUN_6f0d2370`（308 条钉）。
pub const POLY_VA: u32 = 0x6f0d_2370;
/// 变换核 `FUN_6f1abb40`（黑盒——显式输入）。
pub const XFMLY_VA: u32 = 0x6f1a_bb40;
/// 门参考高度 1.0（`[0x6f950d8c]`）。
pub const GATE_REF_VA: u32 = 0x6f95_0d8c;
/// 门阈值 2^-23（`[0x6f95a884]`；位型 0x34800000）。
pub const GATE_EPS: f32 = 2.384_1857_9101_5625e-7;
/// 门阈值位型。
pub const GATE_EPS_BITS: u32 = 0x3480_0000;
/// 符号掩码 `[0x6f95a590]`（−0.0×4）。
pub const SIGN_MASK_VA: u32 = 0x6f95_a590;
/// 近路种子表 VA（A..G＝0x6f95d5c0/a0/90/80/60/50/70）。
pub const NEAR_SEED_VA: [u32; 7] = [
    0x6f95_d5c0,
    0x6f95_d5a0,
    0x6f95_d590,
    0x6f95_d580,
    0x6f95_d560,
    0x6f95_d550,
    0x6f95_d570,
];
/// 近路种子 A..G（单位立方方向；§4 逐表钉值）。
pub const NEAR_SEEDS: [Vec3; 7] = [
    [-1.0, -1.0, -1.0], // A
    [-1.0, 1.0, -1.0],  // B
    [1.0, 1.0, -1.0],   // C
    [-1.0, -1.0, 1.0],  // D
    [-1.0, 1.0, 1.0],   // E
    [1.0, 1.0, 1.0],    // F
    [1.0, -1.0, 1.0],   // G
];
/// cam 读数槽：参考高度 `[cam+0x3c]`（门）、a `[cam+0x28]`、b `[cam+0x38]`
/// （远路 t1/t2）。
pub const CAM_REF_HEIGHT_OFF: usize = 0x3c;
/// cam 读数槽 a。
pub const CAM_A_OFF: usize = 0x28;
/// cam 读数槽 b。
pub const CAM_B_OFF: usize = 0x38;
/// 输出顶点槽步（12B；v_i @ out+12i）。
pub const VERTEX_STRIDE: usize = 12;

/// cam 读数面（显式输入：三门槽的原值）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CamFields {
    /// `[cam+0x3c]`（门参考）。
    pub ref_height: f32,
    /// `[cam+0x28]`。
    pub a: f32,
    /// `[cam+0x38]`。
    pub b: f32,
}

/// 门：`|[cam+0x3c] − 1.0| < 2^-23`（真 ⇒ 近路；NaN ⇒ false＝远路——无序支
/// 未钉，按 Rust `<` 承载并注记）。
pub fn near_gate(cam: &CamFields) -> bool {
    (cam.ref_height - 1.0).abs() < GATE_EPS
}

/// 远路 t1＝−b/(a+1.0)（除后 xorps 符号翻转——f32 逐步舍入）。
pub fn t1(cam: &CamFields) -> f32 {
    neg(cam.b / (cam.a + 1.0))
}

/// 远路 t2＝−b/(a−1.0)。
pub fn t2(cam: &CamFields) -> f32 {
    neg(cam.b / (cam.a - 1.0))
}

/// 远路八种子（前四 z=+t1、后四 z=−t2；分量取负＝符号位翻转）。
pub fn far_seeds(cam: &CamFields) -> [Vec3; 8] {
    let t1 = t1(cam);
    let t2 = t2(cam);
    let (n1, n2) = (neg(t1), neg(t2));
    [
        [t1, t1, t1],
        [t1, n1, t1],
        [n1, n1, t1],
        [n1, t1, t1],
        [t2, t2, n2],
        [t2, n2, n2],
        [n2, n2, n2],
        [n2, t2, n2],
    ]
}

/// 相机视口地面多边形 8 顶点（装配合同；`xfm`＝`FUN_6f1abb40(ctx, 种子, out)`
/// 显式输入——变换核与 ctx 构建为证据洞；FnMut 承载〔核带 ctx 状态〕）。门
/// 真 ⇒ 近路（七次变换＋v6=v5 复写＋种子 G 变换）；否则远路（八种子逐顶点）。
pub fn viewport_ground_polygon(cam: &CamFields, xfm: &mut dyn FnMut(&Vec3) -> Vec3) -> [Vec3; 8] {
    if near_gate(cam) {
        let mut v: [Vec3; 8] = [[0.0; 3]; 8];
        // 种子 A..F 变换 → v0..v5（六次）。
        for (i, seed) in NEAR_SEEDS.iter().take(6).enumerate() {
            v[i] = xfm(seed);
        }
        v[6] = v[5]; // v6＝v5 复写（0x6f0d27f0 双存）
        v[7] = xfm(&NEAR_SEEDS[6]); // 种子 G 变换 → v7
        v
    } else {
        let seeds = far_seeds(cam);
        let mut v: [Vec3; 8] = [[0.0; 3]; 8];
        for (i, seed) in seeds.iter().enumerate() {
            v[i] = xfm(seed);
        }
        v
    }
}
