//! menu_preview——主菜单预览包游戏入口 bin（P4 里程碑 `package-milestone` 的
//! 交付面；2026-11-12 用户拍板「新增 package-milestone」，PROJECT「里程碑打包」
//! 条款）。
//!
//! **2026-11-18 菜单流程交付窗起，本 bin 为薄壳**：菜单流程实现统一收口在
//! `war3::menuflow`（与 `game_client --map 缺席` 菜单相位同一源——单一实现
//! 双薄入口，消除「预览包能显示但鼠标点不动 / 正式入口无背景模型」的能力
//! 分裂）。本壳只负责预览参数面：缺省=窗口不限预算（用户可持续操作到关窗，
//! 交付 exe 形态）、`--frames/--ms 0`=不限、`--audio-backend recording` 诊断
//! 后端、`--dump-frame` 首帧落盘、`--prefs-store` 偏好后端门。
//!
//! 能力面（全部来自 menuflow，证据契约见 `menuflow.rs` 档头）：15 屏支持域
//! 装配、键鼠完整链（E-0094④/E-0174×E-0244）、Title/MM 背景模型（E-0233）、
//! 音频编排（E-0029×E-0129）、DialogWar3 弹窗模态门（E-0246）、偏好持久化
//! （E-0005/32/36）、MM 退出链（E-0114②）、SUBMIT-AUDIT（E-0234）。
//!
//! 输出面（控制台 GBK——打印行一律 ASCII）：装配/结构化行全集见 menuflow；
//! 失败=`INSTALL-ROOT-ERROR`/`BLOCKED`+退出码 3、用法错码 2、GPU 失败码 5。

use std::collections::BTreeMap;

use war3::game_input::{KeyKind, NormalizedInput};
use war3::menuflow::{MenuConfig, PrefsStoreKind};

const USAGE: &str = "\
menu-preview -- war3rs menu-flow delivery entry (milestone package, not final)

Unified implementation lives in war3::menuflow (shared with game_client's
menu phase). This shell only carries preview-facing defaults.

Usage: menu_preview [options]

Options:
  --frames <n>    presented-frame budget (default 0 = unlimited; the
                  delivery exe stays interactive until window close)
  --ms <n>        run-time budget in milliseconds (default 0 = unlimited)
  --datadir <p>   install root directory (default: exe directory, E-0218 R1)
  --registry      enable registry InstallPath branch (needs win32 feature)
  --headless      no window/GPU: built-in scripted key feed over the GlueMgr
                  runtime (structured lines only; verification entry)
  --audio-backend <b>  null | recording (default null; real device output
                  deferred to TR-HARNESS)
  --prefs-store <b>    registry | memory (default registry; memory = test
                  harness without real-registry side effects)
  --dump-frame <p> write the first presented frame (raw RGBA) to <p>
                  (engineering diagnostic; window-path parity source)
  --time-offset <ms>  add a constant offset (milliseconds) to the animation
                  clock, pinning the per-screen first frame to a chosen
                  animation phase (engineering diagnostic for same-phase
                  comparison; default 0 = default-path behavior bit-identical;
                  the dump log line prints the effective t and the active
                  background camera eye/at/fov/near/far)
  -h | --help     this help

Exit codes: 0 ok (incl. exit-chain/window close); 2 usage; 3 install-root
fatal (code 3/0x104) or blocked; 5 gpu
";

fn main() {
    std::process::exit(real_main());
}

struct Args {
    max_frames: Option<u64>,
    max_ms: Option<u64>,
    datadir: Option<String>,
    registry: bool,
    headless: bool,
    audio_recording: bool,
    dump_frame: Option<String>,
    prefs_memory: bool,
    time_offset_ms: u64,
}

fn parse_args() -> Result<Args, i32> {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.iter().any(|a| a == "-h" || a == "--help") {
        print!("{USAGE}");
        return Err(0);
    }
    // 交付缺省=不限预算（menu_preview 历史缺省 120 帧/10s 已随统一交付窗
    // 退役——「打开即自动退出」不再成立；显式 0=不限语义保留）。
    let mut args = Args {
        max_frames: None,
        max_ms: None,
        datadir: None,
        registry: false,
        headless: false,
        audio_recording: false,
        dump_frame: None,
        prefs_memory: false,
        time_offset_ms: 0,
    };
    let mut i = 0;
    while i < argv.len() {
        let a = &argv[i];
        let mut value = || -> Option<String> {
            i += 1;
            argv.get(i).cloned()
        };
        match a.as_str() {
            "--frames" => match value().and_then(|v| v.parse::<u64>().ok()) {
                Some(n) => args.max_frames = (n != 0).then_some(n),
                None => {
                    eprintln!("ARG-ERROR: --frames needs a non-negative integer\n\n{USAGE}");
                    return Err(2);
                }
            },
            "--ms" => match value().and_then(|v| v.parse::<u64>().ok()) {
                Some(n) => args.max_ms = (n != 0).then_some(n),
                None => {
                    eprintln!("ARG-ERROR: --ms needs a non-negative integer\n\n{USAGE}");
                    return Err(2);
                }
            },
            "--datadir" => match value() {
                Some(v) if !v.trim().is_empty() => args.datadir = Some(v),
                _ => {
                    eprintln!("ARG-ERROR: --datadir needs a non-empty path\n\n{USAGE}");
                    return Err(2);
                }
            },
            "--registry" => args.registry = true,
            "--headless" => args.headless = true,
            "--dump-frame" => match value() {
                Some(v) if !v.trim().is_empty() => args.dump_frame = Some(v),
                _ => {
                    eprintln!("ARG-ERROR: --dump-frame needs a non-empty path\n\n{USAGE}");
                    return Err(2);
                }
            },
            "--audio-backend" => match value().as_deref() {
                Some("null") => args.audio_recording = false,
                Some("recording") => args.audio_recording = true,
                _ => {
                    eprintln!("ARG-ERROR: --audio-backend needs null|recording\n\n{USAGE}");
                    return Err(2);
                }
            },
            "--time-offset" => match value().and_then(|v| v.parse::<u64>().ok()) {
                Some(n) => args.time_offset_ms = n,
                None => {
                    eprintln!("ARG-ERROR: --time-offset needs a non-negative integer\n\n{USAGE}");
                    return Err(2);
                }
            },
            "--prefs-store" => match value().as_deref() {
                Some("registry") => args.prefs_memory = false,
                Some("memory") => args.prefs_memory = true,
                _ => {
                    eprintln!("ARG-ERROR: --prefs-store needs registry|memory\n\n{USAGE}");
                    return Err(2);
                }
            },
            other => {
                eprintln!("ARG-ERROR: unknown argument {other:?}\n\n{USAGE}");
                return Err(2);
            }
        }
        i += 1;
    }
    Ok(args)
}

/// 无头演示脚本（menu_preview 历史冒烟序保留：Title→MM→SP→MM→Options→
/// Cancel 回 MM——覆盖切屏/取消/返回/音频过渡四面的结构化行面；非行为
/// 证据声明同 menuflow）。
fn demo_schedule() -> BTreeMap<u64, Vec<NormalizedInput>> {
    const TAB: u32 = 0x09;
    const RETURN: u32 = 0x0D;
    const ESC: u32 = 0x1B;
    let press = |vk: u32| NormalizedInput::Key {
        vk,
        kind: KeyKind::Press,
        repeat: 0,
        engine_code: None,
    };
    (0u64..)
        .zip([TAB, TAB, RETURN, ESC, TAB, TAB, TAB, RETURN, ESC])
        .map(|(f, vk)| (f, vec![press(vk)]))
        .collect()
}

fn real_main() -> i32 {
    let args = match parse_args() {
        Ok(a) => a,
        Err(code) => return code,
    };
    let schedule = args.headless.then(demo_schedule);
    let cfg = MenuConfig {
        datadir: args.datadir,
        registry: args.registry,
        headless: args.headless,
        budget_frames: args.max_frames,
        budget_ms: args.max_ms,
        audio_recording: args.audio_recording,
        dump_frame: args.dump_frame,
        prefs_store: if args.prefs_memory {
            PrefsStoreKind::Memory
        } else {
            PrefsStoreKind::Registry
        },
        // boot 直达主菜单=menuflow 缺省（第 50 轮 A4 运行期实证消费）；
        // 2026-11-20 用户令「默认就显示按钮」的显式 Some(2) 退役（单一源）。
        boot_screen: None,
        time_offset_ms: args.time_offset_ms,
    };
    war3::menuflow::run(cfg, schedule.as_ref())
}
