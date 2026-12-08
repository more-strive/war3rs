//! 变换 ctx 构建五体真转录（E-0333 增补（HUD-EV6）落码契约 F1 消费；HUD-W7
//! 纯消费写码窗，2026-12-07；零 REA job、零 War3.exe 启动/attach、零运行期
//! 探针）。
//!
//! 档位＝**整函数钉转录档**（五体条数 34/109/371/17/19＋核 58＋expand 34＋
//! 头段 308 与登记摘要逐函数对拍；伴随 16 调用元组经机械解析器
//! `.local/hud-w7/parse_adj.py` 抽取并通过棋盘符号断言 16/16；`adj×P≈
//! det·I` 数值对拍 f32 噪声级）。验收＝`tests/battle_hud_e0333g.rs`
//! （e0333g 摘要 §2 站钉＋本模块结构对拍向量）。
//!
//! - [`det3_helper`] `FUN_6f1ad140`（9 栈参标量助手）：六项式
//!   `((s1·s5·s6 + s0·s4·s8) + s2·s3·s7) − s2·s4·s6 − s1·s3·s8 − s0·s5·s7`
//!   ——即 9 实参**行主序 3×3 行列式**（引擎累加序逐 mulss/addss/subss
//!   单次舍入；第 9 槽 s8 参与运算、无未读槽；返回经 `fld [ebp+0xc]`）。
//!   增补（HUD-EV6）§A 档内六项式下标串与字节 listing 不符＝勘误候选
//!   K15（随消费注记登记；转录以 listing 为准）。
//! - [`det_engine`] `FUN_6f1ad1e0`（ecx=ctx）：`ctx[0]·m00 − ctx[1]·m01 −
//!   ctx[3]·m02`（跳过线性展开的 `+ctx[2]·m02` 项与 `−ctx[3]·m03` 项——
//!   引擎自身公式照录，与真行列式一般不等＝引擎怪癖注记）。三组 9 实参
//!   铺栈序已逐站核（m_ij＝删第 0 行第 j 列余子式的行主序 9 元组）。
//! - [`adjugate`] `FUN_6f1ac280`（ecx=ctx, 栈 out）：`out[k] =
//!   (−1)^(r+c) · det3(伴随元组[k])`（k 线性序，r=k/4、c=k%4；负号=xorps
//!   符号位翻转）。16 元组＝**转置元余子式**（经典伴随 adj=cofactorᵀ 的
//!   线性序承载；`adj×P≈det·I` 数值对拍过）。第二栈参（1/det）本体不读、
//!   `ret 4` 不清＝透明转发给 [`FUN_6f1abac0`]——引擎栈协议注记。
//! - [`matrix_inverse`] `FUN_6f1ad3f0`（ecx=ctx, 栈 out,k）：局部缓冲建
//!   伴随→[`FUN_6f1abac0`]（out, 伴随, 栈顶遗留的 1/det）＝`out = 伴随 ×
//!   (1.0/k)`；返回 out。`1.0/k`＝divss 单次舍入。
//! - [`scale_copy`] `FUN_6f1abac0`（ecx=dst, edx=src, 栈 k）：16 浮逐行
//!   ×标量拷贝（mulps 每通道单次舍入，与标量 f32 乘同舍入）。
//! - [`expand12to16`] `FUN_6f0d0a80`（E-0303 在档式，本窗逐 dword 复核）：
//!   12 浮按三组原序落位、每三后补 0、末位 1.0f。
//! - [`mul_mat4`] `FUN_6f1ab770`（E-0300 增补八/E-0268 在档 callee，不在
//!   F1 五体）：行主序 `out[r][c] = ((A[r][0]·B[0][c] + A[r][1]·B[1][c]) +
//!   A[r][2]·B[2][c]) + A[r][3]·B[3][c]`（左结合；本窗对 out[0..3] 逐站
//!   复核；全 526 条全标量实现）。
//! - [`transform_kernel`] `FUN_6f1abb40`（EV5 E5 逐式在档，本窗逐站复核）：
//!   `out_r = ((ctx[r]·v0 + ctx[r+4]·v1) + ctx[r+8]·v2) + ctx[r+12]·v3`，
//!   4×4 全积 16B 出参。
//! - [`build_ctx`]＝`FUN_6f0d2370` 头段四体序（0x6f0d2385/92/9b/aa 站钉）：
//!   `E=expand(ctx12)→P=mul(cam, E)→det=det_engine(P)→inv=matrix_inverse(P,
//!   det)`；变换核的 ctx＝逆阵。cam＝16 浮行主序 4×4（`[cam+0x3c]`＝其
//!   [3][3] 元——门读该元 vs 1.0 与既有 [`super::viewport_poly`] 门一致）。
//! - **种子修面（K15 候选之二）**：近路七种子＝.rdata 16B 四浮 (±1,±1,±1,
//!   **1.0**)（xyz 与登记三元组逐表对拍一致，w=1.0 本窗新读）；远路八种子
//!   ＝内联构造四分量 (±t1,±t1,**−t1**,**+t1**)×4＋(±t2,±t2,**−t2**,
//!   **−t2**)×4——与增补（HUD-EV3）Q4 在档三元组读法「前四 z=+t1、后四
//!   z=−t2」不符（在档读法把 w 槽读作 z 且 xyz 取号相反）＝勘误候选随
//!   消费注记登记；头段远路逐站构造序（0x6f0d25d6..0x6f0d27eb）为转录源。
//!
//! 边界：`FUN_6f0d3370`（逆阵薄壳，14 条）＝零 E8 静态孤儿（R164 沿留）不
//! 落码；det 的 x87 尾（fmul/fsubr 80 位中间值不落盘、fstp 单次舍入）与
//! f32 逐步模型的极端位型差＝注记沿留（f32 逐步＝产品既有口径，见
//! [`super`] 模块头）；NaN 载荷与门无序支不建模（沿守）。

use super::{neg, Mat3, Vec3};

/// 4 元齐次向量。
pub type Vec4 = [f32; 4];
/// 4×4 矩阵 16 元（**行主序**线性存储：`m[4r+c]`＝第 r 行第 c 列——五体/
/// 核/头段全按此序读写）。
pub type Mat4 = [f32; 16];

// ─────────────────────────
// 引擎锚（e0333g 摘要 §1/§2 站钉）
// ─────────────────────────

/// 六项式标量助手 `FUN_6f1ad140`（34 条钉）。
pub const HELPER_VA: u32 = 0x6f1a_d140;
/// 行列式体 `FUN_6f1ad1e0`（109 条钉）。
pub const DET_VA: u32 = 0x6f1a_d1e0;
/// 伴随体 `FUN_6f1ac280`（371 条钉）。
pub const ADJ_VA: u32 = 0x6f1a_c280;
/// 求逆壳 `FUN_6f1ad3f0`（17 条钉）。
pub const INV_VA: u32 = 0x6f1a_d3f0;
/// 标量拷贝 `FUN_6f1abac0`（19 条钉）。
pub const SCALE_COPY_VA: u32 = 0x6f1a_bac0;
/// 变换核 `FUN_6f1abb40`（58 条钉；EV5 E5 在档）。
pub const KERNEL_VA: u32 = 0x6f1a_bb40;
/// 12→16 展开 `FUN_6f0d0a80`（E-0303 在档）。
pub const EXPAND_VA: u32 = 0x6f0d_0a80;
/// 矩阵乘 `FUN_6f1ab770`（E-0300 增补八在档）。
pub const MUL_VA: u32 = 0x6f1a_b770;
/// 多边形体 `FUN_6f0d2370`（308 条钉）。
pub const POLY_VA: u32 = 0x6f0d_2370;
/// 逆阵薄壳 `FUN_6f0d3370`（14 条；零 E8 静态孤儿＝沿留）。
pub const INV_SHELL_VA: u32 = 0x6f0d_3370;
/// 1.0f 常量（`[0x6f950d8c]`；求逆壳 1/k 分子）。
pub const ONE_F_VA: u32 = 0x6f95_0d8c;
/// 门阈值 2^-23（`[0x6f95a884]`）。
pub const GATE_EPS_VA: u32 = 0x6f95_a884;
/// 近/远路门 abs 掩码（`[0x6f95a890]`＝{~0,0x7fffffff,~0,0x7fffffff} 双 f64
/// 符号位；f32 门语义同 [`super::viewport_poly::near_gate`]）。
pub const ABS_MASK_VA: u32 = 0x6f95_a890;
/// 交替符号掩码 `[0x6f95a590]`（−0.0×4；伴随奇序元 xorps）。
pub const SIGN_MASK_VA: u32 = 0x6f95_a590;
/// 近路种子表 VA（A..G＝0x6f95d5c0/a0/90/80/60/50/70）。
pub const NEAR_SEED_VA: [u32; 7] = super::viewport_poly::NEAR_SEED_VA;
/// 头段四体序调用站（expand→mul→det→inverse）。
pub const HEAD_CALL_SITES: [(u32, u32); 4] = [
    (0x6f0d_2385, EXPAND_VA),
    (0x6f0d_2392, MUL_VA),
    (0x6f0d_239b, DET_VA),
    (0x6f0d_23aa, INV_VA),
];

// ─────────────────────────
// FUN_6f1ad140：六项式标量助手（＝行主序 det3）
// ─────────────────────────

/// `FUN_6f1ad140`：9 实参行主序 3×3 行列式，引擎累加序逐 f32 单次舍入。
///
/// 字节序（0x6f1ad143..0x6f1ad1c5）：`xmm1=s1·s5→·s6`；`xmm0=s0·s4→·s8`；
/// `t=xmm1+xmm0` 存回；`u=t+s2·s3·s7`；`u−=s2·s4·s6`；`u−=s1·s3·s8`；
/// `u−=s0·s5·s7`。第 9 槽（`[ebp+0x28]`＝s8）参与运算（增补档「第 9 槽
/// 未读」读法与 listing 不符＝K15 候选一并登记）。
pub fn det3_helper(s: &[f32; 9]) -> f32 {
    let mut a = s[1] * s[5];
    let mut b = s[0] * s[4];
    a *= s[6];
    b *= s[8];
    let t = a + b;
    let s2s3s7 = (s[2] * s[3]) * s[7];
    let s2s4s6 = (s[2] * s[4]) * s[6];
    let mut u = t + s2s3s7;
    u -= s2s4s6;
    u -= (s[1] * s[3]) * s[8];
    u -= (s[0] * s[5]) * s[7];
    u
}

/// 助手实参铺栈序（调用方 `movss [esp+4k], xmm` 逐槽装配；k=槽号）。
pub const HELPER_SLOT_COUNT: usize = 9;

// ─────────────────────────
// FUN_6f1ad1e0：引擎行列式
// ─────────────────────────

/// 三组助手 9 实参＝删第 0 行第 j 列余子式的行主序 9 元组（逐站铺栈序核）。
pub const DET_MINORS: [[usize; 9]; 3] = [
    // 调1（0x6f1ad24e）：s0..s8 = (5,6,7, 9,10,11, 13,14,15)，×ctx[0] 加。
    [5, 6, 7, 9, 10, 11, 13, 14, 15],
    // 调2（0x6f1ad2c9）：s0..s8 = (4,6,7, 8,10,11, 12,14,15)，×ctx[1] 减。
    [4, 6, 7, 8, 10, 11, 12, 14, 15],
    // 调3（0x6f1ad34e）：s0..s8 = (4,5,7, 8,9,11, 12,13,15)，×ctx[3] 减。
    [4, 5, 7, 8, 9, 11, 12, 13, 15],
];

/// `FUN_6f1ad1e0`：`ctx[0]·m00 − ctx[1]·m01 − ctx[3]·m02`。
///
/// 引擎跳过标准展开的 `+ctx[2]·m02` 与 `−ctx[3]·m03` 项、改用 `−ctx[3]·
/// m02`——引擎自身公式照录（一般 ≠ 真行列式＝怪癖注记）。系数与符号：
/// `mulss xmm0,[esi]`（调1）／`mulss xmm0,[esi+4]`+`subss`（调2）／
/// `fmul [esi+0xc]`+`fsubr`（调3——x87 尾注记见模块头）。
pub fn det_engine(ctx: &Mat4) -> f32 {
    let pick = |tuple: &[usize; 9]| -> [f32; 9] {
        let mut s = [0.0f32; 9];
        for (slot, &idx) in s.iter_mut().zip(tuple.iter()) {
            *slot = ctx[idx];
        }
        s
    };
    let d1 = det3_helper(&pick(&DET_MINORS[0]));
    let mut acc = ctx[0] * d1;
    let d2 = det3_helper(&pick(&DET_MINORS[1]));
    acc -= d2 * ctx[1];
    let d3 = det3_helper(&pick(&DET_MINORS[2]));
    acc -= d3 * ctx[3];
    acc
}

// ─────────────────────────
// FUN_6f1ac280：伴随（16 元组机械表）
// ─────────────────────────

/// 伴随 16 调用元组（机械解析 `.local/hud-w7/parse_adj.py` 抽取，棋盘断言
/// 16/16；`out[k] = 签(k)·det3(元组[k])`，元组＝删线性元 trans(k) 所在行列
/// 的余子式行主序 9 元组＝经典伴随 adj[k]=cofactorᵀ[k] 承载）。
pub const ADJ_TUPLES: [[usize; 9]; 16] = [
    [5, 6, 7, 9, 10, 11, 13, 14, 15], // out[0] +
    [1, 2, 3, 9, 10, 11, 13, 14, 15], // out[1] −
    [1, 2, 3, 5, 6, 7, 13, 14, 15],   // out[2] +
    [1, 2, 3, 5, 6, 7, 9, 10, 11],    // out[3] −
    [4, 6, 7, 8, 10, 11, 12, 14, 15], // out[4] −
    [0, 2, 3, 8, 10, 11, 12, 14, 15], // out[5] +
    [0, 2, 3, 4, 6, 7, 12, 14, 15],   // out[6] −
    [0, 2, 3, 4, 6, 7, 8, 10, 11],    // out[7] +
    [4, 5, 7, 8, 9, 11, 12, 13, 15],  // out[8] +
    [0, 1, 3, 8, 9, 11, 12, 13, 15],  // out[9] −
    [0, 1, 3, 4, 5, 7, 12, 13, 15],   // out[10] +
    [0, 1, 3, 4, 5, 7, 8, 9, 11],     // out[11] −
    [4, 5, 6, 8, 9, 10, 12, 13, 14],  // out[12] −
    [0, 1, 2, 8, 9, 10, 12, 13, 14],  // out[13] +
    [0, 1, 2, 4, 5, 6, 12, 13, 14],   // out[14] −
    [0, 1, 2, 4, 5, 6, 8, 9, 10],     // out[15] +
];

/// `FUN_6f1ac280`：伴随矩阵（奇序元 xorps 符号位翻转＝[`neg`]）。
pub fn adjugate(ctx: &Mat4) -> Mat4 {
    let mut out = [0.0f32; 16];
    for (k, tuple) in ADJ_TUPLES.iter().enumerate() {
        let mut s = [0.0f32; 9];
        for (slot, &idx) in s.iter_mut().zip(tuple.iter()) {
            *slot = ctx[idx];
        }
        let v = det3_helper(&s);
        out[k] = if (k / 4 + k % 4) % 2 == 0 { v } else { neg(v) };
    }
    out
}

// ─────────────────────────
// FUN_6f1abac0 / FUN_6f1ad3f0
// ─────────────────────────

/// `FUN_6f1abac0`：16 浮逐行×标量拷贝（mulps 每通道单次舍入）。
pub fn scale_copy(src: &Mat4, k: f32) -> Mat4 {
    let mut out = [0.0f32; 16];
    for (o, &v) in out.iter_mut().zip(src.iter()) {
        *o = v * k;
    }
    out
}

/// `FUN_6f1ad3f0`：`out = 伴随(ctx) × (1.0/k)`（divss 单次舍入后逐元乘）。
pub fn matrix_inverse(ctx: &Mat4, k: f32) -> Mat4 {
    let adj = adjugate(ctx);
    let recip = 1.0f32 / k;
    scale_copy(&adj, recip)
}

// ─────────────────────────
// FUN_6f0d0a80 / FUN_6f1ab770（在档 callee，本窗复核）
// ─────────────────────────

/// `FUN_6f0d0a80`：12→16 展开（三组原序落位、每三后补 0、末位 1.0f；E-0303
/// 在档式，本窗逐 dword 复核）。
pub fn expand12to16(src: &[f32; 12]) -> Mat4 {
    let mut out = [0.0f32; 16];
    for c in 0..3 {
        out[4 * c] = src[3 * c];
        out[4 * c + 1] = src[3 * c + 1];
        out[4 * c + 2] = src[3 * c + 2];
        out[4 * c + 3] = 0.0;
    }
    out[12] = src[9];
    out[13] = src[10];
    out[14] = src[11];
    out[15] = 1.0;
    out
}

/// `FUN_6f1ab770`：行主序 4×4 乘（左结合；E-0300 增补八/E-0268 在档式）。
pub fn mul_mat4(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [0.0f32; 16];
    for out_idx in 0..16 {
        let (r, c) = (out_idx / 4, out_idx % 4);
        let mut acc = a[4 * r] * b[c];
        acc += a[4 * r + 1] * b[4 + c];
        acc += a[4 * r + 2] * b[8 + c];
        acc += a[4 * r + 3] * b[12 + c];
        out[out_idx] = acc;
    }
    out
}

// ─────────────────────────
// FUN_6f1abb40：变换核（EV5 E5 逐式在档）
// ─────────────────────────

/// `FUN_6f1abb40`：`out_r = ((ctx[r]·v0 + ctx[r+4]·v1) + ctx[r+8]·v2) +
/// ctx[r+12]·v3`（4×4 全积 16B 出参；EV5 emu §5 受控例＋50 LCG 在档）。
pub fn transform_kernel(ctx: &Mat4, v: &Vec4) -> Vec4 {
    let mut out = [0.0f32; 4];
    for (r, o) in out.iter_mut().enumerate() {
        let mut acc = ctx[r] * v[0];
        acc += ctx[r + 4] * v[1];
        acc += ctx[r + 8] * v[2];
        acc += ctx[r + 12] * v[3];
        *o = acc;
    }
    out
}

// ─────────────────────────
// 头段四体序＋种子
// ─────────────────────────

/// 近路七种子（.rdata 16B 直读；xyz 与登记三元组逐表对拍一致，w=1.0 新读）。
pub const NEAR_SEEDS_V4: [Vec4; 7] = [
    [-1.0, -1.0, -1.0, 1.0], // A @0x6f95d5c0
    [-1.0, 1.0, -1.0, 1.0],  // B @0x6f95d5a0
    [1.0, 1.0, -1.0, 1.0],   // C @0x6f95d590
    [-1.0, -1.0, 1.0, 1.0],  // D @0x6f95d580
    [-1.0, 1.0, 1.0, 1.0],   // E @0x6f95d560
    [1.0, 1.0, 1.0, 1.0],    // F @0x6f95d550
    [1.0, -1.0, 1.0, 1.0],   // G @0x6f95d570
];

/// cam 读数面（显式输入：门参考 `[cam+0x3c]`、a `[cam+0x28]`、b `[cam+0x38]`
/// ——沿守 [`super::viewport_poly::CamFields`] 口径）。
pub use super::viewport_poly::CamFields;

/// 远路 t1＝`−b/(a+1.0)`（除后 xorps；沿守 [`super::viewport_poly::t1`]）。
pub use super::viewport_poly::t1 as far_t1;
/// 远路 t2＝`−b/(a−1.0)`。
pub use super::viewport_poly::t2 as far_t2;

/// 远路八种子（头段远路 0x6f0d25d6..0x6f0d27eb 逐站构造序转录；**四分量**，
/// w=±t1/±t2——K15 候选之二：与 EV3 Q4 在档三元组读法不符）。
pub fn far_seeds_v4(cam: &CamFields) -> [Vec4; 8] {
    let t1 = far_t1(cam);
    let t2 = far_t2(cam);
    let (n1, n2) = (neg(t1), neg(t2));
    [
        // v0：[ebp-0x10]=-t1、-0xc=-t1、-8=-t1、-4=+t1
        [n1, n1, n1, t1],
        // v1：(-t1, +t1, -t1, +t1)
        [n1, t1, n1, t1],
        // v2：(+t1, +t1, -t1, +t1)
        [t1, t1, n1, t1],
        // v3：(+t1, -t1, -t1, +t1)
        [t1, n1, n1, t1],
        // v4：(+t2, +t2, -t2, -t2)（+t2=xorps(-t2)）
        [n2, n2, t2, t2],
        // v5：(+t2, -t2, -t2, -t2)
        [n2, t2, t2, t2],
        // v6：shufps 广播 (-t2,-t2,-t2,-t2)
        [t2, t2, t2, t2],
        // v7：(-t2, +t2, -t2, -t2)
        [t2, n2, t2, t2],
    ]
}

/// `FUN_6f0d2370` 头段四体序：`E=expand(ctx12) → P=mul(cam, E) →
/// det=det_engine(P) → inv=matrix_inverse(P, det)`；返回（逆阵 ctx，det）。
pub fn build_ctx(ctx12: &[f32; 12], cam: &Mat4) -> (Mat4, f32) {
    let e = expand12to16(ctx12);
    let p = mul_mat4(cam, &e);
    let det = det_engine(&p);
    (matrix_inverse(&p, det), det)
}

/// `FUN_6f0d2370` 真转录（全 16 元 cam 入口）：相机视口地面多边形 8 顶点
/// （xyz；w 行算后弃——引擎逐顶点只拷 12B）。
///
/// 门＝`|[cam[15]]−1.0| < 2^-23`（comiss seta；无序→远路，沿守）。近路＝
/// 种子 A..F 变换→v0..v5、**v6＝v5 复写**（0x6f0d27f0 双存）、种子 G→v7；
/// 远路＝八种子逐顶点变换（0x6f0d25e5..0x6f0d2802）。
pub fn poly_vertices(cam: &Mat4, ctx12: &[f32; 12]) -> [Vec3; 8] {
    let (ctx, _det) = build_ctx(ctx12, cam);
    let mut verts = [[0.0f32; 3]; 8];
    if (cam[15] - 1.0).abs() < super::viewport_poly::GATE_EPS {
        for (i, seed) in NEAR_SEEDS_V4.iter().take(6).enumerate() {
            let v = transform_kernel(&ctx, seed);
            verts[i] = [v[0], v[1], v[2]];
        }
        verts[6] = verts[5]; // v6＝v5 复写（0x6f0d27f0 双存）
        let v7 = transform_kernel(&ctx, &NEAR_SEEDS_V4[6]);
        verts[7] = [v7[0], v7[1], v7[2]];
    } else {
        let (a, b) = (cam[10], cam[14]);
        let fields = CamFields {
            ref_height: cam[15],
            a,
            b,
        };
        for (i, seed) in far_seeds_v4(&fields).iter().enumerate() {
            let v = transform_kernel(&ctx, seed);
            verts[i] = [v[0], v[1], v[2]];
        }
    }
    verts
}

/// `FUN_6f0d2370` 真转录（窄读数面入口）：显式三元 `CamFields` 补全成 16 元
/// cam（`[2][2]`=a、`[3][2]`=b、`[3][3]`=ref_height；其余 13 元＝引擎运行
/// 期值，恒等补全承载并注记）后委托 [`poly_vertices`]。
pub fn viewport_ground_polygon_v4(cam: &CamFields, ctx12: &[f32; 12]) -> [Vec3; 8] {
    let mut cam4 = [0.0f32; 16];
    cam4[0] = 1.0;
    cam4[5] = 1.0;
    cam4[10] = cam.a;
    cam4[14] = cam.b;
    cam4[15] = cam.ref_height;
    poly_vertices(&cam4, ctx12)
}

/// 3×3（列主序 [`Mat3`]）→ 12 浮 ctx 源（既有 [`Mat3`] 载体的便捷入口；
/// 引擎 ctx12 的九元＝三组原序落位）。
pub fn mat3_to_ctx12(m: &Mat3) -> [f32; 12] {
    let mut src = [0.0f32; 12];
    src[..9].copy_from_slice(m);
    src
}
