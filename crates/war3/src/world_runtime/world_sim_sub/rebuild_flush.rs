//! 重建冲刷执行域（E-0231 增补（WSIM-EV4）§WS13 定谳消费；对局台账 R231
//! WSIM-W2 纯消费写码窗 2026-12-11——零 REA job、零 War3.exe 启动/attach、
//! 零运行期探针、零视觉判读）。
//!
//! 权威面＝`docs/evidence/e0231.md`「增补（WSIM-EV4·R230）」§WS13；期望值源
//! ＝`evidence/summaries/e0231-ws12-static.txt`（93/93）。目标 `Game.dll`
//! sha256 `e04d1716…0c3a`。
//!
//! # 重建体 FUN_6f035f30 全形（§WS13）
//!
//! - `param_1==0` **全量支**＝FUN_6f033aa0(0)＋RTTI 三类型名重注册
//!   （AGILE_TYPE_RELATIONSHIP/DESCENDANTS/DATA）——基建注册面，产品无载体
//!   ＝登记不建模；`else` 支＝遍历 `[mgr+0x18]` 链清 `[节点+0x6c]`（vt+0x10
//!   调）＋每 8 节点或 63ms（GetTickCount 差>0x3f）喂进度回调——NIpse 对象
//!   链产品无载体＝登记不建模；
//! - **五趟对冲刷**（本模块执行域）：每趟＝清 `[Ipse mgr]+0x4c 律位旗`
//!   （队列槽偏移+0x4c＝bit0 位旗）→走查壳（dt=`&DAT_6fb593cc` 固定 cell，
//!   非纪元钟/主 dt 域——值未登记＝供给位）→弹环（步进核内含）：
//!   ①`+0x60`（=族2 主队 +0x14+0x4c）→族2 壳→族2 弹环；
//!   ②`+0xb4`（=族2 伴队 +0x68+0x4c）→族2 壳→族2 弹环；
//!   ③`+0x108`（=族3 主队 +0xbc+0x4c）→族3 壳→族3 弹环；
//!   ④`+0x15c`（=族3 伴队 +0x110+0x4c）→族3 壳→族3 弹环；
//!   ⑤族1 两队**堆级释放**＝`[AGILE mgr+0x40]/[+0x44]` 非零→族1 弹环
//!   （自身钟）＋FUN_6f0353d0（体未开＝登记站）＋堆对象 vt 槽0(1)——
//!   **族1 不走 (l) 走查壳**（0x6f0325c0 零调用）；
//! - **Ipse mgr 销毁**＝FUN_6f105930＋Ordinal_403 "delete"＋
//!   `DAT_6fbc5fb0=0`/`DAT_6fbe40a4=0`（FUN_6f02e3c0）＋`[mgr+0x34]`
//!   delete——残余未到期节点随堆对象销毁丢弃（产品=堆清空）；
//! - 冲刷时机 callers＝[`REBUILD_FLUSH_CALLERS`]（0x6f02e180/0x6f02fcf0
//!   会话切换体/0x6f030ac0）。**WS17（WSIM-EV5 R232）双宿主定谳**：
//!   `FUN_6f02e180`＝**AGILE_DATA 析构体**（138B `[0x6f02e180,0x6f02e209]`：
//!   置 vftable→`FUN_6f035f30(0,0)`＝**全量支**→[mgr+0x18]/[mgr+0x14] 两
//!   数组 Ordinal_403（RTTI 名 `s___PAVAgileAgentQuery___6fb7a8c0`/
//!   `s___E_6fb7a8b4`，−2）释放→尾 FUN_6f02de50；callers=[0x6f02ec70]）＋
//!   `0x6f02ec70`＝标量删除析构器（callers=[]＝AGILE_DATA vt 槽虚调进入
//!   零直接站——析构链冲刷触发语境=对象删除路径）；`FUN_6f030ac0`＝
//!   **增量冲刷壳**（21B `[0x6f030ac0,0x6f030ad4]`：`DAT_6fbb82bc!=0` 门→
//!   `FUN_6f035f30(1,in_ECX)`＝else 支（增量链遍历清 [节点+0x6c]），ECX
//!   透传回调上下文；callers=[`FUN_6f1c1f20` 会话编排拆除段]）——
//!   **param_1 分派语义补全：0=全量（AGILE_DATA 析构路径）/1=增量（会话
//!   编排拆除路径）**；第三宿主 0x6f02fcf0 会话切换体在档不变。
//!
//! # 走查力学单源
//!
//! 四趟走查＝ [`TimerDomain::step_family_with_dt`] 单源步进核（清位旗=
//! 执行器强制 `paused=false`；dt=供给的固定 cell 值）；族1 堆级弹环=
//! [`TimerDomain::ring_drain_at_local_clock`]（自身钟收割，无步进无重基）。
//! 族4 队（+0x164）不在 WS13 五趟对＝不在执行域（其冲刷侧处置未登记＝沿留）。

use crate::tick_consumers::{FamilyStepReport, FireReport, TimerDomain};

/// 重建体 `FUN_6f035f30`。
pub const FN_REBUILD_FLUSH: u32 = 0x6f035_f30;
/// 冲刷走查 dt cell `DAT_6fb593cc`（固定 cell 基准时刻；值未登记＝供给位）。
pub const FLUSH_DT_CELL: u32 = 0x6fb5_93cc;
/// 族1 堆级释放辅助站 `FUN_6f0353d0`（体未开＝登记站，无行为模型）。
pub const FN_FAMILY1_RELEASE_AUX: u32 = 0x6f03_53d0;
/// Ipse mgr 销毁体 `FUN_6f105930`（＋Ordinal_403 "delete"）。
pub const FN_IPSE_MGR_DTOR: u32 = 0x6f10_5930;
/// 单例清零站 `FUN_6f02e3c0`（`DAT_6fbc5fb0=0`/`DAT_6fbe40a4=0`）。
pub const FN_SINGLETON_CLEAR: u32 = 0x6f02_e3c0;
/// 冲刷时机 callers（0x6f02e180 AGILE_DATA 析构体／0x6f02fcf0 会话切换体
/// ／0x6f030ac0 增量冲刷壳——WS17 双宿主体已开，见模块档；0x6f02fcf0 体
/// 未开面=沿留）。
pub const REBUILD_FLUSH_CALLERS: [u32; 3] = [0x6f02_e180, 0x6f02_fcf0, 0x6f03_0ac0];

// ── WS17 双宿主站（WSIM-EV5 R232 定谳；体未在本模块执行域内——宿主语境
//    登记面，消费窗 R233 WSIM-W3 落注） ──

/// AGILE_DATA 析构体（FUN_6f02e180，138B [0x6f02e180,0x6f02e209]）＝全量支
/// 宿主：`*in_ECX=AGILE_DATA::vftable`→`FUN_6f035f30(0,0)`→[mgr+0x18]/
/// [mgr+0x14] 两数组 Ordinal_403（RTTI 名 s___PAVAgileAgentQuery___6fb7a8c0/
/// s___E_6fb7a8b4，−2）释放→尾 FUN_6f02de50；callers=[0x6f02ec70]。
pub const FN_AGILE_DATA_DTOR: u32 = 0x6f02_e180;
/// 标量删除析构器（0x6f02ec70）：FUN_6f02e180()→`flag&1`∧ECX≠0→
/// Ordinal_403()；自身 callers=[]＝**AGILE_DATA vt 槽虚调进入（零直接站）**。
pub const FN_SCALAR_DELETING_DTOR: u32 = 0x6f02_ec70;
/// 增量冲刷壳（FUN_6f030ac0，21B [0x6f030ac0,0x6f030ad4]）＝增量支宿主：
/// `DAT_6fbb82bc!=0` 门→`FUN_6f035f30(1,in_ECX)` else 支（增量链遍历清
/// [节点+0x6c]），调用方 ECX 透传回调上下文；callers=[FUN_6f1c1f20]。
pub const FN_INCREMENTAL_FLUSH_SHELL: u32 = 0x6f03_0ac0;
/// 会话编排体（FUN_6f1c1f20——增量壳唯一 caller；e0213 在档伪码：拆除段
/// FUN_6f2c1100()==0xc 臂→vt+0xd0→FUN_6f030ac0()→FUN_6f1ce010()…）。
pub const FN_SESSION_ORCHESTRATION_HOST: u32 = 0x6f1c_1f20;
/// 重建体 `FUN_6f035f30` param_1 分派语义（WS17 补全：0=全量支＝AGILE_DATA
/// 析构路径宿主传入；1=增量支＝会话编排拆除路径宿主传入——两支由两宿主
/// 调用形直接印证）。
pub const REBUILD_PARAM_FULL: u32 = 0;
pub const REBUILD_PARAM_INCREMENTAL: u32 = 1;
/// 析构体两数组释放的 RTTI 名 token（Ordinal_403 实参；WS13 RTTI 三类型名
/// 重注册支对偶面——AGILE_TYPE_RELATIONSHIP/DESCENDANTS/DATA 同域）。
pub const AGILE_DATA_DTOR_RTTI_RELEASES: [&str; 2] =
    ["s___PAVAgileAgentQuery___6fb7a8c0", "s___E_6fb7a8b4"];
/// 族1 两堆槽（AGILE mgr+0x40/+0x44——堆级释放对象）。
pub const FAMILY1_HEAP_SLOTS: [u32; 2] = [0x40, 0x44];

/// 五趟对冲刷站表（§WS13：位旗清站〔Ipse mgr 偏移〕→队槽→走查壳→弹环）。
///
/// 位旗偏移律＝队槽+0x4c＝bit0 位旗（WS13 定谳）；族2 两趟（主/伴）同壳同
/// 弹环，族3 两趟同壳同弹环——弹环身份=族 walker 体（WS12 同构对）。
pub const REBUILD_FLUSH_PASSES: [(&str, u32, u32, u32, u32); 4] = [
    // (队列名, Ipse 位旗清站, 队槽, 走查壳, 弹环)
    (
        "Ipse/Relation Dispatch/Queue",
        0x60,
        0x14,
        0x6f03_2600,
        0x6f03_51a0,
    ),
    (
        "Ipse/Relation Dispatch/Queue (l)",
        0xb4,
        0x68,
        0x6f03_2600,
        0x6f03_51a0,
    ),
    (
        "Ipse/Behavior Dispatch/Queue",
        0x108,
        0xbc,
        0x6f03_25e0,
        0x6f03_5150,
    ),
    (
        "Ipse/Behavior Dispatch/Queue (l)",
        0x15c,
        0x110,
        0x6f03_25e0,
        0x6f03_5150,
    ),
];

/// 一次重建冲刷的显式输入（dt/值源=供给面）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RebuildFlushInput {
    /// 冲刷走查 dt（`DAT_6fb593cc` 固定 cell 值——值未登记＝供给位显式输入）。
    pub flush_dt: f32,
    /// 四主队值源 `[队+0x48]` 读数供给（族2/族3 主队趟用 [1]/[2]）。
    pub main_src_048: [f32; 3],
    /// 三伴队值源供给（族2(l)/族3(l) 趟用 [1]/[2]）。
    pub lane_src_048: [f32; 3],
}

/// 一次重建冲刷的可观察报告。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RebuildFlushReport {
    /// 四趟走查报告（序=`REBUILD_FLUSH_PASSES`：族2 主→族2(l)→族3 主→族3(l)）。
    pub walk_passes: [FamilyStepReport; 4],
    /// 族1 两队堆级弹环（自身钟收割；`[AGILE+0x40]` 主堆→`[+0x44]` (l) 堆序）。
    pub family1_ring_drains: [Vec<FireReport>; 2],
    /// Ipse mgr 销毁站（残余未到期节点随堆对象销毁丢弃——产品=五队清空）。
    pub ipse_mgr_destroyed: bool,
}

/// 重建冲刷执行域（§WS13 else 支行为核心：五趟对＋族1 堆级释放＋mgr 销毁）。
///
/// - `main`=GameTick 门体四主队域（族1=#[0]、族2=#1、族3=#2）；
/// - `lanes`=三 (l) 伴队域（[`super::async_idle::AsyncIdlePump::lanes`] 同型
///   `TimerDomain`；族1(l)=#[0]、族2(l)=#1、族3(l)=#2）；
/// - 四趟走查强制 `paused=false`（清位旗=+0x4c bit0 清）；
/// - 族1 堆级释放不走查壳（弹环用自身钟）；FUN_6f0353d0=登记站；
/// - 尾段销毁支：五队残余未到期节点随堆对象销毁丢弃（堆清空）。
pub fn rebuild_flush_execute(
    main: &mut TimerDomain,
    lanes: &mut TimerDomain,
    input: &RebuildFlushInput,
) -> RebuildFlushReport {
    let mut report = RebuildFlushReport::default();
    // ①族2 主队（清 +0x60 位旗→族2 壳→族2 弹环）。
    report.walk_passes[0] =
        main.step_family_with_dt(1, false, input.main_src_048[1], input.flush_dt);
    // ②族2 伴队（清 +0xb4 位旗→族2 壳→族2 弹环）。
    report.walk_passes[1] =
        lanes.step_family_with_dt(1, false, input.lane_src_048[1], input.flush_dt);
    // ③族3 主队（清 +0x108 位旗→族3 壳→族3 弹环）。
    report.walk_passes[2] =
        main.step_family_with_dt(2, false, input.main_src_048[2], input.flush_dt);
    // ④族3 伴队（清 +0x15c 位旗→族3 壳→族3 弹环）。
    report.walk_passes[3] =
        lanes.step_family_with_dt(2, false, input.lane_src_048[2], input.flush_dt);
    // ⑤族1 两队堆级释放（不走查壳：弹环=自身钟 + FUN_6f0353d0 登记站 + 堆销毁）。
    report.family1_ring_drains[0] = main.ring_drain_at_local_clock(0);
    report.family1_ring_drains[1] = lanes.ring_drain_at_local_clock(0);
    // Ipse mgr 销毁（FUN_6f105930＋Ordinal_403＋单例清零站）——五队残余未到期
    // 节点随堆对象销毁丢弃（族4 队不在 WS13 五趟对＝不动，沿留）。
    main.families[0] = Default::default();
    main.families[1] = Default::default();
    main.families[2] = Default::default();
    lanes.families[0] = Default::default();
    lanes.families[1] = Default::default();
    lanes.families[2] = Default::default();
    report.ipse_mgr_destroyed = true;
    report
}
