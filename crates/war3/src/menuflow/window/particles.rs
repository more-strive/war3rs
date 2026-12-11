//! menuflow 在窗·背景 PRE2 粒子偏好应用态（E-0326；2026-12-11 自 `window.rs` 外移）。

use super::*;

// ---------------------------------------------------------------------------
// 背景 PRE2 粒子偏好应用态（E-0326 消费）
// ---------------------------------------------------------------------------

/// 菜单背景 PRE2 全局密度偏好的窗口侧应用态（E-0326 增补一 事实⑥⑦、
/// 消费注记二/三；E-0127 逐 id `0x0b`；E-0121 事实④ 写集/回滚集；
/// E-0272 增补·刀二 OK 差异检测 11 对 `+0x248↔0x0b`；E-0289 事实⑤ 装载
/// 只做列表选择 `FUN_6f0b41a0(v)`，无应用）。
///
/// 生效时机＝Options `Particles` 的 OK 确认边沿，且控件值相对进入 Options
/// 时的初值有差异（差异检测体语义：`FUN_6f023310(0x0b,…)` →
/// `FUN_6f76f700` → `FUN_6f19a2c0` 写全局密度 `0x6fb689ec`）。产品 OK 流
/// 不产生 `PrefApplied{0x0b}`（popup 选择 case=None 不入编辑通道，且
/// `0x0b` 不在 OK 写集/Cancel 回滚集）——故以 OK 流标记 `PrefWritten` 与
/// 同边沿 `DelayedWrite{screen:3,value:2}` 承载确认，以 `RollbackRead`/
/// `UiRefreshed` 标记 Cancel；临时编辑（仅写 `ok_values`/偏好缓存）零边沿
/// ⇒ 不改发射率。从未应用 ⇒ 渲染器保持全局初值
/// [`crate::prefs::PARTICLE_DENSITY_UNAPPLIED_INIT`]（1.0f）。
pub struct BackgroundParticlesPref {
    /// 最近一次确认应用的分档值（None=从未应用）。
    applied: Option<i32>,
    /// Options 进入时的控件初值（OK 差异检测基准；`ScreenSwitched{to:3}` 快照）。
    baseline: Option<i32>,
    /// `rt.log` 消费游标（只处理新事件）。
    cursor: usize,
    confirm_since_edge: bool,
    cancel_since_edge: bool,
}

impl BackgroundParticlesPref {
    pub fn new(cursor: usize) -> Self {
        Self {
            applied: None,
            baseline: None,
            cursor,
            confirm_since_edge: false,
            cancel_since_edge: false,
        }
    }

    /// 最近一次确认应用的分档（None=从未应用）。
    pub fn applied(&self) -> Option<i32> {
        self.applied
    }

    /// 消费 `rt.log` 自游标起的增量事件，返回本帧新确认的应用分档
    /// （None=无应用）。`control_value`＝控件当前值（`ok_values[0x0b]`，
    /// 缺省回退偏好缓存）。
    pub fn observe(
        &mut self,
        log: &[evtrt::ActionEvent],
        control_value: Option<i32>,
    ) -> Option<i32> {
        let start = self.cursor.min(log.len());
        let mut newly = None;
        for ev in &log[start..] {
            match ev {
                evtrt::ActionEvent::ScreenSwitched { to: 3, .. } => {
                    self.baseline = control_value;
                }
                evtrt::ActionEvent::PrefWritten { .. } => {
                    self.confirm_since_edge = true;
                    self.cancel_since_edge = false;
                }
                evtrt::ActionEvent::RollbackRead { .. } | evtrt::ActionEvent::UiRefreshed => {
                    self.cancel_since_edge = true;
                    self.confirm_since_edge = false;
                }
                evtrt::ActionEvent::DelayedWrite {
                    screen: 3,
                    value: 2,
                } => {
                    let confirm = self.confirm_since_edge || !self.cancel_since_edge;
                    let cancelled = self.cancel_since_edge;
                    self.confirm_since_edge = false;
                    self.cancel_since_edge = false;
                    if confirm && !cancelled {
                        if let Some(v) = control_value {
                            // 差异检测：与进入 Options 时初值相同=无修改，不施加
                            // （E-0272 刀二 OK 流比较存储值语义）。
                            let changed = self.baseline != Some(v);
                            if changed && self.applied != Some(v) {
                                self.applied = Some(v);
                                newly = Some(v);
                            }
                        }
                    }
                    self.baseline = None;
                }
                _ => {}
            }
        }
        self.cursor = log.len();
        newly
    }
}
