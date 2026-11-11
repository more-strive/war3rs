//! 光标契约静态面（E-0130 面二：窗口类光标 + 对局光标皮肤消费面）。
//!
//! 证据：E-0130（摘要 `evidence/summaries/e0130-cursor-face.txt`
//! [A]-[E]+面结论①-⑤）、E-0012/E-0078（窗口契约：主窗 RegisterClass 光标
//! `LoadCursorA(hInst,"BlizzardCursor.cur")` 失败回退 0x7f00）、
//! E-0040（war3skins.txt 注册值）、E-0042（FDF 闭包零光标）、
//! E-0096（war3skins 整档装载方两消费者——与本面**键名级读点**分层互证）。
//!
//! 只做**静态契约**：IAT/串/引用 VA、资源树证据、war3skins 五节键值、
//! 资产清单。未取证面不实现：`LoadCursorA` 回退的**运行时行为**、皮肤装载
//! 与光标切换逻辑、E-0130 未决⑤（八消费者函数体语义）沿留。
//!
//! 注记（E-0096 工具面教训）：摘要中 "CursorSprite"/"EditCursorColor"/
//! "Terrain Cursor - *" 串零 xref 是 Ghidra 对 MOV imm32 形的漏报风险面，
//! **空 ≠ 缺席**，本表不为它们声明消费面。

// ---------------------------------------------------------------------------
// 窗口类光标（E-0130 面结论①）
// ---------------------------------------------------------------------------

/// Game.dll `LoadCursorA` IAT 槽 VA（名称导入 104 个之一）。
pub const LOAD_CURSOR_A_IAT: u32 = 0x6f94_e83c;
/// `"BlizzardCursor.cur"` 串 VA（窗口类注册实参，E-0012/E-0078）。
pub const BLIZZARD_CURSOR_STR_VA: u32 = 0x6f95_d840;
/// 该串两引用（→ 含入函数 FUN_6f0e7d10 / FUN_6f0ec800；后者体语义未决⑤）。
pub const BLIZZARD_CURSOR_REFS: [u32; 2] = [0x6f0e_7d75, 0x6f0e_c865];
/// 光标回退支（E-0012/E-0078 契约）：资源树双零证据（Game.dll RT_CURSOR=0 ∧
/// War3.exe 无具名组）下静态面判定 **IDC_ARROW（0x7f00）生效**。
pub const CURSOR_FALLBACK_IDC_ARROW: usize = 0x7f00;
/// War3.exe 唯一 id 型光标资源（RT_CURSOR=1；具名组命中面为空——窗口类
/// `LoadCursorA(hInst, 名)` 形不命中 id 型资源）。
pub const EXE_CURSOR_RES_ID: &str = "1033";

// ---------------------------------------------------------------------------
// SetCursor 引擎级切换（E-0130 面结论④）
// ---------------------------------------------------------------------------

/// Game.dll `SetCursor` IAT 槽 VA。
pub const SET_CURSOR_IAT: u32 = 0x6f94_e7ec;
/// 两调用点（引擎泵邻域：FUN_6f148dd0 / FUN_6f14dc40）。
pub const SET_CURSOR_CALLERS: [u32; 2] = [0x6f14_8dd0, 0x6f14_dc40];

// ---------------------------------------------------------------------------
// 对局光标皮肤键消费面（E-0130 面结论②）
// ---------------------------------------------------------------------------

/// war3skins.txt 键名 `"Cursor"` 串 VA。
pub const SKIN_KEY_CURSOR_VA: u32 = 0x6f97_bba0;
/// `"Cursor"` 键四代码消费者（FUN_6f2bed30=ScoreScreenFrame 槽55〔E-0064〕/
/// FUN_6f2c0e20 / FUN_6f2c2720〔E-0004 ctor 调用点，邻版本化名解析族〕/
/// FUN_6f349fa0）。
pub const SKIN_KEY_CURSOR_CONSUMERS: [u32; 4] =
    [0x6f2b_ed30, 0x6f2c_0e20, 0x6f2c_2720, 0x6f34_9fa0];
/// `"Cursor"` 串五引用点（指令地址，摘要 [D] 原文；四代码引用+一数据引用；
/// 引用点→含入函数映射见 `SKIN_KEY_CURSOR_CONSUMERS` 顺序对应）。
pub const SKIN_KEY_CURSOR_REF_SITES: [u32; 5] = [
    0x6f2b_f654,
    0x6f2c_0e48,
    0x6f2c_2742,
    0x6f3_4a6f8,
    0x6f9_7b858,
];
/// `"Cursor"` 串第五引用=数据引用（非代码消费者）。
pub const SKIN_KEY_CURSOR_DATA_REF: u32 = 0x6f97_b858;
/// `"PlacementCursor"` 键串 VA。
pub const SKIN_KEY_PLACEMENT_VA: u32 = 0x6f99_5ee8;
/// `"PlacementCursor"` 键唯一引用点（指令地址）。
pub const SKIN_KEY_PLACEMENT_REF_SITE: u32 = 0x6f3f_9556;
/// `"PlacementCursor"` 键唯一消费者（含入函数）。
pub const SKIN_KEY_PLACEMENT_CONSUMER: u32 = 0x6f3f_9540;

// ---------------------------------------------------------------------------
// war3skins.txt 五节光标键（E-0130 摘要 [E]；胜出档=War3Patch.mpq）
// ---------------------------------------------------------------------------

/// 胜出档 MPQ 内路径。
pub const WAR3SKINS_MPQ_PATH: &str = "UI\\war3skins.txt";
/// 胜出档 sha256（=E-0040 注册值，真档回放校验锚）。
pub const WAR3SKINS_SHA256: &str =
    "53cedda87d59c6d27ad2d30680d37faa410d37e9917c00b21d473cce9eed70c7";

/// 一节的光标键对（Cursor=模型路径 .mdl 形；PlacementCursor=施法指示贴图）。
pub const SKIN_SECTIONS: [(&str, &str, &str); 5] = [
    (
        "Human",
        "UI\\Cursor\\HumanCursor.mdl",
        "ReplaceableTextures\\Selection\\SpellAreaOfEffect.blp",
    ),
    (
        "Orc",
        "UI\\Cursor\\OrcCursor.mdl",
        "ReplaceableTextures\\Selection\\SpellAreaOfEffect_Orc.blp",
    ),
    (
        "NightElf",
        "UI\\Cursor\\NightElfCursor.mdl",
        "ReplaceableTextures\\Selection\\SpellAreaOfEffect_NE.blp",
    ),
    (
        "Undead",
        "UI\\Cursor\\UndeadCursor.mdl",
        "ReplaceableTextures\\Selection\\SpellAreaOfEffect_Undead.blp",
    ),
    (
        "Default",
        // Default 节回退 Human 皮肤（摘要 [E] 行 357/382）。
        "UI\\Cursor\\HumanCursor.mdl",
        "ReplaceableTextures\\Selection\\SpellAreaOfEffect.blp",
    ),
];

/// 键值写 `.mdl` 而档内仅同名 `.mdx`——与 E-0042 未决①（模型扩展名替换）
/// 同面双互证（面结论③）。
pub const SKIN_CURSOR_VALUE_EXT: &str = "mdl";
/// 档内光标资产扩展名。
pub const CURSOR_ASSET_EXT: &str = "mdx";
/// 档内 `UI\Cursor\*` 资产总数（5 blp + 4 mdx；面结论③）。
pub const CURSOR_ASSET_COUNT: usize = 9;
pub const CURSOR_ASSET_BLP_COUNT: usize = 5;
pub const CURSOR_ASSET_MDX_COUNT: usize = 4;

/// `war3skins\cursors` 路径零证据结论：二进制 0 命中 + 语料四档按名全缺
/// （主清单）——该路径在本版本无消费面（面结论③）。
pub const UNCONSUMED_DIR_EVIDENCE: &str = "war3skins\\cursors";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_cursor_contract() {
        assert_eq!(CURSOR_FALLBACK_IDC_ARROW, 0x7f00, "IDC_ARROW");
        assert_eq!(BLIZZARD_CURSOR_REFS.len(), 2);
        assert_eq!(BLIZZARD_CURSOR_REFS[0], 0x6f0e_7d75);
        assert_eq!(BLIZZARD_CURSOR_REFS[1], 0x6f0e_c865, "未决⑤ 第二消费点");
        assert_eq!(EXE_CURSOR_RES_ID, "1033");
    }

    #[test]
    fn skin_key_consumers() {
        assert_eq!(SKIN_KEY_CURSOR_CONSUMERS.len(), 4);
        assert_eq!(
            SKIN_KEY_CURSOR_CONSUMERS[0], 0x6f2b_ed30,
            "ScoreScreen 槽55"
        );
        // 五引用 = 四代码消费者 + 一数据引用。
        let all = SKIN_KEY_CURSOR_CONSUMERS
            .iter()
            .chain(std::iter::once(&SKIN_KEY_CURSOR_DATA_REF))
            .count();
        assert_eq!(all, 5);
        assert_eq!(SKIN_KEY_PLACEMENT_CONSUMER, 0x6f3f_9540);
    }

    #[test]
    fn skin_sections_table() {
        assert_eq!(SKIN_SECTIONS.len(), 5);
        for (sec, cursor, placement) in SKIN_SECTIONS {
            assert!(cursor.starts_with("UI\\Cursor\\"), "{sec} Cursor 路径");
            assert!(
                cursor.ends_with(".mdl"),
                "{sec} 键值 .mdl 形（与档内 .mdx 互证面）"
            );
            assert!(
                placement.starts_with("ReplaceableTextures\\Selection\\"),
                "{sec} PlacementCursor 路径"
            );
        }
        // Default=Human 回退对（摘要 [E]）。
        assert_eq!(SKIN_SECTIONS[4].1, SKIN_SECTIONS[0].1);
        assert_eq!(SKIN_SECTIONS[4].2, SKIN_SECTIONS[0].2);
    }

    #[test]
    fn asset_counts() {
        assert_eq!(
            CURSOR_ASSET_COUNT,
            CURSOR_ASSET_BLP_COUNT + CURSOR_ASSET_MDX_COUNT
        );
    }
}
