//! `w3cli mpq` —— MPQ 归档检查与读取（M0 的人工验收与调试入口）。

use std::collections::HashMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use w3mpq::{Archive, MpqError, VirtualFileSystem as _};

use crate::png::write_png;

pub(crate) fn info(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let arc = Archive::open(path)?;
    let exists = arc.block_count()
        - arc
            .blocks()
            .filter(|b| b.flags & w3mpq::archive::FLAG_DELETE_MARKER != 0)
            .count();
    println!("归档       : {}", path.display());
    println!("MPQ 起点   : {:#x}", arc.mpq_offset());
    println!("格式       : v1（经典）");
    println!("扇区大小   : {} B", arc.sector_size());
    println!("哈希表     : {} 项", arc.hash_table_size());
    println!("块表       : {} 项（有效 {}）", arc.block_count(), exists);
    println!("声明大小   : {} B", arc.archive_size());
    println!(
        "(listfile) : {}",
        if arc.find("(listfile)").is_some() {
            "有"
        } else {
            "无（保护图？）"
        }
    );
    if arc.is_truncated() {
        println!(
            "⚠ 归档被截断（声明 {:#x} > 实际），部分文件不可读",
            arc.archive_size()
        );
    }
    Ok(())
}

pub(crate) fn list(path: &Path, blocks: bool) -> Result<(), Box<dyn std::error::Error>> {
    let arc = Archive::open(path)?;
    if blocks {
        for (i, b) in arc.blocks().enumerate() {
            let state = if b.flags & w3mpq::archive::FLAG_EXISTS == 0 {
                "缺失"
            } else if b.flags & w3mpq::archive::FLAG_DELETE_MARKER != 0 {
                "删除"
            } else {
                "有效"
            };
            println!(
                "#{i:4} [{state}] {:>10} -> {:<10} {:#010x} @{:#010x}",
                b.file_size, b.compressed_size, b.flags, b.file_position
            );
        }
        return Ok(());
    }
    for name in arc.file_names() {
        match arc.find(&name).and_then(|i| arc.block(i)) {
            Some(b) => println!("{:>10}  {:>10}  {}", b.file_size, b.compressed_size, name),
            None => println!("{:>10}  {:>10}  {}", "?", "?", name),
        }
    }
    Ok(())
}

pub(crate) fn extract(
    path: &Path,
    name: &str,
    out: Option<PathBuf>,
) -> Result<(), Box<dyn std::error::Error>> {
    let arc = Archive::open(path)?;
    let data = arc.read_file(name).map_err(|e| match e {
        MpqError::NotFound(_) => format!("{e}\n  提示: 用 `w3cli mpq list` 查看实际文件名"),
        other => other.to_string(),
    })?;
    match out {
        Some(p) => {
            if let Some(dir) = p.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(&p, &data)?;
            println!("已写出 {} ({} B)", p.display(), data.len());
        }
        None => {
            std::io::stdout().write_all(&data)?;
            std::io::stdout().flush()?;
        }
    }
    Ok(())
}

/// BLP → PNG：抽出来、解码 mip0、落盘。看美术资产最短路径
pub(crate) fn blp_to_png(
    archive: &Path,
    name: &str,
    out: Option<PathBuf>,
) -> Result<(), Box<dyn std::error::Error>> {
    let arc = Archive::open(archive)?;
    let bytes = arc.read_file(name)?;
    let tex = w3formats::blp::Blp::parse(&bytes)?.decode(0)?;
    let out = out.unwrap_or_else(|| {
        PathBuf::from(".w3cli-out").join(format!(
            "{}.png",
            name.rsplit(['\\', '/'])
                .next()
                .unwrap_or("blp")
                .trim_end_matches(".blp")
        ))
    });
    println!(
        "{name}: {}×{} {} → {}",
        tex.width,
        tex.height,
        match w3formats::blp::Blp::parse(&bytes)?.storage {
            w3formats::blp::BlpStorage::Jpeg => "JPEG",
            w3formats::blp::BlpStorage::Palette => "调色板",
        },
        out.display()
    );
    write_png(&out, tex.width, tex.height, &tex.rgba)?;
    Ok(())
}

/// 把归档内文件名转成安全的相对路径（拒绝 `..`、盘符等逃逸成分）
fn safe_rel_path(name: &str) -> PathBuf {
    let mut p = PathBuf::new();
    for part in name.replace('\\', "/").split('/') {
        if part.is_empty() || part == "." || part == ".." || part.contains(':') {
            continue;
        }
        p.push(part);
    }
    p
}

pub(crate) fn unpack(path: &Path, out: Option<PathBuf>) -> Result<(), Box<dyn std::error::Error>> {
    let arc = Archive::open(path)?;
    let dir = out.unwrap_or_else(|| {
        let stem = path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "archive".into());
        PathBuf::from(format!("{stem}_unpacked"))
    });
    std::fs::create_dir_all(&dir)?;

    // 名字 → 块索引（listfile + 探测）
    let mut by_block: HashMap<usize, String> = HashMap::new();
    for name in arc.file_names() {
        if let Some(i) = arc.find(&name) {
            by_block.insert(i, name);
        }
    }

    let mut ok = 0usize;
    let mut failed: Vec<(String, String)> = Vec::new();
    for i in 0..arc.block_count() {
        let Some(b) = arc.block(i) else { continue };
        if b.flags & w3mpq::archive::FLAG_EXISTS == 0
            || b.flags & w3mpq::archive::FLAG_DELETE_MARKER != 0
        {
            continue;
        }
        let name = by_block
            .get(&i)
            .cloned()
            .unwrap_or_else(|| format!("block_{i:04}.bin"));
        let data = arc.read_block(i).or_else(|_| arc.read_file(&name));
        match data {
            Ok(d) => {
                let target = dir.join(safe_rel_path(&name));
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::write(&target, d)?;
                ok += 1;
            }
            Err(e) => failed.push((name, e.to_string())),
        }
    }
    println!("解包完成: {ok} 个文件 → {}", dir.display());
    if !failed.is_empty() {
        println!("失败 {} 个:", failed.len());
        for (name, err) in failed.iter().take(20) {
            println!("  {name}: {err}");
        }
        if failed.len() > 20 {
            println!("  ...（其余 {} 个略）", failed.len() - 20);
        }
    }
    Ok(())
}
