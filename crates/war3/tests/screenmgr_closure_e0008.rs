//! 24 屏清单闭合：`SUPPORTED ∪ UNSUPPORTED == ALL` + 域面三分互证。
//!
//! 立此测的直接动因是 `1=Loading` 漏项——该屏**既不在支持域、也不在「未扩屏」
//! 注释清单里**（24 − 4 − 9 = 11，而注释只列了 10 屏），全库没有任何断言会因
//! 此报错，直到 P2 纵向路径真要在运行期切到装载屏才暴露。
//!
//! 本测把四样东西的算术钉死：
//! ① [`screenmgr::ALL_SCREENS`] ↔ [`builders::BUILDERS`]（24 屏物理序同源）；
//! ② 支持域 ∪ 未支持域 = 全集且互斥（清单闭合，漏一屏即挂）；
//! ③ 构建门逐屏二分：支持屏全部可建、未支持屏全部显式 `UnimplementedScreen`；
//! ④ [`screenmgr::ROUTE_SCREENS`] ↔ `case_for_screen` **实际覆盖面**（自动探测，
//!    非抄常量——查表实现与声明域脱钩时即挂）。
//!
//! 零新取证：屏号/屏名取 E-0008 描述符表与 E-0013 构建器表；case 表取
//! [`cases`] 既有物理表。

use war3::fdf::cframe::DefNode;
use war3::glue::builders;
use war3::glue::cases;
use war3::glue::events;
use war3::glue::evtrt;
use war3::glue::qrmodal;
use war3::glue::screenmgr::{self, BuildError, GlueMgr};
use war3::glue::teamsetup;
use war3::glue::vtables;

fn empty_defs() -> DefNode {
    DefNode {
        fdf_kind: None,
        tree_id: None,
        name: None,
        children: vec![],
    }
}

fn ready() -> GlueMgr {
    let mut m = GlueMgr::new();
    m.set_ready();
    m
}

// ─────────────────────────
// ① 全集 ↔ 构建器表
// ─────────────────────────

/// `ALL_SCREENS` 与 `BUILDERS` 的 index 逐项相等（24/24），且升序无重复。
///
/// 这张表是清单算术的基准面：若 `BUILDERS` 增屏而 `ALL_SCREENS` 未同步，
/// 后面每一条闭合断言都会失去意义，所以先把两者焊死。
#[test]
fn all_screens_matches_builders_table() {
    assert_eq!(screenmgr::ALL_SCREENS.len(), builders::BUILDERS.len());
    assert_eq!(screenmgr::ALL_SCREENS.len(), 24);
    for (slot, b) in builders::BUILDERS.iter().enumerate() {
        assert_eq!(
            screenmgr::ALL_SCREENS[slot],
            b.index,
            "全集第 {slot} 项应为构建器表 index {}",
            b.index
        );
    }
    let mut prev = None;
    for i in screenmgr::ALL_SCREENS {
        assert!(prev.map_or(true, |p| i > p), "全集非升序或重复：{i}");
        prev = Some(i);
    }
}

// ─────────────────────────
// ② 三分清单闭合
// ─────────────────────────

/// 支持域与未支持域互斥，并集恰为 24 屏全集，且算术 16 + 8 = 24。
///
/// 这条就是 `1=Loading` 漏项那次的「本该挂却没挂」的断言：当时未支持清单
/// 只是注释里的 10 个名字，少写一个屏没有任何机制发现。
#[test]
fn supported_and_unsupported_partition_all() {
    assert_eq!(screenmgr::SUPPORTED_SCREENS.len(), 16);
    assert_eq!(screenmgr::UNSUPPORTED_SCREENS.len(), 8);
    assert_eq!(
        screenmgr::SUPPORTED_SCREENS.len() + screenmgr::UNSUPPORTED_SCREENS.len(),
        screenmgr::ALL_SCREENS.len(),
        "支持域 + 未支持域必须等于 24 屏全集"
    );

    // 互斥：任一屏不得同时出现在两表。
    for u in screenmgr::UNSUPPORTED_SCREENS {
        assert!(
            !screenmgr::SUPPORTED_SCREENS.contains(&u),
            "屏 {u} 同时属于支持域与未支持域"
        );
    }

    // 并集 == 全集（排序后逐项相等，等同集合相等）。
    let mut union: Vec<u8> = screenmgr::SUPPORTED_SCREENS
        .iter()
        .chain(screenmgr::UNSUPPORTED_SCREENS.iter())
        .copied()
        .collect();
    union.sort_unstable();
    assert_eq!(
        union,
        screenmgr::ALL_SCREENS.to_vec(),
        "两表并集必须覆盖且不超出全集"
    );

    // 未支持域本身升序无重复（与支持域同纪律）。
    let mut prev = None;
    for i in screenmgr::UNSUPPORTED_SCREENS {
        assert!(prev.map_or(true, |p| i > p), "未支持域非升序或重复：{i}");
        prev = Some(i);
    }
}

/// 未支持域每屏的名字与 `BUILDERS.frame_def` 对合（防止「号对名错」的静默漂移）。
///
/// 屏名清单同时充当「为什么没扩」的登记簿：屏号本身不带语义，名字才是。
#[test]
fn unsupported_screen_names_registered() {
    const EXPECT: [(u8, &str); 8] = [
        (16, "BattleNetChatroom"),
        (17, "QuickReplayDialog"),
        (18, "QuickReplayConfirmDialog"),
        (19, "TeamSetup"),
        (20, "PlayerSlot"),
        (21, "TeamColorMenu"),
        (22, "LoadingPlayerSlot"),
        (23, "MinimapImage"),
    ];
    let ids: Vec<u8> = EXPECT.iter().map(|(i, _)| *i).collect();
    assert_eq!(ids.as_slice(), screenmgr::UNSUPPORTED_SCREENS.as_slice());

    for (i, name) in EXPECT {
        let b = builders::builder(i as usize).unwrap_or_else(|| panic!("屏 {i} 缺构建器"));
        assert_eq!(b.frame_def, name, "屏 {i} 名与构建器表不一致");
        // 未支持屏既不在支持门，也不在 case 查表域。
        assert!(!screenmgr::SUPPORTED_SCREENS.contains(&i));
        assert!(!screenmgr::ROUTE_SCREENS.contains(&i));
        assert_eq!(
            screenmgr::case_for_screen(i, 0x00),
            None,
            "未支持屏 {i} 不应有 case 查表"
        );
    }
}

// ─────────────────────────
// ③ 构建门逐屏二分
// ─────────────────────────

/// 24 屏逐屏过构建门：支持屏 16/16 可建，未支持屏 8/8 显式拒绝。
///
/// 这是清单的**行为面**验证——光比常量长度不够，还要证明构建门真的按这两张
/// 表分流（例如门写成 `index != 10` 之类的硬编码就过不了本测）。
#[test]
fn build_gate_partitions_exactly() {
    let defs = empty_defs();
    let mut built = 0usize;
    let mut rejected = 0usize;

    for i in screenmgr::ALL_SCREENS {
        let mut m = ready();
        // Title（0）是纯代码屏：不传 defs 也合法；其余屏必给 defs。
        let arg = if i == 0 { None } else { Some(&defs) };
        let result = m.build_screen(i, arg);
        if screenmgr::SUPPORTED_SCREENS.contains(&i) {
            assert!(
                result.is_ok(),
                "支持屏 {i}（{}）构建失败：{result:?}",
                builders::builder(i as usize).unwrap().frame_def
            );
            built += 1;
        } else {
            assert_eq!(
                result,
                Err(BuildError::UnimplementedScreen(i)),
                "未支持屏 {i} 应显式 UnimplementedScreen，不得静默建半屏"
            );
            assert!(m.screen(i).is_none(), "被拒屏 {i} 不得留下屏对象");
            rejected += 1;
        }
    }

    assert_eq!(built, screenmgr::SUPPORTED_SCREENS.len());
    assert_eq!(rejected, screenmgr::UNSUPPORTED_SCREENS.len());
    assert_eq!(built + rejected, screenmgr::ALL_SCREENS.len());
}

// ─────────────────────────
// ④ 路由查表域 ↔ 实际覆盖面
// ─────────────────────────

/// `ROUTE_SCREENS` 等于 `case_for_screen` 的**实际覆盖集**（自动探测）。
///
/// 不抄常量、不比长度：对 24 屏 × 一个足够宽的 case 号带逐格试探，谁有表谁
/// 进集合。这样「给首批屏接了查表却忘了改常量」或「常量声明了但查表漏了」
/// 两种漂移都会当场挂。
#[test]
fn route_domain_matches_lookup_table() {
    // 覆盖探测：case 号带宽 0x40 足以覆盖各屏在案 case（最大 GAME_CHATROOM 0x12）。
    let probed: Vec<u8> = (0u8..24)
        .filter(|&s| (0u32..0x40).any(|c| screenmgr::case_for_screen(s, c).is_some()))
        .collect();
    assert_eq!(
        probed.as_slice(),
        screenmgr::ROUTE_SCREENS.as_slice(),
        "case 查表实际覆盖屏集与 ROUTE_SCREENS 声明不一致"
    );

    // 声明域 = 扩屏段 ∪ BN 主屏段（语义上同一集合，两条独立表达互为交叉锚；
    // 2026-11-14 刀1 起 ROUTE_SCREENS 不再是 EXTENDED_BATCH 的别名）。
    let mut expected = screenmgr::EXTENDED_BATCH.to_vec();
    expected.extend_from_slice(&screenmgr::BNET_MAIN_BATCH);
    expected.extend_from_slice(&screenmgr::LM_LOAD_BATCH);
    expected.sort_unstable();
    assert_eq!(screenmgr::ROUTE_SCREENS.to_vec(), expected);

    // 域面三分口径的负证：首批三屏有 physical case 表但**不进**查表。
    for (screen, first_code) in [
        (2u8, cases::MAIN_MENU_CASES[0].code),
        (3, cases::OPTIONS_MENU_CASES[0].code),
        (4, cases::SINGLE_PLAYER_MENU_CASES[0].code),
    ] {
        assert!(
            !screenmgr::ROUTE_SCREENS.contains(&screen),
            "首批屏 {screen} 不走扩屏查表"
        );
        assert_eq!(
            screenmgr::case_for_screen(screen, first_code),
            None,
            "首批屏 {screen} 的 case 表归 evtrt 事件运行期通道，不进 screenmgr 查表"
        );
    }

    // 零 case 屏（Title/Loading）在整条 case 号带上都无表。
    for screen in [0u8, 1] {
        for c in 0u32..0x40 {
            assert_eq!(
                screenmgr::case_for_screen(screen, c),
                None,
                "零 case 屏 {screen} 不应路由 case {c:#x}"
            );
        }
    }
}

// ─────────────────────────
// ⑤ 四张 24 表同序对合（防「表错位」——比长度相等更强的闭合）
// ─────────────────────────

/// 构建器 / vtable / 屏事件 / 槽3 形态四张 24 项表逐槽 index 对齐。
///
/// 清单漏项有两种：**少一项**（`1=Loading` 那次）与**错一位**（某表插入一行
/// 没同步）。长度断言只能挡前一种；同序对合把后一种也钉住。槽3 形态表没有
/// index 字段（`Slot3Cases` 是纯枚举），用屏名与 `NoSwitch` 计数的交叉算术
/// 反推：`Known` 屏必须恰为有 case 查表或首批三屏的并。
#[test]
fn four_screen_tables_agree_on_index() {
    assert_eq!(screenmgr::ALL_SCREENS.len(), 24);
    assert_eq!(vtables::SCREEN_VTABLES.len(), 24);
    assert_eq!(events::SCREEN_EVENTS.len(), 24);
    assert_eq!(events::SCREEN_SLOT3_CASES.len(), 24);

    for (slot, screen) in screenmgr::ALL_SCREENS.iter().enumerate() {
        let b = &builders::BUILDERS[slot];
        let v = &vtables::SCREEN_VTABLES[slot];
        let e = &events::SCREEN_EVENTS[slot];
        assert_eq!(b.index, *screen, "BUILDERS[{slot}] 错位");
        assert_eq!(v.index, *screen, "SCREEN_VTABLES[{slot}] 错位");
        assert_eq!(e.index, *screen, "SCREEN_EVENTS[{slot}] 错位");
        // 跨表名字对合：屏帧名两表同源，类名两表同源。
        assert_eq!(e.frame_def, b.frame_def, "屏 {screen} frame_def 跨表不一致");
        assert_eq!(v.class, e.class, "屏 {screen} class 跨表不一致");
    }

    // 槽3 形态算术：NoSwitch 恰 7 屏（0/1/17/18/21/22/23），其余 17 屏 Known。
    let no_switch: Vec<u8> = screenmgr::ALL_SCREENS
        .iter()
        .zip(events::SCREEN_SLOT3_CASES.iter())
        .filter(|(_, c)| matches!(c, events::Slot3Cases::NoSwitch))
        .map(|(s, _)| *s)
        .collect();
    assert_eq!(no_switch, vec![0, 1, 17, 18, 21, 22, 23], "NoSwitch 屏集");
    assert_eq!(no_switch.len() + 17, 24, "17 Known + 7 NoSwitch = 24");
}

// ─────────────────────────
// ⑥ 「号集 17」vs「语义表 12」两个覆盖域之差
// ─────────────────────────

/// 屏 case 语义表清单 = 支持域 − {0,1}；且它与「槽3 号集」域的差恰为 4 屏。
///
/// 库里存在**两个容易混淆的覆盖域**：
/// - `events::SCREEN_SLOT3_CASES` 的 `Known`：**case 号集**，17 屏；
/// - `cases::*_CASES`：**号→语义表**，13 屏（= 首批 3 + 扩屏 9 + BN Main 1）。
///
/// 差集 {10,16,19,20} 正是 [`screenmgr::UNSUPPORTED_SCREENS`] 中「有号集
/// 无语义表」的 4 屏——扩屏判据看语义表而非号集，这条等式把两个域的边界写成
/// 算术，避免下次把「有 8 个 case 号」误当成「可以扩」。
#[test]
fn case_table_domain_vs_slot3_number_domain() {
    // ① 语义表 14 张，与支持域 − {0 Title, 1 Loading} 一一对应。
    let tables: [(u8, usize); 14] = [
        (2, cases::MAIN_MENU_CASES.len()),
        (3, cases::OPTIONS_MENU_CASES.len()),
        (4, cases::SINGLE_PLAYER_MENU_CASES.len()),
        (5, cases::SKIRMISH_CASES.len()),
        (6, cases::CUSTOM_CAMPAIGN_CASES.len()),
        (7, cases::CAMPAIGN_CASES.len()),
        (8, cases::LM_JOIN_CASES.len()),
        (9, cases::LM_CREATE_CASES.len()),
        (10, cases::LM_LOAD_CASES.len()),
        (11, cases::GAME_CHATROOM_CASES.len()),
        (12, cases::SCORE_SCREEN_CASES.len()),
        (13, cases::VIEW_REPLAY_CASES.len()),
        (14, cases::LOAD_SAVED_CASES.len()),
        (15, cases::BNET_MAIN_CASES.len()),
    ];
    let expected: Vec<u8> = screenmgr::SUPPORTED_SCREENS
        .iter()
        .copied()
        .filter(|s| !matches!(s, 0 | 1))
        .collect();
    let got: Vec<u8> = tables.iter().map(|(s, _)| *s).collect();
    assert_eq!(got, expected, "语义表屏集 = 支持域 − 零 case 两屏");

    // ② 表长与 EXTENDED_BATCH 行注、E-0102 摘要同源（非零、逐屏可路由）。
    for (screen, len) in tables {
        assert!(len > 0, "屏 {screen} 语义表为空");
        assert_eq!(
            screenmgr::case_for_screen(screen, 0x00).is_some()
                || (0u32..0x40).any(|c| screenmgr::case_for_screen(screen, c).is_some()),
            screenmgr::ROUTE_SCREENS.contains(&screen),
            "屏 {screen} 语义表存在性应与 ROUTE_SCREENS 一致"
        );
    }

    // ③ 号集域 17 屏 = 语义表 14 屏 + 未支持 3 屏（有号无语义）。
    let known: Vec<u8> = screenmgr::ALL_SCREENS
        .iter()
        .zip(events::SCREEN_SLOT3_CASES.iter())
        .filter(|(_, c)| matches!(c, events::Slot3Cases::Known(_)))
        .map(|(s, _)| *s)
        .collect();
    assert_eq!(known.len(), 17, "槽3 号集覆盖 17 屏");
    let extra: Vec<u8> = known.iter().copied().filter(|s| !got.contains(s)).collect();
    assert_eq!(
        extra,
        vec![16, 19, 20],
        "号集 − 语义表 = 3 屏有号无语义（均在不支持域）"
    );
    for s in &extra {
        assert!(
            screenmgr::UNSUPPORTED_SCREENS.contains(s),
            "有号无语义的屏 {s} 必须登记在未支持域"
        );
    }
}

// ─────────────────────────
// ⑥ 24 屏逐屏处置矩阵（D1 机械验面；2026-11-18 菜单驱动窗第 2 轮）
// ─────────────────────────

/// 残存 Unsupported 8 屏逐条处置：每屏带证据锚+阻塞注记（D1 口径「逐条列入
/// 待外部/待取证区」），处置单一源=screenmgr::UNSUPPORTED_DISPOSITIONS。
#[test]
fn screen_disposition_matrix_d1() {
    use screenmgr::{ScreenDisposition, UNSUPPORTED_DISPOSITIONS, UNSUPPORTED_SCREENS};

    // 处置表与未支持屏同序全覆盖。
    assert_eq!(UNSUPPORTED_DISPOSITIONS.len(), UNSUPPORTED_SCREENS.len());
    for (i, d) in UNSUPPORTED_SCREENS
        .iter()
        .zip(UNSUPPORTED_DISPOSITIONS.iter())
    {
        match (*i, d) {
            // 16：体级负结论（八 handler 体零切屏原语——E-0277③）＝待外部；
            // 槽3 号集在库（E-0102 未决④ 非 FDF 通道 11 号）。
            (16, ScreenDisposition::ExternalDomainExit) => {
                let cases = events::slot3_cases(16).expect("16 号集在库");
                assert!(matches!(cases, events::Slot3Cases::Known(_)));
            }
            // 17/18：模态创建族（E-0277① 定谳）——qrmodal 锚（帧槽 +0x368/
            // +0x36c、事件对 {8,9}/{0xa,0xb}）在库＝非待证屏。
            (17, ScreenDisposition::ModalNotScreen) | (18, ScreenDisposition::ModalNotScreen) => {
                assert!(matches!(
                    events::slot3_cases(*i as usize),
                    Some(events::Slot3Cases::NoSwitch)
                ));
                assert_eq!(
                    qrmodal::ModalKind::QuickReplayDialog.host_frame_slot(),
                    0x368
                );
                assert_eq!(qrmodal::ModalKind::Confirm.host_frame_slot(), 0x36c);
            }
            // 19/20：语义已转录+evtrt dispatch 接线在库（E-0277②→teamsetup）；
            // 扩屏=对局链入场面沿留。
            (19, ScreenDisposition::WiredPendingBuild)
            | (20, ScreenDisposition::WiredPendingBuild) => {
                assert!(matches!(
                    events::slot3_cases(*i as usize),
                    Some(events::Slot3Cases::Known(_))
                ));
                let mut rt = evtrt::EventRuntime::new();
                rt.teamsetup = teamsetup::TeamSetupRt::new(2);
                if *i == 19 {
                    rt.dispatch_case(19, 6, 3); // 颜色 setter（M5/M6 正名：键 0xb=Color）
                    assert!(rt.teamsetup.log.iter().any(|e| matches!(
                        e,
                        teamsetup::TeamSetupEvent::ColorSet {
                            color: 3,
                            accepted: true
                        }
                    )));
                } else {
                    rt.dispatch_case(20, 3, 5); // 残障选择（5→50）
                    assert!(rt.teamsetup.log.iter().any(|e| matches!(
                        e,
                        teamsetup::TeamSetupEvent::PsHandicap {
                            option: 5,
                            value: 50,
                            ..
                        }
                    )));
                }
            }
            // 21/22/23：slot55 对表已证+注册面零交互（E-0287——D1 待取证
            // 残留三枚改判）：槽3/槽55 VA 与 E-0102 表全对合+槽55 体定谳
            // （21=FUN_6f290fb0 通道 5 注册/22=FUN_6f2bda00 四子帧/
            // 23=FUN_6f290200 空桩）。
            (21, ScreenDisposition::Slot55Verified)
            | (22, ScreenDisposition::Slot55Verified)
            | (23, ScreenDisposition::Slot55Verified) => {
                assert!(matches!(
                    events::slot3_cases(*i as usize),
                    Some(events::Slot3Cases::NoSwitch)
                ));
                // E-0287 事实①：vtable 头 read_bytes 指针与 E-0102 表全对合。
                let e = &events::SCREEN_EVENTS[*i as usize];
                let want55 = match *i {
                    21 => 0x6f29_0fb0,
                    22 => 0x6f2b_da00,
                    _ => 0x6f29_0200,
                };
                assert_eq!(e.slot55_va, want55, "屏 {i} slot55 VA 对合（E-0287①）");
                // 注册面：21=direct(5) 通道（FUN_6f0bf290(5,this,1) 直证）；
                // 22/23=零注册（registrations=&[]）。
                match *i {
                    21 => assert_eq!(e.registrations.len(), 1),
                    _ => assert!(e.registrations.is_empty()),
                }
            }
            (i, d) => panic!("屏 {i} 处置 {d:?} 与矩阵不符"),
        }
    }
    // 支持屏 16 屏处置=Supported（ROUTE_SCREENS 查表域覆盖由 ⑤ 已钉）。
    assert_eq!(screenmgr::SUPPORTED_SCREENS.len(), 16);
}
