//! E-0234⑦ kerning 对差值消费验收（2026-11-15 kern 刀，纯消费零新 E-ID）。
//!
//! 证据（全部既有在库+本刀字节直读）：
//! - **E-0234 事实⑦**（FUN_6f0d8370 体，e0234b raw）：`DAT_6f95d6a0` 三槽
//!   线性探查、条目 {key1,key2,value} stride 3 dword，命中返 value float、
//!   三槽皆 miss 返 0.0。
//! - **表字节直读**（`evidence/parsers/probe_e0234_kerntable.py` 11/11 双跑
//!   同哈希）：三条目 = `'1'/'1'`、`'1'/'l'`、`'l'/'1'` → 1.0（Game.dll
//!   `.rdata` VA 0x6f95d6a0→文件偏移 0x95caa0，36 字节，sha256 基线
//!   `e04d1716…d0c3a`）。
//! - **pair 语义**（调用站 0x6f0d7827 字节级 `mov ecx,esi`=前字/
//!   `mov edx,[ebp+0xc]`=当前字；caller FUN_6f0da870 发射循环
//!   `6f0d76d0(local_38,local_50)`+循环尾 `local_38=local_50`——e217a raw
//!   在库）：kern 计入**当前**字形（发射 quad 前 pen += advance(前字)+
//!   kern(前字,当前字)）；色码/复位 token 不更新前字（赋值仅字形分支尾）；
//!   行首字形无 kern（每行独立执行）。
//!
//! 分档：①②③无门纯逻辑（render 门=frameui 发射面）；④真档
//! `#[cfg(feature = "fontraster")]` 门内（FRIZQT 语料缺失显式
//! skip-with-reason；无绝对像素锚——关系量断言）。

use war3::font::{
    apply_row_kern_e0234, kern_pair_e0234, markup_walk, MarkupAlign, MarkupRow, MarkupRowChar,
    KERN_PAIR_TABLE_E0234,
};

#[cfg(feature = "fontraster")]
mod common;

const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

fn row_char(ch: char, x: f32, advance: f32) -> MarkupRowChar {
    MarkupRowChar {
        ch,
        color: WHITE,
        x,
        advance,
    }
}

/// 走查收集（kern 后处理施加前的原始行）。
fn walk_rows(text: &str) -> Vec<MarkupRow> {
    let mut rows = Vec::new();
    {
        let mut advance_of = |_ch: char| 1.0f32;
        let mut on_row = |row: &MarkupRow| rows.push(row.clone());
        markup_walk(text, 0, WHITE, f32::INFINITY, &mut advance_of, &mut on_row);
    }
    rows
}

// ─────────────────────────
// ① 表锚+查表语义（FUN_6f0d8370 转录面）
// ─────────────────────────

/// 表内容=数字 '1'/小写 'l' 相邻对 +1.0（DAT_6f95d6a0 直读字节对合；
/// 表值全 1.0、恰三槽=线性探查上界）。
#[test]
fn kern_table_contents_anchor() {
    assert_eq!(
        KERN_PAIR_TABLE_E0234,
        [
            (0x31, 0x31, 1.0), // '1','1'
            (0x31, 0x6c, 1.0), // '1','l'
            (0x6c, 0x31, 1.0), // 'l','1'
        ]
    );
}

/// 命中/未命中语义（含大小写敏感：'L'=0x4c/'I'=0x49 非表键）。
#[test]
fn kern_pair_lookup_semantics() {
    assert_eq!(kern_pair_e0234('1', '1'), 1.0);
    assert_eq!(kern_pair_e0234('1', 'l'), 1.0);
    assert_eq!(kern_pair_e0234('l', '1'), 1.0);
    // miss 面：对称缺口 'l','l'；前/后字皆非 '1'/'l'；大小写不入表。
    assert_eq!(kern_pair_e0234('l', 'l'), 0.0);
    assert_eq!(kern_pair_e0234('A', '1'), 0.0);
    assert_eq!(kern_pair_e0234('1', 'A'), 0.0);
    assert_eq!(kern_pair_e0234('1', 'L'), 0.0, "'L'(0x4c)≠'l'(0x6c)");
    assert_eq!(kern_pair_e0234('L', '1'), 0.0);
    assert_eq!(kern_pair_e0234('1', 'I'), 0.0, "'I'(0x49) 形近不入表");
    assert_eq!(kern_pair_e0234('a', 'b'), 0.0);
}

// ─────────────────────────
// ② 行施加等价形（笔位序：kern 计入当前字形、行首无 kern）
// ─────────────────────────

/// "l1l"（adv 恒 2）：x=[0,2,4]→kern 后 [0,3,6]（c2+=kern('l','1')=1、
/// c3+=累计 2）、行宽 6→8。
#[test]
fn row_kern_positions_cumulative() {
    let mut chars = vec![
        row_char('l', 0.0, 2.0),
        row_char('1', 2.0, 2.0),
        row_char('l', 4.0, 2.0),
    ];
    let mut width = 6.0;
    apply_row_kern_e0234(&mut chars, &mut width);
    let xs: Vec<f32> = chars.iter().map(|c| c.x).collect();
    assert_eq!(xs, vec![0.0, 3.0, 6.0], "kern 计入当前字形（累计位移）");
    assert_eq!(width, 8.0, "行宽=尾 kern 累计增量");
}

/// 非 '1'/'l' 相邻对零差；行首字形恒不位移。
#[test]
fn row_kern_zero_diff_and_row_start() {
    let mut chars = vec![
        row_char('1', 0.0, 1.0),
        row_char('m', 1.0, 1.0),
        row_char('l', 2.0, 1.0),
    ];
    let mut width = 3.0;
    apply_row_kern_e0234(&mut chars, &mut width);
    let xs: Vec<f32> = chars.iter().map(|c| c.x).collect();
    assert_eq!(xs, vec![0.0, 1.0, 2.0], "非表对零位移");
    assert_eq!(width, 3.0);
    // 单字符/空行：无 pair 面。
    let mut one = vec![row_char('1', 0.0, 1.0)];
    let mut w = 1.0;
    apply_row_kern_e0234(&mut one, &mut w);
    assert_eq!((one[0].x, w), (0.0, 1.0));
    let mut none: Vec<MarkupRowChar> = Vec::new();
    let mut w0 = 0.0;
    apply_row_kern_e0234(&mut none, &mut w0);
    assert_eq!(w0, 0.0);
}

/// 色码 token 不更新前字（`local_38=local_50` 仅字形分支尾）：`|c…1|r1`
/// 发射字形 '1','1' 相邻——kern 照常计入第二字形。
#[test]
fn row_kern_pairs_over_emitted_chars_only() {
    let rows = walk_rows("|cffff00001|r1");
    assert_eq!(rows.len(), 1);
    let mut chars = rows[0].chars.clone();
    let mut width = rows[0].width;
    let pre: Vec<(char, f32)> = chars.iter().map(|c| (c.ch, c.x)).collect();
    assert_eq!(pre, vec![('1', 0.0), ('1', 1.0)], "走查原始行（无 kern）");
    apply_row_kern_e0234(&mut chars, &mut width);
    assert_eq!(chars[1].x, 2.0, "跨色码相邻发射对 kern 计入当前字形");
    assert_eq!(width, 3.0);
}

// ─────────────────────────
// ③ 发射面端到端（frameui 两发射消费方同值）
// ─────────────────────────

mod emit {
    use super::*;
    use war3::render::frameui::{
        text_markup_quads, text_markup_quads_e0224, DrawQuad, GlyphProvider, NoGlyphs,
    };

    /// 假 provider：advance 恒 1.0、quad=rect_origin 起 1×1（发射面形状）。
    struct FakeGlyphs;

    impl GlyphProvider for FakeGlyphs {
        fn advance(&self, _size: u16, _ch: char) -> Option<f32> {
            Some(1.0)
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
                texture: 0,
                color,
                frame_alpha: 1.0,
                z: None,
            })
        }
    }

    /// "1l"：第二字形位=adv('1')+kern('1','l')=2；对照 "1m" 位=1（非表对
    /// 零差）——E-0224 等价形缺省接线（text_markup_quads_e0224）。
    #[test]
    fn e0224_face_kern_shifts_second_glyph() {
        let quads = text_markup_quads_e0224(
            "1l",
            16,
            0,
            MarkupAlign::Left,
            f32::INFINITY,
            WHITE,
            [0.0, 0.0],
            16.0,
            1.0,
            &FakeGlyphs,
        );
        assert_eq!(quads.len(), 2);
        assert_eq!(quads[0].dst[0], 0.0, "行首字形无 kern");
        assert_eq!(quads[1].dst[0], 2.0, "kern('1','l')=1 计入当前字形");

        let plain = text_markup_quads_e0224(
            "1m",
            16,
            0,
            MarkupAlign::Left,
            f32::INFINITY,
            WHITE,
            [0.0, 0.0],
            16.0,
            1.0,
            &FakeGlyphs,
        );
        assert_eq!(plain[1].dst[0], 1.0, "非表对零差（回归面）");
    }

    /// 兼容面 text_markup_quads 同 kern 语义（两发射消费方一致；行宽增量
    /// 进对齐：Center 起点按 kern 后行宽取半）。
    #[test]
    fn legacy_face_kern_consistent() {
        let quads = text_markup_quads(
            "1l",
            16,
            0,
            MarkupAlign::Left,
            f32::INFINITY,
            WHITE,
            [0.0, 0.0],
            16.0,
            &FakeGlyphs,
        );
        assert_eq!(quads.len(), 2);
        assert_eq!(quads[1].dst[0], 2.0, "兼容面同施 kern");
        let _ = NoGlyphs; // 缺省零字形面在册（编译形状锚）。
    }
}

// ─────────────────────────
// ④ 真档段（fontraster 门：layout_markup 消费方=关系量断言）
// ─────────────────────────

#[cfg(feature = "fontraster")]
mod corpus {
    use super::*;
    use war3::font::raster::{FreetypeLibrary, GlyphCache, MarkupLine};
    use war3::mpq::{Archive, CryptTable};

    const INSTALL: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/WarcraftIIIFrozenThrone"
    );
    const FRIZQT_LEN: usize = 62_316;
    const FRIZQT_SHA256: &str = "8f798feb09a0e9dc97daf0a54b52a9a1a7b4cf7103fcb2aa1566ab36ac4dc41c";

    fn hex(bytes: &[u8]) -> String {
        let mut s = String::with_capacity(bytes.len() * 2);
        for b in bytes {
            s.push_str(&format!("{b:02x}"));
        }
        s
    }

    fn frizqt_from_mpq() -> Option<Vec<u8>> {
        let path = std::path::Path::new(INSTALL).join("war3.mpq");
        if !path.exists() {
            eprintln!("skip-with-reason: corpus missing: {}", path.display());
            return None;
        }
        let crypt = CryptTable::new();
        let mut arch = match Archive::open(&path) {
            Ok(a) => a,
            Err(e) => {
                eprintln!("skip-with-reason: war3.mpq open failed: {e}");
                return None;
            }
        };
        let data = match arch.read_file(&crypt, b"Fonts\\FRIZQT__.TTF") {
            Ok(d) => d,
            Err(e) => {
                eprintln!("skip-with-reason: FRIZQT__.TTF extract failed: {e}");
                return None;
            }
        };
        assert_eq!(data.len(), FRIZQT_LEN, "FRIZQT__.TTF 解出长度（E-0105 锚）");
        assert_eq!(hex(&common::sha256(&data)), FRIZQT_SHA256, "FRIZQT SHA-256");
        Some(data)
    }

    /// layout_markup 消费方 kern 接线：行宽="1"+'l" 字形 advance 和 +1.0
    /// （kern('1','l')）；对照 "1m"=和恰等；行内第二字形位=adv('1')+1.0。
    #[test]
    fn layout_markup_kern_wiring() {
        let Some(ttf) = frizqt_from_mpq() else {
            return;
        };
        let lib = Box::leak(Box::new(FreetypeLibrary::init().expect("FT_Init_FreeType")));
        let face = lib.new_memory_face(ttf.to_vec()).expect("face");
        let mut cache = GlyphCache::new(face);
        let adv = |cache: &mut GlyphCache, ch: char| {
            cache.get_or_render(16, ch).expect("get_or_render").advance
        };
        let a1 = adv(&mut cache, '1');
        let al = adv(&mut cache, 'l');
        let am = adv(&mut cache, 'm');
        let lines: Vec<MarkupLine> = cache
            .layout_markup("1l", 16, f32::INFINITY, MarkupAlign::Left, 0, WHITE)
            .expect("layout 1l");
        assert_eq!(lines.len(), 1);
        assert_eq!(
            lines[0].width,
            a1 + al + 1.0,
            "行宽=adv('1')+adv('l')+kern('1','l')"
        );
        assert_eq!(
            lines[0].quads[1].glyph.x,
            a1 + 1.0,
            "第二字形位=adv('1')+kern（计入当前字形）"
        );
        let plain: Vec<MarkupLine> = cache
            .layout_markup("1m", 16, f32::INFINITY, MarkupAlign::Left, 0, WHITE)
            .expect("layout 1m");
        assert_eq!(plain[0].width, a1 + am, "非表对零差（回归面）");
        assert_eq!(plain[0].quads[1].glyph.x, a1);
    }
}
