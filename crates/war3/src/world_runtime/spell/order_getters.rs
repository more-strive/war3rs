//! S14：六名订单事件取值器 `GetOrderPointLoc/X/Y`、`GetOrderTarget`、
//! `GetOrderTargetUnit`、`GetOrderedUnit`（`U-S15-②` 结清）。
//!
//! 证据（`docs/evidence/e0310.md` 增补四 事实一；`e0256-e0310-prod-order-static.txt` §2
//! 24 条 + `e0256-e0310-prod-order-emu.txt` §3 30 条）。
//!
//! 六个 native 共用入口 `0x6f1e5d90`（取当前事件枚举），随后按**双键门**判形：
//! - 点族（`GetOrderPointLoc/X/Y`）：键 ∈ `{0x80227, 0x8024c}`（玩家 `POINT(39)` /
//!   单位 `POINT(76)`，后者＝前者 `+0x25`）；读 `[+0x48]`（X）/ `[+0x50]`（Y）；
//! - 目标族（`GetOrderTarget`/`GetOrderTargetUnit`）：键 ∈ `{0x80228, 0x8024d}`
//!   （玩家 `TARGET(40)` / 单位 `TARGET(77)`）；读句柄对 `[+0x44]/[+0x48]`，`-1` 为空；
//! - `GetOrderedUnit`：键表 `[0,0,0] + [1]*34 + [0,0,0]`（基址 `0x80226`）→ 接受
//!   `0x80226..0x80228` 与 `0x8024b..0x8024d` 共 6 键，跳转表 `idx0`＝真体、
//!   `idx1`＝返 0。
//!
//! **失配返回**：点族返 `0.0f`（`0x6fbb81d4` 的 BSS 运行期 0.0），句柄族返 `0`。
//!
//! **显式边界**：`0x6f248370` 的句柄解引用链（`jmp 0x6f044150`）与目标 widget 的
//! 类型分流（`0x6f6693c0/0x6f6690e0`）只登记入口，不建模（`U-S21`）。

/// 玩家级 `EVENT_PLAYER_ISSUED_ORDER`（38）键。
pub const EV_PLAYER_ISSUED_ORDER: u32 = 0x802_26;
/// 玩家级 `EVENT_PLAYER_POINT_ORDER`（39）键。
pub const EV_PLAYER_POINT_ORDER: u32 = 0x802_27;
/// 玩家级 `EVENT_PLAYER_TARGET_ORDER`（40）键。
pub const EV_PLAYER_TARGET_ORDER: u32 = 0x802_28;
/// 单位级 `EVENT_UNIT_ISSUED_ORDER`（75）键。
pub const EV_UNIT_ISSUED_ORDER: u32 = 0x802_4B;
/// 单位级 `EVENT_UNIT_POINT_ORDER`（76）键。
pub const EV_UNIT_POINT_ORDER: u32 = 0x802_4C;
/// 单位级 `EVENT_UNIT_TARGET_ORDER`（77）键。
pub const EV_UNIT_TARGET_ORDER: u32 = 0x802_4D;

/// 点族接受键（`0x80227` / `0x8024c`）。
pub const ORDER_POINT_KEYS: [u32; 2] = [EV_PLAYER_POINT_ORDER, EV_UNIT_POINT_ORDER];
/// 目标族接受键（`0x80228` / `0x8024d`）。
pub const ORDER_TARGET_KEYS: [u32; 2] = [EV_PLAYER_TARGET_ORDER, EV_UNIT_TARGET_ORDER];
/// `GetOrderedUnit` 接受键（6 个）。
pub const ORDERED_UNIT_KEYS: [u32; 6] = [
    EV_PLAYER_ISSUED_ORDER,
    EV_PLAYER_POINT_ORDER,
    EV_PLAYER_TARGET_ORDER,
    EV_UNIT_ISSUED_ORDER,
    EV_UNIT_POINT_ORDER,
    EV_UNIT_TARGET_ORDER,
];

/// 订单事件对象视图（字段偏移＝引擎偏移）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct OrderEventCtx {
    /// 当前事件键（`ctx_order_event`）。
    pub event: u32,
    /// `[+0x48]` 点 X（`GetOrderPointX`）。
    pub point_x_48: f32,
    /// `[+0x50]` 点 Y（`GetOrderPointY`）。
    pub point_y_50: f32,
    /// `[+0x44]/[+0x48]` 目标句柄对解出的 widget（`-1` ＝空）。
    pub target_widget: i32,
    /// 被命令单位的句柄。
    pub ordered_unit: i32,
}

/// 点族键门。
pub fn is_order_point_event(event: u32) -> bool {
    ORDER_POINT_KEYS.contains(&event)
}

/// 目标族键门。
pub fn is_order_target_event(event: u32) -> bool {
    ORDER_TARGET_KEYS.contains(&event)
}

/// `GetOrderedUnit` 键门。
pub fn is_ordered_unit_event(event: u32) -> bool {
    ORDERED_UNIT_KEYS.contains(&event)
}

/// `GetOrderPointX@0x6f6685c0`：失配返 `0.0f`。
pub fn get_order_point_x(ctx: &OrderEventCtx) -> f32 {
    if is_order_point_event(ctx.event) {
        ctx.point_x_48
    } else {
        0.0
    }
}

/// `GetOrderPointY@0x6f668600`：失配返 `0.0f`。
pub fn get_order_point_y(ctx: &OrderEventCtx) -> f32 {
    if is_order_point_event(ctx.event) {
        ctx.point_y_50
    } else {
        0.0
    }
}

/// `GetOrderPointLoc`：失配返 `None`（不下传 Location）。
pub fn get_order_point_loc(ctx: &OrderEventCtx) -> Option<(f32, f32)> {
    if is_order_point_event(ctx.event) {
        Some((ctx.point_x_48, ctx.point_y_50))
    } else {
        None
    }
}

/// `GetOrderTarget@0x6f669100`：失配或空句柄 → 0。
pub fn get_order_target(ctx: &OrderEventCtx) -> i32 {
    if is_order_target_event(ctx.event) && ctx.target_widget != -1 {
        ctx.target_widget
    } else {
        0
    }
}

/// `GetOrderTargetUnit`：与 [`get_order_target`] 同一取目标叶子。
pub fn get_order_target_unit(ctx: &OrderEventCtx) -> i32 {
    get_order_target(ctx)
}

/// `GetOrderedUnit`：失配 → 0。
pub fn get_ordered_unit(ctx: &OrderEventCtx) -> i32 {
    if is_ordered_unit_event(ctx.event) {
        ctx.ordered_unit
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx(event: u32) -> OrderEventCtx {
        OrderEventCtx {
            event,
            point_x_48: 12.5,
            point_y_50: 9.25,
            target_widget: 0x5150,
            ordered_unit: 0x1000_0550,
        }
    }

    #[test]
    fn point_getters_true_byte_vectors() {
        for ev in [EV_PLAYER_POINT_ORDER, EV_UNIT_POINT_ORDER] {
            let c = ctx(ev);
            assert_eq!(get_order_point_x(&c), 12.5, "键 {ev:#x} X");
            assert_eq!(get_order_point_y(&c), 9.25, "键 {ev:#x} Y");
            assert_eq!(get_order_point_loc(&c), Some((12.5, 9.25)));
        }
        // 失配：ISSUED_ORDER / TARGET / 非订单键。
        for ev in [
            EV_PLAYER_ISSUED_ORDER,
            EV_PLAYER_TARGET_ORDER,
            EV_UNIT_ISSUED_ORDER,
            0x80241,
        ] {
            let c = ctx(ev);
            assert_eq!(get_order_point_x(&c), 0.0, "键 {ev:#x} 失配返 0.0");
            assert_eq!(get_order_point_y(&c), 0.0);
            assert_eq!(get_order_point_loc(&c), None, "失配不下传 Location");
        }
    }

    #[test]
    fn target_getters_true_byte_vectors() {
        for ev in [EV_PLAYER_TARGET_ORDER, EV_UNIT_TARGET_ORDER] {
            let c = ctx(ev);
            assert_eq!(get_order_target(&c), 0x5150);
            assert_eq!(get_order_target_unit(&c), 0x5150);
        }
        // 失配：不取目标。
        for ev in [EV_PLAYER_POINT_ORDER, EV_PLAYER_ISSUED_ORDER, 0x80241] {
            let c = ctx(ev);
            assert_eq!(get_order_target(&c), 0);
            assert_eq!(get_order_target_unit(&c), 0);
        }
        // 空句柄门（-1）。
        let mut c = ctx(EV_PLAYER_TARGET_ORDER);
        c.target_widget = -1;
        assert_eq!(get_order_target(&c), 0);
    }

    #[test]
    fn ordered_unit_true_byte_vectors() {
        for ev in [38u32, 39, 40, 75, 76, 77] {
            let c = ctx(0x80200 + ev);
            assert_eq!(get_ordered_unit(&c), 0x1000_0550, "键 {ev} 应接受");
        }
        for ev in [41u32, 52, 54, 74, 78, 99] {
            let c = ctx(0x80200 + ev);
            assert_eq!(get_ordered_unit(&c), 0, "键 {ev} 应拒");
        }
    }

    #[test]
    fn key_domains_match_true_byte_tables() {
        assert_eq!(ORDER_POINT_KEYS, [0x80227, 0x8024C]);
        assert_eq!(ORDER_TARGET_KEYS, [0x80228, 0x8024D]);
        // 0x8024c = 0x80227 + 0x25，0x8024d = 0x80228 + 0x25。
        assert_eq!(ORDER_POINT_KEYS[1] - ORDER_POINT_KEYS[0], 0x25);
        assert_eq!(ORDER_TARGET_KEYS[1] - ORDER_TARGET_KEYS[0], 0x25);
        assert_eq!(ORDERED_UNIT_KEYS.len(), 6);
        assert_eq!(ORDERED_UNIT_KEYS[0], 0x80226);
        assert_eq!(ORDERED_UNIT_KEYS[5], 0x8024D);
    }
}
