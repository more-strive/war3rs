//! 鼠标面·点击消费链（`menuflow::mouse::click`，2026-12-11 自 `mouse.rs` 外移）：
//! 槽14 舞步焦点移交、诊断行＋产品化 dispatch 单源、槽55 注册候选、topmost 命中与帧名。

use super::*;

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
pub(super) fn dance_control_focus(
    m: &mut MenuRuntime,
    cur: u8,
    frame: crate::fdf::cframe::FrameId,
) {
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

pub(super) fn consume_click(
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
pub(super) fn registered_candidates(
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
pub(super) fn topmost_at<'a>(
    cands: &'a [HitCandidate],
    x: f32,
    y: f32,
) -> Option<&'a HitCandidate> {
    cands
        .iter()
        .find(|c| mousehit::rect_contains(&c.rect, x, y))
}

pub(super) fn frame_label(arena: &FrameArena, frame: FrameId) -> String {
    arena
        .body(frame)
        .fdf_name
        .clone()
        .unwrap_or_else(|| format!("#{}", frame.0))
}
