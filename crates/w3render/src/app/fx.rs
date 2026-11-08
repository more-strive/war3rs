//! 事件特效 v1（278）：命中火花 + 死亡消散——骑既有事件轨零新协议。
//!
//! [`w3proto::GameEvent::Damage`/`Died`] 早已随帧下行（A5 音效在消费同一
//! 条轨），本模块给它们配「眼睛」：消费新到事件（帧代数守卫——
//! `keyframes + deltas`，关键帧也带事件，audio 同款防陈旧重触发）→
//! 落瞬态表 → [`sync_fx`] 每帧按「特效档 × 动画帧桶」内容寻址渲染
//! （复用 impostor 缓存与共用泵）。
//!
//! # 时钟与语义
//!
//! - elapsed = `(view.tick - since) × 50ms`，**tick 推不读墙钟**（确定性
//!   精神）；超过特效时长即删（一次性钳尾帧——特效模型的序列 [0] 就是
//!   它的完整时轴）。
//! - 位置 = 事件主体实况坐标。死亡当帧实体已被同条 Delta 的 `removed`
//!   摘除（服务器只发存活实体）——现表查无时**回退上一拍 last-seen
//!   台账**拿「最后活着的坐标」（id 不复用，安全）；从未见过才跳过。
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
    /// 上次已消费的帧代数（keyframes + deltas——Snapshot 只 bump 前者、
    /// Delta 只 bump 后者，守卫只看 deltas 会把关键帧携带的事件整拍丢掉）
    last_gen: u32,
    /// 上一拍在场实体坐标（last-seen 台账）：死亡当帧实体进不了下发
    /// 视图，事件回退到这里取「最后活着的坐标」。每拍末整体重写，
    /// 容量随在场实体数走；id 不复用故不会串位
    last_pos: HashMap<u32, [f32; 2]>,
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

/// 事件主体坐标：现表优先（受击者存活 = 当前实况），落空回退上一拍
/// 台账——死者当帧已被 `Delta.removed` 摘除进不了现表，台账里存着它
/// 最后一拍活着的坐标
fn pos_of(view: &ClientView, ledger: &HashMap<u32, [f32; 2]>, id: u32) -> Option<[f32; 2]> {
    view.entities
        .get(&id)
        .map(|e| [e.x as f32, e.y as f32])
        .or_else(|| ledger.get(&id).copied())
}

/// 收帧后消费新事件（pump_frames 内调用，audio 同位）。帧代数
/// （keyframes + deltas）变化才处理——任何新到帧（含错峰关键帧，它也
/// 带事件）都换代；`events` 持续到下一帧才被覆盖，防陈旧重触发
pub(super) fn advance(state: &mut FxState, view: &ClientView) {
    let gen = view.keyframes + view.deltas;
    if state.last_gen == gen {
        return;
    }
    state.last_gen = gen;
    for ev in &view.events {
        match ev {
            GameEvent::Damage { target, .. } => {
                if state.hit.is_some() {
                    if let Some(at) = pos_of(view, &state.last_pos, *target) {
                        state.live.push(FxEntry {
                            kind: FxKind::Hit,
                            at,
                            since_tick: view.tick,
                        });
                    }
                }
            }
            GameEvent::Died { unit, .. } => {
                if state.death.is_some() {
                    if let Some(at) = pos_of(view, &state.last_pos, *unit) {
                        state.live.push(FxEntry {
                            kind: FxKind::Death,
                            at,
                            since_tick: view.tick,
                        });
                    }
                }
            }
        }
    }
    // 台账刷成「本拍在场坐标」——下一拍事件的回退源。写在事件消费之后：
    // 本拍事件要读的是上一拍的台账（死者已进 removed，进不了本拍现表）
    state.last_pos.clear();
    for (&id, e) in &view.entities {
        state.last_pos.insert(id, [e.x as f32, e.y as f32]);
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
            shadow_w: 0,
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
    use w3proto::{ActionCode, Delta, EntityKind, EntityState, ServerMsg, Snapshot};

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

    /// 事件消费：帧代数不变不重触发（audio 同款守卫）；换代消费新事件；
    /// 坐标取消费时刻实况、从未见过的实体如实跳过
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
        advance(&mut st, &view); // 代数已被上一轮消费 → 同代不重触发
        assert!(st.live.is_empty(), "同代数不得重复消费");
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

    /// 真实流修复锁：死者与 Died 同一条 Delta 被 removed——服务器只发
    /// 存活实体，客户端合并时实体已删、查现表必落空。特效必须回退上一拍
    /// last-seen 台账，否则死亡消散在真实对局里永不触发
    #[test]
    fn death_fx_falls_back_to_last_seen_pos() {
        let mut view = ClientView::new();
        view.apply(&ServerMsg::Snapshot(Snapshot {
            tick: 10,
            entities: vec![unit(7)],
            events: vec![],
        }));
        let mut st = FxState {
            death: Some(FxModel {
                mdx: empty_mdx(),
                textures: Vec::new(),
                duration_ms: 600,
            }),
            ..Default::default()
        };
        advance(&mut st, &view); // 首帧无事件，台账记下 7 @ (100,200)
        assert!(st.live.is_empty());
        view.apply(&ServerMsg::Delta(Delta {
            tick: 11,
            removed: vec![7],
            upsert: vec![],
            events: vec![GameEvent::Died {
                unit: 7,
                killer: None,
            }],
        }));
        advance(&mut st, &view);
        assert_eq!(st.live.len(), 1, "死亡当帧被 removed 也必须闪");
        assert_eq!(st.live[0].kind, FxKind::Death);
        assert_eq!(st.live[0].at, [100.0, 200.0], "落在上一拍 last-seen 坐标");
    }

    /// 关键帧修复锁：Snapshot 只 bump keyframes 不 bump deltas——守卫必须
    /// 看帧代数（keyframes + deltas），否则错峰关键帧（KEYFRAME_INTERVAL=100
    /// 每 5s 一拍）与重连首帧携带的战斗事件整拍丢失
    #[test]
    fn keyframe_events_are_consumed() {
        let mut view = ClientView::new();
        view.apply(&ServerMsg::Snapshot(Snapshot {
            tick: 100,
            entities: vec![unit(7)],
            events: vec![GameEvent::Damage {
                source: 1,
                target: 7,
                amount: 3,
            }],
        }));
        assert_eq!(view.deltas, 0, "Snapshot 不 bump deltas——守卫不能只看它");
        let mut st = FxState {
            hit: Some(FxModel {
                mdx: empty_mdx(),
                textures: Vec::new(),
                duration_ms: 600,
            }),
            ..Default::default()
        };
        advance(&mut st, &view);
        assert_eq!(st.live.len(), 1, "关键帧携带的事件必须被消费");
    }
}
