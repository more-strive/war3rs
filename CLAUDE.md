# 开发入口

开始任何工作前必须读取并遵守根目录 `AGENTS.md`、`docs/PROJECT.md`、`docs/EVIDENCE.md`。每个窗口都须使用相关 REA 原始结果与原版资源解析数据建立依赖。禁止视觉模型。文档和记忆仅记录当前规范、原版证据及当前任务状态。

EVIDENCE 索引行只登记枚举与引用 token（列字数纪律见 `docs/EVIDENCE.md`「登记格式」），刀面/验证/事实叙事一律写详情档；违规 `war3rs.ps1 test` 即红（回归锁 `crates/war3/tests/evidence_index_format.rs`）。

多窗口开发期间不跑全量（`./war3rs.ps1 test`／`build`、`cargo test --workspace` 等整树全量门，隔离树上同样不跑）：每刀只跑定向套件（本刀新套件＋同域回归）与触及面的 `cargo check`，任务记录如实注明「全量未跑（多窗口令）」。令文见根目录 `AGENTS.md`（2026-12-05 用户令）。

执行台/仿真 bench（uc_emu32/unicorn 类）必须带内存护栏：禁止对体未 dump 的复杂链（rehash、递归 grow、未知循环界）直接全量真链执行——先分段小向量试探；跑法分段单实例（每段独立进程＋独立输出文件）；跑前查 commit 余量（FreeVirtualMemory<10GB 不开跑）。`max_insns` 兜不住 unicorn 内部 TB 增长（内存爆炸先于指令预算，曾实测单进程 84.86GB 打满全机、三次整机重启）。令文见根目录 `AGENTS.md`（2026-12-10 用户令），根因与配方详见项目记忆「自动轮批防打崩令」。

多窗共享同一工作树：每窗只提交自己的改动，禁止跨窗口提交；commit 前必须 `git diff --cached --stat` 硬校验暂存清单。细则见 `docs/COLLABORATION.md`。
