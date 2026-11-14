//! FDF 定义装载 → 运行时 FrameTree 桥接管线（E-0019 帧创建管线消费刀）。
//!
//! 把已闭合的静态证据链组装为可验证的装载管线模型：
//! **FDF 文档集（[`super::tree::Definitions`]/`TreeCompiler` 产出的施加后
//! 定义树）→ 装载顺序（boot/会话/语句）→ 工厂路由（主表/派生兜底/包装三
//! 通道）→ 运行时帧（[`super::cframe::FrameArena`]）→ 属性环字段写入 →
//! Layer/Texture/Text/SetPoint 四条运行期消费路径（装配期 `assemble`）**。
//!
//! 证据链（逐面锚见各子模块档头）：
//! - E-0019（管线总图）：.fdf→词法→Frame 语句 intern 类型名→类型表查工厂→
//!   帧对象→属性处理器写入（六未决经 E-0062/0052/0027/0053/0030/0085/0088
//!   全闭）——本模块为其产品化消费；
//! - E-0173（GLUE 变体）：boot `FUN_6f0280e0@0x6f028260`→`FUN_6f066bb0`（首调
//!   `FUN_6f07a930` 主表 33→7 派生记录，boot 一次）；装载会话头
//!   `FUN_6f066590` 幂等重建主表**先于**逐文件 `FUN_6f066980`（事实④）；
//!   派发 `FUN_6f07a990` 三轮（主表→派生兜底=基型工厂建 IFD、type id=基型
//!   →unrecognized）；名字登记=装配走查器→`CFrame::SetName`→步进器建入
//!   （事实⑥，产品面 `FrameArena::register_child_name`）；
//! - E-0225（工厂机制面）：包装桥接 `FUN_6f090750` 三通道（GLUE 换装短路→
//!   具名模板→`DAT_6fb66230` 按型默认表；真无默认包装三型=def 作模板）；
//! - E-0027/E-0062（语句序）：建帧→INHERITS 施加（先于宿主属性）→属性环
//!   ——施加由 [`super::tree::TreeCompiler`] 预消解，本层按声明序消费；
//! - E-0168/E-0085②（Layer/Texture/Text 消费）与 E-0222③（SetPoint 写方：
//!   槽=from、锚 id=to、y 零翻转、同 from 后写者胜）见子模块档头。
//!
//! **未证沿留（不实现，不猜回退）**：
//! - 运行时帧双 vtable 的逐类取值（IFD 构造带 0x6f06f/0x6f08 归 E-0051 刀面）
//!   ——建帧恒用 CFrame 基线双表（`cframe::targets`），路由结果（包装 VA/
//!   GLUE 换装）以 [`RoutePlan`] journal 承载，不冒充派生类 vt 写入；
//! - 具名模板通道（`FUN_6f092050`）的写入侧未证——本管线恒不产出具名命中，
//!   [`WrapperOutcome::NamedTemplate`] 仅承载通道形状；
//! - SIMPLE 族运行时 id 33..38 写入点未定位（表几何强推断，
//!   `runtime_id_of_registration` 注记）；
//! - 层号 `this+0x74` 的初始值（IFD 构造零态假设）未逐体——工程缺省 0；
//! - 装配期锚点解析与逐层消费的**先后交错**未逐体（施加方四体同带）——
//!   模型取「锚点先、逐层后」序并在此注记；
//! - `FUN_6f096610` 贴图施加的帧字段写面未证——装配只记事件不写字段。
//!
//! 静态解析≠原版运行期行为：本层是可审计的事件/字段 journal，不调用原版
//! VA、不建 GPU 对象、不做视觉推断。

pub mod attrs;
pub mod scope;

pub use attrs::{AttrEvent, AttrRing, FieldValue, ObjectFields, WritePrecision};
pub use scope::{
    LayerBands, LayerRef, ScopeKind, ScopeLookup, ScopeRegistry, LAYER_COUNT, LAYER_MAX,
};

use crate::fdf::cframe::targets::{CFRAME_VT_MAIN, CFRAME_VT_SUB};
use crate::fdf::cframe::{FrameArena, FrameId};
use crate::fdf::registry::factory_targets::{
    row_mask, runtime_id_of_registration, wrapper_at, TYPE_CTOR_ROWS,
};
use crate::fdf::registry::{install_channels, VariantDispatch, VariantNode, VariantRegistry};
use crate::fdf::tree::{FrameTree, LayoutInputs, Node, NodeKind, TextValue};
use crate::fdf::value::{layer_int, layer_named};
use crate::fdf::{ElementKind, Value};
use crate::frametype::FrameTypes;
use std::collections::BTreeMap;

/// 派发三轮结果（owned 化；E-0173 事实③）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RouteDispatch {
    /// 轮1 主表命中：静态工厂建 IFD，type id=槽位。
    Main { index: usize, factory_va: u32 },
    /// 轮2 派生兜底（GLUE 变体）：基型工厂建 IFD、type id=基型（事实⑤：
    /// 属性派发/INHERITS 全走基型谱系）；变体工厂在节点 +0x1c。
    Derived {
        base_index: usize,
        base_factory_va: u32,
        node: VariantNode,
    },
    /// 模板元素语句（Texture/String，token 0x119/0x11a）：非 33 型注册谱系
    /// ——模板对象（0x90/0x70/0x90B），不走变体派发。
    TemplateElement { kind: ElementKind },
}

/// 包装桥接结果（`FUN_6f090750` 三通道消费面，E-0225 事实②）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WrapperOutcome {
    /// 通道 a：GLUE 变体换装（IFD+0x100 已装值短路——位 0x2 门）。
    GlueInstalled(u32),
    /// 通道 b：具名模板命中（`FUN_6f092050`；写入侧未证=本管线恒不产出）。
    NamedTemplate(u32),
    /// 通道 c：按型默认包装表 `DAT_6fb66230`（39 槽直读值）。
    Default(u32),
    /// 真无默认包装三型（BASE/CONTROL/SIMPLEMESSAGEFRAME）——def 作模板/
    /// 父链；SIMPLEMESSAGEFRAME 运行时创建路径未闭（e0225 未决④）。
    NoneNoDefault,
}

/// 一帧的工厂路由计划。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoutePlan {
    pub type_name: String,
    pub dispatch: RouteDispatch,
    /// IFD+0x2c 类型 id（派生兜底=基型槽位，E-0173 事实⑤）。
    pub type_id: Option<usize>,
    /// def+0x48 谱系掩码（E-0225 事实③ `row_mask`；模板元素=None）。
    pub type_bits: Option<u32>,
    /// 位域门装入结果：IFD+0x100 Glue 工厂（位 0x2）。
    pub glue_factory: Option<u32>,
    /// IFD+0x12c 通道（位 0x8000000；活注册器恒不写→恒 0）。
    pub alt_channel: Option<u32>,
    /// 包装桥接（`resolve_wrap` 消费面）。
    pub wrapper: WrapperOutcome,
}

/// 装载/装配错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InstantiateError {
    /// 轮3 全 miss（`FUN_6f07a990` 错误面 0x6f957f74，
    /// E-0173 `ERR_UNRECOGNIZED`）。
    UnrecognizedType { type_name: String, frame: String },
    /// 实例化根必须是 Frame 声明（模板元素/图层不能作根）。
    RootNotFrame,
}

impl core::fmt::Display for InstantiateError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::UnrecognizedType { type_name, frame } => {
                write!(f, "unrecognized frametype \"{type_name}\"（帧 {frame}）")
            }
            Self::RootNotFrame => write!(f, "实例化根不是 Frame 声明"),
        }
    }
}

/// SetPoint 写方锚点记录（`FUN_6f0bd8a0` 消费面，E-0222 事实③）：
/// 槽=from、锚 id=to、x/y 原样（零翻转）；同 from 后写者胜由
/// [`FrameRuntime::anchor_slots`] 视图承载。
#[derive(Debug, Clone, PartialEq)]
pub struct AnchorWrite {
    /// 写入槽位（own edge，`this+8+slot×4`）。
    pub slot: usize,
    /// 锚对象九宫位（to，相对帧分量选位）。
    pub anchor_to: u32,
    /// 相对帧名（`FUN_6f094fb0` 解析面——四层作用域链未证=E-0222 未决②）。
    pub name: String,
    pub x: f64,
    pub y: f64,
    /// 装配期解析结果（[`LoadPipeline::assemble`] 回填）。
    pub relative: Option<FrameId>,
}

/// 一帧的运行期承载（路由/字段/层带/锚点/文本）。
#[derive(Debug, Clone, PartialEq)]
pub struct FrameRuntime {
    pub plan: RoutePlan,
    pub fields: ObjectFields,
    /// 定义树布局输入快照（SetPoint 节点声明序+E-0116 面）。
    pub layout: LayoutInputs,
    /// 层号 `this+0x74`（0..4；未置=None——初始值未证沿留）。
    pub layer_value: Option<i32>,
    /// 逐层资源带（贴图/字符串数组，E-0168 事实①）。
    pub bands: LayerBands,
    /// SetPoint 声明序记录（装配期解析锚名）。
    pub anchors: Vec<AnchorWrite>,
    /// Text 属性解析文案（E-0111 链；intern 写入已在 fields）。
    pub text: Option<TextValue>,
    /// 模板元素体属性原文（Texture/String 语句体——模板对象布局未证，
    /// 不走属性环，保留字面）。
    pub element_properties: Vec<(String, Vec<Value>)>,
}

impl FrameRuntime {
    /// from 槽写入视图（同 from 后写者胜=bd8a0 旧锚注销覆写，E-0222③）。
    pub fn anchor_slots(&self) -> [Option<&AnchorWrite>; 9] {
        let mut slots: [Option<&AnchorWrite>; 9] = [None; 9];
        for a in &self.anchors {
            if a.slot < 9 {
                slots[a.slot] = Some(a);
            }
        }
        slots
    }
}

/// 管线观察事件（全序 journal；属性环子事件内嵌 [`AttrEvent`]）。
#[derive(Debug, Clone, PartialEq)]
pub enum PipelineEvent {
    /// boot：主表 33 幂等注册（`FUN_6f07a930`；E-0173 事实②注册器首调）。
    BootMainTableRegistered { types: usize },
    /// boot：派生记录建入（类型名表+运行时派生表双写）。
    BootDerivedAdded { name: String, base: String },
    /// 装载会话头：主表幂等重建（事实④；派生表不重走）。
    SessionMainRebuilt,
    /// 帧路由（`FUN_6f07a990` 三轮结果+包装通道）。
    FrameRouted { name: String, type_name: String },
    /// 模板元素语句（0x119/0x11a）建对象（非变体派发）。
    ElementCreated {
        kind: &'static str,
        name: Option<String>,
        parent: u32,
    },
    /// 运行时帧创建（构造链 `FrameArena::frame_new` 形）。
    FrameCreated {
        name: Option<String>,
        frame: u32,
        parent: Option<u32>,
    },
    /// 属性环子事件（门/守卫/写入逐条）。
    Attr(AttrEvent),
    /// SetPoint 槽写入（bd8a0 形；锚名装配期解析）。
    AnchorWritten {
        frame: u32,
        slot: usize,
        anchor_to: u32,
        name: String,
    },
    /// 装配期锚名解析命中（`FUN_6f094fb0` 面）。
    AnchorBound {
        frame: u32,
        slot: usize,
        name: String,
        relative: u32,
    },
    /// 装配期锚名 miss（错误面 "Error, cannot find frame \"%s\" to bind point to!"）。
    AnchorNameMiss { frame: u32, name: String },
    /// Layer 块头置层号（`FUN_6f075c60` 形）。
    LayerSet { frame: u32, value: i32 },
    /// Layer 名/INT 超域（警告面「layer must be in the range of 0 to 4」）。
    LayerValueInvalid { frame: u32, name: String },
    /// UseTexture 命中入层带（`FUN_6f071f10` 推）。
    ScopeTextureResolved { frame: u32, layer: i32, key: String },
    /// UseString 命中入层带（`FUN_6f071e20` 推）。
    ScopeStringResolved { frame: u32, layer: i32, key: String },
    /// scope miss（"(%s//%d) Error, %s %s not defined in scope!" 面+跳过）。
    ScopeMiss {
        frame: u32,
        kind: &'static str,
        name: String,
    },
    /// 具名 String 语句 scope 登记（BLOCK_FONT 0x6f07b990 形）。
    StringRegistered { name: String },
    /// String 语句自动入层（`FUN_6f074540`；+0x24 门语义未证=恒推承载）。
    StringAutoEntered {
        frame: u32,
        layer: i32,
        name: String,
    },
    /// 具名 Texture 条目登记（ITEM_TEX 0x6f07e0ea/0x6f07e185 形；scope 命中
    /// 引用复用不重登——E-0085②）。
    TextureRegistered { name: String, file: Option<String> },
    /// Layer 块内闭集外语句（语料零现——「Warning, unknown keyword」面承载）。
    UnknownInLayer { frame: u32, what: String },
    /// 装配期贴图施加（`FUN_6f096610`；帧字段写面未证=只记事件）。
    TextureApplied { frame: u32, layer: i32, key: String },
    /// 装配期文本施加（`FUN_6f095df0`→`FUN_6f0c1020` 置渲染文本）。
    TextApplied {
        frame: u32,
        layer: i32,
        source: String,
        value: String,
    },
}

/// 装载管线（boot → 会话 → 逐根实例化 → 装配）。
#[derive(Debug)]
pub struct LoadPipeline {
    variants: VariantRegistry,
    arena: FrameArena,
    runtimes: BTreeMap<FrameId, FrameRuntime>,
    log: Vec<PipelineEvent>,
}

impl LoadPipeline {
    /// boot 期一次性装载（E-0173 事实①②④）：派生表 boot 一次；
    /// 主表 33 幂等注册（注册器首调）。
    pub fn new(ft: &FrameTypes<'_>) -> Result<Self, crate::fdf::registry::VariantError> {
        let variants = VariantRegistry::boot(ft)?;
        let mut log = vec![PipelineEvent::BootMainTableRegistered {
            types: ft.types().len(),
        }];
        for d in variants.derived() {
            log.push(PipelineEvent::BootDerivedAdded {
                name: d.name.clone(),
                base: d.base.clone(),
            });
        }
        Ok(Self {
            variants,
            arena: FrameArena::new(),
            runtimes: BTreeMap::new(),
            log,
        })
    }

    /// 装载会话头（E-0173 事实④：`FUN_6f066590` 头调 `FUN_6f07a930` 幂等重建
    /// 主表，先于逐文件；**派生表不重走**——boot 一次）。
    pub fn begin_session(&mut self) {
        self.variants.reload_main();
        self.log.push(PipelineEvent::SessionMainRebuilt);
    }

    pub fn variants(&self) -> &VariantRegistry {
        &self.variants
    }
    pub fn arena(&self) -> &FrameArena {
        &self.arena
    }
    pub fn arena_mut(&mut self) -> &mut FrameArena {
        &mut self.arena
    }
    pub fn runtime(&self, id: FrameId) -> Option<&FrameRuntime> {
        self.runtimes.get(&id)
    }
    pub fn log(&self) -> &[PipelineEvent] {
        &self.log
    }

    /// 类型路由（`FUN_6f07a990` 三轮+位域门+包装桥接；纯查询）。
    pub fn route(&self, type_name: &str) -> Result<RoutePlan, InstantiateError> {
        let (dispatch, type_id, type_bits, glue, alt) = match self.variants.dispatch(type_name) {
            VariantDispatch::MainHit { index, factory_va } => (
                RouteDispatch::Main { index, factory_va },
                index,
                row_mask(&TYPE_CTOR_ROWS[index]),
                None,
                None,
            ),
            VariantDispatch::DerivedFallback {
                base_index,
                base_factory_va,
                node,
            } => {
                // 后处理只读创建体 +0x48（=基型工厂所建 IFD 的谱系位，
                // E-0173 事实③；逐型取值表=E-0225 事实③ 全表闭合）。
                let bits = row_mask(&TYPE_CTOR_ROWS[base_index]);
                let ch = install_channels(bits, node);
                let node = node.clone();
                (
                    RouteDispatch::Derived {
                        base_index,
                        base_factory_va,
                        node,
                    },
                    base_index,
                    bits,
                    ch.glue_factory,
                    ch.alt_factory,
                )
            }
            VariantDispatch::Unrecognized => {
                return Err(InstantiateError::UnrecognizedType {
                    type_name: type_name.to_owned(),
                    frame: String::new(),
                })
            }
        };
        // 包装桥接（FUN_6f090750 三通道消费面）：GLUE 已装短路；空槽惰性=
        // 具名模板（写入侧未证=恒 miss）→按型默认表；值 0=真无默认包装。
        let wrapper = if let Some(va) = glue {
            WrapperOutcome::GlueInstalled(va)
        } else {
            match runtime_id_of_registration(type_id).and_then(wrapper_at) {
                Some(0) | None => WrapperOutcome::NoneNoDefault,
                Some(v) => WrapperOutcome::Default(v),
            }
        };
        Ok(RoutePlan {
            type_name: type_name.to_owned(),
            dispatch,
            type_id: Some(type_id),
            type_bits: Some(type_bits),
            glue_factory: glue,
            alt_channel: alt,
            wrapper,
        })
    }

    /// 模板元素语句（Texture/String，0x119/0x11a）的路由计划（非变体派发；
    /// 模板对象 0x90/0x70/0x90B——E-0085②/E-0168①）。
    pub fn route_element(kind: ElementKind) -> RoutePlan {
        RoutePlan {
            type_name: kind.as_str().to_owned(),
            dispatch: RouteDispatch::TemplateElement { kind },
            type_id: None,
            type_bits: None,
            glue_factory: None,
            alt_channel: None,
            // 模板对象不走 33 型包装表（非注册谱系）——通道不适用。
            wrapper: WrapperOutcome::NoneNoDefault,
        }
    }

    /// 实例化一棵施加后的定义树（根=Frame 声明）。
    ///
    /// 语句序承载（E-0027/E-0062：建帧→〔INHERITS 已由 TreeCompiler 预消解〕
    /// →属性环→子元素）；名字登记走 `register_child_name`（E-0173 事实⑥
    /// CFrame::SetName→步进器建入模型）；子帧挂接=SetParent+def_attach
    /// （FUN_6f071cf0 定义树侧挂）。
    pub fn instantiate(
        &mut self,
        tree: &FrameTree,
        scope: &mut ScopeRegistry,
    ) -> Result<FrameId, InstantiateError> {
        let root = tree.node(tree.root()).expect("定义树根存在");
        match root.kind {
            NodeKind::Frame { .. } => {}
            _ => return Err(InstantiateError::RootNotFrame),
        }
        self.instantiate_node(None, tree, root, scope)
    }

    fn instantiate_node(
        &mut self,
        parent: Option<FrameId>,
        tree: &FrameTree,
        node: &Node,
        scope: &mut ScopeRegistry,
    ) -> Result<FrameId, InstantiateError> {
        let (plan, is_frame_kind) = match &node.kind {
            NodeKind::Frame { frame_type } => {
                let plan = self.route(frame_type).map_err(|e| {
                    if let InstantiateError::UnrecognizedType { type_name, .. } = &e {
                        InstantiateError::UnrecognizedType {
                            type_name: type_name.clone(),
                            frame: node.name.clone().unwrap_or_default(),
                        }
                    } else {
                        e
                    }
                })?;
                self.log.push(PipelineEvent::FrameRouted {
                    name: node.name.clone().unwrap_or_default(),
                    type_name: frame_type.clone(),
                });
                (plan, true)
            }
            NodeKind::Element(kind) => (Self::route_element(*kind), false),
            // Layer 节点由宿主路径 consume_layer 消费（E-0116：声明容器非
            // CFrame），不会进入本函数。
            NodeKind::Layer => return Err(InstantiateError::RootNotFrame),
        };
        let id = self.arena.frame_new(
            parent,
            0,
            0,
            CFRAME_VT_MAIN,
            CFRAME_VT_SUB,
            node.name.as_deref(),
        );
        // 路由结果挂体（工程存储；vt 双表=基线承载，派生类取值未证沿留）。
        self.arena.body_mut(id).fdf_kind = Some(plan.type_name.clone());
        self.log.push(match &plan.dispatch {
            RouteDispatch::TemplateElement { kind } => PipelineEvent::ElementCreated {
                kind: kind.as_str(),
                name: node.name.clone(),
                parent: parent.map(|p| p.0).unwrap_or(0),
            },
            _ => PipelineEvent::FrameCreated {
                name: node.name.clone(),
                frame: id.0,
                parent: parent.map(|p| p.0),
            },
        });
        if let Some(name) = &node.name {
            self.arena.register_child_name(name, id);
        }
        if let Some(p) = parent {
            self.arena.def_attach(p, id);
        }
        // 属性环（Frame 型）+SetPoint 写方记录；模板元素体属性保留字面
        // （模板对象布局未证，不走属性环）。
        let mut fields = ObjectFields::new();
        let mut anchors = Vec::new();
        if is_frame_kind {
            let bits = plan.type_bits.unwrap_or(0);
            let mut ring = AttrRing::new(bits, node.text.as_ref().map(|t| t.value.as_str()));
            for p in &node.properties {
                for ev in ring.apply(&p.name, &p.values, &mut fields) {
                    self.log.push(PipelineEvent::Attr(ev));
                }
            }
            for sp in &node.layout.points {
                self.log.push(PipelineEvent::AnchorWritten {
                    frame: id.0,
                    slot: sp.anchor_from,
                    anchor_to: sp.anchor_to as u32,
                    name: sp.name.clone(),
                });
                anchors.push(AnchorWrite {
                    slot: sp.anchor_from,
                    anchor_to: sp.anchor_to as u32,
                    name: sp.name.clone(),
                    x: sp.x,
                    y: sp.y,
                    relative: None,
                });
            }
        }
        let element_properties = if is_frame_kind {
            Vec::new()
        } else {
            node.properties
                .iter()
                .map(|p| (p.name.clone(), p.values.clone()))
                .collect::<Vec<_>>()
        };
        self.runtimes.insert(
            id,
            FrameRuntime {
                plan,
                fields,
                layout: node.layout.clone(),
                layer_value: None,
                bands: LayerBands::default(),
                anchors,
                text: node.text.clone(),
                element_properties,
            },
        );
        // 模板元素登记面副作用（具名 Texture/String；宿主=父帧）。
        if !is_frame_kind {
            if let Some(p) = parent {
                let props: Vec<(String, Vec<Value>)> = self
                    .runtimes
                    .get(&id)
                    .map(|r| r.element_properties.clone())
                    .unwrap_or_default();
                self.element_side_effects(p, node, &props, scope);
            }
        }
        // 子元素走查（声明序；Layer=块消费，其余递归建帧）。
        for &child in &node.children {
            let child_node = tree.node(child).expect("定义树节点存在");
            match &child_node.kind {
                NodeKind::Layer => self.consume_layer(id, tree, child_node, scope),
                _ => {
                    self.instantiate_node(Some(id), tree, child_node, scope)?;
                }
            }
        }
        Ok(id)
    }

    /// 模板元素语句副作用（E-0085②/E-0168①登记面）：
    /// 具名 Texture→贴图 scope 登记（ITEM_TEX 形；scope 命中=引用复用不重登）；
    /// 具名 String→字符串 scope 登记+自动入层（BLOCK_FONT 形+`FUN_6f074540`
    /// 推；+0x24 门语义未证=恒推）。层号=宿主帧当前层值（缺省 0，档头沿留）。
    fn element_side_effects(
        &mut self,
        host: FrameId,
        node: &Node,
        props: &[(String, Vec<Value>)],
        scope: &mut ScopeRegistry,
    ) {
        let NodeKind::Element(kind) = &node.kind else {
            return;
        };
        let Some(name) = &node.name else { return };
        let file = props.iter().find_map(|(k, v)| {
            if k == "File" {
                v.first().and_then(|x| match x {
                    Value::Str(s) => Some(s.clone()),
                    _ => None,
                })
            } else {
                None
            }
        });
        let key = format!("{}/{}", scope.current_domain, name);
        match kind {
            ElementKind::Texture => {
                // scope 命中引用复用、未中新对象（E-0085② 纹理条目）。
                if matches!(scope.lookup(ScopeKind::Texture, name), ScopeLookup::Miss) {
                    scope.register_texture(&key, file.as_deref().unwrap_or(""));
                    self.log.push(PipelineEvent::TextureRegistered {
                        name: name.clone(),
                        file,
                    });
                }
            }
            ElementKind::String => {
                let value = props
                    .iter()
                    .find_map(|(k, v)| {
                        if k == "Text" || k == "Value" {
                            v.first().and_then(|x| match x {
                                Value::Str(s) => Some(s.clone()),
                                _ => None,
                            })
                        } else {
                            None
                        }
                    })
                    .unwrap_or_default();
                scope.register_string(&key, &value);
                self.log
                    .push(PipelineEvent::StringRegistered { name: name.clone() });
                let layer = self
                    .runtimes
                    .get(&host)
                    .and_then(|r| r.layer_value)
                    .unwrap_or(0);
                if let Some(rt) = self.runtimes.get_mut(&host) {
                    rt.bands.push_string(LayerRef {
                        layer,
                        key: key.clone(),
                        source: name.clone(),
                    });
                }
                self.log.push(PipelineEvent::StringAutoEntered {
                    frame: host.0,
                    layer,
                    name: name.clone(),
                });
            }
        }
    }

    /// Layer 块消费（E-0085② Layer 值域+E-0168① 块体）：
    /// 块头置层号（`FUN_6f075c60`）→体内闭集语句
    /// （UseTexture/UseString 属性+Texture/String 元素——E-0097④ 闭集）。
    fn consume_layer(
        &mut self,
        host: FrameId,
        tree: &FrameTree,
        node: &Node,
        scope: &mut ScopeRegistry,
    ) {
        let Some(name) = &node.name else {
            return;
        };
        let value = layer_named(name).or_else(|| name.parse::<i32>().ok().and_then(layer_int));
        let Some(value) = value else {
            self.log.push(PipelineEvent::LayerValueInvalid {
                frame: host.0,
                name: name.clone(),
            });
            return;
        };
        if let Some(rt) = self.runtimes.get_mut(&host) {
            rt.layer_value = Some(value);
        }
        self.log.push(PipelineEvent::LayerSet {
            frame: host.0,
            value,
        });
        // 属性面：UseTexture/UseString → scope 查 → 逐层带 push；闭集外=
        // 「Warning, unknown keyword in context」警告面承载。
        for entry in &node.properties {
            if entry.name != "UseTexture" && entry.name != "UseString" {
                self.log.push(PipelineEvent::UnknownInLayer {
                    frame: host.0,
                    what: entry.name.clone(),
                });
                continue;
            }
            let Some(Value::Str(target)) = entry.values.first() else {
                self.log.push(PipelineEvent::UnknownInLayer {
                    frame: host.0,
                    what: entry.name.clone(),
                });
                continue;
            };
            let kind = if entry.name == "UseTexture" {
                ScopeKind::Texture
            } else {
                ScopeKind::String
            };
            match scope.lookup(kind, target) {
                ScopeLookup::Hit { key, .. } => {
                    if let Some(rt) = self.runtimes.get_mut(&host) {
                        match kind {
                            ScopeKind::Texture => {
                                rt.bands.push_texture(LayerRef {
                                    layer: value,
                                    key: key.clone(),
                                    source: target.clone(),
                                });
                                self.log.push(PipelineEvent::ScopeTextureResolved {
                                    frame: host.0,
                                    layer: value,
                                    key,
                                });
                            }
                            ScopeKind::String => {
                                rt.bands.push_string(LayerRef {
                                    layer: value,
                                    key: key.clone(),
                                    source: target.clone(),
                                });
                                self.log.push(PipelineEvent::ScopeStringResolved {
                                    frame: host.0,
                                    layer: value,
                                    key,
                                });
                            }
                        }
                    }
                }
                ScopeLookup::Miss => {
                    self.log.push(PipelineEvent::ScopeMiss {
                        frame: host.0,
                        kind: match kind {
                            ScopeKind::Texture => "texture",
                            ScopeKind::String => "string",
                        },
                        name: target.clone(),
                    });
                }
            }
        }
        // 元素面：Layer 体内 Texture/String（闭集；不建帧——模板对象）。
        for &child in &node.children {
            let child_node = tree.node(child).expect("定义树节点存在");
            match &child_node.kind {
                NodeKind::Element(_) => {
                    let props: Vec<(String, Vec<Value>)> = child_node
                        .properties
                        .iter()
                        .map(|p| (p.name.clone(), p.values.clone()))
                        .collect();
                    self.element_side_effects(host, child_node, &props, scope);
                }
                other => {
                    self.log.push(PipelineEvent::UnknownInLayer {
                        frame: host.0,
                        what: format!("{:?}", other),
                    });
                }
            }
        }
    }

    /// 装配期消费（`FUN_6f095a50` 走查器模型+E-0168① 消费面+E-0222③ 施加方）：
    /// 锚名解析（`FUN_6f094fb0` 面；四层作用域链未证=名字表精确查承载）→
    /// 逐层 0..4 贴图（`FUN_6f096610`）/字符串（`FUN_6f095df0` 置渲染文本）。
    /// 先锚点后逐层的交错序未逐体（档头沿留）。
    pub fn assemble(&mut self, root: FrameId, scope: &ScopeRegistry) {
        if !self.arena.alive(root) {
            return;
        }
        // 锚名解析（名字表精确查；miss=错误面事件）。
        let anchors: Vec<(usize, String)> = self
            .runtimes
            .get(&root)
            .map(|r| {
                r.anchors
                    .iter()
                    .filter(|a| a.slot < 9)
                    .map(|a| (a.slot, a.name.clone()))
                    .collect()
            })
            .unwrap_or_default();
        for (slot, name) in anchors {
            match self.arena.find_child(&name) {
                Some(rel) => {
                    if let Some(rt) = self.runtimes.get_mut(&root) {
                        for w in rt.anchors.iter_mut() {
                            if w.slot == slot {
                                w.relative = Some(rel);
                            }
                        }
                    }
                    self.log.push(PipelineEvent::AnchorBound {
                        frame: root.0,
                        slot,
                        name,
                        relative: rel.0,
                    });
                }
                None => self.log.push(PipelineEvent::AnchorNameMiss {
                    frame: root.0,
                    name,
                }),
            }
        }
        // 逐层消费（FUN_6f0961f0 双循环模型：layer=0..4，先贴图后字符串
        // ——E-0168① 数组序）。
        let bands = self
            .runtimes
            .get(&root)
            .map(|r| r.bands.clone())
            .unwrap_or_default();
        for layer in 0..LAYER_COUNT as i32 {
            for t in bands.textures_at(layer) {
                self.log.push(PipelineEvent::TextureApplied {
                    frame: root.0,
                    layer,
                    key: t.key.clone(),
                });
            }
            for s in bands.strings_at(layer) {
                let value = scope
                    .get(ScopeKind::String, &s.key)
                    .unwrap_or_default()
                    .to_owned();
                self.log.push(PipelineEvent::TextApplied {
                    frame: root.0,
                    layer,
                    source: s.source.clone(),
                    value,
                });
            }
        }
        // 子帧递归（运行时帧树序）。
        let children = self.arena.children(root);
        for c in children {
            self.assemble(c, scope);
        }
    }
}
