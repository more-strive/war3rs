//! B8 对局纵深 e2e v1（battle-parity 台账 DoD 收口面；纯消费零新 job）。
//!
//! 三图（BootyBay/LostTemple/DotA v6.83d）headless 开局链：
//! 三文件编译→〈init〉/config→begin_world→main→开跑站链（net_join→
//! state3→playing 显式注入——E-0231 触发源未证纪律）→N tick 帧驱动
//! （`WorldEntryChain::frame` 固定 25ms 步）。
//!
//! 验收三面：
//! 1. **melee 双图 main 完成码 1**（E-0269 刀3/E-0278 后武装链全绿——
//!    B1 审计 116/0 的运行期面）；
//! 2. **tick 驱动接通**：帧循环内 melee 补检 timer（bj 2.0s——
//!    InitVictoryDefeat `TimerStart`）到期真 fire；DotA=按实记录口径
//!    （main 若结构化停=不假开局只对拍停点确定性——非 melee 剧本不宣称）；
//! 3. **双跑确定性对拍**：同图同参数两次全新链路→digest 全等（帧序
//!    DriveReport+script tick fire 记录+世界钟终态）；跨图 digest 互异。
//!
//! digest 域=engine 可观察面投影（gate/cause/top_up/fire{family,seq,
//! due,rearmed,target 在否}+game_ms），非渲染/墙钟面。

#![allow(dead_code)]

use std::cell::RefCell;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};

#[path = "../src/script_runtime/compiler.rs"]
mod compiler;

use compiler::{compile_unit, CompileOptions, SourceFile};
use war3::game_session::{self, LoadPolicy, StartOutcome};
use war3::jass::EXIT_COMPLETED;
use war3::mapload::MapArchive;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::netsession::DESCRIPTOR_DWORDS;
use war3::script_runtime::boot::{self, FileStore, RunOutcome};
use war3::script_runtime::stream_vm::{VmError, VmExit};
use war3::script_runtime::tick_exec::TriggerJournalOp;
use war3::world_entry::WorldEntryChain;
use war3::worldstart::WorldStartHost;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 帧参数：25ms 步 × 120 帧 = 3.0s 游戏时（bj 补检 2.0s timer 落在窗内）。
const FRAME_MS: i32 = 25;
/// 帧预算（默认 200；B8_FRAMES 覆写——25ms×200=5.0s 墙钟→3.0s 游戏时
/// （60ms/turn）**含 2.0s 补检 fire 窗**。〔2026-11-19 勘正：早记「2.0s
/// 动作环挂起」=编译竞争假象——真 bug=period==0 同批无限环（tick 到期
/// 批修复）；200 帧穿火窗实测 0.09s 全绿，未决①销案。〕
fn frames_budget() -> usize {
    std::env::var("B8_FRAMES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(200)
}

/// 从 MPQ 档内提取地图到临时盘（序号唯一路径防并行互踩）。
fn extract_map(archive: &str, inner: &str, tag: &str) -> Option<PathBuf> {
    let p = Path::new(CORPUS).join(archive);
    if !p.exists() {
        eprintln!("SKIP_ENV 语料缺席：{archive}");
        return None;
    }
    let mut arch = Archive::open(&p).ok()?;
    let crypt = CryptTable::new();
    let bytes = arch.read_file(&crypt, inner.as_bytes()).ok()?;
    let tmp = std::env::temp_dir().join(format!("b8_{tag}_{}.w3x", std::process::id()));
    std::fs::write(&tmp, &bytes).expect("临时盘写入");
    Some(tmp)
}

/// 顶层散档地图（testdata 根直接在盘的 .w3x——DotA）。
fn loose_map(name: &str) -> Option<PathBuf> {
    let p = Path::new(CORPUS).join("..").join(name);
    if p.exists() {
        Some(p)
    } else {
        eprintln!("SKIP_ENV 语料缺席：{name}");
        None
    }
}

/// 语料供给=**生效覆盖序**（E-0044/E-0130：地图档链首+安装根键降序——
/// world_formation/melee_world_units 同构形；war3.mpq scripts\ 份为被
/// 覆盖非生效源）。
struct EffectiveStore {
    map: RefCell<MapArchive>,
    game: Vec<(&'static str, RefCell<Archive>)>,
    crypt: CryptTable,
}

impl EffectiveStore {
    fn open(map_path: &Path) -> Self {
        let root = Path::new(CORPUS);
        let mut game = Vec::new();
        for (name, _k, _f) in war3::loader::installroot::ARCHIVE_OPEN_TABLE.iter() {
            let name: &str = name;
            let arch = Archive::open(&root.join(name)).expect("安装根档开档");
            game.push((name, RefCell::new(arch)));
        }
        game.reverse();
        EffectiveStore {
            map: RefCell::new(MapArchive::open(map_path).expect("HM3W 开档失败")),
            game,
            crypt: CryptTable::new(),
        }
    }
}

impl FileStore for EffectiveStore {
    fn read(&self, name: &str) -> Option<Vec<u8>> {
        if let Ok(bytes) = self.map.borrow_mut().read(name.as_bytes()) {
            return Some(bytes);
        }
        let nb = name.as_bytes();
        for (_, a) in &self.game {
            if let Ok(bytes) = a.borrow_mut().read_file(&self.crypt, nb) {
                return Some(bytes);
            }
        }
        None
    }
}

struct ExecHost {
    paused_04c: bool,
    now_sec: f32,
}

impl WorldStartHost for ExecHost {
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

impl war3::tick_runtime::WorldTickHost for ExecHost {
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
    /// 命令链信用供给（E-0210 事实H：信用=单步泵消费字节数，供给侧三路
    /// ——回放/文件流/活网消息带=引擎外域。headless e2p 显式输入面：
    /// 每步恒供 50B 信用=实时节拍（worldclock_e0231 宿主 +50/次同式先例）。
    fn command_chain_step(&mut self) -> Option<i32> {
        Some(50)
    }
    fn command_pump(&mut self, _event: war3::worldclock::ClockEvent) {}
    fn hud_refresh(&mut self, _cause: war3::tick_runtime::HudRefreshCause) {}
}

/// 单图一次完整链路结局（main 码面+开跑站+帧驱动 digest）。
struct B8Run {
    main_code: Option<u32>,
    /// main 结构化停点（None=完成）。
    main_block: Option<String>,
    /// 开跑站链成功（main 完成前提下）。
    gate_opened: bool,
    /// 帧循环是否执行。
    drove_frames: bool,
    /// 走帧数。
    frames: usize,
    /// script tick fire 总数。
    fires: usize,
    /// 世界钟终态（ms）。
    game_ms: i32,
    /// 世界单位集终态（地图相关观测面）。
    world_units: usize,
    /// 2.0s 补检动作环真实执行（TimerHandlerRun 在档——R10 后
    /// GetPlayerStructureCount 真读，动作环深入到新前沿：首个结构化
    /// 拒面名或完成）。
    alliance_check_ran: bool,
    /// 新前沿拒面名（None=动作环完成）。
    alliance_first_block: Option<String>,
    digest: u64,
}

fn b8_run(map_tmp: &Path, tag: &str) -> B8Run {
    // 三文件编译+车道+〈init〉/config（world_formation harness 同式）。
    let store = EffectiveStore::open(map_tmp);
    let unit = boot::load_script_unit(&store, "war3map.j")
        .unwrap_or_else(|e| panic!("{tag} 三文件单元装载失败: {e:?}"));
    let text = |b: &[u8]| std::str::from_utf8(b).expect("语料 UTF-8").to_string();
    let opts = CompileOptions {
        is_native: &|n| war3::jass::native(n).is_some(),
    };
    let out = compile_unit(
        &[
            SourceFile {
                name: "common.j",
                text: &text(&unit.common_j),
            },
            SourceFile {
                name: "blizzard.j",
                text: &text(&unit.blizzard_j),
            },
            SourceFile {
                name: "war3map.j",
                text: &text(&unit.third),
            },
        ],
        &opts,
    )
    .unwrap_or_else(|e| panic!("{tag} 全量编译失败: {e:?}"));
    let session = match game_session::LoadSession::new(map_tmp, LoadPolicy::default()).run() {
        StartOutcome::Started(s) => s,
        other => panic!("{tag} 会话应成功，得 {other:?}"),
    };
    let mut chain = WorldEntryChain::new(session, NonZeroUsize::new(2).unwrap(), 1);
    chain
        .install_script_lane(out.words, out.symbol_names)
        .expect("车道装载");
    match chain.script_run_named("<init>", false) {
        Some(RunOutcome::Ran {
            result: Ok(exit), ..
        }) => assert_eq!(exit.code, EXIT_COMPLETED, "{tag} 〈init〉至完成"),
        other => panic!("{tag} 〈init〉应完成：{other:?}"),
    }
    match chain.script_boot_config() {
        Some(RunOutcome::Ran {
            result: Ok(exit), ..
        }) => assert_eq!(exit.code, EXIT_COMPLETED, "{tag} config 码 1"),
        other => panic!("{tag} config 应完成：{other:?}"),
    }
    // 会话域显式输入（melee 口径：双槽 PLAYING+race 对齐+TFT 版本）。
    {
        let exec = chain.script_exec_mut().expect("车道在场");
        let host = exec.core.map_host_mut();
        host.slot_states.insert(0, 1);
        host.slot_states.insert(1, 1);
        host.races.insert(0, 1);
        host.races.insert(1, 2);
        host.version = Some(1);
    }
    let mut host = ExecHost {
        paused_04c: false,
        now_sec: 0.0,
    };
    chain.register_tick_handlers();
    chain
        .begin_world(&mut host, true, 0, 0)
        .unwrap_or_else(|e| panic!("{tag} world start 失败: {e:?}"));
    let main_outcome: Result<VmExit, VmError> = match chain.script_run_named("main", false) {
        Some(RunOutcome::Ran { result, .. }) => result,
        other => panic!("{tag} main 异常：{other:?}"),
    };
    let (main_code, main_block) = match &main_outcome {
        Ok(exit) => (Some(exit.code), None),
        Err(e) => (None, Some(format!("{e:?}"))),
    };
    if main_code != Some(EXIT_COMPLETED) {
        // 不假开局（bin 同纪律）：不开跑站、不进帧循环——停点本身=对拍面。
        let mut h = DefaultHasher::new();
        main_block.hash(&mut h);
        return B8Run {
            main_code,
            main_block,
            gate_opened: false,
            drove_frames: false,
            frames: 0,
            fires: 0,
            game_ms: 0,
            world_units: 0,
            alliance_check_ran: false,
            alliance_first_block: None,
            digest: h.finish(),
        };
    }
    // 开跑站链（--open-gate 同式：F3 三站显式注入）。
    let desc = [0u32; DESCRIPTOR_DWORDS];
    let gate_opened = chain
        .net_join(&mut host, 0, 1, true, &desc, 1, 7)
        .is_ok_and(|_| {
            chain
                .net_event_state3(&mut host, 0, 1)
                .is_ok_and(|_| chain.net_event_playing(&mut host, 0, 1).is_ok())
        });
    assert!(gate_opened, "{tag} 开跑站链应全过");
    eprintln!(
        "{tag} gate_state={} rec0_state={}",
        chain.world().session_gate_state(),
        chain.world().session.records[0].state_0278
    );
    // 帧驱动：25ms 固定步；host timer_refresh_048 同步（--timer-clock ts
    // 供给同式——E-0231 未决⑧ 读数显式供给纪律）。
    let mut hasher = DefaultHasher::new();
    let mut fires = 0usize;
    let mut frames = 0usize;
    for f in 0..frames_budget() {
        let ts = (f as i32 + 1) * FRAME_MS;
        host.now_sec = ts as f32 / 1000.0;
        let t0 = std::time::Instant::now();
        let report = chain.frame(&mut host, ts).expect("帧应过（在局+分母非零）");
        let fw = t0.elapsed();
        if fw.as_secs_f32() > 2.0 {
            eprintln!(
                "{tag} SLOW f={f} wall={:.1}s gate={} ticks={} fires_in_frame={}",
                fw.as_secs_f32(),
                report.cause.game_ticks,
                chain.last_script_ticks().len(),
                chain
                    .last_script_ticks()
                    .iter()
                    .map(|t| t.fires.len())
                    .sum::<usize>()
            );
        }
        frames += 1;
        report.gate_open.hash(&mut hasher);
        format!("{:?}", report.cause).hash(&mut hasher);
        report.top_up_grants.hash(&mut hasher);
        let ticks = chain.last_script_ticks();
        if f < 3 || f == 79 || f == 80 || f == 119 {
            eprintln!(
                "{tag} f={f} gate_open={} cause={:?} top={} ticks_len={} fires_in_ticks={}",
                report.gate_open,
                report.cause,
                report.top_up_grants,
                ticks.len(),
                ticks.iter().map(|t| t.fires.len()).sum::<usize>()
            );
        }
        if ticks.is_empty() {
            "no-script-tick".hash(&mut hasher);
        }
        for t in ticks {
            t.gate_open.hash(&mut hasher);
            for fire in &t.fires {
                fires += 1;
                (
                    fire.family,
                    fire.seq,
                    fire.due.to_bits(),
                    fire.rearmed,
                    fire.target.is_some(),
                )
                    .hash(&mut hasher);
            }
        }
    }
    let clock = &chain.world().clock;
    eprintln!(
        "{tag} end: budget={} prev_ts={} paused={} num={} den={} speed={} game_ms={} sub_state={}",
        clock.budget_2250,
        clock.prev_ts_224c,
        clock.paused_22bc,
        clock.speed_num_22b4,
        clock.speed_den_22b8,
        clock.speed_22b0,
        clock.game_ms_1c70,
        clock.sub_state_0614
    );
    let game_ms = chain.world().clock.game_ms_1c70;
    game_ms.hash(&mut hasher);
    // 地图相关观测面：世界单位集（Booty 59 vs LT 121——melee 起始单位
    // 逐图不同）+fire 总数。
    let exec = chain.script_exec_mut().expect("车道在场");
    let world_units = exec.core.world_unit_count();
    // 2.0s 补检动作环执行证据：journal 中 TimerHandlerRun 结局为
    // GetPlayerStructureCount 拒面（E-0278 计数器写方未证拒——当前能力
    // 边界的如实断言）。
    let mut alliance_check_ran = false;
    let mut alliance_first_block = None;
    for e in exec.core.trigger_journal() {
        if let TriggerJournalOp::TimerHandlerRun { outcome, .. } = &e.op {
            alliance_check_ran = true;
            if let Err(err) = outcome {
                if let VmError::NativeUnsupported { name, .. } = err {
                    alliance_first_block = Some(name.clone());
                    break;
                }
            }
        }
    }
    world_units.hash(&mut hasher);
    fires.hash(&mut hasher);
    let digest = hasher.finish();
    B8Run {
        main_code,
        main_block: None,
        gate_opened,
        drove_frames: true,
        frames,
        fires,
        game_ms,
        world_units,
        alliance_check_ran,
        alliance_first_block,
        digest,
    }
}

/// melee 双图：main 码 1+开跑站+120 帧驱动+bj 2.0s 补检 timer 真 fire
/// （fire>0=定时器域与动作环接通）。
#[test]
fn b8_melee_maps_full_chain_and_fires() {
    for (archive, inner, tag) in [
        ("war3.mpq", "(2)BootyBay.w3m", "booty"),
        ("War3x.mpq", "(4)LostTemple.w3m", "lt"),
    ] {
        let Some(map) = extract_map(archive, inner, tag) else {
            continue;
        };
        let run = b8_run(&map, tag);
        let _ = std::fs::remove_file(&map);
        assert_eq!(run.main_code, Some(EXIT_COMPLETED), "{tag} main 码 1");
        assert!(run.gate_opened, "{tag} 开跑站");
        assert_eq!(run.frames, frames_budget(), "{tag} 帧预算全走");
        assert!(run.fires > 0, "{tag} 补检 timer 应 fire（2.0s<3.0s 窗）");
        assert!(run.game_ms >= 2000, "{tag} 世界钟走时（2.0s 火窗穿过）");
        assert!(run.alliance_check_ran, "{tag} 2.0s 补检动作环应真实执行");
        // 前沿钉值（E-0292 DestroyTimer 解锁后推进）：动作环穿
        // StructureCount 真读+DestroyTimer 登记至 TypedUnitCount 拒面
        // （E-0278 面⑥：FUN_6f215f40 类型树递归计数未转录）。解锁该臂
        // 时此断言显式更新=前沿防倒退闸。
        assert_eq!(
            run.alliance_first_block.as_deref(),
            Some("GetPlayerTypedUnitCount"),
            "{tag} 补检动作环前沿（E-0292 后）"
        );
        eprintln!(
            "{tag} alliance-check frontier: {:?}",
            run.alliance_first_block
        );
        eprintln!(
            "{tag}: fires={} game_ms={} digest={:016x}",
            run.fires, run.game_ms, run.digest
        );
    }
}

/// 双跑确定性：同图两次全新链路 digest 全等；跨图互异（Booty vs LT）。
#[test]
fn b8_double_run_determinism_and_cross_map_divergence() {
    let booty = match extract_map("war3.mpq", "(2)BootyBay.w3m", "booty_det") {
        Some(p) => p,
        None => return,
    };
    let lt = match extract_map("War3x.mpq", "(4)LostTemple.w3m", "lt_det") {
        Some(p) => p,
        None => return,
    };
    let a = b8_run(&booty, "booty-a");
    let b = b8_run(&booty, "booty-b");
    let c = b8_run(&lt, "lt-a");
    let _ = std::fs::remove_file(&booty);
    let _ = std::fs::remove_file(&lt);
    assert_eq!(
        (a.digest, a.fires, a.game_ms),
        (b.digest, b.fires, b.game_ms),
        "Booty 双跑 digest 全等（同图同参数⇒同 journal）"
    );
    assert_ne!(a.digest, c.digest, "跨图 digest 互异（真实内容差）");
}

/// DotA v6.83d：非 melee 剧本——按实记录口径（main 结局/停点确定性对拍）。
/// **env 门控（B8_DOTA=1）**：DotA 巨脚本双跑编译重（每链分钟级），不入
/// 常规套件预算；深跑=battle-parity 台账专项。
#[test]
fn b8_dota_recorded_outcome_determinism() {
    if std::env::var("B8_DOTA").as_deref() != Ok("1") {
        eprintln!("SKIP_ENV B8_DOTA!=1（深跑门）");
        return;
    }
    let Some(map) = loose_map("DotA v6.83d.w3x") else {
        return;
    };
    let a = b8_run(&map, "dota-a");
    let b = b8_run(&map, "dota-b");
    eprintln!(
        "dota: main_code={:?} block={:?} fires={} digest={:016x}",
        a.main_code, a.main_block, a.fires, a.digest
    );
    assert_eq!(a.digest, b.digest, "DotA 双跑确定性（结局面口径）");
    assert_eq!(a.main_code, b.main_code);
}
