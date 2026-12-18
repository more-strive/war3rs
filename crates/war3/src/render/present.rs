//! present 空循环状态机（纯逻辑，winit/wgpu 类型无关）。
//!
//! 事件流对拍主面（ADR-0002 审定点②）：(事件, 状态) → 命令序列精确断言，
//! 由 `crates/war3/tests/render_e0131.rs` 覆盖。帧哈希在 S0 仅存在性/节奏位
//! （帧号单调推进）；逐位帧哈希自 S1 起（ADR-0002 ②），真机帧捕获归
//! E-0107 harness——本机不伪造帧内容。
//!
//! 原版对应面：帧呈现 = E-0012 `FUN_6f0f0cc0`（this+0x504 位 0x20 →
//! wglSwapLayerBuffers : glFinish 双分支）；S0 演示壳每帧
//! clear + present 一拍，语义映射逐字段对拍留待 S3 状态层。

use std::time::{Duration, Instant};

/// 按实际呈现帧采样，两个采样点至少相隔一秒。
#[derive(Default)]
pub struct PresentedFps {
    sample: Option<(Instant, u64)>,
    rate: Option<f64>,
}

impl PresentedFps {
    pub fn observe(&mut self, now: Instant, presented: u64) -> Option<f64> {
        let Some((started, initial_count)) = self.sample else {
            self.sample = Some((now, presented));
            return None;
        };
        let elapsed = now.duration_since(started);
        if elapsed < Duration::from_secs(1) {
            return None;
        }
        let rate = (presented - initial_count) as f64 / elapsed.as_secs_f64();
        self.sample = Some((now, presented));
        self.rate = Some(rate);
        self.rate
    }

    pub fn rate(&self) -> Option<f64> {
        self.rate
    }
}

/// 状态机输入事件（活壳从 winit/wgpu 观测映射，见 `shell`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoopEvent {
    /// 首次 resumed：窗口/surface 就绪，开泵。
    Started,
    /// 挂起后再次 resumed。
    Resumed,
    /// 窗口尺寸变化（winit `WindowEvent::Resized`；含最小化为 0 的情况）。
    Resized { width: u32, height: u32 },
    /// 重绘请求到达（winit `WindowEvent::RedrawRequested`）。
    RedrawReady,
    /// [`LoopCommand::PresentFrame`] 已执行完成（活壳回填）。
    FramePresented,
    /// 系统挂起（winit `suspended`）。
    Suspended,
    /// 用户请求关闭（winit `WindowEvent::CloseRequested`）。
    CloseRequested,
}

/// 状态机输出命令（活壳消费，映射到 winit/wgpu 调用）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoopCommand {
    /// `Window::request_redraw()`。
    RequestRedraw,
    /// 按新尺寸重配 surface（宽高钳位由 `derive_surface_config` 做）。
    ReconfigureSurface { width: u32, height: u32 },
    /// 呈现一帧（clear + present），携带本帧帧号（存在性/节奏记录位）。
    PresentFrame { frame_index: u64 },
    /// 优雅关闭（`EventLoop::exit()`）。
    Exit,
}

/// 状态机内部状态。`Exited` 为终态：其后一切事件不再产生命令。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LoopState {
    Idle,
    Running,
    Suspended,
    Exited,
}

/// present 空循环状态机。
#[derive(Debug)]
pub struct PresentLoop {
    state: LoopState,
    /// 最近已知 surface 尺寸（`None` = 尚未收到任何 Resized，不可呈现）。
    size: Option<(u32, u32)>,
    frame_index: u64,
}

impl Default for PresentLoop {
    fn default() -> Self {
        Self::new()
    }
}

impl PresentLoop {
    /// 初始：Idle、尺寸未知、帧号 0。
    pub fn new() -> Self {
        Self {
            state: LoopState::Idle,
            size: None,
            frame_index: 0,
        }
    }

    /// 已呈现帧数（S0 帧哈希存在性/节奏位：单调递增，不回退）。
    pub fn frame_index(&self) -> u64 {
        self.frame_index
    }

    /// 是否已进入终态（优雅关闭完成请求）。
    pub fn is_exited(&self) -> bool {
        self.state == LoopState::Exited
    }

    /// 单步转移：(事件, 状态) → 命令序列。序列内命令按序执行。
    pub fn on_event(&mut self, event: LoopEvent) -> Vec<LoopCommand> {
        // 终态吞噬一切事件（优雅关闭后不 resurrect）。
        if self.state == LoopState::Exited {
            return Vec::new();
        }
        match event {
            LoopEvent::Started => {
                if self.state == LoopState::Idle {
                    self.state = LoopState::Running;
                    vec![LoopCommand::RequestRedraw]
                } else {
                    Vec::new()
                }
            }
            LoopEvent::Resumed => {
                if self.state == LoopState::Suspended {
                    self.state = LoopState::Running;
                    vec![LoopCommand::RequestRedraw]
                } else {
                    Vec::new()
                }
            }
            LoopEvent::Resized { width, height } => {
                if self.state != LoopState::Running {
                    return Vec::new();
                }
                let size = (width, height);
                if self.size == Some(size) {
                    // 同尺寸事件：不重复重配、不空转重绘。
                    Vec::new()
                } else {
                    self.size = Some(size);
                    vec![
                        LoopCommand::ReconfigureSurface { width, height },
                        LoopCommand::RequestRedraw,
                    ]
                }
            }
            LoopEvent::RedrawReady => {
                // 尺寸未知（未收到首个 Resized）不可呈现：静默等待重配。
                match (self.state, self.size) {
                    (LoopState::Running, Some(_)) => {
                        vec![LoopCommand::PresentFrame {
                            frame_index: self.frame_index,
                        }]
                    }
                    _ => Vec::new(),
                }
            }
            LoopEvent::FramePresented => {
                if self.state != LoopState::Running {
                    return Vec::new();
                }
                self.frame_index += 1;
                vec![LoopCommand::RequestRedraw]
            }
            LoopEvent::Suspended => {
                if self.state == LoopState::Running {
                    self.state = LoopState::Suspended;
                }
                Vec::new()
            }
            LoopEvent::CloseRequested => {
                self.state = LoopState::Exited;
                vec![LoopCommand::Exit]
            }
        }
    }
}

#[cfg(test)]
mod fps_tests {
    use super::*;

    #[test]
    fn presented_fps_averages_only_new_frames_over_elapsed_time() {
        let mut fps = PresentedFps::default();
        let start = Instant::now();
        assert_eq!(fps.observe(start, 8), None);
        assert_eq!(fps.observe(start + Duration::from_millis(500), 38), None);
        assert_eq!(fps.observe(start + Duration::from_secs(1), 68), Some(60.0));
        assert_eq!(fps.observe(start + Duration::from_millis(1500), 90), None);
        assert_eq!(fps.rate(), Some(60.0));
        assert_eq!(fps.observe(start + Duration::from_secs(3), 158), Some(45.0));
    }
}
