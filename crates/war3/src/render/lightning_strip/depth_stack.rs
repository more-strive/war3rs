//! 闪电条带·E13j 状态带 callee op 谱＋E13u 深度栈压栈/弹回体与 caller 全谱
//! （SPLAT-STRIP-EV3 §E／EV5 §D；2026-12-11 自 `lightning_strip.rs` 外移）。

// ── E13j 状态带 callee op 谱（SPLAT-STRIP-EV3 §E；GL 面归设备带 E-0254 不接线） ──

/// 设备单例 `[0x6fbc5420]`（状态带 wrapper 统一形「push 实参→mov ecx,[singleton]→
/// 直呼/派发→ret」）。
pub const ADDR_DEVICE_SINGLETON: u32 = 0x6fbc_5420;
/// 双提交计数器：A=`[0x6fbc543c]`（FUN_6f0e35b0 自增／FUN_6f0e3670 自减）／
/// B=`[0x6fbc5440]`（FUN_6f0e3550 自增／FUN_6f0e3640 自减；FUN_6f0e3540 无计数器站
/// ＝逐字节钉勘正）。
pub const ADDR_SUBMIT_COUNTER_A: u32 = 0x6fbc_543c;
pub const ADDR_SUBMIT_COUNTER_B: u32 = 0x6fbc_5440;
/// 前段直呼保存体三件（EV3 §E）：FUN_6f0e73c0＝基 B 保存（ctx+0x16c/17c/18c 三
/// movdqu→[ebp+8] 48B，ret 4）／FUN_6f0e7340＝基 A 保存（ctx+0x13c/14c/15c；首 46B，
/// 邻接 FUN_6f0e7370 六 dword getter 独立体不属本链）／FUN_6f0e7260＝矩阵槽带保存
/// （arg1=idx `shl eax,6`＝idx·64B 步长，ctx+0x1a4+idx·0x40..+0x1dc 12 浮点→
/// [ebp+0xc]，ret 8）。
pub const FN_BASE_B_SAVE_BODY: u32 = 0x6f0e_73c0;
pub const FN_BASE_A_SAVE_BODY: u32 = 0x6f0e_7340;
pub const FN_BAND_SAVE_BODY: u32 = 0x6f0e_7260;
/// 设备矩阵槽带谱（EV3 §E 新录：**0x40B/槽，基址 ctx+0x1a4**）。
pub const DEVICE_MATRIX_BAND_BASE_OFF: u32 = 0x1a4;
pub const DEVICE_MATRIX_BAND_STRIDE: u32 = 0x40;
/// 通道缓存值设定核 `FUN_6f0e6530`（ctx+0x52c 缓存表基、esi=通道×5＝20B/通道条目、
/// 等值跳过；变更→[`FN_DIRTY_PENDING_ENQUEUE`]）。
pub const DEVICE_CHANNEL_CACHE_OFF: u32 = 0x52c;
pub const FN_CHANNEL_CACHE_SET: u32 = 0x6f0e_6530;
/// 脏标记＋延迟待提交队列体 `FUN_6f0e53e0`（EV4 §4.2 re-pin：体 [0x6f0e53e0,
/// 0x6f0e54e2) 258B＝脏位门→通道 push→脏位置 1→同深度去重门→值队列 20B push→
/// 条目 +0x10 入队深度←[dev+0x18]（站 [`ST_ENQUEUE_VALQUEUE_DEPTH_WRITE`]＝EV5 §D
/// 站归属勘正）；每帧冲刷体＝[`FN_PENDING_FLUSH_BODY`] EV4 §D 已转录）。
pub const FN_DIRTY_PENDING_ENQUEUE: u32 = 0x6f0e_53e0;
/// 状态弹回遍历体 `FUN_6f0e6250`（373B [0x6f0e6250,0x6f0e63c5)；FUN_6f0e36c0 尾跳
/// 目标；**E13u/EV5 §4.1 定谳＝值队列消费方**）：[dev+0x18] 深度读出
/// [`ST_DEPTH_POP_DEPTH_READ`]→栈顶标记 [`ST_DEPTH_POP_TOP_READ`]（＝保存的值队列
/// 计数）→值队列 [dev+0x0c] **逆序回放至标记**（20B 条目 {+0 通道,+4 12B 保存值,
/// +0x10 入队深度}；条目 +0x10 门≠0 跳过）→通道缓存 [dev+0x52c+ch×0x14] 值/深度
/// 回写（movq+mov，[`ST_DEPTH_POP_CACHE_WRITEBACK`]）＋脏位复置 [entry+0x10]=1
/// （[`ST_DEPTH_POP_DIRTY_RESET`]）＋通道再入队（[dev+0x24] 通道队列 push，
/// granularity [dev+0x30] 对齐 [`ST_DEPTH_POP_GRAIN_ALIGN`]）→后续冲刷
/// [`FN_PENDING_FLUSH_BODY`] 再施加＝**状态弹回复原闭环**（EV3 §E「b0cf 弹回复原」
/// 真身）；深度出界尾段＝容器增容 4c00/5c60 后 [dev+0x18]←esi＝深度递减站
/// [`ST_DEPTH_POP_DEC`]。
pub const FN_STATE_POP_BODY: u32 = 0x6f0e_6250;
/// 设备域容器尾插体 `FUN_6f0e63d0`（77B [0x6f0e63d0,0x6f0e641d)；FUN_6f0e36d0 尾跳
/// 目标；**E13u＝深度压栈体（递增方）**）：`ebx=[ecx+8]`＝[dev+0x8] 值队列计数＝
/// 压入标记（[`ST_DEPTH_PUSH_MARK_LOAD`]）→深度栈容器 [dev+0x14]{+0x14 cap,
/// +0x18 count,+0x1c array} 尾插（4c00/5c60 增容）→[dev+0x18]++＝递增站
/// [`ST_DEPTH_PUSH_INC`]；caller 全谱见 [`DEPTH_PUSH_WRAPPER_CALLERS`]/
/// [`DEPTH_POP_WRAPPER_CALLERS`]＝dev+0x18 单调 push/pop 往返（状态括号面）。
pub const FN_CONTAINER_PUSHBACK_BODY: u32 = 0x6f0e_63d0;
/// 深度栈压栈 wrapper `FUN_6f0e36d0`（E9 尾跳→[`FN_CONTAINER_PUSHBACK_BODY`]，
/// 36d6 `e9f52c00`）。
pub const FN_DEPTH_PUSH_WRAPPER: u32 = 0x6f0e_36d0;
/// 状态弹回 wrapper `FUN_6f0e36c0`（E9 尾跳→[`FN_STATE_POP_BODY`]，36c6 `e9852b00`）。
pub const FN_DEPTH_POP_WRAPPER: u32 = 0x6f0e_36c0;
/// 压栈体标记装载站 `0x6f0e63d1`（`8b5908` ebx=[ecx+8]＝[dev+0x8] 值队列计数＝压入
/// 标记）。
pub const ST_DEPTH_PUSH_MARK_LOAD: u32 = 0x6f0e_63d1;
/// 深度栈计数递增站 `0x6f0e6415`（`894604` mov [esi+4],eax＝[dev+0x18]++）。
pub const ST_DEPTH_PUSH_INC: u32 = 0x6f0e_6415;
/// 弹回体深度读出站 `0x6f0e625e`（`8b5718` mov edx,[edi+0x18]）。
pub const ST_DEPTH_POP_DEPTH_READ: u32 = 0x6f0e_625e;
/// 弹回体栈顶标记读站 `0x6f0e6264`（`8b5c90fc` mov ebx,[array+edx*4-4]＝保存的值
/// 队列计数标记）。
pub const ST_DEPTH_POP_TOP_READ: u32 = 0x6f0e_6264;
/// 弹回体值队列 array 装载站 `0x6f0e6281`（`8b5f0c` mov ebx,[edi+0xc]＝逆序回放基）。
pub const ST_DEPTH_POP_VALQUEUE_BASE: u32 = 0x6f0e_6281;
/// 弹回体通道队列 granularity 对齐站 `0x6f0e62ad`（`8b4f30` mov ecx,[edi+0x30]）。
pub const ST_DEPTH_POP_GRAIN_ALIGN: u32 = 0x6f0e_62ad;
/// 弹回体脏位复置站 `0x6f0e6317`（`c7411001000000` mov dword [ecx+0x10],1＝通道缓存
/// 条目脏位置 1）。
pub const ST_DEPTH_POP_DIRTY_RESET: u32 = 0x6f0e_6317;
/// 弹回体通道缓存值/深度回写站 `0x6f0e6324`（`660fd601` movq [ecx],xmm0＝12B 值域
/// 头；后随 [ebx+0xc]→[ecx+8]/[ebx+0x10]→[ecx+0xc]）。
pub const ST_DEPTH_POP_CACHE_WRITEBACK: u32 = 0x6f0e_6324;
/// 弹回体深度递减站 `0x6f0e63bb`（`897718` mov [edi+0x18],esi＝[dev+0x18]−−）。
pub const ST_DEPTH_POP_DEC: u32 = 0x6f0e_63bb;
/// 弹回体尾段深度栈容器 lea 站 `0x6f0e6396`（`8d4f14` lea ecx,[edi+0x14]＝出界增容
/// 支容器基；EV5 §4.2 pin 表）。
pub const ST_DEPTH_STACK_CONTAINER_LEA: u32 = 0x6f0e_6396;
/// 压栈 wrapper caller 全谱恰 9 站（EV5 §4.3＝走查带 0x6f13axxx×5＋0x6f19bxxx×2
/// ＋0x6f2d7d93＋条带体 b052＝状态括号面压入侧）。
pub const DEPTH_PUSH_WRAPPER_CALLERS: [u32; 9] = [
    0x6f13_a212,
    0x6f13_a288,
    0x6f13_a63d,
    0x6f13_a843,
    0x6f13_a89a,
    0x6f19_bcbf,
    0x6f19_bce9,
    0x6f2d_7d93,
    0x6f87_b052,
];
/// 弹回 wrapper caller 全谱恰 8 站（EV5 §4.3＝走查带×5＋0x6f19bd2e＋0x6f2d7e22＋
/// 条带体 b0cf＝状态括号面弹出侧）。
pub const DEPTH_POP_WRAPPER_CALLERS: [u32; 8] = [
    0x6f13_a34c,
    0x6f13_a373,
    0x6f13_a6c3,
    0x6f13_a8e8,
    0x6f13_a8ff,
    0x6f19_bd2e,
    0x6f2d_7e22,
    0x6f87_b0cf,
];
/// 条带绘制提交 wrapper 形 `FUN_6f0e35b0`（138B [0x6f0e35b0,0x6f0e363a)：序言锁存
/// edx→[ebp-4]/ecx→[ebp-8]→`inc [0x6fbc543c]`＝[`ST_WRAPPER_COUNTER_INC`]→**零归一
/// 五对** cmove（[`DRAW_SUBMIT_ZERO_NORM_PAIRS`]，转录 [`draw_submit_arg_zero_norm`]）
/// →`mov edi,[0x6fbc5420]` 单例→13 重推→[`ST_DISPATCH_VT68`] `call [ebx+0x68]`
/// →`ret 0x2c`＝[`ST_WRAPPER_RET_2C`] 11 栈参清栈；**E13s/EV5 §B 栈参通路定谳**＝
/// wrapper 把 fastcall (ecx,edx) 上抛为 callee 首两栈参＋11 栈参平移（
/// [`DRAW_SUBMIT_CALLEE_MAP`]），基体计数、派生体消费全参；调用形 b0b5＝ecx=[esi+0x5c]、
/// edx=[esi+0x60] 顶点缓冲、栈 [`DRAW_SUBMIT_CALL_ARGS`]）。
pub const FN_DRAW_SUBMIT_WRAPPER: u32 = 0x6f0e_35b0;
/// vt+0x6c/0x70/0x74 三连序 wrapper `FUN_6f0e3520`（25B：push [ebp+8]→call
/// FUN_6f0e3550→FUN_6f0e3540→FUN_6f0e3640；调用形 b0c5 ecx=4）。
pub const FN_TRIPLE_OP_WRAPPER: u32 = 0x6f0e_3520;

/// 设备单例 vt 槽谱（EV3 §E 派发偏移全集＝(槽偏移, wrapper)；0x50 基 A 装载／
/// 0x54 基 B 装载／0x5c 槽带装载＝[`DEVICE_VT_SLOTS`] 四槽谱对合，0x58 蒙皮 setter
/// ＝E-0265 在档不在条带体谱内）。
pub const DEVICE_VT_OP_SPECTRUM: [(u32, u32); 11] = [
    (0x50, 0x6f0e_3970), // 基 A 装载
    (0x54, 0x6f0e_39e0), // 基 B 装载
    (0x5c, 0x6f0e_3950), // 槽带装载
    (0x60, 0x6f0e_38e0),
    (0x64, 0x6f0e_38d0),
    (0x68, 0x6f0e_35b0), // 绘制提交形
    (0x6c, 0x6f0e_3550),
    (0x70, 0x6f0e_3540), // 无计数器站（逐字节钉勘正）
    (0x74, 0x6f0e_3640),
    (0x78, 0x6f0e_3670),
    (0x98, 0x6f0e_34b0), // UV 区（&[rec+0x20]）
];

/// 条带尾段 op 序命名（EV3 §E 机械层；站址＝[`STRIP_BODY_STATIONS`] seq 12..21 逐站
/// 对合；GL 命名面归设备带 E-0254 不越证）。
pub const TAIL_OP_SEQUENCE: [(u32, &'static str); 10] = [
    (
        0x6f87_b052,
        "设备域容器压栈（FUN_6f0e36d0→尾跳 FUN_6f0e63d0）",
    ),
    (
        0x6f87_b068,
        "通道值设定（FUN_6f0e3710→6530；通道 1＝[rec+0x3b] A<<24）",
    ),
    (0x6f87_b07a, "通道值设定（通道 2＝[rec+0x38] 全色 ARGB）"),
    (0x6f87_b082, "vt+0x98 UV 区（&[rec+0x20]）"),
    (0x6f87_b08c, "vt+0x64（实参 2）"),
    (0x6f87_b093, "vt+0x60（实参 0）"),
    (0x6f87_b0b5, "vt+0x68 绘制提交"),
    (0x6f87_b0c5, "vt+0x6c/0x70/0x74 三连序（ecx=4）"),
    (0x6f87_b0ca, "vt+0x78"),
    (
        0x6f87_b0cf,
        "状态弹回复原（FUN_6f0e36c0→尾跳 FUN_6f0e6250）",
    ),
];
