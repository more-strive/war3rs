//! 适配层（`game_host`）：正式宿主模块唯一源=`crates/war3/src/runtime_host.rs`
//! （2026-11-14 运行宿主班晋升）；本文件仅 `#[path]` 引入+全量 re-export，
//! 既有 `game_host_chain_e0212_e0209` 套件零语义改动消费正式模块。
//!
//! lib.rs 接线（集成窗口归属）后：本文件可一行改
//! `pub use war3::runtime_host::*;`，或删除本文件并令套件直用
//! `war3::runtime_host`（推荐后者——单源不再 `#[path]` 双编译；接线请求见
//! `.zcode/plans/plan-runtimehost-20261114.md`）。契约文档、行为与验收面
//! 全部在正式模块档头，本层零行为。

#[path = "../../src/runtime_host.rs"]
pub mod runtime_host;

pub use runtime_host::*;
