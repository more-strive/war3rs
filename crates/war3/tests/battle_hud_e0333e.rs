//! 屏上发射面验收（E-0333 消费注记三 (e) 屏上发射边界清单三件；HUD-W5 纯消费
//! 写码窗，2026-12-07；零 REA job、零 War3.exe 启动/attach、零运行期探针、
//! 零新 E-ID）。
//!
//! 预期值机械解析源：
//! - `evidence/summaries/e0333d-hud-ev3-{static,emu}.txt`（EV3 摘要；LF 归一
//!   sha256 身份钉 `identity_pins`——emu §2 V1/V2/V4 向量行、static §4 位型行）；
//! - `ResourceBar.fdf` 语料档直读（War3Patch 生效档，sha16 `88a62703a9a8a023`
//!   钉——帧锚行/对齐行/宽高行）；
//! - `game_hud::resources::build_contract` 契约常量（HUD-W3 落库钉——本套件
//!   对语料档独立复核，不互引 e0333c 的语料测试）；
//! - 锚点算术 oracle＝`fdf::layout::anchor_x`/`anchor_y`（E-0140①/E-0222③
//!   引擎原语转录，c 系往返独立对拍——`anchor_px_roundtrip_engine_primitives`）；
//! - 其余像素几何＝套件内独立 oracle（契约公式复算：锚点→矩形→对齐锚→笔位）。
//!
//! 全程确定性数值统计（零视觉模型/OCR/截图观感推断）；字形供给＝合成
//! provider（显式输入——栅格域归 fontraster 门，本面只验几何/色/纹理序）。

use std::path::Path;

mod common;

use war3::fdf::layout::{anchor_x, anchor_y, LayoutRect};
use war3::fdf::tree::StringDomain;
use war3::font::MarkupAlign;
use war3::game_hud::emission::{
    anchor_point_px, argb_to_rgba, cover_bindings, cover_hit_step, cover_rects, CoverHover,
    FrameAnchor, TipQuadEnv,
};
use war3::game_hud::emission::{
    fps_mem_text_quads, frame_text_quads, rect_from_point, resource_bar_text_quads,
    string_frame_rects, tip_quads,
};
use war3::game_hud::resources::build_contract as bc;
use war3::game_hud::resources::food_cap;
use war3::game_hud::resources::hover::{HoverEnv, HoverOp};
use war3::game_hud::resources::tooltip::{TooltipEnv, TooltipOp};
use war3::game_hud::resources::tooltip_frame as tf;
use war3::game_hud::resources::tooltip_keys::{L10n, LookupQuery};
use war3::game_hud::resources::upkeep;
use war3::glue::mousehit::{rect_contains, HitRect};
use war3::mpq::{Archive, CryptTable};
use war3::render::frameui::{DrawQuad, GlyphProvider, MarkupVAlign};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const EVIDENCE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../evidence");
const EMU_SUMMARY_SHA: &str = "990e88da5be7cc3589e777171dfc01e20fe222378753a0f8e0c6d664448b2530";
const STATIC_SUMMARY_SHA: &str = "cb76e98ff9da945f603ab4cb912ff31d22c9a56b4bb7bf7d7dccf36c5c511cfe";
const UI_SCALE: f32 = 800.0;
const Y_SCALE: f32 = 1.0;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256_lf(bytes: &[u8]) -> String {
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    hex(&common::sha256(&lf))
}

fn sha256(bytes: &[u8]) -> String {
    hex(&common::sha256(bytes))
}

fn read_lines(rel: &str) -> Vec<String> {
    let p = Path::new(EVIDENCE).join(rel);
    String::from_utf8(std::fs::read(&p).unwrap_or_else(|e| panic!("读 {p:?}: {e}")))
        .expect("utf8")
        .lines()
        .map(str::to_string)
        .collect()
}

fn norm_sha(b: &[u8]) -> String {
    sha256_lf(b)
}

/// 摘要行取值：`…=0.2199999988079071`／`（got=… exp=…）` 面机械截取
/// （got= 优先，否则最后一个 = 之后；取前导数值字符）。
fn tail_float(line: &str) -> f32 {
    let rest = match line.split_once("got=") {
        Some((_, r)) => r,
        None => line.rsplit('=').next().expect("非空行"),
    };
    let num: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
        .collect();
    num.parse().unwrap_or_else(|_| panic!("数值行 {line}"))
}

// ─────────────────────────
// 合成字形供给（显式输入；advance=4、quad 3×5、纹理 7）
// ─────────────────────────

struct FixedGlyphs;

impl GlyphProvider for FixedGlyphs {
    fn advance(&self, _size: u16, _ch: char) -> Option<f32> {
        Some(4.0)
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
                rect_origin[0] + 3.0,
                rect_origin[1] + 5.0,
            ],
            uv: [0.0; 4],
            uv_corners: None,
            texture: 7,
            color,
            frame_alpha: 1.0,
            z: None,
        })
    }
}

/// 独立 oracle：单行 Right/Left/Center 锚＋笔位（契约公式复算——与本面实现
/// 不共代码路径：锚=anchor_point_px（引擎原语对拍见 T1）、行锚=Top 首行格底
/// `t+行进`、start_x=Right −宽/Center −半宽/Left 0、笔位=锚+序数×advance）。
fn oracle_row(
    text_chars: usize,
    advance: f32,
    align: MarkupAlign,
    rect: [f32; 4],
    line_advance: f32,
) -> Vec<[f32; 4]> {
    let width = text_chars as f32 * advance;
    let start = match align {
        MarkupAlign::Left => 0.0,
        MarkupAlign::Center => -width * 0.5,
        MarkupAlign::Right => -width,
    };
    let anchor_x = match align {
        MarkupAlign::Left => rect[0],
        MarkupAlign::Center => rect[0] + (rect[2] - rect[0]) * 0.5,
        MarkupAlign::Right => rect[2],
    };
    let row_y = rect[1] + line_advance; // Top：首行格底
    (0..text_chars)
        .map(|i| {
            let x = anchor_x + start + i as f32 * advance;
            [x, row_y, x + 3.0, row_y + 5.0]
        })
        .collect()
}

fn assert_quads_at(got: &[DrawQuad], want: &[[f32; 4]], ctx: &str) {
    assert_eq!(got.len(), want.len(), "{ctx} quad 数");
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        for k in 0..4 {
            assert_eq!(g.dst[k].to_bits(), w[k].to_bits(), "{ctx} quad{i} dst[{k}]");
        }
    }
}

// ═══════════════════════════
// 身份钉
// ═══════════════════════════

/// 消费摘要 LF 归一 sha256 身份钉（EV3 两摘要）。
#[test]
fn identity_pins() {
    let emu = std::fs::read(Path::new(EVIDENCE).join("summaries/e0333d-hud-ev3-emu.txt"))
        .expect("emu 摘要");
    let stat = std::fs::read(Path::new(EVIDENCE).join("summaries/e0333d-hud-ev3-static.txt"))
        .expect("static 摘要");
    assert_eq!(norm_sha(&emu), EMU_SUMMARY_SHA, "emu 摘要 LF 归一 sha256");
    assert_eq!(
        norm_sha(&stat),
        STATIC_SUMMARY_SHA,
        "static 摘要 LF 归一 sha256"
    );
}

// ═══════════════════════════
// T1 锚点算术 oracle 对拍
// ═══════════════════════════

/// `anchor_point_px` ↔ 引擎原语 c 系往返（E-0140①/E-0222③；九点×三矩形×
/// 三偏移全对拍）。
#[test]
fn anchor_px_roundtrip_engine_primitives() {
    let rects = [
        [0.0f32, 0.0, 800.0, 600.0],
        [10.5, 20.25, 300.75, 400.5],
        [0.0, 0.0, 270.625, 17.44],
    ];
    let offsets = [(0.0f32, 0.0), (5.0, -2.5), (-3.25, 4.125)];
    for rect in rects {
        // c 系矩形（y-up 折返：c0=−y1 底、c2=−y0 顶）。
        let c = LayoutRect {
            c: [-rect[3], rect[0], -rect[1], rect[2]],
        };
        for id in 0..9u32 {
            for (ox, oy) in offsets {
                let got = anchor_point_px(id, ox, oy, rect);
                let cx = anchor_x(id, ox, 1.0, Some(c), Some(false));
                let cy = anchor_y(id, oy, 1.0, Some(c), Some(false));
                // ±0 位型不在建模集（e0333 建模边界同款）：+0.0 归一后位型对拍。
                let norm = |v: f32| v + 0.0;
                assert_eq!(
                    norm(got[0]).to_bits(),
                    norm(cx).to_bits(),
                    "x id{id} rect{rect:?} off{ox}"
                );
                assert_eq!(
                    norm(-got[1]).to_bits(),
                    norm(cy).to_bits(),
                    "y id{id} rect{rect:?} off{oy}"
                );
            }
        }
    }
}

/// own 点→矩形（`rect_from_point`）：TR 点矩形向左下伸展、TL 向右下、BR
/// 向左上（盖/惰取锚消费形）。
#[test]
fn rect_from_point_arms() {
    let p = [100.0f32, 50.0];
    // own=2（TOPRIGHT）：[p−w, p, p, p+h]。
    assert_eq!(
        rect_from_point(2, p, 57.5, 15.0).map(f32::to_bits),
        [42.5f32, 50.0, 100.0, 65.0].map(f32::to_bits)
    );
    // own=0（TOPLEFT）：[p, p, p+w, p+h]。
    assert_eq!(
        rect_from_point(0, p, 10.0, 8.0).map(f32::to_bits),
        [100.0f32, 50.0, 110.0, 58.0].map(f32::to_bits)
    );
    // own=8（BOTTOMRIGHT）：[p−w, p−h, p, p]。
    assert_eq!(
        rect_from_point(8, p, 176.0, 64.0).map(f32::to_bits),
        [-76.0f32, -14.0, 100.0, 50.0].map(f32::to_bits)
    );
}

// ═══════════════════════════
// T2 语料档＋String 帧矩形
// ═══════════════════════════

/// 语料直读（sha16＋帧锚/对齐/宽高行）＋`string_frame_rects` 独立 oracle。
#[test]
fn string_frame_rects_corpus_pinned() {
    let path = Path::new(INSTALL).join("War3Patch.mpq");
    let mut archive = Archive::open(&path).expect("War3Patch.mpq 开档");
    let crypt = CryptTable::new();
    let fdf = archive
        .read_file(&crypt, bc::FDF_PATH.as_bytes())
        .expect("ResourceBar.fdf 抽取");
    let sha = sha256(&fdf);
    assert!(sha.starts_with(bc::FDF_SHA16), "sha16 {sha}");
    assert_eq!(fdf.len(), 1584, "语料档字节数");
    let text = String::from_utf8(fdf).expect("utf8");
    // 四锚行↔契约位型（语料源码字面十进制，非 f32 最短 repr）。
    for &(slot, x, y) in bc::FDF_ANCHORS.iter() {
        let name_i = bc::TEXT_FRAME_SLOTS
            .iter()
            .position(|s| *s == slot)
            .expect("槽∈四帧");
        let block = text
            .split_once(&format!("String \"{}\"", bc::TEXT_FRAME_NAMES[name_i]))
            .unwrap_or_else(|| panic!("声明 {}", bc::TEXT_FRAME_NAMES[name_i]))
            .1;
        let block = &block[..block.find('}').unwrap_or(block.len())];
        let line = block
            .lines()
            .find(|l| l.trim_start().starts_with("Anchor TOPRIGHT,"))
            .expect("锚行");
        let rest = line
            .trim_start()
            .strip_prefix("Anchor TOPRIGHT, ")
            .expect("锚形");
        let (xs, rest) = rest.split_once(", ").expect("锚 x, y");
        let ys = rest.trim_end_matches(',').trim();
        let fx: f32 = xs.trim().parse().expect("锚 x");
        let fy: f32 = ys.parse().expect("锚 y");
        assert_eq!(
            fx.to_bits(),
            x.to_bits(),
            "{} 锚 x",
            bc::TEXT_FRAME_NAMES[name_i]
        );
        assert_eq!(
            fy.to_bits(),
            y.to_bits(),
            "{} 锚 y",
            bc::TEXT_FRAME_NAMES[name_i]
        );
    }
    // 对齐/宽高声明（本窗新增消费面——FDF_JUSTIFY_CENTER_SLOT/宽/无 V 声明）。
    assert_eq!(bc::FDF_JUSTIFY_CENTER_SLOT, 0x12c);
    let center_i = bc::TEXT_FRAME_SLOTS
        .iter()
        .position(|s| *s == bc::FDF_JUSTIFY_CENTER_SLOT)
        .expect("CENTER 槽∈四帧");
    assert_eq!(bc::TEXT_FRAME_NAMES[center_i], "ResourceBarUpkeepText");
    assert!(
        text.contains("FontJustificationH JUSTIFYCENTER,"),
        "CENTER 行"
    );
    assert_eq!(
        text.matches("FontJustificationH JUSTIFYRIGHT,").count(),
        3,
        "三 INHERITS JUSTIFYRIGHT"
    );
    assert!(!text.contains("FontJustificationV"), "无 V 声明 ⇒ Top");
    assert!(text.contains("Width 0.07578125,"), "Upkeep 宽");
    assert_eq!(bc::FDF_UPKEEP_WIDTH.to_bits(), 0.07578125f32.to_bits());
    // 帧面。
    let bar = [
        0.0f32,
        0.0,
        bc::FDF_FRAME_WIDTH * UI_SCALE,
        bc::FDF_FRAME_HEIGHT * UI_SCALE,
    ];
    assert_eq!(
        bar.map(f32::to_bits),
        [0.0f32, 0.0, 270.625, 17.44].map(f32::to_bits),
        "资源条宿主矩形（语料帧面×800）"
    );
    let rects = string_frame_rects(bar, UI_SCALE);
    for (i, &(slot, x, y)) in bc::FDF_ANCHORS.iter().enumerate() {
        let w = if slot == bc::FDF_JUSTIFY_CENTER_SLOT {
            bc::FDF_UPKEEP_WIDTH * UI_SCALE
        } else {
            0.0
        };
        let tr = [bar[2] + x * UI_SCALE, bar[1] - y * UI_SCALE];
        let h = bc::TEMPLATE_HEIGHT * UI_SCALE;
        let want = [tr[0] - w, tr[1], tr[0], tr[1] + h];
        assert_quads_bit4(&rects[i], &want, &format!("String 帧{i}矩形"));
    }
    // FPS/mem 锚位型复核（建帧契约 Q2）。
    assert_eq!(bc::FPS_ANCHOR_X.to_bits(), bc::FPS_ANCHOR_X_BITS);
    assert_eq!(bc::FPS_MEM_ANCHOR_Y.to_bits(), bc::FPS_MEM_ANCHOR_Y_BITS);
    assert_eq!(bc::FPS_MEM_HEIGHT.to_bits(), bc::FPS_MEM_HEIGHT_BITS);
    assert_eq!(bc::FPS_MEM_COLOUR, 0xc0ff_ff40);
}

fn assert_quads_bit4(got: &[f32; 4], want: &[f32; 4], ctx: &str) {
    for k in 0..4 {
        assert_eq!(got[k].to_bits(), want[k].to_bits(), "{ctx} c[{k}]");
    }
}

// ═══════════════════════════
// T3 四 String 帧字形 quad
// ═══════════════════════════

/// 四 String 帧发射：几何/色/纹理机械对拍（oracle_row 独立复算；H4 色——
/// 食物超载红 0xffff0000、余白）。
#[test]
fn string_frame_glyph_quads_positions() {
    let bar = [0.0f32, 0.0, 270.625, 17.44];
    let texts: [Option<&str>; 4] = [Some("1234"), Some("9999"), Some("80%"), Some("30/50")];
    let colours: [u32; 4] = [0xffff_ffff, 0xffff_ffff, 0xffff_ffff, 0xffff_0000];
    let quads = resource_bar_text_quads(&texts, &colours, bar, UI_SCALE, Y_SCALE, &FixedGlyphs);
    // 4+4+3+5=16。
    assert_eq!(quads.len(), 16, "quad 总数");
    let rects = string_frame_rects(bar, UI_SCALE);
    let line = bc::TEMPLATE_HEIGHT * UI_SCALE;
    let plan: [(usize, MarkupAlign, [f32; 4]); 4] = [
        (4, MarkupAlign::Right, rects[0]),
        (4, MarkupAlign::Right, rects[1]),
        (3, MarkupAlign::Center, rects[2]),
        (5, MarkupAlign::Right, rects[3]),
    ];
    let mut at = 0usize;
    for (i, (n, align, rect)) in plan.iter().enumerate() {
        let want = oracle_row(*n, 4.0, *align, *rect, line);
        assert_quads_at(&quads[at..at + n], &want, &format!("帧{i}"));
        // 色：帧3＝H4 超载红，余白（E-0111 顶点色域）。
        let argb = colours[i];
        for q in &quads[at..at + n] {
            assert_eq!(
                q.color.map(|c| (c * 255.0).round() as u8),
                argb_to_rgba(argb).map(|c| (c * 255.0).round() as u8),
                "帧{i} 色"
            );
            assert_eq!(q.texture, 7, "帧{i} 纹理下标（provider 供）");
        }
        at += n;
    }
}

/// markup 染色（`|Cff00ff00` 维护档文案域——RGB 覆写、alpha 恒基色
/// E-0224③）。
#[test]
fn string_frame_markup_tint() {
    let bar = [0.0f32, 0.0, 270.625, 17.44];
    let frame = war3::game_hud::emission::FrameText {
        anchor: FrameAnchor {
            own: 2,
            rel: 2,
            x: bc::FDF_ANCHORS[2].1,
            y: bc::FDF_ANCHORS[2].2,
        },
        width: Some(bc::FDF_UPKEEP_WIDTH),
        height: bc::TEMPLATE_HEIGHT,
        align: MarkupAlign::Center,
        valign: MarkupVAlign::Top,
        text: Some("|Cff00ff00维修"),
        argb: 0xffff_ffff,
        font: bc::TEMPLATE_SCALE,
    };
    let quads = frame_text_quads(&frame, bar, UI_SCALE, Y_SCALE, &FixedGlyphs);
    assert_eq!(quads.len(), 2, "markup 前缀不产字形");
    let rects = string_frame_rects(bar, UI_SCALE);
    let want = oracle_row(
        2,
        4.0,
        MarkupAlign::Center,
        rects[2],
        bc::TEMPLATE_HEIGHT * UI_SCALE,
    );
    assert_quads_at(&quads, &want, "维修");
    for q in &quads {
        assert_eq!(
            q.color.map(|c| (c * 255.0).round() as u8),
            [0, 255, 0, 255],
            "RGB=markup 0x00ff00、alpha=基色 ff（E-0224③）"
        );
    }
}

// ═══════════════════════════
// T4 FPS/mem 同族发射
// ═══════════════════════════

/// FPS/mem 两渲染（锚 slot0↔bar id2、高 0.015625、色 0xc0ffff40；空文本＝
/// 零 quad——写站空串臂面）。
#[test]
fn fps_mem_quads() {
    let bar = [0.0f32, 0.0, 270.625, 17.44];
    let quads = fps_mem_text_quads(
        Some("FPS: 60.0"),
        Some(""),
        bar,
        UI_SCALE,
        Y_SCALE,
        &FixedGlyphs,
    );
    assert_eq!(quads.len(), 9, "mem 空文本零 quad");
    let tl = anchor_point_px(
        2,
        bc::FPS_ANCHOR_X * UI_SCALE,
        bc::FPS_MEM_ANCHOR_Y * UI_SCALE,
        bar,
    );
    let line = bc::FPS_MEM_HEIGHT * UI_SCALE; // 12.5
    let want = oracle_row(
        9,
        4.0,
        MarkupAlign::Left,
        [tl[0], tl[1], tl[0], tl[1]],
        line,
    );
    assert_quads_at(&quads, &want, "FPS");
    for q in &quads {
        assert_eq!(
            q.color.map(|c| (c * 255.0).round() as u8),
            [255, 255, 64, 192],
            "FPS 色 0xc0ffff40（ARGB→RGBA）"
        );
    }
    // 全空＝零 quad。
    assert!(
        fps_mem_text_quads(None, None, bar, UI_SCALE, Y_SCALE, &FixedGlyphs).is_empty(),
        "全空零 quad"
    );
}

// ═══════════════════════════
// T5 盖矩形＋命中矩阵
// ═══════════════════════════

/// 盖矩形（CoverGeometry 接线：own slot2↔文本帧 id2、0.071875×0.01875）与
/// 命中矩阵（`rect_contains` E-0244⑤ 闭区间；槽序首中承载）。
#[test]
fn cover_rects_and_hit_matrix() {
    let bar = [0.0f32, 0.0, 270.625, 17.44];
    let text_rects = string_frame_rects(bar, UI_SCALE);
    let covers = cover_rects(&text_rects, UI_SCALE);
    // 尺寸＝位型钉×尺度（0x3d933333/0x3c99999a——非十进制近似字面）。
    let w = f32::from_bits(bc::COVER_WIDTH_BITS) * UI_SCALE;
    let h = f32::from_bits(bc::COVER_HEIGHT_BITS) * UI_SCALE;
    for (i, r) in covers.iter().enumerate() {
        let tr = anchor_point_px(2, 0.0, 0.0, text_rects[i]);
        let want = [tr[0] - w, tr[1], tr[0], tr[1] + h];
        for (k, key) in ["x0", "y0", "x1", "y1"].iter().enumerate() {
            assert_eq!(
                [r.x0, r.y0, r.x1, r.y1][k].to_bits(),
                want[k].to_bits(),
                "盖{i} {key}"
            );
        }
    }
    // 命中矩阵：各盖中心点→Some(i)；盖间空隙→None；界外→None。
    let centers: [(f32, f32); 4] = covers
        .iter()
        .map(|r| ((r.x0 + r.x1) * 0.5, (r.y0 + r.y1) * 0.5))
        .collect::<Vec<_>>()
        .try_into()
        .expect("四中心");
    for (i, &(mx, my)) in centers.iter().enumerate() {
        let hit = covers
            .iter()
            .position(|r| rect_contains(r, mx, my))
            .expect("中心必中");
        assert_eq!(hit, i, "盖{i} 中心命中序（槽序首中＝本命中唯一）");
    }
    // 闭区间边界：右边界点属于本盖（x1 闭）。
    let r0 = &covers[0];
    assert!(rect_contains(r0, r0.x1, (r0.y0 + r0.y1) * 0.5), "x1 闭区间");
    assert!(rect_contains(r0, r0.x0, r0.y0), "左上角点闭区间");
    // 盖间空隙（两两不搭接——槽序非空间序：upkeep（槽 0x12c）在 supply 右侧，
    // 逐对闭区间不相交判定＋空间相邻空隙点不中）。
    for a in 0..4usize {
        for b in (a + 1)..4usize {
            let (l, r) = if covers[a].x0 <= covers[b].x0 {
                (a, b)
            } else {
                (b, a)
            };
            assert!(
                covers[l].x1 <= covers[r].x0,
                "盖{a}/盖{b} 不搭接（空间序 {l}→{r}）"
            );
        }
    }
    let mut order: Vec<usize> = (0..4).collect();
    order.sort_by(|&a, &b| covers[a].x0.partial_cmp(&covers[b].x0).expect("非 NaN"));
    for w in order.windows(2) {
        let gap_x = (covers[w[0]].x1 + covers[w[1]].x0) * 0.5;
        assert!(
            covers
                .iter()
                .all(|r| !rect_contains(r, gap_x, covers[w[0]].y0 + 1.0)),
            "空隙点 x={gap_x} 不中"
        );
    }
    assert!(
        covers.iter().all(|r| !rect_contains(r, 500.0, 500.0)),
        "界外点不中"
    );
}

// ═══════════════════════════
// T6 盖命中步进（CoverBind 派发链）
// ═══════════════════════════

fn hover_env() -> HoverEnv {
    HoverEnv {
        pref_on: true,
        cui_field_nonzero: true,
        observer: false,
        tooltip_frame: 1,
        tooltip_flag: 0,
        bar_hover: (0, 0),
    }
}

/// 命中步进派发：进（码 5→Tooltip）→驻留（零 op）→换盖（先离后进）→离界
/// （码 6→隐+旗清）；门面（观察者≠0／CGameUI 字段 0／惰取空）全静。
#[test]
fn cover_hit_step_dispatch() {
    let bar = [0.0f32, 0.0, 270.625, 17.44];
    let rects = cover_rects(&string_frame_rects(bar, UI_SCALE), UI_SCALE);
    let covers = cover_bindings(0xabcd_1234);
    let mut state = CoverHover::default();
    let mut env = hover_env();
    let mut ops: Vec<HoverOp> = Vec::new();
    let center = |i: usize| {
        (
            (rects[i].x0 + rects[i].x1) * 0.5,
            (rects[i].y0 + rects[i].y1) * 0.5,
        )
    };

    // 进盖0（黄金）：Deliver{5}+Tooltip（H9 面——CGameUI 门过、处理器在场）。
    let (mx, my) = center(0);
    cover_hit_step([mx, my], &rects, &covers, &mut state, &mut env, &mut ops);
    assert_eq!(state.hovered, Some(0), "命中盖0");
    assert_eq!(ops.len(), 2, "Deliver+Tooltip");
    assert!(matches!(ops[0], HoverOp::Deliver { code: 5 }));
    assert!(matches!(ops[1], HoverOp::Tooltip));
    // 驻留：零 op。
    cover_hit_step([mx, my], &rects, &covers, &mut state, &mut env, &mut ops);
    assert_eq!(ops.len(), 2, "驻留零 op");
    // 换盖2：先离0（Deliver{6}+HideTooltip+旗清）后进2（Deliver{5}+Tooltip）。
    let (mx2, my2) = center(2);
    cover_hit_step([mx2, my2], &rects, &covers, &mut state, &mut env, &mut ops);
    assert_eq!(state.hovered, Some(2), "换盖2");
    assert_eq!(ops.len(), 6, "离(2)+进(2)");
    assert!(matches!(ops[2], HoverOp::Deliver { code: 6 }));
    assert!(matches!(ops[3], HoverOp::HideTooltip));
    assert_eq!(env.bar_hover, (0, 0), "离开臂清资源条悬停旗");
    assert!(matches!(ops[4], HoverOp::Deliver { code: 5 }));
    assert!(matches!(ops[5], HoverOp::Tooltip));
    // 离界：Deliver{6}+HideTooltip。
    cover_hit_step(
        [500.0, 500.0],
        &rects,
        &covers,
        &mut state,
        &mut env,
        &mut ops,
    );
    assert_eq!(state.hovered, None, "离界");
    assert_eq!(ops.len(), 8, "离(2)");
    assert!(matches!(ops[6], HoverOp::Deliver { code: 6 }));
    assert!(matches!(ops[7], HoverOp::HideTooltip));

    // 门面：观察者≠0 ⇒ 事件仍投递、处理器（FUN_6f3a7400）静——既有 H9 模型
    // （e0333 h9：Deliver 先于 handle 门面，偏好关向量同形 [Deliver] 无 Tooltip）。
    let mut state2 = CoverHover::default();
    let mut env2 = hover_env();
    env2.observer = true;
    let mut ops2: Vec<HoverOp> = Vec::new();
    let (mx0, my0) = center(0);
    cover_hit_step(
        [mx0, my0],
        &rects,
        &covers,
        &mut state2,
        &mut env2,
        &mut ops2,
    );
    assert!(
        matches!(&ops2[..], [HoverOp::Deliver { code: 5 }]),
        "观察者门≠0：Deliver 在、Tooltip 无"
    );
    assert_eq!(state2.hovered, Some(0), "命中状态仍推进（门在 hover 面）");
    // CGameUI +0x1ac 字段 0 ⇒ 进入支不投递（离开支不看该字段仍投）。
    let mut state3 = CoverHover::default();
    let mut env3 = hover_env();
    env3.cui_field_nonzero = false;
    let mut ops3: Vec<HoverOp> = Vec::new();
    cover_hit_step(
        [mx0, my0],
        &rects,
        &covers,
        &mut state3,
        &mut env3,
        &mut ops3,
    );
    assert!(ops3.is_empty(), "CGameUI 字段 0 ⇒ 进入支不投");
    // 惰取空（tooltip_frame==0）⇒ 处理器静（HUD-W3 补门）：Deliver 仍投
    // （盖体面先于处理器四门——既有 h9 模型序），Tooltip 无。
    let mut state4 = CoverHover::default();
    let mut env4 = hover_env();
    env4.tooltip_frame = 0;
    let mut ops4: Vec<HoverOp> = Vec::new();
    cover_hit_step(
        [mx0, my0],
        &rects,
        &covers,
        &mut state4,
        &mut env4,
        &mut ops4,
    );
    assert!(
        matches!(&ops4[..], [HoverOp::Deliver { code: 5 }]),
        "惰取空：Deliver 在、Tooltip 无"
    );
}

/// 绑定面（CoverBind：`FUN_6f3b4720(盖,5,6,处理器)` 三字段写）。
#[test]
fn cover_bindings_pins() {
    let covers = cover_bindings(0xfe);
    for c in &covers {
        assert_eq!(c.enter_code, 5, "进入码 5");
        assert_eq!(c.leave_code, 6, "离开码 6");
        assert_eq!(c.handler, 0xfe, "处理器槽");
    }
    assert_eq!(
        (bc::COVER_BIND_VA, bc::COVER_BIND_ARGS),
        (0x6f3b_4720, (5, 6)),
        "绑定体 VA＋码（契约钉）"
    );
    assert_eq!(
        (bc::COVER_ANCHOR.0, bc::COVER_ANCHOR.1),
        (2, 2),
        "盖锚 own slot2↔文本帧 id2"
    );
}

// ═══════════════════════════
// T7 命中→构建体→帧回放→quad 全链（黄金盖）
// ═══════════════════════════

/// 语料键值行机械截取（EV2 tooltip static §6：`PASS GlobalStrings.fdf：KEY "值"…`）。
fn corpus_value(static_lines: &[String], key: &str) -> String {
    let needle = format!("{key} \"");
    let line = static_lines
        .iter()
        .find(|l| l.contains(&needle))
        .unwrap_or_else(|| panic!("语料缺键 {key}"));
    let rest = line.split(&needle).nth(1).expect("键值分隔");
    rest.split('"').next().expect("值").to_string()
}

fn string_domain(pairs: &[(String, String)]) -> StringDomain {
    let body: String = pairs
        .iter()
        .map(|(k, v)| format!("    {k} \"{v}\",\n"))
        .collect();
    let fdf = format!("StringList {{\n{body}}}\n");
    let doc = war3::fdf::parse(&fdf).expect("FDF 解析");
    StringDomain::from_documents(std::iter::once(&doc)).expect("域构建")
}

/// V1/V2 宽高位型（emu §2 行机械解析）。
fn summary_float(lines: &[String], needle: &str) -> f32 {
    let line = lines
        .iter()
        .find(|l| l.contains(needle))
        .unwrap_or_else(|| panic!("摘要缺行 {needle}"));
    tail_float(line)
}

/// 命中盖（黄金）→hover 派发→`tooltip::build`→`replay_build`→`tip_quads`：
/// V1 宽高位型＋背景/行1/行3 quad 几何与纹理（V1 向量＝无成本形 shown=0）。
#[test]
fn hit_to_build_replay_tip_quads_gold() {
    let stat = read_lines("summaries/e0333c-tooltip-static.txt");
    let emu = read_lines("summaries/e0333d-hud-ev3-emu.txt");
    let a_dom = string_domain(&[
        ("COLON_GOLD".to_string(), corpus_value(&stat, "COLON_GOLD")),
        (
            "RESOURCE_UBERTIP_GOLD".to_string(),
            corpus_value(&stat, "RESOURCE_UBERTIP_GOLD"),
        ),
    ]);
    let b_dom = StringDomain::default();
    let cells = |idx: i32| match idx {
        war3::game_hud::resources::read_chain::PS_GOLD => Some(12345), // H1 raw：/10 ⇒ 1234
        _ => None,
    };
    let mut table = upkeep::TableCache::new();
    let mut food = food_cap::Cache::new();
    let sources = upkeep::Sources::EMPTY;
    let mut log: Vec<LookupQuery> = Vec::new();
    let mut ops: Vec<TooltipOp> = Vec::new();
    {
        let mut env = TooltipEnv {
            table: &mut table,
            row_selector: 0,
            sources,
            food: &mut food,
            food_source: food_cap::Source::Absent,
            l10n: L10n {
                a: &a_dom,
                b: &b_dom,
            },
            local_record: Some(&cells),
            observed: None,
            observer_name: "",
            name_size: 0x20,
            ceiling: 100,
            tax_gold: [0.0; 10],
            tax_lumber: [0.0; 10],
            tax_mult: 1.0,
            tip_frame: Some(0x5151_0000),
        };
        let covers = [0x100u32, 0x101, 0x102, 0x103];
        let rc = war3::game_hud::resources::tooltip::build(
            1, &covers, covers[0], &mut env, &mut log, &mut ops,
        );
        assert_eq!(rc, 0, "构建体返 0（emu §1）");
    }
    assert!(matches!(ops[0], TooltipOp::VtEnter(0x5151_0000, 0x100)));
    assert!(matches!(ops[2], TooltipOp::TipShow(0x5151_0000)));
    assert!(matches!(ops[4], TooltipOp::HoverArm(1, 0x100)));

    // 帧回放（V1 形：格高 0.02 三连、测宽 0.15——探针源 W1/H1..H3 机械对齐）。
    let mut ui = tf::CGameUIFace::default();
    let (mut frame, ctor_ops) = tf::lazy_get(&mut ui, 0x1234, 0).expect("缺席路 ctor");
    assert!(ctor_ops.iter().any(|o| o.contains("anchor_slot8")));
    frame.render1.height = 0.02;
    frame.render2.height = 0.02;
    frame.render3.height = 0.02;
    frame.render1.width_measure = 0.15;
    let mut bar_hover = (0i32, 0u32);
    let rows = tf::replay_build(&ops, &mut frame, &mut bar_hover);
    assert!(!rows.is_empty(), "行集 op 非空");
    assert_eq!(bar_hover, (1, 0x100), "HoverArm 面条悬停槽");
    // V1 宽位型（摘要行机械解析；宽式与行集无关）＋高度独立 oracle（黄金支
    // 行2＝NULL ⇒ 高式缺 r2 项：r1+0+0+0+(r3+0.005)+0.01 f32 逐步舍入）。
    let v1_w = summary_float(&emu, "宽=max(W1,0.20999999)+0.01=");
    assert_eq!(frame.width.to_bits(), v1_w.to_bits(), "V1 宽位型");
    let mut h = frame.render1.height + 0.0f32; // rowh=0（shown=0）
    h += 0.0f32; // childh=0
    h += frame.render3.height + tf::ROW_GAP; // utip_flag≠0（行3）
    h += tf::PADDING;
    assert_eq!(
        frame.height.to_bits(),
        h.to_bits(),
        "黄金支高式（无 r2 项）"
    );
    // V1 行1/行3 终态。
    assert_eq!(
        frame.render1.text(),
        Some("黄金： 1234".as_bytes()),
        "行1＝COLON_GOLD+空格+1234"
    );
    assert!(frame.render2.text().is_none(), "行2 NULL＝零写");
    assert!(frame.render3.text().is_some(), "行3＝UBERTIP");

    // (e)③ quad 发射。
    let host_428 = [500.0f32, 550.0, 800.0, 600.0];
    let env = TipQuadEnv {
        host_428_px: host_428,
        ui_scale: UI_SCALE,
        y_scale: Y_SCALE,
        provider: &FixedGlyphs,
        texture_of: &|n| match n {
            "ToolTipBackground" => Some(3),
            "ToolTipBorder" => Some(4),
            _ => None,
        },
    };
    let em = tip_quads(&frame, &env);
    // 背景（描述体终值面＋E-0223④ 九宫：中块＝四角内缩矩形＋8 边片
    // EdgeFile 条带，直发轨序＝中块先、边片 BR→TR→BL→TL→B→T→R→L）。
    let br = anchor_point_px(8, 0.0, tf::LAZY_ANCHOR_Y * UI_SCALE, host_428);
    let tip_rect = rect_from_point(8, br, frame.width * UI_SCALE, frame.height * UI_SCALE);
    let bg = frame.bg.as_ref().expect("构造帧＝描述体终值面在场");
    let ins = [
        bg.corner_insets[0] * UI_SCALE,
        bg.corner_insets[1] * UI_SCALE,
        bg.corner_insets[2] * UI_SCALE,
        bg.corner_insets[3] * UI_SCALE,
    ];
    let want_bg_rect = [
        tip_rect[0] + ins[0],
        tip_rect[1] + ins[1],
        tip_rect[2] - ins[2],
        tip_rect[3] - ins[3],
    ];
    // 边片几何 oracle＝E-0223④ 已验收入口（frameui 套件对几何逐片验收；
    // 本面对拍＝发射侧组合序/纹理/UV 透传）。
    use war3::render::frameui::BorderPiece as BP;
    let pieces =
        war3::render::frameui::backdrop_border_pieces(tip_rect, bg.scale * UI_SCALE, true, false);
    let piece_of = |piece: BP| -> war3::render::frameui::BorderPieceQuad {
        pieces
            .iter()
            .find(|p| p.piece == piece)
            .expect("九宫片元表全八片在场")
            .clone()
    };
    // 发射序 oracle（E-0223④ 位门序边片段）。
    let draw_order: [(BP, u32); 8] = [
        (BP::BottomRight, 4),
        (BP::TopRight, 4),
        (BP::BottomLeft, 4),
        (BP::TopLeft, 4),
        (BP::Bottom, 4),
        (BP::Top, 4),
        (BP::Right, 4),
        (BP::Left, 4),
    ];
    assert_eq!(em.quads.len(), 9 + 8 + 12, "背景9+行1(8字)+行3(12字)");
    let bg_mid = &em.quads[0];
    assert_eq!(bg_mid.texture, 3, "背景中块纹理＝ToolTipBackground 下标");
    assert_eq!(
        bg_mid.dst.map(f32::to_bits),
        want_bg_rect.map(f32::to_bits),
        "背景中块＝四角内缩矩形（0.0019×4 终值）"
    );
    for (k, (piece, tex)) in draw_order.iter().enumerate() {
        let q = &em.quads[1 + k];
        let want = piece_of(*piece);
        assert_eq!(q.texture, *tex, "边片{k} 纹理＝ToolTipBorder 下标");
        assert_eq!(
            q.dst.map(f32::to_bits),
            want.dst.map(f32::to_bits),
            "边片{k} 几何（直发轨序）"
        );
        assert_eq!(
            q.uv.map(f32::to_bits),
            want.uv.map(f32::to_bits),
            "边片{k} UV 透传"
        );
        match (q.uv_corners, want.uv_corners) {
            (Some(a), Some(b)) => {
                for (av, bv) in a.iter().zip(b.iter()) {
                    assert_eq!(av.map(f32::to_bits), bv.map(f32::to_bits), "边片{k} 角 UV");
                }
            }
            (None, None) => {}
            _ => panic!("边片{k} uv_corners 形不符"),
        }
    }
    // 行1（ctor 锚 own0↔tip 点 0、x=0.005、y=−0.005；行高=格高×s）。
    let r1_tl = anchor_point_px(
        0,
        tf::RENDER1_ANCHOR_X * UI_SCALE,
        tf::LINE_ANCHOR_Y * UI_SCALE,
        tip_rect,
    );
    let r1_rect = [r1_tl[0], r1_tl[1], r1_tl[0], r1_tl[1] + 0.02 * UI_SCALE];
    let want1 = oracle_row(8, 4.0, MarkupAlign::Left, r1_rect, 0.02 * UI_SCALE);
    assert_quads_at(&em.quads[9..17], &want1, "行1 黄金： 1234");
    // 行2（缓冲空）＝零 quad；行3 rel＝渲染1（黄金支行2＝NULL ⇒ name_flag=0、
    // shown=0——V4 重锚语义）。
    let r2_tl = anchor_point_px(6, 0.0, tf::LINE_ANCHOR_Y * UI_SCALE, r1_rect);
    let r2_rect = [
        r2_tl[0],
        r2_tl[1],
        r2_tl[0] + tf::CTOR_WIDTH * UI_SCALE,
        r2_tl[1] + 0.02 * UI_SCALE,
    ];
    let r3_tl = anchor_point_px(6, 0.0, tf::LINE_ANCHOR_Y * UI_SCALE, r1_rect);
    let r3_rect = [
        r3_tl[0],
        r3_tl[1],
        r3_tl[0] + tf::CTOR_WIDTH * UI_SCALE,
        r3_tl[1] + 0.02 * UI_SCALE,
    ];
    let want3 = oracle_row(12, 4.0, MarkupAlign::Left, r3_rect, 0.02 * UI_SCALE);
    assert_quads_at(&em.quads[17..29], &want3, "行3 UBERTIP");
    // 缺口与纹理记录面（九宫缺口＝实例面闭合后退役）。
    assert!(!em.gaps.contains(&"tooltip_border_nine_slice_e0223"));
    assert!(em.gaps.contains(&"render1_wrap_width_unpinned"));
    assert!(
        !em.gaps
            .contains(&"cost_render_ctor_anchor_chain_untranscribed"),
        "shown=0 无成本缺口"
    );
    assert_eq!(
        em.texture_names,
        vec![
            (3u32, "ToolTipBackground".to_string()),
            (4u32, "ToolTipBorder".to_string()),
        ],
        "首见序＝中块先、边片后"
    );
    assert!(em.missing_textures.is_empty());
}

// ═══════════════════════════
// T7b V1 精确复现（三行行集——V1 向量输入形）
// ═══════════════════════════

/// V1 精确复现：行集 [Line1, Line2, Ubertip]＋格高 0.02 三连＋测宽 0.15
/// （探针源 W1/H1..H3）→ 宽/高位型＝emu §2 V1 两行机械解析值。
#[test]
fn replay_v1_exact_bits() {
    let emu = read_lines("summaries/e0333d-hud-ev3-emu.txt");
    let mut frame = tf::TipFrame::construct(0x1234, 0).0;
    frame.render1.height = 0.02;
    frame.render2.height = 0.02;
    frame.render3.height = 0.02;
    frame.render1.width_measure = 0.15;
    let mut rows: Vec<tf::RowOp> = Vec::new();
    frame.row_set(
        Some(b"Line1"),
        Some(b"Line2"),
        Some(b"Ubertip"),
        [0, 0, 0],
        0,
        &mut rows,
    );
    let v1_w = summary_float(&emu, "宽=max(W1,0.20999999)+0.01=");
    let v1_h = summary_float(&emu, "（got=0.07999999076128006");
    assert_eq!(frame.width.to_bits(), v1_w.to_bits(), "V1 宽位型");
    assert_eq!(
        frame.height.to_bits(),
        v1_h.to_bits(),
        "V1 高位型（含 r2/r3 两项）"
    );
    assert_eq!(frame.name_flag, 1, "行2 旗 +0x174");
    assert_eq!(frame.utip_flag, 1, "行3 旗 +0x184");
    assert_eq!(frame.cost_flags, [0; 4], "成本旗零写面");
    assert!(
        !rows.iter().any(|op| matches!(op, tf::RowOp::WriteCost(..))),
        "成本零写站"
    );
}

// ═══════════════════════════
// T8 成本形（V2：显对游标＋图标链＋成本渲染锚链 E6 内化）
// ═══════════════════════════

/// 成本形：行集 costs [100,50,0] → 旗 +0x168/+0x16c=1 → shown=2 配对
/// （V2 向量行）；V2 高位型；icon0/icon1 钉定锚链；成本渲染矩形＝E6 六站
/// 内化链（E-0333 增补（HUD-EV5）§E——R140 显式输入退役）。
#[test]
fn tip_quads_cost_pairs_v2() {
    let emu = read_lines("summaries/e0333d-hud-ev3-emu.txt");
    // V2 形行集（成本 100/50/0＋行1/行2/行3——V2 高式含 r2/r3 项）。
    let mut frame = tf::TipFrame::construct(0x1234, 0).0;
    frame.render1.height = 0.02;
    frame.render2.height = 0.02;
    frame.render3.height = 0.02;
    frame.render1.width_measure = 0.15;
    let mut rows: Vec<tf::RowOp> = Vec::new();
    frame.row_set(
        Some(b"Line1"),
        Some(b"Line2"),
        Some(b"Ubertip"),
        [100, 50, 0],
        0,
        &mut rows,
    );
    let v2_h = summary_float(&emu, "（got=0.09337499737739563");
    assert_eq!(frame.height.to_bits(), v2_h.to_bits(), "V2 高位型");
    assert_eq!(
        frame.cost_flags,
        [0, 1, 1, 0],
        "旗 +0x168/+0x16c=1（写方 +0x164+4k）"
    );

    let host_428 = [500.0f32, 550.0, 800.0, 600.0];
    let env = TipQuadEnv {
        host_428_px: host_428,
        ui_scale: UI_SCALE,
        y_scale: Y_SCALE,
        provider: &FixedGlyphs,
        texture_of: &|_| Some(0),
    };
    let em = tip_quads(&frame, &env);
    let br = anchor_point_px(8, 0.0, tf::LAZY_ANCHOR_Y * UI_SCALE, host_428);
    let tip_rect = rect_from_point(8, br, frame.width * UI_SCALE, frame.height * UI_SCALE);
    assert!(
        em.texture_names
            .iter()
            .any(|(_, n)| n == "ToolTipBackground"),
        "背景纹理名到达解析面"
    );
    // 图标0（ctor 锚 own0↔渲染1 点 6、y=−0.004＝0xbb83126f〔K11 真值〕；
    // 边长 0.009375²）＋皮肤名表 0 号（ToolTipManaIcon）。
    let r1_tl = anchor_point_px(
        0,
        tf::RENDER1_ANCHOR_X * UI_SCALE,
        tf::LINE_ANCHOR_Y * UI_SCALE,
        tip_rect,
    );
    let r1_rect = [r1_tl[0], r1_tl[1], r1_tl[0], r1_tl[1] + 0.02 * UI_SCALE];
    let icon0_tl = anchor_point_px(6, 0.0, tf::ICON0_ANCHOR_Y * UI_SCALE, r1_rect);
    let side = tf::ICON_SIZE * UI_SCALE;
    let icon0 = [
        icon0_tl[0],
        icon0_tl[1],
        icon0_tl[0] + side,
        icon0_tl[1] + side,
    ];
    assert!(
        em.quads
            .iter()
            .any(|q| q.dst.map(f32::to_bits) == icon0.map(f32::to_bits)),
        "图标0 quad 在场"
    );
    assert!(
        em.texture_names.iter().any(|(_, n)| n == "ToolTipManaIcon"),
        "图标0 皮肤名（名表游标 0）"
    );
    // 成本渲染[0]＝ctor 锚 own3↔icon0 点 5、x=0.003125（E6 站5 内化）；
    // 宽 0＝ctor costs[].width=0、高＝格高字段（0 承载＝退化矩形）。
    let cost0_tl = anchor_point_px(5, tf::COST_ANCHOR_X * UI_SCALE, 0.0, icon0);
    let cost0_rect = rect_from_point(3, cost0_tl, 0.0, frame.costs[0].height * UI_SCALE);
    // 图标1＝ctor 锚 own3↔成本0 点 5、x=0.00625（内化链续推）。
    let p1 = anchor_point_px(5, tf::ICON_STEP_X * UI_SCALE, 0.0, cost0_rect);
    let icon1 = rect_from_point(3, p1, side, side);
    assert!(
        em.quads
            .iter()
            .any(|q| q.dst.map(f32::to_bits) == icon1.map(f32::to_bits)),
        "图标1 quad 在场（成本0 右沿+0.00625——内化链）"
    );
    assert!(
        em.texture_names.iter().any(|(_, n)| n == "ToolTipGoldIcon"),
        "图标1 皮肤名（名表游标 1）"
    );
    // 图标2 不在场（c+1=2 ≥ shown=2；链推至成本1 形＝游标不推进）。
    let cost1_tl = anchor_point_px(5, tf::COST_ANCHOR_X * UI_SCALE, 0.0, icon1);
    let cost1_rect = rect_from_point(3, cost1_tl, 0.0, frame.costs[1].height * UI_SCALE);
    let p2 = anchor_point_px(5, tf::ICON_STEP_X * UI_SCALE, 0.0, cost1_rect);
    let icon2 = rect_from_point(3, p2, side, side);
    assert!(
        !em.quads
            .iter()
            .any(|q| q.dst.map(f32::to_bits) == icon2.map(f32::to_bits)),
        "图标2 驻留（游标不推进面）"
    );
    // 成本文本色 0xfffed312（金）。
    let gold = argb_to_rgba(0xfffe_d312);
    assert!(
        em.quads.iter().any(|q| {
            q.texture == 7
                && q.color.map(|c| (c * 255.0).round() as u8)
                    == gold.map(|c| (c * 255.0).round() as u8)
        }),
        "成本渲染金色顶点色"
    );
    // 渲染2 重锚 rel=图标0（V2：shown≠0）；渲染3 rel=渲染2（name_flag=1）。
    let r2_tl = anchor_point_px(6, 0.0, tf::LINE_ANCHOR_Y * UI_SCALE, icon0);
    let r2_rect = [
        r2_tl[0],
        r2_tl[1],
        r2_tl[0] + tf::CTOR_WIDTH * UI_SCALE,
        r2_tl[1] + 0.02 * UI_SCALE,
    ];
    let r3_tl = anchor_point_px(6, 0.0, tf::LINE_ANCHOR_Y * UI_SCALE, r2_rect);
    let r3_rect = [
        r3_tl[0],
        r3_tl[1],
        r3_tl[0] + tf::CTOR_WIDTH * UI_SCALE,
        r3_tl[1] + 0.02 * UI_SCALE,
    ];
    let want2 = oracle_row(5, 4.0, MarkupAlign::Left, r2_rect, 0.02 * UI_SCALE);
    let want3 = oracle_row(7, 4.0, MarkupAlign::Left, r3_rect, 0.02 * UI_SCALE);
    assert_quads_subsequence(&em.quads, &want2, "行2 Line2（重锚 rel=图标0）");
    assert_quads_subsequence(&em.quads, &want3, "行3 Ubertip（重锚 rel=渲染2）");
    assert!(em.gaps.contains(&"cost_justify_unpinned_left_carried"));
    assert!(
        !em.gaps
            .contains(&"cost_render_ctor_anchor_chain_untranscribed"),
        "锚链内化＝缺口退役"
    );
}

/// 子序列 quad 对拍（成本/图标 quad 交织在行序之间）。
fn assert_quads_subsequence(got: &[DrawQuad], want: &[[f32; 4]], ctx: &str) {
    for w in want {
        assert!(
            got.iter()
                .any(|q| q.dst.map(f32::to_bits) == w.map(f32::to_bits)),
            "{ctx} 缺 dst={w:?}"
        );
    }
}

// ═══════════════════════════
// T9 纹理解析缺席面
// ═══════════════════════════

/// 解析缺席＝quad 抑制＋missing 记录（构建域不猜纹理）。
#[test]
fn tip_quads_texture_miss() {
    let mut frame = tf::TipFrame::construct(0x1234, 0).0;
    frame.width = 0.2199999988079071;
    frame.height = 0.07999999076128006;
    let env = TipQuadEnv {
        host_428_px: [500.0, 550.0, 800.0, 600.0],
        ui_scale: UI_SCALE,
        y_scale: Y_SCALE,
        provider: &FixedGlyphs,
        texture_of: &|_| None,
    };
    let em = tip_quads(&frame, &env);
    // ctor 写渲染3 " " ⇒ 字形 quad 在（不依赖纹理表）；纹理 quad（背景）被抑制。
    assert!(
        em.quads.iter().all(|q| q.texture == 7),
        "全缺纹理＝纹理 quad 零、字形 quad 保留"
    );
    // 缺席记录＝中块＋八边片（首见序；九宫后背景域两皮肤名）。
    let mut want_missing = vec!["ToolTipBackground".to_string()];
    for _ in 0..8 {
        want_missing.push("ToolTipBorder".to_string());
    }
    assert_eq!(em.missing_textures, want_missing, "缺席记录");
    assert!(em.texture_names.is_empty());
}

// ═══════════════════════════
// T10 勘误 K11（图标 0 锚 y 真值——E-0333 增补（HUD-EV5）§E/勘误表）
// ═══════════════════════════

/// EV3 摘要错值 0xbb83d70a=−0.0040234 修面：常量位型＝0xbb83126f（真值
/// −0.0040000001899898052，`0x6f384af1` 原始字节 `c7 44 24 04 6f 12 83 bb`；
/// static §2E 站引证＋§4 位型行＋K11 负结论「错值全镜像 .text imm32 恰
/// 0 站」）。
#[test]
fn k11_icon0_anchor_y_truth() {
    assert_eq!(tf::ICON0_ANCHOR_Y_BITS, 0xbb83_126f, "K11 位型钉");
    assert_eq!(
        tf::ICON0_ANCHOR_Y.to_bits(),
        0xbb83_126f,
        "f32 值与位型一致"
    );
    assert_eq!(
        tf::ICON0_ANCHOR_Y,
        -0.0040000001899898052f32,
        "K11 十进制真值"
    );
    assert_ne!(
        tf::ICON0_ANCHOR_Y.to_bits(),
        0xbb83_d70a,
        "EV3 错值位型退役（全镜像 0 站）"
    );
}
