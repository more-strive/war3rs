//! 字形行格落位消费验收（2026-12-04 选项对齐刀，纯消费零新取证）。
//!
//! 用户回执「选项的子菜单……感觉有些操作和文字没有对齐」。根因两件，证据全在库：
//! - **行格内基线**（根因①，全屏文字偏低 2px〔dfst〕/3px〔FRIZQT〕）：
//!   `FUN_6f0da870`（e0111rj/e217a raw）每字形 quad 的 y 跨整行格
//!   `[y, y+行高]`、GLYPHBITMAPDATA `+0x40×fVar22` 加到四角 **y**；
//!   `FUN_6f0e2b10`（e150a/e128a raw）→`FUN_6f0e2a50`（e150b raw）以
//!   `ascender(+0x1b4) − bitmap_top(+0x68)` 定位图顶、位图行数钳
//!   `min(rows, 格高)`；`FUN_6f0e1200`（e0236a 汇编窗）
//!   `+0x1b4 = round_half_away(ascender/(|descender|+ascender) × 像素高)`
//!   ⇒ 基线＝行格顶＋ascender×(行高/像素高)。E-0224 事实①「首行基线=−行高」
//!   的 y 实为行格底沿；E-0224 事实③「+0x40 加到四角 x＝右承载修正」为轴误读；
//!   E-0150 事实④「atlas 天际线/shelf 放置形」为误读（体为纯算术）。
//! - **文本帧自适应尺寸两条求值路径不同源**（根因②，控件与文字错位）：
//!   E-0315 事实① `CTextFrame::sub[6/7]`＝真实字形度量；旧形出字镜像测值含
//!   +0.75px 余量（经 TOPLEFT←BOTTOMLEFT 锚链逐跳下推）、控件布局求值器走英文
//!   键名估测（zh-CN 下滑条 LEFT←「慢」RIGHT 锚右偏 15.6px、「快」标签压进
//!   滑条）。现两路同取 `render::text_extent_of`（无余量；余量只进折行预算）。
//!
//! 默认段（无门）：`glyph_cell_place_e0150` 逐支表＋不变量、无 face 度量的占位
//! provider 沿用旧形。真档段＝`#[cfg(feature = "fontraster")]` 门内，语料缺失
//! skip-with-reason；真档锚沿 `font_cjk_atlas_e0275`（FRIZQT__/dfst-m3u 字节数＋
//! sha256）。无绝对像素锚纪律：像素位由同一 face 经同一栅格带自洽给出。

use war3::font::metrics::glyph_cell_place_e0150;
use war3::font::MarkupAlign;
use war3::render::frameui::{
    text_markup_quads_e0224_anchored, DrawQuad, GlyphProvider, MarkupVAlign,
};

/// 占位 provider（无 face 度量）。
struct BareProvider;

impl GlyphProvider for BareProvider {
    fn advance(&self, _size: u16, _ch: char) -> Option<f32> {
        Some(7.0)
    }
    fn glyph_quads(&self, _text: &str, _size: u16, _base_rect: [f32; 4]) -> Vec<DrawQuad> {
        Vec::new()
    }
}

/// 记录笔位的 provider（无 face 度量：`cell_baseline` 取缺省＝行格底）。
struct PenRecorder;

thread_local! {
    static PENS: std::cell::RefCell<Vec<[f32; 2]>> = const { std::cell::RefCell::new(Vec::new()) };
}

impl GlyphProvider for PenRecorder {
    fn advance(&self, _size: u16, _ch: char) -> Option<f32> {
        Some(7.0)
    }
    fn glyph_quads(&self, _text: &str, _size: u16, _base_rect: [f32; 4]) -> Vec<DrawQuad> {
        Vec::new()
    }
    fn glyph_quad(
        &self,
        _size: u16,
        _ch: char,
        rect_origin: [f32; 2],
        _color: [f32; 4],
    ) -> Option<DrawQuad> {
        PENS.with(|p| p.borrow_mut().push(rect_origin));
        None
    }
}

/// `FUN_6f0e2a50` 逐支表（入参＝`格高 H, ascender, bitmap_top, 已钳行数`；出参
/// `(A, B)`，位图顶相对行格顶（y-down）＝`A − B`）。数值取 dfst-m3u@13px 实测
/// 域（`+0x1b4`=11、位图 `bitmap_top`∈{10,11,12}、行数∈{11..14}）。
#[test]
fn glyph_cell_place_table() {
    // 常规支：ascender ≥ bitmap_top 且位图不触格底 → A=asc−top、B=0。
    assert_eq!(
        glyph_cell_place_e0150(13, 11, 11, 13),
        (0, 0),
        "「鼠」形 bitmap_top=11 行 13"
    );
    assert_eq!(
        glyph_cell_place_e0150(13, 11, 10, 11),
        (1, 0),
        "bitmap_top=10 行 11 → 顶沿下移 1"
    );
    // 上溢支：bitmap_top > ascender → A=0、B=top−asc（整格上移）。
    assert_eq!(
        glyph_cell_place_e0150(13, 11, 12, 13),
        (0, 1),
        "「确」形 bitmap_top=12 行 13 → 上移 1"
    );
    assert_eq!(
        glyph_cell_place_e0150(13, 11, 12, 13),
        glyph_cell_place_e0150(13, 11, 12, 14.min(13)),
        "「游」形行 14 先钳为 13（FUN_6f0e2b10 先钳后调）"
    );
    // 下钳支：A > H−rows → A'=H−rows、B=A'−A（整格下移补回）。
    assert_eq!(
        glyph_cell_place_e0150(13, 11, 10, 13),
        (0, -1),
        "bitmap_top=10 行 13 → 触底钳"
    );
    assert_eq!(
        glyph_cell_place_e0150(13, 11, 0, 13),
        (0, -11),
        "bitmap_top=0 行 13（位图顶贴基线）"
    );
    // 防御死支（`FUN_6f0e2b10` 先钳后调，H<rows 不可达——体仍返 (0,0)）。
    assert_eq!(
        glyph_cell_place_e0150(13, 11, 12, 14),
        (0, 0),
        "H<rows → (0,0)"
    );
    // 不变量：三支恒有 A − B = ascender − bitmap_top（＝FT 语义、基线在行格顶+ascender）。
    for h in 2u32..=32 {
        for asc in -2i32..=20 {
            for top in -4i32..=20 {
                for rows in 0..=h {
                    let (a, b) = glyph_cell_place_e0150(h, asc, top, rows);
                    assert_eq!(
                        a - b,
                        asc - top,
                        "H={h} asc={asc} top={top} rows={rows} → ({a},{b})"
                    );
                    assert!(
                        a >= 0 && a as u32 + rows <= h,
                        "A 不越格：H={h} ({a},{b}) rows={rows}"
                    );
                }
            }
        }
    }
}

/// 无 face 度量的占位 provider：`cell_baseline` 缺省＝行高（基线在行格底——旧形，
/// 不冒充原版）；anchored 发射的笔位 y＝锚＋i×行高（既有数值面不破）。
#[test]
fn default_cell_baseline_keeps_legacy_pen() {
    let bare = BareProvider;
    assert_eq!(bare.cell_baseline(13, 13.0), 13.0);
    let provider = PenRecorder;
    let rect = [59.0, 156.5, 266.35, 169.5];
    PENS.with(|p| p.borrow_mut().clear());
    let quads = text_markup_quads_e0224_anchored(
        "ab|ncd",
        13,
        0,
        MarkupAlign::Left,
        MarkupVAlign::Middle,
        f32::INFINITY,
        [1.0; 4],
        rect,
        13.0,
        1.0,
        0.0,
        &provider,
    );
    assert!(quads.is_empty(), "占位 provider 无字形 quad");
    let pens = PENS.with(|p| p.borrow().clone());
    // Middle：首行格底 = t+(H−总高)/2+行高 = 163.0；两行笔位逐行 +13。
    assert_eq!(pens.len(), 4, "两行各两字");
    assert!(
        (pens[0][1] - 163.0).abs() < 1e-4,
        "首行笔位=首行格底 {pens:?}"
    );
    assert!((pens[2][1] - pens[0][1] - 13.0).abs() < 1e-4, "行进=行高");
    assert!((pens[0][0] - 59.0).abs() < 1e-4, "左对齐首笔位=帧左沿");
}

// ─────────────────────────
// 真档段（fontraster 门内）
// ─────────────────────────
#[cfg(feature = "fontraster")]
mod common;

#[cfg(feature = "fontraster")]
mod real {
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::path::Path;

    use war3::fdf::cframe::{def_node_from_tree, FrameArena, FrameId};
    use war3::fdf::dfa::Dfa;
    use war3::fdf::layout::LayoutRect;
    use war3::fdf::tree::{Definitions, FrameTree, Node};
    use war3::fdf::value::ValueFaces;
    use war3::font::raster::{FreetypeLibrary, GlyphAtlas, GlyphCache};
    use war3::font::MarkupAlign;
    use war3::loader::installroot::open_install_root_default;
    use war3::menuflow::options_widgets::{OptionsWidgetsState, TextMeasurerHandle};
    use war3::mpq::chain::{ArchiveChain, OpenedFile};
    use war3::mpq::{crypt::CryptTable, Archive};
    use war3::prefs::RuntimePreferences;
    use war3::render::frameui::{
        layout_px_rects_with_widgets, text_markup_quads_e0224_anchored, GlyphProvider,
        MarkupVAlign, WidgetRenderOverlay,
    };
    use war3::render::{
        emit_screen_text_quads, glyph_uv_e0224, owned_text_extent_measurer, text_extent_of,
        AtlasGlyphProvider, TEXT_WRAP_SLACK_PX,
    };

    const INSTALL: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/WarcraftIIIFrozenThrone"
    );
    /// (MPQ 内路径, 字节数, sha256)——`font_cjk_atlas_e0275` 同锚。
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
    const HOST_W: f32 = 800.0;
    const HOST_H: f32 = 600.0;
    /// menuflow 同值（`HOST_W/0.8`）：FDF 相对高×1000=像素。
    const UI_SCALE: f32 = HOST_W / 0.8;

    fn host_rect() -> LayoutRect {
        LayoutRect {
            c: [0.0, 0.0, HOST_H, HOST_W],
        }
    }

    fn hex(bytes: &[u8]) -> String {
        let mut s = String::with_capacity(bytes.len() * 2);
        for b in bytes {
            s.push_str(&format!("{b:02x}"));
        }
        s
    }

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
        let path = Path::new(INSTALL).join("war3.mpq");
        if !path.exists() {
            eprintln!("skip-with-reason: corpus missing: {}", path.display());
            return None;
        }
        let crypt = CryptTable::new();
        let mut arch = Archive::open(&path).unwrap_or_else(|e| panic!("war3.mpq open {e:?}"));
        let mut read = |(inner, len, sha): FontRow| -> Vec<u8> {
            let data = arch
                .read_file(&crypt, inner.as_bytes())
                .unwrap_or_else(|e| panic!("{inner} extract {e:?}"));
            assert_eq!(data.len(), len, "{inner} 解出长度");
            assert_eq!(hex(&crate::common::sha256(&data)), sha, "{inner} SHA-256");
            data
        };
        let frizqt = read(FRIZQT);
        let dfst = read(DFST);
        let lib: &'static FreetypeLibrary =
            Box::leak(Box::new(FreetypeLibrary::init().expect("FT_Init_FreeType")));
        let main: &'static RefCell<GlyphCache<'static>> = Box::leak(Box::new(RefCell::new(
            GlyphCache::new(lib.new_memory_face(frizqt).expect("FRIZQT face")),
        )));
        let cjk: &'static RefCell<GlyphCache<'static>> = Box::leak(Box::new(RefCell::new(
            GlyphCache::new(lib.new_memory_face(dfst).expect("dfst face")),
        )));
        let atlas: &'static RefCell<GlyphAtlas> =
            Box::leak(Box::new(RefCell::new(GlyphAtlas::new(256))));
        Some(Faces { main, cjk, atlas })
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

    /// OptionsMenu 真语料（生效 MPQ 链、FrameDef.toc＋三模板并入、字符串域解析）。
    fn options_corpus() -> Option<(FrameArena, FrameTree, FrameId)> {
        let root_dir = Path::new(INSTALL);
        if !root_dir.is_dir() {
            eprintln!("skip-with-reason: corpus missing");
            return None;
        }
        let gamedir_str = format!("{}\\", root_dir.canonicalize().ok()?.to_string_lossy());
        let mut chain = ArchiveChain::new();
        let opened = open_install_root_default(&gamedir_str, &mut chain).ok()?;
        let gamedir = Path::new(opened.root.base());
        let toc =
            String::from_utf8_lossy(&read_mpq(&mut chain, gamedir, "UI\\FrameDef\\FrameDef.toc"))
                .into_owned();
        let mut paths: Vec<String> = toc.split_whitespace().map(str::to_owned).collect();
        for extra in [
            "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
            "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
            "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
        ] {
            paths.push(extra.to_string());
        }
        let game_dll_bytes = std::fs::read(gamedir.join("Game.dll")).expect("read Game.dll");
        let game_dll = war3::pe::PeImage::parse(&game_dll_bytes).expect("parse Game.dll");
        let dfa = Dfa::from_pe(&game_dll).expect("dfa");
        let vfaces = ValueFaces::from_pe(&game_dll).expect("faces");
        let defs = Definitions::load(paths, |p| {
            Ok::<Vec<u8>, std::io::Error>(read_mpq(&mut chain, gamedir, p))
        })
        .expect("Definitions::load");
        let compiler = defs.compiler().expect("Definitions::compiler");
        let tree = compiler
            .build("OptionsMenu", &dfa, &vfaces)
            .expect("build OptionsMenu");
        let dnode = def_node_from_tree(&tree, tree.root());
        let mut arena = FrameArena::new();
        let root = arena.build_from_defs(&dnode);
        arena.register_child_name("OptionsMenu", root);
        Some((arena, tree, root))
    }

    fn node<'t>(tree: &'t FrameTree, name: &str) -> &'t Node {
        tree.nodes()
            .iter()
            .find(|n| n.name.as_deref() == Some(name))
            .unwrap_or_else(|| panic!("节点 {name}"))
    }

    /// 行格内基线＝ascender×(行高/像素高)：FRIZQT__ 965/−250 → 13px 取 10
    /// （旧 em 比读法 13）；dfst-m3u 860/−140 → 13px 取 11；缩放 2 倍行高同倍。
    #[test]
    fn cell_baseline_is_ascender_times_scale() {
        let Some(f) = faces() else {
            return;
        };
        let p = f.provider();
        let main = p.face_view(false);
        let cjk = p.face_view(true);
        assert_eq!(
            main.cell_baseline(13, 13.0),
            10.0,
            "FRIZQT asc=round(965/1215×13)=10"
        );
        assert_eq!(
            main.cell_baseline(16, 16.0),
            13.0,
            "FRIZQT@16：round(12.71)=13"
        );
        assert_eq!(
            cjk.cell_baseline(13, 13.0),
            11.0,
            "dfst asc=round(860/1000×13)=11"
        );
        assert_eq!(cjk.cell_baseline(15, 15.0), 13.0, "dfst@15：round(12.9)=13");
        assert_eq!(
            cjk.cell_baseline(13, 26.0),
            22.0,
            "行高 2 倍 → ascender×2（fVar22）"
        );
    }

    /// 行数钳：位图行数 > 像素高时槽矩形高与 v 域只覆盖 `min(rows, 像素高)` 行
    /// （`FUN_6f0e2b10` `param_4=min(rows, 格高)`）；行数 ≤ 像素高的字形不变。
    #[test]
    fn slot_rows_clamp_to_cell_height() {
        let Some(f) = faces() else {
            return;
        };
        let p = f.provider();
        let cjk = p.face_view(true);
        let entry = |ch: char| {
            let mut g = f.cjk.borrow_mut();
            let e = g
                .get_or_render(13, ch)
                .unwrap_or_else(|e| panic!("{ch}@13 {e:?}"));
            (e.bearing_x, e.bearing_y, e.width, e.rows)
        };
        let (bx, bt, w, rows) = entry('游');
        assert_eq!(
            (bt, rows),
            (12, 14),
            "dfst「游」@13px：bitmap_top=12、行 14"
        );
        let slot = cjk.glyph_emit_slot(13, '游').expect("槽");
        let shown = rows.min(13);
        assert_eq!(
            slot.dst,
            [
                bx as f32,
                -(bt as f32),
                (bx + w as i32) as f32,
                -(bt as f32) + shown as f32
            ],
            "顶=−bitmap_top、高=钳后行数"
        );
        assert_eq!(shown, 13, "「游」行 14 → 钳 13（超格的底行不进纹理格）");
        let ph = f.atlas.borrow().pages()[0].height as f32;
        let [v_bottom, _u_left, v_top, _u_right] = slot.uv_domains;
        assert!(
            ((v_bottom - v_top) * ph - shown as f32).abs() < 1e-3,
            "v 域跨度=钳后行数"
        );
        // 不越钳的字形：高=位图行数。
        let (bx2, bt2, w2, rows2) = entry('鼠');
        assert!(rows2 <= 13, "「鼠」行数不越格");
        let s2 = cjk.glyph_emit_slot(13, '鼠').expect("槽");
        assert_eq!(
            s2.dst,
            [
                bx2 as f32,
                -(bt2 as f32),
                (bx2 + w2 as i32) as f32,
                -(bt2 as f32) + rows2 as f32
            ]
        );
    }

    /// anchored 发射：笔位（基线）＝行格顶＋ascender——Middle/Top/Bottom 三支；
    /// 上溢字形（bitmap_top > ascender）顶沿高出行格顶。
    #[test]
    fn anchored_pen_is_cell_top_plus_ascender() {
        let Some(f) = faces() else {
            return;
        };
        let p = f.provider();
        let cjk = p.face_view(true);
        let bt_of = |ch: char| {
            f.cjk
                .borrow_mut()
                .get_or_render(13, ch)
                .unwrap_or_else(|e| panic!("{ch}@13 {e:?}"))
                .bearing_y as f32
        };
        assert_eq!(bt_of('鼠'), 11.0, "「鼠」bitmap_top=asc（不越格顶）");
        assert_eq!(bt_of('游'), 12.0, "「游」bitmap_top=asc+1（上溢支）");
        let emit = |ch: &str, valign: MarkupVAlign, rect: [f32; 4]| {
            text_markup_quads_e0224_anchored(
                ch,
                13,
                0,
                MarkupAlign::Left,
                valign,
                f32::INFINITY,
                [1.0; 4],
                rect,
                13.0,
                1.0,
                0.0,
                &cjk,
            )
        };
        let rect = [59.0, 156.5, 266.35, 169.5];
        // Middle（单行块心=矩形心）：行格顶=156.5 → 基线=167.5。
        let m = emit("鼠", MarkupVAlign::Middle, rect);
        assert_eq!(m.len(), 1);
        assert_eq!(m[0].dst[1], 156.5, "顶=基线−bitmap_top=行格顶");
        assert_eq!(m[0].dst[3], 169.5, "行 13 → 底=行格底");
        let t = emit("鼠", MarkupVAlign::Top, rect);
        assert_eq!(t[0].dst[1], 156.5, "Top：行格顶=T");
        let b = emit("鼠", MarkupVAlign::Bottom, [59.0, 140.5, 266.35, 169.5]);
        assert_eq!(b[0].dst[1], 156.5, "Bottom：行格顶=B−行高");
        let u = emit("游", MarkupVAlign::Middle, rect);
        assert_eq!(u[0].dst[1], 155.5, "bitmap_top=12 > asc=11 → 顶=行格顶−1");
        assert_eq!(u[0].dst[3], 168.5, "钳后 13 行");
    }

    /// 文本帧自适应尺寸真测（E-0315 事实①）无余量：宽=不折行行宽、高=行数×行高
    /// （zh-CN 语料：`+0.75` 余量已退到折行预算）。
    #[test]
    fn text_extent_is_exact() {
        let Some(f) = faces() else {
            return;
        };
        let p = f.provider();
        let Some((_arena, tree, _root)) = options_corpus() else {
            return;
        };
        let text_of = |name: &str| node(&tree, name).text.as_ref().map(|t| t.value.clone());
        if text_of("MouseScrollSlowLabel").as_deref() != Some("慢") {
            eprintln!("skip-with-reason: 非 zh-CN 语料（SlowLabel）");
            return;
        }
        assert_eq!(
            text_extent_of(&p, node(&tree, "MouseScrollSlowLabel"), UI_SCALE, 1.0),
            [Some(0.013), Some(0.013)],
            "「慢」@13px：13×13，无余量"
        );
        assert_eq!(
            text_extent_of(&p, node(&tree, "MouseScrollDisableLabel"), UI_SCALE, 1.0),
            [Some(0.078), Some(0.013)],
            "六字标签@13px：78×13"
        );
        assert_eq!(
            text_extent_of(&p, node(&tree, "GameplayOptionsTitle"), UI_SCALE, 1.0),
            [Some(0.075), Some(0.015)],
            "标题五字@15px：75×15"
        );
        assert_eq!(TEXT_WRAP_SLACK_PX, 0.75, "折行预算容差常量（只进预算）");
    }

    /// 两条求值路径同源：控件布局（frameui 求值器＋真测回调，经
    /// `OptionsWidgetsState::build_render_overlay`）与出字镜像
    /// （`emit_screen_text_quads`）对同一帧树给出同一几何——标签行格心＝控件心、
    /// 慢/快标签贴滑条两端、「快」不压滑条（zh-CN 语料）。
    #[test]
    fn options_control_layout_and_text_emission_agree() {
        let Some(f) = faces() else {
            return;
        };
        let Some((mut arena, tree, root)) = options_corpus() else {
            return;
        };
        if node(&tree, "MouseScrollSlowLabel")
            .text
            .as_ref()
            .map(|t| t.value.as_str())
            != Some("慢")
        {
            eprintln!("skip-with-reason: 非 zh-CN 语料（SlowLabel）");
            return;
        }
        let p = f.provider();
        let host = host_rect();
        let measurer: &'static war3::render::frameui::widgets::TextSizeFn<'static> =
            Box::leak(owned_text_extent_measurer(f.provider(), UI_SCALE, 1.0));
        // 控件布局：OptionsWidgetsState 带真测回调 → build_render_overlay → 求值。
        let resolve = |k: &str| k.to_string();
        let mut prefs = RuntimePreferences::new();
        let mut ow = OptionsWidgetsState::assemble(&mut arena, &tree, &mut prefs, &resolve, None);
        // 入场三面板全隐（E-0167② `COptionsMenu::slot55`），显式展开 tab 0 后再测 GameplayPanel 对齐。
        ow.sync_panel_visibility(&mut arena, 0);
        ow.text_measurer = Some(TextMeasurerHandle(measurer));
        let overlay: WidgetRenderOverlay<'static> =
            ow.build_render_overlay(&arena, &tree, root, host, UI_SCALE);
        let rects: HashMap<FrameId, [f32; 4]> =
            layout_px_rects_with_widgets(&arena, &tree, root, host, UI_SCALE, &overlay)
                .into_iter()
                .collect();
        let rect_of = |name: &str| -> [f32; 4] {
            let fid = arena
                .find_child(name)
                .unwrap_or_else(|| panic!("帧 {name}"));
            *rects
                .get(&fid)
                .unwrap_or_else(|| panic!("帧 {name} 矩形未解"))
        };
        // 出字镜像。
        let emit = emit_screen_text_quads(&arena, &tree, root, host, UI_SCALE, 1.0, &p, None, None);
        assert!(emit.quads.len() > 100, "屏出字非空");
        // 标签行格心由字形 quad 反解：基线=dst 顶+bitmap_top（主/影两份差 1px，取
        // 较小者=主）；行格心=基线−ascender+行高/2。
        let face = p.face_view(true);
        let mut uv_char: HashMap<Vec<u32>, (char, u16)> = HashMap::new();
        let key = |uv: [f32; 4]| -> Vec<u32> { uv.iter().map(|v| v.to_bits()).collect() };
        for n in tree.nodes() {
            let Some(text) = n.text.as_ref().map(|t| t.value.clone()) else {
                continue;
            };
            for size in [13u16, 15] {
                for ch in text.chars() {
                    if let Some(slot) = face.glyph_emit_slot(size, ch) {
                        uv_char.insert(key(glyph_uv_e0224(slot.uv_domains)), (ch, size));
                    }
                }
            }
        }
        let cell_centre = |name: &str| -> f32 {
            let r = rect_of(name);
            let mut cents = Vec::new();
            for q in &emit.quads {
                if q.dst[0] >= r[0] - 3.0
                    && q.dst[2] <= r[2] + 3.0
                    && q.dst[1] >= r[1] - 6.0
                    && q.dst[3] <= r[3] + 6.0
                {
                    if let Some(&(ch, size)) = uv_char.get(&key(q.uv)) {
                        let bt = f
                            .cjk
                            .borrow_mut()
                            .get_or_render(size, ch)
                            .unwrap_or_else(|e| panic!("{ch}@{size} {e:?}"))
                            .bearing_y as f32;
                        cents.push(
                            q.dst[1] + bt - face.cell_baseline(size, size as f32)
                                + size as f32 * 0.5,
                        );
                    }
                }
            }
            assert!(!cents.is_empty(), "{name} 有出字");
            // 主/影两份各取最小（影=+1px），两份自洽差恰 1px。
            cents.sort_by(|a, b| a.total_cmp(b));
            let main = cents[0];
            assert!(
                cents
                    .iter()
                    .all(|c| (c - main - 1.0).abs() < 1e-3 || (c - main).abs() < 1e-3),
                "{name} 影偏 1px 自洽 {cents:?}"
            );
            main
        };
        // 复选框标签：行格心＝复选框心（FDF `SetPoint LEFT, <CheckBox>, RIGHT`）。
        for (label, checkbox) in [
            ("MouseScrollDisableLabel", "MouseScrollDisableCheckBox"),
            ("TooltipsLabel", "TooltipsCheckBox"),
            ("AutosaveReplayLabel", "AutosaveReplayCheckBox"),
        ] {
            let cb = rect_of(checkbox);
            let want = (cb[1] + cb[3]) * 0.5;
            let got = cell_centre(label);
            assert!(
                (got - want).abs() < 1e-3,
                "{label} 行格心 {got} ≠ {checkbox} 心 {want}"
            );
        }
        // 滑条：LEFT←「慢」RIGHT+0.01；「快」LEFT←滑条 RIGHT+0.01。
        for (slow, slider, fast) in [
            (
                "MouseScrollSlowLabel",
                "MouseScrollSlider",
                "MouseScrollFastLabel",
            ),
            (
                "KeyScrollSlowLabel",
                "KeyScrollSlider",
                "KeyScrollFastLabel",
            ),
        ] {
            let sr = rect_of(slider);
            let sl = rect_of(slow);
            let fa = rect_of(fast);
            assert!(
                (sr[0] - (sl[2] + 10.0)).abs() < 1e-3,
                "{slider} 左 {:?} ≠ {slow} 右+10 ({})",
                sr,
                sl[2]
            );
            assert!(
                (fa[0] - (sr[2] + 10.0)).abs() < 1e-3,
                "{fast} 左 {:?} ≠ {slider} 右+10 ({})",
                fa,
                sr[2]
            );
            assert!(fa[0] >= sr[2], "{fast} 不压 {slider}");
            // 「快」「慢」标签行格心＝各自帧心（锚链不再被余量逐跳下推）。
            for name in [slow, fast] {
                let r = rect_of(name);
                let want = (r[1] + r[3]) * 0.5;
                let got = cell_centre(name);
                assert!(
                    (got - want).abs() < 1e-3,
                    "{name} 行格心 {got} ≠ 帧心 {want}"
                );
            }
        }
    }
}
