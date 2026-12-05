//! 地图信息子屏（`CMapInfoPane`）同步面（E-0331 契约 C2 消费，2026-12-03 LAN-SUBSCREEN-W）。
//!
//! - [`apply_pane_writes`]：把 `glue::mapinfo::layout_e0331` 的写序列落到子屏实例
//!   （SetPoint→编译树槽表、显隐→帧池守卫位、宽→节点 `Width`、清锚→槽表清空）；
//! - [`sync_map_info_pane`]：每刷新幕同步——`Layout` 写序列落盘（`Tick` 的每帧等价承载：
//!   写序列幂等可重放）＋`LoadMapInfo` 的文本/顶行定位/图标贴图（E-0317⑤、E-0331 增补 Q9）
//!   ＋占位小地图叠层。显示快照＝[`MapInfoDisplay`]（E-0317⑤/E-0321③）。
//!
//! 每幕写序＝原版稳态序：`Layout`（门 1 定三帧显隐）→ `LoadMapInfo`（值帧 `SetText`、
//! 两图标贴图、顶行定位——空名隐两图标／非空按认证状态定 `AuthIcon` 显隐并显示
//! `MaxPlayersIcon`）。
//!
//! 显示快照里的串键（`UNKNOWNMAP_*`，`FUN_6f090b00` 按名取 UI 串）由调用方的
//! `resolve_key` 展开；已展开文本（`WorldEditLookupTable` 展开、`.w3i` 原文）原样透传。
//!
//! **未决（证据未闭合前不猜）**：
//! - `MapDescValue` 多行截断（`LoadMapInfo` `0x6f2b3b8b`：`[+0x180]!=0` ⇒ `FUN_6f2a23d0`
//!   按宽/字高折行截断；体未逐句）——本面原样写全文，不折行不截高；
//! - 顶行 `w_name`：原版取 `FUN_6f17fb90(字体, 文本)` 真字形串宽——2026-12-05（菜单台账第
//!   106 轮 ②）起 [`sync_map_info_pane_with`] 带测量器时取 `render::text_extent_of` 同源真测
//!   （子屏叠层同持该回调 ⇒ 与 `MapNameValue` 帧矩形同源）；无测量器（测试/无字体档）
//!   [`sync_map_info_pane`] 保持 `default_text_extent_ui` 估测读数；
//! - 归档内小地图真图（`MinimapPreviewSource::MapArchiveEntry`）解码沿留，本面只落占位图。

use crate::fdf::cframe::{FrameArena, FrameId};
use crate::fdf::layout::LayoutRect;
use crate::fdf::tree::FrameTree;
use crate::glue::mapinfo::layout_e0331::{
    self as pane, MapInfoPaneLayout, PaneAnchor, PaneFrame, PaneWrite,
};
use crate::glue::mapinfo::MapInfoDisplay;
use crate::render::frameui::{
    default_text_extent_ui, MapInfoIconOverlay, TextSizeFn, WidgetRenderOverlay,
};

use super::super::runtime::ui_scale_of;
use super::subscreen::{SubScreenInstance, MAP_INFO_PANE};
use super::LanSubScreens;

/// `MapInfoPane.fdf` `MinimapImage` 的 `Width/Height`（`Layout` 体内 `vt+0x18` 出参的静态承载——
/// 该值只进横排支的 `w2`；纵排门恒 1 的屏 5/8/9/11 不参与）。
pub const MINIMAP_EXTENT_UI: f32 = 0.13125;

/// 有认证图标时的认证状态读数（E-0317⑤：认证状态未解析 ⇒ 显式 `Unknown` 类别 `kind=3`；
/// 顶行门只判 `== 2`）。
const AUTH_STATUS_PRESENT: u32 = 3;

/// 把 `Layout`／`LoadMapInfo` 写序列落到子屏实例。
///
/// `PaneAnchor::Pane`＝子屏根（原版 `edi=esi+0xb4`，子屏根矩形＝容器矩形）。
pub fn apply_pane_writes(inst: &mut SubScreenInstance, writes: &[PaneWrite]) {
    let root_name = inst.frame_def();
    for w in writes {
        match *w {
            PaneWrite::Show(f) => inst.show(f.name()),
            PaneWrite::Hide(f) => inst.hide(f.name()),
            PaneWrite::ClearPoints(f) => inst.clear_points(f.name()),
            PaneWrite::SetPoint {
                frame,
                slot,
                id,
                relative,
                x,
                y,
            } => {
                let rel = match relative {
                    PaneAnchor::Pane => root_name,
                    PaneAnchor::Frame(f) => f.name(),
                };
                inst.set_point(frame.name(), slot, id, rel, x as f64, y as f64);
            }
            PaneWrite::SetWidth { frame, width } => inst.set_width(frame.name(), width as f64),
        }
    }
}

/// 显示快照 → 值帧文本（`(帧, 快照字段)` 对位＝E-0317⑤ 14 帧表；快照缺席＝全空）。
fn write_value_texts(
    inst: &mut SubScreenInstance,
    display: Option<&MapInfoDisplay>,
    resolve_key: &dyn Fn(&str) -> String,
) {
    let frames = [
        PaneFrame::MapNameValue,
        PaneFrame::MaxPlayersValue,
        PaneFrame::SuggestedPlayersValue,
        PaneFrame::MapSizeValue,
        PaneFrame::MapTilesetValue,
        PaneFrame::MapDescValue,
    ];
    let raw: [String; 6] = match display {
        None => Default::default(),
        Some(d) => [
            d.map_name.clone(),
            d.max_players.clone(),
            d.suggested_players.clone(),
            d.map_size.clone(),
            d.map_tileset.clone(),
            d.map_desc.clone(),
        ],
    };
    for (frame, raw) in frames.into_iter().zip(raw) {
        let text = if raw.is_empty() {
            raw
        } else {
            resolve_key(&raw)
        };
        inst.set_text(frame.name(), &text);
    }
}

/// 子屏帧的声明宽（`Layout` 帧 `vt+0x18` 出参＝`this+0x58` 宽因子的产品承载：FDF `Width`
/// 或运行期 `SetWidth` 写值；无声明＝0）。
fn frame_width_ui(inst: &SubScreenInstance, frame: PaneFrame) -> f32 {
    inst.node(frame.name())
        .and_then(|n| inst.tree.node(n))
        .and_then(|n| n.layout.width)
        .map(|w| w as f32)
        .unwrap_or(0.0)
}

/// 每刷新幕同步地图信息子屏。返回叠层输入（**容器相对**像素系；调用方平移到屏像素系）。
///
/// `root_rect`＝子屏根布局矩形（＝宿主容器帧布局矩形）。`display=None`＝已清空
/// （`Clear` 语义：值帧文本全空、两图标隐藏、无小地图叠层、不调 `LoadMapInfo`）。
pub fn sync_map_info_pane(
    inst: &mut SubScreenInstance,
    st: &MapInfoPaneLayout,
    root_rect: LayoutRect,
    ui_scale: f32,
    display: Option<&MapInfoDisplay>,
    resolve_key: &dyn Fn(&str) -> String,
) -> Vec<MapInfoIconOverlay> {
    sync_map_info_pane_with(inst, st, root_rect, ui_scale, display, resolve_key, None)
}

/// [`sync_map_info_pane`] 带文本真测回调形（`measurer`＝`render::text_extent_of` 同源回调；
/// `None`＝内置估测，与旧读数逐值相同）。
#[allow(clippy::too_many_arguments)]
pub fn sync_map_info_pane_with(
    inst: &mut SubScreenInstance,
    st: &MapInfoPaneLayout,
    root_rect: LayoutRect,
    ui_scale: f32,
    display: Option<&MapInfoDisplay>,
    resolve_key: &dyn Fn(&str) -> String,
    measurer: Option<&TextSizeFn<'_>>,
) -> Vec<MapInfoIconOverlay> {
    debug_assert_eq!(inst.frame_def(), MAP_INFO_PANE);
    let pane_width_ui = (root_rect.c[3] - root_rect.c[1]) / ui_scale;
    apply_pane_writes(
        inst,
        &pane::layout_writes(st, true, pane_width_ui, MINIMAP_EXTENT_UI),
    );
    write_value_texts(inst, display, resolve_key);

    // 两图标：快照给贴图＝换绑并显示；快照无（回退支/Clear）＝隐藏（E-0317⑤ 回退支两图标隐藏）。
    for (frame, tex) in [
        (
            PaneFrame::MaxPlayersIcon,
            display.and_then(|d| d.max_players_icon),
        ),
        (PaneFrame::AuthIcon, display.and_then(|d| d.auth_icon)),
    ] {
        match tex {
            Some(tex) => {
                inst.set_backdrop_background(frame.name(), tex);
                inst.show(frame.name());
            }
            None => inst.hide(frame.name()),
        }
    }

    // 顶行定位（`LoadMapInfo 0x6f2b3c95..0x6f2b3ecc`）：回退支（地图头/归档解析失败）在体首
    // 早退——不定位、两图标保持隐藏；非回退按地图名空门与认证状态落写（后写定两图标终态）。
    if let Some(d) = display.filter(|d| !d.is_fallback) {
        let name = inst.text_of(PaneFrame::MapNameValue.name()).to_string();
        // 地图名帧宽＝运行期文本的自适应宽（原版 `CTextFrame::sub[6]`＝`FUN_6f17fb90` 不折行
        // 单行宽；`MapNameValue` 无声明宽，是 `AuthIcon` 右挂的相对源）：有测量器＝真字形
        // 串宽（`SetText` 已落节点文本，回调读运行期文本）；无测量器＝估测函数对运行期
        // 文本求宽（求解器缺省自适应量只读静态 `Text` 属性）。两路都写成显式 `Width`。
        let w_name = inst
            .node(PaneFrame::MapNameValue.name())
            .map(|n| {
                let node = inst.tree.node(n).expect("节点在树");
                match measurer {
                    Some(m) => m(node)[0],
                    None => default_text_extent_ui(node, Some(&name))[0],
                }
            })
            .unwrap_or(None)
            .unwrap_or(0.0);
        if !name.is_empty() {
            inst.set_width(PaneFrame::MapNameValue.name(), w_name as f64);
        }
        apply_pane_writes(
            inst,
            &pane::top_row_writes(
                name.is_empty(),
                frame_width_ui(inst, PaneFrame::MaxPlayersIcon),
                w_name,
                if d.auth_icon.is_some() {
                    AUTH_STATUS_PRESENT
                } else {
                    pane::AUTH_STATUS_NO_ICON
                },
                frame_width_ui(inst, PaneFrame::AuthIcon),
                st.row_gap,
            ),
        );
    }

    // 占位小地图叠层：落 `MinimapImage` 帧矩形。
    let Some(tex) = display.and_then(|d| d.minimap_source.placeholder_tex()) else {
        return Vec::new();
    };
    let rects = inst.rects(root_rect, ui_scale, &WidgetRenderOverlay::default());
    let Some(dst_px) = inst.rect_of(&rects, PaneFrame::MinimapImage.name()) else {
        return Vec::new();
    };
    vec![MapInfoIconOverlay { dst_px, tex }]
}

/// 刷新期入口：求宿主容器矩形 → [`sync_map_info_pane`]。容器不可解（宿主面板隐藏／不在屏）
/// 时不同步、返回空叠层（子屏此时也不合成）。
#[allow(clippy::too_many_arguments)]
pub(in crate::menuflow) fn sync_for_screen(
    subs: &mut LanSubScreens,
    arena: &FrameArena,
    tree: &FrameTree,
    root: FrameId,
    host: LayoutRect,
    screen: u8,
    display: Option<&MapInfoDisplay>,
    resolve_key: &dyn Fn(&str) -> String,
) -> Vec<MapInfoIconOverlay> {
    let Some(c) = subs
        .get(MAP_INFO_PANE)
        .and_then(|inst| inst.container_px(arena, tree, root, host, ui_scale_of(&host)))
    else {
        return Vec::new();
    };
    let measurer = subs.text_measurer.map(|h| h.0);
    let Some(inst) = subs.get_mut(MAP_INFO_PANE) else {
        return Vec::new();
    };
    let st = MapInfoPaneLayout::for_screen(screen);
    sync_map_info_pane_with(
        inst,
        &st,
        SubScreenInstance::root_rect(c, host),
        ui_scale_of(&host),
        display,
        resolve_key,
        measurer,
    )
}

/// 子屏走查叠层：自适应文本＋地图信息叠层（小地图占位等，容器相对像素系）；
/// `measurer`＝文本真测回调（`None`＝内置估测）。
pub(in crate::menuflow) fn overlay_with_icons<'a>(
    icons: &[MapInfoIconOverlay],
    measurer: Option<&'a TextSizeFn<'a>>,
) -> WidgetRenderOverlay<'a> {
    let mut ov = WidgetRenderOverlay::adaptive(measurer);
    ov.map_info_icons = icons.to_vec();
    ov
}
