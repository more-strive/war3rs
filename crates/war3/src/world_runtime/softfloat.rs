//! 软浮点 ABI 族——**兼容转发壳**（2026-12-07 架构刀 R3）。
//!
//! 实现已整体迁至 [`crate::math::softfloat`]（**内容逐字不变**）；本文件只剩
//! `pub use` 转发，供既有 49 个消费方的 `world_runtime::softfloat::*` 路径继续
//! 解析。**新代码请直接引用 `crate::math::softfloat`。**
//!
//! 迁移原因：`render/vstream_station.rs` 消费 `soft_add`/`soft_mul`，使渲染层
//! 反向依赖世界层内部模块；中立算术原语不该由任一侧持有。
//!
//! 原模块文档留档：族来源＝E-0250 增补三消费（FUN_6f0527e0 家族位级转录；
//! 纯消费零新取证，2026-11-17）。全族＝**截断式软浮点**：尾数 24/25 位窗、
//! AND 截断无舍入位、变移位归一——跨机确定性算术族，无 IEEE RN（asm 全转录在
//! `evidence/parsers/_dump/e0250-c3/asm_6f05*.txt` 与 `_dump/e0250-d1/
//! asm_6f05*.txt`）。RCP 表 0x6f952fc0=1025×u32 共享词插值（asm `[EDX*4]`
//! 字粒度——摘要【一】「idx*8」步距读法系笔误，asm 为准）。勘误注（归 E-0250
//! 档）：sub 大值直胜门＝指数差 ≥23<<23（asm 比较数 0x0B800000=23<<23；摘要
//! 「184<<23」系 0x0B800000 误读）。

pub use crate::math::softfloat::*;
