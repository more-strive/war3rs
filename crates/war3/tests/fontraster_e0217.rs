//! E-0217 栅格消费接口验收（fontraster 门）：真档链 war3.mpq → `Fonts\FRIZQT__.TTF`
//! → FreeType face → GlyphCache 像素锚 + 行布局器（断行/对齐三态）。
//!
//! 期望值来源：docs/evidence/e0217.md + evidence/summaries/e0217-glyphtail.txt
//! （缓存键=(size<<16)|char/命中 advance float/对齐 this+0x68 三态/断行 FUN_6f0d6e10）、
//! docs/evidence/e0150.md（FreeType 2 身份+FT_Select_Charmap(UNICODE) 装载序+
//! 度量三件）、docs/evidence/e0105.md（FRIZQT__.TTF 真档锚——双实现互证值）。
//! 语料缺失 = 显式 skip-with-reason（p1_menu_chain 模式：eprintln 后返回，不红）；
//! 在档则动前核内容锚（长度+SHA-256 对合 E-0105/E-0040）。
//!
//! 像素锚纪律：栅格位图逐像素随 FreeType 版本变（Cargo.toml 钉 freetype =0.7.2 /
//! sys 0.20.1 源码编 FT 2.13.2）；锚常量注明 (size, char)，双跑（两个独立
//! Library+face+cache 实例）同值方为有效锚。

mod common;

use common::sha256;
use std::path::Path;
use war3::font::raster::{glyph_cache_key, Align, FreetypeLibrary, GlyphCache};
use war3::mpq::{crypt::CryptTable, Archive};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// `Fonts\FRIZQT__.TTF` 真档锚（E-0105 双实现互证值；fonts_extract_from_war3_mpq
/// 同源）。FRIZQT 为引擎硬编码回退字体（E-0096 终裁①），真档链取它。
const FRIZQT_LEN: usize = 62_316;
const FRIZQT_SHA256: &str = "8f798feb09a0e9dc97daf0a54b52a9a1a7b4cf7103fcb2aa1566ab36ac4dc41c";

/// 像素锚（双跑同值后钉入）：(size, char, 位图 SHA-256)。
/// FreeType 2.13.2（freetype-sys 0.20.1 源码编）/FT_LOAD_RENDER 默认旗标。
const PIXEL_ANCHORS: [(u16, char, &str); 3] = [
    (
        16,
        'W',
        "0dae550123a54890587354753c40ad5711942c6431c2b47638ebb6844d514104",
    ),
    (
        16,
        '3',
        "578d4a1a5c67db4003a3682179bef0ed4d2d4059b3a3da0328861a6dd167924b",
    ),
    (
        24,
        'a',
        "127563f825c52a6885f2c5629558835a22efb0a900c05bdc49b921b82e79a215",
    ),
];

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 真档链语料门：war3.mpq 在档则抽 FRIZQT__.TTF 并核锚；缺失显式 skip。
fn frizqt_from_mpq() -> Option<Vec<u8>> {
    let path = Path::new(INSTALL).join("war3.mpq");
    if !path.exists() {
        eprintln!("SKIP: corpus missing: {}", path.display());
        return None;
    }
    let crypt = CryptTable::new();
    let mut arch = match Archive::open(&path) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("SKIP: war3.mpq open failed: {e}");
            return None;
        }
    };
    let data = match arch.read_file(&crypt, b"Fonts\\FRIZQT__.TTF") {
        Ok(d) => d,
        Err(e) => {
            eprintln!("SKIP: Fonts\\FRIZQT__.TTF extract failed: {e}");
            return None;
        }
    };
    assert_eq!(data.len(), FRIZQT_LEN, "FRIZQT__.TTF 解出长度（E-0105 锚）");
    assert_eq!(
        hex(&sha256(&data)),
        FRIZQT_SHA256,
        "FRIZQT__.TTF SHA-256（E-0105 双实现互证值）"
    );
    Some(data)
}

/// 独立缓存实例（双跑锚用：每次全新 Library→face→cache）。
fn fresh_cache(ttf: &[u8]) -> GlyphCache<'static> {
    // 生命周期注记：'static 仅表观——返回值的库存活期被装箱逃逸延长，与测试等宽。
    let lib = Box::leak(Box::new(FreetypeLibrary::init().expect("FT_Init_FreeType")));
    let face = lib
        .new_memory_face(ttf.to_vec())
        .expect("FT_New_Memory_Face + FT_Select_Charmap(UNICODE)");
    GlyphCache::new(face)
}

/// E-0217 键形（无语料依赖）：(size<<16)|char，u32 打包；对齐三态判别值 0/1/2。
#[test]
fn cache_key_and_align_discriminants_match_e0217() {
    assert_eq!(glyph_cache_key(0x1234, 'A'), 0x1234_0041);
    assert_eq!(glyph_cache_key(0, '\0'), 0);
    assert_eq!(glyph_cache_key(u16::MAX, char::MAX), u32::MAX);
    // this+0x68 三态（0=左/1=中/2=右）。
    assert_eq!(Align::Left as u32, 0);
    assert_eq!(Align::Center as u32, 1);
    assert_eq!(Align::Right as u32, 2);
    // 对齐支：左 0/中 −宽×0.5/右 −宽（E-0217 事实②）。
    assert_eq!(Align::Left.start_x(100.0), 0.0);
    assert_eq!(Align::Center.start_x(100.0), -50.0);
    assert_eq!(Align::Right.start_x(100.0), -100.0);
}

/// 真档链渲染 + 缓存命中稳定性（E-0217 事实③：命中返 advance=float 不重栅格）。
#[test]
fn glyph_render_and_cache_hit_stability() {
    let ttf = match frizqt_from_mpq() {
        Some(d) => d,
        None => return,
    };
    let mut cache = fresh_cache(&ttf);

    for ch in "Warcraft III 0123456789".chars() {
        let entry = cache.get_or_render(16, ch).expect("size 16 渲染");
        assert!(
            entry.advance > 0.0,
            "char {ch:?} advance 应为正（advance=26.6 定点 ×1/64）"
        );
    }
    // 可见字形位图非空；空格无轮廓（FT 空白字形）。
    for ch in ['W', 'a', 'r', '3'] {
        let entry = cache.get_or_render(16, ch).expect("渲染");
        assert!(entry.rows > 0 && entry.width > 0, "char {ch:?} 位图非空");
        assert_eq!(entry.bitmap.len(), (entry.rows * entry.width) as usize);
    }
    let space = cache.get_or_render(16, ' ').expect("空格渲染");
    assert!(space.advance > 0.0, "空格 advance 为正");
    assert_eq!(
        space.bitmap.len(),
        0,
        "空格无轮廓（FT 空白字形 rows/width=0）"
    );

    // 命中路径：同键再取 advance 稳定、条目数不增、hits/misses 对账。
    let before = cache.len();
    let first = cache.get_or_render(16, 'W').expect("首取").clone();
    let second = cache.get_or_render(16, 'W').expect("再取").clone();
    assert_eq!(first, second, "命中条目与首取逐字段相等（advance 稳定）");
    assert_eq!(cache.len(), before, "命中不新增条目");
    assert_eq!(cache.misses(), before as u64, "每条目恰一次 miss");
    assert!(cache.hits() >= 1, "命中计数增长");

    // E-0150 事实③：度量三件在档直读（em 非零）。
    let metrics = cache.face().metrics();
    assert!(metrics.units_per_em > 0, "units_per_em 非零（FRIZQT TTF）");
}

/// 像素锚（size/char 注明）：两个独立实例双跑同值 + 与钉入常量对合。
#[test]
fn pixel_anchors_double_run() {
    let ttf = match frizqt_from_mpq() {
        Some(d) => d,
        None => return,
    };
    let mut run1 = fresh_cache(&ttf);
    let mut run2 = fresh_cache(&ttf);
    for (size, ch, pinned) in PIXEL_ANCHORS {
        let e1 = run1.get_or_render(size, ch).expect("run1 渲染");
        let e2 = run2.get_or_render(size, ch).expect("run2 渲染");
        assert_eq!(
            e1.bitmap, e2.bitmap,
            "双跑位图逐字节同值（size={size} char={ch:?}）"
        );
        assert_eq!(e1.advance, e2.advance, "双跑 advance 同值");
        let h1 = hex(&sha256(&e1.bitmap));
        assert_eq!(
            h1, pinned,
            "位图 SHA-256 锚（size={size} char={ch:?}，FT 2.13.2/FT_LOAD_RENDER）"
        );
    }
}

/// 行布局器（FUN_6f0d7e30 子集）：笔位累计/对齐三态/最大宽断行。
#[test]
fn layout_line_alignment_and_break() {
    let ttf = match frizqt_from_mpq() {
        Some(d) => d,
        None => return,
    };
    let mut cache = fresh_cache(&ttf);
    let text = "Warcraft III";
    let full = cache
        .layout_line(text, 16, f32::INFINITY, Align::Left)
        .expect("整行布局");
    assert!(!full.broke, "无限宽不断行");
    assert_eq!(full.consumed_bytes, text.len());
    assert_eq!(full.quads.len(), text.chars().count());
    assert_eq!(full.start_x, 0.0, "左对齐起点 0");

    // 笔位=前序 advance 累计；行宽=末笔位+末 advance；rect_x=笔位+左轴承。
    let mut pen = 0.0f32;
    for q in &full.quads {
        assert!((q.x - pen).abs() < 1e-4, "笔位累计（{}）", q.ch);
        pen += q.advance;
    }
    assert!((full.width - pen).abs() < 1e-4, "行宽=advance 累计");

    // 对齐三态：中 −宽×0.5 / 右 −宽（this+0x68 证据形）。
    let center = cache
        .layout_line(text, 16, f32::INFINITY, Align::Center)
        .expect("中");
    let right = cache
        .layout_line(text, 16, f32::INFINITY, Align::Right)
        .expect("右");
    assert!(
        (center.start_x - (-full.width * 0.5)).abs() < 1e-4,
        "中=宽×0.5 取负"
    );
    assert!((right.start_x - (-full.width)).abs() < 1e-4, "右=−宽");
    assert_eq!(center.quads, full.quads, "对齐不改 quad 序（仅行起点偏移）");

    // 最大宽断行（FUN_6f0d6e10 形·贪心首超断）：半宽处断，首行不超界。
    let half = full.width * 0.5;
    let line1 = cache
        .layout_line(text, 16, half, Align::Left)
        .expect("断行布局");
    assert!(line1.broke, "半宽必断");
    assert!(line1.consumed_bytes < text.len(), "余文留存");
    assert!(
        line1.width <= half + 1e-4,
        "首行宽 {} 不超半宽 {}",
        line1.width,
        half
    );
    assert!(!line1.quads.is_empty(), "至少放置一个字符");
    // 余文续行可再布局（消费方多行驱动面）。
    let rest = &text[line1.consumed_bytes..];
    let line2 = cache
        .layout_line(rest, 16, f32::INFINITY, Align::Left)
        .expect("续行");
    assert!(!line2.quads.is_empty());
    assert_eq!(line2.consumed_bytes, rest.len(), "余文整行入布局");
}
