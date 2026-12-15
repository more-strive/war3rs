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
/// 屏 8 列表框子屏滚动条帧名（`ListBoxWar3.fdf` `Frame "SCROLLBAR" "ListScrollBar"
/// INHERITS WITHCHILDREN "StandardScrollBarTemplate" { SetPoint TOPRIGHT, "ListBoxWar3",
/// TOPRIGHT, 0.0, 0.0 }`——FDF 锚 (0,0)≠slot-72 值 ⇒ 运行期改锚；E-0169 增补
/// S9ROWS-EV 槽 72 写站目标 `[+0x238]`，屏 8 同族＝E-0331 事实② 子屏树）。
pub const LIST_SCROLL_BAR: &str = "ListScrollBar";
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
/// 五屏单件扩展（2026-12-15 R394；读数锚回写＝R398 沿留① 定谳·e0320 增补二，
/// probe_list_anchor_w3_offsets_visgate 64/64）：屏 5 `CSkirmish::slot55` 按名建
/// `MapListBox` 锚定 `MapListContainer`（E-0317① 复钉·存站 0x6f2bfd27·字段
/// +0x2e0）；屏 6/13/14 三文件列表屏与屏 10 LMLoad 同按名建 `MapListBox` 锚定
/// `FileListFrame`（E-0320③/E-0323④）——五屏 slot55 逐屏定谳：屏 6 +0x32c
/// （存站 0x6f2bcab0·mode3）/屏 10 +0x1c0（存站 0x6f2be126·mode1）/屏 13 +0x2ec
/// （存站 0x6f2c0020·mode2）/屏 14 +0x2ec（存站 0x6f2bd2e0·mode1·与屏 13 同偏移）。
pub const SUBSCREEN_SPECS: [SubScreenSpec; 14] = [
    // 屏 5 Skirmish：slot55 按名建 MapListBox（E-0317①）。
    spec(5, MAP_LIST_BOX, "MapListContainer", 0x2e0),
    // 屏 6 CustomCampaign／屏 10 LMLoad／屏 13 ViewReplay／屏 14 LoadSaved：
    // 按名建 MapListBox 锚定 FileListFrame（E-0320③/E-0323④；读数锚＝R398 沿留①
    // 逐屏定谳回写：6=+0x32c／10=+0x1c0／13=+0x2ec／14=+0x2ec）。
    spec(6, MAP_LIST_BOX, "FileListFrame", 0x32c),
    spec(10, MAP_LIST_BOX, "FileListFrame", 0x1c0),
    spec(13, MAP_LIST_BOX, "FileListFrame", 0x2ec),
    spec(14, MAP_LIST_BOX, "FileListFrame", 0x2ec),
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
mod tests;
