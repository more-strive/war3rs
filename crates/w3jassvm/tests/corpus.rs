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
