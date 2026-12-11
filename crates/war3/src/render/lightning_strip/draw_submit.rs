//! 闪电条带·E13s 35b0(ret 0x2c)→5bc0(ret 0x34) 栈参通路逐字节（SPLAT-STRIP-EV5 §B；
//! 2026-12-11 自 `lightning_strip.rs` 外移）。

// ── E13s 35b0(ret 0x2c)→5bc0(ret 0x34) 栈参通路逐字节（SPLAT-STRIP-EV5 §B；
//    登记面注记，产品设备带不建模） ──

/// 条带体绘制提交调用站 `0x6f87b0b5`（`e8f68486ff` call [`FN_DRAW_SUBMIT_WRAPPER`]；
/// 前序＝b093 call vt+0x60 wrapper→b098 `mov edx,[esi+0x60]`→b09b `mov ecx,[esi+0x5c]`
/// →11 push 序 b09e..b0b3＝[`STRIP_BODY_STATIONS`] seq 对合）。
pub const ST_DRAW_CALL_SITE: u32 = 0x6f87_b0b5;
/// wrapper 提交计数器自增站 `0x6f0e35b6`（`ff053c54bc6f` inc [0x6fbc543c]＝
/// [`ADDR_SUBMIT_COUNTER_A`]；对合自减方 FUN_6f0e3670＝EV3 双计数器谱）。
pub const ST_WRAPPER_COUNTER_INC: u32 = 0x6f0e_35b6;
/// wrapper 清栈尾站 `0x6f0e3637`（`c22c00` ret 0x2c＝11 栈参）。
pub const ST_WRAPPER_RET_2C: u32 = 0x6f0e_3637;
/// 基类绘制提交计数体 `FUN_6f0e5bc0`（13B [0x6f0e5bc0,0x6f0e5bcd)：`mov eax,[ebp+8]`
/// →[`ST_BASE_BODY_COUNTER_ADD`]→[`ST_BASE_BODY_RET_34`]＝只消费首栈参累加
/// [dev+0x5c]＝**绘制提交量累计**（**E13x/EV6 §A 读方链定谳**＝写站全设备带恰两件
/// {本站 0x6f0e5bc6＋[`ST_BASE_BODY_SECOND_ACC_ADD`]}，读方＝滚动体快照窗索引 2
/// [`FRAME_STAT_SNAPSHOT_INDEX_DRAW_SUBMIT`] 且 **E8 全 .text 零业务读方**⇒累计值
/// 生命周期＝单帧、引擎内部累计无静态消费者；产品设备带不建模＝登记面），其余 12 参
/// 原样上抛）。
pub const FN_DRAW_SUBMIT_BASE_BODY: u32 = 0x6f0e_5bc0;
/// 基类体累加站 `0x6f0e5bc6`（`01415c` add [ecx+0x5c],eax；[dev+0x5c]＝设备域累计域）。
pub const ST_BASE_BODY_COUNTER_ADD: u32 = 0x6f0e_5bc6;
/// 基类体清栈尾站 `0x6f0e5bca`（`c23400` ret 0x34＝13 栈参＝fastcall 两参上抛＋
/// 11 栈参平移）。
pub const ST_BASE_BODY_RET_34: u32 = 0x6f0e_5bca;
/// D3d 覆写体先调基站 `0x6f0eeab0`（`e80b71ffff` call 0x6f0e5bc0；∈FUN_6f0eea50
/// SEH 帧＋13 参重推后；后随实参镜像 DAT_6fbc5ea0..＝EV4 §3.4 对合）。
pub const ST_D3D_CALL_BASE_BODY: u32 = 0x6f0e_eab0;
/// GL 覆写体先调基站 `0x6f0f17d1`（`e8ea43ffff` call 0x6f0e5bc0；∈FUN_6f0f17a0；
/// 后随增容门 [dev+0xb88]<arg0→FUN_6f0d3620×2＝EV4 §3.4 对合）。
pub const ST_GL_CALL_BASE_BODY: u32 = 0x6f0f_17d1;

/// 条带体调用点 11 栈参表（EV5 §2.1；callee/wrapper 入口侧视角 [ebp+0x08..0x30]
/// ＝a1..a11，低址→高址＝push 逆序；push 执行序 b09e..b0b3 逆读）。
pub const DRAW_SUBMIT_CALL_ARGS: [(u32, &'static str); 11] = [
    (0x08, "0xc"),
    (0x0c, "0"),
    (0x10, "0"),
    (0x14, "0"),
    (0x18, "0"),
    (0x1c, "0"),
    (0x20, "0"),
    (0x24, "[esi+0x6c]"),
    (0x28, "8"),
    (0x2c, "0"),
    (0x30, "0"),
];
/// wrapper 零归一五对（EV5 §2.2 cmove 字节钉转录：guard==0 ⇒ 值←0；站对＝
/// 35c4/35c8・35ce/35da・35dd/35eb・35f6/35f8・3600/3602）。
pub const DRAW_SUBMIT_ZERO_NORM_PAIRS: [(u32, u32); 5] = [
    (0x0c, 0x10), // a2==0 ⇒ a3←0
    (0x14, 0x18), // a4==0 ⇒ a5←0
    (0x1c, 0x20), // a6==0 ⇒ a7←0
    (0x24, 0x28), // a8==0 ⇒ a9←0（esi 载体）
    (0x2c, 0x30), // a10==0 ⇒ a11←0（ecx 载体）
];
/// callee 13 栈参映射（EV5 §2.3）：入口 ecx=[esi+0x5c]→callee [ebp+0x8]／入口
/// edx=[esi+0x60]→[ebp+0xc]／a1..a11 平移。**a11′=[ebp+0x38] 端点勘正候选**＝摘要/
/// 详情档端点写「a11′→[ebp+0x34]」，机械推导双约束（13 push 执行序 cdecl 末 push
/// ＝最低址＋ret 0x34=52B=13 dword 清栈）定 a11′=[ebp+0x38]（归 EV5 归属窗；
/// 「读法以字节为准」W44 修正表先例）。
pub const DRAW_SUBMIT_CALLEE_MAP: [(u32, &'static str); 13] = [
    (0x08, "入口 ecx=[esi+0x5c]"),
    (0x0c, "入口 edx=[esi+0x60]"),
    (0x10, "a1=0xc"),
    (0x14, "a2"),
    (0x18, "a3′"),
    (0x1c, "a4"),
    (0x20, "a5′"),
    (0x24, "a6"),
    (0x28, "a7′"),
    (0x2c, "a8"),
    (0x30, "a9′"),
    (0x34, "a10"),
    (0x38, "a11′"),
];
/// wrapper 零归一五对转录（EV5 §2.2 cmove 语义）：guard（a2/a4/a6/a8/a10）==0 ⇒
/// 对应值（a3/a5/a7/a9/a11）←0，a1 恒透传。设备域登记面转录（产品不接线＝wrapper
/// 属设备带 vt+0x68 派发域，[`draw_submit_arg_zero_norm`] 仅作位型对拍载体）。
pub fn draw_submit_arg_zero_norm(args: &mut [u32; 11]) {
    for &(guard, value) in &DRAW_SUBMIT_ZERO_NORM_PAIRS {
        let g = ((guard - 0x8) / 4) as usize;
        let v = ((value - 0x8) / 4) as usize;
        if args[g] == 0 {
            args[v] = 0;
        }
    }
}
