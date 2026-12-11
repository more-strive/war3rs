//! 菜单背景覆盖洞归因(带近平面裁剪的逐部件 CPU 光栅——E-0301 消费续刀)。
//! 与渲染同源:蒙皮(PIVT 补偿)+bg_camera_mvp;三角先对 w=near 裁剪
//! (跨相机面三角不再整块丢弃=GPU 同语义),再投影光栅。
//! 输出:联合覆盖网格 + 逐部件格覆盖计数——与 app 侧回读非黑网格对拍,
//! 区分「几何真空(相机/场景域)」vs「画了但黑(着色域)」。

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

/// 齐次裁剪空间顶点。
#[derive(Clone, Copy)]
struct V {
    x: f32,
    y: f32,
    w: f32,
}

fn lerp_v(a: V, b: V, t: f32) -> V {
    V {
        x: a.x + (b.x - a.x) * t,
        y: a.y + (b.y - a.y) * t,
        w: a.w + (b.w - a.w) * t,
    }
}

/// 对 w=near 单面裁剪(Sutherland–Hodgman 单平面)。
fn clip_near(poly: &[V], near: f32) -> Vec<V> {
    let mut out = Vec::with_capacity(poly.len() + 1);
    let n = poly.len();
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        let ain = a.w >= near;
        let bin = b.w >= near;
        if ain {
            out.push(a);
        }
        if ain != bin {
            let t = (near - a.w) / (b.w - a.w);
            out.push(lerp_v(a, b, t));
        }
    }
    out
}

#[test]
fn bg_hole_attribution() {
    let Some(model) = extract_bg() else {
        return;
    };
    let mesh = ModelMesh::build(&model);
    let skeleton = war3::render::anima::Skeleton::build(&model);
    let vmap = war3::render::anima::resolve_vertex_nodes(&model, &skeleton).expect("vmap");
    let period = skeleton.period_ms.max(1) as f32;
    let cam_node = model.cameras.first().unwrap();
    let (cam, _) = SceneCamera::animated_from(cam_node, 0.0);
    let mvp = bg_camera_mvp_e0295(&cam, 800.0 / 600.0);
    let near = cam.near.max(1.0);

    // 相位扫描(dump 首帧≈装配后 20-30s——单点 t=0 对拍会错位)。
    for phase in [0.0f32, 8333.0, 16666.0, 25000.0, 30000.0] {
        let t = phase.rem_euclid(period);
        let world = skeleton.evaluate(t);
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

        let mut union = vec![false; W * H];
        let mut dome_hit = 0usize;
        let mut nondome = vec![false; W * H];
        let mut top_part_hits = vec![0usize; mesh.parts.len()];
        for (pidx, part) in mesh.parts.iter().enumerate() {
            let mut mask = vec![false; W * H];
            let (lo, hi) = part.index_range;
            for tri in mesh.indices[lo as usize..hi as usize].chunks_exact(3) {
                let proj: Vec<V> = tri
                    .iter()
                    .map(|&vi| {
                        let p = skinned[vi as usize];
                        V {
                            x: mvp[0] * p[0] + mvp[4] * p[1] + mvp[8] * p[2] + mvp[12],
                            y: mvp[1] * p[0] + mvp[5] * p[1] + mvp[9] * p[2] + mvp[13],
                            w: mvp[3] * p[0] + mvp[7] * p[1] + mvp[11] * p[2] + mvp[15],
                        }
                    })
                    .collect();
                let clipped = clip_near(&proj, near);
                if clipped.len() < 3 {
                    continue;
                }
                let scr: Vec<[f32; 2]> = clipped
                    .iter()
                    .map(|v| {
                        [
                            (v.x / v.w * 0.5 + 0.5) * W as f32,
                            (1.0 - (v.y / v.w * 0.5 + 0.5)) * H as f32,
                        ]
                    })
                    .collect();
                let x0 = ((scr.iter().map(|s| s[0]).fold(f32::MAX, f32::min).floor() as isize)
                    .max(0) as usize)
                    .min(W - 1);
                let x1 =
                    ((scr.iter().map(|s| s[0]).fold(f32::MIN, f32::max).ceil() as isize).max(0)
                        as usize)
                        .min(W - 1);
                let y0 = ((scr.iter().map(|s| s[1]).fold(f32::MAX, f32::min).floor() as isize)
                    .max(0) as usize)
                    .min(H - 1);
                let y1 =
                    ((scr.iter().map(|s| s[1]).fold(f32::MIN, f32::max).ceil() as isize).max(0)
                        as usize)
                        .min(H - 1);
                let area = (scr[1][0] - scr[0][0]) * (scr[2][1] - scr[0][1])
                    - (scr[2][0] - scr[0][0]) * (scr[1][1] - scr[0][1]);
                if area.abs() < 1e-9 {
                    continue;
                }
                let inside = |pt: [f32; 2]| -> bool {
                    let (mut pos, mut neg) = (0, 0);
                    for k in 0..clipped.len() {
                        let a = scr[k];
                        let b = scr[(k + 1) % clipped.len()];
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
                        if !mask[y * W + x] && inside([x as f32 + 0.5, y as f32 + 0.5]) {
                            mask[y * W + x] = true;
                            union[y * W + x] = true;
                        }
                        x += 4;
                    }
                    y += 4;
                }
            }
            if pidx != 14 {
                let mut yy = 0usize;
                while yy < H {
                    let mut xx = 0usize;
                    while xx < W {
                        if mask[yy * W + xx] {
                            nondome[yy * W + xx] = true;
                            if yy < 200 {
                                top_part_hits[pidx] += 1;
                            }
                        }
                        xx += 8;
                    }
                    yy += 8;
                }
            }
            if pidx == 14 {
                dome_hit = mask
                    .chunks(W)
                    .enumerate()
                    .flat_map(|(y, row)| {
                        row.iter()
                            .enumerate()
                            .filter(move |(x, &b)| b && (x % 4 == 0) && (y % 4 == 0))
                    })
                    .count();
            }
        }

        let nan_verts = skinned
            .iter()
            .filter(|v| v.iter().any(|c| c.is_nan()))
            .count();
        let nd: usize = nondome
            .chunks(W)
            .enumerate()
            .flat_map(|(y, row)| {
                row.iter()
                    .enumerate()
                    .filter(move |(x, &b)| b && (x % 8 == 0) && (y % 8 == 0))
            })
            .count();
        let tops: Vec<String> = top_part_hits
            .iter()
            .enumerate()
            .filter(|(_, &h)| h > 0)
            .map(|(i, h)| format!("p{i}:{h}"))
            .collect();
        println!("=== phase {phase:.0}ms dome_px4={dome_hit} nan={nan_verts} nondome_px8={nd} top-cover-parts=[{tops:?}] ===");
        for gy in 0..6 {
            let mut row: Vec<String> = Vec::new();
            for gx in 0..8 {
                let (x0, x1) = (gx * W / 8, (gx + 1) * W / 8);
                let (y0, y1) = (gy * H / 6, (gy + 1) * H / 6);
                let (mut hit, mut tot) = (0usize, 0usize);
                let mut y = y0;
                while y < y1 {
                    let mut x = x0;
                    while x < x1 {
                        if union[y * W + x] {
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
    }
    assert!(mesh.parts.len() == 18, "BG 18 部件锚");
}

#[test]
fn bg_part15_dense_phase_sweep() {
    let Some(model) = extract_bg() else {
        return;
    };
    let mesh = ModelMesh::build(&model);
    let skeleton = war3::render::anima::Skeleton::build(&model);
    let vmap = war3::render::anima::resolve_vertex_nodes(&model, &skeleton).expect("vmap");
    let period = skeleton.period_ms.max(1) as f32;
    let cam_node = model.cameras.first().unwrap();
    let (cam, _) = SceneCamera::animated_from(cam_node, 0.0);
    let mvp = bg_camera_mvp_e0295(&cam, 800.0 / 600.0);
    for part_idx in [15usize, 16, 17] {
        let part = &mesh.parts[part_idx];
        let (lo, hi) = part.index_range;
        let mut step_ms = 0.0;
        while step_ms < period {
            let world = skeleton.evaluate(step_ms);
            let palette: Vec<Vec<war3::render::anima::PaletteEntry>> = vmap
                .palette_members
                .iter()
                .map(|b| {
                    war3::render::anima::build_palette_band_pivoted(b, &world, skeleton.pivots())
                })
                .collect();
            let (mut y0m, mut y1m, mut x0m, mut x1m) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
            let mut vis = 0usize;
            for &vi in &mesh.indices[lo as usize..hi as usize] {
                let v = mesh.vertices[vi as usize];
                let p = match vmap
                    .geoset_of_vertex
                    .get(vi as usize)
                    .and_then(|&gsx| palette.get(gsx))
                    .and_then(|band| {
                        vmap.group_of_vertex
                            .get(vi as usize)
                            .and_then(|&g| band.get(g as usize))
                    }) {
                    Some(e) => war3::render::anima::palette_transform_vertex(e, [v[0], v[1], v[2]]),
                    None => [v[0], v[1], v[2]],
                };
                let w = mvp[3] * p[0] + mvp[7] * p[1] + mvp[11] * p[2] + mvp[15];
                if w > 1.0 {
                    vis += 1;
                    let sx = (mvp[0] * p[0] + mvp[4] * p[1] + mvp[8] * p[2] + mvp[12]) / w;
                    let sy = (mvp[1] * p[0] + mvp[5] * p[1] + mvp[9] * p[2] + mvp[13]) / w;
                    let px = (sx * 0.5 + 0.5) * 800.0;
                    let py = (1.0 - (sy * 0.5 + 0.5)) * 600.0;
                    y0m = y0m.min(py);
                    y1m = y1m.max(py);
                    x0m = x0m.min(px);
                    x1m = x1m.max(px);
                }
            }
            println!(
            "p{part_idx} t={step_ms:.0}ms vis={vis}/{} bbox=[{x0m:.0},{y0m:.0}..{x1m:.0},{y1m:.0}]",
            hi - lo
        );
            step_ms += 1000.0;
        }
    }
}

#[test]
fn corner_pivot_displacement_audit() {
    let path = Path::new(INSTALL).join("War3x.mpq");
    if !path.exists() {
        eprintln!("skip-with-reason: corpus missing");
        return;
    }
    let crypt = CryptTable::new();
    let mut arch = Archive::open(&path).expect("mpq");
    for inner in [
        br"UI\Glues\SpriteLayers\Expansion\TopLeftPanel-Expansion.mdx".as_slice(),
        br"UI\Glues\SpriteLayers\Expansion\TopRightPanel-Expansion.mdx".as_slice(),
    ] {
        let Ok(data) = arch.read_file(&crypt, inner) else {
            println!("{inner:?}: extract-fail");
            continue;
        };
        let model = war3::model::parse(&data).expect("parse");
        let mesh = ModelMesh::build(&model);
        let skeleton = war3::render::anima::Skeleton::build(&model);
        let vmap = war3::render::anima::resolve_vertex_nodes(&model, &skeleton).expect("vmap");
        let period = skeleton.period_ms.max(1) as f32;
        let world = skeleton.evaluate(0.0);
        let (mut max_shift, mut shifted) = (0.0f32, 0usize);
        let mut i = 0usize;
        while i < mesh.vertices.len() {
            let v = mesh.vertices[i];
            let base = [v[0], v[1], v[2]];
            let p = match vmap
                .geoset_of_vertex
                .get(i)
                .and_then(|&s| vmap.palette_members.get(s))
                .and_then(|band| {
                    vmap.group_of_vertex
                        .get(i)
                        .and_then(|&g| band.get(g as usize))
                }) {
                Some(group) => {
                    let plain = war3::render::anima::palette_entry_for_group(group, &world);
                    let piv = skeleton.pivots();
                    let comp =
                        war3::render::anima::palette_entry_for_group_pivoted(group, &world, piv);
                    let a = war3::render::anima::palette_transform_vertex(&plain, base);
                    let b = war3::render::anima::palette_transform_vertex(&comp, base);
                    let d = (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2);
                    if d.sqrt() > 1e-4 {
                        shifted += 1;
                    }
                    max_shift = max_shift.max(d.sqrt());
                    b
                }
                None => base,
            };
            let _ = p;
            i += 1;
        }
        println!(
            "{inner:?}: period={period}ms verts={} pivot-shifted={} max_shift={max_shift:.4}",
            mesh.vertices.len(),
            shifted
        );
    }
}

#[test]
fn bg_global_sequence_audit() {
    let Some(model) = extract_bg() else {
        return;
    };
    println!(
        "GLBS={:?} ({} 项)",
        model.global_sequences,
        model.global_sequences.len()
    );
    println!("SEQS:");
    for s in &model.sequences {
        println!(
            "  {:?} interval={:?} non_looping={}",
            s.name, s.interval, s.non_looping
        );
    }
    let mut hist: std::collections::HashMap<u32, usize> = std::collections::HashMap::new();
    let mut count_track = |t: &Option<war3::model::KeyTrackF32>| {
        if let Some(k) = t {
            *hist.entry(k.global_seq_id).or_default() += 1;
        }
    };
    for b in &model.bones {
        count_track(&b.node.translation);
        count_track(&b.node.rotation);
        count_track(&b.node.scale);
    }
    for h in &model.helpers {
        count_track(&h.translation);
        count_track(&h.rotation);
        count_track(&h.scale);
    }
    println!("node-track global_seq_id histogram: {hist:?}");
}
