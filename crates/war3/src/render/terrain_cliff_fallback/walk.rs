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
//! # S4b 单槽站 `FUN_6f7373d0(宿主, idx)` ret 4
//!
//! `槽=[宿主+0x2cc]+idx×0xa0 → FUN_6f740f10(槽) → FUN_6f737310(槽)`（无条件强刷＋
//! 单槽绘）；唯一调用方＝薄壳 `FUN_6f76f190`（push ecx=槽号→FUN_6f771060→本体），
//! 由帧层 21(0x15) 处理器 `FUN_6f363289` 尾调（槽号 `[CGameUI+0x300]`、
//! `[+0x2fc]≠0` 门；e0268 增补 A/B）。产品承载＝[`force_refresh`]（强刷半边，
//! 调用方侧执行）＋帧带单槽站记录（绘半边；同帧同地形输入下填充确定性一致——
//! 产品映射登记）。

use crate::render::terrain_cliff_fallback::vertex_color::ColorInputs;
use crate::render::terrain_cliff_fallback::vertex_fill::{fill, TerrainGrid};
use crate::render::terrain_cliff_fallback::{
    FallbackRegistry, SLOT_ACTIVE, SLOT_MARKED, SLOT_SHOWN, SLOT_VISIBLE,
};

/// `FUN_6f7414b0`（刷新走查器）。
pub const FN_WALKER: u32 = 0x6f74_14b0;
/// 唯一调用方站（`FUN_6f714d10@0x6f714d7b`，每帧地形更新内；static S4）。
pub const WALKER_ONLY_CALLER: u32 = 0x6f71_4d7b;
/// `FUN_6f6efef0`（AABB 交叠；四比较式 summary 级钉）。
pub const FN_AABB_OVERLAP: u32 = 0x6f6e_fef0;
/// `FUN_6f722b10`（块号）。
pub const FN_BLOCK_NO: u32 = 0x6f72_2b10;
/// `FUN_6f6eff30`（六平面视锥；真体未逐面→显式输入）。
pub const FN_FRUSTUM: u32 = 0x6f6e_ff30;
/// `FUN_6f7373d0`（单槽站＝强刷＋单槽绘；static S4b）。
pub const FN_SINGLE_SLOT_STATION: u32 = 0x6f73_73d0;
/// `FUN_6f76f190`（单槽站薄壳；唯一调用站 0x6f76f198）。
pub const FN_SINGLE_SHELL: u32 = 0x6f76_f190;
/// `FUN_6f363289`（帧层 21(0x15) 处理器＝单槽站唯一帧层宿主）。
pub const FN_SINGLE_HANDLER: u32 = 0x6f36_3289;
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
    let raw = crate::world_runtime::fx_env::cvttss2si_i32((v - min) / BLOCK_STEP);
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

/// `FUN_6f7373d0(宿主, idx)` 的强刷半边：`idx` 槽无条件 [`fill`]（引擎随后
/// `FUN_6f737310` 单槽绘＝帧带单槽站记录，产品映射见模块头）。槽空返 `false`。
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
