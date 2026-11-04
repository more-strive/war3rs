//! 模型资产命令域（轨道⑧）：MDX 结构走读、全量扫描与静帧渲染。
//!
//! 抽取留在这一层——渲染侧与 `w3assets` 都不碰 MPQ（ARCHITECTURE §5.1 既有约定）；
//! 本模块负责从磁盘或 MPQ 级联取字节，再交给 [`w3assets::mdx`] 解析。
//!
//! `scan` 是 R0 的验收工具：把安装目录里每个 `.mdx` 都走一遍，
//! 统计版本/结构覆盖率并如实列出失败点（"零 panic、失败可数"）。
//! `render` 是 R1/R2 的验收工具：几何 + 材质 + 骨骼姿势 → 一张 PNG。

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use w3assets::mdx::{Mdx, NodeKind};
use w3mpq::Archive;

use crate::art::open_cascade;
use crate::png::write_png;

pub(crate) fn info(
    file: Option<&Path>,
    game: Option<&Path>,
    name: Option<&str>,
    show_sequences: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let (label, bytes) = match (file, game, name) {
        (Some(f), _, _) => (f.display().to_string(), std::fs::read(f)?),
        (None, Some(g), Some(n)) => {
            let arcs = open_cascade(g)?;
            let entry = normalize(n);
            let data = read_from_cascade(&arcs, &entry)
                .ok_or_else(|| format!("{} 里找不到条目 {entry}", g.display()))?;
            (format!("{}::{entry}", g.display()), data)
        }
        _ => {
            return Err(
                "用法：mdx info <file.mdx>，或 mdx info --game <安装目录> --name <归档内条目>"
                    .into(),
            )
        }
    };

    let mdx = Mdx::parse(&bytes).map_err(|e| format!("{label}: {e}"))?;
    print_info(&label, bytes.len(), &mdx, show_sequences);
    Ok(())
}

pub(crate) fn scan(
    game: &Path,
    filter: &str,
    limit: usize,
) -> Result<(), Box<dyn std::error::Error>> {
    let arcs = open_cascade(game)?;
    let needle = normalize(filter).to_ascii_lowercase();

    let mut names: BTreeSet<String> = BTreeSet::new();
    for arc in &arcs {
        for name in arc.file_names() {
            let lower = name.to_ascii_lowercase();
            if lower.ends_with(".mdx") && lower.starts_with(&needle) {
                names.insert(name);
            }
        }
    }
    let names: Vec<String> = names.into_iter().collect();
    let total = if limit == 0 {
        names.len()
    } else {
        names.len().min(limit)
    };

    println!(
        "扫描 {}（归档 {} 个，前缀 \"{}\"，上限 {}）",
        game.display(),
        arcs.len(),
        filter,
        if limit == 0 {
            "不限".to_string()
        } else {
            limit.to_string()
        }
    );
    println!("  命中 {} 个 .mdx，解析 {} 个", names.len(), total);

    let mut versions: BTreeMap<u32, usize> = BTreeMap::new();
    let mut seq_names: BTreeMap<String, usize> = BTreeMap::new();
    let mut failures: Vec<String> = Vec::new();
    let (mut ok, mut with_seqs, mut with_texs, mut with_trailing) =
        (0usize, 0usize, 0usize, 0usize);
    let (mut with_geoa, mut with_layer_tracks) = (0usize, 0usize);

    for name in names.iter().take(total) {
        let Some(data) = read_from_cascade(&arcs, name) else {
            failures.push(format!("{name}: 级联读取失败"));
            continue;
        };
        match Mdx::parse(&data) {
            Ok(mdx) => {
                ok += 1;
                *versions.entry(mdx.version).or_default() += 1;
                if !mdx.sequences.is_empty() {
                    with_seqs += 1;
                }
                if !mdx.textures.is_empty() {
                    with_texs += 1;
                }
                if mdx.trailing > 0 {
                    with_trailing += 1;
                }
                if !mdx.geoset_anims.is_empty() {
                    with_geoa += 1;
                }
                if mdx.materials.iter().any(|m| {
                    m.layers
                        .iter()
                        .any(|l| !l.alpha_track.is_empty() || !l.texture_track.is_empty())
                }) {
                    with_layer_tracks += 1;
                }
                for s in &mdx.sequences {
                    *seq_names.entry(s.name.clone()).or_default() += 1;
                }
            }
            Err(e) => failures.push(format!("{name}: {e}")),
        }
    }

    println!(
        "  成功 {ok} / 失败 {}；带 SEQS {with_seqs}，带 TEXS {with_texs}，尾部残余非 0 {with_trailing}",
        failures.len()
    );
    println!("  带 GEOA {with_geoa}，带材质层动画 {with_layer_tracks}");
    let version_line: Vec<String> = versions.iter().map(|(v, n)| format!("{v}×{n}")).collect();
    println!(
        "  版本分布：{}",
        if version_line.is_empty() {
            "—".to_string()
        } else {
            version_line.join("  ")
        }
    );
    println!("  序列名 top：{}", top_names(&seq_names, 10));

    if !failures.is_empty() {
        println!("  失败明细（前 10 条）：");
        for f in failures.iter().take(10) {
            println!("    {f}");
        }
        return Err(format!("{} 个模型解析失败", failures.len()).into());
    }
    Ok(())
}

fn print_info(label: &str, len: usize, mdx: &Mdx, show_sequences: bool) {
    println!("{label}");
    println!(
        "  MDLX v{}（{}），{len} B，头偏移 {}，chunk {} 段，尾部残余 {} B",
        mdx.version,
        mdx.version_label(),
        mdx.header_offset,
        mdx.chunks.len(),
        mdx.trailing
    );

    println!("  chunk 目录：");
    for c in &mdx.chunks {
        let desc = c.tag.describe().unwrap_or("未知 chunk");
        let extra = match &c.tag.0 {
            b"SEQS" => format!("，{} 条", mdx.sequences.len()),
            b"TEXS" => format!("，{} 张", mdx.textures.len()),
            b"GLBS" => format!("，{} 条", mdx.global_sequences.len()),
            b"PIVT" => format!("，{} 个", mdx.pivots.len()),
            b"BONE" | b"HELP" => {
                let kind = if c.tag.0 == *b"BONE" {
                    NodeKind::Bone
                } else {
                    NodeKind::Helper
                };
                let n = mdx.nodes.iter().filter(|x| x.kind == kind).count();
                format!("，{n} 个节点")
            }
            _ => String::new(),
        };
        println!(
            "    {:<5} {:>8} B  @{:#08x}  {desc}{extra}",
            c.tag.name(),
            c.size,
            c.offset
        );
    }

    if !mdx.sequences.is_empty() {
        println!("  动画序列：{} 条", mdx.sequences.len());
        if show_sequences {
            for (i, s) in mdx.sequences.iter().enumerate() {
                println!(
                    "    [{i:>2}] {:<16} {:>6}..{:<6} ms（{} ms） flags 0x{:08x}",
                    s.name,
                    s.start,
                    s.end,
                    s.duration_ms(),
                    s.flags
                );
            }
        } else {
            let names: Vec<&str> = mdx
                .sequences
                .iter()
                .take(12)
                .map(|s| s.name.as_str())
                .collect();
            println!(
                "    {}{}",
                names.join(" / "),
                if mdx.sequences.len() > 12 { " …" } else { "" }
            );
        }
    }

    if !mdx.textures.is_empty() {
        println!("  贴图：{} 张", mdx.textures.len());
        for t in mdx.textures.iter().take(8) {
            let tag = match t.replaceable_label() {
                Some(l) => format!("#{} {l}", t.replaceable_id),
                None => format!("#{}（未收录）", t.replaceable_id),
            };
            let path = if t.path.is_empty() {
                "（运行时填充）"
            } else {
                t.path.as_str()
            };
            println!("    {tag:<18} {path}");
        }
    }

    if !mdx.materials.is_empty() {
        println!("  材质：{} 个", mdx.materials.len());
        for (i, m) in mdx.materials.iter().enumerate().take(8) {
            let layers: Vec<String> = m
                .layers
                .iter()
                .map(|l| {
                    let tex = if l.texture_id < 0 {
                        "无贴图".to_string()
                    } else {
                        format!("#{}", l.texture_id)
                    };
                    let alpha = if (l.alpha - 1.0).abs() < f32::EPSILON {
                        String::new()
                    } else {
                        format!(" α{:.2}", l.alpha)
                    };
                    // UV 套号 0 是常态，非 0 时点名（多套 UV 的层要单独取 UV）
                    let uv = if l.coord_id == 0 {
                        String::new()
                    } else {
                        format!(" uv{}", l.coord_id)
                    };
                    format!("{tex} {}{alpha}{uv}", l.filter_mode.label())
                })
                .collect();
            println!("    [{i}] 层 {}  {}", m.layers.len(), layers.join(" + "));
        }
    }

    if !mdx.geosets.is_empty() {
        let verts: usize = mdx.geosets.iter().map(|g| g.vertices.len()).sum();
        let tris: usize = mdx.geosets.iter().map(|g| g.triangle_count()).sum();
        println!(
            "  网格：{} 个，共 {verts} 顶点 / {tris} 三角形",
            mdx.geosets.len()
        );
        for (i, g) in mdx.geosets.iter().enumerate() {
            let (lo, hi) = g.bounds().unwrap_or(([0.0; 3], [0.0; 3]));
            println!(
                "    [{i}] 材质 #{}  {} 顶点 / {} 面 / uv {} / 矩阵组 {}  包围盒 ({:.0},{:.0},{:.0})..({:.0},{:.0},{:.0})",
                g.material_id,
                g.vertices.len(),
                g.triangle_count(),
                g.uvs.len(),
                g.matrix_groups.len(),
                lo[0],
                lo[1],
                lo[2],
                hi[0],
                hi[1],
                hi[2]
            );
        }
    }

    if !mdx.geoset_anims.is_empty() {
        println!("  网格动画：{} 条", mdx.geoset_anims.len());
        for a in mdx.geoset_anims.iter().take(12) {
            let span = |t: &w3assets::mdx::Track<f32>| match (t.keys.first(), t.keys.last()) {
                (Some(f), Some(l)) => format!("{}→{}ms", f.frame, l.frame),
                _ => "—".to_string(),
            };
            let color = if a.color == [1.0, 1.0, 1.0] {
                String::new()
            } else {
                format!(
                    "  色 ({:.2},{:.2},{:.2})",
                    a.color[0], a.color[1], a.color[2]
                )
            };
            println!(
                "    geoset #{}  静态 alpha {:.2}  flags {:#x}  alpha 轨{}{}",
                a.geoset_id,
                a.alpha,
                a.flags,
                if a.alpha_track.is_empty() {
                    "—".to_string()
                } else {
                    format!(" {} 帧 {}", a.alpha_track.keys.len(), span(&a.alpha_track))
                },
                color
            );
        }
    }

    if !mdx.nodes.is_empty() {
        let bones = mdx
            .nodes
            .iter()
            .filter(|n| n.kind == NodeKind::Bone)
            .count();
        let animated = mdx
            .nodes
            .iter()
            .filter(|n| {
                !n.translation.is_empty() || !n.rotation.is_empty() || !n.scaling.is_empty()
            })
            .count();
        let keys: usize = mdx
            .nodes
            .iter()
            .map(|n| n.translation.keys.len() + n.rotation.keys.len() + n.scaling.keys.len())
            .sum();
        println!(
            "  节点：{} 个（骨骼 {bones}，带动画 {animated}），关键帧 {keys} 个，轴心 {} 个",
            mdx.nodes.len(),
            mdx.pivots.len()
        );
        for (i, n) in mdx.nodes.iter().take(6).enumerate() {
            let mut parts = Vec::new();
            if !n.translation.is_empty() {
                parts.push(format!("T{}", n.translation.keys.len()));
            }
            if !n.rotation.is_empty() {
                parts.push(format!("R{}", n.rotation.keys.len()));
            }
            if !n.scaling.is_empty() {
                parts.push(format!("S{}", n.scaling.keys.len()));
            }
            println!(
                "    [{i:>2}] {:<20} 父 {:<4} 轨道 {}",
                n.name,
                n.parent_id,
                if parts.is_empty() {
                    "—".to_string()
                } else {
                    parts.join(" ")
                }
            );
        }
    }
}

/// MPQ 条目名一律用反斜杠；容忍用户传正斜杠
fn normalize(name: &str) -> String {
    name.replace('/', "\\")
}

/// 按级联优先级取字节（后开的 MPQ 覆盖先开的）
fn read_from_cascade(arcs: &[Archive], name: &str) -> Option<Vec<u8>> {
    arcs.iter().rev().find_map(|a| a.read(name).ok())
}

fn top_names(counts: &BTreeMap<String, usize>, n: usize) -> String {
    let mut v: Vec<(&String, &usize)> = counts.iter().collect();
    v.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    if v.is_empty() {
        return "—".to_string();
    }
    v.iter()
        .take(n)
        .map(|(k, c)| format!("{k}×{c}"))
        .collect::<Vec<_>>()
        .join("  ")
}

/// R1/R2 静帧渲染：贴图从 MPQ 级联解出来，几何 + 骨骼姿势交给
/// [`w3render::model`] 画。
///
/// 可替换贴图（replaceable ID）在这里落成真文件——1 号是队伍色，
/// 路径按 `ReplaceableTextures\TeamColor\TeamColorXX.blp` 约定拼。
#[allow(clippy::too_many_arguments)]
pub(crate) fn render(
    file: Option<&Path>,
    game: Option<&Path>,
    name: Option<&str>,
    out: &Path,
    size: u32,
    yaw: f32,
    pitch: f32,
    team: u8,
    shade: bool,
    double_sided: bool,
    only_geoset: Option<usize>,
    billboard: bool,
    sequence: Option<&str>,
    time: f32,
) -> Result<(), Box<dyn std::error::Error>> {
    let (label, bytes) = match (file, game, name) {
        (Some(f), _, _) => (f.display().to_string(), std::fs::read(f)?),
        (None, Some(g), Some(n)) => {
            let arcs = open_cascade(g)?;
            let entry = normalize(n);
            let data = read_from_cascade(&arcs, &entry)
                .ok_or_else(|| format!("{} 里找不到条目 {entry}", g.display()))?;
            (format!("{}::{entry}", g.display()), data)
        }
        _ => {
            return Err("用法：mdx render <file.mdx>，或 --game <目录> --name <归档内条目>".into())
        }
    };

    let mdx = Mdx::parse(&bytes).map_err(|e| format!("{label}: {e}"))?;
    let arcs = match game {
        Some(g) => Some(open_cascade(g)?),
        None => None,
    };

    let mut textures = Vec::with_capacity(mdx.textures.len());
    let mut missing: Vec<String> = Vec::new();
    for t in &mdx.textures {
        // 可替换贴图：1 = 队伍色，2 = 队伍辉光（辉光在 Textures\\ 而不是
        // ReplaceableTextures\\，实测 1.27 的归档布局如此）
        let path = match t.replaceable_id {
            1 => Some(format!(
                "ReplaceableTextures\\TeamColor\\TeamColor{team:02}.blp"
            )),
            2 => Some(format!("Textures\\TeamGlow{team:02}.blp")),
            _ if t.path.is_empty() => None,
            _ => Some(t.path.clone()),
        };
        let img = match (&arcs, path) {
            (Some(arcs), Some(p)) => match read_from_cascade(arcs, &normalize(&p)) {
                Some(raw) => match w3formats::blp::Blp::parse(&raw).and_then(|b| b.decode(0)) {
                    Ok(tex) => Some(w3render::model::ModelTexture::new(
                        tex.width, tex.height, tex.rgba,
                    )),
                    Err(e) => {
                        missing.push(format!("{p}: 解码失败 {e}"));
                        None
                    }
                },
                None => {
                    missing.push(format!("{p}: 归档里没有"));
                    None
                }
            },
            _ => None,
        };
        textures.push(img);
    }

    // 骨骼：`--sequence` 给名字，`--time` 是序列内的归一化位置（0..1）。
    // 不给序列就是绑定姿势——两种状态必须能明确区分，否则"动画对不对"
    // 和"几何对不对"会混成一个问题（R1 就是这么分开验的）。
    let frame = match sequence {
        Some(want) => {
            // 精确 → 前缀 → 报错。战3 的序列名常带后缀变体（`Stand - 1` /
            // `Attack - 2`），要求用户敲全名太苛刻；但也不能随便猜，所以只
            // 在前缀唯一时命中，多个候选就列出来让人挑。
            let seq = match mdx.sequence(want) {
                Some(s) => s,
                None => {
                    let lower = want.to_ascii_lowercase();
                    let hits: Vec<&w3assets::mdx::Sequence> = mdx
                        .sequences
                        .iter()
                        .filter(|s| s.name.to_ascii_lowercase().starts_with(&lower))
                        .collect();
                    match hits.len() {
                        1 => hits[0],
                        0 => {
                            let names: Vec<&str> =
                                mdx.sequences.iter().map(|s| s.name.as_str()).collect();
                            return Err(format!(
                                "模型没有名为 {want} 的序列；可用：{}",
                                names.join(" / ")
                            )
                            .into());
                        }
                        _ => {
                            let names: Vec<&str> = hits.iter().map(|s| s.name.as_str()).collect();
                            return Err(format!(
                                "{want} 有多个候选：{}（请写全名）",
                                names.join(" / ")
                            )
                            .into());
                        }
                    }
                }
            };
            let span = seq.duration_ms().max(1) as f32;
            let f = seq.start as f32 + span * time.clamp(0.0, 1.0);
            println!(
                "  序列 {}  {}..{} ms × {:.2} → {f:.0} ms",
                seq.name, seq.start, seq.end, time
            );
            Some(f)
        }
        None => None,
    };

    let opts = w3render::model::Options {
        width: size,
        height: size,
        yaw_deg: yaw,
        pitch_deg: pitch,
        shade,
        double_sided,
        only_geoset,
        frame,
        billboard,
        ..Default::default()
    };
    let (img, stats) = w3render::model::render_static(&mdx, &textures, &opts);
    write_png(out, img.width, img.height, &img.rgba)?;

    println!("{label}");
    println!(
        "  {}×{}  →  {}（网格 {}，三角形 {}，层 {}）",
        img.width,
        img.height,
        out.display(),
        stats.geosets_drawn,
        stats.triangles_drawn,
        stats.layers_drawn
    );
    if let Some((x0, y0, x1, y1)) = stats.bounds {
        println!("  屏幕包围盒 ({x0},{y0})..({x1},{y1})");
    }
    if stats.geosets_hidden > 0 {
        println!("  网格动画隐去 {} 块", stats.geosets_hidden);
    }
    if stats.billboarded_nodes > 0 {
        println!(
            "  billboard 节点 {} 个（面片已转向镜头）",
            stats.billboarded_nodes
        );
    }
    if stats.layers_without_texture > 0 {
        println!(
            "  ⚠ {} 层没有贴图（按白色画）",
            stats.layers_without_texture
        );
    }
    if !missing.is_empty() {
        println!("  ⚠ 贴图缺失 {} 张：", missing.len());
        for m in missing.iter().take(5) {
            println!("    {m}");
        }
    }
    Ok(())
}
