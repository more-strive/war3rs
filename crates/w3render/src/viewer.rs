//! 独立地图漫游窗口（M1）：免服务器，烘焙底图直接上屏。
//!
//! 与 [`crate::app`]（实时观战窗口）的区别：这里没有对局、没有网络——
//! 输入就是一张 [`TerrainImage`]，WASD/方向键平移、滚轮缩放、Esc 退出。
//! 两条窗口路径共享同一套 [`Camera`] 夹取/缩放与 RGBA→Bevy 贴图桥，
//! 漫游手感与观战窗一致。
//!
//! 无人值守验收走 `shot`（同 app 的 `--shot` 先例）：开窗 `at` 秒后截图
//! 落盘再退出——窗口画得对不对没法进 CI，落盘后人（或程序）可比对。

use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};

use crate::app::tex::image_from_rgba;
use crate::app::ShotPlan;
use crate::camera::{Bounds, Camera};
use crate::terrain::TerrainImage;

/// 漫游窗口参数
pub struct ViewerConfig {
    pub title: String,
    pub viewport: [f32; 2],
    /// 初始缩放（像素/世界单位；缺省取"整图入画"与 [`Camera::DEFAULT_SCALE`] 较大者）
    pub scale: Option<f32>,
    pub shot: Option<ShotPlan>,
}

/// 漫游状态（非 Send——Camera 纯逻辑态，主线程独占，NonSend 挂进 App）
struct Roam {
    camera: Camera,
    bounds: Bounds,
    viewport: [f32; 2],
    shot: Option<ShotPlan>,
    shot_done_at: Option<f32>,
    elapsed: f32,
}

/// 起窗口并阻塞到退出。`terrain` 来自 [`crate::bake_with_art`]/
/// [`crate::bake`]（调用方决定真贴图还是程序配色）
pub fn run(cfg: ViewerConfig, terrain: TerrainImage) {
    let bounds = terrain.bounds;
    let fit =
        (cfg.viewport[0] / bounds.width().max(1.0)).max(cfg.viewport[1] / bounds.height().max(1.0));
    let scale = cfg
        .scale
        .map(|s| s.clamp(Camera::MIN_SCALE, Camera::MAX_SCALE))
        .unwrap_or_else(|| Camera::DEFAULT_SCALE.max(fit).min(Camera::MAX_SCALE));
    let camera = Camera::new(bounds.center(), scale);

    let center = bounds.center();
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: cfg.title.clone(),
            resolution: bevy::window::WindowResolution::new(
                cfg.viewport[0] as u32,
                cfg.viewport[1] as u32,
            ),
            ..default()
        }),
        ..default()
    }))
    .insert_non_send(Roam {
        camera,
        bounds,
        viewport: cfg.viewport,
        shot: cfg.shot,
        shot_done_at: None,
        elapsed: 0.0,
    })
    .add_systems(
        Startup,
        move |mut commands: Commands, mut images: ResMut<Assets<Image>>| {
            commands.spawn(Camera2d);
            // 底图：整张世界矩形原样铺开（z=0，无实体压层）
            let handle = images.add(image_from_rgba(&terrain));
            commands.spawn((
                Sprite {
                    image: handle,
                    custom_size: Some(Vec2::new(bounds.width(), bounds.height())),
                    ..default()
                },
                Transform::from_xyz(center[0], center[1], 0.0),
            ));
            // 底部操作提示（一次性）
            commands.spawn((
                Text::new("WASD/arrows pan   wheel zoom   Esc quit"),
                TextFont {
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(Color::srgba(0.85, 0.85, 0.8, 0.55)),
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(8.0),
                    left: Val::Px(10.0),
                    ..default()
                },
            ));
        },
    )
    .add_systems(Update, (roam_input, sync_camera, auto_shot).chain())
    .run();
}

/// 平移/缩放/Esc。手感与观战窗同源：同 [`Camera::clamp_to`]/[`Camera::zoom_at`]。
fn roam_input(
    mut roam: NonSendMut<Roam>,
    keys: Res<ButtonInput<KeyCode>>,
    mut wheel: MessageReader<bevy::input::mouse::MouseWheel>,
    mut exit: MessageWriter<AppExit>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
        return;
    }
    let mut pan = Vec2::ZERO;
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
    // 解构拆借用（NonSendMut 单智能指针下跨字段互斥——app/input 同手法）
    let Roam {
        camera,
        viewport,
        bounds,
        ..
    } = &mut *roam;
    if pan != Vec2::ZERO {
        let step = 900.0 / camera.scale.max(0.01) * 0.02;
        camera.center[0] += pan.x * step.max(8.0);
        camera.center[1] += pan.y * step.max(8.0);
        camera.clamp_to(*viewport, bounds);
    }
    for ev in wheel.read() {
        if ev.y.abs() < f32::EPSILON {
            continue;
        }
        let factor = if ev.y > 0.0 { 1.15 } else { 1.0 / 1.15 };
        let anchor = [viewport[0] * 0.5, viewport[1] * 0.5];
        camera.zoom_at(factor, anchor, *viewport, bounds);
    }
}

/// 相机态 → Bevy 相机（与 app::sync_camera 同一双射：平移=中心、缩放=倒数 scale）
fn sync_camera(
    roam: NonSend<Roam>,
    mut cam: Query<(&mut Transform, &mut Projection), With<Camera2d>>,
) {
    let Ok((mut t, mut proj)) = cam.single_mut() else {
        eprintln!("[w3render] 找不到 Camera2d，画面会是空的");
        return;
    };
    t.translation.x = roam.camera.center[0];
    t.translation.y = roam.camera.center[1];
    if let Projection::Orthographic(p) = &mut *proj {
        p.scale = 1.0 / roam.camera.scale.max(1e-4);
    }
}

/// 到点截图并退出（截图异步落盘，等半秒再 exit 防截断——同 app::auto_shot）
fn auto_shot(
    mut roam: NonSendMut<Roam>,
    time: Res<Time>,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
) {
    roam.elapsed += time.delta_secs();
    if let Some(at) = roam.shot_done_at {
        if roam.elapsed - at > 0.6 {
            exit.write(AppExit::Success);
        }
        return;
    }
    let Some(plan) = roam.shot.clone() else {
        return;
    };
    if roam.elapsed < plan.at {
        return;
    }
    commands
        .spawn(Screenshot::primary_window())
        .observe(save_to_disk(plan.path));
    roam.shot_done_at = Some(roam.elapsed);
}
