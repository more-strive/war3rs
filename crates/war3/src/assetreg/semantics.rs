//! 请求带语义模型（§⑥s：case2/case8/progress/借用协议/GetOrAdd 核的确定性纯函数转写，E-0159 事实④⑤）。
use super::*;

// ---------------------------------------------------------------------------
// ⑥s 语义模型（E-0159 事实④⑤登记语义的确定性纯函数转写；运行期时序不在
// 证据范围，模型只承诺静态语义）
// ---------------------------------------------------------------------------

/// case2 事件体读方动作（E-0159 事实④：mode==6 空退 / mode==1 在档检查→
/// 失败弹窗 0x200 / 成功 `FUN_6f2b0070(path)` 解析→门
/// `((glue+0x3e0)+0xb0)&3==0`→`FUN_6f2b4c60` 安装）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Case2Action {
    /// mode==6 空退。
    SkipMode6,
    /// 在档检查失败 → 弹窗 0x200。
    PopupMissingFile,
    /// 解析成功但门 `&3 != 0` → 不安装。
    ResolveBlockedByGate,
    /// 过门 → `FUN_6f2b4c60(node)` 安装。
    Install,
}

/// case2 读方语义模型。`mode` 为请求对象 +0x48 域；`file_exists` =
/// `Ordinal_289(0, path, 1)` 在档检查结果；`resolve_gate_low_bits` =
/// `*((glue+0x3e0)+0xb0)` 的低位（&3 判据）。mode 0/3/4 在 case2 体无
/// 登记分支 → `None`。
pub fn case2_read(mode: u32, file_exists: bool, resolve_gate_low_bits: u32) -> Option<Case2Action> {
    match mode {
        6 => Some(Case2Action::SkipMode6),
        1 => Some(if !file_exists {
            Case2Action::PopupMissingFile
        } else if resolve_gate_low_bits & RESOLVE_GATE_MASK != 0 {
            Case2Action::ResolveBlockedByGate
        } else {
            Case2Action::Install
        }),
        _ => None,
    }
}

/// case8 事件体读方动作（E-0159 事实④：mode1=`FUN_6f2afa40(obj+0x10e, sel)`
/// 战役目录〔E-0147 同体〕/mode3=三助手 `FUN_6f2a2010(0x104)/6f2a1ec0(0x104)/
/// 6f2a2130`/mode4=`FUN_6f2ec4e0(obj+0x10e)`〔E-0134 CModelCinematic 面〕）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Case8Action {
    /// mode1 → 战役目录。
    CampaignCatalog,
    /// mode3 → cinematic 预备三助手。
    CinematicPrepare,
    /// mode4 → cinematic 播放。
    CinematicPlay,
}

/// case8 读方语义模型。mode ∉ {1,3,4} → `None`（无登记分支）。
pub fn case8_read(mode: u32) -> Option<Case8Action> {
    match mode {
        1 => Some(Case8Action::CampaignCatalog),
        3 => Some(Case8Action::CinematicPrepare),
        4 => Some(Case8Action::CinematicPlay),
        _ => None,
    }
}

/// 进度选择器映射（E-0159 事实④：`*(glue+0x3f0)+0x1f0` ∈ {0,1,2} →
/// {1,2,3}——活档字节链 `sub eax,0 / jz·dec·jz·dec·jnz / lea esi,[eax+3]`
/// 与 {v→v+1} 等价）。域外输入 → `None`（登记域恰 {0,1,2}）。
pub fn progress_tier(sub_field: u32) -> Option<u32> {
    match sub_field {
        0 => Some(1),
        1 => Some(2),
        2 => Some(3),
        _ => None,
    }
}

/// TRefCnt 借用协议语义模型（E-0159 事实④：窥视体 `node[1]++` 借用、
/// `--==0` 虚析构释放〔vt 槽 0〕；真插入体 0x6f28be80 载荷侧
/// `ff 43 04`/`ff 49 04 75 04 8b 01 ff 10` 逐字节同形）。计数从 0 起
/// （生产体 `c7 47 04 00 00 00 00`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TRefCntBorrow {
    refcount: u32,
    dtor_calls: u32,
}

impl TRefCntBorrow {
    /// 新待办对象（+4 引用计数=0）。
    pub fn new() -> Self {
        Self {
            refcount: 0,
            dtor_calls: 0,
        }
    }

    /// 借用（`++`），返回借后计数。
    pub fn borrow(&mut self) -> u32 {
        self.refcount = self.refcount.wrapping_add(1);
        self.refcount
    }

    /// 释放（`--`）：结果恰为 0 时触发虚析构（返回 true）；从 0 再减按 x86
    /// 回绕≠0 不触发（忠实编译形判据）。
    pub fn release(&mut self) -> bool {
        self.refcount = self.refcount.wrapping_sub(1);
        if self.refcount == 0 {
            self.dtor_calls += 1;
            true
        } else {
            false
        }
    }

    /// 当前计数。
    pub fn refcount(&self) -> u32 {
        self.refcount
    }

    /// 虚析构触发次数。
    pub fn dtor_calls(&self) -> u32 {
        self.dtor_calls
    }
}

/// GetOrAdd 核语义模型（E-0159 事实⑤：五核同构语义的确定性转写）。
///
/// 登记语义：掩码未初始化（`this[9]==-1`）先走 rehash 桩（惰性扩容）→
/// `bucket = hash & this[9]` 掩码寻桶 → 0xc 桶项（`(this.vt+4)` 插入回调
/// 建模为桶项入桶）→ 命中返已有（登记语义不惊动 LRU）→ 新项 LRU 双向链
/// **头插**（`this+8` 链头，~负值哨兵=空链标记，与 E-0143 失效环互反哨兵
/// 同族）。**容量策略未证**（仅「惰性扩容」事实在档）——扩容桶数由构造
/// 参数给定，不作产品断言。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetOrAddModel {
    mask: u32,
    buckets: Vec<Vec<(u32, u32)>>,
    /// LRU 双向链头插序（头在前；空 = 哨兵空链）。
    lru: Vec<u32>,
    rehash_bucket_count: usize,
}

impl GetOrAddModel {
    /// 未初始化态（`this[9]==-1`）；`rehash_bucket_count` 为首次惰性扩容
    /// 桶数（容量策略未证，调用方给定）。
    pub fn uninit(rehash_bucket_count: usize) -> Self {
        assert!(rehash_bucket_count > 0 && rehash_bucket_count.is_power_of_two());
        Self {
            mask: CORE_UNINIT_MASK,
            buckets: Vec::new(),
            lru: Vec::new(),
            rehash_bucket_count,
        }
    }

    fn rehash(&mut self) {
        self.buckets = vec![Vec::new(); self.rehash_bucket_count];
        self.mask = (self.rehash_bucket_count - 1) as u32;
    }

    /// 掩码寻桶取或插：`(value, true)`=新项（已 LRU 头插），`(value,
    /// false)`=命中返已有（LRU 不动）。
    pub fn get_or_add(&mut self, hash: u32, key: u32, value: u32) -> (u32, bool) {
        if self.mask == CORE_UNINIT_MASK {
            self.rehash();
        }
        let idx = (hash & self.mask) as usize;
        if let Some(&(_, v)) = self.buckets[idx].iter().find(|&&(k, _)| k == key) {
            return (v, false);
        }
        self.buckets[idx].push((key, value));
        self.lru.insert(0, key);
        (value, true)
    }

    /// 当前掩码（-1=未初始化）。
    pub fn mask(&self) -> u32 {
        self.mask
    }

    /// LRU 头插序快照（头在前）。
    pub fn lru_head_order(&self) -> &[u32] {
        &self.lru
    }
}
