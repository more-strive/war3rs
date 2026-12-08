//! 0xa0 槽回退对象注册与回退绘制设备站（CliffFallback；E-0300 增补十 B／E 节消费·W11 写码窗；
//! 增补十一 C／F.3 节消费·W13 写码窗；**增补（SPLAT-EV）A／B／C／F／G 节消费·SPLAT-W 窗**：
//! 建站全契约／索引分配体／顶点填充核／绘制流两处转录勘误采纳／常量色核；零新 REA job）。
//! 回退对象集与逐对象 GL 调用流在此落码；类号 state／fmt 表消费见
//! [`crate::render::terrain_cliff_glstate::fallback_class`]。
//!
//! # 证据契约（增补（SPLAT-EV）后改判；摘要 `evidence/summaries/splat-ev-{emu,static}.txt`）
//!
//! | 体 | 式 | 本层转录 |
//! |---|---|---|
//! | `FUN_6f737310(对象)` | 发射序（V6 位级）＝格式 `(0,3)`→顶点流→`FUN_6f704950(texobj=obj+0x4c,state,fmt)`→`FUN_6f0e3520(mode=4,count=obj+0x94,idx=obj+0x98)`→`FUN_6f0e3670`；顶点流 `ECX=顶点数[obj+0x54], EDX=位置指针[obj+0x58], 栈{0xc, 法线[obj+0x68], 0xc, 色指针, 色步长, 0,0, UV[obj+0x78], 8, 0,0}`；色分支 `[obj+0x84]==[obj+0x54]`（色数==顶点数）⇒**逐顶点色** [+0x88] stride 4，否则 `FUN_6f7261d0` **单常量色** stride 0〔勘误①②采纳——增补十 B 旧读法「pos=obj+0x54,count=obj+0x58」与「equal⇒常量色 stride4」标反，原文不改，见 [`crate::render::terrain_cliff_fallback::constant_color`]〕 | [`fallback_calls`] |
//! | `FUN_6f713250(ecx=宿主; file,&size{w,h},&origin{x,y},&pos vec3,imageType)` 建站 | ret 0x14 返槽号或 −1：①扫描既有槽取首个 bit0==0 复用，否则 count+1、容量按 2 幂（≥8、粒度 [宿主+0x2c4+0xc]）`FUN_6f734a80` 重分配、槽 ctor `FUN_6f70d8e0` 清零 0xa0；②[+0]=imageType、[+0x20/+0x24]=size、[+0x18/+0x1c]=origin、[+0x48]=0xffffffff、[+0x4c]=0、[+4]=2；③`FUN_6f73ca20` 装纹理（imageType==0 拼 Shadows 前缀），败→bit0 未置返 −1（槽立复用）；④[`index_body::build`]；⑤`FUN_6f73c910` 位置 setter（|8）；⑥flags\|=1 ⇒ **0xb（1·2·8）**（V7：旧读法「flags=0x3」勘正） | [`FallbackRegistry::create_slot`] |
//! | `FUN_6f7176c0(宿主,{槽,&size})` 索引/分配体 | subdiv／三数组零填／u16 索引行模式，恰 3 调用站（建站/克隆/尺寸 setter） | [`index_body`] |
//! | `FUN_6f740f10(宿主,槽)` 顶点填充 | 世界 128 网格吸附／法线直拷／z 链（采样→水上 max→特殊格+20→恒高支→z 表）→槽界 +0x30..+0x44→UV 式；调用站恰 2（单槽站/走查器） | [`vertex_fill`] |
//! | `FUN_6f7261d0(宿主,{&out,槽})` 常量色核 | 非影支 [槽+0x48] 直返；影支 `FUN_6f63e110` 与雾色 [宿主+0x2fc] magic 除法（edx＝调用方链携带——字节事实登记不解释） | [`constant_color`] |
//! | `FUN_6f737400(类号,子模式)` | 逐槽：`f&1` active、类号匹配、子模式 1⇒`!(f&0x200)`／2⇒`(f&0x200)`／其它不过滤、`((f&0x40)∨load∨(f&0x20))`、`f&4` | [`FallbackRegistry::iter_gate`] |
//! | `FUN_6f70c2c0` ctor | 清零 `ctx+0x2c4/+0x2c8/+0x2cc` | [`FallbackRegistry::new`] |
//! | `FUN_6f721e40(ctx,srcIdx)` 克隆追加 | 找空槽否则追加；复制源槽、克隆 `+0x4c`（`FUN_6f04f200`）、`or [slot+4],9`（V11：首建 0xb 克隆后 0xb；几何重建同内容+纹理同句柄） | [`FallbackRegistry::clone_append`]·[`FallbackRegistry::clone_slot`] |
//! | `FUN_6f721fd0(manager,casterIdx)` spawn | 由 `CGhostImage::vt[24]` `FUN_6f6bd110@0x6f6bd394` 读 `CUnit+0x2d0`（UberSplat 句柄，非 shadowIndex；W12-4）→分配 0x50 记录、复制字段、push `src_rec[+0x2c]`→`FUN_6f721e40` | [`FallbackRegistry::spawn`] |
//! | `FUN_6f736750(idx)` remove | `esi=idx*0xa0`；销毁 `+0x4c`（`FUN_6f04f1a0`）、清 bit0 | [`FallbackRegistry::remove`] |
//! | `FUN_6f73ed40` mark-all | 全槽置 bit3（0x8） | [`FallbackRegistry::mark_all`] |
//! | `FUN_6f7414b0(宿主,&视域)` 刷新走查器 | bit3 脏→`FUN_6f740f10`＋清位3；AABB/块可见/视锥→位2 本帧可视置清（raw 体伪码逐句；V8） | [`walk::refresh`] |
//! | `FUN_6f7373d0(宿主,idx)` 单槽站 | 无条件 `FUN_6f740f10` 强刷＋`FUN_6f737310` 单槽绘（S4b；帧层 21 站宿主） | [`walk::force_refresh`]＋帧带单槽站 |
//!
//! # 0xa0 槽位义表（e0300 增补 D 节；e0313 增补 A 节字段布局）
//!
//! bit0 active／bit1 可见（ctor 写 2；游戏侧 ShowImage）／bit2 本帧视锥可视（走查器独占写；
//! 绘制门 `f&4`）／bit3 脏＝重建待／bit4 恒高／bit7 逐顶点雾／bit8 Dotted（0x100）／
//! bit9·10 水上（0x200/0x400）。渲染侧字段：+0x30..+0x44 界框与 z 界、+0x50 起四个数组头
//! （位置 12B/法线 12B/UV 8B/逐顶点色 4B）＋u16 索引头 {+0x90 容,+0x94 数,+0x98 指}。
//!
//! # 0xa0 六类归属总表（增补十一 C / W12-4 勘正）
//!
//! - `class 0`（[`CLASS_SHADOW`]）：单位／装饰影（`6f76d6d0/74db30` 建，`FUN_6f737620` 绘，`state=0x9`）；
//! - `class 1`（[`CLASS_SELECTION_CIRCLE`]）：选择圈（`6f76d5f0/74da00` 建，`6f76f060` case 9 绘，`state=0x9`）；
//! - `class 2/3/5`（[`CLASS_MARKER_2`]/[`CLASS_MARKER_3`]/[`CLASS_MARKER_5`]）：地面指示／标记（`state=0xd`）；
//! - `class 4`（[`CLASS_UBERSPLAT`]）：UberSplat（`6f7290b0/74de40` 建，`FUN_6f736980@0x6f7369a7` 与 `FUN_6f7378d0` 绘，`state=0x8`；原 W11 注「地形裙」已按 W12-4 勘正）。
//!
//! # 边界（如实）
//!
//! - 槽记录按渲染侧消费域建模（类号／旗标／纹理／界框／三数组＋u16 索引头／色计数）；
//!   纹理安装与 Storm 数组原语以显式输入（装载成败、既有槽表）承载，不造替身语义。
//! - 走查器 `FUN_6f7414b0` 本体、逐顶点色体 `FUN_6f741330`、分派器 17 臂与帧层 21 站序＝
//!   SPLAT-W2 面（本窗不落）；`FUN_6f6eff30` 视锥真体、`FUN_6f714d10` 全体、纹理 wrap/clamp
//!   装载侧、运行期实值沿留（e0300 增补 J 节①–⑤）。
//! - `terrain_cliff_glstate::FallbackDraw` 的文档注记仍载增补十 B 旧读法（该文件只读），
//!   勘误采纳以本档与消费注记为准。

pub mod constant_color;
pub mod index_body;
pub mod vertex_color;
pub mod vertex_fill;
pub mod walk;

pub use constant_color::{
    FN_CONSTANT_COLOR, FN_CONSTANT_COLOR_LEA_EDX_VA, FN_MAGIC_MUL, HOST_SHADOW_IMAGE_COLOR_OFFSET,
    SHADOW_IMAGE_COLOR_LOCAL,
};
pub use index_body::{FN_INDEX_BODY, INDEX_BODY_STATIONS, SUBDIV_COEF};
pub use vertex_color::FN_VERTEX_COLOR;
pub use vertex_fill::{
    FN_VERTEX_FILL, GRID_COEF, GRID_STEP, SPECIAL_Z, VERTEX_FILL_STATIONS, WATER_BITS_BASE,
    WATER_BITS_MASK, WATER_LIFT, WATER_SUB, Z_TABLE, Z_TABLE_ADDR,
};
pub use walk::{
    block_no, force_refresh, force_refresh_station21, refresh, AoeTargetIndicator,
    ForceRefreshBoundaryError, AOE_CURSOR_Z_OFFSET, AOE_INDICATOR_CALLERS, BUILD_GHOST_CALLERS,
    CURSOR_TRACK_CALLERS, FN_AABB_OVERLAP, FN_AOE_INDICATOR_SET, FN_BLOCK_NO, FN_BUILD_GHOST_SET,
    FN_CURSOR_TRACK, FN_FRUSTUM, FN_SINGLE_HANDLER, FN_SINGLE_SHELL, FN_SINGLE_SLOT_STATION,
    FN_VIEWPORT_ENTER, FN_VIEWPORT_LEAVE, FN_WALKER, WALKER_ONLY_CALLER,
    WORLD_FRAME_AOE_SLOT_OFFSET, WORLD_FRAME_BUILD_GHOST_OFFSET,
    WORLD_FRAME_CURSOR_IN_VIEWPORT_OFFSET,
};

use crate::render::terrain_cliff_device::{DeviceCall, VertexFormat, VertexStream};
use crate::render::terrain_cliff_glstate::{
    fallback_class, FALLBACK_BLEND_MODE, FALLBACK_DRAW_MODE,
};
use crate::render::terrain_cliff_model::TextureKey;
use crate::render::terrain_cliff_shadow::fallback_gate;

pub use crate::render::terrain_cliff_shadow::{FN_FALLBACK, FN_FALLBACK_DRAW};

// ── 地址锚 ──

/// `FUN_6f713250`（建站；增补（SPLAT-EV）A 节全契约，恰 8 E8 站）。
pub const FN_CREATE_SLOT: u32 = 0x6f71_3250;
/// `FUN_6f65a0f0`（`CUnit+0x2d0` 赋 UberSplat 句柄；全库 3 调用方）。
pub const FN_UNIT_ASSIGN_UBERSPLAT: u32 = 0x6f65_a0f0;
/// `FUN_6f7290b0`（`push classId=4` 调 `FUN_6f713250` 并写 `ubersplat_rec[+0x2c]`）。
pub const FN_UBERSPLAT_CREATE: u32 = 0x6f72_90b0;
/// `FUN_6f6bd110`（`CGhostImage::vt[24]`，0x6f6bd394 克隆消费链宿主）。
pub const FN_GHOST_CLONE_VT24: u32 = 0x6f6b_d110;
/// `FUN_6f70c2c0`（槽表 ctor：清零 2c4／2c8／2cc）。
pub const FN_REGISTRY_CTOR: u32 = 0x6f70_c2c0;
/// `FUN_6f721540`（槽表 dtor）。
pub const FN_REGISTRY_DTOR: u32 = 0x6f72_1540;
/// `FUN_6f721e40`（克隆追加）。
pub const FN_CLONE_APPEND: u32 = 0x6f72_1e40;
/// `FUN_6f721fd0`（spawn：施法者槽→克隆追加）。
pub const FN_SPAWN: u32 = 0x6f72_1fd0;
/// `FUN_6f734a80`（追加槽）。
pub const FN_APPEND_SLOT: u32 = 0x6f73_4a80;
/// `FUN_6f70d8e0`（槽元素 ctor）。
pub const FN_SLOT_ELEM_CTOR: u32 = 0x6f70_d8e0;
/// `FUN_6f736750`（remove 槽）。
pub const FN_REMOVE_SLOT: u32 = 0x6f73_6750;
/// `FUN_6f73ed40`（mark-all）。
pub const FN_MARK_ALL: u32 = 0x6f73_ed40;
/// `FUN_6f04f200`（纹理对象克隆）。
pub const FN_TEXTURE_CLONE: u32 = 0x6f04_f200;
/// `FUN_6f04f1a0`（纹理对象销毁）。
pub const FN_TEXTURE_DESTROY: u32 = 0x6f04_f1a0;
/// `FUN_6f73ca20`（纹理安装：imageType==0 拼 Shadows 前缀、槽表 [宿主+0x2d4] 按名查建、写
/// [槽+0x4c]；增补（SPLAT-EV）A 节③——产品以显式输入闭包承载，不造替身语义）。
pub const FN_TEXTURE_INSTALL: u32 = 0x6f73_ca20;
/// `FUN_6f73c910`（位置 setter：vec3→+0xc/+0x10/+0x14、|8；增补（SPLAT-EV）A 节⑤）。
pub const FN_POSITION_SETTER: u32 = 0x6f73_c910;
/// `FUN_6f73c7e0`（SetImageConstantHeight：旗≠0→`or [槽+4],0x10`、==0→`and ~0x10`；
/// 值→`[槽+8]`；无条件 `or [槽+4],8`；E-0313 增补 B／S8，E-0264 增补三 B 站序）。
pub const FN_CONST_HEIGHT_SETTER: u32 = 0x6f73_c7e0;
/// `FUN_6f76f520`（恒高薄壳：ECX=柄/EDX=旗/栈=值→[`FN_HANDLE_RESOLVE`]→
/// [`FN_CONST_HEIGHT_SETTER`]；E-0264 增补三 B 字节钉 0x6f6377a7/0x6f6377e8）。
pub const FN_CONST_HEIGHT_SHELL: u32 = 0x6f76_f520;
/// `FUN_6f76f540`（位置薄壳：ECX=柄/EDX=&pos→[`FN_HANDLE_RESOLVE`]→
/// [`FN_POSITION_SETTER`]；E-0264 增补三 B 字节钉 0x6f6377c7/0x6f6377f3）。
pub const FN_POSITION_SHELL: u32 = 0x6f76_f540;
/// `FUN_6f771060`（柄→宿主解析，薄壳共用；产品槽号即柄号，不设解析中间层）。
pub const FN_HANDLE_RESOLVE: u32 = 0x6f77_1060;
/// 槽色初值常量地址 `[0x6fb6a508]`（建站写 [+0x48]）。
pub const SLOT_COLOR_INIT_ADDR: u32 = 0x6fb6_a508;

/// 槽步长（字节）。
pub const SLOT_STRIDE: usize = 0xa0;
/// 槽旗 bit0：active。
pub const SLOT_ACTIVE: u32 = 1;
/// 槽旗 bit1：可见（`0x2`；建站 ctor 写 2——e0313 增补 A 节「ctor 2」；游戏侧 ShowImage）。
pub const SLOT_SHOWN: u32 = 2;
/// 槽旗 bit2（`0x4`）：本帧视锥可视（走查器独占写；绘制门 `f&4`——旧名「可见」按位义表
/// 勘正为帧可视位）。
pub const SLOT_VISIBLE: u32 = 4;
/// 槽旗 bit3：脏＝重建待（mark-all／克隆追加／位置·尺寸·原点·恒高 setter 置）。
pub const SLOT_MARKED: u32 = 8;
/// 槽旗 bit4（`0x10`）：恒高。
pub const SLOT_CONST_HEIGHT: u32 = 0x10;
/// 槽旗 `f&0x20`：回退门第三析取项之一。
pub const SLOT_GATE_20: u32 = 0x20;
/// 槽旗 `f&0x40`：回退门第三析取项之一。
pub const SLOT_GATE_40: u32 = 0x40;
/// 槽旗 bit7（`0x80`）：逐顶点雾（`FUN_6f741330` 雾乘门；SPLAT-W2 面）。
pub const SLOT_FOG: u32 = 0x80;
/// 槽旗 bit8（`0x100`）：Dotted（`FUN_6f73c830` 置清、零脏位；绘制链无读者负观察）。
pub const SLOT_DOTTED: u32 = 0x100;
/// 槽旗 bit9（`0x200`）：水上（`FUN_6f73c770`；兼子模式分流位——门序 submode 1⇒`!(f&0x200)`）。
pub const SLOT_SUB200: u32 = 0x200;
/// 槽旗 bit10（`0x400`）：水上 alpha（`FUN_6f73cbe0`；逐顶点色体 `FUN_6f741330` 门；
/// SetImageAboveWater native 第二旗的渲染侧承载，e0313 增补 B 节）。
pub const SLOT_WATER_ALPHA: u32 = 0x400;
/// 建站 `FUN_6f713250` 的终态旗标（`0xb`＝`SLOT_ACTIVE | SLOT_SHOWN | SLOT_MARKED`；
/// V7 位级——旧读法「0x3」勘正）。
pub const CREATE_FLAGS: u32 = SLOT_ACTIVE | SLOT_SHOWN | SLOT_MARKED;
/// 克隆追加 `FUN_6f721e40` 的旗标或值（`or [slot+4],9`）。
pub const CLONE_FLAGS: u32 = SLOT_ACTIVE | SLOT_MARKED;
/// 建站槽色初值 `[0x6fb6a508]`＝`0xffffffff`（[+0x48]）。
pub const SLOT_COLOR_INIT: u32 = 0xffff_ffff;

/// 0xa0 类 0：单位／装饰影（`6f76d6d0/74db30` 建，`FUN_6f737620` 绘，`state=0x9`；W12-4）。
pub const CLASS_SHADOW: u32 = 0;
/// 0xa0 类 1：选择圈（`6f76d5f0/74da00` 建，`6f76f060` case 9 绘，`state=0x9`）。
pub const CLASS_SELECTION_CIRCLE: u32 = 1;
/// 0xa0 类 2：地面指示／标记（`state=0xd`）。
pub const CLASS_MARKER_2: u32 = 2;
/// 0xa0 类 3：地面指示／标记（`state=0xd`）。
pub const CLASS_MARKER_3: u32 = 3;
/// 0xa0 类 4：UberSplat（`6f7290b0/74de40` 建，`6f736980`/`6f7378d0` 绘，`state=0x8`；W12-4）。
pub const CLASS_UBERSPLAT: u32 = 4;
/// 0xa0 类 5：地面指示／标记（`state=0xd`）。
pub const CLASS_MARKER_5: u32 = 5;

/// 槽界框与 z 界（+0x30..+0x44；走查器 AABB 交叠测试 `FUN_6f6efef0` 读 +0x30..+0x3c）。
///
/// **命名按 V3 数据定谳**：+0x38＝zmin（初 +inf）、+0x44＝zmax（初 −inf）；增补 C 节的
/// 「+0x38 zmax／+0x44 zmin」两名字与数据互换（V3：+0x38=−93＝顶点 z 最小、+0x44=83＝
/// 最大），原文不改、消费注记登记。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SplatBounds {
    /// `+0x30` 网格首格线世界 x（x_min+col0×128）。
    pub x0: f32,
    /// `+0x34` 网格首格线世界 y。
    pub y0: f32,
    /// `+0x38` 顶点 z 最小值（初 +inf）。
    pub zmin: f32,
    /// `+0x3c` x0+subdiv_x×128。
    pub x1: f32,
    /// `+0x40` y0+subdiv_y×128。
    pub y1: f32,
    /// `+0x44` 顶点 z 最大值（初 −inf）。
    pub zmax: f32,
}

/// 回退对象（0xa0 槽的渲染侧消费域；e0313 增补 A 节字段布局＋e0300 增补 D 节位义表）。
#[derive(Debug, Clone, PartialEq)]
pub struct FallbackObject {
    /// `+0` 类号（＝CreateImage imageType；`CLASS_STATE`／`CLASS_FMT` 下标）。
    pub class: u32,
    /// `+4` 旗标。
    pub flags: u32,
    /// `+8` 恒高值（`FUN_6f73c7e0` 写；填充恒高支 `pos.z + constHeight`）。
    pub const_height: f32,
    /// `+0xc..+0x14` 世界位置（`FUN_6f73c910` setter）。
    pub pos: [f32; 3],
    /// `+0x18/+0x1c` 原点（`FUN_6f73c8d0` setter）。
    pub origin_xy: [f32; 2],
    /// `+0x20/+0x24` 尺寸（`FUN_6f73c9d0` setter＋索引体重跑）。
    pub size_xy: [f32; 2],
    /// `+0x28/+0x2c` 网格细分（索引体写）。
    pub subdiv_xy: [i32; 2],
    /// `+0x30..+0x44` 界框与 z 界（填充体写）。
    pub bounds: SplatBounds,
    /// `+0x48` 常量色（`FUN_6f73c7c0` 写，零脏位；初值 0xffffffff）。
    pub color: u32,
    /// `+0x4c` 纹理对象键（`None`＝0 未装；安装成败显式输入）。
    pub texture: Option<TextureKey>,
    /// `+0x54` 顶点数（SPLAT-EV 勘误①：顶点数在 +0x54、位置指针在 +0x58——旧读法标反）。
    pub vertex_count: u32,
    /// `+0x58` 位置数组（12B/顶点；Storm SetCount 零填）。
    pub positions: Vec<[f32; 3]>,
    /// `+0x68` 法线数组（12B/顶点）。
    pub normals: Vec<[f32; 3]>,
    /// `+0x78` UV 数组（8B/顶点）。
    pub uvs: Vec<[f32; 2]>,
    /// `+0x80..+0x88` 逐顶点色计数 `+0x84`（色数组头 {+0x80 容,+0x84 数,+0x88 指}）。
    pub color_count: u32,
    /// `+0x88` 逐顶点色（4B/顶点；`FUN_6f741330` SetCount 面＝SPLAT-W2，本窗显式输入承载）。
    pub vertex_colors: Vec<u32>,
    /// `+0x94` 索引数（绘制 count）。
    pub index_count: u32,
    /// `+0x98` u16 索引。
    pub indices: Vec<u16>,
}

impl Default for FallbackObject {
    /// 槽 ctor `FUN_6f70d8e0`：清零 0xa0。
    fn default() -> Self {
        Self {
            class: 0,
            flags: 0,
            const_height: 0.0,
            pos: [0.0; 3],
            origin_xy: [0.0; 2],
            size_xy: [0.0; 2],
            subdiv_xy: [0; 2],
            bounds: SplatBounds::default(),
            color: 0,
            texture: None,
            vertex_count: 0,
            positions: Vec::new(),
            normals: Vec::new(),
            uvs: Vec::new(),
            color_count: 0,
            vertex_colors: Vec::new(),
            index_count: 0,
            indices: Vec::new(),
        }
    }
}

impl FallbackObject {
    /// bit9 子模（`(flags>>9)&1`）。
    pub const fn bit9(&self) -> u32 {
        (self.flags >> 9) & 1
    }

    /// 色分支：`[+0x84]==[+0x54]`（色数==顶点数）⇒ 逐顶点色 stride 4；否则单常量色
    /// stride 0（`FUN_6f7261d0`）——SPLAT-EV 勘误②采纳（旧读法标反）。
    pub const fn per_vertex_color(&self) -> bool {
        self.color_count == self.vertex_count
    }
}

/// 回退对象槽表（`ctx+0x2c8` count／`ctx+0x2cc` 数组；跨步 0xa0）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FallbackRegistry {
    slots: Vec<Option<FallbackObject>>,
}

/// 纹理安装显式输入（`FUN_6f73ca20` 的产品承载：`(file, image_type) → 纹理键`；
/// `None`＝装载败）。
pub type TextureInstall<'a> = dyn FnMut(&str, u32) -> Option<TextureKey> + 'a;

impl FallbackRegistry {
    /// `FUN_6f70c2c0`：空表。
    pub fn new() -> Self {
        Self::default()
    }

    /// `ctx+0x2c8`：槽数（含空槽）。
    pub fn count(&self) -> usize {
        self.slots.len()
    }

    /// 活动槽数（`f&1`）。
    pub fn active(&self) -> usize {
        self.slots
            .iter()
            .filter(|s| s.as_ref().is_some_and(|o| o.flags & SLOT_ACTIVE != 0))
            .count()
    }

    /// 取槽。
    pub fn slot(&self, idx: usize) -> Option<&FallbackObject> {
        self.slots.get(idx).and_then(|s| s.as_ref())
    }

    /// 取槽（可变；单槽站强刷 [`walk::force_refresh`] 面）。
    pub fn slot_mut(&mut self, idx: usize) -> Option<&mut FallbackObject> {
        self.slots.get_mut(idx).and_then(|s| s.as_mut())
    }

    /// 全槽可变走查序（引擎 0xa0 平面数组槽序；空槽＝bit0 无从置位＝走查器内跳过，
    /// 与 `remove` 后的 `None` 槽同语义）。
    pub fn iter_slots_mut(&mut self) -> impl Iterator<Item = &mut FallbackObject> + '_ {
        self.slots.iter_mut().filter_map(|s| s.as_mut())
    }

    /// `FUN_6f713250(ecx=宿主; file,&size,&origin,&pos,imageType)` 建站（增补（SPLAT-EV）
    /// A 节全契约；V7 位级）：扫描既有槽取首个 bit0==0 复用（复用不清余字段＝原版 ctor
    /// 不重跑，仅重写契约字段），否则追加（ctor 清零；引擎容量 2 幂≥8 粒度重分配由 `Vec`
    /// 增长显式承载，粒度常数不落行为）。时序＝写契约字段（flags=2）→装纹理（失败→bit0
    /// 未置返 `None`，槽立复用）→`|1`→索引体→位置 setter `|8` ⇒ **0xb**。
    pub fn create_slot(
        &mut self,
        image_type: u32,
        file: &str,
        size_xy: [f32; 2],
        origin_xy: [f32; 2],
        pos: [f32; 3],
        install_texture: &mut TextureInstall,
    ) -> Option<usize> {
        let idx = match self
            .slots
            .iter()
            .position(|s| s.as_ref().is_none_or(|o| o.flags & SLOT_ACTIVE == 0))
        {
            Some(i) => i,
            None => {
                self.slots.push(Some(FallbackObject::default()));
                self.slots.len() - 1
            }
        };
        let slot = self.slots[idx].get_or_insert_with(FallbackObject::default);
        // ②契约字段重写（+0／+4=2／+0x18/1c／+0x20/24／+0x48／+0x4c=0）
        slot.class = image_type;
        slot.flags = SLOT_SHOWN;
        slot.origin_xy = origin_xy;
        slot.size_xy = size_xy;
        slot.color = SLOT_COLOR_INIT;
        slot.texture = None;
        // ③装纹理（imageType==0 拼 Shadows 前缀在安装侧；败→bit0 未置返 −1）
        let key = install_texture(file, image_type)?;
        slot.texture = Some(key);
        slot.flags |= SLOT_ACTIVE; // → 0x3
        index_body::build(slot); // ④索引/分配体
        slot.pos = pos; // ⑤位置 setter（FUN_6f73c910：vec3→+0xc/+0x10/+0x14）
        slot.flags |= SLOT_MARKED; // ⑥|8 ⇒ 0xb
        Some(idx)
    }

    /// `FUN_6f73c7e0(宿主,槽号,旗,值)`（SetImageConstantHeight；E-0313 增补 B／S8）：
    /// 旗≠0→置 bit4、==0→清 bit4；值→`+8`；**无条件 `|8`**。槽空返 `false`（引擎无空槽
    /// 守卫＝直址写，产品按空槽不写）。
    pub fn set_constant_height(&mut self, idx: usize, flag: bool, value: f32) -> bool {
        match self.slot_mut(idx) {
            Some(slot) => {
                if flag {
                    slot.flags |= SLOT_CONST_HEIGHT;
                } else {
                    slot.flags &= !SLOT_CONST_HEIGHT;
                }
                slot.const_height = value;
                slot.flags |= SLOT_MARKED;
                true
            }
            None => false,
        }
    }

    /// `FUN_6f73c910(宿主,槽号,&pos)`（位置 setter；增补（SPLAT-EV）A 节⑤）：vec3→
    /// `+0xc/+0x10/+0x14`＋**无条件 `|8`**。槽空返 `false`。
    pub fn set_position(&mut self, idx: usize, pos: [f32; 3]) -> bool {
        match self.slot_mut(idx) {
            Some(slot) => {
                slot.pos = pos;
                slot.flags |= SLOT_MARKED;
                true
            }
            None => false,
        }
    }

    /// `FUN_6f721e40(ctx, srcIdx)` 按槽号克隆：复制 `src_idx` 槽、以 `cloned_texture`（`FUN_6f04f200`）
    /// 替换纹理，并 `or flags, 9`（V11：首建 0xb 克隆后 0xb）。源槽空或越界返 `None`。
    pub fn clone_slot(&mut self, src_idx: usize, cloned_texture: TextureKey) -> Option<usize> {
        let mut copy = self.slot(src_idx)?.clone();
        copy.texture = Some(cloned_texture);
        Some(self.clone_append(&copy))
    }

    /// `FUN_6f721e40(ctx,srcIdx)`：找空槽否则追加；复制源槽并 `or flags,9`（几何重建同内容
    /// ＝产品结构拷贝；V11 对拍）。
    pub fn clone_append(&mut self, src: &FallbackObject) -> usize {
        let mut copy = src.clone();
        copy.flags |= CLONE_FLAGS;
        match self.slots.iter().position(|s| s.is_none()) {
            Some(i) => {
                self.slots[i] = Some(copy);
                i
            }
            None => {
                self.slots.push(Some(copy));
                self.slots.len() - 1
            }
        }
    }

    /// `FUN_6f721fd0(manager,casterIdx)`：模板槽（`caster[+0x2c]`）→克隆追加。
    pub fn spawn(&mut self, template: &FallbackObject) -> usize {
        self.clone_append(template)
    }

    /// `FUN_6f736750(idx)`：销毁槽（纹理销毁 `FUN_6f04f1a0`）并清 bit0。
    pub fn remove(&mut self, idx: usize) -> Option<FallbackObject> {
        let slot = self.slots.get_mut(idx)?;
        let mut obj = slot.take()?;
        obj.flags &= !SLOT_ACTIVE;
        Some(obj)
    }

    /// `FUN_6f73ed40`：全槽置 bit3。
    pub fn mark_all(&mut self) {
        for slot in self.slots.iter_mut().flatten() {
            slot.flags |= SLOT_MARKED;
        }
    }

    /// `FUN_6f737400(类号,子模式)` 的槽过滤序（槽下标）。
    pub fn iter_gate(&self, class: u32, sub_mode: u32, load_flag: bool) -> Vec<usize> {
        self.slots
            .iter()
            .enumerate()
            .filter_map(|(i, s)| {
                let o = s.as_ref()?;
                fallback_gate(o.flags, sub_mode, o.class == class, load_flag).then_some(i)
            })
            .collect()
    }
}

/// `FUN_6f737310(对象)` 的调用流（V6 位级发射序）：格式 (0,3)→顶点流→
/// `bind(texobj,state,fmt)`→`draw(4,count,idx)`→结束批。色分支＝[`FallbackObject::per_vertex_color`]
/// （stride 4／常量色 stride 0，值面＝[`constant_color::constant_color`]）。类号越表或纹理
/// 未装（+0x4c==0，active 槽契约上不可达）＝`None`。
pub fn fallback_calls(obj: &FallbackObject) -> Option<Vec<DeviceCall>> {
    let class = fallback_class(obj.class, obj.bit9())?;
    let key = obj.texture.as_ref()?;
    Some(vec![
        DeviceCall::SetVertexFormat(VertexFormat::FALLBACK),
        DeviceCall::EmitVertexStream(VertexStream::fallback(
            obj.vertex_count,
            obj.per_vertex_color(),
        )),
        DeviceCall::BindTexture {
            key: key.clone(),
            state: class.state,
            blend: FALLBACK_BLEND_MODE,
        },
        DeviceCall::DrawIndexed {
            mode: FALLBACK_DRAW_MODE,
            count: obj.index_count,
        },
        DeviceCall::EndBatch,
    ])
}

/// `FUN_6f737400(类号,子模式)` 的执行序：过门槽逐对象 [`fallback_calls`]。
pub fn fallback_pass_calls(
    reg: &FallbackRegistry,
    class: u32,
    sub_mode: u32,
    load_flag: bool,
) -> Vec<(usize, Vec<DeviceCall>)> {
    reg.iter_gate(class, sub_mode, load_flag)
        .into_iter()
        .filter_map(|i| {
            let obj = reg.slot(i)?;
            Some((i, fallback_calls(obj)?))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obj(class: u32, flags: u32) -> FallbackObject {
        FallbackObject {
            class,
            flags,
            texture: Some(TextureKey::DefaultBucket),
            vertex_count: 8,
            index_count: 12,
            color_count: 8, // ==顶点数 ⇒ 逐顶点色 stride 4（勘误②）
            ..FallbackObject::default()
        }
    }

    /// 地址锚与旗标（增补（SPLAT-EV）后改判）。
    #[test]
    fn anchors() {
        assert_eq!(FN_REGISTRY_CTOR, 0x6f70c2c0);
        assert_eq!(FN_CLONE_APPEND, 0x6f721e40);
        assert_eq!(FN_SPAWN, 0x6f721fd0);
        assert_eq!(FN_REMOVE_SLOT, 0x6f736750);
        assert_eq!(FN_MARK_ALL, 0x6f73ed40);
        assert_eq!(FN_FALLBACK, 0x6f737400);
        assert_eq!(FN_FALLBACK_DRAW, 0x6f737310);
        assert_eq!(FN_CREATE_SLOT, 0x6f713250);
        assert_eq!(FN_INDEX_BODY, 0x6f7176c0);
        assert_eq!(FN_VERTEX_FILL, 0x6f740f10);
        assert_eq!(FN_CONSTANT_COLOR, 0x6f7261d0);
        assert_eq!(FN_MAGIC_MUL, 0x6f63e110);
        assert_eq!(FN_TEXTURE_INSTALL, 0x6f73ca20);
        assert_eq!(FN_POSITION_SETTER, 0x6f73c910);
        assert_eq!(FN_CONST_HEIGHT_SETTER, 0x6f73c7e0);
        assert_eq!(FN_CONST_HEIGHT_SHELL, 0x6f76f520);
        assert_eq!(FN_POSITION_SHELL, 0x6f76f540);
        assert_eq!(FN_HANDLE_RESOLVE, 0x6f771060);
        assert_eq!(Z_TABLE_ADDR, 0x6fb6a680);
        assert_eq!(SLOT_STRIDE, 0xa0);
        assert_eq!(CLONE_FLAGS, 9);
        assert_eq!(CREATE_FLAGS, 0xb);
        assert_eq!(SLOT_SHOWN, 2);
        assert_eq!(SLOT_VISIBLE, 4);
        assert_eq!(SLOT_MARKED, 8);
        assert_eq!(SLOT_CONST_HEIGHT, 0x10);
        assert_eq!(SLOT_FOG, 0x80);
        assert_eq!(SLOT_DOTTED, 0x100);
        assert_eq!(SLOT_SUB200, 0x200);
        assert_eq!(SLOT_WATER_ALPHA, 0x400);
        assert_eq!(SLOT_COLOR_INIT, 0xffff_ffff);
    }

    /// 槽生命周期：克隆追加（or 9）／移除（清 bit0）／mark-all（bit3）／spawn 模板。
    #[test]
    fn registry_lifecycle() {
        let mut reg = FallbackRegistry::new();
        let i0 = reg.clone_append(&obj(4, SLOT_VISIBLE | SLOT_ACTIVE));
        assert_eq!(i0, 0);
        assert_eq!(
            reg.slot(0).unwrap().flags,
            SLOT_VISIBLE | SLOT_ACTIVE | SLOT_MARKED
        );
        assert_eq!(reg.count(), 1);
        let i1 = reg.spawn(&obj(2, SLOT_VISIBLE));
        assert_eq!(i1, 1);
        reg.mark_all();
        assert!(reg.slot(1).unwrap().flags & SLOT_MARKED != 0);
        let gone = reg.remove(0).unwrap();
        assert_eq!(gone.flags & SLOT_ACTIVE, 0);
        assert!(reg.slot(0).is_none());
        assert_eq!(reg.count(), 2, "remove 不压表");
        let i2 = reg.clone_append(&obj(4, SLOT_VISIBLE));
        assert_eq!(i2, 0, "空槽复用");
    }

    /// 回退门过滤（类号＋子模式）与逐对象调用流（V6 发射序：格式→顶点流→绑定→绘制→结束）。
    #[test]
    fn gate_and_calls() {
        let mut reg = FallbackRegistry::new();
        reg.clone_append(&obj(4, SLOT_VISIBLE | SLOT_GATE_40 | SLOT_SUB200));
        reg.clone_append(&obj(4, SLOT_VISIBLE | SLOT_GATE_20));
        reg.clone_append(&obj(2, SLOT_VISIBLE | SLOT_GATE_40));
        assert_eq!(reg.iter_gate(4, 0, false), [0, 1]);
        assert_eq!(reg.iter_gate(4, 1, false), [1]);
        assert_eq!(reg.iter_gate(4, 2, false), [0]);
        assert_eq!(reg.iter_gate(2, 0, false), [2]);
        let pass = fallback_pass_calls(&reg, 4, 0, false);
        assert_eq!(pass.len(), 2);
        let calls = &pass[0].1;
        assert_eq!(calls.len(), 5);
        assert_eq!(
            calls[0],
            DeviceCall::SetVertexFormat(VertexFormat::FALLBACK)
        );
        // V6 位级：顶点流（第 2 站）先于纹理绑定（第 3 站）
        match &calls[1] {
            DeviceCall::EmitVertexStream(s) => {
                assert_eq!(s.count, 8);
                assert_eq!(s.color_stride, 4, "色数==顶点数 ⇒ 逐顶点 stride 4（勘误②）");
            }
            other => panic!("{other:?}"),
        }
        match &calls[2] {
            DeviceCall::BindTexture { state, blend, .. } => {
                assert_eq!(
                    (*state, *blend),
                    (0x8, 2),
                    "class 4 两行同值 0x8；bit9=1 选第二行仍 0x8"
                );
            }
            other => panic!("{other:?}"),
        }
        assert_eq!(calls[4], DeviceCall::EndBatch);
    }

    /// 常量色支：色数≠顶点数 ⇒ stride 0（`FUN_6f7261d0` 值面）。
    #[test]
    fn constant_color_stride() {
        let mut o = obj(1, SLOT_VISIBLE);
        o.vertex_count = 8;
        o.color_count = 9; // ≠顶点数 ⇒ 常量色
        let calls = fallback_calls(&o).unwrap();
        match &calls[1] {
            DeviceCall::EmitVertexStream(s) => assert_eq!(s.color_stride, 0),
            other => panic!("{other:?}"),
        }
        assert_eq!(
            constant_color::constant_color(0xff0000ff, 1, 0xff808080),
            0xff0000ff,
            "非影支原色直返（V6b）"
        );
        assert_eq!(
            constant_color::constant_color(0xff0000ff, 0, 0xff808080),
            0xff000080,
            "影支 slot.color×ShadowImageColor（D.1 勘误＋V6b/E9）"
        );
        assert_eq!(
            constant_color::constant_color(0xff804020, 0, SHADOW_IMAGE_COLOR_LOCAL),
            0xaa000000,
            "E9 语料 ShadowImageColor=0xaa000000"
        );
    }
}
