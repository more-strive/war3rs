//! 捕获会话编排：QPC 时钟 + 三线程（输入回放/帧捕获/PCM 捕获）+ 事实流装配。
//!
//! 时钟纪律：单一起点 QPC 原点，三线程共用同一 `Clock` 读数——帧/事件
//! `t_us` 同钟域可比（schema 约定）；PCM 段钟域独立（样本钟）。
//! 等时策略：>15ms 用 Sleep(1) 降载，尾程忙等 QPC（避免 Windows 计时器
//! 默认 15.6ms 粒度把回放时刻抖到数十毫秒外）。

#![cfg(windows)]

use std::thread::JoinHandle;

use windows::Win32::Foundation::HWND;
use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
use windows::Win32::System::Threading::Sleep;

use war3::harness::{EventPayload, KeyPhase, Scenario};

use crate::assemble::{assemble_bundle, write_bundle, CaptureMeta, RawEvent, RawFrame};
use crate::frames::FrameCapturer;
use crate::input::{inject_key, inject_mouse, Injector};
use crate::pcm;
use crate::window::window_rect;

/// `HWND` 跨线程信封（HWND 本体是裸指针，windows 0.59 不给 Send/Sync；
/// 本工具窗口句柄在会话生命周期内恒定且仅作 PostMessage 目标，跨线程
/// 传递是安全的——输入线程是唯一消费者）。
pub struct SendHwnd(HWND);

unsafe impl Send for SendHwnd {}
unsafe impl Sync for SendHwnd {}

impl SendHwnd {
    pub fn get(&self) -> HWND {
        self.0
    }
}

/// 会话单调时钟（QPC 单一原点，微秒读数；原点附绝对时刻=加法扩展的
/// 相对↔绝对线性映射地基，K2 标定期 §1）。
pub struct Clock {
    freq: i64,
    origin: i64,
    /// 原点绝对时刻（UNIX epoch 微秒；QPC 读数与系统精确时钟相继读取，
    /// 偏差=两次系统调用的间隙，线性映射规则在 bundle.meta 中透明可复算）。
    origin_epoch_us: u64,
}

impl Clock {
    pub fn start() -> Result<Clock, String> {
        let mut freq = 0i64;
        let mut now = 0i64;
        unsafe { QueryPerformanceFrequency(&mut freq) }
            .map_err(|e| format!("QueryPerformanceFrequency 失败：{e}"))?;
        unsafe { QueryPerformanceCounter(&mut now) }
            .map_err(|e| format!("QueryPerformanceCounter 失败：{e}"))?;
        if freq <= 0 {
            return Err("QPC 频率异常".into());
        }
        let origin_epoch_us =
            crate::envinfo::now_epoch_us().map_err(|e| format!("会话原点绝对时刻读取失败：{e}"))?;
        Ok(Clock {
            freq,
            origin: now,
            origin_epoch_us,
        })
    }

    /// 会话相对微秒（单调）。
    pub fn now_us(&self) -> u64 {
        let mut now = 0i64;
        // QPC 失败按 0 处理会破坏单调性——直接 panic（会话时钟是全部 t_us 的地基）。
        unsafe { QueryPerformanceCounter(&mut now) }.expect("QueryPerformanceCounter 失败");
        let delta = now - self.origin;
        ((delta as u128) * 1_000_000u128 / (self.freq as u128)) as u64
    }

    /// QPC 原点原始计数（meta 溯源 + WASAPI qpcPosition 锚换算用）。
    pub fn origin_qpc(&self) -> i64 {
        self.origin
    }

    /// QPC 原点绝对时刻（UNIX epoch 微秒）。
    pub fn epoch_origin_us(&self) -> u64 {
        self.origin_epoch_us
    }

    /// 会话相对微秒 → 绝对时刻（UNIX epoch 微秒；线性映射）。
    pub fn epoch_us_at(&self, session_us: u64) -> u64 {
        self.origin_epoch_us.saturating_add(session_us)
    }

    /// QPC 原始计数 → 会话相对微秒。计数早于原点=不成立的时间，返回
    /// None（留空不猜，不产负值）。
    pub fn qpc_to_session_us(&self, qpc: i64) -> Option<u64> {
        if qpc < self.origin {
            return None;
        }
        let delta = (qpc - self.origin) as u128;
        Some((delta * 1_000_000u128 / self.freq as u128) as u64)
    }

    /// 等到目标时刻（会话微秒）。>15ms 段用 Sleep(1)，尾程忙等 QPC。
    pub fn wait_until(&self, target_us: u64) {
        loop {
            let now = self.now_us();
            if now >= target_us {
                return;
            }
            let remain = target_us - now;
            if remain > 15_000 {
                unsafe { Sleep(1) };
            }
            // 尾程（≤15ms）忙等自旋。
        }
    }
}

/// 帧采集节奏模式（K2 标定期 §1 采样节奏钳制：两案并行，缺省=B 案=既有行为）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameRhythm {
    /// B 案：到达驱动（Desktop Duplication 交付驱动），每帧记录到达绝对时标。
    Arrival,
    /// A 案：固定节拍拉取，节拍 = 主显示刷新率 / `div`（整数分频档，如
    /// 60Hz→div2=30fps / div4=15fps）。
    FixedTick { div: u32 },
}

impl FrameRhythm {
    pub fn mode_name(&self) -> &'static str {
        match self {
            FrameRhythm::Arrival => "arrival",
            FrameRhythm::FixedTick { .. } => "fixed_tick",
        }
    }
}

/// 会话参数。
pub struct SessionConfig {
    pub injector: Injector,
    pub tail_ms: u64,
    pub pcm_segment_ms: u32,
    pub full_frame: bool,
    pub out_dir: std::path::PathBuf,
    pub window_offset: Option<(i32, i32)>,
    /// 帧采集节奏（缺省 Arrival=既有行为；见 FrameRhythm）。
    pub frame_rhythm: FrameRhythm,
}

/// 会话结果。
pub struct SessionOutcome {
    pub bundle_path: std::path::PathBuf,
    pub frames: usize,
    pub pcm_segments: usize,
    pub events: usize,
    pub pcm_format: String,
}

/// 执行一次捕获会话：定位窗口 → 时钟起点 → 三线程 → 装配落盘。
///
/// 注意：本函数**不代启游戏进程、不 kill 任何进程**（外部驱动口径；
/// 只定位已运行的 E-0078 契约窗口）。
pub fn run_session(scenario: &Scenario, cfg: &SessionConfig) -> Result<SessionOutcome, String> {
    let hwnd: HWND = crate::window::find_war3_window()?;
    if let Some((x, y)) = cfg.window_offset {
        crate::window::move_window(hwnd, x, y)?;
    }
    let rect = window_rect(hwnd)?;
    let send_hwnd = SendHwnd(hwnd);

    let clock = Clock::start()?;

    // 环境清单（K2 §1）：会话起点机械采集；子项失败各自留空，不中止会话。
    let environment = crate::envinfo::gather();

    // A 案节拍源解析（刷新率取不到=显式失败，不猜）。
    let tick = match cfg.frame_rhythm {
        FrameRhythm::Arrival => None,
        FrameRhythm::FixedTick { div } => {
            let hz = crate::envinfo::primary_refresh_hz()?;
            if hz == 0 {
                return Err("主显示刷新率报 0（虚拟屏？），固定节拍模式拒绝以无效节拍运行".into());
            }
            let period_us = (div as u64) * 1_000_000 / hz;
            if period_us == 0 {
                return Err(format!(
                    "节拍周期为 0（刷新率 {hz}Hz / div {div}），拒绝无效节拍"
                ));
            }
            Some((div, hz, period_us))
        }
    };

    let timeline: Vec<(u64, EventPayload)> = crate::plan::plan_timeline(scenario);
    let deadline = session_timeline_end_us(&timeline) + cfg.tail_ms * 1000;

    let crop = if cfg.full_frame {
        None
    } else {
        Some(crate::frames::crop_from_window_rect(rect))
    };

    let clock = std::sync::Arc::new(clock);
    let clock_in = clock.clone();
    let clock_fr = clock.clone();
    let clock_pc = clock.clone();

    // 输入回放线程：按时序注入并记录回执（回执时刻 = 注入后读数）。
    let injector = cfg.injector;
    let input_handle: JoinHandle<Result<Vec<RawEvent>, String>> = {
        let timeline = timeline.clone();
        std::thread::Builder::new()
            .name("input-replay".into())
            .spawn(move || {
                let hwnd = send_hwnd.get();
                let mut out = Vec::with_capacity(timeline.len());
                for (t_ms, payload) in timeline {
                    clock_in.wait_until(t_ms * 1000);
                    match payload {
                        EventPayload::KeyDown { vk } => {
                            inject_key(injector, Some(hwnd), vk, KeyPhase::Down)?
                        }
                        EventPayload::KeyUp { vk } => {
                            inject_key(injector, Some(hwnd), vk, KeyPhase::Up)?
                        }
                        EventPayload::Mouse {
                            button,
                            x,
                            y,
                            phase,
                        } => inject_mouse(injector, Some(hwnd), button, x, y, phase)?,
                        other => {
                            return Err(format!("recorder 不产出该事件种类：{other:?}"));
                        }
                    }
                    out.push(RawEvent {
                        t_us: clock_in.now_us(),
                        payload,
                    });
                }
                Ok(out)
            })
            .map_err(|e| format!("输入线程启动失败：{e}"))?
    };

    // 帧捕获线程（节奏模式分派：arrival=既有行为；fixed_tick=A 案）。
    let rhythm = cfg.frame_rhythm;
    let frame_handle: JoinHandle<Result<Vec<RawFrame>, String>> = {
        std::thread::Builder::new()
            .name("frame-capture".into())
            .spawn(move || {
                let mut capturer = FrameCapturer::new()?;
                match rhythm {
                    FrameRhythm::Arrival => capturer.run_until(&clock_fr, deadline, crop),
                    FrameRhythm::FixedTick { .. } => {
                        let (_, _, period_us) = tick.expect("fixed_tick 模式节拍必已解析");
                        capturer.run_until_fixed_tick(&clock_fr, deadline, crop, period_us)
                    }
                }
            })
            .map_err(|e| format!("帧线程启动失败：{e}"))?
    };

    // PCM 捕获线程。
    let seg_ms = cfg.pcm_segment_ms;
    let pcm_handle: JoinHandle<Result<pcm::PcmOutcome, String>> = {
        std::thread::Builder::new()
            .name("pcm-capture".into())
            .spawn(move || pcm::run_until(&clock_pc, deadline, seg_ms))
            .map_err(|e| format!("PCM 线程启动失败：{e}"))?
    };

    // 收拢三线程（任一线程错误都会中止装配）。
    let frames = frame_handle
        .join()
        .map_err(|_| "帧线程 panic".to_string())??;
    let pcm_out = pcm_handle
        .join()
        .map_err(|_| "PCM 线程 panic".to_string())??;
    let events = input_handle
        .join()
        .map_err(|_| "输入线程 panic".to_string())??;

    let meta = CaptureMeta {
        inject: injector.as_str().to_string(),
        full_frame: cfg.full_frame,
        window_class: crate::window::CLASS_MAIN.to_string(),
        window_found: true,
        window_rect: Some(rect),
        pcm_segment_ms: cfg.pcm_segment_ms,
        pcm_format: pcm_out.format.clone(),
        tail_ms: cfg.tail_ms,
        capture_end_ms: deadline / 1000,
        frame_mode: rhythm.mode_name().to_string(),
        frame_tick_div: tick.map(|(div, _, _)| div),
        frame_tick_refresh_hz: tick.map(|(_, hz, _)| hz),
        frame_tick_period_us: tick.map(|(_, _, p)| p),
        clock_origin_epoch_us: clock.epoch_origin_us(),
        clock_origin_qpc: clock.origin_qpc(),
        qpc_freq: clock.freq as u64,
    };
    let bundle = assemble_bundle(
        &scenario.id,
        "original",
        &meta,
        Some(environment),
        frames,
        pcm_out.segments,
        events,
    );
    let frames_n = bundle.frames.len();
    let pcm_n = bundle.pcm.len();
    let events_n = bundle.events.len();
    let path = write_bundle(&cfg.out_dir, &bundle)?;
    Ok(SessionOutcome {
        bundle_path: path,
        frames: frames_n,
        pcm_segments: pcm_n,
        events: events_n,
        pcm_format: pcm_out.format,
    })
}

/// 展开时间线终点微秒。
fn session_timeline_end_us(timeline: &[(u64, EventPayload)]) -> u64 {
    timeline.last().map(|(t_ms, _)| t_ms * 1000).unwrap_or(0)
}
