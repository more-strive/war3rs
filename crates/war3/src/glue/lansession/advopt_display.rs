//! `CAdvancedOptionsDisplay` 显示面纯数据（E-0331 增补节 Q6 逐句转录：`slot55 0x6f2b70a0` 7 值帧
//! 绑定／`SetFlags 0x6f2e7510`／`Clear 0x6f2b1520`）。
//!
//! 屏 8/11 的高级选项子屏是**独立类**（RTTI `.?AVCAdvancedOptionsDisplay@@`，虚表 `0x6f97cb30`）：
//! 生效 `UI\FrameDef\Glue\AdvancedOptionsDisplay.fdf`〔War3Patch.mpq〕的 7 个静态 `*Label` 父帧
//! ＋`SetAllPoints; JUSTIFYRIGHT` 的 `*Value` 子帧，类体只绑 7 个 `*Value` 帧（对象字段
//! `+0x168..+0x180`，步长 4），构造尾 `vt+0xd0` 隐藏自身。屏 9 的 `CAdvancedOptionsPane`
//! （7 对控件，`FUN_6f2b4730` 仅 Skirmish 调用）是另一个类——E-0331 原文「共用对布局」作废。
//!
//! `SetFlags(flags)`（3 处调用：BNCustomJoin `0x6f2d584e`／LMJoin case 4 `0x6f2dbef0`／
//! GameChatroom `0x6f2e1400`）：`flags == 0x648`（默认旗标，E-0321①）⇒ 隐藏整板并返回；否则显示，
//! 经 `FUN_6f090b00` 查 UI 串表（10 键，源 `UI\FrameDef\GlobalStrings.fdf`）逐一 `SetText` 7 值帧。
//! 本模块只产「显隐＋7 串键」，查表与落帧归调用方。

use crate::glue::teamsetup::ADV_OPT_DEFAULT_FLAGS;

/// 7 值帧名（`slot55` 绑定序；对象字段见 [`ADV_DISPLAY_VALUE_FIELDS`]）。
pub const ADV_DISPLAY_VALUE_FRAMES: [&str; 7] = [
    "LockTeamsValue",
    "TeamsTogetherValue",
    "AdvSharedControlValue",
    "RandomRacesValue",
    "RandomHeroValue",
    "ObserversValue",
    "MapVisibilityValue",
];

/// 7 值帧在 `CAdvancedOptionsDisplay` 对象内的字段偏移（`+0x168` 起步长 4；`slot55` 绑定表）。
pub const ADV_DISPLAY_VALUE_FIELDS: [u32; 7] = [0x168, 0x16c, 0x170, 0x174, 0x178, 0x17c, 0x180];

/// `SetFlags` 用到的 10 个 UI 串键（`FUN_6f090b00` 按名取串；源 `UI\FrameDef\GlobalStrings.fdf`）。
pub const SET_FLAGS_KEYS: [&str; 10] = [
    "YES",
    "NO",
    "FULL_OBSERVERS",
    "OBSERVERS_ON_DEFEAT",
    "REFEREES",
    "NO_OBSERVERS",
    "HIDE_TERRAIN",
    "ALWAYS_VISIBLE",
    "MAP_EXPLORED",
    "DEFAULT",
];

/// `CAdvancedOptionsDisplay::SetFlags(flags)`（`0x6f2e7510`）的文本面：返回 7 值帧的 UI 串键
/// （序＝[`ADV_DISPLAY_VALUE_FRAMES`]）；`None`＝`flags == 0x648` ⇒ 隐藏整板。
///
/// 位表（`0x6f2e754c..`；键名地址见 E-0331 增补 Q6）：
/// - `LockTeamsValue`：`(flags & 0x600) == 0x600` ? `YES` : `NO`；
/// - `TeamsTogetherValue`：`(flags & 0x40) != 0` ? `YES` : `NO`；
/// - `AdvSharedControlValue`：`(flags & 0x10000) != 0` ? `YES` : `NO`；
/// - `RandomRacesValue`：`(flags & 0x40000) != 0` ? `YES` : `NO`；
/// - `RandomHeroValue`：`(flags & 0x20000) != 0` ? `YES` : `NO`；
/// - `ObserversValue`：`(flags & 0x30) == 0x30` → `FULL_OBSERVERS`；`== 0x20` → `OBSERVERS_ON_DEFEAT`；
///   否则 `(flags & 0x400000) != 0` → `REFEREES`；否则 `NO_OBSERVERS`；
/// - `MapVisibilityValue`：`(flags & 0x01) != 0` → `HIDE_TERRAIN`；否则 `(flags & 0x04) != 0` →
///   `ALWAYS_VISIBLE`；否则 `(flags & 0x02) != 0` → `MAP_EXPLORED`；否则 `DEFAULT`。
pub fn set_flags_text_keys(flags: u32) -> Option<[&'static str; 7]> {
    if flags == ADV_OPT_DEFAULT_FLAGS {
        return None;
    }
    let yes_no = |on: bool| if on { "YES" } else { "NO" };
    let observers = if (flags & 0x30) == 0x30 {
        "FULL_OBSERVERS"
    } else if (flags & 0x30) == 0x20 {
        "OBSERVERS_ON_DEFEAT"
    } else if (flags & 0x0040_0000) != 0 {
        "REFEREES"
    } else {
        "NO_OBSERVERS"
    };
    let map_visibility = if (flags & 0x01) != 0 {
        "HIDE_TERRAIN"
    } else if (flags & 0x04) != 0 {
        "ALWAYS_VISIBLE"
    } else if (flags & 0x02) != 0 {
        "MAP_EXPLORED"
    } else {
        "DEFAULT"
    };
    Some([
        yes_no((flags & 0x600) == 0x600),
        yes_no((flags & 0x40) != 0),
        yes_no((flags & 0x0001_0000) != 0),
        yes_no((flags & 0x0004_0000) != 0),
        yes_no((flags & 0x0002_0000) != 0),
        observers,
        map_visibility,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 10 键全表＋默认旗标门（E-0331 增补 Q6 `SetFlags` 逐句）。
    #[test]
    fn t_set_flags_key_table() {
        assert_eq!(set_flags_text_keys(0x648), None, "默认旗标隐藏整板");
        let all = 0x600 | 0x40 | 0x1_0000 | 0x4_0000 | 0x2_0000 | 0x30 | 0x1;
        assert_eq!(
            set_flags_text_keys(all),
            Some([
                "YES",
                "YES",
                "YES",
                "YES",
                "YES",
                "FULL_OBSERVERS",
                "HIDE_TERRAIN",
            ])
        );
        assert_eq!(set_flags_text_keys(0x20).unwrap()[5], "OBSERVERS_ON_DEFEAT");
        assert_eq!(set_flags_text_keys(0x40_0000).unwrap()[5], "REFEREES");
        assert_eq!(set_flags_text_keys(0x10).unwrap()[5], "NO_OBSERVERS");
        assert_eq!(set_flags_text_keys(0x10).unwrap()[6], "DEFAULT");
        assert_eq!(set_flags_text_keys(0x2).unwrap()[6], "MAP_EXPLORED");
        assert_eq!(set_flags_text_keys(0x4).unwrap()[6], "ALWAYS_VISIBLE");
        assert_eq!(
            set_flags_text_keys(0x200 | 0x400).unwrap()[0],
            "YES",
            "0x600 双位同置"
        );
        assert_eq!(
            set_flags_text_keys(0x200).unwrap()[0],
            "NO",
            "单 0x200 不足"
        );
        for (i, frame) in ADV_DISPLAY_VALUE_FRAMES.iter().enumerate() {
            assert_eq!(
                ADV_DISPLAY_VALUE_FIELDS[i],
                0x168 + 4 * i as u32,
                "{frame} 字段偏移"
            );
        }
    }
}
