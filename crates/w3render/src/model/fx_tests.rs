//! 粒子 UV 集格与帧序的合成单测（R5.8）。
//!
//! 守的是 fx 模块里两处「看着简单、错了不会报错只会画错」的算术：
//! `uv_cell`（格号 → 四角 UV）与 `cell_span`（帧序 → 格号）。
//! 真语料侧的计数锁在 `tests/particle_uv_corpus.rs`。

use super::{cell_span, uv_cell};

/// 从 1×`columns` 的条带集里反解格号（u0 × columns）。
fn cell_of(iv: [u32; 3], t: f32, rows: u32, columns: u32) -> u32 {
    let (u, ..) = cell_span(iv, t, rows, columns);
    (u * columns as f32).round() as u32
}

/// 8×8 集：64 个格必须互不重叠且铺满 [0,1]²。
#[test]
fn uv_cell_tiles_the_atlas_without_overlap() {
    let step = 1.0 / 8.0;
    let mut seen = std::collections::BTreeSet::new();
    for cell in 0..64u32 {
        let (u0, v0, w, h) = uv_cell(cell, 8, 8);
        assert!((w - step).abs() < 1e-6, "格宽应为 1/8，实得 {w}");
        assert!((h - step).abs() < 1e-6, "格高应为 1/8，实得 {h}");
        assert!((0.0..1.0).contains(&u0) && (0.0..1.0).contains(&v0));
        assert!(
            u0 + w <= 1.0 + 1e-6 && v0 + h <= 1.0 + 1e-6,
            "格越界：{u0},{v0}"
        );
        // 用格号量化成整数坐标，验证一一映射（不重叠、无空洞）
        let key = ((u0 / step).round() as u32, (v0 / step).round() as u32);
        assert!(seen.insert(key), "格 {cell} 与已有格重叠于 {key:?}");
    }
    assert_eq!(seen.len(), 64, "64 格应覆盖 64 个不同位置");
}

/// 行列序：**行优先**——第 `columns` 格才换行（写反了贴图会整体转置）。
#[test]
fn uv_cell_is_row_major() {
    assert_eq!(uv_cell(0, 8, 8), (0.0, 0.0, 0.125, 0.125));
    let (u, v, ..) = uv_cell(7, 8, 8);
    assert!(
        (u - 0.875).abs() < 1e-6 && v.abs() < 1e-6,
        "格 7 应在首行末列"
    );
    let (u, v, ..) = uv_cell(8, 8, 8);
    assert!(u.abs() < 1e-6 && (v - 0.125).abs() < 1e-6, "格 8 应换行");
}

/// `rows`/`columns` 为 0 的脏数据按 1 处理（整张贴图一格），不能除零。
///
/// 这里**不**把越界格号钳进网格——那是 `cell_span` 的兜底职责，`uv_cell`
/// 只负责「格号 → UV」，被它悄悄夹住会让数据问题永远不露头。
#[test]
fn uv_cell_treats_zero_grid_as_single_cell() {
    assert_eq!(uv_cell(0, 0, 0), (0.0, 0.0, 1.0, 1.0));
    let (u, v, w, h) = uv_cell(3, 0, 0);
    assert_eq!((u, w, h), (0.0, 1.0, 1.0));
    assert!(v.is_finite(), "行号不应为 NaN/Inf");
}

/// `start == end`：无论生命进度如何都停在那一格（语料里 1159 个发射器如此）。
#[test]
fn cell_span_pins_to_start_when_span_is_zero() {
    for t in [0.0, 0.3, 0.5, 1.0, 2.0] {
        assert_eq!(cell_of([5, 5, 0], t, 1, 64), 5, "应恒为格 5，t={t}");
        // 循环次数非 1 也不能让它动起来（span 为 0 时先命中 span==0 分支）
        assert_eq!(cell_of([5, 5, 9], t, 1, 64), 5);
    }
}

/// `repeat <= 1`：格号按**生命进度**推进，端点分别落在 start / end，越界钳住。
#[test]
fn cell_span_follows_life_fraction_when_playing_once() {
    for rep in [0, 1] {
        let iv = [0, 32, rep];
        assert_eq!(cell_of(iv, 0.0, 1, 64), 0, "出生时取首帧（rep={rep}）");
        assert_eq!(cell_of(iv, 0.5, 1, 64), 16, "半程取中帧（rep={rep}）");
        assert_eq!(cell_of(iv, 1.0, 1, 64), 32, "寿终取末帧（rep={rep}）");
        assert_eq!(
            cell_of(iv, 2.0, 1, 64),
            32,
            "超过 1.0 钳到末帧（rep={rep}）"
        );
        assert_eq!(cell_of(iv, -1.0, 1, 64), 0, "负数钳到首帧（rep={rep}）");
    }
}

/// `repeat > 1`：按「生命期内播几遍」循环——半程回到首帧是判据。
#[test]
fn cell_span_loops_by_play_count() {
    // 0..10 共 11 帧，播两遍：0 → 首帧，1/4 → 中段，1/2 → 回卷首帧，3/4 → 再中段
    let iv = [0, 10, 2];
    assert_eq!(cell_of(iv, 0.0, 1, 64), 0);
    assert_eq!(cell_of(iv, 0.25, 1, 64), 5);
    assert_eq!(cell_of(iv, 0.5, 1, 64), 0, "半程应回卷（播两遍）");
    assert_eq!(cell_of(iv, 0.75, 1, 64), 5);
    assert_eq!(cell_of(iv, 1.0, 1, 64), 0, "寿终回卷");
}

/// 帧号越出集格时钳进集内（语料 23 个建筑烟囱写 `0..25` 却只声明 2×2/4×4）。
#[test]
fn cell_span_clamps_frames_outside_the_atlas() {
    let iv = [0, 25, 2];
    for t in [0.0, 0.1, 0.25, 0.5, 0.9, 1.0] {
        let (u, v, w, h) = cell_span(iv, t, 2, 2);
        assert!(
            (0.0..1.0).contains(&u) && (0.0..1.0).contains(&v),
            "t={t} 采样点出界：({u},{v})"
        );
        assert_eq!((w, h), (0.5, 0.5), "格宽高仍按 2×2");
    }
    // t=0.25：0..25 播两遍走到第 13 格 → 钳到最后格（下标 3 = 右下角）
    let (u, v, ..) = cell_span(iv, 0.25, 2, 2);
    assert!(
        (u - 0.5).abs() < 1e-6 && (v - 0.5).abs() < 1e-6,
        "应落在末格"
    );
}
