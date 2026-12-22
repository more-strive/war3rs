//! 小地图动态内容供给模型（MINIMAP-CONTENT-W 2026-12-22；零 REA job、零
//! War3.exe 启动/attach、零运行期探针、零视觉判读）。
//!
//! 证据锚（全部在库引用，零新取证）：
//! - **组点绘制面**＝E-0333 Draw 通道2（EV7 emu §4＋消费注记十三）：组数恰
//!   16（[+0x2e4] 外置计数数组）、组 g 点表色 `+0x23c+4g`、白纹理
//!   `+0x580`（EV12 A5：1×1 纯白顶点色承载「画视口白框/纯色小地图点时绑
//!   定」）绑定点色；pass1/pass2＝K17（门≠0 时 pass1 绘 z==0、pass2 绘
//!   z≠0——地面/非地面两遍序）。
//! - **组色值源**＝语料 `ReplaceableTextures\TeamColor\TeamColor%02u.blp`
//!   16 全谱（E-0264 面③ 语料钉值；`%02u` 拼名＋双后缀装载序 E-0046/
//!   e0134）。`[+0x23c]` 表的引擎写方未证＝**沿留**——本模块只把解码值作
//!   显式输入承载，不冒充引擎采样链。
//! - **玩家→组号**＝[`crate::render::team_colors::script_unit_team_index`]
//!   单源（E-0318 U6 显式 `SetUnitColor` 优先→E-0264 增补④
//!   `FUN_6f324c90` no-game 臂 owner 推导）。
//! - **中立槽域**＝owner ≥ 0xc（E-0327 `ForceEnumPlayersCounted` 槽
//!   0..11 玩家、12..15 中立；[`player_index::DOMAIN_SLOT_MIN_C`] 同界）。
//! - **可见性门**＝E-0259 事实④ 小地图渲染抑制站 `FUN_6f76d270`：记录
//!   bit0＝「小地图上该单位是否出像素」，雾开关门 `(uVar2&1)==0` 时查询
//!   `FUN_6f1c3010(...)==4`（`FOG_STATE_VISIBLE`）→出像素，否则清位。
//!   世界→格＋钳制＝[`FogOfWarGrid::world_to_cell`]（E-0259 B1 既有单源）
//!   ，查询＝[`FogOfWarGrid::query_world_state`]（`FUN_6f1c3010` B4.1）。
//!   **车道迷雾写核零生产写方**（视野累加链 `FUN_6f23e90` 未接线＝登记沿
//!   留）——本模块按查询结果如实过滤，不补「己方恒显」等未证规则。
//! - **相机视口覆盖框**＝Draw 调用序「视口多边形→裁剪→四角 min/max」
//!   （E-0333 §Q2⑤ 静态读数＋EV12 A2 尾段）：多边形＝
//!   [`transform_ctx::poly_vertices`]（`FUN_6f0d2370` 全转录），min/max＝
//!   Draw 消费面。**视图/投影矩阵＝显式输入**（设备矩阵存储域/组合序未证＝
//!   实跑勘正：产品相机矩阵喂入角点爆量＝约定失配——bin 侧覆盖框结构化缺
//!   席，恒等阵转录面 fixture 验自洽）。
//! - **地图信号**＝`PingMinimap`/`PingMinimapEx` native（E-0259 事实⑥ 注册
//!   表）→16 槽环（`misc_ui_flow::world_aux::MinimapState`，产品承载已接
//!   线）；`PingMinimap` 缺省色未证＝`color: None` 结构化缺席。
//!
//! **显式缺口（登记沿留，不猜不造）**：
//! 1. 世界↔小地图像素映射 `M(+0x750)`/`M(+0x72c)`：重建链三基矩阵
//!    （`FUN_6f1a8330` 体未转录、三 ctx 突变站未读、`+0x168..+0x174` 投影
//!    界矩形来源未证——R652 取证需求①③原样）⇒ 点位/视口框/ping 的屏上
//!    像素发射本刀**结构化不发射**（不造估算比例映射）；内容数据面照常
//!    供给，矩阵证据闭合后由调用方注入映射即落像素。
//! 2. 点几何（尺寸/形状）与英雄/建筑点的形状差异：点管线顶点域未证
//!    （Draw 基 A 装载技巧面）＝沿留——本模型只分类，不造形状。
//! 3. 迷雾罩层（地形图上的雾色绘）＝`FUN_6f76d270` 雾色域九键
//!    （E-0259 事实⑤）语义未闭合＝沿留。
//!
//! 消费方＝`bin/game_client/minimap_content.rs`（帧路径组装＋结构化行）。

use crate::render::team_colors::script_unit_team_index;
use crate::world_runtime::camera_fog::fog_map::{FogOfWarGrid, FOG_STATE_VISIBLE};
use crate::world_runtime::misc_ui_flow::world_aux::MinimapPing;

// ─────────────────────────
// 常量锚
// ─────────────────────────

/// 组点组数（E-0333 Draw：`[+0x2e4]` 外置计数数组 16 dword、组色
/// `+0x23c+4g`）。
pub const GROUP_COUNT: usize = 16;
/// 中立槽域下界（E-0327：槽 0..11 玩家、12..15 中立）。
pub const NEUTRAL_SLOT_MIN: i32 = 0xc;
/// 组点颜色表语料路径（E-0264 面③ 语料钉值：`%02u` 双位拼名）。
pub const TEAM_COLOR_TEX_PATH: &str = "ReplaceableTextures\\TeamColor\\TeamColor%02u.blp";

// ─────────────────────────
// 输入行
// ─────────────────────────

/// 一行小地图组点输入（bin/world 组装；值源＝[`crate::world_state::
/// ScriptUnitFace`]＋对象库 isbldg＋英雄记录域）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DotRow {
    /// 对象 id（fourCC big-endian；审计/记录面）。
    pub obj_id: [u8; 4],
    /// owner 玩家槽。
    pub owner: i32,
    /// `SetUnitColor` 显式覆盖（E-0318 U6；None=沿 owner 推导）。
    pub team_color: Option<i32>,
    /// 世界坐标。
    pub x: f32,
    pub y: f32,
    /// 英雄记录域（E-0308 `UnitRecord::hero` 在册）。
    pub hero: bool,
    /// 对象数据 `ubdg`/isbldg（E-0333 R650 分类面；None=数据面缺席如实）。
    pub building: Option<bool>,
}

/// 单点组号（色域索引；[`script_unit_team_index`] 单源）。
#[must_use]
pub fn color_index(owner: i32, team_color: Option<i32>) -> Option<u32> {
    script_unit_team_index(owner, team_color)
}

/// 中立槽（E-0327 域：owner ≥ 0xc）。
#[must_use]
pub fn is_neutral(owner: i32) -> bool {
    owner >= NEUTRAL_SLOT_MIN
}

// ─────────────────────────
// 可见性门（E-0259 `FUN_6f76d270`）
// ─────────────────────────

/// 小地图出像素判定（记录 bit0 语义的结构化承载）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DotVisibility {
    /// 雾开关关（`FUN_6f76d270` `(uVar2&1)==0` 条件不成立＝不查询、位保持
    /// →出像素；引擎旗读数＝显式输入）。
    FogDisabled,
    /// 查询态==4（`FOG_STATE_VISIBLE`）→出像素。
    Visible,
    /// 查询态非可见→不出像素（`state`＝`FUN_6f1c3010` 查询值）。
    Hidden { state: u32 },
    /// 迷雾网格缺席（车道未装＝无法查询；结构化缺席如实）。
    GridAbsent,
}

/// 出像素（`FUN_6f76d270` 记录 bit0 置位语义）。
#[must_use]
pub fn draws_pixel(v: DotVisibility) -> bool {
    matches!(v, DotVisibility::FogDisabled | DotVisibility::Visible)
}

/// 可见性判定：`fog_enabled`＝网格雾开关读数；`grid`＝迷雾网格（车道缺席
/// =`None`）；`slot`＝本地玩家槽（查询掩码 `1<<slot`）。
#[must_use]
pub fn dot_visibility(
    fog_enabled: Option<bool>,
    grid: Option<&FogOfWarGrid>,
    x: f32,
    y: f32,
    slot: i32,
) -> DotVisibility {
    let Some(grid) = grid else {
        return DotVisibility::GridAbsent;
    };
    match fog_enabled {
        Some(false) => DotVisibility::FogDisabled,
        _ => {
            let state = grid.query_world_state(x, y, slot);
            if state == FOG_STATE_VISIBLE {
                DotVisibility::Visible
            } else {
                DotVisibility::Hidden { state }
            }
        }
    }
}

// ─────────────────────────
// 相机视口覆盖框（Draw min/max 消费面）
// ─────────────────────────

/// 相机视口世界覆盖框（8 顶点 x/y min/max；z 分量弃——Draw 四角 min/max
/// 同域）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoverageBox {
    pub min_x: f32,
    pub min_y: f32,
    pub max_x: f32,
    pub max_y: f32,
}

/// 视口地面多边形 8 顶点（[`transform_ctx::poly_vertices`]）→x/y min/max。
///
/// `view`/`proj`＝**显式输入**（引擎设备影子域矩阵——Draw 读设备 ctx 基 A
/// `+0x13c` 48B 与投影影子 `+0xfc` 64B 的存储布局/组合序＝未证证据面〔实跑
/// 勘正：产品相机矩阵〔CAM-W 承载面〕喂入实测角点爆量＝约定失配，不冒充引
/// 擎域〕；恒等阵下本面＝种子立方角点原样〔转录面自洽，t07 fixture〕）。
/// **语义边界**：本框＝近/远两深度平面 8 角点的 x/y min/max 并集——远平面主
/// 导（非地面足迹）；Draw 的地图域裁剪环（裁剪后 min/max）＝语义沿留
/// （E-0333 §Q2⑤「裁剪→四角 min/max」裁剪支未证）。
#[must_use]
pub fn viewport_coverage(view: &[f32; 16], proj: &[f32; 16]) -> CoverageBox {
    let ctx12: [f32; 12] = [
        view[0], view[1], view[2], view[4], view[5], view[6], view[8], view[9], view[10], view[12],
        view[13], view[14],
    ];
    let verts = super::transform_ctx::poly_vertices(proj, &ctx12);
    let mut box_ = CoverageBox {
        min_x: f32::MAX,
        min_y: f32::MAX,
        max_x: f32::MIN,
        max_y: f32::MIN,
    };
    for v in &verts {
        box_.min_x = box_.min_x.min(v[0]);
        box_.min_y = box_.min_y.min(v[1]);
        box_.max_x = box_.max_x.max(v[0]);
        box_.max_y = box_.max_y.max(v[1]);
    }
    box_
}

// ─────────────────────────
// 内容计划
// ─────────────────────────

/// 一行组点供给产物（数据面；屏上像素发射＝缺口① 沿留不造）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DotRecord {
    pub obj_id: [u8; 4],
    /// 组号（色域索引；None＝不在建模集——负槽/负覆盖）。
    pub group: Option<u32>,
    /// 组色（`+0x23c+4g` 显式输入值；组号缺席或色表缺席=None）。
    pub color: Option<u32>,
    /// 世界坐标。
    pub x: f32,
    pub y: f32,
    pub hero: bool,
    pub building: bool,
    pub neutral: bool,
    /// 可见性门判定。
    pub visibility: DotVisibility,
}

/// 一行地图信号供给产物。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PingRecord {
    pub x: f32,
    pub y: f32,
    /// `PingMinimapEx` 打包色；`PingMinimap` 缺省色未证=None（结构化缺席）。
    pub color: Option<u32>,
}

/// 帧内容计划（真实数据面；`matrix_supply_present` 恒 false＝缺口①——
/// 屏上发射门）。
#[derive(Debug, Clone, PartialEq)]
pub struct ContentPlan {
    pub dots: Vec<DotRecord>,
    pub pings: Vec<PingRecord>,
    /// 相机视口覆盖框（相机缺席=None）。
    pub coverage: Option<CoverageBox>,
    /// 16 组出像素计数（Draw `[+0x2e4]` 计数数组同域投影）。
    pub group_pixel_counts: [usize; GROUP_COUNT],
    /// 世界↔小地图像素映射供给旗（重建链基矩阵证据缺口＝false）。
    pub matrix_supply_present: bool,
}

/// 计划组装：`rows`（世界单位读面投影）、`group_colors`（组色表显式输入—
/// 语料 TeamColor 解码）、`fog_enabled`/`grid`/`local_slot`（可见性门三参）
/// 、`pings`（16 槽环投影）、`coverage`（相机覆盖框）。
#[must_use]
pub fn build_plan(
    rows: &[DotRow],
    group_colors: Option<&[u32; GROUP_COUNT]>,
    fog_enabled: Option<bool>,
    grid: Option<&FogOfWarGrid>,
    local_slot: i32,
    pings: &[MinimapPing],
    coverage: Option<CoverageBox>,
) -> ContentPlan {
    let mut dots = Vec::with_capacity(rows.len());
    let mut group_pixel_counts = [0usize; GROUP_COUNT];
    for row in rows {
        let visibility = dot_visibility(fog_enabled, grid, row.x, row.y, local_slot);
        let group = color_index(row.owner, row.team_color);
        let color = group.and_then(|g| group_colors.map(|t| t[g as usize % GROUP_COUNT]));
        let record = DotRecord {
            obj_id: row.obj_id,
            group,
            color,
            x: row.x,
            y: row.y,
            hero: row.hero,
            building: row.building.unwrap_or(false),
            neutral: is_neutral(row.owner),
            visibility,
        };
        if draws_pixel(visibility) {
            if let Some(g) = record.group {
                group_pixel_counts[g as usize % GROUP_COUNT] += 1;
            }
        }
        dots.push(record);
    }
    ContentPlan {
        dots,
        pings: pings
            .iter()
            .map(|p| PingRecord {
                x: p.x,
                y: p.y,
                color: p.color,
            })
            .collect(),
        coverage,
        group_pixel_counts,
        matrix_supply_present: false,
    }
}

/// 计划汇总行（结构化记录；变化才打印由调用方门控）。
#[must_use]
pub fn summary_line(plan: &ContentPlan) -> String {
    let visible = plan
        .dots
        .iter()
        .filter(|d| draws_pixel(d.visibility))
        .count();
    let groups: Vec<String> = plan
        .group_pixel_counts
        .iter()
        .enumerate()
        .filter(|(_, &c)| c > 0)
        .map(|(g, c)| format!("{g}:{c}"))
        .collect();
    format!(
        "MINIMAP-CONTENT dots={} visible={} heroes={} buildings={} neutrals={} pings={} groups=[{}] coverage={} matrix={} (MINIMAP-CONTENT-W)",
        plan.dots.len(),
        visible,
        plan.dots.iter().filter(|d| d.hero).count(),
        plan.dots.iter().filter(|d| d.building).count(),
        plan.dots.iter().filter(|d| d.neutral).count(),
        plan.pings.len(),
        groups.join(","),
        plan.coverage
            .map(|c| format!(
                "[{:.0},{:.0}..{:.0},{:.0}]",
                c.min_x, c.min_y, c.max_x, c.max_y
            ))
            .unwrap_or_else(|| "absent".into()),
        if plan.matrix_supply_present {
            "present"
        } else {
            "absent"
        },
    )
}
