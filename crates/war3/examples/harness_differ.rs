//! E-0107 diff 三维指标执行器（harness 工具面，examples 载体）。
//!
//! 读两份同构 `bundle.json`（recorder 原版侧 / RenderRunner 重建侧 /
//! 双份原版侧跑间对照皆可），跑 [`war3::harness::diff`] 三维指标并打印
//! 结构化报告。纯机械事实输出，不定验收结论（K2 材料口径）。

const USAGE: &str = "\
harness-differ——E-0107 diff 三维指标执行器（harness 工具面）

用法：harness-differ --before <bundle.json> --after <bundle.json> [选项]

必选：
  --before <path>            左侧捕获 bundle.json
  --after <path>             右侧捕获 bundle.json

选项：
  --frame-collapse           帧维度按「连续同帧游程坍缩」归一（fps 归一口径）
  --pcm-window <n>           PCM 滑窗对齐宽度（段序号计；默认 0=严格同位）
  --event-slip <n>           事件帧级 Δt 容差（帧序号差上限；默认 0=同帧边界）
  -h | --help                本帮助

退出码：0 执行成功（报告如实含失配）；2 用法/读盘错误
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

    let mut before = None;
    let mut after = None;
    let mut frame_collapse = false;
    let mut pcm_window = 0usize;
    let mut event_slip = 0u32;
    let mut i = 0;
    while i < argv.len() {
        let a = &argv[i];
        let mut value = || -> Option<String> {
            i += 1;
            argv.get(i).cloned()
        };
        match a.as_str() {
            "--before" => match value() {
                Some(v) => before = Some(v),
                None => return usage_err("--before 缺少取值"),
            },
            "--after" => match value() {
                Some(v) => after = Some(v),
                None => return usage_err("--after 缺少取值"),
            },
            "--frame-collapse" => frame_collapse = true,
            "--pcm-window" => match value().and_then(|v| v.parse().ok()) {
                Some(n) => pcm_window = n,
                None => return usage_err("--pcm-window 需要整数"),
            },
            "--event-slip" => match value().and_then(|v| v.parse().ok()) {
                Some(n) => event_slip = n,
                None => return usage_err("--event-slip 需要整数"),
            },
            other => return usage_err(&format!("未知参数：{other:?}")),
        }
        i += 1;
    }

    let load = |tag: &str, path: &str| -> Result<war3::harness::CaptureBundle, String> {
        let text =
            std::fs::read_to_string(path).map_err(|e| format!("读取 {tag} 失败（{path}）：{e}"))?;
        war3::harness::parse_bundle_json(&text)
            .map_err(|e| format!("解析 {tag} 失败（{path}）：{e}"))
    };

    let (b_path, a_path) = match (before, after) {
        (Some(b), Some(a)) => (b, a),
        _ => return usage_err("缺少 --before/--after"),
    };
    let (b, a) = match (load("before", &b_path), load("after", &a_path)) {
        (Ok(x), Ok(y)) => (x, y),
        (Err(e), _) | (_, Err(e)) => {
            eprintln!("{e}");
            return 2;
        }
    };

    println!("# diff 报告（纯机械事实，不定验收结论）");
    println!(
        "before: path={} side={} scenario={} frames={} pcm={} events={}",
        b_path,
        b.side,
        b.scenario,
        b.frames.len(),
        b.pcm.len(),
        b.events.len()
    );
    println!(
        "after:  path={} side={} scenario={} frames={} pcm={} events={}",
        a_path,
        a.side,
        a.scenario,
        a.frames.len(),
        a.pcm.len(),
        a.events.len()
    );

    // ── 帧维度 ──
    let fr = war3::harness::diff_frames(
        &b.frames,
        &a.frames,
        war3::harness::FrameDiffConfig {
            collapse_runs: frame_collapse,
        },
    );
    println!(
        "FRAMES pass={} counts_equal={} a_count={} b_count={} compared_pairs={} first_mismatch={:?} collapse={}",
        fr.pass, fr.counts_equal, fr.a_count, fr.b_count, fr.compared_pairs, fr.first_mismatch_index,
        frame_collapse
    );

    // ── 音频维度 ──
    let pr = war3::harness::diff_pcm(
        &b.pcm,
        &a.pcm,
        war3::harness::PcmDiffConfig {
            window_segments: pcm_window,
        },
    );
    println!(
        "PCM pass={} format_consistent={} a_count={} b_count={} aligned={} unmatched_a={} unmatched_b={} window={}",
        pr.pass,
        pr.format_consistent,
        pr.a_count,
        pr.b_count,
        pr.aligned_pairs.len(),
        pr.unmatched_a.len(),
        pr.unmatched_b.len(),
        pcm_window
    );

    // ── 事件维度 ──
    let er = war3::harness::diff_events(
        &b.events,
        &a.events,
        &b.frames,
        &a.frames,
        war3::harness::EventDiffConfig {
            max_frame_slip: event_slip,
        },
    );
    println!(
        "EVENTS pass={} sequence_equal={} a_count={} b_count={} first_seq_mismatch={:?} mapped={} unmapped={} max_slip={:?} slip_limit={}",
        er.pass,
        er.sequence_equal,
        er.a_count,
        er.b_count,
        er.first_sequence_mismatch,
        er.mapped_pairs,
        er.unmapped_pairs,
        er.max_mapped_slip,
        er.slip_within_limit
    );
    0
}

fn usage_err(msg: &str) -> i32 {
    eprintln!("用法错误：{msg}\n\n{USAGE}");
    2
}
