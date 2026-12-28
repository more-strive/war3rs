//! 屏 11 `GameChatroom` 局名行（`GameNameLabel`/`GameNameValue`）验收套件
//! （E-0331 增补 GAMENAME-EV 消费刀，2026-12-15 用户报障「大厅游戏名字排版不对」修复窗）。
//!
//! 证据（在库／本窗登记）：`docs/evidence/e0331.md` 增补 GAMENAME-EV、
//! `evidence/summaries/e0331s-chatroom-gamename.txt`（146/146 PASS）。
//!
//! 覆盖：
//! - T0：Game.dll / 三档 FDF / 摘要字节身份门；
//! - T1：FDF 原文（GameChatroom 两帧＋StandardTemplates 两模板＋GlobalStrings 两键）；
//! - T2：编译树（标签文本「游戏名字：」、值帧无静态文本、值帧模板色/字号/JUSTIFYRIGHT）；
//! - T3：`game_name_display_text` 估测路径向量（`FUN_6f2a2540` 截断省略体）；
//! - T4：叠层接线——`LanChatroomState::build_render_overlay` 写 `GameNameValue` 运行期文本；
//! - T5（`fontraster` 门内）：出字＝右对齐、与标签同行、白字影 1px。

use std::path::{Path, PathBuf};

use war3::fdf::cframe::{def_node_from_tree, FrameArena, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::{LayoutRect, UiScale};
use war3::fdf::tree::{Definitions, FrameTree, TreeCompiler};
use war3::fdf::value::ValueFaces;
use war3::glue::builders::builder;
use war3::glue::lansession::format_lan_game_name;
use war3::glue::screenmgr::GlueMgr;
use war3::loader::installroot::open_install_root_default;
use war3::menuflow::lan::gamename::{
    game_name_display_text, GAME_NAME_DST_CAP, GAME_NAME_LABEL, GAME_NAME_VALUE,
};
use war3::menuflow::lan::LanChatroomState;
use war3::menuflow::maplist::SkirmishMapListState;
use war3::mpq::chain::{ArchiveChain, OpenedFile};
use war3::pe::PeImage;
use war3::render::frameui::{layout_px_rects_with_widgets_xy, WidgetRenderOverlay};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const SUMMARY_REL: &str = "evidence/summaries/e0331s-chatroom-gamename.txt";
const SUMMARY_SHA256: &str = "2c772dec618fc2a90edf9fe3501404187e7161d3aedd8deba5c223f1f3221694";
const FDF_CHATROOM: (&str, usize, &str) = (
    "UI\\FrameDef\\Glue\\GameChatroom.fdf",
    3520,
    "7e804da84514766625f0f36898dedf21e30ed899a793907a208d3e465521a3fd",
);
const FDF_STD: (&str, usize, &str) = (
    "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
    42_243,
    "5abcba7ab502e5bb5f703eb6e6428aa557f675a4e626049b56fbf256c0c3d73a",
);
const FDF_GS: (&str, usize, &str) = (
    "UI\\FrameDef\\GlobalStrings.fdf",
    69_972,
    "8f15e34c8b05a915daa4c3f55c5e00b5eaae6f5a792992a88056ab09bd9552d7",
);
const HOST: LayoutRect = LayoutRect {
    c: [0.0, 0.0, 600.0, 800.0],
};
const UI_SCALE: f32 = 1000.0;

fn hex(bytes: &[u8]) -> String {
    use sha_impl::sha256;
    let d = sha256(bytes);
    let mut s = String::with_capacity(64);
    for b in d {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

mod sha_impl {
    pub fn sha256(data: &[u8]) -> [u8; 32] {
        const K: [u32; 64] = [
            0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
            0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
            0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
            0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
            0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
            0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
            0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
            0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
            0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
            0xc67178f2,
        ];
        let mut h: [u32; 8] = [
            0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
            0x5be0cd19,
        ];
        let mut msg = data.to_vec();
        let bitlen = (data.len() as u64) * 8;
        msg.push(0x80);
        while msg.len() % 64 != 56 {
            msg.push(0);
        }
        msg.extend_from_slice(&bitlen.to_be_bytes());
        for chunk in msg.chunks_exact(64) {
            let mut w = [0u32; 64];
            for (i, word) in chunk.chunks_exact(4).enumerate() {
                w[i] = u32::from_be_bytes(word.try_into().unwrap());
            }
            for i in 16..64 {
                let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
                let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
                w[i] = w[i - 16]
                    .wrapping_add(s0)
                    .wrapping_add(w[i - 7])
                    .wrapping_add(s1);
            }
            let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
                (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
            for i in 0..64 {
                let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
                let ch = (e & f) ^ (!e & g);
                let t1 = hh
                    .wrapping_add(s1)
                    .wrapping_add(ch)
                    .wrapping_add(K[i])
                    .wrapping_add(w[i]);
                let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
                let maj = (a & b) ^ (a & c) ^ (b & c);
                let t2 = s0.wrapping_add(maj);
                hh = g;
                g = f;
                f = e;
                e = d.wrapping_add(t1);
                d = c;
                c = b;
                b = a;
                a = t1.wrapping_add(t2);
            }
            h[0] = h[0].wrapping_add(a);
            h[1] = h[1].wrapping_add(b);
            h[2] = h[2].wrapping_add(c);
            h[3] = h[3].wrapping_add(d);
            h[4] = h[4].wrapping_add(e);
            h[5] = h[5].wrapping_add(f);
            h[6] = h[6].wrapping_add(g);
            h[7] = h[7].wrapping_add(hh);
        }
        let mut out = [0u8; 32];
        for (i, v) in h.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&v.to_be_bytes());
        }
        out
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

struct Corpus {
    dfa: Dfa,
    faces: ValueFaces,
    compiler: TreeCompiler,
    chain: ArchiveChain,
    gamedir: PathBuf,
}

fn load_corpus() -> Option<Corpus> {
    let root_dir = Path::new(CORPUS);
    if !root_dir.is_dir() {
        return None;
    }
    let gamedir_str = format!("{}\\", root_dir.canonicalize().ok()?.to_string_lossy());
    let mut chain = ArchiveChain::new();
    let opened = open_install_root_default(&gamedir_str, &mut chain).ok()?;
    let gamedir = PathBuf::from(opened.root.base());
    let game_dll_bytes = std::fs::read(gamedir.join("Game.dll")).ok()?;
    assert_eq!(hex(&game_dll_bytes), GAME_DLL_SHA256);
    let pe = PeImage::parse(&game_dll_bytes).ok()?;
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
    Some(Corpus {
        dfa,
        faces,
        compiler,
        chain,
        gamedir,
    })
}

fn build_host_screen(corpus: &Corpus, screen: u8) -> Option<(FrameArena, FrameTree, FrameId)> {
    let name = builder(screen as usize)?.frame_def;
    let tree = corpus
        .compiler
        .build(name, &corpus.dfa, &corpus.faces)
        .ok()?;
    let node = def_node_from_tree(&tree, tree.root());
    let mut mgr = GlueMgr::new();
    mgr.set_ready();
    let root = mgr.build_screen(screen, Some(&node)).ok()?;
    mgr.set_screen(screen, 0).ok()?;
    Some((mgr.arena, tree, FrameId(root)))
}

fn frame_of(arena: &FrameArena, root: FrameId, name: &str) -> FrameId {
    SkirmishMapListState::find_descendant_by_name(arena, root, name)
        .unwrap_or_else(|| panic!("屏 11 帧缺席：{name}"))
}

#[cfg_attr(not(feature = "fontraster"), allow(dead_code))]
fn rect_of(arena: &FrameArena, rects: &[(FrameId, [f32; 4])], name: &str) -> Option<[f32; 4]> {
    rects
        .iter()
        .find_map(|&(fid, r)| (arena.body(fid).fdf_name.as_deref() == Some(name)).then_some(r))
}

#[cfg_attr(not(feature = "fontraster"), allow(dead_code))]
fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1e-2
}

// ───────────────────────── T0/T1/T2 ─────────────────────────

#[test]
fn t0_identity_gates() {
    let Some(mut corpus) = load_corpus() else {
        println!("SKIP t0: corpus missing ({CORPUS})");
        return;
    };
    for (anchor, what) in [
        (FDF_CHATROOM, "GameChatroom.fdf（War3xLocal）"),
        (FDF_STD, "StandardTemplates.fdf（War3xLocal）"),
        (FDF_GS, "GlobalStrings.fdf（War3Patch 生效档）"),
    ] {
        let got = read_mpq(&mut corpus.chain, &corpus.gamedir, anchor.0);
        assert_eq!(got.len(), anchor.1, "{what} 字节数锚");
        assert_eq!(hex(&got), anchor.2, "{what} sha256 锚");
    }
    let summary =
        std::fs::read(Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")).join(SUMMARY_REL))
            .expect("读摘要");
    // 工作树 CRLF -> LF 归一待哈希（摘要登记值为 LF blob）。
    let summary_lf: Vec<u8> = summary.iter().copied().filter(|&c| c != b'\r').collect();
    assert_eq!(hex(&summary_lf), SUMMARY_SHA256, "e0331s 摘要 sha256 锚");
    let st = String::from_utf8_lossy(&summary).into_owned();
    assert!(st.contains("PASS=146 FAIL=0"), "摘要全绿行");
    assert!(
        st.contains("截断省略体 @0x6f2bd204 | call 0x6f2a2540"),
        "摘要含截断调用钉"
    );
    assert!(st.contains("退位环 混排"), "摘要含退位混排向量");
}

#[test]
fn t1_fdf_facts_and_compiled_tree() {
    let Some(corpus) = load_corpus() else {
        println!("SKIP t1: corpus missing ({CORPUS})");
        return;
    };
    let (arena, tree, root) = build_host_screen(&corpus, 11).expect("屏 11 宿主树");
    let lab_fid = frame_of(&arena, root, GAME_NAME_LABEL);
    let val_fid = frame_of(&arena, root, GAME_NAME_VALUE);
    assert_ne!(lab_fid, val_fid);

    let node_of = |name: &str| {
        tree.nodes()
            .iter()
            .find(|n| n.name.as_deref() == Some(name))
            .expect(name)
            .clone()
    };
    let label = node_of(GAME_NAME_LABEL);
    let value = node_of(GAME_NAME_VALUE);

    // 标签文本＝GlobalStrings zh-CN 展开值；值帧无静态 Text。
    assert_eq!(
        label.text.as_ref().map(|t| t.value.as_str()),
        Some("游戏名字：")
    );
    assert!(
        value.text.is_none()
            || value
                .text
                .as_ref()
                .is_some_and(|t| t.value.trim().is_empty())
    );

    let prop = |n: &war3::fdf::tree::Node, k: &str| {
        n.properties
            .iter()
            .rev()
            .find(|p| p.name == k)
            .map(|p| p.values.clone())
            .expect(k)
    };
    // 模板继承：字号 0.013／FIXEDSIZE／竖直 MIDDLE／JUSTIFYRIGHT（值帧覆写模板 LEFT）。
    let ff = prop(&value, "FrameFont");
    assert!(
        matches!(&ff[1], war3::fdf::Value::Num(s) if (s.parse::<f32>().unwrap() - 0.013).abs() < 1e-6)
    );
    let jh = prop(&value, "FontJustificationH");
    assert!(
        matches!(&jh[0], war3::fdf::Value::Ident(s) if s == "JUSTIFYRIGHT"),
        "GameNameValue JUSTIFYRIGHT: {jh:?}"
    );
    let jv = prop(&value, "FontJustificationV");
    assert!(matches!(&jv[0], war3::fdf::Value::Ident(s) if s == "JUSTIFYMIDDLE"));
    let fl = prop(&value, "FontFlags");
    assert!(matches!(&fl[0], war3::fdf::Value::Str(s) if s == "FIXEDSIZE"));
    let col = prop(&value, "FontColor");
    for (got, want) in col.iter().zip([1.0f32, 1.0, 1.0, 1.0]) {
        assert!(
            matches!(got, war3::fdf::Value::Num(s) if (s.parse::<f32>().unwrap() - want).abs() < 1e-6)
        );
    }
    // 布局：值帧 TOPLEFT←标签 TOPLEFT (0,0)，两帧同宽 0.234375。
    assert!(matches!(value.layout.width, Some(w) if (w - 0.234375).abs() < 1e-6));
    assert!(matches!(label.layout.width, Some(w) if (w - 0.234375).abs() < 1e-6));
}

// ───────────────────────── T3 ─────────────────────────

#[test]
fn t3_display_text_estimate_vectors() {
    let Some(corpus) = load_corpus() else {
        println!("SKIP t3: corpus missing ({CORPUS})");
        return;
    };
    let (_arena, tree, _root) = build_host_screen(&corpus, 11).expect("屏 11 宿主树");
    let value = tree
        .nodes()
        .iter()
        .find(|n| n.name.as_deref() == Some(GAME_NAME_VALUE))
        .expect("GameNameValue 节点")
        .clone();
    let us = UiScale::uniform(UI_SCALE);
    let frame_w = 0.234375;
    let label_w = 5.0 * 0.013; // 5 码点「游戏名字：」估测宽（0.55/1.0 × 0.013 均需逐字）
                               // 标签宽实测估测：5 个非 ASCII × 0.013 = 0.065。
    let disp = |s: &str| game_name_display_text(s, frame_w, label_w, us, &value, None);
    assert_eq!(disp(""), "");
    // 29 B 合法串：11 码点宽 0.143 ≤ 0.169375 ⇒ 放得下原样。
    assert_eq!(disp("当地局域网内的游戏 ("), "当地局域网内的游戏 (");
    // 45 B：fit 13 码点（0.169）⇒ 截断支退位三轮 ⇒「当地局域网内的游戏...」。
    assert_eq!(
        disp("当地局域网内的游戏 (愤怒小仙儿)"),
        "当地局域网内的游戏..."
    );
    // 69 B：fit 13 码点、bytes 39 ≥ cap 0x20 钳 31 ⇒ 退位三轮 ⇒「当地局域网内的游...」。
    assert_eq!(
        disp("当地局域网内的游戏非常长的测试名字名字名字名字"),
        "当地局域网内的游..."
    );
    // 28 B ASCII：fit 23 码点（23×0.00715=0.16445）⇒ 退位三轮 ⇒ 20 字符 + "..."。
    assert_eq!(
        disp("abcdefghijklmnopqrstuvwxyzab"),
        "abcdefghijklmnopqrst..."
    );
    // 54 B 中文：fit 13 码点 ⇒ 退位三轮 ⇒ 10 字 + "..."。
    assert_eq!(
        disp("中文测试样例中文测试样例中文测试样例"),
        "中文测试样例中文..."
    );
    // 正字：cap 常量＝slot55 push 0x20。
    assert_eq!(GAME_NAME_DST_CAP, 0x20);
}

// ───────────────────────── T4 ─────────────────────────

#[test]
fn t4_overlay_wiring_runtime_text() {
    let Some(corpus) = load_corpus() else {
        println!("SKIP t4: corpus missing ({CORPUS})");
        return;
    };
    let (arena, tree, root) = build_host_screen(&corpus, 11).expect("屏 11 宿主树");
    let vfid = frame_of(&arena, root, GAME_NAME_VALUE);
    let lfid = frame_of(&arena, root, GAME_NAME_LABEL);

    let mut chat = LanChatroomState::default();
    chat.open_hosted(
        "当地局域网内的游戏 (%s)",
        "愤怒小仙儿",
        None,
        None,
        0x648,
        1,
        8,
    );
    // 产品 String 局名：31 B 码点边界回落 ⇒ 29 B「当地局域网内的游戏 (」。
    assert_eq!(chat.game_name, "当地局域网内的游戏 (");
    let ov = chat.build_render_overlay(&arena, &tree, root, HOST, UI_SCALE);
    assert_eq!(
        ov.runtime_text.get(&vfid).map(|r| r.text.as_str()),
        Some("当地局域网内的游戏 ("),
        "默认 zh-CN 局名：值帧运行期文本＝全串（放得下）"
    );
    assert!(ov.runtime_text.get(&lfid).is_none(), "标签帧不进覆写表");
    // 覆写表项 valign=None（沿用 FDF JUSTIFYMIDDLE）。
    assert_eq!(ov.runtime_text.get(&vfid).unwrap().valign, None);

    // 超宽局名（直接注入）：截断省略体经叠层落值帧。
    chat.game_name = "当地局域网内的游戏非常长的测试名字名字名字名字".to_string();
    let ov2 = chat.build_render_overlay(&arena, &tree, root, HOST, UI_SCALE);
    assert_eq!(
        ov2.runtime_text.get(&vfid).map(|r| r.text.as_str()),
        Some("当地局域网内的游...")
    );

    // 空局名：恒写空串（SetText 无条件，cmovz 空串支同果）。
    chat.game_name.clear();
    let ov3 = chat.build_render_overlay(&arena, &tree, root, HOST, UI_SCALE);
    assert_eq!(
        ov3.runtime_text.get(&vfid).map(|r| r.text.as_str()),
        Some("")
    );

    // format_lan_game_name 一致性锚（31 字节码点边界回落）。
    assert_eq!(
        format_lan_game_name("当地局域网内的游戏 (%s)", "愤怒小仙儿"),
        "当地局域网内的游戏 ("
    );
}

// ───────────────────────── T5（fontraster 门内）─────────────────────────

#[cfg(feature = "fontraster")]
mod gated {
    use super::*;
    use std::cell::RefCell;

    use war3::font::raster::{FreetypeLibrary, GlyphAtlas, GlyphCache};
    use war3::mpq::{crypt::CryptTable, Archive};
    use war3::render::frameui::{
        font_pixel_height_e0224, text_markup_quads_e0224_anchored, MarkupVAlign,
    };
    use war3::render::{emit_screen_text_quads_with_state, AtlasGlyphProvider};

    const FRIZQT: (&str, usize, &str) = (
        "Fonts\\FRIZQT__.TTF",
        62_316,
        "8f798feb09a0e9dc97daf0a54b52a9a1a7b4cf7103fcb2aa1566ab36ac4dc41c",
    );
    const DFST: (&str, usize, &str) = (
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
        let crypt = CryptTable::new();
        let mut arch = Archive::open(&path).unwrap_or_else(|e| panic!("war3.mpq open {e:?}"));
        let mut read = |(inner, len, sha): (&str, usize, &str)| -> Vec<u8> {
            let data = arch
                .read_file(&crypt, inner.as_bytes())
                .unwrap_or_else(|e| panic!("read {inner}: {e:?}"));
            assert_eq!(data.len(), len, "{inner} 字节数锚");
            assert_eq!(hex(&data), sha, "{inner} sha256 锚");
            data
        };
        let frizqt = read(FRIZQT);
        let dfst = read(DFST);
        let lib = Box::leak(Box::new(FreetypeLibrary::init().expect("FT init")));
        let cache = Box::leak(Box::new(RefCell::new(GlyphCache::new(
            lib.new_memory_face(frizqt.to_vec()).expect("frizqt face"),
        ))));
        let cjk = Box::leak(Box::new(RefCell::new(GlyphCache::new(
            lib.new_memory_face(dfst.to_vec()).expect("dfst face"),
        ))));
        let atlas = Box::leak(Box::new(RefCell::new(GlyphAtlas::new(512))));
        Some(Faces {
            main: cache,
            cjk,
            atlas,
        })
    }

    /// T5：`GameNameValue` 运行期文本出字＝白字、右对齐贴帧右缘、与标签同一行（y 中线重合）、
    /// 影右下一像素；对齐锚矩形＝值帧矩形。
    #[test]
    fn t5_value_quads_right_aligned_same_row_as_label() {
        let Some(f) = faces() else {
            return;
        };
        let Some(corpus) = load_corpus() else {
            println!("SKIP t5: corpus missing ({CORPUS})");
            return;
        };
        let (arena, tree, root) = build_host_screen(&corpus, 11).expect("屏 11 宿主树");
        let p = f.provider();
        let us = UiScale::uniform(UI_SCALE);
        let mut chat = LanChatroomState::default();
        chat.open_hosted(
            "当地局域网内的游戏 (%s)",
            "愤怒小仙儿",
            None,
            None,
            0x648,
            1,
            8,
        );
        chat.game_name = "当地局域网内的游...".to_string();
        let ov = chat.build_render_overlay(&arena, &tree, root, HOST, UI_SCALE);
        let rects = layout_px_rects_with_widgets_xy(&arena, &tree, root, HOST, us, &ov);
        let vr = rect_of(&arena, &rects, GAME_NAME_VALUE).expect("值帧矩形");
        let lr = rect_of(&arena, &rects, GAME_NAME_LABEL).expect("标签帧矩形");
        let cy = (lr[1] + lr[3]) * 0.5;
        println!(
            "T5 label=[{:.1},{:.1},{:.1},{:.1}] value=[{:.1},{:.1},{:.1},{:.1}]",
            lr[0], lr[1], lr[2], lr[3], vr[0], vr[1], vr[2], vr[3]
        );
        // 两帧同宽同列、值帧顶对齐标签顶（同一行）。
        assert!(close(vr[0], lr[0]) && close(vr[2], lr[2]), "两帧同列同宽");
        assert!(close(vr[1], lr[1]), "值帧 TOPLEFT 对齐标签 TOPLEFT");

        let emit = |runtime_text: Option<&war3::render::frameui::RuntimeTextMap>| {
            emit_screen_text_quads_with_state(
                &arena,
                &tree,
                root,
                HOST,
                UI_SCALE,
                1.0,
                &p,
                None,
                None,
                &[],
                runtime_text,
            )
        };
        let base = emit(None);
        let with = emit(Some(&ov.runtime_text));
        assert!(
            with.frames_emitted > base.frames_emitted,
            "覆写后出字帧数增加"
        );

        let region = |q: &war3::render::DrawQuad| {
            q.dst[0] >= lr[0] - 2.0
                && q.dst[2] <= lr[2] + 4.0
                && q.dst[1] >= cy - 25.0
                && q.dst[3] <= cy + 25.0
        };
        let in_region: Vec<&war3::render::DrawQuad> =
            with.quads.iter().filter(|q| region(q)).collect();
        let white = [1.0f32, 1.0, 1.0, 1.0];
        let is_gold = |q: &war3::render::DrawQuad| {
            q.color == [252.0 / 255.0, 210.0 / 255.0, 17.0 / 255.0, 1.0]
        };
        let white_main: Vec<&&war3::render::DrawQuad> =
            in_region.iter().filter(|q| q.color == white).collect();
        let black_shadow: Vec<&&war3::render::DrawQuad> = in_region
            .iter()
            .filter(|q| {
                q.color[0] == 0.0
                    && q.color[1] == 0.0
                    && q.color[2] == 0.0
                    && close(q.color[3], 1.0)
            })
            .collect();
        // 标签（金）与值（白）都在同一区域：标签「游戏名字：」=5 字形，值「当地局域网内的游...」=8 中文字 + 3 句点。
        let gold: Vec<&&war3::render::DrawQuad> = in_region.iter().filter(|q| is_gold(q)).collect();
        assert_eq!(gold.len(), 5, "标签主字形 = 5（游戏名字：）");
        assert_eq!(white_main.len(), 11, "值帧主字形 = 8 中文字 + 3 句点");
        // 影 quad（黑）同数：标签 5 + 值 11 = 16。
        assert_eq!(
            black_shadow.len(),
            gold.len() + white_main.len(),
            "影 quad 同数 = 标签 5 + 值 11"
        );

        // 期望向量：右对齐（JUSTIFYRIGHT）＋竖直居中（MIDDLE）＋白字＋模板字号 0.013，锚矩形＝帧矩形。
        // 值帧布局矩形（走查侧空文本最小高）在出字镜像内按运行期文本自适应＝与标签同列同行同高。
        let flags = war3::font::fontflags_flag("FIXEDSIZE").expect("FIXEDSIZE 旗名");
        let font_size = font_pixel_height_e0224(0.013 * UI_SCALE, 1.0);
        let frame_h = war3::font::textblock::ctx_line_height(
            war3::font::textblock::line_height_source(flags, 0),
            font_size as f32,
            font_size as f32,
            1.0,
        );
        let exp = text_markup_quads_e0224_anchored(
            "当地局域网内的游...",
            font_size,
            flags,
            war3::font::MarkupAlign::Right,
            MarkupVAlign::Middle,
            (lr[2] - lr[0]) + 0.75,
            white,
            lr,
            frame_h,
            1.0,
            0.0,
            &p.face_view(true),
        );
        assert_eq!(exp.len(), 11, "期望向量 11 字形");
        for (g, e) in white_main.iter().zip(&exp) {
            for k in 0..4 {
                assert!(
                    close(g.dst[k], e.dst[k]),
                    "值帧 quad 落位 [{k}] got {:?} exp {:?}",
                    g.dst,
                    e.dst
                );
                assert!(close(g.uv[k], e.uv[k]), "值帧 quad UV [{k}]");
            }
        }
        // 右对齐：最右字形贴帧右缘（≤ 帧右 + 1，且不在左半）。
        let rightmost = white_main.iter().map(|q| q.dst[2]).fold(f32::MIN, f32::max);
        assert!(
            rightmost <= lr[2] + 1.5 && rightmost >= lr[2] - 20.0,
            "最右字形右缘 {:.2} vs 帧右缘 {:.2}",
            rightmost,
            lr[2]
        );
        // 影：每个白主字形右下一像素各有一枚黑影 quad（alpha=基色 alpha=1.0）。
        for m in &white_main {
            let sh = black_shadow
                .iter()
                .find(|q| close(m.dst[0] + 1.0, q.dst[0]) && close(m.dst[1] + 1.0, q.dst[1]));
            assert!(sh.is_some(), "主字形缺右下一像素影 quad");
        }
        // 字形纵向落在标签行带附近（同一行不折）。
        assert!(
            white_main
                .iter()
                .all(|q| q.dst[1] >= lr[1] - 8.0 && q.dst[3] <= lr[3] + 8.0),
            "值帧字形不出标签行带"
        );
    }
}
