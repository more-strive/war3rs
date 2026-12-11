//! 游戏会话最小纵向链（P2 纵向·窗 2：地图装载 → GameSession 初始化 → 退出回 Glue；
//! 命令面班两刀追加：刀①暂停/恢复挂点+刀②Skirmish Play 请求接线）。
//!
//! 纯消费刀（零新取证）。证据全部在库：
//! - E-0212（装载序静态链 + war3map 格式面；数据面已产品化于 [`crate::mapload`]；
//!   分流三支=事实A1-1 静态转录）；
//! - E-0228（装载分派地图支运行期坐实〔0x8000 置位/暂存清零〕+ 锚①②失败面；
//!   Idle 支无运行期观察）；
//! - E-0190（-loadfile 暂存 `DAT_6fbe55a8` → 消费体路径）；
//! - E-0008/E-0193/E-0206（装载屏 `1=Loading`、CGameUI 构造期、无屏哨兵 `0x11`）；
//! - E-0177/E-0126（离场链：GOM → `SetScreen(0xc)` 结算屏 → 主菜单）；
//! - E-0213（刀①：面②暂停-恢复命令对 0xa0001/0xa0002——经 [`crate::glue::ingame`]
//!   刀B `pause()/resume()` 接入 [`GameSession::submit`]；面四暂停冻结=平移门链
//!   静态锚只作对应注记，运行期逐帧行为不下断言）+ E-0167/E-0192（暂停 UI 入口
//!   =EscMenuMainPanel `PauseButton` → 切换钮 `FUN_6f3a_53b0`，经 ingame 刀B 在库）；
//! - E-0229（刀②：面2 Skirmish Play→启动体静态链——菜单 Play 请求形
//!   〔FUN_6f2d8970 9 参请求对象〕接进 [`LoadSession`] 分流前置；装载门位
//!   0x200 与 mapload `SESSION_GATE_BIT` 跨模块互证锚编译期钉死；通道接收端
//!   派发环〔未决4〕未证不实现，显式 Pending）。
//! - E-0211（刀③：JASS 最小运行闭环消费——war3map.j 读取字节喂
//!   [`crate::script_runtime::ScriptRuntime`] 字节级入口（`from_map_script_bytes`，
//!   E-0211 消费注记预留接点）；最小面=扫描+native 三态+GetHandleId 唯一
//!   体级调用；完整 VM（编译器内环/执行器带/触发器=未决②④⑤）仍 Unsupported）。
//! - E-0229 增补四/五/六（对象数据刀：w3u 族对象文件→会话只读数据模型——
//!   [`MapObjectData`] 七槽〔描述符表扩展名单一源〕+辅对门双假设裁决
//!   〔`objdata::parse_object_file_auto`，门按对象库类型=消费注记二语料
//!   发现〕+语料钉值门表〔`objdata::CORPUS_AUX_GATE`：w3u/w3b 关、w3d/w3a
//!   开〕；apply/合入相 Unsupported 在册）。
//!
//! 本模块把 [`crate::mapload`]（数据面）与 [`crate::glue::ingame`]（相位机）接成一条
//! headless 可执行的会话链：定位 → 开档 → 校验读取基础文件 → 双校验 → 建会话
//! （玩家/地图元数据初始化）→ 显式退出态。**相位推进是时序模型断言**
//! （glue::ingame 既有口径），不是运行期执行声明——世界推进（Live）、脚本 VM、
//! 战斗规则一律不实现，见 [`pending_items`]。
//!
//! 边界（勿越）：
//! 1. 不实现真实战斗规则、单位模拟、世界推进；
//! 2. 不把静态解析器误称为游戏运行——headless 会话**自主推进**上限相位 =
//!    [`Phase::WaitWorld`]（与 glue::ingame「本机可验到的最高相位」同一口径）；
//!    [`Phase::Live`] 只能经 [`crate::live_state`] 观测门**显式注入**
//!    （[`GameSession::advance_to_live`]：他机探针/可见对照/用户证言；
//!    本机自观测与模型自身拒绝——E-0206 断点纪律 + E-0104 环判据证伪）；
//! 3. 运行期未知行为显式建模为 [`PendingKind::Pending`]（证据在库、headless 不可执行）
//!    或 [`PendingKind::Unsupported`]（引擎面未定谳/未取证，不得实现），不猜测。

use std::path::{Path, PathBuf};

use crate::glue::ingame::{self, Lifecycle, PauseEmit, Phase, Sample, Step};
use crate::mapload::loadchain_flow::{self, Branch, ContainerKind};
use crate::mapload::{
    self, MapArchive, MapChecksums, MapFmtError, W3iInfo, W3iPlayer, W3I_SEGMENTS_FULL,
};
use crate::objdata;

// ===== 子模块（2026-11-14 规范一致性重构拆出；crate::game_session::* 经 re-export 路径零变） =====

pub mod command;
pub mod load;
pub mod loadchain;
pub mod objdata_model;
pub mod replay_hook;
pub mod savedgame;

pub use command::*;
pub use load::*;
pub use objdata_model::*;
// loadchain/replay_hook/savedgame：结构层模型与 impl 方法面，走
// `game_session::loadchain::`／`game_session::savedgame::` 全路径消费
// （再导出与 load 域名单冲突风险不做通配）。

/// headless 游戏会话：数据面元数据 + 相位机 + 退出态。
///
/// 消费面：HUD 用 [`GameSession::hud_snapshot`]；输入窗口用 [`GameSession::submit`]。
#[derive(Debug)]
pub struct GameSession {
    pub(crate) metadata: MapMetadata,
    pub(crate) terrain: Option<TerrainInfo>,
    pub(crate) script: Option<ScriptInfo>,
    /// JASS 最小脚本运行时（E-0211 消费刀③接线：装载段字节级入口喂入；
    /// 未装载政策=empty——`invoke_script_once` 得 NoScript·Absent）。
    pub(crate) script_runtime: crate::script_runtime::ScriptRuntime,
    pub(crate) players: Vec<W3iPlayer>,
    pub(crate) player_count_declared: Option<u32>,
    /// 对象数据七槽存档（E-0229 增补四/五 消费；只读模型——
    /// [`GameSession::object_data`]）。
    pub(crate) object_data: MapObjectData,
    /// war3map.doo 放置记录档（E-0229 勘误三/消费注记六 消费；只读——
    /// [`GameSession::doo`]）。
    pub(crate) doo: load::DooOutcome,
    pub(crate) lifecycle: Lifecycle,
    pub(crate) transitions: Vec<Transition>,
    pub(crate) phase_history: Vec<Phase>,
    pub(crate) origin: LoadOrigin,
    /// 读档局会话面（E-0338 LMLOAD-EV S5 产品承载，LMLOAD-SAVEDGAME-W；
    /// `None`=常规局——存档局路由未命中。内容面携带不派生行为，
    /// 状态应用=world_state 域沿留）。
    pub(crate) saved_game: Option<savedgame::SavedGameSessionFace>,
    pub(crate) exit_state: Option<ExitState>,
    /// Live 进入登记（None=未注入；经 [`GameSession::advance_to_live`]）。
    pub(crate) live_entry: Option<crate::live_state::LiveEntryRecord>,
    /// 录像记录器（E-0214 事实③ 记录链接点，刀C；None=未开录）。
    pub(crate) recorder: Option<crate::replay::Recorder>,
}

/// HUD 快照（一次采样的全部稳定字段；供 HUD/预览渲染消费）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HudSnapshot {
    /// 会话相位（glue::ingame Phase）。
    pub phase: Phase,
    /// 当前 glue 屏枚举投影（对局内含 Ending→0x11 无屏哨兵；Glue/Loading/结算→屏号）。
    pub screen_enum: u32,
    /// 暂停旗（相位机镜像；刀①起显式命令面 `submit(Pause/Unpause)` 可翻转——
    /// E-0213 面②命令对，judge 采样口径同源；headless 新会话初值恒 false）。
    pub paused: bool,
    /// HM3W 容器名（lossy 文本）。
    pub map_name: String,
    /// w3i 版本。
    pub w3i_version: u32,
    /// 地形摘要（策略不含 w3e 时为 None）。
    pub terrain: Option<TerrainInfo>,
    /// 玩家项数（w3i 段表）。
    pub player_count: usize,
    /// 是否已退出回主菜单。
    pub exited: bool,
}

impl GameSession {
    pub fn phase(&self) -> Phase {
        self.lifecycle.phase()
    }

    pub fn metadata(&self) -> &MapMetadata {
        &self.metadata
    }

    pub fn terrain(&self) -> Option<TerrainInfo> {
        self.terrain
    }

    pub fn script(&self) -> Option<ScriptInfo> {
        self.script
    }

    /// JASS 最小脚本运行时（E-0211 消费刀③）：war3map.j 扫描+native 三态+
    /// 调用分派（唯一体级=GetHandleId）；未装载政策得 empty 运行时。
    pub fn script_runtime(&self) -> &crate::script_runtime::ScriptRuntime {
        &self.script_runtime
    }

    /// 会话单次脚本调用（可记录结果：扫描摘要+受控 GetHandleId 探测；
    /// 幂等——「调用一次」语义由本会话消费面保证）。
    pub fn invoke_script_once(&mut self) -> crate::script_runtime::SessionRecord {
        self.script_runtime.invoke_once()
    }

    /// w3i 段玩家项（stride 0x84 解析产物 raw；逐字段语义 UNPROVEN）。
    pub fn players(&self) -> &[W3iPlayer] {
        &self.players
    }

    /// w3i 段声明的玩家计数（EOF 软缺省截断时与 items 数可能不一致，如实双透出）。
    pub fn player_count_declared(&self) -> Option<u32> {
        self.player_count_declared
    }

    /// 对象数据七槽存档（E-0229 增补四/五 消费；只读模型——原始双表，不合并不
    /// 执行；缺档=静默跳过，在档损坏=结构化错误保留槽位）。
    pub fn object_data(&self) -> &MapObjectData {
        &self.object_data
    }

    /// war3map.doo 放置记录档（E-0229 勘误三/消费注记六；只读——缺档=结构化
    /// 缺席〔引擎失败面未证〕，在档损坏=结构化错误保留）。
    pub fn doo(&self) -> &load::DooOutcome {
        &self.doo
    }

    /// 相位机引用（探针采样回放/高级消费面）。
    pub fn lifecycle(&self) -> &Lifecycle {
        &self.lifecycle
    }

    /// 读档局会话面（E-0338 LMLOAD-EV S5 产品承载，LMLOAD-SAVEDGAME-W；
    /// `None`=常规局）。安装记录与存档内容 wire 面经
    /// `game_session::savedgame::` 域读——状态应用=world_state 域沿留。
    pub fn saved_game(&self) -> Option<&savedgame::SavedGameSessionFace> {
        self.saved_game.as_ref()
    }

    /// 装载期状态转换全录（含失败前置段——失败路径见 [`LoadFailure::transitions`]）。
    pub fn transitions(&self) -> &[Transition] {
        &self.transitions
    }

    /// 相位史（含初值 Glue）。
    pub fn phase_history(&self) -> &[Phase] {
        &self.phase_history
    }

    /// 退出终态（None=未退出）。
    pub fn exit_state(&self) -> Option<ExitState> {
        self.exit_state
    }

    /// HUD 快照。
    ///
    /// 屏枚举投影：装载屏/结算屏/主菜单=相位机 record 语义直映；
    /// Ending 期 GOM 模态仍叠在对局屏上（E-0177：`SetScreen(0xc)` 属
    /// `enter_score_screen` 段，GOM 在先），投影沿用无屏哨兵。
    pub fn hud_snapshot(&self) -> HudSnapshot {
        let phase = self.phase();
        let screen_enum = match phase {
            Phase::Glue => ingame::screen::MAIN_MENU,
            Phase::Loading => ingame::screen::LOADING,
            Phase::WaitWorld | Phase::Live | Phase::Ending => ingame::screen::NO_SCREEN,
            Phase::ScoreScreen => ingame::screen::SCORE_SCREEN,
            Phase::BackToGlue => ingame::screen::MAIN_MENU,
        };
        HudSnapshot {
            phase,
            screen_enum,
            paused: self.lifecycle.paused(),
            map_name: String::from_utf8_lossy(&self.metadata.container_name).into_owned(),
            w3i_version: self.metadata.w3i_version,
            terrain: self.terrain,
            player_count: self.players.len(),
            exited: self.exit_state.is_some(),
        }
    }

    /// 装载来源（刀②；-loadfile 与菜单 Play 两源可辨）。
    pub fn origin(&self) -> LoadOrigin {
        self.origin
    }

    /// Live 进入登记（None=未注入）。
    pub fn live_entry(&self) -> Option<crate::live_state::LiveEntryRecord> {
        self.live_entry
    }

    /// WaitWorld → Live：**观测门注入**（2026-11-14 会话窗，纯消费刀）。
    ///
    /// 契约单一源=[`crate::live_state`]：门求值（来源纪律——本机自观测/
    /// 模型自身拒绝〔E-0206 断点纪律+E-0104 环判据证伪〕+ 三引擎判据字段
    /// 〔objects_ready/in_game_mode/state_tag，canon=camstate〕）→
    /// [`Lifecycle::world_start`]（转移单一源，前置 WaitWorld 自带兜底）。
    /// 成功后簿记：相位史/转换记录追加 Live + [`live_entry`] 留存
    /// （来源与时戳可审计）。
    ///
    /// **这不是运行期声明**：Live 置入=「外部观测记录被接受」，会话内没有
    /// 世界推进内容（tick/单位/规则 Unsupported 在册）；采样路径
    /// （[`GameSession::absorb_sample`]）**不会**自动推进 Live——模型
    /// 不得自推断（glue::ingame 边界 1）。
    pub fn advance_to_live(
        &mut self,
        obs: crate::live_state::LiveObservation,
    ) -> Result<crate::live_state::LiveEntryRecord, crate::live_state::LiveEntryError> {
        let rec = crate::live_state::enter_live(&mut self.lifecycle, obs)?;
        self.phase_history.push(Phase::Live);
        self.transitions.push(Transition::Phase(Phase::Live));
        self.live_entry = Some(rec);
        Ok(rec)
    }

    /// WaitWorld → Live：**记录流开战链**（e0231n 消费；0x1b GameStart→
    /// 世界启动成功+UI 已建+`[env+0x610]` latch 的真实输入路径）。
    ///
    /// 契约单一源=[`crate::live_state::enter_live_from_chain`]（门：世界启动
    /// 终门/UI 构造域/latch/tag 若已观测）；其余簿记同 [`GameSession::
    /// advance_to_live`]。观测注入路（外部探针/证言）不受影响。
    pub fn advance_to_live_from_chain(
        &mut self,
        obs: crate::live_state::ChainObservation,
    ) -> Result<crate::live_state::LiveEntryRecord, crate::live_state::ChainLiveError> {
        let rec = crate::live_state::enter_live_from_chain(&mut self.lifecycle, obs)?;
        self.phase_history.push(Phase::Live);
        self.transitions.push(Transition::Phase(Phase::Live));
        self.live_entry = Some(rec);
        Ok(rec)
    }

    /// 输入面：提交一条会话命令。
    ///
    /// 已支持三面：
    /// - [`SessionCommand::ExitToMenu`]：离场链（GOM 触发 → 结算屏 → 回主菜单，
    ///   E-0177/E-0126）；
    /// - [`SessionCommand::Pause`]/[`SessionCommand::Unpause`]（刀①，挂点=仲裁
    ///   结论 2026-11-13：`game_session.submit`）：透传 [`Lifecycle::pause`]/
    ///   [`Lifecycle::resume`]（acab12f 刀B 在库），发射记录单一源=`PAUSE_EMIT`/
    ///   `RESUME_EMIT`（canon=camstate 刀3 常量）。**暂停冻结静态锚**（E-0213
    ///   面四：平移门链 [`crate::camstate::pan_gates`]——在局门→`[gs+0x20]==0`
    ///   未暂停门→使能门，任一断即冻结）只作对应注记；headless 模型只录命令对
    ///   发射与旗镜像（judge 口径 `+0x25c`/`+0x260`），**运行期逐帧冻结不下
    ///   断言**（未决沿留）。
    ///
    /// 其余全集显式 Unsupported。
    pub fn submit(&mut self, cmd: SessionCommand) -> CommandResult {
        match cmd {
            SessionCommand::ExitToMenu => self.exit_to_menu(),
            SessionCommand::Pause => match self.lifecycle.pause() {
                Ok(emit) => CommandResult::Emitted(emit),
                Err(v) => CommandResult::Rejected(v.reason()),
            },
            SessionCommand::Unpause => match self.lifecycle.resume() {
                Ok(emit) => CommandResult::Emitted(emit),
                Err(v) => CommandResult::Rejected(v.reason()),
            },
            SessionCommand::Other(what) => CommandResult::Unsupported(what),
        }
    }

    /// 刀①：采样路径透传（时序步=glue::ingame 双轨口径）。
    ///
    /// 显式发射（`submit(Pause/Unpause)`）与采样观测（`absorb`）是两条驱动
    /// 路径：发射已翻旗后，同向采样不再派生翻转步（无翻转可观测）；未发射时
    /// 对局相位内的旗翻转采样派生 [`Step::PauseObserved`]/
    /// [`Step::ResumeObserved`]（judge 口径，非对局相位不判）。
    pub fn absorb_sample(&mut self, s: &Sample) -> Vec<Step> {
        self.lifecycle.absorb(s)
    }

    fn exit_to_menu(&mut self) -> CommandResult {
        if self.exit_state.is_some() {
            return CommandResult::Rejected("已退出（离场链每会话一次）");
        }
        let mut added = Vec::new();
        // 离场三段（glue::ingame 显式 API；E-0177 GOM → SetScreen(0xc) → E-0126 收尾）。
        let steps: [fn(&mut Lifecycle) -> Result<(), ingame::Violation>; 3] = [
            Lifecycle::end_game,
            Lifecycle::enter_score_screen,
            Lifecycle::return_to_menu,
        ];
        for op in steps {
            match op(&mut self.lifecycle) {
                Ok(()) => {
                    self.phase_history.push(self.lifecycle.phase());
                    self.transitions
                        .push(Transition::Phase(self.lifecycle.phase()));
                    added.push(self.lifecycle.phase());
                }
                Err(v) => {
                    return CommandResult::Rejected(v.reason());
                }
            }
        }
        self.exit_state = Some(ExitState::BackToGlue);
        CommandResult::Exited(added)
    }
}

#[cfg(test)]
mod tests;
