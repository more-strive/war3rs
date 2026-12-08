//! M5 对局流程 / 存读档 / 版本 / 地图标志 / 作弊 / 预载 / 战役解锁域
//! （E-0328 §5 契约；2026-12-03 M2-W 消费，同日续作窗收口）。
//!
//! 字节级事实（`e0328-misc-ui-flow-{static,emu}.txt` §5＋`VER-C*`/`VER-S1`/`MAPF-1`/`CAMP-1`）：
//! - `SetGameSpeed(speed)` `0x6f1f56c0`：`[[CGameState+0x30]+0x38] & 0x4000`
//!   (`MAP_LOCK_SPEED`) 置位则**静默忽略**，否则入 `0x6f212450` 钳位 `0..=2`；
//! - `VersionCompatible(ver)` `0x6f1fb6c0 → 0x6f029b80`：查 2×2 静态矩阵
//!   `0x6fb592b8 = [[1,0],[1,1]]` 对照当前版本 `[0x6fb592f0]`；`VersionSupported`
//!   `0x6f1fb6e0 → 0x6f029ba0` 直读 `[ver*4 + 0x6fbb80e0]`——该址落 `.data` 原始
//!   数据之外（加载为零的未初始化尾段）。运行期写方已取证（E-0319 增补
//!   JGAP-EV Q8：初始化站 `FUN_6f029960`，唯一调用链 `0x6f029475∈FUN_6f029470
//!   ←0x6f028034`；写站 `0x6f029a37`，写门序＝记录命中 `FUN_6f1206dc`→
//!   `index<version` jae 跳写→版本串匹配 `FUN_6f0545c0` vs `[0x6fb592d8]` 三元→
//!   写值 `(version≥[esi*4+0x6fb592c8])` sbb/inc，阈值表 `[1,2]`；emu E7 四向量＋
//!   写门 jae 毒化保持实证）：RoC 循环全跳写＝表保持 BSS、TFT 仅写 slot0=1——
//!   版本号<表项数的槽位恒不可达。产品读面两通道：显式注入表
//!   （[`crate::script_runtime::tick_exec::MapHostState::version_supported`]，
//!   优先、遇跳写不覆盖语义见 [`version_supported_table_init`]）或会话版本＋
//!   两槽门输入从零表推导
//!   （[`crate::script_runtime::tick_exec::MapHostState::version_supported_gates`]，
//!   Storm 依赖段沿留的宿主显式输入）；
//! - `SetMapFlag(flag,val)` `0x6f1f5ec0`：置位/清除 `[[CGameState+0x30]+0x38]` 掩码
//!   （`MAPF-1`：`0x4000` set→`0x4000`、clr→`0x0`）；
//! - 存读档族：`CopySaveGame`/`LoadGame`/`ReloadGameCachesFromDisk`/`RemoveSaveDirectory`/
//!   `RenameSaveDirectory`/`SaveGame`/`SaveGameExists` 七名共享**磁盘 I/O 门
//!   `FUN_6f1da950`**（E-0319 增补 JGAP-EV Q8；未决⑤定性勘正＝门体非存/读档本体；
//!   [`disk_io_gate`]＋[`DISK_IO_GATE_SITES`]）；六站一律**门先于路径检查**
//!   `0x6f1e2580`（E-0319 增补 Q8B-EV2 §① 门序逐字节——CopySaveGame 盘门居首＝
//!   门→事件窗 0x80303/0x80300→计数门<0x10→**inc 写回→路径检查×2（路径失败也已
//!   计数）**；SaveGame 内序＝门→串解析（null/空串）→危险串预检
//!   [`SAVE_GAME_DANGER_LITERALS`]（FUN_6f81915a×2，E-0328「拒 ../: 经 0x6f1e2580」
//!   并叙勘正＝预检非路径检查器）→重入锁 `[CGameState+0x3e4]`→置锁→路径检查；
//!   LoadGame 门 +0x1e 近入口坐实＝E-0328 勘误消费）；`LoadGame` 无返回值
//!   （`common.j`: `takes string saveFileName, boolean doScoreScreen returns nothing`）；
//!   `SaveGameCache` 0x6f1f3790 不经共享门（解析 null→静默 false；写档核
//!   `FUN_6f2293b0` 头站自带门链 FUN_6f30e9a0/FUN_6f30e910＝[`CACHE_KERNEL_GATE_CHAIN`]
//!   ——E-0319 增补 JGAP-EV Q8 全体＋Q8B-EV2 §④ 站级全形）。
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
//! - `Preload*`：`Preload(path)` 按后缀分流 `.mdx`/`.mdl` 与 `.blp`/`.tga` 后入队
//!   （AddRequest FIFO 尾插＋大小写敏感内容查重，E-0221 事实③/摘要 S17）；
//!   `PreloadStart` 置 `[mgr+0x10]=0x3a98`（15000 ms）；`PreloadEnd` 用
//!   `timeout*1000`；`PreloadEndEx` 传 `0`；`PreloadRefresh` 传 `4`；
//!   `PreloadGen*` 按 **E-0221 2026-12-07 增补（未决3 闭合）** 落盘字节契约：
//!   空名两道门早退→写支全文件（头行/逐条转义/PreloadEnd 行/收尾行＋Storm!548
//!   通道 CRLF；详见 [`build_preload_gen_script`] 与本模块 E-0221 注记）。
//!   2026-12-07 消费窗勘误候选：End 数值=经过秒数（非 S14 摘要的 u32(d×10^7)/1000
//!   模型——该模型漏了与 conv ×10^7 相消的 ÷10^7；原始字节链详见
//!   [`preload_end_value`]，勘误候选归取证窗复核）。
//!
//! **单一真相**：地图旗与游戏速度的承载是会话宿主面
//! （[`crate::script_runtime::tick_exec::MapHostState`] 的 `map_flags`/`game_speed`，
//! `IsMapFlagSet`/`GetGameSpeed` 的读侧）；本域只提供位运算纯函数
//! （[`apply_map_flag`]/[`game_speed_update`]）与拦截计数，不留第二份副本。
//!
//! **磁盘 I/O 边界**：本域只做路径安全检查与交界事件（[`SaveIoEvent`]），不伪造落盘
//! 成功；真实持久化归宿主存档接口（U-M2/U-M3）。

use std::collections::BTreeMap;
use std::path::Path;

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
/// `PreloadEnd` 毫秒系数 ＆ `PreloadGenEnd` 尾行除数（同址 `[0x6f95668c] = 1000.0f`，
/// 盘上常量——两用途单一真相；E-0221 摘要 S6/E-0328 增补一同址复核）。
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
/// `PreloadGenEnd` 头行（`0x6f970ccc`；串内自带 `\n`，Storm!548 通道再追加 CRLF）。
pub const PRELOAD_GEN_HEADER: &str = "function PreloadFiles takes nothing returns nothing\n";
/// `PreloadGenEnd` 条目行（`0x6f970d04`；`%s`=转义后条目，行尾 CRLF 由通道追加）。
pub const PRELOAD_GEN_ITEM_FMT: &str = "\tcall Preload( \"%s\" )";
/// `PreloadGenEnd` 尾行（`0x6f970d1c`；MSVC `%.01f`＝precision 1；行尾 CRLF 通道追加）。
pub const PRELOAD_GEN_END_FMT: &str = "\tcall PreloadEnd( %.01f )";
/// `PreloadGenEnd` 收尾行（`0x6f970d38`；串内三个 LF，行尾 CRLF 通道追加）。
pub const PRELOAD_GEN_FOOTER: &str = "\nendfunction\n\n";
/// Storm!548 行尾常量（`0x150433ac`＝`0d 0a 00`；每写自动追加，NUL 不计数）。
pub const PRELOAD_GEN_CHANNEL_EOL: &str = "\r\n";
/// 条目转义源界（写支 `min(Storm!506 strlen, 0x104)`；E-0221 摘要 S16）。
pub const PRELOAD_ENTRY_SRC_CAP: usize = 0x104;
/// 条目转义目的位守卫（目的位 `>0x102` 停——可完成终止于 0x103 的转义对）。
pub const PRELOAD_ENTRY_DEST_GUARD: usize = 0x102;
/// conv 偏置全常数（`0x6f1550b0`：`add ecx,0xB6109100`＋进位 `adc eax,2` ＝
/// `t + 0x2B6109100`；11644473600＝1601→1970 FILETIME 纪元秒差——秒→100ns 换算器
/// 被喂 GetTickCount 毫秒的原版怪癖；差中相消，不影响 End 数值）。
pub const PRELOAD_END_EPOCH_BIAS: u64 = 0x2_B610_9100;
/// conv 乘数 ＆ `_aulldiv` 除数（`0x989680`＝10^7——×10^7 与 ÷10^7 在 64 位差中
/// 精确相消；E-0221 摘要 S14/FUN_6f216050 字节链）。
pub const PRELOAD_END_TICK_SCALE: u64 = 10_000_000;
/// u32→double 修正表高格（`[0x6f9517c0+8]`＝2^32；低格 0.0——E-0328 增补一同址）。
pub const PRELOAD_END_U32_FIX: f64 = 4_294_967_296.0;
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

/// `VersionSupported` 表初始化写门阈值表（E-0319 增补 JGAP-EV Q8：`[esi*4 +
/// 0x6fb592c8]`＝兼容矩阵第二行区——`0x6fb592b8=[[1,0],[1,1]]`＋0x10；emu E7
/// 行为对合：esi=0 阈 1（`1≥1` 真）、esi=1 阈 2（`1≥2` 假））。
pub const VERSION_SUPPORTED_THRESHOLDS: [u32; 2] = [1, 2];

/// `FUN_6f029960` 初始化循环（`0x6f0299d0..0x6f029a48`）每槽的两门输入——
/// Storm 依赖段（记录查找 `FUN_6f1206dc`／版本串解析 `FUN_6f0545c0`）的产品
/// 显式输入面。JGAP-EV 沿留移交原域：记录名表 `[0x6fb592d0]`、匹配三元
/// `[0x6fb592d8]` 静态内容与两 callee 深体未入档——自动接线所缺字段，取证
/// 补齐前由会话宿主按门结果注入。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VersionSupportedSlotGates {
    /// 门①记录命中（`0x6f0299db call FUN_6f1206dc` 后 `0x6f0299e0 test eax,eax;
    /// je 0x6f029a3e` 跳写）。
    pub record_hit: bool,
    /// 门③版本串匹配（`0x6f0299fa call FUN_6f0545c0` 解析值对 `[0x6fb592d8]`
    /// 三元比对后 `0x6f029a26 test edx,edx; je 0x6f029a3e` 跳写）。
    pub version_string_match: bool,
}

/// 写值幂语（`0x6f029a2d cmp eax,[esi*4+0x6fb592c8]`＋`0x6f029a34 sbb eax,eax`＋
/// `0x6f029a36 inc eax`，全程无符号）：`(version ≥ [阈值表][index]) as u32`。
/// 对合 emu E7 写值段直驱四向量（`0x6f029a2a..0x6f029a3e` 段真字节、绕 Storm
/// 依赖壳与三门）。
pub fn version_supported_write_value(index: usize, version: i32) -> u32 {
    u32::from((version as u32) >= VERSION_SUPPORTED_THRESHOLDS[index])
}

/// `FUN_6f029960` 单槽写门（写站 `0x6f029a37`；E-0319 增补 JGAP-EV Q8）。
///
/// 门序转录：①记录命中（`0x6f0299e0 test eax,eax; je 0x6f029a3e`）→
/// ②`index < version`（`0x6f0299e4 cmp esi,[ebp-0x60]; jae 0x6f029a3e` 跳写，
/// 无符号比较）→③版本串匹配（`0x6f029a26 test edx,edx; je 0x6f029a3e`）。
/// 三门全过返回 `Some([`[`version_supported_write_value`]`](index, version))`；
/// 任一门不过返回 `None`＝跳写（emu E7 写门毒化保持向量 `['0xdead','0xbeef']`
/// ——原槽值不动）。
pub fn version_supported_slot_write(
    index: usize,
    version: i32,
    gates: VersionSupportedSlotGates,
) -> Option<u32> {
    if !gates.record_hit {
        return None;
    }
    if (index as u32) >= version as u32 {
        return None;
    }
    if !gates.version_string_match {
        return None;
    }
    Some(version_supported_write_value(index, version))
}

/// `FUN_6f029960` 初始化循环转录（esi=0..2；`ebx += 0x20`×2 项、`0x6f029a45
/// cmp ebx,0x40` 界）：门过槽写（`0x6f029a37 mov [esi*4+0x6fbb80e0],eax`）、
/// 跳写槽保留 `table` 原值。新会话从零表（BSS 语义）起步：RoC（version=0）
/// 两槽全跳写＝表保持 `[0,0]`；满足已证初始化条件（两门真）的 TFT
/// （version=1）仅 slot0 过门写 1、slot1 被 `jae` 跳写＝`[1,0]`（emu E7 定谳：
/// 版本号<表项数的槽位恒不可达）。
pub fn version_supported_table_init(
    table: &mut [i32; 2],
    version: i32,
    slot_gates: [VersionSupportedSlotGates; 2],
) {
    for (esi, slot) in table.iter_mut().enumerate() {
        if let Some(v) = version_supported_slot_write(esi, version, slot_gates[esi]) {
            *slot = v as i32;
        }
    }
}

/// 磁盘 I/O 族共享门 `FUN_6f1da950`（E-0319 增补 JGAP-EV Q8；E-0319 未决⑤定性勘正＝
/// 本体是**门**非存/读档体）。10 条全体转录：`call FUN_6f30e910; test; jne→L`→
/// `call FUN_6f30e9a0; test; jne→L`→`mov eax,1; ret`；`L: xor eax,eax; ret`——
/// 两门任一非零返 `false`（不可写盘），双零返 `true`（可写盘）。
///
/// 输入＝两门返回值非零（E-0319 增补 Q8B-EV2 §②③ 极性列填真）：
/// `single_player_gate`＝`FUN_6f30e910()`＝[`crate::camstate::state_tag_alive`]——
/// `[CNetSession+0x2288]` tag ∈ {NONE `0x4e4f4e45`, POOL `0x4c4f4f50`}（或会话空）→ 0、
/// **BNET `0x424e4554` 等其余 → 1**（tag 值域三常量见 [`NET_SESSION_TAG_DOMAIN`]，
/// 以 dword 值为准；R150 prose `'LOOP'` 串装饰读法作废）；
/// `replay_active_gate`＝`FUN_6f30e9a0()`＝[`net_session_in_game_latch`]——
/// `[session+0x610]==1`（值域 {0,1}＝对局会话在局门；R150「录像门」标签收窄——
/// 录像回放∈会话内、单机对局同在局，E-0278 面①同体全局门）。产品经会话宿主窄输入
/// 承载（[`crate::script_runtime::tick_exec::TickExecCore`] 的 `multiplayer`/`replay`，
/// M2-W 单一真相，输入建模不变）。
#[inline]
pub fn disk_io_gate(single_player_gate: bool, replay_active_gate: bool) -> bool {
    !(single_player_gate || replay_active_gate)
}

/// `FUN_6f1da950` 门 E8 调用者七站（jgap-ev-static §Q8 门共享面行；E-0319 增补
/// Q8B-EV2 §① 六站门序逐字节定谳）：站址落在（native 入口, 次一 native 入口）区间内
/// （`evidence/summaries/e0211-natives.txt` Game.dll 行块）＝磁盘 I/O 族逐名共享；
/// 第 4 列＝门站偏移（+0x17..+0x1e 近入口，Reload +0x7）。
///
/// **六站一律「门→路径检查 `FUN_6f1e2580`」序（盘门居首）**；逐站体内序（A5 listing）：
/// CopySaveGame＝门→事件窗（FUN_6f1e5d90+`add eax,0x80200` 双比较 0x80303/0x80300）→
/// 计数门 `[host+0x3e8]<0x10`（jge 拒）→**inc+写回（0x6f1dba49-4a）→串解析
/// FUN_6f1fba20×2→路径检查×2（0x6f1dba75/0x6f1dbaa8）——路径失败也已计数**（gate-reject
/// 不计数不变）；SaveGame＝门→串解析 FUN_6f0516f0（resolved null/空串双站 0x6f1f36fd/
/// 0x6f1f3701）→危险串预检 [`SAVE_GAME_DANGER_LITERALS`]（FUN_6f81915a×2）→重入锁
/// `[host+0x3e4]`→置锁 1→路径检查（0x6f1f374f，置锁后；其拒集＝预检集→预检过则恒过
/// ＝引擎死支沿注）；LoadGame＝门→raw null 站（0x6f1f0657）→串解析→路径检查；
/// SaveGameExists＝门→串解析→路径检查（**返回值弃置** 0x6f1f380e-14 直落 FUN_6f156850
/// ——该名拒面语义归 FUN_6f156850 深体，E-0328「拒 ../:」归位待复核＝勘误候选登记）；
/// Remove/Rename＝门→串解析(×2)→路径检查(×2)。R150 prose「+0x11b／盘门居末」双重勘误
/// （+0x11b 系 −0x6f1db8f0 错基，实际入口 0x6f1db9f0）。
/// `SaveGameCache` 0x6f1f3790 **不在列**——其体不经本门（解析 null→静默；写档核
/// FUN_6f2293b0 头站自带门链 FUN_6f30e9a0/FUN_6f30e910——见 [`CACHE_KERNEL_GATE_CHAIN`]）。
/// `(native 名, native 入口, 门站址, 门站偏移)`。
pub const DISK_IO_GATE_SITES: [(&str, u32, u32, u32); 7] = [
    ("CopySaveGame", 0x6f1d_b9f0, 0x6f1d_ba0b, 0x1b),
    ("LoadGame", 0x6f1f_0630, 0x6f1f_064e, 0x1e),
    ("ReloadGameCachesFromDisk", 0x6f1f_2c40, 0x6f1f_2c47, 0x7),
    ("RemoveSaveDirectory", 0x6f1f_2e10, 0x6f1f_2e27, 0x17),
    ("RenameSaveDirectory", 0x6f1f_3010, 0x6f1f_302b, 0x1b),
    ("SaveGame", 0x6f1f_36d0, 0x6f1f_36e7, 0x17),
    ("SaveGameExists", 0x6f1f_37c0, 0x6f1f_37d7, 0x17),
];

/// SaveGame 危险串预检字面量（`FUN_6f81915a(path, lit)` ×2 实参直读；E-0319 增补
/// Q8B-EV2 A5：`0x6f962f38 = b'..\x00\x00'`／`0x6f9670d0 = b':\x00\x00\x00'`；
/// 命中（返非零）即置锁前拒——E-0328「拒 ../: 经 0x6f1e2580」并叙勘正＝危险串属
/// 预检 FUN_6f81915a 非路径检查器）。`(字面量, 串 VA)`。
pub const SAVE_GAME_DANGER_LITERALS: [(&str, u32); 2] = [("..", 0x6f962_f38), (":", 0x6f967_0d0)];

// ===== C18：`[CNetSession+0x2288]` tag 域全谱（E-0319 增补 Q8B-EV2 §②，.text
// disp32=0x2288 全扫描 13 站）=====

/// BNet tag `0x424e4554`（BE 读 "BNET"；EV2 新录——比较域站 FUN_6f30d990 0x6f30d9a4，
/// E-0213/E-0231 均未录）。NONE/POOL 正身＝[`crate::camstate::STATE_TAG_NONE`]/
/// [`crate::camstate::STATE_TAG_POOL`]（const join 单源不复制）。
pub const NET_SESSION_TAG_BNET: u32 = 0x424e_4554;

/// tag 三常量表（值域定谳；imm 写站恰双站＝ctor FUN_6f3011e0 0x6f301444／teardown
/// FUN_6f30d6f0 0x6f30d70a（伴 `[+0x228c]=0`）、动态写恰一站＝FUN_6f30e610 信息装配
/// BNet 带 0x6f30e7ca；串装饰读序两形并存（POOL=LE "POOL"／BNET·NONE=BE 读）**以
/// dword 值为准**——E-0213 增补#2 NONE 勘误收口＝0x4e4f4e45 非 0x454e4f4e）。
pub const NET_SESSION_TAG_DOMAIN: [(&str, u32); 3] = [
    ("NONE", crate::camstate::STATE_TAG_NONE),
    ("POOL", crate::camstate::STATE_TAG_POOL),
    ("BNET", NET_SESSION_TAG_BNET),
];

/// `FUN_6f30d990` BNet tag 卫门值取体（`cmp [x+0x2288],0x424e4554; jne→0;
/// mov eax,[x+0x228c]; ret`）：tag==BNET 返 `[+0x228c]` 信息值，否则 0。
/// FUN_6f30cd70（11 条）＝FUN_6f30e910（49B，[`crate::camstate::state_tag_alive`]
/// 语义）同构孪生（thiscall 直读版，无 FUN_6f04efb0 会话进入；同 POOL/NONE 对→0/1）；
/// FUN_6f30e2d0＝纯 getter（`mov eax,[x+0x2288]; ret`）。
pub fn net_session_tag_bnet_info(tag: u32, info_0x228c: u32) -> u32 {
    if tag == NET_SESSION_TAG_BNET {
        info_0x228c
    } else {
        0
    }
}

// ===== C19：`[CNetSession+0x610]` 值域 {0,1} 双投影（E-0319 增补 Q8B-EV2 §③，
// .text disp32=0x610 全扫描 58 站＝会话带 28＋带外 30 他域异物）=====

/// 会话带 imm 写方全谱 {0×5, 1×1}（ctor FUN_6f3011e0 0x6f3014fc／walk 前置态机
/// FUN_6f3098d0 0x6f309b3c·0x6f309bca／**GameCreate/Join latch 1 站 0x6f309c07**／
/// 会话复位 FUN_6f311f50 0x6f312194；会话带零 `[reg]` 动态写站；寄存器算址写站未扫
/// ＝负结论限 direct disp32 域）⇒ 值域定谳 `{0,1}`：0=无会话（ctor 初装/复位/前置）、
/// 1=对局会话 latch。槽读法（时钟泵 `imul [x+0x610],0x304` 槽索引 0x6f30ff3a/
/// 0x6f311045、发送门 FUN_6f30f1b0 入站槽==`[+0x610]` 等）与布尔读法＝同值域两投影。
pub const NET_SESSION_LATCH_DOMAIN: [u32; 2] = [0, 1];

/// `FUN_6f30e9a0` 布尔投影（`cmp [x+0x610],1; sete al`，29B/8 条全录）＝
/// **对局会话在局门**（原「录像门」标签收窄——录像回放∈会话内、单机对局同在局；
/// 磁盘 I/O 族门语义不变）。同体消费：FUN_6f30e320 `cmp [x+0x610],0`→流逝 1.0 形
/// （E-0313 契约字节对合）。
#[inline]
pub fn net_session_in_game_latch(latch_0x610: u32) -> bool {
    latch_0x610 == 1
}

// ===== C20：写档核/重载核/两真体站级转录（E-0319 增补 Q8B-EV2 §④⑤）。
// 以证据闭合度为界：门链/名串/帧构站与版本门落码；容器压缩/AsyncFile/磁盘写入
// ＝E-0214/E-0092 映射域边界沿留（不落码不冒充）。=====

/// CAgent 基 tag `'lga+'`（`0x2b61676c`；E-0319 §4 校验器阶梯 36 份同值——
/// FUN_6f1cf890 解析梯同常量再证＝未决① 4CC 归属旁证）。
pub const CAGENT_TAG_LGA_PLUS: u32 = 0x2b61_676c;

/// 写档核/重载核共享门链五站（两核同构段：写档核 0x6f2293e2..0x6f229423／重载核
/// 0x6f21a360..0x6f21a3d8）。`pass_when`＝该站返回值语义（`false`＝`==0` 通过——
/// 前两门已闭合＝会话窄输入承载；`true`＝`!=0` 通过——后三站体未入档＝决策链
/// 显式输入，沿留）。
pub const CACHE_KERNEL_GATE_CHAIN: [(&str, u32, bool); 5] = [
    ("FUN_6f30e9a0", 0x6f30_e9a0, false),
    ("FUN_6f30e910", 0x6f30_e910, false),
    ("FUN_6f214220", 0x6f21_4220, true),
    ("FUN_6f209810", 0x6f20_9810, true),
    ("FUN_6f215550", 0x6f21_5550, true),
];

/// 写档核/重载核共享门链输入（前两门＝C19/C18 会话窄输入投影；后三门＝体未入档的
/// 宿主显式输入，`None`＝未注入沿留——决策链在该站登记未解析，不猜）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CacheKernelGateInputs {
    /// `FUN_6f30e9a0()==1`（在局，站 0x6f2293e2/0x6f21a360）→ abort。
    pub in_game: bool,
    /// `FUN_6f30e910()==1`（非单机，站 0x6f2293ef/0x6f21a36d）→ abort。
    pub not_single: bool,
    /// `FUN_6f214220()==0` → abort（体未入档）。
    pub gate_214220_zero: Option<bool>,
    /// `FUN_6f209810()==0` → abort（体未入档）。
    pub gate_209810_zero: Option<bool>,
    /// `FUN_6f215550()==0` → abort（体未入档）。
    pub gate_215550_zero: Option<bool>,
    /// `FUN_6f0516f0([cache+0x24])` cache 名串解析非 null（写档核站 0x6f229439
    /// test/je；重载核 0x6f21a43e）。
    pub cache_name_resolved: bool,
}

/// 写档核 `FUN_6f2293b0`（382B/103 条，0x6f2293b0..0x6f22952e；SEH 帧 `sub esp,0x454`）
/// 站级决策结果（abort 形＝`xor eax,eax` 返 0，站 0x6f229510；**栈参 gamecache 句柄
/// `[ebp+8]` 零站未读＝效验 token 语义**——SaveGameCache 0x6f1f3790 尾跳 0x6f1f37af
/// jmp 形＝其触发站，E-0214 未决②闭半）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CacheWriteKernelOutcome {
    /// 门链 abort（站返回值＝abort 形；站名＋VA）。
    GateAbort(&'static str, u32),
    /// 深体门显式输入未注入（沿留——不猜，站名＋VA）。
    GateUnresolved(&'static str, u32),
    /// cache 名串 null（`FUN_6f0516f0` 站 0x6f229431/0x6f229437 test/je）。
    NameStringNull,
    /// `[ctx+0x64] cmp 0x400; jae`（站 0x6f229496/0x6f22949b）跳写体——store 已构
    /// （FUN_6f2f1980(0x800,1)）、头未写。
    IndexOobSkip {
        /// `[ctx+0x64]` 索引。
        index_0x64: u32,
    },
    /// `cmp [ebp-0x44c],0x800000; ja`（站 0x6f2294c2/0x6f2294cc；伪码 <0x800001 的
    /// 字节等价形）跳写体。
    PayloadTooLargeSkip {
        /// 写体字节读数。
        payload_bytes: u32,
    },
    /// 过全链：路径拼（FUN_6f120634/6f12063a×2，分隔 `[0x6fa6acc0]`）→store 构→
    /// FUN_6f04e110(idx)+FUN_6f1fd040(store,ctx+0x3c)+FUN_6f78b3e0→写体
    /// FUN_6f2f2a50(store, 路径, FUN_6f30e2b0(), 0x1b, 0x17ab)（FUN_6f30e2b0 消费站
    /// 0x6f2294d5 E-0214 对合）→头写 FUN_6f2f2bd0→dtor FUN_6f2f1c20（容器压缩/
    /// AsyncFile 盘面映射域＝E-0092/E-0214 沿留）。
    Commit,
}

/// 写档核站级决策链转录（门链序＝[`CACHE_KERNEL_GATE_CHAIN`]→名串→0x400 门→
/// 0x800000 门→Commit 站集）。
pub fn save_cache_write_kernel_walk(
    gates: &CacheKernelGateInputs,
    ctx_index_0x64: u32,
    payload_bytes_0x44c: u32,
) -> CacheWriteKernelOutcome {
    if gates.in_game {
        return CacheWriteKernelOutcome::GateAbort("FUN_6f30e9a0", 0x6f30_e9a0);
    }
    if gates.not_single {
        return CacheWriteKernelOutcome::GateAbort("FUN_6f30e910", 0x6f30_e910);
    }
    for (name, va, zero) in [
        ("FUN_6f214220", 0x6f21_4220, gates.gate_214220_zero),
        ("FUN_6f209810", 0x6f20_9810, gates.gate_209810_zero),
        ("FUN_6f215550", 0x6f21_5550, gates.gate_215550_zero),
    ] {
        match zero {
            None => return CacheWriteKernelOutcome::GateUnresolved(name, va),
            Some(true) => return CacheWriteKernelOutcome::GateAbort(name, va),
            Some(false) => {}
        }
    }
    if !gates.cache_name_resolved {
        return CacheWriteKernelOutcome::NameStringNull;
    }
    if ctx_index_0x64 >= 0x400 {
        return CacheWriteKernelOutcome::IndexOobSkip {
            index_0x64: ctx_index_0x64,
        };
    }
    if payload_bytes_0x44c > 0x800_000 {
        return CacheWriteKernelOutcome::PayloadTooLargeSkip {
            payload_bytes: payload_bytes_0x44c,
        };
    }
    CacheWriteKernelOutcome::Commit
}

/// 重载核 `FUN_6f21a330`（583B/155 条，0x6f21a330..0x6f21a577；`ret 4`）专有站输入
/// （门链共享 [`CacheKernelGateInputs`]；路径拼＝RCString(vt 0x6f952f7c)：esi
/// （FUN_6f209810 出参）==0→`"Save\WorldEdit\"` 0x6f970750／else 分隔 0x6fa6acc0，
/// ＋`"Campaigns.w3v"` 0x6f9670ec＋ctx+0x24）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReloadKernelSourceInputs {
    /// OR 链第一支：源档存在查询 `FUN_6f156850(path)≠0`（站 0x6f21a447/0x6f21a44f）。
    pub campaign_entry_exists: bool,
    /// OR 链第三支：`FUN_6f2293b0(ctx)≠0`（写档核重写支，站 0x6f21a459/0x6f21a45e）。
    pub write_kernel_ok: bool,
    /// 栈参 `param_1`（≠0 臂＝FUN_6f21ae40(0)+`[ctx+0x64]=0` 复位，站 0x6f21a4b6/
    /// 0x6f21a4c0；ReloadGameCachesFromDisk 薄转发 FUN_6f226c50 传 1、惰建零参臂传 0）。
    pub param_1: u32,
    /// OR 链后头读 `FUN_6f2f2830`（站 0x6f21a47c/0x6f21a481）。
    pub header_read_ok: bool,
    /// store(0x800,1) 开读 `FUN_6f2f2530`（站 0x6f21a4a9/0x6f21a4ae）。
    pub store_open_ok: bool,
}

/// 重载核站级决策结果（`[ebp-0x46c]`＝头读出参版本；失败臂均 esi=0 → eax=0）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReloadKernelOutcome {
    /// 门链 abort（同 [`CacheWriteKernelOutcome::GateAbort`]）。
    GateAbort(&'static str, u32),
    /// 深体门显式输入未注入（沿留）。
    GateUnresolved(&'static str, u32),
    /// OR 链全零（entry 不存在 ∧ param_1==0 ∧ 写档核失败；站 0x6f21a485）。
    SourceMissing,
    /// 头读 `FUN_6f2f2830==0`（站 0x6f21a483→0x6f21a485）。
    HeaderReadFail,
    /// store 开读 `FUN_6f2f2530==0`（站 0x6f21a4b0→0x6f21a530）。
    StoreOpenFail,
    /// `[ebp-0x46c] < 0x1182` 旧格式支（站 0x6f21a4c7/0x6f21a4d1 jae 反向）：
    /// FUN_6f214680("Campaigns.w3v",1)→FUN_6f206980→FUN_6f2293b0 重写→esi=1。
    LegacyFormatRewritten {
        /// 头读出参版本。
        saved_version: u32,
    },
    /// `≥ 0x1182` 新格式支（站 0x6f21a4d1 jae→0x6f21a500）：FUN_6f04d490 出参→
    /// `[ctx+0x64]`←版本→FUN_6f1fbe80→esi=1。
    CurrentFormatIngested {
        /// 头读出参版本。
        saved_version: u32,
    },
}

/// 重载核站级决策链转录（门链→OR 链→头读→store 开读→param_1 臂→0x1182 版本门；
/// `param_1≠0` 臂在 store 开读成功后、版本门前执行＝站序沿注）。
pub fn reload_game_caches_kernel_walk(
    gates: &CacheKernelGateInputs,
    source: &ReloadKernelSourceInputs,
    saved_version_0x46c: u32,
) -> ReloadKernelOutcome {
    if gates.in_game {
        return ReloadKernelOutcome::GateAbort("FUN_6f30e9a0", 0x6f30_e9a0);
    }
    if gates.not_single {
        return ReloadKernelOutcome::GateAbort("FUN_6f30e910", 0x6f30_e910);
    }
    for (name, va, zero) in [
        ("FUN_6f214220", 0x6f21_4220, gates.gate_214220_zero),
        ("FUN_6f209810", 0x6f20_9810, gates.gate_209810_zero),
        ("FUN_6f215550", 0x6f21_5550, gates.gate_215550_zero),
    ] {
        match zero {
            None => return ReloadKernelOutcome::GateUnresolved(name, va),
            Some(true) => return ReloadKernelOutcome::GateAbort(name, va),
            Some(false) => {}
        }
    }
    if !source.campaign_entry_exists && source.param_1 == 0 && !source.write_kernel_ok {
        return ReloadKernelOutcome::SourceMissing;
    }
    if !source.header_read_ok {
        return ReloadKernelOutcome::HeaderReadFail;
    }
    if !source.store_open_ok {
        return ReloadKernelOutcome::StoreOpenFail;
    }
    if saved_version_0x46c < 0x1182 {
        ReloadKernelOutcome::LegacyFormatRewritten {
            saved_version: saved_version_0x46c,
        }
    } else {
        ReloadKernelOutcome::CurrentFormatIngested {
            saved_version: saved_version_0x46c,
        }
    }
}

/// `FUN_6f1c3170`（42B/15 条）gamecache 上下文惰建臂：`cmp [host+0x400],0`→零则
/// `FUN_6f1c12d0(0,0,0;ctxslot)` 惰建＋**建后即 `push 0; call FUN_6f21a330`**（重载核
/// 零参臂＝param_1=0 跳过 FUN_6f21ae40/`[ctx+0x64]` 复位臂）→返 `[host+0x400]`
/// （E-0319 §2「惰性建」读法补全；全消费方＝InitGameCache/Store*/SaveGameCache/
/// ReloadGameCachesFromDisk 链在档）。`lazy_create`＝FUN_6f1c12d0 惰建体（未入档
/// 沿留）的宿主供给面；返 `(槽值, 惰建发生, 建后零参重载核运行)`。零参臂读盘面
/// （Campaigns.w3v）＝E-0092 映射域沿留。
pub fn gamecache_ctx_ensure(slot_400: u32, lazy_create: impl FnOnce() -> u32) -> (u32, bool, bool) {
    if slot_400 == 0 {
        (lazy_create(), true, true)
    } else {
        (slot_400, false, false)
    }
}

/// `FUN_6f1cf890`（310B/112 条）gamecache 句柄解析梯布尔投影：null→0（`false`，
/// `test esi,esi` 零返形）→会话进入 FUN_6f1c3200(`[0x6fbe4238]`)→句柄表链
/// （FUN_6f268380/FUN_6f1d3d20/FUN_6f037350）→**'lga+' tag 门**（`cmp [x+0xc],
/// 0x2b61676c; sete cl; cmovne`）∧**存活门**（`[x+0x20]==0` 为活）→返对象（`true`）
/// ＋`inc [rec+4]` 引用计数（站 0x6f1cf92f）→TRefCnt 尾三释放＝栈面沿注不建模；
/// 任一门败→0。E-0319 §4 校验器阶梯同款全形。
pub fn gamecache_resolve_ladder(null_handle: bool, tag_0xc: u32, alive_0x20_zero: bool) -> bool {
    !null_handle && tag_0xc == CAGENT_TAG_LGA_PLUS && alive_0x20_zero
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

/// `PreloadGenEnd` 条目转义（写支 `FUN_6f2124e0` 转义内环字节转录，E-0221 摘要 S16）：
/// 源界 `min(len, [`[`PRELOAD_ENTRY_SRC_CAP`]`])`；目的位 `>`[`PRELOAD_ENTRY_DEST_GUARD`]`
/// 停（可完成终止于 0x103 的转义对）；唯一转义种类 `\`→`\\`。
pub fn escape_preload_entry(src: &[u8]) -> Vec<u8> {
    let limit = src.len().min(PRELOAD_ENTRY_SRC_CAP);
    let mut out = Vec::with_capacity(PRELOAD_ENTRY_SRC_CAP);
    let mut dest = 0usize;
    for &b in &src[..limit] {
        if dest > PRELOAD_ENTRY_DEST_GUARD {
            break;
        }
        out.push(b);
        dest += 1;
        if b == b'\\' {
            out.push(b'\\');
            dest += 1;
        }
    }
    out
}

/// `PreloadGenEnd` 尾行数值链（2026-12-07 消费窗字节定谳）。
///
/// 机械链（Game.dll 本窗零桥反汇编，与 E-0221 探针断言交叉）：
/// - conv `0x6f1550b0`：`A = t + [`[`PRELOAD_END_EPOCH_BIAS`]`]`（64 位无溢出），
///   conv(t) = `A × [`[`PRELOAD_END_TICK_SCALE`]`]`；
/// - `FUN_6f216050`：`diff = conv(now) − conv(start)`（偏置在差中精确相消）→
///   `_aulldiv` **无符号** ÷ 10^7 → 商低 dword（`0x6f212644` 存 EAX）；
/// - writer 管线 `0x6f212858..`：`cvtdq2pd → addsd [`[`PRELOAD_END_U32_FIX`]` 修正]
///   → cvtpd2ps → divss [`[`PRELOAD_END_SCALE`]`=1000.0f] → cvtps2pd`。
///
/// ×10^7 与 ÷10^7 相消 ⇒ 商 = `now − start` 恰好还原，**写入值 = u32(毫秒差) ÷ 1000
/// ＝经过秒数**。E-0221 摘要 S14「u32(d×10^7)/1000」为漏除 ÷10^7 的误建模（勘误
/// 候选①归取证窗复核）；回绕形状（now < start，无符号除负差）由本函数逐字节复现。
pub fn preload_end_value(now_tick: u32, start_tick: u32) -> f64 {
    let conv = |t: u32| {
        ((t as u64).wrapping_add(PRELOAD_END_EPOCH_BIAS)).wrapping_mul(PRELOAD_END_TICK_SCALE)
    };
    let diff = conv(now_tick).wrapping_sub(conv(start_tick));
    let eax = (diff / PRELOAD_END_TICK_SCALE) as u32;
    let signed = eax as i32;
    let mut v = signed as f64; // cvtdq2pd
    if signed < 0 {
        v += PRELOAD_END_U32_FIX; // addsd 修正表（[0x6f9517c0] = {0.0, 2^32}）
    }
    let scaled = v as f32; // cvtpd2ps
    let divided = scaled / PRELOAD_END_SCALE; // divss [0x6f95668c] = 1000.0f
    divided as f64 // cvtps2pd（vsprintf 变参）
}

/// 尾行数值格式化（MSVC `vsprintf "%.01f"`＝precision 1；E-0221 摘要 S5 字节）。
///
/// 未决：二进制精确 x.x5 tie 的舍入方向（MSVCR120 half-away vs half-even）未对拍
/// ——非 tie 向量已全覆盖，tie 方向归真机（交接任务记录未决 2）。
fn format_preload_end_value(value: f64) -> String {
    format!("{:.1}", value)
}

/// `PreloadGenEnd` 完整文件字节（E-0221 2026-12-07 增补＝摘要 S5 组成；条目序＝
/// `PreloadState::requests` 入队 FIFO 原样；空表照写骨架）。
///
/// 逐写模型＝Storm!548「格式文本＋通道 CRLF」：
/// 头行（串内 LF＋CRLF）｜逐条（转义后条目＋CRLF）｜PreloadEnd 行（＋CRLF）｜
/// 收尾行（串内三 LF＋CRLF）。
pub fn build_preload_gen_script(entries: &[&str], end_value: f64) -> String {
    let (item_head, item_tail) = PRELOAD_GEN_ITEM_FMT
        .split_once("%s")
        .expect("条目格式串含 %s 占位（0x6f970d04）");
    let mut out = String::from(PRELOAD_GEN_HEADER);
    out.push_str(PRELOAD_GEN_CHANNEL_EOL);
    for entry in entries {
        out.push_str(item_head);
        // 转义环按字节产 ASCII/原字节；`Preload` 实参为 JASS 串（UTF-8），逐字节
        // 透传与原版逐字节strcpy/写语义一致。
        out.push_str(&String::from_utf8_lossy(&escape_preload_entry(
            entry.as_bytes(),
        )));
        out.push_str(item_tail);
        out.push_str(PRELOAD_GEN_CHANNEL_EOL);
    }
    out.push_str(&PRELOAD_GEN_END_FMT.replace("%.01f", &format_preload_end_value(end_value)));
    out.push_str(PRELOAD_GEN_CHANNEL_EOL);
    out.push_str(PRELOAD_GEN_FOOTER);
    out.push_str(PRELOAD_GEN_CHANNEL_EOL);
    out
}

/// `PreloadGenEnd` 落盘的产品安全边界拒或盘面 I/O 失败。
#[derive(Debug)]
pub enum PreloadGenWriteError {
    /// 产品安全边界拒（[`preload_gen_path_ok`] 未过；不落盘）。
    PathEscape,
    /// 盘面 I/O 失败（原版对应惰性开盘失败→黑洞态形状：写弃、档不建）。
    Io(std::io::Error),
}

/// 产品安全边界（**显式登记，非原版行为**）：复用 `0x6f1e2580` 检查器
/// （[`path_is_safe`]，拒 `..`/`:`）＋ 起始分隔符拒（根相对/UNC 逃逸）。
///
/// 原版透传面（Storm `0x150297b0`：盘符/含反斜杠→CWD 相对、缺省 exe 目录前缀）
/// 允许任意路径成分——其动态半边＝运行期沿留（U-M3）；产品不越界落盘，透传语义
/// 在 `gen_filename` 原样保留（重放登记项）。
pub fn preload_gen_path_ok(filename: &str) -> bool {
    path_is_safe(filename) && !filename.starts_with('\\') && !filename.starts_with('/')
}

/// `PreloadGenEnd` 宿主落盘交界（Storm!542 建档→548 缓冲写→545 flush→541 关档的
/// 产品面）：目标＝`dir.join(filename)`，`std::fs::write` 清零重写已有文件
/// （CreateFileA `CREATE_ALWAYS` 截断同面）。
///
/// **目标根由宿主显式给定**（生产接线点＝预载输出目录；不接原版 exe 目录/CWD——
/// U-M3 动态半边运行期沿留）。测试用受控临时目录，不触原版安装目录。
pub fn write_preload_gen_file(
    dir: &Path,
    filename: &str,
    contents: &str,
) -> Result<usize, PreloadGenWriteError> {
    if !preload_gen_path_ok(filename) {
        return Err(PreloadGenWriteError::PathEscape);
    }
    std::fs::write(dir.join(filename), contents.as_bytes()).map_err(PreloadGenWriteError::Io)?;
    Ok(contents.len())
}

/// 预载域（`CPreloadManager` 内存队列＋`PreloadFiles` 生成——AddRequest FIFO/
/// 查重与写支字节按 E-0221 事实③＋2026-12-07 增补落码）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PreloadState {
    /// 管理器请求队列（AddRequest FIFO 序，大小写敏感内容查重命中不入队）。
    /// 两条入队通道：JASS `Preload` native（后缀门过者入队，E-0328 §5.3）与
    /// Storm!268 开档成功回调（**无后缀门**——S5 样例 `.w3m` 条目即此通道；
    /// 回调面产品未接＝登记未决，直入本模型面承载该通道条目）。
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
    /// AddRequest 查重命中跳过数（intern 等值→Storm!508 大小写敏感内容等值；
    /// 命中整条跳过、序不变——E-0221 事实③/摘要 S17）。
    pub gen_dedup_skips: u32,
    /// 空名两道门早退数（`0x6f1f211e`/`0x6f1f2122`；盘面零动作——native 返回面
    /// 观察点）。
    pub gen_empty_name_rejects: u32,
    /// `[mgr+0xC]`：`PreloadGenStart` 存的 GetTickCount 读数（`0x6f1f2148` 取时站；
    /// 0 初值＝「End 无 Start」确定性形状——写支数值=now/1000）。
    pub gen_start_tick: u32,
    /// `PreloadGenEnd(filename)` 生成的完整文件字节（宿主落盘接口
    /// [`write_preload_gen_file`] 的输入；E-0221 2026-12-07 增补 S5 组成）。
    pub generated_script: Option<String>,
    /// `PreloadGenEnd` 文件名实参（原样——原版透传面的重放登记项）。
    pub gen_filename: Option<String>,
}

impl PreloadState {
    /// `Preload(path)`：按后缀分流（`.mdx`/`.mdl` 与 `.blp`/`.tga`）后入队；
    /// 查重命中（大小写敏感内容等值）跳过不入队（`gen_dedup_skips` 计数）。
    ///
    /// 返回值＝后缀门结果（AddRequest 返回值语义未取证——沿留任务记录未决 8）。
    pub fn preload(&mut self, path: &str) -> bool {
        let lower = path.to_ascii_lowercase();
        let known = lower.ends_with(".mdx")
            || lower.ends_with(".mdl")
            || lower.ends_with(".blp")
            || lower.ends_with(".tga");
        if known {
            if self.requests.iter().any(|r| r == path) {
                self.gen_dedup_skips += 1;
            } else {
                self.requests.push(path.to_string());
            }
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

    /// `PreloadGenClear`：清请求列表（原版 clear 无尾指针复位=沿留任务记录未决 5；
    /// Vec 模型不复现悬挂）。
    pub fn preload_gen_clear(&mut self) {
        self.requests.clear();
    }

    /// `PreloadGenStart`：取时站存 `[mgr+0xC]`（`0x6f1f2148` GetTickCount→
    /// `mov [esi+0xc]`；`now_tick`＝`TickExecCore::set_preload_clock_ms` 注入钟）。
    pub fn preload_gen_start(&mut self, now_tick: u32) {
        self.gen_start_tick = now_tick;
    }

    /// `PreloadGenEnd(filename)`（`0x6f1f2110`＋写支 `FUN_6f2124e0`）：空名两道门
    /// 早退（不建文件不写）；否则按 [`build_preload_gen_script`] 生成完整文件字节
    /// （`now_tick`＝写支取时站 `0x6f212632` 的注入钟读数）。
    ///
    /// 机械序注记：空名门先于写支取时站——空名早退不消费 `now_tick`。
    /// 落盘本身归宿主 [`write_preload_gen_file`]（交界不含盘面）。
    pub fn preload_gen_end(&mut self, filename: &str, now_tick: u32) {
        if filename.is_empty() {
            self.gen_empty_name_rejects += 1;
            return;
        }
        let value = preload_end_value(now_tick, self.gen_start_tick);
        let entries: Vec<&str> = self.requests.iter().map(String::as_str).collect();
        self.generated_script = Some(build_preload_gen_script(&entries, value));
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

// ===== C25：路径检查器 FUN_6f1e2580 参旗语义（E-0319 增补 Q8B-EV4 §①）=====
// 473B/132 条 cdecl `ret 0x10`：ecx=源路径／edx=目的缓冲；栈参 p1=[ebp+8]=容量、
// p2=[ebp+0xc]=尾反斜杠旗、p3=[ebp+0x14]=规范化对象源旗、p4=[ebp+0x10]=存在性检查旗。
// 六站参元组旗语义重解读（Q8C B8 元组）随定谳落码。

/// 六站路径检查容量实参（p1=`[ebp+8]`，恒 0x104）。
pub const PATH_CHECK_CAP: u32 = 0x104;

/// 检查器本体危险串自检两道体序（EV4 §①：FUN_6f81915a edx=`0x6f9670d0` `":"` →
/// `0x6f962f38` `".."`，命中即拒）。EV4 定谳＝检查器本体自含两道——EV2 A5「危险串属
/// SaveGame 预检非检查器」并叙再勘候选（归归属窗复核；拒面行为两读法一致）。
pub const PATH_CHECK_DANGER_ORDER: [(&str, u32); 2] = [(":", 0x6f967_0d0), ("..", 0x6f962_f38)];

/// FUN_6f1e2580 参旗语义（`ret 0x10` 四栈参；寄存器对 ecx=源/edx=目的）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PathCheckFlags {
    /// p1=`[ebp+8]` 终拷容量（FUN_6f120634 cap）。
    pub capacity: u32,
    /// p2=`[ebp+0xc]` 尾反斜杠旗（≠0：strlen<0x103∧末字符≠0x5c→补 `\`）。
    pub trailing_backslash: bool,
    /// p3=`[ebp+0x14]` 规范化对象源旗（≠0 终拷源=规范化对象）。
    pub normalized_source: bool,
    /// p4=`[ebp+0x10]` 存在性检查旗（≠0：存在性双形查询，0→拒）。
    pub existence_check: bool,
}

/// 六站参元组表 `(native 名, (p2,p3,p4))`；p1 恒 [`PATH_CHECK_CAP`]。EV4 §① 六站
/// 重解读：LoadGame＝规范化对象源、无尾反斜杠、无存在性；SaveGameExists/Copy＝原始
/// 缓冲源＋存在性；Remove/Rename#1＝尾反斜杠（目录形）＋规范化＋存在性；SaveGame＝
/// 全零（存在性归后续 FUN_6f1cabf0 存档链）。
pub const PATH_CHECK_SITE_FLAGS: [(&str, [bool; 3]); 7] = [
    ("LoadGame", [false, true, false]),
    ("SaveGameExists", [false, false, true]),
    ("RemoveSaveDirectory", [true, true, true]),
    ("RenameSaveDirectory#1", [true, true, true]),
    ("RenameSaveDirectory#2", [true, false, true]),
    ("SaveGame", [false, false, false]),
    ("CopySaveGame", [false, false, true]), // ×2 站（src/dst 各一）同参
];

/// p3 终拷源选择（`&buf-0x20c`／`&buf-0x108` 两缓冲，EV4 §① 体序⑧）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathCheckDestSource {
    /// p3≠0：FUN_6f153f60(&buf-0x20c,0x104)＋FUN_6f12063a 装的规范化对象。
    NormalizedObject,
    /// p3==0：FUN_6f2a2070 规范化后的中间缓冲。
    IntermediateBuffer,
}

/// FUN_6f1e2580 决策结果（体序＝EV4 §① 十站＋EV5 §⑤⑥ C35/C36 闭合：消除 Q8B-W3
/// `ExistenceUnresolved` 占位与 `relative_base` 显式输入占位）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathCheckOutcome {
    /// null/空串拒（`mov byte ptr [edi],0`＋eax=0；0x6f1e273d 站）。
    NullOrEmpty,
    /// 危险串自检命中（两道，体序 [`PATH_CHECK_DANGER_ORDER`]；写 `dest[0]=0`＋eax=0）。
    DangerLiteral(&'static str),
    /// p4 存在性对偶查询返 0（`FUN_6f156550` 目录／`FUN_6f156850` 非目录文件经
    /// `FUN_6f156c60`→`GetFileAttributesA`；`neg/sbb/inc` 布尔→0→eax=0 拒；注意此时
    /// 跳转 `0x6f1e2740` 不清 `dest[0]`）。
    ExistenceFail {
        /// 选中的存在性查询体 VA（`0x6f156550` 或 `0x6f156850`）。
        probe_va: u32,
        /// 传入存在性查询体的 `&buf-0x20c` 路径。
        probed_path: String,
        /// p3 选出的已拷入 `dest` 的路径（`0x6f1e2740` 出口保留）。
        dest_path: String,
    },
    /// 全过 eax=1（0x6f1e2726）；终拷源＝p3 选源，携带 C36 五体规范化三段产物。
    Accepted {
        /// p3 选终拷源。
        dest_source: PathCheckDestSource,
        /// 按 `p1` 容量截断拷入 `dest` 的最终路径。
        dest_path: String,
        /// C36 规范化链三段产物（`&buf-0x518` / `&buf-0x108` / `&buf-0x20c`）。
        normalized: super::save_path::NormalizedSavePaths,
    },
}

/// p4 存在性查询双形选择：p2≠0→FUN_6f156550（目录存在）；p2==0→FUN_6f156850（非目录文件存在）。
/// 两体已由 Q8B-EV5 G5（C35）体级闭合，见 [`super::save_path::existence_dual_eval`]。
pub fn existence_probe_select(trailing_backslash: bool) -> u32 {
    if trailing_backslash {
        super::save_path::FN_DIR_EXISTS
    } else {
        super::save_path::FN_FILE_EXISTS
    }
}

/// FUN_6f1e2580 体序决策转录（EV4 §①＋EV5 §⑤⑥ C35/C36 全链闭合）：
/// ①null/空串拒（`dest[0]=0`）→②危险串自检两道（先 `":"` 后 `".."`，`dest[0]=0`）→
/// ③④⑤⑥⑦经 C36 五体纯核 [`super::save_path::normalize_save_path`] 联算（`Storm!#501` 拷源
/// →`FUN_6f1e77e0` bit3 补基门→`FUN_6f1c2ec0`/`[CGameState+0x30]+0x24` 地图源→`FUN_6f154050`
/// basename→`FUN_6f1fb720` 剥扩展→`CustomSaves\<stem>\<src>`→`FUN_6f2a2070` Save 三分支→
/// `p2` 尾反斜杠→`FUN_6f153f60`+`Storm!#503` 装 `&buf-0x20c`）→⑧`p3` 选终拷源并按 `p1`
/// 容量拷入 `dest`→⑨`p4≠0` 对 `&buf-0x20c` 经 C35 对偶核
/// [`super::save_path::existence_dual_eval`]（`FUN_6f156550`/`FUN_6f156850`→`FUN_6f156c60`→
/// `GetFileAttributesA`）实判→全过 eax=1。
pub fn path_check_walk(
    source: Option<&str>,
    flags: PathCheckFlags,
    norm_ctx: &super::save_path::PathNormContext<'_>,
    get_file_attributes: impl FnOnce(&str) -> u32,
) -> PathCheckOutcome {
    // ①null/空串拒（0x6f1e273d：dest[0]=0，eax=0）。
    let Some(src) = source.filter(|s| !s.is_empty()) else {
        return PathCheckOutcome::NullOrEmpty;
    };
    // ②危险串自检两道（先 ":" 后 ".."；命中即拒，dest[0]=0，eax=0）。
    for (lit, _) in PATH_CHECK_DANGER_ORDER {
        if src.contains(lit) {
            return PathCheckOutcome::DangerLiteral(lit);
        }
    }
    // ③④⑤⑥⑦：C36 路径规范化链五体联算。
    let normalized = super::save_path::normalize_save_path(src, flags.trailing_backslash, norm_ctx);
    // ⑧：p3 选终拷源（&buf-0x20c 或 &buf-0x108），按 p1 容量经 Storm!#501 拷入 dest。
    let (dest_source, chosen_src) = if flags.normalized_source {
        (
            PathCheckDestSource::NormalizedObject,
            normalized.full_20c.as_str(),
        )
    } else {
        (
            PathCheckDestSource::IntermediateBuffer,
            normalized.intermediate_108.as_str(),
        )
    };
    let dest_path = super::save_path::storm_copy_cap(chosen_src, flags.capacity as usize);
    // ⑨：p4≠0 存在性对偶查询（0x6f1e2707：恒传入 &buf-0x20c）。
    if flags.existence_check {
        let probe_va = existence_probe_select(flags.trailing_backslash);
        let ok = super::save_path::existence_dual_eval(
            flags.trailing_backslash,
            Some(normalized.full_20c.as_str()),
            get_file_attributes,
        );
        if !ok {
            return PathCheckOutcome::ExistenceFail {
                probe_va,
                probed_path: normalized.full_20c,
                dest_path,
            };
        }
    }
    PathCheckOutcome::Accepted {
        dest_source,
        dest_path,
        normalized,
    }
}

pub use super::save_path::{
    custom_saves_gate, dir_exists_eval, existence_dual_eval, file_exists_eval, format_save_root,
    get_file_attributes_wrap, normalize_save_path, path_basename, path_format_literals,
    storm_copy_cap, storm_pack_cap, strip_extension_inplace, FileAttributesResult,
    NormalizedSavePaths, OverrideMapPathBuffer, PathNormContext, SaveRootBranch,
    CUSTOM_SAVES_FLAG_BIT, DAT_OVERRIDE_MAP_PATH_VA, FILE_ATTRIBUTE_DIRECTORY, FN_BASENAME,
    FN_CUSTOM_SAVES_GATE, FN_DIR_EXISTS, FN_FILE_EXISTS, FN_GET_FILE_ATTRIBUTES,
    FN_OVERRIDE_MAP_PATH_GET, FN_OVERRIDE_MAP_PATH_SET, FN_PROFILE_NAME_GET, FN_SAVE_ROOT_FORMAT,
    FN_STRIP_EXTENSION_INPLACE, FN_WORK_DIR_PREFIX, IAT_GET_FILE_ATTRIBUTES_A,
    INVALID_FILE_ATTRIBUTES, NULL_PATH_ASSERT_CODE, PATH_BUF_CAP, STORM_IAT_STUBS,
};

// ===== C29：借出链上游（E-0319 增补 Q8B-EV4 §⑤；FUN_6f1c12d0 惰建链体级闭合）=====

/// gamecache 域 tag getter `FUN_6f214c20`（6B/2 条 `mov eax,0x6763636d; ret`）＝
/// **'gccm'**（BE 读序惯形，对合 'Acrg'→0x41637267 BLIGHT-EV4 在档；
/// callers={FUN_6f1b93b0,FUN_6f1bdc80,FUN_6f1c12d0×3}）。
pub const GAMECACHE_TAG_GCCM: u32 = 0x6763_636d;
/// tag getter 体 VA。
pub const FN_GAMECACHE_TAG_GETTER: u32 = 0x6f21_4c20;

/// 借出链上游钉值（EV4 §⑤；E-0239 事实2/4、E-0215 事实③、E-0245 §33/R166 在档命中即引）。
pub mod borrow_chain {
    /// AGILE 表查体 FUN_6f0219f0（97B/43 条；本窗身份钉）。
    pub const FN_AGILE_LOOKUP: u32 = 0x6f02_19f0;
    /// AGILE 表钉：`mov edi,[0x6fbb82bc]`。
    pub const AGILE_TABLE_VA: u32 = 0x6fbb_82bc;
    /// AGILE 表查内 `call FUN_6f17a710`。
    pub const FN_AGILE_HASH: u32 = 0x6f17_a710;
    /// 域对象槽（AGILE 节点 +0x70）。
    pub const NODE_DOMAIN_OBJ: u32 = 0x70;
    /// +agl 栈上下文构造体 FUN_6f038b20（96B/26 条 ret 4；EV4 §⑤ 体级补全）。
    pub const FN_AGL_CONTEXT: u32 = 0x6f03_8b20;
    /// +0xc 字段构造被调 FUN_6f038a60。
    pub const FN_AGL_FIELD_C: u32 = 0x6f03_8a60;
    /// 借出原语 FUN_6f1012b0（E-0245 §33/R166 在档）。
    pub const FN_BORROW: u32 = 0x6f10_12b0;
    /// is-derived 门 FUN_6f02fbf0（33B/11 条；本窗钉 `0x2b616761`＋尾跳 FUN_6f02fc20）。
    pub const FN_IS_DERIVED_GATE: u32 = 0x6f02_fbf0;
    /// is-derived 门 tag 钉。
    pub const IS_DERIVED_TAG_PIN: u32 = 0x2b61_6761;
    /// is-derived 门尾跳。
    pub const IS_DERIVED_TAIL_JMP: u32 = 0x6f02_fc20;
}

/// FUN_6f038b20 +agl 栈上下文字段布局（EV4 §⑤ 体级补全；ret 4）。运行期值字段
/// （+0xc＝FUN_6f038a60 结果、+0x10＝`[node+0x70]` 域对象）＝宿主显式输入。
pub mod agl_context_layout {
    /// +0 magic `'lga+'`（[`CAGENT_TAG_LGA_PLUS`]）。
    pub const MAGIC: u32 = 0x00;
    /// +4 tag（[`GAMECACHE_TAG_GCCM`]）。
    pub const TAG: u32 = 0x04;
    /// +0xc＝FUN_6f038a60 结果。
    pub const FIELD_C: u32 = 0x0c;
    /// +0x10＝域对象（param_1）。
    pub const DOMAIN_OBJ: u32 = 0x10;
    /// +0x14..+0x20 零域。
    pub const ZERO_SPAN: (u32, u32) = (0x14, 0x20);
    /// +0x24＝-1 哨兵。
    pub const SENTINEL_A: u32 = 0x24;
    /// +0x28＝-1 哨兵。
    pub const SENTINEL_B: u32 = 0x28;
}

/// 借出链上游决策结果（EV4 §⑤ 链序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BorrowChainOutcome {
    /// AGILE 表查未命中（FUN_6f0219f0 零返；未命中支行为未入档＝沿留不猜）。
    AgileMiss,
    /// 命中：`[node+0x70]` 域对象 → FUN_6f038b20 +agl 上下文 → FUN_6f1012b0 借出。
    Borrowed {
        /// AGILE 节点域对象（+0x70）。
        domain_obj: u32,
    },
}

/// 借出链上游决策转录：`FUN_6f214c20()='gccm'` → FUN_6f0219f0(tag) AGILE 表查 →
/// `[node+0x70]` 域对象 → FUN_6f038b20 +agl 栈上下文构造 → FUN_6f1012b0 借出。
/// `agile_node_domain_obj`＝FUN_6f0219f0('gccm') 表查的节点域对象读数（宿主显式
/// 输入；`None`＝表未命中）。is-derived 门 FUN_6f02fbf0 在借出面外侧翼（钉值在档
/// [`borrow_chain::FN_IS_DERIVED_GATE`]）。
pub fn borrow_chain_walk(agile_node_domain_obj: Option<u32>) -> BorrowChainOutcome {
    match agile_node_domain_obj {
        None => BorrowChainOutcome::AgileMiss,
        Some(domain_obj) => BorrowChainOutcome::Borrowed { domain_obj },
    }
}
