//! 屏 11 `ChatEditBox` 点击聚焦 契约验收套件（CHATFOCUS-W，2026-12-10，R174；
//! E-0244④ 槽14 基座门焦点舞步＋E-0325 增补七事实㉓ 焦点域路径 消费）。
//!
//! - 权威面：`evidence/summaries/e0325i-kbdraw-ev.txt`（140/140 PASS；`FUN_6f09cca0`
//!   焦点移交/槽43 试接/域B bit7 改派旗/编辑框槽43 覆写四锚）＋`docs/evidence/e0244.md`
//!   槽14 基座门焦点舞步段＋`docs/evidence/e0325.md` 事实㉓＋`ev-p1-mousehit.txt`
//!   控件相位槽锚。
//! - 勘正对象＝PKG-W13 R171 读数（`CHAT-EDIT-PRESS point=(191,336)` `focused=false`
//!   两包同况＝编辑框带 ink 0）：产品原形对框外一切按下无条件 `set_focused(false)`，
//!   与舞步证据相抵——ChatTextArea 域B bit7（slot55 站 `0x6f2bcea5-b0`）⇒ 槽43 试接
//!   走改派路自拒＝点击文本区不清焦；inc/dec（ctor `push 0x80`）同改派；屏根/背景
//!   （CSimpleFrame/CScreenFrame thunk 族，槽14 无舞步）不变焦点。焦点只在命中
//!   ChatEditBox 时写 true（接受支＝域A|=2＋槽14 覆写弹层显隐）。
//! - 改派路机制（增补九事实㉞ 定谳，MENU-FOCUS4-W R181 消费）＝环走查查得帧→
//!   `FUN_6f09cca0(查得,1,…)` 移交／查不得→ret 0 自拒＝零焦点写；查得帧＝焦点环
//!   链上从起点沿链步进的第一个 `(+0xb0)&3==0` 帧（Tab 序号环序）——查得与否＝
//!   TABFOCUSNODE 环成员资格与逐帧 `+0xb0` 低位态〔增补九沿留2/4 运行期展布
//!   沿留；+0x3c＝环侧表 id 分量，FRAMENODE 聚合域为另一结构＝增补八事实㉖★
//!   勘正〕。本套件只锁「不清焦」侧（按查不得臂对合保留），不锁查得目标
//!   （`focus4b_tests` T11＝ChatTextArea 非串边域成员语料钉）。
//! - 零 War3.exe 启动/attach、零运行期探针、零视觉判读；真 MPQ 语料装配驱动产品缝。

use super::*;
use crate::glue::textarea::{RowSegment, ScrollBarPartKind, ScrollBarSubDef, TextAreaDef};
use crate::menuflow::assemble::assemble_with_display_modes;
use crate::menuflow::{MenuConfig, PrefsStoreKind};
use crate::render::layout_px_rects_xy;
use std::path::{Path, PathBuf};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const SUMMARY_KBDRAW_REL: &str = "evidence/summaries/e0325i-kbdraw-ev.txt";
const SUMMARY_KBDRAW_LEN: usize = 11_981;

fn repo_root() -> PathBuf {
    Path::new(ROOT).to_path_buf()
}

fn setup_screen11() -> Option<MenuRuntime> {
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
    menu.rt.mgr.current = Some(11);
    Some(menu)
}

/// (`ChatTextArea`, `ChatEditBox`) 两帧布局矩形（px，y-down）。
fn chat_rects(menu: &MenuRuntime) -> ([f32; 4], [f32; 4]) {
    let slot = menu.slots[11].as_ref().expect("slot 11 装配在场");
    let ui = menu.ui_scale_xy();
    let rects = layout_px_rects_xy(&menu.rt.mgr.arena, &slot.tree, slot.root, menu.host, ui);
    let pick = |name: &str| -> [f32; 4] {
        rects
            .iter()
            .find_map(|&(id, r)| {
                (menu.rt.mgr.arena.body(id).fdf_name.as_deref() == Some(name)).then_some(r)
            })
            .unwrap_or_else(|| panic!("{name} 布局矩形"))
    };
    (pick("ChatTextArea"), pick("ChatEditBox"))
}

fn center(r: [f32; 4]) -> (i32, i32) {
    (((r[0] + r[2]) * 0.5) as i32, ((r[1] + r[3]) * 0.5) as i32)
}

/// 溢出态就位（真状态机路＝apply_def＋append 12 行＋frame_update 溢出支，R169 同法）
/// ＋（ta, inc, dec）三矩形。
fn overflow_state(menu: &mut MenuRuntime) -> ([f32; 4], [f32; 4], [f32; 4]) {
    let slot = menu.slots[11].as_ref().expect("slot 11 装配在场");
    let ui = menu.ui_scale_xy();
    let rects = layout_px_rects_xy(&menu.rt.mgr.arena, &slot.tree, slot.root, menu.host, ui);
    let ta = rects
        .iter()
        .find_map(|&(id, r)| {
            (menu.rt.mgr.arena.body(id).fdf_name.as_deref() == Some("ChatTextArea")).then_some(r)
        })
        .expect("ChatTextArea 布局矩形");
    let chat = menu.lan_chatroom.as_mut().expect("lan_chatroom 装配在场");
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
    for i in 1..=12 {
        chat.chat_area.append(&format!("msg {i}"));
    }
    let rect_ui = [-ta[3] / ui.y, ta[0] / ui.x, -ta[1] / ui.y, ta[2] / ui.x];
    chat.chat_area.frame_update(Some(rect_ui), &mut |cache, _| {
        cache
            .split('\n')
            .map(|line| RowSegment {
                bytes: line.to_owned(),
                lead: None,
            })
            .collect()
    });
    assert!(chat.chat_area.scrollbar.visible, "溢出支置显示");
    chat.chat_area.scrollbar.pos = 2.0;
    let btns = crate::menuflow::lan::chat_area::chat_scrollbar_button_rects_px(
        &chat.chat_area,
        &slot.tree,
        ta,
        ui,
    );
    let px = |kind| {
        btns.iter()
            .find(|(k, _)| *k == kind)
            .map(|(_, r)| *r)
            .unwrap_or_else(|| panic!("{kind:?} 布点在场"))
    };
    (
        ta,
        px(ScrollBarPartKind::IncButton),
        px(ScrollBarPartKind::DecButton),
    )
}

// ─────────────────────────
// T0：证据身份钉（增补七焦点域锚＋E-0244 舞步段＋屏 11 判定）
// ─────────────────────────

#[test]
fn t0_evidence_pins_focus_domain() {
    let root = repo_root();
    // e0325i 摘要（增补七；raw 纯 LF＝LF 同长）。
    let raw = std::fs::read(root.join(SUMMARY_KBDRAW_REL)).expect("e0325i-kbdraw-ev 摘要应存在");
    assert_eq!(raw.len(), SUMMARY_KBDRAW_LEN, "摘要 11,981 B");
    let sb = String::from_utf8(raw).expect("摘要 UTF-8");
    assert_eq!(sb.matches("[PASS]").count(), 140, "140/140 PASS");
    assert!(
        sb.contains("K5d 候选槽43 试接 call [vt+0xac]（站 0x6f09ccdd）"),
        "焦点移交试接锚"
    );
    assert!(
        sb.contains("K6a 槽43=域A(1)∧域B(0x80) 双谓词"),
        "槽43 接受/改派双谓词锚"
    );
    assert!(
        sb.contains("K10f ★ChatTextArea 域B|=0x80 站窗 0x6f2bcea5-b0（焦点改派旗）"),
        "文本区改派旗置位站锚"
    );
    assert!(
        sb.contains(
            "K14d 编辑框槽43=基试接 0x6f0beed0 前置（站 0x6f0afb2c）＋过门弹层显隐/刷新＋ret 1"
        ),
        "编辑框槽43 覆写锚"
    );
    // E-0244 详情档：槽14 基座门＝按下触发焦点舞步。
    let e0244 =
        std::fs::read_to_string(root.join("docs/evidence/e0244.md")).expect("e0244.md 应存在");
    assert!(
        e0244.contains("命中按下/抬起点击/按住跟踪"),
        "槽14/15/16 锚"
    );
    assert!(
        e0244.contains("焦点舞步（**FUN_6f09cca0**"),
        "槽14 基座门焦点舞步锚"
    );
    // E-0325 详情档：事实㉓ 焦点域路径＋屏 11 判定。
    let e0325 =
        std::fs::read_to_string(root.join("docs/evidence/e0325.md")).expect("e0325.md 应存在");
    assert!(
        e0325.contains("### 事实㉓ 焦点域路径：焦点归属/试接/改派（①焦点域定谳）"),
        "事实㉓ 节锚"
    );
    assert!(
        e0325.contains("★ChatTextArea 域B|=0x80 站窗 0x6f2bcea5-b0"),
        "文本区改派旗置位站锚（详情档侧）"
    );
    assert!(
        e0325.contains("改派路＝arg1 分流"),
        "改派路走查锚（目标身份沿留）"
    );
    assert!(
        e0325.contains("屏 11 内 `FUN_6f0b6070` 键盘滚动臂无静态可达路径"),
        "屏 11 焦点恒在 ChatEditBox 判定锚"
    );
    // E-0244 摘要：控件相位槽（按下到达站）。
    let mh = std::fs::read_to_string(root.join("evidence/summaries/ev-p1-mousehit.txt"))
        .expect("ev-p1-mousehit 摘要应存在");
    assert!(
        mh.contains("CControl 槽14/15/16=**0x6f0bec20/0x6f0bedf0/0x6f0bedb0**"),
        "控件相位槽锚"
    );
}

// ─────────────────────────
// T1：文本区按下＝改派支不清焦（勘正主体）
// ─────────────────────────

#[test]
fn t1_textarea_press_deflects_keeps_focus_and_typing() {
    let Some(mut menu) = setup_screen11() else {
        return;
    };
    let (ta, _edit) = chat_rects(&menu);
    assert!(
        menu.lan_chatroom.as_ref().unwrap().chat_input.focused,
        "入屏初始焦（TabFocusDefault 承载＝Default/入屏 set_focused(true)）"
    );
    let (cx, cy) = center(ta);
    feed_button(&mut menu, InputOrigin::Host, 1, true, cx, cy);
    {
        let chat = menu.lan_chatroom.as_mut().unwrap();
        assert!(
            chat.chat_input.focused,
            "文本区按下＝槽43 试接改派路自拒（域B bit7）⇒不清焦（勘正 R171 focused=false）"
        );
        assert!(chat.chat_input.caret_visible, "焦点保持＝光标帧不被隐藏");
        assert!(
            !chat.consume_chat_editbox_release(),
            "编辑框按下登记未置（按下归文本区相位，capture 移交）"
        );
        assert!(chat.handle_char('x'), "改派支后键入仍入编辑框");
        assert_eq!(chat.chat_input.text, "x", "键入落在 ChatEditBox");
    }
}

// ─────────────────────────
// T2：框内按下＝接受支置焦＋释放捕获配对（位置不回测）
// ─────────────────────────

#[test]
fn t2_editbox_press_accepts_and_release_pairs_capture() {
    let Some(mut menu) = setup_screen11() else {
        return;
    };
    let (_ta, edit) = chat_rects(&menu);
    let (ex, ey) = center(edit);
    feed_button(&mut menu, InputOrigin::Host, 1, true, ex, ey);
    {
        let chat = menu.lan_chatroom.as_ref().unwrap();
        assert!(chat.chat_input.focused, "框内按下＝舞步接受支（域A|=2）");
        assert!(
            chat.chat_input.cursor == chat.chat_input.text.len(),
            "按下支光标置尾（插字符定位精确映射＝600aa752 沿留）"
        );
        assert!(chat.chat_input.caret_visible, "槽14 覆写弹层显隐＝光标帧显");
    }
    // 释放＝点击门捕获校验（按下钮==抬起钮），位置不回测：远点释放仍归编辑框相位。
    feed_button(&mut menu, InputOrigin::Host, 1, false, 0, 0);
    {
        let chat = menu.lan_chatroom.as_mut().unwrap();
        assert!(
            !chat.consume_chat_editbox_release(),
            "登记随槽15 释放消费（单次）"
        );
        assert!(chat.chat_input.focused, "释放不改焦（激活臂重申自取）");
        assert!(chat.chat_input.caret_visible, "槽15 弹层显隐＝相位重启后显");
        assert!(chat.handle_char('a'), "释放后键入照常");
        assert_eq!(chat.chat_input.text, "a");
    }
}

// ─────────────────────────
// T3：滚动条增/减钮按下＝ctor push 0x80 改派支不清焦
// ─────────────────────────

#[test]
fn t3_scrollbar_button_press_keeps_focus() {
    let Some(mut menu) = setup_screen11() else {
        return;
    };
    let (_ta, inc, dec) = overflow_state(&mut menu);
    let (ix, iy) = center(inc);
    feed_button(&mut menu, InputOrigin::Host, 1, true, ix, iy);
    {
        let chat = menu.lan_chatroom.as_ref().unwrap();
        assert!(
            chat.chat_input.focused,
            "inc 按下＝改派支不清焦（域B bit7）"
        );
        assert_eq!(
            chat.chat_scrollbar_pressed,
            Some(ScrollBarPartKind::IncButton),
            "滚动条相位照常登记"
        );
        assert!(
            (chat.chat_area.scrollbar.pos - 3.0).abs() < 1e-9,
            "inc 按下＝pos 2→3（单击恰一步照常）"
        );
    }
    feed_button(&mut menu, InputOrigin::Host, 1, false, 0, 0);
    assert!(
        !menu
            .lan_chatroom
            .as_ref()
            .unwrap()
            .chat_area
            .scrollbar
            .armed,
        "释放撤武装照常"
    );
    let (dx, dy) = center(dec);
    feed_button(&mut menu, InputOrigin::Host, 1, true, dx, dy);
    assert!(
        menu.lan_chatroom.as_ref().unwrap().chat_input.focused,
        "dec 按下＝同改派支不清焦"
    );
}

// ─────────────────────────
// T4：无按下登记的释放＝惰性（0x40090069 激活臂不误触）
// ─────────────────────────

#[test]
fn t4_release_without_press_is_inert() {
    let Some(mut menu) = setup_screen11() else {
        return;
    };
    feed_button(&mut menu, InputOrigin::Host, 1, false, 5, 5);
    {
        let chat = menu.lan_chatroom.as_mut().unwrap();
        assert!(
            !chat.consume_chat_editbox_release(),
            "无按下登记＝激活链不触发（R160 release-without-press 回归守卫）"
        );
        assert!(chat.chat_input.text.is_empty(), "零字符写入");
        assert!(chat.chat_input.focused, "初始焦不被释放路径触碰");
    }
}

// ─────────────────────────
// T5：第二次按下归新目标相位（capture 单占用）
// ─────────────────────────

#[test]
fn t5_second_press_moves_capture_away_and_keeps_focus() {
    let Some(mut menu) = setup_screen11() else {
        return;
    };
    let (ta, edit) = chat_rects(&menu);
    let (ex, ey) = center(edit);
    // 框内按下＝登记在场（t2 已证），此处不消费，交第二次按下入口复位。
    feed_button(&mut menu, InputOrigin::Host, 1, true, ex, ey);
    let (tx, ty) = center(ta);
    feed_button(&mut menu, InputOrigin::Host, 1, true, tx, ty);
    {
        let chat = menu.lan_chatroom.as_mut().unwrap();
        assert!(
            chat.chat_input.focused,
            "文本区第二次按下＝改派支，焦点保持"
        );
        assert!(
            !chat.consume_chat_editbox_release(),
            "登记随第二次按下入口复位（capture 单占用＝最后按下目标）"
        );
        assert!(chat.handle_char('q'), "焦点保持⇒键入照常");
        assert_eq!(chat.chat_input.text, "q");
    }
}
