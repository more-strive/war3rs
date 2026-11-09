//! 事件声的 bevy 侧（轨道⑨ A3c）：资源态 + 系统接线。纯类型与触发推导
//! 在未门控的 [`crate::sound`]（宿主探针实体 w3cli 要引用，CastShape 先例）。

use std::collections::{BTreeSet, HashMap};

/// bevy 资源态：门限 + 连点计数 + 上一帧己方集合（Ready 差分基线）。
/// 连点计数与差分基线放这里而不是 Viewer——它们属于声音面自己的账。
#[derive(bevy::prelude::Resource)]
pub struct SoundState {
    pub(crate) gate: crate::sound::SoundGate,
    pub(crate) clicks: HashMap<w3proto::EntityId, u32>,
    pub(crate) prev_own: BTreeSet<w3proto::EntityId>,
    /// 上一拍动作码（A3d 余量·出手声）：迁入 Attack 沿的差分基线——
    /// 首见不算（成群连接拍不重响），缺席实体由触发侧重建清账
    pub(crate) prev_action: HashMap<w3proto::EntityId, w3proto::ActionCode>,
    /// 上一批战斗事件所属的帧代数（keyframes + deltas；防陈旧 events 重
    /// 触发，A3d——Snapshot 只 bump keyframes，只看 deltas 会把错峰关键
    /// 帧携带的事件整拍丢掉）
    pub(crate) last_gen: u32,
}

impl SoundState {
    pub fn new(hooks: Option<crate::sound::SoundHooks>) -> SoundState {
        SoundState {
            gate: crate::sound::SoundGate::new(hooks),
            clicks: HashMap::new(),
            prev_own: BTreeSet::new(),
            prev_action: HashMap::new(),
            last_gen: 0,
        }
    }

    pub fn silent(&self) -> bool {
        !self.gate.hooks_present()
    }
}

pub use crate::sound::{AckEvent, SoundData, SoundHooks, SoundProbe, SoundSink};
