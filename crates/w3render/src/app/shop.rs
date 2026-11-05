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

/// 目录条目的显示行：`名称 价 库存`（全 ASCII；名称缺省用 4CC）
pub(crate) fn row_text(item: i32, price: u32, stock: u8, max: u8) -> String {
    let b = item.to_be_bytes();
    let name = String::from_utf8_lossy(&b).trim().to_string();
    format!("{name}  {price}g  {stock}/{max}")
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

/// 生成面板（setup 一次；初始隐藏）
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
                row_gap: Val::Px(2.0),
                padding: UiRect::all(Val::Px(6.0)),
                border: UiRect::all(Val::Px(1.5)),
                display: Display::None,
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.06, 0.08, 0.92)),
            BorderColor::all(Color::srgba(0.78, 0.68, 0.42, 0.85)),
        ))
        .with_children(|panel| {
            panel.spawn((
                ShopTitle,
                Text::new(""),
                TextFont {
                    font_size: FontSize::Px(14.0),
                    ..default()
                },
                TextColor(Color::srgb(0.95, 0.88, 0.65)),
            ));
            for i in 0..MAX_ROWS {
                panel.spawn((
                    ShopRowText(i),
                    Text::new(""),
                    TextFont {
                        font_size: FontSize::Px(12.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.85, 0.85, 0.80)),
                ));
            }
        });
}

/// 逐帧刷新：打开的店有目录 → 显示 + 填行；否则隐藏
#[allow(clippy::type_complexity)]
pub(super) fn refresh_shop(
    viewer: NonSend<Viewer>,
    mut panel_q: Query<&mut Node, With<ShopPanel>>,
    mut title_q: Query<&mut Text, (With<ShopTitle>, Without<ShopRowText>)>,
    mut row_q: Query<(&ShopRowText, &mut Text), Without<ShopTitle>>,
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
            .map(|e| row_text(e.item, e.price, e.stock, e.max))
            .unwrap_or_default();
    }
}

/// 点击行 → 购买令的纯函数（None = 该行无条目/无英雄/售罄）
pub(crate) fn buy_order(
    entries: &[w3proto::ShopEntry],
    row: usize,
    shop: EntityId,
    hero: Option<EntityId>,
) -> Option<w3proto::Order> {
    let hero = hero?;
    let e = entries.get(row)?;
    if e.stock == 0 {
        return None; // 售罄行点了不发货（服务器也会拒）
    }
    Some(w3proto::Order::BuyItem {
        unit: hero,
        shop,
        item: e.item,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_text_is_ascii_and_carries_price_stock() {
        let s = row_text(i32::from_be_bytes(*b"cklg"), 90, 2, 4);
        assert_eq!(s, "cklg  90g  2/4");
        assert!(s.is_ascii());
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
    fn buy_order_respects_stock_and_hero() {
        let e = w3proto::ShopEntry {
            item: i32::from_be_bytes(*b"cklg"),
            price: 90,
            stock: 0,
            max: 4,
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
            "无英雄不下单"
        );
        assert!(buy_order(&[], 0, 9, Some(3)).is_none());
    }
}
