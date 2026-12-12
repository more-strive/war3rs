//! 攻击允许门的其余四调用站宿主（E-0257 增补五消费，2026-11-24 R30）。
//!
//! 门体 FUN_6f68aa30（[`super::attack_exec::attack_gate`]）共六个调用站：槽选择体
//! FUN_6f479450（R29 已接线）与本模块四宿主——
//! - 第二选择体 [`context_slot_select`]（FUN_6f479620：掩码取上下文 `[ctx+4]`）；
//! - 快照体 [`attack_context_snapshot`]（FUN_6f685560：攻击上下文五域）；
//! - 复合查询体 [`attack_query`]（FUN_6f68abb0：早退域 0xa9/0xaa + 主路门）；
//! - 薄壳 [`snapshot_gate`]（FUN_6f68acb0：上下文→门）。
//!
//! raw=`evidence/raw/out-20261124043905-e0257m-atk-callsite-bodies-0x6z.json` #1/#2/#3、
//! `out-20261124044140-e0257n-atk-gate6-yzow.json` #2（asm 逐句转录）。oracle=解释器
//! 直接执行各 listing 的输出——任务档 `.zcode/plans/battle-r30-attack-gate-rest-20261124.md`
//! 契约 C3..C6。
//!
//! 红线：库内无体被调（6f03b720/vt+0xb8·0xec·0）以读数显式供给、按地址命名，
//! 不发明域语义。R33 增补六消费后收窄：两常量体 6f63a8d0/6f53b6f0=真算常量
//! （'item'/'AInv'）；6f46f440/6f52b590/6f02fbf0 已按 e0257q asm 转录
//! （[`super::attack_find_ability`]——查询体读数域仍显式）；6f1b9690=R31 按
//! e0257.md 注记六自查勘误① 中性命名转录 [`unit_ref_acquire_6f1b9690`]（R32
//! 已取 asm 复核与 R31 转录一致：`RET 0x4`/旧==新短路/DEC 支死码）。

use super::attack_exec::{
    attack_bits_assemble, attack_gate, mask_normalize, weapon_card_in_set, weapon_slot_valid,
    AttackBitsInputs, AttackGateInputs, AttackGateResult, WeaponSlotFace, WeaponSlotSelectOutcome,
    SLOT_SELECT_CODE_NO_EVAL, UNIT_CLASS_TYPE_ID,
};
use super::attack_find_ability::{FOURCC_AINV, FOURCC_ITEM};
use super::attack_gate_tail::{CGameStateAllianceTable, GateConsultSide};
use super::softfloat::soft_sub;

/// 第二选择体（掩码取上下文 `[param_1+4]`）。
pub const FN_CONTEXT_SLOT_SELECT: u32 = 0x6f47_9620;
/// 攻击上下文快照体。
pub const FN_ATTACK_CONTEXT_SNAPSHOT: u32 = 0x6f68_5560;
/// 攻击允许复合查询体。
pub const FN_ATTACK_QUERY: u32 = 0x6f68_abb0;
/// 快照→门薄壳。
pub const FN_SNAPSHOT_GATE: u32 = 0x6f68_acb0;
/// AGILE is-derived 判定（E-0197/E-0215/E-0239 定谳；快照体类型门；R33 转录=
/// [`super::attack_find_ability::is_derived_6f02fbf0`]）。
pub const FN_AGILE_IS_DERIVED: u32 = 0x6f02_fbf0;
/// 位置提供者展开（E-0250/E-0253 定谳；out[0]=x/out[1]=y；R33 注记：同族
/// FUN_6f669be0 内 `vt+0xe4`=附件高度查询槽——发布体坐标链）。
pub const FN_POSITION_EXPAND: u32 = 0x6f03_b720;
pub use super::attack_find_ability::{
    FN_FIND_ABILITY, FN_FOURCC_AINV, FN_FOURCC_ITEM, FN_RECORD_CONTAINS,
};
/// 类型校验的单位引用获取体（仅伪码在库无 asm——e0257.md 注记六自查勘误①；
/// ECX=出参槽、栈参 unit。R31 中性命名转录 [`unit_ref_acquire_6f1b9690`]）。
pub const FN_UNIT_REF_ACQUIRE: u32 = 0x6f1b_9690;

/// 宿主向门传递的实参：ECX/EDX + 四栈参（被调侧 param_1..4）+ 门对 param_2 对象的
/// `[+0x60]&1` 读数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostGateCall {
    /// ECX=掩码。
    pub mask: u32,
    /// EDX=旗。
    pub flags: u32,
    pub p1: i32,
    pub p2: u32,
    pub p3: u32,
    pub p4: u32,
    /// `*(byte *)(param_2 + 0x60) & 1`（门体首句读数；param_2==0 时不读=假）。
    pub p2_byte_60_bit0: bool,
}

impl HostGateCall {
    /// 该调用的门体入参：走查体 FUN_6f470a60 返值与咨询体侧输入由宿主供给。
    pub fn gate_inputs(&self, walk: i32, consult: GateConsultSide) -> AttackGateInputs {
        AttackGateInputs {
            mask: self.mask,
            flags: self.flags,
            p1: self.p1,
            p2: self.p2,
            p3: self.p3,
            p4: self.p4,
            p2_byte_60_bit0: self.p2_byte_60_bit0,
            r_470a60: walk,
            consult,
        }
    }
}

/// 咨询体两联盟检查侧输入（ECX=`CGameState*` `0x6fbe4238`；`check_a`=`ALLIANCE_PASSIVE (0)`、
/// `check_b`=`ALLIANCE_SHARED_SPELLS (4)`，可经 [`ConsultChecks::from_alliance_table`] 绑定）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ConsultChecks {
    pub singleton: u32,
    pub check_a: i32,
    pub check_b: i32,
}

impl ConsultChecks {
    /// 绑定 `CGameState` 联盟表计算 `ALLIANCE_PASSIVE` / `ALLIANCE_SHARED_SPELLS`。
    pub fn from_alliance_table(
        singleton: u32,
        table: &CGameStateAllianceTable,
        slot_a: u32,
        slot_b: u32,
    ) -> Self {
        Self {
            singleton,
            check_a: table.check_alliance_passive_6f1c4fe0(slot_a, slot_b),
            check_b: table.check_alliance_shared_spells_6f1ccfd0(slot_a, slot_b),
        }
    }

    /// 并入门体咨询侧输入（`p3_vt_ec`=门 param_3 对象的 `vt+0xec()` 返值）。
    fn side(&self, p3_vt_ec: u32) -> GateConsultSide {
        GateConsultSide {
            p3_vt_ec,
            singleton: self.singleton,
            check_a: self.check_a,
            check_b: self.check_b,
        }
    }
}

// ===== 第二选择体 FUN_6f479620 =====

/// 第二选择体的门调用站。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextGateSite {
    /// 逐槽评估臂（`0x6f4796de`）。
    SlotEval { slot: u32 },
    /// 槽尽复查臂（评估计数>1 时再调一次，`0x6f479739`）。
    Final,
}

/// 第二选择体的一次门调用实参（栈参恒 `(-1,0,0,-1)`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContextGateCall {
    pub site: ContextGateSite,
    /// ECX=`[param_1+4]`（`0x6f47965c` 取、`[EBP-0xc]` 驻留，全程恒定）。
    pub mask: u32,
    /// EDX：逐槽站=武器卡 `[this+0x218+slot*4]`（`0x6f4796c9`）；复查站=`[EBP-4]`
    /// 归一化 OR 累积（`0x6f47972b`）。
    pub flags: u32,
}

impl ContextGateCall {
    /// 两站的门栈参恒 `(-1,0,0,-1)`（`0x6f4796d6..0x6f4796dc`、`0x6f479731..0x6f479737`）
    /// ⇒ 门内咨询体（p1==-1）与走查体（p2==0）不被咨询，门尾两体中只有 ④臂体
    /// FUN_6f690dd0 可能被调。
    pub const STACK: (i32, u32, u32, u32) = (-1, 0, 0, 0xffff_ffff);
}

/// 第二选择体可观察调用序。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextSlotOp {
    /// 武器槽有效体 FUN_6f47c060(slot)（`0x6f479673`）。
    SlotValid { slot: u32, valid: bool },
    /// 归一化体 FUN_6f68c7b0（ECX=武器卡；`0x6f4796c4`）——返值 OR 入 `[EBP-4]`
    /// （`0x6f4796d3`）。
    Normalize { card: u32, value: u32 },
    /// 瀑布门 FUN_6f68aa30。
    Gate { call: ContextGateCall, code: i32 },
}

/// 第二选择体报告。
#[derive(Debug, Clone, PartialEq)]
pub struct ContextSlotSelectReport {
    /// 返回值+`*param_2`（0xffffffff=未选中）；`evaluated`=`[EBP+8]` 评估计数。
    pub outcome: WeaponSlotSelectOutcome,
    pub ops: Vec<ContextSlotOp>,
}

/// 第二选择体输入（FUN_6f479620；ECX=能力对象、param_1=上下文记录、param_2=出参槽）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContextSlotSelectInputs {
    pub ability_flags_20: u32,
    pub count_224: i32,
    pub count_228: i32,
    pub count_22c: i32,
    /// 两武器槽（下标=槽号）。本体不读 `field_f4`（无自目标双旗）。
    pub slots: [WeaponSlotFace; 2],
    /// 走查体 FUN_6f044150 首元素非空（掩码对 `+0x2c0&+0x2bc≠-1` 时才调，`0x6f479639`；
    /// 与 FUN_6f479450 同形）。
    pub walker_first_nonnull: bool,
    /// `[param_1+4]` 预组装掩码（`0x6f47965c`；FUN_6f685560 快照体的 `out+4` 产出域）。
    pub ctx_mask: u32,
}

/// 第二选择体（FUN_6f479620；thiscall+2 栈参 `RET 0x8`——raw e0257m #1 asm 逐句
/// 转录，门体按 [`attack_gate`] 真接线）。
///
/// 与 FUN_6f479450 同构但**无位组装调用、无 TFT 自目标双旗**：掩码直取 `[param_1+4]`；
/// 槽循环（有效体→走查阶梯→卡跳过集→计数++→`n(卡)` OR 累积→门）同序；门=0 即
/// `{slot,0}` 选中；门≠0 → 携带码=min(携带码,门码)（有符号）；槽尽：评估数==1→
/// 携码；==0→0xdd；否则复查门(ECX=掩码, EDX=OR 累积)≠0 则覆写。
pub fn context_slot_select(inputs: ContextSlotSelectInputs) -> ContextSlotSelectReport {
    context_slot_select_with(inputs, |call| {
        let (p1, p2, p3, p4) = ContextGateCall::STACK;
        attack_gate(
            &HostGateCall {
                mask: call.mask,
                flags: call.flags,
                p1,
                p2,
                p3,
                p4,
                p2_byte_60_bit0: false,
            }
            .gate_inputs(0, GateConsultSide::default()),
        )
        .code
    })
}

/// 第二选择体（门体可注入形）：`gate` 按 [`ContextGateCall`] 实参供给门返码——生产
/// 路径由 [`context_slot_select`] 接 [`attack_gate`]；场景测试可脚本化门码流。
pub fn context_slot_select_with(
    inputs: ContextSlotSelectInputs,
    mut gate: impl FnMut(ContextGateCall) -> i32,
) -> ContextSlotSelectReport {
    let mut ops = Vec::new();
    // 0x6f47964f..0x6f479664：掩码=[param_1+4]（[EBP-0xc]）；评估计数=0（[EBP+8]，
    // 复用 param_1 槽）；OR 累积=0（[EBP-4]）；携带码=0xdd（EBX）。
    let mask = inputs.ctx_mask;
    let mut evaluated: i32 = 0;
    let mut or_accum: u32 = 0;
    let mut carried: i32 = SLOT_SELECT_CODE_NO_EVAL;
    let mut slot: u32 = 0;
    loop {
        let face = &inputs.slots[slot as usize];
        let valid = weapon_slot_valid(
            slot as i32,
            inputs.ability_flags_20,
            inputs.count_224,
            inputs.count_228,
            inputs.count_22c,
            face,
        );
        ops.push(ContextSlotOp::SlotValid { slot, valid });
        // 卡跳过阶梯 0x6f47967c..0x6f4796bf。
        let mut evaluate = false;
        if valid {
            if !inputs.walker_first_nonnull {
                evaluate = true;
            } else if (face.weapon_type as u32).wrapping_sub(2) < 7 {
                evaluate = !weapon_card_in_set(face.card);
            }
        }
        if evaluate && face.card != 1 {
            evaluated = evaluated.wrapping_add(1);
            let value = mask_normalize(face.card);
            or_accum |= value;
            ops.push(ContextSlotOp::Normalize {
                card: face.card,
                value,
            });
            let call = ContextGateCall {
                site: ContextGateSite::SlotEval { slot },
                mask,
                flags: face.card,
            };
            let code = gate(call);
            ops.push(ContextSlotOp::Gate { call, code });
            if code == 0 {
                // 0x6f47971b：`*param_2=slot`、返 0。
                return ContextSlotSelectReport {
                    outcome: WeaponSlotSelectOutcome::Selected { slot },
                    ops,
                };
            }
            // `CMP EBX,EAX; CMOVL EAX,EBX`（0x6f4796e7..0x6f4796ec）=有符号 min。
            carried = carried.min(code);
        }
        slot += 1;
        if slot > 1 {
            break;
        }
    }
    // 槽尽 0x6f4796f8..0x6f47974b：`*param_2=-1`（由 outcome 表达）。
    if evaluated != 0 {
        if evaluated == 1 {
            // 0x6f479704..0x6f479707。
            return ContextSlotSelectReport {
                outcome: WeaponSlotSelectOutcome::Failed {
                    code: carried,
                    evaluated,
                },
                ops,
            };
        }
        // 复查门 0x6f47972b..0x6f479740：ECX=掩码、EDX=OR 累积；`CMOVNZ EBX,EAX`。
        let call = ContextGateCall {
            site: ContextGateSite::Final,
            mask,
            flags: or_accum,
        };
        let code = gate(call);
        ops.push(ContextSlotOp::Gate { call, code });
        if code != 0 {
            carried = code;
        }
    }
    ContextSlotSelectReport {
        outcome: WeaponSlotSelectOutcome::Failed {
            code: carried,
            evaluated,
        },
        ops,
    }
}

// ===== 快照体 FUN_6f685560 =====

/// 攻击上下文（FUN_6f685560 的 out 结构：`+0..+0x14` 五域）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AttackContextSnapshot {
    /// `+0x00 = [unit+0x30]`（fourCC 类标签；`+0x33` 即其首字母——位组装读）。
    pub unit_30: u32,
    /// `+0x04 = FUN_6f691240(unit)`（位组装掩码；第二选择体/薄壳的掩码源）。
    pub mask: u32,
    /// `+0x08 = is-derived ? [unit+0x248] : 0`。
    pub bits_248: u32,
    /// `+0x0c = unit->vt+0xec()`（效果面；薄壳的门 param_1 源）。
    pub effect_face: u32,
    /// `+0x10/+0x14 = FUN_6f03b720 写出的两分量`。
    pub pos: [u32; 2],
}

/// 快照体输入。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SnapshotInputs {
    /// 位串域读面（`vt+0x1c()` 返值=`obj_type_id`；`class_bits_248` 即 `[unit+0x248]`）。
    pub bits: AttackBitsInputs,
    /// `[unit+0x30]`。
    pub unit_30: u32,
    /// `unit->vt+0xec()` 返值。
    pub effect_face: u32,
    /// `[unit+4]` 引用计数（INC 前）。
    pub refcount: u32,
    /// `FUN_6f02fbf0(unit->vt+0x1c(), 0x2b773375)` 返值≠0。
    pub is_derived: bool,
    /// `unit->vt+0xb8(&v)` 返值（位置提供者）。
    pub pos_provider: u32,
    /// `FUN_6f03b720(提供者, &v)` 写出的两分量。
    pub pos: [u32; 2],
}

/// 快照体可观察调用序。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SnapshotOp {
    /// `unit->vt+0xb8(&v)`（`0x6f685595`）→位置提供者。
    PosProvider,
    /// `FUN_6f03b720(提供者, &v)`（`0x6f68559d`）。
    PosExpand,
    /// `unit->vt+0xec()`（`0x6f6855ab`）。
    EffectFace,
    /// `FUN_6f691240(unit)`（`0x6f6855b6`）——体内先读一次 `vt+0x1c()`。
    BitsAssembled { mask: u32 },
    /// 类型门读 `unit->vt+0x1c()`（`0x6f6855de`）。
    TypeRead,
    /// `FUN_6f02fbf0(类型, 0x2b773375)`（`0x6f6855e5`）。
    IsDerived,
    /// `INC [unit+4]`（`0x6f6855f3`；仅 is-derived）。
    RefInc,
    /// `DEC [unit+4]`（`0x6f685612`；仅 is-derived）。
    RefDec,
    /// 归零释放 `unit->vt[0]()`（`0x6f68561b`）。
    Release,
}

/// 快照体报告。
#[derive(Debug, Clone, PartialEq)]
pub struct SnapshotReport {
    pub out: AttackContextSnapshot,
    /// `[unit+4]` 终值。
    pub refcount: u32,
    pub ops: Vec<SnapshotOp>,
}

/// 攻击上下文快照体（FUN_6f685560；`ECX=out`、`param_1=unit`，`RET 0x4`；返回
/// `EAX=out`——raw e0257m #3 asm 逐句转录；SEH 帧登记/注销非语义，不建模）。
///
/// 序：`vt+0xb8(&v)`→`6f03b720(提供者,&v)`→写 `out+0=[unit+0x30]`→`out+0xc=
/// vt+0xec()`→`out+4=FUN_6f691240(unit)`→`out+0x10/+0x14=v`→类型门
/// `6f02fbf0(vt+0x1c(), FUN_6f667470())`：过则 `INC [unit+4]`、`out+8=[unit+0x248]`，
/// 否则 `out+8=0`→过则 `DEC [unit+4]`，归零调 `unit->vt[0]()`。
pub fn attack_context_snapshot(i: &SnapshotInputs) -> SnapshotReport {
    let mut ops = Vec::new();
    let mut rc = i.refcount;
    ops.push(SnapshotOp::PosProvider);
    ops.push(SnapshotOp::PosExpand);
    let mut out = AttackContextSnapshot {
        // 0x6f6855a2..0x6f6855a7。
        unit_30: i.unit_30,
        ..AttackContextSnapshot::default()
    };
    // 0x6f6855ab..0x6f6855b3。
    out.effect_face = i.effect_face;
    ops.push(SnapshotOp::EffectFace);
    // 0x6f6855b6..0x6f6855bb。
    out.mask = attack_bits_assemble(&i.bits);
    ops.push(SnapshotOp::BitsAssembled { mask: out.mask });
    // 0x6f6855c0..0x6f6855c9。
    out.pos = i.pos;
    // 0x6f6855d2..0x6f6855e5。
    ops.push(SnapshotOp::TypeRead);
    ops.push(SnapshotOp::IsDerived);
    if i.is_derived {
        // 0x6f6855ee..0x6f6855f3。
        rc = rc.wrapping_add(1);
        ops.push(SnapshotOp::RefInc);
        // 0x6f685601。
        out.bits_248 = i.bits.class_bits_248;
    } else {
        // 0x6f685609。
        out.bits_248 = 0;
    }
    // 0x6f68560b：`out+8` 写。
    if i.is_derived {
        // 0x6f685612..0x6f68561b。
        rc = rc.wrapping_sub(1);
        ops.push(SnapshotOp::RefDec);
        if rc == 0 {
            ops.push(SnapshotOp::Release);
        }
    }
    SnapshotReport {
        out,
        refcount: rc,
        ops,
    }
}

// ===== 复合查询体 FUN_6f68abb0 =====

/// 类型校验的单位引用获取体输入（FUN_6f1b9690——仅伪码在库：
/// `out-…-parallel-ev-damage-20261116_c-apply-rslz.json` #0 items[7]；
/// ECX=出参槽、栈参 unit）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitRefAcquireInputs {
    /// 栈参 unit（0=null）。
    pub unit: u32,
    /// `FUN_6f02fbf0(unit->vt+0x1c(), FUN_6f667470())` 返值≠0（两体不在库=
    /// 读数显式；快照体同门 asm 直读类型常量=0x2b773375=`UNIT_CLASS_TYPE_ID`）。
    pub is_cunit: bool,
    /// `unit[+4]` 引用计数（INC 前；命中时 +1）。
    pub refcount: u32,
}

/// 类型校验的单位引用获取体报告。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitRefAcquireReport {
    /// `*out` 新值（命中=unit，否则 0——伪码首句即清 0）。
    pub out: u32,
    /// `unit[+4]` 终值。
    pub refcount: u32,
}

/// FUN_6f1b9690 转录（伪码）：`*out=0`；`unit≠0 ∧ is-derived` → `unit[+4]+=1`、
/// `*out=unit`。〔伪码另有置换式旧值释放支（`*out≠` 新值时旧对象引用减一、归零
/// `vt[0]()`）——在首句「`*out=0`」下旧值恒 0、该支不可达=死码，不建模；asm 归
/// 取证班后如需再勘。〕
pub fn unit_ref_acquire_6f1b9690(i: &UnitRefAcquireInputs) -> UnitRefAcquireReport {
    if i.unit != 0 && i.is_cunit {
        return UnitRefAcquireReport {
            out: i.unit,
            refcount: i.refcount.wrapping_add(1),
        };
    }
    UnitRefAcquireReport {
        out: 0,
        refcount: i.refcount,
    }
}

/// 复合查询体输入。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttackQueryInputs {
    /// 自身对象句柄（ECX；单位类时作门 param_2；亦为 6f1b9690 的栈参 unit）。
    pub unit: u32,
    /// 位串域读面（`vt+0x1c()` 返值=`obj_type_id`）。
    pub bits: AttackBitsInputs,
    /// `[unit+0x20] & 1`（`0x6f68abd6`）。
    pub unit_20_bit0: bool,
    /// `unit->vt+0xec()` 返值（`0x6f68ac7b`；类型为单位类时作门 param_1）。
    pub effect_face: u32,
    /// `*(byte *)(unit + 0x60) & 1`（门体首句读数；门 param_2=unit）。
    pub unit_60_bit0: bool,
    /// EDX 旗（透传给门）。
    pub flags: u32,
    /// param_1（0=null；门 param_3）。
    pub p1: u32,
    /// `(param_1 + 0x20) & 1`（`0x6f68abe9`）。
    pub p1_20_bit0: bool,
    /// `param_1->vt+0xec()` 返值（咨询体经门 param_3 读，`0x6f68a691`）。
    pub p1_effect_face: u32,
    /// param_2（门 param_4）。
    pub p2: u32,
    /// `FUN_6f46f440(param_1, 'AInv')` 返值（0=null；R33 转录=
    /// [`super::attack_find_ability::find_ability_6f46f440`]，本站读数维持显式）。
    pub find_ability: u32,
    /// `FUN_6f52b590(记录, unit)` 返值（R33 转录=
    /// [`super::attack_find_ability::record_contains_6f52b590`]，读数维持显式）。
    pub record_contains: i32,
    /// `FUN_6f1b9690` 的 is-derived 判定读数（unit 是否 CUnit——早退域内
    /// `*out=unit` 的条件）。
    pub unit_is_cunit: bool,
    /// 查询体自身 unit 的 `[+0x5c] & 0x10` 读数（`0x6f68ac32`；6f1b9690 写出
    /// 的 unit 引用非空时消费）。
    pub unit_5c_bit4: bool,
    /// unit `[+4]` 引用计数（6f1b9690 INC 前；早退域尾部 DEC、归零释放）。
    pub unit_refcount: u32,
    /// 走查体 FUN_6f470a60(ECX=门 param_2) 返值（0xcd 臂）。
    pub walk: i32,
    /// 咨询体两检查侧输入。
    pub checks: ConsultChecks,
}

/// 复合查询体可观察调用序。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttackQueryOp {
    /// `unit->vt+0x1c()`（`0x6f68abc2`）。
    TypeRead,
    /// `FUN_6f63a8d0()`（`0x6f68abdc`）——常量体真算返 fourCC 'item'（R33）。
    FourccItem { value: u32 },
    /// `FUN_6f1b9690(&槽, unit)`（`0x6f68ac26`）→写出的 unit 引用
    /// （类型校验通过=*out=unit 且 `[+4]+=1`，否则 0）。
    UnitRefAcquire { obj: u32 },
    /// unit 引用 `DEC [obj+4]`（`0x6f68ac46`）。
    UnitRefDec,
    /// unit 引用归零释放 `obj->vt[0]()`（`0x6f68ac4d`）。
    UnitRefRelease,
    /// `FUN_6f53b6f0(0,0,1,1)`（`0x6f68abf7`）——常量体真算返 fourCC 'AInv'（R33）。
    FourccAinv { value: u32 },
    /// `FUN_6f46f440(param_1, 'AInv')`（`0x6f68abff`）——FindAbility（非 GetOrAdd，
    /// R33 勘正；读数显式）。
    FindAbility { value: u32 },
    /// `FUN_6f52b590(记录, unit)`（`0x6f68ac0b`）——容器是否含 item（读数显式）。
    RecordContains { value: i32 },
    /// `FUN_6f691240(unit)`（`0x6f68ac5c`）。
    BitsAssembled { mask: u32 },
    /// `unit->vt+0xec()`（`0x6f68ac7b`；仅单位类）。
    EffectFace,
    /// 门（`0x6f68ac94`）。
    Gate {
        call: HostGateCall,
        result: AttackGateResult,
    },
}

/// 复合查询体报告。
#[derive(Debug, Clone, PartialEq)]
pub struct AttackQueryReport {
    /// 返回值：门返码，或早退域 0xa9/0xaa（域语义未证——不发明）。
    pub code: i32,
    /// 查询体自身 unit 的 `[+4]` 终值（未走早退域或引用空=0）。
    pub unit_refcount: u32,
    pub ops: Vec<AttackQueryOp>,
}

/// 攻击允许复合查询体（FUN_6f68abb0；`ECX=unit`、`EDX=旗`、2 栈参，`RET 0x8`——
/// raw e0257m #2 asm 逐句转录；R31 按 e0257.md 注记六自查勘误① 改 6f1b9690
/// 命名与输入面；R33 两常量体真算+FindAbility/容器包含勘正命名——行为序不变）。
///
/// 早退域 = `(旗 & 0x800)==0 ∧ [unit+0x20]&1`：`类型 != 'item'`（`FUN_6f63a8d0()`
/// =常量体真算）∨ `param_1==0` ∨ `(param_1+0x20)&1` → 6f1b9690 获取查询体自身的
/// unit 引用（是 CUnit 才写出参并加引用），随后该 unit 引用被读 `[+0x5c]&0x10`、
/// 引用减一、归零 `vt[0]()` 释放（返 0xa9/0xaa）；否则 `6f53b6f0(0,0,1,1)`=常量体
/// 真算 'AInv' →`6f46f440(param_1, 'AInv')`（FindAbility——找目标的物品栏能力）：
/// 空→0xaa；`6f52b590(记录, unit)`（容器是否含 item）==0→0xaa；≠0→主路。
/// （R32 增补六 D.8 判读候选：0xaa=AInv 找不到或 item 不在栏；0xa9=p1 空/
/// `[p1+0x20]&1`/类型非 'item'——0xa9/0xaa 码级语义未证，行为面维持 asm 转录。）
/// （E-0340EV2 ④ 消费链负观察闭合：产出码∈白名单 {0,0x96,0xa2,0xa9,0xaa,0x36}
/// 经归一体 FUN_6f4e69f0 直通、其余→0x73 兜底〔cmp eax,0xa9@0x6f4e6a0d/
/// cmp eax,0xaa@0x6f4e6a14 同宿主；零 E8 caller＝虚槽进入/未挂接沿留〕；
/// 三 caller 全静默消费＝FUN_6f3d80b0 前置门 abort／FUN_6f419eb0→
/// FUN_6f41d400 选择槽遍历剔除〔非文案路〕／FUN_6f3dfda0 薄壳族；
/// 'Not enough' 全档零命中＝码→文案静态表未取得〔UNPROVEN 沿留；可见反馈
/// 候选＝命令卡闪烁/音效〕——判读标签维持注释级，行为面＝R30 asm 转录
/// 不变〔W3〕。）
/// 主路：`mask=FUN_6f691240(unit)`；单位类 → 门
/// `(mask, 旗, p1=vt+0xec(), p2=unit, p3=param_1, p4=param_2)`，否则
/// `(mask, 旗, -1, 0, param_1, param_2)`；门返值即返。
pub fn attack_query(i: &AttackQueryInputs) -> AttackQueryReport {
    let mut ops = Vec::new();
    // 0x6f68abc0..0x6f68abc5。
    ops.push(AttackQueryOp::TypeRead);
    // 0x6f68abc5..0x6f68abda：早退域。
    if i.flags & 0x800 == 0 && i.unit_20_bit0 {
        // 0x6f68abdc..0x6f68abed：FUN_6f63a8d0()=常量体真算 fourCC 'item'。
        ops.push(AttackQueryOp::FourccItem { value: FOURCC_ITEM });
        let early_path = i.bits.obj_type_id != FOURCC_ITEM || i.p1 == 0 || i.p1_20_bit0;
        if early_path {
            // 0x6f68ac22..0x6f68ac26：6f1b9690(&槽, unit)——类型校验的单位引用获取。
            let acquired = unit_ref_acquire_6f1b9690(&UnitRefAcquireInputs {
                unit: i.unit,
                is_cunit: i.unit_is_cunit,
                refcount: i.unit_refcount,
            });
            let obj = acquired.out;
            ops.push(AttackQueryOp::UnitRefAcquire { obj });
            let mut code = 0xaa;
            // 0x6f68ac2b..0x6f68ac3b：unit 引用非空时读 `[+0x5c]&0x10`。
            if obj != 0 && i.unit_5c_bit4 {
                code = 0xa9;
            }
            // 0x6f68ac42..0x6f68ac4d：引用减一、归零释放。
            let rc = if obj != 0 {
                let rc = acquired.refcount.wrapping_sub(1);
                ops.push(AttackQueryOp::UnitRefDec);
                if rc == 0 {
                    ops.push(AttackQueryOp::UnitRefRelease);
                }
                rc
            } else {
                0
            };
            return AttackQueryReport {
                code,
                unit_refcount: rc,
                ops,
            };
        }
        // 0x6f68abef..0x6f68ac12：FUN_6f53b6f0(0,0,1,1)=常量体真算 fourCC 'AInv'。
        ops.push(AttackQueryOp::FourccAinv { value: FOURCC_AINV });
        ops.push(AttackQueryOp::FindAbility {
            value: i.find_ability,
        });
        let mut go_main = false;
        if i.find_ability != 0 {
            ops.push(AttackQueryOp::RecordContains {
                value: i.record_contains,
            });
            go_main = i.record_contains != 0;
        }
        if !go_main {
            // 0x6f68ac14..0x6f68ac1f。
            return AttackQueryReport {
                code: 0xaa,
                unit_refcount: 0,
                ops,
            };
        }
    }
    // 主路 0x6f68ac5a..0x6f68ac9f。
    let mask = attack_bits_assemble(&i.bits);
    ops.push(AttackQueryOp::BitsAssembled { mask });
    let is_unit = i.bits.obj_type_id == UNIT_CLASS_TYPE_ID;
    let p1 = if is_unit {
        // 0x6f68ac74..0x6f68ac7b：`[EBP+8]=ESI`（自身句柄，门 param_2）、`EDX=vt+0xec()`。
        ops.push(AttackQueryOp::EffectFace);
        i.effect_face as i32
    } else {
        // 0x6f68ac83：`OR EAX,-1`。
        -1
    };
    let p2 = if is_unit { i.unit } else { 0 };
    let call = HostGateCall {
        mask,
        flags: i.flags,
        p1,
        p2,
        p3: i.p1,
        p4: i.p2,
        p2_byte_60_bit0: i.unit_60_bit0,
    };
    let consult = i.checks.side(i.p1_effect_face);
    let result = attack_gate(&call.gate_inputs(i.walk, consult));
    let code = result.code;
    ops.push(AttackQueryOp::Gate { call, result });
    AttackQueryReport {
        code,
        unit_refcount: 0,
        ops,
    }
}

// ===== 薄壳 FUN_6f68acb0 =====

/// 薄壳输入。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SnapshotGateInputs {
    /// `[ctx+4]`（快照 `out+4`=位组装掩码）。
    pub ctx_mask: u32,
    /// `[ctx+0xc]`（快照 `out+0xc`=效果面）。
    pub ctx_face: u32,
    /// EDX 旗（原样透传给门）。
    pub flags: u32,
    pub p1: u32,
    pub p2: u32,
    /// `param_1->vt+0xec()` 返值（咨询体经门 param_3 读）。
    pub p1_effect_face: u32,
    pub checks: ConsultChecks,
}

/// 薄壳报告。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SnapshotGateReport {
    pub code: i32,
    /// 门 param_1 是否取 `[ctx+0xc]`（否则 -1）。
    pub p1_is_face: bool,
    pub call: HostGateCall,
    pub result: AttackGateResult,
}

/// 快照→门薄壳（FUN_6f68acb0；`ECX=ctx`、`EDX=旗`、2 栈参，`RET 0x8`——raw e0257n #2
/// asm 逐句转录）：`[ctx+4] 低字节 & 0x1e ≠ 0` → 门 param_1=`[ctx+0xc]`，否则 -1；
/// 门 `(ECX=[ctx+4], EDX=透传, p1, p2=0, p3=param_1, p4=param_2)`。门 param_2 恒 0
/// （`0x6f68acc8 PUSH 0x0`）⇒ 走查体不被咨询。
pub fn snapshot_gate(i: &SnapshotGateInputs) -> SnapshotGateReport {
    // 0x6f68acb3..0x6f68acbc：`OR EAX,-1`；`TEST byte ptr [ECX+4], 0x1e`。
    let p1_is_face = i.ctx_mask as u8 & 0x1e != 0;
    let p1 = if p1_is_face { i.ctx_face as i32 } else { -1 };
    // 0x6f68acbf..0x6f68accb。
    let call = HostGateCall {
        mask: i.ctx_mask,
        flags: i.flags,
        p1,
        p2: 0,
        p3: i.p1,
        p4: i.p2,
        p2_byte_60_bit0: false,
    };
    let consult = i.checks.side(i.p1_effect_face);
    let result = attack_gate(&call.gate_inputs(0, consult));
    SnapshotGateReport {
        code: result.code,
        p1_is_face,
        call,
        result,
    }
}

// ===== E-0257 增补七 A7-3：四宿主勘正三、MiscData 键与 Execute 八臂 6+6 域覆写 =====

/// 增补七沿留⑤勘正三：`0x6f654a10`（调 `0x6f68abb0`）与 `0x6f654a30`（调 `0x6f68acb0`）
/// 由 `0x6f654a25` 处 `0xcc (int3)` 分隔，是两个独立函数。
pub const FN_HOST_CALLER_6F654A10: u32 = 0x6f65_4a10;
pub const FN_HOST_CALLER_6F654A30: u32 = 0x6f65_4a30;
pub const VA_INT3_SEPARATOR_6F654A25: u32 = 0x6f65_4a25;

/// 四宿主上层直接调用站计数（总计 29 处，全表见 `e0257-e0258-attack-gather-static.txt` §A4）。
pub const FOUR_HOSTS_CALLER_COUNTS: [(u32, usize); 4] = [
    (FN_ATTACK_QUERY, 17),
    (FN_CONTEXT_SLOT_SELECT, 3),
    (FN_ATTACK_CONTEXT_SNAPSHOT, 8),
    (FN_SNAPSHOT_GATE, 1),
];

/// `FUN_6f02a380`（TLS 槽 `0x0d` MiscData + 地图覆盖）攻击/采集域实读键名（E-0257 增补七 §四）。
pub mod misc_data_keys {
    pub const FN_MISC_DATA_READ_INT: u32 = 0x6f02_a380;
    pub const SECTION_MISC: &str = "Misc";
    pub const SECTION_MISC_VA: u32 = 0x6f95_1b14;
    /// 攻击魔免抗性门（`section="Misc"`, `key="MagicImmunesResistDamage"`）。
    pub const KEY_MAGIC_IMMUNES_RESIST_DAMAGE: &str = "MagicImmunesResistDamage";
    pub const KEY_MAGIC_IMMUNES_RESIST_DAMAGE_VA: u32 = 0x6f9e_9fe4;
    /// 弹射多次命中门（`section="Misc"`, `key="AllowMultiBounce"`）。
    pub const KEY_ALLOW_MULTI_BOUNCE: &str = "AllowMultiBounce";
    pub const KEY_ALLOW_MULTI_BOUNCE_VA: u32 = 0x6fa5_07ac;
    /// 金矿低矿告警门（对接 E-0258，`section="Misc"`, `key="LowGoldAmount"`）。
    pub const KEY_LOW_GOLD_AMOUNT: &str = "LowGoldAmount";
    pub const KEY_LOW_GOLD_AMOUNT_VA: u32 = 0x6f99_e2cc;
}

/// `FUN_6f02a380` 攻击/采集 MiscData 配置承载（显式注入地图覆盖后的整数值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttackMiscData {
    /// `"Misc" / "MagicImmunesResistDamage"`（非 0 = 魔免抗伤开启）。
    pub magic_immunes_resist_damage: i32,
    /// `"Misc" / "AllowMultiBounce"`（非 0 = 允许弹射多次命中同一目标）。
    pub allow_multi_bounce: i32,
    /// `"Misc" / "LowGoldAmount"`（金矿低矿告警阈值，默认 1500）。
    pub low_gold_amount: i32,
}

impl Default for AttackMiscData {
    fn default() -> Self {
        Self {
            magic_immunes_resist_damage: 1,
            allow_multi_bounce: 0,
            low_gold_amount: 1500,
        }
    }
}

impl AttackMiscData {
    /// 模拟 `FUN_6f02a380(section, key)` 按节/键读取整数配置。
    pub fn read_int_6f02a380(&self, section: &str, key: &str) -> Option<i32> {
        if section != misc_data_keys::SECTION_MISC {
            return None;
        }
        match key {
            misc_data_keys::KEY_MAGIC_IMMUNES_RESIST_DAMAGE => {
                Some(self.magic_immunes_resist_damage)
            }
            misc_data_keys::KEY_ALLOW_MULTI_BOUNCE => Some(self.allow_multi_bounce),
            misc_data_keys::KEY_LOW_GOLD_AMOUNT => Some(self.low_gold_amount),
            _ => None,
        }
    }

    /// 魔免抗性门是否开启（`FUN_6f02a380("Misc", "MagicImmunesResistDamage") != 0`）。
    pub fn magic_immunes_resist_damage_enabled(&self) -> bool {
        self.magic_immunes_resist_damage != 0
    }

    /// 弹射多次命中门是否开启（`FUN_6f02a380("Misc", "AllowMultiBounce") != 0`）。
    pub fn allow_multi_bounce_enabled(&self) -> bool {
        self.allow_multi_bounce != 0
    }
}

/// `CAbilityAttack::Execute (0x6f476f80)` 八臂跳表基址（`weapType = 1..=8`）。
pub const EXECUTE_8_ARM_SWITCH_VA: u32 = 0x6f47_7a2c;
/// `CAbilityAttack::Execute` 八臂入口表（`weapType`, 名称, 入口 VA）。
pub const EXECUTE_8_ARMS: [(u32, &str, u32); 8] = [
    (1, "Normal", 0x6f47_71a1),
    (2, "Missile", 0x6f47_72e0),
    (3, "Artillery", 0x6f47_7748),
    (4, "Instant", 0x6f47_719a),
    (5, "MissileSplash", 0x6f47_73c9),
    (6, "MissileBounce", 0x6f47_74c9),
    (7, "MissileLine", 0x6f47_762f),
    (8, "ArtilleryLine", 0x6f47_7883),
];

/// 按 `weapType (1..=8)` 查 `Execute` 八臂入口 VA。
pub fn execute_arm_va(weap_type: u32) -> Option<u32> {
    EXECUTE_8_ARMS
        .iter()
        .find(|&&(wt, _, _)| wt == weap_type)
        .map(|&(_, _, va)| va)
}

/// `FUN_6f47efd0(dst, src)`（`RET 8`）：Execute 装配后 6 域覆写助手（含软浮点减法 `0x6f0528b0`）。
pub const FN_EXECUTE_POST_EFD0: u32 = 0x6f47_efd0;
/// `FUN_6f47f220(dst, src)`（`RET 8`）：Execute 装配后 6 溅射域覆写助手（`src==None` 全置 `0.0f`）。
pub const FN_EXECUTE_POST_F220: u32 = 0x6f47_f220;

/// `FUN_6f47efd0` 源结构（`+0x0c..+0x20` 六域）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExecutePostEfd0Src {
    pub field_0c: u32,
    pub val_10: f32,
    pub field_14: u32,
    pub val_18: f32,
    pub field_1c: u32,
    pub field_20: u32,
}

/// `FUN_6f47efd0` 目标覆写产物（`dst` 的 `+0x3c/+0x40/+0x44/+0x48/+0x58/+0x60` 六域）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ExecutePostEfd0Dst {
    /// `[dst+0x3c] = [src+0x14]`
    pub field_3c: u32,
    /// `[dst+0x40] = [src+0x1c]`
    pub field_40: u32,
    /// `[dst+0x44] = soft_sub([src+0x10], [src+0x18])`（`0x6f0528b0`）
    pub diff_44: f32,
    /// `[dst+0x48] = [src+0x18]`
    pub val_48: f32,
    /// `[dst+0x58] = [src+0x20]`
    pub field_58: u32,
    /// `[dst+0x60] = [src+0x0c]`
    pub field_60: u32,
}

/// `FUN_6f47efd0(dst, src)` 完整转录：以软浮点减法 `soft_sub(src.val_10, src.val_18)`
/// 写 `[dst+0x44]` 并同步拷贝其余 5 域。
pub fn execute_post_efd0(src: &ExecutePostEfd0Src) -> ExecutePostEfd0Dst {
    ExecutePostEfd0Dst {
        field_3c: src.field_14,
        field_40: src.field_1c,
        diff_44: soft_sub(src.val_10, src.val_18),
        val_48: src.val_18,
        field_58: src.field_20,
        field_60: src.field_0c,
    }
}

/// `FUN_6f47f220` 溅射源结构（`+0x20/+0x28/+0x30/+0x38/+0x40/+0x48` 六域）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExecuteSplashF220Src {
    pub flags_20: u32,
    pub area_full_28: f32,
    pub area_med_30: f32,
    pub area_small_38: f32,
    pub factor_med_40: f32,
    pub factor_small_48: f32,
}

/// `FUN_6f47f220` 溅射目标覆写产物（`dst` 的 `+0x00..+0x14` 六域）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ExecuteSplashF220Dst {
    /// `[dst+0x00] = [src+0x20]`（`src==None` → 0）
    pub flags_00: u32,
    /// `[dst+0x04] = [src+0x40]`（`src==None` → 0.0f）
    pub factor_med_04: f32,
    /// `[dst+0x08] = [src+0x48]`（`src==None` → 0.0f）
    pub factor_small_08: f32,
    /// `[dst+0x0c] = [src+0x28]`（`src==None` → 0.0f）
    pub area_full_0c: f32,
    /// `[dst+0x10] = [src+0x30]`（`src==None` → 0.0f）
    pub area_med_10: f32,
    /// `[dst+0x14] = [src+0x38]`（`src==None` → 0.0f）
    pub area_small_14: f32,
}

/// `FUN_6f47f220(dst, src)` 完整转录：`src` 非空拷贝 6 溅射域，`src` 为空全部置 `0.0f`（`[0x6fbb81d4]`）。
pub fn execute_post_f220(src: Option<&ExecuteSplashF220Src>) -> ExecuteSplashF220Dst {
    match src {
        Some(s) => ExecuteSplashF220Dst {
            flags_00: s.flags_20,
            factor_med_04: s.factor_med_40,
            factor_small_08: s.factor_small_48,
            area_full_0c: s.area_full_28,
            area_med_10: s.area_med_30,
            area_small_14: s.area_small_38,
        },
        None => ExecuteSplashF220Dst::default(),
    }
}
