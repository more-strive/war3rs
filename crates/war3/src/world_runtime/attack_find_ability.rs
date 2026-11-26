//! 门宿主无体被调七件中的常量体与可真算件（E-0257 增补六消费，2026-11-26 R33；
//! 纯消费零新取证）。
//!
//! raw `out-20261125030255-e0257q-atk-dcallees-k4o9.json` #1..#7：两检查
//! 6f1c4fe0/6f1ccfd0（=单例 stat(+0x38/+0x78) 位测试对——转发层 6f1c3330/6f23de10
//! 体不在库，维持 [`super::attack_gate_tail`] 显式 check 读数，不转录）、两常量体
//! 6f63a8d0/6f53b6f0（fourCC 'item'/'AInv'）、**FUN_6f46f440 勘正=按 kind 找能力
//! FindAbility（非 GetOrAdd——无添加臂）**、FUN_6f52b590（容器是否含 item）、
//! FUN_6f02fbf0（is-derived）。
//!
//! 查询体早退域语义（判读候选，e0257q 摘要 D.8——勿直接当命名依据）：
//! `6f53b6f0()` 返 'AInv'→`6f46f440(p1,·)` 找目标的物品栏能力→`6f52b590(记录,
//! unit)` 物品栏是否含本查询 unit——「目标 item 的持有者物品栏含被查询单位检查」。
//! 0xaa=AInv 找不到或 item 不在栏；0xa9=p1 空/`[p1+0x20]&1`/类型非 'item'。
//! 行为面维持 R30 asm 转录不变（[`super::attack_gate_hosts::attack_query`]）。
//!
//! 红线：链 walker FUN_6f044150 内部读数不可见——能力链以面数组承载（快表五槽+
//! 掩码对+逐能力三读点）；6f53bbf0（容器第 idx 项取值）与 6f02fc20（is-derived
//! 深走）体不在库=读数显式。

// ===== fourCC 常量与站点锚 =====

/// fourCC 'item'（物品——查询体早退域类型门比较字）。
pub const FOURCC_ITEM: u32 = 0x6974_656d;
/// fourCC 'AInv'（物品栏能力 kind）。
pub const FOURCC_AINV: u32 = 0x4149_6e76;
/// fourCC 'AHre'（英雄能力——快表槽 +0x1f0）。
pub const FOURCC_AHRE: u32 = 0x4148_6572;
/// fourCC 'Atak'（攻击能力——快表槽 +0x1e8；CAbilityAttack 同域）。
pub const FOURCC_ATAK: u32 = 0x4161_746b;
/// fourCC 'Amov'（移动能力——快表槽 +0x1ec；E-0250 CAbilityMove 同域）。
pub const FOURCC_AMOV: u32 = 0x416d_6f76;
/// 六商店族 kind（'ANbv'/'AHbv'/'AEbu'/'AGbu'/'AObu'/'AUbu'——快表槽 +0x1f4 共用）。
pub const FOURCC_SHOP_FAMILY: [u32; 6] = [
    0x414e_6275, // 'ANbv'
    0x4148_6275, // 'AHbv'
    0x4145_6275, // 'AEbu'
    0x4147_6275, // 'AGbu'
    0x414f_6275, // 'AObu'
    0x4155_6275, // 'AUbu'
];
/// is-derived 根通配 fourCC 'aga+'（E-0239 互证；与 owner 回退域 'lga+'
/// 0x2b61676c 为不同常量）。
pub const FOURCC_ROOT_AGAP: u32 = 0x2b61_6761;

/// 常量体 FUN_6f63a8d0（`return 0x6974656d`——fourCC 'item'）。
pub const FN_FOURCC_ITEM: u32 = 0x6f63_a8d0;
/// 常量体 FUN_6f53b6f0（`return 0x41496e76`——fourCC 'AInv'）。
pub const FN_FOURCC_AINV: u32 = 0x6f53_b6f0;
/// 按 kind 找能力体（thiscall ECX=单位+5 栈参 `RET 0x14`——**FindAbility 非获取或
/// 添加**：快表直返+链遍历命中即返，零添加臂）。
pub const FN_FIND_ABILITY: u32 = 0x6f46_f440;
/// 容器是否含 item 体（thiscall ECX=容器+1 栈参 `RET 0x4`）。
pub const FN_RECORD_CONTAINS: u32 = 0x6f52_b590;
/// 容器第 idx 项取值体（体不在库=读数显式）。
pub const FN_CONTAINER_ITEM_AT: u32 = 0x6f53_bbf0;
/// is-derived 判定体（ECX/EDX 双寄存器零栈参）。
pub const FN_IS_DERIVED: u32 = 0x6f02_fbf0;
/// is-derived 深走体（`a≠b ∧ b≠'aga+'` 时以 b 调用；体不在库=读数显式）。
pub const FN_IS_DERIVED_WALK: u32 = 0x6f02_fc20;

// ===== is-derived =====

/// is-derived 判定（FUN_6f02fbf0 伪码直录）：`b=='aga+' ∨ a==b → 1`；否则
/// `FUN_6f02fc20(b)`（体不在库——读数显式 `walk_result`）。
pub fn is_derived_6f02fbf0(a: u32, b: u32, walk_result: bool) -> bool {
    if b != FOURCC_ROOT_AGAP && a != b {
        walk_result
    } else {
        true
    }
}

// ===== 容器包含（FUN_6f52b590） =====

/// 容器包含产出。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RecordContainsResult {
    /// 是否含 item。
    pub contains: bool,
    /// 首个命中的 idx（降序扫描首个——`cap−1, cap−2, …, 0`；未命中=None）。
    pub hit_idx: Option<u32>,
    /// 实际扫描的槽位数（item==0 时为 0）。
    pub scanned: u32,
}

/// 容器包含（FUN_6f52b590 asm 逐句：item==0→0；容量=[容器+0x6c]；循环
/// `idx=cap−1..0` 取 `6f53bbf0(idx)` 比对 item，任一命中→1）。`items` 为
/// 6f53bbf0 逐 idx 读数（体不在库=显式，测试域上界 4；容量超出数组域=越界读 0
/// 承载）。
pub fn record_contains_6f52b590(
    capacity_6c: u32,
    items: &[u32; 4],
    item: u32,
) -> RecordContainsResult {
    if item == 0 {
        return RecordContainsResult::default(); // 0x6f52b59a..0x6f52b5a3。
    }
    let mut scanned = 0u32;
    // 0x6f52b5b0..0x6f52b5c1：EAX=ESI(剩量)、DEC ESI、EAX==0 尽；PUSH ESI(idx)
    // 后取值比对——idx 从 cap−1 降序。
    let mut idx = capacity_6c;
    while idx > 0 {
        idx -= 1;
        scanned += 1;
        let v = items.get(idx as usize).copied().unwrap_or(0);
        if v == item {
            return RecordContainsResult {
                contains: true,
                hit_idx: Some(idx),
                scanned,
            };
        }
    }
    RecordContainsResult {
        contains: false,
        hit_idx: None,
        scanned,
    }
}

// ===== 按 kind 找能力（FUN_6f46f440） =====

/// 单位能力快表五槽（读点=`[unit+0x1e8]..[+0x1f8]`——快表直返域）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UnitAbilityFastSlots {
    /// 'Atak'→`[单位+0x1e8]`。
    pub atak_1e8: u32,
    /// 'Amov'→`[单位+0x1ec]`。
    pub amov_1ec: u32,
    /// 'AHre'→`[单位+0x1f0]`。
    pub ahre_1f0: u32,
    /// 六商店族→`[单位+0x1f4]`。
    pub shop_1f4: u32,
    /// 'AInv'→`[单位+0x1f8]`。
    pub ainv_1f8: u32,
}

/// 能力链成员面（FUN_6f044150 walker 序——内部读数不可见=显式）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FindAbilityEntry {
    /// `[能力+0x34]`（param_3≠0 时的匹配字）。
    pub field_34: u32,
    /// `能力 vt+0x1c()` 返值（param_3==0 时的匹配字；is-derived 兜底的第一参）。
    pub type_id: u32,
    /// `byte[能力+0x20]&0x20`（门位选择：置→param_5、清→param_4）。
    pub byte20_bit5: bool,
}

/// 链遍历命中途径。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FindAbilityVia {
    /// `param_3≠0 ∧ [能力+0x34]==kind`（0x6f46f52f..0x6f46f532）。
    Field34,
    /// `param_3==0 ∧ vt+0x1c()==kind`（0x6f46f534）。
    Vt1c,
    /// `param_2≠0 ∧ is-derived(vt+0x1c(), kind)`（0x6f46f538..0x6f46f549）。
    IsDerived,
}

/// 找能力命中（引擎返能力指针——快表命中以槽值承载、链命中以成员下标承载）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FindAbilityHit {
    /// 快表直返（读点偏移+槽值即返值）。
    Fast { offset: u32, value: u32 },
    /// 链命中（成员下标+途径）。
    Chain { idx: u32, via: FindAbilityVia },
}

/// 找能力 journal 行。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FindAbilityOp {
    /// 快表直返（读点偏移+槽值）。
    FastHit { offset: u32, value: u32 },
    /// 链成员进门评估（`gated_out`=门参 0 被跳过——vt+0x1c 不被调）。
    Entry { idx: u32, gated_out: bool },
    /// 命中（途径）。
    Match { idx: u32, via: FindAbilityVia },
}

/// 找能力产出（hit=None 即引擎返 0）。
#[derive(Debug, Clone, PartialEq)]
pub struct FindAbilityResult {
    pub hit: Option<FindAbilityHit>,
    pub ops: Vec<FindAbilityOp>,
}

/// 找能力输入（FUN_6f46f440 的单位面+四栈参——param_1=kind 捺入函数参）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FindAbilityInputs {
    /// 单位快表五槽。
    pub fast: UnitAbilityFastSlots,
    /// 掩码对 `[unit+0x1e0]&[unit+0x1dc]==0xffffffff`（链关——快表未中即返 0）。
    pub chain_closed: bool,
    /// 能力链（FUN_6f044150 走查序）。
    pub chain: Vec<FindAbilityEntry>,
    /// param_2：is-derived 兜底启用（≠0）。
    pub use_derived_fallback: bool,
    /// param_3：`[能力+0x34]` 匹配启用（≠0；==0 用 vt+0x1c()）。
    pub use_field34_match: bool,
    /// param_4：`byte[能力+0x20]&0x20==0` 时的门参（0→该能力跳过）。
    pub gate_bit5_clear: u32,
    /// param_5：bit5 置位时的门参（0→该能力跳过）。
    pub gate_bit5_set: u32,
    /// `FUN_6f02fc20(kind)` 读数（`a≠b ∧ b≠'aga+'` 的兜底比对——体不在库=显式；
    /// 逐成员同 kind 调用故单值供给）。
    pub kind_derived_walk: bool,
}

/// 按 kind 找能力（FUN_6f46f440 asm 逐句）：快表五 kind 直返（'AInv'→+0x1f8/
/// 'AHre'→+0x1f0/'Atak'→+0x1e8/'Amov'→+0x1ec/六商店族→+0x1f4）；未中→掩码对关
/// 即返 0→walker 逐能力：门参（bit5 选 p5/p4）0→跳过（vt+0x1c 不被调）→
/// `param_3≠0 ? [能力+0x34]==kind : vt+0x1c()==kind` 命中→`param_2≠0` 时
/// is-derived 兜底（`vt+0x1c()` 对 kind）→链尽返 0。
pub fn find_ability_6f46f440(kind: u32, i: &FindAbilityInputs) -> FindAbilityResult {
    let mut ops = Vec::new();
    // 快表二叉 switch（0x6f46f447..0x6f46f4c9）。
    let fast = match kind {
        FOURCC_AINV => Some((0x1f8u32, i.fast.ainv_1f8)),
        FOURCC_AHRE => Some((0x1f0, i.fast.ahre_1f0)),
        FOURCC_ATAK => Some((0x1e8, i.fast.atak_1e8)),
        FOURCC_AMOV => Some((0x1ec, i.fast.amov_1ec)),
        k if FOURCC_SHOP_FAMILY.contains(&k) => Some((0x1f4, i.fast.shop_1f4)),
        _ => None,
    };
    if let Some((offset, value)) = fast {
        ops.push(FindAbilityOp::FastHit { offset, value });
        return FindAbilityResult {
            hit: Some(FindAbilityHit::Fast { offset, value }),
            ops,
        };
    }
    // 0x6f46f4cf..0x6f46f4e4：掩码对关→0；walker 首能力空→0。
    if i.chain_closed {
        return FindAbilityResult { hit: None, ops };
    }
    for (idx, e) in i.chain.iter().enumerate() {
        let idx = idx as u32;
        // 0x6f46f50a..0x6f46f51a：`byte[+0x20]&0x20 ? 栈参5 : 栈参4`；0→跳过。
        let gated_out = if e.byte20_bit5 {
            i.gate_bit5_set == 0
        } else {
            i.gate_bit5_clear == 0
        };
        ops.push(FindAbilityOp::Entry { idx, gated_out });
        if gated_out {
            continue; // 0x6f46f51a JZ 0x6f46f54b（链推进）。
        }
        // 0x6f46f51c..0x6f46f536：param_3 二分匹配。
        let via = if i.use_field34_match {
            if e.field_34 == kind {
                Some(FindAbilityVia::Field34)
            } else {
                None
            }
        } else if e.type_id == kind {
            Some(FindAbilityVia::Vt1c)
        } else {
            None
        };
        if let Some(v) = via {
            ops.push(FindAbilityOp::Match { idx, via: v });
            return FindAbilityResult {
                hit: Some(FindAbilityHit::Chain { idx, via: v }),
                ops,
            };
        }
        // 0x6f46f538..0x6f46f549：param_2≠0→is-derived 兜底。
        if i.use_derived_fallback && is_derived_6f02fbf0(e.type_id, kind, i.kind_derived_walk) {
            ops.push(FindAbilityOp::Match {
                idx,
                via: FindAbilityVia::IsDerived,
            });
            return FindAbilityResult {
                hit: Some(FindAbilityHit::Chain {
                    idx,
                    via: FindAbilityVia::IsDerived,
                }),
                ops,
            };
        }
    }
    // 链尽（尾判 `[+0x28]&[+0x24]==-1`→walker 空转→0）。
    FindAbilityResult { hit: None, ops }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fourcc_constants_pinned() {
        // e0257q #3/#4：两常量体 return 值。
        assert_eq!(FOURCC_ITEM, 0x6974_656d);
        assert_eq!(FOURCC_AINV, 0x4149_6e76);
        assert_eq!(FOURCC_ROOT_AGAP, 0x2b61_6761);
    }

    #[test]
    fn is_derived_three_arms() {
        // b=='aga+' / a==b → 1（不调 6f02fc20）；否则=读数。
        assert!(is_derived_6f02fbf0(1, FOURCC_ROOT_AGAP, false));
        assert!(is_derived_6f02fbf0(7, 7, false));
        assert!(is_derived_6f02fbf0(7, 8, true));
        assert!(!is_derived_6f02fbf0(7, 8, false));
    }

    #[test]
    fn record_contains_matrix() {
        // item 空→0（零扫描）。
        let r = record_contains_6f52b590(3, &[5, 6, 7, 0], 0);
        assert_eq!(r, RecordContainsResult::default());
        // 命中（降序扫描首个）。
        let r = record_contains_6f52b590(3, &[5, 6, 7, 0], 6);
        assert_eq!(
            r,
            RecordContainsResult {
                contains: true,
                hit_idx: Some(1),
                scanned: 2
            }
        );
        // 容量 0→不命中零比对；不命中全扫。
        assert_eq!(
            record_contains_6f52b590(0, &[5, 6, 7, 0], 5).contains,
            false
        );
        let r = record_contains_6f52b590(4, &[5, 6, 7, 8], 9);
        assert_eq!((r.contains, r.scanned), (false, 4));
    }

    #[test]
    fn find_ability_fast_table() {
        let fast = UnitAbilityFastSlots {
            atak_1e8: 0xa1,
            amov_1ec: 0xa2,
            ahre_1f0: 0xa3,
            shop_1f4: 0xa4,
            ainv_1f8: 0xa5,
        };
        let i = FindAbilityInputs {
            fast,
            chain_closed: true,
            ..FindAbilityInputs::default()
        };
        for (kind, off, val) in [
            (FOURCC_AINV, 0x1f8u32, 0xa5u32),
            (FOURCC_AHRE, 0x1f0, 0xa3),
            (FOURCC_ATAK, 0x1e8, 0xa1),
            (FOURCC_AMOV, 0x1ec, 0xa2),
        ] {
            let r = find_ability_6f46f440(kind, &i);
            assert_eq!(
                r.ops,
                vec![FindAbilityOp::FastHit {
                    offset: off,
                    value: val
                }],
                "kind={kind:#x}"
            );
            assert_eq!(
                r.hit,
                Some(FindAbilityHit::Fast {
                    offset: off,
                    value: val
                }),
                "kind={kind:#x}"
            );
        }
        // 六商店族同槽 +0x1f4。
        for kind in FOURCC_SHOP_FAMILY {
            let r = find_ability_6f46f440(kind, &i);
            assert_eq!(
                r.ops,
                vec![FindAbilityOp::FastHit {
                    offset: 0x1f4,
                    value: 0xa4
                }],
                "kind={kind:#x}"
            );
        }
    }

    #[test]
    fn find_ability_chain_paths() {
        let chain = vec![
            FindAbilityEntry {
                field_34: 0,
                type_id: 0x1111,
                byte20_bit5: false,
            },
            FindAbilityEntry {
                field_34: 0x2222,
                type_id: FOURCC_AINV,
                byte20_bit5: false,
            },
            FindAbilityEntry {
                field_34: 0x3333,
                type_id: 0x4444,
                byte20_bit5: true,
            },
        ];
        // 掩码对关→快表未中即 0。
        // 掩码对关→快表未中即 0（非快表 kind 才走到链门——'AInv' 等恒先命中快表）。
        let r = find_ability_6f46f440(
            0x9999,
            &FindAbilityInputs {
                chain_closed: true,
                ..FindAbilityInputs::default()
            },
        );
        assert_eq!(r.hit, None);
        // 链空（walker 首空）→0。
        let r = find_ability_6f46f440(0x9999, &FindAbilityInputs::default());
        assert_eq!(r.ops.len(), 0);
        // 门参 0→成员跳过（vt+0x1c 不被调——field_34/type_id 不影响）。
        let r = find_ability_6f46f440(
            0x2222,
            &FindAbilityInputs {
                chain: chain.clone(),
                use_field34_match: true,
                gate_bit5_clear: 0,
                gate_bit5_set: 1,
                ..FindAbilityInputs::default()
            },
        );
        assert_eq!(r.hit, None);
        assert!(matches!(
            r.ops[0],
            FindAbilityOp::Entry {
                gated_out: true,
                ..
            }
        ));
        // field_34 命中（param_3≠0）。
        let r = find_ability_6f46f440(
            0x2222,
            &FindAbilityInputs {
                chain: chain.clone(),
                use_field34_match: true,
                gate_bit5_clear: 1,
                gate_bit5_set: 1,
                ..FindAbilityInputs::default()
            },
        );
        assert_eq!(
            r.hit,
            Some(FindAbilityHit::Chain {
                idx: 1,
                via: FindAbilityVia::Field34
            })
        );
        // vt+0x1c 命中（param_3==0）——成员 0 type_id==0x1111（非快表 kind 才走链）。
        let r = find_ability_6f46f440(
            0x1111,
            &FindAbilityInputs {
                chain: chain.clone(),
                gate_bit5_clear: 1,
                gate_bit5_set: 1,
                ..FindAbilityInputs::default()
            },
        );
        assert_eq!(
            r.hit,
            Some(FindAbilityHit::Chain {
                idx: 0,
                via: FindAbilityVia::Vt1c
            })
        );
        // is-derived 兜底：6f02fc20(b) 只依赖 kind——兜底值对全部 a≠b 成员一致，
        // 命中必为**首个过门成员**（此处成员 0；a==b 成员早经 Vt1c 直接命中）。
        let r = find_ability_6f46f440(
            0x2222,
            &FindAbilityInputs {
                chain,
                use_derived_fallback: true,
                gate_bit5_clear: 1,
                gate_bit5_set: 1,
                kind_derived_walk: true,
                ..FindAbilityInputs::default()
            },
        );
        assert_eq!(
            r.hit,
            Some(FindAbilityHit::Chain {
                idx: 0,
                via: FindAbilityVia::IsDerived
            })
        );
        // 兜底关→链尽 0。
        let r = find_ability_6f46f440(
            0x9999,
            &FindAbilityInputs {
                chain: vec![FindAbilityEntry {
                    field_34: 0,
                    type_id: 0,
                    byte20_bit5: false,
                }],
                gate_bit5_clear: 1,
                gate_bit5_set: 1,
                ..FindAbilityInputs::default()
            },
        );
        assert_eq!(r.hit, None);
    }
}
