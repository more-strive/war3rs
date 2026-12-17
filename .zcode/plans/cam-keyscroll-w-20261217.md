# CAM-KEYSCROLL-W 任务记录（battle 台账 R455，2026-12-17）

## 目标

R453（CAM-KEYSCROLL-EV）沿留①消费落码：**键盘方向键滚动接线**——方向键四键在 windowed 对局客户端滚屏。消费 R453 契约四件（事件源/六门供给/位移施加/验收）。零 REA job 零 War3.exe 启动/attach 零运行期；不取：边缘滚动（R346⑨a 运行期）、中键拖拽（R410 U1+U5）、θ 精校（R346⑨b）。

## 对账与取号

- fetch 后 HEAD=origin/main=1bb01deb（CAM-KEYSCROLL-EV 先落·基点同点）。台账真身（HEAD blob）末节现读 R453＝取号 **R455** 零撞号。落库前重 fetch（HEAD 前移以 ca263ae1 等，BLOBFILE 按「落位前一刻 HEAD blob」重构·显式 --base）。
- 基准哈希＝本刀零 REA 零 PE 读取（相机/输入域，Game.dll 面零触及）——S0 门不适用如实登记。

## 证据 ID

R453 契约四件（e0213.md 增补节·CAM-KEYSCROLL-EV）｜E-0174 D7 键码门（产品 `key_gate`）｜E-0213 R346③ 键盘臂（`KEY_DIR_MAP/keyboard_dir`）｜R339②/R346④ BIT_AXIS_MAP｜R346⑥ SPEED_BASE 3000.0f（`edge_pan_drive` 单一源）＋KEY_SPEED `[cam+0x500]`｜E-0323 相机域值态机（`CameraState.target_pos`/`tick_target_position` 边界钳制与地面 z 读面链）。

## 实现范围（crates 四件）

1. `camstate/key_scroll.rs`（新）：`KeyScrollState`（方向键按下镜像·`on_key` 吸收四 VK 0x25..0x28）、`ScrollGateSupply`（六门产品供给表·缺省沿守面，in_game=false 唯一会话真值）、`frame_step`（key_gate→keyboard_dir→`KEY_AXIS_DELTA` 轴语义分量；门路由单一源 `scroll_arm_route`；位移＝Σ分量×`SPEED_BASE`×KEY_SPEED×dt）＋嵌入 5 测。
2. `camstate.rs`：挂 mod＋导出。
3. `world_entry.rs`：`camera_scroll_step(dx,dy)`＝`CameraState.target_pos` 直写（边界钳制与地面 z 在读面 `tick_target_position` 既有链生效）；车道缺席＝false。
4. `windowed.rs`：`KeyboardInput` 方向键镜像（方向键不入输入环＝`vk_of` 既有边界一致）＋帧施加（in_game=`chain().session().phase().is_in_game()`；KEY_SPEED 缺省 1.0 显式登记；位移非零才 `camera_scroll_step`）。

## 沿守如实（登记不猜）

- R346⑨b：`FUN_6f3469c0` sign 与 sin/cos θ 现文转录下 axis=0 槽 delta 恒零＝**轴语义分量显式承载**（up=(0,1)/down=(0,−1)/left=(−1,0)/right=(+1,0)，BIT_AXIS_MAP 业务名语义化）；θ 精校沿留归取证窗。
- 门语义＝逐帧求值（引擎＝事件沿修饰符持续·暂停冻结）——产品逐帧承载登记非逐字等价。
- KEY_SPEED `[cam+0x500]` 缺省值读数沿守＝1.0 显式登记。
- 运行期实感/方向对拍＝他机沿留。

## 验证结果

- `cargo check -p war3` EXIT=0；rustfmt 触及四件 `--edition 2021 --check` CLEAN。
- lib `key_scroll` 嵌入 5/0；同域回归 cam_edge_pan_drive_e0213 **13/0**、cam_edge_pan_e0213 **4/0**、cam_drag_scroll_e0340 **12/0**、camstate_e0213 **12/0**、camera_state_e0213 **9/0**、game_camera_render_e0323 **15/0**、battle_opening_camera_e0323 **16/0**、evidence_index_format **6/0**、game_client bin **13/0**（含 DotA 酒馆真图件）。
- world_entry_script_e0231 **既有红 2**（script_selection/bin_script_lane_double_run）＝基线复验（stash 本刀四件）同红＝非本刀面，登记不代修（归 script/选择域窗）。
- 全量未跑（多窗口令）。

## 未决项（沿留移交 R455 起）

1. 方向键滚屏运行期实感对拍＝他机。
2. 边缘滚动方向码写站＝R346⑨a 运行期原样。
3. 中键拖拽接线＝R410 U1+U5 原样（FUN_6f0d2370 体级前置）。
4. R346⑨b θ 精校＝取证窗。
5. world_entry_script_e0231 既有红 2＝script/选择域窗。

## 账目

- crates 四件＋`docs/DOTA_STATUS.md`（§6 镜头行）＋`docs/evidence/e0213.md`（消费注记）＋battle 台账 R455 节（BLOBFILE 自落位前一刻 HEAD blob LF 增量·显式 --base·提交前重 fetch）＋`docs/tracks/tr-battle.md`（前沿行 R455 置顶·R453 降前序·BLOBFILE 同上）＋本记录新件＝EVIDENCE.md/TRACKS.md 索引 token 零触碰＝他窗在途件零触碰零代修零卷入＝工作件留 `.local/cam-keyscroll-ev/` 不入仓＝本刀落库即收班不自任接续。
