//! FDF 模板注册表：顶层定义收集 + INHERITS 结构校验。
//!
//! 证据锚：docs/EVIDENCE.md
//! - E-0027：INHERITS 施加链——类型相容为**硬拒绝**（Game.dll `FUN_6f07aae0`
//!   `(目标+0x48 位掩码) & (1<<类型位)` 不命中即报 "conflicting types"），
//!   对应本层的关键字级同类约束；
//! - E-0024：语料约束三则——同类继承 1278 处零跨类、前向引用合法（跨文件
//!   先用后定义）、305 定义名全可解析；
//! - E-0023：AST（本层输入）。
//!
//! 校验范围 = **结构层**：名字解析、关键字级同类（Frame/Texture/String）、
//! 环检测。每类型的属性拷贝/子帧克隆语义未取证（E-0027 未决：33 个施加
//! 函数体），本层不解释、不应用。

use super::{Document, ElementKind, Stmt};
use crate::frametype::FrameTypes;
use std::collections::BTreeMap;

/// 顶层声明形态（关键字级；Frame 的类型串不在本层判类——语料实证
/// Frame TEXT 可继承 Frame BACKDROP 模板，E-0024）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeclKind {
    Frame,
    Texture,
    String,
}

/// 一条顶层定义。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Def {
    pub kind: DeclKind,
    /// INHERITS 目标名（无则 None）。
    pub template: Option<String>,
    /// WITHCHILDREN（语义未取证，仅保真记录；语料仅 Frame 宿主，E-0024）。
    pub with_children: bool,
}

/// 注册表错误（结构层；行号不涉——跨文件名字面）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryError {
    /// 同名重复定义（语料 305 名零重名）。
    Duplicate(String),
    /// INHERITS 目标不存在（语料零未解析，E-0024）。
    Unresolved { name: String, template: String },
    /// 跨类继承（E-0027：原版硬拒绝 conflicting types）。
    CrossKind { name: String, template: String },
    /// 继承环（语料零环；环会使施加算法不终止）。
    Cycle(String),
}

impl core::fmt::Display for RegistryError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            RegistryError::Duplicate(n) => write!(f, "重名定义: {n}"),
            RegistryError::Unresolved { name, template } => {
                write!(f, "{name} 的 INHERITS 目标未解析: {template}")
            }
            RegistryError::CrossKind { name, template } => {
                write!(f, "跨类继承（conflicting types）: {name} <- {template}")
            }
            RegistryError::Cycle(n) => write!(f, "继承环: {n}"),
        }
    }
}

/// 模板注册表：名 → 定义。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Registry {
    defs: BTreeMap<String, Def>,
}

impl Registry {
    /// 从多份文档构建（两遍：先定义面后校验——前向引用合法，E-0024）。
    pub fn build(docs: &[Document]) -> Result<Self, RegistryError> {
        let mut defs = BTreeMap::new();
        for doc in docs {
            for s in &doc.stmts {
                let (name, def) = match s {
                    Stmt::Frame(f) => (
                        f.name.clone(),
                        Def {
                            kind: DeclKind::Frame,
                            template: f.inherits.as_ref().map(|i| i.template.clone()),
                            with_children: f
                                .inherits
                                .as_ref()
                                .map(|i| i.with_children)
                                .unwrap_or(false),
                        },
                    ),
                    Stmt::Template(t) => match &t.name {
                        Some(n) => (
                            n.clone(),
                            Def {
                                kind: match t.kind {
                                    ElementKind::Texture => DeclKind::Texture,
                                    ElementKind::String => DeclKind::String,
                                },
                                template: t.inherits.as_ref().map(|i| i.template.clone()),
                                with_children: t
                                    .inherits
                                    .as_ref()
                                    .map(|i| i.with_children)
                                    .unwrap_or(false),
                            },
                        ),
                        // 嵌套形态不出现在顶层（解析器保证 top_level 有名）
                        None => continue,
                    },
                    _ => continue,
                };
                if defs.insert(name.clone(), def).is_some() {
                    return Err(RegistryError::Duplicate(name));
                }
            }
        }
        let reg = Self { defs };
        reg.validate()?;
        Ok(reg)
    }

    /// 名 → 定义。
    pub fn get(&self, name: &str) -> Option<&Def> {
        self.defs.get(name)
    }

    /// 定义数。
    pub fn len(&self) -> usize {
        self.defs.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.defs.is_empty()
    }

    /// 全部定义（名序稳定）。
    pub fn defs(&self) -> &BTreeMap<String, Def> {
        &self.defs
    }

    /// 带模板的声明数。
    pub fn with_template_count(&self) -> usize {
        self.defs.values().filter(|d| d.template.is_some()).count()
    }

    /// 结构校验：解析/同类/环。
    pub fn validate(&self) -> Result<(), RegistryError> {
        for (name, def) in &self.defs {
            let Some(tpl) = &def.template else { continue };
            let target = self
                .defs
                .get(tpl)
                .ok_or_else(|| RegistryError::Unresolved {
                    name: name.clone(),
                    template: tpl.clone(),
                })?;
            if target.kind != def.kind {
                return Err(RegistryError::CrossKind {
                    name: name.clone(),
                    template: tpl.clone(),
                });
            }
        }
        // 环检测：沿 template 链走，步数上限 = 定义数（超出即环）
        for name in self.defs.keys() {
            let mut cur = Some(name.as_str());
            let mut steps = 0usize;
            while let Some(c) = cur {
                let Some(def) = self.defs.get(c) else { break };
                let Some(tpl) = def.template.as_deref() else {
                    break;
                };
                cur = Some(tpl);
                steps += 1;
                if steps > self.defs.len() {
                    return Err(RegistryError::Cycle(name.clone()));
                }
            }
        }
        Ok(())
    }

    /// 继承链深（名 → 模板链长；不含自身）。未知名返回 None。
    pub fn chain_depth(&self, name: &str) -> Option<usize> {
        let mut cur = name;
        let mut d = 0usize;
        loop {
            let def = self.defs.get(cur)?;
            match def.template.as_deref() {
                Some(t) => {
                    cur = t;
                    d += 1;
                }
                None => return Some(d),
            }
        }
    }
}

// ─────────────────────────
// E-0173 GLUE 变体注册消费路径（纯模型层，追加段）
// ─────────────────────────
//
// 证据：docs/evidence/e0173.md（E-0030 派生表数据面的消费路径定案）：
// - 事实①：静态派生表 0x6f9517e8 唯一读方=装载链头 FUN_6f0280e0@0x6f028260
//   （push 0 / mov edx,7 / mov ecx,表 / call FUN_6f066bb0），boot 期一次注册，
//   先于一切 FDF 解析（Ordinal_542("FramedefErrors.log")/FUN_6f090b70
//   FrameDef.toc 全量解析之前）；
// - 事实②：注册器双胎 FUN_6f066bb0（活，唯一 caller=装载链头）×
//   FUN_6f066ac0（死胎，callers 空）逐指令等长同构，全库唯一差异一行=
//   record[2] 存 node+0x1c（活通道）vs node+0x20（死通道）。注册器体：
//   首调 FUN_6f07a930（主表 33 型幂等注册）→ 逐记录 {FUN_6f078c70(基名)=
//   主表 33 槽比对取基型工厂 → FUN_6f07f6a0(派生名,基型工厂)入类型名表
//   DAT_6fbb9094（7 派生名也入表但**指向基型工厂**，40 条=33+7）→ 查重走
//   运行时派生表（重复告警/空表错两串）→ GetOrAdd（TSHashTable 对象
//   0x6fbb8994，桶/掩码全局 0x6fbb89b0/0x6fbb89b8）→ 节点回填
//   {node[0]=派生名哈希, node+0x18=基名哈希, node+0x1c=record[2] 派生
//   （Glue/<类>.h，E-0108）工厂, node+0x24=record[3]=0}}；
// - 事实③：派发体 FUN_6f07a990（callers 恰四=Frame 语句 FUN_6f07c2b0/BASE
//   施加·子帧克隆 FUN_6f06e990/第二克隆链 FUN_6f071410/施加族 FUN_6f070bb0，
//   四创建链共用同一派发）。三轮：轮1 主表 33 槽走查→FUN_6f078a00(idx)
//   按槽调静态工厂建 IFD；轮2 派生兜底=运行时派生表桶走查 node[0]==查询→
//   按 node+0x18 基名二轮主表走查→FUN_6f078a00(基型 idx)=**基型工厂建 IFD、
//   类型 id=基型**；后处理只读创建体 +0x48 位域：位 0x2 命中→
//   [IFD+0x100]=node+0x1c（派生 Glue 工厂装入=运行时建帧工厂换装点），
//   否则位 0x8000000 命中→[IFD+0x12c]=node+0x20（活注册器恒不写该字段→
//   该通道恒 0）；轮3 全 miss=unrecognized（0x6f957f74 串，E-0053 互证）；
// - 事实④：派生表只在 boot 一次（FUN_6f0280e0），逐装载会话仅主表幂等
//   重建（FUN_6f066590 头调 FUN_6f07a930，先于逐文件 FUN_6f066980）；
// - 事实⑤：类型 id=基型 ⇒ 属性派发 0x430 行（`framedef::ATTR_ROW_SIZE` 面）
//   与 INHERITS APPLY 树全走基型谱系；E-0065 ⑦ `factory("GLUEBUTTON")=None`
//   之解=GLUE 工厂不在 WRAPPERS/工厂层，走 IFD+0x100 换装；
// - 事实⑥：四名/哈希表分工——①类型名表 DAT_6fbb9094（本段 `type_names`
//   模型）②运行时派生表 0x6fbb8994（本段 `derived` 模型）③帧定义名表
//   （FUN_6f0739d0 查/miss 建 FUN_6f07b0e0，Frame 语句链建入——产品面在
//   装载链各刀）④步进器两层（E-0163/E-0166 读侧，`cframe` name_nodes
//   模型）；建入端定案=装配走查器 FUN_6f095a50→FUN_6f0a1380
//   CFrame::SetName→FUN_6f09ee70 建入门（E-0166 未决⑤收口，档面引用）。
//
// **未决沿留（不实现，不猜回退）**：
// - IFD+0x100 读取侧（Glue 工厂消费点）=E-0052 未决②——本段只落装入语义
//   （`install_channels` 规则），不实现任何读取/换装后行为；
// - IFD+0x48 位 0x2/0x8000000 **逐型取值表**未证（e0173.md 未决①，IFD ctor
//   带 0x6f06f/0x6f08 归 E-0051 刀面）——`install_channels` 以位域为入参；
// - 死胎 +0x20 通道的设计意图（无静态调用方）未证——模型不设该字段，
//   alt 通道装入值恒 [`variant_targets::ALT_CHANNEL_VALUE`]=0（字节级事实）；
// - 注册器重复告警后的处置（跳过/覆盖）未证——模型仅告警且不动既有节点
//   （现实路径 boot 一次不触发重复）；
// - 「基名不在主表」派发错误分支（0x6f957fa4 无引号变体）串内容未转录且
//   真实档结构性不可达（E-0030 解析期基名落表自校）——以注册侧形态自校
//   错误承载（E-0030 `DerivedBaseUnknown` 先例同款），不实现派发侧分支；
// - "Error, no handlers provided!"（0x6f9569b8）触发条件未逐句取证——仅锚串；
// - Ordinal_590 哈希算法未证——node[0]/node+0x18 哈希字段以名字精确比对
//   承载（`cframe` name_nodes 同先例），大小写不折叠。

/// E-0173 活档锚（装载链/注册器双胎/派发体/两运行时表/节点偏移/位域门/消息串）。
pub mod variant_targets {
    // ---- 事实①（读方/装载点，boot 期） ----
    /// 装载链头 `FUN_6f0280e0`（Engine.cpp 装载带；静态 callers 空=boot 间接入口）。
    pub const BOOT_CALLER: u32 = 0x6f02_80e0;
    /// 派生表唯一读方指令位 `0x6f028260`（`mov ecx,0x6f9517e8`；xrefs 全库唯一）。
    pub const BOOT_TABLE_OPERAND_SITE: u32 = 0x6f02_8260;
    /// 装载点记录数（`mov edx,7`）。
    pub const BOOT_RECORD_COUNT: usize = 7;
    /// 静态派生表基址（`mov ecx,0x6f9517e8`；即 E-0030 七行表）。
    pub const STATIC_DERIVED_TABLE: u32 = 0x6f95_17e8;

    // ---- 事实②（注册器双胎/两运行时表/节点布局） ----
    /// 活注册器 `FUN_6f066bb0`（唯一 caller=FUN_6f0280e0；boot 一次）。
    pub const REGISTRAR_LIVE: u32 = 0x6f06_6bb0;
    /// 死胎注册器 `FUN_6f066ac0`（callers 空；与活体唯一差异=record[2] 存 +0x20）。
    pub const REGISTRAR_DEAD: u32 = 0x6f06_6ac0;
    /// 主表 33 型幂等注册 `FUN_6f07a930`（注册器体首调+每装载会话头；不走派生表，
    /// E-0019 复读定案）。
    pub const MAIN_TABLE_REGISTRAR: u32 = 0x6f07_a930;
    /// 类型名表 `DAT_6fbb9094`（33+7=40 条；派生条目指基型工厂）。
    pub const TYPE_NAME_TABLE: usize = 0x6fbb_9094;
    /// 运行时派生表 TSHashTable 对象 `0x6fbb8994`（GetOrAdd 目标；
    /// =注册表对象 0x6fbb8984+0x10 成员，E-0062 事实⑤两口径同指）。
    pub const RUNTIME_DERIVED_TABLE: usize = 0x6fbb_8994;
    /// 其桶/掩码全局（对象 +0x1c/+0x24 即 DAT_6fbb89b0/DAT_6fbb89b8）。
    pub const RUNTIME_DERIVED_BUCKETS: usize = 0x6fbb_89b0;
    pub const RUNTIME_DERIVED_MASK: usize = 0x6fbb_89b8;
    /// 运行时派生表节点偏移：+0x18 基名哈希（FUN_6f078cc0(基名)）。
    pub const NODE_OFF_BASE_HASH: usize = 0x18;
    /// +0x1c 派生工厂（record[2]，活通道=双胎唯一差异行）。
    pub const NODE_OFF_DERIVED_FACTORY: usize = 0x1c;
    /// +0x24=record[3]（活档恒 0）。
    pub const NODE_OFF_RECORD3: usize = 0x24;
    /// +0x20 死胎通道（仅 FUN_6f066ac0 写；活注册器恒不写）。
    pub const NODE_OFF_DEAD_CHANNEL: usize = 0x20;
    /// 重复告警串@0x6f9569d8（查重走运行时派生表）。
    pub const WARN_DUPLICATE_HANDLER: &str =
        "Warning, handler for frame type \"%s\" already exists!";
    /// 空表错串@0x6f9569b8（触发条件未逐句取证，仅锚串）。
    pub const ERR_NO_HANDLERS: &str = "Error, no handlers provided!";

    // ---- 事实③（派发体/位域门/装入偏移） ----
    /// 派发体 `FUN_6f07a990`（四创建链共用）。
    pub const DISPATCH: u32 = 0x6f07_a990;
    /// 派发体四调用方：Frame 语句 0x117 链 / BASE 施加·子帧克隆（E-0053 事实⑥）/
    /// 第二克隆链 / 施加族。
    pub const DISPATCH_CALLERS: [u32; 4] = [0x6f07_c2b0, 0x6f06_e990, 0x6f07_1410, 0x6f07_0bb0];
    /// 基型工厂按槽调用体 `FUN_6f078a00`（轮1/轮2 共用建 IFD）。
    pub const SLOT_FACTORY_CALL: u32 = 0x6f07_8a00;
    /// IFD+0x48 位域门：位 0x2（`TEST AL,0x2`→Glue 通道）。
    pub const BIT_GLUE_CHANNEL: u32 = 0x2;
    /// 位 0x8000000（`TEST EAX,0x8000000`→+0x12c 通道；位 0x2 未命中才走）。
    pub const BIT_ALT_CHANNEL: u32 = 0x0800_0000;
    /// 装入偏移：IFD+0x100（Glue 工厂=node+0x1c；运行时建帧工厂换装点）。
    pub const IFD_OFF_GLUE_FACTORY: usize = 0x100;
    /// IFD+0x12c（=node+0x20；活注册器恒不写→恒 0）。
    pub const IFD_OFF_ALT_CHANNEL: usize = 0x12c;
    /// +0x12c 通道装入值：node+0x20 死胎通道，活注册器恒不写→恒 0（字节级事实）。
    pub const ALT_CHANNEL_VALUE: u32 = 0;
    /// 后处理只读的创建体 +0x48 位域（逐型取值表未证=e0173.md 未决①）。
    pub const IFD_OFF_TYPE_BITS: usize = 0x48;
    /// 全 miss 错误串@0x6f957f74（E-0053 在档互证）。
    pub const ERR_UNRECOGNIZED: &str = "(%s//%d) Error, unrecognized frametype \"%s\"!";
    /// 「基名不在主表」错误串址（无引号变体；内容未转录，模型不可达——
    /// 注册侧形态自校承载）。
    pub const ERR_BASE_NOT_IN_MAIN_VA: u32 = 0x6f95_7fa4;

    // ---- 事实⑤（类型 id 消费） ----
    /// IFD+0x2c 类型 id（属性循环 puVar2[0xb] 读位；派生兜底=基型槽位；
    /// 0x430 行面见 `crate::framedef::ATTR_ROW_SIZE`）。
    pub const IFD_OFF_TYPE_ID: usize = 0x2c;
}

/// 类型名表（DAT_6fbb9094）一条：主表直注（FUN_6f07a930）或派生条目
/// （FUN_6f07f6a0——7 派生名也入表但**指向基型工厂**，事实②步2）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TypeNameEntry {
    /// 主表直注：名→自有静态工厂（槽序=注册序）。
    Main {
        name: String,
        index: usize,
        factory_va: u32,
    },
    /// 派生条目：名→基型工厂（node[7]；非派生工厂）。
    Derived {
        name: String,
        base_index: usize,
        base_factory_va: u32,
    },
}

/// 运行时派生表（TSHashTable 0x6fbb8994）节点模型（事实②步4/5 GetOrAdd 回填）。
///
/// node[0]/node+0x18 原为名字哈希（Ordinal_590 算法未证→以名字精确比对承载）；
/// node+0x20 死胎通道字段不设（活注册器恒不写）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VariantNode {
    /// node[0] 派生名哈希（以名承载）。
    pub name: String,
    /// node+0x18 基名哈希（FUN_6f078cc0(基名)；以名承载）。
    pub base: String,
    /// node+0x1c=record[2]=派生工厂（Glue/<类>.h，E-0108）。
    pub factory_va: u32,
    /// node+0x24=record[3]（活档恒 0；通道位语义见 e0173.md 对 E-0030 收口注记）。
    pub record3: u32,
}

/// 派发体 FUN_6f07a990 三轮结果模型（事实③）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VariantDispatch<'a> {
    /// 轮1 主表直接命中：静态工厂建 IFD（类型 id=主表槽位）。
    MainHit { index: usize, factory_va: u32 },
    /// 轮2 派生兜底：**基型**工厂建 IFD（类型 id=基型槽位，事实⑤——属性派发/
    /// INHERITS APPLY 全走基型谱系）；变体工厂在节点 +0x1c，经位域门
    /// [`install_channels`] 装入 IFD+0x100。
    DerivedFallback {
        base_index: usize,
        base_factory_va: u32,
        node: &'a VariantNode,
    },
    /// 轮3 全 miss（错误串 [`variant_targets::ERR_UNRECOGNIZED`]）。
    Unrecognized,
}

/// IFD 位域门装入结果（事实③轮2 后处理；偏移见 [`variant_targets`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChannelInstall {
    /// 位 0x2 命中：IFD+0x100 ← node+0x1c（派生 Glue 工厂）。
    pub glue_factory: Option<u32>,
    /// 位 0x8000000 命中（且位 0x2 未命中）：IFD+0x12c ← node+0x20（恒
    /// [`variant_targets::ALT_CHANNEL_VALUE`]=0）。
    pub alt_factory: Option<u32>,
}

/// 位域门规则（事实③轮2 后处理，`TEST AL,0x2` 在前、`TEST EAX,0x8000000`
/// 为「否则」分支）：位 0x2 命中→Glue 工厂装 IFD+0x100；否则位 0x8000000
/// 命中→node+0x20（活注册器恒不写→恒 0）装 IFD+0x12c；否则两通道皆不装。
///
/// `ifd_type_bits` = 创建体 +0x48 位域**只读**输入——逐型取值表未证
/// （e0173.md 未决①，E-0051 刀面），本函数只落规则不内置任何型的位值。
pub fn install_channels(ifd_type_bits: u32, node: &VariantNode) -> ChannelInstall {
    if ifd_type_bits & variant_targets::BIT_GLUE_CHANNEL != 0 {
        ChannelInstall {
            glue_factory: Some(node.factory_va),
            alt_factory: None,
        }
    } else if ifd_type_bits & variant_targets::BIT_ALT_CHANNEL != 0 {
        ChannelInstall {
            glue_factory: None,
            alt_factory: Some(variant_targets::ALT_CHANNEL_VALUE),
        }
    } else {
        ChannelInstall {
            glue_factory: None,
            alt_factory: None,
        }
    }
}

/// 变体注册错误（形态自校层；E-0030 `DerivedBaseUnknown` 先例同款——
/// 原版 FUN_6f078c70 基名解析失败面未证，真实档结构性不可达）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VariantError {
    /// 派生记录基名不在主表内（FUN_6f078c70 依赖面）。
    BaseNotInMain { base: String },
}

impl core::fmt::Display for VariantError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            VariantError::BaseNotInMain { base } => {
                write!(f, "派生基名不在主表: {base}")
            }
        }
    }
}

/// 变体注册消费观察事件（boot/装载会话/查重全序）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VariantEvent {
    /// FUN_6f07a930 主表 33 型注册（幂等；boot 注册器首调+每装载会话头各一次）。
    MainTableRegistered,
    /// 派生记录建入（类型名表+运行时派生表 GetOrAdd 双写）。
    VariantAdded { name: String, base: String },
    /// 重复注册告警（[`variant_targets::WARN_DUPLICATE_HANDLER`]；
    /// 现实路径 boot 一次不触发）。
    DuplicateHandlerWarned { name: String },
}

/// E-0173 GLUE 变体注册消费状态：boot 一次装载（事实①②④）后的类型名表 +
/// 运行时派生表模型，及派发体三轮查询（事实③⑤）。纯模型层——不建真帧
/// （IFD 构造带归 E-0051 刀面），不做 IFD+0x100 读取（E-0052 未决②）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VariantRegistry {
    /// 类型名表 DAT_6fbb9094 模型（33 主 + 7 派生 = 40，建入序）。
    type_names: Vec<TypeNameEntry>,
    /// 运行时派生表 0x6fbb8994 模型（boot 一次 7 节点，表序=静态表序）。
    derived: Vec<VariantNode>,
    /// FUN_6f07a930 调用计数（幂等；boot 首调 1 + 每装载会话头 +1）。
    main_reg_count: usize,
    /// 观察事件全序。
    log: Vec<VariantEvent>,
}

impl VariantRegistry {
    /// boot 期一次性装载（事实①④）：FUN_6f0280e0@0x6f028260 →
    /// FUN_6f066bb0(静态派生表, 7)。注册器体序（事实②）：首调
    /// FUN_6f07a930（主表 33 幂等注册）→ 逐派生记录
    /// {基型工厂解析 → 类型名表建节点 → 查重 → GetOrAdd → 节点回填}。
    /// 派生表 boot 一次；后续装载会话只 [`Self::reload_main`]（事实④）。
    pub fn boot(ft: &FrameTypes<'_>) -> Result<Self, VariantError> {
        let mut reg = Self {
            type_names: Vec::new(),
            derived: Vec::new(),
            main_reg_count: 0,
            log: Vec::new(),
        };
        // 注册器体首调 FUN_6f07a930：走静态主表 33 槽（表序=注册序），
        // 名→自有工厂入类型名表。
        for t in ft.types() {
            reg.type_names.push(TypeNameEntry::Main {
                name: t.name.to_string(),
                index: t.index,
                factory_va: t.factory_va,
            });
        }
        reg.main_reg_count += 1;
        reg.log.push(VariantEvent::MainTableRegistered);
        // 逐记录（0x10 步长 {派生名,基名,工厂,0}，表序=注册序）。
        for d in ft.derived() {
            reg.register_derived_record(d.name, d.base, d.factory_va, d.flags)?;
        }
        Ok(reg)
    }

    /// 装载会话头的主表幂等重建模型（事实④：FUN_6f066590 caller=FUN_6f090b70，
    /// 头调 FUN_6f07a930 先于逐文件 FUN_6f066980；幂等=重建结果与在档一致）。
    /// **派生表不重走**（事实④：只在 FUN_6f0280e0 一次）。
    pub fn reload_main(&mut self) {
        self.main_reg_count += 1;
        self.log.push(VariantEvent::MainTableRegistered);
    }

    /// 注册器逐记录处理模型（事实②步1-5）。
    ///
    /// 查重命中（运行时派生表同名）→ 告警且**不动既有节点**（告警后的处置
    /// 未证，模型取不动作；现实路径 boot 一次不触发）。基名不在主表→
    /// 形态自校拒绝（[`VariantError::BaseNotInMain`]）。
    pub fn register_derived_record(
        &mut self,
        name: &str,
        base: &str,
        factory_va: u32,
        record3: u32,
    ) -> Result<(), VariantError> {
        // 步1 FUN_6f078c70(基名)：主表 33 槽比对取基型工厂。
        let Some((base_index, base_factory_va)) = self.main_entry(base) else {
            return Err(VariantError::BaseNotInMain {
                base: base.to_string(),
            });
        };
        // 步3 查重走运行时派生表（node[0]==派生名）。
        if self.derived.iter().any(|n| n.name == name) {
            self.log.push(VariantEvent::DuplicateHandlerWarned {
                name: name.to_string(),
            });
            return Ok(());
        }
        // 步4/5 GetOrAdd + 节点回填（node+0x18=基名哈希、+0x1c=record[2]、
        // +0x24=record[3]）；步2 类型名表建节点（指向基型工厂）。
        self.derived.push(VariantNode {
            name: name.to_string(),
            base: base.to_string(),
            factory_va,
            record3,
        });
        self.type_names.push(TypeNameEntry::Derived {
            name: name.to_string(),
            base_index,
            base_factory_va,
        });
        self.log.push(VariantEvent::VariantAdded {
            name: name.to_string(),
            base: base.to_string(),
        });
        Ok(())
    }

    /// 派发体 FUN_6f07a990 纯模型（事实③三轮；ECX=查询名哈希→以名承载）。
    ///
    /// 轮1 主表直接命中 → 轮2 派生兜底（基型工厂建 IFD、类型 id=基型，
    /// 事实⑤）→ 轮3 全 miss=unrecognized。「基名不在主表」子分支
    /// （0x6f957fa4）结构性不可达：注册侧形态自校保证（E-0030 先例）。
    pub fn dispatch(&self, name: &str) -> VariantDispatch<'_> {
        // 轮1：主表 33 槽走查（静态名哈希比对 ∧ 运行时在档）→
        // FUN_6f078a00(idx) 按槽调静态工厂建 IFD。
        if let Some((index, factory_va)) = self.main_entry(name) {
            return VariantDispatch::MainHit { index, factory_va };
        }
        // 轮2：运行时派生表桶走查 node[0]==查询 → 基名（node+0x18）二轮主表
        // 走查 → FUN_6f078a00(基型 idx)：基型工厂建 IFD，类型 id=基型。
        if let Some(node) = self.derived.iter().find(|n| n.name == name) {
            let (base_index, base_factory_va) = self
                .main_entry(&node.base)
                .expect("基名必落主表（注册侧形态自校保证）");
            return VariantDispatch::DerivedFallback {
                base_index,
                base_factory_va,
                node,
            };
        }
        // 轮3：全 miss（0x6f957f74 串）。
        VariantDispatch::Unrecognized
    }

    /// 类型名表（33 主 + 7 派生 = 40，建入序）。
    pub fn type_names(&self) -> &[TypeNameEntry] {
        &self.type_names
    }

    /// 运行时派生表节点（boot 一次 7 条，表序=静态表序）。
    pub fn derived(&self) -> &[VariantNode] {
        &self.derived
    }

    /// 派生名查节点（运行时派生表纯查；未命中 `None`）。
    pub fn find_derived(&self, name: &str) -> Option<&VariantNode> {
        self.derived.iter().find(|n| n.name == name)
    }

    /// FUN_6f07a930 调用计数（幂等观测面）。
    pub fn main_reg_count(&self) -> usize {
        self.main_reg_count
    }

    /// 观察事件全序。
    pub fn log(&self) -> &[VariantEvent] {
        &self.log
    }

    /// 主表条目查（名→（槽位, 静态工厂））；轮1/轮2 二轮走查共用。
    fn main_entry(&self, name: &str) -> Option<(usize, u32)> {
        self.type_names.iter().find_map(|e| match e {
            TypeNameEntry::Main {
                name: n,
                index,
                factory_va,
            } if n == name => Some((*index, *factory_va)),
            _ => None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc_of(text: &str) -> Document {
        let d = super::super::parse(text).unwrap();
        d
    }

    #[test]
    fn same_kind_required() {
        let docs = vec![doc_of(
            "Frame \"TEXT\" \"a\" INHERITS \"b\" { }\nFrame \"BACKDROP\" \"b\" { }\n",
        )];
        // Frame←Frame 合法（类型串不同不碍——E-0024 语料 606 处）
        assert!(Registry::build(&docs).is_ok());
        let docs = vec![doc_of(
            "Texture \"t\" INHERITS \"s\" { }\nString \"s\" { }\n",
        )];
        assert_eq!(
            Registry::build(&docs).unwrap_err(),
            RegistryError::CrossKind {
                name: "t".into(),
                template: "s".into()
            }
        );
    }

    #[test]
    fn cycle_detected() {
        let docs = vec![doc_of(
            "Frame \"TEXT\" \"a\" INHERITS \"b\" { }\nFrame \"TEXT\" \"b\" INHERITS \"a\" { }\n",
        )];
        assert!(matches!(
            Registry::build(&docs),
            Err(RegistryError::Cycle(_))
        ));
    }

    #[test]
    fn forward_reference_and_duplicate() {
        // 前向引用（同文件后定义）合法
        let docs = vec![doc_of(
            "Frame \"TEXT\" \"a\" INHERITS \"later\" { }\nFrame \"TEXT\" \"later\" { }\n",
        )];
        assert!(Registry::build(&docs).is_ok());
        // 重名拒绝
        let docs = vec![doc_of(
            "Frame \"TEXT\" \"x\" { }\nFrame \"TEXT\" \"x\" { }\n",
        )];
        assert_eq!(
            Registry::build(&docs).unwrap_err(),
            RegistryError::Duplicate("x".into())
        );
    }
}
