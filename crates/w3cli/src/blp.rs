//! 贴图资产命令域（轨道⑧）：BLP 结构走读与全量体检。
//!
//! 为什么单开一条命令：`mpq blp` 只解单张（看一眼长什么样），
//! 而「1:1 复刻」的前提是**安装目录里每一张图都能解出来**——任一张关键贴图
//! 解不开，对应单位就不是"少个细节"，而是直接画不出来、被降级成图标精灵。
//! 所以这里做的是覆盖率体检：按存储变体 / mip 数 / 尺寸 / alpha 分桶统计，
//! 并把失败点如实点名（零 panic、失败可数，与 `mdx scan` 同一条口径）。

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use w3formats::blp::{Blp, BlpStorage};
use w3mpq::Archive;

use crate::art::open_cascade;
use crate::png::write_png;

pub(crate) fn info(
    file: Option<&Path>,
    game: Option<&Path>,
    name: Option<&str>,
    out: Option<&Path>,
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
                "用法：blp info <file.blp>，或 blp info --game <安装目录> --name <归档内条目>"
                    .into(),
            )
        }
    };

    let blp = Blp::parse(&bytes).map_err(|e| format!("{label}: {e}"))?;
    println!("{label}");
    println!(
        "  BLP1 {}，{}×{}，{} B，mip {} 级",
        storage_label(blp.storage),
        blp.width,
        blp.height,
        bytes.len(),
        blp.mip_count()
    );

    let tex = blp.decode(0).map_err(|e| format!("{label}: mip0 {e}"))?;
    let (opaque, transparent) = alpha_split(&tex.rgba);
    println!(
        "  mip0 解码 {}×{}，alpha：不透明像素 {opaque} / 半透明或全透 {transparent}",
        tex.width, tex.height
    );

    if let Some(path) = out {
        write_png(path, tex.width, tex.height, &tex.rgba)?;
        println!("  已写出 {}", path.display());
    }
    Ok(())
}

pub(crate) fn scan(
    game: &Path,
    filter: &str,
    limit: usize,
    decode: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let arcs = open_cascade(game)?;
    let needle = normalize(filter).to_ascii_lowercase();

    let mut names: BTreeSet<String> = BTreeSet::new();
    for arc in &arcs {
        for name in arc.file_names() {
            let lower = name.to_ascii_lowercase();
            if lower.ends_with(".blp") && lower.starts_with(&needle) {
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
        "扫描 {}（归档 {} 个，前缀 \"{}\"，上限 {}，{}）",
        game.display(),
        arcs.len(),
        filter,
        if limit == 0 {
            "不限".to_string()
        } else {
            limit.to_string()
        },
        if decode {
            "解码 mip0"
        } else {
            "只看结构"
        }
    );
    println!("  命中 {} 张 .blp，处理 {} 张", names.len(), total);

    let mut storages: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut sizes: BTreeMap<(u32, u32), usize> = BTreeMap::new();
    let mut mips: BTreeMap<usize, usize> = BTreeMap::new();
    let mut failures: Vec<String> = Vec::new();
    let (mut ok, mut with_alpha) = (0usize, 0usize);

    for name in names.iter().take(total) {
        let Some(data) = read_from_cascade(&arcs, name) else {
            failures.push(format!("{name}: 级联读取失败"));
            continue;
        };
        let blp = match Blp::parse(&data) {
            Ok(b) => b,
            Err(e) => {
                failures.push(format!("{name}: {e}"));
                continue;
            }
        };
        *storages.entry(storage_label(blp.storage)).or_default() += 1;
        *sizes.entry((blp.width, blp.height)).or_default() += 1;
        *mips.entry(blp.mip_count()).or_default() += 1;

        if !decode {
            ok += 1;
            continue;
        }
        match blp.decode(0) {
            Ok(tex) => {
                ok += 1;
                if alpha_split(&tex.rgba).1 > 0 {
                    with_alpha += 1;
                }
            }
            Err(e) => failures.push(format!("{name}: mip0 {e}")),
        }
    }

    println!("  成功 {ok} / 失败 {}", failures.len());
    println!("  存储变体：{}", counts_line(&storages));
    println!("  mip 层数：{}", counts_line(&mips));
    if decode {
        println!("  带透明像素 {with_alpha} 张（{}）", pct(with_alpha, ok));
    }
    println!("  尺寸 top：{}", top_sizes(&sizes, 8));

    if !failures.is_empty() {
        println!("  失败明细（前 10 条）：");
        for f in failures.iter().take(10) {
            println!("    {f}");
        }
        return Err(format!("{} 张贴图处理失败", failures.len()).into());
    }
    Ok(())
}

fn storage_label(s: BlpStorage) -> &'static str {
    match s {
        BlpStorage::Jpeg => "JPEG",
        BlpStorage::Palette => "调色板",
    }
}

/// 返回（全不透明像素数，存在透明度的像素数）——判断一张图是否需要 alpha 混合
fn alpha_split(rgba: &[u8]) -> (usize, usize) {
    let mut opaque = 0;
    let mut transparent = 0;
    for px in rgba.as_chunks::<4>().0 {
        if px[3] == 255 {
            opaque += 1;
        } else {
            transparent += 1;
        }
    }
    (opaque, transparent)
}

fn pct(part: usize, whole: usize) -> String {
    if whole == 0 {
        return "—".to_string();
    }
    format!("{:.1}%", part as f64 * 100.0 / whole as f64)
}

fn counts_line<K: std::fmt::Debug>(counts: &BTreeMap<K, usize>) -> String {
    if counts.is_empty() {
        return "—".to_string();
    }
    counts
        .iter()
        .map(|(k, c)| format!("{k:?}×{c}"))
        .collect::<Vec<_>>()
        .join("  ")
}

fn top_sizes(counts: &BTreeMap<(u32, u32), usize>, n: usize) -> String {
    let mut v: Vec<(&(u32, u32), &usize)> = counts.iter().collect();
    v.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    if v.is_empty() {
        return "—".to_string();
    }
    v.iter()
        .take(n)
        .map(|((w, h), c)| format!("{w}×{h}×{c}"))
        .collect::<Vec<_>>()
        .join("  ")
}

/// MPQ 条目名一律用反斜杠；容忍用户传正斜杠
fn normalize(name: &str) -> String {
    name.replace('/', "\\")
}

/// 按级联优先级取字节（后开的 MPQ 覆盖先开的）
fn read_from_cascade(arcs: &[Archive], name: &str) -> Option<Vec<u8>> {
    arcs.iter().rev().find_map(|a| a.read(name).ok())
}
