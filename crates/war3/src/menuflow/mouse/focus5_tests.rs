//! Tab 环步进＋按钮焦点面＋Shift 销案核转 契约验收套件（MENU-FOCUS5-W，
//! 2026-12-11，R184；E-0325 增补十事实㉟–㊴＋沿留带 消费；R179 `tab_handover_
//! editbox` 基座升级为 [`tab_ring_step`] 声明环步进）。
//!
//! - 权威面：`docs/evidence/e0325.md` 增补十（事实㉟ 注册记录解析站／事实㊱
//!   环边原语与环构建五路／事实㊲ 写入站全谱／事实㊳ 按钮焦点面／事实㊴ Shift
//!   销案）＋`evidence/summaries/e0325l-tabring-ev.txt`（52 PASS，sha256
//!   `e5e3c1b5…441480`，14,630 B）＋E-0061 移交全模型＋增补九事实㉜㉞。
//! - 行为承载面＝`MenuRuntime::tab_ring_step`（声明环步进移交/查不得自拒）＋
//!   `MenuRuntime::focus_frame` 按钮焦点槽（域A bit1 承载；可见效应＝槽66 纹理
//!   状态索引＝沿留3 纹理槽位名不接线）＋`mouse::dance_control_focus` accept
//!   侧（三类外槽43 试接接受；三类改派路承载维持）。表↔语料机械对合与纯核
//!   向量＝`menu_tabring_e0325` 集成套件（期望值不取自本实现输出）。
//! - 零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 REA job；真 MPQ
//!   语料装配驱动产品缝；语料缺失＝skip-with-reason。

use super::*;
use crate::glue::evtrt::KeyFace;
use crate::menuflow::mouse::focus4_tests::setup_screen;
use crate::menuflow::runtime::InputReadings;

// ─────────────────────────
// T12：证据身份钉（增补十事实㉟–㊴＋摘要计数）
// ─────────────────────────

#[test]
fn t12_evidence_pins_ev16_facts() {
    let root = focus4_repo_root();
    // 摘要 52 PASS＋字节数＋sha 前缀（`--write`/`--check` 双跑同哈希在档）。
    let raw = std::fs::read(root.join("evidence/summaries/e0325l-tabring-ev.txt"))
        .expect("e0325l 摘要应存在");
    assert_eq!(raw.len(), 14_630, "摘要 14,630 B");
    let sb = String::from_utf8(raw).expect("摘要 UTF-8");
    assert_eq!(sb.matches("[PASS]").count(), 52, "52/52 PASS");
    assert!(
        sb.contains("## A. TabFocusNext 注册记录链运行期解析站"),
        "A 节题"
    );
    assert!(sb.contains("## B. 环边插入原语"), "B 节题");
    assert!(sb.contains("## D. 按钮焦点态通知链与状态索引"), "D 节题");
    assert!(
        sb.contains("## E. Shift 反向遍历（FDF 域）销案核"),
        "E 节题"
    );
    // 详情档事实锚（增补十四事实标题逐条）。
    let e0325 =
        std::fs::read_to_string(root.join("docs/evidence/e0325.md")).expect("e0325.md 应存在");
    assert!(
        e0325.contains("### 事实㉟ TabFocusNext 注册记录链消费者＝FUN_6f091430 解析站"),
        "事实㉟ 标题锚"
    );
    assert!(
        e0325.contains("### 事实㊱ 环边插入原语与环构建五路"),
        "事实㊱ 标题锚"
    );
    assert!(
        e0325.contains("### 事实㊲ 成员写入站全谱＋+0xb0 写站普查"),
        "事实㊲ 标题锚"
    );
    assert!(
        e0325.contains("### 事实㊳ 按钮焦点态通知链与状态索引"),
        "事实㊳ 标题锚"
    );
    assert!(
        e0325.contains("### 事实㊴ Shift 反向遍历（FDF 域）销案核"),
        "事实㊴ 标题锚"
    );
    // 机械钉值锚（解析站体界/环边原语/槽66/0x40090068）。
    assert!(e0325.contains("`[0x6f091430,0x6f091487)`"), "解析站体界");
    assert!(e0325.contains("`[0x6f09d040,0x6f09d2a8)`"), "环边原语体界");
    assert!(e0325.contains("FUN_6f09c8c0 重排"), "c8c0 重排锚");
    assert!(
        e0325.contains("`FUN_6f09cca0(0,0,0)` 自动失焦"),
        "自动失焦门锚"
    );
    assert!(e0325.contains("0x40090068 事件 fire"), "事件 fire 锚");
    assert!(
        e0325.contains("CButtonFrame 槽66＝FUN_6f0aadd0"),
        "槽66 选择器锚"
    );
}

fn focus4_repo_root() -> std::path::PathBuf {
    crate::menuflow::mouse::focus4_tests::repo_root()
}

// ─────────────────────────
// T13：屏 11 三步全环走查（ChatEditBox→StartGameButton→CancelButton→回边
// ChatEditBox＝声明全环；R179「环回边不可承载」登记闭合）
// ─────────────────────────

#[test]
fn t13_screen11_declared_cycle_full_walk() {
    let Some(mut menu) = setup_screen(11) else {
        return;
    };
    assert!(
        menu.lan_chatroom.as_ref().unwrap().chat_input.focused,
        "入屏初始焦点就位（R178 TabFocusDefault 环首承载）"
    );
    // 步 1：ChatEditBox→StartGameButton（按钮槽接受＝域A|=2 承载）。
    menu.feed_face(KeyFace::Tab, &InputReadings::default());
    {
        let chat = menu.lan_chatroom.as_ref().unwrap();
        assert!(
            !chat.chat_input.focused,
            "步 1＝编辑框失焦（槽44 清位对合）"
        );
    }
    assert_eq!(
        menu.focus_frame.as_ref().map(|(s, n)| (*s, n.as_str())),
        Some((11, "StartGameButton")),
        "步 1＝按钮焦点槽接受 StartGameButton"
    );
    // 步 2：StartGameButton→CancelButton（按钮→按钮环步进）。
    menu.feed_face(KeyFace::Tab, &InputReadings::default());
    assert_eq!(
        menu.focus_frame.as_ref().map(|(s, n)| (*s, n.as_str())),
        Some((11, "CancelButton")),
        "步 2＝按钮焦点槽步进 CancelButton"
    );
    // 步 3：CancelButton→ChatEditBox（声明环回边＝R179 不可承载登记闭合）。
    menu.feed_face(KeyFace::Tab, &InputReadings::default());
    assert!(
        menu.lan_chatroom.as_ref().unwrap().chat_input.focused,
        "步 3＝声明回边 ChatEditBox 聚焦写（编辑框接受臂）"
    );
    assert!(
        menu.focus_frame.is_none(),
        "步 3＝按钮槽清位（单焦点槽互斥）"
    );
    assert!(
        menu.lan_chatroom.as_mut().unwrap().handle_char('r'),
        "回环后键入恢复（编辑框聚焦域重开）"
    );
    assert_eq!(menu.rt.mgr.current, Some(11), "全环走查＝屏不切");
}

// ─────────────────────────
// T14：屏 8 五帧开链＋链端自拒（CancelButton 无声明出边＝默认环边沿留4 域）
// ─────────────────────────

#[test]
fn t14_screen8_open_chain_then_reject_at_chain_end() {
    let Some(mut menu) = setup_screen(8) else {
        return;
    };
    let expect = ["LoadButton", "CreateButton", "JoinButton", "CancelButton"];
    for (i, want) in expect.iter().enumerate() {
        menu.feed_face(KeyFace::Tab, &InputReadings::default());
        assert_eq!(
            menu.focus_frame.as_ref().map(|(s, n)| (*s, n.as_str())),
            Some((8, *want)),
            "步 {i}＝声明环步进 {want}"
        );
        assert!(
            !menu.lan_join.as_ref().unwrap().player_name.focused,
            "步 {i}＝编辑框保持失焦"
        );
    }
    // 链端：CancelButton 无声明出边＝自拒零焦点写（增补九事实㉞ 查不得臂对合；
    // 闭合边＝slot55 默认环边＝增补十沿留4 登记不造）。
    menu.feed_face(KeyFace::Tab, &InputReadings::default());
    assert_eq!(
        menu.focus_frame.as_ref().map(|(s, n)| (*s, n.as_str())),
        Some((8, "CancelButton")),
        "链端自拒＝焦点槽保持（零焦点写）"
    );
    assert!(
        !menu.lan_join.as_ref().unwrap().player_name.focused,
        "链端自拒＝编辑框不回焦（默认环回边不造）"
    );
    assert_eq!(menu.rt.mgr.current, Some(8), "自拒＝屏不切");
}

// ─────────────────────────
// T15：Shift+Tab ≡ Tab（事实㊴ 销案对合＝门移除 Shift 位）；Ctrl+Tab＝互斥门
// 工程声明维持（落 E-0094 域）
// ─────────────────────────

#[test]
fn t15_shift_tab_hands_over_ctrl_tab_falls_through() {
    let Some(mut menu) = setup_screen(8) else {
        return;
    };
    // Shift+Tab：FDF 域 Tab 臂无 Shift 判定（主臂带零修饰键探针＋键码 0x203
    // 无修饰位）⇒ 同臂同移交。
    menu.feed_face(
        KeyFace::Tab,
        &InputReadings {
            shift: true,
            ..Default::default()
        },
    );
    assert_eq!(
        menu.focus_frame.as_ref().map(|(s, n)| (*s, n.as_str())),
        Some((8, "LoadButton")),
        "Shift+Tab＝同臂移交（事实㊴ 销案对合）"
    );
    assert!(
        !menu.lan_join.as_ref().unwrap().player_name.focused,
        "Shift+Tab＝编辑框失焦（同移交面）"
    );
    // Ctrl+Tab：互斥门工程声明维持（跨域关系未取证域）＝不承接落 E-0094 域
    // ＝环臂零写（按钮槽保持；编辑框保持失焦）。
    menu.feed_face(
        KeyFace::Tab,
        &InputReadings {
            ctrl: true,
            ..Default::default()
        },
    );
    assert_eq!(
        menu.focus_frame.as_ref().map(|(s, n)| (*s, n.as_str())),
        Some((8, "LoadButton")),
        "Ctrl+Tab＝互斥门不承接（环态零变化）"
    );
}

// ─────────────────────────
// T16：舞步 accept 侧（屏 8 CancelButton click＝槽43 试接接受＋blur）；三类
// 零写面归 chat_focus_tests T1/T3 维持
// ─────────────────────────

#[test]
fn t16_screen8_button_click_accepts_focus() {
    let Some(mut menu) = setup_screen(8) else {
        return;
    };
    assert!(
        menu.lan_join.as_ref().unwrap().player_name.focused,
        "初始焦就位"
    );
    // CancelButton 矩形（screen 8 布局矩形域 focus3 同源求解面）。
    let rects = focus3_widget_rects(&mut menu, 8);
    let (cancel, _) = rects
        .iter()
        .find(|(_, n)| n == "CancelButton")
        .expect("CancelButton 布局矩形在场");
    let cx = ((cancel[0] + cancel[2]) * 0.5) as i32;
    let cy = ((cancel[1] + cancel[3]) * 0.5) as i32;
    feed_button(&mut menu, InputOrigin::Host, 1, true, cx, cy);
    feed_button(&mut menu, InputOrigin::Host, 1, false, cx, cy);
    assert!(
        !menu.lan_join.as_ref().unwrap().player_name.focused,
        "click＝旧焦点槽44 失焦（既落 blur 承载）"
    );
    assert_eq!(
        menu.focus_frame.as_ref().map(|(s, n)| (*s, n.as_str())),
        Some((8, "CancelButton")),
        "click＝槽43 试接接受（按钮焦点槽＝域A|=2 承载）"
    );
    // 点击后 Tab＝从 CancelButton 环步进＝链端自拒（零焦点写）。
    menu.feed_face(KeyFace::Tab, &InputReadings::default());
    assert_eq!(
        menu.focus_frame.as_ref().map(|(s, n)| (*s, n.as_str())),
        Some((8, "CancelButton")),
        "click 后 Tab＝链端自拒（默认环边沿留域）"
    );
}

fn focus3_widget_rects(menu: &mut MenuRuntime, screen: usize) -> Vec<([f32; 4], String)> {
    let slot = menu.slots[screen].as_ref().expect("屏槽装配在场");
    let host = menu.host;
    let ui_scale = menu.ui_scale_xy();
    let rects = crate::render::frameui::layout_px_rects_with_widgets_xy(
        &menu.rt.mgr.arena,
        &slot.tree,
        slot.root,
        host,
        ui_scale,
        &crate::render::WidgetRenderOverlay::adaptive(None),
    );
    rects
        .into_iter()
        .filter_map(|(id, r)| menu.rt.mgr.arena.body(id).fdf_name.clone().map(|n| (r, n)))
        .collect()
}
