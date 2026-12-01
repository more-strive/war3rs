//! provider 带原语（E-0250 增补四事实Y.2／Y.3／Y.7；落码契约 C4／C5／C10
//! 消费；2026-11-26 B2 写码窗，纯消费零新取证）。
//!
//! asm 权威＝`evidence/summaries/e0250e-bodies-asm.txt`：
//! - **bf30** `FUN_6f10bf30(prov,&delta,flag)`＝`FUN_6f10cb20(prov,{零元,零元})`
//!   再 **ce30** `FUN_6f10ce30(prov,&delta,flag)`（加速度增量原语）；
//! - **ce30**：`vel+=delta`→`v²=vel.y²+vel.x²`→`|v²−零元|<2e-7`
//!   （DAT_6fb59468）→`vel={零元,零元}`、节点旗 bit29 清；否则
//!   `speed=软开方(v²)`，`speed>[prov+0x88]`→`FUN_6f10c3c0`（按上限缩放），
//!   `[prov+0x88]>零元`→节点旗 bit29 置、否则清；`flag≠0`→`prov->vt[0x50]()`；
//! - **6c690** `FUN_6f10c690(prov,&cap)`：`[prov+0x88]=cap`；`|v|>cap` 时
//!   `bf30(prov,{零元,零元},0)`——**零增量并不清速度**（勘正候选：摘要五.2
//!   记作「清速度」）：再锚定后 ce30 的 delta 为零，`speed>cap` 支把它带进
//!   `FUN_6f10c3c0`（缩放到上限，未闭）；清速度只发生在预步的 `delta=−v`；
//! - **120320** `FUN_6f120320(comp,&vel)`：`prov=FUN_6f11ef20(comp,0)`，为空
//!   返回；`6c690(prov,&FLT_MAX)`→`6f11f460(prov,&FLT_MAX)`→
//!   `6f11f480(prov,&FLT_MAX)`→`delta={vel−prov.vel}`→`bf30(prov,&delta,1)`。
//!
//! **三连的 this**（勘正候选，asm 权威）：`FUN_6f120320` 0x6f12034a／
//! 0x6f120356 两次 `mov ecx,ebx`，`ebx`＝0x6f120329 `FUN_6f11ef20` 返回的
//! provider——`6f11f460`／`6f11f480` 写的是 **prov+0xc4／prov+0xc8**（非 comp）；
//! 旁证：复位站 `FUN_6f11da90`（this=provider 布局）清 `this+0xc4`。
//!
//! **缩放支**（增补五事实 AE.1，E-0250 增补五落码契约 C15）：`FUN_6f10c3c0`
//! 及其内调的 `FUN_6f054380`（`rcp(sqrt)`）已闭，转录于
//! [`super::motion_scale`]——`speed>cap` 支写缩放后的速度
//! （[`AccelOutcome::ScaledToCap`]；旧 `ScaleToCapUnclosed` 撤）。
//!
//! 适用范围（增补五事实 AD）：ce30 的调用方＝位置行为带（投射行为带 7／
//! 位置行为带 4）——**弹道／驱动体的运动步进**，不是引擎单位行走的还原口径。
//! 单位行走（E-0250 增补六）的 provider 状态另见
//! [`super::motion_walk_step::WalkProvider`]——其基点／速度／锚复用本模块的
//! [`MotionProvider`] 族四体（同一引擎体 `FUN_6f10d790`／`6f03ebf0`／
//! `6f10cb20`／`6f10ce30`），不挂再施加。
//!
//! 构造初值：`[prov+0x88]`＝FLT_MAX（`CPoPos` 构造器 `FUN_6f0fc040` 读
//! `[0x6fb59478]`，事实 AE.7）；产品构造仍以 0 位型承载（建模流内首个 ce30
//! 之前必经三连写入），承载位形本刀不改。

use super::motion_exec::{ClockNode, MotionCells, MotionProvider};
use super::motion_scale::scale_to_cap;
use super::motion_values::FLT_MAX_CELL_BITS;
use super::softfloat::{soft_add, soft_mul, soft_sqrt, soft_sub};

/// ce30 冲零阈（DAT_6fb59468）。
const CE30_FLUSH_EPS: f32 = f32::from_bits(super::motion_values::CE30_FLUSH_EPS_BITS);
/// 速度装位三连实参 DAT_6fb59478。
const FLT_MAX: f32 = f32::from_bits(FLT_MAX_CELL_BITS);
/// FLT_MAX 静态位型（三连写入值）。
pub const FLT_MAX_WRITE_BITS: u32 = FLT_MAX_CELL_BITS;
/// 节点旗 bit29（`[[prov+0x98]+0x40]`；ce30 按 cap 置/清）。
pub const NODE_FLAG_BIT29: u32 = 0x2000_0000;

/// FUN_6f10ce30 一步的结局（三支）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccelOutcome {
    /// 冲零支：`|v²−零元|<2e-7`→`vel={零元,零元}`、节点 bit29 清。
    FlushedToZero,
    /// 非冲零：`speed≤cap` 不缩放（bit29 随 cap）。
    WithinCap,
    /// 非冲零：`speed>cap`→`FUN_6f10c3c0` 按 cap 缩放速度
    /// （`v'=v·(cap·rcp(|v|))`，[`super::motion_scale::scale_to_cap`]；bit29 随 cap）。
    ScaledToCap,
}

/// FUN_6f120320 结局（速度装位）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InstallOutcome {
    /// 6c690 的 `|v|>cap` 支是否触发（零增量 bf30——速度随后由 ce30 的超限支
    /// 缩放到上限；cap=FLT_MAX 时对有限速度不触发）。
    pub cap_exceeded: bool,
    /// ce30 结局。
    pub accel: AccelOutcome,
    /// 尾段 bf30 再锚定的基点（写后 pos）。
    pub base: [f32; 2],
    /// 三连写入值（cap_88／lim_c4／lim_c8 同为 FLT_MAX 位型）。
    pub written: [u32; 3],
}

/// FUN_6f10c690 结局（`|v|>cap` 支是否触发）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CapOutcome {
    /// `|v|>cap`→`bf30(prov,{零元,零元},0)` 触发（零增量：速度随后由 ce30 的
    /// `speed>cap` 支缩放到上限）。
    pub exceeded: bool,
    /// 该支内 ce30 的结局（未触发=None）。
    pub accel: Option<AccelOutcome>,
}

impl MotionProvider {
    /// FUN_6f10ce30（ECX=prov，&delta，flag；RET 8）＝加速度增量原语。
    pub fn accel_increment(
        &mut self,
        delta: [f32; 2],
        flag: bool,
        cells: &MotionCells,
    ) -> AccelOutcome {
        // vx=软加(vx,dx)、vy=软加(vy,dy)。
        self.vel = [
            soft_add(self.vel[0], delta[0]),
            soft_add(self.vel[1], delta[1]),
        ];
        let v2 = soft_add(
            soft_mul(self.vel[1], self.vel[1]),
            soft_mul(self.vel[0], self.vel[0]),
        );
        // COMISS/JBE 正向式：仅 `2e-7 > |v²−零元|` 入冲零支（NaN 走非冲零）。
        let diff = soft_sub(v2, cells.zero_cell);
        let outcome = if CE30_FLUSH_EPS > f32::from_bits(diff.to_bits() & 0x7fff_ffff) {
            self.vel = [cells.zero_cell; 2];
            self.node_flags_40 &= !NODE_FLAG_BIT29;
            AccelOutcome::FlushedToZero
        } else {
            let speed = soft_sqrt(v2);
            let scaled = speed > self.cap_88; // COMISS/JBE：NaN 不缩放
            if scaled {
                // FUN_6f10c3c0(&vel, &cap)：v = v·(cap·rcp(|v|))（增补五 C15）。
                self.vel = scale_to_cap(self.vel, self.cap_88).scaled;
            }
            if self.cap_88 > cells.zero_cell {
                self.node_flags_40 |= NODE_FLAG_BIT29;
            } else {
                self.node_flags_40 &= !NODE_FLAG_BIT29;
            }
            if scaled {
                AccelOutcome::ScaledToCap
            } else {
                AccelOutcome::WithinCap
            }
        };
        if flag {
            self.vt50_notify_count += 1; // prov->vt[0x50]()
        }
        outcome
    }

    /// FUN_6f10bf30（ECX=prov，&delta，flag；RET 8）＝cb20({零元,零元}) 再
    /// ce30。返回 (ce30 结局，再锚定基点=写后 pos)。
    pub fn reanchor_accel(
        &mut self,
        delta: [f32; 2],
        flag: bool,
        node: &ClockNode,
        cells: &MotionCells,
    ) -> (AccelOutcome, [f32; 2]) {
        let base = self.affine_write([cells.zero_cell; 2], node, cells, false);
        (self.accel_increment(delta, flag, cells), base)
    }

    /// FUN_6f10c690（ECX=prov，&cap；RET 4）：`[prov+0x88]=cap`；
    /// `|v|>cap`（COMISS/JBE 正向式，NaN 不触发）→`bf30(prov,{零元,零元},0)`
    /// ＝再锚定＋零增量 ce30（其 `speed>cap` 支把速度缩放到上限）。
    pub fn set_cap_6c690(&mut self, cap: f32, node: &ClockNode, cells: &MotionCells) -> CapOutcome {
        self.cap_88 = cap;
        let speed = soft_sqrt(soft_add(
            soft_mul(self.vel[1], self.vel[1]),
            soft_mul(self.vel[0], self.vel[0]),
        ));
        let abs = f32::from_bits(speed.to_bits() & 0x7fff_ffff);
        if abs > self.cap_88 {
            let (accel, _) = self.reanchor_accel([cells.zero_cell; 2], false, node, cells);
            CapOutcome {
                exceeded: true,
                accel: Some(accel),
            }
        } else {
            CapOutcome {
                exceeded: false,
                accel: None,
            }
        }
    }

    /// FUN_6f120320（ECX=comp→`FUN_6f11ef20` 取 provider；&vel；RET 4）——
    /// 速度装位（C5 确定性写）：三连（6c690／6f11f460／6f11f480，this 均=
    /// provider）→`delta={vel−prov.vel}`→`bf30(prov,&delta,1)`。
    pub fn install_velocity(
        &mut self,
        vel: [f32; 2],
        node: &ClockNode,
        cells: &MotionCells,
    ) -> InstallOutcome {
        let cap = self.set_cap_6c690(FLT_MAX, node, cells);
        self.lim_c4 = FLT_MAX; // FUN_6f11f460：[this+0xc4]=*v
        self.lim_c8 = FLT_MAX; // FUN_6f11f480：[this+0xc8]=*v
        let delta = [soft_sub(vel[0], self.vel[0]), soft_sub(vel[1], self.vel[1])];
        let (accel, base) = self.reanchor_accel(delta, true, node, cells);
        InstallOutcome {
            cap_exceeded: cap.exceeded,
            accel,
            base,
            written: [
                self.cap_88.to_bits(),
                self.lim_c4.to_bits(),
                self.lim_c8.to_bits(),
            ],
        }
    }
}
