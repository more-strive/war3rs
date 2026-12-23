//! B8 对局纵深 e2e v1（battle-parity 台账 DoD 收口面；纯消费零新 job）。
//!
//! 三图（BootyBay/LostTemple/DotA v6.83d）headless 开局链：
//! 三文件编译→〈init〉/config→begin_world→main→开跑站链（net_join→
//! state3→playing 显式注入——E-0231 触发源已证=记录流 0x1c GameReady（类键 0x4009007f）·显式注入纪律沿守）→N tick 帧驱动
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
use war3::netcmd::chain::{ChainRecord, EVENT_FLAG_PARSED};
use war3::netcmd::SendGateReadings;
use war3::netsession::DESCRIPTOR_DWORDS;
use war3::script_runtime::boot::{self, FileStore, RunOutcome};
use war3::script_runtime::stream_vm::{VmError, VmExit};
use war3::script_runtime::tick_exec::TriggerJournalOp;
use war3::world_entry::{ChainRouteOutcome, WorldEntryChain};
use war3::world_order::UnitOrder;
use war3::world_runtime::motion_chain::MotionChainRow;
use war3::world_runtime::motion_dispatch::KEY_FOLLOW_UP_EJP;
use war3::world_runtime::unit_orders::{UnitOrderMasks, ORDER_MOVE};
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

/// main 未至完成的停点（不假开局）：(main 码, 停点描述)。
type B8Stop = (Option<u32>, Option<String>);

/// 三文件编译+车道+〈init〉/config→begin_world→main→开跑站链（F3 三站显式
/// 注入——E-0231 触发源已证=记录流 0x1c GameReady（类键 0x4009007f）·显式注入纪律沿守）；返回可继续帧驱动的链。`Err`=main 未至
/// 完成（不开跑站）。2026-11-26 自 `b8_run` 抽出（行为不变），供运动位置链
/// e2e 换宿主复用。
fn b8_open(
    host: &mut (impl war3::worldstart::WorldStartHost + war3::tick_runtime::WorldTickHost),
    map_tmp: &Path,
    tag: &str,
) -> Result<WorldEntryChain, B8Stop> {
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
    chain.register_tick_handlers();
    // 世界启动与开跑站链走产品记录流（E-0231：0x10 GameCreate / 0x1b
    // GameStart / 0x1c GameReady）；join 参数与槽位为显式 harness 输入。
    chain.set_chain_join(war3::world_entry::ChainJoin {
        descriptor: [0u32; DESCRIPTOR_DWORDS],
        net_a: 1,
        net_b: 7,
    });
    chain.push_command_record(
        ChainRecord::new(0x10, 1u32.to_le_bytes().to_vec(), 0, false)
            .with_event_flags(EVENT_FLAG_PARSED),
    );
    chain
        .frame(host, 0)
        .unwrap_or_else(|e| panic!("{tag} 0x10 帧失败: {e:?}"));
    chain.push_command_record(ChainRecord::new(
        0x1b,
        1u32.to_le_bytes().to_vec(),
        0,
        false,
    ));
    chain
        .frame(host, 0)
        .unwrap_or_else(|e| panic!("{tag} 0x1b 帧失败: {e:?}"));
    assert_eq!(
        chain.world_start_requests(),
        1,
        "{tag} 0x1b 应入队世界启动请求"
    );
    let live = chain
        .service_world_start_request(host, true, 0, 0)
        .unwrap_or_else(|| panic!("{tag} 0x1b 世界启动请求应在队"))
        .unwrap_or_else(|e| panic!("{tag} 记录流世界启动/Live 失败: {e:?}"));
    assert!(live.world_initialized, "{tag} 世界启动应过终门");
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
        return Err((main_code, main_block));
    }
    // 开跑站链（0x1c GameReady 记录→PLAYING；E-0231 触发源闭合）。
    chain.push_command_record(ChainRecord::new(
        0x1c,
        1u32.to_le_bytes().to_vec(),
        0,
        false,
    ));
    chain
        .frame(host, 0)
        .unwrap_or_else(|e| panic!("{tag} 0x1c 帧失败: {e:?}"));
    let routes = chain.chain_routes();
    assert_eq!(routes.len(), 3, "{tag} 0x10/0x1b/0x1c 各一路由");
    assert_eq!(
        routes[0].outcome,
        ChainRouteOutcome::Join {
            full: true,
            accepted: true
        },
        "{tag} 0x10 加入站"
    );
    assert_eq!(
        routes[1].outcome,
        ChainRouteOutcome::State3 {
            accepted: true,
            world_start_queued: true
        },
        "{tag} 0x1b 状态 3 站"
    );
    assert_eq!(
        routes[2].outcome,
        ChainRouteOutcome::Playing { accepted: true },
        "{tag} 0x1c 开跑站"
    );
    assert!(chain.world().clock_gate_open(), "{tag} 走时门应开");
    eprintln!(
        "{tag} gate_state={} rec0_state={}",
        chain.world().session_gate_state(),
        chain.world().session.records[0].state_0278
    );
    Ok(chain)
}

fn b8_run(map_tmp: &Path, tag: &str) -> B8Run {
    let mut host = ExecHost {
        paused_04c: false,
        now_sec: 0.0,
    };
    let mut chain = match b8_open(&mut host, map_tmp, tag) {
        Ok(c) => c,
        Err((main_code, main_block)) => {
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
    };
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
    // 2.0s 补检动作环执行证据：journal 中 TimerHandlerRun 结局——
    // GetPlayerTypedUnitCount 真臂落码（w36 R15/E-0278m）后动作环
    // 全通无拒面（前沿=None；再遇拒面时此断言显式更新=防倒退闸）。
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
        main_code: Some(EXIT_COMPLETED),
        main_block: None,
        gate_opened: true,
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
        // 前沿钉值（w36 R15 TypedUnitCount 真臂后）：动作环全通无拒面
        //（StructureCount 真读+DestroyTimer 登记+TypedUnitCount 递归计数
        // 均已落码）。再遇新拒面时此断言显式更新=前沿防倒退闸。
        assert_eq!(
            run.alliance_first_block.as_deref(),
            None,
            "{tag} 补检动作环全通（E-0278m 后前沿）"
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

// ===== 运动位置链 e2e（E-0250 增补四落码契约 C1/C6/C10 消费验收；2026-11-26） =====

/// 运动驱动宿主：`ExecHost` 读数面＋运动到期批处理三门全开
/// （`[CGameUI+0x258]==0 ∧ [DAT_6fbb82bc+0x3c]==0`——motion_chain_e0250
/// `FullHost` 同口径）。
struct MotionHost {
    paused_04c: bool,
    now_sec: f32,
}

impl WorldStartHost for MotionHost {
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

impl war3::tick_runtime::WorldTickHost for MotionHost {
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
    fn cgameui_present(&mut self) -> bool {
        true
    }
    fn cgameui_258_zero(&mut self) -> bool {
        true
    }
    fn timer_batch_gate_3c(&mut self) -> bool {
        true
    }
    fn command_chain_step(&mut self) -> Option<i32> {
        Some(50)
    }
    fn command_pump(&mut self, _event: war3::worldclock::ClockEvent) {}
    fn hud_refresh(&mut self, _cause: war3::tick_runtime::HudRefreshCause) {}
}

/// 单位移动速度（UnitBalance `umvs` 标准值）。脚本侧 `unit_id`＝大端四字
/// （`0x68706561`＝`hpea`），对象库行键取其大端字节；字段键＝JASS 四字面量
/// 位型（小端字节序展开）。
fn unit_move_speed(db: &war3::objdb::UnitObjDb, type_id: i32) -> Option<i32> {
    let id = type_id.to_be_bytes();
    match db.standard_field(&id, u32::from_le_bytes(*b"umvs")) {
        Ok(war3::objdb::FieldValue::Int(v)) => Some(v),
        _ => None,
    }
}

/// 真图 Booty Bay 全链上的「下令→逐帧位移→到达」位置链。
///
/// 同 `b8_run` 开到开跑站（main 码 1）→取脚本序创建的真实起始单位（melee 图
/// 单位放置权威=脚本序）→经公开 API 挂入运动链（位置=放置事实、速度=对象库
/// `umvs`）→单选→0x11 正式提交→出站缓冲→帧驱动（泵 fire→消费带→接单→
/// 装载首施加→到期批处理逐帧）→位置单一源逐帧对拍→到达→冻结。
///
/// **零 `set_motion_cells`**（七 cell＝引擎静态初值，E-0250 增补四事实U）、
/// 不调 `apply_step`、不写位置/速度、不注域面。仍为显式的输入面：开跑站三站
/// （E-0231 触发源已证=记录流 0x1c GameReady 类键 0x4009007f·显式注入纪律沿守）与单位挂入的两项真实数据（产品侧装配期挂接=
/// world_entry 接线面，归整合窗）。
///
/// **地图域**（E-0250 增补五 C11／C13，2026-11-30）：入口对账站按会话地形
/// 供给矩形 `(−12544,−6400)…(12032,5888)`（地形点表首／末记录角坐标）；钳制
/// `FUN_6f02f150`＝每轴 `clamp(v, 下界, 上界−32)`——目标 `(sx+512, sy)` 在域内
/// 不变，到达点＝目标。（R35 的「到达点 `(0, sy−32)`」是下界占位＋旧钳制读法
/// 的结局，随 C11 作废。）
///
/// **适用范围**（增补五事实 AD）：本 e2e 走的步进核是弹道／驱动体的运动
/// 步进，在单位输入上自洽——不是引擎单位行走的还原口径。
#[test]
fn b8_motion_position_chain_real_map() {
    let Some(map) = extract_map("war3.mpq", "(2)BootyBay.w3m", "booty_motion") else {
        return;
    };
    let mut host = MotionHost {
        paused_04c: false,
        now_sec: 0.0,
    };
    let mut chain =
        b8_open(&mut host, &map, "booty_motion").expect("Booty Bay main 码 1、开跑站全过");
    let _ = std::fs::remove_file(&map);

    let mut effect = war3::objdb::EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    let db = war3::objdb::UnitObjDb::load(&mut effect).expect("单位族装载");

    // 真实单位：玩家 0 的首个可移动起始单位（umvs>0——建筑为 0）。
    type Picked = (war3::world_entities::EntityId, i32, f32, f32, f32);
    let mut pick: Option<Picked> = None;
    {
        let exec = chain.script_exec_mut().expect("车道在场");
        let core = &exec.core;
        assert!(core.world_unit_count() > 0, "脚本序起始单位非空");
        for (&h, rec) in core.units() {
            if rec.removed || rec.owner != 0 {
                continue;
            }
            let Some(speed) = unit_move_speed(&db, rec.unit_id).filter(|v| *v > 0) else {
                continue;
            };
            let Some(entity) = core.world_entity_of(h) else {
                continue;
            };
            eprintln!(
                "booty_motion cand handle={h} type={} pos=({:.1}, {:.1}) umvs={speed}",
                String::from_utf8_lossy(&rec.unit_id.to_be_bytes()),
                rec.x,
                rec.y
            );
            if pick.is_none() {
                pick = Some((entity, h, rec.x, rec.y, speed as f32));
            }
        }
    }
    let (entity, handle, sx, sy, speed) = pick.expect("Booty Bay 玩家 0 的可移动起始单位");
    eprintln!("booty_motion pick handle={handle} start=({sx}, {sy}) speed={speed}");
    let unit = entity.get();
    chain
        .unit_commands_mut()
        .attach_unit(unit, UnitOrderMasks::open(1, 1), 0, speed, sx, sy);
    assert!(chain.select_entity(entity), "脚本单位可单选");
    assert_eq!(
        chain.unit_position(unit),
        Some([sx, sy]),
        "挂入即位置单一源"
    );

    // 正式提交：0x11 wire→出站门→出站缓冲；装配环回后帧内泵 fire。
    let target = [sx + 512.0, sy];
    assert!(
        target[0] < 0.0 && target[1] > 0.0,
        "场景前提：目标 x 为负（旧占位下界会钳到 0）"
    );
    let receipt = chain
        .submit_unit_order(
            UnitOrder::point_order(ORDER_MOVE, target[0], target[1]),
            &SendGateReadings::OPEN,
        )
        .expect("出站门放行");
    assert_eq!(receipt.code, 0x000a_0011);
    assert_eq!(receipt.payload.len(), 22, "E-0250 事实G wire=22B");
    let record = chain.flush_outbox(0x1f, 0x42, 0, true).expect("非空缓冲");
    assert_eq!(record.frame, 0x1f);

    // 到达点＝目标（地图域矩形已供给、目标在域内——增补五 C11）。
    let arrival = target;
    // 地图域矩形由入口对账站供给（会话地形→地形点表首/末记录角坐标）。
    let cells = *chain.unit_commands_ref().cells();
    assert_eq!((cells.map_lo_x, cells.map_lo_y), (-12544.0, -6400.0));
    assert_eq!(
        (cells.map_hi_x, cells.map_hi_y),
        (Some(12032.0), Some(5888.0))
    );
    let delta = [arrival[0] - sx, arrival[1] - sy];
    let dist = (delta[0] * delta[0] + delta[1] * delta[1]).sqrt();
    let dir = [delta[0] / dist, delta[1] / dist];

    // 逐帧：位置=起点+方向·速度·t（t=运动域世界帧时钟）。链长 512 单位
    // （速度 190 ⇒ 约 2.7 秒游戏时），帧预算 6000。
    let mut arrived = false;
    let mut last_t = 0.0f32;
    let mut max_err = 0.0f32;
    let mut last_pos = [sx, sy];
    let mut frames = 0usize;
    for i in 1..=6000 {
        host.now_sec = i as f32 * FRAME_MS as f32 / 1000.0;
        chain.frame(&mut host, i * FRAME_MS).expect("帧应过");
        frames = i as usize;
        let t = chain.unit_commands_ref().world_t();
        let p = chain.unit_position(unit).expect("位置单一源");
        assert!(t >= last_t, "运动域世界帧时钟单调：t={t} last={last_t}");
        last_t = t;
        last_pos = p;
        let landed = (p[0] - arrival[0]).abs() < 1e-2 && (p[1] - arrival[1]).abs() < 1e-2;
        if landed
            && chain.unit_commands_ref().velocity(unit) == Some([0.0, 0.0])
            && chain
                .unit_commands_journal()
                .iter()
                .any(|r| matches!(r, MotionChainRow::ArrivalDetached { .. }))
        {
            arrived = true;
            break;
        }
        let expect = [sx + dir[0] * speed * t, sy + dir[1] * speed * t];
        let err = ((p[0] - expect[0]).powi(2) + (p[1] - expect[1]).powi(2)).sqrt();
        max_err = max_err.max(err);
        assert!(
            err < 2.0,
            "i={i} t={t} p={p:?} expect={expect:?}（起点+方向·速度·t）"
        );
    }
    assert!(
        arrived,
        "6000 帧内未到达：frames={frames} last_t={last_t} last_pos={last_pos:?} arrival={arrival:?} journal={:?}",
        chain.unit_commands_journal()
    );
    // 到达前至少走过一段（逐帧位移链非空）。
    assert!(frames > 8, "位置链帧数={frames}");
    assert!(max_err < 2.0, "逐帧最大偏差={max_err}");

    // 到达后：位置冻结。
    for k in 1..=5i32 {
        host.now_sec = (frames as i32 + k) as f32 * FRAME_MS as f32 / 1000.0;
        chain.frame(&mut host, (frames as i32 + k) * FRAME_MS).ok();
    }
    let frozen = chain.unit_position(unit).expect("位置单一源");
    assert!(
        (frozen[0] - arrival[0]).abs() < 1e-2 && (frozen[1] - arrival[1]).abs() < 1e-2,
        "到达后冻结：frozen={frozen:?} arrival={arrival:?}"
    );

    // journal：装载首施加→（到期）vt+0x48 定时条目支预步＋惰建后续请求→
    // 到达脱离→后续请求条目到期走第二支（摘 comp+0x20 槽；监听者缺席不通知，
    // 增补五 C16）。
    let journal = chain.unit_commands_journal();
    let has = |f: &dyn Fn(&MotionChainRow) -> bool| journal.iter().any(|r| f(r));
    assert!(has(&|r| matches!(
        r,
        MotionChainRow::Intake {
            outcome: war3::world_runtime::unit_orders::OrderIntake::Accepted,
            ..
        }
    )));
    assert!(has(&|r| matches!(r, MotionChainRow::LoaderApplied { .. })));
    assert!(has(&|r| matches!(
        r,
        MotionChainRow::DueTargetPrestep {
            follow_up: Some(_),
            ..
        }
    )));
    assert!(has(&|r| matches!(
        r,
        MotionChainRow::ArrivalDetached { .. }
    )));
    assert!(has(&|r| matches!(
        r,
        MotionChainRow::DueSchedDetachNotify {
            unit: u,
            code: KEY_FOLLOW_UP_EJP,
            ..
        } if *u == unit
    )));
    eprintln!(
        "booty_motion arrived: frames={frames} t={last_t:.4} dist={dist:.1} speed={speed} max_err={max_err:.4} arrival={arrival:?}"
    );
}
