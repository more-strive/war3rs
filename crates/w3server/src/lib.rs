//! w3server —— 对局会话（M3 v0，无传输）
//!
//! 职责（ARCHITECTURE §5.6 下行设计）：
//! 1. **命令校验**：玩家只能指挥**自己**的英雄（所有权 + 模拟层存在性/存活/越界）；
//! 2. **tick 驱动**：固定步长推进 w3sim；
//! 3. **可见性过滤（迷雾 v1）**：每玩家快照只含其**队伍**视野内的实体——
//!    这同时就是带宽治理（迷雾天然砍掉大部分实体）；
//! 4. **录像**：命令流落盘（`replay`），可完整重放复现对局。
//!
//! 传输（WebSocket/TCP）下一轮接入：本 crate 的输出是"每玩家消息队列"，
//! 换任何传输都只是搬运 [`session::Match::drain`] 的内容，线格式与过滤逻辑不变。
//!
//! 模块划分：
//! - [`session`]：Match 编排（受理/定序 → tick → diff 下发 → 录像）
//! - [`view`]：迷雾投影（可见集合、残影台账、事件脱敏——世界 → 下发口径的唯一变换点）
//! - [`audit`]：泄漏校验器（几何 oracle；测试、CI 与 `w3cli sim` 共用）
//! - [`wire`]：拒绝码与 i16↔f32 量化换算（服务器是唯一换算点）
//! - [`bots`]：服务端机器人（无头对局/测试用）

pub mod audit;
pub mod bots;
pub mod session;
pub mod view;
mod wire;

pub use audit::{verify_snapshot_visibility, Leak, LeakKind, ViewAudit};
pub use session::{
    Match, Pump, RecordedOrder, SessionSlots, Slot, SlotInfo, SyntheticPump, TickProbe, TickStats,
    CONTROL_NONE, CONTROL_USER, SLOT_STATE_EMPTY, SLOT_STATE_LEFT, SLOT_STATE_PLAYING, VM_SLOTS,
};
pub use view::event_ids;
pub use wire::{apply_error_code, order_from_wire, order_to_wire, Reject};

/// 对外暴露模拟层的指令与错误类型（传输层/工具不必直接依赖 w3sim）
pub use w3sim::{ApplyError, Order as SimOrder};

/// 不可见实体的 id 脱敏占位（0 不对应任何真实实体：id 从 1 起分配）
pub const UNKNOWN_ENTITY: EntityId = 0;

/// 每玩家待发帧上限（32 tick = 1.6 s @20Hz）。超出即丢最旧，防慢客户端拖爆内存
pub const MAX_QUEUED_FRAMES: usize = 32;

/// 关键帧周期（100 tick = 5 s @20Hz）：周期性全量重同步，兜住任何漏帧
pub const KEYFRAME_INTERVAL: Tick = 100;

/// 生效期拒绝记录最多保留几条（计数另外统计，不受此限）
pub const APPLY_ERROR_KEEP: usize = 64;

/// 每玩家每 tick 可生效的命令条数上限（64 条 × 20Hz = 1280/s，远超人类操作）。
/// 没有这道闸，一个客户端在 50 ms 内塞几千条命令就能让 tick 超时
pub const MAX_ORDERS_PER_TICK: usize = 64;

/// 录像里哈希检查点的间隔（20 tick = 1 s @20Hz）。
///
/// 记太密浪费（每点 12 字节），太疏定位不准；1 s 粒度足够把 bug 缩小到
/// 二十个 tick 内，再按需用 [`session::Match::set_hash_checkpoints`] 调成逐 tick 复现。
pub const HASH_CHECKPOINT_EVERY: Tick = 20;

/// 内存里最多攒多少条录像命令（100 万条 ≈ 24 MB）。
/// 超出即停止记录并标记——宁可交出一份"明确不完整"的录像，
/// 也不要让一个刷包的客户端把服务器内存吃光
pub const MAX_RECORDED_ORDERS: usize = 1_000_000;

use w3proto::{EntityId, Tick};
