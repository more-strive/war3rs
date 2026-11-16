# 主链帧驱动班（frame_driver）任务记录 · 2026-11-16

## 目标

恢复 war3rs 正式主链运行：建立显式 `FrameInput`/`FrameReport`，让 `WorldEntryChain`
连续消费多帧输入——每帧按固定顺序执行
**输入采集 → 命令泵（出站环回装配） → WorldRuntime+TickRuntime（别名桥单泵）
→ HUD 面刷新 → RenderFrame 通知 → journal**；NONE/JOINED/PLAYING/PAUSING/
PAUSED/退出边界在逐帧报告中有明确投影；WaitWorld 恒不被驱动成 Live；世界模拟
部分维持 Pending 不添加空行为。winit 入口未稳 → 先实现 headless deterministic
driver，再新增正式 headless bin。

## 证据 ID（纯消费，零新取证）

- **E-0231**（主消费）：事实A 十三段（begin_world）/事实C 帧驱动时间戳链
  （显式输入，FUN_6f14cd40 未证）/事实D 时钟泵（25ms turn/5ms 子步/预算 cap
  4000 无符号 min 怪癖/负预算→4000）/事实F CNetSession 九站+开跑站走时门/
  事实G 三事件消费链/事实H 信用闭环（flush_outbox→记录链→泵）/事实I① ctor
  速度 1/1 初值；刀5-12 world_entry 既有接缝全部为驱动对象。
- E-0212/E-0228：装载链（Booty Bay 真档语料）。
- E-0213 面②：暂停/恢复命令对（输入泵→会话 submit，与 GAME_STATE 暂停站
  两层分立）；E-0210/E-0219：命令泵门面/记录链批文法（flush_outbox 单一源）。
- E-0206/E-0104：Live 观测纪律（两域分立；驱动恒不触碰会话相位机）。

## 资源/REA 依赖

零新 REA job。语料：`testdata/WarcraftIIIFrozenThrone/war3.mpq` 档内
`(2)BootyBay.w3m`（world_entry_e0231 同法临时提取）。

## 实现范围

- 新增 `crates/war3/src/frame_driver.rs`（lib.rs 正式注册，非 render 门——
  只依赖 world_entry/game_input/netcmd）：
  - `FrameInput{ts_ms, inputs: Vec<SourcedInput>, send_readings, outbox_flush:
    Option<OutboxFlushSpec>}`——全部显式输入，无墙钟；
  - `FrameStep`（机械顺序 trace：InputsCollected→CommandPumped→WorldTickDriven
    →HudUpdated→RenderNotified；WorldRuntime+TickRuntime=drive_tick 别名桥单泵
    一站承载，不拆假两步）；
  - `FrameReport{frame（驱动生命周期单调）, ts_ms, chain_phase_before/after,
    session_phase（Live 纪律逐帧落档）, game_state/game_ms（HUD 面投影）,
    steps, drive, blocked}`；
  - `FrameDriver<H: WorldTickHost>`：`push_frame`（固定序执行+journal 落档，
    帧拒绝也落档=blocked 报告）+`run`（连续多帧）+reports/frames 访问面。
- 新增 `crates/war3/src/bin/war3_game.rs`（正式 headless game bin，winit 未稳
  前的确定性入口）：LoadSession→WorldEntryChain→begin_world→（--open-gate 显式
  注入 F3 三站，触发源未证注记）→固定节拍 run N 帧→stdout 摘要报告。
- `crates/war3/src/lib.rs`：`pub mod frame_driver;` 注册+档头一行。
- `crates/war3/Cargo.toml`：`[[bin]] war3_game`（无 feature 门）。
- 测试 `crates/war3/tests/frame_driver_e0231.rs`：1 帧（门关固定序）/10 帧
  （PLAYING 确定性推进+WaitWorld 恒不变 Live+playability 恒假）/暂停
  （PAUSING→turn 边界 PAUSED）/恢复（回 PLAYING）/退出（ExitToMenu→帧拒绝
  SessionExited 仍落档）/时间倒退（负 delta→cap 4000 怪癖机械转录断言）/
  分母为零（SpeedDenominatorZero 拒绝+状态零变更）/站边界投影
  （NONE→JOINED→STATE_3→PLAYING→PAUSING→PAUSED 逐态 game_state 报告）。

## 边界（勿越）

1. **不把 WaitWorld 变 Live**：驱动不调 advance_to_live、不构造
   LiveObservation、不触碰会话相位机；FrameReport.session_phase 逐帧落档。
2. **Pending 保留**：世界模拟本体/单位/战斗/AI 不实现（world_events 登记
   单一源）；10 帧后 playability 恒假断言。RenderFrame 通知=headless 机械
   journal 行，真像素路径=render 域（Pending 注记），不冒充渲染。
3. 不修改实体/JASS/terrain 具体实现；不修改 game_session/world_entry/
   world_runtime/tick_runtime 本体（runtime_host 本班不动——GameHost 接线
   归后续窗，避免跨窗撞面）。
4. 时间戳/信用/门读数全部显式输入；PAUSED 本机槽 1 回充形态要求宿主信用
   有限（测试 host=FiniteCredit，防 turn 环不退）。

## 未决项（沿留）

- winit 真窗口入口（render/shell 侧稳定后接 GameHost.present_hud 呈现面）。
- FrameDriver×GameHost 组合根（HUD 真接口 hud_frame 在 render 门内，headless
  驱动只消费 hud_face 两域投影——组合归后续装配窗）。
- 开跑站触发源/时间戳源体（E-0231 新沿留/未决②，不随本班闭）。

## 验证结果

**冻结树 HEAD 523ac715 单变量验证**（主树他窗 entity_store/world_entities/
world_prelude 在途破编译不入场；worktree `../war3rs-frz-frame`+testdata
Junction+隔离 target）：

- `cargo check --lib --bin war3_game --test frame_driver_e0231`：零新警
  （余 1 警=model3d HEAD 既有，非本班）；
- `cargo test --test frame_driver_e0231`：**9/9 全绿**（1 帧固定序/10 帧
  确定性〔game_ms=150、ticks 30、WaitWorld 全程、playability 恒假〕/暂停
  恢复边界〔PAUSING 5→PAUSED 6→恢复 4 逐态投影+PAUSED 冻结〕/退出拒绝
  落档/时间倒退〔cap 4000→160 turns×480 子步机械转录〕/分母零〔状态零
  变更+恢复后续走〕/站边界序列〔0,1,1,3,4〕/输入+命令泵出站〔Space
  press/release→Pause 提交+出站镜像→链记录摘要〕/bin 双跑同输出冒烟
  〔CARGO_BIN_EXE_war3_game，Booty Bay 6 帧 15 ticks，exit 0〕）；
- lib 单测 frame_driver 2/2；邻域回归：world_entry_e0231 5/5+
  entry_cmdqueue_e0231 4/4+tick_runtime_e0231 25/25+runtime_assembly_e0231
  10/10；
- rustfmt --check 三触及文件 clean。

登记联动：EVIDENCE E-0231 开发列+e0231.md 消费注记（刀13）+TRACKS
TR-BATTLE 刀13 行。
