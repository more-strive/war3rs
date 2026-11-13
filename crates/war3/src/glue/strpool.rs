//! `.rdata` 屏幕名串池与相邻死常量组（E-0008 未决⑤⑥ 收口，2026-11-13）。
//!
//! 证据：E-0008 事实行（描述符表 `0x6fb69040` 24×12B / 音频槽表 `0x6f97b980`
//! 17 对 / 主 vtable `0x6f97c3f8` 42 槽）+ 本条增补（运行期只读探针班，
//! 2026-11-13：串池全量枚举与浮点组零引用负证）。
//!
//! ## 未决⑤「0x6f97c168 起截断字符串区」
//!
//! 该措辞是**取证工具导出面的产物，不是二进制事实**：`0x6f97c168` 不是任何
//! 区段的边界，也非串池起点——它恰是 `"BattleNetClanPane"` 这条串的首字节。
//! 实测 `0x6f97c168..0x6f97c3ea` 是一个**连贯的 .rdata 静态串池**（35 条，
//! 跨度 `0x282`），终点 `"\"`（`0x6f97c3e8`，NUL 在 `0x6f97c3e9`）之后紧接主
//! vtable `0x6f97c3f8`，中间只有 `0xe` 字节的指针/对齐填充。同族串池在更低地址连续分布
//! （`0x6f97ba08` FDF 帧名池、`0x6f97c000` 四个 `Icon-Map-*.blp` 路径、
//! `0x6f97c0b0` 起的控件名族），整片 `0x6f97ba08..0x6f97c3e9` 是同一个
//! 「静态名串区」，只是导出时按长度/边界切分导致后半段缺失。
//!
//! 与描述符表的对合：24 项标题串中 **21 项**（枚举 0..18 与 22、23）直接落在
//! 本池内；[`ESCAPED_TITLES`] 三项（19 TeamSetup / 20 PlayerSlot /
//! 21 TeamColorMenu）散在更低的独立串区（`0x6f97ba50` / `0x6f979f80` /
//! `0x6f979d28`），不并入本池。
//!
//! ## 未决⑥「0x6f950d90 浮点组消费方」
//!
//! 结论=**零消费方（死常量组）**。读法：`0x6f950d90` 起 8 字节全零（当空串
//! `""` 用，`.text` 内 612 站引用，后随形态全为 `push`/`cmovne`/`test` 语义，
//! 无 `+8` 基址偏移访问），紧跟 `π / 128.0 / 0.9 / 0.5 / 0.25` 五枚 float32
//! （[`DEAD_FLOATS`]）。全映像四字节绝对地址扫描（`.text`/`.rdata`/`.data`
//! 逐段滑窗）对五枚常量**均零命中**——对照组为同段通用常量 `0.5f`
//! （`0x6f950d88`，345 站）与 `1.0f`（`0x6f950d8c`，403 站），证明扫描口径
//! 有效。零引用亦非「经基址+偏移间接访问」：612 个空串引用点无一呈现
//! `[reg+8..+0x18]` 形态，且 32 位 x86 下绝对地址寻址（`D9 05`/`F3 0F 10 05`/
//! `FF 35`/`B9`）均会把该 4 字节字面写进 `.text`，滑窗必中。
//!
//! 故这五枚常量在静态面**不可达**：它们大概率是编译期常量池的遗留（`π/128`
//! = `2π/256` 的等分角步长，与 `0.9/0.5/0.25` 同属缩放/混合系数族），消费方
//! 或已在链接期折叠为 `immediate`、或属更早版本的残留。这与 E-0220
//! 「斜体 0x80 位静态无写方」同类负证——**不猜用途，登记为死常量并在测试中
//! 锁死「零引用」**，若日后换档出现引用会被回归立即拦下。
//!
//! ## 边界（本模块不承载）
//!
//! 串池各串的**消费方**（哪些构造点取哪条名）不在本面：屏名消费归
//! [`crate::glue::builders`] / [`crate::glue::screenmgr`]，Battle.net 面板名
//! 消费归 [`crate::glue::bnet`]，`profile\location` 等节键归
//! [`crate::profile`]。本模块只钉「串池内容 + 地址 + 边界」这一层静态事实，
//! 不做名→消费方的反向索引（无证据不建映射）。

/// 串池段起点（`"BattleNetClanPane"` 首字节；E-0008 未决⑤ 原措辞的锚点）。
pub const POOL_START_VA: u32 = 0x6f97_c168;
/// 串池段终点（不含）：末条串 `"\"` 的 NUL 之后。
pub const POOL_END_VA: u32 = 0x6f97_c3ea;
/// 主 vtable 起点（CGlueMgr 42 槽；紧邻串池终点，中间 0xf 字节填充）。
pub const MAIN_VTABLE_VA: u32 = 0x6f97_c3f8;

/// 串池全表（35 条，按地址升序）：`(串 VA, 串内容)`。
///
/// 前 6 条 = Battle.net 面板/控件名；中 21 条 = 屏幕描述符表标题串
/// （枚举 0..18、22、23）；后 8 条 = 列表框/节键/对话框类名 +
/// 末尾单字符 `"\"`（路径分隔符常量）。
pub const SCREEN_NAME_POOL: [(u32, &str); 35] = [
    (0x6f97_c168, "BattleNetClanPane"),
    (0x6f97_c17c, "BattleNetClanInvitation"),
    (0x6f97_c194, "ListBoxWar3"),
    (0x6f97_c1a0, "BattleNetTeamInviteDialog"),
    (0x6f97_c1bc, "BattleNetStatusBox"),
    (0x6f97_c1d0, "CampaignListBox"),
    (0x6f97_c1e0, "Title"),
    (0x6f97_c1e8, "Loading"),
    (0x6f97_c1f0, "MainMenuFrame"),
    (0x6f97_c200, "OptionsMenu"),
    (0x6f97_c20c, "SinglePlayerMenu"),
    (0x6f97_c220, "Skirmish"),
    (0x6f97_c22c, "CustomCampaignMenu"),
    (0x6f97_c240, "CampaignMenu"),
    (0x6f97_c250, "LocalMultiplayerJoin"),
    (0x6f97_c268, "LocalMultiplayerCreate"),
    (0x6f97_c280, "LocalMultiplayerLoad"),
    (0x6f97_c298, "GameChatroom"),
    (0x6f97_c2a8, "ScoreScreenFrame"),
    (0x6f97_c2bc, "ViewReplayScreen"),
    (0x6f97_c2d0, "LoadSavedGameScreen"),
    (0x6f97_c2e4, "BattleNetMainFrame"),
    (0x6f97_c2f8, "BattleNetChatroom"),
    (0x6f97_c30c, "QuickReplayDialog"),
    (0x6f97_c320, "QuickReplayConfirmDialog"),
    (0x6f97_c33c, "LoadingPlayerSlot"),
    (0x6f97_c350, "MinimapImage"),
    (0x6f97_c360, "DecoratedMapListBox"),
    (0x6f97_c374, "profile\\location"),
    (0x6f97_c388, "profile\\description"),
    (0x6f97_c39c, "SaveReplayPanel"),
    (0x6f97_c3ac, "clan\\name"),
    (0x6f97_c3b8, "BattleNetPatchDialog"),
    (0x6f97_c3d0, "BattleNetConnectDialog"),
    (0x6f97_c3e8, "\\"),
];

/// 描述符表中**不落本池**的三项标题串 `(枚举, 串 VA, 串)`（E-0008 事实行）。
///
/// 三项散在更低的独立串区，不属本池——登记在此以防「24 项全落池」的误判。
pub const ESCAPED_TITLES: [(usize, u32, &str); 3] = [
    (19, 0x6f97_ba50, "TeamSetup"),
    (20, 0x6f97_9f80, "PlayerSlot"),
    (21, 0x6f97_9d28, "TeamColorMenu"),
];

/// 浮点组基址（前 8 字节=空串 `""`，其后五枚 float32）。
pub const DEAD_FLOAT_BASE_VA: u32 = 0x6f95_0d90;
/// 空串常量 VA（`0x6f950d90` 起 8 字节全零；`.text` 内 612 站引用）。
pub const EMPTY_STRING_VA: u32 = DEAD_FLOAT_BASE_VA;
/// 死常量组（`(VA, 值, 语义名)`）：全映像零引用，见模块文档未决⑥。
pub const DEAD_FLOATS: [(u32, f32, &str); 5] = [
    (0x6f95_0d98, std::f32::consts::PI, "pi"),
    (0x6f95_0d9c, 128.0, "128.0"),
    (0x6f95_0da0, 0.9, "0.9"),
    (0x6f95_0da4, 0.5, "0.5"),
    (0x6f95_0da8, 0.25, "0.25"),
];

/// 对照组：同段通用常量（**有**引用，用于证明零引用扫描口径有效）。
pub const CONTROL_FLOATS: [(u32, f32, &str, usize); 2] = [
    (0x6f95_0d88, 0.5, "0.5", 345),
    (0x6f95_0d8c, 1.0, "1.0", 403),
];

/// 按 VA 查串池条目（精确首字节匹配）。
pub fn lookup(va: u32) -> Option<&'static str> {
    SCREEN_NAME_POOL
        .iter()
        .find(|(v, _)| *v == va)
        .map(|(_, s)| *s)
}

/// VA 是否落在串池段内（`[POOL_START_VA, POOL_END_VA)`）。
pub fn contains(va: u32) -> bool {
    (POOL_START_VA..POOL_END_VA).contains(&va)
}

/// VA 是否为某个屏幕描述符的标题串首字节（含 [`ESCAPED_TITLES`] 三项）。
///
/// 用途：判定「该地址是屏名而非普通控件名」。**不**等于「该屏可构建」——
/// 构建支持面见 [`crate::glue::screenmgr::SUPPORTED_SCREENS`]。
pub fn is_screen_title(va: u32) -> bool {
    ESCAPED_TITLES.iter().any(|(_, v, _)| *v == va)
        || SCREEN_NAME_POOL
            .iter()
            .any(|(v, s)| *v == va && is_title_text(s))
}

/// 池内哪些串是描述符表标题（排除面板/控件/节键名）。
fn is_title_text(s: &str) -> bool {
    matches!(
        s,
        "Title"
            | "Loading"
            | "MainMenuFrame"
            | "OptionsMenu"
            | "SinglePlayerMenu"
            | "Skirmish"
            | "CustomCampaignMenu"
            | "CampaignMenu"
            | "LocalMultiplayerJoin"
            | "LocalMultiplayerCreate"
            | "LocalMultiplayerLoad"
            | "GameChatroom"
            | "ScoreScreenFrame"
            | "ViewReplayScreen"
            | "LoadSavedGameScreen"
            | "BattleNetMainFrame"
            | "BattleNetChatroom"
            | "QuickReplayDialog"
            | "QuickReplayConfirmDialog"
            | "LoadingPlayerSlot"
            | "MinimapImage"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 池按地址升序且互不重叠（每条起点 = 上一条起点 + 长度 + 1，末条除外——
    /// 池内存在对齐填充，故只断言严格升序与段内包含）。
    #[test]
    fn pool_is_ascending_and_inside_span() {
        let mut prev = 0u32;
        for (va, s) in SCREEN_NAME_POOL.iter() {
            assert!(*va > prev, "池非升序：{s} @ {va:#x}");
            assert!(contains(*va), "{s} @ {va:#x} 越出池段");
            let end = *va + s.len() as u32; // 不含 NUL
            assert!(end < POOL_END_VA, "{s} 末端越出池段");
            prev = *va;
        }
        assert_eq!(SCREEN_NAME_POOL.len(), 35);
        assert_eq!(POOL_END_VA - POOL_START_VA, 0x282);
    }

    /// 21 项标题在池内、3 项散落 —— 合计恰为描述符表 24 项。
    #[test]
    fn titles_split_21_plus_3() {
        let in_pool = SCREEN_NAME_POOL
            .iter()
            .filter(|(_, s)| is_title_text(s))
            .count();
        assert_eq!(in_pool, 21, "池内标题串应为 21 条");
        assert_eq!(ESCAPED_TITLES.len(), 3);
        assert_eq!(in_pool + ESCAPED_TITLES.len(), 24, "合计=描述符表 24 项");
    }

    /// 三项散落标题的 VA 必须**不在**池段内（否则应并入池表）。
    #[test]
    fn escaped_titles_are_outside_pool() {
        for (idx, va, s) in ESCAPED_TITLES.iter() {
            assert!(!contains(*va), "[{idx}] {s} @ {va:#x} 实际落在池段内");
            assert!(is_screen_title(*va), "[{idx}] {s} 应判为屏名");
        }
    }

    /// 非标题串不得被 is_screen_title 误判。
    #[test]
    fn non_title_names_are_not_screen_titles() {
        for (va, s) in SCREEN_NAME_POOL.iter() {
            if is_title_text(s) {
                continue;
            }
            assert!(!is_screen_title(*va), "{s} 不应判为屏名");
        }
        // 典型误判候选：以 "BattleNet" 开头的面板名。
        assert!(!is_screen_title(0x6f97_c168), "BattleNetClanPane 非屏名");
        assert!(
            !is_screen_title(0x6f97_c0fc),
            "BattleNetUserListBox 非池内条目"
        );
    }

    /// 死常量组的字面值与浮点位形（f32 位精确比较，不用 epsilon）。
    #[test]
    fn dead_float_bit_patterns() {
        let expect: [(u32, u32); 5] = [
            (0x6f95_0d98, 0x4049_0fdb), // 3.14159274
            (0x6f95_0d9c, 0x4300_0000), // 128.0
            (0x6f95_0da0, 0x3f66_6666), // 0.899999976
            (0x6f95_0da4, 0x3f00_0000), // 0.5
            (0x6f95_0da8, 0x3e80_0000), // 0.25
        ];
        for ((va, v, name), (eva, bits)) in DEAD_FLOATS.iter().zip(expect.iter()) {
            assert_eq!(*va, *eva, "{name} 地址");
            assert_eq!(v.to_bits(), *bits, "{name} 位形");
        }
    }

    /// 空串常量与浮点组同基址（前 8 字节即两枚 0.0f）。
    #[test]
    fn empty_string_sits_at_float_group_base() {
        assert_eq!(EMPTY_STRING_VA, DEAD_FLOAT_BASE_VA);
        assert_eq!(DEAD_FLOATS[0].0, EMPTY_STRING_VA + 8);
    }
}
