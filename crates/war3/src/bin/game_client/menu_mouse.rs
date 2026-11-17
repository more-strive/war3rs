//! game_client 菜单鼠标面（ev-menu-mouse 写码窗 2026-11-17；`#[path]` 挂
//! menu.rs 子模块，main.rs 零改动）。
//!
//! 消费链（纯消费零新 REA job；证据契约见 menu.rs 档头鼠标段）：
//! 归一化输入（E-0174 `NormalizedInput`）→ `game_input::route::InputRouter`
//! 页面相位边沿链（press→release→click 同钮链/拒绝面）→
//! `apply_page_mouse_click`（E-0244×E-0174×E-0222 消费闭环：布局候选→
//! topmost→`menu_button_click`→fire 0x40090064→槽55→屏槽3）→ menu.rs
//! `pump_batch`（延迟写→切屏）→ [`super::MenuRuntime::refresh`]（可见状态
//! 单源重走）。
//!
//! **候选域=工程承载声明**（E-0244 hitwalk 定谳）：运行期子命中区表
//! （0x18 步长 +0xc/+0x14）为运行期构建面、FDF 域无、构建写方未证 ⇒
//! 本面候选=布局求值矩形∧槽55 已注册控件（`apply_page_mouse_click` 库面
//! 同准入规则，本模块诊断同规则复算——不宣称等于原版命中表）。
//!
//! 结构化行（ASCII，GBK 控制台）：`MOUSE-MOVE`/`MOUSE-MOVE-SKIPPED`/
//! `MOUSE-PRESS`/`MOUSE-CLICK-IN`/`MOUSE-REJECT`/`MOUSE-WHEEL`/
//! `MOUSE-HIT-MISS`/`MOUSE-CLICK-NONE`/`MOUSE-CLICK-FIRED`/
//! `FOCUS-MASK-CLEARED`/`DIALOG-BLOCK`/`DIALOG-SHOWN`/
//! `DIALOG-SHOW-REJECTED`/`DIALOG-CLOSED`/`DIALOG-REPLAY-PENDING`。

use war3::fdf::cframe::{FrameArena, FrameId};
use war3::fdf::slot55::{bind_table_for, BindRow};
use war3::fdf::tree::FrameTree;
use war3::game_input::route::{
    apply_page_mouse_click, RouteContext, RouteRecord, RouteReject, Routed, NOTE_MOUSE_MASK_SHAPE,
};
use war3::game_input::source::{InputOrigin, NormalizedInput};
use war3::glue::mousehit::{self, HitCandidate};
use war3::input_ring::RingEntry;
use war3::render::layout_px_rects;

use super::{MenuRuntime, UI_SCALE};

// ─────────────────────────
// 输入喂入（归一化→路由→消费；窗口化/headless 共用单路径）
// ─────────────────────────

/// 鼠标键喂入（掩码域：1=左/2=中/4=右/8=X1/0x10=X2——`mouse_button_gate`
/// 单一源产出，本面不重译）。
pub(super) fn feed_button(
    m: &mut MenuRuntime,
    origin: InputOrigin,
    mask: u32,
    pressed: bool,
    x: i32,
    y: i32,
) {
    if dialog_blocks(m) {
        println!(
            "DIALOG-BLOCK input=mouse mask={mask:#x} pressed={pressed} (E-0246 [0x5f] 屏隐藏模型——屏输入死)"
        );
        return;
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
    let ctx = RouteContext::page_without_nav(super::MENU_ACTIVATE_GATE);
    let rec = m.router.route(entry, &ctx);
    match &rec.routed {
        Routed::PageMousePress { btn, x, y } => {
            println!("MOUSE-PRESS btn={btn} at=({x},{y})");
            m.tally.presses += 1;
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
pub(super) fn feed_move(m: &mut MenuRuntime, absolute: bool, a: i32, b: i32, verbose: bool) {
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
}

/// 滚轮喂入（E-0244 事实① case12=滚轮臂——菜单面无已证消费方
/// 〔滚动列表未接线〕，结构化登记不静默）。
pub(super) fn feed_wheel(m: &mut MenuRuntime, x: i32, delta: i32) {
    println!(
        "MOUSE-WHEEL at_x={x} delta={delta} noted-not-routed reason=no-menu-consumer (case12 滚轮臂；滚动列表消费方沿留)"
    );
    m.tally.wheel += 1;
}

/// 焦点丢失喂入（E-0174 D7：WM_ACTIVATE→按钮掩码清——宿主侧边沿链复位；
/// per-control 按住位与掩码清的联动=运行期面沿留）。
pub(super) fn feed_focus_lost(m: &mut MenuRuntime) {
    m.router = Default::default();
    println!(
        "FOCUS-MASK-CLEARED (E-0174 WM_ACTIVATE→button_mask=0；路由边沿链同步复位——工程承载注记)"
    );
}

// ─────────────────────────
// 点击消费（诊断行+产品化 dispatch 单源）
// ─────────────────────────

/// 点击消费：布局候选诊断（命中/错钮/拖出三态结构化行）→
/// `apply_page_mouse_click` 产品化分发（Some=fire+case 已分发；None=零
/// dispatch——分发只此一源）→ `pump_batch`（延迟写边沿→切屏）。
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
    let rects = layout_px_rects(&m.rt.mgr.arena, &slot.tree, slot.root, m.host, UI_SCALE);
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
    if btn != 0 {
        println!(
            "MOUSE-CLICK-NONE screen={cur} btn={btn} frame={} reason=button-not-accepted (槽14 接受钮集承载=0b1)",
            frame_label(&m.rt.mgr.arena, top.frame)
        );
        return;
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
/// 同规则；`enabled` 承载恒 true：运行期 CControl 使能位（+0x1d4 bit0）无
/// FDF 面=显式承载〔E-0244 边界注记；禁用门本体在 `mousehit::press_gate`
/// 已证，库测试锁〕）。
fn registered_candidates(
    m: &MenuRuntime,
    screen: u8,
    rects: &[(FrameId, [f32; 4])],
) -> Vec<HitCandidate> {
    let registered: std::collections::HashSet<&str> = bind_table_for(screen)
        .map(|t| {
            t.rows
                .iter()
                .filter_map(|r| match r {
                    BindRow::Fixed {
                        name,
                        event: Some(_),
                        ..
                    } => Some(*name),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default();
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
        .map(|&(frame, [x0, y0, x1, y1])| HitCandidate {
            frame,
            rect: mousehit::HitRect { x0, x1, y0, y1 },
            accept_set: 0b1,
            enabled: true,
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
// DialogWar3 宿主（E-0246 显示/关闭/模态面接入；触发站点沿留）
// ─────────────────────────

/// 弹窗在场（屏输入死=[0x5f] 屏隐藏模型——E-0246 显示序恒隐当前屏，键鼠
/// 均门死；模态谓词 `is_modal`=mode3 特化，此处用可见位=更宽承载，注记
/// 如实）。
pub(super) fn dialog_blocks(m: &MenuRuntime) -> bool {
    m.rt.mgr
        .war3_dialog
        .as_ref()
        .is_some_and(|f| f.is_visible())
}

/// 显示（`show_war3_dialog` 宿主序：可见门/重复显示拒→屏隐藏→落档）。
/// 首批屏 case 无 DialogChain 站点=菜单相位零自然触发——机制接入+测试
/// 驱动（站点接线归扩屏刀）。
#[cfg_attr(not(test), allow(dead_code))]
pub(super) fn show_war3_dialog(
    m: &mut MenuRuntime,
    mode: u8,
    text: &str,
    kind: u32,
    has_callback: bool,
) {
    if !m
        .rt
        .mgr
        .show_war3_dialog(mode, text, kind, has_callback, 0.0)
    {
        println!(
            "DIALOG-SHOW-REJECTED mode={mode} reason=singleton-absent-or-visible (E-0246 可见门)"
        );
        return;
    }
    println!(
        "DIALOG-SHOWN mode={} kind={} screen_hidden=true (FUN_6f29e8f0 宿主序)",
        mode & 3,
        if has_callback { kind } else { 0 }
    );
    m.refresh();
}

/// 关闭（`close_war3_dialog` 宿主序：face.close→屏恢复→落档→回投）。
/// 回投→屏槽3 case 分发=E-0246 未决①（staging→事件+0x14 搬运一跳未证）
/// ——结构化沿留行，不猜分支。
#[cfg_attr(not(test), allow(dead_code))]
pub(super) fn close_war3_dialog(m: &mut MenuRuntime, kind: u32, flag: u32) {
    let replay = m.rt.mgr.close_war3_dialog(kind, flag);
    match replay {
        Some(ev) => {
            println!(
                "DIALOG-CLOSED kind={} replayed=true event_key={:#x} (staging 回投载荷)",
                ev.kind, ev.event_key
            );
            println!(
                "DIALOG-REPLAY-PENDING reason=E-0246-unk1 (staging→事件+0x14 搬运一跳未证——屏槽3 分发沿留，不猜分支)"
            );
        }
        None => println!("DIALOG-CLOSED kind={kind} replayed=false (无 callback 或 flag=0——如实)"),
    }
    m.refresh();
}

// ─────────────────────────
// 装配期审计（候选表=可操作控件交付物）
// ─────────────────────────

/// 装配期候选表行（`MOUSE-CANDIDATES`：槽55 注册控件∧布局矩形——交付
/// 「实际可操作控件清单」；测试坐标来源=此行机器可读）。
pub(super) fn print_candidates(m: &MenuRuntime, screen: u8, tree: &FrameTree, root: FrameId) {
    let rects = layout_px_rects(&m.rt.mgr.arena, tree, root, m.host, UI_SCALE);
    let cands = registered_candidates(m, screen, &rects);
    for c in &cands {
        let name = frame_label(&m.rt.mgr.arena, c.frame);
        let case = bind_table_for(screen)
            .and_then(|t| {
                t.rows.iter().find_map(|r| match r {
                    BindRow::Fixed {
                        name: n,
                        event: Some(e),
                        ..
                    } if *n == name => Some(*e),
                    _ => None,
                })
            })
            .map(|c| format!("{c:#x}"))
            .unwrap_or_else(|| "-".into());
        println!(
            "MOUSE-CANDIDATES screen={screen} name={name} case={case} rect=[{:.0},{:.0},{:.0},{:.0}]",
            c.rect.x0, c.rect.y0, c.rect.x1, c.rect.y1
        );
    }
}
