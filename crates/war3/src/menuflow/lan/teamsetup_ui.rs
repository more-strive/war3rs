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
//! - 承接 5 组控件的鼠标点击弹出菜单（`NameMenu` 5 项、`RaceMenu` 5 项、`TeamButton`
//!   `TeamColorMenu` 队伍＋观战、`ColorButton` `TeamColorMenu` 12 队色、`HandicapMenu` 6 项；
//!   `FUN_6f29eac0` 上下翻向门）与悬停高亮，回写 `SlotRecord9B` 并产出 [`SlotMutation`]
//!   供房主/客机网络同步。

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
    slot_controls_visible, team_color_texture_path, SlotRecord9B, HANDICAP_MENU_LABELS,
    NAME_MENU_KEYS, RACE_MENU_KEYS, TEAMCOLOR_MENU_FALLBACK_WIDTH_UI, TEAMCOLOR_MENU_HEIGHT_PAD_UI,
    TEAMSETUP_HEADER_HEIGHT_PAD_UI, TEAMSETUP_ROW_HEIGHT_UI, TEAMSETUP_Y_START_CUSTOM_UI,
    TEAMSETUP_Y_START_STANDARD_UI, TEAM_OBSERVER_SENTINEL,
};
use crate::glue::w3gs::{
    CHAT_FLAG_COLOR_CHANGE, CHAT_FLAG_HANDICAP_CHANGE, CHAT_FLAG_RACE_CHANGE, CHAT_FLAG_TEAM_CHANGE,
};
use crate::mpq::chain::ArchiveChain;
use crate::render::frameui::{
    backdrop_background, layout_px_rects_with_widgets_xy, DrawList, DrawQuad, MarkupVAlign,
    RuntimeText, RuntimeTextMap, WidgetRenderOverlay, SLOT9_GUARD_VISIBLE_MASK,
};

use super::super::runtime::{load_cache_misses, FrameVisual};
use super::super::FontFace;
#[cfg(feature = "fontraster")]
use super::super::MENU_Y_SCALE;
use super::subscreen::{shift_draw_list, SubScreenInstance};

type TexturePayload = (u32, u32, Vec<u8>);

/// 弹出菜单背板/边框贴图（与 `StandardPopupMenuMenuTemplate` / `TeamColorMenuBackdrop` 同源）。
const POPUP_BG_TEX: &str = "UI\\Widgets\\Glues\\GlueScreen-Button1-BackdropBackground.blp";
const POPUP_EDGE_TEX: &str = "UI\\Widgets\\Glues\\GlueScreen-Button1-BorderedBackdropBorder.blp";

/// `ChatroomHeaders` 字号（UI 域；`UI\MiscUI.txt` 常规聊天室标题档）。
const CHATROOM_HEADER_FONT_HEIGHT_UI: f32 = 0.011;
/// 下拉菜单单行高度（UI 域）。
const POPUP_ITEM_HEIGHT_UI: f32 = 0.020;
/// 下拉菜单上下内边距（UI 域）。
const POPUP_PAD_UI: f32 = 0.006;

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
            race_items: [
                "Random".to_string(),
                "Human".to_string(),
                "Orc".to_string(),
                "Night Elf".to_string(),
                "Undead".to_string(),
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
        Self {
            template,
            strings: TeamSetupStrings::from_resolver(resolve),
            active_popup: None,
        }
    }

    /// 关闭当前展开的槽位弹出菜单。
    pub fn close_popup(&mut self) {
        self.active_popup = None;
    }
}

/// 按 `FUN_6f2998f0`（E-0321 增补 Q2）计算 `TeamSetupContainer` 内的全部势力标题与槽位行像素矩形。
pub fn compute_teamsetup_layout(
    ts_px: [f32; 4],
    ui_scale: f32,
    slots: &[SlotRecord9B],
    meta: Option<&MapLobbyMeta>,
    strings: &TeamSetupStrings,
) -> TeamSetupLayout {
    compute_teamsetup_layout_xy(ts_px, UiScale::uniform(ui_scale), slots, meta, strings)
}

/// 分轴定标版 [`compute_teamsetup_layout`]（行高/标题高/纵向起算偏移均走 `ui_scale.y`）。
pub fn compute_teamsetup_layout_xy(
    ts_px: [f32; 4],
    ui_scale: UiScale,
    slots: &[SlotRecord9B],
    meta: Option<&MapLobbyMeta>,
    strings: &TeamSetupStrings,
) -> TeamSetupLayout {
    let mut out = TeamSetupLayout::default();
    let is_custom = meta.is_some_and(|m| m.is_custom_forces);
    let row_h = (TEAMSETUP_ROW_HEIGHT_UI * ui_scale.y).max(16.0);
    let hdr_h =
        ((CHATROOM_HEADER_FONT_HEIGHT_UI + TEAMSETUP_HEADER_HEIGHT_PAD_UI) * ui_scale.y).max(12.0);

    if !is_custom {
        // 标准自由分组：y = -0.0025f 起逐槽向下堆叠（屏幕像素系 y 向下为正）。
        let mut y = ts_px[1] + (-TEAMSETUP_Y_START_STANDARD_UI) * ui_scale.y;
        for (idx, _) in slots.iter().enumerate() {
            if y + row_h > ts_px[3] + 2.0 {
                break;
            }
            out.rows.push(SlotRowLayout {
                slot_idx: idx,
                rect_px: [ts_px[0], y, ts_px[2], y + row_h],
            });
            y += row_h;
        }
    } else {
        // 自定义势力分组：team = 0..=12 分组，非空组前先放金色势力标题再放槽位行。
        let mut y = (ts_px[1] - TEAMSETUP_Y_START_CUSTOM_UI * ui_scale.y).max(ts_px[1]);
        let force_names = meta.map(|m| m.force_names.as_slice()).unwrap_or(&[]);
        for team in 0..=TEAM_OBSERVER_SENTINEL {
            let group: Vec<usize> = slots
                .iter()
                .enumerate()
                .filter_map(|(i, s)| (s.team == team).then_some(i))
                .collect();
            if group.is_empty() {
                continue;
            }
            if y + hdr_h > ts_px[3] + 2.0 {
                break;
            }
            let title = if team == TEAM_OBSERVER_SENTINEL {
                strings.colon_observers.clone()
            } else if let Some(fname) = force_names.get(team as usize).filter(|s| !s.is_empty()) {
                fname.clone()
            } else {
                strings.format_team_header(team as u32 + 1)
            };
            out.headers.push(HeaderLayout {
                rect_px: [ts_px[0], y, ts_px[2], y + hdr_h],
                text: title,
            });
            y += hdr_h;
            for idx in group {
                if y + row_h > ts_px[3] + 2.0 {
                    break;
                }
                out.rows.push(SlotRowLayout {
                    slot_idx: idx,
                    rect_px: [ts_px[0], y, ts_px[2], y + row_h],
                });
                y += row_h;
            }
        }
    }
    out
}

/// 构造单条槽位的权限上下文（`FUN_6f282960` 输入，E-0329 Q5）。
pub fn build_perm_ctx(
    slot_idx: usize,
    slot_count: usize,
    adv_flags: u32,
    meta: Option<&MapLobbyMeta>,
) -> SlotPermissionContext {
    let is_custom_forces = meta.is_some_and(|m| m.is_custom_forces);
    let slot_fixed_player = meta
        .and_then(|m| m.slot_fixed_player.get(slot_idx).copied())
        .unwrap_or(false);
    SlotPermissionContext {
        valid: true,
        slot_count,
        allow_edit: true,
        is_custom_forces,
        is_random_races: (adv_flags & 0x40000) != 0,
        slot_fixed_player,
    }
}

/// 观战者/裁判模式判定（`adv_flags` 来自 `FUN_6f2c1510` ObserversMenu 0/1/2；E-0321 Q1-E8）：
/// `0x30`=无观战、`0x20`=观战者、`0x400000`=裁判。返回 `(has_obs, is_referee)`。
pub fn observers_from_adv_flags(adv_flags: u32) -> (bool, bool) {
    if (adv_flags & 0x400000) != 0 {
        (true, true)
    } else if (adv_flags & 0x30) == 0x20 {
        (true, false)
    } else {
        (false, false)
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

    // 隐藏三个 POPUPMENU 自带的静态内嵌菜单子帧（展开时由步骤 3 置顶独立绘制）。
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

/// 屏 11 `TeamSetup` 槽位交互（鼠标按下）：先命中展开中的下拉菜单，否则命中槽位内 5 组控件。
#[allow(clippy::too_many_arguments)]
pub fn handle_teamsetup_press(
    ui: &mut TeamSetupUiState,
    slots: &mut [SlotRecord9B],
    ts_px: [f32; 4],
    host: LayoutRect,
    ui_scale: f32,
    is_host: bool,
    my_pid: u8,
    host_player: &str,
    player_names: &BTreeMap<u8, String>,
    adv_flags: u32,
    meta: Option<&MapLobbyMeta>,
    x: f32,
    y: f32,
) -> Option<(usize, SlotMutation)> {
    handle_teamsetup_press_xy(
        ui,
        slots,
        ts_px,
        host,
        UiScale::uniform(ui_scale),
        is_host,
        my_pid,
        host_player,
        player_names,
        adv_flags,
        meta,
        x,
        y,
    )
}

/// 分轴定标版 [`handle_teamsetup_press`]。
#[allow(clippy::too_many_arguments)]
pub fn handle_teamsetup_press_xy(
    ui: &mut TeamSetupUiState,
    slots: &mut [SlotRecord9B],
    ts_px: [f32; 4],
    host: LayoutRect,
    ui_scale: UiScale,
    is_host: bool,
    my_pid: u8,
    host_player: &str,
    player_names: &BTreeMap<u8, String>,
    adv_flags: u32,
    meta: Option<&MapLobbyMeta>,
    x: f32,
    y: f32,
) -> Option<(usize, SlotMutation)> {
    let host_h_px = (host.c[2] - host.c[0]).max(1.0);
    // 1. 已有展开的下拉菜单：优先消费点击（选一项或点外部关闭）。
    if let Some(popup) = ui.active_popup.take() {
        if point_in_rect(popup.menu_px, x, y) {
            if let Some(pick) = popup.item_pxs.iter().position(|r| point_in_rect(*r, x, y)) {
                let mut_res = apply_popup_selection(slots, &popup, pick, is_host, my_pid);
                return Some((popup.slot_idx, mut_res));
            }
            return Some((popup.slot_idx, SlotMutation::VisualOnly));
        }
        // 点外部仅关闭菜单（若落在容器内其他控件上不直接连开，避免误触发）
        if point_in_rect(ts_px, x, y) {
            return Some((popup.slot_idx, SlotMutation::VisualOnly));
        }
        return None;
    }

    if !point_in_rect(ts_px, x, y) {
        return None;
    }
    let template = ui.template.as_ref()?;
    let layout = compute_teamsetup_layout_xy(ts_px, ui_scale, slots, meta, &ui.strings);
    let hit_row = layout
        .rows
        .iter()
        .find(|r| point_in_rect(r.rect_px, x, y))?;
    let slot_idx = hit_row.slot_idx;
    let rec = slots.get(slot_idx)?;
    let prep = prepare_slot_row(
        template,
        slot_idx,
        rec,
        slots.len(),
        is_host,
        my_pid,
        host_player,
        player_names,
        adv_flags,
        meta,
        &ui.strings,
    );
    let row_rr = SubScreenInstance::root_rect(hit_row.rect_px, host);
    let mut ov = WidgetRenderOverlay::adaptive(None);
    ov.runtime_text = prep.runtime_text.clone();
    let rects =
        layout_px_rects_with_widgets_xy(&prep.arena, &prep.tree, prep.root, row_rr, ui_scale, &ov);

    // 5 组控件顺序检测：名称 / 种族 / 队伍 / 颜色 / 残障
    let controls: [(&str, PlayerSlotControl, SlotPopupKind, bool); 5] = [
        (
            "NameMenu",
            PlayerSlotControl::Name,
            SlotPopupKind::Name,
            true,
        ),
        (
            "RaceMenu",
            PlayerSlotControl::Race,
            SlotPopupKind::Race,
            prep.other_visible,
        ),
        (
            "TeamButton",
            PlayerSlotControl::Team,
            SlotPopupKind::Team,
            prep.other_visible,
        ),
        (
            "ColorButton",
            PlayerSlotControl::Color,
            SlotPopupKind::Color,
            prep.other_visible,
        ),
        (
            "HandicapMenu",
            PlayerSlotControl::Handicap,
            SlotPopupKind::Handicap,
            prep.other_visible,
        ),
    ];

    for (fname, ctrl, kind, vis) in controls {
        if !vis || (prep.enable_mask & ctrl.enable_bit()) == 0 {
            continue;
        }
        let Some(local_r) = rects.iter().find_map(|&(fid, r)| {
            (prep.arena.body(fid).fdf_name.as_deref() == Some(fname)).then_some(r)
        }) else {
            continue;
        };
        let btn_px = [
            local_r[0] + hit_row.rect_px[0],
            local_r[1] + hit_row.rect_px[1],
            local_r[2] + hit_row.rect_px[0],
            local_r[3] + hit_row.rect_px[1],
        ];
        if point_in_rect(btn_px, x, y) {
            ui.active_popup = Some(build_popup(
                slot_idx,
                kind,
                btn_px,
                ui_scale,
                host_h_px,
                slots.len(),
                adv_flags,
                meta,
                &ui.strings,
            ));
            return Some((slot_idx, SlotMutation::VisualOnly));
        }
    }

    Some((slot_idx, SlotMutation::VisualOnly))
}

/// 屏 11 鼠标移动：更新展开下拉菜单的悬停项（返回是否需要重绘）。
pub fn handle_teamsetup_hover(ui: &mut TeamSetupUiState, x: f32, y: f32) -> bool {
    let Some(popup) = ui.active_popup.as_mut() else {
        return false;
    };
    let next = if point_in_rect(popup.menu_px, x, y) {
        popup.item_pxs.iter().position(|r| point_in_rect(*r, x, y))
    } else {
        None
    };
    if popup.hover_idx != next {
        popup.hover_idx = next;
        true
    } else {
        false
    }
}

/// 按 `FUN_6f29eac0`（E-0321 增补 Q3）构造展开菜单几何与条目列表。
#[allow(clippy::too_many_arguments)]
fn build_popup(
    slot_idx: usize,
    kind: SlotPopupKind,
    btn_px: [f32; 4],
    ui_scale: UiScale,
    host_h_px: f32,
    slot_count: usize,
    adv_flags: u32,
    meta: Option<&MapLobbyMeta>,
    strings: &TeamSetupStrings,
) -> ActiveSlotPopup {
    let mut labels = Vec::new();
    let mut color_indices = Vec::new();
    let mut team_values = Vec::new();

    match kind {
        SlotPopupKind::Name => {
            labels.extend(strings.name_items.iter().cloned());
        }
        SlotPopupKind::Race => {
            labels.extend(strings.race_items.iter().cloned());
        }
        SlotPopupKind::Team => {
            let team_count = meta
                .map(|m| m.team_count)
                .unwrap_or_else(|| slot_count.clamp(2, 12) as u8)
                .clamp(1, 12);
            let (has_obs, is_referee) = observers_from_adv_flags(adv_flags);
            for t in 0..team_count {
                labels.push(format!("{} {}", strings.team, t as u32 + 1));
                team_values.push(t);
            }
            if has_obs {
                labels.push(if is_referee {
                    strings.referee.clone()
                } else {
                    strings.observer.clone()
                });
                team_values.push(TEAM_OBSERVER_SENTINEL);
            }
        }
        SlotPopupKind::Color => {
            for c in 0..12u8 {
                color_indices.push(c);
            }
        }
        SlotPopupKind::Handicap => {
            labels.extend(HANDICAP_MENU_LABELS.iter().map(|s| (*s).to_string()));
        }
    }

    let n = if kind == SlotPopupKind::Color {
        color_indices.len()
    } else {
        labels.len()
    };
    let item_h = (POPUP_ITEM_HEIGHT_UI * ui_scale.y).max(16.0);
    let pad_x = (POPUP_PAD_UI * ui_scale.x).max(4.0);
    let pad_y = (POPUP_PAD_UI * ui_scale.y).max(4.0);
    let extra_h = TEAMCOLOR_MENU_HEIGHT_PAD_UI * ui_scale.y;
    let menu_w = (btn_px[2] - btn_px[0]).max(TEAMCOLOR_MENU_FALLBACK_WIDTH_UI * ui_scale.x);
    let menu_h = pad_y * 2.0 + (n as f32) * item_h + extra_h;

    // `FUN_6f29eac0` 上下翻向门：按钮底沿下方容得下则向下展开，否则向上翻折。
    let y0 = if btn_px[3] + menu_h <= host_h_px {
        btn_px[3]
    } else {
        (btn_px[1] - menu_h).max(0.0)
    };
    let menu_px = [btn_px[0], y0, btn_px[0] + menu_w, y0 + menu_h];
    let mut item_pxs = Vec::with_capacity(n);
    for i in 0..n {
        let iy0 = y0 + pad_y + (i as f32) * item_h;
        item_pxs.push([menu_px[0] + pad_x, iy0, menu_px[2] - pad_x, iy0 + item_h]);
    }

    ActiveSlotPopup {
        slot_idx,
        kind,
        menu_px,
        item_pxs,
        labels,
        color_indices,
        team_values,
        hover_idx: None,
    }
}

/// 将用户选中的下拉菜单项写入 `slots[slot_idx]` 并返回同步动作。
fn apply_popup_selection(
    slots: &mut [SlotRecord9B],
    popup: &ActiveSlotPopup,
    pick: usize,
    is_host: bool,
    my_pid: u8,
) -> SlotMutation {
    let Some(rec) = slots.get_mut(popup.slot_idx) else {
        return SlotMutation::VisualOnly;
    };
    let is_local =
        rec.slot_status == 2 && rec.is_computer == 0 && rec.player_id == my_pid && my_pid != 0;

    match popup.kind {
        SlotPopupKind::Name => {
            if !is_host || is_local {
                return SlotMutation::VisualOnly;
            }
            let (status, is_comp, ai_diff) = name_menu_decode(pick as i32);
            rec.slot_status = status;
            rec.is_computer = is_comp;
            rec.ai_difficulty = ai_diff;
            rec.player_id = 0;
            rec.download_percent = 100;
            SlotMutation::HostChanged
        }
        SlotPopupKind::Race => {
            let selectable_bit = rec.race & 0x40;
            let new_race = (race_code_of_option(pick as u32) as u8) | selectable_bit;
            rec.race = new_race;
            if is_host {
                SlotMutation::HostChanged
            } else {
                SlotMutation::ClientRequest {
                    flag: CHAT_FLAG_RACE_CHANGE,
                    value: new_race,
                }
            }
        }
        SlotPopupKind::Team => {
            let Some(&new_team) = popup.team_values.get(pick) else {
                return SlotMutation::VisualOnly;
            };
            rec.team = new_team;
            if is_host {
                SlotMutation::HostChanged
            } else {
                SlotMutation::ClientRequest {
                    flag: CHAT_FLAG_TEAM_CHANGE,
                    value: new_team,
                }
            }
        }
        SlotPopupKind::Color => {
            let Some(&new_color) = popup.color_indices.get(pick) else {
                return SlotMutation::VisualOnly;
            };
            rec.color = new_color;
            if is_host {
                SlotMutation::HostChanged
            } else {
                SlotMutation::ClientRequest {
                    flag: CHAT_FLAG_COLOR_CHANGE,
                    value: new_color,
                }
            }
        }
        SlotPopupKind::Handicap => {
            let new_hp = handicap_of_option(pick as u32) as u8;
            rec.handicap = new_hp;
            if is_host {
                SlotMutation::HostChanged
            } else {
                SlotMutation::ClientRequest {
                    flag: CHAT_FLAG_HANDICAP_CHANGE,
                    value: new_hp,
                }
            }
        }
    }
}

/// 刷新期合成屏 11 `TeamSetup` 全部真实 `PlayerSlot` 行、自定义势力金色标题及置顶弹出菜单。
#[allow(clippy::too_many_arguments)]
pub(in crate::menuflow) fn composite_teamsetup(
    ui: &TeamSetupUiState,
    slots: &[SlotRecord9B],
    ts_px: [f32; 4],
    host: LayoutRect,
    is_host: bool,
    my_pid: u8,
    host_player: &str,
    player_names: &BTreeMap<u8, String>,
    adv_flags: u32,
    meta: Option<&MapLobbyMeta>,
    cache: &mut HashMap<String, TexturePayload>,
    chain: &mut ArchiveChain,
    gamedir: &Path,
    font: Option<&FontFace>,
    skin_resolver: Option<&dyn crate::audio::NameResolver>,
    frame: &mut FrameVisual,
) -> usize {
    let Some(template) = ui.template.as_ref() else {
        return 0;
    };
    let lookup = |key: &str| skin_resolver.and_then(|r| r.resolve(key));
    let skin_cb: Option<&dyn Fn(&str) -> Option<String>> = skin_resolver.map(|_| &lookup as _);
    let ui_scale = UiScale::from_host(&host);
    let layout = compute_teamsetup_layout_xy(ts_px, ui_scale, slots, meta, &ui.strings);

    // 1. 逐行渲染 PlayerSlot 真实 FDF 控件树（独立帧池，10 子帧、禁用态、队色 BLP、标题文本）
    let mut rendered_rows = 0usize;
    for row in &layout.rows {
        let Some(rec) = slots.get(row.slot_idx) else {
            continue;
        };
        let prep = prepare_slot_row(
            template,
            row.slot_idx,
            rec,
            slots.len(),
            is_host,
            my_pid,
            host_player,
            player_names,
            adv_flags,
            meta,
            &ui.strings,
        );
        let rr = SubScreenInstance::root_rect(row.rect_px, host);
        let mut widgets = WidgetRenderOverlay::adaptive(None);
        widgets.runtime_text = prep.runtime_text.clone();
        #[allow(unused_mut)]
        let mut list = crate::render::walk_screen_with_widgets_xy(
            &prep.arena,
            &prep.tree,
            prep.root,
            rr,
            ui_scale,
            |n| backdrop_background(n).map(str::to_owned),
            &prep.disabled,
            skin_cb,
            Some(&widgets),
        );
        shift_draw_list(&mut list, [row.rect_px[0], row.rect_px[1]]);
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
                &prep.arena,
                &prep.tree,
                prep.root,
                rr,
                ui_scale,
                MENU_Y_SCALE,
                &provider,
                None,
                None,
                &prep.disabled,
                Some(&prep.runtime_text),
            );
            for q in emit.quads.iter_mut() {
                q.dst[0] += row.rect_px[0];
                q.dst[1] += row.rect_px[1];
                q.dst[2] += row.rect_px[0];
                q.dst[3] += row.rect_px[1];
            }
            list.quads.extend(emit.quads);
            for (k, payload) in provider.page_payloads().into_iter().enumerate() {
                let key = format!("atlas://playerslot/r{}/page{k}", row.slot_idx);
                cache.insert(key.clone(), payload);
                list.textures.push(key);
                list.texture_flags
                    .push(crate::render::UI_TEXTURE_FLAGS_BASE);
            }
        }
        #[cfg(not(feature = "fontraster"))]
        let _ = font;
        frame.append(&list, cache);
        rendered_rows += 1;
    }

    // 2. 自定义势力金色标题（FUN_6f2998f0：0xfffed312 + 阴影 (+0.001, -0.001) 黑）
    #[cfg(feature = "fontraster")]
    if !layout.headers.is_empty() {
        if let Some(f) = font {
            let mut list = DrawList::default();
            let mut provider =
                crate::render::AtlasGlyphProvider::new(f.cache, f.atlas, 0).with_font_file(f.file);
            if let Some(cjk) = f.cjk_cache {
                provider = provider.with_cjk_cache(cjk);
            }
            let face_view = provider.editbox_face_view();
            let hdr_px_h = crate::font::metrics::pixel_height_e0236(
                CHATROOM_HEADER_FONT_HEIGHT_UI * ui_scale.y,
                MENU_Y_SCALE,
            )
            .max(10) as f32;
            let gold = argb_to_rgba_f32(TEAMSETUP_HEADER_COLOR_ARGB);
            let sh_dx = (0.001 * ui_scale.x).max(1.0);
            let sh_dy = (0.001 * ui_scale.y).max(1.0);
            for hdr in &layout.headers {
                let w = (hdr.rect_px[2] - hdr.rect_px[0]).max(1.0);
                let sh_rect = [
                    hdr.rect_px[0] + sh_dx,
                    hdr.rect_px[1] + sh_dy,
                    hdr.rect_px[2] + sh_dx,
                    hdr.rect_px[3] + sh_dy,
                ];
                list.quads
                    .extend(crate::render::frameui::text_markup_quads_e0224_anchored(
                        &hdr.text,
                        hdr_px_h as u16,
                        0,
                        crate::font::MarkupAlign::Left,
                        MarkupVAlign::Middle,
                        w,
                        [0.0, 0.0, 0.0, 1.0],
                        sh_rect,
                        hdr_px_h,
                        MENU_Y_SCALE,
                        0.0,
                        &face_view,
                    ));
                list.quads
                    .extend(crate::render::frameui::text_markup_quads_e0224_anchored(
                        &hdr.text,
                        hdr_px_h as u16,
                        0,
                        crate::font::MarkupAlign::Left,
                        MarkupVAlign::Middle,
                        w,
                        gold,
                        hdr.rect_px,
                        hdr_px_h,
                        MENU_Y_SCALE,
                        0.0,
                        &face_view,
                    ));
            }
            for (k, payload) in provider.page_payloads().into_iter().enumerate() {
                let key = format!("atlas://teamsetup/hdr/page{k}");
                cache.insert(key.clone(), payload);
                list.textures.push(key);
                list.texture_flags
                    .push(crate::render::UI_TEXTURE_FLAGS_BASE);
            }
            frame.append(&list, cache);
        }
    }

    // 3. 置顶展开的下拉菜单（背板＋边框＋悬停高亮＋项文本或 12 队色色块）
    if let Some(popup) = ui.active_popup.as_ref() {
        let mut list = DrawList::default();
        // 背景平铺＋边框（与 Options 展开菜单同形）
        let bg_idx = push_tex(&mut list, POPUP_BG_TEX);
        let edge_idx = push_tex(&mut list, POPUP_EDGE_TEX);
        let solid_idx = push_tex(&mut list, crate::render::frameui::SOLID_WHITE_TEX_KEY);
        let m = popup.menu_px;
        list.quads.push(DrawQuad {
            dst: m,
            uv: [0.0, 0.0, 1.0, 1.0],
            uv_corners: None,
            texture: bg_idx,
            color: [1.0, 1.0, 1.0, 0.96],
            frame_alpha: 1.0,
            z: None,
        });
        let cx_px = (0.012 * ui_scale.x).clamp(6.0, 24.0);
        let cy_px = (0.012 * ui_scale.y).clamp(6.0, 24.0);
        push_simple_border_xy(&mut list, m, cx_px, cy_px, edge_idx);

        if popup.kind == SlotPopupKind::Color {
            for (idx, (&c, &ir)) in popup
                .color_indices
                .iter()
                .zip(popup.item_pxs.iter())
                .enumerate()
            {
                let hovered = popup.hover_idx == Some(idx);
                if hovered {
                    list.quads.push(DrawQuad {
                        dst: ir,
                        uv: [0.0, 0.0, 1.0, 1.0],
                        uv_corners: None,
                        texture: solid_idx,
                        color: [0.25, 0.45, 0.95, 0.55],
                        frame_alpha: 1.0,
                        z: None,
                    });
                }
                let swatch_tex = push_tex(&mut list, &team_color_texture_path(c));
                let inset = 2.0;
                list.quads.push(DrawQuad {
                    dst: [ir[0] + inset, ir[1] + inset, ir[2] - inset, ir[3] - inset],
                    uv: [0.0, 0.0, 1.0, 1.0],
                    uv_corners: None,
                    texture: swatch_tex,
                    color: [1.0; 4],
                    frame_alpha: 1.0,
                    z: None,
                });
            }
        } else {
            for (idx, &ir) in popup.item_pxs.iter().enumerate() {
                if popup.hover_idx == Some(idx) {
                    list.quads.push(DrawQuad {
                        dst: ir,
                        uv: [0.0, 0.0, 1.0, 1.0],
                        uv_corners: None,
                        texture: solid_idx,
                        color: [0.15, 0.25, 0.70, 0.65],
                        frame_alpha: 1.0,
                        z: None,
                    });
                }
            }
        }
        load_cache_misses(cache, &list.textures, chain, gamedir);

        #[cfg(feature = "fontraster")]
        if popup.kind != SlotPopupKind::Color {
            if let Some(f) = font {
                let page_base = list.textures.len() as u32;
                let mut provider =
                    crate::render::AtlasGlyphProvider::new(f.cache, f.atlas, page_base)
                        .with_font_file(f.file);
                if let Some(cjk) = f.cjk_cache {
                    provider = provider.with_cjk_cache(cjk);
                }
                let face_view = provider.editbox_face_view();
                let item_px_h =
                    crate::font::metrics::pixel_height_e0236(0.011 * ui_scale.y, MENU_Y_SCALE)
                        .max(10) as f32;
                for (idx, (label, &ir)) in
                    popup.labels.iter().zip(popup.item_pxs.iter()).enumerate()
                {
                    let hovered = popup.hover_idx == Some(idx);
                    let col = if hovered {
                        [1.0, 1.0, 1.0, 1.0]
                    } else {
                        argb_to_rgba_f32(TEAMSETUP_HEADER_COLOR_ARGB)
                    };
                    let txt_r = [ir[0] + 4.0, ir[1], ir[2] - 4.0, ir[3]];
                    let w = (txt_r[2] - txt_r[0]).max(1.0);
                    list.quads
                        .extend(crate::render::frameui::text_markup_quads_e0224_anchored(
                            label,
                            item_px_h as u16,
                            0,
                            crate::font::MarkupAlign::Left,
                            MarkupVAlign::Middle,
                            w,
                            col,
                            txt_r,
                            item_px_h,
                            MENU_Y_SCALE,
                            0.0,
                            &face_view,
                        ));
                }
                for (k, payload) in provider.page_payloads().into_iter().enumerate() {
                    let key = format!("atlas://teamsetup/popup/page{k}");
                    cache.insert(key.clone(), payload);
                    list.textures.push(key);
                    list.texture_flags
                        .push(crate::render::UI_TEXTURE_FLAGS_BASE);
                }
            }
        }
        frame.append(&list, cache);
    }

    rendered_rows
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

/// 8 切片标准 WC3 边框（与 `render/frameui/walk.rs` 的 8-slice 贴图分片一致：UL/UR/BL/BR/T/B/L/R；支持 X/Y 分轴角厚）。
fn push_simple_border_xy(list: &mut DrawList, r: [f32; 4], cx: f32, cy: f32, tex: u32) {
    let [x0, y0, x1, y1] = r;
    let cw = cx.min((x1 - x0) * 0.5);
    let ch = cy.min((y1 - y0) * 0.5);
    let slice = |dst: [f32; 4], col_i: usize| DrawQuad {
        dst,
        uv: [col_i as f32 / 8.0, 0.0, (col_i + 1) as f32 / 8.0, 1.0],
        uv_corners: None,
        texture: tex,
        color: [1.0; 4],
        frame_alpha: 1.0,
        z: None,
    };
    // 0:L, 1:R, 2:T, 3:B, 4:UL, 5:UR, 6:BL, 7:BR
    list.quads.push(slice([x0, y0 + ch, x0 + cw, y1 - ch], 0));
    list.quads.push(slice([x1 - cw, y0 + ch, x1, y1 - ch], 1));
    list.quads.push(slice([x0 + cw, y0, x1 - cw, y0 + ch], 2));
    list.quads.push(slice([x0 + cw, y1 - ch, x1 - cw, y1], 3));
    list.quads.push(slice([x0, y0, x0 + cw, y0 + ch], 4));
    list.quads.push(slice([x1 - cw, y0, x1, y0 + ch], 5));
    list.quads.push(slice([x0, y1 - ch, x0 + cw, y1], 6));
    list.quads.push(slice([x1 - cw, y1 - ch, x1, y1], 7));
}

fn point_in_rect(r: [f32; 4], x: f32, y: f32) -> bool {
    x >= r[0] && x <= r[2] && y >= r[1] && y <= r[3]
}
