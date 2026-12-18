//! 正式 headless game 入口（2026-11-16 主链帧驱动班）：winit 真窗口入口
//! 未稳前的确定性 driver 入口——地图装载 → 世界入口链 → 固定节拍连续帧
//! 驱动 → stdout 逐帧/汇总报告（无墙钟、双跑同输出）。
//!
//! 边界（与 `war3::frame_driver` 同源）：世界模拟 Pending 不空转、开跑站/
//! 时间戳全部显式输入（`--open-gate`=F3 三站显式注入；`--net-stream`=记录流
//! 0x10/0x1b/0x1c 真站路由——e0231n 取证班廿一消费，0x1b GameStart 记录经
//! 世界启动请求两段式进 Live）。真窗口/呈现入口归 render 侧后续窗。
//!
//! 脚本车道（bin 级真档 e2e 刀，E-0231 刀14 消费）：`--script`+`--corpus`
//! =三文件单元编译（E-0211 J3 装载序：common.j/blizzard.j 经 scripts\ 回落
//! 自 war3.mpq+war3map.j 自地图档）→ `install_script_lane` → begin_world 后
//! 〈init〉/config/main 依序引导（引擎序=J3；产品=显式动作）→ 帧驱动 GameTick
//! 经执行域车道真推进。未支持 native=**结构化停如实报告**（禁静默槽红线），
//! 不宣称真档脚本跑通。`--timer-clock ts`=族 +0x48 值源读数供给策略声明
//! （写方未证=E-0231 未决⑧——ts 算术秒，与 GameTick 载荷 |ms|×0.001 同
//! 单位族；**非引擎语义断言**）。
//!
//! 记录流（`--net-stream <file>`，waitworld→live 闭合刀）：每行一条记录
//! `frame=<hex> pump=<0|1> slot=<hex> [flags=<hex>] data=<hex>`（每帧喂一条，
//! 到达节奏=显式输入）。世界启动不再由 bin 前置调用：0x1b GameStart 记录
//! 入队请求→帧末 `service_world_start_request` 走 begin_world+链级 Live。
//!
//! 用法：
//!
//! ```text
//! war3_game --map <path.w3m> [--frames N] [--start-ts ms] [--step-ms ms]
//!           [--slots N] [--local-slot N] [--buffer ms] [--credit N]
//!           [--open-gate] [--net-stream <file>]
//!           [--script --corpus <dir>] [--timer-clock ts]
//! ```

use std::num::NonZeroUsize;

use war3::frame_driver::{fixed_cadence, FrameDriver};
use war3::game_session::{LoadPolicy, LoadSession, StartOutcome};
use war3::mapload::MapArchive;
use war3::mpq::{Archive, CryptTable};
use war3::netsession::DESCRIPTOR_DWORDS;
use war3::script_runtime::boot::{self, FileStore, RunOutcome};
use war3::tick_runtime::{DriveReport, WorldTickHost};
use war3::world_entry::WorldEntryChain;
use war3::worldstart::WorldStartHost;

/// 编译器双编译接入（tests `#[path]` 同法——增补K 既有口径：模块不入 lib，
/// bin 侧独立 crate root 经路径接入；锚常量表=文档面 allow）。
#[path = "../script_runtime/compiler.rs"]
#[allow(dead_code)]
mod compiler;

/// bin 宿主：worldstart 全门放行（rate=0 档）+ **有限**信用供给（PAUSED
/// 本机槽 1 回充形态要求信用有限否则 turn 环不退——tick_runtime 档头纪律）。
struct BinHost {
    credit_grants: u32,
    game_ticks_seen: usize,
    hud_refreshes: usize,
    /// 定时器域门读数（FUN_6f02efc0 [管理器+0x38]==0）——`--timer-clock` 开。
    timer_gate: bool,
    /// 族 +0x48 值源读数（秒域；写方未证=E-0231 未决⑧——供给策略=帧 ts
    /// 算术秒，见模块头声明）。
    now_sec: f32,
}

impl WorldStartHost for BinHost {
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

impl WorldTickHost for BinHost {
    fn command_chain_step(&mut self) -> Option<i32> {
        // 有限信用：每步 25ms，`--credit` 步后枯竭（枯竭=缓冲断环冻结通路）。
        if self.credit_grants == 0 {
            return None;
        }
        self.credit_grants -= 1;
        Some(25)
    }
    fn can_pause(&mut self, _who: u8) -> bool {
        true
    }
    fn command_pump(&mut self, _event: war3::worldclock::ClockEvent) {
        self.game_ticks_seen += 1;
    }
    fn hud_refresh(&mut self, _cause: war3::tick_runtime::HudRefreshCause) {
        self.hud_refreshes += 1;
    }
    fn timer_gate_38(&mut self) -> bool {
        self.timer_gate
    }
    fn timer_refresh_048(&mut self) -> f32 {
        self.now_sec
    }
}

struct Args {
    map: String,
    frames: u64,
    start_ts: i32,
    step_ms: i32,
    slots: usize,
    local_slot: i32,
    buffer: i32,
    credit: u32,
    open_gate: bool,
    net_stream: Option<String>,
    chain_join: bool,
    script: bool,
    corpus: Option<String>,
    timer_clock: bool,
}

fn parse_args() -> Result<Args, i32> {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.iter().any(|a| a == "-h" || a == "--help") {
        println!("war3_game — headless 确定性主链帧驱动入口（详见 war3::frame_driver 档头）");
        println!(
            "--map <path.w3m> [--frames N=600] [--start-ts ms=0] [--step-ms ms=25] \
             [--slots N=2] [--local-slot N=1] [--buffer ms=25] [--credit N=10000] [--open-gate] \
             [--net-stream <file>] [--script --corpus <dir>] [--timer-clock ts]"
        );
        return Err(0);
    }
    let mut map: Option<String> = None;
    let mut frames: u64 = 600;
    let mut start_ts: i32 = 0;
    let mut step_ms: i32 = 25;
    let mut slots: usize = 2;
    let mut local_slot: i32 = 1;
    let mut buffer: i32 = 25;
    let mut credit: u32 = 10_000;
    let mut open_gate = false;
    let mut net_stream: Option<String> = None;
    let mut chain_join = false;
    let mut script = false;
    let mut corpus: Option<String> = None;
    let mut timer_clock = false;
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        let mut take = || it.next().map(|s| s.as_str());
        match a.as_str() {
            "--map" => map = take().map(str::to_owned),
            "--frames" => frames = take().and_then(|s| s.parse().ok()).unwrap_or(frames),
            "--start-ts" => start_ts = take().and_then(|s| s.parse().ok()).unwrap_or(start_ts),
            "--step-ms" => step_ms = take().and_then(|s| s.parse().ok()).unwrap_or(step_ms),
            "--slots" => slots = take().and_then(|s| s.parse().ok()).unwrap_or(slots),
            "--local-slot" => {
                local_slot = take().and_then(|s| s.parse().ok()).unwrap_or(local_slot)
            }
            "--buffer" => buffer = take().and_then(|s| s.parse().ok()).unwrap_or(buffer),
            "--credit" => credit = take().and_then(|s| s.parse().ok()).unwrap_or(credit),
            "--open-gate" => open_gate = true,
            "--net-stream" => net_stream = take().map(str::to_owned),
            "--chain-join" => chain_join = true,
            "--script" => script = true,
            "--corpus" => corpus = take().map(str::to_owned),
            "--timer-clock" => match take() {
                Some("ts") => timer_clock = true,
                other => {
                    eprintln!("--timer-clock 仅支持 ts（供给策略单一）：{other:?}");
                    return Err(2);
                }
            },
            other => {
                eprintln!("未知参数：{other}（--help 见用法）");
                return Err(2);
            }
        }
    }
    let Some(map) = map else {
        eprintln!("缺 --map <path.w3m>");
        return Err(2);
    };
    if script && corpus.is_none() {
        eprintln!("--script 需要 --corpus <dir>（war3.mpq 所在目录——scripts\\ 回落）");
        return Err(2);
    }
    Ok(Args {
        map,
        frames,
        start_ts,
        step_ms,
        slots,
        local_slot,
        buffer,
        credit,
        open_gate,
        net_stream,
        chain_join,
        script,
        corpus,
        timer_clock,
    })
}

/// 记录流文件解析（每行一条：`frame=<hex> pump=<0|1> slot=<hex> [flags=<hex>]
/// data=<hex>`；数值一律十六进制，`0x` 前缀可省）。非法行=结构化错。
fn parse_net_stream(path: &str) -> Result<Vec<war3::netcmd::ChainRecord>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let hex = |v: &str| -> Result<u64, String> {
            u64::from_str_radix(v.strip_prefix("0x").unwrap_or(v), 16)
                .map_err(|e| format!("第 {} 行数值 {:?}: {e}", i + 1, v))
        };
        let (mut frame, mut pump, mut slot, mut flags) = (None, false, 0u8, 0u32);
        let mut data = Vec::new();
        for tok in line.split_whitespace() {
            let (k, v) = tok
                .split_once('=')
                .ok_or_else(|| format!("第 {} 行字段 {:?} 缺 '='", i + 1, tok))?;
            match k {
                "frame" => frame = Some(hex(v)? as u8),
                "pump" => pump = hex(v)? != 0,
                "slot" => slot = hex(v)? as u8,
                "flags" => flags = hex(v)? as u32,
                "data" => {
                    if v.len() % 2 != 0 {
                        return Err(format!("第 {} 行 data 长度非偶", i + 1));
                    }
                    data = (0..v.len())
                        .step_by(2)
                        .map(|j| u8::from_str_radix(&v[j..j + 2], 16))
                        .collect::<Result<Vec<_>, _>>()
                        .map_err(|e| format!("第 {} 行 data: {e}", i + 1))?;
                }
                other => return Err(format!("第 {} 行未知字段 {:?}", i + 1, other)),
            }
        }
        let frame = frame.ok_or_else(|| format!("第 {} 行缺 frame", i + 1))?;
        out.push(war3::netcmd::ChainRecord::new(frame, data, slot, pump).with_event_flags(flags));
    }
    Ok(out)
}

/// 语料供给（jass_stream CorpusStore 同纪律：地图档优先，war3.mpq 兜底；
/// RefCell=两档 read 面内部可变〔句柄游标〕）。
struct BinScriptStore {
    war3: std::cell::RefCell<Archive>,
    crypt: CryptTable,
    map: std::cell::RefCell<MapArchive>,
}

impl FileStore for BinScriptStore {
    fn read(&self, name: &str) -> Option<Vec<u8>> {
        if let Ok(bytes) = self.map.borrow_mut().read(name.as_bytes()) {
            return Some(bytes);
        }
        self.war3
            .borrow_mut()
            .read_file(&self.crypt, name.as_bytes())
            .ok()
    }
}

/// 引导结果紧凑行（结构化停如实报告——禁静默槽红线）。
fn fmt_run(o: &RunOutcome) -> String {
    match o {
        RunOutcome::FuncNotFound { name } => format!("func-not-found {name}"),
        RunOutcome::Ran { result, .. } => match result {
            Ok(exit) => format!(
                "ok code={} ret={}",
                exit.code,
                match exit.return_value {
                    Some(v) => v.to_string(),
                    None => "-".to_string(),
                }
            ),
            Err(war3::script_runtime::stream_vm::VmError::NativeUnsupported {
                name,
                anchor,
                ..
            }) => format!("stop {name} @ {anchor:#x}"),
            Err(e) => format!("err {e:?}"),
        },
    }
}

fn real_main() -> i32 {
    let args = match parse_args() {
        Ok(a) => a,
        Err(code) => return code,
    };
    let slots = NonZeroUsize::new(args.slots.max(1)).expect("slots≥1");
    let net_records: Vec<war3::netcmd::ChainRecord> = match &args.net_stream {
        Some(p) => match parse_net_stream(p) {
            Ok(v) => v,
            Err(e) => {
                eprintln!("记录流解析失败：{e}");
                return 2;
            }
        },
        None => Vec::new(),
    };

    // 装载链（LoadSession 单一源；失败面结构化透出）。
    let session = match LoadSession::new(&args.map, LoadPolicy::default()).run() {
        StartOutcome::Started(s) => s,
        other => {
            eprintln!("装载失败：{other:?}");
            return 3;
        }
    };
    let map_name = session.hud_snapshot().map_name.clone();
    println!(
        "map={map_name} slots={slots} local_slot={}",
        args.local_slot
    );

    // 脚本车道编译（三文件单元：E-0211 J3 装载序——装载遍先于一切引导）。
    let script_out = if args.script {
        let corpus = args.corpus.as_deref().expect("parse 已校验");
        let war3_mpq = std::path::Path::new(corpus).join("war3.mpq");
        let arch = match Archive::open(&war3_mpq) {
            Ok(a) => a,
            Err(e) => {
                eprintln!("war3.mpq 打开失败 {}: {e:?}", war3_mpq.display());
                return 3;
            }
        };
        let crypt = CryptTable::new();
        let map_arch = match MapArchive::open(std::path::Path::new(&args.map)) {
            Ok(m) => m,
            Err(e) => {
                eprintln!("地图档开档失败：{e:?}");
                return 3;
            }
        };
        let store = BinScriptStore {
            war3: std::cell::RefCell::new(arch),
            crypt,
            map: std::cell::RefCell::new(map_arch),
        };
        let unit = match boot::load_script_unit(&store, "war3map.j") {
            Ok(u) => u,
            Err(e) => {
                eprintln!("三文件单元失败：{e:?}");
                return 3;
            }
        };
        let utf8 = |b: &[u8]| std::str::from_utf8(b).map(str::to_string);
        let (c, bl, t) = match (
            utf8(&unit.common_j),
            utf8(&unit.blizzard_j),
            utf8(&unit.third),
        ) {
            (Ok(a), Ok(b), Ok(c)) => (a, b, c),
            _ => {
                eprintln!("语料非 UTF-8（E-0211 钉定面外）");
                return 3;
            }
        };
        let opts = compiler::CompileOptions {
            is_native: &|n| war3::jass::native(n).is_some(),
        };
        match compiler::compile_unit(
            &[
                compiler::SourceFile {
                    name: "common.j",
                    text: &c,
                },
                compiler::SourceFile {
                    name: "blizzard.j",
                    text: &bl,
                },
                compiler::SourceFile {
                    name: "war3map.j",
                    text: &t,
                },
            ],
            &opts,
        ) {
            Ok(out) => Some(out),
            Err(e) => {
                eprintln!("三文件编译失败：{e:?}");
                return 3;
            }
        }
    } else {
        None
    };

    let host = BinHost {
        credit_grants: args.credit,
        game_ticks_seen: 0,
        hud_refreshes: 0,
        timer_gate: args.timer_clock,
        now_sec: 0.0,
    };
    let mut driver = FrameDriver::new(WorldEntryChain::new(session, slots, args.local_slot), host);

    // 世界启动编排（显式；`--net-stream`=0x1b GameStart 记录驱动，不前置启动
    // ——失败面=E-0231 事实A 六短路点透传）。
    if args.net_stream.is_none() {
        let started = driver.act(|chain, host| chain.begin_world(host, true, 0, 0));
        if let Err(e) = started {
            eprintln!("begin_world 失败：{e:?}");
            return 4;
        }
    }
    if args.chain_join {
        // join 参数接缝披露：事件 +0x34 描述符布局未证（e0231n 未决③），
        // 零域描述符=模型显式输入（net_group 面站体形状演示），非引擎真值。
        driver.act(|chain, _| {
            chain.set_chain_join(war3::world_entry::ChainJoin {
                descriptor: [0u32; DESCRIPTOR_DWORDS],
                net_a: 1,
                net_b: 7,
            })
        });
        println!("chain-join: descriptor=zero-seam net_a=1 net_b=7");
    }

    // 脚本车道安装+引导（引擎序=E-0211 J3：〈init〉→config〔Instance 建立场
    // 期〕→main〔世界启动期〕；产品=begin_world 后显式动作——自动序沿留）。
    if let Some(out) = script_out {
        let (wn, sn, un) = (
            out.words.len(),
            out.symbol_names.len(),
            out.unsupported.len(),
        );
        let installed = driver.act(|chain, _| {
            chain
                .install_script_lane(out.words, out.symbol_names)
                .is_ok()
        });
        if !installed {
            eprintln!("脚本车道装载遍失败");
            return 5;
        }
        println!("script: lane=installed words={wn} symbols={sn} notes={un}");
        let r_init = driver.act(|chain, _| chain.script_run_named("<init>", false));
        println!(
            "script <init>: {}",
            r_init
                .as_ref()
                .map(fmt_run)
                .unwrap_or_else(|| "no-lane".into())
        );
        let r_cfg = driver.act(|chain, _| chain.script_boot_config());
        println!(
            "script config: {}",
            r_cfg
                .as_ref()
                .map(fmt_run)
                .unwrap_or_else(|| "no-lane".into())
        );
        let r_main = driver.act(|chain, _| chain.script_run_main());
        println!(
            "script main: {}",
            r_main
                .as_ref()
                .map(fmt_run)
                .unwrap_or_else(|| "no-lane".into())
        );
    }

    // 开跑站链（显式注入：F3 三站 NONE→JOINED→STATE_3→PLAYING；触发源已闭合
    // =记录流 0x1c GameReady（类键 0x4009007f）〔E-0231 沿留闭环〕——不自动注入，--open-gate 显式请求才走）。
    if args.open_gate {
        let desc = [0u32; DESCRIPTOR_DWORDS];
        let ok = driver.act(|chain, host| {
            chain
                .net_join(host, 0, 1, true, &desc, 1, 7)
                .is_ok_and(|_| {
                    chain
                        .net_event_state3(host, 0, 1)
                        .is_ok_and(|_| chain.net_event_playing(host, 0, 1).is_ok())
                })
        });
        if !ok {
            eprintln!("open-gate 站体拒绝");
            return 4;
        }
        driver.chain_mut().world_mut().session.records[0].cmd_buffer_0284 = args.buffer;
    }

    // 固定节拍连续帧驱动（无墙钟；时间戳=算术序列）。`--timer-clock ts`：
    // 逐帧供给族 +0x48 读数（策略声明见模块头）+执行域 fire 统计累计。
    // `--net-stream`：每帧喂一条记录（到达节奏=显式输入），帧末消费世界
    // 启动请求（0x1b GameStart 两段式第二段——begin_world+链级 Live）。
    let batch = fixed_cadence(args.start_ts, args.step_ms, args.frames);
    let (mut s_fires, mut s_actions, mut s_errors) = (0u64, 0u64, 0u64);
    for (i, input) in batch.into_iter().enumerate() {
        if let Some(rec) = net_records.get(i) {
            driver.act(|chain, _| chain.push_command_record(rec.clone()));
        }
        if args.timer_clock {
            driver.host_mut().now_sec = input.ts_ms as f32 / 1000.0;
        }
        let ts = input.ts_ms;
        driver.push_frame(input);
        if args.net_stream.is_some() {
            let served =
                driver.act(|chain, host| chain.service_world_start_request(host, true, 0, 0));
            match served {
                Some(Ok(rec)) => println!(
                    "world-start ts={} phase={:?}->Live src={} world={:?} latch={} tag={:?}",
                    ts,
                    rec.session_phase_before,
                    rec.live.source.label(),
                    rec.world_phase_at_entry,
                    rec.observation.in_game_0610,
                    rec.observation.state_tag
                ),
                Some(Err(e)) => println!("world-start-refused ts={} {:?}", ts, e),
                None => {}
            }
        }
        if args.script {
            for t in driver.chain().last_script_ticks() {
                for f in &t.fires {
                    s_fires += 1;
                    s_actions += f.action_runs.len() as u64;
                    s_errors += u64::from(f.action_runs.iter().any(|(_, r)| r.is_err()));
                }
            }
        }
    }

    // 报告（确定性输出：逐帧单行+汇总）。
    for r in driver.reports() {
        let drive = match (&r.drive, &r.blocked) {
            (Some(DriveReport { cause, .. }), _) => format!(
                "gate_ticks={} idle={} async={}",
                cause.game_ticks,
                u8::from(cause.idle_tick),
                u8::from(cause.async_idle)
            ),
            (None, Some(b)) => format!("blocked={b:?}"),
            _ => "no-drive".into(),
        };
        println!(
            "frame={} ts={} phase={:?}->{:?} gs={} ms={} sess={:?} {drive}",
            r.frame,
            r.ts_ms,
            r.chain_phase_before,
            r.chain_phase_after,
            r.game_state,
            r.game_ms,
            r.session_phase
        );
    }
    let (ticks, hud) = (driver.host().game_ticks_seen, driver.host().hud_refreshes);
    println!(
        "summary frames={} game_ticks_pumped={} hud_refreshes={} playable={}",
        driver.frames(),
        ticks,
        hud,
        driver.chain().playability().playable()
    );
    if args.script {
        println!(
            "script_ticks fires={} actions={} errors={}",
            s_fires, s_actions, s_errors
        );
    }
    if args.net_stream.is_some() {
        println!(
            "chain: records={} routes={} latch={} live={:?}",
            net_records.len(),
            driver.chain().chain_routes().len(),
            driver.chain().in_game_0610(),
            driver
                .chain()
                .session()
                .live_entry()
                .map(|e| e.source.label())
        );
    }
    0
}

fn main() {
    std::process::exit(real_main());
}
