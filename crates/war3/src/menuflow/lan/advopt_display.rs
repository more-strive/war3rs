//! 高级选项显示子屏（`CAdvancedOptionsDisplay`）同步面（E-0331 契约 C3′，2026-12-03
//! LAN-SUBSCREEN-W）。
//!
//! 屏 8/11 的 `AdvancedOptionsDisplay` 子屏只有 7 个值帧（键表＝
//! [`crate::glue::lansession::advopt_display`]）：`SetFlags(flags)` ⇒ 默认旗标 `0x648` 隐藏整板，
//! 否则先显示整板再按 10 键表填 7 值帧；`Clear` ⇒ 纯隐藏（文本留守）。
//! 子屏根帧（FrameDef 根名）即原版 `vt+0xd0`/`vt+0xd4` 的作用对象：根隐藏 ⇒ 不入布局表、
//! 不合成。

use crate::glue::lansession::advopt_display::{set_flags_text_keys, ADV_DISPLAY_VALUE_FRAMES};

use super::subscreen::{LanSubScreens, SubScreenInstance, ADV_OPTIONS_DISPLAY};

/// `SetFlags(flags)`／`Clear`（`flags=None`）落到子屏实例。
pub fn sync_adv_options_display(
    inst: &mut SubScreenInstance,
    flags: Option<u32>,
    resolve_key: &dyn Fn(&str) -> String,
) {
    debug_assert_eq!(inst.frame_def(), ADV_OPTIONS_DISPLAY);
    let Some(keys) = flags.and_then(set_flags_text_keys) else {
        // Clear `0x6f2b1520`（`vt+0xd0` 后即返回）／SetFlags `0x6f2e752c` 默认旗标支（同）。
        inst.hide(inst.frame_def());
        return;
    };
    inst.show(inst.frame_def());
    for (frame, key) in ADV_DISPLAY_VALUE_FRAMES.iter().zip(keys) {
        inst.set_text(frame, &resolve_key(key));
    }
}

/// 刷新期入口：屏 8/11 的 `AdvancedOptionsDisplay` 子屏按本局旗标同步（屏 9 是
/// `AdvancedOptionsPane`，子屏表里无此项＝不动）。
pub(in crate::menuflow) fn sync_for_screen(
    subs: &mut LanSubScreens,
    flags: Option<u32>,
    resolve_key: &dyn Fn(&str) -> String,
) {
    if let Some(inst) = subs.get_mut(ADV_OPTIONS_DISPLAY) {
        sync_adv_options_display(inst, flags, resolve_key);
    }
}
