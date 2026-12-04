use crate::model::{KeyFrameF32, KeyTrackF32};

// —————————————————
// E-0276 事实①消费：插值基表与分派语义（基表字节定谳——2026-11-18）
// —————————————————

/// 分派体 VA（FUN_6f77a720(locator, span, out)：lineType=[ctx+0x18]；
/// >3 返不写 out；0/默认=帧A值保持；1=线性；2/3=四基壳）。
pub const FN_INTERP_DISPATCH: u32 = 0x6f77_a720;
/// 回绕跨度体 VA（FUN_6f78a1b0(a,b,dur)=t(b)−t(a)，负则 +dur）。
pub const FN_SPAN_WRAP: u32 = 0x6f78_a1b0;
/// 基系数 Horner 求值体 VA（FUN_6f7897f0：`((c0·t+c1)·t+c2)·t+c3`，
/// 内存序=c0..c3、行距 0x10）。
pub const FN_BASIS_HORNER: u32 = 0x6f78_97f0;
/// 线性求值体 VA（FUN_6f789510：`out=(1−t)·a+b·t`）。
pub const FN_LINEAR_EVAL: u32 = 0x6f78_9510;
/// lineType 2 基表 VA（@0x6fb6a8b0=Hermite——基表字节直读 raw e0276r）。
pub const BASIS_TABLE_HERMITE: u32 = 0x6fb6_a8b0;
/// lineType 3 基表 VA（@0x6fb6a8f0=Bezier(Bernstein)）。
pub const BASIS_TABLE_BEZIER: u32 = 0x6fb6_a8f0;

/// Hermite 基表（@0x6fb6a8b0 行 0..3 逐 float 字节直读）：行 r 系数
/// (c0,c1,c2,c3) 依 Horner 展开为 `c0·t³+c1·t²+c2·t+c3`——
/// h00=2t³−3t²+1、h10=t³−2t²+t、h01=t³−t²、h11=−2t³+3t²。
pub const HERMITE_BASIS: [[f32; 4]; 4] = [
    [2.0, -3.0, 0.0, 1.0],
    [1.0, -2.0, 1.0, 0.0],
    [1.0, -1.0, 0.0, 0.0],
    [-2.0, 3.0, 0.0, 0.0],
];

/// Bezier(Bernstein) 基表（@0x6fb6a8f0 行 0..3）——(1−t)³、3t(1−t)²、
/// 3t²(1−t)、t³。
pub const BEZIER_BASIS: [[f32; 4]; 4] = [
    [-1.0, 3.0, -3.0, 1.0],
    [3.0, -6.0, 3.0, 0.0],
    [-3.0, 3.0, 0.0, 0.0],
    [1.0, 0.0, 0.0, 0.0],
];

/// 基系数单行 Horner（FUN_6f7897f0 逐式：`((c0·t+c1)·t+c2)·t+c3`）。
pub(super) fn basis_row(row: &[f32; 4], t: f32) -> f32 {
    ((row[0] * t + row[1]) * t + row[2]) * t + row[3]
}

/// 回绕跨度（FUN_6f78a1b0 逐式：i32 域 `span=t(b)−t(a)`，负则 +dur——
/// 全局序列支尾帧 b 回绕 0 时 t(b)<t(a) 的取模跨度）。
pub fn wrap_span(t_a: i32, t_b: i32, dur: i32) -> i32 {
    let s = t_b - t_a;
    if s < 0 {
        s + dur
    } else {
        s
    }
}

/// 帧对求值·分派语义（FUN_6f77a720 全支转录；f=帧内时间/跨度，由
/// [`sample_track`] 定位产出）：
/// - 0/默认：帧A值保持（`out=*(帧A+4)`——FUN_6f77bb40 恒等包装后直读）；
/// - 1：线性 `out=(1−f)·a+b·f`（FUN_6f789510）；
/// - 2：Hermite 四基壳（FUN_6f789ab0→FUN_6f7891d0，基表
///   [`HERMITE_BASIS`]）；
/// - 3：Bezier 四基壳（FUN_6f789a00→FUN_6f788e90，基表 [`BEZIER_BASIS`]）；
/// - >3：引擎不写 out——语料零样本，本面帧A承载注记（无旧值语境）。
///
/// 四基壳公式（wrapper asm 钉：ECX=a.value、EDX=a.outTan、栈参 b.inTan/
/// b.value；系数=表行 0..3）：`out = a.value·φ0 + a.outTan·φ1 +
/// b.inTan·φ2 + b.value·φ3`——切线直接作控制点/切矢，**无跨度归一化**。
/// 帧内存序 `{time, values, inTan, outTan}`（E-0235 读体）：a.outTan=
/// `tangents[dim+i]`、b.inTan=`tangents[i]`；切线缺席（解析读体
/// lineType>1 必产——结构不可能面）=防御零承载。
pub(crate) fn eval_pair(line_type: u32, a: &KeyFrameF32, b: &KeyFrameF32, f: f32) -> Vec<f32> {
    let dim = a.values.len().min(b.values.len());
    match line_type {
        1 => (0..dim)
            .map(|i| (1.0 - f) * a.values[i] + b.values[i] * f)
            .collect(),
        2 => basis_eval(&HERMITE_BASIS, a, b, f, dim),
        3 => basis_eval(&BEZIER_BASIS, a, b, f, dim),
        // 0/默认=帧A保持；>3=引擎不写 out（本面帧A承载注记，语料零样本）。
        _ => a.values.clone(),
    }
}

/// 四基壳共体（FUN_6f7891d0/6f788e90——两壳伪码同构，基表指针分表）。
fn basis_eval(
    table: &[[f32; 4]; 4],
    a: &KeyFrameF32,
    b: &KeyFrameF32,
    f: f32,
    dim: usize,
) -> Vec<f32> {
    let phi = [
        basis_row(&table[0], f),
        basis_row(&table[1], f),
        basis_row(&table[2], f),
        basis_row(&table[3], f),
    ];
    (0..dim)
        .map(|i| {
            let a_out = a.tangents.get(dim + i).copied().unwrap_or(0.0);
            let b_in = b.tangents.get(i).copied().unwrap_or(0.0);
            a.values[i] * phi[0] + a_out * phi[1] + b_in * phi[2] + b.values[i] * phi[3]
        })
        .collect()
}

/// 键轨采样（E-0276 事实①基表求值：帧对定位→[`eval_pair`] 分派）。
/// 公开=相机键轨（KCTR/KTTR/KCRL）镜头动画面复用（P2 摄像机刀）+集成
/// 测试真档逐值对拍（tests/model_anim_e0276）。
/// 边界=帧值直取（t≤首帧/≥尾帧——循环路达尾即停的尾帧保持等效承载，
/// 见模块头序列时间域注记）。
pub fn sample_track(track: &KeyTrackF32, t: f32) -> Vec<f32> {
    let frames = &track.frames;
    if frames.is_empty() {
        return Vec::new();
    }
    if frames.len() == 1 || t <= frames[0].time as f32 {
        return frames[0].values.clone();
    }
    let last = &frames[frames.len() - 1];
    if t >= last.time as f32 {
        return last.values.clone();
    }
    for w in frames.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        if t >= a.time as f32 && t <= b.time as f32 {
            // 文件帧时升序（引擎前向扫描同前提）→span 恒正；回绕负跨度
            // 仅全局序列支（FUN_6f789960 尾帧 b 回绕 0——本面未建模，
            // [`wrap_span`] 为该支的已证原语）。
            let span = (b.time - a.time) as f32;
            let f = if span > 0.0 {
                (t - a.time as f32) / span
            } else {
                0.0
            };
            return eval_pair(track.line_type, a, b, f);
        }
    }
    last.values.clone()
}

/// **FUN_6f883ca0 消费（E-0235 ao 定谳·w30 消费刀）**：dot=Σa·b；
/// `dot<0.9` 球面支——dot<0 符号翻转（b 权重带 −1 旗）、
/// sinΩ=√|1−dot²|、`|sinΩ|<4.7683716e-07`(2⁻²¹) 反向对守卫（拷贝 a——
/// raw 体 `*in_ECX←*in_EDX`，EDX=a 经 nlerp 权重映射钉）、Ω=atan2、
/// `out=a·sin((1−t)Ω)/sinΩ + b·sin(tΩ)/sinΩ·sign`；`dot≥0.9` nlerp 支
/// ——`a(1−t)+b·t` 归一（**无符号翻转**——raw 体该支零翻转；阈值域
/// dot≥0.9 排除负半球）。勘正旧 0.9995 工程阈值+守卫返 a/b 面积差。
pub(super) fn quat_slerp(a: &[f32], b: &[f32], f: f32) -> [f32; 4] {
    let dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    if dot < 0.9 {
        let (d, sign) = if dot < 0.0 { (-dot, -1.0) } else { (dot, 1.0) };
        let sin_o = (1.0f32 - d * d).abs().sqrt();
        if sin_o.abs() < 4.768_371_6e-07 {
            return [a[0], a[1], a[2], a[3]];
        }
        let omega = sin_o.atan2(d);
        let inv = 1.0 / sin_o;
        let wa = ((1.0 - f) * omega).sin() * inv;
        let wb = (f * omega).sin() * inv * sign;
        [
            a[0] * wa + b[0] * wb,
            a[1] * wa + b[1] * wb,
            a[2] * wa + b[2] * wb,
            a[3] * wa + b[3] * wb,
        ]
    } else {
        let mut o = [
            a[0] * (1.0 - f) + b[0] * f,
            a[1] * (1.0 - f) + b[1] * f,
            a[2] * (1.0 - f) + b[2] * f,
            a[3] * (1.0 - f) + b[3] * f,
        ];
        let l = (o[0] * o[0] + o[1] * o[1] + o[2] * o[2] + o[3] * o[3]).sqrt();
        if l > 0.0 {
            for v in o.iter_mut() {
                *v /= l;
            }
        }
        o
    }
}

/// **FUN_6f883fa0 消费（E-0235 ao 事实㉖·quat lineType 2=球面 Hermite）**：
/// `out = slerp(slerp(a.values,b.values,t), slerp(a.outTan,b.inTan,t), 2t(1−t))`
/// （squad 形，**不走基表张量**——与 vec3/标量 97f0 基表分立）。操作数配对
/// 经 wrapper FUN_6f789b40 实参直读钉：显式栈参 `(t, A+0x24〔=A.outTan〕,
/// B+0x14〔=B.inTan〕, B+4〔=B.values〕)`+隐藏寄存器 A.values（vec3 核
/// FUN_6f7893c0 同构 ABI：ECX/EDX 承 A 侧操作数）；端点连续性 t=0→A.values/
/// t=1→B.values 自洽。切线缺席（lt2 解析必产——结构不可能面）=防御零承载
/// （与 [`basis_eval`] 同口径）。
pub(super) fn quat_squad(a: &KeyFrameF32, b: &KeyFrameF32, f: f32) -> [f32; 4] {
    let a_out = [
        a.tangents.get(4).copied().unwrap_or(0.0),
        a.tangents.get(5).copied().unwrap_or(0.0),
        a.tangents.get(6).copied().unwrap_or(0.0),
        a.tangents.get(7).copied().unwrap_or(0.0),
    ];
    let b_in = [
        b.tangents.get(0).copied().unwrap_or(0.0),
        b.tangents.get(1).copied().unwrap_or(0.0),
        b.tangents.get(2).copied().unwrap_or(0.0),
        b.tangents.get(3).copied().unwrap_or(0.0),
    ];
    let r1 = quat_slerp(&a_out, &b_in, f);
    let r2 = quat_slerp(&a.values, &b.values, f);
    quat_slerp(&r2, &r1, (1.0 - f) * f * 2.0)
}

/// **quat 轨 lineType 分派（E-0235 ao 事实㉖·d180/ae30 双路）**：
/// 0/默认=帧 A 拷贝（d180 switch default）、1=slerp（FUN_6f789c20→ca0）、
/// 2=球面 Hermite（FUN_6f789b40→fa0 squad）、**3=空桩**（FUN_6f789a90
/// return 无操作；ae30 内联 ≥3 不写 out——两路一致保持缺省四元数；E-0302
/// 第 57 轮契约 8 机械确认）、>3 同不写（d180 前置 `3<uVar5` return）。
/// 缺省=恒等 {0,0,0,1}（(x,y,z,w)；引擎恒等常量 0x6f95fec0）。
pub(super) fn quat_eval(line_type: u32, a: &KeyFrameF32, b: &KeyFrameF32, f: f32) -> [f32; 4] {
    match line_type {
        1 => quat_slerp(&a.values, &b.values, f),
        2 => quat_squad(a, b, f),
        0 => [a.values[0], a.values[1], a.values[2], a.values[3]],
        _ => [0.0, 0.0, 0.0, 1.0],
    }
}

/// 四元数 (x,y,z,w)→3×3（列主序 9 元；E-0302 事实⑨＋第 57 轮勘正 5 消费——
/// 文件＝引擎＝(x,y,z,w)，实部在 +0xc：施加原语 FUN_6f1aac70 的 q3 只以一次方
/// 出现＝实部；引擎恒等常量 0x6f95fec0=(0,0,0,1) 同序。旧「wxyz 承载」读法把
/// 恒等键 (0,0,0,1) 读成绕 z 180°＝E-0301「证伪锚」360/996.5 的来源）。
pub(super) fn quat_to_mat3(q: &[f32]) -> [f32; 9] {
    let (x, y, z, w) = (q[0], q[1], q[2], q[3]);
    [
        1.0 - 2.0 * (y * y + z * z),
        2.0 * (x * y + z * w),
        2.0 * (x * z - y * w),
        2.0 * (x * y - z * w),
        1.0 - 2.0 * (x * x + z * z),
        2.0 * (y * z + x * w),
        2.0 * (x * z + y * w),
        2.0 * (y * z - x * w),
        1.0 - 2.0 * (x * x + y * y),
    ]
}
