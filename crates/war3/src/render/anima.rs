//! 模型骨架动画求值器（E-0235 刀10·⑤班消费面：主菜单背景动画面）。
//!
//! **工程承载声明（未证处不实现——沿留登记）**：
//! - 插值形（**E-0276 事实①定谳·基表字节**）：分派体 FUN_6f77a720——
//!   lineType 0/默认=帧A值保持（out=*(帧A+4)）、1=线性、**2=Hermite**
//!   （基表 @0x6fb6a8b0）、**3=Bezier(Bernstein)**（基表 @0x6fb6a8f0）；
//!   **勘正社区口径对调**（通行 MDX 说明相反，基表字节直证——与社区
//!   文档不一致处以证据档为准）；>3=引擎不写 out（语料零样本，本面帧A
//!   承载注记）。四基壳公式（FUN_6f789ab0 wrapper asm 钉）：
//!   `out = a.value·φ0 + a.outTan·φ1 + b.inTan·φ2 + b.value·φ3`——
//!   切线直接作控制点/切矢，无跨度归一化。
//! - 旋转：KGRT dim4=四元数，**分量序＝(x,y,z,w)、实部在末**（E-0302 事实⑨＋第 57
//!   轮勘正 5：施加原语 FUN_6f1aac70 的 `this←S·this`、this＝12 浮点行主序 3×4；
//!   文件＝引擎＝(x,y,z,w)，恒等=(0,0,0,1)——原「wxyz 承载」首程假设证伪，2026-11-27
//!   菜单第 58 轮刀①改读）。
//!   **插值定谳消费（E-0235 ao 事实㉖·w30 消费刀）**：lineType 1=slerp
//!   真身 FUN_6f883ca0（dot<0.9 球面+符号翻转+2⁻²¹ 守卫/dot≥0.9 nlerp
//!   归一）、2=球面 Hermite FUN_6f883fa0（squad 形双 slerp+2t(1−t) 中参，
//!   不走基表张量）、3/>3=空桩保持缺省、0=帧 A 拷贝（d180/ae30 双路）。
//!   T·R·S 施加序与 PIVT 消费＝E-0302 第 57 轮事实⑫⑬（菜单路径的局部步
//!   [`sampler::trs_local`]／骨调色板 [`sampler::bone_palette_entry`]；本文件
//!   旧入口 `evaluate` 不含枢轴差）。
//! - 骨矩阵域：FUN_6f0f1370 蒙皮站实证=0x30 步进 {3×3 旋转缩放 +平移}
//!   列主序乘位（`pfVar15[1] = m1·x + m4·y + m7·z + m10`）——本面同构
//!   行列乘式组装。
//! - **节点域=跨节全局 id 带**（E-0235 事实㉑ 消费·带升级刀）：终结体
//!   `FUN_6f81dd60` 的 id 表（`index|typeId` 十臂）即「注册序=声明序×
//!   节内序」的跨节全局带，parentId 在终结期经该表换算为对象指针——
//!   节点带取 BONE/LITE/HELP/ATCH/PREM/EVTS/PRE2/CLID/RIBB/SNEM 十节
//!   gen 核按 objectId 升序（GEOA 无注册面不入）；父链=parent_id 经带
//!   解析（旧承载 bones+helpers 拼接会把 LITE 段 id 误映射到 helpers
//!   前段、helper 自身带位偏移——本刀修复）。**带序≠拓扑序（真档
//!   实测）**：全带含后向父链（子 id<父 id），求值=备忘录递归非声明序
//!   单遍（旧「声明序=拓扑序」为双节拼接下的推论，全带面证伪）。
//! - GNDX=每顶点 u8 **矩阵组下标**（提交站字节消费实证）；**组链消费刀
//!   （E-0235 ac 班 raw 直读）定谳**：FUN_6f749c10 逐组循环——组尺寸读
//!   `doc+0x58`（MTGC，×4 步）+运行偏移 `local_14` 步进，`Ordinal_405(旧,
//!   组尺寸×2)` u16 数组+逐 u16 拷贝 `MATS[off+i]`（源=`doc+0x68`）——
//!   **GNDX→组→组员节点 id 表**三段间接链（旧「直寻带」承载退役）。语料
//!   普查（三模型 54 集）：sum(MTGC)==MATS 数 54/54、GNDX max<组数全过、
//!   非恒等映射常态（MainMenu3d 509/529 组——组 0=[255]、组 1=[255,256]）、
//!   节点 id 域越 u8（mats_max=373——引擎 u16 数组同证，本面 `u16` 域）。
//!   **ak 班装载侧定谳**（事实㉓）：运行期矩阵组带=FUN_6f749a00 三段装载
//!   ——源 `[文档+0x70 计数]/[+0x74 基]` 0x18 步长记录 `{+0 值,+0xc 长,
//!   +0x10 u16 指针}`→槽 `[模型对象+0x74]`（与 FUN_6f749c10 准备体互补）
//!   ——**u16 域证据闭合**；渲染分派形=FUN_6f7c0c20 侵入链循环虚调
//!   `节点+0x10 对象 vtable 槽 0x10c`（this=[帧对象+4]——求值本体未达）。
//!   **多骨组组合=E-0276 事实④定谳**（FUN_6f12e200 全分支+E-0265 U-①
//!   收口）：**逐分量等权算术平均（含平移分量与别名重叠守护）**——
//!   1 员=直拷/2 员=(A+B)×0.5/3 员=(A+B+C)×0.3333333f32（常量
//!   0x3EAAAAAA 字节级钉）/≥4 员=首员拷贝+逐员累加+除以 N（除数=
//!   (double)N）——非矩阵积、**非首员承载（E-0260 消费注记「首组员
//!   刚性承载维持」就地证伪改判）**；构建侧=调色板写入 FUN_6f12e600
//!   （节点组数 +0xf0==0→节点矩阵直拷，≠0→逐组 FUN_6f12e200 写 0x30
//!   连续条目）。
//! - **蒙皮施加形=E-0260 ② 定谳消费（0x30 调色板路径）**：FUN_6f0f1370
//!   蒙皮核逐式转录——逐顶点 u8 索引（GNDX）→调色板条目 `[palette]+
//!   idx*0x30`（12 浮点=4x3 列主序：三基列+平移列）→`out=行·(x,y,z)+平移`
//!   ；法线=同矩阵免平移。**顶点级零多骨加权（u8 直索引，无权重域无混合
//!   算术=定谳如实转录）**；多骨组组合语义=调色板构建侧（上方定谳）。
//! - 序列时间域（E-0276 事实②采样核结构＋**E-0302 时间生产方定谳**，第 55 轮
//!   消费）：每序列时间＝「区间起点＋帧内时间」绝对轴值；装载不选恒 SEQS[0]；
//!   循环序列帧内真模回绕、非循环钳尾停活、首帧 dt=0——推进与回绕见
//!   [`crate::render::anima_seqclock`]（菜单背景模型路径的消费面：骨架轨／
//!   相机轨以该时刻直接喂本模块采样器）。本模块 [`Skeleton::period_ms`]（首个
//!   循环序列区间长）＝对局实体路径的取模周期承载（`render/entity_render.rs`），
//!   不在 E-0302 契约面、维持不改。
//! - **采样核（E-0302 第 57 轮落码契约 1–5、8，2026-11-27 菜单第 58 轮刀②消费；第 59 轮修订契约 7／9／10 与
//!   第 62 轮增补 9——看板四臂／旗标位 0x40 修正／参考向量，2026-11-28 菜单 M2 刀③消费）**：菜单路径走
//!   [`Skeleton::evaluate_facing`]（带看板臂；不带看板的形＝[`Skeleton::evaluate_in_sequence`]；子模块 [`sampler`]／
//!   [`billboard`]：逐序列帧范围＝游标单调闭区间、域内无键＝不施加、末键后回绕首键插值、全局轨取累加钟
//!   time_g；节点旗标位组的看板四臂与旗标位 0x40 修正按逐帧参考向量 [`Facing`] 施加）。
//!   **本文件的 [`sample_track`] 与旧入口 [`Skeleton::evaluate`] 保持整轨前向定位＋首／尾键保持**——相机键轨
//!   （运行期采样路＝`e0302.md` 第 59 轮事实㉒；带渲染路逐相机体 `FUN_6f77cdd0` 体级未对拍＝第 62 轮未决 13，
//!   Stand 内现行承载与引擎逐时刻等价——`FUN_6f77d460` 是 TXAN 旋转轨采样体、非相机轨）、模型灯光轨与对局
//!   实体路径的工程承载，不在 E-0302 落码契约适用面。

mod billboard;
mod sampler;
mod texanim;
pub use billboard::{
    billboard_arm, lock_z_fix, reference_vector, root_axes, row34_to_xform, xform_to_row34, Facing,
    Row34, NO_CAMERA_C,
};
pub use sampler::{
    bone_palette_entry, build_bone_palette_band, eval_quat, eval_scalar, eval_vec3, frame_ranges,
    frame_ranges_u32, locate, locate_u32, node_step, sample_scalar, trs_local, SampleSite, SeqTime,
    TrackRange,
};
pub use texanim::{apply_texanim, texanim_matrix, texanim_ranges, TexAnimMat, TEXANIM_IDENTITY};

use crate::model::{GenObject, KeyFrameF32, KeyTrackF32, MdlxModel};

/// 4×4 变换（列主序；与 model3d::Mat4 同族）。
pub type Xform = [f32; 16];

pub const IDENTITY: Xform = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

/// 列主序 4×4 积 `a·b`（列向量约定：先施 `b` 再施 `a`；骨架求值传 `parent`、`local`）。
pub fn mul(a: &Xform, b: &Xform) -> Xform {
    let mut o = [0.0f32; 16];
    for c in 0..4 {
        for r in 0..4 {
            // 列主序 A·B：eval_node 传入 parent、local；反序会把子平移
            // 留在世界轴，纯平移测试因可交换而无法检出。
            o[c * 4 + r] = a[r] * b[c * 4]
                + a[4 + r] * b[c * 4 + 1]
                + a[8 + r] * b[c * 4 + 2]
                + a[12 + r] * b[c * 4 + 3];
        }
    }
    o
}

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
fn basis_row(row: &[f32; 4], t: f32) -> f32 {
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
fn quat_slerp(a: &[f32], b: &[f32], f: f32) -> [f32; 4] {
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
fn quat_squad(a: &KeyFrameF32, b: &KeyFrameF32, f: f32) -> [f32; 4] {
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
fn quat_eval(line_type: u32, a: &KeyFrameF32, b: &KeyFrameF32, f: f32) -> [f32; 4] {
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
fn quat_to_mat3(q: &[f32]) -> [f32; 9] {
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

/// 节点局部变换（位移/旋转/缩放键轨采样→复合）。
/// 轨时间域解析（GLBS 全局序列回绕——2026-11-21 消费刀：BG 语料 ~350
/// 节点轨仅 8 条非全局，其余全挂 GLBS〔933ms..999033ms 各自周期〕；裸 t
/// 采样过轨尾即钳末键=场景冻结。语义=解析侧「GLBS 下标」注记的消费面：
/// `t_track = t % GLBS[global_seq_id]`；非全局（0xffffffff）=原样 t〔按播放序列
/// 区间：对局侧调用方已 rem_euclid(period)；菜单侧=E-0302「区间起点＋帧内时间」
/// 经 `Model3dRenderer::render_animated_in_sequence`〕）。
fn track_time(gseqs: &[u32], track: &crate::model::KeyTrackF32, t: f32) -> f32 {
    if track.global_seq_id == 0xffff_ffff {
        t
    } else {
        let dur = gseqs
            .get(track.global_seq_id as usize)
            .copied()
            .unwrap_or(0)
            .max(1) as f32;
        t.rem_euclid(dur)
    }
}

fn node_local(node: &GenObject, t: f32, gseqs: &[u32]) -> Xform {
    let tr = node
        .translation
        .as_ref()
        .and_then(|k| (k.dim() == 3).then(|| sample_track(k, track_time(gseqs, k, t))))
        .unwrap_or_else(|| vec![0.0, 0.0, 0.0]);
    let sc = node
        .scale
        .as_ref()
        .and_then(|k| (k.dim() == 3).then(|| sample_track(k, track_time(gseqs, k, t))))
        .unwrap_or_else(|| vec![1.0, 1.0, 1.0]);
    let mut m = IDENTITY;
    let r3 = node
        .rotation
        .as_ref()
        .and_then(|k| {
            let trt = track_time(gseqs, k, t);
            (k.dim() == 4).then(|| {
                if k.frames.len() == 1 {
                    k.frames[0].values.clone()
                } else {
                    // 逐段 slerp（采样窗口与线性同门）。
                    let frames = &k.frames;
                    if trt <= frames[0].time as f32 {
                        frames[0].values.clone()
                    } else if trt >= frames[frames.len() - 1].time as f32 {
                        frames[frames.len() - 1].values.clone()
                    } else {
                        let mut out = frames[0].values.clone();
                        for w in frames.windows(2) {
                            let (a, b) = (&w[0], &w[1]);
                            if trt >= a.time as f32 && trt <= b.time as f32 {
                                let span = (b.time - a.time) as f32;
                                let f = if span > 0.0 {
                                    (trt - a.time as f32) / span
                                } else {
                                    0.0
                                };
                                // E-0235 ao 事实㉖：lineType 分派（1=slerp/
                                // 2=squad/0=A 拷贝/3·>3 空桩缺省）。
                                out = quat_eval(k.line_type, a, b, f).to_vec();
                                break;
                            }
                        }
                        out
                    }
                }
            })
        })
        .unwrap_or_else(|| vec![0.0, 0.0, 0.0, 1.0]);
    let rot = quat_to_mat3(&r3);
    // 列主序：旋转×缩放（逐列缩放）+平移。
    for c in 0..3 {
        for r in 0..3 {
            m[c * 4 + r] = rot[c * 3 + r] * sc[c];
        }
    }
    m[12] = tr[0];
    m[13] = tr[1];
    m[14] = tr[2];
    m
}

/// 骨架求值器（预建层级；时刻 T→全骨世界矩阵）。
#[derive(Clone)]
pub struct Skeleton {
    /// 全节点（跨节全局 id 带序，objectId 升序——E-0235 事实㉑）。
    nodes: Vec<GenObject>,
    /// 带序节点 id（审计面；带下标↔文件 objectId 一一对应——语料锚
    /// 「objectId 顺序零跳」下 `band_ids()[i] == i as u32`）。
    band_ids: Vec<u32>,
    /// 带下标→父带下标（根=usize::MAX；带外父 id=根承载——终结体对带外
    /// parent_id 无注册行为面，语料零样本，注记不猜）。
    parents: Vec<usize>,
    /// 节点名→带下标（父子解析；同名后见覆盖——与带序一致）。
    index: std::collections::HashMap<String, usize>,
    /// 逐带 PIVT 枢轴（band_ids[i]↔objectId 恒等带锚下 `model.pivots[id]`；
    /// 带外/缺席=[0,0,0] 承载——枢轴补偿零效应）。
    pivots: Vec<[f32; 3]>,
    /// GLBS 全局序列时长表（毫秒——轨 `global_seq_id` 解引用源；菜单路径经
    /// [`crate::render::anima_seqclock::SeqClock`] 的累加钟取 time_g，旧入口
    /// [`Skeleton::evaluate`] 按 `t mod dur`）。
    global_sequences: Vec<u32>,
    /// SEQS 逐条区间 `(start,end)`（E-0302 契约 1 帧范围构造的序列表）。
    sequences: Vec<(u32, u32)>,
    /// 逐节点 `{KGTR,KGRT,KGSC}` 的逐序列帧范围（装载期构造，FUN_6f78a090
    /// 同位；全局轨＝空表）。
    ranges: Vec<[Vec<TrackRange>; 3]>,
    /// 首个循环序列的区间长（毫秒；无循环序列=0）——对局实体路径的取模周期
    /// 承载（`render/entity_render.rs`），不在 E-0302 契约面；菜单背景模型经
    /// [`crate::render::anima_seqclock`] 取时刻，不读本字段。
    pub period_ms: u32,
}

impl Skeleton {
    /// 以模型建（节点域=跨节全局 id 带：十节 gen 核按 objectId 升序，
    /// E-0235 事实㉑ id 表序；`period_ms`=首个循环序列的区间长）。
    pub fn build(model: &MdlxModel) -> Self {
        // 十节 gen 核收集（顺序无关——收尾统一按 id 升序成带；与
        // `MdlxModel::node_registry` 同节集合，GEOA/TXAN/CAMS 无 id 注册
        // 面不入）。
        let mut band: Vec<GenObject> = Vec::new();
        for b in &model.bones {
            band.push(b.node.clone());
        }
        for l in &model.lights {
            band.push(l.node.clone());
        }
        for h in &model.helpers {
            band.push(h.clone());
        }
        for a in &model.attachments {
            band.push(a.node.clone());
        }
        for e in &model.particle_emitters1 {
            band.push(e.node.clone());
        }
        for e in &model.events {
            band.push(e.node.clone());
        }
        for e in &model.particle_emitters2 {
            band.push(e.node.clone());
        }
        for c in &model.collision_shapes {
            band.push(c.node.clone());
        }
        for r in &model.ribbon_emitters {
            band.push(r.node.clone());
        }
        for e in &model.sound_emitters {
            band.push(e.node.clone());
        }
        // id 升序成带（稳定序：同 id 语料零样本，后见覆盖注记）。
        band.sort_by_key(|n| n.object_id);
        let band_ids: Vec<u32> = band.iter().map(|n| n.object_id).collect();
        let id_to_band: std::collections::HashMap<u32, usize> = band_ids
            .iter()
            .enumerate()
            .map(|(i, id)| (*id, i))
            .collect();
        let index: std::collections::HashMap<String, usize> = band
            .iter()
            .enumerate()
            .map(|(i, n)| (n.name.clone(), i))
            .collect();
        let parents: Vec<usize> = band
            .iter()
            .map(|n| {
                if n.parent_id == 0xffff_ffff {
                    usize::MAX
                } else {
                    id_to_band.get(&n.parent_id).copied().unwrap_or(usize::MAX)
                }
            })
            .collect();
        let period_ms = model
            .sequences
            .iter()
            .find(|s| s.non_looping == 0)
            .map(|s| s.interval.1.saturating_sub(s.interval.0))
            .unwrap_or(0);
        // PIVT 枢轴带（PIVT 记录按 objectId 稠密序——MainMenu3d 417 枢轴
        // ↔ 417 对象锚；带 id→pivots[id]，带外/缺席=[0,0,0]）。
        let pivots: Vec<[f32; 3]> = band_ids
            .iter()
            .map(|&id| {
                model
                    .pivots
                    .get(id as usize)
                    .copied()
                    .unwrap_or([0.0, 0.0, 0.0])
            })
            .collect();
        let sequences: Vec<(u32, u32)> = model.sequences.iter().map(|s| s.interval).collect();
        // 逐节点轨的逐序列帧范围（E-0302 契约 1）：非全局轨装载期建；全局轨不建。
        let ranges: Vec<[Vec<TrackRange>; 3]> = band
            .iter()
            .map(|n| {
                let r = |k: &Option<KeyTrackF32>| {
                    k.as_ref()
                        .filter(|k| k.global_seq_id == 0xffff_ffff)
                        .map_or_else(Vec::new, |k| frame_ranges(&k.frames, &sequences))
                };
                [r(&n.translation), r(&n.rotation), r(&n.scale)]
            })
            .collect();
        Self {
            nodes: band,
            band_ids,
            pivots,
            global_sequences: model.global_sequences.clone(),
            sequences,
            ranges,
            parents,
            index,
            period_ms,
        }
    }

    /// 时刻 T（毫秒）→全骨世界变换——**旧整轨入口**（对局实体路径
    /// `render/entity_render.rs`／旧组合层 `frame3d.rs`：调用方已取模的序列内
    /// 时间）。采样语义＝整轨前向定位＋首／尾键保持、全局轨 `t mod dur`
    /// （工程承载，不在 E-0302 契约适用面）；**菜单路径走
    /// [`Skeleton::evaluate_in_sequence`]**。
    ///
    /// **带序≠拓扑序（真档定谳·带升级刀实测）**：跨节全局 id 带按
    /// objectId 升序，但真档含**后向父链**（子 id<父 id——如骨父定在
    /// 后节节点；旧 bones+helpers 双节拼接不暴露此形，十节全带必现）。
    /// 故求值=备忘录递归（父链深度优先，结果与遍历序无关）；环=语料
    /// 零样本（in_progress 抵达=按根局部承载+debug 断言在册）。
    pub fn evaluate(&self, t: f32) -> Vec<Xform> {
        let n = self.nodes.len();
        let mut world = vec![None; n];
        let mut visiting = vec![false; n];
        for i in 0..n {
            self.eval_node(i, t, &mut world, &mut visiting);
        }
        world.into_iter().map(|w| w.unwrap_or(IDENTITY)).collect()
    }

    /// 备忘录递归求值单节点（父链深度优先；环=根局部承载）。
    fn eval_node(
        &self,
        i: usize,
        t: f32,
        world: &mut [Option<Xform>],
        visiting: &mut [bool],
    ) -> Xform {
        if let Some(w) = world[i] {
            return w;
        }
        if visiting[i] {
            // 环=语料零样本面：按根局部承载（不 panic 不死循环），调试
            // 档断言在册。
            debug_assert!(false, "父链环（语料零样本）：节点带位 {i}");
            let local = node_local(&self.nodes[i], t, &self.global_sequences);
            world[i] = Some(local);
            return local;
        }
        visiting[i] = true;
        let local = node_local(&self.nodes[i], t, &self.global_sequences);
        let p = self.parents[i];
        let w = if p == usize::MAX {
            local
        } else {
            mul(&self.eval_node(p, t, world, visiting), &local)
        };
        visiting[i] = false;
        world[i] = Some(w);
        w
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// 逐带 PIVT 枢轴（消费面＝菜单路径骨调色板 [`build_bone_palette_band`]——引擎式
    /// `T(−P)·W` 的成员枢轴源；[`build_palette_band_pivoted`]＝回滚试验式的审计面）。
    pub fn pivots(&self) -> &[[f32; 3]] {
        &self.pivots
    }

    /// 带序节点 id（审计面；带下标↔objectId 对应关系见字段注）。
    pub fn band_ids(&self) -> &[u32] {
        &self.band_ids
    }

    /// 带下标→父带下标（`None`=根：parent_id 0xffffffff 或带外 id 承载）。
    pub fn parent_index(&self, i: usize) -> Option<usize> {
        match self.parents.get(i) {
            Some(&p) if p != usize::MAX => Some(p),
            _ => None,
        }
    }

    pub fn index_of(&self, name: &str) -> Option<usize> {
        self.index.get(name).copied()
    }
}

/// 顶点蒙皮·带下标形（历史承载；**现役蒙皮面=下方 0x30 调色板路径**，
/// 本体保留=交叉对拍面+零骨架兼容面）。`node`=**节点带下标**〔经 GNDX→
/// 组→组员解析，u16 域〕；单骨组=证据闭合；多骨组此路径无原版对应
/// （引擎组条目=成员等权平均，E-0276 事实④——调色板路径见
/// [`palette_entry_for_group`]；本形对多骨组仅为审计兼容承载）。
pub fn skin_vertex(v: [f32; 3], node: u16, world: &[Xform]) -> [f32; 3] {
    let m = world.get(node as usize).copied().unwrap_or(IDENTITY);
    [
        m[0] * v[0] + m[4] * v[1] + m[8] * v[2] + m[12],
        m[1] * v[0] + m[5] * v[1] + m[9] * v[2] + m[13],
        m[2] * v[0] + m[6] * v[1] + m[10] * v[2] + m[14],
    ]
}

// —————————————————
// E-0260 ②消费：0x30 蒙皮调色板路径（FUN_6f0f1370 蒙皮核逐式转录）
// —————————————————

/// 蒙皮调色板条目（0x30 字节=12 浮点；4x3 列主序内存序：3 浮点一列，
/// 列 0..2=基向量、列 3=平移——E-0260 ②「行 0={m0,m3,m6,m9}/行 1={m1,m4,
/// m7,m10}/行 2={m2,m5,m8,m11}，平移=每行第 4 列」的内存序对合：e[i]=mi，
/// 行 r 第 c 列=e[3c+r]）。
pub type PaletteEntry = [f32; 12];

/// 4×4 列主序世界变换 → 0x30 调色板条目（第 4 行舍弃——引擎条目=3x4
/// 仿射：三基列+平移列；平移=Xform 第 3 列 m[12..15]）。
pub fn xform_to_palette_entry(m: &Xform) -> PaletteEntry {
    [
        m[0], m[1], m[2], // 列 0
        m[4], m[5], m[6], // 列 1
        m[8], m[9], m[10], // 列 2
        m[12], m[13], m[14], // 列 3=平移
    ]
}

/// 顶点经调色板条目变换（FUN_6f0f1370 位置臂逐式转录——e235u raw 伪码
/// `pfVar15[1]=p1·x+p4·y+p7·z+p10`／`pfVar15[2]=p2·x+p5·y+p8·z+p11`／
/// `pfVar15[0]=p0·x+p3·y+p6·z+p9`；u8 索引选单条目，零加权无混合算术）。
pub fn palette_transform_vertex(e: &PaletteEntry, v: [f32; 3]) -> [f32; 3] {
    [
        e[0] * v[0] + e[3] * v[1] + e[6] * v[2] + e[9],
        e[1] * v[0] + e[4] * v[1] + e[7] * v[2] + e[10],
        e[2] * v[0] + e[5] * v[1] + e[8] * v[2] + e[11],
    ]
}

/// 法线经调色板条目变换（FUN_6f0f1370 法线臂逐式转录：同矩阵免平移——
/// 线性部分与位置臂逐项一致）。当前网格面（`{pos3,uv2}` 20B 步长）无
/// NRMS 带，本函数=证据面完备承载（E-0235 NRMS 载荷在档未消费）。
pub fn palette_transform_normal(e: &PaletteEntry, n: [f32; 3]) -> [f32; 3] {
    [
        e[0] * n[0] + e[3] * n[1] + e[6] * n[2],
        e[1] * n[0] + e[4] * n[1] + e[7] * n[2],
        e[2] * n[0] + e[5] * n[1] + e[8] * n[2],
    ]
}

// —————————————————
// GNDX→MTGC/MATS 组链解析（E-0235 ac 班 FUN_6f749c10 消费·组链刀）
// —————————————————

/// 逐顶点节点带下标+蒙皮调色板输入表（`ModelMesh::build` 顶点序对齐——
/// 非空几何集按声明序串接；零骨架/零组几何集不消费=bind pose 承载）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VertexNodeMap {
    /// 逐顶点节点带下标（GNDX 组链解析产物——单骨组=组员 id；多骨组=首
    /// 组员〔**审计兼容面**——E-0276 证伪首员承载后仅为旧带下标交叉对
    /// 拍域与空判据，非调色板构建源〕）。
    pub node_of_vertex: Vec<u16>,
    /// 多骨组顶点计数（等权平均组合的审计面——E-0276 事实④定谳消费）。
    pub multi_group_vertices: usize,
    /// 逐顶点 GNDX 原值（**0x30 调色板直索引承载**——E-0260 ② 蒙皮核的
    /// 索引域：引擎逐顶点 u8 读带→`[palette]+idx*0x30` 选条目）。
    pub group_of_vertex: Vec<u8>,
    /// 逐顶点消费几何集序（调色板带选通；下标进 [`Self::palette_members`]）
    pub geoset_of_vertex: Vec<usize>,
    /// 逐消费几何集调色板构建侧**组员全员表**：`palette_members[s][g]`=
    /// 几何集 s 组 g 的组员节点带下标序列（MATS 域序）——条目=该组经
    /// [`palette_entry_for_group`] 组合（单员=直拷、多员=逐分量等权平均，
    /// E-0276 事实④定谳）。
    pub palette_members: Vec<Vec<Vec<usize>>>,
}

/// 组链解析失败面（结构化拒绝——语料零命中，档损承载）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VertexNodeMapError {
    /// GNDX 越组数（组下标域外）。
    GroupIndexOutOfRange {
        geoset: usize,
        group: u8,
        group_count: usize,
    },
    /// 组员节点 id 越骨架带（带 id→下标解析 miss）。
    NodeOutOfBand {
        geoset: usize,
        node: u32,
        band_size: usize,
    },
    /// MTGC/MATS 表失配（sum ≠ MATS 数——引擎越界读信任域，产品侧结构化拒）。
    GroupTableMismatch {
        geoset: usize,
        sum: usize,
        mats: usize,
    },
}

// ─────────────────────────
// ak 班消费（E-0235 增补 ak：管理器/装载带/渲染分派形——2026-11-17）
// ─────────────────────────

/// 模型管理器静态槽（0x6fbedf5c；FUN_6f748610@0x6f7486e3 后 CALL
/// FUN_6f748c90 GetOrInsert——.bss 全零=CRT 初始化器表注册，E-0232 表2 同族）。
pub const MODEL_MANAGER_SLOT: u32 = 0x6fbe_df5c;
/// 管理器 ctor VA（FUN_6f94ca70——TSHashTable<CliffModelHash,
/// HASHKEY_STRI>::vftable，RTTI 直名三站互证）。
pub const MODEL_MANAGER_CTOR: u32 = 0x6f94_ca70;
/// 节点分配标签（`AUCliffModelHash`——Ordinal_401(…,param_3|8)+侵入双链插入）。
pub const MODEL_NODE_TAG: &str = "AUCliffModelHash";
/// 渲染分派体 VA（FUN_6f7c0c20：侵入链 for 循环，虚调=节点+0x10 对象
/// vtable **槽 0x10c**；this=[帧对象+4] 渲染宿主——62 callers 站表在 raw L）。
pub const FN_RENDER_DISPATCH: u32 = 0x6f7c_0c20;
/// 求值槽位（vtable+0x10c——**求值本体未达**〔ak 沿留：渲染链对象 ctor
/// 两跳负结果〕：插值语义/四元数布局/多骨组合语义维持沿留）。
pub const EVAL_VTABLE_SLOT: u32 = 0x10c;
/// 矩阵组带装载体 VA（FUN_6f749a00：geoset 环+序列环+矩阵组带三段——
/// 源 `[文档+0x70 计数]/[+0x74 基]` 0x18 步长记录→槽 `[模型对象+0x74]`）。
pub const FN_MATRIX_BAND_LOAD: u32 = 0x6f74_9a00;
/// 渲染档位映射体 VA（FUN_6f7499e0——16B：4→3/5→4/其余→0；事实⑭「游标
/// 对」措辞收窄为档位映射）。
pub const FN_RENDER_TIER_MAP: u32 = 0x6f74_99e0;

/// 渲染档位映射（FUN_6f7499e0 体级：4→3、5→4、其余→0）。
pub const fn render_tier_map(input: u32) -> u32 {
    match input {
        4 => 3,
        5 => 4,
        _ => 0,
    }
}

/// 运行期矩阵组带记录（事实㉓ 装载侧形状：0x18 步长 `{+0 值,+0xc 长,
/// +0x10 u16 指针}`→模型对象+0x74——**u16 域证据闭合**）。
///
/// `value`（+0）业务语义未证（矩阵槽候选——求值本体未达）；`members`
/// （+0x10 u16 指针）=组员节点 id 表（长度域 +0xc 由 Vec 承载）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeMatrixGroup {
    pub value: u32,
    pub members: Vec<u16>,
}

/// 解析域→运行期带形状（装载体消费面：`Geoset::matrix_groups` 域成员表
/// →`{value,members}` 记录族；`value`=组下标承载注记〔+0 值域未证〕；
/// 表失配=结构化 Err 同 [`VertexNodeMapError::GroupTableMismatch`] 口径）。
pub fn runtime_matrix_band(
    model: &crate::model::MdlxModel,
) -> Result<Vec<Vec<RuntimeMatrixGroup>>, crate::model::MdlxError> {
    let mut out = Vec::with_capacity(model.geosets.len());
    for gs in &model.geosets {
        let groups = gs
            .matrix_groups()
            .ok_or(crate::model::MdlxError::SectionLengthOverrun {
                tag: u32::from_le_bytes(*b"GEOS"),
                offset: 0,
                length: 0,
            })?;
        let band = groups
            .iter()
            .enumerate()
            .map(|(gi, members)| RuntimeMatrixGroup {
                value: gi as u32,
                members: members.iter().map(|&m| m as u16).collect(),
            })
            .collect();
        out.push(band);
    }
    Ok(out)
}

/// 调色板写入体 VA（FUN_6f12e600：节点组数 +0xf0==0→节点矩阵直拷 12 浮点；
/// ≠0→逐组 FUN_6f12e200 写 0x30 连续条目——E-0276 事实④）。
pub const FN_PALETTE_WRITE: u32 = 0x6f12_e600;
/// 多骨组组合体 VA（FUN_6f12e200(count, out)：成员条目=调色板槽表
/// `*in_EDX·0x30+基` 取址——分支见 [`palette_entry_for_group`]）。
pub const FN_MULTI_GROUP_COMBINE: u32 = 0x6f12_e200;
/// 3 员除数常量地址（@0x6f96183c=0x3EAAAAAA=0.3333333f32——本地零桥
/// 字节读钉谳：非 1/3 f32 的 0x3EAAAAAB）。
pub const MULTI3_CONST_ADDR: u32 = 0x6f96_183c;
/// 2 员除数常量地址（@0x6f950d88=0.5f）。
pub const MULTI2_CONST_ADDR: u32 = 0x6f95_0d88;

/// 3 员分支除数（FUN_6f12e200 体常量 0.3333333f32——字节钉
/// 0x3EAAAAAA，与 1/3 f32 差 1 ulp）。
pub const MULTI_GROUP_DIV3: f32 = 0.3333333_f32;
/// 2 员分支除数（体常量 0.5f）。
pub const MULTI_GROUP_DIV2: f32 = 0.5_f32;

/// 组→调色板条目（**E-0276 事实④ U-① 定谳消费：FUN_6f12e200 全分支
/// 逐式转录**）：
/// - 1 员：条目直拷（12 浮点）；
/// - 2 员：`(A+B)×0.5`（常量 @0x6f950d88）；
/// - 3 员：`(A+B+C)×0.3333333f32`（常量 @0x6f96183c=0x3EAAAAAA）；
/// - ≥4 员：首员拷贝+FUN_6f1aaba0 逐员累加+FUN_6f1aac20 除以 N（除数=
///   `(double)N+DAT_6f9517c0[−(N>>31)]`——N>0 恒 `(double)N`；除法取
///   f64 域后回 f32）。
///
/// **逐分量等权算术平均（含平移列），非矩阵积、非首员承载**（引擎体
/// 另有别名重叠守护——out 与源条目 12 浮点区重叠时改偏移读形，数学同
/// 式；本面分离目标条目无重叠面）。成员带下标越界=恒等承载（resolve
/// 拒绝面外防御）；空组=引擎 `else` 支直读首槽的档损面，产品侧由
/// [`resolve_vertex_nodes`] 结构化拒。
pub fn palette_entry_for_group(members: &[usize], world: &[Xform]) -> PaletteEntry {
    combine_group(members, &|n| {
        xform_to_palette_entry(world.get(n).unwrap_or(&IDENTITY))
    })
}

/// E-0276 事实④组合分支共体（1 员直拷／2 员 ×0.5／3 员 ×0.3333333／≥4 员
/// 累加÷N）——成员条目由调用方给（世界变换直乘条目，或骨调色板 `T(−P)·W`
/// 条目 [`bone_palette_entry`]：引擎同为「先逐节点写条目、再逐组平均」）。
fn combine_group(members: &[usize], entry_of: &dyn Fn(usize) -> PaletteEntry) -> PaletteEntry {
    match members.len() {
        0 => [0.0; 12],
        1 => entry_of(members[0]),
        2 => {
            let a = entry_of(members[0]);
            let b = entry_of(members[1]);
            let mut out = [0.0f32; 12];
            for i in 0..12 {
                out[i] = (a[i] + b[i]) * MULTI_GROUP_DIV2;
            }
            out
        }
        3 => {
            let a = entry_of(members[0]);
            let b = entry_of(members[1]);
            let c = entry_of(members[2]);
            let mut out = [0.0f32; 12];
            for i in 0..12 {
                out[i] = (a[i] + b[i] + c[i]) * MULTI_GROUP_DIV3;
            }
            out
        }
        n => {
            // ≥4 员：首员拷贝+逐员累加+除以 N（除数=(double)N——f64 除后回
            // f32 承载；FUN_6f1aaba0/6f1aac20 体内细节未逐=形态转录）。
            let mut out = entry_of(members[0]);
            for &m in &members[1..] {
                let e = entry_of(m);
                for i in 0..12 {
                    out[i] += e[i];
                }
            }
            for v in out.iter_mut() {
                *v = ((*v as f64) / (n as f64)) as f32;
            }
            out
        }
    }
}

/// 逐消费几何集调色板带构建（单一源：`FUN_6f12e600` 语义——逐组
/// [`palette_entry_for_group`]；entity_render::snapshot/model3d::
/// render_animated 两装配方同源）。
pub fn build_palette_band(members: &[Vec<usize>], world: &[Xform]) -> Vec<PaletteEntry> {
    members
        .iter()
        .map(|group| palette_entry_for_group(group, world))
        .collect()
}

/// **PIVT 枢轴补偿条目——2026-11-20 回滚的试验式，非引擎式**（原注：用户定谳「部分格子
/// 没有缩放」的修复面；`T(p)·W·T(−p)` 矩阵代数上仅改平移项 `t' = t + p − R·p`）。
/// **2026-11-27 定谳（E-0302 第 57 轮事实⑬、勘正候选）**：引擎式＝局部位移含枢轴差
/// `t + P本 − P父`（[`sampler::Skeleton::evaluate_in_sequence`]）＋骨调色板 `T(−P)·W`
/// （[`bone_palette_entry`]，平移 `t − R·p`，比本式少一项 `+p`；对无枢轴的 W 单层式
/// 链式不等价）。本函数族只余审计套件（`model_hole_audit`／`model_coverage_audit`）作
/// 对照量，**不在任何渲染路径上**。
fn pivot_compensate(mut e: PaletteEntry, p: [f32; 3]) -> PaletteEntry {
    // R·p（基向量列 0..2 内存序：e[0..3]/e[3..6]/e[6..9]）。
    let rp = [
        e[0] * p[0] + e[3] * p[1] + e[6] * p[2],
        e[1] * p[0] + e[4] * p[1] + e[7] * p[2],
        e[2] * p[0] + e[5] * p[1] + e[8] * p[2],
    ];
    e[9] += p[0] - rp[0];
    e[10] += p[1] - rp[1];
    e[11] += p[2] - rp[2];
    e
}

/// 回滚试验式的组条目（成员先各自套 [`pivot_compensate`] 再进等权平均）——**非引擎式**，
/// 仅审计套件作对照量；引擎式＝[`build_bone_palette_band`]。
pub fn palette_entry_for_group_pivoted(
    members: &[usize],
    world: &[Xform],
    pivots: &[[f32; 3]],
) -> PaletteEntry {
    let entry_of = |n: usize| {
        let base = xform_to_palette_entry(world.get(n).unwrap_or(&IDENTITY));
        let p = pivots.get(n).copied().unwrap_or([0.0, 0.0, 0.0]);
        pivot_compensate(base, p)
    };
    match members.len() {
        0 => [0.0; 12],
        1 => entry_of(members[0]),
        2 => {
            let a = entry_of(members[0]);
            let b = entry_of(members[1]);
            let mut out = [0.0f32; 12];
            for i in 0..12 {
                out[i] = (a[i] + b[i]) * MULTI_GROUP_DIV2;
            }
            out
        }
        3 => {
            let a = entry_of(members[0]);
            let b = entry_of(members[1]);
            let c = entry_of(members[2]);
            let mut out = [0.0f32; 12];
            for i in 0..12 {
                out[i] = (a[i] + b[i] + c[i]) * MULTI_GROUP_DIV3;
            }
            out
        }
        n => {
            let mut out = entry_of(members[0]);
            for &m in &members[1..] {
                let e = entry_of(m);
                for i in 0..12 {
                    out[i] += e[i];
                }
            }
            for v in out.iter_mut() {
                *v = ((*v as f64) / (n as f64)) as f32;
            }
            out
        }
    }
}

/// 回滚试验式的调色板带——**非引擎式、不在渲染路径上**（仅审计套件对照量；
/// 2026-11-21 已撤出 model3d／entity_render，引擎式落码见 [`build_bone_palette_band`]；
/// pivots=逐带枢轴〔`Skeleton::pivots`〕）。
pub fn build_palette_band_pivoted(
    members: &[Vec<usize>],
    world: &[Xform],
    pivots: &[[f32; 3]],
) -> Vec<PaletteEntry> {
    members
        .iter()
        .map(|group| palette_entry_for_group_pivoted(group, world, pivots))
        .collect()
}

/// GNDX→组→组员节点带下标解析+调色板构建侧表（单一源：entity_render/
/// game_frame/menu_preview 三装配方同源；`matrix_indices.get(k)
/// .copied().unwrap_or(0)` 直寻旧承载全数退役——非恒等映射常态下直寻=
/// 错骨）。单走查同时产出带下标审计视图与 0x30 调色板输入视图
/// （组员全员表——E-0276 事实④组合消费面）。
pub fn resolve_vertex_nodes(
    model: &MdlxModel,
    skeleton: &Skeleton,
) -> Result<VertexNodeMap, VertexNodeMapError> {
    let band_size = skeleton.node_count();
    if band_size == 0 {
        return Ok(VertexNodeMap::default());
    }
    // 带 id→带下标（零跳带=恒等；带外 id 带（语料零样本）经查表不误映射）。
    let mut id_to_index: std::collections::HashMap<u32, usize> =
        std::collections::HashMap::with_capacity(band_size);
    for (i, &id) in skeleton.band_ids().iter().enumerate() {
        id_to_index.entry(id).or_insert(i);
    }
    let mut map = VertexNodeMap::default();
    for (gi, gs) in model.geosets.iter().enumerate() {
        if gs.positions.is_empty() || gs.indices.is_empty() {
            continue;
        }
        let groups = gs
            .matrix_groups()
            .ok_or(VertexNodeMapError::GroupTableMismatch {
                geoset: gi,
                sum: gs.matrix_group_counts.iter().map(|&c| c as usize).sum(),
                mats: gs.matrix_nodes.len(),
            })?;
        // 调色板构建侧（逐组一次）：组 g 组员全员→带下标（空组=组门失败面
        // ；任一组员查带 miss=节点门失败面——全员校验，非首员）。
        let mut palette_band: Vec<Vec<usize>> = Vec::with_capacity(groups.len());
        for members in &groups {
            let mut band_group: Vec<usize> = Vec::with_capacity(members.len());
            for &node in members.iter() {
                let band =
                    id_to_index
                        .get(&node)
                        .copied()
                        .ok_or(VertexNodeMapError::NodeOutOfBand {
                            geoset: gi,
                            node,
                            band_size,
                        })?;
                band_group.push(band);
            }
            if band_group.is_empty() {
                return Err(VertexNodeMapError::GroupIndexOutOfRange {
                    geoset: gi,
                    group: palette_band.len() as u8,
                    group_count: groups.len(),
                });
            }
            palette_band.push(band_group);
        }
        for k in 0..gs.positions.len() {
            let g = gs.matrix_indices.get(k).copied().unwrap_or(0);
            let group =
                palette_band
                    .get(g as usize)
                    .ok_or(VertexNodeMapError::GroupIndexOutOfRange {
                        geoset: gi,
                        group: g,
                        group_count: groups.len(),
                    })?;
            if group.len() > 1 {
                map.multi_group_vertices += 1;
            }
            map.group_of_vertex.push(g);
            map.geoset_of_vertex.push(map.palette_members.len());
            // 审计兼容视图：单骨组=组员；多骨组=首组员（非构建源，见字段注）。
            map.node_of_vertex.push(group[0] as u16);
        }
        map.palette_members.push(palette_band);
    }
    Ok(map)
}

// —————————————————
// 测试（真档姿态锚）
// —————————————————

#[cfg(test)]
mod tests {
    use super::*;

    /// E-0260 ② 转录锚：调色板条目布局+顶点/法线双路径字面值（e235u raw
    /// 伪码逐式——`pfVar15[1]=p1·x+p4·y+p7·z+p10`／`pfVar15[2]=p2·x+p5·y+
    /// p8·z+p11`／`pfVar15[0]=p0·x+p3·y+p6·z+p9`；法线臂同矩阵免平移）。
    #[test]
    fn palette_entry_transcription_anchors() {
        // 恒等条目布局：列 0..2=基向量、列 3=平移。
        assert_eq!(
            xform_to_palette_entry(&IDENTITY),
            [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0]
        );
        // 平移=Xform 第 3 列。
        let mut m = IDENTITY;
        m[12] = 7.0;
        m[13] = -2.0;
        m[14] = 3.5;
        assert_eq!(
            xform_to_palette_entry(&m)[9..12],
            [7.0, -2.0, 3.5],
            "平移列=条目第 4 列"
        );
        // 位置臂字面值：条目 [1,2,3, 4,5,6, 7,8,9, 10,11,12]、顶点 (2,3,5)
        // → out=(1·2+4·3+7·5+10, 2·2+5·3+8·5+11, 3·2+6·3+9·5+12)=(59,70,81)。
        let e: PaletteEntry = [
            1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0,
        ];
        assert_eq!(
            palette_transform_vertex(&e, [2.0, 3.0, 5.0]),
            [59.0, 70.0, 81.0]
        );
        // 法线臂=线性部分免平移：(2+12+35, 4+15+40, 6+18+45)=(49,59,69)。
        assert_eq!(
            palette_transform_normal(&e, [2.0, 3.0, 5.0]),
            [49.0, 59.0, 69.0]
        );
        // 与带下标形对合：同矩阵两路径同值（公式等价——调色板条目=Xform
        // 列子集）。
        let v = [1.5, -2.5, 4.0];
        let pv = palette_transform_vertex(&xform_to_palette_entry(&m), v);
        assert_eq!(
            pv,
            skin_vertex(v, 0, &[m]),
            "调色板路径≡带下标路径（同矩阵）"
        );
    }

    /// ak 班消费面：档位映射+运行期带形状（合成）。
    #[test]
    fn ak_tier_map_and_band_shape() {
        assert_eq!(render_tier_map(4), 3);
        assert_eq!(render_tier_map(5), 4);
        assert_eq!(render_tier_map(0), 0);
        assert_eq!(render_tier_map(9), 0, "其余→0");
        assert_eq!(MODEL_MANAGER_SLOT, 0x6fbe_df5c);
        assert_eq!(MODEL_MANAGER_CTOR, 0x6f94_ca70);
        assert_eq!(MODEL_NODE_TAG, "AUCliffModelHash");
        assert_eq!(FN_RENDER_DISPATCH, 0x6f7c_0c20);
        assert_eq!(EVAL_VTABLE_SLOT, 0x10c);
        assert_eq!(FN_MATRIX_BAND_LOAD, 0x6f74_9a00);
        assert_eq!(FN_RENDER_TIER_MAP, 0x6f74_99e0);
        // 带形状（合成模型：两组——单员+双员）。
        let mut gs = crate::model::Geoset::default();
        gs.positions = vec![[0.0; 3]; 3];
        gs.indices = vec![0, 1, 2];
        gs.matrix_indices = vec![0, 1, 1];
        gs.matrix_group_counts = vec![1, 2];
        gs.matrix_nodes = vec![255, 0, 256];
        let mut m = crate::model::MdlxModel::default();
        m.geosets.push(gs);
        let band = runtime_matrix_band(&m).expect("带构建");
        assert_eq!(band.len(), 1);
        assert_eq!(band[0].len(), 2);
        assert_eq!(band[0][0].members, &[255]);
        assert_eq!(band[0][1].members, &[0, 256], "u16 域（256>u8）");
        assert_eq!(band[0][1].value, 1, "组下标承载注记");
    }

    #[test]
    fn quat_slerp_identity() {
        let a = [0.0, 0.0, 0.0, 1.0];
        let q = quat_slerp(&a, &a, 0.5);
        assert!((q[3] - 1.0).abs() < 1e-6);
    }

    /// 四元数分量序（E-0302 事实⑨＋第 57 轮勘正 5）：文件＝引擎＝(x,y,z,w)。引擎真实执行读数
    /// （`evidence/summaries/e0302-pivot-trs-emu.txt` F 第 3 行、`e0302-sampler-emu.txt` E 节）。
    #[test]
    fn quat_to_mat3_xyzw_identity_and_engine_vectors() {
        // 恒等键 (0,0,0,1)＝单位旋转（旧 wxyz 读法把它读成 diag(1,−1,−1)）。
        let m = quat_to_mat3(&[0.0, 0.0, 0.0, 1.0]);
        assert_eq!(m, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
        // (1,0,0,0)＝绕 x 180°（实部 0）。
        let mx = quat_to_mat3(&[1.0, 0.0, 0.0, 0.0]);
        assert_eq!(mx, [1.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, -1.0]);
        // 绕 z 90° (0,0,0.7071068,0.7071068)：引擎 12 元基向量块（行主序行向量，与列主序
        // 列向量同数列）＝[0xb4000000,0x3f800001,0, 0xbf800001,0xb4000000,0, 0,0,0x3f800000]。
        let e = [
            0xb400_0000u32,
            0x3f80_0001,
            0x0000_0000,
            0xbf80_0001,
            0xb400_0000,
            0x0000_0000,
            0x0000_0000,
            0x0000_0000,
            0x3f80_0000,
        ]
        .map(f32::from_bits);
        let mz = quat_to_mat3(&[0.0, 0.0, 0.707_106_8, 0.707_106_8]);
        for i in 0..9 {
            assert!((mz[i] - e[i]).abs() < 1e-5, "绕 z 90° [{i}]={}", mz[i]);
        }
    }

    /// 引擎施加原语 FUN_6f1aac70 读数（sampler-emu E 节）：this=RotZ90＋平移行 (10,20,30)，
    /// q=(0.3826834,0,0,0.9238795) ⇒ out=[0,-1,0, 0.707107,0,0.707107, -0.707107,0,0.707107,
    /// 10,20,30]（`this←S·this`；引擎行主序行向量 12 元＝产品列主序列向量 Xform 同数列）。
    #[test]
    fn quat_order_engine_apply_nonunit_this() {
        let this: [f32; 12] = [
            0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 10.0, 20.0, 30.0,
        ];
        let mut a = IDENTITY;
        for c in 0..3 {
            for r in 0..3 {
                a[c * 4 + r] = this[c * 3 + r];
            }
        }
        a[12..15].copy_from_slice(&this[9..12]);
        let mut node = synth_node(0, 0xffff_ffff, None);
        node.rotation = Some(crate::model::KeyTrackF32 {
            line_type: 1,
            global_seq_id: 0xffff_ffff,
            frames: vec![crate::model::KeyFrameF32 {
                time: 0,
                values: vec![0.382_683_4, 0.0, 0.0, 0.923_879_5],
                tangents: vec![],
            }],
        });
        let out = mul(&a, &node_local(&node, 0.0, &[]));
        let want = [
            0.0, -1.0, 0.0, 0.707_107, 0.0, 0.707_107, -0.707_107, 0.0, 0.707_107, 10.0, 20.0, 30.0,
        ];
        for c in 0..3 {
            for r in 0..3 {
                assert!((out[c * 4 + r] - want[c * 3 + r]).abs() < 1e-5);
            }
        }
        for c in 0..3 {
            assert_eq!(out[12 + c], want[9 + c]);
        }
    }

    #[test]
    fn quat_to_mat3_identity() {
        let m = quat_to_mat3(&[0.0, 0.0, 0.0, 1.0]);
        assert!((m[0] - 1.0).abs() < 1e-6 && m[1].abs() < 1e-6);
    }

    /// **E-0235 ao 事实㉖消费（w30 刀）**：slerp 真身 FUN_6f883ca0——
    /// 阈值 0.9 两支（球面/nlerp）、负 dot 翻转、端点恒等。
    #[test]
    fn quat_slerp_e0235ao_two_branches() {
        // dot≈0.707<0.9 球面支：90° 弧中点=22.5°（球面精确，非 nlerp）。四元数
        // (x,y,z,w)：恒等 (0,0,0,1)、绕 z 90° (0,0,0.707,0.707)。
        let a = [0.0f32, 0.0, 0.0, 1.0];
        let b = [
            0.0,
            0.0,
            45.0f32.to_radians().sin(),
            45.0f32.to_radians().cos(),
        ];
        let m = quat_slerp(&a, &b, 0.5);
        let exp = [
            0.0,
            0.0,
            22.5f32.to_radians().sin(),
            22.5f32.to_radians().cos(),
        ];
        for i in 0..4 {
            assert!(
                (m[i] - exp[i]).abs() < 1e-6,
                "球面支中点 22.5°（m[{i}]={}",
                m[i]
            );
        }
        // dot≥0.9 nlerp 支：dot=0.95——线性组合归一（角度线性中点=半角
        // 的 nlerp 近似；断言=单位范数+落在 a,b 之间单调）。
        let c = [0.0, 0.0, (1.0f32 - 0.95 * 0.95).sqrt(), 0.95f32];
        let n = quat_slerp(&a, &c, 0.5);
        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2] + n[3] * n[3]).sqrt();
        assert!((l - 1.0).abs() < 1e-6, "nlerp 归一（|q|={l}）");
        assert!(n[3] < a[3] && n[3] > c[3], "nlerp 介间");
        // 负 dot 翻转：d=（−cos30°,+sin30°）与 a 反半球——dot=−cos30°<0 →
        // 翻转 b′=（cos30°，−sin30°），a↔b′ 30° 弧中点=（cos15°，−sin15°）。
        let d = [
            0.0,
            0.0,
            30.0f32.to_radians().sin(),
            -30.0f32.to_radians().cos(),
        ];
        let neg = quat_slerp(&a, &d, 0.5);
        let exp_neg = [
            0.0,
            0.0,
            -15.0f32.to_radians().sin(),
            15.0f32.to_radians().cos(),
        ];
        for i in 0..4 {
            assert!(
                (neg[i] - exp_neg[i]).abs() < 1e-6,
                "负 dot 翻转球面（neg[{i}]={}）",
                neg[i]
            );
        }
        // 端点恒等。
        let e0 = quat_slerp(&a, &b, 0.0);
        let e1 = quat_slerp(&a, &b, 1.0);
        for i in 0..4 {
            assert!((e0[i] - a[i]).abs() < 1e-6);
            assert!((e1[i] - b[i]).abs() < 1e-6);
        }
    }

    /// **E-0235 ao 事实㉖消费**：quat lineType 分派（d180/ae30 双路）——
    /// 0=A 拷贝/1=slerp/2=squad/3=空桩缺省。
    #[test]
    fn quat_line_type_dispatch_e0235ao() {
        // tangents 布局=[inTan(4), outTan(4)]（E-0235 读体）——a 出切线=槽
        // [4..8]、b 入切线=槽 [0..4]。值序 (x,y,z,w)：a=恒等、b=绕 z 90°。
        let mk = |tan_a: [f32; 8], tan_b: [f32; 8]| {
            (
                crate::model::KeyFrameF32 {
                    time: 0,
                    values: vec![0.0, 0.0, 0.0, 1.0],
                    tangents: tan_a.to_vec(),
                },
                crate::model::KeyFrameF32 {
                    time: 1000,
                    values: vec![0.0, 0.0, 1.0, 0.0],
                    tangents: tan_b.to_vec(),
                },
            )
        };
        let f = 0.5f32;
        let plain = mk([0.0; 8], [0.0; 8]);
        // 0=帧 A 拷贝（d180 default 支）。
        assert_eq!(quat_eval(0, &plain.0, &plain.1, f), [0.0, 0.0, 0.0, 1.0]);
        // 1=slerp：dot=0<0.9 球面——90° 弧中点 45°（z=w=√2/2）。
        let m = quat_eval(1, &plain.0, &plain.1, f);
        let s2 = 2.0f32.sqrt() / 2.0;
        for i in 2..4 {
            assert!((m[i] - s2).abs() < 1e-6, "lt1 球面中点（m[{i}]={}）", m[i]);
        }
        // 2=squad：退化切线（a.outTan=a.values、b.inTan=b.values）⇒
        // r1=slerp(a,b)、r2=slerp(a,b) → 终值=slerp(a,b)（slerp 自洽退化）。
        let degen = mk(
            [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0],
            [0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        );
        let sq = quat_eval(2, &degen.0, &degen.1, f);
        let sl = quat_eval(1, &degen.0, &degen.1, f);
        for i in 0..4 {
            assert!(
                (sq[i] - sl[i]).abs() < 1e-6,
                "退化切线 squad==slerp（sq[{i}]={}）",
                sq[i]
            );
        }
        // squad 端点连续性：t=0→A.values、t=1→B.values。
        let sq0 = quat_eval(2, &degen.0, &degen.1, 0.0);
        let sq1 = quat_eval(2, &degen.0, &degen.1, 1.0);
        for i in 0..4 {
            assert!((sq0[i] - degen.0.values[i]).abs() < 1e-6, "t=0→A.values");
            assert!((sq1[i] - degen.1.values[i]).abs() < 1e-6, "t=1→B.values");
        }
        // 非退化切线：squad≠slerp（中参 2t(1−t)=0.5 混入切线对）。
        let rich = mk(
            [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0],
            [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        );
        let sqn = quat_eval(2, &rich.0, &rich.1, f);
        let sln = quat_eval(1, &rich.0, &rich.1, f);
        assert!(
            (sqn[2] - sln[2]).abs() > 1e-3 || (sqn[3] - sln[3]).abs() > 1e-3,
            "非退化切线 squad≠slerp"
        );
        // 3=空桩（FUN_6f789a90 无操作）+>3 不写（d180 前置 return）=缺省恒等 (0,0,0,1)。
        assert_eq!(quat_eval(3, &plain.0, &plain.1, f), [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(quat_eval(9, &plain.0, &plain.1, f), [0.0, 0.0, 0.0, 1.0]);
    }

    /// 边界采样（E-0276 事实①分派语义勘正后口径）：**lineType 0/默认=帧A
    /// 值保持**（旧「0=线性」承载就地勘正——分派体 default 支=帧A直取）；
    /// 1=线性；界外=帧值直取。
    #[test]
    fn track_sample_bounds() {
        let k = crate::model::KeyTrackF32 {
            line_type: 0,
            global_seq_id: 0xffff_ffff,
            frames: vec![
                crate::model::KeyFrameF32 {
                    time: 0,
                    values: vec![0.0, 0.0, 0.0],
                    tangents: vec![],
                },
                crate::model::KeyFrameF32 {
                    time: 1000,
                    values: vec![10.0, 20.0, 30.0],
                    tangents: vec![],
                },
            ],
        };
        // lt0/默认=帧A值保持（中点不再线性）。
        let mid = sample_track(&k, 500.0);
        assert_eq!(mid, vec![0.0, 0.0, 0.0], "default 支=帧A值保持");
        let before = sample_track(&k, -10.0);
        assert_eq!(before, vec![0.0, 0.0, 0.0]);
        let after = sample_track(&k, 5000.0);
        assert_eq!(after, vec![10.0, 20.0, 30.0]);
        // lt1=线性（中点 (5,10,15)）。
        let lin = crate::model::KeyTrackF32 {
            line_type: 1,
            ..k.clone()
        };
        assert_eq!(sample_track(&lin, 500.0), vec![5.0, 10.0, 15.0]);
    }

    #[test]
    fn skin_identity_vertex() {
        let w = [IDENTITY];
        let v = skin_vertex([1.0, 2.0, 3.0], 0, &w);
        assert_eq!(v, [1.0, 2.0, 3.0]);
    }

    #[test]
    fn parent_rotation_scale_transforms_child_translation() {
        // 父：Rz(90°)·S(2,3,1)，再平移 (10,20,30)。
        // 子：局部平移 (1,2,3)。独立手算：(10-3*2,20+2*1,30+3)。
        let parent = [
            0.0, 2.0, 0.0, 0.0, -3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 10.0, 20.0, 30.0, 1.0,
        ];
        let mut local = IDENTITY;
        local[12..15].copy_from_slice(&[1.0, 2.0, 3.0]);
        let world = mul(&parent, &local);
        assert_eq!(skin_vertex([0.0; 3], 0, &[world]), [4.0, 22.0, 33.0]);
        assert_eq!(skin_vertex([1.0, 0.0, 0.0], 0, &[world]), [4.0, 24.0, 33.0]);
    }

    #[test]
    fn skeleton_parent_scale_applies_to_child_local_offset() {
        let mut parent = synth_node(0, 0xffff_ffff, None);
        parent.scale = Some(crate::model::KeyTrackF32 {
            line_type: 0,
            global_seq_id: 0xffff_ffff,
            frames: vec![crate::model::KeyFrameF32 {
                time: 0,
                values: vec![2.0, 3.0, 4.0],
                tangents: vec![],
            }],
        });
        let mut m = MdlxModel::default();
        m.helpers = vec![parent, synth_node(1, 0, Some(5.0))];
        let world = Skeleton::build(&m).evaluate(0.0);
        assert_eq!(skin_vertex([1.0, 1.0, 1.0], 1, &world), [12.0, 3.0, 4.0]);
    }

    /// 合成 gen 核（最小区分：id/parent/平移轨）。
    fn synth_node(id: u32, parent: u32, tx: Option<f32>) -> GenObject {
        GenObject {
            name: format!("n{id}"),
            object_id: id,
            parent_id: parent,
            flags: 0,
            translation: tx.map(|x| crate::model::KeyTrackF32 {
                line_type: 0,
                global_seq_id: 0xffff_ffff,
                frames: vec![crate::model::KeyFrameF32 {
                    time: 0,
                    values: vec![x, 0.0, 0.0],
                    tangents: vec![],
                }],
            }),
            rotation: None,
            scale: None,
        }
    }

    /// 带升级承载面（E-0235 事实㉑）：BONE/LITE/HELP 交错 id 带按
    /// objectId 升序成带；父链经 id 解析（LITE 段不再被误映射到 helpers
    /// 前段——旧 bones+helpers 拼接承载的修复面）；带外父 id=根承载。
    #[test]
    fn skeleton_band_interleved_and_parent_resolution() {
        let mut m = MdlxModel::default();
        // 带：bone0(id0) … bone2(id2)｜light(id3,4)｜helper(id5,6)。
        m.bones = (0..3)
            .map(|i| crate::model::BoneNode {
                node: synth_node(i, if i == 0 { 0xffff_ffff } else { i - 1 }, Some(1.0)),
                tail: [0, 0],
            })
            .collect();
        m.lights = vec![
            crate::model::LightNode {
                node: synth_node(3, 0, Some(2.0)),
                light_type: 0,
                floats: [0.0; 6],
                ambient: None,
                intensity: None,
                intensity_b: None,
                color: None,
                color_b: None,
                atten_start: None,
                atten_end: None,
                visibility: None,
            },
            crate::model::LightNode {
                node: synth_node(4, 3, None),
                light_type: 0,
                floats: [0.0; 6],
                ambient: None,
                intensity: None,
                intensity_b: None,
                color: None,
                color_b: None,
                atten_start: None,
                atten_end: None,
                visibility: None,
            },
        ];
        m.helpers = vec![synth_node(5, 4, None), synth_node(6, 3, None)];
        let sk = Skeleton::build(&m);
        assert_eq!(sk.node_count(), 7, "带=十节全域（含 LITE）");
        assert_eq!(sk.band_ids(), &[0, 1, 2, 3, 4, 5, 6]);
        // 父链经 id 解析：light4→light3→bone0；helper5→light4。
        assert_eq!(sk.parent_index(4), Some(3));
        assert_eq!(sk.parent_index(3), Some(0));
        assert_eq!(sk.parent_index(5), Some(4));
        assert_eq!(sk.parent_index(0), None, "根");
        // 位移复合：bone0(+1)←light3(+2)←light4(0)→helper5 挂 light4 不
        // 乘自身位移带（helper 无轨=恒等局部）。
        let w = sk.evaluate(0.0);
        assert!((w[3][12] - 3.0).abs() < 1e-6, "light3=bone0+自身");
        assert!((w[4][12] - 3.0).abs() < 1e-6, "light4 继承 light3");
        // 名字面=带下标（真 id 位）。
        assert_eq!(sk.index_of("n5"), Some(5));
    }

    /// 带外父 id=根承载（终结体无注册行为面——语料零样本注记）。
    #[test]
    fn skeleton_out_of_band_parent_is_root() {
        let mut m = MdlxModel::default();
        m.bones = vec![crate::model::BoneNode {
            node: synth_node(0, 0xffff_ffff, None),
            tail: [0, 0],
        }];
        m.helpers = vec![synth_node(1, 99, None)];
        let sk = Skeleton::build(&m);
        assert_eq!(sk.parent_index(1), None, "带外父 id=根承载");
    }

    /// 组链解析（FUN_6f749c10 语义消费）：GNDX=组下标→组员节点带下标；
    /// 非恒等映射（组0 员=255——直寻承载的错骨面修复）+多骨组全员表
    /// +审计计数+失败三面（节点门=全员校验——E-0276 组合消费面）。
    #[test]
    fn vertex_node_map_group_chain() {
        let mut m = MdlxModel::default();
        // 带：id 0..255（骨 0..254+helper 255——非恒等组的成员域）。
        for i in 0..255u32 {
            m.bones.push(crate::model::BoneNode {
                node: synth_node(i, if i == 0 { 0xffff_ffff } else { i - 1 }, None),
                tail: [0, 0],
            });
        }
        m.helpers.push(synth_node(255, 0, None));
        let mut gs = crate::model::Geoset::default();
        gs.positions = vec![[0.0; 3]; 4];
        gs.indices = vec![0, 1, 2];
        // 组表：组0=[255] 单员、组1=[0,255] 双员（首员 0≠组下标 1——
        // 非恒等映射+多骨组全员表双证）。
        gs.matrix_indices = vec![0, 1, 0, 0];
        gs.matrix_group_counts = vec![1, 2];
        gs.matrix_nodes = vec![255, 0, 255];
        m.geosets.push(gs.clone());
        let sk = Skeleton::build(&m);
        assert_eq!(sk.node_count(), 256);
        let map = resolve_vertex_nodes(&m, &sk).expect("组链解析");
        // 审计兼容视图：单骨组=组员、多骨组=首组员（非构建源——E-0276 注记）。
        assert_eq!(map.node_of_vertex, &[255, 0, 255, 255]);
        assert_eq!(map.multi_group_vertices, 1, "仅 GNDX=1 顶点入多骨组");
        // 0x30 调色板输入视图（E-0276 事实④组合消费面）：GNDX 原值+几何
        // 集序+构建侧**全员表**（组0=[255]；组1=[0,255] 序保持 MATS 域序）。
        assert_eq!(map.group_of_vertex, &[0, 1, 0, 0], "GNDX 原值直索引");
        assert_eq!(map.geoset_of_vertex, &[0, 0, 0, 0], "单几何集带选通");
        assert_eq!(
            map.palette_members,
            vec![vec![vec![255], vec![0, 255]]],
            "全员表（E-0276 定谳组合输入）"
        );
        // 失败三面。
        let mut bad = m.clone();
        bad.geosets[0].matrix_indices = vec![0, 2, 0, 0];
        assert_eq!(
            resolve_vertex_nodes(&bad, &sk),
            Err(VertexNodeMapError::GroupIndexOutOfRange {
                geoset: 0,
                group: 2,
                group_count: 2,
            })
        );
        // 节点门=全员校验：非首员越带同拒（E-0276 组合消费——旧承载仅查
        // 首员的空洞）。
        let mut bad = m.clone();
        bad.geosets[0].matrix_nodes = vec![255, 0, 300]; // 300 越带 256（组1 末员）。
        assert_eq!(
            resolve_vertex_nodes(&bad, &sk),
            Err(VertexNodeMapError::NodeOutOfBand {
                geoset: 0,
                node: 300,
                band_size: 256,
            })
        );
        let mut bad = m.clone();
        bad.geosets[0].matrix_nodes = vec![255, 255]; // sum(3)≠MATS(2)。
        assert_eq!(
            resolve_vertex_nodes(&bad, &sk),
            Err(VertexNodeMapError::GroupTableMismatch {
                geoset: 0,
                sum: 3,
                mats: 2,
            })
        );
        // 零骨架=空表（bind pose 承载）。
        let mut none = MdlxModel::default();
        none.geosets.push(gs.clone());
        let sk0 = Skeleton::build(&none);
        assert_eq!(
            resolve_vertex_nodes(&none, &sk0).unwrap(),
            VertexNodeMap::default()
        );
    }

    /// E-0276 事实① 基表字节锚：四行系数=0x6fb6a8b0/0x6fb6a8f0 直读值；
    /// Horner 展开=闭式多项式（独立计算对拍——非同式复制）。
    #[test]
    fn basis_tables_bytes_and_horner() {
        assert_eq!(BASIS_TABLE_HERMITE, 0x6fb6_a8b0);
        assert_eq!(BASIS_TABLE_BEZIER, 0x6fb6_a8f0);
        assert_eq!(FN_INTERP_DISPATCH, 0x6f77_a720);
        assert_eq!(FN_SPAN_WRAP, 0x6f78_a1b0);
        assert_eq!(FN_BASIS_HORNER, 0x6f78_97f0);
        assert_eq!(FN_LINEAR_EVAL, 0x6f78_9510);
        // Hermite 行值（raw e0276r read_bytes 128B 解码 32 float 行 0..3）。
        assert_eq!(
            HERMITE_BASIS,
            [
                [2.0, -3.0, 0.0, 1.0],
                [1.0, -2.0, 1.0, 0.0],
                [1.0, -1.0, 0.0, 0.0],
                [-2.0, 3.0, 0.0, 0.0]
            ]
        );
        // Bezier(Bernstein) 行值（同读行 4..7=@0x6fb6a8f0）。
        assert_eq!(
            BEZIER_BASIS,
            [
                [-1.0, 3.0, -3.0, 1.0],
                [3.0, -6.0, 3.0, 0.0],
                [-3.0, 3.0, 0.0, 0.0],
                [1.0, 0.0, 0.0, 0.0]
            ]
        );
        // Horner=闭式对拍（独立多项式求值——t 采样含 0/½/1 与非对称点）。
        for t in [0.0f32, 0.25, 1.0 / 3.0, 0.5, 0.75, 1.0] {
            let (t2, t3) = (t * t, t * t * t);
            // Hermite 闭式。
            let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
            let h10 = t3 - 2.0 * t2 + t;
            let h01 = t3 - t2;
            let h11 = -2.0 * t3 + 3.0 * t2;
            assert!(
                (basis_row(&HERMITE_BASIS[0], t) - h00).abs() < 1e-6,
                "h00@t={t}"
            );
            assert!(
                (basis_row(&HERMITE_BASIS[1], t) - h10).abs() < 1e-6,
                "h10@t={t}"
            );
            assert!(
                (basis_row(&HERMITE_BASIS[2], t) - h01).abs() < 1e-6,
                "h01@t={t}"
            );
            assert!(
                (basis_row(&HERMITE_BASIS[3], t) - h11).abs() < 1e-6,
                "h11@t={t}"
            );
            // Bernstein 闭式。
            let b0 = (1.0 - t) * (1.0 - t) * (1.0 - t);
            let b1 = 3.0 * t * (1.0 - t) * (1.0 - t);
            let b2 = 3.0 * t * t * (1.0 - t);
            let b3 = t3;
            assert!(
                (basis_row(&BEZIER_BASIS[0], t) - b0).abs() < 1e-6,
                "B0@t={t}"
            );
            assert!(
                (basis_row(&BEZIER_BASIS[1], t) - b1).abs() < 1e-6,
                "B1@t={t}"
            );
            assert!(
                (basis_row(&BEZIER_BASIS[2], t) - b2).abs() < 1e-6,
                "B2@t={t}"
            );
            assert!(
                (basis_row(&BEZIER_BASIS[3], t) - b3).abs() < 1e-6,
                "B3@t={t}"
            );
            // 分割恒一（Bezier 四基和=1）；Hermite 值基恒等 φ0+φ3=1
            // （切线基 h10+h01=t(2t−1)(t−1) 非恒零——仅端点/中点过零）。
            assert!(
                (b0 + b1 + b2 + b3 - 1.0).abs() < 1e-6,
                "Bernstein 和=1@t={t}"
            );
            assert!((h00 + h11 - 1.0).abs() < 1e-6, "h00+h11=1@t={t}");
        }
    }

    /// E-0276 事实① 分派语义逐值：0/默认=帧A保持、1=线性、2=Hermite、
    /// 3=Bezier、>3=不写（帧A承载注记）；端点穿性质（t=0/1→帧值）与
    /// 非对称切线中值（两表可区分——防对调回归）。
    #[test]
    fn interp_dispatch_pair_values() {
        // dim1 帧对（asm 钉语境：+4 value、+8 inTan、+0xc outTan）。
        let frame = |time: u32, value: f32, in_t: f32, out_t: f32| crate::model::KeyFrameF32 {
            time,
            values: vec![value],
            tangents: vec![in_t, out_t],
        };
        let a = frame(0, 0.0, -9.0, 10.0);
        let b = frame(1000, 4.0, 0.0, 8.0);
        // 0/默认：帧A值保持。
        assert_eq!(eval_pair(0, &a, &b, 0.5), vec![0.0]);
        // >3：不写 out（帧A承载注记，语料零样本）。
        assert_eq!(eval_pair(4, &a, &b, 0.5), vec![0.0]);
        // 1：线性中点=2。
        assert_eq!(eval_pair(1, &a, &b, 0.5), vec![2.0]);
        // 端点穿性质（两样条基同过控制点值）。
        assert_eq!(eval_pair(2, &a, &b, 0.0), vec![0.0]);
        assert_eq!(eval_pair(2, &a, &b, 1.0), vec![4.0]);
        assert_eq!(eval_pair(3, &a, &b, 0.0), vec![0.0]);
        assert_eq!(eval_pair(3, &a, &b, 1.0), vec![4.0]);
        // 中值手算（a.value=0, a.outTan=10, b.inTan=0, b.value=4）：
        // Hermite@0.5：φ=(0.5, 0.125, −0.125, 0.5)→0+10·0.125+0+4·0.5=3.25。
        assert!((eval_pair(2, &a, &b, 0.5)[0] - 3.25).abs() < 1e-6);
        // Bezier@0.5：φ=(0.125, 0.375, 0.375, 0.125)→10·0.375+4·0.125=4.25。
        assert!((eval_pair(3, &a, &b, 0.5)[0] - 4.25).abs() < 1e-6);
        // @0.25 手算：Hermite φ=(0.84375, 0.140625, −0.046875, 0.15625)
        // →10·0.140625+4·0.15625=2.03125；Bezier φ=(0.421875, 0.421875,
        // 0.140625, 0.015625)→10·0.421875+4·0.015625=4.28125。
        assert!((eval_pair(2, &a, &b, 0.25)[0] - 2.03125).abs() < 1e-6);
        assert!((eval_pair(3, &a, &b, 0.25)[0] - 4.28125).abs() < 1e-6);
        // 回绕跨度（FUN_6f78a1b0）：正跨度直返、负跨度 +dur、零保持。
        assert_eq!(wrap_span(100, 300, 1000), 200);
        assert_eq!(wrap_span(900, 100, 1000), 200, "回绕：100−900+1000");
        assert_eq!(wrap_span(500, 500, 1000), 0);
    }

    /// E-0276 事实① 帧内比例驱动（sample_track→eval_pair 接线）：非整
    /// 比例点按 (t−t(a))/span 进基；轨道级线性回归不变。
    #[test]
    fn sample_track_basis_wiring() {
        let k = crate::model::KeyTrackF32 {
            line_type: 2,
            global_seq_id: 0xffff_ffff,
            frames: vec![
                crate::model::KeyFrameF32 {
                    time: 0,
                    values: vec![0.0],
                    tangents: vec![-9.0, 10.0],
                },
                crate::model::KeyFrameF32 {
                    time: 2000,
                    values: vec![4.0],
                    tangents: vec![0.0, 8.0],
                },
            ],
        };
        // t=500→f=0.25（同 interp_dispatch_pair_values 手算 2.03125）。
        assert!((sample_track(&k, 500.0)[0] - 2.03125).abs() < 1e-6);
        // 边界=帧值直取（尾帧保持承载）。
        assert_eq!(sample_track(&k, 0.0), vec![0.0]);
        assert_eq!(sample_track(&k, 2000.0), vec![4.0]);
        assert_eq!(sample_track(&k, 9999.0), vec![4.0]);
        // 线性轨道回归（既有 track_sample_bounds 语义不漂移）。
        let lin = crate::model::KeyTrackF32 {
            line_type: 1,
            global_seq_id: 0xffff_ffff,
            frames: vec![
                crate::model::KeyFrameF32 {
                    time: 0,
                    values: vec![0.0, 0.0, 0.0],
                    tangents: vec![],
                },
                crate::model::KeyFrameF32 {
                    time: 1000,
                    values: vec![10.0, 20.0, 30.0],
                    tangents: vec![],
                },
            ],
        };
        assert_eq!(sample_track(&lin, 500.0), vec![5.0, 10.0, 15.0]);
    }

    /// E-0276 事实④ 多骨组组合钉值：1/2/3/≥4 员分支逐分量（含平移列）
    /// 等权平均；3 员=×0.3333333f32（字节钉常量非 1/3）；≥4 员=累加÷N。
    #[test]
    fn multi_group_combine_pinned_values() {
        // 三成员平移各异、基向量恒等——平均语义只看逐分量。
        let mk = |x: f32| {
            let mut m = IDENTITY;
            m[12] = x;
            m
        };
        let world = [mk(0.0), mk(3.0), mk(9.0), mk(30.0), mk(70.0)];
        let translation = |e: &PaletteEntry| [e[9], e[10], e[11]];
        // 1 员=直拷。
        assert_eq!(
            translation(&palette_entry_for_group(&[1], &world)),
            [3.0, 0.0, 0.0]
        );
        // 2 员=(A+B)×0.5：(3+9)/2=6。
        assert_eq!(
            translation(&palette_entry_for_group(&[1, 2], &world)),
            [6.0, 0.0, 0.0]
        );
        // 3 员=(A+B+C)×0.3333333（字节钉常量 0x3EAAAAAA——**非 1/3 f32**）：
        // 成员 [0,1,3] 平移 (0,3,30)→33.0×0.3333333f32 舍入到
        // 10.9999990463（0x412FFFFF，≠11.0）；若为 1/3 f32（0x3EAAAAAB）
        // 则恰=11.0——**常量对调即红**的钉值。
        let e3 = palette_entry_for_group(&[0, 1, 3], &world);
        assert_eq!(translation(&e3), [33.0f32 * MULTI_GROUP_DIV3, 0.0, 0.0]);
        assert_eq!((33.0f32 * MULTI_GROUP_DIV3).to_bits(), 0x412F_FFFF);
        // ≥4 员=首员+累加÷N：(3+9+30+70)/4=28。
        assert_eq!(
            translation(&palette_entry_for_group(&[1, 2, 3, 4], &world)),
            [28.0, 0.0, 0.0]
        );
        // 基向量分量同平均（平移非特例——含平移分量定谳）。
        let rot_world = {
            let mut w = world;
            w[0] = {
                let mut m = IDENTITY;
                m[0] = 4.0;
                m
            };
            w[1] = {
                let mut m = IDENTITY;
                m[0] = 8.0;
                m
            };
            w
        };
        let e2 = palette_entry_for_group(&[0, 1], &rot_world);
        assert_eq!(e2[0], 6.0, "基向量 e[0]=(4+8)×0.5");
        // 组合≠矩阵积（平移非线性）与≠首员（E-0276 定谳双反例）：
        // 首员承载=3、矩阵积（A·B⁻¹形）≠6——本断言锁平均语义。
        assert_ne!(
            translation(&palette_entry_for_group(&[1, 2], &world))[0],
            3.0
        );
        // 带构建：逐组同源（build_palette_band）。
        let band = build_palette_band(&[vec![1], vec![1, 2]], &world);
        assert_eq!(band.len(), 2);
        assert_eq!(translation(&band[1]), [6.0, 0.0, 0.0]);
        // 常量字节锚：0.3333333f32=0x3EAAAAAA（非 1/3 的 0x3EAAAAAB）。
        assert_eq!(MULTI_GROUP_DIV3.to_bits(), 0x3EAA_AAAA);
        assert_eq!(FN_MULTI_GROUP_COMBINE, 0x6f12_e200);
        assert_eq!(FN_PALETTE_WRITE, 0x6f12_e600);
        assert_eq!(MULTI3_CONST_ADDR, 0x6f96_183c);
        assert_eq!(MULTI2_CONST_ADDR, 0x6f95_0d88);
    }
}
