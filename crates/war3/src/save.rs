//! 存档线静态面 + 校验层（Game.dll 冻结档转录，E-0067/E-0076/E-0080/E-0081/
//! E-0082，勘误与收口对齐 E-0092）。
//!
//! 类链与虚表（E-0067 构造链 + E-0092 §4 RTTI 正名）：`CDataRecycler →
//! CDataStoreChunked → NetGameStore → CSaveGame`——CSaveGame 主虚表
//! （[`CSAVEGAME_VTABLE_VA`]，RTTI=`.?AVCSaveGame@@`）槽 0-3（及 7-10）与
//! 分块主表逐址相同实证零覆写衔接；存储层主虚表 `0x6f986410` RTTI 正名
//! **NetGameStore**（E-0067 所记「CDataStoreChunked 主表」0x6fa5d148 为基类表，
//! 事实面不变），前邻 5 槽小表 `0x6f9863f8` =
//! `TInstanceRecycler<NetGameStore::ChunkHeader>` 自身虚表——**8B 块头类型=
//! ChunkHeader 的 RTTI 直证**；NetGameStore 构造即拉起 TCP 传输栈
//! （FUN_6f878cb0 → FUN_6f161340，W32\OsTcp.cpp），存档与网络共用同一存储层。
//!
//! 写链（E-0082 §3 唯一性 + E-0092 落盘面收口）：CSaveGame 虚表**槽 13**
//! （thunk `FUN_6f2f2050`，字节级 `e9 rel32` → `FUN_6f2f2a80`，与 NetGameStore
//! 表槽 13 两表共享、零直接代码调用方）→ 块写入器（8B 块头 + 载荷）→
//! `FUN_6f878ec0`（纯 thunk）→ `FUN_6f879dd0`（锁 + `DAT_6fbf169c` AsyncFile
//! 上下文链走查 node+0xc==this、通知已绑才走）→ `FUN_6f878cc0` =
//! **ASYNCFILEOP 入队原语**（E-0092 事实①：≥0x30 节点 {+0x8=seq 桶键,
//! +0x10/+0x14=64 位文件偏移, +0x18=操作类型, +0x20=长度, +0x2C=buf}，按
//! (seq&7) 插 8 桶表）→ OsTcp 传输投递（FUN_6f164310/FUN_6f1642e0）→
//! **AsyncFile 工作者线程**（FUN_6f166c80：SetFilePointer(64 位偏移)+
//! WriteFile；IOCP/socket 变体在案）→ 完成回调入 +0xC0 完成链表。
//!
//! 会话层 = **静态链接 zlib 1.1.4**（E-0081 四线实锚：deflateInit2_/
//! inflateInit2_ 全签名 + 版本串 "1.1.4" + 错误码族 + z_stream 尺寸 0x38）；
//! 流态三迁 0x2a→0x71→0x29a 与 "stream error"/"buffer error" 串归位 zlib
//! 内部机制（E-0080）。存档 = deflate 压缩流 + 8B 块头 + 按文件偏移写出
//! （+0x210/+0x214 = **64 位文件偏移（字节）**——E-0080「位寻址流」口径经
//! E-0092 §3 工作者侧 SetFilePointer 实锚勘误；进位算术不变）。
//!
//! **未证处不实现**（存档线在案未决，E-0092 未决族）：
//! - 校验源 `FUN_6f2f1fc0` 的被哈希域（双 crc32 查询在案，EDX 来源未开——
//!   E-0092 未决②）——块头校验只实现折叠公式 `(crc>>16)^crc`；
//! - AsyncFile ctx 键域双读法张力（E-0092 未决①）、工作者节点字段错位一跳
//!   （未决③）、OsNet 未开面（未决④⑤⑥）；
//! - zlib codec 本体（E-0081：可按 zlib 1.1.4 公开源码转写对拍，后续刀）；
//! - CSaveGame 槽 4/5、17-19、21-24、26-29 逐件语义名、槽 16/20/25 非代码
//!   条目语义、回调对语义（E-0076 未决）。

// ===== 子模块（2026-11-14 规范一致性重构续班拆出；crate::save::* 经 re-export 路径零变） =====

pub mod anchors;
pub mod content;
pub mod format;
pub mod read;
pub mod write;

pub use anchors::*;
pub use content::*;
pub use format::*;
pub use read::*;
pub use write::*;
