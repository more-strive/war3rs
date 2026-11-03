# war3rs 项目约定（每个会话自动加载）

规范正文在 **ARCHITECTURE.md**，动手前先读相关章节；架构决策记录在 docs/adr/。
此处只列最容易踩的硬规则，细节以规范为准：

- **文件体量**（§4.1）：软目标 ≤500 行，硬上限 800 行。超限按**职责**拆模块
 （一个命令域/一个关注点一个文件），不按行数机械切割；测试随模块走
 （`foo.rs` + `foo/tests.rs`）；crate 根只做声明/门面/分发。
 守门测试 `w3cli/tests/file_size_limit.rs` 随 `cargo test --workspace` 执行，
 豁免表只减不增，新文件一律不进表。
- **确定性**（§5.5）：模拟代码禁用超越函数（clippy disallowed-methods 拒绝）、
 固定 id 序遍历、FNV-1a 逐 tick 哈希；墙钟只进报告不进模拟。
- **CI 未启用**：门禁 = 本地 `cargo fmt --all` + `cargo clippy --workspace
  --all-targets -- -D warnings` + `cargo test --workspace`，提交前跑全。
- 公共 API 走 crate 根 re-export 保持路径稳定；w3render/w3game 等 client 侧
  crate 不得依赖 w3sim/w3server（构建图物理隔离，勿"顺手"加依赖）。
