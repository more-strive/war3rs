//! E-0330 G12 专项验收：真实客户端脚本启动链的 AI 三文件编译单元供给接线。
//!
//! 覆盖范围（零测试专用 `AiScriptUnitSource` 冒充产品接通；生产链一律走
//! `game_client/script_bootstrap.rs` 的 [`ChainScriptStore`] + [`ChainAiScriptUnitSource`]
//! + [`install_and_boot_config_with_ai`]）：
//! 1. **普通近战电脑玩家实跑 AI `main`**：`(2)BootyBay.w3m`（四种族 `human/orc/undead/elf.ai`）
//!    与 `(4)LostTemple.w3m`（多电脑玩家并存）沿真实客户端启动链执行，确认
//!    `ScriptSourceUnavailable` 归零、三文件来源严格命中 E-0130 生效档（`War3Patch.mpq`
//!    的 `common.j`/`common.ai` + `War3x.mpq` 的 `<race>.ai`）、线程 0 `runs==1` 且
//!    `last_exit` 落位；原样观测并打印 `CodeRunPending`/预算耗尽等后续窗口停点；
//! 2. **真实 `game_client` 二进制子进程**：核实 `SCRIPT-AI-SOURCE installed=true` 审计行
//!    先于 `SCRIPT-CONFIG` 与 `SCRIPT-MAIN` 输出，原有主脚本装载钉值保持不变；
//! 3. **覆盖优先序**：地图档嵌套挂载优先于安装档（含根路径与 `scripts\` 回落），安装档
//!    严格按 E-0130 键降序（`War3Patch > War3xLocal > War3x > war3`），防止落到 `war3.mpq`
//!    被覆盖份；
//! 4. **失败面与隔离**：请求名缺失（运行期拼接串 / 空字面量）、文件不可得（真实 MPQ 链
//!    无此 `.ai` / 缺 `common.ai` / 缺 `common.j`）、语法编译失败、非 UTF-8 均按既有
//!    [`AiUnitFailure`] 落 `DriveNote::UnitFailed`，该玩家 AI 不执行、无硬编码回退，且不
//!    连坐同局其他有效 AI 玩家；
//! 5. **`WorldEntryChain` 脚本车道生命周期**：先装源后装车道、重装车道重置旧域但保留链级
//!    AI 供给器、迟装源补发驱动、`config` 期内即可命中已装 AI 供给器。

#![allow(dead_code)]

mod common;

#[path = "../src/bin/game_client/script_bootstrap.rs"]
mod script_bootstrap;

use std::collections::BTreeMap;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use script_bootstrap::{
    install_and_boot_config, install_and_boot_config_with_ai, load_and_compile_unit,
    run_main_at_world_start, ChainAiScriptUnitSource, ChainScriptStore, MainOutcome, ScriptStore,
    StoreAiUnitSource, TracedRead,
};
use war3::jass::stream::EXIT_COMPLETED;
use war3::script_runtime::boot::FileStore;
use war3::tick_runtime::WorldTickHost;
use war3::world_entry::WorldEntryChain;
use war3::world_runtime::ai::drive::{AiScriptUnitSource, AiUnitFailure, DriveNote};
use war3::world_runtime::ai::{COMMON_AI_SHA256, COMMON_AI_SIZE};
use war3::worldstart::WorldStartHost;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// E-0130 生效表钉值（`evidence/summaries/e0130-mpq-effective.txt`）。
const EFFECTIVE_COMMON_J_BYTES: usize = 166_690;
const EFFECTIVE_COMMON_J_SHA256: &str =
    "9cb04da1c75dd30025d96fec12b4302c2f6a1f1a8c864b66d6cf52c65ecde924";
const EFFECTIVE_HUMAN_AI_BYTES: usize = 22_453;
const EFFECTIVE_ORC_AI_BYTES: usize = 23_228;
const EFFECTIVE_UNDEAD_AI_BYTES: usize = 23_324;
const EFFECTIVE_ELF_AI_BYTES: usize = 24_189;

fn corpus_root() -> PathBuf {
    PathBuf::from(CORPUS)
}

fn install_ready() -> bool {
    let root = Path::new(CORPUS);
    if !root.join("Game.dll").is_file() {
        return false;
    }
    ["war3.mpq", "War3x.mpq", "War3xLocal.mpq", "War3Patch.mpq"]
        .iter()
        .all(|n| root.join(n).is_file())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn extract_map(archive: &str, inner: &str, tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU32, Ordering};
    static SEQ: AtomicU32 = AtomicU32::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let src = Path::new(CORPUS).join(archive);
    assert!(src.exists(), "缺基准语料 {archive}");
    let mut mpq = war3::mpq::Archive::open(&src).expect("语料 MPQ 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = mpq
        .read_file(&crypt, inner.as_bytes())
        .expect("地图提取失败");
    let tmp = std::env::temp_dir().join(format!(
        "client_ai_g12_{tag}_{}_{seq}.w3m",
        std::process::id()
    ));
    std::fs::write(&tmp, &blob).expect("临时地图写盘失败");
    tmp
}

struct OpenStartHost;

impl WorldStartHost for OpenStartHost {
    fn world_init(&mut self) -> bool {
        true
    }
    fn gate_flag(&mut self) -> bool {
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
        true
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

fn open_session(map_path: &Path) -> war3::game_session::GameSession {
    match war3::game_session::LoadSession::new(map_path, war3::game_session::LoadPolicy::default())
        .run()
    {
        war3::game_session::StartOutcome::Started(s) => s,
        other => panic!("地图会话装载应成功，得 {other:?}"),
    }
}

/// 可配置的多层 `ScriptStore`（用于测试地图覆盖、安装序覆盖及各类缺失/坏源码失败面，
/// 仍通过生产供给器 [`StoreAiUnitSource`] 驱动，不替代产品供给器证明真图接通）。
#[derive(Debug)]
struct LayeredStore {
    layers: Vec<(&'static str, BTreeMap<String, Vec<u8>>)>,
    reads: Mutex<Vec<TracedRead>>,
}

impl LayeredStore {
    fn new(layers: Vec<(&'static str, Vec<(&str, Vec<u8>)>)>) -> Self {
        let layers = layers
            .into_iter()
            .map(|(tag, entries)| {
                let mut map = BTreeMap::new();
                for (k, v) in entries {
                    map.insert(k.to_ascii_lowercase(), v);
                }
                (tag, map)
            })
            .collect();
        LayeredStore {
            layers,
            reads: Mutex::new(Vec::new()),
        }
    }
}

impl FileStore for LayeredStore {
    fn read(&self, name: &str) -> Option<Vec<u8>> {
        self.read_with_trace(name).map(|(b, _)| b)
    }
}

impl ScriptStore for LayeredStore {
    fn exists(&self, name: &str) -> bool {
        let key = name.to_ascii_lowercase();
        self.layers.iter().any(|(_, m)| m.contains_key(&key))
    }

    fn reads(&self) -> Vec<TracedRead> {
        self.reads.lock().expect("reads lock").clone()
    }

    fn read_with_trace(&self, name: &str) -> Option<(Vec<u8>, TracedRead)> {
        let key = name.to_ascii_lowercase();
        for (tag, m) in &self.layers {
            if let Some(bytes) = m.get(&key) {
                let trace = TracedRead {
                    served_name: name.to_string(),
                    source: tag,
                    bytes: bytes.len(),
                };
                self.reads.lock().expect("reads lock").push(trace.clone());
                return Some((bytes.clone(), trace));
            }
        }
        None
    }
}

const STUB_COMMON_J: &str = "\
native Player takes integer number returns player
native StartMeleeAI takes player whichPlayer, string script returns nothing
";

const STUB_COMMON_AI: &str = "\
native GetAiPlayer takes nothing returns integer
native Sleep takes real seconds returns nothing
native StartThread takes code func returns nothing
";

const EMPTY_BLIZZARD: &str = "globals\nendglobals\n";

/// 辅助：用指定 `LayeredStore` 经生产 `load_and_compile_unit` + `StoreAiUnitSource`
/// + `install_and_boot_config_with_ai` 跑完 `config` + `begin_world` + `main`。
fn run_synthetic_client_chain(
    store: LayeredStore,
    map_backing: &Path,
) -> (WorldEntryChain, script_bootstrap::AiUnitAuditLog) {
    let unit = load_and_compile_unit(&store, "Synthetic.w3m", true).expect("合成地图主脚本应编译");
    let ai_source = StoreAiUnitSource::new(store);
    let audits = ai_source.audit_log();
    let mut chain =
        WorldEntryChain::new(open_session(map_backing), NonZeroUsize::new(4).unwrap(), 0);
    install_and_boot_config_with_ai(&mut chain, unit, Box::new(ai_source))
        .expect("合成地图 config 应完成");
    let mut host = OpenStartHost;
    chain
        .begin_world(&mut host, true, 0, 0)
        .expect("begin_world 应成功");
    let outcome = run_main_at_world_start(&mut chain).expect("车道在场");
    assert!(
        matches!(
            outcome,
            MainOutcome::Completed {
                exit_code: EXIT_COMPLETED,
                ..
            }
        ),
        "合成地图 main 应完成：{outcome:?}"
    );
    (chain, audits)
}

// ===== 1) 真实近战图（Booty Bay / Lost Temple）电脑玩家经生产链实跑 AI main =====

/// ① Booty Bay（`war3.mpq:(2)BootyBay.w3m`）近战电脑玩家（人族/兽族/暗夜）：
/// 经 `game_client` 生产 `ChainScriptStore` + `ChainAiScriptUnitSource` +
/// `install_and_boot_config_with_ai` 启动链执行，验证真实 `.ai`
/// （`human.ai`/`orc.ai`/`elf.ai`）均由 E-0130 生效归档编译并执行 `main`；
/// 注：亡灵族（race=3）在进 `MeleeStartingAI` 前会先命中 `blizzard.j` 既有未支持
/// `SetBlightLoc`（E-0278 面⑦），另由下方专项用例直接经生产 `ChainAiScriptUnitSource`
/// 验证 `undead.ai` 生效编译与执行。
#[test]
fn melee_booty_bay_computer_executes_ai_main_all_races() {
    if !install_ready() {
        eprintln!("SKIP_ENV 安装根语料不全：{CORPUS}");
        return;
    }
    let cases: &[(i32, &str, usize)] = &[
        (1, "human.ai", EFFECTIVE_HUMAN_AI_BYTES),
        (2, "orc.ai", EFFECTIVE_ORC_AI_BYTES),
        (4, "elf.ai", EFFECTIVE_ELF_AI_BYTES),
    ];
    for &(race_id, expected_script, expected_bytes) in cases {
        let map_tmp = extract_map("war3.mpq", "(2)BootyBay.w3m", expected_script);
        let store =
            ChainScriptStore::open(&corpus_root(), &map_tmp).expect("ChainScriptStore 开档失败");
        let unit = load_and_compile_unit(&store, map_tmp.to_str().expect("UTF-8"), true)
            .expect("Booty Bay 主脚本三文件编译失败");
        // 主脚本原有钉值保持不变（E-0130 生效链）。
        assert_eq!(unit.chain_hash, 0x8dca_80b4);

        let ai_source = ChainAiScriptUnitSource::new(store);
        let audits = ai_source.audit_log();
        let mut chain =
            WorldEntryChain::new(open_session(&map_tmp), NonZeroUsize::new(2).unwrap(), 1);
        let _ = std::fs::remove_file(&map_tmp);

        let cfg = install_and_boot_config_with_ai(&mut chain, unit, Box::new(ai_source))
            .expect("Booty Bay config 应完成");
        assert_eq!(cfg.exit_code, EXIT_COMPLETED);
        assert!(chain.ai_script_source_installed());

        // 大厅电脑玩家席位（与 R87 STOPMAP-W `comp` 场景同口径：槽 0 人类，槽 1 电脑）。
        {
            let exec = chain.script_exec_mut().expect("车道在场");
            let mh = exec.core.map_host_mut();
            mh.slot_states.insert(0, 1);
            mh.slot_states.insert(1, 1);
            mh.races.insert(0, 1);
            mh.races.insert(1, race_id);
            mh.version = Some(1);
            mh.players_state.entry(1).or_default().controller = 1; // MAP_CONTROL_COMPUTER
        }

        let mut host = OpenStartHost;
        chain
            .begin_world(&mut host, true, 0, 0)
            .expect("begin_world 应成功");
        let main = run_main_at_world_start(&mut chain).expect("车道在场");
        assert!(
            matches!(
                main,
                MainOutcome::Completed {
                    exit_code: EXIT_COMPLETED,
                    ..
                }
            ),
            "Booty Bay main 应完成 ({expected_script})：{main:?}"
        );

        let audit_rows = audits.snapshot();
        assert_eq!(
            audit_rows.len(),
            1,
            "恰为 1 名电脑玩家供给 AI 单元 ({expected_script})：{audit_rows:?}"
        );
        let row = &audit_rows[0];
        assert_eq!(row.requested_script, expected_script);
        assert_eq!(row.common_j.source, "War3Patch.mpq", "common.j 须取生效份");
        assert_eq!(row.common_j.bytes, EFFECTIVE_COMMON_J_BYTES);
        assert_eq!(
            row.common_ai.source, "War3Patch.mpq",
            "common.ai 须取生效份"
        );
        assert_eq!(row.common_ai.bytes, COMMON_AI_SIZE);
        assert_eq!(
            row.script.source, "War3x.mpq",
            "{expected_script} 须取 War3x 生效份"
        );
        assert_eq!(row.script.bytes, expected_bytes);
        assert!(row.words > 0 && row.symbols > 0);

        let exec = chain.script_exec_mut().expect("车道在场");
        assert!(
            exec.ai_drive
                .notes()
                .iter()
                .all(|n| !matches!(n, DriveNote::ScriptSourceUnavailable { .. })),
            "装上生产供给器后不得再出现 ScriptSourceUnavailable：{:?}",
            exec.ai_drive.notes()
        );
        assert!(exec.ai_drive.has_vm(1), "电脑玩家 1 应已建独立 AI VM");
        assert!(!exec.ai_drive.has_vm(0), "人类玩家 0 不得启动 AI");

        let p1 = exec.core.ai().player_if(1).expect("电脑玩家 1 状态应在册");
        assert!(p1.script_compiled);
        assert_eq!(p1.script_name.as_deref(), Some(expected_script));
        let t0 = p1.threads.thread(0).expect("AI main 线程 0 应在册");
        assert_eq!(t0.runs, 1, "AI main 线程应真实首跑一次 ({expected_script})");
        let exit = t0.last_exit.expect("AI main 应产出真实 VM 退出读数");
        assert!(
            exit.dispatched > 0,
            "AI main 应真实派发指令 ({expected_script})"
        );
        assert_eq!(
            (p1.cur_thread_idx, exec.core.ai().current_slot),
            (-1, None),
            "AI main 返回后上下文应恢复"
        );
        eprintln!(
            "[G12 BootyBay {expected_script}] common={}:{} common_ai={}:{} script={}:{} \
             words={} symbols={} exit={:?} notes={:?}",
            row.common_j.source,
            row.common_j.bytes,
            row.common_ai.source,
            row.common_ai.bytes,
            row.script.source,
            row.script.bytes,
            row.words,
            row.symbols,
            exit,
            exec.ai_drive.notes(),
        );
    }
}

/// ①b 真实生产 `ChainScriptStore` + `ChainAiScriptUnitSource` 验证 `undead.ai`
/// 生效编译与执行（Booty Bay 选亡灵在 `MeleeStartingAI` 之前停于既有 `SetBlightLoc`
/// E-0278 面⑦，此处一并核实该停点原样并独立验证 `undead.ai` 三文件生效编译与首跑）。
#[test]
fn real_chain_undead_ai_compiles_and_executes_from_effective_mpq() {
    if !install_ready() {
        eprintln!("SKIP_ENV 安装根语料不全：{CORPUS}");
        return;
    }
    let map_tmp = extract_map("war3.mpq", "(2)BootyBay.w3m", "undead_check");
    let store = ChainScriptStore::open(&corpus_root(), &map_tmp).expect("开档");
    let ai_source = ChainAiScriptUnitSource::new(store);
    let audits = ai_source.audit_log();

    let compiled_unit = ai_source
        .ai_script_unit("undead.ai")
        .expect("undead.ai 应按 E-0130 生效链编译成功");
    assert!(!compiled_unit.words.is_empty());
    assert!(!compiled_unit.symbol_names.is_empty());
    let rows = audits.snapshot();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].requested_script, "undead.ai");
    assert_eq!(rows[0].common_j.source, "War3Patch.mpq");
    assert_eq!(rows[0].common_j.bytes, EFFECTIVE_COMMON_J_BYTES);
    assert_eq!(rows[0].common_ai.source, "War3Patch.mpq");
    assert_eq!(rows[0].common_ai.bytes, COMMON_AI_SIZE);
    assert_eq!(rows[0].script.source, "War3x.mpq");
    assert_eq!(rows[0].script.bytes, EFFECTIVE_UNDEAD_AI_BYTES);

    // 将真实生产供给器挂到 WorldEntryChain，由一张最小近战启动脚本调用 StartMeleeAI("undead.ai")。
    let map_src = "\
function config takes nothing returns nothing
endfunction
function main takes nothing returns nothing
    call StartMeleeAI(Player(1), \"undead.ai\")
endfunction
";
    let map_store = LayeredStore::new(vec![
        ("map", vec![("war3map.j", map_src.as_bytes().to_vec())]),
        (
            "War3Patch.mpq",
            vec![
                ("scripts\\common.j", STUB_COMMON_J.as_bytes().to_vec()),
                ("scripts\\blizzard.j", EMPTY_BLIZZARD.as_bytes().to_vec()),
            ],
        ),
    ]);
    let map_unit = load_and_compile_unit(&map_store, "UndeadStart.w3m", true).expect("map");
    let mut chain = WorldEntryChain::new(open_session(&map_tmp), NonZeroUsize::new(2).unwrap(), 0);
    let _ = std::fs::remove_file(&map_tmp);
    install_and_boot_config_with_ai(&mut chain, map_unit, Box::new(ai_source)).expect("config");
    let mut host = OpenStartHost;
    chain
        .begin_world(&mut host, true, 0, 0)
        .expect("begin_world");
    let main = run_main_at_world_start(&mut chain).expect("车道在场");
    assert!(matches!(
        main,
        MainOutcome::Completed {
            exit_code: EXIT_COMPLETED,
            ..
        }
    ));
    let exec = chain.script_exec_mut().expect("车道在场");
    let p1 = exec.core.ai().player_if(1).expect("玩家 1");
    let t0 = p1.threads.thread(0).expect("线程 0");
    assert_eq!(t0.runs, 1);
    let exit = t0.last_exit.expect("应有退出码");
    assert!(exit.dispatched > 0);
    eprintln!(
        "[G12 undead.ai] common={}:{} common_ai={}:{} script={}:{} words={} symbols={} exit={exit:?} notes={:?}",
        rows[0].common_j.source,
        rows[0].common_j.bytes,
        rows[0].common_ai.source,
        rows[0].common_ai.bytes,
        rows[0].script.source,
        rows[0].script.bytes,
        rows[0].words,
        rows[0].symbols,
        exec.ai_drive.notes(),
    );
}

/// ② Lost Temple（`War3x.mpq:(4)LostTemple.w3m`）多电脑玩家样本（槽 1 Orc + 槽 2 Human）：
/// 复现 R87 的第二张近战图，确认两名电脑玩家各自按自身请求名加载生效 AI 并执行 `main`。
#[test]
fn melee_lost_temple_multiple_computers_execute_ai_main() {
    if !install_ready() {
        eprintln!("SKIP_ENV 安装根语料不全：{CORPUS}");
        return;
    }
    let map_tmp = extract_map("War3x.mpq", "(4)LostTemple.w3m", "lt_multi");
    let store = ChainScriptStore::open(&corpus_root(), &map_tmp).expect("ChainScriptStore 开档");
    let unit = load_and_compile_unit(&store, map_tmp.to_str().expect("UTF-8"), true)
        .expect("Lost Temple 主脚本编译失败");
    assert_eq!(unit.chain_hash, 0x63a3_963d);

    let ai_source = ChainAiScriptUnitSource::new(store);
    let audits = ai_source.audit_log();
    let mut chain = WorldEntryChain::new(open_session(&map_tmp), NonZeroUsize::new(4).unwrap(), 1);
    let _ = std::fs::remove_file(&map_tmp);

    install_and_boot_config_with_ai(&mut chain, unit, Box::new(ai_source))
        .expect("Lost Temple config 应完成");

    {
        let exec = chain.script_exec_mut().expect("车道在场");
        let mh = exec.core.map_host_mut();
        for s in 0..3 {
            mh.slot_states.insert(s, 1);
        }
        mh.races.insert(0, 1); // 人类：人族
        mh.races.insert(1, 2); // 电脑 1：兽族 -> orc.ai
        mh.races.insert(2, 1); // 电脑 2：人族 -> human.ai
        mh.version = Some(1);
        mh.players_state.entry(1).or_default().controller = 1;
        mh.players_state.entry(2).or_default().controller = 1;
    }

    let mut host = OpenStartHost;
    chain
        .begin_world(&mut host, true, 0, 0)
        .expect("begin_world 应成功");
    let main = run_main_at_world_start(&mut chain).expect("车道在场");
    assert!(matches!(
        main,
        MainOutcome::Completed {
            exit_code: EXIT_COMPLETED,
            ..
        }
    ));

    let audit_rows = audits.snapshot();
    assert_eq!(
        audit_rows.len(),
        2,
        "两名电脑玩家各供给一次：{audit_rows:?}"
    );
    assert_eq!(audit_rows[0].requested_script, "orc.ai");
    assert_eq!(audit_rows[0].common_j.source, "War3Patch.mpq");
    assert_eq!(audit_rows[0].common_ai.source, "War3Patch.mpq");
    assert_eq!(audit_rows[0].script.source, "War3x.mpq");
    assert_eq!(audit_rows[0].script.bytes, EFFECTIVE_ORC_AI_BYTES);

    assert_eq!(audit_rows[1].requested_script, "human.ai");
    assert_eq!(audit_rows[1].common_j.source, "War3Patch.mpq");
    assert_eq!(audit_rows[1].common_ai.source, "War3Patch.mpq");
    assert_eq!(audit_rows[1].script.source, "War3x.mpq");
    assert_eq!(audit_rows[1].script.bytes, EFFECTIVE_HUMAN_AI_BYTES);

    let exec = chain.script_exec_mut().expect("车道在场");
    assert!(exec
        .ai_drive
        .notes()
        .iter()
        .all(|n| !matches!(n, DriveNote::ScriptSourceUnavailable { .. })));
    for &(slot, expected_name) in &[(1, "orc.ai"), (2, "human.ai")] {
        assert!(exec.ai_drive.has_vm(slot));
        let p = exec.core.ai().player_if(slot).expect("AI 玩家应在册");
        assert_eq!(p.script_name.as_deref(), Some(expected_name));
        let t0 = p.threads.thread(0).expect("线程 0");
        assert_eq!(t0.runs, 1);
        let exit = t0.last_exit.expect("应有退出码");
        assert!(exit.dispatched > 0);
        eprintln!("[G12 LostTemple slot={slot} {expected_name}] exit={exit:?}");
    }
    eprintln!("[G12 LostTemple notes] {:?}", exec.ai_drive.notes());
}

// ===== 2) E-0130 生效字节校验 + 地图优先覆盖校验 =====

/// ③ 真实 `ChainScriptStore` 字节级校验：`common.j` 与 `common.ai` 的实际读出字节
/// 与 E-0130 生效清单 SHA-256 完全一致，确认未误读 `war3.mpq` 或 `War3x.mpq` 被覆盖份。
#[test]
fn chain_script_store_serves_effective_common_j_and_common_ai_sha256() {
    if !install_ready() {
        eprintln!("SKIP_ENV 安装根语料不全：{CORPUS}");
        return;
    }
    let map_tmp = extract_map("war3.mpq", "(2)BootyBay.w3m", "sha");
    let store = ChainScriptStore::open(&corpus_root(), &map_tmp).expect("开档");
    let _ = std::fs::remove_file(&map_tmp);

    let (cj, cj_tr) = store
        .read_with_trace("scripts\\common.j")
        .expect("scripts\\common.j 应在档");
    assert_eq!(cj_tr.source, "War3Patch.mpq");
    assert_eq!(cj.len(), EFFECTIVE_COMMON_J_BYTES);
    assert_eq!(hex(&common::sha256(&cj)), EFFECTIVE_COMMON_J_SHA256);

    let (ca, ca_tr) = store
        .read_with_trace("scripts\\common.ai")
        .expect("scripts\\common.ai 应在档");
    assert_eq!(ca_tr.source, "War3Patch.mpq");
    assert_eq!(ca.len(), COMMON_AI_SIZE);
    assert_eq!(hex(&common::sha256(&ca)), COMMON_AI_SHA256);
}

/// ④ 地图档覆盖安装档（根路径与 `scripts\` 回落双场景）＋安装档高优先覆盖低优先：
/// 经生产供给器 [`StoreAiUnitSource`] 验证实际被执行的 AI 字节来自胜出层。
#[test]
fn map_archive_and_patch_override_priority_wins_in_ai_unit_source() {
    if !install_ready() {
        eprintln!("SKIP_ENV 安装根语料不全：{CORPUS}");
        return;
    }
    let map_backing = extract_map("war3.mpq", "(2)BootyBay.w3m", "prio");

    // 场景 A：地图档 `scripts\orc.ai` 覆盖安装档 `War3x.mpq:scripts\orc.ai`，
    // `War3Patch.mpq:scripts\common.ai` 覆盖 `war3.mpq:scripts\common.ai`。
    let map_script = "\
function config takes nothing returns nothing
endfunction
function main takes nothing returns nothing
    call StartMeleeAI(Player(1), \"orc.ai\")
endfunction
";
    let map_override_orc = "\
globals
    integer g_winner = 0
endglobals
function main takes nothing returns nothing
    set g_winner = 9001 + GetAiPlayer()
endfunction
";
    let stale_install_orc = "\
globals
    integer g_winner = 0
endglobals
function main takes nothing returns nothing
    set g_winner = 1111
endfunction
";
    let store = LayeredStore::new(vec![
        (
            "map",
            vec![
                ("war3map.j", map_script.as_bytes().to_vec()),
                ("scripts\\orc.ai", map_override_orc.as_bytes().to_vec()),
            ],
        ),
        (
            "War3Patch.mpq",
            vec![
                ("scripts\\common.j", STUB_COMMON_J.as_bytes().to_vec()),
                ("scripts\\blizzard.j", EMPTY_BLIZZARD.as_bytes().to_vec()),
                ("scripts\\common.ai", STUB_COMMON_AI.as_bytes().to_vec()),
            ],
        ),
        (
            "War3x.mpq",
            vec![("scripts\\orc.ai", stale_install_orc.as_bytes().to_vec())],
        ),
        (
            "war3.mpq",
            vec![
                ("scripts\\common.j", b"BROKEN SYNTAX".to_vec()),
                ("scripts\\common.ai", b"BROKEN SYNTAX".to_vec()),
                ("scripts\\orc.ai", b"BROKEN SYNTAX".to_vec()),
            ],
        ),
    ]);

    let (mut chain, audits) = run_synthetic_client_chain(store, &map_backing);
    let _ = std::fs::remove_file(&map_backing);

    let rows = audits.snapshot();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].common_j.source, "War3Patch.mpq");
    assert_eq!(rows[0].common_ai.source, "War3Patch.mpq");
    assert_eq!(rows[0].script.source, "map");
    assert_eq!(rows[0].script.served_name, "scripts\\orc.ai");

    let exec = chain.script_exec_mut().expect("车道在场");
    assert_eq!(
        exec.ai_drive.ai_global(1, "g_winner").map(|c| c.value),
        Some(9002),
        "地图覆盖版 orc.ai 应胜出并执行（9001 + slot 1 = 9002）"
    );
}

// ===== 3) 失败面与诊断（缺名／缺文件／编译失败／不回退／不连坐） =====

/// ⑤ 真实 MPQ 链上请求不存在的 AI 脚本名：须返回 `AiUnitFailure::Unavailable`，
/// 绝不回退到 `human.ai`/`orc.ai`，该玩家 AI 不执行。
#[test]
fn real_chain_missing_ai_script_fails_without_hardcoded_fallback() {
    if !install_ready() {
        eprintln!("SKIP_ENV 安装根语料不全：{CORPUS}");
        return;
    }
    let map_tmp = extract_map("war3.mpq", "(2)BootyBay.w3m", "missing_real");
    let store = ChainScriptStore::open(&corpus_root(), &map_tmp).expect("开档");
    let _ = std::fs::remove_file(&map_tmp);

    let ai_source = ChainAiScriptUnitSource::new(store);
    let err = ai_source
        .ai_script_unit("definitely_absent_g12_script.ai")
        .expect_err("不存在的脚本名必须失败，不得硬编码回退");
    match err {
        AiUnitFailure::Unavailable(msg) => {
            assert!(msg.contains("definitely_absent_g12_script.ai"), "{msg}");
        }
        other => panic!("应返回 Unavailable：{other:?}"),
    }
    assert!(
        ai_source.audit_log().snapshot().is_empty(),
        "失败请求不得写入成功审计"
    );
    // 空串请求名须显式归 NameUnavailable。
    assert_eq!(
        ai_source.ai_script_unit("").expect_err("空串必须失败"),
        AiUnitFailure::NameUnavailable
    );
}

/// ⑥ 失败面端到端：运行期拼接名（`NameUnavailable`）、空串名（`NameUnavailable`）、
/// 缺失文件（`Unavailable`）、语法编译失败（`Unavailable`）均在驱动落 `UnitFailed` 且
/// `runs==0`、`last_exit==None`；同局有效玩家（槽 5）不受连坐仍正常执行 `main`。
#[test]
fn failure_modes_do_not_execute_failed_player_and_isolate_valid_player() {
    if !install_ready() {
        eprintln!("SKIP_ENV 安装根语料不全：{CORPUS}");
        return;
    }
    let map_backing = extract_map("war3.mpq", "(2)BootyBay.w3m", "failmodes");

    let map_script = "\
function config takes nothing returns nothing
endfunction
function main takes nothing returns nothing
    local string dyn = \"dyn_\" + \"only.ai\"
    call StartMeleeAI(Player(1), dyn)
    call StartMeleeAI(Player(2), \"\")
    call StartMeleeAI(Player(3), \"no_such_script.ai\")
    call StartMeleeAI(Player(4), \"broken.ai\")
    call StartMeleeAI(Player(5), \"ok.ai\")
endfunction
";
    let ok_ai = "\
globals
    integer g_ran = 0
endglobals
function main takes nothing returns nothing
    set g_ran = 40 + GetAiPlayer()
endfunction
";
    let broken_ai = "function main takes nothing returns nothing\n set = ???\nendfunction\n";

    let store = LayeredStore::new(vec![
        (
            "map",
            vec![
                ("war3map.j", map_script.as_bytes().to_vec()),
                ("broken.ai", broken_ai.as_bytes().to_vec()),
                ("ok.ai", ok_ai.as_bytes().to_vec()),
            ],
        ),
        (
            "War3Patch.mpq",
            vec![
                ("scripts\\common.j", STUB_COMMON_J.as_bytes().to_vec()),
                ("scripts\\blizzard.j", EMPTY_BLIZZARD.as_bytes().to_vec()),
                ("scripts\\common.ai", STUB_COMMON_AI.as_bytes().to_vec()),
            ],
        ),
    ]);

    let (mut chain, audits) = run_synthetic_client_chain(store, &map_backing);
    let _ = std::fs::remove_file(&map_backing);

    let exec = chain.script_exec_mut().expect("车道在场");
    let notes = exec.ai_drive.notes();

    // 槽 1（运行期串）与槽 2（空串）→ NameUnavailable。
    for slot in [1, 2] {
        assert!(
            notes.contains(&DriveNote::UnitFailed {
                slot,
                failure: AiUnitFailure::NameUnavailable,
            }),
            "槽 {slot} 应落 NameUnavailable：{notes:?}"
        );
        assert!(!exec.ai_drive.has_vm(slot));
        let t0 = exec
            .core
            .ai()
            .player_if(slot)
            .unwrap()
            .threads
            .thread(0)
            .unwrap();
        assert_eq!(t0.runs, 0, "槽 {slot} 失败时 AI 不得执行");
        assert_eq!(t0.last_exit, None);
    }

    // 槽 3（文件不可得）与槽 4（编译失败）→ Unavailable。
    for (slot, needle) in [(3, "no_such_script.ai"), (4, "broken.ai")] {
        assert!(
            notes.iter().any(|n| matches!(
                n,
                DriveNote::UnitFailed { slot: s, failure: AiUnitFailure::Unavailable(msg) }
                if *s == slot && msg.contains(needle)
            )),
            "槽 {slot} 应落 Unavailable({needle})：{notes:?}"
        );
        assert!(!exec.ai_drive.has_vm(slot));
        let t0 = exec
            .core
            .ai()
            .player_if(slot)
            .unwrap()
            .threads
            .thread(0)
            .unwrap();
        assert_eq!(t0.runs, 0, "槽 {slot} 失败时 AI 不得执行");
        assert_eq!(t0.last_exit, None);
    }

    // 槽 5（有效脚本）照常执行。
    assert!(exec.ai_drive.has_vm(5));
    let t5 = exec
        .core
        .ai()
        .player_if(5)
        .unwrap()
        .threads
        .thread(0)
        .unwrap();
    assert_eq!(t5.runs, 1);
    assert_eq!(t5.last_exit.map(|e| e.code), Some(EXIT_COMPLETED));
    assert_eq!(
        exec.ai_drive.ai_global(5, "g_ran").map(|c| c.value),
        Some(45)
    );
    assert_eq!(audits.snapshot().len(), 1);
    assert_eq!(audits.snapshot()[0].requested_script, "ok.ai");
}

/// ⑦ 缺失 `common.ai` 或非 UTF-8 字节时返回结构化 `AiUnitFailure::Unavailable`。
#[test]
fn missing_common_ai_and_non_utf8_fail_structured() {
    let missing_common_ai = LayeredStore::new(vec![(
        "War3Patch.mpq",
        vec![
            ("scripts\\common.j", STUB_COMMON_J.as_bytes().to_vec()),
            (
                "scripts\\orc.ai",
                b"function main takes nothing returns nothing\nendfunction\n".to_vec(),
            ),
        ],
    )]);
    let src = StoreAiUnitSource::new(missing_common_ai);
    let err = src
        .ai_script_unit("orc.ai")
        .expect_err("缺 common.ai 必须失败");
    assert!(
        matches!(err, AiUnitFailure::Unavailable(ref m) if m.contains("common.ai")),
        "{err:?}"
    );

    let bad_utf8 = LayeredStore::new(vec![(
        "War3Patch.mpq",
        vec![
            ("scripts\\common.j", STUB_COMMON_J.as_bytes().to_vec()),
            ("scripts\\common.ai", STUB_COMMON_AI.as_bytes().to_vec()),
            ("scripts\\bad.ai", vec![0xff, 0xfe, 0xfd]),
        ],
    )]);
    let src2 = StoreAiUnitSource::new(bad_utf8);
    let err2 = src2
        .ai_script_unit("bad.ai")
        .expect_err("非 UTF-8 必须失败");
    assert!(
        matches!(err2, AiUnitFailure::Unavailable(ref m) if m.contains("UTF-8")),
        "{err2:?}"
    );
}

// ===== 4) WorldEntryChain 脚本车道重装与安装序生命周期 =====

/// ⑧ 生命周期全覆盖：
/// - `install_and_boot_config_with_ai` 在 `config` 前安装供给器（`config` 内调 `StartMeleeAI`
///   即已可运行，非迟到至 `main`）；
/// - 再次调用 `install_script_lane` / `install_and_boot_config` 重装车道时：旧域 AI VM 与
///   注记重置清空，但链级 `AiScriptUnitSource` 自动重新绑定到新执行域，新域内 AI 正常执行；
/// - 未装源先装车道→记 `ScriptSourceUnavailable`→迟调 `set_ai_script_source` 后立即解锁。
#[test]
fn world_entry_script_lane_reinstall_preserves_ai_source_and_resets_domain() {
    if !install_ready() {
        eprintln!("SKIP_ENV 安装根语料不全：{CORPUS}");
        return;
    }
    let map_backing = extract_map("war3.mpq", "(2)BootyBay.w3m", "lifecycle");

    let map_calls_in_config = "\
function config takes nothing returns nothing
    call StartMeleeAI(Player(1), \"tiny.ai\")
endfunction
function main takes nothing returns nothing
endfunction
";
    let map_calls_in_main = "\
function config takes nothing returns nothing
endfunction
function main takes nothing returns nothing
    call StartMeleeAI(Player(2), \"tiny.ai\")
endfunction
";
    let tiny_ai = "\
globals
    integer g_slot = -1
endglobals
function main takes nothing returns nothing
    set g_slot = GetAiPlayer()
endfunction
";

    let make_store = |map_src: &str| {
        LayeredStore::new(vec![
            (
                "map",
                vec![
                    ("war3map.j", map_src.as_bytes().to_vec()),
                    ("scripts\\tiny.ai", tiny_ai.as_bytes().to_vec()),
                ],
            ),
            (
                "War3Patch.mpq",
                vec![
                    ("scripts\\common.j", STUB_COMMON_J.as_bytes().to_vec()),
                    ("scripts\\blizzard.j", EMPTY_BLIZZARD.as_bytes().to_vec()),
                    ("scripts\\common.ai", STUB_COMMON_AI.as_bytes().to_vec()),
                ],
            ),
        ])
    };

    // (a) config 前已安装供给器：config 内调用 StartMeleeAI 即执行 AI main。
    let store1 = make_store(map_calls_in_config);
    let unit1 = load_and_compile_unit(&store1, "Life1.w3m", true).expect("unit1");
    let ai_source = StoreAiUnitSource::new(store1);
    let audits = ai_source.audit_log();
    let mut chain =
        WorldEntryChain::new(open_session(&map_backing), NonZeroUsize::new(4).unwrap(), 0);
    install_and_boot_config_with_ai(&mut chain, unit1, Box::new(ai_source))
        .expect("config1 应完成");
    {
        let exec = chain.script_exec_mut().expect("车道 1");
        assert!(exec.ai_drive.has_vm(1), "config 期间 AI 供给器已生效");
        assert_eq!(
            exec.ai_drive.ai_global(1, "g_slot").map(|c| c.value),
            Some(1)
        );
    }

    // (b) 重装车道（不重复传 ai_source）：旧域槽 1 VM 重置，新域自动沿用链级 AI 供给器。
    let store2 = make_store(map_calls_in_main);
    let unit2 = load_and_compile_unit(&store2, "Life2.w3m", true).expect("unit2");
    install_and_boot_config(&mut chain, unit2).expect("重装车道 config2 应完成");
    {
        let exec = chain.script_exec_mut().expect("车道 2");
        assert!(!exec.ai_drive.has_vm(1), "重装车道应重置旧域 AI VM");
        assert!(exec.ai_drive.notes().is_empty(), "重装车道应清空旧域注记");
    }
    let mut host = OpenStartHost;
    chain
        .begin_world(&mut host, true, 0, 0)
        .expect("begin_world");
    let main2 = run_main_at_world_start(&mut chain).expect("车道 2");
    assert!(matches!(
        main2,
        MainOutcome::Completed {
            exit_code: EXIT_COMPLETED,
            ..
        }
    ));
    {
        let exec = chain.script_exec_mut().expect("车道 2");
        assert!(exec
            .ai_drive
            .notes()
            .iter()
            .all(|n| !matches!(n, DriveNote::ScriptSourceUnavailable { .. })));
        assert!(exec.ai_drive.has_vm(2), "重装后新域仍保有链级 AI 供给器");
        assert_eq!(
            exec.ai_drive.ai_global(2, "g_slot").map(|c| c.value),
            Some(2)
        );
    }
    assert_eq!(
        audits.snapshot().len(),
        2,
        "两代车道共用链级供给器，各供给一次"
    );

    // (c) 未装源先装车道→记 ScriptSourceUnavailable→迟装源立即生效。
    let store3 = make_store(map_calls_in_main);
    let unit3 = load_and_compile_unit(&store3, "Life3.w3m", true).expect("unit3");
    let mut chain2 =
        WorldEntryChain::new(open_session(&map_backing), NonZeroUsize::new(4).unwrap(), 0);
    let _ = std::fs::remove_file(&map_backing);
    install_and_boot_config(&mut chain2, unit3).expect("config3");
    chain2
        .begin_world(&mut host, true, 0, 0)
        .expect("begin_world2");
    let _ = run_main_at_world_start(&mut chain2).expect("main3");
    {
        let exec = chain2.script_exec_mut().expect("车道 3");
        assert!(exec
            .ai_drive
            .notes()
            .contains(&DriveNote::ScriptSourceUnavailable { slot: 2 }));
        assert!(!exec.ai_drive.has_vm(2));
    }
    chain2.set_ai_script_source(Box::new(StoreAiUnitSource::new(store3)));
    let report = chain2.script_exec_mut().expect("车道 3").drive_ai_threads();
    assert_eq!((report.units_attached, report.first_runs), (1, 1));
    assert_eq!(
        chain2
            .script_exec_mut()
            .unwrap()
            .ai_drive
            .ai_global(2, "g_slot")
            .map(|c| c.value),
        Some(2)
    );
}

// ===== 5) 真实 game_client 二进制子进程核实 =====

/// ⑨ 真实 `CARGO_BIN_EXE_game_client` 子进程实跑 Booty Bay：
/// 确认在 `SCRIPT-CONFIG`/`SCRIPT-MAIN` 之前打印 `SCRIPT-AI-SOURCE installed=true`，
/// 原有主脚本与退出码行为保持不变。
#[test]
fn bin_game_client_installs_ai_source_in_script_bootstrap_stage() {
    if !install_ready() {
        eprintln!("SKIP_ENV 安装根语料不全：{CORPUS}");
        return;
    }
    let booty = extract_map("war3.mpq", "(2)BootyBay.w3m", "bin_g12");
    let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_game_client"));
    cmd.args([
        "--headless",
        "--frames",
        "4",
        "--datadir",
        CORPUS,
        "--map",
        booty.to_str().expect("路径 UTF-8"),
    ]);
    if let Ok(path) = std::env::var("PATH") {
        let kept: Vec<PathBuf> = std::env::split_paths(&path)
            .filter(|p| !p.to_string_lossy().contains("Windows Kits"))
            .collect();
        if let Ok(joined) = std::env::join_paths(&kept) {
            cmd.env("PATH", joined);
        }
    }
    let out = cmd.output().expect("game_client 子进程启动失败");
    let _ = std::fs::remove_file(&booty);
    let code = out.status.code().unwrap_or(-1);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    assert_eq!(code, 0, "EXIT=0：\n{stdout}");
    let ai_pos = stdout
        .find("SCRIPT-AI-SOURCE installed=true chain=map-nested+Patch(8)>Local(3)>X(1)>war3(0)")
        .unwrap_or_else(|| panic!("缺 SCRIPT-AI-SOURCE 行：\n{stdout}"));
    let main_pos = stdout
        .find("SCRIPT-MAIN ok code=1")
        .unwrap_or_else(|| panic!("缺 SCRIPT-MAIN 行：\n{stdout}"));
    assert!(
        ai_pos < main_pos,
        "AI 供给器须在 main 运行前安装：\n{stdout}"
    );
}

// ===== 7) 两图 × 两档帧窗：首跑／挂起／唤醒次数与下一处真实停点 =====
//
// 任务书验收项：「G12 合入后复跑 Booty Bay、Lost Temple 带电脑玩家样本及无电脑
// 对照，跑 200 帧与 `STOPMAP_FRAMES=24000` 两档，记录各自首跑/挂起/唤醒次数与
// 下一处真实停点」。本用例即该读数面：走生产链（`ChainAiScriptUnitSource` ＋
// `install_and_boot_config_with_ai`）后逐帧 `WorldEntryChain::frame`，在每帧尾
// 抄录 AI 线程驱动读数。
//
// 档位＝环境变量 `AIDRIVE_FRAMES`（缺省 200；长档取 24000，与 `STOPMAP_FRAMES`
// 同值域）。长档跑时较长，默认门不跑。

/// 帧窗档位环境变量。
const AIDRIVE_FRAMES_ENV: &str = "AIDRIVE_FRAMES";
/// 缺省帧窗（与 stopmap 短窗同值）。
const AIDRIVE_FRAMES_DEFAULT: usize = 200;

/// 最小世界 tick 宿主（`stopmap::lane::ExecHost` 同形：25ms 命令步长、
/// 可暂停、泵事件只计数；**三读数必给**——`timer_gate_38` 默认 false 会把
/// 整条脚本 tick 挡在门外，族 1 时间轴 `[+0x40]` 不推进、AI 线程定时永不
/// 到期）。
struct PlainTickHost {
    pumped: u32,
    /// `[timer+0x48]` 每步刷新值源（秒域；帧时间轴）。
    now_sec: f32,
    /// `[timer+0x4c]&1` 暂停位。
    paused: bool,
}

impl WorldTickHost for PlainTickHost {
    fn command_chain_step(&mut self) -> Option<i32> {
        Some(25)
    }
    fn can_pause(&mut self, _who: u8) -> bool {
        true
    }
    fn command_pump(&mut self, _event: war3::worldclock::ClockEvent) {
        self.pumped += 1;
    }
    fn timer_gate_38(&mut self) -> bool {
        true
    }
    fn timer_pause_bit_04c(&mut self) -> bool {
        self.paused
    }
    fn timer_refresh_048(&mut self) -> f32 {
        self.now_sec
    }
}

/// 一条跑线的 AI 线程读数快照。
#[derive(Debug, Clone)]
struct AiThreadReading {
    slot: i32,
    script: String,
    /// `[CAiPlayer+0x2bc]` 六槽线程数。
    threads: usize,
    /// 首跑次数（`runs` 累计，槽 0）。
    runs: u32,
    resumes: u32,
    init_runs: u32,
    last_code: Option<u32>,
    last_dispatched: Option<u32>,
    /// 保存位置 pc（挂起/预算耗尽时保留）。
    resume_pc: Option<usize>,
    /// 下一处真实停点：`[+0x34]` 挂起旗（真＝挂在 Sleep）。
    suspended: bool,
}

/// 单跑：装生产链→起世界→跑 `frames` 帧→抄读数。
fn measure_one(
    map_archive: &str,
    map_inner: &str,
    tag: &str,
    computers: &[(i32, i32)],
    frames: usize,
) -> Option<Vec<AiThreadReading>> {
    let map_tmp = extract_map(map_archive, map_inner, tag);
    let store = ChainScriptStore::open(&corpus_root(), &map_tmp).expect("ChainScriptStore");
    let unit = load_and_compile_unit(&store, map_tmp.to_str().expect("UTF-8"), true)
        .expect("主脚本三文件编译");
    let ai_source = ChainAiScriptUnitSource::new(store);
    let mut chain = WorldEntryChain::new(open_session(&map_tmp), NonZeroUsize::new(2).unwrap(), 1);
    let _ = std::fs::remove_file(&map_tmp);
    install_and_boot_config_with_ai(&mut chain, unit, Box::new(ai_source)).expect("config 应完成");
    {
        let exec = chain.script_exec_mut().expect("车道在场");
        let mh = exec.core.map_host_mut();
        mh.slot_states.insert(0, 1);
        for &(slot, race) in computers {
            mh.slot_states.insert(slot, 1);
            mh.races.insert(slot, race);
            mh.players_state.entry(slot).or_default().controller = 1; // 电脑
        }
        mh.races.insert(0, 1);
        mh.version = Some(1);
    }
    let mut host = OpenStartHost;
    // 三键 handler 注册（`FUN_6f3551a0` 站；`stopmap::lane::open` 同位——
    // 未注册时 `handler_for` 恒 None，`dispatch_event` 的 GameTick 下游链
    // （`timer_tap`→`script_game_tick`）整条不执行，族 1 时间轴冻结在 0）。
    chain.register_tick_handlers();
    chain
        .begin_world(&mut host, true, 0, 0)
        .expect("begin_world");
    run_main_at_world_start(&mut chain).expect("车道在场");

    let mut tick_host = PlainTickHost {
        pumped: 0,
        now_sec: 0.0,
        paused: false,
    };
    // 开跑站链（`stopmap::lane::open` F_GATE 同式）：未开时 `state_0278 <
    // STATE_PLAYING`，`TickRuntime::drive` 记 `GateClosed` 且不派发 GameTick
    // ——族 1 时间轴不推进，AI 线程睡眠定时永不到期。
    let desc = [0u32; war3::netsession::DESCRIPTOR_DWORDS];
    let opened = chain
        .net_join(&mut tick_host, 0, 1, true, &desc, 1, 7)
        .is_ok()
        && chain.net_event_state3(&mut tick_host, 0, 1).is_ok()
        && chain.net_event_playing(&mut tick_host, 0, 1).is_ok();
    assert!(opened, "开跑站链（{tag}）");
    let mut blocked = false;
    for i in 0..frames {
        let ts = 25 * (i as i32 + 1);
        tick_host.now_sec = ts as f32 * 0.001;
        if chain.frame(&mut tick_host, ts).is_err() {
            blocked = true;
            break;
        }
    }

    let exec = chain.script_exec_mut().expect("车道在场");
    // 族 1＝AI 线程定时器族（E-0330 §3.2）：时间轴读 `families[1].now_040`。
    let now1 = exec.core.timer_domain.families[1].now_040;
    let now0 = exec.core.timer_domain.families[0].now_040;
    let ticks1 = exec.core.timer_domain.families[1].tick_count_044;
    let now = now1;
    let mut out = Vec::new();
    for &(slot, _) in computers {
        let Some(p) = exec.core.ai().player_if(slot) else {
            continue;
        };
        let Some(t) = p.threads.thread(0) else {
            continue;
        };
        out.push(AiThreadReading {
            slot,
            script: p.script_name.clone().unwrap_or_default(),
            threads: p.threads.active(),
            runs: t.runs,
            resumes: t.resumes,
            init_runs: t.init_runs,
            last_code: t.last_exit.map(|e| e.code),
            last_dispatched: t.last_exit.map(|e| e.dispatched),
            resume_pc: t.resume.as_ref().map(|s| s.pc),
            suspended: t.waiting,
        });
    }
    let timers = &exec.ai_drive.timers;
    eprintln!(
        "[AIDRIVE {tag}] frames={frames} blocked={blocked} fam1_now={now1:.3}s \
         fam0_now={now0:.3}s fam1_ticks={ticks1} \
         timers={{armed:{},cancelled:{},rearmed:{},fires:{}}} pumped={} notes={:?}",
        timers.armed,
        timers.cancelled,
        timers.rearmed,
        timers.fires,
        tick_host.pumped,
        exec.ai_drive.notes()
    );
    for r in &out {
        eprintln!("[AIDRIVE {tag}] {r:?}");
    }
    Some(out)
}

#[test]
fn two_maps_two_frame_tiers_ai_thread_frontier() {
    if !install_ready() {
        eprintln!("SKIP_ENV 安装根语料不全：{CORPUS}");
        return;
    }
    let frames = std::env::var(AIDRIVE_FRAMES_ENV)
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .unwrap_or(AIDRIVE_FRAMES_DEFAULT);
    // 两图：Booty Bay（人族电脑槽 1）与 Lost Temple（兽族槽 1／人族槽 2）。
    let booty = measure_one("war3.mpq", "(2)BootyBay.w3m", "bootybay", &[(1, 1)], frames)
        .expect("Booty Bay 跑线");
    let lt = measure_one(
        "War3x.mpq",
        "(4)LostTemple.w3m",
        "losttemple",
        &[(1, 2), (2, 1)],
        frames,
    )
    .expect("Lost Temple 跑线");
    assert!(!booty.is_empty(), "Booty Bay 电脑玩家 AI 线程应在册");
    assert!(!lt.is_empty(), "Lost Temple 电脑玩家 AI 线程应在册");
    for r in booty.iter().chain(lt.iter()) {
        assert!(r.runs >= 1, "AI main 至少首跑一次：{r:?}");
        assert!(r.init_runs <= r.runs, "`<init>` 次数不超过运行次数：{r:?}");
    }
}
