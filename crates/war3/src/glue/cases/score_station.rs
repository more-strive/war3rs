//! SS 建站方＋装配宿主定谳面（E-0294 增补 FONT-EV2/FONT-EV3 消费，2026-12-10
//! FONT-W2/FONT-W3 写码窗）。
//!
//! ① 一句话定位：CScoreScreen 站记录（0x6cB 带）由建站方主体 `FUN_6f2c2790`
//!    从全局玩家槽逐站全字段填充；行/列文本帧由 `FUN_6f2e7b70` 装配、站文本
//!    帧由 `FUN_6f2e67f0` 惰性建帧并**尾无条件回写站记录 +0x14..+0x28**。
//!    装配宿主＝CScoreScreen ctor `FUN_6f2a8440`（1546B，唯一 E8 caller＝薄壳
//!    `FUN_6f2a39e0` 屏幕工厂站）：**九容器构造期全量 grow**——站带容器头
//!    `&this+0x19c`{cap,count,base=+0x1a4} 经 `FUN_6f2e54e0(0xc)`→
//!    `FUN_6f2dfd80`（Storm!405/401 回落）→元素 ctor `FUN_6f2a9390` 逐槽
//!    构造＋预编号环 12×0x6c=0x510；六宿主表（+0x1b0/+0x200/+0x20c/+0x230/
//!    +0x23c/+0x248）与 +0x198/+0x218/+0x224 构造期分配（FONT-EV3 定谳）。
//! ② 证据锚：E-0294 增补「2026-12-10 FONT-EV2」（`docs/evidence/e0294.md`
//!    增补节）＋摘要 `evidence/summaries/e0294-station-builder.txt`（断言
//!    243/243，双跑同 sha256 `94c3d26dced7855b…88c4b`）＋探针
//!    `evidence/parsers/probe_e0294_station_builder.py`（零桥 capstone）；
//!    E-0294 增补「2026-12-10 FONT-EV3」＋摘要
//!    `evidence/summaries/e0294-ss-ctor-alloc.txt`（断言 167/167，双跑同
//!    sha256 `c67b699890e7122f62b8ea4e41d9fe8935359fcfb9d32925655bc3029994d16b`）
//!    ＋探针 `evidence/parsers/probe_e0294_ss_ctor_alloc.py`（零桥 capstone）。
//!    查库命中即引（零重投）：E-0013 构建器全表／E-0020 构造包装表／E-0016
//!    ctor 伪码／E-0166 e166d raw／E-0060 扩容族 11/11／E-0064 vtables/
//!    overrides／E-0011 薄壳映射／E-0002 PDB。体族：FUN_6f2a8440（ctor
//!    1546B）／FUN_6f2a39e0（薄壳 125B）／FUN_6f2e54e0（站带 grow helper
//!    173B）／FUN_6f2dfd80（PlayerScoreData 重分配体）／FUN_6f2a9390（站记录
//!    元素 ctor 161B）／FUN_6f2c2790（建站方主体 1115B）／FUN_6f2e7b70（行/
//!    列文本帧装配体 777B）／FUN_6f2e67f0（站文本帧惰性建帧体 2016B）／
//!    FUN_6f2c1740（站取器——
//!    [`super::replay_saved_score::SS_STATION_ACCESSOR_FN`] 单源）。
//! ③ 机械转录说明：布局表/写穿站表/门矩阵/grow 站表/三元组表/普查站清单
//!    逐行摘自两份摘要钉值站址；资格门、六字段门控读、÷ 魔数与加权积、薄壳
//!    双路、元素 ctor 数组初始化序为体级行为模型（显式输入，不推运行期）。
//!    FONT-W2 窗机械对拍（`.local/font-w2/check_station_layout.py`，一次性
//!    不入仓，零 REA 零进程）：四列值数组写穿元素偏移逐站复核＋
//!    `mul [ebp-0x11c]`+`shr edx,3` 全指令流反汇编——判定为**无符号 ÷10**
//!    （x=120→12、240→24、1200→120；证据标签「÷12」列勘正候选，见
//!    [`SS_TAB2_DIV_MAGIC_BITS`]）。
//! ④ 显式未决/UNPROVEN 边界：分配方已定谳（真基址写站＝`FUN_6f2dfd80`
//!    `[ebx+8]` disp8 形 @0x6f2dfe48——`[reg+0x1a4]` disp32 普查按构造漏检
//!    ＝FONT-EV2 负结论机理，见 [`SS_DISP8_MISS_MECHANISM_JOIN`]）。沿留：
//!    ① +0x184 初值 1（ctor）与 `FUN_6f2e7b70` 站数写站（运行期）双写方
//!    语义；② CModelCinematic∈CScoreScreen（E-0064②）构造时机（ctor 零
//!    member ctor 调用——惰建/槽55/Enter 期归后续窗）；③ E-0060 未决④
//!    12/5/4 容量业务归因；④ +0x23c[i]/+0x248[i] entry count→3 的业务
//!    语义；⑤ 薄壳 `FUN_6f2a39e0` 的 caller＝描述符表构建器指针间接
//!    （E-0013 屏幕工厂链引用不重开）；⑥ 站记录 +0x5c 元素 [0] 写方不在
//!    建站方本体（元素 ctor 只 memset 清零）。勘误候选（归归属窗，档内
//!    不改）：E-0064 vtables 摘要「次表 RTTI=.?AVCModelCinematic@@」＝探针
//!    表尾误取邻接下表 COL（见 [`SS_E0064_SECONDARY_COL_MISREAD`]）；
//!    FONT-EV2 扫描带 [0x6f2b0000,…) 不含 ctor 带＋「SS 带零命中」表述
//!    （带内他类站实际 6 站）。另：FUN_6f24xxxx 采集器族业务语义归对局线
//!    （只登记地址）；站记录 +0x30 名串容量未逐体；used 域初值不在元素
//!    ctor 摘要钉值面（沿留）。

use super::replay_saved_score::{
    FN_SS_COLUMN_SORT, FN_SS_SET_NUMBER, FN_SS_TAB_SWITCH, FN_SS_TOURNAMENT_COL_SRC,
    SS_NORMAL_CONFIG_KEY_VA, SS_PLAYER_ROW_LIMIT, SS_STATION_ACCESSOR_FN,
    SS_STATION_COLOR_GATE_OFF, SS_STATION_COL_VALUES_OFF, SS_STATION_DESC_ID_OFF,
    SS_STATION_FRAMES_OFF, SS_STATION_INDEX_OFF, SS_STATION_RECORD_STRIDE,
    SS_STATION_TAB1_VALUES_OFF, SS_STATION_TAB3_VALUES_OFF, SS_STATION_TABLE_OFF,
    SS_TAB_FILL_BODIES_ARE_CONSUMERS,
};
use crate::audio::chain::SCREEN_MUSIC_LOOKUP;
use crate::fdf::slot55::tables::SCORE_SCREEN_TABLE;
use crate::font::chain::SET_FONT_FN;
use crate::font::face_load::{HFACE_POOL_ALLOC_THUNK_FN, VERSIONED_NAME_RESOLVER_FN};
use crate::font::screen_root_chain::CTEXTFRAME_CREATE_FN;
use crate::font::statecolor::{SS_FONTCOLOR_TABLE_ADDR, SS_FONTCOLOR_ZERO_A};
use crate::worldstart::callee::F_6F051310;

// ─────────────────────────────────────────────────────────────────────────────
// 一、建站方定谳（E-0294 增补 FONT-EV2 面④；候选 A/B 沿留清单就此收口）
// ─────────────────────────────────────────────────────────────────────────────

/// 建站方主体（`FUN_6f2c2790`，体 `[0x6f2c2790,0x6f2c2beb)` 1115B，尾裸 ret
/// ＝this 独参）：DAT_6fbe4238 全局上下文 → Loop1 资格门预编号 →
/// [`SS_FRAME_ASSEMBLY_FN`] 行/列文本帧装配 → Loop2 逐合格玩家填站记录全字段
/// → 尾四子建器＋站文本帧＋名帧 → 循环后列排序＋tab 派发＋音效＋游戏类型串。
///
/// 取代 FONT-W 的 [`SS_STATION_BUILDER_CANDIDATES`] 沿留清单（候选 A/B 逐体
/// 闭合＝FONT-EV2 定谳；该常量已从 `replay_saved_score` 移除）。
pub const SS_STATION_BUILDER_FN: u32 = 0x6f2c_2790;

/// 建站方主体体长（1115B）。
pub const SS_STATION_BUILDER_BODY_SPAN: u32 = 1115;

/// 建站方唯一 E8 caller 站（0x6f2bf5da∈宿主 [`SS_STATION_BUILDER_HOST_FN`]）。
pub const SS_STATION_BUILDER_CALLER_SITE: u32 = 0x6f2b_f5da;

/// 建站方宿主＝CScoreScreen 槽55 体（`FUN_6f2bed30`，2439B）——与
/// `fdf::slot55::tables::SCORE_SCREEN_TABLE`（slot55_va 同址）跨表 const join
/// （E-0166 事实③ 同体）。**宿主单源在 fdf 域**，此处不重登记地址，仅以
/// [`SS_STATION_BUILDER_HOST_SLOT55_JOIN`] 承载等值断言。
pub const SS_STATION_BUILDER_HOST_SLOT55_JOIN: bool = SCORE_SCREEN_TABLE.slot55_va == 0x6f2b_ed30;

/// DAT_6fbe4238 全局上下文读站（@0x6f2c27a3；与 tab0 锦标赛旗宿主同址——
/// `replay_saved_score::SS_TOURNAMENT_FLAG_HOST_ADDR` 单源）。
pub const SS_BUILDER_GLOBAL_CTX_SITE: u32 = 0x6f2c_27a3;

/// 候选 B 撤销负结论（E-0294 增补 FONT-EV2 面①②）：`0x6f2b7160`＝
/// `test eax,eax`（85 c0 @0x6f2b715f）的第 2 字节（指令内部，非指令边界）——
/// FONT-EV 站普查 CC 锚界在此误切；真宿主 [`FN_GAMECREATE_WIDGET_BIND_FN`]
/// ＝**游戏创建屏控件按名绑定初始化体，与 CScoreScreen 站带无关**。
pub const SS_STATION_BUILDER_CANDIDATE_B_REVOKED: bool = true;

/// 真宿主（候选 B 地址 0x6f2b7160 所属体）：`FUN_6f2b7180`，体
/// `[0x6f2b7180,0x6f2b740c)` 652B，序言 `56 8b f1`（非 `55 8b ec` 形——CC 锚
/// 普查漏检根因），零 E8 caller 零 .text dword 引用＝虚表/函数指针可达。
pub const FN_GAMECREATE_WIDGET_BIND_FN: u32 = 0x6f2b_7180;

/// 真宿主体长（652B）。
pub const FN_GAMECREATE_WIDGET_BIND_SPAN: u32 = 652;

/// 真宿主按名查次数（FUN_6f09ef40 ×15：8 Label→[esi+0x168..0x180]＋
/// 7 CheckBox/Menu→[esi+0x184..0x19c]）。
pub const GAMECREATE_BIND_BY_NAME_QUERIES: usize = 15;

/// CC 填充带锚（`[0x6f2b717c,0x6f2b7180)`——候选 B 地址 0x6f2b7160 在填充带
/// 之前＝体中点，非函数尾）。
pub const GAMECREATE_CC_PAD_START: u32 = 0x6f2b_717c;

/// 方法论注（e0294.md 增补尾）：CC 锚回溯会被指令内部 0xCC 字节（如
/// `c7 45 cc` disp8）与打包无 CC 函数界误导——宿主归因用「最近 `55 8B EC`
/// 序言＋线性解码覆盖」规则。
pub const SS_HOST_ATTRIBUTION_RULE_PROLOGUE: [u8; 3] = [0x55, 0x8b, 0xec];

// ─────────────────────────────────────────────────────────────────────────────
// 二、Loop1 资格门预编号（面④）
// ─────────────────────────────────────────────────────────────────────────────

/// 全局玩家槽获取体（`FUN_6f1c3330`，ecx=DAT_6fbe4238；与 tab0 锦标赛列值源
/// 第一跳同体——`replay_saved_score::FN_SS_TOURNAMENT_COL_SRC` 单源 join）。
pub const FN_SS_GLOBAL_SLOT_GET: u32 = FN_SS_TOURNAMENT_COL_SRC;

/// 资格门三域站址（Loop1 @0x6f2c27cd/0x6f2c27d6/0x6f2c27df）。
pub const SS_QUAL_GATE_SITES: [u32; 3] = [0x6f2c_27cd, 0x6f2c_27d6, 0x6f2c_27df];

/// 资格门域偏移族（全局玩家槽记录）：`+0x31c` 资格旗／`+0x270`／`+0x268`
/// （==3 支）；Loop2 源域 `+0x260`／`+0x30`（字节）／`+0x264`／`+0x278`；
/// 色源谓词对象 `+0x40`。
pub const SS_SRC_SLOT_FIELD_QUERY_OFF: u32 = 0x31c;
pub const SS_SRC_SLOT_FIELD_270_OFF: u32 = 0x270;
pub const SS_SRC_SLOT_FIELD_268_OFF: u32 = 0x268;
pub const SS_SRC_SLOT_FIELD_260_OFF: u32 = 0x260;
pub const SS_SRC_SLOT_FIELD_30_BYTE_OFF: u32 = 0x30;
pub const SS_SRC_SLOT_FIELD_264_OFF: u32 = 0x264;
pub const SS_SRC_SLOT_FIELD_278_OFF: u32 = 0x278;
pub const SS_SRC_SLOT_FIELD_COLOR_OFF: u32 = 0x40;

/// 站数上界（`cmp edi,0xc` @0x6f2c27fa；与 E-0194 事实③
/// `SS_PLAYER_ROW_LIMIT`=12 同值）。
pub const SS_STATION_COUNT_CAP_JOIN: u32 = SS_PLAYER_ROW_LIMIT;

/// Loop1 站记录 +0 预编号写站（@0x6f2c27f0 `mov [eax]`）。
pub const SS_PRENUMBER_WRITE_SITE: u32 = 0x6f2c_27f0;

/// 行/列文本帧装配调用站（`FUN_6f2e7b70(this,count)` @0x6f2c2802——Loop1 与
/// Loop2 之间）。
pub const SS_FRAME_ASSEMBLY_CALL_SITE: u32 = 0x6f2c_2802;

/// Loop2 站取器站（@0x6f2c2863）＋站记录 +0 站序号重写站（@0x6f2c286c）。
pub const SS_LOOP2_ACCESSOR_SITE: u32 = 0x6f2c_2863;
pub const SS_LOOP2_INDEX_WRITE_SITE: u32 = 0x6f2c_286c;

/// Loop2 源域读站四枚（+4←[slot+0x260] @0x6f2c2874／byte[slot+0x30]
/// @0x6f2c2877→+8 @0x6f2c287b／+0xc←[slot+0x264] @0x6f2c2884／
/// +0x10←[slot+0x278] @0x6f2c288f）。
pub const SS_LOOP2_SRC_READ_SITES: [u32; 5] = [
    0x6f2c_2874, // +4 ← [slot+0x260]
    0x6f2c_2877, // byte [slot+0x30]
    0x6f2c_287b, // +8 ← 该字节
    0x6f2c_2884, // +0xc ← [slot+0x264]
    0x6f2c_288f, // +0x10 ← [slot+0x278]
];

/// 资格门（Loop1 逐槽）：`[slot+0x31c] != 0 ∧ ([slot+0x270] != 0 ∨
/// [slot+0x268] == 3)`——体序：先判 0x31c，再 0x270∨0x268==3。
///
/// 显式输入（三域值），不推运行期槽对象；域语义未定名（全局玩家槽记录布局
/// 归对局线）。
pub fn ss_station_slot_qualified(f31c: u32, f270: u32, f268: u32) -> bool {
    f31c != 0 && (f270 != 0 || f268 == 3)
}

// ─────────────────────────────────────────────────────────────────────────────
// 三、站记录全字段布局（0x6cB 带——未决③ 就此闭合）
// ─────────────────────────────────────────────────────────────────────────────

/// 站记录域条目（布局表行）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SsStationField {
    /// 站记录内偏移。
    pub off: u32,
    /// 域名（转录面；FUN_6f24xxxx 采集器业务名归对局线，此处保持地址级名）。
    pub name: &'static str,
    /// 域形态（字面转录）。
    pub kind: &'static str,
    /// 值源（摘要钉值站址/函数转录）。
    pub source: &'static str,
}

/// 站记录 0x6cB 全字段布局（E-0294 增补 FONT-EV2 面④ 逐域转录；取代 FONT-W
/// 「全字段布局未取」限制——消费面四域旧注记见
/// `replay_saved_score::SS_STATION_DESC_ID_OFF` 等勘正注）。
pub const SS_STATION_RECORD_LAYOUT: [SsStationField; 17] = [
    SsStationField {
        off: 0x0,
        name: "描述符 id／站序号",
        kind: "u32",
        source: "Loop1 预编号 @0x6f2c27f0＋Loop2 重写 @0x6f2c286c（同值双写）",
    },
    SsStationField {
        off: 0x4,
        name: "槽域 0x260",
        kind: "u32",
        source: "[slot+0x260] @0x6f2c2874",
    },
    SsStationField {
        off: 0x8,
        name: "槽域 0x30 字节",
        kind: "u8→u32",
        source: "movzx byte [slot+0x30] @0x6f2c2877→+8 @0x6f2c287b",
    },
    SsStationField {
        off: 0xc,
        name: "槽域 0x264",
        kind: "u32",
        source: "[slot+0x264] @0x6f2c2884",
    },
    SsStationField {
        off: 0x10,
        name: "序号（==-1 隐藏）",
        kind: "u32",
        source: "[slot+0x278] @0x6f2c288f；显隐消费语义 e0294② 站体",
    },
    SsStationField {
        off: 0x14,
        name: "六字段[0]",
        kind: "u32",
        source: "FUN_6f247c00 出参表 [0]（计数≠0 门）",
    },
    SsStationField {
        off: 0x18,
        name: "六字段[1]",
        kind: "u32",
        source: "出参表 [1]（计数≠0 门）",
    },
    SsStationField {
        off: 0x1c,
        name: "六字段[2]",
        kind: "u32",
        source: "出参表 [2]（计数>1 门）",
    },
    SsStationField {
        off: 0x20,
        name: "六字段[3]",
        kind: "u32",
        source: "出参表 [3]（计数>1 门）",
    },
    SsStationField {
        off: 0x24,
        name: "六字段[6]",
        kind: "u32",
        source: "出参表 [6]（计数>2 门）",
    },
    SsStationField {
        off: 0x28,
        name: "六字段[7]",
        kind: "u32",
        source: "出参表 [7]（计数>2 门）",
    },
    SsStationField {
        off: 0x2c,
        name: "色门",
        kind: "u32",
        source: "sete(FUN_6f039860(slot+0x40)==0) @0x6f2c28ae-b1",
    },
    SsStationField {
        off: 0x30,
        name: "名串",
        kind: "char[]",
        source: "FUN_6f24a890→FUN_6f051310 拷入 @0x6f2c2892-9b（容量未逐体沿留）",
    },
    SsStationField {
        off: 0x44,
        name: "Overview 数值列",
        kind: "int[4] 经已备指针",
        source: "三采集+求和列；容量 cap=4 ctor 预分配（FONT-EV3 面⑪）",
    },
    SsStationField {
        off: 0x50,
        name: "tab1 数值列",
        kind: "int[5] 经已备指针",
        source: "顺序五采集；容量 cap=5 ctor 预分配（FONT-EV3 面⑪）",
    },
    SsStationField {
        off: 0x5c,
        name: "tab2 列值指针",
        kind: "ptr→int[5]",
        source: "建站方只写 [1..5]，[0] 写方不在本体（沿留）；cap=5 ctor 预分配（FONT-EV3）",
    },
    SsStationField {
        off: 0x68,
        name: "tab3 数值列",
        kind: "int[6] 经已备指针",
        source: "六列含两和列＋float 截断；容量 cap=6 ctor 预分配（FONT-EV3 面⑪）",
    },
];

/// 站取器 caller 全谱宿主数（面⑥：29 站→22 宿主机械清单，见文末表）。
pub const SS_ACCESSOR_HOST_COUNT: usize = 22;
/// 站取器 E8 站总数（面⑥）。
pub const SS_ACCESSOR_SITE_COUNT: usize = 29;

// ─────────────────────────────────────────────────────────────────────────────
// 三·补：跨表单源 join（§2.6 单源原则——另一表已有正身时以 const join 叠
// 语义，不复制地址；测试闭包钉死）
// ─────────────────────────────────────────────────────────────────────────────

/// 站记录域偏移单源 join（FONT-W 消费面九枚——replay_saved_score 原登记
/// 不动，本表全谱布局承重）。
pub const SS_DOMAIN_JOIN_OFFSETS: bool = SS_STATION_TABLE_OFF == 0x1a4
    && SS_STATION_RECORD_STRIDE == 0x6c
    && SS_STATION_DESC_ID_OFF == 0x0
    && SS_STATION_INDEX_OFF == 0x10
    && SS_STATION_COLOR_GATE_OFF == 0x2c
    && SS_STATION_FRAMES_OFF == 0x5c
    && SS_STATION_COL_VALUES_OFF == 0x44
    && SS_STATION_TAB1_VALUES_OFF == 0x50
    && SS_STATION_TAB3_VALUES_OFF == 0x68;

/// SS 域四体单源 join（站取器/列排序/tab 派发/SetNumber——
/// replay_saved_score 原登记）。
pub const SS_DOMAIN_JOIN_FNS: bool = SS_STATION_ACCESSOR_FN == 0x6f2c_1740
    && FN_SS_COLUMN_SORT == 0x6f2e_cd30
    && FN_SS_TAB_SWITCH == 0x6f2e_7ed0
    && FN_SS_SET_NUMBER == 0x6f0a_a0e0;

/// 'ScoreScreenNormal' config 键 VA 单源 join。
pub const SS_NORMAL_CONFIG_KEY_VA_JOIN: bool = SS_NORMAL_CONFIG_KEY_VA == 0x6f98_5de4;

/// tab 填充体负结论单源 join（建站方不在三体——FONT-EV 面④-b）。
pub const SS_TAB_FILL_CONSUMER_JOIN: bool = SS_TAB_FILL_BODIES_ARE_CONSUMERS;

/// 容器分配核单源 join（`font::face_load::HFACE_POOL_ALLOC_THUNK_FN` 同体）。
pub const SS_CONTAINER_ALLOC_JOIN: bool = HFACE_POOL_ALLOC_THUNK_FN == 0x6f12_0628;

/// 版本化名解析体单源 join（`font::face_load::VERSIONED_NAME_RESOLVER_FN`
/// 同体）。
pub const SS_FONT_NAME_RESOLVE_JOIN: bool = VERSIONED_NAME_RESOLVER_FN == 0x6f32_4ad0;

// ─────────────────────────────────────────────────────────────────────────────
// 四、Loop2 四列值数组采集链与写穿站表（面④；**全经已备指针逐元素写**——
//     [station+0x44/0x50/0x5c/0x68] LOAD 后写穿；指针分配方沿留）
// ─────────────────────────────────────────────────────────────────────────────

/// Overview 数值列（+0x44 int[4]）采集体族（arr[3]=前三和——站内
/// `[ecx+8]+[ecx+4]+[ecx]` 加链 @0x6f2c28ec-ef）。FUN_6f248bb0 结果另缓存
/// [ebp-0x11c]（@0x6f2c28c0），÷ 魔数与加权积同源。
pub const SS_COL4_COLLECTORS: [u32; 3] = [0x6f24_d680, 0x6f24_8bb0, 0x6f24_c0d0];

/// tab1 数值列（+0x50 int[5]）顺序五采集体族。
pub const SS_TAB1_COLLECTORS: [u32; 5] = [
    0x6f24_d6a0,
    0x6f24_d690,
    0x6f24_d570,
    0x6f24_d560,
    0x6f24_8e80,
];

/// tab2 列值指针（+0x5c）元素 [1..3] 采集体族（[4]/[5] 为派生二写，见
/// [`SS_COL_ARRAY_WRITES`]）。
pub const SS_TAB2_COLLECTORS_1_3: [u32; 3] = [0x6f24_8ba0, 0x6f24_9340, 0x6f24_a520];

/// tab3 数值列（+0x68 int[6]）单元素源条目（和列/截断列标 kind）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SsTab3ColSource {
    /// 元素下标。
    pub elem: usize,
    /// 形态：「采集」单源／「和列」双源相加／「float 截断」经 FUN_6f7712e0。
    pub kind: &'static str,
    /// 源体族（按体序）。
    pub fns: &'static [u32],
}

/// tab3 列源全表（列 2↔索引 5 置换消费侧对合——
/// `replay_saved_score::ss_tab3_col_source_index` 单源）。
pub const SS_TAB3_COL_SOURCES: [SsTab3ColSource; 6] = [
    SsTab3ColSource {
        elem: 0,
        kind: "采集",
        fns: &[0x6f24_8760],
    },
    SsTab3ColSource {
        elem: 1,
        kind: "采集",
        fns: &[0x6f24_a440],
    },
    SsTab3ColSource {
        elem: 2,
        kind: "和列",
        fns: &[0x6f24_87a0, 0x6f24_a4a0],
    },
    SsTab3ColSource {
        elem: 3,
        kind: "float 截断",
        fns: &[0x6f24_d590, 0x6f77_12e0],
    },
    SsTab3ColSource {
        elem: 4,
        kind: "采集",
        fns: &[0x6f24_8740],
    },
    SsTab3ColSource {
        elem: 5,
        kind: "和列（列 2 显示源）",
        fns: &[0x6f24_87b0, 0x6f24_a4b0],
    },
];

/// 一行列值写穿站（写站 VA＋写穿元素偏移）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SsColArrayWrite {
    /// 站记录数组域（+0x44/+0x50/+0x5c/+0x68）。
    pub arr_off: u32,
    /// 元素下标（+0x5c 无 0 行——建站方只写 [1..5]）。
    pub elem: usize,
    /// 写穿元素字节偏移（指针基址＋elem*4）。
    pub elem_off: u32,
    /// 写站 VA（`mov [reg+elem_off],…`）。
    pub site: u32,
    /// 值源转录。
    pub src: &'static str,
}

/// 四列值数组写穿站全表（20 行＝4+5+5+6；行序=体序——+0x68 段 elem5 先于
/// elem3/4 落写，机械转录如实保序）。
pub const SS_COL_ARRAY_WRITES: [SsColArrayWrite; 20] = [
    SsColArrayWrite {
        arr_off: 0x44,
        elem: 0,
        elem_off: 0x00,
        site: 0x6f2c_28cb,
        src: "FUN_6f24d680",
    },
    SsColArrayWrite {
        arr_off: 0x44,
        elem: 1,
        elem_off: 0x04,
        site: 0x6f2c_28d6,
        src: "FUN_6f248bb0（[ebp-0x11c] 缓存）",
    },
    SsColArrayWrite {
        arr_off: 0x44,
        elem: 2,
        elem_off: 0x08,
        site: 0x6f2c_28e3,
        src: "FUN_6f24c0d0",
    },
    SsColArrayWrite {
        arr_off: 0x44,
        elem: 3,
        elem_off: 0x0c,
        site: 0x6f2c_28f1,
        src: "arr[0]+arr[1]+arr[2] 求和列",
    },
    SsColArrayWrite {
        arr_off: 0x50,
        elem: 0,
        elem_off: 0x00,
        site: 0x6f2c_28fe,
        src: "FUN_6f24d6a0",
    },
    SsColArrayWrite {
        arr_off: 0x50,
        elem: 1,
        elem_off: 0x04,
        site: 0x6f2c_290a,
        src: "FUN_6f24d690",
    },
    SsColArrayWrite {
        arr_off: 0x50,
        elem: 2,
        elem_off: 0x08,
        site: 0x6f2c_2917,
        src: "FUN_6f24d570",
    },
    SsColArrayWrite {
        arr_off: 0x50,
        elem: 3,
        elem_off: 0x0c,
        site: 0x6f2c_2924,
        src: "FUN_6f24d560",
    },
    SsColArrayWrite {
        arr_off: 0x50,
        elem: 4,
        elem_off: 0x10,
        site: 0x6f2c_2933,
        src: "FUN_6f248e80",
    },
    SsColArrayWrite {
        arr_off: 0x5c,
        elem: 1,
        elem_off: 0x04,
        site: 0x6f2c_29b3,
        src: "FUN_6f248ba0",
    },
    SsColArrayWrite {
        arr_off: 0x5c,
        elem: 2,
        elem_off: 0x08,
        site: 0x6f2c_29c0,
        src: "FUN_6f249340",
    },
    SsColArrayWrite {
        arr_off: 0x5c,
        elem: 3,
        elem_off: 0x0c,
        site: 0x6f2c_29cd,
        src: "FUN_6f24a520",
    },
    SsColArrayWrite {
        arr_off: 0x5c,
        elem: 4,
        elem_off: 0x10,
        site: 0x6f2c_29e1,
        src: "FUN_6f248bb0 结果×魔数高位 shr3（÷10 机械语义；÷12 标签勘正候选）",
    },
    SsColArrayWrite {
        arr_off: 0x5c,
        elem: 5,
        elem_off: 0x14,
        site: 0x6f2c_29f7,
        src: "(站+0x18+站+0x20+站+0x28)×FUN_6f248bb0 结果（imul）",
    },
    SsColArrayWrite {
        arr_off: 0x68,
        elem: 0,
        elem_off: 0x00,
        site: 0x6f2c_2a04,
        src: "FUN_6f248760",
    },
    SsColArrayWrite {
        arr_off: 0x68,
        elem: 1,
        elem_off: 0x04,
        site: 0x6f2c_2a16,
        src: "FUN_6f24a440",
    },
    SsColArrayWrite {
        arr_off: 0x68,
        elem: 2,
        elem_off: 0x08,
        site: 0x6f2c_2a36,
        src: "FUN_6f2487a0+FUN_6f24a4a0 和列",
    },
    SsColArrayWrite {
        arr_off: 0x68,
        elem: 5,
        elem_off: 0x14,
        site: 0x6f2c_2a5c,
        src: "FUN_6f2487b0+FUN_6f24a4b0 和列（列 2 显示源）",
    },
    SsColArrayWrite {
        arr_off: 0x68,
        elem: 3,
        elem_off: 0x0c,
        site: 0x6f2c_2a71,
        src: "FUN_6f24d590 float→FUN_6f7712e0 截断",
    },
    SsColArrayWrite {
        arr_off: 0x68,
        elem: 4,
        elem_off: 0x10,
        site: 0x6f2c_2a8a,
        src: "FUN_6f248740",
    },
];

/// +0x5c 首个 LOAD 站（`mov esi,[ebx+0x5c]` @0x6f2c29a6；后续 LOAD
/// 0x6f2c29b8/29c5/29db/29f4——五写各 LOAD 一次）。
pub const SS_TAB2_PTR_LOAD_SITE: u32 = 0x6f2c_29a6;

/// 六字段出参对象获取体（`FUN_6f247c00`；出参 `[edx+4]`=计数／`[edx+8]`=表）。
pub const FN_SS_TAGGED_STATS_SOURCE: u32 = 0x6f24_7c00;
/// 出参计数域偏移（`[edx+4]`）。
pub const SS_TAGGED_OUT_COUNT_OFF: u32 = 0x4;
/// 出参表域偏移（`[edx+8]`）。
pub const SS_TAGGED_OUT_TABLE_OFF: u32 = 0x8;

/// 六字段门控读源（带计数出参对象）。
///
/// 计数为无符号域（门比较 `test/jbe` 全无符号语义）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SsSlotTaggedStats {
    /// 出参 `[edx+4]` 计数。
    pub count: u32,
    /// 出参 `[edx+8]` 表（门读下标至 [7]）。
    pub table: [i32; 8],
}

/// 六字段门控读（面④ 体序转录）：`+0x14←[0]`／`+0x18←[1]`（计数≠0 门），
/// `+0x1c←[2]`／`+0x20←[3]`（计数>1 门），`+0x24←[6]`／`+0x28←[7]`
/// （计数>2 门）；门失败路 `xor eax,eax`→0。返回按域序
/// [+0x14,+0x18,+0x1c,+0x20,+0x24,+0x28]。
///
/// 门站（体级）：[0]/[1] `test esi,esi; je` @0x6f2c2942/2950；[2]/[3]
/// `cmp esi,1; jbe` @0x6f2c2961/2973；[6]/[7] `cmp esi,2; jbe`
/// @0x6f2c2985/2997（本窗机械对拍复核）。
pub fn ss_station_gated_six(s: &SsSlotTaggedStats) -> [i32; 6] {
    let c = s.count;
    let t = &s.table;
    let r = |idx: usize, gate: bool| if gate { t[idx] } else { 0 };
    [
        r(0, c != 0),
        r(1, c != 0),
        r(2, c > 1),
        r(3, c > 1),
        r(6, c > 2),
        r(7, c > 2),
    ]
}

/// ÷ 魔数位型（`mov eax,0xcccccccd` @0x6f2c29d0＝b8 cd cc cc cc）。
///
/// **勘正候选（本窗机械对拍）**：证据标签「÷12」（e0294.md 增补/摘要面④）；
/// 字节序 `mul dword ptr [ebp-0x11c]`（@0x6f2c29d5，无符号 mul，操作数=
/// FUN_6f248bb0 结果缓存）＋`shr edx,3`（@0x6f2c29de）＝**无符号 ÷10**
/// （x=120→12、240→24、1200→120；x=24 两读同值不判别；÷12 的 2^35 魔数应
/// 为 0xaaaaaaab）。建模按字节序为准；÷12 标签归 E-0294 归属窗复核（本窗
/// 零 evidence/ 触碰，不改档）。
pub const SS_TAB2_DIV_MAGIC_BITS: u32 = 0xcccc_cccd;

/// 高位右移位数（`shr edx,3`）。
pub const SS_TAB2_DIV_MAGIC_SHIFT: u32 = 3;

/// 魔数除法机器语义：`(0xcccccccd × x)` 高 32 位再右移 3（无符号 mul+shr
/// 位级转录）。
pub fn ss_station_div_magic(x: u32) -> u32 {
    let hi = (((SS_TAB2_DIV_MAGIC_BITS as u64) * (x as u64)) >> 32) as u32;
    hi >> SS_TAB2_DIV_MAGIC_SHIFT
}

/// 加权积（+0x5c[5]）：`(站+0x18 + 站+0x20 + 站+0x28) × FUN_6f248bb0 结果`——
/// 站内三域加链 @0x6f2c29e4-ea＋`imul ecx,[ebp-0x11c]` @0x6f2c29ed（有符号
/// imul；环绕语义 wrapping）。
pub fn ss_station_weighted_total(f18: i32, f20: i32, f28: i32, base: i32) -> i32 {
    f18.wrapping_add(f20).wrapping_add(f28).wrapping_mul(base)
}

// ─────────────────────────────────────────────────────────────────────────────
// 五、尾段：四子建器＋站文本帧七参＋名帧＋循环后派发（面④）
// ─────────────────────────────────────────────────────────────────────────────

/// 四子建器表（(体 VA, 值源域偏移)：FUN_6f2e4de0(this,idx,[+0x2c]) /
/// FUN_6f2e8ee0([+4]) / FUN_6f2e9d40([+0x10]) / FUN_6f2e5240([+0xc])）。
pub const SS_SUB_BUILDER_FNS: [(u32, u32); 4] = [
    (0x6f2e_4de0, 0x2c),
    (0x6f2e_8ee0, 0x4),
    (0x6f2e_9d40, 0x10),
    (0x6f2e_5240, 0xc),
];

/// 站文本帧七参压栈站（stdcall 右→左：第 7 参←+0x24 @0x6f2c2abd 起六站；
/// 第 1 栈参=站 idx 在前段压入——七栈参与 `ret 0x1c` 对合）。
pub const SS_TEXTFRAME_PUSH_SITES: [(u32, u32); 6] = [
    (0x6f2c_2abd, 0x24),
    (0x6f2c_2ac0, 0x28),
    (0x6f2c_2ac3, 0x1c),
    (0x6f2c_2ac6, 0x20),
    (0x6f2c_2acb, 0x14),
    (0x6f2c_2ace, 0x18),
];

/// 名帧子建器体（`FUN_6f2e7b20(this,名)` @0x6f2c2ae3——FUN_6f050d00 取名后）。
pub const SS_NAME_FRAME_BUILDER_FN: u32 = 0x6f2e_7b20;

/// 循环后列排序调用（`FUN_6f2ecd30(this,3,0)` @0x6f2c2b44——体单源
/// `replay_saved_score::FN_SS_COLUMN_SORT`）。
pub const SS_POST_COLUMN_SORT_CALL: (u32, u32, u32) = (0x6f2c_2b44, 3, 0);

/// 循环后 tab 派发调用（`FUN_6f2e7ed0(this,0)` @0x6f2c2b4d——体单源
/// `replay_saved_score::FN_SS_TAB_SWITCH`）。
pub const SS_POST_TAB_DISPATCH_CALL: (u32, u32) = (0x6f2c_2b4d, 0);

/// 音效调用（`FUN_6f33b540` @0x6f2c2b6b，索引表 `[ecx*4+0x6fb68fe8]`——体
/// 单源 `audio::chain::SCREEN_MUSIC_LOOKUP` join）。
pub const SS_POST_SOUND_SITE: u32 = 0x6f2c_2b6b;
/// 音效索引表基址（0x6fb68fe8）。
pub const SS_SOUND_INDEX_TABLE_ADDR: u32 = 0x6fb6_8fe8;
/// 音效体 join 等值断言（不重登记）。
pub const SS_POST_SOUND_FN_JOIN: bool = SCREEN_MUSIC_LOOKUP == 0x6f33_b540;

/// 游戏类型尾串三枚（(字面, 串 VA, push 站)——"Tournament"/"Multiplayer"/
/// "Custom" → `FUN_6f2b2230` @0x6f2c2bca（e0215 对合）；选择谓词未逐体——
/// 显式输入，不建模推导）。
pub const SS_GAME_TYPE_LABELS: [(&str, u32, u32); 3] = [
    ("Tournament", 0x6f98_5c44, 0x6f2c_2ba5),
    ("Multiplayer", 0x6f98_5c50, 0x6f2c_2bb5),
    ("Custom", 0x6f95_0b68, 0x6f2c_2bbc),
];

/// 游戏类型收尾体（`FUN_6f2b2230`）。
pub const FN_SS_GAME_TYPE_TAIL: u32 = 0x6f2b_2230;

/// 建站方尾 ret 站（裸 ret @0x6f2c2bea）。
pub const SS_BUILDER_RET_SITE: u32 = 0x6f2c_2bea;

// ─────────────────────────────────────────────────────────────────────────────
// 六、行/列文本帧装配体 FUN_6f2e7b70（面⑤；[this+0x184] 计数带真写方）
// ─────────────────────────────────────────────────────────────────────────────

/// 行/列文本帧装配体（`FUN_6f2e7b70`，体 [0x6f2e7b70,0x6f2e7e79) 777B，
/// ret 4）。
pub const SS_FRAME_ASSEMBLY_FN: u32 = 0x6f2e_7b70;
/// 体长（777B）。
pub const SS_FRAME_ASSEMBLY_SPAN: u32 = 777;

/// `[this+0x184]=count` 写站（@0x6f2e7b85 `mov [edi+0x184],ebx`——候选 B
/// 「计数带写方」真身；与拆除族 `SS_TEARDOWN_PLAYER_COUNT_OFF` 同域 0x184）。
pub const SS_COUNT_FIELD_WRITE_SITE: u32 = 0x6f2e_7b85;

/// 中带/底带模型串（(串 VA, 字面)：ScoreScreen-CenterBar.mdl /
/// ScoreScreen-BottomBar.mdl）。
pub const SS_BAR_MODELS: [(u32, &str); 2] = [
    (0x6f98_5e10, "ScoreScreen-CenterBar.mdl"),
    (0x6f98_5e58, "ScoreScreen-BottomBar.mdl"),
];

/// 'ScoreScreenBarTop' 名串（VA 0x6f985df8）与按名查站（@0x6f2e7b8b→
/// [this+0x20c][0]）。
pub const SS_BAR_TOP_NAME: &str = "ScoreScreenBarTop";
pub const SS_BAR_TOP_NAME_VA: u32 = 0x6f98_5df8;
pub const SS_BAR_TOP_LOOKUP_SITE: u32 = 0x6f2e_7b8b;

/// 行容器创建体（`FUN_6f0a40f0`×2：中带 @0x6f2e7bb6／底带 @0x6f2e7c21）。
pub const FN_SS_ROW_CONTAINER_CREATE: u32 = 0x6f0a_40f0;
pub const SS_ROW_CONTAINER_CREATE_SITES: [u32; 2] = [0x6f2e_7bb6, 0x6f2e_7c21];

/// 行帧落位站（[this+0x20c][esi] @0x6f2e7ca6）。
pub const SS_ROW_FRAME_STORE_SITE: u32 = 0x6f2e_7ca6;

/// 列文字帧创建站（[this+0x200][esi] 空时惰性 @0x6f2e7cbe——体单源
/// `font::screen_root_chain::CTEXTFRAME_CREATE_FN` join）。
pub const SS_COLUMN_FRAME_CREATE_SITE: u32 = 0x6f2e_7cbe;
pub const SS_CTEXTFRAME_CREATE_JOIN: bool = CTEXTFRAME_CREATE_FN == 0x6f0a_9560;

/// 站 y 位置计算体（`FUN_6f2c16f0`）与调用站（@0x6f2e7ce2）。
pub const FN_SS_STATION_Y_CALC: u32 = 0x6f2c_16f0;
pub const SS_STATION_Y_CALC_SITE: u32 = 0x6f2e_7ce2;

/// 槽内文字帧创建站（5 槽内环 @0x6f2e7d26；环界 `cmp ecx,0x14`
/// @0x6f2e7e54）。
pub const SS_SLOT_INNER_FRAME_SITE: u32 = 0x6f2e_7d26;
pub const SS_SLOT_INNER_LOOP_BOUND: u32 = 0x14;

/// 槽内 SetFont 站（@0x6f2e7dde——体单源 `font::chain::SET_FONT_FN` join）。
pub const SS_SLOT_SETFONT_SITE: u32 = 0x6f2e_7dde;
pub const SS_SET_FONT_JOIN: bool = SET_FONT_FN == 0x6f09_ce60;

/// JustH 强制 0 体（`FUN_6f0a9fc0` @0x6f2e7e08——e0334② TEXT 尾段同原语；
/// `glue::builders::VERSION_ALIGN_VA` 同体异域命名，不重登记）。
pub const SS_JUSTH_FORCE_ZERO_SITE: u32 = 0x6f2e_7e08;

/// 影色高 dword 位型（栈槽写 @0x6f2e7e10＝`0x3b03126f`）。
pub const SS_SHADOW_COLOR_HI_BITS: u32 = 0x3b03_126f;
/// 影色低 dword 位型（FUN_6f2e67f0 栈槽 @0x6f2e6a57＝`0xbb03126f`）。
pub const SS_SHADOW_COLOR_LO_BITS: u32 = 0xbb03_126f;
/// 打包主色 dword 位型（FUN_6f2e67f0 @0x6f2e6a60 `mov [eax],0xff000000`——
/// SetColor(-1) 后影色施加前）。
pub const SS_FRAME_PACKED_COLOR_BITS: u32 = 0xff00_0000;

/// 配色族 0x2c 成员读站（`mov eax,[0x6fb6942c]` @0x6f2e7e18——族表单源
/// `font::statecolor::SS_FONTCOLOR_TABLE_ADDR`，成员值域 join
/// `SS_FONTCOLOR_ZERO_A`＝0xff000000）。
pub const SS_FAMILY_2C_READ_SITE: u32 = 0x6f2e_7e18;
pub const SS_FAMILY_2C_READ_ADDR: u32 = SS_FONTCOLOR_TABLE_ADDR + 0xc;
pub const SS_FAMILY_2C_VALUE_JOIN: bool = SS_FONTCOLOR_ZERO_A == 0xff00_0000;

/// 影色施加体（`FUN_6f0a9390`——装配体一站 @0x6f2e7e2b＋建帧体三站
/// 0x6f2e6a66/6cca/6f15）。
pub const FN_SS_SHADOW_APPLY: u32 = 0x6f0a_9390;
pub const SS_SHADOW_APPLY_SITES: [u32; 4] = [0x6f2e_7e2b, 0x6f2e_6a66, 0x6f2e_6cca, 0x6f2e_6f15];

/// 装配体 SetNumber 站（@0x6f2e7e36——体单源
/// `replay_saved_score::FN_SS_SET_NUMBER`）。
pub const SS_ASSEMBLY_SETNUMBER_SITE: u32 = 0x6f2e_7e36;

/// 帧槽回写站（[this+0x1b0] 表 @0x6f2e7e4b；宿主表域单源
/// `replay_saved_score::SS_HOST_TABLE_OFFS[0]`）。
pub const SS_HOST_TABLE_1B0_WRITEBACK_SITE: u32 = 0x6f2e_7e4b;

/// 装配体尾 ret 4 站（@0x6f2e7e76）。
pub const SS_ASSEMBLY_RET_SITE: u32 = 0x6f2e_7e76;

// ─────────────────────────────────────────────────────────────────────────────
// 七、站文本帧惰性建帧体 FUN_6f2e67f0（面③；len=2016 勘正＋0x1dc×3 勘正）
// ─────────────────────────────────────────────────────────────────────────────

/// 站文本帧惰性建帧体（`FUN_6f2e67f0`，真体界 [0x6f2e67f0,0x6f2e6fd0)
/// **2016B**——FONT-EV「len 计数带写方候选/×2 分配」双勘正承重面；`ret 0x1c`
/// @0x6f2e6fcd＝七栈参）。
pub const SS_TEXT_FRAME_BUILDER_FN: u32 = 0x6f2e_67f0;
/// 体长（2016B；e0215-anchors 对合）。
pub const SS_TEXT_FRAME_BUILDER_SPAN: u32 = 2016;
/// 七栈参返回字节数（ret 0x1c）。
pub const SS_TEXT_FRAME_RET_BYTES: u32 = 0x1c;

/// 栈参序（ret 0x1c 对合；FUN_6f2c2790 传站字段）：站 idx、+0x18、+0x14、
/// +0x20、+0x1c、+0x28、+0x24。
pub const SS_TEXT_FRAME_ARG_ORDER: [&str; 7] = [
    "station_idx",
    "+0x18",
    "+0x14",
    "+0x20",
    "+0x1c",
    "+0x28",
    "+0x24",
];

/// 三帧槽容器分配站（0x1dc×3——FONT-EV「×2（行 0x5f6/0x678）」勘正为×3，
/// 行 0x5f6/**0x638**/0x678）＋分配核/ctor 站对（分配核单源
/// `font::face_load::HFACE_POOL_ALLOC_THUNK_FN` 同体）。
pub const SS_TEXTFRAME_ALLOC_SITES: [(u32, u32, u32, u32); 3] = [
    // (push 行号, push 0x1dc, 分配核, 容器 ctor)
    (0x6f2e_6886, 0x6f2e_6890, 0x6f2e_6895, 0x6f2e_68b2),
    (0x6f2e_6b04, 0x6f2e_6b0e, 0x6f2e_6b13, 0x6f2e_6b2e),
    (0x6f2e_6d69, 0x6f2e_6d73, 0x6f2e_6d78, 0x6f2e_6d93),
];
/// 容器尺寸（0x1dc）。
pub const SS_FRAME_CONTAINER_SIZE: u32 = 0x1dc;
/// 容器分配次数（×3 勘正）。
pub const SS_FRAME_CONTAINER_ALLOCS: usize = 3;
/// CScoreScreen.cpp 行号三枚。
pub const SS_TEXTFRAME_CPP_LINES: [u32; 3] = [0x5f6, 0x638, 0x678];

/// CTextFrame 创建三站（@0x6f2e6995/6bf9/6e45——menu-ev9 三站对合）。
pub const SS_TEXTFRAME_CTEXT_SITES: [u32; 3] = [0x6f2e_6995, 0x6f2e_6bf9, 0x6f2e_6e45];

/// MasterFont 字面 VA（0x6f97756c）与三站（0x6f2e69ff/6c63/6eaf）。
pub const SS_MASTERFONT_LITERAL_VA: u32 = 0x6f97_756c;
pub const SS_TEXTFRAME_MASTERFONT_SITES: [u32; 3] = [0x6f2e_69ff, 0x6f2e_6c63, 0x6f2e_6eaf];

/// SetFont 三站（@0x6f2e6a12/6c76/6ec2——menu-ev10 站对合）＋config
/// 'ScoreScreenNormal' 读站（@0x6f2e6a24，VA 单源
/// `replay_saved_score::SS_NORMAL_CONFIG_KEY_VA`）＋SetScale 站（@0x6f2e6a2f）。
pub const SS_TEXTFRAME_SETFONT_SITES: [u32; 3] = [0x6f2e_6a12, 0x6f2e_6c76, 0x6f2e_6ec2];
pub const SS_TEXTFRAME_CONFIG_SITE: u32 = 0x6f2e_6a24;
pub const SS_TEXTFRAME_SETSCALE_SITE: u32 = 0x6f2e_6a2f;
/// SetScale 体（`FUN_6f0bd7c0`——fdf 域命名 CONTAINER_HEIGHT_SETTER 同体）。
pub const FN_SS_SET_SCALE: u32 = 0x6f0b_d7c0;

/// 名族装配站（@0x6f2e6aa8——e0294③ 名族后柄装配体 `FUN_6f0a62a0`；
/// teamcolor 域 TEARDOWN_TAIL_VA 同体异域命名）。
pub const SS_TEXTFRAME_NAME_FAMILY_SITE: u32 = 0x6f2e_6aa8;
/// 名族装配体 VA。
pub const FN_SS_HANDLE_ASSEMBLE: u32 = 0x6f0a_62a0;

/// SetNumber 站（@0x6f2e6ab3）＋显隐虚槽站（vt+0xd4 显 @0x6f2e6ac2〔arg3
/// 非 0 支〕／vt+0xd0 隐 @0x6f2e6ad5〔0 支〕——E-0059 极性）。
pub const SS_TEXTFRAME_SETNUMBER_SITE: u32 = 0x6f2e_6ab3;
pub const SS_TEXTFRAME_SHOW_SITE: u32 = 0x6f2e_6ac2;
pub const SS_TEXTFRAME_HIDE_SITE: u32 = 0x6f2e_6ad5;
/// 帧显隐虚槽偏移（E-0059 极性定案：+0xd4=显／+0xd0=隐）。
pub const SS_FRAME_VT_SHOW_OFF: u32 = 0xd4;
pub const SS_FRAME_VT_HIDE_OFF: u32 = 0xd0;

/// 图标回退名串（VA 0x6f985cdc）与站（@0x6f2e6a9b）。
pub const SS_ICON_FALLBACK_NAME_VA: u32 = 0x6f98_5cdc;
pub const SS_ICON_FALLBACK_NAME: &str = "UI\\Glues\\ScoreScreen\\scorescreen-hero-archmage.blp";
pub const SS_ICON_FALLBACK_SITE: u32 = 0x6f2e_6a9b;

/// 尾段无条件写站记录站表（(域偏移, 站 VA)——传入值往返：+0x14←[ebp+0x10]
/// (arg3)／+0x18←[ebp+0xc] (arg2)／+0x1c←[ebp+0x18] (arg5)／+0x20←[ebp-0x18]
/// (arg4 派生)／+0x24←[ebp+0x20] (arg7)／+0x28←[ebp-0x1c] (arg6 派生)）。
pub const SS_TEXTFRAME_TAIL_WRITEBACK_SITES: [(u32, u32); 6] = [
    (0x14, 0x6f2e_6f9b),
    (0x18, 0x6f2e_6fa1),
    (0x1c, 0x6f2e_6fa7),
    (0x20, 0x6f2e_6fad),
    (0x24, 0x6f2e_6fb3),
    (0x28, 0x6f2e_6fb9),
];

/// 尾写站记录行为模型（面③「传入值往返」体级转录）：六域各写回自身传入值
/// （站 idx 不落站记录；arg4/arg6 的 [ebp-0x18]/[ebp-0x1c] 为寄存器派生
/// 暂存，位值同传入）。返回 (域偏移, 值) 写序（体序）。
pub fn ss_station_text_frame_writeback(
    v14: i32,
    v18: i32,
    v1c: i32,
    v20: i32,
    v24: i32,
    v28: i32,
) -> [(u32, i32); 6] {
    [
        (0x14, v14),
        (0x18, v18),
        (0x1c, v1c),
        (0x20, v20),
        (0x24, v24),
        (0x28, v28),
    ]
}

/// 宿主表帧槽回写站（this+0x23c 三数组：槽 0 `[0]` @0x6f2e6972／槽 1 `[4]`
/// @0x6f2e6bd4／槽 2 `[8]` @0x6f2e6e23；this+0x248 表支 `[8]` @0x6f2e6f2c；
/// this+0x248 判空读 @0x6f2e6979。宿主表域单源
/// `replay_saved_score::SS_HOST_TABLE_OFFS[2..]`）。
pub const SS_TEXTFRAME_HOST_WRITEBACK_SITES: [u32; 4] =
    [0x6f2e_6972, 0x6f2e_6bd4, 0x6f2e_6e23, 0x6f2e_6f2c];
pub const SS_TEXTFRAME_HOST_248_READ_SITE: u32 = 0x6f2e_6979;
/// 三数组帧槽偏移（[0]/[4]/[8]）。
pub const SS_TEXTFRAME_HOST_SLOT_OFFS: [u32; 3] = [0x0, 0x4, 0x8];

/// 宿主表指针全谱（FONT-EV2 沿留面：+0x1b0/+0x200/+0x20c/+0x230/+0x23c/
/// +0x248——`replay_saved_score::SS_HOST_TABLE_OFFS` 四域为其子集，测试钉
/// 子集不动，本表为扩展全谱）。
pub const SS_HOST_TABLE_OFFS_EV2: [u32; 6] = [0x1b0, 0x200, 0x20c, 0x230, 0x23c, 0x248];

// ─────────────────────────────────────────────────────────────────────────────
// 八、+0x1a4 普查口径升级（FONT-EV3 面⑩；FONT-W2 负结论带界就此收口）
//     ＋站取器 caller 全谱（面⑥）
// ─────────────────────────────────────────────────────────────────────────────

/// 站带基 `[this+0x1a4]` 与宿主表指针分配方定位态＝**已定位**
/// （FONT-EV3 定谳＝CScoreScreen ctor [`SS_HOST_CTOR_FN`] 构造期九容器
/// grow——FONT-W2「未定位」负结论就此收口；定谳面见 §九/§十）。
pub const SS_STATION_BAND_ALLOCATOR_LOCATED: bool = true;

/// +0x1a4 disp32 写站全库普查总数（本窗口径 89/C7 mod2 含 SIB＝114 站；
/// FONT-EV2 记 113＝计数口径差非事实矛盾）。
pub const SS_1A4_DISP32_TOTAL_SITES: usize = 114;

/// SS 带 `[0x6f2b0000,0x6f310000)` 内 +0x1a4 写站数＝6（FONT-EV3 实测清单
/// [`SS_1A4_IN_BAND_SITES`]；FONT-EV2「SS 带零命中」表述勘误候选——带内
/// 他类站非零且超出其排除清单四宿主；「分配方≠普查站任一」结论维持成立，
/// 真基址写站=disp8 形见 [`SS_DISP8_MISS_MECHANISM_JOIN`]）。
pub const SS_SS_BAND_1A4_WRITE_SITES: usize = 6;

/// SS 带内 +0x1a4 写站逐值（机械摘自摘要面⑩）。
pub const SS_1A4_IN_BAND_SITES: [u32; 6] = [
    0x6f2b_bb8a,
    0x6f2b_d55c,
    0x6f2d_b717,
    0x6f2e_656c,
    0x6f2e_973f,
    0x6f2e_e6e9,
];

/// SS 带内站宿主分类（(站址, 宿主体, 归类注)；0x6f2bbb8a/0x6f2ee6e9 序言非
/// `55 8b ec` 未解析——前者 FONT-EV2 归 BN 邀请屏域）。
pub const SS_1A4_IN_BAND_HOSTS: [(u32, u32, &str); 6] = [
    (
        0x6f2b_d55c,
        0x6f2b_d430,
        "CLoading 槽55（E-0064 覆写行 join；体 end=0x6f2bd9f8）",
    ),
    (0x6f2e_656c, 0x6f2e_6520, "换屏族（体 end=0x6f2e6756）"),
    (
        0x6f2e_973f,
        0x6f2e_9660,
        "槽30 入场 thunk（E-0064③ join；体 end=0x6f2e9781）",
    ),
    (0x6f2d_b717, 0x6f2d_b540, "他类 float 域（imm=0x3d23d70a）"),
    (
        0x6f2b_bb8a,
        0x6f2b_baf0,
        "BN 邀请屏域（序言未解析；FONT-EV2 归属）",
    ),
    (0x6f2e_e6e9, 0, "序言非 55 8b ec 未解析"),
];

/// FONT-EV2 负结论机理钉：ctor 体起 [`SS_HOST_CTOR_FN`]（0x6f2a8440）<
/// FONT-EV2 扫描带起点 0x6f2b0000——带域选择未覆盖 ctor 带＝负结论根源
/// （非事实矛盾）。
pub const SS_FONT_EV2_SCAN_BAND_START: u32 = 0x6f2b_0000;
pub const SS_CTOR_OUTSIDE_FONT_EV2_BAND_JOIN: bool = SS_HOST_CTOR_FN < SS_FONT_EV2_SCAN_BAND_START;

/// **disp8 漏检机理 join**：站带基真写站＝[`SS_STATION_REALLOC_FN`] 基址写
/// 站 `mov [ebx+8],eax`（容器头 disp8 形，@0x6f2dfe48——`[reg+0x1a4]`
/// disp32 普查按构造不可见）；通用机理第二证＝`FUN_6f2df630` 同形站
/// 0x6f2df657。两站址对合即机理闭合（本 join 由测试钉值复核）。
pub const SS_DISP8_MISS_MECHANISM_JOIN: bool = SS_STATION_REALLOC_BASE_WRITE_SITE == 0x6f2d_fe48
    && SS_GROW_CBACKDROP_BASE_WRITE_SITE == 0x6f2d_f657;

/// SS 带 +0x44/+0x50/+0x5c/+0x68 disp8 写站数（列值经已备指针逐元素写；
/// FONT-EV3 未重扫该域——FONT-W2 零命中口径沿守）。
pub const SS_COL_DISP8_SS_BAND_WRITE_SITES: usize = 0;

/// CScoreScreen.cpp 方法域宿主四函数（断言串 VA 0x6f985d20 引用恰 4 函数；
/// ctor [`SS_HOST_CTOR_FN`] 为构造体不在此列——方法域零命中口径沿守）。
pub const SS_METHOD_HOST_ASSERT_STR_VA: u32 = 0x6f98_5d20;
pub const SS_METHOD_HOST_FNS: [u32; 4] = [0x6f2e_4de0, 0x6f2e_67f0, 0x6f2e_7ed0, 0x6f2e_8ee0];

/// 伪候选排除（+0x1a4 同位移他类字段）：换屏族 FUN_6f2aebe0（+0x180 屏 id/
/// +0x184 屏帧/+0x1a0 0x11 哨兵，[esi+0x1a0]←0x11 @0x6f2aec60）/
/// FUN_6f2e6520（换屏清零站 [edi+0x1a4]←0 @0x6f2e656c）/FUN_6f2a7660/
/// FUN_6f2bbaf0（BN 邀请屏 'InvitationValue' 名串 0x6f981e40）——FONT-EV3
/// 带内清单（[`SS_1A4_IN_BAND_HOSTS`]）中 0x6f2e6520/0x6f2bbaf0 与本清单
/// 相容，排除结论不翻。
pub const SS_1A4_PSEUDO_CANDIDATES_EXCLUDED: [u32; 4] =
    [0x6f2a_ebe0, 0x6f2e_6520, 0x6f2a_7660, 0x6f2b_baf0];

/// 站取器 caller 全谱（面⑥ 22 宿主×29 站机械清单；(宿主 VA, 站址表)）。
/// 本体 FUN_6f2c2790 双站（Loop1/Loop2）在列。
pub const SS_ACCESSOR_HOST_SITES: [(u32, &[u32]); 22] = [
    (0x6f2b_52a0, &[0x6f2b_5323, 0x6f2b_53a4]),
    (0x6f2b_5d60, &[0x6f2b_5de3, 0x6f2b_5e53]),
    (0x6f2b_6020, &[0x6f2b_60c3, 0x6f2b_616a]),
    (0x6f2b_6350, &[0x6f2b_63d3, 0x6f2b_645b]),
    (0x6f2c_16f0, &[0x6f2c_1701]),
    (0x6f2c_2790, &[0x6f2c_27eb, 0x6f2c_2863]),
    (0x6f2e_13b0, &[0x6f2e_13ba]),
    (0x6f2e_4de0, &[0x6f2e_4e0d]),
    (0x6f2e_5240, &[0x6f2e_5257]),
    (0x6f2e_67f0, &[0x6f2e_681d]),
    (0x6f2e_7b20, &[0x6f2e_7b2a]),
    (0x6f2e_8ee0, &[0x6f2e_8f25]),
    (0x6f2e_9d40, &[0x6f2e_9d4e]),
    (0x6f2e_a120, &[0x6f2e_a129]),
    (0x6f2e_bf00, &[0x6f2e_bf1a]),
    (0x6f2e_cd30, &[0x6f2e_ce93]),
    (0x6f2e_cfa0, &[0x6f2e_d03a]),
    (0x6f2e_d0c0, &[0x6f2e_d153]),
    (0x6f2e_d1d0, &[0x6f2e_d26b]),
    (0x6f2e_d2f0, &[0x6f2e_d383]),
    (0x6f2e_d400, &[0x6f2e_d4b3, 0x6f2e_d4bf, 0x6f2e_d503]),
    (0x6f2e_fb20, &[0x6f2e_fb42]),
];

// ─────────────────────────────────────────────────────────────────────────────
// 九、CScoreScreen ctor 定谳面（FONT-EV3 面①②③⑧⑨；查库命中即引
//     E-0013/E-0020/E-0016/E-0166/E-0064/E-0011/E-0002，零重投）
// ─────────────────────────────────────────────────────────────────────────────

/// CScoreScreen ctor（`FUN_6f2a8440`，体界 [0x6f2a8440,0x6f2a8a4a)
/// **1546B**，序言 `55 8b ec`，/GS cookie [`SS_HOST_CTOR_COOKIE`]，尾
/// `ret 4` 返 this）＝站带与九容器**分配方**（构造期全量 grow，§十）。
/// 查库先行：E-0013 构建器全表（屏12 对象 0x290B）＋E-0020 构造包装表＋
/// E-0016 ctor 伪码＋E-0166 e166d raw 真构造体全文。
pub const SS_HOST_CTOR_FN: u32 = 0x6f2a_8440;
/// ctor 体长（1546B）。
pub const SS_HOST_CTOR_SPAN: u32 = 1546;
/// ctor /GS cookie（DAT_6fb6a774）与读站（@0x6f2a8457）。
pub const SS_HOST_CTOR_COOKIE: u32 = 0x6fb6_a774;
pub const SS_HOST_CTOR_COOKIE_SITE: u32 = 0x6f2a_8457;
/// 基类 CFrame ctor 直派（`FUN_6f0a0b80(this,0,0)` @0x6f2a8474——E-0064①
/// 屏幕族对合）。
pub const SS_BASE_CFRAME_CTOR_FN: u32 = 0x6f0a_0b80;
pub const SS_BASE_CFRAME_CTOR_SITE: u32 = 0x6f2a_8474;
/// ctor 尾站（`ret 4` @0x6f2a8a47）。
pub const SS_HOST_CTOR_RET_SITE: u32 = 0x6f2a_8a47;
/// ctor 唯一 E8 caller＝薄壳构造包装站（== [`SS_THIN_SHELL_CTOR_CALL_SITE`]）。
pub const SS_HOST_CTOR_ONLY_E8_CALLER: u32 = 0x6f2a_3a32;
/// ctor 尾组收尾站（`call FUN_6f0998e0` @0x6f2a8a2f——E-0020 尾组定名＝
/// 标志位+键盘焦点安装）。
pub const SS_HOST_CTOR_TAIL_FOCUS_SITE: u32 = 0x6f2a_8a2f;
pub const FN_CTOR_TAIL_KEYBOARD_FOCUS: u32 = 0x6f09_98e0;

/// ctor 字段初值带（(偏移, 初值) 六枚——+0x184=1 与
/// [`SS_COUNT_FIELD_WRITE_SITE`] 运行期写站＝初值/运行期双写方关系，
/// 沿留①）。
pub const SS_CTOR_FIELD_INITS: [(u32, u32); 6] = [
    (0x184, 1),
    (0x188, 0),
    (0x18c, 1),
    (0x1b4, 4),
    (0x1c8, 5),
    (0x1e0, 4),
];

/// ctor 双 vtable 写站与表地址（E-0064 对合）：主表 `mov [esi],0x6f984aac`
/// @0x6f2a8486／次表（CLayoutFrame 基类 vftable，位移 +0xb4）
/// `mov [esi+0xb4],0x6f984b94` @0x6f2a848c。
pub const SS_CTOR_VTABLE_PRIMARY_WRITE_SITE: u32 = 0x6f2a_8486;
pub const SS_CTOR_VTABLE_SECONDARY_WRITE_SITE: u32 = 0x6f2a_848c;
pub const SS_VTABLE_PRIMARY: u32 = 0x6f98_4aac;
pub const SS_VTABLE_SECONDARY: u32 = 0x6f98_4b94;

/// 薄壳构造包装（`FUN_6f2a39e0`，体界 [0x6f2a39e0,0x6f2a3a5d) **125B**，
/// 序言 `55 8b ec`）＝屏幕工厂链构造包装调用端（E-0013/E-0011 表对合）：
/// `Ordinal_401(0x290, CScoreScreen.h 源锚, 0x141, 0)` 分配→ctor(this,new)。
pub const SS_THIN_SHELL_FN: u32 = 0x6f2a_39e0;
/// 薄壳体长（125B）。
pub const SS_THIN_SHELL_SPAN: u32 = 125;
/// 对象大小实参（0x290）与压栈站（@0x6f2a3a14）。
pub const SS_THIN_SHELL_OBJ_SIZE: u32 = 0x290;
pub const SS_THIN_SHELL_OBJ_SIZE_SITE: u32 = 0x6f2a_3a14;
/// 源锚串 VA/压栈站（@0x6f2a3a0f）——E-0002 PDB `glue\CScoreScreen.h` 对合。
pub const SS_THIN_SHELL_SRC_ANCHOR_VA: u32 = 0x6f98_4a58;
pub const SS_THIN_SHELL_SRC_ANCHOR_SITE: u32 = 0x6f2a_3a0f;
pub const SS_THIN_SHELL_SRC_ANCHOR_TEXT: &str =
    "d:\\buildserver\\3\\work-git\\warcraft3-repository\\war3\\source\\glue\\CScoreScreen.h";
/// 断言行实参（0x141=321）与压栈站（@0x6f2a3a0a）。
pub const SS_THIN_SHELL_LINE: u32 = 0x141;
pub const SS_THIN_SHELL_LINE_SITE: u32 = 0x6f2a_3a0a;
/// 第四参 0 压栈站（@0x6f2a3a08）。
pub const SS_THIN_SHELL_ARG4_SITE: u32 = 0x6f2a_3a08;
/// 分配站（`call 0x6f120628` @0x6f2a3a19＝Storm!401——分配核单源
/// `font::face_load::HFACE_POOL_ALLOC_THUNK_FN` join [`SS_CONTAINER_ALLOC_JOIN`]）。
pub const SS_THIN_SHELL_ALLOC_SITE: u32 = 0x6f2a_3a19;
/// 分配失败门（`test eax,eax` @0x6f2a3a2b）。
pub const SS_THIN_SHELL_ALLOC_FAIL_GATE_SITE: u32 = 0x6f2a_3a2b;
/// 构造包装调用站（`call FUN_6f2a8440` @0x6f2a3a32＝ctor 唯一 E8 caller）。
pub const SS_THIN_SHELL_CTOR_CALL_SITE: u32 = 0x6f2a_3a32;
/// 成功路/失败路尾站（各 `ret 4`：0x6f2a3a46 / 0x6f2a3a5a）。
pub const SS_THIN_SHELL_RET_OK_SITE: u32 = 0x6f2a_3a46;
pub const SS_THIN_SHELL_RET_FAIL_SITE: u32 = 0x6f2a_3a5a;

/// 薄壳双路行为模型（面②体级转录）：分配失败门后两路各 `ret 4`——显式
/// 输入分配成败，返回走到的尾站（不推分配返回值与屏对象生命周期）。
pub fn ss_thin_shell_ret_site(alloc_ok: bool) -> u32 {
    if alloc_ok {
        SS_THIN_SHELL_RET_OK_SITE
    } else {
        SS_THIN_SHELL_RET_FAIL_SITE
    }
}

/// RTTI/COL/CHD 类身份辅助面（面⑨）：主表 COL [`SS_COL_PRIMARY`]
/// （dwOffset=0）／次表 COL [`SS_COL_SECONDARY`]（dwOffset=0xb4＝ctor 次表
/// 写站位移 join）同 TD [`SS_TYPEDESC`]=`.?AVCScoreScreen@@`；CHD
/// [`SS_CHD`] 六基链 ncb 序 [`SS_BASE_CHAIN_NCBS`]（CScoreScreen→CFrame→
/// CLayer→CObserver→TRefCnt→CLayoutFrame，末基 pmd memberDisp=0xb4＝次表
/// 位移铁证）。
pub const SS_COL_PRIMARY: u32 = 0x6fa8_1ac8;
pub const SS_COL_SECONDARY: u32 = 0x6fa8_1b24;
pub const SS_COL_SECONDARY_DISP: u32 = 0xb4;
pub const SS_TYPEDESC: u32 = 0x6fb8_a770;
pub const SS_TYPEDESC_NAME: &str = ".?AVCScoreScreen@@";
pub const SS_CHD: u32 = 0x6fa8_1adc;
pub const SS_BASE_CHAIN_NAMES: [&str; 6] = [
    "CScoreScreen",
    "CFrame",
    "CLayer",
    "CObserver",
    "TRefCnt",
    "CLayoutFrame",
];
pub const SS_BASE_CHAIN_NCBS: [u32; 6] = [5, 4, 2, 1, 0, 0];

/// 次表 9 槽逐值（CLayoutFrame 基类 vftable 真身；三源一致＝COL2 off=0xb4/
/// TD=CScoreScreen/CHD 末基 pmd）。
pub const SS_SECONDARY_VTABLE_SLOTS: [u32; 9] = [
    0x6f0a_1f00,
    0x6f0b_d240,
    0x6f2a_d032,
    0x6f0a_2730,
    0x6f0b_ce10,
    0x6f0a_26b0,
    0x6f0b_ce40,
    0x6f0b_cdf0,
    0x6f0a_1b70,
];

/// 勘误候选机理钉（归归属窗，档内不改）：E-0064 vtables 摘要「次表
/// RTTI=.?AVCModelCinematic@@」＝探针表尾误取邻接下表 COL——次表尾邻接
/// dword@0x6f984bb8=0x6fa800b8＝CModelCinematic 主表 COL（主表真身
/// @0x6f984bbc slot0=0x6f031fb0）；次表自身 COL off=0xb4/TD=CScoreScreen/
/// CHD 链三源一致定 CLayoutFrame。
pub const SS_E0064_SECONDARY_COL_MISREAD: bool = true;
pub const SS_SECONDARY_TAIL_ADJACENT_DWORD_SITE: u32 = 0x6f98_4bb8;
pub const SS_CMODEL_CINEMATIC_COL: u32 = 0x6fa8_00b8;
pub const SS_CMODEL_CINEMATIC_PRIMARY: u32 = 0x6f98_4bbc;
pub const SS_CMODEL_CINEMATIC_SLOT0: u32 = 0x6f03_1fb0;

/// 主表槽族（面⑧）：槽55 体 VA 直值锚 [`SS_STATION_HOST_SLOT55_VA`]
/// （§一 [`SS_STATION_BUILDER_HOST_SLOT55_JOIN`] 已以 `SCORE_SCREEN_TABLE`
/// join 承载同址，测试钉两路等值）；槽1/槽3/槽21＝E-0064 覆写行对合；
/// 槽55 体 E8 caller=0＝纯虚表可达（FONT-EV2 建站方唯一站 0x6f2bf5da 为
/// 其体内站非 caller）。
pub const SS_STATION_HOST_SLOT55_VA: u32 = 0x6f2b_ed30;
pub const SS_VT_SLOT1: u32 = 0x6f2a_e4e0;
pub const SS_VT_SLOT3: u32 = 0x6f2d_2950;
pub const SS_VT_SLOT21: u32 = 0x6f2d_7970;
/// 槽55 体 E8 caller 数＝0（纯虚表可达）。
pub const SS_SLOT55_BODY_E8_CALLERS: usize = 0;

// ─────────────────────────────────────────────────────────────────────────────
// 十、分配方定谳＝构造期九容器全量 grow（FONT-EV3 面④⑤⑥⑦；容器头
//     12B={capacity,count,base}＝面⑤定谳形；基址写站 disp8 形）
// ─────────────────────────────────────────────────────────────────────────────

/// 站带容器头三元组（cap +0x19c／count +0x1a0／base +0x1a4——base 单源
/// `replay_saved_score::SS_STATION_TABLE_OFF` join [`SS_DOMAIN_JOIN_OFFSETS`]）。
pub const SS_STATION_BAND_CAP_HEAD_OFF: u32 = 0x19c;
pub const SS_STATION_BAND_COUNT_OFF: u32 = 0x1a0;
/// 站带零初始化站（ctor：`mov [esi+0x1a4],0` @0x6f2a84e7 disp32 C7 形——
/// 在 FONT-EV2 扫描带外的带外站；`mov [esi+0x1a0],0` @0x6f2a84dd）。
pub const SS_STATION_BAND_ZERO_BASE_SITE: u32 = 0x6f2a_84e7;
pub const SS_STATION_BAND_ZERO_COUNT_SITE: u32 = 0x6f2a_84dd;
/// 宿主表A（+0x1a8 头）count 域零初始化站（`mov [esi+0x1ac],0` @0x6f2a84fb）。
pub const SS_HOST_TABLE_A_ZERO_COUNT_SITE: u32 = 0x6f2a_84fb;
/// 站带 grow 站三件：实参 `push 0xc`（12 站）@0x6f2a867e／容器头取址
/// `lea ecx,[esi+0x19c]` @0x6f2a8680（thiscall this=&count-4）／grow 调用
/// `call FUN_6f2e54e0` @0x6f2a8686——**构造期＝分配时机定谳**（非惰建）。
pub const SS_STATION_BAND_GROW_ARG_SITE: u32 = 0x6f2a_867e;
pub const SS_STATION_BAND_GROW_HEAD_SITE: u32 = 0x6f2a_8680;
pub const SS_STATION_BAND_GROW_SITE: u32 = 0x6f2a_8686;

/// 站带 grow helper（`FUN_6f2e54e0`，体界 [0x6f2e54e0,0x6f2e558d) **173B**，
/// 序言 `55 8b ec`）——泛型槽扩容体（E-0060 扩容族）。
pub const SS_STATION_BAND_GROW_HELPER_FN: u32 = 0x6f2e_54e0;
/// grow helper 体长（173B）。
pub const SS_STATION_BAND_GROW_HELPER_SPAN: u32 = 173;
/// count 门站（`cmp n,[ebx+4]` @0x6f2e5510——头+4=+0x1a0）。
pub const SS_STATION_GROW_COUNT_GATE_SITE: u32 = 0x6f2e_5510;
/// 容量预留站（`call FUN_6f2dfd80` @0x6f2e553b）。
pub const SS_STATION_GROW_RESERVE_SITE: u32 = 0x6f2e_553b;
/// 元素步长站（`imul ecx,edi,0x6c` @0x6f2e5550——0x6cB/站＝FONT-EV2 站取
/// 器 join [`SS_STATION_RECORD_STRIDE`]）。
pub const SS_STATION_GROW_STRIDE_SITE: u32 = 0x6f2e_5550;
/// 逐槽构造站（`call FUN_6f2a9390` @0x6f2e5562——旧 count→n 每站元素 ctor，
/// §十一）。
pub const SS_STATION_GROW_ELEM_CTOR_SITE: u32 = 0x6f2e_5562;
/// count 写站（`mov [ebx+4],esi` @0x6f2e5576 disp8 形）。
pub const SS_STATION_GROW_COUNT_WRITE_SITE: u32 = 0x6f2e_5576;

/// 站带容量预留/重分配体（`FUN_6f2dfd80`）＝PlayerScoreData 重分配真身：
/// tag `.?AUPlayerScoreData@@`@0x6fb89d94（E-0060 108B 槽类型名 join——
/// 0x6c 步长对合）→字节数 n×0x6c→Storm!405 realloc 主路（AUDIO-EV5 同族
/// 先例）→**基址写 `[ebx+8]` disp8**（＝[reg+0x1a4] disp32 普查按构造漏检
/// 机理铁证）→失败回落 Storm!401→旧站搬运。
pub const SS_STATION_REALLOC_FN: u32 = 0x6f2d_fd80;
/// 重分配类型标签 VA（`.?AUPlayerScoreData@@`）与 push 站（@0x6f2dfe3a）。
pub const SS_STATION_REALLOC_TAG_VA: u32 = 0x6fb8_9d94;
pub const SS_STATION_REALLOC_TAG: &str = ".?AUPlayerScoreData@@";
pub const SS_STATION_REALLOC_TAG_PUSH_SITE: u32 = 0x6f2d_fe3a;
/// 重分配字节数站（`imul esi,eax,0x6c` @0x6f2dfe35）。
pub const SS_STATION_REALLOC_BYTES_SITE: u32 = 0x6f2d_fe35;
/// 容量写站（`mov [ebx],eax` @0x6f2dfe3f——头+0=+0x19c←n，容器头第一域=
/// capacity 定谳）。
pub const SS_STATION_REALLOC_CAP_WRITE_SITE: u32 = 0x6f2d_fe3f;
/// 扩容主路站（`call 0x6f12062e` @0x6f2dfe43＝Storm!405 realloc——
/// soundinfo/splatkeys 注释同族先例，AUDIO-EV5；crate 级常量本窗首登记）。
pub const SS_REALLOC_STORM405_FN: u32 = 0x6f12_062e;
pub const SS_STATION_REALLOC_MAIN_SITE: u32 = 0x6f2d_fe43;
/// 基址写站（`mov [ebx+8],eax` @0x6f2dfe48——disp8 形漏检机理铁证）。
pub const SS_STATION_REALLOC_BASE_WRITE_SITE: u32 = 0x6f2d_fe48;
/// 失败回落站（`call 0x6f120628` @0x6f2dfe5c＝Storm!401）与回落基址写站
/// （@0x6f2dfe64）。
pub const SS_STATION_REALLOC_FALLBACK_SITE: u32 = 0x6f2d_fe5c;
pub const SS_STATION_REALLOC_FALLBACK_BASE_SITE: u32 = 0x6f2d_fe64;
/// 旧站搬运站（`call FUN_6f2a9250` @0x6f2dfea8——PlayerScoreData 复制体）。
pub const SS_STATION_REALLOC_MOVE_SITE: u32 = 0x6f2d_fea8;
pub const FN_SS_STATION_MOVE_FN: u32 = 0x6f2a_9250;
/// 尾站（`ret 4` @0x6f2dff59）。
pub const SS_STATION_REALLOC_RET_SITE: u32 = 0x6f2d_ff59;
/// 缩容/搬运路成员释放序（(站, 释放域) 五站——+0x68/+0x5c/+0x50/+0x44 四
/// 指针 Storm!403 0x6f1205ce（本窗 crate 级常量首登记，AUDIO-EV5 同族）＋
/// +0x30 串 FUN_6f050a40）。
pub const SS_FREE_STORM403_FN: u32 = 0x6f12_05ce;
pub const SS_STATION_REALLOC_FREE_SITES: [(u32, u32); 5] = [
    (0x6f2d_feb0, 0x68),
    (0x6f2d_fed1, 0x5c),
    (0x6f2d_feeb, 0x50),
    (0x6f2d_ff05, 0x44),
    (0x6f2d_ff24, 0x30),
];
/// 释放读站（`mov eax,[edi+edx+0x68]` @0x6f2dfeb0——站记录四值指针域 join）
/// ＋串析构取址（`lea ecx,[edx+0x30]` @0x6f2dff1f——RCString 成员）。
pub const SS_STATION_REALLOC_FREE_READ_SITE: u32 = 0x6f2d_feb0;
pub const SS_STATION_REALLOC_STR_DTOR_ADDR_SITE: u32 = 0x6f2d_ff1f;

/// 站带预编号环站表（面⑥）：环基读 `mov eax,[esi+0x1a4]` @0x6f2a8870→
/// 站+4=1（资格门初值域）@0x6f2a887e→站+0x10=i+1（预编号）@0x6f2a8885→
/// 步长 `add ecx,0x6c` @0x6f2a89c7→环界 `cmp ecx,0x510` @0x6f2a8a21→
/// 回边 `jl` @0x6f2a8a27。环域机械核算 12 站×0x6c=0x510
/// （[`SS_STATION_BAND_RING_SPAN`]，测试对合）。
pub const SS_RING_BASE_READ_SITE: u32 = 0x6f2a_8870;
pub const SS_RING_QUAL_INIT_SITE: u32 = 0x6f2a_887e;
pub const SS_RING_PRENUMBER_SITE: u32 = 0x6f2a_8885;
/// 预编号环域偏移：站+4＝资格门初值、站+0x10＝预编号（ecx=edx+1）。
pub const SS_RING_QUAL_INIT_OFF: u32 = 0x4;
pub const SS_RING_PRENUMBER_OFF: u32 = 0x10;
pub const SS_RING_STRIDE_SITE: u32 = 0x6f2a_89c7;
pub const SS_RING_BOUND_SITE: u32 = 0x6f2a_8a21;
pub const SS_RING_BACK_EDGE_SITE: u32 = 0x6f2a_8a27;
/// 预编号环域跨度＝12 站×0x6c（机械核算＝0x510，环界 cmp 实参对合）。
pub const SS_STATION_BAND_RING_SPAN: u32 = SS_PLAYER_ROW_LIMIT * SS_STATION_RECORD_STRIDE;

/// ctor 内站内嵌套 grow 三站（(表基域, entry count 目标, grow 体, 站)——
/// +0x23c[i]/+0x248[i] entry→3、+0x1b0[i] entry→5＝帧槽[5] 计数；3/5 的
/// 业务语义沿留④）。
pub const SS_INNER_GROWS: [(u32, u32, u32, u32); 3] = [
    (0x23c, 3, 0x6f2d_f630, 0x6f2a_88cb),
    (0x248, 3, 0x6f0b_50e0, 0x6f2a_88e9),
    (0x1b0, 5, 0x6f0b_50e0, 0x6f2a_89af),
];

/// ctor 构造期容器 grow 行（面⑦逐站转录；容器头 12B={cap,count,base}）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SsCtorContainerGrow {
    /// 容器头（capacity 域）偏移。
    pub cap_head: u32,
    /// count 域偏移。
    pub count_off: u32,
    /// base 域偏移。
    pub base_off: u32,
    /// 容器形态（字面转录；RTTI tag 见 [`SS_CTOR_RTTI_TAGS`]）。
    pub kind: &'static str,
    /// RTTI tag VA（E-0060 扩容族 join）。
    pub tag_va: u32,
    /// grow helper 体。
    pub grow_fn: u32,
    /// grow 调用站。
    pub grow_site: u32,
    /// 数量实参（push 立数；TSFixedArray 变体传第二容器头指针＝None）。
    pub count_arg: Option<u32>,
    /// 实参压栈站。
    pub arg_site: u32,
}

/// ctor 容器头暂存站：`lea edi,[esi+0x190]` @0x6f2a849b（int 表头暂存
/// edi）／`lea ebx,[esi+0x234]` @0x6f2a85cd（TSFixedArray<CBackdropFrame*>
/// 表头暂存 ebx）。
pub const SS_CTOR_HEAD_STASH_SITES: [(u32, u32); 2] = [(0x190, 0x6f2a_849b), (0x234, 0x6f2a_85cd)];

/// **九容器构造期 grow 全表**（体序转录——分配方字节级；六宿主表
/// +0x1b0/+0x200/+0x20c/+0x230/+0x23c/+0x248 与 +0x198/+0x218/+0x224 三表
/// ＝九容器全表；基址域单源全谱与 [`SS_HOST_TABLE_OFFS_EV2`] 测试对合）。
/// 体序如实：+0x204（CModelFrame*[12]）先于 +0x1f8（CTextFrame*[12]）落
/// grow（机械转录保序，非偏移升序）；+0x204 容器含重复 grow 块＝编译器
/// 输出形态（[`SS_CTOR_REGROW_BLOCK`]）。
pub const SS_CTOR_CONTAINER_GROWS: [SsCtorContainerGrow; 9] = [
    SsCtorContainerGrow {
        cap_head: 0x190,
        count_off: 0x194,
        base_off: 0x198,
        kind: "int[5]",
        tag_va: 0x6fb7_b868,
        grow_fn: 0x6f06_0920,
        grow_site: 0x6f2a_8672,
        count_arg: Some(5),
        arg_site: 0x6f2a_866e,
    },
    SsCtorContainerGrow {
        cap_head: 0x1a8,
        count_off: 0x1ac,
        base_off: 0x1b0,
        kind: "TSFixedArray<CTextFrame*>",
        tag_va: 0x6fb8_9db4,
        grow_fn: 0x6f2e_0440,
        grow_site: 0x6f2a_869f,
        count_arg: None, // push edi（实参=暂存指针，非立数）
        arg_site: 0x6f2a_8698,
    },
    SsCtorContainerGrow {
        cap_head: 0x204,
        count_off: 0x208,
        base_off: 0x20c,
        kind: "CModelFrame*[12]",
        tag_va: 0x6fb8_9de4,
        grow_fn: 0x6f2d_f7e0,
        grow_site: 0x6f2a_86ff,
        count_arg: Some(0xc),
        arg_site: 0x6f2a_86f7,
    },
    SsCtorContainerGrow {
        cap_head: 0x1f8,
        count_off: 0x1fc,
        base_off: 0x200,
        kind: "CTextFrame*[12]",
        tag_va: 0x6fb7_d4e0,
        grow_fn: 0x6f0b_50e0,
        grow_site: 0x6f2a_871a,
        count_arg: Some(0xc),
        arg_site: 0x6f2a_8712,
    },
    SsCtorContainerGrow {
        cap_head: 0x210,
        count_off: 0x214,
        base_off: 0x218,
        kind: "CBackdropFrame*[12]",
        tag_va: 0x6fb8_9e00,
        grow_fn: 0x6f2d_f630,
        grow_site: 0x6f2a_8750,
        count_arg: Some(0xc),
        arg_site: 0x6f2a_8748,
    },
    SsCtorContainerGrow {
        cap_head: 0x21c,
        count_off: 0x220,
        base_off: 0x224,
        kind: "CBackdropFrame*[12]",
        tag_va: 0x6fb8_9e00,
        grow_fn: 0x6f2d_f630,
        grow_site: 0x6f2a_876b,
        count_arg: Some(0xc),
        arg_site: 0x6f2a_8763,
    },
    SsCtorContainerGrow {
        cap_head: 0x228,
        count_off: 0x22c,
        base_off: 0x230,
        kind: "CTextFrame*[12]",
        tag_va: 0x6fb7_d4e0,
        grow_fn: 0x6f0b_50e0,
        grow_site: 0x6f2a_8786,
        count_arg: Some(0xc),
        arg_site: 0x6f2a_877e,
    },
    SsCtorContainerGrow {
        cap_head: 0x234,
        count_off: 0x238,
        base_off: 0x23c,
        kind: "TSFixedArray<CBackdropFrame*>",
        tag_va: 0x6fb8_9e20,
        grow_fn: 0x6f2e_02c0,
        grow_site: 0x6f2a_879a,
        count_arg: Some(0xc),
        arg_site: 0x6f2a_8796, // 容器头 this=ebx @0x6f2a8798
    },
    SsCtorContainerGrow {
        cap_head: 0x240,
        count_off: 0x244,
        base_off: 0x248,
        kind: "TSFixedArray<CTextFrame*>",
        tag_va: 0x6fb8_9db4,
        grow_fn: 0x6f2e_0440,
        grow_site: 0x6f2a_87e4,
        count_arg: Some(0xc),
        arg_site: 0x6f2a_87dc,
    },
];

/// +0x204 容器重复 grow 块（编译器输出形态）：实参 `push 0xc` @0x6f2a872d／
/// 容器头 `lea ecx,[esi+0x204]` @0x6f2a872f／grow `call FUN_6f2df7e0`
/// @0x6f2a8735。
pub const SS_CTOR_REGROW_BLOCK: (u32, u32, u32) = (0x6f2a_872d, 0x6f2a_872f, 0x6f2a_8735);

/// ctor grow 域 RTTI tag 六枚逐值（(VA, 字面)——E-0060 扩容族 join）。
pub const SS_CTOR_RTTI_TAGS: [(u32, &str); 6] = [
    (0x6fb7_b868, ".I"),
    (0x6fb8_9db4, ".?AV?$TSFixedArray@PAVCTextFrame@@@@"),
    (0x6fb7_d4e0, ".PAVCTextFrame@@"),
    (0x6fb8_9de4, ".PAVCModelFrame@@"),
    (0x6fb8_9e00, ".PAVCBackdropFrame@@"),
    (0x6fb8_9e20, ".?AV?$TSFixedArray@PAVCBackdropFrame@@@@"),
];

/// 每站 int 表清零对（(表基域, 组基 load 站, 清零 store 站) 五站——
/// `mov eax,[esi+表基]`→`mov [eax+ecx*4],0`，i=[ebp+8]；预编号环体内）。
pub const SS_CTOR_INT_TABLE_ZERO_PAIRS: [(u32, u32, u32); 5] = [
    (0x200, 0x6f2a_88f5, 0x6f2a_88fe),
    (0x20c, 0x6f2a_8905, 0x6f2a_890b),
    (0x218, 0x6f2a_8912, 0x6f2a_8918),
    (0x224, 0x6f2a_891f, 0x6f2a_8925),
    (0x230, 0x6f2a_892c, 0x6f2a_8932),
];

/// `FUN_6f2df630`（CBackdropFrame* 表 grow 体）基址写站
/// `mov [ebx+8],eax` @0x6f2df657——disp8 形通用机理第二证
/// （[`SS_DISP8_MISS_MECHANISM_JOIN`] 对合）。
pub const SS_GROW_CBACKDROP_BASE_WRITE_SITE: u32 = 0x6f2d_f657;

// ─────────────────────────────────────────────────────────────────────────────
// 十一、PlayerScoreData 站记录元素 ctor（FONT-EV3 面⑪；E-0060 布局 join）
// ─────────────────────────────────────────────────────────────────────────────

/// 站记录元素 ctor（`FUN_6f2a9390`，体界 [0x6f2a9390,0x6f2a9531)
/// **161B**，序言 `55 8b ec`，尾 `ret` @0x6f2a9530，尾 CC 填充至 0x6f2a9540
/// 次函数）＝站带 grow 逐槽构造体（[`SS_STATION_GROW_ELEM_CTOR_SITE`]）：
/// +0x00..+0x2c 十二 u32 清零→RCString@+0x30 空串→四 int 数组三元组
/// 预分配（站记录后续字段由建站方 [`SS_STATION_BUILDER_FN`] Loop2 后填——
/// 两窗闭合）。
pub const SS_RECORD_CTOR_FN: u32 = 0x6f2a_9390;
/// 元素 ctor 体长（161B）。
pub const SS_RECORD_CTOR_SPAN: u32 = 161;
/// 尾 CC 填充带端（0x6f2a9540＝次函数起）与尾 ret 站（@0x6f2a9530）。
pub const SS_RECORD_CTOR_CC_PAD_END: u32 = 0x6f2a_9540;
pub const SS_RECORD_CTOR_RET_SITE: u32 = 0x6f2a_9530;
/// 零初始化域带＝+0x00..+0x2c 十二 u32（0x30=12×4 机械核算）。
pub const SS_RECORD_ZERO_U32_COUNT: usize = 12;
/// RCString 成员偏移（== 布局表 [`SS_STATION_RECORD_LAYOUT`] +0x30 行 join）
/// 与三站：取址 `lea ecx,[edi+0x30]` @0x6f2a93b7→空头写
/// `mov [ecx],0x6f952f7c` @0x6f2a9417→空串构造 `call FUN_6f051310`
/// @0x6f2a9431（体单源 `crate::worldstart::F_6F051310` join
/// [`SS_RECORD_STR_CTOR_JOIN`]——FONT-EV2 站名串拷入原语同体）。
pub const SS_RECORD_STR_OFF: u32 = 0x30;
pub const SS_RECORD_STR_ADDR_SITE: u32 = 0x6f2a_93b7;
pub const SS_RECORD_STR_HEAD_WRITE_SITE: u32 = 0x6f2a_9417;
pub const SS_RECORD_STR_EMPTY_HEAD: u32 = 0x6f95_2f7c;
pub const SS_RECORD_STR_CTOR_SITE: u32 = 0x6f2a_9431;
pub const SS_RECORD_STR_CTOR_JOIN: bool = F_6F051310 == 0x6f05_1310;

/// 站记录四 int 数组三元组行（(used, cap, ptr) 域三元＋三站址——元素 ctor
/// 初始化序＝cap 写→容量分配→memset 清零；used 初值不在本面〔沿留〕）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SsRecordArrayTriple {
    /// used 计数域偏移（+0x3c/+0x48/+0x54/+0x60）。
    pub used_off: u32,
    /// 容量（4/5/6/6——E-0060「容量 4/5/6/6」逐值对合）。
    pub cap: u32,
    /// ptr 指针域偏移（+0x44/+0x50/+0x5c/+0x68＝布局表四行 join）。
    pub ptr_off: u32,
    /// cap 写站（`mov [edi+off],imm`）。
    pub cap_write_site: u32,
    /// 容量分配站（`call FUN_6f0e5c60`）。
    pub alloc_site: u32,
    /// 数组清零站（`call FUN_6f7716ba`＝memset(ptr,0,cap*4)）。
    pub memset_site: u32,
}

/// 容量分配体（`FUN_6f0e5c60`）与数组清零体（`FUN_6f7716ba`＝memset）。
pub const SS_RECORD_ARRAY_ALLOC_FN: u32 = 0x6f0e_5c60;
pub const SS_RECORD_ARRAY_MEMSET_FN: u32 = 0x6f77_16ba;

/// 四数组三元组全表（体序；cap 序列 4/5/6/6；ptr 四域与 FONT-EV2 站记录
/// 「+0x44 int[4]/+0x50 int[5]/+0x5c 值指针 int[5]/+0x68 int[6]」逐位对合
/// ——FONT-W2 机械对拍勘正闭合；三元组序精确化 used/cap/ptr）。
pub const SS_RECORD_ARRAY_TRIPLES: [SsRecordArrayTriple; 4] = [
    SsRecordArrayTriple {
        used_off: 0x3c,
        cap: 4,
        ptr_off: 0x44,
        cap_write_site: 0x6f2a_9455,
        alloc_site: 0x6f2a_9450,
        memset_site: 0x6f2a_9468,
    },
    SsRecordArrayTriple {
        used_off: 0x48,
        cap: 5,
        ptr_off: 0x50,
        cap_write_site: 0x6f2a_948f,
        alloc_site: 0x6f2a_948a,
        memset_site: 0x6f2a_94a2,
    },
    SsRecordArrayTriple {
        used_off: 0x54,
        cap: 6,
        ptr_off: 0x5c,
        cap_write_site: 0x6f2a_94c9,
        alloc_site: 0x6f2a_94c4,
        memset_site: 0x6f2a_94dc,
    },
    SsRecordArrayTriple {
        used_off: 0x60,
        cap: 6,
        ptr_off: 0x68,
        cap_write_site: 0x6f2a_9503,
        alloc_site: 0x6f2a_94fe,
        memset_site: 0x6f2a_9516,
    },
];

/// 元素 ctor 数组初始化行为模型（面⑪体级转录）：显式输入容量与分配原语，
/// 返回 (ptr, memset 字节数)——`ptr=alloc(cap)`、`memset 字节=cap×4`；
/// used 域初值不在本面（沿留）。与
/// [`SS_RECORD_ARRAY_TRIPLES`] 逐行应用即体序。
pub fn ss_station_record_array_init(cap: u32, alloc: impl Fn(u32) -> u32) -> (u32, u32) {
    (alloc(cap), cap * 4)
}
