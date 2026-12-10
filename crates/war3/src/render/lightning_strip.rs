//! 闪电条带提交侧骨架（E-0313 增补 FHRES-EV §B〔E13b〕×增补 FHSTRIP-EV §B〔E13d〕
//! ×增补 SPLAT-STRIP-EV2 §A–§H〔E13e/E13f/E13g〕×增补 SPLAT-STRIP-EV3 §A–§H
//! 〔E13h/E13i/E13j＋E13k/E13l 落 `fx_env::lightning` 注记面〕消费；世界渲染线纯消费
//! 写码窗 2026-12-10 台账 w44 第 58 轮 SPLAT-STRIP-W＋第 60 轮 SPLAT-STRIP-W2
//! ＋第 62 轮 SPLAT-STRIP-W3；零 REA job、零 War3.exe）。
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
//!   ＋增补（SPLAT-STRIP-EV2）§A–§H（E13e/E13f/E13g 契约增量）＋增补
//!   （SPLAT-STRIP-EV3）§A–§H（E13h–E13l 契约增量；E13k/E13l 载体＝
//!   `world_runtime/fx_env/lightning.rs` 注记面）＋E-0295 事实⑭/㉑
//!   （`0x6f95ac20` 恒等行常量＋基 A/B wrapper 身份与四站恒等实参）＋E-0254（GL 设备带
//!   负结论对拍锚）＋E-0265/E-0235/E-0302（叶体引用面公式）；摘要
//!   `evidence/summaries/e0313n-fhstrip-ev-static.txt`（71/71，sha256 `8b13b2c8…79a4d`）
//!   ＋`evidence/summaries/e0313m-fhres-ev-static.txt`（102/102，sha256 `ff48de48…9480`
//!   〔§2.4/2.5/2.6 结构钉来源〕）＋`evidence/summaries/e0313o-splatstrip-ev2-static.txt`
//!   （52/52，sha256 `40a0126a…54ace`〔迷宫 334B 全转录/z 写回/叶体全转录/基区值定谳〕）
//!   ＋`evidence/summaries/e0313p-splatstrip-ev3-static.txt`（70/70，sha256
//!   `a1ad9e20…28e9a`〔六槽三角角色/噪声容器惰初始化勘正/站间 mov 十站命名/sqrt 语境/
//!   状态带 op 谱〕）；模型来源＝探针 `evidence/parsers/probe_e0313n_fhstrip_ev_static.py`
//!   ＋`probe_e0313o_splatstrip_ev2_static.py`＋`probe_e0313p_splatstrip_ev3_static.py`；
//!   REA job 原始输出 `evidence/raw/out-20261210123147-vtxleaf-pvpk.json`
//!   （ev_3a23c002… 叶体 asm）。
//! ③机械/语义转录：管理器壳＝`[mgr+4]` 计数**逆序 dec**（count−1→0）＋`[mgr+0x28]`
//!   旗表 0 跳过＋`[mgr+8]` 记录数组逐条 `call 0x6f87a9d0`（站 `0x6f87b120`）。每记录
//!   提交体骨架＝回调分派（`[rec+0x84]` 空→`0x6f87a9e9 je` 跳过；非空→出参预置＝两端点
//!   全 6 浮点装入出参缓冲〔装填站 0x6f87a9f2/a9fc/aa03/aa11〕→`0x6f87aa1d call esi`）→
//!   写回五站 {`0x0`,`0x8`,`0xc`,`0x14`,`0x48`}＝两 movq（x,y）＋两 mov（z：`0x6f87aa33`
//!   `[rec+8]`／`0x6f87aa3f` `[rec+0x14]`）＋脏位 `0x6f87aa42` ⇒ **resolver 契约＝变换
//!   两 3D 端点全 6 浮点含 z**（E13e §B 勘正消费）→门旗读站 `0x6f87aa49`（全镜像值站
//!   7 站＝**1 读＋6 回写**，e0313m「七读站」读法勘正）→六槽惰性恒等填充门序（E13e §A：
//!   门旗 [0x6fbf16e8]＝六槽已填位图 bit0..bit5；位 1 已填跳过／位 0 从 .rdata
//!   `0x6f95ac20`={1,0,0,0} movups×3 填 48B＋or 置位回写＝「填一次永跳」；六槽首行
//!   16b8/16ec/171c/174c/177c/17ac）→有序 25 直呼站＋恒等基装卸五站带钉源地址；顶点
//!   数学叶体双体转录（E13f：[`matrix_point_xform`]＝FUN_6f1aa530 矩阵×点含平移／
//!   [`translate_column_accum`]＝FUN_6f1ab2d0 平移列累加，累加序照抄体转录）；
//!   恒等基区值＝六槽各恒等 3×4 列主序 12 f32＝BSS 零页惰性填充（E13g §D 字节级闭合：
//!   物理形态 .data 未初始化尾、全镜像值站 18 站条带体私有闭包、C7 05 区内写站零命中）；
//!   wrapper vt 谱＝FUN_6f0e3970=vt+0x50／FUN_6f0e39e0=vt+0x54／FUN_6f0e3950=vt+0x5c
//!   （E13g §D 新录）；setter 域谱＝FUN_6f87b1b0=[rec+0x18]（AvgSegLen，自带置脏）／
//!   FUN_6f87b1d0/1e0=[rec+0x38] 记录级/索引级双 setter（E13g §E 新成员）。
//!   EV3 消费（第 62 轮 W3）：〔E13h〕六槽消费序三角角色＝`SLOT_ROLES`（恒等源
//!   slot0／保存槽 slot1·2·4／工作阵 slot3·5）＋`SLOT_STATE_OPS` 保存/装载/卸载十站
//!   命名表＋slot3/4/5 全镜像普查站表＋slot3 拷贝链/slot5 平移阵装配链锚（不接线；
//!   174c/17ac「非迷宫域零读站」EV2 读法勘正＝绘制段有写站与实参站）；〔E13i〕sqrt
//!   语境转录面 [`strip_quad_half_width`]（XY 段向量→f64 域精确 sqrt→0.001f 守卫
//!   jbe〔含无序→退化〕→单位垂直向量 z=0→×[rec+0x1c] 半宽基；ada8 以远体尾段
//!   加/减两支沿留）；〔E13j〕状态带 op 表＝`DEVICE_VT_OP_SPECTRUM` vt 槽谱＋双提交
//!   计数器＋直呼体/尾跳目标锚＋`TAIL_OP_SEQUENCE` 尾段 op 序（GL 面归设备带
//!   E-0254 不接线）；〔E13k/E13l〕[rec+0x38]=LightningColor ARGB 域名＋[0x6fbf16b0]
//!   噪声容器数据指针/atexit 析构登记勘正消费＝`fx_env::lightning` 注记与锚常量。
//! ④显式未决/UNPROVEN（缺席登记，不建模不猜测）——EV3 §G 沿留余额：
//!   - 回调 esi 目标实现体（resolver 变换业务真身，EV2 §E 体未 dump 沿留）＋resolver
//!     16 宿主业务域——产品 transform＝显式 resolver 注入（**非引擎复刻**）；token 置位
//!     而产品无变换体＝登记缺席（不写回、不清脏、不猜变换）；
//!   - 设备带 vt 槽体（vt+0x60/0x64/0x68/0x6c/0x70/0x74/0x78/0x98 派发目标体内部）＝
//!     GL 提交面归设备带 E-0254 沿留（EV3 §E 定谳止于 wrapper 与直呼体）；
//!   - FUN_6f0e53e0 待提交队列每帧冲刷体与 GL 施加站＝EV3 §G4 沿留；
//!   - FUN_6f87a410 噪声容器填充体逐指令＝EV3 §G5 沿留（定谳止于容器与混合环）；
//!   - [rec+0x1c] 宽度域写方＝EV3 §G6 沿留（半宽基消费面已转录，写方谱外）；
//!   - slot5 顶点装配 0x6f87ada8 以远（体尾段 ae7b..af13 加/减两支逐指令）＋叶体
//!     4+1 调用点数值向量面＝EV3 §G7 沿留（调用点指向已命名，位型/数值按需）；
//!   - 除数门 afcc/afd9 逐比较真值表（la/test 0x44＋jp 单支的逐 outcome 归属）＝档面
//!     记法「无序(NaN)保原值/其余替换 1.0f」止于语句级，逐位未定谳＝不建模；
//!   - GL 提交面汇合点（条带体直呼闭包 GL 零命中＝归设备带 E-0254 `FUN_6f0f0f30`
//!     GL_MODELVIEW 面；恒等装卸→基 A/B 槽写站 ctx+0x13c/0x16c→ctx+0xbe0=1 脏旗链
//!     对合在档不越证）。
//!
//! 驱动宿主（wf 走查体 vt 槽 12 面）＝运行期接线沿留，本模块零 bin/game_client 触碰。

use crate::world_runtime::fx_env::lightning::LightningRecord;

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

// ── 六槽惰性恒等填充门序（E13e §A；EV2 §1.2/§1.4/§1.5/§1.6 机械转录） ──

/// 门旗 .text imm32 值站恰 7（`e0313m` §2.6 站表；全在条带体内＝条带体独占门）。
/// EV2 §1.4 分类勘正：**读站恰 1**＝0x6f87aa49（[`GATE_READ_STATION`]）＋回写站 6
/// （a3 形 `mov [gate],eax`；e0313m「七读站」读法勘正）。
pub const GATE_VALUE_STATIONS: [u32; 7] = [
    0x6f87_aa4a,
    0x6f87_aa64,
    0x6f87_aa9a,
    0x6f87_aad0,
    0x6f87_ab06,
    0x6f87_ab3c,
    0x6f87_ab72,
];

/// 六门填充块静态结构（EV2 §1.5：test al,N; jne→跳过＝位 1 已填；位 0→movups×3
/// 填 48B＋or 置位回写＝「填一次永跳」；全段 18 movups／6 or／零 and 清位站）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GateFillBlock {
    /// 槽序（bit0..bit5 ↔ 槽 0..5）。
    pub slot: usize,
    /// 门旗位（1/2/4/8/0x10/0x20）。
    pub bit: u32,
    /// 槽首行写址（48B＝3×movups 16B）。
    pub slot_addr: u32,
    /// `test al,N; jne` 站。
    pub test_station: u32,
    /// `or eax,N` 站。
    pub or_station: u32,
    /// `mov [gate],eax` 回写站。
    pub writeback_station: u32,
    /// movups×3 行写站（row0/row1/row2＝槽首行/+0x10/+0x20）。
    pub movups_stations: [u32; 3],
}

/// 六门填充块（按门序 bit0→bit5；jne 目标＝下一 test 站＝跳过填充块，
/// 末块 jne 目标 `0x6f87ab92`＝迷宫尾 [`ST_MAZE_TAIL_BASE_A_LOAD`]）。
pub const GATE_FILL_BLOCKS: [GateFillBlock; 6] = [
    GateFillBlock {
        slot: 0,
        bit: 1,
        slot_addr: 0x6fbf_16b8,
        test_station: 0x6f87_aa4e,
        or_station: 0x6f87_aa59,
        writeback_station: 0x6f87_aa63,
        movups_stations: [0x6f87_aa5c, 0x6f87_aa6f, 0x6f87_aa7d],
    },
    GateFillBlock {
        slot: 1,
        bit: 2,
        slot_addr: 0x6fbf_16ec,
        test_station: 0x6f87_aa84,
        or_station: 0x6f87_aa8f,
        writeback_station: 0x6f87_aa99,
        movups_stations: [0x6f87_aa92, 0x6f87_aaa5, 0x6f87_aab3],
    },
    GateFillBlock {
        slot: 2,
        bit: 4,
        slot_addr: 0x6fbf_171c,
        test_station: 0x6f87_aaba,
        or_station: 0x6f87_aac5,
        writeback_station: 0x6f87_aacf,
        movups_stations: [0x6f87_aac8, 0x6f87_aadb, 0x6f87_aae9],
    },
    GateFillBlock {
        slot: 3,
        bit: 8,
        slot_addr: 0x6fbf_174c,
        test_station: 0x6f87_aaf0,
        or_station: 0x6f87_aafb,
        writeback_station: 0x6f87_ab05,
        movups_stations: [0x6f87_aafe, 0x6f87_ab11, 0x6f87_ab1f],
    },
    GateFillBlock {
        slot: 4,
        bit: 0x10,
        slot_addr: 0x6fbf_177c,
        test_station: 0x6f87_ab26,
        or_station: 0x6f87_ab31,
        writeback_station: 0x6f87_ab3b,
        movups_stations: [0x6f87_ab34, 0x6f87_ab47, 0x6f87_ab55],
    },
    GateFillBlock {
        slot: 5,
        bit: 0x20,
        slot_addr: 0x6fbf_17ac,
        test_station: 0x6f87_ab5c,
        or_station: 0x6f87_ab67,
        writeback_station: 0x6f87_ab71,
        movups_stations: [0x6f87_ab6a, 0x6f87_ab7d, 0x6f87_ab8b],
    },
];

/// 迷宫尾站 `mov ecx,0x6fbf16ec`（`0x6f87ab92`；＝第一直呼站 `0x6f0e3ad0` 的恒等源
/// 装填；门全置时末块 jne 直达此站）。imm32 站分类：恒等装卸/槽指针装填站（§G2
/// 地址归类在档、op 逐站命名沿留）。
pub const ST_MAZE_TAIL_BASE_A_LOAD: u32 = 0x6f87_ab92;

/// 条带体恒等基区（引擎管理器 BSS 区 `[0x6fbf16b8..0x6fbf17dc)`＋门旗
/// `[0x6fbf16e8]`；E13g §D：.data 未初始化尾＝BSS 零页〔文件映射尾 `0x6fbb8000`〕，
/// PE 文件零初始字节 ⇒ 产品缺省全零态＝字节级同形）。
///
/// 门旗＝六槽已填位图（bit0..bit5↔槽 0..5）；六槽各 48B＝12 f32，惰性恒等填充后
/// 平铺序列＝[1,0,0,0]×3 ＝ **3×4 列主序恒等**（[`matrix_point_xform`] 的 m[j·3+i]
/// 布局下 col0=(1,0,0)/col1=(0,1,0)/col2=(0,0,1)/平移列=(0,0,0)；摘要「恒等 3×4」
/// 语义值定谳，物理序列以 movups×3 同常量三写为准）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StripIdentityBasis {
    /// 门旗 `[0x6fbf16e8]`（已填位图；BSS 初值 0）。
    pub gate: u32,
    /// 六槽各 12 f32（BSS 零页形态：未填充＝零）。
    pub slots: [[f32; 12]; 6],
}

impl Default for StripIdentityBasis {
    fn default() -> Self {
        Self {
            gate: 0,
            slots: [[0.0f32; 12]; 6],
        }
    }
}

/// movups×3 恒等填充（EV2 §1.2/§1.5：同一 16B 常量 [`IDENT_ROW_CONST`] 三写
/// row0/row1/row2＝48B）。
fn fill_slot_identity(slot: &mut [f32; 12]) {
    slot[0..4].copy_from_slice(&IDENT_ROW_CONST);
    slot[4..8].copy_from_slice(&IDENT_ROW_CONST);
    slot[8..12].copy_from_slice(&IDENT_ROW_CONST);
}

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

/// 变换后端点对（E13e §B 分派协议：**两 3D 端点全 6 浮点含 z**）。
///
/// 引擎出参预置：调用前两端点全值已装入出参缓冲（装填站 0x6f87a9f2 movq start.xy／
/// `ST_Z_BUFFER_LOAD_START` start.z／0x6f87aa11 movq end.xy／`ST_Z_BUFFER_LOAD_END`
/// end.z）⇒ 产品以记录现值预置 [`StripEndpointPair`] 后交 resolver。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StripEndpointPair {
    /// 出参 edx=&[esp+0x3c]：start 全 3 浮点（x,y@0x3c..0x44＋z@0x44；
    /// 写回 `0x6f87aa29 movq [edi]`＋`0x6f87aa33 mov [edi+8]`）。
    pub start: [f32; 3],
    /// 出参栈参=&[esp+0x30]：end 全 3 浮点（x,y@0x30..0x38＋z@0x38；
    /// 写回 `0x6f87aa3a movq [edi+0xc]`＋`0x6f87aa3f mov [edi+0x14]`）。
    pub end: [f32; 3],
}

impl Default for StripEndpointPair {
    fn default() -> Self {
        Self {
            start: [0.0; 3],
            end: [0.0; 3],
        }
    }
}

/// 条带端点变换 resolver（显式注入口径，**非引擎复刻**）。
///
/// 引擎回调＝`[rec+0x84]` 函数指针＋`[rec+0x88]` ctx，分派站 `0x6f87aa1d call esi`
/// （ecx=ctx，edx/栈=两端点出参缓冲；**resolver 契约＝就地变换全 6 浮点含 z**，
/// E13e §B）；回调体外部安装（柄壳族 `FUN_6f76f5a0` 经 `FUN_6f87b200` 装配）且实现体
/// 体未 dump（EV2 §E 越证面沿留）＝业务未定谳 ⇒ 产品以本 resolver 承载「token/ctx
/// →变换后 3D 端点对」的解析，由调用方显式注入。token 置位而 resolver 不产值＝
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
    /// 门旗读站（`0x6f87aa49 mov eax,[0x6fbf16e8]`；每记录体调用各读一次＝全镜像
    /// 值站唯一读站，EV2 §1.4）。
    GateRead { value: u32 },
    /// 门位填充（E13e §A：位 0 未填→movups×3 填 48B＋or 置位回写；块静态结构见
    /// [`GATE_FILL_BLOCKS`]；每块一次、填后永跳）。
    GateFill {
        /// 槽序（bit0..bit5 ↔ 槽 0..5）。
        slot: usize,
        /// 门旗位。
        bit: u32,
        /// 槽首行写址（48B）。
        slot_addr: u32,
    },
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
    /// 门旗末值（submit 收尾时基区 [`StripIdentityBasis::gate`]；逐记录读值在
    /// journal `GateRead` 事件上）。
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
/// **每记录提交体骨架 `FUN_6f87a9d0`**（E13b/E13d/E13e/E13f/E13g 消费；只承载已定谳
/// 机制/数据面）：①回调分派段（token≠0→出参预置＋resolver 命中→写回五站
/// {x,y movq×2＋z mov×2＋脏位}；token=0→跳过）；②门旗读站；③六槽惰性恒等填充门序
/// （位 0→填 48B 恒等＋or 置位回写＝「填一次永跳」）；④有序 25 站 trace（恒等装卸
/// 站带钉）。resolver 契约＝变换两 3D 端点全 6 浮点含 z（E13e §B）。
pub fn submit_strips(
    records: &mut [LightningRecord],
    basis: &mut StripIdentityBasis,
    mut resolve: Option<&mut StripEndpointResolver<'_>>,
) -> StripSubmitReport {
    let mut report = StripSubmitReport::default();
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
                    // 出参预置（装填站 0x6f87a9f2 movq start.xy／0x6f87a9fc start.z／
                    // 0x6f87aa11 movq end.xy／0x6f87aa03 end.z）：两端点全 6 浮点
                    // 先装入出参缓冲再交回调变换
                    let mut pair = StripEndpointPair {
                        start: records[i].start,
                        end: records[i].end,
                    };
                    resolver(token, ctx, &mut pair);
                    // 写回面＝记录基五站 {0x0,0x8,0xc,0x14,0x48}（EV2 §1.3 完备枚举）：
                    // 两 movq（0x6f87aa29 [rec..+8) / 0x6f87aa3a [rec+0xc..+0x14)）＝
                    // start/end.x,y＋两 mov z 写回（0x6f87aa33 [rec+8]／0x6f87aa3f
                    // [rec+0x14]）＋脏位回置
                    records[i].start[0] = pair.start[0];
                    records[i].start[1] = pair.start[1];
                    records[i].start[2] = pair.start[2];
                    records[i].end[0] = pair.end[0];
                    records[i].end[1] = pair.end[1];
                    records[i].end[2] = pair.end[2];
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
        // ②门旗读站（0x6f87aa49 mov eax,[0x6fbf16e8]）＝每记录体调用各读一次
        // （EV2 §1.4：全镜像值站唯一读站）
        let read = basis.gate;
        report
            .journal
            .push(LightningStripEvent::GateRead { value: read });
        // ③六槽惰性恒等填充门序（E13e §A；0x6f87aa4e..0x6f87ab92）：位 1 已填→jne
        // 跳过；位 0→movups×3 填 48B 恒等＋or 置位＋回写门旗（eax 寄存器流＝读值
        // 起步逐块 or 累积、每块回写一次；全段零 and 清位站＝填一次永跳）
        let mut eax = read;
        for block in GATE_FILL_BLOCKS.iter() {
            if eax & block.bit != 0 {
                continue; // test al,N; jne（位 1 已填＝跳过填充块）
            }
            fill_slot_identity(&mut basis.slots[block.slot]);
            eax |= block.bit; // or eax,N（0x6f87aa59 族）
            basis.gate = eax; // mov [0x6fbf16e8],eax（0x6f87aa63 族回写站）
            report.journal.push(LightningStripEvent::GateFill {
                slot: block.slot,
                bit: block.bit,
                slot_addr: block.slot_addr,
            });
        }
        // 迷宫尾站 0x6f87ab92 mov ecx,0x6fbf16ec（恒等源装填）→第一直呼站 seq0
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
    report.gate_value = basis.gate;
    report
}

// ── 顶点数学叶体双体转录（E13f；EV2 §4 全转录对拍 REA job ev_3a23c002…/ev_cad0beeb…） ──

/// **`FUN_6f1aa530(out=ECX, v=EDX, m=[esp+4])`**＝3×4 列主序矩阵×点含平移（E13f；
/// 体 [0x6f1aa530, 0x6f1aa5cd) 158 B，callees 空表双证，返回 EAX=out，RET 4）：
/// `out[i] = Σ_j m[j·3+i]·v[j] + m[9+i]`（i=0..2；第四列 m[9..11]＝平移，
/// E-0265 在档公式逐项对合）。
///
/// **累加序照抄体转录**（EV2 §4 全转录；j=1 项先行——i=0 段 `0x6f1aa54b
/// movss xmm1,[eax+0xc]`；i=1/2 段 j=0 项先行，单加法对 IEEE 可交换＝位型恒等，
/// 统一 j1 先形式）：`out[i] = ((m[3+i]·v1 + m[i]·v0) + m[6+i]·v2) + m[9+i]`
/// （通式 m[j·3+i]：j=0→m[i]、j=1→m[3+i]、j=2→m[6+i]）。
///
/// 条带体绘制中段 4×call（站 0x6f87ac67/acad/af44/af8f）指向本体；各调用点的
/// 操作数（矩阵/向量实例）未定谳＝不接线不猜测（缺席登记面）。
pub fn matrix_point_xform(v: &[f32; 3], m: &[f32; 12]) -> [f32; 3] {
    let mut out = [0.0f32; 3];
    for i in 0..3 {
        let acc = m[3 + i] * v[1] + m[i] * v[0];
        let acc = acc + m[6 + i] * v[2];
        out[i] = acc + m[9 + i];
    }
    out
}

/// **`FUN_6f1ab2d0(M=ECX, v=[esp+4])`**＝平移列累加＝T(v)·M 复合的平移增量式
/// （E13f；体 [0x6f1ab2d0, 0x6f1ab365) 150 B，写站恰 [ecx+0x24/0x28/0x2c] 三条
/// ＝M[9..11]，RET 4；E-0235『平移列+=M·v』／E-0302『M←T(−P)·M 内联同体』对合）：
/// `M[9+i] += Σ_j M[j·3+i]·v[j]`，累加序与 [`matrix_point_xform`] 同形
/// （体转录 `0x6f1ab2d6 movss xmm1,[ecx+0xc]` 族 j1 先：
/// `M[9+i] = ((M[3+i]·v1 + M[i]·v0) + M[6+i]·v2) + M[9+i]`）。
///
/// 基九元 M[0..9] 零触碰；域分立双模型注记：`game_hud::minimap` 对同址体持
/// E-0333 语义级模型（经 FUN_6f0d0c20 复合的状态块视图），本模块＝e0313o 体级
/// 逐指令位型——收敛评估归重复点欠账登记（不改他窗文件）。条带体绘制尾段
/// 1×call（站 0x6f87b041）指向本体，操作数未定谳不接线。
pub fn translate_column_accum(m: &mut [f32; 12], v: &[f32; 3]) {
    for i in 0..3 {
        let acc = m[3 + i] * v[1] + m[i] * v[0];
        let acc = acc + m[6 + i] * v[2];
        m[9 + i] = acc + m[9 + i];
    }
}

// ── E13g 注记升级锚（EV2 §2/§3；装配谱外成员与柄壳族） ──

/// 记录级 `[rec+0x18]` f32 setter `FUN_6f87b1b0`（24 B；AvgSegLen setter＝域偏移
/// 补钉 +0x18 与 `LightningRecord::avg_seg_len` 在档对合；写站 `0x6f87b1b8`
/// `movss [ecx+0x18],xmm0`＋**自带置脏** `0x6f87b1bd mov [ecx+0x48],1`）。
pub const FN_SETTER_ASL_18: u32 = 0x6f87_b1b0;
/// 记录级 `[rec+0x38]` dword setter `FUN_6f87b1d0`（16 B；**无置脏站**；域业务名
/// 未定谳＝§G5 沿留，产品不建模）。
pub const FN_SETTER_38_REC: u32 = 0x6f87_b1d0;
/// 索引级 `[rec+0x38]` setter `FUN_6f87b1e0`（22 B；`[mgr+8]` 数组按栈参取记录；
/// sister 柄壳 `FUN_6f76f580` callee＝`0x6f76f593`）。
pub const FN_SETTER_38_INDEXED: u32 = 0x6f87_b1e0;
/// resolver 纯转发柄壳 `FUN_6f76f5a0`（24 B；E13e/EV2 §3：`push [ebp+8]` ctx→
/// 第三参＋push edx＋push ecx 透传→getter `FUN_6f766760`→`call FUN_6f87b200`
/// 索引式装配→ret 4＝实参链 (ecx=记录索引, edx=callback, 栈=ctx)）。
pub const FN_RESOLVER_SHELL: u32 = 0x6f76_f5a0;
/// sister 柄壳 `FUN_6f76f580`（28 B；(ecx=索引, [esp+4]=值)→`call FUN_6f87b1e0`
/// 索引级 setter；E8 caller 恰 2 站 0x6f1f5e76/0x6f6b2ba2）。
pub const FN_SISTER_SHELL: u32 = 0x6f76_f580;
/// .data 文件映射尾 VA（E13g §D：rawsz 0x5f000＜vsize 0xa163c ⇒ 基区
/// `[0x6fbf16b8..0x6fbf17dc)` 全在未初始化尾＝BSS 零页，e0300 增补十七先例同类）。
pub const DATA_RAW_TAIL_VA: u32 = 0x6fbb_8000;

// ── E13h 六槽消费序三角角色（SPLAT-STRIP-EV3 §A/§C；SLOT_ROLES＋保存/装载/卸载
//    站表；不接线——绘制段装配消费体＝条带体自身，产品工作阵建模归运行期接线窗） ──

/// 六槽角色（EV3 §A 定谳：恒等源/保存槽/工作阵三角分派）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StripSlotRole {
    /// 恒等源：装载基 A/B 的真值源（迷宫恒等填充对它系真值写入）。
    IdentitySource,
    /// 保存槽：状态前段保存设备态、恢复段回载（迷宫恒等填充＝每次提交被保存值
    /// 覆写的死填充）。
    SaveSlot {
        /// 被保存的设备域 ctx 偏移基（基 B=0x16c／基 A=0x13c／矩阵槽带=0x1a4）。
        device_domain: u32,
    },
    /// 工作阵：绘制段写入的顶点变换/纹理平移阵（恒等初值被同段覆写）。
    WorkMatrix {
        /// 装配来源槽地址（slot3←slot2 `0x6fbf171c`；slot5←slot0 `0x6fbf16b8`）。
        source_slot: u32,
    },
}

/// 六槽消费序角色表（槽序 bit0..bit5 ↔ 槽 0..5；槽地址＝[`GATE_FILL_BLOCKS`]
/// `slot_addr` 对合）。EV3 §A 定谳：174c/17ac「非迷宫域零读站」＝EV2 §2.2 普查名单
/// 漏两址勘正——两槽在迷宫域零站成立，但绘制段各有写站与实参站（消费体＝条带体自身）。
pub const SLOT_ROLES: [StripSlotRole; 6] = [
    // slot0 `0x6fbf16b8`：恒等源（abb2/abb7→vt+0x54 装载基 B；abbc/abc1→vt+0x50 装载基 A）
    StripSlotRole::IdentitySource,
    // slot1 `0x6fbf16ec`：设备基 B（ctx+0x16c）保存槽
    StripSlotRole::SaveSlot {
        device_domain: 0x16c,
    },
    // slot2 `0x6fbf171c`：设备基 A（ctx+0x13c）保存槽
    StripSlotRole::SaveSlot {
        device_domain: 0x13c,
    },
    // slot3 `0x6fbf174c`：顶点变换工作阵（←slot2；`0x6f87abdd push`＝FUN_6f1aa530 栈参 m）
    StripSlotRole::WorkMatrix {
        source_slot: 0x6fbf_171c,
    },
    // slot4 `0x6fbf177c`：设备矩阵槽带 idx0（ctx+0x1a4+idx·0x40B）保存槽
    StripSlotRole::SaveSlot {
        device_domain: 0x1a4,
    },
    // slot5 `0x6fbf17ac`：纹理平移阵工作槽（←slot0 拷贝＋FUN_6f1ab2d0→vt+0x5c 卸载）
    StripSlotRole::WorkMatrix {
        source_slot: 0x6fbf_16b8,
    },
];

/// slot3 `0x6fbf174c` 全镜像值站恰 6（EV3 §1 普查：ab01 迷宫 movups 写＋abd9 绘制段
/// movdqu 行 0 写＋abde/ac9c/af40/af4a push imm 实参站）。
pub const SLOT3_ADDR: u32 = 0x6fbf_174c;
pub const SLOT3_CENSUS_STATIONS: [u32; 6] = [
    0x6f87_ab01,
    0x6f87_abd9,
    0x6f87_abde,
    0x6f87_ac9c,
    0x6f87_af40,
    0x6f87_af4a,
];
/// slot4 `0x6fbf177c` 全镜像值站恰 3（ab37 迷宫写＋aba7 保存装填＋b0e9 恢复装填；
/// EV2 §2.2 ARG_177C 在档对合）。
pub const SLOT4_ADDR: u32 = 0x6fbf_177c;
pub const SLOT4_CENSUS_STATIONS: [u32; 3] = [0x6f87_ab37, 0x6f87_aba7, 0x6f87_b0e9];
/// slot5 `0x6fbf17ac` 全镜像值站恰 4（ab6d 迷宫写＋aff0 装填＋b017 movdqu 写＋
/// b047 卸载装填）。
pub const SLOT5_ADDR: u32 = 0x6fbf_17ac;
pub const SLOT5_CENSUS_STATIONS: [u32; 4] = [0x6f87_ab6d, 0x6f87_aff0, 0x6f87_b017, 0x6f87_b047];

/// 保存/装载/卸载站 op 命名（EV3 §3 站表十站；`load_station`＝mov imm32 指令起点，
/// `call_station`＝[`STRIP_BODY_STATIONS`] seq 对合）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SlotStateOp {
    /// mov imm32 起点（槽指针装填指令地址）。
    pub load_station: u32,
    /// call 站（wrapper/直呼 callee 调用点）。
    pub call_station: u32,
    /// callee。
    pub callee: u32,
    /// 操作槽地址。
    pub slot_addr: u32,
    /// op 语义（EV3 §3 站表原句）。
    pub op: &'static str,
}

/// 站间 mov 十站命名表（EV3 §C：前段五站＋slot5 装配两站＋恢复三站；b008＝b007
/// `mov ecx,0x6fbf16b8` 的 imm 起点＝恒等源站〔属 abb2 站；EV2 已按地址归类、EV3 补
/// op 语义〕）。前段 mov imm32 站恰 5＝互斥完备（[`FRONT_SEGMENT_STATIONS`]）。
pub const SLOT_STATE_OPS: [SlotStateOp; 10] = [
    SlotStateOp {
        load_station: 0x6f87_ab92,
        call_station: 0x6f87_ab97,
        callee: 0x6f0e_3ad0,
        slot_addr: ADDR_IDENT_SRC_END_BASE_B,
        op: "设备基 B 保存→slot1（直呼 FUN_6f0e73c0，ctx+0x16c）",
    },
    SlotStateOp {
        load_station: 0x6f87_ab9c,
        call_station: 0x6f87_aba1,
        callee: 0x6f0e_3a00,
        slot_addr: ADDR_IDENT_SRC_END_BASE_A,
        op: "设备基 A 保存→slot2（直呼 FUN_6f0e7340，ctx+0x13c）",
    },
    SlotStateOp {
        load_station: 0x6f87_aba6,
        call_station: 0x6f87_abad,
        callee: 0x6f0e_39f0,
        slot_addr: ADDR_IDENT_SRC_THIRD,
        op: "矩阵槽带 0 保存→slot4（直呼 FUN_6f0e7260，ctx+0x1a4）",
    },
    SlotStateOp {
        load_station: 0x6f87_abb2,
        call_station: 0x6f87_abb7,
        callee: FN_BASE_B_WRAPPER,
        slot_addr: ADDR_IDENT_SRC_START,
        op: "恒等装载→设备基 B（vt+0x54）",
    },
    SlotStateOp {
        load_station: 0x6f87_abbc,
        call_station: 0x6f87_abc1,
        callee: FN_BASE_A_WRAPPER,
        slot_addr: ADDR_IDENT_SRC_START,
        op: "恒等装载→设备基 A（vt+0x50）",
    },
    SlotStateOp {
        load_station: 0x6f87_afef,
        call_station: 0x6f87_b041,
        callee: 0x6f1a_b2d0,
        slot_addr: SLOT5_ADDR,
        op: "平移列累加（纹理平移阵）＝translate_column_accum 装配（slot5）",
    },
    SlotStateOp {
        load_station: 0x6f87_b046,
        call_station: 0x6f87_b04d,
        callee: FN_THIRD_IDENTITY,
        slot_addr: SLOT5_ADDR,
        op: "vt+0x5c 槽带装载（slot5 卸载）",
    },
    SlotStateOp {
        load_station: 0x6f87_b0d4,
        call_station: 0x6f87_b0d9,
        callee: FN_BASE_B_WRAPPER,
        slot_addr: ADDR_IDENT_SRC_END_BASE_B,
        op: "基 B 恢复（vt+0x54，←slot1）",
    },
    SlotStateOp {
        load_station: 0x6f87_b0de,
        call_station: 0x6f87_b0e3,
        callee: FN_BASE_A_WRAPPER,
        slot_addr: ADDR_IDENT_SRC_END_BASE_A,
        op: "基 A 恢复（vt+0x50，←slot2）",
    },
    SlotStateOp {
        load_station: 0x6f87_b0e8,
        call_station: 0x6f87_b0ef,
        callee: FN_THIRD_IDENTITY,
        slot_addr: ADDR_IDENT_SRC_THIRD,
        op: "vt+0x5c 槽带 0 恢复（←slot4）",
    },
];

/// 状态前段保存/装载五站 imm32 起点恰 5（EV3 §C 互斥完备断言面：
/// [0x6f87ab92, 0x6f87abc6)＝保存三站＋恒等装载两站）。
pub const FRONT_SEGMENT_STATIONS: [u32; 5] = [
    0x6f87_ab92,
    0x6f87_ab9c,
    0x6f87_aba6,
    0x6f87_abb2,
    0x6f87_abbc,
];

/// slot3 工作阵拷贝链三行（EV3 §1.2：movdqu slot2 三行 `0x6fbf171c/172c/173c`→
/// slot3 `0x6fbf174c/175c/176c`＝保存的基 A 阵复制→条带顶点按保存的基 A 阵变换
/// 〔设备基已先置恒等〕）。
pub const SLOT3_COPY_ROWS: [(u32, u32); 3] = [
    (0x6f87_abc6, 0x6f87_abd5), // 171c→174c 行 0
    (0x6f87_abe2, 0x6f87_abea), // 172c→175c 行 1
    (0x6f87_abf2, 0x6f87_abfa), // 173c→176c 行 2
];
/// `push 0x6fbf174c`（EV3 §1.2 站 0x6f87abdd＝[`matrix_point_xform`] 栈参 m＝顶点
/// 变换矩阵；af3f/af49 循环内同参复用）。
pub const ST_SLOT3_M_PUSH: u32 = 0x6f87_abdd;

/// slot5 纹理平移阵装配链锚（EV3 §1.3 [0x6f87afc7, 0x6f87b052)；除数门逐比较真值
/// 表未定谳＝沿留，只钉站序与操作数地址）。链序＝除数门（ucomiss [esi+0x40]
/// TexCoordScale vs 0.0f→替换支 1.0f）→相位 `[esi+0x7c]` ÷除数→slot5←slot0 三行
/// movdqu（b004/b01b/b031→b013/b029/b039）→v=(&[esp+0x3c]) z/pad 清零→相位取负
/// （xorps −0.0 mask）存 `[esp+0x40]`→[`translate_column_accum`]→vt+0x5c 卸载。
pub const ST_TEX_DIVISOR_UCOMISS: u32 = 0x6f87_afcc;
/// 除数替换支 `movss xmm0,[0x6f950d8c]`（=1.0f）。
pub const ST_TEX_DIVISOR_SUBST_1: u32 = 0x6f87_afd9;
/// 相位装载 `movss xmm1,[esi+0x7c]`。
pub const ST_TEX_PHASE_LOAD: u32 = 0x6f87_afe1;
/// 相位除法 `divss xmm1,xmm0`。
pub const ST_TEX_PHASE_DIV: u32 = 0x6f87_afea;
/// 平移向量 v z 槽清零 `[esp+0x44]=0`。
pub const ST_TEX_V_CLEAR_Z: u32 = 0x6f87_aff4;
/// 平移向量 v pad 清零 `[esp+0x48]=0`。
pub const ST_TEX_V_CLEAR_PAD: u32 = 0x6f87_affc;
/// 相位取负 `xorps xmm1,[0x6f95a590]`（−0.0×4 lane mask）。
pub const ST_TEX_PHASE_NEG: u32 = 0x6f87_b00c;
/// 取负相位存 v.y `movss [esp+0x40],xmm1`。
pub const ST_TEX_PHASE_STORE: u32 = 0x6f87_b023;
/// 平移向量 v 缓冲基 `[esp+0x3c]`＝(变换后 start.x〔EV2 §B 出参缓冲残留〕, −uv 相位, 0)。
pub const TEX_TRANSLATE_V_BUF: u32 = 0x3c;

// ── E13i sqrt 调用语境与条带 quad 半宽基（SPLAT-STRIP-EV3 §D） ──

/// 条带体内 sqrt 调用站恰 1（0x6f87ad13＝[`STRIP_BODY_STATIONS`] seq7；thunk E8 全库
/// caller 普查＝CRT 通用 sqrt thunk 全图共用〔摘要 §4.1 机械计数 173 站；档面 §D
/// 「150 站」＝转录笔误候选，以摘要为准〕——「唯一导入触点」读法勘正＝导入表项唯一
/// ≠调用站唯一）。
pub const STRIP_SQRT_STATION: u32 = 0x6f87_ad13;
/// sqrt IAT 槽 `[0x6f94e424]`（＝[`SQRT_IMPORT_TARGET`]；在档 thunk 0x6f771f7a
/// `ff2524e4946f` re-pin）。
pub const SQRT_IAT_SLOT: u32 = 0x6f94_e424;
/// sqrt 语境转录窗口（EV3 §D [0x6f87acb1, 0x6f87ada8)；ada8 以远＝体尾段
/// ae7b..af13 加/减两支沿留）。
pub const SQRT_CONTEXT_BEGIN: u32 = 0x6f87_acb1;
pub const SQRT_CONTEXT_END: u32 = 0x6f87_ada8;
/// 0.001f 守卫常量 `[0x6f956678]`（位型 `6f12833a`＝LE 0x3A83126F；jbe＝CF|ZF
/// 含无序→NaN len 走退化支）。
pub const ADDR_SQRT_GUARD_0_001: u32 = 0x6f95_6678;
/// f32 常量带锚（EV3 §D）：1.0f=`[0x6f950d8c]`／0.5f=`[0x6f950d88]`／0.0f=
/// `[0x6f950d84]`／255.0f=`[0x6f956ab0]`（SetLightningColor 打包常量对合）／
/// −0.0 mask=`[0x6f95a590]`（00000080×4 lane）。
pub const ADDR_F32_1_0: u32 = 0x6f95_0d8c;
pub const ADDR_F32_0_5: u32 = 0x6f95_0d88;
pub const ADDR_F32_0_0: u32 = 0x6f95_0d84;
pub const ADDR_F32_255_0: u32 = 0x6f95_6ab0;
pub const ADDR_NEG_ZERO_MASK: u32 = 0x6f95_a590;
/// 记录宽度域偏移 `[rec+0x1c]`（半宽基乘数；写方谱外＝EV3 §G6 沿留）。
pub const REC_WIDTH_OFF: u32 = 0x1c;

/// **条带 quad 半宽基转录**（E13i；EV3 §D 调用语境 [0x6f87acb1, 0x6f87ada8) 机械
/// 转录）：`dx = end.x−start.x`、`dy = end.y−start.y`（XY 平面段向量；出参缓冲槽位
/// ＝EV2 §B 分派协议对合）→ −dy（xorps −0.0 mask）→ `dy²+dx²+0`（mulss×2＋addss×2
/// 序）→ **cvtps2pd 升 f64 → CRT `_libm_sse2_sqrt_precise` → cvtsd2ss 回 f32＝双精度
/// 域精确 sqrt**（非 f32 sqrtss 路）→ comiss 守卫 `0.001f`（`jbe`＝CF|ZF：≤ 或无序
/// →退化支，NaN len 保持原始 dx,−dy 且 z=0）→ 归一化 `inv=1.0f/len`＋
/// `z = inv×0.0f`＝**XY 单位垂直向量 z 恒 0** → ×[rec+0x1c] 宽度＝**条带 quad 半宽
/// 基**（体尾段 0x6f87ae7b..af13 沿法线加/减双顶点偏移＝ada8 以远沿留不建模；
/// 0.5f=[0x6f950d88] 对配常量在档）。返回 `(半宽基 [f32;3], len)`。
pub fn strip_quad_half_width(start: &[f32; 2], end: &[f32; 2], width: f32) -> ([f32; 3], f32) {
    let dx = end[0] - start[0]; // 0x6f87acc7 subss
    let dy = end[1] - start[1]; // 0x6f87acd7 subss
    let ndy = -dy; // 0x6f87aced xorps [0x6f95a590]（−0.0×4 lane mask）
    let l2 = ndy * ndy + dx * dx + 0.0; // 0x6f87acfd..ad0c mulss×2＋addss×2 序
    // 0x6f87ad10 cvtps2pd → 0x6f87ad13 CRT sqrt → 0x6f87ad24 cvtsd2ss（f64 域精确）
    let len = (f64::from(l2).sqrt()) as f32;
    // 0x6f87ad28 comiss [0x6f956678]=0.001f ＋ 0x6f87ad2f jbe（CF|ZF：≤ 或无序→退化支）
    let (nx, ny, nz) = if len > 0.001 {
        let inv = 1.0f32 / len; // 0x6f87ad31/ad39 movss 1.0f＋divss
        (dx * inv, ndy * inv, inv * 0.0) // ad40/ad44/ad4c（z＝inv×0.0f 恒 0）
    } else {
        // 0x6f87ad52 退化支＝原始 dx,−dy＋z=0（[esp+0x28] 存值）
        (dx, ndy, 0.0)
    };
    let half = [nx * width, ny * width, nz * width]; // 0x6f87ad58..ad75 ×[rec+0x1c]
    (half, len)
}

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
/// 脏标记＋延迟待提交队列体 `FUN_6f0e53e0`（261B：条目 +0x10 脏位置 1＋通道入
/// [ecx+0x24] 向量＋值入 [ecx+4] 向量；每帧冲刷体＝EV3 §G4 沿留）。
pub const FN_DIRTY_PENDING_ENQUEUE: u32 = 0x6f0e_53e0;
/// 状态弹回遍历体 `FUN_6f0e6250`（373B：[edi+0x18] 栈深逆序、20B/条目、条目 +0x10
/// 门＋movq 值回写＝通道缓存弹回复原；FUN_6f0e36c0 尾跳目标）。
pub const FN_STATE_POP_BODY: u32 = 0x6f0e_6250;
/// 设备域容器尾插体 `FUN_6f0e63d0`（FUN_6f0e36d0 尾跳目标；[ecx+8]→[ecx+0x14]
/// 容器，4c00/5c60 增容）。
pub const FN_CONTAINER_PUSHBACK_BODY: u32 = 0x6f0e_63d0;
/// 条带绘制提交 wrapper 形 `FUN_6f0e35b0`（138B：栈参 5 项零归一 cmove 后 vt+0x68
/// 派发，11 栈参 ret 0x2c；调用形 b0b5＝ecx=[rec+0x5c]、edx=[rec+0x60] 顶点缓冲、
/// 栈 {0xc,0…0,[rec+0x6c],8,0,0,0}）。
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

/// 显式缺席登记面（E13c–E13l 消费后余额＝EV3 §G 沿留；
/// 本模块零建模零猜测的边界清单）。
pub const ABSENT_FACES: [&str; 8] = [
    "回调 esi 目标实现体（resolver 变换业务真身，EV2 §E 体未 dump）＋resolver 16 宿主业务域＝resolver 显式注入口径非引擎复刻",
    "设备带 vt 槽体（vt+0x60/0x64/0x68/0x6c/0x70/0x74/0x78/0x98 派发目标体内部）＝GL 提交面归设备带 E-0254 沿留（EV3 §E 定谳止于 wrapper 与直呼体）",
    "FUN_6f0e53e0 待提交队列每帧冲刷体与 GL 施加站＝EV3 §G4 沿留",
    "FUN_6f87a410 噪声容器填充体逐指令＝EV3 §G5 沿留（定谳止于容器与混合环）",
    "[rec+0x1c] 宽度域写方＝EV3 §G6 沿留（半宽基消费面已转录，写方谱外）",
    "slot5 顶点装配 0x6f87ada8 以远（体尾段 ae7b..af13 加/减两支逐指令）＋叶体 4+1 调用点数值向量面＝EV3 §G7 消费窗按需",
    "除数门 afcc/afd9 逐比较真值表（la/test 0x44＋jp 单支逐 outcome 归属）＝档面语句级记法止步，逐位未定谳不建模",
    "驱动宿主运行期接线（wf 走查体 vt 槽 12 op0x14 面）＝bin/game_client 零触碰沿留；GL 提交面汇合点＝设备带 E-0254 不越证",
];
