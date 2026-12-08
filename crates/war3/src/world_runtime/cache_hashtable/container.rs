//! E-0319 增补 Q8B-EV4 §②③＋Q8B-EV5 §②③：gamecache 引擎哈希容器布局、RTTI、slot1/slot2、
//! 首建/自动倍增扩容与清空域（契约 C26/C27＋C32/C33；2026-12-08 Q8B-W3/Q8B-W4 纯消费写码窗）。
//!
//! 证据锚：`docs/evidence/e0319.md` 增补（Q8B-EV4/Q8B-EV5）＋
//! `evidence/summaries/e0319q8d-ev4-static.txt`（B2/B3 段，58/58 PASS）＋
//! `evidence/summaries/e0319q8e-ev5-static.txt`（G2/G3 段，52/52 PASS）。
//! 语义模型＝[`super::gamecache`]（CGameCache 双串键五型分表）、三层缓存布局与新格式读写镜像
//! ＝[`super::campaign_store`]——本模块承载引擎哈希容器机械面。
//!
//! 勘误候选（Q8C ①「FUN_6f120694 串 dup」→Storm!#590 串哈希导入桩；FUN_6f220b20
//! 首参＝哈希值非 dup 串）旧证原文不动归归属窗复核；本模块按 EV4/EV5 定谳落。

/// 容器类虚表 `0x6f96ffbc`（RTTI = `.?AV?$TSHashTable@UCampaignDataReg@@VHASHKEY_STRIPACKED@@@@`；
/// [vt-4]=COL；vt 写站宿主＝FUN_6f2038c0/FUN_6f1ff220；姊妹类 vt `0x6f96ffd0` =
/// `.?AVCGameCacheManager@@`——EV4 §③＋EV5 §②）。
pub const CONTAINER_VT: u32 = 0x6f96_ffbc;
/// COL 标签（`[vt-4]`）。
pub const CONTAINER_VT_COL: u32 = 0x6fa7_62c4;
/// 容器类 RTTI 修饰名（EV5 G2 定名）。
pub const CONTAINER_RTTI: &str = ".?AV?$TSHashTable@UCampaignDataReg@@VHASHKEY_STRIPACKED@@@@";
/// 姊妹类虚表（`CGameCacheManager`；FUN_6f204aa0 写站值）。
pub const SIBLING_VT: u32 = 0x6f96_ffd0;
/// 姊妹类 COL 标签。
pub const SIBLING_VT_COL: u32 = 0x6fa7_664c;
/// 姊妹类 RTTI 修饰名（EV5 G2 定名）。
pub const SIBLING_RTTI: &str = ".?AVCGameCacheManager@@";
/// `CGameCacheManager` 五级单继承链（均基偏移 `+0x0`；EV5 G2）。
pub const GAME_CACHE_MANAGER_BASES: [&str; 5] = [
    ".?AVCGameCacheManager@@",
    ".?AVCAgentWar3@@",
    ".?AVCAgent@@",
    ".?AVCObserver@@",
    ".?AVTRefCnt@@",
];
/// `CampaignDataReg` 节点虚表（EV5 G2）。
pub const CAMPAIGN_DATA_REG_VT: u32 = 0x6f96_fe8c;
/// `CampaignDataReg` COL 标签。
pub const CAMPAIGN_DATA_REG_COL: u32 = 0x6fa7_6228;
/// `CampaignDataReg` RTTI 修饰名。
pub const CAMPAIGN_DATA_REG_RTTI: &str = ".?AUCampaignDataReg@@";
/// `CampaignDataReg` 虚表 slot0。
pub const CAMPAIGN_DATA_REG_SLOT0: u32 = 0x6f20_92f0;
/// `CampaignDataReg` 基体字节大小（`add eax, 0x48`）。
pub const CAMPAIGN_DATA_REG_BASE_SIZE: u32 = 0x48;
/// 内嵌 `TSHashTable<MissionDataReg, HASHKEY_STRIPACKED>` 虚表（EV5 G2）。
pub const MISSION_TABLE_VT: u32 = 0x6f96_fe78;
/// 内嵌 Mission 表 COL 标签。
pub const MISSION_TABLE_COL: u32 = 0x6fa7_61e0;
/// 内嵌 Mission 表 RTTI 修饰名。
pub const MISSION_TABLE_RTTI: &str = ".?AV?$TSHashTable@UMissionDataReg@@VHASHKEY_STRIPACKED@@@@";
/// 内嵌 Mission 表四虚槽 `[slot0, slot1, slot2, slot3]`。
pub const MISSION_TABLE_SLOTS: [u32; 4] = [0x6f21_b5a0, 0x6f21_bd80, 0x6f20_83c0, 0x6f20_fe50];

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
/// pos+=4 → 返 this。产品承载＝`save::content::prim_va::FN_READ_U32_OUT` 单源。
pub const STORE_READ_U32_VA: u32 = crate::save::content::prim_va::FN_READ_U32_OUT;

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

// ===== C32：slot2 scalar deleting dtor（FUN_6f2082a0）＋ slot1 NewNode（FUN_6f21b860）=====

/// 容器 `slot2 = FUN_6f2082a0`（43B/18 条 `ret 4`；标准 MSVC scalar deleting dtor）。
pub const FN_CONTAINER_SCALAR_DTOR: u32 = 0x6f20_82a0;
/// `Storm!#403` 释放 tag 字面量 `"delete"` VA（`0x6f950b70`）。
pub const DELETE_TAG_STR_VA: u32 = 0x6f95_0b70;
/// 容器 `slot1 = FUN_6f21b860`（221B/81 条 `ret 0xc`；`NewNode(bucket, extra, flags)`）。
pub const FN_CAMPAIGN_NEW_NODE: u32 = 0x6f21_b860;
/// 内嵌 `TSHashTable<MissionDataReg>` 构造体 `FUN_6f1ff520`（118B/30 条）。
pub const FN_MISSION_TABLE_CTOR: u32 = 0x6f1f_f520;
/// 内嵌表链偏移重置体 `FUN_6f22e7a0`（`FUN_6f1ff520` 内 `cmp [esi+4],0x10` 不等支）。
pub const FN_MISSION_TABLE_LINK_RESET: u32 = 0x6f22_e7a0;
/// `Storm!#401` 分配导入桩 `FUN_6f120628`。
pub const STORM_401_ALLOC_VA: u32 = 0x6f12_0628;
/// `FUN_6f21b860` 零初分配强制位（`or eax, 8`）。
pub const NEW_NODE_ALLOC_ZERO_FLAG: u32 = 8;
/// `FUN_6f21b860` 分配 tag 串（与 [`POOL_RETURN_TAG`] 同址 `0x6fb834b4`＝`".?AUCampaignDataReg@@"`）。
pub const CAMPAIGN_ALLOC_TAG_VA: u32 = POOL_RETURN_TAG;
/// `FUN_6f1ff520` 写入的内嵌表链偏移值（`[esi+4] = 0x10`，初装哨兵 `0xdddddddd`）。
pub const MISSION_TABLE_LINK_OFFSET: u32 = 0x10;

/// `FUN_6f2082a0` scalar deleting dtor 决策结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScalarDeletingDtorOutcome {
    /// 始终先调析构体 `FUN_6f2038c0`。
    pub dtor_body_called: bool,
    /// `(deleting_flags & 1) != 0 && this_nonnull` 时调 `Storm!#403(this, "delete", -1, 0)`。
    pub storm_free_called: bool,
}

/// `FUN_6f2082a0`（43B/18 条 `ret 4`）逐句转录：
/// `call FUN_6f2038c0` → `test byte [ebp+8], 1` ∧ `this != 0` →
/// `Storm!#403(this, "delete" 0x6f950b70, -1, 0)` → 返 `this`。
pub fn scalar_deleting_dtor_walk(
    this_nonnull: bool,
    deleting_flags: u32,
) -> ScalarDeletingDtorOutcome {
    ScalarDeletingDtorOutcome {
        dtor_body_called: true,
        storm_free_called: (deleting_flags & 1) != 0 && this_nonnull,
    }
}

/// `FUN_6f21b860` 调用 `Storm!#401` 实参计算结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewNodeAllocParams {
    /// `extra_bytes + 0x48`（`CampaignDataReg` 基体 `0x48`B）。
    pub total_bytes: u32,
    /// `0x6fb834b4`（`".?AUCampaignDataReg@@"`）。
    pub tag_va: u32,
    /// 固定 `-2`。
    pub line_arg: i32,
    /// `alloc_flags | 8`（强制零初）。
    pub effective_flags: u32,
}

/// `FUN_6f21b860` 分配实参计算（`0x6f21b863..0x6f21b87b`）。
pub fn campaign_new_node_alloc_params(extra_bytes: u32, alloc_flags: u32) -> NewNodeAllocParams {
    NewNodeAllocParams {
        total_bytes: extra_bytes.wrapping_add(CAMPAIGN_DATA_REG_BASE_SIZE),
        tag_va: CAMPAIGN_ALLOC_TAG_VA,
        line_arg: POOL_RETURN_IDX,
        effective_flags: alloc_flags | NEW_NODE_ALLOC_ZERO_FLAG,
    }
}

/// `FUN_6f21b860` 节点初始化状态快照（含 `FUN_6f1ff520` 内嵌 Mission 表与 `+0x44=0`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CampaignNodeInit {
    /// 节点 `vt = 0x6f96fe8c`（`.?AUCampaignDataReg@@`）。
    pub node_vt: u32,
    /// 内嵌 `+0x1c` Mission 表 `vt = 0x6f96fe78`。
    pub mission_table_vt: u32,
    /// 内嵌表链偏移 `+4 = 0x10`。
    pub mission_link_offset: u32,
    /// 内嵌表空链哨兵 `not(&+8)`（由 `mission_table_base + 8` 按位取反）。
    pub mission_empty_sentinel: u32,
    /// 内嵌表未建表掩码 `+0x24 = -1`。
    pub mission_mask: i32,
    /// `[node+0x44] = 0`（`mission_count` 初值）。
    pub mission_count: u32,
}

/// `FUN_6f21b860` 分配成功后的节点初始化＋桶**头插**模型：
/// 节点清 `+8..+0x18`、写 `vt 0x6f96fe8c`、调 `FUN_6f1ff520(&+0x1c)`、置 `[+0x44]=0`，
/// 若 `node_id` 已在桶中先 unlink，再头插到 `bucket[0]`。
pub fn campaign_new_node_head_insert(
    alloc_ok: bool,
    node_id: u32,
    mission_table_addr: u32,
    bucket: &mut Vec<u32>,
) -> Option<CampaignNodeInit> {
    if !alloc_ok {
        return None;
    }
    if let Some(pos) = bucket.iter().position(|&id| id == node_id) {
        bucket.remove(pos);
    }
    bucket.insert(0, node_id);
    Some(CampaignNodeInit {
        node_vt: CAMPAIGN_DATA_REG_VT,
        mission_table_vt: MISSION_TABLE_VT,
        mission_link_offset: MISSION_TABLE_LINK_OFFSET,
        mission_empty_sentinel: !(mission_table_addr.wrapping_add(8)),
        mission_mask: container_layout::MASK_UNBUILT,
        mission_count: 0,
    })
}

// ===== C33（哈希表首建 4 桶与自动倍增重哈希门：FUN_6f21c100/6f219b90/6f21fca0/6f21c880/6f221180）=====

/// `TSHashTable<CampaignDataReg>::InternalNew`（156B/64 条 `ret 0xc`）。
pub const FN_CAMPAIGN_INTERNAL_NEW: u32 = 0x6f21_c100;
/// 首建 4 桶初始化体 `FUN_6f219b90`（85B/36 条：`mask=3`、`FUN_6f22a2f0(+0x14, 4)`、
/// 桶 stride `0xc`、链偏移 8＋`not` 哨兵）。
pub const FN_CAMPAIGN_INIT_BUCKETS: u32 = 0x6f21_9b90;
/// 桶数组分配体 `FUN_6f22a2f0`。
pub const FN_BUCKET_ARRAY_RESERVE: u32 = 0x6f22_a2f0;
/// 自动倍增重哈希门 `FUN_6f21fca0`（137B/53 条 `ret 4`）。
pub const FN_CAMPAIGN_REHASH_CHECK: u32 = 0x6f21_fca0;
/// 倍增重哈希执行体 `FUN_6f216bb0(mask*2 + 2)`。
pub const FN_CAMPAIGN_GROW_REHASH: u32 = 0x6f21_6bb0;
/// `TSHashTable<MissionDataReg>::New`（174B/58 条 `ret 0x10`，与 `FUN_6f220b20` 同构）。
pub const FN_MISSION_NEW: u32 = 0x6f22_1180;
/// `TSHashTable<MissionDataReg>::InternalNew`（156B/64 条 `ret 0xc`，`FUN_6f21c100` 特化）。
pub const FN_MISSION_INTERNAL_NEW: u32 = 0x6f21_c880;
/// Mission 表首建 4 桶体 `FUN_6f21a010`。
pub const FN_MISSION_INIT_BUCKETS: u32 = 0x6f21_a010;
/// Mission 表自动倍增重哈希门 `FUN_6f220360`。
pub const FN_MISSION_REHASH_CHECK: u32 = 0x6f22_0360;
/// Mission 表 `vt+4` `NewNode`（分配 `0xf8`B `MissionDataReg`）。
pub const FN_MISSION_NEW_NODE: u32 = 0x6f21_bd80;

/// 首建桶数（`push 4`）。
pub const HASH_INIT_BUCKET_COUNT: u32 = 4;
/// 首建掩码（`mov dword ptr [esi + 0x24], 3`）。
pub const HASH_INIT_MASK: u32 = 3;
/// 重哈希掩码上限（`cmp edi, 0x1fff; jb` → `0x1fff` = 8192 桶止扩）。
pub const HASH_MAX_MASK: u32 = 0x1fff;
/// 压力计数偏移（`[this + 0x10]`）。
pub const HASH_PRESSURE_OFFSET: u32 = 0x10;
/// 每次扩容检测的压力衰减步长（`cmp eax, 3; jbe -> 0; else add eax, -3`）。
pub const HASH_PRESSURE_DECAY: u32 = 3;
/// 压力触发阈值（`cmp [edx+0x10], 0xd; ja grow` → 严格 `> 13`，即达到 `14` 触发倍增）。
pub const HASH_CHAIN_GROW_THRESHOLD: u32 = 0xd;

/// `FUN_6f21fca0` 扩容门决策结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RehashCheckOutcome {
    /// `mask >= 0x1fff`（已达 8192 桶上限）直接返 0 止扩，**不衰减压力计数**。
    AtMaxCapacity,
    /// 遍历桶链后压力计数 `<= 13`，未触发扩容（返回更新后的 `[+0x10]`）。
    NoGrow {
        /// 更新后的压力计数。
        pressure_10: u32,
    },
    /// 遍历桶链时压力计数突破 `> 13`：清零 `[+0x10]` 并触发 `FUN_6f216bb0(mask*2 + 2)`。
    Grew {
        /// 传入 `FUN_6f216bb0` 的新桶数（`mask * 2 + 2`）。
        new_bucket_count: u32,
        /// 倍增后的新掩码（`new_bucket_count - 1`）。
        new_mask: u32,
    },
}

/// `FUN_6f21fca0`（137B/53 条 `ret 4`）自动倍增重哈希门逐句转录：
/// ①`mask >= 0x1fff`（无符号 `cmp/jb`）→ 直接返 0 止扩（不改 `pressure`）；
/// ②`pressure = pressure.saturating_sub(3)`（`<=3` 钳 0，否则减 3）；
/// ③遍历目标桶链每步 `pressure += 1`：一旦 `pressure > 13`（`ja`），立刻置 `pressure = 0`
/// 并请求 `FUN_6f216bb0(mask * 2 + 2)` 倍增返 1；
/// ④链走完未超 `13` 返 0。
pub fn hash_rehash_check(
    mask: u32,
    pressure_10: &mut u32,
    bucket_chain_len: usize,
) -> RehashCheckOutcome {
    if mask >= HASH_MAX_MASK {
        return RehashCheckOutcome::AtMaxCapacity;
    }
    *pressure_10 = pressure_10.saturating_sub(HASH_PRESSURE_DECAY);
    for _ in 0..bucket_chain_len {
        *pressure_10 = pressure_10.wrapping_add(1);
        if *pressure_10 > HASH_CHAIN_GROW_THRESHOLD {
            *pressure_10 = 0;
            let new_bucket_count = mask.wrapping_mul(2).wrapping_add(2);
            return RehashCheckOutcome::Grew {
                new_bucket_count,
                new_mask: new_bucket_count.wrapping_sub(1),
            };
        }
    }
    RehashCheckOutcome::NoGrow {
        pressure_10: *pressure_10,
    }
}

/// `FUN_6f21c100` / `FUN_6f21c880` 单次 `InternalNew` 桶定位与扩容步进状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InternalNewPlan {
    /// 是否由 `mask == -1` 触发了首建 4 桶（`mask = 3`）。
    pub initialized_four_buckets: bool,
    /// 初算桶下标（`hash & mask_before`）。
    pub initial_bucket_idx: u32,
    /// `FUN_6f21fca0` 扩容门结果。
    pub rehash: RehashCheckOutcome,
    /// 最终入桶下标（若发生扩容，按 `hash & new_mask` 重算）。
    pub final_bucket_idx: u32,
    /// 步进后容器掩码。
    pub final_mask: u32,
}

/// `FUN_6f21c100` / `FUN_6f21c880` 前半核心步进逐句转录：
/// ①`mask == -1` → 首建 4 桶置 `mask = 3`；
/// ②`idx = hash & mask` → 调 `FUN_6f21fca0(idx)`（压力衰减 3 / 链长遍历 >13 触发倍增）；
/// ③若返回 `Grew` 则用新掩码重算 `idx = hash & new_mask`；随后调用方经 `vt+4` 建节点并
/// 挂入表级全节点双链 `[this+8]`。
pub fn hash_internal_new_step(
    mask_24: &mut i32,
    pressure_10: &mut u32,
    hash: u32,
    bucket_chain_len: impl FnOnce(u32) -> usize,
) -> InternalNewPlan {
    let initialized_four_buckets = if *mask_24 == container_layout::MASK_UNBUILT {
        *mask_24 = HASH_INIT_MASK as i32;
        true
    } else {
        false
    };
    let mask_before = *mask_24 as u32;
    let initial_bucket_idx = hash & mask_before;
    let chain_len = bucket_chain_len(initial_bucket_idx);
    let rehash = hash_rehash_check(mask_before, pressure_10, chain_len);
    let (final_mask, final_bucket_idx) = match rehash {
        RehashCheckOutcome::Grew { new_mask, .. } => {
            *mask_24 = new_mask as i32;
            (new_mask, hash & new_mask)
        }
        RehashCheckOutcome::AtMaxCapacity | RehashCheckOutcome::NoGrow { .. } => {
            (mask_before, initial_bucket_idx)
        }
    };
    InternalNewPlan {
        initialized_four_buckets,
        initial_bucket_idx,
        rehash,
        final_bucket_idx,
        final_mask,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c32_rtti_scalar_dtor_and_new_node() {
        assert_eq!(
            CONTAINER_RTTI,
            ".?AV?$TSHashTable@UCampaignDataReg@@VHASHKEY_STRIPACKED@@@@"
        );
        assert_eq!(SIBLING_RTTI, ".?AVCGameCacheManager@@");
        assert_eq!(GAME_CACHE_MANAGER_BASES.len(), 5);
        assert_eq!(CAMPAIGN_DATA_REG_VT, 0x6f96_fe8c);
        assert_eq!(MISSION_TABLE_VT, 0x6f96_fe78);
        assert_eq!(
            MISSION_TABLE_SLOTS,
            [0x6f21_b5a0, 0x6f21_bd80, 0x6f20_83c0, 0x6f20_fe50]
        );

        // slot2 FUN_6f2082a0：bit0 & nonnull 才 Storm!#403 释放。
        assert_eq!(
            scalar_deleting_dtor_walk(true, 1),
            ScalarDeletingDtorOutcome {
                dtor_body_called: true,
                storm_free_called: true
            }
        );
        assert_eq!(
            scalar_deleting_dtor_walk(true, 0),
            ScalarDeletingDtorOutcome {
                dtor_body_called: true,
                storm_free_called: false
            }
        );
        assert_eq!(
            scalar_deleting_dtor_walk(false, 1),
            ScalarDeletingDtorOutcome {
                dtor_body_called: true,
                storm_free_called: false
            }
        );

        // slot1 FUN_6f21b860：分配参数与桶头插。
        let p = campaign_new_node_alloc_params(0x10, 0);
        assert_eq!(p.total_bytes, 0x58);
        assert_eq!(p.tag_va, 0x6fb8_34b4);
        assert_eq!(p.line_arg, -2);
        assert_eq!(p.effective_flags, 8);
        let mut bucket = vec![10, 20];
        let init = campaign_new_node_head_insert(true, 30, 0x1000_001c, &mut bucket).unwrap();
        assert_eq!(bucket, vec![30, 10, 20]);
        assert_eq!(init.node_vt, CAMPAIGN_DATA_REG_VT);
        assert_eq!(init.mission_table_vt, MISSION_TABLE_VT);
        assert_eq!(init.mission_link_offset, 0x10);
        assert_eq!(init.mission_empty_sentinel, !(0x1000_001c + 8));
        assert_eq!(init.mission_mask, -1);
        assert_eq!(init.mission_count, 0);
        assert!(campaign_new_node_head_insert(false, 40, 0, &mut bucket).is_none());
    }

    #[test]
    fn c33_init_four_buckets_and_pressure_rehash() {
        // 首建 4 桶（mask=-1 -> 3），空桶链压力 0 不扩容。
        let mut mask = -1i32;
        let mut pressure = 0u32;
        let p0 = hash_internal_new_step(&mut mask, &mut pressure, 0x15, |_| 0);
        assert!(p0.initialized_four_buckets);
        assert_eq!(p0.initial_bucket_idx, 1);
        assert_eq!(p0.final_mask, 3);
        assert_eq!(p0.rehash, RehashCheckOutcome::NoGrow { pressure_10: 0 });

        // 链长 13 刚好不扩容，压力变为 13。
        assert_eq!(
            hash_rehash_check(3, &mut pressure, 13),
            RehashCheckOutcome::NoGrow { pressure_10: 13 }
        );
        assert_eq!(pressure, 13);

        // 下次插入前衰减 3（13->10），遇链长 4 即 10+4=14>13 触发倍增（4->8 桶，mask 3->7），压力清 0。
        let p1 = hash_internal_new_step(&mut mask, &mut pressure, 0x05, |_| 4);
        assert!(!p1.initialized_four_buckets);
        assert_eq!(p1.initial_bucket_idx, 1);
        assert_eq!(
            p1.rehash,
            RehashCheckOutcome::Grew {
                new_bucket_count: 8,
                new_mask: 7
            }
        );
        assert_eq!(p1.final_mask, 7);
        assert_eq!(
            p1.final_bucket_idx, 5,
            "扩容后按新掩码重算 idx = 0x5 & 7 = 5"
        );
        assert_eq!(pressure, 0);

        // 达 8192 桶上限（mask = 0x1fff）止扩且保留压力不变。
        let mut max_pressure = 9u32;
        assert_eq!(
            hash_rehash_check(0x1fff, &mut max_pressure, 50),
            RehashCheckOutcome::AtMaxCapacity
        );
        assert_eq!(max_pressure, 9);
    }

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
