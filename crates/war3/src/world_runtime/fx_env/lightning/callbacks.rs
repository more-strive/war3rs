//! 闪电管理器·时间/朝向基体与变换/挂接 CB 站表（`FUN_6f66ed10` 等体界锚；
//! 2026-12-11 自 `lightning.rs` 外移）。

use super::*;

/// 时间/朝向基体 `FUN_6f66ed10`（160B [0x6f66ed10,0x6f66edb0)）：读 `[ctx+0x230]/
/// +0x234/+0x238/+0x23c` 四 dword（其中 **+0x234 经 `xor 0x80000000` 符号位翻转**
/// 后作第二分量）→ FUN_6f61be20/FUN_6f46f440（朝向/帧选择链）→ 三 float 写出参。
pub const FN_CB_TIMEBASE_BODY: u32 = 0x6f66_ed10;
/// 四域读站（EV7 §3.2 逐 pin）。
pub const ST_CB_TQ_230: u32 = 0x6f66_ed20;
pub const ST_CB_TQ_234: u32 = 0x6f66_ed26;
pub const ST_CB_TQ_238: u32 = 0x6f66_ed38;
pub const ST_CB_TQ_23C: u32 = 0x6f66_ed43;
/// 符号位翻转站 `0x6f66ed2c`（[3500000080] `xor eax,0x80000000`）。
pub const ST_CB_TQ_XOR_SIGN: u32 = 0x6f66_ed2c;
/// 时间基体朝向/帧选择链两 callee（业务名＝EV7 §H4 沿留，登记不越证）。
pub const FN_CB_TIMEBASE_CALL_A: u32 = 0x6f61_be20;
pub const FN_CB_TIMEBASE_CALL_B: u32 = 0x6f46_f440;
/// 快路三全局捏合址（EV7 §3.7 发现面＋**E13aq/EV8 §9 收窄定谳**：`.data` 虚拟大小
/// 0xa163c > 原始 0x5f000、原始数据止于 VA 0x6fbb8000，两址落其后＝PE 节语义装载
/// 零填充⇒**静态初值＝0x00000000（float 0.0f），非运行期未知量**；全 .text 只读
/// 三通道〔Ghidra xrefs 写 0＋字节级直接写/RMW 指令型 0＋寄存器回写 0〕）。
pub const ADDR_CB_FASTPATH_G1: u32 = 0x6fbb_81d4;
pub const ADDR_CB_FASTPATH_G2: u32 = 0x6fbb_81d8;
/// 第一变换体 `FUN_6f8826f0`（分支站 `cmp [ebp+0xc],0`；第 3 栈参==0 时）：
/// `call 0x6f773db0`（向量取负）→`call FUN_6f054150`（四元数旋转）→FUN_6f0527e0
/// 五连（矩阵列装配）→出 3×3 旋转阵。
pub const FN_CB_XFORM1_BODY: u32 = 0x6f88_26f0;
pub const ST_CB_XF1_BRANCH: u32 = 0x6f88_26f9;
pub const ST_CB_XF1_JNE: u32 = 0x6f88_2719;
pub const FN_CB_XFORM1_NEGATE: u32 = 0x6f77_3db0;
pub const ST_CB_XF1_NEG_CALL: u32 = 0x6f88_271e;
pub const FN_CB_XFORM1_QUAT: u32 = 0x6f05_4150;
pub const ST_CB_XF1_QUAT_CALL: u32 = 0x6f88_2732;
/// 第二变换体 `FUN_6f4df530`（矩阵合成）：依次读 0x20/0x14/0x08/0x1c/0x10/0x04/
/// 0x18/0x0c 八域→逐对 [`FN_CB_MATRIX_COL_ASSEMBLE`]→[`FN_CB_SOFTADD`] 两两软加→
/// 8×3 阵装配（旋转×平移复合）。
pub const FN_CB_XFORM2_BODY: u32 = 0x6f4d_f530;
pub const ST_CB_BD_ROW1: u32 = 0x6f4d_f599;
pub const ST_CB_BD_ROW2: u32 = 0x6f4d_f5c8;
/// 矩阵列装配原语 `FUN_6f0527e0`（逐对装配；EV7 §3.3/§3.4 站序 callee）。
pub const FN_CB_MATRIX_COL_ASSEMBLE: u32 = 0x6f05_27e0;
/// 软加原语 `FUN_6f0529d0`（快路三站＋第二变换体两两软加共用）。
pub const FN_CB_SOFTADD: u32 = 0x6f05_29d0;
/// 附着点体 `FUN_6f669be0`（186B [..,0x6f669c9a)）：`call [ctx vt+0xb8]`→
/// [`FN_CB_ENDPOINT_HELPER_B`]（附着点默认体）→三 float 写 [esi..+8]→若第三参非零：
/// `call [ctx vt+0xe4]`（slot57 速度）→`fstp [esi+8]`（x87 出参存 z）→
/// `test [ctx+0x20],0x1000`→三轴软加世界偏移常量。
pub const FN_CB_ATTACH_BODY: u32 = 0x6f66_9be0;
pub const ST_CB_AT_B8: u32 = 0x6f66_9bf1;
pub const ST_CB_AT_DEFAULT_CALL: u32 = 0x6f66_9bf9;
/// 速度域读站 `0x6f669c33`（[8b80e4000000] `mov eax,[eax+0xe4]`＝CUnit slot57）。
pub const ST_CB_AT_SPEED_READ: u32 = 0x6f66_9c33;
pub const ST_CB_AT_SPEED_CALL: u32 = 0x6f66_9c48;
/// x87 z 出参站 `0x6f669c4a`（[d95e08] `fstp [esi+8]`）。
pub const ST_CB_AT_FSTP_Z: u32 = 0x6f66_9c4a;
/// 世界偏移旗门站 `0x6f669c4d`（[f7472000100000] `test [ecx+0x20],0x1000`）。
pub const ST_CB_AT_FLAG_TEST: u32 = 0x6f66_9c4d;
/// 世界偏移常量三址（EV7 §3.5 三轴软加 0x6f0529d0 实参域）。
pub const ADDR_CB_WORLD_OFFSET_XYZ: (u32, u32, u32) = (0x6fbe_c4c0, 0x6fbe_c4c4, 0x6fbe_c4c8);
/// 附着点默认体 `FUN_6f03b720`（40B）：清 [esi+0..8]→call FUN_6f03d790（位置提供者
/// 链）→ret 4（＝[`FN_CB_ENDPOINT_HELPER_B`] 同体，EV7 §3.6 复核）。
pub const FN_CB_ATTACH_DEFAULT_BODY: u32 = 0x6f03_b720;
pub const ST_CB_AP_ZERO: u32 = 0x6f03_b728;
pub const ST_CB_AP_CALL: u32 = 0x6f03_b73c;

/// **E13af 运行期未证边界四点（UNPROVEN 显式声明，不越证）**（EV7 §3.7 发现面＋
/// **E13aq/EV8 §9 对 ①②收窄定谳**）：① [`ADDR_CB_FASTPATH_G1`]/[`ADDR_CB_FASTPATH_G2`]
/// **装载初值＝0.0f**（PE 零填充，静态可证——原「静态初值不可读」读法收窄）；
/// ② 全 .text **只读三通道定谳**（原「零条直接写」单通道升级为三通道闭）；③
/// [`FN_UNIT_POSITION_PROVIDER`] `lea eax,[ecx+0x164]` 返回成员地址，运行期取值
/// 未证；④ 三变换体（[`FN_CB_XFORM1_BODY`]/[`FN_CB_XFORM2_BODY`]/[`FN_CB_ATTACH_BODY`]）
/// 的数值正确性仅静态转录，运行期行为未证。
pub const CB_FASTPATH_UNPROVEN_NOTES: [&str; 4] = [
    "[0x6fbb81d4]/[0x6fbb81d8] 装载初值＝0.0f（.data 原始数据止于 VA 0x6fbb8000，两址落零填充域＝PE 节语义静态可证，E13aq/EV8 §9 收窄）",
    "全 .text 只读三通道定谳（Ghidra xrefs 写 0＝3653/442 站＋字节级直接写/RMW 指令型 0＋寄存器回写 0；写判定按操作数位置法，capstone5 fstp/movq 目的操作数误报只读勘正）；取址传参后被调方是否回写＝沿留",
    "FUN_6f668da0（槽46 位置提供者）lea eax,[ecx+0x164] 返回成员地址，运行期取值未证",
    "四元数/矩阵三体（6f8826f0/6f4df530/6f669be0）数值正确性仅静态转录，运行期行为未证",
];

/// resolver 站 edx 源行（EV5 §5.2：16 站 mov edx,imm32／xor edx,edx 字节钉对合）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StripCallbackTargetRow {
    /// resolver 安装站（mov/xor 后继站址）。
    pub station: u32,
    /// edx 源＝回调目标体（0＝NULL 直通）。
    pub target: u32,
}

/// 16 站回调目标表（EV5 §5.2；目标集计数＝[`FN_STRIP_CALLBACK_MAIN`]×6／
/// [`STRIP_CALLBACK_TARGET_NULL`]×8／[`FN_STRIP_CALLBACK_B`]×1／
/// [`FN_STRIP_CALLBACK_C`]×1 合计 16＝回调唯一目标集；签名 (ecx=ctx 对象,
/// edx=&start 12B 出参,栈=&end 12B 出参)＝逐帧对象位置供给变换）。
pub const STRIP_CALLBACK_TARGET_STATIONS: [StripCallbackTargetRow; 16] = [
    StripCallbackTargetRow {
        station: 0x6f4cb_350,
        target: 0x6f6b_7310,
    },
    StripCallbackTargetRow {
        station: 0x6f4d_288c,
        target: STRIP_CALLBACK_TARGET_NULL,
    },
    StripCallbackTargetRow {
        station: 0x6f503_c40,
        target: 0x6f6b_7310,
    },
    StripCallbackTargetRow {
        station: 0x6f508_e2c,
        target: STRIP_CALLBACK_TARGET_NULL,
    },
    StripCallbackTargetRow {
        station: 0x6f5d_6ad3,
        target: 0x6f6b_7310,
    },
    StripCallbackTargetRow {
        station: 0x6f5d_6af0,
        target: 0x6f6b_7310,
    },
    StripCallbackTargetRow {
        station: 0x6f5d_c22f,
        target: STRIP_CALLBACK_TARGET_NULL,
    },
    StripCallbackTargetRow {
        station: 0x6f5d_c24c,
        target: STRIP_CALLBACK_TARGET_NULL,
    },
    StripCallbackTargetRow {
        station: 0x6f629_aa0,
        target: 0x6f624_6f0,
    },
    StripCallbackTargetRow {
        station: 0x6f629_ac0,
        target: 0x6f6b_7310,
    },
    StripCallbackTargetRow {
        station: 0x6f629_ae3,
        target: 0x6f624_870,
    },
    StripCallbackTargetRow {
        station: 0x6f62f_51c,
        target: STRIP_CALLBACK_TARGET_NULL,
    },
    StripCallbackTargetRow {
        station: 0x6f62f_53c,
        target: STRIP_CALLBACK_TARGET_NULL,
    },
    StripCallbackTargetRow {
        station: 0x6f62f_55f,
        target: STRIP_CALLBACK_TARGET_NULL,
    },
    StripCallbackTargetRow {
        station: 0x6f6b_8470,
        target: 0x6f6b_7310,
    },
    StripCallbackTargetRow {
        station: 0x6f6b_9a5c,
        target: STRIP_CALLBACK_TARGET_NULL,
    },
];

/// resolver 安装宿主行（EV5 §6.1：宿主界/E8 caller=0/串锚机械面；两级表＝安装宿主
/// ＋含宿主。**E13z/EV6 §C**＝`family` 列补定名）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResolverHostRow {
    /// 安装宿主入口。
    pub host: u32,
    /// 宿主内安装站（＝[`STRIP_CALLBACK_TARGET_STATIONS`] 对应行）。
    pub station: u32,
    /// 含宿主界注记（零串锚宿主＝域归类登记不越证，上游归属归对象域取证窗）。
    pub note: &'static str,
    /// **安装父类 RTTI 族名**（EV6 §C 全表定名；＝[`RESOLVER_HOST_FAMILIES`] 行 `rtti`）。
    pub family: &'static str,
}
