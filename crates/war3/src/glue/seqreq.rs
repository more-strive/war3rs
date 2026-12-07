//! 兼容别名（2026-12-07 架构刀 R2）。
//!
//! 序列请求／队列原语已迁至 crate 顶层 [`crate::seqreq`]。原因＝消费方含
//! `world_runtime`/`script_runtime`，原落点使模拟层反向依赖 UI 容器层 `glue`。
//!
//! 本文件只保留路径兼容（外部路径 `war3::glue::seqreq::*` 仍可用），源码消费方
//! 已改指 `crate::seqreq`；**下一刀删除本文件**（见
//! `.zcode/plans/refactor-arch-20261207.md` R2 第二刀）。

pub use crate::seqreq::*;
