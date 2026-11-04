//! 2.6 会话槽→VM 运行时推导的胶水 e2e（合成零语料依赖）。
//!
//! 链路：w3server 会话台账（10 人 DotA 形状，含中途离座与认回）→
//! 码换算（`SlotState::from_code`——换算只值两张码表，落胶水点，
//! w3server 不依赖 VM，构建图不新增边）→ 既有宿主注入面 →
//! 读回 getter 逐 16 槽断言**无洞**；`SetPlayerController` 写侧回灌
//! 走观测面（vm 读回；server 所有权闸不消费，记档）。
//!
//! 生产 glue（组局刀把 w3net 馈线台账喂进脚本世界的 serve 泵）落地前，
//! 本测试锁的就是那段换算与注入协议的契约。

use w3jassvm::{Interp, PlayerControl, SlotState};
use w3server::{SessionSlots, VM_SLOTS};

const SRC: &str = "
native ConvertMapControl takes integer i returns mapcontrol
native SetPlayerController takes player whichPlayer, mapcontrol controlType returns nothing
native Player takes integer i returns player
globals
boolean dummy = false
endglobals
function markctrl takes nothing returns nothing
    call SetPlayerController(Player(3), ConvertMapControl(1))
endfunction
function main takes nothing returns nothing
endfunction
";

fn vm() -> Interp<'static> {
    let prog = w3jass::parse(SRC).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = Interp::new();
    it.load(units);
    it.init_globals().expect("全局初始化");
    it.call("main").expect("main");
    it
}

/// 台账布局整批注入 VM（组局刀 glue 的同款两行——协议在此锁死）
fn inject(it: &mut Interp<'_>, ledger: &SessionSlots) {
    for (slot, info) in ledger.layout().iter().enumerate() {
        it.set_player_slot_state(slot, SlotState::from_code(info.state));
        it.set_player_control(slot, PlayerControl::from_code(info.control));
    }
}

/// 10 人局无洞（容量 12）：0..=9 入座 PLAYING/USER、7 号离座 LEFT/USER、
/// 10/11 与 12..=15 EMPTY/NONE——16 槽读回逐槽有真值；
/// 认回后重推导重注入翻回 PLAYING（初始化参数纪律：重注入 = 又一次
/// 规范执行，不进 tick 哈希）
#[test]
fn ten_player_session_layout_flows_to_vm_with_no_holes() {
    let mut ledger = SessionSlots::new(12);
    for p in 0..=9 {
        ledger.mark_online(p);
    }
    ledger.mark_left(7); // 7 号中途离座（座保留）

    let mut it = vm();
    inject(&mut it, &ledger);

    for slot in 0..VM_SLOTS {
        let (want_state, want_control) = match slot {
            0..=9 if slot != 7 => (SlotState::Playing, PlayerControl::User),
            7 => (SlotState::Left, PlayerControl::User), // 离座翻 state 不翻 controller
            _ => (SlotState::Empty, PlayerControl::None),
        };
        assert_eq!(it.player_slot_state(slot), want_state, "槽 {slot} 状态无洞");
        assert_eq!(
            it.player_control(slot),
            want_control,
            "槽 {slot} 控制器无洞"
        );
    }

    // 同名认回：会话侧重推导 → VM 重注入，槽 7 翻回 PLAYING
    ledger.mark_online(7);
    inject(&mut it, &ledger);
    assert_eq!(
        it.player_slot_state(7),
        SlotState::Playing,
        "认回翻回 PLAYING"
    );

    // SetPlayerController 写侧回灌（观测面）：脚本写 → 宿主读回可见
    it.call("markctrl").expect("markctrl");
    assert_eq!(
        it.player_control(3),
        PlayerControl::Computer,
        "写侧回灌可见"
    );
    assert_eq!(
        it.player_slot_state(3),
        SlotState::Playing,
        "写 controller 不动 state"
    );
}
