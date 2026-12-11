//! 菜单背景 CPU 覆盖率审计（E-0301 消费续刀——剩余黑区归因：
//! 「几何没盖到=相机/构图域」vs「画了但黑=纹理/采样域」）。
//! 纯数学零 GPU：与渲染同源 MVP（bg_camera_mvp_e0295×CAMS[0]@t=0）
//! 光栅化 18 部件足迹，输出 8×6 网格与屏幕行覆盖——与 app 侧回读
//! dump 的非黑网格对照（诊断件：打印为主+机械断言）。

mod common;

use std::path::Path;

use war3::model::MdlxModel;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::{bg_camera_mvp_e0295, ModelMesh, SceneCamera};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

const W: usize = 800;
const H: usize = 600;
const BLOCK: usize = 8;

fn extract_bg() -> Option<MdlxModel> {
    let path = Path::new(INSTALL).join("War3x.mpq");
    if !path.exists() {
        eprintln!("skip-with-reason: corpus missing");
        return None;
    }
    let crypt = CryptTable::new();
    let mut arch = Archive::open(&path).ok()?;
    let data = arch
        .read_file(
            &crypt,
            b"UI\\Glues\\MainMenu\\MainMenu3D_exp\\MainMenu3D_exp.mdx",
        )
        .ok()?;
    war3::model::parse(&data).ok()
}

#[test]
fn bg_cpu_coverage_audit() {
    let Some(model) = extract_bg() else {
        return;
    };
    let mesh = ModelMesh::build(&model);
    // 与 render_animated 同源蒙皮（t=0：period 取模→evaluate→调色板带→
    // palette_transform_vertex——逐步同公式，E-0276 事实④组合面）。
    let skeleton = war3::render::anima::Skeleton::build(&model);
    let vmap = war3::render::anima::resolve_vertex_nodes(&model, &skeleton)
        .expect("GNDX 组链解析（MODEL3D-SKEL[BG] 锚）");
    let period = skeleton.period_ms.max(1) as f32;
    let world = skeleton.evaluate(0.0f32.rem_euclid(period));
    let palette: Vec<Vec<war3::render::anima::PaletteEntry>> = vmap
        .palette_members
        .iter()
        .map(|band| war3::render::anima::build_palette_band(band, &world))
        .collect();
    let skinned: Vec<[f32; 3]> = mesh
        .vertices
        .iter()
        .enumerate()
        .map(|(i, v)| {
            match vmap
                .geoset_of_vertex
                .get(i)
                .and_then(|&s| palette.get(s))
                .and_then(|band| {
                    vmap.group_of_vertex
                        .get(i)
                        .and_then(|&g| band.get(g as usize))
                }) {
                Some(e) => war3::render::anima::palette_transform_vertex(e, [v[0], v[1], v[2]]),
                None => [v[0], v[1], v[2]],
            }
        })
        .collect();
    let cam_node = model
        .cameras
        .first()
        .expect("BG 模型带 CAMS（E-0276 锚 cameras=1）");
    // 相位扫描：相机 33s 环动（KCTR/KTTR）——dump 首帧 t≈装配时长（约
    // 20s+），对拍必须按相位。打印 8 相位的相机与全屏覆盖率。
    for phase in 0..8 {
        let t = phase as f32 * period / 8.0;
        let (cam, _face) = SceneCamera::animated_from(cam_node, t);
        let mvp = bg_camera_mvp_e0295(&cam, 800.0 / 600.0);
        println!("PHASE {phase} t={t:.0}ms eye={:?} at={:?}", cam.eye, cam.at);
        let _ = mvp;
    }
    let (cam, _face) = SceneCamera::animated_from(cam_node, 0.0);
    let mvp = bg_camera_mvp_e0295(&cam, 800.0 / 600.0);
    println!(
        "CAM t=0 eye={:?} at={:?} fov={} near={} far={}",
        cam.eye, cam.at, cam.fov, cam.near, cam.far
    );

    // 覆盖光栅化：逐三角投影+边函数（4px 步进粗栅格——覆盖面诊断足够）。
    let mut covered = vec![false; W * H];
    let v = &skinned;
    let mut tris = 0usize;
    let mut front_tris = 0usize;
    for part in &mesh.parts {
        let (lo, hi) = part.index_range;
        for tri in mesh.indices[lo as usize..hi as usize].chunks_exact(3) {
            tris += 1;
            // 投影（列主序 mvp×vec4）。
            let mut p = [[0f32; 4]; 3];
            let mut ok = true;
            for (i, &vi) in tri.iter().enumerate() {
                let pos = [v[vi as usize][0], v[vi as usize][1], v[vi as usize][2], 1.0];
                for r in 0..4 {
                    p[i][r] = mvp[r] * pos[0]
                        + mvp[4 + r] * pos[1]
                        + mvp[8 + r] * pos[2]
                        + mvp[12 + r] * pos[3];
                }
                // D3D 前向：w<=0=背后，剔除。
                if p[i][3] <= 0.0 {
                    ok = false;
                }
            }
            if !ok {
                continue;
            }
            front_tris += 1;
            let ndc: [[f32; 2]; 3] = p.map(|q| [q[0] / q[3], q[1] / q[3]]);
            let scr: [[f32; 2]; 3] = ndc.map(|q| {
                [
                    (q[0] * 0.5 + 0.5) * W as f32,
                    (1.0 - (q[1] * 0.5 + 0.5)) * H as f32,
                ]
            });
            // 包围盒+边函数填充（步进 4px）。
            let x0 =
                (scr.iter().map(|s| s[0]).fold(f32::MAX, f32::min).floor() as usize).min(W - 1);
            let x1 = (scr.iter().map(|s| s[0]).fold(f32::MIN, f32::max).ceil() as usize).min(W - 1);
            let y0 =
                (scr.iter().map(|s| s[1]).fold(f32::MAX, f32::min).floor() as usize).min(H - 1);
            let y1 = (scr.iter().map(|s| s[1]).fold(f32::MIN, f32::max).ceil() as usize).min(H - 1);
            let area = (scr[1][0] - scr[0][0]) * (scr[2][1] - scr[0][1])
                - (scr[2][0] - scr[0][0]) * (scr[1][1] - scr[0][1]);
            if area.abs() < 1e-9 {
                continue;
            }
            let inside = |pt: [f32; 2]| -> bool {
                let mut pos = 0;
                let mut neg = 0;
                for k in 0..3 {
                    let a = scr[k];
                    let b = scr[(k + 1) % 3];
                    let cr = (b[0] - a[0]) * (pt[1] - a[1]) - (b[1] - a[1]) * (pt[0] - a[0]);
                    let s = cr.signum();
                    if s > 0.0 {
                        pos += 1;
                    } else if s < 0.0 {
                        neg += 1;
                    }
                }
                pos == 0 || neg == 0
            };
            let mut y = y0;
            while y <= y1 {
                let mut x = x0;
                while x <= x1 {
                    if !covered[y * W + x] && inside([x as f32 + 0.5, y as f32 + 0.5]) {
                        covered[y * W + x] = true;
                    }
                    x += BLOCK.min(4);
                }
                y += 4;
            }
        }
    }
    println!("TRIS total={tris} front={front_tris}");

    // 8×6 网格覆盖（与 regions.ps1 同布局对照）。
    println!("coverage grid (6 rows x 8 cols, %):");
    for gy in 0..6 {
        let mut row: Vec<String> = Vec::new();
        for gx in 0..8 {
            let x0 = gx * W / 8;
            let x1 = (gx + 1) * W / 8;
            let y0 = gy * H / 6;
            let y1 = (gy + 1) * H / 6;
            let mut hit = 0usize;
            let mut tot = 0usize;
            let mut y = y0;
            while y < y1 {
                let mut x = x0;
                while x < x1 {
                    if covered[y * W + x] {
                        hit += 1;
                    }
                    tot += 1;
                    x += 8;
                }
                y += 8;
            }
            row.push(format!("{:3}", hit * 100 / tot.max(1)));
        }
        println!("  y{}: {}", gy * 100, row.join(" "));
    }
    let total_hit: usize = covered
        .chunks(8)
        .map(|c| c.iter().filter(|&&b| b).count())
        .sum();
    let total: usize = (W / 8) * (H / 8);
    println!("COVERAGE overall={}% (8px 步进)", total_hit * 100 / total);

    // 机械锚：模型可解析+相机在档+前向三角非零（回归最小门）。
    assert!(front_tris > 0, "前向三角非零（相机域可解析）");
}

#[test]
fn bg_camera_track_dump() {
    let Some(model) = extract_bg() else {
        return;
    };
    let c = model.cameras.first().expect("CAMS");
    for (name, k) in [
        ("KCTR", &c.translation),
        ("KTTR", &c.target_translation),
        ("KCRL", &c.roll),
        ("KCVS", &c.visibility),
    ] {
        match k {
            Some(t) => {
                println!(
                    "{name}: keys={} line_type={} global_seq_id={:#x}",
                    t.frames.len(),
                    t.line_type,
                    t.global_seq_id
                );
                for f in t.frames.iter() {
                    println!(
                        "  t={} values={:?} tangents={:?}",
                        f.time, f.values, f.tangents
                    );
                }

                for probe in [0f32, 8000.0, 16666.0, 25000.0, 33332.0] {
                    println!(
                        "  sample({probe}) = {:?}",
                        war3::render::anima::sample_track(t, probe)
                    );
                }
            }
            None => println!("{name}: None"),
        }
    }
}

#[test]
fn bg_part_screen_bbox() {
    let Some(model) = extract_bg() else {
        return;
    };
    let mesh = ModelMesh::build(&model);
    let skeleton = war3::render::anima::Skeleton::build(&model);
    let nz = skeleton
        .pivots()
        .iter()
        .filter(|p| p.iter().any(|&c| c != 0.0))
        .count();
    println!("PIVOTS nonzero={nz}/{}", skeleton.node_count());
    let vmap = war3::render::anima::resolve_vertex_nodes(&model, &skeleton).expect("vmap");
    let period = skeleton.period_ms.max(1) as f32;
    let world = skeleton.evaluate(0.0f32.rem_euclid(period));
    let palette: Vec<Vec<war3::render::anima::PaletteEntry>> = vmap
        .palette_members
        .iter()
        .map(|b| war3::render::anima::build_palette_band_pivoted(b, &world, skeleton.pivots()))
        .collect();
    let skinned: Vec<[f32; 3]> = mesh
        .vertices
        .iter()
        .enumerate()
        .map(|(i, v)| {
            match vmap
                .geoset_of_vertex
                .get(i)
                .and_then(|&s| palette.get(s))
                .and_then(|band| {
                    vmap.group_of_vertex
                        .get(i)
                        .and_then(|&g| band.get(g as usize))
                }) {
                Some(e) => war3::render::anima::palette_transform_vertex(e, [v[0], v[1], v[2]]),
                None => [v[0], v[1], v[2]],
            }
        })
        .collect();
    let cam_node = model.cameras.first().unwrap();
    let (cam, _) = SceneCamera::animated_from(cam_node, 0.0);
    let mvp = bg_camera_mvp_e0295(&cam, 800.0 / 600.0);
    for (pi, part) in mesh.parts.iter().enumerate() {
        let (lo, hi) = part.index_range;
        let mut vis = 0usize;
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        let mut zmin = f32::MAX;
        let mut zmax = f32::MIN;
        for &vi in &mesh.indices[lo as usize..hi as usize] {
            let p = skinned[vi as usize];
            let q = [
                mvp[0] * p[0] + mvp[4] * p[1] + mvp[8] * p[2] + mvp[12],
                mvp[1] * p[0] + mvp[5] * p[1] + mvp[9] * p[2] + mvp[13],
                mvp[3] * p[0] + mvp[7] * p[1] + mvp[11] * p[2] + mvp[15],
            ];
            if q[2] > 0.0 {
                vis += 1;
                let sx = (q[0] / q[2] * 0.5 + 0.5) * 800.0;
                let sy = (1.0 - (q[1] / q[2] * 0.5 + 0.5)) * 600.0;
                x0 = x0.min(sx);
                x1 = x1.max(sx);
                y0 = y0.min(sy);
                y1 = y1.max(sy);
                zmin = zmin.min(q[2]);
                zmax = zmax.max(q[2]);
            }
        }
        let tex = part
            .texture_slot
            .map(|s| mesh.texture_paths[s].split('\\').next_back().unwrap_or("?"))
            .unwrap_or("?");
        println!(
            "part[{pi:2}] tex={:<22} vis={:>5}/{} bbox=[{x0:.0},{y0:.0}..{x1:.0},{y1:.0}] z=[{zmin:.0}..{zmax:.0}]",
            tex,
            vis,
            hi - lo
        );
    }
}
