//! 商店面板（客户端商店面 v1）：点商店实体开目录、点条目下 `BuyItem`。
//!
//! 数据源是服务器广播的 `ClientView.shops`（ShopCatalog 下行，按店变更才发）——
//! 面板本身零推演：它只把「这家店有什么、多少钱、剩几件」照实列出来。
//! 命中口径与 minimap 同款（物理矩形 + 手动行号），不依赖 Bevy Interaction：
//! 面板贴右缘、固定行高，行号 = (y - 行区顶) / 行高，简单且可单测。

use bevy::prelude::*;
use w3proto::EntityId;

use super::Viewer;

/// 面板宽（逻辑像素）
pub(crate) const PANEL_W: f32 = 250.0;
/// 行高（逻辑像素）
pub(crate) const ROW_H: f32 = 20.0;
/// 面板最大行数（与协议目录上限同量级）
pub(crate) const MAX_ROWS: usize = 12;
/// 面板高 = 内边距 + 标题行 + 12 行
pub(crate) const PANEL_H: f32 = 10.0 + 22.0 + ROW_H * MAX_ROWS as f32;
/// 面板到窗口右缘 / 顶缘的间距（逻辑像素）
pub(crate) const MARGIN_RIGHT: f32 = 12.0;
pub(crate) const MARGIN_TOP: f32 = 60.0;

/// 面板物理矩形 `[x0, y0, x1, y1]`（与 minimap::panel_rect_physical 同口径）
pub(crate) fn panel_rect_physical(vp: [f32; 2], scale: f32) -> [f32; 4] {
    let x1 = vp[0] * scale - MARGIN_RIGHT * scale;
    let x0 = x1 - PANEL_W * scale;
    let y0 = MARGIN_TOP * scale;
    let y1 = y0 + PANEL_H * scale;
    [x0, y0, x1, y1]
}

/// 光标是否在面板内（物理像素）
pub(crate) fn hit(rect: [f32; 4], p: [f32; 2]) -> bool {
    p[0] >= rect[0] && p[0] <= rect[2] && p[1] >= rect[1] && p[1] <= rect[3]
}

/// 光标在面板内的第几行（0 基）；标题区/面板外 = None
pub(crate) fn row_at(rect: [f32; 4], p: [f32; 2], scale: f32) -> Option<usize> {
    if !hit(rect, p) {
        return None;
    }
    let rows_top = rect[1] + (10.0 + 22.0) * scale;
    if p[1] < rows_top {
        return None;
    }
    let idx = ((p[1] - rows_top) / (ROW_H * scale)) as usize;
    (idx < MAX_ROWS).then_some(idx)
}

/// 名称显示上限（面板 250 逻辑像素 / 12px 字号 ≈ 33 字符宽——价与库存
/// 同行，留裕量；ASCII 门内字节切即字符切）
pub(crate) const NAME_CAP: usize = 24;

/// 目录条目的显示行：`名称 价 库存`（S2：名称 = 服务端 `Name=` 侧表；
/// 空/非 ASCII 回退 4CC——内置字体 FiraMono 无 CJK，211 先例）
pub(crate) fn row_text(item: i32, price: u32, stock: u8, max: u8, name: &str) -> String {
    let b = item.to_be_bytes();
    let label: String = if !name.is_empty() && name.is_ascii() {
        name.to_string()
    } else {
        String::from_utf8_lossy(&b).trim().to_string()
    };
    let label = if label.len() > NAME_CAP {
        label[..NAME_CAP].to_string()
    } else {
        label
    };
    format!("{label}  {price}g  {stock}/{max}")
}

// —— 组件标记 ————————————————————————————————————————

/// 面板根（显示/隐藏由 refresh 控制）
#[derive(Component)]
pub(crate) struct ShopPanel;

/// 面板标题（店名 = rawcode + 提示）
#[derive(Component)]
pub(crate) struct ShopTitle;

/// 第 n 行文本
#[derive(Component)]
pub(crate) struct ShopRowText(pub usize);

/// 第 n 行图标层（S2 余量·货架行图标）：18×18 ImageNode，探针解出
///（`IconCache.handle(item, 1)`——单位面恒正常形）才点亮，缺图隐藏
/// （文本行照旧——美术是增益不是门槛）
#[derive(Component)]
pub(crate) struct ShopRowIcon(pub usize);

/// 生成面板（setup 一次；初始隐藏）。行容器定高 `ROW_H` + 行距零：
/// 布局行距与 [`row_at`] 命中数学**同源**（此前 row_gap 2 + 文本自适应
/// 高 ≈18px 与 ROW_H=20 的手算漂移——本刀随图标行容器化收口）
pub(crate) fn spawn_shop_panel(commands: &mut Commands) {
    commands
        .spawn((
            ShopPanel,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(MARGIN_RIGHT),
                top: Val::Px(MARGIN_TOP),
                width: Val::Px(PANEL_W),
                height: Val::Px(PANEL_H),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(0.0),
                // 顶 10 + 标题 22 = rows_top（row_at 数学同源）；底 0——
                // PANEL_H 公式不含底边距（1.5px 边框即视觉收口）
                padding: UiRect {
                    top: Val::Px(10.0),
                    left: Val::Px(6.0),
                    right: Val::Px(6.0),
                    bottom: Val::Px(0.0),
                },
                border: UiRect::all(Val::Px(1.5)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.06, 0.08, 0.92)),
            BorderColor::all(Color::srgba(0.78, 0.68, 0.42, 0.85)),
        ))
        .with_children(|panel| {
            panel
                .spawn(Node {
                    height: Val::Px(22.0),
                    ..default()
                })
                .with_children(|title| {
                    title.spawn((
                        ShopTitle,
                        Text::new(""),
                        TextFont {
                            font_size: FontSize::Px(14.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.95, 0.88, 0.65)),
                    ));
                });
            for i in 0..MAX_ROWS {
                panel
                    .spawn(Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(ROW_H),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(4.0),
                        ..default()
                    })
                    .with_children(|row| {
                        row.spawn((
                            ShopRowIcon(i),
                            ImageNode::default(),
                            Visibility::Hidden,
                            Node {
                                width: Val::Px(18.0),
                                height: Val::Px(18.0),
                                ..default()
                            },
                        ));
                        row.spawn((
                            ShopRowText(i),
                            Text::new(""),
                            TextFont {
                                font_size: FontSize::Px(12.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.85, 0.85, 0.80)),
                        ));
                    });
            }
        });
}

/// 逐帧刷新：打开的店有目录 → 显示 + 填行（文本 + 图标两层——图标经
/// `IconCache` 懒解，缺图隐藏）；否则隐藏
#[allow(clippy::type_complexity)]
pub(super) fn refresh_shop(
    viewer: NonSend<Viewer>,
    mut icons: ResMut<super::icons::IconCache>,
    mut images: ResMut<Assets<Image>>,
    mut panel_q: Query<&mut Node, With<ShopPanel>>,
    mut title_q: Query<&mut Text, (With<ShopTitle>, Without<ShopRowText>)>,
    mut row_q: Query<(&ShopRowText, &mut Text), Without<ShopTitle>>,
    mut icon_q: Query<(&ShopRowIcon, &mut ImageNode, &mut Visibility), Without<ShopTitle>>,
) {
    let Some(shop) = viewer.shop_open else {
        if let Ok(mut n) = panel_q.single_mut() {
            n.display = Display::None;
        }
        return;
    };
    let entries = viewer.view.shops.get(&shop);
    if let Ok(mut n) = panel_q.single_mut() {
        n.display = match entries {
            Some(_) => Display::Flex,
            None => Display::None, // 目录未到（或店已关）——不显示空壳
        };
    }
    let Some(entries) = entries else { return };
    if let Ok(mut t) = title_q.single_mut() {
        let b = shop.to_be_bytes();
        t.0 = format!(
            "shop {}  [click item to buy]",
            String::from_utf8_lossy(&b).trim()
        );
    }
    for (marker, mut t) in row_q.iter_mut() {
        t.0 = entries
            .get(marker.0)
            .map(|e| row_text(e.item, e.price, e.stock, e.max, &e.name))
            .unwrap_or_default();
    }
    // 图标层：单位面键恒 1（S2 余量——单位无等级/禁用语义）；缺图隐藏
    for (marker, mut img, mut vis) in icon_q.iter_mut() {
        match entries
            .get(marker.0)
            .and_then(|e| icons.handle(e.item, 1, &mut images))
        {
            Some(h) => {
                img.image = h;
                *vis = Visibility::Visible;
            }
            None => *vis = Visibility::Hidden,
        }
    }
}

/// 商店购买的 buyer 选择（酒馆选人链）：自家英雄优先（对线期买装备的
/// 常态）；无英雄（选人期）用己方单位里**距店最近**的——185 e2e 实证
/// DotA 给每玩家的酒馆区交互代理恒在 600 码交互圈内。`None` = 客户端
/// 既无英雄也无己方单位（还没收到 PlayerUnits——不下单）
pub(crate) fn shop_buyer(
    view: &w3proto::ClientView,
    hero: Option<EntityId>,
    shop: EntityId,
) -> Option<EntityId> {
    if hero.is_some() {
        return hero;
    }
    let (sx, sy) = view
        .entities
        .get(&shop)
        .map(|e| (f32::from(e.x), f32::from(e.y)))?;
    // §5.5：距离平方比较，不开方
    view.units
        .iter()
        .filter_map(|id| {
            view.entities
                .get(id)
                .map(|e| (*id, f32::from(e.x), f32::from(e.y)))
        })
        .min_by(|a, b| {
            let da = (a.1 - sx) * (a.1 - sx) + (a.2 - sy) * (a.2 - sy);
            let db = (b.1 - sx) * (b.1 - sx) + (b.2 - sy) * (b.2 - sy);
            da.partial_cmp(&db).expect("距离可比")
        })
        .map(|(id, _, _)| id)
}

/// 点击行 → 购买令的纯函数（None = 该行无条目/无 buyer/售罄）
pub(crate) fn buy_order(
    entries: &[w3proto::ShopEntry],
    row: usize,
    shop: EntityId,
    buyer: Option<EntityId>,
) -> Option<w3proto::Order> {
    let buyer = buyer?;
    let e = entries.get(row)?;
    if e.stock == 0 {
        return None; // 售罄行点了不发货（服务器也会拒）
    }
    Some(w3proto::Order::BuyItem {
        unit: buyer,
        shop,
        item: e.item,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_text_is_ascii_and_carries_price_stock() {
        let s = row_text(i32::from_be_bytes(*b"cklg"), 90, 2, 4, "");
        assert_eq!(s, "cklg  90g  2/4");
        assert!(s.is_ascii());
        // S2：units 面 Name= 优先显示
        let s = row_text(i32::from_be_bytes(*b"h09I"), 1050, 1, 1, "Nevermore");
        assert_eq!(s, "Nevermore  1050g  1/1");
        // 非 ASCII（内置字体无 CJK）与空名回退 4CC
        let s = row_text(i32::from_be_bytes(*b"h09I"), 1050, 1, 1, "影魔");
        assert_eq!(s, "h09I  1050g  1/1");
        // 超长名截断（面板行宽界）
        let long = "A".repeat(NAME_CAP + 5);
        let s = row_text(1, 2, 3, 4, &long);
        assert_eq!(s, format!("{}  2g  3/4", "A".repeat(NAME_CAP)));
    }

    #[test]
    fn shop_panel_rows_have_icon_and_text_layers() {
        // S2 余量（货架行图标）布线锁：12 行各带图标层 + 文本层，图标
        // 初始隐藏（探针解出才点亮）。空 World + flush——headless（hud
        // HudSlot 布线测同款）；不锁实体序（bevy 位序是内部细节）
        let mut world = bevy::ecs::world::World::new();
        {
            let mut commands = world.commands();
            spawn_shop_panel(&mut commands);
        }
        world.flush();
        let mut icons: Vec<usize> = world
            .query::<&ShopRowIcon>()
            .iter(&world)
            .map(|m| m.0)
            .collect();
        icons.sort_unstable();
        assert_eq!(icons, (0..MAX_ROWS).collect::<Vec<_>>(), "图标层 0..12");
        let texts: Vec<usize> = world
            .query::<&ShopRowText>()
            .iter(&world)
            .map(|m| m.0)
            .collect();
        assert_eq!(texts.len(), MAX_ROWS, "文本层 12 行");
        let hidden = world
            .query::<(&ShopRowIcon, &Visibility)>()
            .iter(&world)
            .filter(|(_, v)| **v == Visibility::Hidden)
            .count();
        assert_eq!(hidden, MAX_ROWS, "图标层初始全部隐藏");
    }

    #[test]
    fn hit_and_row_math() {
        let vp = [800.0, 600.0];
        let rect = panel_rect_physical(vp, 1.0);
        assert!(!hit(rect, [10.0, 10.0]));
        // 标题区：命中面板但不给行号
        assert!(hit(rect, [rect[2] - 5.0, rect[1] + 5.0]));
        assert_eq!(row_at(rect, [rect[2] - 5.0, rect[1] + 5.0], 1.0), None);
        // 行区第 0 行 / 第 3 行
        let rows_top = rect[1] + 32.0;
        assert_eq!(row_at(rect, [rect[2] - 5.0, rows_top + 1.0], 1.0), Some(0));
        assert_eq!(
            row_at(rect, [rect[2] - 5.0, rows_top + 3.0 * ROW_H + 1.0], 1.0),
            Some(3)
        );
        // 面板外无行
        assert_eq!(row_at(rect, [0.0, 0.0], 1.0), None);
    }

    #[test]
    fn buy_order_respects_stock_and_buyer() {
        let e = w3proto::ShopEntry {
            item: i32::from_be_bytes(*b"cklg"),
            price: 90,
            stock: 0,
            max: 4,
            name: String::new(),
        };
        assert!(
            buy_order(std::slice::from_ref(&e), 0, 9, Some(3)).is_none(),
            "售罄不下单"
        );
        let e = w3proto::ShopEntry { stock: 2, ..e };
        let o = buy_order(std::slice::from_ref(&e), 0, 9, Some(3)).unwrap();
        assert!(
            matches!(o, w3proto::Order::BuyItem { unit: 3, shop: 9, item } if item == i32::from_be_bytes(*b"cklg"))
        );
        assert!(
            buy_order(std::slice::from_ref(&e), 0, 9, None).is_none(),
            "无 buyer 不下单"
        );
        assert!(buy_order(&[], 0, 9, Some(3)).is_none());
    }

    #[test]
    fn shop_buyer_prefers_hero_then_nearest_own_unit() {
        use w3proto::{ClientView, EntityKind, EntityState};
        let mut v = ClientView::new();
        // 英雄优先：有英雄直接用（不看 units）
        assert_eq!(shop_buyer(&v, Some(7), 9), Some(7));
        // 无英雄无单位列表：None
        assert_eq!(shop_buyer(&v, None, 9), None);
        // 店 @ (0,0)；两只己方单位 (100,0) 与 (10,0)——取最近
        v.units = vec![5, 6];
        // EntityState 无 Default（字段全显式——188 刀此测试用 ..Default::default()
        // 落库时未过 window 特性门，2026-11-06 A3c 窗止血补全）
        let ent = |id: u32, x: i16, y: i16| EntityState {
            id,
            kind: EntityKind::Script,
            team: 0,
            x,
            y,
            hp: 100,
            max_hp: 100,
            mana: 0,
            max_mana: 0,
            ghost: false,
            illusion: false,
            action: w3proto::ActionCode::Stand,
            facing: w3proto::FACING_KEEP,
        };
        v.entities.insert(5, ent(5, 100, 0));
        v.entities.insert(6, ent(6, 10, 0));
        v.entities.insert(9, ent(9, 0, 0));
        assert_eq!(shop_buyer(&v, None, 9), Some(6));
        // 有英雄时仍优先英雄
        assert_eq!(shop_buyer(&v, Some(7), 9), Some(7));
        // 店不在视图：None（无从算距离）
        assert_eq!(shop_buyer(&v, None, 99), None);
    }
}
