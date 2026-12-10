//! 屏 11 `ChatScrollBar` runtime 实时输入接线 全缝回归（MENU-INPUT-W，2026-12-10，
//! R169；E-0325 增补六事实⑰⑱⑲⑳消费＋E-0244①③④/E-0322④/E-0273 未决④/E-0277
//! 滚动泵链全序）。真 MPQ 语料装配驱动产品缝：[`super::feed_button`] 相位→slot3
//! token、[`super::feed_wheel`] 屏 11 滚轮臂、`pump_case_timers` 内 slot11 重复泵
//! `pump_chat_scrollbar_repeat`、[`super::feed_focus_lost`] 焦点丢失撤防。
//! 期望值全机械取自在库证据（增/减钮域B=2|4|0x80 ⇒ 按下触发＋释放通知＝单击恰一步；
//! 重复门限 0.125f；聊天 step=1.0 ⇒ 一步一行）；零 War3.exe 启动/attach、零运行期
//! 探针、零视觉判读。

use super::*;
use crate::glue::textarea::ScrollBarPartKind;
use crate::menuflow::assemble::assemble_with_display_modes;
use crate::menuflow::{MenuConfig, PrefsStoreKind};
use crate::render::layout_px_rects_xy;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

fn setup_screen11() -> Option<MenuRuntime> {
    if !std::path::Path::new(CORPUS).join("War3.mpq").is_file() {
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

/// 溢出态就位（真实状态机路径：12 行→帧更新溢出支＝显示＋上限=行串数−行框数，
/// e0325h T2b 同法；此后 refresh 的 scroll_fill 走 (true,true) 稳态支）＋
/// 三矩形读数 `（ChatTextArea, inc px, dec px）`。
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
    // 行框布局标志位（+0x224）私有＝经 apply_def 同参重应用置位（引擎路径＝定义侧
    // setter 置位；assemble 已按真档施加同参值，此处幂等重挂只为重走布局趟）。
    chat.chat_area
        .apply_def(&crate::glue::textarea::TextAreaDef {
            scrollbar_name: Some("ChatScrollBar".to_owned()),
            scrollbar_subframe: Some(crate::glue::textarea::ScrollBarSubDef {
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
    // 帧更新矩形＝`ta_rect_ui` 同式（chat_area 私有，测试内联同式）：
    // `[-c3/sy, c0/sx, -c1/sy, c2/sx]`；断行段源＝按 '\n' 直切（状态机行数载体，
    // markup 断行体归 rows 域单源）。
    let rect_ui = [-ta[3] / ui.y, ta[0] / ui.x, -ta[1] / ui.y, ta[2] / ui.x];
    chat.chat_area.frame_update(Some(rect_ui), &mut |cache, _| {
        cache
            .split('\n')
            .map(|line| crate::glue::textarea::RowSegment {
                bytes: line.to_owned(),
                lead: None,
            })
            .collect()
    });
    assert!(
        chat.chat_area.scrollbar.visible,
        "溢出支置显示（12 行 > 行框 8）"
    );
    // 位域中段（滚到底支 gate=1 落位 0＝底/最新；测试需 ±step 双向可读——位值域
    // [0,4]，上限＝行串数−行框数=12−8）。
    chat.chat_area.scrollbar.pos = 2.0;
    let btns = crate::menuflow::lan::chat_area::chat_scrollbar_button_rects_px(
        &chat.chat_area,
        &slot.tree,
        ta,
        ui,
    );
    let px = |kind| {
        let r = btns
            .iter()
            .find(|(k, _)| *k == kind)
            .map(|(_, r)| *r)
            .unwrap_or_else(|| panic!("{kind:?} 布点在场"));
        assert!(r[2] > r[0] && r[3] > r[1], "{kind:?} 矩形非退化 {r:?}");
        r
    };
    let inc = px(ScrollBarPartKind::IncButton);
    let dec = px(ScrollBarPartKind::DecButton);
    (ta, inc, dec)
}

fn center(r: [f32; 4]) -> (i32, i32) {
    (((r[0] + r[2]) * 0.5) as i32, ((r[1] + r[3]) * 0.5) as i32)
}

fn pos(menu: &MenuRuntime) -> f32 {
    menu.lan_chatroom
        .as_ref()
        .expect("chat")
        .chat_area
        .scrollbar
        .pos
}

fn armed(menu: &MenuRuntime) -> bool {
    menu.lan_chatroom
        .as_ref()
        .expect("chat")
        .chat_area
        .scrollbar
        .armed
}

#[test]
fn w1_press_phase_steps_slot3_and_hold_repeats() {
    let Some(mut menu) = setup_screen11() else {
        return;
    };
    let (_ta, inc, dec) = overflow_state(&mut menu);

    // W1 按下即触发（域B bit1）：inc 中心命中→slot3 token 0x40110064→+step＋武装
    // ＋按下部件登记（状态基 pos=2.0/上限=4.0，见 overflow_state）。
    let (cx, cy) = center(inc);
    feed_button(&mut menu, InputOrigin::Host, 1, true, cx, cy);
    {
        let chat = menu.lan_chatroom.as_ref().unwrap();
        assert!(
            (pos(&menu) - 3.0).abs() < 1e-9,
            "inc 按下＝pos 2→3（单击恰一步）"
        );
        assert!(armed(&menu), "slot3 token 臂武装（FUN_6f0abd00）");
        assert_eq!(
            chat.chat_scrollbar_pressed,
            Some(ScrollBarPartKind::IncButton),
            "相位域 owner 登记（释放撤武装/重复方向判）"
        );
    }

    // W2 按住自动重复（slot11 泵 FUN_6f0abb20）：0.125f 门限——首帧 dt=0 不步进，
    // 0.13s 过门重发一步（方向判 inc 按住→+step）。
    menu.pump_case_timers(10.0);
    assert!((pos(&menu) - 3.0).abs() < 1e-9, "首帧 dt=0 早退");
    menu.pump_case_timers(10.13);
    assert!(
        (pos(&menu) - 4.0).abs() < 1e-9,
        "0.125f 过门重发一步（累计余数留存）"
    );
    assert!(armed(&menu), "重复过门不清武装");

    // 释放＝槽 15 通知（域B bit2）：捕获语义下释放位置不回测（(0,0) 远离布点）——
    // token 0x40110066→撤武装，通知支不步进。
    feed_button(&mut menu, InputOrigin::Host, 1, false, 0, 0);
    assert!(!armed(&menu), "释放通知撤武装（FUN_6f0ab860）");
    assert!(
        (pos(&menu) - 4.0).abs() < 1e-9,
        "通知支零步进（撤武装≠±step）"
    );
    assert_eq!(
        menu.lan_chatroom.as_ref().unwrap().chat_scrollbar_pressed,
        None,
        "登记随释放清"
    );

    // dec 对称：按下即 −step＋武装。
    let (dx, dy) = center(dec);
    feed_button(&mut menu, InputOrigin::Host, 1, true, dx, dy);
    assert!((pos(&menu) - 3.0).abs() < 1e-9, "dec 按下＝pos 4→3");
    assert!(armed(&menu), "dec 按下同样武装");
    // 按住 dec 时重复方向判＝−step（域A bit2 只在钮 A/inc——时间基连续取 10.26，
    // dt=0.13 过门一步；若方向误 +step 会落 4.0 上限）。
    menu.pump_case_timers(10.26);
    assert!((pos(&menu) - 2.0).abs() < 1e-9, "dec 按住重复＝−step 方向");
}

#[test]
fn w3_wheel_routes_to_chat_area_both_directions() {
    let Some(mut menu) = setup_screen11() else {
        return;
    };
    overflow_state(&mut menu);
    // E-0322④ delta>0＝上滚（≥0 臂→+step）；delta<0＝下滚（−step）。聊天 step=1.0
    // ⇒ 一步一行（增补六㉑ I16 直写站）。
    feed_wheel(&mut menu, 0, 1);
    assert!((pos(&menu) - 3.0).abs() < 1e-9, "wheel delta>0＝+step 上滚");
    feed_wheel(&mut menu, 0, -1);
    assert!((pos(&menu) - 2.0).abs() < 1e-9, "wheel delta<0＝−step 下滚");
}

#[test]
fn w1_press_outside_buttons_not_consumed_by_scrollbar() {
    let Some(mut menu) = setup_screen11() else {
        return;
    };
    let (ta, _inc, _dec) = overflow_state(&mut menu);
    // 文本区中心（不在布点带）：滚动条相位臂不消费——登记保持空、位不变。
    let (cx, cy) = center(ta);
    feed_button(&mut menu, InputOrigin::Host, 1, true, cx, cy);
    let chat = menu.lan_chatroom.as_ref().unwrap();
    assert_eq!(chat.chat_scrollbar_pressed, None, "非布点＝无登记");
    assert!((pos(&menu) - 2.0).abs() < 1e-9, "非布点＝零步进");
    assert!(!armed(&menu), "非布点＝不武装");
}

#[test]
fn focus_lost_cancels_armed_press() {
    let Some(mut menu) = setup_screen11() else {
        return;
    };
    let (_ta, inc, _dec) = overflow_state(&mut menu);
    let (cx, cy) = center(inc);
    feed_button(&mut menu, InputOrigin::Host, 1, true, cx, cy);
    assert!(armed(&menu));
    // E-0174 WM_ACTIVATE→掩码清：撤防＝登记清＋撤武装停泵（armed=0）。
    feed_focus_lost(&mut menu);
    assert!(!armed(&menu), "焦点丢失撤武装");
    assert_eq!(
        menu.lan_chatroom.as_ref().unwrap().chat_scrollbar_pressed,
        None,
        "登记清"
    );
}
