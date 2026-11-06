//! 官方语料执行验收：解释器必须把引擎装载行为原样跑完。
//!
//! 语料取**引擎装载序的生效版本**：war3 → war3x → war3xlocal → War3Patch，
//! 后者覆盖前者——1.26 实际生效的是补丁包版本（体量差异实感：common.j
//! 基础包 113KB / 资料片 137KB / 补丁 167KB，1.24+ 的 hashtable/UserData
//! 等 native 只在补丁版里有）。读基础包会拿旧 API 面自欺。
//!
//! 1. [common.j+Blizzard.j]：全局初始化（引擎装载时逐条求值全部全局）零错误；
//! 2. 同单元 `InitBlizzardGlobals`/`InitBlizzard`（Blizzard.j 自带的深水初始化链，
//!    覆盖循环/分支/creator native/默认桩分支路径）零错误；
//! 3. [common.j+common.ai]：全局初始化零错误（AI prelude 单元）；
//! 4. 确定性：同单元两次执行的全局快照逐值相同——锁步录像的前提。
//!
//! 语料缺失时整组跳过（CI 无游戏安装；本机 testdata 不入库）。

use std::path::Path;
use std::sync::LazyLock;

use w3jassvm::{Interp, Value};

static MPQ_ROOT: LazyLock<Option<std::path::PathBuf>> = LazyLock::new(|| {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/WarcraftIIIFrozenThrone");
    p.is_dir().then_some(p)
});

/// 引擎装载序的逆序（先命中先生效）：补丁包最优先
const MPQ_CHAIN: &[&str] = &["War3Patch.mpq", "war3xlocal.mpq", "war3x.mpq", "war3.mpq"];

fn parse_unit(names: &[&str]) -> Vec<w3jass::Program> {
    let root = MPQ_ROOT.as_ref().expect("语料在");
    let mut srcs: Vec<Option<Vec<u8>>> = names.iter().map(|_| None).collect();
    for m in MPQ_CHAIN {
        let Ok(a) = w3mpq::Archive::open(root.join(m)) else {
            continue;
        };
        for (i, n) in names.iter().enumerate() {
            if srcs[i].is_none() {
                if let Ok(d) = a.read(n) {
                    srcs[i] = Some(d);
                }
            }
        }
    }
    names
        .iter()
        .zip(srcs)
        .map(|(n, s)| {
            let d = s.unwrap_or_else(|| panic!("MPQ 链上找不到 {n}"));
            w3jass::parse(&String::from_utf8(d).expect("UTF-8"))
                .unwrap_or_else(|ds| panic!("{n} 语法诊断: {ds:?}"))
        })
        .collect()
}

#[test]
fn blizzard_unit_boots() {
    if MPQ_ROOT.is_none() {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    }
    let units = parse_unit(&["Scripts\\common.j", "Scripts\\Blizzard.j"]);

    let mut it = Interp::new();
    it.load(&units);
    it.init_globals().expect("全局初始化");
    // 426（common.j）+ 471（Blizzard.j）——1.26 生效版（补丁包覆盖后），
    // 数量锚定防语料版本回退（基础包版是 279+301=580，旧 API 面无 1.24+ native）
    assert_eq!(it.stats().globals_init, 897);
    // 初始化确实触达了 native（CreateTimer/CreateGroup 等）
    assert!(it.stats().native_calls > 0);

    // 深水初始化链：Blizzard.j 自带的两个入口
    it.call("InitBlizzardGlobals").expect("InitBlizzardGlobals");
    it.call("InitBlizzard").expect("InitBlizzard");

    // 确定性：同单元重跑，快照逐值相同
    let mut it2 = Interp::new();
    it2.load(&units);
    it2.init_globals().unwrap();
    it2.call("InitBlizzardGlobals").unwrap();
    it2.call("InitBlizzard").unwrap();
    assert_eq!(it.global_snapshot(), it2.global_snapshot());

    // 行为面观测：初始化触达的 native 榜单非空
    assert!(!it.top_natives(8).is_empty());
}

#[test]
fn common_ai_unit_boots() {
    if MPQ_ROOT.is_none() {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    }
    let units = parse_unit(&["Scripts\\common.j", "Scripts\\common.ai"]);
    let mut it = Interp::new();
    it.load(&units);
    it.init_globals().expect("全局初始化");
    // 426（common.j）+ 468（common.ai，1.26 生效版）
    assert_eq!(it.stats().globals_init, 894);
}

/// 全局初始化后，若干代表全局的值必须是脚本字面可推的（不是全零才怪了）
#[test]
#[allow(clippy::approx_constant)] // bj_PI/bj_E 本来就是五位字面量，测的就是字面原样进值
fn blizzard_constants_take_script_values() {
    if MPQ_ROOT.is_none() {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    }
    let units = parse_unit(&["Scripts\\common.j", "Scripts\\Blizzard.j"]);
    let mut it = Interp::new();
    it.load(&units);
    it.init_globals().unwrap();
    // 常量字面量原样进值（Blizzard.j 头部——注意 bj_PI 是五位字面量，非数学 π）
    let real = |n: &str| match it.global(n) {
        Some(Value::Real(r)) => *r,
        o => panic!("{n} 应为实数，实际 {o:?}"),
    };
    assert_eq!(real("bj_PI"), 3.14159);
    assert_eq!(real("bj_E"), 2.71828);
    // CreateGroup 的产物是真 handle（不是 null 桩）
    assert!(matches!(
        it.global("bj_lastCreatedGroup"),
        Some(Value::Handle(_))
    ));
}

/// 力域真实现扛住官方初始化：InitBlizzardGlobals 用真 CreateForce/
/// ForceAddPlayer/ForceEnumPlayers 装出 bj_FORCE_PLAYER[0..15] 与
/// bj_FORCE_ALL_PLAYERS，探针逐断言其成员语义
#[test]
fn blizzard_forces_have_real_semantics() {
    if MPQ_ROOT.is_none() {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    }
    // 探针单元搭在官方单元之后（native 已由 common.j 声明齐全）
    const PROBE: &str = "
globals
boolean probe_self = false
boolean probe_other = false
integer probe_all = 0
endglobals
function ForceProbe takes nothing returns nothing
    set probe_all = probe_all + 1
endfunction
function ProbeForces takes nothing returns nothing
    set probe_self = IsPlayerInForce(Player(3), bj_FORCE_PLAYER[3])
    set probe_other = IsPlayerInForce(Player(4), bj_FORCE_PLAYER[3])
    call ForForce(bj_FORCE_ALL_PLAYERS, function ForceProbe)
endfunction
";
    let mut units = parse_unit(&["Scripts\\common.j", "Scripts\\Blizzard.j"]);
    units.push(w3jass::parse(PROBE).expect("探针语法"));
    let mut it = Interp::new();
    it.load(&units);
    it.init_globals().expect("全局初始化");
    it.call("InitBlizzardGlobals").expect("InitBlizzardGlobals");
    it.call("ProbeForces").expect("ProbeForces");
    // bj_FORCE_PLAYER[3] 只含 Player(3)——逐槽构造的语义
    assert_eq!(it.global("probe_self"), Some(&Value::Bool(true)));
    assert_eq!(it.global("probe_other"), Some(&Value::Bool(false)));
    // bj_FORCE_ALL_PLAYERS = ForceEnumPlayers(f, null) = 全部 16 槽
    assert_eq!(
        it.global("probe_all"),
        Some(&Value::Int(16)),
        "ForceEnumPlayers 枚举全部 16 槽（含中立 12..15）"
    );
}

/// 几何域真实现扛住官方初始化：InitMapRects 用真 Rect 建出
/// bj_mapInitialPlayableArea（相机 native 是零值桩 → 边界全 0，但句柄为真），
/// 探针另跑 Location/Rect 读写 roundtrip
#[test]
fn blizzard_geometry_has_real_semantics() {
    if MPQ_ROOT.is_none() {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    }
    const PROBE: &str = "
globals
real probe_lx = -1.0
real probe_cx = -1.0
boolean probe_rect_ok = false
boolean probe_area_ok = false
endglobals
function ProbeGeometry takes nothing returns nothing
    local location l = Location(3.5, -2.5)
    call MoveLocation(l, 10.0, 20.0)
    set probe_lx = GetLocationX(l)
    set probe_cx = GetRectCenterX(Rect(1.0, 0.0, 5.0, 8.0))
    set probe_rect_ok = bj_mapInitialPlayableArea != null
    set probe_area_ok = GetRectMaxX(bj_mapInitialPlayableArea) == 640.0
endfunction
";
    let mut units = parse_unit(&["Scripts\\common.j", "Scripts\\Blizzard.j"]);
    units.push(w3jass::parse(PROBE).expect("探针语法"));
    let mut it = Interp::new();
    it.load(&units);
    it.init_globals().expect("全局初始化");
    // InitMapRects 在 InitBlizzard 链上；相机桩给全零边界 → 面积 0 的真 rect
    it.call("InitBlizzard").expect("InitBlizzard");
    it.call("ProbeGeometry").expect("ProbeGeometry");
    assert_eq!(
        match it.global("probe_lx") {
            Some(Value::Real(v)) => *v,
            o => panic!("{o:?}"),
        },
        10.0,
        "Location/MoveLocation/GetLocationX roundtrip"
    );
    assert_eq!(
        match it.global("probe_cx") {
            Some(Value::Real(v)) => *v,
            o => panic!("{o:?}"),
        },
        3.0,
        "Rect 中点 (1+5)/2"
    );
    assert_eq!(
        it.global("probe_rect_ok"),
        Some(&Value::Bool(true)),
        "InitMapRects 的 Rect 是真句柄（不再是 null 桩）"
    );
    assert_eq!(
        it.global("probe_area_ok"),
        Some(&Value::Bool(true)),
        "无地图注入时边界 = ±GetCameraMargin(640)（192 刀相机边界族出桩后——         桩边界槽 0 × margin 640；有注入时为 w3i 相机边界±margin，见 serve e2e）"
    );
}

/// 单位事件域扛住官方常量：EVENT_UNIT_DEATH 是 common.j 全局初始化式
/// `= ConvertUnitEvent(53)` 的产物（真句柄），探针注册后 KillUnit 同步触发，
/// 动作内 GetTriggerEventId 与官方常量逐句柄相等
#[test]
fn blizzard_unit_events_fire_death() {
    if MPQ_ROOT.is_none() {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    }
    const PROBE: &str = "
globals
integer probe_deaths = 0
boolean probe_event_ok = false
integer probe_owner = -1
boolean probe_fresh_distinct = false
endglobals
function ProbeDeath takes nothing returns nothing
    set probe_deaths = probe_deaths + 1
    set probe_event_ok = GetTriggerEventId() == EVENT_UNIT_DEATH
    set probe_owner = GetPlayerId(GetOwningPlayer(GetTriggerUnit()))
endfunction
function ProbeKill takes nothing returns nothing
    local trigger t = CreateTrigger()
    local unit u = CreateUnit(Player(2), 'hfoo', 0.0, 0.0, 0.0)
    call TriggerRegisterUnitEvent(t, u, EVENT_UNIT_DEATH)
    call TriggerAddAction(t, function ProbeDeath)
    // 引擎同构自检：现调 Convert(53) 是新句柄（与常量句柄不同 id、同事件码）
    set probe_fresh_distinct = ConvertUnitEvent(53) != EVENT_UNIT_DEATH
    call KillUnit(u)
endfunction
";
    let mut units = parse_unit(&["Scripts\\common.j", "Scripts\\Blizzard.j"]);
    units.push(w3jass::parse(PROBE).expect("探针语法"));
    let mut it = Interp::new();
    it.load(&units);
    it.init_globals().expect("全局初始化");
    it.call("ProbeKill").expect("ProbeKill");
    assert_eq!(
        it.global("probe_deaths"),
        Some(&Value::Int(1)),
        "官方常量注册后 KillUnit 同步触发一次"
    );
    assert_eq!(
        it.global("probe_event_ok"),
        Some(&Value::Bool(true)),
        "GetTriggerEventId == EVENT_UNIT_DEATH（逐句柄相等）"
    );
    assert_eq!(
        it.global("probe_owner"),
        Some(&Value::Int(2)),
        "动作内 GetTriggerUnit → 归属玩家"
    );
    assert_eq!(
        it.global("probe_fresh_distinct"),
        Some(&Value::Bool(true)),
        "Convert 产物每次新句柄（引擎同构假设，记档）"
    );
}

/// Region 域扛住官方包装：Blizzard.j:1772/1779 的 EnterRect/LeaveRect
/// 包装（CreateRegion + RegionAddRect + RegisterEnterRegion 三连）是真代码，
/// 探针经它们注册后移动单位，enter/leave 各按假设档触发
#[test]
fn blizzard_region_events_fire_via_official_wrappers() {
    if MPQ_ROOT.is_none() {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    }
    const PROBE: &str = "
globals
integer probe_enters = 0
integer probe_leaves = 0
endglobals
function ProbeEnter takes nothing returns nothing
    set probe_enters = probe_enters + 1
endfunction
function ProbeLeave takes nothing returns nothing
    set probe_leaves = probe_leaves + 1
endfunction
function ProbeRegion takes nothing returns nothing
    local trigger t1 = CreateTrigger()
    local trigger t2 = CreateTrigger()
    local rect r = Rect(0.0, 0.0, 64.0, 64.0)
    local unit u
    call TriggerAddAction(t1, function ProbeEnter)
    call TriggerRegisterEnterRectSimple(t1, r)
    call TriggerAddAction(t2, function ProbeLeave)
    call TriggerRegisterLeaveRectSimple(t2, r)
    set u = CreateUnit(Player(0), 'hfoo', 128.0, 0.0, 0.0)
    call SetUnitPosition(u, 5.0, 5.0)
    call SetUnitPosition(u, 256.0, 256.0)
endfunction
";
    let mut units = parse_unit(&["Scripts\\common.j", "Scripts\\Blizzard.j"]);
    units.push(w3jass::parse(PROBE).expect("探针语法"));
    let mut it = Interp::new();
    it.load(&units);
    it.init_globals().expect("全局初始化");
    it.call("ProbeRegion").expect("ProbeRegion");
    assert_eq!(
        it.global("probe_enters"),
        Some(&Value::Int(1)),
        "界外创建 → Position 入界一次（官方包装链整链有效）"
    );
    assert_eq!(
        it.global("probe_leaves"),
        Some(&Value::Int(1)),
        "再出界 → leave 一次"
    );
}

/// 状态域扛住官方链：真常量 UNIT_STATE_LIFE/LESS_THAN（common.j 全局
/// 初始化式 ConvertUnitState(0)/ConvertLimitOp(0) 的产物）+ Blizzard.j:1796
/// 官方包装 TriggerRegisterUnitLifeEvent 注册阈值；边沿触发；写零生命
/// 经玩家单位死亡通道发死亡
#[test]
fn blizzard_state_events_fire_via_official_wrappers() {
    if MPQ_ROOT.is_none() {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    }
    const PROBE: &str = "
globals
unit probe_u = null
integer probe_alarms = 0
integer probe_deaths = 0
boolean probe_unit_ok = false
real probe_life = -1.0
endglobals
function ProbeLow takes nothing returns nothing
    set probe_alarms = probe_alarms + 1
    set probe_unit_ok = GetTriggerUnit() == probe_u
endfunction
function ProbeDeath takes nothing returns nothing
    set probe_deaths = probe_deaths + 1
endfunction
function ProbeState takes nothing returns nothing
    local trigger t1 = CreateTrigger()
    local trigger t2 = CreateTrigger()
    set probe_u = CreateUnit(Player(1), 'hfoo', 0.0, 0.0, 0.0)
    call SetUnitState(probe_u, UNIT_STATE_LIFE, 500.0)
    call TriggerRegisterUnitLifeEvent(t1, probe_u, LESS_THAN, 300.0)
    call TriggerAddAction(t1, function ProbeLow)
    call TriggerRegisterPlayerUnitEvent(t2, Player(1), EVENT_PLAYER_UNIT_DEATH, null)
    call TriggerAddAction(t2, function ProbeDeath)
    call SetUnitState(probe_u, UNIT_STATE_LIFE, 250.0)
    call SetUnitState(probe_u, UNIT_STATE_LIFE, 200.0)
    call SetUnitState(probe_u, UNIT_STATE_LIFE, 400.0)
    call SetUnitState(probe_u, UNIT_STATE_LIFE, 250.0)
    set probe_life = GetUnitState(probe_u, UNIT_STATE_LIFE)
    call SetUnitState(probe_u, UNIT_STATE_LIFE, 0.0)
endfunction
";
    let mut units = parse_unit(&["Scripts\\common.j", "Scripts\\Blizzard.j"]);
    units.push(w3jass::parse(PROBE).expect("探针语法"));
    let mut it = Interp::new();
    it.load(&units);
    it.init_globals().expect("全局初始化");
    it.call("ProbeState").expect("ProbeState");
    assert_eq!(
        it.global("probe_alarms"),
        Some(&Value::Int(2)),
        "入界两次各发一次（界内续降/出界不发）——官方包装 + 真常量整链有效"
    );
    assert_eq!(
        it.global("probe_unit_ok"),
        Some(&Value::Bool(true)),
        "动作内 GetTriggerUnit = 当事单位"
    );
    assert_eq!(
        it.global("probe_life"),
        Some(&Value::Real(250.0)),
        "GetUnitState 读回写入值（真常量 UNIT_STATE_LIFE 全链）"
    );
    assert_eq!(
        it.global("probe_deaths"),
        Some(&Value::Int(1)),
        "写零生命 → 玩家单位死亡通道触发一次"
    );
}

/// 伤害域扛住官方链：真常量 EVENT_UNIT_DAMAGED（码 52）+ 类型三元组
/// （ATTACK_TYPE_NORMAL/DAMAGE_TYPE_NORMAL/WEAPON_TYPE_WHOKNOWS 全是
/// common.j 全局初始化式）；受击上下文四件套；打空经死亡通道
#[test]
fn blizzard_damage_events_fire_full_chain() {
    if MPQ_ROOT.is_none() {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    }
    const PROBE: &str = "
globals
unit probe_u = null
unit probe_src = null
integer probe_hits = 0
integer probe_deaths = 0
boolean probe_amount_ok = false
boolean probe_source_ok = false
boolean probe_event_ok = false
endglobals
function ProbeDamaged takes nothing returns nothing
    set probe_hits = probe_hits + 1
    set probe_amount_ok = GetEventDamage() == 100.0
    set probe_source_ok = GetEventDamageSource() == probe_src
    set probe_event_ok = GetTriggerEventId() == EVENT_UNIT_DAMAGED
endfunction
function ProbeDeath takes nothing returns nothing
    set probe_deaths = probe_deaths + 1
endfunction
function ProbeDamage takes nothing returns nothing
    local trigger t1 = CreateTrigger()
    local trigger t2 = CreateTrigger()
    set probe_u = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    set probe_src = CreateUnit(Player(1), 'orkn', 5.0, 5.0, 0.0)
    call SetUnitState(probe_u, UNIT_STATE_LIFE, 90.0)
    call TriggerRegisterUnitEvent(t1, probe_u, EVENT_UNIT_DAMAGED)
    call TriggerAddAction(t1, function ProbeDamaged)
    call TriggerRegisterPlayerUnitEvent(t2, Player(0), EVENT_PLAYER_UNIT_DEATH, null)
    call TriggerAddAction(t2, function ProbeDeath)
    call UnitDamageTarget(probe_src, probe_u, 100.0, true, false, ATTACK_TYPE_NORMAL, DAMAGE_TYPE_NORMAL, WEAPON_TYPE_WHOKNOWS)
endfunction
";
    let mut units = parse_unit(&["Scripts\\common.j", "Scripts\\Blizzard.j"]);
    units.push(w3jass::parse(PROBE).expect("探针语法"));
    let mut it = Interp::new();
    it.load(&units);
    it.init_globals().expect("全局初始化");
    it.call("ProbeDamage").expect("ProbeDamage");
    assert_eq!(
        it.global("probe_hits"),
        Some(&Value::Int(1)),
        "受击一次（真常量码 52 注册整链有效）"
    );
    assert_eq!(
        it.global("probe_amount_ok"),
        Some(&Value::Bool(true)),
        "GetEventDamage = 伤害量（实参原值，不因打空截断）"
    );
    assert_eq!(
        it.global("probe_source_ok"),
        Some(&Value::Bool(true)),
        "GetEventDamageSource = 攻击方"
    );
    assert_eq!(
        it.global("probe_event_ok"),
        Some(&Value::Bool(true)),
        "GetTriggerEventId == EVENT_UNIT_DAMAGED（官方常量逐句柄相等）"
    );
    assert_eq!(
        it.global("probe_deaths"),
        Some(&Value::Int(1)),
        "90 − 100 打空 → 死亡迁移，玩家单位死亡通道触发一次"
    );
}

/// 第十三刀探针：UnitDamagePoint（真签名 + 真类型常量）——即时圈 + 延迟
/// 落地作业；延迟伤害在落地时取圈快照（布防后双方对调进出圈）
#[test]
fn blizzard_point_damage_immediate_and_delayed() {
    if MPQ_ROOT.is_none() {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    }
    const PROBE: &str = "
globals
unit probe_a = null
unit probe_b = null
boolean probe_armed = false
real probe_life_a = -1.0
real probe_life_b = -1.0
integer probe_hits = 0
endglobals
function ProbeDamaged takes nothing returns nothing
    set probe_hits = probe_hits + 1
endfunction
function ProbeRead takes nothing returns nothing
    set probe_life_a = GetUnitState(probe_a, UNIT_STATE_LIFE)
    set probe_life_b = GetUnitState(probe_b, UNIT_STATE_LIFE)
endfunction
function ProbePoint takes nothing returns nothing
    local trigger t = CreateTrigger()
    set probe_a = CreateUnit(Player(0), 'hfoo', 5.0, 0.0, 0.0)
    set probe_b = CreateUnit(Player(0), 'hfoo', 100.0, 0.0, 0.0)
    call SetUnitState(probe_a, UNIT_STATE_LIFE, 100.0)
    call SetUnitState(probe_b, UNIT_STATE_LIFE, 100.0)
    call TriggerRegisterUnitEvent(t, probe_a, EVENT_UNIT_DAMAGED)
    call TriggerRegisterUnitEvent(t, probe_b, EVENT_UNIT_DAMAGED)
    call TriggerAddAction(t, function ProbeDamaged)
    call UnitDamagePoint(probe_a, 0.0, 20.0, 0.0, 0.0, 30.0, false, false, ATTACK_TYPE_NORMAL, DAMAGE_TYPE_NORMAL, WEAPON_TYPE_WHOKNOWS)
    set probe_armed = UnitDamagePoint(probe_b, 0.5, 20.0, 0.0, 0.0, 30.0, false, false, ATTACK_TYPE_NORMAL, DAMAGE_TYPE_NORMAL, WEAPON_TYPE_WHOKNOWS)
    call SetUnitX(probe_a, 100.0)
    call SetUnitX(probe_b, 10.0)
endfunction
";
    let mut units = parse_unit(&["Scripts\\common.j", "Scripts\\Blizzard.j"]);
    units.push(w3jass::parse(PROBE).expect("探针语法"));
    let mut it = Interp::new();
    it.load(&units);
    it.init_globals().expect("全局初始化");
    it.call("ProbePoint").expect("ProbePoint");
    assert_eq!(
        it.global("probe_armed"),
        Some(&Value::Bool(true)),
        "delay>0 布防即返 true（伤害未落地）"
    );
    it.advance_clock(0.5).expect("到点泵");
    it.call("ProbeRead").expect("ProbeRead");
    assert_eq!(
        it.global("probe_hits"),
        Some(&Value::Int(2)),
        "即时一次 + 延迟落地一次"
    );
    assert_eq!(
        it.global("probe_life_a"),
        Some(&Value::Real(70.0)),
        "即时圈命中（含源）；延迟落地时已出圈不再打"
    );
    assert_eq!(
        it.global("probe_life_b"),
        Some(&Value::Real(70.0)),
        "延迟落地时入圈才打（快照在落地时取，非布防时）"
    );
}

/// 第十四刀探针：hashtable 族——真 common.j（补丁版）97 个签名声明下的
/// 全链：双返回层 Save（nothing/boolean）、异型槽、Flush 亲/表两档、
/// GetHandleId 喂键惯用法。漏名掉进零值桩即断言失败（名字表审计）
#[test]
fn common_hashtable_full_family_on_effective_api() {
    if MPQ_ROOT.is_none() {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    }
    const PROBE: &str = "
globals
hashtable probe_ht = null
hashtable probe_inner = null
unit probe_u = null
timer probe_t = null
trigger probe_tr = null
boolean probe_round = false
boolean probe_have = false
boolean probe_flush = false
integer probe_i = 1
integer probe_got = 0
endglobals
function ProbeHash takes nothing returns nothing
    set probe_ht = InitHashtable()
    set probe_inner = InitHashtable()
    set probe_u = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    set probe_t = CreateTimer()
    set probe_tr = CreateTrigger()
    call SaveInteger(probe_ht, 1, 0, 77)
    call SaveReal(probe_ht, 1, 1, 1.5)
    call SaveBoolean(probe_ht, 1, 2, true)
    call SaveStr(probe_ht, 1, 3, \"6.83d\")
    call SaveUnitHandle(probe_ht, 2, 0, probe_u)
    call SaveTimerHandle(probe_ht, 2, 1, probe_t)
    call SaveTriggerHandle(probe_ht, 2, 2, probe_tr)
    call SaveHashtableHandle(probe_ht, 2, 3, probe_inner)
    call SaveFogModifierHandle(probe_ht, 2, 4, null)
    set probe_round = LoadInteger(probe_ht, 1, 0) == 77 and LoadReal(probe_ht, 1, 1) == 1.5 and LoadBoolean(probe_ht, 1, 2) and LoadStr(probe_ht, 1, 3) == \"6.83d\" and LoadUnitHandle(probe_ht, 2, 0) == probe_u and LoadTimerHandle(probe_ht, 2, 1) == probe_t and LoadTriggerHandle(probe_ht, 2, 2) == probe_tr and LoadHashtableHandle(probe_ht, 2, 3) == probe_inner and LoadFogModifierHandle(probe_ht, 2, 4) == null
    set probe_have = HaveSavedInteger(probe_ht, 1, 0) and HaveSavedString(probe_ht, 1, 3) and HaveSavedHandle(probe_ht, 2, 0)
    call RemoveSavedInteger(probe_ht, 1, 0)
    call FlushChildHashtable(probe_ht, 2)
    set probe_flush = not HaveSavedInteger(probe_ht, 1, 0) and not HaveSavedHandle(probe_ht, 2, 0) and HaveSavedReal(probe_ht, 1, 1)
    call FlushParentHashtable(probe_ht)
    set probe_i = LoadInteger(probe_ht, 1, 1)
    call SaveInteger(probe_ht, GetHandleId(probe_u), 0, 4242)
    set probe_got = LoadInteger(probe_ht, GetHandleId(probe_u), 0)
endfunction
";
    let mut units = parse_unit(&["Scripts\\common.j"]);
    units.push(w3jass::parse(PROBE).expect("探针语法"));
    let mut it = Interp::new();
    it.load(&units);
    it.init_globals().expect("全局初始化");
    it.call("ProbeHash").expect("ProbeHash");
    assert_eq!(
        it.global("probe_round"),
        Some(&Value::Bool(true)),
        "四标量 + 五柄型（含 null 值）全往返——名字表对真实声明零漏"
    );
    assert_eq!(
        it.global("probe_have"),
        Some(&Value::Bool(true)),
        "HaveSaved 三形式（Integer/String/Handle）"
    );
    assert_eq!(
        it.global("probe_flush"),
        Some(&Value::Bool(true)),
        "RemoveSaved 单槽删 + FlushChild 只清该亲（他亲存活）"
    );
    assert_eq!(
        it.global("probe_i"),
        Some(&Value::Int(0)),
        "FlushParent（单参签名）清整表"
    );
    assert_eq!(
        it.global("probe_got"),
        Some(&Value::Int(4242)),
        "GetHandleId 喂键惯用法（真常量 API 面）"
    );
}

/// 第十五刀探针：ability 记账族——真 common.j 七签名（等级族返 integer、
/// 加删永久族返 boolean）下的 DotA buff 惯用法面形：加哑技能=上 buff、
/// GetUnitAbilityLevel>0=判在身、Set 改级、Remove=驱散
#[test]
fn common_ability_bookkeeping_buff_idiom() {
    if MPQ_ROOT.is_none() {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    }
    const PROBE: &str = "
globals
unit probe_u = null
integer probe_lv_fresh = -1
integer probe_lv_set = -1
integer probe_lv_absent = 1
boolean probe_rm = false
boolean probe_rm_twice = true
integer probe_inc = -1
boolean probe_perm = false
endglobals
function ProbeAbility takes nothing returns nothing
    set probe_u = CreateUnit(Player(0), 'Hpal', 0.0, 0.0, 0.0)
    call UnitAddAbility(probe_u, 'A000')
    set probe_lv_fresh = GetUnitAbilityLevel(probe_u, 'A000')
    set probe_lv_set = SetUnitAbilityLevel(probe_u, 'A000', 3)
    set probe_inc = IncUnitAbilityLevel(probe_u, 'A000')
    set probe_perm = UnitMakeAbilityPermanent(probe_u, true, 'A000')
    set probe_lv_absent = GetUnitAbilityLevel(probe_u, 'C000')
    set probe_rm = UnitRemoveAbility(probe_u, 'A000')
    set probe_rm_twice = UnitRemoveAbility(probe_u, 'A000')
endfunction
";
    let mut units = parse_unit(&["Scripts\\common.j"]);
    units.push(w3jass::parse(PROBE).expect("探针语法"));
    let mut it = Interp::new();
    it.load(&units);
    it.init_globals().expect("全局初始化");
    it.call("ProbeAbility").expect("ProbeAbility");
    assert_eq!(
        it.global("probe_lv_fresh"),
        Some(&Value::Int(1)),
        "入表即 1 级（对象数据未接线如实桩）"
    );
    assert_eq!(
        it.global("probe_lv_set"),
        Some(&Value::Int(3)),
        "Set 成功答新等级"
    );
    assert_eq!(
        it.global("probe_inc"),
        Some(&Value::Int(4)),
        "Inc 答增量后等级"
    );
    assert_eq!(
        it.global("probe_perm"),
        Some(&Value::Bool(true)),
        "永久标记成功"
    );
    assert_eq!(
        it.global("probe_lv_absent"),
        Some(&Value::Int(0)),
        "未加过的技能答 0（buff 判据面）"
    );
    assert_eq!(
        it.global("probe_rm"),
        Some(&Value::Bool(true)),
        "驱散（删在身）返 true"
    );
    assert_eq!(
        it.global("probe_rm_twice"),
        Some(&Value::Bool(false)),
        "再删返 false"
    );
}

/// 第十六刀探针：施法事件注册面——真常量 EVENT_UNIT_SPELL_EFFECT（=
/// ConvertUnitEvent(291)）挂上单位级注册（真图 116 处同款惯用法）；
/// 上下文外 GetSpell* 族零值语义（点火路径由宿主管线经
/// Interp::fire_spell_event 走，lib 测试已覆盖）
#[test]
fn common_spell_event_registration_and_zero_reads() {
    if MPQ_ROOT.is_none() {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    }
    const PROBE: &str = "
globals
unit probe_u = null
event probe_ev = null
integer probe_abil = 1
real probe_x = 1.0
boolean probe_tgt = true
boolean probe_loc_null = false
endglobals
function ProbeSpellRead takes nothing returns nothing
    set probe_abil = GetSpellAbilityId()
    set probe_x = GetSpellTargetX()
    set probe_tgt = GetSpellTargetUnit() != null
    set probe_loc_null = GetSpellTargetLoc() == null
endfunction
function ProbeSpell takes nothing returns nothing
    local trigger t = CreateTrigger()
    set probe_u = CreateUnit(Player(0), 'Hpal', 0.0, 0.0, 0.0)
    set probe_ev = TriggerRegisterUnitEvent(t, probe_u, EVENT_UNIT_SPELL_EFFECT)
    call TriggerAddAction(t, function ProbeSpellRead)
    call TriggerExecute(t)
endfunction
";
    let mut units = parse_unit(&["Scripts\\common.j"]);
    units.push(w3jass::parse(PROBE).expect("探针语法"));
    let mut it = Interp::new();
    it.load(&units);
    it.init_globals().expect("全局初始化");
    it.call("ProbeSpell").expect("ProbeSpell");
    assert!(
        matches!(it.global("probe_ev"), Some(Value::Handle(_))),
        "真常量 291 注册挂上（返回 event 对象句柄）"
    );
    assert_eq!(
        it.global("probe_abil"),
        Some(&Value::Int(0)),
        "上下文外 GetSpellAbilityId 答 0"
    );
    assert_eq!(
        it.global("probe_x"),
        Some(&Value::Real(0.0)),
        "上下文外 GetSpellTargetX 答 0.0"
    );
    assert_eq!(
        it.global("probe_tgt"),
        Some(&Value::Bool(false)),
        "上下文外 GetSpellTargetUnit 答 null"
    );
    assert_eq!(
        it.global("probe_loc_null"),
        Some(&Value::Bool(true)),
        "上下文外 GetSpellTargetLoc 答 null"
    );
}

/// 第十七刀·chat 事件域：真 common.j 签名注册（event 句柄 + exact/prefix 双注册），
/// Rust 侧 fire_player_chat 点火验证模式判别面——ChatString/Matched 的官方注释语义
#[test]
fn common_chat_registration_and_mode_pattern() {
    if MPQ_ROOT.is_none() {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    }
    const PROBE: &str = "
globals
event probe_ev_exact = null
event probe_ev_prefix = null
integer probe_ap_hits = 0
integer probe_load_hits = 0
boolean probe_msg_ok = false
boolean probe_matched_ok = false
endglobals
function ProbeApRead takes nothing returns nothing
    set probe_ap_hits = probe_ap_hits + 1
endfunction
function ProbeLoadRead takes nothing returns nothing
    set probe_load_hits = probe_load_hits + 1
    set probe_msg_ok = GetEventPlayerChatString() == \"-load 1234\"
    set probe_matched_ok = GetEventPlayerChatStringMatched() == \"-load\"
endfunction
function ProbeChat takes nothing returns nothing
    local trigger t1 = CreateTrigger()
    local trigger t2 = CreateTrigger()
    set probe_ev_exact = TriggerRegisterPlayerChatEvent(t1, Player(0), \"-ap\", true)
    call TriggerAddAction(t1, function ProbeApRead)
    set probe_ev_prefix = TriggerRegisterPlayerChatEvent(t2, Player(0), \"-load\", false)
    call TriggerAddAction(t2, function ProbeLoadRead)
endfunction
";
    let mut units = parse_unit(&["Scripts\\common.j"]);
    units.push(w3jass::parse(PROBE).expect("探针语法"));
    let mut it = Interp::new();
    it.load(&units);
    it.init_globals().expect("全局初始化");
    it.call("ProbeChat").expect("ProbeChat");
    assert!(
        matches!(it.global("probe_ev_exact"), Some(Value::Handle(_)))
            && matches!(it.global("probe_ev_prefix"), Some(Value::Handle(_))),
        "真签名注册挂上（两路均返回 event 对象句柄）"
    );
    let p0 = w3jassvm::Handle(w3jassvm::PLAYER_BASE);
    // 前缀注册命中带参串（模式选择 -load 载入码面）；exact 不吸扩张串
    it.fire_player_chat(p0, "-load 1234").expect("点火");
    it.fire_player_chat(p0, "-apem").expect("点火");
    assert_eq!(
        it.global("probe_load_hits"),
        Some(&Value::Int(1)),
        "前缀注册命中 \"-load 1234\""
    );
    assert_eq!(
        it.global("probe_ap_hits"),
        Some(&Value::Int(0)),
        "exact \"-ap\" 不吸 \"-apem\""
    );
    assert_eq!(
        it.global("probe_msg_ok"),
        Some(&Value::Bool(true)),
        "ChatString = 实敲全串"
    );
    assert_eq!(
        it.global("probe_matched_ok"),
        Some(&Value::Bool(true)),
        "Matched = 注册串（官方注释语义）"
    );
}

/// 第十八刀·玩家域：真常量（PLAYER_STATE_RESOURCE_GOLD/ALLIANCE_PASSIVE/
/// PLAYER_COLOR_BLUE/SLOT_STATE_PLAYING）走 DotA 开局惯用法——
/// 队伍分组 + 结盟矩阵 + 开局金币 + 敌我判据 + 颜色 memo 同柄
#[test]
fn common_player_domain_dota_setup_idiom() {
    if MPQ_ROOT.is_none() {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    }
    const PROBE: &str = "
globals
integer gold = -1
boolean same_side_ally = false
boolean cross_side_enemy = false
boolean color_ok = false
boolean slot_ok = false
boolean unit_enemy = false
boolean control_ok = false
boolean control_set_ok = false
endglobals
function ProbePlayers takes nothing returns nothing
    local integer x = 0
    local unit su = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    // DotA 开局（war3map.j:8412/8374/8438 同构）：双队分组 + 同队互盟 + 开局金
    call SetPlayerTeam(Player(0), 0)
    call SetPlayerTeam(Player(6), 1)
    loop
        exitwhen x > 0
        call SetPlayerAlliance(Player(0), Player(0), ALLIANCE_PASSIVE, true)
        call SetPlayerAlliance(Player(0), Player(6), ALLIANCE_PASSIVE, false)
        set x = x + 1
    endloop
    call SetPlayerState(Player(0), PLAYER_STATE_RESOURCE_GOLD, 875)
    set gold = GetPlayerState(Player(0), PLAYER_STATE_RESOURCE_GOLD)
    set same_side_ally = IsPlayerAlly(Player(0), Player(0))
    set cross_side_enemy = IsPlayerEnemy(Player(0), Player(6))
    set unit_enemy = IsUnitEnemy(su, Player(6))
    call SetPlayerColor(Player(6), PLAYER_COLOR_BLUE)
    set color_ok = GetPlayerColor(Player(6)) == PLAYER_COLOR_BLUE
    set slot_ok = GetPlayerSlotState(Player(0)) == PLAYER_SLOT_STATE_PLAYING
    set control_ok = GetPlayerController(Player(0)) == MAP_CONTROL_USER
    call SetPlayerController(Player(6), MAP_CONTROL_COMPUTER)
    set control_set_ok = GetPlayerController(Player(6)) == MAP_CONTROL_COMPUTER
    call SetPlayerAbilityAvailable(Player(0), 'A000', false)
endfunction
";
    let mut units = parse_unit(&["Scripts\\common.j"]);
    units.push(w3jass::parse(PROBE).expect("探针语法"));
    let mut it = Interp::new();
    it.load(&units);
    it.init_globals().expect("全局初始化");
    it.call("ProbePlayers").expect("ProbePlayers");
    assert_eq!(
        it.global("gold"),
        Some(&Value::Int(875)),
        "开局金币写读回路（真常量 GOLD）"
    );
    assert_eq!(
        it.global("same_side_ally"),
        Some(&Value::Bool(true)),
        "同队互盟（PASSIVE 位）"
    );
    assert_eq!(
        it.global("cross_side_enemy"),
        Some(&Value::Bool(true)),
        "跨队判敌"
    );
    assert_eq!(
        it.global("unit_enemy"),
        Some(&Value::Bool(true)),
        "IsUnitEnemy 走归属（真常量链）"
    );
    assert_eq!(
        it.global("color_ok"),
        Some(&Value::Bool(true)),
        "GetPlayerColor 回真常量本体（memo 同柄）"
    );
    assert_eq!(
        it.global("slot_ok"),
        Some(&Value::Bool(true)),
        "槽位默认 PLAYING（真常量同柄）"
    );
    assert_eq!(
        it.global("control_ok"),
        Some(&Value::Bool(true)),
        "控制器默认 USER（五十六刀，真常量同柄）"
    );
    assert_eq!(
        it.global("control_set_ok"),
        Some(&Value::Bool(true)),
        "SetPlayerController 写读回路（真常量 COMPUTER）"
    );
}

/// startloc 域探针（六十一刀）：真 common.j 常量 MAP_LOC_PRIO_* 走
/// config 期惯用法（定义/绑定/prio 铺表/读回 == 真柄）
#[test]
fn common_startloc_config_idiom() {
    if MPQ_ROOT.is_none() {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    }
    const PROBE: &str = "
globals
real x2 = -1.0
integer other0 = -1
boolean high_ok = false
boolean low_ok = false
endglobals
function ProbeStartLoc takes nothing returns nothing
    call DefineStartLocation(2, -512.0, 1024.0)
    call SetPlayerStartLocation(Player(0), 2)
    call SetStartLocPrioCount(2, 2)
    call SetStartLocPrio(2, 0, 3, MAP_LOC_PRIO_HIGH)
    call SetStartLocPrio(2, 1, 5, MAP_LOC_PRIO_LOW)
    set x2 = GetStartLocationX(2)
    set other0 = GetStartLocPrioSlot(2, 0)
    set high_ok = GetStartLocPrio(2, 0) == MAP_LOC_PRIO_HIGH
    set low_ok = GetStartLocPrio(2, 1) == MAP_LOC_PRIO_LOW
endfunction
";
    let mut units = parse_unit(&[r"Scripts\common.j"]);
    units.push(w3jass::parse(PROBE).expect("探针语法"));
    let mut it = Interp::new();
    it.load(&units);
    it.init_globals().expect("全局初始化");
    it.call("ProbeStartLoc").expect("ProbeStartLoc");
    assert_eq!(it.global("x2"), Some(&Value::Real(-512.0)), "位置读回");
    assert_eq!(it.global("other0"), Some(&Value::Int(3)), "prio 槽指向");
    assert_eq!(it.global("high_ok"), Some(&Value::Bool(true)), "HIGH 真柄");
    assert_eq!(it.global("low_ok"), Some(&Value::Bool(true)), "LOW 真柄");
}

/// 第 2.2 刀探针（前移为 1.0 修复）：真 common.j 签名的 RNG 族——
/// 区间/确定性/种子重置 + R1O 惯用法（「掷骰直到与上次不同」，零值桩
/// 时代死循环的直击面，w3cli e2e 第二波挂起根因）
#[test]
fn common_rng_range_determinism_and_reroll() {
    if MPQ_ROOT.is_none() {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    }
    const PROBE: &str = "
globals
integer vmin = 1000
integer vmax = -1000
integer seq1 = 0
integer seq2 = 0
integer re1 = 0
integer re2 = 0
integer got = 0
integer r = 0
integer i = 0
integer array S30
endglobals
function R1O takes integer ROO,integer G0O,integer R2O returns integer
local integer R3O=S30[ROO]
local integer R4O=GetRandomInt(G0O,R2O)
loop
exitwhen R3O!=R4O
set R4O=GetRandomInt(G0O,R2O)
endloop
set S30[ROO]=R4O
return R4O
endfunction
function ProbeRng takes nothing returns nothing
    loop
    exitwhen i >= 5000
        set r = GetRandomInt(-3, 7)
        if r < vmin then
            set vmin = r
        endif
        if r > vmax then
            set vmax = r
        endif
        set i = i + 1
    endloop
    set seq1 = GetRandomInt(0, 1000000)
    set seq2 = GetRandomInt(0, 1000000)
    call SetRandomSeed(42)
    set re1 = GetRandomInt(0, 1000000)
    call SetRandomSeed(42)
    set re2 = GetRandomInt(0, 1000000)
    set got = R1O(0, 1, 100)
endfunction
";
    let mut units = parse_unit(&["Scripts\\common.j"]);
    units.push(w3jass::parse(PROBE).expect("探针语法"));
    let run = || {
        let mut it = Interp::new();
        it.load(&units);
        it.init_globals().expect("全局初始化");
        it.call("ProbeRng").expect("ProbeRng");
        it
    };
    let it1 = run();
    let it2 = run();
    assert_eq!(it1.global("vmin"), Some(&Value::Int(-3)), "下界命中");
    assert_eq!(it1.global("vmax"), Some(&Value::Int(7)), "上界命中");
    // 双实例逐位相同（真签名全链的确定性）
    assert_eq!(it1.global("seq1"), it2.global("seq1"), "双跑序列相同");
    assert_eq!(it1.global("seq2"), it2.global("seq2"), "双跑序列相同");
    // 种子重置复现
    assert_eq!(it1.global("re1"), it1.global("re2"), "重置同种子复现");
    // R1O 惯用法：首调（S30[0]=0）必出 [1,100]——零值桩时代此处死循环
    match it1.global("got") {
        Some(Value::Int(g)) => assert!((1..=100).contains(g), "R1O 首调应出 [1,100]：{g}"),
        o => panic!("got 应为整数，实际 {o:?}"),
    }
}

/// 第 2.7 刀探针：真 common.j 常量族 + 过滤上下文——UNIT_TYPE_* 是全局
/// 初始化式 `= ConvertUnitType(n)`（与 EVENT_*/UNIT_STATE_* 同构），本探针
/// 用真常量走 IsUnitType 全链（DEAD 纯 VM 面；HERO 无目录如实 false）；
/// GetFilterUnit 在 GroupEnumUnits* 过滤回调内 = 当前候选（DotA 1226 处
/// 惯用法——零值桩时代过滤器拿 null 形同虚设）
#[test]
fn common_unit_type_constants_and_filter_context() {
    if MPQ_ROOT.is_none() {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    }
    const PROBE: &str = "
globals
unit u = null
group g = null
integer f_visits = 0
integer f_typeid = 0
boolean dead_before = true
boolean dead_after = false
boolean hero_no_catalog = true
boolean filter_out_of_context = false
endglobals
function FootmenOnly takes nothing returns boolean
    set f_visits = f_visits + 1
    set f_typeid = GetUnitTypeId(GetFilterUnit())
    return GetUnitTypeId(GetFilterUnit()) == 'hfoo'
endfunction
function ProbeClassify takes nothing returns nothing
    set filter_out_of_context = GetFilterUnit() == null
    set u = CreateUnit(Player(0), 'hfoo', 0.0, 0.0, 0.0)
    set dead_before = IsUnitType(u, UNIT_TYPE_DEAD)
    call KillUnit(u)
    set dead_after = IsUnitType(u, UNIT_TYPE_DEAD)
    set hero_no_catalog = IsUnitType(u, UNIT_TYPE_HERO)
    set g = CreateGroup()
    call CreateUnit(Player(0), 'hrif', 1.0, 0.0, 0.0)
    call GroupEnumUnitsOfPlayer(g, Player(0), Filter(function FootmenOnly))
endfunction
";
    let mut units = parse_unit(&["Scripts\\common.j"]);
    units.push(w3jass::parse(PROBE).expect("探针语法"));
    let mut it = Interp::new();
    it.load(&units);
    it.init_globals().expect("全局初始化");
    it.call("ProbeClassify").expect("ProbeClassify");
    assert_eq!(
        it.global("filter_out_of_context"),
        Some(&Value::Bool(true)),
        "上下文外 GetFilterUnit = null"
    );
    assert_eq!(
        it.global("dead_before"),
        Some(&Value::Bool(false)),
        "活单位不是 DEAD"
    );
    assert_eq!(
        it.global("dead_after"),
        Some(&Value::Bool(true)),
        "KillUnit 后 DEAD（真常量 UNIT_TYPE_DEAD 全链）"
    );
    assert_eq!(
        it.global("hero_no_catalog"),
        Some(&Value::Bool(false)),
        "无对象目录时 HERO 如实 false（默认对象语义）"
    );
    assert_eq!(
        it.global("f_visits"),
        Some(&Value::Int(2)),
        "两个候选都过筛"
    );
    match it.global("f_typeid") {
        Some(Value::Int(v)) => assert_eq!(
            *v,
            i32::from_be_bytes(*b"hrif"),
            "末候选（创建序第二）经 GetFilterUnit 可见"
        ),
        o => panic!("f_typeid 应为整数，实际 {o:?}"),
    }
}

/// 第 2.8 刀探针：multiboard 记账域——真 patch common.j 声明面（27 native
/// 全在生效版，基础包 113KB 无此族）走 DotA 记分板惯用法全链：BJ 建板
/// 形状（Create→设行列→标题→Display）、GetItem 0 基 memo/释放重取、越界
/// null、bulk 铺值。ItemValue 是 string（社区资料常误作 integer）
#[test]
fn common_multiboard_scoreboard_idiom() {
    if MPQ_ROOT.is_none() {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    }
    const PROBE: &str = "
globals
multiboard mb = null
multiboarditem it0 = null
multiboarditem it1 = null
integer rows = 0
integer cols = 0
string title = \"\"
boolean shown = false
boolean minimized = false
boolean memo_same = false
boolean fresh_after_release = false
boolean oob_null = false
boolean zero_board_null = false
endglobals
function ProbeMultiboard takes nothing returns nothing
    set mb = CreateMultiboard()
    set zero_board_null = MultiboardGetItem(mb, 0, 0) == null
    call MultiboardSetRowCount(mb, 3)
    call MultiboardSetColumnCount(mb, 13)
    call MultiboardSetTitleText(mb, \"DotA Allstars\")
    call MultiboardDisplay(mb, true)
    call MultiboardMinimize(mb, true)
    set rows = MultiboardGetRowCount(mb)
    set cols = MultiboardGetColumnCount(mb)
    set title = MultiboardGetTitleText(mb)
    set shown = IsMultiboardDisplayed(mb)
    set minimized = IsMultiboardMinimized(mb)
    set it0 = MultiboardGetItem(mb, 2, 12)
    set it1 = MultiboardGetItem(mb, 2, 12)
    set memo_same = it0 == it1
    call MultiboardReleaseItem(it0)
    set fresh_after_release = MultiboardGetItem(mb, 2, 12) != it1
    set oob_null = MultiboardGetItem(mb, 3, 0) == null
    call MultiboardSetItemValue(MultiboardGetItem(mb, 0, 0), \"3:2\")
    call MultiboardSetItemsValue(mb, \"-\")
    call MultiboardSetItemsWidth(mb, 0.03)
    call MultiboardSuppressDisplay(true)
    call MultiboardClear(mb)
    call DestroyMultiboard(mb)
endfunction
";
    let mut units = parse_unit(&[r"Scripts\common.j"]);
    units.push(w3jass::parse(PROBE).expect("探针语法"));
    let mut it = Interp::new();
    it.load(&units);
    it.init_globals().expect("全局初始化");
    it.call("ProbeMultiboard").expect("ProbeMultiboard");
    assert_eq!(
        it.global("zero_board_null"),
        Some(&Value::Bool(true)),
        "裸建板 0×0 取格 = null（假设档：裸默认无读回路径可证）"
    );
    assert_eq!(
        it.global("rows"),
        Some(&Value::Int(3)),
        "BJ：SetRowCount(3)"
    );
    assert_eq!(
        it.global("cols"),
        Some(&Value::Int(13)),
        "BJ：SetColumnCount(13)——包装层 (cols, rows) 列在前"
    );
    assert_eq!(
        it.global("title"),
        Some(&Value::Str("DotA Allstars".into()))
    );
    assert_eq!(it.global("shown"), Some(&Value::Bool(true)));
    assert_eq!(it.global("minimized"), Some(&Value::Bool(true)));
    assert_eq!(
        it.global("memo_same"),
        Some(&Value::Bool(true)),
        "同格 memo 同柄"
    );
    assert_eq!(
        it.global("fresh_after_release"),
        Some(&Value::Bool(true)),
        "Release 后重取产新柄"
    );
    assert_eq!(
        it.global("oob_null"),
        Some(&Value::Bool(true)),
        "行 3 越界（0 基，rows=3 时行 0..2）"
    );
}

/// 第 2.x 刀探针：真 common.j leaderboard 族——条目 (label,value,player)
/// 列表 + 下标/玩家双键 + 真读回（GetItemCount/GetPlayerIndex/HasPlayerItem/
/// GetLabelText/PlayerGetLeaderboard）。与 multiboard（无读回）的差异面全锁
#[test]
fn common_leaderboard_ranking_idiom() {
    if MPQ_ROOT.is_none() {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    }
    const PROBE: &str = "
globals
leaderboard lb = null
integer count0 = -1
integer count3 = -1
boolean shown0 = true
string label = \"\"
boolean has1 = false
integer idx1 = -99
integer idx_missing = -99
integer desc_p2 = -99
boolean bound = false
integer count_dead = -1
endglobals
function ProbeLeaderboard takes nothing returns nothing
    set lb = CreateLeaderboard()
    set count0 = LeaderboardGetItemCount(lb)
    set shown0 = IsLeaderboardDisplayed(lb)
    call LeaderboardSetLabel(lb, \"DotA Ranking\")
    set label = LeaderboardGetLabelText(lb)
    call LeaderboardAddItem(lb, \"sentinel\", 10, Player(0))
    call LeaderboardAddItem(lb, \"scourge\", 30, Player(1))
    call LeaderboardAddItem(lb, \"neutral\", 20, Player(2))
    set count3 = LeaderboardGetItemCount(lb)
    set has1 = LeaderboardHasPlayerItem(lb, Player(1))
    set idx1 = LeaderboardGetPlayerIndex(lb, Player(1))
    set idx_missing = LeaderboardGetPlayerIndex(lb, Player(9))
    call LeaderboardSortItemsByValue(lb, false)
    set desc_p2 = LeaderboardGetPlayerIndex(lb, Player(2))
    call PlayerSetLeaderboard(Player(5), lb)
    set bound = PlayerGetLeaderboard(Player(5)) == lb
    call DestroyLeaderboard(lb)
    set count_dead = LeaderboardGetItemCount(lb)
endfunction
";
    let mut units = parse_unit(&[r"Scripts\common.j"]);
    units.push(w3jass::parse(PROBE).expect("探针语法"));
    let mut it = Interp::new();
    it.load(&units);
    it.init_globals().expect("全局初始化");
    it.call("ProbeLeaderboard").expect("ProbeLeaderboard");
    assert_eq!(it.global("count0"), Some(&Value::Int(0)), "裸建零条目");
    assert_eq!(
        it.global("shown0"),
        Some(&Value::Bool(false)),
        "裸建不显示（CreateLeaderboardBJ 显式 Display 实证）"
    );
    assert_eq!(it.global("label"), Some(&Value::Str("DotA Ranking".into())));
    assert_eq!(it.global("count3"), Some(&Value::Int(3)));
    assert_eq!(it.global("has1"), Some(&Value::Bool(true)));
    assert_eq!(
        it.global("idx1"),
        Some(&Value::Int(1)),
        "0 基：scourge 入榜第二"
    );
    assert_eq!(
        it.global("idx_missing"),
        Some(&Value::Int(-1)),
        "无条目 -1（假设档）"
    );
    assert_eq!(
        it.global("desc_p2"),
        Some(&Value::Int(1)),
        "值降序 30>20>10：neutral(20) 居次"
    );
    assert_eq!(
        it.global("bound"),
        Some(&Value::Bool(true)),
        "PlayerSet/GetLeaderboard 绑定读回"
    );
    assert_eq!(
        it.global("count_dead"),
        Some(&Value::Int(0)),
        "销毁后读回空转"
    );
}

/// 第 2.4a 刀探针：真 common.j hero 属性族——出生 level 1（纯读建档）、
/// 属性读写、XP 门槛曲线双向重算、Suspend 门、剥级 XP 归门槛。不做英雄性
/// 门控（DotA 自定义 rawcode 分类位全 false，门控即全清零——见 hero 模块）
#[test]
fn common_hero_attribute_idiom() {
    if MPQ_ROOT.is_none() {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    }
    const PROBE: &str = "
globals
unit h = null
integer lvl_birth = -1
integer str_set = -1
integer lvl5 = -1
integer xp5 = -1
boolean sus = false
integer xp_gated = -1
integer xp_set_bypass = -1
boolean stripped = false
integer lvl4 = -1
integer xp4 = -1
integer sp = -1
endglobals
function ProbeHero takes nothing returns nothing
    set h = CreateUnit(Player(0), 'Hpal', 0.0, 0.0, 0.0)
    set lvl_birth = GetHeroLevel(h)
    call SetHeroStr(h, 20, true)
    set str_set = GetHeroStr(h, true)
    call AddHeroXP(h, 1300, false)
    set lvl5 = GetHeroLevel(h)
    set xp5 = GetHeroXP(h)
    call SuspendHeroXP(h, true)
    set sus = IsSuspendedXP(h)
    call AddHeroXP(h, 5000, false)
    set xp_gated = GetHeroXP(h)
    call SetHeroXP(h, 2000, false)
    set xp_set_bypass = GetHeroXP(h)
    call SuspendHeroXP(h, false)
    set stripped = UnitStripHeroLevel(h, 2)
    set lvl4 = GetHeroLevel(h)
    set xp4 = GetHeroXP(h)
    call UnitModifySkillPoints(h, 2)
    set sp = GetHeroSkillPoints(h)
endfunction
";
    let mut units = parse_unit(&[r"Scripts\common.j"]);
    units.push(w3jass::parse(PROBE).expect("探针语法"));
    let mut it = Interp::new();
    it.load(&units);
    it.init_globals().expect("全局初始化");
    it.call("ProbeHero").expect("ProbeHero");
    assert_eq!(it.global("lvl_birth"), Some(&Value::Int(1)), "出生等级 1");
    assert_eq!(it.global("str_set"), Some(&Value::Int(20)));
    assert_eq!(
        it.global("lvl5"),
        Some(&Value::Int(5)),
        "1300 XP → 级 5（门槛 1000，L6 需 1500）"
    );
    assert_eq!(it.global("xp5"), Some(&Value::Int(1300)));
    assert_eq!(it.global("sus"), Some(&Value::Bool(true)));
    assert_eq!(
        it.global("xp_gated"),
        Some(&Value::Int(1300)),
        "Suspend 门 Add"
    );
    assert_eq!(
        it.global("xp_set_bypass"),
        Some(&Value::Int(2000)),
        "SetHeroXP 旁路 Suspend（假设档）"
    );
    assert_eq!(it.global("stripped"), Some(&Value::Bool(true)));
    assert_eq!(it.global("lvl4"), Some(&Value::Int(4)), "级 6 剥 2 → 4");
    assert_eq!(it.global("xp4"), Some(&Value::Int(600)), "XP 归到级 4 门槛");
    assert_eq!(
        it.global("sp"),
        // 179 刀升级赠点后：出生 1 + AddHeroXP 1300 升到级 5（+4）+
        // SetHeroXP 2000 重升到级 6（+1）+ 剥 2 级不回收 + Modify 2 = 8
        Some(&Value::Int(8))
    );
}

/// 第二十七刀探针（ADR-0009 落地）：真 common.j 签名的 GetLocalPlayer
/// 规范视点槽——DotA 普查的三大形状：音效/UI 门（== 某玩家）、宿主
/// 同步门（==WO=Player(1)，普查 ×43 全此形状）、本地槽写入（每端只写
/// 自己的数组槽，槽号经 Player(i) 扫描——GetPlayerId 尚为 2.6 桩不引）。
/// 桩时代恒 Player(0)：宿主门永不点火、UI 门走错支 → ×16224 全歪
#[test]
fn common_local_player_view_slot_idiom() {
    if MPQ_ROOT.is_none() {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    }
    const PROBE: &str = "
globals
integer default_slot = -1
boolean gate_wo = false
boolean gate_p0 = true
integer host_pushes = 0
integer local_writes = -1
boolean own_sound = false
endglobals
function ProbeDefault takes nothing returns nothing
    if GetLocalPlayer() == Player(0) then
        set default_slot = 0
    endif
    if GetLocalPlayer() == Player(1) then
        set default_slot = 1
    endif
endfunction
function ProbeView takes nothing returns nothing
    local integer me = -1
    local integer i = 0
    // 宿主同步门（war3map.j 普查 ×43 全此形状）：WO=Player(1) 门内推值
    if GetLocalPlayer() == Player(1) then
        set gate_wo = true
        set host_pushes = host_pushes + 1
    endif
    set gate_p0 = GetLocalPlayer() == Player(0)
    // 本地槽写入惯用法：先认自己的槽号，再只写自己的槽
    loop
        exitwhen i >= 16
        if GetLocalPlayer() == Player(i) then
            set me = i
        endif
        set i = i + 1
    endloop
    set local_writes = me
    // 音效门形状（普查主力类）：视点 == 某指定玩家
    if GetLocalPlayer() == Player(1) then
        set own_sound = true
    endif
endfunction
";
    let mut units = parse_unit(&[r"Scripts\common.j"]);
    units.push(w3jass::parse(PROBE).expect("探针语法"));
    let mut it = Interp::new();
    it.load(&units);
    it.init_globals().expect("全局初始化");
    it.call("ProbeDefault").expect("ProbeDefault");
    assert_eq!(
        it.global("default_slot"),
        Some(&Value::Int(0)),
        "未注入时默认视点槽 0（桩行为保真）"
    );
    it.set_local_player(1);
    it.call("ProbeView").expect("ProbeView");
    assert_eq!(
        it.global("gate_wo"),
        Some(&Value::Bool(true)),
        "宿主同步门点火（==WO=Player(1)）"
    );
    assert_eq!(
        it.global("gate_p0"),
        Some(&Value::Bool(false)),
        "非视点门静默"
    );
    assert_eq!(
        it.global("host_pushes"),
        Some(&Value::Int(1)),
        "门内记账恰好一次"
    );
    assert_eq!(
        it.global("local_writes"),
        Some(&Value::Int(1)),
        "本地槽写入 = 视点槽（Player 扫描认槽）"
    );
    assert_eq!(
        it.global("own_sound"),
        Some(&Value::Bool(true)),
        "音效门形状成立"
    );
}

/// 第 2.x 刀探针：真 common.j gamecache 族——宿主同步链下半边（上半边
/// GetLocalPlayer 同日落地）：门内 Store 推值 + 全端 Sync（单执行退化
/// no-op）+ GetStored 读回收敛。型抹除/三级冲洗由 lib 测试覆盖
#[test]
fn common_gamecache_sync_chain_idiom() {
    if MPQ_ROOT.is_none() {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    }
    const PROBE: &str = "
globals
gamecache OS = null
integer synced_v = -1
boolean have_after_store = false
string synced_name = \"?\"
boolean store_str_ok = false
endglobals
function ProbeGameCache takes nothing returns nothing
    set OS = InitGameCache(\"dota\")
    // war3map.j ×43 的同步门形状：WO=Player(1) 门内推值
    if GetLocalPlayer() == Player(1) then
        call StoreInteger(OS, \"creeps\", \"wave\", 6)
        call StoreString(OS, \"meta\", \"host\", \"WO\")
    endif
    // 全端收敛原语：单规范执行里值已在唯一缓存——no-op 退化（ADR-0009）
    call SyncStoredInteger(OS, \"creeps\", \"wave\")
    call SyncStoredString(OS, \"meta\", \"host\")
    set synced_v = GetStoredInteger(OS, \"creeps\", \"wave\")
    set synced_name = GetStoredString(OS, \"meta\", \"host\")
    set have_after_store = HaveStoredInteger(OS, \"creeps\", \"wave\")
    set store_str_ok = StoreString(OS, \"meta\", \"echo\", \"x\")
endfunction
";
    let mut units = parse_unit(&[r"Scripts\common.j"]);
    units.push(w3jass::parse(PROBE).expect("探针语法"));
    // 视点槽 = Player(1)（同步门点火，同上 ProbeView 配置）
    let mut it = Interp::new();
    it.set_local_player(1);
    it.load(&units);
    it.init_globals().expect("全局初始化");
    it.call("ProbeGameCache").expect("ProbeGameCache");
    assert_eq!(
        it.global("synced_v"),
        Some(&Value::Int(6)),
        "门内 Store → Sync（no-op）→ GetStored 收敛读回"
    );
    assert_eq!(it.global("synced_name"), Some(&Value::Str("WO".into())));
    assert_eq!(it.global("have_after_store"), Some(&Value::Bool(true)));
    assert_eq!(
        it.global("store_str_ok"),
        Some(&Value::Bool(true)),
        "StoreString 活缓存答 true（语料签名分层）"
    );
}

/// 命令族 2.3 缺席臂：无 backend 时 Issue* 不受理 → 落签名零值桩（false），
/// 不炸、不进 sim 域——缺席链路零破坏（真签名单元：common.j 已声明齐全）
#[test]
fn common_issue_orders_without_backend_are_false_stubs() {
    if MPQ_ROOT.is_none() {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    }
    const PROBE: &str = "
globals
    boolean v1 = true
    boolean v2 = true
    boolean v3 = true
endglobals
function ProbeOrders takes nothing returns nothing
    set v1 = IssuePointOrder(null, \"attack\", 0.0, 0.0)
    set v2 = IssueImmediateOrder(null, \"stop\")
    set v3 = IssueTargetOrder(null, \"attack\", null)
endfunction
";
    let mut units = parse_unit(&[r"Scripts\common.j"]);
    units.push(w3jass::parse(PROBE).expect("探针语法"));
    let mut it = Interp::new();
    it.load(&units);
    it.init_globals().expect("全局初始化");
    it.call("ProbeOrders").expect("ProbeOrders");
    for name in ["v1", "v2", "v3"] {
        assert_eq!(
            it.global(name),
            Some(&Value::Bool(false)),
            "{name}：backend 缺席 = 零值桩 false"
        );
    }
    // 桩册在计（coverage 依据：缺席侧如实记账）
    assert!(it
        .stub_natives()
        .iter()
        .any(|(n, _)| n == "IssuePointOrder"));
}

/// 第 3.4a 刀探针：真 common.j item 族——实体读回（**4CC 原样**，曾抓到
/// as_num() 经 f32 吞大整数低位的提取 bug）+ 背包首空槽/卸下/指定槽 +
/// 点掉落。Use*/EnumItemsInRect 留桩（施法管线/EnumCtx，3.3/3.4 本体）
#[test]
fn common_item_inventory_idiom() {
    if MPQ_ROOT.is_none() {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    }
    const PROBE: &str = "
globals
unit u = null
item tango = null
item slot0 = null
item slot1 = null
integer tid = -1
boolean in_pack = false
integer size = -1
item dropped = null
real px = -1.0
endglobals
function ProbeItem takes nothing returns nothing
    set u = CreateUnit(Player(0), 'Hpal', 700.0, 800.0, 0.0)
    set size = UnitInventorySize(u)
    set tango = CreateItem('tglt', 0.0, 0.0)
    set tid = GetItemTypeId(tango)
    call UnitAddItem(u, tango)
    set in_pack = IsItemOwned(tango)
    set slot0 = UnitItemInSlot(u, 0)
    call UnitAddItemToSlotById(u, 'ckng', 1)
    set slot1 = UnitItemInSlot(u, 1)
    set dropped = UnitRemoveItemFromSlot(u, 0)
    set px = GetItemX(tango)
endfunction
";
    let mut units = parse_unit(&[r"Scripts\common.j"]);
    units.push(w3jass::parse(PROBE).expect("探针语法"));
    let mut it = Interp::new();
    it.load(&units);
    it.init_globals().expect("全局初始化");
    it.call("ProbeItem").expect("ProbeItem");
    assert_eq!(
        it.global("size"),
        Some(&Value::Int(6)),
        "InventorySize 恒 6（假设档）"
    );
    assert_eq!(
        it.global("tid"),
        Some(&Value::Int(i32::from_be_bytes(*b"tglt"))),
        "4CC 原样存取（大整数不经 f32）"
    );
    assert_eq!(it.global("in_pack"), Some(&Value::Bool(true)));
    assert!(
        matches!((it.global("slot0"), it.global("tango")), (Some(Value::Handle(x)), Some(Value::Handle(y))) if x == y),
        "首空槽 0"
    );
    assert!(
        matches!(it.global("slot1"), Some(Value::Handle(_))),
        "指定槽 1 有物"
    );
    assert!(
        matches!((it.global("dropped"), it.global("tango")), (Some(Value::Handle(x)), Some(Value::Handle(y))) if x == y),
        "槽 0 卸下返回该物"
    );
    assert_eq!(
        it.global("px"),
        Some(&Value::Real(700.0)),
        "卸下落单位 x 位（假设档）"
    );
}

/// quest/sound 记账域探针（UI 记账族收官刀）：真 patch common.j 声明面
/// （quest 27 + sound 37 + music 12 + GetAbilitySound×2 全在生效版）走
/// DotA 惯用法——任务板建置/条件项/旗标读回、声源 Create-Start-Stop、
/// 音乐全局态；ItemValue 同款「社区资料常误」点：GetSoundDuration 读的
/// 是 Set 覆盖值（真实文件时长数据面未接，假设档记域注释）
#[test]
fn common_quest_sound_idiom() {
    if MPQ_ROOT.is_none() {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    }
    const PROBE: &str = "
globals
quest q = null
questitem it = null
boolean req = false
boolean en = true
boolean item_done = false
sound s = null
boolean playing0 = true
boolean playing1 = false
integer dur = -1
string ability_snd = \"?\"
endglobals
function ProbeQuestSound takes nothing returns nothing
    set q = CreateQuest()
    call QuestSetTitle(q, \"DotA Allstars\")
    call QuestSetDescription(q, \"5v5\")
    call QuestSetRequired(q, true)
    call QuestSetCompleted(q, false)
    set req = IsQuestRequired(q)
    set en = IsQuestEnabled(q)
    set it = QuestCreateItem(q)
    call QuestItemSetCompleted(it, true)
    set item_done = IsQuestItemCompleted(it)
    call FlashQuestDialogButton()
    call ForceQuestDialogUpdate()
    set s = CreateSound(\"Sound\\Interface\\QuestSecret.wav\", false, false, false, 0, 0, \"\")
    set playing0 = GetSoundIsPlaying(s)
    call StartSound(s)
    call SetSoundVolume(s, 127)
    call SetSoundDuration(s, 3000)
    set dur = GetSoundDuration(s)
    call StopSound(s, false, false)
    set playing1 = GetSoundIsPlaying(s)
    call PlayMusic(\"war3mapMusic\\Main.mp3\")
    call SetMusicVolume(90)
    set ability_snd = GetAbilitySound(\"AHbz\", 0)
    call DestroyQuest(q)
endfunction
";
    let mut units = parse_unit(&[r"Scripts\common.j"]);
    units.push(w3jass::parse(PROBE).expect("探针语法"));
    let mut it = Interp::new();
    it.load(&units);
    it.init_globals().expect("全局初始化");
    it.call("ProbeQuestSound").expect("ProbeQuestSound");
    assert_eq!(
        it.global("req"),
        Some(&Value::Bool(true)),
        "Required 写读回路"
    );
    assert_eq!(
        it.global("en"),
        Some(&Value::Bool(true)),
        "默认 enabled（假设档）"
    );
    assert_eq!(
        it.global("item_done"),
        Some(&Value::Bool(true)),
        "条目完成位读回"
    );
    assert_eq!(it.global("playing0"), Some(&Value::Bool(false)), "建即未播");
    assert_eq!(
        it.global("playing1"),
        Some(&Value::Bool(false)),
        "Stop 清位"
    );
    assert_eq!(
        it.global("dur"),
        Some(&Value::Int(3000)),
        "Duration=Set 覆盖值（假设档）"
    );
    match it.global("ability_snd") {
        Some(Value::Str(s)) => assert!(s.is_empty(), "数据面未接线答空串（假设档）"),
        o => panic!("ability_snd 应为串，实际 {o:?}"),
    }
}

/// UNIT_TYPE_STUNNED 码锚（3.11c）：classify 域 `T_STUNNED` 的语料实证。
/// **原文锚**（比行为等价硬）：生效版 common.j 的初始化式原文
/// `constant unittype UNIT_TYPE_STUNNED = ConvertUnitType(11)`——
/// MPQ 链任一包命中即锚死；语料版本变化（码漂移）即刻红。
/// 附记：classify 族 Convert 是「每次新柄 + 码记账」（memo 是 players/
/// events 某些族的机制），故 `UNIT_TYPE_STUNNED == ConvertUnitType(11)`
/// 恒 false 属**设计**——常量消费走 `IsUnitType(u, UNIT_TYPE_STUNNED)`
/// 行为路径（e2e buff_stun_backfeed 锁）
#[test]
fn unit_type_stunned_code_anchor() {
    let Some(root) = MPQ_ROOT.as_ref() else {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    };
    let mut anchored = false;
    for m in MPQ_CHAIN {
        let Ok(a) = w3mpq::Archive::open(root.join(m)) else {
            continue;
        };
        let Ok(d) = a.read("Scripts\\common.j") else {
            continue;
        };
        for line in String::from_utf8_lossy(&d).lines() {
            if line.contains("UNIT_TYPE_STUNNED") && line.contains("ConvertUnitType(11)") {
                anchored = true;
            }
        }
    }
    assert!(
        anchored,
        "生效版 common.j 应有 UNIT_TYPE_STUNNED = ConvertUnitType(11)"
    );
}

/// 科技族 + GetDyingUnit 探针（复报桩首双收刀）：constant native 七件
/// 全在生效版（探针实证——Tech 族带 constant 前缀，与 Get 触发器族同档）
#[test]
fn common_tech_and_dying_unit_idiom() {
    if MPQ_ROOT.is_none() {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    }
    const PROBE: &str = "
globals
integer max = -1
integer cnt = -1
boolean res = true
endglobals
function ProbeTech takes nothing returns nothing
    call SetPlayerTechMaxAllowed(Player(0), 'Rhme', 3)
    set max = GetPlayerTechMaxAllowed(Player(0), 'Rhme')
    call AddPlayerTechResearched(Player(0), 'Rhme', 1)
    set cnt = GetPlayerTechCount(Player(0), 'Rhme', false)
    set res = GetPlayerTechResearched(Player(0), 'Rhme', false)
endfunction
";
    let mut units = parse_unit(&[r"Scripts\common.j"]);
    units.push(w3jass::parse(PROBE).expect("探针语法"));
    let mut it = Interp::new();
    it.load(&units);
    it.init_globals().expect("全局初始化");
    it.call("ProbeTech").expect("ProbeTech");
    assert_eq!(it.global("max"), Some(&Value::Int(3)), "上限写读回路");
    assert_eq!(it.global("cnt"), Some(&Value::Int(1)), "研究等级累加");
    assert_eq!(it.global("res"), Some(&Value::Bool(true)), "已研究 ↔ true");
    // GetDyingUnit 走事件域测试（真 common.j 声明在 load 面即验）
}

/// 六件族签名锚（长尾桩收官刀）：生效版 common.j 逐行锚死签名原文 +
/// GAME_STATE 三常量值，并**反向锚**两个设计前提——
/// ① `IsUnitInvulnerable` 不存在（Set-only：纯记账无读回消费者的依据）；
/// ② 裸 `ConvertGameState` 不存在（拆分的 ConvertF/IGameState 双 Convert）
#[test]
fn cosmetic_family_signatures_anchor() {
    let Some(root) = MPQ_ROOT.as_ref() else {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    };
    // 生效版声明带对齐空格（native          SetUnit…），分词归一后精确锚
    let expect = [
        "native SetUnitAnimation takes unit whichUnit, string whichAnimation returns nothing",
        "native SetUnitAnimationByIndex takes unit whichUnit, integer whichAnimation returns nothing",
        "native SetUnitAnimationWithRarity takes unit whichUnit, string whichAnimation, raritycontrol rarity returns nothing",
        "native SetUnitColor takes unit whichUnit, playercolor whichColor returns nothing",
        "native SetUnitInvulnerable takes unit whichUnit, boolean flag returns nothing",
        "native AddUnitToStock takes unit whichUnit, integer unitId, integer currentStock, integer stockMax returns nothing",
        "native RemoveUnitFromStock takes unit whichUnit, integer unitId returns nothing",
        "native AddItemToStock takes unit whichUnit, integer itemId, integer currentStock, integer stockMax returns nothing",
        "native RemoveItemFromStock takes unit whichUnit, integer itemId returns nothing",
        "native DisplayTimedTextToPlayer takes player toPlayer, real x, real y, real duration, string message returns nothing",
        "constant native GetFloatGameState takes fgamestate whichFloatGameState returns real",
        "constant igamestate GAME_STATE_DIVINE_INTERVENTION = ConvertIGameState(0)",
        "constant igamestate GAME_STATE_DISCONNECTED = ConvertIGameState(1)",
        "constant fgamestate GAME_STATE_TIME_OF_DAY = ConvertFGameState(2)",
        "constant raritycontrol RARITY_FREQUENT = ConvertRarityControl(0)",
    ];
    let mut text = String::new();
    for m in MPQ_CHAIN {
        if let Ok(a) = w3mpq::Archive::open(root.join(m)) {
            if let Ok(d) = a.read(r"Scripts\common.j") {
                text.push_str(&String::from_utf8_lossy(&d));
            }
        }
    }
    assert!(!text.is_empty(), "生效版 common.j 应至少一包可读");
    let norm = text.split_whitespace().collect::<Vec<_>>().join(" ");
    for e in expect {
        assert!(norm.contains(e), "生效版 common.j 应含签名/常量原文：{e}");
    }
    // 反向锚：unit 族只有 Set 无 Is；ConvertGameState 拆分为 F/I 双 Convert
    assert!(
        !norm.contains("IsUnitInvulnerable"),
        "unit 族应无 IsUnitInvulnerable（Set-only 记账依据）"
    );
    assert!(
        !norm.contains("ConvertGameState takes"),
        "应无裸 ConvertGameState（拆分 ConvertF/IGameState 依据）"
    );
}

/// 六件族行为探针：真 common.j 声明面上跑 DotA 惯用法——GAME_STATE_
/// TIME_OF_DAY 常量柄等价（memo 同码同柄）、Set→Get 对偶读回 6.00、
/// 未设码答 0；表现/库存/文本族无读回（记账直断在 lib 测试），此处锁
/// 真声明面可调不炸 + 常量初始化期 Convert 命中（init_globals 前置）
#[test]
fn cosmetic_stock_and_gamestate_idiom() {
    if MPQ_ROOT.is_none() {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    }
    const PROBE: &str = "
globals
fgamestate tod
real tod_read
real tod_unset
boolean memo_same
boolean rare_same
playercolor blue
unit shop
endglobals
function ProbeCosmetic takes nothing returns nothing
    set tod = GAME_STATE_TIME_OF_DAY
    set memo_same = (ConvertFGameState(2) == GAME_STATE_TIME_OF_DAY)
    set rare_same = (ConvertRarityControl(0) == RARITY_FREQUENT)
    call SetFloatGameState(tod, 6.00)
    set tod_read = GetFloatGameState(tod)
    set tod_unset = GetFloatGameState(ConvertFGameState(9))
    set shop = CreateUnit(Player(0), 'nmrk', 0.0, 0.0, 0.0)
    set blue = PLAYER_COLOR_BLUE
    call SetUnitColor(shop, blue)
    call SetUnitInvulnerable(shop, true)
    call SetUnitAnimation(shop, \"stand work\")
    call SetUnitAnimationByIndex(shop, 6)
    call AddUnitToStock(shop, 'gold', 1, 1)
    call RemoveUnitFromStock(shop, 'gold')
    call DisplayTimedTextToPlayer(Player(2), 0.0, 0.0, 120.0, \"hi\")
endfunction
";
    let mut units = parse_unit(&[r"Scripts\common.j"]);
    units.push(w3jass::parse(PROBE).expect("探针语法"));
    let mut it = Interp::new();
    it.load(&units);
    it.init_globals().expect("全局初始化");
    it.call("ProbeCosmetic").expect("ProbeCosmetic");
    assert_eq!(
        it.global("memo_same"),
        Some(&Value::Bool(true)),
        "F 族 memo 同码同柄"
    );
    assert_eq!(
        it.global("rare_same"),
        Some(&Value::Bool(true)),
        "rarity 族 memo"
    );
    assert_eq!(
        it.global("tod_read"),
        Some(&Value::Real(6.00)),
        "Set→Get 对偶"
    );
    assert_eq!(
        it.global("tod_unset"),
        Some(&Value::Real(0.0)),
        "未设码答 0"
    );
}

/// 发令事件族锚（第一百三十九刀）：事件常量码（38/39/40 玩家单位级、
/// 75/76/77 单位级——生效版 common.j:526-528/585-587）+ 八 native 签名
/// （声明带对齐空格——分词归一锚，92 刀教训）
#[test]
fn issued_order_family_anchors() {
    let Some(root) = MPQ_ROOT.as_ref() else {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    };
    let mut text = String::new();
    for m in MPQ_CHAIN {
        let Ok(a) = w3mpq::Archive::open(root.join(m)) else {
            continue;
        };
        let Ok(d) = a.read(r"Scripts\common.j") else {
            continue;
        };
        text.push_str(&String::from_utf8_lossy(&d));
    }
    if text.is_empty() {
        eprintln!("跳过：common.j 未寻获");
        return;
    }
    for (name, code) in [
        (
            "EVENT_PLAYER_UNIT_ISSUED_ORDER",
            "ConvertPlayerUnitEvent(38)",
        ),
        (
            "EVENT_PLAYER_UNIT_ISSUED_POINT_ORDER",
            "ConvertPlayerUnitEvent(39)",
        ),
        (
            "EVENT_PLAYER_UNIT_ISSUED_TARGET_ORDER",
            "ConvertPlayerUnitEvent(40)",
        ),
        ("EVENT_UNIT_ISSUED_ORDER", "ConvertUnitEvent(75)"),
        ("EVENT_UNIT_ISSUED_POINT_ORDER", "ConvertUnitEvent(76)"),
        ("EVENT_UNIT_ISSUED_TARGET_ORDER", "ConvertUnitEvent(77)"),
    ] {
        assert!(
            text.lines().any(|l| l.contains(name) && l.contains(code)),
            "{name} 应为 {code}"
        );
    }
    // 签名锚（名字 + takes/returns 分词——声明列有对齐空格）
    for (frag, takes, rets) in [
        (
            "native GetIssuedOrderId",
            "takes nothing",
            "returns integer",
        ),
        ("native GetOrderPointX", "takes nothing", "returns real"),
        ("native GetOrderTargetUnit", "takes nothing", "returns unit"),
        ("native OrderId", "takes string", "returns integer"),
        ("native OrderId2String", "takes integer", "returns string"),
        (
            "native GetUnitCurrentOrder",
            "takes unit",
            "returns integer",
        ),
    ] {
        assert!(
            text.lines()
                .any(|l| l.contains(frag) && l.contains(takes) && l.contains(rets)),
            "{frag} 签名应含 {takes} … {rets}"
        );
    }
}

/// 入圈域签名锚（第一百六十八刀）：生效版 common.j 逐行锚死
/// TriggerRegisterUnitInRange 签名原文——endgame-analysis 定案的整局
/// 不终局根因即此 native 被签名零值桩吞掉；锚死签名防语料版本回退
/// （四参含 boolexpr filter，兵线段二 NUO 的三会合点 300 圈注册面）
#[test]
fn inrange_signature_anchor() {
    let Some(root) = MPQ_ROOT.as_ref() else {
        eprintln!("跳过：无 TFT 安装语料");
        return;
    };
    let mut text = String::new();
    for m in MPQ_CHAIN {
        if let Ok(a) = w3mpq::Archive::open(root.join(m)) {
            if let Ok(d) = a.read(r"Scripts\common.j") {
                text.push_str(&String::from_utf8_lossy(&d));
            }
        }
    }
    assert!(!text.is_empty(), "生效版 common.j 应至少一包可读");
    let norm = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let expect =
        "native TriggerRegisterUnitInRange takes trigger whichTrigger, unit whichUnit, real range, boolexpr filter returns event";
    assert!(
        norm.contains(expect),
        "生效版 common.j 应含签名原文：{expect}"
    );
}
