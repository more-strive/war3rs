//! w3cli 库面（命令实现与集成测试共享）：目前只有 serve --map 的
//! 脚本对局组装（ADR-0010）。binary 侧经 `w3cli::serve::…` 调用同一份
//! 实现（装载链/泵/槽位布局单一来源）。

pub mod serve;
