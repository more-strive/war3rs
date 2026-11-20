# 多窗协作与提交纪律

多窗协作自 2026-11-17 起为**每窗独立 worktree**（各自检出+私有 index；用户裁决机制根治共享 index 陈旧化事故链）。**每窗只提交自己完成且已验证的改动，禁止任何形式的跨窗口提交。** 本文件为提交纪律唯一规范；AGENTS/CLAUDE/README 仅作入口指引。下文「每次提交流程」「共享 index 与提交通道」等共享树时期配方保留，适用于**主树操作**与**共享文档外科合并**。

## 原则

- 提交严格圈定本窗刀面；工作树中归属不明的改动一律当他窗在途处理：不碰、不 add、不代提交、不"顺手收尾"。
- 禁止 `git add -A` / `git add .` 及任何无圈定 add。

## 每窗 worktree 工作模式（2026-11-17 起）

背景：共享一树一 index 的同族事故 6+ 起复发（2026-11-17 233 件幽灵删除=共享 index 落后五提交×五窗全绕 index 提交无人收口）。机械根治=私有 index，共享 index 退出每窗日常操作。

### 开工配方
1. 从主树创建 `.worktrees/` 后执行 `git worktree add --detach .worktrees/w<N>`。将 `<N>` 替换为本窗编号。各窗有独立检出和私有 index。
2. 将 `.worktrees/w<N>/testdata` 建成指向主树 `testdata/` 的 Junction，共用同一份语料。拆工作树前按下方清理流程移除该链接。
3. 把 `CARGO_TARGET_DIR` 设为当前工作树内 `target/` 的绝对路径。主树的发布产物在 `dist/`。
4. 截图、诊断脚本、导出和临时日志放进主树 `.local/` 下的任务目录。`.worktrees/` 与 `.local/` 均已加入 `.gitignore`。证据正式入库和共享 REA 工具沿用各自约定。

### 收刀清理（强制）

- 每窗开工即记录 worktree 与 `CARGO_TARGET_DIR` 的绝对路径；新窗口的 target 固定在本窗 worktree 内。历史外置 target 由原创建窗口核对归属后清理。
- 清理是任务交付的一部分：本窗提交已落 main、验证结果已登记且无需继续调试后，先停止本窗启动的编译/预览进程，再清理本窗独占 target（包括外置目录），最后移除 worktree。暂停、阻塞、未合入提交或未提交改动须保留，并在任务记录注明保留原因与路径。
- 对 `.local/` 的本窗诊断保留复现所需的日志、样本和小结，并在任务记录注明路径。清理放大图等可从样本重建的中间文件和自有临时副本。
- 删除前核实绝对路径、目录归属及无其他窗口使用；禁止按 `war3rs-w*` / `target*` 通配符批量递归删除，禁止清理主树或他窗缓存。目录干净、提交已合入并不等于窗口已退出，不得据此代删他窗 worktree。
- 先检查本窗 `testdata` 确为 Junction，只移除链接本身（PowerShell `Remove-Item -LiteralPath <链接绝对路径>`，不得加 `-Recurse`），确认主树语料仍在；递归清理 target 前也须确认其内部无重解析点。然后切到主树以外的安全目录，执行 `git -C <主树> worktree remove <本窗绝对路径>`，不用 `--force`；被未跟踪文件挡住时先核归属，不强删。
- 主树 Git 操作前仍须运行 sentinel。用 `git worktree prune --dry-run --verbose` 核对后，`git worktree prune --verbose` 仅清失效登记；它不会删除仍存在的 worktree 或 target。收尾回读 `git worktree list` 与本窗目录/外置 target 不存在的检查结果，在最终回复说明清理完成或保留原因。

2026-11-18 维护记录：本次仅补协作清理规范，不涉及原版行为、资源或 REA 依赖，无需行为证据契约；验证采用文档 diff 检查与 worktree 清理结果，不宣称游戏测试通过。

### 窗内提交与落 main
- 窗内常规改动：`git add <本刀文件>` + `git commit -F <消息档>`——私有 index 他窗不可见，卷入通道天然消失；中文 message 仍走 -F 档（下文规则 5 不变）。
- 落 main：`git update-ref refs/heads/main HEAD <落前 main 值>`（CAS）；被抢先→在自己窗内 `git rebase refs/heads/main`（自动合并他窗行）→重试 CAS。
- 共享文档（EVIDENCE/TRACKS/详情档）行级增补：rebase 能自动合并相邻行；仅同线冲突才走下文外科/直造 blob 配方（hash-object 必带 `--no-filters`）。

### 主树与护栏
- 主树（war3rs/）保留为参考检出+testdata 源：任何窗口要在主树做 git 操作，先跑哨兵 `python -I scripts/window_stage.py sentinel --fix`。判据三态：`write-tree`==HEAD 树=干净；恰等某历史提交树=可证陈旧（index 零独有内容）→`--fix` 自动 reset 零损失；不匹配任何提交树=真实暂存意图→只报不动（他窗合法在途优先）。
- `.git/hooks/pre-commit`（装于共享 `.git`，覆盖所有 worktree）：暂存删除>40 的裸提交拒绝；确属本刀合法批量删除用 `--no-verify` 越过（近期历史合法峰值 29 件/03f06830；事故形态 233 件）。
- 手工 plumbing（commit-tree/update-ref 绕 index）落地后**必须**自跑一次 `sentinel --fix` 收口共享 index；window_stage `commit` 已在 `_post_commit_sync` 自动收口。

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

每窗提交**只含本窗开发内容、不碰其他窗口的内容**——除上述流程外，以下三条卷入通道一律封死（均为当日实证；2026-11-17 改制注：worktree 窗内裸 commit 作用于私有 index 不在此限，本节三条通道仍约束主树操作与一切共享 index 宿主）：

1. **通道 A：裸 `git commit`（提交整个共享 index）——禁止。** 共享 index 里随时可能挂着他窗的陈旧基点碎片（暂存删除已入库文件、复活已删文档、暂存旧版内容），裸 commit 会整批收走。**唯一合法通道 = `python -I scripts/window_stage.py commit`**（临时 index + plumbing + update-ref CAS，不触碰共享 index、不触碰他窗暂存态）；files changed 数必须回读核对，超出本刀清单即 `git show --stat` 核归属。
2. **通道 B：直接 hash-object 混有他窗改动的工作树文件——禁止。** 对共享文件（EVIDENCE.md/matrix.md/共用的详情档）构造提交内容时，从 `git show HEAD:path` 逐行构造「HEAD + 仅本窗增量」的 blob（逐行保留原行尾字节）；**只有**核对该文件工作树 diff 恰好只含本窗增量时，才允许 hash-object 工作树文件（2026-11-11 e0074.md 实证：他窗的行尾对齐改写经工作树 hash-object 被卷入提交）。
3. **通道 C：index 碎片被他窗收走——判据与处置。** 暂存态与 HEAD/用户决定**矛盾**（复活已删文件、回退已收口内容、陈旧基点的暂存删除/旧版回加）=碎片而非在途工作，经逐条对照 HEAD 核实后 `git reset`（mixed，保留工作树）清理，他窗未暂存的在途编辑零损失（2026-11-11 14:1x 实证：刚删文档被暂存复活，reset 后他窗 7 文件在途编辑完好）。他窗**合法**在途暂存（与其认领一致、未与 HEAD 矛盾）仍按原纪律不碰。

## 相邻共享面纪律

- 他窗编辑中的 crate 会瞬态破编译：轮询等待自愈，勿动他人文件救编译；提交态验证存疑（他窗在途改动可能造成假绿/假红）时，在主树 `.worktrees/` 下用冻结 worktree 隔离验证，指定该工作树自己的 target，用毕按开工配方清理。
- 验证结论只认 `./war3rs.ps1 test`/`build` 实际输出。
