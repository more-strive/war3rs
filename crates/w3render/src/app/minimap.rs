//! 小地图（3.14 余量）：左下角面板——地形缩略 + 实体点 + 相机视野框。
//!
//! # 信息边界
//!
//! 面板上画的实体来自 `Scene`（由 `ClientView` 推导）——服务器已按迷雾
//! 过滤过的下行流，这里**不做任何额外的可见性推演**（残影点也是服务器
//! 明确下发的"最后所见"），小地图与主画面同权，零泄漏面。
//!
//! # 坐标口径（三套，换算点全部收在本文件）
//!
//! - **世界**：y 向上，`Bounds` 界定；
//! - **面板**：面板内像素，左上原点 y 向下（UI 习惯）——实体点/视野框
//!   作为面板根的**绝对定位子节点**（Bevy UI 的 Absolute 相对父级）；
//! - **物理屏幕**：输入层口径（左上原点、物理像素，含 DPI 因子）——
//!   UI 布局用逻辑像素，命中判定用物理像素，[`panel_rect_physical`]
//!   是两套之间唯一的换算点。
//!
//! 输入语义（RTS 惯例，接线在 `app/input.rs`）：面板内**左键 = 跳镜头**、
//! **右键 = 对该点发移动令**（与主画面右键同一条 `submit` 路径）；两键
//! 都吞掉——落在面板上的点击绝不该经 `screen_to_world` 换算成世界点击
//! （那会点到地图角落去）。

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::ui::BorderColor;

use crate::camera::Bounds;
use crate::scene::{Scene, Sprite};

use super::hud::BAR_HEIGHT;
use super::layout;
use super::Viewer;

/// 面板宽（逻辑像素）。原版矩形腔：Tile01 显示区 327.7px 宽（512 texels
/// × 0.64）里透明腔 276 texels → 176.6 ≈ 176
pub(crate) const MM_W: f32 = 176.0;
/// 面板高（逻辑像素）。腔高 236 texels × 0.511（fdf 显示 180px／352 行）
/// → 120.7 ≈ 121——引擎把方形地形纵向压进腔，原版观感即微宽
pub(crate) const MM_H: f32 = 121.0;
/// 面板距窗口左缘/命令栏上缘的留白（逻辑像素）。pub(crate)：聊天日志行的避让几何用（233 刀起）
pub(crate) const MM_MARGIN: f32 = 10.0;

// —— 真图框（ConsoleTexture01 石垛环拼；265 刀方洞 → 本刀原生矩形腔）———
//
// Tile01（512×512）即小地图块（fdf 底带锚 BOTTOMLEFT；实拍兽人 UI 左下
// 角对证）：石垛顶梁 y192-276、左墙 x0-20、透明腔 x20-296×y276-512
// （腔内引擎画地形——真图侧只取框料）。原版腔本就是 276×236 矩形：环
// 直接按原生腔直拼（墙源 y276-512 恰 236 行，无需补料），右墙列镜像；
// 挂载双轴缩放（SX/SY 各按 fdf 显示比）扣在 176×121 面板上。

/// Tile01 原生边长（`with_minimap_frame` 闸据此拦异形）
pub(crate) const MM_TILE: u32 = 512;
/// 环源几何（Tile01 texel，像素级扫描定案）：洞 276×236、梁高 84、
/// 墙厚 20、底条高 16（梁下段实心石，扫描 y256-272 全宽实心）
const SRC_HOLE_W: u32 = 276;
const SRC_HOLE_H: u32 = 236;
const SRC_BEAM_H: u32 = 84;
const SRC_WALL: u32 = 20;
const SRC_BOTTOM_H: u32 = 16;
/// 环到面板的双轴缩放：X=176/276；Y=121/236≈0.513（引擎 fdf 显示比
/// 0.511 同族——石纹纵向略密，与原版屏上观感一致）
const RING_SX: f32 = MM_W / SRC_HOLE_W as f32;
const RING_SY: f32 = MM_H / SRC_HOLE_H as f32;

// —— 纯换算（无 Bevy 依赖，单测锁口径） ——————————————————

/// 世界坐标 → 面板内像素（左上原点、y 向下——世界 y 向上故翻转）
pub(crate) fn world_to_panel(bounds: &Bounds, world: [f32; 2]) -> [f32; 2] {
    let w = (bounds.max[0] - bounds.min[0]).max(1e-3);
    let h = (bounds.max[1] - bounds.min[1]).max(1e-3);
    [
        (world[0] - bounds.min[0]) / w * MM_W,
        (1.0 - (world[1] - bounds.min[1]) / h) * MM_H,
    ]
}

/// 面板内像素 → 世界坐标（`world_to_panel` 的逆；面板点越界钳回边界内）
pub(crate) fn panel_to_world(bounds: &Bounds, p: [f32; 2]) -> [f32; 2] {
    let w = (bounds.max[0] - bounds.min[0]).max(1e-3);
    let h = (bounds.max[1] - bounds.min[1]).max(1e-3);
    [
        bounds.min[0] + (p[0] / MM_W).clamp(0.0, 1.0) * w,
        bounds.min[1] + (1.0 - (p[1] / MM_H).clamp(0.0, 1.0)) * h,
    ]
}

/// 面板在**物理像素**屏幕坐标（左上原点）的矩形 `[x0, y0, x1, y1]`。
/// `vp` = 渲染层视口（物理像素）、`scale` = 窗口 DPI 因子——UI 布局的
/// 逻辑像素 × scale 才与输入层的光标物理像素同口径
pub(crate) fn panel_rect_physical(vp: [f32; 2], scale: f32) -> [f32; 4] {
    let (s, m) = (scale, MM_MARGIN);
    let bottom = (BAR_HEIGHT + m) * s; // 面板下缘离窗口底的距离（物理 px）
    let x0 = m * s;
    let y1 = vp[1] - bottom;
    [x0, y1 - MM_H * s, x0 + MM_W * s, y1]
}

/// 物理屏幕点是否落在面板内
pub(crate) fn hit(rect: [f32; 4], p: [f32; 2]) -> bool {
    p[0] >= rect[0] && p[0] <= rect[2] && p[1] >= rect[1] && p[1] <= rect[3]
}

/// 物理屏幕点 → 面板内像素（调用方已判 [`hit`]；点被钳回面板内）
pub(crate) fn panel_point(rect: [f32; 4], p: [f32; 2], scale: f32) -> [f32; 2] {
    [
        (p[0] - rect[0]).clamp(0.0, MM_W * scale),
        (p[1] - rect[1]).clamp(0.0, MM_H * scale),
    ]
}

// —— 组件与资源 ——————————————————————————————

/// 面板根（一次性生成；实体点逐帧挂它下面）
#[derive(Component)]
pub(crate) struct MinimapPanel;

/// 实体点（逐帧重建，与 sync_units 同款节奏）
#[derive(Component)]
pub(crate) struct MinimapDot;

/// 相机视野框（一次性生成，逐帧改位置尺寸）
#[derive(Component)]
pub(crate) struct MinimapCamRect;

/// 面板根实体（spawn_minimap 登记；refresh 挂点用）
#[derive(Resource)]
pub(crate) struct MinimapRoot(pub Entity);

/// 攻击警报 ping（小地图攻击警报刀）：己方受击点 + 发生时刻（viewer
/// elapsed 域）。随逐帧重建消亡——台账只活 [`alert_active`] 窗口期
pub(crate) struct AlertPing {
    pub world: [f32; 2],
    pub at: f32,
}

/// 单脉冲时长（亮/灭各半）。3 脉冲 ≈ 1.32s——原版警报的观感节奏
/// （假设档真机核对项：脉冲数/时长/色值）
pub(crate) const ALERT_PULSE_S: f32 = 0.22;
pub(crate) const ALERT_PULSES: u32 = 3;

/// 警报仍在活跃窗（台账保留判据）
pub(crate) fn alert_active(elapsed_since: f32) -> bool {
    elapsed_since < ALERT_PULSE_S * 2.0 * ALERT_PULSES as f32
}

/// 此刻该不该亮（脉冲前半亮后半灭——blink 即「3 下」的观感）
pub(crate) fn alert_blink_on(elapsed_since: f32) -> bool {
    alert_active(elapsed_since) && ((elapsed_since / ALERT_PULSE_S) as u32).is_multiple_of(2)
}

/// 触发判据（纯函数）：仅**己方**受击 ping（原版假设档：视野内敌我交战
/// 不 ping，只有自己人挨打才报警——真机核对项）。观察位（无 me）不
/// ping；目标不在实体表（雾外/已删）不 ping
pub(crate) fn should_alert(target_team: Option<u8>, me: Option<u8>) -> bool {
    let (Some(m), Some(t)) = (me, target_team) else {
        return false;
    };
    t == m / 3
}

/// 小地图警报圈标记（随逐帧重建消亡，与 MinimapDot 同生命周期）
#[derive(Component)]
pub(crate) struct MinimapAlert;

/// 生成小地图面板（setup 一次）。`terrain` 复用主地形贴图句柄——
/// 同一张图两个尺寸，不多占一份显存。
pub(crate) fn spawn_minimap(commands: &mut Commands, terrain: Handle<Image>) {
    let mut panel = commands.spawn((
        MinimapPanel,
        Node {
            position_type: PositionType::Absolute,
            left: layout::x(MM_MARGIN / 800.0 * 0.8),
            bottom: layout::y((BAR_HEIGHT + MM_MARGIN) / 600.0 * 0.6),
            width: layout::x(MM_W / 800.0 * 0.8),
            height: layout::y(MM_H / 600.0 * 0.6),
            border: UiRect::all(Val::Px(2.0)),
            ..default()
        },
        BorderColor::all(Color::srgba(0.55, 0.50, 0.38, 0.85)),
        BackgroundColor(Color::srgba(0.03, 0.04, 0.05, 0.9)),
    ));
    panel.with_children(|panel| {
        // 地形缩略：方形烘焙纵向压进矩形腔（原版同款观感——引擎就是把
        // 方图拉进 177×121 的腔，微宽正是真机手感）。Stretch 必须
        // 显式给：ImageNode 默认 Auto 保纵横比，方图在 176×121 节点里
        // 会信箱化居中、左右露透明带（278 冒烟 ASCII 图实录）
        panel.spawn((
            ImageNode {
                image: terrain,
                image_mode: NodeImageMode::Stretch,
                ..default()
            },
            Node {
                width: layout::x(MM_W / 800.0 * 0.8),
                height: layout::y(MM_H / 600.0 * 0.6),
                ..default()
            },
        ));
        // 相机视野框：位置尺寸逐帧改（见 refresh_minimap）
        panel.spawn((
            MinimapCamRect,
            Node {
                position_type: PositionType::Absolute,
                border: UiRect::all(Val::Px(1.5)),
                ..default()
            },
            BorderColor::all(Color::srgba(0.95, 0.95, 0.85, 0.9)),
        ));
    });
    let root = panel.id();
    commands.insert_resource(MinimapRoot(root));
}

// —— 真图框：拼环与挂载 ——————————————————————————

/// 真图框层标记（测试锚：面板下恰一张，盖实体点/视野框之上）
#[derive(Component)]
pub(crate) struct MinimapFrame;

/// 环拼（原生 texel 整数拷贝、零重采样——233 条带同法）：画布
/// 316×336 = 梁 84 + 洞 236 + 底 16，洞居中偏左上（左右墙各 20）。
/// 顶梁拷源 (0,192)-(316,276)（垛口完整，含左右角）；左墙拷源
/// x0-20×y276-512 **原生 236 行直取**（原版腔高即 236，无补料）；右墙
/// 同源**列镜像**（右块原生是按钮槽非框料，不取）；底条拷源
/// (0,256)-(316,272)（梁下段实心石，扫描 y256-272 全宽实心）。洞内
/// 不落笔——保持全透明，面板地形从洞里透出。
pub(crate) fn ring(tex: &w3formats::blp::Texture) -> Image {
    let w = (SRC_HOLE_W + 2 * SRC_WALL) as usize;
    let h = (SRC_BEAM_H + SRC_HOLE_H + SRC_BOTTOM_H) as usize;
    let src_w = tex.width as usize;
    let mut rgba = vec![0u8; w * h * 4];
    let row = |y: u32| (y as usize) * src_w * 4;
    for y in 0..SRC_BEAM_H as usize {
        let (s, d) = (row(192 + y as u32), y * w * 4);
        rgba[d..d + w * 4].copy_from_slice(&tex.rgba[s..s + w * 4]);
    }
    let wall_top = SRC_BEAM_H as usize;
    for y in 0..SRC_HOLE_H as usize {
        let sy = 276 + y as u32; // 墙源 y276-512 恰 236 行，原生直取
        for x in 0..SRC_WALL as usize {
            let si = row(sy) + x * 4;
            let li = (wall_top + y) * w * 4 + x * 4;
            rgba[li..li + 4].copy_from_slice(&tex.rgba[si..si + 4]);
            // 右墙：同一源像素镜像贴到环右缘（列序反转 x → w-1-x——
            // 源列与环列同时反转会抵消成恒等，只反转一侧）
            let ri = (wall_top + y) * w * 4 + (w - 1 - x) * 4;
            rgba[ri..ri + 4].copy_from_slice(&tex.rgba[si..si + 4]);
        }
    }
    let bottom = (SRC_BEAM_H + SRC_HOLE_H) as usize;
    for y in 0..SRC_BOTTOM_H as usize {
        let (s, d) = (row(256 + y as u32), (bottom + y) * w * 4);
        rgba[d..d + w * 4].copy_from_slice(&tex.rgba[s..s + w * 4]);
    }
    Image::new(
        Extent3d {
            width: w as u32,
            height: h as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
    )
}

/// 挂真图框（`attach_console_skin` 顺挂；缺席不进来，面板保持程序
/// 边框现状）。环洞扣准 176×121 面板：absolute 偏移 -墙厚×SX /
/// -梁高×SY，双轴缩放（SX/SY 见常量注），`ZIndex(2)` 盖实体点/相机
/// 视野框（默认 0）与地形之上；同刀把面板 2px 程序边框归零——真框
/// 到位，程序框退场（两者叠画会露双框沿）。布线在 console.rs 而非
/// app.rs：后者是 3D 单位窗占用面，本刀零改。
pub(crate) fn mount_frame(
    commands: &mut Commands,
    images: &mut Assets<Image>,
    tex: &w3formats::blp::Texture,
    root: Entity,
    panel: Entity,
) {
    let img = images.add(ring(tex));
    // 程序边框归零走 deferred（Commands 语境没有 Node 系统参数可用，
    // queue 闭包拿 EntityWorldMut 在 flush 时直改世界——同帧生效）
    commands.entity(panel).queue(|mut e: EntityWorldMut| {
        if let Some(mut node) = e.get_mut::<Node>() {
            node.border = UiRect::all(Val::Px(0.0));
        }
    });
    commands.entity(root).with_child((
        MinimapFrame,
        ImageNode {
            image: img,
            image_mode: NodeImageMode::Stretch,
            ..default()
        },
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(-(SRC_WALL as f32) * RING_SX),
            top: Val::Px(-(SRC_BEAM_H as f32) * RING_SY),
            width: Val::Px((SRC_HOLE_W + 2 * SRC_WALL) as f32 * RING_SX),
            height: Val::Px((SRC_BEAM_H + SRC_HOLE_H + SRC_BOTTOM_H) as f32 * RING_SY),
            ..default()
        },
        ZIndex(2),
    ));
}

/// 逐帧刷新：实体点整体重建 + 相机视野框改位。
/// 实体来源 `Scene`（与主画面同一份绘制清单——同权同可见性）。
pub(super) fn refresh_minimap(
    mut commands: Commands,
    mut viewer: NonSendMut<Viewer>,
    root: Option<Res<MinimapRoot>>,
    dots: Query<Entity, With<MinimapDot>>,
    pings: Query<Entity, (With<MinimapAlert>, Without<MinimapDot>)>,
    mut cam_rect: Query<&mut Node, (With<MinimapCamRect>, Without<MinimapPanel>)>,
) {
    for e in &dots {
        commands.entity(e).despawn();
    }
    for e in &pings {
        commands.entity(e).despawn();
    }
    // —— 攻击警报（小地图攻击警报刀）：事件流 gen 去重（sync 同款——
    //    events 持续到下一帧才被覆盖，帧代数只处理新到）→ 己方受击
    //    入台账（上限 8 条挤旧）；过期清理 + blink 亮相 ---
    let gen = viewer.view.deltas + viewer.view.keyframes;
    if viewer.alerts_gen != gen {
        viewer.alerts_gen = gen;
        let me = viewer.renderer.me;
        let now = viewer.elapsed;
        // 先收集后写台账——events/entities 不可变借与 alerts 可变借分离
        let mut fresh: Vec<AlertPing> = Vec::new();
        for ev in &viewer.view.events {
            if let w3proto::GameEvent::Damage { target, .. } = ev {
                let team = viewer.view.entities.get(target).map(|e| e.team);
                if should_alert(team, me) {
                    if let Some(e) = viewer.view.entities.get(target) {
                        fresh.push(AlertPing {
                            world: [e.x as f32, e.y as f32],
                            at: now,
                        });
                    }
                }
            }
        }
        viewer.alerts.extend(fresh);
        while viewer.alerts.len() > 8 {
            viewer.alerts.remove(0);
        }
    }
    let now = viewer.elapsed;
    viewer.alerts.retain(|a| alert_active(now - a.at));

    let (Some(root), Some(s)) = (root.map(|r| r.0), viewer.scene.as_ref()) else {
        return;
    };
    let bounds = &viewer.renderer.terrain.bounds;

    for e in &s.entities {
        let p = world_to_panel(bounds, e.world);
        let (size, color) = dot_style(e);
        commands.entity(root).with_child((
            MinimapDot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent((p[0] - size * 0.5) / MM_W * 100.0),
                top: Val::Percent((p[1] - size * 0.5) / MM_H * 100.0),
                width: Val::Percent(size / MM_W * 100.0),
                height: Val::Percent(size / MM_H * 100.0),
                ..default()
            },
            BackgroundColor(color),
        ));
    }
    // 警报圈：blink 亮相的 ping 画红圈（半透明——不遮小地图点位语义）
    for a in &viewer.alerts {
        if !alert_blink_on(viewer.elapsed - a.at) {
            continue;
        }
        let p = world_to_panel(bounds, a.world);
        commands.entity(root).with_child((
            MinimapAlert,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent((p[0] - 7.0) / MM_W * 100.0),
                top: Val::Percent((p[1] - 7.0) / MM_H * 100.0),
                width: Val::Percent(14.0 / MM_W * 100.0),
                height: Val::Percent(14.0 / MM_H * 100.0),
                border_radius: bevy::ui::BorderRadius::all(Val::Percent(50.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.95, 0.20, 0.15, 0.55)),
        ));
    }
    update_cam_rect(&mut cam_rect, s, bounds);
}

/// 点的尺寸与颜色：自家英雄金 > 英雄/古树 > 小兵/摆件；残影压暗
/// （与主画面 ghost 语义一致——"最后所见"照常显示，只是灰）
fn dot_style(e: &Sprite) -> (f32, Color) {
    use w3proto::EntityKind::{Ancient, Hero};
    let base = if e.is_self {
        (8.0, Color::srgb(1.0, 0.85, 0.30))
    } else {
        let big = matches!(e.kind, Hero | Ancient);
        let c = if e.team == 0 {
            Color::srgb(0.35, 0.60, 0.95)
        } else {
            Color::srgb(0.95, 0.45, 0.35)
        };
        (if big { 7.0 } else { 5.0 }, c)
    };
    if e.ghost {
        // 残影：不按阵营染色——那是一段记忆，不是实况
        (base.0, Color::srgba(0.55, 0.55, 0.55, 0.45))
    } else {
        base
    }
}

/// 相机视野框：主画面可见的世界范围 → 面板矩形。
/// 世界视野尺寸 = 视口像素 × (1/scale)（scale = 每世界单位的像素数）
fn update_cam_rect(
    q: &mut Query<&mut Node, (With<MinimapCamRect>, Without<MinimapPanel>)>,
    s: &Scene,
    bounds: &Bounds,
) {
    let Ok(mut node) = q.single_mut() else {
        return;
    };
    let w_world = s.viewport[0] / s.camera.scale.max(1e-4);
    let h_world = s.viewport[1] / s.camera.scale.max(1e-4);
    let bounds_w = (bounds.max[0] - bounds.min[0]).max(1e-3);
    let bounds_h = (bounds.max[1] - bounds.min[1]).max(1e-3);
    let w = (w_world / bounds_w * MM_W).clamp(4.0, MM_W);
    let h = (h_world / bounds_h * MM_H).clamp(4.0, MM_H);
    let c = world_to_panel(bounds, s.camera.center);
    node.left = Val::Percent((c[0] - w * 0.5).clamp(0.0, MM_W - w) / MM_W * 100.0);
    node.top = Val::Percent((c[1] - h * 0.5).clamp(0.0, MM_H - h) / MM_H * 100.0);
    node.width = Val::Percent(w / MM_W * 100.0);
    node.height = Val::Percent(h / MM_H * 100.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 警报窗边界：0 起活、1.31s 活（<1.32）、1.33s 死；blink 亮灭交替
    /// （脉冲前半亮）：0.1 亮 / 0.3 灭 / 0.5 亮
    #[test]
    fn alert_window_and_blink_schedule() {
        assert!(alert_active(0.0));
        assert!(alert_active(1.31));
        assert!(!alert_active(1.33), "3 脉冲窗 1.32s 后死");
        assert!(alert_blink_on(0.10), "首脉冲前半亮");
        assert!(!alert_blink_on(0.30), "首脉冲后半灭");
        assert!(alert_blink_on(0.50), "第二脉冲亮");
        assert!(!alert_blink_on(1.40), "窗外恒灭");
    }

    /// 触发判据：己方受击 ping（me=0 队=西 0..2；me=3 队=东 3..5）、
    /// 敌方受击不 ping、观察位不 ping、雾外目标（无 team）不 ping
    #[test]
    fn should_alert_only_own_side_hits() {
        let me_west: Option<u8> = Some(0);
        let me_east: Option<u8> = Some(3);
        // EntityState.team 二元（0 西 / 1 东）——slot/3 是映射不是队值
        assert!(should_alert(Some(0), me_west), "西队自己人（team0）受击");
        assert!(should_alert(Some(1), me_east), "东队自己人（team1）受击");
        assert!(!should_alert(Some(1), me_west), "敌方（东队）受击不 ping");
        assert!(!should_alert(Some(0), me_east), "敌方（西队）受击不 ping");
        assert!(!should_alert(Some(0), None), "观察位不 ping");
        assert!(!should_alert(None, me_west), "雾外目标不 ping");
    }

    fn bounds() -> Bounds {
        Bounds::new([0.0, 0.0], [2048.0, 2048.0])
    }

    #[test]
    fn world_panel_roundtrip_with_y_flip() {
        let b = bounds();
        // 世界西南角（原点）→ 面板左下；世界东北角 → 面板右上（y 翻转）
        assert_eq!(world_to_panel(&b, [0.0, 0.0]), [0.0, MM_H]);
        assert_eq!(world_to_panel(&b, [2048.0, 2048.0]), [MM_W, 0.0]);
        assert_eq!(world_to_panel(&b, [1024.0, 512.0]), [88.0, 90.75]);
        // 逆变换往返
        for w in [[100.0, 200.0], [1900.0, 700.0], [1024.0, 1024.0]] {
            let p = world_to_panel(&b, w);
            let back = panel_to_world(&b, p);
            assert!((back[0] - w[0]).abs() < 0.5, "{w:?} -> {p:?} -> {back:?}");
            assert!((back[1] - w[1]).abs() < 0.5, "{w:?} -> {p:?} -> {back:?}");
        }
    }

    #[test]
    fn panel_to_world_clamps_outside() {
        let b = bounds();
        assert_eq!(panel_to_world(&b, [-10.0, -10.0]), [0.0, 2048.0]);
        assert_eq!(panel_to_world(&b, [999.0, 999.0]), [2048.0, 0.0]);
    }

    #[test]
    fn panel_rect_anchors_bottom_left_above_command_bar() {
        // scale 1：面板贴命令栏上方、距左缘 10
        let r = panel_rect_physical([1280.0, 720.0], 1.0);
        let y1 = 720.0 - 128.0 - 10.0;
        assert_eq!(r, [10.0, y1 - MM_H, 10.0 + MM_W, y1]);
        // scale 2（HiDPI）：逻辑尺寸 ×2，锚点仍正确
        let r2 = panel_rect_physical([2560.0, 1440.0], 2.0);
        let y1_2 = 1440.0 - 276.0;
        assert_eq!(r2, [20.0, y1_2 - MM_H * 2.0, 20.0 + MM_W * 2.0, y1_2]);
        // 命中判定与面板内换算
        let center = [(r[0] + r[2]) * 0.5, (r[1] + r[3]) * 0.5];
        assert!(hit(r, center));
        assert!(!hit(r, [5.0, 5.0]));
        let pp = panel_point(r, center, 1.0);
        assert!((pp[0] - MM_W * 0.5).abs() < 0.5);
        assert!((pp[1] - MM_H * 0.5).abs() < 0.5);
    }

    // —— 真图框（ring 拼环 / mount_frame 布线）—————————————

    /// 合成 512×512 贴图：像素 = (x, y, 77, 255)——位置可回推
    fn mm_tile() -> w3formats::blp::Texture {
        let s = MM_TILE as usize;
        let mut rgba = vec![0u8; s * s * 4];
        for y in 0..s {
            for x in 0..s {
                let i = (y * s + x) * 4;
                rgba[i..i + 4].copy_from_slice(&[x as u8, y as u8, 77, 255]);
            }
        }
        w3formats::blp::Texture {
            width: MM_TILE,
            height: MM_TILE,
            rgba,
        }
    }

    /// 环拼几何锁：梁/墙（原生直取与右墙镜像）/底条各自来自正确的
    /// 源像素，洞内全透明（地形从洞里透出，框料不遮画面）
    #[test]
    fn ring_copies_stock_and_keeps_hole_transparent() {
        let tex = mm_tile();
        let img = ring(&tex);
        let size = img.texture_descriptor.size;
        assert_eq!(
            (size.width, size.height),
            (
                SRC_HOLE_W + 2 * SRC_WALL,
                SRC_BEAM_H + SRC_HOLE_H + SRC_BOTTOM_H
            )
        );
        let src = |x: u32, y: u32| -> [u8; 4] {
            let i = ((y * MM_TILE + x) * 4) as usize;
            tex.rgba[i..i + 4].try_into().unwrap()
        };
        let at = |x: usize, y: usize| -> [u8; 4] {
            let w = (SRC_HOLE_W + 2 * SRC_WALL) as usize;
            let i = (y * w + x) * 4;
            img.data.as_ref().unwrap()[i..i + 4].try_into().unwrap()
        };
        // 顶梁：环(0,0)←源(0,192)；环右端梁尾←源(315,275)
        assert_eq!(at(0, 0), src(0, 192));
        assert_eq!(at(315, 83), src(315, 275));
        // 左墙首行←源(0,276)；墙尾行←源(0,511)（原生 236 行直取，
        // y276-512 恰尽——无补料）
        assert_eq!(at(0, 84), src(0, 276));
        assert_eq!(at(0, (SRC_BEAM_H + SRC_HOLE_H - 1) as usize), src(0, 511));
        // 右墙列镜像：环(296,84)←源(19,276)、环(315,84)←源(0,276)
        assert_eq!(at(296, 84), src(19, 276));
        assert_eq!(at(315, 84), src(0, 276));
        // 底条：环(0,320)←源(0,256)
        assert_eq!(at(0, (SRC_BEAM_H + SRC_HOLE_H) as usize), src(0, 256));
        // 洞内全透明（洞角与中心）
        assert_eq!(at(20, 84)[3], 0);
        assert_eq!(at(158, 192)[3], 0);
        assert_eq!(at(295, 319)[3], 0);
    }

    /// 挂载布线锁：框层恰一张、absolute 扣准面板（洞 176×121 对位）、
    /// ZIndex 盖点/视野框之上、面板程序边框归零
    #[test]
    fn mount_frame_zeroes_program_border_and_covers_panel() {
        let mut world = bevy::ecs::world::World::new();
        {
            let mut commands = world.commands();
            spawn_minimap(&mut commands, Handle::<Image>::default());
        }
        world.flush();
        let root = world.resource::<MinimapRoot>().0;
        let panel = {
            let mut panels = world.query_filtered::<Entity, With<MinimapPanel>>();
            panels.single(&world).expect("面板根应已落世")
        };
        let mut images = Assets::<Image>::default();
        let tile = mm_tile();
        {
            let mut commands = world.commands();
            mount_frame(&mut commands, &mut images, &tile, root, panel);
        }
        world.flush();
        let mut frames = world.query::<(&MinimapFrame, &ZIndex, &Node)>();
        let (_, z, node) = frames.single(&world).unwrap();
        assert!(matches!(z, ZIndex(2)), "框层必须盖点/视野框之上");
        assert_eq!(node.left, Val::Px(-(SRC_WALL as f32) * RING_SX));
        assert_eq!(node.top, Val::Px(-(SRC_BEAM_H as f32) * RING_SY));
        assert_eq!(
            node.width,
            Val::Px((SRC_HOLE_W + 2 * SRC_WALL) as f32 * RING_SX)
        );
        assert_eq!(
            node.height,
            Val::Px((SRC_BEAM_H + SRC_HOLE_H + SRC_BOTTOM_H) as f32 * RING_SY)
        );
        // 洞在环内的偏移（墙厚×SX / 梁高×SY）＝框节点原点位移——洞缘
        // 恰落面板缘；SY≈引擎 0.511 纵压（265 余量②双证几何）
        assert!(((SRC_WALL as f32 * RING_SX) - 12.75).abs() < 0.01);
        assert!(((SRC_BEAM_H as f32 * RING_SY) - 43.07).abs() < 0.01);
        let mut panels = world.query_filtered::<&Node, With<MinimapPanel>>();
        let panel = panels.single(&world).unwrap();
        assert_eq!(panel.border, UiRect::all(Val::Px(0.0)), "程序边框必须归零");
    }
}
