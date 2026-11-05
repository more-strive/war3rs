//! w3replay —— 录像文件格式（W3RP v1）与确定性回放校验
//!
//! 录像 = **命令流 + 哈希检查点**，不是逐帧画面。重放时在全新的 `World` 上按
//! 原 tick 顺序重新应用命令，再逐段比哈希——能精确指出"第几个 tick 开始对不上"。
//! 这是本项目最实用的调试杠杆：任何 bug 都能被钉到一个可复现的 tick 上。
//!
//! ## 文件布局（小端）
//!
//! ```text
//! magic "W3RP" | version u16 | tick_rate u32 | hash_every u32 | setup u8
//!              | start_hash u64 | slot_count u8 | [player u8, team u8, hero u32]*
//! 记录流：
//!   0x01 Checkpoint { tick u32, hash u64 }
//!   0x02 Order      { tick u32, player u8, seq u32, <w3proto::Order> }
//!   0x03 End        { tick u32, winner u8 (255 = 无), hash u64 }
//! 页脚：
//!   0xFE | order_count u32 | checkpoint_count u32 | fnv1a64(前面全部字节)
//! ```
//!
//! 记录流按 tick 单调不减；**同一 tick 内命令必须排在检查点之前**——检查点记的是
//! "这一步算完"的哈希，先比哈希再应用命令必然对不上。写入方（w3server）保证这点，
//! 读取方按此顺序消费；违反时回放会立即报分叉，不会静默跑偏。
//!
//! ## 三条纪律
//!
//! 1. **写入是流式的**：服务端跑几小时也不该把录像全攒在内存里；[`ReplayWriter`]
//!    直接落到 `Write`，边写边算校验和。
//! 2. **读取有硬上限**（[`MAX_REPLAY_BYTES`]）：绝不按文件头声明的长度预分配——
//!    录像虽小，也可能被人塞进一个 4 GiB 的假文件。
//! 3. **校验和覆盖整个文件**（末 8 字节自身除外）：改一个字节就会被拒，
//!    而不是"回放出一局似是而非的对局"。
//!
//! 命令的字节编码复用 [`w3proto::Order::encode_into`]——同一条指令在**网络上**
//! 与**录像里**是同一份编码，新增指令类型时只需改一处。
//!
//! 模块按职责分层（§4.1）：`model`（记录模型与错误词表）/ `writer`（流式写入）/
//! `reader`（解码与校验）/ `playback`（确定性重放）；`w3g` 为原版录像最小读取器
//! （4.3 回归前置）。公共 API 经 crate 根 re-export，路径不随分层漂移。

/// w3g（原版 Warcraft III 录像）最小读取器——4.3 原版录像回归前置，
/// 目前只出游戏初始化种子（GameStartRecord 0x19 内 RandomSeed）
pub mod w3g;

mod desync;
mod model;
mod playback;
mod reader;
mod writer;

#[cfg(test)]
mod testkit;

pub use desync::{
    diff, diff_w3g, DesyncReport, HashDivergence, OrderDiff, W3gActionDiff, W3gActionRecord,
    W3gDiffReport,
};
pub use model::{
    OrderRecord, Playback, Record, Replay, ReplayError, Setup, SlotInfo, MAGIC, MAX_RECORDS,
    MAX_REPLAY_BYTES, VERSION,
};
pub use writer::{ReplayHeader, ReplayWriter};
