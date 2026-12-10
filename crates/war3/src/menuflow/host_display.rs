//! 宿主显示模式枚举与模式表收敛（E-0337 事实②③契约 D1）。
//!
//! 语义单源复用 [`crate::devchain::backend`]（E-0139 事实③④／E-0142 事实A 与
//! E-0337 事实②③为同一函数族，不重写谓词）：
//! - 枚举门 [`crate::devchain::backend::gdi_mode_accepted`]＝`FUN_6f0e7b00`
//!   （bpp∈{16,32} ∧ 宽≥640，E-0337 事实② 门体直读）；
//! - 去重择优 [`crate::devchain::backend::cache_hit_keeps_new`]＝`FUN_6f026e90`
//!   撞键分支（键=(宽,高,bpp,p0 恒 0)；|refresh−75| **严格更小**才整行替换）；
//! - 真机枚举＝路径 0（GDI）`FUN_6f0e7b70` 转录：`EnumDisplayDevicesA(NULL,0)`
//!   只取第一显示设备（记录 adapter 域恒 0）→ `EnumDisplaySettingsA` 全模枚举。
//!
//! win32 门外返回 `None`，窗口装配将枚举缺席投影为空表。

use crate::devchain::backend::{cache_hit_keeps_new, gdi_mode_accepted, ModeRecord};
use crate::glue::widgets::DisplayModeEntry;

/// 源行序列 → 最终模式表（`FUN_6f026e90` 转录；E-0337 契约 D1）。
///
/// - 先过枚举门（bpp∈{16,32} ∧ 宽≥640），被拒行零参与；
/// - 键 (宽,高,bpp) 首现序建行（最终表行序＝首现序，与源扫描序一致）；
/// - 撞键：新行 refresh 比现行更接近 75Hz（严格小于）才整行替换（同值首见保留）；
///   refresh 0 行参与去重但按 |0−75|=75 计距（原版 p5 原值比较，非评分面的跳过语义）。
pub fn finalize_mode_table(rows: &[ModeRecord]) -> Vec<DisplayModeEntry> {
    let mut table: Vec<DisplayModeEntry> = Vec::new();
    for r in rows {
        if !gdi_mode_accepted(r.w, r.bpp) {
            continue;
        }
        let cand = DisplayModeEntry {
            refresh: r.freq,
            width: r.w,
            height: r.h,
            bpp: r.bpp,
        };
        match table
            .iter()
            .position(|m| m.width == r.w && m.height == r.h && m.bpp == r.bpp)
        {
            Some(i) => {
                if cache_hit_keeps_new(table[i].refresh, cand.refresh) {
                    table[i] = cand;
                }
            }
            None => table.push(cand),
        }
    }
    table
}

/// 宿主显示模式枚举（真机 GDI 路径 0；win32 门内）。
///
/// 返回 `None` 表示枚举面缺席，`Some` 为实际枚举的投影（可为空）。
#[cfg(feature = "win32")]
pub fn enumerate_host_display_modes() -> Option<Vec<DisplayModeEntry>> {
    use windows_sys::Win32::Graphics::Gdi::{
        EnumDisplayDevicesA, EnumDisplaySettingsA, DEVMODEA, DISPLAY_DEVICEA,
    };
    unsafe {
        // FUN_6f0e7b70：只枚举第一显示设备（iDevNum=0；adapter 记录域恒 0）。
        let mut dd: DISPLAY_DEVICEA = std::mem::zeroed();
        dd.cb = std::mem::size_of::<DISPLAY_DEVICEA>() as u32;
        if EnumDisplayDevicesA(std::ptr::null(), 0, &mut dd, 0) == 0 {
            println!("OPTIONS-RESOLUTION-MODES source=unavailable rows=0 projected=0");
            return None;
        }
        let mut rows: Vec<ModeRecord> = Vec::new();
        let mut i: u32 = 0;
        loop {
            let mut dm: DEVMODEA = std::mem::zeroed();
            dm.dmSize = std::mem::size_of::<DEVMODEA>() as u16;
            if EnumDisplaySettingsA(dd.DeviceName.as_ptr().cast(), i, &mut dm) == 0 {
                break;
            }
            rows.push(ModeRecord {
                adapter: 0,
                mode_idx: i,
                w: dm.dmPelsWidth,
                h: dm.dmPelsHeight,
                bpp: dm.dmBitsPerPel,
                freq: dm.dmDisplayFrequency,
            });
            i += 1;
        }
        let table = finalize_mode_table(&rows);
        println!(
            "OPTIONS-RESOLUTION-MODES source=gdi rows={} projected={}",
            rows.len(),
            table.len()
        );
        Some(table)
    }
}

/// 非 win32 门（headless 测试／非 Windows）：无宿主枚举面。
#[cfg(not(feature = "win32"))]
pub fn enumerate_host_display_modes() -> Option<Vec<DisplayModeEntry>> {
    None
}
