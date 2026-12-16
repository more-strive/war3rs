//! LISTLAYOUT-W 验收套件（菜单台账 R430·E-0169 增补三 slot-71 行窗段「行内容宽
//! 随滚动条可见性收窄」消费，2026-12-16）。
//! 任务记录 `.zcode/plans/listlayout-w-20261216.md`「证据契约」C1–C4 的验收向量。
//!
//! 证据（全部在库，零新取证）：
//! - E-0169 增补三（R400 LIST-ANCHOR-W4）slot-71 `FUN_6f28e690` 行窗段：行宽参
//!   `[ebp-8]=[ebp-0x10]−(2×[+0x204]+st0)`（站 0x6f28e8da/df/e3；st0＝滚动条布局
//!   节点 `vt[+0x18]` 宽 getter 返值，站 0x6f28e8ae/b1＋fstp 0x6f28e8c4）；滚动条
//!   缺席或隐/禁（`[sb+0xb0]&3!=0`）时 `[ebp-8]=[ebp-0x10]−2×[+0x204]`（站
//!   0x6f28e8d6 无滚动条支）；逐行 SetWidth `FUN_6f0bd960`（站 0x6f28e968，仅
//!   `(local_8∨[+0x218])∧0.0<local_c` 施加）。raw e277e 全体伪码 L93-103/117-119。
//! - E-0169 增补二（R398）可见性门：count>visible→SHOW（`[sb+0xb0]&3==0`）／
//!   count≤visible→HIDE（`&3!=0`）＝行宽支的滚动条状态输入（门后状态）。
//! - E-0169 增补三 触发链：slot11 门 `FUN_6f297f70`（CListBoxWar3 vt 0x6f976390
//!   slot11：[+0x214]→vt[72]／[+0x210]→vt[71]／尾 FUN_6f0a2300）＋CMapList 覆写
//!   `FUN_6f297fd0`（vt 0x6f9785fc slot11：[+0x23c]→FUN_6f2a1500→尾调基门·ret 0xc）。
//! - E-0325 增补十一：滚动条帧宽＝模板 `Width 0.0165`（MapListBox.fdf/ListBoxWar3.fdf
//!   `INHERITS WITHCHILDREN` 无 Width 覆写）。
//! - E-0322④：首可见行反向式（`ListScrollState::first_visible` 已消费＝对账一致面）。
//!
//! 覆盖：
//! - T1（C1）：`row_content_width_ui` UI 域行宽参纯核（active 减 0.0165／hidden
//!   原形 w−2×内缩＋表达式序钉）；
//! - T2（C2）：`row_rect_px_xy_scrolled` 像素域行矩形（active 右缘 −滚动条帧宽／
//!   hidden 全宽／content≤0 回退基宽＝`0.0<local_c` 门）；
//! - T3（C4）：slot-71 行窗段＋slot11 门＋CMapList 覆写站字节钉（Game.dll 哈希门）；
//! - T4（C3 V8/V9）：屏 9 overlay active（16>cap13）收窄＋Some／hidden（3≤cap13）
//!   全宽＋None；
//! - T5（C3 V11）：屏 5 overlay active（6>cap5）／hidden（1≤cap5）；
//! - T6（C3 V10）：屏 8 overlay active（20>cap12）／hidden（2≤cap12）。
//!
//! 语料门：testdata 安装根缺席即 skip（带原因行，不静默）。

use std::path::{Path, PathBuf};

use war3::fdf::cframe::{def_node_from_tree, FrameArena, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::{LayoutRect, UiScale};
use war3::fdf::tree::{FrameTree, TreeCompiler};
use war3::fdf::value::ValueFaces;
use war3::glue::builders::builder;
use war3::glue::maplist::{listbox_layout, LIST_BOX_INSET_UI, ROW_HEIGHT_UI, SCROLLBAR_WIDTH_UI};
use war3::glue::screenmgr::GlueMgr;
use war3::loader::installroot::{hex_lower, open_install_root_default, Sha256};
use war3::menuflow::lan::{LanGameEntry, LanJoinState};
use war3::menuflow::maplist::SkirmishMapListState;
use war3::mpq::chain::{ArchiveChain, OpenedFile};
use war3::pe::PeImage;
use war3::render::frameui::{layout_px_rects_with_widgets, WidgetRenderOverlay};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
/// 宿主矩形 E-0005 800×600；`LayoutRect.c = [下, 左, 上, 右]`。
const HOST: LayoutRect = LayoutRect {
    c: [0.0, 0.0, 600.0, 800.0],
};
/// 菜单 UI 比例（800/0.8）。
const UI_SCALE: f32 = 1000.0;

fn sha256_hex(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    hex_lower(&h.finalize())
}

struct Corpus {
    dfa: Dfa,
    faces: ValueFaces,
    compiler: TreeCompiler,
}

/// 语料 Game.dll 字节（哈希门；字节钉与 vt 直读共用）。
fn load_game_dll() -> Option<Vec<u8>> {
    let root_dir = Path::new(CORPUS);
    if !root_dir.is_dir() {
        return None;
    }
    let gamedir_str = format!("{}\\", root_dir.canonicalize().ok()?.to_string_lossy());
    let mut chain = ArchiveChain::new();
    let opened = open_install_root_default(&gamedir_str, &mut chain).ok()?;
    let gamedir = PathBuf::from(opened.root.base());
    let bytes = std::fs::read(gamedir.join("Game.dll")).ok()?;
    assert_eq!(sha256_hex(&bytes), GAME_DLL_SHA256, "Game.dll 身份门");
    Some(bytes)
}

/// 生效 MPQ 链装载 FrameDef 语料（与 `menu_s8rows_slot72_consume_e0169` 同式）。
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
    assert_eq!(sha256_hex(&game_dll_bytes), GAME_DLL_SHA256);
    let pe = PeImage::parse(&game_dll_bytes).ok()?;
    let dfa = Dfa::from_pe(&pe).ok()?;
    let faces = ValueFaces::from_pe(&pe).ok()?;
    let toc = {
        let OpenedFile::ArchiveHit {
            filerec: Some(fid), ..
        } = chain
            .open_file("UI\\FrameDef\\FrameDef.toc".as_bytes(), 0, &gamedir)
            .ok()?
        else {
            return None;
        };
        let size = chain.files[fid].block.as_ref().unwrap().entry.real_size as usize;
        let mut buf = vec![0u8; size];
        let mut done = 0;
        while done < size {
            let n = chain
                .read_file_rec(fid, done as u64, &mut buf[done..])
                .ok()?;
            assert!(n > 0);
            done += n;
        }
        String::from_utf8_lossy(&buf).into_owned()
    };
    let mut paths: Vec<String> = toc.split_whitespace().map(str::to_owned).collect();
    for extra in [
        "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
        "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
        "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
    ] {
        paths.push(extra.to_string());
    }
    let defs = war3::fdf::tree::Definitions::load(paths, |p| {
        let fid = match chain.open_file(p.as_bytes(), 0, &gamedir) {
            Ok(OpenedFile::ArchiveHit {
                filerec: Some(fid), ..
            }) => fid,
            _ => {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    p.to_string(),
                ));
            }
        };
        let size = chain.files[fid].block.as_ref().unwrap().entry.real_size as usize;
        let mut buf = vec![0u8; size];
        let mut done = 0;
        while done < size {
            let n = chain
                .read_file_rec(fid, done as u64, &mut buf[done..])
                .map_err(|e| std::io::Error::other(format!("{e:?}")))?;
            assert!(n > 0);
            done += n;
        }
        Ok(buf)
    })
    .ok()?;
    let compiler = defs.compiler().ok()?;
    Some(Corpus {
        dfa,
        faces,
        compiler,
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

/// 布局表按帧名取像素矩形 `[x0, y0, x1, y1]`。
fn rect_of(arena: &FrameArena, rects: &[(FrameId, [f32; 4])], name: &str) -> Option<[f32; 4]> {
    rects
        .iter()
        .find_map(|&(fid, r)| (arena.body(fid).fdf_name.as_deref() == Some(name)).then_some(r))
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1e-3
}

/// 屏 8 房间条目合成器（`stat_decoded=true`＝Q8 门常开；与 s8rows 套件同式）。
fn game_entries(n: usize) -> Vec<LanGameEntry> {
    (0..n)
        .map(|i| LanGameEntry {
            game_name: format!("Game{i}"),
            host_name: "Host".to_string(),
            map_path: format!("Maps\\Map{i}.w3x"),
            speed: 2,
            adv_flags: 0,
            game_type: 0,
            stat_decoded: true,
            current_players: 1,
            max_players: 8,
        })
        .collect()
}

// ─────────────────────────
// T1（C1）UI 域行宽参纯核
// ─────────────────────────

#[test]
fn t1_row_content_width_ui_vectors() {
    // active：w − 2×+0x204 − 0.0165（0x6f28e8da/df/e3 行宽参减项）。
    assert!(
        close(listbox_layout::row_content_width_ui(0.29, true), 0.24725),
        "V1 active 0.29→0.24725（0.29−0.02625−0.0165）"
    );
    // hidden：无滚动条支＝E-0317④ 行宽算式原形 w−2×内缩（0x6f28e8d6/ce-d6）。
    assert!(
        close(listbox_layout::row_content_width_ui(0.29, false), 0.26375),
        "V2 hidden 0.29→0.26375（0.29−0.02625）"
    );
    assert!(
        close(listbox_layout::row_content_width_ui(0.275, true), 0.23225),
        "V3 active 0.275→0.23225"
    );
    // V4 关系式：active < hidden；hidden＝w−2×INSET；active−hidden＝−0.0165。
    for w in [0.29f32, 0.275, 0.5] {
        let a = listbox_layout::row_content_width_ui(w, true);
        let h = listbox_layout::row_content_width_ui(w, false);
        assert!(a < h, "active 收窄于 hidden（w={w}）");
        assert!(close(h, w - 2.0 * LIST_BOX_INSET_UI), "hidden＝w−2×内缩");
        assert!(close(h - a, SCROLLBAR_WIDTH_UI), "差值＝滚动条帧宽 0.0165");
    }
    // 表达式序钉＝引擎 `(inset+inset[+sbw])` 后 `w−`（raw e277e L96/100/102）。
    assert_eq!(
        listbox_layout::row_content_width_ui(0.29, true).to_bits(),
        (0.29f32 - (LIST_BOX_INSET_UI + LIST_BOX_INSET_UI + SCROLLBAR_WIDTH_UI)).to_bits(),
        "表达式序＝引擎 addss 双内缩后加 sbw 再减（位型恒等）"
    );
}

// ─────────────────────────
// T2（C2）像素域行矩形收窄
// ─────────────────────────

#[test]
fn t2_row_rect_scrolled_vectors() {
    let container = [100.0f32, 50.0, 500.0, 340.0];
    let base =
        listbox_layout::row_rect_px_xy(container, war3::fdf::layout::UiScale::uniform(UI_SCALE), 0);
    // V5 active：右缘 −滚动条帧宽×scale.x；x0/y 不变。
    let act = listbox_layout::row_rect_px_scrolled(container, UI_SCALE, 0, true);
    assert!(close(act[0], base[0]) && close(act[1], base[1]) && close(act[3], base[3]));
    assert!(
        close(act[2], base[2] - SCROLLBAR_WIDTH_UI * UI_SCALE),
        "V5 active 右缘＝基右缘−16.5px"
    );
    assert!(close(
        act[2],
        500.0 - LIST_BOX_INSET_UI * UI_SCALE - SCROLLBAR_WIDTH_UI * UI_SCALE
    ));
    // V6 hidden：全宽＝基矩形恒等。
    let hid = listbox_layout::row_rect_px_scrolled(container, UI_SCALE, 0, false);
    assert!(
        hid == base,
        "V6 hidden 行矩形＝槽 72 基宽恒等（0x6f28e8ce-d6 无滚动条支）"
    );
    // V7 content≤0 回退：w_ui=0.03 → 0.03−0.02625−0.0165<0 ⇒ `0.0<local_c` 门
    // 不调 SetWidth＝保持基宽（站 0x6f28e968 前置）。
    let narrow = [0.0f32, 0.0, 30.0, 340.0];
    let nb =
        listbox_layout::row_rect_px_xy(narrow, war3::fdf::layout::UiScale::uniform(UI_SCALE), 0);
    let nf = listbox_layout::row_rect_px_scrolled(narrow, UI_SCALE, 0, true);
    assert!(
        nf == nb,
        "V7 行内容宽≤0 ⇒ 回退槽 72 基宽（`0.0<local_c` 门）"
    );
    // 行高不受收窄影响（+0x230）。
    assert!(
        close(act[3] - act[1], ROW_HEIGHT_UI * UI_SCALE),
        "行高＝+0x230 不变"
    );
}

// ─────────────────────────
// T3（C4）行窗段＋slot11 门＋CMapList 覆写站字节钉
// ─────────────────────────

fn va_bytes<'a>(image: &'a PeImage<'_>, va: u32, len: usize) -> &'a [u8] {
    let rva = image
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("VA {va:#x} 转换 RVA 失败"));
    image
        .read(rva, len)
        .unwrap_or_else(|| panic!("VA {va:#x}+{len} 读取失败"))
}

fn rd_u32(image: &PeImage<'_>, va: u32) -> u32 {
    let b = va_bytes(image, va, 4);
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

/// E8 站目标解析（5B：b0==0xE8＋rel32）。
fn e8_target(image: &PeImage<'_>, va: u32) -> u32 {
    let b = va_bytes(image, va, 5);
    assert_eq!(b[0], 0xE8, "VA {va:#x} 首 byte＝E8");
    let rel = i32::from_le_bytes([b[1], b[2], b[3], b[4]]);
    va.wrapping_add(5).wrapping_add(rel as u32)
}

#[test]
fn t3_station_byte_pins() {
    let Some(bytes) = load_game_dll() else {
        println!("SKIP t3: corpus missing ({CORPUS})");
        return;
    };
    let pe = PeImage::parse(&bytes).expect("Game.dll PE 解析");

    // 行窗段（E-0169 增补三；字节=probe_list_anchor_w4_slot71chain 钉指令的编码形，
    // 2026-12-16 本窗 .local 机械对拍核符）。
    assert_eq!(
        va_bytes(&pe, 0x6f28_e6ac, 10),
        &[0xc7, 0x86, 0x10, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00],
        "体首脏标清零 mov [esi+0x210],0"
    );
    assert_eq!(
        va_bytes(&pe, 0x6f28_e6ba, 3),
        &[0xff, 0x50, 0x10],
        "矩形 vt[+0x10] call [eax+0x10]"
    );
    assert_eq!(
        va_bytes(&pe, 0x6f28_e8ae, 3),
        &[0x8b, 0x40, 0x18],
        "滚动条布局节点宽 getter vt[+0x18] 装载"
    );
    assert_eq!(
        va_bytes(&pe, 0x6f28_e8b1, 2),
        &[0xff, 0xd0],
        "call eax（st0 返值）"
    );
    assert_eq!(
        va_bytes(&pe, 0x6f28_e8c4, 3),
        &[0xd9, 0x5d, 0xf8],
        "fstp [ebp-8]（x87 落栈）"
    );
    assert_eq!(
        va_bytes(&pe, 0x6f28_e8d6, 4),
        &[0xf3, 0x0f, 0x58, 0xc0],
        "无滚动条支 addss xmm0,xmm0（2×内缩）"
    );
    assert_eq!(
        va_bytes(&pe, 0x6f28_e8da, 5),
        &[0xf3, 0x0f, 0x10, 0x4d, 0xf0],
        "行宽参 movss xmm1,[ebp-0x10]"
    );
    assert_eq!(
        va_bytes(&pe, 0x6f28_e8df, 4),
        &[0xf3, 0x0f, 0x5c, 0xc8],
        "subss xmm1,xmm0"
    );
    assert_eq!(
        va_bytes(&pe, 0x6f28_e8e3, 5),
        &[0xf3, 0x0f, 0x11, 0x4d, 0xf8],
        "movss [ebp-8],xmm1"
    );
    assert_eq!(
        e8_target(&pe, 0x6f28_e968),
        0x6f0b_d960,
        "行 SetWidth FUN_6f0bd960 站 0x6f28e968"
    );

    // slot11 门（E-0169 增补三 触发链；CListBoxWar3 vt 0x6f976390 slot11）。
    assert_eq!(
        va_bytes(&pe, 0x6f297_f70, 6),
        &[0x55, 0x8b, 0xec, 0x56, 0x8b, 0xf1],
        "slot11 门序言 push ebp/mov ebp,esp/push esi/mov esi,ecx"
    );
    assert_eq!(
        va_bytes(&pe, 0x6f297_f76, 7),
        &[0x83, 0xbe, 0x14, 0x02, 0x00, 0x00, 0x00],
        "[+0x214] 门 cmp [esi+0x214],0"
    );
    assert_eq!(
        va_bytes(&pe, 0x6f297_f81, 6),
        &[0xff, 0x90, 0x20, 0x01, 0x00, 0x00],
        "→vt[72] call [eax+0x120]"
    );
    assert_eq!(
        va_bytes(&pe, 0x6f297_f87, 7),
        &[0x83, 0xbe, 0x10, 0x02, 0x00, 0x00, 0x00],
        "[+0x210] 门 cmp [esi+0x210],0"
    );
    assert_eq!(
        va_bytes(&pe, 0x6f297_f94, 6),
        &[0xff, 0x90, 0x1c, 0x01, 0x00, 0x00],
        "→vt[71] call [eax+0x11c]"
    );
    assert_eq!(
        e8_target(&pe, 0x6f297_fb7),
        0x6f0a_2300,
        "尾 FUN_6f0a2300 站 0x6f297fb7"
    );
    assert_eq!(
        rd_u32(&pe, 0x6f976_390 + 4 * 11),
        0x6f297_f70,
        "CListBoxWar3 vt slot11 安装＝FUN_6f297f70"
    );

    // CMapList slot11 覆写（vt 0x6f9785fc slot11；[+0x23c] 重建旗→枚举重建→基门）。
    assert_eq!(
        va_bytes(&pe, 0x6f297_fd0, 6),
        &[0x55, 0x8b, 0xec, 0x56, 0x8b, 0xf1],
        "CMapList 覆写序言（与基门同形）"
    );
    assert_eq!(
        va_bytes(&pe, 0x6f297_fd6, 7),
        &[0x83, 0xbe, 0x3c, 0x02, 0x00, 0x00, 0x00],
        "[+0x23c] 重建旗门 cmp [esi+0x23c],0"
    );
    assert_eq!(
        e8_target(&pe, 0x6f297_fdf),
        0x6f2a_1500,
        "→FUN_6f2a1500 枚举重建 站 0x6f297fdf"
    );
    assert_eq!(
        e8_target(&pe, 0x6f298_001),
        0x6f297_f70,
        "尾调基类门 站 0x6f298001"
    );
    assert_eq!(
        va_bytes(&pe, 0x6f298_008, 3),
        &[0xc2, 0x0c, 0x00],
        "ret 0xc"
    );
    assert_eq!(
        rd_u32(&pe, 0x6f978_5fc + 4 * 11),
        0x6f297_fd0,
        "CMapList vt slot11 安装＝FUN_6f297fd0"
    );
}

// ─────────────────────────
// T4（C3 V8/V9）屏 9 overlay active/hidden 双支
// ─────────────────────────

/// 屏 9 装载态（n 条 .w3x 合成扫描；装载失败行＝文件名回落承载，几何不受影响）。
fn screen9_state(n: usize) -> SkirmishMapListState {
    let mut ml = SkirmishMapListState::new_lm_create(".");
    ml.set_scan(Box::new(move |_| {
        Ok((0..n).map(|i| (format!("M{i:02}.w3x"), false)).collect())
    }));
    ml.load_from_root();
    ml
}

#[test]
fn t4_screen9_rows_scrolled_by_overflow() {
    let Some(corpus) = load_corpus() else {
        println!("SKIP t4: corpus missing ({CORPUS})");
        return;
    };
    let (arena, tree, root) = build_host_screen(&corpus, 9).expect("屏 9 宿主树构建失败");
    // 容量前提钉值（E-0169 增补 S9ROWS-EV：0.29 UI 高 ⇒ cap 13）。
    let base = WidgetRenderOverlay::adaptive(None);
    let rects = layout_px_rects_with_widgets(&arena, &tree, root, HOST, UI_SCALE, &base);
    let lr = rect_of(&arena, &rects, "MapListContainer").expect("MapListContainer 矩形");
    let cap = listbox_layout::visible_cap_ui((lr[3] - lr[1]) / UI_SCALE);
    assert_eq!(cap, 13, "屏 9 容量钉值 13（V8/V9 前提）");
    let inset = LIST_BOX_INSET_UI * UI_SCALE;
    let cx1 = listbox_layout::highlight_clip_x1_px(lr[2], UiScale::uniform(UI_SCALE));

    // V9 hidden：3 ≤ cap13 ⇒ 行帧全宽（无滚动条支）＋clip None。
    let mut ml3 = screen9_state(3);
    ml3.browser.selected_row = Some(0);
    let ov3 = ml3.build_render_overlay(&arena, &tree, root, HOST, UI_SCALE);
    assert_eq!(ov3.map_list_rows.len(), 3, "hidden 支行数＝3");
    for (k, row) in ov3.map_list_rows.iter().enumerate() {
        let expect = listbox_layout::row_rect_px(lr, UI_SCALE, k);
        assert!(
            close(row.row_px[2], lr[2] - inset) && close(row.row_px[0], lr[0] + inset),
            "V9 hidden 行 {k} 右缘＝容器右−+0x204（全宽原形）"
        );
        assert!(
            close(row.row_px[2], expect[2]),
            "V9 hidden 行 {k}＝槽 72 基宽"
        );
        assert!(
            row.highlight_clip_x1_px.is_none(),
            "V9 hidden 行 {k} clip=None（高亮 SetAllPoints 全宽无带）"
        );
    }

    // V8 active：16 > cap13 ⇒ 行右缘收窄＝滚动条帧左缘＋clip Some（带缘恒等）。
    let mut ml16 = screen9_state(16);
    ml16.browser.selected_row = Some(0);
    let ov16 = ml16.build_render_overlay(&arena, &tree, root, HOST, UI_SCALE);
    assert_eq!(ov16.map_list_rows.len(), cap, "active 支行数＝容量 13");
    for (k, row) in ov16.map_list_rows.iter().enumerate() {
        let expect = listbox_layout::row_rect_px_scrolled(lr, UI_SCALE, k, true);
        assert!(
            close(row.row_px[2], cx1) && close(row.row_px[0], lr[0] + inset),
            "V8 active 行 {k} 右缘＝滚动条帧左缘（slot-71 行窗段收窄）"
        );
        assert!(
            close(row.row_px[2], expect[2]),
            "V8 active 行 {k}＝scrolled 式"
        );
        let clip = row.highlight_clip_x1_px.expect("V8 active 行携裁剪界");
        assert!(close(clip, cx1), "V8 active 行 {k} clip＝滚动条帧左缘");
        assert!(
            close(clip, row.row_px[2]),
            "V8 active 行 {k} 裁剪界＝行右缘恒等（行帧已收窄）"
        );
    }
}

// ─────────────────────────
// T5（C3 V11）屏 5 overlay active/hidden 双支
// ─────────────────────────

#[test]
fn t5_screen5_rows_scrolled_by_overflow() {
    let Some(corpus) = load_corpus() else {
        println!("SKIP t5: corpus missing ({CORPUS})");
        return;
    };
    let (arena, tree, root) = build_host_screen(&corpus, 5).expect("屏 5 宿主树构建失败");
    let base = WidgetRenderOverlay::adaptive(None);
    let rects = layout_px_rects_with_widgets(&arena, &tree, root, HOST, UI_SCALE, &base);
    let lr = rect_of(&arena, &rects, "MapListContainer").expect("MapListContainer 矩形");
    let cap = listbox_layout::visible_cap_ui((lr[3] - lr[1]) / UI_SCALE);
    assert_eq!(cap, 5, "屏 5 容量钉值 5（V11 前提）");
    let inset = LIST_BOX_INSET_UI * UI_SCALE;
    let cx1 = listbox_layout::highlight_clip_x1_px(lr[2], UiScale::uniform(UI_SCALE));

    // hidden：1 ≤ cap5 ⇒ 全宽＋None。
    let mut ml1 = SkirmishMapListState::new(".");
    ml1.set_scan(Box::new(|_| Ok(vec![("(2)MapA.w3m".to_string(), false)])));
    ml1.load_from_root();
    let ov1 = ml1.build_render_overlay(&arena, &tree, root, HOST, UI_SCALE);
    assert_eq!(ov1.map_list_rows.len(), 1, "hidden 支行数＝1");
    for row in &ov1.map_list_rows {
        assert!(
            close(row.row_px[2], lr[2] - inset),
            "V11 hidden 行右缘＝容器右−+0x204"
        );
        assert!(
            row.highlight_clip_x1_px.is_none(),
            "V11 hidden clip=None（高亮全宽）"
        );
    }

    // active：6 > cap5 ⇒ 收窄＋Some。
    let mut ml6 = SkirmishMapListState::new(".");
    ml6.set_scan(Box::new(|_| {
        Ok((0..6).map(|i| (format!("S{i}.w3m"), false)).collect())
    }));
    ml6.load_from_root();
    let ov6 = ml6.build_render_overlay(&arena, &tree, root, HOST, UI_SCALE);
    assert_eq!(ov6.map_list_rows.len(), cap, "active 支行数＝容量 5");
    for row in &ov6.map_list_rows {
        assert!(
            close(row.row_px[2], cx1),
            "V11 active 行右缘＝滚动条帧左缘（收窄）"
        );
        let clip = row.highlight_clip_x1_px.expect("V11 active 行携裁剪界");
        assert!(close(clip, cx1), "V11 active clip＝滚动条帧左缘");
    }
}

// ─────────────────────────
// T6（C3 V10）屏 8 overlay active/hidden 双支
// ─────────────────────────

#[test]
fn t6_screen8_rows_scrolled_by_overflow() {
    let Some(corpus) = load_corpus() else {
        println!("SKIP t6: corpus missing ({CORPUS})");
        return;
    };
    let (arena, tree, root) = build_host_screen(&corpus, 8).expect("屏 8 宿主树构建失败");
    let base = WidgetRenderOverlay::adaptive(None);
    let rects = layout_px_rects_with_widgets(&arena, &tree, root, HOST, UI_SCALE, &base);
    let lr = rect_of(&arena, &rects, "GameListContainer").expect("GameListContainer 矩形");
    let cap = listbox_layout::visible_cap_ui((lr[3] - lr[1]) / UI_SCALE);
    assert_eq!(cap, 12, "屏 8 容量钉值 12（V10 前提）");
    let inset = LIST_BOX_INSET_UI * UI_SCALE;
    let cx1 = listbox_layout::highlight_clip_x1_px(lr[2], UiScale::uniform(UI_SCALE));

    // hidden：2 ≤ cap12 ⇒ 全宽＋None。
    let mut lj2 = LanJoinState::default();
    lj2.games = game_entries(2);
    let ov2 = lj2.build_render_overlay(&arena, &tree, root, HOST, UI_SCALE);
    assert_eq!(ov2.map_list_rows.len(), 2, "hidden 支行数＝2");
    for row in &ov2.map_list_rows {
        assert!(
            close(row.row_px[2], lr[2] - inset),
            "V10 hidden 行右缘＝容器右−+0x204"
        );
        assert!(
            row.highlight_clip_x1_px.is_none(),
            "V10 hidden clip=None（高亮全宽）"
        );
    }

    // active：20 > cap12 ⇒ 收窄＋Some。
    let mut lj20 = LanJoinState::default();
    lj20.games = game_entries(20);
    let ov20 = lj20.build_render_overlay(&arena, &tree, root, HOST, UI_SCALE);
    assert_eq!(ov20.map_list_rows.len(), cap, "active 支行数＝容量 12");
    for row in &ov20.map_list_rows {
        assert!(
            close(row.row_px[2], cx1),
            "V10 active 行右缘＝滚动条帧左缘（收窄）"
        );
        let clip = row.highlight_clip_x1_px.expect("V10 active 行携裁剪界");
        assert!(close(clip, cx1), "V10 active clip＝滚动条帧左缘");
    }
}
