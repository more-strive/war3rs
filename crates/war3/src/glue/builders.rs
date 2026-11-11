//! 24 屏构建器薄壳全表（E-0013，零桥探针 `evidence/summaries/e0011-builders.txt`）。
//!
//! 每屏一个薄壳工厂（体 122-125B）：`Ordinal_401(字节数, "…\glue\CXxx.h", 行号)` 分配
//! （`new(size,__FILE__,__LINE__)` 形态）→ 成功即调构造包装。`.h` 锚 = 分配点源文件归属
//! （编译单元），**非严格类名**——17/18 锚 `CMainMenu`、21 锚 `CPlayerSlot`、22 锚
//! `CLoading`，其实际类名由 E-0064 RTTI 主表定名（见 [`super::vtables`]）。
//!
//! 构建器被调语义（`this+0x100` 构建器槽装载路径）沿 E-0059 未决⑥留开，本面只做静态表。

/// 一屏的构建器静态描述（E-0013 全表 24 行逐行转录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuilderInfo {
    /// 屏幕枚举（= 描述符表物理序号，E-0008）。
    pub index: u8,
    /// FrameDef 名（= 描述符表标题串，E-0008）。
    pub frame_def: &'static str,
    /// 构建器（薄壳工厂）VA——与 `Screens` 描述符表 +4 字段同一函数（双源互证锚）。
    pub builder_va: u32,
    /// 分配点 `.h` 锚类名（E-0013；17/18/21/22 非严格类名，见模块文档）。
    pub class_anchor: &'static str,
    /// 对象大小（`Ordinal_401` 第一实参，字节）。
    pub object_size: u32,
    /// 构造包装 VA。
    pub ctor_va: u32,
    /// 断言行号（分配点 `__LINE__`）。
    pub assert_line: u32,
}

/// E-0013 全表：24 构建器薄壳（枚举序）。
pub const BUILDERS: [BuilderInfo; 24] = [
    BuilderInfo {
        index: 0,
        frame_def: "Title",
        builder_va: 0x6f2a_4630,
        class_anchor: "CTitle",
        object_size: 0x168,
        ctor_va: 0x6f2a_8ca0,
        assert_line: 0x1a,
    },
    BuilderInfo {
        index: 1,
        frame_def: "Loading",
        builder_va: 0x6f2a_2ed0,
        class_anchor: "CLoading",
        object_size: 0x1f8,
        ctor_va: 0x6f2a_7ac0,
        assert_line: 0x9a,
    },
    BuilderInfo {
        index: 2,
        frame_def: "MainMenuFrame",
        builder_va: 0x6f2a_45b0,
        class_anchor: "CMainMenu",
        object_size: 0x704,
        ctor_va: 0x6f2a_7e20,
        assert_line: 0x17e,
    },
    BuilderInfo {
        index: 3,
        frame_def: "OptionsMenu",
        builder_va: 0x6f2a_2d50,
        class_anchor: "COptionsMenu",
        object_size: 0x2ac,
        ctor_va: 0x6f28_8df0,
        assert_line: 0xf0,
    },
    BuilderInfo {
        index: 4,
        frame_def: "SinglePlayerMenu",
        builder_va: 0x6f2a_3260,
        class_anchor: "CSinglePlayerMenu",
        object_size: 0x2d4,
        ctor_va: 0x6f2a_8a50,
        assert_line: 0x8c,
    },
    BuilderInfo {
        index: 5,
        frame_def: "Skirmish",
        builder_va: 0x6f2a_3160,
        class_anchor: "CSkirmish",
        object_size: 0x444,
        ctor_va: 0x6f2a_8bd0,
        assert_line: 0x7c,
    },
    BuilderInfo {
        index: 6,
        frame_def: "CustomCampaignMenu",
        builder_va: 0x6f2a_28c0,
        class_anchor: "CCustomCampaignMenu",
        object_size: 0x374,
        ctor_va: 0x6f2a_7660,
        assert_line: 0x6e,
    },
    BuilderInfo {
        index: 7,
        frame_def: "CampaignMenu",
        builder_va: 0x6f2a_3e00,
        class_anchor: "CCampaignMenu",
        object_size: 0x410,
        ctor_va: 0x6f2a_74f0,
        assert_line: 0xac,
    },
    BuilderInfo {
        index: 8,
        frame_def: "LocalMultiplayerJoin",
        builder_va: 0x6f2a_35e0,
        class_anchor: "CLocalMultiplayerJoin",
        object_size: 0x1f8,
        ctor_va: 0x6f2a_7ca0,
        assert_line: 0x95,
    },
    BuilderInfo {
        index: 9,
        frame_def: "LocalMultiplayerCreate",
        builder_va: 0x6f2a_3a60,
        class_anchor: "CLocalMultiplayerCreate",
        object_size: 0x214,
        ctor_va: 0x6f2a_7be0,
        assert_line: 0x74,
    },
    BuilderInfo {
        index: 10,
        frame_def: "LocalMultiplayerLoad",
        builder_va: 0x6f2a_3c70,
        class_anchor: "CLocalMultiplayerLoad",
        object_size: 0x1d4,
        ctor_va: 0x6f2a_7d40,
        assert_line: 0x5a,
    },
    BuilderInfo {
        index: 11,
        frame_def: "GameChatroom",
        builder_va: 0x6f2a_29c0,
        class_anchor: "CGameChatroom",
        object_size: 0x220,
        ctor_va: 0x6f2a_77d0,
        assert_line: 0x76,
    },
    BuilderInfo {
        index: 12,
        frame_def: "ScoreScreenFrame",
        builder_va: 0x6f2a_39e0,
        class_anchor: "CScoreScreen",
        object_size: 0x290,
        ctor_va: 0x6f2a_8440,
        assert_line: 0x141,
    },
    BuilderInfo {
        index: 13,
        frame_def: "ViewReplayScreen",
        builder_va: 0x6f2a_3760,
        class_anchor: "CViewReplayScreen",
        object_size: 0x304,
        ctor_va: 0x6f2a_8dc0,
        assert_line: 0x59,
    },
    BuilderInfo {
        index: 14,
        frame_def: "LoadSavedGameScreen",
        builder_va: 0x6f2a_2bd0,
        class_anchor: "CLoadSavedGameScreen",
        object_size: 0x318,
        ctor_va: 0x6f2a_7a30,
        assert_line: 0x59,
    },
    BuilderInfo {
        index: 15,
        frame_def: "BattleNetMainFrame",
        builder_va: 0x6f2a_4730,
        class_anchor: "CBattleNetMain",
        object_size: 0x2a8,
        ctor_va: 0x6f2a_6cc0,
        assert_line: 0xd7,
    },
    BuilderInfo {
        index: 16,
        frame_def: "BattleNetChatroom",
        builder_va: 0x6f2a_3bf0,
        class_anchor: "CBattleNetChatroom",
        object_size: 0x1e8,
        ctor_va: 0x6f2a_60f0,
        assert_line: 0x79,
    },
    BuilderInfo {
        index: 17,
        frame_def: "QuickReplayDialog",
        builder_va: 0x6f2a_33e0,
        class_anchor: "CMainMenu",
        object_size: 0x184,
        ctor_va: 0x6f2a_8390,
        assert_line: 0x72,
    },
    BuilderInfo {
        index: 18,
        frame_def: "QuickReplayConfirmDialog",
        builder_va: 0x6f2a_3660,
        class_anchor: "CMainMenu",
        object_size: 0x188,
        ctor_va: 0x6f2a_8320,
        assert_line: 0x8f,
    },
    BuilderInfo {
        index: 19,
        frame_def: "TeamSetup",
        builder_va: 0x6f2a_4520,
        class_anchor: "CTeamSetup",
        object_size: 0x194,
        ctor_va: 0x6f28_90a0,
        assert_line: 0x6b,
    },
    BuilderInfo {
        index: 20,
        frame_def: "PlayerSlot",
        builder_va: 0x6f2a_3ae0,
        class_anchor: "CPlayerSlot",
        object_size: 0x1cc,
        ctor_va: 0x6f28_8f00,
        assert_line: 0xee,
    },
    BuilderInfo {
        index: 21,
        frame_def: "TeamColorMenu",
        builder_va: 0x6f2a_3360,
        class_anchor: "CPlayerSlot",
        object_size: 0x240,
        ctor_va: 0x6f28_9070,
        assert_line: 0x51,
    },
    BuilderInfo {
        index: 22,
        frame_def: "LoadingPlayerSlot",
        builder_va: 0x6f2a_2840,
        class_anchor: "CLoading",
        object_size: 0x17c,
        ctor_va: 0x6f2a_7bb0,
        assert_line: 0x31,
    },
    BuilderInfo {
        index: 23,
        frame_def: "MinimapImage",
        builder_va: 0x6f2a_4400,
        class_anchor: "CMinimapImage",
        object_size: 0x1b0,
        ctor_va: 0x6f0a_2c20,
        assert_line: 0x1d,
    },
];

/// `.h` 锚非严格类名的四屏（E-0013 例外行；实际类名由 E-0064 RTTI 主表闭合其未决）。
pub const ANCHOR_EXCEPTIONS: [u8; 4] = [17, 18, 21, 22];

/// 23 号 MinimapImage 构造包装特殊形态：inline 构造（FUN_6f0a2c20 后直写 vtable，
/// E-0013；其余 23 屏构造包装均为独立 glue 段函数）。
pub const MINIMAP_INLINE_CTOR: u8 = 23;

/// 按枚举取构建器信息。
pub fn builder(index: usize) -> Option<&'static BuilderInfo> {
    BUILDERS.get(index)
}
