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
use std::collections::BTreeMap;

// ===== 子模块与再导出（2026-11-14 规范一致性重构拆出；crate::fdf::registry::* 路径零变） =====

pub use factory_targets::*;
pub use variant_targets::*;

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
pub mod variant_targets;

/// E-0225 活档锚（被调通道/构造链/桥接/包装表/兜底表/属性守卫/位别名）。
pub mod factory_targets;

#[cfg(test)]
mod tests;
