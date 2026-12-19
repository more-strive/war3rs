//! E-0291 消费刀：flush 编排（事实①）、q2 walker 预算/六类分发（事实②）与
//! 批式装配链（事实③，`FUN_6f13a390` 全链机械转录——趟跳过环→首可见趟色算
//! 门→纹理通道/流装载体→段环发射→尾冲刷）的**消费端形状**（纯数据零 wgpu）。
//!
//! 证据契约（四段式）：
//! ① 定位：批式绘制路径 `FUN_6f13a390`（批可合分派 `FUN_6f13a140` 的批支，
//!    立即式 `FUN_6f13a180`〔E-0274 事实① asm 消费〕为对偶支）、q2 距离带
//!    walker `FUN_6f138210` 与 flush 薄编排 `FUN_6f139800` 的已证行为转录。
//! ② 证据锚：`docs/evidence/e0291.md` 事实①②③＋取证注记二（R225＝未决2
//!    闭合：四体 own-body 全 SEQ＋case5 直字段直呼定谳＋分派体真界勘正）；
//!    raw `evidence/raw/out-20261119002526-e0291b-walkers-hl1x.json`
//!    normalized_result（`FUN_6f138210` 1014B/`FUN_6f13a390` 1169B 伪码逐句
//!    ＝本模块向量母本）；色算复用 [`super::pass_color`]（E-0274 事实③）；
//!    比较器复用 [`super::q2_compare`]（FUN_6f1378d0）；批可合判复用
//!    [`super::batch_mergeable`]（FUN_6f13ac70，E-0274 事实④）；纹理通道
//!    装载体 `FUN_6f13ac00` 定谳=E-0234 事实⑥（纯纹理通道装载器——e0291
//!    「趟设置站」嫌疑撤销）＋E-0303 事实㊴ 逐层细体；设备三提交
//!    `FUN_6f0e3550/6f0e3640/6f0e3670`=E-0268 槽 27/29 族既档（引用）。
//! ③ 机械转录（raw 伪码逐句）：q2 预算 `min(DAT_6fbc6bbc, 10000)`→0x18 步
//!    记录指针表（4B 元素 qsort）→逐记录按记录[0]类型码 {0..5} 六 case
//!    分发＋每记录尾批态复位 `FUN_6f13a9b0`；批式链：材质对象 `param+0x38`
//!    →趟计数 `+0xc` 零早退→趟跳过环（帧字节 `[ctx+0x50]+[趟+0x1c]`，
//!    `piVar2 += 0xb` int 步；全不可见＝整体早退）→首可见趟色算
//!    `FUN_6f137bd0`（alpha 门 `local_8+3`）→`FUN_6f13ac00`+`FUN_6f138ee0`
//!    （首可见趟记录指针）→段环 {索引游标提交 `FUN_6f0e3550`→游标
//!    `+= count×2` 字节→逐段画全部可见趟 `FUN_6f13a830`→槽 29
//!    `FUN_6f0e3640`}→尾冲刷 `FUN_6f0e3670`。
//! ④ 显式未决：U1 q2 类型码 1..4 四体 own-body——**R225 已闭（e0291 取证
//!    注记二·全 SEQ 逐句机读）并于 2026-12-19 RENDER-Q2WIRE-W 消费**为静
//!    态面＋门语义（[`Q2_CASE_BODIES`]／case1 遍历域／case3 无段门；体级
//!    设备调用仍按 U5 计划步承载）；U2 kind5 间接深度——**R225 定谳＝记录
//!    +0xC 直字段函数指针直呼（间接深度 2 级内存 deref＝非虚表槽形）**，
//!    本刀已改承载（[`Q2DrawCase::Case5FieldFnCall`]；raw 伪码
//!    `(call)(rec[3])` 与档读形「vt+0xc 虚调」为被勘正读形，历史节原文
//!    不回改）；U3 引擎
//!    qsort 等键序未钉（不稳定排序）——产品稳定排序为确定性选择，非证据
//!    钉值；U4 段表条目 mode 域在本环不读（仅 count——mode 消费点=设备域
//!    槽 27 族既档）；U5 设备三提交以发射计划步承载，不做 GL 调用模拟。
//!
//! **读法精化（对 e0291.md 事实③ 一处标签，历史节原文不回改）**：档文
//! 「FUN_6f13ac00(索引流+趟*0x2c)」的基址标签经 raw 复读为**趟数组基
//! `[材质+0x10]+首可见趟×0x2c`（首可见趟记录指针）**——伪码 `iVar5` 在
//! 这两站之后才被重赋值为索引流基 `[渲染对象+0xe0]`（段环用）；同参传给
//! `FUN_6f138ee0`（与 E-0274 事实⑤「FUN_6f138ee0(趟记录)」一致）。
//!
//! **R225 读法精化（历史节原文不回改）**：e0291 事实② 档文「case5＝记录
//! 自身 vt+0xc 虚调」经臂四站机读勘正为**记录 +0xC 直字段函数指针直呼**
//! （`mov edx,[eax+0x14]／mov ecx,[eax+0x10]／mov eax,[eax+0xc]／call eax`
//! ＝间接深度 2 级内存 deref：表槽→记录、记录+0xC→函数指针；无 vt 载入
//! 二级 deref；e0265 档文「5=函数指针直呼」对合）。**量纲勘正（R225）**：
//! e0282「6f19dff0 2437B/6f198c00 382B」＝raw batch_decompile 伪码字符数
//! （R224「1014B/1169B」同约定）；[`Q2_CASE_BODIES`] 的字节数＝体内字节
//! ——两量纲零冲突。
//!
//! **R228 续笔（R227 沿留①②消费）**：case1 发射器遍历域升级为计划级
//! （[`q2_case1_walk_plan`]＋[`q2_case1_value_gate`] 奇偶门三值标志表）＋
//! case3 无段门升级为双臂计划（[`q2_case3_plan`]）；沿留③ case5 直呼步
//! 记录生产方（+0x10/+0x14 写方域）＝记录域窗未证，登记空洞零猜测不落。
//!
//! **R229 续笔（R228 沿留③消费＝类型 5 记录生产方域闭合承载）**：六域
//! 写齐生产体 [`FN_Q2_PROD_TYPE5`]（[`q2_type5_produce`] 计划）＋唯一宿主
//! 水层 pass [`FN_WATER_LAYER_PASS`]（[`water_layer_submission_plan`]：
//! [ctx+0x970]&0x10 门→层环倒计×cell 带→逐 cell 取世界位置→生产·键恒
//! [`WATER_LAYER_KEY`]）＋转发壳 [`FN_WATER_LAYER_SHELL`]（[cell+0x90]
//! →e0300 事实④既档）＝**类型 5 业务名＝水层提交记录**；四域登记路径
//! [`FN_Q2_APPEND`]（kinds 0..4 谱无 5）同段对合。**键符号性勘正（随刀
//! 联动 [`super::q2_compare`]）**：raw 伪码键域 `*(int *)`＝有符号升序
//! ——键 −100 下水层先于一般键提交（R6）；视距²逐站 xmm 舍入序不在本刀
//! 机读面＝显式入参沿留。
//!
//! **R231 续笔（带生命周期注记＝取证注记五消费·纯注记级零行为改动）**：
//! q1/q2 带身份 typed-free 标签定谳（q1＝COpaqueLayer 标签层记录带
//! [`Q1_RECORD_STRIDE`]＝0x14 步｜q2＝CTransparentObject 标签距离带
//! [`Q2_RECORD_STRIDE`]＝0x18 步）＋拆卸桩对（[`FN_Q1_BAND_DTOR_STUB`]
//! /[`FN_Q2_BAND_DTOR_STUB`]→Storm!#403 typed-free）＋stub 农场带盘点
//! （[`BAND_LIFE_STUB_FARM`]）＋登记链三源（atexit 三桩/池构造桩死码
//! 候选/惰性注册对＋宿主 [`FN_BAND_LAZY_HOST`]）＋五登记体 append 站序
//! （附加键栈参 [`Q2_APPEND_KEY_SOURCES`] 双参裁决/callee 全表
//! [`Q2_APPEND_CALLEES`]/caller 闭包 [`FN_SPRITE_SUBMIT_HOST`]）＋k0 繁路
//! q1 带生产方站级走查锚（[`Q1_PROD_SLOWPATH_STAS`]·对偶扩容族
//! [`FN_Q1_GROW_QUERY`]/[`FN_Q1_GROW_BAND`]）；[0x6fbc6bac] 角色定谳＝
//! q1 带计数（[`FLUSH_RESET_COUNTERS`] 注记升级）。验收入口＝
//! `evidence/summaries/render-q2band-ev2.txt`（B1–B6/C1–C8·479/479）。

use super::{batch_mergeable, pass_color, q2_compare, ColorEntry, PassFace, Q2Record, SegEntry};

// ─────────────────────────
// 事实① flush 薄编排（FUN_6f139800）
// ─────────────────────────

/// flush 薄编排（FUN_6f139800）：`FUN_6f13a9b0()` → q1 walker `FUN_6f1380a0`
/// → q2 walker `FUN_6f138210` → `FUN_6f13a9b0()` → 计数复位。六行体。
pub const FN_FLUSH: u32 = 0x6f13_9800;

/// 批间态复位（FUN_6f13a9b0；首调快照设备带＋逐槽 23 纹理层矩阵复位——
/// E-0274 事实④既档；本档事实①②两处复用：flush 首尾与 q2 逐记录尾）。
pub const FN_BATCH_STATE_RESET: u32 = 0x6f13_a9b0;

/// flush 计数复位对（事实①：`{DAT_6fbc6bac=0, DAT_6fbc6bbc=0}`——逐趟带/
/// 距离带计数；**R231 角色分工定谳＝[0x6fbc6bac]=q1 层记录带计数
/// [`Q1_BAND_COUNT`]·[0x6fbc6bbc]=q2 距离带计数 [`Q2_COUNT`]〔C6 复位链
/// 站级复钉 [`FLUSH_RESET_STA`]〕；复位站 byte 级 c705 形机读）。**
pub const FLUSH_RESET_COUNTERS: [u32; 2] = [0x6fbc_6bac, 0x6fbc_6bbc];

/// flush 帧驱动三站（事实① callers；raw procedure_callers 直录）。
pub const FLUSH_CALLERS: [u32; 3] = [0x6f1c_2c70, 0x6f36_81c0, 0x6f73_7690];

// ─────────────────────────
// 事实② q2 距离带 walker（FUN_6f138210）
// ─────────────────────────

/// q2 walker（FUN_6f138210）：预算截断→指针表→qsort→六 case 分发。
pub const FN_Q2_WALKER: u32 = 0x6f13_8210;

/// q2 比较器锚（FUN_6f1378d0＝键 `[obj+0x120]` 升序＋同键视距²升序；
/// 实现复用 [`super::q2_compare`]）。
pub const FN_Q2_CMP: u32 = 0x6f13_78d0;

/// 预算上限（伪码 `uVar3 = 10000; if (DAT_6fbc6bbc < 10000) …`）。
pub const Q2_BUDGET_MAX: usize = 10000;

/// q2 记录步长（0x18 步 {+0 型,+4 键,+8 视距²,+0xc 对象}——E-0274 事实④
/// `FUN_6f137af0` 同形）。
pub const Q2_RECORD_STRIDE: usize = 0x18;

/// 指针表基（伪码 `&DAT_6fbd0828`；4B 元素 qsort——表存记录指针）。
pub const Q2_TABLE_BASE: u32 = 0x6fbd_0828;
/// q2 记录数组基（伪码 `DAT_6fbc6bc0`；表元素=基+i×[`Q2_RECORD_STRIDE`]）。
pub const Q2_RECORD_BASE: u32 = 0x6fbc_6bc0;
/// 预算快照域（伪码 `DAT_6fbc6ba4 = uVar3`；walk 计数读此快照）。
pub const Q2_SAVED_BUDGET: u32 = 0x6fbc_6ba4;
/// q2 计数域（伪码 `DAT_6fbc6bbc`＝预算源）。
pub const Q2_COUNT: u32 = 0x6fbc_6bbc;

/// case0 分发体（E-0274 case0 已证——e0291 事实②；own-body＝E-0274 域，
/// R225 对合级复钉 89B/34 ret_cc7·见 [`Q2_CASE_BODIES`]）。
pub const FN_Q2_CASE0: u32 = 0x6f13_a0e0;
/// case1 分发体＝发射器遍历门体（R225 own-body 63B/26 ret_cc1）。
pub const FN_Q2_CASE1: u32 = 0x6f19_8c00;
/// case2 分发体＝实例装配/前态准备体（R225 own-body 469B/109 ret_cc11；
/// 设备状态族 14 calls＋1.0f 常量池九站——[`Q2_CASE2_*`] 常量组）。
pub const FN_Q2_CASE2: u32 = 0x6f19_dff0;
/// case3 分发体＝可见性缓存/粒子带提交体（R225 own-body 316B/100 ret_cc4；
/// 双 ret 臂＝无段返 0——[`Q2_CASE3_NOSEG_OFFS`]）。
pub const FN_Q2_CASE3: u32 = 0x6f19_bc20;
/// case4 分发体＝包装臂体（R225 own-body 40B/18 jmp_tail_cc8；对象字段
/// 指针直呼＋尾跳＝case5 同族形）。
pub const FN_Q2_CASE4: u32 = 0x6f13_a0b0;
/// 类型 1..4 记录 +0xC＝this（R225 分域机读——同偏移异布局按类型码分域；
/// 业务名沿留 R225 沿留②）。
pub const Q2_REC_THIS_OFF: u32 = 0xc;
/// 类型 5 记录 +0xC＝函数指针（直字段两级 deref 末级——U2 定谳）。
pub const Q2_CASE5_FN_OFF: u32 = 0xc;
/// 类型 5 记录 +0x10＝ecx 参（寄存器传参无栈参）。
pub const Q2_CASE5_ARG_ECX_OFF: u32 = 0x10;
/// 类型 5 记录 +0x14＝edx 参。
pub const Q2_CASE5_ARG_EDX_OFF: u32 = 0x14;

/// q2 记录类型码→分发族（事实②六 case；>5 不在 switch＝不分发返回 None）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Q2DrawCase {
    /// case0 → `FUN_6f13a0e0`（E-0274 case0 已证；R225 对合级复钉）。
    Case0,
    /// case1 → `FUN_6f198c00`＝发射器遍历门体（R225 own-body）。
    Case1,
    /// case2 → `FUN_6f19dff0`＝实例装配/前态准备体（R225 own-body）。
    Case2,
    /// case3 → `FUN_6f19bc20`＝可见性缓存/粒子带提交体（R225 own-body）。
    Case3,
    /// case4 → `FUN_6f13a0b0`＝包装臂体（R225 own-body）。
    Case4,
    /// case5 → **记录 +0xC 直字段函数指针直呼**（R225 U2 定谳＝间接深度
    /// 2 级内存 deref·非虚表槽形——记录布局 [`Q2_CASE5_FN_OFF`] 族；
    /// 档读形「vt+0xc 虚调」为被勘正读形）。
    Case5FieldFnCall,
}

impl Q2DrawCase {
    /// 分发体锚（case5 为虚调无体锚，返回 None）。
    pub fn fn_anchor(self) -> Option<u32> {
        match self {
            Q2DrawCase::Case0 => Some(FN_Q2_CASE0),
            Q2DrawCase::Case1 => Some(FN_Q2_CASE1),
            Q2DrawCase::Case2 => Some(FN_Q2_CASE2),
            Q2DrawCase::Case3 => Some(FN_Q2_CASE3),
            Q2DrawCase::Case4 => Some(FN_Q2_CASE4),
            Q2DrawCase::Case5FieldFnCall => None,
        }
    }
}

/// 类型码分发（伪码 switch 直转录：{0..5} 六臂；默认臂不存在⇒越界 None）。
pub fn q2_dispatch(kind: u32) -> Option<Q2DrawCase> {
    match kind {
        0 => Some(Q2DrawCase::Case0),
        1 => Some(Q2DrawCase::Case1),
        2 => Some(Q2DrawCase::Case2),
        3 => Some(Q2DrawCase::Case3),
        4 => Some(Q2DrawCase::Case4),
        5 => Some(Q2DrawCase::Case5FieldFnCall),
        _ => None,
    }
}

/// 预算截断（伪码 `uVar3 = min(DAT_6fbc6bbc, 10000)`）。
pub fn q2_budget(total: usize) -> usize {
    total.min(Q2_BUDGET_MAX)
}

/// q2 walk 单步（引擎每步尾调批态复位 [`FN_BATCH_STATE_RESET`]＝事实②
/// 「每记录尾」，**与类型码无关恒调**——伪码 switch 无 default 但复位在
/// switch 之外；复位语义由调用方在逐步消费时施加，计划不重复承载）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Q2WalkStep {
    /// 记录在入参切片中的下标（预算截断后的存活者）。
    pub record_index: usize,
    /// 记录[0] 类型码分发目标；类型码 >5 → None（switch 无 default＝
    /// 不分发，但复位尾照常——见上）。
    pub case: Option<Q2DrawCase>,
}

/// q2 walker 计划（伪码序直转录）：预算截断（[`q2_budget`]，先于排序——
/// 引擎先建截断表再 qsort）→按 [`super::q2_compare`] 排序→逐记录分发。
/// 等键序=U3（产品稳定排序为确定性选择）。
pub fn q2_walk_plan(records: &[Q2Record]) -> Vec<Q2WalkStep> {
    let budget = q2_budget(records.len());
    let mut order: Vec<usize> = (0..budget).collect();
    order.sort_by(|&a, &b| q2_compare(&records[a], &records[b]));
    order
        .into_iter()
        .map(|i| Q2WalkStep {
            record_index: i,
            case: q2_dispatch(records[i].kind),
        })
        .collect()
}

// ─────────────────────────
// R225 消费：分派体真界/六臂跳表/case5 直呼定谳/四体静态面（取证注记二）
// ─────────────────────────

/// q2 分派体真界（R225 勘正：`[0x6f138210,0x6f1382cd)`＝189B/56 条·唯一
/// ret @0x6f1382cc·jcc_max=0x6f1382cb<ret＝真尾机械判据；recon hit_cc@217B
/// ＝吞跳表伪界〔lesson 144 吞表过尾形〕勘正）。
pub const Q2_WALKER_EXTENT: (u32, u32) = (0x6f13_8210, 0x6f13_82cd);
/// 分派体唯一 ret 站（真尾机械判据锚）。
pub const Q2_WALKER_RET_STA: u32 = 0x6f13_82cc;
/// 类型码越界门站（`cmp ecx,5`@0x6f13826d→ja 共享尾——越界码不分发）。
pub const Q2_DISPATCH_CMP_STA: u32 = 0x6f13_826d;
/// 越界共享尾站（ja 靶：`xor ecx,ecx`＋call 批态复位＝「switch 外恒调」
/// 对合）。
pub const Q2_DISPATCH_OOR_TAIL_STA: u32 = 0x6f13_82bb;
/// 六臂跳表基（`jmp dword ptr [ecx*4+0x6f1382d0]`；表带 24B＝真界外数据带
/// ——表后 8×cc＋次函序言 @0x6f1382f0）。
pub const Q2_JUMP_TABLE_BASE: u32 = 0x6f13_82d0;
/// 六臂站址（表带 24B `[0x6f1382d0,0x6f1382e8)` 机读序·全落体内区间；
/// case0..4 臂内各一 E8 站、case5 臂＝四站 FFD0 直呼）。
pub const Q2_JUMP_TABLE_ARMS: [u32; 6] = [
    0x6f13_8279,
    0x6f13_8288,
    0x6f13_8292,
    0x6f13_829c,
    0x6f13_82a6,
    0x6f13_82b0,
];
/// qsort IAT 槽（R225 名定谳＝Hint/Name hint 0x0704 name=qsort；四栈参
/// {表基 [`Q2_TABLE_BASE`], 4B 元素, 比较器 [`FN_Q2_CMP`], n}）。
pub const FN_QSORT_IAT: u32 = 0x6f94_e42c;
/// 分派体唯一 caller 站（∈`FUN_6f139800`＝事实① flush 链；census E8 恰 1）。
pub const Q2_WALKER_CALLER_STA: u32 = 0x6f13_980f;

/// q2 登记带体（FUN_6f139620）：case1 逐合格记录调用体；兼四 case 二级
/// caller 站宿主（0x6f139664/692/b2/d2/f9∈体——容纳性沿 e0282 全尸既档；
/// e0282 附加列表 {+0xdc→case1,+0xe8→case2,+0xf4→case3,可见清单→case4}
/// 对合）。
pub const FN_Q2_REGISTER_BAND: u32 = 0x6f13_9620;

/// 分发体尾形态（R225 机读）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Q2CaseTail {
    /// 体内 ret 收尾（case0..3）。
    Ret,
    /// 尾跳出体（case4：尾跳 0x6f04f1a0 释放原语＝R223/R221 既档·引用即闭）。
    JmpTail,
}

/// q2 分发体 own-body 静态面（R225 全 SEQ 机读；caller 站表＝IDX8——首站
/// ＝分派臂内站、次站＝登记带体 [`FN_Q2_REGISTER_BAND`] 内站〔case2 多第
/// 三站 0x6f7469f2 外域站·业务名沿留〕）。体级设备调用承载仍按 U5。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Q2CaseBody {
    /// 体入口（=分发体锚）。
    pub entry: u32,
    /// 真界 `[entry, end)`（R225 真尾机械判据勘正后）。
    pub extent: (u32, u32),
    /// 指令条数。
    pub insns: usize,
    /// 尾形态。
    pub tail: Q2CaseTail,
    /// caller 站表（IDX8 机读序·升序）。
    pub callers: &'static [u32],
}

/// case0..4 五体静态面（case5 无体＝臂四站直呼，见 [`Q2_CASE5_ARM_STA`]；
/// 字节数量纲＝体内字节，非伪码字符数——模块头量纲勘正）。
pub const Q2_CASE_BODIES: [Q2CaseBody; 5] = [
    Q2CaseBody {
        entry: FN_Q2_CASE0,
        extent: (0x6f13_a0e0, 0x6f13_a139),
        insns: 34,
        tail: Q2CaseTail::Ret,
        callers: &[0x6f13_8281, 0x6f13_9664],
    },
    Q2CaseBody {
        entry: FN_Q2_CASE1,
        extent: (0x6f19_8c00, 0x6f19_8c3f),
        insns: 26,
        tail: Q2CaseTail::Ret,
        callers: &[0x6f13_828b, 0x6f13_9692],
    },
    Q2CaseBody {
        entry: FN_Q2_CASE2,
        extent: (0x6f19_dff0, 0x6f19_e1c5),
        insns: 109,
        tail: Q2CaseTail::Ret,
        callers: &[0x6f13_8295, 0x6f13_96b2, 0x6f74_69f2],
    },
    Q2CaseBody {
        entry: FN_Q2_CASE3,
        extent: (0x6f19_bc20, 0x6f19_bd5c),
        insns: 100,
        tail: Q2CaseTail::Ret,
        callers: &[0x6f13_829f, 0x6f13_96d2],
    },
    Q2CaseBody {
        entry: FN_Q2_CASE4,
        extent: (0x6f13_a0b0, 0x6f13_a0d8),
        insns: 18,
        tail: Q2CaseTail::JmpTail,
        callers: &[0x6f13_82a9, 0x6f13_96f9],
    },
];

/// case0 臂内 call 站（分派臂 0；caller 站总表首站）。
pub const Q2_CASE0_ARM_CALL_STA: u32 = 0x6f13_8281;
/// case0 臂前奏读形偏移（R225 机读·**E-0274 消费形对合候选·归属其域**）：
/// `mov ecx,[eax+0xc]→mov edx,ecx→mov ecx,[ecx+0x14]→call`＝this=[对象+0x14]
/// ·edx=对象（对象=记录+0xC）。
pub const Q2_CASE0_THIS_FROM_OFF: u32 = 0x14;

/// case5 臂站（跳表臂 5＝四站 FFD0 直呼形：`mov edx,[eax+0x14]／mov ecx,
/// [eax+0x10]／mov eax,[eax+0xc]／call eax`——U2 定谳载体）。
pub const Q2_CASE5_ARM_STA: u32 = 0x6f13_82b0;
/// case5 臂内 `call eax` 站（0x6f1382b9）。
pub const Q2_CASE5_ARM_CALL_STA: u32 = 0x6f13_82b9;

/// 记录布局分域（R225 机读形——同偏移异布局按类型码分域）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Q2RecordLayout {
    /// 类型 1..4：记录 +0xC＝this（[`Q2_REC_THIS_OFF`]）。
    ThisAtC,
    /// 类型 5：记录 {+0xC 函数指针, +0x10 ecx 参, +0x14 edx 参}
    /// （[`Q2_CASE5_FN_OFF`] 族·寄存器传参无栈参）。
    FieldFnCall,
}

/// 类型码→记录布局（见 [`Q2RecordLayout`]）：类型 0 与越界码不在 R225 面
/// （case0=E-0274 域·臂前奏读形对合候选）→None。
pub fn q2_record_layout(kind: u32) -> Option<Q2RecordLayout> {
    match kind {
        1..=4 => Some(Q2RecordLayout::ThisAtC),
        5 => Some(Q2RecordLayout::FieldFnCall),
        _ => None,
    }
}

/// case1 发射器遍历域（R225 SEQ 机读：this 对象上 [this+0x50] 计数门→
/// [this+0x48] 索引带→[this+0x38] 基×0x28 步→ucomiss+lahf+test ah,0x44
/// 奇偶门=float!=0→记录+0x24→逐合格记录 call [`FN_Q2_REGISTER_BAND`]）。
pub const Q2_CASE1_EMIT_COUNT_OFF: u32 = 0x50;
/// case1 发射器索引带域。
pub const Q2_CASE1_EMIT_INDEX_OFF: u32 = 0x48;
/// case1 发射器基域。
pub const Q2_CASE1_EMIT_BASE_OFF: u32 = 0x38;
/// case1 发射器记录步长。
pub const Q2_CASE1_EMIT_STRIDE: usize = 0x28;
/// case1 记录内载入域（合格记录 +0x24）。
pub const Q2_CASE1_REC_FIELD_OFF: u32 = 0x24;
/// case1 唯一 call 站（0x6f198c2e→[`FN_Q2_REGISTER_BAND`]）。
pub const Q2_CASE1_CALL_STA: u32 = 0x6f19_8c2e;

/// case2 1.0f 常量池锚（.rdata dword 0x3f800000 机读；体九站消费形）。
pub const Q2_CASE2_ONES_FLOAT_POOL: u32 = 0x6f95_ac20;
/// case2 一次门旗域（[0x6fbe3fe8]×2 站）。
pub const Q2_CASE2_ONCE_GATE_FLAG: u32 = 0x6fbe_3fe8;
/// case2 xmmword 全局带三域（12 浮点写入面）。
pub const Q2_CASE2_XMMWORD_BAND: [u32; 3] = [0x6fbe_3fb8, 0x6fbe_3fc8, 0x6fbe_3fd8];
/// case2 装配/前态两站 {站址→靶}（0x6f1aa2b0@0x6f19e0eb／0x6f19ebf0@
/// 0x6f19e191；业务名沿留）。
pub const Q2_CASE2_ANCHOR_STATIONS: [(u32, u32); 2] =
    [(0x6f19_e0eb, 0x6f1a_a2b0), (0x6f19_e191, 0x6f19_ebf0)];
/// case2 设备状态族九站（e0235 设备族 join；记载组序·非逐站时序钉）。
pub const Q2_CASE2_CALL_FAMILY: [u32; 9] = [
    0x6f0e_3ad0,
    0x6f0e_3a00,
    0x6f0e_39e0,
    0x6f0e_39e0,
    0x6f0e_3970,
    0x6f0e_3970,
    0x6f0e_38e0,
    0x6f0e_38d0,
    0x6f0e_34b0,
];
/// case2 记载孤站三靶（0x6f0a3d80＝一次门；余两靶业务名沿留）。
pub const Q2_CASE2_CALL_SINGLES: [u32; 3] = [0x6f0a_3d80, 0x6f0e_3580, 0x6f0e_3660];

/// case3 无段早退门域（[this+0x10]==[this+0x14]→早退臂 xor eax,eax 返 0
/// ＝零提交；主臂 mov eax,1 返 1。业务名沿留 R225 沿留②）。
pub const Q2_CASE3_NOSEG_OFFS: (u32, u32) = (0x10, 0x14);
/// case3 双 ret 站 {主臂, 早退臂}（0x6f19bd55／0x6f19bd5b）。
pub const Q2_CASE3_RET_STAS: [u32; 2] = [0x6f19_bd55, 0x6f19_bd5b];
/// case3 十四站靶集（E-0268 槽 27/28/29 族既档引用面；记载组序·×2/×3
/// 原位展开·非逐站时序钉）。
pub const Q2_CASE3_CALL_FAMILY: [u32; 14] = [
    0x6f0e_38e0,
    0x6f0e_38d0,
    0x6f0e_35b0,
    0x6f0e_3550,
    0x6f0e_3540,
    0x6f0e_3640,
    0x6f0e_36d0,
    0x6f0e_36d0,
    0x6f0e_3710,
    0x6f0e_3710,
    0x6f0e_3710,
    0x6f0e_34b0,
    0x6f0e_36c0,
    0x6f0e_3670,
];

/// case4 首段直呼站（0x6f13a0ba→0x6f04f200）。
pub const Q2_CASE4_CALL_STA: u32 = 0x6f13_a0ba;
/// case4 对象域：首呼 this 载入域（`[ebx+0x1c]→call 0x6f04f200`）。
pub const Q2_CASE4_OBJ_CALLTHIS_OFF: u32 = 0x1c;
/// case4 对象域：栈参载入域（`push [ebx+0x18]`）。
pub const Q2_CASE4_OBJ_PUSHARG_OFF: u32 = 0x18;
/// case4 对象域：字段函数指针域（esi=[ebx+0xc]＝case5 同族直呼形）。
pub const Q2_CASE4_OBJ_FNPTR_OFF: u32 = 0xc;
/// case4 尾跳原语（0x6f04f1a0＝R223/R221 既档·引用即闭）。
pub const FN_Q2_CASE4_TAIL_PRIM: u32 = 0x6f04_f1a0;

// ─────────────────────────
// R228 续笔：case1 发射器遍历计划＋case3 双臂计划（R227 沿留①②消费；
// 母本=取证注记二 SEQ 机读＋R225 摘要 R2/R4 逐条）
// ─────────────────────────

/// case1 发射器记录消费域（0x28 步记录的两读点；其余域不在 SEQ 读数面，
/// 业务名沿留 R225 沿留②）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Q2Case1EmitterRecord {
    /// 记录头 dword 按门值 f32 读（SEQ `movss xmm0,[基+索引×0x28]`＝
    /// ucomiss 操作数；机读形 `lea ecx,[eax+eax*4]`＋`[edx+ecx*8]`＝
    /// 基+索引×5×8＝索引×0x28）。
    pub gate_value: f32,
    /// 记录 +0x24＝登记柄（SEQ `mov ecx,[基+索引×0x28+0x24]`→call 时
    /// ecx＝登记带体 thiscall this）。
    pub register_handle: u32,
}

/// case1 记录头 float 门（SEQ `ucomiss xmm0,0.0`＋`lahf`＋`test ah,0x44`
/// ＋`jnp 跳过`——奇偶门=popcount 技巧机读；标志表：非零→ah&0x44=0x00
/// （popcount 0 偶）→test 后 PF=1→jnp 跳过调用；零→0x40（奇）→PF=0→
/// call；NaN→0x04（奇）→PF=0→call。即**零值/NaN→登记、非零→跳过**）。
pub fn q2_case1_value_gate(v: f32) -> bool {
    v == 0.0 || v.is_nan()
}

/// case1 逐合格记录发射步（引擎 `mov ecx,[rec+0x24]→call 0x6f139620`
/// ＝[`FN_Q2_REGISTER_BAND`]）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Q2Case1EmissionStep {
    /// 索引带序（SEQ `esi`，0..count）。
    pub band_pos: usize,
    /// 索引值（SEQ `[edi+0x48]` 带 dword 元素＝记录带下标）。
    pub emitter_index: u32,
    /// 记录 +0x24 域值（登记带体 thiscall this）。
    pub register_handle: u32,
}

/// case1 发射器遍历计划（FUN_6f198c00 SEQ 直转录）：esi 0..count 逐
/// 索引带元素→记录＝基+索引×0x28（[`Q2_CASE1_EMIT_STRIDE`]）→门
/// （[`q2_case1_value_gate`]）过→发射步。
///
/// 承载注记：引擎环头（0x6f198c10）**每轮重读** `[this+0x50]` 计数/
/// `[this+0x48]` 索引带基/`[this+0x38]` 记录带基三域（callee 可改）——
/// 计划以调用方快照承载，动态改域＝运行期面（沿留）；索引/记录越界＝
/// 引擎裸读域，产品侧断言承载调用方契约（同 [`first_visible_trip`]
/// G 风格）。count 门（SEQ 入口 `jbe`＋尾 `jb`＝恰 count 次）。
pub fn q2_case1_walk_plan(
    index_band: &[u32],
    records: &[Q2Case1EmitterRecord],
    count: usize,
) -> Vec<Q2Case1EmissionStep> {
    let mut steps = Vec::new();
    for band_pos in 0..count {
        let &emitter_index = index_band
            .get(band_pos)
            .expect("索引带越界（[this+0x48]+esi×4·引擎裸读域）");
        let rec = records
            .get(emitter_index as usize)
            .expect("记录带越界（[this+0x38]+索引×0x28·引擎裸读域）");
        if q2_case1_value_gate(rec.gate_value) {
            steps.push(Q2Case1EmissionStep {
                band_pos,
                emitter_index,
                register_handle: rec.register_handle,
            });
        }
    }
    steps
}

/// case3 双臂计划（FUN_6f19bc20 双 ret 臂承载；域业务名沿留 R225 沿留②
/// ——[this+0x10]/[this+0x14] 偏移机读 [`Q2_CASE3_NOSEG_OFFS`]）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Q2Case3Plan {
    /// 无段（[+0x14]==[+0x10]）→早退臂 `xor eax,eax` 返 0＝零提交
    /// （ret 站 [`Q2_CASE3_RET_STAS`][1]；体级 14 站提交不触＝U5）。
    NoSegment,
    /// 有段→主臂 `mov eax,1` 返 1（ret 站 [`Q2_CASE3_RET_STAS`][0]；
    /// 体级 14 站提交=计划步承载 [`Q2_CASE3_CALL_FAMILY`]）。
    Submit,
}

/// case3 门分派（SEQ 双 ret 臂：==→早退 0／≠→主臂 1）。
pub fn q2_case3_plan(field_10: u32, field_14: u32) -> Q2Case3Plan {
    if field_10 == field_14 {
        Q2Case3Plan::NoSegment
    } else {
        Q2Case3Plan::Submit
    }
}

// ─────────────────────────
// R229 续笔：类型 5 记录生产方域（取证注记三消费＝R228 沿留③闭合；
// 母本=取证注记三＋摘要 render-q2rec-prod-ev.txt R1–R9 机读逐条）
// ─────────────────────────

/// 距离带追加体（FUN_6f137af0＝类型 0..4 四域登记路径 own-body 全形；
/// thiscall {ecx=节点·edx=kind} 栈 {世界位置 vec3·键}——四域写齐
/// {+0=kind(edx 参·edi 载)·+4=键(eax)·+8=视距²(xmm2)·+0xC=节点(ebx)}；
/// **+0x10/+0x14 零写站负断言**＝kinds 0..4 只占四 dword（e0303「每件
/// {+0=0}」读法精化＝+0 源 edx 参·kind 由登记体定谳））。
pub const FN_Q2_APPEND: u32 = 0x6f13_7af0;
/// 追加体真界 `[entry,end)`（192B/57·ret_true_pad＝ret 8@[`Q2_APPEND_RET_STA`]）。
pub const Q2_APPEND_EXTENT: (u32, u32) = (0x6f13_7af0, 0x6f13_7bb0);
/// 追加体唯一 ret 站（ret 8＝2 栈参清栈·真尾机械判据锚）。
pub const Q2_APPEND_RET_STA: u32 = 0x6f13_7bad;
/// 追加体锚：带容量域（0x6fbc6bb8；锚四元组另两员＝计数 [`Q2_COUNT`]·
/// 带基 [`Q2_RECORD_BASE`] 既档同员复用）。
pub const Q2_BAND_CAPACITY: u32 = 0x6fbc_6bb8;
/// 追加体锚：带粒度域（0x6fbc6bc4）。
pub const Q2_BAND_GRANULARITY: u32 = 0x6fbc_6bc4;
/// 追加体视点三 abs（|pos−视点|² xmm 机算被减域；{bd8,bdc,be0}——prod
/// 同面 xmm 机算，R4 未复述视点 abs＝计划以显式入参承载）。
pub const Q2_VIEWPOINT: [u32; 3] = [0x6fbc_6bd8, 0x6fbc_6bdc, 0x6fbc_6be0];
/// 扩容支：粒度查询体（af0/prod 共用——R4「扩容支复用」）。
pub const FN_Q2_GROW_QUERY: u32 = 0x6f13_7870;
/// 扩容支：扩带体（同共用）。
pub const FN_Q2_GROW_BAND: u32 = 0x6f13_a020;
/// 追加体 caller census（E8 恰 5 站·E9/dw 全零＝R2；e0303 既档逐位对合）。
pub const Q2_APPEND_CALLERS: [u32; 5] = [
    0x6f13_749f,
    0x6f13_7524,
    0x6f13_75a1,
    0x6f13_7637,
    0x6f13_77f1,
];
/// 五登记体 kind 源站 {站址, kind}（站级机读＝谱 {0,1,2,3,4}·**无 5**——
/// 类型 5 走独立生产体 [`FN_Q2_PROD_TYPE5`]；宿主体 {0x6f1375c0 k0 兼 q1
/// 域·0x6f137540 k1·0x6f1374c0 k2·0x6f137790 k3·0x6f137460 k4}，子对象带
/// 业务名＝Q2BAND 域窗沿留〔另窗面不碰〕）。
pub const Q2_APPEND_KIND_SOURCES: [(u32, u32); 5] = [
    (0x6f13_7633, 0), // xor edx,edx ∈0x6f1375c0（457B/143 兼 q1 域）
    (0x6f13_759a, 1), // mov edx,1 ∈0x6f137540（124B/43）
    (0x6f13_751e, 2), // mov edx,2 ∈0x6f1374c0（127B/44）
    (0x6f13_77ea, 3), // mov edx,3 ∈0x6f137790（127B/43）
    (0x6f13_7498, 4), // mov edx,4 ∈0x6f137460（82B/35·0x24 步子对象环）
];

/// 类型 5 记录生产体（FUN_6f1390c0＝业务名水层提交记录的生产方；thiscall
/// {ecx=世界位置块·edx=键〔[ebp−4] 中转→[+4]〕} 栈 {fn·ecx 参·edx 参}）。
pub const FN_Q2_PROD_TYPE5: u32 = 0x6f13_90c0;
/// 生产体真界 `[entry,end)`（204B/61·ret_cc4＝ret 0xc@[`Q2_PROD_TYPE5_RET_STA`]）。
pub const Q2_PROD_TYPE5_EXTENT: (u32, u32) = (0x6f13_90c0, 0x6f13_918c);
/// 生产体唯一 ret 站（ret 0xc＝3 栈参清栈）。
pub const Q2_PROD_TYPE5_RET_STA: u32 = 0x6f13_9189;
/// 生产体键中转站（edx=键→[ebp−4]@0x6f1390cb→[+4] 写站出站）。
pub const Q2_PROD_KEY_STAGING_STA: u32 = 0x6f13_90cb;
/// 生产体键写站（+4；中转出站@0x6f139124）。
pub const Q2_PROD_KEY_WRITE_STA: u32 = 0x6f13_9124;
/// 生产体六域写站 {偏移, 站址}（+0=5 imm 硬编码·+8=xmm2 视距²·+0xC=fn·
/// +0x10=ecx 参·+0x14=edx 参；+4=[`Q2_PROD_KEY_WRITE_STA`] 单独钉——
/// 六域集＝R225 case5 消费面 {+0xC fn,+0x10,+0x14} 逐域闭环）。
pub const Q2_PROD_TYPE5_WRITE_STAS: [(u32, u32); 5] = [
    (0x00, 0x6f13_916b),
    (0x08, 0x6f13_9180),
    (0x0c, 0x6f13_9155),
    (0x10, 0x6f13_9160),
    (0x14, 0x6f13_9176),
];
/// 生产体唯一 caller 站（∈水层 pass [`FN_WATER_LAYER_PASS`]；E8 恰 1·
/// E9/dw 全零＝R5）。
pub const Q2_PROD_TYPE5_CALLER_STA: u32 = 0x6f71_40ba;

/// 水层 pass（FUN_6f714040＝生产体唯一宿主；业务名＝水层提交 pass——
/// e0268 pass 分派 case7=水体既档 join）。
pub const FN_WATER_LAYER_PASS: u32 = 0x6f71_4040;
/// 水层 pass 真界 `[entry,end)`（161B/55·ret_cc15——ret 站不在本刀机读面）。
pub const WATER_LAYER_PASS_EXTENT: (u32, u32) = (0x6f71_4040, 0x6f71_40e1);
/// 水层 pass 旗门站（[ecx+0x970]&0x10@0x6f714049；e0268 ctx+0x970 旗既档）。
pub const WATER_LAYER_GATE_STA: u32 = 0x6f71_4049;
/// 水层 pass 引擎域：层计域（ebx+0x30c；层环自该计−1 倒计·js 退）。
pub const WATER_LAYER_COUNT_OFF: u32 = 0x30c;
/// 水层 pass 引擎域：cell 计数域（ebx+0x110；e0268 tile 地面 pass 同对域）。
pub const WATER_LAYER_CELL_COUNT_OFF: u32 = 0x110;
/// 水层 pass 引擎域：cell 指针数组域（ebx+0x114；同对域既档）。
pub const WATER_LAYER_CELL_TABLE_OFF: u32 = 0x114;
/// 逐 cell 取世界位置体（FUN_6f726500；e0300 水体提交经此读球心既档 join）。
pub const FN_CELL_WORLD_POS: u32 = 0x6f72_6500;
/// 取世界位置站（@0x6f7140a4）。
pub const WATER_LAYER_GETPOS_STA: u32 = 0x6f71_40a4;
/// 水层键站（edx=0xffffff9c@0x6f7140ac）。
pub const WATER_LAYER_KEY_STA: u32 = 0x6f71_40ac;
/// 水层键（0xffffff9c＝**有符号读 −100**——键域按 [`super::q2_compare`]
/// 有符号升序 ⇒ 水层先于一般键提交〔R6；raw e0274d 伪码 `*(int *)` 机读〕）。
pub const WATER_LAYER_KEY: u32 = 0xffff_ff9c;
/// fn 常量 push 站（0x6f743b20@0x6f7140b5）。
pub const WATER_LAYER_FN_PUSH_STA: u32 = 0x6f71_40b5;

/// 水层转发壳（FUN_6f743b20＝类型 5 记录 +0xC 直字段直呼靶；14B/5 条
/// {push edx·push ecx·mov ecx,[ecx+0x90]·call 0x6f737960·ret}——cell→
/// 水面实例改载 this 后内呼）。
pub const FN_WATER_LAYER_SHELL: u32 = 0x6f74_3b20;
/// 转发壳真界 `[entry,end)`（14B/5 条）。
pub const WATER_LAYER_SHELL_EXTENT: (u32, u32) = (0x6f74_3b20, 0x6f74_3b2e);
/// 水面实例域（转发壳 this 改载＝[cell+0x90]）。
pub const WATER_CELL_WATER_INSTANCE_OFF: u32 = 0x90;
/// 转发壳内呼靶（FUN_6f737960＝e0300 事实④「层环单层绘制」既档·
/// E-0298 X 层表渲染消费站）。
pub const FN_WATER_LAYER_DRAW: u32 = 0x6f73_7960;

/// 带基 abs 引用 census（0x6fbc6bc0 恰 4 站＝R9：af0 写侧 0x6f137b86·
/// walker 读侧 0x6f138212〔R225 既档〕·prod 写侧 0x6f139112·0x6f9449b0
/// 非对齐域读站〔cc 环绕 stub 形·沿留＝Q2BAND 域窗另窗面〕）。
pub const Q2_RECORD_BASE_REFS: [u32; 4] = [0x6f13_7b86, 0x6f13_8212, 0x6f13_9112, 0x6f94_49b0];

/// 类型 5 记录布局（六域·R229 六域写齐＝R225 case5 消费面逐域闭环）。
/// 0x18 步全幅——kinds 0..4 四域面 +0x10/+0x14 零写站，类型 5 恰填满
/// [`Q2_RECORD_STRIDE`]。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Q2Type5Record {
    /// +0x00＝5（imm 硬编码@[`Q2_PROD_TYPE5_WRITE_STAS`]）。
    pub kind: u32,
    /// +0x04＝键（生产体 edx 参；水层=[`WATER_LAYER_KEY`]）。
    pub key: u32,
    /// +0x08＝视距²（xmm 机算 |pos−视点|² 位型；逐站舍入序不在本刀机读面
    /// ＝显式输入·沿留）。
    pub view_dist_sq: u32,
    /// +0x0C＝fn（case5 直字段直呼靶；水层=[`FN_WATER_LAYER_SHELL`]）。
    pub fn_ptr: u32,
    /// +0x10＝ecx 参（直呼时→ecx；水层=cell）。
    pub arg_ecx: u32,
    /// +0x14＝edx 参（直呼时→edx；水层=层序）。
    pub arg_edx: u32,
}

impl Q2Type5Record {
    /// walker 4 dword 投影（{kind,key,view_dist_sq,object=fn}——+0xC 按
    /// [`Q2RecordLayout::FieldFnCall`] 分域＝函数指针 [`Q2_CASE5_FN_OFF`]）。
    pub fn walker_projection(&self) -> Q2Record {
        Q2Record {
            kind: self.kind,
            key: self.key,
            view_dist_sq: self.view_dist_sq,
            object: self.fn_ptr,
        }
    }
}

/// 类型 5 生产计划（FUN_6f1390c0 直转录）：thiscall {ecx=世界位置块·
/// edx=键} 栈 {fn·ecx 参·edx 参} → 六域记录（kind=5 imm 硬编码；扩容支
/// [`FN_Q2_GROW_QUERY`]/[`FN_Q2_GROW_BAND`] 复用＝计划外引擎域）。世界
/// 位置块只进视距²（xmm 机算域＝显式入参 [`Q2Type5Record::view_dist_sq`]）。
pub fn q2_type5_produce(
    key: u32,
    view_dist_sq: u32,
    fn_ptr: u32,
    arg_ecx: u32,
    arg_edx: u32,
) -> Q2Type5Record {
    Q2Type5Record {
        kind: 5,
        key,
        view_dist_sq,
        fn_ptr,
        arg_ecx,
        arg_edx,
    }
}

/// 水层提交步（FUN_6f714040 内环直转录）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WaterLayerSubmissionStep {
    /// 层序（edx 参＝层环当前值）。
    pub layer_order: u32,
    /// cell（[ebx+0x114] 指针数组元素·esi；直呼 ecx 参——引擎域指针原样
    /// 透传不解引用）。
    pub cell: u32,
    /// 产出记录（fn=[`FN_WATER_LAYER_SHELL`]·键=[`WATER_LAYER_KEY`]·
    /// ecx 参=cell·edx 参=层序）。
    pub record: Q2Type5Record,
}

/// 水层提交计划（FUN_6f714040 体内序直转录）：
/// 1. 旗门 [ctx+0x970]&0x10（[`WATER_LAYER_GATE_STA`]；e0268 ctx+0x970
///    旗既档）——不过→None（pass 体整体跳过·零提交）；
/// 2. 层环：自 [ebx+0x30c]−1 倒计至 0（js 退＝负即出环；`rev` 序）；
/// 3. cell 环：0..[ebx+0x110]×[ebx+0x114] 指针数组——逐 cell {取世界
///    位置（[`FN_CELL_WORLD_POS`]）→生产体（键=[`WATER_LAYER_KEY`]·
///    fn=[`FN_WATER_LAYER_SHELL`]·ecx 参=cell·edx 参=层序）}。
///
/// 键 −100（有符号读）＜一般非负键 ⇒ [`super::q2_compare`] 键升序 ⇒
/// 水层提交记录先于一般键消费（R6）。`per_cell_dist_sq`＝逐 cell xmm
/// 机算域显式输入（与 `cells` 平行；逐站舍入序沿留）。
pub fn water_layer_submission_plan(
    ctx_flag_970: u32,
    layer_count: u32,
    cells: &[u32],
    per_cell_dist_sq: &[u32],
) -> Option<Vec<WaterLayerSubmissionStep>> {
    if ctx_flag_970 & 0x10 == 0 {
        return None;
    }
    let mut steps = Vec::new();
    for layer_order in (0..layer_count).rev() {
        for (cell_idx, &cell) in cells.iter().enumerate() {
            let &dist_sq = per_cell_dist_sq
                .get(cell_idx)
                .expect("视距²切片越界（逐 cell xmm 机算域·平行切片契约）");
            steps.push(WaterLayerSubmissionStep {
                layer_order,
                cell,
                record: q2_type5_produce(
                    WATER_LAYER_KEY,
                    dist_sq,
                    FN_WATER_LAYER_SHELL,
                    cell,
                    layer_order,
                ),
            });
        }
    }
    Some(steps)
}

// ─────────────────────────
// R231 续笔：带生命周期注记（取证注记五消费＝R230 沿留②③闭合；
// 纯注记级承载零行为改动——带身份/拆卸链/登记链三源/五登记体 append
// 站序/k0 繁路 q1 带生产方，母本=取证注记五＋摘要 render-q2band-ev2.txt
// B1–B6/C1–C8 机读逐条）
// ─────────────────────────

/// q1 层记录带基（C5/C6/B2：`0x6fbc6bb0`；带身份＝COpaqueLayer 标签层
/// 记录带〔B2 typed-free tag 机读定谳〕；对偶 q2 面 [`Q2_RECORD_BASE`]）。
pub const Q1_RECORD_BASE: u32 = 0x6fbc_6bb0;
/// q1 带容量域（C5 k0 繁路 `cmp [0x6fbc6ba8]` 容量门；对偶
/// [`Q2_BAND_CAPACITY`]）。
pub const Q1_BAND_CAPACITY: u32 = 0x6fbc_6ba8;
/// q1 带计数域（C5 k0 繁路 `[0x6fbc6bac]` 读@0x6f13768f→计数++@0x6f1376df；
/// C6 flush 复位对首员——**[0x6fbc6bac] 角色分工就此定谳＝q1 层记录带
/// 计数**〔R224「两地址的角色分工不在档」注记升级；对偶员
/// [`Q2_COUNT`]＝q2 距离带计数〕）。
pub const Q1_BAND_COUNT: u32 = 0x6fbc_6bac;
/// q1 带粒度域（C5 k0 繁路 `[0x6fbc6bb4]` 读@0x6f1376a0；对偶
/// [`Q2_BAND_GRANULARITY`]）。
pub const Q1_BAND_GRANULARITY: u32 = 0x6fbc_6bb4;
/// q1 层记录带步长（C5 `lea ecx,[edx+edx*4]`@0x6f1376db＝count×5×4＝
/// **0x14 步**；记录五域 {+0 节点·+4 旗标·+8 趟号·+0xc 趟序·+0x10 槽
/// 条目+4}＝e0303 L302 带构既档；对偶 q2 [`Q2_RECORD_STRIDE`]＝0x18）。
pub const Q1_RECORD_STRIDE: usize = 0x14;
/// q1 带标签串锚（B2 `'.?AUCOpaqueLayer@@'` RTTI TD 名机读——typed-free
/// 第三参 push 源＝带身份定谳载体）。
pub const Q1_BAND_TAG: u32 = 0x6fb8_03ac;
/// q2 带标签串锚（B1 `'.?AUCTransparentObject@@'`——q2 距离带身份定谳）。
pub const Q2_BAND_TAG: u32 = 0x6fb8_03c8;
/// q1 带拆卸桩（B2＝静态指针槽释放体 25B/9 ret_cc7 同 B1 形；slot=
/// [`Q1_RECORD_BASE`]·tag=[`Q1_BAND_TAG`]；与 B1 成 q1/q2 双带拆卸对）。
pub const FN_Q1_BAND_DTOR_STUB: u32 = 0x6f94_4990;
/// q2 带拆卸桩（B1＝静态指针槽释放体 25B/9 ret_cc7 {mov eax,[bc0]·test·
/// je 0x6f9449c8·push {0,-2,tag,slot}·call [`FN_TYPED_FREE_THUNK`]
/// @0x6f9449c3·ret}＝Storm!#403 typed-free (ptr,tag,-2,0) 四参形——
/// R229「非对齐域读站」标签消解＝census 场址 0x6f9449b1＝`a1` 形 mov 的
/// +1 场·insn 起点=本址〔R229 标签正确〕；对偶 [`FN_Q1_BAND_DTOR_STUB`]）。
pub const FN_Q2_BAND_DTOR_STUB: u32 = 0x6f94_49b0;
/// Storm!#403 typed-free FF25 thunk（B1：`0x6f1205ce`；IAT 槽
/// [`TYPED_FREE_IAT_SLOT`] file dword `0x80000193`＝按序号导入 Storm.dll!
/// #403〔0x80000000 旗｜序号 0x193=403·e0053 事实⑧ 站级复钉＝free 正本；
/// SDBHOST 世系「#401」笔误候选历史节不代改〕——B1/B2 拆卸桩唯一 callee）。
pub const FN_TYPED_FREE_THUNK: u32 = 0x6f12_05ce;
/// Storm!#403 IAT 槽（B1 机读 dword 0x80000193＝序号导入）。
pub const TYPED_FREE_IAT_SLOT: u32 = 0x6f94_e5c8;

/// cc 界带生命周期 stub 农场（B3＝`[0x6f9448d0,0x6f9449e0)` 11 体＝
/// {6×拆卸桩 25B/9 ret_cc7＋5×池 dtor thunk 10B/2 jmp_tail_cc6}＝渲染域
/// BSS 带族生命周期 stub 农场；e0223 stub/thunk 农场全景 0x6f944278 后
/// 0x500 窗既档＝本带其东北邻段；带向 0x6f9447xx/a01/a71 侧延伸沿留）。
pub const BAND_LIFE_STUB_FARM: (u32, u32) = (0x6f94_48d0, 0x6f94_49e0);

/// 农场拆卸桩 slot/tag 谱（B3 六桩；{桩址, slot, tag 名}——slot=释放靶
/// 指针域·tag 名机读；930 的 tag `'.G'`＝2B 串非 RTTI TD 名形照实钉；
/// q1/q2 两员＝双带拆卸对）。
pub const BAND_LIFE_STUB_SLOTS: [(u32, u32, &'static str); 6] = [
    (0x6f94_48d0, 0x6fbc_6b60, ".?AVC34Matrix@NTempest@@"),
    (0x6f94_4930, 0x6fbc_6b98, ".G"),
    (0x6f94_4950, 0x6fbc_6b88, ".?AUCGxVertexPNT0@@"),
    (0x6f94_4970, 0x6fbc_6bd0, ".?AVC34Matrix@NTempest@@"),
    (0x6f94_4990, 0x6fbc_6bb0, ".?AUCOpaqueLayer@@"),
    (0x6f94_49b0, 0x6fbc_6bc0, ".?AUCTransparentObject@@"),
];

/// 农场池 dtor thunk 绑定谱（B3 五 thunk；{thunk 站址, 池对象}——8f0/9d0
/// 重复对同靶）。
pub const BAND_LIFE_THUNK_BINDINGS: [(u32, u32); 5] = [
    (0x6f94_48f0, 0x6fbc_6a8c),
    (0x6f94_49d0, 0x6fbc_6a8c),
    (0x6f94_4900, 0x6fbc_6a78),
    (0x6f94_4910, 0x6fbc_6a64),
    (0x6f94_4920, 0x6fbc_6a50),
];

/// 农场 push 登记站谱（B4＝站↔桩 1:1 对合；{push imm32 场址, 桩/thunk}；
/// 全镜像 E8/E9 全零·dw 各恰 1＝纯注册面；thunk 五站站↔靶配对不在机读
/// 面＝站集承载）。
pub const BAND_LIFE_REG_PUSH_SITES: [(u32, u32); 11] = [
    (0x6f00_4801, 0x6f94_48d0),
    (0x6f13_3f67, 0x6f94_4930),
    (0x6f13_3f2b, 0x6f94_4950),
    (0x6f00_4891, 0x6f94_4970),
    (0x6f00_48a1, 0x6f94_4990),
    (0x6f00_48b1, 0x6f94_49b0),
    (0x6f00_4822, 0x6f94_48f0),
    (0x6f00_4845, 0x6f94_49d0),
    (0x6f00_4862, 0x6f94_4900),
    (0x6f00_4882, 0x6f94_4910),
    (0x6f00_48d2, 0x6f94_4920),
];

/// atexit 登记原语（B5① `push imm32→call 0x6f77121f→pop ecx;ret`＝R218
/// 形同构复钉）。
pub const FN_ATEXIT: u32 = 0x6f77_121f;
/// 动态 init 表界（B5① `[0x6f94eb58,0x6f950a94)` 1999 项＝e0300 增补
/// 八十四 表定界既档复钉）。
pub const DYNAMIC_INIT_TABLE: (u32, u32) = (0x6f94_eb58, 0x6f95_0a94);
/// 带拆卸链 atexit-only 登记桩（B5① 12B/4；{桩, 桩体}——init 表 idx
/// {48a0=275·48b0=276·4890=277} 连续三槽·.text 零 E8/E9）。
pub const BAND_LIFE_ATEXIT_REG_STUBS: [(u32, u32); 3] = [
    (0x6f00_4890, 0x6f94_4970),
    (0x6f00_48a0, 0x6f94_4990),
    (0x6f00_48b0, 0x6f94_49b0),
];
/// 池构造器（B5② `0x6f04d0a0`＝E-0071 池构造器既档——引用）。
pub const FN_POOL_CTOR: u32 = 0x6f04_d0a0;
/// 池构造登记桩（B5② 29B/8＝**死码候选**〔全镜像零引用＋不在 init 表＝
/// R218「未入表副本」同形；活构造源带外沿留〕；{桩, push 块字节, push
/// 块数, 池对象, teardown 桩}）。
pub const BAND_LIFE_POOL_REG_STUBS: [(u32, u32, u32, u32, u32); 2] = [
    (0x6f00_4870, 0x200, 0x40, 0x6fbc_6a50, 0x6f94_4920),
    (0x6f00_48c0, 0x400, 0x18, 0x6fbc_6a8c, 0x6f94_49d0),
];
/// 惰性注册对（B5③；{push 站, 桩, call atexit 站}＝b88/b98 惰性带运行期
/// 注册〔见 [`FN_BAND_LAZY_HOST`]〕）。
pub const BAND_LIFE_LAZY_REG_SITES: [(u32, u32, u32); 2] = [
    (0x6f13_3f2a, 0x6f94_4950, 0x6f13_3f48),
    (0x6f13_3f66, 0x6f94_4930, 0x6f13_3f84),
];
/// 惰性宿主（B6＝双带惰性初始化/尺寸更新体 `0x6f133f00` 886B/224
/// ret_cc10；SEH cookie 0x6fb6a774；旗 `[0x6fbc6b8c]` bit0/bit1 门→各清零
/// 带三元组 {b80/b84/b88｜b90/b94/b98}＋push 拆卸桩 950/930→atexit＋带
/// 管理 {0x6f136560〔e0147 既档〕·0x6f0de110〔容量增长原语既档〕·
/// typed-free [b98] 内联站 0x6f133fe9}；census E8/E9 全零·dw 恰 1
/// @0x6f7693ad∈FUN_6f769380〔e0134 安装器既档＝纯函数指针安装面〕）。
pub const FN_BAND_LAZY_HOST: u32 = 0x6f13_3f00;

/// 五登记体附加键栈参源站（C2 双参裁决＝栈参 param_2→记录+4；{体入口,
/// push 站, 键源}——键源 0＝`push 0` 立即零·0x38/0x120＝`push [reg+off]`
/// 偏移读形；k2 `[eax+0x38]`＝四体唯一非零附加键〔eax=[edi]=指针数组
/// 元素〕·k0 `[esi+0x120]`＝渲染对象键〔E-0274 既档〕。**e0301 事实①
/// 「6f137af0(res, 0)」读法裁决＝其「第二参」＝本栈参附加键非 edx kind
/// 〔历史节原文不回改·edx=R229 kind 谱 [`Q2_APPEND_KIND_SOURCES`]·栈参
/// =e0301 读数·两读法各指一参零冲突·站级双钉销案〕；kind 序与
/// [`Q2_APPEND_KIND_SOURCES`] 对齐；append call 站＝[`Q2_APPEND_CALLERS`]）。
pub const Q2_APPEND_KEY_SOURCES: [(u32, u32, u32); 5] = [
    (0x6f13_75c0, 0x6f13_761a, 0x120), // k0 渲染对象键
    (0x6f13_7540, 0x6f13_7588, 0),
    (0x6f13_74c0, 0x6f13_7510, 0x38), // k2 唯一非零附加键
    (0x6f13_7790, 0x6f13_77d8, 0),
    (0x6f13_7460, 0x6f13_7487, 0),
];

/// 五登记体 callee 全表（C3 站级 {call 站, 靶}；kind 序；0x6f1aa530＝
/// E-0265 位置变换既档·0x6f1387e0＝e0303 L303 门体〔「取渲染对象首层
/// 材质…返其槽条目 +0x18（fmt）<2」·直呼站唯一 0x6f137611 对合〕·
/// 0x6f777cc0/d00/d80＝三迭代 helper〔C7 孪生形〕·0x6f137830/0x6f139f90
/// ＝k0 慢路 q1 扩容对〔C5 新钉〕——e0301 事实① callee 表四体逐位对合
/// ＋k0 慢路两 callee 新钉）。
pub const Q2_APPEND_CALLEES: [&[(u32, u32)]; 5] = [
    // k0（0x6f1375c0）：门体→位置变换→append→粒度缺省器→扩带
    &[
        (0x6f13_7611, 0x6f13_87e0),
        (0x6f13_762d, 0x6f1a_a530),
        (0x6f13_7637, 0x6f13_7af0),
        (0x6f13_76b0, 0x6f13_7830),
        (0x6f13_76cb, 0x6f13_9f90),
    ],
    // k1（0x6f137540）
    &[
        (0x6f13_7583, 0x6f77_7d00),
        (0x6f13_7594, 0x6f1a_a530),
        (0x6f13_75a1, 0x6f13_7af0),
    ],
    // k2（0x6f1374c0）
    &[
        (0x6f13_7503, 0x6f77_7cc0),
        (0x6f13_7517, 0x6f1a_a530),
        (0x6f13_7524, 0x6f13_7af0),
    ],
    // k3（0x6f137790）
    &[
        (0x6f13_77d3, 0x6f77_7d80),
        (0x6f13_77e4, 0x6f1a_a530),
        (0x6f13_77f1, 0x6f13_7af0),
    ],
    // k4（0x6f137460）
    &[(0x6f13_7492, 0x6f1a_a530), (0x6f13_749f, 0x6f13_7af0)],
];

/// 精灵渲染树提交体（C4＝五登记体唯一消费者宿主 `0x6f139190`；E8 各恰 1
/// ∈体·E9/dw 全零；e0300 增补十三 E 节 this=CSprite 既档；e0301 事实②
/// 「139190 callees 全表」包含侧机械对合）。
pub const FN_SPRITE_SUBMIT_HOST: u32 = 0x6f13_9190;
/// 提交体真界（C4 259B/86 ret_cc13；end=entry+0x103）。
pub const SPRITE_SUBMIT_HOST_EXTENT: (u32, u32) = (0x6f13_9190, 0x6f13_9293);
/// 五登记体 caller 站表（C4；{登记体, caller 站}·kind 序）。
pub const Q2_APPEND_HOST_CALL_SITES: [(u32, u32); 5] = [
    (0x6f13_75c0, 0x6f13_91be),
    (0x6f13_7540, 0x6f13_91d4),
    (0x6f13_74c0, 0x6f13_91dd),
    (0x6f13_7790, 0x6f13_91e6),
    (0x6f13_7460, 0x6f13_91ed),
];

/// q1 扩容 helper 对（C5 新钉＝**对偶扩容族定谳**：{0x6f137830 粒度
/// 缺省器·0x6f139f90 扩带} vs q2 面 af0/prod 扩容对 [`FN_Q2_GROW_QUERY`]
/// /[`FN_Q2_GROW_BAND`]——两带各自扩容族零共享）。
pub const FN_Q1_GROW_QUERY: u32 = 0x6f13_7830;
/// q1 扩带体（C5 133B/54 ret_cc11——粒度对齐 div 环后调）。
pub const FN_Q1_GROW_BAND: u32 = 0x6f13_9f90;
/// 粒度缺省器缺省值（C5：请求≥0xc→写 [quad+0xc]=0xc 并返 0xc；<0xc→
/// 向上取 2 幂〔57B/21 ret_cc7 双 ret〕）。
pub const Q1_GROW_DEFAULT_GRANULARITY: u32 = 0xc;

/// k0 繁路 q1 带生产方站序（C5 站级；[bac] 读→count+1→cmp 容量→jbe 直写
/// →粒度零则缺省器→粒度对齐 div 环→扩带→写域 {基读/0x14 步 lea/计数++
/// /+8 写}＝**q1 带生产方＝逐趟入带站级走查锚**〔e0265「繁路=逐趟入 q1」
/// 既档〕）。
pub const Q1_PROD_SLOWPATH_STAS: [u32; 7] = [
    0x6f13_768f, // mov esi,[0x6fbc6bac] 读计数
    0x6f13_7698, // cmp eax,[0x6fbc6ba8] 容量门
    0x6f13_76a0, // mov eax,[0x6fbc6bb4] 粒度读
    0x6f13_76b0, // call 粒度缺省器（零则）
    0x6f13_76cb, // call 扩带体
    0x6f13_76d6, // mov eax,[0x6fbc6bb0] 基读（写域首站）
    0x6f13_76ee, // mov [edi+8] 趟号写（写域尾站）
];
/// k0 繁路 0x14 步 lea 站（C5 `lea ecx,[edx+edx*4]`＝count×5×4）。
pub const Q1_PROD_STRIDE_LEA_STA: u32 = 0x6f13_76db;
/// k0 繁路计数自增站（C5 `inc/mov [0x6fbc6bac]`）。
pub const Q1_PROD_COUNT_INC_STA: u32 = 0x6f13_76df;

/// q1 带基 abs census（C6＝0x6fbc6bb0 引用恰 3 站 insn 起点 {k0 繁路·
/// q1 walker·拆卸桩}；对偶 q2 [`Q2_RECORD_BASE`] 恰 4 站）。
pub const Q1_RECORD_BASE_REFS: [u32; 3] = [0x6f13_76d6, 0x6f13_80b3, 0x6f94_4990];
/// q2 带基 census 站（C6＝0x6fbc6bc0 恰 4 站 **insn 起点统一形**；场址=
/// insn+{2,2,2,1}——旧 [`Q2_RECORD_BASE_REFS`] 的 walker 元素 0x6f138212
/// 为场址形（=本表 0x6f138210+2），余三员两形同值＝量纲注记非改钉）。
pub const Q2_RECORD_BASE_CENSUS_STA: [u32; 4] =
    [0x6f13_7b86, 0x6f13_8210, 0x6f13_9112, 0x6f94_49b0];
/// flush 计数复位对站级（C6 byte 级 c705 形机读 {站址, 复位靶}——q1/q2
/// 双带同体复位〔[`FN_FLUSH`] 51B/9 ret_cc13·e0291 事实① 复位链站级
/// 复钉〕；量＝[`FLUSH_RESET_COUNTERS`] 的站级精化）。
pub const FLUSH_RESET_STA: [(u32, u32); 2] =
    [(0x6f13_981e, 0x6fbc_6bac), (0x6f13_9828, 0x6fbc_6bbc)];

/// q1 walker（C7＝e0291 事实① 链体 extent 新钉 361B/117 ret_cc7；C6 读站
/// 0x6f1380b3∈体；end=entry+0x169〔体内字节数量纲〕）。
pub const FN_Q1_WALKER: u32 = 0x6f13_80a0;
/// q1 walker 真界（C7；end=entry+361）。
pub const Q1_WALKER_EXTENT: (u32, u32) = (0x6f13_80a0, 0x6f13_8209);
/// k0 门体（C7 `0x6f1387e0` 78B/32 ret_cc2 双 ret＝e0303 L303 门体业务名
/// 既档〔「取渲染对象首层材质…返其槽条目 +0x18（fmt）<2」〕；C3 直呼站
/// 唯一 0x6f137611 对合）。
pub const FN_Q1_PROD_GATE: u32 = 0x6f13_87e0;
/// 位置变换体（C7 `0x6f1aa530` 158B/39＝E-0265 位置变换既档——引用）。
pub const FN_POSITION_TRANSFORM: u32 = 0x6f1a_a530;
/// 三迭代 helper（C7 {0x6f777cc0/6f777d00/6f777d80} 各 56B/17 ret_cc8
/// 孪生形＝e0301 未决① extent 级闭合·体语义未展开承原样；C3 各体首
/// callee 即三实例）。
pub const Q2_APPEND_ITER_HELPERS: [u32; 3] = [0x6f77_7cc0, 0x6f77_7d00, 0x6f77_7d80];

/// 子对象带五类 RenderQueueCategory（C8＝e0300 消费注记十二 §3 既档命名
/// 引用即闭；{类别, 步长}——类 0 主带不在步长面；步1=0x68 步带·步2=0x4
/// 步指针数组带〔值=[条目+0x38]〕·步3=0x164 步 RIBB 发射器带·步4=0x24
/// 步事件节点带〔门 [条目+0x20]〕；k0＝五类队列批量推入体兼 q1 层记录
/// 带生产方〔e0300 增补二十二 item2＋e0303 L302〕）。
pub const Q1_PROD_CATEGORY_STRIDES: [(u32, u32); 4] = [(1, 0x68), (2, 0x4), (3, 0x164), (4, 0x24)];

// ─────────────────────────
// 事实③ 批式装配链（FUN_6f13a390）
// ─────────────────────────

/// 批可合分派（FUN_6f13a140：[`super::batch_mergeable`]→批支/立即支；
/// E-0274 事实④既档站址）。
pub const FN_BATCH_DISPATCH: u32 = 0x6f13_a140;
/// 批式绘制路径（本模块转录主体）。
pub const FN_BATCH_DRAW: u32 = 0x6f13_a390;
/// 逐趟立即式路径（对偶支；E-0274 事实① asm 消费既档）。
pub const FN_IMMEDIATE_DRAW: u32 = 0x6f13_a180;
/// 首可见趟色算（FUN_6f137bd0；实现复用 [`super::pass_color`]——E-0274
/// 事实③公式单一源）。
pub const FN_TRIP_COLOR: u32 = 0x6f13_7bd0;
/// 纹理通道装载体（FUN_6f13ac00；E-0234 事实⑥定谳=纯纹理通道装载器——
/// e0291「趟设置站」嫌疑撤销；逐层细体=E-0303 事实㊴既档）。
pub const FN_TEX_CHANNEL_LOAD: u32 = 0x6f13_ac00;
/// 顶点/UV 双通道流装载体（FUN_6f138ee0；E-0274 事实⑤既档）。
pub const FN_STREAM_SETUP: u32 = 0x6f13_8ee0;
/// 逐段绘制体（FUN_6f13a830：本段画全部可见趟——批可合前提=趟间同色，
/// 故色算一次随参下传）。
pub const FN_SEGMENT_TRIP_DRAW: u32 = 0x6f13_a830;
/// 段索引流提交（FUN_6f0e3550；E-0268 槽 27 族既档——引用）。
pub const FN_IDX_SUBMIT: u32 = 0x6f0e_3550;
/// 槽 29 提交（FUN_6f0e3640；E-0268 既档——引用）。
pub const FN_SLOT29_SUBMIT: u32 = 0x6f0e_3640;
/// 尾冲刷（FUN_6f0e3670；段环全毕后恒调——门不过/无可见趟的早退支不触）。
pub const FN_TAIL_FLUSH: u32 = 0x6f0e_3670;

/// 材质对象槽（伪码 `iVar1 = *(int *)(param_1 + 0x38)`——批条目 +0x38）。
pub const MATERIAL_SLOT_OFF: u32 = 0x38;
/// 材质对象 +0xc＝趟计数（伪码 `*(uint *)(iVar1 + 0xc)`；零早退）。
pub const MAT_TRIP_COUNT_OFF: u32 = 0xc;
/// 材质对象 +0x10＝趟数组基（0x2c 步记录；伪码 `*(int *)(iVar1 + 0x10)`）。
pub const MAT_TRIP_BASE_OFF: u32 = 0x10;
/// 渲染对象 +0xc8＝段计数（E-0274 事实①段域；伪码 `in_EDX + 200`）。
pub const RO_SEG_COUNT_OFF: u32 = 0xc8;
/// 渲染对象 +0xcc＝段表基（8B 条目 {mode,count}；count 在 +4）。
pub const RO_SEG_TABLE_OFF: u32 = 0xcc;
/// 渲染对象 +0xe0＝索引流游标基（伪码段环初值）。
pub const RO_IDX_STREAM_OFF: u32 = 0xe0;
/// 趟记录步长（0x2c；伪码 `uVar3 * 0x2c`／`piVar2 + 0xb` int 步）。
pub const TRIP_STRIDE: usize = 0x2c;
/// 趟记录 +0x1c＝帧字节数组偏移域（E-0274 事实③⑤既档读点）。
pub const TRIP_FRAME_OFF_FIELD: u32 = 0x1c;
/// 趟跳过环游标步（伪码 `piVar2 += 0xb`＝0xb 个 int＝0x2c 字节）。
pub const TRIP_SKIP_INT_STEP: usize = 0xb;

/// 首可见趟序（伪码跳过环直转录：`while (帧字节==0) i++`；全不可见→None
/// ＝引擎「`趟计数 <= i` 即 return」整体早退支）。趟帧偏移越界＝断言
/// （帧字节数组域：`[ctx+0x50]+[趟+0x1c]`——引擎裸读无检查，产品侧以
/// 断言承载调用方契约，同 [`super::geoset_segments`] G1/G2 风格）。
pub fn first_visible_trip(frame_bytes: &[u8], trip_frame_offsets: &[u32]) -> Option<usize> {
    for (i, &off) in trip_frame_offsets.iter().enumerate() {
        let idx = off as usize;
        assert!(
            idx < frame_bytes.len(),
            "趟帧偏移越界（帧字节数组域 [ctx+0x50]+趟+0x1c）"
        );
        if frame_bytes[idx] != 0 {
            return Some(i);
        }
    }
    None
}

/// 首可见趟色算（[`super::pass_color`] 的 `ColorEntry` 组合形；通道配对
/// 一次落位：条目 dword0 字节序 [B,G,R,A]×标量 +4/+5/+6 [×B,×G,×R]→
/// pass_color 入参序 [R,G,B]×[×R,×G,×B]——FUN_6f137bd0 伪码逐字节配对）。
pub fn trip_color_of(entry: &ColorEntry, frame_byte: u8) -> [u8; 4] {
    let b = entry.bgra;
    let s = entry.scalar_bgr;
    pass_color([b[2], b[1], b[0], b[3]], [s[2], s[1], s[0]], frame_byte)
}

/// 批式 alpha 门（伪码 `if (local_8._3_1_ != '\0')`＝色算产物 +3 字节）。
/// 不过＝整链静默早退（段环/尾冲刷均不触）。
pub fn batch_alpha_gate(trip_color: [u8; 4]) -> bool {
    trip_color[3] != 0
}

/// 段环发射步（伪码段环体逐站；设备三提交=计划步承载＝U5）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatchEmissionStep {
    /// `FUN_6f0e3550(cursor)`——段首索引流提交（游标=段起始字节位）。
    SubmitIndices {
        /// 索引流游标（字节；初值=`[渲染对象+0xe0]`，逐段 `+= count×2`）。
        cursor_bytes: u32,
    },
    /// `FUN_6f13a830(材质对象, &色)`——本段画全部可见趟（色=首可见趟色算
    /// 产物；批可合前提=趟间同帧字节）。
    DrawVisibleTrips,
    /// `FUN_6f0e3640()`——槽 29 提交。
    Slot29Submit,
    /// `FUN_6f0e3670()`——尾冲刷（段环全毕后恒一）。
    TailFlush,
}

/// 批式装配计划（事实③全链消费面）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatchDrawPlan {
    /// 首可见趟序（跳过环产物；`FUN_6f13ac00`/`FUN_6f138ee0` 的装载对象
    /// ＝趟数组基+该序×0x2c 记录指针——读法精化见模块头）。
    pub first_visible: usize,
    /// 首可见趟色算产物（alpha 门已过⇒[3]≠0）。
    pub trip_color: [u8; 4],
    /// 段环发射序＋尾冲刷（段 k 的 SubmitIndices 游标=
    /// `index_stream_base+Σ_{j<k} count_j×2` 字节）。
    pub emission: Vec<BatchEmissionStep>,
}

/// 批式装配计划（`FUN_6f13a390` 伪码序直转录）：
/// 1. 趟跳过环（[`first_visible_trip`]）——无可见趟→None（引擎早退）；
/// 2. 首可见趟色算（[`trip_color_of`]）＋alpha 门（[`batch_alpha_gate`]）
///    ——不过→None（引擎静默早退）；
/// 3. 段环展开：逐段 {SubmitIndices→游标 `+= count×2`→DrawVisibleTrips→
///    Slot29Submit}＋尾 TailFlush。
///
/// `index_stream_base`＝`[渲染对象+0xe0]` 初值（引擎域字节游标；产品承载
/// 由调用方给 0 或设备域基）。
pub fn batch_draw_plan(
    trip_frame_offsets: &[u32],
    frame_bytes: &[u8],
    color_entry: &ColorEntry,
    segments: &[SegEntry],
    index_stream_base: u32,
) -> Option<BatchDrawPlan> {
    let first_visible = first_visible_trip(frame_bytes, trip_frame_offsets)?;
    let off = trip_frame_offsets[first_visible] as usize;
    let trip_color = trip_color_of(color_entry, frame_bytes[off]);
    if !batch_alpha_gate(trip_color) {
        return None;
    }
    let mut emission = Vec::with_capacity(segments.len() * 3 + 1);
    let mut cursor = index_stream_base;
    for seg in segments {
        emission.push(BatchEmissionStep::SubmitIndices {
            cursor_bytes: cursor,
        });
        cursor = cursor.wrapping_add(seg.count * 2);
        emission.push(BatchEmissionStep::DrawVisibleTrips);
        emission.push(BatchEmissionStep::Slot29Submit);
    }
    emission.push(BatchEmissionStep::TailFlush);
    Some(BatchDrawPlan {
        first_visible,
        trip_color,
        emission,
    })
}

/// 绘制路径分派（`FUN_6f13a140` 消费形）：批可合（同 UV 对＋同帧字节）→
/// 批式（本模块 [`batch_draw_plan`]）；否则逐趟立即式（E-0274 事实①）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawPath {
    /// 批式（`FUN_6f13a390`）。
    Batch,
    /// 逐趟立即式（`FUN_6f13a180`）。
    Immediate,
}

/// 路径分派（[`super::batch_mergeable`] 单一源；空切片=可合（引擎空带
/// 批支零趟早退等价，见 batch_mergeable 文档））。
pub fn draw_path(passes: &[PassFace]) -> DrawPath {
    if batch_mergeable(passes) {
        DrawPath::Batch
    } else {
        DrawPath::Immediate
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 事实② 预算截断钉值。
    #[test]
    fn q2_budget_caps_at_10000() {
        assert_eq!(q2_budget(0), 0);
        assert_eq!(q2_budget(9_999), 9_999);
        assert_eq!(q2_budget(10_000), 10_000);
        assert_eq!(q2_budget(10_001), 10_000, "min(…,10000) 上限截断");
    }

    /// 事实② 六 case 分发＋越界 None（伪码 switch 无 default）。
    #[test]
    fn q2_dispatch_six_cases() {
        assert_eq!(q2_dispatch(0), Some(Q2DrawCase::Case0));
        assert_eq!(q2_dispatch(5), Some(Q2DrawCase::Case5FieldFnCall));
        assert_eq!(q2_dispatch(6), None);
        assert_eq!(q2_dispatch(u32::MAX), None);
        assert_eq!(Q2DrawCase::Case0.fn_anchor(), Some(FN_Q2_CASE0));
        assert_eq!(
            Q2DrawCase::Case5FieldFnCall.fn_anchor(),
            None,
            "case5=直呼无体锚（R225 U2 定谳·靶=记录字段值）"
        );
    }

    /// 事实③ alpha 门与通道配对（raw 伪码逐字节：R×+6/G×+5/B×+4，
    /// A=帧×基.A/255）。
    #[test]
    fn trip_color_pairing_and_gate() {
        let entry = ColorEntry {
            bgra: [10, 20, 30, 200],        // B=10 G=20 R=30 A=200
            scalar_bgr: [0x40, 0x80, 0xc0], // ×B=0x40 ×G=0x80 ×R=0xc0
        };
        let c = trip_color_of(&entry, 0xff);
        let expect = |v: u32| -> u8 { (v >> 8 & 0xff) as u8 };
        assert_eq!(c[0], expect(30 * 0xc0 + 0xff), "R×scalar+6");
        assert_eq!(c[1], expect(20 * 0x80 + 0xff), "G×scalar+5");
        assert_eq!(c[2], expect(10 * 0x40 + 0xff), "B×scalar+4");
        assert_eq!(c[3], 200, "帧 255⇒A=基.A");
        assert!(batch_alpha_gate(c));
        // 门=+3 字节：alpha 零（帧 0 或基 A 0）⇒ 不过。
        assert!(!batch_alpha_gate(trip_color_of(&entry, 0)));
        let zero_a = ColorEntry {
            bgra: [10, 20, 30, 0],
            scalar_bgr: [0xff; 3],
        };
        assert!(!batch_alpha_gate(trip_color_of(&zero_a, 0xff)));
    }
}
