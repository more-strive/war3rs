// ── 规范串（与探针 `geom_lines` 同形；改其一定改其二） ──

use super::*;

/// 几何阶段。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeomStage {
    /// 变换后、吸附前（`V` 行）。
    PostTransform,
    /// 吸附后（`S` 行）。
    Final,
}

pub(super) fn hxs(v: &[f32]) -> String {
    v.iter()
        .map(|x| format!("{:08x}", x.to_bits()))
        .collect::<Vec<_>>()
        .join(" ")
}

/// 单条目的几何规范行：`E <条目序> <hl|letter> <x> <y> <方位下标|-> <变体|tile> <模型名>`、
/// 逐节点 `T <节点序> <顶点数> <px py pz 角 各:08x>`、逐顶点
/// `V <节点序> <顶点序> <x y z nx ny nz 各:08x>`（变换后）或
/// `S <节点序> <顶点序> <x y z nx ny nz 各:08x> <回写 0|1>`（吸附后；法线为继承未决时
/// 三项记 `?`）。未放置条目只有 `E` 行。
pub fn entry_geom_lines(entry: &CliffEntry, ei: usize, stage: GeomStage) -> Vec<String> {
    let orient = match entry.placement.as_ref().and_then(|p| p.orient) {
        Some(o) => o.to_string(),
        None => "-".to_string(),
    };
    let mut out = vec![format!(
        "E {ei} {} {} {} {} {} {}",
        entry.kind.token(),
        entry.cell.0,
        entry.cell.1,
        orient,
        entry.type_no,
        entry.name
    )];
    let Some(placed) = &entry.placement else {
        return out;
    };
    for (ni, node) in entry.nodes.iter().enumerate() {
        out.push(format!(
            "T {ni} {} {} {}",
            node.working.len(),
            hxs(&placed.pos),
            format!("{:08x}", placed.angle.to_bits())
        ));
        for i in 0..node.working.len() {
            match stage {
                GeomStage::PostTransform => out.push(format!(
                    "V {ni} {i} {} {}",
                    hxs(&node.working[i]),
                    hxs(&node.normals[i])
                )),
                GeomStage::Final => {
                    let flags = entry
                        .snap_flags
                        .get(ni)
                        .and_then(|f| f.get(i))
                        .copied()
                        .unwrap_or(SnapFlags::NONE);
                    let normal = if flags.pending_normal() {
                        "? ? ?".to_string()
                    } else {
                        hxs(&node.normals[i])
                    };
                    out.push(format!(
                        "S {ni} {i} {} {} {}",
                        hxs(&node.working[i]),
                        normal,
                        u8::from(flags.written())
                    ));
                }
            }
        }
    }
    out
}

fn block_header(block: &CliffBlock) -> String {
    format!("B {} {}", block.col, block.row)
}

/// 全带几何规范串（行以 `\n` 连接、末尾带 `\n`）：逐块 `B <块列> <块行>`、逐条目
/// [`entry_geom_lines`]（块行主序、条目生成序）。
pub fn geom_text(band: &CliffBand, stage: GeomStage) -> String {
    let mut out = String::new();
    let mut ei = 0usize;
    for block in &band.blocks {
        out.push_str(&block_header(block));
        out.push('\n');
        for entry in &block.entries {
            for line in entry_geom_lines(entry, ei, stage) {
                out.push_str(&line);
                out.push('\n');
            }
            ei += 1;
        }
    }
    out
}

/// 以观察器在变换后收集的逐条目规范行拼全带串（[`GeomStage::PostTransform`] 形）；
/// `per_entry[k]`＝第 k 条目的行。
pub fn geom_text_from(band: &CliffBand, per_entry: &[Vec<String>]) -> String {
    let mut out = String::new();
    let mut k = 0usize;
    for block in &band.blocks {
        out.push_str(&block_header(block));
        out.push('\n');
        for _ in &block.entries {
            for line in &per_entry[k] {
                out.push_str(line);
                out.push('\n');
            }
            k += 1;
        }
    }
    out
}
