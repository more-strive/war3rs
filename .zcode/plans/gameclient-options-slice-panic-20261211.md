# game_client 选项屏点击 panic（pump_batch 跨日志水位）2026-12-11

## 目标

普通启动常开默认（e7670c04）落地后用户实录：选项屏点「游戏性」（case 0x0）或「取消」（case 0x4）即崩——`thread 'main' panicked at crates\war3\src\menuflow\runtime.rs:1995: range start index 526 out of range for slice of length 385`（二次实录 658>375）。旧 120 帧预算 6 秒即退，活不到深点交互，故此前从未暴露。修至选项屏按钮可正常点击切屏。

## 证据 ID / 资源依赖

纯消费零新证：缺陷为本仓批尾泵自身水位误用，非原版行为面。既有证据消费维持不变：`LoadEntryRequested` 全仓唯一生产点＝Skirmish Play 路由面（`glue/screenmgr/route.rs` screen 5／case 0x0b，E-0229 面2＋e0212j 启动体）；Options Cancel→`DelayedWrite(3,2)`→switch 2（`delayed-options-0x180`）行为由实录日志 `SCREEN-SWITCHED from=3 to=2` 与既有 E-0121 case0x16/0x180 面佐证。零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读（panic 摘录取自本机自产 game_client 运行日志 `E:\tmp\game_client_plain{,2}.log`）。

## 根因

`pump_batch`（runtime.rs）内 1995 行以 `rt.log`（ActionEvent 流）的批前水位去切 `mgr.log`（ScreenEvent 流）。两本日志独立计数、长度互不蕴含——交互期鼠标事件使 ActionEvent 增长远快于 ScreenEvent，水位一旦超过 `mgr.log.len()`，批内任一 DelayedWrite 处理后再走到该扫描即 range-start 越界 panic。反向（rt.log 更短）时切片会扫进更早批次的事件，语义同样错误（陈旧 `LoadEntryRequested` 可被误重放，违背「一次 Play 恰一次装载请求」）。`mgr.log` 从不截短（全仓无 truncate/clear）；runtime.rs:458/1262 的 `log0` 均为 `mgr.log.len()` 自家水位，唯 1995 一处错用。

## 实现范围

- `crates/war3/src/menuflow/runtime.rs`：新增 `MenuRuntime::batch_mark()` 双水位单一源（`(rt.log.len(), mgr.log.len())`）；`pump_batch` 签名改收水位对并解构（`since` 沿 ActionEvent 批内边沿语义，`mgr_since` 专供 LoadEntryRequested 消费块）；1995 行改按 `mgr_since` 切 `mgr.log`。批内边沿语义不变。
- 调用方 9 处统一改走 `batch_mark()`：runtime.rs 3（键面 feed_face／文件列表双击／屏 11 ESC）、mouse.rs 2（consume_click／close_war3_dialog 回投）、测试 4（menuflow.rs 3＋campaign.rs 2，其中一处在同测试内两批）。
- `crates/war3/src/menuflow.rs`：新增回归测试 `options_click_after_action_log_growth_switches_without_cross_log_slice`——垫 600 条惰性 `ActionEvent::UiRefreshed` 复现「ActionEvent 水位远超 ScreenEvent」实录形态，选项屏 Cancel（case 0x4）分派＋批尾泵后断言切屏 2（修复前此态即 panic）。

## 验证结果

- `cargo test -p war3 --features render --lib menuflow`：131 passed / 6 failed——6 failed 全为 `e0325i-kbdraw-ev` 摘要字节钉既有红（钉 11,981 vs 盘上=HEAD 12,125，`evidence/` 本刀零改动可证，属他窗摘要/钉失配面，非本刀红）；本刀新增回归测试 passed。
- `cargo test -p war3 --features render --bin game_client`：8 passed / 0 failed。
- `cargo test -p war3 --features render --test game_client_entry`：8 passed / 0 failed。
- `cargo check -p war3 --features "render fontraster win32"`（package-milestone 编译组合）：Finished，零警告。
- 触及 4 件 `rustfmt --edition 2021 --check`：零 diff。
- 全量未跑（多窗口令 2026-12-05）。

## 未决项

- e0325i 摘要字节钉 6 红＝既有红，归属摘要/钉维护窗处置（本刀不碰他人面）。
