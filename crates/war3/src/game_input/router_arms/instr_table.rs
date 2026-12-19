//! c8/c9 臂逐体指令表转录层（E-0244 勘误节 L200 后半句「§S3/S4 逐体指令表
//! 未逐句落产品面」消费·menu 台账 R519·MENU-S34TRANS-W 窗；纯核转录零伪造
//! 调用零手推——站址/指令形/槽/参形逐行走摘要断言行）。
//!
//! # 证据链（全部在库）
//!
//! - 面锚＝`docs/evidence/e0244.md` 勘误节 L200 后半句＋menu 台账 R518 消费
//!   注记沿留①（转录面域窗点名兑现）。
//! - 静态锚＝`evidence/summaries/e0244b-menu-ev3-static.txt`（sha256
//!   `7faec8db…056706`·blob 真身）§S3（c9 体 FUN_6f09bcc0 七站：双链＋清站
//!   ＋事件门）／§S4（c8 体 FUN_6f09bb60 五站：守卫＋接管激活支＋尾部同链）
//!   逐站断言；体界与整函数 sha256＝§S1（登记面＝
//!   `tests/menu_misc_ev3_consume1.rs`，本层不复制钉值）。
//! - 位形验收＝emu §E2/§E3（R518 [`super::bitform`] 已落）——本层站级转录
//!   与位形层/交叉面 join 由 `tests/menu_misc_ev3_consume3.rs` 断言。
//!
//! # 转录口径
//!
//! - 站＝摘要断言行逐行：站址＋转录形（摘要原文形）＋派发事实（槽偏移/
//!   栈参）＋链求解形；指令文本不超出摘要钉到的细节（§S3/S4 未逐条钉字节，
//!   字节级归 §S1 整函数 sha256 登记面）。
//! - **指令级站序≠派发级序**：c9 体链2 求解站（0x6f09bd06）在清站
//!   （0x6f09bd16）之前、其派发站（sec98 0x6f09bd20）在清站之后——可观测
//!   派发序 sec94→清站→sec98（emu §E3 sec_CAT/sec_0AT got 序）不变；
//!   [`super::bitform::c9_dispatch`] 已按可观测序承载。
//! - 事件域偏移 `[+0x14]`/`[+0x18]` 与 HUD 面
//!   `game_hud::frame_slot14::{EVT_MASK_OFF,EVT_MASK2_OFF}` 同址异名域
//!   （E-0333 HUD 语义名 vs E-0244/E-0335 输入路由语义名）——跨面 join 在
//!   套件层断言，本模块不跨域引 HUD 常量。

use super::bitform::DispatchArg;

// ─────────────────────────
// 体锚（§S1 体界；sha256 登记面＝consume1 套件）
// ─────────────────────────

/// c8 体（FUN_6f09bb60＝[`super::helpers::FN_C8_GUARD`]；§S1 len=99）。
pub const C8_BODY: u32 = super::helpers::FN_C8_GUARD;
/// c8 体长（§S1：0x6f09bb60 len=99）。
pub const C8_BODY_LEN: u32 = 99;
/// c9 体（FUN_6f09bcc0＝[`super::helpers::FN_C9_PRESS`]＝跳表第五臂；
/// §S1 len=118）。
pub const C9_BODY: u32 = super::helpers::FN_C9_PRESS;
/// c9 体长（§S1：0x6f09bcc0 len=118）。
pub const C9_BODY_LEN: u32 = 118;

/// 事件钮掩码域 `[事件+0x14]`（§S4.guard）。
pub const EVT_BITS_OFF: u32 = 0x14;
/// 事件新按下域 `[事件+0x18]`（§S3.gate／§S4.act_gate）。
pub const EVT_NEW_BITS_OFF: u32 = 0x18;

// ─────────────────────────
// 派发事实
// ─────────────────────────

/// 派发目标来源（站级——链胜者站/固定全局站两形）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DispatchTarget {
    /// 主链（三级链）胜者——捕获＞活动控件＞接管者。
    WinnerChain1,
    /// 链2 胜者——捕获 else 接管者（无 90 项）。
    WinnerChain2,
    /// 固定 [0x6fbb9d90] 活动控件本体（c9 副派1；零栈参 ecx=this）。
    FixedActive,
    /// 固定 [0x6fbb9d8c] 接管者（c8 激活站；push 1）。
    FixedTakeover,
}

/// 链求解形（§S3.chain1/chain2、§S4.chain）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChainForm {
    /// `80(test/jne 直取)→默认 8c＋cmovne 90`（90 先取入 edx 变体）——
    /// 生效序捕获＞活动控件＞接管者（§S3.chain1／§S4.chain 与四 helper
    /// 同构；勘误节 CHAIN_CORE 20 字节三体同位）。
    ThreeLevel,
    /// `80(test)→默认 8c＋cmovne 80`——无 90 项（§S3.chain2「80 else 8c
    /// 两序」；§E3 sec_0AT「90 只在主链生效」位形实证——清站后链2 也不查
    /// 90）。
    CaptureElseTakeover,
}

/// vt 派发事实（虚派发站：`call [eax+off]`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DispatchFacts {
    /// 派发目标来源。
    pub target: DispatchTarget,
    /// vt 槽偏移（slot7=0x1c／slot14=0x38／slot15=0x3c／slot37=0x94／
    /// slot38=0x98——槽域 E-0101③ 同址口径）。
    pub vt_off: u32,
    /// 栈参形（[`DispatchArg`] 单源）。
    pub arg: DispatchArg,
}

/// 一条指令表行（§S3/§S4 断言行逐行转录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Station {
    /// 站 VA（摘要断言行站址）。
    pub site: u32,
    /// 摘要断言行锚（`S3.chain1` 等——套件按此机械对表）。
    pub anchor: &'static str,
    /// 站转录（摘要断言行站址后段原文形——不手推不扩写）。
    pub desc: &'static str,
    /// 链求解形（链站才有）。
    pub chain: Option<ChainForm>,
    /// 派发事实（虚派发站才有）。
    pub dispatch: Option<DispatchFacts>,
}

/// c9 体指令表（§S3 七站；站序＝指令级地址升序＝体序）。
pub const C9_STATIONS: [Station; 7] = [
    Station {
        site: 0x6f09_bcc3,
        anchor: "S3.chain1",
        desc: "链1＝80(test/jne 直取)→默认 8c＋cmovne 90（90 先取入 edx 变体）",
        chain: Some(ChainForm::ThreeLevel),
        dispatch: None,
    },
    Station {
        site: 0x6f09_bce6,
        anchor: "S3.primary",
        desc: "主派＝mov eax,[ecx];push esi;call [eax+0x3c]（slot15）",
        chain: None,
        dispatch: Some(DispatchFacts {
            target: DispatchTarget::WinnerChain1,
            vt_off: 0x3c,
            arg: DispatchArg::EventPtr,
        }),
    },
    Station {
        site: 0x6f09_bcf6,
        anchor: "S3.gate",
        desc: "副派门＝cmp [esi+0x18],0; jne 尾（[事件+0x18]==0 才走副派）",
        chain: None,
        dispatch: None,
    },
    Station {
        site: 0x6f09_bcfc,
        anchor: "S3.sec94",
        desc: "副派1＝mov eax,[edx](=9d90 活控件);mov ecx,edx;call [eax+0x94]（零栈参·ecx=this）",
        chain: None,
        dispatch: Some(DispatchFacts {
            target: DispatchTarget::FixedActive,
            vt_off: 0x94,
            arg: DispatchArg::None,
        }),
    },
    Station {
        site: 0x6f09_bd06,
        anchor: "S3.chain2",
        desc: "链2＝80(test)→默认 8c＋cmovne 80——无 90 项（80 else 8c 两序）",
        chain: Some(ChainForm::CaptureElseTakeover),
        dispatch: None,
    },
    Station {
        site: 0x6f09_bd16,
        anchor: "S3.clear",
        desc: "mov dword [0x6fbb9d90],0（清活控件站，副派路径恒执行）",
        chain: None,
        dispatch: None,
    },
    Station {
        site: 0x6f09_bd20,
        anchor: "S3.sec98",
        desc: "副派2＝test ecx,ecx;je;mov eax,[ecx];call [eax+0x98]（零栈参；胜者=链2 值＝80 else 8c）",
        chain: None,
        dispatch: Some(DispatchFacts {
            target: DispatchTarget::WinnerChain2,
            vt_off: 0x98,
            arg: DispatchArg::None,
        }),
    },
];

/// c8 体指令表（§S4 五站；站序＝指令级地址升序＝体序）。
pub const C8_STATIONS: [Station; 5] = [
    Station {
        site: 0x6f09_bb67,
        anchor: "S4.guard",
        desc: "守卫＝mov eax,[esi+0x14];mov ecx,[esi+0x18];not eax;test ecx,eax;jne 尾——派发条件＝[+0x18] & ~[+0x14]==0（新按⊆已按；越出新按即离场不派）",
        chain: None,
        dispatch: None,
    },
    Station {
        site: 0x6f09_bb73,
        anchor: "S4.act_gate",
        desc: "激活门＝[9d90]==0 ∧ [esi+0x18]≠0 ∧ [9d8c]≠0 三连门",
        chain: None,
        dispatch: None,
    },
    Station {
        site: 0x6f09_bb8a,
        anchor: "S4.act_call",
        desc: "激活站＝mov eax,[edx];mov ecx,edx;push 1;call [eax+0x1c]（接管者槽7(1)）",
        chain: None,
        dispatch: Some(DispatchFacts {
            target: DispatchTarget::FixedTakeover,
            vt_off: 0x1c,
            arg: DispatchArg::Const1,
        }),
    },
    Station {
        site: 0x6f09_bb93,
        anchor: "S4.reload",
        desc: "mov eax,[0x6fbb9d90]（激活后重取活控件）",
        chain: None,
        dispatch: None,
    },
    Station {
        site: 0x6f09_bb98,
        anchor: "S4.chain",
        desc: "尾链＝edx=8c→ecx=80(test/jne 直取)→否则 8c 默认＋cmovne 90 覆盖→全零 je→mov eax,[ecx];push esi;call [eax+0x38]（slot14）——与四 helper 同构",
        chain: Some(ChainForm::ThreeLevel),
        dispatch: Some(DispatchFacts {
            target: DispatchTarget::WinnerChain1,
            vt_off: 0x38,
            arg: DispatchArg::EventPtr,
        }),
    },
];

/// §S4.guard 派发条件转录（`[+0x18] & ~[+0x14]==0`＝新按⊆已按——越出新按
/// 即离场不派）。文本层 [`super::route_mouse`] 内联同式；HUD 面
/// `game_hud::frame_slot14::mask_gate_open` 同公式异名域（join 由套件断言）。
pub fn guard_open(bits: u32, new_bits: u32) -> bool {
    new_bits & !bits == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 表完整性：站序地址升序、全站落体界、锚/链/派发形分布与 §S3/§S4
    /// 断言行一致（站→摘要逐行机械对表归 consume3 套件）。
    #[test]
    fn table_integrity() {
        for (body, len, table, name) in [
            (C8_BODY, C8_BODY_LEN, &C8_STATIONS[..], "c8"),
            (C9_BODY, C9_BODY_LEN, &C9_STATIONS[..], "c9"),
        ] {
            let mut prev = body;
            for st in table {
                assert!(
                    st.site >= prev,
                    "{name} 站 {:#x} 不升序（前 {prev:#x}）",
                    st.site
                );
                assert!(
                    st.site >= body && st.site < body + len,
                    "{name} 站 {:#x} 出体界 [{body:#x},{:#x})",
                    st.site,
                    body + len
                );
                assert!(
                    st.anchor
                        .starts_with(if name == "c8" { "S4." } else { "S3." }),
                    "{name} 锚前缀错：{}",
                    st.anchor
                );
                prev = st.site;
            }
        }
        // 站形分布：c9＝双链（ThreeLevel/CaptureElseTakeover）＋三派发
        // （primary/sec94/sec98）；c8＝单链（ThreeLevel）＋两派发
        // （act_call/chain）。
        let c9_chains: Vec<_> = C9_STATIONS.iter().filter_map(|s| s.chain).collect();
        assert_eq!(
            c9_chains,
            [ChainForm::ThreeLevel, ChainForm::CaptureElseTakeover],
            "c9 链形序（chain1 三级／chain2 无 90 项）"
        );
        let c9_dispatches: Vec<_> = C9_STATIONS
            .iter()
            .filter_map(|s| s.dispatch)
            .map(|d| (d.target, d.vt_off, d.arg))
            .collect();
        assert_eq!(
            c9_dispatches,
            [
                (DispatchTarget::WinnerChain1, 0x3c, DispatchArg::EventPtr),
                (DispatchTarget::FixedActive, 0x94, DispatchArg::None),
                (DispatchTarget::WinnerChain2, 0x98, DispatchArg::None),
            ],
            "c9 三派发（主链 slot15／副派1 槽37 零栈参／副派2 槽38 零栈参）"
        );
        let c8_dispatches: Vec<_> = C8_STATIONS
            .iter()
            .filter_map(|s| s.dispatch)
            .map(|d| (d.target, d.vt_off, d.arg))
            .collect();
        assert_eq!(
            c8_dispatches,
            [
                (DispatchTarget::FixedTakeover, 0x1c, DispatchArg::Const1),
                (DispatchTarget::WinnerChain1, 0x38, DispatchArg::EventPtr),
            ],
            "c8 两派发（激活站接管者槽7 push 1 先于主链 slot14）"
        );
        // 守卫公式抽值（全网格套件级对拍）。
        assert!(guard_open(0b01, 0b01));
        assert!(guard_open(0b11, 0b01));
        assert!(!guard_open(0b01, 0b10), "越出新按即离场");
        assert!(guard_open(0, 0));
    }
}
