# 进入游戏界面时的窗口恢复与 HUD 字形同步（2026-12-15）

## 目标与证据契约

- 菜单交接已由 game_client/phase.rs 统一在一个事件循环内执行。E-0229 面2⑧、E-0338 G3-4、E-0238 为装载与交接背景。复读 e0338c 原始结果的 FUN_6f2bd430、FUN_6f2d58b0，保留已有装载预算与呈帧门。装配和满条等待以成功呈现为准。窗口恢复是 winit/wgpu 工程问题。
- E-0224 事实③、e0224-ctextframe-params.txt Q1-8、e217a 原始结果 FUN_6f0da870 的 +0x50/+0x48/+0x4c/+0x54 是字形 UV 读取依据。E-0105、E-0150、E-0217 为字体与缓存依赖。现有 GlyphAtlas::place 追加写末页，已放置的字形不搬迁。GPU 必须在使用该页 UV 前看到本帧新增字形，且跨帧绑定保持有效。
- 已核 testdata 基准 War3.exe 和 Game.dll 的 SHA-256 与 EVIDENCE 一致。只消费在库证据，无新 REA job，无原版程序启动或 attach。

## 验收输入与预期

1. 窗口非零时 Lost/Outdated 依当前尺寸重配并请求下一帧，Timeout 重新请求，Validation 显式报错。最小化零尺寸不创建 1×1 替代帧，恢复后再画。失败帧不计入已呈帧数。
2. 用真字体先放置一个数字、再向同页追加另一数字。离屏读回应与 CPU 图集字节一致，旧页纹理不更换。无新增字形不重复写页。一次新增多页时原末页与新页全部同步。

## 范围与未决

限定菜单、加载页与世界窗口的呈现，以及世界 HUD 的图集上传。原版装载屏拆除条件、交接的运行期时序、其他 HUD 缺口与整局一致性仍待验。既有台账和轨道档有其他窗口在途编辑，本次单独记录。

## 实现

- 将菜单和世界窗口两份适配器选择、表面配置、取帧逻辑合入 `render/window_gfx.rs`。保留设备选择序、非 sRGB 优先和 COPY_SRC。零尺寸暂停配置，恢复时补配。Lost/Outdated 重配后重绘，Timeout/Occluded 交回事件循环重试，Validation 走 GPU 错误出口。世界窗口成功取帧才排空输入、推进驱动，按实际帧纹理尺寸计算相机比例。事件循环请求退出后不再推进装载交接。
- `render/atlas/gpu.rs` 用字形放置数判断是否有增量。原地改写旧末页，追加所有新页。无增量时跳过像素快照与上传。仅在在窗 HUD 发射后调用，不改字体选择或布局。
- 进局回归 `game_client_dota_entry_e0211` 原断言要求脚本因运行期字符串而受阻。该断言与后续字符串支持、菜单 R202 实跑记录不符。复读 E-0211 J3、e0211j-c-thunk 原始伪码与汇编、e0211j-e 的唯一调用者，FUN_6f1ef710 调 FUN_6f7e2f60，预算 300000 且成功码 1。现断言 main 完成且有执行、未超预算、仍处于 WorldInitialized，不固定内部返回值或派发次数。DotA 语料哈希 f7bbaad8…2140c，第三脚本身份与长度仍在原测试核验。

## 验证结果

- `cargo check -p war3 --bin game_client` 分别启用 `render` 和 `render fontraster win32`，两次通过。全量未跑（多窗口令）。
- 后一组特性定向运行，单线程，共 46 项通过。lib 14 项（window_gfx、菜单 phase、loading_hold、loading_visual、LAN t5/t9/t11），game_client 2 项（phase、windowed），font_atlas_e0224 12 项，game_client_dota_entry_e0211 1 项，game_client_entry 8 项，render_e0131 9 项。新测试从 war3.mpq 解出并核对 Fonts\\FRIZQT__.TTF，离屏 GPU 同页与跨页回读逐字节通过。存档测试首次在系统临时目录建 Maps 被拒绝，改用项目 `.local/entry-present-20261215` 作为测试进程 TEMP/TMP 后通过。
- 自产 debug game_client 以 DotA v6.83d 直接指定地图，未注入 --open-gate。无头 3 帧末帧离屏呈现，terrain=1、world_instances=4932、hud_quads=12。窗口模式 60 帧，改两次尺寸，aspect 依次 1.3849、1.5880、1.3047，presented=60，live_violations=0，退出码 0。日志 `.local/entry-present-20261215/window-resize.log`。只读结构化行，不用截图。真实设备丢失未强制制造，错误分支按单元测试验证。菜单到世界按分段测试覆盖，窗口实跑为直进地图。
- **仍未解决**：此次运行 GATE-CLOSED、game_ticks=0、playable=false。HUD-BOUND 为 39 帧、fdf_missing=0，但资源读数 readout[absent]、text_quads=0。字形同步只修复已发射字形的可见性。后续需核对 E-0231 开跑触发源和 E-0245/E-0333 玩家状态写入与观察者门，不能把缺值补成零。
