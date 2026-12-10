//! E-0275「基准裁决注记（2026-11-19 用户令『跟随本机实测行为』）」CJK 接管的**像素面**验收——用户 2026-11-28
//! 回执「中文文字还是方块」（菜单 M2 窗追刀⑤；纯消费零 REA job）。`#[cfg(feature = "fontraster")]` 门内
//! （循 `font_atlas_e0224` 真档段先例）。
//!
//! 契约：接管帧的中文字形以 dfst face 出字——`AtlasGlyphProvider` 双 face 共享图集（字形键 bit31 面 tagging）＋
//! [`FaceView`](war3::render::AtlasGlyphProvider::face_view) 帧级路由 ⇒ 接管槽的**像素**与度量同取自 dfst。
//!
//! 缺陷（本套件先红后绿）：`AtlasGlyphProvider::slot_of` 的图集 miss 支曾用主 face（FRIZQT）缓存打包、且只按不带面
//! 标记的键登记放置——汉字取到 FRIZQT 的缺字字形（方块），带标记键永不命中。在档验收（`game_client_menu::
//! menu_cjk_font_takeover`）只断言日志计数（度量面），不触像素。
//!
//! 真档锚（皆在 war3.mpq）：`Fonts\FRIZQT__.TTF`（E-0105：62,316B、sha256 `8f798feb…`）、`Fonts\dfst-m3u.ttf`
//! （E-0040／E-0275①：6,221,576B、sha256 `da03874d…`）。语料缺席=skip-with-reason 早退；语料在场时开档／提取／
//! 哈希不符硬红。预期值＝同一 face 经同一栅格带产出的位图（自洽锚，无绝对像素锚）。

#![cfg(feature = "fontraster")]

mod common;

use std::cell::RefCell;
use std::path::Path;

use war3::font::raster::{FreetypeLibrary, GlyphAtlas, GlyphCache};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::{glyph_cache_key, AtlasGlyphProvider, GlyphEmitSlot, GlyphProvider};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
/// (MPQ 内路径, 字节数, sha256)。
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
const PAGE: u32 = 256;
/// 共享图集的面标记（CJK 键 bit31）。
const CJK_BIT: u32 = 1 << 31;

type SharedCache = &'static RefCell<GlyphCache<'static>>;

/// 独立运行期：主 face（FRIZQT）＋CJK face（dfst）＋共享图集＋provider（页基 0）。
struct Runtime {
    main: SharedCache,
    cjk: SharedCache,
    atlas: &'static RefCell<GlyphAtlas>,
    provider: AtlasGlyphProvider<'static>,
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 真档装载（只有 MPQ 缺席才 skip）。
fn runtime() -> Option<Runtime> {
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
        assert_eq!(hex(&common::sha256(&data)), sha, "{inner} SHA-256");
        data
    };
    let frizqt = read(FRIZQT);
    let dfst = read(DFST);
    let lib: &'static FreetypeLibrary =
        Box::leak(Box::new(FreetypeLibrary::init().expect("FT_Init_FreeType")));
    let main: SharedCache = Box::leak(Box::new(RefCell::new(GlyphCache::new(
        lib.new_memory_face(frizqt.to_vec()).expect("FRIZQT face"),
    ))));
    let cjk: SharedCache = Box::leak(Box::new(RefCell::new(GlyphCache::new(
        lib.new_memory_face(dfst.to_vec()).expect("dfst face"),
    ))));
    let atlas: &'static RefCell<GlyphAtlas> =
        Box::leak(Box::new(RefCell::new(GlyphAtlas::new(PAGE))));
    let provider = AtlasGlyphProvider::new(main, atlas, 0)
        .with_cjk_cache(cjk)
        .with_font_file(FRIZQT.0);
    Some(Runtime {
        main,
        cjk,
        atlas,
        provider,
    })
}

/// 某 face 经栅格带产出的位图：(宽, 行数, 像素)。
fn bitmap(cache: SharedCache, size: u16, ch: char) -> (u32, u32, Vec<u8>) {
    let mut guard = cache.borrow_mut();
    let e = guard
        .get_or_render(size, ch)
        .unwrap_or_else(|e| panic!("{ch}@{size} 栅格 {e:?}"));
    (e.width, e.rows, e.bitmap.clone())
}

/// 经 provider 发射槽并取出图集该子矩形的像素（R 通道＝coverage）：
/// (槽, 像素行主序, (宽, 高))。
fn slot_pixels(
    rt: &Runtime,
    size: u16,
    ch: char,
    cjk: bool,
) -> (GlyphEmitSlot, Vec<u8>, (u32, u32)) {
    let slot = rt
        .provider
        .face_view(cjk)
        .glyph_emit_slot(size, ch)
        .unwrap_or_else(|| panic!("{ch}@{size} cjk={cjk} 槽"));
    // 四域原生序 [v_bottom, u_left, v_top, u_right]。
    let [v_bottom, u_left, v_top, u_right] = slot.uv_domains;
    let atlas = rt.atlas.borrow();
    let page = &atlas.pages()[slot.texture as usize];
    let x0 = (u_left * page.width as f32).round() as u32;
    let x1 = (u_right * page.width as f32).round() as u32;
    let y0 = (v_top * page.height as f32).round() as u32;
    let y1 = (v_bottom * page.height as f32).round() as u32;
    let mut pixels = Vec::with_capacity(((x1 - x0) * (y1 - y0)) as usize);
    for y in y0..y1 {
        for x in x0..x1 {
            pixels.push(page.pixels[((y * page.width + x) * 4) as usize]);
        }
    }
    (slot, pixels, (x1 - x0, y1 - y0))
}

/// 契约主项：CJK 路由槽的图集像素逐像素＝dfst 位图、≠FRIZQT 对同字的位图；槽 dst＝dfst 度量。
#[test]
fn cjk_slot_pixels_come_from_dfst_face() {
    let Some(rt) = runtime() else {
        return;
    };
    let size = 16u16;
    // 「单人模式」＝装配探针串（assemble.rs CJK-FACE 行）。
    for ch in ['单', '人', '模', '式'] {
        let dfst = bitmap(rt.cjk, size, ch);
        // **E-0217⑦ 勘正（2026-12-10 FONT-W）**：FRIZQT 对汉字=装载失败
        // （charmap 索引 0，无 .notdef 方块）——旧「≠FRIZQT 缺字方块」对照的
        // 前提已被定谳取消，改为缺字断言＋dfst 位图非空承载判别。
        assert!(
            matches!(
                rt.main.borrow_mut().get_or_render(size, ch),
                Err(war3::font::raster::RasterError::MissingGlyph(_))
            ),
            "FRIZQT {ch}＝缺字装载失败（E-0217⑦）"
        );
        assert!(dfst.2.iter().any(|&v| v > 0), "dfst {ch} 位图非空");
        let (slot, pixels, rect) = slot_pixels(&rt, size, ch, true);
        // 行数钳（`FUN_6f0e2b10` e150a raw：位图行数 > 格高（＝像素高）时槽只
        // 留 `min(rows, 格高)` 行——`param_4 = in_EDX < rows ? in_EDX : rows`；
        // 2026-12-04 选项对齐刀消费）。像素取位图前「钳后行数」行。
        let shown = dfst.1.min(u32::from(size));
        assert_eq!(
            rect,
            (dfst.0, shown),
            "{ch}：CJK 槽像素矩形尺寸＝dfst 位图尺寸（行数钳 min(rows, 格高)）"
        );
        assert_eq!(
            pixels,
            dfst.2[..(dfst.0 * shown) as usize],
            "{ch}：CJK 槽图集像素＝dfst 位图（钳后行）"
        );
        // （旧「≠FRIZQT 缺字方块」对照＝E-0217⑦ 定谳后取消：FRIZQT 对汉字
        // 装载失败无位图可对照，见本测前段缺字断言。）
        // dst＝dfst 度量（轴承／宽／钳后高，基线系）。
        let (bearing_x, bearing_y) = {
            let mut guard = rt.cjk.borrow_mut();
            let e = guard.get_or_render(size, ch).expect("dfst 条目");
            (e.bearing_x as f32, e.bearing_y as f32)
        };
        assert_eq!(
            slot.dst,
            [
                bearing_x,
                -bearing_y,
                bearing_x + dfst.0 as f32,
                -bearing_y + shown as f32,
            ],
            "{ch}：dst＝dfst 轴承／尺寸"
        );
    }
}

/// 带面标记的键有放置记录；再查＝同槽、不重打包、不重栅格；主 face 对同 (size, 字) 的槽不变（＝FRIZQT 位图），
/// 两 face 的放置记录不同。
#[test]
fn cjk_placement_is_tagged_and_cached() {
    let Some(rt) = runtime() else {
        return;
    };
    let (slot1, _, _) = slot_pixels(&rt, 16, '单', true);
    let key_cjk = glyph_cache_key(16, '单') | CJK_BIT;
    let key_main = glyph_cache_key(16, '单');
    let p_cjk = rt
        .atlas
        .borrow()
        .placement(key_cjk)
        .expect("带面标记的键有放置记录");
    let len0 = rt.atlas.borrow().len();
    let misses0 = (rt.main.borrow().misses(), rt.cjk.borrow().misses());
    let (slot2, _, _) = slot_pixels(&rt, 16, '单', true);
    assert_eq!(slot2, slot1, "再查＝同槽");
    assert_eq!(rt.atlas.borrow().len(), len0, "命中不重打包");
    assert_eq!(
        (rt.main.borrow().misses(), rt.cjk.borrow().misses()),
        misses0,
        "命中不重栅格（两 face 的 miss 计数皆不增）"
    );
    // **E-0217⑦ 勘正（2026-12-10 FONT-W）**：主 face（FRIZQT）对汉字=缺字
    // （charmap 索引 0）——非 CJK 路由对同字无槽无放置（缺字在发射层完全
    // 消失＝定谳）；放置键判别保留 CJK 支。
    assert!(
        matches!(
            rt.main.borrow_mut().get_or_render(16, '单'),
            Err(war3::font::raster::RasterError::MissingGlyph(_))
        ),
        "FRIZQT '单'＝缺字装载失败（E-0217⑦）"
    );
    assert!(
        rt.provider
            .face_view(false)
            .glyph_emit_slot(16, '单')
            .is_none(),
        "主 face 缺字无槽（非 CJK 路由对汉字零承载）"
    );
    assert!(
        rt.atlas.borrow().placement(key_main).is_none(),
        "主 face 缺字键无放置记录"
    );
}

/// 两 face 对同一 ASCII 字各自成槽，像素各同其 face 的位图。
#[test]
fn ascii_glyphs_form_slots_per_face() {
    let Some(rt) = runtime() else {
        return;
    };
    for ch in ['A', '7'] {
        let (_, pixels_cjk, _) = slot_pixels(&rt, 16, ch, true);
        let (_, pixels_main, _) = slot_pixels(&rt, 16, ch, false);
        assert_eq!(
            pixels_cjk,
            bitmap(rt.cjk, 16, ch).2,
            "{ch}：CJK face 槽＝dfst 位图"
        );
        assert_eq!(
            pixels_main,
            bitmap(rt.main, 16, ch).2,
            "{ch}：主 face 槽＝FRIZQT 位图"
        );
    }
}
