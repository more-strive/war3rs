//! 帧体标志位常量（`flags_c`／原版 this+0xb0 的位掩码；E-0216 ①）。
//!
//! 2026-12-07 架构刀 R1：自 `render::frameui` 迁入。原因＝本常量属 UI 数据契约，
//! 被无 `render` 门的 `glue`/`menuflow` 消费，留在 GPU 层使 `render` 名义可选、
//! 实际必选（`glue/evtrt/realmselect` 的编译期常量即穿孔点）。**纯位移，值不变**；
//! `render::frameui` 保留 `pub use` 兼容旧路径，本刀不改任何消费方语义。

/// 槽9 守卫可见位掩码（this+0xb0 `&3`；E-0216 ①/E-0094 对合；极性见
/// `render::frameui` 模块文档选型 1）。
pub const SLOT9_GUARD_VISIBLE_MASK: u32 = 3;
/// 槽9 守卫附加位（this+0xb0 `&0x20`；E-0216 ①）。
pub const SLOT9_GUARD_EXTRA_MASK: u32 = 0x20;
