//! game_client 的命令行参数与帧级输入脚本文法。

use std::collections::BTreeMap;

use war3::game_input::{
    host_close, host_focus, host_mouse_button, host_mouse_move, host_wheel, winit_key,
    HostMouseButton, NormalizedInput, WinitKeyInput,
};

use super::EXIT_USAGE;

pub(super) const USAGE: &str = "\
game-client -- war3rs formal game entry (menu phase | map/world composition root;
NOT playable)

Usage: game_client [options]              (menu phase: boot->MainMenu direct)
       game_client [options] --map <path> (map phase: world entry chain)

Menu phase (--map absent): glue menu chain over screenmgr/evtrt runtimes with
  audio transitions (E-0008/E-0126/E-0114/E-0120/E-0121/E-0122/E-0094 family/
  E-0029xE-0129); FIRST_BATCH screens [0,2,3,4] assembled; evidence contract
  in menu.rs header.

Options:
  --map <p>          map path (LoadSession single source; ABSENT = menu phase)
  --datadir <p>      install root (default: exe directory, E-0218 R1)
  --windowed         windowed mode: winit event loop + wgpu surface present
                     (default)
  --headless         headless mode: fixed-frame run, no window/surface
                     (menu phase: scripted key feed only, no GPU);
                     map phase present = one offscreen WARP render at the end
  --frames <n>       frame budget (default unlimited — plain launch stays
                     open until closed, 2026-12-11; 0 = unlimited).
                     Headless runs must pass --frames/--ms or an
                     input-script close token, else they never terminate
  --ms <n>           run-time budget in milliseconds (default unlimited;
                     0 = unlimited)
  --slots <n>        world slot count (default 0 = session player count;
                     table length unproven = caller-supplied, E-0231 fact F)
  --local-slot <n>   local slot [env+0x610] (default 1; two-reading tension
                     unproven, E-0231 open-8)
  --rate-tier <n>    world_start rate tier param 0..=2 (default 0;
                     war3_game precedent; E-0231 fact I)
  --credit <n>       command-buffer credit grants of 25ms each, finite
                     (default 10000; standalone supply path unproven per
                     E-0231 fact H — diagnostic supply, war3_game same form)
  --buffer <ms>      seed [slot0+0x284] after --open-gate (default 25)
  --open-gate        explicitly inject F3 stations NONE->JOINED->STATE_3->
                     PLAYING (local GameReady record supply pending; explicit
                     injection discipline, same as war3_game)
  --jass-gate <s>    open | closed (default open). closed = diagnostic
                     injection of FUN_6f7e3200 JASS session returning 0.
  --input-script <s> headless input schedule '@<frame>:token;...' tokens:
                     key:<vkhex>:<down|repeat|up> | mouse:<l|r|m|x1|x2>:
                     <down|up>:<x>:<y> | move:<x>:<y> | wheel:<x>:<delta>
                     | focus:<gain|lose> | close (E-0174 D7 host-domain
                     constructors; unproven families -> structured notes)
  --activate-gate <s> blocked | open (default blocked; no glue focus face in
                     this entry — flags 0x40 reading per E-0094-4; open =
                     explicit diagnostic injection, --open-gate discipline)
  --fullscreen       fullscreen switch (E-0139 switch 7; base = Gfx
                     Fullscreen registry default 1, live read gated on
                     E-0036 hive/prefix)
  --window           windowed switch (E-0139 switch 8; overrides base;
                     window creation = CW_USEDEFAULT x4, E-0012)
  --timer-clock ts   script lane timer-domain readings: gate=open and the
                     [timer+0x48] refresh source = frame ts arithmetic
                     seconds (supply policy declared; [game+0x48] writer
                     unproven = E-0231 open-8; war3_game same form; NOT an
                     engine-semantics claim)
  --prefs-store <s>  registry | memory (default registry). Preference
                     persistence backend for the menu phase (memory =
                     test harness: no real-registry side effects)
  --particles-applied <n>  explicit applied Particles preference (0xb) for the
                     direct-to-match entry: n=0|1|2 => 0.25/0.50/0.90 density
                     (others => 1.0); ABSENT = never applied (power-on 1.0f).
                     This is an applied-event input, NOT a persisted pref read
                     (E-0326 增补二 事实⑪; init batch phase 沿留⑥)
  -h | --help        this help

Exit codes: 0 ok/exit; 2 usage; 3 install-root; 4 map/load; 5 gpu; 6 jass;
7 world-entry/stations/frame-anomaly; 8 script bootstrap/lane (three-file
unit, compile, config@load-core, main@world-start non-completion = blocked,
no fake start)
";

// ---------------------------------------------------------------------------
// 参数面
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Args {
    pub(super) map: Option<String>,
    pub(super) datadir: Option<String>,
    pub(super) headless: bool,
    pub(super) max_frames: Option<u64>,
    pub(super) max_ms: Option<u64>,
    pub(super) slots: usize,
    pub(super) local_slot: i32,
    pub(super) rate_tier: u32,
    pub(super) credit: u32,
    pub(super) buffer: i32,
    pub(super) open_gate: bool,
    pub(super) jass_gate_closed: bool,
    pub(super) input_script: Option<String>,
    pub(super) activate_gate_open: bool,
    pub(super) sw_fullscreen: bool,
    pub(super) sw_window: bool,
    pub(super) timer_clock: bool,
    /// 偏好持久化后端（memory=测试承载门；缺省 registry=原版行为）。
    pub(super) prefs_store_memory: bool,
    /// 直进对局的显式已应用 `particles`（0xb）档；None=从未应用（上电 `1.0f`）。
    pub(super) particles_applied: Option<i32>,
}

impl Default for Args {
    fn default() -> Self {
        Args {
            map: None,
            datadir: None,
            headless: false,
            // 普通启动常开：缺省无帧数/时长预算（用户令 2026-12-11「跑就是
            // 一直开着」；与 menu_preview 交互入口同口径）。headless 自动跑
            // 必须显式给 --frames/--ms 或脚本 close 终止（见 USAGE）。
            max_frames: None,
            max_ms: None,
            slots: 0,
            local_slot: 1,
            rate_tier: 0,
            credit: 10_000,
            buffer: 25,
            open_gate: false,
            jass_gate_closed: false,
            input_script: None,
            activate_gate_open: false,
            sw_fullscreen: false,
            sw_window: false,
            timer_clock: false,
            prefs_store_memory: false,
            particles_applied: None,
        }
    }
}

fn parse_args_from(argv: Vec<String>) -> Result<Args, i32> {
    if argv.iter().any(|a| a == "-h" || a == "--help") {
        print!("{USAGE}");
        return Err(EXIT_USAGE);
    }
    let mut args = Args::default();
    let mut i = 0;
    while i < argv.len() {
        let a = &argv[i];
        let mut value = || -> Option<String> {
            i += 1;
            argv.get(i).cloned()
        };
        match a.as_str() {
            "--map" => match value() {
                Some(v) if !v.trim().is_empty() => args.map = Some(v),
                _ => {
                    eprintln!("ARG-ERROR: --map needs a non-empty path\n\n{USAGE}");
                    return Err(EXIT_USAGE);
                }
            },
            "--datadir" => match value() {
                Some(v) if !v.trim().is_empty() => args.datadir = Some(v),
                _ => {
                    eprintln!("ARG-ERROR: --datadir needs a non-empty path\n\n{USAGE}");
                    return Err(EXIT_USAGE);
                }
            },
            "--windowed" => args.headless = false,
            "--headless" => args.headless = true,
            "--frames" => match value().and_then(|v| v.parse::<u64>().ok()) {
                Some(n) => args.max_frames = (n != 0).then_some(n),
                None => {
                    eprintln!("ARG-ERROR: --frames needs a non-negative integer\n\n{USAGE}");
                    return Err(EXIT_USAGE);
                }
            },
            "--ms" => match value().and_then(|v| v.parse::<u64>().ok()) {
                Some(n) => args.max_ms = (n != 0).then_some(n),
                None => {
                    eprintln!("ARG-ERROR: --ms needs a non-negative integer\n\n{USAGE}");
                    return Err(EXIT_USAGE);
                }
            },
            "--slots" => match value().and_then(|v| v.parse::<usize>().ok()) {
                Some(n) => args.slots = n,
                None => {
                    eprintln!("ARG-ERROR: --slots needs a non-negative integer\n\n{USAGE}");
                    return Err(EXIT_USAGE);
                }
            },
            "--local-slot" => match value().and_then(|v| v.parse::<i32>().ok()) {
                Some(n) => args.local_slot = n,
                None => {
                    eprintln!("ARG-ERROR: --local-slot needs an integer\n\n{USAGE}");
                    return Err(EXIT_USAGE);
                }
            },
            "--rate-tier" => match value().and_then(|v| v.parse::<u32>().ok()) {
                Some(n) if n <= 2 => args.rate_tier = n,
                _ => {
                    eprintln!("ARG-ERROR: --rate-tier needs an integer 0..=2\n\n{USAGE}");
                    return Err(EXIT_USAGE);
                }
            },
            "--credit" => match value().and_then(|v| v.parse::<u32>().ok()) {
                Some(n) => args.credit = n,
                None => {
                    eprintln!("ARG-ERROR: --credit needs a non-negative integer\n\n{USAGE}");
                    return Err(EXIT_USAGE);
                }
            },
            "--buffer" => match value().and_then(|v| v.parse::<i32>().ok()) {
                Some(n) if n >= 0 => args.buffer = n,
                _ => {
                    eprintln!("ARG-ERROR: --buffer needs ms >= 0\n\n{USAGE}");
                    return Err(EXIT_USAGE);
                }
            },
            "--open-gate" => args.open_gate = true,
            "--jass-gate" => match value().as_deref() {
                Some("open") => args.jass_gate_closed = false,
                Some("closed") => args.jass_gate_closed = true,
                _ => {
                    eprintln!("ARG-ERROR: --jass-gate needs open|closed\n\n{USAGE}");
                    return Err(EXIT_USAGE);
                }
            },
            "--input-script" => match value() {
                Some(v) if !v.trim().is_empty() => args.input_script = Some(v),
                _ => {
                    eprintln!("ARG-ERROR: --input-script needs a non-empty schedule\n\n{USAGE}");
                    return Err(EXIT_USAGE);
                }
            },
            "--activate-gate" => match value().as_deref() {
                Some("blocked") => args.activate_gate_open = false,
                Some("open") => args.activate_gate_open = true,
                _ => {
                    eprintln!("ARG-ERROR: --activate-gate needs blocked|open\n\n{USAGE}");
                    return Err(EXIT_USAGE);
                }
            },
            "--fullscreen" => args.sw_fullscreen = true,
            "--window" => args.sw_window = true,
            "--particles-applied" => match value().and_then(|v| v.trim().parse::<i32>().ok()) {
                Some(n) => args.particles_applied = Some(n),
                None => {
                    eprintln!("ARG-ERROR: --particles-applied needs an integer\n\n{USAGE}");
                    return Err(EXIT_USAGE);
                }
            },
            "--prefs-store" => match value().as_deref() {
                Some("registry") => args.prefs_store_memory = false,
                Some("memory") => args.prefs_store_memory = true,
                _ => {
                    eprintln!(
                        "ARG-ERROR: --prefs-store needs registry|memory

{USAGE}"
                    );
                    return Err(EXIT_USAGE);
                }
            },
            "--timer-clock" => match value().as_deref() {
                Some("ts") => args.timer_clock = true,
                other => {
                    eprintln!("ARG-ERROR: --timer-clock only supports ts (single supply policy): {other:?}\n\n{USAGE}");
                    return Err(EXIT_USAGE);
                }
            },
            other => {
                eprintln!("ARG-ERROR: unknown argument {other:?}\n\n{USAGE}");
                return Err(EXIT_USAGE);
            }
        }
        i += 1;
    }
    // `--map` 缺席=菜单相位（boot 直达 MainMenu——A4 运行期实证，第 50 轮）；
    // 在场=对局相位（世界入口链）。两相位用法见 USAGE。
    Ok(args)
}

pub(super) fn parse_args() -> Result<Args, i32> {
    parse_args_from(std::env::args().skip(1).collect())
}

// ---------------------------------------------------------------------------
// 输入脚本（headless 显式输入面；E-0174 D7 宿主域构造器单一源；P1 客户端
// 窗口输入面 2026-11-16）
// ---------------------------------------------------------------------------

/// `'@<frame>:token;...'` → 帧号→归一化输入序列（origin=Host 注入面）。
/// token 文法见 USAGE；坏 token=Err(原文)（ARG-ERROR 面）。
pub(super) fn parse_input_script(
    script: &str,
) -> Result<BTreeMap<u64, Vec<NormalizedInput>>, String> {
    let mut schedule: BTreeMap<u64, Vec<NormalizedInput>> = BTreeMap::new();
    for token in script.split(';').map(str::trim).filter(|t| !t.is_empty()) {
        let (frame_str, body) = match token.split_once(':') {
            Some((f, rest)) if f.starts_with('@') => (f.trim_start_matches('@'), rest),
            // 无帧前缀=帧 0。
            _ => ("0", token),
        };
        let frame: u64 = frame_str
            .parse()
            .map_err(|_| format!("bad-frame {token:?}"))?;
        let parts: Vec<&str> = body.split(':').collect();
        let norm = match parts.as_slice() {
            ["key", vk, phase] => {
                let vk = u32::from_str_radix(vk.trim_start_matches("0x"), 16)
                    .map_err(|_| format!("bad-vk {token:?}"))?;
                let (pressed, repeat) = match *phase {
                    "down" => (true, false),
                    "repeat" => (true, true),
                    "up" => (false, false),
                    _ => return Err(format!("bad-key-phase {token:?}")),
                };
                winit_key(WinitKeyInput {
                    vk,
                    repeat,
                    pressed,
                })
            }
            ["mouse", button, phase, x, y] => {
                let button = match *button {
                    "l" => HostMouseButton::Left,
                    "r" => HostMouseButton::Right,
                    "m" => HostMouseButton::Middle,
                    "x1" => HostMouseButton::X1,
                    "x2" => HostMouseButton::X2,
                    _ => return Err(format!("bad-mouse-button {token:?}")),
                };
                let pressed = match *phase {
                    "down" => true,
                    "up" => false,
                    _ => return Err(format!("bad-mouse-phase {token:?}")),
                };
                let x: i32 = x.parse().map_err(|_| format!("bad-x {token:?}"))?;
                let y: i32 = y.parse().map_err(|_| format!("bad-y {token:?}"))?;
                host_mouse_button(button, pressed, x, y)
            }
            ["move", x, y] => {
                let x: i32 = x.parse().map_err(|_| format!("bad-x {token:?}"))?;
                let y: i32 = y.parse().map_err(|_| format!("bad-y {token:?}"))?;
                host_mouse_move(x, y)
            }
            ["wheel", x, delta] => {
                let x: i32 = x.parse().map_err(|_| format!("bad-x {token:?}"))?;
                let delta: i32 = delta.parse().map_err(|_| format!("bad-delta {token:?}"))?;
                host_wheel(x, delta)
            }
            ["focus", dir] => {
                let active = match *dir {
                    "gain" => true,
                    "lose" => false,
                    _ => return Err(format!("bad-focus {token:?}")),
                };
                // 焦点对=两条归一化（WM_ACTIVATE+WM_ACTIVATEAPP 共发）。
                schedule
                    .entry(frame)
                    .or_default()
                    .extend(host_focus(active));
                continue;
            }
            ["close"] => host_close(),
            _ => return Err(format!("bad-token {token:?}")),
        };
        schedule.entry(frame).or_default().push(norm);
    }
    Ok(schedule)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn args_parse_flags_and_optional_map() {
        // `--map` 缺席=菜单相位（合法，2026-11-16 菜单相位）；不再 usage 错。
        let a = parse_args_from(vec!["--headless".to_string()]).expect("菜单相位缺省参数");
        assert!(a.map.is_none() && a.headless);
        // 普通启动常开：空参数=无帧数/时长预算（用户令 2026-12-11）；
        // 显式 `--frames 0`/`--ms 0` 同义无限制。
        let a = parse_args_from(vec![]).expect("普通启动空参数");
        assert!(a.map.is_none() && !a.headless);
        assert_eq!(a.max_frames, None);
        assert_eq!(a.max_ms, None);
        let a = parse_args_from(vec![
            "--frames".to_string(),
            "0".to_string(),
            "--ms".to_string(),
            "0".to_string(),
        ])
        .expect("显式无限制");
        assert_eq!(a.max_frames, None);
        assert_eq!(a.max_ms, None);
        let a = parse_args_from(vec![
            "--map".to_string(),
            "m.w3m".to_string(),
            "--headless".to_string(),
            "--frames".to_string(),
            "8".to_string(),
            "--open-gate".to_string(),
            "--jass-gate".to_string(),
            "closed".to_string(),
            "--rate-tier".to_string(),
            "1".to_string(),
            "--slots".to_string(),
            "2".to_string(),
            "--credit".to_string(),
            "64".to_string(),
            "--buffer".to_string(),
            "25".to_string(),
        ])
        .expect("合法参数集");
        assert!(a.headless);
        assert!(a.open_gate);
        assert!(a.jass_gate_closed);
        assert_eq!(a.max_frames, Some(8));
        assert_eq!(a.rate_tier, 1);
        assert_eq!(a.slots, 2);
        assert_eq!(a.credit, 64);
        assert_eq!(a.buffer, 25);
        assert_eq!(
            parse_args_from(vec![
                "--rate-tier".to_string(),
                "3".to_string(),
                "--map".to_string(),
                "m".to_string()
            ])
            .unwrap_err(),
            EXIT_USAGE
        );
        assert_eq!(
            parse_args_from(vec![
                "--bogus".to_string(),
                "--map".to_string(),
                "m".to_string()
            ])
            .unwrap_err(),
            EXIT_USAGE
        );
    }
}
