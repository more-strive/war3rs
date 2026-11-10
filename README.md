# war3rs

以原版 war3.exe 为唯一目标重新立项：完整还原功能、UI、操作及全部细节，客户端验收后再考虑服务端。只使用 REA 和原始文件解析数据，不使用视觉模型。现有实现全部待重新核验。

开发入口：[AGENTS.md](AGENTS.md)；立项：[docs/PROJECT.md](docs/PROJECT.md)；证据：[docs/EVIDENCE.md](docs/EVIDENCE.md)。`docs/old/` 仅为历史资料。

日常只保留三个入口（PowerShell）：

```powershell
./project.ps1 test
./project.ps1 build
./project.ps1 package
```

测试与编译只针对新工程 crate（当前仅 war3 骨架），不能代表原版一致性验收。当前尚无经重新核验的独立游戏入口，因此打包明确拒绝生成冒充成品的安装包。旧代码（crates/ 下 18 个 crate）已于重新立项时整体删除，考古回 git 历史；它不是新项目操作入口，也不代表任何还原完成度。
