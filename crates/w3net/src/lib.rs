//! w3net —— 传输层（M3）：长度前缀 TCP + 会话 + 20Hz 下发
//!
//! 职责边界：**只搬运 w3proto 的字节，不碰模拟语义**。线格式与传输解耦，
//! 换 QUIC / WebSocket 时本 crate 整个替换，`w3proto` 与 `w3server` 不动。
//!
//! 三条纪律（对应 ARCHITECTURE §5.6）：
//! 1. **玩家 id 由服务器分配**：`ClientMsg` 里根本没有玩家字段，客户端无法自称是别人；
//! 2. **慢客户端不反压模拟线程**：每连接有界队列 + `try_send`，满了就丢这一帧
//!    （全量关键帧自包含，丢旧不破坏一致性），丢帧数计入 [`Stats`]；
//! 3. **命令带 seq 交给对局层，由对局层在 tick 边界按 (player, seq) 统一应用**：
//!    网络乱序不影响模拟，两个服务器实例收到同批命令的不同排列不会分叉。
//!    seq 由服务器按连接自增（`ClientMsg` 里没有这个字段，客户端伪造不了），
//!    乱序/重复的 seq 由 `Match::submit_seq` 当场拒绝——定序契约不在传输层，
//!    换传输时不需要重新实现一遍。
//!
//! 线程模型：一个模拟任务（固定 20Hz）+ 每连接两个 I/O 任务（读/写），
//! 之间只通过有界 channel 交接——模拟线程从不 await 网络。
//!
//! # 构建图上的客户端隔离
//!
//! 服务端代码在 `server` 特性后面（默认开启），它才链接 `w3server`/`w3sim`。
//! 客户端一侧（`Client` + [`w3proto::ClientView`]）**不链接模拟核心**：
//!
//! ```toml
//! w3net = { path = "...", default-features = false }  # 只有客户端：无 w3server/w3sim
//! ```
//!
//! 这不是洁癖——"客户端进程里不存在权威世界"是反开图的地基，
//! 用 Cargo 特性把它变成构建期约束，比写在文档里可靠。

#![deny(unsafe_code)]

/// 每连接下行队列深度（帧）。满即丢帧，模拟线程绝不等待
pub const OUTBOX_DEPTH: usize = 8;

mod frame;

pub use frame::{read_frame, write_frame, MAX_FRAME};

mod client;

pub use client::{wait_snapshot, Client};

#[cfg(feature = "server")]
mod server;

#[cfg(feature = "server")]
pub use server::{
    run_blocking, run_blocking_with_sim, Control, Server, SlotLedger, Stats, SLOT_COUNT,
    SPECTATOR_COUNT,
};

/// 内网分配面（feature `intapi`，4.5 P1-a）：lobby → gs 的
/// `/health` + `/sessions`——见 `intapi` 模块文档
#[cfg(feature = "intapi")]
pub mod intapi;
