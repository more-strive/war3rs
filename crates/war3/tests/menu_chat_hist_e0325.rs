//! 屏 11 `GameChatroom` `ChatTextArea` 聊天历史 `CTextArea` 契约验收套件
//! （E-0325 增补三 CHATROOM-TEXTAREA-EV 契约 C1–C5 消费〔MENU-CHAT-HIST-W，2026-12-09〕
//! ＋增补四 CHAT-LAYOUT-EV2 契约 C-HIST2-1..7 消费〔CHAT-HIST2-W，2026-12-09〕
//! ＋增补五 CHATWRAP-EV 事实⑫⑭ 行串成串体消费〔MENU-CHATWRAP-W，2026-12-10，
//! 契约 C-HIST3-1..3〕）。
//!
//! - 权威面：`docs/evidence/e0325.md` 增补三（事实①–⑧＋契约 C1–C5＋V1–V4）、
//!   增补四（事实①–⑦＋勘误行＋契约 C-HIST2-1..7＋验收对表 V-H2-1..8）与
//!   增补五（事实⑫ 行环成串体／事实⑭ resize 复核维持）。
//! - 验收向量：`evidence/summaries/e0325e-chatroom-textarea.txt`（98/98 PASS，sha256
//!   `8e597359…46a1`）、`evidence/summaries/e0325f-chat-layout-ev2.txt`（259/259 PASS，
//!   sha256 `85e3936a…c985`）与 `evidence/summaries/e0325g-chatwrap-ev.txt`（97/97 PASS，
//!   sha256 `bd94f5b6…0d783`）LF 归一身份钉＋真 MPQ 语料（`GameChatroom.fdf`／
//!   `UI\MiscUI.txt`）。
//! - 探针源：`evidence/parsers/probe_e0325e_chatroom_textarea.py`／
//!   `probe_e0325f_chat_layout_ev2.py`／`probe_e0325g_chatwrap_ev.py`。
//! - 声明：钉值机械引用／模型逐句转录；消费窗零 REA job。
//!
//! 测试结构：
//! - T0：两摘要 LF 归一 sha256 身份钉＋自检计数；
//! - T1：C-HIST-3／V1 初次创建（真语料 FDF apply＋ctor 缺省＋行几何〔增补四定谳 8 行〕
//!   ＋滚动条施加宽 0.0165＋字号键＋同源 face）；
//! - T2：C-HIST-1·2／V2 字体口径与字型落地（同源 face、分键字号、释旧建新、`+0x34` 不写、
//!   缺键未解、建柄失败上行父链）；
//! - T3：C-HIST-5／V3 追加（单一缓存串 `旧 + "\n" + 新`）；
//! - T4：C-HIST-5／V4 行解析 ring（MaxLines 回绕）与断行（色码不计宽、硬换行、词首站回退、
//!   续行携色）；0x200 暂存帽截断（事实⑫ 翻面）；
//! - T5：C-HIST2-1 静态锚＋常量＋行预算内高一向量（增补四勘误行）＋增补五行环锚；
//! - T6：行框发射（行构建预算＋填行映射、行距、影先主后、金色回显〔原始字节行串〕）；
//! - T7：真语料端到端（屏 11 树矩形＋发射）；
//! - T8（`fontraster` 门）：真字体度量断行；
//! - T9：C-HIST2-5 帧更新序＋V-H2-5 惰性重算；
//! - T10：C-HIST2-6 接收行格式与规整／V-H2-6；
//! - T11：C-HIST2-7 滚到底/视区保持/环映射/SetPosition 钳制／V-H2-7·V-H2-8；
//! - T12：C-HIST3 行串成串体（V-H3-1 首行原始字节／V-H3-2..4 续行 `|C` 携色／
//!   V-H3-5..7 0x200 帽与 CJK 字符边界／V-H3-6 CJK 无空格硬切／V-H3-8 resize 不重断行）。

mod common;

use std::path::{Path, PathBuf};

use common::sha256;
use war3::fdf::cframe::{def_node_from_tree, FrameArena, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::{LayoutRect, UiScale};
use war3::fdf::tree::{Definitions, FrameTree, TreeCompiler};
use war3::fdf::value::ValueFaces;
use war3::font::chain::{FontHandle, FontHeightSelection, SetFontStep};
use war3::font::markup_row_sources;
use war3::font::misc_ui::{
    MiscUiConfig, MISCUI_PATH, SCREEN11_TEXTAREA_HEIGHT_KEY, SCREEN11_TEXTAREA_HEIGHT_UI,
};
use war3::font::WAR3SKINS_DFST_PATH;
use war3::glue::lansession::{
    format_chat_line, sanitize_chat_message, CHAT_LINE_BUFFER_BYTES, CHAT_MSG_SANITIZED_CAP_BYTES,
};
use war3::glue::textarea::{
    row_anchor_offset, row_budget, row_flags_c, row_layout, row_rect, scroll_rect, AppendMode,
    Apply24Step, LazyRect, ParseOutcome, RowSegment, ScrollBarSubDef, TextAreaDef, TextAreaFont,
    TextAreaState, FONT_SIZE_34_UNWRITTEN, SCROLLBAR_WIDTH_CTOR,
};
use war3::loader::installroot::open_install_root_default;
use war3::menuflow::lan::chat_area::{
    emit_chat_area_rows, shadow_pixel_displacement_screen, ChatAreaEmitRefusal, ROW_BASE_COLOR,
};
use war3::menuflow::lan::{ChatKeyOutcome, LanChatroomState};
use war3::mpq::chain::{ArchiveChain, OpenedFile};
use war3::pe::PeImage;
use war3::render::frameui::{
    layout_px_rects_with_widgets, node_frame_type, DrawQuad, GlyphProvider, WidgetRenderOverlay,
};

const SUMMARY_REL: &str = "evidence/summaries/e0325e-chatroom-textarea.txt";
const SUMMARY_SHA256_LF: &str = "8e597359465eecf904e981bf293f4d055f37fcf97abe143c980bc6cdcaad46a1";
const SUMMARY_LEN: usize = 10_231;
const SUMMARY2_REL: &str = "evidence/summaries/e0325f-chat-layout-ev2.txt";
const SUMMARY2_SHA256_LF: &str = "85e3936a7c7ada731975f2da783d8ac26996d1610f2bc0e62c8dd9ed6915c985";
const SUMMARY2_LEN: usize = 42_863;
const CORPUS_REL: &str = "testdata/WarcraftIIIFrozenThrone";
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const FDF_CHATROOM_SHA256: &str =
    "7e804da84514766625f0f36898dedf21e30ed899a793907a208d3e465521a3fd";
const MISCUI_PATCH_SHA256: &str =
    "d9ed958d99793d9cf54b85bc234dff6bbde7ed2bc4686e2d61642ebc24696f3b";
const HOST: LayoutRect = LayoutRect {
    c: [0.0, 0.0, 600.0, 800.0],
};
const UI_SCALE: f32 = 1000.0;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// 真语料：安装根＋FDF 编译器＋生效 `UI\MiscUI.txt`（缺席→`None`，调用方 skip-with-reason）。
struct Corpus {
    gamedir: PathBuf,
    dfa: Dfa,
    faces: ValueFaces,
    compiler: TreeCompiler,
    misc_ui: MiscUiConfig,
    miscui_sha: String,
    fdf_sha: String,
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
    let compiler = defs.compiler().expect("Definitions::compiler");
    let miscui = read_mpq(MISCUI_PATH);
    let miscui_sha = hex(&sha256(&miscui));
    let misc_ui = MiscUiConfig::from_miscdata(&miscui);
    let fdf_sha = hex(&sha256(&read_mpq("UI\\FrameDef\\Glue\\GameChatroom.fdf")));
    Some(Corpus {
        gamedir,
        dfa,
        faces,
        compiler,
        misc_ui,
        miscui_sha,
        fdf_sha,
    })
}

fn build_screen(c: &Corpus, root_name: &str) -> (FrameArena, FrameTree, FrameId) {
    let tree = c
        .compiler
        .build(root_name, &c.dfa, &c.faces)
        .unwrap_or_else(|e| panic!("build {root_name}: {e:?}"));
    let dnode = def_node_from_tree(&tree, tree.root());
    let mut arena = FrameArena::new();
    let root = arena.build_from_defs(&dnode);
    (arena, tree, root)
}

/// 定宽度量源（每字 `advance` px；`glyph_quad` 产出 1×1 标记 quad 以回读行位）。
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

/// `\n` 硬换行拆行（无度量环境的最小断行源；断行宽入参忽略——硬换行不看宽）。
fn split_nl(s: &str, _wrap: f32) -> Vec<RowSegment> {
    s.split('\n')
        .map(|l| RowSegment {
            bytes: l.to_owned(),
            lead: None,
        })
        .collect()
}

/// 屏 11 `GameChatroom.fdf` `ChatTextArea` 块（H 节原文值＋增补四事实⑥ 绑定子帧
/// 施加宽 0.0165）。
fn chatroom_def() -> TextAreaDef {
    TextAreaDef {
        scrollbar_name: Some("ChatScrollBar".to_owned()),
        scrollbar_subframe: Some(ScrollBarSubDef {
            width: Some(0.0165),
        }),
        line_height: Some(0.01),
        line_gap: Some(0.0015),
        inset: Some(0.0),
        max_lines: Some(128),
    }
}

// ─────────────────────────
// T0：两摘要身份钉
// ─────────────────────────

#[test]
fn t0_summary_sha256_pin() {
    let raw = std::fs::read(repo_root().join(SUMMARY_REL)).expect("e0325e 摘要应存在");
    assert_eq!(raw.len(), SUMMARY_LEN, "摘要 10,231 B");
    let lf: Vec<u8> = raw.into_iter().filter(|&b| b != b'\r').collect();
    assert_eq!(
        hex(&sha256(&lf)),
        SUMMARY_SHA256_LF,
        "E-0325 增补三摘要 LF 归一 sha256"
    );
    let text = String::from_utf8(lf).unwrap();
    assert!(text.ends_with("-- SUMMARY PASS=98 FAIL=0 SKIP=0\n"));
    // 增补四（CHAT-LAYOUT-EV2）摘要身份钉。
    let raw = std::fs::read(repo_root().join(SUMMARY2_REL)).expect("e0325f 摘要应存在");
    assert_eq!(raw.len(), SUMMARY2_LEN, "增补四摘要 42,863 B");
    let lf: Vec<u8> = raw.into_iter().filter(|&b| b != b'\r').collect();
    assert_eq!(
        hex(&sha256(&lf)),
        SUMMARY2_SHA256_LF,
        "E-0325 增补四摘要 LF 归一 sha256"
    );
    let text = String::from_utf8(lf).unwrap();
    assert!(text.ends_with("-- SUMMARY PASS=259 FAIL=0 SKIP=0\n"));
}

// ─────────────────────────
// T1：C-HIST-3／V1 初次创建
// ─────────────────────────

#[test]
fn t1_c_hist_3_v1_first_creation_fdf_apply_geometry_and_font() {
    let Some(c) = load_corpus() else {
        eprintln!("SKIP t1: 语料根缺席 ({CORPUS_REL})");
        return;
    };
    // 目标身份与语料哈希（H 节）。
    assert_eq!(
        hex(&sha256(&std::fs::read(c.gamedir.join("Game.dll")).unwrap())),
        GAME_DLL_SHA256
    );
    assert_eq!(
        c.fdf_sha, FDF_CHATROOM_SHA256,
        "GameChatroom.fdf（War3xLocal，3520 B）"
    );
    assert_eq!(
        c.miscui_sha, MISCUI_PATCH_SHA256,
        "UI\\MiscUI.txt（War3Patch 生效）"
    );
    assert_eq!(c.misc_ui.font_height("ChatroomTextArea"), Some(0.011));
    assert_eq!(c.misc_ui.font_height("ChatroomChatEditBox"), Some(0.015));
    assert_eq!(
        c.misc_ui.chatroom_textarea_height(),
        Some(SCREEN11_TEXTAREA_HEIGHT_UI)
    );
    assert_eq!(SCREEN11_TEXTAREA_HEIGHT_KEY, "ChatroomTextArea");

    let (arena, tree, root) = build_screen(&c, "GameChatroom");
    let mut chat = LanChatroomState::default();
    // E 节：ctor 终态（apply 前）。
    assert_eq!(
        chat.chat_area.line_height.to_bits(),
        0x3c75_c28f,
        "ctor 行高 0.015f"
    );
    assert_eq!(
        chat.chat_area.line_gap.to_bits(),
        0.0f32.to_bits(),
        "ctor 行距 0"
    );
    assert_eq!(
        chat.chat_area.inset.to_bits(),
        0x3c23_d70a,
        "ctor 内缩 0.01f"
    );
    assert_eq!(chat.chat_area.max_lines, 0, "ctor MaxLines 槽清零");
    assert_eq!(chat.chat_area.scroll_tail_gate, 1, "+0x21c ctor 置 1");
    assert!(
        chat.apply_fdf_text_area(&arena, &tree, root),
        "真档应含 ChatTextArea 节点"
    );

    // F 节 H 节：FDF 原文值复读。
    let node = tree
        .nodes()
        .iter()
        .find(|n| n.name.as_deref() == Some("ChatTextArea"))
        .expect("ChatTextArea 节点");
    assert_eq!(node_frame_type(node), Some("TEXTAREA"));
    assert!((node.layout.width.unwrap() - 0.461875).abs() < 1e-12);
    assert!((node.layout.height.unwrap() - 0.094375).abs() < 1e-12);

    // V1：`+0x210=0.01`、`+0x214=0.0015`、`+0x218=0.0`、`+0x1f8=128`。
    assert_eq!(
        chat.chat_area.line_height.to_bits(),
        0x3c23_d70a,
        "+0x210 行高 0.01"
    );
    assert_eq!(
        chat.chat_area.line_gap.to_bits(),
        0x3ac49ba6,
        "+0x214 行距 0.0015"
    );
    assert_eq!(
        chat.chat_area.inset.to_bits(),
        0.0f32.to_bits(),
        "+0x218 内缩 0.0"
    );
    assert_eq!(chat.chat_area.max_lines, 128, "+0x1f8 MaxLines 128");
    assert!(chat.chat_area.dirty(), "位门置 `+0x220=1`");
    assert!(chat.chat_area.dirty_2(), "位门置 `+0x224=1`");
    assert_eq!(
        chat.chat_area.scroll_child_name.as_deref(),
        Some("ChatScrollBar"),
        "TextAreaScrollBar 绑定"
    );
    // C-HIST2-2：绑定子帧施加宽因子＝模板 Width 0.0165（ctor 0.03 被覆写）。
    assert_eq!(
        chat.chat_area.scrollbar.width_factor.to_bits(),
        0x3c87_2b02,
        "滚动条施加宽 0.0165"
    );
    // 行距步长 0.0115（I 节向量 0；f32 同序位型 0x3c3c6a7f）。
    assert_eq!(chat.chat_area.row_step().to_bits(), 0x3c3c6a7f);

    // apply[24] 体序与终态＝定义态直施（同一模型两入口等价）。
    let mut direct = TextAreaState::new();
    let steps = direct.apply_def(&chatroom_def());
    assert_eq!(
        steps,
        vec![
            Apply24Step::BindScrollBar,
            Apply24Step::SetLineHeight(0.01),
            Apply24Step::SetLineGap(0.0015),
            Apply24Step::SetInset(0.0),
            Apply24Step::SetMaxLines(128),
        ]
    );
    assert_eq!(direct, chat.chat_area, "FDF 读入＝H 节原文值直施");

    // V-H2-1 行几何（增补四定谳）：8 行／行框宽 0.428875／滚动条宽 0.0165。
    let node = tree
        .nodes()
        .iter()
        .find(|n| n.name.as_deref() == Some("ChatScrollBar"))
        .expect("ChatScrollBar 节点（INHERITS StandardScrollBarTemplate 展开）");
    assert!(
        (node.layout.width.unwrap() as f32 - 0.0165).abs() < 1e-9,
        "模板 Width 0.0165 施加到绑定子帧定义"
    );
    let c1 = 0.014_375_f32;
    let c2 = -0.453_125_f32;
    let rect_ui = [c2 - 0.094_375, c1, c2, c1 + 0.461_875];
    let g = row_layout(
        rect_ui,
        chat.chat_area.scrollbar.width_factor,
        0.01,
        0.0015,
        0.0,
    );
    assert_eq!(
        g.rows, 8,
        "V-H2-1：行数 floor(0.094375/0.0115)=8（增补四定谳）"
    );
    assert_eq!(g.row_step.to_bits(), 0x3c3c_6a7f);
    assert_eq!(g.row_width.to_bits(), 0x3edb_9581, "行框宽 0.428875");
    assert!(
        (g.inner_height - 0.094_375).abs() < 1e-6,
        "内高＝框高（内缩 0）"
    );
    // 行框矩形行 i 与滚动条矩形（摘要 I 节读数）。
    let r3 = row_rect(rect_ui, 0.0, g.row_step, 0.01, g.row_width, 3);
    assert!(
        (r3[0] - (-0.497_625)).abs() < 1e-6
            && (r3[2] - (-0.487_625)).abs() < 1e-6
            && (r3[1] - 0.014_375).abs() < 1e-9
            && (r3[3] - 0.443_25).abs() < 1e-6,
        "行框矩形行 3 = {r3:?}"
    );
    let s = scroll_rect(rect_ui, 0.0, g.inner_height, 0.0165_f32);
    assert!(
        (s[0] - (-0.547_5)).abs() < 1e-6
            && (s[1] - 0.459_75).abs() < 1e-6
            && (s[2] - (-0.453_125)).abs() < 1e-9
            && (s[3] - 0.476_25).abs() < 1e-9,
        "滚动条矩形 = {s:?}"
    );

    // 真档布局矩形：宽 0.461875×1000、高 0.094375×1000（px）。
    let rects = layout_px_rects_with_widgets(
        &arena,
        &tree,
        root,
        HOST,
        UI_SCALE,
        &WidgetRenderOverlay::default(),
    );
    let ta = rects
        .iter()
        .find_map(|&(fid, r)| {
            (arena.body(fid).fdf_name.as_deref() == Some("ChatTextArea")).then_some(r)
        })
        .expect("ChatTextArea 布局矩形");
    assert!((ta[2] - ta[0] - 461.875).abs() < 1e-2, "ChatTextArea 宽 px");
    assert!((ta[3] - ta[1] - 94.375).abs() < 1e-2, "ChatTextArea 高 px");

    // V1 字体：face＝偏好链结果（兜底 MasterFont→dfst）、字号 0.011。
    chat.sync_chat_font(0, &c.misc_ui, WAR3SKINS_DFST_PATH);
    assert_eq!(chat.chat_font_path, "Fonts\\dfst-m3u.ttf");
    assert_eq!(
        chat.chat_area.font,
        TextAreaFont::Applied {
            handle: FontHandle::new(1),
            face: "Fonts\\dfst-m3u.ttf".to_owned(),
            request_height: 0.011,
        }
    );
    assert_eq!(chat.chat_edit_height_ui, 0.015, "编辑框分键 0.015");
    assert_eq!(
        chat.chat_area.row_font_px_height(600.0),
        Some(11),
        "0.011@Y=600 → 11px"
    );
    assert_eq!(
        chat.chat_area.row_font_selection(600.0),
        Some(FontHeightSelection::FromHandle {
            handle: FontHandle::new(1),
            height: f32::from_bits(0x3c343958),
        }),
        "父链分支 2 回算高 f32(11/600)×0.6 = 0.011f 位型"
    );
}

// ─────────────────────────
// T2：C-HIST-1·2／V2 字体口径与字型落地
// ─────────────────────────

#[test]
fn t2_c_hist_1_2_v2_face_shared_keys_split_setfont_plan() {
    // (a) C1：face 与编辑框同源（同一次 `FUN_6f2a1f40` 解析），字号分键。
    if let Some(c) = load_corpus() {
        for (pref, path) in [
            (0u32, "Fonts\\dfst-m3u.ttf"),
            (2, "Fonts\\frizqt__.ttf"),
            (9, "Fonts\\dfst-m3u.ttf"),
        ] {
            let mut chat = LanChatroomState::default();
            chat.sync_chat_font(pref, &c.misc_ui, WAR3SKINS_DFST_PATH);
            assert_eq!(chat.chat_font_path, path, "pref 0x4e={pref}");
            let TextAreaFont::Applied {
                face,
                request_height,
                ..
            } = &chat.chat_area.font
            else {
                panic!("pref {pref}: 文本区字体应已施");
            };
            assert_eq!(face, path, "文本区 face＝编辑框 face（同源）");
            assert_eq!(
                request_height.to_bits(),
                0.011f32.to_bits(),
                "文本区分键 0.011"
            );
            assert_eq!(chat.chat_edit_height_ui, 0.015, "编辑框分键 0.015");
        }
    } else {
        eprintln!("SKIP t2(a): 语料根缺席");
    }

    // (b) V2：换档重跑站——释旧柄→建新柄→写 `+0x30`→`[vt+0x7c]` 广播；`+0x34` 不写。
    let mut area = TextAreaState::new();
    let mut next = 0u32;
    let mut resolve = |_: &str, _: f32| {
        next += 1;
        FontHandle::new(next)
    };
    assert_eq!(
        area.set_font("A", 0.011, &mut resolve),
        vec![
            SetFontStep::ResolveName("A".to_owned()),
            SetFontStep::WriteHandle(FontHandle::new(1)),
            SetFontStep::NotifyFontChanged,
        ],
        "首施：旧柄 0 不释放"
    );
    assert_eq!(
        area.set_font("B", 0.013, &mut resolve),
        vec![
            SetFontStep::ReleaseOld(FontHandle::new(1)),
            SetFontStep::ResolveName("B".to_owned()),
            SetFontStep::WriteHandle(FontHandle::new(2)),
            SetFontStep::NotifyFontChanged,
        ],
        "重跑站：释旧→建新→写柄→广播"
    );
    assert_eq!(FONT_SIZE_34_UNWRITTEN, 0.0, "字号不落 +0x34（零写站）");
    assert_eq!(
        area.row_font_px_height(600.0),
        Some(13),
        "0.013@Y=600 → 13px"
    );

    // (c) 缺键：读原语落 0.0 → 显式未解（不编缺省）。
    let empty = MiscUiConfig::from_miscdata(b"");
    assert_eq!(empty.chatroom_textarea_height(), None);
    let mut chat = LanChatroomState::default();
    chat.sync_chat_font(0, &empty, WAR3SKINS_DFST_PATH);
    assert_eq!(
        chat.chat_area.font,
        TextAreaFont::RequestHeightUnresolved {
            face: "Fonts\\dfst-m3u.ttf".to_owned(),
            request_height: 0.0,
        }
    );
    assert_eq!(chat.chat_area.row_font_selection(600.0), None);
    assert_eq!(chat.chat_area.row_font_px_height(600.0), None);
    let mut area = chat.chat_area.clone();
    assert_eq!(
        emit_chat_area_rows(
            &mut area,
            [14.375, 453.125, 476.25, 547.5],
            UiScale::uniform(UI_SCALE),
            [800.0, 600.0],
            1.0,
            &FixedProvider { advance: 10.0 }
        )
        .err(),
        Some(ChatAreaEmitRefusal::FontUnresolved),
        "字体未解＝显式不出字"
    );

    // (d) 建柄失败（柄 0）→ 上行父链；屏根无 `StandardFrameTemplate` → 分支 4 缺省档。
    let mut area = TextAreaState::new();
    area.set_font("X", 0.011, &mut |_, _| FontHandle::INVALID);
    assert_eq!(
        area.row_font_selection(600.0),
        Some(FontHeightSelection::DefaultSlot { height: 0.012 })
    );
}

// ─────────────────────────
// T3：C-HIST-5／V3 追加（单一缓存串）
// ─────────────────────────

#[test]
fn t3_c_hist_5_v3_append_single_cache_string() {
    let mut area = TextAreaState::new();
    assert_eq!(area.append("").mode, AppendMode::EmptyInput, "入参空即返");
    assert!(!area.pending_parse() && !area.pending_scroll_tail());
    assert_eq!(area.cache_text(), None);
    assert_eq!(
        area.append("xxxxxxxxxx").mode,
        AppendMode::Strdup { len: 10 },
        "空缓存支 strdup"
    );
    assert_eq!(area.cache_text(), Some("xxxxxxxxxx"));
    assert!(area.pending_parse(), "+0x228=1");
    assert!(area.pending_scroll_tail(), "+0x22c=1");
    assert_eq!(
        area.append("yyyyy").mode,
        AppendMode::Realloc {
            old_len: 10,
            new_len: 5,
            buffer_len: 17,
        },
        "拼接支 realloc(len(旧)+len(新)+2)"
    );
    assert_eq!(area.cache_text(), Some("xxxxxxxxxx\nyyyyy"));
    assert_eq!(
        area.append("中").mode,
        AppendMode::Realloc {
            old_len: 16,
            new_len: 3,
            buffer_len: 21,
        },
        "strlen 按字节计（UTF-8 三字节）"
    );
    assert_eq!(area.cache_text(), Some("xxxxxxxxxx\nyyyyy\n中"));
    // SetText＝清空后追加（`FUN_6f0b5b10` → `FUN_6f0b5a40`）。
    assert_eq!(area.set_text("z").mode, AppendMode::Strdup { len: 1 });
    assert_eq!(area.cache_text(), Some("z"));

    // 屏 11 回显（case 5 规整+帽）与接收追加（case 9 pid 查名）同走追加器。
    let mut chat = LanChatroomState::default();
    chat.open_hosted("%s's Game", "Player", None, None, 0, 1, 8);
    for ch in "hello".chars() {
        assert!(chat.handle_char(ch));
    }
    assert_eq!(chat.handle_edit_key(0x201), ChatKeyOutcome::Submitted);
    assert_eq!(
        chat.chat_area.cache_text(),
        Some("|CFFFED312Player:|R hello"),
        "回显形如 `|CFFFED312Player:|R hello`"
    );
    assert!(chat.chat_input.text.is_empty());
    for ch in "hi again".chars() {
        chat.handle_char(ch);
    }
    assert_eq!(chat.handle_edit_key(0x201), ChatKeyOutcome::Submitted);
    let l2 = format_chat_line("Player", "hi again");
    let two = format!("|CFFFED312Player:|R hello\n{l2}");
    assert_eq!(chat.chat_area.cache_text(), Some(two.as_str()));
    // 接收：名按发送者 pid 查 `player_names`（case 9 `FUN_6f30e100` 形）。
    chat.player_names.insert(2, "Guest".to_owned());
    chat.append_remote_chat(2, "yo");
    let l3 = format_chat_line("Guest", "yo");
    assert_eq!(
        chat.chat_area.cache_text(),
        Some(format!("{two}\n{l3}").as_str())
    );
    // 查无＝"?"；空消息仍构行（case 9 体无空消息早退——追加器收 `|CFFFED312?:|R `）。
    chat.append_remote_chat(3, "");
    assert_eq!(
        chat.chat_area.cache_text(),
        Some(format!("{two}\n{l3}\n|CFFFED312?:|R ").as_str())
    );

    // 解析门与尾。
    let mut area = TextAreaState::new();
    let closed = area.parse_lines(None, &mut |_, _| panic!("门未过不得断行"));
    assert_eq!(
        closed.outcome,
        ParseOutcome::GateClosed {
            rect_available: false,
            cache_present: false,
        }
    );
    assert_eq!(
        area.parse_lines(Some([0.0; 4]), &mut |_, _| panic!("缓存空不得断行"))
            .outcome,
        ParseOutcome::GateClosed {
            rect_available: true,
            cache_present: false,
        }
    );
    area.append("a\nb");
    let trace = area.parse_lines(Some([0.0; 4]), &mut split_nl);
    assert_eq!(
        (
            trace.outcome,
            trace.lines,
            trace.wrapped,
            trace.over_cap_lines
        ),
        (ParseOutcome::Parsed, 2, 0, 0)
    );
    assert_eq!(area.lines_in_order(), vec!["a", "b"]);
    assert_eq!(area.cache_text(), None, "尾释放 `+0x230`");
    assert!(!area.pending_parse());
    assert!(
        area.pending_scroll_tail(),
        "待滚尾由 `FUN_6f0b6180` 消费——只置不清（fill 消费见 T11）"
    );
    assert!(area.dirty(), "尾 `+0x220=1`");
}

// ─────────────────────────
// T4：C-HIST-5／V4 行解析 ring 与断行
// ─────────────────────────

#[test]
fn t4_c_hist_5_v4_ring_wrap_and_line_break() {
    // ring 覆写支：MaxLines=3，第 4 行起覆写最旧槽。
    let mut area = TextAreaState::new();
    area.set_max_lines(3);
    for i in 1..=4 {
        area.append(&format!("L{i}"));
    }
    let t = area.parse_lines(Some([0.0; 4]), &mut split_nl);
    assert_eq!((t.lines, t.wrapped), (4, 1));
    assert_eq!(area.line_count(), 3, "+0x1e8 封顶 MaxLines");
    assert_eq!(area.ring_write_pos(), 1, "+0x1f4 写位自增");
    assert_eq!(area.lines_in_order(), vec!["L2", "L3", "L4"]);

    // ring：MaxLines=128（FDF）——130 行回绕，首＝第 3 行、末＝第 130 行。
    let mut area = TextAreaState::new();
    area.apply_def(&chatroom_def());
    for i in 1..=130 {
        area.append(&i.to_string());
    }
    area.parse_lines(Some([0.0; 4]), &mut split_nl);
    assert_eq!(area.line_count(), 128);
    assert_eq!(area.ring_write_pos(), 2);
    let lines = area.lines_in_order();
    assert_eq!(lines.len(), 128);
    assert_eq!(lines.first(), Some(&"3"));
    assert_eq!(lines.last(), Some(&"130"));

    // MaxLines=0（ctor 态）：回绕门不成立，容器只增长。
    let mut area = TextAreaState::new();
    for _ in 0..200 {
        area.append("x");
    }
    area.parse_lines(Some([0.0; 4]), &mut split_nl);
    assert_eq!(area.line_count(), 200);
    assert_eq!(area.ring_write_pos(), 200);

    // `FUN_6f0b64d0`：写 `+0x1f8` → 重建行 → `+0x220=1`。
    area.set_max_lines(5);
    assert_eq!(area.max_lines, 5);
    assert_eq!(area.line_count(), 0, "重建行清 ring");
    assert_eq!(area.ring_write_pos(), 0);
    assert!(area.dirty());

    // 单行暂存上限 0x200：截断语义落码（事实⑫ SStrCopy/Concat cap−1 双通道钳——
    // 增补三「只标记不截断」沿留面翻面；环落槽 strdup 全量＝落槽串即暂存串）。
    let mut area = TextAreaState::new();
    let long = "a".repeat(513);
    area.append(&long);
    let t = area.parse_lines(Some([0.0; 4]), &mut split_nl);
    assert_eq!(t.over_cap_lines, 1, "513 B 段超 0x200 帽");
    assert_eq!(
        area.lines_in_order(),
        vec!["a".repeat(511)],
        "截断到 cap−1＝511 B（事实⑫）"
    );

    // V4 断行（断行单源 `markup_row_sources`；度量源＝每字 1px）。
    let rows = |text: &str, max_w: f32| -> Vec<String> {
        let mut adv = |_| 1.0f32;
        markup_row_sources(text, 0, [1.0; 4], max_w, &mut adv)
    };
    const W: f32 = 461.875; // 文本宽 px（0.461875×1000）
                            // 不超宽：0.05（50 字）。
    assert_eq!(rows(&"a".repeat(50), W).len(), 1);
    // 超宽在最后可断点收行：`a×300 空格 b×300`（0.601）。
    let (a300, b300) = ("a".repeat(300), "b".repeat(300));
    assert_eq!(
        rows(&format!("{a300} {b300}"), W),
        vec![a300.clone(), b300.clone()]
    );
    // 色码不计宽＋续行携色（行首色码在源切片外，由首字符色补前缀——前缀形与原码同值）。
    assert_eq!(
        rows(&format!("|cff0000ff{a300} {b300}"), W),
        vec![format!("|cff0000ff{a300}"), format!("|cff0000ff{b300}")]
    );
    // `|r` 复位后回基色：续行无前缀。
    assert_eq!(
        rows(&format!("|cff0000ff{a300} |r{b300}"), W),
        vec![format!("|cff0000ff{a300}"), b300.clone()]
    );
    // `\n` 硬换行（行首换行吞除）；显式断行后回基色。
    assert_eq!(rows("a\nb", W), vec!["a", "b"]);
    // 连续行断不产空行（行首换行吞除，E-0111②）；显式断行后回基色。
    assert_eq!(rows("a\n\nb", W), vec!["a", "b"]);
    assert_eq!(rows("\na", W), vec!["a"]);
    assert_eq!(rows("a\n", W), vec!["a"]);
    assert_eq!(
        rows(&format!("|cff0000ff{a300}\n{b300}"), W),
        vec![format!("|cff0000ff{a300}"), b300.clone()]
    );
    // 窄宽：词首站回退（末站胜）＋站后空白吞除＋续行携色（前缀 `|cff0000ff` 与原码同值）。
    let blue = "|cff0000ff";
    assert_eq!(rows("aaaa bbbb cccc", 10.0), vec!["aaaa bbbb", "cccc"]);
    assert_eq!(
        rows("|cff0000ffaaaa bbbb cccc", 10.0),
        vec![format!("{blue}aaaa bbbb"), format!("{blue}cccc")]
    );
    assert_eq!(
        rows("|cff0000ffaaaa |rbbbb cccc", 10.0),
        vec![format!("{blue}aaaa |rbbbb"), "cccc".to_owned()],
        "断点前已复位：续行无前缀"
    );
    // 窄宽：无断点硬切——预算含首超字符并入行（E-0224 事实④ 溢出分支零回退）。
    assert_eq!(rows("aaaaaaaaaaa", 10.0), vec!["aaaaaaaaaaa"]);
    // 行串重走查还原：词首站回退行恒单行。
    for text in [
        format!("{a300} {b300}"),
        format!("|cff0000ff{a300} |r{b300}"),
        "aaaa bbbb cccc".to_owned(),
    ] {
        let max_w = if text.len() < 64 { 10.0 } else { W };
        for row in rows(&text, max_w) {
            assert_eq!(
                rows(&row, max_w),
                vec![row.clone()],
                "行串 {row:?} 重走查应单行"
            );
        }
    }
}

// ─────────────────────────
// T5：C-HIST-4 几何纯核
// ─────────────────────────

#[test]
fn t5_c_hist_4_geometry_anchors_budget_two_readings_and_row_consts() {
    use war3::glue::textarea as ta;
    // VA 锚（摘要 A／F／G 节）。
    assert_eq!(ta::VT_MAIN, 0x6f95_c610);
    assert_eq!(ta::VT_SUB, 0x6f95_c724);
    assert_eq!(ta::CTOR_FN, 0x6f0b_56e0);
    assert_eq!(ta::APPEND_FN, 0x6f0b_5a40);
    assert_eq!(ta::SET_TEXT_FN, 0x6f0b_6500);
    assert_eq!(ta::RESET_ROWS_FN, 0x6f0b_5b10);
    assert_eq!(ta::LAYOUT_ROWS_FN, 0x6f0b_5c90);
    assert_eq!(ta::PARSE_LINES_FN, 0x6f0b_6520);
    assert_eq!(ta::SET_MAX_LINES_FN, 0x6f0b_64d0);
    assert_eq!(ta::APPLY24_FN, 0x6f09_4840);
    assert_eq!(ta::DEF_WRITEBACK_FN, 0x6f08_d350);
    assert_eq!(ta::RECT_GET_FN, 0x6f0b_ce10);
    assert_eq!(ta::SUB_VT6_FN, 0x6f0a_3320);
    assert_eq!(ta::NOTIFY_FONT_CHANGED_BODY, 0x6f09_b8b0);
    assert_eq!(ta::NOTIFY_SIZE_CHANGED_BODY, 0x6f09_b8e0);
    // apply[24] 位门站（F 节）。
    let fields: Vec<(u32, u32, u32, u32)> = ta::APPLY24_FIELDS
        .iter()
        .map(|f| (f.bit as u32, f.def_off, f.rt_off, f.station))
        .collect();
    assert_eq!(
        fields,
        vec![
            (2, 0x1a0, 0x210, 0x6f09_487d),
            (4, 0x1a4, 0x214, 0x6f09_48a6),
            (1, 0x1a8, 0x218, 0x6f09_48cf),
            (8, 0x1ac, 0x1f8, 0x6f09_4901),
        ]
    );
    assert_eq!(ta::APPLY24_SCROLLBAR_STATION, 0x6f09_4878);
    assert_eq!(ta::APPLY24_MAX_LINES_CALL, 0x6f09_4909);
    // 增补四新锚（事实①③⑤：帧更新序／滚到底填行／SetPosition／惰性重算族）。
    assert_eq!(ta::FRAME_UPDATE_FN, 0x6f0b_6120);
    assert_eq!(ta::SCROLL_FILL_FN, 0x6f0b_6180);
    assert_eq!(ta::FIRST_ROW_FN, 0x6f0b_5c50);
    assert_eq!(ta::RING_INDEX_FN, 0x6f0b_5c10);
    assert_eq!(ta::ROW_SET_TEXT_FN, 0x6f0a_a130);
    assert_eq!(ta::SCROLL_SET_POSITION_FN, 0x6f0a_b3b0);
    assert_eq!(ta::LAYOUT_RING_INSERT_FN, 0x6f0b_d630);
    assert_eq!(ta::LAYOUT_RING_PUMP_FN, 0x6f0b_d6b0);
    assert_eq!(ta::SET_WIDTH_FN, 0x6f0b_d960);
    assert_eq!(ta::SET_HEIGHT_FN, 0x6f0b_d7c0);
    assert_eq!(ta::SET_SCALE_FN, 0x6f0b_d7e0);
    assert_eq!(ta::LAYOUT_ROWS_CALL_SITE, 0x6f0b_612f);
    assert_eq!(ta::ROW_SHADOW_DISPL_X_FN, 0x6f0d_0380);
    assert_eq!(ta::ROW_SHADOW_DISPL_Y_FN, 0x6f0d_0310);
    assert_eq!(ta::SB_OFF_LOWER, 0x1ec);
    assert_eq!(ta::SB_OFF_UPPER, 0x1f0);
    assert_eq!(ta::SB_OFF_POS, 0x1f4);
    assert_eq!(ta::ROW_SHOW_VT_SLOT, 0xd4);
    assert_eq!(ta::ROW_HIDE_VT_SLOT, 0xd0);
    // token 与属性名表对合（单源 join）。
    let name_of = |tok: u32| {
        war3::framedef::attr_names::ATTR_TOKEN_NAMES
            .iter()
            .find(|&&(t, _)| t == tok)
            .map(|&(_, n)| n)
    };
    assert_eq!(
        name_of(ta::TOK_TEXTAREA_LINE_HEIGHT),
        Some("TextAreaLineHeight")
    );
    assert_eq!(name_of(ta::TOK_TEXTAREA_LINE_GAP), Some("TextAreaLineGap"));
    assert_eq!(name_of(ta::TOK_TEXTAREA_INSET), Some("TextAreaInset"));
    assert_eq!(
        name_of(ta::TOK_TEXTAREA_MAX_LINES),
        Some("TextAreaMaxLines")
    );
    // 常量位型（A／E／G 节）。
    assert_eq!(ta::CTOR_LINE_HEIGHT.to_bits(), 0x3c75_c28f);
    assert_eq!(ta::CTOR_INSET.to_bits(), 0x3c23_d70a);
    assert_eq!(
        ta::SCROLLBAR_WIDTH_CTOR.to_bits(),
        0x3cf5_c28f,
        "内嵌滚动条 ctor 缺省宽 0.03（增补四勘误行正名：0.03＝宽）"
    );
    assert_eq!(SCROLLBAR_WIDTH_CTOR.to_bits(), 0x3cf5_c28f);
    assert_eq!(ta::SCROLL_CHILD_EVENT, 0x4010_0064);
    assert_eq!(ta::SCROLL_CHILD_FLAG, 0x200);
    assert_eq!(ta::CONST_TWO, 2.0);
    assert_eq!(ta::TOP_BAND.to_bits(), 0x3c872b02, "0.0165f");
    assert_eq!(ta::NEG_ALIGN.to_bits(), 0x3f7fff58, "0.99999f");
    assert_eq!(ta::ROW_SHADOW_COLOR_ARGB, 0xff00_0000);
    assert_eq!(
        ta::ROW_SHADOW_OFFSET_UI.map(f32::to_bits),
        [0x3a83_126f, 0xba83_126f],
        "影偏 (+0.001, −0.001)"
    );
    assert_eq!(ta::LINE_TEMP_CAP_BYTES, 0x200);
    // 增补五（CHATWRAP-EV）行环锚与 Storm 原语（e0325g B 节逐站）。
    assert_eq!(ta::WRAP_ENGINE_UI_FN, 0x6f17_fc20);
    assert_eq!(ta::WRAP_FORWARD_FN, 0x6f0c_f0f0);
    assert_eq!(ta::CARRY_PREFIX_FN, 0x6f0c_eea0);
    assert_eq!(ta::CARRY_PREFIX_FMT_VA, 0x6f95_d510);
    assert_eq!(ta::LAST_COLOR_PROBE_FN, 0x6f0c_ef10);
    assert_eq!(ta::STORM_STRLCPY_FN, 0x6f12_0634);
    assert_eq!(ta::STORM_STRLCAT_FN, 0x6f12_063a);
    assert_eq!(ta::STORM_STRDUP_FN, 0x6f12_0688);
    assert_eq!(ta::ROW_LOOP_WRAP_SITE, 0x6f0b_6644);
    assert_eq!(ta::ROW_LOOP_CARRY_SITE, 0x6f0b_6661);
    assert_eq!(ta::ROW_LOOP_S501_FIRST_SITE, 0x6f0b_66ad);
    assert_eq!(ta::ROW_LOOP_PROBE_SITE, 0x6f0b_66cd);
    assert_eq!(ta::ROW_LOOP_S501_RING_SITE, 0x6f0b_6726);
    assert_eq!(ta::ROW_LOOP_STRDUP_GROW_SITE, 0x6f0b_6769);
    assert_eq!(ta::ROW_LOOP_STRDUP_OVERWRITE_SITE, 0x6f0b_67f0);
    assert_eq!(ta::ROW_STAGING_MAX_BYTES, 0x1ff, "暂存有效字节＝cap−1");
    assert_eq!(row_flags_c(0, 0x10), 0x12, "旗标 |= [+0x10]|2");
    assert_eq!(row_flags_c(0x5, 0), 0x7);
    // 行锚（I 节向量 0：i=0/1/3 → −0.0000/−0.0115/−0.0345）。
    let step = f32::from_bits(0x3c3c6a7f);
    let a0 = row_anchor_offset(0.0, step, 0);
    assert_eq!(a0[0].to_bits(), 0.0f32.to_bits());
    assert_eq!(
        a0[1].to_bits(),
        (-0.0f32).to_bits(),
        "内缩 0 首行 y＝−0.0（符号翻转）"
    );
    assert_eq!(row_anchor_offset(0.0, step, 1)[1].to_bits(), 0xbc3c_6a7f);
    assert!((row_anchor_offset(0.0, step, 3)[1] + 0.0345).abs() < 1e-6);
    let ctor = row_anchor_offset(0.01, 0.015, 2);
    assert!((ctor[0] - 0.01).abs() < 1e-9 && (ctor[1] + 0.04).abs() < 1e-6);
    // 行预算＝内高÷步长（增补四定谳：除数槽 [ebp-8]＝内高——「字面 40／语义 4」两读翻面；
    // 对调读数位型复现为 V-H2-3 宽高互换向量，见 geometry 模块内测）。
    let inner = 0.094_375_f32;
    assert_eq!(row_budget(inner, step), 8, "屏 11＝8 行（增补四事实①）");
    assert_eq!(
        row_layout(
            [0.453_125 - inner, 0.0, 0.453_125, 0.461_875],
            0.0165,
            0.01,
            0.0015,
            0.0
        )
        .rows,
        8
    );
    // 负支：0.99999f − v 后取负＝向下取整对齐。
    assert_eq!(row_budget(-2.3, 1.0), -3);
    assert_eq!(row_budget(-2.0, 1.0), -2);
    assert_eq!(row_budget(40.163_044, 1.0), 40);
}

// ─────────────────────────
// T6：行框发射（定宽度量源）
// ─────────────────────────

#[test]
fn t6_row_emission_tail_rows_pitch_shadow_and_echo_color() {
    let mut area = TextAreaState::new();
    area.apply_def(&chatroom_def());
    area.set_font("Fonts\\dfst-m3u.ttf", 0.011, &mut |_, _| FontHandle::new(7));
    for i in 1..=10 {
        area.append(&format!("L{i:02}"));
    }
    let ta = [14.375, 453.125, 476.25, 547.5];
    let quads = emit_chat_area_rows(
        &mut area,
        ta,
        UiScale::uniform(UI_SCALE),
        [800.0, 600.0],
        1.0,
        &FixedProvider { advance: 10.0 },
    )
    .expect("字体已施应出字");
    assert_eq!(area.line_count(), 10);
    assert!(!area.pending_parse());
    // 帧更新序已过：行构建 8 框（行预算＝内高定谳）、滚到底/填行溢出起步
    // （+0x21c=1 → 位 0＝底＝最新 8 行 L3..L10——V-H2-7 向量 1 同式）。
    assert_eq!(area.row_frame_count, 8);
    assert!(area.scrollbar.visible, "溢出起步显示滚动条");
    assert_eq!(area.scrollbar.pos.to_bits(), 0.0f32.to_bits());
    assert_eq!(area.scrollbar.upper.to_bits(), 2.0f32.to_bits());
    assert_eq!(quads.len(), 8 * 3 * 2, "8 框×3 字×（影＋主）");
    // 影先主后；影色 `0xff000000`（alpha=min(1,1)=1）、主色 ctor 缺省白。
    assert_eq!(quads[0].color, [0.0, 0.0, 0.0, 1.0]);
    assert_eq!(quads[1].color, ROW_BASE_COLOR);
    // 首行首字：x＝区左＋内缩 0；行顶＝区顶（y-down 翻转后基线＝行顶＋行进 11）。
    let (x0, y0) = (14.375, 453.125 + 11.0);
    assert!((quads[1].dst[0] - x0).abs() < 1e-3 && (quads[1].dst[1] - y0).abs() < 1e-3);
    // 影像素位移（C-HIST2-4 视口轴算式）：800×600 → 屏面 (+1, +1) px。
    assert!(
        (quads[0].dst[0] - (x0 + 1.0)).abs() < 1e-3 && (quads[0].dst[1] - (y0 + 1.0)).abs() < 1e-3,
        "影偏换算"
    );
    // 行距步长 11.5 px（行高 10 px＋行距 1.5 px）。
    for k in 0..8 {
        let q = &quads[k * 6 + 1];
        let want = 453.125 + k as f32 * 11.5 + 11.0;
        assert!((q.dst[1] - want).abs() < 1e-3, "行 {k} 基线");
    }
    // 行内笔位 10 px 步进。
    for j in 0..3 {
        let q = &quads[1 + j * 2];
        assert!(
            (q.dst[0] - (x0 + j as f32 * 10.0)).abs() < 1e-3,
            "字 {j} 笔位"
        );
    }

    // 金色回显：`|CFFFED312` 段逐顶点色 (254,211,18)，`|R` 后回基色。
    let mut area = TextAreaState::new();
    area.apply_def(&chatroom_def());
    area.set_font("Fonts\\dfst-m3u.ttf", 0.011, &mut |_, _| FontHandle::new(7));
    area.append(&format_chat_line("Player", "hi"));
    let quads = emit_chat_area_rows(
        &mut area,
        ta,
        UiScale::uniform(UI_SCALE),
        [800.0, 600.0],
        1.0,
        &FixedProvider { advance: 10.0 },
    )
    .expect("出字");
    let gold = [254.0 / 255.0, 211.0 / 255.0, 18.0 / 255.0, 1.0];
    // 行串＝缓存原始字节（事实⑫ 首段支：consumed 自行首起算含行首色 token，
    // E-0334⑦ F9 向量——段 0 不剥不归一）。
    assert_eq!(area.lines_in_order(), vec!["|CFFFED312Player:|R hi"]);
    assert_eq!(quads.len(), 10 * 2, "Player:␠hi＝10 字×（影＋主）");
    for (j, q) in quads.iter().enumerate().filter(|(j, _)| j % 2 == 1) {
        let want = if j / 2 < 7 { gold } else { ROW_BASE_COLOR };
        let got = q.color;
        assert!(
            (got[0] - want[0]).abs() < 1e-6
                && (got[1] - want[1]).abs() < 1e-6
                && (got[2] - want[2]).abs() < 1e-6
                && got[3] == 1.0,
            "字 {} 色 {got:?}",
            j / 2
        );
    }
}

// ─────────────────────────
// T7：真语料端到端
// ─────────────────────────

#[test]
fn t7_real_corpus_screen11_rect_and_emission() {
    let Some(c) = load_corpus() else {
        eprintln!("SKIP t7: 语料根缺席 ({CORPUS_REL})");
        return;
    };
    let (arena, tree, root) = build_screen(&c, "GameChatroom");
    let mut chat = LanChatroomState::default();
    assert!(chat.apply_fdf_text_area(&arena, &tree, root));
    chat.sync_chat_font(0, &c.misc_ui, WAR3SKINS_DFST_PATH);
    chat.open_hosted("%s's Game", "Player", None, None, 0, 1, 8);
    assert_eq!(chat.chat_area.line_count(), 0, "入屏清历史（三槽保留）");
    assert_eq!(chat.chat_area.max_lines, 128);
    for i in 1..=12 {
        for ch in format!("msg {i}").chars() {
            assert!(chat.handle_char(ch));
        }
        assert_eq!(chat.handle_edit_key(0x201), ChatKeyOutcome::Submitted);
    }
    let rects = layout_px_rects_with_widgets(
        &arena,
        &tree,
        root,
        HOST,
        UI_SCALE,
        &WidgetRenderOverlay::default(),
    );
    let ta = rects
        .iter()
        .find_map(|&(fid, r)| {
            (arena.body(fid).fdf_name.as_deref() == Some("ChatTextArea")).then_some(r)
        })
        .expect("ChatTextArea 布局矩形");
    let quads = emit_chat_area_rows(
        &mut chat.chat_area,
        ta,
        UiScale::uniform(UI_SCALE),
        [800.0, 600.0],
        1.0,
        &FixedProvider { advance: 10.0 },
    )
    .expect("出字");
    assert_eq!(chat.chat_area.line_count(), 12);
    // 溢出填行：位 0＝底 ⇒ 末 8 行＝第 5..12 条；可见字数 5×13＋3×14＝107，×（影＋主）。
    assert_eq!(quads.len(), 107 * 2);
    let first = chat
        .chat_area
        .lines_in_order()
        .get(4)
        .copied()
        .expect("第 5 行");
    // 行串（续段）＝lead 金名前缀＋保留字符跨度（金名随行保留——事实⑫ lead 重建源）。
    assert_eq!(first, "|Cfffed312Player:|R msg 5");
    // 行左沿＝区左＋内缩 0；首行基线＝区顶＋11。
    assert!((quads[1].dst[0] - ta[0]).abs() < 1e-3);
    assert!((quads[1].dst[1] - (ta[1] + 11.0)).abs() < 1e-3);
    // 空输入不触发解析；再追加一行后待解析重置（接收＝case 9 pid 查名）。
    assert!(!chat.chat_area.pending_parse());
    chat.player_names.insert(2, "Guest".to_owned());
    chat.append_remote_chat(2, "yo");
    assert!(chat.chat_area.pending_parse());
    let _ = emit_chat_area_rows(
        &mut chat.chat_area,
        ta,
        UiScale::uniform(UI_SCALE),
        [800.0, 600.0],
        1.0,
        &FixedProvider { advance: 10.0 },
    )
    .expect("出字");
    assert_eq!(chat.chat_area.line_count(), 13);
    // 行串：末行＝本轮解析的段 0（前 12 行已被首轮 emit 消费——单行缓存）＝缓存
    // 原始字节（事实⑫ 首段支 consumed 自行首起算，E-0334⑦ F9）。
    assert_eq!(
        chat.chat_area.lines_in_order().last(),
        Some(&"|CFFFED312Guest:|R yo")
    );
}

// ─────────────────────────
// T9：C-HIST2-5 帧更新序＋V-H2-5 惰性重算
// ─────────────────────────

#[test]
fn t9_c_hist2_5_frame_update_order_and_lazy_rect() {
    // 帧更新序：apply 置 +0x220/+0x224 → append 置 +0x228/+0x22c → frame_update 一轮
    // 行构建→行解析→滚到底/填行三标全清（顺序驱动，产物见 T6/T11）。
    let mut area = TextAreaState::new();
    area.apply_def(&chatroom_def());
    assert!(
        area.dirty_2() && area.dirty(),
        "apply[24] 位门置 +0x224/+0x220"
    );
    area.append("hello");
    assert!(
        area.pending_parse() && area.pending_scroll_tail(),
        "+0x228/+0x22c"
    );
    area.frame_update(
        Some([0.453_125 - 0.094_375, 0.0, 0.453_125, 0.461_875]),
        &mut split_nl,
    );
    assert!(!area.dirty_2(), "行构建入口清 +0x224");
    assert!(!area.pending_parse(), "行解析过门清 +0x228");
    assert!(!area.dirty(), "滚到底/填行入口清 +0x220");
    assert_eq!(area.row_frame_count, 8);
    assert_eq!(area.row_frames[0].as_deref(), Some("hello"), "填行产物");
    assert!(area.row_frames[1..].iter().all(|f| f.is_none()), "余框隐藏");
    // 门未过（矩形缺席）时 +0x228 不清、解析保留待下轮（行框已建——+0x224 已被
    // layout_rows 消费，矩形缺席轮只轮空构建）。
    let mut area = area_with_4_frames();
    let rect4 = [0.453_125 - 0.046, 0.0, 0.453_125, 0.461_875];
    area.append("x");
    area.frame_update(None, &mut split_nl);
    assert!(area.pending_parse(), "矩形缺席＝门未过不清 +0x228");
    assert!(!area.dirty(), "无解析无填充");
    area.frame_update(Some(rect4), &mut split_nl);
    assert!(!area.pending_parse());
    assert_eq!(area.row_frames[0].as_deref(), Some("x"));
    // 清空体不动行框数组（增补四事实⑦：行框数组、MaxLines、旗位不动）。
    let frames_before = area.row_frame_count;
    area.reset_rows();
    assert_eq!(area.row_frame_count, frames_before);
    assert!(
        area.row_frames[0].is_some(),
        "行框串保留（纯清空只清环与缓存）"
    );

    // V-H2-5：行框求值后 SetWidth(0.2) 不拉取——因子即写、有效位 1、矩形留旧值；
    // 拉取一次后 c3≈0.214375、环清空（LazyRect 纯核；c3＝f32(c1+0.2)，证据为
    // 十进制读数——和的舍入可能差 1ulp，按值断言）。
    let mut r = LazyRect::new();
    r.rect = [0.0, 0.014_375, 0.0, 0.429_75];
    r.set_height(0.01);
    r.set_width(f32::from_bits(0x3ed4_ac08));
    let rect0 = [r.rect[0], r.rect[1], r.rect[2], r.rect[1] + r.width_factor];
    r.pull(|| rect0);
    r.set_width(0.2);
    assert!(r.valid, "宽 setter 不清 +0x54");
    assert_eq!(
        r.rect[3].to_bits(),
        (r.rect[1] + f32::from_bits(0x3ed4_ac08)).to_bits(),
        "矩形留旧值"
    );
    assert!(r.in_ring());
    let rect1 = [r.rect[0], r.rect[1], r.rect[2], r.rect[1] + 0.2];
    let got = r.pull(|| rect1);
    assert!((got[3] - 0.214_375).abs() < 1e-6, "拉取后 c3≈0.214375");
    assert!(!r.in_ring());
}

// ─────────────────────────
// T10：C-HIST2-6 接收行格式与规整／V-H2-6
// ─────────────────────────

#[test]
fn t10_c_hist2_6_receive_line_sanitize_format_cap() {
    // 规整体读数向量（F-static）。
    assert_eq!(sanitize_chat_message("hello"), "hello");
    assert_eq!(
        sanitize_chat_message("|cffff0000red|r plain"),
        "red plain",
        "剥 |c…/|r"
    );
    assert_eq!(sanitize_chat_message("line1|nline2"), "line1line2", "剥 |n");
    assert_eq!(
        sanitize_chat_message("|Htext|h"),
        "|Htext|h",
        "未识别转义原样"
    );
    assert_eq!(sanitize_chat_message("%s %d"), "%s %d");
    assert_eq!(
        sanitize_chat_message(&"a".repeat(300)),
        "a".repeat(254),
        "超长截 254 字节"
    );
    // `||` 转义支（旗 0x600）与剥除循环至无。
    assert_eq!(sanitize_chat_message("a||b"), "ab", "`||` 转义剥除");
    assert_eq!(
        sanitize_chat_message("|||r"),
        "",
        "剥 `||` 后余 `|r`，循环至无"
    );
    // 常量与锚。
    assert_eq!(CHAT_LINE_BUFFER_BYTES, 0x14f, "行缓冲 335 字节含 NUL");
    assert_eq!(CHAT_MSG_SANITIZED_CAP_BYTES, 0xfe);
    assert_eq!(war3::glue::lansession::SANITIZE_CHAT_MSG_FN, 0x6f2a_2300);
    assert_eq!(war3::glue::lansession::CHAT_RECEIVE_CASE_FN, 0x6f2c_92e0);
    assert_eq!(war3::glue::lansession::CHAT_STRIP_SCAN_FN, 0x6f0c_f4f0);
    // 格式串与帽：名或"?"、行截 334 字节（缓冲 335）。
    assert_eq!(
        format_chat_line("PlayerTwo", "hi there"),
        "|CFFFED312PlayerTwo:|R hi there"
    );
    assert_eq!(format_chat_line("", "x"), "|CFFFED312?:|R x", "查无＝?");
    let long = "x".repeat(400);
    let line = format_chat_line("P", &long);
    assert_eq!(line.len(), 334, "snprintf(0x14f) 行截 334 字节");
    assert!(line.starts_with("|CFFFED312P:|R "));
    // case 9 全链：pid 查名→规整→构行→追加。
    let mut chat = LanChatroomState::default();
    chat.open_hosted("%s's Game", "Player", None, None, 0, 1, 8);
    chat.player_names.insert(2, "PlayerTwo".to_owned());
    chat.append_remote_chat(2, "|cffff0000red|r plain");
    assert_eq!(
        chat.chat_area.cache_text(),
        Some("|CFFFED312PlayerTwo:|R red plain")
    );
    chat.append_remote_chat(255, "gg");
    assert!(
        chat.chat_area
            .cache_text()
            .unwrap()
            .ends_with("|CFFFED312?:|R gg"),
        "未知 pid＝?"
    );
    // case 5 同规整体。
    for ch in "|cff00ff00green|r hi".chars() {
        assert!(chat.handle_char(ch));
    }
    assert_eq!(chat.handle_edit_key(0x201), ChatKeyOutcome::Submitted);
    assert!(
        chat.chat_area
            .cache_text()
            .unwrap()
            .ends_with("|CFFFED312Player:|R green hi"),
        "发送回显同规整体（剥色码）"
    );
}

// ─────────────────────────
// T11：C-HIST2-7 滚到底/视区保持/环映射/SetPosition 钳制／V-H2-7·V-H2-8
// ─────────────────────────

/// 4 行框模型（V-H2-7 前提：行高 0.01／行距 0.0015／内缩 0，框高 0.046 → 4）。
fn area_with_4_frames() -> TextAreaState {
    let mut area = TextAreaState::new();
    area.apply_def(&TextAreaDef {
        scrollbar_name: None,
        scrollbar_subframe: None,
        line_height: Some(0.01),
        line_gap: Some(0.0015),
        inset: Some(0.0),
        max_lines: None,
    });
    area.layout_rows(Some([0.453_125 - 0.046, 0.0, 0.453_125, 0.461_875]));
    assert_eq!(area.row_frame_count, 4);
    area
}

fn append_10(area: &mut TextAreaState) {
    for i in 0..10 {
        area.append(&format!("L{i}"));
    }
    area.parse_lines(Some([0.0; 4]), &mut split_nl);
}

#[test]
fn t11_c_hist2_7_scroll_fill_viewport_keep_and_ring_map() {
    // V-H2-7 ①：溢出起步 +0x21c=1 → 位 0.0、L6..L9。
    let mut area = area_with_4_frames();
    append_10(&mut area);
    area.scroll_fill();
    assert!(area.scrollbar.visible);
    assert_eq!(area.scrollbar.upper.to_bits(), 6.0f32.to_bits());
    assert_eq!(area.scrollbar.pos.to_bits(), 0.0f32.to_bits());
    assert_eq!(
        area.row_frames,
        vec![
            Some("L6".to_owned()),
            Some("L7".to_owned()),
            Some("L8".to_owned()),
            Some("L9".to_owned())
        ]
    );
    // ②：+0x21c=0 → 位 6.0、L0..L3。
    let mut area = area_with_4_frames();
    area.scroll_tail_gate = 0;
    append_10(&mut area);
    area.scroll_fill();
    assert_eq!(area.scrollbar.pos.to_bits(), 6.0f32.to_bits());
    assert_eq!(
        area.row_frames,
        vec![
            Some("L0".to_owned()),
            Some("L1".to_owned()),
            Some("L2".to_owned()),
            Some("L3".to_owned())
        ]
    );
    // ③ 显示中位 3.0 增 1 行 +0x22c=1 → 位 4.0、L3..L6（同一批行在视；
    // pre-count=10/upper=6/first=3 → post-count=11/upper=7/pos=min(3+1,7)=4/first=3）。
    let mut area = area_with_4_frames();
    area.scroll_tail_gate = 1;
    append_10(&mut area);
    area.scrollbar.visible = true;
    area.scrollbar.upper = 6.0;
    area.scrollbar.pos = 3.0;
    area.append("L10");
    area.parse_lines(Some([0.0; 4]), &mut split_nl);
    area.scroll_fill();
    assert_eq!(area.scrollbar.pos.to_bits(), 4.0f32.to_bits());
    assert_eq!(
        area.row_frames,
        vec![
            Some("L3".to_owned()),
            Some("L4".to_owned()),
            Some("L5".to_owned()),
            Some("L6".to_owned())
        ]
    );
    // ④ 同态 +0x22c=0 → 位不动 3.0、L4..L7（首＝上限−位＝7−3＝4；向量在执行台上
    // 直写标记态构造——appender 恒置 +0x22c，故 parse 后强制清标复现 fill 入口态）。
    let mut area = area_with_4_frames();
    area.scroll_tail_gate = 1;
    append_10(&mut area);
    area.scrollbar.visible = true;
    area.scrollbar.upper = 6.0;
    area.scrollbar.pos = 3.0;
    area.append("L10");
    area.parse_lines(Some([0.0; 4]), &mut split_nl);
    area.set_pending_scroll_tail(false);
    area.scroll_fill();
    assert_eq!(area.scrollbar.pos.to_bits(), 3.0f32.to_bits());
    assert_eq!(
        area.row_frames,
        vec![
            Some("L4".to_owned()),
            Some("L5".to_owned()),
            Some("L6".to_owned()),
            Some("L7".to_owned())
        ]
    );
    // ⑤ 在底位 0 增 1 行（gate=1、+0x22c=1）→ 跟随最新：位 0.0、L7..L10。
    let mut area = area_with_4_frames();
    append_10(&mut area);
    area.scrollbar.visible = true;
    area.scrollbar.upper = 6.0;
    area.scrollbar.pos = 0.0;
    area.append("L10");
    area.parse_lines(Some([0.0; 4]), &mut split_nl);
    area.scroll_fill();
    assert_eq!(area.scrollbar.pos.to_bits(), 0.0f32.to_bits());
    assert!(!area.pending_scroll_tail(), "跟随最新支清 +0x22c");
    assert_eq!(
        area.row_frames,
        vec![
            Some("L7".to_owned()),
            Some("L8".to_owned()),
            Some("L9".to_owned()),
            Some("L10".to_owned())
        ]
    );
    // ⑥ gate=0、位 0、+0x22c=1 → 调整支照走：位 min(0+1,7)=1.0、L6..L9。
    let mut area = area_with_4_frames();
    area.scroll_tail_gate = 0;
    append_10(&mut area);
    area.scrollbar.visible = true;
    area.scrollbar.upper = 6.0;
    area.scrollbar.pos = 0.0;
    area.append("L10");
    area.parse_lines(Some([0.0; 4]), &mut split_nl);
    area.scroll_fill();
    assert_eq!(area.scrollbar.pos.to_bits(), 1.0f32.to_bits());
    assert_eq!(
        area.row_frames,
        vec![
            Some("L6".to_owned()),
            Some("L7".to_owned()),
            Some("L8".to_owned()),
            Some("L9".to_owned())
        ]
    );
    // 显示且不再溢出：位钳到上限后隐藏（溢出收尾）。
    let mut area = area_with_4_frames();
    append_10(&mut area);
    area.scroll_fill(); // 溢出起步：显示、位 0、上限 6
    area.reset_rows(); // 清空重填 4 行（≤行框数＝不再溢出）
    append_4_lines(&mut area);
    area.scroll_fill();
    assert!(!area.scrollbar.visible, "不再溢出＝隐藏");
    // SetPosition 钳 [下限, 上限]。
    let mut area = area_with_4_frames();
    append_10(&mut area);
    area.scroll_fill();
    area.set_scroll_position(100.0, true);
    assert_eq!(area.scrollbar.pos.to_bits(), 6.0f32.to_bits(), "钳到上限");
    area.set_scroll_position(-5.0, false);
    assert_eq!(area.scrollbar.pos.to_bits(), 0.0f32.to_bits(), "钳到下限");
    assert!(
        area.log.iter().any(|l| l.starts_with("SB-SETPOSITION")),
        "通知非零落审计"
    );
    // 环下标映射：MaxLines=4、写位 2 → [2,3,0,1]。
    let mut area = TextAreaState::new();
    area.set_max_lines(4);
    for i in 1..=6 {
        area.append(&format!("L{i}"));
    }
    area.parse_lines(Some([0.0; 4]), &mut split_nl);
    assert_eq!(area.ring_write_pos(), 2);
    let idx: Vec<u32> = (0..4u32)
        .map(|k| area.ring_index(area.first_logical_row() + k))
        .collect();
    assert_eq!(idx, vec![2, 3, 0, 1], "环回绕下标 [2,3,0,1]");
    // V-H2-8：清空体（环 10 行＋缓存串→reset_rows）与 MaxLines 落地。
    let mut area = area_with_4_frames();
    append_10(&mut area);
    area.parse_lines(Some([0.0; 4]), &mut split_nl);
    area.reset_rows();
    assert_eq!(area.line_count(), 0, "+0x1e8 清零");
    assert_eq!(area.ring_write_pos(), 0, "+0x1f4 清零");
    assert_eq!(area.cache_text(), None, "+0x230 清零");
    assert_eq!(area.row_frame_count, 4, "行框数组不动");
    area.set_max_lines(128);
    assert_eq!(area.max_lines, 128, "+0x1f8 落地");
    assert!(area.dirty(), "MaxLines 落地置 +0x220=1");
    assert_eq!(area.line_count(), 0, "设 MaxLines 即清历史");
}

/// 4 行追加（溢出收尾支用）。
fn append_4_lines(area: &mut TextAreaState) {
    for i in 0..4 {
        area.append(&format!("M{i}"));
    }
    area.parse_lines(Some([0.0; 4]), &mut split_nl);
}

// ─────────────────────────
// T12：C-HIST3 行串成串体（增补五事实⑫⑭；CHATWRAP-EV 消费）
// ─────────────────────────

/// 断行段源（emit 闭包同形——行界延伸带定界＋lead 载体；FixedProvider 定宽 advance px）。
fn wrap_segments(cache: &str, wrap_px: f32, advance_px: f32) -> Vec<RowSegment> {
    let mut spans: Vec<(usize, usize, Option<u32>)> = Vec::new();
    let mut adv = |_| advance_px;
    war3::font::markup_walk(cache, 0, [1.0; 4], wrap_px, &mut adv, &mut |row| {
        spans.push((row.source.start, row.source.end, row.source.lead_color));
    });
    let mut segments = Vec::with_capacity(spans.len());
    for (i, &(start, _end, lead)) in spans.iter().enumerate() {
        let begin = if i == 0 { 0 } else { start };
        let stop = if i + 1 < spans.len() {
            spans[i + 1].0
        } else {
            cache.len()
        };
        let bytes = war3::glue::textarea::trim_zone_to_row_bytes(&cache[begin..stop]);
        segments.push(RowSegment {
            bytes: bytes.to_owned(),
            lead,
        });
    }
    segments
}

/// 屏 11 语料矩形（UI 域 {c0,c1,c2,c3}；T1 同值）。
fn screen11_rect_ui() -> [f32; 4] {
    let c1 = 0.014_375_f32;
    let c2 = -0.453_125_f32;
    [c2 - 0.094_375, c1, c2, c1 + 0.461_875]
}

#[test]
fn t12_chatwrap_ev12_row_staging_carry_cap_cjk_and_resize() {
    use war3::glue::textarea::{markup_last_color, stage_row_strings};
    // 断行宽＝行框宽同式（屏 11＝0.428875 UI → 428.875 px，sx=1000）。
    let mut wrap_split = |cache: &str, wrap_ui: f32| wrap_segments(cache, wrap_ui * 1000.0, 10.0);

    // V-H3-1 首行原始字节（段 0 不剥不归一——回显行串＝缓存原文）。
    let mut area = TextAreaState::new();
    area.append("|CFFFED312Player:|R hello");
    area.parse_lines(Some([0.0; 4]), &mut split_nl);
    assert_eq!(area.lines_in_order(), vec!["|CFFFED312Player:|R hello"]);

    // V-H3-2 续行 `|C` 携色（fmt `|C%2.2x%2.2x%2.2x%2.2x`＝大写 |C＋小写 hex；alpha＝
    // 解析层恒 0xff〔E-0168②〕）。宽度断行链：A×43 硬切（无空白）→A×7 词首站收行
    // →B×43 硬切→B×7；每轮探针末色续携。
    let mut area = TextAreaState::new();
    area.apply_def(&chatroom_def());
    area.append(&format!("|cff0000ff{} {}", "A".repeat(50), "B".repeat(50)));
    area.parse_lines(Some(screen11_rect_ui()), &mut wrap_split);
    let blue_rows: Vec<String> = vec![
        format!("|cff0000ff{}", "A".repeat(43)), // 段 0＝原始字节（行首码在字节内）
        format!("|Cff0000ff{}", "A".repeat(7)),  // lead 前缀（续行支）
        format!("|Cff0000ff{}", "B".repeat(43)),
        format!("|Cff0000ff{}", "B".repeat(7)),
    ];
    assert_eq!(
        area.lines_in_order(),
        blue_rows,
        "续行前缀＝lead/探针末色 |Cff0000ff（事实⑫ 续行支）；首行＝原始字节"
    );

    // V-H3-3 闭合色不携（行尾 `|r` 随延伸带入段 0 → 探针闭合＝无携色；lead 缺席）。
    let mut area = TextAreaState::new();
    area.apply_def(&chatroom_def());
    area.append(&format!(
        "|cff0000ff{}|r {}",
        "a".repeat(20),
        "b".repeat(60)
    ));
    area.parse_lines(Some(screen11_rect_ui()), &mut wrap_split);
    assert_eq!(
        area.lines_in_order(),
        vec![
            format!("|cff0000ff{}|r", "a".repeat(20)),
            "b".repeat(43),
            "b".repeat(17),
        ],
        "断点前已复位＝续行无前缀（|r 随延伸带并入段 0，尾随空白裁）"
    );

    // V-H3-4 显式断行携色统一（事实⑫ 行环不分支别——探针作用于上一行缓冲；
    // 与 markup_row_sources 渲染面「显式断行回基色」两面并立）。
    let mut area = TextAreaState::new();
    area.append("|cff0000ffaa\nbb");
    area.parse_lines(Some([0.0; 4]), &mut split_nl);
    assert_eq!(
        area.lines_in_order(),
        vec!["|cff0000ffaa", "|Cff0000ffbb"],
        "显式断行后携色按探针链（事实⑫）"
    );

    // V-H3-5 0x200 帽截断面切色码（ASCII 面已在 T4；此处钉探针作用面＝截断后缓冲：
    // 505 B＋色码被 511 B 截断面切半 → 探针无色 → 续行无前缀）。
    let mut area = TextAreaState::new();
    area.append(&format!(
        "{}|cff0000ff{}\nzz",
        "a".repeat(505),
        "b".repeat(50)
    ));
    let t = area.parse_lines(Some([0.0; 4]), &mut split_nl);
    assert_eq!(t.over_cap_lines, 1);
    let lines = area.lines_in_order();
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0].len(), 511);
    assert!(lines[0].ends_with("|cff00"), "截断面切色码（505＋6＝511）");
    assert_eq!(lines[1], "zz", "截半色码探针失携＝续行无前缀");

    // V-H3-7 CJK 字符边界（引擎按字节可截半码点；重建侧按字符边界向下截——机械差异）。
    let mut area = TextAreaState::new();
    area.append(&"中".repeat(171)); // 513 B
    let t = area.parse_lines(Some([0.0; 4]), &mut split_nl);
    assert_eq!(t.over_cap_lines, 1);
    assert_eq!(
        area.lines_in_order(),
        vec!["中".repeat(170)],
        "510 B ≤ cap−1＝511 B（字符边界向下截）"
    );

    // V-H3-6 CJK 无空格硬切（事实⑫ CJK 无专码：词首站恒缺→现站硬切；emit 链路）。
    let mut area = TextAreaState::new();
    area.apply_def(&chatroom_def());
    area.set_font("Fonts\\dfst-m3u.ttf", 0.011, &mut |_, _| FontHandle::new(7));
    area.append(&"中".repeat(100));
    let ta = [14.375, 453.125, 476.25, 547.5];
    let quads = emit_chat_area_rows(
        &mut area,
        ta,
        UiScale::uniform(UI_SCALE),
        [800.0, 600.0],
        1.0,
        &FixedProvider { advance: 10.0 },
    )
    .expect("出字");
    assert!(!quads.is_empty());
    let lines = area.lines_in_order();
    assert_eq!(lines.len(), 3, "100 字硬切＝43/43/14");
    assert_eq!(lines[0].chars().count(), 43, "硬切含首超字符（预算含首超）");
    assert_eq!(lines[1].chars().count(), 43);
    assert_eq!(lines[2].chars().count(), 14);
    assert!(
        lines.iter().all(|l| !l.contains("|c") && !l.contains("|C")),
        "无色源不携色"
    );
    // 硬切行重走查恒单行；行宽 ≤ 预算＋首超一字符步进（430 px）。
    let mut adv = |_| 10.0f32;
    for line in &lines {
        let mut widths = Vec::new();
        war3::font::markup_walk(line, 0, [1.0; 4], 428.875, &mut adv, &mut |row| {
            widths.push(row.width)
        });
        assert_eq!(widths.len(), 1, "CJK 硬切行重走查恒单行");
        assert!(widths[0] <= 430.0, "行宽 {} ≤ 预算＋首超步进", widths[0]);
    }

    // V-H3-8 resize 不触发重断行（事实⑭）：三标全清后换矩形 emit——行串不变；
    // 再追加后解析按新矩形断行宽生效（245.375 px 宽 → 断行宽 212.375 px → 22 字硬切）。
    let before: Vec<String> = area
        .lines_in_order()
        .iter()
        .copied()
        .map(str::to_owned)
        .collect();
    let _ = emit_chat_area_rows(
        &mut area,
        [14.375, 453.125, 576.25, 647.5],
        UiScale::uniform(UI_SCALE),
        [800.0, 600.0],
        1.0,
        &FixedProvider { advance: 10.0 },
    )
    .expect("出字");
    let after: Vec<String> = area
        .lines_in_order()
        .iter()
        .copied()
        .map(str::to_owned)
        .collect();
    assert_eq!(after, before, "resize 后旧行串不变（行串不重解析，事实⑭）");
    area.append(&"中".repeat(50));
    let _ = emit_chat_area_rows(
        &mut area,
        [14.375, 453.125, 259.75, 547.5],
        UiScale::uniform(UI_SCALE),
        [800.0, 600.0],
        1.0,
        &FixedProvider { advance: 10.0 },
    )
    .expect("出字");
    let lines = area.lines_in_order();
    assert_eq!(lines.len(), 6, "旧 3 行＋新 3 行（22/22/6）");
    assert_eq!(
        lines[3].chars().count(),
        22,
        "断行宽 212.375 px÷10 px→22 字硬切（新宽生效）"
    );

    // 探针复刻直接向量（FUN_6f0cef10 复刻；解析层 alpha 恒 0xff）。
    assert_eq!(
        markup_last_color("|CFFFED312Player:|R hi"),
        None,
        "闭合色＝无"
    );
    assert_eq!(markup_last_color("|cff0000ffaaaa"), Some(0xFF0000FF));
    assert_eq!(markup_last_color("|cff00x"), None, "畸形＝字面回退不记色");
    // 成串体落槽全量（Storm!#507 strdup——e0325g 摘要「cap 0x186/0x199」＝调试分配
    // 行号非截断帽，勘误候选登记归归属窗；T4 已钉落槽串即暂存串 511 B）。
    let staged = stage_row_strings(&[RowSegment {
        bytes: "x".repeat(600),
        lead: None,
    }]);
    assert_eq!(staged[0].text.len(), 511);
    assert!(staged[0].truncated);
}

// ─────────────────────────
// T8（fontraster 门）：真字体度量断行
// ─────────────────────────

#[cfg(feature = "fontraster")]
mod gated {
    use super::*;
    use std::cell::RefCell;

    use war3::font::raster::{FreetypeLibrary, GlyphAtlas, GlyphCache};
    use war3::mpq::{crypt::CryptTable, Archive};
    use war3::render::{frameui::glyph_advance_e0224, AtlasGlyphProvider};

    /// 真字体 provider（主面 FRIZQT＋CJK 接管面 dfst；`menu_font_chain_e0334` T6 同式）。
    fn make_provider() -> Option<AtlasGlyphProvider<'static>> {
        let mpq = repo_root().join(CORPUS_REL).join("war3.mpq");
        if !mpq.exists() {
            eprintln!("SKIP t8 fontraster: {} missing", mpq.display());
            return None;
        }
        let crypt = CryptTable::new();
        let mut arch = Archive::open(&mpq).expect("open war3.mpq");
        let frizqt = arch
            .read_file(&crypt, b"Fonts\\FRIZQT__.TTF")
            .expect("FRIZQT");
        let dfst = arch
            .read_file(&crypt, b"Fonts\\dfst-m3u.ttf")
            .expect("dfst-m3u");
        let lib = Box::leak(Box::new(FreetypeLibrary::init().expect("FT init")));
        let main = Box::leak(Box::new(RefCell::new(GlyphCache::new(
            lib.new_memory_face(frizqt).expect("frizqt face"),
        ))));
        let cjk = Box::leak(Box::new(RefCell::new(GlyphCache::new(
            lib.new_memory_face(dfst).expect("dfst face"),
        ))));
        let atlas: &'static RefCell<GlyphAtlas> =
            Box::leak(Box::new(RefCell::new(GlyphAtlas::new(512))));
        let provider = AtlasGlyphProvider::new(main, atlas, 0)
            .with_cjk_cache(cjk)
            .with_font_file("Fonts\\FRIZQT__.TTF");
        Some(provider)
    }

    #[test]
    fn t8_real_dfst_metric_breaks_long_line_at_word_starts() {
        let Some(provider) = make_provider() else {
            return;
        };
        let view = provider.face_view_for_font_path("Fonts\\dfst-m3u.ttf");
        let mut area = TextAreaState::new();
        area.apply_def(&chatroom_def());
        area.set_font("Fonts\\dfst-m3u.ttf", 0.011, &mut |_, _| FontHandle::new(1));
        let text = "hello ".repeat(60).trim_end().to_owned();
        area.append(&text);
        let ta = [14.375, 453.125, 476.25, 547.5];
        let quads = emit_chat_area_rows(
            &mut area,
            ta,
            UiScale::uniform(UI_SCALE),
            [800.0, 600.0],
            1.0,
            &view,
        )
        .expect("出字");
        assert_eq!(area.row_font_px_height(600.0), Some(11));
        assert!(area.line_count() >= 2, "长行应断成多行");
        assert!(!quads.is_empty());
        // 词首站回退行：每行以同度量重走查恒单行、且行宽不超断行输入宽（＝行框宽同式
        // 428.875 px——非旧文本宽 461.875）。
        let mut adv = |ch: char| {
            glyph_advance_e0224(view.advance(11, ch).unwrap_or(0.0), 11.0, 0.0, 0, 1.0, true)
        };
        let wrap_w = 428.875f32;
        let text_w = wrap_w;
        for line in area.lines_in_order() {
            let mut widths = Vec::new();
            war3::font::markup_walk(line, 0, [1.0; 4], text_w, &mut adv, &mut |row| {
                widths.push(row.width)
            });
            assert_eq!(widths.len(), 1, "行串 {line:?} 应单行");
            assert!(widths[0] <= text_w, "行宽 {} 不超断行输入宽", widths[0]);
        }
        // 去空白后的字符流守恒（吞除/裁除只动空白）。
        let kept: String = area
            .lines_in_order()
            .concat()
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        let src: String = text.chars().filter(|c| !c.is_whitespace()).collect();
        assert_eq!(kept, src);
    }
}
