//! 伤害数字 v1（S6-W5 余量）：`GameEvent::Damage` → 目标头顶漂浮红数字。
//!
//! fx（278）的同构第三消费面——同一条事件轨（`Damage{source,target,amount}`
//! 随帧下行，音效/警报/特效都在吃），本模块给伤害配「可读的数字」：
//! 帧代数守卫（`keyframes + deltas`，关键帧也带事件——fx 同款三教训锁）
//! → 瞬态表 → [`refresh_damage_text`] 每帧重建 UI 文本节点。
//!
//! # 时钟与语义
//!
//! - elapsed = `(view.tick - since) × TICK_MS`，**tick 推不读墙钟**
//!   （确定性精神，fx/插值同纪律）；寿命 900ms 后过期出表。
//! - 位置 = 事件目标的**当前**屏幕坐标（`scene.entity(id).screen`——
//!   2D 俯视与斜视 3D 双档都对，name_tip 同源）；目标死亡/消失后冻结在
//!   最后解析坐标（`last_screen`）漂完即走——伤害数字与 Died 特效不同，
//!   受击者通常还在场，快照世界坐标再投影反而不跟手。
//! - 同拍同目标多笔：横向错位 `((n%5)-2)×14px`（确定性，同帧多段伤害
//!   不完全重叠盖死）。
//! - **假设档（真机核对）**：色值暖红/字号 15px/时长 900ms/上浮 30px
//!   线性/末段 450ms 线性淡出——WC3 texttag 观感常量未实证，ADR-0015
//!   三岔口归实拍定案；治疗数字（绿色）记余量——SimEvent 无 Heal 面。
//!
//! # 布线
//!
//! Update 主链（2D 档）已满 Bevy 20 元组上限——链外单挂
//! `.after(pump_frames)`（marquee/gameover 先例；advance 在 pump_frames
//! 内落表，同帧刷新零滞后）。每帧整体重建（fx 同款）：无状态渲染，
//! 不需要增量维护实体。

use bevy::prelude::*;

use w3proto::{ClientView, EntityId, GameEvent};

use crate::scene::model::TICK_MS;

use super::Viewer;

/// 寿命（毫秒）——假设档（见模块注释）
const LIFE_MS: f32 = 900.0;
/// 淡出起点（毫秒）：此前全亮，此后线性到寿命终点归零
const FADE_FROM_MS: f32 = 450.0;
/// 全寿命上浮总距（像素，屏幕系）
const RISE_PX: f32 = 30.0;
/// 在表上限：超即淘汰最旧（大战场齐射不刷屏；入表序即时间序）
const MAX_LIVE: usize = 48;
/// 同拍同目标多笔的横向步进（像素）
const JITTER_STEP_PX: f32 = 14.0;

/// 一笔在漂的伤害数字（瞬态）
pub(crate) struct DamageEntry {
    pub(crate) target: EntityId,
    pub(crate) amount: u32,
    since_tick: u32,
    /// 最近一次解析到的屏幕坐标；None = 目标从未在场表（不渲染，
    /// 出现在视野后开始显示）
    pub(crate) last_screen: Option<[f32; 2]>,
    /// 入表时定死的横向错位（同拍第 n 笔 → ((n%5)-2)×step）
    x_jitter: f32,
}

/// 伤害数字运行时（Viewer 内，主线程）
#[derive(Default)]
pub(crate) struct DamageTextState {
    live: Vec<DamageEntry>,
    /// 上次已消费的帧代数（fx 同款：keyframes + deltas，关键帧不丢）
    last_gen: u32,
}

/// 标记：伤害数字文本节点（每帧整体重建）
#[derive(Component)]
pub(crate) struct DamageTextSprite;

/// 年龄（毫秒）——tick 差 × 帧距；saturating 防回绕
pub(crate) fn age_ms(since: u32, now: u32) -> f32 {
    now.saturating_sub(since) as f32 * TICK_MS as f32
}

/// 上浮量（像素）：全寿命线性升满 [`RISE_PX`]
pub(crate) fn float_rise(age_ms: f32) -> f32 {
    RISE_PX * (age_ms / LIFE_MS).clamp(0.0, 1.0)
}

/// 不透明度：[`FADE_FROM_MS`] 前全亮，其后线性淡出到寿命终点归零
pub(crate) fn float_alpha(age_ms: f32) -> f32 {
    if age_ms <= FADE_FROM_MS {
        1.0
    } else {
        (1.0 - (age_ms - FADE_FROM_MS) / (LIFE_MS - FADE_FROM_MS)).clamp(0.0, 1.0)
    }
}

/// 收帧后消费新事件（pump_frames 内调用，fx 同位）。帧代数变化才处理
/// ——任何新到帧（含错峰关键帧，它也带事件）都换代
pub(super) fn advance(state: &mut DamageTextState, view: &ClientView) {
    let gen = view.keyframes + view.deltas;
    if state.last_gen == gen {
        return;
    }
    state.last_gen = gen;
    // 同拍同目标计数（入表时定 jitter——确定性，不依赖表序）
    let mut hits: std::collections::HashMap<EntityId, u32> = std::collections::HashMap::new();
    for ev in &view.events {
        let GameEvent::Damage { target, amount, .. } = ev else {
            continue; // Died 归 fx；Heal 事件面不存在（记档）
        };
        let n = hits.entry(*target).or_insert(0);
        let jitter = ((*n % 5) as f32 - 2.0) * JITTER_STEP_PX;
        *n += 1;
        if state.live.len() >= MAX_LIVE {
            state.live.remove(0); // 入表序 = 时间序，头是最旧
        }
        state.live.push(DamageEntry {
            target: *target,
            amount: *amount,
            since_tick: view.tick,
            last_screen: None,
            x_jitter: jitter,
        });
    }
}

/// 每帧重建伤害数字：过期删、能解析到坐标的按上浮+淡出落位
pub(super) fn refresh_damage_text(
    mut commands: Commands,
    mut viewer: NonSendMut<Viewer>,
    existing: Query<Entity, With<DamageTextSprite>>,
) {
    for e in &existing {
        commands.entity(e).despawn();
    }
    let tick = viewer.view.tick;
    let Viewer { scene, damage, .. } = &mut *viewer;
    damage
        .live
        .retain(|en| age_ms(en.since_tick, tick) < LIFE_MS);
    let Some(scene) = scene.as_ref() else {
        return; // 场景未建（loading/断流）——表保留，复建后续播
    };
    for en in &mut damage.live {
        // 当前坐标优先（受击者通常在场）；消失后冻结 last_screen 漂完即走
        if let Some(sp) = scene.entity(en.target) {
            en.last_screen = Some(sp.screen);
        }
        let Some((sx, sy)) = en.last_screen.map(|p| (p[0], p[1])) else {
            continue; // 从未见过（事件先于实体到场）：不闪错位
        };
        let age = age_ms(en.since_tick, tick);
        let digits = en.amount.checked_ilog10().map_or(1, |d| d + 1) as f32;
        commands.spawn((
            DamageTextSprite,
            Text::new(en.amount.to_string()),
            TextFont {
                font_size: FontSize::Px(15.0),
                ..default()
            },
            // 暖红（暴击数字族观感——假设档，真机核对）
            TextColor(Color::srgba(0.95, 0.34, 0.28, float_alpha(age))),
            Node {
                position_type: PositionType::Absolute,
                // 数字宽 ≈ digits×9px（15px 等宽内置字体近似——name_tip
                // 同款「恒偏近似」记档）；头顶 = 中心上移半高再抬 18px
                left: Val::Px(sx + en.x_jitter - digits * 4.5),
                top: Val::Px(sy - sp_size(en, scene) * 0.5 - 18.0 - float_rise(age)),
                ..default()
            },
        ));
    }
}

/// 目标像素高（头顶定位用）——实体仍在场取实值，消失后（坐标冻结）
/// 沿用中位近似 32px（只影响最后一小段漂浮的横向观感，记档）
fn sp_size(en: &DamageEntry, scene: &crate::scene::Scene) -> f32 {
    scene.entity(en.target).map_or(32.0, |sp| sp.size_px)
}

#[cfg(test)]
mod tests {
    use super::*;
    use w3proto::{ActionCode, EntityKind, EntityState, ServerMsg, Snapshot};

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

    /// 帧代数守卫（fx 同款三态）：同代不重触发、换代消费新事件、
    /// Died 不入表、金额逐笔入表
    #[test]
    fn advance_consumes_damage_events_once_per_gen() {
        let mut view = ClientView::new();
        view.apply(&ServerMsg::Snapshot(Snapshot {
            tick: 10,
            entities: vec![unit(7)],
            events: vec![
                GameEvent::Damage {
                    source: 1,
                    target: 7,
                    amount: 42,
                },
                GameEvent::Died {
                    unit: 8,
                    killer: None,
                },
            ],
        }));
        let mut st = DamageTextState::default();
        advance(&mut st, &view);
        assert_eq!(st.live.len(), 1, "只有 Damage 入表（Died 归 fx）");
        assert_eq!(st.live[0].amount, 42);
        assert_eq!(st.live[0].target, 7);
        assert_eq!(st.live[0].since_tick, 10);
        advance(&mut st, &view); // 同代
        assert_eq!(st.live.len(), 1, "同代数不得重复消费");
        // 关键帧（只 bump keyframes）带事件也要消费——fx 第三教训锁
        view.keyframes += 1;
        view.events = vec![GameEvent::Damage {
            source: 1,
            target: 7,
            amount: 5,
        }];
        advance(&mut st, &view);
        assert_eq!(st.live.len(), 2, "关键帧事件必须消费");
        assert_eq!(st.live[1].amount, 5);
    }

    /// 上限淘汰最旧 + 同拍同目标错位不撞位
    #[test]
    fn cap_evicts_oldest_and_jitters_same_target() {
        let mut view = ClientView::new();
        let events: Vec<GameEvent> = (0..MAX_LIVE + 2)
            .map(|i| GameEvent::Damage {
                source: 1,
                target: 7,
                amount: i as u32,
            })
            .collect();
        view.apply(&ServerMsg::Snapshot(Snapshot {
            tick: 3,
            entities: vec![unit(7)],
            events,
        }));
        let mut st = DamageTextState::default();
        advance(&mut st, &view);
        assert_eq!(st.live.len(), MAX_LIVE, "超限淘汰到上限");
        // 头两笔（amount 0/1，jitter -28/-14）被淘汰——表首是 n=2
        assert_eq!(st.live[0].amount, 2, "最旧先出");
        // 同拍同目标 jitter 序：((n%5)-2)×14——表首 n=2 → 0、n=4 → +28、
        // n=5 回绕到 -28（同拍第 5 笔不再外漂——确定性回绕）
        let jitters: Vec<f32> = st.live.iter().map(|e| e.x_jitter).collect();
        assert_eq!(jitters[0], 0.0);
        assert_eq!(jitters[1], JITTER_STEP_PX);
        assert_eq!(jitters[2], 2.0 * JITTER_STEP_PX);
        assert_eq!(jitters[3], -2.0 * JITTER_STEP_PX, "第 5 笔回绕（n%5）");
    }

    /// 漂浮数学：起点全亮零上浮、淡出段单调、寿命界即出表
    #[test]
    fn float_math_rises_fades_and_expires() {
        assert_eq!(float_rise(0.0), 0.0);
        assert_eq!(float_alpha(0.0), 1.0);
        assert_eq!(float_alpha(FADE_FROM_MS), 1.0, "淡出起点前全亮");
        let a_mid = float_alpha(FADE_FROM_MS + (LIFE_MS - FADE_FROM_MS) * 0.5);
        assert!((a_mid - 0.5).abs() < 1e-6, "淡出中点半亮");
        assert!(float_alpha(LIFE_MS) <= 1e-6, "寿命终点归零");
        assert!(float_rise(LIFE_MS * 0.5) - RISE_PX * 0.5 < 1e-6);
        // 出表判定（refresh 的 retain 同式）
        assert!(age_ms(0, 10) >= 0.0);
        assert!(age_ms(4, 4) == 0.0, "同拍零龄");
        assert_eq!(age_ms(8, 3), 0.0, "tick 回绕 saturating 保护");
    }
}
