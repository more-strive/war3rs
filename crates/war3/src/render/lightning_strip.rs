//! 闪电条带提交侧骨架（E-0313 增补 FHRES-EV §B〔E13b〕×增补 FHSTRIP-EV §B〔E13d〕消费；
//! 世界渲染线纯消费写码窗 2026-12-10 台账 w44 第 58 轮 SPLAT-STRIP-W；零 REA job、零 War3.exe）。
//!
//! # 证据契约
//!
//! ①定位：`FUN_6f87a9d0`＝闪电记录条带渲染提交体（体范围 [0x6f87a9d0, 0x6f87b0f9)＝
//!   1834 B），`FUN_6f87b100`＝其管理器条带绘制壳（[0x6f87b100, 0x6f87b12b)）；驱动链全闭＝
//!   UI 控件走查体 `FUN_6f099210` 自派发 wf vt 槽 12（CGameUI 独占覆写＝环境臂
//!   `FUN_6f3681c0`）→21 op 序列 op0x14→外层开关 `FUN_6f363020` case20（K=0xf）→
//!   内层开关 `FUN_6f76f060` case15→薄包装 `FUN_6f766810`（getter `FUN_6f766760` 惰建）→
//!   E9 尾跳 `0x6f766817`→壳→体（FHSTRIP §A）。条带通全族（六锚）全镜像 dword 引用
//!   全 0＝无 vtable 槽位/函数表项（§1.2）。
//! ②证据锚：`docs/evidence/e0313.md` 增补（FHRES-EV）§B＋增补（FHSTRIP-EV）§B
//!   ＋E-0295 事实㉑（基 A/B wrapper 身份＋条带体四站恒等实参）＋E-0254（GL 设备带
//!   负结论对拍锚）；摘要 `evidence/summaries/e0313n-fhstrip-ev-static.txt`（71/71，
//!   sha256 `8b13b2c8…79a4d`）＋`evidence/summaries/e0313m-fhres-ev-static.txt`
//!   （102/102，sha256 `ff48de48…9480`〔§2.4/2.5/2.6 结构钉来源〕）；模型来源＝
//!   探针 `evidence/parsers/probe_e0313n_fhstrip_ev_static.py`。
//! ③机械/语义转录：管理器壳＝`[mgr+4]` 计数**逆序 dec**（count−1→0）＋`[mgr+0x28]`
//!   旗表 0 跳过＋`[mgr+8]` 记录数组逐条 `call 0x6f87a9d0`（站 `0x6f87b120`；与每帧壳
//!   `FUN_6f87b640` 同族布局）。每记录提交体骨架首段＝回调分派（`[rec+0x84]` 空→
//!   `0x6f87a9e9 je 0x6f87aa49` 跳过分派直达门；`[rec+0x88]`=ctx；`0x6f87aa1d call esi`
//!   体内间接 call 恰 1 站）→变换后端点写回两 movq（`0x6f87aa29` `[rec..+8)`＝
//!   start.x,y／`0x6f87aa3a` `[rec+0xc..+0x14)`＝end.x,y）→脏位回置 `0x6f87aa42`
//!   `mov dword [rec+0x48],1`；门读站 `0x6f87aa49`＝观测量（值显式输入承载）；
//!   有序 25 直呼站＋恒等基装卸五站带钉源地址（起始共用 `0x6fbf16b8`、收尾基 B
//!   wrapper 源 `0x6fbf16ec`／基 A wrapper 源 `0x6fbf171c`、第三恒等站
//!   `FUN_6f0e3950(edx=0x6fbf177c, ecx=0)`）；callee 谱 18 unique＋一跳分类
//!   （xform 状态带/0x6f1a 绘制带 SSE 叶体/sqrt IAT thunk）。
//! ④显式未决/UNPROVEN（缺席登记，不建模不猜测）：
//!   - 门极性与分支迷宫 `0x6f87aa4a..0x6f87ab96`（门读站恰 7 全在体内，读站间分支
//!     未转录）——门值只作观测量，不承载分支语义；
//!   - 状态带 callee op 语义（一跳分类在档、业务命名沿留不越证）＋顶点数学叶体
//!     `FUN_6f1aa530`（158 B）/`FUN_6f1ab2d0`（150 B）体未 dump——绘制段只落
//!     站序/谱数据面，不落绘制语义，骨架 trace＝摘要 §2.1 有序全 25 站转录
//!     （迷宫是否存在早退支未转录）；
//!   - 回调体变换业务（引擎外部安装＝`FUN_6f76f5a0` 柄壳族经 `FUN_6f87b200` 索引式
//!     装配，体未 dump）——产品 transform＝显式 resolver 注入（**非引擎复刻**）；
//!     token 置位而产品无变换体＝登记缺席（不写回、不清脏、不猜变换）；
//!   - 端点 z 分量写回站未转录（两 movq 只覆盖 x,y 对）；站间 mov 级状态装载
//!     （`0x6f87ab93/ab9d/abca/b008` 等 imm32 站角色未定谳）；
//!   - 恒等矩阵 48B 值未字节 dump（E-0295 读体结论＝静态恒等常量；journal 只载源地址）；
//!   - GL 提交面汇合点（绘制带纵深 GL IAT 名零命中＝条带体直呼闭包内无 GL 提交面；
//!     GL/顶点数组词汇归设备带 E-0254 `FUN_6f0f0f30` GL_MODELVIEW 面）。
//!
//! 驱动宿主（wf 走查体 vt 槽 12 面）＝运行期接线沿留，本模块零 bin/game_client 触碰。

use crate::world_runtime::fx_env::lightning::LightningRecord;

// ── 地址与常量锚（E13b/E13d；摘要钉值机械引用） ──

/// 条带提交体 `FUN_6f87a9d0`（体 [0x6f87a9d0, 0x6f87b0f9)＝1834 B）。
pub const FN_STRIP_SUBMIT_BODY: u32 = 0x6f87_a9d0;
/// 条带体结束（b0f9 ret＋int3 padding；后继 0x6f87b1b0=AvgSegLen setter）。
pub const STRIP_BODY_END: u32 = 0x6f87_b0f9;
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
/// 全局门旗 `[0x6fbf16e8]`（bit0＝门位；.text imm32 读站恰 7 全在条带体内＝独占门）。
pub const ADDR_STRIP_GATE: u32 = 0x6fbf_16e8;
/// 基 B wrapper `FUN_6f0e39e0`（E-0295 事实㉑：全库 17 站；条带体内站 abb7/b0d9）。
pub const FN_BASE_B_WRAPPER: u32 = 0x6f0e_39e0;
/// 基 A wrapper `FUN_6f0e3970`（E-0295 事实㉑：全库 16 站；条带体内站 abc1/b0e3）。
pub const FN_BASE_A_WRAPPER: u32 = 0x6f0e_3970;
/// 第三恒等站 `FUN_6f0e3950`（条带体内站 b04d/b0ef；b0ef 实参钉 edx/ecx 形）。
pub const FN_THIRD_IDENTITY: u32 = 0x6f0e_3950;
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
/// `movq [edi+0xc],xmm0`（写回 [rec+0xc..+0x14)＝end.x,y）。
pub const ST_WRITEBACK_END_XY: u32 = 0x6f87_aa3a;
/// `mov dword [edi+0x48],1`（脏位回置，与闪电记录 +0x48 域同址）。
pub const ST_DIRTY_SET: u32 = 0x6f87_aa42;
/// `mov eax,[0x6fbf16e8]`（门读站 1；另 6 读站在迷宫域＝缺席）。
pub const ST_GATE_READ: u32 = 0x6f87_aa49;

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

// ── callee 谱（18 unique；`e0313n` §2.3＝对 e0313m §2.7 15 unique 勘正+3 的复核谱） ──

/// 一跳分类（沿用摘要词汇：`xform`＝0x6f0e 矩阵/状态带、`drawband`＝0x6f1a 绘制带、
/// thunk＝IAT 转发；业务命名沿留不越证）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StripCalleeKind {
    /// 矩阵/状态带（`one_hop`＝一跳续入状态核；空表＝callees=0）。
    Xform { one_hop: &'static [u32] },
    /// 0x6f1a 绘制带 SSE 顶点数学叶体（callees=0；体未 dump＝缺席面）。
    DrawBandLeaf,
    /// IAT thunk（条带体唯一导入触点＝sqrt）。
    SqrtImportThunk,
}

/// 条带体 callee（按首次出现去重序＝18 unique）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StripBodyCallee {
    /// callee 入口。
    pub va: u32,
    /// 体界右开端（`[va, body_end)`；thunk 无体界记 0）。
    pub body_end: u32,
    /// 体字节数。
    pub size: u16,
    /// 一跳分类。
    pub kind: StripCalleeKind,
}

pub const STRIP_BODY_CALLEES: [StripBodyCallee; 18] = [
    StripBodyCallee {
        va: 0x6f0e_3ad0,
        body_end: 0x6f0e_3add,
        size: 13,
        kind: StripCalleeKind::Xform {
            one_hop: &[0x6f0e_73c0],
        },
    },
    StripBodyCallee {
        va: 0x6f0e_3a00,
        body_end: 0x6f0e_3a0d,
        size: 13,
        kind: StripCalleeKind::Xform {
            one_hop: &[0x6f0e_7340],
        },
    },
    StripBodyCallee {
        va: 0x6f0e_39f0,
        body_end: 0x6f0e_39fe,
        size: 14,
        kind: StripCalleeKind::Xform {
            one_hop: &[0x6f0e_7260],
        },
    },
    StripBodyCallee {
        va: FN_BASE_B_WRAPPER,
        body_end: 0x6f0e_39ed,
        size: 13,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
    StripBodyCallee {
        va: FN_BASE_A_WRAPPER,
        body_end: 0x6f0e_397d,
        size: 13,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
    StripBodyCallee {
        va: 0x6f1a_a530,
        body_end: 0x6f1a_a5ce,
        size: 158,
        kind: StripCalleeKind::DrawBandLeaf,
    },
    StripBodyCallee {
        va: FN_SQRT_IAT_THUNK,
        body_end: 0,
        size: 6,
        kind: StripCalleeKind::SqrtImportThunk,
    },
    StripBodyCallee {
        va: 0x6f1a_b2d0,
        body_end: 0x6f1a_b366,
        size: 150,
        kind: StripCalleeKind::DrawBandLeaf,
    },
    StripBodyCallee {
        va: FN_THIRD_IDENTITY,
        body_end: 0x6f0e_3962,
        size: 18,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
    StripBodyCallee {
        va: 0x6f0e_36d0,
        body_end: 0x6f0e_36db,
        size: 11,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
    StripBodyCallee {
        va: 0x6f0e_3710,
        body_end: 0x6f0e_372b,
        size: 27,
        kind: StripCalleeKind::Xform {
            one_hop: &[0x6f0e_6530],
        },
    },
    StripBodyCallee {
        va: 0x6f0e_34b0,
        body_end: 0x6f0e_34e1,
        size: 49,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
    StripBodyCallee {
        va: 0x6f0e_38d0,
        body_end: 0x6f0e_38dd,
        size: 13,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
    StripBodyCallee {
        va: 0x6f0e_38e0,
        body_end: 0x6f0e_38ed,
        size: 13,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
    StripBodyCallee {
        va: 0x6f0e_35b0,
        body_end: 0x6f0e_363a,
        size: 138,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
    StripBodyCallee {
        va: 0x6f0e_3520,
        body_end: 0x6f0e_3539,
        size: 25,
        kind: StripCalleeKind::Xform {
            one_hop: &[0x6f0e_3540, 0x6f0e_3550, 0x6f0e_3640],
        },
    },
    StripBodyCallee {
        va: 0x6f0e_3670,
        body_end: 0x6f0e_3681,
        size: 17,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
    StripBodyCallee {
        va: 0x6f0e_36c0,
        body_end: 0x6f0e_36cb,
        size: 11,
        kind: StripCalleeKind::Xform { one_hop: &[] },
    },
];

/// 全局门 .text imm32 读站恰 7（`e0313m` §2.6；全在条带体内＝条带体独占门；
/// 读站间分支极性未转录＝缺席面）。
pub const GATE_READER_STATIONS: [u32; 7] = [
    0x6f87_aa4a,
    0x6f87_aa64,
    0x6f87_aa9a,
    0x6f87_aad0,
    0x6f87_ab06,
    0x6f87_ab3c,
    0x6f87_ab72,
];

// ── 恒等基装卸五站带钉实参（E-0295 事实㉑＋`e0313n` §2.2＋`e0313m` §2.3/§2.6） ──

/// 恒等源地址（E-0295 事实㉑「四站实参全＝静态恒等常量」；48B 矩阵值未字节 dump）。
pub const ADDR_IDENT_SRC_START: u32 = 0x6fbf_16b8;
/// 收尾基 B wrapper（`FUN_6f0e39e0`）恒等源（imm32 站 `0x6f87b0d5`）。
pub const ADDR_IDENT_SRC_END_BASE_B: u32 = 0x6fbf_16ec;
/// 收尾基 A wrapper（`FUN_6f0e3970`）恒等源（imm32 站 `0x6f87b0df`）。
pub const ADDR_IDENT_SRC_END_BASE_A: u32 = 0x6fbf_171c;
/// 第三恒等站源（`0x6f87b0e8 mov edx,0x6fbf177c`＋`0x6f87b0ed xor ecx,ecx`）。
pub const ADDR_IDENT_SRC_THIRD: u32 = 0x6fbf_177c;

/// 恒等站实参形态（寄存器指派只钉两站；未转录者不猜）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdentityArgForm {
    /// 实参源地址在档；寄存器指派未转录（起始基 B 站 abb7／收尾两站 b0d9/b0e3）。
    SrcAddressPinned,
    /// `mov ecx,<src>`（`0x6f87abbd` 钉，FHRES-EV §B「基 A 写 thunk」）。
    MovEcxSrc,
    /// `mov edx,<src>; xor ecx,ecx`（`0x6f87b0e8`/`0x6f87b0ed` 钉，e0313m §2.3）。
    MovEdxXorEcx,
}

/// 恒等基装卸站（25 站序内 seq 定位；journal 中以
/// [`LightningStripEvent::IdentityBasis`] 取代该 seq 的普通站事件）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdentityBasisOp {
    /// 25 站序内序号（0 起）。
    pub seq: u8,
    /// 站址。
    pub station: u32,
    /// wrapper callee。
    pub callee: u32,
    /// 恒等源地址。
    pub src: u32,
    /// 实参形态。
    pub arg_form: IdentityArgForm,
}

pub const IDENTITY_BASIS_OPS: [IdentityBasisOp; 5] = [
    IdentityBasisOp {
        seq: 3,
        station: 0x6f87_abb7,
        callee: FN_BASE_B_WRAPPER,
        src: ADDR_IDENT_SRC_START,
        arg_form: IdentityArgForm::SrcAddressPinned,
    },
    IdentityBasisOp {
        seq: 4,
        station: 0x6f87_abc1,
        callee: FN_BASE_A_WRAPPER,
        src: ADDR_IDENT_SRC_START,
        arg_form: IdentityArgForm::MovEcxSrc,
    },
    IdentityBasisOp {
        seq: 22,
        station: 0x6f87_b0d9,
        callee: FN_BASE_B_WRAPPER,
        src: ADDR_IDENT_SRC_END_BASE_B,
        arg_form: IdentityArgForm::SrcAddressPinned,
    },
    IdentityBasisOp {
        seq: 23,
        station: 0x6f87_b0e3,
        callee: FN_BASE_A_WRAPPER,
        src: ADDR_IDENT_SRC_END_BASE_A,
        arg_form: IdentityArgForm::SrcAddressPinned,
    },
    IdentityBasisOp {
        seq: 24,
        station: 0x6f87_b0ef,
        callee: FN_THIRD_IDENTITY,
        src: ADDR_IDENT_SRC_THIRD,
        arg_form: IdentityArgForm::MovEdxXorEcx,
    },
];

// ── 提交骨架 journal 与入口 ──

/// 变换后端点 x,y 对（写回面＝两 movq 钉；z 分量写回站未转录＝缺席不承载）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StripEndpointPair {
    /// 写回 `[rec..+8)`＝start.x,y（`0x6f87aa29 movq [edi],xmm0`）。
    pub start_xy: [f32; 2],
    /// 写回 `[rec+0xc..+0x14)`＝end.x,y（`0x6f87aa3a movq [edi+0xc],xmm0`）。
    pub end_xy: [f32; 2],
}

/// 条带端点变换 resolver（显式注入口径，**非引擎复刻**）。
///
/// 引擎回调＝`[rec+0x84]` 函数指针＋`[rec+0x88]` ctx，分派站 `0x6f87aa1d call esi`
/// （ecx=ctx，edx/栈=端点出参缓冲）；回调体外部安装（柄壳族 `FUN_6f76f5a0` 经
/// `FUN_6f87b200` 装配）且体未 dump＝业务未定谳 ⇒ 产品以本 resolver 承载「token/ctx
/// →变换后 x,y 对」的解析，由调用方显式注入。token 置位而 resolver 不产值＝
/// [`LightningStripEvent::CallbackDispatchAbsentBody`] 登记缺席。
pub type StripEndpointResolver<'r> = dyn FnMut(u32, u32, &mut StripEndpointPair) + 'r;

/// 条带提交 journal 事件（站址/钉值机械引用）。
#[derive(Debug, Clone, PartialEq)]
pub enum LightningStripEvent {
    /// 旗表 0 跳过（壳站 `0x6f87b114 cmp [eax+esi*4],0; je`；＝记录 `active=false`）。
    RecordSkipped { index: usize },
    /// 逐记录提交体入口。
    RecordBegin { index: usize },
    /// 回调空→跳过分派直达门（`0x6f87a9e9 je 0x6f87aa49`）。
    CallbackSkip { index: usize },
    /// 回调分派＋产品 resolver 命中：变换后 x,y 写回两 movq 面＋脏位回置。
    CallbackDispatch { index: usize, token: u32, ctx: u32 },
    /// token 置位而产品无变换体＝引擎回调体未 dump＝缺席登记（不写回、不清脏）。
    CallbackDispatchAbsentBody { index: usize, token: u32, ctx: u32 },
    /// 门读站观测量（`0x6f87aa49 mov eax,[0x6fbf16e8]`；极性缺席）。
    GateRead { value: u32 },
    /// 有序直呼站 trace（迷宫后完整直呼路径＝摘要 §2.1 全 25 站）。
    StationCall { seq: u8, station: u32, callee: u32 },
    /// 恒等基装卸站（带钉源地址；取代该 seq 的普通站事件）。
    IdentityBasis {
        seq: u8,
        station: u32,
        callee: u32,
        src: u32,
        arg_form: IdentityArgForm,
    },
    /// 逐记录提交体出口。
    RecordEnd { index: usize },
}

/// 一次 `submit_strips` 的观察报告。
#[derive(Debug, Clone, Default)]
pub struct StripSubmitReport {
    /// 门旗值（显式输入承载；引擎全局 `[0x6fbf16e8]`，极性缺席）。
    pub gate_value: u32,
    /// 逆序访问的记录下标（壳 `[mgr+4]` 计数逆序 dec 面）。
    pub visited: Vec<usize>,
    /// 旗表 0 跳过的记录下标。
    pub skipped: Vec<usize>,
    /// 本帧 journal（壳→逐记录骨架→25 站 trace）。
    pub journal: Vec<LightningStripEvent>,
}

/// 恒等装卸站查表（seq → 带钉实参）。
fn identity_op_at(seq: usize) -> Option<&'static IdentityBasisOp> {
    IDENTITY_BASIS_OPS.iter().find(|op| op.seq as usize == seq)
}

/// **管理器条带绘制壳 `FUN_6f87b100`**（E13b；与每帧壳 `FUN_6f87b640` 同族布局）：
/// `[mgr+4]` 计数**逆序 dec** 遍历 i=count−1→0；`[mgr+0x28]` 旗表 0 跳过
/// （`0x6f87b114 cmp [eax+esi*4],0; je`＝记录 `active=false`）；`[mgr+8]` 记录数组
/// 逐条 `call 0x6f87a9d0`（站 `0x6f87b120`）。引擎驱动宿主＝wf 走查体 vt 槽 12
/// op0x14 面沿留（本函数零 bin 接线）。
///
/// **每记录提交体骨架 `FUN_6f87a9d0`**（E13b/E13d 消费；只承载已定谳机制/数据面）：
/// ①回调分派段（token≠0→分派＋resolver 命中→x,y 写回＋脏位回置；token=0→跳过）；
/// ②门读站观测量；③迷宫域（缺席，零事件）；④有序 25 站 trace（恒等装卸站带钉）。
/// z 分量写回站未转录＝resolver 只产 x,y 对。
pub fn submit_strips(
    records: &mut [LightningRecord],
    gate_value: u32,
    mut resolve: Option<&mut StripEndpointResolver<'_>>,
) -> StripSubmitReport {
    let mut report = StripSubmitReport {
        gate_value,
        ..StripSubmitReport::default()
    };
    // 壳 FUN_6f87b100：[mgr+4] 计数逆序 dec（count−1→0）
    for i in (0..records.len()).rev() {
        // [mgr+0x28] 旗表 0 跳过（0x6f87b114 je 0x6f87b125）
        if !records[i].active {
            report
                .journal
                .push(LightningStripEvent::RecordSkipped { index: i });
            report.skipped.push(i);
            continue;
        }
        report
            .journal
            .push(LightningStripEvent::RecordBegin { index: i });
        // ①回调分派段（0x6f87a9e1..0x6f87aa42；体内间接 call 恰 1 站 0x6f87aa1d）
        let token = records[i].strip_callback;
        let ctx = records[i].strip_callback_ctx;
        if token == 0 {
            // 0x6f87a9e7 test esi,esi / 0x6f87a9e9 je 0x6f87aa49（跳过分派直达门）
            report
                .journal
                .push(LightningStripEvent::CallbackSkip { index: i });
        } else {
            match resolve.as_deref_mut() {
                Some(resolver) => {
                    let mut pair = StripEndpointPair::default();
                    resolver(token, ctx, &mut pair);
                    // 写回面＝两 movq（0x6f87aa29 [rec..+8) / 0x6f87aa3a [rec+0xc..+0x14)）
                    // ＝start.x,y 与 end.x,y；z 写回站未转录＝不动 z。
                    records[i].start[0] = pair.start_xy[0];
                    records[i].start[1] = pair.start_xy[1];
                    records[i].end[0] = pair.end_xy[0];
                    records[i].end[1] = pair.end_xy[1];
                    // 0x6f87aa42 mov dword [edi+0x48],1（脏位回置⇒下一帧每帧体重生成）
                    records[i].dirty = true;
                    report.journal.push(LightningStripEvent::CallbackDispatch {
                        index: i,
                        token,
                        ctx,
                    });
                }
                None => {
                    // token 置位而产品无变换体＝引擎回调体未 dump＝缺席登记
                    report
                        .journal
                        .push(LightningStripEvent::CallbackDispatchAbsentBody {
                            index: i,
                            token,
                            ctx,
                        });
                }
            }
        }
        // ②门读站（0x6f87aa49 mov eax,[0x6fbf16e8]）＝观测量；极性缺席
        report
            .journal
            .push(LightningStripEvent::GateRead { value: gate_value });
        // ③迷宫域 0x6f87aa4a..0x6f87ab96（含另 6 门读站）＝缺席，零事件
        // ④有序 25 直呼站 trace（摘要 §2.1 完整直呼路径；恒等装卸五站带钉源地址）
        for (seq, st) in STRIP_BODY_STATIONS.iter().enumerate() {
            let seq = seq as u8;
            if let Some(op) = identity_op_at(seq as usize) {
                report.journal.push(LightningStripEvent::IdentityBasis {
                    seq,
                    station: op.station,
                    callee: op.callee,
                    src: op.src,
                    arg_form: op.arg_form,
                });
            } else {
                report.journal.push(LightningStripEvent::StationCall {
                    seq,
                    station: st.station,
                    callee: st.callee,
                });
            }
        }
        report
            .journal
            .push(LightningStripEvent::RecordEnd { index: i });
        report.visited.push(i);
    }
    report
}

/// 显式缺席登记面（E13c/E13d 档面沿留；本模块零建模零猜测的边界清单）。
pub const ABSENT_FACES: [&str; 7] = [
    "门极性与分支迷宫 0x6f87aa4a..0x6f87ab96（门读站恰 7 全在体内，读站间分支未转录）",
    "状态带 callee op 语义（一跳分类在档、业务命名沿留不越证）；顶点数学叶体 FUN_6f1aa530(158B)/FUN_6f1ab2d0(150B) 体未 dump",
    "回调体变换业务（柄壳族 FUN_6f76f5a0 经 FUN_6f87b200 装配、体未 dump）＝resolver 显式注入口径非引擎复刻",
    "端点 z 分量写回站未转录（两 movq 只覆盖 x,y 对）；站间 mov 级状态装载（ab93/ab9d/abca/b008 等 imm32 站角色未定谳）",
    "恒等矩阵 48B 值未字节 dump（E-0295 读体结论＝静态恒等常量；journal 只载源地址）",
    "GL 提交面汇合点（绘制带纵深 GL IAT 名零命中＝直呼闭包内无 GL 提交面；归设备带 E-0254）",
    "驱动宿主运行期接线（wf 走查体 vt 槽 12 op0x14 面）＝bin/game_client 零触碰沿留",
];
