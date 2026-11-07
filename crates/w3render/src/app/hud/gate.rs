//! 技能格法力门（S6-W2 收口，第二百九十六刀；295 学技入口余量件）。
//!
//! 原版语义：法力不足 → 格子图标灰化（点得动但服务器必拒——客户端先
//! 给出「用不了」的视觉事实）。v1 灰化载体 = 格子背景变暗 + 值文本压暗
//! 一档（图标 BLP 变暗归美术供给链后续刀）。
//!
//! 数据源 [`ClientView::panel.mana_costs`]（槽序对齐 abilities，296 尾追
//! 字段）vs `entities[hero].mana`（134 刀下行）。

use bevy::prelude::*;

use super::HudSlot;
use super::Viewer;
use crate::input::HudKey;

/// 法力充足时的格子底色（hud.rs slot_value 同值——恢复态回到它）
pub(crate) const SLOT_BG_OK: Color = Color::srgba(0.08, 0.09, 0.11, 0.9);

/// 法力不足灰化底色（原版图标变暗观感的背景近似——色值假设档真机核对）
pub(crate) const SLOT_BG_NO_MANA: Color = Color::srgba(0.16, 0.16, 0.18, 0.9);

/// 门判据（纯函数）：`have < cost` = 不足。cost 0 = 免费技恒充足（296
/// 缺席语义）；面板缺席（None）恒充足（观战位不灰——没有可灰的格子）
pub(crate) fn mana_gate(cost: Option<i32>, have: u32) -> bool {
    match cost {
        None | Some(0) => true,
        Some(c) => u32::try_from(c).map_or(true, |c| have >= c),
    }
}

/// 逐帧刷新：panel.abilities 槽序耗魔 vs 自家英雄现值 → HudSlot 背景色。
/// 英雄未知（选人期无面板）全格恢复默认色——没有「不足」可判
pub(crate) fn refresh_mana_gate(
    viewer: NonSend<Viewer>,
    mut slots: Query<(&HudSlot, &mut BackgroundColor)>,
) {
    let costs: &[i32] = viewer
        .view
        .panel
        .as_ref()
        .map(|p| p.mana_costs.as_slice())
        .unwrap_or(&[]);
    let have = viewer
        .view
        .panel
        .as_ref()
        .and_then(|p| viewer.view.entities.get(&p.hero))
        .map(|e| e.mana);
    for (slot, mut bg) in slots.iter_mut() {
        let HudKey::Ability(i) = slot.0 else {
            continue; // 物品无耗魔语义
        };
        let cost = costs.get(usize::from(i)).copied();
        let ok = have.is_none_or(|m| mana_gate(cost, m));
        bg.0 = if ok { SLOT_BG_OK } else { SLOT_BG_NO_MANA };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 门判据边界：等额充足、差 1 灰、免费恒亮、无表恒亮、负值（坏数据）
    /// 恒亮不炸
    #[test]
    fn mana_gate_boundaries() {
        assert!(mana_gate(Some(100), 100), "等额=可施放");
        assert!(!mana_gate(Some(100), 99), "差 1=灰");
        assert!(mana_gate(Some(0), 0), "免费恒亮");
        assert!(mana_gate(None, 0), "无表恒亮");
        assert!(mana_gate(Some(-5), 0), "坏数据负耗魔不灰（免费语义）");
        assert_eq!(mana_gate(Some(i32::MAX), 0), false, "巨耗如实灰（不炸即可）");
    }
}
