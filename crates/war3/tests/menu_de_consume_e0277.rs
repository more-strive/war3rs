//! E-0277 消费刀验收：MM case8 观看最近回放门序链（evtrt 接线）+CTitle
//! 绘制序锚（spritelayers 槽12/13 精化）+TeamSetup/PlayerSlot/滚动泵模型锚
//! （lib 单测之上的运行时接线面）。
//!
//! 证据契约（写码前置）：
//! - E-0277①：MM case8→FUN_6f2da7f0 四终态门序（回放缺席/双门关/版本门
//!   {0x1b,0x17ab} 未过/Confirm 建链）；QR/Confirm=模态创建族非 SetScreen
//!   路径（0x11 哨兵零冲突）。
//! - E-0277⑦：CTitle 三层绘制序=槽位序（槽11 Background→槽12 CSpawn+角层
//!   模型带→槽13 基类子链）；槽12 thunk=0x6f2d7e50{6f766840;6f76b420}。
//! - E-0277②：TeamSetup 11 case 表/PS case1 race {1,2,8,4,0x20}/case3 残障
//!   {90,80,70,60,50,100}/装载序十帧在场门（lib 单测复核锚）。
//! - E-0277④（选择域状态机/行命中/泵链静态面）＋E-0322④ 反向式定谳承继
//!   （首行算式勘正：FUN_6f291b10=使能门→(int)cur→si≥total 归 0→钳
//!   (int)max→max−si；E-0277④ 正向钳制形旧读撤销——2026-12-16
//!   MENU-SCROLLROW-W first_visible_row 签名改造，lib 单测复核锚）。
//!   ＋2026-12-16 MENU-SYNCW-W：`ListScrollState::sync_window` 两附加支删支
//!   对齐（R431 沿留②；raw e277e `FUN_6f28e690` L46-L79 引擎真形，lib 向量
//!   复核锚镜像）。

mod common;

use war3::glue::evtrt::{ActionEvent, EventRuntime};
use war3::glue::listscroll::{
    first_visible_row, row_hit_test, HitRow, SelectionState, SetSelectedOutcome,
};
use war3::glue::qrmodal::{
    screen_enum_conflicts_with_dialog_namespace, WatchReplayGates, WatchReplayOutcome,
    FN_WATCH_LAST_REPLAY, LAST_REPLAY_PATH, VERSION_GATE,
};
use war3::glue::spritelayers::{
    CTITLE_DRAW_ORDER, FN_CSPAWN_LAZY, FN_GLUEMGR_RENDER_OVERRIDE, FN_GLUEMGR_SLOT12_THUNK,
    FN_SPAWN_BAND_RENDER, SPAWN_RECORD_STRIDE_BYTES,
};
use war3::glue::teamsetup::{
    handicap_of_option, ps_race_select, race_code_of_option, teamsetup_case, DomainWrite,
    PlayerSlotLoadState, SlotDomain, TeamGate, TeamSetupCase,
};

/// MM case8 四终态经 dispatch_case 接线（WatchReplayRun 事件）。
#[test]
fn mm_case8_watch_replay_dispatch() {
    // 缺省（菜单相位无回放档挂接）→ReplayAbsent。
    let mut rt = EventRuntime::new();
    rt.dispatch_case(2, 0x08, 0);
    assert!(
        rt.log.iter().any(|e| matches!(
            e,
            ActionEvent::WatchReplayRun {
                built_confirm: false
            }
        )),
        "缺省门=回放缺席"
    );
    assert!(
        rt.log
            .iter()
            .any(|e| matches!(e, ActionEvent::Recorded { handler_va, .. } if *handler_va == FN_WATCH_LAST_REPLAY)),
        "handler VA 登记锚"
    );

    // 全开门→ConfirmChainBuilt。
    let mut rt = EventRuntime::new();
    rt.watch_replay_gates = WatchReplayGates {
        replay_present: true,
        session_gates: true,
        version: VERSION_GATE,
    };
    rt.dispatch_case(2, 0x08, 0);
    assert!(
        rt.log.iter().any(|e| matches!(
            e,
            ActionEvent::WatchReplayRun {
                built_confirm: true
            }
        )),
        "全开门=Confirm 建链"
    );

    // 版本门未过→不建链。
    let mut rt = EventRuntime::new();
    rt.watch_replay_gates = WatchReplayGates {
        replay_present: true,
        session_gates: true,
        version: (0x1b, 0x2000),
    };
    rt.dispatch_case(2, 0x08, 0);
    assert!(
        rt.log.iter().any(|e| matches!(
            e,
            ActionEvent::WatchReplayRun {
                built_confirm: false
            }
        )),
        "版本门未过=不建链"
    );
}

/// QR 模态族与 0x11 命名空间（模型面复核）。
#[test]
fn qr_modal_and_namespace() {
    let gates = WatchReplayGates {
        replay_present: true,
        session_gates: true,
        version: VERSION_GATE,
    };
    let (outcome, steps) = war3::glue::qrmodal::watch_last_replay(&gates);
    assert_eq!(outcome, WatchReplayOutcome::ConfirmChainBuilt);
    assert!(steps.iter().any(|s| s.contains(LAST_REPLAY_PATH)));
    // 17/18/23 对话框族命名空间与屏枚举零冲突（E-0277① 定谳）。
    assert!(!screen_enum_conflicts_with_dialog_namespace(17));
    assert!(!screen_enum_conflicts_with_dialog_namespace(18));
}

/// CTitle 三层绘制序（E-0277⑦：槽位序即绘制序）。
#[test]
fn ctitle_draw_order_anchors() {
    assert_eq!(FN_GLUEMGR_RENDER_OVERRIDE, 0x6f2d_8110, "槽11 覆写");
    assert_eq!(FN_GLUEMGR_SLOT12_THUNK, 0x6f2d_7e50, "槽12 thunk");
    assert_eq!(FN_CSPAWN_LAZY, 0x6f76_6840, "CSpawn 懒建");
    assert_eq!(FN_SPAWN_BAND_RENDER, 0x6f76_b420, "spawn 带遍历渲染");
    assert_eq!(SPAWN_RECORD_STRIDE_BYTES, 60, "0xf=60B 步记录");
    assert_eq!(CTITLE_DRAW_ORDER.len(), 3);
    assert!(CTITLE_DRAW_ORDER[0].starts_with("slot11"));
    assert!(CTITLE_DRAW_ORDER[1].contains("corner-model-band"));
    assert!(CTITLE_DRAW_ORDER[2].contains("children-frame-tree"));
}

/// TeamSetup/PlayerSlot 模型锚（E-0277② 复核——运行域表面）。
#[test]
fn teamsetup_playerslot_anchors() {
    // race 定谳表：选项 3→位码 8；default→0x20。
    assert_eq!(race_code_of_option(3), 8);
    assert_eq!(race_code_of_option(9), 0x20);
    // 残障表。
    assert_eq!(handicap_of_option(3), 70);
    assert_eq!(handicap_of_option(0), 100);
    // TeamSetup case 表：case7=种族 setter。
    assert_eq!(teamsetup_case(7), Some(TeamSetupCase::SetRace));
    // PS case1 双路：3(NE)→8 在线/本地。
    let mut d = SlotDomain::default();
    let _ = d.set_race(1);
    assert_eq!(
        ps_race_select(&mut d, 3, TeamGate::Online),
        Some(DomainWrite::Online(0x6f28_6260))
    );
    assert_eq!(d.race, 8);
    // 槽55 装载序在场门。
    let mut st = PlayerSlotLoadState::default();
    assert!(!st.load([None; 10]));
    let mut frames = [Some(1u32); 10];
    frames[4] = None;
    assert!(!st.load(frames), "单缺席拦截");
}

/// 列表滚动泵链锚（E-0277④ 复核；首行算式＝E-0322④ 反向式承继）。
#[test]
fn listscroll_anchors() {
    // E-0322④ 反向式：gate→(int)cur→si≥total 归 0→钳 (int)max→max−si
    // （total=25/visible=15→槽71 布流 max=10；顶 cur=10→0；cur=7→3；
    // Unicorn T4 向量；E-0277④ 正向钳制形旧读撤销·R431 沿留①消费）。
    assert_eq!(first_visible_row(true, 10.0, 10.0, 25), 0, "顶 cur=max→0");
    assert_eq!(first_visible_row(true, 7.0, 10.0, 25), 3, "max−cur 反向式");
    assert_eq!(first_visible_row(false, 5.0, 10.0, 25), 0, "使能门关=0");
    let rows = vec![
        HitRow {
            enabled: true,
            rect: (0, 0, 50, 10),
        },
        HitRow {
            enabled: true,
            rect: (0, 10, 50, 20),
        },
    ];
    assert_eq!(row_hit_test(&rows, 25, 15), Some(1));
    let mut sel = SelectionState::new(vec![1, 2]);
    assert_eq!(
        sel.set_selected(1, true),
        SetSelectedOutcome::SetNotified(6)
    );
    assert_eq!(sel.lazy_resolve(), Some(1));

    // R431 沿留② sync_window 删支对齐锚（2026-12-16 MENU-SYNCW-W；raw e277e
    // `FUN_6f28e690` L46-L79 引擎真形：hidden 支门仅 `total>visible`（L48）；
    // active 支 preserve 支后无 else 写侧钳制（L66-79））。lib 判别向量镜像在
    // `glue::scroll` 单测 `sync_window_aligns_engine_true_form`。
    let mut s = war3::glue::scroll::ListScrollState::new();
    s.sync_window(25, 0);
    assert_eq!(
        (s.max, s.cur, s.visible),
        (25.0, 25.0, true),
        "hidden 支退化域：无 visible>0 守卫（raw L48）"
    );
    let mut s = war3::glue::scroll::ListScrollState::new();
    s.sync_window(25, 15);
    s.set_value(9.0, false);
    s.sync_window(22, 15);
    assert_eq!(
        (s.max, s.cur),
        (7.0, 6.0),
        "active preserve 平移支（raw L69-77 同形）"
    );
    s.sync_window(19, 15);
    assert_eq!(
        (s.max, s.cur, s.first_visible()),
        (4.0, 6.0, 0),
        "active 支 stale cur：无 else 写侧钳制·读侧承载（raw L66-79）"
    );

    // R434 沿留 L102 子句消费（同窗 R435）：hide 门无 `visible == 0` 条款
    // （raw L61 门仅 `visible < total`·else L81-86）——active 且 visible==0
    // 且 total>0 时引擎走 active 同步支而非隐藏。
    let mut s = war3::glue::scroll::ListScrollState::new();
    s.sync_window(25, 0);
    s.sync_window(30, 0);
    assert_eq!(
        (s.max, s.cur, s.visible),
        (30.0, 30.0, true),
        "hide 门无 visible==0 条款（raw L61/L81-86）"
    );
}

/// evtrt 屏 19/20 dispatch 接线（E-0277② D1 收口刀·2026-11-18 第 2 轮）。
#[test]
fn evtrt_screen_19_20_dispatch_wired() {
    use war3::glue::teamsetup::{TeamSetupEvent, TeamSetupRt};
    let mut rt = EventRuntime::new();
    rt.teamsetup = TeamSetupRt::new(4);
    // TeamSetup case6 颜色 setter（FUN_6f29c260→+0x18c，<0xc 界——M5/M6
    // 正名：NetGlue 键 0xb=Color；旧「队伍 setter」＝E-0277② 标签错消费改）
    // 经 dispatch_case(19)。
    rt.dispatch_case(19, 6, 5);
    assert!(rt.teamsetup.log.iter().any(|e| matches!(
        e,
        TeamSetupEvent::ColorSet {
            color: 5,
            accepted: true
        }
    )));
    // case7 种族 setter 掩码门（0x41→1 过门）。
    rt.dispatch_case(19, 7, 0x41);
    assert!(rt.teamsetup.log.iter().any(|e| matches!(
        e,
        TeamSetupEvent::RaceSet {
            race: 0x41,
            accepted: true
        }
    )));
    // ↑ race=arg 原值锚改（2026-12-06 M-MISC-W2，依据＝MENU-EV3 §T6.cd20
    // 字节钉「[row+0x188]=arg」——写 arg 原值先行，旧「掩码后=1」承载撤销）。
    // case0 行重建（+0x16c 计数门：0≠4→重建）。
    rt.dispatch_case(19, 0, 0);
    assert!(rt
        .teamsetup
        .log
        .iter()
        .any(|e| matches!(e, TeamSetupEvent::RowRebuilt)));
    // 表外 case → Recorded 登记。
    rt.dispatch_case(19, 0xc, 0);
    assert!(rt.log.iter().any(|e| matches!(
        e,
        ActionEvent::Recorded {
            screen: 19,
            case: 0xc,
            ..
        }
    )));
    // PlayerSlot case1 种族选择（选项 3→位码 8；缺省 Local 门）。
    rt.dispatch_case(20, 1, 3);
    assert!(rt.teamsetup.log.iter().any(|e| matches!(
        e,
        TeamSetupEvent::PsRaceSelect {
            option: 3,
            code: 8,
            write: Some(war3::glue::teamsetup::DomainWrite::Local(0x6f28_6910))
        }
    )));
    // case3 残障（选项 2→80）。
    rt.dispatch_case(20, 3, 2);
    assert!(rt.teamsetup.log.iter().any(|e| matches!(
        e,
        TeamSetupEvent::PsHandicap {
            option: 2,
            value: 80,
            ..
        }
    )));
    // case4/5 懒建对话框（形状级）。
    rt.dispatch_case(20, 4, 0);
    assert!(rt
        .teamsetup
        .log
        .iter()
        .any(|e| matches!(e, TeamSetupEvent::PsLazyDialog)));
}
