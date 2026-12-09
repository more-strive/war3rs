//! 选项页分辨率确认弹窗文字面验收套件（菜单台账第 141 轮，2026-12-09——用户报障
//! 「选择了分辨率，出现的按钮上面没有文字」修复）。
//!
//! 证据面：E-0315 事实④（`OptionsConfirmDialog` 确认/取消链 `slot57/slot58`→case
//! `0x17/0x18`、15s 内嵌计时器）＋事实①（弹窗 FDF 静态文字面：TitleText/InfoText/
//! TimeoutLabel/OKButtonText/CancelButtonText——语料 `OptionsMenu.fdf` 691–760 行）；
//! 出字链＝屏文字站同源（`emit_screen_text_quads_with_state_xy`，dialog 站先例
//! `atlas://frizqt/dialog-page{k}` 页推进形）。产品缺陷＝runtime 确认弹窗块只走图像
//! quads、零文字发射（按钮底框可见而字不在）。
//!
//! 默认档：S1（字串解析非空＋五静态文字帧在场）；fontraster 门：S2（弹窗树逐面出字
//! ＋倒计时 VALUE 帧无静态文本跳过〔原版 SetText 站未取证＝沿留〕）。

use std::path::{Path, PathBuf};

use war3::fdf::cframe::{def_node_from_tree, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::LayoutRect;
use war3::fdf::tree::{Definitions, TreeCompiler};
use war3::fdf::value::ValueFaces;
use war3::glue::screenmgr::GlueMgr;
use war3::loader::installroot::open_install_root_default;
use war3::mpq::chain::{ArchiveChain, OpenedFile};

#[path = "common/mod.rs"]
mod common;
use common::sha256;

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const HOST_W: f32 = 800.0;
const HOST_H: f32 = 600.0;
const UI_SCALE: f32 = HOST_W / 0.8;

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

/// 弹窗树＋帧池（装配同路：`compiler.build("OptionsConfirmDialog")`＋`build_from_defs`）。
fn build_confirm_dialog(
    compiler: &TreeCompiler,
    dfa: &Dfa,
    faces: &ValueFaces,
) -> (
    war3::fdf::tree::FrameTree,
    war3::fdf::cframe::FrameArena,
    FrameId,
) {
    let ctree = compiler
        .build("OptionsConfirmDialog", dfa, faces)
        .expect("build OptionsConfirmDialog");
    let cnode = def_node_from_tree(&ctree, ctree.root());
    let mut mgr = GlueMgr::new();
    mgr.set_ready();
    let croot = mgr.arena.build_from_defs(&cnode);
    (ctree, mgr.arena, croot)
}

fn rect_of(
    arena: &war3::fdf::cframe::FrameArena,
    rects: &[(FrameId, [f32; 4])],
    name: &str,
) -> [f32; 4] {
    rects
        .iter()
        .find(|(fid, _)| arena.body(*fid).fdf_name.as_deref() == Some(name))
        .map(|(_, r)| *r)
        .unwrap_or_else(|| {
            let names: Vec<&str> = rects
                .iter()
                .filter_map(|(fid, _)| arena.body(*fid).fdf_name.as_deref())
                .collect();
            panic!("帧 {name} 布局矩形；可用={names:?}")
        })
}

/// 弹窗五静态文字面（语料 `OptionsMenu.fdf` 691–760 行）＋倒计时 VALUE 帧名。
const DIALOG_TEXT_FRAMES: [&str; 5] = [
    "OptionsConfirmTitleText",
    "OptionsConfirmInfoText",
    "OptionsTimeoutLabel",
    "ConfirmOKButtonText",
    "ConfirmCancelButtonText",
];

/// S1（默认档）：字串键解析非空（本地化链同主屏）＋弹窗树五静态文字帧节点文本非空。
#[test]
fn s1_confirm_dialog_strings_and_static_text_frames() {
    let Some((dfa, faces, compiler)) = load_corpus() else {
        println!("SKIP s1: corpus missing");
        return;
    };
    let resolve = |key: &str| -> String {
        compiler
            .strings()
            .ok()
            .and_then(|sd| sd.resolve(key).ok())
            .map(|s| s.to_string())
            .unwrap_or_else(|| key.to_string())
    };
    // 按钮字串键非空且非键名回退（本地化链在场——与主屏同源）
    for key in [
        "KEY_OK",
        "KEY_CANCEL",
        "OPTIONS_CONFIRM_TITLE",
        "OPTIONS_CONFIRM_INFO",
    ] {
        let v = resolve(key);
        assert!(!v.is_empty(), "{key} 解析非空");
        assert_ne!(v, key, "{key} 已解析（非键名回退）");
    }
    let (ctree, _arena, _croot) = build_confirm_dialog(&compiler, &dfa, &faces);
    for name in DIALOG_TEXT_FRAMES {
        let node = ctree
            .nodes()
            .iter()
            .find(|n| n.name.as_deref() == Some(name))
            .unwrap_or_else(|| panic!("弹窗树节点 {name}"));
        let text = war3::render::frameui::node_str_prop(node, "Text").unwrap_or_default();
        assert!(!text.is_empty(), "{name} 静态 Text 属性非空（={text:?}）");
        assert_ne!(text, name, "{name} Text 已本地化（非键名回退）");
    }
}

#[cfg(feature = "fontraster")]
mod glyph {
    use super::*;
    use std::cell::RefCell;
    use war3::font::raster::{FreetypeLibrary, GlyphAtlas, GlyphCache};
    use war3::render::emit_screen_text_quads_with_state;
    use war3::render::frameui::layout_px_rects_with_widgets;
    use war3::render::AtlasGlyphProvider;

    const FRIZQT: &str = "Fonts\\FRIZQT__.TTF";
    const FRIZQT_SHA: &str = "8f798feb09a0e9dc97daf0a54b52a9a1a7b4cf7103fcb2aa1566ab36ac4dc41c";
    const FRIZQT_LEN: usize = 62_316;
    const DFST: &str = "Fonts\\dfst-m3u.ttf";
    const DFST_SHA: &str = "da03874db48b05256fe961f56783f388bd37617eaf1791981fcfb3bbcd73aafb";
    const DFST_LEN: usize = 6_221_576;

    struct Faces {
        main: &'static RefCell<GlyphCache<'static>>,
        cjk: &'static RefCell<GlyphCache<'static>>,
        atlas: &'static RefCell<GlyphAtlas>,
    }

    impl Faces {
        fn provider(&self) -> AtlasGlyphProvider<'static> {
            AtlasGlyphProvider::new(self.main, self.atlas, 0)
                .with_cjk_cache(self.cjk)
                .with_font_file(FRIZQT)
        }
    }

    fn faces() -> Option<Faces> {
        let path = Path::new(CORPUS).join("war3.mpq");
        if !path.exists() {
            eprintln!("skip-with-reason: corpus missing: {}", path.display());
            return None;
        }
        let crypt = war3::mpq::crypt::CryptTable::new();
        let mut arch =
            war3::mpq::Archive::open(&path).unwrap_or_else(|e| panic!("war3.mpq open {e:?}"));
        let mut read = |inner: &str, len: usize, sha_v: &str| -> Vec<u8> {
            let data = arch
                .read_file(&crypt, inner.as_bytes())
                .unwrap_or_else(|e| panic!("read {inner}: {e:?}"));
            assert_eq!(data.len(), len, "{inner} 字节数锚");
            assert_eq!(hex(&sha256(&data)), sha_v, "{inner} sha256 锚");
            data
        };
        let frizqt = read(FRIZQT, FRIZQT_LEN, FRIZQT_SHA);
        let dfst = read(DFST, DFST_LEN, DFST_SHA);
        let lib = Box::leak(Box::new(FreetypeLibrary::init().expect("FT init")));
        let cache = Box::leak(Box::new(RefCell::new(GlyphCache::new(
            lib.new_memory_face(frizqt).expect("frizqt face"),
        ))));
        let cjk = Box::leak(Box::new(RefCell::new(GlyphCache::new(
            lib.new_memory_face(dfst).expect("dfst face"),
        ))));
        let atlas = Box::leak(Box::new(RefCell::new(GlyphAtlas::new(512))));
        Some(Faces {
            main: cache,
            cjk,
            atlas,
        })
    }

    /// S2（fontraster 门）：弹窗树文字站发射——五静态面逐帧有字形 quad（落位在各自
    /// 帧矩形内）；倒计时 VALUE 帧无静态文本＝跳过计数承载（原版 SetText 站未取证）。
    #[test]
    fn s2_confirm_dialog_tree_emits_all_static_faces() {
        let Some(f) = faces() else { return };
        let Some((dfa, vfaces, compiler)) = load_corpus() else {
            println!("SKIP s2: corpus missing");
            return;
        };
        let (ctree, arena, croot) = build_confirm_dialog(&compiler, &dfa, &vfaces);
        // 断言矩形映射：按钮 TEXT 子帧无锚（StandardButtonTextTemplate 无
        // SetPoint/尺寸）——发射站回退父按钮矩形（atlas.rs solve_frame 无锚回退），
        // layout 求解器矩形表无此帧＝测试侧用父按钮矩形（两侧语义对齐）。
        let ov = war3::render::WidgetRenderOverlay::adaptive(None);
        let rects = layout_px_rects_with_widgets(&arena, &ctree, croot, host_rect(), UI_SCALE, &ov);
        let p = f.provider();
        let emit = emit_screen_text_quads_with_state(
            &arena,
            &ctree,
            croot,
            host_rect(),
            UI_SCALE,
            1.0,
            &p,
            None,
            None,
            &[],
            None,
        );
        assert!(
            emit.frames_emitted >= DIALOG_TEXT_FRAMES.len(),
            "出字帧数 {} ≥ 五静态面",
            emit.frames_emitted
        );
        assert!(!emit.quads.is_empty(), "字形 quad 非空");
        // 逐面：字形 quad 落在各自帧矩形内（按钮字面＝用户报障核心面；
        // 按钮 TEXT 子帧取父按钮矩形——无锚回退语义）。
        let mut rect_map: Vec<(&str, [f32; 4])> = Vec::new();
        for name in DIALOG_TEXT_FRAMES {
            let r = match name {
                "ConfirmOKButtonText" => rect_of(&arena, &rects, "ConfirmOKButton"),
                "ConfirmCancelButtonText" => rect_of(&arena, &rects, "ConfirmCancelButton"),
                other => rect_of(&arena, &rects, other),
            };
            rect_map.push((name, r));
        }
        for (name, r) in &rect_map {
            let got = emit
                .quads
                .iter()
                .filter(|q| {
                    q.dst[0] >= r[0] - 1.0
                        && q.dst[2] <= r[2] + 1.0
                        && q.dst[1] >= r[1] - 1.0
                        && q.dst[3] <= r[3] + 1.0
                })
                .count();
            assert!(got > 0, "{name} 帧矩形内字形 quad 非零（got={got}）");
        }
        // 倒计时 VALUE 帧：无静态文本 ⇒ 不出字（跳过计数承载；原版 SetText 站沿留）
        let vrect = rect_of(&arena, &rects, "OptionsTimeoutValue");
        let vgot = emit
            .quads
            .iter()
            .filter(|q| {
                q.dst[0] >= vrect[0] - 1.0
                    && q.dst[2] <= vrect[2] + 1.0
                    && q.dst[1] >= vrect[1] - 1.0
                    && q.dst[3] <= vrect[3] + 1.0
            })
            .count();
        assert_eq!(vgot, 0, "OptionsTimeoutValue 无静态文本零出字");
    }
}
