//! 水体深度色 256 项 LUT、帧动画步进与岸波门/16 项掩码表
//! （E-0300 增补十二 B/C 节；`terrain_water_geom` 子模块）。

use crate::render::terrain_block_bounds::decode_water_raw_z;
use crate::render::terrain_cliff_shadow::{block_rect, cell_has_layer_diff, decode_block_origin};
use crate::render::terrain_normal::{full_z_at, CornerRecordLoad};
use crate::render::terrain_water_table::ShoreWaveFlags;

use super::{
    water_corner_above, DX4, DY4, SHORE_ANIM_Z_BIAS, SHORE_DEG_TO_RAD, SHORE_HALF_CELL,
    SHORE_MASK_BITS,
};

// ── 1. 水体深度色 256 项 LUT（FUN_6f72b270 / 6f71ef30 / 6f742f80） ──

/// `UI\MiscData.txt` `[Water]` 深度阈值三元组（`ctx+0x728 / +0x72c / +0x318`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaterDepthConfig {
    /// `MinDepth`（`ctx+0x728`）。
    pub min_depth: f32,
    /// `MaxDepth`（`ctx+0x72c`）。
    pub max_depth: f32,
    /// `DeepLevel`（`ctx+0x318`）。
    pub deep_level: f32,
}

impl WaterDepthConfig {
    /// 解析 `UI\MiscData.txt` `[Water]` 的 `MinDepth`/`MaxDepth`/`DeepLevel`。缺节或缺键返 `Err` 不猜。
    pub fn from_miscdata(text: &[u8]) -> Result<Self, String> {
        let min_depth = read_water_scalar(text, "MinDepth")?;
        let max_depth = read_water_scalar(text, "MaxDepth")?;
        let deep_level = read_water_scalar(text, "DeepLevel")?;
        Ok(Self {
            min_depth,
            max_depth,
            deep_level,
        })
    }

    /// 解析 `UI\MiscData.txt` `[Water]` 的 `WavesDepth`（`ctx+0x730`）。
    pub fn waves_depth_from_miscdata(text: &[u8]) -> Result<f32, String> {
        read_water_scalar(text, "WavesDepth")
    }
}

fn read_water_scalar(text: &[u8], key: &str) -> Result<f32, String> {
    let body = String::from_utf8_lossy(text);
    let mut in_water = false;
    for raw in body.split(['\r', '\n']) {
        let line = raw.trim();
        if line.starts_with('[') && line.ends_with(']') {
            in_water = line[1..line.len() - 1].eq_ignore_ascii_case("Water");
            continue;
        }
        if !in_water {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            if k.trim().eq_ignore_ascii_case(key) {
                let first = v.split(',').next().unwrap_or("").trim();
                return first
                    .parse::<f32>()
                    .map_err(|_| format!("[Water].{key} 浮点解析失败：{first}"));
            }
        }
    }
    Err(format!("[Water].{key} 缺席"))
}

/// `FUN_6f71ef30`：在 256 项 LUT 的闭区间 `[start_idx..=end_idx]` 上逐通道线性插值 `c0 → c1`（向零截断）。
pub fn fill_water_lut_segment(
    lut: &mut [u32; 256],
    start_idx: i32,
    c0: u32,
    end_idx: i32,
    c1: u32,
) {
    if start_idx > end_idx {
        return;
    }
    let span = (end_idx - start_idx) as f32;
    let b0 = [
        (c0 & 0xff) as i32,
        ((c0 >> 8) & 0xff) as i32,
        ((c0 >> 16) & 0xff) as i32,
        ((c0 >> 24) & 0xff) as i32,
    ];
    let b1 = [
        (c1 & 0xff) as i32,
        ((c1 >> 8) & 0xff) as i32,
        ((c1 >> 16) & 0xff) as i32,
        ((c1 >> 24) & 0xff) as i32,
    ];
    let diff = [
        (b1[0] - b0[0]) as f32,
        (b1[1] - b0[1]) as f32,
        (b1[2] - b0[2]) as f32,
        (b1[3] - b0[3]) as f32,
    ];
    for (step, idx) in (start_idx..=end_idx).enumerate() {
        if !(0..256).contains(&idx) {
            continue;
        }
        let t = (step as f32) / span;
        let mut val = 0u32;
        for ch in 0..4 {
            let v = ((diff[ch] * t + b0[ch] as f32) as i32) & 0xff;
            val |= (v as u32) << (ch * 8);
        }
        lut[idx as usize] = val;
    }
}

/// `FUN_6f742f80(depth)`：按水深查 256 项 RGBA LUT。
pub fn lookup_water_color(depth: f32, min_depth: f32, max_depth: f32, lut: &[u32; 256]) -> u32 {
    if min_depth >= depth {
        return lut[0];
    }
    if depth >= max_depth {
        return lut[255];
    }
    let idx = (((depth - min_depth) * 255.0f32) / (max_depth - min_depth)) as i32;
    lut[idx as usize]
}

/// 256 项两段线性水体深度色 LUT（`ctx+0x328[0..255]`，`FUN_6f72b270`）。
#[derive(Debug, Clone, PartialEq)]
pub struct WaterDepthLut {
    /// `MinDepth`（`ctx+0x728`）。
    pub min_depth: f32,
    /// `MaxDepth`（`ctx+0x72c`）。
    pub max_depth: f32,
    /// `DeepLevel`（`ctx+0x318`）。
    pub deep_level: f32,
    /// 浅/深水分界索引 `trunc(((DeepLevel - MinDepth)/(MaxDepth - MinDepth))*255.0f)`。
    pub mid: i32,
    /// 256 项打包颜色（`[0..=mid]` `SMin→SMax`、`[mid..=255]` `DMin→DMax`，`mid` 处由第二段覆写）。
    pub entries: [u32; 256],
}

impl WaterDepthLut {
    /// `FUN_6f72b270`：构 256 项两段线性深度色 LUT。
    pub fn build(cfg: WaterDepthConfig, s_min: u32, s_max: u32, d_min: u32, d_max: u32) -> Self {
        let mid = (((cfg.deep_level - cfg.min_depth) / (cfg.max_depth - cfg.min_depth)) * 255.0f32)
            as i32;
        let mut entries = [0u32; 256];
        fill_water_lut_segment(&mut entries, 0, s_min, mid, s_max);
        fill_water_lut_segment(&mut entries, mid, d_min, 255, d_max);
        Self {
            min_depth: cfg.min_depth,
            max_depth: cfg.max_depth,
            deep_level: cfg.deep_level,
            mid,
            entries,
        }
    }

    /// `FUN_6f742f80(depth)`：按水深查表。
    pub fn lookup(&self, depth: f32) -> u32 {
        lookup_water_color(depth, self.min_depth, self.max_depth, &self.entries)
    }
}

// ── 2. 水体帧动画步进（FUN_6f715270 / 6f715110 边界） ──

/// `WaterLevelInfo` 帧动画常量参数（`+0x110..+0x150`；`+0x110..+0x118` 为 `max_xyz`，
/// `+0x11c..+0x124` 为 `min_xyz`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaterAnimParams {
    /// `+0x110..+0x118`：`(maxX, maxY, maxZ)`（X/Y 已按 `1/(cells*128)` 缩放）。
    pub max_xyz: [f32; 3],
    /// `+0x11c..+0x124`：`(minX, minY, minZ)`。
    pub min_xyz: [f32; 3],
    /// `+0x128..+0x130`：`(rateX, rateY, rateZ)`。
    pub rate_xyz: [f32; 3],
    /// `+0x134`：U 轴是否往复（非零钳界翻向；零为 ±1.0 环绕。消费站 `FUN_6f715270`
    /// 0x6f71532c——AUDIO-EV22⑤；语料 revX=revY=1 全行＝往复模式恒开、环绕模式零行
    /// ——AUDIO-EV23⑤）。
    pub rev_x: bool,
    /// `+0x138`：V 轴是否往复（消费站 0x6f7153ed——AUDIO-EV22⑤；语料全行 1）。
    pub rev_y: bool,
    /// `+0x140`：帧纹理张数（`numTex`）。
    pub num_tex: i32,
    /// `+0x14c`：帧起始偏移（`texOffset`）。
    pub tex_offset: i32,
    /// `+0x150`：帧速率（`texRate`）。
    pub tex_rate: f32,
}

/// `WaterLevelInfo` 帧动画可变状态（`+0x15c..+0x178`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaterAnimState {
    /// `+0x15c`：当前 U 偏移。
    pub u_off: f32,
    /// `+0x160`：当前 V 偏移。
    pub v_off: f32,
    /// `+0x164`：当前 Z 偏移。
    pub z_off: f32,
    /// `+0x168`：U 方向（`+1`／`-1`）＝U 滚动方向旗 int 全字非位域（init=1·仅往复模式
    /// 钳界翻向写·写站 0x6f715391/0x6f7153b5·环绕模式不写——AUDIO-EV22⑤）。
    pub dir_x: i32,
    /// `+0x16c`：V 方向（`+1`／`-1`）＝V 滚动方向旗（同构·写站 0x6f71540e/0x6f715432
    /// ——AUDIO-EV22⑤）。
    pub dir_y: i32,
    /// `+0x170`：Z 方向（`+1`／`-1`）＝Z 振荡方向旗（init=1·每帧超界翻向写·无 rev 门
    /// ·写站 0x6f7152fd/0x6f715318——AUDIO-EV22⑤）。
    pub dir_z: i32,
    /// `+0x174`：累计时间（秒）。
    pub time_acc: f32,
    /// `+0x178`：当前帧纹理索引。
    pub tex_idx: i32,
}

/// `FUN_6f715270` 单层水体帧动画步进：Z 振荡、U/V 往复或 ±1.0 环绕、纹理帧索引更新。
///
/// AUDIO-EV22⑤ 站级全形对齐（132 条·thiscall(ecx=ctx)·逐层环 edi=[ctx+0x310]·界
/// [ctx+0x30c]·步长 0x17c）：Z 振荡臂＝dir（cvtdq2ps `[+rec+0x170]`）×rateZ（`[+0x130]`·dt）
/// ＋`[+0x164]`→超 `maxZ[+0x118]` 钳且 `[+0x170]=-1`／低 `minZ[+0x124]` 钳且 `[+0x170]=+1`
/// （无 rev 门）；U 臂＝revX 门（`[+0x134]` 站 0x6f71532c）往复模式同构钳界翻向／环绕模式
/// ±1.0（`[0x6f950d8c]=1.0f` 实核）**不写方向旗**；V 臂同构；帧索引链＝t=`[+0x174]`+dt 存回·
/// period=numTex`[+0x140]`/texRate`[+0x150]`·idx=(trunc(rem/period·numTex)+texOffset`[+0x14c]`)
/// % numTex（cdq/idiv 有符号取余）；init 写站＝`FUN_6f743420`（`[ebp-0x118]`/`[ebp-0x114]`=1→
/// `movq [rec+0x168],xmm0`＝**+0x168=+0x16c=1 常量**·`[rec+0x170]=1`·xorps 零对
/// `[rec+0x15c,+0x160]`＝U/V 滚动位 init=0）＝三域 int 全字方向旗（勘正 R44「运行期状态位·
/// 位语义」旧读法＝AUDIO-EV22⑤ 精化③）。本实现逐臂同构零行为改动。
pub fn step_water_anim(params: &WaterAnimParams, st: &mut WaterAnimState, dt: f32) {
    let mut z = (st.dir_z as f32) * (params.rate_xyz[2] * dt) + st.z_off;
    if z > params.max_xyz[2] {
        z = params.max_xyz[2];
        st.dir_z = -1;
    } else if params.min_xyz[2] > z {
        z = params.min_xyz[2];
        st.dir_z = 1;
    }
    st.z_off = z;

    let mut u = (st.dir_x as f32) * (params.rate_xyz[0] * dt) + st.u_off;
    if params.rev_x {
        if u > params.max_xyz[0] {
            u = params.max_xyz[0];
            st.dir_x = -1;
        } else if params.min_xyz[0] > u {
            u = params.min_xyz[0];
            st.dir_x = 1;
        }
    } else if u > params.max_xyz[0] {
        u -= 1.0f32;
    } else if params.min_xyz[0] > u {
        u += 1.0f32;
    }
    st.u_off = u;

    let mut v = (st.dir_y as f32) * (params.rate_xyz[1] * dt) + st.v_off;
    if params.rev_y {
        if v > params.max_xyz[1] {
            v = params.max_xyz[1];
            st.dir_y = -1;
        } else if params.min_xyz[1] > v {
            v = params.min_xyz[1];
            st.dir_y = 1;
        }
    } else if v > params.max_xyz[1] {
        v -= 1.0f32;
    } else if params.min_xyz[1] > v {
        v += 1.0f32;
    }
    st.v_off = v;

    let t = dt + st.time_acc;
    st.time_acc = t;
    if params.num_tex > 0 {
        let num_f = params.num_tex as f32;
        let period = num_f / params.tex_rate;
        let q = (t / period) as i32;
        let rem = t - (q as f32) * period;
        let frame_raw = ((rem / period) * num_f) as i32;
        st.tex_idx = (frame_raw + params.tex_offset) % params.num_tex;
    }
}

/// `FUN_6f715110` 岸波推进参数：毫秒步长 `dt * 1000.0` 与 Z 叠加 `z_off + 0.1f`。
/// 岸波 MDX 精灵实例化与逐帧更新归独立精灵呈现面。
pub fn shore_wave_step_params(z_off: f32, dt: f32) -> (f32, f32) {
    (dt * 1000.0f32, z_off + SHORE_ANIM_Z_BIAS)
}

// ── 3. 岸波门与 16 项掩码表（FUN_6f721d60 / 6f718780） ──

/// `FUN_6f721d60`：岸波总开关 `ctx+0x964 != 0 && (ctx+0x968 != 0 || ctx+0x96c != 0)`。
pub const fn shore_waves_enabled(flags: ShoreWaveFlags) -> bool {
    flags.any_active()
}

/// `FUN_6f718780@0x6f718819..35`：按 `FUN_6f72cf30`（悬崖层差）分流悬崖岸波(`968`)／缓坡岸波(`96c`)。
pub const fn shore_wave_cell_gate(flags: ShoreWaveFlags, is_cliff_diff: bool) -> bool {
    if !flags.cliff_shore_waves && is_cliff_diff {
        return false;
    }
    if !flags.rolling_shore_waves && !is_cliff_diff {
        return false;
    }
    true
}

/// `0x6fa59450` 16 项岸波掩码表条目（`kind ∈ {-1, 0, 1, 2}`，`angle_deg` 度）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShoreWaveEntry {
    /// 岸波类型（`-1`＝无岸波；`0`/`1`/`2`＝对应 `CWaterDB` `shoreS/shoreOC/shoreIC` 槽索引）。
    pub kind: i32,
    /// 旋转角度（度）。
    pub angle_deg: f32,
}

impl ShoreWaveEntry {
    /// 按 `[0x6fb6a66c]`（`0.017453292`）转为弧度。
    pub fn angle_rad(self) -> f32 {
        self.angle_deg * SHORE_DEG_TO_RAD
    }
}

/// `0x6fa59450` 16 项岸波查表（下标＝4-bit 水域角点掩码，位权 `[2, 1, 8, 4]@0x6fa583e4`）。
pub const SHORE_WAVE_TABLE: [ShoreWaveEntry; 16] = [
    ShoreWaveEntry {
        kind: -1,
        angle_deg: 0.0,
    },
    ShoreWaveEntry {
        kind: 2,
        angle_deg: 180.0,
    },
    ShoreWaveEntry {
        kind: 2,
        angle_deg: 90.0,
    },
    ShoreWaveEntry {
        kind: 0,
        angle_deg: 270.0,
    },
    ShoreWaveEntry {
        kind: 2,
        angle_deg: 270.0,
    },
    ShoreWaveEntry {
        kind: 0,
        angle_deg: 0.0,
    },
    ShoreWaveEntry {
        kind: -1,
        angle_deg: 0.0,
    },
    ShoreWaveEntry {
        kind: 1,
        angle_deg: 0.0,
    },
    ShoreWaveEntry {
        kind: 2,
        angle_deg: 0.0,
    },
    ShoreWaveEntry {
        kind: -1,
        angle_deg: 0.0,
    },
    ShoreWaveEntry {
        kind: 0,
        angle_deg: 180.0,
    },
    ShoreWaveEntry {
        kind: 1,
        angle_deg: 270.0,
    },
    ShoreWaveEntry {
        kind: 0,
        angle_deg: 90.0,
    },
    ShoreWaveEntry {
        kind: 1,
        angle_deg: 90.0,
    },
    ShoreWaveEntry {
        kind: 1,
        angle_deg: 180.0,
    },
    ShoreWaveEntry {
        kind: -1,
        angle_deg: 0.0,
    },
];

/// 单格岸波放置记录（`FUN_6f718780` 槽 `+0x44/+0x48` 步长 `0x14` B 的静态规划面；
/// MDX 精灵对象创建 `FUN_6f12a3c0` 等留作精灵呈现边界）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShoreWavePlacement {
    /// 格列。
    pub col: u32,
    /// 格行。
    pub row: u32,
    /// 4-bit 掩码。
    pub mask: u8,
    /// 岸波类型（`0`/`1`/`2`）。
    pub kind: i32,
    /// 旋转角度（度）。
    pub angle_deg: f32,
    /// 旋转角度（弧度，`angle_deg * 0.017453292`）。
    pub angle_rad: f32,
    /// 放置位置 `(origin_x + 64.0, origin_y + 64.0, last_water_z)`。
    pub position: [f32; 3],
}

/// `FUN_6f718780` 块级岸波放置规划（`ctx+0x964/968/96c` 门控→悬崖/缓坡分流→4-bit 掩码查表）。
#[allow(clippy::too_many_arguments)]
pub fn plan_block_shore_waves(
    records: &[CornerRecordLoad],
    width_cells: u32,
    height_cells: u32,
    block_col: u32,
    block_row: u32,
    layer_cap: u8,
    water_count: u32,
    layer0_height: f32,
    waves_depth: f32,
    flags: ShoreWaveFlags,
) -> Vec<ShoreWavePlacement> {
    if !shore_waves_enabled(flags) || water_count == 0 {
        return Vec::new();
    }
    let (col_s, col_e, row_s, row_e) = block_rect(width_cells, height_cells, block_col, block_row);
    let stride = width_cells as usize + 1;
    let mut out = Vec::new();

    for row in row_s..row_e {
        for col in col_s..col_e {
            let is_cliff = cell_has_layer_diff(records, stride, col, row);
            if !shore_wave_cell_gate(flags, is_cliff) {
                continue;
            }
            let mut mask = 0u8;
            let mut last_wz = 0.0f32;
            for k in 0..4 {
                let cx = col + DX4[k];
                let cy = row + DY4[k];
                let idx = cy as usize * stride + cx as usize;
                let gz = full_z_at(records, stride, idx, layer_cap);
                if water_corner_above(&records[idx], gz, water_count, layer0_height, waves_depth) {
                    last_wz = decode_water_raw_z(records[idx].rec1) + layer0_height;
                    mask |= SHORE_MASK_BITS[k];
                }
            }
            let entry = SHORE_WAVE_TABLE[mask as usize];
            if entry.kind == -1 {
                continue;
            }
            let base_idx = row as usize * stride + col as usize;
            let [ox, oy] = decode_block_origin(records[base_idx].rec0);
            out.push(ShoreWavePlacement {
                col,
                row,
                mask,
                kind: entry.kind,
                angle_deg: entry.angle_deg,
                angle_rad: entry.angle_rad(),
                position: [ox + SHORE_HALF_CELL, oy + SHORE_HALF_CELL, last_wz],
            });
        }
    }
    out
}
