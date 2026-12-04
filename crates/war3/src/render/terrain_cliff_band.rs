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

// ── 子模块注记：矩阵原语、带消费域、条目、放置、吸附、类型纹理、重放置与规范串各自成文件；地址锚、常量与带装配留根 ──
mod context;
mod entry;
mod geom_text;
mod matrix;
mod placement;
mod replace;
mod snap;
mod type_texture;

pub use context::*;
pub use entry::*;
pub use geom_text::*;
pub use matrix::*;
pub use placement::*;
pub use replace::*;
pub use snap::*;
pub use type_texture::*;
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

#[cfg(test)]
mod tests;
