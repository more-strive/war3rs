//! 屏 11 `ChatScrollBar` runtime 实时输入接线 契约验收套件（E-0325 增补六消费续刀
//! 〔MENU-INPUT-W，2026-12-10，R169；W1 鼠标相位→slot3 token／W2 按住重复泵／
//! W3 滚轮泵侧投递／W4 屏 11 段陈旧注释更正〕）。
//!
//! - 权威面：`docs/evidence/e0325.md` 增补六（事实⑰ 注册站/fire 体/相位门控＝增/减钮
//!   域B=2|4|0x80 ⇒ 按下触发 0x40090064＋释放通知 0x40090065；事实⑱ slot3 接收站与
//!   slot11 重复泵；事实⑲⑳ 滚轮投递面与 `FUN_6f0b6430/6460` 体）＋E-0244 事实①③④
//!   （泵 case12 `FUN_6f05a0e0` 滚轮臂→`FUN_6f05ae90` 投递／路由三级链 capture 首位／
//!   CControl 槽14/15/16）＋E-0273 未决④ 闭＋E-0277 滚动泵链全序（sink 注册域沿留＝
//!   屏级路由工程承载）＋E-0322④（滚轮 delta `[事件+0x2c]`、>0 上滚）。
//! - 验收向量：`evidence/summaries/e0325h-scrollbar-ev.txt`（219/219 PASS，20,137 B，
//!   sha256 `6bff7380…c111`）＋`evidence/summaries/ev-p1-mousehit.txt`（94/94，19,274 B，
//!   sha256 `330c55c9…734f34`）LF 归一身份钉＋真 MPQ 语料（`GameChatroom.fdf`）。
//! - 声明：钉值机械引用／接线面逐臂消费既有转录单源（`scrollbar_slot3`/`wheel_scroll`/
//!   `scrollbar_repeat_pump`）；消费窗零 REA job、零 War3.exe 启动/attach、零运行期
//!   探针、零视觉判读。键盘臂到达链（CTextArea 槽21＝`FUN_6f0b6070`，e0325e 摘要；
//!   0x4006006x 族→焦点域路径未证）不接线＝转录面归 `menu_chat_scrollbar_ev12` T4。
//!
//! 测试结构：
//! - T0：两摘要 LF sha256 身份钉＋断言计数＋接线锚行（case12 滚轮臂/槽14/15/16）；
//! - T1：接线锚常量钉（token 三件/域B 掩码两件/slot3·泵·滚轮臂站址/事件域偏移）；
//! - T2：真档布点单源（emit `buttons` UI→px 映射 ≡ `chat_scrollbar_button_rects_px`；
//!   inc→dec 序〔增补七事实㉔ 绘制序＝背板→拇指→inc→dec，R172 勘正〕；隐藏态空表＝
//!   不可命中）；
//! - T3：相位→slot3（pub 缝 `handle_mouse_press_ex_xy`：inc/dec 中心命中→±step＋武装
//!   ＝按下即触发单击恰一步；布点外不消费）。

mod common;

use std::path::{Path, PathBuf};

use common::sha256;
use war3::fdf::cframe::{def_node_from_tree, FrameArena, FrameId};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::{LayoutRect, UiScale};
use war3::fdf::tree::{Definitions, FrameTree};
use war3::fdf::value::ValueFaces;
use war3::font::chain::FontHandle;
use war3::font::misc_ui::{MiscUiConfig, MISCUI_PATH};
use war3::glue::textarea::{
    ScrollBarPartKind, ScrollBarSubDef, TextAreaDef, BTN_TOKEN_DEC, BTN_TOKEN_INC,
    BTN_TOKEN_RELEASE, CTRL_MASK_PRESS_FIRE, CTRL_MASK_RELEASE_NOTIFY, EVENT_OFF_WHEEL_DELTA,
    SB_BUTTON_DOMAIN_B, SCROLLBAR_ARM_FN, SCROLLBAR_DISARM_FN, SCROLLBAR_PUMP_FN,
    SCROLLBAR_REPEAT_FN, SCROLLBAR_SLOT3_FN, WHEEL_SCROLL_DOWN_FN, WHEEL_SCROLL_UP_FN,
};
use war3::loader::installroot::open_install_root_default;
use war3::menuflow::lan::chat_area::{chat_scrollbar_button_rects_px, emit_chat_scrollbar_parts};
use war3::menuflow::lan::LanChatroomState;
use war3::mpq::chain::{ArchiveChain, OpenedFile};
use war3::pe::PeImage;

const SUMMARY_SB_REL: &str = "evidence/summaries/e0325h-scrollbar-ev.txt";
const SUMMARY_SB_SHA256_LF: &str =
    "6bff7380d31833ff70bc5b401fdf0e1baceb0f3e39c937a1aca417699f0ec111";
const SUMMARY_SB_LEN: usize = 20_137;
const SUMMARY_MH_REL: &str = "evidence/summaries/ev-p1-mousehit.txt";
const SUMMARY_MH_SHA256_LF: &str =
    "330c55c99bed50cada1019db1f6f808136f245e4330dc9f0b1d3e9c78d674f34";
const SUMMARY_MH_LEN: usize = 19_274;
const CORPUS_REL: &str = "testdata/WarcraftIIIFrozenThrone";
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const FDF_CHATROOM_SHA256: &str =
    "7e804da84514766625f0f36898dedf21e30ed899a793907a208d3e465521a3fd";
const HOST: LayoutRect = LayoutRect {
    c: [0.0, 0.0, 600.0, 800.0],
};
const UI_SCALE: f32 = 1000.0;
/// 屏 11 `ChatTextArea` 布局矩形（px，y-down；与 e0325h/ev12 套件同值）。
const TA_PX: [f32; 4] = [14.375, 453.125, 476.25, 547.5];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

// ─────────────────────────
// 真语料装载（缺席＝skip-with-reason）
// ─────────────────────────

struct Corpus {
    gamedir: PathBuf,
    dfa: Dfa,
    faces: ValueFaces,
    defs: Definitions,
    misc_ui: MiscUiConfig,
    fdf_sha: String,
}

fn load_corpus() -> Option<Corpus> {
    let root_dir = repo_root().join(CORPUS_REL);
    if !root_dir.is_dir() {
        return None;
    }
    let gamedir_str = format!("{}\\", root_dir.canonicalize().ok()?.to_string_lossy());
    let mut chain = ArchiveChain::new();
    let opened = open_install_root_default(&gamedir_str, &mut chain).ok()?;
    let gamedir = PathBuf::from(opened.root.base());
    let mut read_mpq = |name: &str| -> Vec<u8> {
        let OpenedFile::ArchiveHit {
            filerec: Some(fid), ..
        } = chain
            .open_file(name.as_bytes(), 0, &gamedir)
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
    };
    let dll_bytes = std::fs::read(gamedir.join("Game.dll")).expect("read Game.dll");
    assert_eq!(
        hex(&sha256(&dll_bytes)),
        GAME_DLL_SHA256,
        "Game.dll 基准身份"
    );
    let game_dll = PeImage::parse(&dll_bytes).expect("parse Game.dll");
    let dfa = Dfa::from_pe(&game_dll).expect("dfa");
    let faces = ValueFaces::from_pe(&game_dll).expect("faces");
    let toc = String::from_utf8_lossy(&read_mpq("UI\\FrameDef\\FrameDef.toc")).into_owned();
    let mut paths: Vec<String> = toc.split_whitespace().map(str::to_owned).collect();
    for extra in [
        "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
        "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
        "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
    ] {
        paths.push(extra.to_string());
    }
    let defs = Definitions::load(paths, |p: &str| Ok::<Vec<u8>, std::io::Error>(read_mpq(p)))
        .expect("Definitions::load");
    let miscui = read_mpq(MISCUI_PATH);
    let misc_ui = MiscUiConfig::from_miscdata(&miscui);
    let fdf_sha = hex(&sha256(&read_mpq("UI\\FrameDef\\Glue\\GameChatroom.fdf")));
    Some(Corpus {
        gamedir,
        dfa,
        faces,
        defs,
        misc_ui,
        fdf_sha,
    })
}

fn build_screen(c: &Corpus, root_name: &str) -> (FrameArena, FrameTree, FrameId) {
    let compiler = c.defs.compiler().expect("Definitions::compiler");
    let tree = compiler
        .build(root_name, &c.dfa, &c.faces)
        .unwrap_or_else(|e| panic!("build {root_name}: {e:?}"));
    let dnode = def_node_from_tree(&tree, tree.root());
    let mut arena = FrameArena::new();
    let root = arena.build_from_defs(&dnode);
    (arena, tree, root)
}

// ─────────────────────────
// T0：两摘要身份钉（泵侧 E-0244＋接收面 E-0325 增补六）
// ─────────────────────────

#[test]
fn t0_summary_pins_pump_side_and_receive_side() {
    let root = repo_root();
    // E-0325 增补六（接收面/slot3/重复泵/滚轮臂转录）。
    let raw = std::fs::read(root.join(SUMMARY_SB_REL)).expect("e0325h 摘要应存在");
    assert_eq!(raw.len(), SUMMARY_SB_LEN, "摘要 20,137 B");
    let lf: Vec<u8> = raw.into_iter().filter(|&b| b != b'\r').collect();
    assert_eq!(hex(&sha256(&lf)), SUMMARY_SB_SHA256_LF, "e0325h LF sha256");
    let sb = String::from_utf8(lf).expect("摘要 UTF-8");
    assert_eq!(sb.matches("[PASS]").count(), 219, "219/219 PASS");
    assert!(
        sb.contains("H24 键盘滚动臂 FUN_6f0b6070（slot3 邻带）"),
        "键盘臂锚行在档（到达链未证＝本窗不接线）"
    );
    // E-0244（泵侧 case12 滚轮臂/投递原语/控件槽14/15/16）。
    let raw = std::fs::read(root.join(SUMMARY_MH_REL)).expect("ev-p1-mousehit 摘要应存在");
    assert_eq!(raw.len(), SUMMARY_MH_LEN, "摘要 19,274 B");
    let lf: Vec<u8> = raw.into_iter().filter(|&b| b != b'\r').collect();
    assert_eq!(
        hex(&sha256(&lf)),
        SUMMARY_MH_SHA256_LF,
        "ev-p1-mousehit LF sha256（raw 纯 LF 同值）"
    );
    let mh = String::from_utf8(lf).expect("摘要 UTF-8");
    assert_eq!(mh.matches("[ok]").count(), 94, "94/94 断言");
    assert!(
        mh.contains("断言：94/94 PASS（双跑同哈希）。"),
        "尾计数行在档"
    );
    assert!(
        mh.contains("case12 FUN_6f05a0e0=滚轮：param→float 增量+坐标；case6 FUN_6f059e10=状态清零"),
        "泵侧滚轮臂锚行（W3 投递面）在档"
    );
    assert!(
        mh.contains("CControl 槽14/15/16=**0x6f0bec20/0x6f0bedf0/0x6f0bedb0**"),
        "控件相位槽锚行（W1 到达站）在档"
    );
}

// ─────────────────────────
// T1：接线锚常量钉（E-0325 增补六 B/G/J 节机械摘录）
// ─────────────────────────

#[test]
fn t1_wiring_anchor_constants() {
    // token 三件（按下触发两臂＋释放通知撤武装共用；J8–J10 fire 侧零写站）。
    assert_eq!(BTN_TOKEN_INC, 0x4011_0064, "inc token");
    assert_eq!(BTN_TOKEN_DEC, 0x4011_0065, "dec token");
    assert_eq!(BTN_TOKEN_RELEASE, 0x4011_0066, "释放通知/撤武装 token");
    // 增/减钮域B 掩码＝2|4|0x80（按下触发＋释放通知＋0x80）⇒ 单击恰一步（事实⑰）。
    assert_eq!(CTRL_MASK_PRESS_FIRE, 2, "域B bit1＝按下触发");
    assert_eq!(CTRL_MASK_RELEASE_NOTIFY, 4, "域B bit2＝释放通知");
    assert_eq!(SB_BUTTON_DOMAIN_B, 2 | 4 | 0x80, "增/减钮域B=2|4|0x80");
    // 站址：slot3 接收/武装/撤武装/重复体/slot11 泵/滚轮两小体（转录单源锚）。
    assert_eq!(SCROLLBAR_SLOT3_FN, 0x6f0a_ba60, "slot3 FUN_6f0aba60");
    assert_eq!(SCROLLBAR_ARM_FN, 0x6f0a_bd00, "武装 FUN_6f0abd00");
    assert_eq!(SCROLLBAR_DISARM_FN, 0x6f0a_b860, "撤武装 FUN_6f0ab860");
    assert_eq!(SCROLLBAR_REPEAT_FN, 0x6f0a_bd20, "重复体 FUN_6f0abd20");
    assert_eq!(SCROLLBAR_PUMP_FN, 0x6f0a_bb20, "slot11 泵 FUN_6f0abb20");
    assert_eq!(WHEEL_SCROLL_DOWN_FN, 0x6f0b_6430, "delta<0 臂 FUN_6f0b6430");
    assert_eq!(WHEEL_SCROLL_UP_FN, 0x6f0b_6460, "delta≥0 臂 FUN_6f0b6460");
    assert_eq!(EVENT_OFF_WHEEL_DELTA, 0x2c, "滚轮 delta 事件域 [ev+0x2c]");
}

// ─────────────────────────
// T2：真档布点单源（命中面≡发射面）
// ─────────────────────────

#[test]
fn t2_hit_rects_single_source_with_emit() {
    let Some(c) = load_corpus() else {
        eprintln!("SKIP t2: 语料根缺席 ({CORPUS_REL})");
        return;
    };
    assert_eq!(c.fdf_sha, FDF_CHATROOM_SHA256, "GameChatroom.fdf 身份");
    let (_arena, tree, _root) = build_screen(&c, "GameChatroom");
    let scale = UiScale::uniform(UI_SCALE);

    // 溢出态：显示＋值域扩（ctor 隐藏＝布点空表不可命中）；绑定＝真档施加宽 0.0165。
    let mut chat = LanChatroomState::default();
    chat.chat_area.apply_def(&TextAreaDef {
        scrollbar_name: Some("ChatScrollBar".to_owned()),
        scrollbar_subframe: Some(ScrollBarSubDef {
            width: Some(0.0165),
        }),
        line_height: Some(0.01),
        line_gap: Some(0.0015),
        inset: Some(0.0),
        max_lines: Some(128),
    });
    chat.chat_area
        .set_font("Fonts\\dfst-m3u.ttf", 0.011, &mut |_, _| FontHandle::new(1));
    chat.chat_area.scrollbar.visible = true;
    chat.chat_area.scrollbar.upper = 8.0;
    chat.chat_area.scrollbar.pos = 0.0;

    // 命中面 ≡ 发射布点（同一 emit 的 buttons UI 矩形→px 映射逐件相等）。
    let emit = emit_chat_scrollbar_parts(&chat.chat_area, &tree, TA_PX, scale);
    let hit = chat_scrollbar_button_rects_px(&chat.chat_area, &tree, TA_PX, scale);
    assert_eq!(emit.buttons.len(), 2, "两钮布点在场");
    assert_eq!(hit.len(), emit.buttons.len(), "命中面件数同发射");
    for (i, (kind, ui_r)) in emit.buttons.iter().enumerate() {
        let (hk, hr) = &hit[i];
        assert_eq!(hk, kind, "序一致 [{i}]（inc→dec 发射序承载，增补七事实㉔）");
        let px = [
            ui_r[1] * scale.x,
            -ui_r[2] * scale.y,
            ui_r[3] * scale.x,
            -ui_r[0] * scale.y,
        ];
        for j in 0..4 {
            assert!(
                (hr[j] - px[j]).abs() < 1e-6,
                "件 {kind:?} 轴 {j} 命中≡发射布点"
            );
        }
        assert!(hr[2] > hr[0] && hr[3] > hr[1], "{kind:?} 命中矩形非退化");
    }
    // V7 布点钉（e0325h/ev12 T6 同值）：inc 顶带 [460.5,453.125,475.5,468.125]、
    // dec 底带 [460.5,532.5,475.5,547.5]（px）。
    let inc = hit
        .iter()
        .find(|(k, _)| *k == ScrollBarPartKind::IncButton)
        .map(|(_, r)| *r)
        .expect("inc 在场");
    let dec = hit
        .iter()
        .find(|(k, _)| *k == ScrollBarPartKind::DecButton)
        .map(|(_, r)| *r)
        .expect("dec 在场");
    for (axis, want) in [(0, 460.5f32), (1, 453.125), (2, 475.5), (3, 468.125)] {
        assert!(
            (inc[axis] - want).abs() < 1e-6,
            "inc px [{}]={} 期 {want}（定位站 FUN_6f0abbc0 垂直顶带）",
            axis,
            inc[axis]
        );
    }
    for (axis, want) in [(0, 460.5f32), (1, 532.5), (2, 475.5), (3, 547.5)] {
        assert!(
            (dec[axis] - want).abs() < 1e-6,
            "dec px [{}]={} 期 {want}（垂直底带）",
            axis,
            dec[axis]
        );
    }

    // 隐藏态（短历史 `+0x20c`）＝空表不可命中。
    let mut hidden = LanChatroomState::default();
    hidden.chat_area.apply_def(&TextAreaDef {
        scrollbar_name: Some("ChatScrollBar".to_owned()),
        scrollbar_subframe: Some(ScrollBarSubDef {
            width: Some(0.0165),
        }),
        line_height: Some(0.01),
        line_gap: Some(0.0015),
        inset: Some(0.0),
        max_lines: Some(128),
    });
    hidden
        .chat_area
        .set_font("Fonts\\dfst-m3u.ttf", 0.011, &mut |_, _| FontHandle::new(1));
    hidden.chat_area.scrollbar.upper = 8.0;
    hidden.chat_area.scrollbar.pos = 0.0;
    assert!(
        !hidden.chat_area.scrollbar.visible,
        "ctor 隐藏（未走帧更新溢出支）"
    );
    assert!(
        chat_scrollbar_button_rects_px(&hidden.chat_area, &tree, TA_PX, scale).is_empty(),
        "隐藏＝零布点（接线不命中）"
    );
}

// ─────────────────────────
// T3：相位→slot3（pub 缝 handle_mouse_press_ex_xy）
// ─────────────────────────

#[test]
fn t3_press_phase_to_slot3_single_click_one_step() {
    let Some(c) = load_corpus() else {
        eprintln!("SKIP t3: 语料根缺席 ({CORPUS_REL})");
        return;
    };
    let (arena, tree, root) = build_screen(&c, "GameChatroom");
    let scale = UiScale::uniform(UI_SCALE);
    let mut chat = LanChatroomState::default();
    chat.chat_area.apply_def(&TextAreaDef {
        scrollbar_name: Some("ChatScrollBar".to_owned()),
        scrollbar_subframe: Some(ScrollBarSubDef {
            width: Some(0.0165),
        }),
        line_height: Some(0.01),
        line_gap: Some(0.0015),
        inset: Some(0.0),
        max_lines: Some(128),
    });
    chat.chat_area
        .set_font("Fonts\\dfst-m3u.ttf", 0.011, &mut |_, _| FontHandle::new(1));
    chat.chat_area.scrollbar.visible = true;
    chat.chat_area.scrollbar.upper = 8.0;
    chat.chat_area.scrollbar.pos = 0.0;

    let hit = chat_scrollbar_button_rects_px(&chat.chat_area, &tree, TA_PX, scale);
    let center = |r: [f32; 4]| ((r[0] + r[2]) * 0.5, (r[1] + r[3]) * 0.5);

    // inc 中心按下＝按下即触发（域B bit1→fire 0x40090064→token 0x40110064→slot3）：
    // pos 0→1（+step=1.0 一步一行）＋武装＝单击恰一步。
    let (ix, iy) = center(
        hit.iter()
            .find(|(k, _)| *k == ScrollBarPartKind::IncButton)
            .map(|(_, r)| *r)
            .expect("inc"),
    );
    let (handled, mutation) =
        chat.handle_mouse_press_ex_xy(&arena, &tree, root, HOST, scale, ix, iy);
    assert!(handled, "布点命中＝消费");
    assert!(mutation.is_none(), "滚动条臂零槽位变更");
    assert!(
        (chat.chat_area.scrollbar.pos - 1.0).abs() < 1e-9,
        "inc 按下＝pos+step（{}）",
        chat.chat_area.scrollbar.pos
    );
    assert!(chat.chat_area.scrollbar.armed, "按下触发即武装");

    // dec 中心按下＝−step（对称臂）＋武装。
    let (dx, dy) = center(
        hit.iter()
            .find(|(k, _)| *k == ScrollBarPartKind::DecButton)
            .map(|(_, r)| *r)
            .expect("dec"),
    );
    let (handled, _) = chat.handle_mouse_press_ex_xy(&arena, &tree, root, HOST, scale, dx, dy);
    assert!(handled, "dec 布点命中＝消费");
    assert!(
        (chat.chat_area.scrollbar.pos - 0.0).abs() < 1e-9,
        "dec 按下＝pos−step"
    );
    assert!(chat.chat_area.scrollbar.armed, "dec 按下同样武装");

    // 布点外（文本区中心）＝相位臂不消费（登记不置、位不变、不武装新相位）。
    let (tx, ty) = center(TA_PX);
    let (handled, _) = chat.handle_mouse_press_ex_xy(&arena, &tree, root, HOST, scale, tx, ty);
    assert!(!handled, "布点外＝滚动条臂不消费（落常规链）");
    assert!(
        (chat.chat_area.scrollbar.pos - 0.0).abs() < 1e-9,
        "布点外＝零步进"
    );
}
