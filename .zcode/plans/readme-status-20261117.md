# README 当前状态同步（2026-11-17）

- 目标：修正 README 的“空库、无游戏入口”陈旧描述，说明现有实现、可玩性边界与实际工程入口。
- 证据 ID：引用既有 E-0244（菜单鼠标）、E-0211/E-0231（脚本与世界链）、E-0249/E-0250（场景/移动取证）；纯文档更改，无新增行为证据或 REA job。
- 资源/REA 依赖：消费 docs/matrix.md、docs/TRACKS.md、ev-menu-mouse-20261117 与 ev-script-bootstrap-20261117 任务记录；核对 Cargo.toml、war3rs.ps1、war3rs.sh 和现有 bin 源码。沿用本会话已复核的 War3.exe/Game.dll 基准哈希，不运行原版程序。
- 实现范围：仅 README.md 与本任务档；更新状态快照、首批菜单交互边界、真实地图 main 受阻、程序入口、可选 feature 范围、预览打包与资产策略。
- 未决项：真实地图 main、场景整合、移动/寻路与全客户端验收沿原归属保留；README 快照不替代矩阵/证据详情。PROJECT.md 的初始基线文字本窗未改。
- 验证结果：文档内容与上述源码/任务记录人工交叉核对；`git diff --check` 通过，README 12 个本地链接均存在。本次不运行 test/build，不新增行为验证结论、不复用历史结果宣称当前门禁通过。
