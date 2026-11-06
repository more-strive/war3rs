//! 出声面（轨道⑨ A2，`audio` 特性）：解码后的样本经 rodio 送系统混音器。
//!
//! 声音是纯客户端表现（AUDIO.md §1：不进模拟核心，本地出声零回流）。
//! rodio 的 `Sink` **不代做重采样**（其 `SampleRateConverter` 只挂在
//! decoder 路径上）——播放前用 [`Pcm::resample_linear`] 对齐设备目标率，
//! 否则 22 050 Hz 的语音在 48 000 Hz 设备上会被加速 2.17 倍。
//!
//! 无音频设备/驱动 = 静默降级（[`Speaker::open`] 回 `None`），窗口照常
//! 运行——headless 与无声卡环境不受任何影响。真资产（MPQ 里的单位语音）
//! 播放归 A3 的探针接线；本层只提供「样本 → 混音器」管线与启动冒烟。

use w3audio::pcm::Pcm;

/// 一个可复用的播放端：持有输出流（drop 即断声）与播放队列。
///
/// 存活约定：播完一段声音前别 drop 它（`Sink` 语义 = 排队顺序播放，
/// 调用方把它挂在窗口/会话生命周期上即可）。
pub struct Speaker {
    /// rodio 输出流必须存活整段播放，先声明先保命
    _stream: rodio::OutputStream,
    sink: rodio::Sink,
    target_rate: u32,
}

impl Speaker {
    /// 打开默认输出设备。无设备/初始化失败回 `None`（静默降级，不阻断）。
    pub fn open() -> Option<Speaker> {
        let (_stream, handle) = rodio::OutputStream::try_default().ok()?;
        let sink = rodio::Sink::try_new(&handle).ok()?;
        let target_rate = default_output_rate();
        Some(Speaker {
            _stream,
            sink,
            target_rate,
        })
    }

    /// 设备目标采样率（播放前对齐用；拿不到按 48 000 兜底）
    pub fn target_rate(&self) -> u32 {
        self.target_rate
    }

    /// 播放宿主解好的样本（w3render `SoundData` 的字段直传——类型不进门：
    /// 本模块不依赖 w3render 的 `SoundData`，分层与 IconProbe 同款；pan
    /// 增益公式复用 `w3render::sound::pan_gains` 保持单一事实源）。
    /// 音量缩放与声道偏置一遍算完再走 [`Speaker::play`] 的重采样管线。
    pub fn play_spatial(&self, samples: &[i16], rate: u32, channels: u16, volume: f32, pan: f32) {
        let mixed = mix_samples(samples, channels, volume, pan);
        self.play(&Pcm {
            sample_rate: rate,
            channels: if channels == 1 { 2 } else { channels },
            samples: mixed,
        });
    }

    /// 播放一段样本（自动重采样到设备率；排队语义，不阻塞）。
    pub fn play(&self, pcm: &Pcm) {
        let at_target = if pcm.sample_rate == self.target_rate {
            pcm.clone()
        } else {
            pcm.resample_linear(self.target_rate)
        };
        self.sink.append(rodio::buffer::SamplesBuffer::new(
            at_target.channels,
            at_target.sample_rate,
            at_target.samples,
        ));
    }

    /// 启动提示音（A2 出声冒烟）：三角波两音上行 660→880 Hz。
    ///
    /// 返回 `None` = 无输出设备（调用方静默降级）。合成是纯算术三角波
    /// （clippy 禁超越函数，f32::sin 不可用——音色朴素但链路为真）。
    pub fn startup_chime() -> Option<Speaker> {
        let speaker = Speaker::open()?;
        let rate = speaker.target_rate;
        let mut samples = triangle_tone(660.0, 120, rate);
        samples.extend(triangle_tone(880.0, 120, rate));
        speaker.play(&Pcm {
            sample_rate: rate,
            channels: 1,
            samples,
        });
        Some(speaker)
    }
}

/// 音量 + 声道偏置一遍混合（A5 空间出声；音量缩放并入同遍——
/// 原 scale_samples 的 round+clamp 口径进了 `gain` 闭包）：
///
/// - mono：展开成双声道（左右各自乘 `pan_gains` 增益，和恒一不减半）
/// - stereo：**只走音量不偏置**（v1 记档余量）——事件声语料全 mono
///   （单位语音/战斗音效），立体声素材（音乐/环境）不做事件声；且
///   mono 款恒和增益用在 stereo 上会把居中播放整体减半（表观音量
///   漂移），恒一增益又会在极侧放大 2 倍——无超越函数下没有两全的
///   恒功率插值，宁可不做
/// - 其余声道形（>2，语料未见过）：同 stereo 只走音量——诚实降级
///
/// mono 展开在重采样**之前**做（进 [`Speaker::play`] 前），让线性插值
/// 在最终声道形上工作——展开后再重采样与重采样后再展开对线性插值
/// 逐位等价，选前者只因声道形一次定形。
fn mix_samples(samples: &[i16], channels: u16, volume: f32, pan: f32) -> Vec<i16> {
    let gain = |s: i16, g: f32| -> i16 {
        (s as f32 * volume * g)
            .round()
            .clamp(i16::MIN as f32, i16::MAX as f32) as i16
    };
    match channels {
        1 => {
            let (gl, gr) = w3render::sound::pan_gains(pan);
            let mut out = Vec::with_capacity(samples.len() * 2);
            for &s in samples {
                out.push(gain(s, gl));
                out.push(gain(s, gr));
            }
            out
        }
        _ => samples.iter().map(|&s| gain(s, 1.0)).collect(),
    }
}

/// 默认输出设备的目标采样率（与 rodio `try_default` 的选流逻辑同源：
/// 设备默认配置）。拿不到（无设备）按 48 000 兜底——此时反正播不出声。
fn default_output_rate() -> u32 {
    use rodio::cpal::traits::{DeviceTrait, HostTrait};
    rodio::cpal::default_host()
        .default_output_device()
        .and_then(|d| d.default_output_config().ok())
        .map(|c| c.sample_rate().0)
        .unwrap_or(48_000)
}

/// 三角波单音（纯算术，无 sin）：头尾 10 ms 线性淡入淡出防爆音。
fn triangle_tone(freq_hz: f64, dur_ms: u32, rate: u32) -> Vec<i16> {
    const AMP: f64 = 9000.0;
    let n = (rate as u64 * dur_ms as u64 / 1000) as usize;
    let fade = (rate / 100) as usize; // 10 ms
    let mut out = Vec::with_capacity(n);
    let mut phase = 0.0f64;
    for i in 0..n {
        phase += freq_hz / rate as f64;
        phase -= phase.floor();
        // 三角波：[0,1) → [-1,1] 的折线（峰在 0.5）
        let tri = 1.0 - 4.0 * (phase - 0.5).abs();
        let env = (i.min(n - 1 - i).min(fade) as f64 / fade as f64).min(1.0);
        out.push((tri * env * AMP).round() as i16);
    }
    out
}

#[cfg(all(test, feature = "audio"))]
mod tests {
    use super::*;

    #[test]
    fn chime_samples_bounded_and_audible() {
        let rate = 48_000;
        let mut samples = triangle_tone(660.0, 120, rate);
        samples.extend(triangle_tone(880.0, 120, rate));
        assert_eq!(samples.len(), 2 * (48_000 * 120 / 1000));
        // 有界（淡入淡出下峰值 < 满幅）且非静音
        let peak = samples.iter().map(|s| s.unsigned_abs()).max().unwrap();
        assert!(peak > 4000 && peak <= 9000, "峰值 {peak}");
        // 头尾淡入淡出：首样本近零
        assert!(samples[0].unsigned_abs() < 200, "首样本 {}", samples[0]);
    }

    #[test]
    fn speaker_opens_or_skips_gracefully() {
        // 真设备冒烟：本机有声卡则真出声 150ms；无设备走 None 分支不炸
        match Speaker::open() {
            Some(s) => {
                let rate = s.target_rate;
                let tone = triangle_tone(440.0, 100, rate);
                s.play(&Pcm {
                    sample_rate: rate,
                    channels: 1,
                    samples: tone,
                });
                std::thread::sleep(std::time::Duration::from_millis(150));
            }
            None => eprintln!("跳过：无音频输出设备（静默降级路径验证为 None）"),
        }
    }

    #[test]
    fn play_resamples_to_device_rate() {
        // 8 000 Hz 输入在 48 000 Hz 设备上应按 6 倍插值后再进混音器——
        // 这里只验证重采样调用的正确性（Speaker::play 内部），用管道外断言：
        let pcm = Pcm {
            sample_rate: 8000,
            channels: 1,
            samples: vec![0, 3000],
        };
        let up = pcm.resample_linear(48_000);
        assert_eq!(up.sample_rate, 48_000);
        assert_eq!(up.samples.len(), 12);
    }

    // ---- A5 空间出声 ----

    #[test]
    fn mono_expands_to_stereo_with_pan_gains() {
        // mono [1000] 全左：左声道全量、右声道零
        let l = mix_samples(&[1000], 1, 1.0, -1.0);
        assert_eq!(l, vec![1000, 0], "全左");
        // 居中：各半
        let c = mix_samples(&[1000], 1, 1.0, 0.0);
        assert_eq!(c, vec![500, 500], "居中各半");
        // 右偏 +0.5：左 0.25、右 0.75
        let r = mix_samples(&[1000], 1, 1.0, 0.5);
        assert_eq!(r, vec![250, 750], "右偏");
        // 音量与偏置一遍复合：0.5 音量居中
        let q = mix_samples(&[1000], 1, 0.5, 0.0);
        assert_eq!(q, vec![250, 250]);
    }

    #[test]
    fn stereo_and_wider_skip_pan_volume_only() {
        // stereo 居中：原样（音量 1 不减半——pan 偏置只对 mono 定义）
        let mid = mix_samples(&[1200, 400, -800, 200], 2, 1.0, 0.0);
        assert_eq!(mid, vec![1200, 400, -800, 200]);
        // stereo 极左也不偏置（v1 记档余量——语料事件声全 mono）
        let l = mix_samples(&[1200, 400], 2, 1.0, -1.0);
        assert_eq!(l, vec![1200, 400]);
        // 音量照缩放
        let q = mix_samples(&[1200, 400], 2, 0.5, 0.0);
        assert_eq!(q, vec![600, 200]);
        // >2 声道同 stereo：只音量
        let m = mix_samples(&[1000, 1000, 1000], 3, 1.0, 0.0);
        assert_eq!(m, vec![1000, 1000, 1000]);
    }
}

/// 一笔待播的活儿（宿主探针解好的成品样本 + 空间属性）。`pan` 是
/// -1..=1 声道偏置（A5，w3render 侧算好带下来；0 = 居中）。
pub struct PlayJob {
    pub samples: Vec<i16>,
    pub rate: u32,
    pub channels: u16,
    pub volume: f32,
    pub pan: f32,
}

/// 声音工作线程：Speaker 住在专用线程（rodio 输出流 `!Send`，进不了
/// bevy 资源），宿主的 `SoundSink` 经通道把活儿递过来。
///
/// 返回发送端（包在 `Mutex` 里即 `Send + Sync`，可进闭包）；无音频设备
/// 时线程自退、发送端发空——事件声是增益不是门槛，静默降级。
/// 开机提示音（A2 冒烟）随线程启动播一声，链路活性自证。
pub fn spawn_sound_worker() -> Option<std::sync::Mutex<std::sync::mpsc::Sender<PlayJob>>> {
    let (tx, rx) = std::sync::mpsc::channel::<PlayJob>();
    std::thread::spawn(move || {
        let Some(speaker) = Speaker::startup_chime() else {
            return; // 无设备：recv 循环都不进，发送端 send 即 Err（调用方忽略）
        };
        while let Ok(job) = rx.recv() {
            speaker.play_spatial(&job.samples, job.rate, job.channels, job.volume, job.pan);
        }
    });
    Some(std::sync::Mutex::new(tx))
}
