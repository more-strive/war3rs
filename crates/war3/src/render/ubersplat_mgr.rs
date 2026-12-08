//! `CTerrainUberSplats` 管理器与站 19 纯色刷（E-0300 增补十五 SPLAT-EV2 §A／§E 契约 S-EV2-1
//! 消费·w44㉞ SPLAT-W5 写码窗；零新 REA job）。
//!
//! # 证据契约（`docs/evidence/e0300.md` 增补十五 §A；摘要 `e0300-splat-ev-{static,emu}.txt`）
//!
//! 两链严格分治：
//! 1. **每帧推进（世界更新期）**：`CWorldFrameWar3::Update` (`FUN_6f368480`) 两站
//!    （`0x6f368837 dt=5.0f`、`0x6f368892 dt=[esi+0x238]`）→ `FUN_6f770670`（步 1 走查器
//!    `FUN_6f7414b0` → 步 6 `FUN_6f742860(dt)`）→ `FUN_6f7276d0`（惰性建 0x24B 管理器）→
//!    [`CTerrainUberSplats::advance`]（`FUN_6f7426d0` 逆序遍历 `[+8]/[+0xc]`）→
//!    [`UberSplatRecord::advance`]（`FUN_6f73ec80`）：
//!    - 槽无效（`[+0x2c]==-1`）或 `dt <= 1/256.0f (0x3b800000)` 早退返 `true`；
//!    - `ticks = FUN_6f7712e0(dt * 256.0f)`（1/256s 定点）；单次加 `ticks` 同帧级联穿透
//!      `0(Birth) → 1(Pause) → 2(Decay)`；`paused(+0x48)!=0` 在态 1 冻结 `elapsed=birth`；
//!      态 2 `elapsed >= total` 调 `FUN_6f736750` 释 0xa0 槽、置 `slot=-1`/`elapsed=0` 返
//!      `false`，管理器将该项下标压入空闲栈 `[+0x14..+0x20]`（对拍 E3a/E3b）。
//! 2. **站 19 前置色刷（渲染期）**：`FUN_6f7378d0`（case `0xe` 唯一 E9 尾跳 `0x6f76f13e`，门
//!    `[terrain+0x970]&0x4000`）→ `FUN_6f7276d0` → [`CTerrainUberSplats::apply_station19_colors`]
//!    （`FUN_6f7376b0`，全镜像唯一 E8 `0x6f7378ea`，逆序遍历）→ [`UberSplatRecord::apply_color`]
//!    （`FUN_6f7369f0`，全镜像唯一 E8 `0x6f7376c7`）→ `FUN_6f737400(4, 0)`：
//!    - **不推进时间、不切状态、不销槽、不置脏位**，仅写 `[slot+0x48]` 常量色（对拍 E2）；
//!    - 态 0：`t = f32(f64(elapsed)) / f32(f64(birth))`，通道 `u8(cvttss2si(delta0_k * t + start_k))`；
//!    - 态 1：直传 `mid_color(+0x34)`；
//!    - 态 2：`t = f32(f64(elapsed - pause - birth)) / f32(f64(decay))`，通道
//!      `u8(cvttss2si(delta1_k * t + mid_k))`（复用 [`crate::math::cvtt::cvttss2si_i32`]）。
//! 3. **建站／完结／复位／销毁／旗标**：
//!    - `FUN_6f7290b0`（0x50B 初始化）：`eps = 2^-22 (0x34800000)`，`abs(birthTime)<eps ⇒ state=1`、
//!      `abs(pauseTime)<eps ⇒ paused(+0x48)=1`（无限驻留态 1）；建槽 `size={2r,2r}`、`origin={r,r}`、
//!      `imageType=4`（对拍 E1a/E1b）；
//!    - `FUN_6f73eb00`（[`UberSplatRecord::finish`]）：置 `paused=0, state=2`，若 `elapsed < birth`
//!      冻结当前插值色入 `mid(+0x34)` 并重算 `delta1`，随后置 `elapsed = birth + pause`（对拍 E3c）；
//!    - `FUN_6f738df0`（[`UberSplatRecord::reset`]）：`state==0 → 0`、`state==1 → birth`、
//!      `else → birth + pause`；
//!    - 装饰静态 UberSplat `FUN_6f74de40` 直调 `FUN_6f713250(..., 4)` 不入管理器，不受本管理器作用。
//!
//! # 边界（如实）
//!
//! - 原版 `FUN_6f7369f0` / `FUN_6f73eb00` 通道截断取低字节 `al`（无 `[0,255]` 饱和截断），本层按
//!   真字节定性转录，不引入猜测饱和。
//! - 管理器自身不持 `FallbackRegistry` 指针（产品显式传 `&mut FallbackRegistry`），每帧宿主调用
//!   点（`world_entry`/`IdleTick`）归帧宿主窗接线。

use crate::math::cvtt::cvttss2si_i32;
use crate::render::terrain_cliff_fallback::{
    FallbackRegistry, TextureInstall, CLASS_UBERSPLAT, SLOT_GATE_20, SLOT_GATE_40, SLOT_SHOWN,
    SLOT_VISIBLE,
};

// ── 地址与常量锚（E-0300 增补十五 §A；static A1–A8） ──

/// `FUN_6f7378d0`（站 19 编排：门 `0x4000` → `6f7276d0` → `6f7376b0` → `6f737400(4,0)`）。
pub const FN_STATION19_DISPATCH: u32 = 0x6f73_78d0;
/// `FUN_6f7378d0` 全镜像唯一调用方（case `0xe` 尾跳 `E9`）。
pub const STATION19_ONLY_CALLER: u32 = 0x6f76_f13e;
/// `FUN_6f7276d0`（惰性建 0x24B `CTerrainUberSplats` 管理器入 `[terrain+0xb0]`）。
pub const FN_GET_OR_CREATE_MGR: u32 = 0x6f72_76d0;
/// `FUN_6f70cba0`（`CTerrainUberSplats` ctor：清零 `+0x04..+0x20`，存 `[+0]=terrain*`）。
pub const FN_MGR_CTOR: u32 = 0x6f70_cba0;
/// `FUN_6f7376b0`（站 19 前置逆序色刷体，17 条；唯一 E8 `0x6f7378ea`）。
pub const FN_STATION19_COLOR_BRUSH: u32 = 0x6f73_76b0;
/// `FUN_6f7376b0` 全镜像唯一调用站。
pub const STATION19_COLOR_BRUSH_CALLER: u32 = 0x6f73_78ea;
/// `FUN_6f7369f0`（单项三态纯色刷体，131 条；唯一 E8 `0x6f7376c7`）。
pub const FN_ITEM_COLOR_BRUSH: u32 = 0x6f73_69f0;
/// `FUN_6f7369f0` 全镜像唯一调用站。
pub const ITEM_COLOR_BRUSH_CALLER: u32 = 0x6f73_76c7;
/// `FUN_6f72e0e0`（槽有效谓词 `[+0x2c] != -1`，4 条；全镜像 6 站）。
pub const FN_ITEM_VALID: u32 = 0x6f72_e0e0;
/// `FUN_6f72e0e0` 全镜像 6 处调用站（static A5）。
pub const ITEM_VALID_STATIONS: [u32; 6] = [
    0x6f73_6353,
    0x6f73_69f7,
    0x6f73_cf06,
    0x6f73_cf36,
    0x6f73_dd96,
    0x6f73_ec86,
];
/// `FUN_6f742860`（帧推进包装：步 6 `0x6f7706f5`）。
pub const FN_TERRAIN_ADVANCE_WRAPPER: u32 = 0x6f74_2860;
/// `FUN_6f7426d0`（管理器帧推进：逆序调 `6f73ec80`，返 0 压空闲栈）。
pub const FN_MGR_ADVANCE: u32 = 0x6f74_26d0;
/// `FUN_6f73ec80`（单项帧推进 1/256s 状态机，55 条；唯一 E8 `0x6f7426f9`）。
pub const FN_ITEM_ADVANCE: u32 = 0x6f73_ec80;
/// `FUN_6f713ca0`（管理器创建项：空闲栈弹出优先，败则压回返 -1）。
pub const FN_MGR_CREATE: u32 = 0x6f71_3ca0;
/// `FUN_6f7290b0`（0x50B 项初始化，133 条；唯一 E8 `0x6f713dd3`）。
pub const FN_ITEM_CREATE: u32 = 0x6f72_90b0;
/// `FUN_6f7233c0`（管理器 Finish 包装）。
pub const FN_MGR_FINISH: u32 = 0x6f72_33c0;
/// `FUN_6f73eb00`（`FinishUberSplat` 本体，74 条）。
pub const FN_ITEM_FINISH: u32 = 0x6f73_eb00;
/// `FUN_6f738dd0`（管理器 Reset 包装）。
pub const FN_MGR_RESET: u32 = 0x6f73_8dd0;
/// `FUN_6f738df0`（`ResetUberSplat` 本体，14 条）。
pub const FN_ITEM_RESET: u32 = 0x6f73_8df0;
/// `FUN_6f736910`（管理器 Destroy 包装：调 `6f736350` 后压空闲栈）。
pub const FN_MGR_DESTROY: u32 = 0x6f73_6910;
/// `FUN_6f736350`（单项 Destroy：有效时调 `6f736750` 释槽置 `-1`）。
pub const FN_ITEM_DESTROY: u32 = 0x6f73_6350;
/// `FUN_6f73cf90`（管理器设 bit5+bit2）。
pub const FN_MGR_FLAG_RENDER: u32 = 0x6f73_cf90;
/// `FUN_6f73cfb0`（管理器设 bit6）。
pub const FN_MGR_FLAG_RENDER_ALWAYS: u32 = 0x6f73_cfb0;
/// `FUN_6f73de00`（管理器设 bit1 显隐）。
pub const FN_MGR_FLAG_SHOW: u32 = 0x6f73_de00;
/// `FUN_6f7712e0`（`ftol_u32`：f32→u32 向零截断）。
pub const FN_FTOL_U32: u32 = 0x6f77_12e0;
/// `FUN_6f74de40`（装饰静态 UberSplat：直调 `FUN_6f713250(..., 4)`，不入本管理器）。
pub const FN_STATIC_DOODAD_UBERSPLAT: u32 = 0x6f74_de40;
/// `FUN_6f7276d0` 全镜像 12 处调用站（static A8：渲染 1/推进 1/创建 2/克隆 1/完结 1/销毁 1/复位 1/旗标 4）。
pub const MGR_ACCESS_STATIONS: [u32; 12] = [
    0x6f73_78df,
    0x6f74_2866,
    0x6f76_d7e5,
    0x6f76_d8bb,
    0x6f76_dafd,
    0x6f76_db72,
    0x6f76_db86,
    0x6f76_f02d,
    0x6f76_f1bd,
    0x6f76_f7ee,
    0x6f76_f80e,
    0x6f76_f92e,
];

/// `dt` 推进最小门阈 `[0x6f95be14]`＝`1/256.0f`（`0x3b80_0000`）；`dt <= DT_MIN` 早退返 1。
pub const DT_MIN_BITS: u32 = 0x3b80_0000;
/// `DT_MIN` 浮点值。
pub const DT_MIN: f32 = f32::from_bits(DT_MIN_BITS);
/// 定点刻度 `[0x6f994ed0]`＝`256.0f`（`0x4380_0000`，每秒 256 步）。
pub const TICK_SCALE_BITS: u32 = 0x4380_0000;
/// `TICK_SCALE` 浮点值。
pub const TICK_SCALE: f32 = f32::from_bits(TICK_SCALE_BITS);
/// 零时长判据阈值 `[0x6f95a884]`＝`2^-22`（`0x3480_0000`）。
pub const TIME_EPS_BITS: u32 = 0x3480_0000;
/// `TIME_EPS` 浮点值。
pub const TIME_EPS: f32 = f32::from_bits(TIME_EPS_BITS);
/// 站 19 编排门位（`[terrain+0x970] & 0x4000`）。
pub const STATION19_GATE_BIT: u32 = 0x4000;
/// `CTerrainUberSplats` 对象大小（`push 0x24`）。
pub const MGR_STRUCT_SIZE: usize = 0x24;
/// 单项记录大小（`push 0x50`）。
pub const ITEM_STRUCT_SIZE: usize = 0x50;

/// UberSplat 三阶段状态（`[item+0x4c]`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum UberSplatState {
    /// `0`：出生渐变阶段（`start_color → mid_color`）。
    Birth = 0,
    /// `1`：驻留阶段（恒输出 `mid_color`；`paused=true` 时无限驻留）。
    Pause = 1,
    /// `2`：衰变渐变阶段（`mid_color → end_color`，到期销槽）。
    Decay = 2,
}

impl UberSplatState {
    /// 原始 u32 编码。
    pub const fn as_u32(self) -> u32 {
        self as u32
    }
}

/// 建站参数（`FUN_6f7290b0` 除 `terrain` 外的九参）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UberSplatCreateParams<'a> {
    /// 世界位置（`[ebp+0x08]`）。
    pub pos: [f32; 3],
    /// 半径（`[ebp+0x0c]`；建槽传 `size={2r, 2r}`, `origin={r, r}`）。
    pub radius: f32,
    /// 出生起点色（`[ebp+0x10]`，`0xAARRGGBB`）。
    pub start_color: u32,
    /// 驻留中段色（`[ebp+0x14]`，`0xAARRGGBB`）。
    pub mid_color: u32,
    /// 衰变终点色（`[ebp+0x18]`，`0xAARRGGBB`）。
    pub end_color: u32,
    /// 出生时长（秒，`[ebp+0x1c]`；`abs < 2^-22 ⇒ state=Pause`）。
    pub birth_time: f32,
    /// 驻留时长（秒，`[ebp+0x20]`；`abs < 2^-22 ⇒ paused=true` 无限驻留）。
    pub pause_time: f32,
    /// 衰变时长（秒，`[ebp+0x24]`）。
    pub decay_time: f32,
    /// 贴图路径（`[ebp+0x28]`）。
    pub file: &'a str,
}

/// `CTerrainUberSplats` 单项记录（原版 0x50B 布局；字段均带 `+0xNN` 原版偏移注记）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UberSplatRecord {
    /// `+0x04` 已流逝定点步数（1/256s）。
    pub elapsed: u32,
    /// `+0x08` 总步数（`birth_ticks + pause_ticks + decay_ticks`）。
    pub total_ticks: u32,
    /// `+0x0c..+0x18` Birth 段四通道差值 `[dA, dR, dG, dB]`（`mid_k - start_k`）。
    pub delta0: [i32; 4],
    /// `+0x1c..+0x28` Decay 段四通道差值 `[dA, dR, dG, dB]`（`end_k - mid_k`）。
    pub delta1: [i32; 4],
    /// `+0x2c` 绑定的 0xa0 槽号（原版 `-1 = 0xffffffff` 为无效 `None`）。
    pub slot: Option<usize>,
    /// `+0x30` 出生起点色（`0xAARRGGBB`）。
    pub start_color: u32,
    /// `+0x34` 驻留中段色（`0xAARRGGBB`；`Finish` 在 birth 中途冻结写入此槽）。
    pub mid_color: u32,
    /// `+0x38` 衰变终点色（`0xAARRGGBB`）。
    pub end_color: u32,
    /// `+0x3c` Birth 段步数。
    pub birth_ticks: u32,
    /// `+0x40` Pause 段步数。
    pub pause_ticks: u32,
    /// `+0x44` Decay 段步数。
    pub decay_ticks: u32,
    /// `+0x48` 无限驻留旗（`abs(pause_time) < 2^-22` 置真，直至 `finish` 清零）。
    pub paused: bool,
    /// `+0x4c` 当前阶段（0/1/2）。
    pub state: UberSplatState,
}

impl Default for UberSplatRecord {
    /// 对应 `FUN_6f70cb70`：槽号无效（`-1`），色与计数清零。
    fn default() -> Self {
        Self {
            elapsed: 0,
            total_ticks: 0,
            delta0: [0; 4],
            delta1: [0; 4],
            slot: None,
            start_color: 0,
            mid_color: 0,
            end_color: 0,
            birth_ticks: 0,
            pause_ticks: 0,
            decay_ticks: 0,
            paused: false,
            state: UberSplatState::Birth,
        }
    }
}

impl UberSplatRecord {
    /// `FUN_6f72e0e0`：槽有效谓词（`[+0x2c] != -1`）。
    #[inline]
    pub const fn is_valid(&self) -> bool {
        self.slot.is_some()
    }

    /// `FUN_6f7290b0`：初始化 0x50B 记录并向 `registry` 建 `CLASS_UBERSPLAT (4)` 槽；
    /// 纹理装载失败返 `false`（`slot = None`）。
    pub fn init(
        &mut self,
        params: &UberSplatCreateParams<'_>,
        registry: &mut FallbackRegistry,
        install_texture: &mut TextureInstall,
    ) -> bool {
        // 0x6f7290bd: FUN_6f732ba0 若本记录已有旧槽先释槽
        if let Some(old_slot) = self.slot.take() {
            registry.remove(old_slot);
        }
        self.elapsed = 0;
        // 0x6f7290c2..0x6f72912d: abs(birth - 0.0) < 2^-22 => state=1; abs(pause - 0.0) < 2^-22 => paused=1
        self.state = if (params.birth_time - 0.0_f32).abs() < TIME_EPS {
            UberSplatState::Pause
        } else {
            UberSplatState::Birth
        };
        self.paused = (params.pause_time - 0.0_f32).abs() < TIME_EPS;
        self.delta0 = color_deltas(params.start_color, params.mid_color);
        self.delta1 = color_deltas(params.mid_color, params.end_color);

        let diameter = params.radius * 2.0_f32;
        let slot_idx = registry.create_slot(
            CLASS_UBERSPLAT,
            params.file,
            [diameter, diameter],
            [params.radius, params.radius],
            params.pos,
            install_texture,
        );
        let Some(idx) = slot_idx else {
            self.slot = None;
            return false;
        };
        self.slot = Some(idx);
        self.start_color = params.start_color;
        self.mid_color = params.mid_color;
        self.end_color = params.end_color;
        self.birth_ticks = ftol_u32(params.birth_time * TICK_SCALE);
        self.pause_ticks = ftol_u32(params.pause_time * TICK_SCALE);
        self.decay_ticks = ftol_u32(params.decay_time * TICK_SCALE);
        self.total_ticks = self
            .birth_ticks
            .wrapping_add(self.pause_ticks)
            .wrapping_add(self.decay_ticks);
        true
    }

    /// 计算当前阶段呈色（`FUN_6f7369f0` 三态纯函数投影；无效槽返 `None`）。
    pub fn sample_color(&self) -> Option<u32> {
        if !self.is_valid() {
            return None;
        }
        match self.state {
            UberSplatState::Birth => Some(lerp_argb_ticks(
                self.start_color,
                self.delta0,
                self.elapsed,
                self.birth_ticks,
            )),
            UberSplatState::Pause => Some(self.mid_color),
            UberSplatState::Decay => {
                let num = self
                    .elapsed
                    .wrapping_sub(self.pause_ticks)
                    .wrapping_sub(self.birth_ticks);
                Some(lerp_argb_ticks(
                    self.mid_color,
                    self.delta1,
                    num,
                    self.decay_ticks,
                ))
            }
        }
    }

    /// `FUN_6f7369f0`（站 19 纯色刷）：有效时算色并经 `FUN_6f73c7c0` 写 `[slot+0x48]`；
    /// **零脏位、不推进时间、不切状态、不销槽**。返回实际写入的 `(slot_idx, color)`。
    pub fn apply_color(&self, registry: &mut FallbackRegistry) -> Option<(usize, u32)> {
        let slot_idx = self.slot?;
        let color = self.sample_color()?;
        if let Some(slot) = registry.slot_mut(slot_idx) {
            // FUN_6f73c7c0 仅写 [+0x48]，不动 flags（零脏位）
            slot.color = color;
        }
        Some((slot_idx, color))
    }

    /// `FUN_6f73ec80`（每帧单项推进）：返回 `true`（存活/早退）或 `false`（到期已销槽，
    /// 由管理器压空闲栈）。`dt <= 1/256.0f` 早退；单次加 `ticks` 同帧级联穿透 `0→1→2`。
    pub fn advance(&mut self, dt: f32, registry: &mut FallbackRegistry) -> bool {
        let Some(slot_idx) = self.slot else {
            return true;
        };
        if !(dt > DT_MIN) {
            return true;
        }
        let mut ticks = ftol_u32(dt * TICK_SCALE);
        if self.state == UberSplatState::Birth {
            self.elapsed = self.elapsed.wrapping_add(ticks);
            ticks = 0;
            if self.elapsed >= self.birth_ticks {
                self.state = UberSplatState::Pause;
            }
        }
        if self.state == UberSplatState::Pause {
            if self.paused {
                self.elapsed = self.birth_ticks;
            } else {
                self.elapsed = self.elapsed.wrapping_add(ticks);
                ticks = 0;
                let end_pause = self.pause_ticks.wrapping_add(self.birth_ticks);
                if self.elapsed >= end_pause {
                    self.state = UberSplatState::Decay;
                }
            }
        }
        if self.state == UberSplatState::Decay {
            self.elapsed = self.elapsed.wrapping_add(ticks);
            if self.elapsed >= self.total_ticks {
                registry.remove(slot_idx);
                self.slot = None;
                self.elapsed = 0;
                return false;
            }
        }
        true
    }

    /// `FUN_6f73eb00`（`FinishUberSplat`）：清 `paused`、置 `state=Decay`；若仍在 birth
    /// 中途（`elapsed < birth_ticks`），冻结当前插值色写入 `mid_color(+0x34)` 并重算
    /// `delta1`；最终置 `elapsed = birth_ticks + pause_ticks`。
    pub fn finish(&mut self) {
        let el = self.elapsed;
        let birth = self.birth_ticks;
        self.paused = false;
        self.state = UberSplatState::Decay;
        if el < birth {
            let frozen = lerp_argb_ticks(self.start_color, self.delta0, el, birth);
            self.mid_color = frozen;
            self.delta1 = color_deltas(frozen, self.end_color);
        }
        self.elapsed = self.pause_ticks.wrapping_add(self.birth_ticks);
    }

    /// `FUN_6f738df0`（`ResetUberSplat`）：按当前阶段复位 `elapsed` 至阶段起点。
    pub fn reset(&mut self) {
        self.elapsed = match self.state {
            UberSplatState::Birth => 0,
            UberSplatState::Pause => self.birth_ticks,
            UberSplatState::Decay => self.pause_ticks.wrapping_add(self.birth_ticks),
        };
    }

    /// `FUN_6f736350`（单项销毁）：有效时释 0xa0 槽并置 `slot=None`。返回被释放的槽号。
    pub fn destroy(&mut self, registry: &mut FallbackRegistry) -> Option<usize> {
        let slot_idx = self.slot.take()?;
        registry.remove(slot_idx);
        Some(slot_idx)
    }
}

/// `CTerrainUberSplats` 管理器（原版 0x24B：`+0x08/+0x0c` 项表、`+0x14..+0x20` 空闲下标栈）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CTerrainUberSplats {
    /// `+0x08/+0x0c` 项指针数组（产品直接值持有）。
    items: Vec<UberSplatRecord>,
    /// `+0x14..+0x20` 空闲项下标栈（LIFO；过期或销毁压栈、创建优先弹栈复用）。
    free_stack: Vec<usize>,
}

impl CTerrainUberSplats {
    /// `FUN_6f70cba0`：空管理器。
    pub fn new() -> Self {
        Self::default()
    }

    /// 总项数（`[mgr+0x08]`，含已销毁待复用项）。
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// 是否为空管理器。
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// 空闲栈快照（`[mgr+0x18]/[+0x1c]`，审计/对拍面）。
    pub fn free_stack(&self) -> &[usize] {
        &self.free_stack
    }

    /// 按管理器句柄取只读项。
    pub fn get(&self, handle: usize) -> Option<&UberSplatRecord> {
        self.items.get(handle)
    }

    /// 按管理器句柄取可变项。
    pub fn get_mut(&mut self, handle: usize) -> Option<&mut UberSplatRecord> {
        self.items.get_mut(handle)
    }

    /// 直接追加一条预设项（测试/执行台向量构造面，镜像 `mgr+0x08/+0x0c` 原数组）。
    pub fn push_record(&mut self, rec: UberSplatRecord) -> usize {
        let idx = self.items.len();
        self.items.push(rec);
        idx
    }

    /// `FUN_6f713ca0`：创建 UberSplat——优先从空闲栈弹出下标复用，否则尾部新配；
    /// 若 `FUN_6f7290b0` 建槽失败则把该下标压回空闲栈并返 `None`。
    pub fn create(
        &mut self,
        params: &UberSplatCreateParams<'_>,
        registry: &mut FallbackRegistry,
        install_texture: &mut TextureInstall,
    ) -> Option<usize> {
        let handle = match self.free_stack.pop() {
            Some(idx) => idx,
            None => {
                let idx = self.items.len();
                self.items.push(UberSplatRecord::default());
                idx
            }
        };
        if self.items[handle].init(params, registry, install_texture) {
            Some(handle)
        } else {
            self.free_stack.push(handle);
            None
        }
    }

    /// `FUN_6f7426d0`（每帧世界更新推进）：逆序 `len-1..=0` 推进全部项，过期者由
    /// [`UberSplatRecord::advance`] 释放 0xa0 槽后将其管理器下标压入 `free_stack`。
    /// 返回本帧到期并回收的 `(handle, removed_slot)` 列表（逆序）。
    pub fn advance(&mut self, dt: f32, registry: &mut FallbackRegistry) -> Vec<(usize, usize)> {
        let mut expired = Vec::new();
        for idx in (0..self.items.len()).rev() {
            let prev_slot = self.items[idx].slot;
            if !self.items[idx].advance(dt, registry) {
                self.free_stack.push(idx);
                if let Some(s) = prev_slot {
                    expired.push((idx, s));
                }
            }
        }
        expired
    }

    /// `FUN_6f7376b0`（站 19 渲染前纯色刷）：逆序 `len-1..=0` 调 [`UberSplatRecord::apply_color`]，
    /// 跳过无效项（`slot==None`）；**零脏位、不推时间、不销槽**。返回写入轨迹 `(slot_idx, color)`。
    pub fn apply_station19_colors(&self, registry: &mut FallbackRegistry) -> Vec<(usize, u32)> {
        let mut writes = Vec::new();
        for idx in (0..self.items.len()).rev() {
            if let Some(w) = self.items[idx].apply_color(registry) {
                writes.push(w);
            }
        }
        writes
    }

    /// `FUN_6f7378d0` 前半编排门：仅当 `ubersplat_gate`（`[terrain+0x970]&0x4000`）为真时执行
    /// [`Self::apply_station19_colors`]；门关则零写返回空表。
    pub fn station19_prepare(
        &self,
        ubersplat_gate: bool,
        registry: &mut FallbackRegistry,
    ) -> Vec<(usize, u32)> {
        if !ubersplat_gate {
            return Vec::new();
        }
        self.apply_station19_colors(registry)
    }

    /// `FUN_6f7233c0` → `FUN_6f73eb00`（`FinishUberSplat`）。越界无操作。
    pub fn finish(&mut self, handle: usize) -> bool {
        let Some(item) = self.items.get_mut(handle) else {
            return false;
        };
        item.finish();
        true
    }

    /// `FUN_6f738dd0` → `FUN_6f738df0`（`ResetUberSplat`）。越界无操作。
    pub fn reset(&mut self, handle: usize) -> bool {
        let Some(item) = self.items.get_mut(handle) else {
            return false;
        };
        item.reset();
        true
    }

    /// `FUN_6f736910` → `FUN_6f736350`（`DestroyUberSplat`）：释 0xa0 槽并将 `handle` 压入
    /// `free_stack`。越界返 `false`。
    pub fn destroy(&mut self, handle: usize, registry: &mut FallbackRegistry) -> bool {
        let Some(item) = self.items.get_mut(handle) else {
            return false;
        };
        item.destroy(registry);
        self.free_stack.push(handle);
        true
    }

    /// `FUN_6f73cf90` → `FUN_6f73cf00`：设置 bit5 (`0x20`) 并无条件置 bit2 (`0x04`)（零脏位）。
    pub fn set_render_flag(
        &self,
        handle: usize,
        enable: bool,
        registry: &mut FallbackRegistry,
    ) -> bool {
        let Some(slot_idx) = self.items.get(handle).and_then(|i| i.slot) else {
            return false;
        };
        let Some(slot) = registry.slot_mut(slot_idx) else {
            return false;
        };
        if enable {
            slot.flags |= SLOT_GATE_20;
        } else {
            slot.flags &= !SLOT_GATE_20;
        }
        slot.flags |= SLOT_VISIBLE;
        true
    }

    /// `FUN_6f73cfb0` → `FUN_6f73cf30`：设置 bit6 (`0x40`)（零脏位）。
    pub fn set_render_always(
        &self,
        handle: usize,
        enable: bool,
        registry: &mut FallbackRegistry,
    ) -> bool {
        let Some(slot_idx) = self.items.get(handle).and_then(|i| i.slot) else {
            return false;
        };
        let Some(slot) = registry.slot_mut(slot_idx) else {
            return false;
        };
        if enable {
            slot.flags |= SLOT_GATE_40;
        } else {
            slot.flags &= !SLOT_GATE_40;
        }
        true
    }

    /// `FUN_6f73de00` → `FUN_6f73dd90`：设置 bit1 (`0x02` `SLOT_SHOWN`，零脏位）。
    pub fn set_shown(&self, handle: usize, shown: bool, registry: &mut FallbackRegistry) -> bool {
        let Some(slot_idx) = self.items.get(handle).and_then(|i| i.slot) else {
            return false;
        };
        let Some(slot) = registry.slot_mut(slot_idx) else {
            return false;
        };
        if shown {
            slot.flags |= SLOT_SHOWN;
        } else {
            slot.flags &= !SLOT_SHOWN;
        }
        true
    }
}

/// `FUN_6f7712e0`（MSVC `_ftol2_sse` 变体，`ecx=1` 限界 `[-2^63, 2^63)`）：
/// f32 向零截断取低 32 位 `u32`；非有限或越界返 `0`（原版 `edx:eax = 0x80000000_00000000`）。
#[inline]
pub fn ftol_u32(v: f32) -> u32 {
    if !v.is_finite() {
        return 0;
    }
    let d = f64::from(v);
    // 0x6fa5aad8 = +2^63, 0x6fa5aad0 = -2^63
    if !(-9_223_372_036_854_775_808.0..9_223_372_036_854_775_808.0).contains(&d) {
        return 0;
    }
    (d.trunc() as i64) as u32
}

/// `[A, R, G, B]` 四通道有符号差值（`to - from`，对应 `+0x0c..+0x18` / `+0x1c..+0x28`）。
#[inline]
pub const fn color_deltas(from: u32, to: u32) -> [i32; 4] {
    [
        ((to >> 24) & 0xff) as i32 - ((from >> 24) & 0xff) as i32,
        ((to >> 16) & 0xff) as i32 - ((from >> 16) & 0xff) as i32,
        ((to >> 8) & 0xff) as i32 - ((from >> 8) & 0xff) as i32,
        (to & 0xff) as i32 - (from & 0xff) as i32,
    ]
}

/// `FUN_6f7369f0` / `FUN_6f73eb00` 共享通道插值：
/// `t = f32(f64(num)) / f32(f64(den))`，各通道 `u8(cvttss2si(delta_k * t + base_k))`（无饱和截断）。
#[inline]
pub fn lerp_argb_ticks(base: u32, deltas: [i32; 4], num: u32, den: u32) -> u32 {
    let t = (f64::from(num) as f32) / (f64::from(den) as f32);
    let shifts = [24u32, 16, 8, 0];
    let mut out = 0u32;
    for (k, &sh) in shifts.iter().enumerate() {
        let b = ((base >> sh) & 0xff) as i32 as f32;
        let v = (deltas[k] as f32) * t + b;
        let byte = (cvttss2si_i32(v) & 0xff) as u32;
        out |= byte << sh;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::terrain_cliff_model::TextureKey;

    fn ok_install(file: &str, _ty: u32) -> Option<TextureKey> {
        Some(TextureKey::Path(file.to_string()))
    }

    #[test]
    fn anchors_and_e1_create() {
        assert_eq!(DT_MIN_BITS, 0x3b80_0000);
        assert_eq!(TICK_SCALE_BITS, 0x4380_0000);
        assert_eq!(TIME_EPS_BITS, 0x3480_0000);
        assert_eq!(MGR_ACCESS_STATIONS.len(), 12);
        let mut reg = FallbackRegistry::new();
        let mut mgr = CTerrainUberSplats::new();
        let mut inst = ok_install;
        let h0 = mgr
            .create(
                &UberSplatCreateParams {
                    pos: [128.0, 256.0, 0.0],
                    radius: 64.0,
                    start_color: 0x0010_2030,
                    mid_color: 0xff40_6080,
                    end_color: 0x0000_0000,
                    birth_time: 1.0,
                    pause_time: 2.0,
                    decay_time: 0.5,
                    file: "splat.blp",
                },
                &mut reg,
                &mut inst,
            )
            .expect("E1a 建站成功");
        let r0 = mgr.get(h0).unwrap();
        assert_eq!(
            (r0.birth_ticks, r0.pause_ticks, r0.decay_ticks),
            (256, 512, 128)
        );
        assert_eq!(r0.total_ticks, 896);
        assert_eq!(r0.delta0, [255, 48, 64, 80]);
        assert_eq!(r0.delta1, [-255, -64, -96, -128]);
        assert_eq!(r0.state, UberSplatState::Birth);
        assert!(!r0.paused);
        let s0 = reg.slot(r0.slot.unwrap()).unwrap();
        assert_eq!(s0.class, CLASS_UBERSPLAT);
        assert_eq!(s0.size_xy, [128.0, 128.0]);
        assert_eq!(s0.origin_xy, [64.0, 64.0]);
        // E1b: birth=0 && pause=0 => state=1, paused=1
        let h1 = mgr
            .create(
                &UberSplatCreateParams {
                    pos: [0.0; 3],
                    radius: 32.0,
                    start_color: 0xffff_ffff,
                    mid_color: 0xff80_8080,
                    end_color: 0,
                    birth_time: 0.0,
                    pause_time: 0.0,
                    decay_time: 1.0,
                    file: "splat.blp",
                },
                &mut reg,
                &mut inst,
            )
            .expect("E1b 建站成功");
        let r1 = mgr.get(h1).unwrap();
        assert_eq!(r1.state, UberSplatState::Pause);
        assert!(r1.paused);
        assert_eq!(r1.total_ticks, 256);
    }

    #[test]
    fn e2_e3_brush_advance_finish_reset() {
        let mut reg = FallbackRegistry::new();
        let mut mgr = CTerrainUberSplats::new();
        let mut inst = ok_install;
        let h = mgr
            .create(
                &UberSplatCreateParams {
                    pos: [0.0; 3],
                    radius: 64.0,
                    start_color: 0x0010_2030,
                    mid_color: 0xff40_6080,
                    end_color: 0x0000_0000,
                    birth_time: 1.0,
                    pause_time: 2.0,
                    decay_time: 0.5,
                    file: "splat.blp",
                },
                &mut reg,
                &mut inst,
            )
            .unwrap();
        // E3a: dt == 1/256 early return
        mgr.get_mut(h).unwrap().elapsed = 10;
        assert!(mgr.advance(DT_MIN, &mut reg).is_empty());
        assert_eq!(mgr.get(h).unwrap().elapsed, 10);
        // E3c: Finish mid-birth at elapsed=128
        mgr.get_mut(h).unwrap().elapsed = 128;
        mgr.get_mut(h).unwrap().paused = true;
        assert!(mgr.finish(h));
        let r = mgr.get(h).unwrap();
        assert_eq!(r.mid_color, 0x7f28_4058);
        assert_eq!(r.delta1, [-127, -40, -64, -88]);
        assert_eq!(r.state, UberSplatState::Decay);
        assert!(!r.paused);
        assert_eq!(r.elapsed, 768);
        // Reset in Decay -> birth + pause
        mgr.get_mut(h).unwrap().elapsed = 800;
        assert!(mgr.reset(h));
        assert_eq!(mgr.get(h).unwrap().elapsed, 768);
    }
}
