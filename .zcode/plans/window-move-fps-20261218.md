# WINDOW-MOVE-FPS 任务记录（2026-12-18）

## 目标
用户报「当窗口在移动的时候 fps 还是会降低」：定位掉帧场景并在不启动窗口的前提下修复。

## 归因（受控 profiling，提交 `e0dd3fbc` 的 profiling 构建）
- 游戏内镜头平移（边缘滚动／中键拖拽）无可测额外开销：真实窗口（类名 `Window Class`，客户区 800×600）＋真实中键 `mouse_event`，活动相位 `CAMERA-GAME` 95–138 行；静态／活动交替相位无系统性差值；纯静态八相位也出现 35.6→28.4→47.4 fps 漂移（外部负载）。
- OS 标题栏拖动会掉帧：一次完整拖动相位 23.3 fps（n=63，帧间隔中位 46 ms、p90 50 ms、max 61 ms），前后静态 53.7 / 51.8 fps（中位 18 ms）；前约 5 帧仍 20–21 ms，之后全程稳定约 46 ms。
- 机制（winit 0.30.13）：`WM_NCLBUTTONDOWN` 触发原生模态移动环（`WM_ENTERSIZEMOVE`）期间 `WM_PAINT` 投递被系统合并／节流，而每次移动的 `WM_WINDOWPOSCHANGED` 同步到达并映射为 `WindowEvent::Moved`。
- 取证边界：本机共享负载下单次观测；仅第一个拖动相位有效（脚本后续坐标失效）；未拆清节拍下降来自 `WM_PAINT` 节流还是模态环内呈现阻塞；无视觉判读、无原版 `War3.exe` 启动。

## 修改
- `crates/war3/src/bin/game_client/windowed.rs`：新增 `FrameGate` 重入闸；`ClientApp::frame` 经闸包装，原帧体移至 `frame_once`；`WindowEvent::Moved(_)` 直接调用 `frame` 在同步回调内补一帧，绕开被节流的 `WM_PAINT` 排队。帧内仍 `request_redraw` 续链；未改相机输入、绘制序、present 模式或窗口样式，无 Win32 子类化。
- 新增单测 `windowed::tests::frame_gate_rejects_reentrant_frame_and_reopens`。
- `docs/INGAME_FPS_ANALYSIS.md`：新增「窗口移动时的帧率下降（2026-12-18 续查）」节（区分镜头平移与窗口拖动、实测数据、机制、修复与验证边界）。

## 验证
- `cargo check -p war3 --bin game_client --features "render,fontraster,win32"` 通过。
- `cargo test -p war3 --bin game_client --features "render,fontraster,win32" frame_gate` 1/1 通过。
- 按用户令（「不要启动窗口了」）未再启动任何窗口做修复后在窗复测；全量未跑（多窗口令）。

## 沿留
- 修复后拖动相位在窗复测（需允许启动窗口）；若 `Moved` 补帧仍不足，再评估模态环内的呈现阻塞或定时器方案。
