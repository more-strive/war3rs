//! 全局事件上下文注册表（`glue::evtctx`，AUEvtContext 族；E-0206/E-0228 消费刀，零桥写码窗）。
//!
//! 证据：`docs/evidence/e0206.md`（末层定谳 + 2026-11-13 晚两班增补节：注册站静态全链
//! + 菜单态武装观测 + 装载相位/CGameUI test 相位 TLS 槽 0/13 负结果）+
//! `docs/evidence/e0228.md`（事实④⑤ + 产物 raw 16 件）+ E-0170/E-0176（同表消费
//! 互证：EvtTimer 建柄走查/引擎主循环带站）。静态链零桥投证 8 job（raw
//! `out-20261113042*/05*/p0-e0206-*`，Game.dll sha256 e04d1716… 逐份钉定）。
//!
//! 定谳总览（e0206.md 注册站收口节，逐项循档）：
//!
//! ```text
//! 宿主单例 0x6fbb8800（.data，CRT 动态初始化，映像初值全零）
//!   +0x20  锁组   [8] × 0xc   （构造器 FUN_6f157100；进入/退出 = FUN_6f157840(i)/FUN_6f158460(i)）
//!   +0x80  桶组   [8] × 0xc   （链头域 = 桶对象 +8 ⇒ DAT_6fbb8888 + i*0xc，与全部走查读法对合）
//! 节点 {+8 next, +0xc key, +0x2c state, +0x48 payload}
//! 访问模式双轨：直址站（22 处，全读走查）＝查询族；桶头写方＝成员 this 形
//!   （插入/拆除经 this+4/+8 链域，不触 DAT_6fbb8888 直址 ⇒ 静态零直址写站非矛盾）
//! 生命周期：CRT ctor（FUN_6f002490/6f0025a0，锁组先于桶组）→ 运行期布防/查询/状态
//!   迁移 → atexit 对称拆除（FUN_6f942df0/6f942ec0）
//! ```
//!
//! 运行期观测（E-0228 事实④ + e0206.md 深夜二班节）：菜单态桶链 key=1/2/3 三上下文
//! 全 state=0 武装在位（key=1=boot 序 `FUN_6f057210(0x6f027700,1,3)` 静态直锚运行期
//! 坐实）；装载相位与 CGameUI test 相位 TLS 槽 0/13 恒零、桶链无新增无迁移
//! （e0206.md 深夜二班节）。
//!
//! 结构：
//! - [`targets`]：VA/全局/节点域锚（全部循档）；
//! - [`bucket_index`]/[`walk`]/[`lookup_notify`]/[`state_step`]：桶选/走查/查询分发/
//!   状态机模型（FUN_6f0578d0/6f0582a0/6f0582e0 逐句转录）；
//! - [`clear_chain`]/[`release_node`]/[`ChainSlot`]/[`HostSnapshot`]：清链/摘除归还
//!   模型（FUN_6f058360/6f057130 逐句转录）；
//! - [`sched_pick`]/[`SchedNode`]：调度泵最早到期选择模型（FUN_6f05d5d0
//!   ppuVar2[4] 比较序转录）；
//! - [`ARM_SITES`]：布防站全表（boot+网络带，实参 raw 录入）。
//!
//! **未证处不实现**：FUN_6f057210 实参语义（fn/旗标位映射）、FUN_6f05df90 真体、
//! FUN_6f05b2b0 分发体、key=2/3 布防站、state 1→2 迁移写方、TLS13 链武装触发条件
//! （候选=真实对局 lobby→start 或网络会话，e0206.md 深夜二班节）——一律沿留不猜。

/// 锚族（VA/全局/域，全部 e0206.md 注册站收口节+E-0228 事实④ 在档）。
pub mod targets {
    /// 宿主单例（.data，CRT 动态初始化）。
    pub const HOST_SINGLETON_VA: u32 = 0x6fbb_8800;
    /// 锁组（宿主+0x20，8 项 × 0xc）。
    pub const LOCK_ARRAY_VA: u32 = 0x6fbb_8820;
    /// 桶组（宿主+0x80，8 项 × 0xc；链头域=项+8）。
    pub const BUCKET_ARRAY_VA: u32 = 0x6fbb_8880;
    /// 桶链头基址（= 桶组第 0 项 +8；走查形 `DAT_6fbb8888 + i*0xc`）。
    pub const BUCKET_HEAD_BASE_VA: u32 = 0x6fbb_8888;
    /// 桶数（构造器 `0xc, 8` 实参）。
    pub const BUCKET_COUNT: usize = 8;
    /// 桶/锁项步进。
    pub const ITEM_STRIDE: u32 = 0xc;
    /// 节点域：next。
    pub const NODE_NEXT_OFF: u32 = 0x8;
    /// 节点域：key（走查匹配域）。
    pub const NODE_KEY_OFF: u32 = 0xc;
    /// 节点域：state（0→1→2；2=完成，查询门 ≠2 分发）。
    pub const NODE_STATE_OFF: u32 = 0x2c;
    /// 节点域：payload（FUN_6f057250 读 +0x48 返值）。
    pub const NODE_PAYLOAD_OFF: u32 = 0x48;
    /// TLS 键取值器（`FUN_6f04efb0`；全引擎 per-thread 全局访问器，E-0206）。
    pub const TLS_GETTER_VA: u32 = 0x6f04_efb0;
    /// 锁进入（`FUN_6f157840(index)`）。
    pub const LOCK_ENTER_VA: u32 = 0x6f15_7840;
    /// 锁退出（`FUN_6f158460(index)`）。
    pub const LOCK_EXIT_VA: u32 = 0x6f15_8460;
    /// CRT 动态构造器 A（eh vector ctor iterator ×2 组）。
    pub const CRT_CTOR_A_VA: u32 = 0x6f00_2490;
    /// CRT 动态构造器 B（同构第二份，unwind 标签异）。
    pub const CRT_CTOR_B_VA: u32 = 0x6f00_25a0;
    /// atexit 拆除器 A（eh vector dtor iterator 对称）。
    pub const ATEXIT_DTOR_A_VA: u32 = 0x6f94_2df0;
    /// atexit 拆除器 B。
    pub const ATEXIT_DTOR_B_VA: u32 = 0x6f94_2ec0;
    /// 布防 thunk（`FUN_6f057210`；真体 = [`ARM_BODY_VA`]）。
    pub const ARM_THUNK_VA: u32 = 0x6f05_7210;
    /// 布防真体（`FUN_6f05df90`；语义沿留）。
    pub const ARM_BODY_VA: u32 = 0x6f05_df90;
    /// 默认超时包装（`FUN_6f0571e0`：ctx==0 → 500 否则 1）。
    pub const ARM_DEFAULT_WRAPPER_VA: u32 = 0x6f05_71e0;
    /// AUEvtContext 销毁体（`FUN_6f0571a0`；Ordinal_403 名签实参）。
    pub const CTX_DESTROY_VA: u32 = 0x6f05_71a0;
    /// "AUEvtContext" 名签串 VA（FUN_6f0571a0 第二实参）。
    pub const AUEVTCONTEXT_NAME_VA: u32 = 0x6fb7_b614;
    /// 查询+状态门分发体（`FUN_6f0578d0`：命中且 state≠2 → [`DISPATCH_VA`]）。
    pub const LOOKUP_NOTIFY_VA: u32 = 0x6f05_78d0;
    /// 状态≠2 分发被调（`FUN_6f05b2b0`；体沿留）。
    pub const DISPATCH_VA: u32 = 0x6f05_b2b0;
    /// state==2 谓词（`FUN_6f0582a0`）。
    pub const STATE_IS_DONE_VA: u32 = 0x6f05_82a0;
    /// state 0→1 置位体（`FUN_6f0582e0`）。
    pub const STATE_ARM_SET_VA: u32 = 0x6f05_82e0;
    /// 清链成员（`FUN_6f058360`；caller 唯一 = 摘除 dtor）。
    pub const CLEAR_CHAIN_VA: u32 = 0x6f05_8360;
    /// 摘除 dtor（`FUN_6f057130`；eh vector dtor per-element）。
    pub const RELEASE_DTOR_VA: u32 = 0x6f05_7130;
    /// 宿主析构器（`FUN_6f057070`：+0x80 桶组 + +0x20 锁组对称拆除）。
    pub const HOST_DTOR_VA: u32 = 0x6f05_7070;
    /// 调度泵（`FUN_6f05d5d0`；GetTickCount 时间片 + DAT_6fb598f0 链选最早到期）。
    pub const SCHED_PUMP_VA: u32 = 0x6f05_d5d0;
    /// 调度链头全局（FUN_6f05d5d0 起点读）。
    pub const SCHED_CHAIN_HEAD_VA: u32 = 0x6fb5_98f0;
    /// boot 序布防点（`FUN_6f027fb0+0xfe` = CALL 0x6f057210；实参见 [`ARM_SITES`]）。
    pub const BOOT_ARM_CALL_VA: u32 = 0x6f02_80ae;
    /// boot 序互斥门调用（`MOV ECX,0x6f951d50; CALL FUN_6f155890`；E-0228 事实①）。
    pub const BOOT_MUTEX_GATE_VA: u32 = 0x6f02_7fb0;
    /// 互斥事件名串（"Warcraft III Game Application"；E-0228 事实①）。
    pub const MUTEX_EVENT_NAME_VA: u32 = 0x6f95_1d50;
    /// 引擎主循环带走查站（`FUN_6f05fb10` 体 `&DAT_6fbb8888+(uVar2&7)*0xc`；E-0176 带）。
    pub const MAINLOOP_WALKER_VA: u32 = 0x6f05_fb10;
    /// 直址走查查询族首站（0x6f057 带 21 体族最低站）。
    pub const BAND_QUERY_FIRST_VA: u32 = 0x6f05_7250;
}

/// 节点快照（[`walk`]/[`lookup_notify`] 模型承载；字段循 [`targets`] 节点域）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub addr: u32,
    pub next: u32,
    pub key: u32,
    pub state: u32,
    pub payload: u32,
}

impl Node {
    /// state==2 = 完成谓词（FUN_6f0582a0 `*(this+0x2c)==2`）。
    pub fn is_done(&self) -> bool {
        self.state == 2
    }
}

/// 桶选（FUN_6f0578d0/FUN_6f057250/主循环带走查同式：`key & 7`）。
pub fn bucket_index(key: u32) -> usize {
    (key & 7) as usize
}

/// 桶链头地址（`DAT_6fbb8888 + i*0xc`）。
pub fn bucket_head_va(bucket: usize) -> u32 {
    targets::BUCKET_HEAD_BASE_VA + bucket as u32 * targets::ITEM_STRIDE
}

/// 键匹配走查（FUN_6f0578d0 及全部 22 直址站同形：沿 next、`node.key == key`
/// 命中返节点；链尽（next<1）或读失败返 None。步数上界防环，静态档未证环存在，
/// 防御性上界 24 与运行期探针 walk_bucket 同值）。
pub fn walk_until_key<F>(head: u32, key: u32, mut read_node: F) -> Option<Node>
where
    F: FnMut(u32) -> Option<Node>,
{
    let mut cur = head;
    for _ in 0..24 {
        if cur < 1 {
            return None;
        }
        let Some(node) = read_node(cur) else {
            return None;
        };
        if node.key == key {
            return Some(node);
        }
        cur = node.next;
    }
    None
}

/// 查询+状态门分发结果（FUN_6f0578d0 转录）：
/// 未命中 → `Miss`；命中且 state≠2 → `Dispatch`（真体调 [`targets::DISPATCH_VA`]，
/// 携 param_1/param_2 直通）；命中且 state==2 → `Done`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LookupOutcome {
    Miss,
    Dispatch { node: Node },
    Done { node: Node },
}

/// 查询+状态门（FUN_6f0578d0：锁进入→走查→命中态门→[分发]→锁退出）。
pub fn lookup_notify<F>(key: u32, read_node: F) -> LookupOutcome
where
    F: FnMut(u32) -> Option<Node>,
{
    let head = bucket_head_va(bucket_index(key));
    match walk_until_key(head, key, read_node) {
        None => LookupOutcome::Miss,
        Some(node) if node.state != 2 => LookupOutcome::Dispatch { node },
        Some(node) => LookupOutcome::Done { node },
    }
}

/// 状态机一步（FUN_6f0582e0 转录：仅 0→1；余值原样）。
pub fn state_step(state: u32) -> u32 {
    if state == 0 {
        1
    } else {
        state
    }
}

/// 清链归还中的节点形态（FUN_6f058360/FUN_6f057130 的链域写对）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChainSlot {
    /// 桶对象 +4 域（首节点指针候选；dtor 操作域）。
    pub first: u32,
    /// 桶对象 +8 域（链头；走查读域）。
    pub head: u32,
}

/// 单节点摘除+归还（FUN_6f057130 转录：first≠0 时
/// `*(first+4)` 接收旧 head、first/head 双清零）。
pub fn release_node(slot: &mut ChainSlot) -> Option<(u32, u32)> {
    if slot.first == 0 {
        return None;
    }
    let first = slot.first;
    let old_head = slot.head;
    slot.first = 0;
    slot.head = 0;
    Some((first, old_head))
}

/// 清链（FUN_6f058360 转录：head>0 循环，逐头摘除；返回摘除序节点地址列）。
pub fn clear_chain<F>(slot: &mut ChainSlot, mut read_node: F) -> Vec<u32>
where
    F: FnMut(u32) -> Option<Node>,
{
    let mut freed = Vec::new();
    while slot.head >= 1 {
        let Some(node) = read_node(slot.head) else {
            break;
        };
        freed.push(slot.head);
        if node.next == 0 {
            // 链尾：head 域清零收束（dtor 对偶语义）。
            slot.head = 0;
        } else {
            slot.head = node.next;
        }
    }
    freed
}

/// 调度节点（FUN_6f05d5d0 ppuVar2 链域 +4=到期基准/+5=均值/+6=计数派生）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchedNode {
    pub addr: u32,
    /// ppuVar2[4]：到期/耗时基准（泵比较域）。
    pub basis: u32,
}

/// 泵选择（FUN_6f05d5d0 转录：链遍历取 basis 最小节点；空链 None）。
pub fn sched_pick(nodes: &[SchedNode]) -> Option<&SchedNode> {
    nodes.iter().min_by(|a, b| a.basis.cmp(&b.basis))
}

/// 布防站（raw 伪码实参 raw 录入；参数语义未证域如实标注）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArmSite {
    /// 布防调用所在体。
    pub site: u32,
    /// FUN_6f057210 第一实参（回调地址候选；raw 未定名）。
    pub callback: u32,
    /// 第二实参（raw 录入：boot=1/LTCP=GetTickCount 派生 10s/Shell=DAT 读值）。
    pub arg2: &'static str,
    /// 第三实参（boot=3，余=0）。
    pub arg3: u32,
    /// 存储去向（布防后柄存域；raw 未录者空串）。
    pub stored_at: &'static str,
    /// 后续键查询值（-1=无）。
    pub lookup_key: i32,
}

/// 布防站全表（e0206.md 注册站收口节：boot 站 + 网络带三体；
/// `FUN_6f0291f0` 带与 `FUN_6f84afc0` LTCP 布防体）。
pub const ARM_SITES: [ArmSite; 4] = [
    ArmSite {
        site: 0x6f02_7fb0,
        callback: 0x6f02_7700,
        arg2: "1",
        arg3: 3,
        stored_at: "",
        lookup_key: -1,
    },
    ArmSite {
        site: 0x6f86_49e0,
        callback: 0x6f85_a990,
        arg2: "GetTickCount 派生（+0x17c=+10s/+0x180=+10ms/+0x178=+30s 后取值）",
        arg3: 0,
        stored_at: "this+0x144",
        lookup_key: 4,
    },
    ArmSite {
        site: 0x6f87_5540,
        callback: 0x6f86_e5f0,
        arg2: "DAT_6fbf1558",
        arg3: 0,
        stored_at: "this+0x184",
        lookup_key: 4,
    },
    ArmSite {
        site: 0x6f84_afc0,
        callback: 0,
        arg2: "",
        arg3: 0,
        stored_at: "this+0x6b0（AULocalGameAd_NetProviderLTCP 对象）",
        lookup_key: -1,
    },
];

/// 菜单态观测锚（E-0228 事实④）：桶→(键，state) 集合。
pub const MENU_IDLE_BUCKETS: [(usize, u32, u32); 3] = [(1, 1, 0), (2, 2, 0), (3, 3, 0)];

#[cfg(test)]
mod tests {
    use super::*;

    fn node(addr: u32, next: u32, key: u32, state: u32) -> Node {
        Node {
            addr,
            next,
            key,
            state,
            payload: 0,
        }
    }

    #[test]
    fn bucket_index_matches_walk_formula() {
        // 走查式 `key & 7`：boot 键 1→桶 1、网络键 4→桶 4（E-0228 事实④/布防站）。
        assert_eq!(bucket_index(1), 1);
        assert_eq!(bucket_index(4), 4);
        assert_eq!(bucket_index(0x4009_0064), 4); // 观察键族（E-0101 类别键 0x64 尾）&7=4
        assert_eq!(bucket_head_va(1), targets::BUCKET_HEAD_BASE_VA + 0xc);
    }

    #[test]
    fn walk_miss_and_hit() {
        let table: Vec<Node> = vec![node(0x1000, 0x2000, 7, 0), node(0x2000, 0, 9, 2)];
        let read = |a: u32| table.iter().find(|n| n.addr == a).cloned();
        assert_eq!(walk_until_key(0x1000, 9, read).unwrap().addr, 0x2000);
        assert_eq!(walk_until_key(0x1000, 5, read), None);
        assert_eq!(walk_until_key(0, 5, read), None);
    }

    #[test]
    fn lookup_notify_gate_transcript() {
        // FUN_6f0578d0 门：state≠2 分发 / ==2 Done / 未命中 Miss。
        // 链址从桶 4 头起（bucket_head_va(4)），read_node 按真实链址供节点。
        let head = bucket_head_va(4);
        let second = head + 0x40;
        let table: Vec<Node> = vec![
            node(head, second, 4, 0),
            node(second, 0, 4, 2),
            // 异桶干扰项：键 4 不得落桶 0 链。
            node(bucket_head_va(0), 0, 4, 0),
        ];
        let read = |a: u32| table.iter().find(|n| n.addr == a).cloned();
        assert_eq!(
            lookup_notify(4, |a| read(a)),
            LookupOutcome::Dispatch {
                node: node(head, second, 4, 0)
            }
        );
        // state==2 链尾 → Done。
        let table2: Vec<Node> = vec![node(head, 0, 4, 2)];
        let read2 = |a: u32| table2.iter().find(|n| n.addr == a).cloned();
        assert_eq!(
            lookup_notify(4, |a| read2(a)),
            LookupOutcome::Done {
                node: node(head, 0, 4, 2)
            }
        );
        // 空桶 → Miss。
        let read3 = |_: u32| None;
        assert_eq!(lookup_notify(5, read3), LookupOutcome::Miss);
    }

    #[test]
    fn state_step_zero_to_one_only() {
        // FUN_6f0582e0：仅 0→1；1/2 原样。
        assert_eq!(state_step(0), 1);
        assert_eq!(state_step(1), 1);
        assert_eq!(state_step(2), 2);
    }

    #[test]
    fn release_node_and_clear_chain() {
        let mut slot = ChainSlot {
            first: 0x10,
            head: 0x1000,
        };
        let table: Vec<Node> = vec![node(0x1000, 0x2000, 1, 0), node(0x2000, 0, 2, 0)];
        let read = |a: u32| table.iter().find(|n| n.addr == a).cloned();
        assert_eq!(release_node(&mut slot), Some((0x10, 0x1000)));
        assert_eq!(slot, ChainSlot { first: 0, head: 0 });
        // 清链（FUN_6f058360 序：头→尾）。
        let mut slot2 = ChainSlot {
            first: 0,
            head: 0x1000,
        };
        assert_eq!(clear_chain(&mut slot2, read), vec![0x1000, 0x2000]);
        assert_eq!(slot2.head, 0);
    }

    #[test]
    fn sched_pick_earliest_basis() {
        let nodes = vec![
            SchedNode {
                addr: 0xa,
                basis: 300,
            },
            SchedNode {
                addr: 0xb,
                basis: 100,
            },
            SchedNode {
                addr: 0xc,
                basis: 200,
            },
        ];
        assert_eq!(sched_pick(&nodes).map(|n| n.addr), Some(0xb));
        assert_eq!(sched_pick(&[]), None);
    }

    #[test]
    fn arm_sites_table_shape() {
        // boot 站三实参 raw 形（0x6f027700,1,3）+ 网络 4 键查询对。
        assert_eq!(ARM_SITES.len(), 4);
        assert_eq!(ARM_SITES[0].callback, 0x6f02_7700);
        assert_eq!(ARM_SITES[0].arg3, 3);
        assert_eq!(ARM_SITES[1].lookup_key, 4);
        assert_eq!(ARM_SITES[2].lookup_key, 4);
    }

    #[test]
    fn menu_idle_anchor_shape() {
        // E-0228 事实④：桶 1/2/3 持键 1/2/3 全 state 0。
        assert_eq!(MENU_IDLE_BUCKETS, [(1, 1, 0), (2, 2, 0), (3, 3, 0)]);
    }
}
