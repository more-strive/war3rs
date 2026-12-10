//! 屏 11 `GameChatroom` `ChatScrollBar` 子件／滑块重排／位置通知 契约验收套件
//! （E-0325 增补五事实⑬ 消费〔MENU-CHAT-SCROLLBAR-W，2026-12-10，契约 C-SB-1..5〕）。
//!
//! - 权威面：`docs/evidence/e0325.md` 事实⑬（洞③⑤＝子帧施加与通知绘制面闭合）＋
//!   事实⑥（增补四：绑定子帧施加宽 0.0165）＋勘误 2（ctor 尾双注册站两原语两事件）。
//! - 验收向量：`evidence/summaries/e0325g-chatwrap-ev.txt`（97/97 PASS，20,345 B，
//!   sha256 `bd94f5b6…0d783`）LF 归一身份钉＋真 MPQ 语料（`GameChatroom.fdf`／
//!   `Glue\StandardTemplates.fdf`）。
//! - 探针源：`evidence/parsers/probe_e0325g_chatwrap_ev.py`。
//! - 声明：钉值机械引用／模型逐句转录；消费窗零 REA job、零 War3.exe 启动/attach、
//!   零视觉判读。
//!
//! 测试结构：
//! - T0：摘要 LF 归一 sha256 身份钉＋`[PASS]` 计数；
//! - T1：C-SB-1 真档继承四件（名字／尺寸／纹理源全自生效 FDF 树）＋模板 Width
//!   0.0165＋`SliderLayoutVertical`＋增/减钮绑定在场（定位定谳面归
//!   `menu_chat_scrollbar_ev12`）；
//! - T2：C-SB-4 短历史隐藏（零发射）／溢出显示（背景＋滑块）＋C-SB-2 施加矩形；
//! - T3：C-SB-3 上/中/下锚（`thumb_offset` 单源＋垂直 BOTTOM 锚）；
//! - T4：C-SB-4 通知面（`0x40100064`→`+0x220=1` 一次重填）＋无通知路径＋
//!   `0x4009006b` 另语义（GameListDelete 不走本槽）；
//! - T5：C-SB-5 最终绘制面无重复子件（四件布局矩形不可解＝走查不发射＋发射面
//!   逐件唯一）。

mod common;

use std::path::{Path, PathBuf};

use common::sha256;
use war3::fdf::cframe::{def_node_from_tree, FrameArena, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::{LayoutRect, UiScale};
use war3::fdf::tree::{Definitions, FrameTree};
use war3::fdf::value::ValueFaces;
use war3::font::chain::FontHandle;
use war3::font::misc_ui::{MiscUiConfig, MISCUI_PATH};
use war3::glue::textarea::{
    event_triggers_refill, row_layout, scroll_rect, ScrollBarPartKind, ScrollBarParts,
    ScrollBarSubDef, TextAreaDef, TextAreaState, CTOR_FN, SCROLLBAR_CTOR_FN, SCROLL_CHILD_EVENT,
    SCROLL_GAMELIST_EVENT, SCROLL_GAMELIST_REGISTER_FN, SCROLL_SET_POSITION_FN,
    SCROLL_THUMB_OFFSET_FN, SCROLL_THUMB_RELAYOUT_FN, SCROLL_VALUE_EMIT_FN,
    SCROLL_VALUE_REGISTER_FN, TEXTAREA_GLOBAL_EVENT_FN, THUMB_ANCHOR_BOTTOM, THUMB_ANCHOR_LEFT,
};
use war3::loader::installroot::open_install_root_default;
use war3::menuflow::lan::chat_area::{emit_chat_area_rows, emit_chat_scrollbar_parts};
use war3::menuflow::lan::LanChatroomState;
use war3::mpq::chain::{ArchiveChain, OpenedFile};
use war3::pe::PeImage;
use war3::render::frameui::{
    layout_px_rects_with_widgets, node_frame_type, DrawQuad, GlyphProvider, WidgetRenderOverlay,
};

const SUMMARY_REL: &str = "evidence/summaries/e0325g-chatwrap-ev.txt";
const SUMMARY_SHA256_LF: &str = "bd94f5b6d39199801389d7cd9f47ff3f26bcf30c176ba23370104c416ef0d783";
const SUMMARY_LEN: usize = 20_345;
const CORPUS_REL: &str = "testdata/WarcraftIIIFrozenThrone";
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const FDF_CHATROOM_SHA256: &str =
    "7e804da84514766625f0f36898dedf21e30ed899a793907a208d3e465521a3fd";
const FDF_TEMPLATES_SHA256: &str =
    "5abcba7ab502e5bb5f703eb6e6428aa557f675a4e626049b56fbf256c0c3d73a";
const FDF_TEMPLATES_LEN: usize = 42_243;
const HOST: LayoutRect = LayoutRect {
    c: [0.0, 0.0, 600.0, 800.0],
};
const UI_SCALE: f32 = 1000.0;
/// 屏 11 `ChatTextArea` 布局矩形（px，y-down；T1/T6 同值）。
const TA_PX: [f32; 4] = [14.375, 453.125, 476.25, 547.5];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

// ─────────────────────────
// 真语料装载（缺席＝skip-with-reason）
// ─────────────────────────

struct Corpus {
    gamedir: PathBuf,
    dfa: Dfa,
    faces: ValueFaces,
    defs: Definitions,
    misc_ui: MiscUiConfig,
    fdf_sha: String,
    templates_sha: String,
    templates_len: usize,
}

fn load_corpus() -> Option<Corpus> {
    let root_dir = repo_root().join(CORPUS_REL);
    if !root_dir.is_dir() {
        return None;
    }
    let gamedir_str = format!("{}\\", root_dir.canonicalize().ok()?.to_string_lossy());
    let mut chain = ArchiveChain::new();
    let opened = open_install_root_default(&gamedir_str, &mut chain).ok()?;
    let gamedir = PathBuf::from(opened.root.base());
    let mut read_mpq = |name: &str| -> Vec<u8> {
        let OpenedFile::ArchiveHit {
            filerec: Some(fid), ..
        } = chain
            .open_file(name.as_bytes(), 0, &gamedir)
            .expect("open_file")
        else {
            panic!("missing archive file {name}");
        };
        let size = chain.files[fid].block.as_ref().unwrap().entry.real_size as usize;
        let mut buf = vec![0u8; size];
        let mut done = 0;
        while done < size {
            let n = chain
                .read_file_rec(fid, done as u64, &mut buf[done..])
                .unwrap();
            assert!(n > 0);
            done += n;
        }
        buf
    };
    let dll_bytes = std::fs::read(gamedir.join("Game.dll")).expect("read Game.dll");
    let game_dll = PeImage::parse(&dll_bytes).expect("parse Game.dll");
    let dfa = Dfa::from_pe(&game_dll).expect("dfa");
    let faces = ValueFaces::from_pe(&game_dll).expect("faces");
    let toc = String::from_utf8_lossy(&read_mpq("UI\\FrameDef\\FrameDef.toc")).into_owned();
    let mut paths: Vec<String> = toc.split_whitespace().map(str::to_owned).collect();
    for extra in [
        "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
        "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
        "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
    ] {
        paths.push(extra.to_string());
    }
    let defs = Definitions::load(paths, |p: &str| Ok::<Vec<u8>, std::io::Error>(read_mpq(p)))
        .expect("Definitions::load");
    let miscui = read_mpq(MISCUI_PATH);
    let misc_ui = MiscUiConfig::from_miscdata(&miscui);
    let fdf_sha = hex(&sha256(&read_mpq("UI\\FrameDef\\Glue\\GameChatroom.fdf")));
    let templates = read_mpq("UI\\FrameDef\\Glue\\StandardTemplates.fdf");
    let templates_sha = hex(&sha256(&templates));
    let templates_len = templates.len();
    Some(Corpus {
        gamedir,
        dfa,
        faces,
        defs,
        misc_ui,
        fdf_sha,
        templates_sha,
        templates_len,
    })
}

fn build_screen(c: &Corpus, root_name: &str) -> (FrameArena, FrameTree, FrameId) {
    let compiler = c.defs.compiler().expect("Definitions::compiler");
    let tree = compiler
        .build(root_name, &c.dfa, &c.faces)
        .unwrap_or_else(|e| panic!("build {root_name}: {e:?}"));
    let dnode = def_node_from_tree(&tree, tree.root());
    let mut arena = FrameArena::new();
    let root = arena.build_from_defs(&dnode);
    (arena, tree, root)
}

/// 定宽度量源（每字 `advance` px；行发射只需度量）。
#[derive(Clone, Copy)]
struct FixedProvider {
    advance: f32,
}

impl GlyphProvider for FixedProvider {
    fn advance(&self, _size: u16, _ch: char) -> Option<f32> {
        Some(self.advance)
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
                rect_origin[0] + 1.0,
                rect_origin[1] + 1.0,
            ],
            uv: [0.0; 4],
            uv_corners: None,
            texture: 0,
            color,
            frame_alpha: 1.0,
            z: None,
        })
    }
}

/// 已绑定滚动条节点（真档 `ChatScrollBar`——INHERITS WITHCHILDREN 展开体）。
fn scrollbar_node<'a>(tree: &'a FrameTree, name: &'a str) -> &'a war3::fdf::tree::Node {
    tree.named(name)
        .find(|n| node_frame_type(n) == Some("SCROLLBAR"))
        .unwrap_or_else(|| panic!("{name} 节点应存在（模板继承展开）"))
}

// ─────────────────────────
// T0：摘要身份钉
// ─────────────────────────

#[test]
fn t0_summary_sha256_pin() {
    let raw = std::fs::read(repo_root().join(SUMMARY_REL)).expect("e0325g 摘要应存在");
    assert_eq!(raw.len(), SUMMARY_LEN, "摘要 20,345 B");
    let lf: Vec<u8> = raw.into_iter().filter(|&b| b != b'\r').collect();
    assert_eq!(
        hex(&sha256(&lf)),
        SUMMARY_SHA256_LF,
        "E-0325 增补五摘要 LF 归一 sha256"
    );
    let text = String::from_utf8(lf).expect("摘要 UTF-8");
    assert_eq!(text.matches("[PASS]").count(), 97, "97/97 PASS");
    assert!(
        text.contains("## C. 洞③：ChatScrollBar 子帧施加与滑块定位绘制面"),
        "C 节（事实⑬ 洞③ 子帧施加面）标题在档"
    );
    assert!(
        text.contains("## G. 语料（模板滚动条原文摘录）"),
        "G 节语料在档"
    );
}

// ─────────────────────────
// T1：C-SB-1 真档继承四件
// ─────────────────────────

#[test]
fn t1_c_sb_1_real_corpus_inherited_four_parts() {
    let Some(c) = load_corpus() else {
        eprintln!("SKIP t1: 语料根缺席 ({CORPUS_REL})");
        return;
    };
    assert_eq!(
        hex(&sha256(&std::fs::read(c.gamedir.join("Game.dll")).unwrap())),
        GAME_DLL_SHA256
    );
    assert_eq!(c.fdf_sha, FDF_CHATROOM_SHA256, "GameChatroom.fdf 身份");
    assert_eq!(c.templates_len, FDF_TEMPLATES_LEN, "模板档 42,243 B");
    assert_eq!(c.templates_sha, FDF_TEMPLATES_SHA256, "模板档身份");

    let (arena, tree, root) = build_screen(&c, "GameChatroom");
    let mut chat = LanChatroomState::default();
    assert!(chat.apply_fdf_text_area(&arena, &tree, root));
    assert_eq!(
        chat.chat_area.scroll_child_name.as_deref(),
        Some("ChatScrollBar")
    );

    let node = scrollbar_node(&tree, "ChatScrollBar");
    // `TextAreaScrollBar "ChatScrollBar",`＝屏 11 空体只承模板 Width（事实⑬）。
    assert!(
        (node.layout.width.unwrap() as f32 - 0.0165).abs() < 1e-9,
        "模板 Width 0.0165 施加"
    );
    assert!(node.layout.height.is_none(), "空体无 Height 声明");
    assert!(node.layout.points.is_empty(), "空体无 SetPoint 声明");

    let parts = ScrollBarParts::bind(&tree, node);
    assert_eq!(parts.width.map(|w| w.to_bits()), Some(0.0165f32.to_bits()));
    assert!(
        parts.vertical,
        "SliderLayoutVertical 在位（`+0x1e4=1` 轴门）"
    );

    // ①背景背板：`ControlBackdrop "StandardScrollBarBackdrop"` → BACKDROP 子件直读。
    let backdrop = parts.backdrop.as_ref().expect("背景背板绑定");
    assert_eq!(backdrop.kind, ScrollBarPartKind::Backdrop);
    assert_eq!(backdrop.name, "StandardScrollBarBackdrop");
    assert_eq!(
        backdrop.background.as_deref(),
        Some("UI\\Widgets\\Glues\\GlueScreen-Scrollbar-BackdropBackground.blp")
    );
    assert_eq!(
        backdrop.edge_file.as_deref(),
        Some("UI\\Widgets\\Glues\\GlueScreen-Scrollbar-BackdropBorder.blp")
    );
    assert_eq!(
        (backdrop.width, backdrop.height),
        (None, None),
        "背板无尺寸"
    );

    // ②增钮／③减钮：0.015×0.015，背板 UpArrow/DownArrow。
    let inc = parts.inc.as_ref().expect("增钮绑定");
    assert_eq!(inc.kind, ScrollBarPartKind::IncButton);
    assert_eq!(inc.name, "StandardScrollBarIncButton");
    assert_eq!(
        inc.background.as_deref(),
        Some("UI\\Widgets\\Glues\\GlueScreen-Scrollbar-UpArrow.blp")
    );
    assert_eq!(inc.width.map(|v| v as f32), Some(0.015));
    assert_eq!(inc.height.map(|v| v as f32), Some(0.015));
    let dec = parts.dec.as_ref().expect("减钮绑定");
    assert_eq!(dec.kind, ScrollBarPartKind::DecButton);
    assert_eq!(dec.name, "StandardScrollBarDecButton");
    assert_eq!(
        dec.background.as_deref(),
        Some("UI\\Widgets\\Glues\\GlueScreen-Scrollbar-DownArrow.blp")
    );
    assert_eq!(dec.width.map(|v| v as f32), Some(0.015));
    assert_eq!(dec.height.map(|v| v as f32), Some(0.015));

    // ④滑块：0.01×0.01，SinglePlayerSkirmish-ScrollBarKnob.blp。
    let thumb = parts.thumb.as_ref().expect("滑块绑定");
    assert_eq!(thumb.kind, ScrollBarPartKind::Thumb);
    assert_eq!(thumb.name, "StandardThumbButton");
    assert_eq!(
        thumb.background.as_deref(),
        Some("UI\\Widgets\\Glues\\SinglePlayerSkirmish-ScrollBarKnob.blp")
    );
    assert_eq!(thumb.width.map(|v| v as f32), Some(0.01));
    assert_eq!(thumb.height.map(|v| v as f32), Some(0.01));

    // 四件为四个不同定义节点（层序/去重前提）。
    let ids: Vec<usize> = [&parts.backdrop, &parts.inc, &parts.dec, &parts.thumb]
        .into_iter()
        .map(|p| p.as_ref().unwrap().node.index())
        .collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), 4, "四件节点互异：{ids:?}");

    // 增/减钮定位站已由增补六事实⑯定谳（MENU-SCROLLBTN-W 消费）⇒ `placed` 在场；
    // 矩形承载与验收向量归 `menu_chat_scrollbar_ev12` 套件。
    assert_eq!(
        parts.placed_buttons(),
        vec![ScrollBarPartKind::IncButton, ScrollBarPartKind::DecButton]
    );
}

// ─────────────────────────
// T2：C-SB-4 显隐 ＋ C-SB-2 施加矩形
// ─────────────────────────

#[test]
fn t2_c_sb_4_hidden_short_history_and_visible_overflow() {
    let Some(c) = load_corpus() else {
        eprintln!("SKIP t2: 语料根缺席 ({CORPUS_REL})");
        return;
    };
    let (_arena, tree, _root) = build_screen(&c, "GameChatroom");
    let scale = UiScale::uniform(UI_SCALE);

    // (a) 短历史：ctor 隐藏（`+0x20c` 子帧隐藏）⇒ 零发射，但绑定与矩形仍可读。
    let mut chat = LanChatroomState::default();
    chat.chat_area.apply_def(&TextAreaDef {
        scrollbar_name: Some("ChatScrollBar".to_owned()),
        scrollbar_subframe: Some(ScrollBarSubDef {
            width: Some(0.0165),
        }),
        line_height: Some(0.01),
        line_gap: Some(0.0015),
        inset: Some(0.0),
        max_lines: Some(128),
    });
    chat.chat_area
        .set_font("Fonts\\dfst-m3u.ttf", 0.011, &mut |_, _| FontHandle::new(1));
    assert!(!chat.chat_area.scrollbar.visible, "入屏隐藏");
    let emit = emit_chat_scrollbar_parts(&chat.chat_area, &tree, TA_PX, scale);
    assert!(!emit.visible, "短历史隐藏");
    assert!(emit.list.quads.is_empty(), "隐藏＝子件零发射");
    assert!(emit.list.textures.is_empty());
    assert_eq!(
        emit.parts.thumb.as_ref().map(|p| p.name.as_str()),
        Some("StandardThumbButton"),
        "隐藏仍完成绑定"
    );

    // C-SB-2 施加矩形：`scroll_rect`（宽＝施加宽因子 0.0165、高＝内高 0.094375）。
    let scroll_ui = emit.scroll_rect_ui.expect("矩形可求值");
    assert!(
        (scroll_ui[0] - (-0.547_5)).abs() < 1e-6
            && (scroll_ui[1] - 0.459_75).abs() < 1e-6
            && (scroll_ui[2] - (-0.453_125)).abs() < 1e-9
            && (scroll_ui[3] - 0.476_25).abs() < 1e-9,
        "滚动条矩形 {scroll_ui:?}"
    );
    // 与单源复算同值（`row_layout`→`scroll_rect`）。
    let rect_ui = [-0.547_5, 0.014_375, -0.453_125, 0.476_25];
    let g = row_layout(
        rect_ui,
        chat.chat_area.scrollbar.width_factor,
        0.01,
        0.0015,
        0.0,
    );
    let recomputed = scroll_rect(rect_ui, 0.0, g.inner_height, 0.0165);
    for i in 0..4 {
        assert!((scroll_ui[i] - recomputed[i]).abs() < 1e-9, "轴 {i} 同值");
    }
    assert!((g.row_width - 0.428_875).abs() < 1e-9, "行框宽扣滚动条");

    // (b) 溢出：追加 12 行 → 帧更新置显示 ⇒ 背景＋滑块发射。
    for i in 1..=12 {
        chat.chat_area.append(&format!("msg {i}"));
    }
    let rows = emit_chat_area_rows(
        &mut chat.chat_area,
        TA_PX,
        scale,
        [800.0, 600.0],
        1.0,
        &FixedProvider { advance: 10.0 },
    )
    .expect("字体已施应出字");
    assert!(!rows.is_empty());
    assert!(chat.chat_area.scrollbar.visible, "溢出起步显示");
    assert_eq!(chat.chat_area.scrollbar.upper.to_bits(), 4.0f32.to_bits());

    let emit = emit_chat_scrollbar_parts(&chat.chat_area, &tree, TA_PX, scale);
    assert!(emit.visible);
    // E-0223④ 两模式：背景片 1＋EdgeFile 九宫 8＝9；增补六布点两钮＋滑块 1 ⇒ 共 12。
    assert_eq!(emit.list.quads.len(), 12, "背景 9＋滑块 1＋两钮 2");
    let tex: Vec<&str> = emit.list.textures.iter().map(String::as_str).collect();
    assert_eq!(
        tex,
        vec![
            "UI\\Widgets\\Glues\\GlueScreen-Scrollbar-BackdropBackground.blp",
            "UI\\Widgets\\Glues\\GlueScreen-Scrollbar-BackdropBorder.blp",
            "UI\\Widgets\\Glues\\SinglePlayerSkirmish-ScrollBarKnob.blp",
            "UI\\Widgets\\Glues\\GlueScreen-Scrollbar-UpArrow.blp",
            "UI\\Widgets\\Glues\\GlueScreen-Scrollbar-DownArrow.blp",
        ],
        "纹理表＝背板背景→边框→滑块→inc→dec（增补七事实㉔ 绘制序＝背板→拇指→inc→dec）"
    );
    assert_eq!(emit.list.texture_flags.len(), emit.list.textures.len());
    // 宿主矩形＝施加矩形（px，y-down）。
    let want_frame = [459.75, 453.125, 476.25, 547.5];
    let bg = &emit.list.quads[0];
    assert_eq!(bg.texture, 0);
    // BackdropBackgroundInsets 0.004×4 → 背景片内缩 4 px。
    let want_bg = [463.75, 457.125, 472.25, 543.5];
    for i in 0..4 {
        assert!(
            (bg.dst[i] - want_bg[i]).abs() < 1e-3,
            "背景片 dst={:?}（期望 {want_bg:?}）",
            bg.dst
        );
    }
    // TileBackground ⇒ uv 平铺倍数（帧宽/尺寸×帧高/尺寸）。
    assert!(bg.uv[2] > 1.0 && bg.uv[3] > 1.0, "平铺 uv={:?}", bg.uv);
    // 九宫八片落在宿主矩形内且不越界。
    for q in &emit.list.quads[1..9] {
        assert!(q.dst[0] >= want_frame[0] - 1e-3 && q.dst[2] <= want_frame[2] + 1e-3);
        assert!(q.dst[1] >= want_frame[1] - 1e-3 && q.dst[3] <= want_frame[3] + 1e-3);
        assert_eq!(q.texture, 1, "九宫片走 EdgeFile 单贴图");
    }
    // 滑块＝创建序首位（增补七事实㉔：背板→拇指→inc→dec；纹理下标 2）。
    let thumb = &emit.list.quads[9];
    assert_eq!(thumb.texture, 2);
    let want_thumb = [463.0, 537.5, 473.0, 547.5];
    for i in 0..4 {
        assert!((thumb.dst[i] - want_thumb[i]).abs() < 1e-3, "滑块 dst");
    }
    // 增补七事实㉔ 两钮在拇指之后（发射序 背板→拇指→inc→dec；inc=UpArrow=3、
    // dec=DownArrow=4 末件）；矩形验收向量归 `menu_chat_scrollbar_ev12` T6。
    assert_eq!(
        emit.list.quads[10].texture, 3,
        "quad[10]=inc（UpArrow 继拇指后发射）"
    );
    assert_eq!(
        emit.list.quads[11].texture, 4,
        "quad[11]=dec（DownArrow 末件）"
    );
    assert_eq!(
        emit.buttons.iter().map(|(k, _)| *k).collect::<Vec<_>>(),
        vec![ScrollBarPartKind::IncButton, ScrollBarPartKind::DecButton],
        "buttons 列表序＝发射序 inc→dec"
    );
}

// ─────────────────────────
// T3：C-SB-3 上/中/下锚
// ─────────────────────────

#[test]
fn t3_c_sb_3_thumb_anchor_top_middle_bottom() {
    let Some(c) = load_corpus() else {
        eprintln!("SKIP t3: 语料根缺席 ({CORPUS_REL})");
        return;
    };
    let (_arena, tree, _root) = build_screen(&c, "GameChatroom");
    let scale = UiScale::uniform(UI_SCALE);

    let mut area = TextAreaState::new();
    area.apply_def(&TextAreaDef {
        scrollbar_name: Some("ChatScrollBar".to_owned()),
        scrollbar_subframe: Some(ScrollBarSubDef {
            width: Some(0.0165),
        }),
        line_height: Some(0.01),
        line_gap: Some(0.0015),
        inset: Some(0.0),
        max_lines: Some(128),
    });
    area.scrollbar.visible = true;
    area.scrollbar.lower = 0.0;
    area.scrollbar.upper = 4.0;

    // 垂直 BOTTOM 锚：底边中点对齐、`pos` 自滚动条底边向上（slot66 `SetPoint(7←7)`）。
    let len = 0.094_375_f32; // 施加高＝内高（内缩 0）
    let thumb = 0.01_f32;
    let travel = len - thumb; // 0.084375
    assert!((travel - 0.084_375).abs() < 1e-9);

    for (pos, want_offset) in [(0.0_f32, 0.0_f32), (2.0, travel * 0.5), (4.0, travel)] {
        area.scrollbar.pos = pos;
        let emit = emit_chat_scrollbar_parts(&area, &tree, TA_PX, scale);
        let r = emit.thumb_rect_ui.expect("滑块矩形");
        let off = area.scrollbar.thumb_offset(len, thumb);
        assert!(
            (off - want_offset).abs() < 1e-6,
            "pos {pos} 偏移 {off}（期望 {want_offset}）"
        );
        // 四边：下＝底+off、上＝下+0.01、左右＝滚动条中心 ±0.005。
        assert!(
            (r[0] - (-0.547_5 + want_offset)).abs() < 1e-6,
            "pos {pos} 下边"
        );
        assert!((r[2] - r[0] - 0.01).abs() < 1e-6, "滑块高＝FDF 0.01");
        let cx = (0.459_75_f32 + 0.476_25) * 0.5;
        assert!(
            (r[1] - (cx - 0.005)).abs() < 1e-6 && (r[3] - (cx + 0.005)).abs() < 1e-6,
            "pos {pos} 水平居中（cx={cx}）"
        );
        // 滑块不出滚动条带（0.094375 内）。
        assert!(r[0] >= -0.547_5 - 1e-6 && r[2] <= -0.453_125 + 1e-6);
    }

    // 端点贴边：pos 0＝底边贴滚动条底；pos 上限＝顶边贴滚动条顶。
    area.scrollbar.pos = 0.0;
    let bottom = emit_chat_scrollbar_parts(&area, &tree, TA_PX, scale)
        .thumb_rect_ui
        .unwrap();
    assert!((bottom[0] - (-0.547_5)).abs() < 1e-6, "底端贴底");
    area.scrollbar.pos = 4.0;
    let top = emit_chat_scrollbar_parts(&area, &tree, TA_PX, scale)
        .thumb_rect_ui
        .unwrap();
    assert!((top[2] - (-0.453_125)).abs() < 1e-6, "顶端贴顶");

    // px 面同式（顶档：dst y = [453.125, 463.125]）。滑块 quad 按拇指矩形同值寻件
    // （增补七事实㉔：拇指先于两钮发射＝quad[9]，非末件）。
    let emit = emit_chat_scrollbar_parts(&area, &tree, TA_PX, scale);
    let tr = emit.thumb_rect_ui.expect("滑块矩形可求值");
    let thumb_px = [
        tr[1] * scale.x,
        -tr[2] * scale.y,
        tr[3] * scale.x,
        -tr[0] * scale.y,
    ];
    let q = emit
        .list
        .quads
        .iter()
        .find(|q| (0..4).all(|i| (q.dst[i] - thumb_px[i]).abs() < 1e-3))
        .expect("滑块 quad 在场（发射序＝背板→拇指→inc→dec）");
    assert!(
        (q.dst[1] - 453.125).abs() < 1e-3 && (q.dst[3] - 463.125).abs() < 1e-3,
        "滑块 px dst={:?}",
        q.dst
    );

    // 钳制：越界值经 `set_scroll_position` 钳入 [下限, 上限] 后锚不变式维持。
    area.set_scroll_position(99.0, false);
    assert_eq!(area.scrollbar.pos.to_bits(), 4.0f32.to_bits());
    area.set_scroll_position(-3.0, false);
    assert_eq!(area.scrollbar.pos.to_bits(), 0.0f32.to_bits());
}

// ─────────────────────────
// T4：C-SB-4 通知面与无通知路径
// ─────────────────────────

#[test]
fn t4_c_sb_4_notify_once_and_no_notify_path() {
    // 锚（事实⑬／勘误 2）。
    assert_eq!(CTOR_FN, 0x6f0b_56e0);
    assert_eq!(SCROLLBAR_CTOR_FN, 0x6f0a_b630);
    assert_eq!(SCROLL_SET_POSITION_FN, 0x6f0a_b3b0);
    assert_eq!(SCROLL_VALUE_REGISTER_FN, 0x6f0a_b340);
    assert_eq!(SCROLL_GAMELIST_REGISTER_FN, 0x6f0b_f290);
    assert_eq!(SCROLL_VALUE_EMIT_FN, 0x6f0a_b060);
    assert_eq!(TEXTAREA_GLOBAL_EVENT_FN, 0x6f0b_6000);
    assert_eq!(SCROLL_THUMB_RELAYOUT_FN, 0x6f0a_b550);
    assert_eq!(SCROLL_THUMB_OFFSET_FN, 0x6f0a_b140);
    assert_eq!(SCROLL_CHILD_EVENT, 0x4010_0064);
    assert_eq!(SCROLL_GAMELIST_EVENT, 0x4009_006b);
    assert_eq!(THUMB_ANCHOR_BOTTOM, 7);
    assert_eq!(THUMB_ANCHOR_LEFT, 3);

    // 类别判：只有 `0x40100064` 走 `FUN_6f0b6000`；`0x4009006b`（GameListDelete）不走本槽。
    assert!(event_triggers_refill(SCROLL_CHILD_EVENT));
    assert!(!event_triggers_refill(SCROLL_GAMELIST_EVENT));

    // 通知路径：SetPosition → 发射 → `+0x220=1`（一次重填）。
    let mut area = TextAreaState::new();
    area.scrollbar.lower = 0.0;
    area.scrollbar.upper = 2.0;
    assert!(!area.dirty(), "ctor 未置脏");
    area.set_scroll_position(2.0, true);
    assert_eq!(area.scrollbar.pos.to_bits(), 2.0f32.to_bits());
    assert!(area.dirty(), "通知置 `+0x220=1`");
    let refills = |a: &TextAreaState| {
        a.log
            .iter()
            .filter(|l| l.contains("+0x220=1 refill"))
            .count()
    };
    assert_eq!(refills(&area), 1, "单次通知＝一次重填");
    assert!(area
        .log
        .iter()
        .any(|l| l == "SB-SETPOSITION pos=2 notify=1"));
    assert!(area
        .log
        .iter()
        .any(|l| l == "CTEXTAREA-GLOBAL-EVENT id=0x40100064 +0x220=1 refill"));

    // 一次重填由下一次帧更新消耗（`scroll_fill` 入口清标）。
    area.scroll_fill();
    assert!(!area.dirty(), "帧更新消费 `+0x220`");

    // 再通知一次＝再置一次（非零通知恒发；每次一发）。
    area.set_scroll_position(1.0, true);
    assert_eq!(refills(&area), 2);

    // 无通知路径：`notify=false` 不发射、不置标、不落审计。
    let mut quiet = TextAreaState::new();
    quiet.scrollbar.upper = 2.0;
    quiet.set_scroll_position(0.5, false);
    assert_eq!(quiet.scrollbar.pos.to_bits(), 0.5f32.to_bits());
    assert!(!quiet.dirty(), "无通知不置 `+0x220`");
    assert!(quiet.log.is_empty(), "无通知路径零审计：{:?}", quiet.log);

    // 另一事件 id 走本槽返回假（`0x4009006b` 另语义）。
    let hit = quiet.on_global_event(SCROLL_GAMELIST_EVENT);
    assert!(!hit, "GameListDelete 非本槽事件");
    assert!(!quiet.dirty());
    assert!(quiet.log.is_empty(), "未识别事件不落审计");

    // 钳制仍生效（通知与位置两轴独立）。
    let mut clamp = TextAreaState::new();
    clamp.scrollbar.upper = 2.0;
    clamp.set_scroll_position(-5.0, true);
    assert_eq!(clamp.scrollbar.pos.to_bits(), 0.0f32.to_bits());
    assert_eq!(refills(&clamp), 1, "钳制后仍按通知发一次");
}

// ─────────────────────────
// T5：C-SB-5 最终绘制面无重复子件
// ─────────────────────────

#[test]
fn t5_c_sb_5_no_duplicate_subframes_in_final_list() {
    let Some(c) = load_corpus() else {
        eprintln!("SKIP t5: 语料根缺席 ({CORPUS_REL})");
        return;
    };
    let (arena, tree, root) = build_screen(&c, "GameChatroom");
    let rects = layout_px_rects_with_widgets(
        &arena,
        &tree,
        root,
        HOST,
        UI_SCALE,
        &WidgetRenderOverlay::default(),
    );
    // 四件（含滚动条自身）在真档布局趟全部不可求值 ⇒ 通用走查不发它们
    // （背景/按钮无 Height/SetPoint、滑块锚随父矩形缺席）——重复子件由此被结构性排除。
    for name in [
        "ChatScrollBar",
        "StandardScrollBarBackdrop",
        "StandardScrollBarIncButton",
        "StandardScrollBarDecButton",
        "StandardThumbButton",
    ] {
        let hit = rects
            .iter()
            .find(|&&(fid, _)| arena.body(fid).fdf_name.as_deref() == Some(name));
        assert!(
            hit.is_none(),
            "{name} 不应有布局矩形（否则通用走查与滚动条发射重复）：{:?}",
            hit.map(|&(_, r)| r)
        );
    }
    // 文本区矩形在位（滚动条发射的宿主）。
    assert!(rects
        .iter()
        .any(|&(fid, _)| arena.body(fid).fdf_name.as_deref() == Some("ChatTextArea")));

    // 发射面逐件唯一：四件各发一次、纹理表去重、纹理下标全在表内。
    let mut area = TextAreaState::new();
    area.apply_def(&TextAreaDef {
        scrollbar_name: Some("ChatScrollBar".to_owned()),
        scrollbar_subframe: Some(ScrollBarSubDef {
            width: Some(0.0165),
        }),
        line_height: Some(0.01),
        line_gap: Some(0.0015),
        inset: Some(0.0),
        max_lines: Some(128),
    });
    area.scrollbar.visible = true;
    area.scrollbar.upper = 4.0;
    area.scrollbar.pos = 2.0;
    let emit = emit_chat_scrollbar_parts(&area, &tree, TA_PX, UiScale::uniform(UI_SCALE));
    // 增补六布点后：背景 9＋两钮 2＋滑块 1＝12。
    assert_eq!(emit.list.quads.len(), 12);
    assert_eq!(emit.buttons.len(), 2, "布点两钮在场");
    // 纹理表无重名（`push_texture` 去重单源）。
    let mut names = emit.list.textures.clone();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), emit.list.textures.len(), "纹理表去重");
    // 所有 quad 的纹理下标有效。
    for q in &emit.list.quads {
        assert!((q.texture as usize) < emit.list.textures.len());
    }
    // 滑块矩形只出现一次（唯一 quad 的 dst 与之相等）。
    let want = emit.thumb_rect_ui.unwrap();
    let thumb_px = [
        want[1] * UI_SCALE,
        -want[2] * UI_SCALE,
        want[3] * UI_SCALE,
        -want[0] * UI_SCALE,
    ];
    let same = emit
        .list
        .quads
        .iter()
        .filter(|q| (0..4).all(|i| (q.dst[i] - thumb_px[i]).abs() < 1e-3))
        .count();
    assert_eq!(same, 1, "滑块 quad 唯一");
    // 背景片唯一（首件＝背景平铺片，其后八片为边框）。
    assert_eq!(emit.list.quads[0].texture, 0, "首件＝背景片");
    assert_eq!(emit.list.quads.iter().filter(|q| q.texture == 0).count(), 1);
}
