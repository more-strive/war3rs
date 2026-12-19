//! c8/c9 臂位形层（E-0244 勘误节 L200「已取证未消费」位形对拍消费·menu 台账
//! R518·MENU-REPLAYPANEL-W2 续棒窗；纯核模型零伪造调用）。
//!
//! # 证据链（全部在库）
//!
//! - 面锚＝`docs/evidence/e0244.md` 勘误节 L200「c8 体激活支与 c9 体副派链的
//!   执行台向量（emu §E2/§E3）＝`game_input/router_arms.rs` 面……逐位形对拍
//!   归对局线窗」。
//! - 静态锚＝`evidence/summaries/e0244b-menu-ev3-static.txt`（sha256
//!   `7faec8db…056706`）§S3（c9 体 FUN_6f09bcc0 双链＋清站＋事件门）／§S4
//!   （c8 体 FUN_6f09bb60 守卫＋接管激活支＋尾部同链）逐站断言。
//! - 验收向量＝`evidence/summaries/e0244b-menu-ev3-emu.txt`（sha256
//!   `a3f75d19…6e6dba`）§E2（c8 九组合＋bits0 两形）／§E3（c9 bits=1 九行
//!   ＋sec_* 位形＋allzero）30/30 双跑同哈希。
//!
//! # 位形事实（文本层 MouseDispatch::GuardArm/PressArm 之上新增三件）
//!
//! 1. **c8 激活支＝有序两派发**（§E2 C0T/00T 双派发行）：激活站（接管者对象
//!    `vt+0x1c`·push 1·§S4.act_call `0x6f09bb8a`）**先于**主链站（胜者
//!    `vt+0x38`·push 事件指针·§S4.chain `0x6f09bb98`）。文本层
//!    `GuardArm::takeover_activated: bool` 只承载「命中」不承载序与靶。
//! 2. **c9 副派链＝三步＋清站副作用**（§S3.sec94/sec98＋§E3 sec_*）：
//!    副派1＝`[9d90] vt+0x94`（零栈参·ecx=this）→ 清站
//!    `mov dword [0x6fbb9d90],0`（§S3.clear `0x6f09bd16`·副派路径恒执行·
//!    与副派2 缺席无关）→ 副派2＝链2 胜者 `vt+0x98`（零栈参）。
//!    **链2＝捕获 else 接管者——无 90 项**（§S3.chain2 `0x6f09bd06`
//!    「80 else 8c 两序」；§E3 sec_0AT「90 只在主链生效」位形实证——
//!    清站后链2 也不查 90）。
//! 3. **副派门向量**（§S3.gate `0x6f09bcf6`＋§E3）：副派整段（含清站）触发
//!    ＝`[事件+0x18]==0 ∧ [9d90]≠0`；`[事件+0x18]≠0` → 副派整段跳过（§E3
//!    bits=1 九行）；`[9d90]==0` → 副派整段不执行（§E3 sec_C0T——文本层
//!    `PressArm::secondary` 只承载 [事件+0x18]==0 门，此处补 9d90 维）。
//!
//! # 边界（未证不实现）
//!
//! - **S4.reload（`0x6f09bb93`）**：c8 激活站后重取 `[9d90]` 再走尾链——
//!   激活被调方可写 [9d90]（激活语义），运行期重读归调用方承载；本纯模型按
//!   快照形（emu 台架桩不写全局·§E2 全网格在该形下成立）。
//! - 主链胜者序＝捕获＞活动控件＞接管者（§S4.chain「与四 helper 同构」）——
//!   复用 [`super::resolve_target`] 单源；位形层不复制序。

use super::{InputEventSnapshot, InputTargets};

/// 派发对象来源全局（Capture=0x6fbb9d80／Active=0x6fbb9d90／
/// Takeover=0x6fbb9d8c）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DispatchSource {
    /// 捕获 [0x6fbb9d80]。
    Capture,
    /// 活动控件 [0x6fbb9d90]。
    Active,
    /// 接管者 [0x6fbb9d8c]。
    Takeover,
}

/// 派发栈参形（§S4.act_call `push 1`／c8 尾链与 c9 主链 `push esi`＝事件
/// 指针／c9 副派两站零栈参）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DispatchArg {
    /// 零栈参（ecx=this）。
    None,
    /// 事件指针（push esi）。
    EventPtr,
    /// 常量 1（push 1）。
    Const1,
}

/// 有序派发步（来源全局＋对象＋vtable 槽偏移＋栈参）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DispatchStep {
    pub source: DispatchSource,
    pub target: u32,
    pub vtable_offset: u32,
    pub arg: DispatchArg,
}

/// 主链胜者（捕获＞活动控件＞接管者——[`super::resolve_target`] 同序的
/// 来源标注形；测试断言两者靶恒等）。
fn winner(t: &InputTargets) -> Option<(DispatchSource, u32)> {
    if let Some(c) = t.capture {
        return Some((DispatchSource::Capture, c));
    }
    if let Some(a) = t.active {
        return Some((DispatchSource::Active, a));
    }
    t.takeover.map(|x| (DispatchSource::Takeover, x))
}

/// c8 激活支门（§S4.act_gate `0x6f09bb73` 三连门）＝`[9d90]==0 ∧
/// [事件+0x18]≠0 ∧ [9d8c]≠0`。
pub fn c8_activation_gate(ev: &InputEventSnapshot, targets: &InputTargets) -> bool {
    targets.active.is_none() && ev.new_bits() != 0 && targets.takeover.is_some()
}

/// c8 位形派发序（§E2）：激活支（接管者 `vt+0x1c`·push 1·门过才发）→
/// 主链（胜者 `vt+0x38`·push 事件指针）。三级全空＝空序（§E2 000 行
/// 「零派发」）。守卫 `(e+0x18 & ~e+0x14)==0` 与总门不在此层（文本层
/// [`super::route_mouse`] 分类承载）。
pub fn c8_dispatch_steps(ev: &InputEventSnapshot, targets: &InputTargets) -> Vec<DispatchStep> {
    let mut out = Vec::new();
    if c8_activation_gate(ev, targets) {
        if let Some(x) = targets.takeover {
            out.push(DispatchStep {
                source: DispatchSource::Takeover,
                target: x,
                vtable_offset: 0x1c,
                arg: DispatchArg::Const1,
            });
        }
    }
    if let Some((src, t)) = winner(targets) {
        out.push(DispatchStep {
            source: src,
            target: t,
            vtable_offset: 0x38,
            arg: DispatchArg::EventPtr,
        });
    }
    out
}

/// c9 位形结果（§E3）：主派＋副派链三步＋清站副作用。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct C9Dispatch {
    /// 主派＝链1 胜者 `vt+0x3c`（push 事件指针·§S3.primary `0x6f09bce6`）。
    pub main: Option<DispatchStep>,
    /// 副派1＝`[9d90] vt+0x94`（零栈参·ecx=this·§S3.sec94 `0x6f09bcfc`）。
    pub secondary1: Option<DispatchStep>,
    /// 清站副作用＝`mov dword [0x6fbb9d90],0`（§S3.clear `0x6f09bd16`·
    /// 副派路径恒执行——副派2 缺席（§E3 sec_0A0）仍清）。
    pub clear_active_station: bool,
    /// 副派2＝链2 胜者 `vt+0x98`（零栈参·§S3.sec98 `0x6f09bd20`·链2 空
    /// ＝缺席不派）。
    pub secondary2: Option<DispatchStep>,
}

/// c9 位形（§E3＋§S3）：主派恒解（全空＝无派发）；副派整段＝
/// `[事件+0x18]==0 ∧ [9d90]≠0` 才走（§E3 bits=1 九行「副派整段跳过（含
/// 清站）」＋sec_C0T「A==0 →副派整段（含清站）不执行」）；副派2＝链2
/// 胜者非零才派。
pub fn c9_dispatch(ev: &InputEventSnapshot, targets: &InputTargets) -> C9Dispatch {
    let main = winner(targets).map(|(src, t)| DispatchStep {
        source: src,
        target: t,
        vtable_offset: 0x3c,
        arg: DispatchArg::EventPtr,
    });
    let mut d = C9Dispatch {
        main,
        secondary1: None,
        clear_active_station: false,
        secondary2: None,
    };
    if ev.new_bits() != 0 {
        return d;
    }
    let Some(a) = targets.active else {
        return d;
    };
    d.secondary1 = Some(DispatchStep {
        source: DispatchSource::Active,
        target: a,
        vtable_offset: 0x94,
        arg: DispatchArg::None,
    });
    d.clear_active_station = true;
    // 链2＝80 else 8c（§S3.chain2 无 90 项——90 只在主链生效）。
    let chain2 = if let Some(c) = targets.capture {
        Some((DispatchSource::Capture, c))
    } else {
        targets.takeover.map(|x| (DispatchSource::Takeover, x))
    };
    if let Some((src, t)) = chain2 {
        d.secondary2 = Some(DispatchStep {
            source: src,
            target: t,
            vtable_offset: 0x98,
            arg: DispatchArg::None,
        });
    }
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 台架对象夹具（emu 三对象三值互异即可——模型按来源全局标注·值域无关）。
    const CAP: u32 = 0x1000_0330;
    const ACT: u32 = 0x1000_0550;
    const TAKE: u32 = 0x1000_0440;

    fn ev_c8(new_bits: u32) -> InputEventSnapshot {
        let mut body = [0u32; 12];
        body[1] = super::super::mouse_codes::C8_GUARD;
        body[5] = new_bits;
        InputEventSnapshot { body }
    }

    fn ev_c9(new_bits: u32) -> InputEventSnapshot {
        let mut body = [0u32; 12];
        body[1] = super::super::mouse_codes::C9_PRESS;
        body[5] = new_bits;
        InputEventSnapshot { body }
    }

    fn targets(c: Option<u32>, a: Option<u32>, t: Option<u32>) -> InputTargets {
        InputTargets {
            capture: c,
            active: a,
            takeover: t,
        }
    }

    /// §E2 c8 九组合全表（CAT/CA0/C0T/C00/0AT/0A0/00T/000——激活站先于
    /// 主链站·C0T/00T 双派发）。
    #[test]
    fn e2_c8_nine_combination_grid() {
        let rows: [(bool, bool, bool, Vec<DispatchStep>); 8] = [
            // CAT → CAP vt+56(n=1)
            (
                true,
                true,
                true,
                vec![DispatchStep {
                    source: DispatchSource::Capture,
                    target: CAP,
                    vtable_offset: 0x38,
                    arg: DispatchArg::EventPtr,
                }],
            ),
            // CA0 → CAP vt+56(n=1)
            (
                true,
                true,
                false,
                vec![DispatchStep {
                    source: DispatchSource::Capture,
                    target: CAP,
                    vtable_offset: 0x38,
                    arg: DispatchArg::EventPtr,
                }],
            ),
            // C0T → TAKE vt+28(n=1)；CAP vt+56(n=1)（激活站先于主链）
            (
                true,
                false,
                true,
                vec![
                    DispatchStep {
                        source: DispatchSource::Takeover,
                        target: TAKE,
                        vtable_offset: 0x1c,
                        arg: DispatchArg::Const1,
                    },
                    DispatchStep {
                        source: DispatchSource::Capture,
                        target: CAP,
                        vtable_offset: 0x38,
                        arg: DispatchArg::EventPtr,
                    },
                ],
            ),
            // C00 → CAP vt+56(n=1)
            (
                true,
                false,
                false,
                vec![DispatchStep {
                    source: DispatchSource::Capture,
                    target: CAP,
                    vtable_offset: 0x38,
                    arg: DispatchArg::EventPtr,
                }],
            ),
            // 0AT → ACT vt+56(n=1)
            (
                false,
                true,
                true,
                vec![DispatchStep {
                    source: DispatchSource::Active,
                    target: ACT,
                    vtable_offset: 0x38,
                    arg: DispatchArg::EventPtr,
                }],
            ),
            // 0A0 → ACT vt+56(n=1)
            (
                false,
                true,
                false,
                vec![DispatchStep {
                    source: DispatchSource::Active,
                    target: ACT,
                    vtable_offset: 0x38,
                    arg: DispatchArg::EventPtr,
                }],
            ),
            // 00T → TAKE vt+28(n=1)；TAKE vt+56(n=1)
            (
                false,
                false,
                true,
                vec![
                    DispatchStep {
                        source: DispatchSource::Takeover,
                        target: TAKE,
                        vtable_offset: 0x1c,
                        arg: DispatchArg::Const1,
                    },
                    DispatchStep {
                        source: DispatchSource::Takeover,
                        target: TAKE,
                        vtable_offset: 0x38,
                        arg: DispatchArg::EventPtr,
                    },
                ],
            ),
            // 000 → 零派发
            (false, false, false, vec![]),
        ];
        for (i, (c, a, t, want)) in rows.iter().enumerate() {
            let tg = targets(c.then_some(CAP), a.then_some(ACT), t.then_some(TAKE));
            let got = c8_dispatch_steps(&ev_c8(1), &tg);
            assert_eq!(got, *want, "§E2 行 {i}（C={c} A={a} T={t}）");
        }
    }

    /// §E2 bits0/bits0_cap：[事件+0x18]==0 →无激活支直派主链；A≠0 短路边
    /// ＋捕获直取。
    #[test]
    fn e2_c8_bits0_rows() {
        // bits0：00T 读数＋new_bits=0 →无 vt+0x1c，主链 TAKE vt+0x38。
        let tg = targets(None, None, Some(TAKE));
        let got = c8_dispatch_steps(&ev_c8(0), &tg);
        assert_eq!(
            got,
            vec![DispatchStep {
                source: DispatchSource::Takeover,
                target: TAKE,
                vtable_offset: 0x38,
                arg: DispatchArg::EventPtr,
            }],
            "§E2 bits0：激活支不触发直派接管者 vt+0x38"
        );
        // bits0_cap：A≠0 时即使 C=0 也无激活支（A 非零短路边）；主链胜者
        // ＝捕获直取（C set）或活动控件（C=0）。
        for (c, want_src, want_t) in [
            (Some(CAP), DispatchSource::Capture, CAP),
            (None, DispatchSource::Active, ACT),
        ] {
            let tg = targets(c, Some(ACT), Some(TAKE));
            let got = c8_dispatch_steps(&ev_c8(1), &tg);
            assert_eq!(
                got,
                vec![DispatchStep {
                    source: want_src,
                    target: want_t,
                    vtable_offset: 0x38,
                    arg: DispatchArg::EventPtr,
                }],
                "§E2 bits0_cap（C={}）A≠0 短路无激活支",
                c.is_some()
            );
        }
        // 门向量单测：三连门逐维。
        assert!(!c8_activation_gate(
            &ev_c8(0),
            &targets(None, None, Some(TAKE))
        ));
        assert!(!c8_activation_gate(
            &ev_c8(1),
            &targets(None, Some(ACT), Some(TAKE))
        ));
        assert!(!c8_activation_gate(&ev_c8(1), &targets(None, None, None)));
        assert!(c8_activation_gate(
            &ev_c8(1),
            &targets(None, None, Some(TAKE))
        ));
    }

    /// §E3 bits=1 九行：主派恒解（C＞A＞T→vt+0x3c）·副派整段跳过（含清站）。
    #[test]
    fn e3_c9_bits1_grid() {
        let rows: [(bool, bool, bool, Option<(DispatchSource, u32)>); 8] = [
            (true, true, true, Some((DispatchSource::Capture, CAP))),
            (true, true, false, Some((DispatchSource::Capture, CAP))),
            (true, false, true, Some((DispatchSource::Capture, CAP))),
            (true, false, false, Some((DispatchSource::Capture, CAP))),
            (false, true, true, Some((DispatchSource::Active, ACT))),
            (false, true, false, Some((DispatchSource::Active, ACT))),
            (false, false, true, Some((DispatchSource::Takeover, TAKE))),
            (false, false, false, None),
        ];
        for (i, (c, a, t, want_main)) in rows.iter().enumerate() {
            let tg = targets(c.then_some(CAP), a.then_some(ACT), t.then_some(TAKE));
            let got = c9_dispatch(&ev_c9(1), &tg);
            let want = want_main.map(|(src, t)| DispatchStep {
                source: src,
                target: t,
                vtable_offset: 0x3c,
                arg: DispatchArg::EventPtr,
            });
            assert_eq!(got.main, want, "§E3 bits=1 行 {i} 主派");
            assert!(
                got.secondary1.is_none() && got.secondary2.is_none() && !got.clear_active_station,
                "§E3 bits=1 行 {i}：副派整段跳过（含清站）"
            );
        }
    }

    /// §E3 sec_* 位形（副派链三步＋清站副作用＋链2 无 90 项）。
    #[test]
    fn e3_c9_secondary_chain_bitforms() {
        // sec_CAT：主派 CAP→副派1 ACT vt+0x94→清站→链2 胜者＝捕获 vt+0x98。
        let got = c9_dispatch(&ev_c9(0), &targets(Some(CAP), Some(ACT), Some(TAKE)));
        assert_eq!(
            got.main,
            Some(DispatchStep {
                source: DispatchSource::Capture,
                target: CAP,
                vtable_offset: 0x3c,
                arg: DispatchArg::EventPtr,
            })
        );
        assert_eq!(
            got.secondary1,
            Some(step(DispatchSource::Active, ACT, 0x94))
        );
        assert!(got.clear_active_station, "sec_CAT 清站实证");
        assert_eq!(
            got.secondary2,
            Some(step(DispatchSource::Capture, CAP, 0x98)),
            "sec_CAT 链2 胜者＝捕获"
        );
        // sec_0AT（关键位形）：主派/副派1＝活动控件；清站后链2 无 90 项
        // →副派2＝接管者——90 只在主链生效。
        let got = c9_dispatch(&ev_c9(0), &targets(None, Some(ACT), Some(TAKE)));
        assert_eq!(
            got.main,
            Some(DispatchStep {
                source: DispatchSource::Active,
                target: ACT,
                vtable_offset: 0x3c,
                arg: DispatchArg::EventPtr,
            })
        );
        assert_eq!(
            got.secondary1,
            Some(step(DispatchSource::Active, ACT, 0x94))
        );
        assert!(got.clear_active_station);
        assert_eq!(
            got.secondary2,
            Some(step(DispatchSource::Takeover, TAKE, 0x98)),
            "sec_0AT：链2 无 90 项→副派2＝接管者"
        );
        // sec_0A0：链2 两零 →副派2 缺席；清站仍执行。
        let got = c9_dispatch(&ev_c9(0), &targets(None, Some(ACT), None));
        assert_eq!(
            got.main,
            Some(DispatchStep {
                source: DispatchSource::Active,
                target: ACT,
                vtable_offset: 0x3c,
                arg: DispatchArg::EventPtr,
            })
        );
        assert_eq!(
            got.secondary1,
            Some(step(DispatchSource::Active, ACT, 0x94))
        );
        assert!(got.clear_active_station, "sec_0A0 清站仍执行");
        assert!(got.secondary2.is_none(), "sec_0A0 副派2 缺席");
        // sec_C0T：A==0 →副派整段（含清站）不执行；[9d90] 本为零。
        let got = c9_dispatch(&ev_c9(0), &targets(Some(CAP), None, Some(TAKE)));
        assert_eq!(
            got.main,
            Some(DispatchStep {
                source: DispatchSource::Capture,
                target: CAP,
                vtable_offset: 0x3c,
                arg: DispatchArg::EventPtr,
            })
        );
        assert!(got.secondary1.is_none() && got.secondary2.is_none());
        assert!(!got.clear_active_station, "sec_C0T 副派整段不执行");
        // allzero：三全局全零 →零派发。
        let got = c9_dispatch(&ev_c9(0), &targets(None, None, None));
        assert_eq!(
            got,
            C9Dispatch {
                main: None,
                secondary1: None,
                clear_active_station: false,
                secondary2: None
            },
            "§E3 allzero 零派发"
        );
    }

    /// 单源 join：位形主链靶＝[`super::resolve_target`] 恒等（序不复制）。
    #[test]
    fn winner_join_resolve_target() {
        use super::super::resolve_target;
        for c in [None, Some(CAP)] {
            for a in [None, Some(ACT)] {
                for t in [None, Some(TAKE)] {
                    let tg = targets(c, a, t);
                    if let Some((_, w)) = winner(&tg) {
                        assert_eq!(Some(w), resolve_target(&tg));
                    } else {
                        assert_eq!(resolve_target(&tg), None);
                    }
                }
            }
        }
    }

    fn step(source: DispatchSource, target: u32, vtable_offset: u32) -> DispatchStep {
        DispatchStep {
            source,
            target,
            vtable_offset,
            arg: DispatchArg::None,
        }
    }
}
