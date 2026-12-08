//! 刷新走查器 `FUN_6f7414b0`（E-0300 增补（SPLAT-EV）D 节消费·SPLAT-W2 窗；
//! 执行台 V8 对拍＋static S18＋raw 体伪码逐句；零新 REA job）。
//!
//! # 证据契约（raw 体 `out-20261123025345-e0300j-drawpins-z3sw.json` batch_decompile
//! 0x6f7414b0，与 D 节文字逐句一致）
//!
//! `FUN_6f7414b0(ecx=宿主, &视域)` ret 4——唯一调用方站 `FUN_6f714d10@0x6f714d7b`
//! （每帧地形更新内，视域实参＝[宿主+0x838]）。遍历 `[宿主+0x2c8]` 计数 ×
//! `[宿主+0x2cc]` 数组（步长 0xa0）：
//!
//! 1. bit0（active）失→跳（旗不动）；
//! 2. bit1（可见 0x2）失→`flags &= ~0x4`（0xfffffffb）跳——**含脏槽**（隐藏脏槽
//!    不填充、脏位保留）；
//! 3. bit3（脏 0x8）→[`vertex_fill::fill`]（尾调 bit10 逐顶点色）→`flags &= ~0x8`
//!    （填充后读回清位——填充体不动 flags，等价）；
//! 4. [`aabb_overlap`]（`FUN_6f6efef0`：读槽界 +0x30..+0x3c 与视域 {+0 x0,y0;
//!    +0xc x1,y1}；**四比较式＝summary 级钉**，逐式转录沿留——产品按标准交叠形
//!    承载并以 V8 行为钉对拍）假→`flags &= ~0x4`；
//! 5. [`block_no`]（`FUN_6f722b10(&槽+0xc)`）→块记录 `[宿主+0x104]+块号×0x94` 的
//!    `+0x4e` bit0 块可见门假→`flags &= ~0x4`；
//! 6. 视锥（`FUN_6f6eff30` 六平面，**真体未逐面**→[`WalkInputs::frustum`] 显式输入
//!    谓词）假→`flags &= ~0x4`；真→`flags |= 0x4`（bit2 本帧可视）。
//!
//! 派生式（D 节钉＋V8 行为钉）：块号＝`(x−x_min)/512` 截断、逐轴钳
//! `[0,(cells−1)>>2]`，块号＝`by×(((cols−1)>>2)+1)+by 步`（V8：cols=16、
//! x_min=−1024、槽位 (10,10)→bx=by=2、idx=by×4+bx=10）。除式形态
//! （`/512` 截断 vs `×0.0078125` 移位）向量语域等价，逐指令形态沿留。
//!
//! # S4b / SPLAT-EV2 §B 单槽站 `FUN_6f7373d0(宿主, idx)` 与站 21 AOE 目标指示圈强刷边界
//!
//! 双通道全镜像普查定谳（E-0300 增补十五 §B／§D.2／§E 契约 S-EV2-2，static B1–B6＋E4）：
//! - `FUN_6f740f10` 恰 2 处 E8 调用（`0x6f7373e7` 单槽站、`0x6f7414e9` 走查器）、零 DWORD；
//! - `FUN_6f7373d0`（18 条，**无任何分支/门/越界检查、不清 bit3 脏位**，先 `6f740f10` 后
//!   `6f737310`，E4 真字节 `flags_after == 0x9`）恰 1 处 E8 调用 `FUN_6f76f190@0x6f76f198`；
//! - `FUN_6f76f190` 恰 1 处 E8 调用层 21 处理器 `0x6f363289@0x6f3632a7`（门 `[esi+0x300]!=-1 ∧
//!   [esi+0x2fc]!=0`）；
//! - 实名定谳：`[CWorldFrameWar3+0x300]`＝技能范围（AOE）目标指示圈（class 5）槽柄、
//!   `[+0x2fc]`＝鼠标位于世界视口内开关（视口进出虚槽 `FUN_6f3679a0@vt[0x6f98dd58]` 置 1／
//!   `FUN_6f367a90@vt[0x6f98dd5c]` 清 0）、`[+0x2f8]`＝互斥建筑放置幽灵模型（`FUN_6f36d870`
//!   互斥清 `+0x300=-1`）；光标追踪 `FUN_6f368d60` 按 `z + 10.0f` 调 `FUN_6f76f540` 写位并 `|8`。
//! - 帧宿主强刷边界由 [`force_refresh_station21`] 强制守门：仅层 21 `SplatStation::SingleSlot`
//!   且 `single_slot_enabled ∧ single_slot.is_some()` 才执行强刷，其余六站一律结构化拒绝。

use crate::render::frame_splat::SplatStation;
use crate::render::terrain_cliff_fallback::vertex_color::ColorInputs;
use crate::render::terrain_cliff_fallback::vertex_fill::{fill, TerrainGrid};
use crate::render::terrain_cliff_fallback::{
    FallbackRegistry, TextureInstall, CLASS_MARKER_5, SLOT_ACTIVE, SLOT_GATE_20, SLOT_MARKED,
    SLOT_SHOWN, SLOT_SUB200, SLOT_VISIBLE, SLOT_WATER_ALPHA,
};

/// `FUN_6f7414b0`（刷新走查器）。
pub const FN_WALKER: u32 = 0x6f74_14b0;
/// 唯一调用方站（`FUN_6f714d10@0x6f714d7b`，每帧地形更新内；static S4／B4）。
pub const WALKER_ONLY_CALLER: u32 = 0x6f71_4d7b;
/// `FUN_6f6efef0`（AABB 交叠；四比较式 summary 级钉）。
pub const FN_AABB_OVERLAP: u32 = 0x6f6e_fef0;
/// `FUN_6f722b10`（块号）。
pub const FN_BLOCK_NO: u32 = 0x6f72_2b10;
/// `FUN_6f6eff30`（六平面视锥；真体未逐面→显式输入）。
pub const FN_FRUSTUM: u32 = 0x6f6e_ff30;
/// `FUN_6f7373d0`（单槽站＝强刷＋单槽绘；static S4b／B2）。
pub const FN_SINGLE_SLOT_STATION: u32 = 0x6f73_73d0;
/// `FUN_6f76f190`（单槽站薄壳；唯一调用站 `0x6f3632a7`；static B3）。
pub const FN_SINGLE_SHELL: u32 = 0x6f76_f190;
/// `FUN_6f363289`（帧层 21(0x15) 处理器＝单槽站唯一帧层宿主）。
pub const FN_SINGLE_HANDLER: u32 = 0x6f36_3289;
/// `FUN_6f36d700`（技能 AOE 目标指示圈建/释体，93 条；恰 2 站 `[0x6f38c5c5, 0x6f390c9c]`；static B5）。
pub const FN_AOE_INDICATOR_SET: u32 = 0x6f36_d700;
/// `FUN_6f36d700` 全镜像 2 处调用站（进入／退出技能 AOE 指向模式）。
pub const AOE_INDICATOR_CALLERS: [u32; 2] = [0x6f38_c5c5, 0x6f39_0c9c];
/// `FUN_6f36d870`（建筑幽灵设置体，互斥清 `+0x300=-1`；恰 2 站 `[0x6f38c576, 0x6f390c80]`；static B5）。
pub const FN_BUILD_GHOST_SET: u32 = 0x6f36_d870;
/// `FUN_6f36d870` 全镜像 2 处调用站。
pub const BUILD_GHOST_CALLERS: [u32; 2] = [0x6f38_c576, 0x6f39_0c80];
/// `FUN_6f3679a0`（鼠标进视口虚槽 `vt[0x6f98dd58]`：置 `+0x2fc=1`；static B5）。
pub const FN_VIEWPORT_ENTER: u32 = 0x6f36_79a0;
/// `FUN_6f367a90`（鼠标离视口虚槽 `vt[0x6f98dd5c]`：清 `+0x2fc=0`；static B5）。
pub const FN_VIEWPORT_LEAVE: u32 = 0x6f36_7a90;
/// `FUN_6f368d60`（光标追踪写 `+0x300` 位置，`z+10.0f`→`FUN_6f76f540|8`；4 调用站；static B6）。
pub const FN_CURSOR_TRACK: u32 = 0x6f36_8d60;
/// `FUN_6f368d60` 全镜像 4 处调用站（static B6）。
pub const CURSOR_TRACK_CALLERS: [u32; 4] = [0x6f36_7a17, 0x6f36_8185, 0x6f36_85ae, 0x6f36_ecd1];
/// 光标追踪 z 抬升偏移 `[0x6f97b4a0]`＝`10.0f`（static B6）。
pub const AOE_CURSOR_Z_OFFSET: f32 = 10.0;
/// `CWorldFrameWar3 + 0x2f8`：建筑放置幽灵模型槽偏移（与 `+0x300` 互斥）。
pub const WORLD_FRAME_BUILD_GHOST_OFFSET: u32 = 0x2f8;
/// `CWorldFrameWar3 + 0x2fc`：指针位于世界视口内开关偏移（站 21 门之一）。
pub const WORLD_FRAME_CURSOR_IN_VIEWPORT_OFFSET: u32 = 0x2fc;
/// `CWorldFrameWar3 + 0x300`：技能范围（AOE）目标指示圈 class 5 0xa0 槽柄偏移（站 21 门之一）。
pub const WORLD_FRAME_AOE_SLOT_OFFSET: u32 = 0x300;
/// 块记录步长（`[宿主+0x104]` 数组；E-0268 cell 记录 0x94B 同族）。
pub const BLOCK_RECORD_STRIDE: usize = 0x94;
/// 块记录 `+0x4e` bit0＝块可见门（static S18 字节钉 `test byte ptr [edi+eax+0x4e],1`）。
pub const BLOCK_VIS_OFFSET: usize = 0x4e;
/// 块轴步长（4 格×128）。
pub const BLOCK_STEP: f32 = 512.0;

/// 视域矩形（`&视域`＝[宿主+0x838] 每帧值；{+0 x0,y0; +0xc x1,y1}——运行期实值沿留，
/// 显式输入）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SplatView {
    /// `+0` 视域 x0。
    pub x0: f32,
    /// `+4` 视域 y0。
    pub y0: f32,
    /// `+0xc` 视域 x1。
    pub x1: f32,
    /// `+0x10` 视域 y1。
    pub y1: f32,
}

/// 走查器逐帧显式输入（帧前更新面；引擎在每帧地形更新内消费）。
pub struct WalkInputs<'a> {
    /// 视域矩形（[宿主+0x838]）。
    pub view: SplatView,
    /// 地形网格（角记录显式输入；填充体共用）。
    pub grid: &'a TerrainGrid,
    /// 水层档位 `Some([[宿主+0x310]+0x108])`（水层存在＝`[宿主+0x30c]≠0`）。
    pub water_level: Option<f32>,
    /// 逐顶点色输入（bit10 尾调）。
    pub color: ColorInputs<'a>,
    /// 块可见门（块记录 `+0x4e` bit0；块记录生产方未接＝显式输入）。
    pub block_visible: &'a dyn Fn(u32) -> bool,
    /// 视锥谓词（`FUN_6f6eff30` 真体未逐面→显式输入）。
    pub frustum: &'a dyn Fn(&SplatView) -> bool,
}

/// `FUN_6f6efef0` AABB 交叠（槽界 +0x30..+0x3c 对视域；z 界不参与）。四比较式＝
/// summary 级钉（逐式转录沿留）；产品按标准交叠形承载，行为由 V8 钉对拍
/// （界框 (5000..5256)² 对视域 (−2000..2000)² 不交→假；(10..266)² 交→真）。
pub fn aabb_overlap(
    bounds: &crate::render::terrain_cliff_fallback::SplatBounds,
    view: &SplatView,
) -> bool {
    bounds.x0 <= view.x1 && bounds.x1 >= view.x0 && bounds.y0 <= view.y1 && bounds.y1 >= view.y0
}

/// `FUN_6f722b10(&槽+0xc)` 块号：`(x−x_min)/512` 截断、逐轴钳 `[0,(cells−1)>>2]`、
/// 块号＝`by×块列数+bx`（块列数＝`((cols−1)>>2)+1`；V8 钉 cols=16→块列数 4、
/// (10,10)→idx 10）。除式形态逐指令沿留（向量语域等价）。
pub fn block_no(pos: &[f32; 3], grid: &TerrainGrid) -> u32 {
    let bx = block_axis(pos[0], grid.x_min, grid.cols);
    let by = block_axis(pos[1], grid.y_min, grid.rows);
    let per_row = ((grid.cols - 1) >> 2) + 1;
    by * per_row + bx
}

/// 单轴：`(v−min)/512` 截断、钳 `[0,(cells−1)>>2]`（V8：(10−(−1024))/512=2.0195→2、
/// 钳界 (16−1)>>2=3）。
fn block_axis(v: f32, min: f32, cells: u32) -> u32 {
    let raw = crate::math::cvtt::cvttss2si_i32((v - min) / BLOCK_STEP);
    raw.clamp(0, ((cells - 1) >> 2) as i32) as u32
}

/// `FUN_6f7414b0` 走查器本体：全槽按 D 节六步（见模块头）；写 bit2/bit3，旗外不动。
pub fn refresh(registry: &mut FallbackRegistry, inputs: &WalkInputs) {
    for slot in registry.iter_slots_mut() {
        let f = slot.flags;
        if f & SLOT_ACTIVE == 0 {
            continue; // ①bit0 失→跳（旗不动）
        }
        if f & SLOT_SHOWN == 0 {
            slot.flags = f & !SLOT_VISIBLE; // ②隐藏→清 bit2 跳（脏位保留）
            continue;
        }
        if f & SLOT_MARKED != 0 {
            // ③脏→填充（尾调 bit10 逐顶点色）→清 bit3
            fill(slot, inputs.grid, inputs.water_level, Some(&inputs.color));
            slot.flags &= !SLOT_MARKED;
        }
        // ④AABB ⑤块门 ⑥视锥
        let visible = aabb_overlap(&slot.bounds, &inputs.view)
            && (inputs.block_visible)(block_no(&slot.pos, inputs.grid))
            && (inputs.frustum)(&inputs.view);
        if visible {
            slot.flags |= SLOT_VISIBLE;
        } else {
            slot.flags &= !SLOT_VISIBLE;
        }
    }
}

/// `FUN_6f7373d0(宿主, idx)` 的强刷半边：`idx` 槽无条件 [`fill`]（无视 bit1/bit2/bit3，
/// **不清除 bit3 脏位**，对拍 E4 `flags_after==0x9`；引擎随后 `FUN_6f737310` 单槽绘＝帧带单槽站记录）。
///
/// 帧宿主调用方必须经 [`force_refresh_station21`] 守门：原版双通道普查确认本路径唯一调用方＝
/// 层 21 技能 AOE 目标指示圈（class 5），其余六站严禁调用。槽空返 `false`。
pub fn force_refresh(
    registry: &mut FallbackRegistry,
    idx: usize,
    grid: &TerrainGrid,
    water_level: Option<f32>,
    color: Option<&ColorInputs>,
) -> bool {
    match registry.slot_mut(idx) {
        Some(slot) => {
            fill(slot, grid, water_level, color);
            true
        }
        None => false,
    }
}

/// 站 21 强刷边界拒绝原因（E-0300 增补十五 §B／§E 契约 S-EV2-2）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForceRefreshBoundaryError {
    /// 非站 21（前六站 19/3/8/17/4/7 严禁调用强刷半边，仅经走查器 `FUN_6f7414b0` 刷新）。
    NotStation21 { station: SplatStation },
    /// 站 21 门关闭（`[CWorldFrameWar3+0x2fc]==0`，指针不在视口内）。
    GateDisabled,
    /// 站 21 槽未在场（`[CWorldFrameWar3+0x300]==-1` 或槽已被释放/越界）。
    SlotMissing,
}

impl std::fmt::Display for ForceRefreshBoundaryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotStation21 { station } => write!(
                f,
                "walk::force_refresh 仅允许站 21 单槽 AOE 目标指示圈，禁止用于 {:?}（层 {}）",
                station,
                station.layer()
            ),
            Self::GateDisabled => write!(f, "站 21 强刷门关（[CWorldFrameWar3+0x2fc]==0）"),
            Self::SlotMissing => write!(f, "站 21 单槽缺席或越界（[CWorldFrameWar3+0x300]==-1）"),
        }
    }
}

impl std::error::Error for ForceRefreshBoundaryError {}

/// 帧宿主层 21 强制守门强刷入口（契约 S-EV2-2；对拍 E4）：
/// - 仅当 `station == SplatStation::SingleSlot`（层 21）放行，其余六站返回
///   [`ForceRefreshBoundaryError::NotStation21`]；
/// - 仅当 `single_slot_enabled`（`[+0x2fc]!=0`）且 `single_slot == Some(idx)` 时调
///   [`force_refresh`]（无视 bit1/2/3、**不清 bit3 脏位**）；否则返回结构化拒绝。
pub fn force_refresh_station21(
    station: SplatStation,
    single_slot_enabled: bool,
    single_slot: Option<usize>,
    registry: &mut FallbackRegistry,
    grid: &TerrainGrid,
    water_level: Option<f32>,
    color: Option<&ColorInputs>,
) -> Result<usize, ForceRefreshBoundaryError> {
    if station != SplatStation::SingleSlot {
        return Err(ForceRefreshBoundaryError::NotStation21 { station });
    }
    if !single_slot_enabled {
        return Err(ForceRefreshBoundaryError::GateDisabled);
    }
    let idx = single_slot.ok_or(ForceRefreshBoundaryError::SlotMissing)?;
    if force_refresh(registry, idx, grid, water_level, color) {
        Ok(idx)
    } else {
        Err(ForceRefreshBoundaryError::SlotMissing)
    }
}

/// `CWorldFrameWar3` 站 21 技能 AOE 目标指示圈与互斥建筑幽灵边界（`+0x2f8/+0x2fc/+0x300`；
/// E-0300 增补十五 §B 五写方静态闭环，static B5–B6）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AoeTargetIndicator {
    /// `+0x2f8`：建筑放置幽灵是否在场（与 `+0x300` 互斥）。
    pub build_ghost_active: bool,
    /// `+0x2fc`：光标位于世界视口内开关（视口进出虚槽 `6f3679a0`/`6f367a90` 置清）。
    pub cursor_in_viewport: bool,
    /// `+0x300`：技能 AOE 目标指示圈 class 5 0xa0 槽柄（原版 `-1` 为 `None`）。
    pub aoe_slot: Option<usize>,
}

impl AoeTargetIndicator {
    /// `FUN_6f35efb0` ctor 初态（`+0x2f8=0, +0x2fc=0, +0x300=-1`）。
    pub const fn new() -> Self {
        Self {
            build_ghost_active: false,
            cursor_in_viewport: false,
            aoe_slot: None,
        }
    }

    /// `FUN_6f36d700`（进入技能 AOE 指向模式）：互斥清除建筑幽灵 `+0x2f8` 与旧 `+0x300`，
    /// 建 `CLASS_MARKER_5`（type=5）槽并按 `FUN_6f76f4e0(slot, 1, 0)` 置 bit9 清 bit10；
    /// 视口命中时置 `+0x2fc=1`。返回新槽号。
    #[allow(clippy::too_many_arguments)]
    pub fn enter_aoe_mode(
        &mut self,
        registry: &mut FallbackRegistry,
        file: &str,
        diameter: f32,
        pos: [f32; 3],
        in_viewport: bool,
        install_texture: &mut TextureInstall,
    ) -> Option<usize> {
        self.build_ghost_active = false;
        if let Some(old) = self.aoe_slot.take() {
            registry.remove(old);
        }
        let radius = diameter * 0.5_f32;
        let idx = registry.create_slot(
            CLASS_MARKER_5,
            file,
            [diameter, diameter],
            [radius, radius],
            pos,
            install_texture,
        )?;
        // FUN_6f76f4e0(slot, 1, 0)：置 bit9(水上) 清 bit10(水上 alpha)
        if let Some(slot) = registry.slot_mut(idx) {
            slot.flags |= SLOT_SUB200;
            slot.flags &= !SLOT_WATER_ALPHA;
        }
        self.aoe_slot = Some(idx);
        self.cursor_in_viewport = in_viewport;
        Some(idx)
    }

    /// `FUN_6f36d700(NULL)`（退出技能 AOE 指向模式）：释放 `+0x300` 槽置 `None`。
    pub fn exit_aoe_mode(&mut self, registry: &mut FallbackRegistry) {
        if let Some(old) = self.aoe_slot.take() {
            registry.remove(old);
        }
    }

    /// `FUN_6f36d870`（进入建筑幽灵放置模式）：互斥释放 `+0x300=-1` 并置 `+0x2f8` 激活。
    pub fn enter_build_ghost_mode(&mut self, registry: &mut FallbackRegistry) {
        self.exit_aoe_mode(registry);
        self.build_ghost_active = true;
    }

    /// `FUN_6f3679a0@vt[0x6f98dd58]`（鼠标进视口）：仅当目标模式有效且
    /// `+0x2f8!=0 || +0x300!=-1` 时置 `+0x2fc=1`。
    pub fn on_viewport_enter(&mut self, target_mode_active: bool) {
        if target_mode_active && (self.build_ghost_active || self.aoe_slot.is_some()) {
            self.cursor_in_viewport = true;
        }
    }

    /// `FUN_6f367a90@vt[0x6f98dd5c]`（鼠标离视口）：清 `+0x2fc=0`。
    pub fn on_viewport_leave(&mut self) {
        self.cursor_in_viewport = false;
    }

    /// `FUN_6f368d60`（光标追踪写 `+0x300` 位置）：写 `[x, y, z + 10.0f]` 并 `|8` 置脏。
    pub fn track_cursor(&self, registry: &mut FallbackRegistry, ground_pos: [f32; 3]) -> bool {
        let Some(idx) = self.aoe_slot else {
            return false;
        };
        registry.set_position(
            idx,
            [
                ground_pos[0],
                ground_pos[1],
                ground_pos[2] + AOE_CURSOR_Z_OFFSET,
            ],
        )
    }

    /// `FUN_6f3681c0@0x6f368219` 帧首 `FUN_6f76f550(slot, 1)`：置 bit5 (`0x20`)。
    pub fn mark_frame_start_bit5(&self, registry: &mut FallbackRegistry) -> bool {
        let Some(idx) = self.aoe_slot else {
            return false;
        };
        let Some(slot) = registry.slot_mut(idx) else {
            return false;
        };
        slot.flags |= SLOT_GATE_20;
        true
    }

    /// 层 21 处理器 `0x6f363289` 门：`[+0x300]!=-1 ∧ [+0x2fc]!=0`。
    pub const fn should_draw_station21(&self) -> bool {
        self.cursor_in_viewport && self.aoe_slot.is_some()
    }
}
