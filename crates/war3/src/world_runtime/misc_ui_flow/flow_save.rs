//! M5 对局流程 / 存读档 / 版本 / 地图标志 / 作弊 / 预载 / 战役解锁域
//! （E-0328 §5 契约；2026-12-03 M2-W 消费，同日续作窗收口）。
//!
//! 字节级事实（`e0328-misc-ui-flow-{static,emu}.txt` §5＋`VER-C*`/`VER-S1`/`MAPF-1`/`CAMP-1`）：
//! - `SetGameSpeed(speed)` `0x6f1f56c0`：`[[CGameState+0x30]+0x38] & 0x4000`
//!   (`MAP_LOCK_SPEED`) 置位则**静默忽略**，否则入 `0x6f212450` 钳位 `0..=2`；
//! - `VersionCompatible(ver)` `0x6f1fb6c0 → 0x6f029b80`：查 2×2 静态矩阵
//!   `0x6fb592b8 = [[1,0],[1,1]]` 对照当前版本 `[0x6fb592f0]`；`VersionSupported`
//!   `0x6f1fb6e0 → 0x6f029ba0` 直读 `[ver*4 + 0x6fbb80e0]`——该址落 `.data` 原始
//!   数据之外（加载为零的未初始化尾段），内容靠运行期写方（未取证），表值由
//!   会话宿主注入（[`crate::script_runtime::tick_exec::MapHostState::version_supported`]）；
//! - `SetMapFlag(flag,val)` `0x6f1f5ec0`：置位/清除 `[[CGameState+0x30]+0x38]` 掩码
//!   （`MAPF-1`：`0x4000` set→`0x4000`、clr→`0x0`）；
//! - 存读档族：`SaveGame`/`LoadGame`/`SaveGameExists`/`RemoveSaveDirectory`/
//!   `RenameSaveDirectory` 均经**同一路径安全校验器 `0x6f1e2580`（拒 `".."` 与 `":"`）**；
//!   `SaveGame` 另有单机非录像门与重入锁 `[CGameState+0x3e4]`；`LoadGame` 无返回值
//!   （`common.j`: `takes string saveFileName, boolean doScoreScreen returns nothing`），
//!   除路径校验外无已证门；
//!   `CopySaveGame` 必须在 `0x80303`/`0x80300` 事件窗内且 `[CGameState+0x3e8] < 16`；
//!   `GetSaveBasicFilename` 门控事件 `0x80303`；
//! - 战役解锁：`SetCampaignAvailable`(`0x80000000`)/`SetOpCinematicAvailable`
//!   (`0x40000000`)/`SetEdCinematicAvailable`(`0x20000000`)/`SetMissionAvailable`
//!   （64 位 `1 << mission`）经 `0x6f229d20` 读写存档轮廓位图——位布局与每战役
//!   一个 u64 的存档模型取在档 **E-0322 §①**（`bits 0..=58` 任务解锁、`bit 61`
//!   EndCinematic 可见、`bit 62` OpenCinematic 可见、`bit 63` 战役已解锁；
//!   `mission_idx >= 64` 恒无效）；
//! - `SetCampaignMenuRace(race)` `0x6f1f4380`：仅 RoC（`[0x6fb592f0]==0`）生效，经
//!   `0x6f1c1040` 做 **ORC(2)↔UNDEAD(3) 互换**后尾调 `SetCampaignMenuRaceEx`
//!   `0x6f1f43b0`（`CAMP-1`：`RoC(1,2,3,4)→[1,3,2,4]`、`TFT(2)→静默忽略`——
//!   观测点＝`Ex` 入口实参）；`Ex` 自身的写方未转录，本域只记到达 `Ex` 的实参；
//! - `Cheat(str)` `0x6f1dafe0 → 0x6f179230`：`"="` 复用上一条作弊串 `[0x6fbe3b88]`，
//!   否则经 `Storm.dll!#580` 哈希查 `0x6fbe3c8c` 命令表并分发（承 E-0221）；
//! - `Preload*`：`Preload(path)` 按后缀分流 `.mdx`/`.mdl` 与 `.blp`/`.tga`；
//!   `PreloadStart` 置 `[mgr+0x10]=0x3a98`（15000 ms）；`PreloadEnd` 用
//!   `timeout*1000`；`PreloadEndEx` 传 `0`；`PreloadRefresh` 传 `4`；`PreloadGenEnd`
//!   写首行 `"function PreloadFiles takes nothing returns nothing\n"`，双写 `\` 后
//!   逐条输出 `\tcall Preload( "%s" )\n`（尾行与磁盘根目录拼接未证——不造）。
//!
//! **单一真相**：地图旗与游戏速度的承载是会话宿主面
//! （[`crate::script_runtime::tick_exec::MapHostState`] 的 `map_flags`/`game_speed`，
//! `IsMapFlagSet`/`GetGameSpeed` 的读侧）；本域只提供位运算纯函数
//! （[`apply_map_flag`]/[`game_speed_update`]）与拦截计数，不留第二份副本。
//!
//! **磁盘 I/O 边界**：本域只做路径安全检查与交界事件（[`SaveIoEvent`]），不伪造落盘
//! 成功；真实持久化归宿主存档接口（U-M2/U-M3）。

use std::collections::BTreeMap;

/// `MAP_LOCK_SPEED` 位（`[[CGameState+0x30]+0x38]`）。
pub const MAP_LOCK_SPEED: u32 = 0x4000;
/// 版本兼容 2×2 矩阵（`0x6fb592b8`，行=当前版本、列=被查版本；静态探针读数）。
pub const VERSION_COMPAT_MATRIX: [[i32; 2]; 2] = [[1, 0], [1, 1]];
/// `VersionSupported` 表基（`[ver*4 + 0x6fbb80e0]`，`Hversion` ∈ {0,1} 两格）。
pub const VERSION_SUPPORTED_TABLE_VA: u32 = 0x6fbb_80e0;
/// `CopySaveGame` 事件窗（其一）。
pub const EVENT_COPY_SAVE_GAME_A: u32 = 0x80303;
/// `CopySaveGame` 事件窗（其二）。
pub const EVENT_COPY_SAVE_GAME_B: u32 = 0x80300;
/// `CopySaveGame` 硬上限（`[CGameState+0x3e8] < 16`）。
pub const COPY_SAVE_CAP: i32 = 16;
/// `PreloadStart` 超时（`0x3a98 = 15000` ms；native 无参——立即数）。
pub const PRELOAD_DEFAULT_TIMEOUT_MS: i32 = 0x3a98;
/// `PreloadEnd` 毫秒系数（`[0x6f95668c] = 1000.0f`，盘上常量）。
pub const PRELOAD_END_SCALE: f32 = f32::from_bits(0x447a_0000);

/// CRT 浮点转整体 `0x6f7712e0` 的 32 位落盘语义（E-0328 增补一 `FTOUI-01..17`
/// 真字节；E-0234 g..j、E-0324 D1-EV 同体两定名）：界内＝向零截断；越界取低
/// 32 位回绕（`1e10 → 0x540be400`、`-2147483904.0 → 0x7fffff00`）；inf/NaN → 0。
pub fn crt_float_to_u32_bits(x: f32) -> u32 {
    if x.is_nan() || x.is_infinite() {
        return 0;
    }
    let t = x.trunc();
    // |值| ≥ 2^63 的 f32 均为 2^39 的倍数 → 低 32 位恒 0（不必经饱和的 `as i64`）。
    if t.abs() >= 9_223_372_036_854_775_808.0 {
        return 0;
    }
    (t as i64) as u32
}
/// `PreloadGenEnd` 首行（`0x6f970ccc`）。
pub const PRELOAD_GEN_HEADER: &str = "function PreloadFiles takes nothing returns nothing\n";
/// 战役已解锁位（E-0322 `bit 63`；E-0328 叙述的 `0x80000000`＝高 dword 同位）。
pub const BIT_CAMPAIGN_UNLOCKED: u64 = 1u64 << 63;
/// OpenCinematic 列表可见位（E-0322 `bit 62`；`SetOpCinematicAvailable`）。
pub const BIT_OP_CINEMATIC: u64 = 1u64 << 62;
/// EndCinematic 列表可见位（E-0322 `bit 61`；`SetEdCinematicAvailable`）。
pub const BIT_ED_CINEMATIC: u64 = 1u64 << 61;
/// 任务解锁位域上界（E-0322：`bits 0..=58`，`mission_idx >= 64` 恒无效）。
pub const MISSION_BIT_LIMIT: i32 = 64;
/// 新档案 `"Difficulty"` 初值（E-0322 `FUN_6f2199e0`：`Difficulty=1`＝NORMAL）。
pub const DEFAULT_DIFFICULTY: i32 = 1;
/// 新档案 `"TutorialCleared"` 初值（E-0322：`TutorialCleared=0`）。
pub const DEFAULT_TUTORIAL_CLEARED: bool = false;

/// `0x6f1e2580` 路径安全检查：拒含 `..` 或 `:` 的串。
#[inline]
pub fn path_is_safe(path: &str) -> bool {
    !path.contains("..") && !path.contains(':')
}

/// `SetMapFlag(flag, val)` 位运算核（`MAPF-1`）：`val` 非零置位、零清除。
#[inline]
pub fn apply_map_flag(current: u32, flag: u32, on: bool) -> u32 {
    if on {
        current | flag
    } else {
        current & !flag
    }
}

/// `SetGameSpeed(speed)` 核：`MAP_LOCK_SPEED` 置位静默忽略（返 `None`）；
/// 否则钳 `0..=2`（返新值）。`map_flags`＝宿主面当前地图旗。
#[inline]
pub fn game_speed_update(map_flags: u32, speed: i32) -> Option<i32> {
    if map_flags & MAP_LOCK_SPEED != 0 {
        return None;
    }
    Some(speed.clamp(0, 2))
}

/// `VersionCompatible(ver)`：查 2×2 矩阵（`cur` 行、`ver` 列）。
///
/// `cur`＝`[0x6fb592f0]` 当前版本（`0`＝RoC 行，其余非零＝TFT 行——`-1` 静态
/// 哨兵同走非 RoC 支，沿 `VersionGet` 既有口径）。`ver` 与 `cur` 的真字节向量
/// 只覆盖 `{0,1}`，域外返 `None`（矩阵外读未取证——调用方结构化拒）。
pub fn version_compatible(cur: i32, ver: i32) -> Option<bool> {
    if !matches!(ver, 0 | 1) {
        return None;
    }
    let row = usize::from(cur != 0);
    Some(VERSION_COMPAT_MATRIX[row][ver as usize] != 0)
}

/// `VersionSupported(ver)`：直读表 `[ver*4 + 0x6fbb80e0]`（非零即真；`VER-S1`：
/// 表写 `1,1` → `(1,1)`）。`table`＝宿主注入的两格表值（盘面无原始数据）；
/// `ver` 域外返 `None`（同 [`version_compatible`]）。
pub fn version_supported(table: [i32; 2], ver: i32) -> Option<bool> {
    if !matches!(ver, 0 | 1) {
        return None;
    }
    Some(table[ver as usize] != 0)
}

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

/// 预载域（`CPreloadManager` 内存队列＋`PreloadFiles` 生成——管理器体内未转录，
/// 记录形承载：只落 native 实参与证据钉死的生成格式）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PreloadState {
    /// 已登记预载路径（后缀门通过者，`Preload` 实参原样）。
    pub requests: Vec<String>,
    /// 被 `Preload` 后缀门拒绝的路径数。
    pub rejected: u32,
    /// 预载管理器超时槽 `[mgr+0x10]`（ms）的最近一次写入——`PreloadStart`（立即数
    /// `0x3a98`）、`PreloadEnd`、`PreloadEndEx`（`0`）**写同一槽，后写覆盖**（读盘
    /// `0x6f1f2183`/`0x6f1f207a`/`0x6f1f20ad` 三处均 `mov [reg+0x10], …`；E-0328 增补一
    /// 静态摘录 S3-b）。M2-W 首版拆成两字段，已并为单一真相。
    pub timeout_ms: Option<i32>,
    /// `PreloadRefresh` 向公共尾传的 `4`。
    pub refresh_passed: Option<i32>,
    /// `PreloadGenEnd(filename)` 生成的脚本正文（宿主落盘接口的输入）。
    pub generated_script: Option<String>,
    /// `PreloadGenEnd` 文件名实参。
    pub gen_filename: Option<String>,
}

impl PreloadState {
    /// `Preload(path)`：按后缀分流（`.mdx`/`.mdl` 与 `.blp`/`.tga`）后入队。
    pub fn preload(&mut self, path: &str) -> bool {
        let lower = path.to_ascii_lowercase();
        let known = lower.ends_with(".mdx")
            || lower.ends_with(".mdl")
            || lower.ends_with(".blp")
            || lower.ends_with(".tga");
        if known {
            self.requests.push(path.to_string());
        } else {
            self.rejected += 1;
        }
        known
    }

    /// `PreloadStart`：`[mgr+0x10] = 0x3a98`（立即数，15000 ms）。
    pub fn preload_start(&mut self) {
        self.timeout_ms = Some(PRELOAD_DEFAULT_TIMEOUT_MS);
    }

    /// `PreloadEnd(timeout)`：`[mgr+0x10] = 0x6f7712e0(timeout * 1000.0f)`（E-0328
    /// 增补一：`0x6f1f2069` 起 `mulss [0x6f95668c]`——**SSE IEEE 乘法**，再经
    /// [`crt_float_to_u32_bits`]；不走软浮点。真字节 `PRE-01..11`：`0.029f → 29`、
    /// `3.3f → 3300`，截断式软浮点乘会各少 1——M2-W 首版建模有误，已按真字节改正）。
    pub fn preload_end(&mut self, timeout_sec: f32) {
        self.timeout_ms = Some(crt_float_to_u32_bits(timeout_sec * PRELOAD_END_SCALE) as i32);
    }

    /// `PreloadEndEx`：`[mgr+0x10] = 0`（立即数）后迭代收尾。
    pub fn preload_end_ex(&mut self) {
        self.timeout_ms = Some(0);
    }

    /// `PreloadRefresh`：传 `4`。
    pub fn preload_refresh(&mut self) {
        self.refresh_passed = Some(4);
    }

    /// `PreloadGenClear`：清请求列表。
    pub fn preload_gen_clear(&mut self) {
        self.requests.clear();
    }

    /// `PreloadGenEnd(filename)`：写首行＋逐条 `\tcall Preload( "%s" )\n`
    /// （路径内 `\` 双写；尾行未证不造）。
    pub fn preload_gen_end(&mut self, filename: &str) {
        let mut out = String::from(PRELOAD_GEN_HEADER);
        for p in &self.requests {
            let escaped = p.replace('\\', "\\\\");
            out.push_str(&format!("\tcall Preload( \"{escaped}\" )\n"));
        }
        self.generated_script = Some(out);
        self.gen_filename = Some(filename.to_string());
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
