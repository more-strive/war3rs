//! 引擎侧请求方（E-0332 落码契约 8；事实①⑩）——接线面，按 S1／S8／I 节。
//!
//! 证据契约：
//! - **标签表原语**（S1 pins）：加次标签体 `FUN_6f64c440(单位, tag)`——含索引 0 的查重、count ≥ 6 拒、否则追加；
//!   撤标签体 `FUN_6f6776c0(单位, tag)`——自索引 1 扫描、交换删、count−1；主标签读取体 `FUN_6f668db0`——标签数 0 ⇒ 0，
//!   否则 `[unit+0x2e0]`。
//! - **CUnit 虚槽**：`+0x8c`＝`FUN_6f67bb90(tag, 旗, mode)`——`mode≠0 ⇒ vt[0x98]()` 先调 → `unit+0x2e0[0]←tag` → 漏斗
//!   `FUN_6f6a0ae0(单位, (&标签数组, 标签数, 旗))` → 请求体；`+0x90`＝`FUN_6f675e90` 同体但旗 `|1`。
//! - **单位归属请求方**（S8.1–S8.4、S8.18–S8.30、S8.38）见各函数注；触发前置（`FUN_6f672d60` 四站的条件、出生站立两路
//!   的先后与条件）未逐——调用点不在本面。
//! - **两切换回调**（I1 决策表；速度分量判据为钉值级、未执行向量——作显式输入）：站立切换 `FUN_6f64c6a0`＝
//!   〔行进 ∧ cur≠5 ⇒ `(5,0x40,1)`〕∨〔静止 ∧ cur=5 ⇒ `(4,0,1)`〕；行走切换 `FUN_6f64c780`＝静止 ∧ cur=5 ⇒ 撤 fast＋
//!   `(4,0,1)`；行进 ⇒ `fast = |速率−[unit+0x2fc]| ≤ |速率−[unit+0x2f8]|` 加／撤 fast，且〔cur≠5 ∨ 标签表被改变〕⇒
//!   `(5,0x40,1)`。行进判定＝速率 > `[0x6f950d8c]`(1.0f) ∨ 速度分量过门（站立 `[0x6fa4d4d8]`＝0.15f、行走 `[0x6f95be1c]`＝0.01f）。
//! - **精灵事件登记／派发**（I2）：`FUN_6f18edb0(精灵, kind, 回调, 上下文, 浮点)`——事件记录 `[[精灵+0x10]+8*kind]`
//!   `+0xd |= 4`、`+0x10=回调`、`+0x14=上下文`、`+0x18=浮点`；`FUN_6f18ead0(精灵, kind)`——调回调（ecx=上下文、
//!   edx=&结果槽〔记录 +0x1c，初值 −1〕、浮点实参）后清登记位 4（一次性）；无回调 ⇒ 返 −1。kind 8 的触发时机与
//!   结果槽 `cur` 语义未取证（E-0332 未决 3）。

use super::media::UnitMedia;
use super::ring::{FLAG_RANDOM_START, FLAG_RESTORE_0X200};
use super::{AnimSideEvent, UnitAnim, UNIT_TAG_TABLE_CAP};

/// 主标签：birth。
pub const TAG_BIRTH: u32 = 0x0;
/// 主标签：death。
pub const TAG_DEATH: u32 = 0x1;
/// 主标签：decay。
pub const TAG_DECAY: u32 = 0x2;
/// 主标签：dissipate。
pub const TAG_DISSIPATE: u32 = 0x3;
/// 主标签：stand。
pub const TAG_STAND: u32 = 0x4;
/// 主标签：walk。
pub const TAG_WALK: u32 = 0x5;
/// 次标签：fast。
pub const TAG_FAST: u32 = 0x11;
/// 次标签：flesh。
pub const TAG_FLESH: u32 = 0x1b;

/// `unit+0x5c` 的腐化就绪位（`FUN_6f67e8c0` 的门；写方未取证——E-0264 未决）。
pub const FLAG_5C_READY_0X200: u32 = 0x200;

/// CUnit 虚槽 `+0x8c`（`FUN_6f67bb90`）。
pub const SLOT_8C: u32 = 0x8c;
/// CUnit 虚槽 `+0x90`（`FUN_6f675e90`）。
pub const SLOT_90: u32 = 0x90;

/// S8 谱表中的单位宿主请求站（S8.1–S8.4、S8.18–S8.30、S8.38 共 18 站；静态探针 `e0332-unitanim-static.txt`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitRequesterSite {
    /// S8 序号。
    pub row: u8,
    /// 调用站地址。
    pub site: u32,
    /// 宿主体入口。
    pub host: u32,
    /// 被调虚槽；`None`＝两路（站上按条件分别经两槽，S8.23／S8.30）。
    pub slot: Option<u32>,
    /// 三立即数实参 `(tag, 旗, mode)`；`None`＝非三立即数。
    pub args: Option<[i32; 3]>,
}

/// 单位宿主请求站表（S8 单位归属 18 站，按站地址升序）。
pub const UNIT_REQUESTER_SITES: [UnitRequesterSite; 18] = [
    UnitRequesterSite {
        row: 1,
        site: 0x6f6a_0e95,
        host: 0x6f6a_0d80,
        slot: Some(SLOT_8C),
        args: Some([0, 0x0, 0]),
    },
    UnitRequesterSite {
        row: 2,
        site: 0x6f6a_0ea9,
        host: 0x6f6a_0d80,
        slot: Some(SLOT_90),
        args: Some([4, 0x0, 0]),
    },
    UnitRequesterSite {
        row: 3,
        site: 0x6f6a_0ffc,
        host: 0x6f6a_0f60,
        slot: Some(SLOT_8C),
        args: Some([0, 0x0, 0]),
    },
    UnitRequesterSite {
        row: 4,
        site: 0x6f6a_1010,
        host: 0x6f6a_0f60,
        slot: Some(SLOT_90),
        args: Some([4, 0x0, 0]),
    },
    UnitRequesterSite {
        row: 18,
        site: 0x6f64_c72f,
        host: 0x6f64_c6a0,
        slot: Some(SLOT_8C),
        args: Some([4, 0x0, 1]),
    },
    UnitRequesterSite {
        row: 19,
        site: 0x6f64_c752,
        host: 0x6f64_c6a0,
        slot: Some(SLOT_8C),
        args: Some([5, 0x40, 1]),
    },
    UnitRequesterSite {
        row: 20,
        site: 0x6f64_c820,
        host: 0x6f64_c780,
        slot: Some(SLOT_8C),
        args: Some([4, 0x0, 1]),
    },
    UnitRequesterSite {
        row: 21,
        site: 0x6f64_c891,
        host: 0x6f64_c780,
        slot: Some(SLOT_8C),
        args: Some([5, 0x40, 1]),
    },
    UnitRequesterSite {
        row: 22,
        site: 0x6f66_b7d9,
        host: 0x6f66_b7b0,
        slot: Some(SLOT_8C),
        args: Some([0, 0x200, 1]),
    },
    UnitRequesterSite {
        row: 23,
        site: 0x6f66_b80d,
        host: 0x6f66_b7b0,
        slot: None,
        args: None,
    },
    UnitRequesterSite {
        row: 24,
        site: 0x6f67_8026,
        host: 0x6f67_7ef0,
        slot: Some(SLOT_8C),
        args: Some([4, 0x200, 1]),
    },
    UnitRequesterSite {
        row: 25,
        site: 0x6f67_e80b,
        host: 0x6f67_e7b0,
        slot: Some(SLOT_8C),
        args: Some([1, 0x0, 1]),
    },
    UnitRequesterSite {
        row: 26,
        site: 0x6f67_e8f1,
        host: 0x6f67_e8c0,
        slot: Some(SLOT_8C),
        args: Some([2, 0x0, 0]),
    },
    UnitRequesterSite {
        row: 27,
        site: 0x6f67_ea01,
        host: 0x6f67_e9d0,
        slot: Some(SLOT_8C),
        args: Some([2, 0x0, 0]),
    },
    UnitRequesterSite {
        row: 28,
        site: 0x6f67_ebd0,
        host: 0x6f67_eb90,
        slot: Some(SLOT_8C),
        args: Some([3, 0x0, 1]),
    },
    UnitRequesterSite {
        row: 29,
        site: 0x6f6a_6147,
        host: 0x6f6a_6050,
        slot: Some(SLOT_8C),
        args: Some([0, 0x0, 0]),
    },
    UnitRequesterSite {
        row: 30,
        site: 0x6f6a_6173,
        host: 0x6f6a_6050,
        slot: None,
        args: None,
    },
    UnitRequesterSite {
        row: 38,
        site: 0x6f1d_a5c6,
        host: 0x6f1d_a540,
        slot: Some(SLOT_8C),
        args: None,
    },
];

/// 事件记录结果槽（`+0x1c`）初值（I2：首派发回调收到的 cur＝−1）。
pub const EVENT_RESULT_INITIAL: i32 = -1;

/// 加次标签体 `FUN_6f64c440`：已存在（含索引 0）⇒ 假；count ≥ 6 ⇒ 假；否则追加、真。
pub fn tag_add(tags: &mut Vec<u32>, tag: u32) -> bool {
    if tags.contains(&tag) || tags.len() >= UNIT_TAG_TABLE_CAP {
        return false;
    }
    tags.push(tag);
    true
}

/// 撤标签体 `FUN_6f6776c0`：自索引 1 扫描，命中即与末位交换删除、真；无 ⇒ 假。
pub fn tag_remove(tags: &mut Vec<u32>, tag: u32) -> bool {
    match tags.iter().skip(1).position(|&t| t == tag) {
        Some(i) => {
            tags.swap_remove(i + 1);
            true
        }
        None => false,
    }
}

/// 主标签读取体 `FUN_6f668db0`：标签数 0 ⇒ 0，否则 `[unit+0x2e0]`。
pub fn main_tag(tags: &[u32]) -> u32 {
    tags.first().copied().unwrap_or(0)
}

/// 两切换回调的速度输入（速度访问体 `FUN_6f03d9b0`／`FUN_6f03d9f0` 的替身面——显式输入）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SwitchInputs {
    /// 速率访问体读数（与门 1.0f 比较）。
    pub rate: f32,
    /// 速度分量是否过站立回调的门（`[0x6fa4d4d8]`＝0.15f；钉值级、未执行向量）。
    pub stand_vel_over_gate: bool,
    /// 速度分量是否过行走回调的门（`[0x6f95be1c]`＝0.01f；钉值级、未执行向量）。
    pub walk_vel_over_gate: bool,
    /// `[unit+0x2f8]`：fast 判据的低阈值。
    pub fast_lo: f32,
    /// `[unit+0x2fc]`：fast 判据的高阈值。
    pub fast_hi: f32,
}

/// 行进判定的速率门 `[0x6f950d8c]`（I0）。
pub const SWITCH_RATE_GATE: f32 = 1.0;
/// 站立切换回调的速度分量门 `[0x6fa4d4d8]`（I0；钉值级）。
pub const STAND_VEL_GATE: f32 = 0.15;
/// 行走切换回调的速度分量门 `[0x6f95be1c]`（I0；钉值级）。
pub const WALK_VEL_GATE: f32 = 0.01;

/// 登记为精灵事件回调的两切换体（登记形 `push <本函数>; call FUN_6f18edb0`，kind 8）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SwitchCallback {
    /// 站立切换回调 `FUN_6f64c6a0`。
    Stand,
    /// 行走切换回调 `FUN_6f64c780`。
    Walk,
}

/// 两切换回调的登记 kind（`FUN_6f18edb0(精灵, 8, …)`）。
pub const SPRITE_EVENT_KIND_SWITCH: u8 = 8;

/// 出生／站立切换体 `FUN_6f66b7b0` 第二站的两路（S8.23／S8 两路乙：两站先后与条件未逐——显式选路）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BirthStandSecond {
    /// 经槽 `+0x8c`：`(4,0x200,1)`。
    FlagRestore,
    /// 经槽 `+0x90`：`(4,0,1)`。
    Plain,
}

/// 双向站立请求体 `FUN_6f6a6050` 第二站的两路（S8.30／S8 两路甲；选路条件未逐——显式选路）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BidirectionalSecond {
    /// 经槽 `+0x90`：`(4,0,(x==0))`。
    ViaSlot90,
    /// 经槽 `+0x8c`：`(4,(x==0),1)`。
    ViaSlot8c,
}

impl UnitAnim {
    /// CUnit 虚槽 `+0x8c`＝`FUN_6f67bb90(tag, 旗, mode)`：返回首候选时长（秒；空媒体 0.0）。
    pub fn slot_8c(&mut self, media: &UnitMedia, tag: u32, flag: u32, mode: u32) -> f32 {
        if mode != 0 {
            // vt[0x98]（FUN_6f6356e0，订单相关性通知）：体未逐——只登记。
            self.side_events.push(AnimSideEvent::OrderNotify);
        }
        // unit+0x2e0[0]←tag（标签数不动）。
        if self.tags.is_empty() {
            self.tags.push(tag);
        } else {
            self.tags[0] = tag;
        }
        self.funnel(media, flag)
    }

    /// CUnit 虚槽 `+0x90`＝`FUN_6f675e90`：同 [`Self::slot_8c`]，旗 `|1`。
    pub fn slot_90(&mut self, media: &UnitMedia, tag: u32, flag: u32, mode: u32) -> f32 {
        self.slot_8c(media, tag, flag | 1, mode)
    }

    /// 漏斗 `FUN_6f6a0ae0(单位, (&标签数组, 标签数, 旗))`：精灵空媒体 ⇒ 0.0，否则请求体。
    fn funnel(&mut self, media: &UnitMedia, flag: u32) -> f32 {
        if media.is_empty() {
            return 0.0;
        }
        let ids = self.tags.clone();
        self.request_ids(media, &ids, flag)
    }

    // ───── 单位归属请求方（S8 单位归属站） ─────

    /// 建精灵体 `FUN_6f6a0d80`（站 0x6f6a0e95／0x6f6a0ea9，S8.1–S8.2）：`+0x8c(0,0,0)` 后 `+0x90(4,0,0)`。
    pub fn build_sprite(&mut self, media: &UnitMedia) {
        self.slot_8c(media, TAG_BIRTH, 0, 0);
        self.slot_90(media, TAG_STAND, 0, 0);
    }

    /// 换模型体 `FUN_6f6a0f60`（站 0x6f6a0ffc／0x6f6a1010，S8.3–S8.4）：同建精灵体两站。
    pub fn change_model(&mut self, media: &UnitMedia) {
        self.build_sprite(media);
    }

    /// 死亡请求体 `FUN_6f67e7b0`（站 0x6f67e80b，S8.25）：`+0x8c(1,0,1)`。
    pub fn request_death(&mut self, media: &UnitMedia) -> f32 {
        self.slot_8c(media, TAG_DEATH, 0, 1)
    }

    /// 腐朽请求体 `FUN_6f67e8c0`（站 0x6f67e8f1，S8.26）：`[unit+0x5c]&0x200` 时清该位并加 `flesh`(0x1b)，再 `+0x8c(2,0,0)`。
    pub fn request_decay_flesh(&mut self, media: &UnitMedia, flags_5c: &mut u32) -> f32 {
        if *flags_5c & FLAG_5C_READY_0X200 != 0 {
            *flags_5c &= !FLAG_5C_READY_0X200;
            tag_add(&mut self.tags, TAG_FLESH);
        }
        self.slot_8c(media, TAG_DECAY, 0, 0)
    }

    /// 腐朽（骨）请求体 `FUN_6f67e9d0`（站 0x6f67ea01，S8.27）：撤 `flesh` 后 `+0x8c(2,0,0)`。
    pub fn request_decay_bone(&mut self, media: &UnitMedia) -> f32 {
        tag_remove(&mut self.tags, TAG_FLESH);
        self.slot_8c(media, TAG_DECAY, 0, 0)
    }

    /// 消散请求体 `FUN_6f67eb90`（站 0x6f67ebd0，S8.28）：`+0x8c(3,0,1)`。
    pub fn request_dissipate(&mut self, media: &UnitMedia) -> f32 {
        self.slot_8c(media, TAG_DISSIPATE, 0, 1)
    }

    /// `FUN_6f677ef0`（站 0x6f678026，S8.24；复生族宿主）：`+0x8c(4,0x200,1)`。
    pub fn request_stand_restore(&mut self, media: &UnitMedia) -> f32 {
        self.slot_8c(media, TAG_STAND, FLAG_RESTORE_0X200, 1)
    }

    /// 出生／站立切换体 `FUN_6f66b7b0`（站 0x6f66b7d9，S8.22）：`+0x8c(0,0x200,1)` 后走 [`BirthStandSecond`] 两路之一。
    pub fn request_birth_stand(&mut self, media: &UnitMedia, second: BirthStandSecond) -> f32 {
        self.slot_8c(media, TAG_BIRTH, FLAG_RESTORE_0X200, 1);
        match second {
            BirthStandSecond::FlagRestore => self.slot_8c(media, TAG_STAND, FLAG_RESTORE_0X200, 1),
            BirthStandSecond::Plain => self.slot_90(media, TAG_STAND, 0, 1),
        }
    }

    /// 双向站立请求体 `FUN_6f6a6050`（站 0x6f6a6147／0x6f6a6173，S8.29–S8.30）：`[ebp+0xc]≠0` 时先 `+0x8c(0,0,0)`；
    /// 随后走 [`BidirectionalSecond`] 两路之一。
    pub fn request_bidirectional_stand(
        &mut self,
        media: &UnitMedia,
        arg_nonzero: bool,
        x: u8,
        second: BidirectionalSecond,
    ) -> f32 {
        if arg_nonzero {
            self.slot_8c(media, TAG_BIRTH, 0, 0);
        }
        let x_is_zero = u32::from(x == 0);
        match second {
            // 两路的三元皆按 (tag, 旗, mode)：经 +0x90 者 mode＝(x==0)（`push eax` 在 `push 0` 之前）。
            BidirectionalSecond::ViaSlot8c => self.slot_8c(media, TAG_STAND, x_is_zero, 1),
            BidirectionalSecond::ViaSlot90 => self.slot_90(media, TAG_STAND, 0, x_is_zero),
        }
    }

    // ───── 两切换回调（I1 决策表） ─────

    /// 站立切换回调 `FUN_6f64c6a0(ecx=单位, edx=&cur, (浮点))`：返回是否发了请求。
    pub fn stand_switch(&mut self, media: &UnitMedia, inp: &SwitchInputs, cur: i32) -> bool {
        let moving = inp.rate > SWITCH_RATE_GATE || inp.stand_vel_over_gate;
        let walk = TAG_WALK as i32;
        if moving && cur != walk {
            self.slot_8c(media, TAG_WALK, FLAG_RANDOM_START, 1);
            true
        } else if !moving && cur == walk {
            self.slot_8c(media, TAG_STAND, 0, 1);
            true
        } else {
            false
        }
    }

    /// 行走切换回调 `FUN_6f64c780`：返回是否发了请求或改了标签表。
    pub fn walk_switch(&mut self, media: &UnitMedia, inp: &SwitchInputs, cur: i32) -> bool {
        let moving = inp.rate > SWITCH_RATE_GATE || inp.walk_vel_over_gate;
        let walk = TAG_WALK as i32;
        if !moving {
            if cur == walk {
                tag_remove(&mut self.tags, TAG_FAST);
                self.slot_8c(media, TAG_STAND, 0, 1);
                return true;
            }
            return false;
        }
        // fast = |速率−[unit+0x2fc]| ≤ |速率−[unit+0x2f8]|：真则加 fast、否则撤。
        let fast = (inp.rate - inp.fast_hi).abs() <= (inp.rate - inp.fast_lo).abs();
        let changed = if fast {
            tag_add(&mut self.tags, TAG_FAST)
        } else {
            tag_remove(&mut self.tags, TAG_FAST)
        };
        if cur != walk || changed {
            self.slot_8c(media, TAG_WALK, FLAG_RANDOM_START, 1);
            return true;
        }
        changed
    }

    // ───── 精灵事件登记／派发（I2） ─────

    /// 登记体 `FUN_6f18edb0(精灵, kind, 回调, 上下文, 浮点)`：事件记录 `+0xd |= 4`、`+0x10=回调`。
    pub fn register_event(&mut self, kind: u8, callback: SwitchCallback) {
        self.events.insert(kind, callback);
    }

    /// 登记位是否在（事件记录 `+0xd & 4`）。
    pub fn event_registered(&self, kind: u8) -> bool {
        self.events.contains_key(&kind)
    }

    /// 派发 `FUN_6f18ead0(精灵, kind)`：有登记 ⇒ 调回调（结果槽初值 −1）并清登记位（一次性），返回真；
    /// 无登记 ⇒ 不进回调，返回假（引擎返 −1）。
    pub fn dispatch_event(&mut self, media: &UnitMedia, kind: u8, inp: &SwitchInputs) -> bool {
        let Some(callback) = self.events.remove(&kind) else {
            return false;
        };
        match callback {
            SwitchCallback::Stand => self.stand_switch(media, inp, EVENT_RESULT_INITIAL),
            SwitchCallback::Walk => self.walk_switch(media, inp, EVENT_RESULT_INITIAL),
        };
        true
    }
}
