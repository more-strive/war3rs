//! 小地图动态内容供给——真实 DotA 车道与人工夹具分立验证（MINIMAP-CONTENT-W
//! R656，2026-12-22；纯消费零 REA job、零 War3.exe 启动/attach、零运行期探
//! 针、零视觉判读；全量未跑〔多窗口令〕）。
//!
//! # 权威面（在库引用，零新取证）
//!
//! - **E-0259 事实④**（`docs/evidence/e0259.md`）：小地图渲染抑制站
//!   `FUN_6f76d270`＝记录 bit0「小地图上该单位是否出像素」；雾开关门
//!   `(uVar2&1)==0` 时查询 `FUN_6f1c3010(...)==4`（`FOG_STATE_VISIBLE`）→出
//!   像素，否则清位；世界→格＋钳制。产品查询单源＝
//!   `FogOfWarGrid::query_world_state`（B4.1 转录，`camera_fog/fog_map.rs`）。
//! - **E-0333 Draw 通道2**（`docs/evidence/e0333.md` §Q2⑤＋增补①＋消费注
//!   记十三）：组数恰 16（`[+0x2e4]` 外置计数数组）、组色 `+0x23c+4g`、白
//!   纹理 `+0x580`（EV12 A5）＝顶点色承载点色；pass1/pass2＝K17。
//! - **E-0327**（`docs/evidence/e0327.md` A5.1/A9）：`GetPlayerColor`=
//!   `[player+0x264]`；`ForceEnumPlayersCounted` 槽 0..11 玩家、12..15 中立。
//! - **E-0264 面③/增补④**（`docs/evidence/e0264.md`）：
//!   `TeamColor00..15.blp` 16 全谱语料钉值路径；`FUN_6f324c90` no-game 臂
//!   （槽记录缺→槽本身→mod 16）＝[`team_colors::script_unit_team_index`]
//!   单源（原 world_scene 私有式迁出）。
//! - **E-0333 EV59 A2/A6**（`docs/evidence/e0333.md`）：重建链基矩阵证据缺
//!   口（`FUN_6f1a8330` 体未转录、三 ctx 突变站未读、`+0x168..+0x174` 来源
//!   未证＝R652 取证需求①③原样）＝矩阵供给缺席的登记依据——内容数据面
//!   照常供给，屏上像素发射结构化不造。
//!
//! # 验收输入/预期
//!
//! - **真实地图输入**＝`tests/dota_lane` 台架（DotA v6.83d 真三文件脚本
//!   config+main 完成；TERRAIN 策略＝负坐标不被钳 0）——单位读数全自脚本
//!   创建记录（E-0253 U-D3 单一数据源）；`SPO` 显式运行一次＝出兵触发器
//!   首波 30 单位（`dota_lane_spawn_e0328` 同面读数）。
//! - **人工夹具**＝显式标注 `fixture` 的雾网格（写核 B3＝在库转录面）与
//!   相机域值（E-0323 缺省档）——与真实车道测试分立，不混充。
//! - 模型来源＝产品 face；期望值一律自证据读数/脚本钉值/语料机械解析，非
//!   实现输出。

#![allow(dead_code)]

mod common;
mod dota_lane;
#[path = "../src/bin/game_client/script_bootstrap.rs"]
mod script_bootstrap;

use std::path::{Path, PathBuf};

use dota_lane::{boot_dota_lane_with, skip_or_fail, CORPUS, FRAME_MS, TERRAIN_BASE_FILES};
use war3::game_hud::minimap::content::{
    build_plan, color_index, draws_pixel, is_neutral, summary_line, viewport_coverage, DotRow,
    DotVisibility, GROUP_COUNT,
};
use war3::game_session::LoadPolicy;
use war3::mpq::CryptTable;
use war3::render::team_colors::{corpus_paths, script_unit_team_index};
use war3::world_runtime::camera_fog::fog_map::{FogOfWarGrid, FOG_STATE_MASKED, FOG_STATE_VISIBLE};
use war3::world_state::WorldStateSnapshot;

/// DotA 地图路径（语料门内）。
fn dota_map() -> PathBuf {
    Path::new(CORPUS).join("../DotA v6.83d.w3x")
}

// ─────────────────────────
// 组号/中立域（证据向量）
// ─────────────────────────

/// `FUN_6f324c90` no-game 臂向量（E-0264 增补④；E-0318 U6 显式色优先）：
/// 显式色<16 直取；越谱显式色回 owner 推导；owner=槽本身 mod 16；负槽/负
/// 覆盖＝不在建模集→None。
#[test]
fn t01_team_color_index_no_game_arm() {
    // 显式 SetUnitColor 覆盖优先（E-0318 U6）。
    assert_eq!(script_unit_team_index(3, Some(5)), Some(5), "覆盖 5 直取");
    assert_eq!(
        script_unit_team_index(7, Some(12)),
        Some(12),
        "覆盖 12 直取（含中性色域）"
    );
    // 越谱覆盖（≥16）＝无覆盖形→owner 推导。
    assert_eq!(
        script_unit_team_index(7, Some(16)),
        Some(7),
        "覆盖 16 越谱→owner 7"
    );
    // owner 推导＝槽本身 mod 16（no-game 臂：槽记录缺→槽本身）。
    for slot in [0_u32, 1, 7, 11, 12, 15] {
        assert_eq!(
            script_unit_team_index(slot as i32, None),
            Some(slot % 16),
            "owner {slot} no-game 臂"
        );
    }
    // 负槽/负覆盖＝不在建模集（u32::try_from 失败→owner 臂 None）。
    assert_eq!(script_unit_team_index(-1, None), None, "负槽 None");
    assert_eq!(
        script_unit_team_index(-1, Some(-2)),
        None,
        "负槽负覆盖 None"
    );
    assert_eq!(
        script_unit_team_index(5, Some(-1)),
        Some(5),
        "负覆盖=未设→owner 5"
    );
    // 单源委托面（content::color_index）同值。
    assert_eq!(
        color_index(9, Some(2)),
        script_unit_team_index(9, Some(2)),
        "content::color_index 单源"
    );
}

/// 中立槽域（E-0327 A9：槽 0..11 玩家、12..15 中立）。
#[test]
fn t02_neutral_slot_domain() {
    for slot in 0..12_i32 {
        assert!(!is_neutral(slot), "槽 {slot}＝玩家域");
    }
    for slot in 12..16_i32 {
        assert!(is_neutral(slot), "槽 {slot}＝中立域");
    }
}

// ─────────────────────────
// 可见性门（fixture 雾网格＝写核 B3 在库转录面）
// ─────────────────────────

/// 雾开关关臂（`FUN_6f76d270` `(uVar2&1)==0` 条件不成立＝不查询出像素）。
/// fixture：64×64 缺省网格显式关雾。
#[test]
fn t03_visibility_fog_disabled_arm_fixture() {
    let mut grid = FogOfWarGrid::new_default();
    grid.set_fog_enable(false);
    let v = war3::game_hud::minimap::content::dot_visibility(
        Some(grid.fog_enabled),
        Some(&grid),
        12_345.0,
        -6_789.0,
        1,
    );
    assert_eq!(v, DotVisibility::FogDisabled, "雾关臂＝不查询");
    assert!(draws_pixel(v), "雾关臂出像素");
}

/// 视野圆写核后可见/雾面分立（fixture：B3 圆域写核＝在库转录面；可见=出像
/// 素、雾面=不出）。
#[test]
fn t04_visibility_after_vision_write_fixture() {
    let mut grid = FogOfWarGrid::new_default();
    // 写视野圆（半径 3 格）于单位点（格 (20,20) → 世界 = origin + 20/128⁻¹）。
    let (ux, uy) = (-4096.0 + 20.0 * 128.0, -4096.0 + 20.0 * 128.0);
    grid.set_fog_state_radius(FOG_STATE_VISIBLE, 1 << 1, ux, uy, 3.0 * 128.0);
    let vis = war3::game_hud::minimap::content::dot_visibility(
        Some(grid.fog_enabled),
        Some(&grid),
        ux,
        uy,
        1,
    );
    assert_eq!(vis, DotVisibility::Visible, "视野圆内心=可见");
    assert!(draws_pixel(vis), "可见出像素");
    // 远点＝零写网格缺省态（B1 缺省：可见表 0、黑掩表 0xffff）＝雾面不出。
    let (fx, fy) = (-4096.0 + 60.0 * 128.0, -4096.0 + 20.0 * 128.0);
    let hidden = war3::game_hud::minimap::content::dot_visibility(
        Some(grid.fog_enabled),
        Some(&grid),
        fx,
        fy,
        1,
    );
    match hidden {
        DotVisibility::Hidden { state } => {
            assert_ne!(state, FOG_STATE_VISIBLE, "远点非可见");
            // 零写缺省真值（查询核机读）＝MASKED：B1 缺省可见表 0、黑掩表
            // 0xffff 且 `fog_mask_enabled=true`——4×3 矩阵行 3（双开）落黑掩
            // 列＝FOG_STATE_MASKED(1)（本测首轮误设 FOGGED＝实跑勘正）。
            assert_eq!(
                state, FOG_STATE_MASKED,
                "零写缺省（可见 0/黑掩 0xffff·掩开）＝MASKED"
            );
        }
        other => panic!("远点应为 Hidden（state 承载），得 {other:?}"),
    }
    assert!(!draws_pixel(hidden), "雾面不出像素");
    // 网格缺席＝结构化缺席如实。
    assert_eq!(
        war3::game_hud::minimap::content::dot_visibility(Some(true), None, 0.0, 0.0, 1),
        DotVisibility::GridAbsent,
        "网格缺席=GridAbsent"
    );
}

// ─────────────────────────
// 组色表语料机械解析（E-0264 语料钉值路径）
// ─────────────────────────

/// `TeamColor00..15.blp` 16 全谱可解码（E-0264 面③ 语料钉值）：链读取序
/// （War3Patch→war3）逐档取中心像素＝组色显式输入值；本测只断言「16 档全
/// 成、逐档非零透明值、双色域互异」——具体色值不冒充引擎采样链（`[+0x23c]`
/// 写方未证＝沿留）。
#[test]
fn t05_group_colors_corpus_decode() {
    let paths = corpus_paths();
    let team_color_paths: Vec<&String> = paths.iter().filter(|p| p.contains("TeamColor")).collect();
    assert_eq!(team_color_paths.len(), GROUP_COUNT, "TeamColor 16 全谱");
    let crypt = CryptTable::new();
    let mut colors = [0_u32; GROUP_COUNT];
    for (i, path) in team_color_paths.iter().enumerate() {
        let mut raw = None;
        for archive_path in ["War3Patch.mpq", "war3.mpq"] {
            let full = Path::new(CORPUS).join(archive_path);
            if !full.exists() {
                continue;
            }
            if let Ok(mut arc) = war3::mpq::Archive::open(&full) {
                if let Ok(data) = arc.read_file(&crypt, path.as_bytes()) {
                    raw = Some(data);
                    break;
                }
            }
        }
        let raw = raw.unwrap_or_else(|| panic!("{path} 应在链档"));
        let surface = war3::assetflow::decode_blp_bytes(&raw, 0)
            .unwrap_or_else(|e| panic!("{path} 解码：{e:?}"));
        let (w, h) = (surface.width as usize, surface.height as usize);
        assert!(w > 0 && h > 0, "{path} 非空面");
        let bytes = surface.bytes();
        let px = ((h / 2) * w + w / 2) * 4;
        let (b, g, r, a) = (bytes[px], bytes[px + 1], bytes[px + 2], bytes[px + 3]);
        colors[i] =
            (u32::from(a) << 24) | (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b);
    }
    assert!(
        colors.iter().all(|&c| c != 0),
        "16 档中心像素全非零（透明0=装载面异常）"
    );
    // 色域互异（红系 0 与蓝系 1 机械互异——具体值不冒充引擎采样链）。
    assert_ne!(colors[0], colors[1], "色 0 与色 1 互异");
    assert_ne!(colors[5], colors[9], "色 5 与色 9 互异");
}

// ─────────────────────────
// 真实 DotA 车道（真地图输入；与 fixture 分立）
// ─────────────────────────

/// 真实 DotA 车道内容计划：真脚本 config+main 完成→初始建筑行（真图输入）
/// ＋显式运行 `SPO` 一次→首波 30 兵行；零写雾网格＝全体 Hidden（车道迷雾
/// 写核零生产写方＝登记沿留，查询值如实）；ping 环空（脚本未 Ping）；
/// 覆盖框在场；矩阵供给缺席＝`matrix_supply_present=false`（EV59 A2 缺口
/// 登记面）。
#[test]
fn t06_dota_lane_content_plan_real() {
    let mut lane = match boot_dota_lane_with(LoadPolicy {
        base_files: TERRAIN_BASE_FILES,
    }) {
        Ok(l) => l,
        Err(missing) => {
            skip_or_fail(missing);
            return;
        }
    };
    dota_lane::open_tick_gate(&mut lane.chain, &mut lane.host);
    // 推进若干帧走 GameStart→出兵挂钟（先例 dota_lane_spawn 同形推进）。
    let mut ts = 0_i32;
    for _ in 0..40 {
        ts += FRAME_MS;
        dota_lane::push_frame(&mut lane.chain, &mut lane.host, ts);
    }
    // 显式运行出兵触发器一次＝首波 30 兵（dota_lane_spawn_e0328 同面读数；
    // 显式输入非引擎语义断言）。
    let outcome = lane.chain.script_run_named("SPO", false);
    assert!(
        matches!(
            outcome,
            Some(war3::script_runtime::boot::RunOutcome::Ran { .. })
        ),
        "SPO 应在真脚本车道可运行：{outcome:?}"
    );
    let snapshot: WorldStateSnapshot = lane.chain.world_state();
    let rows: Vec<DotRow> = snapshot
        .script_units
        .units
        .iter()
        .map(|face| DotRow {
            obj_id: face.obj_id,
            owner: face.owner,
            team_color: face.team_color,
            x: face.x,
            y: face.y,
            hero: lane.chain.script_hero_handles().contains(&face.handle),
            building: None,
        })
        .collect();
    assert!(
        rows.len() >= 30,
        "首波后真实单位 ≥30（真图输入），得 {}",
        rows.len()
    );
    // 组号全在建模域（owner 全为真槽）。
    assert!(
        rows.iter()
            .all(|r| color_index(r.owner, r.team_color).is_some()),
        "全部单位组号可解析"
    );
    // 主打单位非英雄（DotA main 无英雄创建＝E-0308 记录域空；真图读数）。
    assert!(
        rows.iter().all(|r| !r.hero),
        "main/SPO 期无英雄行（DotA 首波=小兵/建筑）"
    );
    // 内容计划（真车道雾网格＋ping 环）。
    let fog_enabled = lane.chain.minimap_fog_state_at(0.0, 0.0, 1).map(|(e, _)| e);
    assert_eq!(fog_enabled, Some(true), "缺省网格雾开关=开（真车道读数）");
    let pings = lane.chain.minimap_ping_ring();
    assert!(pings.is_empty(), "首波期脚本无 Ping＝环空（真图读数）");
    // 覆盖框＝None（设备矩阵约定缺口——与 bin 同口径；恒等转录面见 t07）。
    let coverage = None;
    let plan = build_plan(
        &rows,
        None,
        fog_enabled,
        lane.chain.minimap_fog_grid(),
        1,
        &pings,
        coverage,
    );
    assert_eq!(plan.dots.len(), rows.len(), "计划行数=输入行数");
    // 零写雾网格＝全体 Hidden（登记沿留：车道迷雾写核零生产写方——查询值
    // 如实反映，不补己方恒显等未证规则）。
    assert!(
        plan.dots
            .iter()
            .all(|d| matches!(d.visibility, DotVisibility::Hidden { .. })),
        "零写网格＝全体 Hidden（沿留面如实）"
    );
    assert_eq!(
        plan.dots
            .iter()
            .filter(|d| draws_pixel(d.visibility))
            .count(),
        0,
        "零写网格出像素=0"
    );
    // 覆盖框＝结构化缺席如实（设备矩阵存储域/组合序未证＝R652 缺口族；产
    // 品相机矩阵喂入实测角点爆量＝约定失配，不冒充）。
    assert!(plan.coverage.is_none(), "覆盖框缺席如实（登记沿留）");
    // 矩阵供给缺口＝登记面如实（EV59 A2：FUN_6f1a8330 未转录等）。
    assert!(!plan.matrix_supply_present, "矩阵供给=缺席（登记面）");
    let line = summary_line(&plan);
    assert!(line.contains("matrix=absent"), "汇总行如实缺席标注：{line}");
    assert!(line.contains("matrix="), "汇总行域齐备：{line}");
}

// ─────────────────────────
// 覆盖框几何（fixture 相机域值＝E-0323 缺省档）
// ─────────────────────────

/// 覆盖框转录面 sanity（恒等阵 fixture——约定无关）：恒等视图/投影下
/// `poly_vertices` 组合恒等＝种子立方角点原样（转录面自洽；产品相机矩阵的
/// 约定映射＝R652 缺口族沿留，本测不冒充）。
#[test]
fn t07_coverage_identity_transcription_fixture() {
    let view = [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];
    let proj = [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];
    let cov = viewport_coverage(&view, &proj);
    assert_eq!(cov.min_x, -1.0, "恒等阵 x 下界=种子 -1");
    assert_eq!(cov.max_x, 1.0, "恒等阵 x 上界=种子 +1");
    assert_eq!(cov.min_y, -1.0, "恒等阵 y 下界=种子 -1");
    assert_eq!(cov.max_y, 1.0, "恒等阵 y 上界=种子 +1");
}

/// 计划组装审计（fixture 行）：16 组计数域、组色透传、hero/building/neutral
/// 标记位型。
#[test]
fn t08_plan_group_counts_and_flags_fixture() {
    let colors: [u32; GROUP_COUNT] = std::array::from_fn(|i| 0xff00_0000 | (i as u32) * 0x1010101);
    let mut grid = FogOfWarGrid::new_default();
    let (ux, uy) = (-4096.0 + 10.0 * 128.0, -4096.0 + 10.0 * 128.0);
    grid.set_fog_state_radius(FOG_STATE_VISIBLE, 1 << 2, ux, uy, 3.0 * 128.0);
    let rows = vec![
        DotRow {
            obj_id: *b"hfoo",
            owner: 2,
            team_color: None,
            x: ux,
            y: uy,
            hero: false,
            building: Some(false),
        },
        DotRow {
            obj_id: *b"n008",
            owner: 1,
            team_color: None,
            x: ux,
            y: uy,
            hero: false,
            building: Some(true),
        },
        DotRow {
            obj_id: *b"Hmbr",
            owner: 3,
            team_color: None,
            x: ux,
            y: uy,
            hero: true,
            building: Some(false),
        },
        DotRow {
            obj_id: *b"n000",
            owner: 12,
            team_color: None,
            x: ux,
            y: uy,
            hero: false,
            building: Some(false),
        },
    ];
    let plan = build_plan(&rows, Some(&colors), Some(true), Some(&grid), 2, &[], None);
    assert_eq!(plan.dots.len(), 4, "行数守恒");
    // 槽 2 本地：全部在可见圆内＝出像素；组计数＝owner 域（2→2、1→1、3→3、
    // 12→12）；组色透传（表值=显式输入）。
    assert_eq!(plan.group_pixel_counts[2], 1, "组 2 计数");
    assert_eq!(plan.group_pixel_counts[1], 1, "组 1 计数");
    assert_eq!(plan.group_pixel_counts[3], 1, "组 3 计数");
    assert_eq!(plan.group_pixel_counts[12], 1, "组 12（中立域）计数");
    let mut rest = 0;
    for c in plan.group_pixel_counts.iter() {
        rest += c;
    }
    assert_eq!(rest, 4, "出像素计数合计=行数");
    let hero = plan.dots.iter().find(|d| d.obj_id == *b"Hmbr").unwrap();
    assert!(hero.hero && !hero.building && !hero.neutral, "英雄位型");
    assert_eq!(hero.color, Some(colors[3]), "英雄组色透传");
    let bldg = plan.dots.iter().find(|d| d.obj_id == *b"n008").unwrap();
    assert!(bldg.building && !bldg.hero && !bldg.neutral, "建筑位型");
    let neutral = plan.dots.iter().find(|d| d.obj_id == *b"n000").unwrap();
    assert!(
        neutral.neutral && !neutral.hero && !neutral.building,
        "中立位型"
    );
    // coverage 缺席＝None 结构化缺席。
    assert!(plan.coverage.is_none(), "coverage 缺席如实");
}
