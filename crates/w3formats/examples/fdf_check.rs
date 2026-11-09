//! Validate extracted FDF syntax without linking the client or simulator.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::PathBuf::from(std::env::args().nth(1).ok_or("directory required")?);
    let mut pending = vec![root];
    let mut count = 0;
    while let Some(dir) = pending.pop() {
        for entry in std::fs::read_dir(dir)? {
            let path = entry?.path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|ext| ext == "fdf") {
                let bytes = std::fs::read(&path)?;
                let text = String::from_utf8_lossy(&bytes);
                let tree =
                    w3formats::fdf::parse(&text).map_err(|e| format!("{}: {e}", path.display()))?;
                if path.file_name().is_some_and(|n| n == "consoleui.fdf") {
                    let textures = w3formats::fdf::layout::console_textures(&tree)?;
                    println!("ConsoleUI: {} anchored textures", textures.len());
                    for texture in textures {
                        println!(
                            "{} {:?} {:?}",
                            texture.file,
                            texture.uv,
                            texture.rect([0.8, 0.6])
                        );
                    }
                }
                count += 1;
            }
        }
    }
    if count == 0 {
        return Err("no FDF files found".into());
    }
    println!("parsed {count} FDF files");
    Ok(())
}
