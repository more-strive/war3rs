//! 屏 8 LMJoin 空白失焦舞步形＋TabFocusDefault 初始激活接线 契约验收套件
//! （MENU-FOCUS3-W，2026-12-10/11，R178；E-0244④ 屏根链＋E-0325 增补六事实㉓
//! 域B bit7 置位站普查＋增补八事实㉙ TabFocus 真通道定谳 消费；R177 移交
//! 「屏 8 LMJoin 空白失焦粗模型」与「TabFocusDefault 初始激活写站接线」两件清账刀）。
//!
//! - 权威面：`evidence/summaries/e0325j-refocus-defocus-ev.txt`（105/105 PASS；
//!   D2f apply 尾 TabFocusDefault≠0→`FUN_6f09cd80` 环首搬移〔0x6f092b1e〕／
//!   D2g TabFocusCurrent→`FUN_6f09cca0(帧,1,0,0)`〔0x6f092b34〕→真初始激活写站
//!   `0x6f09cce7`／D2h `FUN_6f09cd80` callers 恰 3／E1 语料普查 Default 34 处
//!   24 档·Current 0 处）＋`docs/evidence/e0325.md` 增补八事实㉙＋E-0244④ 槽14
//!   基座门焦点舞步段（屏根 CSimpleFrame 槽14 `0x6f0b9b50` rect 自测无舞步＝
//!   空白处零焦点写本据）＋增补六事实㉓（屏 8 控件族无 bit7 站⇒槽43 试接接受＝
//!   屏类无关静态链，R177 已立面）＋增补一语料（GameChatroom `SLASHCHATBOX`
//!   `ChatEditBox`＝`TabFocusDefault; TabFocusNext "StartGameButton"`）。
//! - 屏 8 空白失焦粗模型勘正＝R177 移交面：`LanJoinState::handle_mouse_press_xy`
//!   非命中支 `set_focused(false)` 与舞步证据相抵（空白处＝屏根无舞步＝零焦点写）
//!   →撤销；注册按钮（Create/Load/Join/Cancel，ctor 无 bit7 站）命中移交＝
//!   `consume_click` 屏 8 支（相位近似＝槽14 按下舞步以 click 配对承载，同屏 3/4
//!   R177 先例）；GameListContainer 移交支＝容器带整域粗承载注记升级（行为不变）。
//! - TabFocusDefault 接线＝语料机械对合：四 LAN FDF（War3Patch 三件＋War3xLocal
//!   GameChatroom）经库内 `fdf::parse` 机械解析 Default 帧名（原始文件解析＝证据
//!   源；E1 普查计数 x1/x1/x1/x1 钉）：Join→`GameListPanel/PlayerNameEditBox`、
//!   Create→`PlayBackdrop/PlayButton`、Load→`OKBackdrop/OKButton`、Chatroom→
//!   `ChatEditBox`。产品 enter 链 `set_focused(true)` 落点与 Default 声明帧对合
//!   （屏 8/屏 11＝声明帧即编辑框＝对合承载；屏 9/10＝声明帧为按钮＝产品无编辑框
//!   焦点面、零 enter 焦点写＝一致承载，语料事实登记）。引擎初始焦点写链＝屏侧
//!   装配/广播→槽3 激活臂→`FUN_6f09cca0` 写站 `0x6f09cce7`（D6b）——屏侧广播
//!   落点=运行期域沿留，产品按 Default 帧等价承载（注记）。
//! - 零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 REA job；真 MPQ 语料
//!   装配驱动产品缝；语料缺失＝skip-with-reason。

use super::*;
use crate::fdf::{Block, Entry, Stmt};
use crate::menuflow::assemble::assemble_with_display_modes;
use crate::menuflow::{MenuConfig, PrefsStoreKind};
use crate::mpq::{crypt::CryptTable, Archive};
use std::path::{Path, PathBuf};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const SUMMARY_REFOCUS_REL: &str = "evidence/summaries/e0325j-refocus-defocus-ev.txt";
const SUMMARY_REFOCUS_LEN: usize = 18_490;

fn repo_root() -> PathBuf {
    Path::new(ROOT).to_path_buf()
}

fn setup_screen(screen: u8) -> Option<MenuRuntime> {
    if !Path::new(CORPUS).join("War3.mpq").is_file() {
        println!("SKIP_ENV missing install corpus");
        return None;
    }
    let cfg = MenuConfig {
        datadir: Some(CORPUS.into()),
        prefs_store: PrefsStoreKind::Memory,
        boot_screen: Some(2),
        ..Default::default()
    };
    let mut menu = assemble_with_display_modes(&cfg, || None).expect("assemble");
    menu.rt.mgr.current = Some(screen);
    Some(menu)
}

/// 布局矩形（px，y-down；屏 8 无需控件叠层＝空叠层即解，与 `consume_click`
/// 候选域同一求解面）。
fn widget_rects(menu: &mut MenuRuntime, screen: usize) -> Vec<([f32; 4], String)> {
    let slot = menu.slots[screen].as_ref().expect("槽装配在场");
    let ui = menu.ui_scale_xy();
    crate::render::frameui::layout_px_rects_with_widgets_xy(
        &menu.rt.mgr.arena,
        &slot.tree,
        slot.root,
        menu.host,
        ui,
        &crate::render::WidgetRenderOverlay::adaptive(None),
    )
    .into_iter()
    .map(|(id, r)| {
        (
            r,
            menu.rt
                .mgr
                .arena
                .body(id)
                .fdf_name
                .clone()
                .unwrap_or_default(),
        )
    })
    .collect()
}

fn named_rect(menu: &mut MenuRuntime, screen: usize, name: &str) -> [f32; 4] {
    widget_rects(menu, screen)
        .iter()
        .find_map(|&(r, ref n)| (n == name).then_some(r))
        .unwrap_or_else(|| panic!("{name} 布局矩形"))
}

fn center(r: [f32; 4]) -> (i32, i32) {
    (((r[0] + r[2]) * 0.5) as i32, ((r[1] + r[3]) * 0.5) as i32)
}

/// 空白点：排除屏根/背景全屏帧（CScreenFrame/CSimpleFrame＝舞步零焦点写本据）后，
/// 取其余矩形 min 边界外推，并断言该点不在任一非全屏矩形内（widget 层与
/// `consume_click` 注册候选域双零命中）。
fn blank_point(menu: &mut MenuRuntime, screen: usize) -> (i32, i32) {
    let host_w = (menu.host.c[2] - menu.host.c[0]).max(1.0);
    let host_h = (menu.host.c[3] - menu.host.c[1]).max(1.0);
    let rects: Vec<[f32; 4]> = widget_rects(menu, screen)
        .into_iter()
        .filter(|&(r, _)| {
            let w = r[2] - r[0];
            let h = r[3] - r[1];
            !(w * h >= host_w * host_h * 0.95)
        })
        .map(|(r, _)| r)
        .collect();
    assert!(!rects.is_empty(), "{screen} 屏非全屏矩形非空");
    let (mut x0, mut y0) = (f32::MAX, f32::MAX);
    for &r in rects.iter() {
        x0 = x0.min(r[0]);
        y0 = y0.min(r[1]);
    }
    let bx = (x0 - 30.0).max(2.0);
    let by = (y0 - 30.0).max(2.0);
    for &r in rects.iter() {
        assert!(
            !(bx >= r[0] && bx <= r[2] && by >= r[1] && by <= r[3]),
            "空白点 ({bx},{by}) 落在矩形 {r:?} 内＝推点失效（语料变动时改用诊断读数钉点）"
        );
    }
    (bx as i32, by as i32)
}

// ─────────────────────────
// 语料机械解析（原始文件解析＝证据源；E1 普查 attribution 钉）
// ─────────────────────────

fn read_fdf_text(mpq: &str, fdf_path: &str) -> Option<String> {
    let p = Path::new(CORPUS).join(mpq);
    if !p.is_file() {
        return None;
    }
    let crypt = CryptTable::new();
    let mut arch = Archive::open(&p).expect("MPQ open");
    let raw = arch
        .read_file(&crypt, fdf_path.as_bytes())
        .unwrap_or_else(|e| panic!("read {fdf_path} from {mpq}: {e:?}"));
    Some(String::from_utf8(raw).expect("FDF UTF-8"))
}

/// 收集文档内 `TabFocusDefault` 属性宿主帧路径（裸 FDF 文本机械解析；模板
/// 宿主以 `[tpl:…]` 后缀标注）。
fn tabfocus_default_frames(doc: &crate::fdf::Document) -> Vec<String> {
    fn walk(block: &Block, stack: &mut Vec<String>, tpl: &mut Vec<String>, out: &mut Vec<String>) {
        for e in &block.entries {
            match e {
                Entry::Frame(f) => {
                    stack.push(f.name.clone());
                    walk(&f.body, stack, tpl, out);
                    stack.pop();
                }
                Entry::Layer { body, .. } => walk(body, stack, tpl, out),
                Entry::Element(el) => {
                    tpl.push(el.name.clone().unwrap_or_default());
                    walk(&el.body, stack, tpl, out);
                    tpl.pop();
                }
                Entry::Property { name, .. } if name == "TabFocusDefault" => {
                    let mut path = stack.join("/");
                    if !tpl.is_empty() {
                        path = format!("{path} [tpl:{}]", tpl.join("/"));
                    }
                    out.push(path);
                }
                Entry::Property { .. } => {}
            }
        }
    }
    let mut out = Vec::new();
    for s in &doc.stmts {
        match s {
            Stmt::Frame(f) => {
                let mut stack = vec![f.name.clone()];
                walk(&f.body, &mut stack, &mut Vec::new(), &mut out);
            }
            Stmt::Template(el) => {
                let mut stack = Vec::new();
                let mut tpl = vec![el.name.clone().unwrap_or_default()];
                walk(&el.body, &mut stack, &mut tpl, &mut out);
            }
            _ => {}
        }
    }
    out
}

// ─────────────────────────
// T0：证据身份钉（TabFocus 真通道定谳＋屏根零焦点写本据）
// ─────────────────────────

#[test]
fn t0_evidence_pins_tabfocus_channel_and_screen_root() {
    let root = repo_root();
    // e0325j 摘要（增补八；raw 纯 LF＝LF 同长）。
    let raw = std::fs::read(root.join(SUMMARY_REFOCUS_REL)).expect("e0325j 摘要应存在");
    assert_eq!(raw.len(), SUMMARY_REFOCUS_LEN, "摘要 18,490 B");
    let sb = String::from_utf8(raw).expect("摘要 UTF-8");
    assert_eq!(sb.matches("[PASS]").count(), 105, "105/105 PASS");
    assert!(
        sb.contains("D2f ★apply 尾：TabFocusDefault≠0→FUN_6f09cd80(帧)＝焦点环环首搬移（0x6f092b1e）；TabFocusCurrent≠0→FUN_6f09cca0(帧,1,0,0)（0x6f092b34）＝实例化即焦点"),
        "apply 尾 Default/Current 双臂锚"
    );
    assert!(
        sb.contains("D2g ★真初始激活写站链＝FUN_6f09cca0 试接过门写 [9d98]（0x6f09cce7）——FDF TabFocusCurrent 通道"),
        "真初始激活写站锚"
    );
    assert!(
        sb.contains("D2h FUN_6f09cd80（环首搬移）callers 恰 3（apply TabFocusDefault 臂＋屏带 2）"),
        "环首搬移 callers 恰 3 锚"
    );
    assert!(
        sb.contains("E1 TabFocusDefault 有效源 34 处/24 档"),
        "语料 Default 普查计数锚"
    );
    assert!(
        sb.contains("E1 TabFocusCurrent 有效源 0 处/0 档"),
        "语料 Current 恒闭锚"
    );
    assert!(
        sb.contains("消费窗按TabFocusDefault=环序置顶、TabFocusCurrent=实例化即焦点接线"),
        "消费接线口径锚"
    );
    assert!(
        sb.contains("UI/FrameDef/Glue/LocalMultiplayerJoin.fdf x1 [War3Patch.mpq]"),
        "E1 attribution＝LMJoin 帧源锚"
    );
    assert!(
        sb.contains("UI/FrameDef/Glue/LocalMultiplayerCreate.fdf x1 [War3Patch.mpq]"),
        "E1 attribution＝LMCreate 帧源锚"
    );
    assert!(
        sb.contains("UI/FrameDef/Glue/LocalMultiplayerLoad.fdf x1 [War3Patch.mpq]"),
        "E1 attribution＝LMLoad 帧源锚"
    );
    assert!(
        sb.contains("UI/FrameDef/Glue/GameChatroom.fdf x1 [War3xLocal.mpq]"),
        "E1 attribution＝GameChatroom 帧源锚"
    );
    // E-0325 详情档：事实㉙ 消费真通道＋语料普查定谳。
    let e0325 =
        std::fs::read_to_string(root.join("docs/evidence/e0325.md")).expect("e0325.md 应存在");
    assert!(
        e0325.contains("### 事实㉙ TabFocus 四 token 真通道（沿留3 定谳翻面）"),
        "事实㉙ 节锚"
    );
    assert!(
        e0325.contains("TabFocusDefault→def+0xa0（`0x6f073f30`）"),
        "token 派发 Default 臂锚"
    );
    assert!(
        e0325.contains(
            "**TabFocusDefault→焦点环环首搬移**（「默认」＝环序置顶；`FUN_6f09cd80` callers 恰 3"
        ),
        "Default＝环序置顶锚"
    );
    assert!(
        e0325.contains("＝**TabFocusCurrent→实例化即焦点移交→写站 `0x6f09cce7`＝真初始激活写站**"),
        "Current＝实例化即焦点锚"
    );
    assert!(
        e0325.contains("**TabFocusDefault 34 处/24 档**")
            && e0325.contains("**TabFocusCurrent 0 处**"),
        "语料普查两计锚"
    );
    // 增补一语料（GameChatroom Default 帧＝ChatEditBox；屏 11 enter 对合本据）。
    assert!(
        e0325.contains("Frame \"SLASHCHATBOX\" \"ChatEditBox\" INHERITS WITHCHILDREN \"StandardEditBoxTemplate\"")
            && e0325.contains("TabFocusDefault; TabFocusNext \"StartGameButton\""),
        "SLASHCHATBOX 语料行锚"
    );
    // E-0244 详情档：槽14 基座门舞步＋屏根链（空白处零焦点写本据）。
    let e0244 =
        std::fs::read_to_string(root.join("docs/evidence/e0244.md")).expect("e0244.md 应存在");
    assert!(
        e0244.contains("焦点舞步（**FUN_6f09cca0**"),
        "槽14 基座门焦点舞步锚"
    );
    assert!(
        e0244.contains("CSimpleFrame**：槽14=0x6f0b9b50"),
        "屏根 CSimpleFrame 槽14 rect 自测锚"
    );
}

// ─────────────────────────
// T1–T3：四 LAN FDF TabFocusDefault 帧名机械钉（语料对合）
// ─────────────────────────

fn default_frames_or_skip(mpq: &str, fdf_path: &str) -> Option<Vec<String>> {
    let text = read_fdf_text(mpq, fdf_path)?;
    let doc = crate::fdf::parse(&text).unwrap_or_else(|e| panic!("parse {fdf_path}: {e:?}"));
    Some(tabfocus_default_frames(&doc))
}

#[test]
fn t1_lmjoin_default_frame_is_player_name_editbox() {
    let Some(frames) = default_frames_or_skip(
        "War3Patch.mpq",
        "UI\\FrameDef\\Glue\\LocalMultiplayerJoin.fdf",
    ) else {
        println!("SKIP_ENV missing War3Patch.mpq");
        return;
    };
    assert_eq!(
        frames,
        vec!["LocalMultiplayerJoin/GameListPanel/PlayerNameEditBox".to_string()],
        "屏 8 TabFocusDefault 唯一宿主＝PlayerNameEditBox（语料机械解析；产品 enter 焦点落点对合本据）"
    );
}

#[test]
fn t2_lmcreate_lmload_default_frames_are_play_ok_buttons() {
    let Some(create) = default_frames_or_skip(
        "War3Patch.mpq",
        "UI\\FrameDef\\Glue\\LocalMultiplayerCreate.fdf",
    ) else {
        println!("SKIP_ENV missing War3Patch.mpq");
        return;
    };
    assert_eq!(
        create,
        vec!["LocalMultiplayerCreate/PlayBackdrop/PlayButton".to_string()],
        "屏 9 TabFocusDefault＝PlayButton（声明帧为按钮＝产品无编辑框焦点面、零 enter 焦点写＝一致承载）"
    );
    let Some(load) = default_frames_or_skip(
        "War3Patch.mpq",
        "UI\\FrameDef\\Glue\\LocalMultiplayerLoad.fdf",
    ) else {
        println!("SKIP_ENV missing War3Patch.mpq");
        return;
    };
    assert_eq!(
        load,
        vec!["LocalMultiplayerLoad/OKBackdrop/OKButton".to_string()],
        "屏 10 TabFocusDefault＝OKButton（同屏 9 承载注记）"
    );
}

#[test]
fn t3_gamechatroom_default_frame_is_chat_editbox() {
    let Some(frames) =
        default_frames_or_skip("War3xLocal.mpq", "UI\\FrameDef\\Glue\\GameChatroom.fdf")
    else {
        println!("SKIP_ENV missing War3xLocal.mpq");
        return;
    };
    assert_eq!(
        frames,
        vec!["GameChatroom/ChatEditBox".to_string()],
        "屏 11 TabFocusDefault＝ChatEditBox（语料机械解析＝e0325.md 增补一语料 SLASHCHATBOX 行对合；产品 enter 焦点落点对合本据）"
    );
}

// ─────────────────────────
// T4：屏 8 空白处按下＝零焦点写（焦点保持＋键入照常；勘正主体＝R177 移交面）
// ─────────────────────────

#[test]
fn t4_screen8_blank_press_keeps_focus_and_typing() {
    let Some(mut menu) = setup_screen(8) else {
        return;
    };
    // 前置：入屏初始焦点已就位（ctor TabFocusDefault 环首承载），键入即入框。
    assert!(
        menu.lan_join.as_ref().unwrap().player_name.focused,
        "入屏初始焦点就位"
    );
    for ch in "abc".chars() {
        assert!(
            menu.lan_join.as_mut().unwrap().handle_char(ch),
            "字符臂消费"
        );
    }
    assert_eq!(menu.lan_join.as_ref().unwrap().player_name.text, "abc");
    let (bx, by) = blank_point(&mut menu, 8);
    feed_button(&mut menu, InputOrigin::Host, 1, true, bx, by);
    feed_button(&mut menu, InputOrigin::Host, 1, false, bx, by);
    {
        let lj = menu.lan_join.as_ref().unwrap();
        assert!(
            lj.player_name.focused,
            "空白处按下＝屏根 CSimpleFrame 槽14 rect 自测无舞步／CScreenFrame thunk 尾跳 fire＝零焦点写⇒焦点保持（勘正屏 8 空白失焦粗模型）"
        );
        assert_eq!(lj.player_name.text, "abc");
    }
    // 焦点保持⇒键入照常（Backspace 臂）。
    assert!(
        menu.lan_join.as_mut().unwrap().handle_edit_key(0x202),
        "焦点保持⇒Backspace 臂消费"
    );
    assert_eq!(menu.lan_join.as_ref().unwrap().player_name.text, "ab");
}

// ─────────────────────────
// T5：屏 8 GameListContainer 命中＝列表项族舞步移交→编辑框失焦（容器带粗承载）
// ─────────────────────────

#[test]
fn t5_screen8_gamelist_hit_hands_over_focus() {
    let Some(mut menu) = setup_screen(8) else {
        return;
    };
    for ch in "xy".chars() {
        assert!(
            menu.lan_join.as_mut().unwrap().handle_char(ch),
            "字符臂消费"
        );
    }
    let gl = named_rect(&mut menu, 8, "GameListContainer");
    let eb = named_rect(&mut menu, 8, "PlayerNameEditBox");
    // 命中点取容器带下部（PlayerNameEditBox 在 FDF 中嵌于 GameListPanel——两带若
    // 重叠，重叠域属编辑框舞步接受支，须避开）。
    let gx = ((gl[0] + gl[2]) * 0.5) as i32;
    let mut gy = (gl[1] + (gl[3] - gl[1]) * 0.7) as i32;
    if (gx as f32 >= eb[0]) && (gx as f32 <= eb[2]) && (gy as f32 >= eb[1]) && (gy as f32 <= eb[3])
    {
        gy = (gl[3] - 5.0) as i32;
    }
    assert!(
        !((gx as f32 >= eb[0])
            && (gx as f32 <= eb[2])
            && (gy as f32 >= eb[1])
            && (gy as f32 <= eb[3])),
        "命中点 ({gx},{gy}) 须在容器带非编辑框域（推点失效时改诊断钉点）"
    );
    feed_button(&mut menu, InputOrigin::Host, 1, true, gx, gy);
    feed_button(&mut menu, InputOrigin::Host, 1, false, gx, gy);
    assert!(
        !menu.lan_join.as_ref().unwrap().player_name.focused,
        "GameListContainer 命中＝列表项族（ctor 无 bit7 站）槽14 舞步移交→编辑框槽44 失焦（容器带整域粗承载注记，行为不变）"
    );
}

// ─────────────────────────
// T6：屏 8 注册按钮命中（consume_click 屏 8 支）＝焦点移交→编辑框失焦
// （drag-out 释放＝相位近似承载可见面＋case 不派发屏不切）
// ─────────────────────────

#[test]
fn t6_screen8_button_press_dragout_hands_over_focus() {
    let Some(mut menu) = setup_screen(8) else {
        return;
    };
    assert!(
        menu.lan_join.as_mut().unwrap().handle_char('z'),
        "字符臂消费"
    );
    let cancel = named_rect(&mut menu, 8, "CancelButton");
    let (cx, cy) = center(cancel);
    let (bx, by) = blank_point(&mut menu, 8);
    feed_button(&mut menu, InputOrigin::Host, 1, true, cx, cy);
    feed_button(&mut menu, InputOrigin::Host, 1, false, bx, by);
    {
        let lj = menu.lan_join.as_ref().unwrap();
        assert!(
            !lj.player_name.focused,
            "CancelButton 命中（drag-out 释放）＝consume_click 屏 8 支焦点移交承载→编辑框失焦（相位近似＝槽14 按下舞步按下即移交对合）"
        );
    }
    assert_eq!(
        menu.rt.mgr.current,
        Some(8),
        "drag-out＝case 不派发＝屏不切（焦点移交先于派发面可见）"
    );
}

// ─────────────────────────
// T7：enter 链＝TabFocusDefault 声明帧对合承载（屏 8 装配＋屏 11 三入口）
// ─────────────────────────

#[test]
fn t7_enter_focus_matches_default_declared_frame() {
    // 屏 8：装配即入屏初始焦点就位（ctor 承载＝Default 声明帧 `GameListPanel/
    // PlayerNameEditBox`，T1 语料钉对合）。
    let Some(menu) = setup_screen(8) else {
        return;
    };
    assert!(
        menu.lan_join.as_ref().unwrap().player_name.focused,
        "屏 8 enter＝TabFocusDefault 环首承载（Default 帧＝PlayerNameEditBox＝产品聚焦落点）"
    );
    // 屏 11：ctor/open_hosted/enter_joined 三入口同承载（Default 帧＝ChatEditBox，
    // T3 语料钉对合）。
    let mut chat = crate::menuflow::lan::LanChatroomState::default();
    assert!(
        chat.chat_input.focused,
        "屏 11 ctor＝Default 帧 ChatEditBox 聚焦"
    );
    chat.open_hosted("%s's Game", "Thrall", None, None, 0x648, 2, 8);
    assert!(chat.chat_input.focused, "屏 11 open_hosted＝同承载");
    chat.enter_joined(
        "Thrall's Game".to_string(),
        "Maps\\(2)SilverpinMoo.wav".to_string(),
        2,
        Vec::new(),
        std::collections::BTreeMap::new(),
        2,
    );
    assert!(chat.chat_input.focused, "屏 11 enter_joined＝同承载");
    // 屏 9/10：Default 声明帧＝PlayButton/OKButton（T2 语料钉）＝产品无编辑框焦点
    // 面、零 enter 焦点写＝一致承载（结构面注记：LanCreateExtras/LMLoad 态无
    // focused 编辑框字段，无可写落点）。
}
