//! 玩家域测试：经济状态槽 / 有向结盟与关系判据 / 队伍颜色名字 /
//! Convert memo 同柄性 / 防御面

use crate::{Interp, Value};

const NATIVES: &str = "
constant native ConvertPlayerState takes integer i returns playerstate
constant native ConvertAllianceType takes integer i returns alliancetype
constant native ConvertPlayerColor takes integer i returns playercolor
constant native ConvertPlayerSlotState takes integer i returns playerslotstate
constant native GetPlayerState takes player whichPlayer, playerstate whichPlayerState returns integer
native SetPlayerState takes player whichPlayer, playerstate whichPlayerState, integer value returns nothing
native GetPlayerAlliance takes player sourcePlayer, player otherPlayer, alliancetype whichAllianceSetting returns boolean
native SetPlayerAlliance takes player sourcePlayer, player otherPlayer, alliancetype whichAllianceSetting, boolean value returns nothing
constant native IsPlayerAlly takes player whichPlayer, player otherPlayer returns boolean
constant native IsPlayerEnemy takes player whichPlayer, player otherPlayer returns boolean
constant native IsUnitAlly takes unit whichUnit, player whichPlayer returns boolean
constant native IsUnitEnemy takes unit whichUnit, player whichPlayer returns boolean
native GetPlayerTeam takes player whichPlayer returns integer
native GetPlayerId takes player whichPlayer returns integer
native SetPlayerTeam takes player whichPlayer, integer whichTeam returns nothing
native GetPlayerColor takes player whichPlayer returns playercolor
native SetPlayerColor takes player whichPlayer, playercolor color returns nothing
native GetPlayerSlotState takes player whichPlayer returns playerslotstate
native GetPlayerName takes player whichPlayer returns string
native SetPlayerName takes player whichPlayer, string name returns nothing
native SetPlayerAbilityAvailable takes player whichPlayer, integer abilid, boolean avail returns nothing
constant native GetOwningPlayer takes unit whichUnit returns player
native Player takes integer number returns player
constant native GetLocalPlayer takes nothing returns player
native GetRandomInt takes integer low, integer high returns integer
native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit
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

fn flag(it: &Interp<'_>, n: &str) -> bool {
    matches!(it.global(n), Some(Value::Bool(true)))
}

fn str_of(it: &Interp<'_>, n: &str) -> String {
    match it.global(n) {
        Some(Value::Str(s)) => s.to_string(),
        o => panic!("{n} 应为字符串，实际 {o:?}"),
    }
}

/// 经济状态槽：DotA 开局惯用法（SetPlayerState(GOLD, 4375/人数)）+
/// OBSERVER 默认 0（非观察者分支恰合 12 人局）
#[test]
fn gold_economy_roundtrip() {
    let it = load(
        "
globals
playerstate PS_GOLD = null
playerstate PS_OBS = null
integer gold = -1
integer obs = -1
endglobals
function main takes nothing returns nothing
    set PS_GOLD = ConvertPlayerState(1)
    set PS_OBS = ConvertPlayerState(11)
    call SetPlayerState(Player(3), PS_GOLD, 875)
    set gold = GetPlayerState(Player(3), PS_GOLD)
    set obs = GetPlayerState(Player(3), PS_OBS)
endfunction",
    );
    assert_eq!(int(&it, "gold"), 875, "经济槽写读回路（开局金币）");
    assert_eq!(int(&it, "obs"), 0, "OBSERVER 默认 0（非观察者）");
}

/// 有向结盟：source→target 的 PASSIVE 位；自身恒 ally；方向不对称
#[test]
fn directed_alliance_and_relation_queries() {
    let it = load(
        "
globals
alliancetype AL_PASSIVE = null
alliancetype AL_VISION = null
boolean a_to_b = false
boolean b_to_a = true
boolean self_ally = false
boolean a_enemy_b = true
boolean b_enemy_a = false
boolean vision_set = false
endglobals
function main takes nothing returns nothing
    set AL_PASSIVE = ConvertAllianceType(0)
    set AL_VISION = ConvertAllianceType(5)
    call SetPlayerAlliance(Player(0), Player(6), AL_PASSIVE, true)
    call SetPlayerAlliance(Player(0), Player(6), AL_VISION, true)
    set a_to_b = IsPlayerAlly(Player(0), Player(6))
    set b_to_a = IsPlayerAlly(Player(6), Player(0))
    set self_ally = IsPlayerAlly(Player(4), Player(4))
    set a_enemy_b = IsPlayerEnemy(Player(0), Player(6))
    set b_enemy_a = IsPlayerEnemy(Player(6), Player(0))
    set vision_set = GetPlayerAlliance(Player(0), Player(6), AL_VISION)
endfunction",
    );
    assert!(flag(&it, "a_to_b"), "单向铺设后 a 视角 b 是盟友");
    assert!(!flag(&it, "b_to_a"), "反方向未铺 = 不是（有向性）");
    assert!(flag(&it, "self_ally"), "自身恒 ally");
    assert!(!flag(&it, "a_enemy_b"), "enemy = !ally");
    assert!(flag(&it, "b_enemy_a"), "反方向是敌");
    assert!(flag(&it, "vision_set"), "非 PASSIVE 位按码独立存取");
}

/// 单位关系判据走归属：IsUnitAlly/IsUnitEnemy = owner 视角
#[test]
fn unit_relation_via_owner() {
    let it = load(
        "
globals
alliancetype AL_PASSIVE = null
boolean sent_creep_ally_sent = false
boolean sent_creep_enemy_scourge = false
boolean scourge_creep_ally_scourge = false
boolean scourge_creep_enemy_sent = true
endglobals
function main takes nothing returns nothing
    local unit su = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    local unit cu = CreateUnit(Player(6), 'hfoo', 0.0, 0.0, 0.0)
    set AL_PASSIVE = ConvertAllianceType(0)
    call SetPlayerAlliance(Player(0), Player(0), AL_PASSIVE, true)
    call SetPlayerAlliance(Player(6), Player(6), AL_PASSIVE, true)
    set sent_creep_ally_sent = IsUnitAlly(su, Player(0))
    set sent_creep_enemy_scourge = IsUnitEnemy(su, Player(6))
    set scourge_creep_ally_scourge = IsUnitAlly(cu, Player(6))
    set scourge_creep_enemy_sent = IsUnitEnemy(cu, Player(0))
endfunction",
    );
    assert!(flag(&it, "sent_creep_ally_sent"), "己方兵对己方 = 盟");
    assert!(flag(&it, "sent_creep_enemy_scourge"), "己方兵对敌方 = 敌");
    assert!(flag(&it, "scourge_creep_ally_scourge"), "敌方兵对己 = 盟");
    assert!(flag(&it, "scourge_creep_enemy_sent"), "敌方兵对对方 = 敌");
}

/// 队伍/颜色/名字/槽位：Set/Get 回路 + **memo 同柄**
/// （GetPlayerColor==PLAYER_COLOR_BLUE 惯用法的成立条件）
#[test]
fn team_color_name_and_memo_identity() {
    let it = load(
        "
globals
playercolor PC_BLUE = null
playercolor PC_RED = null
integer team = -1
boolean color_ok = false
boolean color_default_ok = false
boolean slot_ok = false
string name = \"\"
endglobals
function main takes nothing returns nothing
    set PC_BLUE = ConvertPlayerColor(1)
    set PC_RED = ConvertPlayerColor(0)
    call SetPlayerTeam(Player(5), 1)
    set team = GetPlayerTeam(Player(5))
    call SetPlayerColor(Player(5), PC_BLUE)
    set color_ok = GetPlayerColor(Player(5)) == PC_BLUE
    set color_default_ok = GetPlayerColor(Player(0)) == PC_RED
    set slot_ok = GetPlayerSlotState(Player(2)) == ConvertPlayerSlotState(1)
    call SetPlayerName(Player(5), \"Scourge\")
    set name = GetPlayerName(Player(5))
endfunction",
    );
    assert_eq!(int(&it, "team"), 1, "队伍写读回路");
    assert!(
        flag(&it, "color_ok"),
        "SetPlayerColor 后回常量本体（memo 同柄）"
    );
    assert!(
        flag(&it, "color_default_ok"),
        "默认颜色 = 槽号（p0 默认 RED 同柄）"
    );
    assert!(flag(&it, "slot_ok"), "槽位默认 PLAYING 且 memo 同柄");
    assert_eq!(str_of(&it, "name"), "Scourge", "名字写读回路");
}

/// Convert memo 同码同柄 + 防御面：越界状态码读 0 写弃、
/// null 玩家零值、技能可用性记账不炸
#[test]
fn memo_same_handle_and_defensive_edges() {
    let it = load(
        "
globals
playerstate PS_GOLD = null
playerstate PS_GOLD2 = null
playerstate PS_WEIRD = null
boolean same_handle = false
integer weird_read = 7
integer null_read = 7
boolean null_ally = true
endglobals
function main takes nothing returns nothing
    set PS_GOLD = ConvertPlayerState(1)
    set PS_GOLD2 = ConvertPlayerState(1)
    set PS_WEIRD = ConvertPlayerState(99)
    set same_handle = PS_GOLD == PS_GOLD2
    call SetPlayerState(Player(0), PS_WEIRD, 500)
    set weird_read = GetPlayerState(Player(0), PS_WEIRD)
    set null_read = GetPlayerState(null, PS_GOLD)
    set null_ally = IsPlayerAlly(null, Player(0))
    call SetPlayerAbilityAvailable(Player(0), 'A000', false)
    call SetPlayerAbilityAvailable(Player(0), 'A000', true)
    call SetPlayerAbilityAvailable(Player(9), 'A001', false)
endfunction",
    );
    assert!(flag(&it, "same_handle"), "同码同柄（== 惯用法根基）");
    assert_eq!(int(&it, "weird_read"), 0, "越界码读 0");
    assert_eq!(int(&it, "null_read"), 0, "null 玩家读 0");
    assert!(!flag(&it, "null_ally"), "null 玩家关系判据 false");
}

// ———— 第二十七刀：GetLocalPlayer 规范视点槽（ADR-0009） ————

/// 默认视点 = Player(0)；桩时代恒 Player(0) 的行为在未注入时保持不变
#[test]
fn local_player_defaults_to_slot_zero() {
    let it = load(
        "
globals
boolean is_p0 = false
boolean is_p1 = true
endglobals
function main takes nothing returns nothing
    set is_p0 = GetLocalPlayer() == Player(0)
    set is_p1 = GetLocalPlayer() == Player(1)
endfunction",
    );
    assert!(flag(&it, "is_p0"), "默认视点槽 0");
    assert!(!flag(&it, "is_p1"), "未注入时非 0 槽不命中");
}

/// 宿主切换视点：==Player(N) 惯用法成立；宿主同步门形状（门内记账）
/// 随视点点火/静默；同一 VM 生命周期内可再换
#[test]
fn local_player_switches_by_host() {
    let mut it = load(
        "
globals
boolean is_p3 = false
integer fires = 0
endglobals
function probe takes nothing returns nothing
    set is_p3 = GetLocalPlayer() == Player(3)
    if GetLocalPlayer() == Player(3) then
        set fires = fires + 1
    endif
endfunction
function main takes nothing returns nothing
endfunction",
    );
    it.set_local_player(3);
    it.call("probe").expect("probe");
    assert!(flag(&it, "is_p3"), "注入槽 3 后 ==Player(3) 成立");
    assert_eq!(int(&it, "fires"), 1, "宿主同步门形状：门内分支点火");
    it.set_local_player(0);
    it.call("probe").expect("probe 二跑");
    assert!(!flag(&it, "is_p3"), "换回槽 0 后不命中");
    assert_eq!(int(&it, "fires"), 1, "非视点门静默（计数不再增长）");
}

/// 越界钳位：999 → 末位有效槽 15
#[test]
fn local_player_clamps_to_valid_slots() {
    let mut it = load(
        "
globals
boolean is_p15 = false
endglobals
function probe takes nothing returns nothing
    set is_p15 = GetLocalPlayer() == Player(15)
endfunction
function main takes nothing returns nothing
endfunction",
    );
    it.set_local_player(999);
    it.call("probe").expect("probe");
    assert!(flag(&it, "is_p15"), "越界槽钳到 15");
}

/// 确定性：视点槽是初始化参数——同配置双跑逐值相同（混入 RNG 证明
/// 视点不扰动种子流）
#[test]
fn local_player_deterministic_double_run() {
    let src = "
globals
integer mark = 0
endglobals
function probe takes nothing returns nothing
    if GetLocalPlayer() == Player(1) then
        set mark = mark * 10 + 1
    else
        set mark = mark * 10 + 2
    endif
    set mark = mark * 10 + GetRandomInt(0, 9)
endfunction
function main takes nothing returns nothing
endfunction";
    let mut a = load(src);
    a.set_local_player(1);
    a.call("probe").expect("probe a");
    let mut b = load(src);
    b.set_local_player(1);
    b.call("probe").expect("probe b");
    assert_eq!(
        a.global("mark"),
        b.global("mark"),
        "同视点同种子 → 逐值相同"
    );
}

/// 大整数状态值往返（第三十二刀批量修回归锁）：as_num() 经 f32 在 2^24
/// 之上吞低位——SetPlayerState 金币大值必须原样读回（能力码 fourcc 同害）
#[test]
fn large_state_value_survives() {
    let it = load(
        "
globals
integer gold = -1
endglobals
function main takes nothing returns nothing
    call SetPlayerState(Player(0), ConvertPlayerState(1), 16777217)
    set gold = GetPlayerState(Player(0), ConvertPlayerState(1))
endfunction",
    );
    assert_eq!(int(&it, "gold"), 16777217, "状态大值不经 f32");
}

/// 槽位状态宿主注入（2.6）：注入 LEFT → GetPlayerSlotState 回常量本体
/// （== PLAYER_SLOT_STATE_LEFT 惯用法成立）、memo 同码同柄稳定、
/// 越界槽 no-op 不打穿 16 槽表、未注入槽保持默认 PLAYING
#[test]
fn slot_state_host_injection_feeds_getter() {
    let mut it = load(
        "
globals
    playerslotstate SS_LEFT = ConvertPlayerSlotState(2)
    playerslotstate SS_PLAY = ConvertPlayerSlotState(1)
    boolean p5_left
    boolean p0_playing
    boolean same_twice
    boolean p9_still_playing
endglobals
function probe takes nothing returns nothing
    set p5_left = (GetPlayerSlotState(Player(5)) == SS_LEFT)
    set p0_playing = (GetPlayerSlotState(Player(0)) == SS_PLAY)
    set same_twice = (GetPlayerSlotState(Player(5)) == SS_LEFT)
    set p9_still_playing = (GetPlayerSlotState(Player(9)) == SS_PLAY)
endfunction
function main takes nothing returns nothing
endfunction",
    );
    it.set_player_slot_state(5, crate::SlotState::Left); // 玩家 5 离局
    it.set_player_slot_state(16, crate::SlotState::Left); // 越界槽：no-op
    it.set_player_slot_state(0, crate::SlotState::Playing); // 默认值再注入（幂等）
    it.call("probe").expect("probe");
    assert!(flag(&it, "p5_left"), "注入 LEFT 后应回 LEFT 常量本体");
    assert!(flag(&it, "p0_playing"), "未离局玩家保持 PLAYING");
    assert!(flag(&it, "same_twice"), "memo 同码同柄：两次取值应相等");
    assert!(
        flag(&it, "p9_still_playing"),
        "越界注入不得打穿其他槽（9 仍 PLAYING）"
    );
}

/// GetPlayerId 出桩（2.6）：回槽号；零值桩时代恒 0——全图玩家身份归一
/// 的绕行（如 DotA 泵 WO 兜底 Player(1)）自此可按真值分流。
/// 非玩家柄防御：unit 柄进不来玩家表 → 0（与零值桩行为一致）
#[test]
fn get_player_id_returns_slot_index() {
    let mut it = load(
        "
globals
    integer pid3
    integer pid15
    integer pid_unit_handle
endglobals
function probe takes nothing returns nothing
    set pid3 = GetPlayerId(Player(3))
    set pid15 = GetPlayerId(Player(15))
    set pid_unit_handle = GetPlayerId(CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0))
endfunction
function main takes nothing returns nothing
endfunction",
    );
    it.call("probe").expect("probe");
    assert_eq!(int(&it, "pid3"), 3);
    assert_eq!(int(&it, "pid15"), 15);
    assert_eq!(int(&it, "pid_unit_handle"), 0, "非玩家柄 → 0");
}

// ---------------------------------------------------------------------------
// 五十六刀：控制器三件套（ConvertMapControl/Get/SetPlayerController）
// ---------------------------------------------------------------------------

#[test]
fn controller_default_user_and_set_roundtrip() {
    let it = load(
        "
native ConvertMapControl takes integer i returns mapcontrol
native GetPlayerController takes player whichPlayer returns mapcontrol
native SetPlayerController takes player whichPlayer, mapcontrol controlType returns nothing
native Player takes integer i returns player
globals
boolean default_user = false
boolean after_set = false
boolean memo_same = false
mapcontrol MC_USER = ConvertMapControl(0)
mapcontrol MC_COMP = ConvertMapControl(1)
endglobals
function main takes nothing returns nothing
    set default_user = GetPlayerController(Player(3)) == MC_USER
    call SetPlayerController(Player(3), MC_COMP)
    set after_set = GetPlayerController(Player(3)) == MC_COMP
    set memo_same = ConvertMapControl(0) == MC_USER
endfunction",
    );
    assert_eq!(
        it.global("default_user"),
        Some(&Value::Bool(true)),
        "默认 USER"
    );
    assert_eq!(
        it.global("after_set"),
        Some(&Value::Bool(true)),
        "SetPlayerController 写读回路（memo 回常量本体）"
    );
    assert_eq!(
        it.global("memo_same"),
        Some(&Value::Bool(true)),
        "Convert 族 memo 同码同柄"
    );
}

// ---------------------------------------------------------------------------
// 2.6 收官：宿主读回面（注入核对 + SetPlayerController 写侧回灌观测）
// ---------------------------------------------------------------------------

/// 读回 getter（player_slot_state/player_control）：未注入默认、注入核对、
/// 越界槽答默认、SetPlayerController 写侧回灌（脚本写 → 宿主可见）、
/// from_code 未知码钳默认
#[test]
fn host_readback_getters_and_controller_backfeed() {
    let mut it = load(
        "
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
endfunction",
    );
    // 未注入默认：Playing/User；越界槽同默认
    assert_eq!(it.player_slot_state(0), crate::SlotState::Playing);
    assert_eq!(it.player_control(0), crate::PlayerControl::User);
    assert_eq!(
        it.player_slot_state(16),
        crate::SlotState::Playing,
        "越界槽答默认"
    );
    assert_eq!(
        it.player_control(999),
        crate::PlayerControl::User,
        "越界槽答默认"
    );
    // 注入 → 读回
    it.set_player_slot_state(5, crate::SlotState::Left);
    it.set_player_control(5, crate::PlayerControl::None);
    assert_eq!(it.player_slot_state(5), crate::SlotState::Left);
    assert_eq!(it.player_control(5), crate::PlayerControl::None);
    // 脚本写 controller → 宿主观测（回灌观测面）
    it.call("markctrl").expect("markctrl");
    assert_eq!(
        it.player_control(3),
        crate::PlayerControl::Computer,
        "写侧回灌可见"
    );
    assert_eq!(
        it.player_slot_state(3),
        crate::SlotState::Playing,
        "写 controller 不动 state"
    );
    // from_code：未知码钳默认（与未注入默认同答）
    assert_eq!(crate::SlotState::from_code(77), crate::SlotState::Playing);
    assert_eq!(
        crate::PlayerControl::from_code(77),
        crate::PlayerControl::User
    );
    assert_eq!(
        crate::PlayerControl::from_code(5),
        crate::PlayerControl::None
    );
}

/// 科技族六件（constant native，生效版探针实证）：上限写读回路 /
/// 研究等级 Add 累加 Set 直写 / 布尔与计数读回 / 坏柄防御
#[test]
fn tech_family_roundtrip() {
    let src = "
constant native Player takes integer number returns player
constant native SetPlayerTechMaxAllowed takes player p, integer techid, integer max returns nothing
constant native GetPlayerTechMaxAllowed takes player p, integer techid returns integer
constant native AddPlayerTechResearched takes player p, integer techid, integer levels returns nothing
constant native SetPlayerTechResearched takes player p, integer techid, integer level returns nothing
constant native GetPlayerTechResearched takes player p, integer techid, boolean specificonly returns boolean
constant native GetPlayerTechCount takes player p, integer techid, boolean specificonly returns integer
globals
integer unset = -1
integer max1 = -1
integer max_ovr = -1
integer cnt0 = -1
integer cnt_add = -1
integer cnt_set = -1
boolean res_before = true
boolean res_after = false
integer dead = -1
endglobals
function main takes nothing returns nothing
    set unset = GetPlayerTechMaxAllowed(Player(0), 1701345233)
    call SetPlayerTechMaxAllowed(Player(0), 1701345233, 3)
    set max1 = GetPlayerTechMaxAllowed(Player(0), 1701345233)
    call SetPlayerTechMaxAllowed(Player(0), 1701345233, 6)
    set max_ovr = GetPlayerTechMaxAllowed(Player(0), 1701345233)
    set cnt0 = GetPlayerTechCount(Player(0), 1701345233, false)
    call AddPlayerTechResearched(Player(0), 1701345233, 2)
    set cnt_add = GetPlayerTechCount(Player(0), 1701345233, false)
    call SetPlayerTechResearched(Player(0), 1701345233, 5)
    set cnt_set = GetPlayerTechCount(Player(0), 1701345233, true)
    set res_before = GetPlayerTechResearched(Player(0), 1701345233, false)
    call SetPlayerTechResearched(Player(0), 1701345233, 0)
    set res_after = GetPlayerTechResearched(Player(0), 1701345233, false)
    set dead = GetPlayerTechMaxAllowed(null, 1701345233)
endfunction
";
    let prog = w3jass::parse(src).expect("语法");
    let units: &'static [w3jass::Program] = Box::leak(Box::new(vec![prog]));
    let mut it = crate::Interp::new();
    it.load(units);
    it.init_globals().expect("全局初始化");
    it.call("main").expect("main");
    let int = |n: &str| match it.global(n) {
        Some(crate::Value::Int(i)) => *i,
        o => panic!("{n} 应为整数，实际 {o:?}"),
    };
    let bool = |n: &str| matches!(it.global(n), Some(crate::Value::Bool(true)));
    assert_eq!(int("unset"), 0, "未设上限答 0（假设档）");
    assert_eq!((int("max1"), int("max_ovr")), (3, 6), "写读回路 + 后写胜");
    assert_eq!((int("cnt0"), int("cnt_add"), int("cnt_set")), (0, 2, 5));
    assert!(bool("res_before") && !bool("res_after"), "等级>0 ↔ true");
    assert_eq!(int("dead"), 0, "坏柄答默认");
}

/// 玩家资源四元读（W5 资源下行数据链）：金/木/用粮/粮仓同表合成观测——
/// SetPlayerState 写侧与 api 读回对拍；未写槽全 0（资源栏从 tick 0 在场）；
/// 越界槽如实 None（宿主按 PLAYER_SLOTS 枚举不特判）
#[test]
fn player_resources_quad_readback() {
    let it = load(
        "
globals
playerstate PS_GOLD = null
playerstate PS_LUMBER = null
playerstate PS_USED = null
playerstate PS_CAP = null
endglobals
function main takes nothing returns nothing
    set PS_GOLD = ConvertPlayerState(1)
    set PS_LUMBER = ConvertPlayerState(2)
    set PS_USED = ConvertPlayerState(3)
    set PS_CAP = ConvertPlayerState(4)
    call SetPlayerState(Player(3), PS_GOLD, 875)
    call SetPlayerState(Player(3), PS_LUMBER, 5000)
    call SetPlayerState(Player(3), PS_USED, 5)
    call SetPlayerState(Player(3), PS_CAP, 10)
endfunction",
    );
    assert_eq!(
        it.player_resources(3),
        Some((875, 5000, 5, 10)),
        "四元同表读回"
    );
    assert_eq!(it.player_resources(0), Some((0, 0, 0, 0)), "未写槽默认全 0");
    assert_eq!(it.player_resources(200), None, "越界槽如实 None");
}
