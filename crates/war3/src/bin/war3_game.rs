//! 正式 headless game 入口（2026-11-16 主链帧驱动班）：winit 真窗口入口
//! 未稳前的确定性 driver 入口——地图装载 → 世界入口链 → 固定节拍连续帧
//! 驱动 → stdout 逐帧/汇总报告（无墙钟、双跑同输出）。
//!
//! 边界（与 `war3::frame_driver` 同源）：不把 WaitWorld 变 Live、世界模拟
//! Pending 不空转、开跑站/时间戳全部显式输入（`--open-gate`=F3 三站显式
//! 注入，触发源未证=E-0231 新沿留注记）。真窗口/呈现入口归 render 侧后续窗。
//!
//! 用法：
//!
//! ```text
//! war3_game --map <path.w3m> [--frames N] [--start-ts ms] [--step-ms ms]
//!           [--slots N] [--local-slot N] [--buffer ms] [--credit N]
//!           [--open-gate]
//! ```

use std::num::NonZeroUsize;

use war3::frame_driver::{fixed_cadence, FrameDriver};
use war3::game_session::{LoadPolicy, LoadSession, StartOutcome};
use war3::netsession::DESCRIPTOR_DWORDS;
use war3::tick_runtime::{DriveReport, WorldTickHost};
use war3::world_entry::WorldEntryChain;
use war3::worldstart::WorldStartHost;

/// bin 宿主：worldstart 全门放行（rate=0 档）+ **有限**信用供给（PAUSED
/// 本机槽 1 回充形态要求信用有限否则 turn 环不退——tick_runtime 档头纪律）。
struct BinHost {
    credit_grants: u32,
    game_ticks_seen: usize,
    hud_refreshes: usize,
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
}

fn parse_args() -> Result<Args, i32> {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.iter().any(|a| a == "-h" || a == "--help") {
        println!("war3_game — headless 确定性主链帧驱动入口（详见 war3::frame_driver 档头）");
        println!(
            "--map <path.w3m> [--frames N=600] [--start-ts ms=0] [--step-ms ms=25] \
             [--slots N=2] [--local-slot N=1] [--buffer ms=25] [--credit N=10000] [--open-gate]"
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
    })
}

fn real_main() -> i32 {
    let args = match parse_args() {
        Ok(a) => a,
        Err(code) => return code,
    };
    let slots = NonZeroUsize::new(args.slots.max(1)).expect("slots≥1");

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

    let host = BinHost {
        credit_grants: args.credit,
        game_ticks_seen: 0,
        hud_refreshes: 0,
    };
    let mut driver = FrameDriver::new(WorldEntryChain::new(session, slots, args.local_slot), host);

    // 世界启动编排（显式；失败面=E-0231 事实A 六短路点透传）。
    let started = driver.act(|chain, host| chain.begin_world(host, true, 0, 0));
    if let Err(e) = started {
        eprintln!("begin_world 失败：{e:?}");
        return 4;
    }

    // 开跑站链（显式注入：F3 三站 NONE→JOINED→STATE_3→PLAYING；触发源未证
    // =E-0231 新沿留——不自动注入，--open-gate 显式请求才走）。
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

    // 固定节拍连续帧驱动（无墙钟；时间戳=算术序列）。
    let batch = fixed_cadence(args.start_ts, args.step_ms, args.frames);
    driver.run(batch);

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
    0
}

fn main() {
    std::process::exit(real_main());
}
