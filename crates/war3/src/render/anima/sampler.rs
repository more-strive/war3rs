//! E-0302 第 57 轮落码契约消费：采样核（帧范围构造＋定位＋分派）与菜单路径的序列上下文求值
//! （`anima.rs` 已超 1000 行——新增代码落本子模块）。
//!
//! **证据契约（`docs/evidence/e0302.md`「落码契约（第 57 轮修订）」；本面只做消费，零新取证）**：
//! 1. **帧范围**（契约 1；构造体 FUN_6f78a090）：每条非全局轨、每条序列 `{首帧,帧数}`＝游标单调闭区间
//!    ——自前驱游标起跳过键时<start 的键、再计键时≤end 的键；首序列从 0 起；共享端点键只归前驱
//!    序列；无序列的轨＝单伪范围 `{0,键数}`；全局轨不建逐序列范围（[`frame_ranges`]）。
//! 2. **节点轨**（契约 2；KGTR/KGSC `FUN_6f77aad0`、KGRT `FUN_6f77ae30`；定位 `FUN_6f789eb0`）：域内
//!    键数 n=0→不施加（位移 0／恒等旋转／单位缩放）；n=1→键值；n≥2→a＝域内时刻≤t 的末键；
//!    `a==首键 且 t(首键)>t`→a＝域内时刻≤end 的末键、帧内分母＝t−t(首键)；b＝(a==末键)?首键:a+1
//!    （末键后回绕首键插值）；跨度＝t(b)−t(a)，负则＋当前序列长；跨度 0→线型按 0（[`locate`]）。
//! 3. **标量轨**（契约 3；KGAO/KMTA/KGAC 经 `FUN_6f77a940`→`FUN_6f789eb0`→`FUN_6f77a720`）：定位同
//!    节点族；轨键数==0→不写；域内无键→首遍写缺省；已求值旗置位后 n≤1 不写（出参保持首遍值——
//!    产品无状态求值恒给首遍值）（[`sample_scalar`]）。
//! 4. **四元数分量序**（契约 4）：(x,y,z,w)——`anima::quat_to_mat3`。
//! 5. **全局序列钟**（契约 5；`FUN_6f77b8a0`，适用条件恒成立＝事实⑪）：time_g＝Σ每帧 delta mod dur
//!    （[`crate::render::anima_seqclock::SeqClock`] 承载）；全局支比较前先把键时刻减去该轨首键时刻
//!    （首键钉在钟 0——记录族构造体 `FUN_6f780270…970`／整数族 `FUN_6f780a70`，`e0302.md` 第 61 轮
//!    事实㉖＋修订稿契约 5）：a＝(键时刻−首键时刻)≤time_g 的末键，「首键前回绕」分支在引擎构造的记录上
//!    不可达、不实现；跨度负则＋**节点当前序列长**（非 dur）；不钳位。
//! 6. **节点局部位移含枢轴差**（契约 6；逐节点求值 `FUN_6f77fb40`＝平移体 `FUN_6f77bb80`→〔位组 0x38 看板臂〕→
//!    旋转体 `FUN_6f77b560`→〔位组 0x08／0x10／0x20 看板臂〕→缩放体 `FUN_6f77b620`，事实⑫⑭）：`t_local = KGTR 采样
//!    + P本 − P父`——与位移键有无无关、恒施加；根的父枢轴＝零；`W本 = D(s)·[BB]·S(q)·T(t_local)·W父`（行向量；
//!    `[BB]`＝看板修正，第 59 轮修订契约 9，位组为 0 时跳过）≡ 无看板时的列向量 `W父·T·R·S`
//!    （[`node_step`]／[`trs_local`]／[`Skeleton::evaluate_facing`]／[`Skeleton::evaluate_in_sequence`]）。
//! 7. **骨调色板**（第 59 轮修订契约 7；类型分派 `FUN_6f77db20` 的 BONE 臂，事实⑬⑱）：`palette[bone] = L·T(−P本)·W本`
//!    （`L`＝节点旗标位 0x40 的修正，契约 10；未置则 `L=I`），蒙皮 `v' = Σwᵢ·Wᵢ·(v − Pᵢ)`，多骨组＝组员条目等权
//!    平均（E-0276 ④）（[`Skeleton::bone_palette_band`]／[`bone_palette_entry`]／[`build_bone_palette_band`]）。
//! 8. **KGRT 插值**：lt=1 slerp、lt=2 squad、lt≥3 不写（恒等）；跨度 0／lt=0 帧拷贝。
//! - 分派（E-0276 事实①）：0=帧 A；1=线性；2=Hermite；3=Bezier；>3 不写。数值域：时刻／分母／跨度
//!   i32，帧内分＝`float32(分母/跨度)`（引擎 `cvtdq2ps`+`divss`）。
//! - 验收：`tests/anima_sampler_e0302.rs`（`evidence/summaries/e0302-sampler-emu.txt` B／F 节、
//!   `e0302-pivot-trs-emu.txt` E／F 节的引擎真实执行读数＋`e0302-corner-death-pose.txt` 语料读数）。
//!
//! **边界（如实，未证处不外推）**：定位缓存不建模——与引擎等价（`e0302.md` 第 61 轮事实㉔㉕：换序列经置序列体
//! 清已求值旗、缓存只是前向搜索的起点，第 57 轮无状态规则在引擎不变量下 0 不符）；全局支首键归零以「全局钟已对
//! 时长取模」为前提（[`crate::render::anima_seqclock::SeqClock`] 的走钟不变量）。整数族键（KMTF）只走
//! [`locate_u32`]／[`frame_ranges_u32`]（E-0303 契约 10；值＝帧 A 键值，不插值）。看板四臂与旗标位 0x40 修正自
//! 2026-11-28（菜单 M2 刀③）起经 [`Facing`] 消费（[`billboard`]；[`Skeleton::evaluate_facing`]／
//! [`Skeleton::bone_palette_band`]；[`Skeleton::evaluate_in_sequence`]／[`build_bone_palette_band`] 是不带看板的形，
//! 供对拍与不带参考向量的调用方）。「不继承」臂（旗标低三位）、门二支、相机锚定位 0x80 与非骨类型节点的矩阵来源
//! 不建模（第 59 轮契约 12；菜单语料零触）。相机键轨不走本模块（现行整轨采样在 Stand 内与引擎逐时刻等价——
//! `e0302.md` 第 59 轮事实㉒；`FUN_6f77d460` 是 TXAN 旋转轨采样体、非相机轨），对局实体路径的旧整轨入口
//! [`Skeleton::evaluate`]（不含枢轴差）亦不走本模块。

use super::billboard::{
    billboard_arm, lock_z_fix, root_axes, row34_to_xform, xform_to_row34, Facing, Row34,
};
use crate::model::{FlipbookKey, GenObject, KeyFrameF32, KeyTrackF32};

use super::{
    combine_group, eval_pair, mul, quat_slerp, quat_squad, quat_to_mat3, PaletteEntry, Skeleton,
    Xform, IDENTITY,
};

/// `globalSeqId==0xffffffff`＝非全局序列（轨头模板）。
const GSEQ_NONE: u32 = 0xffff_ffff;

/// 键时刻访问——帧范围构造与定位只读键时刻，浮点族键（KGTR／KGSC／KGRT／标量族）与整数族键
/// （KMTF，E-0303 第 61 轮事实㉘）共用同一套域规则（契约 1／2／3／5）。
trait KeyTimes {
    fn key_time(&self) -> u32;
}

impl KeyTimes for KeyFrameF32 {
    fn key_time(&self) -> u32 {
        self.time
    }
}

impl KeyTimes for FlipbookKey {
    fn key_time(&self) -> u32 {
        self.time
    }
}

/// 逐序列帧范围（FUN_6f78a090 构造）：`first`＝域首键下标、`count`＝域内键数。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TrackRange {
    pub first: usize,
    pub count: usize,
}

/// 契约 1：帧范围构造。`sequences` 为空 ⇒ 单伪范围 `{0,键数}`；全局轨不建逐序列范围（调用方不调）。
pub fn frame_ranges(frames: &[KeyFrameF32], sequences: &[(u32, u32)]) -> Vec<TrackRange> {
    frame_ranges_keys(frames, sequences)
}

/// 契约 1：整数族键（KMTF 翻页轨）的帧范围构造——同式（非全局轨建；全局轨调用方不建）。
pub fn frame_ranges_u32(keys: &[FlipbookKey], sequences: &[(u32, u32)]) -> Vec<TrackRange> {
    frame_ranges_keys(keys, sequences)
}

fn frame_ranges_keys<K: KeyTimes>(keys: &[K], sequences: &[(u32, u32)]) -> Vec<TrackRange> {
    let n = keys.len();
    if sequences.is_empty() {
        return vec![TrackRange { first: 0, count: n }];
    }
    let time = |i: usize| keys[i].key_time();
    let mut out = Vec::with_capacity(sequences.len());
    // 键游标跨序列只进不退（FUN_6f78a090 的 esi 不复位）。
    let mut cur = 0usize;
    for &(start, end) in sequences {
        while cur < n && time(cur) <= end && time(cur) < start {
            cur += 1;
        }
        let first = cur;
        let mut count = 0usize;
        while cur < n && time(cur) <= end {
            count += 1;
            cur += 1;
        }
        out.push(TrackRange { first, count });
    }
    out
}

/// 采样上下文（契约 1／5）：当前序列下标、该序列的绝对轴时刻（「区间起点＋帧内时间」，E-0302
/// 事实④）、GLBS 时长表与逐全局序列累加钟 time_g（两表同序）。
#[derive(Debug, Clone, Copy)]
pub struct SeqTime<'a> {
    pub seq: usize,
    pub t_abs: i64,
    pub global_durs: &'a [u32],
    pub global_times: &'a [u32],
}

/// 定位槽（`FUN_6f789eb0` 出参 `{帧 a,帧 b,帧内分}` 的无状态形）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SampleSite {
    pub a: usize,
    pub b: usize,
    /// 帧内分母（i32 域：t−t(a)；首键前重扫后＝t−t(首键)；可为负）。
    pub num: i32,
    /// 帧内分＝`float32(num/跨度)`；跨度 0 ⇒ 0。
    pub frac: f32,
    /// 有效线型（跨度 0 ⇒ 0＝帧 A 拷贝）。
    pub line_type: u32,
}

/// 域内时刻≤`time` 的末键下标（无则 `lo`；引擎前向扫描，键时升序前提下二分等价）。
fn last_le<K: KeyTimes>(keys: &[K], time: i64, lo: usize, hi: usize) -> usize {
    let k = keys[lo..hi].partition_point(|f| i64::from(f.key_time()) <= time);
    if k == 0 {
        lo
    } else {
        lo + k - 1
    }
}

fn seq_end(sequences: &[(u32, u32)], seq: usize) -> i64 {
    sequences.get(seq).map_or(0, |&(_, end)| i64::from(end))
}

fn seq_len(sequences: &[(u32, u32)], seq: usize) -> i64 {
    sequences
        .get(seq)
        .map_or(0, |&(s, e)| i64::from(e) - i64::from(s))
}

/// 跨度 `t(b)−t(a)`，负则＋`len`（当前序列长；回绕段）。
fn span_wrap(t_b: u32, t_a: u32, len: i64) -> i64 {
    let s = i64::from(t_b) - i64::from(t_a);
    if s < 0 {
        s + len
    } else {
        s
    }
}

/// 契约 2／3／5 定位：返回槽；`None`＝域内无键（或零键轨）——节点族不施加、标量族首遍写缺省。
/// `ranges`＝该轨的逐序列帧范围（全局轨传空表）；`sequences`＝SEQS 区间表（全局支的回绕跨度取
/// 节点当前序列长）。
pub fn locate(
    track: &KeyTrackF32,
    ranges: &[TrackRange],
    sequences: &[(u32, u32)],
    ctx: &SeqTime,
) -> Option<SampleSite> {
    locate_keys(
        &track.frames[..],
        track.global_seq_id,
        track.line_type,
        ranges,
        sequences,
        ctx,
    )
}

/// 整数族键（KMTF 翻页轨）的定位——与浮点族同一域规则（E-0303 第 61 轮事实㉘：整数采样体
/// `FUN_6f77d290` 共用定位体 `FUN_6f789eb0`）；线型字段恒 0。
pub fn locate_u32(
    keys: &[FlipbookKey],
    global_seq_id: u32,
    ranges: &[TrackRange],
    sequences: &[(u32, u32)],
    ctx: &SeqTime,
) -> Option<SampleSite> {
    locate_keys(keys, global_seq_id, 0, ranges, sequences, ctx)
}

fn locate_keys<K: KeyTimes>(
    keys: &[K],
    global_seq_id: u32,
    line_type: u32,
    ranges: &[TrackRange],
    sequences: &[(u32, u32)],
    ctx: &SeqTime,
) -> Option<SampleSite> {
    let n_all = keys.len();
    if n_all == 0 {
        return None;
    }
    let single = |i: usize, num: i64| SampleSite {
        a: i,
        b: i,
        num: num as i32,
        frac: 0.0,
        line_type: 0,
    };
    let (a, b, num, span) = if global_seq_id == GSEQ_NONE {
        let &TrackRange { first: lo, count } = ranges.get(ctx.seq)?;
        let hi = lo + count;
        if count == 0 {
            return None;
        }
        let t = ctx.t_abs;
        if count == 1 {
            return Some(single(lo, t - i64::from(keys[lo].key_time())));
        }
        let a0 = last_le(keys, t, lo, hi);
        let (a, num) = if a0 == lo && i64::from(keys[lo].key_time()) > t {
            // 时刻早于首键：帧 A＝域内末键，帧内分母＝t−t(首键)（沿回绕段外推）。
            (
                last_le(keys, seq_end(sequences, ctx.seq), lo, hi),
                t - i64::from(keys[lo].key_time()),
            )
        } else {
            (a0, t - i64::from(keys[a0].key_time()))
        };
        let b = if a == hi - 1 { lo } else { a + 1 };
        (
            a,
            b,
            num,
            span_wrap(
                keys[b].key_time(),
                keys[a].key_time(),
                seq_len(sequences, ctx.seq),
            ),
        )
    } else {
        // 全局支（契约 5 第 61 轮修订稿）：比较前把键时刻减去该轨首键时刻（首键钉在钟 0）。
        let g = global_seq_id as usize;
        let tg = i64::from(ctx.global_times.get(g).copied().unwrap_or(0));
        let t0 = i64::from(keys[0].key_time());
        if n_all == 1 {
            return Some(single(0, tg));
        }
        // rel(0)=0 ≤ tg（tg 取自 u32 钟）⇒ 帧内必有「rel≤tg」的键，「首键前回绕」分支不可达。
        let k = keys.partition_point(|f| i64::from(f.key_time()) - t0 <= tg);
        let a = k - 1;
        let num = tg - (i64::from(keys[a].key_time()) - t0);
        let b = if a == n_all - 1 { 0 } else { a + 1 };
        (
            a,
            b,
            num,
            span_wrap(
                keys[b].key_time(),
                keys[a].key_time(),
                seq_len(sequences, ctx.seq),
            ),
        )
    };
    let line_type = if span != 0 { line_type } else { 0 };
    let frac = if span != 0 {
        num as f32 / span as f32
    } else {
        0.0
    };
    Some(SampleSite {
        a,
        b,
        num: num as i32,
        frac,
        line_type,
    })
}

/// 槽→出参（节点 vec3 族：KGTR／KGSC）：`None`＝线型>3 不写（出参保持缺省）。
pub fn eval_vec3(track: &KeyTrackF32, site: &SampleSite) -> Option<Vec<f32>> {
    if site.line_type > 3 {
        return None;
    }
    let (a, b) = (&track.frames[site.a], &track.frames[site.b]);
    Some(eval_pair(site.line_type, a, b, site.frac))
}

/// 槽→出参（KGRT）：lt=1 slerp／lt=2 squad／lt=0 帧 A 拷贝；`None`＝lt≥3 不写（保持恒等）。
pub fn eval_quat(track: &KeyTrackF32, site: &SampleSite) -> Option<[f32; 4]> {
    let (a, b) = (&track.frames[site.a], &track.frames[site.b]);
    match site.line_type {
        1 => Some(quat_slerp(&a.values, &b.values, site.frac)),
        2 => Some(quat_squad(a, b, site.frac)),
        0 => Some([a.values[0], a.values[1], a.values[2], a.values[3]]),
        _ => None,
    }
}

/// 槽→出参（标量族 dim1）：`None`＝线型>3 不写。
pub fn eval_scalar(track: &KeyTrackF32, site: &SampleSite) -> Option<f32> {
    eval_vec3(track, site).and_then(|v| v.first().copied())
}

/// 契约 3 标量轨采样（`FUN_6f77a940(track, default, out)` 的无状态形）：`None`＝零键轨不写；域内无键
/// ⇒`Some(default)`（首遍写定值）；其余＝求值／线型>3 不写（`None`）。
pub fn sample_scalar(
    track: &KeyTrackF32,
    ranges: &[TrackRange],
    sequences: &[(u32, u32)],
    ctx: &SeqTime,
    default: f32,
) -> Option<f32> {
    if track.frames.is_empty() {
        return None;
    }
    match locate(track, ranges, sequences, ctx) {
        None => Some(default),
        Some(site) => eval_scalar(track, &site),
    }
}

/// 节点局部步（列向量 `T·R·S`；引擎 `FUN_6f77fb40` 行向量 `D(s)·S(q)·T(v)` 的转置对合——E-0302
/// 第 57 轮事实⑫）：`t`＝位移（含枢轴差时由调用方先加）、`q`＝(x,y,z,w)、`s`＝缩放。
pub fn trs_local(t: [f32; 3], q: [f32; 4], s: [f32; 3]) -> Xform {
    let rot = quat_to_mat3(&q);
    let mut m = IDENTITY;
    // 列主序：旋转×缩放（逐列缩放）+平移。
    for c in 0..3 {
        for r in 0..3 {
            m[c * 4 + r] = rot[c * 3 + r] * s[c];
        }
    }
    m[12] = t[0];
    m[13] = t[1];
    m[14] = t[2];
    m
}

/// 骨调色板条目 `T(−P)·W`（契约 7；E-0302 第 57 轮事实⑬：类型分派 `FUN_6f77db20` 的 BONE 臂把
/// `T(−P本)` 原地作用于节点世界矩阵后 12 浮点直拷进调色板）——列向量形 `W·T(−P)`：基向量不变、
/// 平移 `−= R·P`。蒙皮等价 `v' = W·(v−P)`（绕本节点枢轴）。**不是** 2026-11-20 回滚的
/// `T(p)·W·T(−p)`（`anima::pivot_compensate`，多一项 `+p`）。
pub fn bone_palette_entry(world: &Xform, pivot: [f32; 3]) -> PaletteEntry {
    let mut e = super::xform_to_palette_entry(world);
    // R·P（基向量列 0..2 内存序：e[0..3]／e[3..6]／e[6..9]）。
    let rp = [
        e[0] * pivot[0] + e[3] * pivot[1] + e[6] * pivot[2],
        e[1] * pivot[0] + e[4] * pivot[1] + e[7] * pivot[2],
        e[2] * pivot[0] + e[5] * pivot[1] + e[8] * pivot[2],
    ];
    e[9] -= rp[0];
    e[10] -= rp[1];
    e[11] -= rp[2];
    e
}

/// 骨调色板带（契约 7：逐节点先写 `T(−P)·W` 条目，再按 E-0276 事实④逐组等权平均；`pivots`＝
/// 逐带枢轴 [`Skeleton::pivots`]）。
pub fn build_bone_palette_band(
    members: &[Vec<usize>],
    world: &[Xform],
    pivots: &[[f32; 3]],
) -> Vec<PaletteEntry> {
    let entry_of = |n: usize| {
        bone_palette_entry(
            world.get(n).unwrap_or(&IDENTITY),
            pivots.get(n).copied().unwrap_or([0.0; 3]),
        )
    };
    members
        .iter()
        .map(|group| combine_group(group, &entry_of))
        .collect()
}

/// 序列上下文下的节点轨采样（契约 1／2／5／8／6）：不施加的轨取 `None`（位移 0／恒等旋转／单位缩放——三施加体
/// 的门：位移不测返回值、旋转与缩放返 0 且不施加）；局部位移 `t`＝KGTR 采样＋`pivot_delta`（契约 6：
/// `P本−P父`，与位移键有无无关、恒施加）。看板节点经 [`node_step`] 按引擎序逐步施加时用本函数取分量。
fn node_sampled_trs(
    node: &GenObject,
    ranges: &[Vec<TrackRange>; 3],
    sequences: &[(u32, u32)],
    ctx: &SeqTime,
    pivot_delta: [f32; 3],
) -> ([f32; 3], Option<[f32; 4]>, Option<[f32; 3]>) {
    let t = node
        .translation
        .as_ref()
        .filter(|k| k.dim() == 3)
        .and_then(|k| locate(k, &ranges[0], sequences, ctx))
        .and_then(|site| eval_vec3(node.translation.as_ref()?, &site))
        .map(|v| [v[0], v[1], v[2]])
        .unwrap_or([0.0; 3]);
    // 平移体 FUN_6f77bb80 末段：`v = t + P本 − P父`（项序同引擎）。
    let t = [
        t[0] + pivot_delta[0],
        t[1] + pivot_delta[1],
        t[2] + pivot_delta[2],
    ];
    let q = node
        .rotation
        .as_ref()
        .filter(|k| k.dim() == 4)
        .and_then(|k| locate(k, &ranges[1], sequences, ctx))
        .and_then(|site| eval_quat(node.rotation.as_ref()?, &site))
        .map(|v| [v[0], v[1], v[2], v[3]]);
    let s = node
        .scale
        .as_ref()
        .filter(|k| k.dim() == 3)
        .and_then(|k| locate(k, &ranges[2], sequences, ctx))
        .and_then(|site| eval_vec3(node.scale.as_ref()?, &site))
        .map(|v| [v[0], v[1], v[2]]);
    (t, q, s)
}

/// 无看板节点的局部变换（列向量 `T·R·S`；不施加的旋转／缩放轨取恒等／单位）。
fn node_local_sampled(
    node: &GenObject,
    ranges: &[Vec<TrackRange>; 3],
    sequences: &[(u32, u32)],
    ctx: &SeqTime,
    pivot_delta: [f32; 3],
) -> Xform {
    let (t, q, s) = node_sampled_trs(node, ranges, sequences, ctx, pivot_delta);
    trs_local(
        t,
        q.unwrap_or([0.0, 0.0, 0.0, 1.0]),
        s.unwrap_or([1.0, 1.0, 1.0]),
    )
}

/// 契约 6／9（第 59 轮修订）：逐节点求值 `FUN_6f77fb40`＝平移体→〔位组 0x38 看板臂〕→旋转体→〔位组 0x08／0x10／
/// 0x20 看板臂〕→缩放体（引擎式 [`Row34`]，行向量约定）。`parent`＝父终值（根＝模型世界矩阵）；`t_local`＝位移含
/// 枢轴差；`q`／`s`＝`None` 表示该轨不施加；`flags`＝节点旗标字节；`c`＝参考向量。「不继承」臂（低三位）不建模。
pub fn node_step(
    parent: &Row34,
    t_local: [f32; 3],
    q: Option<[f32; 4]>,
    s: Option<[f32; 3]>,
    flags: u32,
    c: &[f32; 3],
) -> Row34 {
    let mut m = *parent;
    // 平移体 FUN_6f77bb80：行 3 += t_local·R（R＝当前 3×3）。
    for j in 0..3 {
        m[9 + j] += t_local[0] * m[j] + t_local[1] * m[3 + j] + t_local[2] * m[6 + j];
    }
    let arm = flags & 0x38;
    if arm == 0x38 {
        billboard_arm(&mut m, arm, c);
    }
    if let Some(q) = q {
        super::billboard::apply_rotation(&mut m, &q);
    }
    if arm == 0x08 || arm == 0x10 || arm == 0x20 {
        billboard_arm(&mut m, arm, c);
    }
    if let Some(s) = s {
        // 缩放体 FUN_6f780230→FUN_6f1ab240：行 i ×= s_i；平移行不动。
        for i in 0..3 {
            for j in 0..3 {
                m[i * 3 + j] *= s[i];
            }
        }
    }
    m
}

impl Skeleton {
    /// SEQS 逐条区间 `(start,end)`（帧范围构造的序列表）。
    pub fn sequences(&self) -> &[(u32, u32)] {
        &self.sequences
    }

    /// GLBS 全局序列时长表（毫秒；逐序列钟 [`crate::render::anima_seqclock::SeqClock`] 的构造输入）。
    pub fn global_sequences(&self) -> &[u32] {
        &self.global_sequences
    }

    /// **序列上下文求值（不带看板）**（E-0302 第 57 轮契约 1／2／5／6／8）：按采样上下文（当前序列＋绝对轴时刻＋
    /// 全局序列累加钟）求全节点世界变换 `W本 = D·S·T(t+P本−P父)·W父`（列向量形 `W父·T·R·S`；契约 6 的枢轴差
    /// 已含；节点旗标位组的看板臂**不施加**——菜单路径用 [`Self::evaluate_facing`]）。与旧入口
    /// [`Skeleton::evaluate`] 的差别在采样语义与枢轴差——拓扑、备忘录递归与 `世界＝父×局部` 同构。
    pub fn evaluate_in_sequence(&self, ctx: &SeqTime) -> Vec<Xform> {
        self.evaluate_with(ctx, None)
    }

    /// **菜单路径求值入口（含看板臂）**（E-0302 第 59 轮修订契约 6／9）：同 [`Self::evaluate_in_sequence`]，另对
    /// 节点旗标位组（`&0x38`≠0）的节点在施加位换 3×3（[`node_step`]；父终值＝父的 `fb40` 终值，含父的看板臂）；
    /// 根节点自 `facing.root` 起（菜单路径恒等）。无位组节点与 [`Self::evaluate_in_sequence`] 走同一函数、逐位相同
    /// （根矩阵恒等时）。
    pub fn evaluate_facing(&self, ctx: &SeqTime, facing: &Facing) -> Vec<Xform> {
        self.evaluate_with(ctx, Some(facing))
    }

    fn evaluate_with(&self, ctx: &SeqTime, facing: Option<&Facing>) -> Vec<Xform> {
        let n = self.nodes.len();
        let mut world = vec![None; n];
        let mut visiting = vec![false; n];
        for i in 0..n {
            self.eval_node_with(i, ctx, facing, &mut world, &mut visiting);
        }
        world.into_iter().map(|w| w.unwrap_or(IDENTITY)).collect()
    }

    /// 带下标→节点旗标（文件域 `GenObject::flags`；运行期旗标字节＝其低字节——按文件域对合承载）。
    pub fn node_flags(&self, i: usize) -> u32 {
        self.nodes.get(i).map_or(0, |n| n.flags)
    }

    /// 带下标→节点名（文件域名）。
    pub fn node_name(&self, i: usize) -> &str {
        self.nodes.get(i).map_or("", |n| n.name.as_str())
    }

    /// 第 59 轮修订契约 7／10：骨调色板带 `L·T(−P本)·W本`——逐节点先写 `T(−P)·W` 条目（[`bone_palette_entry`]），
    /// 节点旗标位 0x40 置时再经 [`lock_z_fix`]（根轴与根平移行取自 `facing.root`；类型分派 BONE 臂里 `T(−P)` 之后、
    /// 调色板拷贝之前），再按 E-0276 事实④逐组等权平均。位 0x40 未置的成员与 [`build_bone_palette_band`] 逐位相同。
    /// `world` 须是与 `facing` 同一路求出的世界矩阵（[`Self::evaluate_facing`]）。
    pub fn bone_palette_band(
        &self,
        members: &[Vec<usize>],
        world: &[Xform],
        facing: &Facing,
    ) -> Vec<PaletteEntry> {
        let (axes, root_t) = root_axes(&facing.root);
        let entry_of = |n: usize| {
            let mut e = bone_palette_entry(
                world.get(n).unwrap_or(&IDENTITY),
                self.pivots.get(n).copied().unwrap_or([0.0; 3]),
            );
            if self.nodes.get(n).is_some_and(|node| node.flags & 0x40 != 0) {
                lock_z_fix(&mut e, facing.c, &axes, root_t);
            }
            e
        };
        members
            .iter()
            .map(|group| combine_group(group, &entry_of))
            .collect()
    }

    /// 契约 6：`P本 − P父`（行走器 FUN_6f77e290 把本帧项枢轴与上一帧项枢轴交给平移体；根的
    /// 「父枢轴」＝调用方所清的零向量；带外父 id＝根承载同取零）。
    fn pivot_delta(&self, i: usize) -> [f32; 3] {
        let own = self.pivots[i];
        match self.parents[i] {
            usize::MAX => own,
            p => {
                let par = self.pivots[p];
                [own[0] - par[0], own[1] - par[1], own[2] - par[2]]
            }
        }
    }

    /// 备忘录递归求值单节点（父链深度优先）。`facing`＝`Some` 时带看板臂（位组节点经 [`node_step`]，根自
    /// `facing.root` 起）；`None`＝[`Self::evaluate_in_sequence`] 的形。
    fn eval_node_with(
        &self,
        i: usize,
        ctx: &SeqTime,
        facing: Option<&Facing>,
        world: &mut [Option<Xform>],
        visiting: &mut [bool],
    ) -> Xform {
        if let Some(w) = world[i] {
            return w;
        }
        let flags = self.nodes[i].flags;
        let billboard = facing.filter(|_| flags & 0x38 != 0);
        let p = self.parents[i];
        let w = if visiting[i] {
            // 环＝语料零样本面：按根局部承载（同旧入口 eval_node）。
            debug_assert!(false, "父链环（语料零样本）：节点带位 {i}");
            match billboard {
                Some(facing) => {
                    let (t, q, s) = node_sampled_trs(
                        &self.nodes[i],
                        &self.ranges[i],
                        &self.sequences,
                        ctx,
                        self.pivot_delta(i),
                    );
                    row34_to_xform(&node_step(
                        &xform_to_row34(&IDENTITY),
                        t,
                        q,
                        s,
                        flags,
                        &facing.c,
                    ))
                }
                None => node_local_sampled(
                    &self.nodes[i],
                    &self.ranges[i],
                    &self.sequences,
                    ctx,
                    self.pivot_delta(i),
                ),
            }
        } else {
            visiting[i] = true;
            let w = match billboard {
                Some(facing) => {
                    // 看板节点：按引擎序在行主序 3×4 上逐步施加（父终值＝父的 fb40 终值，含父的看板臂）。
                    let (t, q, s) = node_sampled_trs(
                        &self.nodes[i],
                        &self.ranges[i],
                        &self.sequences,
                        ctx,
                        self.pivot_delta(i),
                    );
                    let base = match p {
                        usize::MAX => facing.root,
                        p => self.eval_node_with(p, ctx, Some(facing), world, visiting),
                    };
                    row34_to_xform(&node_step(
                        &xform_to_row34(&base),
                        t,
                        q,
                        s,
                        flags,
                        &facing.c,
                    ))
                }
                None => {
                    let local = node_local_sampled(
                        &self.nodes[i],
                        &self.ranges[i],
                        &self.sequences,
                        ctx,
                        self.pivot_delta(i),
                    );
                    match p {
                        usize::MAX => match facing {
                            Some(f) if f.root != IDENTITY => mul(&f.root, &local),
                            _ => local,
                        },
                        p => mul(
                            &self.eval_node_with(p, ctx, facing, world, visiting),
                            &local,
                        ),
                    }
                }
            };
            visiting[i] = false;
            w
        };
        world[i] = Some(w);
        w
    }
}
