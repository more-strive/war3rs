//! E-0339 下拉标题文字原点位移链验收套件（菜单台账 R183，2026-12-11 用户报障定因窗）。
//!
//! 权威面＝`docs/evidence/e0339.md` 事实①–⑤／契约 C1–C5；验收向量＝
//! `evidence/summaries/e0339-text-origin-offset.txt`（sha256 钉；73/73 PASS）。
//! 模型来源＝`evidence/parsers/probe_e0339_text_origin_offset.py`；钉值机械引用／
//! 模型逐句转录；消费窗零 REA job。
//!
//! - **T1** 摘要钉＋原点向量（模型独立算：`x＝f32(f32(dx×尺度)＋左沿)`、
//!   `y＝f32(f32(dy×尺度)＋底沿)`——期望值不取自产品输出）。
//! - **T2** Game.dll 字节钉（处理器分派／两写站／apply 两支／两 setter／槽66 原点式
//!   与阴影尾／标题链 ctor）——注册表与发射面的事实前提直接对二进制复核。
//! - **T3** 注册表两行与运行侧常量随名效勘正。
//! - **T4** 解析与锚矩形纯核（真语料节点：标题文字模板 `0.01 0.0`）。
//! - **T5–T6**（fontraster 门）Options 屏下拉标题出字：左内缩 10px@800×600＝外层
//!   按钮字体的 anchored 发射逐 quad 相等；属性撤除回旧读数（回归钉）；纵向位移与
//!   阴影拷贝位移不串（`FontShadowOffset` 仍只进影副本）。
//!
//! 语料缺失＝显式 skip-with-reason；默认门：T1–T4；fontraster 门：T5–T6。

#![allow(dead_code)]

mod common;

use common::sha256;
use std::path::{Path, PathBuf};

use war3::fdf::cframe::{def_node_from_tree, FrameArena, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::{LayoutRect, UiScale};
use war3::fdf::tree::{Definitions, FrameTree, Node, TreeCompiler};
use war3::fdf::value::ValueFaces;
use war3::glue::builders::builder;
use war3::glue::screenmgr::GlueMgr;
use war3::loader::installroot::open_install_root_default;
use war3::menuflow::options_widgets::OptionsWidgetsState;
use war3::mpq::chain::{ArchiveChain, OpenedFile};
use war3::pe::PeImage;
use war3::prefs::RuntimePreferences;
use war3::render::frameui::{justification_anchor_rect_e0339, justification_offset_e0339};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const SUMMARY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0339-text-origin-offset.txt"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
/// 摘要 sha256（LF 归一；`--write` 双跑同哈希、`--check` 逐字节一致）。
const SUMMARY_SHA256: &str = "1c7185bcd0b1ba04a0d5172ad49517c368c392762031708dc0fa09949666e7e4";
const HOST_W: f32 = 800.0;
const HOST_H: f32 = 600.0;
/// menuflow 同值（`HOST_W/0.8`）：FDF 相对高×1000=像素（E-0339 参考视口）。
const UI_SCALE: f32 = HOST_W / 0.8;
/// 执行台下拉框几何（探针 `POPUP_X`／`POPUP_Y−POPUP_H`）：左沿 0.1375、底沿 −0.225。
const EMU_LEFT: f32 = 0.1375;
const EMU_BOTTOM: f32 = -0.2 - 0.025;
/// 标题文字模板（`StandardPopupMenuTitleTemplate` 的 `ButtonText` 子帧）名。
const TITLE_TEXT_NODE: &str = "StandardPopupMenuTitleTextTemplate";
/// `StandardPopupMenuTitleTemplate` 的 `FontJustificationOffset 0.01 0.0`（E-0339 事实⑤）。
const TITLE_JUST_X: f32 = 0.01;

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

/// 生效 MPQ 链（与产品 `assemble` 同一 `Definitions::load` 路）装载 FrameDef 语料＋目标二进制哈希门。
fn load_corpus() -> Option<(Dfa, ValueFaces, TreeCompiler)> {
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
    Some((dfa, faces, compiler))
}

/// 宿主屏树＋帧池（屏号→FDF 名走 `builders::builder`，与产品屏构建同路）。
fn build_screen(
    compiler: &TreeCompiler,
    dfa: &Dfa,
    faces: &ValueFaces,
    screen: u8,
) -> (FrameArena, FrameTree, FrameId) {
    let name = builder(screen as usize).expect("builder").frame_def;
    let tree = compiler.build(name, dfa, faces).expect("build screen tree");
    let node = def_node_from_tree(&tree, tree.root());
    let mut mgr = GlueMgr::new();
    mgr.set_ready();
    let root = mgr.build_screen(screen, Some(&node)).expect("build_screen");
    mgr.set_screen(screen, 0).expect("set_screen");
    (mgr.arena, tree, FrameId(root))
}

fn node_named<'a>(tree: &'a FrameTree, name: &str) -> &'a Node {
    tree.nodes()
        .iter()
        .find(|n| n.name.as_deref() == Some(name))
        .unwrap_or_else(|| panic!("帧节点 {name}"))
}

fn last_prop<'a>(node: &'a Node, name: &str) -> Option<&'a [war3::fdf::Value]> {
    node.properties
        .iter()
        .rev()
        .find(|p| p.name == name)
        .map(|p| p.values.as_slice())
}

// ─────────────────────────
// T1. 摘要钉＋原点向量
// ─────────────────────────

/// 摘要内唯一含 `label` 的 `[PASS]` 行里 `got=(x, y)` 的原点读数。
fn origin_after(lines: &[&str], label: &str) -> [f32; 2] {
    let hits: Vec<&&str> = lines
        .iter()
        .filter(|l| l.contains("[PASS]") && l.contains(label))
        .collect();
    assert_eq!(hits.len(), 1, "摘要行标恰一：{label}");
    let line = *hits[0];
    let j = line
        .find("got=(")
        .unwrap_or_else(|| panic!("{label}: 缺 got=(x, y)"));
    let tail = &line[j + "got=(".len()..];
    let k = tail
        .find(')')
        .unwrap_or_else(|| panic!("{label}: got 括号未闭合"));
    let mut it = tail[..k].split(", ");
    let parse = |s: Option<&str>| s.expect("两个分量").parse::<f64>().expect("浮点字面") as f32;
    [parse(it.next()), parse(it.next())]
}

/// 槽66 原点式（E-0339 事实③，f32 逐运算舍入）：`x＝f32(f32(dx×尺度)＋左沿)`、
/// `y＝f32(f32(dy×尺度)＋底沿)`。
fn model_origin(dx: f32, dy: f32, scale: f32) -> [f32; 2] {
    [dx * scale + EMU_LEFT, dy * scale + EMU_BOTTOM]
}

#[test]
fn t1_summary_pin_and_slot66_origin_vectors() {
    let Ok(raw) = std::fs::read(SUMMARY) else {
        println!("SKIP t1: summary missing ({SUMMARY})");
        return;
    };
    let text = String::from_utf8_lossy(&raw).replace("\r\n", "\n");
    assert_eq!(
        hex(&sha256(text.as_bytes())),
        SUMMARY_SHA256,
        "摘要 LF 归一 sha256"
    );
    let lines: Vec<&str> = text.lines().collect();
    assert!(
        lines
            .iter()
            .any(|l| l.contains("-- SUMMARY PASS=73 FAIL=0 SKIP=0")),
        "摘要计数行 73/0/0"
    );
    assert_eq!(lines.len(), 105, "摘要行数");
    assert!(
        text.contains(
            "FontJustificationOffset(0x172)→def+0x1e0/+0x1e4（掩码 8）→APPLY &8→FUN_6f0a9fe0→rt+0x208/+0x20c"
        ),
        "结论行：FontJustificationOffset＝原点位移链"
    );
    assert!(
        text.contains("FontShadowOffset(0x174)→def+0x1d8/+0x1dc（掩码 0x80）→APPLY &0x90→FUN_6f0a9390→rt+0x210/+0x214"),
        "结论行：FontShadowOffset＝阴影拷贝位移链"
    );

    // D 节执行台向量：期望值＝模型独立算出（不取摘要 got 字面）。
    let cases: [(&str, f32, f32, f32); 7] = [
        ("基线（无位移声明）", 0.0, 0.0, 1.0),
        (
            "FontJustificationOffset 0.01 0.0（StandardPopupMenuTitleTemplate）",
            0.01,
            0.0,
            1.0,
        ),
        (
            "FontJustificationOffset 0.015 0.0（CampaignPopupMenuTitleTemplate）",
            0.015,
            0.0,
            1.0,
        ),
        (
            "FontJustificationOffset 0.0 -0.002（EscMenuButtonTextTemplate 形）",
            0.0,
            -0.002,
            1.0,
        ),
        (
            "FontJustificationOffset 0.01 0.001（QuestDialog 形）",
            0.01,
            0.001,
            1.0,
        ),
        ("帧尺度 2.0（真 FUN_6f0bd7e0 写 +0x114）", 0.01, 0.0, 2.0),
        ("第二帧 FontJustificationOffset 0.015 0.0", 0.015, 0.0, 2.0),
    ];
    for (label, dx, dy, scale) in cases {
        let got = origin_after(&lines, label);
        let want = model_origin(dx, dy, scale);
        assert_eq!(
            got.map(f32::to_bits),
            want.map(f32::to_bits),
            "{label}: 槽66 原点模型"
        );
    }
    // 判别锚（非恒等）：x 位移只动 x、y 位移只动 y、尺度乘进位移。
    let base = model_origin(0.0, 0.0, 1.0);
    assert_eq!(base, [EMU_LEFT, EMU_BOTTOM]);
    assert_ne!(base[0], model_origin(0.01, 0.0, 1.0)[0]);
    assert_eq!(base[1], model_origin(0.01, 0.0, 1.0)[1]);
    assert_eq!(base[0], model_origin(0.0, -0.002, 1.0)[0]);
    assert_ne!(base[1], model_origin(0.0, -0.002, 1.0)[1]);
    assert_ne!(
        model_origin(0.01, 0.0, 1.0)[0],
        model_origin(0.01, 0.0, 2.0)[0]
    );

    // C 节：真处理器两 token 的定义侧落槽（摘要 vals 序＝def +0x1d8,+0x1dc,+0x1e0,+0x1e4）。
    let c172 = lines
        .iter()
        .find(|l| l.contains("真处理器 token 0x172"))
        .expect("C 节 0x172 行");
    assert!(
        c172.contains("vals=[0.0, 0.0, 0.009999999776482582, 0.0] mask=0x8 consumed=[44]"),
        "{c172}"
    );
    let c174 = lines
        .iter()
        .find(|l| l.contains("真处理器 token 0x174"))
        .expect("C 节 0x174 行");
    assert!(
        c174.contains("vals=[0.0020000000949949026, -0.0020000000949949026, 0.0, 0.0] mask=0x80"),
        "{c174}"
    );
    // E 节普查数。
    assert!(
        lines
            .iter()
            .any(|l| l.contains("FontJustificationOffset 11 处／FontShadowOffset 36 处")),
        "语料普查 11／36"
    );
}

// ─────────────────────────
// T2. Game.dll 字节钉
// ─────────────────────────

/// (VA, 机器码十六进制, 站语义)——探针 B 节逐句钉的字节面（`e0339.md` 事实①–④）。
const BYTE_PINS: &[(u32, &str, &str)] = &[
    // B1 处理器 FUN_6f081e90 分派
    (0x6f08_1ee4, "81ef72010000", "sub edi,0x172"),
    (0x6f08_1eea, "7430", "je 0x6f081f1c（token 0x172 支）"),
    (0x6f08_1eec, "83ef02", "sub edi,2"),
    (0x6f08_1eef, "754b", "jne 0x6f081f3c（非 0x174 即不写）"),
    (
        0x6f08_1f0c,
        "e89f010000",
        "call 0x6f0820b0（token 0x174 支→def+0x1d8/+0x1dc）",
    ),
    (
        0x6f08_1f37,
        "e824010000",
        "call 0x6f082060（token 0x172 支→def+0x1e0/+0x1e4）",
    ),
    // B2 两写站＋影色写站
    (0x6f08_2068, "83899001000008", "or [ecx+0x190],8"),
    (0x6f08_206f, "f30f1181e0010000", "movss [ecx+0x1e0],xmm0"),
    (0x6f08_207c, "f30f1181e4010000", "movss [ecx+0x1e4],xmm0"),
    (0x6f08_20b8, "8981d8010000", "mov [ecx+0x1d8],eax"),
    (0x6f08_20c1, "81899001000080000000", "or [ecx+0x190],0x80"),
    (0x6f08_20cb, "8981dc010000", "mov [ecx+0x1dc],eax"),
    (0x6f08_2098, "83899001000010", "or [ecx+0x190],0x10"),
    (0x6f08_209f, "f30f7f81c8010000", "movdqu [ecx+0x1c8],xmm0"),
    // B3 apply FUN_6f092fd0 两支
    (0x6f09_2fe8, "f6869001000090", "test byte [esi+0x190],0x90"),
    (0x6f09_3054, "8d8ed8010000", "lea ecx,[esi+0x1d8]"),
    (0x6f09_3062, "e829630100", "call 0x6f0a9390"),
    (0x6f09_30b2, "f6869001000008", "test byte [esi+0x190],8"),
    (0x6f09_30bb, "f30f1086e4010000", "movss xmm0,[esi+0x1e4]"),
    (0x6f09_30ce, "f30f1086e0010000", "movss xmm0,[esi+0x1e0]"),
    (0x6f09_30db, "e8006f0100", "call 0x6f0a9fe0"),
    // B4 两 setter
    (0x6f0a_9ffd, "898108020000", "mov [ecx+0x208],eax"),
    (0x6f0a_a01a, "89810c020000", "mov [ecx+0x20c],eax"),
    (0x6f0a_93a6, "898610020000", "mov [esi+0x210],eax"),
    (0x6f0a_93af, "898614020000", "mov [esi+0x214],eax"),
    // B5 槽66 原点式与阴影尾
    (0x6f0a_a3ca, "f30f108e0c020000", "movss xmm1,[esi+0x20c]"),
    (0x6f0a_a3d2, "f30f109608020000", "movss xmm2,[esi+0x208]"),
    (0x6f0a_a3e9, "f30f588ef8", "addss xmm1,[esi+0xf8]"),
    (0x6f0a_a3fa, "f30f5896fc", "addss xmm2,[esi+0xfc]"),
    (0x6f0a_a409, "f30f114df0", "movss [ebp-0x10],xmm1"),
    (0x6f0a_a417, "f30f1155ec", "movss [ebp-0x14],xmm2"),
    (0x6f0a_a47d, "e85e520d00", "call 0x6f17f6e0"),
    (0x6f0a_a49b, "8d9610020000", "lea edx,[esi+0x210]"),
    (0x6f0a_a4ac, "e8af510d00", "call 0x6f17f660"),
    // B7 标题链 ctor
    (0x6f0b_38c0, "8b8ee4010000", "mov ecx,[esi+0x1e4]"),
    (0x6f0b_38cf, "e8dc69ffff", "call 0x6f0aa2b0"),
];

#[test]
fn t2_game_dll_byte_pins() {
    let path = Path::new(CORPUS).join("Game.dll");
    let Ok(bytes) = std::fs::read(&path) else {
        println!("SKIP t2: corpus missing ({})", path.display());
        return;
    };
    assert_eq!(hex(&sha256(&bytes)), GAME_DLL_SHA256, "Game.dll 基线");
    let pe = PeImage::parse(&bytes).expect("PE");
    for (va, want, note) in BYTE_PINS {
        let rva = pe
            .va_to_rva(*va)
            .unwrap_or_else(|| panic!("VA {va:#010x} 不在映像内"));
        let got = pe
            .read(rva, want.len() / 2)
            .unwrap_or_else(|| panic!("读 {va:#010x}"));
        assert_eq!(hex(got), *want, "{va:#010x} {note}");
    }
}

// ─────────────────────────
// T3. 注册表随名效勘正
// ─────────────────────────

#[test]
fn t3_registry_rows_follow_name_semantics() {
    use war3::fdf::fields::text_apply::{text_font_field, ApplyGate};
    let just = text_font_field("FontJustificationOffset").expect("行");
    assert_eq!(
        (just.token, just.setter_va, just.mask_bit),
        (0x172, 0x6f08_2060, 8)
    );
    assert_eq!(just.def_off, &[0x1e0, 0x1e4]);
    assert_eq!(just.gate, ApplyGate::Mask(8));
    assert_eq!(just.rt_off, &[0x208, 0x20c], "整段文字原点位移对");
    let shadow = text_font_field("FontShadowOffset").expect("行");
    assert_eq!(
        (shadow.token, shadow.setter_va, shadow.mask_bit),
        (0x174, 0x6f08_20b0, 0x80)
    );
    assert_eq!(shadow.def_off, &[0x1d8, 0x1dc]);
    assert_eq!(shadow.gate, ApplyGate::Mask(0x90));
    assert_eq!(shadow.rt_off, &[0x210, 0x214], "阴影拷贝位移对");
    assert_eq!(war3::font::statecolor::RT_JUSTOFF_OFFS, [0x208, 0x20c]);
    assert_eq!(
        war3::font::statecolor::RT_SHADOW_OFFSET_OFFS,
        [0x210, 0x214]
    );
    assert_eq!(
        war3::framedef::attr_token_name(0x172),
        Some("FontJustificationOffset")
    );
    assert_eq!(
        war3::framedef::attr_token_name(0x174),
        Some("FontShadowOffset")
    );
}

// ─────────────────────────
// T4. 解析与锚矩形纯核
// ─────────────────────────

#[test]
fn t4_offset_parse_and_anchor_rect() {
    // 锚矩形纯核（不依赖语料）：整体平移、宽高不变、y 上移为真。
    let r = [100.0f32, 50.0, 277.5, 68.75];
    let uniform = UiScale::uniform(UI_SCALE);
    assert_eq!(
        justification_anchor_rect_e0339(r, [0.0, 0.0], uniform),
        r,
        "零位移恒等"
    );
    let dx = TITLE_JUST_X * UI_SCALE;
    assert_eq!(dx, 10.0, "参考视口 0.01×1000＝10px（E-0339 事实⑤）");
    let got = justification_anchor_rect_e0339(r, [TITLE_JUST_X, 0.0], uniform);
    assert_eq!(got, [r[0] + dx, r[1], r[2] + dx, r[3]]);
    assert_eq!(got[2] - got[0], r[2] - r[0], "宽不变");
    assert_eq!(got[3] - got[1], r[3] - r[1], "高不变");
    let down = justification_anchor_rect_e0339(r, [0.0, -0.002], uniform);
    assert_eq!(
        down,
        [r[0], r[1] + 2.0, r[2], r[3] + 2.0],
        "y=−0.002 ⇒ 屏幕系下移 2px"
    );
    let up = justification_anchor_rect_e0339(r, [0.0, 0.001], uniform);
    assert_eq!(
        up,
        [r[0], r[1] - 1.0, r[2], r[3] - 1.0],
        "y=+0.001 ⇒ 上移 1px"
    );
    // 分轴：x 乘 x 比率、y 乘 y 比率。
    let split = UiScale {
        x: 2000.0,
        y: 1000.0,
    };
    assert_eq!(
        justification_anchor_rect_e0339(r, [0.01, -0.002], split),
        [r[0] + 20.0, r[1] + 2.0, r[2] + 20.0, r[3] + 2.0]
    );

    let Some((dfa, faces, compiler)) = load_corpus() else {
        println!("SKIP t4 解析节: corpus missing ({CORPUS})");
        return;
    };
    // 真语料节点（屏 3 OptionsMenu 树；INHERITS 展开后属性在宿主节点）。
    let name = builder(3).expect("builder").frame_def;
    let tree = compiler.build(name, &dfa, &faces).expect("OptionsMenu 树");
    let child = node_named(&tree, TITLE_TEXT_NODE);
    assert_eq!(
        justification_offset_e0339(child).map(f32::to_bits),
        [TITLE_JUST_X.to_bits(), 0.0f32.to_bits()],
        "标题文字模板 FontJustificationOffset 0.01 0.0"
    );
    assert!(last_prop(child, "FontShadowOffset").is_none());
    assert!(last_prop(child, "FontShadowColor").is_none());
    assert!(last_prop(child, "FontJustificationH").is_none());
    let label = node_named(&tree, "ResolutionLabel");
    assert_eq!(
        justification_offset_e0339(label),
        [0.0, 0.0],
        "无声明＝零位移"
    );
}

// ─────────────────────────
// fontraster 门：出字位移
// ─────────────────────────

#[cfg(feature = "fontraster")]
mod glyph {
    use super::*;
    use std::cell::RefCell;

    use war3::fdf::tree::Property;
    use war3::font::raster::{FreetypeLibrary, GlyphAtlas, GlyphCache};
    use war3::render::frameui::layout_px_rects_with_widgets;
    use war3::render::frameui::{
        font_pixel_height_e0224, text_markup_quads_e0224_anchored, MarkupVAlign,
    };
    use war3::render::{emit_screen_text_quads_with_state, AtlasGlyphProvider, TEXT_WRAP_SLACK_PX};

    /// 标题文字子帧经父链取得的字号（`StandardPopupMenuTitleTemplate` FrameFont 0.011）。
    const POPUP_TITLE_FONT_REL: f32 = 0.011;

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
        let crypt = war3::mpq::crypt::CryptTable::new();
        let mut arch =
            war3::mpq::Archive::open(&path).unwrap_or_else(|e| panic!("war3.mpq open {e:?}"));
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
            lib.new_memory_face(frizqt).expect("frizqt face"),
        ))));
        let cjk = Box::leak(Box::new(RefCell::new(GlyphCache::new(
            lib.new_memory_face(dfst).expect("dfst face"),
        ))));
        let atlas = Box::leak(Box::new(RefCell::new(GlyphAtlas::new(512))));
        Some(Faces {
            main: cache,
            cjk,
            atlas,
        })
    }

    fn inside(quads: &[war3::render::DrawQuad], r: [f32; 4]) -> Vec<usize> {
        quads
            .iter()
            .enumerate()
            .filter(|(_, q)| {
                q.dst[0] >= r[0] - 2.0
                    && q.dst[2] <= r[2] + 2.0
                    && q.dst[1] >= r[1] - 2.0
                    && q.dst[3] <= r[3] + 2.0
            })
            .map(|(i, _)| i)
            .collect()
    }

    /// 标题文字的期望发射向量（`menu_text_emission_e0315::expect_title_quads` 同式）：
    /// 外层按钮字体的 anchored 发射——锚矩形＝帧矩形平移原点位移（E-0339 契约 C1）。
    fn expect_title_quads(
        p: &AtlasGlyphProvider<'static>,
        text: &str,
        r: [f32; 4],
    ) -> Vec<war3::render::DrawQuad> {
        let flags = war3::font::fontflags_flag("FIXEDSIZE").expect("FIXEDSIZE 旗名");
        let font_size = font_pixel_height_e0224(POPUP_TITLE_FONT_REL * UI_SCALE, 1.0);
        let frame_h = war3::font::textblock::ctx_line_height(
            war3::font::textblock::line_height_source(flags, 0),
            font_size as f32,
            font_size as f32,
            1.0,
        );
        text_markup_quads_e0224_anchored(
            text,
            font_size,
            flags,
            war3::font::MarkupAlign::Left,
            MarkupVAlign::Middle,
            (r[2] - r[0]) + TEXT_WRAP_SLACK_PX,
            [1.0; 4],
            r,
            frame_h,
            1.0,
            0.0,
            &p.face_view(true),
        )
    }

    /// Video 页 9 个下拉框（屏 3）。
    const VIDEO_POPUPS: [&str; 9] = [
        "ResolutionMenu",
        "ModelDetailMenu",
        "AnimQualityMenu",
        "TextureQualityMenu",
        "ParticlesMenu",
        "LightsMenu",
        "ShadowsMenu",
        "OcclusionMenu",
        "SpellFilterMenu",
    ];

    /// 标题文字模板名的全部树节点。出字镜像按**帧名**取节点（`TextLayoutMirror::new_xy`
    /// 同名末者胜）——同名实例共用一份属性；改属性须落在全部同名节点上，读数才不
    /// 依赖「末者胜」这一实现细节。
    fn title_text_nodes(tree: &FrameTree) -> Vec<war3::fdf::tree::NodeId> {
        tree.nodes()
            .iter()
            .filter(|n| n.name.as_deref() == Some(TITLE_TEXT_NODE))
            .map(|n| n.id)
            .collect()
    }

    fn prop(name: &str, values: &[&str]) -> Property {
        Property {
            name: name.to_string(),
            values: values
                .iter()
                .map(|v| war3::fdf::Value::Num((*v).to_string()))
                .collect(),
        }
    }

    /// 屏 3＋Options 控件态（Video 页可见）。
    fn open_options(
        compiler: &TreeCompiler,
        dfa: &Dfa,
        faces: &ValueFaces,
    ) -> (FrameArena, FrameTree, FrameId, OptionsWidgetsState) {
        let (mut arena, tree, root) = build_screen(compiler, dfa, faces, 3);
        let resolve = |k: &str| k.to_string();
        let mut prefs = RuntimePreferences::new();
        let mut ow = OptionsWidgetsState::assemble(&mut arena, &tree, &mut prefs, &resolve, None);
        ow.sync_panel_visibility(&mut arena, 1);
        (arena, tree, root, ow)
    }

    /// T5：下拉标题出字＝帧矩形左移 0.01×ui_scale（10px@800×600）后的 anchored 发射
    /// 逐 quad 相等——九个 Video 页下拉框全量；逐框判别（未平移向量≠读数）。
    #[test]
    fn t5_popup_title_text_inset_from_popup_left() {
        let Some(f) = faces() else {
            return;
        };
        let Some((dfa, faces, compiler)) = load_corpus() else {
            println!("SKIP t5: corpus missing ({CORPUS})");
            return;
        };
        let (mut arena, tree, root, mut ow) = open_options(&compiler, &dfa, &faces);
        let shared =
            war3::menuflow::text_measurer::SharedTextMeasurer::new(f.provider(), UI_SCALE, 1.0);
        ow.text_measurer = Some(shared.handle());
        ow.sync_panel_visibility(&mut arena, 1);
        let p = f.provider();
        let host = host_rect();
        let ov = ow.build_render_overlay(&arena, &tree, root, host, UI_SCALE);
        let rects = layout_px_rects_with_widgets(&arena, &tree, root, host, UI_SCALE, &ov);
        let emit = emit_screen_text_quads_with_state(
            &arena,
            &tree,
            root,
            host,
            UI_SCALE,
            1.0,
            &p,
            None,
            None,
            &[],
            Some(&ov.runtime_text),
        );
        assert_eq!(
            ov.runtime_text.len(),
            10,
            "标题覆写 10 条（ChatSupportMenu 空表零标题）"
        );
        let dx = TITLE_JUST_X * UI_SCALE;
        for name in VIDEO_POPUPS {
            let r = rect_of(&arena, &rects, name);
            let title = ow
                .popup_title(name)
                .unwrap_or_else(|| panic!("{name} 标题"));
            assert!(!title.is_empty());
            let got = inside(&emit.quads, r);
            let shifted = [r[0] + dx, r[1], r[2] + dx, r[3]];
            let exp = expect_title_quads(&p, title, shifted);
            assert!(!exp.is_empty(), "{name}: 期望向量非空");
            assert_eq!(got.len(), exp.len(), "{name}: 标题字形 quad 数");
            for (i, e) in got.iter().zip(&exp) {
                let g = &emit.quads[*i];
                assert_eq!(g.dst, e.dst, "{name}: quad 落位（左内缩 {dx}px）");
                assert_eq!(g.uv, e.uv, "{name}: quad UV");
            }
            // 逐框判别：未平移（旧行为＝贴左沿）的向量与读数不同。
            let old = expect_title_quads(&p, title, r);
            assert_ne!(
                old.first().map(|q| q.dst),
                exp.first().map(|q| q.dst),
                "{name}: 位移向量须区别于未位移向量"
            );
        }
    }

    /// T6：属性撤除回旧读数（回归钉）；纵向位移进屏幕 y；`FontShadowOffset` 只进
    /// 影副本——影＝主＋影偏，主＝帧矩形平移原点位移。
    #[test]
    fn t6_y_offset_and_shadow_offset_do_not_mix() {
        let Some(f) = faces() else {
            return;
        };
        let Some((dfa, faces, compiler)) = load_corpus() else {
            println!("SKIP t6: corpus missing ({CORPUS})");
            return;
        };
        let p = f.provider();
        let host = host_rect();
        let emit_with =
            |arena: &FrameArena, tree: &FrameTree, root: FrameId, ow: &mut OptionsWidgetsState| {
                let ov = ow.build_render_overlay(arena, tree, root, host, UI_SCALE);
                let rects = layout_px_rects_with_widgets(arena, tree, root, host, UI_SCALE, &ov);
                let emit = emit_screen_text_quads_with_state(
                    arena,
                    tree,
                    root,
                    host,
                    UI_SCALE,
                    1.0,
                    &p,
                    None,
                    None,
                    &[],
                    Some(&ov.runtime_text),
                );
                (ov, rects, emit)
            };

        let shared =
            war3::menuflow::text_measurer::SharedTextMeasurer::new(f.provider(), UI_SCALE, 1.0);
        let (mut arena, mut tree, root, mut ow) = open_options(&compiler, &dfa, &faces);
        // 走查侧同持真测回调（标题帧走查矩形＝出字镜像矩形；缺它则两路几何不一致）。
        ow.text_measurer = Some(shared.handle());
        ow.sync_panel_visibility(&mut arena, 1);
        let title_nodes = title_text_nodes(&tree);
        assert!(
            title_nodes.len() > VIDEO_POPUPS.len(),
            "标题文字模板实例节点数 {}",
            title_nodes.len()
        );

        // 逐下拉框断言：读数＝帧矩形平移 `shift` 后的 anchored 期望向量。
        let check_titles = |p: &AtlasGlyphProvider<'static>,
                            ow: &OptionsWidgetsState,
                            arena: &FrameArena,
                            rects: &[(FrameId, [f32; 4])],
                            emit: &war3::render::ScreenTextEmit,
                            shift: [f32; 2],
                            note: &str| {
            for name in VIDEO_POPUPS {
                let r = rect_of(arena, rects, name);
                let title = ow
                    .popup_title(name)
                    .unwrap_or_else(|| panic!("{name} 标题"))
                    .to_string();
                let exp = expect_title_quads(
                    p,
                    &title,
                    [
                        r[0] + shift[0],
                        r[1] + shift[1],
                        r[2] + shift[0],
                        r[3] + shift[1],
                    ],
                );
                let got = inside(&emit.quads, r);
                assert_eq!(got.len(), exp.len(), "{name}: {note} quad 数");
                for (i, e) in got.iter().zip(&exp) {
                    assert_eq!(emit.quads[*i].dst, e.dst, "{name}: {note}");
                    assert_eq!(emit.quads[*i].uv, e.uv, "{name}: {note} UV");
                }
            }
        };

        // (a) 属性撤除 ⇒ 全部标题贴左沿（旧行为读数＝未平移 anchored 向量；回归钉）。
        for id in &title_nodes {
            tree.node_mut(*id)
                .unwrap()
                .properties
                .retain(|p| p.name != "FontJustificationOffset");
        }
        let (_, rects, emit) = emit_with(&arena, &tree, root, &mut ow);
        check_titles(
            &p,
            &ow,
            &arena,
            &rects,
            &emit,
            [0.0, 0.0],
            "(a) 属性撤除＝未平移读数",
        );

        // (b) 纵向：FontJustificationOffset 0.01 -0.002 ⇒ 屏幕系下移 2px、右移 10px。
        for id in &title_nodes {
            tree.node_mut(*id)
                .unwrap()
                .properties
                .push(prop("FontJustificationOffset", &["0.01", "-0.002"]));
        }
        let (_, rects, emit) = emit_with(&arena, &tree, root, &mut ow);
        check_titles(&p, &ow, &arena, &rects, &emit, [10.0, 2.0], "(b) 纵向位移");

        // (c) 叠加影色＋FontShadowOffset 0.002 -0.002：主文字仍带原点位移 (10,0)，影＝主＋影偏。
        for id in &title_nodes {
            let n = tree.node_mut(*id).unwrap();
            n.properties.retain(|p| p.name != "FontJustificationOffset");
            n.properties
                .push(prop("FontJustificationOffset", &["0.01", "0.0"]));
            n.properties
                .push(prop("FontShadowColor", &["0.0", "0.0", "0.0", "0.9"]));
            n.properties
                .push(prop("FontShadowOffset", &["0.002", "-0.002"]));
        }
        let (_, rects, emit) = emit_with(&arena, &tree, root, &mut ow);
        // 影偏 0.002 -0.002 @ui_scale 1000 ⇒ x＋2px、y（y-up −2px）屏幕系＋2px（半元舍入）。
        let delta = [2.0f32; 4];
        for name in VIDEO_POPUPS {
            let r = rect_of(&arena, &rects, name);
            let title = ow
                .popup_title(name)
                .unwrap_or_else(|| panic!("{name} 标题"))
                .to_string();
            let exp = expect_title_quads(&p, &title, [r[0] + 10.0, r[1], r[2] + 10.0, r[3]]);
            let got = inside(&emit.quads, r);
            assert_eq!(
                got.len(),
                2 * exp.len(),
                "{name}: (c) 逐字形影先主后＝主 quad 数×2"
            );
            for (k, e) in exp.iter().enumerate() {
                let shadow = &emit.quads[got[2 * k]];
                let main = &emit.quads[got[2 * k + 1]];
                assert_eq!(main.dst, e.dst, "{name}: (c) 主文字带原点位移");
                assert_eq!(
                    [
                        shadow.dst[0] - main.dst[0],
                        shadow.dst[1] - main.dst[1],
                        shadow.dst[2] - main.dst[2],
                        shadow.dst[3] - main.dst[3]
                    ],
                    delta,
                    "{name}: (c) 影＝主＋FontShadowOffset 像素位移（不串原点位移）"
                );
            }
        }
    }
}

/// 帧名→布局像素矩形。
#[cfg(feature = "fontraster")]
fn rect_of(arena: &FrameArena, rects: &[(FrameId, [f32; 4])], name: &str) -> [f32; 4] {
    rects
        .iter()
        .find(|(fid, _)| arena.body(*fid).fdf_name.as_deref() == Some(name))
        .map(|(_, r)| *r)
        .unwrap_or_else(|| panic!("帧 {name} 布局矩形"))
}
