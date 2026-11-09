//! 事件声接线（轨道⑨ A3c）：客户端本地推导「何时播」（AUDIO.md §2）。
//!
//! 分层纪律与 `IconProbe`/`CastShapeProbe`（167 刀）同款：本模块是**未门控
//! 的纯逻辑**（无 bevy 依赖，lib/bin 无 window 也能编译——宿主探针实体在
//! w3cli 要引用这些类型）；bevy 侧的 [`crate::app::audio::SoundState`]
//! 资源住 app 子树。w3render 不依赖 w3audio / w3mpq——它只认三样东西：
//! 什么时候该播（本模块的触发推导）、问宿主要样本（[`SoundProbe`]）、
//! 交给宿主出声（[`SoundSink`]）。抽表/解码/播放全在宿主壳。
//!
//! 触发源（v1，全部客户端可见面，零协议改动）：
//!
//! - [`AckEvent::What`]：点选新单位（本地选中态变化）
//! - [`AckEvent::Pissed`]：同一单位连续点击（第 3 次起，不耐烦台词）
//! - [`AckEvent::Yes`] / [`AckEvent::YesAttack`]：发令确认——移动等常规令
//!   用 Yes，攻击/攻击移动用 YesAttack。应答者是**受令单位**（当前客户端
//!   的命令模型是「操纵自己的英雄」，故以 hero 的声音集应答）
//! - [`AckEvent::Ready`]：`PlayerUnits`（191 刀归属面）里冒出的新己方单位
//!
//! 死亡/受击/施法声不在此层（协议事件面 + `AnimSounds` 数据面都另有归属，
//! 见 AUDIO.md §4.6）。

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use w3proto::{ActionCode, EntityId};

/// 单位语音事件（w3render 侧的本地枚举——宿主把它映射到 w3audio 的
/// `SoundEvent`；两库不互相依赖，CastShape 同款纪律）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AckEvent {
    /// 选中应答（「什么事？」）
    What,
    /// 连续点击（不耐烦台词）
    Pissed,
    /// 命令确认（「马上」）
    Yes,
    /// 攻击确认（「为了洛丹伦！」）
    YesAttack,
    /// 训练/召唤完成（「准备就绪」）
    Ready,
}

/// 一段可播的样本（宿主解好的成品）。`volume` 是 0..=1 的线性缩放
/// （原版表里 0..=127 的 `Volume` 列，宿主换算好带进来）。
///
/// 空间三列（A5，A3a 表 `MinDistance`/`MaxDistance`/`DistanceCutoff` 的
/// 直译，0 = 表缺席）：距离语义在渲染侧按听者算（见 [`attenuation`]），
/// 宿主只带参数不代算——相机在客户端手里。`pan` 是渲染侧写回的
/// -1..=1 声道偏置（-1 全左 / 0 居中 / +1 全右），宿主出声端消费。
#[derive(Debug, Clone)]
pub struct SoundData {
    pub samples: Vec<i16>,
    pub sample_rate: u32,
    pub channels: u16,
    pub volume: f32,
    pub min_distance: f32,
    pub max_distance: f32,
    pub distance_cutoff: f32,
    pub pan: f32,
}

/// 一次播放请求（A3d 扩为三形）：应答声按「单位类型 + 事件」；死亡声按
/// 「单位类型」（AnimSounds `<声音集>Death`）；命中声按「攻方 × 受方」
/// （武器音 × 受击材质 → UnitCombatSounds）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoundReq {
    Ack {
        rawcode: u32,
        event: AckEvent,
    },
    Died {
        rawcode: u32,
    },
    Hit {
        attacker: u32,
        target: u32,
    },
    /// 出手声（A3d 余量·2026-11-09）：动作码迁入 Attack 沿——AnimSounds
    /// `<声音集>Attack1/2`（`attack_swing` 简式；类行/远程档归 §4.6 余量）
    Swing {
        rawcode: u32,
    },
}

/// 宿主探针：请求 → 样本。`None` = 无声音（诚实降级——「单位 → 语音」
/// 本就不是全覆盖映射，A3b 语料定案 52 个单位无声音集）。
pub type SoundProbe = Arc<dyn Fn(&SoundReq) -> Option<SoundData> + Send + Sync>;

/// 宿主出声端：拿到样本就播（节流已在本层做完，宿主只管混音队列）。
pub type SoundSink = Arc<dyn Fn(&SoundData) + Send + Sync>;

/// 一对注入钩子（缺席 = 静默窗口，如地图漫游窗）。
#[derive(Clone)]
pub struct SoundHooks {
    pub probe: SoundProbe,
    pub sink: SoundSink,
}

/// 听者上下文（A5 空间音效）：相机中心（世界坐标）+ 视口半宽（世界单位）。
/// 每帧由 `pump_frames` 用 `scene.camera` 刷新；`None` = 无场景（首帧前/
/// 纯地图漫游窗）——不衰减不偏置，与表缺席同款诚实降级。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Listener {
    pub center: [f32; 2],
    pub half_width: f32,
}

/// 距离 → 音量系数（线性 rolloff，社区口径假设档——真机探针终审记档）：
///
/// - `max <= min` 或 `max <= 0`：表缺席/退化数据，恒 1（全量不衰减）
/// - `cutoff > 0` 且 `d >= cutoff`：硬截断，0（比线性外推更早哑掉——
///   原版 `DistanceCutoff` 是「再近也听不见」的绝对界）
/// - `d <= min`：1（MinDistance 内全音量）
/// - 其间：`1 - (d-min)/(max-min)` 线性滚降到 max 处为 0
pub fn attenuation(distance: f32, min: f32, max: f32, cutoff: f32) -> f32 {
    if max <= min || max <= 0.0 {
        return 1.0;
    }
    if cutoff > 0.0 && distance >= cutoff {
        return 0.0;
    }
    if distance <= min {
        return 1.0;
    }
    (1.0 - (distance - min) / (max - min)).clamp(0.0, 1.0)
}

/// pan → 左右声道增益（线性，无超越函数）：`(1-pan)/2, (1+pan)/2`。
/// 两增益之和恒 1（居中时各半、极左时全左）——音量不因偏置漂移。
pub fn pan_gains(pan: f32) -> (f32, f32) {
    let p = pan.clamp(-1.0, 1.0);
    ((1.0 - p) * 0.5, (1.0 + p) * 0.5)
}

/// 源 x 相对听者的偏移 → pan：`dx / half_width` 钳到 -1..=1。
/// 本渲染是俯视 2D 无旋转，世界 x 与屏幕 x 同向——单位在听者右侧偏右耳。
fn pan_of(src: [f32; 2], l: &Listener) -> f32 {
    let hw = l.half_width.max(1e-3);
    ((src[0] - l.center[0]) / hw).clamp(-1.0, 1.0)
}

/// 空间化一份样本（纯函数）：按听者距离衰减 volume、按侧向偏移写 pan。
/// 源位置或听者缺席 = 不动（全量居中）——死亡当帧实体已删、残影单位
/// 位置陈旧等边界都归这条（听不到位置就不假装知道远近）。
pub fn spatialize(
    data: &SoundData,
    src: Option<[f32; 2]>,
    listener: Option<Listener>,
) -> SoundData {
    let mut out = data.clone();
    if let (Some(s), Some(l)) = (src, listener) {
        let dx = s[0] - l.center[0];
        let dy = s[1] - l.center[1];
        // 平方距离比较省一次开方：衰减曲线要的是线性距离，
        // 这里还是要 d 本身——只会算一次
        let d = (dx * dx + dy * dy).sqrt();
        out.volume *= attenuation(
            d,
            data.min_distance,
            data.max_distance,
            data.distance_cutoff,
        );
        out.pan = pan_of(s, &l);
    }
    out
}

/// 触发节流：同一 (单位, 事件) 的最小间隔（帧）+ 全局每帧上限。
///
/// 原版靠通道抢占（`Channel`/`CHANNELFULLPREEMPT`）防刷屏；v1 用两层闸
/// 近似——同源冷却挡「连点/连令」，每帧上限挡「一团新单位同时 Ready」。
/// 冷却槽键（事件族内细分——Hit 与 Ack 共用一个 id 空间但槽位独立）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Slot {
    Ack(AckEvent),
    Died,
    Hit,
    Swing,
}

pub struct SoundGate {
    hooks: Option<SoundHooks>,
    last: HashMap<(EntityId, Slot), u64>,
    frame: u64,
    fired_this_frame: u32,
    /// 听者（A5）：每帧 `pump_frames` 刷新；`None` = 无场景不空间化
    listener: Option<Listener>,
}

/// 同一 (单位, 事件) 的冷却帧数（60fps 口径），按事件分档：
/// What/Pissed 极短（0.1s——点击是人类节拍，闸只防同帧双发）；Yes 系 0.5s
/// （连发令）；Ready 2s（成群新单位的首波代表）。帧计数由
/// [`SoundGate::tick`] 推进。
const ACK_COOLDOWN_FRAMES: u64 = 6;
const ORDER_COOLDOWN_FRAMES: u64 = 30;
const READY_COOLDOWN_FRAMES: u64 = 120;
/// 死亡声冷却（死亡事件只来一次，冷却防陈旧/重复事件的再触发）
const DIED_COOLDOWN_FRAMES: u64 = 30;
/// 命中声冷却（按攻方计——同一攻方的高频出手只出代表性的一声）
const HIT_COOLDOWN_FRAMES: u64 = 20;
/// 出手声冷却（迁入沿已天然限频——持续 Attack 不重响；冷却防动作码
/// 抖动〔Attack↔Stand 快速翻转〕的连发，档取 Yes 系同款 0.5s）
const SWING_COOLDOWN_FRAMES: u64 = 30;
/// 每帧最多出声数（新单位成群到达时只放头几个——原版通道抢占的粗近似）
const PER_FRAME_CAP: u32 = 3;

/// 出手声触发沿（A3d 余量）：前值**在册**且非 Attack、现值 Attack 才触发
/// ——迁入沿语义（持续 Attack 不重响）；首见（无前值）不触发：连接首拍
/// 成群已在攻的单位不算「迁入」（Ready 差分同款克制）
pub fn entered_attack(prev: Option<ActionCode>, cur: ActionCode) -> bool {
    matches!(cur, ActionCode::Attack) && prev.is_some_and(|p| !matches!(p, ActionCode::Attack))
}
/// 连点判定：同一单位第几次点击起改播 Pissed
const PISSED_FROM_CLICK: u32 = 3;

impl SoundGate {
    pub fn new(hooks: Option<SoundHooks>) -> SoundGate {
        SoundGate {
            hooks,
            last: HashMap::new(),
            frame: 0,
            fired_this_frame: 0,
            listener: None,
        }
    }

    pub fn hooks_present(&self) -> bool {
        self.hooks.is_some()
    }

    /// 听者刷新（A5，每帧一次）：相机中心 + 视口半宽（世界单位）。
    /// 传 `None` = 无场景（首帧前）——本帧所有触发不空间化。
    pub fn set_listener(&mut self, listener: Option<Listener>) {
        self.listener = listener;
    }

    /// 帧推进（每渲染帧调用一次；冷却按 60fps 标定）
    pub fn tick(&mut self) {
        self.frame += 1;
        self.fired_this_frame = 0;
    }

    /// 过闸即播（应答声）：冷却 → 探针 → 空间化 → 出声。`src` 是声源
    /// 世界坐标（A5；`None` = 位置未知不空间化）。探针回 `None`
    /// （无声音集）也**占用冷却位**——原版同款：连点无声单位不会每次翻表。
    pub fn fire(
        &mut self,
        id: EntityId,
        rawcode: Option<u32>,
        event: AckEvent,
        src: Option<[f32; 2]>,
    ) {
        let cd = match event {
            AckEvent::Ready => READY_COOLDOWN_FRAMES,
            AckEvent::Yes | AckEvent::YesAttack => ORDER_COOLDOWN_FRAMES,
            AckEvent::What | AckEvent::Pissed => ACK_COOLDOWN_FRAMES,
        };
        self.fire_req(
            id,
            Slot::Ack(event),
            rawcode.map(|rc| SoundReq::Ack { rawcode: rc, event }),
            cd,
            src,
        );
    }

    /// 死亡声（A3d）：GameEvent::Died → AnimSounds `<声音集>Death`
    pub fn fire_died(&mut self, unit: EntityId, rawcode: Option<u32>, src: Option<[f32; 2]>) {
        self.fire_req(
            unit,
            Slot::Died,
            rawcode.map(|rc| SoundReq::Died { rawcode: rc }),
            DIED_COOLDOWN_FRAMES,
            src,
        );
    }

    /// 命中声（A3d）：GameEvent::Damage → 攻方武器音 × 受方材质。
    /// 冷却按攻方计（同攻方高频出手只出代表性声）；攻方无 rawcode 不播
    /// （命中声的语义主体是攻方武器）。声源 = **受击点**（target 位置）。
    pub fn fire_hit(
        &mut self,
        attacker: EntityId,
        attacker_rc: Option<u32>,
        target_rc: Option<u32>,
        src: Option<[f32; 2]>,
    ) {
        let Some(a) = attacker_rc else { return };
        let req = SoundReq::Hit {
            attacker: a,
            target: target_rc.unwrap_or(0),
        };
        self.fire_req(attacker, Slot::Hit, Some(req), HIT_COOLDOWN_FRAMES, src);
    }

    /// 出手声（A3d 余量）：动作码迁入 Attack 沿（触发判定见
    /// [`entered_attack`]——本方法只管闸与声源）。攻方无 rawcode 不播
    /// （出手声语义主体是攻方声音集）。
    pub fn fire_swing(&mut self, unit: EntityId, rawcode: Option<u32>, src: Option<[f32; 2]>) {
        self.fire_req(
            unit,
            Slot::Swing,
            rawcode.map(|rc| SoundReq::Swing { rawcode: rc }),
            SWING_COOLDOWN_FRAMES,
            src,
        );
    }

    fn fire_req(
        &mut self,
        id: EntityId,
        slot: Slot,
        req: Option<SoundReq>,
        cd: u64,
        src: Option<[f32; 2]>,
    ) {
        let Some(hooks) = self.hooks.clone() else {
            return;
        };
        let Some(req) = req else { return };
        if let Some(t) = self.last.get(&(id, slot)) {
            if self.frame.saturating_sub(*t) < cd {
                return;
            }
        }
        self.last.insert((id, slot), self.frame);
        if self.fired_this_frame >= PER_FRAME_CAP {
            return;
        }
        if let Some(data) = (hooks.probe)(&req) {
            self.fired_this_frame += 1;
            let placed = spatialize(&data, src, self.listener);
            (hooks.sink)(&placed);
        }
    }

    /// 选中变化：新单位播 What；同一单位连点自 [`PISSED_FROM_CLICK`] 起播
    /// Pissed。点击计数不跨冷却保留（换选再选回来按首次处理）。
    /// `pos_of` 与 `rawcode_of` 同款闭包：声源坐标查 `ClientView.entities`。
    pub fn on_selection(
        &mut self,
        sel: Option<EntityId>,
        rawcode_of: impl Fn(EntityId) -> Option<u32>,
        pos_of: impl Fn(EntityId) -> Option<[f32; 2]>,
        clicks: &mut HashMap<EntityId, u32>,
    ) {
        let Some(id) = sel else {
            clicks.clear();
            return;
        };
        let n = clicks.entry(id).and_modify(|c| *c += 1).or_insert(1);
        let event = if *n >= PISSED_FROM_CLICK {
            AckEvent::Pissed
        } else {
            AckEvent::What
        };
        self.fire(id, rawcode_of(id), event, pos_of(id));
    }

    /// 发令确认：应答者是受令单位。攻击/攻击移动 → YesAttack，其余 → Yes。
    pub fn on_order(
        &mut self,
        unit: EntityId,
        rawcode_of: impl Fn(EntityId) -> Option<u32>,
        pos_of: impl Fn(EntityId) -> Option<[f32; 2]>,
        attack: bool,
    ) {
        self.fire(
            unit,
            rawcode_of(unit),
            if attack {
                AckEvent::YesAttack
            } else {
                AckEvent::Yes
            },
            pos_of(unit),
        );
    }

    /// 己方单位列表差分：新出现的单位播 Ready（PlayerUnits 是全量快照，
    /// 与上一帧集合做差；`PlayerUnits` 消息缺失的局不会进来——静默兼容）。
    pub fn on_own_units(
        &mut self,
        own: &[EntityId],
        rawcode_of: impl Fn(EntityId) -> Option<u32>,
        pos_of: impl Fn(EntityId) -> Option<[f32; 2]>,
        prev: &mut BTreeSet<EntityId>,
    ) {
        for &id in own {
            if prev.insert(id) {
                self.fire(id, rawcode_of(id), AckEvent::Ready, pos_of(id));
            }
        }
        // 离场单位移出（重召唤会重新 Ready——原版同款：新单位就是新的）
        let live: BTreeSet<EntityId> = own.iter().copied().collect();
        *prev = live;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex;

    /// 假探针：全部命中，返回 1 样本；播放数计数
    struct Fake {
        plays: AtomicUsize,
        probes: AtomicUsize,
    }

    fn hooks(fake: &Arc<Fake>) -> SoundHooks {
        let (f1, f2) = (fake.clone(), fake.clone());
        SoundHooks {
            probe: Arc::new(move |_req| {
                f1.probes.fetch_add(1, Ordering::SeqCst);
                Some(SoundData {
                    samples: vec![100],
                    sample_rate: 22_050,
                    channels: 1,
                    volume: 1.0,
                    min_distance: 0.0,
                    max_distance: 0.0,
                    distance_cutoff: 0.0,
                    pan: 0.0,
                })
            }),
            sink: Arc::new(move |_d| {
                f2.plays.fetch_add(1, Ordering::SeqCst);
            }),
        }
    }

    fn rc(_: EntityId) -> Option<u32> {
        Some(0x6866_6F6F) // hfoo
    }

    fn no_pos(_: EntityId) -> Option<[f32; 2]> {
        None
    }

    #[test]
    fn selection_plays_what_then_pissed() {
        let fake = Arc::new(Fake {
            plays: AtomicUsize::new(0),
            probes: AtomicUsize::new(0),
        });
        let mut gate = SoundGate::new(Some(hooks(&fake)));
        let mut clicks = HashMap::new();
        gate.on_selection(Some(7), rc, no_pos, &mut clicks); // 第 1 点：What
        for _ in 0..ACK_COOLDOWN_FRAMES {
            gate.tick();
        }
        gate.on_selection(Some(7), rc, no_pos, &mut clicks); // 第 2 点：仍是 What
        assert_eq!(fake.plays.load(Ordering::SeqCst), 2);
        // 第 3 点即转 Pissed（PISSED_FROM_CLICK=3）：新事件无冷却位，立刻播
        gate.on_selection(Some(7), rc, no_pos, &mut clicks);
        assert_eq!(fake.plays.load(Ordering::SeqCst), 3);
        // 同帧再点：Pissed 冷却位已占，闸住
        gate.on_selection(Some(7), rc, no_pos, &mut clicks);
        assert_eq!(fake.plays.load(Ordering::SeqCst), 3);
        for _ in 0..ACK_COOLDOWN_FRAMES {
            gate.tick();
        }
        gate.on_selection(Some(7), rc, no_pos, &mut clicks); // 冷却过后：Pissed 再播
        assert_eq!(fake.probes.load(Ordering::SeqCst), 4);
    }

    #[test]
    fn order_acks_with_attack_variant() {
        let fake = Arc::new(Fake {
            plays: AtomicUsize::new(0),
            probes: AtomicUsize::new(0),
        });
        let mut gate = SoundGate::new(Some(hooks(&fake)));
        gate.on_order(3, rc, no_pos, false);
        gate.tick();
        gate.on_order(3, rc, no_pos, true);
        // 两次都过闸（事件不同冷却位独立）
        assert_eq!(fake.plays.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn cooldown_gates_repeats() {
        let fake = Arc::new(Fake {
            plays: AtomicUsize::new(0),
            probes: AtomicUsize::new(0),
        });
        let mut gate = SoundGate::new(Some(hooks(&fake)));
        gate.fire(1, Some(0x1), AckEvent::Yes, None);
        gate.fire(1, Some(0x1), AckEvent::Yes, None); // 冷却内：不再播
        assert_eq!(fake.plays.load(Ordering::SeqCst), 1);
        for _ in 0..ORDER_COOLDOWN_FRAMES {
            gate.tick();
        }
        gate.fire(1, Some(0x1), AckEvent::Yes, None); // 冷却过后：可再播
        assert_eq!(fake.plays.load(Ordering::SeqCst), 2);
    }

    /// 出手声（A3d 余量）：迁入沿判定三态 + fire_swing 冷却闸
    #[test]
    fn swing_fires_on_attack_entry_with_cooldown() {
        use w3proto::ActionCode;
        // 触发沿：首见不触发；非攻→攻触发；持续攻不触发；攻→停→攻再触发
        assert!(!entered_attack(None, ActionCode::Attack), "首见不算迁入");
        assert!(entered_attack(Some(ActionCode::Walk), ActionCode::Attack));
        assert!(!entered_attack(
            Some(ActionCode::Attack),
            ActionCode::Attack
        ));
        assert!(!entered_attack(Some(ActionCode::Attack), ActionCode::Stand));
        assert!(entered_attack(Some(ActionCode::Stand), ActionCode::Attack));
        // 闸：冷却内重复迁入（动作码抖动）只出一声
        let fake = Arc::new(Fake {
            plays: AtomicUsize::new(0),
            probes: AtomicUsize::new(0),
        });
        let mut gate = SoundGate::new(Some(hooks(&fake)));
        gate.fire_swing(1, Some(0x1), None);
        gate.tick();
        gate.fire_swing(1, Some(0x1), None); // 冷却内
        assert_eq!(fake.plays.load(Ordering::SeqCst), 1);
        for _ in 0..SWING_COOLDOWN_FRAMES {
            gate.tick();
        }
        gate.fire_swing(1, Some(0x1), None); // 冷却过后
        assert_eq!(fake.probes.load(Ordering::SeqCst), 2);
        // 无 rawcode 不播（出手声主体是攻方声音集）
        gate.fire_swing(2, None, None);
        assert_eq!(fake.probes.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn per_frame_cap_and_no_rawcode() {
        let fake = Arc::new(Fake {
            plays: AtomicUsize::new(0),
            probes: AtomicUsize::new(0),
        });
        let mut gate = SoundGate::new(Some(hooks(&fake)));
        for i in 0..5u32 {
            gate.fire(i as EntityId, Some(0x1), AckEvent::Ready, None);
        }
        assert_eq!(fake.plays.load(Ordering::SeqCst), PER_FRAME_CAP as usize);
        gate.fire(9, None, AckEvent::What, None);
        gate.fire_died(9, None, None);
        gate.fire_hit(9, None, Some(1), None); // 战斗三口全静默不炸
        assert_eq!(fake.probes.load(Ordering::SeqCst), PER_FRAME_CAP as usize);
    }

    #[test]
    fn own_units_ready_only_on_new() {
        let fake = Arc::new(Fake {
            plays: AtomicUsize::new(0),
            probes: AtomicUsize::new(0),
        });
        let mut gate = SoundGate::new(Some(hooks(&fake)));
        let mut prev = BTreeSet::new();
        gate.on_own_units(&[1, 2], rc, no_pos, &mut prev); // 两个新 → 双 Ready
        assert_eq!(fake.plays.load(Ordering::SeqCst), 2);
        gate.on_own_units(&[1, 2, 3], rc, no_pos, &mut prev); // 只有 3 是新
        assert_eq!(fake.plays.load(Ordering::SeqCst), 3);
        gate.on_own_units(&[1, 2, 3], rc, no_pos, &mut prev); // 无新
        assert_eq!(fake.plays.load(Ordering::SeqCst), 3);
    }

    #[test]
    fn died_and_hit_fire_with_cooldowns() {
        let fake = Arc::new(Fake {
            plays: AtomicUsize::new(0),
            probes: AtomicUsize::new(0),
        });
        let mut gate = SoundGate::new(Some(hooks(&fake)));
        gate.fire_died(5, Some(0xA), None);
        gate.fire_died(5, Some(0xA), None); // 同单位死亡冷却内不重触发
        assert_eq!(fake.plays.load(Ordering::SeqCst), 1);
        // 命中按攻方冷却：同攻方换目标也闸，换攻方可播
        gate.fire_hit(5, Some(0xA), Some(0xB), None);
        gate.fire_hit(5, Some(0xA), Some(0xC), None);
        assert_eq!(fake.plays.load(Ordering::SeqCst), 2);
        gate.fire_hit(6, Some(0xD), Some(0xB), None);
        assert_eq!(fake.plays.load(Ordering::SeqCst), 3);
        // 攻方无 rawcode：零播放零探针（探针共 3 次——冷却命中先于探针返回）
        gate.fire_hit(7, None, Some(0xB), None);
        assert_eq!(fake.probes.load(Ordering::SeqCst), 3);
    }

    #[test]
    fn probe_receives_request_forms() {
        let seen: Arc<Mutex<Vec<SoundReq>>> = Arc::new(Mutex::new(Vec::new()));
        let probe_seen = seen.clone();
        let hooks = SoundHooks {
            probe: Arc::new(move |req| {
                probe_seen.lock().unwrap().push(*req);
                Some(SoundData {
                    samples: vec![1],
                    sample_rate: 1,
                    channels: 1,
                    volume: 1.0,
                    min_distance: 0.0,
                    max_distance: 0.0,
                    distance_cutoff: 0.0,
                    pan: 0.0,
                })
            }),
            sink: Arc::new(|_| {}),
        };
        let mut gate = SoundGate::new(Some(hooks));
        gate.fire(1, Some(7), AckEvent::What, None);
        gate.fire_died(1, Some(7), None);
        gate.fire_hit(1, Some(7), Some(9), None);
        let got = seen.lock().unwrap().clone();
        assert!(got.contains(&SoundReq::Ack {
            rawcode: 7,
            event: AckEvent::What
        }));
        assert!(got.contains(&SoundReq::Died { rawcode: 7 }));
        assert!(got.contains(&SoundReq::Hit {
            attacker: 7,
            target: 9
        }));
    }

    #[test]
    fn none_hooks_is_silent_no_panic() {
        let mut gate = SoundGate::new(None);
        let mut clicks = HashMap::new();
        gate.on_selection(Some(1), rc, no_pos, &mut clicks);
        gate.on_order(1, rc, no_pos, true);
        gate.fire(1, Some(1), AckEvent::What, None);
        let mut prev = BTreeSet::new();
        gate.on_own_units(&[1], rc, no_pos, &mut prev); // 全静默不炸
    }

    // ---- A5 空间语义 ----

    #[test]
    fn attenuation_segments_lock() {
        // 无数据（max<=min / max<=0）：恒全量
        assert_eq!(attenuation(9_999.0, 0.0, 0.0, 0.0), 1.0);
        assert_eq!(attenuation(9_999.0, 500.0, 500.0, 0.0), 1.0);
        // min 内全量；min 边界含等号
        assert_eq!(attenuation(0.0, 100.0, 900.0, 0.0), 1.0);
        assert_eq!(attenuation(100.0, 100.0, 900.0, 0.0), 1.0);
        // 线性滚降：中点半量、max 处归零
        let mid = attenuation(500.0, 100.0, 900.0, 0.0);
        assert!((mid - 0.5).abs() < 1e-6, "中点 {mid}");
        assert_eq!(attenuation(900.0, 100.0, 900.0, 0.0), 0.0);
        assert_eq!(attenuation(9_000.0, 100.0, 900.0, 0.0), 0.0);
        // cutoff 硬截断：先于线性滚降到零也可以更早哑
        assert_eq!(attenuation(300.0, 100.0, 900.0, 300.0), 0.0);
        // cutoff 之外（但 < max）本该线性衰减的也归零
        assert!(attenuation(299.9, 100.0, 900.0, 300.0) > 0.0);
    }

    #[test]
    fn pan_gains_symmetric_and_normalized() {
        let (l0, r0) = pan_gains(0.0);
        assert_eq!((l0, r0), (0.5, 0.5));
        let (ll, rl) = pan_gains(-1.0);
        assert_eq!((ll, rl), (1.0, 0.0), "全左");
        let (lr, rr) = pan_gains(1.0);
        assert_eq!((lr, rr), (0.0, 1.0), "全右");
        // 和恒一（音量不因偏置漂移）+ 钳位
        for p in [-2.0f32, -0.3, 0.0, 0.7, 3.0] {
            let (l, r) = pan_gains(p);
            let sum = l + r;
            assert!((sum - 1.0).abs() < 1e-6, "pan {p} 和 {sum}");
            assert!((0.0..=1.0).contains(&l) && (0.0..=1.0).contains(&r));
        }
    }

    #[test]
    fn spatialize_attenuates_and_pans() {
        let data = SoundData {
            samples: vec![1],
            sample_rate: 1,
            channels: 1,
            volume: 1.0,
            min_distance: 100.0,
            max_distance: 900.0,
            distance_cutoff: 0.0,
            pan: 0.0,
        };
        let listener = Listener {
            center: [0.0, 0.0],
            half_width: 1000.0,
        };
        // 右侧 500 处：距离 500（中点半量）+ pan +0.5（偏右）
        let out = spatialize(&data, Some([500.0, 0.0]), Some(listener));
        assert!((out.volume - 0.5).abs() < 1e-6, "volume {}", out.volume);
        assert!((out.pan - 0.5).abs() < 1e-6, "pan {}", out.pan);
        // 对称位置：音量同、pan 反号
        let mirror = spatialize(&data, Some([-500.0, 0.0]), Some(listener));
        assert!((mirror.volume - out.volume).abs() < 1e-6);
        assert!((mirror.pan + 0.5).abs() < 1e-6);
        // y 也计距（斜向）
        let diag = spatialize(&data, Some([0.0, 500.0]), Some(listener));
        assert!((diag.volume - 0.5).abs() < 1e-6, "斜向 {}", diag.volume);
        assert_eq!(diag.pan, 0.0, "正上/下方居中");
        // 源缺席 / 听者缺席：原样（全量居中）
        let a = spatialize(&data, None, Some(listener));
        let b = spatialize(&data, Some([500.0, 0.0]), None);
        for out in [&a, &b] {
            assert_eq!(out.volume, 1.0);
            assert_eq!(out.pan, 0.0);
        }
        // 输入 data 不被改（纯函数）
        assert_eq!(data.volume, 1.0);
        assert_eq!(data.pan, 0.0);
    }

    #[test]
    fn gate_applies_listener_to_fired_sounds() {
        // sink 收到的应是空间化后的（volume/pan 已算）——听者在/不在两态对照
        let heard: Arc<Mutex<Vec<SoundData>>> = Arc::new(Mutex::new(Vec::new()));
        let h1 = heard.clone();
        let hooks = SoundHooks {
            probe: Arc::new(|_| {
                Some(SoundData {
                    samples: vec![1],
                    sample_rate: 1,
                    channels: 1,
                    volume: 1.0,
                    min_distance: 0.0,
                    max_distance: 200.0,
                    distance_cutoff: 0.0,
                    pan: 0.0,
                })
            }),
            sink: Arc::new(move |d| h1.lock().unwrap().push(d.clone())),
        };
        let mut gate = SoundGate::new(Some(hooks));
        // 无听者：原样
        gate.fire(1, Some(1), AckEvent::What, Some([100.0, 0.0]));
        // 有听者（中心 0，半宽 1000）：距离 100 / max 200 → 半量，pan +0.1
        gate.set_listener(Some(Listener {
            center: [0.0, 0.0],
            half_width: 1000.0,
        }));
        gate.tick();
        gate.fire(2, Some(1), AckEvent::What, Some([100.0, 0.0]));
        let got = heard.lock().unwrap().clone();
        assert_eq!(got.len(), 2);
        assert_eq!((got[0].volume, got[0].pan), (1.0, 0.0), "无听者不空间化");
        assert!(
            (got[1].volume - 0.5).abs() < 1e-6 && (got[1].pan - 0.1).abs() < 1e-6,
            "有听者衰减+偏置：{} / {}",
            got[1].volume,
            got[1].pan
        );
    }
}
