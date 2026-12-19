//! E-0291 消费刀（R242·RENDER-Q2TEARDOWN-W·2026-12-19/20）：q2 带农场 13 全局静态
//! 对象的动态初始化/拆卸序（MSVC 动态析构机制整链）**消费端形状**（纯数据零 wgpu）。
//!
//! 证据契约（四段式）：
//! ① 定位：`[0x6f94d3c0,0x6f94dd23)` SEH 群 13 体＝农场 13 全局静态对象的 atexit
//!    拆卸体；每体恰一 init 孪生体（`0x6f0183e0..0x6f019170` 带·11 体 149B＋
//!    3c0/440 孪生对 131B）＝动态初始化体。「q2 带农场」＝轨道称谓（Q2BAND-EV
//!    世系沿用在档——对象业务名除 E-0341 承载的 a40/ad0 两孪生〔`0x6f018e60`＝
//!    TRefInstanceIdTable<Net::NetPlayer,8> ctor／`0x6f018f20`＝锁对象 ctx+0x20 域〕
//!    外**不发明**，一律地址锚）。
//! ② 证据锚：`docs/evidence/e0291.md` 取证注记十一（R239·SEH 群逐体语义字段全表＋
//!    13/13 init 孪生双向对拍＋十回调三通道普查＋冲刷原语 27 条 SEQ）＋取证注记十
//!    （R238·SEH 群 13 体完整 SEQ·115B×7／123B×6）＋取证注记十二（R240·十回调↔
//!    十冲刷原语一一映射＋死孪生定谳）＋取证注记十三（R241·十 ctor 9 条 SEQ＋哨兵
//!    编码语义闭环＋E-0071 池对照面）＋取证注记八②（R236·`0x6f157040`/`0x6f1571e0`
//!    IAT 名直证）；**契约源＝在档探针 PIN 表** `evidence/parsers/
//!    probe_render_q2band{6,7,8,9}_ev.py`（摘要 `evidence/summaries/
//!    render-q2band{6,7,8,9}-ev.txt` 双跑同哈希）；**全局初始化序**＝E-0300 增补
//!    八十四（R218）动态 init 表全界定界＋在档探针 `probe_render_sdbhost18_ev.py`
//!    `EXP['inittab']['tab']`（1999 项）查表；eh 迭代器身份＝E-0231 §6-6／E-0341
//!    既档 join；atexit 与 init 表锚复用 [`super::batch::FN_ATEXIT`]／
//!    [`super::batch::DYNAMIC_INIT_TABLE`] 单源。
//! ③ 机械/语义转录：
//!    - 单对象布局（13/13 恒等式）：`slot2 == slot3+0x20`、
//!      `slot1 == slot2+count×0xc`（[`farm_layout_holds`]／[`farm_layout`]）。
//!    - 动态初始化序（init 孪生体逐句）：CS 成员构造→eh vector constructor
//!      iterator×2（锁组数组→元素数组）→atexit 登记（[`farm_init_plan`]）。
//!    - 拆卸序（SEH 体逐句）：SEH 框架→eh vector destructor iterator×2（元素数组→
//!      锁组数组·state 旗 `[1,0,0xffffffff]`）→CS 终拆→框架拆除
//!      （[`farm_teardown_plan`]）＝成员逆序对称。
//!    - 全局序：11 活体按动态 init 表索引升序初始化
//!      （[`farm_global_init_order`]）；死孪生两对（R240 E3）不在其内
//!      （[`farm_dead_twins`]）。
//!    - 冲刷原语（67B/27 条逐句）＝挂起释放链逐槽冲刷
//!      （[`flush_pending_chain`]／[`flush_release_step`]）。
//!    - 租约元素 ctor（32B/9 条逐句）＝三字段初始化（[`lease_elem_init`]）。
//!    - 元素析构器回调（61B/22 条）＝先冲刷后自卸（[`elem_dtor_step`]）。
//! ④ 显式未决（UNPROVEN·不落码猜测）：
//!    U1 锁组项 ctor/dtor `0x6f157100`/`0x6f1571f0` own-body 未取证（R241 沿留③）→
//!       计划步整步承载；
//!    U2 eh 迭代器体内逐元素序未逐条在档（E-0231 §6-6 只定「per-record ctor 循环」）
//!       → 计划步整步承载，不展开逐元素序；
//!    U3 atexit 原语 own-body 与 exit 期遍历体未逐条在档 → 全局拆卸序＝注册逆序依
//!       C 标准 atexit 语义（UNPROVEN-STD·[`farm_global_teardown_order`]）；
//!    U4 冲刷环终止性承 `[this+8]` 外部再置（注记十一③ 静态未决·「+8 运行期正值
//!       挂起写方＝寄存器间接静态不收敛」注记十三②）→ 环以调用方显式外部再置流＋
//!       步数上界承载；
//!    U5 回调体尾 6 条（[16]–[21]）逐条 SEQ 未在档 PIN（61B sha 全钉＋R240 摘要体形
//!       叙述＋字节预算闭合：[15] 之后 20B＝3+3+7+7·`je` 尾靶＝`entry+0x3b`＝
//!       `pop esi` 站）→ 尾段按与冲刷原语 merge 后段同构承载；
//!    U6 SEH scope 入口（`scope`＝unwind funclet 入口）体语义未取证 → 仅作锚；
//!    U7 KERNEL32 Initialize/DeleteCriticalSection 体内＝OS 语义不模拟。

use super::batch::{DYNAMIC_INIT_TABLE, FN_ATEXIT};

/// 元素步长（锁组数组与元素数组共用；13/13 体 eh 迭代器 elemsz 恒 0xc）。
pub const FARM_ITEM_STRIDE: u32 = 0xc;
/// ctx 布局位距：slot3（CS 域基）→slot2（锁组数组基）；13/13 恒 0x20（24B
/// CRITICAL_SECTION＋8B——间隙语义不在机读面＝仅钉位距）。
pub const FARM_LOCK_ARRAY_OFF: u32 = 0x20;
/// SEH security cookie 全局（13 体同读 `mov eax,[0x6fb6a774]`）。
pub const FARM_SECURITY_COOKIE: u32 = 0x6fb6_a774;
/// CS 成员构造转发体（`push ecx;call [IAT 0x6f94e268]`＝KERNEL32!
/// InitializeCriticalSection thiscall 转发体·14B/7 ret_cc2·注记八②）。
pub const FN_CS_INIT: u32 = 0x6f15_7040;
/// [`FN_CS_INIT`] 的 IAT 槽（KERNEL32!InitializeCriticalSection·注记八②）。
pub const CS_INIT_IAT_SLOT: u32 = 0x6f94_e268;
/// CS 终拆转发体（`push ecx;call [IAT 0x6f94e288]`＝KERNEL32!
/// DeleteCriticalSection·8B/3 ret_cc8·注记八②）。
pub const FN_CS_DELETE: u32 = 0x6f15_71e0;
/// [`FN_CS_DELETE`] 的 IAT 槽（KERNEL32!DeleteCriticalSection·注记八②）。
pub const CS_DELETE_IAT_SLOT: u32 = 0x6f94_e288;
/// 锁组项 ctor（eh vector constructor iterator 第四参·13/13 恒同；own-body 未取证
/// ＝U1）。E-0206/E-0228 宿主单例 +0x20 锁组「构造器 FUN_6f157100」同址 join。
pub const FN_LOCK_ITEM_CTOR: u32 = 0x6f15_7100;
/// 锁组项 dtor（构造侧 eh vector constructor iterator 第五参与拆卸侧 eh vector
/// destructor iterator 第四参·13/13 恒同；own-body 未取证＝U1）。
pub const FN_LOCK_ITEM_DTOR: u32 = 0x6f15_71f0;
/// eh vector constructor iterator（5 参：数组基/步长/计数/元素 ctor/元素 dtor；
/// E-0231 §6-6／E-0341 `FUN_6f885120` 站 0x6f885142 既档身份）。
pub const FN_EH_VEC_CTOR_ITER: u32 = 0x6f77_1ab4;
/// eh vector destructor iterator（4 参：数组基/步长/计数/元素 dtor；E-0341
/// `FUN_6f8851b0` 站 0x6f885224 同址 join——与 ctor 侧异 thunk）。
pub const FN_EH_VEC_DTOR_ITER: u32 = 0x6f77_1b16;

/// 冲刷原语体形（67B/27 条 ret_cc13·十体逐字节恒等·取证注记十一 E4／十二 E2）。
pub const FARM_FLUSH_SIZE: u32 = 67;
/// 冲刷原语指令数。
pub const FARM_FLUSH_INSNS: u32 = 27;
/// 冲刷原语十体共同 sha256（`0x6f7947a0` 与 `0x6f7bc360` 及 R240 八新 callee
/// hex 流逐字节恒等）。
pub const FARM_FLUSH_SHA256: &str =
    "a256f0e8642f30e4f21aa54552718329c526e6da0d15866e60fb310dd9c728ae";
/// 元素析构器回调体形（61B/22 条 ret_cc3·取证注记十⑤／十二 E1）。
pub const FARM_ELEM_DTOR_SIZE: u32 = 61;
/// 元素析构器回调指令数。
pub const FARM_ELEM_DTOR_INSNS: u32 = 22;
/// 租约元素 ctor 体形（32B/9 条·取证注记十三 E1）。
pub const FARM_ELEM_CTOR_SIZE: u32 = 32;
/// 租约元素 ctor 指令数。
pub const FARM_ELEM_CTOR_INSNS: u32 = 9;
/// 租约元素 ctor 十体共同 sha256（十 sha 全同·取证注记十三 E1）。
pub const FARM_ELEM_CTOR_SHA256: &str =
    "628a3e87668645fd7bc3aba5d313c922a00f065a9950b034ee122dbba299b5e8";

/// 对照面（R241 ③·防混淆机读）：E-0071 池原语三体 {原语, 体内字节数, 指令数,
/// 尾形}——池 ctx+8＝inc/dec 计数器，与租约元素 +8＝补码哨兵两形对照（深层归
/// E-0071 池域窗·本模块零越域）。
pub const E0071_POOL_PRIMITIVES: [(u32, u32, u32, &'static str); 3] = [
    (0x6f04_d0f0, 81, 31, "ret_cc15"),
    (0x6f04_d150, 156, 66, "ret_cc4"),
    (0x6f04_d1f0, 21, 9, "ret_cc11"),
];

/// q2 带农场静态对象＝SEH 拆卸体↔init 孪生体（13 体全表行；字段＝取证注记十
/// 逐体 SEQ＋注记十一逐体语义字段机读）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FarmSehBody {
    /// SEH 拆卸体入口（atexit 登记的函数）。
    pub entry: u32,
    /// 体内字节数（115B×7／123B×6 两形）。
    pub size: u32,
    /// 指令数（115B→32／123B→34）。
    pub insns: u32,
    /// 体字节 sha256（取证注记十逐体钉·13 体互异）。
    pub sha256: &'static str,
    /// SEH scope 入口（`push <scope>` 站实参＝unwind funclet 入口·U6 仅锚）。
    pub scope: u32,
    /// 元素析构器（拆卸侧 eh vector destructor iterator 第四参／构造侧第五参）。
    pub elem_dtor: u32,
    /// 两数组公共元素数（拆卸侧 flag1==flag2）。
    pub count: u32,
    /// 元素数组基（拆卸先析／构造后建）。
    pub slot1: u32,
    /// 锁组数组基。
    pub slot2: u32,
    /// CS 域基＝ctx 基（构造先建／拆卸终拆）。
    pub slot3: u32,
    /// init 孪生体入口（动态初始化体）。
    pub init_body: u32,
    /// init 孪生体真界 {入口, 体尾}（取证注记十三 `twin_extents`；11 体 149B＋
    /// 3c0/440 孪生对 131B）。
    pub init_extent: (u32, u32),
    /// 元素构造器（eh vector constructor iterator 第四参）。
    pub elem_ctor: u32,
    /// 动态 init 表索引（E-0300 `probe_render_sdbhost18_ev.py`
    /// `EXP['inittab']['tab']` 查表；`None`＝不在表＝死孪生·R240 E3）。
    pub init_table_idx: Option<u16>,
}

/// 元素析构器（回调）与私有冲刷原语映射行（取证注记十二 E1/E2 机读）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FarmElemDtor {
    /// 回调体入口（13 体 `elem_dtor` 域＝恰此十员）。
    pub entry: u32,
    /// 回调体字节 sha256（十体互异）。
    pub sha256: &'static str,
    /// 私有冲刷原语（回调体首站 `entry+3` 的唯一 call 靶＝该原语唯一 E8 caller）。
    pub flush: u32,
    /// 全镜像 E9 站集（十回调仅 `0x6f7a7590` 一站 `0x6f938623`＝SEH scope 表内
    /// unwind 转发 thunk；余九员空）。
    pub e9_sites: &'static [u32],
}

/// 元素构造器行（取证注记十三 E1/E3 机读）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FarmElemCtor {
    /// ctor 体入口（32B/9 条）。
    pub entry: u32,
    /// 体尾判定 kind（9×ret_true_pad＋`0x6f83dca0` ret_seamless_prologue）。
    pub tail_kind: &'static str,
    /// 以其为 eh vector constructor iterator 第四参的 init 孪生体真界
    /// {体入口, 体尾, `push <ctor>` 站}（站全为 push imm32 形）。
    pub init_extents: &'static [(u32, u32, u32)],
}

// ─────────────────────────
// 13 体全表（取证注记十/十一机读·builder 机械产出零手抄）
// ─────────────────────────

/// q2 带农场 13 全局静态对象＝SEH 拆卸体↔init 孪生体全表（.text 地址升序；
/// 字段＝取证注记十逐体 SEQ＋注记十一逐体语义字段机读）。
pub const Q2_FARM_SEH_BODIES: [FarmSehBody; 13] = [
    FarmSehBody {
        entry: 0x6f94_d3c0,
        size: 115,
        insns: 32,
        sha256: "73cfcad95261c34d258c81e40eefb5969d9510a4eab27fe4918f1a11abfa0a1b",
        scope: 0x6f93_524e,
        elem_dtor: 0x6f78_d7e0,
        count: 2,
        slot1: 0x6fbe_e690,
        slot2: 0x6fbe_e678,
        slot3: 0x6fbe_e658,
        init_body: 0x6f01_83e0,
        init_extent: (0x6f01_83e0, 0x6f01_8463),
        elem_ctor: 0x6f78_d660,
        init_table_idx: Some(1905),
    },
    FarmSehBody {
        entry: 0x6f94_d440,
        size: 115,
        insns: 32,
        sha256: "777093645f5b042b53188b1f7ee4cc610599800ee658052bbd97efd14fec951b",
        scope: 0x6f93_84ae,
        elem_dtor: 0x6f78_d7e0,
        count: 2,
        slot1: 0x6fbe_e690,
        slot2: 0x6fbe_e678,
        slot3: 0x6fbe_e658,
        init_body: 0x6f01_8470,
        init_extent: (0x6f01_8470, 0x6f01_84f3),
        elem_ctor: 0x6f78_d660,
        init_table_idx: None, // 死孪生（不在 init 表·R240 E3）
    },
    FarmSehBody {
        entry: 0x6f94_d4c0,
        size: 115,
        insns: 32,
        sha256: "38bb6e9468927fca68670cc3c35a602265180dc0927b2c2a453eaa65579021d0",
        scope: 0x6f93_84ee,
        elem_dtor: 0x6f7a_7610,
        count: 1,
        slot1: 0x6fbe_f888,
        slot2: 0x6fbe_f87c,
        slot3: 0x6fbe_f85c,
        init_body: 0x6f01_8500,
        init_extent: (0x6f01_8500, 0x6f01_8595),
        elem_ctor: 0x6f7a_54f0,
        init_table_idx: Some(1910),
    },
    FarmSehBody {
        entry: 0x6f94_d540,
        size: 123,
        insns: 34,
        sha256: "9f5d5f3ba4b844c79193717400bbb6bd6df8b1b815ad01dea8d51f024235708d",
        scope: 0x6f93_852e,
        elem_dtor: 0x6f7a_74d0,
        count: 1,
        slot1: 0x6fbe_f850,
        slot2: 0x6fbe_f844,
        slot3: 0x6fbe_f824,
        init_body: 0x6f01_8590,
        init_extent: (0x6f01_8590, 0x6f01_8625),
        elem_ctor: 0x6f7a_5450,
        init_table_idx: Some(1909),
    },
    FarmSehBody {
        entry: 0x6f94_d5c0,
        size: 123,
        insns: 34,
        sha256: "1165c8cd1f91d8198172f95fcd3effbc6ffa19ae1fbb1ba9d53f06d41a978222",
        scope: 0x6f93_856e,
        elem_dtor: 0x6f7a_7590,
        count: 4,
        slot1: 0x6fbe_f8ec,
        slot2: 0x6fbe_f8bc,
        slot3: 0x6fbe_f89c,
        init_body: 0x6f01_8630,
        init_extent: (0x6f01_8630, 0x6f01_86c5),
        elem_ctor: 0x6f7a_54b0,
        init_table_idx: Some(1911),
    },
    FarmSehBody {
        entry: 0x6f94_d880,
        size: 123,
        insns: 34,
        sha256: "84976d09efc15742bb7f8b446e8524d4fb168830d396a74789048b79dee58b82",
        scope: 0x6f93_bace,
        elem_dtor: 0x6f83_de80,
        count: 1,
        slot1: 0x6fbf_01b8,
        slot2: 0x6fbf_01ac,
        slot3: 0x6fbf_018c,
        init_body: 0x6f01_8bd0,
        init_extent: (0x6f01_8bd0, 0x6f01_8c65),
        elem_ctor: 0x6f83_dca0,
        init_table_idx: Some(1931),
    },
    FarmSehBody {
        entry: 0x6f94_d930,
        size: 123,
        insns: 34,
        sha256: "f4c81fcfa3a7a28eb9ab5e3a494110dfd3a394168f36ea0489fd512701ea8091",
        scope: 0x6f93_c94e,
        elem_dtor: 0x6f83_de80,
        count: 1,
        slot1: 0x6fbf_01b8,
        slot2: 0x6fbf_01ac,
        slot3: 0x6fbf_018c,
        init_body: 0x6f01_8d10,
        init_extent: (0x6f01_8d10, 0x6f01_8da5),
        elem_ctor: 0x6f83_dca0,
        init_table_idx: None, // 死孪生（不在 init 表·R240 E3）
    },
    FarmSehBody {
        entry: 0x6f94_d9c0,
        size: 115,
        insns: 32,
        sha256: "b6ef8dc8a1610e1aeda17486e5b301e60cf6c078f78e31328fef557b06a0174e",
        scope: 0x6f93_e84e,
        elem_dtor: 0x6f85_8bf0,
        count: 1,
        slot1: 0x6fbf_1464,
        slot2: 0x6fbf_1458,
        slot3: 0x6fbf_1438,
        init_body: 0x6f01_8dd0,
        init_extent: (0x6f01_8dd0, 0x6f01_8e65),
        elem_ctor: 0x6f85_7e60,
        init_table_idx: Some(1939),
    },
    FarmSehBody {
        entry: 0x6f94_da40,
        size: 123,
        insns: 34,
        sha256: "2d92f4fb25575ef236e2aadaabd0b023596c8f75b07963d18708df2e0cb23a5b",
        scope: 0x6f93_e88e,
        elem_dtor: 0x6f85_8cb0,
        count: 8,
        slot1: 0x6fbf_14f4,
        slot2: 0x6fbf_1494,
        slot3: 0x6fbf_1474,
        init_body: 0x6f01_8e60,
        init_extent: (0x6f01_8e60, 0x6f01_8ef5),
        elem_ctor: 0x6f85_7ec0,
        init_table_idx: Some(1937),
    },
    FarmSehBody {
        entry: 0x6f94_dad0,
        size: 115,
        insns: 32,
        sha256: "8bebc9dfd25a7d7ad2eadaee5fc0447565370578b0cfc472241b71cecc23153a",
        scope: 0x6f93_fd4e,
        elem_dtor: 0x6f86_cfe0,
        count: 1,
        slot1: 0x6fbf_1638,
        slot2: 0x6fbf_162c,
        slot3: 0x6fbf_160c,
        init_body: 0x6f01_8f20,
        init_extent: (0x6f01_8f20, 0x6f01_8fb5),
        elem_ctor: 0x6f86_c600,
        init_table_idx: Some(1946),
    },
    FarmSehBody {
        entry: 0x6f94_db50,
        size: 115,
        insns: 32,
        sha256: "d1901dc19a07cade54634b0acd2907f9c406e6ef372b988dc6692e17ff6f3ce8",
        scope: 0x6f93_fd8e,
        elem_dtor: 0x6f86_d020,
        count: 1,
        slot1: 0x6fbf_1600,
        slot2: 0x6fbf_15f4,
        slot3: 0x6fbf_15d4,
        init_body: 0x6f01_8fb0,
        init_extent: (0x6f01_8fb0, 0x6f01_9045),
        elem_ctor: 0x6f86_c620,
        init_table_idx: Some(1945),
    },
    FarmSehBody {
        entry: 0x6f94_dbe0,
        size: 123,
        insns: 34,
        sha256: "a6d80dcff15bafe9dc1301c7219da4b51987f6adb1d42a79009b749c3a96508b",
        scope: 0x6f93_fdce,
        elem_dtor: 0x6f85_8cb0,
        count: 1,
        slot1: 0x6fbf_1590,
        slot2: 0x6fbf_1584,
        slot3: 0x6fbf_1564,
        init_body: 0x6f01_9080,
        init_extent: (0x6f01_9080, 0x6f01_9115),
        elem_ctor: 0x6f85_7ec0,
        init_table_idx: Some(1940),
    },
    FarmSehBody {
        entry: 0x6f94_dcb0,
        size: 115,
        insns: 32,
        sha256: "de130b67cb82ff1bdcc9f453bf48019ae083bc3c40ebb3e58af60423f90beacf",
        scope: 0x6f94_04ae,
        elem_dtor: 0x6f87_89b0,
        count: 1,
        slot1: 0x6fbf_1694,
        slot2: 0x6fbf_1688,
        slot3: 0x6fbf_1668,
        init_body: 0x6f01_9170,
        init_extent: (0x6f01_9170, 0x6f01_9205),
        elem_ctor: 0x6f87_8710,
        init_table_idx: Some(1947),
    },
];

// ─────────────────────────
// 元素析构器↔冲刷原语映射（取证注记十二机读）
// ─────────────────────────

/// 十元素析构器（回调）↔十私有冲刷原语一一映射（R238 两形＋R240 八形；
/// 回调 61B/0x3d·22 条 ret_cc3·sha 十体互异；冲刷原语 67B·27 条·十体
/// sha 全同 [`FARM_FLUSH_SHA256`]；E8 恰 1＝回调体首站 `entry+3`）。
pub const Q2_FARM_ELEM_DTORS: [FarmElemDtor; 10] = [
    FarmElemDtor {
        entry: 0x6f78_d7e0,
        sha256: "4568387df2a35c6e7da601bdaa1f7896eafb865ddb0253a4a96138927575e86c",
        flush: 0x6f79_47a0,
        e9_sites: &[],
    },
    FarmElemDtor {
        entry: 0x6f7a_74d0,
        sha256: "3fc56c97ccf966ad0f88b1a626f6d7631605be73ecc3b2d396d59b589d587f33",
        flush: 0x6f7b_c360,
        e9_sites: &[],
    },
    FarmElemDtor {
        entry: 0x6f7a_7590,
        sha256: "35bbf74bc58363bac44302fee7c0b6961e92a52feed74541d26e3d4ae3955a68",
        flush: 0x6f7b_c440,
        e9_sites: &[0x6f93_8623],
    },
    FarmElemDtor {
        entry: 0x6f7a_7610,
        sha256: "53e4b55c4c73f4f88c5697fd990f7662e1ecad7556c83620bde61f04bdf0fb5b",
        flush: 0x6f7b_c4d0,
        e9_sites: &[],
    },
    FarmElemDtor {
        entry: 0x6f83_de80,
        sha256: "f026ac988c218f578f0eca17c5a95d4f40167537b4242c6d97d62a4ec239ce57",
        flush: 0x6f84_1140,
        e9_sites: &[],
    },
    FarmElemDtor {
        entry: 0x6f85_8bf0,
        sha256: "f919c794b2ee570e041a74322374743ef4afd85de43e1c3877de76c567bfc909",
        flush: 0x6f86_5110,
        e9_sites: &[],
    },
    FarmElemDtor {
        entry: 0x6f85_8cb0,
        sha256: "478b4bbe8d6f804d95393a0bbe7cc2460e2e387e498b8f39650630ca825bc707",
        flush: 0x6f86_51f0,
        e9_sites: &[],
    },
    FarmElemDtor {
        entry: 0x6f86_cfe0,
        sha256: "1122198a8756209296be579e3e244ad0b4815f668085aad3750ff1ba28ec94bd",
        flush: 0x6f87_5c20,
        e9_sites: &[],
    },
    FarmElemDtor {
        entry: 0x6f86_d020,
        sha256: "c1377fbf712c8518a1f8a433346df07583b24cc303eef125ecdd924693d77e33",
        flush: 0x6f87_5c70,
        e9_sites: &[],
    },
    FarmElemDtor {
        entry: 0x6f87_89b0,
        sha256: "572dd0184bec92654179a7e971c487969b808aaab8577c731774584dff3e0590",
        flush: 0x6f87_9c50,
        e9_sites: &[],
    },
];

// ─────────────────────────
// 元素构造器（取证注记十三机读）
// ─────────────────────────

/// 十元素构造器（32B/9 条逐字节恒等单形＝租约元素三字段初始化原语；
/// `init_extents`＝以其为 eh ctor 迭代器第四参的 init 孪生体真界
/// {体入口, 体尾, `push <ctor>` 站}，13 体全覆盖：0x6f78d660/0x6f83dca0/
/// 0x6f857ec0 三员各双孪生）。
pub const Q2_FARM_ELEM_CTORS: [FarmElemCtor; 10] = [
    FarmElemCtor {
        entry: 0x6f78_d660,
        tail_kind: "ret_true_pad",
        init_extents: &[
            (0x6f01_83e0, 0x6f01_8463, 0x6f01_8431),
            (0x6f01_8470, 0x6f01_84f3, 0x6f01_84c1),
        ],
    },
    FarmElemCtor {
        entry: 0x6f7a_5450,
        tail_kind: "ret_true_pad",
        init_extents: &[(0x6f01_8590, 0x6f01_8625, 0x6f01_85e9)],
    },
    FarmElemCtor {
        entry: 0x6f7a_54b0,
        tail_kind: "ret_true_pad",
        init_extents: &[(0x6f01_8630, 0x6f01_86c5, 0x6f01_8689)],
    },
    FarmElemCtor {
        entry: 0x6f7a_54f0,
        tail_kind: "ret_true_pad",
        init_extents: &[(0x6f01_8500, 0x6f01_8595, 0x6f01_8551)],
    },
    FarmElemCtor {
        entry: 0x6f83_dca0,
        tail_kind: "ret_seamless_prologue",
        init_extents: &[
            (0x6f01_8bd0, 0x6f01_8c65, 0x6f01_8c29),
            (0x6f01_8d10, 0x6f01_8da5, 0x6f01_8d69),
        ],
    },
    FarmElemCtor {
        entry: 0x6f85_7e60,
        tail_kind: "ret_true_pad",
        init_extents: &[(0x6f01_8dd0, 0x6f01_8e65, 0x6f01_8e21)],
    },
    FarmElemCtor {
        entry: 0x6f85_7ec0,
        tail_kind: "ret_true_pad",
        init_extents: &[
            (0x6f01_8e60, 0x6f01_8ef5, 0x6f01_8eb9),
            (0x6f01_9080, 0x6f01_9115, 0x6f01_90d9),
        ],
    },
    FarmElemCtor {
        entry: 0x6f86_c600,
        tail_kind: "ret_true_pad",
        init_extents: &[(0x6f01_8f20, 0x6f01_8fb5, 0x6f01_8f71)],
    },
    FarmElemCtor {
        entry: 0x6f86_c620,
        tail_kind: "ret_true_pad",
        init_extents: &[(0x6f01_8fb0, 0x6f01_9045, 0x6f01_9001)],
    },
    FarmElemCtor {
        entry: 0x6f87_8710,
        tail_kind: "ret_true_pad",
        init_extents: &[(0x6f01_9170, 0x6f01_9205, 0x6f01_91c1)],
    },
];

// ─────────────────────────
// 布局与计划模型
// ─────────────────────────

/// 单对象布局（由 slot3 与 count 派生；13/13 恒等式核验）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FarmLayout {
    /// CS 域基（ctx 基＝slot3）。
    pub cs: u32,
    /// 锁组数组基（`cs+FARM_LOCK_ARRAY_OFF`）。
    pub locks: u32,
    /// 元素数组基（`locks+count×FARM_ITEM_STRIDE`）。
    pub elems: u32,
    /// 两数组公共元素数。
    pub count: u32,
}

/// 布局恒等式（13/13 机读）：`slot2==slot3+0x20 ∧ slot1==slot2+count×0xc`。
pub fn farm_layout_holds(slot3: u32, slot2: u32, slot1: u32, count: u32) -> bool {
    slot2 == slot3.wrapping_add(FARM_LOCK_ARRAY_OFF)
        && slot1 == slot2.wrapping_add(count.wrapping_mul(FARM_ITEM_STRIDE))
}

/// 由表行派生布局（表行＝在档机读；恒等式破坏即断言＝调用方契约，同
/// `batch_draw_plan` 域断言风格）。
pub fn farm_layout(body: &FarmSehBody) -> FarmLayout {
    assert!(
        farm_layout_holds(body.slot3, body.slot2, body.slot1, body.count),
        "农场静态对象布局恒等式破坏：slot3={:08x} slot2={:08x} slot1={:08x} count={}",
        body.slot3,
        body.slot2,
        body.slot1,
        body.count
    );
    FarmLayout {
        cs: body.slot3,
        locks: body.slot2,
        elems: body.slot1,
        count: body.count,
    }
}

impl FarmSehBody {
    /// 123B 形（`push ecx`＋`mov [ebp-0x10],slot3` 两站在场；注记十一字段
    /// init10==slot3 的体类）。
    pub fn is_long_form(&self) -> bool {
        self.size == 123
    }

    /// 运行期活性：`init_table_idx.is_some()`（在动态 init 表＝被注册被调用；
    /// `false`＝死孪生·R240 E3）。
    pub fn is_live(&self) -> bool {
        self.init_table_idx.is_some()
    }
}

/// 动态初始化步骤（init 孪生体逐句·注记十一 E2 `parse_twin` 读数级：CS 站与
/// atexit 站逐句、eh 迭代器两调用以五参压栈序聚合）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FarmInitStep {
    /// `mov ecx,slot3`→`call 0x6f157040`（KERNEL32!InitializeCriticalSection）。
    CsInit { this: u32 },
    /// `push <dtor>;push <ctor>;push <count>;push <0xc>;push <array>`→
    /// `call 0x6f771ab4`（栈参右到左：dtor 最先、array 最后＝call 时栈顶）。
    EhVecCtor {
        array: u32,
        stride: u32,
        count: u32,
        ctor: u32,
        dtor: u32,
    },
    /// `push <SEH 体>`→`call 0x6f77121f`（atexit 登记；[`super::batch::FN_ATEXIT`]）。
    AtexitRegister { seh_body: u32, fn_addr: u32 },
}

/// 动态初始化序（init 孪生体·注记十一 E2）：CS 成员构造→eh vector constructor
/// iterator（锁组数组）→eh vector constructor iterator（元素数组）→atexit 登记。
pub fn farm_init_plan(body: &FarmSehBody) -> [FarmInitStep; 4] {
    [
        FarmInitStep::CsInit { this: body.slot3 },
        FarmInitStep::EhVecCtor {
            array: body.slot2,
            stride: FARM_ITEM_STRIDE,
            count: body.count,
            ctor: FN_LOCK_ITEM_CTOR,
            dtor: FN_LOCK_ITEM_DTOR,
        },
        FarmInitStep::EhVecCtor {
            array: body.slot1,
            stride: FARM_ITEM_STRIDE,
            count: body.count,
            ctor: body.elem_ctor,
            dtor: body.elem_dtor,
        },
        FarmInitStep::AtexitRegister {
            seh_body: body.entry,
            fn_addr: FN_ATEXIT,
        },
    ]
}

/// 拆卸步骤（SEH 体逐句·注记十完整 SEQ；相邻同组指令聚合为一步，聚合序＝
/// 指令序——state 旗写恒在「实参就绪之后、call 之前」）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FarmTeardownStep {
    /// `push ebp;mov ebp,esp;push -1;push <scope>;mov eax,fs:[0];push eax`
    /// （旧链头入栈）。
    SehFramePrologue { scope: u32 },
    /// 123B 形专属：旧链头后 `push ecx`（this 栈槽 `[ebp-0x10]` 占位·无配对 pop·
    /// 尾 `mov esp,ebp` 回收）。
    SpillEcx,
    /// `mov eax,[cookie];xor eax,ebp;push eax`（cookie 槽；两形均无校验调用·
    /// 尾 `pop ecx` 丢弃）。
    SehCookieSlot { cookie: u32 },
    /// `lea eax,[ebp-0xc];mov fs:[0],eax`（SEH 链入）。
    SehChainInstall,
    /// 123B 形专属：`mov dword ptr [ebp-0x10],slot3`（this 局部副本＝注记十一
    /// 字段名 init10）。
    StoreThisCopy { slot: i32, this: u32 },
    /// `push <dtor>;push <count>;push <0xc>;push <array>`（eh vector destructor
    /// iterator 实参·右到左：dtor 最先、array 最后）。
    EhVecDtorArgs {
        array: u32,
        stride: u32,
        count: u32,
        dtor: u32,
    },
    /// `[ebp-4]` state 旗写（SEH tryLevel 槽复用）：`byte=true`＝
    /// `mov byte ptr [ebp-4],0`；`false`＝`mov dword ptr [ebp-4],imm32`。
    SetState { value: i32, byte: bool },
    /// `call 0x6f771b16`（eh vector destructor iterator）。
    EhVecDtorCall,
    /// `mov ecx,<this>`（thiscall 实参装载）。
    LoadEcx { this: u32 },
    /// `call 0x6f1571e0`（KERNEL32!DeleteCriticalSection·this 已由
    /// [`FarmTeardownStep::LoadEcx`] 装载）。
    CsDeleteCall,
    /// `mov ecx,[ebp-0xc];mov fs:[0],ecx;pop ecx;mov esp,ebp;pop ebp;ret`
    /// （SEH 链恢复＋框架拆除）。
    SehFrameLeave,
}

/// 拆卸序（SEH 体逐句）：115B 形 13 步／123B 形 15 步＝成员逆序对称（构造
/// slot3→slot2→slot1／拆卸 slot1→slot2→slot3）。
pub fn farm_teardown_plan(body: &FarmSehBody) -> Vec<FarmTeardownStep> {
    let long = body.is_long_form();
    let mut p = Vec::with_capacity(13 + usize::from(long) * 2);
    p.push(FarmTeardownStep::SehFramePrologue { scope: body.scope });
    if long {
        p.push(FarmTeardownStep::SpillEcx);
    }
    p.push(FarmTeardownStep::SehCookieSlot {
        cookie: FARM_SECURITY_COOKIE,
    });
    p.push(FarmTeardownStep::SehChainInstall);
    if long {
        p.push(FarmTeardownStep::StoreThisCopy {
            slot: -0x10,
            this: body.slot3,
        });
    }
    p.push(FarmTeardownStep::EhVecDtorArgs {
        array: body.slot1,
        stride: FARM_ITEM_STRIDE,
        count: body.count,
        dtor: body.elem_dtor,
    });
    p.push(FarmTeardownStep::SetState {
        value: 1,
        byte: false,
    });
    p.push(FarmTeardownStep::EhVecDtorCall);
    p.push(FarmTeardownStep::EhVecDtorArgs {
        array: body.slot2,
        stride: FARM_ITEM_STRIDE,
        count: body.count,
        dtor: FN_LOCK_ITEM_DTOR,
    });
    p.push(FarmTeardownStep::SetState {
        value: 0,
        byte: true,
    });
    p.push(FarmTeardownStep::EhVecDtorCall);
    p.push(FarmTeardownStep::LoadEcx { this: body.slot3 });
    p.push(FarmTeardownStep::SetState {
        value: -1,
        byte: false,
    });
    p.push(FarmTeardownStep::CsDeleteCall);
    p.push(FarmTeardownStep::SehFrameLeave);
    p
}

/// 拆卸序 state 旗三写 `{值, 是否 byte 写}`（注记十一 `[1,0,0xffffffff]`）。
pub fn farm_state_flags(body: &FarmSehBody) -> [(i32, bool); 3] {
    let mut out = [(0i32, false); 3];
    let mut n = 0;
    for step in farm_teardown_plan(body) {
        if let FarmTeardownStep::SetState { value, byte } = step {
            out[n] = (value, byte);
            n += 1;
        }
    }
    assert_eq!(n, 3, "SEH 拆卸体 state 旗写恰三站");
    out
}

/// 构造/拆卸成员逆序对称（13/13 机读不变量）：init 三成员序
/// {slot3,slot2,slot1}＝拆卸成员步逆序；拆卸第 i 个 eh 迭代器的 dtor 参＝
/// init 中**同一数组**那次 eh ctor 迭代器的 dtor 参（数组逆序配对
/// `j=1-i`）。
pub fn farm_init_teardown_symmetric(body: &FarmSehBody) -> bool {
    let init = farm_init_plan(body);
    let init_members = [
        match init[0] {
            FarmInitStep::CsInit { this } => this,
            _ => unreachable!(),
        },
        match init[1] {
            FarmInitStep::EhVecCtor { array, .. } => array,
            _ => unreachable!(),
        },
        match init[2] {
            FarmInitStep::EhVecCtor { array, .. } => array,
            _ => unreachable!(),
        },
    ];
    // init 第 j 次迭代器调用的 dtor 参（j=0 锁组数组·j=1 元素数组）
    let init_dtors = [
        match init[1] {
            FarmInitStep::EhVecCtor { dtor, .. } => dtor,
            _ => unreachable!(),
        },
        match init[2] {
            FarmInitStep::EhVecCtor { dtor, .. } => dtor,
            _ => unreachable!(),
        },
    ];
    let mut td = [0u32; 3];
    let mut td_dtors = [0u32; 2];
    let (mut m, mut k) = (0, 0);
    for step in farm_teardown_plan(body) {
        match step {
            FarmTeardownStep::EhVecDtorArgs { array, dtor, .. } => {
                td[m] = array;
                m += 1;
                td_dtors[k] = dtor;
                k += 1;
            }
            FarmTeardownStep::LoadEcx { this } => {
                td[m] = this;
                m += 1;
            }
            _ => {}
        }
    }
    m == 3
        && k == 2
        && td == [init_members[2], init_members[1], init_members[0]]
        // 拆卸第 k 次迭代器（数组=td[k]）的 dtor＝init 同数组调用 j=1-k 的 dtor
        && (0..2).all(|k| td_dtors[k] == init_dtors[1 - k])
}

// ─────────────────────────
// 活性与全局序
// ─────────────────────────

/// 按 SEH 体入口查表行。
pub fn farm_body_by_entry(entry: u32) -> Option<&'static FarmSehBody> {
    Q2_FARM_SEH_BODIES.iter().find(|b| b.entry == entry)
}

/// init 表项地址（`DYNAMIC_INIT_TABLE.0 + idx×4`；死孪生 `None`）。
pub fn farm_init_table_site(body: &FarmSehBody) -> Option<u32> {
    body.init_table_idx
        .map(|idx| DYNAMIC_INIT_TABLE.0.wrapping_add(u32::from(idx) * 4))
}

/// 运行期活体（在动态 init 表＝被注册被调用）·init 表索引升序＝**全局动态初始化
/// 序**（E-0300 增补八十四表全界＋`probe_render_sdbhost18_ev.py`
/// `EXP['inittab']['tab']` 查表；死孪生两体不在其内）。
pub fn farm_global_init_order() -> Vec<&'static FarmSehBody> {
    let mut live: Vec<&'static FarmSehBody> =
        Q2_FARM_SEH_BODIES.iter().filter(|b| b.is_live()).collect();
    live.sort_by_key(|b| b.init_table_idx);
    live
}

/// 死孪生对 `{活体, 死体}`（R240 E3：同 slot 三元组/同 count/同 cb/同 ctor；死体
/// init 孪生不在 init 表＝不被注册不被调用·其 atexit push 的 SEH 体传递性死——
/// 运行期拆卸只走活体各一次＝无双构造无双拆卸）。
pub fn farm_dead_twins() -> Vec<(&'static FarmSehBody, &'static FarmSehBody)> {
    let mut out = Vec::new();
    for dead in Q2_FARM_SEH_BODIES.iter().filter(|b| !b.is_live()) {
        if let Some(live) = Q2_FARM_SEH_BODIES.iter().find(|b| {
            b.is_live()
                && b.slot1 == dead.slot1
                && b.slot2 == dead.slot2
                && b.slot3 == dead.slot3
                && b.count == dead.count
                && b.elem_dtor == dead.elem_dtor
                && b.elem_ctor == dead.elem_ctor
        }) {
            out.push((live, dead));
        }
    }
    out
}

/// **全局拆卸序**（atexit LIFO＝注册逆序·U3 UNPROVEN-STD：`0x6f77121f` own-body
/// 与 exit 期遍历体未逐条在档，逆序依 C 标准 atexit 语义）。
pub fn farm_global_teardown_order() -> Vec<&'static FarmSehBody> {
    let mut order = farm_global_init_order();
    order.reverse();
    order
}

/// 按入口查元素析构器映射行。
pub fn farm_elem_dtor(entry: u32) -> Option<&'static FarmElemDtor> {
    Q2_FARM_ELEM_DTORS.iter().find(|d| d.entry == entry)
}

/// 按入口查元素构造器行。
pub fn farm_elem_ctor(entry: u32) -> Option<&'static FarmElemCtor> {
    Q2_FARM_ELEM_CTORS.iter().find(|c| c.entry == entry)
}

// ─────────────────────────
// 冲刷原语／租约元素 ctor／元素析构器（合成内存上的逐句模型）
// ─────────────────────────

/// 合成内存 dword 读写面（模型执行与测试向量共用）。
pub trait DwordMem {
    /// 读 dword（`mov reg,[va]`）。
    fn rd(&self, va: u32) -> u32;
    /// 写 dword（`mov [va],reg/imm32`）。
    fn wr(&mut self, va: u32, v: u32);
}

/// 参考实现：稀疏 dword 内存（未写地址读 0）。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SparseDwords(pub std::collections::BTreeMap<u32, u32>);

impl DwordMem for SparseDwords {
    fn rd(&self, va: u32) -> u32 {
        self.0.get(&va).copied().unwrap_or(0)
    }

    fn wr(&mut self, va: u32, v: u32) {
        self.0.insert(va, v);
    }
}

/// 环头读（冲刷原语 SEQ +4/+7/+9：`mov eax,[edi+8];test eax,eax;jle 出`）。
/// `Some(desc)`＝>0（挂起描述符指针）；`None`＝≤0（补码哨兵/零＝无挂起态）。
pub fn flush_head(this: u32, mem: &dyn DwordMem) -> Option<u32> {
    let eax = mem.rd(this.wrapping_add(8));
    if (eax as i32) > 0 {
        Some(eax)
    } else {
        None
    }
}

/// 释放一步产物（「计数 ≤0 取反」惯式＋自由位入位＋计数回写＋双清）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlushRelease {
    /// 被释放的描述符地址。
    pub desc: u32,
    /// `[desc+4]`（node）。
    pub node: u32,
    /// 自由位入位写址：哨兵态（count≤0）＝`!count`＝`&desc.node`（自环）；正值
    /// count＝`count+&desc.node−node[+4]`。
    pub slot_va: u32,
    /// 计数回写值（`[desc+8]` 原值→`[node+4]`）。
    pub count: u32,
}

/// 「计数 ≤0 取反」惯式源头的地址算术（冲刷原语 SEQ +18..+35／回调 [6]..[13]
/// 同构）：`count>0`→`count+&desc.node−node[+4]`；否则`!count`。
pub fn release_slot_va(desc: u32, node: u32, count: u32, mem: &dyn DwordMem) -> u32 {
    if (count as i32) > 0 {
        count
            .wrapping_add(desc.wrapping_add(4))
            .wrapping_sub(mem.rd(node.wrapping_add(4)))
    } else {
        !count
    }
}

/// 描述符释放一步（冲刷原语 SEQ +11..+62 逐句；回调 [3]–[21] 同构＝寄存器换名）：
/// `node==0`→`je` 回边（`None`·描述符保持）；否则入位→计数回写→双清。
pub fn flush_release_step(desc: u32, mem: &mut dyn DwordMem) -> Option<FlushRelease> {
    let node = mem.rd(desc.wrapping_add(4)); // +11 mov esi,[eax+4]
    if node == 0 {
        return None; // +14 test esi,esi; +16 je 回边
    }
    let count = mem.rd(desc.wrapping_add(8)); // +18 mov edx,[eax+8]
    let slot_va = release_slot_va(desc, node, count, mem); // +21..+35
    mem.wr(slot_va, node); // +37 mov [edx],esi
    let node2 = mem.rd(desc.wrapping_add(4)); // +39 mov edx,[eax+4]
    let count2 = mem.rd(desc.wrapping_add(8)); // +42 mov ecx,[eax+8]
    mem.wr(node2.wrapping_add(4), count2); // +45 mov [edx+4],ecx
    mem.wr(desc.wrapping_add(4), 0); // +48 mov [eax+4],0
    mem.wr(desc.wrapping_add(8), 0); // +55 mov [eax+8],0
    Some(FlushRelease {
        desc,
        node,
        slot_va,
        count: count2,
    })
}

/// 冲刷环结果。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlushRun {
    /// 已释放描述符序（环序）。
    pub released: Vec<FlushRelease>,
    /// `node==0` 回边次数（描述符保持不动·重读环头）。
    pub skipped: u32,
    /// 触顶 `max_steps`（防御性上界·非引擎语义——环终止性承 `[this+8]` 外部再置
    /// ＝U4）。
    pub exhausted: bool,
}

/// 冲刷原语全环（SEQ +4 回边逐句）：每步后重读 `[this+8]`；终止＝环头 ≤0。
/// 环体内不写 `[this+8]`——终止依赖外部再置（注记十一③ 静态未决），调用方以
/// 内存写钩子／步数上界承载。
pub fn flush_pending_chain(this: u32, mem: &mut dyn DwordMem, max_steps: usize) -> FlushRun {
    let mut run = FlushRun {
        released: Vec::new(),
        skipped: 0,
        exhausted: false,
    };
    for _ in 0..max_steps {
        let Some(desc) = flush_head(this, mem) else {
            return run; // +4..+9 jle 出
        };
        match flush_release_step(desc, mem) {
            Some(r) => run.released.push(r),
            None => run.skipped += 1, // +16 je 回边
        } // +62 jmp 回边
    }
    run.exhausted = flush_head(this, mem).is_some();
    run
}

/// 租约元素三字段终态（ctor 32B/9 条逐句·取证注记十三 E1/E2）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LeaseElem {
    /// `+0` 保留（`mov [ecx],0`）。
    pub reserved: u32,
    /// `+4` node 链（`mov [eax],eax`·eax=`elem+4`＝自指）。
    pub node: u32,
    /// `+8` 挂起槽补码哨兵（`mov [ecx+8],eax`·eax=`!(elem+4)`＝负值域＝无挂起态）。
    pub pending: u32,
}

/// 租约元素 ctor 终态（9 条逐句的净效应）。
pub fn lease_elem_init(elem: u32) -> LeaseElem {
    let node = elem.wrapping_add(4); // lea eax,[ecx+4]
    LeaseElem {
        reserved: 0,
        node,
        pending: !node, // not eax
    }
}

/// 租约元素 ctor 逐句落位（含中间写：`[elem+4]=0`→`[elem+8]=0` 先行·后覆写）。
pub fn lease_elem_apply(elem: u32, mem: &mut dyn DwordMem) -> LeaseElem {
    let eax = elem.wrapping_add(4); // lea eax,[ecx+4]
    mem.wr(eax, 0); // mov [eax],0
    mem.wr(eax.wrapping_add(4), 0); // mov [eax+4],0
    mem.wr(eax, eax); // mov [eax],eax
    let eax = !eax; // not eax
    mem.wr(elem.wrapping_add(8), eax); // mov [ecx+8],eax
    mem.wr(elem, 0); // mov eax,ecx; mov [ecx],0
    LeaseElem {
        reserved: 0,
        node: elem.wrapping_add(4),
        pending: eax,
    }
}

/// 元素析构器回调产物。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElemDtorTrace {
    /// 首站 `call <私有冲刷原语>`（this 不变）的冲刷环结果。
    pub flush: FlushRun,
    /// 自卸步（[3]–[14] 逐句＋[15]–[21] 尾段承载体形；`je` 空退＝`None`）。
    pub self_release: Option<FlushRelease>,
}

/// 元素析构器回调（61B/22 条）：`push esi;mov esi,ecx`→`call <冲刷原语>`（this
/// 不变）→同惯式自卸（[3]–[14] 与冲刷原语 +11..+37 逐句同构·寄存器换名
/// esi↔eax/edx↔esi/ecx↔edx/eax↔ecx；[15]＝+39）→尾段。**尾 6 条（[16]–[21]）
/// 逐条 SEQ 未在档 PIN＝U5**：按 R240 摘要体形「`[edx+4]`=计数回写；`esi+4`/
/// `esi+8` 双清；`pop esi;ret`」＋字节预算闭合（[15] 之后恰 20B＝3+3+7+7·`je`
/// 尾靶 `entry+0x3b`＝`pop esi` 站）承认为冲刷原语 merge 后段同构。
pub fn elem_dtor_step(this: u32, mem: &mut dyn DwordMem, max_steps: usize) -> ElemDtorTrace {
    let flush = flush_pending_chain(this, mem, max_steps); // [2] call 冲刷原语
    let self_release = flush_release_step(this, mem); // [3]..[21]
    ElemDtorTrace {
        flush,
        self_release,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 表自洽：13 行布局恒等式＋地址升序＋115B/123B 两形计数。
    #[test]
    fn table_shape_and_layout() {
        assert_eq!(Q2_FARM_SEH_BODIES.len(), 13);
        for pair in Q2_FARM_SEH_BODIES.windows(2) {
            assert!(pair[0].entry < pair[1].entry);
        }
        for b in &Q2_FARM_SEH_BODIES {
            assert!(farm_layout_holds(b.slot3, b.slot2, b.slot1, b.count));
            let expect = if b.is_long_form() {
                (123, 34)
            } else {
                (115, 32)
            };
            assert_eq!((b.size, b.insns), expect);
            assert!(farm_elem_dtor(b.elem_dtor).is_some());
            assert!(farm_elem_ctor(b.elem_ctor).is_some());
            assert!(farm_init_teardown_symmetric(b));
        }
        assert_eq!(
            Q2_FARM_SEH_BODIES
                .iter()
                .filter(|b| b.is_long_form())
                .count(),
            6
        );
    }

    /// 全局序：11 活体索引升序；死孪生恰两对；拆卸序＝初始化序逆。
    #[test]
    fn global_order_shape() {
        let init = farm_global_init_order();
        assert_eq!(init.len(), 11);
        assert!(init
            .windows(2)
            .all(|w| w[0].init_table_idx < w[1].init_table_idx));
        let mut td = farm_global_teardown_order();
        td.reverse();
        assert_eq!(td, init);
        let twins = farm_dead_twins();
        assert_eq!(twins.len(), 2);
        for (live, dead) in twins {
            assert!(live.is_live() && !dead.is_live());
            assert!(farm_init_table_site(dead).is_none());
        }
    }

    /// 计划序：state 旗 [1,0,-1]＋写宽度 {dword,byte,dword}；拆卸步骤数 13/15；
    /// state 旗写恒在实参/装载步之后、call 步之前。
    #[test]
    fn plan_shapes() {
        for b in &Q2_FARM_SEH_BODIES {
            assert_eq!(farm_state_flags(b), [(1, false), (0, true), (-1, false)]);
            let plan = farm_teardown_plan(b);
            assert_eq!(plan.len(), if b.is_long_form() { 15 } else { 13 });
            for (i, step) in plan.iter().enumerate() {
                if matches!(step, FarmTeardownStep::SetState { .. }) {
                    assert!(
                        matches!(
                            plan[i - 1],
                            FarmTeardownStep::EhVecDtorArgs { .. }
                                | FarmTeardownStep::LoadEcx { .. }
                        ),
                        "state 旗写前一步恒为实参/装载步"
                    );
                    assert!(
                        matches!(
                            plan[i + 1],
                            FarmTeardownStep::EhVecDtorCall | FarmTeardownStep::CsDeleteCall
                        ),
                        "state 旗写后一步恒为 call 步"
                    );
                }
            }
            assert_eq!(farm_init_plan(b).len(), 4);
        }
    }

    /// ctor 三字段：`{+0=0·+4=elem+4·+8=!(elem+4)}`·逐句落位与终态恒等。
    #[test]
    fn lease_elem_ctor_fields() {
        let mut mem = SparseDwords::default();
        assert_eq!(
            lease_elem_apply(0x6fbe_e690, &mut mem),
            lease_elem_init(0x6fbe_e690)
        );
        let e = lease_elem_init(0x6fbe_e690);
        assert_eq!(e.node, 0x6fbe_e694);
        assert_eq!(e.pending, 0x9041_196b);
        assert_eq!(mem.rd(0x6fbe_e690), 0);
        assert_eq!(mem.rd(0x6fbe_e694), 0x6fbe_e694);
        assert_eq!(mem.rd(0x6fbe_e698), 0x9041_196b);
    }

    /// 冲刷原语：哨兵态零步出；挂起态自环释放；node==0 回边；外部再置终止。
    #[test]
    fn flush_chain_semantics() {
        // 哨兵态：this+8=!(this+4) ≤0 → 零步出。
        let this = 0x1000u32;
        let mut mem = SparseDwords::default();
        mem.wr(this + 4, this + 4);
        mem.wr(this + 8, !(this + 4));
        let run = flush_pending_chain(this, &mut mem, 64);
        assert!(run.released.is_empty() && run.skipped == 0 && !run.exhausted);

        // 挂起态：this+8=desc>0·desc{node=N,count=哨兵}→自环释放（写址=&desc.node）。
        let (desc, node) = (0x2000u32, 0x3000u32);
        let mut mem = SparseDwords::default();
        mem.wr(this + 8, desc);
        mem.wr(desc + 4, node);
        mem.wr(desc + 8, !(desc + 4));
        let run = flush_pending_chain(this, &mut mem, 8);
        // 环体内不写 this+8——外部未再置＝触顶（U4）。
        assert!(run.exhausted);
        let r = run.released[0];
        assert_eq!(r.slot_va, desc + 4);
        assert_eq!(mem.rd(desc + 4), 0);
        assert_eq!(mem.rd(desc + 8), 0);
        assert_eq!(mem.rd(node + 4), !(desc + 4));
    }
}
