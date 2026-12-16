//! 鼠标面·移动/悬停/按住/滚轮/焦点丢失喂入（`menuflow::mouse::hover`，2026-12-11 自 `mouse.rs` 外移）。

use super::*;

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
        let host = m.host;
        let ui_scale = m.ui_scale_xy();
        let moved = {
            let slot = m.slots.get(11).and_then(|s| s.as_ref());
            match (slot, m.lan_chatroom.as_mut()) {
                (Some(slot), Some(chat)) => chat.handle_mouse_move_xy(
                    &m.rt.mgr.arena,
                    &slot.tree,
                    slot.root,
                    host,
                    ui_scale,
                    x,
                    y,
                ),
                _ => false,
            }
        };
        if moved {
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
pub(super) fn update_hover(m: &mut MenuRuntime, x: f32, y: f32) {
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
pub(super) fn update_pressed(m: &mut MenuRuntime, down: bool, x: f32, y: f32) {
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
/// 屏 5/6/13/14 路由至共享文件列表的反向滚动条状态机，屏 8 路由至房间列表（R394）、
/// 屏 7 路由至 `campaign_rt`，消费后触发 `refresh()`。
pub(crate) fn feed_wheel(m: &mut MenuRuntime, x: i32, delta: i32) {
    m.tally.wheel += 1;
    let Some(cur) = m.rt.mgr.current else {
        println!("MOUSE-WHEEL at_x={x} delta={delta} noted-not-routed reason=no-current-screen");
        return;
    };
    let consumed = match cur {
        // 屏 8（R394 滚轮路由刀）：`GameListContainer` 列表＝`CListBoxWar3` 族
        // （E-0331 事实②），滚轮臂同 E-0322④ 族；状态机/容量式与文件列表屏同源。
        8 => {
            if let Some(slot) = m.slots[cur as usize].as_ref() {
                let root = slot.root;
                let host = m.host;
                let ui_scale = m.ui_scale_xy();
                let arena = &m.rt.mgr.arena;
                let tree = &slot.tree;
                m.lan_join
                    .as_mut()
                    .is_some_and(|lj| lj.handle_wheel_xy(arena, tree, root, host, ui_scale, delta))
            } else {
                false
            }
        }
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
