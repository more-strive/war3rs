//! TeamSetup/PlayerSlot·势力排布计算/权限上下文/观战旗（`menuflow::lan::teamsetup_ui::layout`，
//! 2026-12-11 自 `teamsetup_ui.rs` 外移；E-0321 增补 Q2/E-0273 消费面；E-0287 增补 L/P
//! 标题帧样式模型与文本三支消费面〔TEAMHDR-W R430〕）。

use super::*;

use crate::glue::teamsetup::{
    TEAMSETUP_HEADER_COLOR_ARGB, TEAMSETUP_HEADER_DISABLED_ARGB,
    TEAMSETUP_HEADER_FLAG_HIGHLIGHT_ON_MOUSEOVER, TEAMSETUP_HEADER_FONT_HEIGHT_UI,
    TEAMSETUP_HEADER_HEIGHT_PAD_UI, TEAMSETUP_HEADER_HIGHLIGHT_ARGB, TEAMSETUP_HEADER_JUSTV,
    TEAMSETUP_HEADER_SHADOW_ARGB, TEAMSETUP_HEADER_SHADOW_OFFSET_UI,
};

/// 势力标题帧样式模型（`FUN_6f2998f0` 建帧后样式段逐站终值；E-0287 增补 L 事实㊿
/// 20 直调站表＋增补 P 定谳①–⑤；常量单源 [`crate::glue::teamsetup`]）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TeamHeaderStyle {
    /// 主色（`0xfffed312` 金；站 0x6f299bcb `FUN_6f0aa210` → `rt+0x1f4`）。
    pub color_argb: u32,
    /// 悬停高亮色（`0xffffffff` 白；站 0x6f299be3 `FUN_6f0aa280` → `rt+0x1f8`）。
    pub highlight_argb: u32,
    /// 禁用色（`0xff666666`；站 0x6f299bfb `FUN_6f0aa240` → `rt+0x1fc`＋旗标块 0x80）。
    pub disabled_argb: u32,
    /// 影色（`0xff000000` 黑；站 0x6f299c22 `FUN_6f0a9390` → `rt+0x200`）。
    pub shadow_argb: u32,
    /// 影偏 float 对（UI 域 `(+0.001, −0.001)`；`rt+0x210/+0x214`）。
    pub shadow_offset_ui: [f32; 2],
    /// JustV（`1`＝JUSTIFYMIDDLE；站 0x6f299bbc `FUN_6f0aa2b0` → `rt+0x21c`）。
    pub justify_v: u32,
    /// 字体旗块（`|= 0x200` HIGHLIGHTONMOUSEOVER `|= 0x8` FIXEDSIZE）。
    pub font_flags: u32,
    /// 字号（UI 域 `[FontHeights] ChatroomHeaders = 0.011`）。
    pub font_height_ui: f32,
    /// 标题高加项（UI 域 `0.003`；`SetHeight`＝字号＋本值＝0.014）。
    pub height_pad_ui: f32,
}

impl TeamHeaderStyle {
    /// 证据常量单源样式（标题帧建帧终值）。
    pub const E0287: Self = Self {
        color_argb: TEAMSETUP_HEADER_COLOR_ARGB,
        highlight_argb: TEAMSETUP_HEADER_HIGHLIGHT_ARGB,
        disabled_argb: TEAMSETUP_HEADER_DISABLED_ARGB,
        shadow_argb: TEAMSETUP_HEADER_SHADOW_ARGB,
        shadow_offset_ui: TEAMSETUP_HEADER_SHADOW_OFFSET_UI,
        justify_v: TEAMSETUP_HEADER_JUSTV,
        font_flags: crate::glue::teamsetup::TEAMSETUP_HEADER_FONT_FLAGS,
        font_height_ui: TEAMSETUP_HEADER_FONT_HEIGHT_UI,
        height_pad_ui: TEAMSETUP_HEADER_HEIGHT_PAD_UI,
    };

    /// 态门次序色挑支（slot66 真值表 E-0275 事实⑤／E-0224 槽66 增补；E-0287 增补 P
    /// 定谳②）：**禁用优先于高亮**——非激活 → `disabled_argb`；激活 ∧ 悬停 ∧ 旗标块
    /// 0x200（HIGHLIGHTONMOUSEOVER，标题帧建帧恒置）→ `highlight_argb`；否则主色。
    /// 域B bit1∧按下高亮支＝标题帧无按下语义不建模（任务记录 U-4）。
    pub const fn text_color(&self, hovered: bool, disabled: bool) -> u32 {
        if disabled {
            self.disabled_argb
        } else if hovered && (self.font_flags & TEAMSETUP_HEADER_FLAG_HIGHLIGHT_ON_MOUSEOVER) != 0 {
            self.highlight_argb
        } else {
            self.color_argb
        }
    }
}

/// 势力标题帧证据样式单源（composite 渲染与测试共同取用）。
pub const TEAMSETUP_HEADER_STYLE: TeamHeaderStyle = TeamHeaderStyle::E0287;

/// 势力标题文本三支（E-0287 增补 L 事实㊿ 站 0x6f299c83–cdb）：
/// `team == 0xc → COLON_OBSERVERS`；`team < 势力数 → forceTable[team] 串拷贝`（分支条件
/// ＝索引<势力数、**不过滤空名**——空势力名按串拷贝承载空串）；否则 `TEAM_FORMAT`
/// 格式 `snprintf(…, team+1)`（产品格式化函数 [`TeamSetupStrings::format_team_header`]）。
/// 势力数取值来源＝`force_names.len()`（w3i WEForceData 条目数；`force_count` 缺项支
/// 按空串承载＝串拷贝语义）。
pub fn teamsetup_header_title(
    team: u8,
    force_names: &[String],
    force_count: u8,
    strings: &TeamSetupStrings,
) -> String {
    if team == TEAM_OBSERVER_SENTINEL {
        strings.colon_observers.clone()
    } else if team < force_count {
        force_names.get(team as usize).cloned().unwrap_or_default()
    } else {
        strings.format_team_header(team as u32 + 1)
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
    // 标题高＝`ChatroomHeaders(0.011) + 0.003`（E-0287 增补 P 定谳⑤ 生效 0.014 UI 域）；
    // `max(12.0)` 像素下限＝既有产品护栏。该值既是标题矩形高也是 y 推进量（＝标题帧
    // `CTextFrame GetHeight` 显式高 0.014×scale，增补 L 事实㊿ 站 0x6f299cef）。
    let hdr_h =
        ((TEAMSETUP_HEADER_FONT_HEIGHT_UI + TEAMSETUP_HEADER_HEIGHT_PAD_UI) * ui_scale.y).max(12.0);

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
        // 势力数＝w3i WEForceData 条目数（E-0287 增补 L 事实㊿ 三支取值来源；meta 缺席＝
        // 标准布局不入本支，0 仅作哨兵）。
        let force_names = meta.map(|m| m.force_names.as_slice()).unwrap_or(&[]);
        let force_count = force_names.len().min(u8::MAX as usize) as u8;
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
            let title = teamsetup_header_title(team, force_names, force_count, strings);
            out.headers.push(HeaderLayout {
                rect_px: [ts_px[0], y, ts_px[2], y + hdr_h],
                text: title,
                team,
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
