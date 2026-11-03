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
use crate::color::{self, Rgba};
use crate::input;
use crate::scene::{MarkerKind, Renderer, Scene, Shape};
use crate::terrain::TerrainImage;

/// 上屏参数
pub struct WatchConfig {
    pub viewport: [f32; 2],
    pub title: String,
    /// 初始缩放（缺省用 [`Camera::DEFAULT_SCALE`]）
    pub scale: Option<f32>,
    /// 自己是谁（HUD 显示用）。观察位传 None——HUD 落到现成的 "spectator" 分支
    pub player: Option<PlayerId>,
    /// 自己的英雄（相机跟随/开局选中/输入拦截的锚点）。观察位传 None：
    /// 下游全部已是 Option 路径（无金描边、无开局选中、不发命令）
    pub hero: Option<EntityId>,
    pub tick_rate: u32,
    /// 无人值守验收：开窗 `at` 秒后截图到 `path`，随即退出。
    ///
    /// 存在的理由是"窗口画得对不对"没法靠 CI 断言——把截图落盘后
    /// 人（或另一个程序）可以拿它和 headless 出的帧比对。
    pub shot: Option<ShotPlan>,
    /// 无人值守演示：没有人在键盘前时，用它证明"输入 → 命令 → 服务器 → 画面"
    /// 这条链路是通的（`--shot` 拍下来的画面里能同时看到选中圆盘、落点标记、
    /// 英雄真的动了）。走的是与真实鼠标**同一批函数**，不是专用捷径。
    pub demo: bool,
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
    /// 上行命令通道：网络线程每轮取空，自己按 ack_tick 打包发出
    orders: Sender<Vec<Order>>,
    view: ClientView,
    renderer: Renderer,
    scene: Option<Scene>,
    /// 距上一帧的秒数（超过 1s 视为断流，trace 里看得见）
    since_frame: f32,
    /// 最近一条上行命令的可读描述 + 已显示时长（秒）。
    /// 命令要下一个 tick 才生效，这段空窗必须给出反馈，否则玩家会重复点。
    note: Option<(String, f32)>,
    /// 已发出的命令批数（HUD 诊断用：它应该随着点击增长）
    orders_sent: u32,
    /// 上一次看到的拒绝计数（用来判断"有没有新的拒绝"）
    seen_rejects: u32,
    /// 是否在跑无人值守演示
    demo: bool,
    /// 演示已经跑了多久 / 进行到第几步
    demo_t: f32,
    demo_stage: u8,
    /// 下一次重发演示命令的时刻（秒）
    demo_next: f32,
    /// 演示目标在两个路点之间切换
    demo_dir: f32,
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

/// 左上角状态栏（第一行：对局状态）
#[derive(Component)]
struct HudLine;

/// 左上角状态栏（第二行：选中/命令/拒绝）
#[derive(Component)]
struct HudNote;

/// 圆形遮罩贴图（64×64 白色 + alpha）。一次生成、所有圆形实体共用，
/// 靠 Sprite 的 color 染色——比给每个单位各生成一张图省得多。
#[derive(Resource)]
struct CircleTex(Handle<Image>);

/// 单位美术句柄表。顺序与 [`Scene::arts`] 的下标一致（同一张 BTreeMap），
/// setup 里一次建好，之后每帧只按 `Sprite::art` 下标取用
#[derive(Resource)]
struct ArtTex(Vec<Handle<Image>>);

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

/// 贴地标记的 z：地形在 -100，单位在 [-2, 0]，取中间——
/// 标记必须压在所有单位之下，否则"画在地上的圈"会盖住单位
const MARKER_Z: f32 = -50.0;

/// 实体 z：y 越小（越靠南）越大，后画，压住北边的。系数只要远小于 1 即可，
/// 只为排序，不参与任何几何计算。
fn z_of(world_y: f32) -> f32 {
    -world_y * 0.001
}

/// 把 [`Rgba`] 换成 Bevy 颜色。用 sRGB 字节直传：
/// 底图是 sRGB 编码的，中间任何一次"当线性处理"都会让画面发白。
fn to_color(c: Rgba) -> Color {
    Color::srgba_u8(c.r, c.g, c.b, c.a)
}

/// 带 alpha 的转换（选中圆盘、落点标记都要半透明）
fn to_color_a(c: Rgba, alpha: f32) -> Color {
    let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color::srgba_u8(c.r, c.g, c.b, a)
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

/// 单位贴图（BLP 解码出的 RGBA）→ Bevy Image，同样走 sRGB 直传
fn image_from_texture(t: &w3formats::blp::Texture) -> Image {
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
/// `art` 是 `(类别, 阵营, 贴图)` 清单——由 CLI 从游戏 MPQ 解出，渲染层本身
/// 不碰 MPQ（保持它只依赖 w3formats 的分层约束）
pub fn run(
    cfg: WatchConfig,
    terrain: TerrainImage,
    art: Vec<(w3proto::EntityKind, u8, w3formats::blp::Texture)>,
    frames: Receiver<ServerMsg>,
    orders: Sender<Vec<Order>>,
) {
    let viewport = cfg.viewport;
    let mut renderer = Renderer::from_image(terrain, viewport);
    for (kind, team, tex) in art {
        renderer.set_art(kind, team, tex);
    }
    renderer.hero = cfg.hero;
    renderer.me = cfg.player;
    // 一进游戏就选中自己的英雄：这是 RTS 惯例，也让 HUD 第二行一开就有内容
    // （观察位没有英雄，开局无选中——HUD 相应段留空，不炸）
    renderer.selection = cfg.hero;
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
        note: None,
        orders_sent: 0,
        seen_rejects: 0,
        demo: cfg.demo,
        demo_t: 0.0,
        demo_stage: 0,
        demo_next: 0.0,
        demo_dir: 1.0,
        shot: cfg.shot,
        shot_done_at: None,
        elapsed: 0.0,
    })
    .add_systems(Startup, setup)
    .add_systems(
        Update,
        (
            handle_input,
            pump_frames,
            sync_units,
            update_hud,
            sync_camera,
            trace,
            demo_driver,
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
    // 单位美术：一次性把美术表转成句柄（顺序即 Scene::arts 的下标序）
    commands.insert_resource(ArtTex(
        viewer
            .renderer
            .arts()
            .values()
            .map(|t| images.add(image_from_texture(t)))
            .collect(),
    ));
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
    commands.spawn((
        HudNote,
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(14.0),
            ..default()
        },
        TextColor(Color::srgba(0.80, 0.86, 0.78, 0.95)),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(28.0),
            left: Val::Px(10.0),
            ..default()
        },
    ));
    // 底部操作提示（一次性，不逐帧更新）
    commands.spawn((
        Text::new("WASD/arrows pan   wheel zoom   LMB select   RMB move/attack   Space stop   F follow   Esc quit"),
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

    // 新到的拒绝：覆盖提示（拒绝比"已发出"更该被看见）
    if viewer.view.rejected != viewer.seen_rejects {
        viewer.seen_rejects = viewer.view.rejected;
        if let Some(code) = viewer.view.last_reject {
            viewer.note = Some((format!("REJECTED: {}", code.text()), 0.0));
        }
    }
    // 提示到期自动消失，免得几秒前的"move (300,900)"被当成当前命令
    const NOTE_LIFE: f32 = 2.5;
    if let Some((_, age)) = &mut viewer.note {
        *age += dt;
        if *age > NOTE_LIFE {
            viewer.note = None;
        }
    }
}

/// 每帧整体重建实体。数量在几十的量级，重建比维护增量映射更不容易出错；
/// 真到几百单位再换成"按 id 复用"，那时才有性能理由。
fn sync_units(
    mut commands: Commands,
    viewer: NonSend<Viewer>,
    circle: Option<Res<CircleTex>>,
    art: Option<Res<ArtTex>>,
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
    let art_imgs: Option<&[Handle<Image>]> = art.as_deref().map(|a| a.0.as_slice());

    for s in &scene.entities {
        // z 用 y 反序：南边（y 小）压住北边，和等距视角的遮挡直觉一致
        let z = -s.world[1] * 0.001;
        let size = s.size_px.max(2.0) * inv;
        let art_img = s
            .art
            .and_then(|i| art_imgs.and_then(|v| v.get(i as usize)).cloned());
        // 有贴图时色块退成阵营底衬：四周多露出 2 屏幕像素（与光栅化一致），
        // 满屏图标下"这是谁的兵"仍靠这圈颜色分辨
        let under = if art_img.is_some() { 4.0 * inv } else { 0.0 };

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
                    custom_size: Some(Vec2::splat(size + pad + under)),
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
                custom_size: Some(Vec2::splat(size + under)),
                ..default()
            },
            Transform::from_xyz(s.world[0], s.world[1], z),
        ));

        // 单位美术：贴图压在底衬上。残影不染灰只降不透明度——
        // 光栅化侧 blit 也是原色 + alpha 0.55，两边逐像素对得上
        if let Some(img) = art_img {
            commands.spawn((
                UnitSprite,
                Sprite {
                    image: img,
                    color: if s.ghost {
                        to_color_a(color::Rgba::rgb(255, 255, 255), 0.55)
                    } else {
                        Color::srgb(1.0, 1.0, 1.0)
                    },
                    custom_size: Some(Vec2::splat(size)),
                    ..default()
                },
                Transform::from_xyz(s.world[0], s.world[1], z + 0.0001),
            ));
        }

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

    // 选中：脚下一块半透明圆盘（几何与光栅化一致：下移 0.30×半高、半径 1.25×半高）
    if let Some(sel) = scene.selection {
        if let Some(s) = scene.entity(sel) {
            let half = s.size_px * 0.5;
            let r = half * 1.25 * inv;
            commands.spawn((
                UnitSprite,
                Sprite {
                    image: circle_img.clone().unwrap_or_default(),
                    color: to_color_a(color::SELECT_RING, 0.30),
                    custom_size: Some(Vec2::splat(r * 2.0)),
                    ..default()
                },
                Transform::from_xyz(
                    s.world[0],
                    s.world[1] - half * 0.30 * inv,
                    z_of(s.world[1]) - 0.0002,
                ),
            ));
        }
    }

    // 命令落点：涨大 + 淡出的实心圆。z 固定贴地（MARKER_Z）——
    // 在单位之下、地形之上，才像"画在地上的圈"
    for m in &scene.markers {
        let t = m.progress.clamp(0.0, 1.0);
        let r = (7.0 + 11.0 * t) * inv;
        let c = match m.kind {
            MarkerKind::Move => color::MOVE_MARK,
            MarkerKind::Attack => color::ATTACK_MARK,
        };
        commands.spawn((
            UnitSprite,
            Sprite {
                image: circle_img.clone().unwrap_or_default(),
                color: to_color_a(c, 0.75 * (1.0 - t)),
                custom_size: Some(Vec2::splat(r * 2.0)),
                ..default()
            },
            Transform::from_xyz(m.world[0], m.world[1], MARKER_Z),
        ));
    }
}

/// 逐帧刷新 HUD。放在 sync_camera 之前，保证和同帧场景对得上。
///
/// HUD 全 ASCII：Bevy 自带的是 FiraMono，没有 CJK 字形——写中文会渲染成
/// 一排豆腐块。要中文就得内嵌几 MB 的字体文件，在"能看清单局状态"
/// 这个需求面前不值得。
fn update_hud(
    viewer: NonSend<Viewer>,
    mut lines: Query<(&mut Text, Option<&HudNote>), With<HudLine>>,
    mut notes: Query<&mut Text, (With<HudNote>, Without<HudLine>)>,
) {
    let Some(s) = &viewer.scene else { return };

    let side = |t: u8| if t == 0 { "west" } else { "east" };
    let me =
        s.me.map(|p| format!("P{p} {}", side(p / 3)))
            .unwrap_or_else(|| "spectator".to_string());
    let hero = s
        .hero
        .map(|h| format!("#{h}"))
        .unwrap_or_else(|| "-".to_string());
    let over = match s.game_over {
        Some(w) => format!("  |  {} wins", side(w)),
        None => String::new(),
    };

    // 第一行：对局状态
    let line1 = format!(
        "tick {}  |  {}  |  hero {}  |  {} in view ({} culled){}",
        s.tick,
        me,
        hero,
        s.entities.len(),
        s.culled,
        over
    );
    if let Some((mut text, _)) = lines.iter_mut().next() {
        text.0 = line1;
    }

    // 第二行：选中 + 最近一条命令/拒绝。三段各自可缺省，缺省就地省略，
    // 免得 HUD 常驻一串"No selection  |  -  |  sent 0"的噪声
    let mut parts: Vec<String> = Vec::new();
    if let Some(id) = s.selection {
        match s.entity(id) {
            Some(sp) => parts.push(format!(
                "sel #{id} {} {}/{}",
                kind_name(sp.kind),
                (sp.hp_frac * 100.0).round() as u32,
                100
            )),
            None => parts.push(format!("sel #{id} (out of view)")),
        }
    }
    if let Some((note, _)) = &viewer.note {
        parts.push(note.clone());
    }
    if viewer.orders_sent > 0 {
        parts.push(format!("sent {}", viewer.orders_sent));
    }
    if viewer.since_frame > 1.0 {
        parts.push(format!("no frames {:.1}s", viewer.since_frame));
    }
    if let Ok(mut text) = notes.single_mut() {
        text.0 = parts.join("  |  ");
    }
}

/// 实体类别的短名（HUD 用，ASCII）
fn kind_name(k: w3proto::EntityKind) -> &'static str {
    match k {
        w3proto::EntityKind::Ancient => "ancient",
        w3proto::EntityKind::Hero => "hero",
        w3proto::EntityKind::Melee => "melee",
        w3proto::EntityKind::Script => "script",
    }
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
            "[trace] tick {} 实体 {} 剔除 {} 相机 ({:.0},{:.0}) 英雄 {:?} scale {:.3} 视口 {:.0}×{:.0} 无帧 {:.1}s",
            s.tick,
            s.entities.len(),
            s.culled,
            s.camera.center[0],
            s.camera.center[1],
            s.hero.and_then(|h| s.entity(h)).map(|e| [
                e.world[0].round() as i32,
                e.world[1].round() as i32
            ]),
            s.camera.scale,
            s.viewport[0],
            s.viewport[1],
            viewer.since_frame
        ),
        None => eprintln!("[trace] 还没有场景（一帧都没收到）"),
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
fn cursor_screen(w: &Window) -> Option<[f32; 2]> {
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
    }
}

/// 上行一条命令：落点标记 + HUD 提示 + 计数 + 送进通道。
///
/// 鼠标右键、空格（停止）、`--demo` 都走这里。**只有一条发送路径**——
/// 分成两条的话，"演示能跑、真点了没反应"这种问题会一直藏着。
fn submit(
    renderer: &mut Renderer,
    scene: &Scene,
    orders: &Sender<Vec<Order>>,
    note: &mut Option<(String, f32)>,
    sent: &mut u32,
    order: Order,
) {
    if let Some(world) = input::marker_point(scene, &order) {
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

/// 无人值守演示（`--demo`）：0.8 s 选中英雄，之后每 0.5 s 在两个固定路点之间
/// 交替发移动命令。
///
/// 用**固定路点**而不是"英雄东/西 N 单位"：后者会一路把英雄顶到地图边界，
/// 之后每次落点都压在英雄自己脚下——截图里看不到标记，测试看起来像坏了。
///
/// 为什么是**持续**发而不是发一次：落点标记只活 0.55 s，而截图时刻受连接、
/// 烘焙、开窗耗时影响，抓一次几乎必然错过。持续重发让"选中圆盘 + 落点标记 +
/// 正在移动的英雄"在任意时刻都同时在场，截图才有验收价值。
///
/// 走的是 `input::command` + [`submit`]，与真人右键同一条判定与发送路径。
fn demo_driver(mut viewer: NonSendMut<Viewer>, time: Res<Time>) {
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
        demo_stage,
        demo_next,
        demo_dir,
        ..
    } = &mut *viewer;
    let Some(sc) = scene.as_ref() else { return };

    match *demo_stage {
        0 if t > 0.8 => {
            renderer.select(renderer.hero);
            *demo_stage = 1;
            // 下一轮标记重发时刻
            *demo_next = 1.4;
        }
        1 if t > *demo_next => {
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
                    submit(renderer, sc, orders, note, orders_sent, order);
                }
            }
        }
        _ => {}
    }
}

/// 输入：WASD/方向键平移、滚轮缩放、左键选中、右键移动/攻击、空格停止、F 跟随
fn handle_input(
    mut viewer: NonSendMut<Viewer>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut wheel: MessageReader<bevy::input::mouse::MouseWheel>,
    windows: Query<&Window>,
    mut exit: MessageWriter<AppExit>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        exit.write(AppExit::Success);
        return;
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
        ..
    } = &mut *viewer;
    let vp = renderer.viewport;
    let bounds = renderer.bounds;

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

    let Some(sc) = scene.as_ref() else { return };
    let cursor = windows.single().ok().and_then(cursor_screen);

    // 左键：选中/取消。选中不限于自己的单位（看敌情是基本操作）
    if mouse.just_pressed(MouseButton::Left) {
        if let Some(p) = cursor {
            renderer.select(input::select(sc, p));
        }
    }

    // 右键：对敌攻击，对地移动。落点标记在本地立刻画出来——
    // 命令要下一个 tick 才生效，这段时间没有任何反馈会让人以为没点上
    if mouse.just_pressed(MouseButton::Right) {
        if let Some(p) = cursor {
            if let Some(order) = input::command(sc, p, renderer.hero) {
                submit(renderer, sc, orders, note, orders_sent, order);
            }
        }
    }

    // 空格：停止。WASD 已经占用了 S，所以停止键让给空格
    if keys.just_pressed(KeyCode::Space) {
        if let Some(order) = input::stop(renderer.hero) {
            submit(renderer, sc, orders, note, orders_sent, order);
        }
    }

    // F：回到自己的英雄并把镜头跟随打开（打团时最容易迷路）
    if keys.just_pressed(KeyCode::KeyF) {
        renderer.follow_hero = true;
        if let Some(h) = renderer.hero {
            if let Some(sp) = sc.entity(h) {
                renderer.snap_to(sp.world);
            }
        }
    }
}
