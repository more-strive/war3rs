//! menuflow 鼠标面（自 game_client/menu_mouse.rs 随迁，ev-menu-mouse 刀已验证面）。
//!
//! 消费链（纯消费零新 REA job）：
//! 归一化输入（E-0174 `NormalizedInput`）→ `game_input::route::InputRouter`
//! 页面相位边沿链（press→release→click 同钮链/拒绝面）→
//! `apply_page_mouse_click`（E-0244×E-0174×E-0222 消费闭环：布局候选→
//! topmost→`menu_button_click`→fire 0x40090064→槽55→屏槽3）→ runtime
//! `pump_batch`（延迟写→切屏/退出链/偏好落盘）→ [`MenuRuntime::refresh`]。
//!
//! **候选域=工程承载声明**（E-0244 hitwalk 定谳）：运行期子命中区表
//! （0x18 步长 +0xc/+0x14）为运行期构建面、FDF 域无、构建写方未证 ⇒
//! 本面候选=布局求值矩形∧槽55 已注册控件（`apply_page_mouse_click` 库面
//! 同准入规则，本模块诊断同规则复算——不宣称等于原版命中表）。

use crate::fdf::cframe::{FrameArena, FrameId};
use crate::fdf::tree::FrameTree;
use crate::game_input::route::{
    apply_page_mouse_click, RouteContext, RouteRecord, RouteReject, Routed, NOTE_MOUSE_MASK_SHAPE,
};
use crate::game_input::source::{InputOrigin, NormalizedInput};
use crate::glue::mousehit::{self, HitCandidate};
use crate::input_ring::RingEntry;
use crate::render::layout_px_rects_xy;

use super::runtime::{MenuRuntime, MENU_ACTIVATE_GATE};

#[cfg(test)]
mod resolution_tests;

#[cfg(test)]
mod chat_focus_tests;
#[cfg(test)]
mod focus2_tests;
#[cfg(test)]
mod focus3_tests;
#[cfg(test)]
mod focus4_tests;
#[cfg(test)]
mod focus4b_tests;
#[cfg(test)]
mod focus5_tests;
#[cfg(test)]
mod scrollbar_input_tests;

// ─────────────────────────
// 输入喂入（归一化→路由→消费；窗口化/headless 共用单路径）
// ─────────────────────────

/// 鼠标键喂入（掩码域：1=左/2=中/4=右/8=X1/0x10=X2——`mouse_button_gate`
/// 单一源产出，本面不重译）。路由后做光标显隐对齐（E-0315 C5 光标面：屏 11 焦点
/// 变化集中在 `ChatEditBox` 命中接受支——E-0244④＋增补七事实㉓ 舞步承载，文本区/
/// 滚动条钮按下＝改派路（查得→`FUN_6f09cca0(查得,…)` 移交／查不得→ret 0 自拒＝
/// 零焦点写；E-0325 增补九事实㉞＝查得帧＝焦点环链上从起点沿链步进的第一个
/// `(+0xb0)&3==0` 帧〔Tab 序号环序〕，查得与否＝TABFOCUSNODE 环展布沿留〔沿留
/// 2/4〕）产品承载＝不清焦〔按查不得臂对合保留，MENU-FOCUS4-W R181 机制精化〕，
/// CHATFOCUS-W R174 勘正；屏 3/4 按下焦点面＝本窗
/// MENU-FOCUS2-W R177 消费（空白处零焦点写＋`consume_click` 注册控件命中支承载，
/// E-0325 增补六事实㉓ 域B bit7 置位站普查恰三类＝屏类无关静态链）；屏 8 按下
/// 焦点面＝MENU-FOCUS3-W R178 同形推广（`LanJoinState::handle_mouse_press_xy`
/// 非命中支零焦点写＋`consume_click` 屏 8 四钮支）；原版光标帧
/// 隐/显即标脏重绘，故在此单点补齐）。
pub(crate) fn feed_button(
    m: &mut MenuRuntime,
    origin: InputOrigin,
    mask: u32,
    pressed: bool,
    x: i32,
    y: i32,
) {
    feed_button_routed(m, origin, mask, pressed, x, y);
    m.sync_caret_visual();
}

fn feed_button_routed(
    m: &mut MenuRuntime,
    origin: InputOrigin,
    mask: u32,
    pressed: bool,
    x: i32,
    y: i32,
) {
    // E-0244④：ChatEditBox 已在槽 14 消费按下并获焦，槽 15 抬起归同钮链。
    if m.rt.mgr.current == Some(11)
        && !pressed
        && mask == 1
        && m.lan_chatroom
            .as_mut()
            .is_some_and(|chat| chat.consume_chat_editbox_release())
    {
        println!("CHAT-EDIT-RELEASE screen=11 point=({x},{y})");
        return;
    }
    // E-0325 增补六事实⑰（MENU-INPUT-W W1，R169）：`ChatScrollBar` 增/减钮释放＝
    // 槽 15 通知（域B bit2→fire 0x40090065→token 0x40110066→slot3 撤武装）；捕获
    // 语义＝释放路由回按下目标（E-0244 三级链 capture 首位）——位置不回测。
    if m.rt.mgr.current == Some(11)
        && !pressed
        && mask == 1
        && m.lan_chatroom
            .as_mut()
            .is_some_and(|chat| chat.consume_chat_scrollbar_release())
    {
        println!("CHAT-SCROLL-RELEASE screen=11 point=({x},{y}) (0x40110066→撤武装)");
        return;
    }
    if dialog_blocks(m) {
        if pressed && mask == 1 && try_click_war3_dialog(m, x as f32, y as f32) {
            return;
        }
        println!(
            "DIALOG-BLOCK input=mouse mask={mask:#x} pressed={pressed} (E-0246 [0x5f] 屏隐藏模型——屏输入死)"
        );
        return;
    }
    // E-0315 C2–C5：Options 屏（屏 3）表单控件交互前置消费（滑条拖拽/复选翻转/下拉展开与选定/
    // 输入框获焦/确认弹窗 OK·Cancel 命中）；未命中时落回常规按钮（Tab/OK/Cancel）点击链。
    if m.rt.mgr.current == Some(3) && mask == 1 {
        if pressed {
            let now = m.rt.timer_clock_secs;
            let host = m.host;
            let ui_scale = m.ui_scale_xy();
            let confirm_hit =
                (|| -> Option<Option<super::options_widgets::OptionsWidgetEffect>> {
                    let ow = m.options_widgets.as_mut()?;
                    if !ow.confirm.open {
                        return None;
                    }
                    ow.consume_resolution_release();
                    let (ctree, croot) = (ow.confirm_tree.as_ref()?, ow.confirm_root?);
                    let overlay =
                        crate::render::WidgetRenderOverlay::adaptive(ow.text_measurer.map(|h| h.0));
                    let crects = crate::render::layout_px_rects_with_widgets_xy(
                        &m.rt.mgr.arena,
                        ctree,
                        croot,
                        host,
                        ui_scale,
                        &overlay,
                    );
                    let (fx, fy) = (x as f32, y as f32);
                    for (fid, r) in crects.into_iter().rev() {
                        if fx >= r[0] && fx <= r[2] && fy >= r[1] && fy <= r[3] {
                            match m.rt.mgr.arena.body(fid).fdf_name.as_deref() {
                                Some("ConfirmOKButton") => return Some(ow.confirm_resolution_ok()),
                                Some("ConfirmCancelButton") => {
                                    return Some(ow.confirm_resolution_cancel())
                                }
                                _ => {}
                            }
                        }
                    }
                    Some(None)
                })();
            if let Some(eff_opt) = confirm_hit {
                if let Some(eff) = eff_opt {
                    m.apply_options_widget_effects(vec![eff]);
                }
                return;
            }
            let press_effects = {
                let slot = m.slots.get(3).and_then(|s| s.as_ref());
                match (slot, m.options_widgets.as_mut()) {
                    (Some(slot), Some(ow)) => ow.route_mouse_press_xy(
                        &m.rt.mgr.arena,
                        &slot.tree,
                        slot.root,
                        host,
                        ui_scale,
                        x as f32,
                        y as f32,
                        now,
                    ),
                    _ => None,
                }
            };
            if let Some(effects) = press_effects {
                m.apply_options_widget_effects(effects);
                return;
            }
        } else {
            let ui_scale = m.ui_scale_xy();
            let slot = m.slots.get(3).and_then(|s| s.as_ref());
            if let (Some(slot), Some(ow)) = (slot, m.options_widgets.as_mut()) {
                if let Some(effects) = ow.handle_resolution_release(
                    &m.rt.mgr.arena,
                    &slot.tree,
                    slot.root,
                    m.host,
                    ui_scale,
                    x as f32,
                    y as f32,
                ) {
                    m.apply_options_widget_effects(effects);
                    return;
                }
                if ow.handle_mouse_release() {
                    return;
                }
            }
        }
    }
    // E-0317/E-0320/E-0323：单人文件列表屏（5/6/13/14）与局域网四屏（8 LMJoin / 9 LMCreate / 10 LMLoad / 11 GameChatroom）
    // 专属交互控件优先命中（编辑框聚焦、速度滑条、高级选项复选框、房间/地图/存档列表、聊天室槽位）。
    if !m.dialog_visible() {
        match m.rt.mgr.current {
            Some(8) if pressed && mask == 1 => {
                let host = m.host;
                let ui_scale = m.ui_scale_xy();
                let handled = {
                    let slot = m.slots.get(8).and_then(|s| s.as_ref());
                    match (slot, m.lan_join.as_mut()) {
                        (Some(slot), Some(lj)) => lj.handle_mouse_press_xy(
                            &m.rt.mgr.arena,
                            &slot.tree,
                            slot.root,
                            host,
                            ui_scale,
                            x as f32,
                            y as f32,
                        ),
                        _ => false,
                    }
                };
                if handled {
                    m.refresh();
                    return;
                }
            }
            Some(9) if mask == 1 => {
                if pressed {
                    let host = m.host;
                    let ui_scale = m.ui_scale_xy();
                    let extras_handled = {
                        let slot = m.slots.get(9).and_then(|s| s.as_ref());
                        match (
                            slot,
                            m.lan_create_extras.as_mut(),
                            m.lm_create_list.as_mut(),
                        ) {
                            (Some(slot), Some(ex), Some(ml)) => {
                                let adv_visible = ml.panel_mode
                                    == crate::glue::teamsetup::SkirmishPanelMode::AdvancedOptions;
                                ex.handle_mouse_press_xy(
                                    &m.rt.mgr.arena,
                                    &slot.tree,
                                    slot.root,
                                    host,
                                    ui_scale,
                                    x as f32,
                                    y as f32,
                                    adv_visible,
                                    &mut ml.adv_options,
                                )
                            }
                            _ => false,
                        }
                    };
                    if extras_handled {
                        m.refresh();
                        return;
                    }
                } else if m
                    .lan_create_extras
                    .as_mut()
                    .is_some_and(|ex| ex.handle_mouse_release())
                {
                    return;
                }
            }
            Some(11) if pressed && mask == 1 => {
                let host = m.host;
                let ui_scale = m.ui_scale_xy();
                let (handled, mutation) = {
                    let slot = m.slots.get(11).and_then(|s| s.as_ref());
                    match (slot, m.lan_chatroom.as_mut()) {
                        (Some(slot), Some(chat)) => chat.handle_mouse_press_ex_xy(
                            &m.rt.mgr.arena,
                            &slot.tree,
                            slot.root,
                            host,
                            ui_scale,
                            x as f32,
                            y as f32,
                        ),
                        _ => (false, None),
                    }
                };
                if let Some(mut_kind) = mutation {
                    let multi = m.lan_chatroom.as_ref().is_some_and(|c| c.multiplayer);
                    if multi {
                        match mut_kind {
                            super::lan::teamsetup_ui::SlotMutation::HostChanged => {
                                if let Some(slots) =
                                    m.lan_chatroom.as_ref().map(|c| c.slots.clone())
                                {
                                    m.lan_net.host_sync_slots(&slots);
                                }
                            }
                            super::lan::teamsetup_ui::SlotMutation::ClientRequest {
                                flag,
                                value,
                            } => {
                                m.lan_net.client_request_slot_change(flag, value);
                            }
                            super::lan::teamsetup_ui::SlotMutation::VisualOnly => {}
                        }
                    }
                }
                if handled {
                    m.refresh();
                    return;
                }
            }
            // 屏 4 `NewProfileEditBox`（E-0166 事实② 槽 55 三站；E-0315 事实⑤ `CEditBox`
            // 焦点面；焦点舞步形 MENU-FOCUS2-W＝E-0244④＋E-0325 增补六事实㉓）：命中＝
            // 槽14 覆写接受支获焦＋光标置尾并吃下本次按下；未命中＝零焦点写（空白处
            // 屏根按下无舞步＝焦点保持）后落回常规按钮链（Add/Delete 钮点击照常分派
            // case 7/8；按钮/列表行命中的焦点移交由 `consume_click` 屏 4 支承载——
            // 相位近似注记见彼处）。
            Some(4) if pressed && mask == 1 => {
                let host = m.host;
                let ui_scale = m.ui_scale_xy();
                #[cfg(feature = "fontraster")]
                let overlay = crate::render::WidgetRenderOverlay::adaptive(
                    m.text_measurer.as_ref().map(|mm| mm.handle().0),
                );
                #[cfg(not(feature = "fontraster"))]
                let overlay = crate::render::WidgetRenderOverlay::adaptive(None);
                let handled = {
                    let slot = m.slots.get(4).and_then(|s| s.as_ref());
                    match (slot, m.sp_profile.as_mut()) {
                        (Some(slot), Some(pb)) => super::sp_profile::editbox_rect_px_xy(
                            &m.rt.mgr.arena,
                            &slot.tree,
                            slot.root,
                            host,
                            ui_scale,
                            &overlay,
                        )
                        .is_some_and(|r| pb.handle_press_at(r, x as f32, y as f32)),
                        _ => false,
                    }
                };
                if handled {
                    m.refresh();
                    return;
                }
            }
            _ => {}
        }
    }
    if let Some(cur @ (5 | 6 | 9 | 10 | 13 | 14)) = m.rt.mgr.current {
        if !m.dialog_visible() && pressed && mask == 1 {
            let host = m.host;
            let ui_scale = m.ui_scale_xy();
            let now_ms = (m.rt.timer_clock_secs.max(0.0) * 1000.0) as u32;
            let outcome = {
                let slot = m.slots.get(cur as usize).and_then(|s| s.as_ref());
                let ml = match cur {
                    5 => m.map_list.as_mut(),
                    6 => m.custom_campaign_list.as_mut(),
                    9 => m.lm_create_list.as_mut(),
                    10 => m.lm_load_list.as_mut(),
                    13 => m.view_replay_list.as_mut(),
                    14 => m.load_saved_list.as_mut(),
                    _ => None,
                };
                match (slot, ml) {
                    (Some(slot), Some(ml)) => ml.handle_click_xy(
                        &m.rt.mgr.arena,
                        &slot.tree,
                        slot.root,
                        host,
                        ui_scale,
                        x as f32,
                        y as f32,
                        now_ms,
                        &mut m.rt.prefs,
                    ),
                    _ => super::maplist::SkirmishMapClickOutcome::NotHandled,
                }
            };
            match outcome {
                super::maplist::SkirmishMapClickOutcome::NotHandled => {}
                super::maplist::SkirmishMapClickOutcome::Consumed => {
                    m.refresh();
                    return;
                }
                super::maplist::SkirmishMapClickOutcome::PlayFile => {
                    m.trigger_file_list_activate(cur);
                    return;
                }
            }
        }
    }
    let entry = RingEntry {
        origin,
        normalized: NormalizedInput::MouseButton {
            mask,
            pressed,
            x,
            y,
        },
    };
    let ctx = RouteContext::page_without_nav(MENU_ACTIVATE_GATE);
    let rec = m.router.route(entry, &ctx);
    match &rec.routed {
        Routed::PageMousePress { btn, x, y } => {
            println!("MOUSE-PRESS btn={btn} at=({x},{y})");
            m.tally.presses += 1;
            update_pressed(m, true, *x as f32, *y as f32);
        }
        Routed::PageMouseClick {
            btn,
            press,
            release,
        } => {
            println!(
                "MOUSE-CLICK-IN btn={btn} press=({},{}) release=({},{})",
                press.0, press.1, release.0, release.1
            );
            m.tally.clicks_in += 1;
            update_pressed(m, false, release.0 as f32, release.1 as f32);
            consume_click(m, &rec, *btn, *press, *release);
        }
        Routed::Rejected(RouteReject::MouseReleaseWithoutPress { btn }) => {
            println!(
                "MOUSE-REJECT btn={btn} reason=release-without-press (E-0174 同钮链断裂——E-0244 槽15 路由层前半)"
            );
            m.tally.rejected += 1;
        }
        Routed::Noted { note } if *note == NOTE_MOUSE_MASK_SHAPE => {
            println!("MOUSE-REJECT mask={mask:#x} reason=mask-shape (E-0174 掩码门后非单比特)");
            m.tally.rejected += 1;
        }
        _ => {}
    }
}

/// 移动喂入（E-0244 事实① case9：钳制到视口 ±1.0 → 坐标缓存
/// DAT_6fbb9e04/08 模型位；命中不在移动链——目标派生在点击链）。
pub(crate) fn feed_move(m: &mut MenuRuntime, absolute: bool, a: i32, b: i32, verbose: bool) {
    if !absolute {
        // Δ+回中形=引擎运行期读数域（E-0174 D7；winit 宿主恒绝对供给）。
        if verbose {
            println!("MOUSE-MOVE-SKIPPED reason=relative-mode (宿主构造器恒绝对；Δ 形=引擎读数域)");
        }
        return;
    }
    let (x, y) = mousehit::clamp_to_viewport(a as f32, b as f32, &m.viewport);
    m.cursor = Some((x, y));
    m.tally.moves += 1;
    if verbose {
        println!("MOUSE-MOVE raw=({a},{b}) clamped=({x:.3},{y:.3}) (case9 视口±1.0 钳制)");
    }
    if m.rt.mgr.current == Some(3) {
        let host = m.host;
        let ui_scale = m.ui_scale_xy();
        let move_effects = {
            let slot = m.slots.get(3).and_then(|s| s.as_ref());
            match (slot, m.options_widgets.as_mut()) {
                (Some(slot), Some(ow)) => ow.handle_mouse_move_xy(
                    &m.rt.mgr.arena,
                    &slot.tree,
                    slot.root,
                    host,
                    ui_scale,
                    x,
                    y,
                ),
                _ => None,
            }
        };
        if let Some(effects) = move_effects {
            m.apply_options_widget_effects(effects);
            return;
        }
    }
    if m.rt.mgr.current == Some(9) {
        let host = m.host;
        let ui_scale = m.ui_scale_xy();
        let moved = {
            let slot = m.slots.get(9).and_then(|s| s.as_ref());
            match (slot, m.lan_create_extras.as_mut()) {
                (Some(slot), Some(ex)) => ex.handle_mouse_move_xy(
                    &m.rt.mgr.arena,
                    &slot.tree,
                    slot.root,
                    host,
                    ui_scale,
                    x,
                ),
                _ => false,
            }
        };
        if moved {
            m.refresh();
            return;
        }
    }
    if m.rt.mgr.current == Some(11) {
        if m.lan_chatroom
            .as_mut()
            .is_some_and(|chat| chat.handle_mouse_move(x, y))
        {
            m.refresh();
            return;
        }
    }
    update_hover(m, x, y);
}

/// 悬停跟踪（E-0275⑤ 域A 0x10 输入面+E-0169 set/clear 原语族 MouseEnter/
/// Leave 位的工程承载）：光标→当前屏注册控件 topmost 命中；变更即打印
/// MOUSE-HOVER 行并 `refresh()`（+0x23c 脏标驱动的整屏重走承载——原版
/// 逐 HTEXTBLOCK 重建，粒度差异=工程注记）。命中域与点击链同一源
/// （registered_candidates∧布局矩形 topmost）。
fn update_hover(m: &mut MenuRuntime, x: f32, y: f32) {
    let cur = m.rt.mgr.current;
    let next: Option<(u8, crate::fdf::cframe::FrameId)> = (|| {
        let cur = cur?;
        let slot = m.slots.get(cur as usize)?.as_ref()?;
        let rects = layout_px_rects_xy(
            &m.rt.mgr.arena,
            &slot.tree,
            slot.root,
            m.host,
            m.ui_scale_xy(),
        );
        let cands = registered_candidates(m, cur, &rects);
        // 禁用控件不入悬停域（CControl 使能位门=E-0244 槽14 基座门 ∧
        // 域A(2) 高亮支——禁用态无 MouseEnter 输入）。
        topmost_at(&cands, x, y)
            .filter(|top| top.enabled)
            .map(|top| (cur, top.frame))
    })();
    if next == m.hover_frame {
        return;
    }
    match (m.hover_frame, next) {
        (Some((scr, f)), _) => println!(
            "MOUSE-HOVER-LEAVE screen={scr} frame={} (E-0169 MouseLeave=域A 0x10 清)",
            frame_label(&m.rt.mgr.arena, f)
        ),
        (None, Some((scr, f))) => println!(
            "MOUSE-HOVER-ENTER screen={scr} frame={} (E-0169 MouseEnter=域A 0x10 置——E-0275⑤ 悬停高亮输入)",
            frame_label(&m.rt.mgr.arena, f)
        ),
        (None, None) => {}
    }
    m.hover_frame = next;
    m.refresh();
}

/// 按压瞬态（E-0275⑤ 域A bit2）：press 时命中注册控件→置按压目标+刷新
/// （域B∧按下=按压高亮支——语料按钮 FontHighlightColor 白色按压闪现）；
/// release 清（consume_click 前清——点击分发自身的重走在 pump/refresh）。
fn update_pressed(m: &mut MenuRuntime, down: bool, x: f32, y: f32) {
    let cur = m.rt.mgr.current;
    let target: Option<(u8, crate::fdf::cframe::FrameId)> = (|| {
        let cur = cur?;
        let slot = m.slots.get(cur as usize)?.as_ref()?;
        let rects = layout_px_rects_xy(
            &m.rt.mgr.arena,
            &slot.tree,
            slot.root,
            m.host,
            m.ui_scale_xy(),
        );
        let cands = registered_candidates(m, cur, &rects);
        // 禁用控件不入按压高亮域（同悬停门）。
        topmost_at(&cands, x, y)
            .filter(|top| top.enabled)
            .map(|top| (cur, top.frame))
    })();
    let next = if down { target } else { None };
    if next == m.pressed_frame {
        return;
    }
    if let Some((scr, f)) = m.pressed_frame.or(next) {
        println!(
            "MOUSE-PRESS-STATE screen={scr} frame={} down={down} (E-0275⑤ 域A bit2——域B∧按压高亮支)",
            frame_label(&m.rt.mgr.arena, f)
        );
    }
    m.pressed_frame = next;
    m.refresh();
}

/// 滚轮喂入（E-0244 事实① case12=滚轮臂＋E-0322 C3：`CListBoxWar3::vt[3]` type=5 → `FUN_6f297b00`）：
/// 屏 5/6/13/14 路由至共享文件列表的反向滚动条状态机，屏 7 路由至 `campaign_rt`，消费后触发 `refresh()`。
pub(crate) fn feed_wheel(m: &mut MenuRuntime, x: i32, delta: i32) {
    m.tally.wheel += 1;
    let Some(cur) = m.rt.mgr.current else {
        println!("MOUSE-WHEEL at_x={x} delta={delta} noted-not-routed reason=no-current-screen");
        return;
    };
    let consumed = match cur {
        5 | 6 | 9 | 10 | 13 | 14 => {
            if let Some(slot) = m.slots[cur as usize].as_ref() {
                let root = slot.root;
                let host = m.host;
                let ui_scale = m.ui_scale_xy();
                let arena = &m.rt.mgr.arena;
                let tree = &slot.tree;
                let ml_opt = match cur {
                    5 => m.map_list.as_mut(),
                    6 => m.custom_campaign_list.as_mut(),
                    9 => m.lm_create_list.as_mut(),
                    10 => m.lm_load_list.as_mut(),
                    13 => m.view_replay_list.as_mut(),
                    14 => m.load_saved_list.as_mut(),
                    _ => None,
                };
                ml_opt
                    .is_some_and(|ml| ml.handle_wheel_xy(arena, tree, root, host, ui_scale, delta))
            } else {
                false
            }
        }
        7 => m
            .campaign_rt
            .as_mut()
            .is_some_and(|crt| crt.handle_wheel(delta)),
        11 => {
            // E-0244 事实①/E-0273 未决④/E-0277 滚动泵链全序（泵 case12
            // `FUN_6f05a0e0`→`FUN_6f05ae90` 投递）×E-0325 增补六事实⑲⑳（MENU-INPUT-W
            // W3，R169）：接收两路同臂——悬停文本区直达（事件号 0）与悬停滚动条
            // （经 0x4009006b 转发 token=0）汇合同一滚轮臂 `FUN_6f0b6000` 事件号 0 支
            // （`[事件+0x2c]` delta，E-0322④；<0 下滚／≥0 上滚，转录面 `wheel_scroll`）。
            // case12 坐标→sink 注册域＝E-0277 沿留；宿主通道无光标位（同列表
            // carrier）——屏级路由，屏 11 唯一滚动面＝ChatTextArea。
            m.lan_chatroom.as_mut().is_some_and(|chat| {
                chat.chat_area.wheel_scroll(delta);
                true
            })
        }
        _ => false,
    };
    if consumed {
        println!(
            "MOUSE-WHEEL screen={cur} at_x={x} delta={delta} consumed=true (E-0322④ CListBoxWar3::vt[19] FUN_6f297b00)"
        );
        m.refresh();
    } else {
        println!(
            "MOUSE-WHEEL screen={cur} at_x={x} delta={delta} consumed=false (scrollbar inactive or non-list screen)"
        );
    }
}

/// 焦点丢失喂入（E-0174 D7：WM_ACTIVATE→按钮掩码清——宿主侧边沿链复位；
/// per-control 按住位与掩码清的联动=运行期面沿留）。
pub(crate) fn feed_focus_lost(m: &mut MenuRuntime) {
    m.router = Default::default();
    if let Some(chat) = m.lan_chatroom.as_mut() {
        chat.cancel_chat_editbox_press();
        chat.cancel_chat_scrollbar_press();
    }
    println!(
        "FOCUS-MASK-CLEARED (E-0174 WM_ACTIVATE→button_mask=0；路由边沿链同步复位——工程承载注记)"
    );
}

// ─────────────────────────
// 点击消费（诊断行+产品化 dispatch 单源）
// ─────────────────────────

/// 点击消费：布局候选诊断（命中/错钮/拖出三态结构化行）→
/// `apply_page_mouse_click` 产品化分发（Some=fire+case 已分发；None=零
/// dispatch——分发只此一源）→ `pump_batch`（延迟写边沿→切屏/退出/落盘）。
/// 槽14 舞步焦点移交承载（E-0244④＋E-0325 增补六事实㉓＋增补十事实㊳ 接受
/// 闭环；MENU-FOCUS5-W R184＝R177/R178 blur 对合面加 accept 侧单点）：命中
/// 注册控件（槽55 注册域 topmost）＝焦点移交该控件——
/// - **三类外**（ctor 无域B bit7 置位站＝普查恰三类外）＝槽43 试接接受：
///   旧焦点槽44 失焦（各屏既落 blur 承载）＋按钮焦点槽写入
///   （`MenuRuntime::focus_frame`＝域A `+0x1d4|=2` 承载；可见效应＝槽66 纹理
///   状态重选＝沿留3 纹理槽位名不接线；通知 vt+0xf0→0x40090068 fire＝契约面，
///   观察者未登记）。
/// - **三类**（kind ∈ {SLIDER, SCROLLBAR, TEXTAREA}＝ctor 域B bit7 置位站族
///   `CSlider` 拇指+滑条／`CScrollBar` inc+dec／屏 11 ChatTextArea）＝改派路
///   承载维持各屏既落形：屏 3 Slider＝查得支对合（blur，落点域=环按钮＝R181
///   对合；落点帧身份=沿留→焦点槽不写）；屏 11 TEXTAREA/滚动条钮＝查不得臂
///   对合（零焦点写，R174 勘正维持；`feed_button_routed` 滚动条释放先截）。
fn dance_control_focus(m: &mut MenuRuntime, cur: u8, frame: crate::fdf::cframe::FrameId) {
    let kind = m.rt.mgr.arena.body(frame).fdf_kind.clone();
    let name = m.rt.mgr.arena.body(frame).fdf_name.clone();
    let defocused_class = matches!(
        kind.as_deref(),
        Some("SLIDER") | Some("SCROLLBAR") | Some("TEXTAREA")
    );
    // 旧焦点失焦面（各屏既落 blur 承载维持；屏 11 三类＝查不得臂对合零焦点写
    // ＝连 blur 也不写，R174 勘正维持）。
    match cur {
        3 => {
            if let Some(ow) = m.options_widgets.as_mut() {
                ow.blur_editbox_for_control_click();
            }
        }
        4 => {
            if let Some(pb) = m.sp_profile.as_mut() {
                pb.edit.set_focused(false);
            }
        }
        8 => {
            if let Some(lj) = m.lan_join.as_mut() {
                lj.player_name.set_focused(false);
            }
        }
        11 => {
            if defocused_class {
                return;
            }
            if let Some(c) = m.lan_chatroom.as_mut() {
                c.chat_input.set_focused(false);
            }
        }
        _ => return,
    }
    // 槽43 试接接受（三类外）：按钮焦点槽写入＝域A|=2 承载。
    if !defocused_class {
        if let Some(name) = name {
            m.focus_frame = Some((cur, name.clone()));
            println!(
                "FOCUS-ACCEPT screen={cur} frame={name} kind={kind:?} (槽43 试接接受＝域A|=2 承载；槽66 重选=沿留3 不接线)"
            );
        }
    }
}

fn consume_click(
    m: &mut MenuRuntime,
    rec: &RouteRecord,
    btn: u32,
    press: (i32, i32),
    release: (i32, i32),
) {
    let since = m.rt.log.len();
    let Some(cur) = m.rt.mgr.current else {
        return;
    };
    let Some(slot) = m.slots[cur as usize].as_ref() else {
        // 纯代码屏（Title 屏 0 等）：无布局面=无注册控件可承接。
        println!(
            "MOUSE-HIT-MISS screen={cur} press=({}, {}) reason=pure-code-screen (无注册控件——不以鼠标替代键面触发)",
            press.0, press.1
        );
        return;
    };
    // 布局矩形单一源（E-0222）：事件后即时求值（arena 变更零陈旧）。
    // **屏 4 例外**（E-0315 C1 求解器面；R124 定谳）：`SinglePlayerMenu.fdf` ProfilePanel
    // 的 `StandardTitleTextTemplate` 族无显式宽高 ⇒ 无自适应叠层时整条锚链未解，
    // `Add/Delete/SelectProfileButton` 三钮 RECT 缺表（只有锚在根帧的
    // `SelectProfileBackdrop` 幸存）⇒ 候选域必须与 `refresh()` 同一求解面
    // （`layout_px_rects_with_widgets`＋真测叠层），否则三钮永不可命中。
    let rects = if cur == 4 {
        #[cfg(feature = "fontraster")]
        let ov = crate::render::WidgetRenderOverlay::adaptive(
            m.text_measurer.as_ref().map(|mm| mm.handle().0),
        );
        #[cfg(not(feature = "fontraster"))]
        let ov = crate::render::WidgetRenderOverlay::adaptive(None);
        crate::render::frameui::layout_px_rects_with_widgets_xy(
            &m.rt.mgr.arena,
            &slot.tree,
            slot.root,
            m.host,
            m.ui_scale_xy(),
            &ov,
        )
    } else {
        layout_px_rects_xy(
            &m.rt.mgr.arena,
            &slot.tree,
            slot.root,
            m.host,
            m.ui_scale_xy(),
        )
    };
    let cands = registered_candidates(m, cur, &rects);
    let Some(top) = topmost_at(&cands, press.0 as f32, press.1 as f32) else {
        println!(
            "MOUSE-HIT-MISS screen={cur} press=({}, {}) reason=no-registered-control-at-point (候选域=槽55 注册控件∧布局矩形)",
            press.0, press.1
        );
        return;
    };
    // 预诊断（不重复分发）：接受钮集门（this+0x1e0 承载=左键 0b1——E-0244
    // 事实④；btn≥1 在 `menu_button_click` 槽14 门恒拒，先结构化短路）。
    // 先于钮集：控件使能门（CControl +0x1d4 bit0——禁用控件命中即无动作
    // 不下穿；E-0166 BN/Realm `enable=(FUN_6f029ab0()==0)`=E-0296 转录门）。
    if !top.enabled {
        println!(
            "MOUSE-CLICK-NONE screen={cur} btn={btn} frame={} reason=control-disabled (E-0166 enable=(FUN_6f029ab0()==0)——E-0296 BN 门转录)",
            frame_label(&m.rt.mgr.arena, top.frame)
        );
        return;
    }
    if btn != 0 {
        println!(
            "MOUSE-CLICK-NONE screen={cur} btn={btn} frame={} reason=button-not-accepted (槽14 接受钮集承载=0b1)",
            frame_label(&m.rt.mgr.arena, top.frame)
        );
        return;
    }
    // Options 直发控件点击前置语义（w37 判读收口）：复选先翻转控件态再
    // fire——handler 读新态应用（E-0289⑤ 选中/反选原语对×E-0244 点击链）。
    // 仅屏 3 直发编辑控件生效（OPTIONS_CLICK_CONTROLS 名表）；与通道入口
    // （`options_control_edit` case+值）双入口并存。
    if cur == 3 {
        let name = m.rt.mgr.arena.body(top.frame).fdf_name.clone();
        if let Some(name) = name.as_deref() {
            if let Some(case) = m.rt.options_control_click(name) {
                println!(
                    "OPTIONS-CLICK-TOGGLE name={name} case={case:#x} (控件点击前置——复选翻转/滑条原值)"
                );
            }
        }
        // 焦点舞步形按钮/列表行支（MENU-FOCUS2-W；E-0244④＋E-0325 增补六事实㉓；
        // accept 侧＝MENU-FOCUS5-W R184 增补十事实㊳ 按钮焦点面消费）：widget 层
        // 未命中落回本链的注册控件命中（Tab/OK/Cancel 钮、复选、滑条、下拉）＝
        // 焦点移交该控件——三类外＝槽43 试接接受（旧焦点槽44 失焦＋按钮焦点槽
        // 写入）；三类＝改派路承载维持（屏 3 Slider＝查得支对合 blur，落点帧身份
        // =沿留→焦点槽不写）。相位近似＝槽14 按下舞步以 click 配对承载（单响
        // 等价；press 坐标命中判定，drag-out 与原版按下即移交对合）；空白处（无
        // 注册控件命中＝HIT-MISS 提前返回）零焦点写，不在本支。
        dance_control_focus(m, cur, top.frame);
    } else if cur == 4 {
        // 焦点舞步形屏 4 支（MENU-FOCUS2-W；同上证据面）：Add/Delete/SelectProfileButton/
        // 档案列表行（CButtonFrame/CListBoxItem 族 ctor 无域B bit7 站＝E-0169④ 普查）
        // 命中＝槽14 舞步焦点移交→旧焦点槽44 失焦（`FUN_6f0b0260(0)` 光标隐）
        // ＋三类外槽43 接受（R184）。R174 沿留「屏 4 空白处点击焦点面」的按钮支
        // 承载＝本支；空白处零焦点写（`handle_press_at` 未命中支已改舞步形）。
        dance_control_focus(m, cur, top.frame);
    } else if cur == 8 {
        // 焦点舞步形屏 8 支（MENU-FOCUS3-W；同上证据面）：Create/Load/Join/Cancel
        // 四钮（CButtonFrame 族 ctor 无域B bit7 站＝E-0325 增补六事实㉓ 普查恰三类
        // 外）命中＝槽14 基座门舞步焦点移交→旧焦点槽44 失焦（`FUN_6f0b0260(0)`
        // 光标隐）＋槽43 接受（R184）。相位近似注记同屏 3/4；空白处零焦点写
        // （`LanJoinState::handle_mouse_press_xy` 非命中支已改舞步形＝HIT-MISS
        // 提前返回不在本支；GameListContainer 移交支在 lan 层先行消费，不落本
        // 链）。屏 8 case5＝「焦点音频（FUN_6f09cca0）」（E-0125 LM_JOIN_CASES）
        // ＝舞步函数屏侧旁证。
        dance_control_focus(m, cur, top.frame);
    } else if cur == 11 {
        // 焦点舞步形屏 11 支（MENU-FOCUS5-W R184 新承载；E-0244④＋增补六事实㉓
        // ＋增补十事实㊳）：主区按钮（StartGameButton/CancelButton 等，ctor 无域B
        // bit7 站＝三类外）命中＝槽14 舞步焦点移交→`ChatEditBox` 旧焦点槽44 失焦
        // ＋槽43 试接接受（按钮焦点槽写入）。三类（ChatTextArea 域B bit7 置位＝
        // slot55 站 `0x6f2bcea5-b0`；滚动条 inc/dec ctor `push 0x80` 站族）＝改派
        // 路＝查不得臂对合零焦点写（R174 勘正维持，chat_focus_tests T3/T5 钉）；
        // 增/减钮释放＝`consume_chat_scrollbar_release` 先截不在本链。TeamSetup
        // 子屏舞步＝lan 层既有窄承载维持（子屏域登记，R174 沿留注记原样）。
        dance_control_focus(m, cur, top.frame);
    }
    // 产品化分发面（E-0244×E-0174×E-0222 消费闭环——Some=已 dispatch）。
    let outcome = apply_page_mouse_click(&mut m.rt, rec, &rects, true);
    match outcome {
        Some(o) => {
            let case = o
                .case_dispatched
                .map(|c| format!("{c:#x}"))
                .unwrap_or_else(|| "-".into());
            println!(
                "MOUSE-CLICK-FIRED screen={} case={} btn={} name={} (fire 0x40090064→槽55→屏槽3)",
                o.screen,
                case,
                o.fire.button,
                frame_label(&m.rt.mgr.arena, o.fire.frame)
            );
            // 分发行（词汇面与键路径 CASE-DISPATCHED 同形——E-0102 case 账）。
            if let Some(c) = o.case_dispatched {
                println!(
                    "CASE-DISPATCHED screen={} case={c:#x} (mouse→fire→槽55)",
                    o.screen
                );
            }
            m.tally.fired += 1;
        }
        None => {
            // 到此只剩拖出/使能门两失败面（topmost 已证在册在点）。
            let reason = if mousehit::rect_contains(&top.rect, release.0 as f32, release.1 as f32) {
                "gate"
            } else {
                "drag-out"
            };
            println!(
                "MOUSE-CLICK-NONE screen={cur} btn={btn} frame={} release=({}, {}) reason={reason}",
                frame_label(&m.rt.mgr.arena, top.frame),
                release.0,
                release.1
            );
        }
    }
    m.pump_batch(Some(cur), since);
}

/// 槽55 已注册控件候选（Fixed 行 Some(event) 准入——`apply_page_mouse_click`
/// 同规则；`enabled`：运行期 CControl 使能位（+0x1d4 bit0）按控件消费——
/// E-0166 BN/Realm 对 `enable=(FUN_6f029ab0()==0)`（E-0296 门转录，
/// 装配期 `bn_buttons_disabled`）；其余控件无 FDF 面=恒 true 显式承载
/// 〔E-0244 边界注记；禁用门本体在 `mousehit::press_gate` 已证，库测试锁〕）。
fn registered_candidates(
    m: &MenuRuntime,
    screen: u8,
    rects: &[(FrameId, [f32; 4])],
) -> Vec<HitCandidate> {
    let registered: std::collections::HashSet<&str> = crate::glue::events::named_pairs_for(screen)
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    rects
        .iter()
        .rev()
        .filter(|(frame, _)| {
            m.rt.mgr
                .arena
                .body(*frame)
                .fdf_name
                .as_deref()
                .is_some_and(|n| registered.contains(n))
        })
        .map(|&(frame, [x0, y0, x1, y1])| {
            let name = m.rt.mgr.arena.body(frame).fdf_name.as_deref();
            let bn_gated = screen == 2
                && m.bn_buttons_disabled
                && name.is_some_and(|n| n == "BattleNetButton" || n == "RealmButton");
            // E-0167：`COptionsMenu::slot55` `0x6f290b48` 对 `OKButton (+0x29c)` 调 `vt+0x10c(0)`
            // 禁用；点任一 tab（`slot3 case 0/1/2`）前缀调 `vt+0x10c(1)` 启用。
            let opt_ok_gated =
                screen == 3 && m.rt.tab_seq.selected_tab.is_none() && name == Some("OKButton");
            HitCandidate {
                frame,
                rect: mousehit::HitRect { x0, x1, y0, y1 },
                accept_set: 0b1,
                enabled: !bn_gated && !opt_ok_gated,
            }
        })
        .collect()
}

/// topmost 命中（倒 painter 序首命中=调用方派生形——与
/// `apply_page_mouse_click` 目标派生同序同源）。
fn topmost_at<'a>(cands: &'a [HitCandidate], x: f32, y: f32) -> Option<&'a HitCandidate> {
    cands
        .iter()
        .find(|c| mousehit::rect_contains(&c.rect, x, y))
}

fn frame_label(arena: &FrameArena, frame: FrameId) -> String {
    arena
        .body(frame)
        .fdf_name
        .clone()
        .unwrap_or_else(|| format!("#{}", frame.0))
}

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

/// DialogWar3 弹窗按钮左键命中（E-0178 §A1 绑定按钮名 × E-0246 模式显隐 × E-0272 关闭回投）：
/// 命中当前模式可见的 `DialogButtonOK`/`DialogButtonYes` 走确定关闭（同 Enter 0x201），
/// 命中 `DialogButtonNo` 走取消关闭（同 ESC 0x200）；未命中按钮保持模态阻断。
fn try_click_war3_dialog(m: &mut MenuRuntime, x: f32, y: f32) -> bool {
    let mode = match m.rt.mgr.war3_dialog.as_ref().and_then(|d| d.mode()) {
        Some(mode) => mode,
        None => return false,
    };
    let (Some(tree), Some(root)) = (m.dialog_tree.as_ref(), m.dialog_root) else {
        return false;
    };
    let [ok_vis, yes_vis, no_vis] = crate::glue::popupface::dialog_button_visibility(mode);
    #[cfg(feature = "fontraster")]
    let dlg_ov = crate::render::WidgetRenderOverlay::adaptive(
        m.text_measurer.as_ref().map(|mm| mm.handle().0),
    );
    #[cfg(not(feature = "fontraster"))]
    let dlg_ov = crate::render::WidgetRenderOverlay::adaptive(None);
    let rects = crate::render::frameui::layout_px_rects_with_widgets_xy(
        &m.rt.mgr.arena,
        tree,
        root,
        m.host,
        m.ui_scale_xy(),
        &dlg_ov,
    );
    let mut hit_key: Option<u32> = None;
    for (fid, r) in rects.into_iter().rev() {
        if x < r[0] || x > r[2] || y < r[1] || y > r[3] {
            continue;
        }
        match m.rt.mgr.arena.body(fid).fdf_name.as_deref() {
            Some("DialogButtonOK" | "DialogButtonOKBackdrop") if ok_vis => {
                hit_key = Some(0x201);
                break;
            }
            Some("DialogButtonYes" | "DialogButtonYesBackdrop") if yes_vis => {
                hit_key = Some(0x201);
                break;
            }
            Some("DialogButtonNo" | "DialogButtonNoBackdrop") if no_vis => {
                hit_key = Some(0x200);
                break;
            }
            _ => {}
        }
    }
    if let Some(ek) = hit_key {
        println!(
            "POPUP-CLICK mode={mode} at=({x:.1},{y:.1}) key={ek:#x} (E-0178 DialogButtonOK/Yes/No)"
        );
        return popup_key_close(m, ek);
    }
    false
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
            super::mouse::close_war3_dialog(m, payload(0x180), 1);
            true
        }
        0x200 => {
            // ESC：点击音+close([宿主+0x184],1)。
            m.rt.log.push(crate::glue::evtrt::ActionEvent::AudioCall {
                va: crate::glue::cases::FN_CLICK_SOUND,
                arg: 0,
            });
            println!("POPUP-KEY key=0x200(ESC) click_sound=FUN_6f33b500 (E-0272 事实③)");
            super::mouse::close_war3_dialog(m, payload(0x184), 1);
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
    let since = m.rt.log.len();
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
            m.pump_batch(Some(screen), since);
        }
        (replay, callback) => {
            let kind = replay.as_ref().map_or(0, |e| e.kind);
            println!(
                "DIALOG-CLOSED kind={kind} payload={payload:#x} replayed=false callback={callback:?} (无 callback 或 flag=0——零业务事件，如实)"
            );
            let _ = since;
        }
    }
    m.refresh();
}

// ─────────────────────────
// 装配期审计（候选表=可操作控件交付物）
// ─────────────────────────

/// 装配期候选表行（`MOUSE-CANDIDATES`：槽55 注册控件∧布局矩形——交付
/// 「实际可操作控件清单」；测试坐标来源=此行机器可读）。
pub(crate) fn print_candidates(m: &MenuRuntime, screen: u8, tree: &FrameTree, root: FrameId) {
    let rects = layout_px_rects_xy(&m.rt.mgr.arena, tree, root, m.host, m.ui_scale_xy());
    let cands = registered_candidates(m, screen, &rects);
    for c in &cands {
        let name = frame_label(&m.rt.mgr.arena, c.frame);
        let case = crate::glue::events::named_pairs_for(screen)
            .into_iter()
            .find(|(n, _)| *n == name)
            .map(|(_, c)| format!("{c:#x}"))
            .unwrap_or_else(|| "-".into());
        println!(
            "MOUSE-CANDIDATES screen={screen} name={name} case={case} rect=[{:.0},{:.0},{:.0},{:.0}]",
            c.rect.x0, c.rect.y0, c.rect.x1, c.rect.y1
        );
    }
}
