# plan-game-client-20261116 —— 正式 game 入口 bin（game_client）

任务来源：用户令（2026-11-16）——新增正式 game 入口，**消费已经恢复的
FrameDriver 和 RenderFrame**。纯消费写码窗，零新取证（AGENTS：写码窗禁止
现场投 REA job）。

## 0. 中途重定向记录（2026-11-16 当日多窗竞速）

侦查初期 `FrameDriver`/`RenderFrame` 尚无具名类型（初版方案=GameHost 正式
世界域组合）；本窗进行中**两个同日班相继在共享工作树落库并提交**：
- `89c10fd4` 主链帧驱动班：`war3::frame_driver`（`FrameDriver`/`FrameInput`/
  `FrameReport`/固定序五步/`fixed_cadence`，包 WorldEntryChain）+ `war3_game`
  bin（headless 确定性入口）；档头预告「与 runtime_host::GameHost（render
  门）的组合根归后续装配窗，本模块不复制 HUD 真接口」——**本窗即该组合根
  +render 侧正式窗口**。
- `95ace280` RenderFrame 组合层班：`render::frame3d`（`RenderFrame`/
  `Frame3d`/`ModelSlot` 三态/固定三 pass 地形→模型→HUD，HUD-only 帧契约
  合法缺席）——本入口两条呈现路径全部改为消费该真身类型。
方案按真身类型重定向（本计划为重定向后版本）。

## 1. 目标与范围

新增 `crates/war3/src/bin/game_client.rs`（+ `Cargo.toml` `[[bin]]` 声明 +
专项测试 + 本计划），**不改任何既有文件**（menu_preview/runtime_host/
world_entry/frame_driver/render 全部只读消费）。

目标链（用户令 → 本仓落点，逐环映射）：

| 用户链环 | 本仓消费面 | 证据 |
|---|---|---|
| winit | bin 本地 winit 接线（menu_preview 先例：shell.rs S0App 无键盘通道且 Gfx 私有，工程胶水同源复制；adapter 三段=ADR-0002 §3） | E-0131/ADR-0002 |
| wgpu Surface | 窗口化=`WindowGfx`（surface 三段适配器，menu_preview 同源复制）；无头=WARP 离屏（GameHost::ensure_gpu 同形适配器口径） | ADR-0002 §3/E-0209 先例 |
| GameHost | **链环注记**：`GameHost::begin_play` 会话不可移交×`WorldEntryChain::new` 采纳会话所有权=互斥；类型级组合（GameHost 采纳链会话）归 runtime_host 归属窗。本入口以 GameHost 内部消费的**同一公开接口**承载其宿主语义（`LoadSession` 装载/`HudRuntime::bind+update+first_frame`/纹理表恒等缓存+1×1 降级/呈现证明），装配序=runtime_host.rs 同形 | E-0212/E-0209/E-0177 |
| WorldEntryChain | `WorldEntryChain::new(session, slots, local_slot)`（E-0231 刀5 接缝面；`begin_world` 接缝①+F3 三站接缝②`--open-gate` 显式注入+缓冲种子，war3_game 同形） | E-0231 事实A/F |
| FrameDriver | `frame_driver::FrameDriver::push_frame`（固定序五步；**时间戳由本入口显式生成**填 `FrameInput`：无头=入口算术序列（`fixed_cadence` 同式，逐帧生成免无界预分配）、窗口化=会话起点 Instant 毫秒——链内零墙钟不动） | E-0231 事实C/D/H |
| RenderFrame | `render::frame3d::RenderFrame`（HUD-only 帧：terrain=None/model=Absent）→`Frame3d::render_frame` 固定三 pass；窗口化=`Queue::present`；无头=`encode_frame`+自接管读回（离屏验证面同口径） | E-0212 刀15/E-0235/E-0216①④/E-0135/E-0233③ |
| present | 同上两路；首 pass 恒 Clear 0xff000000 | E-0233③ |
| exit | 链内会话 `submit(ExitToMenu)` 三段（E-0177）；窗口关闭/预算=优雅退出（shell.rs RunBudget 先例） | E-0213 面②/E-0177 |

## 2. 证据契约（全部在库，消费面零新取证）

E-0231（事实A world_start 十三段六短路——JassSession=JASS 失败面/事实C
时间戳显式输入/事实D 25ms turn/事实F F3 站/事实H 信用闭环+单机供给路未证/
事实I① ctor 速度；未决⑧⑨=显式给值）；E-0212/E-0228（装载链失败面）；
E-0209/E-0193（HUD 绑定 39 名域/首帧发射集）；E-0216/E-0135（直绘批量/
纹理上传离屏）；E-0233③（清屏色）；E-0213 面②/E-0177（退出链）；
E-0218/E-0039（安装根：ARCHIVE_OPEN_TABLE 四档名表+Game.dll 在档前检；
--datadir 缺省=exe 目录 R1）；E-0005（800×600）；E-0078（窗口标题）；
E-0206/E-0104（Live 纪律：不调 advance_to_live，FrameReport::session_phase
逐帧审计恒 WaitWorld）；world_events（Pending/Unsupported 在册→PLAYABILITY
恒假——不宣称可玩）。

## 3. 组合决策（与 war3_game 分工）

- war3_game（他窗）=headless 确定性 driver 入口（无 render 门）；
  **game_client（本窗）=组合根+render 侧正式入口**：双模式（无头固定帧/
  窗口化 winit 事件）+HUD 真接口+真呈现+结构化退出。语义参数
  （--slots/--local-slot=1/--rate-tier=0/--credit 有限步 25ms/--buffer 种子/
  --open-gate 显式注入）=war3_game 同形同缺省，跨入口一致性单一。
- GameHost 类型不并入（§1 注记）——两会话双持=相位机分叉语义错误，不伪装配。

## 4. 结构化返回（stdout 结构化行+退出码）

| 失败类 | 行 | 退出码 |
|---|---|---|
| 安装根缺失/语料缺（含 HUD 绑定语料级） | `INSTALL-ROOT-ERROR`/`HUD-BIND-FAILED` | 3 |
| 地图缺失/装载失败/未支持支 | `LOAD-FAILED` 等 | 4 |
| GPU 失败（适配器/设备/呈现） | `GPU-FAILED` | 5 |
| JASS（FUN_6f7e3200 返 0；`--jass-gate closed`=诊断注入） | `JASS-FAILED` | 6 |
| 世界入口/F3 站/帧异常 | `WORLD-ENTRY-FAILED` 等 | 7 |
| 用法 | `ARG-ERROR` | 2 |
| 正常（退出链完成） | `EXITED`/`PLAYABILITY`/`SUMMARY` | 0 |

## 5. 模式与输入

- **headless**：`--frames N`（默认 120）固定帧，ts=入口算术序列
  （`fixed_cadence(0,25,N)`）；末帧一次离屏 WARP 呈现（`PRESENTED` 行）。
- **windowed**（默认）：winit 事件循环（Resized→surface 重配、
  RedrawRequested→一帧、CloseRequested→优雅退出、其余事件显式忽略——
  **不接游戏键义路由**，E-0174 归属窗）；ts=会话起点 Instant 毫秒（入口
  生成）；`--frames/--ms` 预算。真机开窗验证归 TR-HARNESS/他机（E-0131）。
- 退出链双模式统一在帧循环退场后执行（submit→Exited→SUMMARY）。

## 6. 交付物

1. `crates/war3/src/bin/game_client.rs`（bin+单元测：参数/fixed_cadence/
   WallCadence 单调/jass 门映射/安装根前检/退出码表）；
2. `Cargo.toml`：`[[bin]] name="game_client" required-features=["render"]`；
3. `tests/game_client_entry.rs`（`CARGO_BIN_EXE_game_client` 子进程集成，
   Booty Bay 真档+语料门 skip）：
   - 无头正链 `--headless --frames 8 --open-gate --credit 64`：码 0+
     `SESSION-STARTED`/`HUD-BOUND`/`WORLD-STARTED`/`GATE-OPENED`/
     `SUMMARY frames=8`+`game_ticks>0`+`PLAYABILITY playable=false`+
     `EXITED`+`live_violations=0`；
   - 地图缺失：不存在路径→码 4+`LOAD-FAILED`；
   - 安装根缺失：空临时目录→码 3+`INSTALL-ROOT-ERROR`；
   - JASS 失败：`--jass-gate closed`→码 6+`JASS-FAILED`；
   - GPU 失败不可无头确定性构造→沿留注记（映射面=GPU-FAILED 行+码 5 代码路径）。
4. 本计划文件。

## 7. 边界与沿留（不宣称可玩）

- 世界模拟本体/JASS tick 执行=Pending、移动/寻路/战斗/AI=Unsupported
  ——`PLAYABILITY playable=false` 恒打印；实体/地形不称可玩内容；
- 不调 `advance_to_live`/不构造 LiveObservation（码内零引用）；
- 不修改 menu_preview/frame_driver/war3_game/runtime_host（零 diff）；
- 键盘游戏输入路由（E-0174）、真机开窗（E-0131）、命令供给三路真接（事实H）、
  F3 触发源、速度分子分母写方（未决⑨）、GameHost 类型级组合（runtime_host
  归属窗）=沿留。

## 8. 验证口径（聚焦，用户令「写码刀聚焦验证」）

`cargo check -p war3 --all-targets`（触及面；注意他窗在途文件状态）+
`cargo test --bin game_client` + `cargo test --test game_client_entry` +
同域回归（`world_entry_e0231`/`frame_driver` 单测面）+ `cargo fmt --check`
（触及文件）。全量归收班级（WARP 配方=PATH 剥 Windows Kits 先例）。

## 任务记录（收尾回填 2026-11-16）

- 目标：正式 game 入口 bin（链映射见 §1；FrameDriver/RenderFrame 真身类型
  消费=硬要求，均已达成）。
- 证据 ID：E-0231/E-0212/E-0228/E-0209/E-0193/E-0216/E-0135/E-0233/E-0213/
  E-0177/E-0218/E-0039/E-0005/E-0078/E-0206/E-0104/ADR-0002。
- 资源/REA 依赖：无新 REA；语料=testdata 安装根+war3.mpq Booty Bay；依赖
  同日两班已提交产物（89c10fd4 frame_driver 班/95ace280 frame3d 班）。
- 实现范围：仅新增四件（bin/Cargo[[bin]]/专项测试/本计划）；menu_preview/
  frame_driver/war3_game/runtime_host/world_entry/render 全部零改动。
- 验证结果（聚焦口径实际输出）：
  - `cargo check -p war3 --bin game_client` 通过零警告（其间 lib 两次被他窗
    在途半成品瞬时挡编〔frame3d/entity_store〕，均自愈非本窗面）；
  - `cargo test -p war3 --bin game_client`：**6/6**（fixed_cadence 对拍+饱和
    /WallCadence 单调/参数面/jass 门映射/安装根前检/退出码表）；
  - `cargo test -p war3 --test game_client_entry`：**4/4**（无头正链 0+
    SUMMARY frames=8 game_ticks>0 PLAYABILITY playable=false EXITED phases=3
    live_violations=0/地图缺失码 4/安装根缺失码 3/JASS 注入码 6）；
  - 同域回归 `--test world_entry_e0231` 10/10、`--lib frame_driver` 2/2；
  - `rustfmt --edition 2021 --check` 触及两文件 clean；
  - 手工全链实录（WARP 配方=PATH 剥 Windows Kits）：`game_ticks=21
    game_ticks_pumped=21`（单一泵对账）/`coverage=420843/480000`/
    `hud_quads=14`/`EXIT=0`；WARP 不可得环境面=测试内建 PATH 剥离配方+
    降级断言（GPU-FAILED 结构化行本身，render_terrain_gpu SKIP_ENV 同款）。
- 沿留（沿 §7）：键盘游戏输入路由/真机开窗/命令供给三路/F3 触发源/速度
  分子分母写方/GameHost 类型级组合（runtime_host 归属窗）/窗口化模式
  真机验证。
