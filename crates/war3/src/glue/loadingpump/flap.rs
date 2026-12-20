//! CLoading 装载帧泵·复核段 flap 微路（case1 六元格逐站读数走查＋三路翻转
//! 改道块 D；E-0271 增补·FLAPWALK-EV 消费＝写码窗 MENU-FLAPMODEL-W 2026-12-20
//! 菜单台账 R527，纯消费零新 REA job）。
//!
//! 证据契约（写码前置——R526·FLAPWALK-EV 机读全钉；权威面＝
//! `docs/evidence/e0271.md` 增补·FLAPWALK-EV＋摘要
//! `evidence/summaries/e0271g-flapwalk-ev.txt`〔52/52 SELF-CHECK ALL PASS·
//! 双跑同哈希 ca543d96…48a97e〕＋探针 `evidence/parsers/
//! probe_e0271g_flapwalk_ev.py`；Game.dll sha256 e04d1716…0c3a）：
//! - **复核段读格**＝FUN_6f2d58b0（case1）内 `[esi+0x1e4]` 读站恰三
//!   {0x6f2d5919/0x6f2d5963/0x6f2d597e}＋mode 查询站恰三
//!   {0x6f2d5935/0x6f2d596c/0x6f2d5987→FUN_6f30e910}＝装载旗逐站三读×mode
//!   逐站三询的严格站序格 read1→q1→read2→q2→read3→q3→复核落空零延迟 arm
//!   （0x6f2d5996）；E8 12/E9 0/10 jcc 既档零漂移复验（R522·SEQ-EV2 join）。
//! - **三路翻转窗（路径感知机读）**＝0x6f2d596a je→块 D＝窗 {read1→read2}
//!   ·到达路 callee 恰一 q1（arm 站 0x6f2d5954 在末 jcc 0x6f2d594a 之后＝
//!   出口路非到达路）·极性 load 1→0／0x6f2d5985 je→块 D＝窗 {read2→read3}
//!   ·到达路 callee 恰一 q2·极性 load 1→0／0x6f2d598e jne→块 D＝窗
//!   {q2→q3}·到达路 callee 零（仅 je/comiss/jae/cmp/je 非调用站）·极性
//!   mode 0→1＝三路全指向块 D push 2（0x6f2d59a5）＝翻转即放弃零延迟 arm
//!   改走 case1 直投(2)+完成体。
//! - **翻转源**＝`+0x1e4` 写方普查（全 .text 成员形 411 站＝写 141/读 270·
//!   带 [0x6f2ac000,0x6f2ee000) 写站 14）定谳：装载旗 mid-body 翻转写方＝
//!   槽55 对站（0x6f2bd63b 清零/0x6f2bd664 条件赋值·同体一次执行成对写＝
//!   e0287 事实⑫三站字节 join）＝mid-body 翻转仅发生于槽55 重执行（帧重建
//!   窗）；mode 翻转源＝tag 三站 {ctor 0x6f301444/teardown 0x6f30d70a/动态
//!   0x6f30e7ca·e0319 §U-Q8B-2 join}＋TLS[0xd] 会话指针换绑通道（setter
//!   普查沿留域窗——R526 节沿留①）；槽55 分派＝纯 vtable
//!   （全文件 dword 引用恰 vtable slot55 槽自身 0x6f9837ac＝主表
//!   0x6f9836d0+0xDC·分派站 0x6f0907c3 `call [eax+0xdc]`＝e0325 R394 join）。
//! - **完成体门序**＝FUN_6f2cdba0 拆布防（0x6f2cdba9）→装载门
//!   （0x6f2cdbae 读旗）→mode 门（0x6f2cdbb7）→投递(2)（0x6f2cdbc4）→通知
//!   （0x6f2cdbcf）＝R522·SEQ-EV2 tcomplete 门序 join 站级钉死＝flap 改道
//!   块 D 后完成体按**翻转后现值**关门（旗已 0→装载门关直尾·不二次投递
//!   不通知）。窗 A/B 翻转后旗=0→装载门关＝单投闭合；窗 C（q3≠0·旗=
//!   read3≠0 在场）翻转后现值 {装载门开∧mode 门开}→完成体投递(2)+通知＝
//!   机读门序直接推论（block D 直投(2)+完成体投递(2)＝两站投递），已登记
//!   任务记录精度注记归归属窗复核。
//! - **可达格**＝复核段一入口 {0x6f2d593c je（q1==0）/0x6f2d594a jbe
//!   （remaining≤0）}；复核段二入口 {0x6f2d5973 je（q2==0）/q2≠0∧rem>0
//!   fall-through 0x6f2d597e}（q2≠0∧remaining≤0→0x6f2d597c jae 完成体直调
//!   出）；arm 出口 {0x6f2d5954 正延迟（q1≠0∧rem>0）/0x6f2d5996 零延迟
//!   （read3≠0∧q3==0）}。
//! - **显式未决/UNPROVEN**：翻转站到达时刻的真值序列属运行期采样——六元格
//!   为显式输入边界，模型不造真值；完成体 mode 门读数＝翻转后现值（到达块
//!   D 前最后 mode 采样承载：主链/窗 A→q1·窗 B→q2·窗 C→q3；装载门关路该
//!   值不消费）；TLS[0xd] 换绑 setter 普查沿留（R526 节沿留①）；翻转源的
//!   运行期触发时序承原样（R526 节沿留④他机）。

use super::{arm_wait, BudgetTimer, LoadingEvent, LoadingScreenRt};

// ─────────────────────────
// 复核段站址钉（R526·FLAPWALK-EV S1/S2/S3 机械转录）
// ─────────────────────────

/// `+0x1e4` 读站三站（严格站序）。
pub const FLAP_READ1: u32 = 0x6f2d_5919;
pub const FLAP_READ2: u32 = 0x6f2d_5963;
pub const FLAP_READ3: u32 = 0x6f2d_597e;
/// mode 查询站三站（target＝FUN_6f30e910）。
pub const FLAP_Q1: u32 = 0x6f2d_5935;
pub const FLAP_Q2: u32 = 0x6f2d_596c;
pub const FLAP_Q3: u32 = 0x6f2d_5987;
/// 三路翻转窗出口站（全指向块 D push 2）：A/B＝je（load 1→0）·C＝jne
/// （mode 0→1）。
pub const FLAP_BRANCH_A: u32 = 0x6f2d_596a;
pub const FLAP_BRANCH_B: u32 = 0x6f2d_5985;
pub const FLAP_BRANCH_C: u32 = 0x6f2d_598e;
/// 块 D push 2 站与 case1 直投(2) 站（FUN_6f2e72b0；R522·SEQ-EV2 join）。
pub const FLAP_BLOCK_D_PUSH2: u32 = 0x6f2d_59a5;
pub const FLAP_BLOCK_D_SUBMIT: u32 = 0x6f2d_59a9;
/// 完成体直调入口（0x6f2d59ae→FUN_6f2cdba0＝三分 b 出站）。
pub const FLAP_COMPLETION_DIRECT: u32 = 0x6f2d_59ae;
/// 翻转窗到达路 callee 集（显式输入边界——窗内最后一个跳向窗尾读站的 jcc
/// 之前的 call 站；窗 A 的 arm 站 0x6f2d5954 在末 jcc 0x6f2d594a 之后＝出口
/// 路非到达路）。(站址, 靶体) 对。
pub const FLAP_WINDOW_A_CALLEES: [(u32, u32); 1] = [(0x6f2d_5935, 0x6f30_e910)];
pub const FLAP_WINDOW_B_CALLEES: [(u32, u32); 1] = [(0x6f2d_596c, 0x6f30_e910)];
pub const FLAP_WINDOW_C_CALLEES: [(u32, u32); 0] = [];

// ─────────────────────────
// 翻转源钉（R526·FLAPWALK-EV S4/S5/S7 机械转录）
// ─────────────────────────

/// 槽55 对站字节（翻转源＝同体一次执行成对写；e0287 事实⑫ join）：
/// 清零 `c783e401000000000000`／条件赋值 `8983e4010000`。
pub const FLAP_S55_CLR_BYTES: [u8; 10] =
    [0xc7, 0x83, 0xe4, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00];
pub const FLAP_S55_SET_BYTES: [u8; 6] = [0x89, 0x83, 0xe4, 0x01, 0x00, 0x00];
/// CLoading 主 vt slot55 槽自身（0x6f9836d0+0xDC＝全文件 dword 引用恰一站）
/// 与纯 vtable 分派站（`call dword ptr [eax+0xdc]`；e0325 R394 join）。
pub const CLOADING_SLOT55_VT_CELL: u32 = 0x6f98_37ac;
pub const SLOT55_VCALL_SITE: u32 = 0x6f09_07c3;
/// mode tag 写站三站（翻转源 (a)：ctor/teardown `mov [x+0x2288],0x4e4f4e45`
/// ／动态 `mov [edi+0x2288],ebx`；e0319 §U-Q8B-2 join）。翻转源 (b)＝
/// TLS[0xd] 会话换绑通道（setter 普查沿留域窗）。
pub const MODE_TAG_CTOR: u32 = 0x6f30_1444;
pub const MODE_TAG_TEARDOWN: u32 = 0x6f30_d70a;
pub const MODE_TAG_DYNAMIC: u32 = 0x6f30_e7ca;

// ─────────────────────────
// 六元格显式输入
// ─────────────────────────

/// case1 复核段 flap 微路逐站读数序列（六元格显式输入——R526·FLAPWALK-EV；
/// pump 显式输入自单读数升格为逐站走查）。
///
/// 字段序＝严格站序格 read1→q1→read2→q2→read3→q3（`true`＝装载旗非 0／
/// mode 非 0）。翻转改道（三路全指向块 D push 2 [`FLAP_BLOCK_D_PUSH2`]＝
/// 翻转即放弃零延迟 arm 改走 case1 直投(2)+完成体）：
/// - 窗 A {read1→read2}（出口站 [`FLAP_BRANCH_A`] je·极性 load 1→0）：
///   read2==0；
/// - 窗 B {read2→read3}（出口站 [`FLAP_BRANCH_B`] je·极性 load 1→0）：
///   read3==0；
/// - 窗 C {q2→q3}（出口站 [`FLAP_BRANCH_C`] jne·极性 mode 0→1）：q3≠0。
///
/// 到达路 callee 集＝显式输入边界：窗 A 到达路恰 q1（arm 站 0x6f2d5954 在末
/// jcc 0x6f2d594a 之后＝出口路非到达路）；窗 B 到达路恰 q2；窗 C 到达路零。
/// 走查按分支表逐步消费六元格——未达站的字段被忽略（如主链 read1==0 路不
/// 消费 q2/read3/q3）。翻转即外部旗/mode 已变：走查把翻转后现值同步入
/// [`LoadingScreenRt::loading_active`]（完成体装载门=翻转后旗）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Case1FlapWalk {
    /// read1＝主链装载门读站（`[esi+0x1e4]`@0x6f2d5919）。
    pub read1: bool,
    /// q1＝mode 查询站 0x6f2d5935 读数（FUN_6f30e910()）。
    pub q1: bool,
    /// read2＝复核段一读站 0x6f2d5963（翻转窗 A 配对站）。
    pub read2: bool,
    /// q2＝复核段一查询站 0x6f2d596c 读数。
    pub q2: bool,
    /// read3＝复核段二读站 0x6f2d597e（翻转窗 B 配对站）。
    pub read3: bool,
    /// q3＝复核段二查询站 0x6f2d5987 读数（翻转窗 C 配对站）。
    pub q3: bool,
}

impl Case1FlapWalk {
    /// 稳定读数形（六站同值——单读数通道的逐站展开；R522 三分在稳定形下
    /// 逐支保持）。`loading_active`=+0x1e4 读数、`session_loading`=
    /// FUN_6f30e910() 读数。翻转源（槽55 重执行帧重建窗/mode tag 写站/TLS
    /// 换绑）的运行期逐站采样通道沿留。
    pub fn stable(loading_active: bool, session_loading: bool) -> Self {
        Self {
            read1: loading_active,
            q1: session_loading,
            read2: loading_active,
            q2: session_loading,
            read3: loading_active,
            q3: session_loading,
        }
    }
}

impl LoadingScreenRt {
    /// case1 主链走查（[`LoadingScreenRt::pump_case1`] 委托体——R522 三分
    /// ＋R526 flap 微路全支，站序/分支表逐条转录）。
    pub(super) fn case1_walk(&mut self, now: f32, slot168: u32, walk: Case1FlapWalk) {
        self.log.push(LoadingEvent::BudgetUnregister);
        if slot168 == 4 {
            self.log.push(LoadingEvent::BudgetEarlyExit);
            return;
        }
        if self.bar_media_present {
            self.log.push(LoadingEvent::MediaPreRoll);
        }
        let elapsed = now - self.last_time;
        let remaining = self.budget - elapsed;
        // read1（0x6f2d5919）：主链装载门——==0→0x6f2d5933 je 块 D（R522
        // 三分 c 非装载中路）。翻转后现值同步（显式输入升格：门值来自
        // walk.read1 而非内部态）。
        self.loading_active = walk.read1;
        if !walk.read1 {
            self.flap_block_d(walk.q1);
            return;
        }
        // q1（0x6f2d5935）——==0→0x6f2d593c je 复核段一（0x6f2d5963）。
        if !walk.q1 {
            self.flap_recheck_one(remaining, slot168, now, walk);
            return;
        }
        // remaining 门（comiss 0x6f2d5943 [0x6f950d84]=0.0f／jbe 0x6f2d594a：
        // remaining≤0→复核段一）。
        if remaining <= 0.0 {
            self.flap_recheck_one(remaining, slot168, now, walk);
            return;
        }
        // 正延迟 arm 站 0x6f2d5954（q1≠0∧rem>0 出口；EV2 事实⑮不变）。
        self.log.push(LoadingEvent::BudgetWait {
            remaining_ms: (remaining * 1000.0) as i64,
        });
        if let Some(outcome) = arm_wait(self.loading_active, slot168, remaining, now) {
            if let Some(t) = outcome.timer {
                self.budget_timer = Some(BudgetTimer {
                    tag: t.tag,
                    armed_duration: t.armed_duration,
                    deadline: t.deadline,
                    // R520·SEQ-EV 勘正：机读 param=+0xc=0（this 是 obj 槽
                    // +0x8）——到期＝单发（FUN_6f7c0420 拆支），不重布防。
                    param_nonzero: false,
                });
                self.log.push(LoadingEvent::WaitTimerArmed {
                    screen: t.screen,
                    tag: t.tag,
                    armed_duration: t.armed_duration,
                    deadline_secs: t.deadline,
                });
            }
        }
    }

    /// 复核段一（入口 {0x6f2d593c je q1==0／0x6f2d594a jbe rem≤0}→
    /// 0x6f2d5963；到达路 callee 恰 q1＝翻转窗 A 显式输入边界）。
    fn flap_recheck_one(&mut self, remaining: f32, slot168: u32, now: f32, walk: Case1FlapWalk) {
        // read2（0x6f2d5963）＋翻转窗 A（0x6f2d596a je·load 1→0）——read2==0
        // 即翻转（到达路 read1≠0）→块 D。翻转后旗=0 同步（完成体装载门=
        // 翻转后现值→门关直尾＝单投闭合）。
        self.loading_active = walk.read2;
        if !walk.read2 {
            self.flap_block_d(walk.q1);
            return;
        }
        // q2（0x6f2d596c）——==0→0x6f2d5973 je 复核段二（0x6f2d597e）。
        if !walk.q2 {
            self.flap_recheck_two(slot168, now, walk);
            return;
        }
        // comiss 反序（0x6f2d5978 0.0 vs remaining）／jae 0x6f2d597c：
        // remaining≤0→完成体直调 0x6f2d59ae（R522 三分 b：跳过 case1 直投
        // (2)，投递(2)由完成体条件门承载一次）。
        if remaining <= 0.0 {
            self.pump_case2(walk.q2);
            return;
        }
        // q2≠0∧rem>0 → fall-through 0x6f2d597e 复核段二。
        self.flap_recheck_two(slot168, now, walk);
    }

    /// 复核段二（入口 {0x6f2d5973 je q2==0／q2≠0∧rem>0 fall}→0x6f2d597e；
    /// 到达路 callee 零＝翻转窗 C 显式输入边界）。
    fn flap_recheck_two(&mut self, slot168: u32, now: f32, walk: Case1FlapWalk) {
        // read3（0x6f2d597e）＋翻转窗 B（0x6f2d5985 je·load 1→0）——read3==0
        // 即翻转（到达路 read2≠0）→块 D。翻转后旗=0 同步（同窗 A 单投闭合）。
        self.loading_active = walk.read3;
        if !walk.read3 {
            self.flap_block_d(walk.q2);
            return;
        }
        // q3（0x6f2d5987）＋翻转窗 C（0x6f2d598e jne·mode 0→1）——q3≠0→块 D。
        if walk.q3 {
            self.flap_block_d(walk.q3);
            return;
        }
        // read3≠0∧q3==0 → 零延迟 arm 站 0x6f2d5996（[esp]=eax=0＝
        // FUN_6f2ed9d0(0)：fullscale(1)+激活链·无 timer·无直投(2)·无完成体；
        // R522 三分 a 承载）。
        self.log.push(LoadingEvent::BudgetWait { remaining_ms: 0 });
        let _ = arm_wait(self.loading_active, slot168, 0.0, now);
    }

    /// 块 D（push 2 [`FLAP_BLOCK_D_PUSH2`]→直投(2) [`FLAP_BLOCK_D_SUBMIT`]→
    /// 完成体 [`FLAP_COMPLETION_DIRECT`]→FUN_6f2cdba0）：四入口 {0x6f2d5933
    /// 主链/0x6f2d596a 窗 A/0x6f2d5985 窗 B/0x6f2d598e 窗 C} 的共同承载。
    /// `session_loading`＝完成体 mode 门读数（翻转后现值＝到达块 D 前最后
    /// mode 采样：主链/窗 A→q1·窗 B→q2·窗 C→q3；装载门关路该值不消费——
    /// 装载门 read 站 0x6f2cdbae 短路）。
    fn flap_block_d(&mut self, session_loading: bool) {
        self.log.push(LoadingEvent::FullScaleSubmitted);
        self.pump_case2(session_loading);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 站址钉值（R526·FLAPWALK-EV S1/S2/S3/S4/S5/S7 机械转录；摘要 §检查行
    /// S1/S2/S3/S4/S5/S7 对应）。
    #[test]
    fn flap_station_and_window_pins() {
        assert_eq!(FLAP_READ1, 0x6f2d_5919, "read1 站");
        assert_eq!(FLAP_READ2, 0x6f2d_5963, "read2 站");
        assert_eq!(FLAP_READ3, 0x6f2d_597e, "read3 站");
        assert_eq!(FLAP_Q1, 0x6f2d_5935, "q1 站");
        assert_eq!(FLAP_Q2, 0x6f2d_596c, "q2 站");
        assert_eq!(FLAP_Q3, 0x6f2d_5987, "q3 站");
        assert_eq!(FLAP_BRANCH_A, 0x6f2d_596a, "窗 A 出口 je（load 1→0）");
        assert_eq!(FLAP_BRANCH_B, 0x6f2d_5985, "窗 B 出口 je（load 1→0）");
        assert_eq!(FLAP_BRANCH_C, 0x6f2d_598e, "窗 C 出口 jne（mode 0→1）");
        assert_eq!(FLAP_BLOCK_D_PUSH2, 0x6f2d_59a5, "块 D push 2 站");
        assert_eq!(FLAP_BLOCK_D_SUBMIT, 0x6f2d_59a9, "块 D 直投(2) 站");
        assert_eq!(FLAP_COMPLETION_DIRECT, 0x6f2d_59ae, "完成体直调入口");
        assert_eq!(
            FLAP_WINDOW_A_CALLEES,
            [(0x6f2d_5935, 0x6f30_e910)],
            "窗 A 到达路 callee 恰 q1（arm 站在末 jcc 后＝出口路）"
        );
        assert_eq!(
            FLAP_WINDOW_B_CALLEES,
            [(0x6f2d_596c, 0x6f30_e910)],
            "窗 B 到达路 callee 恰 q2"
        );
        assert_eq!(FLAP_WINDOW_C_CALLEES, [], "窗 C 到达路 callee 零");
        // 翻转源钉（S4/S5/S7）：槽55 对站字节＋vt slot55 槽＋分派站＋mode tag
        // 三站；与既有常量跨源对合。
        assert_eq!(
            FLAP_S55_CLR_BYTES,
            [0xc7, 0x83, 0xe4, 0x01, 0, 0, 0, 0, 0, 0],
            "槽55 清零字节"
        );
        assert_eq!(
            FLAP_S55_SET_BYTES,
            [0x89, 0x83, 0xe4, 0x01, 0, 0],
            "槽55 条件赋值字节"
        );
        assert_eq!(
            super::super::GATE_WRITER_SLOT55_CLEAR,
            0x6f2b_d63b,
            "槽55 清零站（与字节钉同站跨源）"
        );
        assert_eq!(
            super::super::GATE_WRITER_SLOT55_COND,
            0x6f2b_d664,
            "槽55 条件赋值站（与字节钉同站跨源）"
        );
        assert_eq!(
            CLOADING_SLOT55_VT_CELL, 0x6f98_37ac,
            "vt slot55 槽自身＝主表+0xDC"
        );
        assert_eq!(
            CLOADING_SLOT55_VT_CELL,
            super::super::CLOADING_MAIN_VT + 0xDC,
            "槽自身=主表 0x6f9836d0+0xDC 跨源对合"
        );
        assert_eq!(
            SLOT55_VCALL_SITE, 0x6f09_07c3,
            "纯 vtable 分派站（e0325 R394 join）"
        );
        assert_eq!(MODE_TAG_CTOR, 0x6f30_1444, "mode tag ctor 站");
        assert_eq!(MODE_TAG_TEARDOWN, 0x6f30_d70a, "mode tag teardown 站");
        assert_eq!(MODE_TAG_DYNAMIC, 0x6f30_e7ca, "mode tag 动态站");
    }

    /// 稳定形构造（六站同值——单读数通道逐站展开）。
    #[test]
    fn flap_walk_stable_shape() {
        let w = Case1FlapWalk::stable(true, false);
        assert_eq!(
            w,
            Case1FlapWalk {
                read1: true,
                q1: false,
                read2: true,
                q2: false,
                read3: true,
                q3: false
            },
            "稳定形＝旗三站同值×mode 三站同值"
        );
        let w2 = Case1FlapWalk::stable(false, true);
        assert!(!w2.read1 && w2.q1 && !w2.read2 && w2.q2 && !w2.read3 && w2.q3);
    }

    /// 翻转窗 A（read1≠0→read2==0，je 0x6f2d596a·load 1→0）→块 D：直投(2)
    /// ＋完成体装载门关（翻转后旗=0）＝单投·不通知。两入口各验一支：
    /// q1==0（je 0x6f2d593c）与 remaining≤0（jbe 0x6f2d594a）。
    #[test]
    fn flap_window_a_load_flip_single_dispatch() {
        // 入口①：q1==0（会话结束候选）＋翻转窗 A。
        let mut rt = LoadingScreenRt::new(10.0);
        rt.loading_active = true;
        rt.last_time = 0.0;
        rt.pump_case1(
            4.0,
            0,
            Case1FlapWalk {
                read1: true,
                q1: false,
                read2: false,
                q2: false,
                read3: false,
                q3: false,
            },
        );
        assert!(
            !rt.log
                .iter()
                .any(|e| matches!(e, LoadingEvent::BudgetWait { .. })),
            "翻转改道放弃零延迟 arm（无 BudgetWait）"
        );
        assert_eq!(
            rt.log
                .iter()
                .filter(|e| matches!(e, LoadingEvent::FullScaleSubmitted))
                .count(),
            1,
            "块 D 直投(2) 单投（完成体装载门关＝翻转后旗=0，R526⑥ 旗已 0 形）"
        );
        assert!(
            !rt.log.iter().any(|e| matches!(e, LoadingEvent::Completed)),
            "装载门关＝不通知（FUN_6f30ecf0 门后站）"
        );
        assert_eq!(
            rt.log.last(),
            Some(&LoadingEvent::TimerDisarmed),
            "直尾＝拆布防后无门后站"
        );
        assert!(rt.completed, "完成态置位（本体已执行）");
        assert!(!rt.loading_active, "翻转后现值同步（窗 A load 1→0）");
        // 入口②：remaining≤0＋翻转窗 A（q1≠0 支）。
        let mut rt2 = LoadingScreenRt::new(3.0);
        rt2.loading_active = true;
        rt2.last_time = 0.0;
        rt2.pump_case1(
            4.0,
            0,
            Case1FlapWalk {
                read1: true,
                q1: true,
                read2: false,
                q2: true,
                read3: true,
                q3: true,
            },
        );
        assert_eq!(
            rt2.log
                .iter()
                .filter(|e| matches!(e, LoadingEvent::FullScaleSubmitted))
                .count(),
            1,
            "rem≤0 入口翻转窗 A 同形单投"
        );
        assert!(!rt2.log.iter().any(|e| matches!(e, LoadingEvent::Completed)));
        assert!(!rt2.loading_active);
    }

    /// 翻转窗 B（read2≠0→read3==0，je 0x6f2d5985·load 1→0）→块 D 单投。
    /// 两入口各验一支：q2==0（je 0x6f2d5973）与 q2≠0∧rem>0 fall-through。
    #[test]
    fn flap_window_b_load_flip_single_dispatch() {
        // 入口①：q2==0。
        let mut rt = LoadingScreenRt::new(10.0);
        rt.loading_active = true;
        rt.last_time = 0.0;
        rt.pump_case1(
            4.0,
            0,
            Case1FlapWalk {
                read1: true,
                q1: false,
                read2: true,
                q2: false,
                read3: false,
                q3: false,
            },
        );
        assert_eq!(
            rt.log
                .iter()
                .filter(|e| matches!(e, LoadingEvent::FullScaleSubmitted))
                .count(),
            1,
            "窗 B 翻转（q2==0 入口）＝块 D 单投"
        );
        assert!(!rt.log.iter().any(|e| matches!(e, LoadingEvent::Completed)));
        assert!(!rt.loading_active, "翻转后旗=0 同步");
        // 入口②：q2≠0∧rem>0 fall（会话复活支——q1==0 入场后 q2 复活）。
        let mut rt2 = LoadingScreenRt::new(10.0);
        rt2.loading_active = true;
        rt2.last_time = 0.0;
        rt2.pump_case1(
            4.0,
            0,
            Case1FlapWalk {
                read1: true,
                q1: false,
                read2: true,
                q2: true,
                read3: false,
                q3: true,
            },
        );
        assert_eq!(
            rt2.log
                .iter()
                .filter(|e| matches!(e, LoadingEvent::FullScaleSubmitted))
                .count(),
            1,
            "窗 B 翻转（fall 入口）＝块 D 单投"
        );
        assert!(!rt2.log.iter().any(|e| matches!(e, LoadingEvent::Completed)));
    }

    /// 翻转窗 C（q2→q3 mode 0→1，jne 0x6f2d598e）→块 D：直投(2)＋完成体
    /// （装载门开＝旗=read3≠0 在场∧mode 门开＝翻转后 mode≠0）→完成体投递
    /// (2)+通知＝机读门序直接推论（两站投递·精度注记归归属窗复核——任务
    /// 记录 MENU-FLAPMODEL-W）。
    #[test]
    fn flap_window_c_mode_flip_block_d_then_completion_gates() {
        // 入口①：q2==0（会话死→q3 复活＝翻转 0→1）。
        let mut rt = LoadingScreenRt::new(10.0);
        rt.loading_active = true;
        rt.last_time = 0.0;
        rt.pump_case1(
            4.0,
            0,
            Case1FlapWalk {
                read1: true,
                q1: false,
                read2: true,
                q2: false,
                read3: true,
                q3: true,
            },
        );
        assert_eq!(
            rt.log
                .iter()
                .filter(|e| matches!(e, LoadingEvent::FullScaleSubmitted))
                .count(),
            2,
            "块 D 直投(2)＋完成体投递(2)（装载门开∧mode 门开——门序站 0x6f2cdbae/0x6f2cdbb7）"
        );
        assert!(
            rt.log.iter().any(|e| matches!(e, LoadingEvent::Completed)),
            "mode 门开＝通知（FUN_6f30ecf0）"
        );
        assert!(rt.completed);
        assert!(rt.loading_active, "旗=read3≠0 在场（窗 C 不翻旗）");
        // 入口②：q2≠0∧rem>0 fall（q1==0 入场后复活支）。
        let mut rt2 = LoadingScreenRt::new(10.0);
        rt2.loading_active = true;
        rt2.last_time = 0.0;
        rt2.pump_case1(
            4.0,
            0,
            Case1FlapWalk {
                read1: true,
                q1: false,
                read2: true,
                q2: true,
                read3: true,
                q3: true,
            },
        );
        assert_eq!(
            rt2.log
                .iter()
                .filter(|e| matches!(e, LoadingEvent::FullScaleSubmitted))
                .count(),
            2,
            "窗 C（fall 入口）同形两站投递"
        );
        assert!(rt2.log.iter().any(|e| matches!(e, LoadingEvent::Completed)));
    }

    /// 复核落空零延迟 arm（read3≠0∧q3==0→0x6f2d5996）：两入口各验一支——
    /// q2==0（会话结束路·R522 三分 a 承载）与 q2≠0∧rem>0 fall（复活后再死）。
    #[test]
    fn flap_recheck_zero_delay_arm_paths() {
        for (tag, walk) in [
            (
                "q2==0 入口",
                Case1FlapWalk {
                    read1: true,
                    q1: false,
                    read2: true,
                    q2: false,
                    read3: true,
                    q3: false,
                },
            ),
            (
                "fall 入口",
                Case1FlapWalk {
                    read1: true,
                    q1: false,
                    read2: true,
                    q2: true,
                    read3: true,
                    q3: false,
                },
            ),
        ] {
            let mut rt = LoadingScreenRt::new(10.0);
            rt.loading_active = true;
            rt.last_time = 0.0;
            rt.pump_case1(4.0, 0, walk);
            assert_eq!(
                rt.log.last(),
                Some(&LoadingEvent::BudgetWait { remaining_ms: 0 }),
                "{tag}"
            );
            assert!(
                !rt.log
                    .iter()
                    .any(|e| matches!(e, LoadingEvent::FullScaleSubmitted)),
                "{tag}: 零延迟 arm 无直投(2)（fullscale(1)≠投递(2)）"
            );
            assert!(
                !rt.log
                    .iter()
                    .any(|e| matches!(e, LoadingEvent::WaitTimerArmed { .. })),
                "{tag}: comiss 0x6f2eda0a jae＝不建 timer"
            );
            assert!(!rt.completed, "{tag}: 无完成体");
            assert!(rt.budget_timer.is_none(), "{tag}: 无定时器");
        }
    }

    /// 三分 b（q2≠0∧remaining≤0→0x6f2d597c jae 完成体直调）：两入口各验一支
    /// ——rem≤0（jbe 0x6f2d594a）与 q1==0（je 0x6f2d593c）；投递(2)由完成体
    /// 条件门承载恰一次。
    #[test]
    fn flap_completion_direct_paths() {
        for (tag, walk) in [
            (
                "rem≤0 入口",
                Case1FlapWalk {
                    read1: true,
                    q1: true,
                    read2: true,
                    q2: true,
                    read3: true,
                    q3: true,
                },
            ),
            (
                "q1==0 入口",
                Case1FlapWalk {
                    read1: true,
                    q1: false,
                    read2: true,
                    q2: true,
                    read3: true,
                    q3: true,
                },
            ),
        ] {
            let mut rt = LoadingScreenRt::new(3.0);
            rt.loading_active = true;
            rt.last_time = 0.0;
            rt.pump_case1(4.0, 0, walk);
            let tail: Vec<_> = rt.log.iter().rev().take(3).collect();
            assert!(matches!(tail[0], LoadingEvent::Completed), "{tag}");
            assert!(matches!(tail[1], LoadingEvent::FullScaleSubmitted), "{tag}");
            assert!(matches!(tail[2], LoadingEvent::TimerDisarmed), "{tag}");
            assert_eq!(
                rt.log
                    .iter()
                    .filter(|e| matches!(e, LoadingEvent::FullScaleSubmitted))
                    .count(),
                1,
                "{tag}: 完成体直调单投（R522 三分 b）"
            );
        }
    }

    /// 显式输入边界：主链门消费 walk.read1 而非内部态（升格语义——内部态与
    /// 读数序列分叉时以六元格为准）。
    #[test]
    fn flap_walk_is_the_explicit_input_boundary() {
        let mut rt = LoadingScreenRt::new(10.0);
        rt.loading_active = true;
        rt.last_time = 0.0;
        rt.pump_case1(
            4.0,
            0,
            Case1FlapWalk {
                read1: false,
                q1: true,
                read2: false,
                q2: false,
                read3: false,
                q3: false,
            },
        );
        assert_eq!(
            rt.log
                .iter()
                .filter(|e| matches!(e, LoadingEvent::FullScaleSubmitted))
                .count(),
            1,
            "read1==0→块 D（内部态 true 被显式输入覆盖）"
        );
        assert!(!rt.loading_active, "翻转后现值同步（read1=0）");
        assert!(!rt.log.iter().any(|e| matches!(e, LoadingEvent::Completed)));
    }
}
