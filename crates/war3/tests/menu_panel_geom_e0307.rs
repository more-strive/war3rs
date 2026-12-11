//! E-0307 语料锁：胶合角层 TopRight 面板件的绑定域／Stand 钳尾域／按钮列覆盖判定
//! （2026-12-01 菜单取证窗，纯取证零行为码；语料测试可加）。
//!
//! 权威面＝本档事实 F1–F5；读数出处＝`evidence/summaries/e0307-panel-geom.txt`
//! （本套件 `--nocapture` 全表输出，双跑同哈希）。
//! 既有证据对账：E-0306 事实②（17 件可见集＋G[00]/G[01]/G[02] 绑定域）、
//! E-0306 事实⑭（MainMenu Stand 媒体序号 5）、E-0235 事实㉑（节点 band）＋
//! E-0302 契约 1（帧范围构造）——本套件只补「逐件 Stand 钳尾屏幕域」与
//! 「位移轨逐键」两面，不重复既有结论。
//! 语料门：`testdata/WarcraftIIIFrozenThrone` 缺失＝skip-with-reason。

mod common;

use war3::model::MdlxModel;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::anima::{resolve_vertex_nodes, skin_vertex, Skeleton};
use war3::render::GeosetAlphaTable;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const RIGHT: &str = "UI\\Glues\\SpriteLayers\\Expansion\\TopRightPanel-Expansion.mdx";
/// UI 域（E-0306 事实② 坐标域；不是 [0,1]）。
const UI_W: f32 = 0.8;
const UI_H: f32 = 0.6;

fn load(archive: &str, path: &str) -> Option<MdlxModel> {
    let p = std::path::Path::new(INSTALL).join(archive);
    let Ok(mut arc) = Archive::open(&p) else {
        println!("SKIP menu_panel_geom_e0307: corpus missing ({INSTALL})");
        return None;
    };
    let crypt = CryptTable::new();
    let bytes = arc.read_file(&crypt, path.as_bytes()).expect("read");
    Some(war3::model::parse(&bytes).expect("parse"))
}

struct Bounds {
    lo: [f32; 3],
    hi: [f32; 3],
}

fn skinned_bounds(
    model: &MdlxModel,
    gi: usize,
    offs: &[usize],
    world: &[[f32; 16]],
    vn: &war3::render::anima::VertexNodeMap,
) -> Bounds {
    let gs = &model.geosets[gi];
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for (vi, v) in gs.positions.iter().enumerate() {
        let node = vn.node_of_vertex[offs[gi] + vi];
        let p = skin_vertex(*v, node, world);
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    Bounds { lo, hi }
}

fn rest_bounds(model: &MdlxModel, gi: usize) -> Bounds {
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for p in &model.geosets[gi].positions {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    Bounds { lo, hi }
}

fn close(a: f32, b: f32, tol: f32) -> bool {
    (a - b).abs() <= tol
}

#[test]
fn top_right_panel_geometry_at_stand_tail() {
    let Some(model) = load("War3Patch.mpq", RIGHT) else {
        return;
    };
    assert_eq!(model.geosets.len(), 57, "TopRight 几何集数（E-0306 事实②）");
    assert_eq!(model.bones.len(), 65);
    assert_eq!(model.pivots.len(), 69);
    assert_eq!(model.sequences.len(), 62, "两模型各 62 序列（事实②）");

    // ── F1 面板件绑定与绑定域（对账 E-0306 事实② 三个已登记值） ──
    let g1 = rest_bounds(&model, 1);
    assert!(
        close(g1.lo[0], 0.785, 1e-3) && close(g1.hi[0], 0.800, 1e-3),
        "G[01] x"
    );
    assert!(
        close(g1.lo[1], 0.000, 1e-3) && close(g1.hi[1], 0.600, 1e-3),
        "G[01] y"
    );
    let g2 = rest_bounds(&model, 2);
    assert!(
        close(g2.lo[0], 0.557, 1e-3) && close(g2.hi[0], 0.957, 1e-3),
        "G[02] x（事实②）"
    );
    assert!(
        close(g2.lo[1], 0.772, 1e-3) && close(g2.hi[1], 1.097, 1e-3),
        "G[02] y（事实②）"
    );

    // 面板族绑定骨名（G[02]–G[06]/G[08]）
    let bone_name = |id: u32| -> String {
        model
            .bones
            .iter()
            .find(|b| b.node.object_id == id)
            .map(|b| b.node.name.trim_end_matches('\0').to_string())
            .unwrap_or_else(|| format!("obj#{id}"))
    };
    let mut panel_bones: Vec<Vec<String>> = Vec::new();
    for gi in [2usize, 3, 4, 5, 6, 8] {
        panel_bones.push(
            model.geosets[gi]
                .matrix_nodes
                .iter()
                .map(|&b| bone_name(b))
                .collect(),
        );
    }
    println!(
        "PANEL-BONES G[02]={:?} G[03]={:?} G[04]={:?}",
        panel_bones[0], panel_bones[1], panel_bones[2]
    );
    println!(
        "PANEL-BONES G[05]={:?} G[06]={:?} G[08]={:?}",
        panel_bones[3], panel_bones[4], panel_bones[5]
    );
    assert_eq!(panel_bones[0], vec!["Plane02".to_string()]);
    assert_eq!(panel_bones[1], vec!["Plane02".to_string()]);
    assert_eq!(panel_bones[2], vec!["Plane02".to_string()]);
    assert_eq!(panel_bones[5], vec!["Plane02".to_string()]);

    // ── F2 位移轨逐键（Plane02 KGTR；面板族的唯一滑入源） ──
    let plane = model
        .bones
        .iter()
        .find(|b| b.node.object_id == 1)
        .expect("Plane02");
    assert_eq!(plane.node.name.trim_end_matches('\0'), "Plane02");
    assert_eq!(plane.node.parent_id, 0xffff_ffff, "根骨");
    let tr = plane.node.translation.as_ref().expect("Plane02 KGTR");
    assert_eq!(tr.frames.len(), 41, "41 键");
    assert_eq!(tr.global_seq_id, 0xffff_ffff, "非全局序列轨");
    assert!(
        plane.node.rotation.is_none() && plane.node.scale.is_none(),
        "只有平移轨"
    );
    let at = |t: u32| -> [f32; 3] {
        // 线性插值（线型 0/1 同式；本轨只用于逐键断言，键值本身即读数）
        let f = &tr.frames;
        if t <= f[0].time {
            return [f[0].values[0], f[0].values[1], f[0].values[2]];
        }
        for w in f.windows(2) {
            if t >= w[1].time {
                continue;
            }
            let (a, b) = (&w[0], &w[1]);
            let span = (b.time - a.time) as f32;
            let u = if span == 0.0 {
                0.0
            } else {
                (t - a.time) as f32 / span
            };
            return [
                a.values[0] + (b.values[0] - a.values[0]) * u,
                a.values[1] + (b.values[1] - a.values[1]) * u,
                a.values[2] + (b.values[2] - a.values[2]) * u,
            ];
        }
        let l = f.last().unwrap();
        [l.values[0], l.values[1], l.values[2]]
    };
    // Birth 起点 0 → 3500 钳到 −0.594891；Stand 区间 [3667,4667] 恒 −0.594891；Death 5500 回 0
    assert!(at(2500)[1].abs() < 1e-6, "2500=0");
    assert!(close(at(3500)[1], -0.594891, 1e-5), "3500=-0.594891");
    assert!(close(at(3667)[1], -0.594891, 1e-5), "Stand 起点");
    assert!(close(at(4667)[1], -0.594891, 1e-5), "Stand 钳尾");
    assert!(at(5500)[1].abs() < 1e-6, "5500=0（MainMenu Death 滑出）");
    println!(
        "PLANE02-KGTR keys={} t2500={:?} t3500={:?} t4667={:?} t5500={:?}",
        tr.frames.len(),
        at(2500),
        at(3500),
        at(4667),
        at(5500)
    );

    // ── F3 逐件屏域（bind vs Stand 钳尾） ──
    let sk = Skeleton::build(&model);
    let vn = resolve_vertex_nodes(&model, &sk).expect("组链解析");
    let n = model.geosets.len();
    let mut offs = vec![0usize; n + 1];
    for &g in &vn.geoset_of_vertex {
        offs[g + 1] += 1;
    }
    for i in 0..n {
        offs[i + 1] += offs[i];
    }
    let world_tail = sk.evaluate(4667.0);
    let world_bind = sk.evaluate(0.0);
    println!("G-IDX  bind-y            tail-y           bind-x            tail-x");
    for gi in [0usize, 1, 2, 3, 4, 5, 6, 8, 9, 10, 20, 21, 22, 23] {
        let b = rest_bounds(&model, gi);
        let wb = skinned_bounds(&model, gi, &offs, &world_bind, &vn);
        let wt = skinned_bounds(&model, gi, &offs, &world_tail, &vn);
        println!(
            "G[{gi:02}] y[{:.3},{:.3}]→[{:.3},{:.3}]  x[{:.3},{:.3}]→[{:.3},{:.3}]",
            wb.lo[1], wb.hi[1], wt.lo[1], wt.hi[1], wb.lo[0], wb.hi[0], wt.lo[0], wt.hi[0]
        );
        let _ = b;
        assert!(
            close(wb.lo[1], b.lo[1], 1e-3),
            "t=0 无位移=绑定域（G[{gi}] y_lo）"
        );
    }
    // t=0（序列外，钳首键）＝绑定域；t=4667＝滑入后
    let g02_bind = skinned_bounds(&model, 2, &offs, &world_bind, &vn);
    let g02_tail = skinned_bounds(&model, 2, &offs, &world_tail, &vn);
    assert!(close(g02_bind.lo[1], 0.772, 1e-3), "G[02] 绑定 y_lo");
    assert!(close(g02_tail.lo[1], 0.177, 1e-3), "G[02] 钳尾 y_lo");
    assert!(close(g02_tail.hi[1], 0.502, 1e-3), "G[02] 钳尾 y_hi");
    assert!(
        close(g02_tail.lo[0], 0.557, 1e-3) && close(g02_tail.hi[0], 0.957, 1e-3),
        "G[02] x 不随轨"
    );
    let g04_tail = skinned_bounds(&model, 4, &offs, &world_tail, &vn);
    assert!(
        close(g04_tail.lo[1], 0.167, 1e-3) && close(g04_tail.hi[1], 0.517, 1e-3),
        "G[04] 钳尾 y"
    );
    let g08_tail = skinned_bounds(&model, 8, &offs, &world_tail, &vn);
    assert!(
        close(g08_tail.lo[1], 0.171, 1e-3) && close(g08_tail.hi[1], 0.206, 1e-3),
        "G[08] 钳尾 y"
    );

    // ── F4 屏矩形覆盖判定（UI 域 x∈[0,0.8]、y∈[0,0.6]） ──
    let clip = |b: &Bounds| -> (f32, f32, f32, f32) {
        (
            b.lo[0].max(0.0),
            b.lo[1].max(0.0),
            b.hi[0].min(UI_W),
            b.hi[1].min(UI_H),
        )
    };
    let (x0, y0, x1, y1) = clip(&g02_tail);
    assert!(x1 > x0 && y1 > y0, "G[02] 钳尾域与屏矩形相交＝面上有件");
    let px = |v: f32, span: f32, n: f32| v / span * n;
    println!(
        "COVER G[02] tail clip=UI x[{x0:.3},{x1:.3}] y[{y0:.3},{y1:.3}] -> px x[{:.0},{:.0}] y[{:.0},{:.0}] area={:.0}%",
        px(x0, UI_W, 800.0),
        px(x1, UI_W, 800.0),
        (1.0 - y1 / UI_H) * 600.0,
        (1.0 - y0 / UI_H) * 600.0,
        (x1 - x0) * (y1 - y0) * 100.0 / (UI_W * UI_H)
    );
    // 绑定姿态在屏外（y_lo > UI_H）＝不滑入就看不见
    assert!(g02_bind.lo[1] > UI_H, "绑定姿态在屏上方之外（事实②）");

    // ── F5 产品可见集同表（GEOA 区间内采样） ──
    let parts: Vec<u32> = (0..model.geosets.len() as u32).collect();
    let gat = GeosetAlphaTable::build(&model, &parts);
    let vis = |seq: usize| -> Vec<usize> {
        (0..parts.len())
            .filter(|&p| {
                gat.byte_at(p, seq, 500, &[])
                    .map(|b| b > 0)
                    .unwrap_or(false)
            })
            .collect()
    };
    let v5 = vis(5);
    println!("VISIBLE seq=5 n={} {:?}", v5.len(), v5);
    for gi in [2usize, 3, 4, 5, 6, 8] {
        assert!(
            v5.contains(&gi),
            "G[{gi}] 在 Stand 媒体序号 5 的可见集内（E-0306 事实②）"
        );
    }
    // 无 GEOA 记录＝恒可见（G[00]/G[01]；byte_at=None）
    println!(
        "BYTES G[00]={:?} G[01]={:?} G[02]={:?}",
        gat.byte_at(0, 5, 500, &[]),
        gat.byte_at(1, 5, 500, &[]),
        gat.byte_at(2, 5, 500, &[])
    );

    // ── 材质层（面板族的混合模式与纹理） ──
    for (gi, mat) in [(2usize, 2usize), (4, 4), (5, 5), (6, 6), (8, 8)] {
        let m = &model.materials[mat];
        let l = &m.layers[0];
        println!(
            "MAT G[{gi:02}] mat={mat} filter={} shading={:x} tex={} alpha={} track={}",
            l.filter_mode,
            l.shading_flags,
            l.texture_id,
            l.alpha_f32,
            l.alpha_track.is_some()
        );
        assert_eq!(l.filter_mode, 2, "G[{gi}] filter=blend（2）");
        assert!(
            (l.alpha_f32 - 1.0).abs() < 1e-6 && l.alpha_track.is_none(),
            "静态全 alpha、无 KMTA"
        );
    }
    let t2 = &model.textures[2];
    println!("TEX[2] path={:?} flags={}", t2.path, t2.flags);
    assert_eq!(
        t2.path.to_ascii_lowercase(),
        "ui\\glues\\spritelayers\\expansion\\gluescreen-panel-metalpieces-expansion.blp"
    );
}
