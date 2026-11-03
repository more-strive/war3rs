//! 诊断探针：真贴图烘焙的变体库与边界圈分析。
//!
//! 已立功一次：定位了 31% 近黑像素的来源（YCCK 解码 bug，已修）。
//! 保留备用——Zbks 残余暗块真伪、变体超库容回绕（8.8%）等悬案
//! 还要用它复查。逐 tileset 算每个 64px 变体块的平均色，再把
//! DotA 边界圈与全图的 (类型, 变体) 直方图对到块上。
//! cargo run -p w3cli --example border_probe

use std::collections::BTreeMap;
use w3formats::slk::{Cell, Slk};
use w3mpq::{Archive, VirtualFileSystem as _};

/// 无压缩 24 位 BMP（自包含，example 不便复用 bin crate 的 png 模块）
fn write_bmp(
    path: String,
    tex: &w3formats::blp::Texture,
) -> Result<(), Box<dyn std::error::Error>> {
    let (w, h) = (tex.width as usize, tex.height as usize);
    let row = (w * 3).div_ceil(4) * 4;
    let size = 54 + row * h;
    let mut b = Vec::with_capacity(size);
    b.extend_from_slice(b"BM");
    b.extend_from_slice(&(size as u32).to_le_bytes());
    b.extend_from_slice(&0u16.to_le_bytes());
    b.extend_from_slice(&0u16.to_le_bytes());
    b.extend_from_slice(&54u32.to_le_bytes());
    b.extend_from_slice(&40u32.to_le_bytes());
    b.extend_from_slice(&(w as i32).to_le_bytes());
    b.extend_from_slice(&(h as i32).to_le_bytes()); // 正高 = 自底向上
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&24u16.to_le_bytes());
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(&((row * h) as u32).to_le_bytes());
    b.extend_from_slice(&[0u8; 16]);
    for y in (0..h).rev() {
        for x in 0..w {
            let i = (y * w + x) * 4;
            b.extend_from_slice(&[tex.rgba[i + 2], tex.rgba[i + 1], tex.rgba[i]]);
            // BGR
        }
        b.extend(std::iter::repeat_n(0u8, row - w * 3));
    }
    std::fs::write(path, b)?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let map_arc = Archive::open("testdata/DotA v6.83d.w3x")?;
    let (map, _) = w3map::Map::load(&map_arc)?;
    let t = &map.terrain;

    const LOAD_ORDER: [&str; 5] = [
        "war3.mpq",
        "war3x.mpq",
        "War3Patch.mpq",
        "War3xLocal.mpq",
        "Patch127.mpq",
    ];
    let game = std::path::Path::new("testdata/WarcraftIIIFrozenThrone");
    let arcs: Vec<Archive> = LOAD_ORDER
        .iter()
        .filter_map(|n| Archive::open(game.join(n)).ok())
        .collect();
    let fetch = |p: &str| arcs.iter().rev().find_map(|a| a.read_file(p).ok());
    let table: BTreeMap<String, BTreeMap<String, Cell>> = fetch(r"TerrainArt\Terrain.slk")
        .and_then(|b| Slk::parse(&b).ok())
        .map(|s| s.by_key())
        .ok_or("Terrain.slk 缺失或不可解析")?;

    // 每个 tileset：解码 BLP → 每块平均色 + 近黑块清单 + 库容
    println!("== Terrain.slk 全列（Cdrt/Cgrs/Zvin 行）==");
    for code in ["Cdrt", "Cgrs", "Zvin"] {
        if let Some(row) = table.get(code) {
            let cols: Vec<String> = row
                .iter()
                .map(|(k, v)| format!("{k}={}", v.as_str()))
                .collect();
            println!("{code}: {}", cols.join(" | "));
        }
    }
    println!("\n== TerrainArt 下的非贴图文件（listfile 提取）==");
    for a in arcs.iter() {
        let names: Vec<String> = a
            .listfile_names()
            .into_iter()
            .filter(|n| {
                n.starts_with("TerrainArt")
                    && (n.to_ascii_lowercase().ends_with(".slk")
                        || n.to_ascii_lowercase().ends_with(".txt")
                        || n.to_ascii_lowercase().ends_with(".txt~"))
            })
            .collect();
        if !names.is_empty() {
            println!("{} 个表: {names:?}", names.len());
            break;
        }
    }

    println!("\n== 变体库黑块扫描（块均色 RGB 均 < 40 判黑）==");
    let mut caps = Vec::new();
    let mut black_block = Vec::new(); // (type_idx, block_idx) -> bool
    for (ti, code) in t.ground_tilesets.iter().enumerate() {
        let key = String::from_utf8_lossy(code).into_owned();
        let row = &table[&key];
        let path = format!(r"{}\{}.blp", row["dir"].as_str(), row["file"].as_str());
        let raw = fetch(&path).unwrap();
        let blp = w3formats::blp::Blp::parse(&raw)?;
        println!("{ti} {key}: storage={:?}", blp.storage);
        let tex = blp.decode(0)?;
        if matches!(key.as_str(), "Cgrs" | "Zvin" | "Cdrd") {
            write_bmp(format!(".w3cli-out/probe-{key}.bmp"), &tex)?;
        }
        if matches!(key.as_str(), "Zvin" | "Cgrs" | "Cdrd" | "Zbks") {
            // 拼 JPEG 落盘，交给第二个解码器（GDI+）独立验证色彩
            let off0 = u32::from_le_bytes(raw[0x1C..0x20].try_into().unwrap()) as usize;
            let mut p = 0xA0usize;
            while p + 4 <= off0 && raw[p] == 0xff {
                let m0 = raw[p + 1];
                if m0 == 0xd8 || m0 == 0x01 || (0xd0..=0xd7).contains(&m0) {
                    p += 2;
                } else if matches!(m0, 0xc0..=0xcf) && !matches!(m0, 0xc4 | 0xc8 | 0xcc) {
                    break;
                } else {
                    let len = u16::from_be_bytes([raw[p + 2], raw[p + 3]]) as usize;
                    p += 2 + len;
                }
            }
            let mut j = raw[0xA0..p + 2].to_vec();
            j.extend_from_slice(&raw[off0..]);
            let eoi = j.windows(2).rposition(|w| w == [0xff, 0xd9]).unwrap();
            j.truncate(eoi + 2);
            std::fs::write(format!(".w3cli-out/probe-{key}-mip0.jpg"), &j)?;
            // 复刻 blp.rs jpeg_sof_components 的分段走位：验证能否找到 4
            let mut pp = 2usize;
            let mut found = format!("走到头 None (len={})", j.len());
            while pp + 4 <= j.len() {
                if j[pp] != 0xff {
                    found = format!(
                        "在 {pp} 断链（byte {:02x}，前 8 字节 {:02x?}）",
                        j[pp],
                        &j[pp.saturating_sub(2)..pp + 6]
                    );
                    break;
                }
                let m0 = j[pp + 1];
                if m0 == 0xd8 || m0 == 0x01 || (0xd0..=0xd7).contains(&m0) {
                    pp += 2;
                } else if matches!(m0, 0xc0..=0xcf) && !matches!(m0, 0xc4 | 0xc8 | 0xcc) {
                    found = format!(
                        "SOF{m0:02x} comps={} at {pp}",
                        j.get(pp + 9).copied().unwrap_or(255)
                    );
                    break;
                } else {
                    let len = u16::from_be_bytes([j[pp + 2], j[pp + 3]]) as usize;
                    pp += 2 + len;
                }
            }
            println!("segment-walk: {found}");
        }
        let (bw, bh) = (tex.width / 64, tex.height / 64);
        caps.push(bw * bh);
        println!("{ti} {key}: {}x{} = {bw}x{bh} 块", tex.width, tex.height);
        let mut blacks = Vec::new();
        for by in 0..bh {
            for bx in 0..bw {
                let (mut r, mut g, mut b, mut a) = (0u64, 0u64, 0u64, 0u64);
                let mut a_lo = 0u64;
                for y in 0..64 {
                    for x in 0..64 {
                        let i = (((by * 64 + y) as usize * tex.width as usize)
                            + (bx * 64 + x) as usize)
                            * 4;
                        r += tex.rgba[i] as u64;
                        g += tex.rgba[i + 1] as u64;
                        b += tex.rgba[i + 2] as u64;
                        a += tex.rgba[i + 3] as u64;
                        if tex.rgba[i + 3] < 16 {
                            a_lo += 1;
                        }
                    }
                }
                let n = 64 * 64;
                let (r, g, b) = (r / n, g / n, b / n);
                let idx = by * bw + bx;
                let is_black = r < 40 && g < 40 && b < 40;
                black_block.push((ti, idx, is_black, (r, g, b)));
                if is_black {
                    blacks.push(format!("#{idx}({r},{g},{b},a均{}/{n},a<16占{a_lo})", a / n));
                }
            }
        }
        if !blacks.is_empty() {
            println!("   黑块: {}", blacks.join(" "));
        }
    }

    // 直方图：tile (tx,ty) 显示 cell(tx,ty) 的类型+变体（SW 角约定，同烘焙）
    let (w, h) = (t.tile_width(), t.tile_height());
    let mut hist_border = BTreeMap::new();
    let mut hist_all = BTreeMap::new();
    let ring = 12usize; // DotA 边界圈宽度（约 1/10 地图）
    for ty in 0..h {
        for tx in 0..w {
            let c = t.cell(tx, ty);
            let e = (c.ground_texture() as u32, c.ground_variation() as u32);
            *hist_all.entry(e).or_insert(0u64) += 1;
            if tx < ring || ty < ring || tx >= w - ring || ty >= h - ring {
                *hist_border.entry(e).or_insert(0u64) += 1;
            }
        }
    }

    let lookup = |e: &(u32, u32)| {
        let (key, var) = *e;
        let cap = caps[key as usize];
        let idx = var % cap;
        let (_, _, is_black, rgb) = black_block
            .iter()
            .find(|(k, i, ..)| *k as u32 == key && *i == idx)?;
        Some((*is_black, idx, rgb, var >= cap))
    };

    println!("\n== 边界圈 (外环 {ring} 地块) 高频 (类型,变体) → 命中块 ==");
    let mut entries: Vec<_> = hist_border.iter().collect();
    entries.sort_by_key(|(_, n)| std::cmp::Reverse(**n));
    for ((key, var), n) in entries.iter().take(12) {
        match lookup(&(*key, *var)) {
            Some((black, idx, rgb, wrapped)) => println!(
                "类型{key} 变体{var:2} x{n:5} → 块#{idx} rgb{rgb:?} {}{}",
                if black { "黑" } else { "" },
                if wrapped { " 【取模回绕】" } else { "" }
            ),
            None => println!("类型{key} 变体{var:2} x{n:5} → 无图"),
        }
    }

    println!("\n== 黑块 × 相机边界 混淆矩阵 ==");
    let cb = &map.info.camera_bounds;
    let xs: Vec<f32> = cb.iter().step_by(2).copied().collect();
    let ys: Vec<f32> = cb.iter().skip(1).step_by(2).copied().collect();
    let (cx0, cx1) = (
        xs.iter().cloned().fold(f32::MAX, f32::min),
        xs.iter().cloned().fold(f32::MIN, f32::max),
    );
    let (cy0, cy1) = (
        ys.iter().cloned().fold(f32::MAX, f32::min),
        ys.iter().cloned().fold(f32::MIN, f32::max),
    );
    println!("相机边界: x [{cx0:.0},{cx1:.0}] y [{cy0:.0},{cy1:.0}]（世界）");
    let mut m = [[0u64; 2]; 2]; // [inside][black]
    let mut in_black_by_type = [0u64; 16];
    let mut in_total_by_type = [0u64; 16];
    for ty in 0..h {
        for tx in 0..w {
            let c = t.cell(tx, ty);
            let x = t.offset_left + (tx as f32 + 0.5) * 128.0;
            let y = t.offset_bottom + (ty as f32 + 0.5) * 128.0;
            let inside = x >= cx0 && x < cx1 && y >= cy0 && y < cy1;
            let black = lookup(&(c.ground_texture() as u32, c.ground_variation() as u32))
                .is_some_and(|(b, ..)| b);
            m[inside as usize][black as usize] += 1;
            if inside {
                in_total_by_type[c.ground_texture() as usize] += 1;
                if black {
                    in_black_by_type[c.ground_texture() as usize] += 1;
                }
            }
        }
    }
    println!("边界内∧黑 {} / 边界内∧亮 {}", m[1][1], m[1][0]);
    println!("边界外∧黑 {} / 边界外∧亮 {}", m[0][1], m[0][0]);
    for ti in 0..t.ground_tilesets.len() {
        if in_total_by_type[ti] > 0 {
            println!(
                "类型{ti} {}: 边界内 {}/{} 黑（{:.0}%）",
                String::from_utf8_lossy(&t.ground_tilesets[ti]),
                in_black_by_type[ti],
                in_total_by_type[ti],
                100.0 * in_black_by_type[ti] as f64 / in_total_by_type[ti] as f64
            );
        }
    }

    println!("\n== JPEG 分量数（1=灰度）==");
    for (ti, code) in t.ground_tilesets.iter().enumerate() {
        let key = String::from_utf8_lossy(code).into_owned();
        let row = &table[&key];
        let path = format!(r"{}\{}.blp", row["dir"].as_str(), row["file"].as_str());
        let raw = fetch(&path).unwrap();
        // BLP1 头 28 字节后是 16 个 mip 偏移，offs[0] 在 0x1C
        let off = u32::from_le_bytes(raw[0x1C..0x20].try_into().unwrap()) as usize;
        let j = &raw[off..];
        let mut comps = 0u8;
        let mut k = 2usize; // 跳过 SOI
        while k + 1 < j.len() {
            if j[k] != 0xFF {
                k += 1;
                continue;
            }
            let m0 = j[k + 1];
            if (0xC0..=0xCF).contains(&m0) && m0 != 0xC4 && m0 != 0xC8 && m0 != 0xCC {
                comps = j[k + 9];
                break;
            }
            let len = u16::from_be_bytes([j[k + 2], j[k + 3]]) as usize;
            k += 2 + len;
        }
        println!("{ti} {key}: components={comps}");
    }

    println!("\n== 全图统计：命中黑块的 tile 占比 ==");
    let mut black_tiles = 0u64;
    let mut wrap_tiles = 0u64;
    let mut total = 0u64;
    for ((key, var), n) in &hist_all {
        total += n;
        if let Some((black, _, _, wrapped)) = lookup(&(*key, *var)) {
            if black {
                black_tiles += n;
            }
            if wrapped {
                wrap_tiles += n;
            }
        }
    }
    println!(
        "tile 总数 {total}，SW 角命中黑块 {black_tiles} ({:.1}%)，变体超库容 {wrap_tiles} ({:.1}%)",
        100.0 * black_tiles as f64 / total as f64,
        100.0 * wrap_tiles as f64 / total as f64
    );
    let both: u64 = hist_all
        .iter()
        .filter(|((k, v), _)| lookup(&(*k, *v)).is_some_and(|(b, _, _, w)| b && w))
        .map(|(_, n)| *n)
        .sum();
    println!("既黑又回绕 {both}（黑 ∩ 回绕 → 回绕修好能救回的部分）");
    Ok(())
}
