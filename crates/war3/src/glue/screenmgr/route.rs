//! 扩屏段运行期路由域：ExtEvent/RouteError/case_for_screen/昵称·退场·模式写站查询+route_case/set_screen_with_audio impl+From（E-0008/E-0118/E-0123..0126/E-0166 消费）。
use super::*;

/// 扩屏段运行期事件（消费 [`cases`]/[`setscreen`]/[`crate::audio`] 既有面；
/// E-0008 状态机事件族的扩屏延伸）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExtEvent {
    /// case 路由命中（形状级如实承载：handler_va/confidence/source/summary
    /// = [`cases::CaseEntry`] 四字段原样——0=inline 块、Partial=形状级）。
    CaseRouted {
        screen: u8,
        code: u32,
        handler_va: u32,
        confidence: cases::Confidence,
        source: cases::CaseSource,
        summary: &'static str,
    },
    /// 游戏模式全局写（DAT_6fb69028；E-0123 [`cases::GAME_MODE_WRITE_POINTS`]
    /// /E-0126 [`cases::GAME_MODE_WRITE_POINTS_E0126`] 结构表命中行）。
    GameModeWrite { screen: u8, code: u32, value: u32 },
    /// 离场旗标（`_DAT_6fb662e8`；E-0123 [`cases::LEAVE_FLAG_CASES`] 命中行；
    /// case 行内另携的 `|=1` 形状留 [`ExtEvent::CaseRouted`] summary 原样）。
    LeaveFlagSet {
        screen: u8,
        code: u32,
        kind: cases::LeaveKind,
    },
    /// 退场路 SetScreen 形（handler==[`cases::FN_SETSCREEN`]；目标=字段驱动
    /// E-0063 变量点，静态不定值不切屏——`arg_field`=
    /// [`setscreen::CALLERS`] 分发体同址行的 ECX 字段偏移，None=该屏分发体
    /// 无同址调用点行〔如 CustomCampaign case9，表如实〕）。
    ExitSwitchArmed {
        screen: u8,
        code: u32,
        arg_field: Option<u32>,
    },
    /// Cancel 直切族（VR case1/LS case1——[`cases::CANCEL_SWITCH_TARGET_SCREEN`]
    /// 参数 4 已证目标；实际切换走既有 `switch_to`）。
    DirectSwitch { screen: u8, target: u8 },
    /// SS 退场哨兵写（case0xd guard `!=0x11` 通过后：全局写 0x11；音频停
    /// 先行序按 [`cases::FN_SS_EXIT_FAMILY`] 已证内序注记——接线见
    /// [`GlueMgr::set_screen_with_audio`]）。
    ExitSentinelWritten { screen: u8, value: u32 },
    /// SS 退场 guard 阻断（全局已是 [`cases::GAME_MODE_SENTINEL_IDLE`]）。
    ExitSentinelGuardBlocked { screen: u8 },
    /// 过渡音频离屏停（[`crate::audio::AudioDirector::leave_screen`] 已执行；
    /// 旧屏卸载步）。
    AudioLeft { screen: u8 },
    /// 过渡音频入屏编排（[`crate::audio::AudioDirector::enter_screen`] 结果；
    /// 当前屏写后的入场步）。
    AudioEntered {
        screen: u8,
        outcome: crate::audio::ScreenMusicOutcome,
    },
    /// 入场屏无音频槽（描述符音频 -1 形，E-0008/E-0029；编排跳过）。
    AudioAbsent { screen: u8 },
    /// SS case0xe TeamColor 面板关闭链执行完成（E-0194 事实②四内层序；
    /// `empty_gate=true`=空谓词门早退位形〔不走内层〕，`players_cleaned`
    /// =逐玩家清理实跑数）。
    TeamColorClosed {
        screen: u8,
        empty_gate: bool,
        players_cleaned: u32,
    },
    /// 弹窗请求（失败/确认面；[`crate::glue::popupface::FETCH_SITES`] 站点
    /// 命中）。`buffer_size`=取串缓冲容量（旧「窗型」列勘正——E-0246）；
    /// `display`=显示链关联（E-0246 事实④：`DialogChain` 才接
    /// `dialog::face` UI 运行面——宿主方法；多数站点=纯文案取值）。
    PopupRequested {
        screen: u8,
        case: Option<u32>,
        buffer_size: Option<u32>,
        display: crate::glue::popupface::DisplayLink,
    },
    /// DialogWar3 单例显示（E-0246 事实②×`dialog::face` 宿主接线；
    /// `screen_hidden`=显示期当前屏已隐藏——屏恢复位 [0x5f]）。
    DialogShown {
        mode: u8,
        kind: u32,
        screen_hidden: bool,
    },
    /// DialogWar3 单例关闭（`[0x5b]=0/[0x5f]=1`+屏恢复模型；
    /// `replayed=true`=staging 回投在场——事件键 0x40090064 携 kind）。
    DialogClosed { kind: u32, replayed: bool },
}

/// case 路由失败。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteError {
    /// 屏不在 [`SUPPORTED_SCREENS`]（路由面与构建门同一支持域）。
    ScreenUnsupported(u8),
    /// case 表无此 case 号（表如实——各屏 case 集为摘要在案全集）。
    UnknownCase { screen: u8, code: u32 },
}

/// 扩屏 case 路由查表（纯消费 [`cases`] 既有查询函数，不复制语义）。
pub fn case_for_screen(screen: u8, code: u32) -> Option<cases::CaseEntry> {
    match screen {
        5 => cases::skirmish_case(code),
        6 => cases::custom_campaign_case(code),
        7 => cases::campaign_case(code),
        8 => cases::lm_join_case(code),
        9 => cases::lm_create_case(code),
        11 => cases::game_chatroom_case(code),
        12 => cases::score_screen_case(code),
        13 => cases::view_replay_case(code),
        14 => cases::load_saved_case(code),
        15 => cases::bnet_main_case(code),
        _ => None,
    }
}

/// 写点表昵称 → 屏枚举（昵称=各表行首屏名字段；枚举按 E-0008 描述符表
/// 物理序：Campaign=CampaignMenu 7 / CustomCampaign=CustomCampaignMenu 6 /
/// LMCreate=LocalMultiplayerCreate 9 / ScoreScreenExit=ScoreScreenFrame 12
/// ——纯查表侧映射，非新语义）。
fn nickname_screen(name: &str) -> Option<u8> {
    match name {
        "MainMenu" => Some(2),
        "Skirmish" => Some(5),
        "CustomCampaign" => Some(6),
        "Campaign" => Some(7),
        "LMCreate" => Some(9),
        "ViewReplay" => Some(13),
        "LoadSaved" => Some(14),
        "ScoreScreenExit" => Some(12),
        _ => None,
    }
}

/// 游戏模式全局写值查表（消费两写点表，E-0123+E-0126）。
fn game_mode_write_for(screen: u8, code: u32) -> Option<u32> {
    cases::GAME_MODE_WRITE_POINTS
        .iter()
        .chain(cases::GAME_MODE_WRITE_POINTS_E0126.iter())
        .find(|(name, c, _)| nickname_screen(name) == Some(screen) && *c == code)
        .map(|(_, _, v)| *v)
}

/// 离场旗标分档查表（消费 [`cases::LEAVE_FLAG_CASES`] 8 项）。
fn leave_flag_for(screen: u8, code: u32) -> Option<cases::LeaveKind> {
    cases::LEAVE_FLAG_CASES
        .iter()
        .find(|(name, c, _)| nickname_screen(name) == Some(screen) && *c == code)
        .map(|(_, _, kind)| *kind)
}

/// 退场路 SetScreen 的 ECX 字段偏移（消费 [`setscreen::CALLERS`]：分发体
/// 同址变量点行的 ObjectField 偏移——E-0063 形态面）。
fn exit_switch_arg_field(screen: u8) -> Option<u32> {
    let dispatch = match screen {
        5 => cases::DISPATCH_SKIRMISH,
        8 => cases::DISPATCH_LM_JOIN,
        9 => cases::DISPATCH_LM_CREATE,
        13 => cases::DISPATCH_VIEW_REPLAY,
        14 => cases::DISPATCH_LOAD_SAVED,
        15 => cases::DISPATCH_BNET_MAIN,
        _ => return None,
    };
    crate::glue::setscreen::CALLERS
        .iter()
        .find(|c| c.host_va == dispatch)
        .and_then(|c| match c.arg {
            crate::glue::setscreen::ArgSource::ObjectField { offset, .. } => Some(offset),
            _ => None,
        })
}

/// SS 退场/再战路 case 号（cases::SCORE_SCREEN_CASES 0xd 行；哨兵特形）。
const SS_EXIT_CASE: u32 = 0x0d;
/// VR/LS Cancel 直切 case 号（两屏 case1；参数 4 已证目标）。
const VR_LS_CANCEL_CASE: u32 = 0x01;
/// LMCreate Cancel case 号（case1=`FUN_6f2e42f0(8)`）。
const LM_CREATE_CANCEL_CASE: u32 = 0x01;
/// LMCreate Cancel 直切目标：实参 8 = `LocalMultiplayerJoin`（E-0008 描述符表
/// 物理序 = builders[8]，与 VR/LS Cancel 参数 4=`SinglePlayerMenu` 同族口径：
/// `FUN_6f2e4xx0(N)` 的 N 即目标屏枚举）。
pub const LM_CREATE_CANCEL_TARGET: u8 = 8;

/// 退场路 SetScreen 消费 case——inline 形行（`handler_va==0` 的退场路行，
/// 但 E-0126 事实③明断言其为 FUN_6f2e6520 消费点：「SetScreen 消费点四处：
/// Title 槽3 事件1/VR case10/LS case9/FUN_6f2e2790」；与 setscreen::CALLERS
/// 两屏分发体同址调用点〔0x6f2d_3185/0x6f2d_1e25，esi+0x174〕互证）。武装
/// 判据与 handler==[`cases::FN_SETSCREEN`] 行并集。
pub const INLINE_EXIT_SWITCH_CASES: [(u8, u32); 2] = [(13, 0x0a), (14, 0x09)];

impl GlueMgr {
    /// Cancel 直切原语（`FUN_6f2e4xx0(N)` 切屏族消费端，E-0064③/E-0126③）：
    /// 登记 [`ExtEvent::DirectSwitch`] 后走既有 [`GlueMgr::switch_to`]——
    /// 目标屏未构建时显式 [`BuildError::UnimplementedScreen`]（支持域门），
    /// 不静默。VR/LS case1（route_case）与槽21 ESC N 表直切（kbdnav
    /// escape_key）共用本原语；音频序=AUDIO-TRANSITION-SKIPPED 沿留
    /// （见 screens.rs 追加段「DirectSwitch 音频序盘点注记」，不猜）。
    pub fn direct_switch(&mut self, screen: u8, target: u8) -> Result<(), BuildError> {
        self.log
            .push(ScreenEvent::Ext(ExtEvent::DirectSwitch { screen, target }));
        self.switch_to(target)
    }

    /// 扩屏段 case 路由（消费 [`cases`] 既有表；形状级如实建模不展开未证
    /// 行为）。路由序按各 case 行已证内序：哨兵特形 → Cancel 直切 →
    /// 离场旗标 → 模式全局写 → 退场路武装。
    pub fn route_case(&mut self, screen: u8, code: u32) -> Result<(), RouteError> {
        if !SUPPORTED_SCREENS.contains(&screen) {
            return Err(RouteError::ScreenUnsupported(screen));
        }
        let entry =
            case_for_screen(screen, code).ok_or(RouteError::UnknownCase { screen, code })?;
        self.log.push(ScreenEvent::Ext(ExtEvent::CaseRouted {
            screen,
            code,
            handler_va: entry.handler_va,
            confidence: entry.confidence,
            source: entry.source,
            summary: entry.summary,
        }));
        // 弹窗请求不在路由面自动发出：调用点行挂在失败/确认分支体内（如
        // Credits 装载失败、Skirmish Play 装载失败），路由本身不判失败。
        // 失败支由持有失败条件的调用方走 [`GlueMgr::request_popup`]（结构化
        // 请求 + 显示面 Unsupported）。
        // LMCreate Cancel 直切族（case1=FUN_6f2e42f0(8)——实参 8 即目标屏
        // 枚举 LocalMultiplayerJoin；与 VR/LS Cancel 参数 4 同族）。
        if screen == 9 && code == LM_CREATE_CANCEL_CASE {
            return self
                .direct_switch(screen, LM_CREATE_CANCEL_TARGET)
                .map_err(RouteError::from);
        }
        // SS 退场/再战路特形（E-0126 事实①②③：DAT_6fbe4238 门两路收敛退场族
        // FUN_6f2e2790——门体形状级在 handler 锚；全局哨兵面已证：guard
        // `!=0x11` → … → SetScreen → 写 0x11。哨兵写不切屏——退场族 SetScreen
        // 目标=全局读回形状级〔setscreen::CALLERS 0x6f2e27f9 GlobalMemory 形〕，
        // 静态不定值不猜）。
        if screen == 12 && code == SS_EXIT_CASE {
            if self.global_request == Some(cases::GAME_MODE_SENTINEL_IDLE) {
                self.log
                    .push(ScreenEvent::Ext(ExtEvent::ExitSentinelGuardBlocked {
                        screen,
                    }));
                return Ok(());
            }
            self.log
                .push(ScreenEvent::Ext(ExtEvent::ExitSentinelWritten {
                    screen,
                    value: cases::GAME_MODE_SENTINEL_IDLE,
                }));
            self.global_request = Some(cases::GAME_MODE_SENTINEL_IDLE);
            return Ok(());
        }
        // Cancel 直切族（VR/LS case1：FUN_6f2e4650(4)/FUN_6f2e4290(4)——参数 4
        // =E-0064 槽21 N 表同值目标 SinglePlayerMenu，已证；切屏走既有
        // switch_to——目标屏未构建时显式 UnimplementedScreen，与 SetScreen
        // 模型两步承载一致）。音频序=AUDIO-TRANSITION-SKIPPED 沿留（前置
        // leave_screen 收窄评估锚不闭合——依据与后续取证面见追加段头
        // 「DirectSwitch 音频序盘点注记」，不猜）。
        if (screen == 13 || screen == 14) && code == VR_LS_CANCEL_CASE {
            return self
                .direct_switch(screen, cases::CANCEL_SWITCH_TARGET_SCREEN as u8)
                .map_err(RouteError::from);
        }
        // 离场旗标（结构表命中行；位面写入 [`GlueMgr::leave_flag`]，位0 同步
        // suspend——既有 SUSPEND 布尔面不动）。
        if let Some(kind) = leave_flag_for(screen, code) {
            self.leave_flag |= match kind {
                cases::LeaveKind::Light => 1,
                cases::LeaveKind::FullClear => 0xffff,
            };
            if self.leave_flag & 1 != 0 {
                self.suspend = true;
            }
            self.log.push(ScreenEvent::Ext(ExtEvent::LeaveFlagSet {
                screen,
                code,
                kind,
            }));
        }
        // 游戏模式全局写（两写点表命中行；写全局=既有 global_request 同工位
        // DAT_6fb69028）。
        if let Some(value) = game_mode_write_for(screen, code) {
            self.log.push(ScreenEvent::Ext(ExtEvent::GameModeWrite {
                screen,
                code,
                value,
            }));
            self.global_request = Some(value);
        }
        // 退场路武装（|=1+SetScreen 已证形；目标=字段驱动 E-0063 变量点，
        // 静态不定值——只登记不切屏）。两判据：handler==FN_SETSCREEN 行；
        // inline 形消费行（E-0126 事实③——[`INLINE_EXIT_SWITCH_CASES`]）。
        if entry.handler_va == cases::FN_SETSCREEN
            || INLINE_EXIT_SWITCH_CASES.contains(&(screen, code))
        {
            self.log.push(ScreenEvent::Ext(ExtEvent::ExitSwitchArmed {
                screen,
                code,
                arg_field: exit_switch_arg_field(screen),
            }));
        }
        Ok(())
    }

    /// 弹窗请求原语（失败/确认面的**执行入口**：[`crate::glue::popupface`]
    /// 取串站点表纯查表，命中才落 [`ExtEvent::PopupRequested`]）。
    ///
    /// 返回 `None` = 该（屏, case）没有已登记站点行——不解释成「一定没有
    /// 弹窗」，只表示本表无行可报。E-0246 后：值域=取串缓冲容量（非窗型）；
    /// `display` 携带站点显示链关联——`DialogChain` 站点由调用方接
    /// `build_war3_dialog`/`show_war3_dialog` UI 运行面（本原语不创建
    /// UI 帧）；多数站点=纯文案取值。UI 面沿留未决=
    /// [`crate::glue::popupface::DISPLAY_UI_RESIDUALS`]。
    pub fn request_popup(&mut self, screen: u8, case: Option<u32>) -> Option<PopupRequest> {
        let site = crate::glue::popupface::outcome_at(screen, case)?;
        let buffer_size = site.buffer_size;
        let display = site.display;
        self.log.push(ScreenEvent::Ext(ExtEvent::PopupRequested {
            screen,
            case,
            buffer_size,
            display,
        }));
        Some(PopupRequest {
            screen,
            case,
            buffer_size,
            display,
        })
    }

    /// DialogWar3 单例懒建（E-0246 事实②：`DAT_6fbe535c=FUN_6f0909c0(0,0,0)`
    /// 懒建——库内=调用方供 DialogWar3.fdf 定义树投影；8 查名+守卫失败=
    /// 结构化 Err，单例不落）。
    pub fn build_war3_dialog(
        &mut self,
        node: &crate::fdf::cframe::build::DefNode,
    ) -> Result<(), crate::dialog::face::DialogFaceError> {
        self.arena.build_from_defs(node);
        let face = crate::dialog::face::DialogWar3Face::assemble(&self.arena)?;
        self.war3_dialog = Some(face);
        Ok(())
    }

    /// DialogWar3 显示（`FUN_6f29e8f0` 宿主编序：单例在场门→可见门→
    /// `face.show`→当前屏隐藏+[0x5f] 记录→落档）。
    ///
    /// 返回 `false`=拒绝面（单例未建或已在显示——`+0x2c&3/[0x5c]!=3`
    /// 可见门的重复显示承载）。`kind`=站点约定令牌（`has_callback=false`
    /// 落 0——`[0x5d]=p2?p1:0`）。
    pub fn show_war3_dialog(
        &mut self,
        mode: u8,
        text: &str,
        kind: u32,
        has_callback: bool,
        scale_value: f32,
    ) -> bool {
        let Some(face) = self.war3_dialog.as_mut() else {
            return false;
        };
        if face.is_visible() {
            return false;
        }
        face.show(&mut self.arena, mode, text, kind, has_callback, scale_value);
        let kind_token = face.kind();
        // 屏恢复位（[0x5f] 模型）：当前屏在场且可见 → 隐藏并记录。
        let mut hidden = false;
        if let Some(cur) = self.current {
            if let Some(frame) = self.screen(cur).map(|s| s.frame) {
                let flags = self.arena.body(frame).flags_c;
                if flags & 3 == 0 {
                    self.arena.body_mut(frame).flags_c = flags | 3;
                    hidden = true;
                }
            }
        }
        self.dialog_screen_hidden = hidden;
        self.log.push(ScreenEvent::Ext(ExtEvent::DialogShown {
            mode: mode & 3,
            kind: kind_token,
            screen_hidden: hidden,
        }));
        true
    }

    /// DialogWar3 关闭（`FUN_6f28db50` 宿主编序：`face.close`→屏恢复
    /// （[0x5f]→当前屏 vt+d4/d0 模型：记录位真→恢复显示）→落档）。
    ///
    /// 返回 staging 回投（callback 在场∧flag≠0——事件键 0x40090064 携
    /// kind，调用方分发到屏槽3 case）；单例未建/未显示=`None`。
    pub fn close_war3_dialog(
        &mut self,
        replay_kind: u32,
        flag: u32,
    ) -> Option<crate::dialog::face::DialogClosedEvent> {
        let Some(face) = self.war3_dialog.as_mut() else {
            return None;
        };
        if !face.is_visible() {
            return None;
        }
        let ev = face.close(replay_kind, flag);
        if self.dialog_screen_hidden {
            if let Some(cur) = self.current {
                if let Some(frame) = self.screen(cur).map(|s| s.frame) {
                    let flags = self.arena.body(frame).flags_c;
                    self.arena.body_mut(frame).flags_c = flags & !3;
                }
            }
            self.dialog_screen_hidden = false;
        }
        self.log.push(ScreenEvent::Ext(ExtEvent::DialogClosed {
            kind: replay_kind,
            replayed: ev.is_some(),
        }));
        ev
    }

    /// SS case0xe 执行形（E-0194 事实②：case 体 `FUN_6f2ef090` 四内层序）。
    ///
    /// 与通用 [`GlueMgr::route_case`] 的关系：case0xe 的路由日志（CaseRouted）
    /// 仍走通用路径（本方法内调）；本面承载其**执行链**——TeamColor 面板
    /// 关闭族四内层序（空谓词门 `FUN_6f33e1b0` → 切换器 `FUN_6f31f1d0` →
    /// 逐玩家清理 `FUN_6f2e13b0`×N → 拆除主 `FUN_6f2e9e70`），模型=
    /// [`crate::glue::teamcolor::TeamColorPanel::close_from_score_screen`]
    /// （面板状态=[`GlueMgr::teamcolor`] 域字段，全局 `DAT_6fbe61ec` 同工位）。
    /// `player_count` =逐玩家清理上界（调用方 `this+0x184` 运行期读数——
    /// 宿主读数显式输入纪律，不猜）。空态早退如实承载（门=true 不走内层，
    /// E-0194②）；结果以 [`ExtEvent::TeamColorClosed`] 落档。
    pub fn route_ss_team_color(&mut self, player_count: u32) -> Result<(), RouteError> {
        self.route_case(12, cases::SS_TEAM_COLOR_EVENT)?;
        let empty_gate = self.teamcolor.is_empty();
        self.teamcolor.close_from_score_screen(player_count);
        self.log.push(ScreenEvent::Ext(ExtEvent::TeamColorClosed {
            screen: 12,
            empty_gate,
            players_cleaned: if empty_gate { 0 } else { player_count },
        }));
        Ok(())
    }

    /// SetScreen 过渡音频接线（消费 [`crate::audio::AudioDirector`] 已产品化
    /// pub 面；audio.rs 本体零改动）。
    ///
    /// 时序（已证锚+假设注记，见模块追加段头）：
    /// 1. **离屏停**（旧屏在场且异屏切换）：[`crate::audio::AudioDirector::
    ///    leave_screen`]（按类停→循环帧柄停→音乐全停→会话旗清）——SS 退场族
    ///    已证序「音频停 FUN_6f76ecd0 先于 SetScreen」（E-0126 事实①③）；
    /// 2. **切屏**：既有 [`GlueMgr::set_screen`]（E-0008 状态机：旧屏卸载
    ///    slot54 → 当前屏写）；
    /// 3. **入屏编排**：E-0029 描述符表查目标屏音频槽（24 描述符→17 音频槽
    ///    索引，[`crate::glue::Screens::audio_for`]）→ [`crate::audio::
    ///    AudioDirector::enter_screen`]（会话交接→屏乐→循环帧＝E-0129 事实
    ///    ④⑤⑥ 转录序；SetScreen 体已证音频锚四件见段头）。音频 -1 槽屏
    ///    → 无编排（[`ExtEvent::AudioAbsent`]）；`version/pick/rand` 原样
    ///    透传（DAT_6fb592f0 运行期值未证，调用方承载）。
    ///
    /// 同屏重入（leaving==target）：原版 SetScreen 同屏不卸载（E-0008 同址
    /// 判定沿），音频两侧均跳过；目标未构建 → 先显式错，音频面零副作用。
    pub fn set_screen_with_audio<B: crate::audio::AudioBackend, R: crate::audio::NameResolver>(
        &mut self,
        target: u8,
        aux: u32,
        director: &mut crate::audio::AudioDirector<B, R>,
        screens: &crate::glue::Screens,
        version: u32,
        pick: i32,
        rand: u32,
    ) -> Result<Option<crate::audio::ScreenMusicOutcome>, BuildError> {
        // 目标在场前置门（两步模型：构建→切换；失败零音频副作用）。
        if self.screen(target).is_none() {
            return Err(BuildError::UnimplementedScreen(target));
        }
        let leaving = self.current;
        let transition = leaving != Some(target);
        if transition {
            if let Some(old) = leaving {
                director.leave_screen();
                self.log
                    .push(ScreenEvent::Ext(ExtEvent::AudioLeft { screen: old }));
            }
        }
        self.set_screen(target, aux)?;
        let mut outcome = None;
        if transition {
            match screens.audio_for(target as usize) {
                Some(slot) => {
                    outcome = Some(director.enter_screen(
                        slot.music,
                        slot.loop_frame,
                        version,
                        pick,
                        rand,
                    ));
                    self.log.push(ScreenEvent::Ext(ExtEvent::AudioEntered {
                        screen: target,
                        outcome: outcome.expect("Some 已置"),
                    }));
                }
                None => {
                    self.log
                        .push(ScreenEvent::Ext(ExtEvent::AudioAbsent { screen: target }));
                }
            }
        }
        Ok(outcome)
    }
}

impl From<BuildError> for RouteError {
    fn from(e: BuildError) -> Self {
        match e {
            BuildError::UnimplementedScreen(i) => RouteError::ScreenUnsupported(i),
            // 直切路 switch_to 只出 UnimplementedScreen（目标在场门先行）——
            // 其余变体不可达，显式登记不静默。
            other => {
                unreachable!("DirectSwitch 只经 switch_to（UnimplementedScreen 域）：{other:?}")
            }
        }
    }
}
