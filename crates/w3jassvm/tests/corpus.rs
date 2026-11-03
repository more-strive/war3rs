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
    set probe_area_ok = GetRectMaxX(bj_mapInitialPlayableArea) == 0.0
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
        "相机 native 桩全零 → 初始区域边界 0（如实申报桩边界）"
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
