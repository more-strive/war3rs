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
/// CAbilityRoot::初始化追加的次标签（6f4192b3）。
pub const TAG_ALTERNATE: u32 = 0xb;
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

/// 建单位链（E-0336 增补（UANIM-EV5）面④＋增补（UANIM-EV6）面①②＝`docs/evidence/e0336.md` 行 270–276、
/// 371–390；摘要 `e0336e-uanim-ev5-static.txt` 与 `e0336e-uanim-ev6-static.txt`）。
/// `FUN_6f630f20`（唯一带无条件 `vt[0x8c](4,0,0)` 尾站的 0x502 包装）全镜像恰 5 E8 站：
/// `CreateUnit`（漏斗共享 `CreateUnit`/`CreateUnitAtLoc`/`CreateUnitByName`/`CreateUnitAtLocByName` 四名）、
/// `CreateBlightedGoldmine`×2（`'ngol'`/`'ugol'`）、`CreateCorpse`（归死亡/造尸域）与 `PlaceRandomUnit`；
/// `RestoreUnit` 经 `0x6f227d20@0x6f227d92` 直调 `FUN_6f65a140`（无尾站，不得复用 `create_station`）。
pub mod creation {
    /// `CreateUnit` native 臂 `FUN_6f1deef0`（真体续段 0x6f1def0d..0x6f1def4f——`func_end=0x6f1def0d`
    /// 恰是首个 `jne` 目标＝`ret` 截断伪影，EV5 面④(b) 定谳；R141「7 层不见创建核」读法撤销）。
    pub const FN_CREATE_UNIT_ARM: u32 = 0x6f1d_eef0;
    /// `CreateUnitAtLoc` 包装 `FUN_6f1def50`：`FUN_6f1d0010` 定位解析→null ⇒ 返 0（零请求）；非空则解包
    /// `[loc+0x24]/[loc+0x28]` **尾调臂**（E-0253 §3 薄包装转发契约；EV5 面④「变体漏斗全闭」）⇒ 与臂同漏斗。
    pub const FN_CREATE_UNIT_AT_LOC: u32 = 0x6f1d_ef50;
    /// `CreateUnitAtLocByName` 包装 `FUN_6f1defa0`（45B；**勘正 EV5 摘要行 594/607 与 `0x6f1defd0` 互反**）：
    /// 先经 `FUN_6f0516f0`＋`FUN_6f1c2870` 串→id（`-1` 即返 0，先于 `loc` 门与 `player` 门），成功则覆写
    /// `[ebp+0xc]` 并于 `0x6f1defc4` 尾跳 `0x6f1def50`（`CreateUnitAtLoc`）。
    pub const FN_CREATE_UNIT_AT_LOC_BY_NAME: u32 = 0x6f1d_efa0;
    /// `CreateUnitByName` 包装 `FUN_6f1defd0`（45B；**勘正 EV5 摘要行 594/607 与 `0x6f1defa0` 互反**）：
    /// 先经 `FUN_6f0516f0`＋`FUN_6f1c2870` 串→id（`-1` 即返 0，先于 `player` 门），成功则覆写
    /// `[ebp+0xc]` 并于 `0x6f1deff4` 尾跳 `0x6f1deef0`（`CreateUnit`）。
    pub const FN_CREATE_UNIT_BY_NAME: u32 = 0x6f1d_efd0;
    /// 单位类型名→unitId 查表体 `FUN_6f1c2870`（40B，`ret 4`；null 串或查表 miss 均返 `-1`）。
    pub const FN_UNIT_ID_LOOKUP: u32 = 0x6f1c_2870;
    /// `CreateUnitAtLocByName` 覆参＋尾跳 `0x6f1def50` 字节钉站（`89450c5de983ffffff`）。
    pub const BYNAME_TAIL_JUMP_AT_LOC: u32 = 0x6f1d_efc4;
    /// `CreateUnitByName` 覆参＋尾跳 `0x6f1deef0` 字节钉站（`89450c5de9f3feffff`）。
    pub const BYNAME_TAIL_JUMP_UNIT: u32 = 0x6f1d_eff4;
    /// `CreateBlightedGoldmine` 臂 `FUN_6f1dd900`（先建 `'ngol'`@`0x6f1dd93d` 隐藏，再建 `'ugol'`@`0x6f1dd965`）。
    pub const FN_CREATE_BLIGHTED_GOLDMINE: u32 = 0x6f1d_d900;
    /// `CreateCorpse` 臂 `FUN_6f1ddab0`（`0x6f1ddaeb` 调 `FUN_6f630f20` 后立即转尸体；顺勘 e0328 L90 `0x6f1dd9e0`）。
    pub const FN_CREATE_CORPSE: u32 = 0x6f1d_dab0;
    /// `PlaceRandomUnit` 池抽取体 `FUN_6f222910`（`0x6f2229ef` 直调 `FUN_6f630f20`）。
    pub const FN_PLACE_RANDOM_UNIT_CORE: u32 = 0x6f22_2910;
    /// `RestoreUnit` 重建核心体 `FUN_6f227d20`（`0x6f227d92` 直调 `FUN_6f65a140`，无尾站）。
    pub const FN_RESTORE_UNIT_BUILD: u32 = 0x6f22_7d20;
    /// `RestoreUnit` 直调共享建单位体站址（全 31 站 `[01]`，无尾站）。
    pub const RESTORE_UNIT_DIRECT_SITE: u32 = 0x6f22_7d92;
    /// 建单位包装 `FUN_6f630f20`（0x3C B，`ret 0xc`）：`push -1; push 1; push 0x502; push face/y/x`→共享体；
    /// 成功再投 `vt[0x8c](4,0,0)`。**0x502 是 native 建单位共享 kind**（CreateUnit 与 CreateCorpse 同经此
    /// 包装）——EV5 面④ 对 E-0264「造尸包装」读法的勘正。
    pub const FN_CREATE_WRAPPER: u32 = 0x6f63_0f20;
    /// 共享建单位体 `FUN_6f65a140`（全镜像恰 31 E8 / 0 E9 / 0 dw；其内无条件 `call [vt+0x1ac]`＝初始化体）。
    pub const FN_CREATE_BODY: u32 = 0x6f65_a140;
    /// 共享建单位体 `FUN_6f65a140` 全镜像 E8 站总数（EV6 F2-5/F2-6：31/31 CFG 定界闭合）。
    pub const SHARED_CREATE_BODY_SITE_COUNT: usize = 31;
    /// 初始化体 `FUN_6f66c930`（`vt+0x1ac` 槽体；尾段 0x6f66ceb9＝出生→站立(记录,1,1)）。
    pub const FN_CREATE_INIT_BODY: u32 = 0x6f66_c930;
    /// 共享创建 kind 常量（`push 0x502`，站 0x6f630f28）。
    pub const CREATE_KIND_SHARED: u32 = 0x502;
    /// 包装体成功后的独立站立请求 `(tag, 旗, mode)`＝`vt[0x8c](4,0,0)`（压栈序 0x6f630f45／47／49，
    /// 槽取 0x6f630f4b，调用 0x6f630f51，返回时长 `fstp st(0)` 丢弃 0x6f630f53）。
    pub const TRAILING_STAND_REQUEST: [u32; 3] = [super::TAG_STAND, 0, 0];
    /// `FUN_6f630f20`（带无条件 `vt[0x8c](4,0,0)` 尾站）全镜像恰 5 个 E8 调用站（升序；EV6 F2-1）。
    pub const WRAPPER_6F630F20_SITES: [(u32, u32, &str); 5] = [
        (
            0x6f1d_d93d,
            FN_CREATE_BLIGHTED_GOLDMINE,
            "CreateBlightedGoldmine 'ngol'(slot 0xf+隐藏)",
        ),
        (
            0x6f1d_d965,
            FN_CREATE_BLIGHTED_GOLDMINE,
            "CreateBlightedGoldmine 'ugol'(调用者槽)",
        ),
        (
            0x6f1d_daeb,
            FN_CREATE_CORPSE,
            "CreateCorpse(经包装后立即转尸体，归死亡/造尸域)",
        ),
        (
            0x6f1d_ef2e,
            FN_CREATE_UNIT_ARM,
            "CreateUnit 漏斗(共享 CreateUnit/AtLoc/ByName/AtLocByName)",
        ),
        (
            0x6f22_29ef,
            FN_PLACE_RANDOM_UNIT_CORE,
            "PlaceRandomUnit 池抽取体",
        ),
    ];
    /// 共享体 `FUN_6f65a140` 其余 30 站中唯二存在异形 `vt[0x8c]` 后继的站（0 站带无条件 `(4,0,0)`；EV6 F2-7）。
    pub const SHARED_CREATE_BODY_VARIANT_POST_ANIM_SITES: [(u32, u32, &str); 2] = [
        (
            0x6f52_cf07,
            0x6f52_ce40,
            "[10] 'Aegm' 缠绕金矿：条件支 vt[0x8c](4,0,1)",
        ),
        (
            0x6f5b_950d,
            0x6f5b_94b0,
            "[22] CAbilityExhume::vt+0x428：腐朽 vt[0x8c](2,0x200,1)",
        ),
    ];
    /// 链上站（站, 宿主, 形）——机械对拍用；字节窗在 EV5 摘要面④b。
    pub const FUNNEL_STATIONS: [(u32, u32, &str); 4] = [
        (
            0x6f1d_ef2e,
            FN_CREATE_UNIT_ARM,
            "arm 续段 E8 直调 0x502 包装",
        ),
        (0x6f63_0f36, FN_CREATE_WRAPPER, "包装 E8 共享建单位体"),
        (0x6f65_a3be, FN_CREATE_BODY, "共享体无条件 call [vt+0x1ac]"),
        (
            0x6f66_ceb9,
            FN_CREATE_INIT_BODY,
            "初始化体尾段出生→站立(1,1)",
        ),
    ];
}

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

/// 槽体只改首标签，保留已登记的次标签。
pub(crate) fn set_main_tag(tags: &mut Vec<u32>, tag: u32) {
    if let Some(primary) = tags.first_mut() {
        *primary = tag;
    } else {
        tags.push(tag);
    }
}

/// 主标签读取体 `FUN_6f668db0`：标签数 0 ⇒ 0，否则 `[unit+0x2e0]`。
pub fn main_tag(tags: &[u32]) -> u32 {
    tags.first().copied().unwrap_or(0)
}

/// 双向站立请求体 `FUN_6f6a6050` 第二站的两路（S8.30／S8 两路甲；选路条件未逐——显式选路。
/// 真选路＝[`UnitAnim::request_revive_stand`] 的 arg1 门＋排除查询极性，e0336.md 增补（一）emu R1/R2）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BidirectionalSecond {
    /// 经槽 `+0x90`：`(4,0,(x==0))`。
    ViaSlot90,
    /// 经槽 `+0x8c`：`(4,(x==0),1)`。
    ViaSlot8c,
}

/// 复生体 `FUN_6f6a6050` 的显式输入（树内非动画面；e0336.md 增补（一））。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReviveInputs {
    /// `FUN_6f6a4f70(单位, 0, 0x6fbed0f0)` 排除查询读数。第三实参常量 `0x6fbed0f0` 未钉——只登记不展开。
    pub exclusion_query: u32,
    /// 归一替路读数 `[vt+0x130](&out)`（`|x−1.0|<0.001f` 时取；替值显式输入）。
    pub vt130_normalized: f32,
    /// 归一钳制上界 `[0x6fb593ec]`（否则 `min(x, 钳)`）。
    pub clamp_6fb593ec: f32,
}

/// 复生体树内非动画调用记录（显式输入的调用面；引擎序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviveCall {
    /// `FUN_6f03ed90([unit+0x70], edi, 0)`——edi＝调用方遗留值＝无效参（勿转录成行为）。
    LifeWrite6f03ed90,
    /// `FUN_6f633860`。
    Call6f633860,
    /// `vt+0xf4()`。
    VtSlot0xf4,
    /// `vt+0x148(0,1,1)`。
    VtSlot0x148,
    /// `FUN_6f233bc0([0x6fbe4238]+0x34, …)`。
    Call6f233bc0,
    /// `FUN_6f6a4f70(单位, 0, 0x6fbed0f0)` 排除查询。
    ExclusionQuery6f6a4f70,
    /// 尾段 `FUN_6f6a6740`。
    Tail6f6a6740,
}

/// 复生体 `FUN_6f6a6050` 的产出。
#[derive(Debug, Clone, PartialEq)]
pub struct ReviveOutcome {
    /// 归一后的 arg0（软减 1.0f；`|x−1.0|<0.001f` ⇒ `vt+0x130` 替值、否则 `min(x, 钳)`）——下游消费点未钉，只记录。
    pub normalized: f32,
    /// 排除查询读数是否为 0（两路第二站的极性位）。
    pub exclusion_zero: bool,
    /// 非动画调用记录（引擎序；不含两站与尾段——见 [`ReviveCall`] 尾臂）。
    pub calls: Vec<ReviveCall>,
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
        set_main_tag(&mut self.tags, tag);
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

    /// **创建站台**（0x502 包装 `FUN_6f630f20` 的成功出口；E-0336 增补（UANIM-EV5）面④）：
    /// 共享建单位体 `FUN_6f65a140` 内初始化体尾段已完成出生→站立（站 0x6f66ceb9＝
    /// [`Self::birth_stand_chain`] 两站，经 `super::lifecycle::UnitAnim::birth_stand_chain`），
    /// 其返回非空后包装体再投**独立站立请求** `vt[0x8c](4,0,0)`（站 0x6f630f45–51；时长 `fstp` 丢弃）。
    ///
    /// 三处原版站点不合并：本函数＝0x502 包装（native 创建）；
    /// [`Self::build_sprite`]＝建精灵体 `FUN_6f6a0d80` 两站（挂接时）；
    /// [`Self::request_birth_stand`]＝`FUN_6f66b7b0` 其余 E8 方直呼（订单体／vt+0x40 体等，无尾站）。
    /// 创建失败（共享体返 0，包装 `je 0x6f630f57`）⇒ 本函数不被调用（调用方只在句柄非 0 时登记）。
    /// 返回出生首站时长（秒）。
    pub fn create_station(&mut self, media: &UnitMedia) -> f32 {
        self.create_station_with_root(media, false)
    }

    pub(super) fn create_station_with_root(&mut self, media: &UnitMedia, rooted: bool) -> f32 {
        let duration = self.init_birth_stand(media, rooted);
        let [tag, flag, mode] = creation::TRAILING_STAND_REQUEST;
        self.slot_8c(media, tag, flag, mode);
        duration
    }

    /// 共享创建体内，能力初始化在出生站之后、包装体的独立站立请求之前。
    pub(super) fn init_birth_stand(&mut self, media: &UnitMedia, rooted: bool) -> f32 {
        let duration = self.birth_stand_chain(media);
        if rooted {
            // 6f4192bd/2d5/2e9。第二站固定走 +90，不按出生时长分支。
            tag_add(&mut self.tags, TAG_ALTERNATE);
            self.slot_8c(media, TAG_BIRTH, FLAG_RESTORE_0X200, 1);
            self.slot_90(media, TAG_STAND, 0, 1);
        }
        duration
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

    /// 复生体 `FUN_6f6a6050(单位, arg0=&浮点, arg1)` 全式（e0336.md 增补（一）；emu R1/R2 位级；301B，ret 8）：
    /// - 门 vt+0x13c≠0（CUnit 下＝`FUN_6f671fc0`＝`[+0x5c]` 死亡位 0x100 取值器——**已死才走**；链式读法勘正）；
    /// - arg0 归一（软减 1.0f；`|x−1.0|<0.001f`〔0x6fb59398〕⇒ 取 `[vt+0x130](&out)` 替值、否则 `min(x, [0x6fb593ec])`）；
    /// - 非动画调用做显式输入的调用记录（`FUN_6f03ed90([unit+0x70], edi, 0)` 的 edi＝调用方遗留值＝无效参，勿转录成行为）；
    /// - **arg1≠0 ⇒ `+0x8c(0,0,0)`→`+0x90(4,0,(排除查询==0))`；arg1==0 ⇒ `+0x8c(4,(排除查询==0),1)`**；
    /// - 尾 `FUN_6f6a6740`。
    ///
    /// `death_bit_set`＝门读数（`[flags_5c>>8]&1`——flags_5c 由调用方持有）。门未过 ⇒ `None`（不投）。
    pub fn request_revive_stand(
        &mut self,
        media: &UnitMedia,
        death_bit_set: bool,
        arg0: f32,
        arg1_nonzero: bool,
        inputs: ReviveInputs,
    ) -> Option<ReviveOutcome> {
        if !death_bit_set {
            return None;
        }
        // arg0 归一（软浮点减法与硬件 f32 语义一致；阈值常量 [0x6fb59398]=0.001f）。
        let normalized = if (arg0 - 1.0).abs() < 0.001 {
            inputs.vt130_normalized
        } else {
            arg0.min(inputs.clamp_6fb593ec)
        };
        let mut calls = vec![
            ReviveCall::LifeWrite6f03ed90,
            ReviveCall::Call6f633860,
            ReviveCall::VtSlot0xf4,
            ReviveCall::VtSlot0x148,
            ReviveCall::Call6f233bc0,
            ReviveCall::ExclusionQuery6f6a4f70,
        ];
        let exclusion_zero = inputs.exclusion_query == 0;
        if arg1_nonzero {
            self.slot_8c(media, TAG_BIRTH, 0, 0);
            self.slot_90(media, TAG_STAND, 0, u32::from(exclusion_zero));
        } else {
            self.slot_8c(media, TAG_STAND, u32::from(exclusion_zero), 1);
        }
        calls.push(ReviveCall::Tail6f6a6740);
        Some(ReviveOutcome {
            normalized,
            exclusion_zero,
            calls,
        })
    }

    /// 0xD01DA 处理链模型（e0336.md 增补（一）；静态探针 20/21）：世界消息分派包装 `FUN_6f407770` 的 case 0xD01DA
    /// →观察者解析体 `FUN_6f3dbe50`（观察者对 `[obj+0x138/0x13c]`/`[0x144/0x148]` 经 `FUN_6f044150` 解析→
    /// 对解析出的单位 `vt+0x130(&out,1)`）→**复生体（arg1＝该调用返回值）**。
    /// `observer_vt130_ret`＝`vt+0x130(&out,1)` 返回值显式输入（观察者对解析未钉——不落）；门与两路见
    /// [`Self::request_revive_stand`]。英雄复活是否投 0xD01DA 未取证——接线沿留（e0336.md 消费注记二）。
    pub fn revive_message_dispatch(
        &mut self,
        media: &UnitMedia,
        death_bit_set: bool,
        observer_vt130_ret: u32,
        inputs: ReviveInputs,
    ) -> Option<ReviveOutcome> {
        self.request_revive_stand(
            media,
            death_bit_set,
            // arg0＝vt+0x130 的 out（观察者链替值面——显式输入直通）。
            inputs.vt130_normalized,
            observer_vt130_ret != 0,
            inputs,
        )
    }
}
