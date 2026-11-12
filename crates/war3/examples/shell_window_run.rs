//! S0 活壳真机开窗运行器（E-0107 harness 工具面，examples 载体）。
//!
//! 驱动 [`war3::render::shell`] 的真机路径：实开窗、surface 实配置、
//! 实帧呈现，预算内优雅退出并打印摘要行——真机开窗呈现接通事实的
//! 程序化记录载体（无视觉判断；帧哈希/像素内容不在本工具面）。

const USAGE: &str = "\
shell-window-run——S0 活壳真机开窗运行器（E-0107 harness 工具面）

用法：shell-window-run [选项]

选项：
  --frames <n>     呈现帧数预算（默认 120；0 = 不限帧）
  --ms <n>         运行时长预算毫秒（默认 10000；0 = 不限时）
  --mode <m>       windowed | fullscreen（默认 windowed；全屏在本机已知
                   秒退=E-0107 未决④，探针勿用 fullscreen 归因该问题）
  -h | --help      本帮助

退出码：0 正常退出（含预算到达）；1 壳错误（摘要行 ERROR kind=…）
";

fn main() {
    std::process::exit(real_main());
}

fn real_main() -> i32 {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.iter().any(|a| a == "-h" || a == "--help") {
        print!("{USAGE}");
        return 0;
    }

    let mut max_frames: Option<u64> = Some(120);
    let mut max_ms: Option<u64> = Some(10_000);
    let mut mode = war3::render::WindowMode::Windowed;

    let mut i = 0;
    while i < argv.len() {
        let a = &argv[i];
        let mut value = || -> Option<String> {
            i += 1;
            argv.get(i).cloned()
        };
        let bad = |msg: &str| {
            eprintln!("用法错误：{msg}\n\n{USAGE}");
        };
        match a.as_str() {
            "--frames" => match value().and_then(|v| v.parse().ok()) {
                Some(n) => max_frames = if n == 0 { None } else { Some(n) },
                None => {
                    bad("--frames 需要非负整数");
                    return 2;
                }
            },
            "--ms" => match value().and_then(|v| v.parse().ok()) {
                Some(n) => max_ms = if n == 0 { None } else { Some(n) },
                None => {
                    bad("--ms 需要非负整数");
                    return 2;
                }
            },
            "--mode" => match value().as_deref() {
                Some("windowed") => mode = war3::render::WindowMode::Windowed,
                Some("fullscreen") => mode = war3::render::WindowMode::Fullscreen,
                other => {
                    bad(&format!("--mode 取值未知：{other:?}"));
                    return 2;
                }
            },
            other => {
                bad(&format!("未知参数：{other:?}"));
                return 2;
            }
        }
        i += 1;
    }

    let mut prefs = war3::prefs::RuntimePreferences::new();
    let truth = war3::render::read_display_truth(&mut prefs);
    let budget = war3::render::RunBudget {
        max_frames,
        max_ms,
    };
    match war3::render::run_with_mode_budget(mode, &truth, budget) {
        Ok(s) => {
            let adapter = match &s.adapter {
                Some(a) => format!("{} ({:?}, {:?})", a.name, a.device_type, a.backend),
                None => "none".into(),
            };
            println!(
                "SUMMARY frames={} elapsed_ms={} budget_reached={} adapter={}",
                s.frames_presented, s.elapsed_ms, s.budget_reached, adapter
            );
            0
        }
        Err(e) => {
            println!("ERROR kind={e:?}");
            1
        }
    }
}
