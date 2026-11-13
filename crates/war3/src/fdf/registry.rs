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

// ─────────────────────────
// E-0225 FDF 工厂机制面（纯消费追加段）
// ─────────────────────────
//
// 证据：docs/evidence/e0225.md（七面定谳）；raw=evidence/raw/out-20261113052*-
// e0225{a,b,c,d}-*.json 四 job 23 调用；摘要=evidence/summaries/e0225-factory-face.txt
// （自足）；探针=parsers/probe_e0225_factory_face.py v1.1（双跑同 sha256，断言全
// PASS）。目标 Game.dll sha256 e04d1716…7b09d0c3a。本段只落静态机制模型
// （活档锚+纯查询函数+守卫状态机），不实现任何运行时行为——IFD/def 建树、
// 装配递归、槽55 初始化归后续刀面，不在本段宣称。
//
// 事实①（工厂被调语义）：33 注册工厂+默认厂 0x6f073bc0 全 .text E8 rel32 扫描
//   零直调；每厂全库恰 1 处 dword 数据引用=主表 0x6f956ee8 本身槽位；唯一被调
//   通道=FUN_6f078a00 按槽读 PTR_FUN_6f956eec[idx*2] 间接调用（通道模型在
//   frametype.rs 追加段）。构造体=FRAMEHASHNODE 家族链式构造（vtable 逐级换装）；
//   直调计数锚：BASE 构造 0x6f06f570 恰 5 / FRAME 0x6f06f750 恰 8 / SIMPLEFRAME
//   0x6f06fbf0 恰 5 / CONTROL·BUTTON 共用 0x6f07fe00 恰 15——全落工厂带与父构造链内。
// 事实②（IFD→包装桥接）：FRAME 构造 `in_ECX[0x40]=0`＝def+0x100 清零
//   （COMPLEXFRAMEHASHNODE 0x104 恰含 +0x100；BASE 0x50 不含——位 0x2 门=字段
//   存在性守卫）。装入通道：a) GLUE 变体换装（E-0173 [`install_channels`]）；
//   b) 空槽惰性 FUN_6f090750→FUN_6f090e30（raw 体在库）：具名模板 FUN_6f092050
//   命中→*out=节点+0x1c、返节点+0x18；未中→`*(&DAT_6fb66230+id*4)`。读方唯一
//   FUN_6f090750，callers 恰四：SetScreen 门 0x6f0909c0（E-0059）/MENU 装配
//   FUN_6f094510（def+0x12c/+0x130 两子件通道，建成后 FUN_6f0ac110/0ac160）/批量
//   走查 FUN_6f0957b0（+0x44 子链 def+0x48&2 门；caller=FRAME 装配 0x6f092a90）/
//   同带走查 FUN_6f095cb0。建成后 FUN_6f095a50 装配走查（0x6f95a4a0[obj+0x2c]
//   分发）→槽55(+0xdc) FDF 初始化，失败槽54(+0xd8)(1) 卸载。E-0052 未决②
//   （桥接链）就此收口。
// 事实③（+0x48 位掩码初始化）：规则=每构造先调父构造（param_1 同槽位 id 透传）
//   再 `def+0x48(=in_ECX[0x12]) |= 字面量`；BASE 构造 0x6f06f570 存
//   +0x2c(=in_ECX[0xb])=param_1 且 |=1。33 型全表见 [`TYPE_CTOR_ROWS`]（raw 伪码
//   字面逐行溯源）。结构性发现：SIMPLE 族根=BASE 不经 FRAME（位 1 恒缺、位
//   0x8000000=SIMPLEFRAME 谱系）；BACKDROP 派自 MODEL；SCROLLBAR 派自 SLIDER；
//   LISTBOXITEM 派自 TEXT；TEXTBUTTON 额外置 BUTTON 位(8)；BUTTON 与 CONTROL
//   共用构造无 own 位（写入字面 4=CONTROL 位）。E-0027 相容检查
//   `(目标+0x48)&(1<<((目标+0x2c)&0x1f))` 两字段同源闭合（[`compat_gate`]）。
//   E-0173 未决①（位 0x2/0x8000000 逐型取值表）就此全表闭合：位 0x2=FRAME 谱系
//   （含 +0x100 字段的型），位 0x8000000=SIMPLE 谱系（+0x12c 通道型）。
// 事实④（按型默认包装表）：DAT_6fb66230 39 槽（[`WRAPPER_TABLE_VALUES`]）——
//   [0]/[2]/[38]=0＝BASE/CONTROL/SIMPLEMESSAGEFRAME 真无默认包装；[27..32]=0×6=
//   注册槽 id 空间与运行时 id 空间的洞（SIMPLE 族经运行时 id 33..38 命中 [33..37]
//   五值——表几何强推断，写入点未定位=e0225 未决③）；其余 30 槽有值。E-0052
//   未决③「无包装 8 型」修正为 3 型（勘误候选按档注记，不改原档结论文字）。
// 事实⑤（兜底表填充方）：0x6fbb9050=TSHashTable<FRAMETYPETAGS,HASHKEY_NONE> 空表
//   （构造 FUN_6f077a90 raw 体：桶 in_ECX[7]=0、掩码 in_ECX[9]=0xffffffff），全库
//   xrefs 恰五址（CRT 桩×2/析构带×2/EH×1）零业务引用；读侧 FUN_6f0785b0 含
//   `MOV EAX,[0x6fbb9074]; CMP EAX,-1; JZ` 短路序（本段测试活字节钉死）——掩码恒
//   -1 ⇒ 兜底分支静态永不命中。E-0066 未决①定案（无静态填充方，预留 API 面）。
// 事实⑥（数组 2/3/4 语义）：FUN_6f078700=重复属性守卫（[`AttrRowCopy`]）——
//   this=FUN_6f07c2b0 第 4 参 0x101 dword 行栈副本（0x6f078678 `MOV ECX,[EBP+0x14]`
//   指令级，E-0085 未决③闭合）。副本布局：[0]=count/[1..0x40]=token/[0x41..0x80]
//   =valC（数组2）/[0x81..0xc0]=valB（数组3）/[0xc1..0x100]=seen（数组4）。定案：
//   valB（行+0x208、条目+0xc）=块内可重复旗标；数组4（行+0x308 建表器恒 0 写入）
//   =运行时已出现位图；valC（数组2）无消费方恒 0=死列。命中重复且 valB=0 →
//   返 0 → FUN_6f07fa10 duplicate 错误面（E-0085 在档）。
// 事实⑦（bit==32 别名）：SIMPLEMESSAGEFRAME（槽 32）构造无 own 位可置（链仅
//   BASE|SIMPLEFRAME）；建表器过滤 `test mask,1<<(bit&31)` 使 bit==32 → 1<<0，而
//   全体构造链根 BASE 恒置位 0 ⇒ 六条 bit==32 静态条目（token 0x1a5/0x16b/0x1d9/
//   0x173/0x174/0x170）=全类型通用属性（SIMPLEMESSAGEFRAME 经同一别名命中自身）。
//   位 3（TEXTBUTTON |=8）/位 26（SIMPLETOP |=0x4000000）均可达。
//
// **勘误候选注记（按档，不改他档结论文字）**——本刀消费面直接涉及三条，以
//   常量+测试断言承载，归属窗复核后落原档：
//   ①E-0052 未决③/摘要二「无包装 8 型」→ **3 型**（BASE/CONTROL/SIMPLEMESSAGEFRAME；
//     带内包装族 29 体=25+4 缺口行两跳板两直体）——事实④；
//   ②E-0069 未决②「valB 疑块内语句位」→ **块内可重复旗标**——事实⑥；
//   ③E-0066 未决③/E-0069 事实④/E-0073「缺 3/26=守卫尾派发槽」→ **读法作废**
//     （位 3/26 可达，缺项=设计/语料缺席）——事实⑦。
//   另三条以锚承载：E-0188 装配表两段=同一索引空间续段（[27..32] 恒空、六值在
//   +0x84，xrefs 0x6f95a524 空）；E-0075 vftable 实锚=TSHashTable<FRAMETYPETAGS,
//   HASHKEY_NONE>；E-0085 栈副本消费方=FUN_6f078700。
// **新发现注记（本窗消费中发现，归归属窗复核）**：e0225 摘要 33 型掩码全表的
//   六行十六进制转写与 raw 伪码 OR 字面合成值不符——BACKDROP（槽 7）摘要 0x83
//   漏链上 MODEL 位 0x80000（raw：父构造=MODEL ctor |=0x80000 → 合成 0x80083，
//   摘要自身链记号 [MO,F,B] 已含 MO 却未计入）；SIMPLE 族五行（槽 27/28/29/30/
//   31）摘要 0x80000001/0x90000001/0xA0000001/0xE0000001/0x18000001 vs raw 合成
//   0x08000001/0x18000001/0x28000001/0x68000001/0x88000001，且摘要值与同档事实⑦
//   「SIMPLESTATUSBAR 已占 1<<31」自相矛盾——本段以 raw 字面为准（事实可追溯
//   原始输入）；摘要「MENU 装配=装配表[21]」与探针/活档 0 基槽读（0x6f094510
//   落槽 20、FRAME 装配 0x6f092a90 落槽 1 同口径）不符——按活档取槽 20。
//
// **未决沿留（不实现，不猜回退）**：①FUN_6f078a00 间接调用的寄存器实参形态
//   （ECX=ESI 来源）沿 E-0173；②DAT_6fb66230[16]/[17] 与注册槽 16/17（LISTBOX/
//   STATUSBAR）交叉=与 E-0052 行序倒挂同象，语义未证（表字节为准）；③SIMPLE 族
//   运行时 id 33..38 写入点未定位（[`runtime_id_of_registration`]=表几何强推断）；
//   ④SIMPLEMESSAGEFRAME 运行时创建路径未闭（表槽 0+CSimpleMessageFrame.cpp 单元
//   方法〔FUN_6f0c1e10/FUN_6f0c2070/FUN_6f0c2e80×2，+0x12c 守卫形〕非分配包装）；
//   ⑤FRAMETYPETAGS 预留面外部注册不可静态证；⑥valC 死列如出现非零使用再启；
//   ⑦BUTTON 行自槽位相容门=假（掩码 0x17 缺 own 位 3——E-0027 公式逐行事实），
//   以 BUTTON 型 def 为 INHERITS 目标的原版后果（conflicting types 面上语料分布）
//   不在本刀静态范围，沿留。

/// E-0225 活档锚（被调通道/构造链/桥接/包装表/兜底表/属性守卫/位别名）。
pub mod factory_targets {
    // ---- 事实①（被调通道/构造体直调计数锚） ----
    /// 按槽工厂调用体（=frametype::SLOT_FACTORY_CALLER，同一锚双面）。
    pub const SLOT_CALL_BODY: u32 = 0x6f07_8a00;
    /// 默认/兜底工厂（33 注册厂之外唯一第四层；零直调集合成员）。
    pub const DEFAULT_FACTORY: u32 = 0x6f07_3bc0;
    /// 主表基址（=frametype::TABLE_VA）。
    pub const MAIN_TABLE: u32 = 0x6f95_6ee8;
    /// 槽 0 工厂字段=PTR_FUN_6f956eec（FUN_6f078a00 槽读式基址）。
    pub const FACTORY_FIELD_TABLE: u32 = 0x6f95_6eec;
    /// 主表注册型数。
    pub const MAIN_TABLE_TYPES: usize = 33;
    /// BASE 构造体及其全库直调计数（探针 D 节 E8 扫描；调用点=工厂带+父构造链）。
    pub const BASE_CTOR: u32 = 0x6f06_f570;
    pub const BASE_CTOR_DIRECT_CALLS: usize = 5;
    /// FRAME 构造体（+0x100 清零执行者）及其直调计数。
    pub const FRAME_CTOR: u32 = 0x6f06_f750;
    pub const FRAME_CTOR_DIRECT_CALLS: usize = 8;
    /// SIMPLEFRAME 构造体（SIMPLE 族根构造；根=BASE 不经 FRAME）及其直调计数。
    pub const SIMPLEFRAME_CTOR: u32 = 0x6f06_fbf0;
    pub const SIMPLEFRAME_CTOR_DIRECT_CALLS: usize = 5;
    /// CONTROL/BUTTON 共用构造体（写入字面 4=CONTROL 位；BUTTON 无 own 位）。
    pub const CONTROL_CTOR: u32 = 0x6f07_fe00;
    pub const CONTROL_CTOR_DIRECT_CALLS: usize = 15;
    /// TEXTBUTTON 构造体（额外置 BUTTON 位 8 | 自身位 0x100）。
    pub const TEXTBUTTON_CTOR: u32 = 0x6f08_3ed0;
    /// SIMPLEMESSAGEFRAME 构造体（无 own 位可置——事实⑦根源）。
    pub const SIMPLEMESSAGEFRAME_CTOR: u32 = 0x6f08_e0d0;

    /// def 节点字段：+0x48 位掩码（构造链 OR 写入）/ +0x2c 类型 id（BASE 构造存
    /// param_1）——E-0027 相容检查两字段同源。
    pub const DEF_OFF_TYPE_BITS: usize = 0x48;
    pub const DEF_OFF_TYPE_ID: usize = 0x2c;
    /// BASE 节点尺寸 0x50（不含 +0x100）/ COMPLEX 节点 0x104（恰含）——
    /// 位 0x2 门=「有 +0x100 字段」的存在性守卫（字节级自洽）。
    pub const BASE_NODE_SIZE: usize = 0x50;
    pub const COMPLEX_NODE_SIZE: usize = 0x104;
    /// FRAME 构造清零 dword 序号：`in_ECX[0x40]=0` → 字节偏移 0x100（事实②初始化）。
    pub const FRAME_CTOR_ZERO_DWORD: usize = 0x40;

    // ---- 事实②（桥接链锚；E-0052 未决②收口/E-0059 未决⑤⑥收口） ----
    /// +0x100 读方唯一 `FUN_6f090750`（空则惰性→(*builder)(param_2)→装配走查）。
    pub const WRAP_READER: u32 = 0x6f09_0750;
    /// 读方读取的构建器槽偏移：this+0x100（this=FUN_6f06aef0 名查节点）；
    /// 与 E-0173 `IFD_OFF_GLUE_FACTORY` 同一偏移（装入/读取两侧同槽）。
    pub const WRAP_SLOT_OFF: usize = 0x100;
    /// FUN_6f090750 callers 恰四（job A）。
    pub const WRAP_READER_CALLERS: [u32; 4] = [0x6f09_09c0, 0x6f09_4510, 0x6f09_57b0, 0x6f09_5cb0];
    /// SetScreen 就绪门（FUN_6f06aef0 取名查节点→obj+0x48&2→FUN_6f090750；E-0059）。
    pub const SETSCREEN_GATE: u32 = 0x6f09_09c0;
    /// FRAMEHASHNODE 名查体（Ordinal_590 哈希/+0x1c 桶/+0x24 掩码/Ordinal_508 复核
    /// →返节点本体）——E-0059 未决⑤收口：对象=名查节点，就绪位=def+0x48 位 1。
    pub const NAME_LOOKUP: u32 = 0x6f06_aef0;
    /// 空槽惰性解析体（raw 体在库：具名命中→*out=+0x1c、返+0x18；未中→包装表）。
    pub const LAZY_RESOLVER: u32 = 0x6f09_0e30;
    /// 具名模板哈希查（FUN_6f090e30 命中分支）。
    pub const NAMED_TEMPLATE_LOOKUP: u32 = 0x6f09_2050;
    /// 当前模板名取值（惰性入口 FUN_6f0516f0）。
    pub const CURRENT_TEMPLATE_NAME: u32 = 0x6f05_16f0;
    /// 具名模板节点：返值偏移 +0x18 / builder 出参偏移 +0x1c。
    pub const NAMED_NODE_RET_OFF: usize = 0x18;
    pub const NAMED_NODE_OUT_OFF: usize = 0x1c;
    /// 建成后装配走查器（0x6f95a4a0[obj+0x2c] 按型分发，E-0168/E-0188）。
    pub const ASSEMBLY_WALKER: u32 = 0x6f09_5a50;
    /// 装配分发表基址（39 槽；[27..32] 恒空洞，[33..38] SIMPLE 族续段）。
    pub const ASSEMBLY_DISPATCH_TABLE: u32 = 0x6f95_a4a0;
    /// 分发索引字段：obj+0x2c（=def+0x2c 类型 id 同源）。
    pub const ASSEMBLY_DISPATCH_ENTRY_OFF: usize = 0x2c;
    /// 槽55(+0xdc) FDF 初始化 / 槽54(+0xd8)(1) 失败卸载（E-0008 切屏同槽三角自洽）。
    pub const SLOT55_INIT_OFF: usize = 0xdc;
    pub const SLOT54_UNLOAD_OFF: usize = 0xd8;
    /// MENU 装配函数 FUN_6f094510（0 基槽 20；摘要「[21]」转写偏差见段注记）。
    pub const MENU_ASSEMBLY: u32 = 0x6f09_4510;
    /// MENU 装配在装配分发表的 0 基槽位（活档 0x6f95a4a0+20*4=0x6f094510）。
    pub const MENU_ASSEMBLY_SLOT: usize = 20;
    /// FRAME 装配函数 FUN_6f092a90（0 基槽 1；批量走查 FUN_6f0957b0 的 caller）。
    pub const FRAME_ASSEMBLY: u32 = 0x6f09_2a90;
    pub const FRAME_ASSEMBLY_SLOT: usize = 1;
    /// 批量走查器（+0x44 子链逐 def+0x48&2 门→FUN_6f090750）。
    pub const BATCH_WALKER: u32 = 0x6f09_57b0;
    /// 同带走查器（callers 带=0x6f095xxx 同带）。
    pub const SAME_BAND_WALKER: u32 = 0x6f09_5cb0;
    /// 子帧链字段 def+0x44（批量走查遍历起点）与门掩码 def+0x48&2。
    pub const CHILD_CHAIN_OFF: usize = 0x44;
    pub const CHILD_GATE_MASK: u32 = 0x2;
    /// MENU 装配内三门：+0x128（装配走查+0x168 载荷）/+0x12c、+0x130（两子件经
    /// FUN_6f090750 实例化→FUN_6f0ac110/0ac160）——+0x12c 通道装配消费实证
    /// （E-0173 未决①后半闭合）。
    pub const MENU_PAYLOAD_GATE_OFF: usize = 0x128;
    pub const MENU_PAYLOAD_OFF: usize = 0x168;
    pub const MENU_CHILD_A_OFF: usize = 0x12c;
    pub const MENU_CHILD_B_OFF: usize = 0x130;
    pub const MENU_CHILD_A_POST: u32 = 0x6f0a_c110;
    pub const MENU_CHILD_B_POST: u32 = 0x6f0a_c160;

    // ---- 事实④（按型默认包装表） ----
    /// DAT_6fb66230 表基址（FUN_6f090e30 未中回退 `*(&DAT_6fb66230+id*4)`）。
    pub const WRAPPER_TABLE: u32 = 0x6fb6_6230;
    /// 表槽宽 39（0..38；[33..38]=SIMPLE 族运行时 id 续段）。
    pub const WRAPPER_TABLE_SLOTS: usize = 39;

    // ---- 事实⑤（兜底表） ----
    /// TSHashTable&lt;FRAMETYPETAGS,HASHKEY_NONE&gt; 对象基址（vftable 实锚；
    /// E-0075 事实②标注勘误候选按档注记）。
    pub const FALLBACK_TABLE_OBJ: u32 = 0x6fbb_9050;
    /// 桶/掩码全局（对象 +0x1c/+0x24；读侧 FUN_6f0785b0 直读两址）。
    pub const FALLBACK_BUCKETS: u32 = 0x6fbb_906c;
    pub const FALLBACK_MASK: u32 = 0x6fbb_9074;
    /// 空表构造体（raw 体：桶=0、掩码 in_ECX[9]=-1）与读侧体（CMP -1; JZ 短路）。
    pub const FALLBACK_CTOR: u32 = 0x6f07_7a90;
    pub const FALLBACK_READ_SIDE: u32 = 0x6f07_85b0;
    /// 0x6fbb9050 全库 xrefs 恰五址（CRT 桩×2/析构带×2/EH×1；零业务引用）。
    pub const FALLBACK_XREFS: [u32; 5] = [
        0x6f00_2900,
        0x6f00_290f,
        0x6f94_34f4,
        0x6f94_3505,
        0x6f8b_2670,
    ];
    /// vftable 模板名实锚（Ghidra 名；E-0075 标注勘误候选按档注记）。
    pub const FALLBACK_VFTABLE_NAME: &str = "TSHashTable<FRAMETYPETAGS,HASHKEY_NONE>";

    // ---- 事实⑥（重复属性守卫） ----
    /// 守卫体 FUN_6f078700；callsite 0x6f078678（`MOV ECX,[EBP+0x14]`）；宿主=
    /// Frame 语句 FUN_6f07c2b0；错误面 FUN_6f07fa10（E-0085 在档）。
    pub const DUPLICATE_GUARD: u32 = 0x6f07_8700;
    pub const DUPLICATE_GUARD_CALLSITE: u32 = 0x6f07_8678;
    pub const DUPLICATE_GUARD_HOST: u32 = 0x6f07_c2b0;
    pub const DUPLICATE_ERROR_FACE: u32 = 0x6f07_fa10;
    /// 行栈副本宽（0x101 dword=count+数组1..4）与段内 dword 偏移。
    pub const GUARD_COPY_DWORDS: usize = 0x101;
    pub const GUARD_OFF_COUNT: usize = 0x00;
    pub const GUARD_OFF_TOKEN: usize = 0x01;
    pub const GUARD_OFF_VALC: usize = 0x41;
    pub const GUARD_OFF_VALB: usize = 0x81;
    pub const GUARD_OFF_SEEN: usize = 0xc1;
    /// 源行（DAT_6fbb898c+4+id*0x430 行内）三数组偏移与条目 valB 偏移。
    pub const ROW_OFF_VALC: usize = 0x108;
    pub const ROW_OFF_VALB: usize = 0x208;
    pub const ROW_OFF_SEEN: usize = 0x308;
    pub const ENTRY_OFF_VALB: usize = 0xc;

    // ---- 事实⑦（bit==32 别名=全类型通用六条） ----
    /// 六条 bit==32 静态条目 token（#164..#169；E-0066 建表器反汇编在档）。
    pub const UNIVERSAL_BIT0_TOKENS: [u32; 6] = [0x1a5, 0x16b, 0x1d9, 0x173, 0x174, 0x170];
    /// 六条目 fnA 处理器（与 token 同序）。
    pub const UNIVERSAL_BIT0_FNA: [u32; 6] = [
        0x6f08_e2f0,
        0x6f08_e260,
        0x6f08_e580,
        0x6f08_e400,
        0x6f08_e510,
        0x6f08_e360,
    ];
}

/// DAT_6fb66230 按型默认包装表 39 槽全景（事实④；探针 B 节 v1.1 全 dump，
/// tests/fdf_factory_e0225.rs 活档逐槽对读钉死）。[0]/[2]/[38]=0=真无默认包装；
/// [27..32]=0×6=注册槽 id 空间洞（SIMPLE 族走运行时 id 33..38，未决③推断）。
pub const WRAPPER_TABLE_VALUES: [u32; 39] = [
    0x0000_0000, // [0]  BASE（真无）
    0x6f0a_1760, // [1]  FRAME → Ordinal_401(0x168,"CFrame.cpp",0xe2)→ctor FUN_6f0a0b80
    0x0000_0000, // [2]  CONTROL（真无）
    0x6f08_e670, // [3]  BUTTON（FrameDef.cpp 行48 CButtonFrame）
    0x6f08_ecb0, // [4]  SPRITE（行84 CSpriteFrame）
    0x6f08_ed40, // [5]  MESSAGE（行87 CMessageFrame）
    0x6f08_edd0, // [6]  TEXT（跳板→FUN_6f0a9560 CTextFrame，E-0168 合）
    0x6f08_e700, // [7]  BACKDROP（行51 CBackdropFrame）
    0x6f08_e790, // [8]  TEXTBUTTON（跳板→FUN_6f0b2230 CTextButtonFrame）
    0x6f08_e7a0, // [9]  CHECKBOX（行57 CCheckBox）
    0x6f08_e830, // [10] EDITBOX（CEditBox.h:0xa8→ctor FUN_6f0ae290）
    0x6f08_e8c0, // [11] SLIDER（行63 CSlider）
    0x6f08_e950, // [12] SCROLL（行66 CScrollFrame）
    0x6f08_e9e0, // [13] SCROLLBAR（行69 CScrollBar）
    0x6f08_ea70, // [14] RADIOGROUP（行72 CRadioGroup）
    0x6f08_eb00, // [15] LISTBOXITEM（行75 CListBoxItem）
    0x6f08_eb90, // [16] LISTBOX（行78 CListBox）
    0x6f08_ec20, // [17] STATUSBAR（行81 CStatusBar）
    0x6f08_ee70, // [18] HIGHLIGHT（CHighlightFrame.h:0x47→ctor FUN_6f0a66a0）
    0x6f08_ede0, // [19] MODEL（行93 CModelFrame）
    0x6f08_ef00, // [20] DIALOG（行99 CDialog）
    0x6f08_ef90, // [21] MENU（行102 CMenu）
    0x6f08_f020, // [22] POPUPMENU（行105 CPopupMenu）
    0x6f08_f0b0, // [23] CHATDISPLAY（行108 CChatDisplay）
    0x6f08_f140, // [24] TEXTAREA（行111 CTextArea）
    0x6f08_f1d0, // [25] LISTBUTTON（行114 CListButton）
    0x6f08_f260, // [26] SIMPLETOP（行117 CSimpleTop）
    0x0000_0000, // [27] SIMPLEFRAME（注册槽洞——运行时 id 33）
    0x0000_0000, // [28] SIMPLEGRID（洞——运行时 id 34）
    0x0000_0000, // [29] SIMPLEBUTTON（洞——运行时 id 35）
    0x0000_0000, // [30] SIMPLECHECKBOX（洞——运行时 id 36）
    0x0000_0000, // [31] SIMPLESTATUSBAR（洞——运行时 id 37）
    0x0000_0000, // [32] SIMPLEMESSAGEFRAME（洞——运行时 id 38）
    0x6f08_f2f0, // [33] CSimpleFrame（行121；FUN_6f0b8c00=vftable 直锚）
    0x6f08_f370, // [34] CSimpleGrid（行124）
    0x6f08_f3f0, // [35] CSimpleButton（行127）
    0x6f08_f470, // [36] CSimpleCheckbox（行130）
    0x6f08_f4f0, // [37] CSimpleStatusBar（行133；FUN_6f0bbfa0 链上）
    0x0000_0000, // [38] SIMPLEMESSAGEFRAME 运行时 id——真无默认包装
];

/// 装配分发表 0x6f95a4a0 39 槽全景（事实②装配走查分发面；探针 C 节全 dump，
/// 测试活档对读钉死）。[27..32] 恒空洞；[33..38]=SIMPLE 族运行时 id 续段
/// （E-0188「27+6=33 型」读法勘误候选按档注记：同一索引空间续段，非独立二表）。
pub const ASSEMBLY_DISPATCH_TABLE_VALUES: [u32; 39] = [
    0x6f09_2a80, // [0]
    0x6f09_2a90, // [1]  FRAME 装配
    0x6f09_2c50, // [2]
    0x6f09_2e60, // [3]
    0x6f09_2e70, // [4]
    0x6f09_2f70, // [5]
    0x6f09_2fd0, // [6]
    0x6f09_32b0, // [7]
    0x6f09_3690, // [8]
    0x6f09_3730, // [9]
    0x6f09_37d0, // [10]
    0x6f09_3a60, // [11]
    0x6f09_3c10, // [12]
    0x6f09_3ca0, // [13]
    0x6f09_3e40, // [14]
    0x6f09_3ef0, // [15]
    0x6f09_4010, // [16]
    0x6f09_4110, // [17]
    0x6f09_4210, // [18]
    0x6f09_43d0, // [19]
    0x6f09_4510, // [20] MENU 装配（摘要「[21]」转写偏差，活档为准）
    0x6f09_45a0, // [21]
    0x6f09_46d0, // [22]
    0x6f09_47a0, // [23]
    0x6f09_4840, // [24]
    0x6f09_4920, // [25]
    0x6f09_4960, // [26]
    0x0000_0000, // [27] 空洞
    0x0000_0000, // [28] 空洞
    0x0000_0000, // [29] 空洞
    0x0000_0000, // [30] 空洞
    0x0000_0000, // [31] 空洞
    0x0000_0000, // [32] 空洞
    0x6f09_49b0, // [33] SIMPLE 族运行时 id 续段（0x6f95a524，xrefs 全库空）
    0x6f09_4a00, // [34]
    0x6f09_4a80, // [35]
    0x6f09_4b50, // [36]
    0x6f09_4ba0, // [37]
    0x6f09_4be0, // [38]
];

/// 一条 33 型构造链行（事实③；raw 伪码逐行溯源——OR 字面量与父构造调用序）。
///
/// `chain` = 祖先类型槽位序（先根后叶；其位由各自构造体写入）；`writes` = 本行
/// 构造体执行路径上的 +0x48 OR 字面量（执行序；共用构造体的字面计入共用两行）。
/// 掩码合成见 [`compose_mask`]；掩码终值以 raw 字面合成为准（摘要 SIMPLE 族五行
/// 十六进制转写与 raw 不符，段注记在档）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CtorRow {
    /// 注册槽位 id（0..32；= BASE 构造存 +0x2c 的字面实参）。
    pub slot: usize,
    /// 类型名（主表名，E-0015/E-0030）。
    pub name: &'static str,
    /// 构造体 VA（工厂带内直调目标；BUTTON/CONTROL 共用）。
    pub ctor_va: u32,
    /// 祖先构造链（槽位序；SIMPLE 族根=BASE 不经 FRAME）。
    pub chain: &'static [usize],
    /// 本构造体 OR 字面量（执行序）。
    pub writes: &'static [u32],
}

/// 33 型构造链全表（事实③；链/字面=job A+B 32 体 raw 伪码逐行溯源）。
pub const TYPE_CTOR_ROWS: [CtorRow; 33] = [
    CtorRow {
        slot: 0,
        name: "BASE",
        ctor_va: 0x6f06_f570,
        chain: &[],
        writes: &[0x1],
    },
    CtorRow {
        slot: 1,
        name: "FRAME",
        ctor_va: 0x6f06_f750,
        chain: &[0],
        writes: &[0x2],
    },
    CtorRow {
        slot: 2,
        name: "CONTROL",
        ctor_va: 0x6f07_fe00,
        chain: &[0, 1, 4],
        writes: &[0x4],
    },
    CtorRow {
        slot: 3,
        name: "BUTTON",
        ctor_va: 0x6f07_fe00,
        chain: &[0, 1, 4],
        writes: &[0x4],
    },
    CtorRow {
        slot: 4,
        name: "SPRITE",
        ctor_va: 0x6f08_0e50,
        chain: &[0, 1],
        writes: &[0x10],
    },
    CtorRow {
        slot: 5,
        name: "MESSAGE",
        ctor_va: 0x6f08_1200,
        chain: &[0, 1],
        writes: &[0x20],
    },
    CtorRow {
        slot: 6,
        name: "TEXT",
        ctor_va: 0x6f08_1530,
        chain: &[0, 1, 4, 2],
        writes: &[0x40],
    },
    CtorRow {
        slot: 7,
        name: "BACKDROP",
        ctor_va: 0x6f08_2490,
        chain: &[0, 1, 19],
        writes: &[0x80],
    },
    CtorRow {
        slot: 8,
        name: "TEXTBUTTON",
        ctor_va: 0x6f08_3ed0,
        chain: &[0, 1, 4, 2],
        writes: &[0x8, 0x100],
    },
    CtorRow {
        slot: 9,
        name: "CHECKBOX",
        ctor_va: 0x6f08_4340,
        chain: &[0, 1, 4, 2],
        writes: &[0x200],
    },
    CtorRow {
        slot: 10,
        name: "EDITBOX",
        ctor_va: 0x6f08_48f0,
        chain: &[0, 1, 4, 2],
        writes: &[0x400],
    },
    CtorRow {
        slot: 11,
        name: "SLIDER",
        ctor_va: 0x6f08_5530,
        chain: &[0, 1, 4, 2],
        writes: &[0x800],
    },
    CtorRow {
        slot: 12,
        name: "SCROLL",
        ctor_va: 0x6f08_5e10,
        chain: &[0, 1],
        writes: &[0x1000],
    },
    CtorRow {
        slot: 13,
        name: "SCROLLBAR",
        ctor_va: 0x6f08_6110,
        chain: &[0, 1, 4, 2, 11],
        writes: &[0x2000],
    },
    CtorRow {
        slot: 14,
        name: "RADIOGROUP",
        ctor_va: 0x6f08_6930,
        chain: &[0, 1, 4, 2],
        writes: &[0x4000],
    },
    CtorRow {
        slot: 15,
        name: "LISTBOXITEM",
        ctor_va: 0x6f08_7ee0,
        chain: &[0, 1, 4, 2, 6],
        writes: &[0x8000],
    },
    CtorRow {
        slot: 16,
        name: "LISTBOX",
        ctor_va: 0x6f08_8380,
        chain: &[0, 1, 4, 2],
        writes: &[0x10000],
    },
    CtorRow {
        slot: 17,
        name: "STATUSBAR",
        ctor_va: 0x6f08_9ff0,
        chain: &[0, 1, 4],
        writes: &[0x20000],
    },
    CtorRow {
        slot: 18,
        name: "HIGHLIGHT",
        ctor_va: 0x6f08_a540,
        chain: &[0, 1],
        writes: &[0x40000],
    },
    CtorRow {
        slot: 19,
        name: "MODEL",
        ctor_va: 0x6f08_af40,
        chain: &[0, 1],
        writes: &[0x80000],
    },
    CtorRow {
        slot: 20,
        name: "DIALOG",
        ctor_va: 0x6f08_b1a0,
        chain: &[0, 1],
        writes: &[0x100000],
    },
    CtorRow {
        slot: 21,
        name: "MENU",
        ctor_va: 0x6f08_b7d0,
        chain: &[0, 1, 4, 2],
        writes: &[0x200000],
    },
    CtorRow {
        slot: 22,
        name: "POPUPMENU",
        ctor_va: 0x6f08_c150,
        chain: &[0, 1, 4, 2],
        writes: &[0x400000],
    },
    CtorRow {
        slot: 23,
        name: "CHATDISPLAY",
        ctor_va: 0x6f08_c810,
        chain: &[0, 1, 4, 2],
        writes: &[0x800000],
    },
    CtorRow {
        slot: 24,
        name: "TEXTAREA",
        ctor_va: 0x6f08_ce40,
        chain: &[0, 1, 4, 2],
        writes: &[0x1000000],
    },
    CtorRow {
        slot: 25,
        name: "LISTBUTTON",
        ctor_va: 0x6f08_d420,
        chain: &[0, 1, 4, 2],
        writes: &[0x2000000],
    },
    CtorRow {
        slot: 26,
        name: "SIMPLETOP",
        ctor_va: 0x6f08_d5a0,
        chain: &[0, 1],
        writes: &[0x4000000],
    },
    CtorRow {
        slot: 27,
        name: "SIMPLEFRAME",
        ctor_va: 0x6f06_fbf0,
        chain: &[0],
        writes: &[0x8000000],
    },
    CtorRow {
        slot: 28,
        name: "SIMPLEGRID",
        ctor_va: 0x6f08_d630,
        chain: &[0, 27],
        writes: &[0x10000000],
    },
    CtorRow {
        slot: 29,
        name: "SIMPLEBUTTON",
        ctor_va: 0x6f08_d7e0,
        chain: &[0, 27],
        writes: &[0x20000000],
    },
    CtorRow {
        slot: 30,
        name: "SIMPLECHECKBOX",
        ctor_va: 0x6f08_ddb0,
        chain: &[0, 27, 29],
        writes: &[0x40000000],
    },
    CtorRow {
        slot: 31,
        name: "SIMPLESTATUSBAR",
        ctor_va: 0x6f08_df70,
        chain: &[0, 27],
        writes: &[0x80000000],
    },
    CtorRow {
        slot: 32,
        name: "SIMPLEMESSAGEFRAME",
        ctor_va: 0x6f08_e0d0,
        chain: &[0, 27],
        writes: &[],
    },
];

/// 掩码合成规则（事实③）：链槽位位（`1<<(槽位&0x1f)`，E-0027 相容检查同式）∪
/// 体内 OR 字面量。BASE 位 0 恒在（别名机制前提，事实⑦）。
pub fn compose_mask(chain: &[usize], writes: &[u32]) -> u32 {
    let mut m = 0u32;
    for &s in chain {
        m |= 1u32.wrapping_shl((s as u32) & 31);
    }
    for &w in writes {
        m |= w;
    }
    m
}

/// 一行的 +0x48 掩码终值（[`TYPE_CTOR_ROWS`] 行）。
pub fn row_mask(row: &CtorRow) -> u32 {
    compose_mask(row.chain, row.writes)
}

/// E-0027 相容检查读式（两字段同源闭合）：`(目标+0x48) & (1<<((目标+0x2c)&0x1f))`
/// 非零即相容。槽位 32 经 `&0x1f` 别名命中位 0——BASE 恒置位 0 ⇒ 恒相容
/// （事实⑦别名机制的相容检查侧）。
pub fn compat_gate(type_bits: u32, type_id: usize) -> bool {
    type_bits & (1u32.wrapping_shl((type_id as u32) & 31)) != 0
}

/// 建表器位过滤别名（事实⑦）：`test mask,1<<(bit&31)`——bit==32 → 1<<0。
/// SIMPLEMESSAGEFRAME（槽 32）无 own 位可置，其条目以本别名落到全体型
/// （BASE 恒置位 0 ⇒ 全类型通用六条）。
pub fn alias_bit(bit: u32) -> u32 {
    1u32.wrapping_shl(bit & 31)
}

/// 包装表槽查询（原式 `*(&DAT_6fb66230+id*4)`）。`Some(0)`=真无默认包装
/// （运行时 id 0/2/38）；`Some(va)`=包装体 VA；`None`=越出 39 槽（id 空间
/// 未决③面——原版读越界，不建模）。
pub fn wrapper_at(runtime_id: usize) -> Option<u32> {
    WRAPPER_TABLE_VALUES.get(runtime_id).copied()
}

/// 注册槽位 → 运行时 id（**表几何强推断=e0225 未决③**：注册槽 0..26 同槽；
/// 27..32 → +6 落 [33..38] 续段。SIMPLE 族运行时 id 写入点未定位，推断仅由
/// 两表几何支撑——调用方不得作已证语义消费）。
pub fn runtime_id_of_registration(reg_slot: usize) -> Option<usize> {
    match reg_slot {
        0..=26 => Some(reg_slot),
        27..=32 => Some(reg_slot + 6),
        _ => None,
    }
}

/// 真无默认包装三型（事实④；E-0052 未决③「8 型」修正=勘误候选①承载）。
pub const TRUE_NO_WRAPPER: [&str; 3] = ["BASE", "CONTROL", "SIMPLEMESSAGEFRAME"];

/// 兜底分支命中判据（事实⑤读侧 `CMP EAX,-1; JZ 跳过`）：掩码==-1 即短路。
/// 活档运行时掩码恒 -1（构造 FUN_6f077a90 写入；静态文件字节=初始化前零态）
/// ⇒ 兜底分支静态永不命中。
pub fn fallback_branch_taken(mask: i32) -> bool {
    mask != -1
}

/// FUN_6f078700 行栈副本模型（事实⑥；0x101 dword=count+数组1..4）。
///
/// - `tokens`（数组1）= 块内已登记 token；
/// - `valc`（数组2，源行 +0x108）= 死列（无消费方，170 条恒 0——如实保留）；
/// - `valb`（数组3，源行 +0x208、条目 +0xc）= 块内可重复旗标（E-0069 未决②
///   修正=勘误候选②承载）；
/// - `seen`（数组4，源行 +0x308 建表器恒 0 写入）= 运行时已出现位图。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttrRowCopy {
    tokens: Vec<u32>,
    valc: Vec<u32>,
    valb: Vec<u32>,
    seen: Vec<u32>,
}

impl AttrRowCopy {
    /// 由源行三列建副本（seen 恒零起——建表器恒 0 写入的运行时起点）。
    /// 三列长度必须一致；空行合法（count=0，守卫恒放行）。
    pub fn new(tokens: Vec<u32>, valc: Vec<u32>, valb: Vec<u32>) -> Self {
        assert_eq!(
            tokens.len(),
            valc.len(),
            "数组1/数组2 列长不一致（0x101 dword 副本布局破坏）"
        );
        assert_eq!(
            tokens.len(),
            valb.len(),
            "数组1/数组3 列长不一致（0x101 dword 副本布局破坏）"
        );
        let seen = vec![0u32; tokens.len()];
        Self {
            tokens,
            valc,
            valb,
            seen,
        }
    }

    /// 数组1 长度（=副本 [0] dword）。
    pub fn count(&self) -> usize {
        self.tokens.len()
    }

    /// 数组2 死列只读（无消费方——保留字节事实，不参与判定）。
    pub fn valc(&self) -> &[u32] {
        &self.valc
    }

    /// 数组4 已出现位图只读（运行时状态观测面）。
    pub fn seen(&self) -> &[u32] {
        &self.seen
    }

    /// FUN_6f078700 体（job C raw 伪码逐句）：token 线性查（count 尽→未命中，
    /// 放行）；命中 i：`seen[i]!=0 && valb[i]==0` → 拒（返 false，→FUN_6f07fa10
    /// duplicate 错误面）；否则 `seen[i]=1` 放行（返 true）。
    pub fn duplicate_guard(&mut self, token: u32) -> bool {
        if self.tokens.is_empty() {
            return true;
        }
        let Some(i) = self.tokens.iter().position(|&t| t == token) else {
            return true;
        };
        if self.seen[i] != 0 && self.valb[i] == 0 {
            return false;
        }
        self.seen[i] = 1;
        true
    }
}

/// FUN_6f090e30 惰性解析结果（事实②；raw 体两分支）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LazyResolve {
    /// 具名模板 FUN_6f092050 命中：返节点+0x18、*out=节点+0x1c。
    NamedTemplate { ret_node_18: u32, out_node_1c: u32 },
    /// 未中：按型默认包装表 DAT_6fb66230[运行时 id]（值 0=真无默认包装——
    /// 该型 def 不走表默认，e0225 事实②c）。
    DefaultTable(u32),
}

/// FUN_6f090750 读 +0x100 的源（事实②三装入通道的读取侧模型）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WrapSource {
    /// +0x100 已装值：GLUE 变体换装（E-0173 [`install_channels`] 通道 a）或
    /// 先前惰性解析结果——读方短路，不走惰性。
    Installed(u32),
    /// +0x100 空：惰性解析（通道 b）。
    Lazy(LazyResolve),
}

/// 读 +0x100 模型（事实②）：已装值短路；空槽走 FUN_6f090e30 两分支。
/// `runtime_id` 越出 39 槽返 `None`（表外 id 空间未决③，不建模）。
pub fn resolve_wrap(
    installed: Option<u32>,
    named_hit: Option<(u32, u32)>,
    runtime_id: usize,
) -> Option<WrapSource> {
    if let Some(va) = installed {
        return Some(WrapSource::Installed(va));
    }
    if let Some((ret18, out1c)) = named_hit {
        return Some(WrapSource::Lazy(LazyResolve::NamedTemplate {
            ret_node_18: ret18,
            out_node_1c: out1c,
        }));
    }
    wrapper_at(runtime_id).map(|v| WrapSource::Lazy(LazyResolve::DefaultTable(v)))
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
