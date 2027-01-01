use super::*;
use crate::loader::installroot::{hex_lower, Sha256};

// ── 接缝逐点审计（地表角点 vs 悬崖节点顶点） ──

/// 单个特殊格角点的最近悬崖顶点匹配结果。
#[derive(Debug, Clone, PartialEq)]
pub struct SeamPoint {
    pub cell: (u32, u32),
    /// 角号（0..4，顺序 `x,y = (0,0),(1,0),(0,1),(1,1)`）。
    pub corner: u8,
    /// 地表角点世界坐标 `[x, y, z_full]`。
    pub ground: [f32; 3],
    /// 最近悬崖节点顶点（无邻近顶点＝None）。
    pub cliff: Option<[f32; 3]>,
    /// 与最近悬崖顶点的三维欧氏距离（`f32::INFINITY`＝无邻近顶点）。
    pub distance: f32,
    /// 归属（条目序、节点序、顶点序）。
    pub entry: Option<usize>,
    pub node: Option<usize>,
    pub vertex: Option<usize>,
    /// 距离超过阈值。
    pub beyond_threshold: bool,
}

/// 接缝逐点审计结果（确定性输出）。
#[derive(Debug, Clone, PartialEq)]
pub struct SeamAudit {
    pub threshold: f32,
    pub special_cells: usize,
    pub points: Vec<SeamPoint>,
    pub unmatched: usize,
    pub beyond_threshold: usize,
    pub max_distance: f32,
    pub digest: String,
}

impl SeamAudit {
    /// 规范行（逐点确定性文本，供摘要/测试）。
    pub fn lines(&self) -> Vec<String> {
        let fmt3 = |p: [f32; 3]| format!("{:.3},{:.3},{:.3}", p[0], p[1], p[2]);
        self.points
            .iter()
            .map(|p| {
                format!(
                    "S {} {} c{} g={} cliff={} dist={:.4} e={} n={} v={} over={}",
                    p.cell.0,
                    p.cell.1,
                    p.corner,
                    fmt3(p.ground),
                    p.cliff.map(fmt3).unwrap_or_else(|| "-".to_string()),
                    p.distance,
                    p.entry
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "-".to_string()),
                    p.node
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "-".to_string()),
                    p.vertex
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "-".to_string()),
                    u8::from(p.beyond_threshold),
                )
            })
            .collect()
    }

    /// 单行摘要（日志用）。
    pub fn summary(&self) -> String {
        format!(
            "seam-special={} seam-points={} seam-unmatched={} seam-over={} seam-max={:.3} seam-sha={}",
            self.special_cells,
            self.points.len(),
            self.unmatched,
            self.beyond_threshold,
            self.max_distance,
            self.digest
        )
    }
}

/// 裂口逐点审计：遍历特殊格（`FUN_6f72d060` 四路真值）四角的地表全加成 z 世界坐标，
/// 与覆盖该格及相邻格的悬崖条目节点工作顶点（`entry.nodes[].working`）做最近点匹配。
///
/// 阈值＝`threshold`（世界单位）；`beyond_threshold` 只标超阈值点，不改输出顺序。
#[allow(clippy::too_many_arguments)]
pub fn seam_audit(
    band: &CliffBand,
    records: &[CornerRecordLoad],
    z_full: &[f32],
    record_width: u32,
    layer_cap: u8,
    threshold: f32,
) -> SeamAudit {
    let w = record_width as usize;
    let record_rows = records.len() / w;
    let w_cells = (record_width - 1) as usize;
    let h_cells = (record_rows - 1) as usize;
    let origin_x = records.first().map(|r| r.decode_x()).unwrap_or(0.0);
    let origin_y = records.first().map(|r| r.decode_y()).unwrap_or(0.0);
    let cell_of = |x: f32, y: f32| -> (i64, i64) {
        let c = ((x - origin_x) / 128.0).floor() as i64;
        let r = ((y - origin_y) / 128.0).floor() as i64;
        (c, r)
    };
    let mut buckets: BTreeMap<(i64, i64), Vec<(usize, usize, usize, [f32; 3])>> = BTreeMap::new();
    let mut entry_index = 0usize;
    for block in &band.blocks {
        for entry in &block.entries {
            for (ni, node) in entry.nodes.iter().enumerate() {
                for (vi, p) in node.working.iter().enumerate() {
                    let key = cell_of(p[0], p[1]);
                    buckets
                        .entry(key)
                        .or_default()
                        .push((entry_index, ni, vi, *p));
                }
            }
            entry_index += 1;
        }
    }
    let mut points = Vec::new();
    let mut special_cells = 0usize;
    for row in 0..h_cells {
        for col in 0..w_cells {
            if !special_cell(records, w, col as u32, row as u32, layer_cap) {
                continue;
            }
            special_cells += 1;
            for (k, (dx, dy)) in [(0i64, 0i64), (1, 0), (0, 1), (1, 1)]
                .into_iter()
                .enumerate()
            {
                let cx = (col as i64 + dx) as usize;
                let cy = (row as i64 + dy) as usize;
                let grid_idx = cy * w + cx;
                let rec = &records[grid_idx];
                let ground = [rec.decode_x(), rec.decode_y(), z_full[grid_idx]];
                let (cc, cr) = cell_of(ground[0], ground[1]);
                let mut best: Option<(f32, usize, usize, usize, [f32; 3])> = None;
                for dr in -1..=1 {
                    for dc in -1..=1 {
                        let Some(list) = buckets.get(&(cc + dc, cr + dr)) else {
                            continue;
                        };
                        for &(ei, ni, vi, p) in list {
                            let dx3 = ground[0] - p[0];
                            let dy3 = ground[1] - p[1];
                            let dz3 = ground[2] - p[2];
                            let d2 = dx3 * dx3 + dy3 * dy3 + dz3 * dz3;
                            if best.map_or(true, |(b, ..)| d2 < b) {
                                best = Some((d2, ei, ni, vi, p));
                            }
                        }
                    }
                }
                let (cliff, distance, entry, node, vertex) = match best {
                    Some((d2, ei, ni, vi, p)) => (Some(p), d2.sqrt(), Some(ei), Some(ni), Some(vi)),
                    None => (None, f32::INFINITY, None, None, None),
                };
                points.push(SeamPoint {
                    cell: (col as u32, row as u32),
                    corner: k as u8,
                    ground,
                    cliff,
                    distance,
                    entry,
                    node,
                    vertex,
                    beyond_threshold: distance > threshold,
                });
            }
        }
    }
    let unmatched = points.iter().filter(|p| p.cliff.is_none()).count();
    let beyond_threshold = points.iter().filter(|p| p.beyond_threshold).count();
    let max_distance = points
        .iter()
        .map(|p| {
            if p.distance.is_finite() {
                p.distance
            } else {
                0.0
            }
        })
        .fold(0.0f32, f32::max);
    let audit = SeamAudit {
        threshold,
        special_cells,
        points,
        unmatched,
        beyond_threshold,
        max_distance,
        digest: String::new(),
    };
    let mut h = Sha256::new();
    for line in audit.lines() {
        h.update(line.as_bytes());
        h.update(b"\n");
    }
    let digest = hex_lower(&h.finalize());
    SeamAudit { digest, ..audit }
}
