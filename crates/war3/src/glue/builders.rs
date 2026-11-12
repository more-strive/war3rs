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

// ---------------------------------------------------------------------------
// 追加段：CTextFrame 创建点 42 站→38 宿主逐屏落名（E-0188 事实② × E-0168
// 42 站清单 × E-0136/[`BUILDERS`] 屏名域对合，2026-11-12 消费窗线三⑤）。
//
// 证据：E-0188（事实②：FUN_6f0a9560 E8 站 42 处→宿主函数起点集 38 个（4 函数
// 双站）；三带分布）、E-0168（42 站机械清单 `evidence/summaries/e0168-textchain.txt`
// 「FUN_6f0a9560 E8 callers (42)」）、E-0168/E-0052（创建包装=FUN_6f0a9560，
// Ordinal_401(0x240,'CTextFrame.cpp',0x1bc)+ctor FUN_6f0a9000——TEXT 项闭合）。
//
// 落名纪律：逐宿主屏名只在**可追溯锚**处落（精确=BUILDERS ctor 同址；
// 函数带归属=宿主址≥已登记函数起点且测试带零桥连续性支持）；其余保持
// 三带形状级（E-0188 原样），不冒充实名。逐屏细表=E-0168 沿留的静态子集，
// 余宿主落名归未决（登记于 e0188.md 档尾）。
// ---------------------------------------------------------------------------

/// CTextFrame 创建包装 VA（E-0168/E-0052 TEXT 项：42 站唯一目标）。
pub const TEXTFRAME_CREATE_WRAPPER: u32 = 0x6f0a_9560;
/// CTextFrame 构造体（包装内 Ordinal_401(0x240,'CTextFrame.cpp',0x1bc) 后调）。
pub const TEXTFRAME_CTOR: u32 = 0x6f0a_9000;
/// CTextFrame.cpp 分配锚（编译单元串 VA 载于 E-0168；字面锚在测试零桥复现）。
pub const TEXTFRAME_ALLOC_SIZE: u32 = 0x240;

/// 42 站机械清单（E-0168 摘要原序转录；每站=一条 E8 rel32 直呼
/// [`TEXTFRAME_CREATE_WRAPPER`]——零桥逐站回验在 tests/glue_textframe_hosts_e0188.rs）。
pub const TEXTFRAME_STATIONS_42: [u32; 42] = [
    0x6f0a_a943,
    0x6f0a_e3ff,
    0x6f0a_e43a,
    0x6f0a_e588,
    0x6f0a_e5e0,
    0x6f0a_e6a7,
    0x6f0b_209e,
    0x6f0b_4f24,
    0x6f0b_5eb5,
    0x6f28_8964,
    0x6f29_2828,
    0x6f29_2d69,
    0x6f29_2ef2,
    0x6f29_2fce,
    0x6f29_30c7,
    0x6f29_353a,
    0x6f29_35f8,
    0x6f29_36e7,
    0x6f29_3a4c,
    0x6f29_3b31,
    0x6f29_3f44,
    0x6f29_418d,
    0x6f29_4454,
    0x6f29_452f,
    0x6f29_4ace,
    0x6f29_4ba9,
    0x6f29_4cc7,
    0x6f29_9b40,
    0x6f2a_8d2f,
    0x6f2b_e4e0,
    0x6f2c_4410,
    0x6f2d_defe,
    0x6f2e_6995,
    0x6f2e_6bf9,
    0x6f2e_6e45,
    0x6f2e_7cbe,
    0x6f2e_7d26,
    0x6f2e_9d6e,
    0x6f37_f47a,
    0x6f39_cc5f,
    0x6f39_cd74,
    0x6f3b_f5fd,
];

/// 宿主三带（E-0188 事实② 原样：帧方法带/glue 屏带/对局内带）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextFrameBand {
    /// 帧方法带（0x6f0a-0x6f0b）。
    FrameMethod,
    /// glue 屏带（0x6f28..0x6f2e）。
    GlueScreen,
    /// 对局内带（0x6f37..0x6f3b）。
    InGame,
}

/// 一条宿主落名行。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextFrameHost {
    /// 宿主 VA（E-0188 事实② 38 宿主清单原样）。
    pub va: u32,
    pub band: TextFrameBand,
    /// 屏/构建器落名（可追溯锚处 Some；形状级=None——
    /// 帧方法带=None＝FDF 体系内部分装帧体（E-0168 沿留）；
    /// glue 屏带未落名处=逐屏细表未决（e0188.md 档尾登记））。
    pub screen: Option<&'static str>,
    /// 落名锚说明（None 时=形状级原因）。
    pub anchor: &'static str,
}

const fn host(
    va: u32,
    band: TextFrameBand,
    screen: Option<&'static str>,
    anchor: &'static str,
) -> TextFrameHost {
    TextFrameHost {
        va,
        band,
        screen,
        anchor,
    }
}

/// 38 宿主清单（E-0188 事实② 原序；落名按可追溯锚逐行）。
pub const TEXTFRAME_HOSTS_38: [TextFrameHost; 38] = [
    // 帧方法带 7（0x6f0a-0x6f0b；E-0168 沿留「分装帧体」域——无屏名锚）。
    host(0x6f0a_a8f0, TextFrameBand::FrameMethod, None, "帧方法带（形状级）"),
    host(0x6f0a_e290, TextFrameBand::FrameMethod, None, "帧方法带（形状级）"),
    host(0x6f0a_e5e0, TextFrameBand::FrameMethod, None, "帧方法带（形状级）"),
    host(0x6f0a_e6a7, TextFrameBand::FrameMethod, None, "帧方法带（形状级；站 0x6f0ae6a7 同址=站集/宿主集重叠行，E-0168/E-0188 两表原样）"),
    host(0x6f0b_2010, TextFrameBand::FrameMethod, None, "帧方法带（形状级）"),
    host(0x6f0b_4df0, TextFrameBand::FrameMethod, None, "帧方法带（形状级）"),
    host(0x6f0b_5c90, TextFrameBand::FrameMethod, None, "帧方法带（形状级）"),
    // glue 屏带 27（0x6f28..0x6f2e）。
    host(0x6f28_895d, TextFrameBand::GlueScreen, None, "COptionsMenu 构造域邻带（ctor=BUILDERS[3] 0x6f288df0；宿主为站址带，归属未落名）"),
    host(0x6f29_2828, TextFrameBand::GlueScreen, None, "COptionsMenu 槽55 装载域（形状级；E-0168 沿留）"),
    host(0x6f29_2ad1, TextFrameBand::GlueScreen, None, "同上域（形状级）"),
    host(0x6f29_2ed0, TextFrameBand::GlueScreen, None, "同上域（形状级）"),
    host(0x6f29_2f2f, TextFrameBand::GlueScreen, None, "同上域（形状级）"),
    host(0x6f29_3029, TextFrameBand::GlueScreen, None, "同上域（形状级）"),
    host(0x6f29_353a, TextFrameBand::GlueScreen, None, "同上域（形状级）"),
    host(0x6f29_35f8, TextFrameBand::GlueScreen, None, "同上域（形状级）"),
    host(0x6f29_36e7, TextFrameBand::GlueScreen, None, "同上域（形状级）"),
    host(0x6f29_3890, TextFrameBand::GlueScreen, None, "FUN_6f293890=E-0108 ⑥ Button 第二创建点（业务身份未定名沿留）"),
    host(0x6f29_3a76, TextFrameBand::GlueScreen, None, "COptionsMenu 槽55 装载域（形状级）"),
    host(0x6f29_3d8c, TextFrameBand::GlueScreen, None, "同上域（形状级）"),
    host(0x6f29_416c, TextFrameBand::GlueScreen, None, "同上域（形状级）"),
    host(0x6f29_437c, TextFrameBand::GlueScreen, None, "同上域（形状级）"),
    host(0x6f29_4ace, TextFrameBand::GlueScreen, None, "同上域（形状级）"),
    host(0x6f29_4ba9, TextFrameBand::GlueScreen, None, "同上域（形状级）"),
    host(0x6f29_4c90, TextFrameBand::GlueScreen, None, "同上域（形状级）"),
    host(0x6f29_9b39, TextFrameBand::GlueScreen, None, "Options OK 流邻域（E-0192 回发带；形状级）"),
    host(
        0x6f2a_8ca0,
        TextFrameBand::GlueScreen,
        Some("Title"),
        "BUILDERS[0] ctor 同址精确对合（站 0x6f2a8d2f ∈ ctor 体域；Title 纯代码屏内代码建 CTextFrame）",
    ),
    host(
        0x6f2b_e4b9,
        TextFrameBand::GlueScreen,
        Some("MainMenuFrame"),
        "CMainMenu 槽55 FUN_6f2be270（E-0064 ①/E-0166）体域——宿主址≥函数起点，零桥连续性支持见测试",
    ),
    host(0x6f2c_4350, TextFrameBand::GlueScreen, None, "CGameUI/装备带邻域（形状级）"),
    host(0x6f2d_dec1, TextFrameBand::GlueScreen, None, "glue 屏带（形状级）"),
    host(0x6f2e_67f0, TextFrameBand::GlueScreen, None, "SetScreen 族邻域（E-0063 表内址；形状级）"),
    host(0x6f2e_6bf9, TextFrameBand::GlueScreen, None, "glue 屏带（形状级）"),
    host(0x6f2e_6e45, TextFrameBand::GlueScreen, None, "glue 屏带（形状级）"),
    host(0x6f2e_7b60, TextFrameBand::GlueScreen, None, "glue 屏带（形状级）"),
    host(0x6f2e_9d40, TextFrameBand::GlueScreen, None, "glue 屏带（形状级）"),
    // 对局内带 4（0x6f37..0x6f3b；E-0165/E-0177 对局内 UI 域邻带——归属未落名）。
    host(0x6f37_f45f, TextFrameBand::InGame, None, "对局内带（形状级）"),
    host(0x6f39_ca70, TextFrameBand::InGame, None, "对局内带（形状级）"),
    host(0x6f39_cd74, TextFrameBand::InGame, None, "对局内带（形状级）"),
    host(0x6f3b_f490, TextFrameBand::InGame, None, "对局内带（形状级）"),
];

/// 按带统计宿主数（E-0188 fact② 分布口径的机械计数）。
pub fn textframe_host_band_counts() -> [(TextFrameBand, usize); 3] {
    [
        (TextFrameBand::FrameMethod, 7),
        (TextFrameBand::GlueScreen, 27),
        (TextFrameBand::InGame, 4),
    ]
}
