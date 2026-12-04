//! native 注册面（体级已闭包子集，锚=NATIVE_TABLE fn_va 机械提取）。

use super::*;

// ===== native 注册面 =====

/// 拒因文案（具名条目与通用回落共用；测试断言锚）。
pub const WHAT_WORLD_FRAME: &str =
    "世界帧执行域管辖（GameTick 泵/定时器四族/触发器域——E-0231）：独立执行域不接主世界帧";
/// 触发器对象域（E-0211 增补M）=世界帧执行域（tick_exec）分派面。
pub const WHAT_TRIGGER_DOMAIN: &str = "触发器对象域（E-0211 增补M）归属世界帧执行域：独立域不分派";
/// 单位/战斗/命令红线（无体级证据，禁实现）。
pub const WHAT_UNIT_REDLINE: &str = "单位/战斗/命令域无体级证据（战斗/寻路/AI/移动红线——禁实现）";
/// 槽23 共享销毁链体未转录（FUN_6f0385d0）。
pub const WHAT_DESTROY_BODY: &str = "槽23 共享销毁链体未转录（FUN_6f0385d0）";
/// elapsed 计算体未取（FUN_6f2148d0）。
pub const WHAT_ELAPSED_BODY: &str = "elapsed 计算体未取（FUN_6f2148d0）";
/// 通用回落：表内名但不在独立域闭合法面。
pub const WHAT_NOT_IN_SURFACE: &str =
    "不在独立域闭包 native 面（引擎表 fn 在档，体未取证/未转录——E-0211 面2 静态契约）";

/// Convert* 恒等族块界（增补T：块界内 44 体全 `return param_1`）。
pub const CONVERT_BLOCK_LO: u32 = 0x6f1d_b6d0;
/// 块尾开区间（0x6f1db9f0=CopySaveGame，非本族）。
pub const CONVERT_BLOCK_HI: u32 = 0x6f1d_b9f0;

/// 恒等族 44 名（按 VA 升序——块内 0x10 对齐；机械提取自 NATIVE_TABLE
/// fn_va∈块界行集，sig 全 `(I)H*;`）。
const CONVERT_IDENTITY_NAMES: &[&str] = &[
    "ConvertAIDifficulty",
    "ConvertAllianceType",
    "ConvertAttackType",
    "ConvertBlendMode",
    "ConvertCameraField",
    "ConvertDamageType",
    "ConvertDialogEvent",
    "ConvertEffectType",
    "ConvertFGameState",
    "ConvertFogState",
    "ConvertGameDifficulty",
    "ConvertGameEvent",
    "ConvertGameSpeed",
    "ConvertGameType",
    "ConvertIGameState",
    "ConvertItemType",
    "ConvertLimitOp",
    "ConvertMapControl",
    "ConvertMapDensity",
    "ConvertMapFlag",
    "ConvertMapSetting",
    "ConvertMapVisibility",
    "ConvertPathingType",
    "ConvertPlacement",
    "ConvertPlayerColor",
    "ConvertPlayerEvent",
    "ConvertPlayerGameResult",
    "ConvertPlayerScore",
    "ConvertPlayerSlotState",
    "ConvertPlayerState",
    "ConvertPlayerUnitEvent",
    "ConvertRace",
    "ConvertRacePref",
    "ConvertRarityControl",
    "ConvertSoundType",
    "ConvertStartLocPrio",
    "ConvertTexMapFlags",
    "ConvertUnitEvent",
    "ConvertUnitState",
    "ConvertUnitType",
    "ConvertVersion",
    "ConvertVolumeGroup",
    "ConvertWeaponType",
    "ConvertWidgetEvent",
];

/// native 实现分派臂。
pub(super) enum NativeImpl {
    GetHandleId,
    ConvertIdentity,
    CreateGroup,
    Player,
    SetMapName,
    SetMapDescription,
    SetPlayers,
    SetTeams,
    SetGamePlacement,
    DefineStartLocation,
    GetCameraMargin,
    SetCameraBounds,
    SetDayNightModels,
    SetMapMusic,
    /// 具名结构化拒（what+真锚）。
    Unsupported(&'static str),
}

/// 注册面条目（argc/返回槽型=NATIVE_TABLE sig 机械解析同值；va=表 fn_va）。
pub struct NativeSpec {
    pub(super) name: &'static str,
    pub(super) argc: u8,
    /// 返回槽型（0=V nothing）。
    pub(super) ret: u8,
    pub(super) va: u32,
    pub(super) imp: NativeImpl,
}

/// 具名注册面（恒等族另表；线性查——策展子集无热径）。
static MAIN_NATIVES: &[NativeSpec] = &[
    NativeSpec {
        name: "CreateGroup",
        argc: 0,
        ret: slot_kind::HANDLE,
        va: 0x6f1d_e080,
        imp: NativeImpl::CreateGroup,
    },
    NativeSpec {
        name: "CreateTimer",
        argc: 0,
        ret: slot_kind::HANDLE,
        va: 0x6f1d_eab0,
        imp: NativeImpl::Unsupported(WHAT_WORLD_FRAME),
    },
    NativeSpec {
        name: "CreateTrigger",
        argc: 0,
        ret: slot_kind::HANDLE,
        va: 0x6f1d_eda0,
        imp: NativeImpl::Unsupported(WHAT_TRIGGER_DOMAIN),
    },
    NativeSpec {
        name: "CreateUnit",
        argc: 5,
        ret: slot_kind::HANDLE,
        va: 0x6f1d_eef0,
        imp: NativeImpl::Unsupported(WHAT_UNIT_REDLINE),
    },
    NativeSpec {
        name: "DefineStartLocation",
        argc: 3,
        ret: 0,
        va: 0x6f1d_f300,
        imp: NativeImpl::DefineStartLocation,
    },
    NativeSpec {
        name: "DestroyTimer",
        argc: 1,
        ret: 0,
        va: 0x6f1d_f790,
        imp: NativeImpl::Unsupported(WHAT_DESTROY_BODY),
    },
    NativeSpec {
        name: "GetCameraMargin",
        argc: 1,
        ret: slot_kind::REAL,
        va: 0x6f1e_1a20,
        imp: NativeImpl::GetCameraMargin,
    },
    NativeSpec {
        name: "GetExpiredTimer",
        argc: 0,
        ret: slot_kind::HANDLE,
        va: 0x6f1e_2410,
        imp: NativeImpl::Unsupported(WHAT_WORLD_FRAME),
    },
    NativeSpec {
        name: "GetHandleId",
        argc: 1,
        ret: slot_kind::INTEGER,
        va: 0x6f1e_27a0,
        imp: NativeImpl::GetHandleId,
    },
    NativeSpec {
        name: "IssueImmediateOrder",
        argc: 2,
        ret: slot_kind::BOOLEAN,
        va: 0x6f1e_9080,
        imp: NativeImpl::Unsupported(WHAT_UNIT_REDLINE),
    },
    NativeSpec {
        name: "Player",
        argc: 1,
        ret: slot_kind::HANDLE,
        va: 0x6f1f_1e70,
        imp: NativeImpl::Player,
    },
    NativeSpec {
        name: "SetCameraBounds",
        argc: 8,
        ret: 0,
        va: 0x6f1f_4090,
        imp: NativeImpl::SetCameraBounds,
    },
    NativeSpec {
        name: "SetDayNightModels",
        argc: 2,
        ret: 0,
        va: 0x6f1f_4940,
        imp: NativeImpl::SetDayNightModels,
    },
    NativeSpec {
        name: "SetGamePlacement",
        argc: 1,
        ret: 0,
        va: 0x6f1f_56a0,
        imp: NativeImpl::SetGamePlacement,
    },
    NativeSpec {
        name: "SetMapDescription",
        argc: 1,
        ret: 0,
        va: 0x6f1f_5e90,
        imp: NativeImpl::SetMapDescription,
    },
    NativeSpec {
        name: "SetMapMusic",
        argc: 3,
        ret: 0,
        va: 0x6f1f_5ef0,
        imp: NativeImpl::SetMapMusic,
    },
    NativeSpec {
        name: "SetMapName",
        argc: 1,
        ret: 0,
        va: 0x6f1f_5f20,
        imp: NativeImpl::SetMapName,
    },
    NativeSpec {
        name: "SetPlayers",
        argc: 1,
        ret: 0,
        va: 0x6f1f_64a0,
        imp: NativeImpl::SetPlayers,
    },
    NativeSpec {
        name: "SetTeams",
        argc: 1,
        ret: 0,
        va: 0x6f1f_6b70,
        imp: NativeImpl::SetTeams,
    },
    NativeSpec {
        name: "TimerGetElapsed",
        argc: 1,
        ret: slot_kind::REAL,
        va: 0x6f1f_8f50,
        imp: NativeImpl::Unsupported(WHAT_ELAPSED_BODY),
    },
    NativeSpec {
        name: "TimerStart",
        argc: 4,
        ret: 0,
        va: 0x6f1f_8fe0,
        imp: NativeImpl::Unsupported(WHAT_WORLD_FRAME),
    },
    NativeSpec {
        name: "TriggerAddAction",
        argc: 2,
        ret: slot_kind::HANDLE,
        va: 0x6f1f_9010,
        imp: NativeImpl::Unsupported(WHAT_TRIGGER_DOMAIN),
    },
    NativeSpec {
        name: "TriggerRegisterTimerEvent",
        argc: 3,
        ret: slot_kind::HANDLE,
        va: 0x6f1f_9d60,
        imp: NativeImpl::Unsupported(WHAT_WORLD_FRAME),
    },
];

/// 恒等族共用条目（argc/ret=sig 全表 `(I)H*;` 同值；va=块首）。
static CONVERT_SPEC: NativeSpec = NativeSpec {
    name: "Convert*",
    argc: 1,
    ret: slot_kind::HANDLE,
    va: CONVERT_BLOCK_LO,
    imp: NativeImpl::ConvertIdentity,
};

/// 按名查注册面（恒等族名单优先，后具名表）。
pub fn native_spec(name: &str) -> Option<&'static NativeSpec> {
    if CONVERT_IDENTITY_NAMES.contains(&name) {
        return Some(&CONVERT_SPEC);
    }
    MAIN_NATIVES.iter().find(|s| s.name == name)
}
