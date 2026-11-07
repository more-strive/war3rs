//! 事件特效 v1（278）：命中火花 + 死亡消散——骑既有事件轨零新协议。
//!
//! [`w3proto::GameEvent::Damage`/`Died`] 早已随帧下行（A5 音效在消费同一
//! 条轨），本模块给它们配「眼睛」：消费新到事件（deltas 计数守卫，与
//! `audio::SoundState` 同款防陈旧重触发）→ 落瞬态表 → [`sync_fx`] 每帧
//! 按「特效档 × 动画帧桶」内容寻址渲染（复用 impostor 缓存与共用泵）。
//!
//! # 时钟与语义
//!
//! - elapsed = `(view.tick - since) × 50ms`，**tick 推不读墙钟**（确定性
//!   精神）；超过特效时长即删（一次性钳尾帧——特效模型的序列 [0] 就是
//!   它的完整时轴）。
//! - 位置 = **事件消费时刻**的 view 实况坐标（与 A5 音效同款）；死亡当帧
//!   实体可能已删——查无坐标如实跳过（不闪错位火花）。
//! - 特效档与单位档分键（[`impostor::ModelRef::Fx`]），同一 LRU 缓存里
//!   互不相撞；z 压单位之上（战斗火花要看得见）。

use std::collections::HashMap;

use bevy::asset::Assets;
use bevy::image::Image;
use bevy::prelude::*;
use bevy::sprite::Anchor;

use w3assets::mdx::Mdx;
use w3proto::{ClientView, GameEvent};

use crate::model::ModelTexture;
use crate::scene::model::impostor::{self, FxKind, FxSupply, ImpostorCache, ImpostorKey};
use crate::scene::model::TICK_MS;

use super::models::canvas_handle;

/// 一个特效档：模型 + 贴图 + 完整时长（序列 [0] 的跨度，一次性）
pub(crate) struct FxModel {
    pub mdx: Mdx,
    pub textures: Vec<Option<ModelTexture>>,
    /// 序列 [0] 时轴长度（毫秒）——特效是单段一次性动画
    pub duration_ms: u32,
}

/// 一个在播特效（瞬态）
struct FxEntry {
    kind: FxKind,
    at: [f32; 2],
    since_tick: u32,
}

/// 窗口侧特效运行时（Viewer 内，主线程）
#[derive(Default)]
pub(crate) struct FxState {
    hit: Option<FxModel>,
    death: Option<FxModel>,
    live: Vec<FxEntry>,
    /// 上次已消费的事件代数（deltas 守卫，audio 同款）
    last_deltas: u32,
    cache: ImpostorCache,
    handles: HashMap<ImpostorKey, Handle<Image>>,
}

/// 标记：特效精灵（每帧整体重建）
#[derive(Component)]
pub(crate) struct FxSprite;

impl FxState {
    pub(crate) fn boot(supply: FxSupply) -> Self {
        let mk = |pair: (Mdx, Vec<Option<ModelTexture>>)| FxModel {
            duration_ms: pair
                .0
                .sequences
                .first()
                .map(|s| s.duration_ms())
                .unwrap_or(600),
            mdx: pair.0,
            textures: pair.1,
        };
        Self {
            hit: supply.hit.map(mk),
            death: supply.death.map(mk),
            ..Default::default()
        }
    }
}

/// 收帧后消费新事件（pump_frames 内调用，audio 同位）。只在 deltas 变化时
/// 处理——`events` 持续到下一帧才被覆盖，防陈旧重触发
pub(super) fn advance(state: &mut FxState, view: &ClientView) {
    if state.last_deltas == view.deltas {
        return;
    }
    state.last_deltas = view.deltas;
    for ev in &view.events {
        match ev {
            GameEvent::Damage { target, .. } => {
                if state.hit.is_some() {
                    if let Some(e) = view.entities.get(target) {
                        state.live.push(FxEntry {
                            kind: FxKind::Hit,
                            at: [e.x as f32, e.y as f32],
                            since_tick: view.tick,
                        });
                    }
                }
            }
            GameEvent::Died { unit, .. } => {
                if state.death.is_some() {
                    // 死亡当帧实体可能已删（audio 同款坑）：消费时刻查得
                    // 到坐标才闪——查无跳过，不闪错位
                    if let Some(e) = view.entities.get(unit) {
                        state.live.push(FxEntry {
                            kind: FxKind::Death,
                            at: [e.x as f32, e.y as f32],
                            since_tick: view.tick,
                        });
                    }
                }
            }
        }
    }
}

/// 每帧重建特效精灵：过期删、在播的按帧桶取画布（命中缓存零光栅）
pub(super) fn sync_fx(
    mut commands: Commands,
    mut viewer: NonSendMut<super::Viewer>,
    mut images: ResMut<Assets<Image>>,
    existing: Query<Entity, With<FxSprite>>,
) {
    for e in &existing {
        commands.entity(e).despawn();
    }
    let tick = viewer.view.tick;
    let super::Viewer { fx, .. } = &mut *viewer;
    // 字段拆借：模型表只读、缓存/句柄表可变——同函数内互不绞
    let FxState {
        hit,
        death,
        live,
        cache,
        handles,
        ..
    } = fx;
    let model_of = |kind: FxKind| match kind {
        FxKind::Hit => hit.as_ref(),
        FxKind::Death => death.as_ref(),
    };
    // 过期清扫（elapsed 超时长即删——一次性动画播完即收）
    live.retain(|en| {
        tick.saturating_sub(en.since_tick).saturating_mul(TICK_MS)
            < model_of(en.kind).map(|m| m.duration_ms).unwrap_or(0).max(1)
    });
    // 在播的按帧桶渲染（一次性：末桶按时长钳内；render 以桶起点为时刻）
    for en in live.iter() {
        let elapsed = tick.saturating_sub(en.since_tick).saturating_mul(TICK_MS);
        let Some(model) = model_of(en.kind) else {
            continue;
        };
        let last_bucket = model.duration_ms.saturating_sub(1) / impostor::FRAME_BUCKET_MS;
        let bucket = (elapsed / impostor::FRAME_BUCKET_MS).min(last_bucket);
        let key = ImpostorKey {
            model: impostor::ModelRef::Fx(en.kind),
            act: 0,
            frame: Some(bucket),
            yaw_bucket: 0,
        };
        let Some(image) = canvas_handle(cache, handles, &mut images, &key, || {
            impostor::render(&key, &model.mdx, &model.textures, None)
        }) else {
            continue;
        };
        // z 压单位与血条之上（战斗火花要看得见）
        commands.spawn((
            FxSprite,
            Sprite {
                image,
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
            Transform::from_xyz(en.at[0], en.at[1], super::tex::z_of(en.at[1]) + 0.002),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use w3proto::{ActionCode, EntityKind, EntityState, ServerMsg, Snapshot};

    /// 空 Mdx（字段清单与 model/tests.rs 的 mdx_with 同款）
    fn empty_mdx() -> Mdx {
        Mdx {
            particles: Vec::new(),
            ribbons: Vec::new(),
            events: Vec::new(),
            texture_anims: Vec::new(),
            version: 800,
            header_offset: 0,
            chunks: Vec::new(),
            sequences: Vec::new(),
            textures: Vec::new(),
            global_sequences: Vec::new(),
            pivots: Vec::new(),
            nodes: Vec::new(),
            geosets: Vec::new(),
            geoset_anims: Vec::new(),
            materials: Vec::new(),
            trailing: 0,
        }
    }

    fn unit(id: u32) -> EntityState {
        EntityState {
            id,
            kind: EntityKind::Melee,
            team: 0,
            x: 100,
            y: 200,
            hp: 10,
            max_hp: 10,
            mana: 0,
            max_mana: 0,
            ghost: false,
            illusion: false,
            action: ActionCode::Stand,
            facing: 0,
        }
    }

    /// 事件消费：deltas 不变不重触发（audio 同款守卫）；新 deltas 消费新事件；
    /// 坐标取消费时刻实况、查无实体（死亡当帧已删）如实跳过
    #[test]
    fn advance_consumes_events_once_per_delta() {
        let mut view = ClientView::new();
        view.apply(&ServerMsg::Snapshot(Snapshot {
            tick: 10,
            entities: vec![unit(7)],
            events: vec![GameEvent::Damage {
                source: 1,
                target: 7,
                amount: 3,
            }],
        }));
        let mut st = FxState::default();
        // 两档特效都缺席 → 事件不落表（降级：无特效不闪）
        advance(&mut st, &view);
        assert!(st.live.is_empty());
        // 装上命中档（空壳模型即可——advance 不碰模型，只看档在场）
        st.hit = Some(FxModel {
            mdx: empty_mdx(),
            textures: Vec::new(),
            duration_ms: 600,
        });
        advance(&mut st, &view); // deltas 已被上一轮消费 → 同代不重触发
        assert!(st.live.is_empty(), "同 deltas 不得重复消费");
        view.deltas += 1; // 新一代（新到同事件形）
        advance(&mut st, &view);
        assert_eq!(st.live.len(), 1);
        assert_eq!(st.live[0].kind, FxKind::Hit);
        assert_eq!(st.live[0].at, [100.0, 200.0]);
        assert_eq!(st.live[0].since_tick, view.tick);
        // 死亡档缺席 + 实体已删（快照无 id 9）：Died 不落表
        view.deltas += 1;
        view.tick = 11;
        view.events = vec![GameEvent::Died {
            unit: 9,
            killer: None,
        }];
        advance(&mut st, &view);
        assert_eq!(st.live.len(), 1, "查无坐标的死亡不闪错位火花");
    }
}
