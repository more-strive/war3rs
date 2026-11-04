//! w3cli 库面（命令实现与集成测试共享）：serve --map 的脚本对局组装
//! （ADR-0010）与 replay 的脚本局重放驱动器。binary 侧经 `w3cli::serve`
//! / `w3cli::replay` 调用同一份实现（装载链/泵/槽位布局单一来源）。

pub mod replay;
pub mod serve;
