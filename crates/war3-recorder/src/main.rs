//! war3-recorder——原版侧动态验证 recorder（E-0107 / ADR-0001 §决策 2）。
//!
//! Windows 专用工具（不入成品包，成品资产策略 A）。外部驱动口径：
//! SendInput/PostMessage 回放 + DXGI Desktop Duplication 帧哈希 +
//! WASAPI loopback PCM 段哈希 + 输入回执事件流，落盘同构事实流
//! `bundle.json`（schema 单一定义点 `war3::harness`）。
//!
//! 纪律：不做 DLL 注入；不代启/不 kill 任何游戏进程；帧与音频仅作哈希源，
//! 绝不参与任何视觉判断；产物只含哈希序列（原始媒体不入库，K1 裁决 4）。

mod assemble;
mod channel;
#[cfg(windows)]
mod envinfo;
#[cfg(windows)]
mod frames;
#[cfg(windows)]
mod input;
#[cfg(windows)]
mod pcm;
mod plan;
mod segmenter;
#[cfg(windows)]
mod session;
#[cfg(windows)]
mod window;

use channel::Injector;

use plan::build_plan;
#[cfg(windows)]
use session::FrameRhythm;

const USAGE: &str = "\
war3-recorder——原版侧动态验证 recorder（E-0107/ADR-0001）

用法：war3-recorder --scenario <path.json> [选项]

必选：
  --scenario <path>         场景 JSON（evidence/harness/scenarios/ 语料）

选项：
  --out <dir>               产物目录（默认 evidence/harness/captures/<scenario-id>，
                            相对当前工作目录=仓库根）
  --inject <mode>           输入回放通道：sendinput | postmessage（默认 sendinput）
  --tail-ms <n>             末事件后的收尾捕获窗毫秒（默认 3000）
  --pcm-segment-ms <n>      PCM 段切分粒度毫秒（默认 200）
  --full-frame              哈希整桌面帧（默认裁剪到 War3 窗口矩形）
  --window-offset <x,y>     启动捕获前将 War3 窗口移到指定屏幕坐标（如 -32000,-32000）
  --frame-mode <mode>       帧采集节奏（K2 标定期 §1 两案并行）：
                            arrival = 到达驱动（Desktop Duplication 交付驱动，
                                      缺省=既有行为；逐帧记录到达绝对时标）
                            fixed_tick = 固定节拍拉取（每拍采样桌面当前内容，
                                      静止时产出重复哈希样本；密度恒定）
  --frame-div <n>           fixed_tick 的刷新率整数分频（fps=刷新率/n，默认 2：
                            60Hz→30fps；n=4 → 15fps）
  --plan-only               只解析场景并打印回放计划，不启动捕获（无桌面可跑）
  -h | --help               本帮助

退出码：0 成功；2 用法/场景错误；3 窗口未找到；4 捕获失败；5 落盘失败
";

/// CLI 参数（解析后的形态）。
struct Args {
    scenario_path: String,
    out_dir: Option<String>,
    injector: Injector,
    tail_ms: u64,
    pcm_segment_ms: u32,
    full_frame: bool,
    window_offset: Option<(i32, i32)>,
    // 帧节奏仅在 Windows 捕获面存在（非 Windows --plan-only 路径不持有）。
    #[cfg(windows)]
    frame_rhythm: FrameRhythm,
    plan_only: bool,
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
    let plan = match build_plan(&scenario_text, args.tail_ms) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };

    if args.plan_only {
        print!("{}", plan::plan_text(&plan));
        return 0;
    }

    #[cfg(not(windows))]
    {
        let _ = &args;
        eprintln!(
            "recorder 捕获仅在 Windows 可用（ADR-0001：原版侧工具）；--plan-only 可无桌面运行"
        );
        return 4;
    }

    #[cfg(windows)]
    {
        let out_dir = match &args.out_dir {
            Some(d) => std::path::PathBuf::from(d),
            None => {
                std::path::PathBuf::from(format!("evidence/harness/captures/{}", plan.scenario.id))
            }
        };
        let cfg = session::SessionConfig {
            injector: args.injector,
            tail_ms: args.tail_ms,
            pcm_segment_ms: args.pcm_segment_ms,
            full_frame: args.full_frame,
            out_dir,
            window_offset: args.window_offset,
            frame_rhythm: args.frame_rhythm,
        };
        let rhythm_note = match cfg.frame_rhythm {
            FrameRhythm::Arrival => "arrival".to_string(),
            FrameRhythm::FixedTick { div } => format!("fixed_tick(div={div})"),
        };
        println!(
            "scenario={} inject={} tail_ms={} pcm_segment_ms={} full_frame={} frames={} out={}",
            plan.scenario.id,
            cfg.injector.as_str(),
            cfg.tail_ms,
            cfg.pcm_segment_ms,
            cfg.full_frame,
            rhythm_note,
            cfg.out_dir.display()
        );
        match session::run_session(&plan.scenario, &cfg) {
            Ok(o) => {
                println!(
                    "bundle: {}（frames={} pcm={} events={} pcm_format={}）",
                    o.bundle_path.display(),
                    o.frames,
                    o.pcm_segments,
                    o.events,
                    o.pcm_format
                );
                0
            }
            Err(e) if e.contains("未找到类名") => {
                eprintln!("窗口定位失败：{e}");
                3
            }
            Err(e) => {
                eprintln!("捕获失败：{e}");
                4
            }
        }
    }
}

fn parse_args(argv: &[String]) -> Result<Args, String> {
    let mut scenario_path = None;
    let mut out_dir = None;
    let mut injector = Injector::SendInput;
    let mut tail_ms = 3000u64;
    let mut pcm_segment_ms = 200u32;
    let mut full_frame = false;
    let mut window_offset = None;
    #[cfg(windows)]
    let mut frame_rhythm = FrameRhythm::Arrival;
    #[cfg(windows)]
    let mut frame_div = 2u32;
    let mut plan_only = false;

    let mut i = 0;
    while i < argv.len() {
        let a = &argv[i];
        let mut value = || -> Result<String, String> {
            i += 1;
            argv.get(i).cloned().ok_or_else(|| format!("{a} 缺少取值"))
        };
        match a.as_str() {
            "--scenario" => scenario_path = Some(value()?),
            "--out" => out_dir = Some(value()?),
            "--inject" => {
                let v = value()?;
                injector =
                    Injector::parse(&v).ok_or_else(|| format!("--inject 取值未知：{v:?}"))?;
            }
            "--tail-ms" => tail_ms = value()?.parse().map_err(|_| "--tail-ms 需要整数")?,
            "--pcm-segment-ms" => {
                pcm_segment_ms = value()?.parse().map_err(|_| "--pcm-segment-ms 需要整数")?
            }
            "--full-frame" => full_frame = true,
            // 帧节奏两参仅 Windows 捕获面（非 Windows 归「未知参数」面）。
            #[cfg(windows)]
            "--frame-mode" => {
                let v = value()?;
                frame_rhythm = match v.as_str() {
                    "arrival" => FrameRhythm::Arrival,
                    "fixed_tick" => FrameRhythm::FixedTick { div: frame_div },
                    other => {
                        return Err(format!(
                            "--frame-mode 取值未知：{other:?}（arrival|fixed_tick）"
                        ))
                    }
                };
            }
            #[cfg(windows)]
            "--frame-div" => {
                frame_div = value()?.parse().map_err(|_| "--frame-div 需要正整数")?;
                if frame_div == 0 {
                    return Err("--frame-div 必须 ≥1".into());
                }
                // 已解析过 --frame-mode fixed_tick 的场合同步 div（含前置与后置两种顺序）。
                if let FrameRhythm::FixedTick { div } = &mut frame_rhythm {
                    *div = frame_div;
                }
            }
            "--window-offset" => {
                let v = value()?;
                let mut it = v.split(',');
                let x = it
                    .next()
                    .ok_or("--window-offset 需要 x,y")?
                    .parse()
                    .map_err(|_| "--window-offset 的 x 需要整数")?;
                let y = it
                    .next()
                    .ok_or("--window-offset 需要 x,y")?
                    .parse()
                    .map_err(|_| "--window-offset 的 y 需要整数")?;
                if it.next().is_some() {
                    return Err("--window-offset 需要 x,y".into());
                }
                window_offset = Some((x, y));
            }
            "--plan-only" => plan_only = true,
            other => return Err(format!("未知参数：{other:?}")),
        }
        i += 1;
    }
    Ok(Args {
        scenario_path: scenario_path.ok_or("缺少 --scenario")?,
        out_dir,
        injector,
        tail_ms,
        pcm_segment_ms,
        full_frame,
        window_offset,
        #[cfg(windows)]
        frame_rhythm,
        plan_only,
    })
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    fn argv(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn frame_mode_default_is_arrival() {
        let a = parse_args(&argv(&["--scenario", "s.json"])).unwrap();
        assert_eq!(a.frame_rhythm, FrameRhythm::Arrival);
    }

    #[test]
    fn frame_mode_fixed_tick_with_div_order_insensitive() {
        // div 后置。
        let a = parse_args(&argv(&[
            "--scenario",
            "s.json",
            "--frame-mode",
            "fixed_tick",
            "--frame-div",
            "4",
        ]))
        .unwrap();
        assert_eq!(a.frame_rhythm, FrameRhythm::FixedTick { div: 4 });
        // div 前置（--frame-mode 已声明时同步）。
        let b = parse_args(&argv(&[
            "--scenario",
            "s.json",
            "--frame-div",
            "4",
            "--frame-mode",
            "fixed_tick",
        ]))
        .unwrap();
        assert_eq!(b.frame_rhythm, FrameRhythm::FixedTick { div: 4 });
    }

    #[test]
    fn frame_mode_rejects_unknown_and_zero_div() {
        assert!(parse_args(&argv(&["--scenario", "s", "--frame-mode", "turbo"])).is_err());
        assert!(parse_args(&argv(&["--scenario", "s", "--frame-div", "0"])).is_err());
    }
}
