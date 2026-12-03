//! 攻击允许门门尾两体（E-0257 增补五消费，2026-11-24 R30）。
//!
//! 门体 FUN_6f68aa30（[`super::attack_exec::attack_gate`]）两条直通臂的被调：
//! - ④臂 低段枚举体 [`gate_low_enum`]（FUN_6f690dd0——纯寄存器体、零被调，全闭）；
//! - ⑦臂 关系咨询体 [`gate_consult`]（FUN_6f68a650——两检查 FUN_6f1c4fe0/FUN_6f1ccfd0
//!   体不在库，返值显式供给）。
//!
//! raw=`evidence/raw/out-20261124042427-e0257k-atk-asm-8ypw.json` #9 / #10（asm 逐句
//! 转录）。oracle=解释器直接执行两份 listing 的输出——任务档
//! `.zcode/plans/battle-r30-attack-gate-rest-20261124.md` 契约 C1/C2。
//!
//! 咨询体返回码全族 {0, 0x84..0x88}：对应位置位时选择式项消失 → **0（放行）**——R28 摘要
//! 「或 0x100（位置位时覆写）」系判读笔误（33×12 穷举矩阵无 0x100）。

/// 门④臂低段枚举体（FUN_6f690dd0；ECX=原始掩码、EDX=n(旗)，纯寄存器体、裸 RET）。
pub const FN_GATE_LOW_ENUM: u32 = 0x6f69_0dd0;
/// 门⑦臂关系咨询体（FUN_6f68a650；`RET 0xc`）。
pub const FN_GATE_CONSULT: u32 = 0x6f68_a650;
/// 全局对象单例 `DAT_6fbe4238`（增补七勘正四终裁：`[0x6fbe4238] = CGameState*`；
/// `0x6f1c3330(slot)` 返 `[gs + slot*4 + 0x58]` = `CPlayerWar3*`；`0x6f23de10(player)`
/// 返 `[player + 0x38]` = `CPlayerAlliance*`）。
pub const GLOBAL_SINGLETON_6FBE4238: u32 = 0x6f_be_4238;
/// `CGameState*` 权威别名（与 [`GLOBAL_SINGLETON_6FBE4238`] 同址）。
pub const GLOBAL_CGAMESTATE_6FBE4238: u32 = GLOBAL_SINGLETON_6FBE4238;
/// `CGameState::GetPlayer(slot)`（`[gs + slot*4 + 0x58]`）。
pub const FN_CGAMESTATE_PLAYER_AT: u32 = 0x6f1c_3330;
/// `CPlayerWar3::GetAlliance()`（`[player + 0x38]`）。
pub const FN_PLAYER_ALLIANCE_PTR: u32 = 0x6f23_de10;
/// `GetPlayerAlliance`（`shl ecx,4; add ecx,0x38` 联盟表步长 `0x10`）。
pub const FN_GET_PLAYER_ALLIANCE: u32 = 0x6f1e_3c50;
/// `ALLIANCE_PASSIVE (0)` 联盟类型编号（偏移 `+0x38 = 0x38 + 0*0x10`）。
pub const ALLIANCE_TYPE_PASSIVE: u32 = 0;
/// `ALLIANCE_SHARED_SPELLS (4)` 联盟类型编号（偏移 `+0x78 = 0x38 + 4*0x10`）。
pub const ALLIANCE_TYPE_SHARED_SPELLS: u32 = 4;
/// 咨询体检查一：`FUN_6f1c4fe0(slotA, slotB)` = `CGameState::GetPlayerAlliance(slotA, slotB, ALLIANCE_PASSIVE)`
/// （`CPlayerAlliance + 0x38` 位掩码测 bit `slotB & 0x1f`，E-0257 增补七勘正四定谳）。
pub const FN_CONSULT_CHECK_A: u32 = 0x6f1c_4fe0;
/// 咨询体检查二：`FUN_6f1ccfd0(slotA, slotB)` = `CGameState::GetPlayerAlliance(slotA, slotB, ALLIANCE_SHARED_SPELLS)`
/// （`CPlayerAlliance + 0x78` 位掩码测 bit `slotB & 0x1f`，E-0257 增补七勘正四定谳）。
pub const FN_CONSULT_CHECK_B: u32 = 0x6f1c_cfd0;

/// `CGameState` 联盟位掩码表（E-0257 增补七 A7-3：两槽 `+0x38 (ALLIANCE_PASSIVE)` 与
/// `+0x78 (ALLIANCE_SHARED_SPELLS)` 完全解耦、互不串扰，覆盖 16 个玩家槽 `0..16`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CGameStateAllianceTable {
    /// 每个玩家槽的 `ALLIANCE_PASSIVE (0)` 位掩码（`[CPlayerAlliance + 0x38]` → `[statObj + 0x78]`）。
    pub passive_masks: [u32; 16],
    /// 每个玩家槽的 `ALLIANCE_SHARED_SPELLS (4)` 位掩码（`[CPlayerAlliance + 0x78]` → `[statObj + 0x78]`）。
    pub shared_spells_masks: [u32; 16],
}

impl CGameStateAllianceTable {
    /// 设置 `slot_a` 对 `slot_b` 的 `ALLIANCE_PASSIVE` 位。
    pub fn set_passive(&mut self, slot_a: usize, slot_b: usize, enabled: bool) {
        if slot_a < 16 && slot_b < 32 {
            if enabled {
                self.passive_masks[slot_a] |= 1u32 << (slot_b & 0x1f);
            } else {
                self.passive_masks[slot_a] &= !(1u32 << (slot_b & 0x1f));
            }
        }
    }

    /// 设置 `slot_a` 对 `slot_b` 的 `ALLIANCE_SHARED_SPELLS` 位。
    pub fn set_shared_spells(&mut self, slot_a: usize, slot_b: usize, enabled: bool) {
        if slot_a < 16 && slot_b < 32 {
            if enabled {
                self.shared_spells_masks[slot_a] |= 1u32 << (slot_b & 0x1f);
            } else {
                self.shared_spells_masks[slot_a] &= !(1u32 << (slot_b & 0x1f));
            }
        }
    }

    /// `FUN_6f1c4fe0(slot_a, slot_b)`：`ALLIANCE_PASSIVE (+0x38)` 位测试（命中返 `1`，否则 `0`）。
    pub fn check_alliance_passive_6f1c4fe0(&self, slot_a: u32, slot_b: u32) -> i32 {
        let Some(&mask) = self.passive_masks.get(slot_a as usize) else {
            return 0;
        };
        i32::from((mask & (1u32 << (slot_b & 0x1f))) != 0)
    }

    /// `FUN_6f1ccfd0(slot_a, slot_b)`：`ALLIANCE_SHARED_SPELLS (+0x78)` 位测试（命中返 `1`，否则 `0`）。
    pub fn check_alliance_shared_spells_6f1ccfd0(&self, slot_a: u32, slot_b: u32) -> i32 {
        let Some(&mask) = self.shared_spells_masks.get(slot_a as usize) else {
            return 0;
        };
        i32::from((mask & (1u32 << (slot_b & 0x1f))) != 0)
    }

    /// 通用联盟查询（对齐 `GetPlayerAlliance 0x6f1e3c50` 的 `ALLIANCE_PASSIVE` / `ALLIANCE_SHARED_SPELLS`）。
    pub fn get_player_alliance(&self, slot_a: u32, slot_b: u32, alliance_type: u32) -> bool {
        match alliance_type {
            ALLIANCE_TYPE_PASSIVE => self.check_alliance_passive_6f1c4fe0(slot_a, slot_b) != 0,
            ALLIANCE_TYPE_SHARED_SPELLS => {
                self.check_alliance_shared_spells_6f1ccfd0(slot_a, slot_b) != 0
            }
            _ => false,
        }
    }
}

/// Ghidra 条件选择习语 `(-(uint)(cond) & mask) + add`（cond∈{0,1}；32 位回绕）。
fn sel(cond: bool, mask: u32, add: u32) -> u32 {
    (0u32.wrapping_sub(cond as u32) & mask).wrapping_add(add)
}

/// 门④臂实参（0x6f68aa7f..0x6f68aa83）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GateLowEnumArgs {
    /// ECX=EBX=原始掩码。
    pub ecx: u32,
    /// EDX=EAX=n(旗)。
    pub edx: u32,
}

/// 门④臂低段枚举（FUN_6f690dd0：交值的 0x7fe 段为空时指明缺在哪一侧）。
///
/// `EDX &= 0x7fe`（0x6f690dd0）后：恰一位 → 按旗位出码（`0x2` 另看掩码 bit3/bit4；
/// `0x5f..0x67`）；`{0x48,0xc8}` → 0x78；否则（多单例位）按**原始掩码**低位枚举
/// `0x89..0x93`——bit1/bit2 各随 `(EDX&0x7fe)&6` 是否非零出两值，掩码 bit1..10 全无 → 0。
pub fn gate_low_enum(ecx: u32, edx: u32) -> u32 {
    let low = edx & 0x7fe;
    match low {
        // 0x6f690dd6..0x6f690df6：`CL&8==0` → `CL&0x10 ? 0x8d : 0x5e`；否则落 0x8c。
        2 => {
            if ecx & 0x8 == 0 {
                if ecx & 0x10 != 0 {
                    0x8d
                } else {
                    0x5e
                }
            } else {
                0x8c
            }
        }
        // 0x6f690df7..0x6f690e59。
        4 => 0x5f,
        8 => 0x60,
        0x10 => 0x61,
        0x20 => 0x62,
        0x40 => 0x63,
        0x80 => 0x64,
        0x100 => 0x65,
        0x200 => 0x66,
        0x400 => 0x67,
        // 0x6f690e5a..0x6f690e6b。
        0x48 | 0xc8 => 0x78,
        _ => {
            // 0x6f690e6d `AND EDX,6`（EDX 已 &0x7fe）。
            let low6 = low & 0x6;
            // 0x6f690e70：`CL&2` → 0x89+(EDX≠0)。
            if ecx & 0x2 != 0 {
                return 0x89 + (low6 != 0) as u32;
            }
            // 0x6f690e82：`CL&4` → 0x89+2·(EDX≠0)。
            if ecx & 0x4 != 0 {
                return 0x89 + 2 * (low6 != 0) as u32;
            }
            if ecx & 0x8 != 0 {
                return 0x8c;
            }
            if ecx & 0x10 != 0 {
                return 0x8d;
            }
            if ecx & 0x20 != 0 {
                return 0x8e;
            }
            if ecx & 0x40 != 0 {
                return 0x8f;
            }
            if ecx & 0x80 != 0 {
                return 0x90;
            }
            if ecx & 0x100 != 0 {
                return 0x91;
            }
            if ecx & 0x200 != 0 {
                return 0x92;
            }
            // 0x6f690ee6：`-(ECX&0x400 != 0) & 0x93`。
            if ecx & 0x400 != 0 {
                0x93
            } else {
                0
            }
        }
    }
}

/// 咨询体实参（0x6f68aafd..0x6f68ab0a；被调 `RET 0xc`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GateConsultArgs {
    /// ECX=EAX=n(旗)（0x6f68ab02——EAX 自归一化返回后未改写）。被调首句
    /// `(ECX&0x1f000)==0x1f000 → 返 0`（段满放行=常态路径）。
    pub ecx: u32,
    /// EDX=EDI=param_1（或 0xf 改写值）。
    pub edx: i32,
    /// 栈参=门的 param_2/param_3/param_4（压栈序 0x6f68aafd/0x6f68ab04/0x6f68ab07）。
    pub stack: [u32; 3],
}

/// 咨询体侧的显式输入（体内读数与两联盟检查；可经 [`GateConsultSide::from_alliance_table`]
/// 直接绑定 `CGameState` `ALLIANCE_PASSIVE` / `ALLIANCE_SHARED_SPELLS`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GateConsultSide {
    /// 咨询体 param_2（=门 param_3）对象的 `vt+0xec()` 返值（调用指令 0x6f68a691；对象≠0 才读）。
    pub p3_vt_ec: u32,
    /// `[0x6fbe4238]` `CGameState*` 单例——两检查的 ECX（0x6f68a6e9/0x6f68a71c）。
    pub singleton: u32,
    /// `FUN_6f1c4fe0(slotA, slotB)` = `ALLIANCE_PASSIVE (0)` 返值（走到检查一才被读）。
    pub check_a: i32,
    /// `FUN_6f1ccfd0(slotA, slotB)` = `ALLIANCE_SHARED_SPELLS (4)` 返值（检查一≠0 才被读）。
    pub check_b: i32,
}

impl GateConsultSide {
    /// 直接绑定 `CGameState` 联盟表计算 `check_a (ALLIANCE_PASSIVE)` 与 `check_b (ALLIANCE_SHARED_SPELLS)`。
    pub fn from_alliance_table(
        p3_vt_ec: u32,
        singleton: u32,
        table: &CGameStateAllianceTable,
        slot_a: u32,
        slot_b: u32,
    ) -> Self {
        Self {
            p3_vt_ec,
            singleton,
            check_a: table.check_alliance_passive_6f1c4fe0(slot_a, slot_b),
            check_b: table.check_alliance_shared_spells_6f1ccfd0(slot_a, slot_b),
        }
    }
}

/// 一次检查调用的实参与返值（两检查同形：ECX=单例，栈参 EDI、EDX）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GateCheckCall {
    pub ecx: u32,
    pub edi: u32,
    pub edx: i32,
    pub result: i32,
}

/// 咨询体产出（返回码+体内读数与检查的触达）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GateConsultResult {
    /// 返回码（0 / 0x84 / 0x85 / 0x86 / 0x87 / 0x88）。
    pub code: i32,
    /// `param_2->vt+0xec()` 被读时的 (对象, 返值)。
    pub vt_ec_read: Option<(u32, u32)>,
    pub check_a: Option<GateCheckCall>,
    pub check_b: Option<GateCheckCall>,
}

/// 咨询体的一次调用（实参+产出）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GateConsultCall {
    pub args: GateConsultArgs,
    pub result: GateConsultResult,
}

/// 门⑦臂关系咨询体（FUN_6f68a650；逐句转录——raw e0257k #10 asm）。
///
/// 序：段满放行 → `param_2==0`：`EDI=param_3`（==-1 → 0），否则 `EDI=param_2->vt+0xec()`
/// → `param_1≠0 ∧ param_1==param_2` → bit12 → `EDX==EDI` → bit13 → 检查一：败 →
/// bit16 → 检查二：败 → bit15 → 否则 bit14。各位置位时返回 0（放行），否则出对应码。
pub fn gate_consult(args: &GateConsultArgs, side: &GateConsultSide) -> GateConsultCall {
    let mut r = GateConsultResult {
        code: 0,
        vt_ec_read: None,
        check_a: None,
        check_b: None,
    };
    let (p1, p2, p3) = (args.stack[0], args.stack[1], args.stack[2]);
    // 0x6f68a65a..0x6f68a66e。
    if args.ecx & 0x1f_000 == 0x1f_000 {
        return GateConsultCall {
            args: *args,
            result: r,
        };
    }
    // 0x6f68a672..0x6f68a6a1。
    let edi = if p2 == 0 {
        if p3 == 0xffff_ffff {
            return GateConsultCall {
                args: *args,
                result: r,
            };
        }
        p3
    } else {
        let v = side.p3_vt_ec;
        r.vt_ec_read = Some((p2, v));
        v
    };
    // 0x6f68a69c..0x6f68a6c3：`(-(uint)((ECX&0x1000)!=0) & 0xffffff7b) + 0x85`。
    if p1 != 0 && p1 == p2 {
        r.code = sel(args.ecx & 0x1000 != 0, 0xffff_ff7b, 0x85) as i32;
        return GateConsultCall {
            args: *args,
            result: r,
        };
    }
    // 0x6f68a6c6..0x6f68a6e6：bit13。
    if args.edx as u32 == edi {
        r.code = sel(args.ecx & 0x2000 != 0, 0xffff_ff7c, 0x84) as i32;
        return GateConsultCall {
            args: *args,
            result: r,
        };
    }
    // 0x6f68a6e9..0x6f68a716：检查一 `==0` → bit16。
    r.check_a = Some(GateCheckCall {
        ecx: side.singleton,
        edi,
        edx: args.edx,
        result: side.check_a,
    });
    if side.check_a == 0 {
        r.code = sel(args.ecx & 0x1_0000 != 0, 0xffff_ff78, 0x88) as i32;
        return GateConsultCall {
            args: *args,
            result: r,
        };
    }
    // 0x6f68a719..0x6f68a748：检查二 `!=0` → bit14。
    r.check_b = Some(GateCheckCall {
        ecx: side.singleton,
        edi,
        edx: args.edx,
        result: side.check_b,
    });
    if side.check_b != 0 {
        r.code = sel(args.ecx & 0x4000 != 0, 0xffff_ff7a, 0x86) as i32;
        return GateConsultCall {
            args: *args,
            result: r,
        };
    }
    // 0x6f68a74b..0x6f68a767：bit15。
    r.code = sel(args.ecx & 0x8000 != 0, 0xffff_ff79, 0x87) as i32;
    GateConsultCall {
        args: *args,
        result: r,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn low_enum_singletons() {
        // raw e0257k #9：EDX 低段单例 → 0x5f..0x67；{0x48,0xc8}→0x78（ECX=0）。
        let table = [
            (4, 0x5f),
            (8, 0x60),
            (0x10, 0x61),
            (0x20, 0x62),
            (0x40, 0x63),
            (0x80, 0x64),
            (0x100, 0x65),
            (0x200, 0x66),
            (0x400, 0x67),
            (0x48, 0x78),
            (0xc8, 0x78),
        ];
        for (edx, want) in table {
            assert_eq!(gate_low_enum(0, edx), want, "edx={edx:#x}");
        }
        // `EDX&0x7fe==2`：ECX bit3/bit4 分派。
        assert_eq!(gate_low_enum(0, 2), 0x5e);
        assert_eq!(gate_low_enum(0x10, 2), 0x8d);
        assert_eq!(gate_low_enum(8, 2), 0x8c);
        assert_eq!(gate_low_enum(0x18, 2), 0x8c);
    }

    #[test]
    fn consult_bits_set_pass() {
        // raw e0257k #10：选择式在对应位置位时项消失 → 0（R28 摘要「0x100」笔误）。
        let side = GateConsultSide {
            p3_vt_ec: 0xec1,
            singleton: 0x6000_0000,
            check_a: 1,
            check_b: 1,
        };
        let run = |ecx: u32, edx: i32, p1: u32, p2: u32, p3: u32| {
            gate_consult(
                &GateConsultArgs {
                    ecx,
                    edx,
                    stack: [p1, p2, p3],
                },
                &side,
            )
            .result
            .code
        };
        assert_eq!(run(0x1f_000, 7, 0, 0, 0xffff_ffff), 0, "段满首句放行");
        assert_eq!(run(0, 7, 0, 0, 0xffff_ffff), 0, "p2==0 ∧ p3==-1");
        assert_eq!(run(0, 7, 1, 1, 0), 0x85);
        assert_eq!(run(0x1000, 7, 1, 1, 0), 0);
        assert_eq!(run(0, 7, 0, 0, 7), 0x84);
        assert_eq!(run(0x2000, 7, 0, 0, 7), 0);
        assert_eq!(run(0, 7, 0, 0, 9), 0x86);
        assert_eq!(run(0x4000, 7, 0, 0, 9), 0);
    }
}
