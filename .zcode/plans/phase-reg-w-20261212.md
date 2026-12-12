# PHASE-REG-W 任务记录（2026-12-12，菜单线·DOTA-START-W 移交验证欠账补偿窗）

## 目标

DOTA-START-W（e18adccc，菜单台账 R202）移交验证欠账清算：只补测试执行欠账（纯测试面，零产品行为改动）。
本窗唯一交付物＝欠账回归读数本身；不打包不 release（用户令 2026-12-12「不要重复打包占内存」维持）。

## 开工对账

- 基准哈希动前 sha256sum 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`。
- HEAD `ca64916b`（e18adccc 之上已落 COUNTDOWN-W R205／MENU-W12 R207／MENU-W13 R209／CAM-W R256／WSIM-W12 R257／WSIM-EV14 R258 等）。
- 三窗顺带补跑核验（查各窗任务记录验证节）：R205 跑过 lib `menuflow::` 148＋`glue::` 222＋同域九套件；R207/R209 各跑过 148/222＋`menu_chatroom_countdown_e0341`＋lan 系四套件——**三窗已各自验证其面，但 e18adccc 的欠账（其面回归＋新增单测）未被任何窗以「欠账清算」名义全量补跑**；本窗按任务书跑全量定向面确认零交叉回归。
- 现树他窗在途件（开工时点）：`bin/game_client/headless.rs`、`bin/game_client/windowed.rs`、`world_entry.rs`、`world_runtime/camera_fog/camera.rs`（M）＋`tests/battle_camera_fog_e0323.rs`（M）＋`tests/camera_tween_step_e0323.rs`（??）＝用户相机窗域，零触碰零卷入（menuflow 面零交集）。**班中追加观察**：并行窗在途件在班中扩容（`menuflow/lan/countdown.rs`／`menuflow/runtime.rs`／`menuflow/runtime/lan.rs`／`glue/cases/lmjoin_chatroom.rs`／`tests/menu_chatroom_countdown_e0341.rs`＝MENU-W14 注记窗域；`world_runtime/` 系＝WSIM-W13 域；`docs/EVIDENCE.md`/`TRACKS.md`＝收班窗域）——零触碰零卷入，读数时序口径见下节。
- 零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 欠账核实（①）

e18adccc 自述四项欠账（原提交信息＋任务记录「未做」节）：

1. **新增单测 5 个未执行、cfg(test) 目标未经编译**——本窗核实现存性：lib 面 5 个（`loading_hold.rs` 3：`first_frame_writes_timestamp_and_consumes_budget_once`／`wait_arm_arms_timer_then_expires_into_completion`／`idle_without_loading_runtime`；`menuflow/window/phase.rs` 2：`exit_chain_always_terminates`／`handoff_terminates_unhosted_but_holds_when_hosted`）＋bin 面 1 个（`bin/game_client/phase.rs` `window_source_reuses_handle_or_creates`；e18adccc 任务记录「未做」口径另计 `frame_exit_decision 1` 与 `window_source 1`——实为 window/phase.rs 两测即 frame_exit_decision 断言面＋bin phase.rs 一测）。
2. **触及域回归套件未跑**（menuflow:: lib、game_client_entry、loadchain_e0338、menu_lan_e0325 等）。
3. **修复后「点开始游戏→进游戏」链路未实跑**——运行期验收，须先解决 release 构建受阻（在档），不在本窗范围，维持移交。
4. **全量未跑**——多窗口令（2026-12-05）维持。

## 执行读数（②③，全部实际输出；Temp 通道＝测试 exe 拷 `%LOCALAPPDATA%\Temp\phase-reg-w-20261212\`、cwd=项目根）

编译：

- `cargo check -p war3 --lib`：EXIT=0（8.73s）。
- `cargo check -p war3 --bin game_client`：EXIT=0（8.05s）——**bin 产品面（非 test）零红**。
- `cargo test --lib --bin game_client --test×11 --no-run`：lib＋11 套件全编译绿；**bin test 目标编译红**（见红处置）。

lib 单测（war3-a61241ec35c402ed.exe）：

- `menuflow::` 全量：**148 passed；0 failed**（96.14s）＝任务书基线数现读一致，零交叉回归。
- `glue::` 全量：**222 passed；0 failed**（0.01s）＝基线数一致。
- `loading_hold::` 显式：**3/3**（idle_without_loading_runtime／wait_arm_arms_timer_then_expires_into_completion／first_frame_writes_timestamp_and_consumes_budget_once——e0271 case1/case2 模型＋`+0x1ec` 写站证据钉断言面全绿）。
- `menuflow::window::phase::` 显式：**2/2**（exit_chain_always_terminates／handoff_terminates_unhosted_but_holds_when_hosted——frame_exit_decision 断言面全绿）。

lan 系＋触及链套件（11 件逐件）：

| 套件 | 读数 | 耗时 |
|---|---|---|
| menu_lan_e0325 | 8/8 | 0.34s |
| menu_lan_ingame_e0325 | 5/5 | 0.22s |
| menu_lan_subscreen_e0331（menu_lan 系） | 19/19 | 13.26s |
| menu_lmload_e0338 | 5/5 | 0.00s |
| menu_lmload_savedgame_e0338 | 6/6 | 0.03s |
| menu_lmcreate_widgets_e0325 | 6/6 | 8.18s |
| menu_chatroom_teamsetup_e0321 | 6/6 | 4.09s |
| menu_chatroom_countdown_e0341（chatroom 系） | 7/7 | 0.07s（与 R209 读数一致） |
| menu_chat_hist_e0325 | 12/12 | 4.40s |
| game_client_entry（e18adccc 重构触及面：main.rs/phase.rs/world_build.rs 入口链） | 8/8 | 10.69s |
| loadchain_e0338（装载链） | 10/10 | 0.02s |

**零红、零回归**：lib 两域总数与基线一致，11 套件全绿；menuflow 面与相机窗在途件零交叉效应。

**读数时序口径（与并行窗在途件的隔离，机械对拍）**：lib＋11 套件测试件构建于 **17:40:28**（exe mtime）；menuflow 域在途件末次写入 17:41:57–17:42:49＝**晚于构建快照**，且改动性质经 git diff 核＝MENU-W14 注记级（doc 注释增补，零行为面）；world_runtime 域在途件（WSIM-W13 域，motion_walk.rs mtime 17:38:07）早于构建＝在编译件内，但其域不涉 `menuflow::`/`glue::` 过滤面与 lan 系套件断言面。读数对「e18adccc R202＋R205/R207/R209 已落库面」的零交叉回归结论成立；编译快照内可能含 WSIM-W13 行为面 WIP（其域、其窗自验），不影响本窗菜单面读数归属。

## 红处置（④）

**bin cfg(test) 目标编译红**（`cargo test --bin game_client --no-run`）：

```
crates\war3\src\bin\game_client\main.rs:679:17: error[E0425]: cannot find value `USAGE` in this scope
error: could not compile `war3` (bin "game_client" test) due to 1 previous error
```

定因（机械对拍实证，非三窗交叉引入）：

- e18adccc diff 明确删除行：`-use self::cli::{parse_args, parse_input_script, Args, USAGE};` → `+use self::cli::{parse_args, parse_input_script, Args};`——`USAGE` 自 main.rs 顶层作用域移除；
- 而 test 块 `exit_code_table_is_structured`（HEAD main.rs:665–679）`assert!(USAGE.contains("Exit codes"))` 留引（`use super::*` 取不到）；
- HEAD main.rs 工作树 clean（相机窗只动 headless.rs/windowed.rs），红为 HEAD 现文即红；bin 产品面 check EXIT=0——仅 cfg(test) 面受影响。
- **定性＝e18adccc 重构自身引入、被其「cfg(test) 目标未经编译」欠账掩盖的 test-face 编译回归**；本窗 src/ 零触碰纪律 ⇒ **登记移交不修**（修法一行：test 模块内 `use super::cli::USAGE;` 或恢复顶层 use 的 USAGE 项，归下一允许触碰 src/ 的窗）。

三窗交叉引入核：COUNTDOWN-W/MENU-W12/MENU-W13 触及面（lan/countdown/chatroom 注记）与本红零关联（main.rs 三窗零触碰，git log 佐证）；相机窗在途件与本红零关联（错误为 main.rs 名称解析，独立于 headless/windowed 改动）。

## 验证结果（汇总；全量未跑——多窗口令 2026-12-05 维持）

- 欠账 1（单测执行）：lib 面 5 个**全绿显式读数闭账**；bin 面 1 个**被 bin test 编译红阻断，随红移交顺延**。
- 欠账 2（回归套件）：menuflow:: 148＋glue:: 222＋lan 系 11 件**全绿闭账**（含 game_client_entry/loadchain_e0338 两条 e18adccc 点名链）。
- 欠账 3（运行期实跑）：不在本窗范围，维持移交（release 构建受阻在档，freetype-sys 指纹 dirty 恢复路径在 e18adccc 记录）。
- 欠账 4（全量）：多窗口令维持未跑。
- ③ 单测面补齐结论：**面齐全无缺**——lib 3+2 已存且绿、bin 1 已存被阻断；不新增测试断言，`crates/war3/tests/` 零写入。
- 用户令维持：不打包不 release；Temp 测试件已清理（可再生成）。

## 账目

- 本窗唯一落盘：`.zcode/plans/phase-reg-w-20261212.md`（本件，LF）。
- `crates/war3/src/`、`crates/war3/tests/`、EVIDENCE.md、TRACKS.md、menu 台账（menu-parity-ledger.md）零触碰——索引 token 与台账行归收班窗。
- 他窗在途件（相机窗域 M 件 4＋测试件 2、WSIM-EV14 系 evidence 未跟踪件）零触碰零卷入。

## 移交

1. **bin cfg(test) 编译红修复**（一行 use）＋`window_source_reuses_handle_or_creates` 执行——归下一允许触碰 `src/` 的窗（修后 `cargo test --bin game_client` 通道验证）。
2. DOTA-START-W 欠账 3（离屏驱动实跑验收，配方 `.local/dota-start-20261212/drive_dota.py`）＋倒计时 UI 面取证、装载屏呈现面——沿 e18adccc 记录「交接」节原样接转。
