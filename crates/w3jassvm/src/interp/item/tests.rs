//! item 域测试：实体读回 / 背包进出与槽序 / 掉落三态 / 旗标对

use crate::{Interp, ItemInfo, Value};

const NATIVES: &str = "
native Player takes integer number returns player
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native CreateItem takes integer itemid, real x, real y returns item
native RemoveItem takes item whichItem returns nothing
native SetItemPosition takes item i, real x, real y returns nothing
native GetItemTypeId takes item i returns integer
native GetItemX takes item i returns real
native GetItemY takes item i returns real
native GetItemPlayer takes item whichItem returns player
native SetItemPlayer takes item whichItem, player whichPlayer, boolean changeColor returns nothing
native GetItemCharges takes item whichItem returns integer
native SetItemCharges takes item whichItem, integer charges returns nothing
native GetItemUserData takes item whichItem returns integer
native SetItemUserData takes item whichItem, integer data returns nothing
native SetItemInvulnerable takes item whichItem, boolean flag returns nothing
native IsItemInvulnerable takes item whichItem returns boolean
native SetItemVisible takes item whichItem, boolean show returns nothing
native IsItemVisible takes item whichItem returns boolean
native IsItemOwned takes item whichItem returns boolean
native UnitInventorySize takes unit whichUnit returns integer
native UnitAddItem takes unit whichUnit, item whichItem returns boolean
native UnitAddItemById takes unit whichUnit, integer itemId returns item
native UnitAddItemToSlotById takes unit whichUnit, integer itemId, integer itemSlot returns boolean
native UnitRemoveItem takes unit whichUnit, item whichItem returns nothing
native UnitRemoveItemFromSlot takes unit whichUnit, integer itemSlot returns item
native UnitHasItem takes unit whichUnit, item whichItem returns boolean
native UnitItemInSlot takes unit whichUnit, integer itemSlot returns item
native UnitDropItemPoint takes unit whichUnit, item whichItem, real x, real y returns boolean
native UnitDropItemSlot takes unit whichUnit, item whichItem, integer slot returns boolean
native UnitDropItemTarget takes unit whichUnit, item whichItem, widget target returns boolean
native GetItemName takes item i returns string
native GetItemLevel takes item i returns integer
native GetItemType takes item i returns itemtype
constant native ConvertItemType takes integer i returns itemtype
native IsItemPowerup takes item i returns boolean
native IsItemSellable takes item i returns boolean
native IsItemIdPowerup takes integer itemId returns boolean
native IsItemIdSellable takes integer itemId returns boolean
native IsItemIdPawnable takes integer itemId returns boolean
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

fn int(it: &Interp<'_>, n: &str) -> i32 {
    match it.global(n) {
        Some(Value::Int(i)) => *i,
        o => panic!("{n} 应为整数，实际 {o:?}"),
    }
}

fn real(it: &Interp<'_>, n: &str) -> f32 {
    match it.global(n) {
        Some(Value::Real(v)) => *v,
        o => panic!("{n} 应为实数，实际 {o:?}"),
    }
}

fn bool(it: &Interp<'_>, n: &str) -> bool {
    match it.global(n) {
        Some(Value::Bool(b)) => *b,
        o => panic!("{n} 应为布尔，实际 {o:?}"),
    }
}

fn str_of(it: &Interp<'_>, n: &str) -> String {
    match it.global(n) {
        Some(Value::Str(s)) => s.to_string(),
        o => panic!("{n} 应为字符串，实际 {o:?}"),
    }
}

/// 实体读回 + 位置 + 归属 + 移除后空转
#[test]
fn entity_readback_and_removal() {
    let it = load(
        "
globals
item it0 = null
item it1 = null
integer tid = -1
real x0 = -1.0
real y0 = -1.0
real x1 = -1.0
boolean owned0 = true
boolean visible0 = false
boolean invul = false
integer charges = -1
integer udata = -1
integer tid_dead = -1
endglobals
function main takes nothing returns nothing
    set it0 = CreateItem('gold', 100.0, 200.0)
    set tid = GetItemTypeId(it0)
    set x0 = GetItemX(it0)
    set y0 = GetItemY(it0)
    call SetItemPosition(it0, 300.0, 400.0)
    set x1 = GetItemX(it0)
    set owned0 = IsItemOwned(it0)
    set visible0 = IsItemVisible(it0)
    call SetItemInvulnerable(it0, true)
    set invul = IsItemInvulnerable(it0)
    call SetItemCharges(it0, 3)
    set charges = GetItemCharges(it0)
    call SetItemUserData(it0, 77)
    set udata = GetItemUserData(it0)
    call RemoveItem(it0)
    set tid_dead = GetItemTypeId(it0)
    set it1 = CreateItem('ratf', 0.0, 0.0)
endfunction",
    );
    assert_eq!(
        int(&it, "tid"),
        i32::from_be_bytes(*b"gold"),
        "4CC 原样存取"
    );
    assert_eq!(real(&it, "x0"), 100.0);
    assert_eq!(real(&it, "y0"), 200.0);
    assert_eq!(real(&it, "x1"), 300.0);
    assert!(!bool(&it, "owned0"), "地面物品未持有");
    assert!(bool(&it, "visible0"), "默认可见");
    assert!(bool(&it, "invul"));
    assert_eq!(int(&it, "charges"), 3);
    assert_eq!(int(&it, "udata"), 77);
    assert_eq!(int(&it, "tid_dead"), 0, "移除后读回空转");
}

/// 背包：首空槽进包 / 槽读回 / 卸下落单位位 / 满包 / 指定槽
#[test]
fn inventory_slot_flow() {
    let it = load(
        "
globals
unit u = null
item a = null
item b = null
item c = null
boolean add1 = false
boolean add2 = false
boolean add3 = false
item slot0 = null
item slot1 = null
item slot2 = null
item removed1 = null
item after_remove1 = null
real dropx = -1.0
boolean has_b = false
item overflow = null
boolean to_slot3 = false
item slot3 = null
boolean to_occupied = false
integer size = -1
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'Hpal', 500.0, 600.0, 0.0)
    set size = UnitInventorySize(u)
    set a = CreateItem('gold', 0.0, 0.0)
    set b = CreateItem('wood', 0.0, 0.0)
    set c = CreateItem('ratf', 0.0, 0.0)
    set add1 = UnitAddItem(u, a)
    set add2 = UnitAddItem(u, b)
    set add3 = UnitAddItem(u, c)
    set slot0 = UnitItemInSlot(u, 0)
    set slot1 = UnitItemInSlot(u, 1)
    set slot2 = UnitItemInSlot(u, 2)
    set removed1 = UnitRemoveItemFromSlot(u, 1)
    set after_remove1 = UnitItemInSlot(u, 1)
    set dropx = GetItemX(b)
    set has_b = UnitHasItem(u, b)
    call UnitRemoveItem(u, b)
    set to_slot3 = UnitAddItemToSlotById(u, 'clar', 3)
    set slot3 = UnitItemInSlot(u, 3)
    set to_occupied = UnitAddItemToSlotById(u, 'ankh', 0)
    set overflow = UnitAddItemById(u, 'gemt')
endfunction",
    );
    assert_eq!(int(&it, "size"), 6, "InventorySize 恒 6（假设档）");
    assert!(bool(&it, "add1") && bool(&it, "add2") && bool(&it, "add3"));
    assert!(
        matches!((it.global("slot0"), it.global("a")), (Some(Value::Handle(x)), Some(Value::Handle(y))) if x == y),
        "首件进槽 0"
    );
    assert!(
        matches!((it.global("slot2"), it.global("c")), (Some(Value::Handle(x)), Some(Value::Handle(y))) if x == y),
        "第三件进槽 2"
    );
    assert!(
        matches!((it.global("removed1"), it.global("b")), (Some(Value::Handle(x)), Some(Value::Handle(y))) if x == y),
        "槽 1 卸下返回该物"
    );
    assert_eq!(it.global("after_remove1"), Some(&Value::Null), "槽 1 已空");
    assert_eq!(real(&it, "dropx"), 500.0, "卸下落到单位 x 位（假设档）");
    assert!(!bool(&it, "has_b"), "卸下后不再持有");
    assert!(bool(&it, "to_slot3"), "指定空槽进包");
    assert!(
        matches!(it.global("slot3"), Some(Value::Handle(_))),
        "槽 3 有物"
    );
    assert!(!bool(&it, "to_occupied"), "指定被占槽 false");
    assert!(
        it.global("overflow") != Some(&Value::Null),
        "包未满 ById 建即入"
    );
}

/// 掉落三态：点 / 槽内移动 / 目标单位位
#[test]
fn drop_semantics() {
    let it = load(
        "
globals
unit u = null
unit v = null
item a = null
item b = null
boolean dp = false
real px = -1.0
real py = -1.0
boolean held_a = true
item in1 = null
boolean mv = false
item in3 = null
item in1_after = null
boolean dt = false
real tx = -1.0
boolean mv_occupied = false
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'Hpal', 0.0, 0.0, 0.0)
    set v = CreateUnit(Player(1), 'Ofar', 900.0, 800.0, 0.0)
    set a = CreateItem('gold', 0.0, 0.0)
    set b = CreateItem('wood', 0.0, 0.0)
    call UnitAddItem(u, a)
    call UnitAddItem(u, b)
    set dp = UnitDropItemPoint(u, a, 111.0, 222.0)
    set px = GetItemX(a)
    set py = GetItemY(a)
    set held_a = UnitHasItem(u, a)
    set in1 = UnitItemInSlot(u, 1)
    set mv = UnitDropItemSlot(u, b, 3)
    set in3 = UnitItemInSlot(u, 3)
    set in1_after = UnitItemInSlot(u, 1)
    set dt = UnitDropItemTarget(u, b, v)
    set tx = GetItemX(b)
    call UnitAddItem(u, CreateItem('ratf', 0.0, 0.0))
    call UnitAddItem(u, CreateItem('ankh', 0.0, 0.0))
    set mv_occupied = UnitDropItemSlot(u, UnitItemInSlot(u, 0), 1)
endfunction",
    );
    assert!(bool(&it, "dp"));
    assert_eq!(real(&it, "px"), 111.0);
    assert_eq!(real(&it, "py"), 222.0);
    assert!(!bool(&it, "held_a"), "点掉后不再持有");
    assert!(
        matches!((it.global("in1"), it.global("b")), (Some(Value::Handle(x)), Some(Value::Handle(y))) if x == y),
        "b 仍在槽 1"
    );
    assert!(bool(&it, "mv"), "槽内移动到空槽");
    assert!(
        matches!((it.global("in3"), it.global("b")), (Some(Value::Handle(x)), Some(Value::Handle(y))) if x == y),
        "b 到槽 3"
    );
    assert_eq!(it.global("in1_after"), Some(&Value::Null), "槽 1 已空");
    assert!(bool(&it, "dt"));
    assert_eq!(real(&it, "tx"), 900.0, "目标掉落落目标单位 x 位");
    assert!(
        !bool(&it, "mv_occupied"),
        "移到他人占用槽 false（无交换，假设档）"
    );
}

// ---------------------------------------------------------------------------
// 枚举面（五十四刀）：EnumItemsInRect + GetFilterItem/GetEnumItem 上下文
// ---------------------------------------------------------------------------

const ENUM_SCRIPT: &str = "
native Rect takes real minx, real miny, real maxx, real maxy returns rect
native Condition takes code func returns boolexpr
native CreateItem takes integer itemid, real x, real y returns item
native EnumItemsInRect takes rect r, boolexpr filter, code actionFunc returns nothing
native GetFilterItem takes nothing returns item
native GetEnumItem takes nothing returns item
native GetItemX takes item i returns real
native GetItemTypeId takes item i returns integer
native UnitAddItem takes unit whichUnit, item whichItem returns boolean
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native Player takes integer number returns player
globals
integer visited = 0
real last_x = -1.0
integer last_type = 0
integer filter_seen = 0
endglobals
function FilterX takes nothing returns boolean
    set filter_seen = filter_seen + 1
    return GetItemX(GetFilterItem()) > 200.0
endfunction
function OnItem takes nothing returns nothing
    set visited = visited + 1
    set last_x = GetItemX(GetEnumItem())
    set last_type = GetItemTypeId(GetEnumItem())
endfunction
function main takes nothing returns nothing
    call CreateItem('gold', 100.0, 100.0)
    call CreateItem('rat9', 300.0, 150.0)
    call CreateItem('klmm', 400.0, 50.0)
    call EnumItemsInRect(Rect(0.0, 0.0, 1000.0, 1000.0), Condition(function FilterX), function OnItem)
endfunction";

/// 矩形内活物品逐个：filter 内 GetFilterItem 可见（x>200 门）、动作内
/// GetEnumItem 可见；圈外物品不进候选
#[test]
fn enum_items_in_rect_filters_and_visits() {
    let it = load(ENUM_SCRIPT);
    assert_eq!(int(&it, "visited"), 2, "两个 x>200 的圈内地物品");
    assert_eq!(real(&it, "last_x"), 400.0, "创建序遍历，最后一个是 klmm");
    assert_eq!(
        int(&it, "last_type"),
        i32::from_be_bytes(*b"klmm"),
        "GetEnumItem 拿到当前候选"
    );
    assert_eq!(
        int(&it, "filter_seen"),
        3,
        "三个圈内候选都过过滤（含被拒的）"
    );
}

const HELD_SCRIPT: &str = "
native Rect takes real minx, real miny, real maxx, real maxy returns rect
native Condition takes code func returns boolexpr
native CreateItem takes integer itemid, real x, real y returns item
native EnumItemsInRect takes rect r, boylexpr filter, code actionFunc returns nothing
native GetEnumItem takes nothing returns item
native GetItemTypeId takes item i returns integer
native UnitAddItem takes unit whichUnit, item whichItem returns boolean
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
native Player takes integer number returns player
globals
integer visited = 0
integer last_type = 0
endglobals
function Always takes nothing returns boolean
    return true
endfunction
function OnItem takes nothing returns nothing
    set visited = visited + 1
    set last_type = GetItemTypeId(GetEnumItem())
endfunction
function main takes nothing returns nothing
    local unit u = CreateUnit(Player(0), 'Hpal', 0.0, 0.0, 0.0)
    local item held = CreateItem('gold', 100.0, 100.0)
    call CreateItem('rat9', 300.0, 150.0)
    call UnitAddItem(u, held)
    call EnumItemsInRect(Rect(0.0, 0.0, 1000.0, 1000.0), Condition(function Always), function OnItem)
endfunction";

/// 在包物品不参与枚举（引擎口径：Enum 只扫地面——假设档记 item.rs）
#[test]
fn held_items_do_not_enter_enum() {
    let it = load(HELD_SCRIPT);
    assert_eq!(int(&it, "visited"), 1, "只剩地面那件");
    assert_eq!(
        int(&it, "last_type"),
        i32::from_be_bytes(*b"rat9"),
        "被拾起的 gold 不在候选"
    );
}

/// item 名册消费（3.4 ItemData 接线）：GetItemName/Level/Type 走注入名册，
/// IsItem(Powerup|Sellable) 按实体 4CC、IsItemId 族直接按 4CC；
/// 未知 4CC → 空名/0/**ITEM_TYPE_UNKNOWN(7)**（1.27 实证码序——
/// 旧 0 值桩在真码表里其实是 PERMANENT）
#[test]
fn catalog_feeds_name_level_type_and_flags() {
    let mut it = load(
        "
globals
    string claw_name
    string unknown_name
    integer claw_level
    boolean claw_is_misc
    boolean unknown_is_unknown
    boolean gold_is_powerup
    boolean rat9_sellable
    boolean rat9_id_pawnable
    boolean unknown_id_sellable
endglobals
function probe takes nothing returns nothing
    local item claw = CreateItem('rat9', 0.0, 0.0)
    local item bag = CreateItem('xxxx', 1.0, 1.0)
    set claw_name = GetItemName(claw)
    set claw_level = GetItemLevel(claw)
    set unknown_name = GetItemName(bag)
    set claw_is_misc = (GetItemType(claw) == ConvertItemType(6))
    set unknown_is_unknown = (GetItemType(bag) == ConvertItemType(7))
    set gold_is_powerup = IsItemPowerup(CreateItem('gold', 0.0, 0.0))
    set rat9_sellable = IsItemSellable(claw)
    set rat9_id_pawnable = IsItemIdPawnable('rat9')
    set unknown_id_sellable = IsItemIdSellable('xxxx')
endfunction
function main takes nothing returns nothing
endfunction",
    );
    let cc = |t: &str| u32::from_be_bytes(t.as_bytes().try_into().unwrap()) as i32;
    it.set_item_catalog(vec![
        (
            cc("rat9"),
            ItemInfo {
                name: Some("Claws of Attack +9".into()),
                level: 3,
                item_type: 6, // MISCELLANEOUS
                sellable: false,
                pawnable: true,
                ..Default::default()
            },
        ),
        (
            cc("gold"),
            ItemInfo {
                name: Some("Gold Coins".into()),
                item_type: 2, // POWERUP
                powerup: true,
                ..Default::default()
            },
        ),
    ]);
    it.call("probe").expect("probe");
    assert_eq!(str_of(&it, "claw_name"), "Claws of Attack +9");
    assert_eq!(int(&it, "claw_level"), 3);
    assert!(
        bool(&it, "claw_is_misc"),
        "== ConvertItemType(6) 惯用法成立"
    );
    assert!(
        bool(&it, "unknown_is_unknown"),
        "未知 4CC → ITEM_TYPE_UNKNOWN(7)"
    );
    assert_eq!(str_of(&it, "unknown_name"), "", "未知 4CC → 空名");
    assert!(bool(&it, "gold_is_powerup"));
    assert!(
        !bool(&it, "rat9_sellable"),
        "名册旗标如实（sellable=false）"
    );
    assert!(bool(&it, "rat9_id_pawnable"));
    assert!(!bool(&it, "unknown_id_sellable"));
}

/// 第一百八十六刀：物品授予的技能码在拾取/丢弃时**整表**同步给后端
/// （装备加成消费面的输入）。原版语义：装备期间生效、卸下即失效——
/// 故走独立钩子而非学/忘事件（同一码可能既在技能册又由物品授予）。
#[test]
fn item_abilities_sync_to_backend_on_pickup_and_drop() {
    use std::cell::RefCell;
    use std::rc::Rc;

    type Log = Rc<RefCell<Vec<(u32, Vec<i32>)>>>;

    struct Rec {
        log: Log,
    }
    impl crate::SimBackend for Rec {
        fn spawn_unit(&mut self, _owner: u8, _typeid: i32, _x: f32, _y: f32, _face: f32) -> u32 {
            42
        }
        fn advance(&mut self) {}
        fn unit_item_abilities(&mut self, world: u32, abilities: &[i32]) {
            self.log.borrow_mut().push((world, abilities.to_vec()));
        }
    }

    let src = "
native UnitAddItemById takes unit whichUnit, integer itemId returns item
native UnitRemoveItem takes unit whichUnit, item whichItem returns nothing
function main takes nothing returns nothing
    local unit u = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    local item i = UnitAddItemById(u, 'I05Z')
    call UnitRemoveItem(u, i)
endfunction";
    let prog = w3jass::parse(&format!("{NATIVES}\n{src}")).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = Interp::new();
    it.load(units);
    it.init_globals().expect("全局初始化");
    let cc = |t: &str| u32::from_be_bytes(t.as_bytes().try_into().unwrap()) as i32;
    it.set_item_catalog(vec![(
        cc("I05Z"),
        ItemInfo {
            // 图内速度之靴 A05U/A1HE 双能力（AIms + 护甲族）——只有 AIms
            // 会被桥读成移速；这里断言的是「码表原样送达」，语义门在桥
            ability_ids: vec![cc("A05U"), cc("A1HE")],
            ..Default::default()
        },
    )]);
    let log = Rc::new(RefCell::new(Vec::new()));
    it.set_sim_backend(Box::new(Rec {
        log: Rc::clone(&log),
    }));
    it.call("main").expect("main");

    let log = log.borrow();
    assert_eq!(log.len(), 2, "拾取 + 丢弃各一次同步：{log:?}");
    assert_eq!(log[0].0, 42, "世界 id 来自后端 spawn");
    assert_eq!(
        log[0].1,
        vec![cc("A05U"), cc("A1HE")],
        "拾取：整表（去重、首现序）"
    );
    assert!(log[1].1.is_empty(), "丢弃：空表 = 卸下即失效");
}

/// 第二百零二刀：三围装备层分臂——拾取 `AIab` 族物品后 GetHeroAgi 的
/// includeBonuses **分臂**（true=基值+装备层、false=纯基值——原版语义
/// 首次分层兑现），卸下整表归零；移速类物品不触发三围点火（差量门）
#[test]
fn equip_attribute_layer_arms_split() {
    use std::cell::RefCell;
    use std::rc::Rc;

    type Log = Rc<RefCell<Vec<(f32, f32, f32)>>>;

    struct Rec {
        stats: Log,
    }
    impl crate::SimBackend for Rec {
        fn spawn_unit(&mut self, _owner: u8, _typeid: i32, _x: f32, _y: f32, _face: f32) -> u32 {
            7
        }
        fn advance(&mut self) {}
        fn unit_item_abilities(&mut self, _world: u32, _abilities: &[i32]) {}
        fn hero_stats_changed(
            &mut self,
            _world: u32,
            _typeid: i32,
            str_v: f32,
            agi_v: f32,
            int_v: f32,
        ) -> Option<(f32, f32)> {
            self.stats.borrow_mut().push((str_v, agi_v, int_v));
            None
        }
    }

    let src = "
native GetHeroAgi takes unit whichHero, boolean includeBonuses returns integer
native SetHeroAgi takes unit whichHero, integer newValue returns nothing
function main takes nothing returns nothing
    local unit u = CreateUnit(Player(0), 'Hpal', 0.0, 0.0, 0.0)
    local item agi_item = UnitAddItemById(u, 'I04A')
    local item spd_item = UnitAddItemById(u, 'I05Z')
    set agi_with = GetHeroAgi(u, true)
    set agi_base = GetHeroAgi(u, false)
    call UnitRemoveItem(u, agi_item)
    set agi_dropped = GetHeroAgi(u, true)
    call UnitRemoveItem(u, spd_item)
    set agi_all_dropped = GetHeroAgi(u, true)
endfunction";
    let globals = "
integer agi_with = -1
integer agi_base = -1
integer agi_dropped = -1
integer agi_all_dropped = -1";
    let prog = w3jass::parse(&format!("{NATIVES}\n{src}")).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = Interp::new();
    // globals 注入：直接在 main 前后不好插——用独立全局段程序
    let prog_g = w3jass::parse(&format!(
        "globals\n{globals}\nendglobals\nfunction dummy takes nothing returns nothing\nendfunction"
    ))
    .expect("全局段语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![units[0].clone(), prog_g]));
    let _ = units;
    it.load(units);
    it.init_globals().expect("全局初始化");
    let cc = |t: &str| u32::from_be_bytes(t.as_bytes().try_into().unwrap()) as i32;
    it.set_item_catalog(vec![
        (
            cc("I04A"),
            ItemInfo {
                attr_agi: 25, // A04D 敏+25（真图锚）
                ..Default::default()
            },
        ),
        (
            cc("I05Z"),
            ItemInfo {
                ability_ids: vec![cc("A05U")], // 移速鞋——三围全零
                ..Default::default()
            },
        ),
    ]);
    let log = Rc::new(RefCell::new(Vec::new()));
    it.set_sim_backend(Box::new(Rec {
        stats: Rc::clone(&log),
    }));
    // 基值锚定：建档 + SetHeroAgi(20)（触发一次 stats_changed 20）
    it.call("dummy").ok();
    it.call("main").expect("main");

    let g = |name: &str| match it.global(name) {
        Some(Value::Int(v)) => *v,
        g => panic!("{name} 应为整数：{g:?}"),
    };
    // 未 SetHeroAgi 前基值 0：装备层 +25 → true=25 / false=0
    assert_eq!(g("agi_with"), 25, "includeBonuses=true 含装备层");
    assert_eq!(g("agi_base"), 0, "includeBonuses=false 纯基值");
    assert_eq!(g("agi_dropped"), 0, "卸下归零（I05Z 三围为零）");
    assert_eq!(g("agi_all_dropped"), 0, "移速件卸下不再点火/不变");

    // 派生链点火：拾取三围件（合成 (0,25,0)）+ 卸下回零各 1 次；移速件
    // 拾取/卸下都 +0（三围差量零——差量门）
    let log = log.borrow();
    assert_eq!(
        log.len(),
        2,
        "差量门：移速件不点火，三围件双向各一次：{log:?}"
    );
    assert_eq!(log[0], (0.0, 25.0, 0.0), "合成三围传世界（基值0+装备25）");
    assert_eq!(log[1], (0.0, 0.0, 0.0), "卸下回零（世界派生回退）");
}

/// 耗尽移除（引擎同构——311「1→0 保留」假设档随刀翻案）：充能物品扣
/// 到 0 即离包（get 过滤族全消失：UnitHasItem/UnitItemInSlot/读回）；
/// 无充能概念（charges=0）扣之不动仍在包
#[test]
fn charge_exhaustion_removes_entry_and_zero_charge_items_immune() {
    let mut it = load(
        "
globals
unit u = null
item charged = null
item plain = null
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    set charged = UnitAddItemById(u, 'stwp')
    call SetItemCharges(charged, 2)
    set plain = UnitAddItemById(u, 'ratf')
endfunction",
    );
    let u = it.global("u").and_then(Value::as_handle).unwrap();
    let charged = it.global("charged").and_then(Value::as_handle).unwrap();
    let plain = it.global("plain").and_then(Value::as_handle).unwrap();
    // 2→1：未耗尽仍在包
    assert_eq!(it.item.consume_charge_at(u, 0), Some(1));
    assert!(it.item.get(charged).is_some(), "1 充能仍在包");
    // 1→0：耗尽移除——句柄读回如实消失（GetItemCharges 答已 0 同码）
    assert_eq!(it.item.consume_charge_at(u, 0), Some(0));
    assert!(it.item.get(charged).is_none(), "0 充能条目离包");
    // 槽已空：同槽再扣答 None（空/非此 holder 槽同码）
    assert_eq!(it.item.consume_charge_at(u, 0), None);
    // 无充能概念（charges=0）扣之不动：plain 不随扣消失
    assert_eq!(it.item.consume_charge_at(u, 1), Some(0));
    assert!(it.item.get(plain).is_some(), "无充能物品不随扣消失");
}

/// 槽位交换（S6 物品拖拽·服务侧半边）：换位/移空/双空拒/同槽幂等/界外拒；
/// 同单位槽位变化零码表重算（码表按 holder 过滤与槽位无关——结构性事实，
/// 断言止于记账面）
#[test]
fn engine_swap_item_slots_semantics() {
    let mut it = load(
        "
globals
unit u = null
item a = null
item b = null
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'Hpal', 500.0, 600.0, 0.0)
    set a = CreateItem('gold', 0.0, 0.0)
    set b = CreateItem('wood', 0.0, 0.0)
    call UnitAddItem(u, a)
    call UnitAddItem(u, b)
endfunction",
    );
    let u = it.global("u").and_then(Value::as_handle).unwrap();
    let a = it.global("a").and_then(Value::as_handle).unwrap();
    let b = it.global("b").and_then(Value::as_handle).unwrap();
    let gold = i32::from_be_bytes(*b"gold");
    let wood = i32::from_be_bytes(*b"wood");
    // 前置：a 槽 0、b 槽 1（inventory_of 建档序 = a, b）
    assert_eq!(it.item.inventory_of(u), vec![(0, gold, 0), (1, wood, 0)]);
    // 换位：槽 0 ↔ 槽 1（建档序不变，槽位对调）
    assert!(it.engine_swap_item_slots(u, 0, 1).unwrap());
    assert_eq!(
        it.item.inventory_of(u),
        vec![(1, gold, 0), (0, wood, 0)],
        "两槽记账对调"
    );
    // 移空：b（现槽 0）移到槽 2
    assert!(it.engine_swap_item_slots(u, 0, 2).unwrap());
    assert_eq!(
        it.item.inventory_of(u),
        vec![(1, gold, 0), (2, wood, 0)],
        "有物槽 → 空槽 = 移动"
    );
    // 同槽幂等（拖回原格 no-op）
    assert!(it.engine_swap_item_slots(u, 1, 1).unwrap());
    assert_eq!(it.item.inventory_of(u), vec![(1, gold, 0), (2, wood, 0)]);
    // 双空：拒（客户端可分辨的拒绝类）
    assert!(!it.engine_swap_item_slots(u, 3, 4).unwrap());
    // 界外：拒
    assert!(!it.engine_swap_item_slots(u, 0, 6).unwrap());
    assert!(!it.engine_swap_item_slots(u, 255, 0).unwrap());
    // 记账未被拒令扰动
    assert_eq!(it.item.inventory_of(u), vec![(1, gold, 0), (2, wood, 0)]);
    let _ = (a, b);
}

/// 丢弃落地（S6 物品拖拽·服务侧半边）：有物落地到单位位/droppable 闸
/// 拒/空槽拒/离包后地面表可见（拾取令族的同一 id 空间）
#[test]
fn engine_drop_item_semantics() {
    let mut it = load(
        "
globals
unit u = null
item a = null
item b = null
endglobals
function main takes nothing returns nothing
    set u = CreateUnit(Player(0), 'Hpal', 500.0, 600.0, 0.0)
    set a = CreateItem('gold', 0.0, 0.0)
    set b = CreateItem('wood', 0.0, 0.0)
    call UnitAddItem(u, a)
    call UnitAddItem(u, b)
    call SetItemDroppable(b, false)
endfunction",
    );
    let u = it.global("u").and_then(Value::as_handle).unwrap();
    let a = it.global("a").and_then(Value::as_handle).unwrap();
    let b = it.global("b").and_then(Value::as_handle).unwrap();
    let wood = i32::from_be_bytes(*b"wood");
    // droppable 物丢弃：落地坐标 = 单位位（VM 记账）
    assert!(it.engine_drop_item(u, 0).unwrap());
    assert_eq!(it.item.inventory_of(u), vec![(1, wood, 0)], "槽 0 已空");
    assert_eq!(
        it.item.ground_pos_of(a.0),
        Some((500.0, 600.0)),
        "落到单位位"
    );
    // 空槽再丢：拒
    assert!(!it.engine_drop_item(u, 0).unwrap());
    // 锁定物（SetItemDroppable false）：拒且仍在包
    assert!(!it.engine_drop_item(u, 1).unwrap());
    assert_eq!(it.item.inventory_of(u), vec![(1, wood, 0)]);
    assert!(it.item.ground_pos_of(b.0).is_none(), "未落地");
    // 界外槽：同码拒
    assert!(!it.engine_drop_item(u, 9).unwrap());
}
