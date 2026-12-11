//! E-0327 契约 P4：组/点/矩形/区域/荒地几何与空间核（对拍 C1–C8）。
//! E-0267 增补 b（WSIM-EV4 R230）注册侧 rect→空间写链七站锚与写链审计面
//! 消费（对局台账 R231 WSIM-W2 纯消费写码窗；详见 [`REGION_WRITE_CHAIN`]）。
//! E-0231 增补（WSIM-EV5 R232）WS16 正名＋WS18 'lga+' 解析链消费（对局台账
//! R233 WSIM-W3 纯消费写码窗 2026-12-11）：
//!
//! - **WS16 正名**：FUN_6f042b10「clamp 公式组」＝**浮点位域除 32（指数减 5）
//!   ＋下溢归零门**（非数值钳制；inline 站 [0x6f042b3c,0x6f042b4e]，E-0327
//!   C7.4 分支形对合、本链无分支形）——产品单源 [`flush_div32`]（同位型；
//!   [`crate::world_runtime::motion_exec::clamp_bits`] 为 E-0284 G1
//!   FUN_6f773bf0 转录的第二承载，引擎多副本各注其址、有意不合并）；
//!   **±Inf/NaN＝指数减 5 位型（Inf→0x7d000000/NaN 0x7fc00000→0x7d400000）
//!   ＝引擎真实退化形，不得当浮点除法建模**；bits<0x03000000 保守归零域
//!   （摘要 e0231-ws16-static.txt S1 38 向量＋6 链锚机械对拍）；
//! - **mgr+0x6c/0x70 语义定谳**＝**地图矩形左下角世界坐标（格域换算基）**
//!   （E-0250G Z1/§2.5/§2.6 命中即引：UAGILE_DATA 四角 Booty Bay
//!   −12544/−6400/12032/5888；写方恰两处 FUN_6f02f680 六站直写逃逸 0）——
//!   region 格域=(世界−左下角)/32；产品承载=[`crate::world_runtime::
//!   motion_mapdomain`] 原点域同源；
//! - **WS18 'lga+' 解析链六体**＝[`LgaResolveChainStations`]（双表句柄解析器
//!   全形＋[obj+0x238] getter 五站＋可通知旗获取侧置位↔释放侧检清闭环＋
//!   CSiRequest 模板装填＋区域槽重排体——登记面，产品格效果承载不变）。
//!
//! - `Rect` 中心：`soft_mul(soft_add(min, max), 0.5f)`；
//! - `SetRect` / `SetRectFromLoc` / `RectFromLoc`：先经 `TerrainDomain::clamp_xy` 钳位至
//!   `[min, max - 32.0f]` 再 `min/max` 折叠；`MoveRectTo` / `MoveRectToLoc`：**不钳位**；
//! - `Region`（4CC `'+rag'`）：格坐标量化 `trunc(floor(flush_div32(soft_sub(v, origin))))`
//!   （WS16 正名后位型＝div32 门＋floor/trunc——FUN_6f042830 容器体与
//!   FUN_6f042b10 写核同款）；
//!   `RegionAddRect` / `RegionClearRect` 对 `maxX` 与 `maxY` 各加 `+1`（闭区间包含右/上边界所在格
//!   ——E-0267b FUN_6f041c60「右/下边 +1＝max+1 闭区间」转录对合）；
//! - `SetBlightRect`：4 边按 `±64.0f + soft_fmod(128.0f)` 128 格对齐，写寻路位 `0x20`（U3 边界留存）。

use std::collections::{BTreeMap, BTreeSet};

use crate::script_runtime::tick_exec::RectRecord;
use crate::world_runtime::motion_cluster::{flush_div32, normalize_facing};
use crate::world_runtime::softfloat::{soft_add, soft_mul, soft_sub};
use crate::world_runtime::terrain_widget::{floor_bits, trunc_from_bits, TerrainDomain};

/// `CRegion` 4CC 魔数（`'+rag'`，`0x6f1de68f`）。
pub const FOURCC_REGION: u32 = 0x2b61_6772;
/// `CreateRegion` 句柄基（独立分域）。
pub const REGION_HANDLE_BASE: i32 = 0x2F50_0000;
/// `SetBlightRect` 写入共享寻路格网的荒地位（`0x6f472713: mov dl, 0x20`）。
pub const PATHING_BIT_BLIGHT: u8 = 0x20;
/// `[0x6fb593ec]` `0.5f`。
pub const CONST_HALF: f32 = 0.5;
/// `[0x6fbede70]` `128.0f`。
pub const BLIGHT_STEP: f32 = 128.0;
/// `[0x6fbede74]` `64.0f`。
pub const BLIGHT_HALF_STEP: f32 = 64.0;

/// `GetRectCenterX`（`0x6f1e44d0`）：`soft_mul(soft_add(min_x, max_x), 0.5f)`。
#[inline]
pub fn rect_center_x(r: RectRecord) -> f32 {
    soft_mul(soft_add(r.min_x, r.max_x), CONST_HALF)
}

/// `GetRectCenterY`（`0x6f1e4530`）：`soft_mul(soft_add(min_y, max_y), 0.5f)`。
#[inline]
pub fn rect_center_y(r: RectRecord) -> f32 {
    soft_mul(soft_add(r.min_y, r.max_y), CONST_HALF)
}

/// `SetRect` / `SetRectFromLoc` / `RectFromLoc` 公共核（C6.1/C6.2）：
/// 先分别对两端点调用 `0x6f02f150` 钳位至 `[min, max - 32.0f]`，再 `min/max` 折叠。
pub fn clamp_and_fold_rect(
    domain: &TerrainDomain,
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
) -> RectRecord {
    let (cx1, cy1) = domain.clamp_xy(x1, y1);
    let (cx2, cy2) = domain.clamp_xy(x2, y2);
    RectRecord {
        min_y: cy1.min(cy2),
        min_x: cx1.min(cx2),
        max_y: cy1.max(cy2),
        max_x: cx1.max(cx2),
        // 引擎核无销毁态语义（E-0292：请求旗=代理桶承载，非对象字段）——
        // 构造恒 false；SetRect/SetRectFromLoc 分派站从旧记录保留（R137）。
        destroy_requested: false,
    }
}

/// `MoveRectTo` / `MoveRectToLoc` 公共核（`0x6f1f0f60`，C5.1/C5.2）：
/// 按 `dx = new_x - center_x`、`dy = new_y - center_y` 平移 4 边，**不做地图边界钳位**。
pub fn move_rect_to(r: RectRecord, new_x: f32, new_y: f32) -> RectRecord {
    let dx = soft_sub(new_x, rect_center_x(r));
    let dy = soft_sub(new_y, rect_center_y(r));
    RectRecord {
        min_y: soft_add(r.min_y, dy),
        min_x: soft_add(r.min_x, dx),
        max_y: soft_add(r.max_y, dy),
        max_x: soft_add(r.max_x, dx),
        // 平移核变换原记录——销毁请求旗天然携带（E-0292 R137：MoveRectTo 族
        // 不清代理桶请求位）。
        destroy_requested: r.destroy_requested,
    }
}

/// `Region` 单轴格量化（FUN_6f042830 容器体／FUN_6f042b10 写核同款；
/// WS16 正名＝div32 位门 inline 站 [0x6f042b3c,0x6f042b4e]）：
/// `trunc(floor(flush_div32(soft_sub(v, origin))))`。
#[inline]
fn quantize_region_axis(v: f32, origin: f32) -> i32 {
    let rel = soft_sub(v, origin);
    let div32 = flush_div32(rel.to_bits());
    trunc_from_bits(floor_bits(div32))
}

/// `Region` 2D 格坐标量化 `(gx, gy)`（C7.1–C7.3）。
#[inline]
pub fn world_to_region_cell(x: f32, y: f32, map_min_x: f32, map_min_y: f32) -> (i32, i32) {
    (
        quantize_region_axis(x, map_min_x),
        quantize_region_axis(y, map_min_y),
    )
}

/// `RegionAddRect` / `RegionClearRect` 格范围（`0x6f041cbd`/`0x6f041cca`，C7.4/C7.5）：
/// 返回半开区间 `(col0, row0, col1, row1)`，其中 `col1 = qx(max_x) + 1`、`row1 = qy(max_y) + 1`。
///
/// **max+1 站 i32::MAX 格界裁决**（E-0231 WSIM-EV7 R237 审计注记→对局台账
/// R238 WSIM-W5 消费窗注释级裁决，不改行为）：引擎两站 `LEA ECX,[EDI+1]`/
/// `INC ECX` 为 32 位回绕加（操作数 `0x7FFFFFFF`→`0x80000000`），产品为
/// `saturating_add(1)`（钳于 `i32::MAX`）——两形仅在该操作数处分歧。消费窗
/// 机械复核（套件 `battle_wsimsub_e0231` K 节 k6）：**该操作数位级不可达**
/// ——上游 `trunc_from_bits`＝`FUN_6f052f30` 移位形（E-0269 asm 全录：24 位
/// 尾数按 `0x96−exp` SHR/SHL＋符号 XOR/SUB）的像集不含 `0x7FFFFFFF`（移位≥1
/// 支输出恒为 2^移位 倍数；移位=0 支 |m|<2^24；2^31 以下正侧最大输出＝
/// `0x7FFFFF80`）⇒ 本路径全体 f32 输入上 `saturating_add(1)` ≡
/// `wrapping_add(1)`，钳制臂＝死臂。故维持现状、零行为改动；R237 注记「实图
/// 不可达域」收窄为「位级不可达」（勘正候选归取证窗）。沿留维持＝`|v|≥2^31`
/// 溢出档 `FUN_6f052f30` 引擎行为向量未取证（R237 沿留，E-0250 软取整域）
/// ——与 +1 站分歧无交集。
pub fn region_rect_cell_bounds(
    r: RectRecord,
    map_min_x: f32,
    map_min_y: f32,
) -> (i32, i32, i32, i32) {
    let (c0, r0) = world_to_region_cell(r.min_x, r.min_y, map_min_x, map_min_y);
    let (c1, r1) = world_to_region_cell(r.max_x, r.max_y, map_min_x, map_min_y);
    (c0, r0, c1.saturating_add(1), r1.saturating_add(1))
}

/// `SetBlightRect` 单轴 128 格对齐（`0x6f472530`，C8.1）：
/// `adj = (v >= 0) ? +64.0 : -64.0; t = soft_add(v, adj); soft_sub(t, soft_fmod(t, 128.0))`。
#[inline]
pub fn align_blight_coord(v: f32) -> f32 {
    let adj = if v >= 0.0 {
        BLIGHT_HALF_STEP
    } else {
        -BLIGHT_HALF_STEP
    };
    let t = soft_add(v, adj);
    let rem = normalize_facing(t, BLIGHT_STEP);
    soft_sub(t, rem)
}

/// `SetBlightRect` 4 边对齐 `[min_y, min_x, max_y, max_x]`（与 `CRect` 布局及 C8.1 一致）。
pub fn align_blight_rect(r: RectRecord) -> [f32; 4] {
    [
        align_blight_coord(r.min_y),
        align_blight_coord(r.min_x),
        align_blight_coord(r.max_y),
        align_blight_coord(r.max_x),
    ]
}

/// E-0267 增补 b（WSIM-EV4 R230）注册侧 rect→空间写链七站锚表。
///
/// 写链序（摘要 `evidence/summaries/e0267b-region-static.txt` 53/53 双跑同哈希
/// sha256 `2086cbd1…48bd10`；详情档 `docs/evidence/e0267.md` 增补 b）：
/// `RegionAddRect 0x6f1f2a00`/`RegionClearRect 0x6f1f2ab0` native
/// → [`FN_REGION_HANDLE_RESOLVE`]（region 句柄→ECX）
/// → [`FN_RECT_HANDLE_RESOLVE`]（rect 句柄→对象；拷 `[rect+0x24..0x30]` 四 float）
/// → [`FN_SPACE_WRITE_CORE`]（ECX=region：读 `[region+0x20]` 空间句柄＋
///   mgr=`DAT_6fbb82bc` +0x6c/+0x70 基准 cell 四读＋div32 位门×4
///   〔WS16 正名＝浮点位域除 32（指数减 5）＋下溢归零门，站窗
///   [`ST_DIV32_GATE_BLOCK`]；mgr+0x6c/0x70 语义定谳＝**地图矩形左下角
///   世界坐标（格域换算基）**，E-0250G Z1/§2.5/§2.6；±Inf/NaN=指数减 5
///   位型＝引擎退化形〕）
/// → [`FN_WORLD_TO_CELL_BOUNDS`]（世界→格域四读＋右/下边 +1＝max+1 闭区间，
///   E-0327 C7.4/C7.5 对合——产品 [`region_rect_cell_bounds`] 已承载）
/// → [`FN_SPACE_GRID_FILL`]（视窗钳制 `[mgr+0x54/0x58/0x5c/0x60]`——产品
///   [`GeomRegionStore::region_grid_bounds`] 对应面＋双循环逐格
///   [`FN_SPACE_CELL_MARK`]，flag `0x1000000`=enter 位〔add 趟〕/0〔clear 趟〕）。
///
/// 句柄写站：`CreateRegion 0x6f1de660`→`FUN_6f1012b0(1)` 生成→vt+0x1c 虚调→
/// vt+0x60（slot24，read_bytes 0x6f952a60=9027046f）→`FUN_6f042790`：
/// `FUN_6f037350()` 'lga+' 对象解析（`[obj+0xc]==0x2b61676c` 门）→
/// `FUN_6f108280()`→`FUN_6f0f96d0('lga+' 对象,0)`→**`[region+0x20]=句柄`**；
/// 工厂 `FUN_6f0426b0` `puVar2[8]=0`（+0x20 工厂 0 初值坐实）。
/// FUN_6f0f96d0/FUN_6f108280 体已开（WS18/R232）＝[`LgaResolveChainStations`]。
///
/// 释放镜像：slot13 析构 `FUN_6f0425c0`（句柄非零→`FUN_6f0fa240`＋清零）→
/// `FUN_6f0fa240`＝`[条目+0x40]&0x10000000` 清才格清除——**WS18 闭环**：
/// 该旗获取侧由 `FUN_6f0f96d0` `|=0x10000000` 置位（挂接旗）、释放侧检清
/// （清=格清除照走、未置=跳过通知面同源 `crate::world_runtime::region_detect::
/// obj_flags::NOTIFIABLE`）
/// （`FUN_6f0fa0c0(条目+0x1c rect, 条目, 0)`）→`FUN_6f1ae2b0` 摘链→
/// +0x38/+0x18/+0x14=−1→`FUN_6f0fa210` 复检。网格「句柄」=条目对象本体
/// （CSiRequest\<CProximityMap\> 池 `FUN_6f0fa290`：+0x14 空闲链/RTTI 名分配/
/// 弹头复用——与 comp 节点池 FUN_6f0fd450 同模板，e0231 WS14 互证）。
/// CProximityMap 条目对象结构（+0x14/+0x18/+0x1c rect/+0x30 宿主/+0x38 哨兵/
/// +0x40 旗域）产品无消费方＝不建模登记面（区域格集=既有 BTreeSet 契约面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegionWriteChainStations;

impl RegionWriteChainStations {
    /// `RegionAddRect` native 体。
    pub const NATIVE_ADD_RECT: u32 = 0x6f1f_2a00;
    /// `RegionClearRect` native 体。
    pub const NATIVE_CLEAR_RECT: u32 = 0x6f1f_2ab0;
    /// `CreateRegion` native 体。
    pub const NATIVE_CREATE: u32 = 0x6f1d_e660;
    /// region 句柄解析（FUN_6f1d12d0→ECX；句柄表+会话门 0x2b61676c 'lga+'）。
    pub const FN_REGION_HANDLE_RESOLVE: u32 = 0x6f1d_12d0;
    /// rect 句柄解析（FUN_6f1d0790→对象）。
    pub const FN_RECT_HANDLE_RESOLVE: u32 = 0x6f1d_0790;
    /// 空间写核（FUN_6f042b10 ret 0x8：`[0x6fbb82bc]` mgr 指针槽装载
    /// 〔0x6f042b16〕→四边 soft_sub 减 [mgr+0x6c/0x70]→div32 位门×4→
    /// FUN_6f041c60→flag NEG/SBB/AND 0x1000000（0x6f042bfa..c01）→
    /// FUN_6f0fa0c0——WS16 全形定谳）。
    pub const FN_SPACE_WRITE_CORE: u32 = 0x6f04_2b10;
    /// div32 位门 inline 站窗起点（[0x6f042b3c,0x6f042b4e]：LEA ECX,
    /// [EAX+0xfd000000]/XOR ECX,EAX/ADD EAX,0xfd800000/SAR ECX,0x1f/
    /// NOT ECX/AND ECX,EAX——WS16 正名＝浮点位域除 32（指数减 5）＋下溢
    /// 归零门，非数值钳制；产品单源承载=[`flush_div32`] 同位型）。
    pub const ST_DIV32_GATE_BLOCK: u32 = 0x6f04_2b3c;
    /// 四边软减站（FUN_6f0528b0：ecx=&dst、edx=&rect 边、栈=&mgr 域——
    /// TIMER-EV3 EM1 ABI 在档；WS20 重臂族唯一 call 同指本站）。
    pub const FN_EDGE_SOFT_SUB: u32 = 0x6f05_28b0;
    /// Agile 单例指针槽 `DAT_6fbb82bc`（WS16 mgr 指针槽装载站 0x6f042b16
    /// 读体；E-0250G Agile 单例）。
    pub const MGR_SINGLETON_SLOT: u32 = 0x6fbb_82bc;
    /// mgr+0x6c＝地图矩形左下角世界坐标 Xmin（WS16 语义定谳＝格域换算基；
    /// E-0250G Z1：+0x6c=Xmin/+0x70=Ymin/+0x74/0x78=右上角；写方恰两处
    /// FUN_6f02f680 六站直写逃逸 0——装载序 6c,70,6c,70 站
    /// 0x6f042b20/55/83/b0）。
    pub const ORIGIN_SLOT_X: u32 = 0x6c;
    /// mgr+0x70＝地图矩形左下角世界坐标 Ymin（同上定谳）。
    pub const ORIGIN_SLOT_Y: u32 = 0x70;
    /// 世界→格域出参 16B 区间（FUN_6f041c60；右/下边+1 闭区间）。
    pub const FN_WORLD_TO_CELL_BOUNDS: u32 = 0x6f04_1c60;
    /// 空间格网逐格填充（FUN_6f0fa0c0：视窗钳制 [mgr+0x54..0x60]＋双循环）。
    pub const FN_SPACE_GRID_FILL: u32 = 0x6f0f_a0c0;
    /// 逐格站（FUN_6f0fa140：col,row,句柄,flag——0x1000000=enter 位）。
    pub const FN_SPACE_CELL_MARK: u32 = 0x6f0f_a140;
    /// region 生成（FUN_6f1012b0(1)）。
    pub const FN_REGION_SPAWN: u32 = 0x6f10_12b0;
    /// CTriggerRegion vtable（0x6f952a00）。
    pub const CT_REGION_VTABLE: u32 = 0x6f95_2a00;
    /// slot24 指针 cell（read_bytes 0x6f952a60=9027046f→FUN_6f042790）。
    pub const CT_REGION_SLOT24_CELL: u32 = 0x6f95_2a60;
    /// slot24 句柄写站（'lga+' 对象解析→[region+0x20]=句柄）。
    pub const FN_SLOT24_HANDLE_WRITE: u32 = 0x6f04_2790;
    /// 工厂（FUN_6f0426b0：puVar2[8]=0＝+0x20 空间句柄 0 初值）。
    pub const FN_REGION_FACTORY: u32 = 0x6f04_26b0;
    /// slot13 析构（句柄非零→释放＋清零）。
    pub const FN_SLOT13_DTOR: u32 = 0x6f04_25c0;
    /// 空间条目释放（FUN_6f0fa240：[条目+0x40]&0x10000000 清才格清除）。
    pub const FN_SPACE_RELEASE: u32 = 0x6f0f_a240;
    /// 逐格 enter 位旗（add 趟第三参；clear 趟=0）。
    pub const CELL_FLAG_ENTER: u32 = 0x100_0000;
    /// div32 位门常量一（WS16 正名：`v+0xfd000000`＝借位探针（6<<23，与 v
    /// 同号翻转者＝bits<0x03000000 下溢归零域）——原「clamp 公式组」沿留
    /// 2026-12-11 WSIM-W3 按 R232 定谳正名落注）。
    pub const CLAMP_CONST_A: u32 = 0xfd00_0000;
    /// div32 位门常量二（WS16 正名：`v+0xfd800000`＝指数域减 5＝÷32 位型；
    /// ±Inf/NaN 走此位型＝引擎真实退化形，不得当浮点除法建模）。
    pub const CLAMP_CONST_B: u32 = 0xfd80_0000;
    /// 'lga+' 会话对象魔数（`[obj+0xc]==0x2b61676c` 门）。
    pub const FOURCC_LGA: u32 = 0x2b61_676c;
}

/// E-0231 增补（WSIM-EV5 R232）§WS18：'lga+' 对象解析链六体登记面
/// （消费窗 R233 WSIM-W3 纯登记零行为——产品区域格效果=既有 BTreeSet 契约
/// 面不变；句柄表/CSiRequest/条目对象=引擎容器域不建模，与
/// [`RegionWriteChainStations`] 的 CProximityMap 条目取舍一致）。
///
/// 权威面＝`docs/evidence/e0231.md`「增补（WSIM-EV5·R232）」§WS18＋
/// `docs/evidence/e0267.md` 增补 c；摘要 `evidence/summaries/
/// e0231-ws16-static.txt` S3（sha256 `7f9477df…9229`，214/214）。
///
/// - **句柄解析器 FUN_6f037350 全形**：句柄域 `DAT_6fbe40a8` {+0x0c 正表,
///   +0x1c 正容量}/{+0x2c 负表,+0x3c 负容量}（负句柄 bit31 清后索引），
///   stride 8 {哨兵,对象}——首 dword==−2＝空哨兵返 0；越界返 0；对象=
///   `[表+4+idx*8]`；**门 `[obj+0x18]==EDX`（类型校验字）** 才返对象否则 0。
///   **体级转录单源=blight_core C-B25**（G2 已档 47 条——同体零复制，
///   const join `HANDLE_RESOLVE_BODY` 测试锁）；WS13 CreateRegion 链的
///   `[obj+0xc]=='lga+'` 门=解析成功后的调用侧再验；
/// - **[obj+0x238] getter FUN_6f108280**（4B `mov eax,[ecx+0x238]; ret`）：
///   callers 恰五站=[`GETTER_CALLERS`]——含 Agile 地图矩形唯一写方
///   0x6f02f680（E-0250G §2.5 写方读 [obj+0x238] 新边）与跨格检测站
///   0x6f11c150（E-0267 §4，[`crate::world_runtime::region_detect::
///   FN_DETECT_STATION`] 同址）；
/// - **可通知旗闭环**：获取侧 `FUN_6f0f96d0`（=FUN_6f0f9680 包装＋
///   `[entry+0x40]|=0x10000000` 置位；callers=[0x6f042790 slot24 写站,
///   0x6f047290 槽重排体]）↔ 释放侧 `FUN_6f0fa240` 检清（同旗域
///   region_detect::obj_flags::NOTIFIABLE——产品级 const join 测试锁）；
/// - **CSiRequest 模板装填 FUN_6f0f9680**：池取 FUN_6f0f8610(1)→模板
///   {+0x1c..+0x28=−1 rect 哨兵×4（E-0267「条目 rect this+0x1c」对合）,
///   +0x2c=空间 mgr（WS16 FUN_6f042b10 EBX 读站来源坐实）,+0x30='lga+'
///   对象,+0x34..+0x40=0}；callers=[FUN_6f0f96d0,FUN_6f10b490]；
/// - **区域槽重排体 FUN_6f047290**（callers=[0x6f046870,0x6f6360d0]）：
///   'lga+' 门→旧槽全走查非零 FUN_6f0fa240 释放镜像→扩容 FUN_6f046aa0
///   （对齐）+FUN_6f046f10→逐槽空/越界 FUN_6f0f96d0(lga,0) 重取→
///   `[条目+0x34]=(mask&0xffffff)|([条目+0x34]&0xff000000)|0x1000000`
///   （24 位掩码+enter 位族旗）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LgaResolveChainStations;

impl LgaResolveChainStations {
    /// 双表句柄解析器（FUN_6f037350；体=[0x6f037350,0x6f0373be)——
    /// **转录单源=blight_core C-B25** `HANDLE_RESOLVE_BODY`，零复制）。
    pub const FN_HANDLE_RESOLVE: u32 = 0x6f03_7350;
    /// 句柄表单例 `DAT_6fbe40a8`（{+0xc 正表,+0x1c 正容量}/{+0x2c 负表,
    /// +0x3c 负容量}——blight_core `HANDLE_TABLE_SINGLETON` 同址）。
    pub const HANDLE_TABLE_SINGLETON: u32 = 0x6fbe_40a8;
    /// `[ECX+0x238]` getter（FUN_6f108280，4B）。
    pub const FN_SPACE_MGR_GETTER: u32 = 0x6f10_8280;
    /// getter callers 恰五站（WS18；序=摘要行）：Agile 地图矩形写方／
    /// slot24 句柄写站／区域槽重排体／代理 init（双条目 +0x94/+0x98）／
    /// 跨格检测站（E-0267 §4）。
    pub const GETTER_CALLERS: [u32; 5] = [
        0x6f02_f680,
        0x6f04_2790,
        0x6f04_7290,
        0x6f10_b490,
        0x6f11_c150,
    ];
    /// 可通知旗获取侧置位壳（FUN_6f0f96d0＝FUN_6f0f9680 包装＋
    /// `[entry+0x40]|=0x10000000`；callers=[0x6f042790,0x6f047290]）。
    pub const FN_NOTIFY_ACQUIRE: u32 = 0x6f0f_96d0;
    /// 可通知旗位（`[entry+0x40]` bit28；获取侧置位↔释放侧
    /// [`RegionWriteChainStations::FN_SPACE_RELEASE`] 检清闭环；
    /// 同旗域=`crate::world_runtime::region_detect::obj_flags::NOTIFIABLE`）。
    pub const NOTIFY_FLAG: u32 = 0x1000_0000;
    /// CSiRequest 模板装填（FUN_6f0f9680；+池取 FUN_6f0f8610(1)）。
    pub const FN_CSI_REQUEST_FILL: u32 = 0x6f0f_9680;
    /// CSiRequest 池取站（FUN_6f0f8610(1)——**WS21/R234 体已开**＝区域条目
    /// 池取原语（池=CIpse mgr+0x5d8、CPmRegion@NIpse、默认特征字
    /// 'amp^'/'rmp^'）；登记面正文=`crate::world_runtime::world_sim_sub::
    /// region_pool`）。
    pub const FN_CSI_REQUEST_POOL: u32 = 0x6f0f_8610;
    /// CSiRequest rect 哨兵值（+0x1c/+0x20/+0x24/+0x28 四槽=−1）。
    pub const CSI_REQUEST_RECT_SENTINEL: i32 = -1;
    /// CSiRequest rect 哨兵槽区间（+0x1c..+0x28）与 mgr/对象槽
    /// （+0x2c=空间 mgr、+0x30='lga+' 对象、+0x34..+0x40=0）。
    pub const CSI_REQUEST_SLOT_RECT: u32 = 0x1c;
    pub const CSI_REQUEST_SLOT_MGR: u32 = 0x2c;
    pub const CSI_REQUEST_SLOT_LGA_OBJ: u32 = 0x30;
    /// 区域槽重排体（FUN_6f047290）。
    pub const FN_SLOT_REBUILD: u32 = 0x6f04_7290;
    /// 槽重排体 callers 恰两站（体未开＝沿留）。
    pub const SLOT_REBUILD_CALLERS: [u32; 2] = [0x6f04_6870, 0x6f63_60d0];
    /// 槽重排尾段格旗律：`[条目+0x34]=(mask&0xffffff)|高字节|0x1000000`
    /// （24 位掩码+enter 位族旗＝[`RegionWriteChainStations::CELL_FLAG_ENTER`]）。
    pub const SLOT_REBUILD_ENTRY_FLAG_SLOT: u32 = 0x34;
    /// 扩容对（FUN_6f046aa0 对齐／FUN_6f046f10——**WS21/R234 体已开**：
    /// [1,64] 钳 po2 地板＋CPmRegion\* 槽数组重分配；建模/登记正文=
    /// `crate::world_runtime::world_sim_sub::region_pool`）。
    pub const FN_SLOT_GROW_ALIGN: u32 = 0x6f04_6aa0;
    pub const FN_SLOT_GROW_COPY: u32 = 0x6f04_6f10;
}

/// 注册侧 rect→空间写链审计记录（E-0267b 七站消费面：`RegionAddRect`/
/// `RegionClearRect` native 逐站序＋逐格旗——[`RegionWriteChainStations`]）。
///
/// 格效果承载=既有 C7 契约面（[`GeomRegionStore::set_rect`] 的 BTreeSet 语义
/// 零变化）；本记录=引擎站序审计面（native→042b10→041c60→0fa0c0 逐格
/// flag）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegionRectWriteRecord {
    /// region 句柄（native 首参；ECX=FUN_6f1d12d0 解析对象）。
    pub region_handle: i32,
    /// add 趟（`RegionAddRect`）/clear 趟（`RegionClearRect`）。
    pub add: bool,
    /// 逐格旗（`FUN_6f0fa0c0` 第三参 `-(p2!=0)&0x1000000`：add→`0x1000000`
    /// enter 位／clear→0）。
    pub cell_flag: u32,
    /// 视窗钳制是否生效（`FUN_6f0fa0c0` [mgr+0x54..0x60] 面——产品
    /// `region_grid_bounds` 供给时=Some 生效）。
    pub viewport_clamped: bool,
    /// 逐格触及数（`FUN_6f0fa140` 站计数）。
    pub cells_touched: usize,
}

/// 区域对象（`CRegion`，4CC `'+rag'`）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RegionRecord {
    pub handle: i32,
    /// 已纳入格 `(col, row)`。
    pub cells: BTreeSet<(i32, i32)>,
    /// `RemoveRegion` 走 `vt+0x5c`（E-0292 延迟解除请求槽）。
    pub destroy_requested: bool,
}

/// `SetBlightRect` 写操作日志条目（C8.1 对拍＋U3 视觉刷新边界＋E-0278 增补
/// （JGAP-EV）§Q5 本体升级，2026-12-07 JGAP-Q6-W）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlightWriteRecord {
    pub player_slot: i32,
    /// 玩家掩码（本体 0x6f1f406e..0x6f1f4081：slot byte→`1u16<<(slot&31)`
    /// movzx——刷写原语 value 实参；[`crate::world_runtime::player_trig_geom::
    /// blight_core::blight_slot_mask`] 形）。
    pub player_mask: u32,
    /// 对齐后的 `[min_y, min_x, max_y, max_x]`。
    pub aligned_rect: [f32; 4],
    /// 固定寻路位 `0x20`（`0x6f472713: mov dl, 0x20`）。
    pub path_bit: u8,
    pub add_blight: bool,
    /// 布防门控（`0x6f47276a: test eax,eax; je`——add≠0 才布防
    /// `0x6f02f3f0(0x4fb0000, callback 0x6f472880)`；消费域＝事件系统沿留）。
    pub event_armed: bool,
    /// 刷写原语钳后格界 `[x0, y0, x1, y1]`（`0x6f473a70` cells_clamped——
    /// 负→0、上界 [W-1]/[H-1]；记录面，格效果沿既有 C8.1 round 口径）。
    pub brush_cells: [i32; 4],
}

/// P4 几何/区域/荒地/高度采样扩展仓库。
#[derive(Debug, Clone, Default)]
pub struct GeomRegionStore {
    pub regions: BTreeMap<i32, RegionRecord>,
    pub next_region_handle: i32,
    /// 可选区域格网裁剪边界 `(min_col, min_row, max_col, max_row)`
    /// （E-0267b 视窗钳制 `[空间 mgr+0x54/0x58/0x5c/0x60]` 面——`FUN_6f0fa0c0`
    /// 越界格不触；`None` 时不额外裁剪）。
    pub region_grid_bounds: Option<(i32, i32, i32, i32)>,
    /// 注册侧写链审计（E-0267b 七站消费；`set_rect` 逐调用追加——格效果零变化）。
    pub region_rect_log: Vec<RegionRectWriteRecord>,
    /// `SetBlightRect` 对齐写记录与荒地 128 格集合。
    pub blight_log: Vec<BlightWriteRecord>,
    /// 荒地 128 格玩家掩码格网（BLIGHT-W2 R160 C-B2 升级：引擎 blight/雾
    /// 格网 u16 cell 位型稀疏承载——值=玩家位 OR 形〔bit15 业务名沿留、产品
    /// 恒 0〕；置位 `|=mask` 多玩家位共存、清除 `&=0x8000` 清全部玩家位；
    /// 空掩码删条目。只写域——真值面=共享寻路格网 bit 0x20）。
    pub blight_cells: BTreeMap<(i32, i32), u16>,
    /// `0x6f473a70` 刷写原语站记录（SetBlightRect 升级域；SetBlightLoc 臂
    /// 刷写面经 blight_loc_log 承载——行填 callee 体未逐＝行站实参记录）。
    pub blight_brush_log: Vec<crate::world_runtime::player_trig_geom::blight_core::BlightBrushCall>,
    /// `FUN_6f472160` SetBlightLoc 写方核站级转录记录（E-0278 增补（JGAP-EV）
    /// §Q5＋JGAP-Q6-W 补录；tile 核体未逐＝依赖接口登记）。
    pub blight_loc_log:
        Vec<crate::world_runtime::player_trig_geom::blight_core::BlightLocWriteRecord>,
    /// `GetLocationZ` 显式地形高度采样表（键 = `(x.to_bits(), y.to_bits())`，优先于默认 0.0）。
    pub terrain_z_samples: BTreeMap<(u32, u32), f32>,
    /// `GetLocationZ` 显式可行走装饰物高度表（`Some(z)` 时取 `max(terrain_z, z)`）。
    pub walkable_z_samples: BTreeMap<(u32, u32), f32>,
    /// 若无逐点注入，可选固定测试回调值（`None` 时回落地形格或 0.0f）。
    pub default_terrain_z: Option<f32>,
    pub default_walkable_z: Option<f32>,
}

impl GeomRegionStore {
    pub fn new() -> Self {
        Self {
            next_region_handle: REGION_HANDLE_BASE,
            ..Self::default()
        }
    }

    pub fn create_region(&mut self) -> i32 {
        let h = self.next_region_handle;
        self.next_region_handle = self.next_region_handle.wrapping_add(1);
        self.regions.insert(
            h,
            RegionRecord {
                handle: h,
                cells: BTreeSet::new(),
                destroy_requested: false,
            },
        );
        h
    }

    pub fn remove_region(&mut self, handle: i32) -> bool {
        if let Some(r) = self.regions.get_mut(&handle) {
            r.destroy_requested = true;
            true
        } else {
            false
        }
    }

    #[inline]
    fn cell_in_bounds(&self, col: i32, row: i32) -> bool {
        match self.region_grid_bounds {
            Some((c0, r0, c1, r1)) => col >= c0 && col < c1 && row >= r0 && row < r1,
            None => true,
        }
    }

    pub fn set_cell(
        &mut self,
        handle: i32,
        x: f32,
        y: f32,
        map_min_x: f32,
        map_min_y: f32,
        add: bool,
    ) -> Option<(i32, i32)> {
        let cell = world_to_region_cell(x, y, map_min_x, map_min_y);
        if !self.cell_in_bounds(cell.0, cell.1) {
            return None;
        }
        let rec = self.regions.get_mut(&handle)?;
        if add {
            rec.cells.insert(cell);
        } else {
            rec.cells.remove(&cell);
        }
        Some(cell)
    }

    pub fn set_rect(
        &mut self,
        handle: i32,
        rect: RectRecord,
        map_min_x: f32,
        map_min_y: f32,
        add: bool,
    ) -> usize {
        let (mut c0, mut r0, mut c1, mut r1) = region_rect_cell_bounds(rect, map_min_x, map_min_y);
        let mut viewport_clamped = false;
        if let Some((bc0, br0, bc1, br1)) = self.region_grid_bounds {
            c0 = c0.max(bc0);
            r0 = r0.max(br0);
            c1 = c1.min(bc1);
            r1 = r1.min(br1);
            viewport_clamped = true;
        }
        if c0 >= c1 || r0 >= r1 {
            self.region_rect_log.push(RegionRectWriteRecord {
                region_handle: handle,
                add,
                cell_flag: if add {
                    RegionWriteChainStations::CELL_FLAG_ENTER
                } else {
                    0
                },
                viewport_clamped,
                cells_touched: 0,
            });
            return 0;
        }
        // 防极端非真实大矩形在单测中无限循环（游戏标准地图上限 512×512 格×4）。
        let max_span = 4096_i32;
        if c1.saturating_sub(c0) > max_span || r1.saturating_sub(r0) > max_span {
            self.region_rect_log.push(RegionRectWriteRecord {
                region_handle: handle,
                add,
                cell_flag: if add {
                    RegionWriteChainStations::CELL_FLAG_ENTER
                } else {
                    0
                },
                viewport_clamped,
                cells_touched: 0,
            });
            return 0;
        }
        let Some(rec) = self.regions.get_mut(&handle) else {
            return 0;
        };
        let mut touched = 0usize;
        for row in r0..r1 {
            for col in c0..c1 {
                if add {
                    rec.cells.insert((col, row));
                } else {
                    rec.cells.remove(&(col, row));
                }
                touched += 1;
            }
        }
        // 写链审计（E-0267b：native→042b10→041c60→0fa0c0 逐格 flag——格效果零变化）。
        self.region_rect_log.push(RegionRectWriteRecord {
            region_handle: handle,
            add,
            cell_flag: if add {
                RegionWriteChainStations::CELL_FLAG_ENTER
            } else {
                0
            },
            viewport_clamped,
            cells_touched: touched,
        });
        touched
    }

    pub fn is_point_in_region(
        &self,
        handle: i32,
        x: f32,
        y: f32,
        map_min_x: f32,
        map_min_y: f32,
    ) -> bool {
        let Some(rec) = self.regions.get(&handle) else {
            return false;
        };
        let cell = world_to_region_cell(x, y, map_min_x, map_min_y);
        rec.cells.contains(&cell)
    }

    /// `GetLocationZ`（`0x6f1e3280 -> 0x6f6320b0`，C3.1..C3.3）：`max(terrain_z, walkable_z)`。
    pub fn query_location_z(&self, x: f32, y: f32) -> f32 {
        let key = (x.to_bits(), y.to_bits());
        let terrain_z = self
            .terrain_z_samples
            .get(&key)
            .copied()
            .or(self.default_terrain_z)
            .unwrap_or(0.0);
        let walkable = self
            .walkable_z_samples
            .get(&key)
            .copied()
            .or(self.default_walkable_z);
        match walkable {
            Some(wz) if wz > terrain_z => wz,
            _ => terrain_z,
        }
    }

    /// `SetBlightRect`（`0x6f1f4030 -> 0x6f472530`，C8.1＋E-0278 增补
    /// （JGAP-EV）§Q5 本体升级：mask=刷写 value 实参、布防仅 add≠0
    /// （`0x6f47276a: test eax,eax; je`）、刷写原语 `0x6f473a70` 站记录）。
    /// `grid_wh`＝寻路格网界（宿主供给——刷写原语钳形）。
    pub fn apply_blight_rect(
        &mut self,
        player_slot: i32,
        player_mask: u32,
        rect: RectRecord,
        add_blight: bool,
        grid_wh: (i32, i32),
    ) -> BlightWriteRecord {
        let aligned = align_blight_rect(rect);
        // 刷写原语站记录（格量化沿既有 C8.1 round 口径——0x6f1ce680 网格
        // 对象原点/缩放未取，不混改格效果；钳形＝blight_brush_6f473a70 单源）。
        let qx = |v: f32| (v / BLIGHT_STEP).round() as i32;
        let brush = crate::world_runtime::player_trig_geom::blight_core::blight_brush_6f473a70(
            grid_wh,
            add_blight,
            player_mask,
            [
                qx(aligned[1]),
                qx(aligned[0]),
                qx(aligned[3]),
                qx(aligned[2]),
            ],
        );
        let brush_cells = brush.cells_clamped;
        self.blight_brush_log.push(brush);
        let rec = BlightWriteRecord {
            player_slot,
            player_mask,
            aligned_rect: aligned,
            path_bit: PATHING_BIT_BLIGHT,
            add_blight,
            event_armed: add_blight,
            brush_cells,
        };
        self.blight_log.push(rec);

        let y0 = (aligned[0] / BLIGHT_STEP).round() as i32;
        let x0 = (aligned[1] / BLIGHT_STEP).round() as i32;
        let y1 = (aligned[2] / BLIGHT_STEP).round() as i32;
        let x1 = (aligned[3] / BLIGHT_STEP).round() as i32;
        if x1.saturating_sub(x0) <= 1024 && y1.saturating_sub(y0) <= 1024 {
            // C-B2 掩码形（R160 FUN_6f2332d0/6f2334f0 per-cell 值语义）。
            let mask16 = player_mask as u16;
            for gy in y0..y1 {
                for gx in x0..x1 {
                    if add_blight {
                        *self.blight_cells.entry((gx, gy)).or_insert(0) |= mask16;
                    } else if let Some(e) = self.blight_cells.get_mut(&(gx, gy)) {
                        *e &= 0x8000;
                        if *e == 0 {
                            self.blight_cells.remove(&(gx, gy));
                        }
                    }
                }
            }
        }
        rec
    }
}

/// E-0231 增补（WSIM-EV6 R234）§WS24：④链 readers 全景——prov lane 域与
/// comp 队列域「同位形异对象」readers 级封闭（消费窗 R236 WSIM-W4 纯登记
/// 零行为；选域原语/快照/排队/撤销/重建=引擎容器域不建模，与
/// [`LgaResolveChainStations`] 条目对象取舍一致）。
///
/// 权威面＝`docs/evidence/e0231.md`「增补（WSIM-EV6·R234）」§WS24＋
/// e0250e-bodies-asm（prov 域选域体 9 条在档）；摘要 `evidence/summaries/
/// e0231-ev6-static.txt` S4（sha256 `592402b7…df31d`，205/205）。
///
/// - **同位形坐实（体级第三重）**：prov 域选域 `FUN_6f108da0`（`test
///   [arg+0x14],0x80000000`→`lea eax,[ecx+0x14]`/`[ecx+0x68]`，ECX=mgr）↔
///   comp 域选队 `FUN_6f1064a0`（`in_ECX+0xbc`/bit31→`in_ECX+0x110`）——
///   同 test 位形、同 ECX=mgr 基址、偏移域异（**0x14/0x68 时钟头 vs
///   0xbc/0x110 请求队列**）；位形家族另承载＝camstate tween_registry
///   桶位（`test [attr+0x14],0x80000000`）——各域各注其址有意不合并；
/// - **readers 全景域封闭**：prov 恰 9 站∩comp 恰 8 站=∅——「同位形异对象」
///   域分界 readers 级闭合（R232 消费注记十收口）；
/// - 队槽 const join：prov lane 域=族2 主/伴队（+0x14/+0x68）、comp 队列域=
///   族3 主/伴队（+0xbc/+0x110）＝`crate::world_runtime::world_sim_sub::
///   rebuild_flush::REBUILD_FLUSH_PASSES` 槽位行（族2/族3 两趟对）同域；
/// - lane 写站＝WS12 walker 体在档（[lane+0x40] walker last）——readers 侧
///   零新增写站；bit31（[prov+0x14]/[comp+0x14]）自身写方＝e0250e 在档残余
///   维持未取（RMW 全域狩猎=面外登记）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProvCompReaderDomains;

impl ProvCompReaderDomains {
    /// prov lane 域选域原语（FUN_6f108da0——e0250e 9 条在档）。
    pub const FN_PROV_LANE_SELECTOR: u32 = 0x6f10_8da0;
    /// prov lane 域读者恰 9 站（摘要 S4.callers_6f108da0_9 逐站序）。
    pub const PROV_LANE_READERS: [u32; 9] = [
        0x6f10_8de0, // 选域+FUN_6f1095f0 合成插入臂
        0x6f10_8e10, // 选域+合成（在档）
        0x6f10_8e40, // 快照出参（唯一 caller=FN_ANCHOR_SYNC 在档坐实）
        0x6f10_9e40, // 排队体（旧条目 |=0x10000→钳 eps→[lane+0x50]++→soft_add→插入→[prov+0x1c]）
        0x6f10_9ef0, // 撤销体（旗 0x40000→FUN_6f10afe0／0x20000→FUN_6f10af80）
        0x6f10_a480, // 重建体（FUN_6f10a4f0×2＋FUN_6f10a3f0×2→[prov+0x1c]/[+0x20]）
        0x6f10_a830, // 第二槽排队体（[prov+0x20]==0 门→同构插入→[prov+0x20]）
        0x6f11_eb30, // +0xbc 槽域变体（FUN_6f11ee80 批量→清→重建单条目）
        0x6f11_f280, // +0xbc 槽域排队体（旧条目 +0x12 字节&1 门＋due 门）
    ];
    /// comp 队列域选队原语（FUN_6f1064a0——WS24 本窗体级＝同位形第三重）。
    pub const FN_COMP_QUEUE_SELECTOR: u32 = 0x6f10_64a0;
    /// comp 队列域读者恰 8 站（摘要 S4.callers_6f1064a0_8 逐站序）。
    pub const COMP_QUEUE_READERS: [u32; 8] = [
        0x6f10_64c0, // 选队+FUN_6f109560 合成插入臂（↔prov 0x6f108de0 同构）
        0x6f10_64f0, // 快照喂入 [q+0x40]/[q+0x44]→FUN_6f109560
        0x6f10_6520, // 快照出参（callers=[FUN_6f11fba0,FUN_6f120130] 在档一致零重证）
        0x6f11_df40, // 排队体（插入原语 FUN_6f11e410↔prov FUN_6f10aa60 同构）
        0x6f11_e260, // 重建体（FUN_6f11e1d0×2↔prov 0x6f10a480 同构）
        0x6f11_dfc0, // 在档
        0x6f11_fba0, // 在档
        0x6f12_0130, // 在档
    ];
    /// 快照喂入槽对（comp 域 [q+0x40]/[q+0x44]——prov 域镜像出参同形）。
    pub const COMP_SNAPSHOT_FEED_SLOTS: [u32; 2] = [0x40, 0x44];
    /// 插入原语对（prov=FUN_6f10aa60／comp=FUN_6f11e410——同构对）。
    pub const INSERT_PRIMITIVES: (u32, u32) = (0x6f10_aa60, 0x6f11_e410);
    /// 撤销旗（条目+0x10 `|=0x10000`——两侧一致）。
    pub const UNDO_FLAG: u32 = 0x1_0000;
    /// 钳 eps cell（排队体 `DAT_6fb59394`——两域同 cell）。
    pub const QUEUE_EPS_CELL: u32 = 0x6fb5_9394;
    /// 锚同步宿主（FUN_6f10d7e0——callers 恰三＝e0250 L481 调用站
    /// 0x6f10cbbd/0x6f10d6b0/0x6f10eae7 的宿主函数定谳；E-0250 C10 仿射写尾
    /// 同址域，motion_exec 在档）。
    pub const FN_ANCHOR_SYNC: u32 = 0x6f10_d7e0;
    /// 锚同步宿主 callers 恰三（摘要 S4.callers_6f10d7e0_3）。
    pub const ANCHOR_SYNC_CALLERS: [u32; 3] = [0x6f10_cb20, 0x6f10_d6a0, 0x6f10_ea90];
    /// prov+0x88 解引用装载的锚同步前置（FUN_6f10d6a0＝三 caller 之一；
    /// 登记面正文=`crate::world_runtime::world_sim_sub::region_pool::
    /// FN_PROXY_ANCHOR_SYNC`）。
    pub const ANCHOR_SYNC_PROXY_RESET_CALLER: u32 = 0x6f10_d6a0;
    /// 第五镜像=出参形面（comp 快照出参 0x6f106520；prov 侧快照面
    /// 0x6f108e40/0x6f108e10 同形——证据按「形」登记未钉逐站伙伴＝不造）。
    pub const SNAPSHOT_OUTPARAM_FACE: (u32, u32) = (0x6f10_6520, 0x6f10_8e40);

    /// 四对显式镜像（逐对同构——WS24 定谳行地址序；第五对=出参形面
    /// [`SNAPSHOT_OUTPARAM_FACE`]）。返回 (prov 站, comp 站)。
    #[must_use]
    pub fn mirror_pairs() -> [(u32, u32); 4] {
        [
            (0x6f10_8de0, 0x6f10_64c0), // 选域+合成插入臂
            (0x6f10_8e40, 0x6f10_64f0), // 快照出参↔快照喂入（定谳行配对）
            (0x6f10_9e40, 0x6f11_df40), // 排队体
            (0x6f10_a480, 0x6f11_e260), // 重建体
        ]
    }

    /// 域封闭谓词（prov readers ∩ comp readers＝∅——WS24 定谳；测试按
    /// [`PROV_LANE_READERS`]×[`COMP_QUEUE_READERS`] 机械复数）。
    #[must_use]
    pub fn domains_disjoint() -> bool {
        Self::PROV_LANE_READERS
            .iter()
            .all(|p| !Self::COMP_QUEUE_READERS.contains(p))
    }
}
