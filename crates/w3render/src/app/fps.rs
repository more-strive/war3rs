//! 标题栏 FPS 计（客户端调试面）：渲染卡顿排查的第一手读数。
//!
//! 落点选择：写进窗口标题栏而非屏内 HUD——HUD 布局归 S6 UI 面，
//! 调试读数不该占玩家可视区；标题栏零布局成本、截屏时还能随图留档。
//!
//! 确定性口径（§5.5）：墙钟只进报告不进模拟。这里取 Bevy `Time` 的
//! 渲染帧间隔，只写窗口标题这个观测面，不回写任何模拟判定——与
//! auto_shot/elapsed 等既有客户端墙钟用法同类。

use bevy::prelude::*;
use bevy::window::PrimaryWindow;

/// 刷新间隔（秒）：太短标题栏数字跳太快读不清，太长又错过掉帧尖峰。
const REFRESH_SECS: f32 = 0.5;

/// 标题栏 FPS 状态：`base_title` 存 `WatchConfig` 原始标题，每次刷新
/// 用它重拼——直接在旧标题上追加会把上一轮读数越叠越长。
#[derive(Resource)]
pub(crate) struct FpsTitle {
    base_title: String,
    /// 距上次刷新累计的帧数与秒数
    frames: u32,
    seconds: f32,
}

impl FpsTitle {
    pub(crate) fn new(base_title: String) -> Self {
        Self {
            base_title,
            frames: 0,
            seconds: 0.0,
        }
    }
}

/// 累计帧数 → (fps, 每帧毫秒)。独立成纯函数便于单测；零保护只是
/// 防御（调用点保证间隔 ≥ REFRESH_SECS 且至少过 1 帧）。
fn frame_stats(frames: u32, seconds: f32) -> (f32, f32) {
    if frames == 0 || seconds <= 0.0 {
        return (0.0, 0.0);
    }
    let fps = frames as f32 / seconds;
    (fps, 1000.0 / fps)
}

/// 每 0.5s 把 `{原标题} — {fps} fps ({ms} ms)` 写进主窗口标题。
pub(crate) fn refresh_fps_title(
    time: Res<Time>,
    mut meter: ResMut<FpsTitle>,
    mut window: Query<&mut Window, With<PrimaryWindow>>,
) {
    meter.frames += 1;
    meter.seconds += time.delta_secs();
    if meter.seconds < REFRESH_SECS {
        return;
    }
    let (fps, ms) = frame_stats(meter.frames, meter.seconds);
    meter.frames = 0;
    meter.seconds = 0.0;
    if let Ok(mut w) = window.single_mut() {
        w.title = format!("{} — {:>5.1} fps ({:4.1} ms)", meter.base_title, fps, ms);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steady_60fps() {
        // 30 帧 / 0.5s = 60 fps，每帧 1000/60 ≈ 16.7ms
        let (fps, ms) = frame_stats(30, 0.5);
        assert!((fps - 60.0).abs() < 0.01);
        assert!((ms - 16.67).abs() < 0.01);
    }

    #[test]
    fn degenerate_inputs_guard_zero_div() {
        assert_eq!(frame_stats(0, 0.5), (0.0, 0.0));
        assert_eq!(frame_stats(30, 0.0), (0.0, 0.0));
    }
}
