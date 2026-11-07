//! 窗口同步系统：收帧推进场景 → 每帧重建 ECS 实体 → HUD/相机/诊断。
//!
//! 与 app.rs（组装）、input.rs（输入命令）相对——本文件只做
//! "Viewer 状态 → 屏幕" 的单向同步，系统间顺序由 run() 的 chain 定。

use bevy::prelude::*;
use bevy::sprite::Anchor;

use w3proto::EntityKind;

use crate::color::{self, Rgba};
use crate::scene::model::impostor;
use crate::scene::{MarkerKind, Renderer, Shape};

use super::tex::{to_color, to_color_a, z_of, ArtTex, CircleTex, MARKER_Z};
use super::{HudLine, HudNote, UnitSprite, Viewer};

/// 收帧 → 推进场景。一帧里可能积压多条消息（窗口卡顿/后台挂起），
/// 全部吃掉再画：只画最新状态，中间过程没有保留价值。
pub(super) fn pump_frames(
    mut viewer: NonSendMut<Viewer>,
    mut sound: ResMut<super::audio::SoundState>,
    time: Res<Time>,
) {
    let mut got = false;
    while let Ok(msg) = viewer.frames.try_recv() {
        viewer.view.apply(&msg);
        got = true;
    }
    let dt = time.delta_secs().min(0.1); // 卡顿后不要一次跳太远
                                         // 拆开借用：viewer 的 view 与 renderer 得同时可变
    let Viewer {
        view,
        renderer,
        models,
        fx,
        ..
    } = &mut *viewer;
    let scene = if got {
        renderer.update(view, dt)
    } else {
        renderer.tick_effects(view, dt)
    };
    // R3 模型层：首见 rawcode 惰性装载 + 动画状态机步进（与 render3d
    // 离线主循环同一调用序——renderer.update 之后、取 draws 之前）
    if let Some(rt) = models.as_mut() {
        super::models::advance(rt, view);
    }
    // 事件特效（278）：消费新到事件落瞬态表（deltas 守卫同 audio）
    super::fx::advance(fx, view);
    // A5 听者刷新：相机中心 + 视口半宽（世界单位——scale = 每世界单位
    // 像素数，像素半宽除它即世界半宽）。所有空间声共用这一份上下文
    sound.gate.set_listener(Some(crate::sound::Listener {
        center: scene.camera.center,
        half_width: scene.viewport[0] * 0.5 / scene.camera.scale.max(1e-4),
    }));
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

    // 事件声（A3c/A3d + A5 空间）：帧推进（冷却钟）+ 己方单位差分（新单位
    // Ready）+ 战斗事件（死亡/命中）。声源 = 事件主体在 ClientView 的实况
    // 坐标（命中声按受击点）——死亡当帧实体可能已删（查不到 = 不空间化，
    // 全量居中，诚实降级）。PlayerUnits 缺席的局 units 恒空——首帧会把
    // 空对空差分成零事件，静默兼容；events 持续到下一帧才被覆盖——用帧
    // 代数（keyframes + deltas）只处理新到的事件：Snapshot 只 bump 前者，
    // 只看 deltas 会把错峰关键帧携带的事件整拍丢掉
    let units = viewer.view.units.clone();
    let gen = viewer.view.deltas + viewer.view.keyframes;
    let events = viewer.view.events.clone();
    let rawcode_of = |id: w3proto::EntityId| viewer.view.rawcode(id);
    let pos_of = |id: w3proto::EntityId| {
        viewer
            .view
            .entities
            .get(&id)
            .map(|e| [e.x as f32, e.y as f32])
    };
    let super::audio::SoundState {
        gate,
        prev_own,
        last_gen,
        ..
    } = &mut *sound;
    gate.tick();
    gate.on_own_units(&units, rawcode_of, pos_of, prev_own);
    if *last_gen != gen {
        *last_gen = gen;
        for ev in &events {
            match ev {
                w3proto::GameEvent::Died { unit, .. } => {
                    gate.fire_died(*unit, rawcode_of(*unit), pos_of(*unit))
                }
                w3proto::GameEvent::Damage { source, target, .. } => gate.fire_hit(
                    *source,
                    rawcode_of(*source),
                    rawcode_of(*target),
                    pos_of(*target),
                ),
            }
        }
    }
}

/// 每帧整体重建实体。数量在几十的量级，重建比维护增量映射更不容易出错；
/// 真到几百单位再换成"按 id 复用"，那时才有性能理由。
///
/// R3 模型层：供给在场且地形在场时，模型命中的实体画 3D impostor 精灵
/// （顶替 2D 色块/图标/描边，血条与选中盘照旧）；缺席链任何一环都走
/// 原 2D 路径——默认窗口行为与本刀之前逐位一致。
pub(super) fn sync_units(
    mut commands: Commands,
    mut viewer: NonSendMut<Viewer>,
    circle: Option<Res<CircleTex>>,
    art: Option<Res<ArtTex>>,
    mut images: ResMut<Assets<Image>>,
    existing: Query<Entity, With<UnitSprite>>,
) {
    for e in &existing {
        commands.entity(e).despawn();
    }
    let Viewer {
        view,
        models,
        scene,
        ..
    } = &mut *viewer;
    let Some(scene) = scene.as_ref() else { return };
    // 全部尺寸换算成世界单位：场景里的 size_px 是屏幕像素，
    // 除以 scale 就是它在世界里该占多大。相机缩放时单位跟着放大，正确。
    let inv = 1.0 / scene.camera.scale.max(1e-4);
    let circle_img = circle.map(|c| c.0.clone());
    let art_imgs: Option<&[Handle<Image>]> = art.as_deref().map(|a| a.0.as_slice());
    // modeled 命中的实体——选中盘/悬停圈据此改压自身圆影（268）
    let mut modeled_ids = Vec::new();

    for s in &scene.entities {
        // z 用 y 反序：南边（y 小）压住北边，和等距视角的遮挡直觉一致
        let z = -s.world[1] * 0.001;
        let size = s.size_px.max(2.0) * inv;

        // R3 分支：模型命中 → impostor 精灵顶替 2D 色块/图标层
        let modeled = models.as_mut().and_then(|rt| {
            super::models::impostor_for(rt, view, s.id, s.kind, s.team, &mut images)
        });
        if let Some(image) = modeled {
            modeled_ids.push(s.id);
            // 自英雄金盘（R3 观感补件）：2D 路径的自家描边在 modeled 分支被
            // 顶替，这里以脚下半透明金盘补位。半径刻意放大到 1.4×半高
            // （选中盘 1.25×）——北弧整体露出选中盘外成独立金环，不再被
            // 奶白选中盘吃成「同环颜色过渡」；金色（SELF_OUTLINE）与
            // 选中盘（SELECT_RING）色相可分。z 压过 impostor（+0.0001，
            // 267 起内含自身圆影）——盘径常小于影径，垫影下会被整块吞掉
            // （268 冒烟像素实证），故 +0.00015（选中盘之下）
            if s.is_self {
                let r = s.size_px * 0.5 * 1.4 * inv;
                commands.spawn((
                    UnitSprite,
                    Sprite {
                        image: circle_img.clone().unwrap_or_default(),
                        color: to_color_a(color::SELF_OUTLINE, 0.55),
                        custom_size: Some(Vec2::splat(r * 2.0)),
                        ..default()
                    },
                    Transform::from_xyz(s.world[0], s.world[1], z + 0.00015),
                ));
            }
            // ghost/幻象 tint 与 2D 贴图档同款常量（0.55/0.60）——观感一致
            let color = if s.ghost {
                to_color_a(Rgba::rgb(255, 255, 255), 0.55)
            } else if s.illusion {
                to_color_a(Rgba::rgb(255, 255, 255), 0.60)
            } else {
                Color::srgb(1.0, 1.0, 1.0)
            };
            // 立足点锚定：Anchor 组件（Bevy 0.19 独立组件，非 Sprite 字段）
            // 指向画布里的脚锚点，精灵位置 = 单位世界位
            commands.spawn((
                UnitSprite,
                Sprite {
                    image,
                    color,
                    custom_size: Some(Vec2::new(
                        impostor::CANVAS_W as f32,
                        impostor::CANVAS_H as f32,
                    )),
                    ..default()
                },
                Anchor(Vec2::new(
                    impostor::FEET[0] / impostor::CANVAS_W as f32 - 0.5,
                    0.5 - impostor::FEET[1] / impostor::CANVAS_H as f32,
                )),
                Transform::from_xyz(s.world[0], s.world[1], z + 0.0001),
            ));
        } else {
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
                            to_color_a(Rgba::rgb(255, 255, 255), 0.55)
                        } else if s.illusion {
                            // 幻象半透明（切片④）：raster/compose 同款 0.60
                            // ——窗口与无头回归逐像素一致
                            to_color_a(Rgba::rgb(255, 255, 255), 0.60)
                        } else {
                            Color::srgb(1.0, 1.0, 1.0)
                        },
                        custom_size: Some(Vec2::splat(size)),
                        ..default()
                    },
                    Transform::from_xyz(s.world[0], s.world[1], z + 0.0001),
                ));
            }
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

    // 选中：脚下一块半透明圆盘（几何与光栅化一致：下移 0.30×半高、半径 1.25×半高）。
    // modeled 单位自带圆影（在 impostor +0.0001 内）——盘垫影下会被吞（268），
    // 提到 +0.0002（金盘之上、血条之下）；2D 路径维持盘下位（描边/底衬之下）
    if let Some(sel) = scene.selection {
        if let Some(s) = scene.entity(sel) {
            let half = s.size_px * 0.5;
            let r = half * 1.25 * inv;
            let dz = if modeled_ids.contains(&sel) {
                0.0002
            } else {
                -0.0002
            };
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
                    z_of(s.world[1]) + dz,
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
pub(super) fn update_hud(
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
fn kind_name(k: EntityKind) -> &'static str {
    match k {
        EntityKind::Ancient => "ancient",
        EntityKind::Hero => "hero",
        EntityKind::Melee => "melee",
        EntityKind::Script => "script",
    }
}

pub(super) fn sync_camera(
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
pub(super) fn trace(viewer: NonSend<Viewer>, time: Res<Time>, mut last: Local<f32>) {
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
