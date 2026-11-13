//! E-0107 diff 三维指标（ADR-0001 §决策 4 + K1 五裁决口径，2026-11-11 定案）。
//!
//! - **帧序列**（K1 裁决 1「从严分期」）：UI 面（无 3D）逐位哈希比对——
//!   同序位 `(width, height, sha256)` 全等才算命中；`FrameDiffConfig::collapse_runs`
//!   提供可选「连续同帧游程坍缩」归一（双端捕获帧率不一致时的口径接口，
//!   是否作为某场景验收口径随首个真实双端捕获标定回填，本刀不定验收结论）。
//!   3D 特征哈希口径 S3 起按 ADR 增补，不在本刀。
//! - **音频**（K1 裁决 2）：滑窗对齐后哈希——窗口宽度=接口参数
//!   [`PcmDiffConfig::window_segments`]（按段序号计）；**标定前不写任何音频
//!   验收断言**，本函数只产出报告，不定「通过=验收」语义。
//! - **事件**（K1 裁决 3）：精确序列相等 + 帧级 Δt 对齐——事件时刻按帧边界
//!   量化（两侧各自映射到捕获帧序号），比较帧序号差；不做毫秒级容差。
//!
//! 全部纯函数：输入事实流切片 → 输出报告，无时钟、无随机源、无 IO。

use super::schema::{EventRecord, FrameHash, PcmSegmentHash};

// ── 帧维度 ──

/// 帧比对配置。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameDiffConfig {
    /// `true`：比对前对两侧各自做连续同帧游程坍缩（fps 归一接口）；
    /// `false`（缺省）：原始逐位口径。
    pub collapse_runs: bool,
}

impl Default for FrameDiffConfig {
    fn default() -> Self {
        FrameDiffConfig {
            collapse_runs: false,
        }
    }
}

/// 帧序列比对报告。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameDiffReport {
    /// 全等（计数相等且所有序位哈希一致）。
    pub pass: bool,
    pub counts_equal: bool,
    pub a_count: usize,
    pub b_count: usize,
    /// 实际逐位比较的对数（min(a, b)）。
    pub compared_pairs: usize,
    /// 首个不一致的对位序号（0 基；坍缩后口径下为坍缩序列序号）。
    pub first_mismatch_index: Option<usize>,
}

/// 帧序列比对（UI 面从严逐位）。
pub fn diff_frames(a: &[FrameHash], b: &[FrameHash], cfg: FrameDiffConfig) -> FrameDiffReport {
    let (a, b) = if cfg.collapse_runs {
        (collapse_frame_runs(a), collapse_frame_runs(b))
    } else {
        (a.to_vec(), b.to_vec())
    };
    let counts_equal = a.len() == b.len();
    let compared_pairs = a.len().min(b.len());
    let mut first_mismatch_index = None;
    for i in 0..compared_pairs {
        let (fa, fb) = (&a[i], &b[i]);
        if fa.width != fb.width || fa.height != fb.height || fa.sha256 != fb.sha256 {
            first_mismatch_index = Some(i);
            break;
        }
    }
    FrameDiffReport {
        pass: counts_equal && first_mismatch_index.is_none(),
        counts_equal,
        a_count: a.len(),
        b_count: b.len(),
        compared_pairs,
        first_mismatch_index,
    }
}

/// 连续同帧游程坍缩：`(width, height, sha256)` 三元连续相同视为同一逻辑帧，
/// 保留游程首帧（其 `t_us`），序号按坍缩结果从 0 重排。
pub fn collapse_frame_runs(frames: &[FrameHash]) -> Vec<FrameHash> {
    let mut out: Vec<FrameHash> = Vec::new();
    for f in frames {
        match out.last() {
            Some(last)
                if last.width == f.width && last.height == f.height && last.sha256 == f.sha256 => {}
            _ => {
                let mut c = f.clone();
                c.index = out.len() as u32;
                out.push(c);
            }
        }
    }
    out
}

// ── 音频维度 ──

/// PCM 滑窗对齐配置。`window_segments` = 允许的对齐滑窗宽度（段序号计）：
/// `0` = 严格同位对齐（缺省）；宽度标定值随首个音频场景实测回填（K1 裁决 2），
/// 本刀不设非零缺省、不写音频验收断言。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PcmDiffConfig {
    pub window_segments: usize,
}

impl Default for PcmDiffConfig {
    fn default() -> Self {
        PcmDiffConfig { window_segments: 0 }
    }
}

/// PCM 段序列比对报告。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PcmDiffReport {
    /// 双侧均无未对齐段（口径「对齐即全对」；本刀不将其上升为验收断言）。
    pub pass: bool,
    /// 双侧非空时首段格式串一致（不一致则一切对齐无意义，直接失配）。
    pub format_consistent: bool,
    pub a_count: usize,
    pub b_count: usize,
    /// 对齐成功的 `(a 序号, b 序号)` 对。
    pub aligned_pairs: Vec<(usize, usize)>,
    pub unmatched_a: Vec<usize>,
    pub unmatched_b: Vec<usize>,
}

/// PCM 段序列滑窗对齐比对（贪心两指针，确定性）。
///
/// 算法：`a` 逐段推进；对 `a[i]` 在 `b[j ..= j+window]` 内找首个 `sha256`
/// 相等段，命中则记对齐对并把 `j` 推进到命中段之后；未命中则记 `a[i]`
/// 失配（`j` 不动）。遍历完后 `b[j..]` 全记失配。段内容单元 = `sha256`
/// 全等（样本数/格式已编入哈希内容；格式串另由 [`PcmDiffReport::format_consistent`] 单独把关）。
pub fn diff_pcm(a: &[PcmSegmentHash], b: &[PcmSegmentHash], cfg: PcmDiffConfig) -> PcmDiffReport {
    let format_consistent = match (a.first(), b.first()) {
        (Some(fa), Some(fb)) => fa.format == fb.format,
        _ => true, // 空侧不判格式
    };
    let mut aligned_pairs = Vec::new();
    let mut unmatched_a = Vec::new();
    let mut j = 0usize;
    for (i, sa) in a.iter().enumerate() {
        let mut hit = None;
        for k in j..=j.saturating_add(cfg.window_segments) {
            match b.get(k) {
                Some(sk) if sk.sha256 == sa.sha256 => {
                    hit = Some(k);
                    break;
                }
                Some(_) => continue,
                None => break, // 越过 b 尾，窗内无更多候选
            }
        }
        match hit {
            Some(k) => {
                aligned_pairs.push((i, k));
                j = k + 1;
            }
            None => unmatched_a.push(i),
        }
    }
    let unmatched_b: Vec<usize> = (j..b.len()).collect();
    PcmDiffReport {
        pass: format_consistent && unmatched_a.is_empty() && unmatched_b.is_empty(),
        format_consistent,
        a_count: a.len(),
        b_count: b.len(),
        aligned_pairs,
        unmatched_a,
        unmatched_b,
    }
}

// ── 事件维度 ──

/// 事件比对配置：帧级 Δt 容差上限（帧序号差的最大允许值）。
/// 缺省 0 = 事件必须落在同一帧边界内（K1 裁决 3：帧边界为 Δt 单位，
/// 不做毫秒级容差）；是否放宽随标定回填，本刀不设非零缺省。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventDiffConfig {
    pub max_frame_slip: u32,
}

impl Default for EventDiffConfig {
    fn default() -> Self {
        EventDiffConfig { max_frame_slip: 0 }
    }
}

/// 事件流比对报告。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventDiffReport {
    /// 载荷精确序列相等（序位一一全等）。
    pub sequence_equal: bool,
    pub a_count: usize,
    pub b_count: usize,
    /// 首个载荷不一致的对位序号。
    pub first_sequence_mismatch: Option<usize>,
    /// 成功映射到两侧帧边界的对数。
    pub mapped_pairs: usize,
    /// 任一侧无法映射到帧边界（无帧/事件早于首帧）的对数——不可比，计入
    /// 后 `pass` 即不成立（报告「未可比」而非「差值超限」，看本字段分辨）。
    pub unmapped_pairs: usize,
    /// 映射对中的最大帧序号差。
    pub max_mapped_slip: Option<u32>,
    /// 所有映射对帧序号差 ≤ `max_frame_slip`。
    pub slip_within_limit: bool,
    /// `sequence_equal && slip_within_limit && unmapped_pairs == 0`。
    pub pass: bool,
}

/// 事件流比对：精确序列相等 + 帧级 Δt 对齐。
///
/// 帧边界量化：`t` 归属「捕获时刻 ≤ t 的最后一帧」的序号（首帧之前无归属）。
/// 序列不相等时 Δt 部分仍对已可比的相等前缀/后位对报告——不对失配载荷
/// 计算帧差（载荷不同即无配对语义）。
pub fn diff_events(
    a: &[EventRecord],
    b: &[EventRecord],
    frames_a: &[FrameHash],
    frames_b: &[FrameHash],
    cfg: EventDiffConfig,
) -> EventDiffReport {
    let sequence_equal = a.len() == b.len()
        && a.iter()
            .zip(b.iter())
            .all(|(ea, eb)| ea.payload == eb.payload);
    let mut first_sequence_mismatch = None;
    for (i, (ea, eb)) in a.iter().zip(b.iter()).enumerate() {
        if ea.payload != eb.payload {
            first_sequence_mismatch = Some(i);
            break;
        }
    }

    let mut mapped_pairs = 0usize;
    let mut unmapped_pairs = 0usize;
    let mut max_mapped_slip: Option<u32> = None;
    let mut slip_within_limit = true;
    if sequence_equal {
        for (ea, eb) in a.iter().zip(b.iter()) {
            let ia = frame_boundary_index(frames_a, ea.t_us);
            let ib = frame_boundary_index(frames_b, eb.t_us);
            match (ia, ib) {
                (Some(x), Some(y)) => {
                    mapped_pairs += 1;
                    // 帧序号为 u32；序号差按 u32 域计（越界饱和到 u32::MAX）。
                    let slip = u32::try_from(x.abs_diff(y)).unwrap_or(u32::MAX);
                    if slip > cfg.max_frame_slip {
                        slip_within_limit = false;
                    }
                    max_mapped_slip = Some(max_mapped_slip.map_or(slip, |m| m.max(slip)));
                }
                _ => unmapped_pairs += 1,
            }
        }
    } else {
        // 序列不等：无配对语义，Δt 不评。
        slip_within_limit = false;
    }

    EventDiffReport {
        pass: sequence_equal && slip_within_limit && unmapped_pairs == 0,
        sequence_equal,
        a_count: a.len(),
        b_count: b.len(),
        first_sequence_mismatch,
        mapped_pairs,
        unmapped_pairs,
        max_mapped_slip,
        slip_within_limit,
    }
}

/// 时刻 → 帧边界序号：捕获时刻 ≤ `t_us` 的最后一帧序号；
/// 早于首帧或无帧时 `None`（晚于末帧归末帧边界）。
pub fn frame_boundary_index(frames: &[FrameHash], t_us: u64) -> Option<usize> {
    let first = frames.first()?;
    if t_us < first.t_us {
        return None;
    }
    // 帧序按 t_us 升序（schema 侧序号即捕获序）；线性扫（帧量有限）。
    let mut idx = 0usize;
    for (i, f) in frames.iter().enumerate() {
        if f.t_us <= t_us {
            idx = i;
        } else {
            break;
        }
    }
    Some(idx)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(idx: u32, t_us: u64, sha: &str) -> FrameHash {
        FrameHash {
            index: idx,
            t_us,
            width: 4,
            height: 4,
            sha256: sha.to_string(),
            arrival_epoch_us: None,
        }
    }

    fn seg(idx: u32, t_us: u64, sha: &str) -> PcmSegmentHash {
        PcmSegmentHash {
            index: idx,
            t_us,
            samples_per_channel: 100,
            format: "f32le_48000_2".into(),
            sha256: sha.to_string(),
            boundary_epoch_us: None,
        }
    }

    fn ev(t_us: u64, vk: u16) -> EventRecord {
        EventRecord {
            t_us,
            payload: super::super::schema::EventPayload::KeyDown { vk },
        }
    }

    // ── 帧维度 ──

    #[test]
    fn frames_strict_equal_passes() {
        let a = vec![frame(0, 0, "aa"), frame(1, 10, "bb"), frame(2, 20, "cc")];
        let b = vec![frame(0, 1, "aa"), frame(1, 12, "bb"), frame(2, 21, "cc")];
        let r = diff_frames(&a, &b, FrameDiffConfig::default());
        assert!(r.pass);
        assert_eq!(r.compared_pairs, 3);
        assert!(r.first_mismatch_index.is_none());
    }

    #[test]
    fn frames_single_bit_difference_fails_at_position() {
        let a = vec![frame(0, 0, "aa"), frame(1, 10, "bb"), frame(2, 20, "cc")];
        let b = vec![frame(0, 1, "aa"), frame(1, 12, "bd"), frame(2, 21, "cc")];
        let r = diff_frames(&a, &b, FrameDiffConfig::default());
        assert!(!r.pass);
        assert_eq!(r.first_mismatch_index, Some(1));
    }

    #[test]
    fn frames_count_mismatch_fails() {
        let a = vec![frame(0, 0, "aa"), frame(1, 10, "bb")];
        let b = vec![frame(0, 0, "aa")];
        let r = diff_frames(&a, &b, FrameDiffConfig::default());
        assert!(!r.pass);
        assert!(!r.counts_equal);
    }

    #[test]
    fn frames_collapse_normalizes_fps_difference() {
        // a 以 2 倍采样率捕到同内容：重复帧游程坍缩后与 b 全等。
        let a = vec![
            frame(0, 0, "aa"),
            frame(1, 5, "aa"),
            frame(2, 10, "bb"),
            frame(3, 15, "bb"),
            frame(4, 20, "cc"),
        ];
        let b = vec![frame(0, 0, "aa"), frame(1, 10, "bb"), frame(2, 20, "cc")];
        assert!(!diff_frames(&a, &b, FrameDiffConfig::default()).pass);
        let r = diff_frames(
            &a,
            &b,
            FrameDiffConfig {
                collapse_runs: true,
            },
        );
        assert!(r.pass, "{r:?}");
    }

    // ── 音频维度 ──

    #[test]
    fn pcm_exact_alignment_window_zero() {
        let a = vec![seg(0, 0, "s1"), seg(1, 1, "s2")];
        let b = vec![seg(0, 0, "s1"), seg(1, 1, "s2")];
        let r = diff_pcm(&a, &b, PcmDiffConfig::default());
        assert!(r.pass);
        assert_eq!(r.aligned_pairs, vec![(0, 0), (1, 1)]);
    }

    #[test]
    fn pcm_shift_within_window_aligns() {
        // b 在开头多一段（时间偏移 ≤ 窗口）：滑窗内重新对齐。
        let a = vec![seg(0, 0, "s2"), seg(1, 1, "s3")];
        let b = vec![seg(0, 0, "s1"), seg(1, 1, "s2"), seg(2, 2, "s3")];
        let strict = diff_pcm(&a, &b, PcmDiffConfig::default());
        assert!(!strict.pass);
        let r = diff_pcm(&a, &b, PcmDiffConfig { window_segments: 1 });
        assert!(r.pass, "{r:?}");
        assert_eq!(r.aligned_pairs, vec![(0, 1), (1, 2)]);
    }

    #[test]
    fn pcm_shift_beyond_window_fails() {
        let a = vec![seg(0, 0, "s5")];
        let b = vec![
            seg(0, 0, "s1"),
            seg(1, 1, "s2"),
            seg(2, 2, "s3"),
            seg(3, 3, "s5"),
        ];
        let r = diff_pcm(&a, &b, PcmDiffConfig { window_segments: 2 });
        assert!(!r.pass);
        assert_eq!(r.aligned_pairs, vec![]);
        assert_eq!(r.unmatched_a, vec![0]);
        assert_eq!(r.unmatched_b, vec![0, 1, 2, 3]);
    }

    #[test]
    fn pcm_format_mismatch_reports_inconsistent() {
        let mut a = seg(0, 0, "s1");
        a.format = "f32le_44100_2".into();
        let b = seg(0, 0, "s1");
        let r = diff_pcm(&[a], &[b], PcmDiffConfig::default());
        assert!(!r.format_consistent);
        assert!(!r.pass);
    }

    // ── 事件维度 ──

    #[test]
    fn events_same_frame_boundary_passes() {
        let frames = vec![
            frame(0, 0, "f0"),
            frame(1, 16_000, "f1"),
            frame(2, 33_000, "f2"),
        ];
        // 两侧事件绝对时刻不同（10ms vs 12ms），同落帧 0 边界内。
        let a = vec![ev(10_000, 13)];
        let b = vec![ev(12_000, 13)];
        let r = diff_events(&a, &b, &frames, &frames, EventDiffConfig::default());
        assert!(r.pass, "{r:?}");
        assert_eq!(r.mapped_pairs, 1);
        assert_eq!(r.max_mapped_slip, Some(0));
    }

    #[test]
    fn events_across_frame_boundary_fails_at_slip_zero() {
        let frames = vec![frame(0, 0, "f0"), frame(1, 16_000, "f1")];
        let a = vec![ev(10_000, 13)];
        let b = vec![ev(17_000, 13)];
        let r = diff_events(&a, &b, &frames, &frames, EventDiffConfig::default());
        assert!(!r.pass);
        assert_eq!(r.max_mapped_slip, Some(1));
        assert!(!r.slip_within_limit);
    }

    #[test]
    fn events_slip_within_relaxed_limit_passes() {
        let frames = vec![frame(0, 0, "f0"), frame(1, 16_000, "f1")];
        let a = vec![ev(10_000, 13)];
        let b = vec![ev(17_000, 13)];
        let r = diff_events(
            &a,
            &b,
            &frames,
            &frames,
            EventDiffConfig { max_frame_slip: 1 },
        );
        assert!(r.pass, "{r:?}");
    }

    #[test]
    fn events_payload_mismatch_fails_sequence() {
        let frames = vec![frame(0, 0, "f0")];
        let a = vec![ev(10_000, 13)];
        let b = vec![ev(10_000, 27)];
        let r = diff_events(&a, &b, &frames, &frames, EventDiffConfig::default());
        assert!(!r.sequence_equal);
        assert!(!r.pass);
        assert_eq!(r.first_sequence_mismatch, Some(0));
    }

    #[test]
    fn events_unmapped_pairs_fail_pass_but_reported() {
        // 事件早于首帧：不可比 → pass 不成立，unmapped_pairs 计数可辨。
        let frames = vec![frame(0, 5_000, "f0")];
        let a = vec![ev(1_000, 13)];
        let b = vec![ev(1_000, 13)];
        let r = diff_events(&a, &b, &frames, &frames, EventDiffConfig::default());
        assert!(r.sequence_equal);
        assert_eq!(r.unmapped_pairs, 1);
        assert!(!r.pass);
    }

    #[test]
    fn additive_optional_fields_never_affect_diff() {
        // 加法扩展（K2 标定期）：可选字段（arrival_epoch_us/boundary_epoch_us）
        // 一侧有值一侧 None（=新格式对旧格式捕获），帧/段口径不感知，照常全过。
        let mut new_frame = frame(0, 10, "fa");
        new_frame.arrival_epoch_us = Some(1_760_000_000_000_010);
        let old_frame = frame(0, 10, "fa");
        assert!(diff_frames(&[old_frame], &[new_frame], FrameDiffConfig::default()).pass);

        let mut new_seg = seg(0, 0, "sa");
        new_seg.boundary_epoch_us = Some(1_760_000_000_000_000);
        let old_seg = seg(0, 0, "sa");
        assert!(diff_pcm(&[old_seg], &[new_seg], PcmDiffConfig::default()).pass);
    }
}
