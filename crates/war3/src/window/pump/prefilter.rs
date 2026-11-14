//! 引擎预滤（E-0094 ②：AccelItem/PrefilterRuntime/engine_prefilter）。
use super::*;

/// 加速键表项投影（raw：`DAT_6fbda9e8 + i*4` 项指针 → 记录 `+0x10` hWnd /
/// `+0x18` hAccTable；此处拍平为值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AccelItem {
    /// 项记录 `+0x10`（目标窗）。
    pub hwnd: u32,
    /// 项记录 `+0x18`（加速键表；0=无表，raw `hAccTable != 0` 守卫跳过）。
    pub accel: u32,
}

/// 预滤运行时读数（`DAT_*` 全局快照 + 三个体未证查询的读数）。
///
/// raw 中 `DAT_6fbda9e4`/`DAT_6fbda9d4` 计数**每轮重读**（循环内改动可见）；
/// 抽象以快照承载，重入改动沿 e0104.md 未决④登记。
#[derive(Debug, Clone, Default)]
pub struct PrefilterRuntime {
    /// `DAT_6fbda9c8` 总门（0=关：返 0，无任何调用）。
    pub total_gate: u32,
    /// `DAT_6fb66fa4` 加速键段使能位（raw 伪码直读）。
    pub accel_enable: u32,
    /// `DAT_6fbda9e4/e8` 加速键表。
    pub accel_items: Vec<AccelItem>,
    /// `DAT_6fbda9d4` sink 计数。
    pub sink_count: u32,
    /// `DAT_6fbda9a8` 中继窗（0=无中继）。
    pub relay_hwnd: u32,
    /// `FUN_6f14d670()` 焦点窗读数（体未证——E-0117 未触，沿留）。
    pub focused_hwnd: u32,
    /// `FUN_6f151f90() != 0` = `GetPropA(hwnd,"OsGuiPointer")` 非空
    /// （备选路第一门——E-0117 事实④）。
    pub alt_gate_a: bool,
    /// `FUN_6f14a790(0x10) != 0` = 能力位 `[this+0x44]&0x10`
    /// （备选路第二门——E-0117 事实④）。
    pub alt_gate_b: bool,
    /// `FUN_6f14a0e0()` = `GetParent([this+4])` 备选路焦点读数
    /// （E-0117 事实④）。
    pub alt_focus_hwnd: u32,
}

/// 预滤 IO 面（被调效果；记录实现属测试设施，win32 接线属 E-0099 未决②沿）。
pub trait PrefilterIo {
    /// `TranslateAcceleratorA(hWnd, hAccTable, msg)`；非 0=已翻译。
    fn translate_accelerator(&mut self, hwnd: u32, accel: u32, msg: &mut UiMsg) -> bool;
    /// sink 循环单步：UI 分发器 `FUN_6f14e350`（this = `[0x6fbda9d8+esi*4]`
    /// 数组元素本身——E-0117 事实④定案，e0104.md 未决④收口）。
    fn ui_sink_dispatch(&mut self, msg: &mut UiMsg) -> bool;
    /// `SendMessageA(DAT_6fbda9a8, 0x407, 0, msg)` 中继（msg_id=0x407 由本层传）。
    fn relay(&mut self, msg_id: u32, msg: &UiMsg);
}

/// 引擎预滤（`FUN_6f14db00` raw 伪码逐行转录）；返回消费位——泵据此出环。
///
/// 返回 1 当且仅当：加速键命中且非「KEYDOWN+VK_DELETE 特例」提前返，或 sink
/// 命中，或加速键命中走特例（保持 1）；中继（0x407）在 sink 循环后、仅当
/// `DAT_6fbda9a8 != 0` 且未提前返。
pub fn engine_prefilter(io: &mut impl PrefilterIo, rt: &PrefilterRuntime, msg: &mut UiMsg) -> bool {
    if rt.total_gate == 0 {
        // 总门关：返 0（raw 首分支）
        return false;
    }
    let mut consumed = false;
    if rt.accel_enable != 0 && !rt.accel_items.is_empty() {
        // 加速键段（计数每轮重读——快照承载）；逐项：hAccTable!=0 守卫
        for item in &rt.accel_items {
            if item.accel != 0 {
                // 焦点条件：项 hWnd==焦点窗 或 备选三查询路（体未证）
                let focused = item.hwnd == rt.focused_hwnd
                    || (rt.alt_gate_a && rt.alt_gate_b && item.hwnd == rt.alt_focus_hwnd);
                if focused && io.translate_accelerator(item.hwnd, item.accel, msg) {
                    consumed = true;
                    if msg.message != wmsg::WM_KEYDOWN {
                        return true; // 已消费：无 sink、无中继（raw 提前返 1）
                    }
                    if msg.wparam != vk::DELETE {
                        return true;
                    }
                    // KEYDOWN+VK_DELETE 特例：继续 sink 循环+中继，保持返 1
                    break;
                }
            }
        }
        // 循环走完未命中：consumed 保持 false（raw 显式归 0）
    }
    // sink 循环（DAT_6fbda9d4；任一非 0 → 消费且停）
    for _ in 0..rt.sink_count {
        if io.ui_sink_dispatch(msg) {
            consumed = true;
            break;
        }
    }
    if rt.relay_hwnd != 0 {
        io.relay(targets::RELAY_MSG, msg);
    }
    consumed
}

// ---------------------------------------------------------------------------
// UI 键路由分发器（E-0087 ① + E-0094 ④⑤：FUN_6f14e350 raw 逐行）
// ---------------------------------------------------------------------------
