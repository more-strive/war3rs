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
//! （`==2` 门·闭包）；入闸 `FUN_6f3e0b60`/`FUN_6f3e0e30` 零在档（闭包）；
//! `FUN_6f02a380` 门（双静态参 [`GATE_B_PTR_A`]/[`GATE_B_PTR_B`]·启动带既档
//! 宿主·语义沿留·闭包）；读原语 `FUN_6f030e80`（E-0327 join·闭包）；
//! 占格掩码 `FUN_6f668700`（R42 C32 静态映射·闭包）；点校验 `FUN_6f631570`
//! （闭包）；高度采样 `FUN_6f634b40`＝e0264 增补十五⑦既档（值域闭包·
//! `world_runtime::spell::effect::terrain_sample` 单源可承载）；面积 getter
//! `FUN_6f3f6920`（E-0310 AbilityDataLevel Area·E-0250h 字段号族·闭包）；
//! 朝零截断 `FUN_6f052f30`＝`math::softfloat::soft_f32_to_i32` 单源复用；
//! is_dirty 轮询 `FUN_6f359ff0`＝[`cmdbar_assembly::PanelDirty`] 单源复用
//! （EV7 三原语·只读不清）。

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
}
