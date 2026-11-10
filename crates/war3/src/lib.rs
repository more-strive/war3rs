//! war3.exe 完整还原——P0 骨架。
//!
//! 行为代码必须先有证据契约（docs/EVIDENCE.md）；当前唯一实现为
//! `mpq`：对原始归档的解析，测试即证据检查（AGENTS.md）。

pub mod fdf;
pub mod mpq;
