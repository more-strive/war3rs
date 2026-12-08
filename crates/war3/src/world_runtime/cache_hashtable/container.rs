//! E-0319 增补 Q8B-EV4 §②③：gamecache 引擎哈希容器布局、装载与清空域（契约 C26/C27；
//! 2026-12-08 Q8B-W3 纯消费写码窗）。
//!
//! 证据锚：`docs/evidence/e0319.md` 增补（Q8B-EV4）＋
//! `evidence/summaries/e0319q8d-ev4-static.txt`（B2/B3 段，58/58 PASS）。
//! 语义模型＝[`super::gamecache`]（CGameCache 双串键五型分表）——本模块承载引擎容器
//! 机械面（布局/哈希桩/装载门/清空站表），不替代语义模型。
//!
//! 勘误候选（Q8C ①「FUN_6f120694 串 dup」→Storm!#590 串哈希导入桩；FUN_6f220b20
//! 首参＝哈希值非 dup 串）旧证原文不动归归属窗复核；本模块按 EV4 定谳落。

/// 容器类虚表 `0x6f96ffbc`（[vt-4]=COL；vt 写站宿主＝FUN_6f2038c0/FUN_6f1ff220；
/// 姊妹类 vt `0x6f96ffd0` 写站宿主链＝FUN_6f200560——EV4 §③）。
pub const CONTAINER_VT: u32 = 0x6f96_ffbc;
/// COL 标签（`[vt-4]`）。
pub const CONTAINER_VT_COL: u32 = 0x6fa7_62c4;
/// 姊妹类虚表（FUN_6f204aa0 写站值）。
pub const SIBLING_VT: u32 = 0x6f96_ffd0;
/// 姊妹类 COL 标签。
pub const SIBLING_VT_COL: u32 = 0x6fa7_664c;

/// 容器 vt 四槽（EV4 §③；slot0＝委托被调、slot3＝reset 体；全 .text）。
pub const CONTAINER_VT_SLOTS: [(&str, u32); 4] = [
    ("slot0", 0x6f21_b460),
    ("slot1", 0x6f21_b860),
    ("slot2", 0x6f20_82a0),
    ("slot3", 0x6f20_fcd0),
];

/// 容器偏移布局（EV4 §②；find-by-name/装载共用的容器字段）。
pub mod container_layout {
    /// 桶数组基（`[容器+0x1c]`；桶 stride 12、链头在桶内 +8）。
    pub const BUCKETS: u32 = 0x1c;
    /// 掩码（`[容器+0x24]`；-1＝未建表哨兵）。
    pub const MASK: u32 = 0x24;
    /// 桶步长（idx*12）。
    pub const BUCKET_STRIDE: u32 = 12;
    /// 桶内链头偏移。
    pub const CHAIN_HEAD: u32 = 8;
    /// 未建表哨兵值。
    pub const MASK_UNBUILT: i32 = -1;
}

/// record 节点布局（EV4 §②）。
pub mod record_layout {
    /// `[node+4]=hash`（FUN_6f220b20 写站）。
    pub const HASH: u32 = 0x4;
    /// `[node+0x18]=intern 名`（FUN_6f120688=Storm!#507 intern）。
    pub const INTERN_NAME: u32 = 0x18;
}

/// 槽偏移编码（slot `{+0 node,+4 enc_next}` 偏移编码链；FUN_6f22e5c0 槽回收循环与
/// FUN_6f21ae40 内环形 unlink 同形）。
pub mod slot_layout {
    /// slot node 槽。
    pub const NODE: u32 = 0x0;
    /// slot 偏移编码 next 槽。
    pub const ENC_NEXT: u32 = 0x4;
}

/// FUN_6f120694 导入桩（6B `jmp dword ptr [0x6f94e6c0]`）＝Storm!#590 串哈希
/// （E-0304 名表四导入/E-0149 301 哈希用户在档；Q8C「串 dup」读法＝勘误候选归归属窗）。
pub const STORM_HASH_STUB_VA: u32 = 0x6f12_0694;
/// Storm!#590 IAT 槽。
pub const STORM_HASH_IAT_SLOT: u32 = 0x6f94_e6c0;
/// Storm!#507 intern 导入（FUN_6f120688，0xacf）。
pub const INTERN_STORM_507_VA: u32 = 0x6f12_0688;
/// intern 释放原语（FUN_6f1205ce，0xace；旧≠新时释放旧）。
pub const INTERN_RELEASE_VA: u32 = 0x6f12_05ce;
/// find-by-name 串比对导入（FUN_6f120682＝Storm!#509，[node+0x18] 内容比对）。
pub const STRING_COMPARE_STORM_509_VA: u32 = 0x6f12_0682;

/// FUN_6f222f30 find-by-name 决策结果（268B/91 条 ret 4）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FindByNameOutcome {
    /// `[容器+0x24]==-1` 未建表早退返 0。
    TableNotBuilt,
    /// 命中返 node（`node+4==hash` ∧ Storm!#509 串比对 `[node+0x18]` 等值）。
    Hit {
        /// 命中节点 hash（[node+4]）。
        node_hash: u32,
    },
    /// 链 walk 未见。
    Miss,
}

/// find-by-name 决策转录（FUN_6f222f30）：mask=-1 早退 → `hash & [容器+0x24]` 掩码 →
/// `[容器+0x1c]` 桶数组 idx*12 步 +8 链头 → 链 walk（`node+4==hash` ∧ 串比对）。
/// `hash`＝FUN_6f120694(Storm!#590) 串哈希读数（导入桩，算法域 Storm 侧）；`buckets`
/// ＝宿主面桶链（每桶 `(hash, intern 名)` 链序）；`name_matches`＝Storm!#509 串比对
/// 承载（intern 名与 name 等值）。
pub fn find_by_name_walk(
    mask_24: i32,
    hash: u32,
    buckets: &[Vec<(u32, String)>],
    name_matches: impl Fn(&str) -> bool,
) -> FindByNameOutcome {
    if mask_24 == container_layout::MASK_UNBUILT {
        return FindByNameOutcome::TableNotBuilt;
    }
    let idx = (hash & mask_24 as u32) as usize;
    let Some(chain) = buckets.get(idx) else {
        return FindByNameOutcome::Miss;
    };
    for (node_hash, intern_name) in chain {
        if *node_hash == hash && name_matches(intern_name) {
            return FindByNameOutcome::Hit {
                node_hash: *node_hash,
            };
        }
    }
    FindByNameOutcome::Miss
}

/// FUN_6f1fc580 计数前缀条目装载决策结果（234B/78 条）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CountLoadOutcome {
    /// `count>0xffff0` 毒化早退（`[store+0x14]=limit+1`——毒化后越界门恒卡）。
    Poisoned {
        /// 读出的计数。
        count: u32,
        /// 毒化写值（limit+1）。
        poison_0x14: u32,
    },
    /// 越界门 `[store+0x14]>[store+0x10]`（pos>limit）早退。
    PosOverLimit {
        /// store 游标。
        pos: u32,
        /// limit。
        limit: u32,
    },
    /// 逐条装载（读名→hash→find-or-create→payload）。
    Loaded {
        /// 装载条目数。
        count: u32,
    },
}

/// 计数毒化阈（`count > 0xffff0` → 毒化 `[store+0x14]=limit+1`）。
pub const COUNT_POISON_THRESHOLD: u32 = 0xffff0;

/// 计数前缀条目装载决策转录（FUN_6f1fc580；EV4 §② 毒化形）：FUN_6f04d4f0(store,&count)
/// 读 u32 → `count>0xffff0` 毒化 `[store+0x14]=limit+1` 早退 → 逐条
/// FUN_6f04dcb0(store,buf,0x100) 读名 → hash=FUN_6f120694 → FUN_6f221180 find-or-create
/// → FUN_6f206b10 payload 装载（下游三体深体逐句未入档＝沿留）；越界门
/// `[store+0x14]>[store+0x10]` 早退。`pos_0x14`＝装载前 store 游标读数。
pub fn count_load_walk(count: u32, pos_0x14: u32, limit_0x10: u32) -> CountLoadOutcome {
    if count > COUNT_POISON_THRESHOLD {
        return CountLoadOutcome::Poisoned {
            count,
            poison_0x14: limit_0x10.wrapping_add(1),
        };
    }
    if pos_0x14 > limit_0x10 {
        return CountLoadOutcome::PosOverLimit {
            pos: pos_0x14,
            limit: limit_0x10,
        };
    }
    CountLoadOutcome::Loaded { count }
}

/// FUN_6f04d490 store 读 u32 出参形（48B/20 条 ret 4；E-0210 读原语族 job-f 体级
/// 在档命中即引）：FUN_6f04d310(pos,4) ensure → `*out=[[esi+4]−[esi+8]+pos]` →
/// pos+=4 → 返 this。产品承载＝`save::content::prim_va` 读原语族同体族。
pub const STORE_READ_U32_VA: u32 = 0x6f04_d490;

/// FUN_6f220b20 record 建+名 intern 决策（174B/58 条 ret 0x10）：FUN_6f21c100(hash,p3,p4)
/// 建 node → `[node+4]=hash` → FUN_6f1bb540 栈串构造 → `[node+0x18]=intern(name)`：
/// 旧≠新 FUN_6f1205ce(0xace) 释放旧 → FUN_6f120688(0xacf)=Storm!#507 intern 新
/// （EV4 §② 定谳＝FUN_6f120694/建链首参为哈希值；Q8C「串 dup」勘误候选归归属窗）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordInternAction {
    /// 无旧名（新 node）：直接 intern 新名。
    InternNew,
    /// 旧名==新名（同串 intern 命中）：保持不动。
    KeepIntern,
    /// 旧名≠新名：释放旧（FUN_6f1205ce）→ intern 新（FUN_6f120688）。
    ReplaceIntern,
}

/// record 建+名 intern 决策转录。`existing_intern`＝同 node 旧 intern 名读数。
pub fn record_create_intern(existing_intern: Option<&str>, name: &str) -> RecordInternAction {
    match existing_intern {
        None => RecordInternAction::InternNew,
        Some(old) if old == name => RecordInternAction::KeepIntern,
        Some(_) => RecordInternAction::ReplaceIntern,
    }
}

// ===== C27：FUN_6f21ae40 宿主与委托定谳（EV4 §③）=====

/// FUN_6f21ae40 容器清空站表（143B/59 条 ret 4；EV4 §③ 五站实参——回走序首=最后
/// 压栈者；序首 esi 溢出 push 两站实参=1）。`(宿主, 站址, arg)`。
pub const CONTAINER_CLEAR_SITES: [(&str, u32, u32); 5] = [
    ("FUN_6f2038c0(vt 写站宿主)", 0x6f20_38f8, 1),
    ("FUN_6f204aa0", 0x6f20_4ae7, 0),
    ("FUN_6f20bca0(8B 纯包装)", 0x6f20_bca2, 0),
    ("FUN_6f20fcd0(vt slot3 reset 体)", 0x6f20_fcd5, 1),
    ("重载核 FUN_6f21a330", 0x6f21_a4bb, 0),
];

/// arg≠0 unlink 支宿主集（EV4 §③）。
pub const UNLINK_ARM_HOSTS: [&str; 2] = ["FUN_6f2038c0", "FUN_6f20fcd0"];
/// arg==0 委托支宿主集（EV4 §③）。
pub const DELEGATE_ARM_HOSTS: [&str; 3] = ["FUN_6f204aa0", "FUN_6f20bca0", "FUN_6f21a330"];

/// 容器复位宿主面（vt 写站 `[esi]=0x6f96ffbc`＋FUN_6f22e5c0(容器+4)；FUN_6f1ff220
/// 唯一 caller=FUN_6f200560＝姊妹类 vt 写站宿主）。`(宿主, VA)`。
pub const CONTAINER_RESET_HOSTS: [(&str, u32); 2] =
    [("FUN_6f2038c0", 0x6f20_38c0), ("FUN_6f1ff220", 0x6f1f_f220)];

/// 节点池归还 tag（vt 槽0 委托链尾 FUN_6f1205ce(node,`0x6fb834b4`,-2,0)）。
pub const POOL_RETURN_TAG: u32 = 0x6fb8_34b4;
/// 池归还 idx/flag 参数（-2, 0）。
pub const POOL_RETURN_IDX: i32 = -2;
/// 池归还 flag。
pub const POOL_RETURN_FLAG: u32 = 0;

/// FUN_6f21ae40 清空决策结果（EV4 §③）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContainerClearOutcome {
    /// arg≠0：逐条目 unlink 自由链（`[node]=[node+4]=0` 双零＋邻接重链
    /// `[edx]=ecx/[[eax]+4]=[eax+4]`）。
    Unlinked {
        /// unlink 条目数。
        entries: usize,
    },
    /// arg==0：委托容器 vt 槽0（FUN_6f21b460 纯虚派发面：节点自身 vt slot0(0) 递归 →
    /// FUN_6f1205ce(node,0x6fb834b4,-2,0) 池归还；FUN_6f21b460 E8/E9=0、全节 imm32 恰
    /// vt 表项＝纯虚面）。
    Delegated {
        /// 池归还节点数。
        returned: usize,
    },
}

/// FUN_6f21ae40 清空决策转录：arg≠0 → unlink 支；arg==0 → 委托支（容器 vt 槽0）。
/// `node_count`＝容器条目数（宿主面）。
pub fn container_clear_walk(arg: u32, node_count: usize) -> ContainerClearOutcome {
    if arg != 0 {
        ContainerClearOutcome::Unlinked {
            entries: node_count,
        }
    } else {
        ContainerClearOutcome::Delegated {
            returned: node_count,
        }
    }
}

/// FUN_6f22e5c0 槽回收循环（67B/29 条零 call thiscall(`&容器+4`)）：slot 偏移编码链
/// 逐槽回收＋node 池面归零；`[edi+8]` jle 终止门。返回收槽数（宿主面链长）。
pub fn slot_recycle_walk(slot_chain_len: usize) -> usize {
    slot_chain_len
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vt_slots_and_site_table() {
        assert_eq!(CONTAINER_VT_SLOTS.len(), 4);
        assert_eq!(CONTAINER_VT_SLOTS[0].1, 0x6f21_b460);
        assert_eq!(CONTAINER_VT_SLOTS[3].1, 0x6f20_fcd0);
        // 五站实参表：arg≠0 unlink 支恰两站（FUN_6f2038c0/FUN_6f20fcd0）。
        let unlink: Vec<_> = CONTAINER_CLEAR_SITES
            .iter()
            .filter(|(_, _, arg)| *arg != 0)
            .collect();
        assert_eq!(unlink.len(), 2);
        assert_eq!(unlink[0].1, 0x6f20_38f8);
        assert_eq!(unlink[1].1, 0x6f20_fcd5);
        // arg==0 委托支恰三站（含重载核 0x6f21a4bb）。
        let delegate: Vec<_> = CONTAINER_CLEAR_SITES
            .iter()
            .filter(|(_, _, arg)| *arg == 0)
            .collect();
        assert_eq!(delegate.len(), 3);
        assert_eq!(delegate[2].1, 0x6f21_a4bb);
    }

    #[test]
    fn find_by_name_walk_gates() {
        // 未建表哨兵早退。
        assert_eq!(
            find_by_name_walk(-1, 0x1234, &[], |_| true),
            FindByNameOutcome::TableNotBuilt
        );
        // 掩码定位＋hash∧串比对命中。
        let buckets = vec![vec![(0x1234u32, "camp".to_string())], Vec::new()];
        assert_eq!(
            find_by_name_walk(1, 0x1234, &buckets, |n| n == "camp"),
            FindByNameOutcome::Hit { node_hash: 0x1234 }
        );
        // hash 等名不等 / 名等 hash 不等 → Miss。
        assert_eq!(
            find_by_name_walk(1, 0x1234, &buckets, |n| n == "other"),
            FindByNameOutcome::Miss
        );
        assert_eq!(
            find_by_name_walk(1, 0x5678, &buckets, |n| n == "camp"),
            FindByNameOutcome::Miss
        );
    }

    #[test]
    fn count_load_poison_and_oob() {
        // 毒化形：count>0xffff0 → [store+0x14]=limit+1。
        assert_eq!(
            count_load_walk(0xffff1, 0, 0x800),
            CountLoadOutcome::Poisoned {
                count: 0xffff1,
                poison_0x14: 0x801
            }
        );
        assert_eq!(
            count_load_walk(0xffff0, 0, 0x800),
            CountLoadOutcome::Loaded { count: 0xffff0 },
            "阈值取等不毒化"
        );
        // 越界门：pos>limit 早退。
        assert_eq!(
            count_load_walk(4, 0x801, 0x800),
            CountLoadOutcome::PosOverLimit {
                pos: 0x801,
                limit: 0x800
            }
        );
    }

    #[test]
    fn intern_decision_and_clear_arms() {
        assert_eq!(
            record_create_intern(None, "camp"),
            RecordInternAction::InternNew
        );
        assert_eq!(
            record_create_intern(Some("camp"), "camp"),
            RecordInternAction::KeepIntern
        );
        assert_eq!(
            record_create_intern(Some("old"), "camp"),
            RecordInternAction::ReplaceIntern
        );
        assert_eq!(
            container_clear_walk(1, 3),
            ContainerClearOutcome::Unlinked { entries: 3 }
        );
        assert_eq!(
            container_clear_walk(0, 2),
            ContainerClearOutcome::Delegated { returned: 2 }
        );
        assert_eq!(slot_recycle_walk(5), 5);
        assert_eq!(POOL_RETURN_TAG, 0x6fb8_34b4);
        assert_eq!(POOL_RETURN_IDX, -2);
    }
}
