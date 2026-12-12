//! 定义树→帧对象树构建（FUN_6f071cf0 装载侧：DefNode/def_node_from_tree+FrameArena::build_from_defs/attach_defs/build_child）。
use super::*;

// ─────────────────────────
// 定义树 → 帧对象树（FUN_6f071cf0 装载侧）
// ─────────────────────────

/// 定义树投影节点（[`FrameTree`] 的轻量形状：Frame/Element→帧；Layer=声明
/// 容器**非 CFrame**（E-0116 明记），折叠提升——其帧子挂最近帧祖先。折叠为
/// 工程最小闭合选择（Layer 子帧在运行时树的宿主归属未逐体取证），登记沿留）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefNode {
    /// FDF 类型串（`Frame` 类型 / `Texture`/`String` 元素类名；Layer 折叠后为 `None`）。
    pub fdf_kind: Option<String>,
    pub name: Option<String>,
    pub children: Vec<DefNode>,
    /// 定义树节点 id（保留节点回填；CAM-CONSOLE 2026-12-12：匿名元素帧的
    /// 属性直通道——装载时落 [`FrameBody::def_node`]）。
    pub tree_id: Option<super::super::tree::NodeId>,
}

/// [`FrameTree`] 节点 → 投影（Layer 折叠；Frame/Element 保留原名原类型）。
pub fn def_node_from_tree(tree: &FrameTree, id: super::super::tree::NodeId) -> DefNode {
    use super::super::tree::NodeKind;
    let node = tree.node(id).expect("定义树节点存在");
    let (kind, name, keep) = match &node.kind {
        NodeKind::Frame { frame_type } => (Some(frame_type.clone()), node.name.clone(), true),
        NodeKind::Element(k) => (Some(k.as_str().to_string()), node.name.clone(), true),
        NodeKind::Layer => (None, node.name.clone(), false),
    };
    let mut out = DefNode {
        fdf_kind: keep.then_some(kind).flatten(),
        name,
        children: Vec::new(),
        tree_id: keep.then_some(id),
    };
    for &child in &node.children {
        let sub = def_node_from_tree(tree, child);
        if sub.fdf_kind.is_none() {
            // Layer 折叠：帧孙提升为本帧子（多层连续折叠同形递归）。
            out.children.extend(sub.children);
        } else {
            out.children.push(sub);
        }
    }
    out
}

impl FrameArena {
    /// 从定义树投影构建帧对象树（FDF 装载链模型）：逐节点构造链
    /// [`FrameArena::frame_new`]（父=帧祖先）→ 名字登记 → 定义树侧挂接
    /// （FUN_6f071cf0：AUCHILDNODE 头插）。返回根帧。
    ///
    /// 帧构造取 CFrame 基线双表（屏/控件派生类工厂传各自主/次表——见
    /// `glue::vtables`/`glue::controls`；FDF 类型→运行时类的路由在工厂侧）。
    pub fn build_from_defs(&mut self, root: &DefNode) -> FrameId {
        let kind = root.fdf_kind.clone().unwrap_or_default();
        let id = self.frame_new(
            None,
            0,
            0,
            targets::CFRAME_VT_MAIN,
            targets::CFRAME_VT_SUB,
            root.name.as_deref(),
        );
        self.slot_mut(id).fdf_kind = Some(kind);
        self.slot_mut(id).def_node = root.tree_id;
        if let Some(name) = &root.name {
            self.register_child_name(name, id);
        }
        for child in &root.children {
            self.build_child(id, child);
        }
        id
    }

    /// 在既有父帧下挂定义树投影子树（屏对象根=CScreenFrame 族帧，FDF 子帧
    /// 挂其下；FUN_6f071cf0 定义树侧挂 + 运行时 SetParent 同工位）。返回
    /// 顶层新帧（Layer 折叠节点不产生新帧）。
    pub fn attach_defs(&mut self, parent: FrameId, node: &DefNode) -> Vec<FrameId> {
        let mut out = Vec::new();
        for child in &node.children {
            let id = self.build_child(parent, child);
            if id != parent {
                out.push(id);
            }
        }
        out
    }

    fn build_child(&mut self, parent: FrameId, node: &DefNode) -> FrameId {
        // Layer 折叠（fdf_kind=None）：不建帧，子提升挂最近帧祖先（E-0116：
        // Layer 声明容器非 CFrame）。
        if node.fdf_kind.is_none() {
            for child in &node.children {
                self.build_child(parent, child);
            }
            return parent;
        }
        let kind = node.fdf_kind.clone().unwrap_or_default();
        let id = self.frame_new(
            Some(parent),
            0,
            0,
            targets::CFRAME_VT_MAIN,
            targets::CFRAME_VT_SUB,
            node.name.as_deref(),
        );
        self.slot_mut(id).fdf_kind = Some(kind);
        self.slot_mut(id).def_node = node.tree_id;
        if let Some(name) = &node.name {
            self.register_child_name(name, id);
        }
        self.def_attach(parent, id);
        for child in &node.children {
            self.build_child(id, child);
        }
        id
    }
}
