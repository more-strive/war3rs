# 菜单两缺陷刀：SP 返回链断裂 + 窗口拉伸布局滞留（2026-12-04）

用户实测报告（2026-12-04）：①菜单点单人模式进去出不来；②窗口模式拉伸窗口按钮不变。
纯消费缺陷刀——零新 REA job、零新 E-ID、零 War3.exe 启动；全部消费在库证据。

## 目标

1. SP 菜单（屏 4）取消/模式选择后能按原版定时器链返回主菜单（或进五模式屏）。
2. 窗口拉伸时按钮/命中域随客户区物理像素缩放（原版=布局相对宿主分辨率）。

## 证据契约（全部在库）

- **缺陷①根因**：E-0270③ 消费链「模式钮点击→（**已布防的** tag 0x1a 到期）→case0x1a
  →SetScreen([+0x2c0])」——切屏执行器=0x1a 定时器；但 0x1a 唯一布防源=入场直达
  `arm_single_player_entry`（0.666s 后到期消费，字段未写=FieldUnset 跳过）。用户在入场
  0.666s 之后点击时无定时器在防 ⇒ 永不切屏（屏 4 无退出路径）。E-0270 未决①
  （点击后是否重布防=运行期语义沿留）即此缺口。
- **修法承载声明**：`dispatch_single_player` case0x00..=0x04/0x06 点击边沿以 case0x16
  布防体（FUN_6f2c8d60，与入场直达同款）重布防 0x1a；delay=`timer_media_duration(4,
  0x1a)`（TopRight {7,1} Death 真实媒体 0.666s，切屏时 `sync_timer_media_for_screen(4)`
  登记）。未决①沿留注记写入 dispatch.rs 档注。同 (4,0x1a) 拆旧替换（FUN_6f7c0420）；
  **媒体缺席（<=0.0）=保持现状不拆旧**——FUN_6f2e4580 点击本不动 0x1a，停摆臂拆旧
  不建新会把入场颗一并拆掉（劣于不作为；`menu_nav_e0270_e0271` 集成版首轮全量实证
  该劣化后收敛为不作为）。
- **缺陷②根因**：`WindowEvent::Resized` 只重配 surface+重建 3D；布局单一源
  `MenuRuntime::host` 固定 800×600、`UI_SCALE` 为编译期常量（E-0224①=宽/0.8 的
  「宽」被钉死 800）⇒ quads 滞留 800×600 像素域画在大 surface 左上角。
- **修法**：E-0235 勘误①（物理像素客户域）×E-0224①（单值 scale=宿主宽/0.8）——
  `resize_host(w,h)` 写 host/viewport 后 `refresh()` 单源重走；`UI_SCALE` const →
  `MenuRuntime::ui_scale()`/`ui_scale_of(&host)` 单一源（自由函数加 `ui_scale: f32`
  参数，沿 `container_px`/`screen_rects` 既有先例）。原版行为=单值 scale（宽屏纵向
  同步放大即「宽屏菜单按钮间距拉大」现象），y 溢出=原版裁剪面不另设计。

## 实现范围

- `glue/evtrt/dispatch.rs`：SP case0x00..=0x04/0x06 追加 `arm_mode_transition()`。
- `glue/evtrt/timers.rs`：新增 `arm_mode_transition`（读 (4,0x1a) 媒体时长+当前墙钟）。
- `menuflow/runtime.rs`：`UI_SCALE_DIV`/`ui_scale_of`/`MenuRuntime::ui_scale`/
  `MenuRuntime::resize_host`；refresh()/walk_and_load_with_widgets 内引用改 host 派生。
- `menuflow/mouse.rs`：全部引用 → `m.ui_scale()`（借用块前提升局部）。
- `menuflow/lan.rs`+`lan/{subscreen,mapinfo_pane,lmjoin_summary}.rs`：引用改传参/
  `m.ui_scale()`；`sync_map_info_pane`/`fit_game_creator_text`/`rects`/`draw_subscreen`
  加 `ui_scale: f32` 参数。
- `menuflow/assemble.rs`：文本测量器装配期定标改 `ui_scale_of(&menu.host)`
  （'static 泄漏句柄沿用装配期值——自适应宽度估算面，非布局面，注记在码）。
- `menuflow/window.rs`：`Resized`/`resumed` 接 `resize_host`（clamp 后值=渲染域）。

## 验证（实际输出）

- 新回归：`menuflow::tests::sp_cancel_after_entry_timer_expired_rearms_and_returns`
  （用户时序：入场 0x1a 到期消费后点 Cancel→重布防→推进墙钟→SetScreen(2)）——ok；
  `resize_host_scales_button_layout_and_viewport`（1600×1200 等比 2×+幂等往返+钳制域）——ok。
- `cargo test -p war3 --lib menuflow::` 60/60 全绿（既有 SP/Skirmish/LAN/Options 链零回归）。
- `cargo check -p war3` 与 `cargo check -p war3 --features "render fontraster win32"` EXIT=0。
- **时序适配**：`game_client_entry::menu_play_normal_entry_gate_rejection_no_selection`
  旧脚本帧 45 点 Play（借入场颗 0x1a 帧 28 到期切屏）——重布防后 deadline=点击帧 20+
  0.666s≈帧 47，Play 移到帧 52（注释同步改写）；适配后 8/8、`game_client_menu` 11/11。
- `war3rs.ps1 test` 全量：见收刀补记（本任务记录提交前完成）。
- 行尾纪律：python 改写曾致 runtime.rs 全文件 CRLF→LF（diff 6825 行）——已按 HEAD
  归一（runtime.rs=CRLF、其余=LF）；EVIDENCE.md E-0229 行（HEAD 内 CRLF 孤行）与
  e0270.md 同样按 HEAD 字节恢复/归一，diff 收敛至真实增量。

## 未决项

- E-0270 未决①（0x15/0x16 分发触发序、点击重布防的运行期确认）原样沿留——本刀
  为工程承载声明（与入场直达 arm 同款先例）；运行期验证归 TR-HARNESS。
- Options 文本测量器 `'static` 句柄持装配期定标（拉伸后自适应宽度估算按 1000）——
  估算面沿留注记。
- ESC 直切（CANCEL_TARGETS (4,2)）为既有承载未动；原版 SP ESC=FUN_6f2e4580(2) 同体
  （E-0064③ N 表），行为一致。

## 追加缺陷③（同窗续刀）：创建游戏进去黑屏（2026-12-04）

- **症状**（用户实测）：菜单创建游戏（Play）进世界相位后窗口无内容。
- **根因**：`bin/game_client/windowed.rs` 的世界相机 `window_gfx` 仍是
  ADR-0002 §3 旧序——首段 `force_fallback_adapter: true`（WARP 优先且几乎
  必中）⇒ 世界相位窗口恒落 Microsoft Basic Render Driver（本机实测
  adapter=WARP），命中 w45 窗口呈现缺陷定谳（WARP→DWM 合成路径丢
  UI/黑屏）。w45 修菜单侧三段序时本姊妹胶水漏改；格式选择（sRGB 丢 UI）
  与 COPY_SRC 恒开（呈现同步路径）两面同样未同步。
- **修法**：三面全部对齐 menuflow `window_gfx` 单一源——①三段序（硬适配器
  优先→枚举 select→WARP 兜底；无头验收面仍 WARP 两域分离不变）②首个非
  sRGB 格式优先 ③surface config COPY_SRC 恒开（resumed/Resized 两路）。
- **验证**：窗口模式 `--map (2)BootyBay.w3m --frames 90` 实跑——adapter=
  NVIDIA GeForce RTX 3060（DiscreteGpu/Vulkan，修复前=WARP），presented=90
  零 GPU-FAILED；世界链结构化行全绿（SESSION/SCENE-*/WORLD-STARTED/
  SCRIPT-MAIN ok）。按用户令定向验证（不满量）。

## 追加缺陷④（同窗续刀）：拉伸时背景 3D 不随窗口缩放（2026-12-04）

- **症状**（用户实测）：菜单页面拉伸时部分元素不按规则缩放——FDF 帧树
  （按钮/文字/弹窗）已随 host 单值 scale 跟随（缺陷②刀），但**背景 3D
  模型恒按 4:3 投影**（aspect 硬编码 800/600），与 UI 域分叉。
- **根因**：`bg_camera_mvp_e0295`/`Model3dRenderer::set_camera` 的 aspect
  钉死 `800.0/600.0`——E-0295 事实⑮ 原文即「p2=帧 rect 宽/高」**运行期
  宿主客户区值**（取证基准 800/600 只是装配缺省时的读数），拉伸跟随刀
  参数化遗漏面。
- **修法**：`bg_camera_mvp_e0295(camera, aspect)` 与 `set_camera(camera,
  aspect)` 参数化；menuflow 窗口帧传本帧 surface 宽/高。测试调用点（
  menu_cull_e0303/model_coverage_audit/model_hole_audit/render_e0295/
  menu_particles_e0326 共 9 处）传 `800.0/600.0` 保持基准读数。
- **边界**：角层域=E-0306 契约 5（0.8×0.6 UI 域→NDC 满屏贴边）已定案
  不动（非 4:3 下的原版行为无对拍证据，维持契约面）；世界场景相机
  （`view_proj_of`，E-0254/E-0268 视口站域）不经此面——对局窗口拉伸归
  后续对局域证据。
- **验证**：render_e0295 5/5＋menu_cull 8/8＋menu_particles 3/3＋
  model_coverage 4/4＋model_hole 10/10；menu_preview 窗口实跑 60 帧
  adapter=RTX 3060 零 GPU 错误（按用户令定向验证）。
