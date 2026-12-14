//! HUD 发射域接线套件（HUD-EMIT-W R340 消费；2026-12-14；零 REA job）。
//!
//! 权威面＝E-0333 C-EV10-5（资源栏锚 2↔2 定谳）＋R329
//! `first_frame_anchored_rect` 落码面＋E-0235 定标（x=W/0.8、y=H/0.6）＋
//! E-0105（FRIZQT 锚）＋`game_hud::emission` 八件已验收入口（HUD-W5/W6）。
//! 验收向量＝纯函数机械向量＋语料门 smoke（DotA v6.83d 真档，缺失 panic
//! 不静默绿＝e0333f 同形）。**期望值绝不取自本实现输出**。

mod common;

use std::path::Path;

use war3::game_hud::first_frame::layout_rect_to_screen_px;
use war3::game_hud::HudAssetContext;
use war3::game_hud::HudRuntime;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const DOTA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/DotA v6.83d.w3x"
);

// ─────────────────────────
// T1 纯函数：engine→屏像素转换（R342 转换核；C-EV10-5 锚定矩形形状域）
// ─────────────────────────

#[test]
fn t01_layout_rect_to_screen_px_vectors() {
    // 全屏形：host c=[0,0,H,W] → [0,0,W,H]（翻转自证）。
    assert_eq!(
        layout_rect_to_screen_px([0.0, 0.0, 600.0, 800.0], 600.0),
        [0.0, 0.0, 800.0, 600.0],
        "T01a 全屏 800×600"
    );
    // 锚定矩形形状（C-EV10-5 域）：栏体 c=[top-height, right-width, top,
    // right]（右下两分量贴屏右/底）→ 屏顶行在上：y0=screen_h−c2（=0 顶贴）、
    // y1=screen_h−c0（=height 底）。
    let bar_h = 21.8f32;
    let bar_w = 338.28125f32;
    let c = [600.0 - bar_h, 800.0 - bar_w, 600.0, 800.0];
    let px = layout_rect_to_screen_px(c, 600.0);
    assert!(
        (px[0] - (800.0 - bar_w)).abs() <= 1e-4,
        "T01b x0=左=右−宽（实际 {:?}）",
        px
    );
    assert!(px[1].abs() <= 1e-4, "T01c y0=0（顶贴；实际 {:?}）", px);
    assert!((px[2] - 800.0).abs() <= 1e-4, "T01d x1=右");
    assert!((px[3] - bar_h).abs() <= 1e-4, "T01e y1=height（屏下向）");
}

// ─────────────────────────
// T2 语料门 smoke：resource_bar_emission_frame（DotA 真档绑定→锚定矩形）
// ─────────────────────────

fn real_session() -> war3::game_session::GameSession {
    let path = Path::new(DOTA);
    assert!(path.exists(), "缺基准语料 DotA v6.83d.w3x");
    let policy = war3::game_session::LoadPolicy {
        base_files: &["war3map.w3i"],
    };
    match war3::game_session::LoadSession::new(path, policy).run() {
        war3::game_session::StartOutcome::Started(s) => s,
        other => panic!("DotA 会话链应 Started：{other:?}"),
    }
}

#[test]
fn t02_resource_bar_emission_frame_corpus() {
    let session = real_session();
    let rt = match HudRuntime::bind(&session, HudAssetContext::new(INSTALL)) {
        Ok(rt) => rt,
        Err(e) => panic!("绑定失败：{e}"),
    };
    let frame = rt
        .resource_bar_emission_frame()
        .expect("T02 资源栏帧面应在场（ResourceBar.fdf 语料+锚 2↔2）");
    // ui_scale=800/0.8=1000；y_scale=600/0.6=1000（E-0235 定标勘误，R329）。
    // E-0235 定标公式复算同源（f32 0.6 舍入位型权威=实际计算——首跑
    // 1000.0 硬钉差 1 ULP＝钉值错自纠）。
    assert_eq!(
        frame.ui_scale.to_bits(),
        (800.0f32 / 0.8f32).to_bits(),
        "T02a ui_scale=800/0.8 复算"
    );
    assert_eq!(
        frame.y_scale.to_bits(),
        (600.0f32 / 0.6f32).to_bits(),
        "T02b y_scale=600/0.6 复算"
    );
    assert!((frame.ui_scale - 1000.0).abs() <= 1e-2, "T02a' 量级");
    assert!((frame.y_scale - 1000.0).abs() <= 1e-2, "T02b' 量级");
    // 宿主矩形＝屏右上（顶贴、右贴）：宽 0.33828125×1000、高 0.0218×1000。
    let bar_h = 21.8f32;
    let bar_w = 338.28125f32;
    assert!(
        (frame.host_px[0] - (800.0 - bar_w)).abs() <= 1e-3,
        "T02c x0（实际 {:?}）",
        frame.host_px
    );
    assert!(
        frame.host_px[1].abs() <= 1e-3,
        "T02d y0 顶贴（实际 {:?}）",
        frame.host_px
    );
    assert!((frame.host_px[2] - 800.0).abs() <= 1e-3, "T02e x1 右贴");
    assert!(
        (frame.host_px[3] - bar_h).abs() <= 1e-3,
        "T02f y1=高（实际 {:?}）",
        frame.host_px
    );
}

// ─────────────────────────
// T3 字体栈装配核（fontraster 门内；E-0105 FRIZQT 锚＋读取闭包注入）
// ─────────────────────────

#[cfg(feature = "fontraster")]
#[test]
fn t03_font_stack_from_hud_reader() {
    let session = real_session();
    let mut rt = match HudRuntime::bind(&session, HudAssetContext::new(INSTALL)) {
        Ok(rt) => rt,
        Err(e) => panic!("绑定失败：{e}"),
    };
    let mut read = |name: &str| rt.read_bytes(name);
    let font = match war3::menuflow::assemble::font::assemble_font_reads(&mut read) {
        Ok(f) => f,
        Err(msg) => panic!("T03 字体栈装配失败（语料 Fonts 域）：{msg}"),
    };
    // FRIZQT 主 face 装配＝cache 在场；probe 已在装配核内走 layout_line。
    let _ = font.cache;
    assert!(!font.file.is_empty(), "T03a file 恒等绑定面（E-0236①）");
    assert_eq!(
        font.file, r"Fonts\FRIZQT__.TTF",
        "T03b 主 face 文件名（装配核=读取路径恒等绑定）"
    );
}
