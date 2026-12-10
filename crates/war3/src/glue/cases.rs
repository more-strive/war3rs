//! 屏级 case 语义静态表第一刀（E-0144）：MainMenuFrame + OptionsMenu 两屏
//! 槽3 逐事件号处理器全表。
//!
//! 证据：E-0121（**主数据源**——第三路独立复验 633/633 + 机制增补；摘要
//! `evidence/summaries/e0114-screen-event-semantics.txt` A/B 节逐 case 行、
//! C 节闭环断言）、E-0114（MainMenu 34 case 首刀；其中 case0x19/case0xe/
//! case0x1e 三行按 E-0121 事实⑥勘误候选以复验版为准）、E-0120（Options
//! 24 case 首刀；事实③/case22 同勘误口径）、E-0102（[`super::events`]
//! 注册对/case 集跨表）、E-0063/E-0090（SetScreen 约定/调用点双锚/
//! [`super::builders`] 屏枚举）、E-0064（槽21 角色/SUSPEND 旗标）。
//!
//! 只做**静态表与机制常量**：case→handler VA→定性语义；运行时行为（分发/
//! 注册/SetScreen 执行）不实现。定性三档沿 E-0121 原文（【定】/【机制定】/
//! 【部分】），不升级不降级；体未投函数以 handler VA + 注记表达。
//!
//! 第十二面（E-0192/E-0167 消费）：对局内选项三 Panel（CEscMenuMainPanel/
//! OptionsPanel/SaveGamePanel）45 case 全表 + MainPanel `+0x168` 状态机
//! 逐态业务名域（FDF 实名）+ OptionsPanel 四 tab 状态名域（Gameplay/Video/
//! Sound/Network，偏好集对合）。见文末 `ESC_*` 常量族。
//!
//! 第十三面（E-0229 面2 消费）：Skirmish Play→启动体深语义静态时序——
//! Play 链节点表/旗标打包位表/通道键族普查表/CTestGameSetup 模式 switch
//! 表/两 handler 布防面板/game_session 装载接点对照。见文末
//! `SKIRMISH_PLAY_*` 常量族。

/// 槽3（事件分发器）体 VA。
pub const DISPATCH_MAIN_MENU: u32 = 0x6f2d_2410;
/// OptionsMenu 槽3 体 VA。
pub const DISPATCH_OPTIONS_MENU: u32 = 0x6f29_6850;
/// MainMenu 槽21（ESC/系统通道）体 VA。
pub const SLOT21_MAIN_MENU: u32 = 0x6f2d_78a0;
/// OptionsMenu 槽21 体 VA。
pub const SLOT21_OPTIONS_MENU: u32 = 0x6f29_7900;

/// 延迟切屏字段：MainMenu `this+0x250`（写=FUN_6f2e4470(N)，读=case 0x19 SetScreen）。
pub const DELAYED_SCREEN_FIELD_MAIN: u32 = 0x250;
/// 延迟切屏字段：Options `this+0x180`（写=OK 流 FUN_6f29b6b0(2)，读=case 0x16 SetScreen）。
pub const DELAYED_SCREEN_FIELD_OPTIONS: u32 = 0x180;
/// 延迟切屏写函数（守卫 +0x5d0==0；注销 4 类观察者；音频浮点 fire）。
pub const FN_DELAYED_SCREEN_WRITE: u32 = 0x6f2e_4470;
/// SetScreen 本体（E-0063 20 调用点定案；体未投——调用点锚）。
pub const FN_SETSCREEN: u32 = 0x6f2e_6520;
/// SetScreen 调用点双锚（E-0121 C③：MainMenu case0x19 / Options case0x16）。
pub const SETSCREEN_CALLSITE_MAIN_MENU: u32 = 0x6f2d_25ca;
pub const SETSCREEN_CALLSITE_OPTIONS_MENU: u32 = 0x6f29_698b;

/// SUSPEND 切屏挂起旗标（E-0063 同址 0x6fb662e8；MainMenu case0x1b/Options case0x10/0x14 置位）。
pub const SUSPEND_FLAG_VA: u32 = 0x6fb6_62e8;

/// 全局切屏请求（MainMenu case0x16 写 2=开始游戏装载路；FUN_6f2e2790 GlobalMemory 形态消费）。
pub const GLOBAL_SCREEN_REQUEST_VA: u32 = 0x6fb6_9028;

/// OK=应用（体 134B：偏好写读 FUN_6f29b260 + 音频应用 FUN_6f29b6b0）。
pub const OPTIONS_OK_HANDLER: u32 = 0x6f29_82c0;
/// Cancel=放弃并回读（体 2093B：重读存储偏好刷新 UI）——OK/Cancel 反转定案（E-0120 事实②）。
pub const OPTIONS_CANCEL_HANDLER: u32 = 0x6f29_5c20;

/// Options 偏好写集（case 6/7/8/9/0xb/0xc/0xe；复选 0x1a/0x1c/0x1e+滑值 0x1b/0x1d/5+三态 9/10）。
pub const OPTIONS_PREF_WRITE_SET: [u32; 8] = [0x1a, 0x1b, 0x1c, 0x1d, 0x1e, 5, 9, 10];
/// Options Cancel 回滚集（FUN_6f023ed0 比较读 + FUN_6f023240 条件重读；9/10 挂偏好 8 比较支）。
pub const OPTIONS_PREF_ROLLBACK_SET: [u32; 14] =
    [0, 1, 2, 3, 5, 8, 9, 10, 0x15, 0x1a, 0x1b, 0x1c, 0x1d, 0x1e];

/// case 来源（E-0121 A/B 节行内标注）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CaseSource {
    /// FDF 注册对（控件名；与 [`super::events::SCREEN_EVENTS`] 注册集一致锚）。
    Fdf(&'static str),
    /// 体内直接原语调用（原语 VA）。
    Direct(u32),
    /// 非 FDF 通道（子帧/系统/事件链驱动；触发源遍历未做=E-0114 未决⑤）。
    NonFdf,
}

/// 定性分级（沿 E-0121 逐 case 标注，不升级不降级）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confidence {
    /// 【定】。
    Definite,
    /// 【机制定】（机制闭合/业务名或 callee 体未投）。
    Mechanism,
    /// 【部分】（支路仅主干登记）。
    Partial,
}

/// 一条槽3 case 语义。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CaseEntry {
    /// case 号（=事件号；E-0101 载荷=case 号）。
    pub code: u32,
    pub source: CaseSource,
    /// 处理器首调 VA（0=inline 块）。
    pub handler_va: u32,
    pub confidence: Confidence,
    /// 语义摘要（E-0121 A/B 节行转录；勘误口径见各条注）。
    pub summary: &'static str,
}

const fn fdf(code: u32, name: &'static str, va: u32, c: Confidence, s: &'static str) -> CaseEntry {
    CaseEntry {
        code,
        source: CaseSource::Fdf(name),
        handler_va: va,
        confidence: c,
        summary: s,
    }
}

const fn direct(code: u32, prim: u32, va: u32, c: Confidence, s: &'static str) -> CaseEntry {
    CaseEntry {
        code,
        source: CaseSource::Direct(prim),
        handler_va: va,
        confidence: c,
        summary: s,
    }
}

const fn nonfdf(code: u32, va: u32, c: Confidence, s: &'static str) -> CaseEntry {
    CaseEntry {
        code,
        source: CaseSource::NonFdf,
        handler_va: va,
        confidence: c,
        summary: s,
    }
}

// ===== 子模块（2026-11-14 规范一致性重构续班拆出；crate::glue::cases::* 经 re-export 路径零变；新增屏按域入子模块） =====

pub mod bnet_main;
pub mod escmenu;
pub mod lm_load;
pub mod lmjoin_chatroom;
pub mod main_menu;
pub mod replay_saved_score;
pub mod score_station;
pub mod single_player;
pub mod skirmish;
pub mod skirmish_play;

pub use bnet_main::*;
pub use escmenu::*;
pub use lm_load::*;
pub use lmjoin_chatroom::*;
pub use main_menu::*;
pub use replay_saved_score::*;
pub use score_station::*;
pub use single_player::*;
pub use skirmish::*;
pub use skirmish_play::*;
