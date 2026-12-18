//! 命令卡帧侧消费发射链（E-0333 增补 CMD-BAR-EV8〔R470 消费侧四体转录批〕
//! ＋ CMD-BAR-EV9〔R513 施加/预备核两体首录〕消费；tr-battle 可写刀④；
//! DOTA-CMDBAR-W 接续刀 2026-12-18；纯消费零 REA job 零 War3.exe 启动/attach
//! 零运行期探针 零视觉判读）。
//!
//! 链面（EV9 终形「信封单推双消费链」）：消费四体（本件承载两发射臂＋包装
//! 体；FUN_6f570190/FUN_6f4af640 两体 e0264 增补十四/十六既档不转录）→
//! 施加壳③ [`SHELL3_VA`] →〔B 臂经槽选择器 [`SELECTOR_VA`]〕→ 发射核
//! [`EMIT_CORE_VA`]（e0264 增补十五②既档 449B＝显式输入闭包，本件不转录）。
//!
//! 各体证据锚（EV8/EV9 逐站钉；摘要双跑同哈希）：
//! - **能力 Update 发射臂** [`ability_update_arm_a`]（`FUN_6f4a12b0`＝
//!   [0x6f4a12b0,0x6f4a13e5) 309B/115 条·thiscall ret 4·三通道全零＝vt-only
//!   表位 [`ARM_A_TABLE`]）：入闸→host 惰取→vt+0xb8 位置对→getter 对
//!   cmovne pairing 换选→`==2` 类型门→高度采样→占格掩码+读原语门→
//!   is_dirty 轮询→面积链→14 槽信封→壳③→双出口。
//! - **同族发射臂** [`ability_update_arm_b`]（`FUN_6f528cb0`＝
//!   [0x6f528cb0,0x6f528dc4) 276B/104 条·ret 4·E8 恰 1＝包装体＋全镜像
//!   13 表位 [`ARM_B_TABLES`]）：入闸(arg1,1)→vt+0x438 id 门→host 惰取→
//!   `[host+0x200]≤0` 门→同族取点/高度/占格链→[`GATE_B_PTR_A`]/[`GATE_B_PTR_B`]
//!   双静态参门→is_dirty 轮询→面积链（push −1 余量形）→槽选择器→壳③→
//!   同双出口。
//! - **Update 槽分派包装** [`dispatch_wrapper`]（`FUN_6f4a15f0`＝
//!   [0x6f4a15f0,0x6f4a1652) 98B/37 条·ret 4·vt-only [`WRAPPER_TABLE`]）：
//!   B 臂先行（其唯一 E8 caller）→返非零透传→返零走 vt+0xb8 取点→
//!   栈上 8B 点拷贝→点校验→败返 [`FAIL_POINT`]。
//! - **施加壳③** [`applier_shell3_forward`]（`FUN_6f41bd50`＝
//!   [0x6f41bd50,0x6f41bd9c) 76B/29 条·ret 0x38＝14 栈参·E8 恰 9 站全落
//!   能力域 [`SHELL3_CALLERS`]）：arg1 对象首 8 字节拷栈对→13 dword 原参
//!   重推→核转发（ecx/edx 调用方直穿）＝e0264 增补十五族谱第三壳。
//! - **槽选择器** [`slot_selector`]（`FUN_6f545390`＝[0x6f545390,0x6f5453b6)
//!   38B/15 条·bare ret 栈中立＝13 push 信封穿体透传·E8 恰 2 站
//!   [`SELECTOR_CALLERS`]）：`[this+0x30]` 惰取→`[eax+0x30]` vs `[esi+0x18c]`
//!   等＝返 `[esi+0x190]`／不等＝返 `[esi+0x18c]`。
//!
//! 本窗读法精化注记（机器读数为准·e0333 EV8 原文不回改，勘正位随消费
//! 注记登记）：
//! - **入闸直退返原值**：两臂入闸非零支分别 `jne 0x6f4a13de`/`jne 0x6f528dbc`
//!   跳过 `xor eax,eax`＝返**入闸原值**非 0（EV8「直退返 0」读法精化）。
//! - **B 臂信封 arg5=高度**：`0x6f528d2a mov [ebp+8],eax` 在高度采样后覆写
//!   栈参＝信封第 5 槽推高度（`0x6f528d9d push eax`），非「arg1 单位 id」。
//! - **B 臂尾槽=栈残迹**：B 臂 13 push 恰合推量、壳③ ret 0x38=14 栈参→
//!   第 14 槽=FUN_6f3f6920 callee-clean 区残留的 `&out` 旧值（垃圾区遗留
//!   读数·非语义推参——核对 arg14≠−1 不兜底＝无害；A 臂 14 推恰合无此形；
//!   esp 卫生两臂均由出口 `mov esp,ebp` 兜底，junk-slot pop 为簿记弃槽）。
//!
//! 显式输入边界（沿留不猜）：发射核 [`EMIT_CORE_VA`]（闭包）；getter 对
//! `FUN_6f4b9c90/6f4b9d00` 零在档（EV8 沿留·闭包）；类型谓词 `FUN_6f65b3c0`
//! （`==2` 门·闭包）；入闸 `FUN_6f3e0b60`＝EV11（R520）own-body 首录既档
//! （本件仍闭包承载·体级消费归其域窗）／`FUN_6f3e0e30`＝e0264 增补十七
//! ②(d) 既档（闭包）；
//! `FUN_6f02a380` 门（双静态参 [`GATE_B_PTR_A`]/[`GATE_B_PTR_B`]·启动带既档
//! 宿主·语义沿留·闭包）；读原语 `FUN_6f030e80`（E-0327 join·闭包）；
//! 占格掩码 `FUN_6f668700`（R42 C32 静态映射·闭包）；点校验 `FUN_6f631570`
//! （闭包）；高度采样 `FUN_6f634b40`＝e0264 增补十五⑦既档（值域闭包·
//! `world_runtime::spell::effect::terrain_sample` 单源可承载）；面积 getter
//! `FUN_6f3f6920`（E-0310 AbilityDataLevel Area·E-0250h 字段号族·闭包）；
//! 朝零截断 `FUN_6f052f30`＝`math::softfloat::soft_f32_to_i32` 单源复用；
//! is_dirty 轮询 `FUN_6f359ff0`＝[`cmdbar_assembly::PanelDirty`] 单源复用
//! （EV7 三原语·只读不清）。
//!
//! 第三簇扩展（EV13·R524 消费落码＝CMD-EMIT3-W 2026-12-18；tr-battle 可写
//! 刀⑤）：**能力发射编排体** [`ability_emit_orchestrate_3`]（`FUN_6f3df6e0`
//! ＝[0x6f3df6e0,0x6f3df789) 169B/64 条·thiscall ret 4·esi/edi 被保护＝
//! FUN_6f4a12b0/FUN_6f570190 同族形第三簇）：入闸→对① id getter→应用对→
//! host 惰取→取点/解析→尾构三分量→vt+0x458 尾段发射（id 写出通道）→
//! 0xdd 门→vt+0x42c 换 id；返回语义闭环＝共享拒尾 [`ORCH3_REJECT_TAIL`]
//! （0x6f3df781）一点三态（正常支 edi／拒支①入闸返值／拒支②应用对返值）。
//! ＋**CAbilityDefData\* 惰建/查取** [`ability_def_lookup`]（`FUN_6f68edf0`
//! ＝[0x6f68edf0,0x6f68ee20) 48B/21 条·bare ret eax＝键源哈希→查/建→
//! 未中建档＝上下文惰取数据供给·e0257 R32 三步链 own-body 坐实＋e0310
//! 业务义互证）。证据节＝`docs/evidence/e0333.md` 增补 CMD-BAR-EV13
//! （R524）＋摘要 `evidence/summaries/cmdbar-gate3-r524.txt`（107/107
//! 双跑同哈希）；读法精化注记（EV13 原文不回改）：0x6f3df709 对① 不配
//! jne＝**短跳 75 74→0x6f3df77f 返 edi 路径·非拒支**（返 0 非返拒码）；
//! 拒支①②共享尾＝epilogue 入口（eax 各自承载拒值直返）；0x6f3df768
//! 读回 arg1＝写出通道兑现（vt+0x458 未写时读回保持原 id）。

use crate::math::softfloat::soft_f32_to_i32;

// ─────────────────────────
// 锚与站址（字节钉——EV8/EV9）
// ─────────────────────────

/// 能力 Update 发射臂（EV8 309B/115 条·thiscall ret 4）。
pub const ARM_A_VA: u32 = 0x6f4a_12b0;
/// 同族 Update 发射臂（EV8 276B/104 条·thiscall ret 4）。
pub const ARM_B_VA: u32 = 0x6f528_cb0;
/// Update 槽分派包装（EV8 98B/37 条·ret 4）。
pub const WRAPPER_VA: u32 = 0x6f4a_15f0;
/// 施加壳③（EV9 76B/29 条·ret 0x38）。
pub const SHELL3_VA: u32 = 0x6f41_bd50;
/// 槽选择器（EV9 38B/15 条·bare ret 栈中立）。
pub const SELECTOR_VA: u32 = 0x6f545_390;
/// 发射核（e0264 增补十五②既档 449B/159 条·ret 0x38——显式输入闭包）。
pub const EMIT_CORE_VA: u32 = 0x6f3dc_4d0;
/// 转发壳①（e0264 增补十五①既档 89B/35 条·ret 0x30——族谱参照不转录）。
pub const SHELL1_VA: u32 = 0x6f3dc_6a0;
/// is_dirty 全局包装（EV7 复钉＝cmdbar_assembly 单源）。
pub const IS_DIRTY_WRAP_VA: u32 = crate::game_hud::cmdbar_assembly::IS_DIRTY_WRAP_VA;
/// A 臂入闸站（EV8 `FUN_6f3e0b60(arg1)`）。
pub const ARM_A_GATE_STATION: u32 = 0x6f4a_12bc;
/// B 臂入闸站（EV8 `FUN_6f3e0e30(arg1,1)`·push 序尾站 0x6f528cbd）。
pub const ARM_B_GATE_STATION: u32 = 0x6f528_cc0;
/// A 臂 is_dirty 轮询站（EV8＝EV7 S2 复钉）。
pub const ARM_A_DIRTY_STATION: u32 = 0x6f4a_1380;
/// B 臂 is_dirty 轮询站（EV8＝EV7 S2 复钉）。
pub const ARM_B_DIRTY_STATION: u32 = 0x6f528_d6a;
/// A 臂施加站（EV8/EV9 复钉＝壳③ E8 caller #6）。
pub const ARM_A_APPLY_STATION: u32 = 0x6f4a_13c3;
/// B 臂施加站（EV8/EV9 复钉＝壳③ E8 caller #7）。
pub const ARM_B_APPLY_STATION: u32 = 0x6f528_db0;
/// 包装体先行站（EV8＝B 臂唯一 E8 caller）。
pub const WRAPPER_FIRST_STATION: u32 = 0x6f4a_15fc;
/// B 臂选择器站（EV9＝选择器 E8 caller #1）。
pub const ARM_B_SELECTOR_STATION: u32 = 0x6f528_da7;
/// host 位置对 vt 槽（EV8 vt+0xb8·coccup 单源同钉）。
pub const VT_HOST_POS_SLOT: u32 = 0xb8;
/// B 臂 id 门 vt 槽（EV8 vt+0x438·slot 0x110）。
pub const VT_ID_SLOT: u32 = 0x438;
/// B 臂 host 容量门槽（EV8 `[host+0x200]≤0` 门·jg 拒）。
pub const HOST_OCCUPY_OFF: u32 = 0x200;
/// 面积字段号槽（EV8 `[this+0x50]`＝e0264「能力数据主字段号」）。
pub const AREA_FIELD_OFF: u32 = 0x50;
/// 选择器当前槽（EV9 `[esi+0x18c]`）。
pub const SEL_CUR_OFF: u32 = 0x18c;
/// 选择器相等支槽（EV9 `[esi+0x190]`）。
pub const SEL_PREV_OFF: u32 = 0x190;
/// B 臂门双静态参（EV8 站 0x6f528d49/0x6f528d4e·语义沿留）。
pub const GATE_B_PTR_A: u32 = 0x6f95_1b14;
pub const GATE_B_PTR_B: u32 = 0x6f9e_ed78;
/// A 臂信封尾槽字面（EV8「push 4＝FUN_6f3f6920 第四参」＝非 clean 余量）。
pub const ARM_A_TAIL_LITERAL: u32 = 4;
/// B 臂面积链余量字面（EV8「push −1＝第四参」对偶＝arg13 槽）。
pub const ARM_B_AREA_EXTRA: u32 = (-1i32) as u32;
/// A 臂 vt-only 表位（EV8 .rdata dword 恰 1）。
pub const ARM_A_TABLE: u32 = 0x6f9c_f868;
/// 包装体 vt-only 表位（EV8 .rdata dword 恰 1）。
pub const WRAPPER_TABLE: u32 = 0x6f9c_8780;
/// B 臂全镜像 13 表位（EV8 机器读数钉·逐槽邻域/vt 基＝vt 域窗沿留）。
pub const ARM_B_TABLES: [u32; 13] = [
    0x6f9a_e494,
    0x6f9b_3640,
    0x6f9c_1048,
    0x6f9c_8330,
    0x6f9d_1224,
    0x6f9d_1674,
    0x6f9d_1ac4,
    0x6f9f_b1f8,
    0x6fa0_7004,
    0x6fa2_6544,
    0x6fa2_6994,
    0x6fa4_2568,
    0x6fa4_8aa8,
];
/// 壳③ E8 恰 9 站全落能力域（EV9 机器读数钉）。
pub const SHELL3_CALLERS: [u32; 9] = [
    0x6f3e_7e92,
    0x6f3e_d710,
    0x6f3e_d7e1,
    0x6f3e_d8cd,
    0x6f40_c79e,
    0x6f4a_13c3,
    0x6f528_db0,
    0x6f54_c50a,
    0x6f61_313d,
];
/// 选择器 E8 恰 2 站（EV9 机器读数钉）。
pub const SELECTOR_CALLERS: [u32; 2] = [0x6f528_da7, 0x6f54_b58e];
/// 施加返零失败码（e0264 增补十六⑧(b)＝发射核返 0 双义 no-op/拒收·业务义沿留）。
pub const FAIL_APPLY_ZERO: u32 = 0x4c;
/// 包装体点校验败失败码（EV8 新见·join 0x41/0x4c/0xdd 族域）。
pub const FAIL_POINT: u32 = 0xcf;
/// 信封栈参槽数（壳③/核 ret 0x38＝14 栈参）。
pub const ENVELOPE_SLOTS: usize = 14;
/// 类型谓词 `==2` 门值（EV8 三站 pairing）。
pub const PRED_TYPE_GATE: i32 = 2;

// ─────────────────────────
// 第三簇锚与站址（字节钉——EV13·R524）
// ─────────────────────────

/// 第三簇能力发射编排体（EV13③ 169B/64 条·thiscall ret 4）。
pub const ORCH3_VA: u32 = 0x6f3d_f6e0;
/// CAbilityDefData\* 惰建/查取体（EV13① 48B/21 条·bare ret eax）。
pub const ABILITY_DEF_LOOKUP_VA: u32 = 0x6f68_edf0;
/// 编排体入闸站（EV12/EV13 `FUN_6f3e0b60(this,arg1)`＝A 臂入闸同目标体）。
pub const ORCH3_GATE_STATION: u32 = 0x6f3d_f6ed;
/// 入闸体（EV11 own-body 首录·A 臂 [`ARM_A_GATE_STATION`] 同目标）。
pub const GATE_IN_VA: u32 = 0x6f3e_0b60;
/// 对① id getter 站（`call [vt+0x308]`·thiscall esi 零参）。
pub const ORCH3_PAIR1_STATION: u32 = 0x6f3d_f700;
/// 应用对站（`call [vt+0x3dc]`·双 edi=0 参）。
pub const ORCH3_APPLY_STATION: u32 = 0x6f3d_f711;
/// host 取点站（`call [host vt+0xb8]`＝[`VT_HOST_POS_SLOT`] 同槽·A 臂同形）。
pub const ORCH3_POINT_STATION: u32 = 0x6f3d_f731;
/// 点解析体（`FUN_6f03b720`·R470 族单源·取点返值作 this）。
pub const PARSE_POINT_VA: u32 = 0x6f03_b720;
/// host 兜底体（`FUN_6f038ae0`·A 臂同形惰取·E-0264 增补八 join）。
pub const HOST_FALLBACK_VA: u32 = 0x6f03_8ae0;
/// 尾段发射站（`call [vt+0x458]`·EV13 新钉槽·id 写出通道）。
pub const ORCH3_EMIT_STATION: u32 = 0x6f3d_f762;
/// 0xdd 换 id 站（`call [vt+0x42c]`·EV13 新钉槽）。
pub const ORCH3_SWAP_STATION: u32 = 0x6f3d_f777;
/// 共享拒尾入口（pop edi/esi·mov esp,ebp/pop ebp→ret 4＝拒支①②与正常支
/// 共用 epilogue）。
pub const ORCH3_REJECT_TAIL: u32 = 0x6f3d_f781;
/// 对① id 槽号（vt+0x308·EV11 四对槽族）。
pub const ORCH3_VT_PAIR1_SLOT: u32 = 0x308;
/// 应用对槽号（vt+0x3dc）。
pub const ORCH3_VT_APPLY_SLOT: u32 = 0x3dc;
/// 尾段发射槽号（vt+0x458·EV13 新钉）。
pub const ORCH3_VT_EMIT_SLOT: u32 = 0x458;
/// 换 id 槽号（vt+0x42c·EV13 新钉）。
pub const ORCH3_VT_SWAP_SLOT: u32 = 0x42c;
/// host 槽偏移（`[esi+0x30]`·A 臂同形惰取）。
pub const ORCH3_HOST_OFF: u32 = 0x30;
/// 0xdd 校验拒码（站 0x6f3df76b cmp·e0264 十七 join）。
pub const ORCH3_SWAP_GATE: u32 = 0xdd;
/// 编排体 caller 谱恰 2 站（EV13③ 机器钉·宿主＝前置邻体域窗沿留）。
pub const ORCH3_CALLERS: [u32; 2] = [0x6f4a_0f4f, 0x6f4a_117f];
/// 哈希体站（`FUN_6f17a710`·22 处既档 join）。
pub const DEF_LOOKUP_HASH_STATION: u32 = 0x6f68_ee00;
/// 查/建站（`FUN_6f696560`·e0257 R32 join）。
pub const DEF_LOOKUP_FIND_STATION: u32 = 0x6f68_ee0b;
/// 建档站（`FUN_6f689d70`·e0257 join）。
pub const DEF_LOOKUP_BUILD_STATION: u32 = 0x6f68_ee16;
/// 惰建容器指针槽（`0x6fbecd28`·.data 虚拟尾＝装载期零＝运行期惰建）。
pub const DEF_CONTAINER_SLOT: u32 = 0x6fbe_cd28;
/// 三步链 callee（e0257 R32 摘要义·own-body EV13 坐实）。
pub const DEF_HASH_FN: u32 = 0x6f17_a710;
/// 查/建体（`FUN_6f696560`·零 own-body〔EV13 沿留①〕）。
pub const DEF_FIND_BUILD_FN: u32 = 0x6f69_6560;
/// 建档体（`FUN_6f689d70`·零 own-body〔EV13 沿留①〕）。
pub const DEF_CREATE_FN: u32 = 0x6f68_9d70;

// ─────────────────────────
// 臂出口与信封
// ─────────────────────────

/// 臂出口（EV8 双出口＋入闸直退精化）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArmExit {
    /// 门链拒（`xor eax,eax` 路径·返 0）。
    Rejected,
    /// 施加返零→[`FAIL_APPLY_ZERO`]（e0264⑧(b) no-op/拒收双义）。
    AppliedZero,
    /// 施加返非零→返 0（接受）。
    AppliedAccepted,
    /// 入闸非零直退＝返**入闸原值**（本窗精化：跳过 `xor eax,eax`）。
    GatePassthrough(u32),
}

/// 臂产物（出口＋发射信封＋壳③ edx 直穿值；拒/直退支无信封）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArmOutcome {
    pub exit: ArmExit,
    /// 14 槽信封（arg1..arg14＝push 序反演；仅施加支产出）。
    pub envelope: Option<[u32; ENVELOPE_SLOTS]>,
    /// 壳③ edx 直穿值（A=candidate／B=选择器槽值）。
    pub edx: u32,
}

/// 发射核闭包（[`EMIT_CORE_VA`] e0264 增补十五②既档·显式输入）：`host`＝ecx
/// 单位、`edx`＝直穿值、`pair`＝壳③栈对拷贝、`args`＝原参 arg2..arg14；
/// 返 0＝拒/安静、非零＝接受。
pub struct EmitCore<'f> {
    pub call: &'f dyn Fn(u32, u32, &[u32; 2], &[u32; 13]) -> u32,
}

// ─────────────────────────
// A 臂（FUN_6f4a12b0 逐站转录）
// ─────────────────────────

/// A 臂显式输入（getter/谓词/门/采样/面积/脏读全部闭包——沿留面不建模内业）。
pub struct ArmAInputs<'a> {
    /// 栈参 `[ebp+8]` 候选。
    pub candidate: u32,
    /// `[this+0x30]`（零→`FUN_6f038ae0` 兜底）。
    pub slot_host: u32,
    /// host 兜底取值（`FUN_6f038ae0(this)`·闭包结果）。
    pub host_fallback: u32,
    /// 入闸 `FUN_6f3e0b60(candidate)` 返回值（闭包）。
    pub gate_in: u32,
    /// vt+0xb8 位置对出参（`FUN_6f03b720` 填充后·coccup 单源同形）。
    pub host_pos: (f32, f32),
    /// getter① `FUN_6f4b9c90(this)` 返回值（零在档·闭包）。
    pub getter1: u32,
    /// getter② `FUN_6f4b9d00(this)` 返回值（零在档·闭包）。
    pub getter2: u32,
    /// 类型谓词 `FUN_6f65b3c0`（`==2` 门·闭包）。
    pub pred_of: &'a dyn Fn(u32) -> i32,
    /// `[host+0x30]` 类型读数（pairing 第三站输入·闭包）。
    pub host_type: i32,
    /// 高度采样 `FUN_6f634b40(&x,&y)` 返回（e0264⑦ 既档·闭包）。
    pub terrain_height: f32,
    /// 占格掩码+读原语门联合结果（`FUN_6f668700(1,0)`→`FUN_6f030e80` 返非零）。
    pub read_gate_ok: bool,
    /// is_dirty 轮询 `FUN_6f359ff0()` 返回值（0＝脏→信封 `!dirty=1`）。
    pub dirty: u32,
    /// 面积 getter `FUN_6f3f6920(this,&out,[this+0x50],4)` 出参解引（闭包）。
    pub area: f32,
}

/// cmovne pairing 换选核（EV8 三站：`pred(esi)`→`a=(p≠2)?getter2:0`；
/// `pred(edi)`→`cand=(p≠2)?getter1:a`；门＝`pred([host+0x30])==2` ∧
/// `cand≠0`）。返 None＝门拒（[`ArmExit::Rejected`]）。
pub fn select_candidate_pairing(
    pred_of: &dyn Fn(u32) -> i32,
    getter1: u32,
    getter2: u32,
    host_type: i32,
) -> Option<u32> {
    let a = if pred_of(getter2) != PRED_TYPE_GATE {
        getter2
    } else {
        0
    };
    let cand = if pred_of(getter1) != PRED_TYPE_GATE {
        getter1
    } else {
        a
    };
    if host_type != PRED_TYPE_GATE || cand == 0 {
        return None;
    }
    Some(cand)
}

/// A 臂逐站转录（EV8；站址见 [`ARM_A_GATE_STATION`]/[`ARM_A_DIRTY_STATION`]/
/// [`ARM_A_APPLY_STATION`]）。`pt_ptr`＝点对象指针 repr（&out 三连推同址）、
/// `pt_mem`＝该址 8B 内存（壳③ arg1 拷贝源）；`emit`＝发射核闭包。
pub fn ability_update_arm_a(
    i: &ArmAInputs,
    pt_ptr: u32,
    pt_mem: &[u32; 2],
    emit: &EmitCore,
) -> ArmOutcome {
    // ①入闸（站 0x6f4a12bc）：非零→直退返原值（精化·jne 0x6f4a13de）。
    if i.gate_in != 0 {
        return ArmOutcome {
            exit: ArmExit::GatePassthrough(i.gate_in),
            envelope: None,
            edx: 0,
        };
    }
    // ②host 惰取（站 0x6f4a12d5 fallback FUN_6f038ae0）。
    let _host = if i.slot_host != 0 {
        i.slot_host
    } else {
        i.host_fallback
    };
    // ③门链：pairing 换选＋`==2` 门＋cand≠0 门（0x6f4a1348/0x6f4a1350 拒）。
    let cand = match select_candidate_pairing(i.pred_of, i.getter1, i.getter2, i.host_type) {
        Some(c) => c,
        None => {
            return ArmOutcome {
                exit: ArmExit::Rejected,
                envelope: None,
                edx: 0,
            }
        }
    };
    // ④占格掩码+读原语门（0x6f4a137e 返零拒；高度采样并入 terrain_height 输入）。
    if !i.read_gate_ok {
        return ArmOutcome {
            exit: ArmExit::Rejected,
            envelope: None,
            edx: 0,
        };
    }
    // ⑤is_dirty 轮询（站 0x6f4a1380→FUN_6f359ff0）→sete al＝!dirty。
    let not_dirty = (i.dirty == 0) as u32;
    // ⑥面积链：FUN_6f3f6920→FUN_6f052f30 朝零截断（soft_f32_to_i32 单源）。
    let int_area = soft_f32_to_i32(i.area) as u32;
    // ⑦14 槽信封（push 序反演：arg1..3=&pt×3/arg4=0/arg5..6=h×2/arg7..8=0×2/
    //   arg9..10=1×2/arg11=!dirty/arg12=0/arg13=int/arg14=4 字面）＋壳③转发
    //   （站 0x6f4a13c3·edx=candidate 直穿）。
    let h = i.terrain_height.to_bits();
    let envelope = [
        pt_ptr,
        pt_ptr,
        pt_ptr,
        0,
        h,
        h,
        0,
        0,
        1,
        1,
        not_dirty,
        0,
        int_area,
        ARM_A_TAIL_LITERAL,
    ];
    let args2_14: [u32; 13] = envelope[1..].try_into().expect("arg2..arg14＝13 槽");
    let (pair, forwarded) = applier_shell3_forward(pt_mem, &args2_14);
    let r = (emit.call)(i.slot_host_or_fallback(), cand, &pair, &forwarded);
    let exit = if r == 0 {
        ArmExit::AppliedZero
    } else {
        ArmExit::AppliedAccepted
    };
    ArmOutcome {
        exit,
        envelope: Some(envelope),
        edx: cand,
    }
}

impl ArmAInputs<'_> {
    fn slot_host_or_fallback(&self) -> u32 {
        if self.slot_host != 0 {
            self.slot_host
        } else {
            self.host_fallback
        }
    }
}

// ─────────────────────────
// B 臂（FUN_6f528cb0 逐站转录）
// ─────────────────────────

/// B 臂显式输入。
pub struct ArmBInputs {
    /// 栈参 `[ebp+8]`（入闸第二参 1 固定＝站 0x6f528cbd push 1）。
    pub candidate: u32,
    /// `[this+0x30]`（零→兜底）。
    pub slot_host: u32,
    pub host_fallback: u32,
    /// 入闸 `FUN_6f3e0e30(candidate,1)` 返回值（闭包）。
    pub gate_in: u32,
    /// vt+0x438 id 门返回值（闭包）。
    pub id_slot_value: u32,
    /// `[host+0x200]`（≤0 过·>0 拒）。
    pub host_occupy: i32,
    /// 高度采样返回（闭包；vt+0xb8 位置对链已并入）。
    pub terrain_height: f32,
    /// 占格掩码+读原语门联合结果。
    pub read_gate_ok: bool,
    /// `FUN_6f02a380` 门返回值（双静态参 [`GATE_B_PTR_A`]/[`GATE_B_PTR_B`]·
    /// 闭包；返零→0x4c 支）。
    pub gate_b_ok: bool,
    /// is_dirty 轮询返回值。
    pub dirty: u32,
    /// 面积 getter 出参解引（push −1 余量形·闭包）。
    pub area: f32,
    /// 选择器输入面（[`slot_selector`] 三域）。
    pub sel_slot_host: u32,
    pub sel_slot_fallback: u32,
    pub sel_host_type: u32,
    pub sel_cur: u32,
    pub sel_prev: u32,
    /// 尾槽栈残迹（&out 旧值·非语义推参——见模块头精化注记）。
    pub tail_residue: u32,
}

/// B 臂逐站转录（EV8；站址见 [`ARM_B_GATE_STATION`]/[`ARM_B_DIRTY_STATION`]/
/// [`ARM_B_APPLY_STATION`]/[`ARM_B_SELECTOR_STATION`]）。
pub fn ability_update_arm_b(
    i: &ArmBInputs,
    pt_ptr: u32,
    pt_mem: &[u32; 2],
    emit: &EmitCore,
) -> ArmOutcome {
    // ①入闸（站 0x6f528cc0）：非零→直退返原值（精化·jne 0x6f528dbc）。
    if i.gate_in != 0 {
        return ArmOutcome {
            exit: ArmExit::GatePassthrough(i.gate_in),
            envelope: None,
            edx: 0,
        };
    }
    // ②vt+0x438 id 门（站 0x6f528cd9 jne→返 0）。
    if i.candidate != i.id_slot_value {
        return ArmOutcome {
            exit: ArmExit::Rejected,
            envelope: None,
            edx: 0,
        };
    }
    // ③host 惰取（站 0x6f528ce8 fallback）。
    let host = if i.slot_host != 0 {
        i.slot_host
    } else {
        i.host_fallback
    };
    // ④[host+0x200]≤0 门（站 0x6f528cf6 jg→拒）。
    if i.host_occupy > 0 {
        return ArmOutcome {
            exit: ArmExit::Rejected,
            envelope: None,
            edx: 0,
        };
    }
    // ⑤占格掩码+读原语门（站 0x6f528d45 返零拒）。
    if !i.read_gate_ok {
        return ArmOutcome {
            exit: ArmExit::Rejected,
            envelope: None,
            edx: 0,
        };
    }
    // ⑥FUN_6f02a380 门（站 0x6f528d5a 返零→0x4c 支＝AppliedZero 形）。
    if !i.gate_b_ok {
        return ArmOutcome {
            exit: ArmExit::AppliedZero,
            envelope: None,
            edx: 0,
        };
    }
    // ⑦is_dirty 轮询（站 0x6f528d6a）→sete bl＝!dirty（双槽推）。
    let not_dirty = (i.dirty == 0) as u32;
    // ⑧面积链（push −1 余量形）→朝零截断。
    let int_area = soft_f32_to_i32(i.area) as u32;
    // ⑨槽选择器（站 0x6f528da7·bare ret）→edx 直穿。
    let slot = slot_selector(
        i.sel_slot_host,
        i.sel_slot_fallback,
        i.sel_host_type,
        i.sel_cur,
        i.sel_prev,
    );
    // ⑩13 push＋尾槽残迹（精化注记）＋壳③转发（站 0x6f528db0）：arg1..3=&pt×3/
    //   arg4=0/arg5=h/arg6..7=0×2/arg8..9=1×2/arg10..11=!dirty×2/arg12=int/
    //   arg13=−1/arg14=残迹。
    let h = i.terrain_height.to_bits();
    let envelope = [
        pt_ptr,
        pt_ptr,
        pt_ptr,
        0,
        h,
        0,
        0,
        1,
        1,
        not_dirty,
        not_dirty,
        int_area,
        ARM_B_AREA_EXTRA,
        i.tail_residue,
    ];
    let args2_14: [u32; 13] = envelope[1..].try_into().expect("arg2..arg14＝13 槽");
    let (pair, forwarded) = applier_shell3_forward(pt_mem, &args2_14);
    let r = (emit.call)(host, slot, &pair, &forwarded);
    let exit = if r == 0 {
        ArmExit::AppliedZero
    } else {
        ArmExit::AppliedAccepted
    };
    ArmOutcome {
        exit,
        envelope: Some(envelope),
        edx: slot,
    }
}

// ─────────────────────────
// 槽选择器（FUN_6f545390·EV9）
// ─────────────────────────

/// 槽选择器逐站转录（EV9：`[this+0x30]` 惰取→`[eax+0x30]` vs `[esi+0x18c]`
/// 等＝返 `[esi+0x190]`／不等＝返 `[esi+0x18c]`；bare ret 栈中立）。
pub fn slot_selector(
    slot_host: u32,
    slot_fallback: u32,
    host_type: u32,
    sel_cur: u32,
    sel_prev: u32,
) -> u32 {
    // 惰取值仅承载取点路径（值域已被 sel_host_type 输入承载——零消费）。
    let _host = if slot_host != 0 {
        slot_host
    } else {
        slot_fallback
    };
    if host_type == sel_cur {
        sel_prev
    } else {
        sel_cur
    }
}

// ─────────────────────────
// 施加壳③（FUN_6f41bd50·EV9）
// ─────────────────────────

/// 壳③转发形状（逐站转录）：arg1 对象首 8 字节 `{[arg1],[arg1+4]}` 拷栈对→
/// 13 dword 原参（arg2..arg14）重推→核（ecx/edx 直穿·出栈序＝&pair 最末推）。
/// 核调用本身＝[`EmitCore`] 闭包（体级既档不转录）。
pub fn applier_shell3_forward(arg1_obj: &[u32; 2], args2_14: &[u32; 13]) -> ([u32; 2], [u32; 13]) {
    let pair = [arg1_obj[0], arg1_obj[1]];
    let mut forwarded = [0u32; 13];
    forwarded.copy_from_slice(args2_14);
    (pair, forwarded)
}

// ─────────────────────────
// 包装体（FUN_6f4a15f0·EV8）
// ─────────────────────────

/// 包装体出口。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WrapperExit {
    /// B 臂返非零→透传其值。
    PassthroughB(u32),
    /// B 臂返零→取点→点校验过→返 0。
    PointOk,
    /// B 臂返零→取点→点校验败→[`FAIL_POINT`]。
    PointBad,
}

/// 包装体逐站转录（EV8：B 臂先行（[`WRAPPER_FIRST_STATION`]·其唯一 E8
/// caller）→返非零透传→返零 vt+0xb8 取点→sub esp,8 栈上 8B 点拷贝→
/// 点校验→`cmove` 败返 [`FAIL_POINT`]）。
pub fn dispatch_wrapper(b_exit: u32, host_pos: (f32, f32), point_check_ok: bool) -> WrapperExit {
    if b_exit != 0 {
        return WrapperExit::PassthroughB(b_exit);
    }
    let _ = host_pos; // 取点链（vt+0xb8→FUN_6f03b720）值域已被 B 臂侧承载
    if point_check_ok {
        WrapperExit::PointOk
    } else {
        WrapperExit::PointBad
    }
}

// ─────────────────────────
// 第三簇能力发射编排（FUN_6f3df6e0·EV13③）
// ─────────────────────────

/// 第三簇编排出口（EV13③ 返回语义闭环＝共享拒尾 [`ORCH3_REJECT_TAIL`]
/// 一点三态：eax 各自承载返值直返）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Emit3Exit {
    /// 入闸非零拒＝返入闸原值（拒支①·站 0x6f3df6f6 jne→共享尾·EV11
    /// 「入闸非零＝拒」第二消费点）。
    GateReject(u32),
    /// 对① id 不配→返 edi＝0（非拒支·站 0x6f3df709 短跳 0x6f3df77f→
    /// 共享尾·读法精化）。
    Pair1Mismatch,
    /// vt+0x3dc 应用对返非零拒＝返其值（拒支②·站 0x6f3df719 jne→共享尾）。
    PairApplyReject(u32),
    /// 发射写回 id≠0xdd→返写回值（站 0x6f3df768 读回→返 edi）。
    Emitted(u32),
    /// 写回==0xdd→vt+0x42c 换 id 返值（站 0x6f3df777→返 edi）。
    ReplacedId(u32),
}

/// vt+0x458 尾段发射信封（4 参 push 序反演·站 0x6f3df744..0x6f3df762）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Emit3Envelope {
    /// p1＝构基址 repr（lea [ebp-0xc]·构[0..2]＝取点 vec3 三分量复制）。
    pub struct_base: u32,
    /// 构三分量（站 0x6f3df73e..0x6f3df757 dword 位型直拷）。
    pub struct_words: [u32; 3],
    /// p2＝&构[1] repr（lea [ebp-8]·站 0x6f3df748 消费点）。
    pub struct1_ptr: u32,
    /// p3＝字面 1（push 1·站 0x6f3df754）。
    pub literal_one: u32,
    /// p4＝&arg1 repr（lea [ebp+8]·id 写出通道）。
    pub arg1_ptr: u32,
}

/// 第三簇编排显式输入（getter/门/兜底/解析全闭包——沿留面不建模内业；
/// vt+0x458 被叫体零 own-body＝写出通道值承载）。
pub struct Emit3Inputs {
    /// 栈参 id（`[ebp+8]`·入闸第二参）。
    pub id: u32,
    /// 入闸 `FUN_6f3e0b60(this,id)` 返回值（闭包·零＝过）。
    pub gate_in: u32,
    /// `[esi+0x30]` host 槽（零→`FUN_6f038ae0` 兜底）。
    pub slot_host: u32,
    /// host 兜底取值（`FUN_6f038ae0(this)`·闭包结果）。
    pub host_fallback: u32,
    /// vt+0x308 对① id getter 返回值（thiscall esi 零参·闭包）。
    pub pair1_id: u32,
    /// vt+0x3dc 应用对返回值（thiscall(esi,edi,edi) 双零参·闭包）。
    pub pair_apply_ret: u32,
    /// 取点 vec3 三分量位型（vt+0xb8 取点→`FUN_6f03b720` 解析填
    /// [ebp-0x18..-0x10]·闭包）。
    pub point_vec3: [u32; 3],
    /// vt+0x458 发射站写出通道（Some＝被叫方写回 arg1 的 id；None＝未写→
    /// 读回保持原 id——站 0x6f3df768 读法精化）。
    pub emit_write: Option<u32>,
    /// vt+0x42c 换 id 槽返回值（thiscall esi 零参·0xdd 支·闭包）。
    pub replace_id: u32,
}

/// 第三簇编排产物（出口＋发射信封；拒/不配支无信封）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Emit3Outcome {
    pub exit: Emit3Exit,
    /// vt+0x458 信封（发射支两态共用）。
    pub envelope: Option<Emit3Envelope>,
}

/// 第三簇能力发射编排体逐站转录（EV13③·[`ORCH3_VA`]＝thiscall ret 4）。
///
/// `frame_repr`＝ebp 符号 repr（指针参全由该 repr 机械派生：取点栈构
/// [ebp-0x18..-0x10]／尾构 [ebp-0xc..-4]／arg1 槽 [ebp+8]）。
pub fn ability_emit_orchestrate_3(i: &Emit3Inputs, frame_repr: u32) -> Emit3Outcome {
    // ①入闸（站 0x6f3df6ed call FUN_6f3e0b60·0x6f3df6f2 edi=eax·0x6f3df6f4
    //   test edi,edi）：非零→拒支①（0x6f3df6f6 jne→共享尾返 eax＝入闸值）。
    if i.gate_in != 0 {
        return Emit3Outcome {
            exit: Emit3Exit::GateReject(i.gate_in),
            envelope: None,
        };
    }
    // 入闸零→edi=0 自此承载（应用对双零参与对① 不配返 0 的语义源）。
    // ②对① id getter（站 0x6f3df700 call [vt+0x308]）→cmp [ebp+8],eax
    //   （0x6f3df706）→不配 jne 0x6f3df77f（0x6f3df709·返 edi 路径＝返 0）。
    if i.id != i.pair1_id {
        return Emit3Outcome {
            exit: Emit3Exit::Pair1Mismatch,
            envelope: None,
        };
    }
    // ③应用对（站 0x6f3df70f/710 push edi×2＝(0,0)·0x6f3df711 call
    //   [vt+0x3dc]）→test eax（0x6f3df717）→非零→拒支②（0x6f3df719 jne→
    //   共享尾返 eax＝应用对返值）。
    if i.pair_apply_ret != 0 {
        return Emit3Outcome {
            exit: Emit3Exit::PairApplyReject(i.pair_apply_ret),
            envelope: None,
        };
    }
    // ④host 惰取（站 0x6f3df71b mov eax,[esi+0x30]·0x6f3df71e test→非零
    //   0x6f3df720 jne 0x6f3df729 直用／零→0x6f3df722 mov ecx,esi→0x6f3df724
    //   call FUN_6f038ae0 兜底——A 臂同形惰取）。
    let _host = if i.slot_host != 0 {
        i.slot_host
    } else {
        i.host_fallback
    };
    // ⑤取点＋解析（站 0x6f3df729 mov edx,[eax]=host vt·0x6f3df72b lea ecx,
    //   [ebp-0x18]·0x6f3df72e push·0x6f3df731 call [host vt+0xb8] 取点→
    //   0x6f3df737 mov ecx,eax·0x6f3df739 call FUN_6f03b720 解析填栈构）＝
    //   point_vec3 输入承载（R470 族同形）。
    // ⑥尾构复制（站 0x6f3df73e..0x6f3df757：构[0]←[ebp-0x18]/构[1]←
    //   [ebp-0x14]/构[2]←[ebp-0x10]·dword 位型直拷）。
    let struct_words = i.point_vec3;
    // ⑦尾段发射（站 0x6f3df741 lea ecx,[ebp+8]→0x6f3df744 push（p4=&arg1·
    //   id 写出通道）→0x6f3df754 push 1（p3）→0x6f3df756 push ecx（p2=
    //   &构[1]·0x6f3df748 消费点）→0x6f3df75f push ecx（p1=&构基址）→
    //   0x6f3df760 mov ecx,esi→0x6f3df762 call [vt+0x458]）→读回 arg1
    //   （0x6f3df768 mov edi,[ebp+8]＝发射写回通道兑现）。
    let envelope = Emit3Envelope {
        struct_base: frame_repr.wrapping_sub(0xc),
        struct_words,
        struct1_ptr: frame_repr.wrapping_sub(0x8),
        literal_one: 1,
        arg1_ptr: frame_repr.wrapping_add(0x8),
    };
    let write_back = i.emit_write.unwrap_or(i.id);
    // ⑧0xdd 门（站 0x6f3df76b cmp edi,0xdd）：非等→返 edi（0x6f3df771 短跳
    //   0x6f3df77f）；等→站 0x6f3df773/775 装载→0x6f3df777 call [vt+0x42c]
    //   换 id→edi=eax（0x6f3df77d）→返 edi。
    let exit = if write_back != ORCH3_SWAP_GATE {
        Emit3Exit::Emitted(write_back)
    } else {
        Emit3Exit::ReplacedId(i.replace_id)
    };
    Emit3Outcome {
        exit,
        envelope: Some(envelope),
    }
}

// ─────────────────────────
// CAbilityDefData* 惰建/查取（FUN_6f68edf0·EV13①）
// ─────────────────────────

/// CAbilityDefData\* 惰建/查取显式输入（哈希/查建/建档三步全闭包——查/建
/// 与建档两体零 own-body〔EV13 沿留①〕·e0257 R32 三步链摘要义）。
pub struct AbilityDefLookup {
    /// 键源（thiscall this＝能力对象指针·站 0x6f68edf8 mov esi,ecx）。
    pub key: u32,
    /// `FUN_6f17a710(&键槽)` 哈希返回（双通道同址·闭包·站 0x6f68ee00）。
    pub hash: u32,
    /// `FUN_6f696560(ecx=[`DEF_CONTAINER_SLOT`], 栈参=哈希)` 查/建返回
    /// （闭包·零＝未中·站 0x6f68ee0b）。
    pub find_ret: u32,
    /// `FUN_6f689d70(this=键源)` 建档返回（thiscall esi·闭包·站 0x6f68ee16）。
    pub create_ret: u32,
}

/// CAbilityDefData\* 惰建/查取体逐站转录（EV13①·[`ABILITY_DEF_LOOKUP_VA`]
/// ＝[0x6f68edf0,0x6f68ee20) 48B/21 条·bare ret eax＝查/建表指针）。
///
/// 上下文惰取数据供给（e0310「+0x54 空时调 0x6f68edf0 查表」消费面·
/// FUN_6f3f6780/FUN_6f3fac30 同构惰建双例既档 join）。
pub fn ability_def_lookup(i: &AbilityDefLookup) -> u32 {
    // ①键槽分配＝键源（站 0x6f68edf5 lea eax,[ebp-4]·0x6f68edfa/fb 双通道
    //   同址推参·0x6f68edfd mov [ebp-4],esi）。
    // ②哈希（站 0x6f68ee00 call FUN_6f17a710·22 处既档 join）。
    // ③查/建（站 0x6f68ee05 push eax=哈希·0x6f68ee06 mov ecx,0x6fbecd28·
    //   0x6f68ee0b call FUN_6f696560）→test eax,eax（0x6f68ee10）→零→建档
    //   （0x6f68ee14 mov ecx,esi·0x6f68ee16 call FUN_6f689d70）→非零/建档返
    //   eax→bare ret eax（0x6f68ee1f·站 0x6f68ee12 jne 命中直尾）。
    if i.find_ret == 0 {
        i.create_ret
    } else {
        i.find_ret
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// pairing 换选真值（EV8 三站·机器读数反演）。
    #[test]
    fn pairing_truth_table() {
        let p = |v: u32| -> i32 {
            match v {
                0x11 | 0x22 => 2,
                _ => 7,
            }
        };
        // 双候选==2：a=0→cand=a=0→拒。
        assert_eq!(select_candidate_pairing(&p, 0x11, 0x22, 2), None);
        // getter2!=2→a=getter2；getter1==2→cand=a。
        assert_eq!(select_candidate_pairing(&p, 0x11, 0x33, 2), Some(0x33));
        // getter2==2→a=0；getter1!=2→cand=getter1。
        assert_eq!(select_candidate_pairing(&p, 0x33, 0x22, 2), Some(0x33));
        // 双 !=2：cand=getter1。
        assert_eq!(select_candidate_pairing(&p, 0x44, 0x33, 2), Some(0x44));
        // host 门 !=2 拒。
        assert_eq!(select_candidate_pairing(&p, 0x33, 0x22, 7), None);
    }

    /// 选择器真值（EV9：等→prev／不等→cur）。
    #[test]
    fn selector_truth() {
        assert_eq!(slot_selector(5, 9, 0xa, 0xa, 0xb), 0xb, "等→[esi+0x190]");
        assert_eq!(slot_selector(5, 9, 0xc, 0xa, 0xb), 0xa, "不等→[esi+0x18c]");
    }

    /// 壳③转发形状（EV9：首 8B 拷栈对＋13 dword 原值）。
    #[test]
    fn shell3_forward_shape() {
        let obj = [0x6f99_0030, 0xdead_beef];
        let args = [1u32, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13];
        let (pair, fwd) = applier_shell3_forward(&obj, &args);
        assert_eq!(pair, obj, "arg1 首 8 字节拷栈对");
        assert_eq!(fwd, args, "arg2..arg14 原参重推");
    }

    /// 包装体三出口（EV8：透传/点过/点败 0xcf）。
    #[test]
    fn wrapper_exits() {
        assert_eq!(
            dispatch_wrapper(7, (1.0, 2.0), true),
            WrapperExit::PassthroughB(7)
        );
        assert_eq!(dispatch_wrapper(0, (1.0, 2.0), true), WrapperExit::PointOk);
        assert_eq!(
            dispatch_wrapper(0, (1.0, 2.0), false),
            WrapperExit::PointBad
        );
    }

    /// 入闸直退精化：返原值非 0（不触核）。
    #[test]
    fn arm_gate_passthrough_returns_raw() {
        let never = |_h: u32, _d: u32, _p: &[u32; 2], _a: &[u32; 13]| -> u32 {
            panic!("入闸直退不得触核")
        };
        let i = ArmAInputs {
            candidate: 1,
            slot_host: 0,
            host_fallback: 0,
            gate_in: 0x2a,
            host_pos: (0.0, 0.0),
            getter1: 0,
            getter2: 0,
            pred_of: &|_| 7,
            host_type: 7,
            terrain_height: 0.0,
            read_gate_ok: false,
            dirty: 0,
            area: 0.0,
        };
        let out = ability_update_arm_a(&i, 0, &[0, 0], &EmitCore { call: &never });
        assert_eq!(out.exit, ArmExit::GatePassthrough(0x2a), "精化＝返入闸原值");
        assert!(out.envelope.is_none());
    }

    /// A 臂端到端：信封 14 槽钉值＋核返非零＝接受形。
    #[test]
    fn arm_a_envelope_pins() {
        let pred = |v: u32| -> i32 {
            if v == 0x22 {
                2
            } else {
                7
            }
        };
        let i = ArmAInputs {
            candidate: 0x77,
            slot_host: 0x55,
            host_fallback: 0x99,
            gate_in: 0,
            host_pos: (12.0, -8.0),
            getter1: 0x44,
            getter2: 0x22,
            pred_of: &pred,
            host_type: 2,
            terrain_height: 64.0,
            read_gate_ok: true,
            dirty: 0,
            area: 2.5,
        };
        let core = |host: u32, edx: u32, pair: &[u32; 2], args: &[u32; 13]| -> u32 {
            assert_eq!(host, 0x55, "ecx=host 直穿");
            assert_eq!(edx, 0x44, "edx=candidate（getter1!=2 换选）");
            assert_eq!(
                pair,
                &[12.0f32.to_bits(), (-8.0f32).to_bits()],
                "壳③ arg1 拷源=点对位型"
            );
            let want: [u32; 13] = [
                // arg2..arg14＝envelope[1..]（arg1=pt 由壳③ pair 拷贝承载）。
                0x10,
                0x10,
                0,
                64.0f32.to_bits(),
                64.0f32.to_bits(),
                0,
                0,
                1,
                1,
                1,
                0,
                soft_f32_to_i32(2.5) as u32,
                ARM_A_TAIL_LITERAL,
            ];
            assert_eq!(args, &want, "转发 arg2..arg14（末位=4 字面）");
            1
        };
        let out = ability_update_arm_a(
            &i,
            0x10,
            &[12.0f32.to_bits(), (-8.0f32).to_bits()],
            &EmitCore { call: &core },
        );
        assert_eq!(out.exit, ArmExit::AppliedAccepted, "核返非零→返 0 接受形");
        assert_eq!(out.edx, 0x44);
        assert_eq!(
            out.envelope.unwrap(),
            [
                0x10,
                0x10,
                0x10,
                0,
                64.0f32.to_bits(),
                64.0f32.to_bits(),
                0,
                0,
                1,
                1,
                1,
                0,
                soft_f32_to_i32(2.5) as u32,
                ARM_A_TAIL_LITERAL,
            ],
            "14 槽信封（push 序反演）"
        );
    }

    /// B 臂端到端：id 门→容量门→门 B→选择器→信封 14 槽钉值（arg5=高度·
    /// arg13=−1·arg14=残迹）。
    #[test]
    fn arm_b_envelope_pins() {
        let i = ArmBInputs {
            candidate: 0x2a,
            slot_host: 0x55,
            host_fallback: 0x99,
            gate_in: 0,
            id_slot_value: 0x2a,
            host_occupy: -1,
            terrain_height: 96.5,
            read_gate_ok: true,
            gate_b_ok: true,
            dirty: 0,
            area: 10.0,
            sel_slot_host: 0x55,
            sel_slot_fallback: 0x88,
            sel_host_type: 7,
            sel_cur: 3,
            sel_prev: 4,
            tail_residue: 0xbeef_cafe,
        };
        let core = |host: u32, edx: u32, _pair: &[u32; 2], args: &[u32; 13]| -> u32 {
            assert_eq!(host, 0x55, "ecx=host（edi）");
            assert_eq!(edx, 3, "edx=选择器不等支 cur");
            // arg1..arg13＝信封 arg2..arg14。
            let want: [u32; 13] = [
                // arg2..arg14＝envelope[1..]（arg1=pt 由壳③ pair 拷贝承载）。
                0x20,
                0x20,
                0,
                96.5f32.to_bits(),
                0,
                0,
                1,
                1,
                1,
                1,
                soft_f32_to_i32(10.0) as u32,
                ARM_B_AREA_EXTRA,
                0xbeef_cafe,
            ];
            assert_eq!(
                args, &want,
                "B 转发 arg2..arg14（arg5=高度·arg13=−1·arg14=残迹）"
            );
            0
        };
        let out = ability_update_arm_b(&i, 0x20, &[1, 2], &EmitCore { call: &core });
        assert_eq!(out.exit, ArmExit::AppliedZero, "核返零→0x4c 形");
        assert_eq!(out.edx, 3);
        let env = out.envelope.unwrap();
        assert_eq!(env[4], 96.5f32.to_bits(), "arg5=高度（精化）");
        assert_eq!(env[13], 0xbeef_cafe, "arg14=栈残迹（精化）");
        assert_eq!(env[9], 1, "arg10=!dirty");
        assert_eq!(env[10], 1, "arg11=!dirty 双槽");
    }

    /// 第三簇向量①：入闸非零→拒支①返入闸原值·无信封（EV13③ 站 0x6f3df6f6）。
    #[test]
    fn orch3_gate_reject_returns_gate_value() {
        let i = Emit3Inputs {
            id: 0x31,
            gate_in: 0x2a,
            slot_host: 0x55,
            host_fallback: 0x99,
            pair1_id: 0x31,
            pair_apply_ret: 0,
            point_vec3: [1, 2, 3],
            emit_write: None,
            replace_id: 0,
        };
        let out = ability_emit_orchestrate_3(&i, 0x1000_0000);
        assert_eq!(
            out.exit,
            Emit3Exit::GateReject(0x2a),
            "拒支①＝返入闸原值（共享尾 eax 直返）"
        );
        assert!(out.envelope.is_none(), "拒支无信封");
    }

    /// 第三簇向量②：对① id 不配→返 0（非拒支·站 0x6f3df709 短跳返 edi 路）。
    #[test]
    fn orch3_pair1_mismatch_returns_zero() {
        let i = Emit3Inputs {
            id: 0x31,
            gate_in: 0,
            slot_host: 0x55,
            host_fallback: 0x99,
            pair1_id: 0x32,
            pair_apply_ret: 0,
            point_vec3: [1, 2, 3],
            emit_write: Some(0x77),
            replace_id: 0x88,
        };
        let out = ability_emit_orchestrate_3(&i, 0x1000_0000);
        assert_eq!(out.exit, Emit3Exit::Pair1Mismatch, "对① 不配→返 edi＝0");
        assert!(out.envelope.is_none(), "不配支无信封（应用对/发射未触）");
    }

    /// 第三簇向量③：应用对返非零→拒支②返其值（EV13③ 站 0x6f3df719）。
    #[test]
    fn orch3_pair_apply_reject() {
        let i = Emit3Inputs {
            id: 0x31,
            gate_in: 0,
            slot_host: 0x55,
            host_fallback: 0x99,
            pair1_id: 0x31,
            pair_apply_ret: 0x5a,
            point_vec3: [1, 2, 3],
            emit_write: None,
            replace_id: 0,
        };
        let out = ability_emit_orchestrate_3(&i, 0x1000_0000);
        assert_eq!(
            out.exit,
            Emit3Exit::PairApplyReject(0x5a),
            "拒支②＝返应用对返值"
        );
        assert!(out.envelope.is_none());
    }

    /// 第三簇向量④：发射端到端——信封 4 参派生钉值（frame±offset）＋构三
    /// 分量复制＋写回通道读回（EV13③ 站 0x6f3df73e..0x6f3df780）。
    #[test]
    fn orch3_emitted_envelope_pins() {
        let frame = 0x1000_0000u32;
        let words: [u32; 3] = [0x3f80_0000, 0xc040_0000, 0x41c8_0000];
        let i = Emit3Inputs {
            id: 0x31,
            gate_in: 0,
            slot_host: 0x55,
            host_fallback: 0x99,
            pair1_id: 0x31,
            pair_apply_ret: 0,
            point_vec3: words,
            emit_write: Some(0x46),
            replace_id: 0x52,
        };
        let out = ability_emit_orchestrate_3(&i, frame);
        assert_eq!(out.exit, Emit3Exit::Emitted(0x46), "写回 id≠0xdd→返写回值");
        let env = out.envelope.expect("发射支有信封");
        assert_eq!(env.struct_base, frame - 0xc, "p1=&构基址 [ebp-0xc]");
        assert_eq!(env.struct_words, words, "构三分量＝取点 vec3 复制");
        assert_eq!(env.struct1_ptr, frame - 0x8, "p2=&构[1] [ebp-8]");
        assert_eq!(env.literal_one, 1, "p3=字面 1");
        assert_eq!(env.arg1_ptr, frame + 0x8, "p4=&arg1 [ebp+8] 写出通道");
    }

    /// 第三簇向量⑤：写回==0xdd→换 id 支（站 0x6f3df777）＋未写→读回保持
    /// 原 id（None 形·读法精化）。
    #[test]
    fn orch3_dd_swap_and_no_write_readback() {
        let frame = 0x2000_0000u32;
        let words = [7u32, 8, 9];
        let dd = Emit3Inputs {
            id: 0x31,
            gate_in: 0,
            slot_host: 0,
            host_fallback: 0x99,
            pair1_id: 0x31,
            pair_apply_ret: 0,
            point_vec3: words,
            emit_write: Some(ORCH3_SWAP_GATE),
            replace_id: 0x52,
        };
        let out = ability_emit_orchestrate_3(&dd, frame);
        assert_eq!(out.exit, Emit3Exit::ReplacedId(0x52), "0xdd→vt+0x42c 换 id");
        assert_eq!(
            out.envelope.as_ref().unwrap().struct_base,
            frame - 0xc,
            "换 id 支同信封"
        );
        let none = Emit3Inputs {
            emit_write: None,
            ..dd
        };
        let out2 = ability_emit_orchestrate_3(&none, frame);
        assert_eq!(
            out2.exit,
            Emit3Exit::Emitted(0x31),
            "vt+0x458 未写→读回保持原 id（读法精化）"
        );
    }

    /// 第三簇向量⑥：host 惰取零→兜底形与 A 臂同构（值域由 host_fallback
    /// 承载·分支极性＝test eax,jne 直用）。
    #[test]
    fn orch3_host_fallback_polarity() {
        let base = |slot: u32| Emit3Inputs {
            id: 0x31,
            gate_in: 0,
            slot_host: slot,
            host_fallback: 0x99,
            pair1_id: 0x31,
            pair_apply_ret: 0,
            point_vec3: [1, 2, 3],
            emit_write: Some(9),
            replace_id: 0,
        };
        let frame = 0x3000_0000u32;
        let a = ability_emit_orchestrate_3(&base(0x55), frame);
        let b = ability_emit_orchestrate_3(&base(0), frame);
        assert_eq!(a.exit, Emit3Exit::Emitted(9));
        assert_eq!(b.exit, Emit3Exit::Emitted(9), "兜底形不拒（A 臂同构）");
    }

    /// 惰建查取分支：查/建非零直尾／零→建档（EV13① 站 0x6f68ee12 jne）。
    #[test]
    fn def_lookup_branches() {
        let hit = AbilityDefLookup {
            key: 0x11,
            hash: 0xabcd,
            find_ret: 0x6f90_0000,
            create_ret: 0x6f91_0000,
        };
        assert_eq!(ability_def_lookup(&hit), 0x6f90_0000, "命中直尾＝find_ret");
        let miss = AbilityDefLookup {
            key: 0x11,
            hash: 0xabcd,
            find_ret: 0,
            create_ret: 0x6f91_0000,
        };
        assert_eq!(
            ability_def_lookup(&miss),
            0x6f91_0000,
            "未中→建档返 create_ret"
        );
    }

    /// 常量钉：EV13 站址/槽号/caller 谱/容器槽（机器读数）。
    #[test]
    fn orch3_constant_pins() {
        assert_eq!(ORCH3_VA, 0x6f3d_f6e0);
        assert_eq!(ABILITY_DEF_LOOKUP_VA, 0x6f68_edf0);
        assert_eq!(ORCH3_GATE_STATION, 0x6f3d_f6ed);
        assert_eq!(ORCH3_PAIR1_STATION, 0x6f3d_f700);
        assert_eq!(ORCH3_APPLY_STATION, 0x6f3d_f711);
        assert_eq!(ORCH3_POINT_STATION, 0x6f3d_f731);
        assert_eq!(ORCH3_EMIT_STATION, 0x6f3d_f762);
        assert_eq!(ORCH3_SWAP_STATION, 0x6f3d_f777);
        assert_eq!(ORCH3_REJECT_TAIL, 0x6f3d_f781);
        assert_eq!(ORCH3_VT_PAIR1_SLOT, 0x308);
        assert_eq!(ORCH3_VT_APPLY_SLOT, 0x3dc);
        assert_eq!(ORCH3_VT_EMIT_SLOT, 0x458);
        assert_eq!(ORCH3_VT_SWAP_SLOT, 0x42c);
        assert_eq!(ORCH3_HOST_OFF, 0x30);
        assert_eq!(ORCH3_SWAP_GATE, 0xdd);
        assert_eq!(ORCH3_CALLERS, [0x6f4a_0f4f, 0x6f4a_117f]);
        assert_eq!(DEF_LOOKUP_HASH_STATION, 0x6f68_ee00);
        assert_eq!(DEF_LOOKUP_FIND_STATION, 0x6f68_ee0b);
        assert_eq!(DEF_LOOKUP_BUILD_STATION, 0x6f68_ee16);
        assert_eq!(DEF_CONTAINER_SLOT, 0x6fbe_cd28);
        assert_eq!(DEF_HASH_FN, 0x6f17_a710);
        assert_eq!(DEF_FIND_BUILD_FN, 0x6f69_6560);
        assert_eq!(DEF_CREATE_FN, 0x6f68_9d70);
        assert_eq!(GATE_IN_VA, 0x6f3e_0b60);
        assert_eq!(HOST_FALLBACK_VA, 0x6f03_8ae0);
        assert_eq!(PARSE_POINT_VA, 0x6f03_b720);
    }
}
