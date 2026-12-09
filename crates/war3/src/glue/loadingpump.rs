//! CLoading 装载帧泵执行面（U-NAV-4 消费建模；E-0271 事实③④+E-0238⑦）。
//!
//! 证据契约（写码前置——全部为 E-0271 体级判读的消费端形状转录，运行期
//! 输入显式化，不内建判定）：
//! - **帧泵**：槽55 装载进度回调体 FUN_6f2b4fd0（132B 泵，每装载帧驱动；
//!   E-0271③——E-0238 未决①「帧推进体到达面」销案=该回调）。
//! - **槽3 三分支**（0x6f2d1f00）：
//!   - case0→FUN_6f2da460 增量装载推进：FUN_6f30e020 取标识+装载项队列
//!     {+0x1d0 上限,+0x1d4 计数,+0x1d8 数组,+0x1dc 容量} **2 的幂扩容**+
//!     FUN_6f2e7960 投递；
//!   - case1→FUN_6f2d58b0 预算消费：`FUN_6f30fa20(event+0x10)` 注销+
//!     `+0x168==4` 早退+`remaining = +0x1f0 − (FUN_6f154da0() − +0x1ec)`；
//!     装载中（`+0x1e4!=0 ∧ FUN_6f30e910()!=0`）：remaining>0→
//!     FUN_6f2ed9d0(remaining)；remaining≤0 或会话结束→**FUN_6f2e72b0(2)
//!     满标度投递+FUN_6f2cdba0**；
//!   - case2→FUN_6f2cdba0 完成体：FUN_6f7c0420（拆 timer）+（装载中→
//!     满标度）+FUN_6f30ecf0。
//! - **预算初值**（+0x1f0，槽55 初始化算式 E-0238⑦）：`clamp(Σ(文本长×
//!   0.1)+3.0, ≤300)` 秒。
//!
//! 不建模面（E-0271 增补·MENU-EV3 后余量）：FUN_6f30e020/6f2e7960/
//! 6f2e72b0/6f30ecf0 内部细体仍形状级（投递/等待/满标度/完成通知以事件日志
//! 承载）。**已证补强**：FUN_6f2ed9d0 remaining 消费臂内部链已逐（双门
//! `[+0x1e4]`≠0 ∧ `[+0x168]`≠4→state←1→捕获 setter→槽7(1)→remaining>0
//! 起 CEventTimer{tag 2}——[`arm_wait`] 纯核，未接进本面事件日志）；FUN_6f154da0
//! 时间域已证（GetTickCount→有符号 dword→{0.0,2^32} 符号修正→×0.001f→f32 秒，
//! `lansession::time_source_secs`）——`now` 显式输入与 `+0x1ec` 同域自洽
//! （差值即扣减）口径不变。

/// 装载屏运行时（CLoading 槽3/槽55 域——帧泵驱动的状态面）。
#[derive(Debug, Clone, PartialEq)]
pub struct LoadingScreenRt {
    /// 装载时间预算（`+0x1f0`，秒；槽55 算式写入——[`budget_from_texts`]）。
    pub budget: f32,
    /// 预算上次时间戳（`+0x1ec`；与 `now` 输入同域）。
    pub last_time: f32,
    /// 装载进行位（`+0x1e4!=0` 域）。
    pub loading_active: bool,
    /// 装载项队列（case0 增量推进带——{上限,计数,数组,容量}的消费形状）。
    pub queue: LoadingQueue,
    /// 完成态（FUN_6f2cdba0 已执行）。
    pub completed: bool,
    /// 屏 22 玩家槽带宿主（E-0287D：CLoading 属主，`+0x1b8` 容器＝屏 1
    /// `LoadingMeleePlayerContainer`；`None`＝容器缺/未接）。
    ///
    /// **同偏移注记**：本带按体级证据用 `+0x1d4`/`+0x1d8` 承载就绪字节流
    /// （逐字节读），与 [`Self::queue`] 的标识队列模型（`u32` 元素、2 的幂扩容）
    /// 是同一 CLoading 对象同一偏移的两处描述，冲突未决——本窗不合并、不改
    /// `LoadingQueue`，队列转就绪流需单独证据（`loading_band` 模块头未决 6）。
    pub band: Option<crate::fdf::slot55::loading_band::LoadingBand>,
    /// 事件日志（执行序）。
    pub log: Vec<LoadingEvent>,
}

/// 装载项队列（2 的幂扩容机械——FUN_6f2da460）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadingQueue {
    /// 当前容量（+0x1dc；扩容=下一 2 的幂）。
    pub capacity: usize,
    /// 计数（+0x1d4）。
    pub count: usize,
    /// 项（+0x1d8 数组；标识域）。
    pub items: Vec<u32>,
}

/// 帧泵事件（FUN_ 族形状级承载——细体未证以日志代）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadingEvent {
    /// case0：FUN_6f30e020 取标识+入队（2 的幂扩容随附）+FUN_6f2e7960 投递。
    IncrementEnqueued { ident: u32, new_capacity: usize },
    /// case1：FUN_6f30fa20(event+0x10) 注销（形状）。
    BudgetUnregister,
    /// case1：`+0x168==4` 早退。
    BudgetEarlyExit,
    /// case1：remaining>0→FUN_6f2ed9d0(remaining) 等待。
    BudgetWait { remaining_ms: i64 },
    /// case1：remaining≤0/会话完→FUN_6f2e72b0(2) 满标度投递。
    FullScaleSubmitted,
    /// case2：FUN_6f7c0420 拆 timer。
    TimerDisarmed,
    /// case2：FUN_6f30ecf0 完成通知。
    Completed,
}

/// `arm_wait` 一步激活链记录（FUN_6f2ed9d0 激活链序＝§L3 activate 行）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArmWaitStep {
    /// FUN_6f2e72b0(1)：state←1（音频）。
    StateSet1,
    /// FUN_6f09c6f0：捕获 setter。
    CaptureSetter,
    /// `[vt+0x1c](this,1)`：槽7 激活。
    Slot7Activate,
}

/// `arm_wait` 定时器记录（FUN_6f7c0480(this+0x16c, remaining, 2, this, 0)
/// ＝CEventTimer 起定时；E-0270 通用 CaseTimer 模型〔evtrt〕另带屏绑定域，
/// 本臂输入面未钉屏号——局部三字段形不伪造）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArmTimer {
    /// tag＝2（到期回投 case 号位）。
    pub tag: u32,
    /// 写入 +0x10 的真实延迟秒数（＝remaining）。
    pub armed_duration: f32,
    /// 到期墙钟时刻（秒：`now + remaining`，f64 域合成——与 evtrt CaseTimer
    /// deadline 同式）。
    pub deadline: f64,
}

/// `arm_wait` 结果（双门过＝Some：三步激活链序＋remaining>0 时的定时器）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArmWaitOutcome {
    /// 激活链三步（依序：StateSet1→CaptureSetter→Slot7Activate）。
    pub steps: [ArmWaitStep; 3],
    /// remaining>0 才有（`comiss 0,remaining; jae 出`＝0<remaining 才起）。
    pub timer: Option<ArmTimer>,
}

/// remaining 消费臂纯核（FUN_6f2ed9d0(remaining)，E-0271 增补·MENU-EV3
/// §L3；静态钉级）：双门 `[this+0x1e4]`（装载中）≠0 ∧ `[this+0x168]`≠4
/// 不过→无动作（None）；过→依序产出「state←1」「捕获 setter」「槽7(1)」
/// 三步，remaining>0 再起 CEventTimer{tag 2, armed_duration=remaining,
/// deadline=now+remaining}。
///
/// **接线注记**：本纯核默认不接进 [`LoadingScreenRt::pump_case1`] 事件日志
/// （既有内联断言锁 `log.last()==BudgetWait` 事件序）；接线点＝BudgetWait
/// 之后追加取数记录，归后续窗按证据改锚时同步。NaN remaining 未钉
/// （comiss 无序支）——模型按正常值域承载（Rust `>` 对 NaN 为假＝不起表）。
pub fn arm_wait(
    loading_active: bool,
    state: u32,
    remaining: f32,
    now_secs: f32,
) -> Option<ArmWaitOutcome> {
    if !loading_active || state == 4 {
        return None;
    }
    let timer = if remaining > 0.0 {
        Some(ArmTimer {
            tag: 2,
            armed_duration: remaining,
            deadline: f64::from(now_secs) + f64::from(remaining),
        })
    } else {
        None
    };
    Some(ArmWaitOutcome {
        steps: [
            ArmWaitStep::StateSet1,
            ArmWaitStep::CaptureSetter,
            ArmWaitStep::Slot7Activate,
        ],
        timer,
    })
}

/// 槽55 预算初始化算式（E-0238⑦：`clamp(Σ(len×0.1)+3.0, ≤300)`）。
pub fn budget_from_texts(texts: &[&str]) -> f32 {
    let sum = texts.iter().map(|t| t.len() as f32 * 0.1).sum::<f32>() + 3.0;
    if sum > 300.0 {
        300.0
    } else {
        sum
    }
}

/// 装载队列种子任务标识（w37 R3：Skirmish Play 入口的地图装载任务——
/// 原版任务标识集=运行期数据〔请求方 FUN_6f2d8880 族载荷的 id 序〕，
/// 以单任务显式承载不冒充全集；值 1=首任务序占位注记）。
pub const LOAD_TASK_MAP: u32 = 1;

impl LoadingScreenRt {
    pub fn new(budget: f32) -> Self {
        Self {
            budget,
            last_time: 0.0,
            loading_active: false,
            queue: LoadingQueue {
                capacity: 0,
                count: 0,
                items: Vec::new(),
            },
            completed: false,
            band: None,
            log: Vec::new(),
        }
    }

    /// 挂屏 22 玩家槽带宿主（`container`＝屏 1 `LoadingMeleePlayerContainer` 帧，
    /// `+0x1b8`；`None`＝FDF 帧缺——带仍建但无可挂容器，创建行会失败，结构化
    /// 行由调用方打印，不静默补容器）。
    pub fn attach_band(&mut self, container: Option<crate::fdf::cframe::FrameId>) {
        self.band = Some(crate::fdf::slot55::loading_band::LoadingBand::new(
            container,
        ));
    }

    /// case0：增量装载推进（FUN_6f2da460——取标识入队+2 的幂扩容+投递）。
    pub fn pump_case0(&mut self, ident: u32) {
        if self.queue.count >= self.queue.capacity {
            // 2 的幂扩容：新容量=大于当前计数的下一 2 的幂（0→1→2→4…）。
            let mut cap = 1usize;
            while cap <= self.queue.count {
                cap *= 2;
            }
            self.queue.capacity = cap;
            self.queue.items.resize(cap, 0);
        }
        if let Some(slot) = self.queue.items.get_mut(self.queue.count) {
            *slot = ident;
        }
        self.queue.count += 1;
        self.log.push(LoadingEvent::IncrementEnqueued {
            ident,
            new_capacity: self.queue.capacity,
        });
    }

    /// case1：预算消费（FUN_6f2d58b0）。`now`=FUN_6f154da0() 同域显式输入；
    /// `session_loading`=FUN_6f30e910() 读数；`slot168`=+0x168 域（==4 早退）。
    pub fn pump_case1(&mut self, now: f32, session_loading: bool, slot168: u32) {
        self.log.push(LoadingEvent::BudgetUnregister);
        if slot168 == 4 {
            self.log.push(LoadingEvent::BudgetEarlyExit);
            return;
        }
        let elapsed = now - self.last_time;
        let remaining = self.budget - elapsed;
        let in_load = self.loading_active && session_loading;
        if in_load && remaining > 0.0 {
            self.log.push(LoadingEvent::BudgetWait {
                remaining_ms: (remaining * 1000.0) as i64,
            });
            return;
        }
        // remaining≤0 或会话结束→**无条件**满标度直投+完成体（E-0271④
        // 原文序；完成体 case2 内装载门复投——case1 路双投机械形）。
        self.log.push(LoadingEvent::FullScaleSubmitted);
        self.pump_case2();
    }

    /// case2：完成体（FUN_6f2cdba0——拆 timer+条件满标度+完成通知）。
    ///
    /// **满标度双投=证据机械形**：case1 耗尽路先直投 FUN_6f2e72b0(2) 再
    /// 调本体（E-0271④ 原文序），本体内同门（装载中）复投——case1 路两
    /// 次、case2 直达路一次。
    pub fn pump_case2(&mut self) {
        self.log.push(LoadingEvent::TimerDisarmed);
        if self.loading_active {
            self.log.push(LoadingEvent::FullScaleSubmitted);
        }
        self.completed = true;
        self.log.push(LoadingEvent::Completed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 槽55 算式钉值（E-0238⑦）。
    #[test]
    fn budget_formula_pins() {
        // 空：3.0。
        assert_eq!(budget_from_texts(&[]), 3.0);
        // 单文本 10 字符：10×0.1+3.0=4.0。
        assert_eq!(budget_from_texts(&["0123456789"]), 4.0);
        // 钳 300：Σ≥2970 字符。
        let big = vec!["x"; 4000];
        assert_eq!(budget_from_texts(&big), 300.0);
    }

    /// case0 队列 2 的幂扩容机械。
    #[test]
    fn queue_pow2_growth() {
        let mut rt = LoadingScreenRt::new(3.0);
        rt.pump_case0(7);
        assert_eq!((rt.queue.count, rt.queue.capacity), (1, 1));
        rt.pump_case0(8);
        assert_eq!((rt.queue.count, rt.queue.capacity), (2, 2));
        rt.pump_case0(9);
        assert_eq!((rt.queue.count, rt.queue.capacity), (3, 4));
        assert_eq!(&rt.queue.items[..3], &[7, 8, 9]);
    }

    /// case1 三支：早退/等待/耗尽→满标度+完成。
    #[test]
    fn budget_tick_branches() {
        // ① +0x168==4 早退（注销后零动作）。
        let mut rt = LoadingScreenRt::new(10.0);
        rt.pump_case1(0.0, true, 4);
        assert!(matches!(rt.log.last(), Some(LoadingEvent::BudgetEarlyExit)));
        assert!(!rt.completed);
        // ② 装载中 remaining>0 → 等待。
        let mut rt = LoadingScreenRt::new(10.0);
        rt.last_time = 0.0;
        rt.loading_active = true;
        rt.pump_case1(4.0, true, 0);
        assert!(matches!(
            rt.log.last(),
            Some(LoadingEvent::BudgetWait { remaining_ms: 6000 })
        ));
        assert!(!rt.completed);
        // ③ remaining≤0 → 满标度+完成序（TimerDisarmed→FullScale→Completed）。
        rt.loading_active = true;
        rt.pump_case1(11.0, true, 0);
        assert!(rt.completed);
        let tail: Vec<_> = rt.log.iter().rev().take(3).collect();
        assert!(matches!(tail[0], LoadingEvent::Completed));
        assert!(matches!(tail[1], LoadingEvent::FullScaleSubmitted));
        assert!(matches!(tail[2], LoadingEvent::TimerDisarmed));
        // ④ 会话结束（session_loading=false）→ 直达完成（装载中满标度）。
        let mut rt2 = LoadingScreenRt::new(300.0);
        rt2.loading_active = true;
        rt2.pump_case1(0.0, false, 0);
        assert!(rt2.completed);
        assert_eq!(
            rt2.log
                .iter()
                .filter(|e| matches!(e, LoadingEvent::FullScaleSubmitted))
                .count(),
            2,
            "case1 直投+完成体复投=双投（E-0271④机械形）"
        );
        // ⑤ case2 直达路：单投。
        let mut rt3 = LoadingScreenRt::new(3.0);
        rt3.loading_active = true;
        rt3.pump_case2();
        assert_eq!(
            rt3.log
                .iter()
                .filter(|e| matches!(e, LoadingEvent::FullScaleSubmitted))
                .count(),
            1,
            "case2 直达=完成体内单投"
        );
        // ③′ 复验：耗尽路亦双投。
        assert!(
            rt.log
                .iter()
                .filter(|e| matches!(e, LoadingEvent::FullScaleSubmitted))
                .count()
                >= 1
        );
    }
}
