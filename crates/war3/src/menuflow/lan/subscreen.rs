//! 局域网/创建游戏子屏实例化与合成（`menuflow::lan::subscreen`，E-0331 契约 C1–C3 消费面，
//! 2026-12-03 LAN-SUBSCREEN-W）。
//!
//! 原版机制（E-0331 事实①②，复引 E-0059③/E-0243）：屏 8/9/11 的槽 55 构造期经
//! `FUN_6f0909c0(name)` 工厂把三件子屏各自建成**独立帧树**存入屏对象字段，初始化尾以
//! `FUN_6f0bd750(子屏+0xb4, 容器帧+0xb4)` 锚到宿主屏的容器帧。子屏帧**不在**宿主屏的
//! FDF 树里——宿主树只提供容器矩形。
//!
//! 本模块承载：
//! - [`SUBSCREEN_SPECS`]：三屏三件 (FrameDef, 容器, 槽 55 字段) 规格表；
//! - [`LanSubScreens::build`]：每件子屏＝独立 FrameDef 编译树＋**独立帧池**；
//! - [`SubScreenInstance::container_px`]/[`SubScreenInstance::root_rect`]：子屏根矩形＝
//!   宿主容器帧布局矩形（E-0140：以容器帧矩形为相对源）；
//! - [`draw_subscreen`]：以容器矩形为宿主走查子屏树，quad 平移到屏像素系。
//!
//! **独立帧池是工程选型（非证据）**：16 屏共享同一 `FrameArena`，其名字注册表
//! （`find_child` 同名后登记胜）是 `LayoutSolver::rect_of_name` 的解析源。子屏帧名
//! （`LockTeamsLabel`/`MaxPlayersIcon`/`MapInfoPane`…）与屏 5 Skirmish 原生同名帧冲突，
//! 入共享池会让 Skirmish 的布局求值经子屏帧的父链串线到屏 9 根而解不出。
//! 独立帧池下 [`crate::render::frameui::layout_px_rects_with_widgets`] 等走查入口的
//! `FrameId` 一律是子屏池内句柄——**不得**与宿主池句柄混用（悬停/禁用集等入参只传
//! 子屏池句柄或空）。
//!
//! 运行期布局写方（`FUN_6f0bd8a0` SetPoint / 显隐位）落在本实例的编译树节点与帧池
//! 旗标上：[`SubScreenInstance::set_point`] / [`SubScreenInstance::set_text`] /
//! [`SubScreenInstance::show`]。`FrameArena` 非 `Clone`，持有它的三个局域网状态体随之
//! 不再派生 `Clone`（库内无克隆点）。

use std::collections::HashMap;
use std::path::Path;

use crate::fdf::cframe::{def_node_from_tree, FrameArena, FrameId};
use crate::fdf::dfa::Dfa;
use crate::fdf::layout::{LayoutRect, UiScale};
use crate::fdf::tree::{FrameTree, NodeId, TextValue, TreeCompiler};
use crate::fdf::value::{SetPointNode, ValueFaces};
use crate::mpq::chain::ArchiveChain;
use crate::render::frameui::{
    backdrop_background, layout_px_rects_with_widgets_xy, DrawList, WidgetRenderOverlay,
};
#[cfg(feature = "fontraster")]
use crate::render::UI_TEXTURE_FLAGS_BASE;

use super::super::runtime::{load_cache_misses, FrameVisual};
use super::super::FontFace;
#[cfg(feature = "fontraster")]
use super::super::MENU_Y_SCALE;

/// 纹理载荷（宽, 高, RGBA8）——`runtime::TexturePayload` 同形。
type TexturePayload = (u32, u32, Vec<u8>);

/// 屏 9 列表框子屏（`MapListBox.fdf`：背板＋滚动条）。
pub const MAP_LIST_BOX: &str = "MapListBox";
/// 屏 9 列表框子屏滚动条帧名（`MapListBox.fdf` `Frame "SCROLLBAR"`；E-0169 增补
/// S9ROWS-EV Q1/Q2 槽 72 写站目标 `[+0x238]`）。
pub const MAP_LIST_SCROLL_BAR: &str = "MapListScrollBar";
/// 屏 8 列表框子屏（`ListBoxWar3.fdf`：背板＋滚动条）。
pub const LIST_BOX_WAR3: &str = "ListBoxWar3";
/// 地图信息子屏（`MapInfoPane.fdf`；`CMapInfoPane`）。
pub const MAP_INFO_PANE: &str = "MapInfoPane";
/// 屏 9 高级选项子屏（`AdvancedOptionsPane.fdf`：7 对标签＋5 复选框＋2 下拉）。
pub const ADV_OPTIONS_PANE: &str = "AdvancedOptionsPane";
/// 屏 8/11 高级选项显示子屏（`AdvancedOptionsDisplay.fdf`：7 对标签·值文本）。
pub const ADV_OPTIONS_DISPLAY: &str = "AdvancedOptionsDisplay";
/// 屏 11 队伍子屏（`TeamSetup.fdf`）。
pub const TEAM_SETUP: &str = "TeamSetup";

/// 单件子屏规格：(FrameDef 名, 宿主容器帧名, 槽 55 字段偏移)。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubScreenSpec {
    pub screen: u8,
    /// `FUN_6f0909c0(name)` 的 FrameDef 名。
    pub frame_def: &'static str,
    /// `FUN_6f0bd750` 第二参的宿主容器帧名。
    pub container: &'static str,
    /// 存该子屏的屏对象字段（证据读数锚，不参与运行期逻辑）。
    pub host_field: u32,
}

const fn spec(
    screen: u8,
    frame_def: &'static str,
    container: &'static str,
    host_field: u32,
) -> SubScreenSpec {
    SubScreenSpec {
        screen,
        frame_def,
        container,
        host_field,
    }
}

/// 三屏三件规格表（屏 8＝E-0331 事实②；屏 9＝事实①；屏 11＝E-0243/E-0325 字段表）。
/// 行序＝槽 55 构造期建帧序。
pub const SUBSCREEN_SPECS: [SubScreenSpec; 9] = [
    // 屏 8 LocalMultiplayerJoin：slot55 0x6f2bdd90。
    spec(8, LIST_BOX_WAR3, "GameListContainer", 0x1c8),
    spec(8, MAP_INFO_PANE, "MapInfoPaneContainer", 0x1d0),
    spec(8, ADV_OPTIONS_DISPLAY, "AdvancedOptionsContainer", 0x1e0),
    // 屏 9 LocalMultiplayerCreate：slot55 0x6f2bda90。
    spec(9, MAP_LIST_BOX, "MapListContainer", 0x1e0),
    spec(9, MAP_INFO_PANE, "MapInfoPaneContainer", 0x1ec),
    spec(9, ADV_OPTIONS_PANE, "AdvancedOptionsPaneContainer", 0x1f8),
    // 屏 11 GameChatroom：slot55 0x6f2bcd60。
    spec(11, TEAM_SETUP, "TeamSetupContainer", 0x1f8),
    spec(11, MAP_INFO_PANE, "MapInfoPaneContainer", 0x20c),
    spec(11, ADV_OPTIONS_DISPLAY, "AdvancedOptionsContainer", 0x21c),
];

/// 单件子屏实例：独立编译树＋独立帧池。
#[derive(Debug)]
pub struct SubScreenInstance {
    spec: &'static SubScreenSpec,
    /// FrameDef 编译树（运行期 SetPoint 写方的目标；节点文本＝`SetText` 写方目标）。
    pub tree: FrameTree,
    /// 独立帧池（名字注册表与宿主池隔离；显隐位写方目标）。
    pub arena: FrameArena,
    /// 子屏根帧（`body(root).fdf_name == frame_def`）。
    pub root: FrameId,
}

/// 一屏的三件子屏（行序＝规格表序）。
#[derive(Debug, Default)]
pub struct LanSubScreens {
    pub screen: u8,
    pub items: Vec<SubScreenInstance>,
    /// 编译失败的 FrameDef 名（结构化降级，不静默）。
    pub missing: Vec<&'static str>,
    /// 文本帧自适应尺寸真测回调句柄（E-0315 事实①；第 106 轮 ②——子屏走查叠层与
    /// `MapInfoPane` 顶行宽同源真测；装配期由 menuflow 接线，`None`＝内置估测回退）。
    pub text_measurer: Option<super::super::text_measurer::TextMeasurerHandle>,
}

impl LanSubScreens {
    /// 某屏的三件规格（规格表按屏号连续成段；无该屏段＝空表）。
    pub fn specs(screen: u8) -> &'static [SubScreenSpec] {
        let start = SUBSCREEN_SPECS
            .iter()
            .position(|s| s.screen == screen)
            .unwrap_or(SUBSCREEN_SPECS.len());
        let end = SUBSCREEN_SPECS[start..]
            .iter()
            .position(|s| s.screen != screen)
            .map(|n| start + n)
            .unwrap_or(SUBSCREEN_SPECS.len());
        &SUBSCREEN_SPECS[start..end]
    }

    /// 按规格表实例化一屏的三件子屏。
    pub fn build(screen: u8, compiler: &TreeCompiler, dfa: &Dfa, faces: &ValueFaces) -> Self {
        let mut out = Self {
            screen,
            items: Vec::new(),
            missing: Vec::new(),
            text_measurer: None,
        };
        for spec in Self::specs(screen) {
            match compiler.build(spec.frame_def, dfa, faces) {
                Ok(tree) => {
                    let node = def_node_from_tree(&tree, tree.root());
                    let mut arena = FrameArena::new();
                    let root = arena.build_from_defs(&node);
                    out.items.push(SubScreenInstance {
                        spec,
                        tree,
                        arena,
                        root,
                    });
                }
                Err(e) => {
                    println!(
                        "LAN-SUBSCREEN-BUILD-MISS screen={screen} frame-def={} detail={e:?} (E-0331 C1 结构化降级)",
                        spec.frame_def
                    );
                    out.missing.push(spec.frame_def);
                }
            }
        }
        out
    }

    /// 按 FrameDef 名取实例。
    pub fn get(&self, frame_def: &str) -> Option<&SubScreenInstance> {
        self.items.iter().find(|i| i.frame_def() == frame_def)
    }

    /// 按 FrameDef 名取可变实例。
    pub fn get_mut(&mut self, frame_def: &str) -> Option<&mut SubScreenInstance> {
        self.items.iter_mut().find(|i| i.frame_def() == frame_def)
    }

    /// 本屏全部子屏帧名。
    pub fn frame_names(&self) -> Vec<&str> {
        self.items.iter().flat_map(|i| i.frame_names()).collect()
    }
}

impl SubScreenInstance {
    pub fn frame_def(&self) -> &'static str {
        self.spec.frame_def
    }

    pub fn container(&self) -> &'static str {
        self.spec.container
    }

    pub fn host_field(&self) -> u32 {
        self.spec.host_field
    }

    /// 本子屏编译树全部帧名。
    pub fn frame_names(&self) -> Vec<&str> {
        self.tree
            .nodes()
            .iter()
            .filter_map(|n| n.name.as_deref())
            .collect()
    }

    /// 本子屏帧池内按名取帧句柄。
    pub fn frame(&self, name: &str) -> Option<FrameId> {
        self.arena.find_child(name)
    }

    /// 编译树节点号（按帧名）。
    pub fn node(&self, name: &str) -> Option<NodeId> {
        self.tree
            .nodes()
            .iter()
            .find(|n| n.name.as_deref() == Some(name))
            .map(|n| n.id)
    }

    /// 宿主屏树内容器帧的像素矩形（屏像素系，顶行在上）。
    ///
    /// 容器帧或其祖先隐藏（守卫位）时帧不入布局表 ⇒ `None`：宿主面板显隐由此传导到
    /// 子屏（屏 9 `MapInfoPanel`/`AdvancedOptionsPanel` 切换）。
    pub fn container_px(
        &self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: f32,
    ) -> Option<[f32; 4]> {
        self.container_px_xy(arena, tree, root, host, UiScale::uniform(ui_scale))
    }

    /// 分轴定标版 [`Self::container_px`]（`ui_scale = UiScale::from_host(&host)`）。
    pub fn container_px_xy(
        &self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
    ) -> Option<[f32; 4]> {
        let adaptive = WidgetRenderOverlay::adaptive(None);
        let rects = layout_px_rects_with_widgets_xy(arena, tree, root, host, ui_scale, &adaptive);
        rects.into_iter().find_map(|(fid, r)| {
            (arena.body(fid).fdf_name.as_deref() == Some(self.spec.container)).then_some(r)
        })
    }

    /// 子屏根布局矩形＝容器帧布局矩形（`FUN_6f0bd750` 锚装配；E-0140 相对源）。
    ///
    /// `container_px` 为屏像素系 `[x0, y0, x1, y1]`，`host` 为屏布局矩形
    /// （`c = [下, 左, 上, 右]`）；逆变换＝`frameui::layout_to_px` 的逐分量逆。
    pub fn root_rect(container_px: [f32; 4], host: LayoutRect) -> LayoutRect {
        LayoutRect {
            c: [
                host.c[2] - container_px[3],
                host.c[1] + container_px[0],
                host.c[2] - container_px[1],
                host.c[1] + container_px[2],
            ],
        }
    }

    /// 子屏树布局表（像素系相对子屏根；`= (FrameId, [x0,y0,x1,y1])`，后项绘于上）。
    pub fn rects(
        &self,
        root_rect: LayoutRect,
        ui_scale: f32,
        widgets: &WidgetRenderOverlay<'_>,
    ) -> Vec<(FrameId, [f32; 4])> {
        self.rects_xy(root_rect, UiScale::uniform(ui_scale), widgets)
    }

    /// 分轴定标版 [`Self::rects`]（`ui_scale` 必须取宿主屏 `UiScale::from_host(&host)`，
    /// 不得由子屏 `root_rect` 纵横比反推）。
    pub fn rects_xy(
        &self,
        root_rect: LayoutRect,
        ui_scale: UiScale,
        widgets: &WidgetRenderOverlay<'_>,
    ) -> Vec<(FrameId, [f32; 4])> {
        layout_px_rects_with_widgets_xy(
            &self.arena,
            &self.tree,
            self.root,
            root_rect,
            ui_scale,
            widgets,
        )
    }

    /// 当前子屏根布局表内按帧名取像素矩形。
    pub fn rect_of(&self, rects: &[(FrameId, [f32; 4])], name: &str) -> Option<[f32; 4]> {
        rects.iter().find_map(|&(fid, r)| {
            (self.arena.body(fid).fdf_name.as_deref() == Some(name)).then_some(r)
        })
    }

    /// 子屏布局表平移到屏像素系（容器不可解＝宿主面板隐藏 ⇒ 空表）。
    /// 命中域与绘制面同源：同一求解器、同一容器原点。
    pub fn screen_rects(
        &self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: f32,
        widgets: &WidgetRenderOverlay<'_>,
    ) -> Vec<(FrameId, [f32; 4])> {
        self.screen_rects_xy(arena, tree, root, host, UiScale::uniform(ui_scale), widgets)
    }

    /// 分轴定标版 [`Self::screen_rects`]。
    pub fn screen_rects_xy(
        &self,
        arena: &FrameArena,
        tree: &FrameTree,
        root: FrameId,
        host: LayoutRect,
        ui_scale: UiScale,
        widgets: &WidgetRenderOverlay<'_>,
    ) -> Vec<(FrameId, [f32; 4])> {
        let Some(c) = self.container_px_xy(arena, tree, root, host, ui_scale) else {
            return Vec::new();
        };
        let mut rects = self.rects_xy(Self::root_rect(c, host), ui_scale, widgets);
        for (_, r) in rects.iter_mut() {
            r[0] += c[0];
            r[1] += c[1];
            r[2] += c[0];
            r[3] += c[1];
        }
        rects
    }

    /// `FUN_6f0bd8a0(this, slot=from, relative, id=to, x, y)`：写一槽 SetPoint
    /// （E-0140；同槽后写者胜——编译树槽表按 `anchor_from` 原位覆写）。
    /// `relative=None` 表示以屏根矩形为相对源（产品侧由调用方传子屏根帧名）。
    pub fn set_point(
        &mut self,
        frame: &str,
        anchor_from: usize,
        anchor_to: usize,
        relative: &str,
        x: f64,
        y: f64,
    ) {
        let Some(node) = self.node(frame) else {
            return;
        };
        let p = SetPointNode {
            x,
            y,
            anchor_from,
            anchor_to,
            name: relative.to_string(),
        };
        let node = self.tree.node_mut(node).expect("节点在树");
        match node
            .layout
            .points
            .iter_mut()
            .find(|q| q.anchor_from == anchor_from)
        {
            Some(q) => *q = p,
            None => node.layout.points.push(p),
        }
    }

    /// 写帧文本（`SetText` 写方的产品承载：`text_params` 只读 `Node.text.value`）。
    pub fn set_text(&mut self, frame: &str, text: &str) {
        let Some(node) = self.node(frame) else {
            return;
        };
        let node = self.tree.node_mut(node).expect("节点在树");
        match node.text.as_mut() {
            Some(t) => t.value = text.to_string(),
            None => {
                node.text = Some(TextValue {
                    source: String::new(),
                    value: text.to_string(),
                })
            }
        }
    }

    /// 读帧当前文本（未写＝空串）。
    pub fn text_of(&self, frame: &str) -> &str {
        self.node(frame)
            .and_then(|n| self.tree.node(n))
            .and_then(|n| n.text.as_ref())
            .map(|t| t.value.as_str())
            .unwrap_or("")
    }

    /// `FUN_6f0bcb50(帧布局, 1)`：清全部锚（`SetAllPoints` 一并清）并置脏。
    pub fn clear_points(&mut self, frame: &str) {
        let Some(node) = self.node(frame) else {
            return;
        };
        let node = self.tree.node_mut(node).expect("节点在树");
        node.layout.points.clear();
        node.layout.set_all_points = false;
    }

    /// 改写帧 `BackdropBackground` 贴图（`frameui::backdrop_background` 取首个同名声明的
    /// 首个字符串字面——同位覆写；无声明则追加）。
    pub fn set_backdrop_background(&mut self, frame: &str, path: &str) {
        let Some(node) = self.node(frame) else {
            return;
        };
        let node = self.tree.node_mut(node).expect("节点在树");
        let value = crate::fdf::Value::Str(path.to_string());
        match node
            .properties
            .iter_mut()
            .find(|p| p.name == "BackdropBackground")
        {
            Some(p) => {
                if p.values.is_empty() {
                    p.values.push(value);
                } else {
                    p.values[0] = value;
                }
            }
            None => node.properties.push(crate::fdf::tree::Property {
                name: "BackdropBackground".to_string(),
                values: vec![value],
            }),
        }
    }

    /// 写帧宽（`FUN_6f0bd960`：`this+0x58`←栈参 float；E-0297/E-0070）。
    pub fn set_width(&mut self, frame: &str, width: f64) {
        let Some(node) = self.node(frame) else {
            return;
        };
        self.tree.node_mut(node).expect("节点在树").layout.width = Some(width);
    }

    /// 写帧高（与 [`Self::set_width`] 对偶的单字段置；高 setter 体未单独取证，
    /// 仅作 FDF `Height` 的运行期等价承载）。
    pub fn set_height(&mut self, frame: &str, height: f64) {
        let Some(node) = self.node(frame) else {
            return;
        };
        self.tree.node_mut(node).expect("节点在树").layout.height = Some(height);
    }

    /// 隐藏帧（守卫位置位；子树随之不入布局表与走查）。
    pub fn hide(&mut self, frame: &str) {
        if let Some(fid) = self.frame(frame) {
            self.arena.body_mut(fid).flags_c |= crate::render::frameui::SLOT9_GUARD_VISIBLE_MASK;
        }
    }

    /// 显示帧（守卫位清零）。
    pub fn show(&mut self, frame: &str) {
        if let Some(fid) = self.frame(frame) {
            self.arena.body_mut(fid).flags_c &= !crate::render::frameui::SLOT9_GUARD_VISIBLE_MASK;
        }
    }

    /// 帧是否可见（守卫位清零）。
    pub fn is_visible(&self, frame: &str) -> bool {
        self.frame(frame)
            .map(|fid| {
                self.arena.body(fid).flags_c & crate::render::frameui::SLOT9_GUARD_VISIBLE_MASK == 0
            })
            .unwrap_or(false)
    }

    /// 列表框类子屏（屏 8 `ListBoxWar3`／屏 9 `MapListBox`：背板＋滚动条，树内无行帧——
    /// 原版行帧为列表框运行期子帧，产品侧由宿主控件叠层发射）。合成序上先于宿主表并入
    /// （行画在背板之上）。
    pub fn is_list_box(&self) -> bool {
        self.spec.frame_def == LIST_BOX_WAR3 || self.spec.frame_def == MAP_LIST_BOX
    }
}

/// 绘制表整体平移到屏像素系（子屏走查以容器矩形为宿主，产物相对容器左上角）。
pub fn shift_draw_list(list: &mut DrawList, origin_px: [f32; 2]) {
    for q in list.quads.iter_mut() {
        q.dst[0] += origin_px[0];
        q.dst[1] += origin_px[1];
        q.dst[2] += origin_px[0];
        q.dst[3] += origin_px[1];
    }
}

/// 以 `root_rect`（＝容器布局矩形）为宿主走查子屏树并把 quad 平移到屏像素系。
///
/// `origin_px`＝容器在屏像素系的左上角。`skin_lookup`＝全局装饰回调
/// （`DecorateFileNames` 皮肤键展开，与宿主屏走查同源）。
pub fn draw_subscreen(
    inst: &SubScreenInstance,
    root_rect: LayoutRect,
    origin_px: [f32; 2],
    ui_scale: f32,
    widgets: &WidgetRenderOverlay<'_>,
    skin_lookup: Option<&dyn Fn(&str) -> Option<String>>,
) -> DrawList {
    draw_subscreen_xy(
        inst,
        root_rect,
        origin_px,
        UiScale::uniform(ui_scale),
        widgets,
        skin_lookup,
    )
}

/// 分轴定标版 [`draw_subscreen`]。
pub fn draw_subscreen_xy(
    inst: &SubScreenInstance,
    root_rect: LayoutRect,
    origin_px: [f32; 2],
    ui_scale: UiScale,
    widgets: &WidgetRenderOverlay<'_>,
    skin_lookup: Option<&dyn Fn(&str) -> Option<String>>,
) -> DrawList {
    let mut list = crate::render::walk_screen_with_widgets_xy(
        &inst.arena,
        &inst.tree,
        inst.root,
        root_rect,
        ui_scale,
        |n| backdrop_background(n).map(str::to_owned),
        &[],
        skin_lookup,
        Some(widgets),
    );
    shift_draw_list(&mut list, origin_px);
    list
}

/// 字形 quad 批整体平移（出字产物是裸 quad 列表，未携纹理表）。
#[cfg(feature = "fontraster")]
fn shift_quads(quads: &mut [crate::render::DrawQuad], origin_px: [f32; 2]) {
    for q in quads.iter_mut() {
        q.dst[0] += origin_px[0];
        q.dst[1] += origin_px[1];
        q.dst[2] += origin_px[0];
        q.dst[3] += origin_px[1];
    }
}

/// 刷新期子屏合成：逐件求容器矩形 → 子屏走查（含控件叠层）→ 纹理补缺 → 文本出字
/// → 并入帧合成物。返回合成的子屏件数。
///
/// - 容器不可解（宿主面板隐藏／容器不在屏）的子屏跳过＝宿主显隐向子屏传导；
/// - 子屏出字的悬停/按压高亮不接（宿主池句柄对子屏池无意义，传空）；
/// - 图集页键按子屏 FrameDef 名区分：同一帧内两次出字的页快照字形集合不同，
///   不可共用键（`FrameVisual::append` 按路径复用载荷）；
/// - `pick`：本次并入的子屏选择（调用方按 painter 序分两批——列表框子屏先于宿主表、
///   其余子屏在其后）。
#[allow(clippy::too_many_arguments)]
pub(in crate::menuflow) fn composite_screen(
    subs: &mut LanSubScreens,
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host: LayoutRect,
    cache: &mut HashMap<String, TexturePayload>,
    chain: &mut ArchiveChain,
    gamedir: &Path,
    font: Option<&FontFace>,
    skin_resolver: Option<&dyn crate::audio::NameResolver>,
    frame: &mut FrameVisual,
    overlay_for: impl Fn(&SubScreenInstance) -> WidgetRenderOverlay<'static>,
    pick: impl Fn(&SubScreenInstance) -> bool,
) -> usize {
    let lookup = |key: &str| skin_resolver.and_then(|r| r.resolve(key));
    let skin_cb: Option<&dyn Fn(&str) -> Option<String>> = skin_resolver.map(|_| &lookup as _);
    // 分轴定标单一源（host 宽高派生 `(W/0.8, H/0.6)`；E-0297 / E-0313）。
    let ui_scale = UiScale::from_host(&host);
    let mut composited = 0usize;
    for inst in subs.items.iter_mut().filter(|inst| pick(&**inst)) {
        let Some(c) = inst.container_px_xy(arena, tree, root, host, ui_scale) else {
            continue;
        };
        let rr = SubScreenInstance::root_rect(c, host);
        let widgets = overlay_for(inst);
        // `MinimapImage` 归档真图载荷（E-0321③/E-0329④；2026-12-08 R126）：解码产物按身份键
        // 预插载荷缓存（`load_cache_misses` 命中即跳过链读），quad 由走查按同键引用；
        // 载荷域＝RGBA8 上传域（E-0112 事实①），由合成期一次换算随 `MinimapBitmap` 携带。
        for mm in &widgets.map_minimap {
            if !cache.contains_key(&mm.tex_key) {
                cache.insert(
                    mm.tex_key.clone(),
                    (mm.width, mm.height, (*mm.payload).clone()),
                );
            }
        }
        // 门关（无 fontraster）时后续不出字，`mut` 仅在门内有读写。
        #[allow(unused_mut)]
        let mut list = draw_subscreen_xy(inst, rr, [c[0], c[1]], ui_scale, &widgets, skin_cb);
        load_cache_misses(cache, &list.textures, chain, gamedir);
        #[cfg(feature = "fontraster")]
        if let Some(f) = font {
            let page_base = list.textures.len() as u32;
            let mut provider = crate::render::AtlasGlyphProvider::new(f.cache, f.atlas, page_base)
                .with_font_file(f.file);
            if let Some(cjk) = f.cjk_cache {
                provider = provider.with_cjk_cache(cjk);
            }
            let mut emit = crate::render::emit_screen_text_quads_with_state_xy(
                &inst.arena,
                &inst.tree,
                inst.root,
                rr,
                ui_scale,
                MENU_Y_SCALE,
                &provider,
                None,
                None,
                &[],
                None,
            );
            shift_quads(&mut emit.quads, [c[0], c[1]]);
            list.quads.extend(emit.quads);
            for (k, payload) in provider.page_payloads().into_iter().enumerate() {
                let key = format!("atlas://lansub/{}/page{k}", inst.frame_def());
                cache.insert(key.clone(), payload);
                list.textures.push(key);
                list.texture_flags.push(UI_TEXTURE_FLAGS_BASE);
            }
        }
        #[cfg(not(feature = "fontraster"))]
        let _ = font;
        frame.append(&list, cache);
        composited += 1;
    }
    composited
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menuflow::runtime::MenuRuntime;

    const TEST_CORPUS: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/WarcraftIIIFrozenThrone"
    );

    fn assemble_lan_test_menu() -> MenuRuntime {
        let cfg = crate::menuflow::MenuConfig {
            datadir: Some(TEST_CORPUS.to_string()),
            prefs_store: crate::menuflow::PrefsStoreKind::Memory,
            boot_screen: Some(2),
            ..Default::default()
        };
        crate::menuflow::assemble::assemble(&cfg).expect("assemble LAN test menu")
    }

    fn click_test_control(m: &mut MenuRuntime, screen: u8, name: &str) {
        let slot = m.slots[screen as usize]
            .as_ref()
            .unwrap_or_else(|| panic!("screen {screen} slot missing"));
        let rects = crate::render::frameui::layout_px_rects(
            &m.rt.mgr.arena,
            &slot.tree,
            slot.root,
            m.host,
            1000.0,
        );
        let (_, [x0, y0, x1, y1]) = rects
            .iter()
            .rev()
            .find(|(fid, _)| m.rt.mgr.arena.body(*fid).fdf_name.as_deref() == Some(name))
            .unwrap_or_else(|| panic!("control {name} not visible on screen {screen}"));
        let cx = ((x0 + x1) * 0.5) as i32;
        let cy = ((y0 + y1) * 0.5) as i32;
        // 单次完整左键点击（按下＋抬起同钮；E-0174 同钮链）。
        for pressed in [true, false] {
            crate::menuflow::mouse::feed_button(
                m,
                crate::game_input::source::InputOrigin::Host,
                1,
                pressed,
                cx,
                cy,
            );
        }
        m.refresh();
    }

    /// 帧内引用「路径含 needle」纹理的 quad 数（大小写不敏感）。
    fn quads_with_texture_containing(m: &MenuRuntime, needle: &str) -> usize {
        let Some(f) = m.frame.as_ref() else {
            return 0;
        };
        let needle = needle.to_ascii_lowercase();
        let hit: std::collections::HashSet<u32> = f
            .list
            .textures
            .iter()
            .enumerate()
            .filter(|(_, t)| t.to_ascii_lowercase().contains(&needle))
            .map(|(i, _)| i as u32)
            .collect();
        f.list
            .quads
            .iter()
            .filter(|q| hit.contains(&q.texture))
            .count()
    }

    /// E-0331 C1 接线面：装配期三屏各实例化三件子屏进状态体；屏 9 刷新期随
    /// `AdvancedOptionsPanel` 显隐合成/不合成 `AdvancedOptionsPane` 子屏。
    #[test]
    fn t_subscreens_assembled_in_lan_states_and_composited() {
        if !std::path::Path::new(TEST_CORPUS).join("war3.mpq").is_file() {
            println!("SKIP t_subscreens_assembled_in_lan_states_and_composited: corpus missing");
            return;
        }
        let mut m = assemble_lan_test_menu();
        let expected: [(u8, [&str; 3]); 3] = [
            (8, [LIST_BOX_WAR3, MAP_INFO_PANE, ADV_OPTIONS_DISPLAY]),
            (9, [MAP_LIST_BOX, MAP_INFO_PANE, ADV_OPTIONS_PANE]),
            (11, [TEAM_SETUP, MAP_INFO_PANE, ADV_OPTIONS_DISPLAY]),
        ];
        for (screen, names) in expected {
            let subs = match screen {
                8 => m.lan_join.as_ref().map(|s| &s.subscreens),
                9 => m.lan_create_extras.as_ref().map(|s| &s.subscreens),
                _ => m.lan_chatroom.as_ref().map(|s| &s.subscreens),
            }
            .unwrap_or_else(|| panic!("屏 {screen} 状态体缺席"));
            assert!(
                subs.missing.is_empty(),
                "屏 {screen} 编译失败：{:?}",
                subs.missing
            );
            let got: Vec<&str> = subs.items.iter().map(|i| i.frame_def()).collect();
            assert_eq!(got, names, "屏 {screen} 子屏序");
        }

        click_test_control(&mut m, 2, "LocalAreaNetworkButton");
        for ch in "Thrall".chars() {
            assert!(m.feed_lan_char(ch));
        }
        click_test_control(&mut m, 8, "CreateButton");
        assert_eq!(m.rt.mgr.current, Some(9));
        // 初始 MapInfo 面板：AdvancedOptionsPane 子屏不入帧。
        let popup_bg = "GlueScreen-Button1-BackdropBackground";
        let before = quads_with_texture_containing(&m, popup_bg);
        assert!(
            quads_with_texture_containing(&m, "MinimapCover3") > 0,
            "MapInfo 面板可见时小地图盖图应入帧"
        );
        click_test_control(&mut m, 9, "MapInfoButton");
        let shown = quads_with_texture_containing(&m, popup_bg);
        assert!(
            shown > before,
            "切到高级选项面板后 AdvancedOptionsPane 子屏下拉背板应入帧（{before}→{shown}）"
        );
        click_test_control(&mut m, 9, "AdvancedOptionsButton");
        assert_eq!(
            quads_with_texture_containing(&m, popup_bg),
            before,
            "切回 MapInfo 面板后 AdvancedOptionsPane 子屏应退出帧"
        );
    }

    /// 测试用地图信息快照（非回退：`is_fallback=false` 才进 `LoadMapInfo` 顶行定位）。
    fn test_display(name: &str, auth: bool) -> crate::glue::mapinfo::MapInfoDisplay {
        crate::glue::mapinfo::MapInfoDisplay {
            map_name: name.to_string(),
            max_players: "2".to_string(),
            suggested_players: "2".to_string(),
            map_size: "128×128".to_string(),
            map_tileset: "Ashenvale".to_string(),
            map_desc: "d".to_string(),
            max_players_icon: Some(crate::glue::mapinfo::MAX_PLAYERS_ICON_TABLE[0]),
            auth_icon: auth.then_some(crate::glue::mapinfo::AUTH_ICON_TABLE[2].1),
            is_fallback: false,
            auth_kind: crate::glue::mapinfo::AUTH_KIND_UNKNOWN_DEFAULT,
            w3i_flags: Some(0),
            minimap_source: crate::glue::mapinfo::MinimapPreviewSource::Cleared,
        }
    }

    /// E-0331 C2′ 接线面：屏 9 刷新期把 `lm_create_list.map_info.display` 同步进 `MapInfoPane`
    /// 子屏——顶行三帧按 `LoadMapInfo` 定位（行心＝容器中心），地图名与值帧文本落子屏。
    #[test]
    fn t_map_info_pane_top_row_synced_from_lm_create_on_refresh() {
        if !std::path::Path::new(TEST_CORPUS).join("war3.mpq").is_file() {
            println!(
                "SKIP t_map_info_pane_top_row_synced_from_lm_create_on_refresh: corpus missing"
            );
            return;
        }
        let mut m = assemble_lan_test_menu();
        click_test_control(&mut m, 2, "LocalAreaNetworkButton");
        for ch in "Thrall".chars() {
            assert!(m.feed_lan_char(ch));
        }
        click_test_control(&mut m, 8, "CreateButton");
        assert_eq!(m.rt.mgr.current, Some(9));
        m.lm_create_list.as_mut().unwrap().map_info.display = Some(test_display("TestMap", true));
        m.refresh();

        let slot = m.slots[9].as_ref().unwrap();
        let inst = m
            .lan_create_extras
            .as_ref()
            .unwrap()
            .subscreens
            .get(MAP_INFO_PANE)
            .expect("屏 9 MapInfoPane 子屏");
        assert_eq!(inst.text_of("MapNameValue"), "TestMap");
        assert!(inst.is_visible("MaxPlayersIcon") && inst.is_visible("AuthIcon"));
        let host = m.host;
        let rects = inst.screen_rects(
            &m.rt.mgr.arena,
            &slot.tree,
            slot.root,
            host,
            m.ui_scale(),
            &WidgetRenderOverlay {
                enable_adaptive_text: true,
                ..Default::default()
            },
        );
        let icon = inst.rect_of(&rects, "MaxPlayersIcon").unwrap();
        let auth = inst.rect_of(&rects, "AuthIcon").unwrap();
        // 容器 [483.4375, 37.5, 755.3125, 360.625]（E-0331 C1 闭式值）⇒ 行心 619.375。
        assert!(
            ((icon[0] + auth[2]) * 0.5 - 619.375).abs() < 0.02,
            "屏 9 顶行应以容器中心居中：图标 {icon:?} 认证 {auth:?}"
        );
        assert!(
            (icon[1] - 39.5).abs() < 0.02,
            "图标 top＝容器 top+2px：{icon:?}"
        );
    }

    /// E-0331 C3′ 接线面：屏 11 刷新期按 `lan_chatroom.adv_flags` 同步 `AdvancedOptionsDisplay`
    /// 子屏——默认旗标隐藏整板；非默认显示并按串表展开 7 值帧。
    #[test]
    fn t_adv_options_display_synced_from_chatroom_flags_on_refresh() {
        if !std::path::Path::new(TEST_CORPUS).join("war3.mpq").is_file() {
            println!(
                "SKIP t_adv_options_display_synced_from_chatroom_flags_on_refresh: corpus missing"
            );
            return;
        }
        let mut m = assemble_lan_test_menu();
        m.switch_with_audio(11, "test-chatroom");
        assert_eq!(m.rt.mgr.current, Some(11));
        fn adv(m: &MenuRuntime) -> &SubScreenInstance {
            m.lan_chatroom
                .as_ref()
                .unwrap()
                .subscreens
                .get(super::ADV_OPTIONS_DISPLAY)
                .expect("屏 11 AdvancedOptionsDisplay 子屏")
        }

        // 默认旗标 0x648：隐藏整板。
        m.refresh();
        assert!(!adv(&m).is_visible(super::ADV_OPTIONS_DISPLAY));

        // 取消「锁定队伍」：显示；7 值帧文本＝串表展开（`UI\FrameDef\GlobalStrings.fdf`）。
        let mut st = crate::glue::teamsetup::AdvancedOptionsState::default();
        st.lock_teams = false;
        let flags = st.pack_flags();
        m.lan_chatroom.as_mut().unwrap().adv_flags = flags;
        m.refresh();
        let yes = m.lan_error_strings["YES"].clone();
        let no = m.lan_error_strings["NO"].clone();
        let observers = m.lan_error_strings["FULL_OBSERVERS"].clone();
        let default = m.lan_error_strings["DEFAULT"].clone();
        let inst = adv(&m);
        assert!(inst.is_visible(super::ADV_OPTIONS_DISPLAY));
        assert_eq!(inst.text_of("LockTeamsValue"), no);
        assert_eq!(inst.text_of("TeamsTogetherValue"), yes);
        assert_eq!(inst.text_of("ObserversValue"), observers);
        assert_eq!(inst.text_of("MapVisibilityValue"), default);

        // 改回默认旗标：再次隐藏。
        m.lan_chatroom.as_mut().unwrap().adv_flags = crate::glue::teamsetup::ADV_OPT_DEFAULT_FLAGS;
        m.refresh();
        assert!(!adv(&m).is_visible(super::ADV_OPTIONS_DISPLAY));
    }

    /// E-0317⑤×E-0325 C3：屏 9 点选地图行 → case 5（`0x6f2dbcc0`）只调 `SetMapPath` 置 200ms
    /// 防抖 → 帧泵 `Tick`（`0x6f2d8330`）过窗才装载 → 地图信息子屏文本随选中更新。
    /// （产物离屏读数暴露：帧泵防抖块原只覆盖屏 5/6/13/14，屏 9 换选后右栏停留在入场首项。）
    #[test]
    fn t_lmcreate_selection_updates_map_info_pane_after_debounce_tick() {
        if !std::path::Path::new(TEST_CORPUS).join("war3.mpq").is_file() {
            println!(
                "SKIP t_lmcreate_selection_updates_map_info_pane_after_debounce_tick: corpus missing"
            );
            return;
        }
        let mut m = assemble_lan_test_menu();
        click_test_control(&mut m, 2, "LocalAreaNetworkButton");
        for ch in "Thrall".chars() {
            assert!(m.feed_lan_char(ch));
        }
        click_test_control(&mut m, 8, "CreateButton");
        assert_eq!(m.rt.mgr.current, Some(9));
        // 三行合成地图（无 `.w3i` ⇒ `LoadMapInfo` 回退快照：显示名＝裸文件名）。
        {
            let lmc = m.lm_create_list.as_mut().unwrap();
            lmc.set_scan(Box::new(|_| {
                Ok((0..3).map(|i| (format!("Map{i}.w3x"), false)).collect())
            }));
            lmc.loaded = false;
        }
        m.refresh();
        let sub_name = |m: &MenuRuntime| {
            m.lan_create_extras
                .as_ref()
                .unwrap()
                .subscreens
                .get(MAP_INFO_PANE)
                .expect("屏 9 MapInfoPane 子屏")
                .text_of("MapNameValue")
                .to_string()
        };

        // 入场：偏好空 ⇒ 自动选首行并强制装载 ⇒ 子屏显示 Map0。
        assert_eq!(
            m.lm_create_list.as_ref().unwrap().browser.selected_row,
            Some(0)
        );
        assert_eq!(sub_name(&m), "Map0", "入场首项");

        fn click_row(m: &mut MenuRuntime, row: usize, at_secs: f64) {
            let lmc = m.lm_create_list.as_ref().unwrap();
            let slot = m.slots[9].as_ref().unwrap();
            let lr = crate::menuflow::maplist::SkirmishMapListState::find_container_rect(
                &m.rt.mgr.arena,
                &slot.tree,
                slot.root,
                m.host,
                m.ui_scale(),
                lmc.container_frame,
            )
            .expect("MapListContainer 布局矩形");
            let row_h = crate::glue::maplist::ROW_HEIGHT_UI * m.ui_scale();
            // 行带命中域＝屏 9 槽 72 钉面（E-0169 增补 S9ROWS-EV Q1/Q2：顶内缩
            // 0.013125f，2026-12-07 S9ROWS-W 行锚消费——旧行为「行自容器顶起」为本刀
            // 前承载，命中带自本刀起含顶/底内缩）。
            let inset = crate::glue::maplist::LIST_BOX_INSET_UI * m.ui_scale();
            let cx = ((lr[0] + lr[2]) * 0.5) as i32;
            let cy = (lr[1] + inset + row as f32 * row_h + row_h * 0.5) as i32;
            m.rt.timer_clock_secs = at_secs;
            for pressed in [true, false] {
                crate::menuflow::mouse::feed_button(
                    m,
                    crate::game_input::source::InputOrigin::Host,
                    1,
                    pressed,
                    cx,
                    cy,
                );
            }
        }

        // 点选第 2 行（t=100s，距入场 `SetMapPath` 远超 200ms ⇒ `+0x3b8` 不刷新）：case 5 只置脏标。
        click_row(&mut m, 1, 100.0);
        assert_eq!(
            m.lm_create_list.as_ref().unwrap().browser.selected_row,
            Some(1)
        );
        assert!(
            m.lm_create_list.as_ref().unwrap().map_info.dirty,
            "case 5 应只置防抖脏标"
        );
        // 首个帧泵 tick：`now > [+0x3b8]+200` 成立 ⇒ 装载 ⇒ 子屏显示新选中地图。
        m.pump_case_timers(100.05);
        assert_eq!(sub_name(&m), "Map1", "帧泵 Tick 装载后子屏应显示新选中地图");

        // 200ms 内连点第 3 行（t=100.15s）：`SetMapPath` 刷新 `+0x3b8` ⇒ 防抖窗内不装载。
        click_row(&mut m, 2, 100.15);
        assert_eq!(
            m.lm_create_list.as_ref().unwrap().browser.selected_row,
            Some(2)
        );
        m.pump_case_timers(100.25);
        assert_eq!(sub_name(&m), "Map1", "防抖窗内不装载");
        m.pump_case_timers(100.4);
        assert_eq!(sub_name(&m), "Map2", "过防抖窗后装载");
    }

    /// E-0331 C1 合成序：列表框子屏（背板＋滚动条）是列表行的**底板**——原版行帧为列表框运行期
    /// 子帧（画在背板之上）；产品宿主列表行由控件叠层发射。故合成帧内列表行 quad 必须排在
    /// 列表框背板 quad 之后（产物离屏读数暴露：背板后并入时半透明背板压暗行文字与选中高亮）。
    #[test]
    fn t_list_subscreen_backdrop_composited_below_host_rows() {
        if !std::path::Path::new(TEST_CORPUS).join("war3.mpq").is_file() {
            println!("SKIP t_list_subscreen_backdrop_composited_below_host_rows: corpus missing");
            return;
        }
        let mut m = assemble_lan_test_menu();
        click_test_control(&mut m, 2, "LocalAreaNetworkButton");
        for ch in "Thrall".chars() {
            assert!(m.feed_lan_char(ch));
        }
        click_test_control(&mut m, 8, "CreateButton");
        assert_eq!(m.rt.mgr.current, Some(9));
        {
            let lmc = m.lm_create_list.as_mut().unwrap();
            lmc.set_scan(Box::new(|_| {
                Ok((0..3).map(|i| (format!("Map{i}.w3x"), false)).collect())
            }));
            lmc.loaded = false;
        }
        m.refresh();
        let slot = m.slots[9].as_ref().unwrap();
        let c = crate::menuflow::maplist::SkirmishMapListState::find_container_rect(
            &m.rt.mgr.arena,
            &slot.tree,
            slot.root,
            m.host,
            m.ui_scale(),
            m.lm_create_list.as_ref().unwrap().container_frame,
        )
        .expect("MapListContainer 布局矩形");
        let fr = m.frame.as_ref().expect("帧合成物");
        let in_container = |q: &crate::render::DrawQuad| {
            q.dst[0] < c[2] && q.dst[2] > c[0] && q.dst[1] < c[3] && q.dst[3] > c[1]
        };
        let mut backdrop = Vec::new();
        let mut others = Vec::new();
        for (i, q) in fr.list.quads.iter().enumerate() {
            if !in_container(q) {
                continue;
            }
            let tex = fr.list.textures[q.texture as usize].to_ascii_lowercase();
            if tex.contains("bnet-inputbox-") {
                backdrop.push(i);
            } else {
                others.push(i);
            }
        }
        assert!(!backdrop.is_empty(), "容器内应有列表框背板 quad");
        assert!(!others.is_empty(), "容器内应有宿主列表行 quad");
        assert!(
            backdrop.iter().max() < others.iter().min(),
            "列表框背板应先于列表行并入：背板 {backdrop:?} 行 {others:?}"
        );
    }

    // —— R126 屏 9 `MinimapImage` 真图接线验收脚手架（E-0321③ Q3／E-0329④ Q4）——

    /// DotA 6.83d 语料（`testdata/DotA v6.83d.w3x`）：真实归档字节锚。
    const DOTA_MAP: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/DotA v6.83d.w3x"
    );

    fn dota_member(entry: &str) -> Option<Vec<u8>> {
        let mut arc = crate::mapload::MapArchive::open(std::path::Path::new(DOTA_MAP)).ok()?;
        arc.read(entry.as_bytes()).ok()
    }

    fn enter_lm_create(m: &mut MenuRuntime) {
        click_test_control(m, 2, "LocalAreaNetworkButton");
        for ch in "Thrall".chars() {
            assert!(m.feed_lan_char(ch));
        }
        click_test_control(m, 8, "CreateButton");
        assert_eq!(m.rt.mgr.current, Some(9));
    }

    /// 装两行合成名（真实归档字节锚）：`Preview.w3x` ＝ Preview 支全成员；
    /// `MapOnly.w3x` ＝ 屏蔽 `war3mapPreview.*`（成员缺席面）⇒ 落 Map 底图支并叠 `.mmp`。
    fn install_dota_rows(m: &mut MenuRuntime) {
        let lmc = m.lm_create_list.as_mut().expect("屏 9 列表运行态");
        lmc.set_scan(Box::new(|_| {
            Ok(vec![
                ("Preview.w3x".to_string(), false),
                ("MapOnly.w3x".to_string(), false),
            ])
        }));
        lmc.set_w3i_loader(Box::new(|_| dota_member("war3map.w3i")));
        lmc.set_minimap_reader(Box::new(|rel: &str, entry: &str| {
            if rel.contains("MapOnly") && entry.to_ascii_lowercase().starts_with("war3mappreview") {
                return None;
            }
            dota_member(entry)
        }));
        lmc.loaded = false;
    }

    /// 屏 9 列表行点击（防抖时间戳由 `at_secs` 给定；同既有 S9ROWS 用例命中带公式）。
    fn click_list_row(m: &mut MenuRuntime, row: usize, at_secs: f64) {
        let lmc = m.lm_create_list.as_ref().unwrap();
        let slot = m.slots[9].as_ref().unwrap();
        let lr = crate::menuflow::maplist::SkirmishMapListState::find_container_rect(
            &m.rt.mgr.arena,
            &slot.tree,
            slot.root,
            m.host,
            m.ui_scale(),
            lmc.container_frame,
        )
        .expect("MapListContainer 布局矩形");
        let row_h = crate::glue::maplist::ROW_HEIGHT_UI * m.ui_scale();
        let inset = crate::glue::maplist::LIST_BOX_INSET_UI * m.ui_scale();
        let cx = ((lr[0] + lr[2]) * 0.5) as i32;
        let cy = (lr[1] + inset + row as f32 * row_h + row_h * 0.5) as i32;
        m.rt.timer_clock_secs = at_secs;
        for pressed in [true, false] {
            crate::menuflow::mouse::feed_button(
                m,
                crate::game_input::source::InputOrigin::Host,
                1,
                pressed,
                cx,
                cy,
            );
        }
    }

    /// 帧内引用 `mapminimap://` 身份键的 quad：`(quad 下标, 纹理下标, dst)`。
    fn minimap_quads(m: &MenuRuntime) -> Vec<(usize, u32, [f32; 4])> {
        let Some(f) = m.frame.as_ref() else {
            return Vec::new();
        };
        let hit: std::collections::HashSet<u32> = f
            .list
            .textures
            .iter()
            .enumerate()
            .filter(|(_, t)| t.starts_with(crate::menuflow::minimap::MINIMAP_TEXTURE_KEY_PREFIX))
            .map(|(i, _)| i as u32)
            .collect();
        f.list
            .quads
            .iter()
            .enumerate()
            .filter(|(_, q)| hit.contains(&q.texture))
            .map(|(i, q)| (i, q.texture, q.dst))
            .collect()
    }

    /// `MapInfoPane` 子屏 `MinimapImage` 帧矩形（屏像素系；叠层平移后的同源读数）。
    fn minimap_image_rect(m: &MenuRuntime) -> [f32; 4] {
        let slot = m.slots[9].as_ref().expect("屏 9 槽");
        let inst = m
            .lan_create_extras
            .as_ref()
            .expect("屏 9 状态体")
            .subscreens
            .get(MAP_INFO_PANE)
            .expect("屏 9 MapInfoPane 子屏");
        let rects = inst.screen_rects(
            &m.rt.mgr.arena,
            &slot.tree,
            slot.root,
            m.host,
            m.ui_scale(),
            &WidgetRenderOverlay {
                enable_adaptive_text: true,
                ..Default::default()
            },
        );
        inst.rect_of(&rects, "MinimapImage")
            .expect("MinimapImage 帧矩形")
    }

    fn bgra_at(bgra: &[u8], w: usize, x: usize, y: usize) -> [u8; 4] {
        let o = (y * w + x) * 4;
        [bgra[o], bgra[o + 1], bgra[o + 2], bgra[o + 3]]
    }

    /// 真 `.w3i` 字节把 `flags` 位 0（`MAP_HIDE_MINIMAP`）置起：按「flags 值在体内唯一」
    /// 定位字段（含重解析自证）。
    fn dota_w3i_with_hidden_minimap() -> Vec<u8> {
        use crate::mapload::w3i::{parse_w3i_info, W3I_SEGMENTS_FULL};
        let mut bytes = dota_member("war3map.w3i").expect("war3map.w3i");
        let flags = parse_w3i_info(&bytes, W3I_SEGMENTS_FULL)
            .expect(".w3i 解析")
            .flags;
        let pat = flags.to_le_bytes();
        let hits: Vec<usize> = bytes
            .windows(4)
            .enumerate()
            .filter(|(_, w)| *w == pat)
            .map(|(i, _)| i)
            .collect();
        assert_eq!(hits.len(), 1, "flags 值应在 `.w3i` 体内唯一出现：{hits:?}");
        let off = hits[0];
        bytes[off..off + 4].copy_from_slice(&(flags | 1).to_le_bytes());
        let again = parse_w3i_info(&bytes, W3I_SEGMENTS_FULL).expect("改写后重解析");
        assert_eq!(again.flags & 1, 1, "改写后 hide 位应齐");
        bytes
    }

    /// R126 屏 9 `MinimapImage` 真图接线：正常入口（局域网创建游戏 → 地图列表选中）驱动。
    ///
    /// 覆盖：Preview 支命中（不叠 `.mmp`）→ Map 底图支（叠 `.mmp`，25 条记录中 11 条落像素）
    /// → A→B→A 连续切换（贴图身份替换而非叠加）。断言面＝quad 唯一＋`dst`＝`MinimapImage`
    /// 帧矩形＋帧载荷字节（上传域 RGBA8）＝归档解码产物（E-0321③ Q3／E-0329④ Q4）。
    #[test]
    fn t_screen9_minimap_texture_from_map_archive_preview_then_map_bottom() {
        if !std::path::Path::new(DOTA_MAP).is_file() {
            println!(
                "SKIP t_screen9_minimap_texture_from_map_archive_preview_then_map_bottom: corpus missing"
            );
            return;
        }
        let mut m = assemble_lan_test_menu();
        enter_lm_create(&mut m);
        install_dota_rows(&mut m);
        m.refresh();

        let pane_rect = minimap_image_rect(&m);
        // —— A 段：Preview 支（`war3mapPreview.tga` 先命中；`.mmp` 只在 Map 底图支读）——
        let bmp_a = m
            .lm_create_list
            .as_ref()
            .unwrap()
            .minimap_bitmap()
            .expect("Preview 支应解码成功")
            .clone();
        assert_eq!(bmp_a.entry, "war3mapPreview.tga");
        assert_eq!((bmp_a.width, bmp_a.height), (256, 256));
        assert!(
            !bmp_a.mmp_overlaid && bmp_a.mmp_records == 0 && bmp_a.mmp_applied == 0,
            "Preview 支不叠 `.mmp`（E-0252⑤1：`FUN_6f6ee3d0` 只在 Preview 失败回退族内）"
        );
        let raw_prev = dota_member("war3mapPreview.tga").expect("war3mapPreview.tga");
        let (w, h, prev_bgra) =
            crate::menuflow::minimap::decode_minimap_image("war3mapPreview.tga", &raw_prev)
                .expect("TGA 解码");
        assert_eq!((w, h), (256, 256));
        assert_eq!(&*bmp_a.bgra, &prev_bgra, "叠加域字节＝归档成员解码产物");
        assert_eq!(
            &*bmp_a.payload,
            &crate::render::texture::bgra_to_rgba(&prev_bgra),
            "上传域＝BGRA→RGBA 重排（E-0112 事实①）"
        );

        let quads = minimap_quads(&m);
        assert_eq!(
            quads.len(),
            1,
            "帧内应恰有一枚 `mapminimap://` 贴图 quad：{quads:?}"
        );
        let (_, tex_a, dst_a) = quads[0];
        {
            let f = m.frame.as_ref().expect("帧合成物");
            assert_eq!(
                f.list.textures[tex_a as usize],
                bmp_a.texture_key(),
                "quad 引用键＝解码产物身份键"
            );
            for k in 0..4 {
                assert!(
                    (dst_a[k] - pane_rect[k]).abs() <= 0.01,
                    "quad dst 应等于 `MinimapImage` 帧矩形：{dst_a:?} vs {pane_rect:?}"
                );
            }
            let pl = &f.payloads[tex_a as usize];
            assert_eq!((pl.0, pl.1), (256, 256));
            assert_eq!(pl.2, *bmp_a.payload, "帧内载荷＝上传域字节");
        }

        // —— B 段：Map 底图支（Preview 成员缺席 ⇒ 续走到 `war3mapMap.blp`；叠 `.mmp`）——
        click_list_row(&mut m, 1, 100.0);
        m.pump_case_timers(100.05);
        let bmp_b = m
            .lm_create_list
            .as_ref()
            .unwrap()
            .minimap_bitmap()
            .expect("Map 底图支应解码成功")
            .clone();
        assert_eq!(bmp_b.entry, "war3mapMap.blp");
        assert_eq!((bmp_b.width, bmp_b.height), (256, 256));
        assert!(bmp_b.mmp_overlaid, "Map 底图支叠 `.mmp`");
        assert_eq!(
            (bmp_b.mmp_records, bmp_b.mmp_applied),
            (25, 11),
            "DotA `.mmp` 25 条（type1×14／type2×11）；槽 1（`MinimapIconNeutralBuilding` 8×8）\
             因缩放体级未取证挂起 ⇒ 只叠 11 条 type2（`MinimapIconStartLoc` 16×16 恒等装载）"
        );
        // 真实叠加读数：记录[14] `type=2 (116,134) color=0xff20c000` ⇒ 中心像素被着染覆盖、
        // 目标 A 保持（E-0329④ 严格 f32 alpha 混合＋保 dst.A）。
        assert_eq!(
            bgra_at(&bmp_b.bgra, 256, 116, 134),
            [0x00, 0xc0, 0x20, 0xff],
            "叠加中心像素＝着染后的图标源色"
        );
        let raw_map = dota_member("war3mapMap.blp").expect("war3mapMap.blp");
        let (_, _, map_raw) =
            crate::menuflow::minimap::decode_minimap_image("war3mapMap.blp", &raw_map)
                .expect("BLP 解码");
        assert_eq!(
            bgra_at(&map_raw, 256, 116, 134),
            [0x4e, 0x23, 0x15, 0xff],
            "底图同点原字节（叠加前）"
        );
        let diff = bmp_b
            .bgra
            .iter()
            .zip(map_raw.iter())
            .filter(|(a, b)| a != b)
            .count();
        assert_eq!(diff, 718, "叠加改写字节数（11 条 StartLoc 图标覆面）");
        assert_eq!(
            &*bmp_b.payload,
            &crate::render::texture::bgra_to_rgba(&bmp_b.bgra)
        );

        let quads_b = minimap_quads(&m);
        assert_eq!(quads_b.len(), 1, "贴图替换而非叠加：{quads_b:?}");
        {
            let f = m.frame.as_ref().expect("帧合成物");
            assert_eq!(f.list.textures[quads_b[0].1 as usize], bmp_b.texture_key());
            assert_ne!(bmp_b.texture_key(), bmp_a.texture_key(), "身份键随地图替换");
            assert!(
                !f.list.textures.iter().any(|t| t == &bmp_a.texture_key()),
                "旧地图贴图键应退出本帧纹理表"
            );
            for k in 0..4 {
                assert!((quads_b[0].2[k] - pane_rect[k]).abs() <= 0.01);
            }
        }

        // —— C 段：A→B→A 回到首行（身份键复用，帧内仍唯一）——
        click_list_row(&mut m, 0, 200.0);
        m.pump_case_timers(200.05);
        let bmp_c = m
            .lm_create_list
            .as_ref()
            .unwrap()
            .minimap_bitmap()
            .expect("回到 Preview 支")
            .clone();
        assert_eq!(bmp_c.entry, "war3mapPreview.tga");
        assert_eq!(bmp_c.texture_key(), bmp_a.texture_key(), "A→B→A 身份键复用");
        let quads_c = minimap_quads(&m);
        assert_eq!(quads_c.len(), 1);
        assert_eq!(
            m.frame.as_ref().unwrap().list.textures[quads_c[0].1 as usize],
            bmp_a.texture_key()
        );
    }

    /// R126 屏 9 失败分支（E-0321③ Q3 末支＋未决①）：① 成员在场但解码拒绝 ⇒ 续走下一候选
    /// （粒度只到「装载失败」）；② 全候选缺席 ⇒ 占位 `Minimap-Unknown.blp`，零 `mapminimap://`。
    #[test]
    fn t_screen9_minimap_failure_continuation_and_placeholder() {
        if !std::path::Path::new(DOTA_MAP).is_file() {
            println!("SKIP t_screen9_minimap_failure_continuation_and_placeholder: corpus missing");
            return;
        }
        let mut m = assemble_lan_test_menu();
        enter_lm_create(&mut m);
        {
            let lmc = m.lm_create_list.as_mut().expect("屏 9 列表运行态");
            lmc.set_scan(Box::new(|_| Ok(vec![("Broken.w3x".to_string(), false)])));
            lmc.set_w3i_loader(Box::new(|_| dota_member("war3map.w3i")));
            lmc.set_minimap_reader(Box::new(|_rel: &str, entry: &str| match entry {
                // 32B 垃圾：TGA 解码拒绝 ⇒ 引擎装载器返 null 面（续走）。
                "war3mapPreview.tga" => Some(vec![0u8; 32]),
                _ => dota_member(entry),
            }));
            lmc.loaded = false;
        }
        m.refresh();
        let bmp = m
            .lm_create_list
            .as_ref()
            .unwrap()
            .minimap_bitmap()
            .expect("解码失败应续走到 Map 底图支")
            .clone();
        assert_eq!(bmp.entry, "war3mapMap.blp", "失败支续走候选序");
        assert!(bmp.mmp_overlaid);
        assert_eq!(minimap_quads(&m).len(), 1);

        // 全候选缺席：同一选中路径重装（`Tick` 装载驱动），落占位。
        {
            let lmc = m.lm_create_list.as_mut().expect("屏 9 列表运行态");
            lmc.set_minimap_reader(Box::new(|_rel: &str, _entry: &str| None));
            lmc.map_info.dirty = true;
            assert!(lmc.tick_map_info(1_000_000), "脏标＋过窗应触发装载");
        }
        m.refresh();
        let src = m.lm_create_list.as_ref().unwrap().minimap_source().clone();
        assert_eq!(
            src,
            crate::menuflow::minimap::MinimapImageSource::Placeholder(
                crate::glue::mapinfo::MINIMAP_UNKNOWN_TEX
            ),
            "全候选装载失败 ⇒ 占位支"
        );
        assert_eq!(minimap_quads(&m).len(), 0, "占位支不发射 `mapminimap://`");
        assert!(
            quads_with_texture_containing(&m, "Minimap-Unknown") > 0,
            "占位贴图 `Minimap-Unknown.blp` 应入帧"
        );
    }

    /// R126 屏 9 隐藏与清空两支（E-0321③ Q3-E4／E-0329③ `Clear` 语义）：`.w3i flags` 位 0
    /// （`MAP_HIDE_MINIMAP`）⇒ 占位；无有效选中 ⇒ `Cleared` 零叠层（不落占位）。
    #[test]
    fn t_screen9_minimap_hidden_flag_and_cleared_selection() {
        if !std::path::Path::new(DOTA_MAP).is_file() {
            println!("SKIP t_screen9_minimap_hidden_flag_and_cleared_selection: corpus missing");
            return;
        }
        let mut m = assemble_lan_test_menu();
        enter_lm_create(&mut m);
        let hidden = dota_w3i_with_hidden_minimap();
        {
            let lmc = m.lm_create_list.as_mut().expect("屏 9 列表运行态");
            lmc.set_scan(Box::new(|_| Ok(vec![("Hidden.w3x".to_string(), false)])));
            lmc.set_w3i_loader(Box::new(move |_| Some(hidden.clone())));
            lmc.set_minimap_reader(Box::new(|_rel: &str, entry: &str| dota_member(entry)));
            lmc.loaded = false;
        }
        m.refresh();
        {
            let lmc = m.lm_create_list.as_ref().unwrap();
            let flags = lmc
                .map_info
                .display
                .as_ref()
                .expect("隐藏向量：显示快照应在场")
                .w3i_flags
                .expect(".w3i flags");
            assert_eq!(
                flags & crate::glue::mapinfo::MAP_FLAG_HIDE_MINIMAP,
                crate::glue::mapinfo::MAP_FLAG_HIDE_MINIMAP,
                "改写后 `flags` 隐藏位应齐：{flags:#x}"
            );
            assert_eq!(
                *lmc.minimap_source(),
                crate::menuflow::minimap::MinimapImageSource::Placeholder(
                    crate::glue::mapinfo::MINIMAP_UNKNOWN_TEX
                ),
                "`MAP_HIDE_MINIMAP` ⇒ 跳预览落占位"
            );
        }
        assert_eq!(minimap_quads(&m).len(), 0);
        assert!(
            quads_with_texture_containing(&m, "Minimap-Unknown") > 0,
            "隐藏支占位贴图应入帧"
        );

        // 清空支：列表只剩一项目录（无有效地图选中）⇒ `Clear` 语义零叠层。
        {
            let lmc = m.lm_create_list.as_mut().expect("屏 9 列表运行态");
            lmc.set_scan(Box::new(|_| Ok(vec![("Sub".to_string(), true)])));
            lmc.loaded = false;
        }
        m.refresh();
        {
            let lmc = m.lm_create_list.as_ref().unwrap();
            assert!(lmc.map_info.display.is_none(), "无有效选中 ⇒ 面板清空");
            assert_eq!(
                *lmc.minimap_source(),
                crate::menuflow::minimap::MinimapImageSource::Cleared
            );
        }
        assert_eq!(minimap_quads(&m).len(), 0);
        assert_eq!(
            quads_with_texture_containing(&m, "Minimap-Unknown"),
            0,
            "清空支零叠层（非占位面）"
        );
    }
}
