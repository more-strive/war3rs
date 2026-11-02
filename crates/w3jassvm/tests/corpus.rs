//! 官方语料执行验收：解释器必须把引擎装载行为原样跑完。
//!
//! 1. [common.j+Blizzard.j]：全局初始化（引擎装载时逐条求值 580 个全局）零错误；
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

fn parse_unit(names: &[&str]) -> Vec<w3jass::Program> {
    let root = MPQ_ROOT.as_ref().expect("语料在");
    let a = w3mpq::Archive::open(root.join("war3.mpq")).expect("打开 war3.mpq");
    names
        .iter()
        .map(|n| {
            let d = a.read(n).unwrap_or_else(|e| panic!("读取 {n}: {e}"));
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
    // 279（common.j）+ 301（Blizzard.j）
    assert_eq!(it.stats().globals_init, 580);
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
    // 279 + 357
    assert_eq!(it.stats().globals_init, 636);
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
