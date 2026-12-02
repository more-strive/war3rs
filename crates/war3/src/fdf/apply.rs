//! fdf::apply —— INHERITS 施加的 AST 级产品化（E-0041 未决①收口）。
//!
//! 证据锚：docs/EVIDENCE.md
//! - E-0053：33 个施加体——守卫=模板非空且 ≠ 目标；层级 base-first 施加序
//!   （每型先调基类施加）；WITHCHILDREN 子克隆链（BASE 体 T+0x34 门控 →
//!   遍历模板子链 → 按名查 def → 工厂派发建新帧 → 挂树）；
//! - E-0027：施加入口 FUN_6f07aae0 在 Frame 语句处理器内、宿主块属性解析
//!   **之前**施加（E-0062 FUN_6f07c2b0 序：建帧→INHERITS→施加→'{'→属性环）
//!   → 同名属性宿主胜；模板查找 FUN_6f06aef0 走全局名注册表（嵌套 INHERITS
//!   亦查顶层定义面）；
//! - E-0024：语料约束——同类继承 1278 处零跨类、WITHCHILDREN 仅 Frame 宿主
//!   388/1278、链深 1×40 + 2×1（最深 ResourceTextTemplate）；
//! - E-0041：registry 结构层（名字解析/同类硬拒/环检测/前向引用）。
//!
//! AST 级语义对应（运行时字节偏移拷贝在声明层规约为声明合并）：
//! - 标量 Property：同名就地覆盖值（宿主/后施者胜），异名按首见序追加；
//!   SetPoint 为节点序列，逐条保留（E-0116：E-0083/0085 构造与 E-0053 数组拷贝）。
//! - 子元素（Frame/Texture/String/Layer）：宿主自带恒在；模板侧子元素仅当
//!   该继承边带 WITHCHILDREN 时克隆追加（克隆的是模板**施加后**的子元素——
//!   运行时拷贝的是模板帧当前状态）；
//! - 链式：自链根向宿主逐层折叠（base-first，E-0053 层级边施加序）；
//! - 嵌套元素/帧的 INHERITS：按名查顶层注册表递归施加。

use super::registry::{DeclKind, Registry, RegistryError};
use super::{Document, ElementDecl, Entry, FrameDecl, Stmt, Value};
use std::collections::BTreeMap;

/// 施加错误（registry 校验失败的包装 + 防御项）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplyError {
    /// 注册表结构校验失败（未解析/跨类/环/重名）。
    Registry(RegistryError),
    /// 解析时名不在注册表（build 后防御，语料零例）。
    Unknown(String),
}

impl core::fmt::Display for ApplyError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            ApplyError::Registry(e) => write!(f, "注册表校验失败: {e}"),
            ApplyError::Unknown(n) => write!(f, "施加时未知定义: {n}"),
        }
    }
}

impl From<RegistryError> for ApplyError {
    fn from(e: RegistryError) -> Self {
        ApplyError::Registry(e)
    }
}

/// 施加结果：合并后的块内条目（模板先、宿主后；同名属性就地覆盖）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Resolved {
    pub entries: Vec<Entry>,
}

impl Resolved {
    /// 按名取首条属性值；SetPoint 可重复，消费全部点时须遍历 entries。
    pub fn property(&self, name: &str) -> Option<&[Value]> {
        self.entries.iter().find_map(|e| match e {
            Entry::Property { name: n, values } if n == name => Some(values.as_slice()),
            _ => None,
        })
    }

    /// 子元素计数（Frame/Texture/String/Layer；WC 克隆效果观测面）。
    pub fn child_count(&self) -> usize {
        self.entries
            .iter()
            .filter(|e| !matches!(e, Entry::Property { .. }))
            .count()
    }
}

/// 施加器：顶层声明名 → 声明体引用 + registry。
pub struct Applier<'a> {
    registry: Registry,
    frames: BTreeMap<&'a str, &'a FrameDecl>,
    elements: BTreeMap<&'a str, &'a ElementDecl>,
}

impl<'a> Applier<'a> {
    /// 从多份文档构建（内部先过 registry 全量结构校验）。
    pub fn new(docs: &'a [Document]) -> Result<Self, ApplyError> {
        let registry = Registry::build(docs)?;
        let mut frames = BTreeMap::new();
        let mut elements = BTreeMap::new();
        for doc in docs {
            for s in &doc.stmts {
                match s {
                    Stmt::Frame(f) => {
                        frames.insert(f.name.as_str(), f);
                    }
                    Stmt::Template(t) => {
                        if let Some(n) = &t.name {
                            elements.insert(n.as_str(), t);
                        }
                    }
                    _ => {}
                }
            }
        }
        Ok(Self {
            registry,
            frames,
            elements,
        })
    }

    /// 注册表只读访问（结构层查询复用）。
    pub fn registry(&self) -> &Registry {
        &self.registry
    }

    /// 施加一名顶层定义（Frame 或 Texture/String 模板）。
    pub fn resolve(&self, name: &str) -> Result<Resolved, ApplyError> {
        self.resolve_named(name, 0)
    }

    /// 深度限界的递归施加（registry 环检测已保证终止，限界为防御）。
    fn resolve_named(&self, name: &str, depth: usize) -> Result<Resolved, ApplyError> {
        let Some(def) = self.registry.get(name) else {
            return Err(ApplyError::Unknown(name.to_string()));
        };
        let template = def.template.as_deref();
        // 基座：模板链自根折叠（base-first，E-0053 施加序）。
        // 模板**属性恒施加**（E-0053 拷贝集：dword/引用采纳/点设置三类均无条件
        // 拷模板态）；**子元素**仅 WITHCHILDREN 克隆（事实⑥：T+0x34 门控的
        // 子克隆链——仅 Frame 宿主可达，E-0024 ②）。
        let mut resolved = Resolved::default();
        if let Some(tpl) = template {
            let base = self.resolve_named(tpl, depth + 1)?;
            for e in &base.entries {
                match e {
                    Entry::Property { .. } => resolved.entries.push(e.clone()),
                    _ => {
                        if def.with_children {
                            resolved.entries.push(e.clone());
                        }
                    }
                }
            }
        }
        // 宿主块：属性覆盖（同名就地）、其余追加；嵌套 INHERITS 递归施加
        let body = self.body_of(name, def.kind)?;
        self.merge_block(&mut resolved, body, depth)?;
        Ok(resolved)
    }

    fn body_of(&self, name: &str, kind: DeclKind) -> Result<&'a super::Block, ApplyError> {
        match kind {
            DeclKind::Frame => self
                .frames
                .get(name)
                .map(|f| &f.body)
                .ok_or_else(|| ApplyError::Unknown(name.to_string())),
            DeclKind::Texture | DeclKind::String => self
                .elements
                .get(name)
                .map(|e| &e.body)
                .ok_or_else(|| ApplyError::Unknown(name.to_string())),
        }
    }

    /// 把一块合并进 resolved：Property 同名就地覆盖/异名追加；
    /// 子元素（含嵌套 INHERITS 的递归施加）追加。
    fn merge_block(
        &self,
        resolved: &mut Resolved,
        block: &'a super::Block,
        depth: usize,
    ) -> Result<(), ApplyError> {
        for e in &block.entries {
            match e {
                Entry::Property { name, values } => {
                    // E-0116：0x74ad0/0x74e30 创建点节点，0x75a20 按 count
                    // 复制整个节点数组；不能把多条锚点约束当作同名标量覆盖。
                    // UseTexture/UseString（Layer 块语句 0x1dc/0x1dd）同理：
                    // E-0168 事实①逐条 scope 查→逐层带 push（每出现一条推一条），
                    // 非同名标量覆盖。
                    // MenuItem（E-0111 事实③ / E-0315 事实④ `FUN_6f08bd80`）：逐条追加进
                    // CMenu 菜单项数组 `+0x194/+0x198`，不能被同名标量覆盖。
                    if name == "SetPoint"
                        || name == "UseTexture"
                        || name == "UseString"
                        || name == "MenuItem"
                    {
                        resolved.entries.push(e.clone());
                        continue;
                    }
                    let hit = resolved.entries.iter_mut().find_map(|x| match x {
                        Entry::Property { name: n, values: v } if n == name => Some(v),
                        _ => None,
                    });
                    match hit {
                        // 同名覆盖：宿主胜（施加先于宿主块属性，E-0027/E-0062 序）
                        Some(v) => *v = values.clone(),
                        None => resolved.entries.push(e.clone()),
                    }
                }
                Entry::Layer { name, body } => {
                    // 命名层容器：同名单独成块（不与属性名冲突；追加并递归合并体内）
                    let existing = resolved.entries.iter_mut().find_map(|x| match x {
                        Entry::Layer { name: n, body: b } if n == name => Some(b),
                        _ => None,
                    });
                    match existing {
                        Some(_) => {
                            // 同名层合并：把后见层条目并入已见层（克隆语义到容器内）
                            let mut tmp = Resolved::default();
                            self.merge_block(&mut tmp, body, depth + 1)?;
                            if let Some(Entry::Layer { body: b, .. }) = resolved
                                .entries
                                .iter_mut()
                                .find(|x| matches!(x, Entry::Layer { name: n, .. } if n == name))
                            {
                                b.entries.extend(tmp.entries);
                            }
                        }
                        None => {
                            let mut inner = Resolved::default();
                            self.merge_block(&mut inner, body, depth + 1)?;
                            resolved.entries.push(Entry::Layer {
                                name: name.clone(),
                                body: super::Block {
                                    entries: inner.entries,
                                },
                            });
                        }
                    }
                }
                Entry::Frame(f) => {
                    resolved
                        .entries
                        .push(Entry::Frame(self.resolve_nested_frame(f, depth)?));
                }
                Entry::Element(el) => {
                    resolved
                        .entries
                        .push(Entry::Element(self.resolve_nested_element(el, depth)?));
                }
            }
        }
        Ok(())
    }

    /// 嵌套帧的 INHERITS：查顶层注册表施加（FUN_6f06aef0 全局名查——E-0027），
    /// 自身块属性再覆盖。无名嵌套帧无 INHERITS（语料形态）直接透传。
    fn resolve_nested_frame(
        &self,
        f: &'a FrameDecl,
        depth: usize,
    ) -> Result<FrameDecl, ApplyError> {
        let mut out = f.clone();
        if let Some(inh) = &f.inherits {
            let base = self.resolve_named(&inh.template, depth + 1)?;
            let mut merged = Resolved::default();
            for e in &base.entries {
                match e {
                    Entry::Property { .. } => merged.entries.push(e.clone()),
                    _ => {
                        if inh.with_children {
                            merged.entries.push(e.clone());
                        }
                    }
                }
            }
            self.merge_block(&mut merged, &f.body, depth + 1)?;
            out.body = super::Block {
                entries: merged.entries,
            };
            out.inherits = None; // 施加已消解
        } else {
            // 无继承的容器仍可能包着带继承的后代（E-0116 真档消费路径）。
            let mut merged = Resolved::default();
            self.merge_block(&mut merged, &f.body, depth + 1)?;
            out.body = super::Block {
                entries: merged.entries,
            };
        }
        Ok(out)
    }

    /// 嵌套 Texture/String 元素同理。
    fn resolve_nested_element(
        &self,
        el: &'a ElementDecl,
        depth: usize,
    ) -> Result<ElementDecl, ApplyError> {
        let mut out = el.clone();
        if let Some(inh) = &el.inherits {
            // 元素（Texture/String）：模板条目恒并入（属性+子元素——无 WC 概念，
            // E-0024 ② WC 仅 Frame 宿主；运行时对应"字段拷贝"无子克隆门），
            // 宿主块再覆盖同名属性。
            let base = self.resolve_named(&inh.template, depth + 1)?;
            let mut merged = Resolved::default();
            self.merge_block(
                &mut merged,
                &super::Block {
                    entries: base.entries.clone(),
                },
                depth + 1,
            )?;
            self.merge_block(&mut merged, &el.body, depth + 1)?;
            out.body = super::Block {
                entries: merged.entries,
            };
            out.inherits = None;
        } else {
            let mut merged = Resolved::default();
            self.merge_block(&mut merged, &el.body, depth + 1)?;
            out.body = super::Block {
                entries: merged.entries,
            };
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::super::parse;
    use super::*;

    fn docs_of(text: &str) -> Vec<Document> {
        vec![parse(text).unwrap()]
    }

    #[test]
    fn template_props_host_overrides() {
        // 同名属性宿主胜（施加先于宿主块属性——E-0027/E-0062 序）；异名追加
        let docs = docs_of(concat!(
            "Frame \"TEXT\" \"tpl\" { Width 100\nHeight 50\nAlpha 0.5 }\n",
            "Frame \"TEXT\" \"host\" INHERITS \"tpl\" { Width 200\nFont \"f\" }\n",
        ));
        let ap = Applier::new(&docs).unwrap();
        let r = ap.resolve("host").unwrap();
        assert_eq!(r.property("Width"), Some(&[Value::Num("200".into())][..]));
        assert_eq!(r.property("Height"), Some(&[Value::Num("50".into())][..]));
        assert_eq!(r.property("Alpha"), Some(&[Value::Num("0.5".into())][..]));
        assert_eq!(r.property("Font"), Some(&[Value::Str("f".into())][..]));
    }

    #[test]
    fn with_children_clones_template_children() {
        let docs = docs_of(concat!(
            "Frame \"TEXT\" \"tpl\" { Width 1
Texture \"t\" { Alpha 1 } }\n",
            "Frame \"TEXT\" \"host\" INHERITS WITHCHILDREN \"tpl\" { Height 2 }\n",
        ));
        let ap = Applier::new(&docs).unwrap();
        let r = ap.resolve("host").unwrap();
        // WC：模板子元素克隆 + 宿主属性都在
        assert_eq!(r.child_count(), 1);
        assert_eq!(r.property("Width"), Some(&[Value::Num("1".into())][..]));
        assert_eq!(r.property("Height"), Some(&[Value::Num("2".into())][..]));

        // 无 WC：模板子元素不克隆，属性仍施加
        let docs = docs_of(concat!(
            "Frame \"TEXT\" \"tpl\" { Width 1
Texture \"t\" { Alpha 1 } }\n",
            "Frame \"TEXT\" \"host\" INHERITS \"tpl\" { Height 2 }\n",
        ));
        let ap = Applier::new(&docs).unwrap();
        let r = ap.resolve("host").unwrap();
        assert_eq!(r.child_count(), 0);
        assert_eq!(r.property("Width"), Some(&[Value::Num("1".into())][..]));
    }

    #[test]
    fn chain_folds_root_first() {
        // 链 host←mid←root：root 先、mid 覆盖、host 再覆盖（base-first，E-0053）
        let docs = docs_of(concat!(
            "Frame \"TEXT\" \"root\" { Width 1
Anchor \"TOP\" }\n",
            "Frame \"TEXT\" \"mid\" INHERITS \"root\" { Width 2 }\n",
            "Frame \"TEXT\" \"host\" INHERITS \"mid\" { Width 3
Extra 9 }\n",
        ));
        let ap = Applier::new(&docs).unwrap();
        let r = ap.resolve("host").unwrap();
        assert_eq!(r.property("Width"), Some(&[Value::Num("3".into())][..]));
        assert_eq!(r.property("Anchor"), Some(&[Value::Str("TOP".into())][..]));
        assert_eq!(r.property("Extra"), Some(&[Value::Num("9".into())][..]));
    }

    #[test]
    fn nested_element_inherits_resolves_via_top_registry() {
        // 嵌套 Texture INHERITS 查顶层模板（FUN_6f06aef0 全局名查——E-0027）
        let docs = docs_of(concat!(
            "Texture \"baseTex\" { Alpha 0.25 }\n",
            "Frame \"TEXT\" \"host\" { Texture \"n1\" INHERITS \"baseTex\" { Alpha 0.75 } }\n",
        ));
        let ap = Applier::new(&docs).unwrap();
        let r = ap.resolve("host").unwrap();
        let Entry::Element(el) = &r.entries[0] else {
            panic!("首条目应为子元素")
        };
        assert_eq!(el.inherits, None, "嵌套 INHERITS 施加后消解");
        // 子元素体内属性：宿主 Alpha 0.75 覆盖模板 0.25
        let alpha = el.body.entries.iter().find_map(|e| match e {
            Entry::Property { name, values } if name == "Alpha" => Some(values.clone()),
            _ => None,
        });
        assert_eq!(alpha, Some(vec![Value::Num("0.75".into())]));
    }
}
