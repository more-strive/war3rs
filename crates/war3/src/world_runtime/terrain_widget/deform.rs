//! 地形形变管理器与四高度求值函数（E-0314 契约 T3；Q3 7894 高度点＋13 条并发 26 帧全闭）。

use super::terrain_tile::{CornerRecord, TerrainGrid};
use super::{clamp01, cvt_i32, sdiv, trunc_div_neg, F32_PI};

/// `TerrainDeformCrater` JASS 入口。
pub const FN_DEFORM_CRATER: u32 = 0x6F1F_8B00;
/// `TerrainDeformRandom` JASS 入口。
pub const FN_DEFORM_RANDOM: u32 = 0x6F1F_8B60;
/// `TerrainDeformRipple` JASS 入口。
pub const FN_DEFORM_RIPPLE: u32 = 0x6F1F_8BC0;
/// `TerrainDeformWave` JASS 入口。
pub const FN_DEFORM_WAVE: u32 = 0x6F1F_8C60;
/// `TerrainDeformStop` JASS 入口。
pub const FN_DEFORM_STOP: u32 = 0x6F1F_8C40;
/// `TerrainDeformStopAll` JASS 入口。
pub const FN_DEFORM_STOP_ALL: u32 = 0x6F1F_8C50;
/// 形变管理器逐帧更新体 `FUN_6f73fa20`。
pub const FN_DEFORM_UPDATE: u32 = 0x6F73_FA20;
/// 形变求值体 `FUN_6f73f7a0`。
pub const FN_DEFORM_EVAL: u32 = 0x6F73_F7A0;
/// 永久形变烘焙体 `FUN_6f7232a0`。
pub const FN_DEFORM_BAKE: u32 = 0x6F72_32A0;
/// 形变矩形脏通知锚 `FUN_6f740e00`。
pub const FN_NOTIFY_DEFORM_RECT: u32 = 0x6F74_0E00;

/// `DAT_6f97b49c`（0.8f）。
pub const EDGE0: f32 = f32::from_bits(0x3F4C_CCCD);
/// `[0x6fa5a948]`（`1.0f32 - 0.8f32`）。
pub const EDGE1: f32 = f32::from_bits(0x3E4C_CCCC);
/// `[0x6f9517a4]`（0.9f）。
pub const END0: f32 = f32::from_bits(0x3F66_6666);
/// `[0x6fa5a944]`（`1.0f32 - 0.9f32`）。
pub const END1: f32 = f32::from_bits(0x3DCC_CCD0);

#[inline]
fn fsq(a: f32) -> f32 {
    a * a
}

/// `_libm_sse2_sqrt_precise`：`cvtps2pd → sqrt → cvtsd2ss`（负数返回 NaN）。
#[inline]
fn sqrtf(v: f32) -> f32 {
    if v >= 0.0 {
        (v as f64).sqrt() as f32
    } else {
        f32::NAN
    }
}

#[inline]
fn cosf(v: f32) -> f32 {
    (v as f64).cos() as f32
}

#[inline]
fn sinf(v: f32) -> f32 {
    (v as f64).sin() as f32
}

#[inline]
fn dist2(px: f32, py: f32, kx: f32, ky: f32) -> f32 {
    let dy = py - ky;
    let dx = px - kx;
    sqrtf(fsq(dy) + fsq(dx))
}

#[inline]
fn cvt_ss(x: i32) -> f32 {
    x as f32
}

#[inline]
fn cvtu_ss(x: u32) -> f32 {
    x as f32
}

/// `FUN_6f7707d0`（`'crat'` 高度求值；`k.len() == 7`）。
pub fn eval_crater(px: f32, py: f32, t: f32, k: &[f32]) -> f32 {
    let tt = clamp01(sdiv(dist2(px, py, k[0], k[1]), k[2]));
    let amp = if k[4] > t {
        sdiv(t, k[4])
    } else if t > k[5] {
        1.0f32 - sdiv(t - k[5], 1.0f32 - k[5])
    } else {
        1.0f32
    };
    -(cosf((tt * 0.5f32) * F32_PI) * (amp * k[3] + k[6]))
}

/// `FUN_6f770c20`（`'rand'` 高度求值；`k.len() == 5`，`raw` 为 RNG 原始返回）。
pub fn eval_random(px: f32, py: f32, t: f32, k: &[f32], raw: u32) -> f32 {
    let d = dist2(px, py, k[0], k[1]);
    if d > k[2] {
        return 0.0f32;
    }
    let u = clamp01(sdiv(d, k[2]));
    let v = f32::from_bits((raw & 0x007F_FFFF) | 0x3F80_0000);
    let mut delta = (k[4] - k[3]) * (2.0f32 - v) + k[3];
    if u > EDGE0 {
        delta *= 1.0f32 - ((u - EDGE0) / EDGE1);
    }
    if t > END0 {
        delta *= 1.0f32 - ((t - END0) / END1);
    }
    delta
}

/// `FUN_6f770dd0`（`'ripp'` 高度求值；`k.len() == 8`，`k[7]` 存原始位型 `0/1`）。
pub fn eval_ripple(px: f32, py: f32, t: f32, k: &[f32], s: f32) -> f32 {
    let d = dist2(px, py, k[0], k[1]);
    let inner = k[6] * k[2];
    let outer = (k[2] - inner) * s + inner;
    if d > outer {
        return 0.0f32;
    }
    let u = clamp01(sdiv(d, k[2]));
    let mut h = -(sinf(t * k[5] + u * k[4]) * k[3]);
    h *= 1.0f32 - s;
    if k[7].to_bits() != 0 && !(0.0f32 > h) {
        h = 0.0f32;
    }
    h
}

/// `FUN_6f770920`（`'mvwv'` 高度求值；`k.len() == 10`，严格保留 asm 分支序）。
pub fn eval_wave(px: f32, py: f32, t: f32, k: &[f32]) -> f32 {
    let (sx, sy, ex, ey, radius, depth, frac0, frac1, k8, k9) =
        (k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7], k[8], k[9]);
    let dx0 = px - sx;
    let dy0 = py - sy;
    let along = (dy0 * k9 + dx0 * k8) + 0.0f32;
    let rx = (dx0 - along * k8) + sx;
    let ry = (dy0 - along * k9) + sy;
    let span = ex - sx;
    let slope = sdiv(ey - sy, span);
    let head = if t > frac1 {
        ex
    } else {
        sdiv(t, frac1) * span + sx
    };
    let tail = if frac0 > t {
        sx
    } else {
        sdiv(t - frac0, 1.0f32 - frac0) * span + sx
    };
    let on_line = |x: f32| -> (f32, f32) { (x, (x - sx) * slope + sy) };
    let block2 = || -> (f32, f32) {
        if tail > rx {
            if ex > sx {
                return on_line(tail);
            }
            return (rx, ry);
        }
        if !(rx <= tail) && !(sx <= ex) {
            return on_line(tail);
        }
        (rx, ry)
    };
    let (qx, qy) = if rx > head {
        if ex > sx {
            on_line(head)
        } else if !(head <= rx) && !(sx <= ex) {
            on_line(head)
        } else {
            block2()
        }
    } else if head > rx && !(sx <= ex) {
        on_line(head)
    } else {
        block2()
    };
    let d = dist2(px, py, qx, qy);
    if d > radius {
        return 0.0f32;
    }
    let u = clamp01(sdiv(d, radius));
    let mut h = (cosf(u * F32_PI) + 1.0f32) * (depth * 0.5f32);
    if t > END0 {
        h *= 1.0f32 - ((t - END0) / END1);
    }
    -h
}

/// 四类地形形变标签（`FUN_6f76da70` 类型表）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeformKind {
    Crater,
    Random,
    Ripple,
    Wave,
}

impl DeformKind {
    pub const fn eval_va(self) -> u32 {
        match self {
            Self::Crater => 0x6F77_07D0,
            Self::Ripple => 0x6F77_0DD0,
            Self::Wave => 0x6F77_0920,
            Self::Random => 0x6F77_0C20,
        }
    }
}

/// 0x78B 形变条目全字段镜像。
#[derive(Debug, Clone, PartialEq)]
pub struct DeformEntry {
    pub handle: u32,
    pub active: bool,
    pub permanent: bool,
    /// `+0x0c` 时长负标志（`sets`：`duration < 0` → 永不到期）。
    pub neg_total: bool,
    pub row_a: u32,
    pub col_a: u32,
    pub row_b: u32,
    pub col_b: u32,
    pub flag: u32,
    pub cx: f32,
    pub cy: f32,
    pub half: f32,
    pub kind: DeformKind,
    pub max_loops: i32,
    pub loops: i32,
    pub total: i32,
    pub start: i32,
    pub interval: i32,
    pub last_update: i32,
    pub keys: Vec<f32>,
    pub stopping: bool,
    pub fade_dur: i32,
    pub fade_start: i32,
    pub cols: u32,
    pub grid: Vec<f32>,
    pub baked_corners: usize,
}

/// 逐帧推进记录事件种类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeformStepKind {
    Eval,
    Deactivated,
    Bake,
    End,
}

/// 单步事件 `(handle, kind)`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeformStepEvent {
    pub handle: u32,
    pub kind: DeformStepKind,
}

fn entry_bounds(
    rect: (f32, f32, f32, f32),
    ox: f32,
    oy: f32,
    w: u32,
    h: u32,
) -> (u32, u32, u32, u32) {
    let (ymin, xmin, ymax, xmax) = rect;
    let col_a = 1i32.wrapping_sub(trunc_div_neg((xmin - ox) * -0.0078125f32));
    let col_b = trunc_div_neg((xmax - ox) * 0.0078125f32);
    let row_a = 1i32.wrapping_sub(trunc_div_neg((ymin - oy) * -0.0078125f32));
    let row_b = trunc_div_neg((ymax - oy) * 0.0078125f32);
    let clamp = |v: i32, hi: u32| -> u32 {
        if (v as u32) <= hi {
            v as u32
        } else if v >= 0 {
            hi
        } else {
            0
        }
    };
    (
        clamp(row_a, h),
        clamp(col_a, w),
        clamp(row_b, h),
        clamp(col_b, w),
    )
}

/// 形变管理器（`CTerrain+0x790`，句柄计数从 `0` 起）。
#[derive(Debug, Clone, Default)]
pub struct DeformManager {
    pub now_ms: i32,
    pub next_handle: u32,
    pub entries: Vec<DeformEntry>,
    /// 累积矩形通知 `FUN_6f740e00` 计数。
    pub rect_notifies: usize,
    /// 累积烘焙角点通知 `FUN_6f742890(key, 1)` 计数。
    pub bake_corner_notifies: usize,
}

impl DeformManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn active_count(&self) -> usize {
        self.entries.iter().filter(|e| e.active).count()
    }

    /// `FUN_6f727660(deform, col, row)`（E-0314 增补一 T6 水面形变采样的被调
    /// 体）：取该角点处活跃形变高度。活跃条目按自身格网下标查 `grid`，
    /// 多条命中叠加（**U-W2**：`FUN_6f727660` 体未逐字节，单条目与真字节
    /// `Q3-GATE-1/42` 一致，多条目叠加口径待补证）。
    pub fn corner_height(&self, col: u32, row: u32) -> f32 {
        let mut h = 0.0f32;
        for e in self.entries.iter().filter(|e| e.active) {
            if row < e.row_a || row > e.row_b || col < e.col_a || col > e.col_b {
                continue;
            }
            let idx = (row - e.row_a) * e.cols + (col - e.col_a);
            if let Some(v) = e.grid.get(idx as usize) {
                h += *v;
            }
        }
        h
    }

    /// 世界点处水面形变高度（[`Self::corner_height`] 的取点式封装；`FUN_6f7231a0`
    /// →`div (cols+1)`→`FUN_6f727660` 链的角点归位部分）。域外 `0.0`。
    pub fn height_at(&self, terrain: &TerrainGrid, x: f32, y: f32) -> f32 {
        match terrain.corner_cell(x, y) {
            Some((col, row)) => self.corner_height(col, row),
            None => 0.0f32,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn insert_entry(
        &mut self,
        terrain: &TerrainGrid,
        kind: DeformKind,
        keys: Vec<f32>,
        total: i32,
        interval: i32,
        count: i32,
        permanent: bool,
        rect: (f32, f32, f32, f32),
        flag: u32,
    ) -> u32 {
        let handle = self.next_handle;
        self.next_handle = self.next_handle.wrapping_add(1);
        let (row_a, col_a, row_b, col_b) = entry_bounds(
            rect,
            terrain.origin_x(),
            terrain.origin_y(),
            terrain.width(),
            terrain.height(),
        );
        let cols = if col_b >= col_a { col_b - col_a + 1 } else { 0 };
        let rows = if row_b >= row_a { row_b - row_a + 1 } else { 0 };
        let cy = (rect.0 + rect.2) * 0.5f32;
        let cx = (rect.1 + rect.3) * 0.5f32;
        let span_x = rect.3 - rect.1;
        let span_y = rect.2 - rect.0;
        let half = (if span_x >= span_y { span_x } else { span_y }) * 0.5f32;
        let entry = DeformEntry {
            handle,
            active: true,
            permanent,
            neg_total: total < 0,
            row_a,
            col_a,
            row_b,
            col_b,
            flag,
            cx,
            cy,
            half,
            kind,
            max_loops: if count >= 1 { count } else { 1 },
            loops: 0,
            total: total.wrapping_abs(),
            start: self.now_ms,
            interval,
            last_update: self.now_ms,
            keys,
            stopping: false,
            fade_dur: 0,
            fade_start: 0,
            cols,
            grid: vec![0.0f32; (rows * cols) as usize],
            baked_corners: 0,
        };
        if let Some(slot) = self.entries.iter_mut().find(|e| !e.active) {
            *slot = entry;
        } else {
            self.entries.push(entry);
        }
        handle
    }

    /// `TerrainDeformCrater@0x6f1f8b00`。
    #[allow(clippy::too_many_arguments)]
    pub fn create_crater(
        &mut self,
        terrain: &TerrainGrid,
        x: f32,
        y: f32,
        radius: f32,
        depth: f32,
        duration: i32,
        permanent: bool,
    ) -> u32 {
        let total = duration;
        let keys = vec![
            x,
            y,
            radius,
            depth,
            sdiv(cvt_ss(duration), cvt_ss(total)),
            sdiv(cvt_ss(duration), cvt_ss(total)),
            0.0f32,
        ];
        let rect = (y - radius, x - radius, y + radius, x + radius);
        self.insert_entry(
            terrain,
            DeformKind::Crater,
            keys,
            total,
            0,
            1,
            permanent,
            rect,
            1,
        )
    }

    /// `TerrainDeformRandom@0x6f1f8b60`。
    #[allow(clippy::too_many_arguments)]
    pub fn create_random(
        &mut self,
        terrain: &TerrainGrid,
        x: f32,
        y: f32,
        radius: f32,
        min_delta: f32,
        max_delta: f32,
        duration: i32,
        update_interval: i32,
    ) -> u32 {
        let keys = vec![x, y, radius, min_delta, max_delta];
        let rect = (y - radius, x - radius, y + radius, x + radius);
        self.insert_entry(
            terrain,
            DeformKind::Random,
            keys,
            duration,
            update_interval,
            1,
            false,
            rect,
            1,
        )
    }

    /// `TerrainDeformRipple@0x6f1f8bc0`。
    #[allow(clippy::too_many_arguments)]
    pub fn create_ripple(
        &mut self,
        terrain: &TerrainGrid,
        x: f32,
        y: f32,
        radius: f32,
        depth: f32,
        duration: i32,
        count: i32,
        space_waves: f32,
        time_waves: f32,
        radius_start_pct: f32,
        limit_neg: bool,
    ) -> u32 {
        let keys = vec![
            x,
            y,
            radius,
            depth,
            space_waves * F32_PI,
            time_waves * F32_PI,
            radius_start_pct,
            f32::from_bits(u32::from(limit_neg)),
        ];
        let rect = (y - radius, x - radius, y + radius, x + radius);
        self.insert_entry(
            terrain,
            DeformKind::Ripple,
            keys,
            duration,
            0,
            count,
            false,
            rect,
            1,
        )
    }

    /// `TerrainDeformWave@0x6f1f8c60`。
    #[allow(clippy::too_many_arguments)]
    pub fn create_wave(
        &mut self,
        terrain: &TerrainGrid,
        x: f32,
        y: f32,
        dir_x: f32,
        dir_y: f32,
        distance: f32,
        speed: f32,
        radius: f32,
        depth: f32,
        trail_time: i32,
        count: i32,
    ) -> u32 {
        let ln = sqrtf(fsq(dir_x) + fsq(dir_y));
        let inv = sdiv(1.0f32, ln);
        let ey = (inv * dir_y) * distance + y;
        let ex = (inv * dir_x) * distance + x;
        let neg_dy = f32::from_bits((ey - y).to_bits() ^ 0x8000_0000);
        let dx = ex - x;
        let len2 = sqrtf((fsq(dx) + fsq(neg_dy)) + 0.0f32);
        let inv2 = sdiv(1.0f32, len2);
        let ux = inv2 * dx;
        let uy = inv2 * neg_dy;
        let travel = sdiv(distance, speed);
        let travel_ms = trunc_div_neg(travel * 1000.0f32);
        let total = travel_ms.wrapping_add(trail_time);
        let frac_trail = sdiv(cvt_ss(trail_time), cvt_ss(total));
        let frac_move = sdiv(cvt_ss(travel_ms), cvt_ss(total));
        let keys = vec![x, y, ex, ey, radius, depth, frac_trail, frac_move, uy, ux];
        let min_x = if ex > x { x } else { ex };
        let max_x = if x > ex { x } else { ex };
        let min_y = if ey > y { y } else { ey };
        let max_y = if y > ey { y } else { ey };
        let rect = (
            min_y - radius,
            min_x - radius,
            max_y + radius,
            max_x + radius,
        );
        self.insert_entry(
            terrain,
            DeformKind::Wave,
            keys,
            total,
            0,
            count,
            false,
            rect,
            0,
        )
    }

    /// `TerrainDeformStop@0x6f1f8c40 → FUN_6f73df20`。
    pub fn stop(&mut self, handle: u32, fade_duration_ms: i32) -> bool {
        for e in &mut self.entries {
            if e.active && e.handle == handle {
                e.stopping = true;
                e.fade_dur = fade_duration_ms;
                e.fade_start = self.now_ms;
                return true;
            }
        }
        false
    }

    /// `TerrainDeformStopAll@0x6f1f8c50 → FUN_6f71d390`：立即失活、不淡出、不烘焙；每活条发一次矩形通知。
    pub fn stop_all(&mut self) -> usize {
        let mut stopped = 0usize;
        for e in &mut self.entries {
            if e.active {
                e.active = false;
                stopped += 1;
                self.rect_notifies += 1;
            }
        }
        stopped
    }

    /// `FUN_6f73fa20(dm, dt)` 逐帧演化（返回本帧事件表，同时刷新地形永久烘焙与脏通知计数）。
    pub fn step<I>(
        &mut self,
        terrain: &mut TerrainGrid,
        dt: f32,
        rng_raws: &mut I,
    ) -> Vec<DeformStepEvent>
    where
        I: Iterator<Item = u32>,
    {
        let mut events = Vec::new();
        self.now_ms = self.now_ms.wrapping_add(cvt_i32(dt * 1000.0f32));
        let now = self.now_ms;
        let w = terrain.width();
        for e in &mut self.entries {
            if !e.active {
                continue;
            }
            if e.interval != 0
                && e.last_update > e.start
                && (now.wrapping_sub(e.last_update) as u32) < (e.interval as u32)
            {
                continue;
            }
            let mut phase = 1.0f32;
            if e.total != 0 {
                let mut tf = sdiv(
                    cvtu_ss(now.wrapping_sub(e.start) as u32),
                    cvtu_ss(e.total as u32),
                );
                if !(tf <= 1.0f32) {
                    loop {
                        tf -= 1.0f32;
                        e.loops = e.loops.wrapping_add(1);
                        if !(tf > 1.0f32) {
                            break;
                        }
                    }
                    e.start = now.wrapping_sub(cvt_i32(cvt_ss(e.total) * tf));
                }
                phase = tf;
            }
            let finished = !e.neg_total && e.loops >= e.max_loops;
            if finished {
                phase = 1.0f32;
            }
            let res = eval_entry(e, now, phase, terrain.records(), w, rng_raws);
            self.rect_notifies += 1;
            e.last_update = now;
            events.push(DeformStepEvent {
                handle: e.handle,
                kind: res,
            });
            if finished {
                if e.permanent {
                    let baked = bake_entry(e, terrain, w);
                    self.bake_corner_notifies += baked;
                    events.push(DeformStepEvent {
                        handle: e.handle,
                        kind: DeformStepKind::Bake,
                    });
                }
                self.rect_notifies += 1;
                e.active = false;
                events.push(DeformStepEvent {
                    handle: e.handle,
                    kind: DeformStepKind::End,
                });
            }
        }
        events
    }
}

fn eval_entry<I>(
    e: &mut DeformEntry,
    now: i32,
    phase: f32,
    recs: &[CornerRecord],
    w: u32,
    rng_raws: &mut I,
) -> DeformStepKind
where
    I: Iterator<Item = u32>,
{
    let mut fade = 1.0f32;
    if e.stopping {
        let f = if e.fade_dur != 0 {
            let v = sdiv(
                cvtu_ss(now.wrapping_sub(e.fade_start) as u32),
                cvtu_ss(e.fade_dur as u32),
            );
            if !(v < 1.0f32) {
                1.0f32
            } else {
                v
            }
        } else {
            1.0f32
        };
        fade = 1.0f32 - f;
        if f == 1.0f32 {
            e.active = false;
            return DeformStepKind::Deactivated;
        }
    }
    let s = sdiv(cvt_ss(e.loops) + phase, cvt_ss(e.max_loops));
    let half_sq = e.half * e.half;
    let stride = w + 1;
    for r in e.row_a..=e.row_b {
        for c in e.col_a..=e.col_b {
            let rec0 = recs[(stride * r + c) as usize].rec0;
            let (px, py) = CornerRecord::decode_xy(rec0);
            if e.flag != 0 {
                let d2 = fsq(py - e.cy) + fsq(px - e.cx);
                if d2 > half_sq {
                    continue;
                }
            }
            let mut h = match e.kind {
                DeformKind::Crater => eval_crater(px, py, phase, &e.keys),
                DeformKind::Ripple => eval_ripple(px, py, phase, &e.keys, s),
                DeformKind::Wave => eval_wave(px, py, phase, &e.keys),
                DeformKind::Random => {
                    let raw = rng_raws.next().unwrap_or(0);
                    eval_random(px, py, phase, &e.keys, raw)
                }
            };
            if e.stopping {
                h *= fade;
            }
            e.grid[((r - e.row_a) * e.cols + (c - e.col_a)) as usize] = h;
        }
    }
    DeformStepKind::Eval
}

fn bake_entry(e: &mut DeformEntry, terrain: &mut TerrainGrid, w: u32) -> usize {
    let stride = w + 1;
    let mut baked = 0usize;
    for r in e.row_a..=e.row_b {
        for c in e.col_a..=e.col_b {
            let i = (stride * r + c) as usize;
            let rec0 = terrain.records()[i].rec0;
            let base = CornerRecord::decode_base_z(rec0);
            let d = e.grid[((r - e.row_a) * e.cols + (c - e.col_a)) as usize];
            let new_z = cvt_i32(((d + base) + 2048.0f32) * 4.0f32) as u32;
            // U-4：按真字节 `FUN_6f7232a0` 复刻未掩码 `or` 写回。
            terrain.records_mut()[i].rec0 = (rec0 & 0xFFFF_C000) | new_z;
            let key = terrain.records()[i].key_word & 0x3FFFF;
            terrain.dirty_log.corner_notifies.push((key, 1));
            e.baked_corners += 1;
            baked += 1;
        }
    }
    baked
}
