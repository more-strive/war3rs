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
//!   边界上的发射序（`terrain_cliff_draw`，w44⑥；E-0300 增补八 E 节）已落；余=裙边体、
//!   阴影投影 pass 的纹理与块级 quad 源、重放置后处理、设备层、类型纹理实参命名——见
//!   注册表 `CliffSkirt`／`ShadowProjection`／`CliffReplacePost`／`CliffDevicePath`／
//!   `CliffTypeTexture`（原 `CliffBand`／`WaterBand` 两项 w44⑥ 销案）；带不入呈现。
//!   层环（`FUN_6f737960`）=结构面在档、装载写方未闭——不产几何。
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
/// FUN_6f72cf30（水格：本格与 (x+1,y)/(x,y+1)/(x+1,y+1) 层号不等）。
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeosetUnsupported {
    /// rec+0xc bit3「无地面门」的**运行期**置位方（E-0300 增补五⑧ 核：
    /// 静态侧无写方可取——运行期不追）。
    NoGroundGateWriter,
    /// tile 表 +0xc 变体旗取值源（E-0300 增补五 X 改述）：比较式 asm 钉=
    /// `(out_EDX>out_stack)` 有符号（布尔面已落码 w43①）；余=**出参数值
    /// 命名**（=装载对象 +0x18/+0x20，宽/高假说未 asm 命名）。
    TileVariantFlagSource,
    /// UV 参数 P 的运行期值（E-0300 增补五⑧ 核：ctx+0x960=设备 +0xd4
    /// mip 钳制域 getter 体级闭——运行期取值不追）。
    UvParamRuntime,
    /// conv≠0 索引转换支（`FUN_6f705120` ECX=3）。
    ConvPath,
    /// `DAT_6fb6a624≠0` 清单走查支（`FUN_6f7376e0` else 臂）。
    SortedListPath,
    /// 内联条目带（`FUN_6f73ee20`，ctx+0x970&0x400）。
    InlineEntryBand,
    /// 裙边体 `FUN_6f736d50`（E-0300 增补八「仍缺」①）：与 cliff 纹理面成对调用，仅转录未
    /// 逐指令判读——发射内容与线段索引来源缺（状态设置体 `FUN_6f0e0490`／`6f0d6b50`／
    /// `6f0de110`、mode 1 线绘制）。w44⑥：cliff 纹理面发射序已落（`terrain_cliff_draw`）。
    CliffSkirt,
    /// 阴影投影 pass（E-0300 增补八「仍缺」②④；原误名「水面带」`FUN_6f737620`／`6f737500`）：
    /// 阴影贴图子系统（ShadowTexture 创建 `FUN_6f0e37e0`／渲目标开启 `FUN_6f7424c0`·
    /// `6f7424e0`·`6f73ede0`／脏矩形重渲 `FUN_6f742500`／回退绘制 `FUN_6f737400`）＋块级
    /// quad 源 `FUN_6f725f70`／`TerrainModel+0x80/+0x84`。w44⑥：节点段发射序已落。
    ShadowProjection,
    /// 重放置后处理四体 `FUN_6f73f580`／`6f7424b0`／`6f740df0`／`6f741b90`（E-0300 增补八
    /// 「仍缺」③；连带 `FUN_6f741770` 的级联上传段 `FUN_6f740ac0(块,1)`）。w44⑥：bit0 支
    /// 前三段（法线流刷新→旗=0 重放置）已落，脏位不清。
    CliffReplacePost,
    /// cliff 带设备层（E-0300 增补八「仍缺」⑤⑥）：`FUN_6f0e35b0`／`6f0e3520`／`6f704970`／
    /// `6f0e38e0`／`6f0e38d0`／`6f0e3670` 的设备 vt 槽内部（格式 (0,2) 的顶点布局与着色
    /// 语义）、已上传支 `FUN_6f0e3500`（`ctx+0x150` 语义缺）、逐块灯色取色体 `FUN_6f726500`；
    /// `ctx+0x95c` 转发参含义。发射序已落（`terrain_cliff_draw`），带不入呈现。
    CliffDevicePath,
    /// cliff 类型纹理实参命名（E-0300 增补八「仍缺」⑦⑧）：`FUN_6f6fe6d0` 旗标值
    /// `(类型号&~0x2e)|0x11` 的位命名（值机械确定，E-0252 事实③：第二参＝旗标指针）与
    /// 缺省纯色桶色 dword `0xffff0000` 的通道命名（RGB／BGR）。像素面不产。
    CliffTypeTexture,
    /// 层环带（E-0300 增补五 T 改述）：结构面全钉+**ctx+0x310=堆指针勘正**
    /// （0x17c 步条目全字段）；余=**装载写方未定位**（四路负面结论在档；
    /// 下一向量=ctx+0x964/968/96c 置位方反查+FUN_6f72ee70 上游）。
    LayerRingBand,
    /// 可见块表 ctx+0x114 的逐帧收集序（`FUN_6f721b70`）=运行期态
    /// （E-0300 增补五⑧ 核：不追）。
    VisibilityOrder,
    /// 层表条目 +0x154（fmt 值）/+0x158（EDX 值）写方（E-0300 增补五 T
    /// 同面：层装载侧未定位）。
    LayerTableLoad,
    /// 绑定块 b08（E-0300 增补五 X 改述）：DAT_6fb6a4f4 写方闭（FUN_6f6fe9e0
    /// setter=注册表路径纹理装载开关）；余=**b08 读者体 FUN_6f0c44a0**
    /// （反编译 invalid_request=未取得）。
    BindBlockB08,
}

impl GeosetUnsupported {
    /// 证据指针（节号/函数地址）。
    pub fn evidence(self) -> &'static str {
        match self {
            Self::NoGroundGateWriter => {
                "E-0300 增补五⑧：rec+0xc bit3 运行期置位方（静态无写方=不追；装载态=构造清 0xd6 有据）"
            }
            Self::TileVariantFlagSource => {
                "E-0300 增补五 X：+0xc=(out_EDX>out_stack) 有符号（布尔面已落码）；余=出参数值命名（+0x18/+0x20）"
            }
            Self::UvParamRuntime => {
                "E-0300 增补五⑧：ctx+0x960=设备 +0xd4 getter（7B）——运行期取值不追"
            }
            Self::ConvPath => "E-0268 面①：FUN_6f705120 conv 支（ECX=3 条带展开）",
            Self::SortedListPath => "E-0300 事实⑥/J7：DAT_6fb6a624≠0→FUN_6f73de70 清单走查",
            Self::InlineEntryBand => "E-0300 L10：FUN_6f73ee20（ctx+0x970&0x400）",
            Self::CliffSkirt => {
                "E-0300 增补八 E 节仍缺①：裙边体 FUN_6f736d50 发射内容与线段索引来源（仅转录未判读）"
            }
            Self::ShadowProjection => {
                "E-0300 增补八 E 节仍缺②④：阴影贴图子系统＋块级 quad 源 FUN_6f725f70（TerrainModel+0x78=ShadowTexture 记录）"
            }
            Self::CliffReplacePost => {
                "E-0300 增补八 E 节仍缺③：重放置后处理 FUN_6f73f580/6f7424b0/6f740df0/6f741b90"
            }
            Self::CliffDevicePath => {
                "E-0300 增补八 E 节仍缺⑤⑥：设备 vt 槽内部（FUN_6f0e3520 等）＋已上传支 FUN_6f0e3500＋ctx+0x95c"
            }
            Self::CliffTypeTexture => {
                "E-0300 增补八 E 节仍缺⑦⑧：FUN_6f6fe6d0 旗标 (类型号&~0x2e)|0x11 位命名＋缺省纯色桶通道命名"
            }
            Self::LayerRingBand => {
                "E-0300 增补五 T：结构面全钉+ctx+0x310=堆指针勘正；余=装载写方未定位（四路负面结论）"
            }
            Self::VisibilityOrder => "E-0300 增补五⑧：FUN_6f721b70 可见块逐帧收集（ctx+0x114）=运行期态不追",
            Self::LayerTableLoad => "E-0300 增补五 T：层表条目 0x17c 全字段钉；余=+0x154/+0x158 装载写方",
            Self::BindBlockB08 => {
                "E-0300 增补五 X：DAT_6fb6a4f4 写方闭（6f6fe9e0 setter）；余=b08 读者 6f0c44a0（invalid_request）"
            }
        }
    }
}

/// 注册表全量（消费面边界的单一源；测试锁死）。
pub const GEOSET_UNSUPPORTED: &[GeosetUnsupported] = &[
    GeosetUnsupported::NoGroundGateWriter,
    GeosetUnsupported::TileVariantFlagSource,
    GeosetUnsupported::UvParamRuntime,
    GeosetUnsupported::ConvPath,
    GeosetUnsupported::SortedListPath,
    GeosetUnsupported::InlineEntryBand,
    GeosetUnsupported::CliffSkirt,
    GeosetUnsupported::ShadowProjection,
    GeosetUnsupported::CliffReplacePost,
    GeosetUnsupported::CliffDevicePath,
    GeosetUnsupported::CliffTypeTexture,
    GeosetUnsupported::LayerRingBand,
    GeosetUnsupported::VisibilityOrder,
    GeosetUnsupported::LayerTableLoad,
    GeosetUnsupported::BindBlockB08,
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

// ── 纯函数转录 ──

/// FUN_6f7433d0：角点地面 tile 号=+8 字节**高 nibble**；==0xe（普通角标记，
/// `FUN_6f741980` 的 `0xe0|低 nibble`）取低 nibble。
pub fn corner_tile_number(tile_byte: u8) -> u8 {
    let hi = tile_byte >> 4;
    if hi != 0xe {
        hi
    } else {
        tile_byte & 0xf
    }
}

/// FUN_6f71e7e0 的层项（`SortableTile{+0 tile 号,+4 角掩码,+8=rec+9&0x1f}`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SortableTile {
    /// tile 号（`FUN_6f7433d0` 四角值，升序去重）。
    pub tile: u8,
    /// 角掩码：bit1=TL(c0)、bit0=TR(c1)、bit3=BR(c3)、bit2=BL(c2)。
    pub mask: u8,
    /// 变体位（本格左上角记录 +9 字节 &0x1f）。
    pub variant: u8,
}

/// FUN_6f71e7e0（逐格分层）：四角 tile 号升序选择排序→每个不同号出一层。
///
/// `corners`=角序 (c0,c1,c2,c3)=(TL,TR,BL,BR) 的 [`corner_tile_number`] 值；
/// `variant_bits`=`rec(x,y)+9 & 0x1f`。**首层（最小 tile 号）掩码覆写**：
/// `rec+9 bit0` 置→0xf 全覆盖，否则 0（入表判定用**覆写前**掩码——首层恒
/// 入表；E-0300 J6「首层=底 tile」）。
pub fn cell_layers(corners: [u8; 4], variant_bits: u8) -> Vec<SortableTile> {
    let mut sorted = corners;
    // 交换排序（伪码形：i=0..2、j=i+1..3，a[j]<a[i] 即交换）→升序。
    for i in 0..4 {
        for j in (i + 1)..4 {
            if sorted[j] < sorted[i] {
                sorted.swap(i, j);
            }
        }
    }
    let variant = variant_bits & 0x1f;
    let mut out = Vec::with_capacity(4);
    let mut first = true;
    let mut prev: i32 = -2;
    for &v in &sorted {
        let v = i32::from(v);
        if v == prev {
            continue;
        }
        prev = v;
        let computed = {
            let mut m = 0u8;
            if i32::from(corners[0]) == v {
                m |= 0b0010;
            }
            if i32::from(corners[1]) == v {
                m |= 0b0001;
            }
            if i32::from(corners[3]) == v {
                m |= 0b1000;
            }
            if i32::from(corners[2]) == v {
                m |= 0b0100;
            }
            m
        };
        if computed == 0 {
            continue;
        }
        let mask = if first {
            first = false;
            if variant & 1 != 0 {
                0xf
            } else {
                0
            }
        } else {
            computed
        };
        out.push(SortableTile {
            tile: v as u8,
            mask,
            variant,
        });
    }
    out
}

/// FUN_6f715510（变体旗装配，tile 表 +0xc≠0 时逐 CellInfo 调用）：`mask`=
/// SortableTile+4，`variant`=SortableTile+8。返回新 F（掩码|旗）。
///
/// F∈{0xf,0}：`v=variant%0x12`——0x10→0xf、0x11→0、其余→`v|0x200`；恒 `|=0x100`。
/// 其余 F（过渡部分掩码）：仅 `|=0x100`。
pub fn apply_variant_flags(mask: u8, variant: u8) -> u32 {
    let f = u32::from(mask);
    let f = if f == 0xf || f == 0 {
        let v = u32::from(variant) % 0x12;
        if v == 0x10 {
            0xf
        } else if v == 0x11 {
            0
        } else {
            v | 0x200
        }
    } else {
        f
    };
    f | 0x100
}

/// 内缩表取值：`T[d+(2·cap+(P==0x40))·2]`——偏移恒偶，表 `{1,−1}`×4 下取值
/// 仅随 d 奇偶（能力位与 P==0x40 特例对本式无影响）。
fn inset(d: i32) -> f32 {
    UV_INSET[(d & 1) as usize]
}

fn uv_denominator(p: u32, f: u32) -> f32 {
    if f & 0x100 != 0 {
        (p << 3) as f32
    } else {
        (p * 4) as f32
    }
}

/// FUN_6f743c60（UV·U）。`p`=P（纹素/格单位），`f`=掩码|变体旗，`d`=dx∈{0,1}。
///
/// `U=(d·P + T_u[…] + (F&3)·P + [F&0x200]·4P) / (P·(4 或 F&0x100 时 8))`。
/// 各项=小整数与 2 的幂分母→f32 精确（x87 扩展精度→单次存 f32 同值）。
pub fn uv_u(p: u32, f: u32, d: i32) -> f32 {
    let num = d as f32 * p as f32
        + inset(d)
        + (f & 3) as f32 * p as f32
        + if f & 0x200 != 0 { (p * 4) as f32 } else { 0.0 };
    num / uv_denominator(p, f)
}

/// FUN_6f743d70（UV·V）：`V=(d·P + T_v[…] + ((F>>2)&0x3f)·P) / 同分母`。
pub fn uv_v(p: u32, f: u32, d: i32) -> f32 {
    let num = d as f32 * p as f32 + inset(d) + ((f >> 2) & 0x3f) as f32 * p as f32;
    num / uv_denominator(p, f)
}

/// FUN_6f72cf30（水格）：本格左上角记录 +0xa 低 nibble（层号）与
/// (x+1,y)/(x,y+1)/(x+1,y+1) 三邻角任一不等→true。越界角=无记录（引擎读
/// 越界未证——本层不计入比较）。
pub fn cell_is_water(grid: &CornerGrid, x: u32, y: u32) -> bool {
    let Some(base) = grid.level(x, y) else {
        return false;
    };
    WATER_NEIGHBORS.iter().any(|&(dx, dy)| {
        grid.level(x.wrapping_add_signed(dx), y.wrapping_add_signed(dy))
            .is_some_and(|l| l != base)
    })
}

/// FUN_6f725030（块格域）：`[col<<2, col<<2+4)` 钳 `[0, cols−1)`、
/// `[row<<2, row<<2+4)` 钳 `[0, rows−1)`（cols/rows=角点列/行数）。返回
/// `(x0, x1, y0, y1)`（半开区间）。
pub fn block_bounds(cols: u32, rows: u32, col: u32, row: u32) -> (u32, u32, u32, u32) {
    let x0 = col << 2;
    let y0 = row << 2;
    (
        x0,
        (x0 + BLOCK_CELLS).min(cols.saturating_sub(1)),
        y0,
        (y0 + BLOCK_CELLS).min(rows.saturating_sub(1)),
    )
}

/// 块表维：`ceil((cols−1)/4)×ceil((rows−1)/4)`（E-0268 面②`FUN_6f725f80` 行
/// 步长 `((W−2)>>2)+1` 同形）。
pub fn block_grid(cols: u32, rows: u32) -> (u32, u32) {
    (
        (cols - 1).div_ceil(BLOCK_CELLS),
        (rows - 1).div_ceil(BLOCK_CELLS),
    )
}

/// 0x4c 步槽（`AUWEGeoset`，J3 布局）：位置流(+0xc)/法线流(+0x1c)/UV 流(+0x2c)/
/// u16 索引(+0x3c)。
#[derive(Debug, Clone, PartialEq)]
pub struct SlotGeoset {
    /// 位置流（12B/顶点）。
    pub positions: Vec<[f32; 3]>,
    /// 法线流（12B/顶点）。
    pub normals: Vec<[f32; 3]>,
    /// UV 流（8B/顶点）。
    pub uvs: Vec<[f32; 2]>,
    /// u16 索引（`+0x40`=计数）。
    pub indices: Vec<u16>,
}

impl SlotGeoset {
    /// 顶点数（`+0x10`）。
    pub fn vertex_count(&self) -> u32 {
        self.positions.len() as u32
    }

    /// 索引数（`+0x40`）。
    pub fn index_count(&self) -> u32 {
        self.indices.len() as u32
    }

    /// FUN_6f741610 交织上传形：32B/顶点={位置 xyz, 法线 xyz, UV xy}（LE f32）。
    pub fn upload_interleave(&self) -> Vec<u8> {
        debug_assert_eq!(self.positions.len(), self.normals.len());
        debug_assert_eq!(self.positions.len(), self.uvs.len());
        let mut out = Vec::with_capacity(self.positions.len() * GEOSET_VERTEX_STRIDE);
        for ((p, n), uv) in self.positions.iter().zip(&self.normals).zip(&self.uvs) {
            for v in p.iter().chain(n.iter()).chain(uv.iter()) {
                out.extend_from_slice(&v.to_le_bytes());
            }
        }
        out
    }
}

/// FUN_6f740cb0（条目槽拷贝体，w43① 契约 1 落码）：门=块级槽≠−1∧条目槽
/// ≠−1（本模型槽号恒有=门恒真；引擎 −1 检查保留为文档）；外环 i=count−1..0、
/// 内环 c=3..0——条目槽顶点 `4i+c` ← 块级槽顶点 `4·linear[i]+c`（12B 位置
/// +12B 法线；倒序遍历与正序数据面等价）。返回 `(positions, normals)`。
pub fn entry_slot_copy(block_slot: &SlotGeoset, linear: &[u32]) -> (Vec<[f32; 3]>, Vec<[f32; 3]>) {
    let n = linear.len();
    let mut positions = vec![[0.0f32; 3]; n * 4];
    let mut normals = vec![[0.0f32; 3]; n * 4];
    for i in (0..n).rev() {
        let src = linear[i] as usize * 4;
        let dst = i * 4;
        positions[dst..dst + 4].copy_from_slice(&block_slot.positions[src..src + 4]);
        normals[dst..dst + 4].copy_from_slice(&block_slot.normals[src..src + 4]);
    }
    (positions, normals)
}

/// FUN_6f740ac0（块级槽位置/法线）：逐格（y 外环 x 内环）×四角（dx/dy 表）→
/// 位置+法线直拷。顶点序=`((y−y0)·w+(x−x0))·4+c`（c=TL,TR,BL,BR；w=x1−x0）。
pub fn block_positions(grid: &CornerGrid, (x0, x1, y0, y1): (u32, u32, u32, u32)) -> SlotGeoset {
    let w = (x1 - x0) as usize;
    let cells = w * (y1 - y0) as usize;
    let mut slot = SlotGeoset {
        positions: Vec::with_capacity(cells * 4),
        normals: Vec::with_capacity(cells * 4),
        uvs: Vec::new(),
        indices: Vec::with_capacity(cells * 6),
    };
    for y in y0..y1 {
        for x in x0..x1 {
            for c in 0..4 {
                let ci = grid
                    .corner(
                        x.wrapping_add_signed(CORNER_DX[c]),
                        y.wrapping_add_signed(CORNER_DY[c]),
                    )
                    .expect("块内角记录在域（block_bounds 已钳 cols−1/rows−1）");
                slot.positions.push(grid.position[ci]);
                slot.normals.push(grid.normal[ci]);
            }
            // FUN_6f72a230 整矩形索引：模式+4×格序（含特殊格——块级槽不筛）。
            let base = (slot.positions.len() - 4) as u16;
            for &k in &INDEX_PATTERN {
                slot.indices.push(base + k);
            }
        }
    }
    slot
}

/// FUN_6f718400 前段（块级 UV+块级索引）：逐格顶点 UV=
/// `(U0,V0),(U1,V0),(U1,V1),(U0,V1)`——**按公式转录**：与位置角序 TL,TR,BL,BR
/// 非一一对应（顶点 2=BL 位得 (U1,V1)、顶点 3=BR 位得 (U0,V1)；E-0300 M⑦）；
/// `U_k=(col+k)·(1/w)·0.9375+0.0390625`、`V_k=(row+k)·(1/h)·0.9375+0.0390625`
/// （`1/w`、`1/h` 先落 f32；乘加在 x87 扩展精度后单次舍入——本层 f64 模拟）。
/// 块级索引仅收**非特殊格**六索引（`FUN_6f72d060==0`）。返回 `(uv, index)`。
pub fn block_level_uv(
    (x0, x1, y0, y1): (u32, u32, u32, u32),
    is_special: &dyn Fn(u32, u32) -> bool,
) -> (Vec<[f32; 2]>, Vec<u16>) {
    let inv_w = 1.0f32 / (x1 - x0) as f32;
    let inv_h = 1.0f32 / (y1 - y0) as f32;
    let coord =
        |k: u32, inv: f32| -> f32 { (f64::from(k) * f64::from(inv) * 0.9375 + 0.039_062_5) as f32 };
    let mut uvs = Vec::new();
    let mut index = Vec::new();
    let mut base = 0u16;
    for (row, y) in (y0..y1).enumerate() {
        let v0 = coord(row as u32, inv_h);
        let v1 = coord(row as u32 + 1, inv_h);
        for (col, x) in (x0..x1).enumerate() {
            let u1 = coord(col as u32 + 1, inv_w);
            let u0 = coord(col as u32, inv_w);
            uvs.push([u0, v0]);
            uvs.push([u1, v0]);
            uvs.push([u1, v1]);
            uvs.push([u0, v1]);
            if !is_special(x, y) {
                index.extend_from_slice(&[base, base + 1, base + 2, base + 2, base + 1, base + 3]);
            }
            // 顶点基址逐格恒前进（伪码 local_18 += 4 在谓词之外）。
            base += 4;
        }
    }
    (uvs, index)
}

/// FUN_6f718400 尾段（cliff 节点 UV）：`(pos−块原点)/DAT_6fb6a674·0.9375+0.0390625`
/// （U 取 pos.x、V 取 pos.y；`1/512`）。`block_origin`=TerrainModel+0x38/+0x3c。
pub fn cliff_node_uv(pos: [f32; 3], block_origin: [f32; 2]) -> [f32; 2] {
    const INV_512: f32 = 1.0 / 512.0;
    [
        (pos[0] - block_origin[0]) * INV_512 * 0.9375 + 0.039_062_5,
        (pos[1] - block_origin[1]) * INV_512 * 0.9375 + 0.039_062_5,
    ]
}

// ── CellInfo 收集与排序 ──

/// CellInfo（0x18：`{+0 层序,+4 字节 tile 号,+8 纹理对象,+0xc x,+0x10 y,
/// +0x14 掩码|旗}`；RTTI "AUCellInfo"）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellInfo {
    /// 层序（FUN_6f71e7e0 出表序：0=底 tile）。
    pub layer: u32,
    /// tile 号字节（越界=0xff）。
    pub tile_no: u8,
    /// 纹理对象。
    pub texture: CellTexture,
    /// 格 x。
    pub x: u32,
    /// 格 y。
    pub y: u32,
    /// 掩码|变体旗（F）。
    pub flags: u32,
}

/// FUN_6f7431c0（qsort 比较体）：五 dword 无符号字典序
/// 层序→tile 号→纹理→x→y（全键唯一⇒排序结果与 qsort 不稳定性无关）。
pub fn compare_cell_info(a: &CellInfo, b: &CellInfo) -> std::cmp::Ordering {
    a.layer
        .cmp(&b.layer)
        .then_with(|| a.tile_no.cmp(&b.tile_no))
        .then_with(|| texture_key(a.texture).cmp(&texture_key(b.texture)))
        .then_with(|| a.x.cmp(&b.x))
        .then_with(|| a.y.cmp(&b.y))
}

/// FUN_6f729b80（4×4 窗 CellInfo 收集；y 外环 x 内环）：非特殊格逐层出
/// CellInfo；tile 在表→tile 号+行纹理（变体旗置→`FUN_6f715510`）；越界→
/// 纯色+0xff。窗内越界格（`x≥cols−1 ∨ y≥rows−1`）不入收集（工程绑定）。
pub fn collect_cell_infos(
    grid: &CornerGrid,
    tiles: &[GroundTileRow],
    is_special: &dyn Fn(u32, u32) -> bool,
    x0: u32,
    y0: u32,
) -> Vec<CellInfo> {
    let mut out = Vec::new();
    for y in y0..y0 + BLOCK_CELLS {
        for x in x0..x0 + BLOCK_CELLS {
            if x + 1 >= grid.cols || y + 1 >= grid.rows || is_special(x, y) {
                continue;
            }
            let corners = [
                corner_tile_number(grid.tile_byte[grid.corner(x, y).expect("域内")]),
                corner_tile_number(grid.tile_byte[grid.corner(x + 1, y).expect("域内")]),
                corner_tile_number(grid.tile_byte[grid.corner(x, y + 1).expect("域内")]),
                corner_tile_number(grid.tile_byte[grid.corner(x + 1, y + 1).expect("域内")]),
            ];
            let variant = grid.variant_byte[grid.corner(x, y).expect("域内")];
            for (layer, t) in cell_layers(corners, variant).into_iter().enumerate() {
                let (texture, tile_no, flags) = match tiles.get(usize::from(t.tile)) {
                    Some(row) => {
                        let f = if row.variant_flag {
                            apply_variant_flags(t.mask, t.variant)
                        } else {
                            u32::from(t.mask)
                        };
                        (CellTexture::Tile(u16::from(t.tile)), t.tile, f)
                    }
                    None => (CellTexture::PureColor, 0xff, u32::from(t.mask)),
                };
                out.push(CellInfo {
                    layer: layer as u32,
                    tile_no,
                    texture,
                    x,
                    y,
                    flags,
                });
            }
        }
    }
    out
}

// ── 构建体 ──

/// 构建输入（未闭合域全部显式）。
#[derive(Debug, Clone, Copy)]
pub struct GeosetBuildInput<'a> {
    /// 角记录网格。
    pub grid: &'a CornerGrid,
    /// 地面 tile 表（下标=表序）。
    pub tiles: &'a [GroundTileRow],
    /// 逐格特殊格谓词值（`FUN_6f72d060`；行主序 `(cols−1)×(rows−1)`）。
    pub special_cells: &'a [bool],
    /// UV 参数移位（`ctx+0x960 & 0x1f`；`P=0x40>>shift`）。
    pub uv_shift: u32,
}

/// 构建错误面。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeosetBuildError {
    /// 角记录网格不变量。
    Grid(CornerGridError),
    /// special_cells 长度≠格数。
    SpecialLen { got: usize, expect: usize },
}

impl std::fmt::Display for GeosetBuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Grid(e) => write!(f, "角记录网格：{e}"),
            Self::SpecialLen { got, expect } => {
                write!(f, "特殊格谓词长度 {got}≠格数 {expect}")
            }
        }
    }
}

impl std::error::Error for GeosetBuildError {}

/// 游程条目（`AUTerrainGeosetLayer` 0x1c：`{+0 纹理,+4 字节 tile 号,+0xc 游程
/// 长,+0x10 线性格序,+0x18 槽号}`）。
#[derive(Debug, Clone, PartialEq)]
pub struct GeosetEntry {
    /// 纹理对象（首项）。
    pub texture: CellTexture,
    /// tile 号字节（首项）。
    pub tile_no: u8,
    /// 游程格（排序后序）。
    pub cells: Vec<(u32, u32)>,
    /// 线性格序 `(y−y0)·w+(x−x0)`（`FUN_6f740cb0` 取块级槽子集用）。
    pub linear: Vec<u32>,
    /// 条目槽号。
    pub slot: u32,
}

/// 块 geoset（`AUTerrainModel`：块级槽+游程条目）。
#[derive(Debug, Clone, PartialEq)]
pub struct BlockGeoset {
    /// 块列/行。
    pub col: u32,
    /// 块行。
    pub row: u32,
    /// 块格域 `(x0, x1, y0, y1)`。
    pub bounds: (u32, u32, u32, u32),
    /// 块级槽号。
    pub slot: u32,
    /// 块级索引数（`TerrainModel+0x80`——水面带块级 quad 的 `FUN_6f737500`
    /// 门；纹理源 `+0x78` 写方未证=Unsupported）。
    pub water_index_count: u32,
    /// 游程条目（分组序）。
    pub entries: Vec<GeosetEntry>,
}

/// 一次发射（`FUN_6f7377b0(条目, fmt, flush=1)`：批发射+`FUN_6f705090`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GeosetEmission {
    /// 块下标。
    pub block: u32,
    /// 条目下标（块内）。
    pub entry: u32,
    /// 槽号。
    pub slot: u32,
    /// fmt（首条目 0/后续 2——`FUN_6f737860`）。
    pub fmt: u8,
    /// 绘制 mode（ECX=3→GL_TRIANGLES）。
    pub mode: u32,
    /// 统计槽（实参 0）。
    pub stat: u32,
    /// 纹理。
    pub texture: CellTexture,
    /// 顶点数（`cell+0x10`）。
    pub vertex_count: u32,
    /// 索引数（`cell+0x40`）。
    pub index_count: u32,
}

/// Terrain geoset 构建产物（全图）。
#[derive(Debug, Clone, PartialEq)]
pub struct TerrainGeoset {
    /// 格列/行数（=cols−1/rows−1）。
    pub cell_cols: u32,
    /// 格行数。
    pub cell_rows: u32,
    /// UV 参数 P。
    pub p: u32,
    /// 全部 0x4c 槽（下标=槽号=构建序）。
    pub slots: Vec<SlotGeoset>,
    /// 块（行主序）。
    pub blocks: Vec<BlockGeoset>,
    /// 发射清单（`FUN_6f7376e0` 序：逐块 `FUN_6f737860` 逐条目）。
    pub emissions: Vec<GeosetEmission>,
    /// 特殊格计数（输入谓词为真的格数——其 cliff/water 带呈现=Unsupported）。
    pub special_cell_count: u32,
}

impl TerrainGeoset {
    /// 发射下标范围（`draw_range` 入参域）。
    pub fn emission_range(&self) -> std::ops::Range<usize> {
        0..self.emissions.len()
    }
}

/// FUN_6f72a230×块（装载后 `FUN_6f72ee30`→`FUN_6f72f1e0` 对全部块构建；
/// `FUN_6f718400` 同批）＋发射清单（`FUN_6f7376e0`/`FUN_6f737860`）。
///
/// 逐块：块级槽（分配+整矩形索引+位置/法线+块级 UV/索引）→4×4 窗 CellInfo
/// 收集→qsort→按纹理连续相等分组→逐游程 `FUN_6f72a590`（线性序/索引/UV；
/// **位置/法线零填**）→块尾 `FUN_6f740da0` 级联（逐条目 `FUN_6f740cb0`
/// 自块级槽拷位置/法线——w43① 契约 1 重排对齐引擎序）→`FUN_6f737860`
/// 发射（首条目 fmt=0）。
pub fn build_terrain_geoset(
    input: &GeosetBuildInput<'_>,
) -> Result<TerrainGeoset, GeosetBuildError> {
    let grid = input.grid;
    let cells_x = grid.cols - 1;
    let cells_y = grid.rows - 1;
    let expect = (cells_x as usize) * (cells_y as usize);
    if input.special_cells.len() != expect {
        return Err(GeosetBuildError::SpecialLen {
            got: input.special_cells.len(),
            expect,
        });
    }
    let is_special =
        |x: u32, y: u32| input.special_cells[y as usize * cells_x as usize + x as usize];
    let p = 0x40u32 >> (input.uv_shift & 0x1f);
    let (block_cols, block_rows) = block_grid(grid.cols, grid.rows);
    let mut out = TerrainGeoset {
        cell_cols: cells_x,
        cell_rows: cells_y,
        p,
        slots: Vec::new(),
        blocks: Vec::new(),
        emissions: Vec::new(),
        special_cell_count: input.special_cells.iter().filter(|&&s| s).count() as u32,
    };
    for row in 0..block_rows {
        for col in 0..block_cols {
            let bounds = block_bounds(grid.cols, grid.rows, col, row);
            let (x0, x1, y0, _) = bounds;
            let w = x1 - x0;
            // 块级槽：FUN_6f72a230 首段（分配+整矩形索引）+FUN_6f740ac0+FUN_6f718400。
            let mut block_slot = block_positions(grid, bounds);
            let (block_uv, water_index) = block_level_uv(bounds, &is_special);
            block_slot.uvs = block_uv;
            // 槽号=构建序：块级槽号先占（FUN_6f72a230 首段分配），条目槽随后
            // （先压占位空槽，条目槽建完后原位替换为块级槽本体）。
            let block_slot_no = out.slots.len() as u32;
            out.slots.push(SlotGeoset {
                positions: Vec::new(),
                normals: Vec::new(),
                uvs: Vec::new(),
                indices: Vec::new(),
            });
            // FUN_6f729b80→qsort。
            let mut infos = collect_cell_infos(grid, input.tiles, &is_special, x0, y0);
            infos.sort_unstable_by(compare_cell_info);
            // 按 +8（纹理对象）连续相等分组（FUN_6f72a230 主环）。
            let mut entries = Vec::new();
            let mut i = 0usize;
            while i < infos.len() {
                let texture = infos[i].texture;
                let start = i;
                while i < infos.len() && infos[i].texture == texture {
                    i += 1;
                }
                let run = &infos[start..i];
                let n = run.len();
                // FUN_6f72a590。
                let mut slot = SlotGeoset {
                    positions: vec![[0.0; 3]; n * 4],
                    normals: vec![[0.0; 3]; n * 4],
                    uvs: vec![[0.0; 2]; n * 4],
                    indices: Vec::with_capacity(n * 6),
                };
                let mut cells = Vec::with_capacity(n);
                let mut linear = Vec::with_capacity(n);
                for (k, item) in run.iter().enumerate() {
                    // asm：(item.y−y0)·w+(item.x−x0)。
                    linear.push((item.y - y0) * w + (item.x - x0));
                    cells.push((item.x, item.y));
                    for &pat in &INDEX_PATTERN {
                        slot.indices.push(pat + (k as u16) * 4);
                    }
                    for (kk, &c) in UV_CORNER_ORDER.iter().enumerate() {
                        let (dx, dy) = (CORNER_DX[c], CORNER_DY[c]);
                        slot.uvs[k * 4 + kk] = [uv_u(p, item.flags, dx), uv_v(p, item.flags, dy)];
                    }
                }
                let slot_no = out.slots.len() as u32;
                out.slots.push(slot);
                entries.push(GeosetEntry {
                    texture,
                    tile_no: run[0].tile_no,
                    cells,
                    linear,
                    slot: slot_no,
                });
            }
            out.slots[block_slot_no as usize] = block_slot;
            // FUN_6f740da0 级联（w43① 契约 1）：逐游程条目 FUN_6f740cb0——
            // 条目槽位置/法线=块级槽（FUN_6f740ac0 产）按线格序拷贝；内联
            // 条目带=InlineEntryBand 不产。
            for e in &entries {
                let (positions, normals) =
                    entry_slot_copy(&out.slots[block_slot_no as usize], &e.linear);
                let slot = &mut out.slots[e.slot as usize];
                slot.positions = positions;
                slot.normals = normals;
            }
            // FUN_6f737860：逐条目 FUN_6f7377b0(fmt=(i≠0)?2:0, flush=1)。
            let block_no = out.blocks.len() as u32;
            for (entry_no, e) in entries.iter().enumerate() {
                let slot = &out.slots[e.slot as usize];
                if slot.index_count() == 0 {
                    continue; // FUN_6f7377b0：cell+0x40==0 即退。
                }
                out.emissions.push(GeosetEmission {
                    block: block_no,
                    entry: entry_no as u32,
                    slot: e.slot,
                    fmt: if entry_no != 0 { 2 } else { 0 },
                    mode: 3,
                    stat: 0,
                    texture: e.texture,
                    vertex_count: slot.vertex_count(),
                    index_count: slot.index_count(),
                });
            }
            out.blocks.push(BlockGeoset {
                col,
                row,
                bounds,
                slot: block_slot_no,
                water_index_count: water_index.len() as u32,
                entries,
            });
        }
    }
    Ok(out)
}

// ── CPU 光栅 oracle ──

/// fmt→E-0234 设备混合档（原版 fmt=0/2 应用侧语义未证——调用方显式声明；同
/// `TerrainLayerPlan` 口径）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GeosetBlendPlan {
    /// 首条目（底 tile 不透明）档。
    pub fmt0: BlendModeE0234,
    /// 后续游程（过渡层）档。
    pub fmt2: BlendModeE0234,
}

impl GeosetBlendPlan {
    /// 全不透明（oracle 可对拍面）。
    pub fn is_opaque(&self) -> bool {
        self.fmt0 == BlendModeE0234::Opaque && self.fmt2 == BlendModeE0234::Opaque
    }

    /// E-0300 增补四 O 班 fmt=混合档表钉值落码：过渡带实参 fmt={首 0/后续 2}、
    /// cliff 纹理面 fmt=2。fmt=0→`glDisable(GL_BLEND)`≡E-0234 档 0=(ONE,ZERO)
    /// Opaque；fmt=2→`glBlendFunc(SRC_ALPHA, ONE_MINUS_SRC_ALPHA)`≡E-0234
    /// 档 1/2=Alpha——O 班 `glBlendFunc` 双表（src={1,0x302,0x302,0x302}/
    /// dst={0,0x303,0x303,0x1}）与 E-0234 m 表 `BLEND_SRC/DST_E0234` **同源
    /// 互证**（同一张 DAT_6fb66c30/48 两次独立取证）。
    pub fn e0300_o() -> Self {
        Self {
            fmt0: BlendModeE0234::Opaque,
            fmt2: BlendModeE0234::Alpha,
        }
    }
}

/// 顶视正交光栅视图（验证面编码）：世界 x/y→像素 `(p−origin)·k/128`
/// （k=每格像素数；y 向下，与 terrain_gpu NDC 约定同形）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeosetRasterView {
    /// 世界原点（像素 (0,0) 对应的世界 xy）。
    pub origin: [f32; 2],
    /// 每格像素数。
    pub pixels_per_cell: u32,
}

impl GeosetRasterView {
    /// 目标尺寸（格数×k）。
    pub fn target_size(&self, geoset: &TerrainGeoset) -> (u32, u32) {
        (
            geoset.cell_cols * self.pixels_per_cell,
            geoset.cell_rows * self.pixels_per_cell,
        )
    }

    /// 与 oracle 同一映射的列主序 clip 矩阵（`clip=M·(x,y,z,1)`；
    /// `clip.x=2·px/W−1`、`clip.y=1−2·py/H`、`clip.z=0`、`clip.w=1`）。
    pub fn view_proj(&self, geoset: &TerrainGeoset) -> [f32; 16] {
        let ex = geoset.cell_cols as f32 * CELL_WORLD_UNITS;
        let ey = geoset.cell_rows as f32 * CELL_WORLD_UNITS;
        let sx = 2.0 / ex;
        let sy = 2.0 / ey;
        let [ox, oy] = self.origin;
        // 列主序：col0=(sx,0,0,0) col1=(0,−sy,0,0) col2=(0,0,0,0)
        //         col3=(−sx·ox−1, 1+sy·oy, 0, 1)。
        [
            sx,
            0.0,
            0.0,
            0.0,
            0.0,
            -sy,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            -(sx * ox) - 1.0,
            1.0 + sy * oy,
            0.0,
            1.0,
        ]
    }

    /// 世界 xy→像素坐标（f64：`(p−origin)·k/128`）。
    fn to_px(&self, p: [f32; 2]) -> [f64; 2] {
        let k = f64::from(self.pixels_per_cell);
        [
            (f64::from(p[0] - self.origin[0]) * k) / 128.0,
            (f64::from(p[1] - self.origin[1]) * k) / 128.0,
        ]
    }
}

/// NEAREST 纹素（行序=载荷行序；REPEAT 回绕）。
fn sample_nearest(payload: &TerrainTexturePayload, uv: [f64; 2]) -> [u8; 4] {
    let w = payload.width as i64;
    let h = payload.height as i64;
    let ix = (uv[0] * w as f64).floor() as i64;
    let iy = (uv[1] * h as f64).floor() as i64;
    let ix = ix.rem_euclid(w) as usize;
    let iy = iy.rem_euclid(h) as usize;
    let at = (iy * payload.width as usize + ix) * 4;
    [
        payload.rgba[at],
        payload.rgba[at + 1],
        payload.rgba[at + 2],
        payload.rgba[at + 3],
    ]
}

/// 地面游程带 CPU oracle（FUN_6f7377b0 逐发射：批发射顶点流→NEAREST 纹素→
/// 发射序后写覆写）。**仅全 Opaque 计划成立**（否则 None——α 档像素值=设备
/// 读回面，不做未证 CPU 模拟）；引用纯色纹理（`FUN_6f703b80` 实参未证）亦
/// None。`textures[i]`=`slot==i` 的 tile 载荷；`range`=发射下标范围（隔离对拍
/// 用）；`clear`=起始帧色。
pub fn geoset_opaque_oracle(
    geoset: &TerrainGeoset,
    textures: &[TerrainTexturePayload],
    plan: &GeosetBlendPlan,
    view: &GeosetRasterView,
    range: std::ops::Range<usize>,
    clear: [u8; 4],
) -> Option<Vec<u8>> {
    if !plan.is_opaque() || range.end > geoset.emissions.len() {
        return None;
    }
    let (width, height) = view.target_size(geoset);
    let mut out = vec![0u8; width as usize * height as usize * 4];
    for px in out.chunks_exact_mut(4) {
        px.copy_from_slice(&clear);
    }
    for &e in &geoset.emissions[range.clone()] {
        let payload = match e.texture {
            // 按 `slot==表下标` 查找（与 GPU 层同一解析规则）。
            CellTexture::Tile(t) => textures.iter().find(|p| p.slot == usize::from(t))?,
            CellTexture::PureColor => return None,
        };
        let slot = &geoset.slots[e.slot as usize];
        for cell in 0..(e.vertex_count / 4) as usize {
            let b = cell * 4;
            let tl = view.to_px([slot.positions[b][0], slot.positions[b][1]]);
            let tr = view.to_px([slot.positions[b + 1][0], slot.positions[b + 1][1]]);
            let bl = view.to_px([slot.positions[b + 2][0], slot.positions[b + 2][1]]);
            let br = view.to_px([slot.positions[b + 3][0], slot.positions[b + 3][1]]);
            // 轴对齐格矩形（顶视正交）：左上填充规则=含左/上边、不含右/下边。
            let (px0, px1) = (
                tl[0].min(tr[0]).min(bl[0]).min(br[0]),
                tl[0].max(tr[0]).max(bl[0]).max(br[0]),
            );
            let (py0, py1) = (
                tl[1].min(tr[1]).min(bl[1]).min(br[1]),
                tl[1].max(tr[1]).max(bl[1]).max(br[1]),
            );
            let col0 = (px0 - 0.5).ceil() as i64;
            let col1 = (px1 - 0.5).ceil() as i64;
            let row0 = (py0 - 0.5).ceil() as i64;
            let row1 = (py1 - 0.5).ceil() as i64;
            for row in row0.max(0)..row1.min(height as i64) {
                for col in col0.max(0)..col1.min(width as i64) {
                    let fx = (col as f64 + 0.5 - px0) / (px1 - px0);
                    let fy = (row as f64 + 0.5 - py0) / (py1 - py0);
                    // 仿射（四角 UV 对格坐标线性）：双线性四角重组。
                    let uv = [
                        (1.0 - fx) * (1.0 - fy) * f64::from(slot.uvs[b][0])
                            + fx * (1.0 - fy) * f64::from(slot.uvs[b + 1][0])
                            + (1.0 - fx) * fy * f64::from(slot.uvs[b + 2][0])
                            + fx * fy * f64::from(slot.uvs[b + 3][0]),
                        (1.0 - fx) * (1.0 - fy) * f64::from(slot.uvs[b][1])
                            + fx * (1.0 - fy) * f64::from(slot.uvs[b + 1][1])
                            + (1.0 - fx) * fy * f64::from(slot.uvs[b + 2][1])
                            + fx * fy * f64::from(slot.uvs[b + 3][1]),
                    ];
                    let at = (row as usize * width as usize + col as usize) * 4;
                    out[at..at + 4].copy_from_slice(&sample_nearest(payload, uv));
                }
            }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 合成角网格：位置 `(x, y, 100)`、法线 +z、tile 字节 `0xe0|nibble`、变体 1。
    fn synth(cols: u32, rows: u32, tile_byte: Vec<u8>, layer_byte: Vec<u8>) -> CornerGrid {
        let n = (cols * rows) as usize;
        CornerGrid::new(
            cols,
            rows,
            tile_byte,
            vec![1; n],
            layer_byte,
            (0..n)
                .map(|i| {
                    [
                        (i % cols as usize) as f32,
                        (i / cols as usize) as f32,
                        100.0,
                    ]
                })
                .collect(),
            vec![[0.0, 0.0, 1.0]; n],
        )
        .unwrap()
    }

    /// FUN_6f7433d0 四支（高 nibble 域/0xe 回落/0xf 哨兵/高 nibble 0）。
    #[test]
    fn corner_tile_number_branches() {
        assert_eq!(corner_tile_number(0x35), 3, "高 nibble=cliff tile 表下标");
        assert_eq!(corner_tile_number(0xe5), 5, "0xe 普通角标记→低 nibble");
        assert_eq!(corner_tile_number(0xf0), 0xf, "0xf0 哨兵");
        assert_eq!(corner_tile_number(0x0c), 0, "高 nibble 0→0");
    }

    /// FUN_6f71e7e0：升序/掩码位/首层覆写（bit0）/去重。
    #[test]
    fn cell_layers_sorts_masks_and_first_layer_override() {
        // (TL,TR,BL,BR)=(2,0,2,0)：升序 [0,0,2,2]→层 0=tile 0（计算掩码 TR+BR=
        // 0x9，首层覆写 0xf）、层 1=tile 2（TL+BL=0x6）。
        assert_eq!(
            cell_layers([2, 0, 2, 0], 0b0001),
            vec![
                SortableTile {
                    tile: 0,
                    mask: 0xf,
                    variant: 1
                },
                SortableTile {
                    tile: 2,
                    mask: 0b0110,
                    variant: 1
                },
            ]
        );
        // bit0 清→首层掩码 0（仍入表）。
        let ls = cell_layers([2, 0, 2, 0], 0b0010);
        assert_eq!(
            ls,
            vec![
                SortableTile {
                    tile: 0,
                    mask: 0,
                    variant: 2
                },
                SortableTile {
                    tile: 2,
                    mask: 0b0110,
                    variant: 2
                },
            ]
        );
        // 单 tile 格：一层；变体位取 &0x1f（0x3d→0x1d，bit0 置→0xf）。
        assert_eq!(
            cell_layers([7, 7, 7, 7], 0x3d),
            vec![SortableTile {
                tile: 7,
                mask: 0xf,
                variant: 0x1d
            }]
        );
        // 四角全异：四层；首层=最小号（覆写 0xf），其余掩码=各角位。
        let ls = cell_layers([9, 3, 5, 1], 1);
        let tiles: Vec<u8> = ls.iter().map(|t| t.tile).collect();
        let masks: Vec<u8> = ls.iter().map(|t| t.mask).collect();
        assert_eq!(tiles, vec![1, 3, 5, 9]);
        assert_eq!(masks, vec![0xf, 0b0001, 0b0100, 0b0010]);
    }

    /// FUN_6f715510 全支。
    #[test]
    fn variant_flags_all_branches() {
        // F∈{0xf,0}：v%18∈0..15→v|0x200|0x100；0x10→0xf|0x100；0x11→0|0x100。
        assert_eq!(apply_variant_flags(0xf, 5), 0x305);
        assert_eq!(apply_variant_flags(0, 5), 0x305);
        assert_eq!(apply_variant_flags(0xf, 16), 0x10f);
        assert_eq!(apply_variant_flags(0, 52), 0x10f, "52%18=16");
        assert_eq!(apply_variant_flags(0, 35), 0x100, "35%18=17");
        // 部分掩码：仅 |0x100。
        assert_eq!(apply_variant_flags(0b0110, 5), 0x106);
    }

    /// UV 公式手算（P=64）：底 tile 0xf 无变体旗；V 镜像序（TL 位得 dy=1）；
    /// 变体旗分母 8P 与 4P 半区偏移。
    #[test]
    fn uv_formula_pinned() {
        let p = 64;
        // TL 位（UV 角序表下标 2→(dx,dy)=(0,1)）。
        assert_eq!(uv_u(p, 0xf, 0), 193.0 / 256.0);
        assert_eq!(uv_v(p, 0xf, 1), 255.0 / 256.0);
        // BR 位（下标 1→(1,0)）。
        assert_eq!(uv_u(p, 0xf, 1), 255.0 / 256.0);
        assert_eq!(uv_v(p, 0xf, 0), 193.0 / 256.0);
        // F=5|0x200|0x100（右半 cell v=5→列 1 行 1）：分母 512、U 偏移 4P。
        let f = 0x305;
        assert_eq!(uv_u(p, f, 0), 321.0 / 512.0);
        assert_eq!(uv_u(p, f, 1), 383.0 / 512.0);
        assert_eq!(uv_v(p, f, 0), 65.0 / 512.0);
        assert_eq!(uv_v(p, f, 1), 127.0 / 512.0);
        // F=0x10f（左半全格）：分母 512、无半区偏移。
        assert_eq!(uv_u(p, 0x10f, 0), 193.0 / 512.0);
        assert_eq!(uv_v(p, 0x10f, 1), 255.0 / 512.0);
        // 移位：P=0x40>>2=16→分母 64/128。
        assert_eq!(uv_u(16, 0xf, 0), 49.0 / 64.0);
        assert_eq!(uv_u(16, 0x305, 0), (16.0 + 64.0 + 1.0) / 128.0);
    }

    /// FUN_6f7431c0 字典序。
    #[test]
    fn cell_info_compare_lexicographic() {
        let mk = |layer, tile_no, texture, x, y| CellInfo {
            layer,
            tile_no,
            texture,
            x,
            y,
            flags: 0,
        };
        assert_eq!(
            compare_cell_info(
                &mk(0, 4, CellTexture::Tile(4), 3, 1),
                &mk(1, 0, CellTexture::Tile(0), 0, 0)
            ),
            std::cmp::Ordering::Less
        );
        assert_eq!(
            compare_cell_info(
                &mk(0, 4, CellTexture::Tile(4), 3, 1),
                &mk(0, 5, CellTexture::Tile(5), 0, 0)
            ),
            std::cmp::Ordering::Less
        );
        assert_eq!(
            compare_cell_info(
                &mk(0, 0, CellTexture::Tile(2), 0, 0),
                &mk(0, 0, CellTexture::Tile(1), 9, 9)
            ),
            std::cmp::Ordering::Greater
        );
        assert_eq!(
            compare_cell_info(
                &mk(0, 0, CellTexture::Tile(1), 2, 0),
                &mk(0, 0, CellTexture::Tile(1), 0, 9)
            ),
            std::cmp::Ordering::Greater
        );
        assert_eq!(
            compare_cell_info(
                &mk(0, 0, CellTexture::Tile(1), 0, 2),
                &mk(0, 0, CellTexture::Tile(1), 0, 9)
            ),
            std::cmp::Ordering::Less
        );
    }

    /// FUN_6f72cf30 水格：三邻角层号任一不等；非邻角不计；越界格=false。
    #[test]
    fn water_cell_predicate() {
        let n = 9;
        let flat = synth(3, 3, vec![0xe0; n], vec![0; n]);
        assert!(!cell_is_water(&flat, 0, 0));
        let with = |layers: [u8; 9]| synth(3, 3, vec![0xe0; n], layers.to_vec());
        // 下标 row×3+col：(1,1)=4、(0,1)=3、(1,0)=1、(2,2)=8。
        assert!(
            cell_is_water(&with([0, 0, 0, 0, 1, 0, 0, 0, 0]), 0, 0),
            "(1,1)"
        );
        assert!(
            cell_is_water(&with([0, 0, 0, 1, 0, 0, 0, 0, 0]), 0, 0),
            "(0,1)"
        );
        assert!(
            cell_is_water(&with([0, 1, 0, 0, 0, 0, 0, 0, 0]), 0, 0),
            "(1,0)"
        );
        assert!(
            !cell_is_water(&with([0, 0, 0, 0, 0, 0, 0, 0, 1]), 0, 0),
            "(2,2) 非邻"
        );
        // 层号只取低 nibble：0x11 与 1 同层。
        assert!(
            !cell_is_water(&with([0x11, 1, 0, 1, 1, 0, 0, 0, 0]), 0, 0),
            "0x11 与 1 同层"
        );
        assert!(!cell_is_water(&flat, 2, 2), "越界格");
    }

    /// FUN_6f725030 块格域+块表维。
    #[test]
    fn block_bounds_and_grid() {
        assert_eq!(block_bounds(193, 97, 0, 0), (0, 4, 0, 4));
        assert_eq!(block_bounds(193, 97, 47, 23), (188, 192, 92, 96));
        assert_eq!(block_grid(193, 97), (48, 24));
        assert_eq!(block_grid(191, 97), (48, 24), "190 格→48 块（末块 2 格宽）");
        assert_eq!(block_bounds(191, 97, 47, 0), (188, 190, 0, 4));
    }

    /// FUN_6f740ac0 顶点序+FUN_6f72a230 整矩形索引；FUN_6f718400 块级 UV/索引
    /// （特殊格免索引但顶点基址照前进）。
    #[test]
    fn block_slot_layout_pinned() {
        let g = synth(5, 5, vec![0xe0; 25], vec![0; 25]);
        let slot = block_positions(&g, (0, 4, 0, 4));
        assert_eq!(slot.vertex_count(), 64);
        assert_eq!(slot.index_count(), 96);
        // 首格四角=(0,0),(1,0),(0,1),(1,1)（TL,TR,BL,BR）。
        for (c, (x, y)) in [(0, 0), (1, 0), (0, 1), (1, 1)].into_iter().enumerate() {
            assert_eq!(slot.positions[c], [x as f32, y as f32, 100.0]);
            assert_eq!(slot.normals[c], [0.0, 0.0, 1.0]);
        }
        // 第二行首格（y=1）=顶点 16。
        assert_eq!(slot.positions[16], [0.0, 1.0, 100.0]);
        assert_eq!(&slot.indices[..12], &[0, 1, 2, 2, 1, 3, 4, 5, 6, 6, 5, 7]);
        assert_eq!(&slot.indices[90..], &[60, 61, 62, 62, 61, 63]);
        // 块级 UV：顶点序 (U0,V0),(U1,V0),(U1,V1),(U0,V1)——与位置角序非一一对应。
        let (uv, index) = block_level_uv((0, 4, 0, 4), &|_, _| false);
        assert_eq!(uv.len(), 64);
        assert_eq!(uv[0], [0.039_062_5, 0.039_062_5]);
        assert_eq!(uv[1], [0.273_437_5, 0.039_062_5]);
        assert_eq!(uv[2], [0.273_437_5, 0.273_437_5]);
        assert_eq!(uv[3], [0.039_062_5, 0.273_437_5]);
        assert_eq!(index.len(), 96);
        // 特殊格 (1,0)：无索引；(2,0) 顶点基址=8。
        let (uv2, index2) = block_level_uv((0, 4, 0, 4), &|x, y| (x, y) == (1, 0));
        assert_eq!(uv2, uv, "UV 与特殊格无关");
        assert_eq!(&index2[..12], &[0, 1, 2, 2, 1, 3, 8, 9, 10, 10, 9, 11]);
        assert_eq!(index2.len(), 90);
    }

    /// FUN_6f718400 尾段 cliff 节点 UV。
    #[test]
    fn cliff_node_uv_formula() {
        assert_eq!(
            cliff_node_uv([512.0, 256.0, 0.0], [0.0, 0.0]),
            [0.976_562_5, 0.507_812_5]
        );
        assert_eq!(
            cliff_node_uv([0.0, 0.0, 0.0], [0.0, 0.0]),
            [0.039_062_5, 0.039_062_5]
        );
    }

    /// FUN_6f741610 交织字节序（32B/顶点={位置,法线,UV}）。
    #[test]
    fn upload_interleave_bytes() {
        let slot = SlotGeoset {
            positions: vec![[1.0, 2.0, 3.0]],
            normals: vec![[0.0, 0.0, 1.0]],
            uvs: vec![[0.25, 0.75]],
            indices: vec![0],
        };
        let bytes = slot.upload_interleave();
        assert_eq!(bytes.len(), GEOSET_VERTEX_STRIDE);
        let word = |i: usize| f32::from_le_bytes(bytes[i * 4..i * 4 + 4].try_into().unwrap());
        assert_eq!(
            (0..8).map(word).collect::<Vec<_>>(),
            vec![1.0, 2.0, 3.0, 0.0, 0.0, 1.0, 0.25, 0.75]
        );
    }

    /// Unsupported 注册表全量+证据指针非空（w44② 契约 2 落码销案后 12 项；w44⑥
    /// 增补八 E 节落码销案 CliffBand/WaterBand、新登 5 项→15）。
    #[test]
    fn unsupported_registry_pinned() {
        assert_eq!(GEOSET_UNSUPPORTED.len(), 15);
        for u in GEOSET_UNSUPPORTED {
            assert!(!u.evidence().is_empty());
        }
        // w44⑥ 销案项不再在册（放置·变换·吸附·发射序已落）。
        assert!(GEOSET_UNSUPPORTED.contains(&GeosetUnsupported::LayerRingBand));
        // w43① 增补五销案项不再在册（SlotNormalFill/TileTableLetterPath/
        // CliffTypeHeight/WaterGeom）。
        for gone in [
            "增补四未决①",
            "增补四未决②",
            "增补四未决③",
            "增补四未决④",
            "增补四 L：'S' 三档",
            "增补四 M：展开序钉",
        ] {
            assert!(
                !GEOSET_UNSUPPORTED
                    .iter()
                    .any(|v| v.evidence().contains(gone)),
                "已销案项残留：{gone}"
            );
        }
        assert!(GEOSET_UNSUPPORTED.contains(&GeosetUnsupported::LayerTableLoad));
        assert!(GEOSET_UNSUPPORTED.contains(&GeosetUnsupported::BindBlockB08));
    }

    /// 8×8 角点（7×7 格=2×2 块，末块 3×3）合成构建：游程分组/线性序/索引/UV/
    /// 发射 fmt 序/槽拷贝逐项手算。tile 布局：角 tile 5 ⟺ (x≥4 ∧ y≥3) ∨
    /// (x,y)=(3,3)；格 (2,2) 为特殊格（不入游程）。
    #[test]
    fn build_small_geoset_pinned() {
        let (cols, rows) = (8u32, 8u32);
        let mut tile = vec![0xe4u8; 64];
        for y in 3..8 {
            for x in 4..8 {
                tile[(y * cols + x) as usize] = 0xe5;
            }
        }
        tile[(3 * cols + 3) as usize] = 0xe5;
        let g = synth(cols, rows, tile, vec![0; 64]);
        let tiles: Vec<GroundTileRow> = (0..6u8)
            .map(|i| GroundTileRow {
                id: [b'T', b'0' + i, 0, 0],
                variant_flag: false,
            })
            .collect();
        let mut special = vec![false; 49];
        special[2 * 7 + 2] = true; // 格 (2,2)
        let input = GeosetBuildInput {
            grid: &g,
            tiles: &tiles,
            special_cells: &special,
            uv_shift: 0,
        };
        let geo = build_terrain_geoset(&input).expect("构建");
        assert_eq!((geo.cell_cols, geo.cell_rows), (7, 7));
        assert_eq!(geo.p, 64);
        assert_eq!(geo.special_cell_count, 1);
        assert_eq!(geo.blocks.len(), 4);
        assert_eq!((geo.blocks[2].col, geo.blocks[2].row), (0, 1));
        assert_eq!(geo.blocks[3].bounds, (4, 7, 4, 7), "末块 3×3");
        // 块 0（[0,4)²）：非特殊格 15=12 全 4 格+3 过渡格 (3,2)/(2,3)/(3,3)。
        // 排序序（层→tile 号→纹理→x→y）⇒ 游程 1=层 0 tile 4（15 格）、
        // 游程 2=层 1 tile 5（3 格）。
        let b0 = &geo.blocks[0];
        assert_eq!(b0.bounds, (0, 4, 0, 4));
        assert_eq!(b0.entries.len(), 2);
        let (e0, e1) = (&b0.entries[0], &b0.entries[1]);
        assert_eq!(
            (e0.texture, e0.tile_no, e0.cells.len()),
            (CellTexture::Tile(4), 4, 15)
        );
        assert_eq!((e1.texture, e1.tile_no), (CellTexture::Tile(5), 5));
        // 游程内序=比较体键 (…,x,y)：先 x 后 y（非行主序）。
        assert_eq!(
            e0.cells,
            vec![
                (0, 0),
                (0, 1),
                (0, 2),
                (0, 3),
                (1, 0),
                (1, 1),
                (1, 2),
                (1, 3),
                (2, 0),
                (2, 1),
                (2, 3),
                (3, 0),
                (3, 1),
                (3, 2),
                (3, 3)
            ]
        );
        assert_eq!(
            e0.linear,
            vec![0, 4, 8, 12, 1, 5, 9, 13, 2, 6, 14, 3, 7, 11, 15]
        );
        assert_eq!(e1.cells, vec![(2, 3), (3, 2), (3, 3)]);
        assert_eq!(e1.linear, vec![14, 11, 15]);
        // 底层 F=0xf（首层覆写；四角 UV=(TL,TR,BL,BR)）。
        let s0 = &geo.slots[e0.slot as usize];
        assert_eq!(s0.vertex_count(), 60);
        assert_eq!(&s0.indices[..12], &[0, 1, 2, 2, 1, 3, 4, 5, 6, 6, 5, 7]);
        assert_eq!(&s0.indices[84..], &[56, 57, 58, 58, 57, 59], "末格=(3,3)");
        let full = [
            [193.0 / 256.0, 255.0 / 256.0],
            [255.0 / 256.0, 255.0 / 256.0],
            [193.0 / 256.0, 193.0 / 256.0],
            [255.0 / 256.0, 193.0 / 256.0],
        ];
        for cell in 0..15 {
            assert_eq!(&s0.uvs[cell * 4..cell * 4 + 4], &full[..], "格 {cell}");
        }
        // 过渡层掩码（角位：bit1=TL/bit0=TR/bit3=BR/bit2=BL）：
        //   (2,3)：角 TL=4,TR=5,BL=4,BR=4→tile 5=TR=0b0001；
        //   (3,2)：TL=4,TR=4,BL=5,BR=5→tile 5=BL|BR=0b1100；
        //   (3,3)：TL=5,TR=5,BL=4,BR=5→tile 5=TL|TR|BR=0b1011（底 tile 4=BL）。
        let s1 = &geo.slots[e1.slot as usize];
        assert_eq!(
            &s1.indices,
            &[0, 1, 2, 2, 1, 3, 4, 5, 6, 6, 5, 7, 8, 9, 10, 10, 9, 11]
        );
        // 顶点 UV=(U(dx,dy)=(0,1),(1,1),(0,0),(1,0))。
        assert_eq!(s1.uvs[0], [65.0 / 256.0, 63.0 / 256.0], "(2,3) F=0b0001");
        assert_eq!(s1.uvs[2], [65.0 / 256.0, 1.0 / 256.0]);
        assert_eq!(s1.uvs[3], [127.0 / 256.0, 1.0 / 256.0]);
        assert_eq!(s1.uvs[4], [1.0 / 256.0, 255.0 / 256.0], "(3,2) F=0b1100");
        assert_eq!(
            s1.uvs[5],
            [63.0 / 256.0, 255.0 / 256.0],
            "(3,2) TR 位：列 0 的 d=1 内缩 −1"
        );
        assert_eq!(s1.uvs[8], [193.0 / 256.0, 191.0 / 256.0], "(3,3) F=0b1011");
        assert_eq!(s1.uvs[11], [255.0 / 256.0, 129.0 / 256.0]);
        // FUN_6f740cb0：条目槽位置=块级槽 linear[j]×4+c。
        let blk = &geo.slots[b0.slot as usize];
        assert_eq!(blk.vertex_count(), 64);
        assert_eq!(blk.index_count(), 96, "块级整矩形索引不筛特殊格");
        assert_eq!(b0.water_index_count, 90, "块级索引筛特殊格（15×6）");
        assert_eq!(s1.positions[0], [2.0, 3.0, 100.0], "(2,3) TL");
        assert_eq!(s1.positions[4], [3.0, 2.0, 100.0], "(3,2) TL");
        assert_eq!(s1.positions[5], [4.0, 2.0, 100.0], "(3,2) TR");
        assert_eq!(s1.positions[11], [4.0, 4.0, 100.0], "(3,3) BR");
        assert_eq!(s1.positions[4], blk.positions[11 * 4]);
        assert_eq!(s0.positions[40], [2.0, 3.0, 100.0], "e0 第 10 格=(2,3)");
        assert_eq!(s0.positions[44], [3.0, 0.0, 100.0], "e0 第 11 格=(3,0)");
        assert_eq!(s0.normals[0], [0.0, 0.0, 1.0]);
        // 发射 fmt 序：首条目 0/后续 2；mode=3/stat=0。
        let b0_em: Vec<_> = geo.emissions.iter().filter(|e| e.block == 0).collect();
        assert_eq!(b0_em.iter().map(|e| e.fmt).collect::<Vec<_>>(), vec![0, 2]);
        assert!(b0_em.iter().all(|e| e.mode == 3 && e.stat == 0));
        assert_eq!((b0_em[0].index_count, b0_em[0].vertex_count), (90, 60));
        assert_eq!((b0_em[1].index_count, b0_em[1].vertex_count), (18, 12));
        // 余块：块 1=tile 4（9 格）+tile 5（6 格——**层 0 的单 tile 5 格与层 1 的
        // 过渡格排序后相邻同纹理→并为一游程**：分组只看纹理连续相等，与层号
        // 无关）；块 2=tile 4（9 格）+tile 5（x=3 列三格——右缘角 x=4 为
        // tile 5）；块 3=单游程 tile 5（9 格）。
        let counts: Vec<usize> = geo.blocks.iter().map(|b| b.entries.len()).collect();
        assert_eq!(counts, vec![2, 2, 2, 1]);
        assert_eq!(geo.emissions.len(), 7);
        assert_eq!(geo.slots.len(), 4 + 7, "块级槽+条目槽");
        //   块 1 条目 0=tile 4 层 0（9 格，含过渡格的底层）；条目 1=tile 5
        //   （层 0 的 y=3 行三格+层 1 的 y=2 行三格；w=3）。
        assert_eq!(geo.blocks[1].entries[0].cells.len(), 9);
        assert_eq!(
            geo.blocks[1].entries[0].linear,
            vec![0, 3, 6, 1, 4, 7, 2, 5, 8]
        );
        assert_eq!(
            geo.blocks[1].entries[1].cells,
            vec![(4, 3), (5, 3), (6, 3), (4, 2), (5, 2), (6, 2)]
        );
        assert_eq!(geo.blocks[1].entries[1].linear, vec![9, 10, 11, 6, 7, 8]);
        assert_eq!(geo.blocks[2].entries[1].cells, vec![(3, 4), (3, 5), (3, 6)]);
        assert_eq!(
            geo.blocks[2].entries[1].linear,
            vec![3, 7, 11],
            "x0=0,y0=4,w=4"
        );
        assert_eq!(
            geo.blocks[3].entries[0].linear,
            vec![0, 3, 6, 1, 4, 7, 2, 5, 8],
            "w=3 先 x 后 y"
        );
    }

    /// 构建错误面：特殊格谓词长度。
    #[test]
    fn build_rejects_special_len() {
        let g = synth(3, 3, vec![0xe0; 9], vec![0; 9]);
        let tiles = [GroundTileRow {
            id: *b"T000",
            variant_flag: false,
        }];
        let err = build_terrain_geoset(&GeosetBuildInput {
            grid: &g,
            tiles: &tiles,
            special_cells: &[false; 3],
            uv_shift: 0,
        })
        .unwrap_err();
        assert_eq!(err, GeosetBuildError::SpecialLen { got: 3, expect: 4 });
    }

    /// 角网格不变量。
    #[test]
    fn corner_grid_invariants() {
        assert_eq!(
            CornerGrid::new(1, 1, vec![], vec![], vec![], vec![], vec![]).unwrap_err(),
            CornerGridError::DimsTooSmall { cols: 1, rows: 1 }
        );
        assert_eq!(
            CornerGrid::new(
                2,
                2,
                vec![0; 3],
                vec![0; 4],
                vec![0; 4],
                vec![[0.0; 3]; 4],
                vec![[0.0; 3]; 4]
            )
            .unwrap_err(),
            CornerGridError::LenMismatch {
                field: "tile_byte",
                got: 3,
                expect: 4
            }
        );
    }
}
