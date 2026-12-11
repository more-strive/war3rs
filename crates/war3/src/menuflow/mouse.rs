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

// ── 子模块注记：鼠标面按职责分文件承载（2026-12-11 第三轮拆分班）——hover（移动/悬停/按住/滚轮/焦点丢失喂入）、
// click（点击消费/焦点移交/注册候选/topmost/帧名）、dialog（DialogWar3 宿主显示/关闭/模态面）；
// 键喂入路由核 `feed_button_routed` 与装配期审计 `print_candidates` 留根；对外 `pub(crate)` 入口经再导出零变更 ──
mod click;
mod dialog;
mod hover;

use click::*;
use dialog::*;
pub(crate) use dialog::{close_war3_dialog, dialog_blocks, popup_key_close, show_war3_dialog};
use hover::*;
pub(crate) use hover::{feed_focus_lost, feed_move, feed_wheel};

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
