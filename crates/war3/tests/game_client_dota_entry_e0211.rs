//! game_client 世界入口接缝验收（DotA v6.83d 保护图·菜单 Play 最小装载策略；
//! 2026-12-11「进不去游戏界面」回归）。
//!
//! 证据锚（在库，零新取证）：E-0211 增补J3（三文件单元＋config@装载核先于
//! begin_world；第三脚本读面 `FUN_6f1f0910`＝先按名直查、后 `scripts\` 前缀
//! 回落）；E-0212（DotA 在档性矩阵·顶名 `war3map.j` ○；增补语料事实：
//! `scripts\war3map.j` 在档 3,169,637B）；E-0231 事实A 十三段（第 11 段
//! FUN_6f7e3200 JASS VM 会话建立）。
//!
//! 钉定的接缝规则（组合根 `game_client/main.rs::jass_gate_effective`）：菜单
//! Play 最小装载策略（base_files=["war3map.w3i"]）不读 war3map.j——会话
//! `script_runtime().source()` 恒空（JASS-GATE 快照=no-source），而脚本由
//! bootstrap 的 `scripts\` 回落链装进车道。世界启动期生效门取「车道装成」而非
//! 会话快照：`begin_world` 必须通过。此前门恒关→`JASS-FAILED` 码 6，DotA
//! 永远进不了世界相位。
//!
//! 2026-12-15 进局回归：运行期串接通后，旧的 Blocked 预期已过期。
//! E-0211 J3（FUN_6f1ef710）要求 main 在预算内返回完成码 1。完成脚本与
//! 开启对局走时是独立步骤，此处不注入走时门、不声明可玩。
//!
//! 语料门：testdata 安装根（Game.dll+四 MPQ）或 DotA 缺失即 skip（带原因行）。
//! 单独验收时设置 WAR3_REQUIRE_DOTA_CORPUS=1，缺少任一文件必须失败。

#![allow(dead_code)]

mod common;

#[path = "../src/bin/game_client/script_bootstrap.rs"]
mod script_bootstrap;

use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use script_bootstrap::{
    install_and_boot_config, load_and_compile_unit, run_main_at_world_start, ChainScriptStore,
    MainOutcome,
};
use war3::game_session::{LoadPolicy, LoadSession, StartOutcome};
use war3::world_entry::{ChainPhase, WorldEntryChain};
use war3::worldstart::WorldStartHost;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// DotA 语料身份门（容器哈希登记集与 `tests/mapload_e0212.rs` 同源）。
const DOTA_SHA256: [&str; 2] = [
    "f7bbaad8b405a803b9355dbd55628c7cb5857e8f9f0af6bd278cd34c43c2140c",
    "326d7ea8fb2bf20bd540259ebc3e80d398cf1be79fe1827691927c9008107495",
];

/// DotA 第三脚本字节长（`scripts\war3map.j`）。
const DOTA_SCRIPT_BYTES: usize = 3_169_637;

fn missing_corpus(root: &Path, map: &Path) -> Option<PathBuf> {
    [
        "Game.dll",
        "war3.mpq",
        "War3x.mpq",
        "War3xLocal.mpq",
        "War3Patch.mpq",
    ]
    .iter()
    .map(|name| root.join(name))
    .chain(std::iter::once(map.to_owned()))
    .find(|path| !path.is_file())
}

fn dota_path() -> PathBuf {
    Path::new(CORPUS).join("../DotA v6.83d.w3x")
}

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 组合根 `ClientHost` 同形：worldstart 全门放行；`jass_session` 读数=世界
/// 启动期生效门（本测=车道装成；`--jass-gate closed` 注入位由 bin 单元测试钉）。
struct LaneGateHost {
    jass: bool,
}

impl WorldStartHost for LaneGateHost {
    fn gate_flag(&mut self) -> bool {
        true
    }
    fn world_init(&mut self) -> bool {
        true
    }
    fn session_switch_reset(&mut self) -> bool {
        true
    }
    fn gate_0x104(&mut self) -> bool {
        true
    }
    fn mapset_ready(&mut self) -> bool {
        true
    }
    fn jass_session(&mut self, _arg: u32, _extras_ok: bool) -> bool {
        self.jass
    }
    fn rate_idx_param(&mut self) -> u32 {
        0
    }
    fn probe_0210a0(&mut self) -> bool {
        true
    }
    fn cgameui_present(&mut self) -> bool {
        true
    }
    fn in_game_mode(&mut self) -> bool {
        true
    }
    fn gfx_adapter_ok(&mut self) -> bool {
        true
    }
    fn has_pending_result(&mut self) -> bool {
        false
    }
}

/// 最小装载策略会话（会话快照空）→bootstrap 装车道→生效门取车道→
/// `begin_world` 过终门（WorldInitialized）。
#[test]
fn dota_minimal_policy_reaches_world_entry_via_lane_gate() {
    let path = dota_path();
    if let Some(missing) = missing_corpus(Path::new(CORPUS), &path) {
        assert!(
            std::env::var_os("WAR3_REQUIRE_DOTA_CORPUS").as_deref() != Some("1".as_ref()),
            "严格验收缺少语料：{}",
            missing.display()
        );
        eprintln!("SKIP_ENV 缺少语料：{}", missing.display());
        return;
    }
    let blob = std::fs::read(&path).expect("读 DotA 语料");
    let got = hex(&common::sha256(&blob));
    assert!(
        DOTA_SHA256.contains(&got.as_str()),
        "DotA 语料身份漂移：{got}（新身份须先登记，tests/mapload_e0212.rs 同集）"
    );

    // ① 最小装载策略会话（菜单 Play 交接同策略）：脚本不读→快照空。
    let policy = LoadPolicy {
        base_files: &["war3map.w3i"],
    };
    let session = match LoadSession::new(&path, policy).run() {
        StartOutcome::Started(s) => s,
        other => panic!("DotA 最小装载策略应起会话，得 {other:?}"),
    };
    assert!(
        session.script_runtime().source().is_none(),
        "最小装载策略不读 war3map.j——会话快照恒空（JASS-GATE no-source 面）"
    );
    assert_eq!(session.player_count_declared(), Some(10));
    let slots = NonZeroUsize::new(10).expect("槽数");
    let mut chain = WorldEntryChain::new(session, slots, 1);

    // ② 装载核期（begin_world 之前）：`scripts\` 回落装载三文件单元→编译→
    //    车道安装→config。
    let map_str = path.to_str().expect("路径 UTF-8").to_string();
    let store = ChainScriptStore::open(Path::new(CORPUS), &path).expect("脚本档链开档");
    let unit =
        load_and_compile_unit(&store, &map_str, true).expect("DotA 三文件单元（scripts\\ 回落）");
    assert_eq!(
        unit.third_name, "war3map.j",
        "第三脚本名=FUN_6f76e2d0 运行期拼接"
    );
    // 第三脚本读面 trace：`scripts\` 回落命中地图档成员（字节长钉值）。
    let third_trace = unit
        .sources
        .iter()
        .find(|r| r.served_name.ends_with("war3map.j"))
        .expect("第三脚本读面 trace 在案");
    assert_eq!(
        third_trace.source, "map",
        "第三脚本生效源=地图档（嵌套挂载链首）"
    );
    assert_eq!(
        third_trace.bytes, DOTA_SCRIPT_BYTES,
        "scripts\\war3map.j 字节长"
    );
    let mut compile_notes = std::collections::BTreeMap::new();
    for note in &unit.compiled.unsupported {
        *compile_notes.entry(note.what).or_insert(0usize) += 1;
    }
    eprintln!("DOTA-COMPILE-NOTES {compile_notes:?}");
    let report = install_and_boot_config(&mut chain, unit).expect("config@装载核应完成");
    eprintln!("DOTA-CONFIG {report:?}");
    assert_eq!(
        report.exit_code, 1,
        "config 完成码==1（EAX==1 判定面，E-0211 J3）"
    );
    assert!(
        chain.script_lane_installed(),
        "脚本车道装成＝世界启动期生效门的有效输入"
    );

    // ③ 世界启动编排：生效门=车道装成（组合根 jass_gate_effective 同规则）。
    let mut host = LaneGateHost {
        jass: chain.script_lane_installed(),
    };
    chain.register_tick_handlers();
    chain
        .begin_world(&mut host, true, 0, 0)
        .expect("生效门取车道——DotA 应过世界启动编排终门");
    assert_eq!(
        chain.chain_phase(),
        ChainPhase::WorldInitialized,
        "世界编排终门已过、走时门未开"
    );

    // ④ E-0211 J3（e0211j-c-thunk）：main 的成功判据为 EAX==1。
    // 不固定内部返回值或指令数，只检查确实执行且未超出预算。
    let main = run_main_at_world_start(&mut chain).expect("车道在场");
    eprintln!("DOTA-MAIN {main:?}");
    assert!(
        matches!(
            main,
            MainOutcome::Completed { exit_code: 1, dispatched, .. }
                if (1..=war3::script_runtime::boot::BOOT_OP_LIMIT).contains(&dispatched)
        ),
        "DotA main 应在启动预算内完成：{main:?}"
    );
    assert_eq!(chain.chain_phase(), ChainPhase::WorldInitialized);
}
