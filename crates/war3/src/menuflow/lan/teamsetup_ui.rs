//! 屏 11 `GameChatroom` `CTeamSetup` / `CPlayerSlot` 真控件排布、绘制与交互
//! （`menuflow::lan::teamsetup_ui`，E-0277② / E-0321②＋增补 TEAMSETUP-EV / E-0329⑤ / E-0264③）。
//!
//! 职责边界：
//! - 持有编译期 `PlayerSlot` `FrameTree` 模板（`War3xLocal.mpq` `PlayerSlot.fdf`，含
//!   `DownloadValue`/`NameMenu`/`RaceMenu`/`TeamButton`/`ColorButton`/`HandicapMenu` 10 子帧）；
//! - 按 `FUN_6f2998f0`（E-0321 增补 Q2）在 `TeamSetupContainer` 内做双路排布：
//!   标准自由分组（`y = -0.0025` 起逐行堆叠）与自定义势力分组（`team = 0..=12` 分组＋
//!   金色 `0xfffed312` 势力标题）；
//! - 逐槽按 `FUN_6f29a690` / `FUN_6f29cfe0`（Q1 显隐矩阵）与 `FUN_6f282960`
//!   （`glue::slot_perm::player_slot_control_mask` 5 组权限矩阵）同步显隐、禁用态、文本与
//!   `ReplaceableTextures\TeamColor\TeamColor{:02}.blp` 队色贴图；
//! - 承接 5 组控件的鼠标点击弹出菜单，按原版**两族**分型（`PlayerSlot.fdf`）：
//!   - 内嵌 `CMenu` 三族（`NameMenu` 5 项、`RaceMenu` 5 项、`HandicapMenu` 6 项＝`POPUPMENU`
//!     的 `PopupMenuFrame` 子帧 `Frame "MENU" INHERITS WITHCHILDREN
//!     "StandardPopupMenuMenuTemplate"`）：几何＝`CMenu::Layout`（E-0315 事实④）、背板＝
//!     `ControlBackdrop` 绑定面（走查侧 `emit_backdrop` 单源）、项文字白／悬停模板高亮色、
//!     无高亮条（E-0334 事实④）；
//!   - `CTeamColorMenu` 族（`TeamButton` 队伍＋观战、`ColorButton` 12 队色＝懒建
//!     `TeamColorMenu` 控件，`FUN_6f29eac0` 上下翻向门）：几何＝槽55 浮点域（E-0287 事实②）、
//!     背板＝`TeamColorMenuBackdrop` 面；**条目绘制体（`CTeamColorData`）无在库证据＝工程承载
//!     沿留**；
//!   回写 `SlotRecord9B` 并产出 [`SlotMutation`] 供房主/客机网络同步。

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use crate::fdf::cframe::{def_node_from_tree, FrameArena, FrameId};
use crate::fdf::layout::{LayoutRect, UiScale};
use crate::fdf::tree::FrameTree;
#[cfg(feature = "fontraster")]
use crate::glue::mapinfo::argb_to_rgba_f32;
use crate::glue::mapinfo::MapLobbyMeta;
use crate::glue::slot_perm::{player_slot_control_mask, PlayerSlotControl, SlotPermissionContext};
#[cfg(feature = "fontraster")]
use crate::glue::teamsetup::TEAMSETUP_HEADER_COLOR_ARGB;
use crate::glue::teamsetup::{
    format_download_progress, format_team_label, handicap_menu_index, handicap_of_option,
    name_menu_decode, name_menu_encode, race_code_of_option, race_menu_index,
    slot_controls_visible, team_color_texture_path, teamcolor_menu_height_ui, SlotRecord9B,
    HANDICAP_MENU_LABELS, NAME_MENU_KEYS, RACE_MENU_KEYS, TEAMCOLOR_MENU_FALLBACK_WIDTH_UI,
    TEAMCOLOR_MENU_ITEM_GAP_UI, TEAMCOLOR_MENU_ITEM_HEIGHT_UI, TEAMCOLOR_MENU_PAD_208_UI,
    TEAMSETUP_ROW_HEIGHT_UI, TEAMSETUP_Y_START_CUSTOM_UI, TEAMSETUP_Y_START_STANDARD_UI,
    TEAM_OBSERVER_SENTINEL,
};
use crate::glue::w3gs::{
    CHAT_FLAG_COLOR_CHANGE, CHAT_FLAG_HANDICAP_CHANGE, CHAT_FLAG_RACE_CHANGE, CHAT_FLAG_TEAM_CHANGE,
};
use crate::glue::widgets::PopupMenuState;
use crate::mpq::chain::ArchiveChain;
use crate::render::frameui::{
    backdrop_background, layout_px_rects_with_widgets_xy, node_str_prop, popup_menu_frame_name,
    DrawList, DrawQuad, MarkupVAlign, OpenPopupOverlay, RuntimeText, RuntimeTextMap,
    WidgetRenderOverlay, SLOT9_GUARD_VISIBLE_MASK, SOLID_WHITE_TEX_KEY,
};

use super::super::runtime::{load_cache_misses, FrameVisual};
use super::super::FontFace;
#[cfg(feature = "fontraster")]
use super::super::MENU_Y_SCALE;
use super::subscreen::{shift_draw_list, SubScreenInstance};

// ── 子模块注记：TeamSetup/PlayerSlot 屏族面按职责分文件承载（2026-12-11 第三轮拆分班）——
// layout（势力排布计算/权限上下文/观战旗）、press（槽位点击/悬停）、popup（弹出菜单构造与选择应用）、
// composite（合成期全部真实 PlayerSlot 行）；类型/字符串/常量、单槽行备料与绘制小工具留根；
// 对外路径经再导出零变更（composite_teamsetup 保 pub(in crate::menuflow)） ──
mod composite;
mod layout;
mod popup;
mod press;
#[cfg(all(test, feature = "fontraster"))]
mod tests;

pub(in crate::menuflow) use composite::composite_teamsetup;
pub use layout::{
    build_perm_ctx, compute_teamsetup_layout, compute_teamsetup_layout_xy,
    observers_from_adv_flags, teamsetup_header_title, TeamHeaderStyle, TEAMSETUP_HEADER_STYLE,
};
pub use press::{
    handle_teamsetup_hover, handle_teamsetup_hover_xy, handle_teamsetup_press,
    handle_teamsetup_press_xy,
};
type TexturePayload = (u32, u32, Vec<u8>);

/// 内嵌 `CMenu` 三族的宿主 `CPopupMenu` 控件帧名（`PlayerSlot.fdf`；键＝`cmenu_styles`）。
pub const SLOT_CMENU_CONTROLS: [&str; 3] = ["NameMenu", "RaceMenu", "HandicapMenu"];
/// `TeamColorMenu` 控件模板帧名（`PlayerSlot.fdf` `Frame "CONTROL" "TeamColorMenu"`；队伍/颜色弹窗）。
pub const TEAMCOLOR_MENU_FRAME: &str = "TeamColorMenu";
/// `TeamColorMenu` 展开背板面帧名（`ControlBackdrop "TeamColorMenuBackdrop"` INHERITS
/// `StandardBorderedButtonBackdropTemplate`）。
pub const TEAMCOLOR_MENU_BACKDROP_FRAME: &str = "TeamColorMenuBackdrop";

/// `CTeamColorMenu` 族下拉条目横向内缩（UI 域）。**工程值＝UNPROVEN**：槽55 四内缩域中
/// `+0x204/+0x20c` 的消费站（是否即列表条目左右内缩）未取证——纵向几何已按证据换接
/// （[`teamcolor_menu_height_ui`]），本值只管横向、不随证据外推；4px 下限为工程可点选性
/// 护栏（非证据）。内嵌 `CMenu` 三族不消费本值（横向＝`MenuBorder` 证据值）。
const POPUP_PAD_X_UI: f32 = 0.006;

/// `TeamSetup` / `PlayerSlot` 本地化字符串表（装配期自 `GlobalStrings.fdf` 解析）。
#[derive(Debug, Clone)]
pub struct TeamSetupStrings {
    pub name_items: [String; 5],
    pub race_items: [String; 5],
    pub team: String,
    pub team_format: String,
    pub colon_observers: String,
    pub observer: String,
    pub referee: String,
    pub na: String,
    pub fp_unknown: String,
    pub fp_error: String,
    pub unknown: String,
}

impl Default for TeamSetupStrings {
    fn default() -> Self {
        Self {
            name_items: [
                "Open".to_string(),
                "Closed".to_string(),
                "Computer (Easy)".to_string(),
                "Computer (Normal)".to_string(),
                "Computer (Insane)".to_string(),
            ],
            // 序＝`RACE_MENU_KEYS`（`RacePopupMenuMenu` MenuItem 文件序）。
            race_items: [
                "Random".to_string(),
                "Human".to_string(),
                "Orc".to_string(),
                "Undead".to_string(),
                "Night Elf".to_string(),
            ],
            team: "Team".to_string(),
            team_format: "Team %u".to_string(),
            colon_observers: "Observers:".to_string(),
            observer: "Observer".to_string(),
            referee: "Referee".to_string(),
            na: "N/A".to_string(),
            fp_unknown: "?".to_string(),
            fp_error: "Err".to_string(),
            unknown: "Unknown".to_string(),
        }
    }
}

impl TeamSetupStrings {
    /// 装配期自 `GlobalStrings.fdf` 解析器填充（缺键回退英文默认，不为空）。
    pub fn from_resolver(resolve: &dyn Fn(&str) -> String) -> Self {
        let mut s = Self::default();
        let pick = |key: &str, fallback: &str| {
            let v = resolve(key);
            if v.is_empty() || v == key {
                fallback.to_string()
            } else {
                v
            }
        };
        for (i, &key) in NAME_MENU_KEYS.iter().enumerate() {
            s.name_items[i] = pick(key, &s.name_items[i]);
        }
        for (i, &key) in RACE_MENU_KEYS.iter().enumerate() {
            s.race_items[i] = pick(key, &s.race_items[i]);
        }
        s.team = pick("TEAM", &s.team);
        s.team_format = pick("TEAM_FORMAT", &s.team_format);
        s.colon_observers = pick("COLON_OBSERVERS", &s.colon_observers);
        s.observer = pick("OBSERVER", &s.observer);
        s.referee = pick("REFEREE", &s.referee);
        s.na = pick("NA", &s.na);
        s.fp_unknown = pick("FILEPROGRESS_UNKNOWN", &s.fp_unknown);
        s.fp_error = pick("FILEPROGRESS_ERROR", &s.fp_error);
        s.unknown = pick("UNKNOWN", &s.unknown);
        s
    }

    /// 格式化势力标题 `TEAM_FORMAT`（如 `"Team %u"` / `"队伍 %u"`）。
    pub fn format_team_header(&self, team_one_based: u32) -> String {
        let n = team_one_based.to_string();
        if self.team_format.contains("%u") {
            self.team_format.replacen("%u", &n, 1)
        } else if self.team_format.contains("%d") {
            self.team_format.replacen("%d", &n, 1)
        } else {
            format!("{} {n}", self.team)
        }
    }
}

/// 5 组槽位控件的弹出菜单种类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotPopupKind {
    Name,
    Race,
    Team,
    Color,
    Handicap,
}

impl SlotPopupKind {
    /// 是否内嵌 `CMenu` 族（`CPopupMenu`：名称/种族/残障——`StandardPopupMenuMenuTemplate`）。
    pub const fn is_cmenu(self) -> bool {
        matches!(
            self,
            SlotPopupKind::Name | SlotPopupKind::Race | SlotPopupKind::Handicap
        )
    }

    /// 宿主 `CPopupMenu` 控件帧名（仅 `CMenu` 族有定义；`CTeamColorMenu` 族返 `None`）。
    pub const fn cmenu_control(self) -> Option<&'static str> {
        match self {
            SlotPopupKind::Name => Some("NameMenu"),
            SlotPopupKind::Race => Some("RaceMenu"),
            SlotPopupKind::Handicap => Some("HandicapMenu"),
            _ => None,
        }
    }
}

/// 内嵌 `CMenu` 模板样式（装配期自 `PlayerSlot` 编译模板解析）。
#[derive(Debug, Clone)]
pub struct SlotCMenuStyle {
    /// `CMenu` 状态机（`glue::widgets::PopupMenuState`——`CMenu::Layout` 几何与高亮色单源；
    /// 展开时 `items` 换装为本次条目、`open_menu(钮宽)` 写 `min_width`）。
    pub menu: PopupMenuState,
    /// 展开背板面帧名（菜单节点 `ControlBackdrop`＝子 BACKDROP 帧名；`None`＝无背景面不画）。
    pub backdrop_frame: Option<String>,
}

impl SlotCMenuStyle {
    /// 自编译模板按宿主控件帧名解析：控件节点 `PopupMenuFrame` → 菜单节点 → 样式四站＋
    /// `ControlBackdrop`。任一环缺席返 `None`（结构化缺席，调用方不开工程回退菜单）。
    pub fn from_tree(tree: &FrameTree, control: &'static str) -> Option<Self> {
        let node = tree.named(control).next()?;
        let menu_node = tree.named(popup_menu_frame_name(node)?).next()?;
        let mut menu = PopupMenuState::default();
        menu.apply_menu_template_style(menu_node);
        Some(Self {
            menu,
            backdrop_frame: node_str_prop(menu_node, "ControlBackdrop").map(str::to_string),
        })
    }
}

/// 展开弹窗的**面分型**（原版两族，`PlayerSlot.fdf`）。
#[derive(Debug, Clone, PartialEq)]
pub enum PopupFace {
    /// 内嵌 `CMenu` 三族——证据面（几何/背板/项文字色全证据）。
    CMenu(PopupCMenuFace),
    /// `CTeamColorMenu` 族——背板证据面；条目绘制体（`CTeamColorData`）无在库证据＝工程承载。
    TeamColor(PopupTeamColorFace),
}

/// 内嵌 `CMenu` 展开面。
#[derive(Debug, Clone, PartialEq)]
pub struct PopupCMenuFace {
    /// 展开背板面帧名（菜单节点 `ControlBackdrop`；`None`＝无背景面不画）。
    pub backdrop_frame: Option<String>,
    /// 项文字悬停高亮色 ARGB（`MenuTextHighlightColor`→`+0x204`→项 `+0x1f8`；语料
    /// `0.99 0.827 0.0705 1.0`⇒`0xFFFCD211`）。
    pub highlight_argb: u32,
    /// 项字号（UI 域；`MenuFontHeight`，0＝父链模板 `MasterFont 0.011`）。
    pub item_font_height: f32,
}

/// `CTeamColorMenu` 展开面（背板＝`TeamColorMenuBackdrop`，`PlayerSlot.fdf`）。
#[derive(Debug, Clone, PartialEq)]
pub struct PopupTeamColorFace {
    pub backdrop_frame: Option<String>,
}

/// 屏 11 当前展开的槽位下拉菜单状态。
#[derive(Debug, Clone)]
pub struct ActiveSlotPopup {
    pub slot_idx: usize,
    pub kind: SlotPopupKind,
    pub menu_px: [f32; 4],
    pub item_pxs: Vec<[f32; 4]>,
    pub labels: Vec<String>,
    pub color_indices: Vec<u8>,
    pub team_values: Vec<u8>,
    pub hover_idx: Option<usize>,
    /// 面分型（[`PopupFace::CMenu`]＝几何与绘制走证据单源；[`PopupFace::TeamColor`]＝背板
    /// 走证据面、条目工程承载）。
    pub face: PopupFace,
}

/// 槽位交互产生的同步动作（交 `mouse.rs` / `runtime.rs` 通知 `lan_net`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotMutation {
    /// 房主直接修改槽位（需要 `lan_net.host_sync_slots` 广播 `0x09 SLOTINFO`）。
    HostChanged,
    /// 客机修改自己槽位（需要 `lan_net.client_request_slot_change(flag, value)`）。
    ClientRequest { flag: u8, value: u8 },
    /// 仅界面交互（展开/关闭菜单、改变选中行），无槽数据变更。
    VisualOnly,
}

/// `FUN_6f2998f0` 计算出的单条势力标题布局。
#[derive(Debug, Clone)]
pub struct HeaderLayout {
    pub rect_px: [f32; 4],
    pub text: String,
    /// 该标题的 team 值（布局外层 `team 0..=0xc`；势力标题＝队号、观察者标题＝0xc；
    /// E-0287 增补 M 事实 M4：条目下标＝team 值、观察者条目下标＝势力数）。
    pub team: u8,
}

/// `FUN_6f2998f0` 计算出的单条 `PlayerSlot` 行布局。
#[derive(Debug, Clone)]
pub struct SlotRowLayout {
    pub slot_idx: usize,
    pub rect_px: [f32; 4],
}

/// `CTeamSetup` 完整排布结果（标题列表＋槽位行列表）。
#[derive(Debug, Clone, Default)]
pub struct TeamSetupLayout {
    pub headers: Vec<HeaderLayout>,
    pub rows: Vec<SlotRowLayout>,
}

/// 屏 11 `TeamSetup` 真控件 UI 状态（持有 `PlayerSlot` 编译模板、本地化串与当前展开弹窗）。
#[derive(Debug, Default)]
pub struct TeamSetupUiState {
    /// 编译期 `PlayerSlot` `FrameTree` 模板（装配期自 `PlayerSlot.fdf` 编译；`None`＝无 FDF 单测回退）。
    pub template: Option<FrameTree>,
    /// 本地化串表（`GlobalStrings.fdf`）。
    pub strings: TeamSetupStrings,
    /// 当前展开的下拉菜单（`NameMenu`/`RaceMenu`/`TeamButton`/`ColorButton`/`HandicapMenu`）。
    pub active_popup: Option<ActiveSlotPopup>,
    /// 内嵌 `CMenu` 三族模板样式（键＝宿主控件帧名 [`SLOT_CMENU_CONTROLS`]；装配期自
    /// `template` 解析）。`PlayerSlot` 未编译时为空——`CMenu` 族弹窗不开（无证据几何）。
    pub cmenu_styles: HashMap<&'static str, SlotCMenuStyle>,
    /// `TeamColorMenu` 控件编译模板（队伍/颜色弹窗背板面宿主；`PlayerSlot.fdf`）。
    /// `None`＝模板编译缺席（结构化降级：队伍/颜色弹窗背板不画，条目照发）。
    pub teamcolor_menu: Option<FrameTree>,
    /// 当前鼠标悬停的势力标题 team 值（`None`＝无；E-0287 增补 P 定谳②：悬停标题→
    /// 高亮色 `0xffffffff`、离开→主色 `0xfffed312`；`handle_teamsetup_hover_xy` 维护，
    /// `composite_teamsetup` 渲染消费。弹窗展开时清空＝弹窗优先消费）。
    pub hovered_header: Option<u8>,
}

impl TeamSetupUiState {
    /// 装配期编译 `PlayerSlot` FDF 模板并解析本地化字符串表（`GlobalStrings.fdf`）。
    pub fn build(
        compiler: &crate::fdf::tree::TreeCompiler,
        dfa: &crate::fdf::dfa::Dfa,
        faces: &crate::fdf::value::ValueFaces,
        resolve: &dyn Fn(&str) -> String,
    ) -> Self {
        let template = match compiler.build("PlayerSlot", dfa, faces) {
            Ok(mut tree) => {
                // `PlayerSlot.fdf` 水平链：`DownloadValue`（仅申 Width=0.0225、未申 Height）→
                // `NameMenu` → `RaceMenu` → `TeamButton` → `ColorButton` → `HandicapMenu`。
                // 当 `DownloadValue` 隐藏或无自适应文本高时补齐行高 `0.025`，保证整条水平锚链可解。
                let dl_id = tree.named("DownloadValue").next().map(|n| n.id);
                if let Some(dl_id) = dl_id {
                    if let Some(dl_node) = tree.node_mut(dl_id) {
                        if dl_node.layout.height.is_none() {
                            dl_node.layout.height = Some(TEAMSETUP_ROW_HEIGHT_UI as f64);
                        }
                    }
                }
                Some(tree)
            }
            Err(e) => {
                println!(
                    "LAN-PLAYERSLOT-BUILD-MISS detail={e:?} (E-0321 增补 TEAMSETUP-EV 结构化降级)"
                );
                None
            }
        };
        let mut cmenu_styles = HashMap::new();
        if let Some(tree) = template.as_ref() {
            for control in SLOT_CMENU_CONTROLS {
                if let Some(style) = SlotCMenuStyle::from_tree(tree, control) {
                    cmenu_styles.insert(control, style);
                }
            }
        }
        let teamcolor_menu = match compiler.build(TEAMCOLOR_MENU_FRAME, dfa, faces) {
            Ok(tree) => Some(tree),
            Err(e) => {
                println!("LAN-TEAMCOLORMENU-BUILD-MISS detail={e:?} (结构化降级：弹窗背板缺席)");
                None
            }
        };
        Self {
            template,
            strings: TeamSetupStrings::from_resolver(resolve),
            active_popup: None,
            cmenu_styles,
            teamcolor_menu,
            hovered_header: None,
        }
    }

    /// 关闭当前展开的槽位弹出菜单。
    pub fn close_popup(&mut self) {
        self.active_popup = None;
    }
}
/// 单行 `PlayerSlot` 实例化产物：独立帧树/帧池＋禁用集＋运行期文本覆写表＋权限位掩码。
struct PreparedSlotRow {
    tree: FrameTree,
    arena: FrameArena,
    root: FrameId,
    disabled: Vec<FrameId>,
    runtime_text: RuntimeTextMap,
    enable_mask: u32,
    other_visible: bool,
}

/// 查找某控件帧子树内首个用于显示标题的 `TEXT` 帧（规避 3 个 `POPUPMENU` 共享同名
/// `PlayerSlotPopupMenuTitle` 子帧的全局名字冲突）。
fn find_descendant_text_frame(
    arena: &FrameArena,
    _tree: &FrameTree,
    ancestor: FrameId,
) -> Option<FrameId> {
    let mut stack = vec![ancestor];
    while let Some(fid) = stack.pop() {
        if arena.body(fid).fdf_kind.as_deref() == Some("TEXT") {
            return Some(fid);
        }
        // 逆序压栈以保持 DFS 正序
        for c in arena.children(fid).into_iter().rev() {
            stack.push(c);
        }
    }
    None
}

fn set_frame_visible(arena: &mut FrameArena, fid: FrameId, visible: bool) {
    let body = arena.body_mut(fid);
    if visible {
        body.flags_c &= !SLOT9_GUARD_VISIBLE_MASK;
    } else {
        body.flags_c |= SLOT9_GUARD_VISIBLE_MASK;
    }
}

fn set_node_backdrop_bg(tree: &mut FrameTree, arena: &FrameArena, fid: FrameId, path: &str) {
    let Some(name) = arena.body(fid).fdf_name.as_deref() else {
        return;
    };
    let Some(nid) = tree.named(name).next().map(|n| n.id) else {
        return;
    };
    if let Some(node) = tree.node_mut(nid) {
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
}

/// 按 `FUN_6f29a690` / `FUN_6f29cfe0` / `FUN_6f282960` 装配单行 `PlayerSlot` 实例。
#[allow(clippy::too_many_arguments)]
fn prepare_slot_row(
    template: &FrameTree,
    slot_idx: usize,
    rec: &SlotRecord9B,
    slot_count: usize,
    is_host: bool,
    my_pid: u8,
    host_player: &str,
    player_names: &BTreeMap<u8, String>,
    adv_flags: u32,
    meta: Option<&MapLobbyMeta>,
    strings: &TeamSetupStrings,
) -> PreparedSlotRow {
    let mut tree = template.clone();
    let root_def = def_node_from_tree(&tree, tree.root());
    let mut arena = FrameArena::new();
    let root = arena.build_from_defs(&root_def);

    let is_local =
        rec.slot_status == 2 && rec.is_computer == 0 && rec.player_id == my_pid && my_pid != 0;
    let ctx = build_perm_ctx(slot_idx, slot_count, adv_flags, meta);
    let enable_mask = player_slot_control_mask(true, &ctx, slot_idx, rec, is_host, is_local);

    let name_idx = name_menu_encode(rec.slot_status, rec.is_computer, rec.ai_difficulty);
    let show_all = ctx.is_custom_forces || !ctx.allow_edit;
    let (dl_visible, other_visible) = slot_controls_visible(show_all, name_idx);
    let is_obs = rec.team == TEAM_OBSERVER_SENTINEL;
    let (_, is_referee) = observers_from_adv_flags(adv_flags);

    let mut disabled = Vec::new();
    let mut runtime_text = RuntimeTextMap::new();

    // 隐藏三个 POPUPMENU 自带的静态内嵌菜单子帧（展开时由 `composite` 步骤 3 置顶独立发射：
    // 背板走 `emit_open_popup_overlay_after_text_xy`、项文字走 `popup_item_text_quads_xy`）。
    for menu_name in [
        "NamePopupMenuMenu",
        "RacePopupMenuMenu",
        "HandicapPopupMenuMenu",
    ] {
        if let Some(mfid) = arena.find_child(menu_name) {
            set_frame_visible(&mut arena, mfid, false);
        }
    }

    // 1. DownloadValue（仅人类行可见，FUN_6f29c5d0）
    if let Some(dl_fid) = arena.find_child("DownloadValue") {
        set_frame_visible(&mut arena, dl_fid, dl_visible);
        if dl_visible {
            let dl_raw = format_download_progress(rec.download_percent);
            let dl_text = match dl_raw.as_str() {
                "FILEPROGRESS_UNKNOWN" => strings.fp_unknown.clone(),
                "FILEPROGRESS_ERROR" => strings.fp_error.clone(),
                _ => dl_raw,
            };
            runtime_text.insert(
                dl_fid,
                RuntimeText {
                    text: dl_text,
                    valign: Some(MarkupVAlign::Middle),
                },
            );
        }
    }

    // 2. NameMenu（玩家名或 5 项槽态；bit 0x01 控制使能）
    if let Some(nm_fid) = arena.find_child("NameMenu") {
        if (enable_mask & PlayerSlotControl::Name.enable_bit()) == 0 {
            disabled.push(nm_fid);
        }
        let nm_text = if name_idx == -1 {
            player_names
                .get(&rec.player_id)
                .cloned()
                .unwrap_or_else(|| {
                    if slot_idx == 0 && !host_player.is_empty() {
                        host_player.to_string()
                    } else if rec.player_id != 0 {
                        format!("Player {}", rec.player_id)
                    } else {
                        strings.unknown.clone()
                    }
                })
        } else {
            strings
                .name_items
                .get(name_idx as usize)
                .cloned()
                .unwrap_or_else(|| strings.name_items[0].clone())
        };
        if let Some(tfid) = find_descendant_text_frame(&arena, &tree, nm_fid) {
            runtime_text.insert(
                tfid,
                RuntimeText {
                    text: nm_text,
                    valign: Some(MarkupVAlign::Middle),
                },
            );
        }
    }

    // 3. RaceMenu（bit 0x02 控制使能；观战槽显示 OBSERVER/REFEREE）
    if let Some(rm_fid) = arena.find_child("RaceMenu") {
        set_frame_visible(&mut arena, rm_fid, other_visible);
        if (enable_mask & PlayerSlotControl::Race.enable_bit()) == 0 {
            disabled.push(rm_fid);
        }
        let race_text = if is_obs {
            if is_referee {
                strings.referee.clone()
            } else {
                strings.observer.clone()
            }
        } else {
            let ridx = race_menu_index(rec.race);
            strings
                .race_items
                .get(ridx)
                .cloned()
                .unwrap_or_else(|| strings.race_items[0].clone())
        };
        if let Some(tfid) = find_descendant_text_frame(&arena, &tree, rm_fid) {
            runtime_text.insert(
                tfid,
                RuntimeText {
                    text: race_text,
                    valign: Some(MarkupVAlign::Middle),
                },
            );
        }
    }

    // 4. TeamButton + TeamButtonTitle（bit 0x04 控制使能）
    if let Some(tb_fid) = arena.find_child("TeamButton") {
        set_frame_visible(&mut arena, tb_fid, other_visible);
        if (enable_mask & PlayerSlotControl::Team.enable_bit()) == 0 {
            disabled.push(tb_fid);
        }
    }
    if let Some(tt_fid) = arena.find_child("TeamButtonTitle") {
        let team_text = if is_obs {
            if is_referee {
                strings.referee.clone()
            } else {
                strings.observer.clone()
            }
        } else {
            format_team_label(rec.team, 12, &strings.team, is_referee)
                .unwrap_or_else(|| format!("{} {}", strings.team, rec.team as u32 + 1))
        };
        runtime_text.insert(
            tt_fid,
            RuntimeText {
                text: team_text,
                valign: Some(MarkupVAlign::Middle),
            },
        );
    }

    // 5. ColorButton + ColorButtonValue（bit 0x08 控制使能；队色 BLP 贴图 E-0264③）
    if let Some(cb_fid) = arena.find_child("ColorButton") {
        set_frame_visible(&mut arena, cb_fid, other_visible);
        if (enable_mask & PlayerSlotControl::Color.enable_bit()) == 0 {
            disabled.push(cb_fid);
        }
    }
    if let Some(cv_fid) = arena.find_child("ColorButtonValue") {
        set_frame_visible(&mut arena, cv_fid, other_visible && !is_obs);
        if !is_obs {
            let tex = team_color_texture_path(rec.color);
            set_node_backdrop_bg(&mut tree, &arena, cv_fid, &tex);
        }
    }

    // 6. HandicapMenu（bit 0x10 控制使能；观战槽显示 NA）
    if let Some(hm_fid) = arena.find_child("HandicapMenu") {
        set_frame_visible(&mut arena, hm_fid, other_visible);
        if (enable_mask & PlayerSlotControl::Handicap.enable_bit()) == 0 {
            disabled.push(hm_fid);
        }
        let h_text = if is_obs {
            strings.na.clone()
        } else {
            let hidx = handicap_menu_index(rec.handicap);
            HANDICAP_MENU_LABELS
                .get(hidx)
                .copied()
                .unwrap_or("100%")
                .to_string()
        };
        if let Some(tfid) = find_descendant_text_frame(&arena, &tree, hm_fid) {
            runtime_text.insert(
                tfid,
                RuntimeText {
                    text: h_text,
                    valign: Some(MarkupVAlign::Middle),
                },
            );
        }
    }

    PreparedSlotRow {
        tree,
        arena,
        root,
        disabled,
        runtime_text,
        enable_mask,
        other_visible,
    }
}

fn push_tex(list: &mut DrawList, path: &str) -> u32 {
    if let Some(pos) = list.textures.iter().position(|t| t == path) {
        return pos as u32;
    }
    let idx = list.textures.len() as u32;
    list.textures.push(path.to_string());
    list.texture_flags
        .push(crate::render::UI_TEXTURE_FLAGS_BASE);
    idx
}

fn point_in_rect(r: [f32; 4], x: f32, y: f32) -> bool {
    x >= r[0] && x <= r[2] && y >= r[1] && y <= r[3]
}
