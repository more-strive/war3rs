//! 发射核 FUN_6f3dc4d0 逐站转录＋发射链接线（E-0264 增补十五②既档 449B；
//! CMDBAR-CORE-W 2026-12-18；battle 台账 R519＝tr-battle 可写刀④收尾闭＝
//! R518 沿留①「发射核产品接线」消费；纯消费零 REA job 零 War3.exe 启动/
//! attach 零运行期探针 零视觉判读）。
//!
//! **证据契约四段**：
//! ①一句话定位：发射核＝e0264 增补十五族谱的链尾体（转发壳① FUN_6f3dc6a0
//!   ／第三壳③ FUN_6f41bd50 都转发到它）——esi=ecx=单位·14 栈参 ret 0x38·
//!   vt+0xdc 两阶段发射（返零＝拒）·接受支 vt+0x180 十参传播＋单位
//!   [+0x20] bit23 环旗对；业务语义候选＝点移动/订单类发射（e0264② 括记）。
//! ②证据锚：E-0264 增补十五②（`docs/evidence/e0264.md` L648 节内②）＝
//!   [0x6f3dc4d0,0x6f3dc691) 449B/159 条·尾垫 cc×15；站级字节钉＝
//!   `evidence/parsers/probe_render_tail_ev.py` ②段 34 断言（b_*·153/153
//!   PASS 双跑同哈希 aa42be2e…）；壳③/臂承载＝
//!   `game_hud/cmdbar_emit_chain.rs`（R518）；关联 E-0333 增补 CMD-BAR-EV9
//!   （信封单推双消费链正名·消费注记二十四）。
//! ③机械转录：159 条零桥线性细读（`zero_disasm_func.py` 通道·既档体引用级
//!   复读）逐站对齐 e0264② 括记＋probe 站钉；控制流/信封构造/分支极性按
//!   机器读数逐站转录，全部外部效应（内存解引/单位虚通道/直调体/位写）
//!   闭包化显式输入——不建模内业，不写猜测回退。
//! ④显式未决（沿留不猜）：vt+0xec/vt+0xdc/vt+0x180 三槽宿主语义＝归对象
//!   域窗（e0264② 沿留③原样）；直调体 FUN_6f46f330/FUN_6f6715a0/
//!   FUN_6f6338e0/FUN_6f662cc0/FUN_6f633980 业务语义＝沿留；返 0 双义
//!   no-op/拒收＝e0264⑧(b)（业务义运行期/对局域沿留）；回调 0x6f41bf00
//!   与 SEH 包装体 0x6f40e800 只作值透传（558bec 函数体非数据＝probe
//!   b_cb_imm/b_fail_cb_fn 既钉）。
//!
//! **本窗读法精化（机器读数为准·e0264② 原文不回改·消费注记十三登记）**：
//! - **arg9 栈参改写站**（0x6f3dc571 `mov [ebp+0x28],eax`＝arg1+4 写回调用
//!   方栈槽）：两信封 p2 槽推的都是改写值（0x6f3dc576/0x6f3dc5f8 push
//!   [ebp+0x28]）；前置门（0x6f3dc519 cmp arg9）读原值——原值先喂旗、
//!   后被改写。
//! - **arg8 接受支门**（0x6f3dc614 `cmp [ebp+0x24],0`）：arg8==0→跳过接受
//!   支主体（SEH/传播链/vt+0x180/bit23 对/尾调全跳）**仍返 1**（0x6f3dc618
//!   je 0x6f3dc683）；arg7 门只控制尾部 FUN_6f662cc0(单位,1) 站
//!   （0x6f3dc66d）。
//! - **x/y 仅无序路由**：比较序列 `ucomiss+lahf+test ah,0x44+jp` 只有 jp
//!   （无序→0x6f3dc5b9 改写）站、无 jne 站——x/y 值不等不路由（fall
//!   through 继续）；「全等→安静返 0」的整数值判定只在第三分量
//!   （0x6f3dc5b4 `cmp [ebp+0x18],edx`＝arg5 vs arg6 整数比较·je→安静
//!   返 0）。安静返 0 条件＝x 有序 ∧ y 有序 ∧ arg5==arg6；改写条件＝
//!   x 无序 ∨ y 无序 ∨ arg5≠arg6。
//! - **两信封 p4 差**：第一信封 p4=arg5（0x6f3dc503 `mov edx,[ebp+0x18]`
//!   载入后未改）；改写支把 edx 覆写为 arg6（0x6f3dc592
//!   `mov edx,[ebp+0x1c]`）→第二信封 p4=arg6（0x6f3dc5f2 push edx）。
//!   A 臂信封 arg5..6=h×2（同值）→z 比较恒等→A 臂语境第二次发射不可达；
//!   B 臂 arg5=h/arg6=0→高度非零时改写支可达。
//! - **六 dword 局部＝p7 结构体**：&locals（[ebp-0x20]）整块传给
//!   vt+0xdc（两信封）与 vt+0x180——{edx 直穿值·vt+0xec 返回·点 x·点 y·
//!   点 z·旗(arg7∨arg9)}＝e0264②「六 dword 局部」括记的承载形。

#[cfg(test)]
use crate::game_hud::cmdbar_emit_chain::{EmitCore, ARM_A_TAIL_LITERAL};

// ─────────────────────────
// 锚与常量（字节钉——e0264 增补十五②＋probe_render_tail_ev）
// ─────────────────────────

/// 发射核（e0264 增补十五②既档 449B/159 条·ret 0x38；单源 join
/// [`crate::game_hud::cmdbar_emit_chain::EMIT_CORE_VA`]）。
pub const EMIT_CORE_VA: u32 = crate::game_hud::cmdbar_emit_chain::EMIT_CORE_VA;
/// 发射回调函数指针（两信封 p6/vt+0x180 p6；站 0x6f3dc566/0x6f3dc5eb/
/// 0x6f3dc63a push 0x6f41bf00·probe b_cb_imm/b_cb_imm2 既钉＝558bec 函数体
/// 非数据）。
pub const EMIT_CB: u32 = 0x6f41_bf00;
/// SEH 包装体函数指针（接受支 FUN_6f46f330 第二参；站 0x6f3dc61c push
/// 0x6f40e800·probe b_fail_cb 既钉·b_fail_cb_fn 钉其 558bec 序言）。
pub const SEH_WRAPPER: u32 = 0x6f40_e800;
/// 单位 [+0x20] bit23 置位掩码（站 0x6f3dc654 `or [esi+0x20],0x800000`·
/// probe b_or_bit23 既钉）。
pub const BIT23_SET: u32 = 0x0080_0000;
/// 单位 [+0x20] bit23 清位掩码（站 0x6f3dc666 `and [esi+0x20],0xff7fffff`·
/// probe b_and_bit23 既钉＝e0264②「bit23 环旗对」）。
pub const BIT23_CLEAR: u32 = 0xff7f_ffff;
/// 直调体（e0264② 接受支链；业务语义沿留·闭包承载）。
pub const CALLEE_SEH_ATTACH_VA: u32 = 0x6f46_f330;
pub const CALLEE_PRE_PROPAGATE_VA: u32 = 0x6f67_15a0;
pub const CALLEE_FLAG_WRAP_VA: u32 = 0x6f63_38e0;
pub const CALLEE_ARG7_BRANCH_VA: u32 = 0x6f66_2cc0;
pub const CALLEE_TAIL_VA: u32 = 0x6f63_3980;
/// 兜底值第二形（站 0x6f3dc53f/0x6f3dc5d3 `mov eax/e­di,0x20`·arg14==−1
/// 时 cmove 选中）。
pub const TAIL_FALLBACK_ALT: u32 = 0x20;
/// 两信封 p5/p9 字面（站 0x6f3dc56b/0x6f3dc5f0 push 1／0x6f3dc55a/
/// 0x6f3dc5e5 push 0）。
pub const ENV_ONE_LITERAL: u32 = 1;
pub const ENV_ZERO_LITERAL: u32 = 0;

// ─────────────────────────
// 六 dword 局部结构体与两虚通道信封
// ─────────────────────────

/// 六 dword 局部结构体（[ebp-0x20..-0xc]·&locals＝两虚通道 p7 槽整块传递）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EmitLocals {
    /// +0x00＝入参 edx 直穿值（站 0x6f3dc4f3；FUN_6f570190 信封 [esi+0x30]
    /// 语境＝e0264② 括记）。
    pub edx_in: u32,
    /// +0x04＝vt+0xec 零参虚调用返回（站 0x6f3dc4f6→0x6f3dc506）。
    pub vt_ec_ret: u32,
    /// +0x08＝点 x（初始=arg2 解引 0x6f3dc50c；改写=arg3 解引 0x6f3dc5b9）。
    pub px: f32,
    /// +0x0c＝点 y（初始=arg2+4 解引 0x6f3dc511；改写=arg3+4 0x6f3dc5be）。
    pub py: f32,
    /// +0x10＝点 z（初始=arg5 0x6f3dc509；改写=arg6 0x6f3dc5c4；vt+0x180
    /// p5 推改写后值 0x6f3dc63f）。
    pub pz: u32,
    /// +0x14＝旗（arg7≠0 ∨ arg9≠0·站 0x6f3dc4fc/0x6f3dc517/0x6f3dc519/
    /// 0x6f3dc524/0x6f3dc526）。
    pub flag: u32,
}

/// vt+0xdc 发射信封（11 参·push 序反演；两阶段同位形·站
/// 0x6f3dc555..0x6f3dc57e／0x6f3dc5db..0x6f3dc5fc）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DcEnvelope {
    /// p1＝arg1（点对象指针 repr·壳③栈对址；核不解引只透传——0x6f3dc57b/
    /// 0x6f3dc5fb push）。
    pub pt_obj: u32,
    /// p2＝arg9 栈参改写值（arg1+4·站 0x6f3dc571 写回 [ebp+0x28] 后
    /// 0x6f3dc576/0x6f3dc5f8 push——读法精化）。
    pub arg9_rewritten: u32,
    /// p3＝arg10（0x6f3dc56e/0x6f3dc5f3 push [ebp+0x2c]）。
    pub arg10: u32,
    /// p4＝第一信封=arg5／第二信封=arg6（edx 承载·0x6f3dc56d/0x6f3dc5f2
    /// push edx——读法精化）。
    pub z: u32,
    /// p5＝字面 1（0x6f3dc56b/0x6f3dc5f0）。
    pub one: u32,
    /// p6＝发射回调 [`EMIT_CB`]（0x6f3dc566/0x6f3dc5eb）。
    pub cb: u32,
    /// p7＝&locals（lea ecx,[ebp-0x20] 0x6f3dc55f/0x6f3dc5dd→push）。
    pub locals: EmitLocals,
    /// p8＝arg4（0x6f3dc55c/0x6f3dc5e7 push [ebp+0x14]）。
    pub arg4: u32,
    /// p9＝字面 0（0x6f3dc55a/0x6f3dc5e5）。
    pub zero: u32,
    /// p10＝arg13（0x6f3dc559/0x6f3dc5e4 push ebx）。
    pub arg13: u32,
    /// p11＝兜底值（arg13==−1→0；否则 arg14〔==−1→[`TAIL_FALLBACK_ALT`]〕·
    /// 站 0x6f3dc544..0x6f3dc554／0x6f3dc5c7..0x6f3dc5d8）。
    pub tail: u32,
}

/// vt+0x180 传播信封（十参·push 序反演·站 0x6f3dc631..0x6f3dc64e）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Emit180 {
    /// p1＝arg1（edi=arg1·0x6f3dc611/0x6f3dc5e1→0x6f3dc64b push edi）。
    pub pt_obj: u32,
    /// p2＝arg1+4（lea ecx,[edi+4] 0x6f3dc642→0x6f3dc64a push）。
    pub pt_obj_plus4: u32,
    /// p3＝字面 1（0x6f3dc648）。
    pub one: u32,
    /// p4＝arg10（0x6f3dc645）。
    pub arg10: u32,
    /// p5＝改写后点 z（push [ebp-0x10] 0x6f3dc63f）。
    pub pz: u32,
    /// p6＝发射回调 [`EMIT_CB`]（0x6f3dc63a）。
    pub cb: u32,
    /// p7＝&locals（0x6f3dc639）。
    pub locals: EmitLocals,
    /// p8＝字面 0（0x6f3dc637）。
    pub zero: u32,
    /// p9＝字面 0（0x6f3dc635——p8/p9 双 0 push）。
    pub zero2: u32,
    /// p10＝arg13（0x6f3dc634 push ebx）。
    pub arg13: u32,
}

// ─────────────────────────
// 显式输入闭包（虚通道＋直调体——宿主语义沿留不建模内业）
// ─────────────────────────

/// 发射核单位虚通道（vt+0xec/vt+0xdc/vt+0x180；槽宿主语义归对象域窗沿留）。
pub struct EmitVt<'v> {
    /// vt+0xec 零参虚调用（站 0x6f3dc4f6 `call [eax+0xec]`·ecx=单位·返回
    /// →locals+0x04）。
    pub slot_ec: &'v dyn Fn(u32) -> u32,
    /// vt+0xdc 发射虚调用（两阶段·站 0x6f3dc57e/0x6f3dc5fc；返零＝拒）。
    pub slot_dc: &'v dyn Fn(u32, &DcEnvelope) -> u32,
    /// vt+0x180 传播虚调用（站 0x6f3dc64e·十参·arg8 门内）。
    pub slot_180: &'v dyn Fn(u32, &Emit180) -> u32,
}

/// 发射核直调体（接受支传播链·站址见常量；业务语义沿留·闭包承载）。
pub struct EmitCallees<'c> {
    /// FUN_6f46f330(单位, [`SEH_WRAPPER`], 0)（站 0x6f3dc61a..0x6f3dc623）。
    pub seh_attach: &'c dyn Fn(u32, u32, u32),
    /// FUN_6f6715a0(单位)（站 0x6f3dc628..0x6f3dc62a）。
    pub pre_propagate: &'c dyn Fn(u32),
    /// FUN_6f6338e0(单位, -1, -1)（站 0x6f3dc65b..0x6f3dc661·bit23 对内）。
    pub flag_wrap: &'c dyn Fn(u32, i32, i32),
    /// FUN_6f662cc0(单位, 1)（站 0x6f3dc673..0x6f3dc677·arg7≠0 支）。
    pub arg7_branch: &'c dyn Fn(u32, u32),
    /// FUN_6f633980(单位)（站 0x6f3dc67c..0x6f3dc67e）。
    pub tail_call: &'c dyn Fn(u32),
    /// 单位 [+0x20] bit23 置位（站 0x6f3dc654·掩码 [`BIT23_SET`]）。
    pub bit23_set: &'c dyn Fn(u32),
    /// 单位 [+0x20] bit23 清位（站 0x6f3dc666·掩码 [`BIT23_CLEAR`]）。
    pub bit23_clear: &'c dyn Fn(u32),
}

// ─────────────────────────
// 发射核逐站转录（FUN_6f3dc4d0）
// ─────────────────────────

/// arg13/arg14 兜底（站 0x6f3dc544..0x6f3dc554／0x6f3dc5c7..0x6f3dc5d8 两处
/// 同形）：arg13==−1→0 短路（xor）；否则 arg14（==−1→0x20 cmove；否则原值）。
fn tail_fallback(arg13: u32, arg14: u32) -> u32 {
    if arg13 == (-1i32) as u32 {
        0
    } else if arg14 == (-1i32) as u32 {
        TAIL_FALLBACK_ALT
    } else {
        arg14
    }
}

/// 发射核逐站转录（e0264 增补十五②·449B/159 条·ret 0x38）。
///
/// 栈参映射（壳③ arg1=&pair 转录形态）：`arg1_ptr`＝点对象指针 repr（核
/// 不解引只透传）；`src`/`dst`＝arg2/arg3 解引点对（核内 0x6f3dc50c/
/// 0x6f3dc599 ucomiss 域）；`args4_14`＝arg4..arg14（11 槽）。返 0＝拒/
/// 安静（e0264⑧(b) 双义沿留）、1＝接受。
pub fn emit_core(
    unit: u32,
    edx_in: u32,
    arg1_ptr: u32,
    src: (f32, f32),
    dst: (f32, f32),
    args4_14: &[u32; 11],
    vt: &EmitVt,
    callees: &EmitCallees,
) -> u32 {
    let arg4 = args4_14[0];
    let arg5 = args4_14[1];
    let arg6 = args4_14[2];
    let arg7 = args4_14[3];
    let arg8 = args4_14[4];
    let arg9 = args4_14[5];
    let arg10 = args4_14[6];
    let arg13 = args4_14[9];
    let arg14 = args4_14[10];

    // ①序言局部清零＋vt+0xec（站 0x6f3dc4d0..0x6f3dc4f6；probe b_prologue/
    //   b_this_ecx/b_vt_ec 既钉）。
    let mut locals = EmitLocals {
        edx_in,
        vt_ec_ret: (vt.slot_ec)(unit),
        px: 0.0,
        py: 0.0,
        pz: 0,
        flag: 0,
    };
    // ②旗＝arg7∨arg9（站 0x6f3dc4fc cmp arg7·jne 0x6f3dc526＝旗 1 短路；
    //   0x6f3dc519 cmp arg9·je 0x6f3dc52d＝旗 0；0x6f3dc526 旗 1——原值门）。
    locals.flag = ((arg7 != 0) || (arg9 != 0)) as u32;
    // ③局部载入（站 0x6f3dc500..0x6f3dc514）：px/py=arg2 解引·pz=arg5
    //   （edx=arg5 载入 0x6f3dc503）。arg11/arg12 栈对局部（0x6f3dc536/
    //   0x6f3dc53c [ebp-8/-4]）不参与控制流（读后未消费·只作局部存在）。
    locals.px = src.0;
    locals.py = src.1;
    locals.pz = arg5;
    // ④兜底＋arg9 栈参改写（站 0x6f3dc544..0x6f3dc554；0x6f3dc571
    //   mov [ebp+0x28],eax＝arg1+4 写回调用方栈槽——读法精化）。
    let tail = tail_fallback(arg13, arg14);
    let arg9_rw = arg1_ptr.wrapping_add(4);
    // ⑤第一信封＋vt+0xdc（站 0x6f3dc555..0x6f3dc57e·p4=arg5）。
    let env1 = DcEnvelope {
        pt_obj: arg1_ptr,
        arg9_rewritten: arg9_rw,
        arg10,
        z: arg5,
        one: ENV_ONE_LITERAL,
        cb: EMIT_CB,
        locals,
        arg4,
        zero: ENV_ZERO_LITERAL,
        arg13,
        tail,
    };
    if (vt.slot_dc)(unit, &env1) != 0 {
        // ⑥第一次即过→接受支（站 0x6f3dc586 jne 0x6f3dc611·edi=arg1 载入）。
        return accept_body(
            unit, arg1_ptr, arg7, arg8, arg10, arg13, &locals, vt, callees,
        );
    }
    // ⑦三分量路由（站 0x6f3dc58c..0x6f3dc5b7）：edx=arg6 载入（0x6f3dc592）；
    //   x/y ucomiss 只有 jp（无序→改写）站·无 jne（读法精化）；z＝arg5 vs
    //   arg6 整数 cmp·je 0x6f3dc606＝安静返 0。
    let x_unordered = src.0.is_nan() || dst.0.is_nan();
    let y_unordered = src.1.is_nan() || dst.1.is_nan();
    if !(x_unordered || y_unordered) && arg5 == arg6 {
        return 0; // 安静返 0（站 0x6f3dc606 pop edi/esi; xor eax,eax; ret 0x38）
    }
    // ⑧改写支（站 0x6f3dc5b9..0x6f3dc5c6）：px/py=arg3 解引·pz=arg6（edx
    //   覆写后 persist）。
    locals.px = dst.0;
    locals.py = dst.1;
    locals.pz = arg6;
    // ⑨兜底同形（0x6f3dc5c7..0x6f3dc5d8·edi 承载）＋第二信封（p4=arg6·
    //   p2=arg9_rw 两信封同——0x6f3dc5f8 push [ebp+0x28] 读改写后栈槽）。
    let env2 = DcEnvelope {
        pt_obj: arg1_ptr,
        arg9_rewritten: arg9_rw,
        arg10,
        z: arg6,
        one: ENV_ONE_LITERAL,
        cb: EMIT_CB,
        locals,
        arg4,
        zero: ENV_ZERO_LITERAL,
        arg13,
        tail,
    };
    if (vt.slot_dc)(unit, &env2) == 0 {
        // ⑩重发仍拒→安静返 0（站 0x6f3dc604 落 0x6f3dc606）。
        return 0;
    }
    // ⑪接受支（站 0x6f3dc614 起·edi 已=arg1——0x6f3dc5e1 载入 persist）。
    accept_body(
        unit, arg1_ptr, arg7, arg8, arg10, arg13, &locals, vt, callees,
    )
}

/// 接受支逐站转录（站 0x6f3dc614..0x6f3dc68e）：arg8 门（0x6f3dc614·读法
/// 精化）零→跳主体仍返 1；非零→SEH→FUN_6f6715a0→vt+0x180 十参→bit23
/// 环旗对→arg7 门→FUN_6f662cc0(单位,1)→FUN_6f633980→返 1。
fn accept_body(
    unit: u32,
    arg1_ptr: u32,
    arg7: u32,
    arg8: u32,
    arg10: u32,
    arg13: u32,
    locals: &EmitLocals,
    vt: &EmitVt,
    callees: &EmitCallees,
) -> u32 {
    if arg8 != 0 {
        (callees.seh_attach)(unit, SEH_WRAPPER, 0);
        (callees.pre_propagate)(unit);
        let e180 = Emit180 {
            pt_obj: arg1_ptr,
            pt_obj_plus4: arg1_ptr.wrapping_add(4),
            one: ENV_ONE_LITERAL,
            arg10,
            pz: locals.pz,
            cb: EMIT_CB,
            locals: *locals,
            zero: ENV_ZERO_LITERAL,
            zero2: ENV_ZERO_LITERAL,
            arg13,
        };
        (vt.slot_180)(unit, &e180);
        (callees.bit23_set)(unit);
        (callees.flag_wrap)(unit, -1, -1);
        (callees.bit23_clear)(unit);
        if arg7 != 0 {
            (callees.arg7_branch)(unit, 1);
        }
        (callees.tail_call)(unit);
    }
    1
}

// ─────────────────────────
// 臂形态接线（R518 EmitCore 闭包→本件转录）
// ─────────────────────────

/// 臂形态接线（A/B 臂 arg1..arg3=&pt 同址三连推＝EV8 信封钉值语境）：把
/// [`EmitCore`] 闭包输入映射到 [`emit_core`] 显式输入。
pub struct ArmEmitWire<'v, 'c> {
    /// 点对象指针 repr（臂侧 pt_ptr；arg1/arg2/arg3 同址）。
    pub pt_ptr: u32,
    /// 点内存快照（壳③ arg1 对象首 8B 拷源＝pair 内容·arg2/arg3 解引）。
    pub pt_mem: (f32, f32),
    /// 单位虚通道。
    pub vt: &'v EmitVt<'v>,
    /// 直调体。
    pub callees: &'c EmitCallees<'c>,
}

impl ArmEmitWire<'_, '_> {
    /// [`EmitCore::call`] 适配（host=ecx 单位·edx 直穿·pair=壳③栈对·
    /// args=arg2..arg14）。arg2/arg3 同址断言锁 EV8 信封形——越形显式红
    /// （不猜测回退）。
    pub fn call(&self, unit: u32, edx: u32, pair: &[u32; 2], args: &[u32; 13]) -> u32 {
        assert_eq!(
            pair[0],
            self.pt_mem.0.to_bits(),
            "壳③栈对[0]＝点 x 位型（arg1 拷贝源）"
        );
        assert_eq!(
            pair[1],
            self.pt_mem.1.to_bits(),
            "壳③栈对[1]＝点 y 位型（arg1 拷贝源）"
        );
        assert_eq!(
            args[0], self.pt_ptr,
            "arg2=&pt 同址（EV8 信封 arg1..3 同址形）"
        );
        assert_eq!(
            args[1], self.pt_ptr,
            "arg3=&pt 同址（EV8 信封 arg1..3 同址形）"
        );
        let args4_14: [u32; 11] = args[2..13].try_into().expect("arg4..arg14＝11 槽");
        emit_core(
            unit,
            edx,
            self.pt_ptr,
            self.pt_mem,
            self.pt_mem,
            &args4_14,
            self.vt,
            self.callees,
        )
    }
}

/// 接线构造形（调用侧同栈帧两行——闭包变量与 [`EmitCore`] 同生命周期，
/// 不设返回闭包的辅助函数以免 `&局部` 悬垂）：
///
/// ```ignore
/// let call = |h: u32, d: u32, p: &[u32; 2], a: &[u32; 13]| wire.call(h, d, p, a);
/// let out = ability_update_arm_a(&i, wire.pt_ptr, &pt_bits, &EmitCore { call: &call });
/// ```
/// A 臂 edx=candidate 直穿／B 臂 edx=选择器槽值由臂侧传入（R518 承载形）。

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    /// 录谱合成环境：虚通道与直调体逐站录音（站序/信封钉值断言载体）；
    /// 录音通道走 `RefCell` 内录（共享 `&Rec` 下 push 可编译＝破面修复形，
    /// CMDBAR-TESTFIX-W 2026-12-19；通道集合/钉值/断言零改动）。
    #[derive(Default)]
    struct Rec {
        ec_calls: RefCell<Vec<u32>>,
        dc_calls: RefCell<Vec<(u32, DcEnvelope)>>,
        c180_calls: RefCell<Vec<(u32, Emit180)>>,
        seh: RefCell<Vec<(u32, u32, u32)>>,
        pre: RefCell<Vec<u32>>,
        wrap: RefCell<Vec<(u32, i32, i32)>>,
        b7: RefCell<Vec<(u32, u32)>>,
        tail: RefCell<Vec<u32>>,
        bit_set: RefCell<Vec<u32>>,
        bit_clear: RefCell<Vec<u32>>,
    }

    /// 环境展开（调用侧语句宏·闭包局部驻留测试函数帧）：原 `env()` 返回形
    /// 不可编译——返回 `&dyn Fn` 必引函数内闭包临时〔E0515×10〕且闭包借
    /// `dc_ret` 局部〔E0373〕＋共享 `&Rec` 直 push〔E0596×11〕＝lib test
    /// 目标 24 错全落本件（CMDBAR-TESTFIX-W 2026-12-19 修复；录音通道/
    /// 钉值/断言零改动，执行形＝闭包在调用侧逐帧重建）。
    macro_rules! make_env {
        ($vt_name:ident, $callees_name:ident, $rec:expr, $dc_ret:expr) => {
            let slot_ec = |u: u32| -> u32 {
                $rec.ec_calls.borrow_mut().push(u);
                0xa1b2
            };
            let slot_dc = |u: u32, e: &DcEnvelope| -> u32 {
                $rec.dc_calls.borrow_mut().push((u, *e));
                $dc_ret
            };
            let slot_180 = |u: u32, e: &Emit180| -> u32 {
                $rec.c180_calls.borrow_mut().push((u, *e));
                0
            };
            let seh_rec = |u: u32, w: u32, f: u32| {
                $rec.seh.borrow_mut().push((u, w, f));
            };
            let pre_rec = |u: u32| {
                $rec.pre.borrow_mut().push(u);
            };
            let wrap_rec = |u: u32, a: i32, b: i32| {
                $rec.wrap.borrow_mut().push((u, a, b));
            };
            let b7_rec = |u: u32, v: u32| {
                $rec.b7.borrow_mut().push((u, v));
            };
            let tail_rec = |u: u32| {
                $rec.tail.borrow_mut().push(u);
            };
            let bset_rec = |u: u32| {
                $rec.bit_set.borrow_mut().push(u);
            };
            let bclr_rec = |u: u32| {
                $rec.bit_clear.borrow_mut().push(u);
            };
            let $vt_name = EmitVt {
                slot_ec: &slot_ec,
                slot_dc: &slot_dc,
                slot_180: &slot_180,
            };
            let $callees_name = EmitCallees {
                seh_attach: &seh_rec,
                pre_propagate: &pre_rec,
                flag_wrap: &wrap_rec,
                arg7_branch: &b7_rec,
                tail_call: &tail_rec,
                bit23_set: &bset_rec,
                bit23_clear: &bclr_rec,
            };
        };
    }

    /// 向量 H（全等安静返 0）：src==dst 位级＋arg5==arg6→vt+0xdc 恰 1 次·
    /// 返 0（站 0x6f3dc5b7 je 0x6f3dc606）。
    #[test]
    fn h_equal_z_equal_quiet_zero() {
        let rec = Rec::default();
        make_env!(vt, callees, &rec, 0);
        let args: [u32; 11] = [0, 64, 64, 0, 0, 1, 1, 1, 0, 2, 4];
        let r = emit_core(
            0x55,
            0x77,
            0x10,
            (12.0, -8.0),
            (12.0, -8.0),
            &args,
            &vt,
            &callees,
        );
        assert_eq!(r, 0, "全等→安静返 0");
        assert_eq!(
            rec.dc_calls.borrow().len(),
            1,
            "vt+0xdc 恰 1 次（无第二阶段）"
        );
        assert!(rec.c180_calls.borrow().is_empty(), "安静返 0 无 vt+0x180");
        let e = rec.dc_calls.borrow()[0].1;
        assert_eq!(e.pt_obj, 0x10, "p1=arg1 透传");
        assert_eq!(e.arg9_rewritten, 0x14, "p2=arg1+4（改写值精化）");
        assert_eq!(e.z, 64, "p4=arg5（第一信封）");
        assert_eq!(e.cb, EMIT_CB);
        assert_eq!(e.tail, 4, "兜底＝arg14=4（arg13=2≠−1·arg14≠−1）");
        assert_eq!(
            e.locals,
            EmitLocals {
                edx_in: 0x77,
                vt_ec_ret: 0xa1b2,
                px: 12.0,
                py: -8.0,
                pz: 64,
                flag: 1
            },
            "六 dword 局部（旗=arg7∨arg9=1·vt_ec=vt+0xec 返回）"
        );
    }

    /// 向量 B（z 不等改写）：src==dst＋arg5≠arg6→改写（pz=arg6）→第二信封
    /// p4=arg6→仍拒→返 0·vt+0xdc 恰 2 次。
    #[test]
    fn b_z_unequal_rewrite_two_dc() {
        let rec = Rec::default();
        make_env!(vt, callees, &rec, 0);
        let args: [u32; 11] = [0, 96, 0, 0, 0, 1, 1, 1, 0, (-1i32) as u32, 0xbeef];
        let r = emit_core(
            0x55,
            0x77,
            0x10,
            (12.0, -8.0),
            (12.0, -8.0),
            &args,
            &vt,
            &callees,
        );
        assert_eq!(r, 0, "两试零收→返 0");
        assert_eq!(rec.dc_calls.borrow().len(), 2, "vt+0xdc 两阶段");
        let e2 = rec.dc_calls.borrow()[1].1;
        assert_eq!(e2.z, 0, "第二信封 p4=arg6（edx 覆写精化）");
        assert_eq!(e2.locals.pz, 0, "改写后 locals.pz=arg6");
        assert_eq!(e2.arg9_rewritten, 0x14, "p2 两信封同（改写后栈槽）");
        assert_eq!(e2.tail, 0, "arg13=−1→兜底短路 0（arg14 值不参与）");
    }

    /// 向量 D（NaN 无序路由）：src.x=NaN→x 无序→改写（跳 y/z 比较）·
    /// arg5==arg6 也不安静返 0。
    #[test]
    fn d_nan_unordered_routes_rewrite() {
        let rec = Rec::default();
        make_env!(vt, callees, &rec, 0);
        let args: [u32; 11] = [0, 64, 64, 0, 0, 1, 1, 1, 0, 2, 4];
        let r = emit_core(
            0x55,
            0x77,
            0x10,
            (f32::NAN, -8.0),
            (12.0, -8.0),
            &args,
            &vt,
            &callees,
        );
        assert_eq!(r, 0, "NaN→改写→两试零收返 0（无序不经 z 相等门）");
        assert_eq!(rec.dc_calls.borrow().len(), 2, "vt+0xdc 恰 2 次（jp 路由）");
    }

    /// 向量 C（接受支全形·B 臂语境 arg8=1）：第一次过→SEH→pre→vt+0x180
    /// 十参→bit23 对→arg7=0 跳 662cc0→tail→返 1。
    #[test]
    fn c_accept_full_body_arg8_one() {
        let rec = Rec::default();
        make_env!(vt, callees, &rec, 1);
        let args: [u32; 11] = [0, 96, 0, 0, 1, 1, 1, 1, 0, (-1i32) as u32, 0];
        let r = emit_core(
            0x55,
            0x77,
            0x10,
            (12.0, -8.0),
            (12.0, -8.0),
            &args,
            &vt,
            &callees,
        );
        assert_eq!(r, 1, "返 1（接受）");
        assert_eq!(rec.dc_calls.borrow().len(), 1, "第一次过无第二阶段");
        assert_eq!(
            *rec.seh.borrow(),
            vec![(0x55, SEH_WRAPPER, 0)],
            "SEH(单位,0x6f40e800,0)"
        );
        assert_eq!(*rec.pre.borrow(), vec![0x55], "FUN_6f6715a0(单位)");
        assert_eq!(rec.c180_calls.borrow().len(), 1, "vt+0x180 恰 1");
        let e = rec.c180_calls.borrow()[0].1;
        assert_eq!(e.pt_obj, 0x10, "p1=arg1");
        assert_eq!(e.pt_obj_plus4, 0x14, "p2=arg1+4（lea [edi+4]）");
        assert_eq!(e.one, 1, "p3=1");
        assert_eq!(e.arg10, 1, "p4=arg10");
        assert_eq!(e.pz, 96, "p5=locals.pz（未改写=arg5）");
        assert_eq!(e.cb, EMIT_CB, "p6=cb");
        assert_eq!(e.zero, 0, "p8=0");
        assert_eq!(e.zero2, 0, "p9=0（双 0 push）");
        assert_eq!(e.arg13, (-1i32) as u32, "p10=arg13");
        assert_eq!(*rec.bit_set.borrow(), vec![0x55], "bit23 置");
        assert_eq!(
            *rec.wrap.borrow(),
            vec![(0x55, -1, -1)],
            "FUN_6f6338e0(单位,-1,-1)"
        );
        assert_eq!(*rec.bit_clear.borrow(), vec![0x55], "bit23 清（环旗对）");
        assert!(rec.b7.borrow().is_empty(), "arg7=0→跳 FUN_6f662cc0");
        assert_eq!(*rec.tail.borrow(), vec![0x55], "FUN_6f633980(单位)");
    }

    /// 向量 G（arg8 门精化）：arg8=0→主体全跳仍返 1（A 臂语境 arg8=0）。
    #[test]
    fn g_arg8_zero_skips_body_still_one() {
        let rec = Rec::default();
        make_env!(vt, callees, &rec, 1);
        let args: [u32; 11] = [0, 64, 64, 0, 0, 1, 1, 1, 0, 2, 4];
        let r = emit_core(
            0x55,
            0x77,
            0x10,
            (12.0, -8.0),
            (12.0, -8.0),
            &args,
            &vt,
            &callees,
        );
        assert_eq!(r, 1, "arg8=0→跳主体仍返 1");
        assert!(rec.seh.borrow().is_empty(), "无 SEH");
        assert!(rec.c180_calls.borrow().is_empty(), "无 vt+0x180");
        assert!(
            rec.bit_set.borrow().is_empty() && rec.bit_clear.borrow().is_empty(),
            "无 bit23 对"
        );
        assert!(rec.tail.borrow().is_empty(), "无尾调");
    }

    /// 向量 arg7 支：arg8=1＋arg7=1→FUN_6f662cc0(单位,1) 站在 bit23 对后·
    /// tail 前。
    #[test]
    fn arg7_branch_calls_662cc0() {
        let rec = Rec::default();
        make_env!(vt, callees, &rec, 1);
        let args: [u32; 11] = [0, 64, 64, 1, 1, 1, 1, 1, 0, 2, 4];
        let r = emit_core(
            0x55,
            0x77,
            0x10,
            (12.0, -8.0),
            (12.0, -8.0),
            &args,
            &vt,
            &callees,
        );
        assert_eq!(r, 1);
        assert_eq!(
            *rec.b7.borrow(),
            vec![(0x55, 1)],
            "arg7≠0→FUN_6f662cc0(单位,1)"
        );
    }

    /// 兜底矩阵三行：arg13=−1→0／arg13≠−1∧arg14=−1→0x20／全非−1→arg14。
    #[test]
    fn tail_fallback_matrix() {
        let m1 = (-1i32) as u32;
        assert_eq!(tail_fallback(m1, 0xbeef), 0, "arg13=−1→0 短路");
        assert_eq!(tail_fallback(2, m1), TAIL_FALLBACK_ALT, "arg14=−1→0x20");
        assert_eq!(tail_fallback(2, 4), 4, "全非−1→arg14 原值");
        assert_eq!(TAIL_FALLBACK_ALT, 0x20, "0x20 字面（站 mov 0x20）");
    }

    /// 旗矩阵三行：arg7≠0 短路 1／arg9≠0→1／双零→0（前置门读原值·改写
    /// 前站）。
    #[test]
    fn flag_matrix() {
        let rec = Rec::default();
        make_env!(vt, callees, &rec, 0);
        let base: [u32; 11] = [0, 64, 64, 0, 0, 1, 1, 1, 0, 2, 4];
        let mut a7 = base;
        a7[3] = 1;
        a7[5] = 0;
        emit_core(0x55, 0, 0x10, (1.0, 1.0), (1.0, 1.0), &a7, &vt, &callees);
        assert_eq!(rec.dc_calls.borrow()[0].1.locals.flag, 1, "arg7≠0 短路旗 1");
        rec.dc_calls.borrow_mut().clear();
        emit_core(0x55, 0, 0x10, (1.0, 1.0), (1.0, 1.0), &base, &vt, &callees);
        assert_eq!(
            rec.dc_calls.borrow()[0].1.locals.flag,
            1,
            "arg7=0·arg9=1→旗 1"
        );
        let mut none = base;
        none[3] = 0;
        none[5] = 0;
        rec.dc_calls.borrow_mut().clear();
        emit_core(0x55, 0, 0x10, (1.0, 1.0), (1.0, 1.0), &none, &vt, &callees);
        assert_eq!(
            rec.dc_calls.borrow()[0].1.locals.flag,
            0,
            "arg7=arg9=0→旗 0"
        );
    }

    /// 接线层端到端：ArmEmitWire→EmitCore→A 臂（R518 承载）——壳③栈对/
    /// 同址断言＋A 臂信封语境（arg8=0）接受返 1。
    #[test]
    fn wire_end_to_end_arm_a() {
        use crate::game_hud::cmdbar_emit_chain::{ability_update_arm_a, ArmAInputs, ArmExit};
        let rec = Rec::default();
        make_env!(vt, callees, &rec, 1);
        let pt_bits = [12.0f32.to_bits(), (-8.0f32).to_bits()];
        let wire = ArmEmitWire {
            pt_ptr: 0x10,
            pt_mem: (12.0, -8.0),
            vt: &vt,
            callees: &callees,
        };
        let call = |h: u32, d: u32, p: &[u32; 2], a: &[u32; 13]| wire.call(h, d, p, a);
        let i = ArmAInputs {
            candidate: 0x44,
            slot_host: 0x55,
            host_fallback: 0x99,
            gate_in: 0,
            host_pos: (12.0, -8.0),
            getter1: 0x44,
            getter2: 0x22,
            pred_of: &|v| if v == 0x22 { 2 } else { 7 },
            host_type: 2,
            terrain_height: 64.0,
            read_gate_ok: true,
            dirty: 0,
            area: 2.5,
        };
        let out = ability_update_arm_a(&i, 0x10, &pt_bits, &EmitCore { call: &call });
        assert_eq!(out.exit, ArmExit::AppliedAccepted, "A 臂端到端接受");
        assert_eq!(rec.dc_calls.borrow().len(), 1);
        let e = rec.dc_calls.borrow()[0].1;
        assert_eq!(e.pt_obj, 0x10, "接线 arg1=pt_ptr");
        assert_eq!(e.arg9_rewritten, 0x14, "接线 arg9 改写=pt_ptr+4");
        assert_eq!(e.z, 64.0f32.to_bits(), "A 臂 p4=高度位型");
        assert_eq!(e.tail, ARM_A_TAIL_LITERAL, "A 臂 arg14=4 字面→兜底 4");
        assert_eq!(
            e.locals.edx_in, 0x44,
            "A 臂 edx=candidate 直穿（locals+0x00）"
        );
        assert_eq!(e.locals.pz, 64.0f32.to_bits(), "locals.pz=arg5 高度");
        assert_eq!(
            e.arg13,
            soft_area(),
            "arg13=面积截断（soft_f32_to_i32 臂侧）"
        );
        assert_eq!(rec.seh.borrow().len(), 0, "A 臂 arg8=0→主体跳（精化）");
    }

    fn soft_area() -> u32 {
        crate::math::softfloat::soft_f32_to_i32(2.5) as u32
    }
}
