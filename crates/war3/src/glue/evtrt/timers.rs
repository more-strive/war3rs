//! 计时器族：CEventTimer 布防/媒体时长与到点泵（`impl EventRuntime` 分文件承载）。

use super::*;

impl EventRuntime {
    /// 显式推进/同步定时器墙钟时刻（秒）。
    pub fn set_timer_clock(&mut self, now_secs: f64) {
        self.timer_clock_secs = now_secs;
    }

    /// 登记 `(screen, tag)` 的层媒体时长（秒，源自 `SequenceQueue::submit` 真实返回）。
    pub fn set_timer_media_duration(&mut self, screen: u8, tag: u32, duration_secs: f32) {
        self.timer_media_durations
            .insert((screen, tag), duration_secs);
    }

    /// 读取 `(screen, tag)` 已登记的层媒体时长（缺席返回 `0.0`——如实落媒体缺席停摆臂）。
    pub fn timer_media_duration(&self, screen: u8, tag: u32) -> f32 {
        self.timer_media_durations
            .get(&(screen, tag))
            .copied()
            .unwrap_or(0.0)
    }

    /// CEventTimer 布防原语（E-0270②⑤：`FUN_6f7c0480(delay, tag, obj, 0)`——
    /// 先经 `FUN_6f7c0420` 拆同 `(screen, tag)` 旧柄；`0.0 < delay` 时建柄写
    /// `+0x10 = delay`、`deadline = now_secs + f64::from(delay)` 并返回 `true`；
    /// `delay <= 0.0`（含 `0.0` 媒体缺席、负值、`NaN`）时仅拆旧柄、不建新柄，记
    /// [`ActionEvent::TimerMediaAbsent`] 并返回 `false`）。
    pub fn arm_case_timer(
        &mut self,
        screen: u8,
        tag: u32,
        site_va: u32,
        delay_secs: f32,
        now_secs: f64,
    ) -> bool {
        // FUN_6f7c0420：无论新 delay 是否为正，先拆同 (screen, tag) 旧柄。
        self.case_timers
            .retain(|t| !(t.screen == screen && t.tag == tag));
        if delay_secs > 0.0 {
            let deadline = now_secs + f64::from(delay_secs);
            self.case_timers.push(CaseTimer {
                screen,
                tag,
                armed_duration: delay_secs,
                deadline,
            });
            self.log.push(ActionEvent::TimerArmed {
                screen,
                tag,
                site_va,
                armed_duration: delay_secs,
                deadline,
            });
            true
        } else {
            self.log.push(ActionEvent::TimerMediaAbsent {
                screen,
                tag,
                site_va,
                delay_secs,
            });
            false
        }
    }

    /// `0x13` 族布防站（E-0270 事实⑤ / E-0286 增补四 `FUN_6f2ee7a0` 延迟路）：
    /// 显式计算 `delay = media_duration_secs + TIMER_TAG_013_EXTRA_SECS`（`+ 0.2s`）后
    /// 转调 [`Self::arm_case_timer`]。
    pub fn arm_case_timer_013(
        &mut self,
        screen: u8,
        site_va: u32,
        media_duration_secs: f32,
        now_secs: f64,
    ) -> bool {
        let delay_secs = media_duration_secs + TIMER_TAG_013_EXTRA_SECS;
        self.arm_case_timer(screen, 0x13, site_va, delay_secs, now_secs)
    }

    /// 墙钟定时器泵（E-0170×E-0270⑤：主泵 `FUN_6f0603b0` 仅弹出并派发
    /// `deadline <= now_secs` 的条目，未到期保留；多条到期按 `deadline` 升序稳定派发，
    /// 回调内新布防以 `now_secs` 计算 `deadline` 且不抢跑本泵）。返回本泵派发数。
    pub fn pump_case_timers(&mut self, now_secs: f64) -> usize {
        self.timer_clock_secs = now_secs;
        let mut due = Vec::new();
        let mut pending = Vec::with_capacity(self.case_timers.len());
        for t in self.case_timers.drain(..) {
            if t.deadline <= now_secs {
                due.push(t);
            } else {
                pending.push(t);
            }
        }
        self.case_timers = pending;
        due.sort_by(|a, b| a.deadline.total_cmp(&b.deadline));
        let count = due.len();
        for t in due {
            self.log.push(ActionEvent::TimerExpired {
                screen: t.screen,
                tag: t.tag,
            });
            self.dispatch_case(t.screen, t.tag, 0);
        }
        count
    }

    /// SP 入场编排直达布防（E-0270③④⑤：入场链 槽30 case5 门控→…→过渡
    /// 布防体 arm tag 0x1a，接真实媒体时长 `delay_secs` 与当前墙钟 `now_secs`）。
    /// **0x15/0x16 分发触发序=运行期未证（E-0270 未决①）**：本面以 case0x16 布防体
    /// （`FUN_6f2c8d60`）为入场直达承载；`delay_secs <= 0.0` 如实走媒体缺席停摆臂。
    pub fn arm_single_player_entry(&mut self, delay_secs: f32, now_secs: f64) -> bool {
        self.arm_case_timer(
            4,
            cases::SP_EXIT_CASE,
            cases::SP_ARM_016_HANDLER,
            delay_secs,
            now_secs,
        )
    }

    /// SP 模式选择点击边沿重布防（E-0270③ 消费链运行期承载，见
    /// [`Self::dispatch_single_player`] 档注）：五模式钮/Cancel 分发后以
    /// case0x16 布防体重布防 tag 0x1a——delay=`(4, 0x1a)` 已登记媒体时长，
    /// 墙钟=当前 `timer_clock_secs`（调用方输入事件前已同步）。同 (4,0x1a)
    /// 拆旧替换。
    ///
    /// **媒体缺席（`<=0.0`）=保持现状不拆旧**：`FUN_6f2e4580` 点击本不动
    /// 0x1a 定时器——若走 [`Self::arm_case_timer`] 停摆臂（拆旧不建新）会把
    /// 既有布防（如入场颗）一并拆掉，劣于不作为；缺席时返回 `false`=未布防，
    /// 既有布防原样留防（入场颗到期照常执行切屏）。
    pub fn arm_mode_transition(&mut self) -> bool {
        let dur = self.timer_media_duration(4, cases::SP_EXIT_CASE);
        if dur <= 0.0 {
            return false;
        }
        let now = self.timer_clock_secs;
        self.arm_case_timer(
            4,
            cases::SP_EXIT_CASE,
            cases::SP_ARM_016_HANDLER,
            dur,
            now,
        )
    }
}
