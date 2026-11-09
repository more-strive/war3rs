//! Extract effective FDF/TOC resources, later archives overriding earlier ones.
use std::{collections::BTreeMap, path::PathBuf};
use w3mpq::Archive;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let game = PathBuf::from(args.next().ok_or("game directory required")?);
    let out = PathBuf::from(args.next().ok_or("output directory required")?);
    let mut files = BTreeMap::new();
    for name in ["war3.mpq", "war3x.mpq", "war3xlocal.mpq", "War3Patch.mpq"] {
        let path = game.join(name);
        if !path.exists() {
            continue;
        }
        let archive = Archive::open(path)?;
        for name in archive.file_names() {
            let lower = name.to_ascii_lowercase();
            if lower.ends_with(".fdf") || lower.ends_with(".toc") {
                files.insert(lower, archive.read(&name)?);
            }
        }
    }
    for (name, bytes) in &files {
        let relative = name.replace('\\', "/");
        if relative.split('/').any(|p| p == ".." || p.contains(':')) || relative.starts_with('/') {
            return Err("unsafe archive path".into());
        }
        let path = out.join(relative);
        std::fs::create_dir_all(path.parent().unwrap())?;
        std::fs::write(path, bytes)?;
    }
    println!("extracted {} FDF/TOC files", files.len());
    Ok(())
}
