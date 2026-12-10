//! E-0217 增补⑦⑧＋E-0294 增补③定谳面消费验收（FONT-W 写码窗，2026-12-10；
//! FONT-EV 取证窗 83cf26ba 刚落库定谳的纯消费——消费窗零 REA job 零运行期探针）。
//!
//! 权威面＝docs/evidence/e0217.md「增补（2026-12-10 FONT-EV）」⑦缺字 .notdef
//! 四级闸链/⑧垂直对齐全链＋docs/evidence/e0294.md「增补（2026-12-10 FONT-EV）」
//! ③推进（tab 填充体/站记录三字段/色族六枚/金勘正确认）。验收向量＝
//! `evidence/summaries/e0217-notdef-valign.txt`（203/203，sha256 钉入）＋
//! `evidence/summaries/e0294-station-band.txt`（121/121，sha256 钉入）。
//! 模型来源＝`evidence/parsers/probe_e0217_notdef_valign.py`/
//! `probe_e0294_station_band.py`（零桥 capstone 探针）。钉值全部机械摘自摘要
//! 行（站址/字节序/位型/浮点值），期望值绝不取自本实现输出。
//!
//! 面＝①⑦ 缺字四级闸链（真档段：FRIZQT 汉字缺字→MissingGlyph→布局跳过）；
//! ②⑦-8 硬编码对步进表三条目；③⑧-1 对齐解码位精化（bit4=无操作位）；
//! ④⑧-2 旗标翻译器 9 条定谳表（产品双表对拍）；⑤⑧-3/4/5/7 ctx 写方族全
//! 图谱常量＋重排壳＋自动行高核锚；⑥⑧-6 消费站锚公式三式＋总高公式；
//! ⑦ E-0294 色族六枚 dword＋tab0 四格表配色；⑧站记录三字段＋tab 填充体三体
//! ＋tab3 列 2 置换＋建站方候选沿留清单。
//!
//! feature 门＝render+fontraster 双开——**文件内 `#![cfg]` 门承载**（循
//! `font_cjk_atlas_e0275` 先例；本窗不触 Cargo.toml〔SPLAT-STRIP-W 在途持有〕，
//! 免 [[test]] required-features 注册：特性缺席时整件编译为空，不入默认门）。

#![cfg(all(feature = "render", feature = "fontraster"))]
#![allow(dead_code)]

mod common;

use common::sha256;
use std::path::Path;

use war3::font::markup::KERN_PAIR_TABLE_E0234;
use war3::font::raster::{glyph_cache_key, Align, FreetypeLibrary, GlyphCache, RasterError};
use war3::font::statecolor::{
    ss_install_ring_color, ss_station_body_color, ss_tab0_cell_color, ss_tab_fill_color,
    SS_FONTCOLOR_GOLD, SS_FONTCOLOR_TABLE_ADDR, SS_FONTCOLOR_TOURN_LEAD, SS_FONTCOLOR_TOURN_NORM,
    SS_FONTCOLOR_WARM_WHITE, SS_FONTCOLOR_WHITE, SS_FONTCOLOR_ZERO_A,
};
use war3::font::textblock::{
    align_anchor_e0217, block_align, block_align_bits, total_height_e0217, AUTO_LINE_HEIGHT_FN,
    CTX_ANCHOR_X_NORM_OFF, CTX_ANCHOR_Y_NORM_OFF, CTX_BASE_COLOR_OFF, CTX_CHAR_SPACING_OFF,
    CTX_FLAGS_OFF, CTX_FONT_OFF, CTX_FRAME_HEIGHT_OFF, CTX_HALIGN_OFF, CTX_LINE_HEIGHT_OFF,
    CTX_LINE_SPACING_OFF, CTX_RECT_H_OFF, CTX_RECT_W_OFF, CTX_RECT_X_OFF, CTX_RECT_Y_OFF,
    CTX_RECT_Z_OFF, CTX_ROW_COUNT_OFF, CTX_TEXT_BUF_OFF, CTX_TEXT_CAP_OFF, CTX_TOTAL_HEIGHT_OFF,
    CTX_VALIGN_OFF, TEXTBLOCK_ORCHESTRATE_FN, TEXTBLOCK_RELAYOUT_FN,
};
use war3::font::MarkupAlign;
use war3::font::ENGINE_TO_LAYOUT;
use war3::glue::cases::replay_saved_score::{
    ss_tab3_col_source_index, FN_SS_SET_NUMBER, FN_SS_SET_TEXT_BODY, FN_SS_TAB_FILL_OVERVIEW,
    FN_SS_TAB_FILL_TAB1, FN_SS_TAB_FILL_TAB3, FN_SS_TOURNAMENT_COL_SRC, FN_SS_TOURNAMENT_COL_XFORM,
    SS_LEAD_CONFIG_KEY, SS_LEAD_CONFIG_KEY_VA, SS_NORMAL_CONFIG_KEY, SS_NORMAL_CONFIG_KEY_VA,
    SS_SETTEXT_CAP_OFF, SS_SETTEXT_DIRTY_OFFS, SS_SETTEXT_POSTPROC_FLAG, SS_SETTEXT_REALLOC_LINE,
    SS_STATION_BUILDER_CANDIDATES, SS_STATION_COL_VALUES_OFF, SS_STATION_TAB1_VALUES_OFF,
    SS_STATION_TAB3_VALUES_OFF, SS_TAB3_COL2_BUF_CAP, SS_TAB3_COL2_FORMAT, SS_TAB3_COL2_FORMAT_VA,
    SS_TAB_FILL_BODIES_ARE_CONSUMERS, SS_TAB_FILL_DISPATCH_SITES, SS_TOURNAMENT_FLAG_HOST_ADDR,
    SS_TOURNAMENT_FLAG_OFF,
};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::frameui::fit_e0334::{flag_remap, FLAG_REMAP};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

// ─────────────────────────────────────────────────────────────────────────────
// 常量区：摘要哈希＋FRIZQT 真档锚（E-0105 双实现互证值）
// ─────────────────────────────────────────────────────────────────────────────

/// E-0217 增补摘要（203 断言；FONT-EV 双跑同哈希——摘要档尾行「断言 203 / 失败 0」）。
const E0217_SUMMARY: &str = "evidence/summaries/e0217-notdef-valign.txt";
const E0217_SUMMARY_SHA256: &str =
    "e5033e24db3484ae7ecd9856bb89ad1b020565109837467e556391c290a32894";

/// E-0294 增补摘要（121 断言；FONT-EV 双跑同哈希）。
const E0294_SUMMARY: &str = "evidence/summaries/e0294-station-band.txt";
const E0294_SUMMARY_SHA256: &str =
    "c26e121c204a9ed09308e979c017a2df1c290d83a21c196f0c82c3a48426e9a4";

/// `Fonts\FRIZQT__.TTF` 真档锚（E-0105；fontraster_e0217 同源）。
const FRIZQT_LEN: usize = 62_316;
const FRIZQT_SHA256: &str = "8f798feb09a0e9dc97daf0a54b52a9a1a7b4cf7103fcb2aa1566ab36ac4dc41c";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn read_summary(rel: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../")
        .join(rel);
    match std::fs::read(&path) {
        Ok(b) => b,
        Err(e) => panic!("摘要缺失 {}: {e}", path.display()),
    }
}

/// 真档链语料门（fontraster_e0217 同形：在档核锚；缺失 skip-with-reason）。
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

/// 独立缓存实例（fontraster_e0217 同形）。
fn fresh_cache(ttf: &[u8]) -> GlyphCache<'static> {
    // 生命周期注记：'static 仅表观——返回值的库存活期被装箱逃逸延长，与测试等宽。
    let lib = Box::leak(Box::new(FreetypeLibrary::init().expect("FT_Init_FreeType")));
    let face = lib
        .new_memory_face(ttf.to_vec())
        .expect("FT_New_Memory_Face + FT_Select_Charmap(UNICODE)");
    GlyphCache::new(face)
}

// ─────────────────────────────────────────────────────────────────────────────
// 〇、摘要锚复读（验收向量在库）
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn summaries_in_evidence_store() {
    // E-0217 增补：FONT-EV 双跑同哈希（e0217.md 增补节登记值）。
    let b = read_summary(E0217_SUMMARY);
    assert_eq!(
        hex(&sha256(&b)),
        E0217_SUMMARY_SHA256,
        "E-0217 增补摘要 sha256"
    );
    let tail = String::from_utf8_lossy(&b);
    assert!(
        tail.contains("断言 203 / 失败 0"),
        "E-0217 摘要检查计数行（203/203）"
    );
    assert!(
        tail.contains("e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"),
        "E-0217 摘要对象哈希=Game.dll e04d1716…"
    );
    // E-0294 增补：同窗双跑同哈希。
    let b = read_summary(E0294_SUMMARY);
    assert_eq!(
        hex(&sha256(&b)),
        E0294_SUMMARY_SHA256,
        "E-0294 增补摘要 sha256"
    );
    let tail = String::from_utf8_lossy(&b);
    assert!(
        tail.contains("断言 121 / 失败 0"),
        "E-0294 摘要检查计数行（121/121）"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// 一、⑦ 缺字 .notdef 四级闸链（真档段；摘要面⑦ ⑦-1..⑦-4）
// ─────────────────────────────────────────────────────────────────────────────

/// ⑦ 定谳链（e0217.md 增补）：①字形装载核 `FUN_6f0e2b10` idx==0 直接返 0
/// （站 0x6f0e2b4b test/jne/xor/ret0x10、`*out=0` 预清 @0x6f0e2b40）；②记录
/// 装载 `FUN_6f0d9360` 返 0→assert(`IGxuFont.h`,0x76)+返 0（PDB 串 0x6f95d5f0）；
/// ③LRU `FUN_6f0dd110` 记录析构 FUN_6f0d5aa0+assert("delete",-1,0)+返 NULL
/// （33c0 @0x6f0dd274）；④调用方门控「节点==0 ∥ 节点+0x3c==0 → 步进整段跳过」。
/// 终局：缺字在文本发射层完全消失——无 .notdef 方块、无字体回退链。
///
/// 产品承载：`GlyphCache` 缺字（charmap 索引 0）→ `RasterError::MissingGlyph`
/// 不栅格化不插缓存 → `layout_line`/`layout_markup` 步进跳过。
#[test]
fn notdef_missing_glyph_chain_e0217() {
    let ttf = match frizqt_from_mpq() {
        Some(d) => d,
        None => return,
    };
    let mut cache = fresh_cache(&ttf);
    let size = 16u16;

    // FRIZQT__ 为拉丁 face：汉字 charmap 未命中（索引 0）。
    assert_eq!(
        cache.char_index('中'),
        0,
        "FRIZQT charmap 无 U+4E2D（缺字）"
    );
    assert_eq!(cache.char_index('\u{4e00}'), 0, "FRIZQT charmap 无 U+4E00");
    assert_ne!(cache.char_index('W'), 0, "对照：'W' 有字形（E-0105 face）");

    // 第①..③级：get_or_render → MissingGlyph（装载失败，不插缓存）。
    let entries_before = cache.len();
    let err = cache.get_or_render(size, '中').unwrap_err();
    assert_eq!(
        err,
        RasterError::MissingGlyph('中'),
        "缺字=MissingGlyph（FUN_6f0e2b10 idx==0 站 0x6f0e2b4b 结构化对应）"
    );
    assert_eq!(
        cache.len(),
        entries_before,
        "缺字不插缓存（FUN_6f0dd110 返 NULL 路）"
    );
    assert_eq!(cache.missing(), 1, "缺字计数（观测面）");
    assert_eq!(
        cache.misses(),
        1,
        "缺字计入缓存探查 miss（探查发生、装载失败）"
    );
    assert_eq!(cache.hits(), 0, "缺字非命中");
    // 重复请求同缺字：引擎侧每次装载失败（LRU 无记录），产品侧重查重报。
    let _ = cache.get_or_render(size, '中');
    assert_eq!(cache.missing(), 2, "缺字每次装载失败独立计数");

    // 对照：有字形字符正常装载（既有 fontraster_e0217 锚面回归）。
    let w = cache.get_or_render(size, 'W').expect("'W' 装载");
    assert!(w.advance > 0.0, "'W' advance 正（真字形）");
}

/// ④ 门控站（摘要 ⑦-4）：`FUN_6f0dd110` 节点==0 → je 跳过（测宽① @0x6f0db730
/// =0f84dc000000、测宽② @0x6f0dba37；节点+0x3c==0 门 @0x6f0db736/0x6f0dba3d）
/// ——缺字字符不出 advance 不出 quad。产品承载：layout_line 缺字字符不推笔位
/// 不产 quad；layout_markup 同面。consumed_bytes 对跳过字符前进＝产品工程面
/// 选择（引擎侧无对应字段；任务记录沿留）。
#[test]
fn notdef_layout_skips_missing_glyphs() {
    let ttf = match frizqt_from_mpq() {
        Some(d) => d,
        None => return,
    };
    let mut cache = fresh_cache(&ttf);
    let size = 16u16;

    // layout_line：纯缺字行 → 零 quad 零宽。
    let line = cache
        .layout_line("中中", size, f32::INFINITY, Align::Left)
        .expect("缺字行不失败（步进跳过）");
    assert_eq!(line.quads.len(), 0, "缺字字符不产 quad（门控 je 跳过）");
    assert_eq!(line.width, 0.0, "缺字字符不出 advance（笔位不推进）");
    assert_eq!(
        line.consumed_bytes,
        "中中".len(),
        "工程面：跳过字符计入已消费"
    );

    // layout_line：夹缺字行 → 仅 'W' quad，缺字零宽（'W'笔位不受缺字影响）。
    let line = cache
        .layout_line("W中W", size, f32::INFINITY, Align::Left)
        .expect("夹缺字行");
    assert_eq!(line.quads.len(), 2, "仅两枚 'W' quad");
    assert_eq!(line.quads[0].ch, 'W');
    assert_eq!(line.quads[1].ch, 'W');
    assert_eq!(
        line.quads[1].x, line.quads[0].advance,
        "缺字字符零宽：第二枚 'W' 笔位=第一枚 advance（中 不推笔位）"
    );
    assert_eq!(line.width, line.quads[0].advance + line.quads[1].advance);

    // layout_markup：缺字字符零宽无 quad、不作为整段失败。
    let lines = cache
        .layout_markup(
            "中W|cffFF0000中W|r",
            size,
            f32::INFINITY,
            MarkupAlign::Left,
            0,
            [1.0; 4],
        )
        .expect("markup 缺字不失败");
    assert_eq!(lines.len(), 1, "无行断 token＝单行");
    let quads: Vec<char> = lines[0].quads.iter().map(|q| q.glyph.ch).collect();
    assert_eq!(
        quads,
        vec!['W', 'W'],
        "缺字字符在 markup 发射层完全消失（无 .notdef 方块）"
    );
    // 行宽对拍：缺字字面文本行与全拉丁同行宽同源（"WW" 走查——缺字零宽等价于
    // 该字符不存在；kern 对差值由 markup_walk 内联施加，双面对拍不手算）。
    let plain = cache
        .layout_markup("WW", size, f32::INFINITY, MarkupAlign::Left, 0, [1.0; 4])
        .expect("全拉丁对照行");
    assert_eq!(
        lines[0].width, plain[0].width,
        "缺字行宽==对照行宽（缺字零宽同源）"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// 二、⑦-8 硬编码对步进表（摘要 ⑦-8：FUN_6f0d8370 表基 0x6f95d6a0、
//     3×12B 条目（双 dword 键+float 值），实测 [(49,49,1.0),(49,108,1.0),(108,49,1.0)]）
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn hardcoded_pair_step_table_e0217() {
    // E-0234⑦ 单源 KERN_PAIR_TABLE_E0234 vs FONT-EV 摘要实测三条目逐值。
    assert_eq!(
        KERN_PAIR_TABLE_E0234,
        [
            (0x31u32, 0x31u32, 1.0f32), // '1','1'
            (0x31, 0x6c, 1.0),          // '1','l'
            (0x6c, 0x31, 1.0),          // 'l','1'
        ],
        "硬编码对步进表 0x6f95d6a0 三条目（'1'=0x31/'l'=0x6c→1.0f，未命中 fldz）"
    );
    // ⑦-7 键形精化（对偶字对）：`(arg1<<16)|(arg2&0xffff)`——glyph_cache_key
    // 同式（非 BMP 折低 16 位，E-0236⑦ 附带定谳同口径）。
    assert_eq!(glyph_cache_key(0x1234, 'A'), 0x1234_0041);
    assert_eq!(
        glyph_cache_key(0x10, '\u{1F600}'),
        0x0010_0000 | (0x1F600u32 & 0xFFFF),
        "非 BMP 码点折低 16 位（arg2&0xffff 形）"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// 三、⑧-1 对齐解码位精化（摘要 ⑧-1 @0x6f17f7a7..dc：水平 bit4→2/bit2→1(缺省
//     同值)/bit0→0/缺省 1；垂直 bit3(0x8)→0/bit5(0x20)→2/bit4(0x10)＝编译器
//     无操作（cmovne 自赋）/缺省 1）
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn block_align_decode_refined_e0217() {
    // 水平（0x4→2 / 0x2→1 / 0x1→0 / 缺省 1；0x4 优先）。
    assert_eq!(block_align(0x0).horizontal, 1, "缺省 1");
    assert_eq!(block_align(0x1).horizontal, 0, "bit0→0");
    assert_eq!(block_align(0x2).horizontal, 1, "bit2→1（缺省同值）");
    assert_eq!(block_align(0x4).horizontal, 2, "bit4→2");
    assert_eq!(
        block_align(0x7).horizontal,
        2,
        "0x4 支优先（test 0x4 最先）"
    );
    assert_eq!(
        block_align(0x3).horizontal,
        1,
        "0x2 支先决（test 0x2→jne 保 1，0x1 不达）"
    );
    assert_eq!(block_align(0x1).horizontal, 0, "0x1∧¬0x2→0（cmovne ebx,0）");
    // 垂直（0x8→0 / 0x20→2 / 0x10＝无操作位→缺省 1；0x8 最先、0x20 次之）。
    assert_eq!(block_align(0x0).vertical, 1, "缺省 1");
    assert_eq!(block_align(0x8).vertical, 0, "bit3→0");
    assert_eq!(block_align(0x20).vertical, 2, "bit5→2");
    assert_eq!(
        block_align(0x10).vertical,
        1,
        "bit4=编译器无操作位（cmovne edi,eax 自赋 @0x6f17f7dc）→与缺省同归 1"
    );
    assert_eq!(block_align(0x18).vertical, 0, "0x8 支优先");
    assert_eq!(
        block_align(0x30).vertical,
        2,
        "0x20 支先于 0x10（0x10 不参与）"
    );
    assert_eq!(block_align(0x38).vertical, 0, "0x8 最优先");
    // 编码互逆（E-0224② FUN_6f0a9620）维持（越界值兜底 1）。
    assert_eq!(block_align_bits(0, 0), 0x1 | 0x8);
    assert_eq!(block_align_bits(1, 1), 0x2 | 0x10);
    assert_eq!(block_align_bits(2, 2), 0x4 | 0x20);
}

// ─────────────────────────────────────────────────────────────────────────────
// 四、⑧-2 旗标位翻译器（摘要 ⑧-2 @0x6f17e9d0..ea2d：0x100→1/0x200→4/0x400→8/
//     0x800→0x10/cl&0x40→2/0x1000→0x200/0x2000→0x400/0x4000→0x800/0x8000→0x1000；
//     勘正 e0217①「字体对象解析」旧读法；ret 零清理=2 槽滞留）
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn flag_translator_nine_entries_e0217() {
    // FONT-EV 定谳 9 条（机械摘自摘要 ⑧-2 节；cl&0x40→2 条目在表序=第 5）。
    let verdict: [(u32, u32); 9] = [
        (0x100, 1),
        (0x200, 4),
        (0x400, 8),
        (0x800, 0x10),
        (0x40, 2),
        (0x1000, 0x200),
        (0x2000, 0x400),
        (0x4000, 0x800),
        (0x8000, 0x1000),
    ];
    assert_eq!(FLAG_REMAP, verdict, "fit_e0334 FLAG_REMAP=定谳表逐条");
    // font.rs ENGINE_TO_LAYOUT（帧对象链同表，表序按位升）逐条对拍。
    assert_eq!(ENGINE_TO_LAYOUT.len(), 9, "二次重映射 9 条");
    for &(i, o) in &verdict {
        assert!(
            ENGINE_TO_LAYOUT.iter().any(|&(fi, fo)| fi == i && fo == o),
            "ENGINE_TO_LAYOUT 含定谳条目 ({i:#x}→{o:#x})"
        );
    }
    // 逐位或合成+其余位丢弃（F1 形）。
    assert_eq!(flag_remap(0x100), 1);
    assert_eq!(flag_remap(0x40), 2);
    assert_eq!(flag_remap(0x300), 1 | 4, "0x100|0x200→1|4");
    assert_eq!(flag_remap(0x1), 0, "表外位丢弃");
    assert_eq!(
        flag_remap(0xFFFF_FFFF),
        1 | 4 | 8 | 0x10 | 2 | 0x200 | 0x400 | 0x800 | 0x1000
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// 五、⑧-3/4/5/7 ctx 写方族图谱常量＋编排/重排/行高锚（摘要 ⑧-3 ⑧-4 ⑧-5 ⑧-7 节；
//     E-0236「+0x10..+0x80 写方族未逐体」沿留闭）
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn ctx_field_map_offsets_e0217() {
    // 写方族 `FUN_6f0da630` 站址逐值（摘要 ⑧-4 字段图谱站）。
    assert_eq!(
        CTX_FRAME_HEIGHT_OFF, 0x18,
        "ctx+0x18 行高源（E-0236③ 既有）"
    );
    assert_eq!(
        CTX_LINE_HEIGHT_OFF, 0x1c,
        "ctx+0x1c=max(行高,2.0f/DAT_6fbbd358)"
    );
    assert_eq!(
        CTX_RECT_X_OFF, 0x20,
        "ctx+0x20 矩形 x（movq 双写 @0x6f0da6ab）"
    );
    assert_eq!(CTX_RECT_Y_OFF, 0x24, "ctx+0x24 矩形 y（双写后半）");
    assert_eq!(CTX_RECT_Z_OFF, 0x28, "ctx+0x28 矩形第三分量（bit7 门清零）");
    assert_eq!(
        CTX_BASE_COLOR_OFF, 0x2c,
        "ctx+0x2c=*arg11（E-0224③ 基色域）"
    );
    assert_eq!(CTX_RECT_W_OFF, 0x3c, "ctx+0x3c=arg3 @0x6f0da68e");
    assert_eq!(CTX_RECT_H_OFF, 0x40, "ctx+0x40=arg4 @0x6f0da698");
    assert_eq!(CTX_ROW_COUNT_OFF, 0x50, "ctx+0x50 行数 n（db0c0 总高输入）");
    assert_eq!(
        CTX_TEXT_BUF_OFF, 0x5c,
        "ctx+0x5c 串缓冲（memcpy 目的 @0x6f0da681）"
    );
    assert_eq!(
        CTX_TEXT_CAP_OFF, 0x60,
        "ctx+0x60 串容量（断言 GxuFontUtil.cpp:0x5bf/0x5c1）"
    );
    assert_eq!(
        CTX_VALIGN_OFF, 0x64,
        "ctx+0x64=arg7 垂直 @0x6f0da6be（唯一消费站 db0c0 @0x6f0db16b）"
    );
    assert_eq!(
        CTX_HALIGN_OFF, 0x68,
        "ctx+0x68=arg8 水平 @0x6f0da6c4（双消费站 d7e30/db0c0）"
    );
    assert_eq!(CTX_FLAGS_OFF, 0x70, "ctx+0x70=arg10 旗标 @0x6f0da6ca");
    assert_eq!(CTX_LINE_SPACING_OFF, 0x6c, "ctx+0x6c=arg9 行距 @0x6f0da6a2");
    assert_eq!(
        CTX_ANCHOR_X_NORM_OFF, 0x74,
        "ctx+0x74 x锚归一化 @0x6f0db1cb"
    );
    assert_eq!(
        CTX_ANCHOR_Y_NORM_OFF, 0x78,
        "ctx+0x78 y锚归一化 @0x6f0db1da"
    );
    assert_eq!(CTX_TOTAL_HEIGHT_OFF, 0x84, "ctx+0x84 总高 @0x6f0db128");
    assert_eq!(CTX_CHAR_SPACING_OFF, 0x88, "ctx+0x88=arg12 @0x6f0da6d9");
    assert_eq!(CTX_FONT_OFF, 0x44, "ctx+0x44=arg5 字体 @0x6f0da6ed");
    // 编排壳/重排壳/自动行高核锚。
    assert_eq!(
        TEXTBLOCK_ORCHESTRATE_FN, 0x6f0c_ece0,
        "编排壳（11 栈参 ret 0x2c）"
    );
    assert_eq!(
        TEXTBLOCK_RELAYOUT_FN, 0x6f0d_8a10,
        "重排壳=ctx 字段往返回灌（cece0 契约第二调用方互证）"
    );
    assert_eq!(
        AUTO_LINE_HEIGHT_FN, 0x6f0c_f000,
        "自动行高核=(float)font+0x1b0/(float)DAT_6fbbd358（⑧-5）"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// 六、⑧-6 消费站锚公式（摘要 ⑧-6：总高=(n−1)×ctx+0x6c＋n×ctx+0x1c→ctx+0x84；
//     水平 ctx+0x68：2→x+0x3c/1→x+0x3c×0.5〔0.5f@0x6f950d88〕/0→x；
//     垂直 ctx+0x64 唯一消费站三式：0→y+h/1→(h−总高)×0.5+y+总高/2→y+总高）
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn align_consumer_station_formulas_e0217() {
    // 总高（FUN_6f0db0c0 ctx+0x84 写式）。
    assert_eq!(total_height_e0217(3, 20.0, 4.0), 68.0, "(3−1)×4+3×20=68");
    assert_eq!(total_height_e0217(1, 20.0, 4.0), 20.0, "单行=行高");
    assert_eq!(
        total_height_e0217(0, 20.0, 4.0),
        0.0,
        "空行集=0（db0c0 n≥1 域外的工程兜底）"
    );
    // 锚公式（机械钉值：rect_x=100/rect_y=10/rect_w=50/rect_h=30/total=20）。
    // 水平三态。
    assert_eq!(
        align_anchor_e0217(2, 0, 100.0, 10.0, 50.0, 30.0, 20.0),
        [150.0, 40.0],
        "h=2→x+w=150；v=0→y+h=40"
    );
    assert_eq!(
        align_anchor_e0217(1, 1, 100.0, 10.0, 50.0, 30.0, 20.0),
        [125.0, 35.0],
        "h=1→x+w×0.5=125；v=1→(h−总高)×0.5+y+总高=(30−20)×0.5+10+20=35"
    );
    assert_eq!(
        align_anchor_e0217(0, 2, 100.0, 10.0, 50.0, 30.0, 20.0),
        [100.0, 30.0],
        "h=0→x=100；v=2→y+总高=30"
    );
    // 垂直三式全支（固定 h=0 左对齐，只变 v）。
    assert_eq!(
        align_anchor_e0217(0, 0, 0.0, 10.0, 50.0, 30.0, 20.0)[1],
        40.0,
        "v=0→y+h"
    );
    assert_eq!(
        align_anchor_e0217(0, 1, 0.0, 10.0, 50.0, 30.0, 20.0)[1],
        35.0,
        "v=1→块心"
    );
    assert_eq!(
        align_anchor_e0217(0, 2, 0.0, 10.0, 50.0, 30.0, 20.0)[1],
        30.0,
        "v=2→y+总高"
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// 七、E-0294 色族六枚（摘要 面④：0x6fb69420..34 原始 dword；字节序
//     E-0275④⑤ R<<24|G<<16|B<<8|A；金勘正确认为定案）
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn ss_fontcolor_six_entries_e0294() {
    assert_eq!(SS_FONTCOLOR_TABLE_ADDR, 0x6fb6_9420, "色族表基");
    // 原始 dword（机械摘自摘要 面④ 逐行）。
    assert_eq!(SS_FONTCOLOR_WHITE, 0xffff_ffff, "0x6fb69420=0xffffffff 白");
    assert_eq!(
        SS_FONTCOLOR_WARM_WHITE, 0xffee_cc48,
        "0x6fb69424=0xffeecc48 暖白 A72"
    );
    assert_eq!(SS_FONTCOLOR_GOLD, 0xffff_db47, "0x6fb69428=0xffffdb47 金");
    assert_eq!(
        SS_FONTCOLOR_ZERO_A, 0xff00_0000,
        "0x6fb6942c=0xff000000 新成员"
    );
    assert_eq!(
        SS_FONTCOLOR_TOURN_LEAD, 0xff00_ff00,
        "0x6fb69430=0xff00ff00 锦标赛领先支"
    );
    assert_eq!(
        SS_FONTCOLOR_TOURN_NORM, 0xff00_9600,
        "0x6fb69434=0xff009600 锦标赛常规支"
    );
    // 金组件分解（勘正定案）：0xffffdb47＝R255 G255 B219 **A71 半透明**
    // （R=高字节、A=低字节；e0294 事实① 行内组件注记「R255 G219 B71 A255」作废）。
    assert_eq!((SS_FONTCOLOR_GOLD >> 24) & 0xff, 255, "金 R=255");
    assert_eq!((SS_FONTCOLOR_GOLD >> 16) & 0xff, 255, "金 G=255");
    assert_eq!((SS_FONTCOLOR_GOLD >> 8) & 0xff, 0xdb, "金 B=219");
    assert_eq!(
        SS_FONTCOLOR_GOLD & 0xff,
        0x47,
        "金 A=71（半透明——勘正确认为定案）"
    );
    // 三新成员 A=0（按已立字节序分解；运行期是否覆写沿留）。
    assert_eq!(
        SS_FONTCOLOR_TOURN_LEAD & 0xff,
        0,
        "锦标赛领先支 A=0（沿留登记）"
    );
    assert_eq!(
        SS_FONTCOLOR_TOURN_NORM & 0xff,
        0,
        "锦标赛常规支 A=0（沿留登记）"
    );
    // 既有选择函数回归（e0294 事实① 值对）。
    assert_eq!(ss_install_ring_color(true), SS_FONTCOLOR_GOLD);
    assert_eq!(ss_install_ring_color(false), SS_FONTCOLOR_WHITE);
    assert_eq!(ss_station_body_color(true), SS_FONTCOLOR_WHITE);
    assert_eq!(ss_station_body_color(false), SS_FONTCOLOR_WARM_WHITE);
}

/// tab0 四格表配色＋tab1/tab3 金白对（摘要 ②-a 配色站 @0x6f2b5f3e/f43/fa5/faa
/// ＋cmove @0x6f2b5faf/b3；②-b ②-c 色站）。
#[test]
fn ss_tab_fill_color_matrix_e0294() {
    // tab0：领先∧锦标赛→0x6fb69430；领先∧常规→金；非领先∧锦标赛→0x6fb69434；
    // 非领先∧常规→白。
    assert_eq!(
        ss_tab0_cell_color(true, true),
        SS_FONTCOLOR_TOURN_LEAD,
        "领先支内 eax=0x6fb69430（锦标赛路 [ebp-0x14]==1，cmove 不触发）"
    );
    assert_eq!(
        ss_tab0_cell_color(true, false),
        SS_FONTCOLOR_GOLD,
        "领先支内 ecx=0x6fb69428 金（常规路 cmove eax,ecx）"
    );
    assert_eq!(
        ss_tab0_cell_color(false, true),
        SS_FONTCOLOR_TOURN_NORM,
        "非领先支 eax=0x6fb69434（锦标赛路）"
    );
    assert_eq!(
        ss_tab0_cell_color(false, false),
        SS_FONTCOLOR_WHITE,
        "非领先支 ecx=0x6fb69420 白（常规路）"
    );
    // tab1/tab3：领先金/非领先白（@0x6f2b64ed/6543、@0x6f2b621d/6281）。
    assert_eq!(ss_tab_fill_color(true), SS_FONTCOLOR_GOLD);
    assert_eq!(ss_tab_fill_color(false), SS_FONTCOLOR_WHITE);
}

// ─────────────────────────────────────────────────────────────────────────────
// 八、站记录三字段＋tab 填充体三体＋tab3 列 2 置换＋建站方候选沿留（摘要
//     面①②④-b ③；E-0126⑨ 尾派发对合）
// ─────────────────────────────────────────────────────────────────────────────

#[test]
fn ss_tab_fill_bodies_and_station_fields_e0294() {
    // tab 填充体三体（E-0126⑨ 尾派发 {0:5d60,1:6350,2:52a0,3:6020}）。
    assert_eq!(FN_SS_TAB_FILL_OVERVIEW, 0x6f2b_5d60, "tab0 Overview 填充体");
    assert_eq!(FN_SS_TAB_FILL_TAB1, 0x6f2b_6350, "tab1 填充体");
    assert_eq!(FN_SS_TAB_FILL_TAB3, 0x6f2b_6020, "tab3 填充体");
    // 尾派发 E8 站（tab0/tab1/tab3 唯一站；tab2 安装环双站——站体站不在本表）。
    assert_eq!(
        SS_TAB_FILL_DISPATCH_SITES,
        [0x6f2e_81bb, 0x6f2e_81d4, 0x6f2e_81ed, 0x6f2e_8206],
        "尾派发站序 tab0..3（e0126⑨ 对合）"
    );
    // 负结论：三体=列值消费方（读 +0x44/+0x50/+0x68、写帧不写站）——建站方不在三体。
    assert!(SS_TAB_FILL_BODIES_ARE_CONSUMERS, "tab 填充体负结论常量化");
    // 站记录消费面扩域（0x6cB 带；既有 +0/+0x10/+0x2c/+0x5c 四域不动）。
    assert_eq!(
        SS_STATION_COL_VALUES_OFF, 0x44,
        "站+0x44→int[4] Overview 列"
    );
    assert_eq!(SS_STATION_TAB1_VALUES_OFF, 0x50, "站+0x50→int[5] tab1 列");
    assert_eq!(SS_STATION_TAB3_VALUES_OFF, 0x68, "站+0x68→int[6] tab3 列");
    // tab3 列 2 置换（max 环源偏移 {+0,+4,+0x14,+0xc,+0x10}——列 2↔数组下标 5）。
    assert_eq!(ss_tab3_col_source_index(0), 0);
    assert_eq!(ss_tab3_col_source_index(1), 1);
    assert_eq!(
        ss_tab3_col_source_index(2),
        5,
        "列 2↔索引 5（esi==2→5 @0x6f2b61a6）"
    );
    assert_eq!(ss_tab3_col_source_index(3), 3);
    assert_eq!(ss_tab3_col_source_index(4), 4);
    // tab3 列 2 双值格式（"%d/%d\n"@0x6f985f58；实参 a=数组[5]、b=数组[2]；
    // buf[0x400]；SetNumber 余列）。
    assert_eq!(SS_TAB3_COL2_FORMAT, "%d/%d\n");
    assert_eq!(SS_TAB3_COL2_FORMAT_VA, 0x6f98_5f58);
    assert_eq!(SS_TAB3_COL2_BUF_CAP, 0x400);
    // 写站体裁决（面③：SetText 本体/SetNumber 包装）。
    assert_eq!(
        FN_SS_SET_TEXT_BODY, 0x6f0a_a130,
        "FUN_6f0aa130=CTextFrame::SetText 本体"
    );
    assert_eq!(
        FN_SS_SET_NUMBER, 0x6f0a_a0e0,
        "FUN_6f0aa0e0=SetNumber（%d→SetText）"
    );
    assert_eq!(
        SS_SETTEXT_REALLOC_LINE, 0x221,
        "扩容断言 CTextFrame.cpp:0x221"
    );
    assert_eq!(
        SS_SETTEXT_DIRTY_OFFS,
        [0x224, 0x22c, 0x230, 0x23c],
        "脏位四写站"
    );
    assert_eq!(
        SS_SETTEXT_POSTPROC_FLAG, 0x100,
        "后处理旗 FUN_6f0a9490(0x100)"
    );
    assert_eq!(SS_SETTEXT_CAP_OFF, 0x1e4, "frame+0x1e4 容量");
    // config 键（领先/非领先支）。
    assert_eq!(SS_LEAD_CONFIG_KEY, "ScoreScreenLarge");
    assert_eq!(SS_LEAD_CONFIG_KEY_VA, 0x6f98_5f44);
    assert_eq!(SS_NORMAL_CONFIG_KEY, "ScoreScreenNormal");
    assert_eq!(SS_NORMAL_CONFIG_KEY_VA, 0x6f98_5de4);
    // tab0 锦标赛旗与列值加工带。
    assert_eq!(
        SS_TOURNAMENT_FLAG_HOST_ADDR, 0x6fbe_4238,
        "DAT_6fbe4238 全局上下文"
    );
    assert_eq!(SS_TOURNAMENT_FLAG_OFF, 0x3d8, "锦标赛旗偏移");
    assert_eq!(
        FN_SS_TOURNAMENT_COL_SRC, 0x6f1c_3330,
        "锦标赛列 3 值源第一跳"
    );
    assert_eq!(FN_SS_TOURNAMENT_COL_XFORM, 0x6f23_e570, "锦标赛值加工");
    // 建站方候选沿留清单（**只登记不写**——逐体闭合归下窗取证循环）。
    assert_eq!(
        SS_STATION_BUILDER_CANDIDATES,
        [0x6f2e_67f0, 0x6f2b_7160],
        "候选 A=FUN_6f2e67f0（CScoreScreen.cpp 0x1dc×2 分配）/候选 B=FUN_6f2b7160（计数带写方）"
    );
}
