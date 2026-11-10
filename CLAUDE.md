# 开发入口

开始任何工作前必须读取并遵守根目录 `AGENTS.md`、`docs/PROJECT.md`、`docs/EVIDENCE.md`。每个窗口都须使用相关 REA 原始结果与原版资源解析数据建立依赖。禁止视觉模型。文档和记忆仅记录当前规范、原版证据及当前任务状态。

多窗共享同一工作树：每窗只提交自己的改动，禁止跨窗口提交；commit 前必须 `git diff --cached --stat` 硬校验暂存清单。细则见 `docs/COLLABORATION.md`。
