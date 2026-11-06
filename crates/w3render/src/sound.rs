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

use w3proto::EntityId;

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
#[derive(Debug, Clone)]
pub struct SoundData {
    pub samples: Vec<i16>,
    pub sample_rate: u32,
    pub channels: u16,
    pub volume: f32,
}

/// 一次播放请求（A3d 扩为三形）：应答声按「单位类型 + 事件」；死亡声按
/// 「单位类型」（AnimSounds `<声音集>Death`）；命中声按「攻方 × 受方」
/// （武器音 × 受击材质 → UnitCombatSounds）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoundReq {
    Ack { rawcode: u32, event: AckEvent },
    Died { rawcode: u32 },
    Hit { attacker: u32, target: u32 },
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
}

pub struct SoundGate {
    hooks: Option<SoundHooks>,
    last: HashMap<(EntityId, Slot), u64>,
    frame: u64,
    fired_this_frame: u32,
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
/// 每帧最多出声数（新单位成群到达时只放头几个——原版通道抢占的粗近似）
const PER_FRAME_CAP: u32 = 3;
/// 连点判定：同一单位第几次点击起改播 Pissed
const PISSED_FROM_CLICK: u32 = 3;

impl SoundGate {
    pub fn new(hooks: Option<SoundHooks>) -> SoundGate {
        SoundGate {
            hooks,
            last: HashMap::new(),
            frame: 0,
            fired_this_frame: 0,
        }
    }

    pub fn hooks_present(&self) -> bool {
        self.hooks.is_some()
    }

    /// 帧推进（每渲染帧调用一次；冷却按 60fps 标定）
    pub fn tick(&mut self) {
        self.frame += 1;
        self.fired_this_frame = 0;
    }

    /// 过闸即播（应答声）：冷却 → 探针 → 出声。探针回 `None`（无声音集）
    /// 也**占用冷却位**——原版同款：连点无声单位不会每次都去翻表。
    pub fn fire(&mut self, id: EntityId, rawcode: Option<u32>, event: AckEvent) {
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
        );
    }

    /// 死亡声（A3d）：GameEvent::Died → AnimSounds `<声音集>Death`
    pub fn fire_died(&mut self, unit: EntityId, rawcode: Option<u32>) {
        self.fire_req(
            unit,
            Slot::Died,
            rawcode.map(|rc| SoundReq::Died { rawcode: rc }),
            DIED_COOLDOWN_FRAMES,
        );
    }

    /// 命中声（A3d）：GameEvent::Damage → 攻方武器音 × 受方材质。
    /// 冷却按攻方计（同攻方高频出手只出代表性声）；攻方无 rawcode 不播
    /// （命中声的语义主体是攻方武器）。
    pub fn fire_hit(
        &mut self,
        attacker: EntityId,
        attacker_rc: Option<u32>,
        target_rc: Option<u32>,
    ) {
        let Some(a) = attacker_rc else { return };
        let req = SoundReq::Hit {
            attacker: a,
            target: target_rc.unwrap_or(0),
        };
        self.fire_req(attacker, Slot::Hit, Some(req), HIT_COOLDOWN_FRAMES);
    }

    fn fire_req(&mut self, id: EntityId, slot: Slot, req: Option<SoundReq>, cd: u64) {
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
            (hooks.sink)(&data);
        }
    }

    /// 选中变化：新单位播 What；同一单位连点自 [`PISSED_FROM_CLICK`] 起播
    /// Pissed。点击计数不跨冷却保留（换选再选回来按首次处理）。
    pub fn on_selection(
        &mut self,
        sel: Option<EntityId>,
        rawcode_of: impl Fn(EntityId) -> Option<u32>,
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
        self.fire(id, rawcode_of(id), event);
    }

    /// 发令确认：应答者是受令单位。攻击/攻击移动 → YesAttack，其余 → Yes。
    pub fn on_order(
        &mut self,
        unit: EntityId,
        rawcode_of: impl Fn(EntityId) -> Option<u32>,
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
        );
    }

    /// 己方单位列表差分：新出现的单位播 Ready（PlayerUnits 是全量快照，
    /// 与上一帧集合做差；`PlayerUnits` 消息缺失的局不会进来——静默兼容）。
    pub fn on_own_units(
        &mut self,
        own: &[EntityId],
        rawcode_of: impl Fn(EntityId) -> Option<u32>,
        prev: &mut BTreeSet<EntityId>,
    ) {
        for &id in own {
            if prev.insert(id) {
                self.fire(id, rawcode_of(id), AckEvent::Ready);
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

    #[test]
    fn selection_plays_what_then_pissed() {
        let fake = Arc::new(Fake {
            plays: AtomicUsize::new(0),
            probes: AtomicUsize::new(0),
        });
        let mut gate = SoundGate::new(Some(hooks(&fake)));
        let mut clicks = HashMap::new();
        gate.on_selection(Some(7), rc, &mut clicks); // 第 1 点：What
        for _ in 0..ACK_COOLDOWN_FRAMES {
            gate.tick();
        }
        gate.on_selection(Some(7), rc, &mut clicks); // 第 2 点：仍是 What（点击节奏 > 闸）
        assert_eq!(fake.plays.load(Ordering::SeqCst), 2);
        // 第 3 点即转 Pissed（PISSED_FROM_CLICK=3）：新事件无冷却位，立刻播
        gate.on_selection(Some(7), rc, &mut clicks);
        assert_eq!(fake.plays.load(Ordering::SeqCst), 3);
        // 同帧再点：Pissed 冷却位已占，闸住
        gate.on_selection(Some(7), rc, &mut clicks);
        assert_eq!(fake.plays.load(Ordering::SeqCst), 3);
        for _ in 0..ACK_COOLDOWN_FRAMES {
            gate.tick();
        }
        gate.on_selection(Some(7), rc, &mut clicks); // 冷却过后：Pissed 再播
        assert_eq!(fake.probes.load(Ordering::SeqCst), 4);
    }

    #[test]
    fn order_acks_with_attack_variant() {
        let fake = Arc::new(Fake {
            plays: AtomicUsize::new(0),
            probes: AtomicUsize::new(0),
        });
        let mut gate = SoundGate::new(Some(hooks(&fake)));
        gate.on_order(3, rc, false);
        gate.tick();
        gate.on_order(3, rc, true);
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
        gate.fire(1, Some(0x1), AckEvent::Yes);
        gate.fire(1, Some(0x1), AckEvent::Yes); // 冷却内：不再播
        assert_eq!(fake.plays.load(Ordering::SeqCst), 1);
        for _ in 0..ORDER_COOLDOWN_FRAMES {
            gate.tick();
        }
        gate.fire(1, Some(0x1), AckEvent::Yes); // 冷却过后：可再播
        assert_eq!(fake.plays.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn per_frame_cap_and_no_rawcode() {
        let fake = Arc::new(Fake {
            plays: AtomicUsize::new(0),
            probes: AtomicUsize::new(0),
        });
        let mut gate = SoundGate::new(Some(hooks(&fake)));
        for i in 0..5u32 {
            gate.fire(i as EntityId, Some(0x1), AckEvent::Ready);
        }
        assert_eq!(fake.plays.load(Ordering::SeqCst), PER_FRAME_CAP as usize);
        gate.fire(9, None, AckEvent::What);
        gate.fire_died(9, None);
        gate.fire_hit(9, None, Some(1)); // 战斗三口全静默不炸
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
        gate.on_own_units(&[1, 2], rc, &mut prev); // 两个新 → 双 Ready（限额内）
        assert_eq!(fake.plays.load(Ordering::SeqCst), 2);
        gate.on_own_units(&[1, 2, 3], rc, &mut prev); // 只有 3 是新
        assert_eq!(fake.plays.load(Ordering::SeqCst), 3);
        gate.on_own_units(&[1, 2, 3], rc, &mut prev); // 无新
        assert_eq!(fake.plays.load(Ordering::SeqCst), 3);
    }

    #[test]
    fn died_and_hit_fire_with_cooldowns() {
        let fake = Arc::new(Fake {
            plays: AtomicUsize::new(0),
            probes: AtomicUsize::new(0),
        });
        let mut gate = SoundGate::new(Some(hooks(&fake)));
        gate.fire_died(5, Some(0xA));
        gate.fire_died(5, Some(0xA)); // 同单位死亡冷却内不重触发
        assert_eq!(fake.plays.load(Ordering::SeqCst), 1);
        // 命中按攻方冷却：同攻方换目标也闸，换攻方可播
        gate.fire_hit(5, Some(0xA), Some(0xB));
        gate.fire_hit(5, Some(0xA), Some(0xC));
        assert_eq!(fake.plays.load(Ordering::SeqCst), 2);
        gate.fire_hit(6, Some(0xD), Some(0xB));
        assert_eq!(fake.plays.load(Ordering::SeqCst), 3);
        // 攻方无 rawcode：零播放零探针（探针共 3 次——冷却命中先于探针返回）
        gate.fire_hit(7, None, Some(0xB));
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
                })
            }),
            sink: Arc::new(|_| {}),
        };
        let mut gate = SoundGate::new(Some(hooks));
        gate.fire(1, Some(7), AckEvent::What);
        gate.fire_died(1, Some(7));
        gate.fire_hit(1, Some(7), Some(9));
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
        gate.on_selection(Some(1), rc, &mut clicks);
        gate.on_order(1, rc, true);
        gate.fire(1, Some(1), AckEvent::What);
        let mut prev = BTreeSet::new();
        gate.on_own_units(&[1], rc, &mut prev); // 全静默不炸
    }
}
