//! 适配层（`game_host`）：正式宿主模块唯一源=`crates/war3/src/runtime_host.rs`
//! （2026-11-14 运行宿主班晋升；同日运行时装配班完成 lib.rs 接线——本文件按
//! plan-runtimehost-20261114.md §接线请求 2a 改一行 re-export，`#[path]`
//! 双编译退场）。既有 `game_host_chain_e0212_e0209` 套件零语义改动消费正式
//! 模块；契约文档、行为与验收面全部在正式模块档头，本层零行为。

pub use war3::runtime_host::*;
