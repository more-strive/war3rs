//! G10 空上下文分类：124 名 AI 专属 native 在 `[0x6fbf1854]==0` 时的实测行为。
//!
//! 证据＝`docs/evidence/e0330.md` G10 与 `evidence/summaries/e0330-drive-static.txt`
//! `S10.1`（静态全分类，`SHA1(G10_NULLCTX_CLASS_124)=1c4bb71c…`）＋
//! `e0330-drive-emu.txt` `N01–N35`（27 名空守卫真跑 no-op/返 0；`N28–N35` 八名
//! 无守卫名实测 `UC_ERR_READ_UNMAPPED` 崩）。
//!
//! **产品策略**（任务记录 C10）：分类即行为——①与上下文无关者照常分派；
//! ②空守卫 void → 静默 no-op；③空守卫返 0 → 返 `0`（注意 `TownWithMine`
//! 空上下文返 `0` 而非无矿时的 `-1`）；④无守卫直解引用 → **显式结构化失败**
//! （[`crate::script_runtime::stream_vm::NativeUnsupported`]）。
//! **全 124 名零一例回退到玩家槽 0**——产品不得以槽 0 兜底替代。

use std::fmt;

use crate::world_runtime::ai::table::E0330_NATIVES;

/// 证据钉定的分类表摘要（`e0330-drive-static.txt` L63；输入为探针私有规范形，
/// 本模块只做结构自检〔组容量＋覆盖＋不重复〕，不复算该摘要）。
pub const G10_NULLCTX_CLASS_124_SHA1: &str = "1c4bb71c4bbf63be1e6bf1a709c4d518016f1df9";

/// 空上下文分类（`S10.1` 四组 ＋ 包装子类）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum NullCtxClass {
    /// ①不读 `[0x6fbf1854]`（15 名）——照常分派。
    Unrelated,
    /// ②空守卫 void no-op（20 名）——零副作用返回空槽。
    GuardVoid,
    /// ③空守卫返 `0`（7 名）——返整数 `0`。
    GuardZero,
    /// ④-包装 无守卫直解引用（2 名：`GetUpgradeGoldCost/GetUpgradeWoodCost`）。
    UnguardWrap,
    /// ④-直解 无守卫直解引用（80 名）——引擎实测崩，产品显式失败。
    UnguardDirect,
}

impl NullCtxClass {
    /// 是否「无守卫」（④两子类）——产品侧一律显式失败。
    pub fn is_unguarded(self) -> bool {
        matches!(
            self,
            NullCtxClass::UnguardWrap | NullCtxClass::UnguardDirect
        )
    }
}

impl fmt::Display for NullCtxClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            NullCtxClass::Unrelated => "NON_CTX",
            NullCtxClass::GuardVoid => "GUARD_VOID",
            NullCtxClass::GuardZero => "GUARD_ZERO",
            NullCtxClass::UnguardWrap => "UNGUARD_WRAP",
            NullCtxClass::UnguardDirect => "UNGUARD_DIRECT",
        };
        f.write_str(s)
    }
}

/// ①不读 `[0x6fbf1854]`（15 名，`S10.1` NON_CTX）。
pub const NON_CTX_15: [&str; 15] = [
    "CreepsOnMap",
    "DebugBreak",
    "DebugFI",
    "DebugS",
    "DebugUnitID",
    "DisplayText",
    "DisplayTextI",
    "DisplayTextII",
    "DisplayTextIII",
    "DoAiScriptDebug",
    "GetBuilding",
    "GetEnemyPower",
    "GetPlayerUnitTypeCount",
    "IsTowered",
    "UnitAlive",
];

/// ②空守卫 void no-op（20 名，`S10.1` GUARD_VOID；`N01–N27` 抽测零崩溃）。
pub const GUARD_VOID_20: [&str; 20] = [
    "RemoveInjuries",
    "RemoveSiege",
    "SetCampaignAI",
    "SetDefendPlayer",
    "SetGroupsFlee",
    "SetHeroLevels",
    "SetHeroesFlee",
    "SetHeroesTakeItems",
    "SetIgnoreInjured",
    "SetMeleeAI",
    "SetNewHeroes",
    "SetPeonsRepair",
    "SetRandomPaths",
    "SetReplacementCount",
    "SetSlowChopping",
    "SetSmartArtillery",
    "SetTargetHeroes",
    "SetUnitsFlee",
    "SetWatchMegaTargets",
    "Sleep",
];

/// ③空守卫返 `0`（7 名，`S10.1` GUARD_ZERO）。
pub const GUARD_ZERO_7: [&str; 7] = [
    "GetGoldOwned",
    "GetHeroId",
    "GetHeroLevelAI",
    "GetMinesOwned",
    "TownHasHall",
    "TownHasMine",
    "TownWithMine",
];

/// ④-包装（2 名）。
pub const UNGUARD_WRAP_2: [&str; 2] = ["GetUpgradeGoldCost", "GetUpgradeWoodCost"];

/// ④-直解（80 名，`S10.1` UNGUARD_DIRECT；`N28–N35` 八名抽测全部陷阱）。
pub const UNGUARD_DIRECT_80: [&str; 80] = [
    "AddAssault",
    "AddDefenders",
    "AddGuardPost",
    "AttackMoveKill",
    "AttackMoveXY",
    "CaptainAtGoal",
    "CaptainAttack",
    "CaptainGoHome",
    "CaptainGroupSize",
    "CaptainInCombat",
    "CaptainIsEmpty",
    "CaptainIsFull",
    "CaptainIsHome",
    "CaptainReadiness",
    "CaptainReadinessHP",
    "CaptainReadinessMa",
    "CaptainRetreating",
    "CaptainVsPlayer",
    "CaptainVsUnits",
    "ClearCaptainTargets",
    "ClearHarvestAI",
    "CommandsWaiting",
    "ConvertUnits",
    "CreateCaptains",
    "DisablePathing",
    "FillGuardPosts",
    "GetAiPlayer",
    "GetAllianceTarget",
    "GetCreepCamp",
    "GetEnemyBase",
    "GetEnemyExpansion",
    "GetExpansionFoe",
    "GetExpansionPeon",
    "GetExpansionX",
    "GetExpansionY",
    "GetLastCommand",
    "GetLastData",
    "GetMegaTarget",
    "GetNextExpansion",
    "GetTownUnitCount",
    "GetUnitBuildTime",
    "GetUnitCount",
    "GetUnitCountDone",
    "GetUnitGoldCost",
    "GetUnitWoodCost",
    "GetUpgradeLevel",
    "GroupTimedLife",
    "HarvestGold",
    "HarvestWood",
    "IgnoredUnits",
    "InitAssault",
    "LoadZepWave",
    "MeleeDifficulty",
    "MergeUnits",
    "PopLastCommand",
    "PurchaseZeppelin",
    "ResetCaptainLocs",
    "ReturnGuardPosts",
    "SetAllianceTarget",
    "SetAmphibious",
    "SetCaptainChanges",
    "SetCaptainHome",
    "SetExpansion",
    "SetHeroesBuyItems",
    "SetProduce",
    "SetStagePoint",
    "SetUpgrade",
    "ShiftTownSpot",
    "StartGetEnemyBase",
    "StartThread",
    "StopGathering",
    "SuicidePlayer",
    "SuicidePlayerUnits",
    "SuicideUnit",
    "SuicideUnitEx",
    "TeleportCaptain",
    "TownThreatened",
    "UnitInvis",
    "Unsummon",
    "WaitGetEnemyBase",
];

/// 分类查表（124 名全覆盖；非 AI 专属名返 `None`）。
pub fn classify(name: &str) -> Option<NullCtxClass> {
    if NON_CTX_15.contains(&name) {
        return Some(NullCtxClass::Unrelated);
    }
    if GUARD_VOID_20.contains(&name) {
        return Some(NullCtxClass::GuardVoid);
    }
    if GUARD_ZERO_7.contains(&name) {
        return Some(NullCtxClass::GuardZero);
    }
    if UNGUARD_WRAP_2.contains(&name) {
        return Some(NullCtxClass::UnguardWrap);
    }
    if UNGUARD_DIRECT_80.contains(&name) {
        return Some(NullCtxClass::UnguardDirect);
    }
    None
}

/// 124 名分类表（表序＝[`E0330_NATIVES`] 序，剔除 AI 入口 6 名）。
pub fn class_table() -> Vec<(&'static str, NullCtxClass)> {
    const ENTRY_6: [&str; 6] = [
        "ConvertAIDifficulty",
        "GetAIDifficulty",
        "CommandAI",
        "PauseCompAI",
        "StartCampaignAI",
        "StartMeleeAI",
    ];
    E0330_NATIVES
        .iter()
        .filter(|s| !ENTRY_6.contains(&s.name))
        .filter_map(|s| classify(s.name).map(|c| (s.name, c)))
        .collect()
}

/// 各组容量（15/20/7/2/80＝124；`S10.1`）。
pub fn class_counts() -> [(&'static str, usize, usize); 5] {
    [
        ("NON_CTX", NON_CTX_15.len(), 15),
        ("GUARD_VOID", GUARD_VOID_20.len(), 20),
        ("GUARD_ZERO", GUARD_ZERO_7.len(), 7),
        ("UNGUARD_WRAP", UNGUARD_WRAP_2.len(), 2),
        ("UNGUARD_DIRECT", UNGUARD_DIRECT_80.len(), 80),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 组容量与总计（`S10.1` 五组 15/20/7/2/80＝124）。
    #[test]
    fn 组容量与证据一致() {
        let mut total = 0;
        for (label, actual, expected) in class_counts() {
            assert_eq!(actual, expected, "{label} 组容量");
            total += actual;
        }
        assert_eq!(total, 124, "124 名全覆盖");
        assert_eq!(G10_NULLCTX_CLASS_124_SHA1.len(), 40);
    }

    /// 124 名表序覆盖：每个 AI 专属名恰分类一次，且总数 124。
    #[test]
    fn 分类表覆盖全部_ai_专属名() {
        let table = class_table();
        assert_eq!(table.len(), 124);
        let mut seen = std::collections::BTreeSet::new();
        for (name, _) in &table {
            assert!(seen.insert(*name), "{name} 重复分类");
        }
        // 入口 6 名不属空上下文分类面。
        for entry in [
            "ConvertAIDifficulty",
            "GetAIDifficulty",
            "CommandAI",
            "PauseCompAI",
            "StartCampaignAI",
            "StartMeleeAI",
        ] {
            assert!(!seen.contains(entry), "{entry} 不应入 124 表");
        }
    }

    /// 八名无守卫抽测名（`N28–N35`）必须落在④。
    #[test]
    fn 抽测八名均为无守卫() {
        for name in [
            "GetAiPlayer",
            "StartThread",
            "CommandsWaiting",
            "MeleeDifficulty",
            "SetCaptainChanges",
            "GroupTimedLife",
            "WaitGetEnemyBase",
            "GetUpgradeGoldCost",
        ] {
            let c = classify(name).expect("在 124 表内");
            assert!(c.is_unguarded(), "{name} 应为无守卫类（实得 {c}）");
        }
    }

    /// `Sleep` 是空守卫 void（②）——空上下文调用不得置挂起旗。
    #[test]
    fn sleep_属空守卫_void() {
        assert_eq!(classify("Sleep"), Some(NullCtxClass::GuardVoid));
        assert_eq!(classify("TownWithMine"), Some(NullCtxClass::GuardZero));
        assert_eq!(classify("UnitAlive"), Some(NullCtxClass::Unrelated));
    }
}
