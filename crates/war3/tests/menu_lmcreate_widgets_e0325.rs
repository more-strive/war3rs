//! LMCREATE-W 验收套件（屏 9 `LocalMultiplayerCreate`：滑条／速度值文字／合成纯色载体；
//! 2026-12-06 纯消费写码窗）。任务记录 `.zcode/plans/menu-lmcreate-widgets-20261206.md`
//! 「证据契约」K1–K5 的验收向量。
//!
//! 证据（全部在库，零新取证）：E-0315 事实③＋契约 C3（`CSlider` ctor 缺省／Thumb 偏移
//! `vt[69] 0x6f0ab140`／鼠标 `FUN_6f0ab440`）、E-0325 ③（屏 9 `FUN_6f2e6440` 四键表→
//! `GameSpeedValue`）、E-0331 事实①（屏 9 slot55 入屏序内 `call 0x6f2e6440`）、E-0275④
//! （`SetText`→运行期文本覆写承载）、E-0223⑤×E-0234（AlphaMode/BLEND 档 2）、E-0317④／
//! E-0315⑤（载体所承载的 ARGB 半透色）。
//!
//! 原版文件数据锚（直读生效 MPQ 链，sha256 钉身份）：
//! - `UI\FrameDef\Glue\LocalMultiplayerCreate.fdf`（`SliderMinValue 0/SliderMaxValue 2/
//!   SliderInitialValue 2/SliderStepSize 1`，拇指 `Width 0.016`，`GameSpeedValue` 无静态
//!   `Text`、`LEFT→GameSpeedSlider RIGHT 0.015`）；
//! - `UI\FrameDef\Glue\StandardTemplates.fdf`（`StandardLabelTextTemplate`：`MasterFont 0.013`、
//!   `JUSTIFYLEFT/JUSTIFYMIDDLE/FIXEDSIZE`、`FontColor 0.99 0.827 0.0705 1.0`）；
//! - `UI\FrameDef\GlobalStrings.fdf`（zh-CN：`FAST 快`／`NORMAL 普通`／`SLOW 慢`）。
//!
//! 覆盖：
//! - T0：Game.dll 哈希门＋三档 FDF 字节身份＋E-0331 摘要 blob 锚；
//! - T1（K3）：FDF apply 后滑条态／入屏标签；无 FDF＝ctor 缺省；
//! - T2（K1）：拇指偏移三值与拇指帧矩形；
//! - T3（K2）：鼠标点选／拖动向量（档位界 55.3125／165.9375）与矩形外不命中；
//! - T4（K4）：运行期文本覆写表项随值变；帧无静态文本；
//! - T5（K4，`fontraster` 门内）：出字＝模板字号的 anchored 发射逐 quad 相等、单行不折；
//! - T6（K5，WARP）：纯色载体混合＝RGB 档 2 同式＋α 覆盖累加（两段合成对单段结果等价）。
//!
//! `FrameVisual::append` 的载体档断言在库内 `menuflow::runtime` 单测
//! （`frame_composition_solid_fill_carrier_uses_fill_blend_mode`——`pub(crate)` 面）。
//!
//! 语料门：testdata 安装根缺席即 skip（带原因行，不静默）；WARP 不可得时 T6 打
//! `SKIP_ENV` 空转绿（与 `render_direct_e0216` 同口径）。

use std::path::{Path, PathBuf};

use war3::fdf::cframe::{def_node_from_tree, FrameArena, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::LayoutRect;
use war3::fdf::tree::{Definitions, FrameTree, TreeCompiler};
use war3::fdf::value::ValueFaces;
use war3::glue::builders::builder;
use war3::glue::lansession::game_speed_key;
use war3::glue::screenmgr::GlueMgr;
use war3::glue::teamsetup::AdvancedOptionsState;
use war3::glue::widgets::{SliderLayout, SliderState};
use war3::loader::installroot::open_install_root_default;
use war3::menuflow::lan::LanCreateExtras;
use war3::menuflow::maplist::SkirmishMapListState;
use war3::mpq::chain::{ArchiveChain, OpenedFile};
use war3::pe::PeImage;
use war3::render::frameui::{layout_px_rects_with_widgets, RuntimeText, WidgetRenderOverlay};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
/// E-0331 摘要（21/21 PASS；Q1-4＝屏 9 slot55 体内 `call 0x6f2e6440`）HEAD blob 锚。
const E0331_SUMMARY_REL: &str = "evidence/summaries/e0331-lan-subscreens.txt";
const E0331_SUMMARY_SHA256: &str =
    "9e68e1bfea45de3ec74884f1d04aa77189c3a17342a32c9d28533f4c29f21385";
/// 屏 9 FrameDef：`war3.mpq` 与 `War3Patch.mpq` 两档字节同一。
const FDF_LMCREATE: (&str, usize, &str) = (
    "UI\\FrameDef\\Glue\\LocalMultiplayerCreate.fdf",
    6443,
    "bda5d5e61571692c041bda88ef351ba5cdc32de89a0277a4530cd13501b1d6ea",
);
const FDF_STANDARD_TEMPLATES: (&str, usize, &str) = (
    "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
    42_243,
    "5abcba7ab502e5bb5f703eb6e6428aa557f675a4e626049b56fbf256c0c3d73a",
);
const FDF_GLOBAL_STRINGS: (&str, usize, &str) = (
    "UI\\FrameDef\\GlobalStrings.fdf",
    69_972,
    "8f15e34c8b05a915daa4c3f55c5e00b5eaae6f5a792992a88056ab09bd9552d7",
);
/// 宿主矩形 E-0005 800×600；`LayoutRect.c = [下, 左, 上, 右]`。
const HOST: LayoutRect = LayoutRect {
    c: [0.0, 0.0, 600.0, 800.0],
};
/// 菜单 UI 比例（`runtime::UI_SCALE`＝800/0.8；库内常量 crate 私有，此处同值承载）。
const UI_SCALE: f32 = 1000.0;

// ─────────────────────────
// 最小 sha256（套件内自带，不依赖其他窗口在途的 tests/common）
// ─────────────────────────
fn sha256(data: &[u8]) -> [u8; 32] {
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

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn expect_bytes(got: &[u8], anchor: (&str, usize, &str), what: &str) {
    assert_eq!(got.len(), anchor.1, "{what} 字节数锚");
    assert_eq!(hex(&sha256(got)), anchor.2, "{what} sha256 锚");
}

/// 共享文档口径＝「从 `git show HEAD:path` 出发」（工作树副本受 autocrlf 影响，哈希随之漂移）。
fn head_blob(rel: &str) -> Vec<u8> {
    let out = std::process::Command::new("git")
        .current_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .args(["show", &format!("HEAD:{rel}")])
        .output()
        .expect("git show 摘要 blob");
    assert!(out.status.success(), "git show HEAD:{rel} 失败");
    out.stdout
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

/// 生效 MPQ 链（与产品 `assemble` 同一 `Definitions::load` 路）装载 FrameDef 语料。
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
    assert_eq!(hex(&sha256(&game_dll_bytes)), GAME_DLL_SHA256);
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

/// 宿主屏树＋帧池（屏号→FDF 名走 `builders::builder`，与产品 15 屏构建同路）。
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

/// 产品 `assemble` 同形的 UI 串解析（`TreeCompiler::strings`→`StringDomain::resolve`）。
fn resolve_of(corpus: &Corpus) -> impl Fn(&str) -> String + '_ {
    |key: &str| {
        corpus
            .compiler
            .strings()
            .ok()
            .and_then(|sd| sd.resolve(key).ok())
            .unwrap_or(key)
            .to_string()
    }
}

fn frame_of(arena: &FrameArena, root: FrameId, name: &str) -> FrameId {
    SkirmishMapListState::find_descendant_by_name(arena, root, name)
        .unwrap_or_else(|| panic!("屏 9 帧缺席：{name}"))
}

/// 拇指偏移注入前的滑条矩形（自适应基础布局）。
fn slider_rect(arena: &FrameArena, tree: &FrameTree, root: FrameId) -> [f32; 4] {
    let base = WidgetRenderOverlay::adaptive(None);
    let rects = layout_px_rects_with_widgets(arena, tree, root, HOST, UI_SCALE, &base);
    rect_of(arena, &rects, "GameSpeedSlider").expect("GameSpeedSlider 矩形")
}

/// 布局表按帧名取像素矩形 `[x0, y0, x1, y1]`（`menuflow::lan::find_rect_by_name` 为
/// `pub(super)`——集成套件自带同式查表）。
fn rect_of(arena: &FrameArena, rects: &[(FrameId, [f32; 4])], name: &str) -> Option<[f32; 4]> {
    rects
        .iter()
        .find_map(|&(fid, r)| (arena.body(fid).fdf_name.as_deref() == Some(name)).then_some(r))
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1e-3
}

// ─────────────────────────
// T0 身份门
// ─────────────────────────

#[test]
fn t0_identity_gates() {
    let Some(mut corpus) = load_corpus() else {
        println!("SKIP t0: install root corpus missing ({CORPUS})");
        return;
    };
    for (anchor, what) in [
        (FDF_LMCREATE, "LocalMultiplayerCreate.fdf（生效链）"),
        (FDF_STANDARD_TEMPLATES, "StandardTemplates.fdf（生效链）"),
        (FDF_GLOBAL_STRINGS, "GlobalStrings.fdf（生效链）"),
    ] {
        expect_bytes(
            &read_mpq(&mut corpus.chain, &corpus.gamedir, anchor.0),
            anchor,
            what,
        );
    }
    // `LocalMultiplayerCreate.fdf`：`war3.mpq` 与 `War3Patch.mpq` 两档字节同一（覆盖序不改变内容）。
    let crypt = war3::mpq::crypt::CryptTable::new();
    let mut per_archive = Vec::new();
    for mpq in ["war3.mpq", "War3Patch.mpq"] {
        let mut arch = war3::mpq::Archive::open(&corpus.gamedir.join(mpq))
            .unwrap_or_else(|e| panic!("{mpq} open {e:?}"));
        let data = arch
            .read_file(&crypt, FDF_LMCREATE.0.as_bytes())
            .unwrap_or_else(|e| panic!("{mpq} 读 {} {e:?}", FDF_LMCREATE.0));
        expect_bytes(&data, FDF_LMCREATE, mpq);
        per_archive.push(data);
    }
    assert_eq!(per_archive[0], per_archive[1], "两档 FDF 字节同一");
    assert_eq!(
        hex(&sha256(&head_blob(E0331_SUMMARY_REL))),
        E0331_SUMMARY_SHA256,
        "E-0331 摘要 blob 锚"
    );
}

// ─────────────────────────
// T1（K3）FDF apply 与入屏标签
// ─────────────────────────

#[test]
fn t1_k3_fdf_initial_value_and_entry_label() {
    let Some(corpus) = load_corpus() else {
        println!("SKIP t1: corpus missing ({CORPUS})");
        return;
    };
    let (arena, tree, root) = build_host_screen(&corpus, 9).expect("屏 9 宿主树构建失败");
    let resolve = resolve_of(&corpus);
    // GlobalStrings zh-CN 四键（`FUN_6f2e6440` 键表）。
    assert_eq!(resolve("SLOW"), "慢");
    assert_eq!(resolve("NORMAL"), "普通");
    assert_eq!(resolve("FAST"), "快");
    assert_eq!(resolve("UNKNOWN"), "未知的");

    // 无 FDF＝`CSlider` ctor 缺省（E-0315 事实③）→ 截断值 0 → SLOW。
    let mut ex = LanCreateExtras::new(&resolve);
    assert_eq!(
        ex.speed_slider,
        SliderState {
            layout: SliderLayout::Horizontal,
            min: 0.0,
            max: 1.0,
            value: 0.0,
            step_size: 0.01,
            stepped: false,
        }
    );
    assert_eq!(ex.game_speed, 0);
    assert_eq!(ex.speed_label, "慢");
    assert_eq!(game_speed_key(ex.game_speed), "SLOW");

    // FDF apply（E-0315 契约 C3）：`SliderMinValue 0/SliderMaxValue 2/SliderStepSize 1/
    // SliderInitialValue 2/SliderLayoutHorizontal`＋拇指 `Width 0.016`。
    assert!(ex.apply_fdf_slider(&arena, &tree, root), "屏 9 滑条节点");
    assert_eq!(
        ex.speed_slider,
        SliderState {
            layout: SliderLayout::Horizontal,
            min: 0.0,
            max: 2.0,
            value: 2.0,
            step_size: 1.0,
            stepped: true,
        }
    );
    assert_eq!(ex.thumb_len_ui, 0.016);
    // 入屏写方（E-0331 事实①：slot55 序内 `FUN_6f2e6440`）：截断 2 → `FAST` → `GameSpeedValue`。
    assert_eq!(ex.game_speed, 2);
    assert_eq!(game_speed_key(ex.game_speed), "FAST");
    assert_eq!(ex.speed_label, "快");

    // 帧定义面：`GameSpeedValue` 无静态 `Text`（运行期 `SetText` 回写），锚在滑条右侧 0.015。
    let value_node = tree
        .nodes()
        .iter()
        .find(|n| n.name.as_deref() == Some("GameSpeedValue"))
        .expect("GameSpeedValue 节点");
    assert!(
        value_node.text.is_none()
            || value_node
                .text
                .as_ref()
                .is_some_and(|t| t.value.trim().is_empty()),
        "GameSpeedValue 不带静态文本"
    );
}

// ─────────────────────────
// T2（K1）拇指偏移
// ─────────────────────────

#[test]
fn t2_k1_thumb_offset_follows_slider_width_minus_thumb_width() {
    let Some(corpus) = load_corpus() else {
        println!("SKIP t2: corpus missing ({CORPUS})");
        return;
    };
    let (arena, tree, root) = build_host_screen(&corpus, 9).expect("屏 9 宿主树构建失败");
    let mut ex = LanCreateExtras::default();
    assert!(ex.apply_fdf_slider(&arena, &tree, root));
    let adv = AdvancedOptionsState::for_lm_create();
    let sfid = frame_of(&arena, root, "GameSpeedSlider");

    let sr = slider_rect(&arena, &tree, root);
    println!(
        "K1 slider rect=[{:.3},{:.3},{:.3},{:.3}] (ui_scale {UI_SCALE})",
        sr[0], sr[1], sr[2], sr[3]
    );
    // 滑条宽＝`Width 0.23725`×ui_scale；拇指宽＝`Width 0.016`×ui_scale；轨道＝221.25。
    let slider_w = sr[2] - sr[0];
    let thumb_w = ex.thumb_len_ui * UI_SCALE;
    assert!(close(slider_w, 237.25), "滑条宽 {slider_w}");
    assert!(close(thumb_w, 16.0), "拇指宽 {thumb_w}");
    let track = 221.25f32;

    // (值, 期望偏移 px)——`vt[69] 0x6f0ab140`：`(sliderW−thumbW)×(value−min)/(max−min)`；
    // 叠层携带 UI 单位偏移（`off_ui = off_px / ui_scale`，布局求解器按 UI 单位写锚）。
    for (value, exp_px) in [(0.0, 0.0), (1.0, track * 0.5), (2.0, track)] {
        let exp_off = exp_px / UI_SCALE;
        let _ = ex.speed_slider.set_value(value, false);
        ex.sync_speed_from_slider();
        let mut ov = WidgetRenderOverlay::adaptive(None);
        ex.apply_to_overlay(&arena, &tree, root, HOST, UI_SCALE, &adv, &mut ov);
        assert_eq!(
            ov.slider_thumbs.get(&sfid),
            Some(&(false, exp_off)),
            "值 {value} 的拇指偏移"
        );
        let rects = layout_px_rects_with_widgets(&arena, &tree, root, HOST, UI_SCALE, &ov);
        let tr = rect_of(&arena, &rects, "GameSpeedThumbButton").expect("拇指帧矩形");
        println!(
            "K1 value={value} off_ui={exp_off} thumb=[{:.3},{:.3},{:.3},{:.3}]",
            tr[0], tr[1], tr[2], tr[3]
        );
        // `SetPoint(LEFT=3, slider, LEFT=3, pos, 0)`：拇指左沿＝滑条左沿＋pos，
        // 纵向以滑条中线居中（LEFT 锚＝左边中点）。
        assert!(close(tr[0], sr[0] + exp_px), "拇指左沿 {}", tr[0]);
        assert!(close(tr[2] - tr[0], thumb_w), "拇指宽 {}", tr[2] - tr[0]);
        let mid = (sr[1] + sr[3]) * 0.5;
        assert!(close((tr[1] + tr[3]) * 0.5, mid), "拇指纵向中线");
    }
}

// ─────────────────────────
// T3（K2）鼠标→值
// ─────────────────────────

#[test]
fn t3_k2_mouse_mapping_uses_track_length() {
    let Some(corpus) = load_corpus() else {
        println!("SKIP t3: corpus missing ({CORPUS})");
        return;
    };
    let (arena, tree, root) = build_host_screen(&corpus, 9).expect("屏 9 宿主树构建失败");
    let mut ex = LanCreateExtras::default();
    assert!(ex.apply_fdf_slider(&arena, &tree, root));
    let mut adv = AdvancedOptionsState::for_lm_create();
    let sr = slider_rect(&arena, &tree, root);
    let y = (sr[1] + sr[3]) * 0.5;

    // (相对滑条左沿 px, 期望键)——`FUN_6f0ab440`：`ratio=x/221.25`→`val=2×ratio`→
    // round-half-away-from-zero 步进→`FUN_6f2e6440` 键表。档位界 55.3125／165.9375。
    let vectors: [(f32, &str); 10] = [
        (0.0, "SLOW"),
        (54.8125, "SLOW"),
        (55.3125, "NORMAL"),
        (110.625, "NORMAL"),
        (165.4375, "NORMAL"),
        (165.9375, "FAST"),
        (221.25, "FAST"),
        (56.3, "NORMAL"),
        (166.9, "FAST"),
        (237.25, "FAST"),
    ];
    for (dx, key) in vectors {
        let x = if dx == 237.25 { sr[2] } else { sr[0] + dx };
        assert!(
            ex.handle_mouse_press(&arena, &tree, root, HOST, UI_SCALE, x, y, true, &mut adv),
            "dx={dx} 应命中滑条"
        );
        assert_eq!(game_speed_key(ex.game_speed), key, "dx={dx}");
        assert!(ex.dragging_speed, "dx={dx} 进入拖拽");
        assert!(ex.handle_mouse_release());
    }

    // 拖动同一映射。
    assert!(ex.handle_mouse_press(&arena, &tree, root, HOST, UI_SCALE, sr[0], y, true, &mut adv));
    assert_eq!(ex.game_speed, 0);
    assert!(ex.handle_mouse_move(&arena, &tree, root, HOST, UI_SCALE, sr[0] + 165.9375));
    assert_eq!(ex.game_speed, 2);
    assert!(ex.handle_mouse_move(&arena, &tree, root, HOST, UI_SCALE, sr[0] + 55.3125));
    assert_eq!(ex.game_speed, 1);
    assert!(ex.handle_mouse_release());
    assert!(
        !ex.handle_mouse_move(&arena, &tree, root, HOST, UI_SCALE, sr[0] + 221.25),
        "未按下不拖动"
    );
    assert_eq!(ex.game_speed, 1);

    // 滑条矩形外不命中（命中域＝滑条帧矩形）。
    let before = ex.speed_slider;
    assert!(!ex.handle_mouse_press(
        &arena,
        &tree,
        root,
        HOST,
        UI_SCALE,
        sr[0] - 0.5,
        y,
        true,
        &mut adv
    ));
    assert!(!ex.handle_mouse_press(
        &arena,
        &tree,
        root,
        HOST,
        UI_SCALE,
        sr[2] + 0.5,
        y,
        true,
        &mut adv
    ));
    assert!(!ex.handle_mouse_press(
        &arena,
        &tree,
        root,
        HOST,
        UI_SCALE,
        sr[0] + 110.625,
        sr[1] - 0.5,
        true,
        &mut adv
    ));
    assert_eq!(ex.speed_slider, before, "矩形外点击不改值");
}

// ─────────────────────────
// T4（K4）运行期文本覆写
// ─────────────────────────

#[test]
fn t4_k4_speed_value_runtime_text_follows_slider() {
    let Some(corpus) = load_corpus() else {
        println!("SKIP t4: corpus missing ({CORPUS})");
        return;
    };
    let (arena, tree, root) = build_host_screen(&corpus, 9).expect("屏 9 宿主树构建失败");
    let resolve = resolve_of(&corpus);
    let mut ex = LanCreateExtras::new(&resolve);
    assert!(ex.apply_fdf_slider(&arena, &tree, root));
    let adv = AdvancedOptionsState::for_lm_create();
    let vfid = frame_of(&arena, root, "GameSpeedValue");
    let fid = frame_of(&arena, root, "GameSpeedLabel");

    for (speed, label) in [(2, "快"), (0, "慢"), (1, "普通")] {
        assert_eq!(ex.set_speed(speed), game_speed_key(speed));
        let mut ov = WidgetRenderOverlay::adaptive(None);
        ex.apply_to_overlay(&arena, &tree, root, HOST, UI_SCALE, &adv, &mut ov);
        assert_eq!(
            ov.runtime_text.get(&vfid),
            Some(&RuntimeText {
                text: label.to_string(),
                valign: None,
            }),
            "速度 {speed} 的 GameSpeedValue 覆写"
        );
        // 只覆写值帧：标签帧（静态 `Text "COLON_GAME_SPEED"`）不进覆写表。
        assert!(!ov.runtime_text.contains_key(&fid));
        assert_eq!(ov.runtime_text.len(), 1);
    }
}

// ─────────────────────────
// T6（K5）合成纯色载体像素（WARP）
// ─────────────────────────

fn warp_device() -> Option<(war3::render::wgpu::Device, war3::render::wgpu::Queue)> {
    let instance = war3::render::headless_instance();
    use war3::render::pollster;
    use war3::render::wgpu;
    match pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::None,
        force_fallback_adapter: true,
        compatible_surface: None,
        apply_limit_buckets: false,
    })) {
        Ok(adapter) => {
            let (device, queue) =
                pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                    .expect("request_device");
            Some((device, queue))
        }
        Err(e) => {
            eprintln!("SKIP_ENV: 无 WARP 适配器（K5 载体像素锚空转绿——真路径未执行）：{e:?}");
            let msg = format!("{e:?}");
            assert!(!msg.is_empty(), "阻塞原因可观察");
            None
        }
    }
}

/// 纯色 `(0,0,255)`、α=0.6 的载体 quad 叠一层底（`bg`＝None 空底）后的 RGBA8 读数。
fn render_fill(
    pipe: &war3::render::FramePipeline,
    device: &war3::render::wgpu::Device,
    queue: &war3::render::wgpu::Queue,
    over_bg: bool,
    fill_mode: u8,
) -> (u8, u8, u8, u8) {
    use war3::render::{DrawList, DrawQuad};
    let quad = |texture: u32, color: [f32; 4]| DrawQuad {
        dst: [0.0, 0.0, 1.0, 1.0],
        uv: [0.0, 0.0, 1.0, 1.0],
        uv_corners: None,
        texture,
        color,
        frame_alpha: 1.0,
        z: None,
    };
    let mut list = DrawList {
        textures: vec![
            "bg".into(),
            war3::render::frameui::SOLID_WHITE_TEX_KEY.into(),
        ],
        texture_flags: vec![0x11, 0x11],
        texture_modes: vec![0, fill_mode],
        quads: Vec::new(),
    };
    if over_bg {
        list.quads.push(quad(0, [1.0; 4]));
    }
    list.quads.push(quad(1, [0.0, 0.0, 1.0, 0.6]));
    let bg_tex =
        war3::render::upload_rgba8_mips(device, queue, 1, 1, &[(0, vec![18, 18, 20, 255])]);
    let fill_tex =
        war3::render::upload_rgba8_mips(device, queue, 1, 1, &[(0, vec![255, 255, 255, 255])]);
    let px = pipe
        .render_list_to_rgba8(device, queue, &list, &[bg_tex, fill_tex], 1, 1)
        .expect("fill render");
    (px[0], px[1], px[2], px[3])
}

/// K5：载体档＝RGB 档 2 同式＋α 覆盖累加。
/// - 叠不透明底 `(18,18,20)`：`0.6×(0,0,255)+0.4×(18,18,20)=(7,7,161)`，α=255（场景零渗漏）；
/// - 叠空底：`(0,0,153)`、α=153；
/// - 两段合成 `T.rgb + scene×(1−T.a)` 对任意场景＝单段结果 `0.6×c+0.4×底`；
/// - 归一臂（UI-BLEND-A-FIX-W 后）：档 2（带纹理 BLEND quad）α 通道同覆盖累加
///   ——不透明载荷 quad 叠不透明底 α=255、叠空底 α=153，与载体档逐锚同值；
///   修前单式自混 194/92（`a²+d(1−a)`）随锚重制退役（渗漏演示留此作历史注记）。
#[test]
fn t6_k5_solid_fill_carrier_blends_with_coverage_alpha() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    use war3::render::frameui::{SOLID_FILL_BLEND_MODE, SOLID_WHITE_TEX_KEY};
    let pipe = war3::render::FramePipeline::new(
        &device,
        &queue,
        war3::render::wgpu::TextureFormat::Rgba8Unorm,
    );
    assert_ne!(SOLID_FILL_BLEND_MODE, 2, "载体档不占用原版 BLEND 枚举值");
    assert_ne!(SOLID_FILL_BLEND_MODE, 0);
    assert!(SOLID_WHITE_TEX_KEY.starts_with("builtin://"));

    let near = |got: u8, exp: f32, what: &str| {
        assert!(
            (f32::from(got) - exp).abs() <= 2.0,
            "{what}: 得 {got} 期望 ≈{exp}"
        );
    };
    let a = 0.6f32;

    // 叠不透明底。
    let (r, g, b, al) = render_fill(&pipe, &device, &queue, true, SOLID_FILL_BLEND_MODE);
    near(r, 18.0 * (1.0 - a), "叠底 R");
    near(g, 18.0 * (1.0 - a), "叠底 G");
    near(b, 255.0 * a + 20.0 * (1.0 - a), "叠底 B");
    near(al, 255.0, "叠底 α＝覆盖度 1（不透明底＋半透面）");

    // 叠空底。
    let (r0, g0, b0, a0) = render_fill(&pipe, &device, &queue, false, SOLID_FILL_BLEND_MODE);
    near(r0, 0.0, "空底 R");
    near(g0, 0.0, "空底 G");
    near(b0, 255.0 * a, "空底 B");
    near(a0, 255.0 * a, "空底 α＝覆盖度 0.6");

    // 两段合成等价单段：`T.rgb + scene×(1−T.a)`（线性空间内逐通道）。
    let scene = [200.0f32, 100.0, 50.0];
    let over_bg = [f32::from(r), f32::from(g), f32::from(b)];
    let over_empty = [f32::from(r0), f32::from(g0), f32::from(b0)];
    for k in 0..3 {
        let one_stage_opaque = [0.0, 0.0, 255.0][k] * a + [18.0, 18.0, 20.0][k] * (1.0 - a);
        let got_opaque = over_bg[k] + scene[k] * (1.0 - f32::from(al) / 255.0);
        assert!(
            (got_opaque - one_stage_opaque).abs() <= 2.5,
            "叠底：两段合成 {got_opaque} ≠ 单段 {one_stage_opaque}（通道 {k}）"
        );
        let one_stage_empty = [0.0, 0.0, 255.0][k] * a + scene[k] * (1.0 - a);
        let got_empty = over_empty[k] + scene[k] * (1.0 - f32::from(a0) / 255.0);
        assert!(
            (got_empty - one_stage_empty).abs() <= 2.5,
            "空底：两段合成 {got_empty} ≠ 单段 {one_stage_empty}（通道 {k}）"
        );
    }

    // 归一臂（UI-BLEND-A-FIX-W）：档 2 同α覆盖累加——不透明载荷 quad
    // （mode 2）与载体档（0xff）blend 状态全同，逐锚同值。修前档 2 单式
    // 自混（叠底 α≈194、空底 α≈92、叠底漏 61/255）随锚重制退役。
    let (_, _, _, al2) = render_fill(&pipe, &device, &queue, true, 2);
    near(
        al2,
        255.0 * (a + (1.0 - a)),
        "归一：档 2 叠不透明底 α＝覆盖度 1",
    );
    let (_, _, _, a02) = render_fill(&pipe, &device, &queue, false, 2);
    near(a02, 255.0 * a, "归一：档 2 叠空底 α＝覆盖度 0.6");
    // 归一断言：档 2 叠不透明底零渗漏；空底覆盖度与载体档同值（153）。
    assert!((255 - al) < 3, "载体档叠不透明底零渗漏");
    assert!((255 - al2) < 3, "档 2 叠不透明底零渗漏（修后归一）");
    assert!(
        (i32::from(a02) - i32::from(a0)).abs() <= 2,
        "档 2 空底覆盖度==载体档（归一）"
    );
}

// ─────────────────────────
// T5（K4）出字（`fontraster` 门内）
// ─────────────────────────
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

    /// (MPQ 内路径, 字节数, sha256)——`menu_text_emission_e0315` 同锚。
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
        /// 测量/出字共用的 provider（页基 0——本面只消费 face 度量与槽几何）。
        fn provider(&self) -> AtlasGlyphProvider<'static> {
            AtlasGlyphProvider::new(self.main, self.atlas, 0)
                .with_cjk_cache(self.cjk)
                .with_font_file(FRIZQT.0)
        }
    }

    /// 真档装载（只有 MPQ 缺席才 skip）。
    fn faces() -> Option<Faces> {
        let path = Path::new(CORPUS).join("war3.mpq");
        if !path.exists() {
            eprintln!("skip-with-reason: corpus missing: {}", path.display());
            return None;
        }
        let crypt = CryptTable::new();
        let mut arch = Archive::open(&path).unwrap_or_else(|e| panic!("war3.mpq open {e:?}"));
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

    /// 模板 `FrameFont` 字号（FDF UI 域高度）：`FrameFont "MasterFont", 0.013, ""`→0.013。
    fn template_font_rel(node: &war3::fdf::tree::Node) -> f32 {
        node.properties
            .iter()
            .rev()
            .find(|p| p.name == "FrameFont" || p.name == "Font")
            .and_then(|p| p.values.get(1))
            .and_then(|v| match v {
                war3::fdf::Value::Num(s) => s.parse::<f32>().ok(),
                _ => None,
            })
            .expect("FrameFont 字号")
    }

    /// 模板 `FontColor`（FDF 分量序 R G B [A]，缺省 A=1.0）。
    fn template_color(node: &war3::fdf::tree::Node) -> [f32; 4] {
        let prop = node
            .properties
            .iter()
            .rev()
            .find(|p| p.name == "FontColor")
            .expect("FontColor");
        let comp = |i: usize| -> f32 {
            prop.values
                .get(i)
                .and_then(|v| match v {
                    war3::fdf::Value::Num(s) => s.parse::<f32>().ok(),
                    _ => None,
                })
                .unwrap_or(1.0)
        };
        [comp(0), comp(1), comp(2), comp(3)]
    }

    /// K4：`GameSpeedValue` 出字＝帧自身模板（`StandardLabelTextTemplate` 0.013／
    /// `FontColor`）的 anchored 发射逐 quad 相等；帧左沿＝滑条右沿＋0.015×ui_scale
    /// （`SetPoint LEFT, "GameSpeedSlider", RIGHT, 0.015, 0.0`）；多字形标签单行不折。
    #[test]
    fn t5_k4_speed_value_emits_template_label_single_row() {
        let Some(f) = faces() else {
            return;
        };
        let Some(corpus) = load_corpus() else {
            println!("SKIP t5: corpus missing ({CORPUS})");
            return;
        };
        let (arena, tree, root) = build_host_screen(&corpus, 9).expect("屏 9 宿主树构建失败");
        let resolve = resolve_of(&corpus);
        let mut ex = LanCreateExtras::new(&resolve);
        assert!(ex.apply_fdf_slider(&arena, &tree, root));
        let adv = AdvancedOptionsState::for_lm_create();
        let p = f.provider();
        let node = tree
            .nodes()
            .iter()
            .find(|n| n.name.as_deref() == Some("GameSpeedValue"))
            .expect("GameSpeedValue 节点")
            .clone();
        assert!(close(template_font_rel(&node), 0.013), "模板字号 0.013");
        let color = template_color(&node);
        for (got, exp) in color.iter().zip([0.99, 0.827, 0.0705, 1.0]) {
            assert!(close(*got, exp), "模板 FontColor");
        }
        // 发射站颜色＝ARGB 逐字节打包后解包（E-0085② 颜色文法；float→字节向零取整）：
        // `0.99/0.827/0.0705`→`(252,210,17)/255`。
        let pack = |v: f32| f32::from((v.clamp(0.0, 1.0) * 255.0) as u8) / 255.0;
        let color8 = color.map(pack);
        assert_eq!(color8, [252.0 / 255.0, 210.0 / 255.0, 17.0 / 255.0, 1.0]);
        let flags = war3::font::fontflags_flag("FIXEDSIZE").expect("FIXEDSIZE 旗名");
        let font_size = font_pixel_height_e0224(0.013 * UI_SCALE, 1.0);
        let frame_h = war3::font::textblock::ctx_line_height(
            war3::font::textblock::line_height_source(flags, 0),
            font_size as f32,
            font_size as f32,
            1.0,
        );

        for (speed, label, glyphs) in [(2, "快", 1usize), (0, "慢", 1), (1, "普通", 2)] {
            assert_eq!(ex.set_speed(speed), game_speed_key(speed));
            assert_eq!(ex.speed_label, label);
            let mut ov = WidgetRenderOverlay::adaptive(None);
            ex.apply_to_overlay(&arena, &tree, root, HOST, UI_SCALE, &adv, &mut ov);
            let rects = layout_px_rects_with_widgets(&arena, &tree, root, HOST, UI_SCALE, &ov);
            let sr = rect_of(&arena, &rects, "GameSpeedSlider").expect("滑条矩形");
            let x0 = sr[2] + 0.015 * UI_SCALE;
            let cy = (sr[1] + sr[3]) * 0.5;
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
            // 值帧区域（帧左沿右侧 120px×中线 ±20px）：无覆写零出字；带覆写只有本帧字形。
            let region = |q: &war3::render::DrawQuad| {
                q.dst[0] >= x0 - 2.0
                    && q.dst[2] <= x0 + 120.0
                    && q.dst[1] >= cy - 20.0
                    && q.dst[3] <= cy + 20.0
            };
            assert!(
                base.quads.iter().filter(|q| region(q)).count() == 0,
                "{label}：覆写前值帧零出字"
            );
            assert_eq!(
                with.frames_emitted,
                base.frames_emitted + 1,
                "{label}：出字帧数＋1"
            );
            let all: Vec<&war3::render::DrawQuad> =
                with.quads.iter().filter(|q| region(q)).collect();
            let main: Vec<&war3::render::DrawQuad> =
                all.iter().copied().filter(|q| q.color == color8).collect();
            let shadow: Vec<&war3::render::DrawQuad> =
                all.iter().copied().filter(|q| q.color != color8).collect();
            assert_eq!(main.len(), glyphs, "{label}：主字形 quad 数");
            assert_eq!(shadow.len(), glyphs, "{label}：影 quad 数（影先主后）");
            for s in &shadow {
                // 影色＝单色全条目共享、alpha＝基色 alpha（E-0234① `CONCAT13(ctx+0x2f 基
                // alpha 字节, ctx+0x30 影 RGB)`）：`FontShadowColor 0 0 0 0.9` 的 0.9 不进 quad。
                assert!(
                    close(s.color[0], 0.0)
                        && close(s.color[1], 0.0)
                        && close(s.color[2], 0.0)
                        && close(s.color[3], color8[3]),
                    "{label}：影色 {:?}",
                    s.color
                );
                // 影偏＝`FontShadowOffset 0.001 -0.001`→屏幕 (右,下) 各 1px。
            }
            for (sh, m) in shadow.iter().zip(&main) {
                assert!(close(sh.dst[0], m.dst[0] + 1.0), "{label}：影右偏 1px");
                assert!(close(sh.dst[1], m.dst[1] + 1.0), "{label}：影下偏 1px");
            }
            // 期望向量：左沿 x0、纵向以滑条中线居中（LEFT 锚＝中线），不折行。
            let exp = text_markup_quads_e0224_anchored(
                label,
                font_size,
                flags,
                war3::font::MarkupAlign::Left,
                MarkupVAlign::Middle,
                400.0,
                color8,
                [x0, cy - 100.0, x0 + 400.0, cy + 100.0],
                frame_h,
                1.0,
                0.0,
                // 帧名 "MasterFont" 非可装载文件 ⇒ CJK 接管（provider.cjk_takeover 同门）。
                &p.face_view(true),
            );
            assert_eq!(exp.len(), glyphs, "{label}：期望向量非空");
            for (g, e) in main.iter().zip(&exp) {
                for k in 0..4 {
                    assert!(close(g.dst[k], e.dst[k]), "{label}：quad 落位 [{k}]");
                    assert!(close(g.uv[k], e.uv[k]), "{label}：quad UV [{k}]");
                }
            }
            // 单行：全部主字形同一行带，横向递增。
            for w in main.windows(2) {
                assert!(w[1].dst[0] >= w[0].dst[2] - 0.01, "{label}：字形横向递增");
                assert!(close(w[1].dst[1], w[0].dst[1]), "{label}：同一行");
            }
            println!(
                "K4 speed={speed} label={label} x0={x0:.3} cy={cy:.3} main_dst={:?}",
                main.iter().map(|q| q.dst).collect::<Vec<_>>()
            );
        }
    }
}
