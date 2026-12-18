# CAM-MOUSE-PAN-W 任务记录（battle 台账 R522，2026-12-18）

## 目标

用户复报「进入游戏后还是没办法移动窗口」。核对 `.zcode/plans/dota-tavern-w-20261217.md` 与 `docs/DOTA_STATUS.md` §6：方向键滚屏已由 R455（CAM-KEYSCROLL-W）接线并含在用户所测 dist 源提交 `1c6c8660` 中；尚未接线的镜头移动输入为**鼠标边缘滚动**与**中键拖拽**。本刀补齐这两路产品接线。零 REA job 零 War3.exe 启动/attach 零运行期探针零视觉判读。

## 对账与取号

- 开工 HEAD=66f4d155（CMDBAR-GATE-EV）；battle 台账真身末节现读 R520＝初取 **R521**；落库前查 HEAD 前移 eef65c9c（CMDBAR-CORE-W 先落库占用 R521）＝按「先落库保号、后到让号」改号 **R522**。
- 他窗 start-game 已落库（823b5dd9 / 66f4d155 之间），其工作树遗留已随提交清空；本刀共享件 `windowed.rs` 的盘面差异经 `git diff` 核对仅含本刀增量。他窗 CMDBAR-CORE-W 于本刀落库前提交 eef65c9c（R521 发射核接线）先落库；按「先落库保号、后到让号」本刀改取 R522，共享档（台账/tr-battle/e0213/DOTA_STATUS）全部自 eef65c9c HEAD blob 真身＋本刀增量重构，未覆盖他窗 R521 节与前沿行。
- 基准哈希＝本刀零 REA 零 PE 读取（相机/输入域），S0 门不适用如实登记。

## 证据与先例

- E-0213（R346⑥ SPEED_BASE 3000.0f／R346⑨a 边缘方向码写站运行期未证／R346⑨b θ 轴语义沿守）｜E-0340（CDragScrollManager 模型与 U1 `FUN_6f0d2370` 未转录）｜E-0295（相机矩阵透视/NCD）｜E-0323（CameraState.target_pos 边界钳制与地面 z 读面链）｜R455 任务记录（六门路由 `ScrollGateSupply`/`scroll_arm_route` 与 `camera_scroll_step` 接入方式）。

## 实现范围（crates 四件）

1. `camstate/mouse_pan.rs`（新，`#[cfg(feature = "render")]` 门内，因反投影依赖 `render::model3d::Mat4`）：
   - `MousePanState`：光标镜像（`on_cursor_moved`/`on_cursor_left`）、焦点丢失清光标并取消拖拽（`on_focus`）、中键按下/释放（`on_middle_button`，新按下清旧拖拽）、`cancel_drag`/`is_dragging`/`cursor`。
   - 边缘滚动 `edge_delta(viewport, gates, speed, dt)`：`EDGE_BAND_PX = 16.0`；带内方向 left→X−、right→X+、top→Y+、bottom→Y−；光标须在客户区矩形内；六门路由 `scroll_arm_route(true, &gates.gates())` 仅在 Apply 时输出 `轴分量 × SPEED_BASE × speed × dt`；`not_dragging`/非拖拽门与中键按下态阻断。
   - 中键拖拽 `begin_drag(view_proj, z_plane, viewport)`：仅在 `middle_down && !dragging && cursor.is_some()` 且逆矩阵可逆时，捕获按下首帧相机视图投影逆矩阵与目标地面 z 平面（`DragSession { view_proj_inv, z_plane, base }`），`base`＝光标在 z 平面上的首帧世界点。
   - `drag_delta(viewport, gates)`：每帧用捕获逆矩阵把当前光标反投影到同一 z 平面，增量＝`base.xy − 当前世界点.xy`（目标点反向平移，即世界被「抓住拖动」/光标向下拖→目标 y 增）；更新 `base`（门阻断时仍更新基准但输出零位移）；走同一六门路由。
   - `mat4_invert`（余子式展开，det<1e-12 返 None）；`unproject_ground`（NDC nx=2u−1、ny=1−2v，反投影 z_ndc 0/1 两点的射线与 z_plane 求交）。
2. `camstate.rs`：render 门内挂 `mod mouse_pan; pub use mouse_pan::*;`。
3. `windowed.rs`：
   - `window_event`：`CursorMoved`→`on_cursor_moved`；`CursorLeft`→`on_cursor_left`；`Focused(false)`→`on_focus(false)`；`MouseInput { Middle }`→`on_middle_button`。只镜像状态，不写入输入环，不影响菜单事件（菜单在非模态时返回 false 放行）。
   - `frame`：`camera_step_dt` 之后、相机帧构造之前。`in_game = phase().is_in_game()` 且 `self.match_menu.view(&self.hud).is_none()` 才启用；否则 `cancel_drag()` 并零位移。用 `game_camera::from_state(cam, size_w, size_h).view_proj` 与 `cam.tick_target_position()[2]` 作为拖拽捕获面；`base_supply.in_game = in_game`，边缘滚动供给 `not_dragging = !is_dragging()`；`drag_delta + edge_delta` 非零才 `camera_scroll_step(dx, dy)`。拖拽优先，拖拽中边缘滚动零输出，中键按住未完成拖拽（如初始化前）同样不触发边缘滚动。
4. `tests/cam_mouse_pan_e0213.rs`（新，6 测）：`mat4_invert_produces_identity_for_camera_view_proj`、`unproject_center_hits_camera_target_and_screen_axes_map`、`edge_band_directions_gate_and_axes`、`middle_drag_moves_target_opposite_world_cursor_motion`、`drag_gate_blocked_and_focus_loss_cancel`、`begin_drag_requires_middle_cursor_and_valid_matrix`。

## 沿守如实（登记不猜）

- **边缘方向码写站 R346⑨a 运行期未证**：产品方向语义按屏幕轴与 R455 键盘臂同一世界轴向约定显式承载（左→X−、右→X+、上→Y+、下→Y−）。
- **中键拖拽体 FUN_6f0d2370（R410 U1）未转录**：拖拽位移改用相机 `view_proj` 逆矩阵对地面 z 平面反投影的显式几何模型（与 `camstate::drag_scroll` 的 unproject 思路一致），不冒称引擎等价；U5 产品/引擎完全对合沿留取证窗。
- **带宽 16px、速度 `SPEED_BASE=3000u/s`×dt（无加速/阻尼曲线）、拖拽 1:1 世界位移**＝产品显式输入；引擎边缘带宽/拖拽灵敏度运行期未证。
- **边界钳制/按地形地面 z**＝沿用相机读面 `tick_target_position` 既有链（拖拽捕获面取 `tick_target_position()[2]`）；`camera_scroll_step` 仅写 `target_pos`。
- **F10 模态菜单/非在局相位**＝取消拖拽并零位移；`Focused(false)`/`CursorLeft` 清光标并取消拖拽（光标离开窗口不再边缘滚屏）。
- 初始镜头目标 `(-6990, 6840)` 位于 DotA 边界（x∈[-7552,7552], y∈[-7936,7424]）左上角附近，向左/上滚屏会很快被既有边界钳制停住；向右/下可全向移动。这是相机边界链既有行为，不是本刀新增。
- 用户所称「移动窗口」按镜头/画面移动解读；OS 标题栏拖窗已核对：对局为菜单复用的默认装饰窗口（`hosted_window=true`→windowed、无 `with_decorations(false)`/`set_cursor_grab`/`ClipCursor`/`SetCapture` 产品代码），本刀未改窗口装饰/光标捕获。

## 验证结果

- `cargo check -p war3 --bin game_client --features "render,fontraster,win32"` EXIT=0。
- `rustfmt --edition 2021 --check`：`camstate/mouse_pan.rs`、`camstate.rs`、`tests/cam_mouse_pan_e0213.rs` CLEAN（`windowed.rs` 盘面 CRLF 异类不进 rustfmt，沿 R455 先例）。
- 新套件 `cam_mouse_pan_e0213` 6 passed / 0 failed。
- 同域回归：`cam_edge_pan_drive_e0213` 12/0、`cam_edge_pan_e0213` 9/0、`cam_drag_scroll_e0340` 12/0、`camstate_e0213` 16/0、`camera_state_e0213` 15/0（默认 TEMP 首次两测 `临时容器写盘 PermissionDenied`＝环境残余临时文件权限面；以 `.local/cam-mouse-pan-w/tmp` 为 TMP/TEMP 重跑全绿）、`game_camera_render_e0323` 3/0、`battle_opening_camera_e0323` 4/0、`battle_campaign_cam_e0323` 12/0、`game_client` bin 13/0。
- `cargo check -p war3 --no-default-features` 既有红：`glue/widgets.rs:419` 引 `crate::render`（非本刀面；本刀 `mouse_pan` 已在 render 门内）。
- 全量未跑（多窗口令）。

## 未决项（沿留移交 R523 起）

1. 鼠标滚轮/镜头缩放接线＝原样。
2. R346⑨a 边缘方向码写站运行期取证＝原样。
3. `FUN_6f0d2370` 拖拽体级转录＋引擎拖拽灵敏度/手感对拍＝取证/他机；本刀以显式几何承接 U5 接线。
4. 运行期实感、方向、拖拽手感对拍＝他机。
5. `glue/widgets.rs:419` 无 render 特性编译既有红＝他窗/后续门面（非本刀代修）。

## 账目

- crates 四件：`camstate/mouse_pan.rs`（新）、`camstate.rs`、`windowed.rs`、`tests/cam_mouse_pan_e0213.rs`（新）。
- 文档：`docs/DOTA_STATUS.md`（§6 镜头行＋§8 核对记录）＋`docs/evidence/e0213.md`（消费注记）＋battle 台账 R522 节＋`docs/tracks/tr-battle.md`（前沿行 R522 置顶·R521 降前序）＋本记录新件。
- EVIDENCE.md/TRACKS.md 索引 token 零触碰；他窗在途件零触碰；工作件留 `.local/cam-mouse-pan-w/` 不入仓；本刀落库即收班不自任接续。
