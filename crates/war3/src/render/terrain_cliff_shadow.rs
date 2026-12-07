//! 阴影投影 pass 的数据面——块级 quad 源（位置／法线 `FUN_6f740ac0`、UV／索引／节点 UV `FUN_6f718400`）、
//! 投影 pass 编排（`FUN_6f737620`→`FUN_6f737500`）、回退门（`FUN_6f737400`）、脏位分派表
//! （`FUN_6f721a50`）与重放置 bit0 支全序（E-0300 增补九 B5／B9／B10／C 节消费·w44⑧ W9 写码窗；
//! 零新 REA job）。各式以 `evidence/parsers/e0300-w44g-models.py` 的可执行式为准（增补九 K8）。
//!
//! # 证据契约（判读 asm＋真实字节执行对拍；摘要 `evidence/summaries/e0300-w44g-cliffskirt-probe.txt` B2／B3／B9）
//!
//! | 体 | 式 | 本层转录 |
//! |---|---|---|
//! | `FUN_6f725030` 块矩形 | `lo30=块+0x30<<2`、`hi30=min(lo30+4,ctx+0xb4)`；`lo34=块+0x34<<2`、`hi34=min(lo34+4,ctx+0xb8)` | [`block_rect`] |
//! | `FUN_6f725f70` 槽寻址 | `[host+0xc]+0x4c·槽号` | 只引用（消费注记七「阻塞」销案） |
//! | `FUN_6f740ac0(块,旗)` 块级 quad 位置／法线 | 块 `[0]==−1` 返；`n=(hi34−lo34)·(hi30−lo30)·4`；外环沿块 `+0x34` 轴（记录行）、内环沿块 `+0x30` 轴（记录列）、每格 4 角 `dx=(0,1,0,1)`、`dy=(0,0,1,1)`：记录 `(dy+c)·(W+1)+dx+r`；`pos.x=f32((rec0>>9)&0x7fc000\|0x47800000)−98304`、`pos.y=f32(rec0&0x7fc000\|0x47800000)−98304`、`pos.z=FUN_6f727a80(…,rec,7)`（全加成）、法线＝`rec+0x10` 三 dword 原样；旗≠0→尾调 `FUN_6f740da0(块)`（级联：逐条目 `FUN_6f740cb0`＋块自身→`FUN_6f741610`） | [`block_quad_positions`]·[`CascadeTrace`] |
//! | `FUN_6f718400(块)` UV／索引／节点 UV | `su=1/(hi30−lo30)`、`sv=1/(hi34−lo34)`；逐格（行主序）4 顶点 UV＝`(U0,V0),(U1,V0),(U0,V1),(U1,V1)`，`Ui=(i+{0,1})·su·0.9375+0.0390625`、`Vj` 同构——与位置角序 TL,TR,BL,BR **一一对应**（增补三 J6 勘正，K4）；索引（块 `+0x7c` 宿主、计数 `+0x80`、指针 `+0x84`）：非特殊格（`FUN_6f72d060==0`）追加 `{b,b+1,b+2,b+2,b+1,b+3}`、`b=4·格序号`；尾段逐条目逐节点 `u=((x−[块+0x38])·(1/512))·0.9375+0.0390625`、`v` 同构 | [`block_slot_uv`]·[`node_uv`] |
//! | `FUN_6f737620(ctx,(a,b,c))` 投影 pass 编排 | 门 `ctx+0x970&0x80 ∧ FUN_6f73de20(ctx)`；`a≠0`→逐可见块 `FUN_6f737500(块)`；`b≠0 ∧ ctx+0x970&0x100`→`FUN_6f737400(0,c)` | [`shadow_pass_plan`] |
//! | `FUN_6f737500(块)` | 块 `[0]==−1` 返；格式 (0,2)；`texobj=[[块+0x78]+8]`→`FUN_6f704970(texobj,0,2)`；`块+0x80≠0`→块级 quad 段；节点段 | [`ShadowBlockPlan`]（调用序＝[`crate::render::terrain_cliff_draw::shadow_pass_calls`]） |
//! | `FUN_6f737400(ctx,(类号,子模式))` 回退门 | 逐 0xa0 槽对象 `(f&1) ∧ 类号匹配 ∧ (子模式==1?!(f&0x200):子模式==2?(f&0x200):真) ∧ ((f&0x40) ∨ [0x6fbed448]≠0 ∨ (f&0x20)) ∧ (f&4)` | [`fallback_gate`] |
//! | 旗标字 `ctx+0x970` | 构造 `0x7d91`；位 0 可见（`FUN_6f73de20`：bit15→1 否则 bit0）、位 6 conv（`FUN_6f73de40`：bit15→0 否则 bit6）、位 7 投影 pass 门、位 8 回退门＝偏好 `unitshadows`、位 15 不可见门；位 6／7／15 无运行期可达写方 ⇒ conv≡0、投影 pass 门恒开、可见门恒真 | [`visible_gate`]·[`conv_gate`] |
//! | `FUN_6f721a50(ctx,(块))` 脏位分派 | 门 块 `+0x4e` bit1；`+0x4c&0x8000`→`6f721680`、(`[0x6fbed448]≠0`→`6f741d90`)、`6f717820`、`6f72f1e0` 后返回；bit0→`6f741770→6f73f750→6f718400→6f7160f0→6f7178d0`→清 bit0；bit2→`6f741980,6f72a230,6f742430`；bit4→`6f73ee20`；bit5→`6f7178d0`；bit1→`6f718a70`；bit6→`6f718780`；bit7→`6f7160f0` | [`dispatch_table`] |
//! | bit0 支全序 | `FUN_6f741770`〔`6f725030` 矩形→`6f73cd30` 法线刷新→`6f740ac0(块,1)`（含级联）→`6f71f370`〕→`FUN_6f73f750`〔逐条目按 `+0x10` bit0 选放置体、旗=0→尾调 `6f73f580`〕→`FUN_6f718400`→`FUN_6f7160f0`→`FUN_6f7178d0`→清 bit0；`FUN_6f73f580` 仅当 `ctx+0x150≠0` 时逐条目逐节点逐组 `FUN_6f73f430`——`ctx+0x150` 唯一置 1 途径＝控制台 `termesh`，常规路径恒 0 ⇒ **恒不上传** | [`dispatch_bit0`] |
//!
//! 三体为增量链接形尾跳 thunk（`55 8b ec 5d e9 rel32`）：`FUN_6f7424b0→6f718400`、`FUN_6f740df0→6f7160f0`、
//! `FUN_6f741b90→6f7178d0`。**投影矩阵与偏移：无**——世界→掩码贴图空间的映射全在 UV 里（块边长
//! 512＝4 tile×128，每 texel 32 单位）。
//!
//! # 边界（如实）
//!
//! - **呈现阻塞已证据级解除**（增补十 B／C）：投影 pass／回退绘制的设备状态在
//!   [`crate::render::terrain_cliff_glstate`]（六位差量门＋纹理/混合/材质站）与
//!   [`crate::render::terrain_cliff_fallback`]（0xa0 槽注册表＋回退绘制流）落站；本层只给
//!   调用序与几何／UV 数据。实际帧面合成仍归 J6 运行期（他机）。
//! - 回退类号表 `0x6fa585a0／0x6fa585d0` 内容与 `FUN_6f737310` 常量色/逐顶点色分支按增补十 B
//!   定谳，消费在 [`crate::render::terrain_cliff_glstate`]；回退门以 `class_match`／`load_flag`
//!   为显式入参。
//! - `FUN_6f7160f0`（0x94 cell 装配）与 `FUN_6f7178d0`（纯色覆盖层 mesh）内部沿在库面（地面 geoset／
//!   覆盖层），本层只记调用；bit0 以外的分派支同此。`FUN_6f73f430` 上传体备查不落（原版不可达）。
//! - 特殊格谓词 `FUN_6f72d060` 与块原点 `块+0x38/+0x3c` 按增补十 E 落码（[`special_cell`]／
//!   [`block_origin_from_records`]）；**写方**（位 3 来源、`+0x40/+0x44` z 界）未取证＝显式入参／
//!   另窗未决。谓词引擎按 (列,行) 行主序调用两遍（计控件一遍、UV／索引一遍），本层只求值一遍。
//! - 增补三 J6／`terrain_geoset::block_level_uv`（w41 R7）的「后两顶点对调」读法与 x87 扩展精度式
//!   按增补九 K4 勘正候选**只引用不重裁**——本层 [`block_slot_uv`] 以真身对拍式为准。

use crate::render::terrain_cliff_band::{
    dispatch_dirty_bit0, CliffBlock, DirtyBit0, DirtyDispatchError, Vec3,
};
use crate::render::terrain_cliff_types::{cell_is_cliff, cell_is_water_records};
use crate::render::terrain_geoset::{CORNER_DX, CORNER_DY};
use crate::render::terrain_normal::{corner_char, CornerRecordLoad};

pub use crate::render::terrain_cliff_band::{
    FN_DIRTY_DISPATCH, FN_NORMAL_REFRESH, FN_REPLACE_BLOCK,
};

// ── 地址与常量锚 ──

/// `FUN_6f725030`（块矩形→格范围 r0,c0,r1,c1）。
pub const FN_BLOCK_RECT: u32 = 0x6f72_5030;
/// `FUN_6f725f70`（槽寻址 `[host+0xc]+0x4c·槽号`；体 0x6f725f70..0x6f725f7e）。
pub const FN_SLOT_ADDRESS: u32 = 0x6f72_5f70;
/// `FUN_6f740ac0`（块级 quad 源；旗≠0→级联 `FUN_6f740da0`）。
pub const FN_BLOCK_QUAD: u32 = 0x6f74_0ac0;
/// `FUN_6f740da0`（级联：逐条目 `FUN_6f740cb0`＋块自身→`FUN_6f741610`）。
pub const FN_CASCADE: u32 = 0x6f74_0da0;
/// `FUN_6f740cb0`（级联单条目：门＝块级槽≠−1 ∧ 条目槽≠−1）。
pub const FN_SLOT_COPY: u32 = 0x6f74_0cb0;
/// `FUN_6f741610`（槽上传）。
pub const FN_SLOT_UPLOAD: u32 = 0x6f74_1610;
/// `FUN_6f718400`（块级槽 UV＋非特殊格索引＋cliff 节点 UV）。
pub const FN_SLOT_UV: u32 = 0x6f71_8400;
/// `FUN_6f72d060`（特殊格谓词：bit3 短路 → `6f72e020 ? 6f732f20 : 6f72cf30`）。
pub const FN_SPECIAL_CELL: u32 = 0x6f72_d060;
/// `FUN_6f72e020`（格四角任一角字符 ∈ `{'R','S'}`；复用 `terrain_cliff_types::cell_is_cliff`）。
pub const FN_SPECIAL_DEPTH: u32 = 0x6f72_e020;
/// `FUN_6f732f20`（斜坡四字符匹配 `0x6fa58408` 表 `+0` 或 `+4` 16 串）。
pub const FN_SPECIAL_DEPTH_TRUE: u32 = 0x6f73_2f20;
/// `FUN_6f72cf30`（4 角悬崖层差判定；增补十一 W12-3 正名，非水域判定）。
pub const FN_CLIFF_LAYER_DIFF: u32 = 0x6f72_cf30;
/// `FUN_6f72cf30` 旧名别名（语义实为 4 角悬崖层差判定，非水域；W12-3 保留兼容）。
pub const FN_WATER_CELL: u32 = FN_CLIFF_LAYER_DIFF;
/// `FUN_6f726e20`（格四字符 `[(c,r+1),(c+1,r+1),(c+1,r),(c,r)]`）。
pub const FN_CELL_CHARS4: u32 = 0x6f72_6e20;
/// `FUN_6f733040`（斜坡上半 16 串表匹配 `0x6fa58408` 偏移 `+0`）。
pub const FN_RAMP_UPPER_MATCH: u32 = 0x6f73_3040;
/// 斜坡匹配表基址 `0x6fa58408`（16 × 0x18 B，`+0` 上半 16 串 / `+4` 下半 16 串）。
pub const RAMP_TABLE_VA: u32 = 0x6fa5_8408;

/// `0x6fa58408..0x6fa58588`（跨步 `0x18`，偏移 `+0`）上半 16 串斜坡匹配表（`FUN_6f733040`）。
pub const RAMP_UPPER_16: [[u8; 4]; 16] = [
    *b"HRAA", *b"RHAA", *b"AARH", *b"AAHR", *b"AHRA", *b"ARHA", *b"HAAR", *b"RAAH", *b"HRAB",
    *b"RHBA", *b"BARH", *b"ABHR", *b"BHRA", *b"ARHB", *b"HBAR", *b"RABH",
];
/// `0x6fa5840c..0x6fa5858c`（跨步 `0x18`，偏移 `+4`）下半 16 串斜坡匹配表（`FUN_6f732f20`）。
pub const RAMP_LOWER_16: [[u8; 4]; 16] = [
    *b"RLAA", *b"LRAA", *b"AALR", *b"AARL", *b"ARLA", *b"ALRA", *b"RAAL", *b"LAAR", *b"RLAA",
    *b"LRAA", *b"AALR", *b"AARL", *b"ARLA", *b"ALRA", *b"RAAL", *b"LAAR",
];
/// `FUN_6f73de20`（地形可见门：`ctx+0x970` bit15→1，否则 bit0）。
pub const FN_VISIBLE_GATE: u32 = 0x6f73_de20;
/// `FUN_6f73de40`（conv：`ctx+0x970` bit15→0，否则 bit6）。
pub const FN_CONV_GATE: u32 = 0x6f73_de40;
/// `FUN_6f737620`（阴影投影 pass 编排 `(投影旗, 回退旗, 回退模式)`）。
pub const FN_SHADOW_PASS: u32 = 0x6f73_7620;
/// `FUN_6f737500`（块阴影投影绘制）。
pub const FN_SHADOW_BLOCK: u32 = 0x6f73_7500;
/// `FUN_6f737400`（0xa0 槽对象按类绘制＝回退）。
pub const FN_FALLBACK: u32 = 0x6f73_7400;
/// `FUN_6f737310`（回退单对象绘制：格式 (0,3)＋三角带）。
pub const FN_FALLBACK_DRAW: u32 = 0x6f73_7310;
/// `FUN_6f73cd30`（矩形法线刷新）。
pub const FN_NORMAL_RECT: u32 = 0x6f73_cd30;
/// `FUN_6f71f370`（`FUN_6f741770` 尾调；体未在增补九域内——只记调用）。
pub const FN_AFTER_QUAD: u32 = 0x6f71_f370;
/// `FUN_6f73f580`（重放置后处理：`ctx+0x150≠0` 才逐条目逐节点逐组上传）。
pub const FN_REPLACE_UPLOAD: u32 = 0x6f73_f580;
/// `FUN_6f73f430`（上传体；备查）。
pub const FN_REPLACE_UPLOAD_BODY: u32 = 0x6f73_f430;
/// `FUN_6f7424b0`（尾跳 thunk→`FUN_6f718400`）。
pub const THUNK_SLOT_UV: u32 = 0x6f74_24b0;
/// `FUN_6f740df0`（尾跳 thunk→`FUN_6f7160f0`）。
pub const THUNK_CELL_ASSEMBLY: u32 = 0x6f74_0df0;
/// `FUN_6f741b90`（尾跳 thunk→`FUN_6f7178d0`）。
pub const THUNK_OVERLAY_MESH: u32 = 0x6f74_1b90;
/// `FUN_6f7160f0`（0x94 cell 装配；内部沿在库面）。
pub const FN_CELL_ASSEMBLY: u32 = 0x6f71_60f0;
/// `FUN_6f7178d0`（纯色覆盖层 mesh；内部沿在库面）。
pub const FN_OVERLAY_MESH: u32 = 0x6f71_78d0;
/// `FUN_6f721680`（0x8000 支首体；另体）。
pub const FN_FULL_REBUILD: u32 = 0x6f72_1680;
/// `FUN_6f741d90`（0x8000 支的装载旗条件体；另体）。
pub const FN_REBUILD_LOAD: u32 = 0x6f74_1d90;
/// `FUN_6f717820`（0x8000 支首建体；另体）。
pub const FN_REBUILD_BUILD: u32 = 0x6f71_7820;
/// `FUN_6f72f1e0`（0x8000 支尾体；另体）。
pub const FN_REBUILD_TAIL: u32 = 0x6f72_f1e0;
/// `FUN_6f741980`（bit2 支：角高 nibble 重建；w44② 在库）。
pub const FN_NIBBLE_REBUILD: u32 = 0x6f74_1980;
/// `FUN_6f72a230`（bit2 支：Terrain geoset 构建体；在库）。
pub const FN_GEOSET_BUILD: u32 = 0x6f72_a230;
/// `FUN_6f742430`（bit2 支尾体；另体）。
pub const FN_GEOSET_TAIL: u32 = 0x6f74_2430;
/// `FUN_6f73ee20`（bit4 支：内联条目带；另体）。
pub const FN_INLINE_BAND: u32 = 0x6f73_ee20;
/// `FUN_6f718a70`（bit1 支；另体）。
pub const FN_DIRTY_BIT1: u32 = 0x6f71_8a70;
/// `FUN_6f718780`（bit6 支；另体）。
pub const FN_DIRTY_BIT6: u32 = 0x6f71_8780;
/// 增量链接形尾跳 thunk 的字节形 `push ebp; mov ebp,esp; pop ebp; jmp rel32`。
pub const THUNK_PROLOGUE: [u8; 5] = [0x55, 0x8b, 0xec, 0x5d, 0xe9];

/// 掩码 UV 缩放 `0x6fa59528`（`3f700000`＝0.9375）。
pub const MASK_SCALE: f32 = 0.9375;
/// 掩码 UV 偏移 `0x6fa59524`（`3d200000`＝0.0390625）。
pub const MASK_OFFSET: f32 = f32::from_bits(0x3d20_0000);
/// 块边长 512＝4 tile×128（`0x6fb6a674`／`0x6fb6a678`；每 texel 32 单位）。
pub const MASK_BLOCK_UNITS: f32 = 512.0;
/// 块原点解码减项 98304.0（`0x47c00000`；`块+0x38=+0x3c` 式）。
pub const Z_ORIGIN_BIAS: f32 = 98304.0;
/// 特殊格谓词消费的 cell 记录字节 3 的位 3（`[cell+0xc]&8`，增补十 E）。
pub const CELL_SPECIAL_BIT: u8 = 0x08;

/// 旗标字 `ctx+0x970` 的构造值（`FUN_6f70be00@0x6f70c64f`）。
pub const CTX_FLAGS_CTOR: u16 = 0x7d91;
/// 位 0：可见（`FUN_6f73de20` 的 bit15=0 支）。
pub const FLAG_VISIBLE: u16 = 0x0001;
/// 位 6：conv（`FUN_6f73de40`；运行期恒 0）。
pub const FLAG_CONV: u16 = 0x0040;
/// 位 7：投影 pass 门（构造置 1，无运行期可达写方）。
pub const FLAG_PROJECTION_PASS: u16 = 0x0080;
/// 位 8：回退门＝偏好 `unitshadows`（设置 id 0x0e）。
pub const FLAG_FALLBACK: u16 = 0x0100;
/// 位 15：不可见门（无运行期可达写方）。
pub const FLAG_INVISIBLE: u16 = 0x8000;

/// 审计值：重放置上传段 `FUN_6f73f580`（`ctx+0x150≡0` ⇒ 不上传）。
pub const AUDIT_REPLACE_UPLOAD: &str = "off";

// ── 块级 quad 源 ──

/// `FUN_6f725030(块,…)`：`(lo30, hi30, lo34, hi34)`——`lo30=块+0x30<<2`、`hi30=min(lo30+4,W)`、
/// `lo34=块+0x34<<2`、`hi34=min(lo34+4,H)`（`width_cells`／`height_cells`＝`ctx+0xb4`／`ctx+0xb8` 格数）。
pub fn block_rect(width_cells: u32, height_cells: u32, col: u32, row: u32) -> (u32, u32, u32, u32) {
    let lo30 = col << 2;
    let lo34 = row << 2;
    (
        lo30,
        (lo30 + 4).min(width_cells),
        lo34,
        (lo34 + 4).min(height_cells),
    )
}

// ── 块原点与特殊格谓词（增补十 E 消费） ──

/// 角点记录网格中的块原点格索引：`(host+0xb4+1)*(row*4)+(col*4)`——本层入参即记录网格宽
/// （`record_width=W+1`），故 `record_width*(row*4)+col*4`（`FUN_6f73d9f0`；列=`块+0x30`、
/// 行=`块+0x34`）。
pub fn block_origin_cell_index(record_width: u32, col: u32, row: u32) -> usize {
    (row as usize) * 4 * (record_width as usize) + (col as usize) * 4
}

/// `FUN_6f73d9f0` 原点解码：`x=f32((rec0>>9)&0x7fc000|0x47800000)−98304`、
/// `y=f32(rec0&0x7fc000|0x47800000)−98304`（与 [`CornerRecordLoad::decode_x`] 同窗；减项
/// [`Z_ORIGIN_BIAS`] 位型 `0x47c00000`）。
pub fn decode_block_origin(rec0: u32) -> [f32; 2] {
    [
        f32::from_bits(((rec0 >> 9) & 0x7f_c000) | 0x4780_0000) - Z_ORIGIN_BIAS,
        f32::from_bits((rec0 & 0x7f_c000) | 0x4780_0000) - Z_ORIGIN_BIAS,
    ]
}

/// 由装载记录取块原点（`块+0x38/+0x3c` 的写方体）：越界返回 `None`（原版在块界内调用，
/// 越界即输入不成立）。
pub fn block_origin_from_records(
    records: &[CornerRecordLoad],
    record_width: u32,
    col: u32,
    row: u32,
) -> Option<[f32; 2]> {
    records
        .get(block_origin_cell_index(record_width, col, row))
        .map(|rec| decode_block_origin(rec.rec0))
}

/// `FUN_6f726e20(col, row)`：格四字符 `[(col,row+1), (col+1,row+1), (col+1,row), (col,row)]`。
pub fn cell_chars4(
    records: &[CornerRecordLoad],
    width: usize,
    col: u32,
    row: u32,
    layer_cap: u8,
) -> [u8; 4] {
    let (c, r) = (col as usize, row as usize);
    [
        corner_char(records, width, c, r + 1, layer_cap),
        corner_char(records, width, c + 1, r + 1, layer_cap),
        corner_char(records, width, c + 1, r, layer_cap),
        corner_char(records, width, c, r, layer_cap),
    ]
}

/// `FUN_6f72e020(col, row)`：格四角任一 `FUN_6f726e80 ∈ {'R', 'S'}`（复用
/// `terrain_cliff_types::cell_is_cliff`）。
pub fn cell_has_ramp_corner(
    records: &[CornerRecordLoad],
    width: usize,
    col: u32,
    row: u32,
    layer_cap: u8,
) -> bool {
    cell_is_cliff(records, width, col as i32, row as i32, layer_cap)
}

/// `FUN_6f733040(col, row, out_idx)`：先门 `FUN_6f72e020`，再匹配 `0x6fa58408` 表 `+0` 偏移
/// [`RAMP_UPPER_16`]，命中返回 `Some(idx)`。
pub fn cell_ramp_upper_match(
    records: &[CornerRecordLoad],
    width: usize,
    col: u32,
    row: u32,
    layer_cap: u8,
) -> Option<usize> {
    if !cell_has_ramp_corner(records, width, col, row, layer_cap) {
        return None;
    }
    let c4 = cell_chars4(records, width, col, row, layer_cap);
    RAMP_UPPER_16.iter().position(|pat| *pat == c4)
}

/// `FUN_6f732f20(col, row)`：先门 `FUN_6f72e020`，再匹配 `0x6fa58408` 表 `+0` 偏移
/// [`RAMP_UPPER_16`] 或 `+4` 偏移 [`RAMP_LOWER_16`]。
pub fn cell_is_ramp_match(
    records: &[CornerRecordLoad],
    width: usize,
    col: u32,
    row: u32,
    layer_cap: u8,
) -> bool {
    if !cell_has_ramp_corner(records, width, col, row, layer_cap) {
        return false;
    }
    if cell_ramp_upper_match(records, width, col, row, layer_cap).is_some() {
        return true;
    }
    let c4 = cell_chars4(records, width, col, row, layer_cap);
    RAMP_LOWER_16.contains(&c4)
}

/// `FUN_6f72cf30(col, row)`：4 角悬崖层差判定（`(col,row)` 字节 `+0xa & 0xf` 层号与其余三邻角
/// 任一不等；复用 `terrain_cliff_types::cell_is_water_records`，增补十一 W12-3 正名，非水域判定）。
pub fn cell_has_layer_diff(records: &[CornerRecordLoad], width: usize, col: u32, row: u32) -> bool {
    cell_is_water_records(records, width, col as i32, row as i32)
}

/// `FUN_6f72d060(ctx, (col, row))` 特殊格谓词全四路真算（增补十一 B／F.2 消去外部三布尔占位）：
/// 1. `[cell+0xc] & 8 != 0`（`CELL_SPECIAL_BIT`）→ `true`；
/// 2. 否则 `FUN_6f72e020(col, row)` 为真 → `FUN_6f732f20(col, row)`；
/// 3. 否则 → `FUN_6f72cf30(col, row)`（4 角悬崖层差判定，非水域；W12-3）。
pub fn special_cell(
    records: &[CornerRecordLoad],
    width: usize,
    col: u32,
    row: u32,
    layer_cap: u8,
) -> bool {
    let cell = &records[row as usize * width + col as usize];
    if cell.flags12 & u16::from(CELL_SPECIAL_BIT) != 0 {
        return true;
    }
    if cell_has_ramp_corner(records, width, col, row, layer_cap) {
        cell_is_ramp_match(records, width, col, row, layer_cap)
    } else {
        cell_has_layer_diff(records, width, col, row)
    }
}

/// `FUN_6f740ac0` 的位置／法线段（旗＝0，不含级联）：外环沿块 `+0x34` 轴（记录行）、内环沿块 `+0x30`
/// 轴（记录列）、每格 4 角（`dx=(0,1,0,1)`、`dy=(0,0,1,1)`）取记录 `(dy+c)·(W+1)+dx+r`；
/// `pos.x`／`pos.y`＝`rec0` 位域解码、`pos.z`＝`FUN_6f727a80(…,rec,7)` 全加成（`z_full`＝
/// [`crate::render::terrain_normal::full_z_pass`] 产物）、法线＝`rec+0x10` 三 dword 原样。
/// `width`＝角点列数（`W+1`）。返回 `(位置, 法线)`。
pub fn block_quad_positions(
    records: &[CornerRecordLoad],
    z_full: &[f32],
    normals: &[Vec3],
    width: usize,
    rect: (u32, u32, u32, u32),
) -> (Vec<Vec3>, Vec<Vec3>) {
    let (lo30, hi30, lo34, hi34) = rect;
    let count = ((hi34 - lo34) * (hi30 - lo30) * 4) as usize;
    let mut pos = Vec::with_capacity(count);
    let mut nrm = Vec::with_capacity(count);
    for c in lo34..hi34 {
        for r in lo30..hi30 {
            for k in 0..4 {
                let idx = ((CORNER_DY[k] as u32 + c) as usize) * width
                    + CORNER_DX[k] as usize
                    + r as usize;
                let rec = &records[idx];
                pos.push([rec.decode_x(), rec.decode_y(), z_full[idx]]);
                nrm.push(normals[idx]);
            }
        }
    }
    (pos, nrm)
}

/// 块级槽的 UV 流与非特殊格索引（`FUN_6f718400` 前段）。
#[derive(Debug, Clone, PartialEq)]
pub struct BlockSlotUv {
    /// 逐格 4 顶点 UV `(U0,V0),(U1,V0),(U0,V1),(U1,V1)`（与位置角序 TL,TR,BL,BR 一一对应）。
    pub uvs: Vec<[f32; 2]>,
    /// 非特殊格六索引 `{b,b+1,b+2,b+2,b+1,b+3}`（`b=4·格序号`；块 `+0x7c` 宿主、计数＝`块+0x80`）。
    pub indices: Vec<u16>,
}

/// `FUN_6f718400` 前段：矩形＝`[lo30,hi30)×[lo34,hi34)`；`su=1/(hi30−lo30)`、`sv=1/(hi34−lo34)`；
/// 逐格（行主序）`Ui=(i+{0,1})·su·0.9375+0.0390625`、`Vj=(j+{0,1})·sv·0.9375+0.0390625`
/// （结合序：乘 su／sv、乘 0.9375、加偏移）；`is_special(列, 行)`＝`FUN_6f72d060` 谓词（显式入参）。
pub fn block_slot_uv(
    rect: (u32, u32, u32, u32),
    is_special: &dyn Fn(u32, u32) -> bool,
) -> BlockSlotUv {
    let (lo30, hi30, lo34, hi34) = rect;
    let su = 1.0f32 / (hi30 - lo30) as f32;
    let sv = 1.0f32 / (hi34 - lo34) as f32;
    let cells = ((hi34 - lo34) * (hi30 - lo30)) as usize;
    let mut uvs = Vec::with_capacity(cells * 4);
    let mut indices = Vec::with_capacity(cells * 6);
    let mut base = 0u16;
    for (j, rr) in (lo34..hi34).enumerate() {
        let v0 = (j as f32 * sv) * MASK_SCALE + MASK_OFFSET;
        let v1 = ((j as f32 + 1.0) * sv) * MASK_SCALE + MASK_OFFSET;
        for (i, cc) in (lo30..hi30).enumerate() {
            let u0 = (i as f32 * su) * MASK_SCALE + MASK_OFFSET;
            let u1 = ((i as f32 + 1.0) * su) * MASK_SCALE + MASK_OFFSET;
            uvs.push([u0, v0]);
            uvs.push([u1, v0]);
            uvs.push([u0, v1]);
            uvs.push([u1, v1]);
            if !is_special(cc, rr) {
                indices.extend_from_slice(&[
                    base,
                    base + 1,
                    base + 2,
                    base + 2,
                    base + 1,
                    base + 3,
                ]);
            }
            // 顶点基址逐格恒前进（谓词之外）。
            base += 4;
        }
    }
    BlockSlotUv { uvs, indices }
}

/// `FUN_6f718400` 尾段（cliff 节点 UV）：`u=((x−[块+0x38])·(1/512))·0.9375+0.0390625`、
/// `v=((y−[块+0x3c])·(1/512))·0.9375+0.0390625`（U 取 pos.x、V 取 pos.y）。`block_origin`＝
/// `TerrainModel+0x38/+0x3c`（写方不在库＝显式入参）。
pub fn node_uv(pos: Vec3, block_origin: [f32; 2]) -> [f32; 2] {
    let inv = 1.0f32 / MASK_BLOCK_UNITS;
    [
        ((pos[0] - block_origin[0]) * inv) * MASK_SCALE + MASK_OFFSET,
        ((pos[1] - block_origin[1]) * inv) * MASK_SCALE + MASK_OFFSET,
    ]
}

// ── 投影 pass 编排与回退门 ──

/// `FUN_6f73de20(ctx)`：可见门——`ctx+0x970` bit15 置位返 1，否则返 bit0。
pub const fn visible_gate(flags: u16) -> bool {
    if flags & FLAG_INVISIBLE != 0 {
        true
    } else {
        flags & FLAG_VISIBLE != 0
    }
}

/// `FUN_6f73de40(ctx)`：conv——`ctx+0x970` bit15 置位返 0，否则返 bit6（运行期恒 0）。
pub const fn conv_gate(flags: u16) -> bool {
    if flags & FLAG_INVISIBLE != 0 {
        false
    } else {
        flags & FLAG_CONV != 0
    }
}

/// `FUN_6f737400(ctx,(类号,子模式))` 的单对象门。`f`＝对象旗标（`+4`）、`class_match`＝类号匹配、
/// `load_flag`＝`[0x6fbed448]≠0`：`(f&1) ∧ 类号匹配 ∧ (子模式==1?!(f&0x200):子模式==2?(f&0x200):真)
/// ∧ ((f&0x40) ∨ load_flag ∨ (f&0x20)) ∧ (f&4)`。
pub const fn fallback_gate(f: u32, sub_mode: u32, class_match: bool, load_flag: bool) -> bool {
    if f & 1 == 0 || !class_match {
        return false;
    }
    if sub_mode == 1 && f & 0x200 != 0 {
        return false;
    }
    if sub_mode == 2 && f & 0x200 == 0 {
        return false;
    }
    ((f & 0x40 != 0) || load_flag || (f & 0x20 != 0)) && (f & 4 != 0)
}

/// `FUN_6f737500(块)` 的编排数据。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShadowBlockPlan {
    /// 块序（调用序）。
    pub block: usize,
    /// 块 `[0]==−1`（无块级槽）⇒ 即返，零调用。
    pub early_return: bool,
    /// `块+0x80≠0` ⇒ 块级 quad 段（发射→`draw(3,块+0x80,块+0x84)`→结束批）。
    pub quad_segment: bool,
    /// 块 `+0x80`（块级索引计数；quad 段的绘制 count）。
    pub quad_index_count: u32,
}

/// `FUN_6f737620(ctx,(a,b,c))` 的编排数据：先逐块投影、后回退。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShadowPassPlan {
    /// pass 是否执行（门 `ctx+0x970&0x80 ∧ 可见`）。
    pub runs: bool,
    /// 回退调用 `FUN_6f737400(0,c)`（`b≠0 ∧ ctx+0x970&0x100`）。
    pub fallback: Option<(u32, u32)>,
    /// 逐块（`a≠0` 时）。
    pub blocks: Vec<ShadowBlockPlan>,
}

/// `FUN_6f737620(ctx,(a,b,c))`：门 `ctx+0x970&0x80 ∧ FUN_6f73de20(ctx)`；`project`＝`a≠0`→逐可见块
/// `FUN_6f737500(块)`；`fallback_flag`＝`b≠0` ∧ `flags&0x100`→`FUN_6f737400(0,c)`（仅在 pass 执行时）。
/// `slots[i]`＝块 `+0`（块级槽号；`None`＝−1）、`quad_index_counts[i]`＝块 `+0x80`。主 pass 序以 `(1,1,0)` 调用。
pub fn shadow_pass_plan(
    flags: u16,
    project: bool,
    fallback_flag: bool,
    fallback_mode: u32,
    slots: &[Option<u32>],
    quad_index_counts: &[u32],
) -> ShadowPassPlan {
    let runs = flags & FLAG_PROJECTION_PASS != 0 && visible_gate(flags);
    // pass 不执行（门不过）⇒ 回退调用亦不发生。
    let fallback =
        (runs && fallback_flag && flags & FLAG_FALLBACK != 0).then_some((0, fallback_mode));
    let blocks = if runs && project {
        slots
            .iter()
            .enumerate()
            .map(|(i, slot)| {
                let count = quad_index_counts.get(i).copied().unwrap_or(0);
                ShadowBlockPlan {
                    block: i,
                    early_return: slot.is_none(),
                    quad_segment: slot.is_some() && count != 0,
                    quad_index_count: count,
                }
            })
            .collect()
    } else {
        Vec::new()
    };
    ShadowPassPlan {
        runs,
        fallback,
        blocks,
    }
}

// ── 脏位分派 ──

/// `FUN_6f721a50(ctx,(块))`：返回 `(调用地址序, 清位后脏位)`。`built`＝块 `+0x4e` bit1（入口门）、
/// `load_flag`＝`[0x6fbed448]≠0`。0x8000 支尾返（脏位由 `FUN_6f717820` 收尾清——本函数不改位）。
pub fn dispatch_table(dirty: u16, built: bool, load_flag: bool) -> (Vec<u32>, u16) {
    let mut seq = Vec::new();
    let mut d = dirty;
    if !built {
        return (seq, d);
    }
    if d & 0x8000 != 0 {
        seq.push(FN_FULL_REBUILD);
        if load_flag {
            seq.push(FN_REBUILD_LOAD);
        }
        seq.push(FN_REBUILD_BUILD);
        seq.push(FN_REBUILD_TAIL);
        return (seq, d);
    }
    if d & 1 != 0 {
        seq.extend_from_slice(&[
            FN_NORMAL_REFRESH,
            FN_REPLACE_BLOCK,
            FN_SLOT_UV,
            FN_CELL_ASSEMBLY,
            FN_OVERLAY_MESH,
        ]);
        d &= !1;
    }
    if d & 4 != 0 {
        seq.extend_from_slice(&[FN_NIBBLE_REBUILD, FN_GEOSET_BUILD, FN_GEOSET_TAIL]);
        d &= !4;
    }
    if d & 0x10 != 0 {
        seq.push(FN_INLINE_BAND);
        d &= !0x10;
    }
    if d & 0x20 != 0 {
        seq.push(FN_OVERLAY_MESH);
        d &= !0x20;
    }
    if d & 2 != 0 {
        seq.push(FN_DIRTY_BIT1);
        d &= !2;
    }
    if d & 0x40 != 0 {
        seq.push(FN_DIRTY_BIT6);
        d &= !0x40;
    }
    if d & 0x80 != 0 {
        seq.push(FN_CELL_ASSEMBLY);
        d &= !0x80;
    }
    (seq, d)
}

// ── 重放置 bit0 支全序（CliffReplacePost） ──

/// 重放置上传段 `FUN_6f73f580` 的处置：`ctx+0x150` 构造 0、唯一置 1 途径＝控制台 `termesh`
/// （控制台可达性未取证，I4）⇒ 常规路径**恒不上传**。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplaceUpload {
    /// `ctx+0x150≡0`：不逐条目逐节点逐组调 `FUN_6f73f430`（审计 `replace-upload=off`）。
    Off,
}

/// 级联 `FUN_6f740da0(块)` 的调用计数：逐条目 `FUN_6f740cb0(块,条目)`（倒序）＋块自身
/// `FUN_6f740cb0(块,块+0x14)`；每次的门＝块级槽≠−1 ∧ 条目槽≠−1，过门即拷位置／法线并
/// `FUN_6f741610` 上传。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CascadeTrace {
    /// 过门的 `FUN_6f740cb0` 调用数。
    pub copies: usize,
    /// 其后的 `FUN_6f741610` 上传数（＝`copies`）。
    pub uploads: usize,
}

/// bit0 支全序的产物（数据面）。
#[derive(Debug, Clone, PartialEq)]
pub struct ReplacePost {
    /// 调用地址序（`6f741770`、`6f73cd30`、`6f740ac0`、`6f71f370`、`6f73f750`、`6f73f580`、`6f718400`、
    /// `6f7160f0`、`6f7178d0`；矩形体与级联并入其调用方）。
    pub calls: Vec<u32>,
    /// 重算法线角数（`FUN_6f73cd30`）。
    pub refreshed_normals: usize,
    /// 重放置条目数（`FUN_6f73f750`）。
    pub replaced: u32,
    /// 上传段处置。
    pub upload: ReplaceUpload,
    /// 块级 quad 位置／法线（`FUN_6f740ac0(块,1)`）。
    pub quad: (Vec<Vec3>, Vec<Vec3>),
    /// 块级槽 UV／索引（`FUN_6f718400`）。
    pub slot_uv: BlockSlotUv,
    /// 逐节点阴影 UV（`FUN_6f718400` 尾段；条目序内节点序）。
    pub node_uvs: Vec<Vec<[f32; 2]>>,
    /// 级联计数。
    pub cascade: CascadeTrace,
    /// 清位后的脏位字。
    pub dirty_after: u16,
}

/// `dispatch_bit0` 的显式入参（未闭合域）。
#[derive(Clone, Copy)]
pub struct Bit0Inputs<'a> {
    /// 全加成 z（`full_z_pass` 产物；`FUN_6f740ac0` 的 `FUN_6f727a80(…,7)`）。
    pub z_full: &'a [f32],
    /// 特殊格谓词 `FUN_6f72d060(ctx,(列,行))`。
    pub is_special: &'a dyn Fn(u32, u32) -> bool,
    /// 块原点 `块+0x38/+0x3c`（节点 UV 的减项）。
    pub block_origin: [f32; 2],
    /// 块内游程条目的槽号（条目 `+0x18`；`None`＝−1）——级联的逐条目门。
    pub run_entry_slots: &'a [Option<u32>],
    /// 块内联条目的槽号（`块+0x2c`；`None`＝−1）。
    pub inline_slot: Option<u32>,
}

/// bit0 支处置结果。
#[derive(Debug, PartialEq)]
pub enum Bit0Outcome {
    /// 入口门不过或脏位 bit0 未置位：无动作。
    Inactive,
    /// `0x8000` 整体重建支（另体）。
    FullRebuild,
    /// 全序已落。
    Done(Box<ReplacePost>),
}

/// bit0 支全序（`FUN_6f721a50` bit0）：前三段复用
/// [`crate::render::terrain_cliff_band::dispatch_dirty_bit0`]（门→`6f741770`〔矩形→`6f73cd30` 法线刷新〕→
/// `6f73f750` 逐条目旗=0 重放置）；随后 `6f73f580`＝空操作（`ReplaceUpload::Off`）→`6f718400`（块级槽
/// UV／索引＋节点 UV）→`6f7160f0`→`6f7178d0`（只记调用）→清 bit0。`6f740ac0(块,1)` 的位置／法线与
/// 级联计数一并产出。
#[allow(clippy::too_many_arguments)]
pub fn dispatch_bit0(
    records: &[CornerRecordLoad],
    normals: &mut [Vec3],
    width: usize,
    height: usize,
    origin: (f32, f32),
    layer_cap: u8,
    block: &mut CliffBlock,
    inputs: Bit0Inputs<'_>,
) -> Result<Bit0Outcome, DirtyDispatchError> {
    let (refreshed_normals, replaced) =
        match dispatch_dirty_bit0(records, normals, width, height, origin, layer_cap, block)? {
            DirtyBit0::Inactive => return Ok(Bit0Outcome::Inactive),
            DirtyBit0::FullRebuild => return Ok(Bit0Outcome::FullRebuild),
            DirtyBit0::Done {
                refreshed_normals,
                replaced,
            } => (refreshed_normals, replaced),
        };
    // FUN_6f740ac0(块,1)＋FUN_6f718400(块)：同一块矩形（FUN_6f725030，格数域）。
    let rect = block_rect(
        (width - 1) as u32,
        (height - 1) as u32,
        block.col,
        block.row,
    );
    debug_assert_eq!(rect, block.bounds, "带构建的块界须为 FUN_6f725030 形");
    let quad = block_quad_positions(records, inputs.z_full, normals, width, rect);
    let slot_uv = block_slot_uv(rect, inputs.is_special);
    let node_uvs = block
        .entries
        .iter()
        .flat_map(|entry| entry.nodes.iter())
        .map(|node| {
            node.working
                .iter()
                .map(|p| node_uv(*p, inputs.block_origin))
                .collect::<Vec<_>>()
        })
        .collect();
    let copies = inputs
        .run_entry_slots
        .iter()
        .filter(|s| s.is_some())
        .count()
        + usize::from(inputs.inline_slot.is_some());
    block.dirty &= !1;
    Ok(Bit0Outcome::Done(Box::new(ReplacePost {
        calls: vec![
            FN_NORMAL_REFRESH,
            FN_NORMAL_RECT,
            FN_BLOCK_QUAD,
            FN_AFTER_QUAD,
            FN_REPLACE_BLOCK,
            FN_REPLACE_UPLOAD,
            FN_SLOT_UV,
            FN_CELL_ASSEMBLY,
            FN_OVERLAY_MESH,
        ],
        refreshed_normals,
        replaced,
        upload: ReplaceUpload::Off,
        quad,
        slot_uv,
        node_uvs,
        cascade: CascadeTrace {
            copies,
            uploads: copies,
        },
        dirty_after: block.dirty,
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 地址锚、thunk 字节形与常量位型（摘要 B3／D／F3）。
    #[test]
    fn anchors() {
        assert_eq!(FN_SLOT_ADDRESS, 0x6f725f70);
        assert_eq!(FN_BLOCK_QUAD, 0x6f740ac0);
        assert_eq!(FN_SLOT_UV, 0x6f718400);
        assert_eq!(FN_SHADOW_PASS, 0x6f737620);
        assert_eq!(FN_SHADOW_BLOCK, 0x6f737500);
        assert_eq!(FN_FALLBACK, 0x6f737400);
        assert_eq!(FN_REPLACE_UPLOAD, 0x6f73f580);
        assert_eq!(THUNK_PROLOGUE, [0x55, 0x8b, 0xec, 0x5d, 0xe9]);
        assert_eq!(
            (
                MASK_SCALE.to_bits(),
                MASK_OFFSET.to_bits(),
                MASK_BLOCK_UNITS.to_bits()
            ),
            (0x3f70_0000, 0x3d20_0000, 0x4400_0000)
        );
        assert_eq!(CTX_FLAGS_CTOR, 0x7d91);
        assert_eq!(
            (
                FLAG_VISIBLE,
                FLAG_CONV,
                FLAG_PROJECTION_PASS,
                FLAG_FALLBACK,
                FLAG_INVISIBLE
            ),
            (0x0001, 0x0040, 0x0080, 0x0100, 0x8000)
        );
        assert_eq!(AUDIT_REPLACE_UPLOAD, "off");
        assert_eq!(
            (FN_SPECIAL_DEPTH, FN_SPECIAL_DEPTH_TRUE, FN_WATER_CELL),
            (0x6f72e020, 0x6f732f20, 0x6f72cf30)
        );
        assert_eq!(Z_ORIGIN_BIAS.to_bits(), 0x47c0_0000);
        assert_eq!(CELL_SPECIAL_BIT, 0x08);
    }

    /// 块原点格索引、解码与特殊格谓词（增补十 E：索引式＋位窗＋bit3 门）。
    #[test]
    fn block_origin_and_special_cell() {
        assert_eq!(block_origin_cell_index(193, 47, 0), 188);
        assert_eq!(block_origin_cell_index(193, 1, 2), 1548);
        let rec = CornerRecordLoad {
            rec0: 0x7f00_0000,
            rec1: 0,
            byte8: 0,
            byte9: 0,
            byte10: 0,
            flags12: 0,
        };
        assert_eq!(
            decode_block_origin(rec.rec0),
            [rec.decode_x(), rec.decode_y()]
        );
        let records = [rec];
        assert_eq!(
            block_origin_from_records(&records, 1, 0, 0),
            Some([rec.decode_x(), rec.decode_y()])
        );
        assert_eq!(block_origin_from_records(&records, 1, 0, 1), None);
        // FUN_6f72d060 直连角网格：bit3 短路、层差格与平格。
        let flat = vec![
            CornerRecordLoad {
                rec0: 0x2000,
                rec1: 0,
                byte8: 0,
                byte9: 0,
                byte10: 2,
                flags12: 0,
            };
            9
        ];
        assert!(!special_cell(&flat, 3, 0, 0, 15));
        let mut with_bit3 = flat.clone();
        with_bit3[0].flags12 = u16::from(CELL_SPECIAL_BIT);
        assert!(special_cell(&with_bit3, 3, 0, 0, 15), "bit3 直真");
        let mut with_diff = flat;
        with_diff[1].byte10 = 3;
        assert!(
            special_cell(&with_diff, 3, 0, 0, 15),
            "末支 FUN_6f72cf30 4 角悬崖层差"
        );
    }

    /// 节点 UV、块矩形与回退门取点（已登记模型 `node_uv`／`fallback`／`dirty_blocks` 查询读数——
    /// 外部查询，非手算）。
    #[test]
    fn node_uv_rect_and_fallback_samples() {
        let uv = node_uv([256.0, 128.0, 0.0], [0.0, 0.0]);
        assert_eq!(
            (uv[0].to_bits(), uv[1].to_bits()),
            (0x3f02_0000, 0x3e8c_0000)
        );
        let uv = node_uv([512.0, 0.0, 0.0], [0.0, 0.0]);
        assert_eq!(
            (uv[0].to_bits(), uv[1].to_bits()),
            (0x3f7a_0000, 0x3d20_0000)
        );
        let uv = node_uv([-300.5, 4500.25, 0.0], [128.0, -512.0]);
        assert_eq!(
            (uv[0].to_bits(), uv[1].to_bits()),
            (0xbf3e_dc00, 0x4113_77e0)
        );
        assert_eq!(block_rect(192, 96, 47, 0), (188, 192, 0, 4));
        for (f, sub, load, want) in [
            (0x025u32, 0u32, false, true),
            (0x005, 0, false, false),
            (0x105, 1, false, false),
            (0x305, 1, false, false),
            (0x225, 2, false, true),
            (0x3e5, 0, false, true),
            (0x045, 0, true, true),
            (0x045, 0, false, true),
        ] {
            assert_eq!(
                fallback_gate(f, sub, true, load),
                want,
                "旗 0x{f:03x} 子模式 {sub}"
            );
        }
        assert!(!fallback_gate(0x025, 0, false, false), "类号不匹配即不画");
        // 脏位 0x001f（bit0／bit1／bit2／bit4 各支；bit3 无支故留位）：调用序与清位后脏位 0x0008。
        let (calls, after) = dispatch_table(0x001f, true, false);
        assert_eq!(
            calls,
            [
                FN_NORMAL_REFRESH,
                FN_REPLACE_BLOCK,
                FN_SLOT_UV,
                FN_CELL_ASSEMBLY,
                FN_OVERLAY_MESH,
                FN_NIBBLE_REBUILD,
                FN_GEOSET_BUILD,
                FN_GEOSET_TAIL,
                FN_INLINE_BAND,
                FN_DIRTY_BIT1
            ]
        );
        assert_eq!(after, 0x0008);
        // 0x8000 支：装载旗只决定 6f741d90 是否入序；入口门不过＝零调用、脏位不动。
        let (calls, after) = dispatch_table(0x8001, true, true);
        assert_eq!(
            calls,
            [
                FN_FULL_REBUILD,
                FN_REBUILD_LOAD,
                FN_REBUILD_BUILD,
                FN_REBUILD_TAIL
            ]
        );
        assert_eq!(after, 0x8001);
        assert_eq!(dispatch_table(0x8001, false, true), (Vec::new(), 0x8001u16));
    }
}
