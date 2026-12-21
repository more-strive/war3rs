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
//! 写链（E-0082 §3 唯一性 + E-0092 落盘面收口 + 增补取证注记 2026-12-21 勘正）：
//! CSaveGame 虚表**槽 13**
//! （thunk `FUN_6f2f2050`，字节级 `e9 rel32` → `FUN_6f2f2a80`，与 NetGameStore
//! 表槽 13 两表共享、零直接代码调用方）→ 块写入器（8B 块头 + 载荷）→
//! `FUN_6f878ec0`（纯 thunk）→ `FUN_6f879dd0`（锁 + `DAT_6fbf169c` AsyncFile
//! 上下文链走查 `ECX=键 id`——`[session+0x100]` 绑定域承载、`cmp [x+0xC]==键
//! id` 命中，**键 id 非会话指针**〔增补结论①勘正「node+0xc==this」旧读法〕、
//! 通知已绑才走）→ `FUN_6f878cc0` =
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
//! **未证处不实现**（存档线在案未决族；E-0092 未决①-⑥已经增补取证注记
//! 2026-12-21 六面收口，勘正结论逐条落在 [`write`] 契约注释）：
//! - 块头双校验被哈希域已定案（增补结论②：crc1=crc32(块头 8B·+4 槽清零
//!   参与)、crc2=crc32(载荷·len=[src+0xC])、fold16 在调用方）——模型仍承载
//!   crc32(载荷) 双槽，行为面勘正（按真域计算）待后续写码刀；
//! - 沿留余项（增补注记原样）：+0x54 计数器宽度张力、`FUN_6f879b00`
//!   own-body 逐句、`FUN_6f174fd0`/`FUN_6f156110` own-body、vt+0x24/vt+0x14
//!   槽实现体、运行期时序（他机）；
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
