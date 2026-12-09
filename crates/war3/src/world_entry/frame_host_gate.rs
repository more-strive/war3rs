//! ①定位：帧宿主 3 秒门域四槽的产品承载——`CWorldFrameWar3::slot11` 帧宿主
//! `FUN_6f368480`（this=wf=[CGameUI+0x3bc]）对 `[wf+0x380]`（帧头累加器）／
//! `[wf+0x388]`（旗）／`[wf+0x38c]`（请求）／`[wf+0x390]`（AsyncIdle 累计钟）四槽的
//! 读写站图。第五槽 `[wf+0x384]`＝deposit 侧累计钟，正身在
//! [`crate::tick_consumers::IdleUi::period_accum_384`]（`FUN_6f3617d0` 形既有模型面，
//! 零改动）；本面只在 ⑱ 复位臂经句柄补清零。2026-12-09 FHHOST-W 纯消费写码窗
//! （E-0313 增补（FHDRV-EV6）契约 **C-EV6-1**；零 REA job、零 War3.exe 启动/attach、
//! 零运行期探针、零新 E-ID）。
//!
//! ②证据锚：E-0313 增补（FHDRV-EV6，R212）§B（五槽逐站）／§D（契约）＋消费注记十三
//! （FHDRV-W3，R204）沿留登记；摘要 `evidence/summaries/e0313l-fhdrv-ev6-static.txt`
//! §2a–§2j（130/130，双跑同哈希 `31878a55…c67b2`）＋§3i/§3j（slot10 节流读者与拾取
//! 内层清零）；站序＝`evidence/summaries/e0313d-fxenv-ev4-static.txt` §2（帧宿主 24 站）
//! ＋在库 raw `evidence/raw/out-20261207060830-e0313f-lightdom-a7rq.json`（帧宿主全
//! 伪码＝第二通道对拍：帧头双累加在主支门前、⑥⑧⑱ 在主支内）。VA/字节钉=
//! [`anchors`]；五槽 disp32 覆盖窗站点清单=[`SLOT_SITE_SCAN`]。
//!
//! ③机械/语义转录（站序＝引擎执行序）：
//! - **初态**：wf 装配体 `FUN_6f35efb0`＝+0x380=0／**+0x388=1（装配即置旗）**／+0x38c=0／
//!   +0x390=0（[`FrameHostGateState::assembled`]＝缺省）。CGameUI ctor 的同偏移写站
//!   （+0x384=CAgentTimer vt 常量形等）＝外层 CGameUI 对象自身槽，非 wf 域（只登记）。
//! - **帧头**（主支门 `FUN_6f0a2300` 之前＝每次槽 11 派发必走）：[+0x23c] 取出清零
//!   →`[+0x390] += dt23c`（0x6f3684ba/c5/d8）→…→`[+0x380] += dt23c`
//!   （0x6f368548/552/557/55f）＝[`FrameHostGateState::head_advance_clock_390`]／
//!   [`FrameHostGateState::head_advance_acc_380`]（addss＝IEEE 单精度加）。
//! - **⑥置旗臂**（主支内、⑤天空站后⑦前）：`comiss [+0x380],[0x6f95fe7c]=3.0f`→
//!   **jbe＝严格 >**（≤3.0／NaN 不置）→`[+0x388]=1`＝[`FrameHostGateState::flag_arm`]。
//! - **⑧定步臂**：`cmp dword [+0x38c],0`≠0→`FUN_6f76ef80(&X,8)`→栈参 5.0f
//!   （`40a00000`）→`FUN_6f770670(&A,&B,5.0f)`＝环境总推进定步支＝
//!   [`FrameHostGateState::fixed_step_arm`]（门读＋journal；推进体由 drive.rs 车道内调）。
//! - **⑩消费臂**（`FUN_6f368e90` 体内、三队迭代头前）：`cmp [+0x388],0` 旗读门
//!   （体内零写站＝旗不清）→`cmp [+0x38c],0`→`[+0x38c]=0` 清零站 0x6f369123（体内
//!   +0x38c 写站恰 1）＝请求消费即清＝[`FrameHostGateState::batch_sync_arms`]。
//! - **⑱复位三连**（主支内、⑰后⑲前）：`cmp [+0x388],0`≠0→`[+0x388]=0`→
//!   `[+0x380]=0`→`[+0x384]=0`（deposit 侧累计钟由帧宿主侧门复位）＝
//!   [`FrameHostGateState::reset_triple_if_flagged`]。
//! - **置位方**：`FUN_6f346440`（384 B；软浮和链→`comiss xmm0,[0x6fbb8288]`→jbe→
//!   `[+0x38c]=1`）＝[`FrameHostGateState::set_request_38c`]（和与阈＝显式输入——软浮
//!   和链六 callee 体级与全局阈运行期值沿留）；`FUN_6f359470`（46 B 事件臂→
//!   `[+0x388]=1`；E8 caller 恰 1＝0x6f266dfa∈`FUN_6f266d70`）＝
//!   [`FrameHostGateState::event_arm_set_flag_388`]（事件体上游与 `FUN_6f3938c0` 体级
//!   沿留）；`FUN_6f3593f0`（10 B `[ecx+0x388]=1`）＝死码只登记。
//! - **slot10 节流读者**：`[wf+0x390]`→`comiss [0x6f98dffc]=0.12f`→jb＝
//!   [`FrameHostGateState::slot10_throttle_open`]（门谓词单源＝
//!   `game_input::worldframe::world_pickup_gate`，只引不复制）；拾取内层
//!   `FUN_6f36ec40` 清零站 0x6f36ed71＝[`FrameHostGateState::pick_inner_clear_clock_390`]。
//!
//! ④未决/UNPROVEN 边界：
//! - **主支门**：⑥/⑧/⑱/⑩ 以 `FUN_6f0a2300` 返≠0（`[wf+0x108]≠0`，写方未逐）为进入
//!   前提；产品臂体在根槽 11 派发即执行（门开投影——FHDRV-W/FXHOST-W 先例维持）。
//! - `FUN_6f368e90` 两臂内部体级未逐＝只落门读与清零形；清零站相对臂内控制流位置
//!   （臂内 vs 汇合点）摘要未钉（体内 +0x38c 写站恰 1、两读法终态同；臂体提前返回
//!   路径未证）。
//! - ⑧ 的 `FUN_6f76ef80(&X,8)`（0x6f36881e）体未逐＝不建模；`FUN_6f770670` 的
//!   `(&A,&B)` 前两实参消费体未逐（EV4 G 沿留）；产品定步支只进环境总推进体
//!   （贴花链→闪电尾段），池₁ TextTag＝⑭ 独立站（dt=`[+0x238]`）不入本支。
//! - `[wf+0x390]` 双承载：`game_input::worldframe::WorldFrameInputState{throttle_step,
//!   throttle_acc}`（INPUT-W3 R146 显式输入纯核，未接线）与本态 `wf_390_async_clock`
//!   （接线态）＝同一引擎槽的分立投影；累积式与 `throttle_reset` 同形由套件对拍锁。
//! - slot10 wf 类逐鼠标事件分派在 world_entry 侧未接线（R201：逐节点点测＝显式输入
//!   谓词）⇒ 拾取内层清零站只落写者面，无运行期调用方。
//! - `[+0x330]≠0`（⑩/⑮ 调用门）产品未单列（R201 接线：车道在场内 `run_batch`）。
//! - wf 装配时点＝产品链构造（缺省即装配初态）；装配重入（再装配）未建模。

use super::*;

/// 帧宿主 3 秒门域站图锚（Game.dll 1.27，sha256 `e04d1716…`；摘要
/// `evidence/summaries/e0313l-fhdrv-ev6-static.txt` §2／§3i／§3j）。
#[allow(dead_code)] // 锚表=文档面
pub mod anchors {
    /// 帧宿主 `CWorldFrameWar3::slot11`（wf vt 0x6f98dcd0 槽 11；门域写站宿主）。
    pub const FN_FRAME_HOST: u32 = 0x6f36_8480;
    /// wf 装配体（门域初态写站 0x6f35f335..0x6f35f371）。
    pub const FN_WF_ASSEMBLY: u32 = 0x6f35_efb0;
    /// CGameUI ctor（外层对象自身同偏移槽初态面——非 wf 域）。
    pub const FN_CGAMEUI_CTOR: u32 = 0x6f34_9fa0;
    /// CGameUI ctor `[CGameUI+0x384]` 预埋常量（CAgentTimer vt 常量形；E-0231 JGAP-EV
    /// 同锚）——与 deposit 侧 `[wf+0x384]` 累计钟分属两对象。
    pub const CGAMEUI_CTOR_384_CAGENT_TIMER_VT: u32 = 0x6f95_254c;
    /// `+0x38c` 请求置位体（软浮和链→阈比较→置请求）。
    pub const FN_REQUEST_SETTER_38C: u32 = 0x6f34_6440;
    /// 请求置位体体长。
    pub const REQUEST_SETTER_BODY_BYTES: usize = 384;
    /// 请求置位体 E8 callers（恰 6；0x6f344250∈模式域体 FUN_6f343dd0）。
    pub const REQUEST_SETTER_E8_CALLERS: [u32; 6] = [
        0x6f1f_423a,
        0x6f34_3dc0,
        0x6f34_4250,
        0x6f34_dad6,
        0x6f34_db65,
        0x6f37_c611,
    ];
    /// `+0x388` 置位死码（10 B `[ecx+0x388]=1; ret`；E8/imm/dword 全镜像零引用）。
    pub const FN_FLAG_SETTER_DEAD_388: u32 = 0x6f35_93f0;
    /// `+0x388` 事件臂置位体（46 B）。
    pub const FN_FLAG_SETTER_EVENT_ARM: u32 = 0x6f35_9470;
    /// 事件臂置位体 E8 caller（恰 1）。
    pub const EVENT_ARM_E8_CALLER: u32 = 0x6f26_6dfa;
    /// 事件臂置位体唯一 caller 宿主（事件体；CEvent vt 0x6f952160 局部→投递→尾调）。
    pub const FN_EVENT_BODY: u32 = 0x6f26_6d70;
    /// `CEvent` 虚表（事件体局部对象）。
    pub const CEVENT_VT: u32 = 0x6f95_2160;
    /// 场景对象批量同步体（⑩/⑮ 两站；旗读门与请求消费门宿主）。
    pub const FN_BATCH_SYNC: u32 = 0x6f36_8e90;
    /// 环境总推进（`(&A,&B,dt)` 三参；贴花→闪电尾段）。
    pub const FN_ENV_TOTAL_ADVANCE: u32 = 0x6f77_0670;
    /// slot10 世界拾取分派（`[wf+0x390]` 节流读者）。
    pub const FN_SLOT10: u32 = 0x6f36_83f0;
    /// 拾取内层（`[wf+0x390]` 清零站宿主）。
    pub const FN_PICK_INNER: u32 = 0x6f36_ec40;
    /// deposit 侧累加存入体（`[+0x23c]`/`[+0x384]`；产品=IdleUi::on_async_idle）。
    pub const FN_ASYNC_ACCUM: u32 = 0x6f36_17d0;

    /// 3.0f 门常量槽（⑥ comiss 与 deposit 溢出门同址）。
    pub const DAT_THREE_SEC_F: u32 = 0x6f95_fe7c;
    /// 请求置位体比较阈槽（全局；运行期值未证＝显式输入）。
    pub const DAT_REQUEST_THRESHOLD: u32 = 0x6fbb_8288;
    /// 0.12f 节流门常量槽（slot10）。
    pub const DAT_THROTTLE_012_F: u32 = 0x6f98_dffc;

    /// 3.0f 位型（[0x6f95fe7c]）。
    pub const THREE_SEC_F_BITS: u32 = 0x4040_0000;
    /// 5.0f 位型（⑧ 栈参 `40a00000`）。
    pub const FIXED_STEP_5F_BITS: u32 = 0x40a0_0000;
    /// 0.12f 位型（[0x6f98dffc]）。
    pub const THROTTLE_012_F_BITS: u32 = 0x3df5_c28f;
    /// +inf 位型（wf 装配 `[+0x394]` 初值；EV4 §E INF 门——非四槽，只登记）。
    pub const INF_BITS: u32 = 0x7f80_0000;

    // ── 站址（指令首址）──
    /// 帧头 `[+0x390]` 累加写（movss）。
    pub const SITE_CLOCK_390_ADD_WRITE: u32 = 0x6f36_84d8;
    /// 帧头 `[+0x380]` 累加写（movss）。
    pub const SITE_ACC_380_ADD_WRITE: u32 = 0x6f36_855f;
    /// ⑥ comiss（`[+0x380]` vs 3.0f）。
    pub const SITE_FLAG_ARM_COMISS: u32 = 0x6f36_87d3;
    /// ⑥ jbe（≤3.0／NaN 不置旗＝严格 > 极性）。
    pub const SITE_FLAG_ARM_JBE: u32 = 0x6f36_87da;
    /// ⑥ `[+0x388]=1`。
    pub const SITE_FLAG_ARM_WRITE: u32 = 0x6f36_87dc;
    /// ⑧ `cmp dword [+0x38c],0`。
    pub const SITE_REQ_GATE_CMP: u32 = 0x6f36_87f8;
    /// ⑧ 栈参 5.0f。
    pub const SITE_FIXED_STEP_PUSH: u32 = 0x6f36_882a;
    /// ⑧ `call FUN_6f770670`（帧内站恰 1）。
    pub const SITE_FIXED_STEP_CALL: u32 = 0x6f36_8837;
    /// ⑩ 旗读门 `cmp [+0x388],0`。
    pub const SITE_BATCH_FLAG_CMP: u32 = 0x6f36_8eeb;
    /// ⑩ 请求消费门 `cmp [+0x38c],0`。
    pub const SITE_BATCH_REQ_CMP: u32 = 0x6f36_9044;
    /// ⑩ 请求清零站 `[+0x38c]=0`。
    pub const SITE_BATCH_REQ_CLEAR: u32 = 0x6f36_9123;
    /// ⑱ `cmp [+0x388],0`。
    pub const SITE_RESET_GATE_CMP: u32 = 0x6f36_8927;
    /// ⑱ `[+0x388]=0`。
    pub const SITE_RESET_FLAG: u32 = 0x6f36_8930;
    /// ⑱ `[+0x380]=0`。
    pub const SITE_RESET_ACC: u32 = 0x6f36_893a;
    /// ⑱ `[+0x384]=0`。
    pub const SITE_RESET_DEPOSIT_ACC: u32 = 0x6f36_8944;
    /// slot10 `[+0x390]` 节流门 comiss。
    pub const SITE_SLOT10_COMISS: u32 = 0x6f36_8434;
    /// 拾取内层 `[+0x390]=0`。
    pub const SITE_PICK_INNER_CLEAR_CLOCK: u32 = 0x6f36_ed71;
    /// deposit 溢出复位 `[+0x384]=0`。
    pub const SITE_DEPOSIT_OVERFLOW_RESET: u32 = 0x6f36_1816;

    /// §2 字节钉全集（52 条；`[pin] 站址 = 字节` 逐条照录摘要 §2a–§2j）。
    pub const GATE_BYTE_PINS: [(u32, &str); 52] = [
        (0x6f34_a238, "c7878003000000000000"),
        (0x6f34_a242, "c7878803000000000000"),
        (0x6f34_a24c, "c787840300004c25956f"),
        (0x6f34_a256, "c7878c03000000000000"),
        (0x6f34_a260, "c7879003000000000000"),
        (0x6f35_f335, "c7867c03000000000000"),
        (0x6f35_f33f, "c7868003000000000000"),
        (0x6f35_f349, "c7868403000000000000"),
        (0x6f35_f353, "c7868803000001000000"),
        (0x6f35_f35d, "c7868c03000000000000"),
        (0x6f35_f367, "c7869003000000000000"),
        (0x6f35_f371, "c786940300000000807f"),
        (0x6f36_84af, "f30f108e3c020000"),
        (0x6f36_84ba, "f30f108690030000"),
        (0x6f36_84c5, "f30f58c1"),
        (0x6f36_84c9, "f30f114d88"),
        (0x6f36_84ce, "c7863c02000000000000"),
        (0x6f36_84d8, "f30f118690030000"),
        (0x6f36_8548, "f30f108680030000"),
        (0x6f36_8552, "f30f104d88"),
        (0x6f36_8557, "f30f58c1"),
        (0x6f36_855f, "f30f118680030000"),
        (0x6f36_87cb, "f30f108680030000"),
        (0x6f36_87d3, "0f2f057cfe956f"),
        (0x6f36_87da, "760a"),
        (0x6f36_87dc, "c7868803000001000000"),
        (0x6f36_87f8, "83be8c03000000"),
        (0x6f36_882a, "c704240000a040"),
        (0x6f36_8927, "83be8803000000"),
        (0x6f36_892e, "741e"),
        (0x6f36_8930, "c7868803000000000000"),
        (0x6f36_893a, "c7868003000000000000"),
        (0x6f36_8944, "c7868403000000000000"),
        (0x6f36_8eeb, "83be8803000000"),
        (0x6f36_9044, "83be8c03000000"),
        (0x6f36_9123, "c7868c03000000000000"),
        (0x6f34_6592, "0f2f058882bb6f"),
        (0x6f34_659b, "761d"),
        (0x6f34_65a1, "e8fa8d0000"),
        (0x6f34_65aa, "8b80bc030000"),
        (0x6f34_65b0, "c7808c03000001000000"),
        (0x6f35_93f0, "c7818803000001000000"),
        (0x6f35_9476, "e8255fffff"),
        (0x6f35_9487, "e834a40300"),
        (0x6f35_948c, "8b86bc030000"),
        (0x6f35_9492, "c7808803000001000000"),
        (0x6f26_6dce, "c745d46021956f"),
        (0x6f26_6de9, "e822452100"),
        (0x6f26_6df5, "e83684dcff"),
        (0x6f36_17de, "f30f588e84030000"),
        (0x6f36_17ee, "0f2f0d7cfe956f"),
        (0x6f36_1816, "c7868403000000000000"),
    ];

    /// §3i/§3j 字节钉（slot10 节流门三钉＋拾取内层清零站）。
    pub const SLOT10_READER_PINS: [(u32, &str); 4] = [
        (0x6f36_842c, "f30f108690030000"),
        (0x6f36_8434, "0f2f05fcdf986f"),
        (0x6f36_843b, "7221"),
        (0x6f36_ed71, "c7869003000000000000"),
    ];
}

/// 五槽 disp32 覆盖窗全扫描站点清单（摘要 §2i；wf 域 0x6f34..0x6f37；`(容器, 槽偏移,
/// disp32 窗站址集)`——站址＝disp32 域址，非指令首址）。写站全集＝帧宿主／装配体／
/// ctor／三 setter 体；读站＝帧宿主／⑥⑧⑱门／`FUN_6f368e90`／`FUN_6f34bd40`（CGameUI
/// 析构核读 +0x380/+0x384）／`FUN_6f34d500`；`(0x6f359220,+0x388)`×2＝back_prologue
/// 粗归（真身＝int3 界内无序言小函数 `FUN_6f3593f0`/`FUN_6f3594xx`）；`(0x6f3581b0,
/// +0x384)`×1＝lea 读者面。
#[allow(dead_code)] // 锚表=文档面
pub const SLOT_SITE_SCAN: [(u32, u32, &[u32]); 26] = [
    (0x6f34_6440, 0x38c, &[0x6f34_65b2]),
    (0x6f34_9fa0, 0x380, &[0x6f34_a23a]),
    (0x6f34_9fa0, 0x384, &[0x6f34_a24e]),
    (0x6f34_9fa0, 0x388, &[0x6f34_a244]),
    (0x6f34_9fa0, 0x38c, &[0x6f34_a258]),
    (0x6f34_9fa0, 0x390, &[0x6f34_a262]),
    (0x6f34_bd40, 0x380, &[0x6f34_bfb2, 0x6f34_c092, 0x6f34_c0ad]),
    (0x6f34_bd40, 0x384, &[0x6f34_bfc6, 0x6f34_c06a]),
    (0x6f34_d500, 0x380, &[0x6f34_d763, 0x6f34_d7f5, 0x6f34_d825]),
    (0x6f35_81b0, 0x384, &[0x6f35_81c2]),
    (0x6f35_9220, 0x388, &[0x6f35_93f2, 0x6f35_9494]),
    (0x6f35_efb0, 0x380, &[0x6f35_f341]),
    (0x6f35_efb0, 0x384, &[0x6f35_f34b]),
    (0x6f35_efb0, 0x388, &[0x6f35_f355]),
    (0x6f35_efb0, 0x38c, &[0x6f35_f35f]),
    (0x6f35_efb0, 0x390, &[0x6f35_f369]),
    (0x6f36_17d0, 0x384, &[0x6f36_17e2, 0x6f36_1801, 0x6f36_1818]),
    (0x6f36_83f0, 0x390, &[0x6f36_8430]),
    (
        0x6f36_8480,
        0x380,
        &[0x6f36_854c, 0x6f36_8563, 0x6f36_87cf, 0x6f36_893c],
    ),
    (0x6f36_8480, 0x384, &[0x6f36_8946]),
    (0x6f36_8480, 0x388, &[0x6f36_87de, 0x6f36_8929, 0x6f36_8932]),
    (0x6f36_8480, 0x38c, &[0x6f36_87fa]),
    (0x6f36_8480, 0x390, &[0x6f36_84be, 0x6f36_84dc]),
    (0x6f36_8e90, 0x388, &[0x6f36_8eed]),
    (0x6f36_8e90, 0x38c, &[0x6f36_9046, 0x6f36_9125]),
    (0x6f36_ec40, 0x390, &[0x6f36_ed73]),
];

/// ⑧ 定步臂栈参（`40a00000`＝5.0f；位钉＝[`anchors::FIXED_STEP_5F_BITS`]）。
pub const FIXED_STEP_5F: f32 = 5.0;

/// 帧宿主门域帧内 journal 事件（槽 11 臂内站序；每次走查整体替换）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FrameHostGateEvent {
    /// 帧头 `[+0x390] += dt23c`（0x6f3684ba/c5/d8）。
    Clock390Advanced { dt23c: f32, after: f32 },
    /// 帧头 `[+0x380] += dt23c`（0x6f368548/552/557/55f）。
    Acc380Advanced { dt23c: f32, after: f32 },
    /// ⑥ 置旗臂读（0x6f3687cb..0x6f3687dc；`set`＝严格 >3.0f 置 1）。
    FlagArm { acc_380: f32, set: bool },
    /// ⑧ 定步臂（`cmp dword [+0x38c],0` 0x6f3687f8 门开；dt=5.0f）。
    FixedStepArm,
    /// ⑩ `FUN_6f368e90` 两臂门读（旗读门 0x6f368eeb／请求消费门 0x6f369044→清零
    /// 0x6f369123）。
    BatchSyncArms {
        flag_arm: bool,
        request_consumed: bool,
    },
    /// ⑱ 复位三连（0x6f368930/3a/44；记复位前两累加器读数）。
    ResetTriple {
        acc_380_before: f32,
        accum_384_before: f32,
    },
}

/// 帧宿主 3 秒门域状态（wf 域四槽＋帧内 journal；显式输入域——置位方两体与拾取
/// 内层清零＝调用方显式动作，运行期调用方沿留）。缺省＝wf 装配初态。
#[derive(Debug, Clone, PartialEq)]
pub struct FrameHostGateState {
    /// `[wf+0x380]` 帧头累加器（帧头 `+= dt23c` @0x6f36855f；⑥ 比较源；⑱ 复位）。
    pub wf_380_acc: f32,
    /// `[wf+0x388]` 旗（装配即置位；⑥ `[+0x380]>3.0f` 置 1；⑱ 复位；`FUN_6f359470`
    /// 事件臂置位；⑩ 旗读门只读）。
    pub wf_388_flag: u32,
    /// `[wf+0x38c]` 请求（`FUN_6f346440` 置 1；⑧ ≠0→环境总推进定步 5.0f；⑩ 消费即清）。
    pub wf_38c_req: u32,
    /// `[wf+0x390]` AsyncIdle 累计钟（帧头 `+= dt23c` @0x6f3684d8；slot10 节流读者；
    /// 拾取内层清零站 0x6f36ed71）。
    pub wf_390_async_clock: f32,
    /// ⑧ 定步臂累计触发次数（审计计数）。
    pub fixed_step_arms: u32,
    /// ⑱ 复位三连累计次数（审计计数）。
    pub reset_triples: u32,
    /// 帧内 journal（每次走查整体替换）。
    journal: Vec<FrameHostGateEvent>,
}

impl Default for FrameHostGateState {
    fn default() -> Self {
        Self::assembled()
    }
}

impl FrameHostGateState {
    /// wf 装配体 `FUN_6f35efb0` 初态（0x6f35f33f..0x6f35f369）：+0x380=0／+0x388=1／
    /// +0x38c=0／+0x390=0。
    pub const fn assembled() -> Self {
        Self {
            wf_380_acc: 0.0,
            wf_388_flag: 1,
            wf_38c_req: 0,
            wf_390_async_clock: 0.0,
            fixed_step_arms: 0,
            reset_triples: 0,
            journal: Vec::new(),
        }
    }

    /// 本帧走查起点（journal 整体替换）。
    pub fn begin_frame(&mut self) {
        self.journal.clear();
    }

    /// 帧头 `[+0x390] += dt23c`（0x6f3684ba 读→0x6f3684c5 addss→0x6f3684d8 写；主支门
    /// 前＝每次槽 11 派发必走）。返回累加后读数。
    pub fn head_advance_clock_390(&mut self, dt23c: f32) -> f32 {
        self.wf_390_async_clock += dt23c;
        self.journal.push(FrameHostGateEvent::Clock390Advanced {
            dt23c,
            after: self.wf_390_async_clock,
        });
        self.wf_390_async_clock
    }

    /// 帧头 `[+0x380] += dt23c`（0x6f368548 读→0x6f368552/57 dt23c 重载 addss→
    /// 0x6f36855f 写；施加体调用 0x6f368577 之前）。返回累加后读数。
    pub fn head_advance_acc_380(&mut self, dt23c: f32) -> f32 {
        self.wf_380_acc += dt23c;
        self.journal.push(FrameHostGateEvent::Acc380Advanced {
            dt23c,
            after: self.wf_380_acc,
        });
        self.wf_380_acc
    }

    /// ⑥ 置旗臂（0x6f3687cb 读→0x6f3687d3 `comiss [0x6f95fe7c]`→0x6f3687da jbe→
    /// 0x6f3687dc `[+0x388]=1`）：`[+0x380]` **严格 >** 3.0f 才置（≤3.0／NaN 走 jbe
    /// 不置）；已置不覆盖（同值直写）。返回本站是否置旗。
    pub fn flag_arm(&mut self) -> bool {
        let set = self.wf_380_acc > crate::tick_consumers::THREE_SEC_THRESHOLD;
        self.journal.push(FrameHostGateEvent::FlagArm {
            acc_380: self.wf_380_acc,
            set,
        });
        if set {
            self.wf_388_flag = 1;
        }
        set
    }

    /// ⑧ 定步臂门读（0x6f3687f8 `cmp dword [+0x38c],0`）：`[+0x38c]≠0`＝门开——引擎
    /// 门开走 `FUN_6f770670(&A,&B,5.0f)` 环境总推进定步（推进体由 drive.rs 车道内调；
    /// 本站只落门读＋journal＋计数）。请求**不在本站清**（清零站在 ⑩）。
    pub fn fixed_step_arm(&mut self) -> bool {
        let open = self.wf_38c_req != 0;
        if open {
            self.fixed_step_arms += 1;
            self.journal.push(FrameHostGateEvent::FixedStepArm);
        }
        open
    }

    /// ⑩ `FUN_6f368e90` 体内两臂门（三队迭代头之前）：旗读门 0x6f368eeb（体内
    /// +0x388 零写站＝旗不清）＋请求消费门 0x6f369044→清零站 0x6f369123
    /// （`[+0x38c]=0`，请求消费即清）。返回 `(旗读门开, 请求已消费)`。
    pub fn batch_sync_arms(&mut self) -> (bool, bool) {
        let flag_arm = self.wf_388_flag != 0;
        let request_consumed = self.wf_38c_req != 0;
        if request_consumed {
            self.wf_38c_req = 0;
        }
        self.journal.push(FrameHostGateEvent::BatchSyncArms {
            flag_arm,
            request_consumed,
        });
        (flag_arm, request_consumed)
    }

    /// ⑱ 复位三连（0x6f368927 `cmp [+0x388],0`→je 跳过；门开＝0x6f368930 `[+0x388]=0`
    /// →0x6f36893a `[+0x380]=0`→0x6f368944 `[+0x384]=0`）。`idle_ui`＝deposit 侧累计
    /// 钟 `[wf+0x384]` 句柄（正身 `IdleUi::period_accum_384` 零改动，此处补清零）。
    /// 返回是否执行复位。
    pub fn reset_triple_if_flagged(&mut self, idle_ui: &mut crate::tick_consumers::IdleUi) -> bool {
        if self.wf_388_flag == 0 {
            return false;
        }
        self.journal.push(FrameHostGateEvent::ResetTriple {
            acc_380_before: self.wf_380_acc,
            accum_384_before: idle_ui.period_accum_384,
        });
        self.wf_388_flag = 0;
        self.wf_380_acc = 0.0;
        idle_ui.period_accum_384 = 0.0;
        self.reset_triples += 1;
        true
    }

    /// `+0x38c` 置位体 `FUN_6f346440`（384 B）：软浮和链结果 `soft_sum` 对全局阈
    /// `[0x6fbb8288]`（运行期值未证＝显式输入 `threshold`）作 `comiss`（0x6f346592）→
    /// **jbe 不置**（≤阈／NaN）→过门 `FUN_6f34f3a0(0,0)`→wf 装载→`[+0x38c]=1`
    /// （0x6f3465b0）。和与阈的来源体（软浮和链六 callee／六 caller 容器）沿留。
    /// 返回是否置请求。
    pub fn set_request_38c(&mut self, soft_sum: f32, threshold: f32) -> bool {
        if soft_sum > threshold {
            self.wf_38c_req = 1;
            true
        } else {
            false
        }
    }

    /// `+0x388` 事件臂置位体 `FUN_6f359470`（46 B：`FUN_6f34f3a0(1,0)` 创建→
    /// `FUN_6f3938c0(ecx=[CGameUI+0x3c0])`→wf 装载→`[+0x388]=1` @0x6f359492）；E8
    /// caller 恰 1＝0x6f266dfa∈事件体 `FUN_6f266d70`（CEvent vt 0x6f952160→投递→
    /// 尾调）。创建/装载/事件上游体级沿留＝只落旗写。
    pub fn event_arm_set_flag_388(&mut self) {
        self.wf_388_flag = 1;
    }

    /// 拾取内层 `FUN_6f36ec40` `[+0x390]=0`（清零站 0x6f36ed71；slot10 wf 类分派
    /// 未接线＝写者面，无运行期调用方）。
    pub fn pick_inner_clear_clock_390(&mut self) {
        self.wf_390_async_clock = 0.0;
    }

    /// slot10 节流读者（0x6f36842c `[wf+0x390]` 读→0x6f368434 `comiss [0x6f98dffc]`
    /// ＝0.12f→0x6f36843b jb）：`[wf+0x1c4]≠0 ∨ [+0x390]≥0.12`。门谓词单源＝
    /// `game_input::worldframe::world_pickup_gate`（只引不复制）。
    pub fn slot10_throttle_open(&self, wf_f1c4: u32) -> bool {
        crate::game_input::worldframe::world_pickup_gate(
            &crate::game_input::worldframe::WorldFrameInputState {
                f1c4: wf_f1c4,
                throttle_acc: self.wf_390_async_clock,
                ..Default::default()
            },
        )
    }

    /// 帧内 journal（每次走查整体替换；cgameui_present 门关帧不走查＝留存上次）。
    pub fn journal(&self) -> &[FrameHostGateEvent] {
        &self.journal
    }
}

impl WorldEntryChain {
    /// 帧宿主门域显式输入面（四槽读写／置位方两体／拾取内层清零）。
    pub fn frame_host_gate(&mut self) -> &mut FrameHostGateState {
        &mut self.frame_walk.gate
    }

    /// 最近一次走查的门域 journal 投影。
    pub fn frame_host_gate_journal(&self) -> &[FrameHostGateEvent] {
        self.frame_walk.gate.journal()
    }
}
