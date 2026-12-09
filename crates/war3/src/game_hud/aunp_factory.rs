//! `'AUnP'`（CAbilityUpgradeInProgress）记录创建链五站（E-0333 增补
//! （HUD-EV7）落码契约 G2 消费；HUD-W8 纯消费写码窗，2026-12-08；零 REA
//! job、零 War3.exe 启动/attach、零运行期探针）。
//!
//! 档位＝**站钉转录档**（static 摘要 §4 全站；运行期 create 派发＝生成器
//! 虚调面——R172 沿留〔BLIGHT-EV3 ⑧ 同形〕已由 EV9（I4）定谳闭合＝
//! [`AGILE_TABLE_GLOBAL_VA`] 段：零独立直调站，运行期经通用派发体按 tag
//! 查 Agile 哈希表后走生成器 `vt[0]`；派发触发时序＝显式输入不建模）。
//! 验收＝`tests/battle_hud_e0333h.rs`（e0333h 摘要 §4 逐站解析钉＋create
//! 记录初值面位型向量＋e0333j 摘要 §2 派发面钉）。
//!
//! 与施加臂的供给对位＝`world_runtime::misc_ui_flow::tech_upgrade`（F4 消
//! 费：施加臂 [`tech_upgrade::APPLY_ARM_VA`] 经 `call [edx+0x1c]` 读记录
//! tag——本链建出的记录即其输入；本模块只 import 锚不改该文件）。
//!
//! - **站①CRT 初始化**＝[`CRT_INIT_BODY_VA`]（9 条、零 E8；.rdata 初始化
//!   表站 [`CRT_INIT_TABLE_SITE`]）：pool ctor [`POOL_CTOR_VA`](0xb4,0x10)
//!   →生成器实例槽 [`GENERATOR_INSTANCE_VA`]＋单例写 `[SINGLETON_SLOT_VA]`
//!   ＝生成器 vt [`GENERATOR_VT`]＋atexit [`CRT_ATEXIT_VA`]。
//! - **站②boot 注册**＝[`BOOT_SHELL_VA`]（6 条：push &单例→父 'AInP' 常量
//!   体→`mov edx,eax`→`mov ecx,'AUnP'`→AGILE 节点查询 [`TYPE_NODE_QUERY_VA`]
//!   own='AUnP'/parent='AInP'→ret）经 boot 带 [`BOOT_BAND_VA`]（137 条
//!   whole＝带体 116 条纯 call＋尾跳 [`BOOT_BAND_TAIL`]；int3 顺延）←
//!   [`BOOT_BAND_CALLERS`]→子带 [`BOOT_SUBBAND_VA`]→带站
//!   [`BOOT_SUBBAND_SITE`]（5 字节步距纯 call 带＝线性解码伪宿主坑形）。
//! - **站③工厂身份**＝vt [`GENERATOR_VT`] RTTI
//!   `InstanceGenerator<CAbilityUpgradeInProgress>`；三槽
//!   [`GENERATOR_SLOTS`]（create/destroy/recycle）皆体调单例槽 getter
//!   [`SINGLETON_GETTER_VA`]（`mov eax,0x6fbea8b4; ret`；调用方恰三槽自
//!   身）——槽内值＝`[0x6fbea8b4]` 槽地址，`+4`＝生成器实例（池成员）。
//! - **站④create**＝slot0 thunk（`push 0`→getter→`lea ecx,[eax+4]`→
//!   create 体 [`CREATE_BODY_VA`]，40 条）：池 [`CREATE_POOL_VA`]（tag −2、
//!   模板串 [`CREATE_TEMPLATE_VA`]）→基 ctor [`BASE_CTOR_VA`]（19 条：
//!   超基 [`BASE_SUPER_CTOR_VA`]＋CAbility vt [`BASE_VT`]＋FloatMini vt
//!   [`FLOAT_MINI_VT`]@+0x6c/+0x74/0x7c）→记录 vt 写（[`RECORD_VT`]）→
//!   `[+0x98/+0x9c]` 清零→FloatMini vt@+0xa0→`[0x6fbb81d4]` 0.0f→+0xa4
//!   →`[+0xa8]=0`（类型键覆盖域清零＝EV4 ④ 读域）→ret 4。
//! - **站⑤slot1/slot2**＝销毁（记录 vt slot1 调＋池回收
//!   [`POOL_RECYCLE_VA`] 9 条）；回收体（`push 1/−2/模板串`→池分配
//!   [`POOL_ALLOC_FILL_VA`] 0x7f 填充形）。
//! - **记录侧**＝vt [`RECORD_VT`] RTTI `.?AVCAbilityUpgradeInProgress@@`
//!   （96 槽）；slot7（`[vt+0x1c]`）＝[`RECORD_TAG_GETTER_VA`] tag getter
//!   （对合施加臂 `call [edx+0x1c]`＝[`tech_upgrade::RECORD_TAG_VT_SLOT`]）；
//!   记录 vt 写站全镜像恰 2＝create 体＋孪生置位体
//!   [`TWIN_SETTER_VA`]（13 条零 E8＝第二创建形候选）。

use crate::world_runtime::misc_ui_flow::tech_upgrade;

// ─────────────────────────
// 站①CRT 初始化（e0333h 摘要 §4 站钉）
// ─────────────────────────

/// CRT init 体（零 E8＝静态 init；挂 .rdata 初始化表）。
pub const CRT_INIT_BODY_VA: u32 = 0x6f01_0c00;
/// .rdata 初始化表站（CRT init 挂载点）。
pub const CRT_INIT_TABLE_SITE: u32 = 0x6f95_002c;
/// 池 ctor（`SMemPool` 形 (0xb4,0x10)）。
pub const POOL_CTOR_VA: u32 = 0x6f04_d0a0;
/// 池尺寸/对齐实参（站① `pool ctor 0xb4,0x10`）。
pub const POOL_CTOR_SIZE: u32 = 0xb4;
pub const POOL_CTOR_ALIGN: u32 = 0x10;
/// 生成器实例槽（pool ctor 接收者；`[单例槽+4]` 同址）。
pub const GENERATOR_INSTANCE_VA: u32 = 0x6fbe_a8b8;
/// 单例槽（`mov dword ptr [0x6fbea8b4], vt` 写站；getter 返回其地址）。
pub const SINGLETON_SLOT_VA: u32 = 0x6fbe_a8b4;
/// 生成器 vt（RTTI `InstanceGenerator<CAbilityUpgradeInProgress>`）。
pub const GENERATOR_VT: u32 = 0x6fa1_75e4;
/// CRT init atexit 站。
pub const CRT_ATEXIT_VA: u32 = 0x6f77_121f;

// ─────────────────────────
// 站②boot 注册
// ─────────────────────────

/// `'AUnP'` fourCC（0x41556e50；与 [`tech_upgrade::FOURCC_AUNP`] 同锚）。
pub const FOURCC_AUNP: u32 = tech_upgrade::FOURCC_AUNP;
/// boot 注册壳（6 条；=`tech_upgrade::TYPE_QUERY_SHELL_VA` 同体跨域锚）。
pub const BOOT_SHELL_VA: u32 = tech_upgrade::TYPE_QUERY_SHELL_VA;
/// AGILE 类型节点查询（E-0239 在档；ecx=own、edx=父）。
pub const TYPE_NODE_QUERY_VA: u32 = tech_upgrade::TYPE_NODE_QUERY_VA;
/// boot 带（137 条 whole＝带体 116 条纯 call＋尾跳；int3 顺延）。
pub const BOOT_BAND_VA: u32 = 0x6f1c_9460;
/// boot 带体纯 call 条数／whole 条数。
pub const BOOT_BAND_CALL_COUNT: usize = 116;
pub const BOOT_BAND_WHOLE_COUNT: usize = 137;
/// boot 带尾跳目标。
pub const BOOT_BAND_TAIL: u32 = 0x6f26_05c0;
/// boot 带调用方（世界启动带）。
pub const BOOT_BAND_CALLERS: [u32; 2] = [0x6f1c_1cb0, 0x6f1c_e5d0];
/// boot 子带（线性解码伪宿主坑形＝5 字节步距纯 call 带）。
pub const BOOT_SUBBAND_VA: u32 = 0x6f46_92b0;
/// 子带内注册站。
pub const BOOT_SUBBAND_SITE: u32 = 0x6f46_9571;

// ─────────────────────────
// 站③工厂身份
// ─────────────────────────

/// 单例槽地址 getter（`mov eax,0x6fbea8b4; ret`；调用方恰三槽自身）。
pub const SINGLETON_GETTER_VA: u32 = 0x6f57_c8a0;
/// 工厂三槽＝{create, destroy, recycle}。
pub const GENERATOR_SLOTS: [(usize, u32, &str); 3] = [
    (0, 0x6f57_5180, "create"),
    (1, 0x6f56_c590, "destroy"),
    (2, 0x6f56_7770, "recycle"),
];
/// create 槽体唯一调用方注记站（slot0 体 0x6f57518a）。
pub const CREATE_BODY_CALL_SITE: u32 = 0x6f57_518a;

// ─────────────────────────
// 站④create 体
// ─────────────────────────

/// create 体（40 条钉；ecx=生成器实例+4）。
pub const CREATE_BODY_VA: u32 = 0x6f57_8ad0;
/// create 池（tag −2；模板串承载）。
pub const CREATE_POOL_VA: u32 = 0x6f04_d150;
/// create 池 tag。
pub const CREATE_POOL_TAG: i32 = -2;
/// RTTI 模板串（`.?AVCAbilityUpgradeInProgress@@`）。
pub const CREATE_TEMPLATE_VA: u32 = 0x6fba_1354;
/// CAbility 基 ctor（19 条）。
pub const BASE_CTOR_VA: u32 = 0x6f3c_b090;
/// 基 ctor 超基调用目标。
pub const BASE_SUPER_CTOR_VA: u32 = 0x6f3c_ac90;
/// CAbility 基 vt。
pub const BASE_VT: u32 = 0x6f99_c908;
/// FloatMini vt（TIMER-EV2 同族；基 ctor @+0x6c/+0x74/0x7c、create 体 @+0xa0）。
pub const FLOAT_MINI_VT: u32 = 0x6f96_fd80;
/// FloatMini 基 ctor 三槽偏移（+0x6c/+0x74/0x7c）。
pub const BASE_FLOAT_MINI_OFFS: [usize; 3] = [0x6c, 0x74, 0x7c];
/// create 体 FloatMini 槽偏移（+0xa0）。
pub const RECORD_FLOAT_MINI_OFF: usize = 0xa0;
/// 0.0f BSS 单元（E-0333 H16 在档；create 体读入 +0xa4）。
pub const ZERO_CELL_VA: u32 = 0x6fbb_81d4;
/// create 体清零槽 `[+0x98/+0x9c]`／类型键覆盖域 `[+0xa8]`。
pub const RECORD_CLEAR_OFFS: [usize; 2] = [0x98, 0x9c];
pub const RECORD_TYPEKEY_OFF: usize = 0xa8;

/// create 记录初值面（位型；`[esi+..]` 写站转录）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CreateRecordFace {
    /// `+0` 记录 vt。
    pub record_vt: u32,
    /// `+0xa0` FloatMini vt。
    pub float_mini_vt: u32,
    /// `+0xa4` ＝ BSS 单元像内值（0.0f；运行期值＝显式输入）。
    pub a4_cell: f32,
    /// `+0xa8` 类型键覆盖域清零。
    pub a8: u32,
}

/// create 体写站转录（记录初值面；`+0x98/+0x9c` 清零不入位型面）。
pub const CREATE_RECORD_FACE: CreateRecordFace = CreateRecordFace {
    record_vt: RECORD_VT,
    float_mini_vt: FLOAT_MINI_VT,
    a4_cell: 0.0,
    a8: 0,
};

// ─────────────────────────
// 站⑤slot1/slot2 与记录侧
// ─────────────────────────

/// 池回收体（9 条；slot1 销毁支尾段）。
pub const POOL_RECYCLE_VA: u32 = 0x6f04_d1f0;
/// 池分配体（0x7f 填充形；slot2 回收支）。
pub const POOL_ALLOC_FILL_VA: u32 = 0x6f04_d0f0;
/// 回收体三实参（`push 1/−2/模板串`）。
pub const RECYCLE_ARGS: [u32; 3] = [1, (-2i32) as u32, CREATE_TEMPLATE_VA];
/// 记录 vt（RTTI `.?AVCAbilityUpgradeInProgress@@`；96 槽）。
pub const RECORD_VT: u32 = 0x6fa1_75f4;
/// 记录 vt 槽数。
pub const RECORD_VT_SLOTS: usize = 96;
/// 记录 tag getter（slot7＝`[vt+0x1c]`；对合施加臂 call [edx+0x1c]）。
pub const RECORD_TAG_GETTER_VA: u32 = 0x6f57_e900;
/// 记录 tag 虚槽（与 [`tech_upgrade::RECORD_TAG_VT_SLOT`] 同锚）。
pub const RECORD_TAG_VT_SLOT: usize = tech_upgrade::RECORD_TAG_VT_SLOT;
/// 孪生置位体（13 条零 E8＝第二创建形候选；记录 vt 写站恰 2 之二）。
pub const TWIN_SETTER_VA: u32 = 0x6f55_6240;
/// 记录 vt 写站全镜像恰 2。
pub const RECORD_VT_WRITE_SITES: [u32; 2] = [TWIN_SETTER_VA, CREATE_BODY_VA];

// ─────────────────────────
// 产品面：创建链决策模型
// ─────────────────────────

/// 创建链站序模型（站①→⑤；运行期 create 派发＝生成器虚调面——EV9
/// （I4）定谳承载＝[`AGILE_DISPATCH_BODY_VA`] 按 tag 查
/// [`AGILE_TABLE_GLOBAL_VA`] →节点 [`AGILE_NODE_DOMAIN_OFF`] →生成器
/// `vt[0]` 分派 create，零独立直调站）。
///
/// `create_requested`＝运行期虚调面注入（显式输入）；`true` ⇒ 走 create
/// 体站序产出记录初值面；`false` ⇒ 零记录（引擎面＝slot0 未派发）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CreateChainOutcome {
    /// 未派发（生成器虚调未走 slot0；派发通道＝上注 Agile 虚调面）。
    NotDispatched,
    /// create 体站序走完：池分配→基 ctor→记录 vt→FloatMini→0.0f→清 0xa8。
    Created(CreateRecordFace),
}

/// create 链（站④转录；`singleton_live`＝站① CRT init 已走＝单例在槽）。
pub fn create_chain(singleton_live: bool, create_requested: bool) -> CreateChainOutcome {
    if !(singleton_live && create_requested) {
        return CreateChainOutcome::NotDispatched;
    }
    CreateChainOutcome::Created(CREATE_RECORD_FACE)
}

// ─────────────────────────
// I4 'AUnP' 运行期 create 派发＝生成器虚调面（HUD-EV9 ①定谳承载；
// e0333j 摘要 §2 站钉；交叉 E-0278 BLIGHT-EV3 ⑧ 同形）
// ─────────────────────────

/// 工厂 slot0（create）独立直调站数＝零（EV9 定谳：slot0 零独立 E8——
/// create 只经虚调面进入）。
pub const CREATE_DIRECT_CALL_SITES: usize = 0;
/// Agile 哈希表根全局（`FUN_6f0308c0` 注册写入；`FUN_6f02f040` 派发读）。
pub const AGILE_TABLE_GLOBAL_VA: u32 = 0x6fbb_82bc;
/// 通用派发体（按 tag 查表）与表读站（S2.3）。
pub const AGILE_DISPATCH_BODY_VA: u32 = 0x6f02_f040;
pub const AGILE_DISPATCH_READ_SITE: u32 = 0x6f02_f04e;
/// 节点域对象槽 `[node+0x70]`（＝生成器实例所在域；E-0239 节点形
/// `{+0x70=域对象, +0x78=父tag}`）。
pub const AGILE_NODE_DOMAIN_OFF: usize = 0x70;
/// 分派虚槽＝生成器 `vt[0]`（create thunk；[`GENERATOR_SLOTS`] 0 号槽）。
pub const AGILE_CREATE_VT_SLOT: usize = 0;

/// 销毁/回收链模型（slot1/slot2 站序；`record_live`＝记录在）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DestroyChainOutcome {
    /// 无记录（slot1 不调）。
    NoRecord,
    /// slot1：记录 vt slot1 调→池回收。
    Destroyed,
    /// slot2：`push 1/−2/模板串`→池分配 0x7f 填充形。
    Recycled,
}

pub fn destroy_chain(record_live: bool, slot: u8) -> DestroyChainOutcome {
    match (record_live, slot) {
        (false, _) => DestroyChainOutcome::NoRecord,
        (_, 1) => DestroyChainOutcome::Destroyed,
        (_, 2) => DestroyChainOutcome::Recycled,
        _ => DestroyChainOutcome::NoRecord,
    }
}
