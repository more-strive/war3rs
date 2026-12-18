//! 鼠标面·DialogWar3 宿主（`menuflow::mouse::dialog`，2026-12-11 自 `mouse.rs` 外移）：
//! E-0246 显示/关闭/模态面接入、E-0272 回投闭环、弹窗键关闭与载荷关闭。

use super::*;

// ─────────────────────────
// DialogWar3 宿主（E-0246 显示/关闭/模态面接入；E-0272 回投闭环消费刀）
// ─────────────────────────

/// 弹窗在场（屏输入死=[0x5f] 屏隐藏模型——E-0246 显示序恒隐当前屏，鼠标
/// 门死；**键面例外**=弹窗键处理器 FUN_6f297630 的 ESC/回车双门〔见
/// `runtime::feed_face`〕；模态谓词 `is_modal`=mode3 特化，此处用可见位=
/// 更宽承载，注记如实）。
pub(crate) fn dialog_blocks(m: &MenuRuntime) -> bool {
    m.rt.mgr
        .war3_dialog
        .as_ref()
        .is_some_and(|f| f.is_visible())
}

/// 显示（`show_war3_dialog` 宿主序：可见门/重复显示拒→屏隐藏→落档）。
/// `callback`=显示期钉定的回投目标屏（E-0272 刀二销案：callback（=屏对象）
/// vt+0xc=屏槽3 直达——关闭回投投给该屏，非「关闭时当前屏」）。
/// 首批屏 case 无 DialogChain 站点=菜单相位零自然触发——机制接入+测试
/// 驱动（站点接线归扩屏刀）。
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn show_war3_dialog(
    m: &mut MenuRuntime,
    mode: u8,
    text: &str,
    kind: u32,
    callback: Option<u8>,
) {
    if !m.rt.mgr.show_war3_dialog(mode, text, kind, callback, 0.0) {
        println!(
            "DIALOG-SHOW-REJECTED mode={mode} reason=singleton-absent-or-visible (E-0246 可见门)"
        );
        return;
    }
    println!(
        "DIALOG-SHOWN mode={} kind={} callback={:?} screen_hidden=true (FUN_6f29e8f0 宿主序)",
        mode & 3,
        if callback.is_some() { kind } else { 0 },
        callback
    );
    m.refresh();
}

/// DialogWar3 弹窗按钮左键命中（E-0246 批 e 事实③点击分发热路径——
/// MENU-BTNCLICK-W 消费刀改写：原「键路近似」〔OK/Yes→0x201、No→0x200 经
/// `popup_key_close`〕按批 e slot3 定谳改直挂分发）。
///
/// 原版链：装配期三钮事件号 0 直挂宿主（批 e 事实①）→ 点击产生
/// {event+8=0, event+0xc=被点钮帧指针} 事件 → slot3 帧比较体 0x6f296580
/// 门链（事件码 0＋[+0xb0]&3==0 可见）→ 逐钮 close(kind {OK=0/No=2/Yes=1},
/// flag=1)——**体内 E8 恰 3 站全→close＝无点击音站**（键路 slot21 才有
/// FUN_6f33b500），payload=kind 常量而非键路 `[+0x180]/[+0x184]` 延迟切屏域。
///
/// 命中测试按渲染矩形（`DialogButton*`/`*Backdrop` 视觉同域——注册面只挂
/// 三钮帧，backdrop 命中投影到所属注册钮帧指针＝event+0xc 模型承载，注记
/// 如实）；未命中按钮保持模态阻断（三支全不中=xor eax,eax 失败支）。
pub(super) fn try_click_war3_dialog(m: &mut MenuRuntime, x: f32, y: f32) -> bool {
    let mode = match m.rt.mgr.war3_dialog.as_ref().and_then(|d| d.mode()) {
        Some(mode) => mode,
        None => return false,
    };
    let (Some(tree), Some(root)) = (m.dialog_tree.as_ref(), m.dialog_root) else {
        return false;
    };
    let ui_scale = m.ui_scale_xy();
    let Some((dialog_rect, origin_px)) =
        super::super::runtime::dialog::bounds(tree, m.host, ui_scale)
    else {
        return false;
    };
    let (x, y) = (x - origin_px[0], y - origin_px[1]);
    let [ok_vis, yes_vis, no_vis] = crate::glue::popupface::dialog_button_visibility(mode);
    let dlg_ov = crate::render::WidgetRenderOverlay::adaptive(None);
    let rects = crate::render::frameui::layout_px_rects_with_widgets_xy(
        &m.rt.mgr.arena,
        tree,
        root,
        dialog_rect,
        ui_scale,
        &dlg_ov,
    );
    // 命中域→注册钮帧指针（event+0xc 承载；批 e 事实①绑定槽 2/3/4）。
    let mut hit_frame: Option<crate::fdf::cframe::FrameId> = None;
    for (fid, r) in rects.into_iter().rev() {
        if x < r[0] || x > r[2] || y < r[1] || y > r[3] {
            continue;
        }
        match m.rt.mgr.arena.body(fid).fdf_name.as_deref() {
            Some("DialogButtonOK" | "DialogButtonOKBackdrop") if ok_vis => {
                hit_frame = m.rt.mgr.war3_dialog.as_ref().and_then(|d| d.field(2));
                break;
            }
            Some("DialogButtonYes" | "DialogButtonYesBackdrop") if yes_vis => {
                hit_frame = m.rt.mgr.war3_dialog.as_ref().and_then(|d| d.field(3));
                break;
            }
            Some("DialogButtonNo" | "DialogButtonNoBackdrop") if no_vis => {
                hit_frame = m.rt.mgr.war3_dialog.as_ref().and_then(|d| d.field(4));
                break;
            }
            _ => {}
        }
    }
    let Some(btn) = hit_frame else {
        return false;
    };
    let face = m.rt.mgr.war3_dialog.as_ref().expect("可见门已过");
    // slot3 门链+三支（批 e 事实③字节级复译）：事件号 0（装配注册闭环）＋
    // 可见态读数（+0xb0&3 模型承载=face.is_visible——dispatch 入口仅可见态
    // 到达〔dialog_blocks 已门〕，读数=0）。
    let b0_and_3 = if face.is_visible() { 0 } else { 3 };
    let Some(kind) =
        face.button_click_kind(crate::dialog::assembly::BUTTON_EVENT_NO, btn, b0_and_3)
    else {
        return false;
    };
    println!(
        "POPUP-CLICK mode={mode} at=({x:.1},{y:.1}) frame={btn:?} → close(kind={kind},1) (E-0246 批 e 事实③ slot3 分发——无点击音站)"
    );
    super::super::mouse::close_war3_dialog(m, kind, 1);
    true
}

/// 弹窗键路（FUN_6f297630 字节级复译——E-0272 事实③+刀三；「无参关闭」
/// 为 cdecl 渲染伪影，前序字节 ECX/EDX 实参已钉）：
/// `event+0x10==0x201(回车)` → 点击音 FUN_6f33b500+`close(ECX=[宿主+0x180],1)`；
/// `==0x200(ESC)` → 点击音+`close(ECX=[宿主+0x184],1)`。
///
/// payload=宿主延迟切屏域读数（当前屏 delayed 域；域缺省=0 承载——ctor
/// 清零在案族 E-0167④；**宿主类与 +0x184 归属未钉=E-0272 沿留**，注记
/// 如实）。返回 false=非弹窗键（调用方维持 DIALOG-BLOCK）。
pub(crate) fn popup_key_close(m: &mut MenuRuntime, engine_key: u32) -> bool {
    let payload = |field: u32| -> u32 {
        m.rt.mgr
            .current
            .and_then(|cur| m.rt.mgr.screen(cur))
            .and_then(|s| s.delayed_value(field))
            .unwrap_or(0)
    };
    match engine_key {
        0x201 => {
            // 回车：点击音+close([宿主+0x180],1)。
            m.rt.log.push(crate::glue::evtrt::ActionEvent::AudioCall {
                va: crate::glue::cases::FN_CLICK_SOUND,
                arg: 0,
            });
            println!("POPUP-KEY key=0x201(Enter) click_sound=FUN_6f33b500 (E-0272 事实③)");
            super::super::mouse::close_war3_dialog(m, payload(0x180), 1);
            true
        }
        0x200 => {
            // ESC：点击音+close([宿主+0x184],1)。
            m.rt.log.push(crate::glue::evtrt::ActionEvent::AudioCall {
                va: crate::glue::cases::FN_CLICK_SOUND,
                arg: 0,
            });
            println!("POPUP-KEY key=0x200(ESC) click_sound=FUN_6f33b500 (E-0272 事实③)");
            super::super::mouse::close_war3_dialog(m, payload(0x184), 1);
            true
        }
        _ => false,
    }
}

/// 关闭（`close_war3_dialog` 宿主序：face.close→屏恢复〔先于回投〕→落档
/// →**回投直达 callback 屏槽3**——E-0272 刀二未决②销案：staging 即事件
/// 对象、callback vt+0xc=屏槽3；槽3 `switch(*(event+8))`（FUN_6f2d22f0/
/// FUN_6f296850 直证）⇒ **case=显示期 [0x5d] 令牌**、关闭位 ECX=staging+0x10
/// 门控载荷）。
///
/// `payload`=关闭位 ECX（E-0272 刀三值域：三钮常量 {0,1,2}/延迟切屏域
/// 透传 `[+0x180]`/`[+0x184]`/通用 0——键路见 `runtime::feed_face` 弹窗分支）。
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn close_war3_dialog(m: &mut MenuRuntime, payload: u32, flag: u32) {
    let mark = m.batch_mark();
    let (replay, callback) = m.rt.mgr.close_war3_dialog(payload, flag);
    match (replay, callback) {
        (Some(ev), Some(screen)) => {
            println!(
                "DIALOG-CLOSED kind={} payload={:#x} replayed=true event_key={:#x} (staging 回投)",
                ev.kind, ev.payload, ev.event_key
            );
            // 回投直达 callback 屏槽3（单一 dispatch 面——fire_control 同源；
            // 屏恢复已在宿主序先行，回投内切屏不被陈旧宿主覆写）。
            m.rt.dispatch_case(screen, ev.kind, ev.payload);
            println!(
                "DIALOG-REPLAYED screen={} case={:#x} payload={:#x} (callback vt+0xc=屏槽3 直达——E-0272 刀二销案)"
                , screen, ev.kind, ev.payload
            );
            // 回投内产生的延迟写边沿走批尾泵（consume_click 同形；batch 屏=
            // callback 屏，pump 内部以回投后 current 为准）。
            m.pump_batch(Some(screen), mark);
        }
        (replay, callback) => {
            let kind = replay.as_ref().map_or(0, |e| e.kind);
            println!(
                "DIALOG-CLOSED kind={kind} payload={payload:#x} replayed=false callback={callback:?} (无 callback 或 flag=0——零业务事件，如实)"
            );
            let _ = mark;
        }
    }
    m.refresh();
}
