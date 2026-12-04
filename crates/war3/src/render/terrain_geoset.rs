//! Terrain geoset 数据层：地面 tile 纹理游程带的构建体转录+CPU 光栅 oracle
//! （E-0300 增补三 J/K/L 消费·W3 消费刀，2026-11-23 写码窗；零新 REA job）。
//!
//! # 证据契约（消费以 E-0300 增补三 J/K 节为准，不沿用 E-0300 旧判读）
//!
//! 目标 Game.dll `e04d1716…b09d0c3a`；raw 8 份与摘要
//! `evidence/summaries/e0300-geoset-cliff.txt`（sha256 `a1b90c67…`）逐段对应：
//!
//! | 段（L 节） | 体 | 本层转录 |
//! |---|---|---|
//! | L3 逐格分层 | FUN_6f71e7e0 | [`cell_layers`] |
//! | L4 游程条目 | FUN_6f729b80→qsort FUN_6f7431c0→FUN_6f72a230 分组→FUN_6f72a590 | [`build_terrain_geoset`] |
//! | L5 块级槽 | FUN_6f72a230（分配+整矩形索引）+FUN_6f740ac0（位置/法线）+FUN_6f718400（块级 UV+块级索引） | [`block_positions`]·[`block_level_uv`] |
//! | L6 条目槽完成 | FUN_6f740cb0（拷位置/法线）→FUN_6f741610（32B/顶点交织+u16 索引） | [`SlotGeoset::upload_interleave`] |
//! | L7 地面绘制带 | FUN_6f7376e0→FUN_6f737860→FUN_6f7377b0（J7 asm） | [`GeosetEmission`]（GPU 面=`terrain_geoset_gpu`） |
//!
//! 静态表（摘要「三、静态表解码」零桥直读）：角偏移 dx/dy@0x6fa583c4/d4=
//! {0,1,0,1}/{0,0,1,1}；索引模式@0x6fa583f0={0,1,2,2,1,3}；UV 角序表@0x6fa58f28=
//! {2,3,0,1}（V 镜像序）；内缩表 U/V@0x6fb6a62c/64c={1,−1}×4。
//!
//! 合帧层序（E-0268 面②`FUN_6f736980` 四段序）：①`FUN_6f7376e0` 地面游程带→
//! ②`FUN_6f7370a0` cliff 纹理+裙边→③`FUN_6f7374a0` 纯色覆盖层→④`FUN_6f737110`；
//! 水面族=世界渲染分派器 `FUN_6f76f060` case1..3（地形之后）。本层承载①。
//!
//! # 未闭合面（结构化 Unsupported——见 [`GEOSET_UNSUPPORTED`]）
//!
//! 构建体的结构面闭合；**喂数据源多处未登记**，本层一律显式入参、不注入缺省：
//! - 角记录 `+8` 高 nibble=`FUN_6f741980` 重建（cliff/water/bit3 角→tileset
//!   记录 +0x1c=groundTile/+0x20=upperTile 槽的 4CC 经 find-or-insert 的表
//!   下标；'NOTH'→0xf0；越界/未分类角→`0xe0|低 nibble`）——**w44② 契约 2
//!   定稿落码**（[`crate::render::terrain_cliff_types::rebuild_corner_nibbles`]，
//!   E-0300 增补六 O 节；读域全装载态 ⇒ 序无关），装配源
//!   [`CornerGrid::tile_byte`] 为重建后值（`refs=[]` ⇒ 声明输入形）。
//! - 特殊格谓词 `FUN_6f72d060`={rec+0xc bit3 ∨ cliff 格∧`FUN_6f732f20` ∨
//!   ¬cliff 格∧`FUN_6f72cf30`}：bit3 运行期置位方未定位、cliff 格=`FUN_6f72e020`
//!   （角字符 R/S）依赖 `FUN_6f727010` 返回值（伪码丢失、无 asm，E-0300 M⑸）→
//!   [`GeosetBuildInput::special_cells`] 为输入；水格支 [`cell_is_water`] 闭合。
//! - tile 表 `+0xc` 变体旗：比较式=FUN_6f713e90 asm 钉 **`(out_EDX >
//!   out_stack)` 有符号**（FUN_6f6fe930 两出参互比——增补五 X 勘误
//!   E-0268 b「出参<param_1」读法）——布尔面已落码（[`tile_variant_flag`]，
//!   w43①）；**出参数值命名沿留**（=装载对象 +0x18/+0x20，宽/高假说）→
//!   调用方按语料形态（tile 纹理 512×256 宽>高⇒旗=true，推断标注）供给。
//!   `tileset_flag==0` 字母路径表内容（FUN_6f72f640→FUN_6f6d1860/6f6d18d0
//!   同首字母行收集序）+FUN_6f722f80 自动判选+FUN_6f73d020 重映射环对合
//!   已落码（w43① 契约 3，`terrain_geoset_source::tile_table_ids`）。
//! - UV 参数 `P=0x40>>(ctx+0x960&0x1f)`，ctx+0x960=`FUN_6f0e4f00()`（体不在档）
//!   → [`GeosetBuildInput::uv_shift`] 为输入。能力位 `cap=DAT_6fbedf20/28` 在内缩表
//!   `{1,−1}`×4 下**对 UV 无影响**（索引 `c+(2·cap+(P==0x40))·2` 恒偶偏移，
//!   取值仅随 c 奇偶）——不设入参。
//! - fmt=0/2 应用侧语义（`FUN_6f0e34b0/6f0e3710` 混合方程）未证 → 混合档
//!   [`GeosetBlendPlan`] 由调用方显式声明（同 `TerrainLayerPlan` 口径）。
//! - conv≠0 索引转换支（`FUN_6f705120` ECX=3）、`DAT_6fb6a624≠0` 清单走查支、
//!   内联条目带（`FUN_6f73ee20`，ctx+0x970&0x400）不实现。
//! - cliff 带（H/L 码路）／字母码路带：装载链与装配体（`terrain_model_load`/
//!   `terrain_cliff_model`，w44④）＋放置·变换·吸附（`terrain_cliff_band`）＋设备调用
//!   边界上的发射序（`terrain_cliff_draw`，w44⑥；E-0300 增补八 E 节）＋设备层调用边界与类型
//!   纹理旗标（`terrain_cliff_device`）＋掩码贴图数据面与块级 quad 源（`terrain_fog_lut`／
//!   `terrain_fog_mask`／`terrain_cliff_shadow`，w44⑧；E-0300 增补九 F 节）已落；余=注册表
//!   `ShadowProjection`（静态 GL 站已落码闭合、残余仅 J6 他机像素）；带不入呈现。
//!   层环（`FUN_6f737960`）水体主体＝每块网格几何／深度色 LUT／帧动画／岸波门／绘制提交全链已落
//!   （`terrain_water_table`＋`terrain_water_geom`，w44⑫／w44⑭；E-0300 增补十一／十二）——
//!   `LayerRingBand` 销案；岸波 MDX 精灵子系统归精灵呈现面（留注边界）。
//!
//! 工程绑定（显式声明，不冒充原版）：块枚举序=行主序（可见块表 ctx+0x114
//! 逐帧序=运行期态）；槽号=构建序（首建形；重建期空闲表复用序不建模）；
//! 4×4 窗内越界格（`x≥cols−1 ∨ y≥rows−1`，仅非 4 整除格网出现）不入收集
//! （引擎越界读未证）；CellInfo 纹理序键=tile 表下标（引擎=纹理对象指针序）。
//!
//! CPU 光栅 oracle（[`geoset_opaque_oracle`]）：顶视正交、y 向下、一格 k 像素
//! （[`GeosetRasterView`]），左上填充规则；NEAREST 纹素选择。**仅对
//! fmt0/fmt2 均声明 Opaque 的计划成立**（α 档像素值=设备读回面）；LINEAR
//! 生产采样器（E-0252 ③）的逐像素插值不做 CPU 模拟。

use crate::render::device::BlendModeE0234;
use crate::render::terrain_art::TerrainTexturePayload;

// ── 子模块注记：纯函数转录与 CellInfo、构建体、CPU 光栅 oracle 各自成文件；地址锚、Unsupported 注册表与输入域留根 ──
mod build;
mod pure_fns;
mod raster_oracle;

pub use build::*;
pub use pure_fns::*;
pub use raster_oracle::*;
// ── 地址锚（E-0300 增补三；E-0268 面①②） ──

/// FUN_6f72a230（Terrain geoset 构建体；引擎调试串 "Terrain geoset cache"）。
pub const FN_GEOSET_BUILD: u32 = 0x6f72_a230;
/// FUN_6f72a590（游程条目填充：线性序/索引/UV）。
pub const FN_RUN_FILL: u32 = 0x6f72_a590;
/// FUN_6f729b80（4×4 窗 CellInfo 收集）。
pub const FN_CELL_COLLECT: u32 = 0x6f72_9b80;
/// FUN_6f71e7e0（逐格分层：四角 tile 号升序选择排序→SortableTile）。
pub const FN_CELL_LAYERS: u32 = 0x6f71_e7e0;
/// FUN_6f7431c0（qsort 比较体：五 dword 无符号字典序）。
pub const FN_CELL_COMPARE: u32 = 0x6f74_31c0;
/// FUN_6f7433d0（角点地面 tile 号：高 nibble，==0xe 取低 nibble）。
pub const FN_CORNER_TILE: u32 = 0x6f74_33d0;
/// FUN_6f715510（变体旗装配：18 循环）。
pub const FN_VARIANT_FLAGS: u32 = 0x6f71_5510;
/// FUN_6f725030（块格域：[col<<2, col<<2+4) 钳 ctx+0xb4/0xb8）。
pub const FN_BLOCK_BOUNDS: u32 = 0x6f72_5030;
/// FUN_6f740ac0（块级槽位置/法线填充）。
pub const FN_SLOT_POSITIONS: u32 = 0x6f74_0ac0;
/// FUN_6f740cb0（条目槽自块级槽按线性格序拷位置/法线）。
pub const FN_SLOT_COPY: u32 = 0x6f74_0cb0;
/// FUN_6f740da0（槽填充级联：FUN_6f72a230 尾段逐条目调 FUN_6f740cb0；
/// 增补五 U 销案 SlotNormalFill=游程槽法线无独立填充体）。
pub const FN_SLOT_CASCADE: u32 = 0x6f74_0da0;
/// FUN_6f741610（槽上 GPU：32B/顶点交织+u16 索引）。
pub const FN_SLOT_UPLOAD: u32 = 0x6f74_1610;
/// FUN_6f718400（块级 UV+块级索引+cliff 节点 UV）。
pub const FN_BLOCK_UV: u32 = 0x6f71_8400;
/// FUN_6f743c60（UV·U）。
pub const FN_UV_U: u32 = 0x6f74_3c60;
/// FUN_6f743d70（UV·V）。
pub const FN_UV_V: u32 = 0x6f74_3d70;
/// FUN_6f72cf30（4 角悬崖层差判定；增补十一 W12-3 勘正：语义为 4 角悬崖层差格，非水域判定；
/// 水域判定见 `FUN_6f72e430` 的 `rec+0xc bit4`。旧名保留兼容）。
pub const FN_WATER_CELL: u32 = 0x6f72_cf30;
/// FUN_6f72d060（特殊格谓词）。
pub const FN_SPECIAL_CELL: u32 = 0x6f72_d060;
/// FUN_6f7376e0（地面绘制带编排）。
pub const FN_DRAW_BAND: u32 = 0x6f73_76e0;
/// FUN_6f737860（逐块发射：tile 灯后逐条目 fmt=(i≠0)?2:0）。
pub const FN_DRAW_BLOCK: u32 = 0x6f73_7860;
/// FUN_6f7377b0（条目绘制体）。
pub const FN_DRAW_RUN: u32 = 0x6f73_77b0;
/// FUN_6f736980（地形渲染主编排：四段序）。
pub const FN_TERRAIN_RENDER: u32 = 0x6f73_6980;

/// 块边长（格）：`FUN_6f725030` 的 `<<2`/+4；块=4×4 格。
pub const BLOCK_CELLS: u32 = 4;
/// 格边长（世界单位）：E-0268 面④ col/row↔世界闭合（1 tile=128）。
pub const CELL_WORLD_UNITS: f32 = 128.0;
/// 槽上传交织步长（FUN_6f741610：{位置 xyz, 法线 xyz, UV xy}=32B/顶点）。
pub const GEOSET_VERTEX_STRIDE: usize = 32;

/// 角偏移表 dx@0x6fa583c4（角序 c0=(0,0) TL、c1=(1,0) TR、c2=(0,1) BL、c3=(1,1) BR）。
pub const CORNER_DX: [i32; 4] = [0, 1, 0, 1];
/// 角偏移表 dy@0x6fa583d4。
pub const CORNER_DY: [i32; 4] = [0, 0, 1, 1];
/// 索引模式@0x6fa583f0（每格六索引+4×格序）。
pub const INDEX_PATTERN: [u16; 6] = [0, 1, 2, 2, 1, 3];
/// UV 角序表@0x6fa58f28（逐格四顶点依次取角偏移表下标；V 镜像序）。
pub const UV_CORNER_ORDER: [usize; 4] = [2, 3, 0, 1];
/// 内缩表 float[8]@0x6fb6a62c（U）与 @0x6fb6a64c（V）——同值 `{1,−1}×4`。
pub const UV_INSET: [f32; 8] = [1.0, -1.0, 1.0, -1.0, 1.0, -1.0, 1.0, -1.0];
/// 水格邻角偏移（FUN_6f72cf30 取角偏移表第 1/2/3 项）：(x+1,y)/(x,y+1)/(x+1,y+1)。
pub const WATER_NEIGHBORS: [(i32, i32); 3] = [(1, 0), (0, 1), (1, 1)];

// ── 结构化 Unsupported 注册表 ──

/// W3 消费面的未闭合缝（每项=一处证据洞；绘制/取值不实现、不猜）。
///
/// 2026-11-25 w43① 按 E-0300 增补五（判定总览：销案 4/改述 7/核 6）重映射：
/// 销案 4（SlotNormalFill/TileTableLetterPath/CliffTypeHeight/WaterGeom——
/// 落码销案或判读销案）、改述剩余 9、核 4 不变——见各变体文档与
/// `evidence/summaries/e0300-band2-nines.txt`。
///
/// 2026-11-30 w44⑥ 按 E-0300 增补八 E 节（放置·变换·吸附·发射序落码）销案 2
/// （CliffBand／WaterBand——变换步矩阵原语洞已闭）、新登 5（增补八 E 节「仍缺」①–⑧
/// 的精确项）：12→15。
///
/// 2026-12-01 w44⑧ 按 E-0300 增补九 G 销案表销案 4（CliffSkirt——裙边体门 0 恒早退＝空操作；
/// CliffReplacePost——重放置 bit0 支全序，上传段 `ctx+0x150≡0` 不上传；CliffDevicePath——
/// 设备层调用边界 `terrain_cliff_device`；CliffTypeTexture——旗标位命名与缺省纯色桶色），
/// `ShadowProjection` 改述为「数据面已落、呈现阻塞」：15→11。
///
/// 2026-12-01 w44⑫（W13 消费刀）按 E-0300 增补十一 F.5 销案 2（`BindBlockB08`——Q4a
/// `0x6f017a50→0x6f0e44a0` CRT 24B 清零构造体闭合；`LayerTableLoad`——Q4b `Water.slk`
/// 装载映射 `terrain_water_table` 闭合）、改述 2（`ShadowProjection` 同步 W10/W11 静态
/// GL 站已闭合、残余仅 J6 他机像素；`LayerRingBand` 装载与态链闭、余水体网格几何按需转录）：11→9。
///
/// 2026-12-01 w44⑭（W15 消费刀）按 E-0300 增补十二 D 销案 `LayerRingBand`（水体每块网格几何
/// `FUN_6f718a70`/`6f71a0f0`、256 项深度色 LUT `6f72b270`/`6f71ef30`/`6f742f80`、帧动画步进
/// `6f715270`、逐帧更新与绘制提交全链 `6f714040→6f743b20→6f737960` 全部落入 `terrain_water_geom`；
/// 岸波 MDX 精灵子系统归精灵呈现面）：9→8。
///
/// 2026-12-02 w44⑯（W17-W 消费刀）消费 E-0300 增补十三（岸波 MDX 精灵条目链、1/128 半值取偶
/// 网格采样 `FUN_6f7231a0`、高度解码、动画树 `6f12ef70` 与五类渲染树队列 `6f139190` 落入
/// `terrain_water_geom::shore_sprite`）与 E-0235 事实㊶–㊸（`CGxuLight` 容器/8 槽选灯升级入
/// `scene_lights`、`RIBB` 丝带核落入 `ribbon`）；上述 8 项中无新增可销项，维持 8 项不变。
///
/// 2026-12-03 w44⑱（W19-W 消费刀）按 E-0300 增补十四 D 节销案 3 项静态空洞：
/// - `ConvPath`（`FUN_6f705090`/`6f705120` 线框 mode=3/4/直通与 `6f73de40` `bit6 & !bit15` 门）；
/// - `InlineEntryBand`（瘟疫地面叠加层 `TerrainModel+0x14`、`tile_id=0xfe`、`rec+0xc bit2`、`6f715510` 80 组映射与 `ctx+0x970 bit10` 门）；
/// - `TileVariantFlagSource`（`FUN_6f6fe930` 全 6 站闭环 `EDX=W > stack=H`），
/// 全部落入 [`crate::render::terrain_blight_conv`]，注册表收窄至剩余 5 项运行期/非静态边界：8→5。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeosetUnsupported {
    /// rec+0xc bit3「无地面门」的**运行期**置位方（E-0300 增补五⑧ 核：
    /// 静态侧无写方可取——运行期不追）。
    NoGroundGateWriter,
    /// UV 参数 P 的运行期值（E-0300 增补五⑧ 核：ctx+0x960=设备 +0xd4
    /// mip 钳制域 getter 体级闭——运行期取值不追）。
    UvParamRuntime,
    /// `DAT_6fb6a624≠0` 清单走查支（`FUN_6f7376e0` else 臂）。
    SortedListPath,
    /// 阴影投影 pass 的**运行期像素呈现**（原误名「水面带」`FUN_6f737620`／`6f737500`）：
    /// 掩码贴图数据面（w44⑧ `terrain_fog_lut`／`terrain_fog_mask`／`terrain_cliff_shadow`）、
    /// 投影与回退静态设备态 GL 站、0xa0 注册表与块原点／z 界／特殊格四路真算均已落码闭合
    /// （E-0300 增补十／十一，w44⑩／w44⑫：`terrain_cliff_glstate`／`terrain_cliff_fallback`／
    /// `terrain_block_bounds`）；**残余仅运行期 J6**（他机 framebuffer 像素、sampled shadow texel
    /// 与 `0xa0` 槽实际注册时序，本阶段不接入帧合成）。
    ShadowProjection,
    /// 可见块表 ctx+0x114 的逐帧收集序（`FUN_6f721b70`）=运行期态
    /// （E-0300 增补五⑧ 核：不追）。
    VisibilityOrder,
}

impl GeosetUnsupported {
    /// 证据指针（节号/函数地址）。
    pub fn evidence(self) -> &'static str {
        match self {
            Self::NoGroundGateWriter => {
                "E-0300 增补五⑧：rec+0xc bit3 运行期置位方（静态无写方=不追；装载态=构造清 0xd6 有据）"
            }
            Self::UvParamRuntime => {
                "E-0300 增补五⑧：ctx+0x960=设备 +0xd4 getter（7B）——运行期取值不追"
            }
            Self::SortedListPath => "E-0300 事实⑥/J7：DAT_6fb6a624≠0→FUN_6f73de70 清单走查",
            Self::ShadowProjection => {
                "E-0300 增补十/十一：掩码贴图数据面已落、静态设备态与 GL 站已落码闭合（呈现阻塞证据级解除）；残余仅运行期 J6（他机 framebuffer 像素与 sampled shadow texel 实值）"
            }
            Self::VisibilityOrder => "E-0300 增补五⑧：FUN_6f721b70 可见块逐帧收集（ctx+0x114）=运行期态不追",
        }
    }
}

/// 注册表全量（消费面边界的单一源；测试锁死；w44⑱ W19-W 销案 3 项后剩 5 项）。
pub const GEOSET_UNSUPPORTED: &[GeosetUnsupported] = &[
    GeosetUnsupported::NoGroundGateWriter,
    GeosetUnsupported::UvParamRuntime,
    GeosetUnsupported::SortedListPath,
    GeosetUnsupported::ShadowProjection,
    GeosetUnsupported::VisibilityOrder,
];

// ── 输入域 ──

/// 角记录网格（TerrainVertex 0x1c 本带消费域；ctx+0xe4，行主序 `row×cols+col`）。
///
/// 全部字段=显式输入：引擎写方未闭合的域（见模块文档）由调用方供给，本层
/// 不从 w3e 推导。
#[derive(Debug, Clone, PartialEq)]
pub struct CornerGrid {
    /// 角点列数（=引擎 `ctx+0xb4+1`）。
    pub cols: u32,
    /// 角点行数（=引擎 `ctx+0xb8+1`）。
    pub rows: u32,
    /// 逐角 +8 字节：{高 nibble=`FUN_6f741980` 重建的 cliff tile 表下标/
    /// 0xf 哨兵/0xe 普通标记，低 nibble=地面 tile 号}。
    pub tile_byte: Vec<u8>,
    /// 逐角 +9 字节（变体位 `&0x1f`）。
    pub variant_byte: Vec<u8>,
    /// 逐角 +0xa 字节：{低 nibble 层号，高 nibble cliff/water tile 号}。
    pub layer_byte: Vec<u8>,
    /// 逐角位置（`FUN_6f740ac0`：x/y=X9/Y10 位域解码、z=`FUN_6f727a80(rec,7)`）。
    pub position: Vec<[f32; 3]>,
    /// 逐角法线（rec+0x10 三浮点直拷）。
    pub normal: Vec<[f32; 3]>,
}

/// 角记录网格构造错误面。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CornerGridError {
    /// 角点列或行 <2（无格）。
    DimsTooSmall { cols: u32, rows: u32 },
    /// 字段长度≠cols×rows。
    LenMismatch {
        field: &'static str,
        got: usize,
        expect: usize,
    },
}

impl std::fmt::Display for CornerGridError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DimsTooSmall { cols, rows } => {
                write!(f, "角点网格过小 cols={cols} rows={rows}（须 ≥2）")
            }
            Self::LenMismatch { field, got, expect } => {
                write!(f, "角点字段 {field} 长度 {got}≠cols×rows={expect}")
            }
        }
    }
}

impl std::error::Error for CornerGridError {}

impl CornerGrid {
    /// 由逐角字段构造（长度不变量校验）。
    pub fn new(
        cols: u32,
        rows: u32,
        tile_byte: Vec<u8>,
        variant_byte: Vec<u8>,
        layer_byte: Vec<u8>,
        position: Vec<[f32; 3]>,
        normal: Vec<[f32; 3]>,
    ) -> Result<Self, CornerGridError> {
        if cols < 2 || rows < 2 {
            return Err(CornerGridError::DimsTooSmall { cols, rows });
        }
        let expect = (cols as usize) * (rows as usize);
        for (field, got) in [
            ("tile_byte", tile_byte.len()),
            ("variant_byte", variant_byte.len()),
            ("layer_byte", layer_byte.len()),
            ("position", position.len()),
            ("normal", normal.len()),
        ] {
            if got != expect {
                return Err(CornerGridError::LenMismatch { field, got, expect });
            }
        }
        Ok(Self {
            cols,
            rows,
            tile_byte,
            variant_byte,
            layer_byte,
            position,
            normal,
        })
    }

    /// 角点线性下标（越界=None——引擎读越界未证，不建模）。
    pub fn corner(&self, x: u32, y: u32) -> Option<usize> {
        if x >= self.cols || y >= self.rows {
            return None;
        }
        Some(y as usize * self.cols as usize + x as usize)
    }

    /// 角点层号（+0xa 低 nibble）。
    pub fn level(&self, x: u32, y: u32) -> Option<u8> {
        Some(self.layer_byte[self.corner(x, y)?] & 0xf)
    }

    /// 格数（=(cols−1)×(rows−1)）。
    pub fn cell_count(&self) -> usize {
        (self.cols as usize - 1) * (self.rows as usize - 1)
    }
}

/// 地面 tile 表一行（ctx+0xf4[0x10 步]{+0 id,+4 纹理对象,+0xc 变体旗}；
/// 表序=下标空间——w43① 起双路径装载落码 `terrain_geoset_source::
/// tile_table_ids`（字母路径收集序/逐 id 序），旗由调用方按语料形态供给）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroundTileRow {
    /// tile id（4 字符）。
    pub id: [u8; 4],
    /// +0xc 变体旗（FUN_6f713e90 asm：`(out_EDX>out_stack)` 有符号互比——
    /// 布尔面见 [`tile_variant_flag`]；出参数值命名沿留，调用方按语料
    /// 形态推导=推断标注）。
    pub variant_flag: bool,
}

/// FUN_6f713e90 比较式（asm 钉，w43① 契约 5）：`FUN_6f6fe930` 的 EDX 出参
/// 就地覆写 param_1 槽（`[EBP+8]`）、栈出参（`[EBP−4]`）→
/// `CMP [EBP+8],[EBP−4]; SETG` ⇒ 旗=**(out_EDX > out_stack) 有符号**。
///
/// 出参=装载对象 +0x18/+0x20（数值命名沿留——宽/高假说未 asm 命名）。
pub fn tile_variant_flag(out_edx: i32, out_stack: i32) -> bool {
    out_edx > out_stack
}

/// CellInfo 纹理对象身份（FUN_6f729b80 的 `+8`：行唯一纹理对象；越界=纯色）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellTexture {
    /// tile 表下标（`ctx+0xf4[i]+4` 纹理对象——行号即身份）。
    Tile(u16),
    /// 越界 tile 的纯色纹理（`FUN_6f703b80`：桶/类实参未证——GPU 面结构化拒）。
    PureColor,
}

/// 纹理序键（qsort 第三键；引擎=纹理对象指针序——本层声明=tile 表下标序，
/// 纯色殿后）。
fn texture_key(t: CellTexture) -> u32 {
    match t {
        CellTexture::Tile(i) => u32::from(i),
        CellTexture::PureColor => u32::MAX,
    }
}

#[cfg(test)]
mod tests;
