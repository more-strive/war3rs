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
//!
//! 追加（2026-11-15 kern 感知刀）：kern 施加位由消费方行收集后处理迁入
//! markup_walk 本体（预算/断行/笔位一体=E-0224③ db5c0 测宽 advance 链
//! 同源口径）——② 组改为 walk 级断言+断行预算 kern 感知两测。

use war3::font::{kern_pair_e0234, markup_walk, MarkupAlign, MarkupRow, KERN_PAIR_TABLE_E0234};

#[cfg(feature = "fontraster")]
mod common;

const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

/// 走查收集（advance 恒 1.0、无限宽——kern 已由 walk 内联施加）。
fn walk_rows(text: &str) -> Vec<MarkupRow> {
    walk_rows_with(text, |_ch| 1.0)
}

/// 走查收集（advance 供给参数化、无限宽）。
fn walk_rows_with(text: &str, adv: impl Fn(char) -> f32 + Copy) -> Vec<MarkupRow> {
    let mut rows = Vec::new();
    {
        let mut advance_of = move |ch: char| adv(ch);
        let mut on_row = |row: &MarkupRow| rows.push(row.clone());
        markup_walk(text, 0, WHITE, f32::INFINITY, &mut advance_of, &mut on_row);
    }
    rows
}

/// 走查收集（advance 供给参数化、显式预算——断行面）。
fn walk_rows_bounded(text: &str, adv: impl Fn(char) -> f32 + Copy, max: f32) -> Vec<MarkupRow> {
    let mut rows = Vec::new();
    {
        let mut advance_of = move |ch: char| adv(ch);
        let mut on_row = |row: &MarkupRow| rows.push(row.clone());
        markup_walk(text, 0, WHITE, max, &mut advance_of, &mut on_row);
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

/// "l1l"（adv 恒 2）：x=[0,3,6]（c2=kern('l','1')=1 计入、c3=累计 2）、
/// 行宽=pen(6)+cum(2)=8。
#[test]
fn row_kern_positions_cumulative() {
    let rows = walk_rows_with("l1l", |_ch| 2.0);
    assert_eq!(rows.len(), 1);
    let chars = &rows[0].chars;
    let xs: Vec<f32> = chars.iter().map(|c| c.x).collect();
    assert_eq!(xs, vec![0.0, 3.0, 6.0], "kern 计入当前字形（累计位移）");
    assert_eq!(rows[0].width, 8.0, "行宽=pen+kern 累计");
}

/// 非 '1'/'l' 相邻对零差；行首字形恒不位移（每行独立执行）。
#[test]
fn row_kern_zero_diff_and_row_start() {
    let rows = walk_rows_with("1ml", |_ch| 1.0);
    let chars = &rows[0].chars;
    let xs: Vec<f32> = chars.iter().map(|c| c.x).collect();
    assert_eq!(xs, vec![0.0, 1.0, 2.0], "非表对零位移");
    assert_eq!(rows[0].width, 3.0);
    // 单字符：无 pair 面。
    let one = walk_rows_with("1", |_ch| 1.0);
    assert_eq!((one[0].chars[0].x, one[0].width), (0.0, 1.0));
}

/// 色码 token 不更新前字（`local_38=local_50` 仅字形分支尾）：`|c…1|r1`
/// 发射字形 '1','1' 相邻——kern 照常计入第二字形。
#[test]
fn row_kern_pairs_over_emitted_chars_only() {
    let rows = walk_rows("|cffff00001|r1");
    assert_eq!(rows.len(), 1);
    let chars = &rows[0].chars;
    let got: Vec<(char, f32)> = chars.iter().map(|c| (c.ch, c.x)).collect();
    assert_eq!(
        got,
        vec![('1', 0.0), ('1', 2.0)],
        "跨色码相邻发射对 kern 计入当前字形"
    );
    assert_eq!(rows[0].width, 3.0);
}

/// 断行预算 kern 翻转词首站回退（db5c0 测宽 advance 链同源=E-0224③
/// 「kerning 同事实③」+E-0234⑦）："a 11"（adv 1.0、预算 4.4）——
/// kern('1','1')=1 使末字 x+adv=5>4.4 且行内有空格 → 回退两行；无 kern
/// 时末字 w=4≤4.4 单行不 break。
#[test]
fn break_budget_kern_flips_station_rollback() {
    let rows = walk_rows_bounded("a 11", |_ch| 1.0, 4.4);
    let texts: Vec<String> = rows
        .iter()
        .map(|r| r.chars.iter().map(|c| c.ch).collect())
        .collect();
    assert_eq!(
        texts,
        vec!["a".to_string(), "11".to_string()],
        "kern 翻转断行"
    );
    // 续行行首空白吞除（站后 ws 串前瞻吞——E-0224④）+续行内 pair kern 照施。
    assert_eq!(rows[1].chars[0].x, 0.0, "续行行首无 kern");
    assert_eq!(rows[1].chars[1].x, 2.0, "续行内 kern('1','1') 计入");
    assert_eq!(rows[1].width, 3.0);
}

/// 硬切路径 kern 计入预算但行=预算含首超（E-0224④ 溢出分支零回退）：
/// "a11"（adv 1.0、预算 3.4）——末字 x+adv=4>3.4 且无空格 → 单行并入。
#[test]
fn break_budget_kern_hardcut_includes_overshoot() {
    let rows = walk_rows_bounded("a11", |_ch| 1.0, 3.4);
    assert_eq!(rows.len(), 1, "硬切单行（预算含首超字符）");
    let xs: Vec<f32> = rows[0].chars.iter().map(|c| c.x).collect();
    assert_eq!(xs, vec![0.0, 1.0, 3.0], "kern 计入第三字形笔位");
    assert_eq!(rows[0].width, 4.0);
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
                uv_corners: None,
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
