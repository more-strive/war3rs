//! w3game —— 客户端壳：把网络连接、画面与输入组装成可玩的客户端
//!
//! 职责边界（ARCHITECTURE §4 / §5.7）：**只做组合，不发明新语义**——
//! 传输在 [`w3net`]，协议与视图合并在 [`w3proto`]，渲染与输入在 [`w3render`]，
//! 本 crate 把它们接成两个成品：
//!
//! - 人操窗口客户端：[`window::run_watch`]（bevy 上屏，`window` 特性）
//! - 无头 bot 客户端：[`bot::run_headless`]（CI / 冒烟用，与窗口版共用全部协议件）
//!
//! # 构建图上的客户端隔离
//!
//! 本 crate **不依赖 w3sim / w3server / w3jassvm**——客户端进程里不存在权威
//! 世界，这是反开图的地基。w3net 以 `default-features = false` 引入（不带
//! server 特性），CI 的 client-isolation 作业用 `cargo tree` 钉死这条线。
//!
//! 服务端当前跑自制"单路 3v3"竞技场，协议尚无地图下发消息，所以客户端
//! 地形是 [`terrain`] 里一份**手工同步的几何副本**（生成同坐标系 w3e），
//! 与 `w3sim::arena::single_lane_3v3` 的一致性靠锚点采样测试锁住；
//! 服务端接真图对局后，这里改为读图文件的 w3e，副本即退役。
//!
//! # 线程模型
//!
//! tokio 在 [`bridge`] 的后台线程，窗口 / 主循环在调用线程，两者只通过
//! `std::sync::mpsc` 交接（下行帧 / 上行命令）——渲染层因此完全不知道
//! 网络的存在，也就不会有人"顺手在网络回调里改一下世界"。

#![deny(unsafe_code)]

pub mod bot;
pub mod bridge;
pub mod latency;
pub mod terrain;

/// 出声面（`audio` 特性，轨道⑨ A2）：样本 → rodio → 系统混音器。
/// 默认关——无音频设备的环境零编译负担，缺席 = 窗口静默无声。
#[cfg(feature = "audio")]
pub mod audio;

pub use bot::{bot_order, run_headless, ClientMode};
pub use bridge::{LinkStatus, NetBridge, ReconnectPolicy, SessionMeta};
pub use latency::{LatencyLog, LatencyReport};
pub use terrain::single_lane_3v3;

#[cfg(feature = "window")]
pub mod window;
