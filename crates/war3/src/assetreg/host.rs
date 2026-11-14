//! 版本化名注册表运行期对象模型（§⑧：RegistryHost/RegistryNode/负缓存/双池对象/CustomSkinGate/InstallSite——形状对齐 §① 静态契约）。
use super::*;

// ---------------------------------------------------------------------------
// ⑧ 版本化名注册表运行期对象模型（E-0157 认领刀：宿主/桶/节点形状对齐 §①
//    静态契约 + 负缓存语义（E-0151 §④/E-0156 ①）+ CustomSkin 域门
//    （E-0147 §①）+ 双池分配对象模型（E-0147 §②/E-0149 §②）+ 内容安装点
//    三站语义（E-0147 §①）+ GetOrAdd 语义复用 §⑥。
//    契约粒度 = 在档登记面：节点 intern 名/值串以 String 承载（原版存
//    Ordinal_507 intern 柄，E-0149 §③）；哈希由注入函数给定（Ordinal_590
//    算法未证——E-0149 仅登记调用目标 [`HASH_CALL_TARGET`]，模型语义与
//    具体哈希函数无关）。运行期时序（注册执行/装载执行）不在证据范围。
// ---------------------------------------------------------------------------

/// 节点查询结果（解析器判据 `node+0x1c != 0 才返值`，E-0147 §①/E-0151 §④）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeQuery<'a> {
    /// 命中且值非零 → 返 intern 值串。
    Hit(&'a str),
    /// 命中负条目（`+0x1c == 0`）——查询按 miss 处理。
    Negative,
    /// 未命中。
    Miss,
}

/// 注册表节点（桶内载荷；E-0147 §① 布局 {+4 hash, +0x18 名, +0x1c 值串}）。
///
/// `value = None` 即原版值 intern 柄 0 = **负条目**（E-0156 ① 终定案）；
/// 负条目唯一插入方 = 播放核装载失败路径 [`FN_INPLACE_INSERT`]（E-0151 §④）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryNode {
    /// `node+4`（Ordinal_590(名) 产物；算法未证，模型按注入值承载）。
    pub hash: u32,
    /// `node+0x18` intern 名。
    pub name: String,
    /// `node+0x1c` intern 值串；`None` = 负条目（柄 0）。
    pub value: Option<String>,
}

/// GetOrAdd 核命中形态（E-0159 事实⑤：命中返已有〔LRU 不动〕/ 新项头插）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeInsert {
    /// 命中返已有。
    Existing,
    /// 新项（LRU 双向链头插，[`CORE_LRU_HEAD_FIELD`] 链头）。
    Fresh,
}

/// 版本化名注册表宿主运行期对象模型（E-0147 §①：+0x8 计数 / +0x1c 桶基 /
/// +0x24 掩码 / +0x28 池谓词；GetOrAdd 核语义 = E-0159 事实⑤）。
///
/// 桶项步长 [`BUCKET_STRIDE`]（0xc）；掩码未初始化哨兵
/// [`CORE_UNINIT_MASK`]（-1 → 先走 rehash 桩 = 惰性扩容）；LRU 头插/
/// 命中返已有与 §⑥ [`GetOrAddModel`] 同语义（本模型承载具名节点形状）。
/// **容量策略未证**（E-0159 事实⑤同注）：扩容桶数由构造给定，不作断言。
#[derive(Debug, Clone)]
pub struct RegistryHost {
    /// `+0x24` 掩码（`-1` = 未初始化）。
    mask: u32,
    /// `+0x1c` 桶基（每桶 Vec = 0xc 桶项链的模型承载）。
    buckets: Vec<Vec<RegistryNode>>,
    /// `+0x8` 计数（grow 判据域）。
    count: u32,
    /// `+0x28` 池谓词字（bit22 = [`POOL_SELECT_BIT`]，构造期由
    /// [`FN_CDATAMGR_CTOR`] 置位，E-0156 ⑤）。
    pool_flags: u32,
    /// LRU 头插序（`this+8` 链头域语义，[`CORE_LRU_HEAD_FIELD`]；~负值
    /// 哨兵=空链）。
    lru: Vec<String>,
    /// 惰性扩容桶数（容量策略未证，构造给定）。
    rehash_bucket_count: usize,
}

impl RegistryHost {
    /// 未初始化态（`+0x24 == -1`；池谓词字清零——bit22 由 CDataMgr
    /// 构造期置位，模型侧由 [`RegistryHost::construct_cdatamgr`] 表达）。
    pub fn uninit(rehash_bucket_count: usize) -> Self {
        assert!(rehash_bucket_count > 0 && rehash_bucket_count.is_power_of_two());
        Self {
            mask: CORE_UNINIT_MASK,
            buckets: Vec::new(),
            count: 0,
            pool_flags: 0,
            lru: Vec::new(),
            rehash_bucket_count,
        }
    }

    /// CDataMgr 构造期（E-0156 ⑤：`OR [ecx+0x28],0x400000` 全库唯一
    /// 0x6f180b33）——bit22 置位 + 掩码仍待惰性扩容。
    pub fn construct_cdatamgr(&mut self) {
        self.pool_flags |= POOL_SELECT_BIT;
    }

    /// `+0x28` 池谓词字。
    pub const fn pool_flags(&self) -> u32 {
        self.pool_flags
    }

    /// `+0x8` 计数。
    pub const fn count(&self) -> u32 {
        self.count
    }

    /// `+0x24` 掩码（`-1` = 未初始化）。
    pub const fn mask(&self) -> u32 {
        self.mask
    }

    /// LRU 头插序快照（头在前；空 = 哨兵空链）。
    pub fn lru_head_order(&self) -> &[String] {
        &self.lru
    }

    fn rehash(&mut self) {
        self.buckets = vec![Vec::new(); self.rehash_bucket_count];
        self.mask = (self.rehash_bucket_count - 1) as u32;
    }

    /// GetOrAdd 核语义（E-0159 事实⑤）：掩码未初始化 → rehash；
    /// `bucket = hash & mask` 寻桶；命中返已有（不动 LRU、不覆值）；
    /// 新项头插（值随插入落 `+0x1c`）+ `+0x8` 计数随插入生长。
    pub fn get_or_add(&mut self, hash: u32, name: &str, value: Option<String>) -> NodeInsert {
        if self.mask == CORE_UNINIT_MASK {
            self.rehash();
        }
        let idx = (hash & self.mask) as usize;
        if self.buckets[idx].iter().any(|n| n.name == name) {
            return NodeInsert::Existing;
        }
        self.buckets[idx].push(RegistryNode {
            hash,
            name: name.to_string(),
            value,
        });
        self.count += 1;
        self.lru.insert(0, name.to_string());
        NodeInsert::Fresh
    }

    /// 节点值写入体契约（[`FN_NODE_VALUE_WRITER`] 0x6f322220 = CSkinManager
    /// .cpp:0x51，E-0156 ①）：`Ordinal_590(名)` → 核 → `node+4=hash` → 名
    /// intern → `node+0x1c=值串 intern`。已有节点同名时按写入体语义覆值
    /// （intern 成对：旧值≠新值先释放再 intern，[`ORDINAL_RELEASE`]/
    /// [`ORDINAL_INTERN`]）。
    pub fn write_value(&mut self, hash: u32, name: &str, value: Option<String>) {
        if self.mask == CORE_UNINIT_MASK {
            self.rehash();
        }
        let idx = (hash & self.mask) as usize;
        if let Some(node) = self.buckets[idx].iter_mut().find(|n| n.name == name) {
            node.hash = hash;
            node.value = value;
            return;
        }
        self.buckets[idx].push(RegistryNode {
            hash,
            name: name.to_string(),
            value,
        });
        self.count += 1;
        self.lru.insert(0, name.to_string());
    }

    /// 负缓存安装（E-0151 §④：播放核装载失败路径 [`FN_INPLACE_INSERT`]——
    /// intern 名、**柄留 0** = 值 `None`）。**调用方约束**：唯一插入方 =
    /// 播放核失败路径；本模型只承载语义。
    pub fn install_negative(&mut self, hash: u32, name: &str) {
        self.write_value(hash, name, None);
    }

    /// 注册表查询体契约（[`FN_REGISTRY_QUERY`] 纯查询，E-0147 §①）：
    /// 掩码寻桶 → 名比对（Ordinal_509 形）→ `node+0x1c != 0` 判据三分。
    pub fn query(&self, hash: u32, name: &str) -> NodeQuery<'_> {
        if self.mask == CORE_UNINIT_MASK {
            return NodeQuery::Miss;
        }
        let idx = (hash & self.mask) as usize;
        match self.buckets[idx].iter().find(|n| n.name == name) {
            Some(n) => match &n.value {
                Some(v) => NodeQuery::Hit(v),
                None => NodeQuery::Negative,
            },
            None => NodeQuery::Miss,
        }
    }

    /// 解析器二段前的宿主门状态（[`REGISTRY_HOST_GATE_REF`] `==0` 门）。
    pub const fn is_installed(&self) -> bool {
        self.mask != CORE_UNINIT_MASK
    }
}

/// CustomSkin 域门形态（E-0147 §①：域指针 [`CUSTOMSKIN_PTR_VA`] 判空门 +
/// 懒建 [`FN_CUSTOMSKIN_LAZY_INIT`] + 拆除 [`FN_CUSTOMSKIN_TEARDOWN`]）。
///
/// **域查询内部（FUN_6f022250 命中 → FUN_6f022160 取值）体未开**——模型只
/// 承载门序：域对象在场时由调用方给定域查询结果（`DomainHit`），模型负责
/// 「域优先 → 缺省域二段」的顺序与判据。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustomSkinGate {
    /// 域指针为 0（未懒建）——解析器直走宿主门。
    Closed,
    /// 域对象在场（懒建后）；域查询结果由调用方给定（内部体未开）。
    Open,
}

/// 解析器门序模型（[`FN_NAME_RESOLVER`] 0x6f324ad0，E-0147 §①）：
/// ① CustomSkin 域优先（门 [`CustomSkinGate`]）；② 域未中 → 宿主门 +
/// [`FN_REGISTRY_QUERY`]，`node+0x1c` 非零即返；③ miss → **二段再查缺省域**。
///
/// `customskin_hit`：域门开时的域查询结果（`Some(None)`=域在档但查询 miss、
/// `Some(Some(v))`=域命中、`None`=域门关）。`default_domain`：缺省域查询
/// 结果（二段）。返回值三分同 [`NodeQuery`]（域命中值/负条目/全 miss）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolveOutcome {
    /// 值命中（域或缺省域；解析器返值串）。
    Hit(String),
    /// 两段全 miss（含负条目判据）。
    Miss,
}

pub fn resolve_name(
    gate: CustomSkinGate,
    customskin_hit: Option<Option<&str>>,
    registry_hit: NodeQuery<'_>,
    default_domain_hit: NodeQuery<'_>,
) -> ResolveOutcome {
    // ① CustomSkin 域优先。
    if gate == CustomSkinGate::Open {
        if let Some(Some(v)) = customskin_hit {
            return ResolveOutcome::Hit(v.to_string());
        }
    }
    // ② 宿主门 + 注册表查询（+0x1c 非零判据在 [`RegistryHost::query`]）。
    if let NodeQuery::Hit(v) = registry_hit {
        return ResolveOutcome::Hit(v.to_string());
    }
    // ③ 二段缺省域。
    match default_domain_hit {
        NodeQuery::Hit(v) => ResolveOutcome::Hit(v.to_string()),
        _ => ResolveOutcome::Miss,
    }
}

/// 双池分配对象模型（E-0147 §②/E-0149 §②：谓词字段 `+0x28` bit22）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpritePool {
    /// HSPRITEMINI（`TAllocatedHandleObjectLeaf<CSpriteMini_,256>`；
    /// [`MINI_POOL_CAPACITY`]）。
    Mini,
    /// HSPRITEUBER/CSpriteUber_（[`UBER_POOL_CAPACITY`]；bit22 置位支）。
    Uber,
}

/// 池选择谓词求值（第二分配器 [`FN_POOL_ALLOCATOR_SECOND`] 谓词原式：
/// `(this+0x28 & 0x400000)==0` → MINI；置位 → UBER）。
pub fn pool_select(pool_flags: u32) -> SpritePool {
    if pool_flags & POOL_SELECT_BIT == 0 {
        SpritePool::Mini
    } else {
        SpritePool::Uber
    }
}

/// 第一分配器站点分类（[`FN_POOL_ALLOCATOR_PRIMARY`] 33 站点；E-0147 §②）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimaryAllocSite {
    /// `MOV ECX,1` 直呼（30 站点）。
    DirectOne,
    /// 唯一条件双态站（[`PRIMARY_CONDITIONAL_SITE`] CALL e8；其前
    /// [`POOL_CONDITIONAL_AND_VA`] `AND ECX,0x400000` 定池）。
    Conditional,
    /// 寄存器形（[`PRIMARY_REGISTER_SITE`] `ECX=[EBX+0x20]`）。
    Register,
}

/// 站点 VA → 站点分类（登记三站逐址；未登记 VA → `None`）。
pub fn primary_site_kind(va: u32) -> Option<PrimaryAllocSite> {
    match va {
        PRIMARY_CONDITIONAL_SITE => Some(PrimaryAllocSite::Conditional),
        PRIMARY_REGISTER_SITE => Some(PrimaryAllocSite::Register),
        _ => None, // 30× MOV ECX,1 站点不带独立 VA 登记面，按常量计数承载
    }
}

/// 内容安装点三站语义（[`REGISTRY_INSTALL_SITES`]，E-0147 §①）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallSite {
    /// 0x6f1cc520：glue 对象 +0x28→+0x260 状态五分支全调。
    GlueStateBranches,
    /// 0x6f2e5ca0：切屏尾段 param_2==0 路径。
    ScreenSwitchTail,
    /// 0x6f2e6520：切屏主体 in_ECX≠0xc 分支（= [`crate::glue::cases::
    /// FN_SETSCREEN`] 同体；**"%s_V%d" 版本化名格式化消费现场**）。
    ScreenSwitchMain,
}

/// 站点 VA → 安装点（未登记 VA → `None`）。
pub fn install_site(va: u32) -> Option<InstallSite> {
    match va {
        0x6f1c_c520 => Some(InstallSite::GlueStateBranches),
        0x6f2e_5ca0 => Some(InstallSite::ScreenSwitchTail),
        0x6f2e_6520 => Some(InstallSite::ScreenSwitchMain),
        _ => None,
    }
}

impl InstallSite {
    /// 该安装点是否消费 `"%s_V%d"` 版本化名（E-0147 §①：仅切屏主体；
    /// 版本号源 [`VERSION_SOURCE_VA`]，格式化契约见
    /// `crate::glue::versioned_name`）。
    pub const fn consumes_versioned_name(self) -> bool {
        matches!(self, InstallSite::ScreenSwitchMain)
    }
}
