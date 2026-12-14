//! E-0287 事实②（屏 21 `CTeamColorMenu` 槽55 浮点域）× E-0321 增补 Q3（`FUN_6f29eac0` 高度式）
//! 消费＋三屏（21/22/23）slot55 对表全钉（E-0287 事实①–④）——写码窗 SP-STATION-W
//! （菜单台账 R195，2026-12-11）。
//!
//! 权威面：`docs/evidence/e0287.md` 事实①（三屏槽3/槽55 指针与 vtable 槽数）／事实②（屏 21
//! 槽55 `FUN_6f290fb0`：通道注册＋浮点域写站）／事实③（屏 22 四子帧零注册）／事实④（屏 23
//! 空桩）；`docs/evidence/e0321.md` 增补 Q3（高度式与翻向门）；`docs/evidence/e0169.md`
//! 事实⑦（`CListBoxWar3` 基类 ctor 缺省）。
//!
//! 验收向量母本＝在库 raw（零桥复读；消费窗零 REA job）：
//! - `evidence/raw/out-20261118234802-e0287c-pseudo-singles-hrh4.json` LF 归一 sha256
//!   `76c4cf99f11de220ee47fcd859f4e76b01ec171919d8b0da35283cb21a67d7c6`（44,938 B）——
//!   `FUN_6f290fb0` 伪码（T1 机械提取八条浮点域写站）；
//! - `evidence/raw/out-20261116154217-ev-p1-mousehit-i-bases-uxi2.json` sha256
//!   `c6761f161fe93553ac3e81d2c54ce96c0a1b8a0f56db0cf5ec258fd15d99d07b`（188,422 B）——
//!   `FUN_6f29eac0` 伪码（T3 机械提取高度式）。
//!
//! 钉值机械引用／模型逐句转录；期望值不取自本实现输出（T3 参照式由 raw 位型与 raw 项序
//! 现场重算）。全量未跑（多窗口令）。

mod common;

use std::path::{Path, PathBuf};

use war3::fdf::cframe::{def_node_from_tree, FrameArena};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::LayoutRect;
use war3::fdf::slot55::loading_band::PLAYER_SLOT_TABLE;
use war3::fdf::tree::Definitions;
use war3::fdf::value::ValueFaces;
use war3::glue::builders::{builder, ANCHOR_EXCEPTIONS, MINIMAP_INLINE_CTOR};
use war3::glue::events::{
    named_pairs_for, EventChannel, RegForm, Slot3Cases, SCREEN_EVENTS, SCREEN_SLOT3_CASES,
};
use war3::glue::screenmgr::{ScreenDisposition, UNSUPPORTED_DISPOSITIONS, UNSUPPORTED_SCREENS};
use war3::glue::teamsetup::screen21_forward::{FN_SCREEN21_SLOT3_FORWARD, SCREEN21_VT};
use war3::glue::teamsetup::{
    teamcolor_menu_height_ui, FN_TEAMCOLOR_MENU_SLOT55, TEAMCOLOR_MENU_HEIGHT_PAD_UI,
    TEAMCOLOR_MENU_ITEM_GAP_UI, TEAMCOLOR_MENU_ITEM_HEIGHT_UI, TEAMCOLOR_MENU_PAD_200_UI,
    TEAMCOLOR_MENU_PAD_208_UI, TEAMCOLOR_MENU_SLOT55_FLOAT_WRITES,
};
use war3::glue::vtables::SCREEN_VTABLES;
use war3::loader::installroot::open_install_root_default;
use war3::menuflow::lan::subscreen::SubScreenInstance;
use war3::menuflow::lan::teamsetup_ui::{
    compute_teamsetup_layout, PopupFace, SlotPopupKind, TeamSetupUiState,
};
use war3::menuflow::lan::LanChatroomState;
use war3::mpq::chain::{ArchiveChain, OpenedFile};

/// E-0287 事实① 表：`(屏, vtable, 槽数, 槽3, 槽55)`——详情档事实① 原文直录。
const E0287_FACT1: [(u8, u32, u32, u32, u32); 3] = [
    (21, 0x6f97_989c, 95, 0x6f29_6b80, 0x6f29_0fb0),
    (22, 0x6f98_3570, 57, 0x6f09_b470, 0x6f2b_da00),
    (23, 0x6f98_32a8, 59, 0x6f09_b470, 0x6f29_0200),
];
/// E-0287 事实② 浮点域写站期望（行＝`(CTeamColorMenu 对象偏移, 位型)`；详情档原文
/// `+0x230=0x3c54fdf4`／`+0x234=0`／`+0x200..+0x20c=0x3c03126f`×4／`+0x210=1`／`+0x214=1`；
/// 四内缩域的档内书写序 `+0x200..+0x20c` 在此按 raw 赋值序 `200/204/20c/208` 展开）。
const E0287_FACT2_WRITES: [(u32, u32); 8] = [
    (0x230, 0x3c54_fdf4),
    (0x234, 0),
    (0x200, 0x3c03_126f),
    (0x204, 0x3c03_126f),
    (0x20c, 0x3c03_126f),
    (0x208, 0x3c03_126f),
    (0x210, 1),
    (0x214, 1),
];
/// `FUN_6f29eac0` 高度式行（raw 伪码去空白逐字）。
const FORMULA_CANONICAL: &str =
    "local_4c=(float)in_ECX[0x82]+(float)in_ECX[0x80]+(float)in_ECX[0x8c]*fVar7+(float)in_ECX[0x8d]*fVar7+0.0025;";
/// E-0287 事实③ 屏 22 四站（`FUN_6f2bda00`：名→字段→接收类）。
const E0287_FACT3: [(&str, u32, &str); 4] = [
    ("LoadingPlayerSlotReadyHighlight", 0x174, "HIGHLIGHT"),
    ("LoadingPlayerSlotLevel", 0x168, "TEXT"),
    ("LoadingPlayerSlotName", 0x16c, "TEXT"),
    ("LoadingPlayerSlotRace", 0x170, "TEXT"),
];

const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const RAW_E0287C: (&str, &str, usize) = (
    "evidence/raw/out-20261118234802-e0287c-pseudo-singles-hrh4.json",
    "76c4cf99f11de220ee47fcd859f4e76b01ec171919d8b0da35283cb21a67d7c6",
    44_938,
);
const RAW_IBASES: (&str, &str, usize) = (
    "evidence/raw/out-20261116154217-ev-p1-mousehit-i-bases-uxi2.json",
    "c6761f161fe93553ac3e81d2c54ce96c0a1b8a0f56db0cf5ec258fd15d99d07b",
    188_422,
);

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const HOST: LayoutRect = LayoutRect {
    c: [0.0, 0.0, 600.0, 800.0],
};
/// 800×600 宿主分轴定标（`W/0.8`＝`H/0.6`＝1000）。
const UI_SCALE: f32 = 1000.0;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// 读仓内证据件并归一 LF（autocrlf 检出形的 CRLF 不入哈希）。
fn read_lf(rel: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel);
    let raw = std::fs::read(&path).unwrap_or_else(|e| panic!("读 {rel}: {e}"));
    raw.into_iter().filter(|&b| b != b'\r').collect()
}

/// raw 文本 `[head, tail)` 首现区间（函数体切片）。
fn region<'a>(raw: &'a str, head: &str, tail: &str) -> &'a str {
    let a = raw
        .find(head)
        .unwrap_or_else(|| panic!("raw 缺函数头 {head}"));
    let b = raw[a..]
        .find(tail)
        .unwrap_or_else(|| panic!("raw 缺终止锚 {tail}"))
        + a;
    &raw[a..b]
}

/// `FUN_6f290fb0` 体浮点域写站：`in_ECX[0xNN] = <字面量>;` 按体序收集 `(下标, 位型)`
/// （`in_ECX[0x8e] = iVar2;` 类非字面量写站不入表）。
fn slot55_writes(body: &str) -> Vec<(u32, u32)> {
    const TAG: &str = "in_ECX[0x";
    let mut out = Vec::new();
    let mut rest = body;
    while let Some(p) = rest.find(TAG) {
        let after = &rest[p + TAG.len()..];
        let close = after.find(']').expect("写站下标闭合");
        let idx = u32::from_str_radix(&after[..close], 16).expect("下标为十六进制");
        let rhs = &after[close + 1..];
        // 读站（`in_ECX[0x8e];`／`in_ECX[0x8e] + 0xd0`）非写——跳过。
        let Some(eq) = rhs
            .find(|c: char| c != ' ')
            .filter(|&e| rhs.as_bytes()[e] == b'=')
        else {
            rest = &after[close + 1..];
            continue;
        };
        let end = rhs[eq + 1..].find(';').expect("写站分号") + eq + 1;
        let token = rhs[eq + 1..end].trim();
        let literal = match token.strip_prefix("0x") {
            Some(h) => u32::from_str_radix(h, 16).ok(),
            None if token.bytes().all(|b| b.is_ascii_digit()) && !token.is_empty() => {
                token.parse().ok()
            }
            None => None,
        };
        if let Some(v) = literal {
            out.push((idx, v));
        }
        rest = &rhs[end + 1..];
    }
    out
}

/// 去空白＋解 JSON 转义行分隔（content 文本内 JSON 套 JSON 的 `\\r\\n` 一并收敛）。
fn compact(s: &str) -> String {
    let mut t = s.to_string();
    while t.contains("\\\\") {
        t = t.replace("\\\\", "\\");
    }
    let t = t.replace("\\r", "").replace("\\n", "");
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

/// T0：raw 活档身份钉（LF 归一 sha256＋字节数＋Game.dll subject）。
#[test]
fn t0_raw_identity_pins() {
    for (rel, want, size) in [RAW_E0287C, RAW_IBASES] {
        let lf = read_lf(rel);
        assert_eq!(lf.len(), size, "{rel} LF 归一字节数");
        assert_eq!(hex(&common::sha256(&lf)), want, "{rel} LF 归一 sha256");
        let text = String::from_utf8(lf).expect("raw 为 UTF-8");
        assert!(
            text.contains(GAME_DLL_SHA256),
            "{rel} subject 应为基准 Game.dll"
        );
    }
}

/// T1：屏 21 槽55 浮点域写站——raw 机械提取 ↔ 产品写站表 ↔ 详情档原文三方对合。
#[test]
fn t1_slot55_float_writes_match_raw() {
    let raw = String::from_utf8(read_lf(RAW_E0287C.0)).expect("raw 为 UTF-8");
    let body = region(&raw, "undefined4 FUN_6f290fb0(void)", "return 1;");
    // 通道注册对（事实②：`FUN_6f0bf290(5,this,1)`＝E-0102 [21] direct(5)）与主对象写站在场。
    assert!(body.contains("FUN_6f0bf290(5,in_ECX,1);"));
    assert!(
        body.contains("in_ECX[0x8e] = iVar2;"),
        "主对象 [+0x238] 写站"
    );
    let got = slot55_writes(body)
        .into_iter()
        .map(|(idx, v)| (idx * 4, v))
        .collect::<Vec<_>>();
    assert_eq!(
        got,
        E0287_FACT2_WRITES.to_vec(),
        "raw 写站（下标×4＝对象偏移）"
    );
    assert_eq!(
        TEAMCOLOR_MENU_SLOT55_FLOAT_WRITES.to_vec(),
        got,
        "产品写站表＝raw 体序"
    );
}

/// T2：位型解码——条目高 `0x3c54fdf4`＝f32 0.013（详情档标签「0.0128f」＝勘误候选：
/// 0.0128 的位型是 `0x3c51b717`）；内缩 `0x3c03126f`＝f32 0.008；基类缺省 0.02 非本值。
#[test]
fn t2_bit_patterns_decode() {
    assert_eq!(TEAMCOLOR_MENU_ITEM_HEIGHT_UI.to_bits(), 0x3c54_fdf4);
    assert_eq!(0.013f32.to_bits(), 0x3c54_fdf4, "0x3c54fdf4＝0.013f");
    assert_eq!(0.0128f32.to_bits(), 0x3c51_b717, "0.0128f 是另一位型");
    assert_eq!(TEAMCOLOR_MENU_ITEM_GAP_UI.to_bits(), 0);
    assert_eq!(TEAMCOLOR_MENU_PAD_208_UI.to_bits(), 0x3c03_126f);
    assert_eq!(TEAMCOLOR_MENU_PAD_200_UI.to_bits(), 0x3c03_126f);
    assert_eq!(0.008f32.to_bits(), 0x3c03_126f, "0x3c03126f＝0.008f");
    // E-0169 事实⑦：`CListBoxWar3` ctor 缺省 `+0x230=0.02f`——派生类覆写后不得再等于它。
    assert_ne!(TEAMCOLOR_MENU_ITEM_HEIGHT_UI.to_bits(), 0.02f32.to_bits());
    // 800×600 像素面：条目 13px、内缩 8px。
    assert!((TEAMCOLOR_MENU_ITEM_HEIGHT_UI * UI_SCALE - 13.0).abs() < 1e-3);
    assert!((TEAMCOLOR_MENU_PAD_208_UI * UI_SCALE - 8.0).abs() < 1e-3);
}

/// T3：`FUN_6f29eac0` 高度式——raw 项序机械提取，参照式由 raw 位型现场重算，产品纯核逐位对合。
#[test]
fn t3_height_formula_matches_raw() {
    let raw = String::from_utf8(read_lf(RAW_IBASES.0)).expect("raw 为 UTF-8");
    let body = region(
        &raw,
        "void FUN_6f29eac0(int param_1,int param_2,uint param_3,undefined4 param_4,int param_5)",
        "return;",
    );
    let c = compact(body);
    assert!(c.contains(FORMULA_CANONICAL), "raw 高度式行逐字在场\n{c}",);
    for anchor in [
        "fVar7=(float)((double)(int)(param_5+param_3)",
        "FUN_6f0bd960(fVar8);",
        "FUN_6f0bd7c0(local_4c);",
        "in_ECX[0x85]=1;",
        "in_ECX[0x84]=1;",
        "if(local_60-local_4c<=0.0){uVar4=7;uVar5=1;}else{uVar4=1;uVar5=7;}",
    ] {
        assert!(c.contains(anchor), "raw 锚缺席：{anchor}");
    }
    // 项序：式内 `in_ECX[0xNN]` 出现序＝`[+0x208, +0x200, +0x230, +0x234]`。
    let order = slot55_idx_order(FORMULA_CANONICAL)
        .into_iter()
        .map(|i| i * 4)
        .collect::<Vec<_>>();
    assert_eq!(order, vec![0x208, 0x200, 0x230, 0x234]);

    // 参照式＝raw 位型（T1 同源提取）× raw 项序现场重算。
    let bits = E0287_FACT2_WRITES;
    let f = |off: u32| f32::from_bits(bits.iter().find(|&&(o, _)| o == off).unwrap().1);
    assert_eq!(0.0025f32.to_bits(), TEAMCOLOR_MENU_HEIGHT_PAD_UI.to_bits());
    for n in 0u32..=64 {
        let want = f(0x208) + f(0x200) + f(0x230) * n as f32 + f(0x234) * n as f32 + 0.0025f32;
        assert_eq!(
            teamcolor_menu_height_ui(n).to_bits(),
            want.to_bits(),
            "n={n} 高度式逐位"
        );
    }
    // 十进制锚（UI 域）：`0.008+0.008+0.013·n+0.0025`。
    for (n, want) in [
        (0u32, 0.0185f32),
        (1, 0.0315),
        (5, 0.0835),
        (12, 0.1745),
        (13, 0.1875),
    ] {
        assert!((teamcolor_menu_height_ui(n) - want).abs() < 1e-6, "n={n}");
    }
    // 负钉：旧工程承载 `0.006·2+0.020·n+0.0025`（基类缺省行高＋无出处内缩）不再命中。
    let legacy = 0.006f32 * 2.0 + 0.020f32 * 12.0 + 0.0025f32;
    assert!((legacy - teamcolor_menu_height_ui(12)).abs() > 0.07);
}

/// 式内 `in_ECX[0xNN]` 下标出现序。
fn slot55_idx_order(s: &str) -> Vec<u32> {
    const TAG: &str = "in_ECX[0x";
    let mut out = Vec::new();
    let mut rest = s;
    while let Some(p) = rest.find(TAG) {
        let after = &rest[p + TAG.len()..];
        let close = after.find(']').expect("下标闭合");
        out.push(u32::from_str_radix(&after[..close], 16).expect("下标为十六进制"));
        rest = &after[close + 1..];
    }
    out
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

/// T4：真语料点击链——屏 11 `TeamSetup` `CTeamColorMenu` 两族（队伍/颜色）弹窗几何＝高度式×定标
/// （条目 13px／上内缩 8px）。内嵌 `CMenu` 三族（名称/种族/残障）自 2026-12-14 起按
/// `StandardPopupMenuMenuTemplate`×`CMenu::Layout` 分型（E-0315 事实④），几何钉移至
/// `menu_lobby_dropdown_e0321` T3；本测对三族只核「可展开」。
#[test]
fn t4_real_corpus_popup_geometry_follows_formula() {
    let root = Path::new(CORPUS);
    if !root.join("War3xLocal.mpq").exists() {
        println!("SKIP t4: 语料根缺席 ({CORPUS})");
        return;
    }
    let gamedir_str = format!("{}\\", root.canonicalize().unwrap().to_string_lossy());
    let mut chain = ArchiveChain::new();
    let opened = open_install_root_default(&gamedir_str, &mut chain).expect("打开安装根");
    let gamedir = PathBuf::from(opened.root.base());

    let game_dll = std::fs::read(gamedir.join("Game.dll")).expect("读取 Game.dll");
    let pe = war3::pe::PeImage::parse(&game_dll).expect("解析 Game.dll");
    let dfa = Dfa::from_pe(&pe).expect("解析 FDF DFA");
    let faces = ValueFaces::from_pe(&pe).expect("解析 FDF ValueFaces");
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
    .expect("装载 FDF 定义");
    let compiler = defs.compiler().expect("构造 TreeCompiler");
    let strings = compiler.strings().expect("串域");
    let resolve = |k: &str| {
        strings
            .resolve(k)
            .map(str::to_string)
            .unwrap_or_else(|_| k.to_string())
    };

    let mut chat = LanChatroomState::default();
    chat.teamsetup_ui = TeamSetupUiState::build(&compiler, &dfa, &faces, &resolve);
    assert!(
        chat.teamsetup_ui.template.is_some(),
        "PlayerSlot.fdf 须编译"
    );
    chat.open_hosted("%s's Game", "玩家测试", None, None, 0x648, 1, 8);
    assert_eq!(chat.slots.len(), 2);
    // 槽 1 置 Open（房主可经 NameMenu 改槽态）。
    chat.slots[1].slot_status = 0;

    let game = compiler
        .build("GameChatroom", &dfa, &faces)
        .expect("编译 GameChatroom");
    let game_def = def_node_from_tree(&game, game.root());
    let mut arena = FrameArena::new();
    let game_root = arena.build_from_defs(&game_def);
    let ov = war3::render::frameui::WidgetRenderOverlay::default();
    let rects = war3::render::frameui::layout_px_rects_with_widgets(
        &arena, &game, game_root, HOST, UI_SCALE, &ov,
    );
    let ts_px = rects
        .iter()
        .find_map(|&(fid, r)| {
            (arena.body(fid).fdf_name.as_deref() == Some("TeamSetupContainer")).then_some(r)
        })
        .expect("GameChatroom 应含 TeamSetupContainer");
    let layout = compute_teamsetup_layout(
        ts_px,
        UI_SCALE,
        &chat.slots,
        chat.map_lobby_meta.as_ref(),
        &chat.teamsetup_ui.strings,
    );
    assert_eq!(layout.rows.len(), 2);

    // `PlayerSlot` 模板子帧相对矩形（控件命中点）。
    let tmpl = chat.teamsetup_ui.template.clone().unwrap();
    let p_def = def_node_from_tree(&tmpl, tmpl.root());
    let mut p_arena = FrameArena::new();
    let p_root = p_arena.build_from_defs(&p_def);
    let control_center = |row: [f32; 4], name: &str| -> (f32, f32) {
        let p_rects = war3::render::frameui::layout_px_rects_with_widgets(
            &p_arena,
            &tmpl,
            p_root,
            SubScreenInstance::root_rect(row, HOST),
            UI_SCALE,
            &ov,
        );
        let r = p_rects
            .iter()
            .find_map(|&(fid, r)| {
                (p_arena.body(fid).fdf_name.as_deref() == Some(name)).then_some(r)
            })
            .unwrap_or_else(|| panic!("PlayerSlot 应含 {name}"));
        (row[0] + (r[0] + r[2]) * 0.5, row[1] + (r[1] + r[3]) * 0.5)
    };
    let press = |chat: &mut LanChatroomState, x: f32, y: f32| {
        let _ = chat.handle_mouse_press_ex(&arena, &game, game_root, HOST, UI_SCALE, x, y);
    };

    let item_px = TEAMCOLOR_MENU_ITEM_HEIGHT_UI * UI_SCALE;
    let pad_px = TEAMCOLOR_MENU_PAD_208_UI * UI_SCALE;
    // (行, 控件, 弹窗种类, 条目数)；NameMenu＝房主改槽 1（本槽 Name 不可编辑）。
    let mut opened = 0;
    for (row, control, kind, n) in [
        (1usize, "NameMenu", SlotPopupKind::Name, 5usize),
        (0, "RaceMenu", SlotPopupKind::Race, 5),
        (0, "TeamButton", SlotPopupKind::Team, 2),
        (0, "ColorButton", SlotPopupKind::Color, 12),
        (0, "HandicapMenu", SlotPopupKind::Handicap, 6),
    ] {
        let (cx, cy) = control_center(layout.rows[row].rect_px, control);
        press(&mut chat, cx, cy);
        let popup = chat
            .teamsetup_ui
            .active_popup
            .clone()
            .unwrap_or_else(|| panic!("点击 {control} 应展开弹窗"));
        assert_eq!(popup.kind, kind, "{control}");
        assert_eq!(popup.item_pxs.len(), n, "{control} 条目数");
        if matches!(kind, SlotPopupKind::Team | SlotPopupKind::Color) {
            assert!(
                matches!(popup.face, PopupFace::TeamColor(_)),
                "{control} 应为 CTeamColorMenu 族"
            );
            let want_h = teamcolor_menu_height_ui(n as u32) * UI_SCALE;
            let got_h = popup.menu_px[3] - popup.menu_px[1];
            assert!(
                (got_h - want_h).abs() < 0.05,
                "{control} 弹窗高 {got_h}≠{want_h}"
            );
            for (i, &ir) in popup.item_pxs.iter().enumerate() {
                assert!(
                    (ir[3] - ir[1] - item_px).abs() < 1e-3,
                    "{control} 条目 {i} 高"
                );
                let want_top = popup.menu_px[1] + pad_px + i as f32 * item_px;
                assert!(
                    (ir[1] - want_top).abs() < 1e-3,
                    "{control} 条目 {i} 纵向位置"
                );
            }
            // 条目带之下＝下内缩 0.008＋尾部补值 0.0025。
            let last = popup.item_pxs[n - 1];
            assert!(
                (popup.menu_px[3] - last[3] - 10.5).abs() < 0.05,
                "{control} 底部余量"
            );
        } else {
            assert!(
                matches!(popup.face, PopupFace::CMenu(_)),
                "{control} 应为内嵌 CMenu 族"
            );
        }
        opened += 1;
        press(&mut chat, 2.0, 2.0); // 点容器外关闭
        assert!(
            chat.teamsetup_ui.active_popup.is_none(),
            "{control} 弹窗应已关闭"
        );
    }
    assert_eq!(opened, 5);
    // 负钉：旧 `.max(16.0)` 行高下限不再生效（13px≠16px）。
    assert!(item_px < 16.0);
}

/// T5：三屏 slot55 对表全钉（E-0287 事实①–④）。
#[test]
fn t5_three_screens_slot55_table() {
    for (i, vt, slots, slot3, slot55) in E0287_FACT1 {
        let i = i as usize;
        let e = &SCREEN_EVENTS[i];
        assert_eq!(
            (e.slot3_va, e.slot55_va),
            (slot3, slot55),
            "屏 {i} 槽3/槽55"
        );
        let v = &SCREEN_VTABLES[i];
        assert_eq!(
            (v.vtable_va, v.slot_count),
            (vt, slots),
            "屏 {i} vtable/槽数"
        );
        assert_eq!(e.class, v.class, "屏 {i} 类名两表同源");
        assert!(matches!(SCREEN_SLOT3_CASES[i], Slot3Cases::NoSwitch));
        assert!(UNSUPPORTED_SCREENS.contains(&(i as u8)));
        assert!(named_pairs_for(i as u8).is_empty(), "屏 {i} 零名注册");
    }
    assert_eq!(
        UNSUPPORTED_DISPOSITIONS[5..]
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        vec![
            ScreenDisposition::Slot55Verified,
            ScreenDisposition::Slot55Verified,
            ScreenDisposition::Slot55Verified
        ],
        "eee4c907 D1 改判在库"
    );
    // 事实②：屏 21＝通道事件 5 注册（`FUN_6f0bf290(5,this,1)`）＋零名注册。
    let e21 = &SCREEN_EVENTS[21];
    assert_eq!(e21.registrations.len(), 1);
    let reg = &e21.registrations[0];
    assert!(matches!(reg.form, RegForm::Direct));
    assert_eq!((reg.event, reg.name), (5, ""));
    assert_eq!(reg.channel, EventChannel::TeamColorList);
    assert_eq!(reg.channel.key(), 0x4009_006b);
    assert_eq!(reg.channel.primitive_va(), 0x6f0b_f290);
    assert_eq!(FN_TEAMCOLOR_MENU_SLOT55, e21.slot55_va);
    assert_eq!(SCREEN21_VT, SCREEN_VTABLES[21].vtable_va);
    // 槽3 `FUN_6f296b80`＝可见门体→转发 `FUN_6f296640`（E-0273 增补 MENU-EV3）。
    assert_eq!(FN_SCREEN21_SLOT3_FORWARD, 0x6f29_6640);
    assert_ne!(FN_SCREEN21_SLOT3_FORWARD, e21.slot3_va);
    // 事实③：屏 22＝四子帧、全零事件注册。
    let rows = PLAYER_SLOT_TABLE
        .rows
        .iter()
        .flat_map(|r| r.expand())
        .collect::<Vec<_>>();
    let got = rows
        .iter()
        .map(|r| (r.name.as_str(), r.field.unwrap(), r.kind.as_str()))
        .collect::<Vec<_>>();
    assert_eq!(got, E0287_FACT3.to_vec());
    assert!(rows.iter().all(|r| r.event.is_none()));
    assert_eq!(PLAYER_SLOT_TABLE.slot55_va, SCREEN_EVENTS[22].slot55_va);
    assert_eq!(PLAYER_SLOT_TABLE.index, 22);
    // 事实④：屏 23＝空覆写桩（恒成功零构建）。
    assert!(SCREEN_EVENTS[23].registrations.is_empty());
    assert_eq!(builder(23).unwrap().frame_def, "MinimapImage");
    assert_eq!(builder(23).unwrap().ctor_va, 0x6f0a_2c20);
    assert_eq!(MINIMAP_INLINE_CTOR, 23);
    assert_eq!(builder(21).unwrap().frame_def, "TeamColorMenu");
    assert_eq!(builder(22).unwrap().frame_def, "LoadingPlayerSlot");
    for i in [21u8, 22] {
        assert!(ANCHOR_EXCEPTIONS.contains(&i));
    }
}
