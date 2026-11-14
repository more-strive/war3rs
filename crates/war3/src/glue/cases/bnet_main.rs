//! BattleNetMainFrame 槽3 26 case 域（E-0118：const join bnet::MAIN_CASES 单源+语义元数据）。
use super::*;

// ---------------------------------------------------------------------------
// 追加段：BattleNetMainFrame 槽3 26 case（E-0118 两轮取证消费，
// 2026-11-14 Glue 扩屏班刀1）。
//
// 证据：E-0118 事实②+二轮（Main 分发体 0x6f2d0db0，108 行 switch 26 路；
// handler 全表= [`super::super::bnet::MAIN_CASES`] 产品面）+ 摘要
// `evidence/summaries/e0118-case-semantics.txt` Main 节逐行注记 + E-0102
// （屏 [15] 注册对 9 名+direct 2；Known 集 26 号 {0..0x19} 与本表全等）+
// E-0063（SetScreen 20 调用点 host 0x6f2d0db0 行=ObjectField{Esi,0x168}——
// case 0x19 handler 即 FUN_6f2e6520 本体〔切战役屏〕=退场路字段驱动形态，
// 与 VR c0xa/LS c9 inline 消费行同族但 handler 非零直录）+ E-0008/E-0013
// （构建器 0x6f2a4730/描述符行）+ E-0124（BattleNetMainFrame →
// `UI\FrameDef\Glue\BattleNetMain.fdf` 顶层帧在档）。
//
// 与既有 12 屏表的一处差异：其余屏 handler VA 由本模块物理表直接承载；
// BN Main 的 handler 全表已作为 E-0118 产品面落在 `super::super::bnet::MAIN_CASES`
// ——本段以 const join（[`bnet_row`]）保持 handler 单源，只叠加
// 「号→定性语义」元数据（source/confidence/summary=摘要注记转录）。
// Confidence 口径循 E-0123 先例：摘要带实质注记行=Definite；仅大小/标签行
// =Partial（不升级不降级；case 0x14 handler=FN_CONTROLSET_LEAVE 跨常量
// 同体对合，升 Definite）。
// ---------------------------------------------------------------------------

use super::super::bnet;

/// BattleNetMainFrame 槽3（事件分发器）体 VA（= [`bnet::MAIN_SLOT3`] =
/// [`super::super::events::SCREEN_EVENTS`] [15] 行 slot3_va，三源同址锚）。
pub const DISPATCH_BNET_MAIN: u32 = 0x6f2d_0db0;
/// BN Main 退场路 case 号（handler=FUN_6f2e6520 本体；E-0118 Main case 19
/// 「SetScreen 核心+切战役屏」）。
pub const BNET_MAIN_EXIT_CASE: u32 = 0x19;
/// 退场路 ECX 字段偏移（E-0063 CALLERS host 0x6f2d0db0 行=esi+0x168；
/// 数据驱动目标〔切战役屏〕，静态不定值不猜）。
pub const BNET_MAIN_EXIT_FIELD: u32 = 0x168;

/// BN Main case 行 const join 器（handler VA 单源=`bnet::MAIN_CASES`，
/// 越界=编译期 panic——两表 26/26 锁死）。
const fn bnet_row(idx: usize, source: CaseSource, c: Confidence, s: &'static str) -> CaseEntry {
    CaseEntry {
        code: bnet::MAIN_CASES[idx].case_id,
        handler_va: bnet::MAIN_CASES[idx].handler,
        source,
        confidence: c,
        summary: s,
    }
}

/// BattleNetMainFrame 槽3 26 case 全表（{0..0x19}；E-0118 摘要 Main 节
/// 逐行转录；E-0102 Known 集同口径）。
pub const BNET_MAIN_CASES: [CaseEntry; 26] = [
    bnet_row(
        0,
        CaseSource::Fdf("TOSButton"),
        Confidence::Definite,
        "TOSButton→条款面板装入（FUN_6f2ddbd0 面板族）",
    ),
    bnet_row(
        1,
        CaseSource::Fdf("NewAccountButton"),
        Confidence::Definite,
        "NewAccountButton→注册面板族",
    ),
    bnet_row(
        2,
        CaseSource::Direct(0x6f0b_f020),
        Confidence::Definite,
        "直发注册 FUN_6f0bf020(2)→realm 回退链（E-0064）",
    ),
    bnet_row(
        3,
        CaseSource::Fdf("ChangePasswordButton"),
        Confidence::Definite,
        "ChangePasswordButton",
    ),
    bnet_row(
        4,
        CaseSource::Fdf("ChangeEmailButton"),
        Confidence::Definite,
        "ChangeEmailButton",
    ),
    bnet_row(
        5,
        CaseSource::Fdf("LogonButton"),
        Confidence::Definite,
        "LogonButton→弹窗+FUN_6f29e8f0 连接门",
    ),
    bnet_row(
        6,
        CaseSource::NonFdf,
        Confidence::Definite,
        "偏好读（FUN_6f023e00/ed0 偏好单例）+设备判定弹窗（E-0064 槽11 族呼应）",
    ),
    bnet_row(
        7,
        CaseSource::NonFdf,
        Confidence::Partial,
        "体 22 行〔弹窗〕，摘要无注记（E-0118 仅大小/标签）",
    ),
    bnet_row(
        8,
        CaseSource::Fdf("AgreeButton"),
        Confidence::Definite,
        "AgreeButton→面板族",
    ),
    bnet_row(
        9,
        CaseSource::Fdf("DisagreeButton"),
        Confidence::Definite,
        "DisagreeButton→面板族",
    ),
    bnet_row(
        10,
        CaseSource::NonFdf,
        Confidence::Partial,
        "体 61 行〔弹窗〕，摘要无注记",
    ),
    bnet_row(
        11,
        CaseSource::NonFdf,
        Confidence::Definite,
        "弹窗+FUN_6f30fa20（net 注册）",
    ),
    bnet_row(12, CaseSource::NonFdf, Confidence::Partial, "体 26 行，摘要无注记"),
    bnet_row(
        13,
        CaseSource::NonFdf,
        Confidence::Definite,
        "FUN_6f30d990 net 发送带",
    ),
    bnet_row(14, CaseSource::NonFdf, Confidence::Partial, "体 54 行，摘要无注记"),
    bnet_row(
        15,
        CaseSource::NonFdf,
        Confidence::Definite,
        "音乐族：体内调 FUN_6f33b500（=FN_CLICK_SOUND，callee 非 handler 本体；E-0008 音乐邻域）",
    ),
    bnet_row(
        16,
        CaseSource::Fdf("OKButton"),
        Confidence::Definite,
        "OKButton→连接流程族（FUN_6f2c8540/8880/cf240/d9770）",
    ),
    bnet_row(
        17,
        CaseSource::Fdf("CancelButton"),
        Confidence::Definite,
        "CancelButton→焦点+FUN_6f09dd80（非切屏——BN Main 退场走 case 0x19）",
    ),
    bnet_row(
        18,
        CaseSource::NonFdf,
        Confidence::Partial,
        "体 13 行〔弹窗〕，摘要无注记",
    ),
    bnet_row(
        19,
        CaseSource::NonFdf,
        Confidence::Definite,
        "FUN_6f2c07c0 GlueData 单例+FUN_6f2efac0",
    ),
    bnet_row(
        20,
        CaseSource::NonFdf,
        Confidence::Definite,
        "CControlSet 集离场（handler=FN_CONTROLSET_LEAVE 同体对合；E-0123 常量族）",
    ),
    bnet_row(
        21,
        CaseSource::NonFdf,
        Confidence::Partial,
        "体 102 行〔弹窗〕，摘要无注记",
    ),
    bnet_row(22, CaseSource::NonFdf, Confidence::Partial, "体 26 行，摘要无注记"),
    bnet_row(23, CaseSource::NonFdf, Confidence::Partial, "体 9 行，摘要无注记"),
    bnet_row(24, CaseSource::NonFdf, Confidence::Partial, "体 47 行，摘要无注记"),
    bnet_row(
        25,
        CaseSource::NonFdf,
        Confidence::Definite,
        "退场路：handler=SetScreen 核心（framedef 错误串+战役族 FUN_6f209810/214220/215210=切战役屏；ECX=[esi+0x168] 字段驱动）",
    ),
];

/// 按事件号查 BattleNetMainFrame case（E-0118 Main 26 路）。
pub fn bnet_main_case(code: u32) -> Option<CaseEntry> {
    BNET_MAIN_CASES.iter().copied().find(|e| e.code == code)
}
