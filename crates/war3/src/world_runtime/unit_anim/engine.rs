//! 引擎侧请求方（E-0332 落码契约 8；事实①⑩）——接线面，按 S1／S8／I 节。
//!
//! 证据契约：
//! - **标签表原语**（S1 pins）：加次标签体 `FUN_6f64c440(单位, tag)`——含索引 0 的查重、count ≥ 6 拒、否则追加；
//!   撤标签体 `FUN_6f6776c0(单位, tag)`——自索引 1 扫描、交换删、count−1；主标签读取体 `FUN_6f668db0`——标签数 0 ⇒ 0，
//!   否则 `[unit+0x2e0]`。
//! - **CUnit 虚槽**：`+0x8c`＝`FUN_6f67bb90(tag, 旗, mode)`——`mode≠0 ⇒ vt[0x98]()` 先调 → `unit+0x2e0[0]←tag` → 漏斗
//!   `FUN_6f6a0ae0(单位, (&标签数组, 标签数, 旗))` → 请求体；`+0x90`＝`FUN_6f675e90` 同体但旗 `|1`。
//! - **单位归属请求方**（S8.1–S8.4、S8.18–S8.30、S8.38）见各函数注；生命周期四站（`FUN_6f672d60` 消息分派体）与
//!   出生站立两路（按时长选路——E-0336 ⑤⑥）的调用点在 [`super::lifecycle`]。
//! - **两切换回调、走速查询、登记宿主与每帧泵**（E-0336 ②③）在 [`super::switch`]；**精灵事件核**（E-0336 ①）在
//!   [`super::sprite_event`]。槽 `+0x8c`／`+0x90` 的入口实参入审计流 [`UnitAnim::take_slot_calls`]。

use super::media::UnitMedia;
use super::ring::FLAG_RESTORE_0X200;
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
/// 次标签：swim。
pub const TAG_SWIM: u32 = 0x3c;

/// `unit+0x5c` 的腐化就绪位（flesh 位；腐朽两站处理器的门——E-0336 ⑤；写方未取证——E-0264 未决）。
pub const FLAG_5C_READY_0X200: u32 = 0x200;

/// 双向站立请求体 `FUN_6f6a6050`（S8.29–S8.30）。
pub const FN_BIDIRECTIONAL_STAND: u32 = 0x6f6a_6050;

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

/// 槽 `+0x8c`／`+0x90` 入口调用审计流的一行（调用方视角的原始实参——`+0x90` 不含槽体内的旗 `|1`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotCall {
    /// 被调虚槽（`SLOT_8C`／`SLOT_90`）。
    pub slot: u32,
    pub tag: u32,
    pub flag: u32,
    pub mode: u32,
}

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
        self.slot_calls.push(SlotCall {
            slot: SLOT_8C,
            tag,
            flag,
            mode,
        });
        self.slot_body(media, tag, flag, mode)
    }

    /// CUnit 虚槽 `+0x90`＝`FUN_6f675e90`：同 [`Self::slot_8c`]，旗 `|1`。
    pub fn slot_90(&mut self, media: &UnitMedia, tag: u32, flag: u32, mode: u32) -> f32 {
        self.slot_calls.push(SlotCall {
            slot: SLOT_90,
            tag,
            flag,
            mode,
        });
        self.slot_body(media, tag, flag | 1, mode)
    }

    /// 两槽同体：mode≠0 ⇒ 订单相关性通知先调；主标签写入；漏斗。
    fn slot_body(&mut self, media: &UnitMedia, tag: u32, flag: u32, mode: u32) -> f32 {
        if mode != 0 {
            // vt[0x98]（FUN_6f6356e0，订单相关性通知——E-0336 ④ 钉值级）：体未逐——只登记。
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

    /// 漏斗 `FUN_6f6a0ae0(单位, (&标签数组, 标签数, 旗))`：精灵空媒体 ⇒ 0.0，否则请求体。
    pub(super) fn funnel(&mut self, media: &UnitMedia, flag: u32) -> f32 {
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

    /// `FUN_6f677ef0`（站 0x6f678026，S8.24；复生族宿主）：`+0x8c(4,0x200,1)`。
    pub fn request_stand_restore(&mut self, media: &UnitMedia) -> f32 {
        self.slot_8c(media, TAG_STAND, FLAG_RESTORE_0X200, 1)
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
}
