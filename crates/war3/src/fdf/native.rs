//! 原版语句派发面（E-0062 产品化）：语句级 6 槽派发表 + 派发纯逻辑 + 语句计数。
//!
//! 证据链：E-0062（事实① CRT 桩 0x6f0027e0 构造 12 桶表对象 0x6fbb8a7c、唯一
//! 插入点=注册循环 FUN_6f067d10×静态表 0x6f956690 六条 {token,处理器}；
//! 事实②六语句处理器逐体；事实③派发键=词法器原始 token、未命中/空=解析终止）、
//! E-0086/E-0091（dfa 产品面：`token_of_class` 阶梯——0x117..0x11b/0x120 落
//! 0x38..0x10b 线性段）、E-0023/E-0042（语料计数锚：281 顶层帧/Include 57 条）。
//!
//! 本层是 E-0086 未决④「解析器前端」的**语句派发半边**：键语义与表结构按原版
//! 落码，消费 [`crate::fdf::dfa`] 的 token 流；块内属性处理（E-0062 未决③）与
//! GetOrAdd/预备体（未决②）、reader 常量（未决④）不在本层。

/// 静态表 VA（E-0062 事实①：6 条 × 8B `{token, 处理器}`，注册循环逐条 GetOrAdd）。
pub const STATEMENT_TABLE_VA: u32 = 0x6f95_6690;
/// 表对象 VA（CRT 初始化桩 0x6f0027e0 构造 12 桶 + atexit 析构）。
pub const TABLE_OBJECT_VA: u32 = 0x6fb_b8a7c;
/// 唯一插入点＝注册循环 FUN_6f067d10（表项 `{node+0=key, node+0x18=处理器}`）。
pub const REGISTER_LOOP_VA: u32 = 0x6f06_7d10;

/// 一条语句槽（E-0062 事实②：语义按函数体定）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatementSlot {
    /// 词法 token（派发键，E-0062 事实③）。
    pub token: u32,
    /// 语句种类。
    pub kind: StatementKind,
    /// 表内处理器入口 VA（薄包装层）；`None` = 表内入口未逐址登记（只有被调体）。
    pub entry_va: Option<u32>,
    /// 被调体/直体 VA（0x117 经薄包装→帧型工厂派发；0x118/0x11b 直体）。
    pub body_va: u32,
}

/// 六语句种类（字典名权威；handler 体语义按 E-0062 事实②+本刀勘误重排）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatementKind {
    /// 0x117 Frame：薄包装 0x6f060e30 → FUN_6f07c2b0（intern 类型名 →
    /// FUN_6f07a990 帧型工厂派发〔E-0053 注册表+派生表兜底〕→ 默认工厂）。
    Frame,
    /// 0x118 StringList：直体 0x6f060bd0（expect `'{'` 读块至 `'}'`，错误串
    /// `"Error, string \"%s\" has no value!"`；FUN_6f06b030 查串模板）——
    /// 与 E-0010 语料 `StringList block`（3 档 861 条目）自洽。
    StringList,
    /// 0x119 Texture：薄包装 0x6f060e50（新锚）→ FUN_6f07c990。
    Texture,
    /// 0x11a String：薄包装 0x6f060e60（新锚）→ FUN_6f07b770。
    String,
    /// 0x120 Backdrop：薄包装 0x6f060e70（新锚）→ FUN_6f07b2c0（名 `'/'` 拼接 →
    /// FUN_6f07dca0 查找）。**语料零出现**（66 档 Backdrop 字面 0 次）。
    Backdrop,
    /// 0x11b IncludeFile：直体 0x6f060e80（FUN_6f06af70 查重 → 递归
    /// FUN_6f06ada0 解析被含档 + STRINGHASHNODE 256 桶）。
    IncludeFile,
}

/// 语句级 6 槽派发表（静态表 0x6f956690 六行字节直读 + 字典名权威）。
///
/// **勘误 E-0062 事实②**（本刀零桥定案）：表内 handler 配对与 E-0062 全同址，
/// 但其 token 语义名错位两位——按关键字字典（0x6f958634，列值=token+1）活档
/// 权威重排：0x118=StringList（非 String）/0x119=Texture（非 StringList）/
/// 0x11a=String（非 Texture）/0x120=Backdrop（非 String 模板）。0x6f060e50/
/// 0x6f060e60/0x6f060e70 三薄包装为本刀新锚（内部被调体按 E-0062 原配对平移）。
/// 表序即静态表行序（row0=0x118 起，无序表）；row6=0x6fa6d4b4（RTTI 指针，
/// 勘误 E-0062「表尾邻接 0x6f031fb0」记载）。
pub const STATEMENT_SLOTS: [StatementSlot; 6] = [
    StatementSlot {
        token: 0x118,
        kind: StatementKind::StringList,
        entry_va: Some(0x6f06_0bd0),
        body_va: 0x6f06_0bd0,
    },
    StatementSlot {
        token: 0x117,
        kind: StatementKind::Frame,
        entry_va: Some(0x6f06_0e30),
        body_va: 0x6f07_c2b0,
    },
    StatementSlot {
        token: 0x119,
        kind: StatementKind::Texture,
        entry_va: Some(0x6f06_0e50),
        body_va: 0x6f07_c990,
    },
    StatementSlot {
        token: 0x11a,
        kind: StatementKind::String,
        entry_va: Some(0x6f06_0e60),
        body_va: 0x6f07_b770,
    },
    StatementSlot {
        token: 0x120,
        kind: StatementKind::Backdrop,
        entry_va: Some(0x6f06_0e70),
        body_va: 0x6f07_b2c0,
    },
    StatementSlot {
        token: 0x11b,
        kind: StatementKind::IncludeFile,
        entry_va: Some(0x6f06_0e80),
        body_va: 0x6f06_0e80,
    },
];

/// 语句派发（E-0062 事实③：键=词法器原始 token；未命中→`None`=解析终止）。
pub fn dispatch(token: u32) -> Option<StatementKind> {
    STATEMENT_SLOTS
        .iter()
        .find(|s| s.token == token)
        .map(|s| s.kind)
}

/// 语句计数（按种类；输入=token 流——语料对拍面）。
///
/// 语句 token 只作为语句头被词法产出（属性名=标识符类 0x1ea、值为串/数类），
/// 故计数即语句出现次数，无需块状态机。
pub fn statement_counts(tokens: &[u32]) -> [usize; 6] {
    let mut counts = [0usize; 6];
    for &t in tokens {
        if let Some(i) = STATEMENT_SLOTS.iter().position(|s| s.token == t) {
            counts[i] += 1;
        }
    }
    counts
}

/// 按种类取计数（顺序同 [`STATEMENT_SLOTS`]）。
pub fn count_of(counts: &[usize; 6], kind: StatementKind) -> usize {
    let i = STATEMENT_SLOTS
        .iter()
        .position(|s| s.kind == kind)
        .expect("六槽内");
    counts[i]
}
