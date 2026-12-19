//! E-0291 消费刀：flush 编排（事实①）、q2 walker 预算/六类分发（事实②）与
//! 批式装配链（事实③，`FUN_6f13a390` 全链机械转录——趟跳过环→首可见趟色算
//! 门→纹理通道/流装载体→段环发射→尾冲刷）的**消费端形状**（纯数据零 wgpu）。
//!
//! 证据契约（四段式）：
//! ① 定位：批式绘制路径 `FUN_6f13a390`（批可合分派 `FUN_6f13a140` 的批支，
//!    立即式 `FUN_6f13a180`〔E-0274 事实① asm 消费〕为对偶支）、q2 距离带
//!    walker `FUN_6f138210` 与 flush 薄编排 `FUN_6f139800` 的已证行为转录。
//! ② 证据锚：`docs/evidence/e0291.md` 事实①②③；raw
//!    `evidence/raw/out-20261119002526-e0291b-walkers-hl1x.json`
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
//! ④ 显式未决：U1 q2 类型码 1..4 四体（`FUN_6f198c00/6f19dff0/6f19bc20/
//!    6f13a0b0`）own-body 不在档——本模块按 e0291 事实② 站址承载分发面，
//!    体级行为不落码（e0291 未决2）；U2 kind5 虚调精确间接深度（raw 伪码
//!    `(call)(rec[3])` 渲染与档读形「记录自身 vt+0xc 虚调」的间接层数未钉
//!    ——asm 不在档，零新 job 不复核，产品面按档读形承载）；U3 引擎
//!    qsort 等键序未钉（不稳定排序）——产品稳定排序为确定性选择，非证据
//!    钉值；U4 段表条目 mode 域在本环不读（仅 count——mode 消费点=设备域
//!    槽 27 族既档）；U5 设备三提交以发射计划步承载，不做 GL 调用模拟。
//!
//! **读法精化（对 e0291.md 事实③ 一处标签，历史节原文不回改）**：档文
//! 「FUN_6f13ac00(索引流+趟*0x2c)」的基址标签经 raw 复读为**趟数组基
//! `[材质+0x10]+首可见趟×0x2c`（首可见趟记录指针）**——伪码 `iVar5` 在
//! 这两站之后才被重赋值为索引流基 `[渲染对象+0xe0]`（段环用）；同参传给
//! `FUN_6f138ee0`（与 E-0274 事实⑤「FUN_6f138ee0(趟记录)」一致）。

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
/// 距离带计数；两地址的角色分工不在档，按登记原样承载）。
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

/// case0 分发体（E-0274 case0 已证——e0291 事实②；体级=E-0265 骨架）。
pub const FN_Q2_CASE0: u32 = 0x6f13_a0e0;
/// case1 分发体（own-body 不在档＝U1）。
pub const FN_Q2_CASE1: u32 = 0x6f19_8c00;
/// case2 分发体（own-body 不在档＝U1）。
pub const FN_Q2_CASE2: u32 = 0x6f19_dff0;
/// case3 分发体（own-body 不在档＝U1）。
pub const FN_Q2_CASE3: u32 = 0x6f19_bc20;
/// case4 分发体（own-body 不在档＝U1）。
pub const FN_Q2_CASE4: u32 = 0x6f13_a0b0;
/// case5 虚调槽偏移（档读形「记录自身 vt+0xc 虚调」＝槽 3；间接深度=U2）。
pub const Q2_CASE5_SLOT_OFF: u32 = 0xc;

/// q2 记录类型码→分发族（事实②六 case；>5 不在 switch＝不分发返回 None）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Q2DrawCase {
    /// case0 → `FUN_6f13a0e0`（E-0274 case0 已证）。
    Case0,
    /// case1 → `FUN_6f198c00`（体级=U1）。
    Case1,
    /// case2 → `FUN_6f19dff0`（体级=U1）。
    Case2,
    /// case3 → `FUN_6f19bc20`（体级=U1）。
    Case3,
    /// case4 → `FUN_6f13a0b0`（体级=U1）。
    Case4,
    /// case5 → 记录对象虚调（档读形 vt 槽 +0xc＝[`Q2_CASE5_SLOT_OFF`]；
    /// 间接深度=U2）。
    Case5VtableCall,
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
            Q2DrawCase::Case5VtableCall => None,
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
        5 => Some(Q2DrawCase::Case5VtableCall),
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
        assert_eq!(q2_dispatch(5), Some(Q2DrawCase::Case5VtableCall));
        assert_eq!(q2_dispatch(6), None);
        assert_eq!(q2_dispatch(u32::MAX), None);
        assert_eq!(Q2DrawCase::Case0.fn_anchor(), Some(FN_Q2_CASE0));
        assert_eq!(
            Q2DrawCase::Case5VtableCall.fn_anchor(),
            None,
            "case5=虚调无体锚（U2）"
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
