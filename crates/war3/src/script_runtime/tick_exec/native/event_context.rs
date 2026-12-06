//! 触发器回调上下文的读取 native。

use crate::script_runtime::stream_vm::{NativeUnsupported, Slot};
use crate::script_runtime::tick_exec::CtxSlot3;
use crate::script_runtime::trigger_events;

use super::{handle_slot, unsupported, TickExecCore};

impl TickExecCore {
    pub(super) fn call_event_context(&self, name: &str) -> Option<Result<Slot, NativeUnsupported>> {
        Some(match name {
            // FUN_6f1e5e10：fire 核事件源读面（E-0263 §5——FUN_6f245080 内
            // FUN_6f2651d0(source,1) 源句柄注册=GetTriggerUnit 族底座）。
            // 产品=读 fire 窗口事件源槽 [`TickExecCore::ctx_event_source`]；
            // 无 fire 上下文=引擎读事件 ctx 缺席面未取证=结构化拒（不猜
            // 缺席返回值）。GetDyingUnit/GetKillingUnit（0x6f1e2110/0x6f1e2dc0）
            // 实现体未取证=沿 catch-all 结构化拒（击杀源对 FUN_6f67b560
            // [evt+0x2c/0x30] 填充锚在档、读侧体未逐——沿留）。
            "GetTriggerUnit" => match self.ctx_event_source {
                Some(h) => Ok(handle_slot(h)),
                None => Err(unsupported(
                    name,
                    "fire 事件源槽缺席（CScriptEvent ctx 生命周期=fire 核窗口——FUN_6f2662e0 回收位）",
                    trigger_events::va_e0263::FN_FIRE_CORE,
                )),
            },
            // GetTrainedUnit 0x6f1e5b70/GetSoldUnit 0x6f1e4b60（E-0269 §8
            // 字节直读 48B×2）：CALL 0x6f1e5d90 取当前键→+0x80200→减段键
            // {Trained:0x80222=EVENT_PLAYER_UNIT_TRAIN_FINISH〔与 melee 测试
            // TRAIN_FINISH=34→0x80222 互证〕/Sold:0x8030d}→JZ 匹配臂→
            // 解析返源单位；**不匹配臂→0**（非结构化拒——asm 明确返 0）。
            "GetTrainedUnit" => Ok(handle_slot(
                match (self.ctx_event_key, self.ctx_event_source) {
                    (Some(0x80222), Some(h)) => h,
                    _ => 0,
                },
            )),
            "GetSoldUnit" => Ok(handle_slot(
                match (self.ctx_event_key, self.ctx_event_source) {
                    (Some(0x8030d), Some(h)) => h,
                    _ => 0,
                },
            )),
            // GetTriggerPlayer 0x6f1e5df0（E-0269 补记七 字节直读 17B）：
            // ctx 槽 3 读顶（session+PUSH 3+6f26b670——GetEnumUnit/Player 同族）。
            // 三态（E-0211 增补Z-2 C12/Z-2§5，2026-12-06）：空槽返 0（F6.gettp2
            // ——FUN_6f26b670 计数 0 分支）；已压读该值（F6.gettp——激发核/PEVT
            // 通知窗）；来源未定＝结构化拒（fire 核/区域通知压槽 3 形状在档
            // E-0263、值面未钉——禁静默 0）。臂内 fire 不压不清（分发站槽 3
            // 零压）：空槽仍空、外层已压沿读——均非拒。
            "GetTriggerPlayer" => match self.ctx_slot3 {
                CtxSlot3::Empty => Ok(handle_slot(0)),
                CtxSlot3::Pushed(h) => Ok(handle_slot(h)),
                CtxSlot3::Undetermined => Err(unsupported(
                    name,
                    "ctx 槽 3 来源未定（fire 核压 this／PEVT 压播放器形状在档 Z-2§5、该窗值面未钉——禁静默 0）",
                    0x6f1e_5df0,
                )),
            },
            // GetDyingUnit 0x6f1e2110（E-0269 补记七 字节全臂）：键∈
            // {0x80214,0x80235}（死亡双桶——SUB 0x80214 JZ / SUB 0x21
            // JZ 双臂）→共享源解析器（JMP 0x6f1e4e5f=GetTrainedUnit 族
            // 同目标）→返源单位；不匹配→**0**（asm XOR/RET 直证）。
            "GetDyingUnit" => Ok(handle_slot(
                match (self.ctx_event_key, self.ctx_event_source) {
                    (Some(0x80214) | Some(0x80235), Some(h)) => h,
                    _ => 0,
                },
            )),
            // GetKillingUnit 0x6f1e2dc0（E-0269 补记七 字节全臂）：键门
            // 同 {0x80214,0x80235}（不匹配→0 同上）——**匹配臂=killer
            // 解析体**（evt+0x2c/0x30 击杀源对——E-0240 填充锚在档、读
            // 侧尾调体未逐）=结构化拒（禁猜）。
            "GetKillingUnit" => match self.ctx_event_key {
                Some(0x80214) | Some(0x80235) => Err(unsupported(
                    name,
                    "killer 解析体未逐（匹配臂尾调——evt+0x2c/0x30 击杀源对读侧，E-0240 填充锚在档）",
                    0x6f1e_2dc0,
                )),
                _ => Ok(handle_slot(0)),
            },
            // GetConstructingStructure 0x6f1e1db0（E-0269 补记八 字节
            // 48B）：键 {0x8021a} 单臂（CMP 直比）→共享源解析器；不匹
            // 配→0（XOR/RET 直证）。
            "GetConstructingStructure" => Ok(handle_slot(
                match (self.ctx_event_key, self.ctx_event_source) {
                    (Some(0x8021a), Some(h)) => h,
                    _ => 0,
                },
            )),
            // GetCancelledStructure 0x6f1e1ba0（E-0269 补记八 字节 48B）：
            // 键 {0x8021b,0x80240} 双臂→共享源解析器；不匹配→0。
            "GetCancelledStructure" => Ok(handle_slot(
                match (self.ctx_event_key, self.ctx_event_source) {
                    (Some(0x8021b) | Some(0x80240), Some(h)) => h,
                    _ => 0,
                },
            )),
            _ => return None,
        })
    }
}
