//! 对局流程·流状态/战役解锁位/作弊态（E-0328 §5 等；2026-12-11 自 `flow_save.rs` 外移）。

use super::*;

/// 存读档交界事件种类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveIoKind {
    Save,
    Load,
    Exists,
    RemoveDir,
    RenameDir,
    Copy,
}

/// 一次存读档交界事件（宿主侧执行/拒绝的显式记录）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveIoEvent {
    pub kind: SaveIoKind,
    /// 首个路径实参（原样）。
    pub path: String,
    /// `RenameSaveDirectory`/`CopySaveGame` 的第二路径。
    pub dst: Option<String>,
    /// 路径安全检查是否通过；`false`＝按原版拒（不落盘）。
    pub path_ok: bool,
    /// 门控失败原因（事件窗外/计数满/单机门不过/重入锁）。
    pub gate_reject: Option<&'static str>,
    /// 随事件的布尔实参（`LoadGame(saveFileName, doScoreScreen)` 的 `doScoreScreen`；
    /// 其余事件为 `None`）。
    pub flag: Option<bool>,
}

/// 对局流程状态。
#[derive(Debug, Clone, PartialEq)]
pub struct FlowState {
    /// `PauseGame(flag)`（最近一次实参）。
    pub paused: Option<bool>,
    /// `EndGame(doScore)`：写 `[CGameState+0x324]=doScore`、`[+0x320]=0`。
    pub end_game_score: Option<bool>,
    /// `RestartGame(doScore)` 请求序（实参逐条）。
    pub restart_requests: Vec<bool>,
    /// `ReloadGame` 请求序（非联网门通过后计数）。
    pub reload_requests: u32,
    /// `ChangeLevel(levelName, showScore)` 请求（`showScore` 实参）。
    pub change_level: Option<(String, bool)>,
    /// `DisableRestartMission(flag)`（`[CGameUI+0x228]->0x6f391810`）。
    pub restart_mission_disabled: Option<bool>,
    /// `DoNotSaveReplay` 调用序。
    pub no_save_replay: u32,
    /// `SetGameSpeed` 被 `MAP_LOCK_SPEED` 静默忽略的次数。
    pub speed_lock_rejects: u32,
    /// `Get/SetGameDifficulty`（`[[CGameState+0x30]+0x46]`；地图装载写方未接入——
    /// 未写前 `None`，native 读作 0）。
    pub difficulty: Option<i32>,
    /// `Is/SetGameTypeSupported` 位掩码（`[[CGameState+0x30]+0x30]`）。
    pub game_type_supported: u32,
    /// `CopySaveGame` 计数（`[CGameState+0x3e8]`，上限 16）。
    pub copy_save_count: i32,
    /// `SaveGame` 重入锁 `[CGameState+0x3e4]`（受理置位；宿主完成/拒绝后释放）。
    pub save_lock: bool,
}

impl Default for FlowState {
    fn default() -> Self {
        FlowState {
            paused: None,
            end_game_score: None,
            restart_requests: Vec::new(),
            reload_requests: 0,
            change_level: None,
            restart_mission_disabled: None,
            no_save_replay: 0,
            speed_lock_rejects: 0,
            difficulty: None,
            game_type_supported: 0,
            copy_save_count: 0,
            save_lock: false,
        }
    }
}

impl FlowState {
    /// `IsGameTypeSupported(t)`：位测。
    #[inline]
    pub fn game_type_supported(&self, t: u32) -> bool {
        self.game_type_supported & t != 0
    }

    /// `SetGameTypeSupported(t, on)`：置/清位。
    #[inline]
    pub fn set_game_type_supported(&mut self, t: u32, on: bool) {
        self.game_type_supported = apply_map_flag(self.game_type_supported, t, on);
    }

    /// 宿主释放 `SaveGame` 重入锁。
    pub fn release_save_lock(&mut self) {
        self.save_lock = false;
    }
}

/// 战役解锁与偏好（`0x6f229d20` 存档轮廓位图——**每战役一个 u64**，E-0322）。
///
/// 战役键＝native 的 campaign 实参（E-0322 的「节名紧凑下标」域；节名拼装
/// `FUN_6f215470` 与菜单侧 `CampaignProgress` 档案存储的接线未做—— battle 侧
/// 独立承载，登记未决）。
#[derive(Debug, Clone, PartialEq)]
pub struct CampaignUnlockState {
    /// 每战役 64 位解锁位图（键=campaign 下标）。
    pub campaigns: BTreeMap<i32, u64>,
    /// 到达 `SetCampaignMenuRaceEx` 入口的实参序（`CAMP-1` 观测点）。
    pub menu_race_requests: Vec<i32>,
    /// 偏好 `"TutorialCleared"`（新档案初值 0）。
    pub tutorial_cleared: bool,
    /// 偏好 `"Difficulty"`（新档案初值 1＝NORMAL）。
    pub default_difficulty: i32,
}

impl Default for CampaignUnlockState {
    /// 新档案初值（E-0322：`Difficulty=1`、`TutorialCleared=0`）。
    fn default() -> Self {
        CampaignUnlockState {
            campaigns: BTreeMap::new(),
            menu_race_requests: Vec::new(),
            tutorial_cleared: DEFAULT_TUTORIAL_CLEARED,
            default_difficulty: DEFAULT_DIFFICULTY,
        }
    }
}

impl CampaignUnlockState {
    fn bits(&mut self, campaign: i32) -> &mut u64 {
        self.campaigns.entry(campaign).or_default()
    }

    /// `SetCampaignAvailable(campaign, available)`：`bit 63`。
    pub fn set_campaign_available(&mut self, campaign: i32, available: bool) {
        let b = self.bits(campaign);
        *b = apply_u64(*b, BIT_CAMPAIGN_UNLOCKED, available);
    }

    /// `SetOpCinematicAvailable(campaign, available)`：`bit 62`。
    pub fn set_op_cinematic_available(&mut self, campaign: i32, available: bool) {
        let b = self.bits(campaign);
        *b = apply_u64(*b, BIT_OP_CINEMATIC, available);
    }

    /// `SetEdCinematicAvailable(campaign, available)`：`bit 61`。
    pub fn set_ed_cinematic_available(&mut self, campaign: i32, available: bool) {
        let b = self.bits(campaign);
        *b = apply_u64(*b, BIT_ED_CINEMATIC, available);
    }

    /// `SetMissionAvailable(campaign, mission, available)`：`1 << mission`；
    /// `mission >= 64`（与负值）恒无效（E-0322 `FUN_6f214fc0` 同门）。
    pub fn set_mission_available(&mut self, campaign: i32, mission: i32, available: bool) {
        if !(0..MISSION_BIT_LIMIT).contains(&mission) {
            return;
        }
        let bit = 1u64 << mission;
        let b = self.bits(campaign);
        *b = apply_u64(*b, bit, available);
    }

    /// 读位（测试/宿主对账面；语义同各 Set 的位）。
    pub fn bit_is_set(&self, campaign: i32, bit: u64) -> bool {
        self.campaigns.get(&campaign).is_some_and(|b| b & bit != 0)
    }

    /// `SetCampaignMenuRace(race)`：仅 RoC（`version==0`）生效；ORC(2)↔UNDEAD(3)
    /// 互换后到达 `Ex`（`CAMP-1`：`RoC(1,2,3,4) → [1,3,2,4]`、`TFT(2) → 静默忽略`）。
    /// 返 `Some(到达 Ex 的实参)`／`None`＝版本门未过。
    pub fn set_campaign_menu_race(&mut self, race: i32, version: i32) -> Option<i32> {
        if version != 0 {
            return None;
        }
        let mapped = swap_orc_undead(race);
        self.set_campaign_menu_race_ex(mapped);
        Some(mapped)
    }

    /// `SetCampaignMenuRaceEx(race)`：无版本门（写方未转录——只记实参）。
    pub fn set_campaign_menu_race_ex(&mut self, race: i32) {
        self.menu_race_requests.push(race);
    }
}

fn apply_u64(bits: u64, bit: u64, on: bool) -> u64 {
    if on {
        bits | bit
    } else {
        bits & !bit
    }
}

/// `0x6f1c1040`：ORC(2)↔UNDEAD(3) 互换，其余原样（`CAMP-1`：`1,2,3,4 → 1,3,2,4`）。
pub fn swap_orc_undead(race: i32) -> i32 {
    match race {
        2 => 3,
        3 => 2,
        other => other,
    }
}
/// 作弊域（`"="` 复用上一条 `[0x6fbe3b88]`；命令表分发承 E-0221）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CheatState {
    /// 上一条作弊串（`[0x6fbe3b88]`；`Cheat("=")` 复用，不新增历史）。
    pub last: Option<String>,
    /// 命令表命中数（`0x6fbe3c8c` 静态表的宿主显式已知集合）。
    pub dispatched: u32,
    /// 未命中数（动态注册支归 U-M4）。
    pub unmatched: u32,
}

impl CheatState {
    /// `Cheat(str)`：`"="` 取上一条，否则更新上一条；随后对生效串查命令表：
    /// 命中计 `dispatched`，未命中计 `unmatched`。
    /// 返 `Some(生效串)`／`None`＝`"="` 而无上一条（此时原版对空指针的查表
    /// 行为未证——本域不计、不查，登记未决）。
    ///
    /// 处理器逐条行为为 E-0221 面（动态注册支未取证＝按未命中），本域只承载
    /// 命中/未命中计数与上一条——不执行作弊效果。
    pub fn cheat(&mut self, text: &str, known: impl Fn(&str) -> bool) -> Option<String> {
        if text != "=" {
            self.last = Some(text.to_string());
        }
        let effective = self.last.clone()?;
        if known(&effective) {
            self.dispatched += 1;
        } else {
            self.unmatched += 1;
        }
        Some(effective)
    }
}
