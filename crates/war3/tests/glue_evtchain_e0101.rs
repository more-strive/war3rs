//! E-0101 证据检查：控件事件号起源链产品化活档互证。
//!
//! 期望值取自 docs/evidence/e0101.md 事实①-⑥ 与尾部收口注记所引 E-0102
//! 事实⑤（fire 链定案），不从实现输出倒推。语料缺失/任何一处活档字节与
//! 编入常量不符 = 测试红，不做跳过。

mod common;

use common::sha256;
use std::collections::VecDeque;
use std::path::Path;
use war3::glue::controls::baseline;
use war3::glue::events::{self, RegForm, SCREEN_EVENTS};
use war3::glue::evtchain::{
    activate, fire_chain, propagate, reg_pair_steps, ActivationCall, ActiveControlGlobal,
    ControlFireState, FireCall, RegPairStep, VisibilityPropagation, CCONTROL_EXPECTED_SLOTS,
    PARENT_VISIBILITY_PAIR,
};
use war3::glue::{bnet, controls, overrides};
use war3::pe::PeImage;
use war3::rtti;
use war3::window::observer::{self, FamilyAction, RegisterOutcome, TableInit, WalkOutcome};
use war3::window::pump::{self, GlueEvent};

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn load() -> Vec<u8> {
    let path = Path::new(GAME_DLL);
    assert!(path.exists(), "缺基准目标 Game.dll");
    let data = std::fs::read(path).expect("Game.dll 读取失败");
    assert_eq!(
        hex(&sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll 哈希与登记不符"
    );
    data
}

/// ① 锚互证：E-0101 起源链锚与既有模块同址（事实①②⑤⑥ + E-0102 事实⑤
/// 接线；跨窗产品面零漂移断言）。
#[test]
fn anchors_cross_module_identity() {
    use war3::glue::evtchain::targets as t;

    // 事实①：注册对助手 == events::REG_HELPER_ORIGIN（E-0102/E-0136 同源）。
    assert_eq!(t::REG_PAIR_HELPER, events::REG_HELPER_ORIGIN);
    // 事实②③：分流/绑定原语/标记串 == window::observer（E-0133）。
    assert_eq!(t::FAMILY_ROUTER, observer::targets::FAMILY_ROUTER as u32);
    assert_eq!(t::CCONTROL_SLOT2, observer::targets::SLOT2_WRAPPER as u32);
    assert_eq!(
        t::CCONTROL_SLOT2,
        controls::behavior::OBSERVER_REGISTER,
        "槽2 原语与 controls::behavior 同址"
    );
    assert_eq!(t::AU_MARKER_STRING, observer::targets::DEBUG_NAME_NODE);
    // E-0102 事实⑤：fire 入口 == bnet::SLOT5_FIRE_GUARD（同一纯虚槽入口）。
    assert_eq!(t::FIRE_ENTRY, bnet::SLOT5_FIRE_GUARD);
    // 槽3 基线（CCONTROL_EXPECTED_SLOTS[1]）== overrides/controls 双源。
    assert_eq!(CCONTROL_EXPECTED_SLOTS[1].1, overrides::SLOT3_BASELINE_VA);
    assert_eq!(
        CCONTROL_EXPECTED_SLOTS[1].1,
        controls::behavior::SLOT3_BASELINE
    );
    // 事实⑥：hwnd 解析器/键盘分发器 == pump::targets（E-0094/E-0087 同源）。
    assert_eq!(t::HWND_RESOLVER, pump::targets::HWND_RESOLVER as u32);
    assert_eq!(t::KEYBOARD_DISPATCHER, pump::targets::UI_DISPATCHER as u32);
    // xref 池恰 4 处：键盘分发器×3 + TAB 取焦点×1（鼠标路径反证）。
    let total: u32 = t::HWND_RESOLVER_XREF_POOL.iter().map(|(_, n)| n).sum();
    assert_eq!(total, 4, "FUN_6f149710 xref 池恰 4 处");
    assert_eq!(
        t::HWND_RESOLVER_XREF_POOL,
        [(t::KEYBOARD_DISPATCHER, 3), (t::TAB_FOCUS, 1)]
    );
    // 事实④：活动控件与焦点持有者为两个不同全局（E-0061/E-0094 辨析）。
    assert_ne!(
        t::ACTIVE_CONTROL_GLOBAL,
        t::FOCUS_HOLDER_GLOBAL,
        "DAT_6fbb9d90 ≠ DAT_6fbb9d98"
    );
}

/// ② Game.dll 活档直读：CControl 主 vt 八槽体 VA 与 E-0101 活档槽值逐槽
/// 对合，且均落 .text（rtti::is_code）。
#[test]
fn ccontrol_live_slots_match_e0101() {
    let data = load();
    let image = PeImage::parse(&data).expect("Game.dll 解析失败");
    let vt = rtti::read_vtable(&image, baseline::CCONTROL_VT).expect("CControl 主表读取失败");
    assert_eq!(vt.len(), baseline::CCONTROL_SLOTS as usize);
    for &(slot, va) in CCONTROL_EXPECTED_SLOTS.iter() {
        assert_eq!(
            vt.slot(slot),
            Some(va),
            "CControl 槽{slot} 活档值与 E-0101 登记不符"
        );
        assert!(
            rtti::is_code(&image, va),
            "槽{slot} 体 0x{va:08x} 未落 .text"
        );
    }
}

/// ③ 注册对三步链模型（事实①；COptionsMenu 实例锚：GameplayButton=0 /
/// VideoButton=1 / SoundButton=2，与 events::SCREEN_EVENTS[3] 注册对逐对
/// 对合；末步分流 == observer::category_key_family）。
#[test]
fn reg_pair_chain_matches_optionsmenu_instance() {
    let screen = SCREEN_EVENTS[3];
    assert_eq!(screen.class, "COptionsMenu");
    let named: Vec<_> = screen
        .registrations
        .iter()
        .filter(|r| r.form == RegForm::Named)
        .collect();
    // 事实①实例三对居注册表前三（序=摘要原序）。
    let expect = [
        ("GameplayButton", 0u32),
        ("VideoButton", 1),
        ("SoundButton", 2),
    ];
    for (i, (name, event)) in expect.iter().enumerate() {
        assert_eq!(named[i].name, *name);
        assert_eq!(named[i].event, *event);
    }

    for (i, (name, event)) in expect.iter().enumerate() {
        let control = 0x10 + i as u32;
        let steps = reg_pair_steps(name, *event, /*screen*/ 7, control, /*+0xb0*/ 0x2);
        assert_eq!(
            steps[0],
            RegPairStep::FindChild {
                name: name.to_string(),
                control
            }
        );
        assert_eq!(
            steps[1],
            RegPairStep::SetAdd {
                control,
                gate: 0x2 & 0x3, // 可见门控 = 控件+0xb0 & 3
            }
        );
        assert_eq!(
            steps[2],
            RegPairStep::FamilyRoute {
                action: FamilyAction::Register {
                    key: 0x4009_0064,
                    value: *event,
                    handler: 7,
                }
            },
            "三步③ == observer::category_key_family(事件号, Some(屏), true)"
        );
    }
}

/// ④ fire 链全序（事实②③ + E-0102 事实⑤）：守卫门→计数 ++→桶走查
/// （event+8 载荷覆写→观察者槽3，回写先于回调）→计数 --→归零自删；
/// 派发体直用 observer::walk（零重实现）。
#[test]
fn fire_chain_guard_walk_payload_overwrite() {
    // 观察者侧先注册：槽55 注册对 → 桶键 0x40090064，载荷=5，观察者=7。
    let mut table = observer::ObserverTable::new(TableInit::DEFAULT);
    let mut pool = observer::NodePool::default();
    let mut handlers = observer::Handlers::default();
    let out = observer::register_or_replace(
        &mut table,
        &mut pool,
        &mut handlers,
        0x4009_0064,
        /*事件号*/ 5,
        /*观察者=屏*/ Some(7),
    );
    assert!(matches!(out, RegisterOutcome::Inserted));

    // fire：this+8 有表 → ++ → walk（ev.key=类别键进、载荷 5 覆写出）→ --。
    let mut control = ControlFireState {
        refcount: 1,
        has_observer_table: true,
    };
    let mut ev = GlueEvent::default();
    ev.key = 0x4009_0064; // fire 键域=类别键（E-0102 事实⑤：fire 键无关）
    let mut script: VecDeque<WalkOutcome> = VecDeque::new();
    script.push_back(WalkOutcome::Done(true)); // 屏槽3 返非 0=consumed
    let calls = fire_chain(&mut control, &mut table, &mut pool, &mut ev, &mut script);
    assert_eq!(
        calls,
        vec![
            FireCall::Gate(true),
            FireCall::RefInc,
            FireCall::Walk,
            FireCall::RefDec(1)
        ]
    );
    // 事实③核心：屏槽3 收到的事件号=槽55 注册载荷（event+8 被节点[3] 覆写）。
    assert_eq!(ev.key, 5, "event+8 = 节点[3] 载荷（槽3 case 号=注册载荷）");
    // 回写先于回调（E-0115 事实②）：回调记录携带覆写后载荷。
    assert!(table
        .calls
        .iter()
        .any(|c| matches!(c, observer::Call::HandlerCallback(7, 5))));

    // 守卫门关闭（this+8 无表）：仅 Gate(false)，不进派发。
    let mut closed = ControlFireState {
        refcount: 0,
        has_observer_table: false,
    };
    let mut ev2 = GlueEvent::default();
    ev2.key = 0x4009_0064;
    let calls2 = fire_chain(
        &mut closed,
        &mut table,
        &mut pool,
        &mut ev2,
        &mut VecDeque::new(),
    );
    assert_eq!(calls2, vec![FireCall::Gate(false)]);
    assert_eq!(ev2.key, 0x4009_0064, "未进派发无覆写");

    // 归零自删：计数 0 起 → ++/-- 回落 0 → 虚调 vt[0]。
    let mut zero = ControlFireState {
        refcount: 0,
        has_observer_table: true,
    };
    let mut ev3 = GlueEvent::default();
    ev3.key = 0x4009_0064;
    let calls3 = fire_chain(
        &mut zero,
        &mut table,
        &mut pool,
        &mut ev3,
        &mut VecDeque::new(),
    );
    assert_eq!(
        calls3.last(),
        Some(&FireCall::SelfDelete),
        "计数归零虚调 vt[0] 自删"
    );
}

/// ⑤ 槽7 激活语义（事实④）：全局切换 + 双侧通知（旧槽37 → 全局写 → 新
/// 槽36）；同控件重复激活无效果。
#[test]
fn slot7_activation_double_sided_notification() {
    let mut global = ActiveControlGlobal::default();
    // 空全局首激活：无旧失活通知。
    assert_eq!(
        activate(&mut global, 1),
        vec![
            ActivationCall::GlobalSwitch { control: 1 },
            ActivationCall::ActivateNew { control: 1 },
        ]
    );
    // 切换：旧槽37 失活在前、全局写居中、新槽36 激活在后（体序转录）。
    assert_eq!(
        activate(&mut global, 2),
        vec![
            ActivationCall::DeactivateOld { control: 1 },
            ActivationCall::GlobalSwitch { control: 2 },
            ActivationCall::ActivateNew { control: 2 },
        ]
    );
    // this == 全局活动控件：无效果（FUN_6f09cfd0 门）。
    assert_eq!(activate(&mut global, 2), Vec::new());
    assert_eq!(global.current, Some(2));
}

/// ⑥ 槽66 可见性传播三分支 + 槽67 param 门二目标（事实⑤）。
#[test]
fn slot66_propagation_branches() {
    assert_eq!(
        propagate(0x10),
        vec![VisibilityPropagation::ChildVisible {
            child_index: 0,
            query_arg: 2,
        }]
    );
    assert_eq!(
        propagate(0x40),
        vec![VisibilityPropagation::ChildState {
            child_index: 1,
            gate_mask: 0x11, // 1|0x10
        }]
    );
    assert_eq!(propagate(0x20), vec![VisibilityPropagation::UnloadRefs]);
    // 证据位组合序（0x10→0x40→0x20）与无证据位零效果。
    assert_eq!(propagate(0x70).len(), 3);
    assert_eq!(propagate(0x8), Vec::new());
    // 父可见位对目标 = 槽 52/53（E-0059 命名族，E-0094 上冒同目标）。
    assert_eq!(PARENT_VISIBILITY_PAIR, (52, 53));
    // 槽67：param 门二目标体在档（门极性未在档，仅锚二体）。
    let bodies = war3::glue::evtchain::targets::SLOT67_PARAM_BODIES;
    assert_eq!(bodies.len(), 2);
    assert_ne!(bodies[0], bodies[1]);
}
