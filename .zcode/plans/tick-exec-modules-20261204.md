# TickExec 模块拆分

目标是拆分 6193 行的 `script_runtime/tick_exec.rs`。范围包括执行状态、native 桥、VM 会话与定时器泵、事件发射、journal 与回放。兼容原 `script_runtime::tick_exec` 导出路径、native 接管优先级、参数和返回值、句柄与事件状态、journal 记录顺序。

基准 `War3.exe` 与 `Game.dll` 的本机 SHA-256 均已核对。依赖沿用 E-0211、E-0231、E-0253、E-0263、E-0269、E-0278、E-0292、E-0309、E-0327、E-0330 等原档中的 REA 及语料路径。本次范围为组织调整，既有未决项留在各证据档。

验收使用现有测试覆盖 JASS native 注册与拒绝、定时器调度和 fire、组与玩家枚举、事件与 journal 顺序、世界入口与 AI 执行。逐臂核对迁移前后的 native 名称和实现。

入口文件从 6193 行降至 644 行，新增 16 个按职责组织的子文件，最长 658 行。入口保留 `TickExecCore`、地址模块与公开重导出，子模块承载宿主访问、状态维护、对象记录、VM 执行、事件发射、journal 回放与九组 native 实现。

## 验证结果

- 静态比对核对 158 个迁移的 native 名称与分支体、21 个事件注册名及 57 项重导出。原接管链、Convert 守卫和拒绝回报已比对。
- `./war3rs.ps1 test` 退出码为 101。库单测 903 条通过。全库流程停在既有菜单测试 `menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand`，第 13 项实测非背景像素 4331，预期 4446。摘录见 `.local/tick-exec-modules-20261204/workspace-test-summary.log`。
- 最终源码的 `cargo check -p war3` 和 Rustfmt 检查通过。补跑 11 个定向集成测试套件共 125 条，全部通过。详见 `.local/tick-exec-modules-20261204/focused-test.log`。
