//! Bevy 窗口：把 [`crate::scene::Scene`] 搬上屏幕。
//!
//! # 为什么这一层这么薄
//!
//! 所有几何、剔除、飘字生命周期都在 [`crate::scene`] 里算完了，
//! 这里只做三件事：**收帧 → 调 `Renderer::update` → 把结果同步成 ECS 实体**。
//! 好处是窗口里看到的东西和 headless 出的 PNG 逐像素同源，
//! 画面不对时能立刻判断是"推导错了"还是"上屏错了"。
//!
//! # 线程边界
//!
//! 网络在别的线程（tokio），Bevy 在主线程，两者只通过 `std::sync::mpsc` 交接。
//! 所以这里既不需要 async，也不需要给 Bevy 塞 tokio runtime——
//! `Client`/`ServerMsg` 在另一侧，本 crate 连 `w3net` 都不依赖。

use std::sync::mpsc::{Receiver, Sender};

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::render::view::screenshot::{save_to_disk, Screenshot};

use w3proto::{ClientView, EntityId, Order, PlayerId, ServerMsg};

use crate::camera::Camera;
use crate::color::Rgba;
use crate::scene::{Renderer, Scene, Shape};
use crate::terrain::TerrainImage;

/// 上屏参数
pub struct WatchConfig {
    pub viewport: [f32; 2],
    pub title: String,
    /// 初始缩放（缺省用 [`Camera::DEFAULT_SCALE`]）
    pub scale: Option<f32>,
    /// 自己是谁（HUD 显示用；也让相机知道该跟谁）
    pub player: PlayerId,
    pub hero: EntityId,
    pub tick_rate: u32,
    /// 无人值守验收：开窗 `at` 秒后截图到 `path`，随即退出。
    ///
    /// 存在的理由是"窗口画得对不对"没法靠 CI 断言——把截图落盘后
    /// 人（或另一个程序）可以拿它和 headless 出的帧比对。
    pub shot: Option<ShotPlan>,
}

/// 截图计划
#[derive(Debug, Clone)]
pub struct ShotPlan {
    pub at: f32,
    pub path: std::path::PathBuf,
}

/// 与网络线程共享的通道 + 纯逻辑状态。**非 Send**，用 NonSend 资源挂进 App。
struct Viewer {
    frames: Receiver<ServerMsg>,
    /// 上行命令通道。窗口目前是**观战**用途，还没接"点地移动"的拾取，
    /// 所以暂时只持有不发；接输入时从这里 `send`。
    #[allow(dead_code)]
    orders: Sender<Vec<Order>>,
    view: ClientView,
    renderer: Renderer,
    scene: Option<Scene>,
    /// 距上一帧的秒数（超过 1s 视为断流，trace 里看得见）
    since_frame: f32,
    shot: Option<ShotPlan>,
    /// 截图后的计时（等文件真正落盘再退出）
    shot_done_at: Option<f32>,
    elapsed: f32,
}

/// 标记：所有由场景推导出来的实体，每帧整体重建
#[derive(Component)]
struct UnitSprite;

/// 标记：地形底图（只建一次）
#[derive(Component)]
struct TerrainSprite;

/// 左上角状态栏
#[derive(Component)]
struct HudLine;

/// 圆形遮罩贴图（64×64 白色 + alpha）。一次生成、所有圆形实体共用，
/// 靠 Sprite 的 color 染色——比给每个单位各生成一张图省得多。
#[derive(Resource)]
struct CircleTex(Handle<Image>);

/// 生成抗锯齿的白色圆盘。边缘按到圆心的距离做 1px 过渡，
/// 否则放大后是一圈肉眼可见的锯齿。
fn circle_image(px: u32) -> Image {
    let mut data = vec![0u8; (px * px * 4) as usize];
    let r = px as f32 * 0.5;
    for y in 0..px {
        for x in 0..px {
            let dx = x as f32 + 0.5 - r;
            let dy = y as f32 + 0.5 - r;
            let d = (dx * dx + dy * dy).sqrt();
            let a = ((r - d).clamp(0.0, 1.0) * 255.0) as u8;
            let i = ((y * px + x) * 4) as usize;
            data[i..i + 4].copy_from_slice(&[255, 255, 255, a]);
        }
    }
    Image::new(
        Extent3d {
            width: px,
            height: px,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
    )
}

/// 把 [`Rgba`] 换成 Bevy 颜色。用 sRGB 字节直传：
/// 底图是 sRGB 编码的，中间任何一次"当线性处理"都会让画面发白。
fn to_color(c: Rgba) -> Color {
    Color::srgba_u8(c.r, c.g, c.b, c.a)
}

fn image_from_rgba(t: &TerrainImage) -> Image {
    Image::new(
        Extent3d {
            width: t.width,
            height: t.height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        t.rgba.clone(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
    )
}

/// 起窗口并阻塞到退出。`frames` 由网络线程喂，`orders` 反向送出。
pub fn run(
    cfg: WatchConfig,
    terrain: TerrainImage,
    frames: Receiver<ServerMsg>,
    orders: Sender<Vec<Order>>,
) {
    let viewport = cfg.viewport;
    let mut renderer = Renderer::from_image(terrain, viewport);
    renderer.hero = Some(cfg.hero);
    renderer.me = Some(cfg.player);
    if let Some(s) = cfg.scale {
        renderer.camera.scale = s.clamp(Camera::MIN_SCALE, Camera::MAX_SCALE);
    }

    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: cfg.title.clone(),
            resolution: bevy::window::WindowResolution::new(viewport[0] as u32, viewport[1] as u32),
            ..default()
        }),
        ..default()
    }))
    .insert_non_send(Viewer {
        frames,
        orders,
        view: ClientView::new(),
        renderer,
        scene: None,
        since_frame: 0.0,
        shot: cfg.shot,
        shot_done_at: None,
        elapsed: 0.0,
    })
    .add_systems(Startup, setup)
    .add_systems(
        Update,
        (
            pump_frames,
            sync_units,
            update_hud,
            sync_camera,
            handle_input,
            trace,
            auto_shot,
        )
            .chain(),
    )
    .run();
}

/// 到点截图并退出。截图是异步落盘的，所以拍完再等半秒才 exit——
/// 直接退会把还没写完的文件截断成 0 字节。
fn auto_shot(
    mut viewer: NonSendMut<Viewer>,
    time: Res<Time>,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
) {
    viewer.elapsed += time.delta_secs();

    if let Some(at) = viewer.shot_done_at {
        if viewer.elapsed - at > 0.6 {
            exit.write(AppExit::Success);
        }
        return;
    }
    let Some(plan) = viewer.shot.clone() else {
        return;
    };
    if viewer.elapsed < plan.at {
        return;
    }
    commands
        .spawn(Screenshot::primary_window())
        .observe(save_to_disk(plan.path));
    viewer.shot_done_at = Some(viewer.elapsed);
}

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>, viewer: NonSend<Viewer>) {
    commands.spawn(Camera2d);
    commands.insert_resource(CircleTex(images.add(circle_image(64))));
    // HUD：一行等宽字。用绝对定位贴在左上角，不参与相机变换
    commands.spawn((
        HudLine,
        Text::new("connecting..."),
        TextFont {
            font_size: FontSize::Px(15.0),
            ..default()
        },
        TextColor(Color::srgb(0.92, 0.92, 0.88)),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(8.0),
            left: Val::Px(10.0),
            ..default()
        },
    ));
    // 底部操作提示（一次性，不逐帧更新）
    commands.spawn((
        Text::new("WASD pan   wheel zoom   space follow   Esc quit"),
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
    let t = &viewer.renderer.terrain;
    let handle = images.add(image_from_rgba(t));
    let center = t.bounds.center();
    commands.spawn((
        TerrainSprite,
        Sprite {
            image: handle,
            custom_size: Some(Vec2::new(t.bounds.width(), t.bounds.height())),
            ..default()
        },
        // 远在实体之后
        Transform::from_xyz(center[0], center[1], -100.0),
    ));
}

/// 收帧 → 推进场景。一帧里可能积压多条消息（窗口卡顿/后台挂起），
/// 全部吃掉再画：只画最新状态，中间过程没有保留价值。
fn pump_frames(mut viewer: NonSendMut<Viewer>, time: Res<Time>) {
    let mut got = false;
    while let Ok(msg) = viewer.frames.try_recv() {
        viewer.view.apply(&msg);
        got = true;
    }
    let dt = time.delta_secs().min(0.1); // 卡顿后不要一次跳太远
                                         // 拆开借用：viewer 的 view 与 renderer 得同时可变
    let Viewer { view, renderer, .. } = &mut *viewer;
    let scene = if got {
        renderer.update(view, dt)
    } else {
        renderer.tick_effects(view, dt)
    };
    viewer.scene = Some(scene);
    // 服务器 20Hz、渲染 60fps：空帧是常态，只有连续无帧才是断流
    if got {
        viewer.since_frame = 0.0;
    } else {
        viewer.since_frame += dt;
    }
}

/// 每帧整体重建实体。数量在几十的量级，重建比维护增量映射更不容易出错；
/// 真到几百单位再换成"按 id 复用"，那时才有性能理由。
fn sync_units(
    mut commands: Commands,
    viewer: NonSend<Viewer>,
    circle: Option<Res<CircleTex>>,
    existing: Query<Entity, With<UnitSprite>>,
) {
    for e in &existing {
        commands.entity(e).despawn();
    }
    let Some(scene) = &viewer.scene else { return };
    // 全部尺寸换算成世界单位：场景里的 size_px 是屏幕像素，
    // 除以 scale 就是它在世界里该占多大。相机缩放时单位跟着放大，正确。
    let inv = 1.0 / scene.camera.scale.max(1e-4);
    let circle_img = circle.map(|c| c.0.clone());

    for s in &scene.entities {
        // z 用 y 反序：南边（y 小）压住北边，和等距视角的遮挡直觉一致
        let z = -s.world[1] * 0.001;
        let size = s.size_px.max(2.0) * inv;

        // 描边：底层放一块略大的同形状，露出 3 屏幕像素的边
        if let Some(oc) = s.outline {
            let pad = 3.0 * inv * 2.0;
            commands.spawn((
                UnitSprite,
                Sprite {
                    image: match s.shape {
                        Shape::Circle => circle_img.clone().unwrap_or_default(),
                        Shape::Square => Handle::default(),
                    },
                    color: to_color(oc),
                    custom_size: Some(Vec2::splat(size + pad)),
                    ..default()
                },
                Transform::from_xyz(s.world[0], s.world[1], z - 0.0001),
            ));
        }

        commands.spawn((
            UnitSprite,
            Sprite {
                image: match s.shape {
                    Shape::Circle => circle_img.clone().unwrap_or_default(),
                    Shape::Square => Handle::default(),
                },
                color: to_color(s.fill),
                custom_size: Some(Vec2::splat(size)),
                ..default()
            },
            Transform::from_xyz(s.world[0], s.world[1], z),
        ));

        // 血条：与 headless 光栅化用同一套几何（宽 = size 夹到 16..96 屏幕像素，
        // 高 4，间隙 4），否则窗口和截图对比时永远差几个像素，看不出是谁错了
        if !s.show_hp_bar {
            continue;
        }
        let bar_w = s.size_px.clamp(16.0, 96.0) * inv;
        let bar_h = 4.0 * inv;
        let bar_y = s.world[1] + s.size_px * 0.5 * inv + (4.0 + 4.0) * inv;
        let (back, fill) = Renderer::hp_colors();
        commands.spawn((
            UnitSprite,
            Sprite {
                color: to_color(back),
                custom_size: Some(Vec2::new(bar_w, bar_h)),
                ..default()
            },
            Transform::from_xyz(s.world[0], bar_y, z + 0.0002),
        ));
        if s.hp_frac > 0.0 {
            // 左对齐：中心右移 (frac-1)*w/2
            let w = bar_w * s.hp_frac;
            commands.spawn((
                UnitSprite,
                Sprite {
                    color: to_color(fill),
                    custom_size: Some(Vec2::new(w, bar_h)),
                    ..default()
                },
                Transform::from_xyz(s.world[0] + (w - bar_w) * 0.5, bar_y, z + 0.0003),
            ));
        }
    }
}

/// 逐帧刷新 HUD。放在 sync_camera 之前，保证和同帧场景对得上。
fn update_hud(viewer: NonSend<Viewer>, mut hud: Query<&mut Text, With<HudLine>>) {
    let Some(s) = &viewer.scene else { return };
    let Ok(mut text) = hud.single_mut() else {
        return;
    };
    // HUD 用 ASCII：Bevy 自带的是 FiraMono，没有中文字形，
    // 写中文会渲染成一排豆腐块。要中文就得内嵌几 MB 的字体文件，
    // 在"能看清单局状态"这个需求面前不值得。
    let me =
        s.me.map(|p| format!("P{p} {}", if p / 3 == 0 { "west" } else { "east" }))
            .unwrap_or_else(|| "spectator".to_string());
    let hero = s
        .hero
        .map(|h| format!("#{h}"))
        .unwrap_or_else(|| "-".to_string());
    let over = match s.game_over {
        Some(w) => format!("  |  {} wins", if w == 0 { "west" } else { "east" }),
        None => String::new(),
    };
    text.0 = format!(
        "tick {}  |  {}  |  hero {}  |  {} in view ({} culled){}",
        s.tick,
        me,
        hero,
        s.entities.len(),
        s.culled,
        over
    );
}

fn sync_camera(
    viewer: NonSend<Viewer>,
    mut cam: Query<(&mut Transform, &mut Projection), With<Camera2d>>,
    _windows: Query<&mut Window>,
) {
    let Some(scene) = &viewer.scene else { return };
    let Ok((mut t, mut proj)) = cam.single_mut() else {
        eprintln!("[w3render] 找不到 Camera2d，画面会是空的");
        return;
    };
    t.translation.x = scene.camera.center[0];
    t.translation.y = scene.camera.center[1];
    if let Projection::Orthographic(p) = &mut *proj {
        // Bevy 的 scale 是"一个窗口像素覆盖多少世界单位"，与我们的 scale 互为倒数
        p.scale = 1.0 / scene.camera.scale.max(1e-4);
    }
}

/// 帧率/状态诊断：只在开启 `W3RENDER_TRACE` 时输出，
/// 避免正常游玩时刷屏；出了问题能一眼看到"是没帧还是没画"
fn trace(viewer: NonSend<Viewer>, time: Res<Time>, mut last: Local<f32>) {
    if std::env::var_os("W3RENDER_TRACE").is_none() {
        return;
    }
    *last += time.delta_secs();
    if *last < 1.0 {
        return;
    }
    *last = 0.0;
    match &viewer.scene {
        Some(s) => eprintln!(
            "[trace] tick {} 实体 {} 剔除 {} 相机 ({:.0},{:.0}) scale {:.3} 视口 {:.0}×{:.0} 无帧 {:.1}s",
            s.tick,
            s.entities.len(),
            s.culled,
            s.camera.center[0],
            s.camera.center[1],
            s.camera.scale,
            s.viewport[0],
            s.viewport[1],
            viewer.since_frame
        ),
        None => eprintln!("[trace] 还没有场景（一帧都没收到）"),
    }
}

/// 键盘/滚轮：WASD 平移（同时关掉跟随）、滚轮缩放、空格切跟随、Esc 退出
fn handle_input(
    mut viewer: NonSendMut<Viewer>,
    keys: Res<ButtonInput<KeyCode>>,
    mut wheel: MessageReader<bevy::input::mouse::MouseWheel>,
    mut exit: MessageWriter<AppExit>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
        return;
    }
    let vp = viewer.renderer.viewport;
    let bounds = viewer.renderer.bounds;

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
    if pan != Vec2::ZERO {
        // 手动平移视为"我要自己看"，自动解除跟随，否则下一帧就被拉回去
        viewer.renderer.follow_hero = false;
        let step = 900.0 / viewer.renderer.camera.scale.max(0.01) * 0.02;
        viewer.renderer.camera.center[0] += pan.x * step.max(8.0);
        viewer.renderer.camera.center[1] += pan.y * step.max(8.0);
        viewer.renderer.camera.clamp_to(vp, &bounds);
    }
    if keys.just_pressed(KeyCode::Space) {
        viewer.renderer.follow_hero = !viewer.renderer.follow_hero;
    }
    for ev in wheel.read() {
        if ev.y.abs() < f32::EPSILON {
            continue;
        }
        let factor = if ev.y > 0.0 { 1.15 } else { 1.0 / 1.15 };
        let anchor = [vp[0] * 0.5, vp[1] * 0.5];
        viewer.renderer.camera.zoom_at(factor, anchor, vp, &bounds);
    }
}
