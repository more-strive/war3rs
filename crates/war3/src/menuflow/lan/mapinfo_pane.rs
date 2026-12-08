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
//! - 顶行 `w_name`：原版取 `FUN_6f17fb90(字体, 文本)` 真字形串宽——2026-12-05（菜单台账第
//!   106 轮 ②）起 [`sync_map_info_pane_with`] 带测量器时取 `render::text_extent_of` 同源真测
//!   （子屏叠层同持该回调 ⇒ 与 `MapNameValue` 帧矩形同源）；无测量器（测试/无字体档）
//!   [`sync_map_info_pane`] 保持 `default_text_extent_ui` 估测读数；
//! - 归档内小地图真图（`MinimapPreviewSource::MapArchiveEntry`）解码沿留，本面只落占位图。
//!
//! **2026-12-07 S9ROWS-W 消费（菜单台账 R122）**：
//! - `MapDescValue` 折行/截断自 [`map_desc_display_text`] 承载接线（`FUN_6f2a23d0` 全式，
//!   E-0331 增补 S9ROWS-EV 闭未决 b）——A=`st.offset_180`、B=`MapDescValue` 帧
//!   FrameFont 字号（度量链出值承载）、C=`Layout` w1；回退支不折行（原版体首早退面）；
//!   折行体内环沿留（承载＝0x20 空格贪心＋`'\n'` 拼接），量宽经测量器（真测＝候选行
//!   scratch 节点测宽）/估测双路；
//! - 顶行认证状态＝显示快照 `auth_kind`（E-0317 增补 S9ROWS-EV Q5 选站分支；表外
//!   kind＝无图标面——`AUTH_STATUS_PRESENT` 硬编码退役，kind 缺省显式 Unknown=3 保持）。

//! **2026-12-08 R126 消费（菜单台账第 126 轮）**：
//! - 新增 [`sync_map_info_pane_with_minimap`]／[`MapInfoPaneSync`]：`MinimapImage` 贴图改由
//!   [`MinimapImageSource`] 承载——`Decoded` 支发射归档真图（`mapminimap://…` 身份键＋载荷入
//!   合成侧缓存）、`Placeholder` 支仍发占位 `Minimap-Unknown.blp`、`Cleared` 支零叠层。
//!   既有 [`sync_map_info_pane`]／[`sync_map_info_pane_with`] 签名与返回值不动（屏 8/11 仍走
//!   显示快照 `minimap_source` 占位面），本窗行为只落在屏 9。

use crate::fdf::cframe::{FrameArena, FrameId};
use crate::fdf::layout::{LayoutRect, UiScale};
use crate::fdf::tree::{FrameTree, TextValue};
use crate::glue::mapinfo::layout_e0331::{
    self as pane, MapInfoPaneLayout, PaneAnchor, PaneFrame, PaneWrite,
};
use crate::glue::mapinfo::{map_desc_display_text, MapInfoDisplay};
use crate::menuflow::minimap::MinimapImageSource;
use crate::render::frameui::{
    default_text_extent_ui, text_font_height_ui, MapInfoIconOverlay, MapMinimapOverlay, TextSizeFn,
    WidgetRenderOverlay,
};

use super::subscreen::{SubScreenInstance, MAP_INFO_PANE};
use super::LanSubScreens;

/// `MapInfoPane.fdf` `MinimapImage` 的 `Width/Height`（`Layout` 体内 `vt+0x18` 出参的静态承载——
/// 该值只进横排支的 `w2`；纵排门恒 1 的屏 5/8/9/11 不参与）。
pub const MINIMAP_EXTENT_UI: f32 = 0.13125;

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
/// `desc_override`＝`MapDescValue` 折行/截断后的显示文本（`FUN_6f2a23d0` 承载出参；
/// `None`＝按快照原文——回退支/A==0 面）。
fn write_value_texts(
    inst: &mut SubScreenInstance,
    display: Option<&MapInfoDisplay>,
    resolve_key: &dyn Fn(&str) -> String,
    mut desc_override: Option<String>,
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
    for (k, (frame, raw)) in frames.into_iter().zip(raw).enumerate() {
        let text = if k == 5 {
            // `MapDescValue` 折行面（先 resolve_key 后折行——承载口径：折行作用于
            // 展开后的显示串）；`None`＝回退支/A==0 原文（resolve_key 原路）。
            match desc_override.take() {
                Some(wrapped) => wrapped,
                None if raw.is_empty() => raw,
                None => resolve_key(&raw),
            }
        } else if raw.is_empty() {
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
    sync_pane_full(
        inst,
        st,
        root_rect,
        UiScale::uniform(ui_scale),
        display,
        resolve_key,
        None,
        None,
    )
    .icons
}

/// [`sync_map_info_pane`] 带文本真测回调形（`measurer`＝`render::text_extent_of` 同源回调；
/// `None`＝内置估测，与旧读数逐值相同）。
pub fn sync_map_info_pane_with(
    inst: &mut SubScreenInstance,
    st: &MapInfoPaneLayout,
    root_rect: LayoutRect,
    ui_scale: f32,
    display: Option<&MapInfoDisplay>,
    resolve_key: &dyn Fn(&str) -> String,
    measurer: Option<&TextSizeFn<'_>>,
) -> Vec<MapInfoIconOverlay> {
    sync_pane_full(
        inst,
        st,
        root_rect,
        UiScale::uniform(ui_scale),
        display,
        resolve_key,
        measurer,
        None,
    )
    .icons
}

/// 子屏同步产物：图标层（认证/玩家数/占位小地图）＋`MinimapImage` 已解码真图叠层
/// （E-0321③／E-0329④；2026-12-08 R126）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MapInfoPaneSync {
    pub icons: Vec<MapInfoIconOverlay>,
    pub minimap: Vec<MapMinimapOverlay>,
}

/// [`sync_map_info_pane_with`] 带 `MinimapImage` 装载体结果形（屏 9 真图面）。
///
/// `minimap = Some(Decoded)` → 发射归档真图叠层；`Some(Placeholder)` → 占位图；
/// `Some(Cleared)` → 零叠层；`None` ＝ 旧占位面（读显示快照 `minimap_source`，屏 8/11 沿用）。
#[allow(clippy::too_many_arguments)]
pub fn sync_map_info_pane_with_minimap(
    inst: &mut SubScreenInstance,
    st: &MapInfoPaneLayout,
    root_rect: LayoutRect,
    ui_scale: f32,
    display: Option<&MapInfoDisplay>,
    resolve_key: &dyn Fn(&str) -> String,
    measurer: Option<&TextSizeFn<'_>>,
    minimap: Option<&MinimapImageSource>,
) -> MapInfoPaneSync {
    sync_pane_full(
        inst,
        st,
        root_rect,
        UiScale::uniform(ui_scale),
        display,
        resolve_key,
        measurer,
        minimap,
    )
}

/// 分轴定标版 [`sync_map_info_pane_with_minimap`]。
#[allow(clippy::too_many_arguments)]
pub fn sync_map_info_pane_with_minimap_xy(
    inst: &mut SubScreenInstance,
    st: &MapInfoPaneLayout,
    root_rect: LayoutRect,
    ui_scale: UiScale,
    display: Option<&MapInfoDisplay>,
    resolve_key: &dyn Fn(&str) -> String,
    measurer: Option<&TextSizeFn<'_>>,
    minimap: Option<&MinimapImageSource>,
) -> MapInfoPaneSync {
    sync_pane_full(
        inst,
        st,
        root_rect,
        ui_scale,
        display,
        resolve_key,
        measurer,
        minimap,
    )
}

#[allow(clippy::too_many_arguments)]
fn sync_pane_full(
    inst: &mut SubScreenInstance,
    st: &MapInfoPaneLayout,
    root_rect: LayoutRect,
    ui_scale: UiScale,
    display: Option<&MapInfoDisplay>,
    resolve_key: &dyn Fn(&str) -> String,
    measurer: Option<&TextSizeFn<'_>>,
    minimap: Option<&MinimapImageSource>,
) -> MapInfoPaneSync {
    debug_assert_eq!(inst.frame_def(), MAP_INFO_PANE);
    let pane_width_ui = (root_rect.c[3] - root_rect.c[1]) / ui_scale.x;
    apply_pane_writes(
        inst,
        &pane::layout_writes(st, true, pane_width_ui, MINIMAP_EXTENT_UI),
    );

    // `MapDescValue` 折行/截断（`FUN_6f2a23d0` 承载，E-0331 增补 S9ROWS-EV 闭未决 b；
    // 2026-12-07 S9ROWS-W）：回退支不折行（原版体首早退面）；A=`st.offset_180`
    // （屏 5=0.0625/屏 9=0.10625/他屏 0=原样支）、B=`MapDescValue` 帧 FrameFont 字号
    // （度量链出值承载）、C=`Layout` w1（纵排=pane 宽/横排=w2）。
    let desc_override = display
        .filter(|d| !d.is_fallback && st.offset_180 > 0.0)
        .map(|d| {
            let node = inst
                .node(PaneFrame::MapDescValue.name())
                .and_then(|n| inst.tree.node(n))
                .cloned()
                .expect("MapDescValue 节点在树");
            let measure = |s: &str| -> f32 {
                let mut scratch = node.clone();
                scratch.text = Some(TextValue {
                    source: String::new(),
                    value: s.to_string(),
                });
                match measurer {
                    Some(m) => m(&scratch)[0].unwrap_or(0.0),
                    None => default_text_extent_ui(&scratch, None)[0].unwrap_or(0.0),
                }
            };
            let b_row_h = text_font_height_ui(&node);
            let c_line_w = if st.vertical {
                pane_width_ui
            } else {
                pane_width_ui - MINIMAP_EXTENT_UI - pane::WIDTH_TRIM_HORIZONTAL
            };
            let resolved = if d.map_desc.is_empty() {
                String::new()
            } else {
                resolve_key(&d.map_desc)
            };
            map_desc_display_text(&resolved, st.offset_180, b_row_h, c_line_w, &measure)
        });
    write_value_texts(inst, display, resolve_key, desc_override);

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
    // 认证状态＝快照 `auth_kind`（E-0317 增补 S9ROWS-EV Q5 选站分支；表内 kind 直传，
    // 表外/kind==2＝无图标面 `AUTH_STATUS_NO_ICON`——kind 值源沿留，缺省显式 Unknown=3）。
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
        let auth_status = if d.auth_icon.is_some() {
            d.auth_kind
        } else {
            pane::AUTH_STATUS_NO_ICON
        };
        apply_pane_writes(
            inst,
            &pane::top_row_writes(
                name.is_empty(),
                frame_width_ui(inst, PaneFrame::MaxPlayersIcon),
                w_name,
                auth_status,
                frame_width_ui(inst, PaneFrame::AuthIcon),
                st.row_gap,
            ),
        );
    }

    // 小地图叠层（`MinimapImage` 帧矩形）：
    // - `minimap = Some(…)` ＝屏 9 装载体结果（E-0321③/E-0329④，2026-12-08 R126）：
    //   `Decoded` 发归档真图（身份键＋载荷另路入缓存）、`Placeholder` 发占位、`Cleared` 零叠层；
    // - `minimap = None` ＝旧占位面（读显示快照 `minimap_source`；屏 8/11 沿用，零行为变化）。
    let placeholder: Option<&'static str> = match minimap {
        Some(MinimapImageSource::Decoded(_)) | Some(MinimapImageSource::Cleared) => None,
        Some(MinimapImageSource::Placeholder(tex)) => Some(*tex),
        None => display.and_then(|d| d.minimap_source.placeholder_tex()),
    };
    let decoded = minimap.and_then(|m| m.decoded());
    if placeholder.is_none() && decoded.is_none() {
        return MapInfoPaneSync::default();
    }
    let rects = inst.rects_xy(root_rect, ui_scale, &WidgetRenderOverlay::default());
    let Some(dst_px) = inst.rect_of(&rects, PaneFrame::MinimapImage.name()) else {
        return MapInfoPaneSync::default();
    };
    match decoded {
        Some(bmp) => MapInfoPaneSync {
            minimap: vec![MapMinimapOverlay {
                dst_px,
                tex_key: bmp.texture_key(),
                width: bmp.width,
                height: bmp.height,
                payload: bmp.payload.clone(),
            }],
            ..Default::default()
        },
        None => MapInfoPaneSync {
            icons: vec![MapInfoIconOverlay {
                dst_px,
                tex: placeholder.expect("占位贴图路径（上面已排除双空）"),
            }],
            ..Default::default()
        },
    }
}

/// 刷新期入口：求宿主容器矩形 → [`sync_map_info_pane_with_minimap_xy`]。容器不可解（宿主面板隐藏／不在屏）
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
    minimap: Option<&MinimapImageSource>,
) -> MapInfoPaneSync {
    let ui_scale = UiScale::from_host(&host);
    let Some(c) = subs
        .get(MAP_INFO_PANE)
        .and_then(|inst| inst.container_px_xy(arena, tree, root, host, ui_scale))
    else {
        return MapInfoPaneSync::default();
    };
    let measurer = subs.text_measurer.map(|h| h.0);
    let Some(inst) = subs.get_mut(MAP_INFO_PANE) else {
        return MapInfoPaneSync::default();
    };
    let st = MapInfoPaneLayout::for_screen(screen);
    sync_map_info_pane_with_minimap_xy(
        inst,
        &st,
        SubScreenInstance::root_rect(c, host),
        ui_scale,
        display,
        resolve_key,
        measurer,
        minimap,
    )
}

/// 子屏走查叠层：自适应文本＋地图信息叠层（占位图标＋屏 9 归档真图，容器相对像素系）；
/// `measurer`＝文本真测回调（`None`＝内置估测）。
pub(in crate::menuflow) fn overlay_with_icons<'a>(
    sync: &MapInfoPaneSync,
    measurer: Option<&'a TextSizeFn<'a>>,
) -> WidgetRenderOverlay<'a> {
    let mut ov = WidgetRenderOverlay::adaptive(measurer);
    ov.map_info_icons = sync.icons.clone();
    ov.map_minimap = sync.minimap.clone();
    ov
}
