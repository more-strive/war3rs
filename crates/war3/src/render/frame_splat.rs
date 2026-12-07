//! 0xa0 叠层帧带（E-0268 增补 A/B 消费·SPLAT-W2 窗；S1/S2 钉；零新 REA job）。
//!
//! # 证据契约
//!
//! **分派器 `FUN_6f76f060` 十七臂**（e0268 增补 A；S1 钉）——叠层相关臂的
//! case→(类号,子模式) 映射（**case 号≠类号**，勘误候选采纳）：case2=`(0,1)` 影回退
//! sub1／case3=`(0,2)` 影回退 sub2 水上／case9=`(1,0)` 选圈／case10=`(2,0)`／
//! case11=`(3,0)`／case14→`FUN_6f737400(4,0)` UberSplat（`FUN_6f7378d0` 门
//! `[ctx+0x970]&0x4000`）／case16=`(5,0)` 类 5。case1=`FUN_6f737620(1,0,0)` 影投影
//! （非回退带）。**case16（类 5）无帧层站**（S2 序无 16，如实不造位）。
//!
//! **帧层发射序**（e0268 增补 B：`FUN_6f3681c0`→`FUN_6f363020` 22 层跳表；S2 钉）：
//! 全 21 站层号序 [`FRAME_STATION_ORDER`]；叠层七站＝
//! **19（UberSplat 类 4，门 0x4000）→3（影回退 sub1）→8（类 2）→17（类 3，门
//! `[esi+0x324]≠0`）→4（影回退 sub2 水上）→7（选圈类 1）→21（单槽站，门
//! `[esi+0x2fc]≠0` ∧ 槽号 `[esi+0x300]≠−1`）**。站间非叠层站（水 14／第二模型带
//! 11／case5/4/6/8/case0xc 等）产品帧未建模＝登记（进帧时叠层带须分拆插站：
//! 8/17 站前移于 14 前、4/7 站后移于 11 后）。
//!
//! # 产品映射（SPLAT-W2 登记项）
//!
//! 走查器（[`crate::render::terrain_cliff_fallback::walk`]）＝帧前更新（引擎在每帧
//! 地形更新内、帧宿主 `FUN_6f3681c0` 之前）；本带只读 registry，按站序逐站
//! `iter_gate`（复用 `fallback_gate` 五门含 `f&4` 本帧可视位）出槽清单——槽清单
//! 即该帧该站的绘制集合（设备提交表示 [`crate::render::terrain_cliff_fallback::
//! fallback_calls`] 可独立再导出）。无 GPU 栅格化管线（带不入呈现＝cliff 域旧口径）。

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

/// 叠层帧站（层号即 [`FRAME_STATION_ORDER`] 中的站；站名＝臂语义）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplatStation {
    /// 层 19＝case0xe：UberSplat 类 4（门 `[ctx+0x970]&0x4000`）。
    UberSplatClass4,
    /// 层 3＝case2：影回退 submode1（非水上）。
    ShadowFallbackSub1,
    /// 层 8＝case0xa：类 2。
    MarkerClass2,
    /// 层 17＝case0xb：类 3（门 `[esi+0x324]≠0`）。
    MarkerClass3,
    /// 层 4＝case3：影回退 submode2（水上）。
    ShadowFallbackSub2Water,
    /// 层 7＝case9：选圈类 1。
    SelectionClass1,
    /// 层 21＝case0xd 尾：单槽站（`FUN_6f76f190`→`FUN_6f7373d0`）。
    SingleSlot,
}

/// 帧 band 输入（只读 registry＋帧级门显式输入；门源字段见各槽注）。
pub struct SplatFrame<'a> {
    /// 0xa0 槽表（走查器已在帧前更新本帧可视位）。
    pub registry: &'a FallbackRegistry,
    /// `[0x6fbed448]≠0`（回退门第二析取项——装载旗；运行期值沿留，显式输入）。
    pub load_flag: bool,
    /// UberSplat 站门＝`[ctx+0x970]&0x4000`（ctor 0x7d91 位 14 上电置；static S14/I 节）。
    pub ubersplat_gate: bool,
    /// 类 3 站门＝`[esi+0x324]≠0`（e0268 增补 B）。
    pub class3_enabled: bool,
    /// 单槽站槽号＝`[esi+0x300]`（≠−1 在场；`None`＝无）。
    pub single_slot: Option<usize>,
    /// 单槽站门＝`[esi+0x2fc]≠0`。
    pub single_slot_enabled: bool,
}

/// 该帧该站的绘制集合（站序即发射序；槽序＝`iter_gate` 槽下标序＝引擎逐槽序）。
pub type StationEmission = Vec<(SplatStation, Vec<usize>)>;

impl SplatFrame<'_> {
    /// 按已证站序出全帧发射清单（含空站＝站运行而零槽绘；门关站整站跳过）。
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
            true,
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
            true,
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
