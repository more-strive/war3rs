# JASS 编译器模块拆分

将 `script_runtime/compiler.rs` 的词法扫描、表达式发射和语句发射迁入三个内部模块。入口文件持有公开契约、编译单元、解析状态和共享发射逻辑。`game_client`、`war3_game` 和相关集成测试经 `#[path]` 复用同一份编译器。

已核对本机 `War3.exe` 与 `Game.dll` 的 SHA-256，均与 `docs/EVIDENCE.md` 的项目基准一致。沿用 [E-0211 增补 K](../../docs/evidence/e0211.md) 的词法 DFA、语法归约与节点代码生成证据，复核 [e0211k-c-codegen 原始输出](../../evidence/raw/out-20261114073723-e0211k-c-codegen-xrj6.json) 的 `normalized_result` 中 `FUN_6f7e9300`、`FUN_6f7e9920` 和 `FUN_6f7e9a50`。资源依赖为 [E-0211 K 摘要](../../evidence/summaries/e0211k-compilerchain.txt) §6 登记的 Booty Bay 三源语料 `common.j`、`blizzard.j`、`war3map.j`。整数到实数转换沿用 E-0211、E-0250 与 E-0328 的共用原语。寄存器游标重置点和界外构造沿用原有证据边界。

验收逐段比对公开声明与现有代码，核对指令字、发射顺序、符号编号、诊断和函数回滚路径。用项目脚本执行回归，确认两个客户端程序的编译入口，以及编译器、VM 与 TickExec 集成测试。

## 验证结果

- 2195 行的入口拆至 901 行，词法、表达式和语句模块分别为 266、593 和 452 行。Rustfmt 检查通过。逐段比对了拆分前的 2187 行源代码，保留各段实现，只调整模块声明、导入与跨模块可见性。见 `.local/compiler-modules-20261204/audit.log`。
- 独立 Rust 探针通过 `#[path]` 编译并运行了新入口。用 24 个合成输入和已有的原版 `common.j` 提取样本对照拆分前后的完整编译结果，指令流、符号表、函数表、界外诊断和错误均一致。`common.j` 样本发射 5478 个指令字。见 `.local/compiler-modules-20261204/comparison.log`。
- `./war3rs.ps1 test` 在共享构建目录和项目内独立构建目录均于编译阶段退出（101）。并行窗口的菜单变更涉及 `f64::from(u64)` 和已移走的 `map_path`，物品变更涉及 `CanAddProbes` 字段及调用签名。`cargo check -p war3` 也遇到这些编译错误。本轮全量和客户端集成回归待同步后补跑。见 `.local/compiler-modules-20261204/workspace.log` 和 `.local/compiler-modules-20261204/isolated-workspace.log`。
