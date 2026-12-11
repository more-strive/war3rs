//! 闪电条带·地址与常量锚＋回调分派协议站＋装配体＋条带体有序 25 直呼站表
//! （E13b/E13d/E13e 摘要钉值机械引用；2026-12-11 自 `lightning_strip.rs` 外移）。

// ── 地址与常量锚（E13b/E13d；摘要钉值机械引用） ──

/// 条带提交体 `FUN_6f87a9d0`（体 [0x6f87a9d0, 0x6f87b0f9)＝1834 B）。
pub const FN_STRIP_SUBMIT_BODY: u32 = 0x6f87_a9d0;
/// 条带体结束（b0f9 ret＋int3 padding；后继 0x6f87b1b0=AvgSegLen setter）。
pub const STRIP_BODY_END: u32 = 0x6f87_b0f9;
/// 条带体界 CC 边界（EV3 §A 钉 0x6f87b0fa＝b0f9 ret 后 int3 padding 起点；
/// 全部值站闭包＝条带体 [0x6f87a9d0, 0x6f87b0fa)）。
pub const STRIP_BODY_CC_BOUNDARY: u32 = 0x6f87_b0fa;
/// 管理器条带绘制壳 `FUN_6f87b100`（[0x6f87b100, 0x6f87b12b)；E9 尾跳进站）。
pub const FN_STRIP_SHELL: u32 = 0x6f87_b100;
/// 条带壳结束（0x6f87b12b ret；后继 0x6f87b130=mgr add）。
pub const STRIP_SHELL_END: u32 = 0x6f87_b12b;
/// 壳内逐记录调用站 `call 0x6f87a9d0`（体 E8 caller 恰 1 站）。
pub const SHELL_CALL_STATION: u32 = 0x6f87_b120;
/// 条带薄包装 `FUN_6f766810`（12 B：`call FUN_6f766760; mov ecx,eax; jmp FUN_6f87b100`）。
pub const FN_SHELL_THIN_WRAPPER: u32 = 0x6f76_6810;
/// 薄包装头字节钉（§1.3a：`e84bffffff8bc8e9e4481100`）。
pub const THIN_WRAPPER_HEAD_BYTES: [u8; 12] = [
    0xe8, 0x4b, 0xff, 0xff, 0xff, 0x8b, 0xc8, 0xe9, 0xe4, 0x48, 0x11, 0x00,
];
/// E9 尾跳站（`0x6f766817` `e9 e4481100`→0x6f87b100；E8-only 普查盲区勘正锚）。
pub const TAIL_JUMP_STATION: u32 = 0x6f76_6817;
/// 闪电管理器 getter `FUN_6f766760`（惰建：`FUN_6f770f50()+0x34`→alloc(0x30)→ctor）。
pub const FN_LIGHTNING_MGR_GETTER: u32 = 0x6f76_6760;
/// 全局门旗 `[0x6fbf16e8]`（E13e §A：六槽已填位图 bit0..bit5＝「bit0＝门位」读法勘正；
/// 值站恰 7 全在条带体内＝独占门，1 读＋6 回写见 [`GATE_VALUE_STATIONS`]）。
pub const ADDR_STRIP_GATE: u32 = 0x6fbf_16e8;
/// 门旗读站恰 1（`0x6f87aa49` `mov eax,[gate]` a1 形；EV2 §1.4 分类）。
pub const GATE_READ_STATION: u32 = 0x6f87_aa49;
/// 恒等行常量源 `[0x6f95ac20]`（.rdata 16B；EV2 §1.6 字节钉
/// `0000803f000000000000000000000000`＝{1.0, 0.0, 0.0, 0.0}；E-0295 事实⑭对合）。
pub const ADDR_IDENT_ROW_CONST: u32 = 0x6f95_ac20;
/// [`ADDR_IDENT_ROW_CONST`] 的 f32 判读（movups×3 同常量三写的行值）。
pub const IDENT_ROW_CONST: [f32; 4] = [1.0, 0.0, 0.0, 0.0];
/// 基 B wrapper `FUN_6f0e39e0`（E-0295 事实㉑：全库 17 站；条带体内站 abb7/b0d9；
/// E13g §D：＝设备单例 **vt+0x54** 槽〔槽 21 wrapper〕）。
pub const FN_BASE_B_WRAPPER: u32 = 0x6f0e_39e0;
/// 基 A wrapper `FUN_6f0e3970`（E-0295 事实㉑：全库 16 站；条带体内站 abc1/b0e3；
/// E13g §D：＝设备单例 **vt+0x50** 槽〔基 A thunk〕）。
pub const FN_BASE_A_WRAPPER: u32 = 0x6f0e_3970;
/// 第三恒等站 `FUN_6f0e3950`（条带体内站 b04d/b0ef；b0ef 实参钉 edx/ecx 形；
/// E13g §D 新录：＝设备单例 **vt+0x5c** 槽，双参 arg1=原 ecx〔条带体传 0〕、
/// arg2=edx=`0x6fbf177c` 槽指针；vt+0x58＝蒙皮 setter〔E-0265 在档〕＝四槽谱系成形）。
pub const FN_THIRD_IDENTITY: u32 = 0x6f0e_3950;
/// 设备单例 vt 槽位谱（E13g §D）：基 A thunk=vt+0x50／槽 21 wrapper=vt+0x54／
/// 蒙皮 setter=vt+0x58〔E-0265 在档〕／第三恒等站=vt+0x5c。
pub const DEVICE_VT_SLOTS: (u32, u32, u32, u32) = (0x50, 0x54, 0x58, 0x5c);
/// sqrt IAT thunk `FUN_6f771f7a`（条带体唯一导入触点）。
pub const FN_SQRT_IAT_THUNK: u32 = 0x6f77_1f7a;
/// sqrt 导入目标（§2.3：path=FUN_6f87a9d0）。
pub const SQRT_IMPORT_TARGET: &str = "MSVCR120.dll!_libm_sse2_sqrt_precise";

// 回调分派段结构站（e0313m §2.4 字节钉）。
/// `mov esi,[edi+0x84]`（回调函数指针域读）。
pub const ST_CALLBACK_LOAD: u32 = 0x6f87_a9e1;
/// `je 0x6f87aa49`（回调空→跳过分派直达全局门）。
pub const ST_CALLBACK_NULL_SKIP: u32 = 0x6f87_a9e9;
/// `mov ecx,[edi+0x88]`（回调 ctx 域读）。
pub const ST_CTX_LOAD: u32 = 0x6f87_a9f6;
/// `call esi`（回调分派：ecx=ctx，edx/栈=端点出参缓冲；体内间接 call 恰 1 站）。
pub const ST_CALLBACK_CALL: u32 = 0x6f87_aa1d;
/// `movq [edi],xmm0`（变换后端点写回 [rec..+8)＝start.x,y）。
pub const ST_WRITEBACK_START_XY: u32 = 0x6f87_aa29;
/// `mov [edi+8],eax`（E13e §B：**start.z 写回站**；e0313m §2.4 漏登两条＝勘正候选消费）。
pub const ST_WRITEBACK_START_Z: u32 = 0x6f87_aa33;
/// `movq [edi+0xc],xmm0`（写回 [rec+0xc..+0x14)＝end.x,y）。
pub const ST_WRITEBACK_END_XY: u32 = 0x6f87_aa3a;
/// `mov [edi+0x14],eax`（E13e §B：**end.z 写回站**；对偶装回源＝eax=[esp+0x38]）。
pub const ST_WRITEBACK_END_Z: u32 = 0x6f87_aa3f;
/// `mov dword [edi+0x48],1`（脏位回置，与闪电记录 +0x48 域同址）。
pub const ST_DIRTY_SET: u32 = 0x6f87_aa42;
/// 记录基 [edi+X] 写站普查恰五站（EV2 §1.3：{0x0, 0x8, 0xc, 0x14, 0x48} 完备枚举）。
pub const RECORD_WRITEBACK_OFFSETS: [u32; 5] = [0x0, 0x8, 0xc, 0x14, 0x48];
/// `mov [esp+0x44],[edi+8]`（start.z 装入 start 出参缓冲槽；出参预置面）。
pub const ST_Z_BUFFER_LOAD_START: u32 = 0x6f87_a9fc;
/// `mov [esp+0x38],[edi+0x14]`（end.z 装入 end 出参缓冲槽；出参预置面）。
pub const ST_Z_BUFFER_LOAD_END: u32 = 0x6f87_aa03;
/// `mov eax,[0x6fbf16e8]`（门旗读站＝全镜像值站 7 站中唯一的读站）。
pub const ST_GATE_READ: u32 = GATE_READ_STATION;
/// 分派协议出参缓冲（E13e §B）：edx=&[esp+0x3c]＝start 出参（x,y@0x3c..0x44＋z@0x44）、
/// 栈参=&[esp+0x30]＝end 出参（x,y@0x30..0x38＋z@0x38）。
pub const OUT_BUF_OFFSETS: (u32, u32, u32, u32) = (0x3c, 0x44, 0x30, 0x38);
/// `lea edx,[esp+0x3c]`（EV5 §5.1 分派协议 re-pin：start 端点出参缓冲指针装入 edx）。
pub const ST_CALLBACK_START_BUF_LEA: u32 = 0x6f87_a9ee;
/// `push eax`（EV5 §5.1 re-pin：`0x6f87aa16`＝push &[esp+0x30] end 端点出参栈参，
/// 前序 lea eax 装载）。
pub const ST_CALLBACK_END_BUF_PUSH: u32 = 0x6f87_aa16;

// 装配体钉（e0313m §2.5b）。
/// 索引式装配体 `FUN_6f87b200`（ret 0xc；头钉 `558bec8b4908`）。
pub const FN_ASSEMBLE_INDEXED: u32 = 0x6f87_b200;
/// 记录级装配体 `FUN_6f87b230`（ret 4；头钉 `558bec8b5508`；0 E8 直呼）。
pub const FN_ASSEMBLE_PAIR: u32 = 0x6f87_b230;
/// 索引式取记录站 `mov eax,[ecx+eax*4]`（按管理器表取记录）。
pub const ST_ASM_INDEXED_FETCH: u32 = 0x6f87_b210;
/// 索引式写 ctx 站 `mov [eax+0x88],esi`。
pub const ST_ASM_INDEXED_CTX: u32 = 0x6f87_b213;
/// 索引式写 callback 站 `mov [eax+0x84],edx`。
pub const ST_ASM_INDEXED_CB: u32 = 0x6f87_b219;
/// 记录级写 callback 站 `mov [this+0x84],[arg]+0`。
pub const ST_ASM_PAIR_CB: u32 = 0x6f87_b238;
/// 记录级写 ctx 站 `mov [this+0x88],[arg]+4`。
pub const ST_ASM_PAIR_CTX: u32 = 0x6f87_b241;
/// 索引式装配体引擎 E8 调用面恰一站（∈`FUN_6f76f5a0` 柄壳族）。
pub const ASM_INDEXED_CALLER: u32 = 0x6f76_f5af;
/// 索引式装配体调用宿主（柄壳族；业务未定谳＝沿留）。
pub const FN_ASM_INDEXED_CALLER_HOST: u32 = 0x6f76_f5a0;

/// 条带体有序直呼站（25 站；`e0313n` §2.1 全录机械转录）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StripBodyStation {
    /// 站址（`call` 指令地址）。
    pub station: u32,
    /// 直呼目标 callee。
    pub callee: u32,
}

/// 有序 25 站（与 [`STRIP_BODY_CALLEES`] 去重序对合＝18 unique）。
pub const STRIP_BODY_STATIONS: [StripBodyStation; 25] = [
    StripBodyStation {
        station: 0x6f87_ab97,
        callee: 0x6f0e_3ad0,
    },
    StripBodyStation {
        station: 0x6f87_aba1,
        callee: 0x6f0e_3a00,
    },
    StripBodyStation {
        station: 0x6f87_abad,
        callee: 0x6f0e_39f0,
    },
    StripBodyStation {
        station: 0x6f87_abb7,
        callee: FN_BASE_B_WRAPPER,
    },
    StripBodyStation {
        station: 0x6f87_abc1,
        callee: FN_BASE_A_WRAPPER,
    },
    StripBodyStation {
        station: 0x6f87_ac67,
        callee: 0x6f1a_a530,
    },
    StripBodyStation {
        station: 0x6f87_acad,
        callee: 0x6f1a_a530,
    },
    StripBodyStation {
        station: 0x6f87_ad13,
        callee: FN_SQRT_IAT_THUNK,
    },
    StripBodyStation {
        station: 0x6f87_af44,
        callee: 0x6f1a_a530,
    },
    StripBodyStation {
        station: 0x6f87_af8f,
        callee: 0x6f1a_a530,
    },
    StripBodyStation {
        station: 0x6f87_b041,
        callee: 0x6f1a_b2d0,
    },
    StripBodyStation {
        station: 0x6f87_b04d,
        callee: FN_THIRD_IDENTITY,
    },
    StripBodyStation {
        station: 0x6f87_b052,
        callee: 0x6f0e_36d0,
    },
    StripBodyStation {
        station: 0x6f87_b068,
        callee: 0x6f0e_3710,
    },
    StripBodyStation {
        station: 0x6f87_b07a,
        callee: 0x6f0e_3710,
    },
    StripBodyStation {
        station: 0x6f87_b082,
        callee: 0x6f0e_34b0,
    },
    StripBodyStation {
        station: 0x6f87_b08c,
        callee: 0x6f0e_38d0,
    },
    StripBodyStation {
        station: 0x6f87_b093,
        callee: 0x6f0e_38e0,
    },
    StripBodyStation {
        station: 0x6f87_b0b5,
        callee: 0x6f0e_35b0,
    },
    StripBodyStation {
        station: 0x6f87_b0c5,
        callee: 0x6f0e_3520,
    },
    StripBodyStation {
        station: 0x6f87_b0ca,
        callee: 0x6f0e_3670,
    },
    StripBodyStation {
        station: 0x6f87_b0cf,
        callee: 0x6f0e_36c0,
    },
    StripBodyStation {
        station: 0x6f87_b0d9,
        callee: FN_BASE_B_WRAPPER,
    },
    StripBodyStation {
        station: 0x6f87_b0e3,
        callee: FN_BASE_A_WRAPPER,
    },
    StripBodyStation {
        station: 0x6f87_b0ef,
        callee: FN_THIRD_IDENTITY,
    },
];
