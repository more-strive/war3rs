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

// ── 子模块注记：对局流程面按职责分文件承载（2026-12-11 第三轮拆分班）——
// cache_kernel（存读档 I/O 门/存档缓存与重载 kernel 走查/gamecache 域）、state（流状态/战役解锁/作弊态）、
// preload（预载条目转义/末值/生成脚本/落盘与 PreloadState）、path_check（路径检查器 C25）、
// borrow（借出链上游 C29 与两个常量内联 mod）；版本/地图旗/游戏速度/路径安全纯函数留根；
// 对外路径经 glob 再导出零变更 ──
mod borrow;
mod cache_kernel;
mod path_check;
mod preload;
mod state;

pub use borrow::*;
pub use cache_kernel::*;
pub use path_check::*;
pub use preload::*;
pub use state::*;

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
