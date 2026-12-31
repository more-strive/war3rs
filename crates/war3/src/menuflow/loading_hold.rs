//! menuflow·装载屏停留泵（Play 交接在案后、装载屏在屏 1 在场期间的每帧驱动；
//! 2026-12-12 DOTA-START-W 写码窗，菜单台账 R202）。
//!
//! 证据契约（全部在库，零新取证）：
//! - **`+0x1ec` 写站**＝CLoading 槽55 体首句 `+0x1ec = FUN_6f154da0()`（raw
//!   `out-20261116070630-e0238b-progresswriter-e7h7.json` 的 `0x6f2bd430`；
//!   时间源 `FUN_6f154da0`=GetTickCount 毫秒→秒，E-0271 增补 MENU-EV3）。
//! - **case1 预算消费 `FUN_6f2d58b0`**（E-0271 事实④／E-0287 增补二 事实⑬⑮；
//!   R522·SEQ-EV2 机读三分）：GameStart 事件 `0x4009007e` 到达（槽55 尾注册
//!   带 case 值 1；事件源＝启动体 `FUN_6f2848d0` 体内自送站 `0x6f28490e`，
//!   E-0338 G2 站表）→先注销→`remaining = +0x1f0 − (now − +0x1ec)`→装载中∧
//!   会话活且 `>0`→起 tag2 定时；失效路三分——非装载中＝直投(2)+完成体
//!   （块 D 单投后报告完成）／会话完＝零延迟 arm（fullscale(1)+激活链·无 timer·
//!   无完成体）／`≤0`＝完成体直调（投递(2)由完成体条件门承载一次）。
//!   **只执行一次**（注销后不再响应）。
//! - **case2 完成体 `FUN_6f2cdba0`**（E-0271 事实④／E-0238 增补；R522·
//!   SEQ-EV2 门序 join）：预算定时器到期触发（到期 thunk `FUN_6f7c0560`→
//!   CKeyEvent→槽3）→拆布防＋条件满标度（装载中∧mode!=0）＋完成报告（E-0342 K3）。
//! - **装载屏在场维持**＝世界启动/初始化链内联周期调泵门（E-0338 G3-4
//!   「单线程增量帧维持」；E-0238 事实⑤ 43 站时间片）——产品承载＝世界装配
//!   在装载屏在屏期间执行，装配完成即交接。
//!
//! 显式输入（未证处不猜）：
//! - 本机开局使用 E-0213 的 POOL 查询结果（false）。其他入口沿用既有
//!   停留泵输入。装配完成与会话类型是独立读数。
//! - `[+0x1e4]`（地图自带装载屏资产在场旗，E-0287 增补二 事实⑫）沿
//!   [`crate::glue::loadingpump::LoadingScreenRt::loading_active`] 的读数来自 W3I 的
//!   装载屏编号或模型路径（E-0165 增补事实③）。
//! - **装载屏拆除条件静态未证**（E-0238 未决⑤／E-0338 未决8＝运行期时序）：
//!   本泵不加任何人为最短停留；预算等待臂只约束进度条走满时长。

use super::runtime::MenuRuntime;

/// 停留泵一帧的读数（E-0271④／EV2 事实⑮）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadingHoldStep {
    /// 无停留：装载运行期不在场（未进装载屏）。
    Idle,
    /// 本帧执行了 case1 预算消费；`completed`＝失效路直落完成体（三分 b/c：
    /// remaining≤0 或非装载中；会话结束路零延迟 arm 不落完成体）。
    BudgetConsumed { completed: bool },
    /// 等待中（tag2 预算定时器未到期）。
    Waiting,
    /// 本帧预算定时器到期→case2 完成体。
    Expired,
    /// 完成体已执行（后续帧的稳态读数）。
    Completed,
}

/// 装载屏停留泵状态（窗口主循环每帧驱动；纯逻辑，可单测）。crate 内使用。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct LoadingHold {
    /// `+0x1ec` 写站已执行（槽55 体首句时刻）。
    entered: bool,
    /// case1 预算消费已执行（GameStart 到达后只一次）。
    budget_consumed: bool,
    local_session: bool,
}

impl LoadingHold {
    pub(crate) fn bind_local_session(&mut self) {
        self.local_session = true;
    }

    pub(crate) fn enter(&mut self, menu: &mut MenuRuntime, now: f32) {
        if self.entered {
            return;
        }
        if let Some(rt) = menu.loading.as_mut() {
            self.entered = true;
            rt.last_time = now;
            println!(
                "LOADING-HOLD-ENTER now={now:.3} budget={} (+0x1ec 写站＝槽55 体首句；E-0238⑦＋E-0271④)",
                rt.budget
            );
        }
    }

    /// 停留泵一帧。`now`＝墙钟秒（与 `+0x1ec` 同域）；`world_ready`＝世界
    /// 装配完成读数（case1 的会话装载查询输入）。
    pub(crate) fn pump(
        &mut self,
        menu: &mut MenuRuntime,
        now: f32,
        world_ready: bool,
    ) -> LoadingHoldStep {
        if menu.loading.is_none() {
            return LoadingHoldStep::Idle;
        }
        self.enter(menu, now);
        let session_loading = !self.local_session && !world_ready;
        if !self.budget_consumed {
            self.budget_consumed = true;
            // case1（GameStart 0x4009007e 到达；启动体尾自送 0x6f28490e）：
            menu.pump_loading_tick(now, session_loading, 0);
            let completed = menu.loading.as_ref().is_some_and(|rt| rt.completed);
            return LoadingHoldStep::BudgetConsumed { completed };
        }
        let Some(rt) = menu.loading.as_ref() else {
            return LoadingHoldStep::Idle;
        };
        if rt.completed {
            return LoadingHoldStep::Completed;
        }
        // case2 触发源：预算定时器到期（到期 thunk FUN_6f7c0560）。
        let due = rt
            .budget_timer
            .is_some_and(|t| f64::from(now) >= t.deadline);
        if !due {
            return LoadingHoldStep::Waiting;
        }
        menu.loading_budget_timer_expired(session_loading);
        LoadingHoldStep::Expired
    }
}

impl MenuRuntime {
    /// 停留泵在屏门：当前屏＝1（CLoading）且装载运行期在场。
    pub(crate) fn loading_hold_on_screen(&self) -> bool {
        self.rt.mgr.current == Some(1) && self.loading.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::glue::loadingpump::LoadingEvent;

    impl MenuRuntime {
        /// 停留泵稳态读数：完成体已执行（case1 立即完成或 case2 到期）。
        fn loading_hold_completed(&self) -> bool {
            self.loading.as_ref().is_some_and(|rt| rt.completed)
        }
    }

    const HOLD_TEST_CORPUS: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/WarcraftIIIFrozenThrone"
    );

    /// 构造带装载运行期的最小运行时（真实切屏入口；语料缺席即跳过——辅助
    /// 形同 `window/tests.rs` 的 `sp4win_*` 族，不动共享测试文件）。
    fn runtime_with_loading() -> Option<MenuRuntime> {
        if !std::path::Path::new(HOLD_TEST_CORPUS)
            .join("War3.mpq")
            .is_file()
        {
            return None;
        }
        let cfg = crate::menuflow::MenuConfig {
            datadir: Some(HOLD_TEST_CORPUS.to_string()),
            prefs_store: crate::menuflow::PrefsStoreKind::Memory,
            boot_screen: Some(2),
            ..Default::default()
        };
        let mut m = crate::menuflow::assemble::assemble(&cfg).expect("assemble");
        m.switch_with_audio(1, "loading-hold-test");
        (m.rt.mgr.current == Some(1) && m.loading.is_some()).then_some(m)
    }

    /// 首帧＝`+0x1ec` 写站＋case1 一次；`[+0x1e4]==0`（生产输入未接）⇒ case1
    /// 耗尽/门不过路直投一次满标度并落完成体（注销→拆 timer→Completed；完成
    /// 体内条件臂因 `[+0x1e4]==0` 不复投），后续帧稳态 Completed。
    #[test]
    fn first_frame_writes_timestamp_and_consumes_budget_once() {
        let Some(mut m) = runtime_with_loading() else {
            println!("SKIP loading_hold: corpus missing");
            return;
        };
        let mut hold = LoadingHold::default();
        hold.enter(&mut m, 12.5);
        let rt = m.loading.as_mut().unwrap();
        rt.bind_completion_slot(0);
        assert!(rt.take_completion_report().is_none());
        let step = hold.pump(&mut m, 12.5, false);
        let rt = m.loading.as_ref().unwrap();
        assert_eq!(
            step,
            LoadingHoldStep::BudgetConsumed { completed: true },
            "[+0x1e4]==0 → case1 直落完成体"
        );
        assert_eq!(rt.last_time, 12.5, "+0x1ec 写站=首帧 now");
        assert_eq!(
            rt.log.first(),
            Some(&LoadingEvent::BudgetUnregister),
            "case1 先注销（FUN_6f30fa20）"
        );
        assert!(rt.completed, "完成体已执行");
        assert_eq!(rt.budget_timer, None, "完成体拆 timer");
        assert_eq!(
            rt.log
                .iter()
                .filter(|e| matches!(e, LoadingEvent::FullScaleSubmitted))
                .count(),
            1,
            "case1 直投一次；完成体条件臂（装载门 [+0x1e4]!=0）不过不投"
        );
        assert!(
            !rt.log
                .iter()
                .any(|e| matches!(e, LoadingEvent::BudgetWait { .. })),
            "等待臂未起（[+0x1e4]==0）"
        );
        let n = rt.log.len();
        assert_eq!(hold.pump(&mut m, 12.6, false), LoadingHoldStep::Completed);
        assert_eq!(m.loading.as_ref().unwrap().log.len(), n, "稳态帧零新事件");
        let rt = m.loading.as_mut().unwrap();
        assert_eq!(rt.take_completion_report(), Some(0));
        assert_eq!(rt.take_completion_report(), None);
        assert!(m.loading_hold_completed());
        assert!(m.loading_hold_on_screen());
    }

    /// `[+0x1e4]!=0` 等待臂：case1 起 tag2 定时（deadline=now+remaining）→
    /// 未到期帧 Waiting → 到期帧 Expired＝thunk 拆支（param=0 单发）＋
    /// CKeyEvent＋完成体。
    #[test]
    fn wait_arm_arms_timer_then_expires_into_completion() {
        let Some(mut m) = runtime_with_loading() else {
            println!("SKIP loading_hold: corpus missing");
            return;
        };
        let mut hold = LoadingHold::default();
        hold.pump(&mut m, 20.0, false);
        // 首帧按 [+0x1e4]==0 已完成；重进装载屏置在场旗后重放等待臂
        // （world_ready=false＝会话装载中读数）。
        m.enter_loading_screen(0);
        m.loading.as_mut().unwrap().loading_active = true;
        let mut hold = LoadingHold::default();
        let step = hold.pump(&mut m, 100.0, false);
        assert_eq!(step, LoadingHoldStep::BudgetConsumed { completed: false });
        let rt = m.loading.as_ref().unwrap();
        let timer = rt.budget_timer.expect("等待臂起 tag2 定时");
        assert_eq!(timer.tag, 2);
        // 预算=3.0（空文本基，E-0238⑦）；remaining=3.0−(100−100)=3.0。
        assert!((timer.armed_duration - 3.0).abs() < 1e-6);
        assert!((timer.deadline - 103.0).abs() < 1e-6);
        assert!(!rt.completed);
        assert_eq!(hold.pump(&mut m, 101.5, false), LoadingHoldStep::Waiting);
        assert!(!m.loading.as_ref().unwrap().completed, "未到期不完成");
        assert_eq!(hold.pump(&mut m, 103.0, false), LoadingHoldStep::Expired);
        let rt = m.loading.as_ref().unwrap();
        assert!(rt.completed, "到期→case2 完成体");
        assert_eq!(rt.budget_timer, None, "完成体拆 timer");
        // R520·SEQ-EV 勘正（机读 param=+0xc=0）：thunk `cmp [edx+0xc],0`==0
        // →FUN_6f7c0420 拆支＝单发——零重布防。本测试原期望 `TimerRearmed`
        // 系 R520 勘正落码窗漏改的同域回归（基线红·成因登记 R523 任务记录），
        // R523 随签名线程一并勘正。
        assert!(
            !rt.log
                .iter()
                .any(|e| matches!(e, LoadingEvent::TimerRearmed { .. })),
            "param=0⇒零重布防（R520·SEQ-EV 勘正）"
        );
        let idx = rt
            .log
            .iter()
            .position(|e| matches!(e, LoadingEvent::TimerDisarmed))
            .expect("thunk 拆支记录（param=0 单发）");
        assert!(matches!(
            rt.log[idx + 1],
            LoadingEvent::KeyEventDelivered { tag: 2, .. }
        ));
        assert_eq!(hold.pump(&mut m, 104.0, false), LoadingHoldStep::Completed);
    }

    /// 装载运行期不在场＝无停留。
    #[test]
    fn idle_without_loading_runtime() {
        let Some(mut m) = runtime_with_loading() else {
            println!("SKIP loading_hold: corpus missing");
            return;
        };
        m.loading = None;
        let mut hold = LoadingHold::default();
        assert_eq!(hold.pump(&mut m, 0.0, false), LoadingHoldStep::Idle);
        assert!(!m.loading_hold_completed());
        assert!(!m.loading_hold_on_screen());
    }
}
