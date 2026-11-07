//! 窗口输入与命令上行：键鼠 → 选中/缩放/平移/命令。
//!
//! 真人键鼠与 `--demo` 无人值守演示共用同一条 [`submit`] 发送路径——
//! 分成两条的话，"演示能跑、真点了没反应"这种问题会一直藏着。

use std::sync::mpsc::Sender;

use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};

use w3proto::{quant, Order};

use crate::chat::{ChatAction, ChatBuf, ChatKey};
use crate::input::{self, CastArm, HudKey};
use crate::scene::{MarkerKind, Renderer, Scene};
use crate::selection;

use super::hud::HudSlot;
use super::marquee;
use super::minimap;
use super::shop;
use super::Viewer;

// 瞄准形态/范围探针类型住在 crate 级 `input`（宿主在无 window 的 lib 构建里
// 直拼同型别名——art.rs `HudIconProbe` 同款纪律）；此处重导出保持
// `w3render::app::CastShapeProbe`/`CastRangeProbe` 路径稳定
pub use crate::input::CastRangeProbe;
pub use crate::input::CastShapeProbe;

/// 热键 → 布防（真人操作链）。技能 Q/W/E/R、物品**小键盘** 7/8/4/5/1/2
/// （S6-W1 键位重排：主键盘数字让位编队），与 HUD 格标注一致。
/// 位解析在 crate 级 [`input::arm_hud_key`]（无窗口可测）；这里只做
/// bevy `KeyCode` → [`HudKey`] 的机械映射
pub(super) fn arm_hotkey(
    panel: Option<&w3proto::HeroPanel>,
    probe: Option<&CastShapeProbe>,
    key: KeyCode,
) -> Option<CastArm> {
    let hud_key = hud_key_of(key)?;
    panel.and_then(|p| input::arm_hud_key(p, probe, hud_key))
}

/// 物品格 → 小键盘键位（S6-W1 假设档：原版物品默认小键盘、格序 1-6
/// 对应 Numpad 7/8/4/5/1/2——物品栏 2×3 布局映射小键盘左上 2×3 区。
/// **真机核对项**（SOLO S6 操作面表），核对后如不符只改这张表）
const ITEM_KEYS: [KeyCode; 6] = [
    KeyCode::Numpad7,
    KeyCode::Numpad8,
    KeyCode::Numpad4,
    KeyCode::Numpad5,
    KeyCode::Numpad1,
    KeyCode::Numpad2,
];

/// 编队键（S6-W1）：主键盘 1-9/0 → 槽 0..=9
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

/// bevy `KeyCode` → [`HudKey`] 的机械映射（布防与学技能共用）。
/// 物品走小键盘（[`ITEM_KEYS`]）；主键盘数字在 [`GROUP_KEYS`] 消费
fn hud_key_of(key: KeyCode) -> Option<HudKey> {
    if let Some(i) = [KeyCode::KeyQ, KeyCode::KeyW, KeyCode::KeyE, KeyCode::KeyR]
        .iter()
        .position(|k| *k == key)
    {
        Some(HudKey::Ability(i as u8))
    } else {
        ITEM_KEYS
            .iter()
            .position(|k| *k == key)
            .map(|slot| HudKey::Item(slot as u8))
    }
}

/// 把物理像素尺寸换成渲染层视口（窗口缩放后必须同步，否则点击位置会偏移）
fn window_viewport(w: &Window) -> [f32; 2] {
    [w.physical_width() as f32, w.physical_height() as f32]
}

/// 鼠标位置 → 与渲染层一致的屏幕坐标（左上原点、**物理**像素）。
///
/// Bevy 的 `cursor_position` 给的是逻辑像素；高 DPI 下不乘 `scale_factor`
/// 就会出现"点偏半个屏幕"的经典 bug，而且只在别人的机器上复现。
///
/// hover 系（name_tip/hover）与点选共用此换算——「点到谁」与
/// 「hover 显示谁」永远同一坐标空间。
pub(super) fn cursor_screen(w: &Window) -> Option<[f32; 2]> {
    let p = w.cursor_position()?;
    let k = w.scale_factor();
    Some([p.x * k, p.y * k])
}

/// 命令的可读描述（HUD 一行）
fn describe(o: &Order) -> String {
    match *o {
        Order::Move { x, y, .. } => format!("move ({x},{y})"),
        Order::Attack { target, .. } => format!("attack #{target}"),
        Order::Stop { .. } => "stop".to_string(),
        Order::AttackMove { x, y, .. } => format!("attack-move ({x},{y})"),
        // 购买令（153 刀全链）：客户端尚无商店 UI 入口——describe 是所有
        // 命令的必经描点，先给可读形态（录像回放/调试 HUD 会看到）
        Order::BuyItem { item, shop, .. } => format!("buy {:08x} @ #{shop}", item as u32),
        Order::Cast {
            ability, target, ..
        } => {
            if target != 0 {
                format!("cast {:08x} -> #{target}", ability as u32)
            } else {
                format!("cast {:08x}", ability as u32)
            }
        }
        // 用物品（真人操作链）：槽位是玩家视角的主键（物品解析在服务器）
        Order::UseItem { slot, target, .. } => {
            if target != 0 {
                format!("use slot {slot} -> #{target}")
            } else {
                format!("use slot {slot}")
            }
        }
        // 学技能（真人操作链第二刀）：目标位是技能 4CC
        Order::LearnSkill { ability, .. } => format!("learn {:08x}", ability as u32),
        // 聊天（真人聊天链）：无目标反馈——经服务器台账与脚本世界消化
        Order::Chat { .. } => "chat".to_string(),
    }
}

/// 发令应答声（A3c + A5 声源）：受令单位（Order 自带 `unit` 字段）回一句
/// Yes/YesAttack——攻击族令是 YesAttack，其余常规令是 Yes。
/// 仅己方单位应答（PlayerUnits 归属面）；无人值守 demo 不走此路径（静默）。
fn ack_order(sound: &mut super::audio::SoundState, view: &w3proto::ClientView, order: &Order) {
    let (unit, attack) = match order {
        Order::Move { unit, .. } | Order::Stop { unit } => (*unit, false),
        Order::Attack { unit, .. } | Order::AttackMove { unit, .. } => (*unit, true),
        _ => return,
    };
    if !view.units.contains(&unit) {
        return;
    }
    sound.gate.on_order(
        unit,
        |id| view.rawcode(id),
        |id| view.entities.get(&id).map(|e| [e.x as f32, e.y as f32]),
        attack,
    );
}

/// 上行一条命令：落点标记 + HUD 提示 + 计数 + 送进通道。
///
/// 鼠标右键、空格（停止）、`--demo`、聊天发送（`chat.rs`）都走这里。
/// **只有一条发送路径**——分成两条的话，"演示能跑、真点了没反应"
/// 这种问题会一直藏着。`scene` 允许缺席：聊天（`Order::Chat`）没有
/// 世界落点，场景尚未建立（第一帧未到）时也要能发送
pub(super) fn submit(
    renderer: &mut Renderer,
    scene: Option<&Scene>,
    orders: &Sender<Vec<Order>>,
    note: &mut Option<(String, f32)>,
    sent: &mut u32,
    order: Order,
) {
    if let Some(world) = scene.and_then(|sc| input::marker_point(sc, &order)) {
        let kind = match order {
            Order::Attack { .. } => MarkerKind::Attack,
            _ => MarkerKind::Move,
        };
        renderer.mark(world, kind);
    }
    *note = Some((describe(&order), 0.0));
    *sent += 1;
    // 发送失败（网络线程已退出，比如服务器挂了）不是致命错误：
    // 画面还在跑，继续尝试即可，没必要把窗口关掉
    let _ = orders.send(vec![order]);
}

/// 上行一批命令（S6-W1 多选发令）：一条 TCP 消息带全批（比逐单位
/// send 少 N-1 帧）、画一个落点标记（全批同一落点——移动/攻击/姿态
/// 令都带同一目标点）、note 记「描述 ×N」、逐令应答声（原版多单位
/// 受令齐声 Yes）。空批无操作（观战右键照旧无声——与 `submit` 的
/// 单令语义合流：调用方负责决定批内容，这里只管送与反馈）
// 9 参 = submit + 声态/视图两件（应答声需要），handle_input 同款 allow
#[allow(clippy::too_many_arguments)]
pub(super) fn submit_all(
    renderer: &mut Renderer,
    scene: Option<&Scene>,
    orders: &Sender<Vec<Order>>,
    note: &mut Option<(String, f32)>,
    sent: &mut u32,
    batch: Vec<Order>,
    sound: &mut super::audio::SoundState,
    view: &w3proto::ClientView,
) {
    if batch.is_empty() {
        return;
    }
    if let Some(world) = scene.and_then(|sc| batch.iter().find_map(|o| input::marker_point(sc, o)))
    {
        let kind = match batch[0] {
            Order::Attack { .. } => MarkerKind::Attack,
            _ => MarkerKind::Move,
        };
        renderer.mark(world, kind);
    }
    let desc = if batch.len() == 1 {
        describe(&batch[0])
    } else {
        format!("{} x{}", describe(&batch[0]), batch.len())
    };
    *note = Some((desc, 0.0));
    *sent += 1;
    for o in &batch {
        ack_order(sound, view, o);
    }
    let _ = orders.send(batch);
}

/// 无人值守演示（`--demo`）：0.8 s 选中英雄 → 1.5 s 起打开聊天行逐字符打
/// `-ap`（停一拍给 `--shot` 截输入行）→ Enter 发送 → 之后每 0.5 s 在两个
/// 固定路点之间交替发移动命令。聊天段走与真人 `chat_input` 同一条
/// [`ChatBuf::feed`] + [`submit`]——无人值守实证「打字 → `Order::Chat`
/// → 通道」全链（窗口面没有 Bevy app 测试，这是唯一自动实证）。
///
/// 用**固定路点**而不是"英雄东/西 N 单位"：后者会一路把英雄顶到地图边界，
/// 之后每次落点都压在英雄自己脚下——截图里看不到标记，测试看起来像坏了。
///
/// 为什么是**持续**发而不是发一次：落点标记只活 0.55 s，而截图时刻受连接、
/// 烘焙、开窗耗时影响，抓一次几乎必然错过。持续重发让"选中圆盘 + 落点标记 +
/// 正在移动的英雄"在任意时刻都同时在场，截图才有验收价值。
///
/// 走的是 `input::command` + [`submit`]，与真人右键同一条判定与发送路径。
pub(super) fn demo_driver(mut viewer: NonSendMut<Viewer>, time: Res<Time>) {
    if !viewer.demo {
        return;
    }
    viewer.demo_t += time.delta_secs();
    let t = viewer.demo_t;

    let Viewer {
        renderer,
        scene,
        orders,
        note,
        orders_sent,
        chat,
        demo_stage,
        demo_next,
        demo_dir,
        ..
    } = &mut *viewer;
    let Some(sc) = scene.as_ref() else { return };

    match *demo_stage {
        0 if t > 0.8 => {
            renderer.select_one(renderer.hero);
            *demo_stage = 1;
            // 下一轮标记重发时刻（聊天段 1.5 s 起）
            *demo_next = 1.5;
        }
        // 聊天段：开行 → 逐字符 "-ap"（0.3 s/键，肉眼可见）→ 停 0.9 s
        // 供 --shot 拍输入行 → Enter 发送。约 1.5–3.6 s 输入行在场
        1 if t > *demo_next => {
            *chat = Some(ChatBuf::new());
            *demo_next = t + 0.3;
            *demo_stage = 2;
        }
        s @ 2..=4 if t > *demo_next => {
            *demo_next = t + 0.3;
            if let Some(buf) = chat.as_mut() {
                let _ = buf.feed(ChatKey::Char("-ap".chars().nth((s - 2) as usize).unwrap()));
            }
            *demo_stage = s + 1;
        }
        5 if t > *demo_next + 0.9 => {
            *demo_next = t + 0.5;
            if let ChatAction::Send(text) = chat
                .take()
                .map(|mut b| b.feed(ChatKey::Enter))
                .unwrap_or(ChatAction::None)
            {
                submit(
                    renderer,
                    Some(sc),
                    orders,
                    note,
                    orders_sent,
                    Order::chat(&text),
                );
            }
            *demo_stage = 6;
        }
        // `-random` 幂等重发轨道（stage 6..=15，20 s 起、每 2 s、10 次上限）：
        // 世界年龄对客户端未知——门未开时被拒（G52）无副作用可重发，门开
        // 后某次即生效；选人窗已关的老局（非常规用法）耗尽即放弃进移动
        // 循环。打字剧场已由 -ap 段实证（无人值守面不重复）
        s @ 6..=15 if t > 20.0 && t > *demo_next => {
            if renderer.hero.is_some() || s == 15 {
                *demo_next = t + 0.5;
                *demo_stage = 16;
            } else {
                *demo_next = t + 2.0;
                submit(
                    renderer,
                    Some(sc),
                    orders,
                    note,
                    orders_sent,
                    Order::chat("-random"),
                );
                *demo_stage = s + 1;
            }
        }
        // 移动循环（原 stage 6 语义；0.5 s 双路点交替）
        16 if t > *demo_next => {
            *demo_next = t + 0.5;
            *demo_dir = -*demo_dir;
            let target = if *demo_dir > 0.0 {
                [1700.0, 1100.0]
            } else {
                [400.0, 900.0]
            };
            // **不检查英雄是否可见**：阵亡时玩家照样会点地图，那时服务器会
            // 回一条 "unit is dead" —— 这正是要验证的拒绝路径。
            // 只有"英雄不存在"（观战）才什么都不发。
            if let Some(h) = renderer.hero {
                let screen = sc.camera.world_to_screen(target, sc.viewport);
                if let Some(order) = input::command(sc, screen, Some(h)) {
                    submit(renderer, Some(sc), orders, note, orders_sent, order);
                }
            }
        }
        _ => {}
    }
}

/// 输入：WASD/方向键平移、滚轮缩放、左键选中、右键移动/攻击、空格停止、F 跟随。
/// 聊天输入开着时键盘段全跳过（`chat_input` 在链前已吃掉 Enter/Esc——
/// 这里的门是同帧兜底），**鼠标段照旧**：原版语义就是打字时仍可点选/发令
// 9 参 = Bevy 系统参数常态（refresh_bar 同款 allow 先例）
#[allow(clippy::too_many_arguments)]
pub(super) fn handle_input(
    mut viewer: NonSendMut<Viewer>,
    mut sound: ResMut<super::audio::SoundState>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut wheel: MessageReader<bevy::input::mouse::MouseWheel>,
    windows: Query<&Window>,
    hud_slots: Query<(&HudSlot, &ComputedNode, &UiGlobalTransform)>,
    mut exit: MessageWriter<AppExit>,
) {
    let typing = viewer.chat.is_some();
    if !typing && keys.just_pressed(KeyCode::Escape) {
        viewer.attack_move_armed = false; // 布防是可撤销的姿态，Esc 先撤再退场
        viewer.cast_armed = None; // 施法布防同理
        if viewer.shop_open.take().is_some() {
            return; // 商店面板开着：Esc 先关面板（第二下才退场）
        }
        exit.write(AppExit::Success);
        return;
    }
    // A 布防攻击移动（与左移平移共存：点按布防、按住仍平移——RTS 手感惯例）
    if !typing && keys.just_pressed(KeyCode::KeyA) {
        viewer.attack_move_armed = !viewer.attack_move_armed;
    }

    // QWER/小键盘物品 布防施法/用物品（真人操作链；S6-W1 后物品键 =
    // ITEM_KEYS 小键盘集）：与 A 布防互斥——新布防顶掉旧姿态（RTS 惯例：
    // 切技能就是换意图）。W 与上移平移双职（A 键先例）。Ctrl 按下时
    // QWER 不进布防——那是学技能修饰键（下方学习拍处理）
    let ctrl_held = keys.pressed(KeyCode::ControlLeft) || keys.pressed(KeyCode::ControlRight);
    for key in [
        KeyCode::KeyQ,
        KeyCode::KeyW,
        KeyCode::KeyE,
        KeyCode::KeyR,
        KeyCode::Numpad7,
        KeyCode::Numpad8,
        KeyCode::Numpad4,
        KeyCode::Numpad5,
        KeyCode::Numpad1,
        KeyCode::Numpad2,
    ] {
        if !typing && keys.just_pressed(key) {
            if !ctrl_held {
                if let Some(arm) =
                    arm_hotkey(viewer.view.panel.as_ref(), viewer.cast_shapes.as_ref(), key)
                {
                    viewer.attack_move_armed = false;
                    viewer.cast_armed = Some(arm);
                }
            }
            break; // 一帧只认一键（just_pressed 同帧多键罕见，取首个即可）
        }
    }

    // 窗口尺寸可能被拖动改变：先同步视口，后面的点击换算才与画面对得上
    if let Ok(w) = windows.single() {
        let vp = window_viewport(w);
        if (vp[0] - viewer.renderer.viewport[0]).abs() > 0.5
            || (vp[1] - viewer.renderer.viewport[1]).abs() > 0.5
        {
            viewer.renderer.resize(vp);
        }
    }

    let Viewer {
        renderer,
        scene,
        orders,
        note,
        orders_sent,
        attack_move_armed,
        cast_armed,
        cast_shapes,
        view,
        shop_open,
        scoreboard_open,
        marquee,
        groups,
        last_click,
        elapsed,
        ..
    } = &mut *viewer;
    let vp = renderer.viewport;
    let bounds = renderer.bounds;

    let mut pan = Vec2::ZERO;
    if !typing {
        if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
            pan.y += 1.0;
        }
        if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
            pan.y -= 1.0;
        }
        if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
            pan.x -= 1.0;
        }
        if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
            pan.x += 1.0;
        }
    }
    if pan != Vec2::ZERO {
        // 手动平移视为"我要自己看"，自动解除跟随，否则下一帧就被拉回去
        renderer.follow_hero = false;
        let step = 900.0 / renderer.camera.scale.max(0.01) * 0.02;
        renderer.camera.center[0] += pan.x * step.max(8.0);
        renderer.camera.center[1] += pan.y * step.max(8.0);
        renderer.camera.clamp_to(vp, &bounds);
    }
    for ev in wheel.read() {
        if ev.y.abs() < f32::EPSILON {
            continue;
        }
        let factor = if ev.y > 0.0 { 1.15 } else { 1.0 / 1.15 };
        let anchor = [vp[0] * 0.5, vp[1] * 0.5];
        renderer.camera.zoom_at(factor, anchor, vp, &bounds);
    }

    // Tab：计分板开关（原版惯例；无榜时开着也是空面板——由 refresh 隐藏）
    if !typing && keys.just_pressed(KeyCode::Tab) {
        *scoreboard_open = !*scoreboard_open;
    }

    // —— S6-W1 编队（主键盘 1-9/0）：Ctrl+N 建队 / Shift+Ctrl+N 加队 /
    // N 召回。数字键从物品让位（物品走小键盘，hud_key_of 同刀）；空组
    // 召回静默（原版无反馈）。建队快照含离场单位——召回后对死单位发令
    // 由服务器拒（demo 16 同径），客户端没有可靠死亡信号，不做本地清理
    // （假设档记源码，SOLO S6 表）
    let shift_held = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
    if !typing {
        for (i, key) in GROUP_KEYS.iter().enumerate() {
            if keys.just_pressed(*key) {
                if ctrl_held {
                    if !renderer.selection.is_empty() {
                        if shift_held {
                            selection::append_group(groups, i, &renderer.selection);
                        } else {
                            selection::assign_group(groups, i, &renderer.selection);
                        }
                    }
                } else if !groups[i].is_empty() {
                    renderer.select(groups[i].clone());
                }
                break; // 一帧只认一键（与布防循环同律）
            }
        }
    }

    let Some(sc) = scene.as_ref() else { return };
    let cursor = windows.single().ok().and_then(cursor_screen);

    // —— Ctrl+Q/W/E/R 学技能（真人操作链第二刀）：学习无目标形态，修饰键
    // 直接落令、不进布防姿态（上方布防循环已排除 Ctrl）。面板档是提示级
    // 门（槽位有技能码且点数>0），最终裁决在引擎——点数/等级上限/要求
    // 等级不满足即静默丢（拒因回执是 169 台账的余量）——
    if ctrl_held {
        for key in [KeyCode::KeyQ, KeyCode::KeyW, KeyCode::KeyE, KeyCode::KeyR] {
            if !typing && keys.just_pressed(key) {
                if let Some(order) = hud_key_of(key)
                    .and_then(|k| view.panel.as_ref().and_then(|p| input::learn_hud_key(p, k)))
                {
                    submit(renderer, Some(sc), orders, note, orders_sent, order);
                }
                break; // 一帧只认一键（与布防循环同律）
            }
        }
    }

    // —— 小地图点击路由（先于世界判定）：面板内左键 = 跳镜头、右键 =
    // 对该点发移动令（RTS 惯例）；两键都吞——面板上的点绝不能经
    // screen_to_world 落到世界去（那会点到地图角落）——
    let mut on_minimap = false;
    if let Some(p) = cursor {
        let scale = windows.single().map(|w| w.scale_factor()).unwrap_or(1.0);
        let rect = minimap::panel_rect_physical(vp, scale);
        if minimap::hit(rect, p) {
            on_minimap = true;
            let world = minimap::panel_to_world(&bounds, minimap::panel_point(rect, p, scale));
            if mouse.just_pressed(MouseButton::Left) {
                // 手动跳镜头 = 解除跟随（与 WASD 平移同语义）
                renderer.follow_hero = false;
                renderer.camera.center = world;
                renderer.camera.clamp_to(vp, &bounds);
            } else if mouse.just_pressed(MouseButton::Right) {
                if let Some(h) = renderer.hero {
                    let order = Order::Move {
                        unit: h,
                        x: quant::encode_pos(world[0]),
                        y: quant::encode_pos(world[1]),
                    };
                    submit(renderer, Some(sc), orders, note, orders_sent, order);
                }
            }
        }
    }

    // —— 商店面板命中（先于世界判定，同小地图纪律）：面板开着且光标在
    // 面板上 → 左键按行下单（BuyItem）、右键吞掉；都不落到世界 ——
    let mut on_shop_panel = false;
    if let Some(p) = cursor {
        if let Some(shop) = *shop_open {
            let scale = windows.single().map(|w| w.scale_factor()).unwrap_or(1.0);
            let rect = shop::panel_rect_physical(vp, scale);
            if shop::hit(rect, p) {
                on_shop_panel = true;
                if mouse.just_pressed(MouseButton::Left) {
                    let row = shop::row_at(rect, p, scale);
                    let order = row.and_then(|row| {
                        view.shops.get(&shop).and_then(|es| {
                            shop::buy_order(
                                es,
                                row,
                                shop,
                                shop::shop_buyer(view, renderer.hero, shop),
                            )
                        })
                    });
                    if let Some(order) = order {
                        submit(renderer, Some(sc), orders, note, orders_sent, order);
                    }
                }
            }
        }
    }

    // —— HUD 格命中（先于世界判定，同小地图/商店纪律）：光标在技能/
    // 物品格上 → 左键 = 按该格热键布防（与 QWER/1-6 键盘**同一解析路径**
    // input::arm_hud_key——原版「点格=用」语义；空格/空面板 None 静默），
    // 右键吞——格上的点绝不能穿透到世界（那会打到地图角落发令/误选）
    let mut on_hud_slot = false;
    if let Some(p) = cursor {
        let hit_key = hud_slots
            .iter()
            .find(|(_, node, transform)| node.contains_point(**transform, Vec2::new(p[0], p[1])))
            .map(|(s, _, _)| s.0);
        if let Some(key) = hit_key {
            on_hud_slot = true;
            if mouse.just_pressed(MouseButton::Left) {
                if let Some(arm) = view
                    .panel
                    .as_ref()
                    .and_then(|p| input::arm_hud_key(p, cast_shapes.as_ref(), key))
                {
                    *attack_move_armed = false;
                    *cast_armed = Some(arm);
                }
            }
        }
    }

    // 左键（布防路由优先级：施法 > 攻击移动 > 框选/点选）：布防中的令
    // 在**按下**时落、不进拖拽状态机；普通点击 down 只记起点、**up 结算**——
    // 位移 ≥ MARQUEE_DRAG_PX = 框选己方单位，否则 = 点选（Shift/Ctrl 加减
    // 选、双击同类）。down/up 两段式是框选手感的地基：按下即选会把拖框
    // 起点的单位先选中再被框选覆盖，原版是纯 up 结算
    if !on_minimap && !on_shop_panel && !on_hud_slot && mouse.just_pressed(MouseButton::Left) {
        if let Some(p) = cursor {
            if let Some(arm) = *cast_armed {
                // 施法代表 = 子组首领（W1 余量：多选时施法对领队单发，
                // 与右键/空格的全体受令正交——原版施法是首领令）
                let leader =
                    selection::cast_leader(&renderer.selection, &view.units, renderer.hero);
                // Unit 形点空地返回 None → 布防保持（cast_command 内裁）
                if let Some(order) = input::cast_command(sc, p, leader, &arm) {
                    *cast_armed = None;
                    submit(renderer, Some(sc), orders, note, orders_sent, order);
                    // 施法令不播 Yes 系应答：技能声走 AnimSounds 线（AUDIO §4.6）
                }
            } else if *attack_move_armed {
                let units =
                    selection::command_units(&renderer.selection, &view.units, renderer.hero);
                let batch = input::attack_move_for(sc, p, &units);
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
            } else if !on_minimap && !on_shop_panel && !on_hud_slot {
                // 点选（up 结算）：Shift toggle / Ctrl 只加 / 双击同类
                let sel = input::select(sc, b);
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

    // 右键：对敌攻击，对地移动；任何布防中则右键视为取消布防（发常规令）。
    // 落点标记在本地立刻画出来——命令要下一个 tick 才生效，这段时间
    // 没有任何反馈会让人以为没点上。S6-W1 多选：己方选择全体受令
    // （一条 TCP 消息带全批）
    if !on_minimap && !on_shop_panel && !on_hud_slot && mouse.just_pressed(MouseButton::Right) {
        *attack_move_armed = false;
        *cast_armed = None;
        if let Some(p) = cursor {
            let units = selection::command_units(&renderer.selection, &view.units, renderer.hero);
            let batch = input::command_for(sc, p, &units);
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
    }

    // 空格：停止（多选全体）。WASD 已经占用了 S，所以停止键让给空格
    if !typing && keys.just_pressed(KeyCode::Space) {
        let units = selection::command_units(&renderer.selection, &view.units, renderer.hero);
        let batch = input::stop_for(&units);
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

    // F：回到自己的英雄并把镜头跟随打开（F1 的自创同义键，见上）
    if !typing && keys.just_pressed(KeyCode::KeyF) {
        renderer.follow_hero = true;
        if let Some(h) = renderer.hero {
            if let Some(sp) = sc.entity(h) {
                renderer.snap_to(sp.world);
            }
        }
    }
}
