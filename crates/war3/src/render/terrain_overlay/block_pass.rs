//! E-0299 事实①的覆盖层逐块提交（`FUN_6f7374a0`）。
//!
//! `docs/evidence/e0299.md` 事实①②及 raw e0299d：读 `ctx+0x970` 位 2，
//! 按 `ctx+0x110/+0x114` 的有序可见块带读各块 `+0x64`。空槽先走
//! `FUN_6f7178d0`，重读非零时同帧走 `FUN_6f139620`。
//!
//! 宿主负责实际挂接，生成体没有返回句柄。带、旗和覆盖层源由调用方供给。
//! 生产端的可见块收集/六面视锥、门旗及实时失效触发见本刀任务记录。

use std::num::NonZeroU32;

/// `ctx+0x970` 覆盖层 pass 门位。
pub const CTX970_OVERLAY_PASS_BIT: u8 = 0x04;

/// `ctx+0x114[i]` 指向的块身份。同一块可在带内重复出现。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OverlayBlockId(pub u32);

/// 块 `+0x64` 的非零句柄。零槽以 `None` 表示。
pub type OverlayModelHandle = NonZeroU32;

/// 逐块 CModel 槽及生成、绘制出口。
pub trait OverlayBlockHost {
    fn handle(&self, block: OverlayBlockId) -> Option<OverlayModelHandle>;

    /// 装配该块。挂接成功时写该块的槽。
    fn generate(&mut self, block: OverlayBlockId);

    fn draw(&mut self, block: OverlayBlockId, handle: OverlayModelHandle);
}

/// `flags_970` 为旗字节，`visible_band` 同时提供有序带及其计数。
pub fn submit_overlay_blocks(
    flags_970: u8,
    visible_band: &[OverlayBlockId],
    host: &mut impl OverlayBlockHost,
) {
    if flags_970 & CTX970_OVERLAY_PASS_BIT == 0 || visible_band.is_empty() {
        return;
    }

    for &block in visible_band {
        if host.handle(block).is_none() {
            host.generate(block);
        }
        if let Some(handle) = host.handle(block) {
            host.draw(block, handle);
        }
    }
}
