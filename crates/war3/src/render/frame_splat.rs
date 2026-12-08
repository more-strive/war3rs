//! 0xa0 叠层帧带（E-0268 增补 A/B 消费·SPLAT-W2 窗；SPLAT-W3 层 7 提交面；
//! SPLAT-W4 全七站提交面；**SPLAT-W5 窗 2026-12-08：消费 E-0300 增补十五 SPLAT-EV2
//! 落码契约 S-EV2-1/2/3——站 19 `CTerrainUberSplats`／站 21 `force_refresh_station21`／
//! GPU 栅格化 pass [`crate::render::splat_pass::SplatGpuPass`]**；零新 REA job）。
//!
//! # 证据契约
//!
//! **分派器 `FUN_6f76f060` 十七臂**（e0268 增补 A；S1 钉）——叠层相关臂的
//! case→(类号,子模式) 映射（**case 号≠类号**，勘误候选采纳）：case2=`(0,1)` 影回退
//! sub1（经 `FUN_6f737620(0,1,1)`）／case3=`(0,2)` 影回退 sub2 水上（经
//! `FUN_6f737620(0,1,2)`）／case9=`(1,0)` 选圈／case10=`(2,0)`／case11=`(3,0)`／
//! case14→`FUN_6f7378d0`（门 `[ctx+0x970]&0x4000`→`FUN_6f7276d0`→`FUN_6f7376b0([+0xb0])`
//! →`FUN_6f737400(4,0)` UberSplat）／case16=`(5,0)` 类 5。case1=`FUN_6f737620(1,0,0)`
//! 影投影（非回退带）。**case16（类 5）无帧层站**（S2 序无 16，由增补十五 §B 定谳：class 5
//! 专用于技能 AOE 目标指示圈 `[CWorldFrameWar3+0x300]`，仅由站 21 单槽站直绘）。
//!
//! **帧层发射序**（e0268 增补 B：`FUN_6f3681c0`→`FUN_6f363020` 22 层跳表；S2 钉）：
//! 全 21 站层号序 [`FRAME_STATION_ORDER`]；叠层七站＝
//! **19（UberSplat 类 4，门 `[ctx+0x970]&0x4000`）→3（影回退 sub1，门 `FUN_6f737620`：
//! `[ctx+0x970]&0x80 ∧ visible ∧ &0x100`）→8（类 2）→17（类 3，门 `[esi+0x324]≠0`）→
//! 4（影回退 sub2 水上，门同站 3）→7（选圈类 1）→21（单槽站 AOE 目标指示圈，门
//! `[esi+0x2fc]≠0` ∧ 槽号 `[esi+0x300]≠−1`）**。站间非叠层站（水 14／第二模型带 11 等）
//! 产品帧未建模＝登记（进帧时叠层带须分拆插站：8/17 站前移于 14 前、4/7 站后移于 11 后）。
//!
//! # 产品映射与 GPU 栅格化接入（SPLAT-W2..W5）
//!
//! 走查器（[`crate::render::terrain_cliff_fallback::walk`]）与 UberSplat 管理器推进
//! （[`crate::render::ubersplat_mgr::CTerrainUberSplats::advance`]）＝每帧更新期调用方侧；
//! 站 19 前置色刷＝[`crate::render::ubersplat_mgr::CTerrainUberSplats::station19_prepare`]
//! （渲染前纯写色零脏位）；站 21 强刷半边＝
//! [`crate::render::terrain_cliff_fallback::walk::force_refresh_station21`]（强制仅站 21）。
//! 本带只读 registry：
//!
//! - [`SplatFrame::emission`] 与 [`SplatFrame::submission`] 共享站序、门控与选槽清单；
//! - [`SplatFrame::gpu`] 为 `Some(SplatGpuInputs)` 时，`Frame3d` 将 `submission.draws` 全部
//!   送入 [`crate::render::splat_pass::SplatGpuPass`] 真正执行 wgpu 栅格化；为 `None` 时仅
//!   产出 CPU 提交面，零 GPU 开销。

use crate::render::splat_draw::{SplatColorInputs, SplatDraw, SplatDrawSkip, SplatSkipReason};
use crate::render::splat_pass::SplatGpuInputs;
use crate::render::terrain_cliff_fallback::{
    FallbackRegistry, CLASS_MARKER_2, CLASS_MARKER_3, CLASS_SELECTION_CIRCLE, CLASS_SHADOW,
    CLASS_UBERSPLAT,
};

/// 帧层 21 站层号序（e0268 增补 B；static S2 钉＝`FUN_6f3681c0` push imm8 序）。
pub const FRAME_STATION_ORDER: [u8; 21] = [
    0, 1, 13, 19, 9, 2, 3, 8, 17, 14, 5, 10, 12, 11, 4, 7, 6, 20, 15, 18, 21,
];

/// 分派器叠层臂 case→(类号,子模式)（e0268 增补 A；case14 的 UberSplat 站另列——
/// 其门链 `[ctx+0x970]&0x4000`→`FUN_6f7276d0`→`FUN_6f7376b0`→`FUN_6f737400(4,0)`，
/// static S14）。
pub const DISPATCH_FALLBACK_ARMS: [(u8, u32, u32); 6] = [
    (2, CLASS_SHADOW, 1),
    (3, CLASS_SHADOW, 2),
    (9, CLASS_SELECTION_CIRCLE, 0),
    (10, CLASS_MARKER_2, 0),
    (11, CLASS_MARKER_3, 0),
    (16, 5, 0),
];

/// 层 19（`0x13`）／case `0xe`／class 4（UberSplat；门 `[ctx+0x970]&0x4000`）。
pub const LAYER_UBERSPLAT_CLASS4: u8 = 19;
/// 层 3／case 2／class 0 submode 1（影回退非水上；`FUN_6f737620(0,1,1)`）。
pub const LAYER_SHADOW_FALLBACK_SUB1: u8 = 3;
/// 层 8／case `0xa`／class 2（地面指示／标记类 2）。
pub const LAYER_MARKER_CLASS2: u8 = 8;
/// 层 17（`0x11`）／case `0xb`／class 3（地面指示／标记类 3；门 `[esi+0x324]≠0`）。
pub const LAYER_MARKER_CLASS3: u8 = 17;
/// 层 4／case 3／class 0 submode 2（影回退水上；`FUN_6f737620(0,1,2)`）。
pub const LAYER_SHADOW_FALLBACK_SUB2_WATER: u8 = 4;
/// 层 7／case 9／class 1（选圈类 1；e0268 增补 B 层号序）。
pub const LAYER_SELECTION_CLASS1: u8 = 7;
/// 层 21（`0x15`）／case `0xd` 尾／单槽站（`FUN_6f76f190`→`FUN_6f7373d0`）。
pub const LAYER_SINGLE_SLOT: u8 = 21;

/// 叠层帧站（层号即 [`FRAME_STATION_ORDER`] 中的站；站名＝臂语义）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplatStation {
    /// 层 19＝case0xe：UberSplat 类 4（门 `[ctx+0x970]&0x4000`）。
    UberSplatClass4,
    /// 层 3＝case2：影回退 submode1（非水上；门 `FUN_6f737620`）。
    ShadowFallbackSub1,
    /// 层 8＝case0xa：类 2。
    MarkerClass2,
    /// 层 17＝case0xb：类 3（门 `[esi+0x324]≠0`）。
    MarkerClass3,
    /// 层 4＝case3：影回退 submode2（水上；门 `FUN_6f737620`）。
    ShadowFallbackSub2Water,
    /// 层 7＝case9：选圈类 1。
    SelectionClass1,
    /// 层 21＝case0xd 尾：单槽站（`FUN_6f76f190`→`FUN_6f7373d0`）。
    SingleSlot,
}

impl SplatStation {
    /// 叠层七站按 [`FRAME_STATION_ORDER`] 的固定发射序（19→3→8→17→4→7→21）。
    pub const ALL: [Self; 7] = [
        Self::UberSplatClass4,
        Self::ShadowFallbackSub1,
        Self::MarkerClass2,
        Self::MarkerClass3,
        Self::ShadowFallbackSub2Water,
        Self::SelectionClass1,
        Self::SingleSlot,
    ];

    /// 帧层号（e0268 增补 B `FUN_6f3681c0` push imm8 层号；static S2 序）。
    pub const fn layer(self) -> u8 {
        match self {
            Self::UberSplatClass4 => LAYER_UBERSPLAT_CLASS4,
            Self::ShadowFallbackSub1 => LAYER_SHADOW_FALLBACK_SUB1,
            Self::MarkerClass2 => LAYER_MARKER_CLASS2,
            Self::MarkerClass3 => LAYER_MARKER_CLASS3,
            Self::ShadowFallbackSub2Water => LAYER_SHADOW_FALLBACK_SUB2_WATER,
            Self::SelectionClass1 => LAYER_SELECTION_CLASS1,
            Self::SingleSlot => LAYER_SINGLE_SLOT,
        }
    }

    /// 分派器 `FUN_6f76f060` 臂号（e0268 增补 A／B；static S1/S2 钉）。
    pub const fn dispatch_case(self) -> u8 {
        match self {
            Self::UberSplatClass4 => 0x0e,
            Self::ShadowFallbackSub1 => 2,
            Self::MarkerClass2 => 0x0a,
            Self::MarkerClass3 => 0x0b,
            Self::ShadowFallbackSub2Water => 3,
            Self::SelectionClass1 => 9,
            Self::SingleSlot => 0x0d,
        }
    }

    /// 由帧层号反查叠层站；非叠层七站返回 `None`。
    pub const fn from_layer(layer: u8) -> Option<Self> {
        match layer {
            LAYER_UBERSPLAT_CLASS4 => Some(Self::UberSplatClass4),
            LAYER_SHADOW_FALLBACK_SUB1 => Some(Self::ShadowFallbackSub1),
            LAYER_MARKER_CLASS2 => Some(Self::MarkerClass2),
            LAYER_MARKER_CLASS3 => Some(Self::MarkerClass3),
            LAYER_SHADOW_FALLBACK_SUB2_WATER => Some(Self::ShadowFallbackSub2Water),
            LAYER_SELECTION_CLASS1 => Some(Self::SelectionClass1),
            LAYER_SINGLE_SLOT => Some(Self::SingleSlot),
            _ => None,
        }
    }
}

/// 帧 band 输入（只读 registry＋帧级门显式输入；门源字段见各槽注）。
pub struct SplatFrame<'a> {
    /// 0xa0 槽表（走查器已在帧前更新本帧可视位）。
    pub registry: &'a FallbackRegistry,
    /// `[0x6fbed448]≠0`（回退门第二析取项——装载旗；运行期值沿留，显式输入）。
    pub load_flag: bool,
    /// UberSplat 站门＝`[ctx+0x970]&0x4000`（ctor 0x7d91 位 14 上电置；static S14/I 节）。
    pub ubersplat_gate: bool,
    /// 影回退两站（层 3 sub1／层 4 sub2 水上）站门＝`FUN_6f737620(0,1,c)` 门：
    /// `([ctx+0x970]&0x80) ∧ visible_gate([ctx+0x970]) ∧ ([ctx+0x970]&0x100)`
    /// （ctor `0x7d91` 三位全置＝`true`；位 8 `0x100`＝`FLAG_FALLBACK`＝偏好 `unitshadows`，
    /// e0268 增补 A／e0300 增补十 E／增补十一 C）。
    pub shadow_fallback_gate: bool,
    /// 类 3 站门＝`[esi+0x324]≠0`（e0268 增补 B）。
    pub class3_enabled: bool,
    /// 单槽站槽号＝`[esi+0x300]`（≠−1 在场；`None`＝无）。
    pub single_slot: Option<usize>,
    /// 单槽站门＝`[esi+0x2fc]≠0`。
    pub single_slot_enabled: bool,
    /// 常量色支显式输入（`FUN_6f7261d0` 影支第二操作数 `[CTerrain+0x2fc] ShadowImageColor`，
    /// E-0300 增补十五 §D.1 正名；基准语料用 [`SplatColorInputs::LOCAL_MISCDATA`]）。
    pub colors: SplatColorInputs,
    /// GPU 栅格化输入（SPLAT-W5 解锁）：`Some` 触发 `Frame3d` 叠层 GPU 栅格化 pass；
    /// `None` 仅执行 CPU 提交数据化、不开 GPU pass。
    pub gpu: Option<SplatGpuInputs<'a>>,
}

/// 该帧该站的绘制集合（站序即发射序；槽序＝`iter_gate` 槽下标序＝引擎逐槽序）。
pub type StationEmission = Vec<(SplatStation, Vec<usize>)>;

impl SplatFrame<'_> {
    /// 按已证站序出全帧七站发射清单（含空站＝站运行而零槽绘；门关站整站跳过）。
    pub fn emission(&self) -> StationEmission {
        let mut out: StationEmission = Vec::new();
        let station =
            |gate: bool, class: u32, sub: u32, id: SplatStation, out: &mut StationEmission| {
                if !gate {
                    return;
                }
                let slots = self.registry.iter_gate(class, sub, self.load_flag);
                out.push((id, slots));
            };
        station(
            self.ubersplat_gate,
            CLASS_UBERSPLAT,
            0,
            SplatStation::UberSplatClass4,
            &mut out,
        );
        station(
            self.shadow_fallback_gate,
            CLASS_SHADOW,
            1,
            SplatStation::ShadowFallbackSub1,
            &mut out,
        );
        station(
            true,
            CLASS_MARKER_2,
            0,
            SplatStation::MarkerClass2,
            &mut out,
        );
        station(
            self.class3_enabled,
            CLASS_MARKER_3,
            0,
            SplatStation::MarkerClass3,
            &mut out,
        );
        station(
            self.shadow_fallback_gate,
            CLASS_SHADOW,
            2,
            SplatStation::ShadowFallbackSub2Water,
            &mut out,
        );
        station(
            true,
            CLASS_SELECTION_CIRCLE,
            0,
            SplatStation::SelectionClass1,
            &mut out,
        );
        if self.single_slot_enabled {
            if let Some(idx) = self.single_slot {
                out.push((SplatStation::SingleSlot, vec![idx]));
            }
        }
        out
    }
}

/// 本帧提交结果（全七站：19→3→8→17→4→7→21）：合法槽的逐槽提交＋跳过记录
/// （站间按 [`FRAME_STATION_ORDER`] 序，站内按槽下标升序＝引擎逐槽序）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SplatSubmission<'a> {
    /// 逐槽提交（按站发射序×槽下标升序）。
    pub draws: Vec<SplatDraw<'a>>,
    /// 跳过记录（合法性前置检失败或单槽越界/空槽；不静默造空提交）。
    pub skips: Vec<SplatDrawSkip>,
}

impl<'a> SplatFrame<'a> {
    /// 全帧叠层七站（19 UberSplat／3 影回退 sub1／8 类 2／17 类 3／4 影回退 sub2 水上／
    /// 7 选圈类 1／21 单槽站）提交清单：与 [`Self::emission`] 共享完全相同的站序、站级门与
    /// 选槽（前六站经 `iter_gate` 五门，站 21 单槽站按 `FUN_6f7373d0` 直取槽下标不过
    /// `iter_gate`）；逐槽经 [`SplatDraw::from_slot`] 装提交，不合法或越界落 [`SplatDrawSkip`]。
    ///
    /// - 站 19 前置 tick `FUN_6f7376b0([+0xb0])` 属调用方侧未闭深体（e0300 J 节④）；
    /// - 站 21 强刷半边 `FUN_6f740f10` 属调用方侧 `walk::force_refresh`，本带只做绘半边
    ///   `FUN_6f737310`；越界/空槽落 [`SplatSkipReason::Inactive`]（产品不镜像引擎直址 OOB）。
    pub fn submission(&self) -> SplatSubmission<'a> {
        let stations = self.emission();
        self.submission_from(&stations)
    }

    /// 由已计算的 [`Self::emission`] 站清单构造提交（避免帧入口重复扫描槽表，
    /// 并保证 `splat_stations` 与 `splat_draws`/`splat_skips` 同源一致）。
    pub(crate) fn submission_from(
        &self,
        stations: &[(SplatStation, Vec<usize>)],
    ) -> SplatSubmission<'a> {
        let mut out = SplatSubmission::default();
        for (station, slots) in stations {
            let layer = station.layer();
            for &idx in slots {
                match self.registry.slot(idx) {
                    Some(obj) => match SplatDraw::from_slot(layer, idx, obj, self.colors) {
                        Ok(draw) => out.draws.push(draw),
                        Err(reason) => out.skips.push(SplatDrawSkip {
                            layer,
                            slot: idx,
                            reason,
                        }),
                    },
                    None => out.skips.push(SplatDrawSkip {
                        layer,
                        slot: idx,
                        reason: SplatSkipReason::Inactive,
                    }),
                }
            }
        }
        out
    }
}
