//! 序列钟（E-0302 落码契约消费·菜单台账第 55 轮）：菜单背景模型的序列选择与
//! 时间推进。
//!
//! **证据契约（`docs/evidence/e0302.md`；本面只做消费，零新取证）**：
//! - **序列选择**：装载不选——CAnim ctor（FUN_6f780f50）态字节 +0x58 显式清零
//!   ⇒ 缺省态 0=SEQS[0]；装载工厂链无选择调用；切换入口 FUN_6f12fa10 在 1.27
//!   静态零引用（事实①②③）⇒ 模型实例动画恒 SEQS[0]，本面不建模切换。选择
//!   落在调用侧（时钟取 SEQS[0]）；[`crate::render::anima::Skeleton::period_ms`]
//!   是对局实体路径的承载，不在本契约面。
//! - **时间存储**：每序列时间记录 `[+0]`＝「区间起点＋帧内时间」的绝对轴值
//!   （事实④；E-0276 ②「每序列当前时间」的精化）。
//! - **推进** FUN_6f77a1e0(now)：`dt=(now−[+0x4c])×1.0f`（常数 FUN_6fb6a7a0
//!   钉值 1.0f；旗标 bit0x20 置位支 dt=0 并清位——置位方只有置序体第三参含 8
//!   与随机起步置时刻体 FUN_6f77a370，E-0332 勘误候选 4／10；菜单路径不可达）；
//!   `[+0x4c]=now`；`[+0x50]=(int)([+0x48]速率×dt)`——**本面按向零截断承载
//!   （菜单路径速率恒 1 且整毫秒，两读法无数值差）**；引擎真式＝
//!   `r>0 ? trunc(r+0.5f) : −trunc(0.5f−r)`（半数远离零，E-0332 事实⑦；对局路径
//!   见 `world_runtime::unit_anim::clock::round_half_away`）；回绕核 `FUN_6f77ba30(区间记录, 时间记录,
//!   (时间−区间起点)+[+0x50])`。
//! - **回绕核** FUN_6f77ba30：区间长=`[区间+4]−[区间+0]`；向前播放 `t≥区间长`
//!   （反向 `t<0`）＝命界；命界且非循环（区间记录 +0xc byte bit0）⇒ 时间记录
//!   +4 置 bit31 停活；未命界⇒清 bit31；循环 ⇒ [`true_mod`]；非循环 ⇒ 钳
//!   `[0,区间长]`；`时间记录[+0]=区间起点+帧内时间`。
//! - **真模** FUN_6f77be00(t, len)：len=0 返 0；t≥0 ⇒ `t%len`；否则
//!   `len−(−t)%len`（负数安全）。
//! - **首帧 dt=0**：CAnim::Reset（FUN_6f7781c0）读钟置 `[+0x4c]=now`——菜单在
//!   建立模型渲染器的同一呈现帧内推进，同帧钟值 ⇒ 首帧 delta=0。无强制清零门
//!   （Reset 后跨帧推进＝真实经过时间，引擎机制如此）。**适用范围＝菜单路径**：
//!   对局单位精灵以显式时间槽推进，`[+0x4c]` 取装载时的帧钟值、与首个对局毫秒
//!   异域 ⇒ 首帧 delta 不保证为 0（E-0332 事实⑦／未决 4；对局钟见
//!   `world_runtime::unit_anim`）。
//! - **钟源**：全局帧钟 `DAT_6fbdabe4`（呈现环 FUN_6f175550 每帧写；事实⑤）
//!   ——调用侧每呈现帧取一次 `now_ms`，各模型实例各持一把 [`SeqClock`]。未决①
//!   （sprite 旗标 0x20000／0x40000 两支）推进语义同构，不建模差异。
//!
//! **边界（如实，未证处不外推）**：
//! - 激活字门（时间记录 +4 低 31 位非零才推进）：菜单与逐序列控制面按
//!   SEQS[0] 记录活跃承载（E-0297 运行期注记三 C 臂 234s Stand 键反复穿越）；
//!   对局放置装饰克隆面走 [`SeqClock::frozen_with_globals`]（Reset 后激活字=0
//!   ⇒ 逐序列时间冻结，只有全局序列钟推进；E-0302 事实①㉔）。
//! - 端回调（`[CAnim+0x3c]` 与记录 +8 两回调门）：菜单路径无消费面，不建模。
//! - 采样核的键范围构造＝E-0302 第 57 轮落码契约 1–3／8，**已落**在
//!   `render/anima/sampler.rs`（菜单路径 `Skeleton::evaluate_in_sequence`；2026-11-27
//!   菜单第 58 轮刀②）：本钟多产出一项「逐全局序列累加钟 time_g」（契约 5，上方
//!   `global_step`），随 `SeqTime.global_times` 交给采样核；相机键轨仍只取「区间起点
//!   ＋帧内时间」（TRS 记录采样路未做执行对拍，沿旧整轨采样）。

use crate::model::Sequence;

/// SEQS 逐条区间与循环位（`nonLooping` 位清＝循环）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SequenceSpan {
    /// 区间起点（毫秒，绝对轴）。
    pub start_ms: u32,
    /// 区间终点（毫秒；循环序列的帧内时间域=`[0, end−start)`）。
    pub end_ms: u32,
    /// 循环位（SEQS nonLooping==0）。
    pub looping: bool,
}

impl SequenceSpan {
    /// 由区间端点与循环位构造。
    pub const fn new(start_ms: u32, end_ms: u32, looping: bool) -> Self {
        Self {
            start_ms,
            end_ms,
            looping,
        }
    }

    /// 取自 SEQS 一条记录（文件域原值）。
    pub fn from_sequence(seq: &Sequence) -> Self {
        Self::new(seq.interval.0, seq.interval.1, seq.non_looping == 0)
    }

    /// 区间长 `end−start`（毫秒；终点不大于起点的退化区间=0）。
    pub fn len_ms(&self) -> i64 {
        i64::from(self.end_ms.saturating_sub(self.start_ms))
    }
}

// 2026-12-07 架构刀 R3：`true_mod` 已下沉到中立 `math`（`world_runtime` 侧需要
// 它，反向引用 `render` 会让 sim 层在无 render 门时无法编译）。此处保留 re-export，
// 旧路径 `crate::render::anima_seqclock::true_mod` 零变；算法逐字未改。
pub use crate::math::true_mod::true_mod;

/// 回绕核 FUN_6f77ba30 的帧内时间与停活位：入参 `t=(时间−区间起点)+delta`，
/// 返回 `(帧内时间, 是否停活)`。`forward`=向前播放（速率 1.0f 恒真；反向支
/// 为体级转录的完备面）。循环序列帧内时间恒落 `[0,区间长]`、停活位恒假；非
/// 循环序列钳 `[0,区间长]`、命界置停活、未命界清停活。
pub fn wrap_core(span: SequenceSpan, t: i64, forward: bool) -> (i64, bool) {
    let len = span.len_ms();
    let hit = if forward { len <= t } else { t < 0 };
    let ended = hit && !span.looping;
    let frame = if span.looping {
        true_mod(t, len)
    } else if t <= len {
        // `param_3<=区间长 ⇒ 取 param_3`；再 `param_3<0 ⇒ 0`。
        if t < 0 {
            0
        } else {
            t
        }
    } else {
        len
    };
    (frame, ended)
}

/// 一次推进的采样结果（整数毫秒域）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeqSample {
    /// 本帧 delta＝`(int)(1.0f×dt)`（FUN_6f77a1e0 `[+0x50]`）。
    pub delta_ms: i64,
    /// 帧内时间（区间相对；循环∈`[0,区间长]`、非循环∈`[0,区间长]`）。
    pub frame_ms: i64,
    /// 每序列时间＝区间起点＋帧内时间（绝对轴；喂采样器的时刻）。
    pub t_abs_ms: i64,
    /// 停活位（时间记录 +4 bit31：非循环序列命界）。
    pub ended: bool,
}

/// 单模型实例的序列钟（CAnim 每序列时间记录＋上次钟值的消费面形）＋逐全局序列累加钟
/// （E-0302 第 57 轮落码契约 5；2026-11-27 菜单第 58 轮刀②消费）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeqClock {
    span: SequenceSpan,
    /// 时间记录 `[+0]`：区间起点＋帧内时间。
    t_abs_ms: i64,
    /// `[+0x4c]`：上次钟值。
    last_ms: i64,
    /// 时间记录 `[+4]` bit31：非循环命界停活。
    ended: bool,
    /// GLBS 全局序列时长表（数据段 +0x20）。
    global_durs: Vec<u32>,
    /// 全局序列时间数组（节点动画对象 `+0x5c`）：逐全局序列 time_g。
    global_times: Vec<u32>,
}

/// 全局序列钟推进体 FUN_6f77b8a0 逐式（`uc_emu32.py` 自检 T3 模型 300 点对拍）：
/// `time_g = ((time_g + delta) & 0xffffffff) % dur`；`dur==0` ⇒ 写 0。`delta`＝推进体
/// `FUN_6f77a1e0` 的 `(int)(速率×dt)`（与每序列时间同一 delta）；Reset（FUN_6f7781c0）不清
/// 该数组。适用条件恒成立：节点动画对象（HANIM）`+0x54 bit0x80`＝构造期常量（E-0302 事实⑪）。
fn global_step(time_ms: u32, delta_ms: i32, dur_ms: u32) -> u32 {
    if dur_ms == 0 {
        0
    } else {
        time_ms.wrapping_add(delta_ms as u32) % dur_ms
    }
}

impl SeqClock {
    /// CAnim::Reset（FUN_6f7781c0）：读钟置 `[+0x4c]=now`、清旗标；态 0＝SEQS[0]；
    /// 帧内时间 0。与首个 [`Self::advance`] 同帧钟值 ⇒ 首帧 delta=0。
    pub fn reset(span: SequenceSpan, now_ms: i64) -> Self {
        Self::reset_at_phase(span, now_ms, 0)
    }

    /// 工程诊断初相：首帧帧内时间＝`phase_ms`（经回绕核折进区间）。默认 0＝契约
    /// 缺省态；消费方＝menu_preview `--time-offset`（同相位对拍），非引擎面。
    /// 无全局序列累加钟（`global_times()` 恒空）。
    pub fn reset_at_phase(span: SequenceSpan, now_ms: i64, phase_ms: i64) -> Self {
        Self::reset_at_phase_with_globals(span, now_ms, phase_ms, &[])
    }

    /// 同 [`Self::reset_at_phase`]，并建逐全局序列累加钟（`global_sequences`＝GLBS 时长表）。
    /// 全局序列时间数组的构造期初值取 0（契约 5 累加式隐含；构造体清零与否未逐——
    /// E-0302 第 57 轮未决 3 同类）；初相 `phase_ms`>0 时 time_g＝`phase_ms mod dur`
    /// （诊断语义＝自 Reset 起已推进 `phase_ms` 毫秒）。
    pub fn reset_at_phase_with_globals(
        span: SequenceSpan,
        now_ms: i64,
        phase_ms: i64,
        global_sequences: &[u32],
    ) -> Self {
        let (frame, ended) = wrap_core(span, phase_ms, true);
        let phase = phase_ms as i32;
        Self {
            span,
            t_abs_ms: i64::from(span.start_ms) + frame,
            last_ms: now_ms,
            ended,
            global_durs: global_sequences.to_vec(),
            global_times: global_sequences
                .iter()
                .map(|&dur| global_step(0, phase, dur))
                .collect(),
        }
    }

    /// 对局放置装饰克隆面（E-0302 事实①㉔、E-0326 驱动站）：克隆工厂
    /// FUN_6f785b30 以 `FUN_6f7781c0` Reset 收尾——逐序列时间记录 `+4` 激活字
    /// 清零（低 31 位=0）、`+0` 保持模板初值，且克隆链内零 `FUN_6f77b8e0`
    /// 置序列（唯一入口经 `FUN_6f12fa70`，不在世界绘制链）；推进核
    /// `FUN_6f77a1e0` 调 `FUN_6f77ba30` 见激活字低 31 位=0 即整段跳过、每序列
    /// 时间不推进。全局序列时钟仍经 `[+0x54] bit0x80` 支按帧钟推进
    /// （`FUN_6f77b8a0`）。故每序列时间冻结在区间起点（帧内 0），全局 time_g
    /// 按 `now_ms`（自 Reset 起经过）取模。
    pub fn frozen_with_globals(span: SequenceSpan, now_ms: i64, global_sequences: &[u32]) -> Self {
        let phase = now_ms as i32;
        Self {
            span,
            t_abs_ms: i64::from(span.start_ms),
            last_ms: now_ms,
            ended: false,
            global_durs: global_sequences.to_vec(),
            global_times: global_sequences
                .iter()
                .map(|&dur| global_step(0, phase, dur))
                .collect(),
        }
    }

    /// FUN_6f77a1e0 推进一帧（`now_ms`＝帧钟毫秒）。未绘制帧不调用＝不推进
    /// （引擎经绘制路径推进）。同一 delta 同步推进逐全局序列累加钟（`+0x54 bit0x80`
    /// 支恒成立）。
    pub fn advance(&mut self, now_ms: i64) -> SeqSample {
        let delta_ms = now_ms - self.last_ms;
        self.last_ms = now_ms;
        let delta = delta_ms as i32;
        for (t, &dur) in self.global_times.iter_mut().zip(&self.global_durs) {
            *t = global_step(*t, delta, dur);
        }
        let t = (self.t_abs_ms - i64::from(self.span.start_ms)) + delta_ms;
        let (frame, ended) = wrap_core(self.span, t, true);
        self.t_abs_ms = i64::from(self.span.start_ms) + frame;
        self.ended = ended;
        SeqSample {
            delta_ms,
            frame_ms: frame,
            t_abs_ms: self.t_abs_ms,
            ended,
        }
    }

    /// GLBS 全局序列时长表（毫秒）。
    pub fn global_sequences(&self) -> &[u32] {
        &self.global_durs
    }

    /// 逐全局序列累加钟 time_g（与 [`Self::global_sequences`] 同序；喂采样上下文
    /// [`crate::render::anima::SeqTime::global_times`]）。
    pub fn global_times(&self) -> &[u32] {
        &self.global_times
    }

    pub fn span(&self) -> SequenceSpan {
        self.span
    }

    /// 帧内时间（区间相对，毫秒）。
    pub fn frame_ms(&self) -> i64 {
        self.t_abs_ms - i64::from(self.span.start_ms)
    }

    /// 每序列时间（区间起点＋帧内时间，绝对轴毫秒）。
    pub fn t_abs_ms(&self) -> i64 {
        self.t_abs_ms
    }

    /// 停活位（非循环序列命界后恒真，直至时间被推回区间内）。
    pub fn ended(&self) -> bool {
        self.ended
    }
}
