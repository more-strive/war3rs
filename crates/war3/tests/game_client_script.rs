//! game_client 脚本引导专项验收（2026-11-17 断口消除刀）：实际地图入口的
//! 三文件装载/编译/引导/GameTick 执行链——`script_bootstrap` 模块（bin 侧
//! `#[path]` 双编译接入）+ `CARGO_BIN_EXE_game_client` 子进程断言。
//!
//! **消除的断口**：game_client 此前只做 war3map.j 扫描门（token 级统计），
//! 执行车道只在 war3_game `--script` 路径；本套件钉定实际地图入口的完整链：
//!
//! - **生效覆盖序来源**（勘正 war3_game 单档来源）：`Scripts\common.j`/
//!   `Scripts\Blizzard.j` 生效源=**War3Patch.mpq**（E-0044 键降序
//!   War3Patch(8)>War3xLocal(3)>War3x(1)>war3(0)；E-0130 生效清单胜者钉值
//!   166,690/451,847B——war3.mpq scripts\ 份 113,082/296,643B 被覆盖非生效）；
//!   第三脚本自地图档（E-0098 嵌套挂载面，链首）。
//! - **两站两时点**（E-0211 J3 §5）：config@装载核（`FUN_6f1e99f0`，run_init=
//!   1，`<init>` 先行；EAX==1 过站）先于 begin_world；main@世界启动
//!   （`FUN_6f1ef710`@`FUN_6f1c7fe0`，run_init=0）后于 begin_world。
//! - **最小脚本由入口引导并在 GameTick 触发动作**（非 lane=installed 断言）。
//! - **失败不假开局**：三强制门/编译失败/config 非完成（EAX==1 判定面）/
//!   main 非完成=结构化失败或受阻（bin 面=码 8+不开跑站+不进帧循环）。
//!
//! **当前真实预期（2026-11-17 K⑥ 消费刀更新）**：null 字面量发射 b=2（null
//! 基型 id，E-0211 增补K⑥ §6 唯一必改）落库后，Booty Bay/Plunder Isle 生效链
//! main **执行至完成码 1**（0x13 压栈门 kind 2≠0 过→'H' 编组透传 0→ForceEnumPlayers
//! 掩码重建免疫路径→全程 native 臂无结构化停）；bin 逐站行见测试体钉值。
//! 受阻面（ThirdMissing/Compile/ConfigNonCompletion）照旧全显式——失败仍不假开局。
//!
//! 语料门：testdata 安装根（Game.dll+四 MPQ）缺失即 skip（带原因行，不静默绿）。

#![allow(dead_code)]

#[path = "../src/bin/game_client/script_bootstrap.rs"]
mod script_bootstrap;

use std::cell::RefCell;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

use script_bootstrap::{
    install_and_boot_config, load_and_compile_unit, run_main_at_world_start, BootstrapFailure,
    ChainScriptStore, ConfigReport, MainOutcome, ScriptStore, TracedRead,
};
use war3::jass::stream::EXIT_COMPLETED;
use war3::script_runtime::boot::{FileStore, RunOutcome};
use war3::tick_runtime::{ScriptTickSummary, WorldTickHost};
use war3::world_entry::WorldEntryChain;
use war3::worldstart::WorldStartHost;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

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

/// war3.mpq 档内 (2)BootyBay.w3m 提取到临时盘（world_entry_script/game_client_
/// entry 同法；序号唯一路径防并行互踩）。
fn booty_path(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU32, Ordering};
    static SEQ: AtomicU32 = AtomicU32::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let src = Path::new(CORPUS).join("war3.mpq");
    assert!(src.exists(), "缺基准语料 war3.mpq");
    let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取失败");
    let tmp = std::env::temp_dir().join(format!("client_script_booty_{tag}_{seq}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

// ===== 1) Booty Bay 生效覆盖序三文件单元（装载核期第一段钉值） =====

/// E-0130 生效清单胜者钉值（Scripts\common.j / Scripts\Blizzard.j 自
/// War3Patch.mpq；war3.mpq scripts\ 份被覆盖）。
const PATCH_COMMON_BYTES: usize = 166_690;
const PATCH_BLIZZARD_BYTES: usize = 451_847;

fn booty_unit(tag: &str) -> (script_bootstrap::LoadedUnit, PathBuf) {
    let tmp = booty_path(tag);
    let store = ChainScriptStore::open(&corpus_root(), &tmp).expect("生效覆盖序脚本档链开档");
    // 地图档在档=挂载态（引擎 FUN_6f76ed90≠0 对应面）。
    let unit = load_and_compile_unit(&store, tmp.to_str().expect("路径 UTF-8"), true)
        .expect("Booty Bay 生效链三文件单元装载+编译");
    (unit, tmp)
}

/// ① 生效覆盖序来源钉值：第三名=war3map.j 回落（sidecar 不在档）；common/
/// blizzard 生效源=War3Patch.mpq（E-0130 胜者字节数）；第三名=地图档。哈希链
/// 为产品侧推演值（J3-⑦ 无引擎运行对照），钉值=本语料确定性锚。
#[test]
fn booty_bay_effective_chain_unit_pins() {
    if !install_ready() {
        eprintln!("SKIP_ENV 安装根语料不全：{CORPUS}");
        return;
    }
    let (unit, tmp) = booty_unit("pins");
    let _ = std::fs::remove_file(&tmp);
    assert_eq!(unit.third_name, "war3map.j");
    assert_eq!(unit.resolve_mode, "war3map-fallback");
    let src = |name: &str| -> String {
        for r in &unit.sources {
            if r.served_name == name || r.served_name.ends_with(&format!("\\{name}")) {
                return format!("{}:{}", r.source, r.bytes);
            }
        }
        "missing".to_string()
    };
    assert_eq!(
        src("common.j"),
        format!("War3Patch.mpq:{PATCH_COMMON_BYTES}"),
        "common.j 生效源=E-0130 胜者（War3Patch 166,690B；war3.mpq 份被覆盖）：{:?}",
        unit.sources
    );
    assert_eq!(
        src("blizzard.j"),
        format!("War3Patch.mpq:{PATCH_BLIZZARD_BYTES}"),
        "blizzard.j 生效源=E-0130 胜者（War3Patch 451,847B）：{:?}",
        unit.sources
    );
    assert_eq!(
        src("war3map.j"),
        "map:21075",
        "第三脚本自地图档（嵌套挂载链首）"
    );
    // 编译面（War3Patch 语料当前实测：三文件全过子集编译器；native 声明面
    // 随 patch 语料增大——≥ war3.mpq 份基线 780）。
    assert!(unit.compiled.words.len() > 0, "字流非空");
    assert!(
        unit.compiled.native_decls >= 780,
        "{}",
        unit.compiled.native_decls
    );
    // 哈希链钉值（产品侧推演，J3-⑦ 无引擎运行对照；本语料确定性锚——
    // 生效链与 war3.mpq 被覆盖份 0x7f53_602d〔world_entry_script 锚〕必异）。
    assert_eq!(unit.chain_hash, 0x8dca_80b4, "生效链哈希钉值");
    eprintln!(
        "booty-effective-chain hash={:#x} words={} symbols={} notes={} decls={} types={}",
        unit.chain_hash,
        unit.compiled.words.len(),
        unit.compiled.symbol_names.len(),
        unit.compiled.unsupported.len(),
        unit.compiled.native_decls,
        unit.compiled.type_decls
    );
}

// ===== 2) 最小脚本由入口引导并在 GameTick 触发动作（非 lane=installed） =====

/// 最小脚本（全部构造=体级证据在档：CreateTrigger/TriggerAddAction/
/// TriggerRegisterTimerEvent〔E-0211 增补M/P 注册族〕+ 族1 fire→分发站→动作
/// 环→全局写〔world_entry_script_e0231 §2 同族〕）。
const MINIMAL_SCRIPT: &str = "\
type trigger extends handle
globals
    integer hits = 0
endglobals
function on_fire takes nothing returns nothing
    set hits = hits + 1
endfunction
function config takes nothing returns nothing
endfunction
function main takes nothing returns nothing
    local trigger t = CreateTrigger()
    call TriggerAddAction(t, function on_fire)
    call TriggerRegisterTimerEvent(t, 0.02, false)
endfunction
function read_hits takes nothing returns integer
    return hits
endfunction
";

/// 测试侧注入 store（三文件全最小内容；FileStore+ScriptStore 双实现——
/// 与 main.rs 同一入口函数 [`load_and_compile_unit`] 消费）。
struct TestStore {
    map: RefCell<Vec<(String, Vec<u8>)>>,
    game: RefCell<Vec<(String, Vec<u8>)>>,
    reads: RefCell<Vec<TracedRead>>,
}

impl TestStore {
    fn new(common: &str, blizzard: &str, third: &str) -> Self {
        let map = vec![("war3map.j".to_string(), third.as_bytes().to_vec())];
        let game = vec![
            ("common.j".to_string(), common.as_bytes().to_vec()),
            ("blizzard.j".to_string(), blizzard.as_bytes().to_vec()),
        ];
        TestStore {
            map: RefCell::new(map),
            game: RefCell::new(game),
            reads: RefCell::new(Vec::new()),
        }
    }

    fn read_one(table: &RefCell<Vec<(String, Vec<u8>)>>, name: &str) -> Option<Vec<u8>> {
        table
            .borrow()
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, b)| b.clone())
    }

    fn read_traced(&self, name: &str, source: &'static str, bytes: Vec<u8>) -> Option<Vec<u8>> {
        let n = bytes.len();
        self.reads.borrow_mut().push(TracedRead {
            served_name: name.to_string(),
            source,
            bytes: n,
        });
        Some(bytes)
    }
}

impl FileStore for TestStore {
    fn read(&self, name: &str) -> Option<Vec<u8>> {
        if let Some(b) = Self::read_one(&self.map, name) {
            return self.read_traced(name, "map", b);
        }
        if let Some(b) = Self::read_one(&self.game, name) {
            return self.read_traced(name, "game", b);
        }
        None
    }
}

impl ScriptStore for TestStore {
    fn exists(&self, name: &str) -> bool {
        Self::read_one(&self.map, name).is_some() || Self::read_one(&self.game, name).is_some()
    }

    fn reads(&self) -> Vec<TracedRead> {
        self.reads.borrow().clone()
    }
}

/// 空库脚本（common.j/blizzard.j 最小承载——三文件单元强制门的机制面；
/// 脚本构造证据=world_entry_script_e0231 单源编译同形）。
const EMPTY_LIB: &str = "globals\nendglobals\n";

/// 合并 host（world_entry_script ExecHost 同纪律）：worldstart 全门放行+车道
/// 读数（gate=开/pause=可置/now=ts 算术秒——+0x48 值源写方未证=E-0231 未决⑧
/// 显式输入）+有限信用。
struct EntryHost {
    credit: u32,
    paused_04c: bool,
    now_sec: f32,
}

impl WorldStartHost for EntryHost {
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

impl WorldTickHost for EntryHost {
    fn command_chain_step(&mut self) -> Option<i32> {
        if self.credit == 0 {
            return None;
        }
        self.credit -= 1;
        Some(25)
    }
    fn timer_gate_38(&mut self) -> bool {
        true
    }
    fn timer_pause_bit_04c(&mut self) -> bool {
        self.paused_04c
    }
    fn timer_refresh_048(&mut self) -> f32 {
        self.now_sec
    }
    fn can_pause(&mut self, _who: u8) -> bool {
        true
    }
    fn command_pump(&mut self, _event: war3::worldclock::ClockEvent) {}
    fn hud_refresh(&mut self, _cause: war3::tick_runtime::HudRefreshCause) {}
}

fn script_tick_summaries(journal: &[war3::tick_runtime::JournalEntry]) -> Vec<ScriptTickSummary> {
    journal
        .iter()
        .filter_map(|e| match e.op {
            war3::tick_runtime::JournalOp::ScriptTick { summary } => Some(summary),
            _ => None,
        })
        .collect()
}

fn total(s: &ScriptTickSummary) -> u32 {
    s.family1_fires + s.other_family_fires
}

/// main 完成后读回全局（宿主推进面读法=world_entry_script 同形）。
fn read_hits(chain: &mut WorldEntryChain) -> i32 {
    match chain.script_run_named("read_hits", false) {
        Some(RunOutcome::Ran { result, .. }) => result.expect("vm err").return_value,
        other => panic!("read_hits 应运行：{other:?}"),
    }
    .expect("read_hits 返回值")
}

/// ② 最小脚本全链：装载核期（解析→单元→编译→车道→config〔init 先行〕）→
/// begin_world → main@世界启动期（arming 真执行）→ GameTick 帧 → 族1 fire→
/// 分发站→动作环→全局副作用（hits=1 读回）。**不断言 lane=installed**——
/// 断言到 GameTick 动作执行与副作用。
#[test]
fn minimal_script_entry_boot_fires_on_gametick() {
    let store = TestStore::new(EMPTY_LIB, EMPTY_LIB, MINIMAL_SCRIPT);
    let unit = load_and_compile_unit(&store, "TestMap.w3m", true).expect("最小脚本三文件单元");
    assert_eq!(unit.third_name, "war3map.j");
    assert_eq!(unit.resolve_mode, "war3map-fallback");
    // sidecar 不在档才回落（"TestMap.j" 未注入）；test-侧 store reads 非空。
    assert!(
        !unit.sources.is_empty(),
        "审计 trace 应承载生效读面：{:?}",
        unit.sources
    );

    let mut chain = WorldEntryChain::new(
        {
            let tmp = booty_path("minimal_session");
            let out = war3::game_session::LoadSession::new(
                &tmp,
                war3::game_session::LoadPolicy::default(),
            )
            .run();
            let _ = std::fs::remove_file(&tmp);
            match out {
                war3::game_session::StartOutcome::Started(s) => s,
                other => panic!("Booty Bay 会话（车道宿主载体）应成功，得 {other:?}"),
            }
        },
        NonZeroUsize::new(2).unwrap(),
        1,
    );
    let mut host = EntryHost {
        credit: 1000,
        paused_04c: false,
        now_sec: 0.0,
    };

    // 装载核期（begin_world 之前）：车道安装+config（init 先行）。
    let report: ConfigReport =
        install_and_boot_config(&mut chain, unit).expect("config@装载核应完成");
    assert_eq!(report.exit_code, EXIT_COMPLETED);
    assert_eq!(report.init.ran, 1, "单 <init>（run_init=1 引擎形）");
    assert_eq!(report.init.completed, 1, "<init> 至完成");
    assert!(chain.script_lane_installed());

    // 世界启动编排（begin_world）→ main@世界启动期 → 开跑站（F3 三站显式
    // 注入；触发源未证=E-0231 沿留——车道 fire 需 PLAYING 门，仅帧驱动面）。
    chain.register_tick_handlers();
    chain
        .begin_world(&mut host, true, 0, 0)
        .expect("world start");
    let main = run_main_at_world_start(&mut chain).expect("车道在场");
    let MainOutcome::Completed { exit_code, .. } = main else {
        panic!("最小脚本 main 应完成：{main:?}")
    };
    assert_eq!(
        exit_code, EXIT_COMPLETED,
        "main 完成码==1（EAX==1 判定同源）"
    );

    // P③ 边界（显式输入）：eval kind 双字段默认 0=引擎 kind==0 不评估——
    // 触发器通路分发站真评估需显式注入（world_entry_script_e0231 §2 同缝）。
    {
        let triggers: Vec<i32> = chain
            .script_exec_mut()
            .expect("车道在场")
            .core
            .registry
            .registrations()
            .iter()
            .map(|r| r.trigger)
            .collect();
        assert_eq!(triggers.len(), 1, "main arming 应登记一触发器");
        chain
            .script_exec_mut()
            .unwrap()
            .core
            .host
            .set_eval_kinds(triggers[0], 2, 2);
    }

    // 开跑站（F3 三站显式注入——车道 fire 需 PLAYING 门）。
    {
        let desc = [0u32; war3::netsession::DESCRIPTOR_DWORDS];
        assert!(chain.net_join(&mut host, 0, 1, true, &desc, 1, 7).is_ok());
        assert!(chain.net_event_state3(&mut host, 0, 1).is_ok());
        assert!(chain.net_event_playing(&mut host, 0, 1).is_ok());
        chain.world_mut().session.records[0].cmd_buffer_0284 = 25;
    }

    // GameTick 帧驱动：未到期帧（now=0.0 < due=0.02）零 fire；到期帧
    // （ts=25 → now=0.025 ≥ 0.02）族1 fire→动作执行。
    host.now_sec = 0.0;
    chain.frame(&mut host, 0).expect("frame 驱动");
    assert!(
        script_tick_summaries(chain.ticks().journal())
            .iter()
            .all(|s| total(s) == 0),
        "due 前帧零 fire"
    );
    host.now_sec = 25.0 / 1000.0;
    chain.frame(&mut host, 25).expect("frame 驱动");
    let summaries = script_tick_summaries(chain.ticks().journal());
    assert!(
        summaries.iter().any(|s| s.family1_fires >= 1
            && s.trigger_fires >= 1
            && s.actions_run >= 1
            && s.action_errors == 0),
        "到期子步应真执行（族1 fire→动作环）：{summaries:?}"
    );
    assert_eq!(read_hits(&mut chain), 1, "全局副作用读回（动作真实执行）");
}

// ===== 3) 失败面（结构化；不假开局） =====

/// ③a 三强制门：第三脚本缺失=UnitLoad·ThirdMissing（FUN_6f1efac0 无条件门；
/// common/blizzard 在档——装载序 common→blizzard→第三名，前两门先过才轮到
/// 第三门）。
#[test]
fn unit_missing_third_is_structured() {
    // 地图档空（无 war3map.j）；common/blizzard 在档。
    let empty = TestStore {
        map: RefCell::new(Vec::new()),
        game: RefCell::new(vec![
            ("common.j".to_string(), EMPTY_LIB.as_bytes().to_vec()),
            ("blizzard.j".to_string(), EMPTY_LIB.as_bytes().to_vec()),
        ]),
        reads: RefCell::new(Vec::new()),
    };
    let err = load_and_compile_unit(&empty, "TestMap.w3m", true)
        .err()
        .expect("第三缺失应失败");
    match err {
        BootstrapFailure::UnitLoad(war3::script_runtime::boot::UnitLoadError::ThirdMissing {
            name,
        }) => assert_eq!(name, "war3map.j"),
        other => panic!("应 ThirdMissing：{other:?}"),
    }
}

/// ③b 编译失败=Compile（词法/语法面结构化透出）。
#[test]
fn compile_failure_is_structured() {
    let bad = "function config takes nothing returns nothing\n endfunction\nfunction main takes nothing returns nothing\n set = 1\nendfunction\n";
    let store = TestStore::new(EMPTY_LIB, EMPTY_LIB, bad);
    let err = load_and_compile_unit(&store, "TestMap.w3m", true)
        .err()
        .expect("坏源应失败");
    assert!(
        matches!(err, BootstrapFailure::Compile(_)),
        "应 Compile：{err:?}"
    );
}

/// ③c config 非完成=ConfigNonCompletion（装载核失败面：引擎 EAX==1 判定；
/// 未转录 native 经桥结构化停——如实受阻不静默）。
#[test]
fn config_non_completion_is_structured() {
    let script = "\
type trigger extends handle
globals
    integer pad = 1
endglobals
function config takes nothing returns nothing
    call SetTimeOfDay(12.00)
endfunction
function main takes nothing returns nothing
endfunction
";
    let store = TestStore::new(EMPTY_LIB, EMPTY_LIB, script);
    let unit = load_and_compile_unit(&store, "TestMap.w3m", true).expect("单元装载");
    let mut chain = WorldEntryChain::new(
        {
            let tmp = booty_path("cfgblock_session");
            let out = war3::game_session::LoadSession::new(
                &tmp,
                war3::game_session::LoadPolicy::default(),
            )
            .run();
            let _ = std::fs::remove_file(&tmp);
            match out {
                war3::game_session::StartOutcome::Started(s) => s,
                other => panic!("Booty Bay 会话应成功，得 {other:?}"),
            }
        },
        NonZeroUsize::new(2).unwrap(),
        1,
    );
    let err = install_and_boot_config(&mut chain, unit)
        .err()
        .expect("config 未支持 native 应结构化失败");
    let BootstrapFailure::ConfigNonCompletion { init, detail } = err else {
        panic!("应 ConfigNonCompletion：{err:?}")
    };
    assert!(
        detail.contains("SetTimeOfDay"),
        "停点 native 如实：{detail}"
    );
    assert_eq!(init.ran, 1, "<init> 先行（引擎形）");
    // 未假开局：config 失败面在档时 main 不应被调用（调用方纪律）——车道虽
    // 已安装，main 站属世界启动期，装载核失败即止。
}

// ===== 4) bin 级 Booty Bay 生效链：逐站输出+main 完成码 1（K⑥ null 域落码） =====

/// 正式入口实跑（`CARGO_BIN_EXE_game_client`）：--map Booty Bay+--datadir
/// 语料根。当前真实预期（2026-11-17 K⑥ 消费刀：null 发射 b=2 落库，实测钉值）：
/// 三文件单元生效源=War3Patch（chain_hash=0x8dca80b4）；config 完成（码 1）；
/// **main 执行至完成码 1**（0x13 门 kind 2 过→编组透传→ForceEnumPlayers null
/// 免疫→无结构化停）；无 --open-gate=不开跑站（GATE-CLOSED reason=no-open-gate
/// ——触发源未证 E-0231 沿留）→帧循环预算 4 帧照走→exit 0。**不假开局红线
/// 新形沿守**：不宣称可玩（PLAYABILITY playable=false——closed/pending/unsupported
/// 如实），无 GATE-OPENED。
#[test]
fn bin_booty_effective_chain_main_completes() {
    if !install_ready() {
        eprintln!("SKIP_ENV 安装根语料不全：{CORPUS}");
        return;
    }
    let booty = booty_path("binmain");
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
    // WARP 配方（game_client_entry 同款）：PATH 剥 Windows Kits。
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
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    eprintln!("exit={code}\n{stdout}\n-- stderr: {stderr}");
    // 生效链逐站输出（装载核期）。
    assert!(
        stdout
            .contains("SCRIPT-UNIT third=war3map.j resolve=war3map-fallback common=War3Patch.mpq:"),
        "缺 SCRIPT-UNIT 生效链行：\n{stdout}"
    );
    assert!(
        stdout.contains("chain_hash=0x8dca80b4"),
        "缺生效链哈希钉值：\n{stdout}"
    );
    assert!(
        stdout.contains(
            "SCRIPT-COMPILE words=69592 symbols=3392 notes=1002 native_decls=1160 type_decls=91"
        ),
        "编译行钉值（K⑥ null 发射修复后应不变——仅既有 null 发射臂 b 域变更）：\n{stdout}"
    );
    // config@装载核：完成（引擎 EAX==1 判定面）。
    assert!(
        stdout.contains("SCRIPT-CONFIG ok code=1"),
        "config 应完成：\n{stdout}"
    );
    assert!(
        stdout.contains("WORLD-STARTED"),
        "begin_world 应过：\n{stdout}"
    );
    // main@世界启动期：**完成码 1**（K⑥ null 域落码——如实推进非假开局）。
    assert!(
        stdout.contains("SCRIPT-MAIN ok code=1 (world-start station)"),
        "main 应至完成码 1（K⑥ null 域修复）：\n{stdout}"
    );
    assert!(
        !stdout.contains("SCRIPT-MAIN-BLOCKED"),
        "旧受阻行不得再现：\n{stdout}"
    );
    // 无 --open-gate：不开跑站（触发源未证沿留），帧循环照走预算帧。
    assert!(
        stdout.contains("GATE-CLOSED reason=no-open-gate"),
        "缺 GATE-CLOSED 行：\n{stdout}"
    );
    assert!(
        !stdout.contains("GATE-OPENED"),
        "未注入三站不得开跑站：\n{stdout}"
    );
    assert_eq!(code, 0, "main 完成+预算帧=exit 0：\n{stdout}");
    assert!(
        stdout.contains("exit=budget-frames"),
        "预算帧退场：\n{stdout}"
    );
    // 不假开局红线新形：不宣称可玩（live 纪律 E-0206/E-0104）。
    assert!(
        stdout.contains("PLAYABILITY playable=false"),
        "不宣称可玩（closed/pending/unsupported 如实）：\n{stdout}"
    );
    assert!(
        !stdout.contains("live_violations=1"),
        "零 Live 违例：\n{stdout}"
    );
}

// ===== 5) bin 级第二 melee 图（Plunder Isle）：main 完成码 1+开跑站链复活 =====

/// war3.mpq 档内 melee 图提取（通用形——Booty Bay 外第二/第三 melee 图）。
fn melee_path(archive_name: &str, tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicU32, Ordering};
    static SEQ: AtomicU32 = AtomicU32::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let src = Path::new(CORPUS).join("war3.mpq");
    assert!(src.exists(), "缺基准语料 war3.mpq");
    let mut archive = war3::mpq::Archive::open(&src).expect("war3.mpq 打开失败");
    let crypt = war3::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, archive_name.as_bytes())
        .expect("melee 图提取失败");
    let tmp = std::env::temp_dir().join(format!("client_script_melee_{tag}_{seq}.w3m"));
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    tmp
}

/// 第二 melee 图钉值（2026-11-17 K⑥ 消费刀实测）：Plunder Isle 生效链
/// （chain_hash=0x531fe96c/words=70662）main **执行至完成码 1**；--open-gate
/// 三站显式注入→GATE-OPENED state=GAME_STATE_PLAYING→世界帧驱动 game_ticks
/// 真推进（受预算帧支配；世界引擎面非脚本面如实计数）。Booty Bay 之外的第
/// 二张 melee 语料互证=非单图特调（E-0253 melee 71 名传递面同域支撑）。
#[test]
fn bin_second_melee_map_main_completes_gate_opens() {
    if !install_ready() {
        eprintln!("SKIP_ENV 安装根语料不全：{CORPUS}");
        return;
    }
    let plunder = melee_path("(2)PlunderIsle.w3m", "plunder");
    let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_game_client"));
    cmd.args([
        "--headless",
        "--frames",
        "8",
        "--open-gate",
        "--credit",
        "64",
        "--datadir",
        CORPUS,
        "--map",
        plunder.to_str().expect("路径 UTF-8"),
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
    let _ = std::fs::remove_file(&plunder);
    let code = out.status.code().unwrap_or(-1);
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    eprintln!("exit={code}\n{stdout}");
    assert!(
        stdout.contains("SESSION-STARTED map=Plunder Isle players=2"),
        "Plunder Isle 会话：\n{stdout}"
    );
    assert!(
        stdout.contains("chain_hash=0x531fe96c"),
        "Plunder Isle 生效链哈希钉值：\n{stdout}"
    );
    assert!(
        stdout.contains("SCRIPT-COMPILE words=70662 symbols=3395 notes=1002"),
        "Plunder Isle 编译钉值：\n{stdout}"
    );
    assert!(
        stdout.contains("SCRIPT-MAIN ok code=1 (world-start station)"),
        "main 应至完成码 1：\n{stdout}"
    );
    // 开跑站链（显式注入）：NONE→JOINED→STATE_3→PLAYING。
    assert!(
        stdout.contains("GATE-OPENED state=GAME_STATE_PLAYING"),
        "三站注入应开跑站：\n{stdout}"
    );
    assert!(
        stdout.contains("game_ticks=21 game_ticks_pumped=21"),
        "世界帧驱动真推进（8 预算帧实测钉值）：\n{stdout}"
    );
    assert_eq!(code, 0, "exit 0：\n{stdout}");
    assert!(
        stdout.contains("PLAYABILITY playable=false"),
        "开跑站≠可玩宣称（live 纪律沿守）：\n{stdout}"
    );
}
