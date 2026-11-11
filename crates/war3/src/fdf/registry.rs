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
