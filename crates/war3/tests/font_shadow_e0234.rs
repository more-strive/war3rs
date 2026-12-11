//! E-0234① 阴影发射消费验收（2026-11-15 阴影刀，纯消费零新 E-ID）。
//!
//! 证据（全部既有在库）：
//! - **E-0234 事实①**（FUN_6f0dc380 提交端体）：**影先主后逐条目**交织
//!   （entry+0x1c 门——影 `6f0e35b0` 先发、主 pass 后发）；**影色=单色全
//!   条目共享**=`CONCAT13(ctx+0x2f 基 alpha 字节, ctx+0x30 影 RGB)`——
//!   alpha 恒基色、`|c` 逐顶点色不进影拷贝。
//! - **E-0224 事实②**（字段域；**归属 E-0339 勘正**）：FontShadowColor 0x173 颜色文法/
//!   FontShadowOffset 0x174 [EXPECT,RD_FLOAT,MASK_SET2×2]→def+0x1d8/+0x1dc→APPLY
//!   &0x90→FUN_6f0a9390→rt+0x210/+0x214（旧注「def+0x1e0/+0x1e4→&8→rt+0x208/
//!   +0x20c」系 E-0275 ⑥「名效倒挂」错案；影偏换算与发射行为不变）。
//! - **E-0224 事实①**（0310/0380 双模原语）：无上下文模式=`值×DAT_6fbbd354/
//!   358 后 FUN_6f0d0430(x)=符号×0.5 半元舍入取整`——Δpx=round-half-away
//!   （offset×比率）。
//! - **语料实证**（本刀侦察，E-0097② 计数对合）：主菜单六按钮文字+
//!   RealmSelect 文本全带 `FontShadowColor 0.0 0.0 0.0 0.9`+
//!   `FontShadowOffset 0.001 -0.001`（相对单位；y-up 系 y=−0.001=向下
//!   ⇒**右下 1px 阴影**：0.001×800=0.8→半元舍入 1）。
//!
//! 分档：①②无门；③④真档语料（Game.dll 哈希门+war3.mpq；缺失显式
//! skip-with-reason）；④发射端到端 `#[cfg(feature = "fontraster")]` 门内
//! （循 font_atlas_e0224 先例；无绝对像素锚——双实例对跑等值）。

mod common;

use common::sha256;
use std::path::Path;
use war3::render::frameui::{shadow_offset_e0234, shadow_quads_e0234, DrawQuad};

// ─────────────────────────
// ① 影偏换算（0310/0380 无上下文半元舍入链）
// ─────────────────────────

#[test]
fn shadow_offset_half_round_away() {
    // 语料值：0.001×800=0.8→1、−0.001×800=−0.8→−1（y-up 位移）。
    assert_eq!(shadow_offset_e0234([0.001, -0.001], 800.0), [1.0, -1.0]);
    // 零位移；|x|<0.5 不跨整（0.48+0.5=0.98→0；−0.48−0.5=−0.98→0）。
    assert_eq!(shadow_offset_e0234([0.0, 0.0], 800.0), [0.0, 0.0]);
    assert_eq!(shadow_offset_e0234([0.0006, -0.0006], 800.0), [0.0, 0.0]);
    // 半元舍入=away-from-zero：1.6→2、−2.4→−2；0.5 恰跨（0.5+0.5=1.0→1）。
    assert_eq!(shadow_offset_e0234([0.002, -0.003], 800.0), [2.0, -2.0]);
    assert_eq!(
        shadow_offset_e0234([0.000625, -0.000625], 800.0),
        [1.0, -1.0]
    );
    // 0x10000 高 ui_scale 悬崖护栏：舍入链对大值不溢出语义（(int) 域内）。
    assert_eq!(shadow_offset_e0234([1.0, -1.0], 800.0), [800.0, -800.0]);
}

// ─────────────────────────
// ② 交织发射（dc380 影先主后+单影色）
// ─────────────────────────

fn fake_quad(x: f32, tex: u32, color: [f32; 4]) -> DrawQuad {
    DrawQuad {
        dst: [x, 10.0, x + 8.0, 22.0],
        uv: [0.1, 0.2, 0.3, 0.4],
        uv_corners: None,
        texture: tex,
        color,
        frame_alpha: 0.75,
        z: None,
    }
}

#[test]
fn shadow_quads_interleave_color_offset() {
    let main = vec![fake_quad(0.0, 3, [0.5; 4]), fake_quad(10.0, 3, [0.25; 4])];
    let shadow_color = [0.0, 0.0, 0.0, 1.0];
    let out = shadow_quads_e0234(&main, [2.0, 3.0], shadow_color);
    assert_eq!(out.len(), 4, "影主交织=2×");
    // 序=影先主后逐字形（dc380 逐条目序）。
    for (i, (pair, m)) in out.chunks(2).zip(main.iter()).enumerate() {
        let sh = &pair[0];
        let mm = &pair[1];
        assert_eq!(sh.color, shadow_color, "影色单色（#{i}）");
        assert_eq!(
            sh.dst,
            [
                m.dst[0] + 2.0,
                m.dst[1] + 3.0,
                m.dst[2] + 2.0,
                m.dst[3] + 3.0
            ],
            "影=主+Δ（#{i}）"
        );
        assert_eq!(sh.uv, m.uv, "UV/纹理保真（#{i}）");
        assert_eq!(sh.texture, m.texture);
        assert_eq!(sh.frame_alpha, m.frame_alpha);
        assert_eq!(mm, m, "主 quad 原样（#{i}）——|c 顶点色不进影拷贝");
    }
}

// ─────────────────────────
// ③④ 真档语料
// ─────────────────────────

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// 语料树装载（MainMenuFrame；Game.dll 哈希门）。
fn menu_tree() -> Option<(
    war3::fdf::tree::FrameTree,
    war3::fdf::cframe::FrameArena,
    war3::fdf::cframe::FrameId,
)> {
    use war3::fdf::cframe::{def_node_from_tree, FrameArena, FrameId};
    use war3::fdf::dfa::Dfa;
    use war3::fdf::tree::{Definitions, FrameTree};
    use war3::fdf::value::ValueFaces;
    use war3::mpq::{crypt::CryptTable, Archive};
    use war3::pe::PeImage;
    let install = Path::new(INSTALL);
    let game = install.join("Game.dll");
    if !game.exists() || !install.join("war3.mpq").exists() {
        eprintln!("skip-with-reason: 真档语料缺失（Game.dll/war3.mpq）");
        return None;
    }
    let data = std::fs::read(&game).expect("Game.dll 读取");
    assert_eq!(hex(&sha256(&data)), GAME_DLL_SHA256, "Game.dll 哈希门");
    let pe = PeImage::parse(&data).expect("PE");
    let dfa = Dfa::from_pe(&pe).expect("DFA");
    let faces = ValueFaces::from_pe(&pe).expect("ValueFaces");
    let crypt = CryptTable::new();
    let mut archive = Archive::open(&install.join("war3.mpq")).expect("mpq");
    let toc = archive
        .read_file(&crypt, b"UI\\FrameDef\\FrameDef.toc")
        .expect("toc");
    let mut paths: Vec<String> = std::str::from_utf8(&toc)
        .expect("TOC UTF-8")
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    paths.extend(
        [
            "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
            "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
            "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
        ]
        .map(str::to_owned),
    );
    let defs = Definitions::from_archive(&mut archive, &crypt, &paths).expect("语料装载");
    let compiler = defs.compiler().expect("编译器");
    let tree: FrameTree = compiler
        .build("MainMenuFrame", &dfa, &faces)
        .expect("MainMenuFrame 树");
    let def_root = def_node_from_tree(&tree, tree.root());
    let mut arena = FrameArena::new();
    let root: FrameId = arena.build_from_defs(&def_root);
    Some((tree, arena, root))
}

fn nums(node: &war3::fdf::tree::Node, name: &str) -> Option<Vec<f32>> {
    node.properties
        .iter()
        .rev()
        .find(|p| p.name == name)
        .map(|p| {
            p.values
                .iter()
                .filter_map(|v| match v {
                    war3::fdf::Value::Num(s) => s.parse::<f32>().ok(),
                    _ => None,
                })
                .collect()
        })
}

/// 语料阴影声明锚（E-0234① 门+参数面消费的输入侧）：主菜单按钮文字全带
/// 影色 [0,0,0,0.9]+影偏 [0.001,−0.001]；色/偏移恒成对（门=FontShadowColor
/// 在场的语料实证无反例）。
#[test]
fn corpus_shadow_declarations() {
    let Some((tree, _arena, _root)) = menu_tree() else {
        return;
    };
    let sp = tree
        .nodes()
        .iter()
        .find(|n| n.name.as_deref() == Some("SinglePlayerButtonText"))
        .expect("SinglePlayerButtonText 节点");
    let color = nums(sp, "FontShadowColor").expect("FontShadowColor");
    let offset = nums(sp, "FontShadowOffset").expect("FontShadowOffset");
    assert_eq!(color, vec![0.0, 0.0, 0.0, 0.9], "影色语料锚（黑 α0.9）");
    assert_eq!(offset, vec![0.001, -0.001], "影偏语料锚（右下 1px）");
    // 色在场 ⇒ 偏移在场（成对不变量；门=色声明）。
    let mut with_color = 0usize;
    let mut pairs = 0usize;
    for n in tree.nodes() {
        if n.text.is_some() && nums(n, "FontShadowColor").is_some() {
            with_color += 1;
            if nums(n, "FontShadowOffset").is_some() {
                pairs += 1;
            }
        }
    }
    assert!(with_color >= 8, "主菜单带影文本帧量级（实得 {with_color}）");
    assert_eq!(with_color, pairs, "色/偏移恒成对（语料无反例）");
}

/// 端到端：emit_screen_text_quads 阴影交织序（影先主后逐字形；影=主+右下
/// 1px 屏幕 Δ；影色=黑+基 alpha；主 quad 逐位保留）。双实例对跑等值
/// （无绝对像素锚纪律）。
#[cfg(feature = "fontraster")]
#[test]
fn corpus_shadow_emission_interleave() {
    use war3::fdf::layout::LayoutRect;
    use war3::font::raster::{FreetypeLibrary, GlyphAtlas, GlyphCache};
    use war3::mpq::{crypt::CryptTable, Archive};
    use war3::render::atlas::{emit_screen_text_quads, AtlasGlyphProvider};

    let Some((tree, arena, root)) = menu_tree() else {
        return;
    };
    // FRIZQT 真档（font_emit_e0224 同锚）。
    let crypt = CryptTable::new();
    let mut arch = Archive::open(&Path::new(INSTALL).join("war3.mpq")).expect("mpq");
    let ttf = arch
        .read_file(&crypt, b"Fonts\\FRIZQT__.TTF")
        .expect("FRIZQT");
    let lib: &'static FreetypeLibrary = Box::leak(Box::new(FreetypeLibrary::init().expect("FT")));
    let cache = std::cell::RefCell::new(GlyphCache::new(
        lib.new_memory_face(ttf.clone()).expect("face"),
    ));
    let atlas = std::cell::RefCell::new(GlyphAtlas::default());
    let run = |cache: &std::cell::RefCell<GlyphCache<'static>>,
               atlas: &std::cell::RefCell<GlyphAtlas>| {
        let provider = AtlasGlyphProvider::new(cache, atlas, 0);
        emit_screen_text_quads(
            &arena,
            &tree,
            root,
            LayoutRect {
                c: [0.0, 0.0, 600.0, 800.0],
            },
            800.0,
            1.0,
            &provider,
            None,
            None,
        )
    };
    let emit = run(&cache, &atlas);
    assert!(emit.frames_emitted > 0, "屏发射非空");
    // 影对结构：影（黑+基 alpha 1.0）⇒ 次位主 quad=同 UV/纹理、dst=影−(+1,+1)
    //（FDF y=−0.001→y-up −1→屏幕 y-down +1：Δ屏幕=[+1,+1]）。
    let mut shadow_pairs = 0usize;
    for i in 0..emit.quads.len().saturating_sub(1) {
        let q = &emit.quads[i];
        if q.color[0] == 0.0 && q.color[1] == 0.0 && q.color[2] == 0.0 && q.color[3] == 1.0 {
            let m = &emit.quads[i + 1];
            assert_eq!(m.uv, q.uv, "影/主同 UV（#{i}）");
            assert_eq!(m.texture, q.texture, "影/主同纹理（#{i}）");
            for (a, b) in m.dst.iter().zip(q.dst.iter()) {
                assert!(
                    ((b - a) - 1.0).abs() < 1e-4,
                    "影=主+右下 1px（#{i}）：{:?} vs {:?}",
                    q.dst,
                    m.dst
                );
            }
            assert_ne!(m.color, q.color, "主=基色非影色（#{i}）");
            shadow_pairs += 1;
        }
    }
    assert!(
        shadow_pairs >= 8,
        "主菜单影对量级（实得 {shadow_pairs}）——按钮文字全带影"
    );
    // 双实例对跑等值。
    let cache2 = std::cell::RefCell::new(GlyphCache::new(lib.new_memory_face(ttf).expect("face2")));
    let atlas2 = std::cell::RefCell::new(GlyphAtlas::default());
    let emit2 = run(&cache2, &atlas2);
    assert_eq!(emit, emit2, "双跑 quad 序逐值同值");
}
