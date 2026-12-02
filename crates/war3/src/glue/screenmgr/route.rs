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
    /// 装载屏入口请求（Skirmish Play case0x0b——启动体 `FUN_6f2848d0` 尾
    /// `FUN_6f2e6520`=SetScreen(1) 平面切屏〔e0212j 体级〕；切换执行+装载
    /// 任务生产归 menuflow pump 消费〔`switch_with_audio(1)`+CLoading 队列
    /// 种子〕——w37 R3）。
    LoadEntryRequested { screen: u8, code: u32 },
    /// SS 退场哨兵写（case0xd guard `!=0x11` 通过后：全局写 0x11；音频停
    /// 先行序按 [`cases::FN_SS_EXIT_FAMILY`] 已证内序注记——接线见
    /// [`GlueMgr::set_screen_with_audio`]）。
    ExitSentinelWritten { screen: u8, value: u32 },
    /// SS 退场 guard 阻断（全局已是 [`cases::GAME_MODE_SENTINEL_IDLE`]）。
    ExitSentinelGuardBlocked { screen: u8 },
    /// 过渡音频入屏编排（[`crate::audio::AudioDirector::enter_screen`] 结果；
    /// FUN_6f2e6520 音频槽有槽支=工厂成功后 FUN_6f33b540 屏乐+FUN_6f2afb60
    /// 循环帧的模型承载——E-0273 事实③证序）。
    AudioEntered {
        screen: u8,
        outcome: crate::audio::ScreenMusicOutcome,
    },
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
    /// `screen_hidden`=显示期当前屏已隐藏——屏恢复位 [0x5f]；
    /// `callback`=显示期钉定的回投目标屏（[0x5e] 换装面模型——E-0272 刀二
    /// 销案「callback（=屏对象）vt+0xc=屏槽3 直达」；`None`=无 callback）。
    DialogShown {
        mode: u8,
        kind: u32,
        screen_hidden: bool,
        callback: Option<u8>,
    },
    /// DialogWar3 单例关闭（`[0x5b]=0/[0x5f]=1`+屏恢复模型；
    /// `replayed=true`=staging 回投在场——事件键 0x40090064，
    /// `kind`=[0x5d] 显示期令牌（回投 case）+`payload`=关闭位 ECX
    /// （staging+0x10 门控/注销载荷——E-0272 刀三值域））。
    DialogClosed {
        kind: u32,
        payload: u32,
        replayed: bool,
    },
    /// SetScreen 体首离场旗标（FUN_6f2e6520：`_DAT_6fb662e8|=1`——守卫
    /// 通过即写，先于旧屏卸载序；位0 同步 SUSPEND——E-0273 事实③①）。
    SetScreenLeaveFlag,
    /// mgr 编排三域清（`+0x19C=0/+0x1A0=0x11/+0x1A4=0`——旧屏在场时随
    /// 卸载序写；E-0272 刀二退出确认路 FUN_6f2ee6b0 同域互证）。
    OrchestrationFieldsCleared,
    /// mgr 基类通知（FUN_6f2e6520 `vt+0x18(1)`——CGlueMgr 槽6；语义未证=
    /// 调用形状承载，不宣称副作用）。
    MgrBaseNotified,
    /// 非 ScoreScreen 特殊分支（目标≠0xc ⇒ FUN_6f3392c0()+FUN_6f2c2720()；
    /// 两体语义未证=调用形状承载——E-0008「0xc 跳过」互证）。
    NonScoreSpecialBranch { target: u8 },
    /// SetScreen 工厂链失败（`"Error, framedef for \"%s\" not found!"`
    /// 描述符标题串 + FUN_6f18cb00 + mgr+0x180=0x11 哨兵 → return；
    /// 音频槽不到达——E-0273 事实③）。
    ScreenFactoryFailed { target: u8 },
    /// 音频槽停支（描述符==-1 ⇒ FUN_6f33d870=SCREEN_MUSIC_STOP——
    /// [`crate::audio::AudioDirector::stop_screen_music`] 已执行）。
    AudioStopped { screen: u8 },
    /// ROC 特殊分支（目标 7 ∧ DAT_6fb592f0==0 ⇒ FUN_6f214220(0)/
    /// FUN_6f209810/FUN_6f215210(0)——PROFILE/战役进度族锚（E-0273 事实⑤
    /// 映射）；版本值运行期未证=调用方承载，本事件=调用形状）。
    RocSpecialBranch { target: u8 },
    /// SetScreen 尾调用（FUN_6f2b4880——语义未证=调用形状承载；循环帧
    /// 早退支不达）。
    SetScreenTail,
    /// 通用对话框栈首入（E-0271①：FUN_6f2b3110 push 时旧值 0 →
    /// `FUN_6f7c0f10+FUN_6f7c0c20(0)`+**清离场旗 bit0**〔已执行〕
    /// +FUN_6f09dd80〔形状级〕）。
    DialogStackFirstEntry { screen: u8 },
    /// 退场路消费读到**从未写入**的字段（LMLoad case7 `SetScreen([esi+0x178])`
    /// 的未写分支——构造初值未证，结构化跳过不猜；与 evtrt SP case0x1a
    /// FieldUnset Recorded 行同口径）。
    ExitSwitchUnconsumed {
        screen: u8,
        code: u32,
        arg_field: u32,
    },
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
        10 => cases::lm_load_case(code),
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
        10 => cases::DISPATCH_LM_LOAD,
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
        // LMLoad 返回路径（E-0273⑥ D1）：case1=`FUN_6f2e4410(8)` **延迟切屏
        // 写** +0x178=8（写体=FUN_6f2e4xx0 家族形——体未投，消费点=case7
        // CALLERS 行机械闭合注记）；case7=离场旗|=1+`SetScreen([esi+0x178])`
        // 消费（与 SP case0x1a〔+0x2c0〕同族两步承载——**case7 分发触发源
        // 未证**（无 E-0270 形定时器锚），调用方显式两步）；case4=退场侧
        // inline 离场旗|=1（+FUN_6f09c700+FUN_6f09cca0(1,0,0) 形状级）。
        if screen == 10 && code == 1 {
            return self
                .request_delayed_lm_load(cases::LM_LOAD_CANCEL_TARGET as u32)
                .map_err(RouteError::from);
        }
        if screen == 10 && code == cases::LM_LOAD_EXIT_CASE {
            return match self.consume_delayed_lm_load() {
                Ok(()) => Ok(()),
                Err(e) => match e {
                    BuildError::FieldUnset { field, .. } => {
                        // 字段未写：构造初值未证（不猜 SetScreen(0) 形）。
                        self.log
                            .push(ScreenEvent::Ext(ExtEvent::ExitSwitchUnconsumed {
                                screen,
                                code,
                                arg_field: field,
                            }));
                        Ok(())
                    }
                    other => Err(RouteError::from(other)),
                },
            };
        }
        if screen == 10 && code == 4 {
            self.leave_flag |= 1;
            if self.leave_flag & 1 != 0 {
                self.suspend = true;
            }
            self.log.push(ScreenEvent::Ext(ExtEvent::LeaveFlagSet {
                screen,
                code,
                kind: cases::LeaveKind::Light,
            }));
            return Ok(());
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
        // CustomCampaign Cancel 直切族（2026-11-19 菜单资源管线窗接线）：
        // case0x01=`FUN_6f2e41c0(4)`（E-0123 摘要行）——实参 4=SinglePlayerMenu，
        // 与 VR/LS Cancel 同值目标；同走既有 direct_switch（目标屏未构建或
        // 非支持域=UnimplementedScreen 结构化 Err）。
        if screen == 6 && code == cases::CUSTOM_CAMPAIGN_CANCEL_CASE {
            return self
                .direct_switch(screen, cases::CANCEL_SWITCH_TARGET_SCREEN as u8)
                .map_err(RouteError::from);
        }
        // Skirmish Cancel 直切族（2026-11-19 w34 接线·e0286b 体级）：
        // case0x0c=FUN_6f2c8cd0——门 (this+0x1d4&1)==1 → FUN_6f2e45e0(4)
        // （直切族第四员：目标写 +0x270 槽〔家族异槽——FUN_6f2e4410=+0x178〕
        // +离场旗清 DAT_6fb662e8&=~1+FUN_6f7c0c20(0)+屏乐+FUN_6f30ecd0）——
        // 实参 4=SinglePlayerMenu，与 VR/LS/CustomCampaign Cancel 同值目标；
        // 前导 FUN_6f281680+FUN_6f30d840=面板域清理形状级（行为面归后续刀）。
        if screen == 5 && code == cases::SKIRMISH_CANCEL_CASE {
            return self
                .direct_switch(screen, cases::CANCEL_SWITCH_TARGET_SCREEN as u8)
                .map_err(RouteError::from);
        }
        // Campaign BackButton 两跳链尾（E-0286b×E-0191×E-0270②＋E-0329② 闭合）：
        // case0→arm tag0x13→拆卸支 arm tag0x15→本 case=FUN_6f2e4170 直切族
        // 目标公式 = `(DAT_6fbe5388[0] != 0) * 2 + 4`：
        // - 自定义战役路径非空 → 屏 6（CustomCampaignMenu）；
        // - 官方战役（路径空）→ 屏 4（SinglePlayerMenu）。
        if screen == 7 && code == cases::skirmish::campaign_back::SWITCH_CASE {
            let target =
                crate::glue::campaign::campaign_cancel_target(self.custom_campaign_path.as_deref());
            return self.direct_switch(screen, target).map_err(RouteError::from);
        }
        // Skirmish Play→装载屏入口（2026-11-19 w37 R3 接线·E-0229 面2 Play
        // 链十站尾+e0212j 启动体体级）：case0x0b=FUN_6f2da110→…→启动体
        // `FUN_6f2848d0`（map 名→在档检查→开档链→**FUN_6f2e6520=SetScreen(1)**
        // ——566B 平面切屏非直切族）⇒ 本臂叠加装载入口请求事件（不早退——
        // CaseRouted 语义行保持既有断言面；切换+装载任务生产归 menuflow
        // pump：`switch_with_audio(1)` 统一过渡+队列种子——CLoading 懒建/
        // 预算算式既有面）。
        if screen == 5 && code == cases::SKIRMISH_PLAY_CASE {
            self.log
                .push(ScreenEvent::Ext(ExtEvent::LoadEntryRequested {
                    screen,
                    code,
                }));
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
    /// 可见门的重复显示承载）。`kind`=站点约定令牌（`callback=None`
    /// 落 0——`[0x5d]=p2?p1:0`）。**`callback`=显示期钉定的回投目标屏**
    /// （[0x5e] 换装面——关闭回投投给该屏的槽3，E-0272 刀二销案）。
    pub fn show_war3_dialog(
        &mut self,
        mode: u8,
        text: &str,
        kind: u32,
        callback: Option<u8>,
        scale_value: f32,
    ) -> bool {
        let Some(face) = self.war3_dialog.as_mut() else {
            return false;
        };
        if face.is_visible() {
            return false;
        }
        let has_callback = callback.is_some();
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
        self.dialog_callback = callback;
        self.log.push(ScreenEvent::Ext(ExtEvent::DialogShown {
            mode: mode & 3,
            kind: kind_token,
            screen_hidden: hidden,
            callback,
        }));
        true
    }

    /// DialogWar3 关闭（`FUN_6f28db50` 宿主编序：`face.close`→**屏恢复先于
    /// 回投**（[0x5f]→当前屏 vt+d4/d0 模型：记录位真→恢复显示）→落档）。
    ///
    /// 返回（staging 回投, callback 屏）：回投在场=`Some`（**flag≠0 ∧
    /// callback 在场**——`kind`=[0x5d] 显示期令牌=回投 case、`payload`=关闭
    /// 位 ECX=staging+0x10 载荷），调用方分发到 **callback 屏槽3**
    /// （`dispatch_case(屏, kind, payload)`——槽3 `switch(*(event+8))` 直证）；
    /// 单例未建/未显示=（None, None）。callback 位随关闭清（[0x5e]=0）。
    pub fn close_war3_dialog(
        &mut self,
        payload: u32,
        flag: u32,
    ) -> (Option<crate::dialog::face::DialogClosedEvent>, Option<u8>) {
        if !self.war3_dialog.as_ref().is_some_and(|f| f.is_visible()) {
            return (None, None);
        }
        // 屏恢复先于回投（原版序：FUN_6f0ca020 恢复块在 callback 块之前）。
        if self.dialog_screen_hidden {
            if let Some(cur) = self.current {
                if let Some(frame) = self.screen(cur).map(|s| s.frame) {
                    let flags = self.arena.body(frame).flags_c;
                    self.arena.body_mut(frame).flags_c = flags & !3;
                }
            }
            self.dialog_screen_hidden = false;
        }
        let ev = self
            .war3_dialog
            .as_mut()
            .expect("可见门已过——单例在场")
            .close(payload, flag);
        let callback = self.dialog_callback.take();
        self.log.push(ScreenEvent::Ext(ExtEvent::DialogClosed {
            kind: ev.as_ref().map_or(0, |e| e.kind),
            payload,
            replayed: ev.is_some(),
        }));
        (ev, callback)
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

    /// SetScreen 过渡音频接线（FUN_6f2e6520 音频槽段——**E-0273 事实③证序**，
    /// 2026-11-18 收口：替换 2026-11-13「离屏停先行」假设〔见 screens.rs 段头
    /// 旧注记；E-0273 raw 复读证伪——体内无前置 leave，音频=工厂成功后的
    /// 单段目标屏槽处理〕）。
    ///
    /// 证序（工厂成功后；`version/pick/rand` 原样透传——DAT_6fb592f0
    /// 运行期值未证，调用方承载）：
    /// 1. 描述符音频槽==-1 → [`crate::audio::AudioDirector::stop_screen_music`]
    ///    （FUN_6f33d870=SCREEN_MUSIC_STOP 停形状）→ [`ExtEvent::AudioStopped`]；
    ///    （支持域内 0..0x10 全有槽，-1 屏=17..23 未扩——本支当前不可达，
    ///    扩屏后即达，按证序实装）；
    /// 2. 有槽 → 屏乐/循环帧名版本化 `%s_V%d` 查找（FUN_6f324ad0）→
    ///    [`crate::audio::AudioDirector::enter_screen`]（E-0129 事实④⑤⑥
    ///    转录=FUN_6f33b540 屏乐+FUN_6f2afb60 循环帧）；**屏乐查找 miss
    ///    （FUN_6f324ad0 返 NULL）→ 补停**（FUN_6f33d870——raw 定谳）；
    /// 3. 循环帧已播 → 原版早退（ROC 特殊/尾调用不达——形状承载）；
    ///    否则 ROC 特殊（目标 7∧version==0 域）+ 尾 FUN_6f2b4880 落事件。
    ///
    /// 同屏重入：体首守卫不过（[`GlueMgr::set_screen`] no-op）⇒ 音频零副作用；
    /// 工厂失败：音频槽不到达（Err 路径先返回——原版序）。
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
        let leaving = self.current;
        let transition = leaving != Some(target);
        // 切屏主体（守卫/离场旗/卸载序/哨兵/通知/特殊/工厂成败——switch_to）。
        self.set_screen(target, aux)?;
        if !transition {
            return Ok(None); // 同屏非强制：整段跳过（零音频零事件）。
        }
        // 音频槽（工厂成功后——FUN_6f2e6520 尾段）。
        let mut outcome = None;
        match screens.audio_for(target as usize) {
            None => {
                // -1 槽 → FUN_6f33d870 停（支持域外屏经工厂门先 Err，本支=扩屏后备）。
                director.stop_screen_music();
                self.log
                    .push(ScreenEvent::Ext(ExtEvent::AudioStopped { screen: target }));
            }
            Some(slot) => {
                // raw 空串语义：`*pcVar3=='\0'` ⇒ 不 sprintf 不查找不停不播
                // （0x6f950d90 空串常量族）——Some("") 映射 None（跳过屏乐臂，
                // 循环帧臂照走）；NULL 查找 miss（有名双 miss）才停。
                let music_named = slot.music.is_some_and(|m| !m.is_empty());
                let music_base = if music_named { slot.music } else { None };
                let entered =
                    director.enter_screen(music_base, slot.loop_frame, version, pick, rand);
                // 屏乐有名查找 miss（FUN_6f324ad0 返 NULL）→ FUN_6f33d870 停
                // （raw 定谳；enter_screen 的 NoVariant=版本化+原名双 miss 位）。
                if music_named && matches!(entered, crate::audio::ScreenMusicOutcome::NoVariant) {
                    director.stop_screen_music();
                }
                outcome = Some(entered);
                self.log.push(ScreenEvent::Ext(ExtEvent::AudioEntered {
                    screen: target,
                    outcome: entered,
                }));
                // 循环帧名非空 → FUN_6f2afb60 后**早退**（ROC 特殊/尾调用不达——raw 定谳）。
                if slot.loop_frame.is_some_and(|f| !f.is_empty()) {
                    return Ok(outcome);
                }
                // ROC 特殊（目标 7 ∧ DAT_6fb592f0==0 → FUN_6f214220(0)/6f209810/6f215210(0)；
                // version==0 判据=运行期读数，调用方透传域）——raw：ROC 在有槽支内。
                if target == 7 && version == 0 {
                    self.log
                        .push(ScreenEvent::Ext(ExtEvent::RocSpecialBranch { target }));
                }
            }
        }
        // 尾 FUN_6f2b4880（-1 支与有槽无循环帧支均达）。
        self.log.push(ScreenEvent::Ext(ExtEvent::SetScreenTail));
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
