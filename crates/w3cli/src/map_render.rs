//! `w3cli map render` —— 俯视图 PNG（高度/水/阴影/禁走/树木/出生点叠加）。
//!
//! 与 [`crate::bake`]（地形底图烘焙）的区别：这是**全段叠加的分析视图**，
//! 需要 wpm/shd/doo/mmp 都在；bake 只要必需段，保护图也能出图。

use std::path::{Path, PathBuf};
use w3mpq::Archive;

use crate::png::write_png;

pub(crate) fn run(
    path: &Path,
    out: Option<PathBuf>,
    size: u32,
) -> Result<(), Box<dyn std::error::Error>> {
    let arc = Archive::open(path)?;
    // 整图装载（w3map 聚合）；渲染需要的层缺席时报可读错误
    let (map, _report) = w3map::Map::load(&arc)?;
    let t = &map.terrain;
    let p = map
        .pathing
        .as_ref()
        .ok_or("缺 war3map.wpm：无法渲染禁走层")?;
    let s = map
        .shadows
        .as_ref()
        .ok_or("缺 war3map.shd：无法渲染阴影层")?;
    let doo = map
        .doodads
        .as_ref()
        .ok_or("缺 war3map.doo：无法渲染树木层")?;
    let mmp = map
        .minimap
        .as_ref()
        .ok_or("缺 war3map.mmp：无法渲染出生点")?;
    let w3i = &map.info;

    // 世界范围（w3e 原点 + 地块尺寸）；wpm/shd 网格与地块网格共原点
    let (span_x, span_y) = (
        t.tile_width() as f32 * w3formats::w3e::TILE_SIZE,
        t.tile_height() as f32 * w3formats::w3e::TILE_SIZE,
    );
    let (left, bottom) = (t.offset_left, t.offset_bottom);
    // wpm 网格 → 世界：每寻路格 32 单位，原点同 w3e
    let px_of = |wx: f32| ((wx - left) / span_x * size as f32) as i64;
    let py_of = |wy: f32| ((1.0 - (wy - bottom) / span_y) * size as f32) as i64;

    // 高度范围（着色用）
    let (mut z_min, mut z_max) = (f32::MAX, f32::MIN);
    for c in &t.cells {
        z_min = z_min.min(c.z_world());
        z_max = z_max.max(c.z_world());
    }

    // 双线性采样地形高度/水面
    let sample = |wx: f32, wy: f32| -> (f32, bool, f32) {
        let gx = ((wx - left) / w3formats::w3e::TILE_SIZE) as usize;
        let gy = ((wy - bottom) / w3formats::w3e::TILE_SIZE) as usize;
        let gx = gx.min(t.width - 2);
        let gy = gy.min(t.height - 2);
        let c00 = t.cell(gx, gy);
        let c10 = t.cell(gx + 1, gy);
        let c01 = t.cell(gx, gy + 1);
        let c11 = t.cell(gx + 1, gy + 1);
        let z = (c00.z_world() + c10.z_world() + c01.z_world() + c11.z_world()) / 4.0;
        let water = c00.is_water() || c10.is_water() || c01.is_water() || c11.is_water();
        let depth = if water {
            ((c00.water_z_world()
                + c10.water_z_world()
                + c01.water_z_world()
                + c11.water_z_world())
                / 4.0)
                - z
        } else {
            0.0
        };
        (z, water, depth)
    };

    let mut img = vec![0u8; (size as usize) * (size as usize) * 4];
    // 寻路格/阴影格 → 像素缩放（网格 512 固定 = 地块×4）
    let grid = p.width; // 512
    let scale = size as usize / grid;
    for py in 0..size as usize {
        // 网格行从南起；图像行从北起
        let grow = grid - 1 - py / scale.max(1);
        for px in 0..size as usize {
            let gcol = (px / scale.max(1)).min(grid - 1);
            let wx = left + (px as f32 + 0.5) / size as f32 * span_x;
            let wy = bottom + (1.0 - (py as f32 + 0.5) / size as f32) * span_y;
            let (z, water, depth) = sample(wx, wy);

            let mut r;
            let mut g;
            let mut b;
            if water {
                // 按深度加深的蓝
                let d = (depth / 64.0).clamp(0.0, 1.0);
                r = 50.0 - 20.0 * d;
                g = 110.0 - 40.0 * d;
                b = 170.0 - 40.0 * d;
            } else {
                // 高度灰阶 → 暖色坡
                let hgt = ((z - z_min) / (z_max - z_min).max(1.0)).clamp(0.0, 1.0);
                r = 60.0 + 160.0 * hgt;
                g = 58.0 + 154.0 * hgt;
                b = 42.0 + 130.0 * hgt;
            }
            // 荒芜（不死地面）
            if p.cell(gcol, grow) & w3formats::wpm::pf_flag::BLIGHT != 0 {
                r = r * 0.75 + 60.0 * 0.25;
                b = b * 0.75 + 30.0 * 0.25;
            }
            // 静态阴影
            if s.has_shadow(gcol, grow) {
                r *= 0.78;
                g *= 0.78;
                b *= 0.80;
            }
            // 不可行走
            if p.cell(gcol, grow) & w3formats::wpm::pf_flag::CANT_WALK != 0 {
                r = r * 0.55 + 95.0 * 0.45;
                g = g * 0.55 + 40.0 * 0.45;
                b = b * 0.55 + 40.0 * 0.45;
            }
            let o = (py * size as usize + px) * 4;
            img[o] = r.clamp(0.0, 255.0) as u8;
            img[o + 1] = g.clamp(0.0, 255.0) as u8;
            img[o + 2] = b.clamp(0.0, 255.0) as u8;
            img[o + 3] = 255;
        }
    }

    // 对齐自检：树落在禁走格的比例（应显著高于全域禁走占比）
    let tree_ids: &[[u8; 4]] = &[
        *b"ATtr", *b"NTtw", *b"YTlb", *b"NTtc", *b"AOsr", *b"AOnt", *b"APms",
    ];
    let (mut tree_n, mut tree_blocked) = (0usize, 0usize);
    let dot = |img: &mut Vec<u8>, px: i64, py: i64, c: [u8; 3], rad: i64| {
        for dy in -rad..=rad {
            for dx in -rad..=rad {
                let (x, y) = (px + dx, py + dy);
                if (0..size as i64).contains(&x) && (0..size as i64).contains(&y) {
                    let o = (y as usize * size as usize + x as usize) * 4;
                    img[o..o + 3].copy_from_slice(&c);
                }
            }
        }
    };
    for d in &doo.doodads {
        let tree = tree_ids.contains(&d.id);
        let (px, py) = (px_of(d.x), py_of(d.y));
        // 网格坐标换算（wpm/shd 系）
        let gcol = ((d.x - left) / span_x * grid as f32) as i64;
        let grow = grid as i64 - 1 - ((d.y - bottom) / span_y * grid as f32) as i64;
        if tree {
            tree_n += 1;
            if (0..grid as i64).contains(&gcol)
                && (0..grid as i64).contains(&grow)
                && p.cell(gcol as usize, grow as usize) & w3formats::wpm::pf_flag::CANT_WALK != 0
            {
                tree_blocked += 1;
            }
            dot(&mut img, px, py, [26, 78, 22], 0);
        } else {
            dot(&mut img, px, py, [120, 118, 108], 0);
        }
    }

    // mmp：出生点（大点，玩家色）与商店（白点）
    use w3formats::mmp::icon_type;
    for i in &mmp.icons {
        let px = i.x as i64 * (size as i64 - 1) / 255;
        let py = i.y as i64 * (size as i64 - 1) / 255;
        let (rad, c) = if i.ty == icon_type::START_POSITION {
            (2, [i.bgra[2], i.bgra[1], i.bgra[0]]) // BGRA→RGB
        } else {
            (1, [235, 235, 235])
        };
        dot(&mut img, px, py, c, rad);
    }
    // w3i 出生点（世界坐标，画空心框）
    for pl in &w3i.players {
        let (px, py) = (px_of(pl.start_x), py_of(pl.start_y));
        for d in -3..=3 {
            for (x, y) in [
                (px + d, py - 3),
                (px + d, py + 3),
                (px - 3, py + d),
                (px + 3, py + d),
            ] {
                dot(&mut img, x, y, [255, 255, 120], 0);
            }
        }
    }

    let out = out.unwrap_or_else(|| PathBuf::from(".w3cli-out/render.png"));
    write_png(&out, size, size, &img)?;
    println!("已渲染 {}×{} → {}", size, size, out.display());
    println!("图层     : 高度({z_min:.0}~{z_max:.0}) 水 阴影 禁走 树木 荒芜 出生点");
    if tree_n > 0 {
        // 参考值：树是可破坏物，碰撞为动态、未必烙进静态 wpm，此值只作对照不作对齐判据
        println!(
            "树木×禁走重合: {tree_blocked}/{tree_n}（{:.0}%，仅参考：树碰撞是动态的）",
            tree_blocked as f64 / tree_n as f64 * 100.0
        );
    }
    Ok(())
}
