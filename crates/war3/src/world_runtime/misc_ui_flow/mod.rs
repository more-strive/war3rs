//! E-0328 非 AI 剩余六族 152/153 native 世界运行态契约与聚合根
//! （2026-12-03 M2-W 纯消费写码窗首发；同日 M2-W 续作窗收口，对局线 R80）。
//!
//! 严格按 `docs/evidence/e0328.md`（§6 契约 M1–M5、§7 勘误 K-1..K-6、未决 U-M1..U-M7）
//! 与双摘要 `evidence/summaries/e0328-misc-ui-flow-{static,emu}.txt` 落码，并引
//! 查库命中的在档邻证（E-0256 §七科技循环伪码、E-0278 荒地写方 `0x6f472160` 体、
//! E-0298 世界界分派器、E-0322 §①战役 64 位位图）：
//! - [`selection`]（**M1**）：同步/本地双选表、12 单位硬上限、`Enable*Select` 三开关与
//!   清选副作用、`GetPlayerSelectable` bit 6、`SyncSelections` 一帧挂起；
//! - [`dialog_text`]（**M1**）：Dialog 扩展（`SetAsync` 0x34 旗、双事件码
//!   `0x8025a`/`0x8025c`）、TimerDialog 速度与 ARGB 打包、`DisplayTextToPlayer`
//!   `0.1*len+3.0` 自动时长、`CCineFilter` 全字段（`TexMapFlags`
//!   `((v&1)<<2)|(v&0xffffffc1)|1`、UV min/max 排序、blend 跳表）、过场 UI 寄存器；
//! - [`world_aux`]（**M2**）：荒地共享寻路格 bit `0x20`、Waygate `'Awrp'` 1..=255 槽
//!   （`floor` 存 / `+0.5f` 格中心读回）、小地图 16 槽环与偏好 `0x38`/`0x39`、
//!   `AddIndicator`/`CreateCorpse`/`ChooseRandom*`/`GetObjectName`/`IsSuspendedXP` 等；
//! - [`tech_upgrade`]（**M4**）：三名科技写读（等级本体在 `TickExecCore.tech_levels`）
//!   与 K-6 无符号钳位；
//! - [`flow_save`]（**M5**）：对局流程/版本/地图标志/作弊/预载/战役解锁，存读档
//!   `0x6f1e2580` 路径安全检查（拒 `".."`/`":"`）与宿主交界事件。
//!
//! M3（数学/串/转换/`ExecuteFunc`）无需世界态：纯函数落
//! [`crate::world_runtime::misc_ui_flow::math_str`]，底层复用 `jass_math`/`softfloat`/
//! `motion_angle` 与 `storm::string_hash_storm_590` 单源。
//!
//! **跨域单一真相**（本聚合根不留副本）：地图旗/游戏速度/队伍数/起始位优先级→
//! `TickExecCore.map_host`；已研究等级→`TickExecCore.tech_levels`；消息区→
//! `TickExecCore.timed_texts`；荒地格集/寻路位→`player_trig_geom`；Dialog 与
//! TimerDialog 主记录→`tick_exec.dialogs`/`timer_dialogs`。

use std::collections::BTreeMap;

pub mod dialog_text;
pub mod flow_save;
pub mod math_str;
pub mod save_path;
pub mod selection;
pub mod tech_upgrade;
pub mod world_aux;

pub use dialog_text::{
    auto_text_duration, cine_blend_mode, cine_tex_map_flags, pack_argb, sort_uv, CineFilterState,
    CinematicSceneRecord, CinematicUiState, DialogExtRecord, DialogExtState, TimerDialogExtRecord,
    UiForceRequest, EVENT_DIALOG_CLICKED_BUTTON, EVENT_DIALOG_CLICKED_DIALOG, INTERFACE_FADEIN,
    INTERFACE_FADEOUT, INTERFACE_HIDDEN, INTERFACE_SHOWN, TEXT_COLOR, TEXT_DURATION_BASE,
    TEXT_DURATION_PER_CHAR,
};
pub use flow_save::{
    apply_map_flag, build_preload_gen_script, crt_float_to_u32_bits, escape_preload_entry,
    game_speed_update, path_is_safe, preload_end_value, preload_gen_path_ok, swap_orc_undead,
    version_compatible, version_supported, version_supported_slot_write,
    version_supported_table_init, version_supported_write_value, write_preload_gen_file,
    CampaignUnlockState, CheatState, FlowState, PreloadGenWriteError, PreloadState, SaveIoEvent,
    SaveIoKind, VersionSupportedSlotGates, BIT_CAMPAIGN_UNLOCKED, BIT_ED_CINEMATIC,
    BIT_OP_CINEMATIC, COPY_SAVE_CAP, DEFAULT_DIFFICULTY, DEFAULT_TUTORIAL_CLEARED,
    EVENT_COPY_SAVE_GAME_A, EVENT_COPY_SAVE_GAME_B, MAP_LOCK_SPEED, MISSION_BIT_LIMIT,
    PRELOAD_DEFAULT_TIMEOUT_MS, PRELOAD_END_EPOCH_BIAS, PRELOAD_END_SCALE, PRELOAD_END_TICK_SCALE,
    PRELOAD_END_U32_FIX, PRELOAD_ENTRY_DEST_GUARD, PRELOAD_ENTRY_SRC_CAP, PRELOAD_GEN_CHANNEL_EOL,
    PRELOAD_GEN_END_FMT, PRELOAD_GEN_FOOTER, PRELOAD_GEN_HEADER, PRELOAD_GEN_ITEM_FMT,
    VERSION_COMPAT_MATRIX, VERSION_SUPPORTED_TABLE_VA, VERSION_SUPPORTED_THRESHOLDS,
};
pub use save_path::{
    custom_saves_gate, dir_exists_eval, existence_dual_eval, file_exists_eval, format_save_root,
    get_file_attributes_wrap, normalize_save_path, path_basename, storm_copy_cap, storm_pack_cap,
    strip_extension_inplace, FileAttributesResult, NormalizedSavePaths, OverrideMapPathBuffer,
    PathNormContext, SaveRootBranch, DAT_OVERRIDE_MAP_PATH_VA, FILE_ATTRIBUTE_DIRECTORY,
    FN_BASENAME, FN_CUSTOM_SAVES_GATE, FN_DIR_EXISTS, FN_FILE_EXISTS, FN_GET_FILE_ATTRIBUTES,
    FN_OVERRIDE_MAP_PATH_GET, FN_OVERRIDE_MAP_PATH_SET, FN_PROFILE_NAME_GET, FN_SAVE_ROOT_FORMAT,
    FN_STRIP_EXTENSION_INPLACE, FN_WORK_DIR_PREFIX, IAT_GET_FILE_ATTRIBUTES_A,
    INVALID_FILE_ATTRIBUTES, NULL_PATH_ASSERT_CODE, PATH_BUF_CAP, STORM_IAT_STUBS,
};
pub use selection::{
    SelectToggles, SelectionState, SelectionTable, SELECTION_HARD_CAP, SYNC_REALIZE_SLOTS,
};
pub use tech_upgrade::{
    clamp_upgrade_progress, tech_count_flags, TechLevelTable, TechResearchedState, FOURCC_AUNP,
    UPGRADE_PROGRESS_CLAMP,
};
pub use world_aux::{
    blight_cell_aligned, blight_cell_of, blight_disc_cells, corpse_facing_rad, creep_candidate,
    is_suspended_xp, object_name_or_default, range_index_pick, strip_extension, CorpseRecord,
    IndicatorRecord, MinimapPing, MinimapState, MiscWorldState, WaygateEntry, WaygateTable,
    ALT_MINIMAP_ICON_WIDTH, BLIGHT_HALF_STEP, BLIGHT_STEP, CELL_CENTER_HALF, DEFAULT_OBJECT_NAME,
    DEG2RAD_CORPSE, FOURCC_AWRP, HERO_ID_TOP_RANGE, INDICATOR_SLOTS, MINIMAP_RING_SLOTS,
    PREF_ALLY_COLOR_FILTER, PREF_CREEP_CAMP_FILTER, START_LOC_PRIO_LIMIT, UNIT_FLAG_ILLUSION,
    UNIT_FLAG_RESOURCE, WAYGATE_SLOT_MAX,
};

/// 静态探针摘要 SHA-256（`evidence/summaries/e0328-misc-ui-flow-static.txt`，69/69）。
pub const E0328_STATIC_SUMMARY_SHA256: &str =
    "fc0e1514d574f8ebf26191c2b5ca532620ebf877fd7c261f665cc2f90ef98c28";
/// 真字节执行探针摘要 SHA-256（`evidence/summaries/e0328-misc-ui-flow-emu.txt`，98/98）。
pub const E0328_EMU_SUMMARY_SHA256: &str =
    "de1d5af31cc93ceac0fb4b9e26f4fedde2d9edf62c31549a6bb37d26b666f3ed";
/// 增补一静态摘录 SHA-256（`evidence/summaries/e0328-supp1-static-asm.txt`，15/15：
/// 盘上常量、CRT BSS 浮点常量初始化器、三调用点算术通道、荒地格映射线索）。
pub const E0328_SUPP1_STATIC_SUMMARY_SHA256: &str =
    "f575bc11e911fba426530c5112fe164f6ee3c17d34989d91f5b3ee6c53ff5938";
/// 增补一真字节执行探针摘要 SHA-256（`evidence/summaries/e0328-supp1-sse-crt-emu.txt`，
/// 52/52：`FTOUI-01..17`/`PRE-01..11`/`TXT-01..13`/`CORPSE-01..11`）。
pub const E0328_SUPP1_EMU_SUMMARY_SHA256: &str =
    "546eecaa952cd3c37160bb7e2dee2062aa6852964f9a1e480b00432155934e71";

/// 六族缺口集合 SHA-1 锚（`e0328-misc-ui-flow-static.txt` §1）。
pub const FAMILY_SHA1: [(&str, &str); 6] = [
    ("选择", "6b4018be89b6ad78ec4813391a6d63b3cdbd9904"),
    ("对话/文本", "fafa25b12dfd43e3e0573d158cd3b7aa309f3d6c"),
    ("科技升级", "8d01c130e8045a356077098d6756a8bac61ddcae"),
    (
        "地图标志/作弊/预载",
        "9b9e7e76af541db96bf6ac469cd28886ce7a03cf",
    ),
    (
        "对局流程/存读档",
        "ae802f84b281909156a6660bd6789bf6cb2c2379",
    ),
    (
        "其他（基础类型/句柄/杂项）",
        "1c7fdab0ce270d08f273b879b263e643eeeb93c3",
    ),
];
/// 合计锚：`common.j` 152 名与全表 153 名（含非 `common.j` 的 `DialogSetAsync`）。
pub const TOTAL_COMMON_J_SHA1: &str = "c0e950c362f74d2dcb002d2a090be5d76cbbe02e";
pub const TOTAL_FULL_SHA1: &str = "70759385601a936a6ef920b2b741e516562a4f35";

/// 契约分组（M1–M5 内部分面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum E0328Group {
    /// M1 选择。
    Select,
    /// M1 对话/文本（含电影滤镜与过场 UI）。
    DialogText,
    /// M4 科技升级。
    Tech,
    /// M5 地图标志/作弊/预载。
    MapFlagCheat,
    /// M5 对局流程/存读档。
    FlowSave,
    /// M2 世界辅助交互 / M1 滤镜 / M3 数学串 / M5 战役解锁（「其他」族内分面）。
    Other,
    /// 「其他」族内的细分子面（仅用于落码归属注记，不参与族统计）。
    OtherMath,
    OtherString,
    OtherWorldAux,
    OtherCine,
    OtherCampaign,
    OtherFlowExtra,
}

/// 153 名权威元数据条目。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct E0328NativeSpec {
    pub name: &'static str,
    pub fn_va: u32,
    /// 机械族名（镜像 `native_coverage_audit_e0211::family()`）。
    pub family: &'static str,
    pub group: E0328Group,
    /// `true`＝非 `common.j` 声明（仅 `DialogSetAsync`）。
    pub non_common_j: bool,
}

const SELECT: &str = "选择";
const DIALOG: &str = "对话/文本";
const TECH: &str = "科技升级";
const MAPFLAG: &str = "地图标志/作弊/预载";
const FLOW: &str = "对局流程/存读档";
const OTHER: &str = "其他（基础类型/句柄/杂项）";

macro_rules! spec {
    ($name:literal, $va:expr, $fam:ident, $grp:ident) => {
        E0328NativeSpec {
            name: $name,
            fn_va: $va,
            family: $fam,
            group: E0328Group::$grp,
            non_common_j: false,
        }
    };
}

/// E-0328 全部 153 名入口权威表（与 `e0328-misc-ui-flow-static.txt` §1 逐条对齐）。
pub const E0328_NATIVES: &[E0328NativeSpec] = &[
    // ---- 选择 10（M1）----
    spec!("ClearSelection", 0x6f1d_b310, SELECT, Select),
    spec!("EnableDragSelect", 0x6f1d_ff40, SELECT, Select),
    spec!("EnablePreSelect", 0x6f1d_ffd0, SELECT, Select),
    spec!("EnableSelect", 0x6f1d_fff0, SELECT, Select),
    spec!("ForceCampaignSelectScreen", 0x6f1e_0ca0, SELECT, Select),
    spec!("GetPlayerSelectable", 0x6f1e_3fc0, SELECT, Select),
    spec!("GroupEnumUnitsSelected", 0x6f1e_6bf0, SELECT, Select),
    spec!("IsUnitSelected", 0x6f1e_8c40, SELECT, Select),
    spec!("SelectUnit", 0x6f1f_3d10, SELECT, Select),
    spec!("SyncSelections", 0x6f1f_88a0, SELECT, Select),
    // ---- 对话/文本 14（M1；DialogSetAsync 非 common.j）----
    spec!("ClearTextMessages", 0x6f1d_b520, DIALOG, DialogText),
    spec!("DestroyTimerDialog", 0x6f1d_f7b0, DIALOG, DialogText),
    spec!("DialogClear", 0x6f1d_fa40, DIALOG, DialogText),
    spec!("DialogDestroy", 0x6f1d_fb50, DIALOG, DialogText),
    E0328NativeSpec {
        name: "DialogSetAsync",
        fn_va: 0x6f1d_fbc0,
        family: DIALOG,
        group: E0328Group::DialogText,
        non_common_j: true,
    },
    spec!("DisplayLoadDialog", 0x6f1d_fcc0, DIALOG, DialogText),
    spec!("DisplayTextToPlayer", 0x6f1d_fce0, DIALOG, DialogText),
    spec!("GetClickedDialog", 0x6f1e_1d20, DIALOG, DialogText),
    spec!("IsTimerDialogDisplayed", 0x6f1e_8470, DIALOG, DialogText),
    spec!("SetCineFilterTexture", 0x6f1f_47f0, DIALOG, DialogText),
    spec!("SetIntroShotText", 0x6f1f_5b20, DIALOG, DialogText),
    spec!("TimerDialogSetSpeed", 0x6f1f_8e30, DIALOG, DialogText),
    spec!("TimerDialogSetTimeColor", 0x6f1f_8e60, DIALOG, DialogText),
    spec!("TimerDialogSetTitleColor", 0x6f1f_8ef0, DIALOG, DialogText),
    // ---- 科技升级 4（M4）----
    spec!("AddPlayerTechResearched", 0x6f1d_a190, TECH, Tech),
    spec!("GetPlayerTechCount", 0x6f1e_4190, TECH, Tech),
    spec!("SetPlayerTechResearched", 0x6f1f_6440, TECH, Tech),
    spec!("UnitSetUpgradeProgress", 0x6f1f_b2d0, TECH, Tech),
    // ---- 地图标志/作弊/预载 11（M5）----
    spec!("Cheat", 0x6f1d_afe0, MAPFLAG, MapFlagCheat),
    spec!("Preload", 0x6f1f_2020, MAPFLAG, MapFlagCheat),
    spec!("PreloadEnd", 0x6f1f_2050, MAPFLAG, MapFlagCheat),
    spec!("PreloadEndEx", 0x6f1f_20a0, MAPFLAG, MapFlagCheat),
    spec!("PreloadGenClear", 0x6f1f_20f0, MAPFLAG, MapFlagCheat),
    spec!("PreloadGenEnd", 0x6f1f_2110, MAPFLAG, MapFlagCheat),
    spec!("PreloadGenStart", 0x6f1f_2140, MAPFLAG, MapFlagCheat),
    spec!("PreloadRefresh", 0x6f1f_2160, MAPFLAG, MapFlagCheat),
    spec!("PreloadStart", 0x6f1f_2170, MAPFLAG, MapFlagCheat),
    spec!(
        "SetCineFilterTexMapFlags",
        0x6f1f_47b0,
        MAPFLAG,
        MapFlagCheat
    ),
    spec!("SetMapFlag", 0x6f1f_5ec0, MAPFLAG, MapFlagCheat),
    // ---- 对局流程/存读档 19（M5）----
    spec!("CopySaveGame", 0x6f1d_b9f0, FLOW, FlowSave),
    spec!("DisableRestartMission", 0x6f1d_fc30, FLOW, FlowSave),
    spec!("DoNotSaveReplay", 0x6f1d_fee0, FLOW, FlowSave),
    spec!("EndGame", 0x6f1e_0100, FLOW, FlowSave),
    spec!("GetGameDifficulty", 0x6f1e_2760, FLOW, FlowSave),
    spec!("GetGamePlacement", 0x6f1e_2770, FLOW, FlowSave),
    spec!("GetSaveBasicFilename", 0x6f1e_4920, FLOW, FlowSave),
    spec!("IsGameTypeSupported", 0x6f1e_7aa0, FLOW, FlowSave),
    spec!("LoadGame", 0x6f1f_0630, FLOW, FlowSave),
    spec!("PauseGame", 0x6f1f_1ad0, FLOW, FlowSave),
    spec!("ReloadGame", 0x6f1f_2c20, FLOW, FlowSave),
    spec!("RemoveSaveDirectory", 0x6f1f_2e10, FLOW, FlowSave),
    spec!("RenameSaveDirectory", 0x6f1f_3010, FLOW, FlowSave),
    spec!("RestartGame", 0x6f1f_31e0, FLOW, FlowSave),
    spec!("SaveGame", 0x6f1f_36d0, FLOW, FlowSave),
    spec!("SaveGameExists", 0x6f1f_37c0, FLOW, FlowSave),
    spec!("SetGameDifficulty", 0x6f1f_5680, FLOW, FlowSave),
    spec!("SetGameSpeed", 0x6f1f_56c0, FLOW, FlowSave),
    spec!("SetGameTypeSupported", 0x6f1f_56e0, FLOW, FlowSave),
    // ---- 其他 95（M2 世界辅助 / M1 滤镜与过场 / M3 数学串 / M5 战役）----
    spec!("Acos", 0x6f1d_9b90, OTHER, OtherMath),
    spec!("AddIndicator", 0x6f1d_9e10, OTHER, OtherWorldAux),
    spec!("AddResourceAmount", 0x6f1d_a1f0, OTHER, OtherWorldAux),
    spec!("Asin", 0x6f1d_a810, OTHER, OtherMath),
    spec!("Atan", 0x6f1d_a8d0, OTHER, OtherMath),
    spec!("ChangeLevel", 0x6f1d_afa0, OTHER, OtherFlowExtra),
    spec!("ChooseRandomCreep", 0x6f1d_b0a0, OTHER, OtherWorldAux),
    spec!("ChooseRandomNPBuilding", 0x6f1d_b100, OTHER, OtherWorldAux),
    spec!("CreateCorpse", 0x6f1d_dab0, OTHER, OtherWorldAux),
    spec!("Deg2Rad", 0x6f1d_f360, OTHER, OtherMath),
    spec!("DestroyFilter", 0x6f1d_f5d0, OTHER, OtherWorldAux),
    spec!("DisplayCineFilter", 0x6f1d_fc90, OTHER, OtherCine),
    spec!(
        "EnableMinimapFilterButtons",
        0x6f1d_ff60,
        OTHER,
        OtherWorldAux
    ),
    spec!("EnableOcclusion", 0x6f1d_ffa0, OTHER, OtherWorldAux),
    spec!("EnableUserControl", 0x6f1e_0030, OTHER, OtherCine),
    spec!("EnableUserUI", 0x6f1e_0060, OTHER, OtherCine),
    spec!("EndCinematicScene", 0x6f1e_00e0, OTHER, OtherCine),
    spec!("ExecuteFunc", 0x6f1e_0650, OTHER, OtherString),
    spec!("ForceCinematicSubtitles", 0x6f1e_0cd0, OTHER, OtherCine),
    spec!("ForceEnumAllies", 0x6f1e_0d10, OTHER, OtherWorldAux),
    spec!("ForceEnumEnemies", 0x6f1e_0d50, OTHER, OtherWorldAux),
    spec!("ForceUICancel", 0x6f1e_0e80, OTHER, OtherCine),
    spec!("ForceUIKey", 0x6f1e_0f00, OTHER, OtherCine),
    spec!("GetAllyColorFilterState", 0x6f1e_1680, OTHER, OtherWorldAux),
    spec!("GetAttacker", 0x6f1e_16b0, OTHER, OtherWorldAux),
    spec!("GetClickedButton", 0x6f1e_1cd0, OTHER, OtherWorldAux),
    spec!("GetConstructedStructure", 0x6f1e_1d90, OTHER, OtherWorldAux),
    spec!("GetCreatureDensity", 0x6f1e_1e60, OTHER, OtherWorldAux),
    spec!("GetCreepCampFilterState", 0x6f1e_1e70, OTHER, OtherWorldAux),
    spec!("GetDefaultDifficulty", 0x6f1e_1f10, OTHER, OtherCampaign),
    spec!("GetFoodMade", 0x6f1e_2560, OTHER, OtherWorldAux),
    spec!("GetFoodUsed", 0x6f1e_2570, OTHER, OtherWorldAux),
    spec!("GetObjectName", 0x6f1e_34a0, OTHER, OtherWorldAux),
    spec!("GetRescuer", 0x6f1e_4630, OTHER, OtherWorldAux),
    spec!("GetResearched", 0x6f1e_46b0, OTHER, OtherWorldAux),
    spec!("GetResourceDensity", 0x6f1e_4800, OTHER, OtherWorldAux),
    spec!("GetStartLocPrio", 0x6f1e_55a0, OTHER, OtherWorldAux),
    spec!("GetStartLocPrioSlot", 0x6f1e_55d0, OTHER, OtherWorldAux),
    spec!("GetTeams", 0x6f1e_5910, OTHER, OtherWorldAux),
    spec!("GetWorldBounds", 0x6f1e_6810, OTHER, OtherWorldAux),
    spec!("I2R", 0x6f1e_7230, OTHER, OtherMath),
    spec!("I2S", 0x6f1e_7250, OTHER, OtherString),
    spec!("IsCineFilterDisplayed", 0x6f1e_7820, OTHER, OtherCine),
    spec!("IsPointBlighted", 0x6f1e_8250, OTHER, OtherWorldAux),
    spec!("IsSuspendedXP", 0x6f1e_83e0, OTHER, OtherWorldAux),
    spec!("PingMinimap", 0x6f1f_1bd0, OTHER, OtherWorldAux),
    spec!("PingMinimapEx", 0x6f1f_1c30, OTHER, OtherWorldAux),
    spec!("PlayCinematic", 0x6f1f_1d90, OTHER, OtherCine),
    spec!("PlayModelCinematic", 0x6f1f_1db0, OTHER, OtherCine),
    spec!("Pow", 0x6f1f_1f70, OTHER, OtherMath),
    spec!("R2I", 0x6f1f_2710, OTHER, OtherMath),
    spec!("R2S", 0x6f1f_2720, OTHER, OtherString),
    spec!("R2SW", 0x6f1f_2760, OTHER, OtherString),
    spec!("Rad2Deg", 0x6f1f_27f0, OTHER, OtherMath),
    spec!("RemoveAllGuardPositions", 0x6f1f_2c80, OTHER, OtherWorldAux),
    spec!("RemoveGuardPosition", 0x6f1f_2ce0, OTHER, OtherWorldAux),
    spec!("S2I", 0x6f1f_33c0, OTHER, OtherString),
    spec!("S2R", 0x6f1f_33f0, OTHER, OtherString),
    spec!("SetAllyColorFilterState", 0x6f1f_3e80, OTHER, OtherWorldAux),
    spec!("SetAltMinimapIcon", 0x6f1f_3eb0, OTHER, OtherWorldAux),
    spec!("SetBlight", 0x6f1f_3f20, OTHER, OtherWorldAux),
    spec!("SetBlightPoint", 0x6f1f_3fe0, OTHER, OtherWorldAux),
    spec!("SetCampaignAvailable", 0x6f1f_4350, OTHER, OtherCampaign),
    spec!("SetCampaignMenuRace", 0x6f1f_4380, OTHER, OtherCampaign),
    spec!("SetCampaignMenuRaceEx", 0x6f1f_43b0, OTHER, OtherCampaign),
    spec!("SetCineFilterBlendMode", 0x6f1f_43d0, OTHER, OtherCine),
    spec!("SetCineFilterDuration", 0x6f1f_4470, OTHER, OtherCine),
    spec!("SetCineFilterEndColor", 0x6f1f_4490, OTHER, OtherCine),
    spec!("SetCineFilterEndUV", 0x6f1f_4590, OTHER, OtherCine),
    spec!("SetCineFilterStartColor", 0x6f1f_4620, OTHER, OtherCine),
    spec!("SetCineFilterStartUV", 0x6f1f_4720, OTHER, OtherCine),
    spec!("SetCinematicScene", 0x6f1f_4860, OTHER, OtherCine),
    spec!("SetCreatureDensity", 0x6f1f_48c0, OTHER, OtherWorldAux),
    spec!("SetCreepCampFilterState", 0x6f1f_48e0, OTHER, OtherWorldAux),
    spec!("SetDefaultDifficulty", 0x6f1f_4980, OTHER, OtherCampaign),
    spec!("SetEdCinematicAvailable", 0x6f1f_4ce0, OTHER, OtherCampaign),
    spec!("SetIntroShotModel", 0x6f1f_5b00, OTHER, OtherCine),
    spec!("SetMissionAvailable", 0x6f1f_5f50, OTHER, OtherCampaign),
    spec!("SetOpCinematicAvailable", 0x6f1f_5fd0, OTHER, OtherCampaign),
    spec!("SetRandomSeed", 0x6f1f_64b0, OTHER, OtherMath),
    spec!("SetResourceDensity", 0x6f1f_6630, OTHER, OtherWorldAux),
    spec!("SetTutorialCleared", 0x6f1f_70d0, OTHER, OtherCampaign),
    spec!("ShowInterface", 0x6f1f_7e20, OTHER, OtherCine),
    spec!("StringCase", 0x6f1f_83e0, OTHER, OtherString),
    spec!("StringHash", 0x6f1f_8470, OTHER, OtherString),
    spec!("StringLength", 0x6f1f_8490, OTHER, OtherString),
    spec!("SubString", 0x6f1f_8770, OTHER, OtherString),
    spec!("Tan", 0x6f1f_8ac0, OTHER, OtherMath),
    spec!("VersionCompatible", 0x6f1f_b6c0, OTHER, OtherCampaign),
    spec!("VersionSupported", 0x6f1f_b6e0, OTHER, OtherCampaign),
    spec!("WaygateActivate", 0x6f1f_b750, OTHER, OtherWorldAux),
    spec!("WaygateGetDestinationX", 0x6f1f_b790, OTHER, OtherWorldAux),
    spec!("WaygateGetDestinationY", 0x6f1f_b7e0, OTHER, OtherWorldAux),
    spec!("WaygateIsActive", 0x6f1f_b830, OTHER, OtherWorldAux),
    spec!("WaygateSetDestination", 0x6f1f_b870, OTHER, OtherWorldAux),
];

/// E-0328 世界运行态聚合根（`TickExecCore.misc_ui_flow`）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MiscUiFlowState {
    pub selection: SelectionState,
    pub dialog_ext: DialogExtState,
    /// TimerDialog 扩展（键=timerdialog 句柄）。
    pub timer_dialogs: BTreeMap<i32, TimerDialogExtRecord>,
    pub cine: CineFilterState,
    pub cine_ui: CinematicUiState,
    pub minimap: MinimapState,
    pub world: MiscWorldState,
    pub waygates: WaygateTable,
    pub tech: TechResearchedState,
    pub flow: FlowState,
    pub campaign: CampaignUnlockState,
    pub preload: PreloadState,
    pub cheat: CheatState,
    /// 存读档宿主交界事件序。
    pub save_io: Vec<SaveIoEvent>,
    /// `ExecuteFunc(name)` 请求（符号表查名在宿主 VM 侧——命中才开独立无参
    /// 线程，缺失静默；桥只登记请求，由宿主排空）。
    pub execute_func_requests: Vec<String>,
}

impl MiscUiFlowState {
    pub fn new() -> Self {
        Self::default()
    }
}
