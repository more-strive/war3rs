//! TOC 驱动的全量资源声明清单：级联 MPQ → framedef.toc → 其列 FDF → 资源图。
//!
//! 用法：
//! ```text
//! cargo run -p w3mpq --example toc_resources -- <游戏目录> [输出文件]
//! ```
//! 级联序 war3.mpq → war3x.mpq → war3xlocal.mpq → War3Patch.mpq，后者覆盖
//! 前者（与 fdf_extract 同口径）；TOC 未列出的 FDF 不进图，IncludeFile
//! 只记录为 FdfInclude 声明不递归展开。清单打 stdout，给了输出文件再落盘。
use std::{collections::BTreeMap, path::PathBuf};

use w3formats::fdf::{self, toc};
use w3mpq::Archive;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let game = PathBuf::from(args.next().ok_or("game directory required")?);
    let out = args.next();

    // 级联覆盖：BTreeMap 同键后写覆盖先写，末档即生效档
    let mut files = BTreeMap::new();
    for name in ["war3.mpq", "war3x.mpq", "war3xlocal.mpq", "War3Patch.mpq"] {
        let path = game.join(name);
        if !path.exists() {
            continue;
        }
        let archive = Archive::open(path)?;
        for name in archive.file_names() {
            let lower = name.to_ascii_lowercase().replace('\\', "/");
            if lower.ends_with(".fdf") || lower.ends_with(".toc") {
                files.insert(lower, archive.read(&name)?);
            }
        }
    }

    let toc_bytes = files
        .get("ui/framedef/framedef.toc")
        .ok_or("framedef.toc not found in any archive")?;
    let entries = toc::parse(&String::from_utf8_lossy(toc_bytes));

    let mut map = toc::ResourceMap::default();
    let mut missing = Vec::new();
    for path in &entries {
        match files.get(&path.to_ascii_lowercase()) {
            Some(bytes) => {
                let text = String::from_utf8_lossy(bytes);
                let tree = fdf::parse(&text).map_err(|e| format!("{path}: {e}"))?;
                map.collect(path, &tree);
            }
            None => missing.push(path.clone()),
        }
    }
    for path in &missing {
        eprintln!("warning: TOC 条目在级联 MPQ 中缺席：{path}");
    }

    let counts: [(toc::ResourceKind, &str); 5] = [
        (toc::ResourceKind::Texture, "Texture"),
        (toc::ResourceKind::File, "File"),
        (toc::ResourceKind::Font, "Font"),
        (toc::ResourceKind::Model, "Model"),
        (toc::ResourceKind::FdfInclude, "FdfInclude"),
    ];
    let mut manifest = String::new();
    manifest.push_str(&format!(
        "TOC 条目 {}，有效 FDF {}，缺档 {}，声明 {} 条，去重素材 {} 项\n",
        entries.len(),
        map.fdf_files.len(),
        missing.len(),
        map.declarations.len(),
        map.unique_values().len()
    ));
    for (kind, label) in counts {
        manifest.push_str(&format!(
            "  {label}: {}\n",
            map.declarations_of(kind).count()
        ));
    }
    manifest.push('\n');
    for d in &map.declarations {
        manifest.push_str(&format!(
            "{:?}\t{}\t{}\t{}\n",
            d.kind, d.name, d.value, d.source
        ));
    }
    print!("{manifest}");
    if let Some(out) = out {
        std::fs::write(out, manifest)?;
    }
    Ok(())
}
