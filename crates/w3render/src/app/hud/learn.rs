//! 学技「+」角标（S6-W2a）：命令卡技能格右上角的加号——原版学技 UI
//! 入口（Ctrl+QWER 是本项目增强保留件，不挡原版路径）。点亮口径 =
//! 学技余量 > 0 且该槽已有技能码（未学空格不亮——无从学起）；点击
//! 分流在 [`crate::app::input`]（badge 命中 → [`crate::input::learn_hud_key`]
//! 优先于格布防）。
//!
//! 与 cd.rs 同构：组件 + 逐帧刷新 + 纯函数可测；spawn 段在 hud.rs
//! slot_value 技能格（物品格无学习语义如实不挂）。

use bevy::prelude::*;

use super::Viewer;

/// 学技角标（技能格 i 的「+」；全局恰 4 个——spawn 段布线锁钉死）
#[derive(Component)]
pub(crate) struct LearnBadge(pub usize);

/// 点亮判据（纯函数）：学技余量 > 0 且槽位有技能码
pub(crate) fn learn_badge_visible(skill_points: i32, code: i32) -> bool {
    skill_points > 0 && code != 0
}

/// 逐帧刷新：panel 槽序 → 余量/码判定显隐。缺面板（观战/未到）全隐
pub(crate) fn refresh_learn_badges(
    viewer: NonSend<Viewer>,
    mut badges: Query<(&LearnBadge, &mut Visibility)>,
) {
    let panel = viewer.view.panel.as_ref();
    for (badge, mut vis) in &mut badges {
        let lit = panel
            .and_then(|p| {
                p.abilities
                    .get(badge.0)
                    .copied()
                    .map(|(code, _)| learn_badge_visible(p.skill_points, code))
            })
            .unwrap_or(false);
        *vis = if lit {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn learn_badge_visible_gates_on_points_and_code() {
        assert!(learn_badge_visible(2, 0x4148_627a), "有余量+有码亮");
        assert!(!learn_badge_visible(0, 0x4148_627a), "无余量不亮");
        assert!(!learn_badge_visible(2, 0), "空槽（未学/无技能）不亮");
        assert!(!learn_badge_visible(0, 0));
    }

    #[test]
    fn learn_badge_spawn_is_exactly_four_hidden() {
        let mut world = bevy::ecs::world::World::new();
        {
            let mut commands = world.commands();
            crate::app::hud::spawn_command_bar(&mut commands);
        }
        world.flush();
        let mut q = world.query::<(&LearnBadge, &Visibility)>();
        let found: Vec<_> = q.iter(&world).collect();
        assert_eq!(found.len(), 4, "恰 4 技能格角标");
        assert!(found.iter().all(|(_, v)| **v == Visibility::Hidden));
    }

    /// 角标身份 = HudKey::Ability 槽序（0..=3）各一次
    #[test]
    fn learn_badge_ids_match_ability_slots() {
        let mut world = bevy::ecs::world::World::new();
        {
            let mut commands = world.commands();
            crate::app::hud::spawn_command_bar(&mut commands);
        }
        world.flush();
        let mut ids: Vec<usize> = world
            .query::<&LearnBadge>()
            .iter(&world)
            .map(|b| b.0)
            .collect();
        ids.sort_unstable();
        assert_eq!(ids, vec![0, 1, 2, 3]);
    }
}
