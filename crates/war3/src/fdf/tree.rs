//! FDF 定义树消费（E-0116）：有序资源 → Document → Applier → 节点树/布局输入。
//!
//! E-0010/0023 定义嵌套声明，E-0027/0053/0088 定义继承展开，
//! E-0083/0085/0097/0103 定义尺寸与 SetPoint 文法。此层给运行时装配提供
//! 持有数据，不调用原版 VA、不创建 GPU 对象。Layer 是声明容器，不是 CFrame。
//!
//! 文档路径、归档覆盖与根定义由调用者提供；不把模板自动显示。锚点目标保留
//! 原名（含空串），不猜父帧/scope。没有矩形求解、坐标默认值或控件行为。

use super::apply::{Applier, ApplyError};
use super::dfa::Dfa;
use super::value::{
    classify, parse_setpoint, value_float, SetPointNode, ValKind, ValueError, ValueFaces,
};
use super::{Block, Document, ElementKind, Entry, ParseError, Stmt, Value};
use crate::mpq::{crypt::CryptTable, Archive};
use std::collections::BTreeMap;
use std::io;

/// E-0111: StringList 重名警告仍覆写；空值不进入此分支。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StringOverride {
    pub document: usize,
    pub name: String,
    pub previous: String,
    pub replacement: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StringDomainError {
    pub document: usize,
    pub name: String,
}

/// E-0111 的全局文案域。工程用有序映射存储，比较语义为精确串相等。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StringDomain {
    entries: BTreeMap<String, String>,
    overrides: Vec<StringOverride>,
    unresolved: BTreeMap<String, StringDomainError>,
}

impl StringDomain {
    pub fn from_documents<'a>(
        documents: impl IntoIterator<Item = &'a Document>,
    ) -> Result<Self, StringDomainError> {
        let mut domain = Self::default();
        for (document, doc) in documents.into_iter().enumerate() {
            for stmt in &doc.stmts {
                if let Stmt::StringList(entries) = stmt {
                    for entry in entries {
                        if entry.ident.is_empty() {
                            return Err(StringDomainError {
                                document,
                                name: entry.ident.clone(),
                            });
                        }
                        let [Value::Str(value)] = entry.values.as_slice() else {
                            domain.entries.remove(&entry.ident);
                            domain.unresolved.insert(
                                entry.ident.clone(),
                                StringDomainError {
                                    document,
                                    name: entry.ident.clone(),
                                },
                            );
                            continue;
                        };
                        if value.is_empty() {
                            continue;
                        }
                        // 未决条目出现后不推断其覆盖行为，保留阻塞状态。
                        if domain.unresolved.contains_key(&entry.ident) {
                            continue;
                        }
                        if let Some(previous) =
                            domain.entries.insert(entry.ident.clone(), value.clone())
                        {
                            domain.overrides.push(StringOverride {
                                document,
                                name: entry.ident.clone(),
                                previous,
                                replacement: value.clone(),
                            });
                        }
                    }
                }
            }
        }
        Ok(domain)
    }

    pub fn entries(&self) -> &BTreeMap<String, String> {
        &self.entries
    }
    pub fn overrides(&self) -> &[StringOverride] {
        &self.overrides
    }
    pub fn unresolved(&self) -> &BTreeMap<String, StringDomainError> {
        &self.unresolved
    }

    /// 0x6f096ac0: miss 原样返回；命中只取一次值，不递归解析。
    pub fn resolve<'a>(&'a self, input: &'a str) -> Result<&'a str, &'a StringDomainError> {
        if let Some(error) = self.unresolved.get(input) {
            return Err(error);
        }
        Ok(self.entries.get(input).map_or(input, String::as_str))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextValue {
    pub source: String,
    /// 原始修饰符和格式化动词保留，由后续原版渲染/调用方消费。
    pub value: String,
}

/// 保留文档来源路径；调用者可据此关联 MPQ 覆盖层与内容哈希。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceDocument {
    pub path: String,
    pub document: Document,
}

/// 完整装载后才对外可见的定义集；不会留下半份解析结果。
#[derive(Debug, Clone)]
pub struct Definitions {
    sources: Vec<SourceDocument>,
}

#[derive(Debug)]
pub enum LoadError {
    Read {
        path: String,
        source: io::Error,
    },
    Encoding {
        path: String,
        source: std::string::FromUtf8Error,
    },
    Parse {
        path: String,
        source: ParseError,
    },
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Read { path, source } => write!(f, "{path}: {source}"),
            Self::Encoding { path, source } => write!(f, "{path}: UTF-8: {source}"),
            Self::Parse { path, source } => {
                write!(f, "{path}: {}: {}", source.line, source.message)
            }
        }
    }
}

impl std::error::Error for LoadError {}

impl Definitions {
    /// 按给定顺序装载。可接已有归档链读取闭包，不在此层重写覆盖/查档算法。
    /// IncludeFile 的依赖闭包由调用者给定，未给齐时 Registry/Applier 报错。
    pub fn load<I, S>(
        paths: I,
        mut read: impl FnMut(&str) -> io::Result<Vec<u8>>,
    ) -> Result<Self, LoadError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut sources = Vec::new();
        for path in paths {
            let path = path.as_ref().to_owned();
            let data = read(&path).map_err(|source| LoadError::Read {
                path: path.clone(),
                source,
            })?;
            let text = String::from_utf8(data).map_err(|source| LoadError::Encoding {
                path: path.clone(),
                source,
            })?;
            let document = super::parse(&text).map_err(|source| LoadError::Parse {
                path: path.clone(),
                source,
            })?;
            sources.push(SourceDocument { path, document });
        }
        Ok(Self { sources })
    }

    /// 调用者选定单个 MPQ 的适配器；不等同于安装资源总装载策略。
    pub fn from_archive<I, S>(
        archive: &mut Archive,
        crypt: &CryptTable,
        paths: I,
    ) -> Result<Self, LoadError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        Self::load(paths, |path| archive.read_file(crypt, path.as_bytes()))
    }

    pub fn sources(&self) -> &[SourceDocument] {
        &self.sources
    }

    /// 建立校验后的消费器；一次建表可构建多个根，避免每个按钮重新解析归档。
    pub fn compiler(&self) -> Result<TreeCompiler, ApplyError> {
        TreeCompiler::new(self.sources.iter().map(|s| s.document.clone()).collect())
    }
}

/// 值未提供与显式零分开；不填原版尚未定案的尺寸默认值。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LayoutInputs {
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub set_all_points: bool,
    /// 原始声明序；同锚冲突的最终求值不在本层裁决。
    pub points: Vec<SetPointNode>,
    /// `Anchor A,x,y` 单点语句（CAM-CONSOLE 2026-12-12；E-0009 文法
    /// Frame/Layer/Texture 域）＝同槽父锚：from=to=A、relative=父帧
    /// （`FUN_6f0bd8a0` 六参原语形对合〔CAM-EV3 窗零桥体转录〕；FDF loader
    /// 侧调用站未逐句＝登记推断面）。声明序；同槽后写者胜与 points 同序。
    pub anchor_points: Vec<AnchorPointNode>,
}

/// Anchor 单点语句解析值（`Anchor 锚, x, y` 三值文法）。
#[derive(Debug, Clone, PartialEq)]
pub struct AnchorPointNode {
    /// 锚槽（锚点表 0..8；token 不在表 → 声明丢弃，SetPoint 同口径）。
    pub slot: usize,
    pub x: f64,
    pub y: f64,
}

/// 定义节点身份（每棵树内稳定，工程存储策略，不是原版内存地址）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct NodeId(usize);

impl NodeId {
    pub fn index(self) -> usize {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeKind {
    Frame { frame_type: String },
    Element(ElementKind),
    Layer,
}

/// 展开后的属性保留全部字面，尚未支持的属性不会被丢弃或当作已应用。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Property {
    pub name: String,
    pub values: Vec<Value>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub id: NodeId,
    pub parent: Option<NodeId>,
    pub children: Vec<NodeId>,
    pub kind: NodeKind,
    pub name: Option<String>,
    pub properties: Vec<Property>,
    pub layout: LayoutInputs,
    pub text: Option<TextValue>,
}

/// 读取节点上单浮点属性的值（如 `PopupButtonInset`、`SliderMinValue` 等）。
pub fn node_f32_prop(node: &Node, prop_name: &str) -> Option<f32> {
    node.properties
        .iter()
        .rev()
        .find(|p| p.name == prop_name)
        .and_then(|p| p.values.first())
        .and_then(|v| match v {
            Value::Num(s) => s.parse::<f32>().ok(),
            _ => None,
        })
}

#[derive(Debug, Clone, PartialEq)]
pub struct FrameTree {
    root: NodeId,
    nodes: Vec<Node>,
}

impl FrameTree {
    pub fn root(&self) -> NodeId {
        self.root
    }
    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }
    pub fn node(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(id.0)
    }

    /// 节点可变访问（运行期布局注入面——DIALOG 内建背板机制的 SetAllPoints
    /// 施加侧消费〔e0209 消费注记五 机制②，bd750 ctor 模拟〕；FDF 声明面
    /// 仍以 [`Self::node`] 只读为主）。
    pub fn node_mut(&mut self, id: NodeId) -> Option<&mut Node> {
        self.nodes.get_mut(id.0)
    }

    /// 仅按字面枚举所有同名节点；不冒充原版 scope/父帧名字解析器。
    pub fn named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Node> + 'a {
        self.nodes
            .iter()
            .filter(move |n| n.name.as_deref() == Some(name))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TreeError {
    Apply(ApplyError),
    RootFrameNotFound(String),
    /// 定义树仍有未展开的继承，拒绝把它当作实例化完成。
    UnexpandedInheritance(String),
    StringDomain(StringDomainError),
    InvalidText {
        node: Option<String>,
    },
    InvalidLayout {
        node: Option<String>,
        property: String,
        source: ValueError,
    },
}

impl From<ApplyError> for TreeError {
    fn from(e: ApplyError) -> Self {
        Self::Apply(e)
    }
}

/// 持有原始文档与已展开的顶层声明。布局文法器由调用方从已核验 PE 建立。
pub struct TreeCompiler {
    docs: Vec<Document>,
    resolved: Vec<(String, String, Vec<Entry>)>,
    strings: Result<StringDomain, StringDomainError>,
}

impl TreeCompiler {
    pub fn new(docs: Vec<Document>) -> Result<Self, ApplyError> {
        let applier = Applier::new(&docs)?;
        let mut resolved = Vec::new();
        for doc in &docs {
            for stmt in &doc.stmts {
                if let Stmt::Frame(f) = stmt {
                    resolved.push((
                        f.name.clone(),
                        f.kind.clone(),
                        applier.resolve(&f.name)?.entries,
                    ));
                }
            }
        }
        let strings = StringDomain::from_documents(&docs);
        Ok(Self {
            docs,
            resolved,
            strings,
        })
    }

    pub fn documents(&self) -> &[Document] {
        &self.docs
    }

    pub fn root_names(&self) -> impl Iterator<Item = &str> {
        self.resolved.iter().map(|(name, _, _)| name.as_str())
    }

    pub fn strings(&self) -> Result<&StringDomain, &StringDomainError> {
        self.strings.as_ref()
    }

    pub fn build(&self, name: &str, dfa: &Dfa, faces: &ValueFaces) -> Result<FrameTree, TreeError> {
        let strings = self
            .strings
            .as_ref()
            .map_err(|e| TreeError::StringDomain(e.clone()))?;
        let (_, kind, entries) = self
            .resolved
            .iter()
            .find(|(n, _, _)| n == name)
            .ok_or_else(|| TreeError::RootFrameNotFound(name.to_owned()))?;
        let mut builder = Builder {
            tree: FrameTree {
                root: NodeId(0),
                nodes: Vec::new(),
            },
            dfa,
            faces,
            strings,
        };
        builder.push(
            None,
            NodeKind::Frame {
                frame_type: kind.clone(),
            },
            Some(name.to_owned()),
            entries,
        )?;
        Ok(builder.tree)
    }
}

struct Builder<'a> {
    tree: FrameTree,
    dfa: &'a Dfa,
    faces: &'a ValueFaces,
    strings: &'a StringDomain,
}

impl Builder<'_> {
    fn push(
        &mut self,
        parent: Option<NodeId>,
        kind: NodeKind,
        name: Option<String>,
        entries: &[Entry],
    ) -> Result<NodeId, TreeError> {
        let id = NodeId(self.tree.nodes.len());
        let mut properties = Vec::new();
        let mut layout = LayoutInputs::default();
        let mut text = None;
        for entry in entries {
            if let Entry::Property { name: key, values } = entry {
                if key == "Text" {
                    let [Value::Str(source)] = values.as_slice() else {
                        return Err(TreeError::InvalidText { node: name.clone() });
                    };
                    text = Some(TextValue {
                        source: source.clone(),
                        value: self
                            .strings
                            .resolve(source)
                            .map_err(|e| TreeError::StringDomain(e.clone()))?
                            .to_owned(),
                    });
                }
                let result = match key.as_str() {
                    "Width" | "Height" => {
                        if values.len() != 1 {
                            Err(ValueError::Arity {
                                expected: "one size",
                                got: values.len(),
                            })
                        } else if !matches!(
                            classify(self.dfa, &values[0]),
                            Some(ValKind::Int | ValKind::Float)
                        ) {
                            Err(ValueError::TypeMismatch { index: 0 })
                        } else if let Some(size) = value_float(&values[0]) {
                            if key == "Width" {
                                layout.width = Some(size);
                            } else {
                                layout.height = Some(size);
                            }
                            Ok(())
                        } else {
                            Err(ValueError::TypeMismatch { index: 0 })
                        }
                    }
                    "SetPoint" => {
                        parse_setpoint(self.dfa, self.faces, values).map(|p| layout.points.push(p))
                    }
                    "Anchor" => {
                        // Anchor 单点语句（CAM-CONSOLE 2026-12-12；E-0009 文法
                        // `Anchor ID NUM NUM`）＝同槽父锚声明：from=to=槽、
                        // relative=父帧（bd8a0 原语形对合）。三值文法、锚 token
                        // 经 faces 槽表（SetPoint anchor_of 同法）；形不符/
                        // 锚不在表＝原样留 properties 不建布局点（宽松承载，
                        // 非 SetPoint 的硬错口径——语料面 16 站全 3 值形）。
                        if values.len() == 3 {
                            let slot = match classify(self.dfa, &values[0]) {
                                Some(ValKind::Token(tok)) => self.faces.anchor_slot(tok),
                                _ => None,
                            };
                            if let (Some(slot), Some(x), Some(y)) =
                                (slot, value_float(&values[1]), value_float(&values[2]))
                            {
                                layout.anchor_points.push(AnchorPointNode { slot, x, y });
                            }
                        }
                        Ok(())
                    }
                    "SetAllPoints" if values.is_empty() => {
                        layout.set_all_points = true;
                        Ok(())
                    }
                    "SetAllPoints" => Err(ValueError::Arity {
                        expected: "flag",
                        got: values.len(),
                    }),
                    _ => Ok(()),
                };
                result.map_err(|source| TreeError::InvalidLayout {
                    node: name.clone(),
                    property: key.clone(),
                    source,
                })?;
                properties.push(Property {
                    name: key.clone(),
                    values: values.clone(),
                });
            }
        }
        self.tree.nodes.push(Node {
            id,
            parent,
            children: Vec::new(),
            kind,
            name,
            properties,
            layout,
            text,
        });
        if let Some(parent) = parent {
            self.tree.nodes[parent.0].children.push(id);
        }
        for entry in entries {
            match entry {
                Entry::Frame(f) => {
                    if f.inherits.is_some() {
                        return Err(TreeError::UnexpandedInheritance(f.name.clone()));
                    }
                    self.push(
                        Some(id),
                        NodeKind::Frame {
                            frame_type: f.kind.clone(),
                        },
                        Some(f.name.clone()),
                        &f.body.entries,
                    )?;
                }
                Entry::Element(e) => {
                    if e.inherits.is_some() {
                        return Err(TreeError::UnexpandedInheritance(
                            e.name.clone().unwrap_or_default(),
                        ));
                    }
                    self.push(
                        Some(id),
                        NodeKind::Element(e.kind),
                        e.name.clone(),
                        &e.body.entries,
                    )?;
                }
                Entry::Layer {
                    name,
                    body: Block { entries },
                } => {
                    self.push(Some(id), NodeKind::Layer, Some(name.clone()), entries)?;
                }
                Entry::Property { .. } => {}
            }
        }
        Ok(id)
    }
}
