//! AsyncIdle 泵与三 (l) 伴队产品承载（E-0231 增补（WSIM-EV4）§WS12 定谳消费；
//! 对局台账 R231 WSIM-W2 纯消费写码窗 2026-12-11——零 REA job、零 War3.exe
//! 启动/attach、零运行期探针、零视觉判读）。
//!
//! 权威面＝`docs/evidence/e0231.md`「增补（WSIM-EV4·R230）」§WS12；期望值源
//! ＝`evidence/summaries/e0231-ws12-static.txt`（sha256 `2b3ee3b2…dbc272`，93/93
//! 双跑同哈希）；探针 `evidence/parsers/probe_e0231ws12_static.py`。目标
//! `Game.dll` sha256 `e04d1716…0c3a`。
//!
//! # 泵全形（§WS12：FUN_6f02eef0，699B）
//!
//! 门 `[DAT_6fbb82bc+0x3c]==0` → **纪元钟切量子循环** `while([0x6fbb82d4]<dt)`：
//! 每轮按序 `FUN_6f0325c0(&0x6fbb82d4)`（族1(l) 壳）→`FUN_6f032600`（族2(l) 壳）
//! →`FUN_6f0325e0`（族3(l) 壳）→`FUN_6f0528b0(&0x6fbb82d4)` 读回——纪元钟由走查
//! 内部推进；**尾段门 `DAT_6fbb81d4<=dt`**（DAT_6fbb81d4=+0.0f cell，同 ε 冲零域）
//! → 三壳各单轮走查（传 &dt 主域）。WS10「族1(l)=mgr+0x44 双趟」的趟=泵体内两
//! 调用段（量子趟+尾段趟）。
//!
//! # 三中继壳与 walker 族
//!
//! 壳＝ECX 透传微壳（67B×3）：族1(l)/族2(l)/族3(l) 队对象经 ECX 进同族 walker
//! （`FUN_6f036e70/6f036fb0/6f036f10`）——walker 是**族身份**体、队列（主队/
//! 伴队）是 ECX 选择；WS12 三族 52 条逐字节同构（机械对拍：替换弹环/重臂/自身
//! 名后三体相等）。产品承载＝[`TimerDomain`] 单源步进核复用（步进核全形＝
//! TIMER-EV4 G1/EM2 六步推进支两段收割夹重基＋空转支；§WS12「推进支门
//! `[族+0x48]<=cand` 真跨纪元才走」对 R226 供给修正的直接印证——零新步进实现）。
//!
//! # 产品供给面（显式输入，非引擎字段）
//!
//! - 门读数 `[管理器+0x3c]`、各伴队暂停位 `[队+0x4c]bit0`、值源 `[队+0x48]`：
//!   显式供给（主队值源=TIMER-EV4 G1 固定 300.0f；伴队 +0x48 值未直钉＝同堆
//!   构造族候选，供给面承载不猜值）；
//! - 量子推进量：`[0x6fbb82d4]` 推进站=FUN_6f0528b0 读回体**未开**（沿留）——
//!   推进量显式供给；`None` 且钟<dt 时量子循环**结构化 Pending 止轮**（尾段
//!   同停），不猜推进量继续走查。
//!
//! # 内容注册面（沿留）
//!
//! 三 (l) 队的**内容侧**（什么订阅/条目落伴队）＝WSIM-EV4 未闭合（订阅通道
//! 23 站落族1 域=主队承载；comp 选队位 `[comp+0x14]bit31` 置=族3(l)——内容
//! 载体=motion chain，E-0250 C7）。本模型只承载**队状态与泵编排**；内容注册
//! 走 [`TimerDomain::insert`] 显式输入（无运行期生产方接线＝执行域沿留）。
//! 族4 无 (l) 伴队（WS10 七行全景），[`AsyncIdlePump::lanes`] 的
//! `families[3]` 恒空置。

use crate::math::softfloat::soft_add;
use crate::tick_consumers::{FamilyStepReport, TimerDomain};

/// AsyncIdle 泵 `FUN_6f02eef0`。
pub const FN_ASYNC_IDLE_PUMP: u32 = 0x6f02_eef0;
/// AsyncIdle 纪元钟 cell `[0x6fbb82d4]`（量子循环切分域）。
pub const ASYNC_IDLE_EPOCH_CLOCK_CELL: u32 = 0x6fbb_82d4;
/// `DAT_6fbb81d4`＝+0.0f cell（尾段门基准；同 walker ε 冲零域读值）。
pub const CELL_POS_ZERO_6FBB81D4: u32 = 0x6fbb_81d4;
/// 纪元钟读回/推进站 `FUN_6f0528b0`——**WS23（WSIM-EV6 R234）体级闭合**＝
/// 全局软减体（非泵私有推进体）：同算法族两独立体之一（[`FN_QUEUE_SOFT_ADD`]
/// 为另一体；非字面共享体）＋「泵量子推进站」＝其 TIMER 域角色名（census 站
/// [`SOFTSUB_PUMP_STATION`] 在册；R231 沿留「FUN_6f0528b0 体」闭合）。
/// 体级形态与零捷径不对称见文件尾 WS23 节（[`SOFTSUB_CENSUS_STATIONS`]）。
pub const FN_EPOCH_READBACK: u32 = 0x6f05_28b0;
/// walker 软加原语 `FUN_6f0529d0`（cand=soft_add(钟,dt)——WS23 体级＝
/// 软减同算法族第二独立体）。
pub const FN_QUEUE_SOFT_ADD: u32 = 0x6f05_29d0;
/// walker 冲零容差 cell `DAT_6fb59470`（`0x3556bf95`≈8e-7；增补四事实U 同值）。
pub const WALKER_TOL_CELL: u32 = 0x6fb5_9470;
/// 泵门偏移：`[DAT_6fbb82bc+0x3c]==0` 放行（对 GameTick 门体 +0x38 分立）。
pub const PUMP_GATE_OFFSET: u32 = 0x3c;
/// 堆弹核 `FUN_6f0321e0`（1 基堆 count@[队列+0x1c]；due 相等才序号平键
/// tie-break——WS12 体级全形，产品承载=TimerDomain heap_pop 同形）。
pub const FN_POP_CORE: u32 = 0x6f03_21e0;
/// 重插臂：族3 `FUN_6f0364c0`／族2 `FUN_6f036530`（due'=soft_add(t')→flags=
/// (~0x10000)|0x20000→sift-up 族3=0x6f032700/族2=0x6f0327b0——事实W 逐项对合）。
/// WS23 取舍对齐：值源 `[队+0x48]` 直钉不放＝[`REARM_SRC_048_DIRECT_PIN_NOT_RELEASED`]
pub const FN_REARM_F3: u32 = 0x6f03_64c0;
pub const FN_REARM_F2: u32 = 0x6f03_6530;
pub const FN_SIFT_UP_F3: u32 = 0x6f03_2700;
pub const FN_SIFT_UP_F2: u32 = 0x6f03_27b0;

/// 三 (l) 伴队身份表（§WS12：走查壳→walker→弹环→重臂→槽位）。
///
/// 槽位对合 [`crate::tick_consumers::WS10_QUEUE_WALK_HOSTS`] (l) 行
/// （族1(l)=AGILE_DATA+0x44／族2(l)=Ipse+0x68／族3(l)=Ipse+0x110）与
/// [`crate::tick_consumers::WS3_ASYNC_IDLE_L_OFFSETS`]；弹环/重臂对=WS12
/// walker 体级（f2=0x6f0351a0/0x6f035010、f3=0x6f035150/0x6f034fd0——
/// [`crate::tick_consumers::TIMER_FAMILY_PAIRS`] 行2/行1 const join，测试锁）。
pub const WS12_LANE_BODIES: [(u32, u32, u32, u32, u32); 3] = [
    // (走查壳, walker, 弹环, 重臂, 队槽)
    (0x6f03_25c0, 0x6f03_6e70, 0x6f03_5100, 0x6f03_4f90, 0x44), // 族1(l)
    (0x6f03_2600, 0x6f03_6fb0, 0x6f03_51a0, 0x6f03_5010, 0x68), // 族2(l)
    (0x6f03_25e0, 0x6f03_6f10, 0x6f03_5150, 0x6f03_4fd0, 0x110), // 族3(l)
];

/// 一次泵步的显式输入（门/暂停/值源/量子推进=供给面，见模块档）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AsyncIdlePumpInput {
    /// `[DAT_6fbb82bc+0x3c]==0` 门读数（显式供给；false=零走查）。
    pub gate_mgr_3c_open: bool,
    /// 泵参数 dt（秒域；尾段走查的 dt 域）。
    pub dt: f32,
    /// 每量子 `[0x6fbb82d4]` 推进量＝供给位（`None` 且钟<dt ⇒ 结构化
    /// Pending 止轮：量子与尾段同停，不猜推进量）。
    pub epoch_clock_advance: Option<f32>,
    /// 各伴队暂停位 `[队+0x4c]bit0` 读数供给（族1(l)/族2(l)/族3(l) 序）。
    pub lane_paused: [bool; 3],
    /// 各伴队值源 `[队+0x48]` 读数供给（主队=TIMER-EV4 G1 固定 300.0f；伴队
    /// 未直钉——供给面显式承载）。
    pub lane_src_048: [f32; 3],
}

impl Default for AsyncIdlePumpInput {
    fn default() -> Self {
        Self {
            gate_mgr_3c_open: true,
            dt: 0.0,
            epoch_clock_advance: None,
            lane_paused: [false; 3],
            lane_src_048: [0.0; 3],
        }
    }
}

/// 一次泵步的可观察报告（形状级：走查序与供给域标记）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AsyncIdlePumpReport {
    /// 量子循环逐轮三走查报告（外层=轮序；内层=族1(l)→族2(l)→族3(l)——
    /// §WS12 泵体 call 序 0x6f0325c0→0x6f032600→0x6f0325e0）。
    pub quantum_walks: Vec<[FamilyStepReport; 3]>,
    /// 尾段三走查（同序；dt 主域单轮——`DAT_6fbb81d4(+0.0f)<=dt` 门开才有）。
    pub tail_walks: [Option<FamilyStepReport>; 3],
    /// 量子推进供给缺席（结构化 Pending 止轮标记——零伪造推进）。
    pub quantum_advance_pending: bool,
    /// 门拦截（`[管理器+0x3c]!=0`）——零走查。
    pub gate_blocked: bool,
    /// 步后纪元钟（供给推进量累加形状；推进站语义=沿留）。
    pub epoch_clock_after: f32,
}

/// AsyncIdle 泵（FUN_6f02eef0）与三 (l) 伴队状态。
///
/// 走查力学= [`TimerDomain`] 单源步进核复用（walker 族体 WS12 52 条同构——
/// 族1(l)/族2(l)/族3(l) 对应 `families[0..3]` 的同族步进体；主队走查共用同
/// 一核，零新实现）。`families[3]` 恒空置（族4 无 (l) 伴队）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AsyncIdlePump {
    /// 三 (l) 伴队堆态（下标 0/1/2=族1(l)/族2(l)/族3(l)）。
    pub lanes: TimerDomain,
    /// `[0x6fbb82d4]` 纪元钟现值（供给推进量累加承载）。
    pub epoch_clock_6fbb82d4: f32,
    /// 量子循环轮数（审计）。
    pub quantum_iterations: u32,
    /// 尾段走查壳调用数（审计；门关/推进缺席=0）。
    pub tail_shell_calls: u32,
}

impl AsyncIdlePump {
    /// 泵一步（§WS12 全形：门→量子循环→尾段门单轮）。
    ///
    /// 量子趟 dt 实参=走查当时钟值（壳收 `&0x6fbb82d4`——同轮三壳同值）；
    /// 尾段趟 dt 实参=泵参数 dt。门关=零走查；量子推进供给缺席且钟<dt=
    /// 结构化 Pending 止轮（量子与尾段同停）。
    pub fn pump_step(&mut self, input: AsyncIdlePumpInput) -> AsyncIdlePumpReport {
        let mut report = AsyncIdlePumpReport::default();
        if !input.gate_mgr_3c_open {
            report.gate_blocked = true;
            return report;
        }
        // 纪元钟切量子循环 while([0x6fbb82d4]<dt)。
        while self.epoch_clock_6fbb82d4 < input.dt {
            let Some(advance) = input.epoch_clock_advance else {
                // 推进量供给缺席＝结构化 Pending：止轮（不猜推进量继续走查）。
                report.quantum_advance_pending = true;
                return report;
            };
            let dt_arg = self.epoch_clock_6fbb82d4;
            let mut trio = std::array::from_fn(|_| FamilyStepReport::default());
            for lane in 0..3usize {
                trio[lane] = self.lanes.step_family_with_dt(
                    lane,
                    input.lane_paused[lane],
                    input.lane_src_048[lane],
                    dt_arg,
                );
            }
            // 读回站 FUN_6f0528b0＝供给位承载（推进量累加形状；站体沿留）。
            self.epoch_clock_6fbb82d4 = soft_add(self.epoch_clock_6fbb82d4, advance);
            self.quantum_iterations += 1;
            report.quantum_walks.push(trio);
        }
        // 尾段门 DAT_6fbb81d4(+0.0f)<=dt → 三壳单轮走查（传 &dt 主域）。
        if input.dt >= 0.0 {
            for lane in 0..3usize {
                let r = self.lanes.step_family_with_dt(
                    lane,
                    input.lane_paused[lane],
                    input.lane_src_048[lane],
                    input.dt,
                );
                report.tail_walks[lane] = Some(r);
                self.tail_shell_calls += 1;
            }
        }
        report.epoch_clock_after = self.epoch_clock_6fbb82d4;
        report
    }
}

// ── WS23（WSIM-EV6 R234）：软减双体级＋callers 全普查＋沿留取舍
//    （登记面零行为——体级定谳消费；产品 soft_addsub 单源承载合法维持，
//    softfloat 头注勘误候选见节尾注记） ──

/// 软减 callers 全普查站数（**1358 站**，0x6f02e6de..0x6f8abae0 零逐站登记
/// ——全局软原语定谳；摘要 S3.softsub_census_1358）。
pub const SOFTSUB_CENSUS_STATIONS: u32 = 1358;
/// 普查站址域（min/max——摘要 S3 机械钉）。
pub const SOFTSUB_CENSUS_MIN: u32 = 0x6f02_e6de;
pub const SOFTSUB_CENSUS_MAX: u32 = 0x6f8a_bae0;
/// 泵/GameTick 域普查站（0x6f02ef61 在册＝「泵量子推进站」TIMER 域角色名
/// 坐实——TIMER-EV3 在档；WS23 定谳行）。
pub const SOFTSUB_PUMP_STATION: u32 = 0x6f02_ef61;
/// 软减零捷径·sub a 零域臂（`a 零域→−b 直取`：0−0=−0 位型 0x80000000
/// ＝TIMER-EV3 emu 在档对合；add 臂对称＝a 零域→b/b 零域→a——**零捷径
/// 不对称**＝引擎退化域体级坐实）。
pub const SOFTSUB_ZERO_SHORTCUT_SUB_ZERO_BITS: u32 = 0x8000_0000;
/// div32 位门普遍内联形普查标记（`add eax,0xfd800000` 首页 100 站未穷尽
/// ——WS16 位门非孤立实例；产品 flush_div32/clamp_bits/E-0327 分支形同族
/// 认知升级：产品三承载各注其址有意不合并的口径不变，全域逐站普查=面外
/// 登记不投）。
pub const DIV32_INLINE_FAMILY_PAGE1: u32 = 100;
/// WS23 沿留取舍（R231 移交）：伴队值源 `[队+0x48]=300.0f` 直钉**不放**——
/// 值/ABI 三方同构在档（lane +0x48=300.0f/DAT_6fbb8268=300/TIMER-EV4 G1）；
/// 写站归 CIpse 构造域（0x6f105930=CIpse 析构体在库、构造域未开）＝登记
/// 沿留。产品侧供给面（[`AsyncIdlePumpInput::lane_src_048`] 显式输入）维持。
pub const REARM_SRC_048_DIRECT_PIN_NOT_RELEASED: &str = "[lane+0x48]=300.0f direct-pin withheld; writer belongs to CIpse ctor domain (6f105930=dtor in-arch, ctor unopened)";
//
// **WS23 勘误候选登记（注释级，归后续触及窗）**：`crate::math::softfloat`
// 头注「add/sub 共核（sub=b 翻号后同构）」读法按 WS23 定谳落注为
// 「**算法同构、体分立**」（引擎侧 FUN_6f0528b0/FUN_6f0529d0 为两独立体，
// 非字面共享体；零捷径不对称 sub/add 臂互异）——产品单源建模合法维持，
// 本窗文件域不含 math/＝只登记不改（对局台账 R236）。
