//! 展开态 `CMenu` 逐项文字出字验收套件（菜单台账第 138 轮，2026-12-09——用户报障
//! 「分辨率下拉后，参数都没有显示出来啊，被下面其他选项盖住了还是没有显示出来」修复）。
//!
//! 证据面：E-0334 事实④（`CListBoxItem` 项帧即文字帧——`AddItem FUN_6f0b2f70`→
//! `FUN_6f0b3000`：`JustV=1` MIDDLE／`JustH=0` LEFT／主色 ctor 白／高亮色=菜单
//! `+0x204`→项 `+0x1f8` 文字色通道／文字旗标 `|=0x208`／项字号=菜单 `+0x208`≤0
//! ⇒ 父链）；E-0315 事实④（`CMenu::Layout FUN_6f0b3430` 项帧几何锚 `TOPLEFT`
//! `x=+border`）；E-0337 事实①（`ResolutionMenu` 填充体 `FUN_6f299570` 两分支
//! 恒覆写 `CMenu+0x1fc` 行高＝0.008（>22 行）/0.011（≤22 行）——「否则同站写」）。
//!
//! 契约 P-A（逐项出字站 `popup_item_text_quads_xy`：rest 白/悬停高亮、JustH LEFT
//! ＋JustV MIDDLE、字号按 `ui_scale.y` 栅格化）、P-B（`ResolutionMenu` 行高恒覆写）、
//! P-C（悬停文字色＝`highlight_argb` 解包）。
//!
//! 默认档：V4（状态/几何/行高覆写）；fontraster 门：V1/V2/V3/V5（逐 quad 向量）。

use std::path::{Path, PathBuf};

use war3::fdf::cframe::{def_node_from_tree, FrameArena, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::{LayoutRect, UiScale};
use war3::fdf::tree::{Definitions, TreeCompiler};
use war3::fdf::value::ValueFaces;
use war3::glue::builders::builder;
use war3::glue::screenmgr::GlueMgr;
use war3::glue::widgets::DisplayModeEntry;
use war3::loader::installroot::open_install_root_default;
use war3::menuflow::options_widgets::{resolution_menu_item_font_height, OptionsWidgetsState};
use war3::mpq::chain::{ArchiveChain, OpenedFile};
use war3::prefs::RuntimePreferences;
use war3::render::frameui::layout_px_rects_with_widgets;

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
/// menuflow 同值（`HOST_W/0.8`）：FDF 相对高×1000=像素。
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

fn build_screen(
    compiler: &TreeCompiler,
    dfa: &Dfa,
    faces: &ValueFaces,
    screen: u8,
) -> (FrameArena, war3::fdf::tree::FrameTree, FrameId) {
    let name = builder(screen as usize).expect("builder").frame_def;
    let tree = compiler.build(name, dfa, faces).expect("build screen tree");
    let node = def_node_from_tree(&tree, tree.root());
    let mut mgr = GlueMgr::new();
    mgr.set_ready();
    let root = mgr.build_screen(screen, Some(&node)).expect("build_screen");
    mgr.set_screen(screen, 0).expect("set_screen");
    (mgr.arena, tree, FrameId(root))
}

/// 合成模式表（`DisplayModeEntry` 直造——行数受控；label=`%dx%dx%d` 同 `FUN_6f28da40`）。
fn synth_modes(n: usize) -> Vec<DisplayModeEntry> {
    (0..n)
        .map(|i| DisplayModeEntry {
            refresh: 60,
            width: 640 + (i as u32) * 64,
            height: 480 + (i as u32) * 48,
            bpp: 32,
        })
        .collect()
}

/// 装配屏 3＋可见 Video 页＋展开 `ResolutionMenu`（单位正确式：`min_width`＝
/// 标题宽 px ÷ `ui_scale.x`＝UI 单位——产品点击路径 `w_ui` 同式）。
fn open_resolution(
    host_modes: Option<Vec<DisplayModeEntry>>,
) -> Option<(
    FrameArena,
    war3::fdf::tree::FrameTree,
    FrameId,
    OptionsWidgetsState,
    FrameId,
)> {
    let (dfa, faces, compiler) = load_corpus()?;
    let (mut arena, tree, root) = build_screen(&compiler, &dfa, &faces, 3);
    let resolve = |k: &str| k.to_string();
    let mut prefs = RuntimePreferences::new();
    let mut ow = OptionsWidgetsState::assemble(&mut arena, &tree, &mut prefs, &resolve, host_modes);
    ow.sync_panel_visibility(&mut arena, 1);
    let fid = arena
        .find_child("ResolutionMenu")
        .expect("ResolutionMenu 帧");
    let ov0 = ow.build_render_overlay(&arena, &tree, root, host_rect(), UI_SCALE);
    let rects0 = layout_px_rects_with_widgets(&arena, &tree, root, host_rect(), UI_SCALE, &ov0);
    let pr = rects0
        .iter()
        .find(|(f, _)| *f == fid)
        .map(|(_, r)| *r)
        .expect("ResolutionMenu 布局矩形");
    {
        let (_, _, _, pm) = ow.popups.get_mut(&fid).expect("popup state");
        pm.open_menu((pr[2] - pr[0]) / UI_SCALE);
    }
    ow.open_popup = Some(fid);
    Some((arena, tree, root, ow, fid))
}

// ─────────────────────────
// 默认档（无字体）：状态/几何/行高覆写
// ─────────────────────────

/// V4：`ResolutionMenu` 行高恒覆写（P-B）＝项字号覆写同值（0.011/0.008 分支），
/// 非 Resolution 下拉保持 FDF `MenuItemHeight 0.014`；展开叠层携带
/// `texts`（=items 同序）与 `highlight_argb`（语料 0xFFFCD211）。
#[test]
fn v4_resolution_item_height_override_and_overlay_texts() {
    // ≤22 行分支：0.011
    let Some((arena, tree, root, mut ow, fid)) = open_resolution(None) else {
        println!("SKIP v4: corpus missing");
        return;
    };
    {
        let (name, _, _, pm) = ow.popups.get(&fid).expect("popup state");
        assert_eq!(name, "ResolutionMenu");
        assert_eq!(
            pm.item_font_height.to_bits(),
            resolution_menu_item_font_height(5).to_bits()
        );
        assert_eq!(
            pm.item_height.to_bits(),
            resolution_menu_item_font_height(5).to_bits()
        );
        assert_eq!(pm.highlight_argb, 0xFFFCD211);
    }
    let ov = ow.build_render_overlay(&arena, &tree, root, host_rect(), UI_SCALE);
    let popup = ov.open_popup.as_ref().expect("展开叠层在场");
    {
        let (_, _, _, pm) = ow.popups.get(&fid).unwrap();
        assert_eq!(popup.texts, pm.items);
        assert_eq!(popup.texts.len(), 5);
        assert_eq!(popup.item_px.len(), 5);
        assert_eq!(
            popup.item_font_height.to_bits(),
            resolution_menu_item_font_height(5).to_bits()
        );
    }
    // 菜单底沿＝标题底沿＋5×0.011×1000＋2×border(0.009×1000)
    let mp = popup.menu_px;
    let expect_h = 5.0 * 0.011 * UI_SCALE + 2.0 * 0.009 * UI_SCALE;
    assert!(
        (mp[3] - mp[1] - expect_h).abs() < 0.5,
        "菜单高 {:?} vs {expect_h}",
        mp[3] - mp[1]
    );
    assert!(mp[3] <= HOST_H, "5 行菜单不越屏底 {}<=600", mp[3]);

    // >22 行分支：0.008 且不越屏底（P-B 几何面）
    let Some((arena2, tree2, root2, mut ow2, _fid2)) = open_resolution(Some(synth_modes(30)))
    else {
        return;
    };
    {
        let (_, _, _, pm) = ow2.popups.get(&_fid2).expect("popup state");
        assert_eq!(
            pm.item_font_height.to_bits(),
            resolution_menu_item_font_height(30).to_bits()
        );
        assert_eq!(
            pm.item_height.to_bits(),
            0x3c03_126f,
            "30 行行高=紧凑档 0.008"
        );
    }
    let ov2 = ow2.build_render_overlay(&arena2, &tree2, root2, host_rect(), UI_SCALE);
    let popup2 = ov2.open_popup.as_ref().expect("展开叠层在场");
    assert_eq!(popup2.item_px.len(), 30);
    assert!(
        popup2.menu_px[3] <= HOST_H,
        "30 行紧凑档菜单不越屏底 {}<=600",
        popup2.menu_px[3]
    );

    // 非 Resolution 下拉：模板行高 0.014 不被覆写
    let tex_fid = arena
        .find_child("TextureQualityMenu")
        .expect("TextureQualityMenu 帧");
    let (_, _, _, tex) = ow.popups.get(&tex_fid).expect("popup state");
    assert_eq!(tex.item_height, 0.014, "模板 MenuItemHeight 保持");
    assert_eq!(tex.item_font_height, 0.0, "非覆写菜单项字号走父链（0）");
}

// ─────────────────────────
// fontraster 门：逐 quad 向量
// ─────────────────────────

#[cfg(feature = "fontraster")]
mod glyph {
    use super::*;
    use std::cell::RefCell;
    use war3::font::raster::{FreetypeLibrary, GlyphAtlas, GlyphCache};
    use war3::render::frameui::MarkupVAlign;
    use war3::render::{AtlasGlyphProvider, TEXT_WRAP_SLACK_PX};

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
        fn provider(&self) -> AtlasGlyphProvider<'static> {
            AtlasGlyphProvider::new(self.main, self.atlas, 0)
                .with_cjk_cache(self.cjk)
                .with_font_file(FRIZQT.0)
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

    /// 期望项文字向量＝`text_markup_quads_e0224_anchored`（`expect_title_quads` 同式：
    /// 字号=`font_ui×ui_scale.y` 栅格化、FIXEDSIZE 行高源、JustH Left、`JustV` 参数、
    /// max_w=项宽＋容差、face_view CJK 接管门）。
    fn expect_item_quads(
        p: &AtlasGlyphProvider<'static>,
        text: &str,
        r: [f32; 4],
        font_ui: f32,
        color: [f32; 4],
        ui_scale: UiScale,
        valign: MarkupVAlign,
    ) -> Vec<war3::render::DrawQuad> {
        let flags = war3::render::frameui::popup_items::MENU_ITEM_TEXT_FONT_FLAGS;
        let font_size = war3::render::frameui::font_pixel_height_e0224(font_ui * ui_scale.y, 1.0);
        let frame_h = war3::font::textblock::ctx_line_height(
            war3::font::textblock::line_height_source(flags, 0),
            font_size as f32,
            font_size as f32,
            1.0,
        );
        war3::render::frameui::text_markup_quads_e0224_anchored(
            text,
            font_size,
            flags,
            war3::font::MarkupAlign::Left,
            valign,
            (r[2] - r[0]) + TEXT_WRAP_SLACK_PX,
            color,
            r,
            frame_h,
            1.0,
            0.0,
            &p.face_view(true),
        )
    }

    /// V1：5 行缺省表逐项出字＝期望向量逐位；基线（站外）零项文字。
    #[test]
    fn v1_resolution_items_emit_text_vectors() {
        let Some(f) = faces() else { return };
        let Some((arena, tree, root, mut ow, fid)) = open_resolution(None) else {
            println!("SKIP v1: corpus missing");
            return;
        };
        let p = f.provider();
        let ov = ow.build_render_overlay(&arena, &tree, root, host_rect(), UI_SCALE);
        let popup = ov.open_popup.as_ref().expect("展开叠层在场");
        assert_eq!(popup.texts.len(), 5);
        // 站出字＝逐项期望逐位
        let got = war3::render::frameui::popup_items::popup_item_text_quads_xy(
            popup,
            UiScale::uniform(UI_SCALE),
            1.0,
            &p.face_view(true),
        );
        let mut exp = Vec::new();
        for (i, (text, rect)) in popup.texts.iter().zip(&popup.item_px).enumerate() {
            let color = if popup.hover_index == Some(i) {
                war3::render::frameui::listbox_highlight_e0334b::unpack_argb_e0334b(
                    popup.highlight_argb,
                )
            } else {
                [1.0; 4]
            };
            exp.extend(expect_item_quads(
                &p,
                text,
                *rect,
                popup.item_font_height,
                color,
                UiScale::uniform(UI_SCALE),
                MarkupVAlign::Middle,
            ));
        }
        assert_eq!(got.len(), exp.len(), "项文字 quad 总数");
        for (g, e) in got.iter().zip(&exp) {
            assert_eq!(g.dst, e.dst, "quad 落位");
            assert_eq!(g.uv, e.uv, "quad UV");
            assert_eq!(g.color, e.color, "quad 色");
        }
        // hover 初始＝选中项 0（open_menu 语义）→ 项 0 色＝高亮
        assert_eq!(popup.hover_index, Some(0));
        let hl = war3::render::frameui::listbox_highlight_e0334b::unpack_argb_e0334b(0xFFFCD211);
        let first = &got[0];
        assert!(
            (first.color[0] - hl[0]).abs() < 1e-6 && (first.color[1] - hl[1]).abs() < 1e-6,
            "项 0（悬停=选中）文字色＝高亮色"
        );
    }

    /// V2：30 行紧凑档——字号 0.008 逐项向量＋菜单不越屏底＋行高 0.008 几何。
    #[test]
    fn v2_resolution_compact_30rows_vectors_and_fit() {
        let Some(f) = faces() else { return };
        let Some((arena, tree, root, mut ow, fid)) = open_resolution(Some(synth_modes(30))) else {
            println!("SKIP v2: corpus missing");
            return;
        };
        let p = f.provider();
        let ov = ow.build_render_overlay(&arena, &tree, root, host_rect(), UI_SCALE);
        let popup = ov.open_popup.as_ref().expect("展开叠层在场");
        assert!(popup.menu_px[3] <= HOST_H, "30 行紧凑菜单不越屏底");
        let got = war3::render::frameui::popup_items::popup_item_text_quads_xy(
            popup,
            UiScale::uniform(UI_SCALE),
            1.0,
            &p.face_view(true),
        );
        let mut exp = Vec::new();
        for (text, rect) in popup.texts.iter().zip(&popup.item_px) {
            exp.extend(expect_item_quads(
                &p,
                text,
                *rect,
                popup.item_font_height,
                [1.0; 4],
                UiScale::uniform(UI_SCALE),
                MarkupVAlign::Middle,
            ));
        }
        assert_eq!(got.len(), exp.len());
        for (g, e) in got.iter().zip(&exp) {
            assert_eq!(g.dst, e.dst);
            assert_eq!(g.uv, e.uv);
        }
        // 项 0 rest 白（hover=0 → 例外，检查项 1）
        let rest = &got[got.len() - 1];
        assert!((rest.color[0] - 1.0).abs() < 1e-6, "末项（非悬停）rest 白");
    }

    /// V3：悬停切换——hover=Some(1) 时项 1 文字色＝高亮、其余白。
    #[test]
    fn v3_hover_item_uses_highlight_color() {
        let Some(f) = faces() else { return };
        let Some((arena, tree, root, mut ow, fid)) = open_resolution(None) else {
            println!("SKIP v3: corpus missing");
            return;
        };
        {
            let (_, _, _, pm) = ow.popups.get_mut(&fid).expect("popup state");
            pm.hover_index = Some(1);
        }
        let p = f.provider();
        let ov = ow.build_render_overlay(&arena, &tree, root, host_rect(), UI_SCALE);
        let popup = ov.open_popup.as_ref().expect("展开叠层在场");
        let got = war3::render::frameui::popup_items::popup_item_text_quads_xy(
            popup,
            UiScale::uniform(UI_SCALE),
            1.0,
            &p.face_view(true),
        );
        // 分项切割：按项矩形归属
        let hl = war3::render::frameui::listbox_highlight_e0334b::unpack_argb_e0334b(0xFFFCD211);
        let mut per_item_colors: Vec<Vec<[f32; 4]>> = vec![Vec::new(); popup.texts.len()];
        for q in &got {
            for (i, r) in popup.item_px.iter().enumerate() {
                if q.dst[1] >= r[1] - 0.5 && q.dst[3] <= r[3] + 0.5 {
                    per_item_colors[i].push(q.color);
                    break;
                }
            }
        }
        for (i, colors) in per_item_colors.iter().enumerate() {
            assert!(!colors.is_empty(), "项 {i} 有文字 quad");
            let want = if i == 1 { hl } else { [1.0; 4] };
            for c in colors {
                for k in 0..4 {
                    assert!(
                        (c[k] - want[k]).abs() < 1e-6,
                        "项 {i} 色通道 {k}：{:?} vs {:?}",
                        c,
                        want
                    );
                }
            }
        }
    }

    /// V5：分轴定标（宽屏 `UiScale{x>1,y=1}` 形）——字号走 `ui_scale.y` 轴，
    /// 发射矩形沿 `item_px`（几何侧已分轴）。
    #[test]
    fn v5_axis_split_scale_font_follows_y() {
        let Some(f) = faces() else { return };
        let Some((arena, tree, root, mut ow, _fid)) = open_resolution(None) else {
            println!("SKIP v5: corpus missing");
            return;
        };
        let p = f.provider();
        // 分轴：宽 1280/0.8=1600、高 600/0.6=1000（非等比）
        let ui = UiScale {
            x: 1600.0 / 800.0,
            y: 1000.0 / 600.0,
        };
        let _ = (arena, tree, root, &mut ow);
        // 直接构站输入：任取一项矩形（UI 单位×分轴）——项文字高度随 y 轴
        let rect = [10.0, 10.0, 210.0, 21.0]; // 100×11px 槽位
        let popup_ov = war3::render::frameui::widgets::OpenPopupOverlay {
            popup_frame: FrameId(0),
            menu_px: rect,
            item_px: vec![rect],
            hover_index: None,
            backdrop_tex: None,
            edge_tex: None,
            corner_px: 0.0,
            highlight_child_color: 0,
            texts: vec!["800x600x32".to_string()],
            item_font_height: 0.011,
            highlight_argb: 0xFFFCD211,
        };
        let got = war3::render::frameui::popup_items::popup_item_text_quads_xy(
            &popup_ov,
            ui,
            1.0,
            &p.face_view(true),
        );
        let exp = expect_item_quads(
            &p,
            "800x600x32",
            rect,
            0.011,
            [1.0; 4],
            ui,
            MarkupVAlign::Middle,
        );
        assert_eq!(got.len(), exp.len());
        for (g, e) in got.iter().zip(&exp) {
            assert_eq!(g.dst, e.dst);
            assert_eq!(g.uv, e.uv);
        }
    }
}
