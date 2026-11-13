//! E-0107 重建侧真机 runner 运行器（harness 工具面，examples 载体）。
//!
//! 以 [`war3::harness::RenderRunner`]（ScenarioRunner 实现）驱动 S0 演示壳
//! 跑完场景时间线，产出与 recorder 同构的 `bundle.json`（side=
//! rebuild-s0-shell）。观察边界：帧哈希=离屏清屏回读；输入只记驱动回执；
//! PCM 维度如实缺席——详见 `harness::render_runner` 模块文档。

const USAGE: &str = "\
harness-render-runner——E-0107 重建侧真机 runner（harness 工具面）

用法：harness-render-runner --scenario <path.json> [选项]

必选：
  --scenario <path>        场景 JSON（evidence/harness/scenarios/ 语料）

选项：
  --out <dir>              产物目录（默认 evidence/harness/captures/<scenario-id>-rebuild，
                           相对当前工作目录=仓库根）；拒绝覆盖已存在 bundle.json
  --tail-ms <n>            末事件后收尾捕获窗毫秒（默认 3000）
  --hash-interval-ms <n>   帧哈希最小间隔毫秒（默认 200；0=每呈现帧）
  --plan-only              只解析场景并打印计划，不开窗（无桌面可跑）
  -h | --help              本帮助

退出码：0 成功；2 用法/场景错误；4 runner 失败；5 落盘失败
";

struct Args {
    scenario_path: String,
    out_dir: Option<String>,
    tail_ms: u64,
    hash_interval_ms: u64,
    plan_only: bool,
}

fn parse_args(argv: &[String]) -> Result<Args, String> {
    let mut scenario_path = None;
    let mut out_dir = None;
    let mut tail_ms = 3000u64;
    let mut hash_interval_ms = 200u64;
    let mut plan_only = false;
    let mut i = 0;
    while i < argv.len() {
        let a = &argv[i];
        let mut value = || -> Option<String> {
            i += 1;
            argv.get(i).cloned()
        };
        match a.as_str() {
            "--scenario" => match value() {
                Some(v) => scenario_path = Some(v),
                None => return Err("--scenario 缺少取值".into()),
            },
            "--out" => match value() {
                Some(v) => out_dir = Some(v),
                None => return Err("--out 缺少取值".into()),
            },
            "--tail-ms" => match value().and_then(|v| v.parse().ok()) {
                Some(n) => tail_ms = n,
                None => return Err("--tail-ms 需要整数".into()),
            },
            "--hash-interval-ms" => match value().and_then(|v| v.parse().ok()) {
                Some(n) => hash_interval_ms = n,
                None => return Err("--hash-interval-ms 需要整数".into()),
            },
            "--plan-only" => plan_only = true,
            other => return Err(format!("未知参数：{other:?}")),
        }
        i += 1;
    }
    Ok(Args {
        scenario_path: scenario_path.ok_or("缺少 --scenario")?,
        out_dir,
        tail_ms,
        hash_interval_ms,
        plan_only,
    })
}

fn main() {
    std::process::exit(real_main());
}

fn real_main() -> i32 {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.iter().any(|a| a == "-h" || a == "--help") {
        print!("{USAGE}");
        return 0;
    }
    let args = match parse_args(&argv) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("用法错误：{e}\n\n{USAGE}");
            return 2;
        }
    };

    let scenario_text = match std::fs::read_to_string(&args.scenario_path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("读取场景失败（{}）：{e}", args.scenario_path);
            return 2;
        }
    };
    let scenario = match war3::harness::parse_scenario_str(&scenario_text) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("场景解析失败：{e}");
            return 2;
        }
    };

    if args.plan_only {
        let timeline = war3::harness::expand_timeline(&scenario);
        println!(
            "scenario={} end_ms={}",
            scenario.id,
            war3::harness::timeline_end_ms(&scenario)
        );
        for ev in &timeline {
            println!("  t_ms={} {:?}", ev.t_ms, ev.payload);
        }
        return 0;
    }

    let out_dir = match &args.out_dir {
        Some(d) => std::path::PathBuf::from(d),
        None => {
            std::path::PathBuf::from(format!("evidence/harness/captures/{}-rebuild", scenario.id))
        }
    };
    let bundle_path = out_dir.join("bundle.json");
    if bundle_path.exists() {
        eprintln!("拒绝覆盖已存在产物：{}", bundle_path.display());
        return 5;
    }

    println!(
        "runner=rebuild-s0-shell scenario={} tail_ms={} hash_interval_ms={}",
        scenario.id, args.tail_ms, args.hash_interval_ms
    );
    let mut runner = war3::harness::RenderRunner {
        config: war3::harness::RenderRunnerConfig {
            mode: war3::render::WindowMode::Windowed,
            tail_ms: args.tail_ms,
            hash_interval_ms: args.hash_interval_ms,
        },
    };
    let bundle = match war3::harness::ScenarioRunner::run(&mut runner, &scenario) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("runner 失败：{e}");
            return 4;
        }
    };

    let json = war3::harness::bundle_to_json(&bundle);
    if let Err(e) = std::fs::create_dir_all(&out_dir) {
        eprintln!("创建产物目录失败（{}）：{e}", out_dir.display());
        return 5;
    }
    if let Err(e) = std::fs::write(&bundle_path, json) {
        eprintln!("落盘失败（{}）：{e}", bundle_path.display());
        return 5;
    }
    println!(
        "bundle: {}（side={} frames={} pcm={} events={}）",
        bundle_path.display(),
        bundle.side,
        bundle.frames.len(),
        bundle.pcm.len(),
        bundle.events.len()
    );
    0
}
