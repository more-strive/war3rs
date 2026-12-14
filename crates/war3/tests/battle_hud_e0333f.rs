//! 会话级发射面验收（E-0333 消费注记五沿留接口「session_hud 腿二→发射面
//! 会话级接入」；HUD-SESSION-W 纯消费写码窗，2026-12-07；零 REA job、零
//! War3.exe 启动/attach、零运行期探针、零新 E-ID）。
//!
//! 预期值机械解析源：
//! - ResourceBar.fdf 语料档直读（War3Patch 生效档，sha16 `88a62703a9a8a023`
//!   钉）＋EV3 两摘要 LF 归一 sha256 身份钉；
//! - 像素几何＝已验收入口作 oracle 基（`emission::string_frame_rects`/
//!   `cover_rects`/锚点原语——`battle_hud_e0333e` 已对引擎原语与语料档独立
//!   验收；本套件对象＝会话级组合序）＋套件内笔位 oracle（契约公式复算）；
//! - 全程确定性数值统计（零视觉模型/OCR/截图观感推断）；字形供给＝合成
//!   provider（显式输入——栅格域归 fontraster 门）。
//!
//! 语料门：testdata 安装根＋DotA v6.83d.w3x（缺失 panic 不静默绿，e0255 同门）。

#![allow(dead_code)]

#[path = "../src/bin/game_client/session_hud.rs"]
mod session_hud;

use std::path::Path;

use session_hud::{
    emission_line, station_texts, EmissionInputs, FpsSource, HudSessionLink, MemSource,
    ResourceProjection,
};
use war3::fdf::tree::StringDomain;
use war3::font::MarkupAlign;
use war3::game_hud::emission as em;
use war3::game_hud::resources::build_contract as bc;
use war3::game_hud::resources::food_cap;
use war3::game_hud::resources::fps_mem as fm;
use war3::game_hud::resources::hover::HoverOp;
use war3::game_hud::resources::tooltip::{TooltipEnv, TooltipOp};
use war3::game_hud::resources::tooltip_frame as tf;
use war3::game_hud::resources::tooltip_keys::{L10n, LookupQuery};
use war3::game_hud::resources::upkeep;
use war3::game_hud::{HudAssetContext, HudRuntime};
use war3::game_session::{LoadPolicy, LoadSession, StartOutcome};
use war3::glue::ingame::Phase;
use war3::mpq::{Archive, CryptTable};
use war3::render::frameui::{DrawQuad, GlyphProvider};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const EVIDENCE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../evidence");
const DOTA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/DotA v6.83d.w3x"
);
const EMU_SUMMARY_SHA: &str = "990e88da5be7cc3589e777171dfc01e20fe222378753a0f8e0c6d664448b2530";
const STATIC_SUMMARY_SHA: &str = "cb76e98ff9da945f603ab4cb912ff31d22c9a56b4bb7bf7d7dccf36c5c511cfe";
/// EV5 两摘要身份钉（E-0333 增补（HUD-EV5）交付面；LF 归一 sha256）。
const EV5_EMU_SUMMARY_SHA: &str =
    "f27590c26942f556b5d3bd5849b1d767b4060a9c2e16f09d0053c12f6a283ea3";
const EV5_STATIC_SUMMARY_SHA: &str =
    "aaecf7d7f5b4e4f952c9b7187a7da4e3b653a22a1e6feab3b7fdf515798a5500";
const UI_SCALE: f32 = 800.0;
const Y_SCALE: f32 = 1.0;
/// ctor 四帧基线 quad 钉值（2026-12-12 WORLD-BLANK 定因窗勘正：CinematicPanel
/// ctor 期即 vt+0xd0 隐藏〔0x6f34b3f0，CGAMEUI_CTOR_HIDE〕；CAM-CONSOLE
/// 基线勘正：控制台 Texture 面 9＋资源条图标 3＝12（Texture 语句面=帧定义
/// 声明侧 emission 接线）；显式显示态 18 归 game_hud_e0209::CINE_EXPECTED_QUADS）。
const BASELINE_QUADS: usize = 12;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256(bytes: &[u8]) -> String {
    hex(&common::sha256(bytes))
}

fn sha256_lf(bytes: &[u8]) -> String {
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    sha256(&lf)
}

fn norm_sha(b: &[u8]) -> String {
    sha256_lf(b)
}

fn read_lines(rel: &str) -> Vec<String> {
    let p = Path::new(EVIDENCE).join(rel);
    String::from_utf8(std::fs::read(&p).unwrap_or_else(|e| panic!("读 {p:?}: {e}")))
        .expect("utf8")
        .lines()
        .map(str::to_string)
        .collect()
}

mod common;

// ─────────────────────────
// 合成字形供给（显式输入；advance=4、quad 3×5、纹理 7——e0333e 同形）
// ─────────────────────────

struct FixedGlyphs;

impl GlyphProvider for FixedGlyphs {
    fn advance(&self, _size: u16, _ch: char) -> Option<f32> {
        Some(4.0)
    }
    fn glyph_quads(&self, _text: &str, _size: u16, _base_rect: [f32; 4]) -> Vec<DrawQuad> {
        Vec::new()
    }
    fn glyph_quad(
        &self,
        _size: u16,
        _ch: char,
        rect_origin: [f32; 2],
        color: [f32; 4],
    ) -> Option<DrawQuad> {
        Some(DrawQuad {
            dst: [
                rect_origin[0],
                rect_origin[1],
                rect_origin[0] + 3.0,
                rect_origin[1] + 5.0,
            ],
            uv: [0.0; 4],
            uv_corners: None,
            texture: 7,
            color,
            frame_alpha: 1.0,
            z: None,
        })
    }
}

/// 独立 oracle：单行 Right/Left/Center 锚＋笔位（契约公式复算——e0333e 同形）。
fn oracle_row(
    text_chars: usize,
    advance: f32,
    align: MarkupAlign,
    rect: [f32; 4],
    line_advance: f32,
) -> Vec<[f32; 4]> {
    let width = text_chars as f32 * advance;
    let start = match align {
        MarkupAlign::Left => 0.0,
        MarkupAlign::Center => -width * 0.5,
        MarkupAlign::Right => -width,
    };
    let anchor_x = match align {
        MarkupAlign::Left => rect[0],
        MarkupAlign::Center => rect[0] + (rect[2] - rect[0]) * 0.5,
        MarkupAlign::Right => rect[2],
    };
    let row_y = rect[1] + line_advance; // Top：首行格底
    (0..text_chars)
        .map(|i| {
            let x = anchor_x + start + i as f32 * advance;
            [x, row_y, x + 3.0, row_y + 5.0]
        })
        .collect()
}

fn assert_quads_at(got: &[DrawQuad], want: &[[f32; 4]], ctx: &str) {
    assert_eq!(got.len(), want.len(), "{ctx} quad 数");
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        for k in 0..4 {
            assert_eq!(g.dst[k].to_bits(), w[k].to_bits(), "{ctx} quad{i} dst[{k}]");
        }
    }
}

// ─────────────────────────
// 会话链语料门（e0255 同形：缺失 panic 不静默绿）
// ─────────────────────────

fn real_session() -> war3::game_session::GameSession {
    let path = Path::new(DOTA);
    assert!(path.exists(), "缺基准语料 DotA v6.83d.w3x");
    let policy = LoadPolicy {
        base_files: &["war3map.w3i"],
    };
    match LoadSession::new(path, policy).run() {
        StartOutcome::Started(s) => s,
        other => panic!("DotA 会话链应 Started：{other:?}"),
    }
}

fn bound_runtime(session: &war3::game_session::GameSession) -> HudRuntime {
    match HudRuntime::bind(session, HudAssetContext::new(INSTALL)) {
        Ok(rt) => rt,
        Err(e) => panic!("绑定失败：{e}"),
    }
}

/// 显式投影（e0255 同法：gold 域原值 5000→读侧 500；lumber 2500→250）。
fn explicit_projection() -> ResourceProjection {
    ResourceProjection::explicit(&[(0, 0, 0), (0, 1, 5000), (0, 2, 2500)])
}

// ═══════════════════════════
// T1 身份钉（摘要＋语料档直读）
// ═══════════════════════════

/// 消费摘要 LF 归一 sha256 身份钉＋ResourceBar.fdf 语料档 sha16 直读复核。
#[test]
fn identity_pins() {
    let emu = std::fs::read(Path::new(EVIDENCE).join("summaries/e0333d-hud-ev3-emu.txt"))
        .expect("emu 摘要");
    let stat = std::fs::read(Path::new(EVIDENCE).join("summaries/e0333d-hud-ev3-static.txt"))
        .expect("static 摘要");
    assert_eq!(norm_sha(&emu), EMU_SUMMARY_SHA, "emu 摘要 LF 归一 sha256");
    assert_eq!(
        norm_sha(&stat),
        STATIC_SUMMARY_SHA,
        "static 摘要 LF 归一 sha256"
    );
    let path = Path::new(INSTALL).join("War3Patch.mpq");
    let mut archive = Archive::open(&path).expect("War3Patch.mpq 开档");
    let crypt = CryptTable::new();
    let fdf = archive
        .read_file(&crypt, bc::FDF_PATH.as_bytes())
        .expect("ResourceBar.fdf 抽取");
    let sha = sha256(&fdf);
    assert!(sha.starts_with(bc::FDF_SHA16), "sha16 {sha}");
}

/// EV5 两摘要身份钉（HUD-W6 交付面锚——增补（HUD-EV5）static 267/267＋
/// emu 76/76）。
#[test]
fn ev5_identity_pins() {
    let emu = std::fs::read(Path::new(EVIDENCE).join("summaries/e0333f-hud-ev5-emu.txt"))
        .expect("EV5 emu 摘要");
    let stat = std::fs::read(Path::new(EVIDENCE).join("summaries/e0333f-hud-ev5-static.txt"))
        .expect("EV5 static 摘要");
    assert_eq!(
        norm_sha(&emu),
        EV5_EMU_SUMMARY_SHA,
        "EV5 emu 摘要 LF 归一 sha256"
    );
    assert_eq!(
        norm_sha(&stat),
        EV5_STATIC_SUMMARY_SHA,
        "EV5 static 摘要 LF 归一 sha256"
    );
}

// ═══════════════════════════
// T2 会话级发射全链（活会话帧）
// ═══════════════════════════

/// 活会话帧发射全链：显式投影→apply（三腿）→bind_covers/hover_env 供给→
/// emit（显式域全供给）→矩形/文本 quad/盖矩形/命中记录逐面对拍。
#[test]
fn session_emission_live_full_chain() {
    let session = real_session();
    let mut rt = bound_runtime(&session);
    let proj = explicit_projection();
    let mut link = HudSessionLink::new(0);
    let wiring = link.apply(&mut rt, &session, &proj);
    assert_eq!(wiring.phase, Phase::WaitWorld);
    let readout = wiring.readout.as_ref().expect("显式投影全槽在域");

    // 数值面→texts 组合（腿二→发射面接口；gold=500/lumber=250，食物/维护缺席）。
    let st = station_texts(readout);
    assert_eq!(st[0].as_deref(), Some("500"), "H4 站式 format_u32");
    assert_eq!(st[1].as_deref(), Some("250"));
    assert!(st[2].is_none() && st[3].is_none(), "维护/食物缺席");
    let texts: [Option<&str>; 4] = [st[0].as_deref(), st[1].as_deref(), None, None];

    // 盖绑定＋悬停环境（显式供给——运行期来源未接线）。
    link.bind_covers(0x5151_5151);
    {
        let env = link.hover_env_mut();
        env.pref_on = true;
        env.cui_field_nonzero = true;
        env.observer = false;
        env.tooltip_frame = 0x1234;
    }

    // oracle 基：四帧矩形与盖0 矩形（已验收入口——e0333e 验收面）。
    let host = [0.0f32, 0.0, 270.625, 17.44];
    let rects = em::string_frame_rects(host, UI_SCALE);
    let cover_w = bc::COVER_WIDTH * UI_SCALE;
    let cover_h = bc::COVER_HEIGHT * UI_SCALE;
    let tr0 = em::anchor_point_px(2, 0.0, 0.0, rects[0]);
    let cover0 = em::rect_from_point(2, tr0, cover_w, cover_h);

    // 显式域全供给 emit（mouse=盖0 内点）。
    let colours = [0xffff_ffffu32; 4];
    let inputs = EmissionInputs {
        host_px: Some(host),
        ui_scale: UI_SCALE,
        y_scale: Y_SCALE,
        provider: Some(&FixedGlyphs),
        texts: Some(texts),
        colours: Some(colours),
        fps_source: None,
        mem_source: None,
        mouse: Some([cover0[0] + 5.0, cover0[1] + 5.0]),
        texture_of: None,
        tip: None,
        host_428_px: None,
        tip_build: None,
    };
    let emi = link.emit(&inputs);

    // 矩形面对拍（组合序＝rects 从 host 解出）。
    let got_rects = emi.string_rects.expect("几何域在场");
    for i in 0..4 {
        for k in 0..4 {
            assert_eq!(
                got_rects[i][k].to_bits(),
                rects[i][k].to_bits(),
                "String 帧{i}矩形 c[{k}]"
            );
        }
    }
    let got_covers = emi.cover_rects.expect("盖矩形在场");
    for i in 0..4 {
        let tri = em::anchor_point_px(2, 0.0, 0.0, rects[i]);
        let want = em::rect_from_point(2, tri, cover_w, cover_h);
        assert_eq!(got_covers[i].x0.to_bits(), want[0].to_bits(), "盖{i} x0");
        assert_eq!(got_covers[i].y0.to_bits(), want[1].to_bits(), "盖{i} y0");
        assert_eq!(got_covers[i].x1.to_bits(), want[2].to_bits(), "盖{i} x1");
        assert_eq!(got_covers[i].y1.to_bits(), want[3].to_bits(), "盖{i} y1");
    }

    // 文本 quad：帧0/1 各 3 字（"500"/"250"，Right 对齐），帧2/3 缺席＝零。
    assert_eq!(emi.text_quads.len(), 6, "帧0 3字＋帧1 3字");
    let line = bc::TEMPLATE_HEIGHT * UI_SCALE;
    assert_quads_at(
        &emi.text_quads[0..3],
        &oracle_row(3, 4.0, MarkupAlign::Right, rects[0], line),
        "帧0 500",
    );
    assert_quads_at(
        &emi.text_quads[3..6],
        &oracle_row(3, 4.0, MarkupAlign::Right, rects[1], line),
        "帧1 250",
    );
    for q in &emi.text_quads {
        assert_eq!(q.texture, 7, "provider 纹理下标");
        assert_eq!(
            q.color.map(|c| (c * 255.0).round() as u8),
            [255, 255, 255, 255],
            "显式白（站面色未钉域）"
        );
    }
    assert!(emi.fps_quads.is_empty(), "FPS/mem 缺席＝零 quad");
    assert!(emi.tip.is_none(), "tip 域缺席");

    // 命中记录：入盖0＝Deliver 5→Tooltip（H9 四门全开面）。
    assert_eq!(
        emi.hover_ops,
        vec![HoverOp::Deliver { code: 5 }, HoverOp::Tooltip],
        "进入派发序（Deliver 先于处理器门面——H9 已验收模型序）"
    );
    assert_eq!(emi.cover_hit, Some(0), "命中盖序");
    // 改钉（HUD-TIP-W R352 链承载）：门过＋命中 ⇒ RouteBuild 路由面跑；
    // 构建输入域缺席（本测试未供 tip_build）⇒ 结构化缺口登记＝缺席如实
    // （原「缺席域段零 gaps」钉在 tip 链承载未接线时代）。
    assert!(
        emi.gaps.contains(&"tip_build_inputs_absent"),
        "构建输入缺席＝结构化缺口（tip 链承载 R352）"
    );

    // 活会话帧结构面不变（基线 0 quads：CinematicPanel ctor 隐藏——发射
    // 记录不进 DrawList，GPU 接线归渲染线消费窗）。
    let (_list, stats) = rt.first_frame();
    assert_eq!(stats.quads, BASELINE_QUADS, "结构面不变");
    assert_eq!(
        stats.ctor_hidden,
        vec!["CinematicPanel"],
        "ctor 隐藏成员在表"
    );
}

// ═══════════════════════════
// T3 命中环跨帧态
// ═══════════════════════════

/// 命中环跨帧态（CoverHover 挂 link）：入盖0→换盖2（先离旧后进新）→离界→
/// 同位不重派发。
#[test]
fn cover_hit_cross_frame_state() {
    let session = real_session();
    let mut rt = bound_runtime(&session);
    let proj = explicit_projection();
    let mut link = HudSessionLink::new(0);
    link.apply(&mut rt, &session, &proj);
    link.bind_covers(0x5151_5151);
    {
        let env = link.hover_env_mut();
        env.pref_on = true;
        env.cui_field_nonzero = true;
        env.observer = false;
        env.tooltip_frame = 0x1234;
    }
    let host = [0.0f32, 0.0, 270.625, 17.44];
    let rects = em::string_frame_rects(host, UI_SCALE);
    let tr0 = em::anchor_point_px(2, 0.0, 0.0, rects[0]);
    let cover0 = em::rect_from_point(
        2,
        tr0,
        bc::COVER_WIDTH * UI_SCALE,
        bc::COVER_HEIGHT * UI_SCALE,
    );
    let tr2 = em::anchor_point_px(2, 0.0, 0.0, rects[2]);
    let cover2 = em::rect_from_point(
        2,
        tr2,
        bc::COVER_WIDTH * UI_SCALE,
        bc::COVER_HEIGHT * UI_SCALE,
    );
    let mk = |mouse: Option<[f32; 2]>| EmissionInputs {
        host_px: Some(host),
        ui_scale: UI_SCALE,
        y_scale: Y_SCALE,
        provider: None,
        texts: None,
        colours: None,
        fps_source: None,
        mem_source: None,
        mouse,
        texture_of: None,
        tip: None,
        host_428_px: None,
        tip_build: None,
    };

    // 帧1：入盖0。
    let e1 = link.emit(&mk(Some([cover0[0] + 5.0, cover0[1] + 5.0])));
    assert_eq!(
        e1.hover_ops,
        vec![HoverOp::Deliver { code: 5 }, HoverOp::Tooltip],
        "帧1 进入"
    );
    assert_eq!(e1.cover_hit, Some(0));
    // 帧2：换盖2——先离旧（6→HideTooltip）后进新（5→Tooltip）。
    let e2 = link.emit(&mk(Some([cover2[0] + 5.0, cover2[1] + 5.0])));
    assert_eq!(
        e2.hover_ops,
        vec![
            HoverOp::Deliver { code: 6 },
            HoverOp::HideTooltip,
            HoverOp::Deliver { code: 5 },
            HoverOp::Tooltip,
        ],
        "帧2 换盖＝离开先于进入（R140 工程承载沿守）"
    );
    assert_eq!(e2.cover_hit, Some(2));
    // 帧3：离界。
    let e3 = link.emit(&mk(Some([6000.0, 6000.0])));
    assert_eq!(
        e3.hover_ops,
        vec![HoverOp::Deliver { code: 6 }, HoverOp::HideTooltip],
        "帧3 离开"
    );
    assert_eq!(e3.cover_hit, None);
    // 离开臂清悬停面（H9：tooltip_flag=0、bar_hover=(0,0)）。
    assert_eq!(link.hover_env_mut().tooltip_flag, 0);
    assert_eq!(link.hover_env_mut().bar_hover, (0, 0));
    // 帧4：同位不重派发。
    let e4 = link.emit(&mk(Some([6000.0, 6000.0])));
    assert!(e4.hover_ops.is_empty(), "帧4 同位零派发");
    assert_eq!(e4.cover_hit, None);
}

// ═══════════════════════════
// T4 tip 域（命中→构建体→replay→tip 记录）
// ═══════════════════════════

/// 语料键值行机械截取（EV2 tooltip static §6：`PASS GlobalStrings.fdf：KEY "值"…`
/// ——e0333e 同形）。
fn corpus_value(static_lines: &[String], key: &str) -> String {
    let needle = format!("{key} \"");
    let line = static_lines
        .iter()
        .find(|l| l.contains(&needle))
        .unwrap_or_else(|| panic!("键值行 {key}"));
    let rest = &line[line.find(&needle).expect("键行") + needle.len()..];
    rest[..rest.find('"').expect("闭引号")].to_string()
}

fn string_domain(pairs: &[(String, String)]) -> StringDomain {
    let body: String = pairs
        .iter()
        .map(|(k, v)| format!("    {k} \"{v}\",\n"))
        .collect();
    let fdf = format!("StringList {{\n{body}}}\n");
    let doc = war3::fdf::parse(&fdf).expect("FDF 解析");
    StringDomain::from_documents(std::iter::once(&doc)).expect("域构建")
}

/// tip 域全链：命中（Deliver 5→Tooltip op）→构建体 `tooltip::build`（黄金支
/// V1 形）→`replay_build` 帧回放→emit tip 域→tip 记录透传（背景纹理记录/
/// 行 quad/gaps 缺口登记面——已验收入口产物，e0333e T7 同源向量）。
#[test]
fn tip_emission_via_session() {
    let stat = read_lines("summaries/e0333c-tooltip-static.txt");
    let a_dom = string_domain(&[
        ("COLON_GOLD".to_string(), corpus_value(&stat, "COLON_GOLD")),
        (
            "RESOURCE_UBERTIP_GOLD".to_string(),
            corpus_value(&stat, "RESOURCE_UBERTIP_GOLD"),
        ),
    ]);
    let b_dom = StringDomain::default();
    let cells = |idx: i32| match idx {
        war3::game_hud::resources::read_chain::PS_GOLD => Some(12345), // H1 raw：/10 ⇒ 1234
        _ => None,
    };
    let mut table = upkeep::TableCache::new();
    let mut food = food_cap::Cache::new();
    let sources = upkeep::Sources::EMPTY;
    let mut log: Vec<LookupQuery> = Vec::new();
    let mut ops: Vec<TooltipOp> = Vec::new();
    {
        let mut env = TooltipEnv {
            table: &mut table,
            row_selector: 0,
            sources,
            food: &mut food,
            food_source: food_cap::Source::Absent,
            l10n: L10n {
                a: &a_dom,
                b: &b_dom,
            },
            local_record: Some(&cells),
            observed: None,
            observer_name: "",
            name_size: 0x20,
            ceiling: 100,
            tax_gold: [0.0; 10],
            tax_lumber: [0.0; 10],
            tax_mult: 1.0,
            tip_frame: Some(0x5151_0000),
        };
        let covers = [0x100u32, 0x101, 0x102, 0x103];
        let rc = war3::game_hud::resources::tooltip::build(
            1, &covers, covers[0], &mut env, &mut log, &mut ops,
        );
        assert_eq!(rc, 0, "构建体返 0（emu §1）");
    }
    // 帧回放（V1 形——e0333e 同法）。
    let mut ui = tf::CGameUIFace::default();
    let (mut frame, _ctor_ops) = tf::lazy_get(&mut ui, 0x1234, 0).expect("缺席路 ctor");
    frame.render1.height = 0.02;
    frame.render2.height = 0.02;
    frame.render3.height = 0.02;
    frame.render1.width_measure = 0.15;
    let mut bar_hover = (0i32, 0u32);
    let rows = tf::replay_build(&ops, &mut frame, &mut bar_hover);
    assert!(!rows.is_empty(), "行集 op 非空");

    // 会话链：命中进盖0（Deliver 5→Tooltip）→emit tip 域。
    let session = real_session();
    let mut rt = bound_runtime(&session);
    let proj = explicit_projection();
    let mut link = HudSessionLink::new(0);
    link.apply(&mut rt, &session, &proj);
    link.bind_covers(0x5151_5151);
    {
        let env = link.hover_env_mut();
        env.pref_on = true;
        env.cui_field_nonzero = true;
        env.observer = false;
        env.tooltip_frame = 0x1234;
    }
    let host = [0.0f32, 0.0, 270.625, 17.44];
    let rects = em::string_frame_rects(host, UI_SCALE);
    let tr0 = em::anchor_point_px(2, 0.0, 0.0, rects[0]);
    let cover0 = em::rect_from_point(
        2,
        tr0,
        bc::COVER_WIDTH * UI_SCALE,
        bc::COVER_HEIGHT * UI_SCALE,
    );
    let inputs = EmissionInputs {
        host_px: Some(host),
        ui_scale: UI_SCALE,
        y_scale: Y_SCALE,
        provider: Some(&FixedGlyphs),
        texts: None,
        colours: None,
        fps_source: None,
        mem_source: None,
        mouse: Some([cover0[0] + 5.0, cover0[1] + 5.0]),
        texture_of: Some(&|n| match n {
            "ToolTipBackground" => Some(3),
            "ToolTipBorder" => Some(4),
            _ => None,
        }),
        tip: Some(&frame),
        host_428_px: Some([500.0, 550.0, 800.0, 600.0]),
        tip_build: None,
    };
    let emi = link.emit(&inputs);
    assert_eq!(
        emi.hover_ops,
        vec![HoverOp::Deliver { code: 5 }, HoverOp::Tooltip],
        "命中派发在先（构建体衔接输入）"
    );
    // tip 记录（V1 黄金支：背景九宫9＋行1 8字＋行3 12字；行2 NULL 零 quad）。
    let tip = emi.tip.as_ref().expect("tip 域在场");
    assert_eq!(tip.quads.len(), 9 + 8 + 12, "背景9+行1(8字)+行3(12字)");
    assert_eq!(
        tip.texture_names,
        vec![
            (3u32, "ToolTipBackground".to_string()),
            (4u32, "ToolTipBorder".to_string()),
        ],
        "背景纹理记录（中块先、边片后＝首见序）"
    );
    assert!(tip.missing_textures.is_empty());
    assert!(
        !tip.gaps.contains(&"tooltip_border_nine_slice_e0223"),
        "九宫缺口＝描述体实例面闭合后退役"
    );
    assert!(tip.gaps.contains(&"render1_wrap_width_unpinned"));
    // 改钉（HUD-TIP-W R352 链承载）：命中环 Tooltip ⇒ RouteBuild 路由面跑；
    // 构建输入域缺席 ⇒ 结构化缺口登记（原零 gaps 钉在链承载未接线时代）。
    assert!(
        emi.gaps.contains(&"tip_build_inputs_absent"),
        "构建输入缺席＝结构化缺口（tip 链承载 R352）"
    );
}

// ═══════════════════════════
// T5 缺席域与结构化行
// ═══════════════════════════

/// 缺席域（产品路径缺省）：零发射记录＋行 absent 面；部分域（仅几何）＝
/// 记录如实（rects 在场、文本/命中/tip 零）。
#[test]
fn absent_domain_zero_emission() {
    let session = real_session();
    let mut rt = bound_runtime(&session);
    let proj = explicit_projection();
    let mut link = HudSessionLink::new(0);
    link.apply(&mut rt, &session, &proj);

    let mut e0 = link.emit(&EmissionInputs::absent());
    assert!(e0.is_empty(), "缺席域＝零发射记录");
    assert_eq!(
        emission_line(&e0),
        "HUD-EMISSION rects=absent text_quads=0 fps_quads=0 covers=absent hover=0 tip=absent gaps=0",
        "行 absent 面"
    );

    // 仅几何域（host_px 在场、文本/鼠标缺席）：rects/covers 在场、零 quad
    // 零派发——域段前置全在场才跑，行如实。
    let inputs = EmissionInputs {
        host_px: Some([0.0, 0.0, 270.625, 17.44]),
        ..EmissionInputs::absent()
    };
    e0 = link.emit(&inputs);
    assert!(!e0.is_empty(), "几何域在场＝非空记录");
    assert!(e0.string_rects.is_some() && e0.cover_rects.is_some());
    assert!(e0.text_quads.is_empty() && e0.hover_ops.is_empty() && e0.tip.is_none());
    assert_eq!(
        emission_line(&e0),
        "HUD-EMISSION rects=on text_quads=0 fps_quads=0 covers=on hover=0 tip=absent gaps=0",
        "行部分域面"
    );
}

// ═══════════════════════════
// T6 勘误 K11 修面＋成本锚链 E6 内化（会话 tip 面）
// ═══════════════════════════

/// K11：图标 0 锚 y＝0xbb83126f 真值（EV3 摘要 0xbb83d70a 全镜像零站——
/// `0x6f384af1` 原始字节 `c7 44 24 04 6f 12 83 bb`）；E6：成本渲染[k] ctor
/// 锚链内化（static §2E 站5＝(slot3, rel=icon[k], id5, 0.003125, 0)）——
/// ctor 锚记录六站全量＋会话 tip 面内化链行为向量（R140 显式输入退役）。
#[test]
fn k11_fix_and_cost_chain_internalized() {
    // K11 位型钉（EV5 static §2E 站引证＋§4 位型行）。
    assert_eq!(tf::ICON0_ANCHOR_Y_BITS, 0xbb83_126f, "K11 位型");
    assert_eq!(tf::ICON0_ANCHOR_Y, -0.0040000001899898052f32, "K11 真值");
    // ctor 锚记录＝六站全量（渲染1/渲染2/icon0/成本渲染[i]/icon i/渲染3/
    // 子对象——成本渲染站入列＝R140 缺口闭合）。
    let (frame, _) = tf::TipFrame::construct(0x1234, 1);
    let targets: Vec<&str> = frame.ctor_anchors.iter().map(|a| a.target).collect();
    assert_eq!(
        targets,
        vec![
            "render1",
            "render2",
            "icon_0",
            "cost_render_i",
            "icon_i",
            "cost_render_i",
            "icon_i",
            "cost_render_i",
            "icon_i",
            "cost_render_i",
            "render3",
            "child",
        ],
        "ctor 锚链六站全量"
    );
    let ca = frame
        .ctor_anchors
        .iter()
        .find(|a| a.target == "cost_render_i")
        .expect("成本渲染锚在列");
    assert_eq!(ca.slot, 3, "站5 slot");
    assert_eq!(ca.rel, "icon_i", "站5 rel=icon[k]");
    assert_eq!(ca.id, 5, "站5 id");
    assert_eq!(ca.x, tf::COST_ANCHOR_X.to_bits(), "站5 x=0.003125");
    assert_eq!(ca.y_bits, 0, "站5 y=0");
    let ia = frame
        .ctor_anchors
        .iter()
        .find(|a| a.target == "icon_0")
        .expect("icon0 锚在列");
    assert_eq!(ia.y_bits, 0xbb83_126f, "icon0 锚 y＝K11 真值位型");

    // 会话 tip 面：V2 形行集→内化链 icon0/icon1 行为向量。
    let mut frame = tf::TipFrame::construct(0x1234, 0).0;
    frame.render1.height = 0.02;
    frame.render2.height = 0.02;
    frame.render3.height = 0.02;
    frame.render1.width_measure = 0.15;
    let mut rows: Vec<tf::RowOp> = Vec::new();
    frame.row_set(
        Some(b"Line1"),
        Some(b"Line2"),
        Some(b"Ubertip"),
        [100, 50, 0],
        0,
        &mut rows,
    );
    let mut link = HudSessionLink::new(0);
    let host428 = [500.0f32, 550.0, 800.0, 600.0];
    let emi = link.emit(&EmissionInputs {
        host_px: None,
        ui_scale: UI_SCALE,
        y_scale: Y_SCALE,
        provider: Some(&FixedGlyphs),
        texts: None,
        colours: None,
        fps_source: None,
        mem_source: None,
        mouse: None,
        texture_of: Some(&|_| Some(0)),
        tip: Some(&frame),
        host_428_px: Some(host428),
        tip_build: None,
    });
    let tip = emi.tip.as_ref().expect("tip 域在场");
    let br = em::anchor_point_px(8, 0.0, tf::LAZY_ANCHOR_Y * UI_SCALE, host428);
    let tip_rect = em::rect_from_point(8, br, frame.width * UI_SCALE, frame.height * UI_SCALE);
    let r1_tl = em::anchor_point_px(
        0,
        tf::RENDER1_ANCHOR_X * UI_SCALE,
        tf::LINE_ANCHOR_Y * UI_SCALE,
        tip_rect,
    );
    let r1_rect = [r1_tl[0], r1_tl[1], r1_tl[0], r1_tl[1] + 0.02 * UI_SCALE];
    let icon0_tl = em::anchor_point_px(6, 0.0, tf::ICON0_ANCHOR_Y * UI_SCALE, r1_rect);
    let side = tf::ICON_SIZE * UI_SCALE;
    let icon0 = [
        icon0_tl[0],
        icon0_tl[1],
        icon0_tl[0] + side,
        icon0_tl[1] + side,
    ];
    // 内化链：成本0＝own3↔icon0 点5、x=0.003125（站5）；图标1＝own3↔成本0
    // 点5、x=0.00625（站4）。
    let cost_tl = em::anchor_point_px(5, tf::COST_ANCHOR_X * UI_SCALE, 0.0, icon0);
    let cost0 = em::rect_from_point(3, cost_tl, 0.0, frame.costs[0].height * UI_SCALE);
    let p1 = em::anchor_point_px(5, tf::ICON_STEP_X * UI_SCALE, 0.0, cost0);
    let icon1 = em::rect_from_point(3, p1, side, side);
    for (name, want) in [("icon0", &icon0), ("icon1", &icon1)] {
        assert!(
            tip.quads
                .iter()
                .any(|q| q.dst.map(f32::to_bits) == want.map(f32::to_bits)),
            "{name} 内化链 quad 在场"
        );
    }
    assert!(
        tip.gaps.contains(&"cost_justify_unpinned_left_carried"),
        "对齐未钉缺口沿守"
    );
    assert!(
        !tip.gaps
            .contains(&"cost_render_ctor_anchor_chain_untranscribed"),
        "锚链内化＝缺口退役"
    );
}

// ═══════════════════════════
// T7 FPS/mem 站正文（E4——emu §7 行为向量＋会话文本域接入）
// ═══════════════════════════

/// 换算核位型（emu 7A/7E/7F/7H 机械对拍——f32 除/乘链后升双）。
#[test]
fn fps_mem_conversion_bit_patterns() {
    // FPS：f32(123456)÷100.0f（divss）＝0x449a51ec，升双＝emu 7A f64 位型。
    assert_eq!(
        fm::fps_value(123456).to_bits(),
        0x449a_51ec,
        "7A f32 除链位型"
    );
    assert_eq!(
        (fm::fps_value(123456) as f64).to_bits(),
        0x4093_4a3d_8000_0000,
        "7A 升双位型（LE 000000803d4a9340）"
    );
    // 7E 负计数：−5→+2^32→f32=4294967296.0→÷100=42949672.0。
    assert_eq!(fm::fps_value(-5) as f64, 42949672.0, "7E 值");
    assert_eq!(
        (fm::fps_value(-5) as f64).to_bits(),
        0x4184_7ae1_4000_0000,
        "7E f64 位型（LE 00000040e17a8441）"
    );
    // mem：×2^-20（mulss）。
    assert_eq!(
        fm::mem_mb_value(0x61000).to_bits(),
        0x3ec2_0000,
        "7F 0x61000→0.37890625 位型"
    );
    assert_eq!(
        fm::mem_mb_value(0x40800).to_bits(),
        0x3e81_0000,
        "7F 0x40800→0.251953125 位型"
    );
    // 7H 负累加：−1000000→+2^32→f32→×2^-20＝4095.04638671875。
    assert_eq!(
        (fm::mem_mb_value(-1000000) as f64).to_bits(),
        0x40af_fe17_c000_0000,
        "7H f64 位型（LE 000000c017feaf40）"
    );
}

/// FPS 站节流三段（emu 7A–7E 行为向量）。
#[test]
fn fps_station_throttle_vectors() {
    let mut st = fm::FpsStation::new();
    // 7A 首调：空串＋正文双写、tick 记录。
    let w = st.step(1000, 123456);
    assert!(w.reset_written, "首调空串重置");
    assert_eq!(w.text_written.as_deref(), Some(" FPS: 1234.6"), "首调正文");
    assert_eq!(st.last_tick(), 1000);
    // 7B Δ∈[250,10000]：仅正文、无空串重置、记 tick。
    let w = st.step(1300, 123456);
    assert!(!w.reset_written);
    assert!(w.text_written.is_some());
    assert_eq!(st.last_tick(), 1300);
    // 7C Δ<250：零写零格式化、不记 tick。
    let w = st.step(1400, 123456);
    assert!(!w.reset_written && w.text_written.is_none());
    assert_eq!(st.last_tick(), 1300, "Δ<250 不记 tick");
    // 7D Δ>10000：空串重置＋正文双写。
    let w = st.step(20000, 123456);
    assert!(w.reset_written, "长窗空串重置");
    assert!(w.text_written.is_some());
    assert_eq!(st.last_tick(), 20000);
    // 7E 负计数正文（f32 链→42949672.0）。
    let mut st2 = fm::FpsStation::new();
    let w = st2.step(500, -5);
    assert_eq!(
        w.text_written.as_deref(),
        Some(" FPS: 42949672.0"),
        "7E %-4.1f 文本"
    );
}

/// mem 站节流＋空串写帧怪癖（emu 7F/7G/7H 行为向量）。
#[test]
fn mem_station_throttle_and_empty_frame_quirk() {
    let mut st = fm::MemStation::new();
    // 7G Δ<2.0f：全跳（返 None、不记时刻）。
    assert!(st.step(1.0, 0x61000, 0x40800).is_none());
    assert_eq!(st.last_time(), 0.0, "节流不记时刻");
    // 7F 过门：格式化恰 1 次＋写帧恰 1 次＝空串（格式化缓冲死值）。
    let w = st.step(5.0, 0x61000, 0x40800).expect("过门");
    assert_eq!(w.formatted_buffer, "mem (MB):  0.38/ 0.25", "7F %5.2f 文本");
    assert_eq!(w.frame_text, "", "写帧实参＝空串（引擎原版怪癖）");
    assert_eq!(st.last_time(), 5.0);
    // 7H 负累加（格式化缓冲观察面）。
    let w = st.step(10.0, -1000000, 0x40800).expect("过门");
    assert_eq!(w.formatted_buffer, "mem (MB): 4095.05/ 0.25", "7H 文本");
    // Δ==2.0 落穿（ja 门：2.0>Δ 才跳——等值不过门）。
    assert!(st.step(12.0, 0, 0).is_some(), "Δ==2.0 落穿");
}

/// E4 接线测试输入构造（显式生命周期——闭包形不携带）。
fn fps_mem_inputs<'a>(
    host: [f32; 4],
    fps: Option<FpsSource>,
    mem: Option<MemSource>,
    provider: Option<&'a dyn GlyphProvider>,
) -> EmissionInputs<'a> {
    EmissionInputs {
        host_px: Some(host),
        ui_scale: UI_SCALE,
        y_scale: Y_SCALE,
        provider,
        texts: None,
        colours: None,
        fps_source: fps,
        mem_source: mem,
        mouse: None,
        texture_of: None,
        tip: None,
        host_428_px: None,
        tip_build: None,
    }
}

/// 会话级文本域接站产出（E4 接线）：FPS 源→fps_quads 真正文；mem 源→
/// 写帧实参空串＝恒零 quad（怪癖承载）；源缺席→站不 step＝零 quad。
#[test]
fn session_fps_mem_text_from_stations() {
    let session = real_session();
    let mut rt = bound_runtime(&session);
    let proj = explicit_projection();
    let mut link = HudSessionLink::new(0);
    link.apply(&mut rt, &session, &proj);
    let host = [0.0f32, 0.0, 270.625, 17.44];
    // 帧1：FPS 首调双写（空串重置零 quad＋正文 quad）；mem 节流内（零 quad）。
    let emi = link.emit(&fps_mem_inputs(
        host,
        Some(FpsSource {
            now_tick: 1000,
            frame_count: 123456,
        }),
        Some(MemSource {
            now: 1.0,
            sum_a: 0,
            sum_b: 0,
        }),
        Some(&FixedGlyphs),
    ));
    assert_eq!(emi.fps_quads.len(), 12, "『 FPS: 1234.6』12 字形 quad");
    // 帧2：FPS Δ∈窗仅正文；mem 过门（格式化跑、写帧空串＝恒零 quad）。
    let emi = link.emit(&fps_mem_inputs(
        host,
        Some(FpsSource {
            now_tick: 1300,
            frame_count: 123456,
        }),
        Some(MemSource {
            now: 5.0,
            sum_a: 0x61000,
            sum_b: 0x40800,
        }),
        Some(&FixedGlyphs),
    ));
    assert_eq!(emi.fps_quads.len(), 12, "FPS 正文 quad（无 mem quad）");
    // 帧3：FPS Δ<250 零写＋mem 源缺席域——站态保持＝零 quad 如实。
    let emi = link.emit(&fps_mem_inputs(
        host,
        Some(FpsSource {
            now_tick: 1400,
            frame_count: 123456,
        }),
        None,
        Some(&FixedGlyphs),
    ));
    assert!(emi.fps_quads.is_empty(), "Δ<250 零写");
    // 帧4：源全缺席（provider 在场）＝站不 step＝零 quad。
    let emi = link.emit(&fps_mem_inputs(host, None, None, Some(&FixedGlyphs)));
    assert!(emi.fps_quads.is_empty(), "源缺席＝站不 step");
}

// ═══════════════════════════
// T8 bg 描述体实例面（E-0333 增补（HUD-EV5）§E——ctor 缺省→覆写终值→附着）
// ═══════════════════════════

/// ToolTipBorder bg 描述体：`FUN_6f0c30a0` ctor 缺省面（双 sstr 槽＋+0x38
/// 缺省 0.025＋余清零）→基 ctor `FUN_6f384770` 调用侧覆写终值（alpha 0xff/
/// 旗 1/+0x38=0.01/四角 0.0019）→附着 [tip+0xcc]；构造帧＝终值形已装。
#[test]
fn tooltip_bg_descriptor_instance_face() {
    // ctor 缺省面。
    let mut bg = tf::TooltipBg::ctor(tf::BG_BORDER_NAME, tf::BG_NAME);
    assert_eq!(bg.border_name, "ToolTipBorder", "sstr 槽1 边名");
    assert_eq!(bg.background_name, "ToolTipBackground", "sstr 槽2 底名");
    assert_eq!(bg.alpha, 0, "[+0x2c] ctor 清零");
    assert_eq!(bg.flag, 0, "[+0x30] ctor 清零");
    assert_eq!(
        bg.scale.to_bits(),
        tf::BG_SCALE_CTOR_BITS,
        "[+0x38] ctor 缺省 0.025（0x3ccccccd）"
    );
    assert_eq!(bg.corner_insets, [0.0; 4], "[+0x40..4c] ctor 清零");
    // 调用侧覆写终值面（站序 0x6f38483e..0x6f384871）。
    bg.install_call_site_overrides();
    assert_eq!(bg.alpha, tf::BG_ALPHA, "[+0x2c]=0xff");
    assert_eq!(bg.flag, 1, "[+0x30]=1");
    assert_eq!(bg.scale.to_bits(), 0x3c23_d70a, "[+0x38] 覆写终值 0.01");
    assert_eq!(
        bg.corner_insets,
        [f32::from_bits(tf::BG_CORNER_BITS); 4],
        "[+0x40..4c]=0.0019×4（位型 0x3af9096c）"
    );
    // 构造帧＝ctor→覆写终值已装（附着面 [tip+0xcc]≠0）。
    let (frame, ops) = tf::TipFrame::construct(0x1234, 0);
    let installed = frame.bg.as_ref().expect("构造帧附着 bg 实例面");
    assert_eq!(installed, &bg, "构造帧描述体＝终值形");
    assert!(frame.bg_present, "[tip+0xcc] 在场旗");
    assert!(ops.contains(&"background_0x34B"), "ctor op 序含背景站");
}
