//! cliff 带（H/L 码路）／字母码路带的放置·变换·吸附（E-0300 增补八 E 节 1–7 消费·w44⑥
//! 写码窗；零新 REA job）。设备调用边界上的发射序（E 节 8）见
//! [`crate::render::terrain_cliff_draw`]。
//!
//! # 称谓（增补八 D-7 勘正候选归归属窗裁定；本层按 E 节称谓，旧称谓对照如下）
//!
//! | 本层称谓 | 条目 +0x10 | 条目生成 | 放置体 | 模型目录槽 | CliffTypes 列 | w44④ 及更早的旧称谓 |
//! |---|---|---|---|---|---|---|
//! | **H/L 码路**（[`EntryKind::Hl`]） | 1 | `FUN_6f713700` | `FUN_6f742080` | 行 +0x22c | 列 1 `rampModelDir` | `cliff_request`／`ModelRequest::Cliff`／「cliff 条目」／`CliffBand` |
//! | **字母码路**（[`EntryKind::Letter`]） | 0 | `FUN_6f712360`→`FUN_6f712950` | `FUN_6f73f610` | 行 +0x128 | 列 0 `cliffModelDir` | `ramp_request`／`ModelRequest::Ramp`／「斜坡条目」／`WaterBand` |
//!
//! # 证据契约（判读 asm 先行；目标 Game.dll `e04d1716…b09d0c3a`）
//!
//! 位级总则（E 节）：全部单精度 f32，逐运算「双精度无穷精确结果舍入到 f32 一次」；
//! sin／cos／sqrt 走双精度 libm 后转 f32；乘加次序、括号与 A／B 节各式逐字相同。
//! 原始依据=`evidence/summaries/e0300-w44e-matrix-probe.txt`（A／B 节全尸＋I-S 符号直读
//! 导出式＋I-Q 整数下标）；语料预期值=`evidence/parsers/e0300-w44f-cliffband-probe.py`。
//!
//! | E 节 | 体 | 本层转录 |
//! |---|---|---|
//! | 1 格记录解码 | `rec(i)=ctx[0xe4]+0x1c·i`，`i=(W+1)·row+col` | [`record_origin`]·[`record_layer`]·[`record_cell_key`]（x／y／z 解码式＝E-0249 三站同构，复用 [`CornerRecordLoad::decode_x`] 等） |
//! | 2 世界→格 | `FUN_6f722900` | [`world_to_cell`]：`col/row=cvttss2si((x−ctx[0xc8])×1/128)`，无符号 `col>W∨row>H`→None；返 `rec.dword1&0x3ffff`（格键） |
//! | 3 条目生成 | `FUN_6f713700`／`6f712360`／`6f712950` | w44④ [`crate::render::terrain_model_load`]（与增补八 asm 对账一致，复用）＋字段段 [`CliffEntry::new_hl`]／[`CliffEntry::new_letter`] |
//! | 4 放置原点 | `FUN_6f742080`／`6f73f610`／`6f733040`／`6f726380`／`6f7262b0` | [`place_hl`]·[`place_letter`]·[`orientation_index_at`]·[`rect_layer_range`] |
//! | 5 变换 | `FUN_6f73e130`＋`FUN_6f1ad5f0`／`6f1ab770`／`6f1ade60`／`6f1ad590`／`6f1ab630`／`6f0d0af0`／`6f729040` | [`transform_entry`]＋矩阵原语 [`mat_axis_angle`]～[`mat_transform`] |
//! | 6 吸附 | `FUN_6f714650`／`6f714520`／`6f7279d0`／`6f72c2f0` | [`snap_entry`]·[`near_corner_gate`]·[`bilinear`]·[`writeback_gate`] |
//! | 7 重放置 | `FUN_6f721a50` bit0 支／`6f741770`／`6f73f750` | [`dispatch_dirty_bit0`]·[`refresh_block_normals`]·[`replace_block`]（前三段）；bit0 支全序（后处理与清位）＝[`crate::render::terrain_cliff_shadow::dispatch_bit0`]（w44⑧） |
//! | 8 类型纹理 | `FUN_6f725bc0`／`6f748380` | [`TypeTextureCache::get`]＋条目生成末段的占位替换 |
//!
//! 矩阵约定（A 节）：16 个 f32 行向量，平移在下标 12／13／14；[`mat_compose`]（`FUN_6f1ab770`）
//! 使 **B 先作用**；[`mat_rotate_into`]（`FUN_6f1ad590`）＝`this:=FUN_6f1ab770(this,R)`⇒顶点
//! 先旋转后平移；[`mat_transform`]（`FUN_6f1ab630`）含平移；轴角阵第三参＝「轴已是单位向量、
//! 跳过归一」（地形链两处均传 1）。放置形位型锚（I-N-2）：角 `bfc90fdb`、
//! `R=b33bbd2e bf800000 0 0 | 3f800000 b33bbd2e 0 0 | 0 0 3f7fffff 0 | 0 0 0 3f800000`。
//!
//! # 边界（如实）
//!
//! - 节点三流计数：放置体拷原始位置按 `+0x30`、变换与发射按 `+0x40`、法线按 `+0x50`（asm）。
//!   装配体伪码（e235ac／w44d）三次同实参 `FUN_6f0e0490(VRTX 计数)` 分配并逐顶点拷 VRTX 计数个
//!   ——寄存器实参被伪码隐藏，`+0x30/+0x40/+0x50` 的写入点**未直接可见**；本层按三流等长承载
//!   （w44④ `assemble` 已拒法线流长度失配），asm 级写入点未逐指令。法线**无原始副本、就地累次
//!   旋转**：旗=0 的重放置不动法线。
//! - **矩形层号扫描无行列钳位**（`FUN_6f726380`／`6f7262b0` asm 无钳位指令；A 节文字与
//!   w44e 手写模型的 `min(c,w)/min(r,h)` 是夹具便利，I-Q 未覆盖该体——勘正候选）：越界格＝
//!   引擎越界读，本层结构化拒 [`RectOutOfRange`]。
//! - **吸附对世界→格 −1 无防护**（`FUN_6f714650` 对 `FUN_6f722900` 返值直接无符号除）：
//!   引擎越界读，本层该顶点不吸并入 [`SnapStats::out_of_range_detail`]／
//!   [`BandIssue::SnapOutOfRange`]（三图语料 0 例）。
//! - 角高度 `FUN_6f7279d0` 旗=4＝基面＋附加层：附加层为**空集形态恒 0**（w43① 口径；
//!   `ctx+0x790` 非空域沿留）。bit2 加成体的调用目标＝`FUN_6f727660`（`0x6f727a69` 字节直解；
//!   增补九 E4／K3：消费注记七候选 4「6f726660」不成立）。
//! - **边界角法线载荷＝继承未决**（E-0298 六期 T 沿留）：装载尾部刷新环对边界角跳过、保持零
//!   初值（引擎读缺省槽未逐指令）。近角吸附顶点取到它时，法线混合 `1/√0=∞`、`0·∞=NaN`——
//!   零只是占位，本层照 IEEE 算但不钉：逐顶点记 [`SnapFlags::PENDING_NORMAL`]、入
//!   [`BandIssue::BoundaryPayload`]，规范串法线位打 `?`。
//! - 类型纹理旗标 `(类型号&~0x2e)|0x11`（`FUN_6f6fe6d0` 第二参＝旗标指针，E-0252 事实③）：
//!   位命名与缺省纯色桶色 `0xAARRGGBB` 已证（E-0300 增补九 D7／D8——
//!   `terrain_cliff_device::texture_flag_bits`／`default_bucket_color`；w44⑧ 对账）。
//! - [`dispatch_dirty_bit0`] 只落 bit0 支前三段（法线流刷新→旗=0 重放置），**不清脏位**；后处理
//!   （`FUN_6f718400`→`6f7160f0`→`6f7178d0`，上传段 `FUN_6f73f580` 因 `ctx+0x150≡0` 不上传）与
//!   清位见 `terrain_cliff_shadow::dispatch_bit0`（E-0300 增补九 C／F 节；w44⑧ 对账）。

use std::collections::BTreeMap;
use std::fmt;

use crate::render::terrain_cliff_model::{assemble, CliffGeoset, TextureKey};
use crate::render::terrain_cliff_types::{cell_is_cliff, CliffTypesRow};
use crate::render::terrain_geoset::{block_bounds, BLOCK_CELLS};
use crate::render::terrain_model_load::{
    orientation_index, resolve_texture_path, ModelPool, ModelRequest, ModelSource,
    ORIENTATION_TABLE, REPLACEABLE_CLIFF,
};
use crate::render::terrain_normal::{
    corner_char, corner_normal, full_z_pass, CornerRecordLoad, CONST_LAYER_ADDENDUM,
    CONST_QUANT_SCALE, CONST_STEP_128,
};

// ── 地址与静态数据锚 ──

/// `FUN_6f1ad5f0`（轴角→4×4；normalize==0 时轴按 1/sqrt 归一）。
pub const FN_AXIS_ANGLE: u32 = 0x6f1a_d5f0;
/// `FUN_6f1ab770`（矩阵合成；B 先作用、A 后作用）。
pub const FN_MAT_COMPOSE: u32 = 0x6f1a_b770;
/// `FUN_6f1ade60`（平移写入：`M:=T(P)·M`）。
pub const FN_MAT_TRANSLATE: u32 = 0x6f1a_de60;
/// `FUN_6f1ad590`（绕轴旋转施加：`this:=FUN_6f1ab770(this,R)`）。
pub const FN_MAT_ROTATE_INTO: u32 = 0x6f1a_d590;
/// `FUN_6f1ab630`（逐顶点变换；含平移）。
pub const FN_MAT_TRANSFORM: u32 = 0x6f1a_b630;
/// `FUN_6f0d0af0`（恒等阵置位，返 EAX=this）。
pub const FN_IDENTITY_EAX: u32 = 0x6f0d_0af0;
/// `FUN_6f729040`（恒等阵置位，void；字节效果同 `FUN_6f0d0af0`）。
pub const FN_IDENTITY_VOID: u32 = 0x6f72_9040;
/// `FUN_6f73e130`（CliffModel 变换）。
pub const FN_TRANSFORM_ENTRY: u32 = 0x6f73_e130;
/// `FUN_6f742080`（H/L 码路放置）。
pub const FN_PLACE_HL: u32 = 0x6f74_2080;
/// `FUN_6f73f610`（字母码路放置）。
pub const FN_PLACE_LETTER: u32 = 0x6f73_f610;
/// `FUN_6f726380`（矩形层号扫描；内层 `FUN_6f7262b0`）。
pub const FN_RECT_LAYERS: u32 = 0x6f72_6380;
/// `FUN_6f714650`（条目逐顶点吸附；内层 `FUN_6f714520`）。
pub const FN_SNAP_ENTRY: u32 = 0x6f71_4650;
/// `FUN_6f714520`（单顶点吸附）。
pub const FN_SNAP_VERTEX: u32 = 0x6f71_4520;
/// `FUN_6f722900`（世界→格键）。
pub const FN_WORLD_TO_CELL: u32 = 0x6f72_2900;
/// `FUN_6f7279d0`（角高度读出；吸附传旗 4）。
pub const FN_CORNER_HEIGHT: u32 = 0x6f72_79d0;
/// `FUN_6f72c2f0`（双线性 z＋法线）。
pub const FN_BILINEAR: u32 = 0x6f72_c2f0;
/// `FUN_6f73f750`（块内全部条目重放置）。
pub const FN_REPLACE_BLOCK: u32 = 0x6f73_f750;
/// `FUN_6f721a50`（块脏位分派器）。
pub const FN_DIRTY_DISPATCH: u32 = 0x6f72_1a50;
/// `FUN_6f741770`（法线流刷新＋级联上传）。
pub const FN_NORMAL_REFRESH: u32 = 0x6f74_1770;
/// 方位表 @0x6fa58408（16×0x18）——见 [`ORIENTATION_TABLE`]。
pub const ORIENTATION_TABLE_VA: u32 = 0x6fa5_8408;
/// 角偏移表 dx@0x6fa583c4（吸附四角 `(col+dx,row+dy)`）。
pub const CORNER_DX: [i32; 4] = [0, 1, 0, 1];
/// 角偏移表 dy@0x6fa583d4。
pub const CORNER_DY: [i32; 4] = [0, 0, 1, 1];

/// π/180（@0x6fb6a66c，`3c8efa35`）。
pub const DEG_TO_RAD: f32 = f32::from_bits(0x3c8e_fa35);
/// 放置角的角度数（@0x6fa59560，`c2b40000`）。
pub const PLACE_ANGLE_DEG: f32 = f32::from_bits(0xc2b4_0000);
/// 放置角＝`(π/180)f32×(−90.0)f32`＝−1.5707964（`bfc90fdb`，I-N-1）。
pub const PLACE_ANGLE: f32 = DEG_TO_RAD * PLACE_ANGLE_DEG;
/// 旋转轴 (0,0,1)（`FUN_6f73e130` 内联；normalize=1）。
pub const PLACE_AXIS: [f32; 3] = [0.0, 0.0, 1.0];
/// 格边长 128.0（@0x6f95d80c／@0x6fb6a6a4，`43000000`）。
pub const CELL_UNITS: f32 = CONST_STEP_128;
/// 1/128（@0x6f952108，`3c000000`）。
pub const INV_CELL: f32 = CONST_QUANT_SCALE;
/// `DAT_6fbede6c`＝128.0f×(−2.0f)＝−256.0（初始化 thunk 0x6f017bb0；`c3800000`）。
pub const LAYER_ADDENDUM: f32 = CONST_LAYER_ADDENDUM;
/// 近角门宽 4.0（@0x6f9618b0，`40800000`）。
pub const NEAR_GATE: f32 = f32::from_bits(0x4080_0000);
/// 回写门 ε＝2⁻²²（@0x6f95a884，`34800000`）。
pub const WRITEBACK_EPS: f32 = f32::from_bits(0x3480_0000);
/// 双线性入口门下界 −0.001（@0x6fa59558，`ba83126f`）。
pub const GATE_LO: f32 = f32::from_bits(0xba83_126f);
/// 双线性入口门上界 1.001（@0x6fa5952c，`3f8020c5`）。
pub const GATE_HI: f32 = f32::from_bits(0x3f80_20c5);
/// 格键掩码（`rec.dword1&0x3ffff`）。
pub const CELL_KEY_MASK: u32 = 0x3_ffff;
/// 缺省纯色桶色 dword：`FUN_6f703460(&槽,2,3)`＝色表[2]（`0x00ff0000`）第 4 字节换 α 表[3]
/// （`0xff`）⇒ `0xffff0000`；通道命名 `0xAARRGGBB`（E-0300 增补九 D7：字节 2＝R、1＝G、0＝B）。
pub const DEFAULT_BUCKET_COLOR: u32 = 0xffff_0000;

/// 三分量向量。
pub type Vec3 = [f32; 3];
/// 4×4 矩阵：16 个 f32 行向量布局，下标 `4·r+c`，平移在 12／13／14。
pub type Mat4 = [f32; 16];

// ── A 节矩阵原语 ──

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

// ── 地形 ctx 的带消费域 ──

/// 地形 ctx 的带消费域（显式输入；`records`／`normals` 为引擎 `ctx+0xe4` 记录数组与其
/// `+0x10` 法线载荷，`origin`＝`ctx+0xc8`／`ctx+0xc4`＝世界 x／y 下界＝w3e 头原点）。
#[derive(Debug, Clone, Copy)]
pub struct CliffBandCtx<'a> {
    /// 角点记录（行主序 `row·width+col`；步 0x1c）。
    pub records: &'a [CornerRecordLoad],
    /// 角点法线载荷（`rec+0x10`，三 f32）。
    pub normals: &'a [Vec3],
    /// 角点列数（＝引擎 `ctx+0xb4`+1）。
    pub width: u32,
    /// 角点行数（＝引擎 `ctx+0xb8`+1）。
    pub height: u32,
    /// 世界 x／y 下界（`ctx+0xc8`／`ctx+0xc4`）。
    pub origin: (f32, f32),
    /// 层号上限（`ctx+0x988`；矩形层号 min 的初值）。
    pub layer_cap: u32,
}

/// ctx 构造失败面。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BandCtxError {
    /// 宽或高为 0。
    EmptyDims,
    /// 记录数≠宽×高。
    RecordCount {
        /// 实得记录数。
        got: usize,
        /// 期望记录数（宽×高）。
        expect: usize,
    },
    /// 法线载荷数≠记录数。
    NormalCount {
        /// 实得载荷数。
        got: usize,
        /// 期望载荷数（＝记录数）。
        expect: usize,
    },
}

impl fmt::Display for BandCtxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyDims => write!(f, "角点宽或高为 0"),
            Self::RecordCount { got, expect } => {
                write!(f, "角点记录数 {got} ≠ 宽×高 {expect}")
            }
            Self::NormalCount { got, expect } => {
                write!(f, "法线载荷数 {got} ≠ 角点记录数 {expect}")
            }
        }
    }
}

impl std::error::Error for BandCtxError {}

impl<'a> CliffBandCtx<'a> {
    /// 构造并校验域维。
    pub fn new(
        records: &'a [CornerRecordLoad],
        normals: &'a [Vec3],
        width: u32,
        height: u32,
        origin: (f32, f32),
        layer_cap: u32,
    ) -> Result<Self, BandCtxError> {
        if width == 0 || height == 0 {
            return Err(BandCtxError::EmptyDims);
        }
        let expect = width as usize * height as usize;
        if records.len() != expect {
            return Err(BandCtxError::RecordCount {
                got: records.len(),
                expect,
            });
        }
        if normals.len() != expect {
            return Err(BandCtxError::NormalCount {
                got: normals.len(),
                expect,
            });
        }
        Ok(Self {
            records,
            normals,
            width,
            height,
            origin,
            layer_cap,
        })
    }

    /// 格列数 W（＝`ctx+0xb4`）。
    pub fn w(&self) -> u32 {
        self.width - 1
    }

    /// 格行数 H（＝`ctx+0xb8`）。
    pub fn h(&self) -> u32 {
        self.height - 1
    }
}

/// 取角点记录（调用方保证域内）。
fn rec<'a>(ctx: &CliffBandCtx<'a>, row: usize, col: usize) -> &'a CornerRecordLoad {
    &ctx.records[row * ctx.width as usize + col]
}

/// 取角点法线载荷（调用方保证域内）。
fn payload<'a>(ctx: &CliffBandCtx<'a>, row: usize, col: usize) -> &'a Vec3 {
    &ctx.normals[row * ctx.width as usize + col]
}

/// E 节 2：`FUN_6f722900` 世界→格键。截断取整；无符号 `col>W ∨ row>H`→None（引擎 −1）。
pub fn world_to_cell(ctx: &CliffBandCtx, x: f32, y: f32) -> Option<u32> {
    let col = cvttss2si((x - ctx.origin.0) * INV_CELL);
    let row = cvttss2si((y - ctx.origin.1) * INV_CELL);
    if (col as u32) > ctx.w() || (row as u32) > ctx.h() {
        return None;
    }
    Some(record_cell_key(rec(ctx, row as usize, col as usize)))
}

// ── 条目 ──

/// 条目种类（条目 +0x10 字节；`FUN_6f73f750` 以其 bit0 选放置体）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    /// 字母码路（+0x10=0）：`FUN_6f712360→FUN_6f712950`，放置体 `FUN_6f73f610`。
    Letter,
    /// H/L 码路（+0x10=1）：`FUN_6f713700`，放置体 `FUN_6f742080`。
    Hl,
}

impl EntryKind {
    /// 条目 +0x10 字节值。
    pub const fn byte(self) -> u8 {
        match self {
            Self::Letter => 0,
            Self::Hl => 1,
        }
    }

    /// 规范串记号。
    pub const fn token(self) -> &'static str {
        match self {
            Self::Letter => "letter",
            Self::Hl => "hl",
        }
    }

    /// 是否 bit0 置位（`FUN_6f73f750` 的分派键）。
    pub const fn bit0(self) -> bool {
        matches!(self, Self::Hl)
    }
}

/// 单顶点吸附标记。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SnapFlags(u8);

impl SnapFlags {
    /// 无标记。
    pub const NONE: Self = Self(0);
    /// 本次吸附回写了 z。
    pub const WRITTEN: Self = Self(1);
    /// 当前法线取到边界角占位载荷（继承未决；旗=0 重放置不清）。
    pub const PENDING_NORMAL: Self = Self(2);

    /// 是否回写 z。
    pub const fn written(self) -> bool {
        self.0 & 1 != 0
    }

    /// 法线是否为继承未决。
    pub const fn pending_normal(self) -> bool {
        self.0 & 2 != 0
    }
}

impl std::ops::BitOr for SnapFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

/// 放置结果（`FUN_6f742080`／`FUN_6f73f610` 的放置段）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    /// 放置原点 `pos{x,y,z}`。
    pub pos: Vec3,
    /// 角（两路恒 `(π/180)×(−90.0)`）。
    pub angle: f32,
    /// 方位表下标（H/L 码路有；字母码路无）。
    pub orient: Option<usize>,
    /// 最小层（z 基＝`f32(最小层)×128.0−256.0`）。
    pub min_layer: u32,
}

/// 矩形层号扫描越界（`FUN_6f726380` 无钳位——引擎越界读；本层结构化拒）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RectOutOfRange {
    /// 出界格列。
    pub col: i32,
    /// 出界格行。
    pub row: i32,
}

impl fmt::Display for RectOutOfRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "矩形层号扫描格 ({},{}) 越界（FUN_6f726380 无钳位＝引擎越界读）",
            self.col, self.row
        )
    }
}

impl std::error::Error for RectOutOfRange {}

/// 吸附顶点世界→格越界（`FUN_6f714650` 对 `FUN_6f722900` 返 −1 无防护——引擎越界读）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SnapOutOfRange {
    /// 节点下标。
    pub node: usize,
    /// 顶点下标。
    pub vertex: usize,
    /// 顶点世界 x／y。
    pub xy: (f32, f32),
}

/// CliffModel 条目（0x24 字节；块内数组 `块+0x5c` 的元素）。
#[derive(Debug, Clone, PartialEq)]
pub struct CliffEntry {
    /// 生成格 (x=列, y=行)。
    pub cell: (u32, u32),
    /// `+0/+4/+8/+0xc`＝`{r0,c0,r1,c1}`（字母码路＝单格；H/L 码路带条目范围偏移 F10／F14）。
    pub rect: [i32; 4],
    /// `+0x10` 种类字节。
    pub kind: EntryKind,
    /// 类型号（`FUN_6f725bc0` 实参）：H/L 码路＝变体（ref 下标），字母码路＝tile（ref 下标）。
    pub type_no: u32,
    /// 请求名（`.mdl`）。
    pub name: String,
    /// 节点链（`+0x1c`；每请求自池模型深拷贝的新链）。
    pub nodes: Vec<CliffGeoset>,
    /// 放置结果（未放置=None）。
    pub placement: Option<Placement>,
    /// 逐节点逐顶点吸附标记（与 `nodes` 对齐）。
    pub snap_flags: Vec<Vec<SnapFlags>>,
}

impl CliffEntry {
    fn blank_flags(nodes: &[CliffGeoset]) -> Vec<Vec<SnapFlags>> {
        nodes
            .iter()
            .map(|n| vec![SnapFlags::NONE; n.working.len()])
            .collect()
    }

    /// H/L 码路条目（`FUN_6f713700` 字段段）：`{+0=y,+4=x,+8=y+F14,+0xc=x+F10,+0x10=1}`。
    pub fn new_hl(
        x: u32,
        y: u32,
        orient: usize,
        variant: u32,
        name: &str,
        nodes: Vec<CliffGeoset>,
    ) -> Self {
        let o = &ORIENTATION_TABLE[orient];
        Self {
            cell: (x, y),
            rect: [
                y as i32,
                x as i32,
                y as i32 + o.range_dy,
                x as i32 + o.range_dx,
            ],
            kind: EntryKind::Hl,
            type_no: variant,
            name: name.to_string(),
            snap_flags: Self::blank_flags(&nodes),
            nodes,
            placement: None,
        }
    }

    /// 字母码路条目（`FUN_6f712950` 字段段）：`{+0=+8=y,+4=+0xc=x,+0x10=0}`。
    pub fn new_letter(x: u32, y: u32, tile: u32, name: &str, nodes: Vec<CliffGeoset>) -> Self {
        Self {
            cell: (x, y),
            rect: [y as i32, x as i32, y as i32, x as i32],
            kind: EntryKind::Letter,
            type_no: tile,
            name: name.to_string(),
            snap_flags: Self::blank_flags(&nodes),
            nodes,
            placement: None,
        }
    }
}

// ── E 节 4：放置 ──

/// `FUN_6f733040`：格 (col,row) 的方位表下标——`FUN_6f72e020` 门＋`FUN_6f726e20` 方位串
/// （角 (x,y+1),(x+1,y+1),(x+1,y),(x,y)）＋方位表 4 字符线性匹配；不中=None（引擎返 0）。
pub fn orientation_index_at(ctx: &CliffBandCtx, col: i32, row: i32) -> Option<usize> {
    let w = ctx.width as usize;
    let cap = ctx.layer_cap as u8;
    if !cell_is_cliff(ctx.records, w, col, row, cap) {
        return None;
    }
    let (x, y) = (col as usize, row as usize);
    let code = [
        corner_char(ctx.records, w, x, y + 1, cap),
        corner_char(ctx.records, w, x + 1, y + 1, cap),
        corner_char(ctx.records, w, x + 1, y, cap),
        corner_char(ctx.records, w, x, y, cap),
    ];
    orientation_index(&code)
}

/// `FUN_6f7262b0(col,row)`：格四角 `(col,row),(col+1,row),(col,row+1),(col+1,row+1)` 的层号
/// min／max。格不在 `[0,W)×[0,H)`＝None（引擎越界读；本层无钳位）。
pub fn cell_layer_range(ctx: &CliffBandCtx, col: i32, row: i32) -> Option<(u32, u32)> {
    if col < 0 || row < 0 || col as u32 >= ctx.w() || row as u32 >= ctx.h() {
        return None;
    }
    let (c, r) = (col as usize, row as usize);
    let l = |dc: usize, dr: usize| record_layer(rec(ctx, r + dr, c + dc));
    let (a, b, c, d) = (l(0, 0), l(1, 0), l(0, 1), l(1, 1));
    Some((a.min(b).min(c).min(d), a.max(b).max(c).max(d)))
}

/// `FUN_6f726380`：矩形 `{r0,c0,r1,c1}` 闭区间逐格 [`cell_layer_range`]。列外环、行内环；
/// min 初值 cap、max 初值 0。**无行列钳位**：越界格＝引擎越界读，返 [`RectOutOfRange`]。
pub fn rect_layer_range(
    ctx: &CliffBandCtx,
    rect: [i32; 4],
    cap: u32,
) -> Result<(u32, u32), RectOutOfRange> {
    let (r_lo, r_hi) = (rect[0].min(rect[2]), rect[0].max(rect[2]));
    let (c_lo, c_hi) = (rect[1].min(rect[3]), rect[1].max(rect[3]));
    let (mut lo, mut hi) = (cap, 0u32);
    for c in c_lo..=c_hi {
        for r in r_lo..=r_hi {
            let cell = cell_layer_range(ctx, c, r).ok_or(RectOutOfRange { col: c, row: r })?;
            lo = lo.min(cell.0);
            hi = hi.max(cell.1);
        }
    }
    Ok((lo, hi))
}

/// 放置体首段：逐节点把 `+0x34` 原始位置拷到 `+0x44`（`+0x30` 个×12 字节）。
fn reset_working(nodes: &mut [CliffGeoset]) {
    for node in nodes {
        let n = node.working.len().min(node.positions.len());
        node.working[..n].copy_from_slice(&node.positions[..n]);
    }
}

/// E 节 5：`FUN_6f73e130`。`Mv`＝恒等→恒等（`FUN_6f729040`，冗余）→平移写入→绕轴旋转
/// （`(0,0,1)`，normalize=1）；顶点逐个 `v·Mv` 就地回写。`normal_flag≠0` 时 `Mn`＝内联恒等
/// →绕轴旋转（无平移），法线 `n·Mn` 就地变换——**无原始副本、累次旋转**；旗=0 不动。
pub fn transform_entry(nodes: &mut [CliffGeoset], pos: Vec3, angle: f32, normal_flag: bool) {
    let mut mv = mat_identity();
    mat_translate(&mut mv, pos);
    mat_rotate_into(&mut mv, angle, PLACE_AXIS, true);
    let mut mn = mat_identity();
    if normal_flag {
        mat_rotate_into(&mut mn, angle, PLACE_AXIS, true);
    }
    for node in nodes {
        for v in &mut node.working {
            *v = mat_transform(&mv, *v);
        }
        if normal_flag {
            for n in &mut node.normals {
                *n = mat_transform(&mn, *n);
            }
        }
    }
}

/// 放置段的域检查：格四角须在角点域内（引擎越界读处——本层按「不放置」结构化承载）。
fn cell_in_domain(ctx: &CliffBandCtx, row: i32, col: i32) -> Option<(usize, usize)> {
    if row < 0
        || col < 0
        || row as u32 >= ctx.h()
        || col as u32 >= ctx.w()
        || (row as usize + 1) >= ctx.height as usize
        || (col as usize + 1) >= ctx.width as usize
    {
        return None;
    }
    Some((row as usize, col as usize))
}

/// E 节 4：`FUN_6f742080`（H/L 码路）。`FUN_6f733040(col,row,&idx)==0`→不放置即返（None）；
/// 四角层取 min；`pos.x=f32(F8)×128.0+(Xf−98304.0)`、`pos.y=f32(Fc)×128.0+(Yf−98304.0)`、
/// `pos.z=f32(min)×128.0+DAT_6fbede6c`；随后 [`transform_entry`]。吸附由调用方以旗=1 追加。
pub fn place_hl(
    ctx: &CliffBandCtx,
    entry: &mut CliffEntry,
    normal_flag: bool,
) -> Option<Placement> {
    let (row, col) = (entry.rect[0], entry.rect[1]);
    let idx = orientation_index_at(ctx, col, row)?;
    let (row, col) = cell_in_domain(ctx, row, col)?;
    let o = &ORIENTATION_TABLE[idx];
    let corner = |dc: usize, dr: usize| record_layer(rec(ctx, row + dr, col + dc));
    let min_layer = corner(0, 1)
        .min(corner(1, 1))
        .min(corner(1, 0))
        .min(corner(0, 0));
    reset_working(&mut entry.nodes);
    let origin = rec(ctx, row, col);
    let pos = [
        o.place_x as f32 * CELL_UNITS + origin.decode_x(),
        o.place_y as f32 * CELL_UNITS + origin.decode_y(),
        min_layer as f32 * CELL_UNITS + LAYER_ADDENDUM,
    ];
    transform_entry(&mut entry.nodes, pos, PLACE_ANGLE, normal_flag);
    let placed = Placement {
        pos,
        angle: PLACE_ANGLE,
        orient: Some(idx),
        min_layer,
    };
    entry.placement = Some(placed);
    Some(placed)
}

/// E 节 4：`FUN_6f73f610`（字母码路）。矩形＝条目 `{+0,+4,+8,+0xc}`→[`rect_layer_range`]
/// （越界＝结构化拒）；`pos.x=Xf−98304.0`、`pos.y=Yf−98304.0`（**无方位偏移**）、
/// `pos.z=f32(min)×128.0+DAT_6fbede6c`；随后 [`transform_entry`]。
pub fn place_letter(
    ctx: &CliffBandCtx,
    entry: &mut CliffEntry,
    normal_flag: bool,
) -> Result<Placement, RectOutOfRange> {
    let (min_layer, _max) = rect_layer_range(ctx, entry.rect, ctx.layer_cap)?;
    let (row, col) = cell_in_domain(ctx, entry.rect[0], entry.rect[1]).ok_or(RectOutOfRange {
        col: entry.rect[1],
        row: entry.rect[0],
    })?;
    reset_working(&mut entry.nodes);
    let origin = rec(ctx, row, col);
    let pos = [
        origin.decode_x(),
        origin.decode_y(),
        min_layer as f32 * CELL_UNITS + LAYER_ADDENDUM,
    ];
    transform_entry(&mut entry.nodes, pos, PLACE_ANGLE, normal_flag);
    let placed = Placement {
        pos,
        angle: PLACE_ANGLE,
        orient: None,
        min_layer,
    };
    entry.placement = Some(placed);
    Ok(placed)
}

/// `FUN_6f73f750` 的分派：按条目 `+0x10` bit0 选放置体（H/L 码路／字母码路）。
pub fn place_by_kind(
    ctx: &CliffBandCtx,
    entry: &mut CliffEntry,
    normal_flag: bool,
) -> Result<Option<Placement>, RectOutOfRange> {
    if entry.kind.bit0() {
        Ok(place_hl(ctx, entry, normal_flag))
    } else {
        place_letter(ctx, entry, normal_flag).map(Some)
    }
}

// ── E 节 6：吸附 ──

/// `FUN_6f714520` 近角门（旗≠0 时求值）：`a=(|dx−128|>|dx|)?|dx|:|dx−128|`、`c` 同构
/// （`comiss a1,a0; ja 留 a0`——无序取 a1）；随后 `comiss 4.0,a; jbe→不吸`（`4.0≤a` 或无序
/// 都跳）⇒ snap 当且仅当 `4.0>a ∧ 4.0>c` 的有序比较。**NaN 不吸**。
pub fn near_corner_gate(dx: f32, dy: f32) -> bool {
    let pick = |d: f32| {
        let a1 = (d - CELL_UNITS).abs();
        if a1 > d.abs() {
            d.abs()
        } else {
            a1
        }
    };
    NEAR_GATE > pick(dx) && NEAR_GATE > pick(dy)
}

/// `FUN_6f714520` 回写门：`eps>|新z−旧z|` 不回写（差恰等于 ε 即回写；NaN：comiss 无序→回写）。
pub fn writeback_gate(old_z: f32, new_z: f32) -> bool {
    !(WRITEBACK_EPS > (new_z - old_z).abs())
}

/// `FUN_6f7279d0(rec, 4)`：基面＋附加层（附加层=空集形态恒 0，w43① 口径）。
pub fn corner_height_snap(rec: &CornerRecordLoad) -> f32 {
    rec.decode_z()
}

/// E 节 6：`FUN_6f72c2f0`（线性段＋法线段＝I-S 导出式）。`io={dx,dy,z}` 就地改 z；
/// 门 `−0.001≤u=dx×1/128≤1.001` 且同 v（`comiss+ja`：**NaN 不触发退出**），不过门＝不写。
/// 线性：`io.z=(((((H0−hmin)·w1·w0+hmin)+(H1−hmin)·w1·u)+((H2−hmin)·v)·w0)+((H3−hmin)·v)·u)+io.z`，
/// `hmin=min(H)`、`w1=1−v`、`w0=1−u`；H0=(col,row)、H1=(col+1,row)、H2=(col,row+1)、
/// H3=(col+1,row+1)。`snap≠0` 时法线
/// `X=(N9·v·u)+((N6·v·w0)+((N3·w1·u)+((N0·w1·w0)+0.0)))`，Y／Z 同构（下标 +1／+2），
/// `inv=1.0/F(sqrt_d(D((Y·Y+X·X)+Z·Z)))`，写回 `(X·inv,Y·inv,Z·inv)`。
/// 返回 `(过门, snap 时的法线)`。
pub fn bilinear(
    io: &mut Vec3,
    h: &[f32; 4],
    snap: bool,
    n: &[[f32; 3]; 4],
) -> (bool, Option<Vec3>) {
    let u = io[0] * INV_CELL;
    let v = io[1] * INV_CELL;
    if GATE_LO > u || u > GATE_HI || GATE_LO > v || v > GATE_HI {
        return (false, None);
    }
    let mut hmin = h[0];
    if hmin > h[1] {
        hmin = h[1];
    }
    if hmin > h[2] {
        hmin = h[2];
    }
    if hmin > h[3] {
        hmin = h[3];
    }
    let w1 = 1.0f32 - v;
    let w0 = 1.0f32 - u;
    io[2] = ((((((h[0] - hmin) * w1) * w0 + hmin) + ((h[1] - hmin) * w1) * u)
        + ((h[2] - hmin) * v) * w0)
        + ((h[3] - hmin) * v) * u)
        + io[2];
    if !snap {
        return (true, None);
    }
    let mut out = [0.0f32; 3];
    for (k, o) in out.iter_mut().enumerate() {
        let first = (n[0][k] * w1) * w0 + 0.0;
        let second = (n[1][k] * w1) * u;
        let third = (n[2][k] * v) * w0;
        let last = (n[3][k] * v) * u;
        *o = last + (third + (second + first));
    }
    let [x, y, z] = out;
    let len2 = (y * y + x * x) + (z * z);
    let inv = 1.0f32 / ((len2 as f64).sqrt() as f32);
    (true, Some([x * inv, y * inv, z * inv]))
}

/// `FUN_6f714650` 的角钳位：无符号 `v>上限` 时 `v=(v>=0)?上限:0`。
fn clamp_axis(v: i32, limit: u32) -> i32 {
    if (v as u32) > limit {
        if v >= 0 {
            limit as i32
        } else {
            0
        }
    } else {
        v
    }
}

/// 吸附计数（`out_of_range_detail` 含 f32 坐标，故不派生 `Eq`）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SnapStats {
    /// 顶点总数。
    pub vertices: u32,
    /// 近角门命中（snap=1）数。
    pub near: u32,
    /// z 回写数。
    pub written: u32,
    /// 双线性入口门不过数。
    pub gate_miss: u32,
    /// snap 顶点取到边界角占位载荷的法线数（继承未决）。
    pub boundary_payload: u32,
    /// 世界→格越界顶点数（引擎越界读处；本层不吸）。
    pub out_of_range: u32,
    /// 越界顶点明细。
    pub out_of_range_detail: Vec<SnapOutOfRange>,
}

/// E 节 6：`FUN_6f714650`——逐节点逐顶点 `FUN_6f714520`。世界→格键→`(row,col)=(key/(W+1),
/// key%(W+1))`→四角（dx／dy 钳 [0,W]／[0,H]）→高度 [`corner_height_snap`] 与法线载荷→
/// 原点 `records[(W+1)·row+col]` 解码→近角门→[`bilinear`]→[`writeback_gate`]。世界→格
/// 越界（引擎无防护）＝该顶点不吸、计入 [`SnapStats::out_of_range`]。
pub fn snap_entry(ctx: &CliffBandCtx, entry: &mut CliffEntry, flag: bool) -> SnapStats {
    let mut st = SnapStats::default();
    let width = ctx.width as usize;
    for (ni, node) in entry.nodes.iter_mut().enumerate() {
        for i in 0..node.working.len() {
            st.vertices += 1;
            let (x, y) = (node.working[i][0], node.working[i][1]);
            let Some((row, col)) = world_to_cell(ctx, x, y)
                .filter(|&key| (key as usize) < ctx.records.len())
                .map(|key| (key as usize / width, key as usize % width))
            else {
                st.out_of_range += 1;
                st.out_of_range_detail.push(SnapOutOfRange {
                    node: ni,
                    vertex: i,
                    xy: (x, y),
                });
                continue;
            };
            let mut heights = [0.0f32; 4];
            let mut loads = [[0.0f32; 3]; 4];
            for k in 0..4 {
                let cc = clamp_axis(col as i32 + CORNER_DX[k], ctx.w());
                let rr = clamp_axis(row as i32 + CORNER_DY[k], ctx.h());
                heights[k] = corner_height_snap(rec(ctx, rr as usize, cc as usize));
                loads[k] = *payload(ctx, rr as usize, cc as usize);
            }
            let origin = record_origin(rec(ctx, row, col));
            let mut io = [x - origin[0], y - origin[1], node.working[i][2]];
            let snap = flag && near_corner_gate(io[0], io[1]);
            let (gate, blended) = bilinear(&mut io, &heights, snap, &loads);
            if !gate {
                st.gate_miss += 1;
            }
            if snap {
                st.near += 1;
            }
            let mut flags = SnapFlags::NONE;
            if writeback_gate(node.working[i][2], io[2]) {
                node.working[i][2] = io[2];
                st.written += 1;
                flags = flags | SnapFlags::WRITTEN;
            }
            if let Some(normal) = blended {
                if loads.iter().any(|p| *p == [0.0; 3]) {
                    flags = flags | SnapFlags::PENDING_NORMAL;
                    st.boundary_payload += 1;
                }
                node.normals[i] = normal;
            }
            let sticky = entry.snap_flags[ni][i];
            if sticky.pending_normal() {
                flags = flags | SnapFlags::PENDING_NORMAL;
            }
            entry.snap_flags[ni][i] = flags;
        }
    }
    st
}

// ── E 节 8（条目生成末段）：类型纹理 ──

/// `FUN_6f725bc0` 的记录（`ctx+0x134[类型号×0x150]+4` 惰建槽）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeTexture {
    /// 纹理键（`FUN_6f6fe6d0` 命中＝Resolved；返 0＝缺省纯色桶）。
    pub key: TextureKey,
    /// `FUN_6f6fe6d0` 旗标指针值 `(类型号&~0x2e)|0x11`（位命名＝`terrain_cliff_device::texture_flag_bits`）。
    pub load_flags: u32,
    /// 缺省纯色桶色 dword（`FUN_6f703460(&记录+8,2,3)`；走缺省支时有值；通道命名 `0xAARRGGBB`）。
    pub default_color: Option<u32>,
}

/// `FUN_6f725bc0` 的旗标实参：`(类型号 & ~0x2e) | 0x11`（类型号 0..15 域内恒 0x11）。
pub const fn type_texture_flags(type_no: u32) -> u32 {
    (type_no & !0x2e) | 0x11
}

/// 类型纹理惰建缓存（按类型号）。
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct TypeTextureCache {
    slots: BTreeMap<u32, TypeTexture>,
}

impl TypeTextureCache {
    /// `FUN_6f725bc0(类型号)`：行 +0x24 组合纹理→`FUN_6f6fe6d0(path,&flags,1,1)`（去扩展名
    /// 依次拼 `.tga`／`.blp`，E-0252 事实③）；返 0→缺省纯色桶（`FUN_6f703b80`→
    /// `FUN_6f703410` 色类 2；`记录+8=FUN_6f703460(&槽,2,3)`）。`row`=None（ref 下标无行）
    /// 直接走缺省支。
    pub fn get<S: ModelSource>(
        &mut self,
        src: &mut S,
        row: Option<&CliffTypesRow>,
        type_no: u32,
    ) -> TypeTexture {
        if let Some(t) = self.slots.get(&type_no) {
            return t.clone();
        }
        let flags = type_texture_flags(type_no);
        let hit = row.and_then(|r| resolve_texture_path(src, &r.combo_path));
        let tex = match hit {
            Some(path) => TypeTexture {
                key: TextureKey::Resolved(path),
                load_flags: flags,
                default_color: None,
            },
            None => TypeTexture {
                key: TextureKey::DefaultBucket,
                load_flags: flags,
                default_color: Some(DEFAULT_BUCKET_COLOR),
            },
        };
        self.slots.insert(type_no, tex.clone());
        tex
    }

    /// 惰建槽数。
    pub fn len(&self) -> usize {
        self.slots.len()
    }

    /// 空判定。
    pub fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    /// 全部槽（类型号升序）。
    pub fn iter(&self) -> impl Iterator<Item = (u32, &TypeTexture)> {
        self.slots.iter().map(|(k, v)| (*k, v))
    }
}

// ── 带（块→条目） ──

/// 块（`TerrainModel` 的带消费域）：块内条目数组 `+0x5c`（序＝生成序）。
#[derive(Debug, Clone, PartialEq)]
pub struct CliffBlock {
    /// 块列／行。
    pub col: u32,
    pub row: u32,
    /// 块格域 `(x0,x1,y0,y1)`（半开）。
    pub bounds: (u32, u32, u32, u32),
    /// 条目。
    pub entries: Vec<CliffEntry>,
    /// 块 +0x4c 脏位字（bit0=重放置；bit15=整体重建支）。
    pub dirty: u16,
    /// 块 +0x4e 门字节（bit1=`FUN_6f721a50` 入口门；首建支 `FUN_6f717820` 结尾置位）。
    pub gate: u8,
}

/// 带构建计数。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct BandStats {
    /// H/L 码路条目数。
    pub hl: u32,
    /// 字母码路条目数。
    pub letter: u32,
    /// 节点总数。
    pub nodes: u32,
    /// 顶点总数。
    pub vertices: u32,
    /// 有条目的块数。
    pub blocks_with_entries: u32,
    /// 近角门命中数。
    pub near: u32,
    /// z 回写数。
    pub written: u32,
    /// 双线性入口门不过数。
    pub gate_miss: u32,
    /// 世界→格越界顶点数。
    pub out_of_range: u32,
    /// 边界角占位法线数（继承未决）。
    pub boundary_payload: u32,
    /// 类型纹理 `Resolved` 槽数。
    pub type_resolved: usize,
    /// 类型纹理缺省桶槽数。
    pub type_defaulted: usize,
}

/// 带构建的结构化拒／继承未决清单。
#[derive(Debug, Clone, PartialEq)]
pub enum BandIssue {
    /// 池内无模型（装载失败＝空节点链条目）。
    ModelUnavailable {
        /// 条目序。
        entry: usize,
        /// 请求名。
        name: String,
    },
    /// 装配结构化拒（空节点链条目）。
    AssembleRejected {
        /// 条目序。
        entry: usize,
        /// 请求名。
        name: String,
        /// 拒因。
        reason: String,
    },
    /// 放置段未放置（方位表不中，或格域越界）。
    Unplaced {
        /// 条目序。
        entry: usize,
        /// 格。
        cell: (u32, u32),
    },
    /// 字母码路矩形层号越界（引擎越界读处）。
    RectOutOfRange {
        /// 条目序。
        entry: usize,
        /// 出界格。
        col: i32,
        /// 出界格。
        row: i32,
    },
    /// 吸附顶点世界→格越界（引擎越界读处）。
    SnapOutOfRange {
        /// 条目序。
        entry: usize,
        /// 节点下标。
        node: usize,
        /// 顶点下标。
        vertex: usize,
    },
    /// 吸附法线取到边界角占位载荷（继承未决：E-0298 六期 T 边界支）。
    BoundaryPayload {
        /// 条目序。
        entry: usize,
        /// 节点下标。
        node: usize,
        /// 顶点下标。
        vertex: usize,
    },
}

/// 全带：块（行主序、仅有条目的块）＋计数＋结构化拒＋类型纹理缓存。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CliffBand {
    /// 块。
    pub blocks: Vec<CliffBlock>,
    /// 计数。
    pub stats: BandStats,
    /// 结构化拒／继承未决。
    pub issues: Vec<BandIssue>,
    /// 类型纹理缓存（`FUN_6f725bc0` 惰建槽）。
    pub type_textures: TypeTextureCache,
}

impl CliffBand {
    /// 全部条目（生成序）。
    pub fn entries(&self) -> impl Iterator<Item = &CliffEntry> {
        self.blocks.iter().flat_map(|b| b.entries.iter())
    }
}

/// 条目生成→放置→变换→吸附→类型纹理替换的编排（`FUN_6f715ff0` 块序；装载态旗=1）。
///
/// 每请求：池条目→`FUN_6f749c10` 装配的新节点链（`FUN_6f748ed0` 搬入）→字段段→放置体
/// （旗=1，含变换与吸附）→`FUN_6f725bc0(类型号)`→`FUN_6f748380(条目,纹理,0xb)`。
/// `after_transform` 在变换后、吸附前以 `(条目序, &条目)` 调用（验证观察器；生产传 `|_, _|`）。
/// 块＝行主序、仅含有条目的块（工程绑定，同地面带）；块界＝`FUN_6f725030`。
pub fn build_cliff_band_observed<S: ModelSource>(
    ctx: &CliffBandCtx,
    scan: &crate::render::terrain_model_load::RequestScan,
    pool: &ModelPool,
    refs: &[&CliffTypesRow],
    src: &mut S,
    mut after_transform: impl FnMut(usize, &CliffEntry),
) -> CliffBand {
    let mut band = CliffBand::default();
    let mut ei = 0usize;
    for request in &scan.requests {
        let (x, y) = match request {
            ModelRequest::Cliff { x, y, .. } | ModelRequest::Ramp { x, y, .. } => (*x, *y),
        };
        let (bc, br) = (x / BLOCK_CELLS, y / BLOCK_CELLS);
        if band
            .blocks
            .last()
            .map_or(true, |b| b.col != bc || b.row != br)
        {
            band.blocks.push(CliffBlock {
                col: bc,
                row: br,
                bounds: block_bounds(ctx.width, ctx.height, bc, br),
                entries: Vec::new(),
                // 首建支（0x8000→…→FUN_6f717820）完成态：+0x4c=0、+0x4e|=2（增补三 J5）。
                dirty: 0,
                gate: 2,
            });
        }
        let name = request.name().to_string();
        // FUN_6f748610→池→FUN_6f749c10：每请求新节点链。
        let mut nodes = Vec::new();
        match pool.get(request.name()).and_then(|e| e.model()) {
            Some(model) => match assemble(model, request.name()) {
                Ok(cliff) => nodes = cliff.nodes,
                Err(e) => band.issues.push(BandIssue::AssembleRejected {
                    entry: ei,
                    name: name.clone(),
                    reason: e.to_string(),
                }),
            },
            None => band.issues.push(BandIssue::ModelUnavailable {
                entry: ei,
                name: name.clone(),
            }),
        }
        let mut entry = match request {
            ModelRequest::Cliff {
                variant, orient, ..
            } => CliffEntry::new_hl(x, y, *orient, *variant, &name, nodes),
            ModelRequest::Ramp { tile, .. } => CliffEntry::new_letter(x, y, *tile, &name, nodes),
        };
        match place_by_kind(ctx, &mut entry, true) {
            Ok(Some(_)) => {}
            Ok(None) => band.issues.push(BandIssue::Unplaced {
                entry: ei,
                cell: (x, y),
            }),
            Err(e) => band.issues.push(BandIssue::RectOutOfRange {
                entry: ei,
                col: e.col,
                row: e.row,
            }),
        }
        after_transform(ei, &entry);
        let st = snap_entry(ctx, &mut entry, true);
        for o in st.out_of_range_detail {
            band.issues.push(BandIssue::SnapOutOfRange {
                entry: ei,
                node: o.node,
                vertex: o.vertex,
            });
        }
        // FUN_6f725bc0(类型号)→FUN_6f748380(条目, 纹理, 0xb)。
        let tex = band.type_textures.get(
            src,
            refs.get(entry.type_no as usize).copied(),
            entry.type_no,
        );
        for node in &mut entry.nodes {
            for slot in &mut node.textures {
                if slot.replaceable_id == REPLACEABLE_CLIFF {
                    slot.key = tex.key.clone();
                }
            }
        }
        let stats = &mut band.stats;
        if entry.kind == EntryKind::Hl {
            stats.hl += 1;
        } else {
            stats.letter += 1;
        }
        stats.nodes += entry.nodes.len() as u32;
        stats.vertices += st.vertices;
        stats.near += st.near;
        stats.written += st.written;
        stats.gate_miss += st.gate_miss;
        stats.out_of_range += st.out_of_range;
        stats.boundary_payload += st.boundary_payload;
        for (ni, flags) in entry.snap_flags.iter().enumerate() {
            for (vi, f) in flags.iter().enumerate() {
                if f.pending_normal() {
                    band.issues.push(BandIssue::BoundaryPayload {
                        entry: ei,
                        node: ni,
                        vertex: vi,
                    });
                }
            }
        }
        band.blocks.last_mut().expect("块已建").entries.push(entry);
        ei += 1;
    }
    // 类型纹理按惰建槽（类型号）计数——与条目数无关。
    band.stats.type_resolved = band
        .type_textures
        .iter()
        .filter(|(_, t)| matches!(t.key, TextureKey::Resolved(_)))
        .count();
    band.stats.type_defaulted = band.type_textures.len() - band.stats.type_resolved;
    band.stats.blocks_with_entries = band.blocks.len() as u32;
    band
}

/// [`build_cliff_band_observed`] 的无观察器形。
pub fn build_cliff_band<S: ModelSource>(
    ctx: &CliffBandCtx,
    scan: &crate::render::terrain_model_load::RequestScan,
    pool: &ModelPool,
    refs: &[&CliffTypesRow],
    src: &mut S,
) -> CliffBand {
    build_cliff_band_observed(ctx, scan, pool, refs, src, |_, _| {})
}

// ── E 节 7：重放置 ──

/// `FUN_6f741770` 的数据段：块格矩形 `(x0,x1,y0,y1)`（半开）覆盖的角点 `[x0..=x1]×[y0..=y1]`
/// 法线重算（`FUN_6f73cd30`→`FUN_6f71f570`；装载尾部刷新环的矩形形，边界角跳过）。返回
/// 重算角数。级联上传段 `FUN_6f740ac0(块,1)`＝设备侧，不在本函数内。
/// 矩形实参为显式输入（`FUN_6f741770` 本体未在增补八；增补三 J5 为伪码级读法）。
pub fn refresh_block_normals(
    records: &[CornerRecordLoad],
    width: usize,
    height: usize,
    layer_cap: u8,
    normals: &mut [Vec3],
    rect: (u32, u32, u32, u32),
) -> usize {
    let z_full = full_z_pass(records, width, layer_cap);
    let at = |c: usize, r: usize| r * width + c;
    let mut n = 0usize;
    for y in rect.2..=rect.3 {
        for x in rect.0..=rect.1 {
            let (c, r) = (x as usize, y as usize);
            if c == 0 || r == 0 || c + 1 >= width || r + 1 >= height {
                continue;
            }
            normals[at(c, r)] = corner_normal(
                records,
                at(c, r),
                at(c - 1, r),
                at(c + 1, r),
                at(c, r + 1),
                at(c, r - 1),
                &z_full,
            );
            n += 1;
        }
    }
    n
}

/// `FUN_6f73f750` 的环：逐条目按 `+0x10` bit0 选放置体、旗=0（位置自 `+0x34` 重置、重变换、
/// 重吸附；法线不动）。尾调的后处理 `FUN_6f73f580(this,块)`：`ctx+0x150≡0` ⇒ 不上传
/// （`terrain_cliff_shadow::ReplaceUpload::Off`；审计 `replace-upload=off`）。
/// 返回重放置条目数。
pub fn replace_block(
    ctx: &CliffBandCtx,
    entries: &mut [CliffEntry],
) -> Result<u32, RectOutOfRange> {
    let mut n = 0u32;
    for entry in entries {
        place_by_kind(ctx, entry, false)?;
        snap_entry(ctx, entry, false);
        n += 1;
    }
    Ok(n)
}

/// `FUN_6f721a50` bit0 支的处置结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirtyBit0 {
    /// 入口门不过（块 +0x4e bit1=0），或脏位 bit0 未置位：无动作。
    Inactive,
    /// 字 +0x4c 的 0x8000 位置位⇒整体重建支（`FUN_6f721680`／`6f717820`／`6f72f1e0`）——
    /// 另体，不在本函数域。
    FullRebuild,
    /// 前三段已落（法线流刷新→旗=0 重放置）；**本函数不清脏位**——后处理（`FUN_6f718400`→
    /// `6f7160f0`→`6f7178d0`）与清 bit0 见 `terrain_cliff_shadow::dispatch_bit0`。
    Done {
        /// 重算法线角数。
        refreshed_normals: usize,
        /// 重放置条目数。
        replaced: u32,
    },
}

/// E 节 7：`FUN_6f721a50` bit0 支——脏位 bit0 → 法线流刷新（`FUN_6f741770` 数据段）→ 按条目
/// `+0x10` bit0 选放置体（旗=0）。**段级件**：只落前三段、不清脏位；bit0 支全序（含后处理与
/// 清位）＝`terrain_cliff_shadow::dispatch_bit0`。
pub fn dispatch_dirty_bit0(
    records: &[CornerRecordLoad],
    normals: &mut [Vec3],
    width: usize,
    height: usize,
    origin: (f32, f32),
    layer_cap: u8,
    block: &mut CliffBlock,
) -> Result<DirtyBit0, DirtyDispatchError> {
    if block.gate & 2 == 0 {
        return Ok(DirtyBit0::Inactive);
    }
    if block.dirty & 0x8000 != 0 {
        return Ok(DirtyBit0::FullRebuild);
    }
    if block.dirty & 1 == 0 {
        return Ok(DirtyBit0::Inactive);
    }
    // 域维先按 ctx 口径校验（法线流刷新按块界重算，随后以同一 ctx 重放置）。
    CliffBandCtx::new(
        records,
        normals,
        width as u32,
        height as u32,
        origin,
        u32::from(layer_cap),
    )
    .map_err(DirtyDispatchError::Ctx)?;
    let refreshed = refresh_block_normals(records, width, height, layer_cap, normals, block.bounds);
    let ctx = CliffBandCtx {
        records,
        normals,
        width: width as u32,
        height: height as u32,
        origin,
        layer_cap: u32::from(layer_cap),
    };
    let replaced = replace_block(&ctx, &mut block.entries).map_err(DirtyDispatchError::Rect)?;
    Ok(DirtyBit0::Done {
        refreshed_normals: refreshed,
        replaced,
    })
}

/// bit0 支处置失败面。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirtyDispatchError {
    /// ctx 域维不符（记录／法线数≠宽×高）。
    Ctx(BandCtxError),
    /// 字母码路矩形层号越界（引擎越界读处）。
    Rect(RectOutOfRange),
}

impl fmt::Display for DirtyDispatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ctx(e) => write!(f, "重放置 ctx：{e}"),
            Self::Rect(e) => write!(f, "重放置：{e}"),
        }
    }
}

impl std::error::Error for DirtyDispatchError {}

// ── 规范串（与探针 `geom_lines` 同形；改其一定改其二） ──

/// 几何阶段。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeomStage {
    /// 变换后、吸附前（`V` 行）。
    PostTransform,
    /// 吸附后（`S` 行）。
    Final,
}

fn hxs(v: &[f32]) -> String {
    v.iter()
        .map(|x| format!("{:08x}", x.to_bits()))
        .collect::<Vec<_>>()
        .join(" ")
}

/// 单条目的几何规范行：`E <条目序> <hl|letter> <x> <y> <方位下标|-> <变体|tile> <模型名>`、
/// 逐节点 `T <节点序> <顶点数> <px py pz 角 各:08x>`、逐顶点
/// `V <节点序> <顶点序> <x y z nx ny nz 各:08x>`（变换后）或
/// `S <节点序> <顶点序> <x y z nx ny nz 各:08x> <回写 0|1>`（吸附后；法线为继承未决时
/// 三项记 `?`）。未放置条目只有 `E` 行。
pub fn entry_geom_lines(entry: &CliffEntry, ei: usize, stage: GeomStage) -> Vec<String> {
    let orient = match entry.placement.as_ref().and_then(|p| p.orient) {
        Some(o) => o.to_string(),
        None => "-".to_string(),
    };
    let mut out = vec![format!(
        "E {ei} {} {} {} {} {} {}",
        entry.kind.token(),
        entry.cell.0,
        entry.cell.1,
        orient,
        entry.type_no,
        entry.name
    )];
    let Some(placed) = &entry.placement else {
        return out;
    };
    for (ni, node) in entry.nodes.iter().enumerate() {
        out.push(format!(
            "T {ni} {} {} {}",
            node.working.len(),
            hxs(&placed.pos),
            format!("{:08x}", placed.angle.to_bits())
        ));
        for i in 0..node.working.len() {
            match stage {
                GeomStage::PostTransform => out.push(format!(
                    "V {ni} {i} {} {}",
                    hxs(&node.working[i]),
                    hxs(&node.normals[i])
                )),
                GeomStage::Final => {
                    let flags = entry
                        .snap_flags
                        .get(ni)
                        .and_then(|f| f.get(i))
                        .copied()
                        .unwrap_or(SnapFlags::NONE);
                    let normal = if flags.pending_normal() {
                        "? ? ?".to_string()
                    } else {
                        hxs(&node.normals[i])
                    };
                    out.push(format!(
                        "S {ni} {i} {} {} {}",
                        hxs(&node.working[i]),
                        normal,
                        u8::from(flags.written())
                    ));
                }
            }
        }
    }
    out
}

fn block_header(block: &CliffBlock) -> String {
    format!("B {} {}", block.col, block.row)
}

/// 全带几何规范串（行以 `\n` 连接、末尾带 `\n`）：逐块 `B <块列> <块行>`、逐条目
/// [`entry_geom_lines`]（块行主序、条目生成序）。
pub fn geom_text(band: &CliffBand, stage: GeomStage) -> String {
    let mut out = String::new();
    let mut ei = 0usize;
    for block in &band.blocks {
        out.push_str(&block_header(block));
        out.push('\n');
        for entry in &block.entries {
            for line in entry_geom_lines(entry, ei, stage) {
                out.push_str(&line);
                out.push('\n');
            }
            ei += 1;
        }
    }
    out
}

/// 以观察器在变换后收集的逐条目规范行拼全带串（[`GeomStage::PostTransform`] 形）；
/// `per_entry[k]`＝第 k 条目的行。
pub fn geom_text_from(band: &CliffBand, per_entry: &[Vec<String>]) -> String {
    let mut out = String::new();
    let mut k = 0usize;
    for block in &band.blocks {
        out.push_str(&block_header(block));
        out.push('\n');
        for _ in &block.entries {
            for line in &per_entry[k] {
                out.push_str(line);
                out.push('\n');
            }
            k += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hxs_str(v: &[f32]) -> String {
        hxs(v)
    }

    /// 地址与常量位型锚。
    #[test]
    fn anchors() {
        assert_eq!(FN_PLACE_HL, 0x6f742080);
        assert_eq!(FN_PLACE_LETTER, 0x6f73f610);
        assert_eq!(FN_TRANSFORM_ENTRY, 0x6f73e130);
        assert_eq!(FN_BILINEAR, 0x6f72c2f0);
        assert_eq!(ORIENTATION_TABLE_VA, 0x6fa58408);
        assert_eq!(PLACE_ANGLE.to_bits(), 0xbfc9_0fdb);
        assert_eq!(LAYER_ADDENDUM, -256.0);
        assert_eq!(WRITEBACK_EPS, 2.0f32.powi(-22));
        assert_eq!(type_texture_flags(0), 0x11);
        assert_eq!(type_texture_flags(7), 0x11);
        assert_eq!(type_texture_flags(0x2a), (0x2a & !0x2e) | 0x11);
        for t in 0..16u32 {
            assert_eq!(type_texture_flags(t), 0x11);
        }
        assert_eq!(EntryKind::Hl.byte(), 1);
        assert_eq!(EntryKind::Letter.byte(), 0);
        assert!(EntryKind::Hl.bit0());
        assert!(!EntryKind::Letter.bit0());
    }

    /// 放置形位型锚（I-N-2）。
    #[test]
    fn placement_form_anchor() {
        let pos = [1234.5f32, -567.25, 0.0];
        let r = mat_axis_angle(PLACE_ANGLE, PLACE_AXIS, true);
        assert_eq!(
            hxs_str(&r),
            "b33bbd2e bf800000 00000000 00000000 3f800000 b33bbd2e 00000000 00000000 \
             00000000 00000000 3f7fffff 00000000 00000000 00000000 00000000 3f800000"
        );
        let mut mv = mat_identity();
        mat_translate(&mut mv, pos);
        mat_rotate_into(&mut mv, PLACE_ANGLE, PLACE_AXIS, true);
        assert_eq!(hxs_str(&mv[12..15]), hxs_str(&pos));
        assert_eq!(
            hxs_str(&mat_transform(&mv, [0.0, 0.0, 0.0])),
            "449a5000 c40dd000 00000000"
        );
        let mut mn = mat_identity();
        mat_rotate_into(&mut mn, PLACE_ANGLE, PLACE_AXIS, true);
        assert_eq!(
            hxs_str(&mat_transform(&mn, [0.0, 0.0, 1.0])),
            "00000000 00000000 3f7fffff"
        );
    }

    /// 门与双线性样例（I-N-4）。
    #[test]
    fn gates_and_bilinear_samples() {
        assert!(near_corner_gate(1.0, 1.0));
        assert!(!near_corner_gate(4.0, 64.0));
        assert!(writeback_gate(0.0, 2.384_185_8e-07));
        assert!(!writeback_gate(0.0, 1.192_092_9e-07));
        let mut io = [32.0f32, 64.0, 5.0];
        let n = [
            [0.0, 0.0, 1.0],
            [0.1, 0.0, 0.99],
            [0.0, 0.2, 0.98],
            [-0.3, 0.3, 0.9],
        ];
        let (gate, normal) = bilinear(&mut io, &[50.0, 64.0, 40.0, 88.0], true, &n);
        assert!(gate);
        assert_eq!(io[2].to_bits(), 0x4267_0000);
        assert_eq!(hxs_str(&normal.unwrap()), "bccfcf96 3de9c988 3f7e3e5e");
        assert_eq!(cvttss2si(f32::NAN), i32::MIN);
        assert_eq!(cvttss2si(-0.5), 0);
    }

    /// cvttss2si 的整数不定值。
    #[test]
    fn cvtt_indefinite() {
        assert_eq!(cvttss2si(f32::INFINITY), i32::MIN);
        assert_eq!(cvttss2si(2147483648.0), i32::MIN);
    }
}
