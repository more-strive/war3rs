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

/// bevy `KeyCode` → [`HudKey`] 的机械映射（布防与学技能共用）。
/// 物品走小键盘（[`ITEM_KEYS`]）；主键盘数字归编队（select_input::GROUP_KEYS）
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
        Order::Patrol { x, y, .. } => format!("patrol ({x},{y})"),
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
        // 排队令（ADR-0017 分刀 1 补臂——2dc947c 板行第④件只落了
        // marker_point，describe 臂经零日刀收口）：内令已线编码，
        // v1 不解码只标形态（HUD 一行可读性 vs 解码复杂度——内令的
        // 完整可读描述归队列消费半边刀）
        Order::Queued { .. } => "queue".to_string(),
        // 用物品（真人操作链）：槽位是玩家视角的主键（物品解析在服务器）
        Order::UseItem { slot, target, .. } => {
            if target != 0 {
                format!("use slot {slot} -> #{target}")
            } else {
                format!("use slot {slot}")
            }
        }
        // 吃树令族（G3 交互腿穷举臂）：目标位是破坏物世界 id（下行静态
        // 册同一 id 空间）——客户端点击选树腿归渲染腿窗，先给可读形态
        Order::UseItemOnDestructable {
            slot, destructible, ..
        } => {
            format!("use slot {slot} -> tree#{destructible}")
        }
        // 拾取令族（G4 地面物品穷举臂）：目标位是 VM 句柄号（下行
        // GroundItems 同一 id 空间）
        Order::PickupItem { item, .. } => format!("pick up #{item}"),
        // 保持姿态（H 键穷举臂）
        Order::Hold { .. } => "hold".to_string(),
        // 学技能（真人操作链第二刀）：目标位是技能 4CC
        Order::LearnSkill { ability, .. } => format!("learn {:08x}", ability as u32),
        // 聊天（真人聊天链）：无目标反馈——经服务器台账与脚本世界消化
        Order::Chat { .. } => "chat".to_string(),
        // 槽位交换/丢弃（S6 物品拖拽穷举臂）：HUD 一行可读形态
        Order::SwapItemSlots { a, b, .. } => format!("swap slots {a}<->{b}"),
        Order::DropItem { slot, .. } => format!("drop slot {slot}"),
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
    learn_badges: Query<(&super::hud::LearnBadge, &ComputedNode, &UiGlobalTransform)>,
    mut exit: MessageWriter<AppExit>,
) {
    let typing = viewer.chat.is_some();
    if !typing && keys.just_pressed(KeyCode::Escape) {
        viewer.attack_move_armed = false; // 布防是可撤销的姿态，Esc 先撤再退场
        viewer.move_armed = false; // 移动布防同理（S6 热键收口）
        viewer.cast_armed = None; // 施法布防同理
        viewer.item_drag = None; // 物品拖拽同理（S6-W3）
                                 // 终局画面在场（W6a）：Esc 直退——商店面板先关分支对终局无意义
                                 // （观战者/胜者的面板都该让位给结算屏）
        if viewer.view.winner.is_none() && viewer.shop_open.take().is_some() {
            return; // 商店面板开着：Esc 先关面板（第二下才退场）
        }
        exit.write(AppExit::Success);
        return;
    }
    // A 布防攻击移动（与左移平移共存：点按布防、按住仍平移——RTS 手感惯例）
    if !typing && keys.just_pressed(KeyCode::KeyA) {
        viewer.attack_move_armed = !viewer.attack_move_armed;
        if viewer.attack_move_armed {
            viewer.move_armed = false; // 布防互斥（S6 热键收口）
        }
    }

    // M 布防移动（S6 热键收口：原版 M targeting——强制走位不攻击）。
    // 与 WASD 的 M 位无冲突（平移是 WASD+方向键，M 不在表内）
    if !typing && keys.just_pressed(KeyCode::KeyM) {
        viewer.move_armed = !viewer.move_armed;
        if viewer.move_armed {
            viewer.attack_move_armed = false; // 布防互斥
            viewer.cast_armed = None;
        }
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
                    viewer.move_armed = false;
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
        move_armed,
        cast_armed,
        item_drag,
        cast_shapes,
        view,
        shop_open,
        scoreboard_open,
        panel_hit,
        alerts,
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

    // 编队/左键选择/F1 已迁 `select_input::handle_selection`（W2a 拆分刀，
    // 链外单挂 .after(handle_input)）——面板命中三 bool 经 Viewer.panel_hit
    // 传给选择系统（本函数尾部写入）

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
    // 右键吞——格上的点绝不能穿透到世界（那会打到地图角落发令/误选）。
    // 学技「+」角标（W2a）命中优先于格布防——亮起时点格 = 学技
    // （learn_hud_key 落令，原版学技 UI 路径；Ctrl+QWER 增强保留）
    let mut on_hud_slot = false;
    if let Some(p) = cursor {
        let hit_badge = learn_badges
            .iter()
            .find(|(_, node, transform)| node.contains_point(**transform, Vec2::new(p[0], p[1])))
            .map(|(b, _, _)| b.0);
        if let Some(i) = hit_badge {
            on_hud_slot = true;
            if mouse.just_pressed(MouseButton::Left) {
                if let Some(order) = view
                    .panel
                    .as_ref()
                    .and_then(|p| input::learn_hud_key(p, HudKey::Ability(i as u8)))
                {
                    submit(renderer, Some(sc), orders, note, orders_sent, order);
                }
            }
        } else {
            let hit_key = hud_slots
                .iter()
                .find(|(_, node, transform)| {
                    node.contains_point(**transform, Vec2::new(p[0], p[1]))
                })
                .map(|(s, _, _)| s.0);
            if let Some(key) = hit_key {
                on_hud_slot = true;
                if mouse.just_pressed(MouseButton::Left) {
                    // 物品格按下：记拖拽态（S6-W3）——位移超阈值转拖拽
                    // （撤布防），未拖松手即点击布防路径（手感不变）。
                    // 空格不记（arm_hud_key 对空格答 None 同款语义）
                    if let HudKey::Item(slot) = key {
                        let occupied = view
                            .panel
                            .as_ref()
                            .is_some_and(|p| p.items.iter().any(|(s, _, _)| *s == slot));
                        if occupied {
                            *item_drag = Some(input::ItemDrag { slot, from: p });
                        }
                    }
                    if let Some(arm) = view
                        .panel
                        .as_ref()
                        .and_then(|p| input::arm_hud_key(p, cast_shapes.as_ref(), key))
                    {
                        *attack_move_armed = false;
                        *move_armed = false;
                        *cast_armed = Some(arm);
                    }
                }
            }
        }
    }

    // 面板命中三 bool → Viewer.panel_hit（select_input::handle_selection
    // 同帧读取做点击分流——拆分后两系统唯一的跨系统交接）
    *panel_hit = on_minimap || on_shop_panel || on_hud_slot;

    // —— 物品拖拽状态机（S6-W3 客户端半边）：拖动超阈值 = 拖拽成立
    // （撤布防——按下拍的 arm 让位给拖拽意图；marquee 同款 6px 判定）；
    // 松手三态裁决（另一物品格=换位/世界区=丢弃/同格或非物品面板区=
    // 取消——手滑保护）。右键/Esc 取消在各自段清态
    if let Some(drag) = *item_drag {
        let dragged = cursor.is_some_and(|c| marquee::beyond_drag(drag.from, c));
        if dragged {
            *cast_armed = None;
        }
        // 拖拽中右键 = 取消（原版语义；简化记档：世界区右键仍照发常规令
        // ——拖拽中按右键是罕见路径，v1 不挡）
        if mouse.just_pressed(MouseButton::Right) {
            *item_drag = None;
        }
        if mouse.just_released(MouseButton::Left) {
            *item_drag = None;
            if dragged {
                // 松手点命中归并：先物品格（换位），再任何面板区（取消），
                // 其余即世界（丢弃）
                let hit = cursor.and_then(|c| {
                    hud_slots
                        .iter()
                        .find(|(_, node, transform)| {
                            node.contains_point(**transform, Vec2::new(c[0], c[1]))
                        })
                        .and_then(|(s, _, _)| match s.0 {
                            HudKey::Item(b) => Some(input::ReleaseHit::ItemSlot(b)),
                            HudKey::Ability(_) => None, // 技能格 → 归并面板区
                        })
                });
                let hit = hit.unwrap_or(if on_minimap || on_shop_panel || on_hud_slot {
                    input::ReleaseHit::OtherPanel
                } else {
                    input::ReleaseHit::World
                });
                if let Some(order) = view
                    .panel
                    .as_ref()
                    .and_then(|p| input::item_drag_release(p, drag, hit))
                {
                    submit(renderer, Some(sc), orders, note, orders_sent, order);
                }
            }
            // 未拖松手 = 纯点击：按下拍的布防已生效，无需动作
        }
    }

    // 右键：对敌攻击，对地移动；任何布防中则右键视为取消布防（发常规令）。
    // 落点标记在本地立刻画出来——命令要下一个 tick 才生效，这段时间
    // 没有任何反馈会让人以为没点上。S6-W1 多选：己方选择全体受令
    // （一条 TCP 消息带全批）
    if !on_minimap && !on_shop_panel && !on_hud_slot && mouse.just_pressed(MouseButton::Right) {
        *attack_move_armed = false;
        *move_armed = false;
        *cast_armed = None;
        if let Some(p) = cursor {
            let units = selection::command_units(&renderer.selection, &view.units, renderer.hero);
            let batch = input::command_for(sc, p, &units);
            // Shift 排队（ADR-0017 分刀 4）：按住 shift 下令 = 入单位队尾
            // 路点链（原版手感：shift+右键连点走链），弹栈在 sim 完成拍。
            // 包装经既有 queued() 构造面（五族恒 Some——unwrap_or 防御）
            let shift = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);
            let batch: Vec<_> = batch
                .into_iter()
                .map(|o| {
                    if shift {
                        Order::queued(o).unwrap_or(o)
                    } else {
                        o
                    }
                })
                .collect();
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

    // H：保持姿态（多选全体；SOLO 行 118——原版 H 键）
    if !typing && keys.just_pressed(KeyCode::KeyH) {
        let units = selection::command_units(&renderer.selection, &view.units, renderer.hero);
        let batch = input::hold_for(&units);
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

    // P：巡逻（多选全体；SOLO 行 118——光标位置=巡逻目标点）
    if !typing && keys.just_pressed(KeyCode::KeyP) {
        let units = selection::command_units(&renderer.selection, &view.units, renderer.hero);
        let batch = cursor
            .map(|screen| input::patrol_for(sc, screen, &units))
            .unwrap_or_default();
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

    // 空格：跳最后事件位（S6 热键收口——原版语义：镜头直跳最近一次
    // 警报/事件发生地）。事件位真值源 = 小地图警报台账（己方受击 ping，
    // 300 警报刀）；无警报 no-op。此前空格=停止是 W1 键位重排的自创
    // 映射（WASD 占 S 的让位案），S 停止已随本刀归位（下方 S 段）
    if !typing && keys.just_pressed(KeyCode::Space) {
        if let Some(last) = alerts.last() {
            renderer.follow_hero = false; // 手动看世界，解除跟随（平移同款）
            renderer.snap_to(last.world);
        }
    }

    // S：停止（多选全体）——A 键双义先例推广：**点按**发停止令、**按住**
    // 仍下移平移（S6 热键收口：原版 S=停止归位；just_pressed 只在按下
    // 瞬间触发，与 pressed 持续平移不冲突——按下首帧的 8px 级平移无感）
    if !typing && keys.just_pressed(KeyCode::KeyS) {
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
