//! 技能格冷却显示（S6-W5 收口，第二百九十三刀；292 数据链消费侧）。
//!
//! 两件套挂在技能格内（[`super::slot_value`] 的 Ability 臂生成）：
//! - [`CooldownMask`]：比例遮罩——高度 = 剩余/总时长，从满格随冷却
//!   消退（遮罩锚定**顶部**、底部先亮是假设档，锚向归真机核对）；
//! - [`CooldownText`]：右下角数字——≥10s 整数 / <10s 一位小数（原版
//!   口径，[`cooldown_text`] 纯函数）。
//!
//! 总时长缺席（无注册画像，292 下行 0）只显数字不显遮罩。物品格不挂
//! ——引擎侧 UseItem 无 CD 记账（3.4 余量），如实不做。
//!
//! 数据源 [`ClientView::cooldowns`]（整表覆盖语义：空表 = 全部结束，
//! 遮罩/数字全隐）。

use bevy::prelude::*;

use w3proto::TICK_RATE_HZ;

use super::Viewer;

/// 技能格冷却遮罩（`usize` = 技能槽位，与 [`super::AbilityText`] 同序——
/// panel.abilities 下标）
#[derive(Component)]
pub(crate) struct CooldownMask(pub usize);

/// 技能格冷却数字角标（槽位同上）
#[derive(Component)]
pub(crate) struct CooldownText(pub usize);

/// 剩余 tick → 显示文本（原版口径）：0 = 无冷却 `None`（调用方隐藏）；
/// ≥10s 整数（向下取整——与小数位单调一致）；<10s 一位小数（手工向
/// 下取整到 0.1——`{:.1}` 会四舍五入出 9.95→"10.0" 的倒跳）
pub(crate) fn cooldown_text(remaining: u32, _total: u32) -> Option<String> {
    if remaining == 0 {
        return None;
    }
    let s = remaining as f32 / TICK_RATE_HZ as f32;
    Some(if s >= 10.0 {
        format!("{}", s.floor() as u32)
    } else {
        format!("{:.1}", (s * 10.0).floor() / 10.0)
    })
}

/// 剩余/总 → 遮罩高度比例（0..=1）：`None` = 不显遮罩（无剩余或无
/// 总时长——后者只显数字）
pub(crate) fn cooldown_fraction(remaining: u32, total: u32) -> Option<f32> {
    if remaining == 0 || total == 0 {
        return None;
    }
    Some((remaining as f32 / total as f32).clamp(0.0, 1.0))
}

/// 逐帧刷新：panel.abilities 槽序 → 4CC → [`ClientView::cooldowns`]
/// 查表。槽位缺面板/空码（未学）查表必 miss → 隐藏——空态就是逐格
/// 查无，无需额外状态
pub(crate) fn refresh_cooldowns(
    viewer: NonSend<Viewer>,
    mut mask_q: Query<(&CooldownMask, &mut Node, &mut Visibility), Without<CooldownText>>,
    mut text_q: Query<(&CooldownText, &mut Text, &mut Visibility), Without<CooldownMask>>,
) {
    let codes: Vec<i32> = viewer
        .view
        .panel
        .as_ref()
        .map(|p| p.abilities.iter().map(|&(c, _)| c).collect())
        .unwrap_or_default();
    for (m, mut node, mut vis) in mask_q.iter_mut() {
        let cd = codes
            .get(m.0)
            .copied()
            .and_then(|c| viewer.view.cooldowns.get(&c))
            .copied();
        match cd.and_then(|(r, t)| cooldown_fraction(r, t)) {
            Some(f) => {
                node.height = Val::Percent(f * 100.0);
                *vis = Visibility::Visible;
            }
            None => *vis = Visibility::Hidden,
        }
    }
    for (t, mut text, mut vis) in text_q.iter_mut() {
        let cd = codes
            .get(t.0)
            .copied()
            .and_then(|c| viewer.view.cooldowns.get(&c))
            .copied();
        match cd.and_then(|(r, total)| cooldown_text(r, total)) {
            Some(s) => {
                text.0 = s;
                *vis = Visibility::Visible;
            }
            None => *vis = Visibility::Hidden,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 数字口径：54s→"54" 整数、1.35s→"1.3" 一位小数、9.95s→"9.9"
    /// （不四舍五入倒跳）、末 tick→"0.0"、0→None；全 ASCII
    #[test]
    fn cooldown_text_original_scale() {
        assert_eq!(cooldown_text(1080, 1080).as_deref(), Some("54"));
        assert_eq!(cooldown_text(27, 54).as_deref(), Some("1.3"));
        assert_eq!(cooldown_text(199, 540).as_deref(), Some("9.9"));
        assert_eq!(cooldown_text(200, 540).as_deref(), Some("10"));
        assert_eq!(cooldown_text(1, 540).as_deref(), Some("0.0"));
        assert_eq!(cooldown_text(0, 54), None);
        for (r, t) in [(1080u32, 1080u32), (27, 54), (1, 3)] {
            let s = cooldown_text(r, t).expect("非零有文本");
            assert!(s.is_ascii(), "{s}");
        }
    }

    /// 遮罩比例：半程 0.5、满格 1.0、无剩余/无总时长 None
    #[test]
    fn cooldown_fraction_clamps_and_gates() {
        assert_eq!(cooldown_fraction(27, 54), Some(0.5));
        assert_eq!(cooldown_fraction(54, 54), Some(1.0));
        assert_eq!(cooldown_fraction(0, 54), None);
        assert_eq!(cooldown_fraction(27, 0), None, "无画像只显数字");
        let f = cooldown_fraction(70, 54).expect("坏数据钳制不炸");
        assert!((0.0..=1.0).contains(&f));
    }

    /// 布线锁：命令栏生成后恰 4 组冷却件（只挂技能格——物品格无引擎
    /// CD 状态），全部隐藏起步。空 World + flush（hud.rs 同款纪律）
    #[test]
    fn ability_slots_carry_cooldown_overlays_items_do_not() {
        let mut world = bevy::ecs::world::World::new();
        {
            let mut commands = world.commands();
            super::super::spawn_command_bar(&mut commands);
        }
        world.flush();
        assert_eq!(world.query::<&CooldownMask>().iter(&world).count(), 4);
        assert_eq!(world.query::<&CooldownText>().iter(&world).count(), 4);
        let hidden = world
            .query::<(&CooldownMask, &Visibility)>()
            .iter(&world)
            .filter(|(_, v)| **v == Visibility::Hidden)
            .count();
        assert_eq!(hidden, 4, "无冷却数据全隐");
        // 物品格（ItemText 6 个）不带冷却件——Count 对比：掩码 4 = 恰技能格
        assert_eq!(
            world
                .query::<&super::super::ItemText>()
                .iter(&world)
                .count(),
            6
        );
    }
}
