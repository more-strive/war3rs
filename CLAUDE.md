# 开发入口

开始任何工作前必须读取并遵守根目录 `AGENTS.md`、`docs/PROJECT.md`、`docs/EVIDENCE.md`。每个窗口都须使用相关 REA 原始结果与原版资源解析数据建立依赖。禁止视觉模型。文档和记忆仅记录当前规范、原版证据及当前任务状态。

EVIDENCE 索引行只登记枚举与引用 token（列字数纪律见 `docs/EVIDENCE.md`「登记格式」），刀面/验证/事实叙事一律写详情档；违规 `war3rs.ps1 test` 即红（回归锁 `crates/war3/tests/evidence_index_format.rs`）。

多窗共享同一工作树：每窗只提交自己的改动，禁止跨窗口提交；commit 前必须 `git diff --cached --stat` 硬校验暂存清单。细则见 `docs/COLLABORATION.md`。
