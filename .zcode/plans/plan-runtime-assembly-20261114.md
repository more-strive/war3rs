# 运行时装配班台账 2026-11-14（runtime_host 正式接线 + 正式世界域全链）

任务书（用户直派）：把现有 GameSession、WorldRuntime、SessionRuntime、
WorldClock、TickRuntime、WorldEvents 和 RuntimeHost 接成正式可调用链——
GameSession → WorldRuntime::world_start → SessionRuntime → WorldClock::
advance → TickRuntime::drive → HUD refresh → GameHost::world_tick。

## 查库面（先查库后动刀；命中即引用，零新 REA job）

- 目标哈希核验（磁盘实测=EVIDENCE 登记值）：Game.dll
  `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`、
  War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`。
- **E-0231**（世界运行链六面）=本班唯一新消费面：事实A 十三段启动编排
  （worldstart 已落）/事实C 帧驱动时间戳链（显式输入，FUN_6f14cd40 来源体
  未证）/事实D 时钟泵 FUN_6f30ff00（worldclock 已落）/事实F CNetSession
  九转移站（netsession·session_runtime 已落）/GameTick 消费链（tick_runtime
  刀4 已落，`#[path]` 双编译未入 lib）/消费方登记（world_events 同态）。
  索引行「落码待验」现状核对在位——本班=接线消费，无证据空洞，不投 job。
- **plan-runtimehost-20261114.md §接线请求**（运行宿主班移交，单一源）：
  ①lib.rs 一行注册+11 处 `use war3::`→`use crate::` 改写；②适配层二选一
  （取 a：一行 re-export——b 需改 game_host_chain 套件文件，非本窗口归属）；
  ③Cargo.toml 卫生项可选（不动）；④menu_preview 归其归属窗（不动）。
- **plan-world-run-20261114.md 轮次 5 接口请求①④/轮次 6 请求 1**（跨窗
  契约）：lib.rs 注册 world_events+tick_runtime；hud_refresh→HudRuntime 真
  接口接线（勿以钩冒充原版驱动）；runtime_host 接缝适配=正式 TickRuntime
  可作底座（ts 显式）；**world_runtime.advance 与 tick_runtime.drive 别名桥
  合一**；结果映射（门关=Idle/Playing 按事件有无 Advanced/Blocked）。
- 既有六面（E-0212/E-0209/E-0216/E-0229/E-0177/E-0121）=runtime_host 档头
  在库继承，原样保留。

## 实现范围

- **lib.rs**：注册 `tick_runtime`+`world_events`（无 cfg 门，纯模型）+
  `#[cfg(feature="render")] pub mod runtime_host`（按接线请求①字母序落位）；
  档头模块清单补四条目。
- **src/world_runtime.rs**：新增 [`WorldRuntime::drive_tick`]——**别名桥单一
  源**（轮次 5 请求④合一）：持有域同步进 TickRuntime（时钟域全域 clone+slot 0
  记录+本机槽以会话侧为准）→`ticks.drive`（内部=worldclock::advance 单一
  泵）→整体回写；前置分母零拒绝与 `advance` 同口径（E-0231 未决⑨）。
  `advance` 原样保留（ClockHost 直连消费方入口，两入口同守卫）。
- **src/runtime_host.rs**：
  - `use war3::`→`use crate::` 机械改写（接线请求①后半）；档头「晋升与
    落位」节更新为已接线+新增「正式世界域」节（链序/Live 纪律/分母显式/
    Pending-Unsupported/与旧接缝并存五款）。
  - **正式世界域**（新）：字段 `world_rt: Option<world_runtime::WorldRuntime>`+
    `ticks_rt: Option<tick_runtime::TickRuntime>`+`world_frames` 计数——
    **GameHost 直接持有正式 TickRuntime/WorldRuntime，不再只依赖 trait 接缝**
    （旧 `Box<dyn WorldRuntime>`/`TickConsumer` 接缝面原样保留：既有
    game_host_chain 套件⑤的验收锚，`HostEvent` 变体集被其穷举 match 锁死，
    正式域事件复用 WorldTick/WorldBlocked 两变体）。
  - 新 API：`attach_world_runtime(slots, local_slot_0610)`（显式输入：表长
    未证=调用方给定〔E-0231 事实F〕+本机槽两读法张力〔未决⑧〕）；
    `world_runtime(_mut)`/`tick_runtime(_mut)`/`world_frames()`；
    `world_start(host, flag, ecx, edx)`（委托正式编排，六短路点透传
    `WorldStartError::Failed`）；**`world_tick_frame(host, ts_ms)`**（一次
    正式世界帧：`drive_tick` 单一泵〔**时间戳显式输入，零墙钟**〕→HUD 刷新=
    `hud_frame` 真接口〔HudRuntime::update+first_frame+缓存维护，非空回调〕
    →`WorldTickFrame{frame,ts_ms,world_phase,session_phase,drive,hud_*}` 记账
    ——**session_phase 逐帧落档=WaitWorld 不被伪装成 Live 的机械审计锚**）。
  - `resume_menu`：正式域随收尾整体释放；`ResumeMenuReport.world_released`
    覆盖双域；`world_frames` 跨会话单调保留（审计面，同 epoch 口径）。
- **tests/game_host/game_host.rs**（适配层）：`#[path]` 双编译退场，一行
  `pub use war3::runtime_host::*;`（接线请求 2a）——game_host_chain 套件
  零语义改动消费正式模块。
- **tests/runtime_assembly_e0231.rs**（新专项集成，4 测）：
  - ① `formal_chain_states_live_discipline_timestamps`：**八态逐一验收**
    NONE（初态+WaitWorld 投影）/JOINED（加入站写面：joined/flag/网槽回填）/
    FAKED（slot 1 NONE 门+slot 0 拒绝面）/PLAYING（STATE_3 过境+开跑开门+
    首走时帧 3 turn×5 子步=15 GameTick+game_ms=75+1.0 档直传）/PAUSING
    （可暂停门+发起者+计数支）/PAUSED（**泵内 5→6 turn 边界经 SetGameState
    回落 journal+PAUSED 帧零 GameTick+AsyncIdleTick 照发**）/存档暂停
    （预算 8000+恢复旗+预算挡恢复+存档完成→PLAYING+SaveComplete 派发）/
    复位（prev_state 保存+域清扫+复位后门关）；逐帧 Live 纪律（session_phase
    ==WaitWorld+live_entry None+HUD 真刷新 quad>0）+时间戳显式回显
    （journal DriveIn.ts==输入序列）+slot 1 不在别名域断言+states_agree
    不变量+旧接缝计数零串账。
  - ② `blocked_faces_den_zero_release_and_seam_coexistence`：四拒绝态
    （NotInGame/NoWorldRuntime/SpeedDenominatorZero〔**分母零=状态零变更**
    断言〕/SessionExited）+显式补分母走通+旧接缝并存（两计数分立
    world_ticks=1/world_frames=2）+收尾双域释放+帧计数跨会话续单调
    （frame 3）+接缝消费方只见接缝 tick。
  - ③ `world_start_failure_faces`：WorldInit/SessionGate 两短路点+
    world_started 翻回 false+失败后帧照常（门关）。
  - ④ `world_events_registry_pending_unsupported_explicit`：GAME_TICK 三
    Closed+两 Pending（世界模拟本体/JASS tick）+四 Unsupported（移动/寻路/
    战斗/AI）+hud-refresh-notification 契约 Closed——**Pending/Unsupported
    显式，防空钩伪装消费**。

## 归属与不触（任务红线）

- **entity_store/world_entities 不导出**（「必要时」裁决=不必要）：本班任务
  链零消费（纯实体仓，晋升属 GameTick 消费班后续面），避免两文件
  `war3::`→`crate::` 全量改写扩面。沿留在档。
- game_session.rs/tick_runtime.rs/world_events.rs/session_runtime.rs 零改动
  （装配在宿主层完成，会话相位机保持不触）。
- 他窗在途不碰不代提交：terrain 窗（render/mod.rs+terrain_gpu.rs+
  render_terrain_gpu_e0212.rs——**其在途测试 18:17 落盘后破共享树
  --all-targets 编译**，非本班面不代修）、jass 窗（script_runtime/compiler.rs）、
  mpq 窗（plan-mpq-baseline）、doo 探针（tests/doo_probe_tmp.rs）。
- 全量验证走冻结 worktree（HEAD 2f34c247+本班五文件单变量+testdata
  Junction），主树共享 index 不受污染。

## 验证（定向先跑；全量=冻结树 WARP 配方〔PATH 剥 Windows Kits〕+隔离
## CARGO_TARGET_DIR）

- 定向：runtime_assembly_e0231 **4/4**；game_host_chain_e0212_e0209 **5/5**
  （适配层一行改后全链+世界接缝+双路径逐位恒等复演）；世界链回归
  tick_runtime 11+worldclock 11+world_runtime 9+worldstart 13+netsession 10
  全绿；`cargo test -p war3 --lib` **185 ok**。
- `cargo check -p war3 --all-targets`：本班文件零错零警（六处在档基线警
  =devchain/glue_bnet/mapload/netcmd/p1_menu_chain/window_cursor；主树因
  terrain 窗在途 render_terrain_gpu_e0212 三 error 冻结树复核清零）。
- rustfmt 五文件 clean。
- 全量 `cargo test --workspace --no-fail-fast`（冻结树）：红集=[e0130
  在档漂移红（散文件 33↔36，E-0130 重登记循环归属）]，零新红（详见台账
  尾部验证记录）。

## 未决项/沿留

1. **Live 观测**：本机禁跑（2026-11-13 用户令现行）——LiveObservation 真实
   采集归他机/用户；宿主永无注入面（设计即纪律）。
2. **世界模拟本体/JASS tick 执行**：Pending（E-0231 未决①=下一取证面）；
   单位移动/寻路/战斗/AI Unsupported——本班零实现零钩子。
3. **速度分子/分母写方**（E-0231 未决⑨）：调用方显式给值契约保持；分母零
   =结构化拒绝（AdvanceBlocked/WorldFrameBlocked 双口径）。
4. **entity_store/world_entities 晋升 lib**：归后续消费班（含前缀改写）。
5. **tick_runtime_e0231 适配层迁移**（`#[path]` 双编译→`war3::` 直用，仿
   worldclock 先例）：归其归属窗，双编译现形态零警可用。
6. **menu_preview 接线**（plan-runtimehost §接线请求④）：归其归属窗
   （bin 侧）。
7. 下一处未闭合接缝盘点见「接缝巡检」节。
