//! HUD 真图标：4CC → 贴图的宿主注入探针 + 句柄缓存。
//!
//! 与 [`super::LinkProbe`] 同一模式：MPQ 抽取/objdata 查表在宿主壳外
//! （w3cli 的 art 层），w3render 只认「给我一个 4CC，我还你一张解码好的
//! BLP 贴图」的闭包——依赖方向不可反（本 crate 不碰 w3mpq/w3objdata）。
//!
//! 懒解 + 记忆化：面板 4CC 首次出现才调探针（一次 MPQ 查找 + BLP 解码），
//! 句柄进表后零再解；**查无也记账**（misses），避免永远解不出的 4CC
//! 每帧重打一次归档。探针缺席（未传 `--art`）或查无 → HUD 回退 4CC
//! 文本——美术是增益不是门槛（ADR-0002 纪律在 UI 面的同一条）。

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use bevy::prelude::*;

use super::tex::image_from_texture;
use w3proto::HeroPanel;

/// 图标探针：`(4CC, 等级)` → 解码好的 BLP 贴图。等级约定（第二百零七刀
/// 双层禁用接线后）：**0 = 禁用形**（技能未学格——探针侧 DISBTN 真图
/// 优先、miss 正图像素烘灰，观感进贴图）；**≥1 = 正常形**（技能按级 /
/// 物品恒 1——物品无禁用态）。级内缺席的回退链也在探针侧（w3cli art 层）
pub type IconProbe = Arc<dyn Fn(i32, u8) -> Option<w3formats::blp::Texture> + Send + Sync>;

/// 图标句柄缓存（Resource；`WatchConfig.icons` 注入探针，缺席 = 全回退）
#[derive(Resource, Default)]
pub(crate) struct IconCache {
    probe: Option<IconProbe>,
    handles: HashMap<(i32, u8), Handle<Image>>,
    misses: HashSet<(i32, u8)>,
}

impl IconCache {
    pub(crate) fn new(probe: Option<IconProbe>) -> Self {
        Self {
            probe,
            ..Default::default()
        }
    }

    /// 取（或首次懒解）一个 4CC 的图标句柄。
    /// 探针缺席/查无/miss 已记账 → None（调用方回退文本占位）
    pub(crate) fn handle(
        &mut self,
        code: i32,
        level: u8,
        images: &mut Assets<Image>,
    ) -> Option<Handle<Image>> {
        let key = (code, level);
        if let Some(h) = self.handles.get(&key) {
            return Some(h.clone());
        }
        if self.misses.contains(&key) || self.probe.is_none() {
            return None;
        }
        let Some(tex) = self.probe.as_ref().and_then(|p| p(code, level)) else {
            // 查无记账：这个 4CC 不再重打探针（防每帧 MPQ 查找）
            self.misses.insert(key);
            return None;
        };
        let h = images.add(image_from_texture(&tex));
        self.handles.insert(key, h.clone());
        Some(h)
    }

    /// 该键是否已解出句柄（refresh 侧先用图标再用文本，两段判断同源）
    pub(crate) fn resolved(&self, code: i32, level: u8) -> bool {
        self.handles.contains_key(&(code, level))
    }
}

// —— 刷新面：把面板 4CC 灌进格子的图标层 ——————————————————————

/// 技能格图标层（第 n 格，0..=3 = QWER）
#[derive(Component)]
pub(crate) struct AbilityIcon(pub usize);

/// 物品格图标层（第 n 格，0..=5 = 1-6）
#[derive(Component)]
pub(crate) struct ItemIcon(pub usize);

/// 图标层的入格形态（[`super::hud::slot_value`] 生成时挂上）：
/// 默认隐藏 + 铺满格子，探针解出后才点亮
pub(crate) fn icon_bundle() -> impl Bundle {
    (
        Visibility::Hidden,
        ImageNode::default(),
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
    )
}

/// 技能格禁用态 tint（**已退役**，第二百零七刀）：未学格观感改由探针层
/// 单点供给（DISBTN 真图 / miss 正图像素烘灰——观感进贴图），格子 tint
/// 恒 WHITE。函数保留是历史锚（187 灰化 v1 的观感常量 0.35 仍是烘灰
/// 的取值源），skill_points 管「+」亮起（166 刀余量）另列。
/// 生产面零调用、仅测试自引用——dead_code 如实 allow（79 行 art.rs
/// 三死面同款收口）
#[allow(dead_code)]
pub(crate) fn ability_tint(level: u8) -> Color {
    if level == 0 {
        Color::srgb(0.35, 0.35, 0.35)
    } else {
        Color::WHITE
    }
}

/// 技能/物品格的图标层刷新（`refresh_bar` 面板段调用；缓存先暖再查文本）。
/// 格子空（面板该槽缺席）→ 隐藏；查无图标 → 隐藏（文本占位接管）。
/// 未学技能格（level 0）请求**禁用形键** `(c, 0)`（探针侧 DISBTN 真图
/// 优先、miss 烘灰正图——第二百零七刀双层接线；tint 恒 WHITE：观感已
/// 进贴图）；物品恒正常形（键 `(c, 1)`——物品无禁用态，4CC 与技能码
/// 命名空间实践中不冲突）
#[allow(clippy::type_complexity)]
pub(super) fn refresh_slot_icons(
    panel: &HeroPanel,
    icons: &mut IconCache,
    images: &mut Assets<Image>,
    mut ability_q: Query<(&AbilityIcon, &mut ImageNode, &mut Visibility), Without<ItemIcon>>,
    mut item_q: Query<(&ItemIcon, &mut ImageNode, &mut Visibility), Without<AbilityIcon>>,
) {
    for (marker, mut img, mut vis) in ability_q.iter_mut() {
        match panel.abilities.get(marker.0).copied() {
            // 键 = 面板级原样：0 = 未学（禁用形），≥1 = 已学级（正常形）
            Some((c, lv)) => match icons.handle(c, lv, images) {
                Some(h) => {
                    img.image = h;
                    // tint 恒白：未学格的灰观感已由禁用形贴图自带
                    img.color = Color::WHITE;
                    *vis = Visibility::Visible;
                }
                None => *vis = Visibility::Hidden,
            },
            None => *vis = Visibility::Hidden,
        }
    }
    for (marker, mut img, mut vis) in item_q.iter_mut() {
        // 物品无级：恒正常形（键 1）
        match panel
            .items
            .get(marker.0)
            .copied()
            .and_then(|(_, c, _)| icons.handle(c, 1, images))
        {
            Some(h) => {
                img.image = h;
                *vis = Visibility::Visible;
            }
            None => *vis = Visibility::Hidden,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tex() -> w3formats::blp::Texture {
        w3formats::blp::Texture {
            width: 2,
            height: 2,
            rgba: vec![255; 2 * 2 * 4],
        }
    }

    /// 懒解 + 记忆化：同键两次只打一次探针，句柄同源
    #[test]
    fn caches_handle_and_calls_probe_once() {
        let mut images = Assets::<Image>::default();
        let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let probe: IconProbe = {
            let calls = calls.clone();
            Arc::new(move |code, lv| {
                calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                (code == i32::from_be_bytes(*b"AHbz") && lv == 1).then(tex)
            })
        };
        let mut cache = IconCache::new(Some(probe));
        let code = i32::from_be_bytes(*b"AHbz");
        let a = cache.handle(code, 1, &mut images).expect("首次应解出");
        let b = cache.handle(code, 1, &mut images).expect("二次应命中缓存");
        assert_eq!(a, b, "同键句柄同源");
        assert_eq!(
            calls.load(std::sync::atomic::Ordering::SeqCst),
            1,
            "探针只调一次"
        );
        assert!(cache.resolved(code, 1));
    }

    /// 查无记账：miss 了的键不再重打探针（防每帧 MPQ 查找）
    #[test]
    fn remembers_misses() {
        let mut images = Assets::<Image>::default();
        let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let probe: IconProbe = {
            let calls = calls.clone();
            Arc::new(move |_, _| {
                calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                None
            })
        };
        let mut cache = IconCache::new(Some(probe));
        let code = i32::from_be_bytes(*b"zzzz");
        assert!(cache.handle(code, 0, &mut images).is_none());
        assert!(cache.handle(code, 0, &mut images).is_none());
        assert_eq!(
            calls.load(std::sync::atomic::Ordering::SeqCst),
            1,
            "miss 后不再重试"
        );
        assert!(!cache.resolved(code, 0));
    }

    /// 探针缺席（未传 --art）＝恒 None，不炸不调
    #[test]
    fn no_probe_means_none() {
        let mut images = Assets::<Image>::default();
        let mut cache = IconCache::new(None);
        assert!(cache
            .handle(i32::from_be_bytes(*b"AHbz"), 1, &mut images)
            .is_none());
    }

    /// 禁用态 tint：未学（0）灰暗、已学恢复全亮——双向语义（防格子
    /// 复用残留）
    #[test]
    fn ability_tint_marks_unlearned() {
        assert_eq!(ability_tint(0), Color::srgb(0.35, 0.35, 0.35));
        assert_eq!(ability_tint(1), Color::WHITE);
        assert_eq!(ability_tint(3), Color::WHITE);
    }
}
