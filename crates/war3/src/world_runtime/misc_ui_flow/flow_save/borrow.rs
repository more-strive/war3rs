//! 对局流程·借出链上游 C29（gamecache 标签常量/借出链内联 mod/agile 上下文布局内联 mod/借出链走查；
//! 2026-12-11 自 `flow_save.rs` 外移，两个 `pub mod` 内联模块整段随迁）。

// ===== C29：借出链上游（E-0319 增补 Q8B-EV4 §⑤；FUN_6f1c12d0 惰建链体级闭合）=====

/// gamecache 域 tag getter `FUN_6f214c20`（6B/2 条 `mov eax,0x6763636d; ret`）＝
/// **'gccm'**（BE 读序惯形，对合 'Acrg'→0x41637267 BLIGHT-EV4 在档；
/// callers={FUN_6f1b93b0,FUN_6f1bdc80,FUN_6f1c12d0×3}）。
pub const GAMECACHE_TAG_GCCM: u32 = 0x6763_636d;
/// tag getter 体 VA。
pub const FN_GAMECACHE_TAG_GETTER: u32 = 0x6f21_4c20;

/// 借出链上游钉值（EV4 §⑤；E-0239 事实2/4、E-0215 事实③、E-0245 §33/R166 在档命中即引）。
pub mod borrow_chain {
    /// AGILE 表查体 FUN_6f0219f0（97B/43 条；本窗身份钉）。
    pub const FN_AGILE_LOOKUP: u32 = 0x6f02_19f0;
    /// AGILE 表钉：`mov edi,[0x6fbb82bc]`。
    pub const AGILE_TABLE_VA: u32 = 0x6fbb_82bc;
    /// AGILE 表查内 `call FUN_6f17a710`。
    pub const FN_AGILE_HASH: u32 = 0x6f17_a710;
    /// 域对象槽（AGILE 节点 +0x70）。
    pub const NODE_DOMAIN_OBJ: u32 = 0x70;
    /// +agl 栈上下文构造体 FUN_6f038b20（96B/26 条 ret 4；EV4 §⑤ 体级补全）。
    pub const FN_AGL_CONTEXT: u32 = 0x6f03_8b20;
    /// +0xc 字段构造被调 FUN_6f038a60。
    pub const FN_AGL_FIELD_C: u32 = 0x6f03_8a60;
    /// 借出原语 FUN_6f1012b0（E-0245 §33/R166 在档）。
    pub const FN_BORROW: u32 = 0x6f10_12b0;
    /// is-derived 门 FUN_6f02fbf0（33B/11 条；本窗钉 `0x2b616761`＋尾跳 FUN_6f02fc20）。
    pub const FN_IS_DERIVED_GATE: u32 = 0x6f02_fbf0;
    /// is-derived 门 tag 钉。
    pub const IS_DERIVED_TAG_PIN: u32 = 0x2b61_6761;
    /// is-derived 门尾跳。
    pub const IS_DERIVED_TAIL_JMP: u32 = 0x6f02_fc20;
}

/// FUN_6f038b20 +agl 栈上下文字段布局（EV4 §⑤ 体级补全；ret 4）。运行期值字段
/// （+0xc＝FUN_6f038a60 结果、+0x10＝`[node+0x70]` 域对象）＝宿主显式输入。
pub mod agl_context_layout {
    /// +0 magic `'lga+'`（[`CAGENT_TAG_LGA_PLUS`]）。
    pub const MAGIC: u32 = 0x00;
    /// +4 tag（[`GAMECACHE_TAG_GCCM`]）。
    pub const TAG: u32 = 0x04;
    /// +0xc＝FUN_6f038a60 结果。
    pub const FIELD_C: u32 = 0x0c;
    /// +0x10＝域对象（param_1）。
    pub const DOMAIN_OBJ: u32 = 0x10;
    /// +0x14..+0x20 零域。
    pub const ZERO_SPAN: (u32, u32) = (0x14, 0x20);
    /// +0x24＝-1 哨兵。
    pub const SENTINEL_A: u32 = 0x24;
    /// +0x28＝-1 哨兵。
    pub const SENTINEL_B: u32 = 0x28;
}

/// 借出链上游决策结果（EV4 §⑤ 链序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BorrowChainOutcome {
    /// AGILE 表查未命中（FUN_6f0219f0 零返；未命中支行为未入档＝沿留不猜）。
    AgileMiss,
    /// 命中：`[node+0x70]` 域对象 → FUN_6f038b20 +agl 上下文 → FUN_6f1012b0 借出。
    Borrowed {
        /// AGILE 节点域对象（+0x70）。
        domain_obj: u32,
    },
}

/// 借出链上游决策转录：`FUN_6f214c20()='gccm'` → FUN_6f0219f0(tag) AGILE 表查 →
/// `[node+0x70]` 域对象 → FUN_6f038b20 +agl 栈上下文构造 → FUN_6f1012b0 借出。
/// `agile_node_domain_obj`＝FUN_6f0219f0('gccm') 表查的节点域对象读数（宿主显式
/// 输入；`None`＝表未命中）。is-derived 门 FUN_6f02fbf0 在借出面外侧翼（钉值在档
/// [`borrow_chain::FN_IS_DERIVED_GATE`]）。
pub fn borrow_chain_walk(agile_node_domain_obj: Option<u32>) -> BorrowChainOutcome {
    match agile_node_domain_obj {
        None => BorrowChainOutcome::AgileMiss,
        Some(domain_obj) => BorrowChainOutcome::Borrowed { domain_obj },
    }
}
