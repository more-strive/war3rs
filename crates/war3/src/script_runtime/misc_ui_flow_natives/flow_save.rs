//! M5 对局流程 / 存读档 / 版本 / 地图标志 / 作弊 / 预载 / 战役解锁面（E-0328
//! §5.2/§5.3；入口 VA 取静态摘要 §1 名表；状态体＝
//! [`crate::world_runtime::misc_ui_flow::flow_save`]）。
//!
//! **磁盘 I/O 边界**：共享门 `FUN_6f1da950`（E-0319 增补 JGAP-EV Q8 七站＝
//! `CopySaveGame`/`LoadGame`/`ReloadGameCachesFromDisk`/`RemoveSaveDirectory`/
//! `RenameSaveDirectory`/`SaveGame`/`SaveGameExists`；未决⑤定性勘正＝门体非存/读档
//! 本体；增补 Q8B-EV2 §①＝六站门序逐字节——盘门居首、一律门先于路径检查，
//! CopySaveGame 计数站先于路径检查）、路径安全检查（`0x6f1e2580`）与门控
//! （事件窗/计数上限/重入锁）照原版落——
//! 门不过即按原版返 `false` 且不触盘；门过的盘面动作宿主无盘：无返回值两名
//! （`SaveGame`/`LoadGame`）登记交界事件后返回，带布尔返回值四名
//! （`SaveGameExists`/`RemoveSaveDirectory`/`RenameSaveDirectory`/`CopySaveGame`；
//! 真值取决于盘面）登记事件后**结构化拒**（[`NO_SAVE_DISK`]），不伪造。
//! `SaveGameCache`（解析 null→false）/`ReloadGameCachesFromDisk`（共享门站）的
//! 早退面在 [`crate::script_runtime::cache_hashtable_natives`]。

use super::math_str::VERSION_DOMAIN;
use super::{
    bool_arg, bool_slot, handle_slot, int_arg, null_slot, out_string, real_arg, string_slot,
    text_arg, unsupported, NO_SAVE_DISK,
};
use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::TickExecCore;
use crate::world_runtime::misc_ui_flow::flow_save::{
    apply_map_flag, disk_io_gate, game_speed_update, path_is_safe, version_compatible,
    version_supported, version_supported_table_init, SaveIoEvent, SaveIoKind, COPY_SAVE_CAP,
    EVENT_COPY_SAVE_GAME_A, EVENT_COPY_SAVE_GAME_B, SAVE_GAME_DANGER_LITERALS,
};
use crate::world_runtime::misc_ui_flow::strip_extension;

const GATE_NOT_SINGLE: &str = "单机非录像门未过（FUN_6f1da950＝0x6f30e910∨0x6f30e9a0 在局门）";
const GATE_PATH: &str = "0x6f1e2580 路径安全检查未过（含 .. 或 :）";
/// SaveGame 串解析空串站（0x6f1f36fd test esi／0x6f1f3701 cmp byte[esi],0——resolved
/// null/空串双 abort，置锁前；E-0319 增补 Q8B-EV2 A5。产品 `text_arg` null→"" 归并承载）。
const GATE_PARSE_EMPTY: &str = "SaveGame 串解析空串站（0x6f1f36fd/0x6f1f3701）";
/// SaveGame 危险串预检（FUN_6f81915a×2，`SAVE_GAME_DANGER_LITERALS` 直读——E-0328
/// 并叙勘正＝预检非路径检查器；置锁前）。
const GATE_DANGER: &str = "SaveGame 危险串预检 FUN_6f81915a 命中（\"..\"/\":\"）";
const GATE_REENTRY: &str = "[CGameState+0x3e4] 重入锁";
const GATE_WINDOW: &str = "事件窗 0x80303/0x80300 之外";
const GATE_CAP: &str = "[CGameState+0x3e8] >= 16";

/// `PreloadGen` 注入钟未接线（`TickExecCore::set_preload_clock_ms`——GetTickCount
/// `0x6f154d30` thunk 的产品显式输入面；E-0221 2026-12-07 增补）。
const PRELOAD_CLOCK_UNWIRED: &str =
    "PreloadGen GetTickCount 注入钟未接线（宿主 set_preload_clock_ms 缺省 None——禁静默 0）";

/// `VersionSupported` 表初始化所需会话运行版本缺失（`FUN_6f029960` 写门输入
/// `[ebp-0x60]`——源 `FUN_6f313340` Storm 结构契约沿留，宿主经 `map_host.version`
/// 注入；E-0319 增补 JGAP-EV Q8）。
const VERSION_SESSION_VERSION_MISSING: &str =
    "VersionSupported 表初始化所需会话运行版本缺失（FUN_6f029960 写门输入——宿主经 map_host.version 注入）";

/// `VersionSupported` 表初始化所需两槽门输入缺失（记录命中 `FUN_6f1206dc`／版本串
/// 匹配 `FUN_6f0545c0`——Storm 依赖段沿留，宿主经 `map_host.version_supported_gates`
/// 注入；E-0319 增补 JGAP-EV Q8）。
const VERSION_INIT_GATES_MISSING: &str =
    "VersionSupported 表初始化所需两槽门输入缺失（记录命中 FUN_6f1206dc／版本串匹配 FUN_6f0545c0——Storm 依赖段沿留，宿主未注入）";

pub(super) fn dispatch(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Option<Result<Slot, NativeUnsupported>> {
    let out = match name {
        // ===== 对局流程 =====
        "PauseGame" => {
            core.misc_ui_flow.flow.paused = Some(bool_arg(args, 0));
            Ok(null_slot())
        }
        // [CGameState+0x324]=doScore、[+0x320]=0。
        "EndGame" => {
            core.misc_ui_flow.flow.end_game_score = Some(bool_arg(args, 0));
            Ok(null_slot())
        }
        "RestartGame" => {
            core.misc_ui_flow
                .flow
                .restart_requests
                .push(bool_arg(args, 0));
            Ok(null_slot())
        }
        // 单机门 0x6f30e910==0 → 0x6f1c9940。
        "ReloadGame" => {
            if core.session_not_networked() {
                core.misc_ui_flow.flow.reload_requests += 1;
            }
            Ok(null_slot())
        }
        "ChangeLevel" => {
            let (text, _id) = match text_arg(core, name, args, 0) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            core.misc_ui_flow.flow.change_level = Some((text, bool_arg(args, 1)));
            Ok(null_slot())
        }
        "DisableRestartMission" => {
            core.misc_ui_flow.flow.restart_mission_disabled = Some(bool_arg(args, 0));
            Ok(null_slot())
        }
        "DoNotSaveReplay" => {
            core.misc_ui_flow.flow.no_save_replay += 1;
            Ok(null_slot())
        }
        // MAP_LOCK_SPEED 置位静默忽略；否则钳 0..=2（单一真相=map_host）。
        "SetGameSpeed" => {
            let flags = core.map_host.map_flags.unwrap_or(0);
            match game_speed_update(flags, int_arg(args, 0)) {
                Some(v) => core.map_host.game_speed = Some(v),
                None => core.misc_ui_flow.flow.speed_lock_rejects += 1,
            }
            Ok(null_slot())
        }
        "GetGameDifficulty" => Ok(handle_slot(core.misc_ui_flow.flow.difficulty.unwrap_or(0))),
        "SetGameDifficulty" => {
            core.misc_ui_flow.flow.difficulty = Some(int_arg(args, 0));
            Ok(null_slot())
        }
        "GetGamePlacement" => Ok(handle_slot(core.map_host.placement.unwrap_or(0))),
        "IsGameTypeSupported" => Ok(bool_slot(
            core.misc_ui_flow
                .flow
                .game_type_supported(int_arg(args, 0) as u32),
        )),
        "SetGameTypeSupported" => {
            core.misc_ui_flow
                .flow
                .set_game_type_supported(int_arg(args, 0) as u32, bool_arg(args, 1));
            Ok(null_slot())
        }
        // ===== 版本（当前版本=[0x6fb592f0]，静态镜像 -1）=====
        "VersionCompatible" => {
            let cur = core.map_host.version.unwrap_or(-1);
            match version_compatible(cur, int_arg(args, 0)) {
                Some(b) => Ok(bool_slot(b)),
                None => Err(unsupported(name, VERSION_DOMAIN)),
            }
        }
        // 表 [ver*4+0x6fbb80e0] 落 .data 未初始化段（BSS 语义零表；E-0319 增补
        // JGAP-EV Q8＝运行期写方 FUN_6f029960 已取证）：调用方显式注入表优先；
        // 未注入时会话版本＋两槽门输入齐备则按初始化写门从零表推导，任一缺失
        // →结构化拒（原因分列，不猜表值）。
        "VersionSupported" => {
            let table = match core.map_host.version_supported {
                Some(t) => t,
                None => {
                    let Some(version) = core.map_host.version else {
                        return Some(Err(unsupported(name, VERSION_SESSION_VERSION_MISSING)));
                    };
                    let Some(gates) = core.map_host.version_supported_gates else {
                        return Some(Err(unsupported(name, VERSION_INIT_GATES_MISSING)));
                    };
                    let mut derived = [0, 0];
                    version_supported_table_init(&mut derived, version, gates);
                    derived
                }
            };
            match version_supported(table, int_arg(args, 0)) {
                Some(b) => Ok(bool_slot(b)),
                None => Err(unsupported(name, VERSION_DOMAIN)),
            }
        }
        // ===== 地图标志（单一真相=map_host.map_flags）=====
        "SetMapFlag" => {
            let cur = core.map_host.map_flags.unwrap_or(0);
            core.map_host.map_flags = Some(apply_map_flag(
                cur,
                int_arg(args, 0) as u32,
                bool_arg(args, 1),
            ));
            Ok(null_slot())
        }
        // ===== 存读档（磁盘 I/O 边界）=====
        "SaveGame" => save_game(core, name, args),
        "LoadGame" => load_game(core, name, args),
        "SaveGameExists" => disk_bool(core, name, args, SaveIoKind::Exists, false),
        "RemoveSaveDirectory" => disk_bool(core, name, args, SaveIoKind::RemoveDir, false),
        "RenameSaveDirectory" => disk_bool(core, name, args, SaveIoKind::RenameDir, true),
        "CopySaveGame" => copy_save_game(core, name, args),
        // 门控事件 0x80303；读事件路径（宿主注入）后去扩展名。
        "GetSaveBasicFilename" => {
            if core.event_ctx_pair().0 != Some(EVENT_COPY_SAVE_GAME_A) {
                return Some(Ok(string_slot(0)));
            }
            let path = core
                .misc_ui_flow
                .world
                .save_event_path
                .clone()
                .unwrap_or_default();
            out_string(core, name, strip_extension(&path))
        }
        // ===== 作弊（"=" 复用上一条；命令表=宿主显式已知集合，承 E-0221）=====
        "Cheat" => {
            let (text, _id) = match text_arg(core, name, args, 0) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            let known = &core.cheat_commands;
            core.misc_ui_flow.cheat.cheat(&text, |t| known.contains(t));
            Ok(null_slot())
        }
        // ===== 预载 =====
        "Preload" => {
            let (text, _id) = match text_arg(core, name, args, 0) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            core.misc_ui_flow.preload.preload(&text);
            Ok(null_slot())
        }
        "PreloadStart" => {
            core.misc_ui_flow.preload.preload_start();
            Ok(null_slot())
        }
        "PreloadEnd" => {
            core.misc_ui_flow.preload.preload_end(real_arg(args, 0));
            Ok(null_slot())
        }
        "PreloadEndEx" => {
            core.misc_ui_flow.preload.preload_end_ex();
            Ok(null_slot())
        }
        "PreloadRefresh" => {
            core.misc_ui_flow.preload.preload_refresh();
            Ok(null_slot())
        }
        "PreloadGenClear" => {
            core.misc_ui_flow.preload.preload_gen_clear();
            Ok(null_slot())
        }
        // E-0221 2026-12-07 增补：空名两道门（0x6f1f211e/0x6f1f2122）先于写支——
        // 空名早退不消费注入钟（取时站 0x6f212632 在写支体内）；非空名需钟，
        // 未接线结构化拒（禁静默 0）。
        "PreloadGenEnd" => {
            let (text, _id) = match text_arg(core, name, args, 0) {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            if text.is_empty() {
                core.misc_ui_flow.preload.preload_gen_end(&text, 0);
                return Some(Ok(null_slot()));
            }
            let Some(now) = core.preload_clock_ms else {
                return Some(Err(unsupported(name, PRELOAD_CLOCK_UNWIRED)));
            };
            core.misc_ui_flow.preload.preload_gen_end(&text, now);
            Ok(null_slot())
        }
        "PreloadGenStart" => {
            let Some(now) = core.preload_clock_ms else {
                return Some(Err(unsupported(name, PRELOAD_CLOCK_UNWIRED)));
            };
            core.misc_ui_flow.preload.preload_gen_start(now);
            Ok(null_slot())
        }
        // ===== 战役解锁与偏好（每战役 u64，E-0322 位布局）=====
        "SetCampaignAvailable" => {
            core.misc_ui_flow
                .campaign
                .set_campaign_available(int_arg(args, 0), bool_arg(args, 1));
            Ok(null_slot())
        }
        "SetOpCinematicAvailable" => {
            core.misc_ui_flow
                .campaign
                .set_op_cinematic_available(int_arg(args, 0), bool_arg(args, 1));
            Ok(null_slot())
        }
        "SetEdCinematicAvailable" => {
            core.misc_ui_flow
                .campaign
                .set_ed_cinematic_available(int_arg(args, 0), bool_arg(args, 1));
            Ok(null_slot())
        }
        "SetMissionAvailable" => {
            core.misc_ui_flow.campaign.set_mission_available(
                int_arg(args, 0),
                int_arg(args, 1),
                bool_arg(args, 2),
            );
            Ok(null_slot())
        }
        "SetTutorialCleared" => {
            core.misc_ui_flow.campaign.tutorial_cleared = bool_arg(args, 0);
            Ok(null_slot())
        }
        // 偏好 "Difficulty"（新档案初值 1＝NORMAL）。
        "GetDefaultDifficulty" => Ok(handle_slot(core.misc_ui_flow.campaign.default_difficulty)),
        "SetDefaultDifficulty" => {
            core.misc_ui_flow.campaign.default_difficulty = int_arg(args, 0);
            Ok(null_slot())
        }
        // 仅 RoC（[0x6fb592f0]==0）生效：ORC(2)↔UNDEAD(3) 互换后到达 Ex。
        "SetCampaignMenuRace" => {
            let version = core.map_host.version.unwrap_or(-1);
            core.misc_ui_flow
                .campaign
                .set_campaign_menu_race(int_arg(args, 0), version);
            Ok(null_slot())
        }
        "SetCampaignMenuRaceEx" => {
            core.misc_ui_flow
                .campaign
                .set_campaign_menu_race_ex(int_arg(args, 0));
            Ok(null_slot())
        }
        _ => return None,
    };
    Some(out)
}

/// 一次存读档请求的路径安全检查与交界事件（未加门）。
fn save_event(kind: SaveIoKind, path: String, dst: Option<String>) -> SaveIoEvent {
    let path_ok = path_is_safe(&path) && dst.as_deref().map_or(true, path_is_safe);
    SaveIoEvent {
        kind,
        path,
        dst,
        path_ok,
        gate_reject: None,
        flag: None,
    }
}

/// 会话窄输入 → 磁盘 I/O 族共享门 `FUN_6f1da950`（门体转录＝
/// [`crate::world_runtime::misc_ui_flow::flow_save::disk_io_gate`]；极性映射见
/// `tick_exec::state` M2-W 桥辅助面）。
fn core_disk_io_gate(core: &TickExecCore) -> bool {
    disk_io_gate(!core.session_not_networked(), !core.session_not_replay())
}

/// `LoadGame(saveFileName, doScoreScreen)`（无返回值）：磁盘 I/O 共享门 `FUN_6f1da950`
/// （站 `0x6f1f064e`，+0x1e 近入口坐实＝E-0328「LoadGame 除路径校验外无已证门」勘误
/// 消费，E-0319 增补 Q8B-EV2 A5 逐字节）→raw null 串站（0x6f1f0657 test esi——产品
/// `text_arg` null→"" 归并承载沿注）→串解析 `FUN_6f0516f0`→路径安全 `0x6f1e2580`；
/// 门不过＝读档不触盘（事件照录 `gate_reject`）；过门即登记读档交界事件（宿主无盘面，
/// 不伪造读档），`doScoreScreen` 随事件记录。
fn load_game(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Result<Slot, NativeUnsupported> {
    let (path, _id) = text_arg(core, name, args, 0)?;
    let mut ev = save_event(SaveIoKind::Load, path, None);
    if !core_disk_io_gate(core) {
        ev.gate_reject = Some(GATE_NOT_SINGLE);
    } else if !ev.path_ok {
        ev.gate_reject = Some(GATE_PATH);
    }
    ev.flag = Some(bool_arg(args, 1));
    core.misc_ui_flow.save_io.push(ev);
    Ok(null_slot())
}

/// `SaveGame(path)`（无返回值）：内序（E-0319 增补 Q8B-EV2 A5 逐字节）＝磁盘 I/O 共享门
/// （站 `0x6f1f36e7`，+0x17）→串解析空串站（[`GATE_PARSE_EMPTY`]）→危险串预检
/// FUN_6f81915a×2（[`GATE_DANGER`]，字面量表 [`SAVE_GAME_DANGER_LITERALS`]）→重入锁
/// `[CGameState+0x3e4]`（0x6f1f372d）→置锁 1（0x6f1f3743）→路径检查 `0x6f1e2580`
/// （0x6f1f374f，置锁后；其拒集（E-0328）＝预检集→预检过则恒过＝引擎死支沿注，
/// 锁泄漏面不建模为可达）→存档机械 FUN_6f1cabf0/6f1c2ef0/6f27be80（盘面域沿留）。
/// 受理即置锁（宿主完成/拒绝后 [`flow_save::FlowState::release_save_lock`]）并登记事件。
fn save_game(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Result<Slot, NativeUnsupported> {
    let (path, _id) = text_arg(core, name, args, 0)?;
    let mut ev = save_event(SaveIoKind::Save, path, None);
    if !core_disk_io_gate(core) {
        ev.gate_reject = Some(GATE_NOT_SINGLE);
    } else if ev.path.is_empty() {
        ev.gate_reject = Some(GATE_PARSE_EMPTY);
    } else if SAVE_GAME_DANGER_LITERALS
        .iter()
        .any(|(lit, _)| ev.path.contains(lit))
    {
        ev.gate_reject = Some(GATE_DANGER);
    } else if core.misc_ui_flow.flow.save_lock {
        ev.gate_reject = Some(GATE_REENTRY);
    }
    if ev.gate_reject.is_none() {
        core.misc_ui_flow.flow.save_lock = true;
    }
    core.misc_ui_flow.save_io.push(ev);
    Ok(null_slot())
}

/// 带布尔返回值的盘面三名（`SaveGameExists`＋0x17／`RemoveSaveDirectory`＋0x17／
/// `RenameSaveDirectory`＋0x1b 站均近入口）：磁盘 I/O 共享门（先）→ 路径安全（后）；
/// 门/路径不过→原版拒（返 `false`，不触盘）；过→宿主无盘，登记事件后结构化拒。
/// `two`＝双路径（`RenameSaveDirectory`——A5：串解析×2→路径检查×2 照序）。
/// E-0319 增补 Q8B-EV2 A5＋Q8B-EV5 G5 闭环注记：`SaveGameExists` 虽弃置 `FUN_6f1e2580`
/// 返回值直落 `FUN_6f156850`，但 `FUN_6f1e2580` 危险串拒面写 `dest[0]=0`（0x6f1e273d），
/// 而 `FUN_6f156850` 首门 `cmp byte [ecx],0; je -> 0`（0x6f156854）即刻返 `false` 不调
/// `GetFileAttributesA`——故 `SaveGameExists` 拒 `".."`/`":"` 行为链完整闭合。
fn disk_bool(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
    kind: SaveIoKind,
    two: bool,
) -> Result<Slot, NativeUnsupported> {
    let (path, _id) = text_arg(core, name, args, 0)?;
    let dst = if two {
        Some(text_arg(core, name, args, 1)?.0)
    } else {
        None
    };
    let mut ev = save_event(kind, path, dst);
    if !core_disk_io_gate(core) {
        ev.gate_reject = Some(GATE_NOT_SINGLE);
    } else if !ev.path_ok {
        ev.gate_reject = Some(GATE_PATH);
    }
    let rejected = ev.gate_reject.is_some();
    core.misc_ui_flow.save_io.push(ev);
    if rejected {
        return Ok(bool_slot(false));
    }
    Err(unsupported(name, NO_SAVE_DISK))
}

/// `CopySaveGame(src, dst)`（E-0319 增补 Q8B-EV2 A5 盘门居首逐字节；R150「+0x11b／
/// 盘门居末」双重勘误消费）：磁盘 I/O 共享门（站 `0x6f1dba0b`，+0x1b）→事件窗
/// `0x80303`/`0x80300`（FUN_6f1e5d90+`add eax,0x80200` 双比较）→计数门
/// `[CGameState+0x3e8] < 16`（jge 拒）→**计数站 inc+写回（0x6f1dba49-4a）**→串解析
/// FUN_6f1fba20×2→路径检查×2（0x6f1dba75/0x6f1dbaa8）→源档存在查询 FUN_6f156850→
/// 复制链 FUN_6f120634/6f154230/6f156550/6f156430/6f156410（盘面域沿留）。
/// gate-reject（门/窗/计数门）不计数；**路径失败也已计数**（inc 先于路径检查）；
/// 过全链登记事件后结构化拒（盘面真值不可判）。
fn copy_save_game(
    core: &mut TickExecCore,
    name: &str,
    args: &[Slot],
) -> Result<Slot, NativeUnsupported> {
    let (src, _id) = text_arg(core, name, args, 0)?;
    let (dst, _dst_id) = text_arg(core, name, args, 1)?;
    let mut ev = save_event(SaveIoKind::Copy, src, Some(dst));
    let in_window = matches!(
        core.event_ctx_pair().0,
        Some(EVENT_COPY_SAVE_GAME_A | EVENT_COPY_SAVE_GAME_B)
    );
    if !core_disk_io_gate(core) {
        ev.gate_reject = Some(GATE_NOT_SINGLE);
    } else if !in_window {
        ev.gate_reject = Some(GATE_WINDOW);
    } else if core.misc_ui_flow.flow.copy_save_count >= COPY_SAVE_CAP {
        ev.gate_reject = Some(GATE_CAP);
    } else {
        // 计数站（0x6f1dba49-4a）：inc+写回先于串解析/路径检查×2——路径失败也已计数。
        core.misc_ui_flow.flow.copy_save_count += 1;
        if !ev.path_ok {
            ev.gate_reject = Some(GATE_PATH);
        }
    }
    let accepted = ev.gate_reject.is_none();
    core.misc_ui_flow.save_io.push(ev);
    if !accepted {
        return Ok(bool_slot(false));
    }
    Err(unsupported(name, NO_SAVE_DISK))
}
