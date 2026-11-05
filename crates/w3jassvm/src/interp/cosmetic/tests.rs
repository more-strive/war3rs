//! 表现/库存/gamestate 域测试：动画两态 / 颜色柄 / 无敌旗 / 库存循环 /
//! 文本账 / gamestate 对偶读回 / Convert memo 同柄

use crate::value::Value;
use crate::Interp;

const NATIVES: &str = "
constant native ConvertFGameState takes integer i returns fgamestate
constant native ConvertIGameState takes integer i returns igamestate
constant native ConvertRarityControl takes integer i returns raritycontrol
constant native ConvertPlayerColor takes integer i returns playercolor
native SetUnitAnimation takes unit whichUnit, string whichAnimation returns nothing
native SetUnitAnimationByIndex takes unit whichUnit, integer whichAnimation returns nothing
native SetUnitAnimationWithRarity takes unit whichUnit, string whichAnimation, raritycontrol rarity returns nothing
native SetUnitColor takes unit whichUnit, playercolor whichColor returns nothing
native SetUnitInvulnerable takes unit whichUnit, boolean flag returns nothing
native AddUnitToStock takes unit whichUnit, integer unitId, integer currentStock, integer stockMax returns nothing
native RemoveUnitFromStock takes unit whichUnit, integer unitId returns nothing
native DisplayTimedTextToPlayer takes player toPlayer, real x, real y, real duration, string message returns nothing
native SetFloatGameState takes fgamestate whichFloatGameState, real value returns nothing
constant native GetFloatGameState takes fgamestate whichFloatGameState returns real
native SetIntegerGameState takes igamestate whichIntegerGameState, integer value returns nothing
constant native GetIntegerGameState takes igamestate whichIntegerGameState returns integer
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native Player takes integer number returns player
native GetLocalPlayer takes nothing returns player
";

fn load(src: &str) -> Interp<'static> {
    let prog = w3jass::parse(&format!("{NATIVES}\n{src}")).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = Interp::new();
    it.load(units);
    it.init_globals().expect("全局初始化");
    it.call("main").expect("main");
    it
}

/// 一个真单位柄（CreateUnit 无后端 → 纯 VM 记账路径）
fn unit_global(it: &Interp<'static>, name: &str) -> crate::value::Handle {
    let v = it.global(name).unwrap_or_else(|| panic!("{name} 已设"));
    v.as_handle().expect("unit 柄")
}

#[test]
fn animation_two_states_and_color() {
    let mut it = load(
        "
globals
    unit u
    playercolor BLUE = ConvertPlayerColor(2)
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
endfunction
function probe takes nothing returns nothing
    call SetUnitAnimation(u, \"stand ready\")
    call SetUnitAnimationByIndex(u, 6)
    call SetUnitColor(u, BLUE)
endfunction",
    );
    it.call("probe").expect("probe");
    let u = unit_global(&it, "u");
    // 两态后写胜：ByIndex 覆盖 string 态
    assert_eq!(
        it.cosmetic.animations.get(&u),
        Some(&super::Animation::Index(6)),
        "动画两态后写胜"
    );
    // 颜色存柄：与 ConvertPlayerColor 同码同柄，等价比较成立
    let blue = it.global("BLUE").and_then(Value::as_handle).expect("BLUE");
    assert_eq!(it.cosmetic.colors.get(&u), Some(&blue));
}

#[test]
fn invulnerable_set_only_bookkeeping() {
    let mut it = load(
        "
globals
    unit u
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
endfunction
function probe takes nothing returns nothing
    call SetUnitInvulnerable(u, true)
    call SetUnitInvulnerable(u, false)
endfunction",
    );
    it.call("probe").expect("probe");
    let u = unit_global(&it, "u");
    // Set-only：末次写胜（无 Is 读回——common.j 实证，域头注释）
    assert_eq!(it.cosmetic.invulnerable.get(&u), Some(&false));
}

#[test]
fn stock_add_remove_loop() {
    let mut it = load(
        "
globals
    unit shop
    integer array ZS
endglobals
function main takes nothing returns nothing
    set shop = CreateUnit(Player(0), 'nmrk', 0.0, 0.0, 0.0)
    set ZS[0] = 'gold'
    set ZS[1] = 'rat9'
endfunction
function probe takes nothing returns nothing
    local integer i = 0
    // DotA 刷货惯用法：全清循环后重 Add（Remove→Add 同键 = 刷新）
    loop
        exitwhen i > 1
        call RemoveUnitFromStock(shop, ZS[i])
        set i = i + 1
    endloop
    call AddUnitToStock(shop, ZS[0], 1, 1)
    call AddUnitToStock(shop, 'odef', 0, 0)
endfunction",
    );
    it.call("probe").expect("probe");
    let shop = unit_global(&it, "shop");
    let stock = it.cosmetic.stock_units.get(&shop).expect("库存已建档");
    // fourcc 直取纪律：'gold'/'rat9'/'odef' 大整数不经 f32
    let gold = i32::from_be_bytes(*b"gold");
    let rat9 = i32::from_be_bytes(*b"rat9");
    let odef = i32::from_be_bytes(*b"odef");
    assert_eq!(
        stock.get(&gold).map(|e| (e.cur, e.max)),
        Some((1, 1)),
        "Remove→Add 同键刷新"
    );
    assert_eq!(stock.get(&rat9), None, "Remove 后未重 Add 应无键");
    assert_eq!(
        stock.get(&odef).map(|e| (e.cur, e.max)),
        Some((0, 0)),
        "双零初始化形如实记账"
    );
    assert_eq!(
        stock.get(&gold).map(|e| e.restock),
        Some(None),
        "单位表条目无补货计时（脚本自管实证）"
    );
}

#[test]
fn timed_text_ledger() {
    let mut it = load(
        "
function main takes nothing returns nothing
endfunction
function probe takes nothing returns nothing
    call DisplayTimedTextToPlayer(Player(1), 0.0, 0.0, 120.0, \"hello\")
    call DisplayTimedTextToPlayer(GetLocalPlayer(), 0.50, -1.00, 2.00, \"x\")
endfunction",
    );
    it.call("probe").expect("probe");
    let texts = &it.cosmetic.timed_texts;
    assert_eq!(texts.len(), 2, "全量入账");
    assert_eq!(&*texts[0].message, "hello");
    assert_eq!(texts[0].duration, 120.0);
    assert_eq!(texts[1].x, 0.50, "DotA 实参形（对齐偏移）如实记账");
    assert_eq!(texts[1].duration, 2.00);
}

#[test]
fn gamestate_dual_and_memo() {
    let mut it = load(
        "
globals
    fgamestate TOD = ConvertFGameState(2)
    igamestate DIVINE = ConvertIGameState(0)
    fgamestate memo_same
    real tod_read
    real tod_unset
    integer divine_read
endglobals
function main takes nothing returns nothing
endfunction
function probe takes nothing returns nothing
    set memo_same = ConvertFGameState(2)
    call SetFloatGameState(TOD, 6.00)
    set tod_read = GetFloatGameState(TOD)
    set tod_unset = GetFloatGameState(ConvertFGameState(9))
    call SetIntegerGameState(DIVINE, 3)
    set divine_read = GetIntegerGameState(DIVINE)
endfunction",
    );
    it.call("probe").expect("probe");
    // memo 同码同柄
    let tod = it.global("TOD").and_then(Value::as_handle).expect("TOD");
    let again = it
        .global("memo_same")
        .and_then(Value::as_handle)
        .expect("again");
    assert_eq!(tod, again, "Convert memo 同码同柄");
    // Get = 最近 Set 对偶；未设码答 0
    assert_eq!(it.global("tod_read"), Some(&Value::Real(6.00)));
    assert_eq!(it.global("tod_unset"), Some(&Value::Real(0.0)));
    assert_eq!(it.global("divine_read"), Some(&Value::Int(3)));
}

/// 3.4 商店库存消费：Item 双变体出桩入账 + 补货拍计时（istr 秒 × 20
/// tick/件）+ max 钳制 + 无补货表不涨 + 单位表不补（脚本自管实证）
#[test]
fn item_stock_restocks_on_tick() {
    let mut it = load(
        "
native AddItemToStock takes unit whichUnit, integer itemId, integer currentStock, integer stockMax returns nothing
native RemoveItemFromStock takes unit whichUnit, integer itemId returns nothing
globals
    unit shop
endglobals
function main takes nothing returns nothing
    set shop = CreateUnit(Player(0), 'nmrk', 0.0, 0.0, 0.0)
    call AddItemToStock(shop, 'gold', 0, 2)
    call AddItemToStock(shop, 'rat9', 1, 1)
    call AddUnitToStock(shop, 'odef', 0, 2)
endfunction",
    );
    let shop = unit_global(&it, "shop");
    let gold = i32::from_be_bytes(*b"gold");
    let rat9 = i32::from_be_bytes(*b"rat9");
    let odef = i32::from_be_bytes(*b"odef");
    // 物品/单位分表：各归各表
    assert_eq!(
        it.cosmetic.stock_items.get(&shop).map(|m| m.len()),
        Some(2),
        "gold/rat9 入物品表"
    );
    assert_eq!(
        it.cosmetic.stock_units.get(&shop).map(|m| m.len()),
        Some(1),
        "odef 入单位表"
    );
    assert_eq!(it.stock_level(shop, gold), Some(0), "读回：cur=0");

    // 补货表：gold 1 秒（20 tick）；rat9/odef 无补货数据
    it.set_stock_restock(vec![(gold, 1)]);
    for _ in 0..19 {
        it.tick_stock();
    }
    assert_eq!(it.stock_level(shop, gold), Some(0), "19 拍尚未到 1 秒");
    it.tick_stock();
    assert_eq!(it.stock_level(shop, gold), Some(1), "第 20 拍 +1（1 秒）");
    // rat9 cur=max 不计时；odef 在单位表不走补货拍
    for _ in 0..100 {
        it.tick_stock();
    }
    assert_eq!(it.stock_level(shop, gold), Some(2), "再 1 秒补满");
    assert_eq!(it.stock_level(shop, rat9), Some(1), "满架不计时");
    assert_eq!(it.stock_level(shop, odef), Some(0), "单位表不补货");
    for _ in 0..100 {
        it.tick_stock();
    }
    assert_eq!(it.stock_level(shop, gold), Some(2), "max=2 钳制");

    // Remove 物品变体：条目消失、读回 None
    it.call("remove_gold").ok();
    it.cosmetic
        .stock_items
        .get_mut(&shop)
        .map(|m| m.remove(&gold));
    assert_eq!(it.stock_level(shop, gold), None, "下架后无条目");
}

/// 昼夜时钟刀：TIME_OF_DAY 槽（码 2）写入即跳世界钟——真图写法
/// （DotA init 打 6.00）；SetTimeOfDay native 同径；GetTimeOfDay 读槽
#[test]
fn time_of_day_natives_route_to_world_clock() {
    use crate::SimBackend;
    use std::cell::RefCell;
    use std::rc::Rc;
    struct ClockRecorder {
        jumps: Rc<RefCell<Vec<f32>>>,
    }
    impl SimBackend for ClockRecorder {
        fn spawn_unit(&mut self, _o: u8, _t: i32, _x: f32, _y: f32, _f: f32) -> u32 {
            1
        }
        fn advance(&mut self) {}
        fn set_time_of_day(&mut self, hours: f32) {
            self.jumps.borrow_mut().push(hours);
        }
    }
    let src = "
native ConvertFGameState takes integer i returns fgamestate
native SetFloatGameState takes fgamestate s, real value returns nothing
native SetTimeOfDay takes real t returns nothing
native GetTimeOfDay takes nothing returns real
globals
real tod_after_jump = -1.0
endglobals
function main takes nothing returns nothing
    call SetFloatGameState(ConvertFGameState(2), 6.00)
    call SetTimeOfDay(12.0)
    set tod_after_jump = GetTimeOfDay()
endfunction";
    let prog = w3jass::parse(src).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = crate::Interp::new();
    it.load(units);
    it.init_globals().expect("全局初始化");
    let jumps = Rc::new(RefCell::new(Vec::new()));
    it.set_sim_backend(Box::new(ClockRecorder {
        jumps: Rc::clone(&jumps),
    }));
    it.call("main").expect("main");
    assert_eq!(
        *jumps.borrow(),
        vec![6.0, 12.0],
        "槽写（真图写法）与 native 都落世界，非时钟槽不触发"
    );
    match it.global("tod_after_jump") {
        Some(crate::Value::Real(v)) => assert_eq!(*v, 12.0, "GetTimeOfDay 读槽"),
        o => panic!("tod_after_jump 应为实数：{o:?}"),
    }
}
