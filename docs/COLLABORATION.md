# 多窗协作与提交纪律

多窗口共享同一工作树（同 main、无 worktree）。**每窗只提交自己完成且已验证的改动，禁止任何形式的跨窗口提交。** 本文件为提交纪律唯一规范；AGENTS/CLAUDE/README 仅作入口指引。

## 原则

- 提交严格圈定本窗刀面；工作树中归属不明的改动一律当他窗在途处理：不碰、不 add、不代提交、不"顺手收尾"。
- 禁止 `git add -A` / `git add .` 及任何无圈定 add。

## 每次提交流程

1. **add 前核归属**：逐文件确认 `git status` 中每个条目归本窗；归属不明先用 `git log -- <file>` 与内容核实，仍不明则不碰。
2. **共享文件外科式暂存**（docs 登记、Cargo.toml 等混入他窗改动时）：`git diff > 仓库根临时文件` 导出（保持二进制，防 Windows 文本管道 LF→CRLF 毁 patch）→ 按 hunk 过滤自有段 → 修正 diff 头计数 → `git apply --cached`；hunk 过滤无法隔离（同 hunk 邻行、他窗新冒行、一文件分多刀）时，以 `git hash-object -w` + `git update-index --cacheinfo` 用「HEAD 内容 + 仅自有增量」直造 index。暂存后 `git diff --cached -- <文件>` 逐行过目，任何一行非本窗内容即 `git restore --staged` 重来。
3. **commit 前硬校验**：最后一次 `git diff --cached --stat`，文件清单与本刀预期严格一致（多一个都不行）才提交。`git commit` 无路径参数提交的是整个共享 index，他窗在途 add 会被整批卷入（2026-11-10 `1d3ac12` 实证，卷入他窗 9 文件 + matrix.md）。
4. **commit 输出回读**：`[main <hash>]` 行与 files changed 数必读；数超预期立即 `git show --stat` 核归属再定动作。
5. **中文 message** 一律 `git commit -F <UTF-8 临时文件>`（用毕即删），防 Git Bash `-m` GBK 乱码入库。

## 卷入事故处理（先核归属，再动手）

- 他窗内容随我刀入库：`git show --stat` 核归属。若卷入的是对方**已收口完整成品**（登记条目闭合、验证在案）→ 干净退场：不回滚、不 amend、不 reset（他窗可能已基于该 HEAD 作业），留对方 `git log` 自见。
- 本窗未提交半刀被卷进他窗提交：对 HEAD `git diff -- <file>` 看剩余差异，只撤未提交增量、恢复成 HEAD 版本；禁止凭记忆重建"编辑前原文"（会回滚过深，删掉已入库内容）。
- 本窗成品被他窗**规范代提交**（提交信息完整记录本窗刀面与验证结果）→ 核毕干净退场：不重复提交、不 revert；仅"部分卷入混提交"才需按上一条恢复。判别标准＝提交信息是否完整记录本窗刀面与验证。

## 共享 index 与提交通道（2026-11-11 增补：三条卷入通道全封死）

每窗提交**只含本窗开发内容、不碰其他窗口的内容**——除上述流程外，以下三条卷入通道一律封死（均为当日实证）：

1. **通道 A：裸 `git commit`（提交整个共享 index）——禁止。** 共享 index 里随时可能挂着他窗的陈旧基点碎片（暂存删除已入库文件、复活已删文档、暂存旧版内容），裸 commit 会整批收走。**唯一合法通道 = `python -I scripts/window_stage.py commit`**（临时 index + plumbing + update-ref CAS，不触碰共享 index、不触碰他窗暂存态）；files changed 数必须回读核对，超出本刀清单即 `git show --stat` 核归属。
2. **通道 B：直接 hash-object 混有他窗改动的工作树文件——禁止。** 对共享文件（EVIDENCE.md/matrix.md/共用的详情档）构造提交内容时，从 `git show HEAD:path` 逐行构造「HEAD + 仅本窗增量」的 blob（逐行保留原行尾字节）；**只有**核对该文件工作树 diff 恰好只含本窗增量时，才允许 hash-object 工作树文件（2026-11-11 e0074.md 实证：他窗的行尾对齐改写经工作树 hash-object 被卷入提交）。
3. **通道 C：index 碎片被他窗收走——判据与处置。** 暂存态与 HEAD/用户决定**矛盾**（复活已删文件、回退已收口内容、陈旧基点的暂存删除/旧版回加）=碎片而非在途工作，经逐条对照 HEAD 核实后 `git reset`（mixed，保留工作树）清理，他窗未暂存的在途编辑零损失（2026-11-11 14:1x 实证：刚删文档被暂存复活，reset 后他窗 7 文件在途编辑完好）。他窗**合法**在途暂存（与其认领一致、未与 HEAD 矛盾）仍按原纪律不碰。

## 相邻共享面纪律

- 他窗编辑中的 crate 会瞬态破编译：轮询等待自愈，勿动他人文件救编译；提交态验证存疑（他窗在途改动可能造成假绿/假红）时，用冻结 worktree（`git worktree add --detach <临时目录> <基>`，用毕 remove，勿共享主树 target）隔离验证。
- 验证结论只认 `./war3rs.ps1 test`/`build` 实际输出。
