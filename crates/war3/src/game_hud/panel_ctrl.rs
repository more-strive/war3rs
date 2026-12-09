//! 深体 FUN_6f3655d0 结构面（E-0333 增补（HUD-EV7）落码契约 G4 消费；
//! HUD-W8 纯消费写码窗，2026-12-08；零 REA job、零 War3.exe 启动/attach、
//! 零运行期探针）。
//!
//! 档位＝**站钉转录档**（static 摘要 §7 全站＋真体边界）；**逐式语义与
//! 255B 查表业务名＝R172 沿留**（消费域窗；extent＝H3/K18 定谳 255B
//! [`LOOKUP_TABLE_RANGE`]），产品面只建模结构：七表惰初始化＋网格查询族
//! 计数＋四路派发＋结果域 {1,2,3}。
//! 验收＝`tests/battle_hud_e0333h.rs`（e0333h 摘要 §7 逐站解析钉＋结构向
//! 量）。消费接口＝`minimap::dispatch`（宿主 [`HOST_VA`] 门链下游＝F2 已
//! 落）与 `game_input::pickup`（slot14 消费侧锚——跨域零触碰）。
//!
//! - **真体边界（K16）**＝[`TRUE_BODY`]（1191 条，ret 0x14 收口 0x6f36683a）
//!   ＋数据尾 [`DATA_TAIL_PSEUDO`] 条伪指令（whole [`WHOLE_INSTR_COUNT`] 含
//!   尾）＝4 项跳表 [`JUMP_TABLE_VA`]＋254B {0,1,3} 查表
//!   [`LOOKUP_TABLE_RANGE`]；e0335 L175「展开式求和环」＝0x03 数据数组被
//!   线性解码为 `add eax,[ebx]` 链的伪指令读法＝勘误候选 K16（真体止于
//!   0x6f36683a；归属窗裁决）。
//! - **四路派发**＝读站 [`LOOKUP_READ_SITE`]（`movzx eax,byte [eax+
//!   0x6f366850]`）→派发站 [`FOUR_WAY_SITE`]（`jmp [eax*4+0x6f366840]`）；
//!   臂 0/1/2 入口可解码＝首调 [`ARM_ENTRY_CALL`]；臂 3＝表选择
//!   [`ARM3_TABLES`]（0x6fbe64dc/64bc/649c）。
//! - **头段**＝CGameState 全局 [`CGS_GLOBAL_VA`]（站 [`HEAD_CGS_SITE`]）→
//!   本机槽记录访问器 [`LOCAL_SLOT_ACCESSOR_VA`]→选集容器
//!   [`SELECTION_CONTAINER_VA`]＋惰初始化位族 [`LAZY_FLAG_REG_VA`]（位
//!   1/2/4→TSHashTable×3＝ctor [`LAZY_CTOR_A_VA`] 0x20×0x20 族；位
//!   0x40/0x80/0x100/0x200→四表＝ctor [`LAZY_CTOR_B_VA`] 族）＋三色
//!   [`COLOR_TRIPLE_VA`]。
//! - **几何段**＝sqrt [`GEOM_SQRT_VA`]/地面平面 [`GEOM_PLANE1_VA`]/[`GEOM_PLANE2_VA`]
//!   ／钳常量 [`CLAMP_MARGIN_VA`]。
//! - **网格查询族**＝[`GRID_QUERY_FAMILY`]（体/条数全表）＋计数门
//!   [`COUNT_GATE_GLOBALS`]（cmp eax,1 重置族＝e0335 五站在档复验）＋vt
//!   tag getter `call edx`（slot7＝[vt+0x1c] 对合形）＋类型门
//!   [`TYPE_GATE_VA`]＋5 间接站 [`INDIRECT_SITES`]。
//! - **结果装配**＝站 [`RESULT_A_SITE`]（xor/setne/inc→1/2）＋站
//!   [`RESULT_B_SITE`]（cmp/cmovne 2）→值域 {1,2,3}＋entry 写 `[esi+8]`
//!   ＋ret 0x14。
//! - **I2（HUD-EV9 ②）**＝cls1 谓词全形闭合（[`CLS1_PREDICATE_RANGE`]：
//!   `result==0` 成功路／仅 `selector==6 ∧ result==0xdd` 落穿 cls0 重试
//!   ／余 cls3 缺省——[`cls1_failure_route`] 修面总函数）＋四查询壳内层
//!   四目标（[`QUERY_SHELLS`]：同构遍历壳 `[+0x1f4]` 链→`[node+8]` 内
//!   层）＋K18② 裁决登记面（[`K18_ADJUDICATION_NOTE`]，零行为改动）。
//! - **调用方**＝唯一 [`HOST_VA`]（站 [`HOST_CALL_SITE`]；非自递归＝线性
//!   解码越界假象勘正）。

// ─────────────────────────
// 真体边界与数据尾（K16）
// ─────────────────────────

/// 深体入口。
pub const DEEP_BODY_VA: u32 = 0x6f36_55d0;
/// 真体区间（起含止不含；ret 0x14 收口站 [`RET_SITE`]）。
pub const TRUE_BODY: (u32, u32) = (0x6f36_55d0, 0x6f36_683a);
/// 真体指令数／ret 0x14 站。
pub const TRUE_BODY_INSTR: usize = 1191;
pub const RET_SITE: u32 = 0x6f36_683a;
/// 数据尾伪指令条数／whole 条数（含尾）。
pub const DATA_TAIL_PSEUDO: usize = 212;
pub const WHOLE_INSTR: usize = 1403;
/// 4 项跳表（全在真体内）。
pub const JUMP_TABLE_VA: u32 = 0x6f36_6840;
pub const JUMP_TABLE: [u32; 4] = [0x6f36_6494, 0x6f36_6440, 0x6f36_64e5, 0x6f36_656e];
/// 有效查表区间（起含止不含；H3＝HUD-EV8 ③ extent 修＝255B
/// 0x6f366850..0x6f36694E 含末字节——EV7「254B..0x6f36694d」读法修＝K18
/// 承载，EV7 原文归归属窗）。
pub const LOOKUP_TABLE_RANGE: (u32, u32) = (0x6f36_6850, 0x6f36_694f);
/// 末字节（0x02@0x6f36694E＝cls2 入口值，selector 0x100 依赖）。
pub const TABLE_LAST_BYTE: u8 = 0x02;
pub const TABLE_LAST_BYTE_ADDR: u32 = 0x6f36_694e;
/// 值域直方图（255B 全表机械：{3:251, 1:2, 0:1, 2:1}——非 3 值恰四枚＝
/// 钉位四枚 idx0/idx2/idx4/idx254）。
pub const LOOKUP_HISTOGRAM: [(u8, usize); 4] = [(3, 251), (1, 2), (0, 1), (2, 1)];
/// 查表首六字节／缺省带（0x03）。
pub const LOOKUP_FIRST_SIX: [u8; 6] = [0x00, 0x03, 0x01, 0x03, 0x01, 0x03];
pub const LOOKUP_DEFAULT: u8 = 0x03;
/// 查表读站→四路派发站。
pub const LOOKUP_READ_SITE: u32 = 0x6f36_6435;
pub const FOUR_WAY_SITE: u32 = 0x6f36_6439;
/// 臂 0/1/2 入口首调（三臂同）／臂 3 表选择三元。
pub const ARM_ENTRY_CALL: u32 = 0x6f35_9d40;
pub const ARM3_TABLES: [u32; 3] = [0x6fbe_64dc, 0x6fbe_64bc, 0x6fbe_649c];

// ─────────────────────────
// 头段（本机槽/选集容器/惰初始化位族/三色）
// ─────────────────────────

/// CGameState 全局与头段站序。
pub const CGS_GLOBAL_VA: u32 = 0x6fbe_4238;
pub const HEAD_CGS_SITE: u32 = 0x6f36_5605;
/// 本机槽记录访问器。
pub const LOCAL_SLOT_ACCESSOR_VA: u32 = 0x6f1c_3330;
/// 选集容器读取（8 条）。
pub const SELECTION_CONTAINER_VA: u32 = 0x6f27_25e0;
/// 惰初始化旗寄存器。
pub const LAZY_FLAG_REG_VA: u32 = 0x6fbe_644c;
/// A 族表 ctor（0x20×0x20；vt [`LAZY_VT_A`]；init [`LAZY_INIT_A_VA`]）。
pub const LAZY_CTOR_A_VA: u32 = 0x6f35_e510;
pub const LAZY_VT_A: u32 = 0x6f98_de38;
pub const LAZY_INIT_A_VA: u32 = 0x6f0c_aea0;
/// B 族表 ctor/vt/init。
pub const LAZY_CTOR_B_VA: u32 = 0x6f35_e570;
pub const LAZY_VT_B: u32 = 0x6f98_de50;
pub const LAZY_INIT_B_VA: u32 = 0x6f36_4ef0;

/// 惰初始化表七件（位→表基/ctor/vt/init/atexit；摘要 §7 全表）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LazyTable {
    /// 旗位。
    pub bit: u32,
    /// TSHashTable 全局。
    pub table: u32,
    /// ctor。
    pub ctor: u32,
    /// vt。
    pub vt: u32,
    /// init 体。
    pub init: u32,
    /// atexit 站。
    pub atexit: u32,
}

/// A 族三表（位 1/2/4；ctor A 族）。
pub const LAZY_TABLES_A: [LazyTable; 3] = [
    LazyTable {
        bit: 1,
        table: 0x6fbe_642c,
        ctor: LAZY_CTOR_A_VA,
        vt: LAZY_VT_A,
        init: LAZY_INIT_A_VA,
        atexit: 0x6f94_7c00,
    },
    LazyTable {
        bit: 2,
        table: 0x6fbe_6450,
        ctor: LAZY_CTOR_A_VA,
        vt: LAZY_VT_A,
        init: LAZY_INIT_A_VA,
        atexit: 0x6f94_7c30,
    },
    LazyTable {
        bit: 4,
        table: 0x6fbe_6470,
        ctor: LAZY_CTOR_A_VA,
        vt: LAZY_VT_A,
        init: LAZY_INIT_A_VA,
        atexit: 0x6f94_7c70,
    },
];

/// B 族四表（位 0x40/0x80/0x100/0x200；ctor B 族）。
pub const LAZY_TABLES_B: [LazyTable; 4] = [
    LazyTable {
        bit: 0x40,
        table: 0x6fbe_649c,
        ctor: LAZY_CTOR_B_VA,
        vt: LAZY_VT_B,
        init: LAZY_INIT_B_VA,
        atexit: 0x6f94_7c50,
    },
    LazyTable {
        bit: 0x80,
        table: 0x6fbe_64bc,
        ctor: LAZY_CTOR_B_VA,
        vt: LAZY_VT_B,
        init: LAZY_INIT_B_VA,
        atexit: 0x6f94_7bd0,
    },
    LazyTable {
        bit: 0x100,
        table: 0x6fbe_64dc,
        ctor: LAZY_CTOR_B_VA,
        vt: LAZY_VT_B,
        init: LAZY_INIT_B_VA,
        atexit: 0x6f94_7bb0,
    },
    LazyTable {
        bit: 0x200,
        table: 0x6fbe_64fc,
        ctor: LAZY_CTOR_B_VA,
        vt: LAZY_VT_B,
        init: LAZY_INIT_B_VA,
        atexit: 0x6f94_7b90,
    },
];

/// 七表全集（A 族＋B 族，位升序不保——按登记序）。
pub const LAZY_TABLES_ALL: [LazyTable; 7] = [
    LAZY_TABLES_A[0],
    LAZY_TABLES_A[1],
    LAZY_TABLES_A[2],
    LAZY_TABLES_B[0],
    LAZY_TABLES_B[1],
    LAZY_TABLES_B[2],
    LAZY_TABLES_B[3],
];

/// 三色全局（0x6fbe6490/94/98）。
pub const COLOR_TRIPLE_VA: [(u32, u32); 3] = [
    (0x6fbe_6490, 0xffff_0000),
    (0x6fbe_6494, 0xff00_ffff),
    (0x6fbe_6498, 0xff00_0040),
];

/// 惰初始化站序（[`HEAD_TEST_SITES`]＝test cl,1/2/4 站）：位清 ⇒ 建表
/// （ctor→init）＋置位；位已置 ⇒ 跳过。产品面＝返回新建表清单。
pub fn lazy_init_plan(flags: u32) -> Vec<&'static LazyTable> {
    LAZY_TABLES_ALL
        .iter()
        .filter(|t| flags & t.bit == 0)
        .collect()
}

/// 单表确保（`flags` 可变承载旗寄存器产品面；返是否新建）。
pub fn ensure_table(flags: &mut u32, t: &LazyTable) -> bool {
    if *flags & t.bit != 0 {
        return false;
    }
    *flags |= t.bit;
    true
}

// ─────────────────────────
// 几何段与网格查询族
// ─────────────────────────

/// 几何段三原语＋钳常量。
pub const GEOM_SQRT_VA: u32 = 0x6f77_1f7a;
pub const GEOM_PLANE1_VA: u32 = 0x6f76_d940;
pub const GEOM_PLANE2_VA: u32 = 0x6f76_fab0;
pub const CLAMP_MARGIN_VA: u32 = 0x6f98_e00c;
/// 几何段站序（sqrt/平面1/平面2/钳）。
pub const GEOM_SITES: [(u32, u32); 4] = [
    (0x6f36_58df, GEOM_SQRT_VA),
    (0x6f36_5949, GEOM_PLANE1_VA),
    (0x6f36_5a97, GEOM_PLANE2_VA),
    (0x6f36_5a14, CLAMP_MARGIN_VA),
];

/// 网格查询族（体→体内调用条数；迭代器核销含）。
pub const GRID_QUERY_FAMILY: [(u32, usize, &str); 6] = [
    (0x6f0c_acd0, 6, "旗组查询核"),
    (0x6f0c_ac40, 5, "旗组查询前置"),
    (0x6f0c_aea0, 6, "表 init（A 族同体）"),
    (0x6f36_a930, 3, "查询支"),
    (0x6f36_a9a0, 4, "查询支"),
    (0x6f36_2680, 6, "迭代器（87 条）"),
];
/// 计数门全局三（cmp eax,1 重置族）。
pub const COUNT_GATE_GLOBALS: [u32; 3] = [0x6fbe_6448, 0x6fbe_646c, 0x6fbe_648c];
/// vt tag getter 站（call edx＝[entry vt slot7]）／类型校验门。
pub const TAG_GETTER_SITE: u32 = 0x6f36_619d;
pub const TYPE_GATE_VA: u32 = 0x6f02_fbf0;
pub const TYPE_GATE_SITE: u32 = 0x6f36_61a3;
/// 5 间接站（call dword ptr [eax] 等）。
pub const INDIRECT_SITES: [u32; 5] = [
    0x6f36_6204,
    0x6f36_6317,
    0x6f36_6335,
    0x6f36_640d,
    0x6f36_65ba,
];
/// 真体 E8 目标数／间接站数。
pub const TRUE_BODY_E8_COUNT: usize = 34;
pub const TRUE_BODY_INDIRECT_COUNT: usize = 5;

// ─────────────────────────
// 四路派发与结果装配
// ─────────────────────────

/// 四路派发模型：查表值 ∈ {0,1,3}（0x03 缺省带）→跳表臂入口。
///
/// `kind`＝查表读数（[`LOOKUP_READ_SITE`] 产物）；越界（≥4）⇒ `None`
/// （引擎无此支）。臂 2（查表值不产＝值域缺 2）入口在档维持。
pub fn dispatch_arm(kind: u8) -> Option<u32> {
    JUMP_TABLE.get(kind as usize).copied()
}

/// 查表读模型：`idx`＝源变址（读站 `movzx eax,byte [eax+0x6f366850]`）；
/// `table`＝宿主供给的 254B 表内容（显式输入——摘要只钉首六字节与值域
/// {0,1,3}＋0x03 缺省带；全表逐字节＝沿留）。界外 ⇒ `None`（引擎界内
/// 读取，产品不越界产值）。
pub fn lookup_value(idx: usize, table: &[u8]) -> Option<u8> {
    table.get(idx).copied()
}

/// 结果域 {1,2,3}。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeepResult {
    One,
    Two,
    Three,
}

impl DeepResult {
    /// 引擎返值。
    pub fn value(self) -> u32 {
        match self {
            DeepResult::One => 1,
            DeepResult::Two => 2,
            DeepResult::Three => 3,
        }
    }
}

/// 结果装配站序（站级；分支条件＝显式输入——逐式语义沿留）：
/// 站 A（0x6f3667f7 xor/setne/inc）＝`sel_nonzero ? 2 : 1`；站 B
/// （0x6f36680a cmp/cmovne 2）＝`cond_ne ? 2 : prev`；值 3＝`lea
/// [ecx+1]` 臂（0x6f366801）。
pub const RESULT_A_SITE: u32 = 0x6f36_67f7;
pub const RESULT_B_SITE: u32 = 0x6f36_680a;
pub const RESULT_LEA_SITE: u32 = 0x6f36_6801;
/// entry 写槽 `[esi+8]` 站／收口 ret 0x14 站。
pub const RESULT_ENTRY_SITE: u32 = 0x6f36_681f;
pub const RESULT_ENTRY_OFF: usize = 0x8;

/// 站 A 转录（`sel_nonzero`＝setne 条件，显式输入）。
pub fn result_a(sel_nonzero: bool) -> u32 {
    if sel_nonzero {
        2
    } else {
        1
    }
}

/// 站 B 转录（`cond_ne`＝cmovne 条件，显式输入）。
pub fn result_b(prev: u32, cond_ne: bool) -> u32 {
    if cond_ne {
        2
    } else {
        prev
    }
}

/// 值 3 臂（lea [ecx+1]）。
pub fn result_three(base: u32) -> u32 {
    base + 1
}

// ─────────────────────────
// 调用方
// ─────────────────────────

/// 宿主（75 条门链＝`minimap::dispatch::HOST_VA` 同体跨域锚）。
pub const HOST_VA: u32 = crate::game_hud::minimap::dispatch::HOST_VA;
/// 宿主内深体调用站（唯一调用方；非自递归勘正）。
pub const HOST_CALL_SITE: u32 = 0x6f36_6a3d;
/// 头段 test 站三（位 1/2/4）。
pub const HEAD_TEST_SITES: [u32; 3] = [0x6f36_563c, 0x6f36_56b8, 0x6f36_5734];
/// 位 0 旗门站（cmp [esp+0x70]）。
pub const FLAG0_GATE_SITE: u32 = 0x6f36_5b2a;

// ─────────────────────────
// H3 selector−2 界与四臂全表（HUD-EV8 ③定谳；e0333i 摘要 §4 站钉）
// ─────────────────────────

/// selector 装载站（〔esp+0x4c〕＝param_3[7]&0x3ff＝cursor_info[7]）与
/// 掩码。
pub const SELECTOR_LOAD_SITE: u32 = 0x6f36_641a;
pub const SELECTOR_MASK: u32 = 0x3ff;
/// index＝selector−2 站（add eax,-2）／界站（cmp eax,0xfe；ja 越界）／
/// 越界落站（cls3 缺省）。
pub const SELECTOR_SUB_SITE: u32 = 0x6f36_641e;
pub const SELECTOR_BOUND_SITE: u32 = 0x6f36_6427;
pub const SELECTOR_BOUND_MAX: u32 = 0xfe;
pub const OUT_OF_RANGE_FALL_SITE: u32 = 0x6f36_642c;
/// 查表读站（movzx eax,byte [eax+0x6f366850]）→四路派发站。
pub const H3_LOOKUP_READ_SITE: u32 = 0x6f36_6432;
pub const H3_FOUR_WAY_SITE: u32 = 0x6f36_6439;

/// selector→查表值全表（H3 四臂全表；`selector`＝param_3[7]&0x3ff 读数）：
/// 2→0（cls0）、4/6→1（cls1）、0x100→2（cls2）、余（含 <2 与 >0x100
/// 越界）→3 缺省带（cls3）。机械闭合依据＝值域直方图 [`LOOKUP_HISTOGRAM`]
/// 非 3 值恰四枚与钉位四枚一一对应；index＝selector−2、界 ja 0xfe
/// （有效 selector ∈ [2,0x100]）。
pub fn arm_value_for_selector(selector: u32) -> u8 {
    match selector {
        2 => 0,
        4 | 6 => 1,
        0x100 => 2,
        _ => LOOKUP_DEFAULT,
    }
}

/// 四臂查询体与语义（臂级；逐式深体＝EV8 沿留）。
/// cls0＝FUN_6f2760d0 点查（双栈浮点 movss 预备形）；
/// cls1＝FUN_6f2762b0 域查＋失败路；
/// cls2＝FUN_6f276210＋FUN_6f276170 两段（门 result∉{0,0x57}）；
/// cls3＝mov ecx,0x6fbe64dc 无查询直释放。
pub const ARM_CLS0_QUERY_VA: u32 = 0x6f27_60d0;
pub const ARM_CLS0_HEAD_SITE: u32 = 0x6f36_6494;
pub const ARM_CLS0_QUERY_SITE: u32 = 0x6f36_64d0;
pub const ARM_CLS1_QUERY_VA: u32 = 0x6f27_62b0;
pub const ARM_CLS1_QUERY_SITE: u32 = 0x6f36_6455;
pub const ARM_CLS1_FAIL_SEL_SITE: u32 = 0x6f36_6476;
pub const ARM_CLS1_RETRY_CMP_SITE: u32 = 0x6f36_6481;
pub const ARM_CLS1_RETRY_FLAG_SITE: u32 = 0x6f36_648c;
pub const ARM_CLS2_HEAD_SITE: u32 = 0x6f36_64e5;
pub const ARM_CLS2_QUERY1_VA: u32 = 0x6f27_6210;
pub const ARM_CLS2_QUERY1_SITE: u32 = 0x6f36_64fd;
pub const ARM_CLS2_GATE_SITE: u32 = 0x6f36_6513;
pub const ARM_CLS2_GATE_RESULTS: [u32; 2] = [0, 0x57];
pub const ARM_CLS2_QUERY2_VA: u32 = 0x6f27_6170;
pub const ARM_CLS2_QUERY2_SITE: u32 = 0x6f36_6551;
pub const ARM_CLS3_RELEASE_TABLE: u32 = 0x6fbe_64dc;
pub const ARM_CLS3_SITE: u32 = 0x6f36_656e;
/// cls0 尾计数 −1 站（重试路落穿计）。
pub const ARM_CLS0_TAIL_DEC_SITE: u32 = 0x6f36_64d7;
/// 0xdd 重试旗值。
pub const RETRY_RESULT: u32 = 0xdd;

/// 臂头/尾计数包裹（〔CGameUI+0x288〕+1/−1；+1 体 FUN_6f34f3a0 取用）。
pub const ARM_COUNT_INC_VA: u32 = 0x6f35_9d40;
pub const ARM_COUNT_DEC_VA: u32 = 0x6f35_8930;
pub const ARM_COUNT_GETTER_VA: u32 = 0x6f34_f3a0;
pub const ARM_COUNT_INC_BODY_SITE: u32 = 0x6f35_9d44;
pub const ARM_COUNT_INC_SITE: u32 = 0x6f35_9d4d;
pub const CGAMEUI_COUNT_OFF: usize = 0x288;

/// cls1 臂谓词全形（I2＝HUD-EV9 ②闭合；谓词区间
/// [`CLS1_PREDICATE_RANGE`]＝`0x6f366463..0x6f366494`）：
/// `result==0` → 成功路（站 [`CLS1_SUCCESS_SITE`]）；否则 `selector==4`
/// （站 [`ARM_CLS1_FAIL_SEL_SITE`]）或 `result!=0xdd`（站
/// [`ARM_CLS1_RETRY_CMP_SITE`]）→ `cls3` 缺省（站 [`ARM_CLS3_SITE`]）；
/// **仅 `selector==6 ∧ result==0xdd`** → `[esp+0x38]=1`（站
/// [`ARM_CLS1_RETRY_FLAG_SITE`]）落穿 `cls0` 重试。站序＝selector==4
/// 判先于 result!=0xdd 判。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cls1Route {
    /// `result==0`：成功路（站 0x6f366575）。
    Success,
    /// 仅 `selector==6 ∧ result==0xdd`：置旗〔esp+0x38〕=1 落穿 cls0 重试
    /// （站 0x6f36648c）。
    RetryAsCls0,
    /// `selector==4`（任意非零 result）∨ `result!=0xdd`：cls3 缺省（无
    /// 查询直释放，站 0x6f36656e）。
    FallDefault,
}

/// cls1 臂谓词全形区间（起含止不含；W9 期「两分支条件显式输入」沿留就此
/// 闭合）。
pub const CLS1_PREDICATE_RANGE: (u32, u32) = (0x6f36_6463, 0x6f36_6494);
/// 成功路站（`result==0` 支；＝既有 [`SUCCESS_FLAG_SITE`] 同站——成功路
/// 首站 `cmp [esp+0x38],0` 队列选择）。
pub const CLS1_SUCCESS_SITE: u32 = SUCCESS_FLAG_SITE;
/// 结果装配尾段复验区间（`setne`/`cmovne`/`[esi+8]`；EV9 闭环）。
pub const CLS1_RESULT_ASSEMBLY_RANGE: (u32, u32) = (0x6f36_67f7, 0x6f36_683a);

/// cls1 臂谓词全形（总函数——每个 `(selector, result)` 都有确定路由；
/// 判序照站序：`result==0` → selector==4 → `result==0xdd` → 缺省）。
pub fn cls1_failure_route(selector: u32, result: u32) -> Cls1Route {
    if result == 0 {
        Cls1Route::Success
    } else if selector == 4 {
        // 站 0x6f366476：selector==4 ⇒ cls3 缺省（先于 0xdd 判——仅
        // selector==6 重试）。
        Cls1Route::FallDefault
    } else if result == RETRY_RESULT {
        // 站 0x6f366481/0x6f36648c：仅 selector==6 ∧ result==0xdd 落穿。
        Cls1Route::RetryAsCls0
    } else {
        // 站 0x6f366481：result!=0xdd ⇒ cls3 缺省。
        Cls1Route::FallDefault
    }
}

// ─────────────────────────
// I2 四查询壳内层四目标（HUD-EV9 ②；e0333j 摘要 §7 站钉）
// ─────────────────────────

/// 四查询壳（同构选集遍历壳）：`[shell+0x1f4]` 链表遍历逐项 `[node+8]`
/// 调内层；头尾计数 [`ARM_COUNT_INC_VA`]/[`ARM_COUNT_DEC_VA`] 包裹；未
/// 命中缺省返 `0xdd`（＝[`RETRY_RESULT`] 同值——cls1 失败谓词的重试源）。
pub const QUERY_SHELL_LIST_OFF: usize = 0x1f4;
pub const QUERY_SHELL_NODE_OFF: usize = 0x8;
pub const QUERY_SHELL_DEFAULT_RESULT: u32 = 0xdd;

/// 四壳与内层目标对位表（`(shell, inner)`；摘要 S7.1–S7.4 序）。
pub const QUERY_SHELLS: [(u32, u32); 4] = [
    (0x6f27_60d0, 0x6f68_0620),
    (0x6f27_62b0, 0x6f68_0830),
    (0x6f27_6210, 0x6f68_0780),
    (0x6f27_6170, 0x6f68_06d0),
];

/// K18② 裁决登记面（EV9 ③在档裁决成立＝零行为改动注记；产品承载＝
/// [`LOOKUP_TABLE_RANGE`] 255B extent＋[`TABLE_LAST_BYTE`]，W9 已落）。
pub const K18_ADJUDICATION_NOTE: &str = "K18 两项均成立（EV9 裁决）：0x6fb66230 非全零表（产品面 frame_chain::FINDER1_DEFAULT_TABLE_NONZERO）；查表有效 255B 0x6f366850..0x6f36694E 末字节 0x02@0x6f36694E（产品面 LOOKUP_TABLE_RANGE）；EV7 原文归归属窗";

// ─────────────────────────
// EV10 §F 255B 无字符串复核（C-EV10-6 零行为登记；e0333k 摘要 §7）
// ─────────────────────────

/// 255B 无字符串复核维持注记（EV10 §F＝静态 S7；机制名「选择子→查询臂
/// 映射表」维持，零行为改动）。
pub const EV10_STRING_FREE_NOTE: &str = "EV10 255B 无字符串复核成立（S7.1–S7.6）：查表直方图 {0:1,1:2,2:1,3:251}＋末字节 0x02@0x6f36694e→CC→下函数序言 55 8b ec@0x6f366950；全镜像 dword 引用各恰 1（读站 0x6f366435/0x6f36643c）且 .reloc HIGHLOW 槽亦仅此两址；宿主真体 1191 条 155 绝对地址中数据区 29 个（.rdata 浮点/虚表 6＋cookie 1＋.data 未初始化 22）零 ≥4 连续可打印串＝表与宿主均无字符串证据——机制名「选择子→查询臂映射表」维持";
/// 表（0x6f366850）与跳表（0x6f366840）全镜像 dword 引用站各恰 1（S7.2；
/// ＝[`LOOKUP_READ_SITE`]/[`H3_FOUR_WAY_SITE`] 域）。
pub const EV10_TABLE_REF_SITE: u32 = 0x6f36_6435;
pub const EV10_JUMP_TABLE_REF_SITE: u32 = 0x6f36_643c;
/// 下函数序言站（0x6f366950 `55 8b ec`；查表末字节 0x02→1 字节 CC→序言，
/// S7.1）。
pub const EV10_NEXT_PROLOGUE_SITE: u32 = 0x6f36_6950;
/// 宿主真体绝对地址中数据区引用数（29＝.rdata 浮点/虚表 6＋cookie 1＋
/// .data 未初始化 22；零可打印串＝S7.5）。
pub const EV10_HOST_DATA_REFS: usize = 29;
/// 跳表四项目标全落真体内（S7.4；＝[`JUMP_TABLE`] 同表）。

/// 成功路（result==0）：队列按重试旗〔esp+0x38〕选择→24B SpriteHitWar3
/// 栈块（sub esp,0x18）→FUN_6f363400 入队→环回 0x6f366160。
pub const SUCCESS_FLAG_SITE: u32 = 0x6f36_6575;
pub const SUCCESS_QUEUE_RETRY: u32 = 0x6fbe_64bc;
pub const SUCCESS_QUEUE_DEFAULT: u32 = 0x6fbe_649c;
pub const SUCCESS_ENQUEUE_VA: u32 = 0x6f36_3400;
pub const SUCCESS_ENQUEUE_SITE: u32 = 0x6f36_65a0;
pub const SUCCESS_LOOPBACK_SITE: u32 = 0x6f36_65cb;
pub const SPRITE_HIT_BLOCK_BYTES: usize = 0x18;

/// 成功路队列选择（`retry_flag`＝〔esp+0x38〕旗读数）。
pub fn success_queue(retry_flag: u32) -> u32 {
    if retry_flag != 0 {
        SUCCESS_QUEUE_RETRY
    } else {
        SUCCESS_QUEUE_DEFAULT
    }
}

/// 结果装配补站（H3）：站 B 系 cmovne 两站（mov edx,2／cmovne eax,edx）。
pub const RESULT_CMOV_MOV_SITE: u32 = 0x6f36_6812;
pub const RESULT_CMOVNE_SITE: u32 = 0x6f36_6817;
/// result==1 ⇒ entry 写站（mov [esi+8],ecx＝cursor_info[2]）。
pub const RESULT_ENTRY_STORE_SITE: u32 = 0x6f36_6823;
