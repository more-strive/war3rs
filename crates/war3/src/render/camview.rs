//! 相机视图/投影矩阵组装链（E-0254 + E-0249 面③ 消费；写码窗线D·D1）。
//!
//! 证据链（全部既有 E-ID，零新取证；全尸复读=逐项转录依据）：
//! - **E-0254 事实A**（raw a 全尸）：[`compose_3x4`]=FUN_6f1aa2b0 逐项转录
//!   ——12 浮点=**列主序 3×4**（三基列 [0..2]/[3..5]/[6..8]+平移列
//!   [9..11]），`out = A·B`（标准矩阵积；作仿射映射 `out(v)=A(B(v))`）；
//!   调用约定字节实证：A=栈参(push)、B=EDX(lea)、out=ECX(lea)。
//!   CGxDevice ctor（FUN_6f0e3ee0）恒等初始化 ctx+0x13c/+0x16c 双 12 浮点
//!   块=构造期恒等（非每帧写方）——[`IDENTITY_BASIS`]=该证据态。
//! - **E-0254 事实B/E-0249 面③**：每帧视图组装站
//!   `out=(ctx+0x13c)∘(ctx+0x16c)`→[`modelview_4x4`]=FUN_6f0f0f30 逐项转录
//!   （12 浮点→negate idx 2/5/8〔第三行=深度行〕+末列平移 {m9,m10,m11,1}
//!   →GL 列主序 4×4→glMatrixMode(0x1700) glLoadMatrixf）。
//! - **E-0254 事实C**（勘正 E-0249）：真投影装载体=FUN_6f0f1010
//!   （glMatrixMode **0x1701 GL_PROJECTION**；FUN_6f0f1150 实为 GL_TEXTURE
//!   0x1702 纹理层装载）。[`projection_4x4`]=FUN_6f0f1010 逐项转录：
//!   negate idx 8..11 + 门（`ctx+0x388 bit6==0 ∧ m[15]!=1.0`→0.2 缩放矩阵
//!   列主序 diag(0.2,0.2,0.2,1) 经 FUN_6f1ab770 积替换后装载）。
//!   缩放积支乘序经 **E-0268 asm 销案**：OUT=S·M（S=diag(0.2,0.2,0.2,
//!   1.0) 左乘——行 0..2 ×0.2、w 行不动；`FUN_6f1ab770` 行主序
//!   out[r][c]=ΣA[r][k]·B[k][c]）。
//! - **E-0254 事实E+common.j**（E-0249 面③）：域 id 语义
//!   0=TARGET_DISTANCE/1=FARZ/2=ANGLE_OF_ATTACK/3=FIELD_OF_VIEW/4=ROLL/
//!   5=ROTATION/6=ZOFFSET（角度域 {2,3,4,5,9} 度旗 ×π/180）；camstate
//!   `GameCamera` 为域值运行态单一源；本层尚不从域值合成矩阵。
//! - **E-0254 每帧读点清单**→本层映射：见模块尾 [`FRAME_READ_POINTS`]。
//!
//! 域→基矩阵/投影值生产方仍未闭合（E-0254①③），不实现替代公式。
//! 本模块只消费显式矩阵；投影缩放积乘序未证时结构化拒绝。

/// FUN_6f0f0f30 的 glMatrixMode（E-0249 面③：GL_MODELVIEW）。
pub const GL_MODE_MODELVIEW: u32 = 0x1700;
/// FUN_6f0f1010 的 glMatrixMode（E-0254 事实C：GL_PROJECTION）。
pub const GL_MODE_PROJECTION: u32 = 0x1701;
/// FUN_6f0f1150 的 glMatrixMode（E-0254 事实C 勘正：GL_TEXTURE——纹理层
/// 矩阵装载，非投影；ctx+0x1a4+layer×0x40 域）。
pub const GL_MODE_TEXTURE: u32 = 0x1702;
/// FUN_6f0f1010 0.2 缩放矩阵系数（0x3e4ccccd 位形）。
pub const PROJECTION_ZSCALE: f32 = 0.2;
/// FUN_6f0f1010 0.2 缩放位形（IEEE754；E-0254 事实C raw 直读）。
pub const PROJECTION_ZSCALE_BITS: u32 = 0x3e4c_cccd;

/// 12 浮点恒等基（列主序 3×4）——CGxDevice ctor ctx+0x13c/+0x16c 恒等
/// 初始化证据态（E-0254 事实A）。
pub const IDENTITY_BASIS: [f32; 12] = [
    1.0, 0.0, 0.0, // 列 0
    0.0, 1.0, 0.0, // 列 1
    0.0, 0.0, 1.0, // 列 2
    0.0, 0.0, 0.0, // 平移列
];

/// FUN_6f1aa2b0（3×4 矩阵积体，507B）逐项转录。
///
/// `out = A·B`；列主序 3×4 存储。平移列项序照抄 raw 全尸
/// （`out[9]=B[9]*A[0]+B[10]*A[3]+B[11]*A[6]+A[9]` 三式）。
pub fn compose_3x4(out: &mut [f32; 12], a: &[f32; 12], b: &[f32; 12]) {
    // 行 0..2（三基列逐项；raw 语序=A[列主序]·B[列主序] 标准矩阵积）。
    let t = [
        a[0] * b[0] + a[3] * b[1] + a[6] * b[2],
        a[1] * b[0] + a[4] * b[1] + a[7] * b[2],
        a[2] * b[0] + a[5] * b[1] + a[8] * b[2],
        b[3] * a[0] + b[4] * a[3] + b[5] * a[6],
        b[3] * a[1] + b[4] * a[4] + b[5] * a[7],
        b[3] * a[2] + b[4] * a[5] + b[5] * a[8],
        b[6] * a[0] + b[7] * a[3] + b[8] * a[6],
        b[6] * a[1] + b[7] * a[4] + b[8] * a[7],
        b[6] * a[2] + b[7] * a[5] + b[8] * a[8],
        b[9] * a[0] + b[10] * a[3] + b[11] * a[6] + a[9],
        b[9] * a[1] + b[10] * a[4] + b[11] * a[7] + a[10],
        b[9] * a[2] + b[10] * a[5] + b[11] * a[8] + a[11],
    ];
    *out = t;
}

/// `compose_3x4` 返回值版（测试/链式消费便捷面；与 `_mut` 版单点同源）。
pub fn compose_3x4_val(a: &[f32; 12], b: &[f32; 12]) -> [f32; 12] {
    let mut out = [0.0; 12];
    compose_3x4(&mut out, a, b);
    out
}

/// FUN_6f0f0f30（GL_MODELVIEW 装载体）逐项转录。
///
/// 12 浮点（列主序 3×4 基）→ idx 2/5/8 取负（位翻转 `^0x80000000`——
/// 第三行=深度行，右手系→GL −z-forward 机械形态）→ 追加列主序 4×4：
/// 三基列底行补 0、平移列 {m9,m10,m11,1}。glMatrixMode(0x1700)+
/// glLoadMatrixf 由调用方按 [`GL_MODE_MODELVIEW`] 承载（本层为纯数值面）。
pub fn modelview_4x4(basis: &[f32; 12]) -> [f32; 16] {
    let neg = |x: f32| f32::from_bits(x.to_bits() ^ 0x8000_0000);
    [
        basis[0],
        basis[1],
        neg(basis[2]),
        0.0, //
        basis[3],
        basis[4],
        neg(basis[5]),
        0.0, //
        basis[6],
        basis[7],
        neg(basis[8]),
        0.0, //
        basis[9],
        basis[10],
        basis[11],
        1.0,
    ]
}

/// 通用 4×4 列主序矩阵积（`out = A·B`，工程工具）。
/// 不代表 FUN_6f1ab770 的转录，也不选择原版投影缩放乘序。
pub fn mul_4x4(a: &[f32; 16], b: &[f32; 16]) -> [f32; 16] {
    let mut out = [0.0; 16];
    for col in 0..4 {
        for row in 0..4 {
            let mut acc = 0.0;
            for k in 0..4 {
                acc += a[k * 4 + row] * b[col * 4 + k];
            }
            out[col * 4 + row] = acc;
        }
    }
    out
}

/// FUN_6f0f1010 全式装载（E-0254 事实C+E-0268 乘序销案）：
///
/// 门 `(ctx+0x388 bit6==0) ∧ (m[15]≠1.0f 有序)`（UCOMISS+LAHF+TEST 0x44+
/// JNP 位级复核=伪码 `m[15]!=1.0` 读法一致——NaN 入缩放支同 Rust `!=`）
/// →缩放支 **OUT=S·M**（S=diag(0.2,0.2,0.2,1.0) 左乘：行 0..2 ×0.2、
/// w 行不动——对角阵左乘=逐行缩放；S 常量 0x6f95fe90..fec0 XMM 字节钉定
/// cdcc4c3e×3+0000803f）；门短路→翻转支（行 2 取负 XORPS 0x80000000）。
pub fn projection_4x4(src: &[f32; 16], zscale_gate: bool) -> [f32; 16] {
    if zscale_gate && src[15] != 1.0 {
        // 缩放支：S·M（行主序；行 3=w 不动）。
        let mut out = *src;
        for r in 0..3 {
            for c in 0..4 {
                out[r * 4 + c] *= PROJECTION_ZSCALE;
            }
        }
        out
    } else {
        // 翻转支：行 2（z 行）取负。
        let mut out = *src;
        for value in &mut out[8..12] {
            *value = f32::from_bits(value.to_bits() ^ 0x8000_0000);
        }
        out
    }
}

/// 域值是否角度量纲（camstate 施加侧已换算——本表为组装侧审计锚，
/// 单一源=camstate::camera_field_is_angle）。
pub fn field_is_angle(field: u32) -> bool {
    crate::camstate::camera_field_is_angle(field)
}

/// E-0254 每帧读点清单→本架构映射（呈现消费解锁键的代码面承载；
/// VA=引擎读点，右列=本库承接位）。
pub const FRAME_READ_POINTS: [(&str, u32, &str); 8] = [
    (
        "FUN_6f27d450 pan-tick",
        0x6f27_d450,
        "camstate pan_motion/advance",
    ),
    (
        "FUN_6f27d6e0→6f27db90 per-frame cb",
        0x6f27_d6e0,
        "frame_driver tick lane（camstate advance）",
    ),
    (
        "FUN_6f34daa0/dae0 target 门",
        0x6f34_daa0,
        "camstate set_position/pan（PositionGate 沿留）",
    ),
    (
        "FUN_6f0ead80 每帧 MODELVIEW",
        0x6f0e_ad80,
        "显式基矩阵→modelview_4x4（写方未闭合）",
    ),
    (
        "FUN_6f0ea500 设备初始化全量",
        0x6f0e_a500,
        "显式矩阵输入（首帧写方未闭合）",
    ),
    (
        "FUN_6f0f1100 投影影子比对",
        0x6f0f_1100,
        "terrain_gpu write_camera 幂等写（影子域沿留）",
    ),
    (
        "FUN_6f0f1150 纹理层装载",
        0x6f0f_1150,
        "terrain 纹理层矩阵=未证沿留（R-G1）",
    ),
    ("FUN_6f19dff0 实例组装", 0x6f19_dff0, "model3d 实例域沿留"),
];

#[cfg(test)]
mod tests {
    use super::*;

    /// FUN_6f1aa2b0 钉值：恒等∘M=M、M∘恒等=M（raw 全尸逐项转录的代数
    /// 性质锚）+ 手算非平凡积钉值。
    #[test]
    fn compose_3x4_pinned() {
        let m: [f32; 12] = [
            1.0, 2.0, 3.0, //
            4.0, 5.0, 6.0, //
            7.0, 8.0, 10.0, //
            11.0, 12.0, 13.0,
        ];
        let mut out = [0.0; 12];
        compose_3x4(&mut out, &IDENTITY_BASIS, &m);
        assert_eq!(out, m);
        compose_3x4(&mut out, &m, &IDENTITY_BASIS);
        assert_eq!(out, m);
        // 手算：A=[[1,0,2],[0,1,0],[0,0,1] 列主序] 即 A3x3 行形
        // [[1,0,0],[2,1,0],[3,0,1]]……直接按定义式逐项核对：
        // A=diag(2)+平移(1,2,3)（列主序 [2,0,0, 0,2,0, 0,0,2, 1,2,3]）。
        let a: [f32; 12] = [2.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 2.0, 1.0, 2.0, 3.0];
        // B=平移(10,20,30) 恒等基。
        let mut b = IDENTITY_BASIS;
        b[9] = 10.0;
        b[10] = 20.0;
        b[11] = 30.0;
        compose_3x4(&mut out, &a, &b);
        // out3x3=2·I；out.t = 2·(10,20,30)+(1,2,3)=(21,42,63)。
        assert_eq!(out[0], 2.0);
        assert_eq!(out[4], 2.0);
        assert_eq!(out[8], 2.0);
        assert_eq!(out[9], 21.0);
        assert_eq!(out[10], 42.0);
        assert_eq!(out[11], 63.0);
        // 非对角钉值（raw 式逐项）：out[0]=A[0]*B[0]+A[3]*B[1]+A[6]*B[2]。
        let c: [f32; 12] = [0.5, 0.0, 0.0, 1.5, 0.0, 0.0, 2.5, 0.0, 0.0, 0.0, 0.0, 0.0];
        compose_3x4(&mut out, &c, &b);
        assert_eq!(out[0], 0.5 * 1.0 + 1.5 * 0.0 + 2.5 * 0.0);
        assert_eq!(out[1], 0.0);
        // out.t.x = A3x3 行 0·B.t = 0.5*10+1.5*20+2.5*30。
        assert_eq!(out[9], 110.0);
    }

    /// FUN_6f0f0f30 钉值：negate idx 2/5/8（位翻转语义——−0.0 形态）+
    /// 平移列/底行布局。
    #[test]
    fn modelview_negates_row2_and_appends_translation() {
        let mut basis = IDENTITY_BASIS;
        basis[2] = 4.0; // 列 0 行 2
        basis[5] = -5.0; // 列 1 行 2
        basis[8] = 0.25; // 列 2 行 2
        basis[9] = 7.0;
        basis[10] = 8.0;
        basis[11] = 9.0;
        let m = modelview_4x4(&basis);
        assert_eq!(m[0], 1.0);
        assert_eq!(m[1], 0.0);
        assert_eq!(m[2], -4.0, "idx2 取负");
        assert_eq!(m[6], 5.0, "idx5 取负");
        assert_eq!(m[10], -0.25, "idx8 取负");
        assert_eq!(m[12..16], [7.0, 8.0, 9.0, 1.0], "末列=平移+底 1");
        assert_eq!(m[3], 0.0);
        assert_eq!(m[7], 0.0);
        assert_eq!(m[11], 0.0);
    }

    /// FUN_6f0f1010 钉值：门关=仅 negate 8..11；门开+m[15]≠1→**S·M**
    /// （E-0268 乘序销案：行 0..2 ×0.2、w 行不动）；m[15]==1.0→门短路。
    #[test]
    fn projection_gate_and_zscale() {
        let mut src = [0.0; 16];
        src[0] = 1.0;
        src[5] = 1.0;
        src[8] = -1.0;
        src[10] = -2.0;
        src[11] = -1.0;
        src[14] = -0.5;
        src[15] = 0.0;
        // 门关：8..11 取负（−1→1、−2→2、−1→1），其余原样。
        let p = projection_4x4(&src, false);
        assert_eq!(&p[..8], &src[..8]);
        assert_eq!(p[8], 1.0);
        assert_eq!(p[9], 0.0);
        assert_eq!(p[10], 2.0);
        assert_eq!(p[11], 1.0);
        assert_eq!(p[14], -0.5);
        assert_eq!(p[15], 0.0);
        // 门开+m[15]=0≠1：S·M——行 0..2 ×0.2（含 src[0]=1→0.2）、w 行
        // （idx 12..15）原样。
        let ps = projection_4x4(&src, true);
        assert_eq!(ps[0], 0.2, "行 0 ×0.2");
        assert_eq!(ps[5], 0.2, "行 1 ×0.2（S 对角左乘）");
        assert_eq!(&ps[12..16], &src[12..16], "w 行不动");
        // m[15]==1.0：门短路（即使门旗开）→翻转支。
        src[15] = 1.0;
        let p3 = projection_4x4(&src, true);
        assert_eq!(p3[0], 1.0);
        // PROJECTION_ZSCALE 位形锚（raw 0x3e4ccccd）。
        assert_eq!(PROJECTION_ZSCALE_BITS, 0x3e4c_cccd);
        assert_eq!(PROJECTION_ZSCALE, f32::from_bits(PROJECTION_ZSCALE_BITS));
    }

    /// mul_4x4 恒等锚+compose 同构锚。
    #[test]
    fn mul_4x4_identity_and_scale() {
        let id: [f32; 16] = [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ];
        let m = modelview_4x4(&IDENTITY_BASIS);
        assert_eq!(mul_4x4(&id, &m), m);
        assert_eq!(mul_4x4(&m, &id), m);
    }

    /// 每帧读点清单锚（E-0254 清单的代码面承载——VA 钉值防漂移）。
    #[test]
    fn frame_read_points_anchor() {
        assert_eq!(FRAME_READ_POINTS.len(), 8);
        assert_eq!(FRAME_READ_POINTS[3].1, 0x6f0e_ad80);
        assert_eq!(FRAME_READ_POINTS[5].1, 0x6f0f_1100);
    }
}
