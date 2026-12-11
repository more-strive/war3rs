//! TeamSetup/PlayerSlot·Skirmish 面板切换与 AdvancedOptions 状态（E-0321 消费段 M20；
//! 2026-12-11 自 `teamsetup.rs` 外移）。

// ===========================================================================
// E-0321 消费段（M20）：Skirmish 面板切换 / CAdvancedOptionsPane / 9B 槽记录带
// ===========================================================================

/// `CSkirmish` 右侧子面板切换态（`FUN_6f2e94c0` `[+0x440]`；E-0321①）。
/// - 构造尾置 `MapInfo(0)`（隐藏 `AdvancedOptionsPanel`）；
/// - case 9 (`AdvancedOptionsButton`) 传 `0` 切回 `MapInfo`；
/// - case 10 (`MapInfoButton`) 传 `1` 切到 `AdvancedOptions`。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SkirmishPanelMode {
    #[default]
    MapInfo = 0,
    AdvancedOptions = 1,
}

impl SkirmishPanelMode {
    /// 按 `CSkirmish::slot3` 事件号推进面板态（case 9 → `MapInfo(0)`，case 10 → `AdvancedOptions(1)`；
    /// 相同态早退返回 `false`，对应 `FUN_6f2e94c0` `cmp [edi+0x440], ebx; je`）。
    pub fn apply_skirmish_case(&mut self, case: u32) -> bool {
        let target = match case {
            9 => Self::MapInfo,
            10 => Self::AdvancedOptions,
            _ => return false,
        };
        if *self == target {
            return false;
        }
        *self = target;
        true
    }

    /// 按 `CLocalMultiplayerCreate::slot3` 事件号推进面板态（E-0323③ `FUN_6f2c7150`/`FUN_6f2d9530`→`FUN_6f2e9410`）：
    /// case 2 (`AdvancedOptionsButton`) → `MapInfo(0)`，case 3 (`MapInfoButton`) → `AdvancedOptions(1)`。
    pub fn apply_lm_create_case(&mut self, case: u32) -> bool {
        let target = match case {
            2 => Self::MapInfo,
            3 => Self::AdvancedOptions,
            _ => return false,
        };
        if *self == target {
            return false;
        }
        *self = target;
        true
    }
}

/// `CAdvancedOptionsPane::slot55`（`0x6f2b7180`）7 对 `(Label, Control)` 精确帧名表（E-0321①；
/// 闭 E-0243 未决①完整表；按 `FUN_6f2b4730` 跳表 `0x6f2b485c` 0..6 顺序）。
pub const ADV_OPT_PAIRS: [(&str, &str); 7] = [
    ("LockTeamsLabel", "LockTeamsCheckBox"),
    ("TeamsTogetherLabel", "TeamsTogetherCheckBox"),
    ("AdvSharedControlLabel", "AdvSharedControlCheckBox"),
    ("RandomRacesLabel", "RandomRacesCheckBox"),
    ("RandomHeroLabel", "RandomHeroCheckBox"),
    ("ObserversLabel", "ObserversMenu"),
    ("MapVisibilityLabel", "MapVisibilityMenu"),
];

/// `CAdvancedOptionsPane` 初始默认旗标位掩码（`FUN_6f2e5de0` `push 0x648; call FUN_6f2e76b0`；
/// `0x600 LockTeams | 0x40 TeamsTogether | 0x8 MapVisibility=Default`；E-0321①）。
pub const ADV_OPT_DEFAULT_FLAGS: u32 = 0x0648;

/// `CAdvancedOptionsPane` 7 对控件运行态（`slot55` 绑定 / `FUN_6f2b4730` 使能 / `FUN_6f2c1510` 旗标打包；
/// E-0321①，勘正 E-0229⑤：`+0x198 = ObserversMenu`, `+0x19c = MapVisibilityMenu`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdvancedOptionsState {
    /// Pair 0: `LockTeamsCheckBox` (`+0x184` → bit `0x600`).
    pub lock_teams: bool,
    /// Pair 1: `TeamsTogetherCheckBox` (`+0x188` → bit `0x40`).
    pub teams_together: bool,
    /// Pair 2: `AdvSharedControlCheckBox` (`+0x18c` → bit `0x10000`).
    pub adv_shared_control: bool,
    /// Pair 3: `RandomRacesCheckBox` (`+0x190` → bit `0x40000`).
    pub random_races: bool,
    /// Pair 4: `RandomHeroCheckBox` (`+0x194` → bit `0x20000`).
    pub random_hero: bool,
    /// Pair 5: `ObserversMenu` (`+0x198`, `0→0x30 / 1→0x20 / 2→0x400000`).
    pub observers_menu: u32,
    /// Pair 6: `MapVisibilityMenu` (`+0x19c`, `0→0x8 / 1→0x1 / 2→0x2 / 3→0x4`).
    pub map_visibility_menu: u32,
    /// 7 对控件使能位（`FUN_6f2b4730(idx, enabled)`）。
    pub pair_enabled: [bool; 7],
}
impl Default for AdvancedOptionsState {
    fn default() -> Self {
        Self::from_flags(ADV_OPT_DEFAULT_FLAGS)
    }
}
impl AdvancedOptionsState {
    /// 从旗标位掩码反解 7 控件初值（对应 `FUN_6f2e5de0`→`FUN_6f2e76b0(0x648)`）。
    pub fn from_flags(flags: u32) -> Self {
        let observers_menu = if (flags & 0x0040_0000) != 0 {
            2
        } else if (flags & 0x30) == 0x20 {
            1
        } else {
            0
        };
        let map_visibility_menu = if (flags & 0x1) != 0 {
            1
        } else if (flags & 0x2) != 0 {
            2
        } else if (flags & 0x4) != 0 {
            3
        } else {
            0
        };
        Self {
            lock_teams: (flags & 0x0600) == 0x0600,
            teams_together: (flags & 0x0040) != 0,
            adv_shared_control: (flags & 0x0001_0000) != 0,
            random_races: (flags & 0x0004_0000) != 0,
            random_hero: (flags & 0x0002_0000) != 0,
            observers_menu,
            map_visibility_menu,
            pair_enabled: [true; 7],
        }
    }

    /// `CSkirmish::slot55`（`0x6f2bff14..0x6f2bff31`）初始化形：默认旗标 `0x648` 并禁用
    /// Pair 5（`Observers`）与 Pair 3（`RandomRaces`）。
    pub fn for_skirmish() -> Self {
        let mut s = Self::from_flags(ADV_OPT_DEFAULT_FLAGS);
        s.set_pair_enabled(5, false);
        s.set_pair_enabled(3, false);
        s
    }

    /// `CLocalMultiplayerCreate::slot55`（`0x6f2bda90`；E-0323③）初始化形：默认旗标 `0x648`、
    /// **零调用 `FUN_6f2b4730`，7 对控件全启用**（与 Skirmish 禁用 3/5 不同）。
    pub fn for_lm_create() -> Self {
        Self::from_flags(ADV_OPT_DEFAULT_FLAGS)
    }

    /// `FUN_6f2b4730(idx, enabled)`：成对设置 `(Label, Control)` 使能位，`idx >= 7` 越界早退。
    pub fn set_pair_enabled(&mut self, idx: usize, enabled: bool) -> bool {
        if let Some(slot) = self.pair_enabled.get_mut(idx) {
            *slot = enabled;
            true
        } else {
            false
        }
    }

    /// `FUN_6f2c1510` 旗标打包器（精确逐位复现 E-0321 Q1-E6..E9）。
    pub fn pack_flags(&self) -> u32 {
        let mut out = 0u32;
        if self.lock_teams {
            out |= 0x0600;
        }
        if self.teams_together {
            out |= 0x0040;
        }
        if self.adv_shared_control {
            out |= 0x0001_0000;
        }
        if self.random_races {
            out |= 0x0004_0000;
        }
        if self.random_hero {
            out |= 0x0002_0000;
        }
        match self.observers_menu {
            0 => out |= 0x0030,
            1 => out |= 0x0020,
            2 => out |= 0x0040_0000,
            _ => {}
        }
        match self.map_visibility_menu {
            0 => out |= 0x8,
            1 => out |= 0x1,
            2 => out |= 0x2,
            3 => out |= 0x4,
            _ => {}
        }
        out
    }
}
