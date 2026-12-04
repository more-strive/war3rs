// ── A 节矩阵原语 ──

use super::*;

/// `FUN_6f0d0af0`／`FUN_6f729040`：恒等阵。
pub fn mat_identity() -> Mat4 {
    [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ]
}

/// `FUN_6f1ad5f0`：轴角→4×4。`normalize==false` 时轴按 `1/F(sqrt_d(D(len2)))` 归一
/// （`len2=((y·y+x·x)+z·z)` f32）。`c=F(cos_d(D(角)))`、`s=F(sin_d(D(角)))`、`t=1.0−c`；
/// 逐槽式（I-S 导出式）：`m0=(x·x)·t+c`、`m1=t·(y·x)+z·s`、`m2=t·(z·x)−y·s`、
/// `m4=t·(y·x)−z·s`、`m5=(y·y)·t+c`、`m6=t·(z·y)+x·s`、`m8=t·(z·x)+y·s`、
/// `m9=t·(y·z)−x·s`、`m10=(z·z)·t+c`。
pub fn mat_axis_angle(angle: f32, axis: Vec3, normalize: bool) -> Mat4 {
    let [mut x, mut y, mut z] = axis;
    if !normalize {
        let len2 = (y * y + x * x) + (z * z);
        let inv = 1.0f32 / ((len2 as f64).sqrt() as f32);
        x = inv * x;
        y = inv * y;
        z = inv * z;
    }
    let s = (angle as f64).sin() as f32;
    let c = (angle as f64).cos() as f32;
    let t = 1.0f32 - c;
    [
        (x * x) * t + c,
        t * (y * x) + z * s,
        t * (z * x) - y * s,
        0.0,
        t * (y * x) - z * s,
        (y * y) * t + c,
        t * (z * y) + x * s,
        0.0,
        t * (z * x) + y * s,
        t * (y * z) - x * s,
        (z * z) * t + c,
        0.0,
        0.0,
        0.0,
        0.0,
        1.0,
    ]
}

/// `FUN_6f1ab770`：`out[4·i+j]=((A[j]·B[4i]+A[4+j]·B[4i+1])+A[8+j]·B[4i+2])+A[12+j]·B[4i+3]`
/// （行向量读法 `v·out=(v·B)·A`：B 先作用、A 后作用）。
pub fn mat_compose(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [0.0f32; 16];
    for i in 0..4 {
        for j in 0..4 {
            out[4 * i + j] = ((a[j] * b[4 * i] + a[4 + j] * b[4 * i + 1])
                + a[8 + j] * b[4 * i + 2])
                + a[12 + j] * b[4 * i + 3];
        }
    }
    out
}

/// `FUN_6f1ade60`：`M[12+i]=((M[4+i]·P.y+P.x·M[i])+M[8+i]·P.z)+M[12+i]`（i=0..2），即
/// `M:=T(P)·M`——平移作用在既有变换之后；恒等阵上直接得 `M[12..15]=P`。
pub fn mat_translate(m: &mut Mat4, p: Vec3) {
    m[12] = ((m[4] * p[1] + p[0] * m[0]) + m[8] * p[2]) + m[12];
    m[13] = ((m[1] * p[0] + m[5] * p[1]) + m[9] * p[2]) + m[13];
    m[14] = ((m[2] * p[0] + m[6] * p[1]) + m[10] * p[2]) + m[14];
}

/// `FUN_6f1ad590`：`this:=FUN_6f1ab770(this,R)`（先写临时阵再整块拷回）⇒ 顶点先旋转、后平移。
pub fn mat_rotate_into(m: &mut Mat4, angle: f32, axis: Vec3, normalize: bool) {
    let r = mat_axis_angle(angle, axis, normalize);
    *m = mat_compose(m, &r);
}

/// `FUN_6f1ab630`：`out[c]=((v.y·M[4+c]+v.x·M[c])+v.z·M[8+c])+M[12+c]`（c=0..2），含平移。
pub fn mat_transform(m: &Mat4, v: Vec3) -> Vec3 {
    [
        ((m[4] * v[1] + v[0] * m[0]) + m[8] * v[2]) + m[12],
        ((m[1] * v[0] + m[5] * v[1]) + m[9] * v[2]) + m[13],
        ((m[2] * v[0] + m[6] * v[1]) + m[10] * v[2]) + m[14],
    ]
}

// ── E 节 1：格记录解码 ──

/// 格原点 (x,y,z)（E 节 1 三式；常数 98304.0／6144.0）。
pub fn record_origin(rec: &CornerRecordLoad) -> Vec3 {
    [rec.decode_x(), rec.decode_y(), rec.decode_z()]
}

/// 层号＝`rec.byte10&0xf`。
pub fn record_layer(rec: &CornerRecordLoad) -> u32 {
    u32::from(rec.byte10 & 0xf)
}

/// 格键＝`rec.dword1&0x3ffff`（装载态＝线性下标 `(W+1)·row+col` 的低 18 位）。
pub fn record_cell_key(rec: &CornerRecordLoad) -> u32 {
    rec.rec1 & CELL_KEY_MASK
}

/// `cvttss2si r32`：向零截断；NaN／±inf／越界＝整数不定值 `0x80000000`（Rust `as` 的饱和
/// 转换在 NaN 上得 0，与此不同）。
pub fn cvttss2si(v: f32) -> i32 {
    if v.is_nan() || v >= 2147483648.0f32 || v < -2147483648.0f32 {
        i32::MIN
    } else {
        v as i32
    }
}
