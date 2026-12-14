//! 世界血条发射体系＝CSimpleStatusBar（简单帧克隆）纯核（E-0264 增补五 HEALTHBAR-EV §D
//! 契约 V1–V7 消费·w44 第54轮 HPBAR-W 写码窗；纯消费零新 REA job）。
//!
//! # 证据契约（`docs/evidence/e0264.md` 增补五 §A–D；摘要
//! `evidence/summaries/e0264e-healthbar-ev.txt` 69/69；探针 `probe_e0264e_healthbar_ev.py`）
//!
//! 血条对象类＝CSimpleStatusBar（0x138B/实例；vt [`VT_SIMPLE_STATUS_BAR`] 29 槽／vt−4＝COL
//! [`COL_SIMPLE_STATUS_BAR`]→TD [`TD_SIMPLE_STATUS_BAR`]／vt 尾 PDB 串 [`PDB_STR`]，同串＝帧克隆
//! 分配 tag）。每血条实例＝按名克隆的 SimpleFrame（0xe8B）＋本类包装；「分段着色 quad」本体＝
//! 该简单帧的绘制（帧绘制链＝E-0333 Draw 域在档，不在本刀）。
//!
//! - **V1 纯核**（ctor [`FN_CTOR`] / vt+27 [`FN_SET_MIN_MAX_VALUE`] / vt+28 [`FN_GET_RATIO`]）：
//!   ctor 域表 {+0x124 脏=0、+0x128 min=0、+0x12c max=100.0f、+0x130 val=50.0f、+0x134 挂帧=0}；
//!   SetMinMaxValue＝comiss 双钳序（v 介于则取 v、超界取界）→写 +0x130＋[+0x124]=1；
//!   GetRatio＝(cur−min)/(max−min)（divss，IEEE 语义）。
//! - **V2 attach**（[`FN_ATTACH`]）：旧帧 vt+8(1) 解绑→FUN_6f0bf9a0(frame,this,1)→[帧+0xe4]=1
//!   →[this+0x134]=帧＋脏旗（解绑在绑前，[`AttachStep`] 序）。
//! - **V3 谓词**（[`FN_PREDICATE`] 门序全序）：门1 [`FN_GATE1`]≠0→[+0xc]=1＋返 1→门2
//!   [`FN_GATE2`]==0→返 1→生命比 vs 0.6f 低于→inc[+8]、==3→返 0 不置显旗→race 字母门
//!   （byte[unit+0x33]−0x41≤0x19，仅 'A'..'Z'）→[unit+0x5c]&0x40000000 门→0.3f 站→vt+0x12c/
//!   vt+0x130→安全比 vs [+4] 阈值 jb→返 1→显支 [+0x10]=1＋返 0（返值＝「已处理」）。
//! - **V4 安装体**（[`FN_INSTALLER`]）：七参注册形 (cb,[`REG_KIND`],&ctx,arg1,\*arg2,\*arg3,
//!   [`REG_TAG`])→[`FN_FACTORY`]（E8 站 [`INSTALL_REG_CALLSITE`]；ret 0x10、零 E8 caller；
//!   两处理器表 [`PROC_ROW1_VA`]/[`PROC_ROW2_VA`] 槽 9 同值）。
//! - **V5 受击暂显防抖**（[`FN_HIT_DEBOUNCE`]）：+0x20&0x1000→FUN_6f5e60b0≠0→[+0x158]=0
//!   否则 inc；≥3→FUN_6f0434f0(&[+0x184])＋[`FN_BROADCAST`]（vt+0xec→FUN_6f673200(
//!   [`BROADCAST_KEY`])→FUN_6f662bf0 隐藏广播）。
//! - **V6 池增容**（[`FN_POOL_GROW`]）：逐新槽 FUN_6f120628(0x138,[`POOL_ALLOC_TAG_VA`],
//!   0x3f,0)→ctor→皮肤基名（缺省 [`SKIN_DEFAULT_HPBAR_SMALL`]）→按名克隆（[`FN_CLONE_BY_NAME`]：
//!   [+0x134]≠0 短路返 1；0xe8B 分配→构造→注册表按名查→查名败→vt+8(1) 释放返 0）；帧名
//!   指针表 [`FRAME_NAME_TABLE_VA`] 六项。
//! - **V7 活动总表**（[0x6fbe6dd8 计数/0x6fbe6ddc 数组]）：键 [esi+0x124]==unit 线性查重、
//!   未命中且扫尽→FUN_6f39e640([0x6fbe6dd4]) 尾插。
//!
//! # 机械/语义转录说明
//!
//! - 结构与返回值协议逐站转录自增补五 §A4/§A1/§A3；表值与原始字节站（两处理器表逐 dword、
//!   构造站字节、池分配 push 序、事件键守卫字节）由套件 `tests/worldrender_hpbar_w_e0264.rs`
//!   对 `Game.dll` 直读门锁，向量源＝探针源机械解析，非本实现输出。
//! - 浮点：max/val 缺省位型直录 ctor 立即数（0x42c80000/0x42480000）；GetRatio 用 IEEE f32
//!   除（divss 同语义）；FUN_6f398ff0/FUN_6f0528b0 的软浮点原语数值形未转录——谓词取显式输入
//!   （U-HP4）。
//! - 屏上发射（简单帧绘制链）不造帧：本模块只承载引擎态数据结构与判定/注册/池管理纯核，
//!   帧宿主接线归他窗（增补五 §E① 每帧写站四宿主沿留）。
//!
//! # 显式未决（UNPROVEN，登记不写猜测；详任务记录 U-HP1..5）
//!
//! - U-HP1 race 门失败支（ja）目标未钉——按「失败→返 1」门语义承载；
//! - U-HP2 0x40000000 test 分支方向未钉——同上；
//! - U-HP3 0.3 站 comiss 操作数序与 ja 目标未钉——按增补五字面读法（生命比>0.3→显支）承载，
//!   勘误候选；
//! - U-HP4 FUN_6f0528b0 安全除原语数值形未转录——safe_ratio 显式输入；
//! - U-HP5 生命比≥0.6 时防抖计是否复位未钉——无复位站在档，不复位承载。
//! - 沿留（增补五 §E①–⑨）原样：每帧写站四宿主、第二全局表、GEOA 替换站、帧名盘上声明、
//!   阈值运行期写方、XpBar 消费站、[`SCALE_COEFF_VA`] 语义命名、走查尾体、处理器表逐槽语义。

// ── 类与方法锚（增补五 A1；探针 D1/D2/C4/D3..D6） ──

/// CSimpleStatusBar vtable（29 槽逐 dword 钉＝探针 D1）。
pub const VT_SIMPLE_STATUS_BAR: u32 = 0x6f95_cabc;
/// 完整 COL（vt−4＝0x6fa6fb14；COL+12＝TD，探针 D2）。
pub const COL_SIMPLE_STATUS_BAR: u32 = 0x6fa6_fb14;
/// RTTI TypeDescriptor（COL+12，探针 D2）。
pub const TD_SIMPLE_STATUS_BAR: u32 = 0x6fb7_d66c;
/// PDB 串 VA（vt 尾紧邻；同串＝帧克隆分配 tag，探针 C4）。
pub const PDB_STR_VA: u32 = 0x6f95_cb30;
/// PDB 串字面（帧克隆分配 tag）。
pub const PDB_STR: &str = "CSimpleStatusBar.cpp";
/// ctor `FUN_6f0bbfa0`（ret 4；域表见 [`SimpleStatusBar::new`]）。
pub const FN_CTOR: u32 = 0x6f0b_bfa0;
/// vt+27 `FUN_6f0bc2e0`＝SetMinMaxValue（comiss 双钳序）。
pub const FN_SET_MIN_MAX_VALUE: u32 = 0x6f0b_c2e0;
/// vt+28 `FUN_6f0bc080`＝GetRatio（(cur−min)/(max−min)）。
pub const FN_GET_RATIO: u32 = 0x6f0b_c080;
/// `FUN_6f0bc220`＝attach（解绑/绑序见 [`AttachStep`]）。
pub const FN_ATTACH: u32 = 0x6f0b_c220;
/// `FUN_6f0bc130`＝帧按名克隆（[+0x134]≠0 短路返 1；查名败→释放返 0）。
pub const FN_CLONE_BY_NAME: u32 = 0x6f0b_c130;
/// SetMinMaxValue 槽序号（vt+27）。
pub const VT_SLOT_SET_MIN_MAX: usize = 27;
/// GetRatio 槽序号（vt+28）。
pub const VT_SLOT_GET_RATIO: usize = 28;

/// ctor 域缺省 max 位型（+0x12c＝0x42c80000＝100.0f）。
pub const CTOR_MAX_BITS: u32 = 0x42c8_0000;
/// ctor 域缺省现值位型（+0x130＝0x42480000＝50.0f）。
pub const CTOR_VALUE_BITS: u32 = 0x4248_0000;

// ── 帧名与布局常量池（增补五 A2；探针 C1/C2/C3） ──

/// 帧名指针表 VA（六项；四串零 .text imm＝名表索引制）。
pub const FRAME_NAME_TABLE_VA: u32 = 0x6f98_e328;
/// 帧名指针表六项转录（槽 3 与槽 5 同指 SimpleHpBarConsoleSmall——探针 C2 原样）。
pub const FRAME_NAME_TABLE: [(u32, &str); 6] = [
    (0x6f98_e6a8, "SimpleManaBarConsole"),
    (0x6f98_e6c0, "SimpleHpBarConsole"),
    (0x6f98_e6d4, "SimpleXpBarConsole"),
    (0x6f98_e3bc, "SimpleHpBarConsoleSmall"),
    (0x6f98_e6e8, "SimpleManaBarConsoleSmall"),
    (0x6f98_e3bc, "SimpleHpBarConsoleSmall"),
];
/// 布局浮点池 0.3f VA（0x6f98e340）。
pub const LAYOUT_POOL_F03_VA: u32 = 0x6f98_e340;
/// 布局浮点池 128.0f VA（0x6f98e388）。
pub const LAYOUT_POOL_F128_VA: u32 = 0x6f98_e388;
/// 布局浮点池 1.0f VA（0x6f98e398）。
pub const LAYOUT_POOL_F100_VA: u32 = 0x6f98_e398;

// ── 帧克隆（增补五 A1；FUN_6f0bc130 内分配形） ──

/// 帧克隆分配大小（FUN_6f120628 首参 0xe8B）。
pub const CLONE_ALLOC_SIZE: u32 = 0xe8;
/// 帧克隆分配尾参（FUN_6f120628(0xe8,tag,0x23,0) 的 (0x23,0)）。
pub const CLONE_ALLOC_ARGS: (u32, u32) = (0x23, 0);

// ── 池与单位侧挂接（增补五 A3；探针 E1/E2/E3/E5） ──

/// 池增容 `FUN_6f3b1630(ecx=池, 栈=目标数)`。
pub const FN_POOL_GROW: u32 = 0x6f3b_1630;
/// 池分配站 push 序字节钉站址（E1：0x6f3b16c2 起 14 字节）。
pub const POOL_ALLOC_SITE: u32 = 0x6f3b_16c2;
/// 池槽分配大小（FUN_6f120628 首参 0x138）。
pub const POOL_SLOT_SIZE: u32 = 0x138;
/// 池槽分配 tag VA（0x6f993050）。
pub const POOL_ALLOC_TAG_VA: u32 = 0x6f993_050;
/// 池槽分配第三参（0x3f）。
pub const POOL_ALLOC_COLOR_ARG: u32 = 0x3f;
/// FUN_6f3b1630 全镜像 E8 谱（探针 E5）。
pub const POOL_GROW_E8_SITES: [u32; 3] = [0x6f3a_da66, 0x6f3b_1d93, 0x6f3b_38df];
/// 每帧池对账 `FUN_6f3b1d80`（n>+0x134 增容；n≠+0x138 上次值→FUN_6f38f5d0＋逐槽 FUN_6f0bfa30）。
pub const FN_POOL_RECONCILE: u32 = 0x6f3b_1d80;
/// FUN_6f3b1d80 全镜像 E8 谱（探针 E5）。
pub const POOL_RECONCILE_E8_SITES: [u32; 3] = [0x6f38_3222, 0x6f3a_bbc5, 0x6f3a_da59];
/// 池槽皮肤基名缺省（FUN_6f324ad0 实参；CustomSkin 偏好注入＝覆写源，注入面归 E-0157 域）。
pub const SKIN_DEFAULT_HPBAR_SMALL: &str = "SimpleHpBarConsoleSmall";
/// 单位侧挂接 `FUN_6f3b37f0(ecx=管理器, 栈=unit)`（唯一 E8 caller＝vt+0x80 show 体带）。
pub const FN_UNIT_HOOK: u32 = 0x6f3b_37f0;
/// FUN_6f3b37f0 唯一 E8 调用站（探针 E2＝0x6f67c6d7）。
pub const UNIT_HOOK_ONLY_E8: u32 = 0x6f67_c6d7;
/// 'lga+' 句柄 tag 门常量（0x2b61676c；选圈槽域同构）。
pub const TAG_LGA: u32 = 0x2b61_676c;
/// GEAR 'ScaleFactor' 键串 VA（FUN_6f02a2f0 实参；E-0264 增补② 同源）。
pub const GEAR_SCALEFACTOR_KEY_VA: u32 = 0x6f98_dc78;
/// GEAR 'SelectionCircle' 节串 VA（同站第二实参）。
pub const GEAR_SECTION_SELECTION_VA: u32 = 0x6f98_9524;
/// 血条 scale 系数池 VA（0x6f98da8c；语义命名＝沿留 §E⑦；**值面＝0.0005f**
/// 〔位型 0x3a03126f，本窗 PE 直读复钉〕——E-0223 RENDER-EV-99 事实② raw 伪码
/// 折叠同址互证：`FUN_6f374e60` 内 `FUN_6f0bd960(GEAR×FUN_6f3260b0 对象尺度×本常量)`
/// ＝CPreselectUI/CUnitTip 尺寸链消费）。
pub const SCALE_COEFF_VA: u32 = 0x6f98_da8c;
/// 血条 scale 系数值（RENDER-EV-99 事实② 互证＝0.0005f）。
pub const SCALE_COEFF: f32 = 0.0005;

/// COccupUI slot28 广播体 `FUN_6f3ac290`（E-0223 RENDER-EV-99 事实⑤——
/// `DAT_6fbe6ddc` 容器八站全谱之广播站：`for i<[0x6fbe6dd8]: obj->vt+0x70()`，
/// 站 [`SLOT28_BROADCAST_SITE`]＝`ff 50 70`；容器＝本文件 V7 活动总表同体；
/// `vt+0x70` 各元素实现体归其族窗）。
pub const FN_SLOT28_BROADCAST: u32 = 0x6f3a_c290;
/// 广播站字节钉址（0x6f3ac2ac）。
pub const SLOT28_BROADCAST_SITE: u32 = 0x6f3a_c2ac;

// ── 活动总表（V7；探针 E4） ──

/// 活动总表计数全局（0x6fbe6dd8）。
pub const ACTIVE_COUNT_VA: u32 = 0x6fbe_6dd8;
/// 活动总表数组全局（0x6fbe6ddc；条目键＝[esi+0x124]==unit）。
pub const ACTIVE_ARRAY_VA: u32 = 0x6fbe_6ddc;
/// 尾插池全局（0x6fbe6dd4；FUN_6f39e640 池）。
pub const ACTIVE_TAILPUSH_POOL_VA: u32 = 0x6fbe_6dd4;

// ── 谓词（V3；探针 F1..F11） ──

/// 血条谓词 `FUN_6f5f3680`（ecx=ctx、edx=state；71 条全转录见增补五 §A4）。
pub const FN_PREDICATE: u32 = 0x6f5f_3680;
/// 第二谓词 `FUN_6f5eb390`（变体安装体 cb＝tag 0x1d；97 条钉）。
pub const FN_PREDICATE2: u32 = 0x6f5e_b390;
/// 门1 `FUN_6f66e630`（真体＝FUN_6f1c5010(game,[unit+0x58],ctx) 布尔化）。
pub const FN_GATE1: u32 = 0x6f66_e630;
/// 门2 `FUN_6f67c450`（真体＝FUN_6f1cd000 同形）。
pub const FN_GATE2: u32 = 0x6f67_c450;
/// 生命比例 `FUN_6f398ff0`（＝life·recip(max)，软浮点「安全除」非 IEEE——原语形沿留）。
pub const FN_LIFE_RATIO: u32 = 0x6f39_8ff0;
/// 安全比 `FUN_6f0528b0`（vt+0x12c/vt+0x130 两值的安全除——数值形未转录＝U-HP4 显式输入）。
pub const FN_SAFE_RATIO: u32 = 0x6f05_28b0;
/// 高阈值常量 VA（[0x6fb593f4]＝0.6f，三帧防抖门）。
pub const THRESH_06_VA: u32 = 0x6fb5_93f4;
/// 低阈值常量 VA（[0x6fb593d8]＝0.3f）。
pub const THRESH_03_VA: u32 = 0x6fb5_93d8;
/// 第二谓词第三阈值 VA（[0x6fb59408]；语义命名＝沿留 §E⑤）。
pub const THRESH_P2_VA: u32 = 0x6fb5_9408;
/// race 门字母基（byte[unit+0x33]−0x41）。
pub const RACE_GATE_BASE: u8 = 0x41;
/// race 门字母跨度（cmp 0x19；仅 'A'..'Z' 大写）。
pub const RACE_GATE_SPAN: u32 = 0x19;
/// 玩家旗门位（[unit+0x5c]&0x40000000）。
pub const FLAGS_GATE_BIT: u32 = 0x4000_0000;

// ── 安装体与工厂（V4；探针 G1..G7/J1..J8/B1..B9） ──

/// 安装体 `FUN_6f5e61b0`（两处理器表槽 9；零 E8 caller＝仅表项引用；ret 0x10）。
pub const FN_INSTALLER: u32 = 0x6f5e_61b0;
/// 安装体变体 `FUN_6f5e60b0`（flag 分流；第二次注册 cb=FUN_6f5eb390/tag 0x1d）。
pub const FN_INSTALLER_VARIANT: u32 = 0x6f5e_60b0;
/// 注册工厂 `FUN_6f661060`（分配 FUN_6f666940→tag 跳表 0x6f661bf0→FUN_6f02f230 落注册）。
pub const FN_FACTORY: u32 = 0x6f66_1060;
/// 安装体内注册 E8 站址（探针 G6＝0x6f5e6268）。
pub const INSTALL_REG_CALLSITE: u32 = 0x6f5e_6268;
/// 注册 kind（0xb）。
pub const REG_KIND: u32 = 0xb;
/// 主谓词注册 tag（0x1f）。
pub const REG_TAG: u32 = 0x1f;
/// 变体（第二谓词）注册 tag（0x1d）。
pub const REG_TAG_VARIANT: u32 = 0x1d;
/// 处理器行 1 基址（20 槽；0x800 步距巨型行；全镜像零 dword 引用）。
pub const PROC_ROW1_VA: u32 = 0x6fa0_ab38;
/// 处理器行 2 基址（20 槽）。
pub const PROC_ROW2_VA: u32 = 0x6fa0_b338;
/// 安装体所在槽序（两行同值）。
pub const PROC_SLOT_INSTALLER: usize = 9;
/// 两行差异槽集（探针 B4）。
pub const PROC_ROW_DIFF_SLOTS: [usize; 7] = [0, 10, 11, 12, 13, 14, 16];
/// 处理器行对象构造站 1（`mov [esi],0x6fa0b768`@0x6f5529f6）。
pub const CTOR_SITE_1: u32 = 0x6f55_29f6;
/// 处理器行对象构造站 2（`mov [esi],0x6fa0b364`@0x6f552a26）。
pub const CTOR_SITE_2: u32 = 0x6f55_2a26;
/// 处理器行对象构造站 3（`mov [esi],0x6fa0ab64`@0x6f552ae6）。
pub const CTOR_SITE_3: u32 = 0x6f55_2ae6;
/// 工厂缺省回调（[esi+0]＝每帧回调缺省＝FUN_6f671fb0；E-0265「缺省 vtable」勘误候选，探针 J1）。
pub const FACTORY_DEFAULT_CB: u32 = 0x6f67_1fb0;
/// 工厂记录初形玩家可见掩码（+0xc＝0xffff，探针 J2）。
pub const FACTORY_INIT_PLAYER_MASK: u32 = 0xffff;
/// 工厂记录初形 +0x38＝0x118（探针 J2）。
pub const FACTORY_INIT_F38: u32 = 0x118;
/// 工厂记录初形 +0x44＝-1（探针 J2）。
pub const FACTORY_INIT_F44: u32 = 0xffff_ffff;
/// 工厂记录初形 +0x58＝0x80（探针 J2）。
pub const FACTORY_INIT_F58: u32 = 0x80;
/// 工厂记录初形 +0x54＝FLT_MAX 位型（初值读 [0x6fb59478]＝0x7f800000，E-0250 同址钉）。
pub const FACTORY_INIT_F54_BITS: u32 = 0x7f80_0000;
/// 工厂 tag 跳表 VA（32 项全落体尾内；探针 J3）。
pub const FACTORY_TAG_TABLE_VA: u32 = 0x6f66_1bf0;
/// 工厂分派尾 FourCC 常量体 `FUN_6f667470`（`mov eax,0x2b773375; ret`）。
pub const FACTORY_FOURCC_FN: u32 = 0x6f66_7470;
/// 'u3w+' FourCC 常量（0x2b773375）。
pub const FACTORY_FOURCC: u32 = 0x2b77_3375;
/// 注册原语 `FUN_6f02f230`（根 [0x6fbb82bc] 桶查→FUN_6f02f2a0 落注册）。
pub const FN_REGISTER_PRIM: u32 = 0x6f02_f230;

// ── 受击暂显防抖（V5；探针 I1..I3） ──

/// 受击暂显防抖体 `FUN_6f5e3e10`（78 条；唯一 E8 caller＝0x6f4c5cb8）。
pub const FN_HIT_DEBOUNCE: u32 = 0x6f5e_3e10;
/// 防抖宿主（事件键守卫 `cmp [eax+8],0xd01bf`@FUN_6f4c5ca0）。
pub const HIT_DEBOUNCE_HOST: u32 = 0x6f4c_5ca0;
/// 防抖体唯一 E8 调用站（0x6f4c5cb8，宿主带内）。
pub const HIT_DEBOUNCE_HOST_E8: u32 = 0x6f4c_5cb8;
/// 宿主事件键（0xd01bf）。
pub const HOST_EVENT_KEY: u32 = 0xd01bf;
/// 防抖门旗位（[this+0x20]&0x1000）。
pub const DEBOUNCE_FLAG_BIT: u32 = 0x1000;
/// 防抖触发阈（[+0x158] cmp 3）。
pub const DEBOUNCE_THRESHOLD: u32 = 3;
/// 隐藏广播 `FUN_6f662bc0(unit,flag)`（vt+0xec→FUN_6f673200→FUN_6f662bf0）。
pub const FN_BROADCAST: u32 = 0x6f66_2bc0;
/// 广播事件键（FUN_6f673200 实参 0xd0006）。
pub const BROADCAST_KEY: u32 = 0xd0006;
/// 广播键分派体 `FUN_6f673200`。
pub const FN_BROADCAST_KEYDISP: u32 = 0x6f67_3200;
/// 广播体 `FUN_6f662bf0`（隐藏广播）。
pub const FN_BROADCAST_BODY: u32 = 0x6f66_2bf0;

// ── V1：CSimpleStatusBar 纯核 ──

/// CSimpleStatusBar 记录（原版域 +0x124..+0x134；包装按名克隆的 SimpleFrame）。
///
/// 域表转录自 ctor `FUN_6f0bbfa0`（ret 4；FUN_6f0b8c00([ebp+8]) 先行不在纯核内——基类构造
/// 归帧系统域）：`[esi]=vt`、+0x124=0、+0x128=0、+0x12c=100.0f、+0x130=50.0f、+0x134=0。
#[derive(Debug, Clone, PartialEq)]
pub struct SimpleStatusBar {
    /// `+0x124` 脏旗（SetMinMaxValue/attach 置 1；ctor 0）。
    pub dirty: u32,
    /// `+0x128` min（ctor 0）。
    pub min: f32,
    /// `+0x12c` max（ctor 100.0f＝`CTOR_MAX_BITS`）。
    pub max: f32,
    /// `+0x130` 现值（ctor 50.0f＝`CTOR_VALUE_BITS`）。
    pub value: f32,
    /// `+0x134` 挂帧句柄（ctor 0＝None；帧句柄族语义＝引擎指针域，产品以显式句柄承载）。
    pub frame: Option<u32>,
}

impl Default for SimpleStatusBar {
    /// `FUN_6f0bbfa0` 域表：脏 0／min 0／max 100.0f／val 50.0f／挂帧无。
    fn default() -> Self {
        Self {
            dirty: 0,
            min: 0.0,
            max: f32::from_bits(CTOR_MAX_BITS),
            value: f32::from_bits(CTOR_VALUE_BITS),
            frame: None,
        }
    }
}

impl SimpleStatusBar {
    /// `FUN_6f0bbfa0`（ctor 域表；见 [`Default`]）。
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// vt+27 `FUN_6f0bc2e0`＝SetMinMaxValue(v)：comiss 双钳序——v 低于 min 取 min、高于 max
    /// 取 max、介于取 v；写 +0x130 后置脏旗 +0x124=1。
    ///
    /// min>max 的钳制形态未证（U-HP1 族外沿留：本实现按「先下界后上界」两步钳承载）。
    pub fn set_min_max_value(&mut self, v: f32) {
        let clamped = if v < self.min {
            self.min
        } else if v > self.max {
            self.max
        } else {
            v
        };
        self.value = clamped;
        self.dirty = 1;
    }

    /// vt+28 `FUN_6f0bc080`＝GetRatio()＝(cur−min)/(max−min)（divss，IEEE 语义；
    /// max==min 时除零按 IEEE＝±inf/NaN，与引擎 divss 同形）。
    #[inline]
    pub fn get_ratio(&self) -> f32 {
        (self.value - self.min) / (self.max - self.min)
    }
}

// ── V2：attach 解绑/绑序（FUN_6f0bc220） ──

/// 帧链接表替身（attach 的帧侧操作面；引擎帧对象域＋0xe4 绑定旗由调用方承载）。
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct FrameLinks {
    /// 帧句柄 → 绑定旗（[帧+0xe4]；1＝已绑）。
    pub bound_flag: Vec<(u32, u32)>,
}

impl FrameLinks {
    pub fn flag_of(&self, frame: u32) -> u32 {
        self.bound_flag
            .iter()
            .find(|(f, _)| *f == frame)
            .map(|(_, v)| *v)
            .unwrap_or(0)
    }

    fn set_flag(&mut self, frame: u32, v: u32) {
        if let Some(slot) = self.bound_flag.iter_mut().find(|(f, _)| *f == frame) {
            slot.1 = v;
        } else {
            self.bound_flag.push((frame, v));
        }
    }
}

/// attach 单步（`FUN_6f0bc220` 站序；解绑在绑前——增补五 §A1）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttachStep {
    /// 旧帧 vt+8(1) 解绑（旧帧非 0 才有此步）。
    UnbindOld(u32),
    /// FUN_6f0bf9a0(frame,this,1) 绑定。
    Bind(u32),
    /// [帧+0xe4]=1。
    SetBoundFlag(u32),
    /// [this+0x134]=帧。
    StoreField(u32),
    /// [this+0x124]=1 脏旗。
    MarkDirty,
}

impl SimpleStatusBar {
    /// `FUN_6f0bc220` attach(frame)：旧帧解绑→绑定→[帧+0xe4]=1→[+0x134]=帧＋脏旗。
    /// 返回站序 journal（`AttachStep` 序＝原版站序）。
    pub fn attach(&mut self, frame: u32, links: &mut FrameLinks) -> Vec<AttachStep> {
        let mut steps = Vec::new();
        if let Some(old) = self.frame {
            // 旧帧 vt+8(1) 解绑（引擎帧对象域；产品以链接表清旗承载）
            links.set_flag(old, 0);
            steps.push(AttachStep::UnbindOld(old));
        }
        // FUN_6f0bf9a0(frame,this,1)——绑定（产品以链接表记绑定承载）
        links.set_flag(frame, 1);
        steps.push(AttachStep::Bind(frame));
        // [帧+0xe4]=1
        links.set_flag(frame, 1);
        steps.push(AttachStep::SetBoundFlag(frame));
        // [this+0x134]=frame
        self.frame = Some(frame);
        steps.push(AttachStep::StoreField(frame));
        // [this+0x124]=1
        self.dirty = 1;
        steps.push(AttachStep::MarkDirty);
        steps
    }
}

// ── V6：按名克隆（FUN_6f0bc130）与帧名注册表 ──

/// 帧名注册表替身（引擎侧 FUN_6f0c11e0(注册表,name,0) 按名查的面）。
pub trait FrameRegistry {
    /// 按名查帧定义并初始化出帧句柄（FUN_6f0c11e0→FUN_6f0bd750；FUN_6f0bd750 的初始化职责
    /// 未逐＝沿留，产品以「查到即给句柄」承载）。
    fn find(&self, name: &str) -> Option<u32>;
}

/// 帧克隆单步（`FUN_6f0bc130` 站序；Attach＝FUN_6f0bc220 整站，帧侧站序在 [`AttachStep`] 域）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloneStep {
    /// FUN_6f120628(0xe8,tag,0x23,0) 分配（0xe8B；tag＝PDB_STR_VA）。
    Alloc,
    /// FUN_6f0bfbd0(·,0,2,1) 构造。
    Construct,
    /// FUN_6f0c11e0(注册表,name,0) 按名查（查到）。
    LookupFound,
    /// FUN_6f0bd750（查到后的帧初始化；职责未逐＝沿留）。
    InitFromDef,
    /// FUN_6f0bc220 attach。
    Attach,
    /// 按名查失败。
    LookupMiss,
    /// vt+8(1) 释放（查名败支；被释对象＝本站分配物，引擎对象域不在纯核内）。
    Release,
}

impl SimpleStatusBar {
    /// `FUN_6f0bc130(obj,name,arg)` 帧按名克隆：`[+0x134]≠0` 短路返 1（journal 空）；
    /// 否则 0xe8B 分配→构造→注册表按名查→查到：FUN_6f0bd750→FUN_6f0bc220 attach、返 1；
    /// 查名败：vt+8(1) 释放、返 0。
    pub fn clone_by_name(
        &mut self,
        name: &str,
        registry: &dyn FrameRegistry,
        links: &mut FrameLinks,
    ) -> (bool, Vec<CloneStep>) {
        // [obj+0x134]≠0 → 短路返 1
        if self.frame.is_some() {
            return (true, Vec::new());
        }
        let mut steps = vec![CloneStep::Alloc, CloneStep::Construct];
        match registry.find(name) {
            Some(frame) => {
                steps.push(CloneStep::LookupFound);
                steps.push(CloneStep::InitFromDef);
                self.attach(frame, links);
                steps.push(CloneStep::Attach);
                (true, steps)
            }
            None => {
                steps.push(CloneStep::LookupMiss);
                steps.push(CloneStep::Release);
                (false, steps)
            }
        }
    }
}

// ── V6：池增容（FUN_6f3b1630） ──

/// 池增容单步（`FUN_6f3b1630` 逐新槽站序）。
#[derive(Debug, Clone, PartialEq)]
pub enum PoolGrowStep {
    /// FUN_6f120628(0x138,0x6f993050,0x3f,0) 分配。
    Alloc {
        /// 分配大小（0x138）。
        size: u32,
        /// 分配 tag VA（0x6f993050）。
        tag: u32,
    },
    /// FUN_6f0bbfa0 ctor（域表缺省）。
    Ctor {
        /// ctor 后 max 位型（0x42c80000）。
        max_bits: u32,
        /// ctor 后现值位型（0x42480000）。
        value_bits: u32,
    },
    /// FUN_6f324ad0(ecx=基名) 皮肤基名（覆写＝CustomSkin 注入面，显式输入）。
    SkinBaseName(String),
    /// FUN_6f0bc130(槽,名) 按名克隆（journal 见 [`SimpleStatusBar::clone_by_name`]）。
    CloneByName(String),
}

/// 血条池（`FUN_6f3b1630` 承载域：+0x124 向量步长/[+0x128 池基]/[+0x134 现数]；向量增容原语
/// FUN_6f38e220/FUN_6f3a8660＝引擎分配域不在纯核内，产品以 Vec 承载）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StatusBarPool {
    /// 池槽（[+0x134 现数]＝`slots.len()`；每槽 0x138B CSimpleStatusBar）。
    pub slots: Vec<SimpleStatusBar>,
}

impl StatusBarPool {
    /// `FUN_6f3b1630(ecx=池, 栈=目标数)`：n≤现数零操作；逐新槽
    /// 分配(0x138,tag,0x3f,0)→ctor→皮肤基名→按名克隆。`skin`＝CustomSkin 覆写名
    /// （None＝缺省 [`SKIN_DEFAULT_HPBAR_SMALL`]）；克隆败（查名败）不回滚分配（引擎
    /// 站序＝分配照做、克隆返 0，槽留缺省域——回滚行为未证不建模）。
    pub fn grow_to(
        &mut self,
        target: usize,
        skin: Option<&str>,
        registry: &dyn FrameRegistry,
        links: &mut FrameLinks,
    ) -> Vec<PoolGrowStep> {
        let mut steps = Vec::new();
        while self.slots.len() < target {
            // FUN_6f120628(0x138,0x6f993050,0x3f,0)
            steps.push(PoolGrowStep::Alloc {
                size: POOL_SLOT_SIZE,
                tag: POOL_ALLOC_TAG_VA,
            });
            // FUN_6f0bbfa0 ctor
            let bar = SimpleStatusBar::new();
            steps.push(PoolGrowStep::Ctor {
                max_bits: CTOR_MAX_BITS,
                value_bits: CTOR_VALUE_BITS,
            });
            // FUN_6f324ad0(ecx=基名) 皮肤基名
            let base = skin.unwrap_or(SKIN_DEFAULT_HPBAR_SMALL);
            steps.push(PoolGrowStep::SkinBaseName(base.to_string()));
            // FUN_6f0bc130(槽,名) 克隆
            let mut bar = bar;
            let (_, _) = bar.clone_by_name(base, registry, links);
            steps.push(PoolGrowStep::CloneByName(base.to_string()));
            self.slots.push(bar);
        }
        steps
    }
}

// ── V7：活动总表查重/尾插（[0x6fbe6dd8 计数/0x6fbe6ddc 数组]） ──

/// 活动总表（键形＝条目 [esi+0x124]==unit 线性查重；未命中且扫尽→FUN_6f39e640 尾插）。
///
/// 引擎计数/数组＝[0x6fbe6dd8]/[0x6fbe6ddc] 两全局、尾插池 [0x6fbe6dd4]（FUN_6f39e640）；
/// 全局读写站＝探针 E4 十一/八/七站，产品以值承载（全局写方运行期读数沿留）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActiveUnitTable {
    /// [0x6fbe6dd8] 计数（＝`keys.len()`）。
    pub count: u32,
    /// [0x6fbe6ddc] 数组（条目键＝unit；产品值承载）。
    pub keys: Vec<u32>,
}

impl ActiveUnitTable {
    /// 查重＋尾插：键已存在（0..count 线性扫命中）→返 `false`（不重插）；
    /// 扫尽未命中→FUN_6f39e640([0x6fbe6dd4]) 尾插、计数 +1、返 `true`。
    pub fn insert_unique(&mut self, unit: u32) -> bool {
        if self
            .keys
            .iter()
            .take(self.count as usize)
            .any(|&k| k == unit)
        {
            return false;
        }
        // FUN_6f39e640 尾插池
        self.keys.push(unit);
        self.count += 1;
        true
    }

    /// 扫描长度（查重域＝[+count]；数组可能长于计数——越界段不参与查重）。
    pub fn scanned_len(&self) -> usize {
        (self.count as usize).min(self.keys.len())
    }
}

// ── V3：血条谓词门序全序（FUN_6f5f3680） ──

/// 谓词 state 布局（edx=state；增补五 §A4：+0 unit/+4 阈值/+8 低血防抖计数/+0xc 门1旗/+0x10 显旗）。
#[derive(Debug, Clone, PartialEq)]
pub struct PredicateState {
    /// `+0x00` unit（键域＝引擎指针，产品值承载）。
    pub unit: u32,
    /// `+0x04` 阈值（安装体 ctx 组装；比较域＝FUN_6f0528b0 安全比）。
    pub threshold: f32,
    /// `+0x08` 低血防抖计数（vs 0.6f 低于时 inc；==3 短路返 0）。
    pub debounce: u32,
    /// `+0x0c` 门1旗（门1≠0 帧置 1；无清站在档＝持续保持）。
    pub gate1_flag: u32,
    /// `+0x10` 显旗（显支置 1）。
    pub display_flag: u32,
}

impl Default for PredicateState {
    /// 安装体局部 ctx 组装初形：+8/+0xc/+0x10 零（增补五 §A4 ctx 形 {arg1,out3,0,0,0,…}；
    /// state 本体的组装站＝安装体 FUN_6f3f7410/6f3f7470/6f3f78b0 读带，初值零承载）。
    fn default() -> Self {
        Self {
            unit: 0,
            threshold: 0.0,
            debounce: 0,
            gate1_flag: 0,
            display_flag: 0,
        }
    }
}

/// 谓词单帧输入（引擎侧调用结果显式化：两门真体＝FUN_6f1c5010/FUN_6f1cd000(game,[unit+0x58],ctx)
/// 布尔化、生命比＝FUN_6f398ff0、安全比＝FUN_6f0528b0——四体数值形未逐＝显式输入承载；
/// 单位侧字段（race byte/flags）按公式直读）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PredicateView {
    /// 门1 结果（FUN_6f66e630(unit,ctx)≠0）。
    pub gate1_nonzero: bool,
    /// 门2 结果（FUN_6f67c450(unit,ctx)≠0；==0 走返 1 支）。
    pub gate2_nonzero: bool,
    /// 生命比例（FUN_6f398ff0 结果；U-HP4 显式输入）。
    pub life_ratio: f32,
    /// race 字母（byte[unit+0x33] 直读）。
    pub race_byte: u8,
    /// 玩家旗域（[unit+0x5c] 直读）。
    pub flags5c: u32,
    /// 安全比（FUN_6f0528b0(life_vt12c, max_vt130) 结果；U-HP4 显式输入）。
    pub safe_ratio: f32,
}

/// 谓词出口（返值语义＝「已处理」0／「保持/无更新」1，C3 补钉）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PredicateOutcome {
    /// 门1≠0：[+0xc]=1、返 1。
    Return1Gate1,
    /// 门2==0：返 1。
    Return1Gate2,
    /// 防抖计 ==3：返 0 且**不置**显旗。
    Return0Debounce,
    /// race 门败（'A'..'Z' 外）：返 1（失败支目标未钉＝U-HP1，门语义承载）。
    Return1RaceGate,
    /// 0x40000000 门置位：返 1（分支方向未钉＝U-HP2，门语义承载）。
    Return1FlagsGate,
    /// 安全比 < [+4] 阈值（jb）：返 1。
    Return1SafeBelow,
    /// 显支：[+0x10]=1、返 0。
    Return0Display,
}

/// 谓词站序（journal 用；到达序＝增补五 §D V3 契约全序）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PredicateStation {
    /// 门1。
    Gate1,
    /// 门2。
    Gate2,
    /// 生命比 vs 0.6f（三帧防抖）。
    Ratio06Debounce,
    /// race 字母门。
    RaceGate,
    /// 0x40000000 旗门。
    FlagsGate,
    /// 生命比 vs 0.3f 站。
    Ratio03,
    /// vt+0x12c/vt+0x130→安全比 vs 阈值。
    SafeRatio,
    /// 显支。
    Display,
}

/// race 字母门公式（探针 F7 字节序：`movzx`→`add eax,-0x41`→`cmp eax,0x19`）：
/// (byte−0x41) ≤ 0x19（无符号）＝'A'..'Z' 大写在域。
#[inline]
pub fn race_letter_in_range(b: u8) -> bool {
    b.wrapping_sub(RACE_GATE_BASE) as u32 <= RACE_GATE_SPAN
}

impl PredicateState {
    /// `FUN_6f5f3680`（ecx=ctx、edx=state）门序全序转录：门1→门2→0.6 三帧防抖→race→
    /// 0x40000000→0.3→安全比 vs 阈值→显支。`journal` 按到达序记录站点（含直通站）。
    ///
    /// 未决承载：race/0x40000000 失败支按门语义返 1（U-HP1/U-HP2）；0.3 站按增补五字面
    /// 读法「生命比>0.3→显支」（U-HP3）；≥0.6 不复位防抖计（U-HP5，无复位站在档）。
    pub fn predicate_6f5f3680(
        &mut self,
        v: &PredicateView,
        journal: &mut Vec<PredicateStation>,
    ) -> PredicateOutcome {
        // 门1 FUN_6f66e630(unit,ctx)≠0 → [+0xc]=1 ＋ 返 1
        journal.push(PredicateStation::Gate1);
        if v.gate1_nonzero {
            self.gate1_flag = 1;
            return PredicateOutcome::Return1Gate1;
        }
        // 门2 FUN_6f67c450==0 → 返 1
        journal.push(PredicateStation::Gate2);
        if !v.gate2_nonzero {
            return PredicateOutcome::Return1Gate2;
        }
        // 生命比 vs 0.6f：低于→inc[+8]；==3→返 0 且不置显旗
        journal.push(PredicateStation::Ratio06Debounce);
        if v.life_ratio < f32::from_bits(0x3f19_999a) {
            self.debounce += 1;
            if self.debounce == 3 {
                return PredicateOutcome::Return0Debounce;
            }
        }
        // race 字母门（'A'..'Z'；失败支＝U-HP1 门语义承载）
        journal.push(PredicateStation::RaceGate);
        if !race_letter_in_range(v.race_byte) {
            return PredicateOutcome::Return1RaceGate;
        }
        // [unit+0x5c]&0x40000000 门（置位支＝U-HP2 门语义承载）
        journal.push(PredicateStation::FlagsGate);
        if v.flags5c & FLAGS_GATE_BIT != 0 {
            return PredicateOutcome::Return1FlagsGate;
        }
        // 生命比 vs 0.3f 站（ja→显支＝增补五字面读法，U-HP3 勘误候选）
        journal.push(PredicateStation::Ratio03);
        if v.life_ratio > f32::from_bits(0x3e99_999a) {
            journal.push(PredicateStation::Display);
            self.display_flag = 1;
            return PredicateOutcome::Return0Display;
        }
        // vt+0x12c(生命)/vt+0x130(上限)→FUN_6f0528b0 安全比 vs [esi+4] 阈值：jb→返 1
        journal.push(PredicateStation::SafeRatio);
        if v.safe_ratio < self.threshold {
            return PredicateOutcome::Return1SafeBelow;
        }
        // 显支：[+0x10]=1 ＋ 返 0（「已处理」语义）
        journal.push(PredicateStation::Display);
        self.display_flag = 1;
        PredicateOutcome::Return0Display
    }
}

// ── V4：安装体注册七参形（FUN_6f5e61b0） ──

/// 工厂记录初形（`FUN_6f661060` 分配 FUN_6f666940 后的域表；探针 J2 钉域）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverlayRecord {
    /// `+0x00` 每帧回调（非 vtable——E-0265「缺省 vtable」读法勘误候选，探针 J1）。
    pub cb: u32,
    /// `+0x04` kind。
    pub kind: u32,
    /// `+0x08`（ctor −1）。
    pub f08: i32,
    /// `+0x0c` 玩家可见掩码（0xffff）。
    pub player_mask: u32,
    /// `+0x30`（ctor −1）。
    pub f30: i32,
    /// `+0x34`（ctor 0）。
    pub f34: u32,
    /// `+0x38`（0x118）。
    pub f38: u32,
    /// `+0x44`（−1）。
    pub f44: u32,
    /// `+0x54` 位型（初值 [0x6fb59478]＝FLT_MAX）。
    pub f54_bits: u32,
    /// `+0x58`（0x80）。
    pub f58: u32,
}

impl OverlayRecord {
    /// 工厂记录初形（cb/kind 入位；其余＝ctor 站序初值）。
    pub fn initial(cb: u32, kind: u32) -> Self {
        Self {
            cb,
            kind,
            f08: -1,
            player_mask: FACTORY_INIT_PLAYER_MASK,
            f30: -1,
            f34: 0,
            f38: FACTORY_INIT_F38,
            f44: FACTORY_INIT_F44,
            f54_bits: FACTORY_INIT_F54_BITS,
            f58: FACTORY_INIT_F58,
        }
    }
}

/// 安装体注册调用形（七参 push 序＋调用目标；E8 站＝[`INSTALL_REG_CALLSITE`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstallCall {
    /// push 序七参：(cb, kind, &ctx, arg1, *arg2, *arg3, tag)。
    pub pushes: [u32; 7],
    /// 调用目标（FUN_6f661060）。
    pub call_target: u32,
}

/// 安装体 `FUN_6f5e61b0` 注册面：cb＝[`FN_PREDICATE`]、kind＝[`REG_KIND`]、tag＝[`REG_TAG`]。
/// 局部 ctx 形（增补五 §A4）：{arg1, out3, 0, 0, 0, …FUN_6f0527e0 输出}——组装读带
/// （FUN_6f3f7410/6f3f7470/6f3f78b0 三读）不在纯核内，`ctx_ref`＝ctx 对象标识显式入参。
pub fn installer_register(
    ctx_ref: u32,
    arg1: u32,
    arg2_deref: u32,
    arg3_deref: u32,
) -> InstallCall {
    InstallCall {
        pushes: [
            FN_PREDICATE,
            REG_KIND,
            ctx_ref,
            arg1,
            arg2_deref,
            arg3_deref,
            REG_TAG,
        ],
        call_target: FN_FACTORY,
    }
}

/// 变体安装体 `FUN_6f5e60b0` 第二次注册形（cb＝[`FN_PREDICATE2`]、tag＝[`REG_TAG_VARIANT`]；
/// flag 分流 [this+0x34/+0x50] vs [this+0x12c/+0x130] 与返值 sbb 形＝对象域，不在纯核）。
pub fn installer_register_variant(
    ctx_ref: u32,
    arg1: u32,
    a_f4c: u32,
    a_stack: i32,
) -> InstallCall {
    InstallCall {
        pushes: [
            FN_PREDICATE2,
            REG_KIND,
            ctx_ref,
            arg1,
            a_f4c,
            a_stack as u32,
            REG_TAG_VARIANT,
        ],
        call_target: FN_FACTORY,
    }
}

// ── V5：受击暂显防抖（FUN_6f5e3e10）与隐藏广播（FUN_6f662bc0） ──

/// 受击暂显防抖记录（`FUN_6f5e3e10` 宿主对象域：+0x20 旗/+0x30 单位/+0x158 计数/+0x184 定时域）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HitFlashDebounce {
    /// `+0x20` 旗域（门＝&[`DEBOUNCE_FLAG_BIT`]）。
    pub flags_20: u32,
    /// `+0x30` 单位（零→FUN_6f038ae0 惰取＝引擎域；产品显式输入）。
    pub unit_30: Option<u32>,
    /// `+0x158` 计数（FUN_6f5e60b0≠0→清 0；否则 inc；≥3 触发）。
    pub counter_158: u32,
}

/// 防抖单步出口。
#[derive(Debug, Clone, PartialEq)]
pub enum DebounceOutcome {
    /// FUN_6f5e60b0≠0：[+0x158]=0。
    CounterReset,
    /// inc 后 <+3：无触发。
    CounterInc(u32),
    /// ≥3：FUN_6f0434f0(&[+0x184])＋FUN_6f662bc0(unit,1)。
    Triggered(BroadcastJournal),
}

/// 隐藏广播链 journal（`FUN_6f662bc0(unit,flag)`＝vt+0xec→FUN_6f673200(0xd0006)→FUN_6f662bf0）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BroadcastJournal {
    /// 广播对象（unit）。
    pub unit: u32,
    /// 广播旗（FUN_6f662bc0 第二参；触发面＝1）。
    pub flag: u32,
    /// FUN_6f673200 事件键（0xd0006）。
    pub key: u32,
    /// 链体：(键分派体, 广播体)。
    pub chain: (u32, u32),
}

impl HitFlashDebounce {
    /// `FUN_6f5e3e10` 单帧步：门＝[+0x20]&0x1000（门关零操作）；FUN_6f5e60b0(unit,&[+0xf8],
    /// &[+0x100],0)≠0→计数清 0，否则 inc；≥3→FUN_6f0434f0(&[+0x184])＋广播（flag=1）。
    /// `variant_nonzero`＝FUN_6f5e60b0 结果（变体安装体调用面，显式输入）。
    pub fn step(&mut self, variant_nonzero: bool) -> Option<DebounceOutcome> {
        if self.flags_20 & DEBOUNCE_FLAG_BIT == 0 {
            return None;
        }
        if variant_nonzero {
            self.counter_158 = 0;
            return Some(DebounceOutcome::CounterReset);
        }
        self.counter_158 += 1;
        if self.counter_158 >= DEBOUNCE_THRESHOLD {
            let unit = self.unit_30.unwrap_or(0);
            return Some(DebounceOutcome::Triggered(self.broadcast(unit, 1)));
        }
        Some(DebounceOutcome::CounterInc(self.counter_158))
    }

    /// `FUN_6f662bc0(unit,flag)`＝vt+0xec(unit,flag,0,1)→FUN_6f673200(键 0xd0006)→
    /// FUN_6f662bf0 隐藏广播（E-0333 Q4②「vt+0xec 语义未证」的下游消费面半闭）。
    pub fn broadcast(&self, unit: u32, flag: u32) -> BroadcastJournal {
        BroadcastJournal {
            unit,
            flag,
            key: BROADCAST_KEY,
            chain: (FN_BROADCAST_KEYDISP, FN_BROADCAST_BODY),
        }
    }
}
