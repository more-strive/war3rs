# war3rs

以原版 war3.exe 为唯一目标从零开发：完整还原功能、UI、操作及全部细节，客户端验收后再考虑服务端。只使用 REA 和原始文件解析数据，不使用视觉模型。

当前为 **0.1.0 初始骨架**：仅有 `crates/war3` 空库，无游戏入口及已还原功能。架构按取证结果建立。

开发入口：[AGENTS.md](AGENTS.md)；立项：[docs/PROJECT.md](docs/PROJECT.md)；证据索引：[docs/EVIDENCE.md](docs/EVIDENCE.md)（条目详情 [docs/evidence/](docs/evidence/)）；多窗提交纪律：[docs/COLLABORATION.md](docs/COLLABORATION.md)；证据库（REA 原始输出/解析产物，git 管理）：[evidence/](evidence/README.md)。

多窗口并行开发共享同一工作树：每窗只提交自己完成且已验证的改动，禁止跨窗口提交；commit 前以 `git diff --cached --stat` 硬校验暂存清单。

日常只保留三个入口，Windows 用 PowerShell、macOS/Linux 用 shell（两者等价转发同一组 cargo 命令）：

```powershell
./war3rs.ps1 test
./war3rs.ps1 build
./war3rs.ps1 package
```

```bash
./war3rs.sh test
./war3rs.sh build
./war3rs.sh package
```

`war3rs.sh` 依赖执行位；新 clone 后首次使用先 `chmod +x war3rs.sh`（或以 `sh war3rs.sh` 调用）。

测试与编译只针对新工程 crate（当前仅 war3 骨架），不能代表原版一致性验收。当前尚无经重新核验的独立游戏入口，因此打包明确拒绝生成冒充成品的安装包。
