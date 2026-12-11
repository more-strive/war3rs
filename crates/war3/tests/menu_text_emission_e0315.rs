//! M-TEXT-W 菜单线文字面收尾验收套件（菜单台账第 106 轮，2026-12-05）。
//!
//! 三件同族文字面（证据：E-0315 事实①④⑤／契约 C1 C4 C5＋消费注记二、E-0275②、E-0224②、
//! E-0236②、E-0234①；**E-0339 契约 C3**〔2026-12-11：标题文字原点位移＝
//! `FontJustificationOffset 0.01 0.0`→帧左沿＋10px@800×600；E-0275 ⑥「名效倒挂」
//! 作废〕）：
//! - **①** Options 下拉框标题文字＝运行期文本覆写出字：`CPopupMenu` 选中项文本经
//!   `SetText(FUN_6f0b2470(标题按钮), 项文本)` 回写标题**文字子帧**（E-0315 事实④）；垂直对齐
//!   MIDDLE＝`CPopupMenu` ctor `0x6f0b38c0..0x6f0b38cf` 对该帧调 `FUN_6f0aa2b0(1)`（`rt+0x21c`
//!   写＋脏 `+0x224`）；字号＝外层 TEXTBUTTON `FrameFont "MasterFont",0.011`——子帧无自有字体
//!   声明 ⇒ 父链解析（`FUN_6f0999d0`：自有 `+0x34>0` 直取，否则 `+0x20` 父链，E-0275②/E-0224②）。
//!   编辑框文字帧 `CEditBox+0x254` 的构造侧赋值未取证 ⇒ 不落（任务记录未决①）。
//! - **②** 自适应文本真测回调扩到其余带自适应文本帧的屏（LAN 子屏／地图列表）——同源形：
//!   `render::text_extent_of` 无余量，余量 [`war3::render::TEXT_WRAP_SLACK_PX`] 只进折行预算。
//! - **③** 真测回调随 `resize_host` 重定标：共享句柄持当前 `ui_scale` 单元（`MenuRuntime::refresh`
//!   写入），不再持装配期定标。
//!
//! 默认档：T1／T2（覆写表内容与叠层构造形）；fontraster 门：T3–T7。

use std::path::{Path, PathBuf};

use war3::fdf::cframe::{def_node_from_tree, FrameArena, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::LayoutRect;
use war3::fdf::tree::{Definitions, FrameTree, Node, TreeCompiler};
use war3::fdf::value::ValueFaces;
use war3::glue::builders::builder;
use war3::glue::screenmgr::GlueMgr;
use war3::loader::installroot::open_install_root_default;
use war3::menuflow::options_widgets::OptionsWidgetsState;
use war3::mpq::chain::{ArchiveChain, OpenedFile};
use war3::prefs::RuntimePreferences;
use war3::render::frameui::{MarkupVAlign, WidgetRenderOverlay};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const HOST_W: f32 = 800.0;
const HOST_H: f32 = 600.0;
/// menuflow 同值（`HOST_W/0.8`）：FDF 相对高×1000=像素。
const UI_SCALE: f32 = HOST_W / 0.8;
/// `StandardPopupMenuTitleTemplate`（TEXTBUTTON）`FrameFont "MasterFont",0.011,""` 的高——
/// 标题文字子帧 `StandardPopupMenuTitleTextTemplate` 经父链取得的字号。
#[cfg(feature = "fontraster")]
const POPUP_TITLE_FONT_REL: f32 = 0.011;

fn host_rect() -> LayoutRect {
    LayoutRect {
        c: [0.0, 0.0, HOST_H, HOST_W],
    }
}

fn read_mpq(chain: &mut ArchiveChain, gamedir: &Path, name: &str) -> Vec<u8> {
    let OpenedFile::ArchiveHit {
        filerec: Some(fid), ..
    } = chain
        .open_file(name.as_bytes(), 0, gamedir)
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
}

/// sha256（`tests/common` 同形的自含实现——本文件不引 `mod common`）。
fn sha256(data: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let k = [
        0x428a2f98u32,
        0x71374491,
        0xb5c0fbcf,
        0xe9b5dba5,
        0x3956c25b,
        0x59f111f1,
        0x923f82a4,
        0xab1c5ed5,
        0xd807aa98,
        0x12835b01,
        0x243185be,
        0x550c7dc3,
        0x72be5d74,
        0x80deb1fe,
        0x9bdc06a7,
        0xc19bf174,
        0xe49b69c1,
        0xefbe4786,
        0x0fc19dc6,
        0x240ca1cc,
        0x2de92c6f,
        0x4a7484aa,
        0x5cb0a9dc,
        0x76f988da,
        0x983e5152,
        0xa831c66d,
        0xb00327c8,
        0xbf597fc7,
        0xc6e00bf3,
        0xd5a79147,
        0x06ca6351,
        0x14292967,
        0x27b70a85,
        0x2e1b2138,
        0x4d2c6dfc,
        0x53380d13,
        0x650a7354,
        0x766a0abb,
        0x81c2c92e,
        0x92722c85,
        0xa2bfe8a1,
        0xa81a664b,
        0xc24b8b70,
        0xc76c51a3,
        0xd192e819,
        0xd6990624,
        0xf40e3585,
        0x106aa070,
        0x19a4c116,
        0x1e376c08,
        0x2748774c,
        0x34b0bcb5,
        0x391c0cb3,
        0x4ed8aa4a,
        0x5b9cca4f,
        0x682e6ff3,
        0x748f82ee,
        0x78a5636f,
        0x84c87814,
        0x8cc70208,
        0x90befffa,
        0xa4506ceb,
        0xbef9a3f7,
        0xc67178f2,
    ];
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64) * 8;
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for (i, word) in chunk.chunks(4).enumerate() {
            w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(k[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    let mut out = [0u8; 32];
    for (i, v) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&v.to_be_bytes());
    }
    out
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 生效 MPQ 链（与产品 `assemble` 同一 `Definitions::load` 路）装载 FrameDef 语料＋目标二进制哈希门。
fn load_corpus() -> Option<(Dfa, ValueFaces, TreeCompiler)> {
    let root_dir = Path::new(CORPUS);
    if !root_dir.is_dir() {
        return None;
    }
    let gamedir_str = format!("{}\\", root_dir.canonicalize().ok()?.to_string_lossy());
    let mut chain = ArchiveChain::new();
    let opened = open_install_root_default(&gamedir_str, &mut chain).ok()?;
    let gamedir = PathBuf::from(opened.root.base());
    let game_dll_bytes = std::fs::read(gamedir.join("Game.dll")).ok()?;
    assert_eq!(hex(&sha256(&game_dll_bytes)), GAME_DLL_SHA256);
    let pe = war3::pe::PeImage::parse(&game_dll_bytes).ok()?;
    let dfa = Dfa::from_pe(&pe).ok()?;
    let faces = ValueFaces::from_pe(&pe).ok()?;
    let toc = String::from_utf8_lossy(&read_mpq(
        &mut chain,
        &gamedir,
        "UI\\FrameDef\\FrameDef.toc",
    ))
    .into_owned();
    let mut paths: Vec<String> = toc.split_whitespace().map(str::to_owned).collect();
    for extra in [
        "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
        "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
        "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
    ] {
        paths.push(extra.to_string());
    }
    let defs = Definitions::load(paths, |p| {
        Ok::<Vec<u8>, std::io::Error>(read_mpq(&mut chain, &gamedir, p))
    })
    .ok()?;
    let compiler = defs.compiler().ok()?;
    Some((dfa, faces, compiler))
}

/// 宿主屏树＋帧池（屏号→FDF 名走 `builders::builder`，与产品屏构建同路）。
fn build_screen(
    compiler: &TreeCompiler,
    dfa: &Dfa,
    faces: &ValueFaces,
    screen: u8,
) -> (FrameArena, FrameTree, FrameId) {
    let name = builder(screen as usize).expect("builder").frame_def;
    let tree = compiler.build(name, dfa, faces).expect("build screen tree");
    let node = def_node_from_tree(&tree, tree.root());
    let mut mgr = GlueMgr::new();
    mgr.set_ready();
    let root = mgr.build_screen(screen, Some(&node)).expect("build_screen");
    mgr.set_screen(screen, 0).expect("set_screen");
    (mgr.arena, tree, FrameId(root))
}

fn node_named<'a>(tree: &'a FrameTree, name: &str) -> &'a Node {
    tree.nodes()
        .iter()
        .find(|n| n.name.as_deref() == Some(name))
        .unwrap_or_else(|| panic!("帧节点 {name}"))
}

fn last_prop<'a>(node: &'a Node, name: &str) -> Option<&'a [war3::fdf::Value]> {
    node.properties
        .iter()
        .rev()
        .find(|p| p.name == name)
        .map(|p| p.values.as_slice())
}

#[cfg(feature = "fontraster")]
fn rect_of(arena: &FrameArena, rects: &[(FrameId, [f32; 4])], name: &str) -> [f32; 4] {
    rects
        .iter()
        .find(|(fid, _)| arena.body(*fid).fdf_name.as_deref() == Some(name))
        .map(|(_, r)| *r)
        .unwrap_or_else(|| panic!("帧 {name} 布局矩形"))
}

// ─────────────────────────
// 默认档（无字体）：覆写表内容与叠层构造形
// ─────────────────────────

/// ② 叠层构造形：`adaptive(None)`＝启用自适应文本＋内置估测；运行期文本覆写表缺省为空。
#[test]
fn t2_adaptive_overlay_constructor_and_empty_runtime_text() {
    let ov = WidgetRenderOverlay::adaptive(None);
    assert!(ov.enable_adaptive_text);
    assert!(ov.text_measurer.is_none());
    assert!(ov.runtime_text.is_empty());
    assert!(WidgetRenderOverlay::default().runtime_text.is_empty());
}

/// ① 覆写表落点＝各下拉框标题按钮的 **TEXT 子帧**（`FUN_6f0b2470` 取字帧）——不是标题按钮
/// 帧自身（按钮帧无编译期文本，本就跳过；落它会双重出字），文本＝选中项，垂直对齐＝MIDDLE；
/// 编辑框 `GamePortEditBox` 不在表内（`CEditBox+0x254` 出字规则未取证）。
#[test]
fn t1_popup_title_runtime_text_map_targets_title_text_children_only() {
    let Some((dfa, faces, compiler)) = load_corpus() else {
        println!("SKIP t1: corpus missing ({CORPUS})");
        return;
    };
    let (mut arena, tree, root) = build_screen(&compiler, &dfa, &faces, 3);
    let resolve = |k: &str| k.to_string();
    let mut prefs = RuntimePreferences::new();
    let mut ow = OptionsWidgetsState::assemble(&mut arena, &tree, &mut prefs, &resolve, None);
    let ov = ow.build_render_overlay(&arena, &tree, root, host_rect(), UI_SCALE);

    // 语料锚：标题文字子帧自身无字体声明；外层标题按钮 FrameFont MasterFont 0.011
    // （字体经父链取得——`FUN_6f0999d0` 自有 `+0x34<=0` 走 `+0x20` 父链）。
    let child = node_named(&tree, "StandardPopupMenuTitleTextTemplate");
    assert!(last_prop(child, "FrameFont").is_none());
    assert!(last_prop(child, "FontHeight").is_none());
    assert_eq!(
        last_prop(child, "FontFlags").map(|v| v.len()),
        Some(1),
        "子帧自带 FontFlags \"FIXEDSIZE\""
    );
    let button = tree.node(child.parent.expect("父")).expect("父节点");
    assert_eq!(
        war3::render::frameui::node_frame_type(button),
        Some("GLUETEXTBUTTON")
    );
    let btn_font = last_prop(button, "FrameFont").expect("标题按钮 FrameFont");
    assert_eq!(btn_font.len(), 3);
    assert_eq!(format!("{:?}", btn_font[1]), "Num(\"0.011\")");

    // E6（E-0337 增补 R141 §③ 换接）：ChatSupportMenu 缺省语料＝空表（零选中
    // 零标题＝原版死面）→ 标题覆写 10 条（旧存根形 11 条撤除）。
    assert_eq!(
        ov.runtime_text.len(),
        10,
        "10 下拉框标题文字覆写（ChatSupportMenu 空表零标题·E6）"
    );
    for (key, rt) in &ov.runtime_text {
        let body = arena.body(*key);
        assert_eq!(body.fdf_kind.as_deref(), Some("TEXT"), "覆写落标题文字子帧");
        assert_eq!(rt.valign, Some(MarkupVAlign::Middle));
        assert!(!rt.text.is_empty());
        // 父＝标题按钮，祖父＝下拉框；文本＝该下拉框选中项。
        let button = arena.parent(*key).expect("标题按钮");
        let popup = arena.parent(button).expect("下拉框帧");
        let popup_name = arena.body(popup).fdf_name.clone();
        assert_eq!(
            ow.popup_title(popup_name.as_deref().unwrap()),
            Some(rt.text.as_str())
        );
        assert!(
            !ov.runtime_text.contains_key(&button),
            "标题按钮帧自身不落覆写"
        );
    }
    assert!(
        !ov.runtime_text
            .keys()
            .any(|k| arena.body(*k).fdf_name.as_deref() == Some("GamePortEditBox")),
        "编辑框文字＝证据洞（任务记录未决①），不落"
    );
}

// ─────────────────────────
// fontraster 门：真字形出字／同源真测／随定标
// ─────────────────────────
#[cfg(feature = "fontraster")]
mod gated {
    use super::*;
    use std::cell::RefCell;

    use war3::render::frameui::layout_px_rects_with_widgets;

    use war3::font::raster::{FreetypeLibrary, GlyphAtlas, GlyphCache};
    use war3::menuflow::lan::subscreen::{LanSubScreens, SubScreenInstance, MAP_INFO_PANE};
    use war3::menuflow::lan::LanJoinState;
    use war3::menuflow::maplist::SkirmishMapListState;
    use war3::menuflow::options_widgets::TextMeasurerHandle;
    use war3::menuflow::text_measurer::SharedTextMeasurer;
    use war3::mpq::{crypt::CryptTable, Archive};
    use war3::render::frameui::{
        default_text_extent_ui, text_markup_quads_e0224_anchored, RuntimeText, RuntimeTextMap,
    };
    use war3::render::{
        emit_screen_text_quads, emit_screen_text_quads_with_state, owned_text_extent_measurer,
        text_extent_of, AtlasGlyphProvider, TEXT_WRAP_SLACK_PX,
    };

    /// (MPQ 内路径, 字节数, sha256)——`font_cellplace_e0150` 同锚。
    type FontRow = (&'static str, usize, &'static str);
    const FRIZQT: FontRow = (
        "Fonts\\FRIZQT__.TTF",
        62_316,
        "8f798feb09a0e9dc97daf0a54b52a9a1a7b4cf7103fcb2aa1566ab36ac4dc41c",
    );
    const DFST: FontRow = (
        "Fonts\\dfst-m3u.ttf",
        6_221_576,
        "da03874db48b05256fe961f56783f388bd37617eaf1791981fcfb3bbcd73aafb",
    );

    struct Faces {
        main: &'static RefCell<GlyphCache<'static>>,
        cjk: &'static RefCell<GlyphCache<'static>>,
        atlas: &'static RefCell<GlyphAtlas>,
    }

    impl Faces {
        /// 测量/出字共用的 provider（页基 0——本面只消费 face 度量与槽几何）。
        fn provider(&self) -> AtlasGlyphProvider<'static> {
            AtlasGlyphProvider::new(self.main, self.atlas, 0)
                .with_cjk_cache(self.cjk)
                .with_font_file(FRIZQT.0)
        }
    }

    /// 真档装载（只有 MPQ 缺席才 skip）。
    fn faces() -> Option<Faces> {
        let path = Path::new(CORPUS).join("war3.mpq");
        if !path.exists() {
            eprintln!("skip-with-reason: corpus missing: {}", path.display());
            return None;
        }
        let crypt = CryptTable::new();
        let mut arch = Archive::open(&path).unwrap_or_else(|e| panic!("war3.mpq open {e:?}"));
        let mut read = |(inner, len, sha): FontRow| -> Vec<u8> {
            let data = arch
                .read_file(&crypt, inner.as_bytes())
                .unwrap_or_else(|e| panic!("read {inner}: {e:?}"));
            assert_eq!(data.len(), len, "{inner} 字节数锚");
            assert_eq!(hex(&sha256(&data)), sha, "{inner} sha256 锚");
            data
        };
        let frizqt = read(FRIZQT);
        let dfst = read(DFST);
        let lib = Box::leak(Box::new(FreetypeLibrary::init().expect("FT init")));
        let cache = Box::leak(Box::new(RefCell::new(GlyphCache::new(
            lib.new_memory_face(frizqt.to_vec()).expect("frizqt face"),
        ))));
        let cjk = Box::leak(Box::new(RefCell::new(GlyphCache::new(
            lib.new_memory_face(dfst.to_vec()).expect("dfst face"),
        ))));
        let atlas = Box::leak(Box::new(RefCell::new(GlyphAtlas::new(512))));
        Some(Faces {
            main: cache,
            cjk,
            atlas,
        })
    }

    fn inside(quads: &[war3::render::DrawQuad], r: [f32; 4]) -> Vec<usize> {
        quads
            .iter()
            .enumerate()
            .filter(|(_, q)| {
                q.dst[0] >= r[0] - 2.0
                    && q.dst[2] <= r[2] + 2.0
                    && q.dst[1] >= r[1] - 2.0
                    && q.dst[3] <= r[3] + 2.0
            })
            .map(|(i, _)| i)
            .collect()
    }

    /// 标题文字的期望发射向量＝「外层按钮字体」的 anchored 发射（`text_params` 同式：字号链
    /// `font_pixel_height_e0224(0.011×ui_scale)`、FIXEDSIZE 行高源、ctor 缺省白、JustH 左、
    /// 折行预算＝帧宽＋容差）。
    fn expect_title_quads(
        p: &AtlasGlyphProvider<'static>,
        text: &str,
        r: [f32; 4],
        valign: MarkupVAlign,
    ) -> Vec<war3::render::DrawQuad> {
        let flags = war3::font::fontflags_flag("FIXEDSIZE").expect("FIXEDSIZE 旗名");
        let font_size =
            war3::render::frameui::font_pixel_height_e0224(POPUP_TITLE_FONT_REL * UI_SCALE, 1.0);
        let frame_h = war3::font::textblock::ctx_line_height(
            war3::font::textblock::line_height_source(flags, 0),
            font_size as f32,
            font_size as f32,
            1.0,
        );
        text_markup_quads_e0224_anchored(
            text,
            font_size,
            flags,
            war3::font::MarkupAlign::Left,
            valign,
            (r[2] - r[0]) + TEXT_WRAP_SLACK_PX,
            [1.0; 4],
            r,
            frame_h,
            1.0,
            0.0,
            // 帧名 "MasterFont" 非可装载文件 ⇒ CJK 接管（provider.cjk_takeover 同门）。
            &p.face_view(true),
        )
    }

    /// Video 页 9 个下拉框（屏 3；`sync_panel_visibility(1)` 后可见）。
    const VIDEO_POPUPS: [&str; 9] = [
        "ResolutionMenu",
        "ModelDetailMenu",
        "AnimQualityMenu",
        "TextureQualityMenu",
        "ParticlesMenu",
        "LightsMenu",
        "ShadowsMenu",
        "OcclusionMenu",
        "SpellFilterMenu",
    ];

    /// ① 标题出字：接线前标题帧零出字；带覆写表出字＝外层按钮字体的 anchored 发射逐 quad
    /// 相等；文字跟随选中项；出字帧数＋可见下拉框数。
    #[test]
    fn t3_popup_title_emits_selected_item_text_with_button_font() {
        let Some(f) = faces() else {
            return;
        };
        let Some((dfa, faces, compiler)) = load_corpus() else {
            println!("SKIP t3: corpus missing ({CORPUS})");
            return;
        };
        let (mut arena, tree, root) = build_screen(&compiler, &dfa, &faces, 3);
        let resolve = |k: &str| k.to_string();
        let mut prefs = RuntimePreferences::new();
        let mut ow = OptionsWidgetsState::assemble(&mut arena, &tree, &mut prefs, &resolve, None);
        let shared = SharedTextMeasurer::new(f.provider(), UI_SCALE, 1.0);
        ow.text_measurer = Some(shared.handle());
        ow.sync_panel_visibility(&mut arena, 1);
        let p = f.provider();
        let host = host_rect();

        let emit_for = |ow: &mut OptionsWidgetsState| {
            let ov = ow.build_render_overlay(&arena, &tree, root, host, UI_SCALE);
            let rects = layout_px_rects_with_widgets(&arena, &tree, root, host, UI_SCALE, &ov);
            let base = emit_screen_text_quads_with_state(
                &arena,
                &tree,
                root,
                host,
                UI_SCALE,
                1.0,
                &p,
                None,
                None,
                &[],
                None,
            );
            let emit = emit_screen_text_quads_with_state(
                &arena,
                &tree,
                root,
                host,
                UI_SCALE,
                1.0,
                &p,
                None,
                None,
                &[],
                Some(&ov.runtime_text),
            );
            (ov, rects, base, emit)
        };

        let (ov, rects, base, emit) = emit_for(&mut ow);
        // E6：ChatSupportMenu 空表零标题 → 10 条（旧存根形 11 条撤除）。
        assert_eq!(ov.runtime_text.len(), 10);
        for name in VIDEO_POPUPS {
            let r = rect_of(&arena, &rects, name);
            let title = ow
                .popup_title(name)
                .unwrap_or_else(|| panic!("{name} 标题"));
            assert!(!title.is_empty());
            assert!(
                inside(&base.quads, r).is_empty(),
                "{name}: 接线前标题帧零出字"
            );
            let got = inside(&emit.quads, r);
            // E-0339 契约 C3（2026-12-11 勘正）：标题文字子帧带
            // `FontJustificationOffset 0.01 0.0` ⇒ 文字块原点＝帧左沿＋0.01×帧尺度
            // （参考 800×600＝10px）——期望向量的锚矩形随之右移；旧期望（未平移）
            // 系「名效倒挂」错案下漏消费该属性。
            let shifted = [r[0] + 10.0, r[1], r[2] + 10.0, r[3]];
            let exp = expect_title_quads(&p, title, shifted, MarkupVAlign::Middle);
            assert!(!exp.is_empty(), "{name}: 期望向量非空");
            assert_eq!(got.len(), exp.len(), "{name}: 标题字形 quad 数");
            for (i, e) in got.iter().zip(&exp) {
                let g = &emit.quads[*i];
                assert_eq!(g.dst, e.dst, "{name}: quad 落位");
                assert_eq!(g.uv, e.uv, "{name}: quad UV");
            }
        }
        assert_eq!(
            emit.frames_emitted,
            base.frames_emitted + VIDEO_POPUPS.len(),
            "出字帧数＋可见下拉框数"
        );

        // 文字跟随选中项：ModelDetailMenu LOW→HIGH，标题帧 quad 向量随之。
        let md = arena
            .find_child("ModelDetailMenu")
            .expect("ModelDetailMenu");
        assert_eq!(ow.popup_title("ModelDetailMenu"), Some("LOW"));
        let pm = &mut ow.popups.get_mut(&md).expect("ModelDetailMenu 状态").3;
        assert!(pm.select_item(2));
        let (_, rects2, _, emit2) = emit_for(&mut ow);
        assert_eq!(ow.popup_title("ModelDetailMenu"), Some("HIGH"));
        let r2 = rect_of(&arena, &rects2, "ModelDetailMenu");
        let got2 = inside(&emit2.quads, r2);
        let shifted2 = [r2[0] + 10.0, r2[1], r2[2] + 10.0, r2[3]];
        let exp2 = expect_title_quads(&p, "HIGH", shifted2, MarkupVAlign::Middle);
        assert_eq!(got2.len(), exp2.len());
        for (i, e) in got2.iter().zip(&exp2) {
            assert_eq!(emit2.quads[*i].dst, e.dst);
        }
    }

    /// ① 垂直对齐＝MIDDLE（ctor `FUN_6f0aa2b0(1)`）：相对 FDF 缺省顶对齐，整行下移
    /// `(帧高−行高)/2`（`text_anchor_e0224` Middle 支：`t+(H−总高)/2+行进`）。
    #[test]
    fn t4_popup_title_is_middle_anchored_by_ctor() {
        let Some(f) = faces() else {
            return;
        };
        let Some((dfa, faces, compiler)) = load_corpus() else {
            println!("SKIP t4: corpus missing ({CORPUS})");
            return;
        };
        let (mut arena, tree, root) = build_screen(&compiler, &dfa, &faces, 3);
        let resolve = |k: &str| k.to_string();
        let mut prefs = RuntimePreferences::new();
        let mut ow = OptionsWidgetsState::assemble(&mut arena, &tree, &mut prefs, &resolve, None);
        // 走查侧同持真测回调：标题帧走查矩形＝出字镜像矩形（下拉框锚在标签背板，标签宽随测量）。
        let shared = SharedTextMeasurer::new(f.provider(), UI_SCALE, 1.0);
        ow.text_measurer = Some(shared.handle());
        ow.sync_panel_visibility(&mut arena, 1);
        let p = f.provider();
        let host = host_rect();
        let ov = ow.build_render_overlay(&arena, &tree, root, host, UI_SCALE);
        let rects = layout_px_rects_with_widgets(&arena, &tree, root, host, UI_SCALE, &ov);
        let r = rect_of(&arena, &rects, "ModelDetailMenu");

        let mid = emit_screen_text_quads_with_state(
            &arena,
            &tree,
            root,
            host,
            UI_SCALE,
            1.0,
            &p,
            None,
            None,
            &[],
            Some(&ov.runtime_text),
        );
        // 同表改顶对齐（FDF 缺省，覆写撤除）＝对照臂。
        let mut top_map = ov.runtime_text.clone();
        for rt in top_map.values_mut() {
            rt.valign = None;
        }
        let top = emit_screen_text_quads_with_state(
            &arena,
            &tree,
            root,
            host,
            UI_SCALE,
            1.0,
            &p,
            None,
            None,
            &[],
            Some(&top_map),
        );
        let mi = inside(&mid.quads, r);
        let ti = inside(&top.quads, r);
        assert!(!mi.is_empty());
        assert_eq!(mi.len(), ti.len());
        let flags = war3::font::fontflags_flag("FIXEDSIZE").unwrap();
        let font_size =
            war3::render::frameui::font_pixel_height_e0224(POPUP_TITLE_FONT_REL * UI_SCALE, 1.0);
        let line_advance = war3::font::textblock::ctx_line_height(
            war3::font::textblock::line_height_source(flags, 0),
            font_size as f32,
            font_size as f32,
            1.0,
        );
        let shift = (r[3] - r[1] - line_advance) * 0.5;
        assert!(
            shift > 1.0,
            "标题帧高 18.75px、行高 11px ⇒ 下移 {shift:.3}px"
        );
        for (m, t) in mi.iter().zip(&ti) {
            let qm = &mid.quads[*m];
            let qt = &top.quads[*t];
            assert!((qm.dst[0] - qt.dst[0]).abs() < 1e-3, "x 不随垂直对齐变");
            assert!((qm.dst[1] - qt.dst[1] - shift).abs() < 1e-3);
            assert!((qm.dst[3] - qt.dst[3] - shift).abs() < 1e-3);
        }
        // 既有向量保持：无覆写表＝旧入口逐位相等。
        let legacy =
            emit_screen_text_quads(&arena, &tree, root, host, UI_SCALE, 1.0, &p, None, None);
        let none = emit_screen_text_quads_with_state(
            &arena,
            &tree,
            root,
            host,
            UI_SCALE,
            1.0,
            &p,
            None,
            None,
            &[],
            None,
        );
        assert_eq!(legacy, none);
    }

    /// ③ 随定标：共享测量器每调用读当前 `ui_scale`——与 `text_extent_of(当前定标)` 逐位相等；
    /// 旧 `'static` 定标形（装配期 1000）在 2000 定标下读数偏离。
    #[test]
    fn t5_shared_measurer_tracks_ui_scale() {
        let Some(f) = faces() else {
            return;
        };
        let Some((dfa, faces, compiler)) = load_corpus() else {
            println!("SKIP t5: corpus missing ({CORPUS})");
            return;
        };
        let (_, tree, _) = build_screen(&compiler, &dfa, &faces, 3);
        let p = f.provider();
        let shared = SharedTextMeasurer::new(f.provider(), UI_SCALE, 1.0);
        assert_eq!(shared.ui_scale(), UI_SCALE);
        let m = shared.handle();
        let measurer: &war3::render::frameui::widgets::TextSizeFn<'static> = m.0;
        // 旧形：装配期定标 1000 泄漏一次。
        let static_m: &'static war3::render::frameui::widgets::TextSizeFn<'static> =
            Box::leak(owned_text_extent_measurer(f.provider(), UI_SCALE, 1.0));

        let texts: Vec<&Node> = tree
            .nodes()
            .iter()
            .filter(|n| n.text.as_ref().is_some_and(|t| !t.value.is_empty()))
            .collect();
        assert!(texts.len() > 10, "Options 屏带文本帧");

        // 定标 1000：两者同值。
        for n in &texts {
            let want = text_extent_of(&p, n, UI_SCALE, 1.0);
            assert_eq!(
                measurer(n).map(|v| v.map(f32::to_bits)),
                want.map(|v| v.map(f32::to_bits))
            );
            assert_eq!(static_m(n), want);
        }
        // 拉伸到 1600 宽（ui_scale 2000）：共享形跟随；旧形滞留装配期读数。
        let wide = 1600.0f32 / 0.8;
        shared.set_ui_scale(wide);
        assert_eq!(shared.ui_scale(), wide);
        let mut stale = 0usize;
        for n in &texts {
            let want = text_extent_of(&p, n, wide, 1.0);
            assert_eq!(
                measurer(n).map(|v| v.map(f32::to_bits)),
                want.map(|v| v.map(f32::to_bits)),
                "共享测量器逐位跟随当前定标"
            );
            if static_m(n)[0].map(f32::to_bits) != want[0].map(f32::to_bits) {
                stale += 1;
            }
        }
        assert!(
            stale > 0,
            "旧 'static 定标形在 ui_scale=2000 下至少一帧读数偏离（实测 {stale}/{}）",
            texts.len()
        );
        let _ = TextMeasurerHandle(measurer);
    }

    /// ② LAN（屏 8）与地图列表（屏 5）叠层携带共享真测回调：标签帧宽＝真测宽（估测宽≠）；
    /// 列表容器矩形不挂文本帧 ⇒ 命中面与渲染面同一测量器下读数不变。
    #[test]
    fn t6_lan_and_list_screens_carry_shared_real_measurer() {
        let Some(f) = faces() else {
            return;
        };
        let Some((dfa, faces, compiler)) = load_corpus() else {
            println!("SKIP t6: corpus missing ({CORPUS})");
            return;
        };
        let shared = SharedTextMeasurer::new(f.provider(), UI_SCALE, 1.0);
        let p = f.provider();
        let host = host_rect();

        // 屏 8 LocalMultiplayerJoin：LanJoinState（subscreens 持句柄）。
        let (arena, tree, root) = build_screen(&compiler, &dfa, &faces, 8);
        let mut lj = LanJoinState::default();
        assert!(lj.subscreens.text_measurer.is_none(), "缺省不接");
        let est = layout_px_rects_with_widgets(
            &arena,
            &tree,
            root,
            host,
            UI_SCALE,
            &WidgetRenderOverlay::adaptive(None),
        );
        lj.subscreens.text_measurer = Some(shared.handle());
        let ov = lj.build_render_overlay(&arena, &tree, root, host, UI_SCALE);
        assert!(ov.text_measurer.is_some(), "屏 8 叠层携带真测回调");
        let real = layout_px_rects_with_widgets(&arena, &tree, root, host, UI_SCALE, &ov);
        let node = node_named(&tree, "GameListLabel");
        let w_real_ui = text_extent_of(&p, node, UI_SCALE, 1.0)[0].unwrap();
        let r_real = rect_of(&arena, &real, "GameListLabel");
        let r_est = rect_of(&arena, &est, "GameListLabel");
        assert!(
            ((r_real[2] - r_real[0]) - w_real_ui * UI_SCALE).abs() < 0.05,
            "帧宽＝真测宽"
        );
        // zh-CN 生效语料读数锚（接线前基线→接线后）：估测 78.65px／真测 39.00px。
        assert!(((r_est[2] - r_est[0]) - 78.65).abs() < 0.05, "估测宽读数锚");
        assert!(
            ((r_real[2] - r_real[0]) - 39.0).abs() < 0.05,
            "真测宽读数锚"
        );
        assert_eq!(r_real[0], r_est[0], "左沿不动（锚在容器）");

        // 屏 5 Skirmish：列表状态体持句柄。
        let (arena5, tree5, root5) = build_screen(&compiler, &dfa, &faces, 5);
        let mut ml = SkirmishMapListState::new(CORPUS);
        assert!(ml.text_measurer.is_none());
        ml.text_measurer = Some(shared.handle());
        let ov5 = ml.build_render_overlay(&arena5, &tree5, root5, host, UI_SCALE);
        assert!(ov5.text_measurer.is_some(), "屏 5 叠层携带真测回调");
        let real5 = layout_px_rects_with_widgets(&arena5, &tree5, root5, host, UI_SCALE, &ov5);
        let node5 = node_named(&tree5, "GameSettingsLabel");
        let w5 = text_extent_of(&p, node5, UI_SCALE, 1.0)[0].unwrap();
        let r5 = rect_of(&arena5, &real5, "GameSettingsLabel");
        assert!(((r5[2] - r5[0]) - w5 * UI_SCALE).abs() < 0.05);
        // 读数锚：估测 107.25px／真测 60.00px。
        assert!(
            ((r5[2] - r5[0]) - 60.0).abs() < 0.05,
            "GameSettingsLabel 真测宽读数锚"
        );
        // 容器命中面＝渲染面同一测量器：容器不挂文本帧 ⇒ 与无测量器读数同值。
        let c_real = ml.container_rect(&arena5, &tree5, root5, host, UI_SCALE, ml.container_frame);
        let c_est = SkirmishMapListState::find_container_rect(
            &arena5,
            &tree5,
            root5,
            host,
            UI_SCALE,
            ml.container_frame,
        );
        assert_eq!(c_real, c_est, "MapListContainer 不随测量器变");
        assert!(c_real.is_some());
    }

    /// ② MapInfoPane 顶行 `w_name`＝原版 `FUN_6f17fb90(字体, 文本)` 真字形串宽（E-0317⑤／E-0331
    /// 增补 Q9）：有测量器时与 `MapNameValue` 帧矩形同源；无测量器保持估测读数。
    #[test]
    fn t7_mapinfo_pane_top_row_width_same_source_as_frame_rect() {
        use war3::glue::mapinfo::{layout_e0331 as pane, MapInfoDisplay, MinimapPreviewSource};
        use war3::menuflow::lan::mapinfo_pane::{sync_map_info_pane, sync_map_info_pane_with};

        let Some(f) = faces() else {
            return;
        };
        let Some((dfa, faces, compiler)) = load_corpus() else {
            println!("SKIP t7: corpus missing ({CORPUS})");
            return;
        };
        let (arena, tree, root) = build_screen(&compiler, &dfa, &faces, 9);
        let mut subs = LanSubScreens::build(9, &compiler, &dfa, &faces);
        let c = subs
            .get(MAP_INFO_PANE)
            .unwrap()
            .container_px(&arena, &tree, root, host_rect(), UI_SCALE)
            .expect("屏 9 MapInfoPane 容器矩形");
        let st = pane::MapInfoPaneLayout::for_screen(9);
        let disp = MapInfoDisplay {
            map_name: "TestMap".to_string(),
            max_players: "4".to_string(),
            suggested_players: "?".to_string(),
            map_size: "128×128".to_string(),
            map_tileset: "Lordaeron Summer".to_string(),
            map_desc: "desc".to_string(),
            max_players_icon: None,
            auth_icon: None,
            is_fallback: false,
            auth_kind: war3::glue::mapinfo::AUTH_KIND_UNKNOWN_DEFAULT,
            w3i_flags: None,
            minimap_source: MinimapPreviewSource::UnknownPlaceholder,
        };
        let resolve = |k: &str| k.to_string();
        let measurer: &'static war3::render::frameui::widgets::TextSizeFn<'static> =
            Box::leak(owned_text_extent_measurer(f.provider(), UI_SCALE, 1.0));
        let rr = SubScreenInstance::root_rect(c, host_rect());

        // 估测路径（无测量器）＝既有读数。
        let (w_est, icons_est) = {
            let inst = subs.get_mut(MAP_INFO_PANE).unwrap();
            let icons = sync_map_info_pane(inst, &st, rr, UI_SCALE, Some(&disp), &resolve);
            let n = inst.node("MapNameValue").unwrap();
            let node = inst.tree.node(n).unwrap();
            let w = default_text_extent_ui(node, Some("TestMap"))[0].unwrap();
            assert_eq!(node.layout.width, Some(w as f64));
            (w, icons)
        };
        // 真测路径：显式宽＝真测宽（运行期文本 "TestMap" 的字形串宽）。
        let (w_real, icons) = {
            let inst = subs.get_mut(MAP_INFO_PANE).unwrap();
            let icons = sync_map_info_pane_with(
                inst,
                &st,
                rr,
                UI_SCALE,
                Some(&disp),
                &resolve,
                Some(measurer),
            );
            let n = inst.node("MapNameValue").unwrap();
            let node = inst.tree.node(n).unwrap();
            assert_eq!(
                node.text.as_ref().map(|t| t.value.as_str()),
                Some("TestMap")
            );
            let w = measurer(node)[0].unwrap();
            assert_eq!(node.layout.width, Some(w as f64), "显式宽＝真测宽");
            (w, icons)
        };
        assert!(w_real > 0.0);
        // 小地图占位叠层（MinimapImage 显式宽高）不随测量器变。
        assert_eq!(icons, icons_est);
        assert!(!icons.is_empty(), "非回退快照带占位小地图叠层");
        assert!(
            (w_real - w_est).abs() > 1e-4,
            "估测宽 {w_est:.5} ≠ 真测宽 {w_real:.5}（接线前后的顶行读数差）"
        );
        // 估测读数复跑同值（幂等）。
        let inst = subs.get_mut(MAP_INFO_PANE).unwrap();
        sync_map_info_pane(inst, &st, rr, UI_SCALE, Some(&disp), &resolve);
        let n = inst.node("MapNameValue").unwrap();
        assert_eq!(inst.tree.node(n).unwrap().layout.width, Some(w_est as f64));
    }

    /// 空文本口径沿留：`text_extent_of` 对无文本/空文本帧回退确定性估测（运行期文本通道只改
    /// 「有文本」帧——接线前读数逐值不变）；覆写表里的空串＝`SetText("")` 无字形：该帧不出字、
    /// 出字帧数减一、跳过帧数加一；同一帧换非空覆写即按覆写文本出字。
    #[test]
    fn t8_empty_text_keeps_estimate_fallback() {
        let Some(f) = faces() else {
            return;
        };
        let Some((dfa, faces, compiler)) = load_corpus() else {
            println!("SKIP t8: corpus missing ({CORPUS})");
            return;
        };
        let (mut arena, tree, root) = build_screen(&compiler, &dfa, &faces, 3);
        let p = f.provider();
        let mut checked = 0usize;
        for n in tree.nodes() {
            if n.text.as_ref().is_none_or(|t| t.value.is_empty()) {
                continue;
            }
            let mut empty = n.clone();
            empty.text.as_mut().unwrap().value.clear();
            let est = default_text_extent_ui(&empty, None);
            assert_eq!(
                text_extent_of(&p, &empty, UI_SCALE, 1.0).map(|v| v.map(f32::to_bits)),
                est.map(|v| v.map(f32::to_bits)),
                "空文本＝估测回退（原文本 {:?}）",
                n.text.as_ref().map(|t| t.value.as_str()),
            );
            checked += 1;
        }
        assert!(checked > 10, "Options 屏带文本帧");

        let resolve = |k: &str| k.to_string();
        let mut prefs = RuntimePreferences::new();
        let mut ow = OptionsWidgetsState::assemble(&mut arena, &tree, &mut prefs, &resolve, None);
        ow.sync_panel_visibility(&mut arena, 0);
        let host = host_rect();
        let ov = ow.build_render_overlay(&arena, &tree, root, host, UI_SCALE);
        let rects = layout_px_rects_with_widgets(&arena, &tree, root, host, UI_SCALE, &ov);
        let emit_with = |runtime_text: Option<&RuntimeTextMap>| {
            emit_screen_text_quads_with_state(
                &arena,
                &tree,
                root,
                host,
                UI_SCALE,
                1.0,
                &p,
                None,
                None,
                &[],
                runtime_text,
            )
        };
        let base = emit_with(None);
        let label = arena
            .find_child("GameplayOptionsTitle")
            .expect("GameplayOptionsTitle");
        let r = rect_of(&arena, &rects, "GameplayOptionsTitle");
        assert!(
            !inside(&base.quads, r).is_empty(),
            "基线：标题文字帧出字（面板 0 可见）"
        );

        let mut rt = RuntimeTextMap::new();
        rt.insert(
            label,
            RuntimeText {
                text: String::new(),
                valign: None,
            },
        );
        let empty = emit_with(Some(&rt));
        assert!(inside(&empty.quads, r).is_empty(), "覆写空串＝零字形");
        assert_eq!(empty.frames_emitted, base.frames_emitted - 1);
        assert_eq!(empty.frames_skipped, base.frames_skipped + 1);

        rt.get_mut(&label).unwrap().text = "X".to_string();
        let some = emit_with(Some(&rt));
        assert_eq!(some.frames_emitted, base.frames_emitted);
        let one = inside(&some.quads, r).len();
        assert!(one > 0, "覆写非空＝按覆写文本出字");
        // 字形数随覆写文本走（每字形 quad 数含模板阴影等固定项 ⇒ "XX" 恰为 "X" 的两倍）。
        rt.get_mut(&label).unwrap().text = "XX".to_string();
        let two = emit_with(Some(&rt));
        assert_eq!(inside(&two.quads, r).len(), 2 * one);
    }
}
