//! E-0327 契约 P5：Timer 恢复/剩余/超时、`UnitApplyTimedLife`（7+1 族 4CC、人口退还防重退、
//! `0xd01c4` 定时与到期致死）与 `UnitPauseTimedLife`、`SetUnitBlendTime`、`SetUnitTimeScale`、
//! `SetUnitFacingTimed`（对拍 D1–D4）。

use std::collections::BTreeMap;

use crate::tick_consumers::TimerTierChain;
use crate::world_runtime::motion_walk_step::fold_angle;
use crate::world_runtime::softfloat::{int_to_f32, soft_add, soft_div, soft_mul, soft_sub};

/// `ResumeTimer` 重挂事件码（`0x6f227eb3: push 0x80272`）。
pub const EVENT_TIMER_EXPIRE: u32 = 0x0008_0272;
/// `CBuffTimedLife` 一次性到期事件码（`0x6f51541c: push 0xd01c4`）。
pub const EVENT_TIMED_LIFE_EXPIRE: u32 = 0x000d_01c4;
/// `UNIT_TYPE_SUMMONED` 标志位（`[unit+0x248] |= 4`）。
pub const UNIT_TYPE_SUMMONED_BIT: u32 = 4;
/// `CBuffTimedLife` 致死使能位（`[buff+0x20] |= 0x80`，仅 `duration > 0.0f` 置位）。
pub const BTLF_KILL_ARM_BIT: u32 = 0x80;

/// 7 枚特化限时生命 4CC 与默认回落 `BTLF`（`0x6f46e1f0`）。
pub const FOURCC_BUAN: u32 = 0x4255_616e; // 'BUan'
pub const FOURCC_BFIG: u32 = 0x4246_6967; // 'BFig'
pub const FOURCC_BEFN: u32 = 0x4245_666e; // 'BEfn'
pub const FOURCC_BHWD: u32 = 0x4268_7764; // 'Bhwd'
pub const FOURCC_BPLG: u32 = 0x4270_6c67; // 'Bplg'
pub const FOURCC_BRAI: u32 = 0x4272_6169; // 'Brai'
pub const FOURCC_BHWE: u32 = 0x4248_7765; // 'BHwe'
pub const FOURCC_BTLF: u32 = 0x4254_4c46; // 'BTLF'

pub const SPECIAL_TIMED_LIFE_4CCS: [u32; 7] = [
    FOURCC_BUAN,
    FOURCC_BFIG,
    FOURCC_BEFN,
    FOURCC_BHWD,
    FOURCC_BPLG,
    FOURCC_BRAI,
    FOURCC_BHWE,
];

/// `CTimerWar3` 虚表（ctor `0x6f201630` 终表写站 `0x6f20168e`；E-0292 对合）。
pub const CTIMERWAR3_VT: u32 = 0x6f97_1174;
/// `CTimerWar3+0x24` 内嵌类＝`CAgentTimerExtended` 虚表（13 槽；RTTI
/// `.?AVCAgentTimerExtended@@` 自证——**非基类 `CAgentTimer`**，JGAP-EV 节
/// 所读基表＝ctor 初装域尾臂直调形成立面；E-0231 增补（TIMER-ELAPSED-EV）
/// 勘误二）。
pub const CAGENT_TIMER_EXTENDED_VT: u32 = 0x6f95_2aa0;
/// `CAgentTimer` 基表（JGAP-EV 节转录读形＝Extended `word[+0x38]==0` 域尾臂
/// 直调面）。
pub const CAGENT_TIMER_BASE_VT: u32 = 0x6f95_254c;
/// `FloatMini` 虚表（CTimerWar3 `+0x44`/`+0x4c` 两枚实例；RTTI
/// `.?AVFloatMini@@` 自证——E-0327 D1.1 精确化：`+0x44/+0x48`=timeout、
/// `+0x4c/+0x50`=paused_remaining）。
pub const FLOATMINI_VT: u32 = 0x6f96_fd80;
/// `TimerGetRemaining` native 入口（`0x6f1f8f80`；natives 表对合）。
pub const TIMER_GET_REMAINING_NATIVE: u32 = 0x6f1f_8f80;
/// `TimerGetRemaining` 被调核＝`FUN_6f215560`（`0x6f1f8f9a call` 字节级——
/// E-0327 D1.2「0x6f215570」勘误成立：`0x6f215570`＝FUN_6f215560 体内中段
/// `test [eax+0x12],1` 指令第 2 字节，非函数入口；E-0231 增补
/// （TIMER-ELAPSED-EV）勘误一）。
pub const TIMER_GET_REMAINING_CORE: u32 = 0x6f21_5560;
/// Extended 版 slot4 getter（`word[+0x38]==0` ctor 初装域尾臂直调
/// `BASE_SLOT4_GETTER`＝JGAP-EV 读形成立面）。
pub const EXTENDED_SLOT4_GETTER: u32 = 0x6f04_33f0;
/// Extended 版 slot6 getter（`word[+0x38]==0` 域尾臂直调 `BASE_SLOT6_GETTER`）。
pub const EXTENDED_SLOT6_GETTER: u32 = 0x6f04_3900;
/// Extended slot3 fire 体＝TimerStart 通道到期通知体（0x6f043b70——TIMER-EV2
/// ⑥：word[+0x16] add si/mov cx 延展实站＋[0x6fb59828/30] 写站宿主）。
pub const EXTENDED_SLOT3_FIRE_BODY: u32 = 0x6f04_3b70;
/// `[0x6fbb8324]`＝120.0f 档位步长（thunk 0x6f002120 `mov edx,0x78`——E-0231
/// 增补（TIMER-ELAPSED-EV）③；TIMER-EV2 ⑥ slot4/slot6 流水线乘数）。
pub const EXTENDED_TIER_STEP_VA: u32 = 0x6fbb_8324;
/// `CAgentTimer` 基类 slot4 getter（Extended `word[+0x38]==0` 域尾臂直调体）。
pub const BASE_SLOT4_GETTER: u32 = 0x6f04_33c0;
/// `CAgentTimer` 基类 slot6 getter（Extended `word[+0x38]==0` 域尾臂直调体）。
pub const BASE_SLOT6_GETTER: u32 = 0x6f04_38c0;
/// `[0x6f950d8c]` `SetUnitBlendTime` 上界 `1.0f`。
pub const BLEND_MAX: f32 = f32::from_bits(0x3f80_0000);
/// `[0x6f95a884]` `SetUnitBlendTime` 开关门 `2.384185791015625e-7f`。
pub const BLEND_EPS: f32 = f32::from_bits(0x3480_0000);
/// `[0x6fb593bc]` `SetUnitFacingTimed` 即时转发门 `0.1f`。
pub const FACING_GATE_IMM: f32 = f32::from_bits(0x3dcc_cccd);
/// `[0x6fb5943c]` 度→弧度系数 `π / 180`。
pub const DEG2RAD: f32 = f32::from_bits(0x3c8e_fa35);
/// `[0x6fb59468]` `SetUnitFacingTimed` 两道早退门 `2e-7f`。
pub const EPS_2E7: f32 = f32::from_bits(0x3456_bf95);
/// `[0x6f952320]` `"0.03"` 转向步长（秒）。
pub const FACING_TICK_STEP: f32 = 0.03_f32;

/// `UnitApplyTimedLife` 7+1 族 4CC 路由（未命中回落 `'BTLF'`）。
#[inline]
pub fn resolve_timed_life_buff_id(raw_id: u32) -> u32 {
    if SPECIAL_TIMED_LIFE_4CCS.contains(&raw_id) {
        raw_id
    } else {
        FOURCC_BTLF
    }
}

/// `SetUnitFacingTimed`（`0x6f1f7520`，D3.1..D3.3）计算结果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FacingTimedAction {
    /// `duration <= 0.1f`（或 NaN）：直接转发 `SetUnitFacing(unit, target_deg)`。
    Immediate { target_deg: f32 },
    /// 命中两道 `< 2e-7f` 早退门（例如同朝向 `delta == 0`），不提交平滑转向。
    EarlyOut,
    /// 提交平滑转向 `0x6f03ef00(target_rad, rate)`。
    Timed { target_rad: f32, rate: f32 },
}

/// `SetUnitFacingTimed` 纯函数核（严格按 `0x6f1f7520` 指令序）。
pub fn compute_facing_timed(cur_rad: f32, target_deg: f32, duration: f32) -> FacingTimedAction {
    // 0x6f1f7532: comiss 0.1f, dur ; jb timed -> 仅 0.1f < dur 进定时支
    if !(FACING_GATE_IMM < duration) {
        return FacingTimedAction::Immediate { target_deg };
    }
    let target_rad = soft_mul(target_deg, DEG2RAD);
    // 0x6f1f7580: push target_rad (stack x), edx = cur_rad (y) -> fold_angle(target_rad, cur_rad)
    let delta = fold_angle(target_rad, cur_rad);
    let ticks = soft_div(duration, FACING_TICK_STEP);
    let ticks_abs = f32::from_bits(soft_sub(ticks, 0.0).to_bits() & 0x7fff_ffff);
    if EPS_2E7 > ticks_abs {
        return FacingTimedAction::EarlyOut;
    }
    let rate = f32::from_bits(soft_div(delta, ticks).to_bits() & 0x7fff_ffff);
    let rate_abs = f32::from_bits(soft_sub(rate, 0.0).to_bits() & 0x7fff_ffff);
    if EPS_2E7 > rate_abs {
        return FacingTimedAction::EarlyOut;
    }
    FacingTimedAction::Timed { target_rad, rate }
}

/// `CAgentTimerExtended` 分层钟链态（E-0231 增补（TIMER-EV2）④⑥；单源定义
/// 在 `tick_consumers::TimerTierChain`——`#[path]` 双编译域可见面；本模块
/// `on_timer_start` 装填与 `slot4/slot6` 分层公式消费）。
/// `CTimerWar3` 扩展字段（与 `TickExecCore.timers` 同步，对拍 D1.1..D1.6）。
///
/// 类建模（E-0231 增补（TIMER-ELAPSED-EV）勘误二/三＋ctor 全初值）：
/// `CTimerWar3` vt=`CTIMERWAR3_VT`；`+0x24` 内嵌＝**CAgentTimerExtended**
/// （vt=`CAGENT_TIMER_EXTENDED_VT`，13 槽——非基类 CAgentTimer）；`+0x44`
/// ＝timeout FloatMini（vt=`FLOATMINI_VT`、值域 `+0x48`）、`+0x4c`＝
/// paused_remaining FloatMini（值域 `+0x50`）；ctor `0x6f201630` 对两值域
/// 读装 `[0x6fbb81d4]`=0.0f（未启动初值源，emu T1 位级）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TimerExtRecord {
    /// `[timer+0x48]` 超时时长（timeout FloatMini 值域；vt@`+0x44`）。
    pub timeout: f32,
    /// `[timer+0x34] bit1` 是否周期定时器。
    pub periodic: bool,
    /// `[timer+0x50]` 暂停时保存的剩余时长（paused_remaining FloatMini 值域；
    /// vt@`+0x4c`；PauseTimer 核经 `[+0x4c]` vt 槽0(&remaining,1) 写——
    /// E-0269 补记十勘正＝实参 &n 非 node）。
    pub paused_remaining: f32,
    /// 当前运行期到期时刻（`now + remaining`）。
    pub due_time: f32,
    /// 是否处于运行挂表状态（`started && !paused`）＝FUN_6f215560 运行支门
    /// （`[this+0x30]`≠0∧`[node+0x12]`bit0==0）的产品承载。
    pub running: bool,
    /// 可选显式实时剩余覆写（测试直对拍 `vt+0x18`）。
    pub live_remaining_override: Option<f32>,
    /// `Extended` word[+0x14] 层数基（≠0＝分层钟臂——注册装填 TIMER-EV2 ⑥
    /// emu E2b；非分层 TimerStart=0＝尾臂基类读形）。
    pub tier_base_014: u16,
    /// `Extended` word[+0x16] 剩余层数（fire 体逐层递减相位——slot6 读形
    /// 主臂门 word≠0／尾臂基类 word==0；执行域随 fire 同步）。
    pub tier_remaining_016: u16,
    /// `[Extended+0x18]` 档余量（soft_fmod(timeout,120)——slot4/slot6 分层
    /// 流水线加项）。
    pub tier_mod_018: f32,
}

impl TimerExtRecord {
    /// `TimerGetRemaining` remaining 读面（native 入口 `0x6f1f8f80`）。
    ///
    /// 被调核＝**`FUN_6f215560`（`TIMER_GET_REMAINING_CORE=0x6f215560`，
    /// `0x6f1f8f9a call` 字节级——E-0327 D1.2「0x6f215570」勘误成立：该址
    /// ＝FUN_6f215560 体内中段非入口）**：运行支门（node≠0∧bit0==0，产品
    /// `running`）转发 `[this+0x24]` CAgentTimerExtended vt+0x18（slot6=
    /// `EXTENDED_SLOT6_GETTER`；`word[+0x38]==0` ctor 初装域尾臂直调
    /// `BASE_SLOT6_GETTER`＝JGAP-EV 读形成立面）；暂停/未启动支＝
    /// `0x6f215584..0x6f21558d` 单条 dword 直拷 `[+0x50]`（零算术零钳零位
    /// 转换＝本支 `paused_remaining` 裸读同形）。
    ///
    /// 运行支 `.max(0.0)` 钳位＝E-0327 D1.2/D1.5 对拍约定承载（E-0231
    /// TIMER-ELAPSED-W 消费注记沿守），引擎体零钳形＝勘误候选归 E-0327
    /// 归属窗。分层链相位（word[+0x16]≠0）＝slot6 主臂分层形
    /// [`Self::slot6_remaining_layered`]（TIMER-EV2 ⑥）；word==0＝尾臂基类
    /// `due−now` 沿守。
    pub fn remaining(&self, now: f32) -> f32 {
        if self.running {
            if let Some(ov) = self.live_remaining_override {
                return ov;
            }
            if self.tier_remaining_016 != 0 {
                return self.slot6_remaining_layered(now);
            }
            (self.due_time - now).max(0.0)
        } else {
            self.paused_remaining
        }
    }

    /// `TimerGetElapsed` 等价读数（`timeout - remaining`，供 D1.2/D1.5 对拍）。
    pub fn elapsed(&self, now: f32) -> f32 {
        (self.timeout - self.remaining(now)).max(0.0)
    }

    /// Extended slot4 分层臂 elapsed（`0x6f0433f0` word[+0x14]≠0 主臂——
    /// TIMER-EV2 ⑥ emu E2 位级＝250.0）：`elapsed＝soft_add(soft_mul(
    /// int_to_f32(N),120.0), mod)`＝FUN_6f053b90→6f0527e0→6f0529d0 三层
    /// 栈参流水线。word[+0x14]==0＝尾臂基类形（`FUN_6f0433c0`——调用方基面）。
    pub fn slot4_elapsed_layered(&self) -> f32 {
        soft_add(
            soft_mul(int_to_f32(i32::from(self.tier_base_014)), 120.0),
            self.tier_mod_018,
        )
    }

    /// Extended slot6 主臂 remaining（`0x6f043900` word[+0x16]≠0——TIMER-EV2
    /// ⑥ emu E2 位级＝280.0，N=2/due=250/堆钟=100/mod=10）：
    /// `remaining＝soft_add(soft_add(soft_mul(int_to_f32(N−1),120.0),
    /// soft_sub(due,now)), mod)`（同款流水线）。word[+0x16]==0＝尾臂基类
    /// `due−now`。
    pub fn slot6_remaining_layered(&self, now: f32) -> f32 {
        let n_minus_1 = i32::from(self.tier_remaining_016).wrapping_sub(1);
        soft_add(
            soft_add(
                soft_mul(int_to_f32(n_minus_1), 120.0),
                soft_sub(self.due_time, now),
            ),
            self.tier_mod_018,
        )
    }
}

/// `ResumeTimer` / `CBuffTimedLife` 重挂事件日志（对拍 D1.6 / D4.1 / D4.6）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimerArmRecord {
    pub handle: i32,
    pub duration: f32,
    pub event_id: u32,
    pub periodic: bool,
}

/// 单位限时生命 `CBuffTimedLife` 状态（对拍 D4.1..D4.7）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimedLifeState {
    pub buff_id: u32,
    pub requested_buff_id: u32,
    /// `[buff+0x20]` 标志（`dur > 0` 置 `0x80`）。
    pub flags_20: u32,
    pub duration: f32,
    /// `[buff+0xac]` 暂停保存剩余时长（恢复后清 0）。
    pub remaining_ac: f32,
    /// `[buff+0xa4]` 暂停保存已过时长。
    pub elapsed_a4: f32,
    pub paused: bool,
    pub timer_armed: bool,
    pub start_time: f32,
    /// 可选显式剩余/已过读数（供测试直对拍 D4.5）。
    pub live_rem_override: Option<f32>,
    pub live_elapsed_override: Option<f32>,
}

/// 限时生命生命周期事件记录。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TimedLifeEvent {
    Applied {
        unit: i32,
        buff_id: u32,
        duration: f32,
        armed: bool,
    },
    FoodRefunded {
        unit: i32,
        owner: i32,
        delta: i32,
    },
    Paused {
        unit: i32,
        saved_remaining: f32,
        saved_elapsed: f32,
    },
    Resumed {
        unit: i32,
        rearmed_duration: f32,
    },
    ExpiredKilled {
        unit: i32,
        life_written: f32,
    },
}

/// `SetUnitBlendTime` 调用观测项（对拍 D2.1）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlendTimeLogEntry {
    pub unit: i32,
    pub enabled: bool,
    pub written_value: Option<f32>,
}

/// `SetUnitFacingTimed` 提交记录（对拍 D3.2）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FacingTurnCommit {
    pub unit: i32,
    pub target_rad: f32,
    pub rate: f32,
}

/// 单单位动画时间与转向扩展状态（对拍 D2–D3）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnitTimeFaceRecord {
    pub blend_enabled: bool,
    pub blend_time: f32,
    /// `[unit+0x300]` 动画时间倍率（初值 `1.0f`，无钳位）。
    pub time_scale_300: f32,
    pub last_sprite_time_scale: Option<f32>,
    pub pending_facing: Option<FacingTurnCommit>,
}

impl Default for UnitTimeFaceRecord {
    fn default() -> Self {
        Self {
            blend_enabled: false,
            blend_time: 0.0,
            time_scale_300: 1.0,
            last_sprite_time_scale: None,
            pending_facing: None,
        }
    }
}

/// P5 计时器/限时生命/单位时间与转向仓库。
#[derive(Debug, Clone, Default)]
pub struct TimerUnitExtStore {
    pub timer_ext: BTreeMap<i32, TimerExtRecord>,
    pub timed_lives: BTreeMap<i32, TimedLifeState>,
    pub unit_time_face: BTreeMap<i32, UnitTimeFaceRecord>,
    pub arm_log: Vec<TimerArmRecord>,
    pub timed_life_log: Vec<TimedLifeEvent>,
    pub blend_log: Vec<BlendTimeLogEntry>,
    pub sprite_time_scale_log: Vec<(i32, f32)>,
    pub facing_timed_log: Vec<FacingTurnCommit>,
    pub stop_count: u32,
}

impl TimerUnitExtStore {
    /// `SetUnitBlendTime`（`0x6f635d40`，D2.1）：钳 `[0.0f, 1.0f]`，`|v| < 2.384e-7` 关混合否则开并写。
    pub fn set_unit_blend_time(&mut self, unit: i32, raw: f32) -> BlendTimeLogEntry {
        let clamped = if raw < 0.0 {
            0.0
        } else if raw > BLEND_MAX {
            BLEND_MAX
        } else {
            raw
        };
        let rec = self.unit_time_face.entry(unit).or_default();
        let entry = if clamped.abs() < BLEND_EPS {
            rec.blend_enabled = false;
            BlendTimeLogEntry {
                unit,
                enabled: false,
                written_value: None,
            }
        } else {
            rec.blend_enabled = true;
            rec.blend_time = clamped;
            BlendTimeLogEntry {
                unit,
                enabled: true,
                written_value: Some(clamped),
            }
        };
        self.blend_log.push(entry);
        entry
    }

    /// `SetUnitTimeScale`（`0x6f67afe0`，D2.2）：无钳位写 `+0x300`，仅 `!is_paused`（`[unit+0x1ec]==0`）同步精灵。
    pub fn set_unit_time_scale(&mut self, unit: i32, scale: f32, is_paused: bool) -> bool {
        let rec = self.unit_time_face.entry(unit).or_default();
        rec.time_scale_300 = scale;
        if !is_paused {
            rec.last_sprite_time_scale = Some(scale);
            self.sprite_time_scale_log.push((unit, scale));
            true
        } else {
            false
        }
    }

    /// 记录 `TimerStart` 到扩展表。`node_due`＝族1 链首节点 due（TIMER-EV2
    /// ⑥注册装填：分层臂=档位翻转点 堆钟+120／非分层=堆钟+timeout——执行域
    /// 随 fire 同步链首跟随）；`tier`＝分层链态（None=非分层，分层字段清零
    /// ＝尾臂基类读形）。
    pub fn on_timer_start(
        &mut self,
        handle: i32,
        timeout: f32,
        periodic: bool,
        node_due: f32,
        tier: Option<TimerTierChain>,
    ) {
        let rec = self.timer_ext.entry(handle).or_default();
        rec.timeout = timeout;
        rec.periodic = periodic;
        rec.due_time = node_due;
        rec.running = true;
        rec.live_remaining_override = None;
        if let Some(c) = tier {
            rec.tier_base_014 = c.base_014;
            rec.tier_remaining_016 = c.remaining_016;
            rec.tier_mod_018 = c.mod_018;
        } else {
            rec.tier_base_014 = 0;
            rec.tier_remaining_016 = 0;
            rec.tier_mod_018 = 0.0;
        }
    }

    /// 记录 `PauseTimer` 到扩展表（保存剩余到 `+0x50` 并停表，D1.4）。
    pub fn on_timer_pause(&mut self, handle: i32, now: f32) {
        if let Some(rec) = self.timer_ext.get_mut(&handle) {
            if rec.running {
                rec.paused_remaining = rec.remaining(now);
                rec.running = false;
                rec.live_remaining_override = None;
                self.stop_count += 1;
            }
        }
    }

    /// `ResumeTimer`（`0x6f227e90`，D1.3/D1.6）：仅非运行态时以 `+0x50`、事件 `0x80272` 与原 `periodic` 重挂；运行态 no-op。
    pub fn resume_timer(&mut self, handle: i32, now: f32) -> Option<TimerArmRecord> {
        let rec = self.timer_ext.get_mut(&handle)?;
        if rec.running {
            return None;
        }
        let rem = rec.paused_remaining;
        rec.due_time = now + rem;
        rec.running = true;
        rec.live_remaining_override = None;
        let arm = TimerArmRecord {
            handle,
            duration: rem,
            event_id: EVENT_TIMER_EXPIRE,
            periodic: rec.periodic,
        };
        self.arm_log.push(arm);
        Some(arm)
    }

    /// `UnitApplyTimedLife` 内部状态施加（D4.1/D4.3）。
    pub fn apply_timed_life(
        &mut self,
        unit: i32,
        raw_buff_id: u32,
        duration: f32,
        now: f32,
    ) -> TimedLifeState {
        let routed = resolve_timed_life_buff_id(raw_buff_id);
        let armed = duration > 0.0;
        let flags_20 = if armed { BTLF_KILL_ARM_BIT } else { 0 };
        let st = TimedLifeState {
            buff_id: routed,
            requested_buff_id: raw_buff_id,
            flags_20,
            duration,
            remaining_ac: 0.0,
            elapsed_a4: 0.0,
            paused: false,
            timer_armed: armed,
            start_time: now,
            live_rem_override: None,
            live_elapsed_override: None,
        };
        self.timed_lives.insert(unit, st);
        if armed {
            self.arm_log.push(TimerArmRecord {
                handle: unit,
                duration,
                event_id: EVENT_TIMED_LIFE_EXPIRE,
                periodic: false,
            });
        }
        self.timed_life_log.push(TimedLifeEvent::Applied {
            unit,
            buff_id: routed,
            duration,
            armed,
        });
        st
    }

    /// `UnitPauseTimedLife`（`0x6f470e40`，D4.5/D4.6）。
    pub fn pause_timed_life(&mut self, unit: i32, pause: bool, now: f32) -> bool {
        let Some(st) = self.timed_lives.get_mut(&unit) else {
            return false;
        };
        if pause {
            let elapsed = st
                .live_elapsed_override
                .unwrap_or_else(|| (now - st.start_time).max(0.0).min(st.duration));
            let rem = st
                .live_rem_override
                .unwrap_or_else(|| (st.duration - elapsed).max(0.0));
            st.remaining_ac = rem;
            st.elapsed_a4 = elapsed;
            st.paused = true;
            st.timer_armed = false;
            self.stop_count += 1;
            self.timed_life_log.push(TimedLifeEvent::Paused {
                unit,
                saved_remaining: rem,
                saved_elapsed: elapsed,
            });
            true
        } else {
            let rem = st.remaining_ac;
            st.paused = false;
            if rem > 0.0 {
                st.timer_armed = true;
                st.start_time = now - st.elapsed_a4;
                st.remaining_ac = 0.0;
                self.arm_log.push(TimerArmRecord {
                    handle: unit,
                    duration: rem,
                    event_id: EVENT_TIMED_LIFE_EXPIRE,
                    periodic: false,
                });
                self.timed_life_log.push(TimedLifeEvent::Resumed {
                    unit,
                    rearmed_duration: rem,
                });
            }
            true
        }
    }

    /// `CBuffTimedLife` 到期触发 `0xd01c4` → `vt+0x1a8`（D4.7）：若 `flags_20 & 0x80` 返回 `true`（致死）。
    pub fn expire_timed_life(&mut self, unit: i32) -> bool {
        let Some(st) = self.timed_lives.remove(&unit) else {
            return false;
        };
        if (st.flags_20 & BTLF_KILL_ARM_BIT) != 0 {
            self.timed_life_log.push(TimedLifeEvent::ExpiredKilled {
                unit,
                life_written: 0.0,
            });
            true
        } else {
            false
        }
    }
}
