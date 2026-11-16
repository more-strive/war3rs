//! glue 弹窗族结构化承载面（`glue::popupface`，P1 页面纵向班·刀2）。
//!
//! 证据（全部已登记，纯消费零新 REA job）：
//! - **FUN_6f090b00 = 通用弹窗入口**（窗型参数族）；调用点散布各屏 case 体与
//!   渲染前覆写槽（E-0114/E-0121 MainMenu、E-0064 Options 槽11、E-0122 SP
//!   档案族、E-0229⑤ Skirmish Play 失败面、E-0126⑤ VR OK 装载失败、
//!   E-0165 CLoading 装载态门 setter、E-0167/E-0192 对局内 ESC Panel 族）。
//! - **响应处理器形状**（E-0126 事实⑦：孪生对函数 token 多重集全等）：
//!   `FUN_6f30fa20(0/1)` 注销对 + `param+0x14`（kind）三分支族；
//!   MainMenu case0x14/0x15/0x1c 同族 kind 分流（E-0121 A 节；case0x14 行
//!   `this+0xc==0x200` = 弹窗事件结构携带窗型镜像的形状锚）。
//!
//! **本面边界（不猜面）**：FUN_6f090b00 逐体未取——窗型语义（0x20/0x80/
//! 0x100/0x200/0x400 五值族的逐型行为差异）、弹窗内部构造（帧树/按钮/文案
//! 装载）与显示链均未证（E-0121 未决④「窗型 0x100·0x200 差异」沿留）。
//! 本模块只登记**调用点**（窗型可辨行）与**响应分支形状**，弹窗 UI 不实现
//! ——失败路径的可执行面=各屏 case 路由（[`super::screenmgr::GlueMgr::
//! route_case`]）+ 本表结构化 [`REQUEST_SITES`]；显示面=显式 Pending
//! （[`DISPLAY_PENDING`]）。
//!
//! 窗型不可辨的弹窗提及行（仅「弹窗」无参值——如 Campaign case0xf 孪生
//! 注销对、LMCreate case4 219B 体、BNet 主屏〔弹窗〕族）不入调用点表，
//! 在 [`SHAPE_ONLY_SITES`] 逐条登记（体 VA + 出处），供后续取证窗定点。

/// 通用弹窗入口 VA（FUN_6f090b00；与 [`super::cases::skirmish_play::
/// FN_PLAY_POPUP`] 同址——测试互证，不复制语义）。
pub const FN_POPUP_ENTRY: u32 = 0x6f09_0b00;

/// 已观测窗型值族（调用点/响应分支实参并集；语义未证=仅值域闭合）。
/// 0x20 仅现于响应分支（VR4≡LS3 联机形 9 参支），无独立调用点行。
pub const WINDOW_FAMILY: [u32; 5] = [0x20, 0x80, 0x100, 0x200, 0x400];

/// 显示面阻塞声明（FUN_6f090b00 逐体未取）。
pub const DISPLAY_PENDING: &str =
    "弹窗显示链未证：FUN_6f090b00 逐体未取（窗型语义/内部构造/显示帧树），\
     E-0121 未决④窗型差异沿留——本面只承载调用点与响应分支形状，不实现弹窗 UI";

/// 调用点所属域（glue 24 屏族 vs 对局内 ESC Panel 族——后者不属屏幕枚举）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PopupDomain {
    /// glue 屏（屏枚举 + case 号 / 渲染前覆写槽）。
    Screen(u8),
    /// 对局内 ESC Panel 族（CEscMenu 三 Panel case 域；非 24 屏）。
    InGameEsc,
}

/// 一次弹窗请求的**可证程度**（窗型语义仍未证——见 [`DISPLAY_PENDING`]）。
///
/// 两态不是「实现进度」，而是证据状态：调用行在档且窗型实参可读= `Window`；
/// 只在摘要里记「弹窗」而窗型未录= `ShapeOnly`。显示面在两种状态下都是
/// Unsupported（FUN_6f090b00 逐体未取），本枚举只区分**请求能不能报出窗型**。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PopupOutcome {
    /// 窗型实参在档（[`REQUEST_SITES`] 命中行）。
    Window(u32),
    /// 窗型不可辨（[`SHAPE_ONLY_SITES`] 命中行）。
    ShapeOnly,
}

/// 屏域弹窗请求解析（纯查表；`case=None` 匹配非 case 通道行——Options 槽11/
/// Loading 槽55 体）。
///
/// 查表序：窗型可辨行优先（`REQUEST_SITES`），其次窗型不可辨行
/// （`SHAPE_ONLY_SITES`）；两表都不命中=`None`（该 case 无弹窗请求，或请求
/// 面未登记——调用方不得把 `None` 解释成「没有弹窗」以外的语义）。
pub fn outcome_at(screen: u8, case: Option<u32>) -> Option<PopupOutcome> {
    if let Some(site) = REQUEST_SITES
        .iter()
        .find(|s| s.domain == PopupDomain::Screen(screen) && s.case == case)
    {
        return Some(PopupOutcome::Window(site.window_type));
    }
    SHAPE_ONLY_SITES
        .iter()
        .find(|s| s.domain == PopupDomain::Screen(screen) && s.case == case)
        .map(|_| PopupOutcome::ShapeOnly)
}

/// 一条弹窗调用点（窗型可辨行）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PopupCallSite {
    pub domain: PopupDomain,
    /// case 号（None=非 case 通道：Options 槽11 渲染前覆写/CLoading 槽55 体/
    /// MainPanel 状态机行）。
    pub case: Option<u32>,
    /// 窗型实参（调用点在档值）。
    pub window_type: u32,
    /// 触发条件（失败面/确认面/提示面——按证据行原文口径）。
    pub condition: &'static str,
    /// 出处证据 ID。
    pub source: &'static str,
}

/// 窗型不可辨的弹窗提及行（体 VA；后续取证定点用）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShapeOnlySite {
    pub domain: PopupDomain,
    pub case: Option<u32>,
    /// 处理器体 VA（0=孪生对/族行，值由 cases 表单一源承载不在本表复制）。
    pub handler_va: u32,
    pub note: &'static str,
    pub source: &'static str,
}

/// 调用点登记表（窗型可辨行全量；屏内按枚举/案例号序）。
pub const REQUEST_SITES: [PopupCallSite; 16] = [
    // ── Loading（屏1；CLoading 槽55 体装载态门 setter switch p case0/1）──
    PopupCallSite {
        domain: PopupDomain::Screen(1),
        case: None,
        window_type: 0x80,
        condition: "CLoading 装载态门 setter（FUN_6f2e72b0(0/1)）switch p case0/1 弹窗",
        source: "E-0165 §B2 头尾组",
    },
    // ── MainMenu（屏2；E-0121 A 节逐行）──
    PopupCallSite {
        domain: PopupDomain::Screen(2),
        case: Some(0x05),
        window_type: 0x200,
        condition: "Credits 屏 CreditsFile_V%d 装载失败",
        source: "E-0114/E-0121",
    },
    PopupCallSite {
        domain: PopupDomain::Screen(2),
        case: Some(0x06),
        window_type: 0x200,
        condition: "隐藏测试地图直载失败",
        source: "E-0121 A 节",
    },
    PopupCallSite {
        domain: PopupDomain::Screen(2),
        case: Some(0x11),
        window_type: 0x200,
        condition: "查询+格式化弹窗（FUN_6f29d730 调用形状）",
        source: "E-0121 A 节",
    },
    PopupCallSite {
        domain: PopupDomain::Screen(2),
        case: Some(0x15),
        window_type: 0x100,
        condition: "注销×2 后 kind∈{0,5,其他} 分支（==1 注册支无弹窗）",
        source: "E-0121 A 节",
    },
    PopupCallSite {
        domain: PopupDomain::Screen(2),
        case: Some(0x18),
        window_type: 0x100,
        condition: "偏好应用路硬件兼容提示（声卡判定 FUN_6f339d80 族）",
        source: "E-0121 A 节",
    },
    PopupCallSite {
        domain: PopupDomain::Screen(2),
        case: Some(0x1c),
        window_type: 0x200,
        condition: "注销后 kind!=1 分支（==1→延迟切屏 8 支无弹窗）",
        source: "E-0121 A 节",
    },
    // ── OptionsMenu（屏3；槽11 渲染前覆写，非 case 通道）──
    PopupCallSite {
        domain: PopupDomain::Screen(3),
        case: None,
        window_type: 0x200,
        condition: "Options 槽11 渲染前覆写：偏好读+设备判定 FUN_6f339d80 族弹窗",
        source: "E-0064 事实②",
    },
    // ── SinglePlayerMenu（屏4；档案族）──
    PopupCallSite {
        domain: PopupDomain::Screen(4),
        case: Some(0x07),
        window_type: 0x200,
        condition: "添加档案 Ordinal_506 上限判定失败支",
        source: "E-0122",
    },
    PopupCallSite {
        domain: PopupDomain::Screen(4),
        case: Some(0x08),
        window_type: 0x200,
        condition: "删除档案确认（选中档+Ordinal_578 构串）",
        source: "E-0122",
    },
    // ── Skirmish（屏5；Play 失败面）──
    PopupCallSite {
        domain: PopupDomain::Screen(5),
        case: Some(0x0b),
        window_type: 0x200,
        condition: "Play 开始游戏装载失败面（FUN_6f2da110 内错误框+弹窗）",
        source: "E-0229 事实⑤",
    },
    // ── ViewReplay（屏13；OK 装载失败）──
    PopupCallSite {
        domain: PopupDomain::Screen(13),
        case: Some(0x00),
        window_type: 0x200,
        condition: "OK 开始回放装载准备==0 失败支（+Ordinal_578 版本串+回退）",
        source: "E-0126 事实⑤",
    },
    // ── 对局内 ESC Panel 族（非 24 屏）──
    PopupCallSite {
        domain: PopupDomain::InGameEsc,
        case: Some(0x01),
        window_type: 0x100,
        condition: "SaveGamePanel 存档重命名弹窗（SaveGameSaveButton）",
        source: "E-0167 A2-5/E-0192",
    },
    PopupCallSite {
        domain: PopupDomain::InGameEsc,
        case: Some(0x02),
        window_type: 0x100,
        condition: "SaveGamePanel 覆盖确认弹窗（SaveGameDeleteButton）",
        source: "E-0167 A2-5/E-0192",
    },
    PopupCallSite {
        domain: PopupDomain::InGameEsc,
        case: Some(0x08),
        window_type: 0x100,
        condition: "SaveGamePanel 断线路（FUN_6f30eda0+FUN_6f30f960 注销后）",
        source: "E-0192 事实④",
    },
    PopupCallSite {
        domain: PopupDomain::InGameEsc,
        case: None,
        window_type: 0x400,
        condition: "MainPanel +0x168 态6 终局+提示支（域查壳 FUN_6f0b2470→SetText）",
        source: "E-0167 A2/E-0192",
    },
];

/// 窗型不可辨提及行（取证定点清单）。
///
/// 2026-11-16 P1 页面纵向班补登四行（LMJoin/LMCreate 失败面）：
/// E-0125 的 Create/Load/退场族行与 E-0123 的 LMCreate case6 行都只记「弹窗+
/// 注销/装载准备」，**窗型实参未在摘要**——按本表口径逐条登记，不并入
/// [`REQUEST_SITES`]（不猜窗型）。
pub const SHAPE_ONLY_SITES: [ShapeOnlySite; 7] = [
    ShapeOnlySite {
        domain: PopupDomain::Screen(7),
        case: Some(0x0f),
        handler_va: 0, // = TWIN_POPUP_UNREGISTER.0（孪生对值由 cases 表单一源承载）
        note: "Campaign case0xf 弹窗+注销+注册（647B；CustomCampaign case4 孪生）",
        source: "E-0123 事实③",
    },
    ShapeOnlySite {
        domain: PopupDomain::Screen(8),
        case: Some(0x00),
        handler_va: 0x6f2c_d240,
        note: "LMJoin Create 路弹窗（装载准备 FUN_6f2e4350+FUN_6f29e8f0 回退族）",
        source: "E-0125（cases::LM_JOIN_CASES 行 0x00 同址）",
    },
    ShapeOnlySite {
        domain: PopupDomain::Screen(8),
        case: Some(0x01),
        handler_va: 0x6f2d_8570,
        note: "LMJoin Load 路弹窗（装载准备 FUN_6f2e4350）",
        source: "E-0125（cases::LM_JOIN_CASES 行 0x01 同址）",
    },
    ShapeOnlySite {
        domain: PopupDomain::Screen(8),
        case: Some(0x06),
        handler_va: 0x6f2d_4db0,
        note: "LMJoin 退场族弹窗（注销链 FUN_6f30fa20/30ecd0+FUN_6f7c0e00）",
        source: "E-0125（cases::LM_JOIN_CASES 行 0x06 同址）",
    },
    ShapeOnlySite {
        domain: PopupDomain::Screen(9),
        case: Some(0x04),
        handler_va: 0x6f2e_6440,
        note: "LMCreate case4 弹窗（219B 体；窗型未在摘要）",
        source: "E-0123 事实⑤",
    },
    ShapeOnlySite {
        domain: PopupDomain::Screen(9),
        case: Some(0x06),
        handler_va: 0x6f2d_4040,
        note: "LMCreate case6 弹窗+注销（525B；Cancel 弹窗族，窗型未在摘要）",
        source: "E-0123（cases::LM_CREATE_CASES 行 0x06 同址）",
    },
    ShapeOnlySite {
        domain: PopupDomain::Screen(15),
        case: None,
        handler_va: 0,
        note: "BNet 主屏〔弹窗〕族多行（E-0118 仅大小/标签，窗型未注记）",
        source: "E-0118 事实③",
    },
];

// ─────────────────────────
// 响应处理器形状（E-0126 事实⑦ 孪生对 + MainMenu kind 分流族）
// ─────────────────────────

/// 一条响应分支（判别值原文 + 动作形状；不猜执行）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResponseBranch {
    /// `param+0x14`（kind）判别值原文（"==1"/"==5"/"0/5"/"其他" 等）。
    pub kind: &'static str,
    /// 分支动作形状（按证据行原文口径）。
    pub action: &'static str,
}

/// 一个弹窗响应处理器（注销对 + kind 三分支族）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PopupResponseSite {
    /// 处理器体 VA（孪生对取首；对值见 `twin_pair`）。
    pub handler_va: u32,
    /// 孪生对第二体 VA（无孪生=None）。
    pub twin_pair: Option<u32>,
    /// 承载位（屏, case）。
    pub sites: &'static [(u8, u32)],
    pub branches: &'static [ResponseBranch],
    pub source: &'static str,
}

/// 弹窗响应处理器登记表（E-0126 事实⑦ 两孪生对 + MainMenu 三 kind 分流）。
pub const RESPONSE_SITES: [PopupResponseSite; 5] = [
    // VR case4 ≡ LS case3（弹窗确认路孪生；token 集全等）
    PopupResponseSite {
        handler_va: 0x6f2c_c180,
        twin_pair: Some(0x6f2c_b820),
        sites: &[(13, 0x04), (14, 0x03)],
        branches: &[
            ResponseBranch {
                kind: "==1",
                action: "this[3]==0x200→CSaveGame 构造+FUN_6f22fb40+FUN_6f283320(0x200 联机形)；\
                         其他→弹窗 0x20+FUN_6f283320(9 参形)",
            },
            ResponseBranch {
                kind: "==5",
                action: "弹窗 0x100",
            },
            ResponseBranch {
                kind: "其他",
                action: "弹窗+FUN_6f29e8f0+FUN_6f30d6f0+FUN_6f7c0e00(3)",
            },
        ],
        source: "E-0126 事实⑦",
    },
    // VR case5 ≡ LS case4（弹窗路孪生）
    PopupResponseSite {
        handler_va: 0x6f2d_3e60,
        twin_pair: Some(0x6f2d_3b90),
        sites: &[(13, 0x05), (14, 0x04)],
        branches: &[
            ResponseBranch {
                kind: "0/5",
                action: "弹窗 0x100",
            },
            ResponseBranch {
                kind: "==1",
                action: "FUN_6f30eda0+FUN_6f30f960 注销（无弹窗）",
            },
            ResponseBranch {
                kind: "其他",
                action: "弹窗+FUN_6f7c0e00(3)",
            },
        ],
        source: "E-0126 事实⑦",
    },
    // MainMenu case0x14（档案面；Partial——kind 其余值未逐句）
    PopupResponseSite {
        handler_va: 0x6f2c_bb40,
        twin_pair: None,
        sites: &[(2, 0x14)],
        branches: &[
            ResponseBranch {
                kind: "==1 且 this+0xc==0x200",
                action: "档案面调用（窗型镜像 this+0xc 形状锚）",
            },
            ResponseBranch {
                kind: "其余值",
                action: "未逐句（E-0121 Partial 沿留）",
            },
        ],
        source: "E-0121 A 节",
    },
    // MainMenu case0x15
    PopupResponseSite {
        handler_va: 0x6f2d_3c80,
        twin_pair: None,
        sites: &[(2, 0x15)],
        branches: &[
            ResponseBranch {
                kind: "==1",
                action: "注册（无弹窗）",
            },
            ResponseBranch {
                kind: "0/5/其他",
                action: "弹窗 0x100+FUN_6f29e8f0",
            },
        ],
        source: "E-0121 A 节",
    },
    // MainMenu case0x1c
    PopupResponseSite {
        handler_va: 0x6f2c_c960,
        twin_pair: None,
        sites: &[(2, 0x1c)],
        branches: &[
            ResponseBranch {
                kind: "==1",
                action: "延迟切屏 +0x250=8 LocalMultiplayerJoin（无弹窗）",
            },
            ResponseBranch {
                kind: "其他",
                action: "弹窗 0x200",
            },
        ],
        source: "E-0121 A 节",
    },
];

/// 按屏查弹窗调用点（glue 屏域；对局内域不返回）。
pub fn requests_for_screen(screen: u8) -> impl Iterator<Item = &'static PopupCallSite> {
    REQUEST_SITES
        .iter()
        .filter(move |s| s.domain == PopupDomain::Screen(screen))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 入口 VA 与 skirmish_play 表同址（跨模块单一源互证）。
    #[test]
    fn popup_entry_va_cross_module() {
        assert_eq!(
            FN_POPUP_ENTRY,
            crate::glue::cases::skirmish_play::FN_PLAY_POPUP
        );
    }

    /// 窗型值域闭合：登记表实参 ⊆ 观测族。
    #[test]
    fn window_types_in_family() {
        for s in REQUEST_SITES.iter() {
            assert!(
                WINDOW_FAMILY.contains(&s.window_type),
                "登记窗型 {:#x} 不在观测族",
                s.window_type
            );
        }
    }

    /// 调用点域有效性：glue 屏域的屏枚举在支持域内。
    #[test]
    fn screen_domains_valid() {
        let mut domains = REQUEST_SITES
            .iter()
            .map(|s| s.domain)
            .chain(SHAPE_ONLY_SITES.iter().map(|s| s.domain));
        for d in domains.by_ref() {
            if let PopupDomain::Screen(i) = d {
                assert!(
                    crate::glue::screenmgr::SUPPORTED_SCREENS.contains(&i),
                    "屏 {i} 不在支持域"
                );
            }
        }
    }

    /// 响应孪生对值与 cases 表常量同址（跨模块单一源互证）。
    #[test]
    fn response_twins_cross_module() {
        use crate::glue::cases::{TWIN_POPUP_CONFIRM_VR_LS, TWIN_POPUP_RESULT_VR_LS};
        let confirm = RESPONSE_SITES
            .iter()
            .find(|s| s.sites.contains(&(13, 0x04)))
            .expect("VR4 响应行在场");
        assert_eq!(
            (confirm.handler_va, confirm.twin_pair),
            (TWIN_POPUP_CONFIRM_VR_LS.0, Some(TWIN_POPUP_CONFIRM_VR_LS.1))
        );
        let result = RESPONSE_SITES
            .iter()
            .find(|s| s.sites.contains(&(13, 0x05)))
            .expect("VR5 响应行在场");
        assert_eq!(
            (result.handler_va, result.twin_pair),
            (TWIN_POPUP_RESULT_VR_LS.0, Some(TWIN_POPUP_RESULT_VR_LS.1))
        );
    }

    /// 请求解析：窗型可辨行/不可辨行/无行三态（本班执行面入口）。
    #[test]
    fn outcome_at_three_states() {
        assert_eq!(outcome_at(2, Some(0x05)), Some(PopupOutcome::Window(0x200)));
        assert_eq!(outcome_at(2, Some(0x15)), Some(PopupOutcome::Window(0x100)));
        // 非 case 通道行（Loading 槽55 体 / Options 槽11 渲染覆写）。
        assert_eq!(outcome_at(1, None), Some(PopupOutcome::Window(0x80)));
        assert_eq!(outcome_at(3, None), Some(PopupOutcome::Window(0x200)));
        // 窗型不可辨行（本班补登的 LM 两屏）。
        assert_eq!(outcome_at(8, Some(0x00)), Some(PopupOutcome::ShapeOnly));
        assert_eq!(outcome_at(8, Some(0x06)), Some(PopupOutcome::ShapeOnly));
        assert_eq!(outcome_at(9, Some(0x06)), Some(PopupOutcome::ShapeOnly));
        // 无弹窗行。
        assert_eq!(outcome_at(2, Some(0x00)), None);
        assert_eq!(outcome_at(1, Some(0x00)), None);
        // 对局内 ESC 域不出现在屏域解析（域隔离）。
        assert_eq!(outcome_at(4, Some(0x01)), None);
    }

    /// 不可辨行与 cases 表 handler 同址（跨表单一源）。
    #[test]
    fn shape_only_handlers_match_cases() {
        use crate::glue::cases::{lm_create_case, lm_join_case};
        for site in SHAPE_ONLY_SITES.iter() {
            if let PopupDomain::Screen(8) = site.domain {
                let code = site.case.expect("LMJoin 行均带 case");
                assert_eq!(
                    lm_join_case(code).map(|c| c.handler_va),
                    Some(site.handler_va),
                    "屏 8 case {code:#x} 弹窗行 handler 与 cases 表同址"
                );
            }
            if let PopupDomain::Screen(9) = site.domain {
                let code = site.case.expect("LMCreate 行均带 case");
                assert_eq!(
                    lm_create_case(code).map(|c| c.handler_va),
                    Some(site.handler_va),
                    "屏 9 case {code:#x} 弹窗行 handler 与 cases 表同址"
                );
            }
        }
    }
}
