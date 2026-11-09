//! 选择接线（S6-W2a 拆分刀，纯搬家零语义——W1 记档「app/input.rs 777
//! 贴线拆分余量改挂 W2 前」的兑现）：左键**全生命周期**（down 三臂 →
//! 拖拽 → up 结算）、编队键、F1 主英雄。
//!
//! 为什么整系统搬而不是抽函数：`handle_input` 与本系统共享 `Viewer`
//! 的排他借用（`NonSendMut`），抽共享函数会撞借用拆分；Bevy 系统天然
//! 是顺序执行的边界——链序 `handle_input → handle_selection`，同帧
//! 事件（`just_pressed` 等）两系统都读到同一份 `ButtonInput` 状态。
//!
//! 跨系统交接只有**面板命中**一项：`handle_input` 每帧把
//! 「minimap/shop/HUD 格任一命中」写进 [`Viewer::panel_hit`]（三 bool
//! 的或），本系统读它做点击分流——框选臂不受它拦截（拖拽抬起在面板
//! 上仍按拖框结算，原版同判），点选/编队/右键语义保持面板优先。

use bevy::prelude::*;

use crate::selection;

use super::input::{submit, submit_all};
use super::marquee;
use super::Viewer;

/// 编队键（S6-W1）：主键盘 1-9/0 → 槽 0..=9（数字键从物品让位——物品
/// 走小键盘，`input::ITEM_KEYS` 同刀）
const GROUP_KEYS: [KeyCode; selection::GROUP_COUNT] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
    KeyCode::Digit9,
    KeyCode::Digit0,
];

/// 选择接线：编队键 + 左键 down/up 状态机 + F1。`typing` 门内跳键盘段
// 5 参常规系统，无需 allow
pub(super) fn handle_selection(
    mut viewer: NonSendMut<Viewer>,
    mut sound: ResMut<super::audio::SoundState>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window>,
) {
    let ctrl_held = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
    let shift_held = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);

    // —— 编队（主键盘 1-9/0）：Ctrl+N 建队 / Shift+Ctrl+N 加队 / N 召回。
    // 数字键从物品让位（物品走小键盘，hud_key_of 同刀）；空组召回静默
    // （原版无反馈）。建队快照含离场单位——召回后对死单位发令由服务器
    // 拒（demo 16 同径），客户端没有可靠死亡信号，不做本地清理
    // （假设档记源码，SOLO S6 表）
    // 解构拆借用（NonSendMut 单智能指针下跨字段互斥——handle_input 同手法）
    let Viewer {
        renderer,
        scene,
        orders,
        note,
        orders_sent,
        attack_move_armed,
        move_armed,
        cast_armed,
        view,
        shop_open,
        scoreboard_open,
        chat,
        marquee,
        groups,
        last_click,
        elapsed,
        panel_hit,
        ..
    } = &mut *viewer;
    let typing = chat.is_some();

    // —— 编队（主键盘 1-9/0）：Ctrl+N 建队 / Shift+Ctrl+N 加队 / N 召回。
    // hit 先取（含组克隆）——groups 的 &mut 借用随后独立展开
    if !typing {
        let selection_now = renderer.selection.clone();
        let hit = GROUP_KEYS
            .iter()
            .position(|k| keys.just_pressed(*k))
            .map(|i| (i, groups[i].clone()));
        if let Some((i, group)) = hit {
            if ctrl_held {
                if !selection_now.is_empty() {
                    if shift_held {
                        selection::append_group(groups, i, &selection_now);
                    } else {
                        selection::assign_group(groups, i, &selection_now);
                    }
                }
            } else if !group.is_empty() {
                renderer.select(group);
            }
        }
    }

    let Some(sc) = scene.as_ref() else { return };
    let cursor = windows.single().ok().and_then(super::input::cursor_screen);
    let vp = renderer.viewport;
    let panel_hit = *panel_hit;

    // 左键（布防路由优先级：施法 > 攻击移动 > 移动 > 框选/点选）：布防中的令
    // 在**按下**时落、不进拖拽状态机；普通点击 down 只记起点、**up 结算**
    // ——位移 ≥ MARQUEE_DRAG_PX = 框选己方单位，否则 = 点选（Shift/Ctrl
    // 加减选、双击同类）。down/up 两段式是框选手感的地基：按下即选会把
    // 拖框起点的单位先选中再被框选覆盖，原版是纯 up 结算
    if !panel_hit && mouse.just_pressed(MouseButton::Left) {
        if let Some(p) = cursor {
            if let Some(arm) = *cast_armed {
                // 施法代表 = 子组首领（W1 余量：多选时施法对领队单发，
                // 与右键/空格的全体受令正交——原版施法是首领令）
                let leader =
                    selection::cast_leader(&renderer.selection, &view.units, renderer.hero);
                // Unit 形点空地返回 None → 布防保持（cast_command 内裁）
                if let Some(order) = crate::input::cast_command(sc, p, leader, &arm) {
                    *cast_armed = None;
                    // Shift 排队（分刀 4 调用点②）：shift+点击 = 技能续招
                    // 入队尾（原版连招手感；queued() 对 Cast/UseItem 恒 Some）
                    let order = if shift_held {
                        w3proto::Order::queued(order).unwrap_or(order)
                    } else {
                        order
                    };
                    submit(renderer, Some(sc), orders, note, orders_sent, order);
                    // 施法令不播 Yes 系应答：技能声走 AnimSounds 线（AUDIO §4.6）
                }
            } else if *attack_move_armed {
                let units =
                    selection::command_units(&renderer.selection, &view.units, renderer.hero);
                let batch = crate::input::attack_move_for(sc, p, &units);
                // Shift 排队（分刀 4 调用点③）：A-点击入队尾（行军链语义）
                let batch: Vec<_> = if shift_held {
                    batch
                        .into_iter()
                        .map(|o| w3proto::Order::queued(o).unwrap_or(o))
                        .collect()
                } else {
                    batch
                };
                if !batch.is_empty() {
                    *attack_move_armed = false;
                    submit_all(
                        renderer,
                        Some(sc),
                        orders,
                        note,
                        orders_sent,
                        batch,
                        &mut sound,
                        view,
                    );
                }
            } else if *move_armed {
                // M-点击（S6 热键收口）：强制移动落点——点中敌单位也照走
                // （原版 M targeting；A-点击同构，Shift 入队尾同款）
                let units =
                    selection::command_units(&renderer.selection, &view.units, renderer.hero);
                let batch = crate::input::move_for(sc, p, &units);
                let batch: Vec<_> = if shift_held {
                    batch
                        .into_iter()
                        .map(|o| w3proto::Order::queued(o).unwrap_or(o))
                        .collect()
                } else {
                    batch
                };
                if !batch.is_empty() {
                    *move_armed = false;
                    submit_all(
                        renderer,
                        Some(sc),
                        orders,
                        note,
                        orders_sent,
                        batch,
                        &mut sound,
                        view,
                    );
                }
            } else {
                *marquee = Some([p, p]); // up 结算（位移分派框选/点选）
            }
        }
    }
    // 拖拽中：刷新第二点（矩形渲染在 marquee.rs 每帧读同一份状态）
    if mouse.pressed(MouseButton::Left) {
        if let (Some(m), Some(p)) = (marquee.as_mut(), cursor) {
            m[1] = p;
        }
    }
    // 抬起结算：位移分派框选/点选。**框选臂不受面板拦截**——按下点在
    // 面板上的点击已被面板消费（无 marquee 起点，到不了这里），能到
    // 这里的拖拽都是世界区起手，抬起时拖过 HUD/面板边界仍按拖框结算
    // （原版同判）；**点选臂保持面板守卫**（抬起在面板上 = 那是面板
    // 交互的余韵，不再点选世界）
    if mouse.just_released(MouseButton::Left) {
        if let Some([a, b]) = marquee.take() {
            if marquee::beyond_drag(a, b) {
                // 框选：己方单位全收（Shift 并集 = 原版 Shift+框追加）
                let mut picked = selection::marquee_hits(sc, a, b);
                if shift_held {
                    for id in std::mem::take(&mut picked) {
                        if !renderer.selection.contains(&id) {
                            renderer.selection.push(id);
                        }
                    }
                    picked = std::mem::take(&mut renderer.selection);
                }
                renderer.select(picked);
                // 框选是明确的单位选择动作：商店面板收起（点空地同律）
                *shop_open = None;
            } else if !panel_hit {
                // 点选（up 结算）：Shift toggle / Ctrl 只加 / 双击同类
                let sel = crate::input::select(sc, b);
                // 商店面 v1：选中商店实体 = 开目录；选别的/空地 = 关面板
                *shop_open = sel.filter(|id| view.shops.contains_key(id));
                match sel {
                    Some(id) => {
                        let dbl = match *last_click {
                            Some((pid, t)) if pid == id => {
                                *elapsed - t <= selection::DOUBLE_CLICK_SECS
                            }
                            _ => false,
                        };
                        if dbl {
                            // 双击选同类（屏幕内同 kind 己方全收）
                            renderer.select(selection::same_kind_on_screen(sc, id, vp));
                            *last_click = None; // 三击不连选
                        } else {
                            let mut next = renderer.selection.clone();
                            if shift_held {
                                selection::shift_click(&mut next, id);
                            } else if ctrl_held {
                                selection::ctrl_click(&mut next, id);
                            } else {
                                next = vec![id];
                            }
                            renderer.select(next);
                            *last_click = Some((id, *elapsed));
                        }
                        // 事件声（A3c + A5 声源）：点中新单位播 What、连点
                        // 同单位转 Pissed——rawcode/坐标由视图解析
                        let super::audio::SoundState { gate, clicks, .. } = &mut *sound;
                        gate.on_selection(
                            sel,
                            |id| view.rawcode(id),
                            |id| view.entities.get(&id).map(|e| [e.x as f32, e.y as f32]),
                            clicks,
                        );
                    }
                    None => {
                        // 点空地清选；修饰键按住时保持（原版 Shift+点空地
                        // 不清——正在编组的动作不被误触打断）
                        if !shift_held && !ctrl_held {
                            renderer.select(Vec::new());
                        }
                    }
                }
            }
        }
    }

    // F1：主英雄（原版热键）——选中 + 跟随 + 镜头跳回，打团时最容易
    // 迷路。F 是本项目自创的同义便利键，保留不删（防既有截图基线漂移，
    // 记档 SOLO S6 热键表的真机核对项）
    if !typing && keys.just_pressed(KeyCode::F1) {
        if let Some(h) = renderer.hero {
            renderer.select_one(Some(h));
            renderer.follow_hero = true;
            if let Some(sp) = sc.entity(h) {
                renderer.snap_to(sp.world);
            }
        }
    }

    // Tab 子组切换（S6-W1c，原版语义）：多类选择按类型循环——切成的组
    // 整体替换当前选择。**计分板回拨桥**：input.rs 的 Tab→计分板开关
    // （162 刀）在本系统之前同帧已翻 scoreboard_open；此处发生真实子组
    // 循环时翻回（净零——原版 Tab 只切子组不碰计分板），单组/空选则
    // 保留计分板开关现状。input.rs rebind（Tab 彻底让位）等队列窗落库
    // 后接续（余量记档——两 input.rs 是队列窗 hunk 级在途面）
    if !typing && keys.just_pressed(KeyCode::Tab) {
        let selection_now = renderer.selection.clone();
        let kind_of = |id: w3proto::EntityId| {
            view.entities
                .iter()
                .find(|(eid, _)| **eid == id)
                .map(|(_, e)| match e.kind {
                    w3proto::EntityKind::Ancient => 1u8,
                    w3proto::EntityKind::Hero => 2,
                    w3proto::EntityKind::Melee => 3,
                    w3proto::EntityKind::Script => 4,
                })
        };
        if let Some(next) = selection::cycle_subgroup(&selection_now, kind_of) {
            renderer.select(next);
            // 回拨 handle_input 本帧已翻的计分板开关（桥：input.rs rebind 前的
            // 临时语义——净效果 = Tab 只切子组）
            *scoreboard_open = !*scoreboard_open;
        }
    }
}
