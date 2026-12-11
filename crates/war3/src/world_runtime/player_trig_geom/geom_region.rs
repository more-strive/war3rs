//! E-0327 契约 P4：组/点/矩形/区域/荒地几何与空间核（对拍 C1–C8）。
//! E-0267 增补 b（WSIM-EV4 R230）注册侧 rect→空间写链七站锚与写链审计面
//! 消费（对局台账 R231 WSIM-W2 纯消费写码窗；详见 [`REGION_WRITE_CHAIN`]）。
//!
//! - `Rect` 中心：`soft_mul(soft_add(min, max), 0.5f)`；
//! - `SetRect` / `SetRectFromLoc` / `RectFromLoc`：先经 `TerrainDomain::clamp_xy` 钳位至
//!   `[min, max - 32.0f]` 再 `min/max` 折叠；`MoveRectTo` / `MoveRectToLoc`：**不钳位**；
//! - `Region`（4CC `'+rag'`）：格坐标量化 `trunc(floor(flush_div32(soft_sub(v, origin))))`；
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

/// `Region` 单轴格量化（`0x6f042840`）：`trunc(floor(flush_div32(soft_sub(v, origin))))`。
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
///   mgr=`DAT_6fbb82bc` +0x6c/+0x70 基准 cell 四读＋clamp 公式组
///   〔`0xfd000000`/`0xfd800000` 常量；**原式登记未逐位展开＝沿留**，
///   mgr+0x6c/0x70 基准 cell 语义未钉——手抄公式须机械对拍纪律适用，不转录〕）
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
/// FUN_6f0f96d0/FUN_6f108280 体未开＝沿留。
///
/// 释放镜像：slot13 析构 `FUN_6f0425c0`（句柄非零→`FUN_6f0fa240`＋清零）→
/// `FUN_6f0fa240`＝`[条目+0x40]&0x10000000` 清才格清除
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
    /// 空间写核（FUN_6f042b10：[region+0x20] 句柄读＋mgr+0x6c/0x70 基准 cell
    /// ＋clamp 公式组〔原式沿留〕）。
    pub const FN_SPACE_WRITE_CORE: u32 = 0x6f04_2b10;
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
    /// clamp 公式组常量（原式登记未逐位展开＝沿留，不转录公式）。
    pub const CLAMP_CONST_A: u32 = 0xfd00_0000;
    /// clamp 公式组常量二（原式登记未逐位展开＝沿留）。
    pub const CLAMP_CONST_B: u32 = 0xfd80_0000;
    /// 'lga+' 会话对象魔数（`[obj+0xc]==0x2b61676c` 门）。
    pub const FOURCC_LGA: u32 = 0x2b61_676c;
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
