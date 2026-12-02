//! E4 天气管理器与 `TerrainArt\Weather.slk`（E-0313 Q3；`e0313-fx-env-emu.txt` C1–C2）。
//!
//! 关键证据锚：
//! - `AddWeatherEffect(rect=null, id)` 直接返 0 且**不惰建**管理器；
//! - 首次有效调用惰建 512 格网（`cols = trunc((maxX-minX)/512)+1`、`rows` 同，列主序 `col*rows + row`）；
//! - 句柄＝最小未用非负整数（**首条句柄为 0**）；`effectId` 字节翻转入记录；
//! - 坐标钳到地图界但**不修正 `x1>x2` 退化序**（退化 rect 得 0 格，记录与句柄照建）；
//! - `EnableWeatherEffect` 同旗去重；有效旗=`master_switch && flag`；`AmbientSound` 非空且非 `"-"`
//!   触发音区回调 `(sound, eff_flag, cy, cx, h, w)`；
//! - `RemoveWeatherEffect` 末条覆盖删槽；未知/已删句柄记 `WESTRING_WARNING_BADWEATHEREFFECT: <h>`。

use std::collections::BTreeMap;

use crate::slk::{parse_slk, SlkError};

use super::{bswap_u32, cvttss2si_i32, slk_cell_f32, slk_cell_i32, slk_cell_str, slk_header_map};

/// 天气 512 格网边长。
pub const WEATHER_CELL_SIZE: f32 = 512.0;
/// 未知/已删句柄本地化警告前缀（`0x6fa59a44`）。
pub const WARNING_BAD_WEATHER_EFFECT: &str = "WESTRING_WARNING_BADWEATHEREFFECT";

/// `TerrainArt\Weather.slk` 行摘要（读器 `FUN_6f744520` 注册 44 列 + 键列 `effectID`）。
#[derive(Debug, Clone, PartialEq)]
pub struct WeatherDataRow {
    /// 键列 `effectID`（4 字符，如 `"RAhr"`、`"RAlr"`）。
    pub effect_id_str: String,
    /// 记录内存序（字节翻转后的 u32，如 `"RAhr"` → `u32::from_le_bytes(*b"RAhr")`）。
    pub effect_id_mem: u32,
    pub name: String,
    pub tex_dir: String,
    pub tex_file: String,
    pub alpha_mode: i32,
    pub use_fog: i32,
    pub height: f32,
    pub ambient_sound: String,
}

/// `TerrainArt\Weather.slk` 表（`[0x6fbed484]`）。
#[derive(Debug, Clone, Default)]
pub struct WeatherDataTable {
    by_mem_id: BTreeMap<u32, WeatherDataRow>,
}

/// 4 字符 ASCII 转内存序 u32（等价 `u32::from_le_bytes` = `bswap(from_be_bytes)`）。
pub fn fourcc_str_to_mem(s: &str) -> Option<u32> {
    let b = s.as_bytes();
    if b.len() != 4 {
        return None;
    }
    Some(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

impl WeatherDataTable {
    /// 从 `TerrainArt\Weather.slk` 原文字节解析全部行。
    pub fn from_slk_bytes(bytes: &[u8]) -> Result<Self, SlkError> {
        let doc = parse_slk(bytes)?;
        let col_of = slk_header_map(&doc);
        let idx = |k: &str| col_of.get(&k.to_ascii_lowercase()).copied();
        let c_eid = idx("effectID");
        let c_name = idx("name");
        let c_tdir = idx("texDir");
        let c_tfile = idx("texFile");
        let c_alpha = idx("alphaMode");
        let c_fog = idx("useFog");
        let c_h = idx("height");
        let c_snd = idx("AmbientSound");

        let (max_row, _) = doc.extent();
        let mut by_mem_id = BTreeMap::new();
        for r in 1..=max_row {
            let Some(eid_s) = c_eid.and_then(|c| slk_cell_str(doc.cell(c, r))) else {
                continue;
            };
            let Some(mem_id) = fourcc_str_to_mem(&eid_s) else {
                continue;
            };
            let row = WeatherDataRow {
                effect_id_str: eid_s,
                effect_id_mem: mem_id,
                name: c_name
                    .and_then(|c| slk_cell_str(doc.cell(c, r)))
                    .unwrap_or_default(),
                tex_dir: c_tdir
                    .and_then(|c| slk_cell_str(doc.cell(c, r)))
                    .unwrap_or_default(),
                tex_file: c_tfile
                    .and_then(|c| slk_cell_str(doc.cell(c, r)))
                    .unwrap_or_default(),
                alpha_mode: c_alpha.map_or(0, |c| slk_cell_i32(doc.cell(c, r))),
                use_fog: c_fog.map_or(0, |c| slk_cell_i32(doc.cell(c, r))),
                height: c_h.map_or(0.0, |c| slk_cell_f32(doc.cell(c, r))),
                ambient_sound: c_snd
                    .and_then(|c| slk_cell_str(doc.cell(c, r)))
                    .unwrap_or_default(),
            };
            by_mem_id.insert(mem_id, row);
        }
        Ok(Self { by_mem_id })
    }

    pub fn set_ambient_sound(&mut self, effect_id_mem: u32, sound: &str) {
        self.by_mem_id
            .entry(effect_id_mem)
            .and_modify(|r| r.ambient_sound = sound.to_string())
            .or_insert_with(|| WeatherDataRow {
                effect_id_str: String::new(),
                effect_id_mem,
                name: String::new(),
                tex_dir: String::new(),
                tex_file: String::new(),
                alpha_mode: 0,
                use_fog: 0,
                height: 0.0,
                ambient_sound: sound.to_string(),
            });
    }

    pub fn ambient_sound(&self, effect_id_mem: u32) -> Option<&str> {
        let s = self.by_mem_id.get(&effect_id_mem)?.ambient_sound.as_str();
        if s.is_empty() || s == "-" {
            None
        } else {
            Some(s)
        }
    }

    pub fn get(&self, effect_id_mem: u32) -> Option<&WeatherDataRow> {
        self.by_mem_id.get(&effect_id_mem)
    }

    pub fn len(&self) -> usize {
        self.by_mem_id.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_mem_id.is_empty()
    }
}

/// 512 格网单元（`0x2c` B，列主序 `col * rows + row`）。
#[derive(Debug, Clone, PartialEq)]
pub struct WeatherCell {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
    /// `effect_id_mem -> (refcount, enabled)`。
    pub protos: BTreeMap<u32, (u32, bool)>,
}

/// 天气效果记录（`0x2c` B，`FUN_6f7453f0`）。
#[derive(Debug, Clone, PartialEq)]
pub struct WeatherRecord {
    pub handle: u32,
    /// 字节翻转后的内存序 `effectId`（例：合成键 `0x526c6169 "Rlai" → 0x69616c52`）。
    pub effect_id_mem: u32,
    /// 覆盖格网单元下标列表（列主序 `col * rows + row`）。
    pub cell_indices: Vec<usize>,
    /// 钳制到地图界后的 `[x1, y1, x2, y2]`（不修正退化序）。
    pub rect: [f32; 4],
    /// `+0x28` 使能旗（新建恒为 `false`）。
    pub enabled: bool,
}

/// `[world+0x22ec]` 音区回调事件（`FUN_6f746fd0`）。
#[derive(Debug, Clone, PartialEq)]
pub struct WeatherSoundEvent {
    pub sound_name: String,
    pub effective_flag: bool,
    pub center_y: f32,
    pub center_x: f32,
    pub height: f32,
    pub width: f32,
}

/// 天气管理器（`[world+0x78c]`；惰建）。
#[derive(Debug, Clone)]
pub struct WeatherManager {
    pub bounds: [f32; 4],
    /// `[mgr+0x44] = (world[+0x970] >> 12) & 1`。
    pub master_switch: bool,
    pub initialized: bool,
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<WeatherCell>,
    pub records: Vec<WeatherRecord>,
    pub table: WeatherDataTable,
    pub sound_events: Vec<WeatherSoundEvent>,
    pub warnings: Vec<String>,
    /// 审计轨迹：每格原型使能 `(cell_idx, effect_id_mem, flag)`。
    pub proto_enable_log: Vec<(usize, u32, bool)>,
    /// 审计轨迹：每格原型释放 `(cell_idx, effect_id_mem)`。
    pub proto_release_log: Vec<(usize, u32)>,
}

impl Default for WeatherManager {
    fn default() -> Self {
        Self::new([-2048.0, -1024.0, 4096.0, 3072.0])
    }
}

impl WeatherManager {
    pub fn new(bounds: [f32; 4]) -> Self {
        Self {
            bounds,
            master_switch: false,
            initialized: false,
            cols: 0,
            rows: 0,
            cells: Vec::new(),
            records: Vec::new(),
            table: WeatherDataTable::default(),
            sound_events: Vec::new(),
            warnings: Vec::new(),
            proto_enable_log: Vec::new(),
            proto_release_log: Vec::new(),
        }
    }

    fn ensure_initialized(&mut self) {
        if self.initialized {
            return;
        }
        let [min_x, min_y, max_x, max_y] = self.bounds;
        let x_ext = (cvttss2si_i32((max_x - min_x) / WEATHER_CELL_SIZE).max(0) as usize) + 1;
        let y_ext = (cvttss2si_i32((max_y - min_y) / WEATHER_CELL_SIZE).max(0) as usize) + 1;
        self.cols = x_ext;
        self.rows = y_ext;
        self.cells.clear();
        self.cells.reserve(x_ext * y_ext);
        for cx in 0..x_ext {
            for cy in 0..y_ext {
                let x0 = (cx as f32) * WEATHER_CELL_SIZE + min_x;
                let y0 = (cy as f32) * WEATHER_CELL_SIZE + min_y;
                self.cells.push(WeatherCell {
                    x0,
                    y0,
                    x1: x0 + WEATHER_CELL_SIZE,
                    y1: y0 + WEATHER_CELL_SIZE,
                    protos: BTreeMap::new(),
                });
            }
        }
        self.initialized = true;
    }

    /// `FUN_6f745bd0`：扫描最小未用非负整数句柄（首条为 `0`）。
    fn alloc_lowest_handle(&self) -> u32 {
        let mut h = 0u32;
        while self.records.iter().any(|r| r.handle == h) {
            h += 1;
        }
        h
    }

    #[inline]
    fn clamp_coord(v: f32, lo: f32, hi: f32) -> f32 {
        if v > hi {
            hi
        } else if v <= lo {
            lo
        } else {
            v
        }
    }

    /// `AddWeatherEffect@0x6f1da650`：`rect = None` 返 `None`（JASS null `0`）且不惰建管理器。
    pub fn add_weather_effect(
        &mut self,
        rect: Option<[f32; 4]>,
        effect_id_jass: u32,
    ) -> Option<u32> {
        let [rx1, ry1, rx2, ry2] = rect?;
        self.ensure_initialized();
        let [min_x, min_y, max_x, max_y] = self.bounds;
        let x1 = Self::clamp_coord(rx1, min_x, max_x);
        let y1 = Self::clamp_coord(ry1, min_y, max_y);
        let x2 = Self::clamp_coord(rx2, min_x, max_x);
        let y2 = Self::clamp_coord(ry2, min_y, max_y);

        let x0c = cvttss2si_i32((x1 - min_x) / WEATHER_CELL_SIZE);
        let x1c = cvttss2si_i32((x2 - min_x) / WEATHER_CELL_SIZE);
        let y0c = cvttss2si_i32((y1 - min_y) / WEATHER_CELL_SIZE);
        let y1c = cvttss2si_i32((y2 - min_y) / WEATHER_CELL_SIZE);

        let eid_mem = bswap_u32(effect_id_jass);
        let handle = self.alloc_lowest_handle();
        let mut covered = Vec::new();
        if x1c >= x0c && y1c >= y0c {
            for cx in x0c..=x1c {
                for cy in y0c..=y1c {
                    if cx >= 0 && cy >= 0 && (cx as usize) < self.cols && (cy as usize) < self.rows
                    {
                        let idx = (cx as usize) * self.rows + (cy as usize);
                        let entry = self.cells[idx].protos.entry(eid_mem).or_insert((0, false));
                        entry.0 += 1;
                        covered.push(idx);
                    }
                }
            }
        }
        self.records.push(WeatherRecord {
            handle,
            effect_id_mem: eid_mem,
            cell_indices: covered,
            rect: [x1, y1, x2, y2],
            enabled: false,
        });
        Some(handle)
    }

    /// `EnableWeatherEffect@0x6f1e0090 → FUN_6f746f30`。
    pub fn enable_weather_effect(&mut self, handle: u32, enable: bool) -> bool {
        let Some(pos) = self.records.iter().position(|r| r.handle == handle) else {
            self.warnings
                .push(format!("{WARNING_BAD_WEATHER_EFFECT}: {handle}"));
            return false;
        };
        if self.records[pos].enabled == enable {
            return true;
        }
        self.records[pos].enabled = enable;
        let eid = self.records[pos].effect_id_mem;
        let rect = self.records[pos].rect;
        let cells = self.records[pos].cell_indices.clone();
        for ci in cells {
            if let Some(p) = self.cells[ci].protos.get_mut(&eid) {
                p.1 = enable;
            }
            self.proto_enable_log.push((ci, eid, enable));
        }
        let effective = self.master_switch && enable;
        if let Some(snd) = self.table.ambient_sound(eid) {
            self.sound_events.push(WeatherSoundEvent {
                sound_name: snd.to_string(),
                effective_flag: effective,
                center_y: (rect[1] + rect[3]) * 0.5f32,
                center_x: (rect[0] + rect[2]) * 0.5f32,
                height: rect[3] - rect[1],
                width: rect[2] - rect[0],
            });
        }
        true
    }

    /// `RemoveWeatherEffect@0x6f1f3000 → FUN_6f746910`（末条覆盖被删槽）。
    pub fn remove_weather_effect(&mut self, handle: u32) -> bool {
        let Some(pos) = self.records.iter().position(|r| r.handle == handle) else {
            self.warnings
                .push(format!("{WARNING_BAD_WEATHER_EFFECT}: {handle}"));
            return false;
        };
        let rec = self.records.swap_remove(pos);
        for ci in rec.cell_indices {
            self.proto_release_log.push((ci, rec.effect_id_mem));
            if let Some(p) = self.cells[ci].protos.get_mut(&rec.effect_id_mem) {
                p.0 = p.0.saturating_sub(1);
                if p.0 == 0 {
                    self.cells[ci].protos.remove(&rec.effect_id_mem);
                }
            }
        }
        true
    }

    pub fn get(&self, handle: u32) -> Option<&WeatherRecord> {
        self.records.iter().find(|r| r.handle == handle)
    }
}
