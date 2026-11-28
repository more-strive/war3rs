//! E-0302 第 57 轮落码契约验收（菜单台账第 58 轮·T3 写码窗；纯消费零新取证）。
//!
//! 证据契约＝`docs/evidence/e0302.md`「落码契约（第 57 轮修订）」1–8。验收输入/预期全部取自在档摘要
//! （引擎真实字节执行读数），本套件只做产品对拍：
//! - 刀①（`b1_*`，契约 4 四元数分量序）：`e0302-sampler-emu.txt` E 节、`e0302-corner-death-pose.txt` B／I 节。
//! - 刀②（`b2_*`，契约 1／2／3／5／8 采样核＋全局钟＋标量族）：`e0302-sampler-emu.txt` B 节帧范围例＋
//!   F 节 29 条（出参 float32 位型、槽 (帧 a,帧 b,分母)）；语料＝`e0302-corner-death-pose.txt` B／D／E／F 节
//!   （探针 A–H 节口径＝不含 PIVT 的 FK——对拍时模型枢轴清零，见 [`without_pivots`]）。
//! - 刀③（`b3_*`，契约 6／7 枢轴式）：`e0302-pivot-trs-emu.txt` E／F 节；语料＝`e0302-corner-death-pose.txt` I 节。
//!
//! 口径：产品 Xform＝列主序 4×4 列向量约定；引擎矩阵＝12 浮点行主序 3×4 行向量约定（互为转置）——两者的
//! 3×3 块是同一数列：`x[c*4+r] = e[c*3+r]`、平移 `x[12+c] = e[9+c]`。语料读数＝探针 float64 模型值，产品 float32 求值，
//! 容差按量级给（向量 1e-5；角层 AABB 2e-4；背景位移 0.05＋1e-4×值）。
//! 语料缺席＝skip-with-reason 早退。旧入口 `Skeleton::evaluate`（整轨采样）在本套件里只当对照量。

use std::path::Path;

use war3::model::{BoneNode, GenObject, KeyFrameF32, KeyTrackF32, MdlxModel, Sequence};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::anima::{
    bone_palette_entry, build_bone_palette_band, build_palette_band, eval_quat, eval_vec3,
    frame_ranges, locate, mul, palette_transform_vertex, resolve_vertex_nodes, sample_scalar,
    trs_local, PaletteEntry, SeqTime, Skeleton, TrackRange, VertexNodeMap, Xform, IDENTITY,
};
use war3::render::model3d::ModelMesh;
use war3::render::{SeqClock, SequenceSpan};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GSEQ_NONE: u32 = 0xffff_ffff;

const MAINMENU: (&str, &str, usize) = (
    "war3.mpq",
    "UI\\Glues\\MainMenu\\MainMenu3d\\MainMenu3d.mdx",
    2_142_419,
);
const EXP: (&str, &str, usize) = (
    "War3x.mpq",
    "UI\\Glues\\MainMenu\\MainMenu3D_exp\\MainMenu3D_exp.mdx",
    798_240,
);
/// 角层两生效档（覆盖序：TopLeft-Expansion 取 War3x.mpq、TopRight-Expansion 取 War3Patch.mpq）。
const TOPLEFT: (&str, &str, usize) = (
    "War3x.mpq",
    "UI\\Glues\\SpriteLayers\\Expansion\\TopLeftPanel-Expansion.mdx",
    360_016,
);
const TOPRIGHT: (&str, &str, usize) = (
    "War3Patch.mpq",
    "UI\\Glues\\SpriteLayers\\Expansion\\TopRightPanel-Expansion.mdx",
    339_976,
);
/// Logo 两档（单节点、无骨组；Birth [0,500] 非循环）。
const LOGO: (&str, &str, usize) = (
    "war3.mpq",
    "UI\\Glues\\MainMenu\\WarCraftIIILogo\\WarCraftIIILogo.mdx",
    1_820,
);
const LOGO_EXP: (&str, &str, usize) = (
    "War3x.mpq",
    "UI\\Glues\\MainMenu\\WarCraftIIILogo_exp\\WarCraftIIILogo_exp.mdx",
    1_820,
);

fn extract((archive, inner, bytes): (&str, &str, usize)) -> Option<MdlxModel> {
    let path = Path::new(INSTALL).join(archive);
    if !path.exists() {
        eprintln!("skip-with-reason: corpus missing: {}", path.display());
        return None;
    }
    let crypt = CryptTable::new();
    let Ok(mut arch) = Archive::open(&path) else {
        eprintln!("skip-with-reason: {archive} open failed");
        return None;
    };
    let Ok(data) = arch.read_file(&crypt, inner.as_bytes()) else {
        eprintln!("skip-with-reason: {inner} extract failed");
        return None;
    };
    assert_eq!(data.len(), bytes, "{inner} 档内字节数");
    match war3::model::parse(&data) {
        Ok(m) => Some(m),
        Err(e) => {
            eprintln!("skip-with-reason: {inner} parse failed: {e}");
            None
        }
    }
}

// ─────────────────────────
// 通用小工具
// ─────────────────────────

fn key(time: u32, values: &[f32], in_tan: &[f32], out_tan: &[f32]) -> KeyFrameF32 {
    let mut tangents = in_tan.to_vec();
    tangents.extend_from_slice(out_tan);
    KeyFrameF32 {
        time,
        values: values.to_vec(),
        tangents,
    }
}

fn trk(line_type: u32, gseq: u32, frames: Vec<KeyFrameF32>) -> KeyTrackF32 {
    KeyTrackF32 {
        line_type,
        global_seq_id: gseq,
        frames,
    }
}

fn f32s(bits: &[u32]) -> Vec<f32> {
    bits.iter().map(|&b| f32::from_bits(b)).collect()
}

/// 引擎 float32 中间量的对拍容差（摘要建议 rel/abs 1e-5）。
fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1e-5 * (1.0 + a.abs().max(b.abs()))
}

fn near(got: f32, want: f32, tol: f32) -> bool {
    (got - want).abs() <= tol
}

/// 合成序列记录（刀③节的合成骨模型用）。
fn seq(name: &str, interval: (u32, u32), looping: bool) -> Sequence {
    Sequence {
        name: name.into(),
        interval,
        move_speed: 0.0,
        non_looping: u32::from(!looping),
        rarity: 0.0,
        sync_point: 0,
        extent: 0.0,
        bounds_min: [0.0; 3],
        bounds_max: [0.0; 3],
    }
}

fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

// ─────────────────────────
// 语料装配（骨架＋组链＋网格；CPU 蒙皮与 Model3dRenderer::animate 同源）
// ─────────────────────────

struct Rig {
    sk: Skeleton,
    vn: VertexNodeMap,
    mesh: ModelMesh,
    /// 全局顶点下标→GEOS 下标（ModelMesh 顶点序＝非空几何集声明序串接）。
    gs_of_vertex: Vec<usize>,
}

fn rig(model: &MdlxModel) -> Rig {
    let mesh = ModelMesh::build(model);
    let sk = Skeleton::build(model);
    let vn = resolve_vertex_nodes(model, &sk).expect("组链解析");
    let mut gs_of_vertex = Vec::with_capacity(mesh.vertices.len());
    for (gi, gs) in model.geosets.iter().enumerate() {
        if gs.positions.is_empty() || gs.indices.is_empty() {
            continue;
        }
        gs_of_vertex.extend(std::iter::repeat(gi).take(gs.positions.len()));
    }
    assert_eq!(gs_of_vertex.len(), mesh.vertices.len(), "顶点序对齐");
    Rig {
        sk,
        vn,
        mesh,
        gs_of_vertex,
    }
}

impl Rig {
    fn ctx<'a>(&self, t_abs: i64, durs: &'a [u32], times: &'a [u32]) -> SeqTime<'a> {
        SeqTime {
            seq: 0,
            t_abs,
            global_durs: durs,
            global_times: times,
        }
    }

    /// 首圈累加钟（姿态探针 A–H 节口径 gtime=t）：`times[g]=t mod GLBS[g]`。
    fn first_loop_globals(&self, t: i64) -> (Vec<u32>, Vec<u32>) {
        let durs = self.sk.global_sequences().to_vec();
        let times = durs
            .iter()
            .map(|&d| if d == 0 { 0 } else { (t % i64::from(d)) as u32 })
            .collect();
        (durs, times)
    }

    /// CPU 蒙皮：`bone`=骨调色板 `T(−P)·W`（契约 7），否则＝世界变换直乘（旧口径）。
    fn skinned(&self, world: &[Xform], bone: bool) -> Vec<[f32; 3]> {
        let palette: Vec<Vec<PaletteEntry>> = self
            .vn
            .palette_members
            .iter()
            .map(|band| {
                if bone {
                    build_bone_palette_band(band, world, self.sk.pivots())
                } else {
                    build_palette_band(band, world)
                }
            })
            .collect();
        self.mesh
            .vertices
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let e = self
                    .vn
                    .geoset_of_vertex
                    .get(i)
                    .and_then(|&s| palette.get(s))
                    .and_then(|band| {
                        self.vn
                            .group_of_vertex
                            .get(i)
                            .and_then(|&g| band.get(g as usize))
                    });
                match e {
                    Some(e) => palette_transform_vertex(e, [v[0], v[1], v[2]]),
                    None => [v[0], v[1], v[2]],
                }
            })
            .collect()
    }

    fn file_positions(&self) -> Vec<[f32; 3]> {
        self.mesh
            .vertices
            .iter()
            .map(|v| [v[0], v[1], v[2]])
            .collect()
    }

    /// SEQS[0] 时刻 `t` 下可见部件所在的 GEOS 下标集（升序）。
    fn visible_geosets(&self, t: i64) -> Vec<usize> {
        let mut out: Vec<usize> = (0..self.mesh.parts.len())
            .filter(|&i| self.mesh.geoset_alpha.visible(i, 0, t, &[]))
            .map(|i| self.mesh.part_geoset[i] as usize)
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    fn maxdisp(&self, a: &[[f32; 3]], b: &[[f32; 3]], sel: &dyn Fn(usize) -> bool) -> f32 {
        (0..a.len())
            .filter(|&i| sel(self.gs_of_vertex[i]))
            .map(|i| dist(a[i], b[i]))
            .fold(0.0f32, f32::max)
    }

    fn ndisp(
        &self,
        a: &[[f32; 3]],
        b: &[[f32; 3]],
        sel: &dyn Fn(usize) -> bool,
        thr: f32,
    ) -> usize {
        (0..a.len())
            .filter(|&i| sel(self.gs_of_vertex[i]))
            .filter(|&i| dist(a[i], b[i]) > thr)
            .count()
    }
}

/// 置换模型法（标定「wxyz 读法」）：把每把 KGRT 键（含切线）的 (x,y,z,w) 改存为 (y,z,w,x)——
/// xyzw 读法读到 permuted 值＝旧产品 wxyz 读法读原值（`to_wxyz(q,"wxyz")` 同义）。
fn permuted_quats(mut m: MdlxModel) -> MdlxModel {
    fn rot(v: &mut [f32], off: usize) {
        let (a, b, c) = (v[off + 1], v[off + 2], v[off + 3]);
        v[off + 3] = v[off];
        v[off] = a;
        v[off + 1] = b;
        v[off + 2] = c;
    }
    fn fix(k: &mut KeyTrackF32) {
        for f in &mut k.frames {
            if f.values.len() == 4 {
                rot(&mut f.values, 0);
            }
            if f.tangents.len() >= 8 {
                rot(&mut f.tangents, 0);
                rot(&mut f.tangents, 4);
            }
        }
    }
    for b in &mut m.bones {
        if let Some(k) = &mut b.node.rotation {
            fix(k);
        }
    }
    for h in &mut m.helpers {
        if let Some(k) = &mut h.rotation {
            fix(k);
        }
    }
    m
}

/// 姿态探针 A–H 节口径＝不含 PIVT 的 FK（枢轴只在 I 节）：对拍这些节的登记读数时把模型枢轴清零
/// （`evaluate_in_sequence` 自刀③起恒含枢轴差——枢轴全零时与无枢轴 FK 等价）。
fn without_pivots(mut m: MdlxModel) -> MdlxModel {
    m.pivots = vec![[0.0; 3]; m.pivots.len()];
    m
}

// ═════════════════════════
// 刀① 四元数分量序（契约 4）
// ═════════════════════════

/// 引擎 12 元（行主序 3×4 行向量；3×3 块与产品列主序 Xform 同数列）逐项对拍：`out = A × trs_local(t+dp, q, s)`。
fn check_step(
    t: Option<[f32; 3]>,
    q: Option<[f32; 4]>,
    s: Option<[f32; 3]>,
    dp: [f32; 3],
    engine: &[f32; 12],
    label: &str,
) {
    let mut a = IDENTITY;
    a[12..15].copy_from_slice(&[10.0, 20.0, 30.0]);
    let mut tv = t.unwrap_or([0.0; 3]);
    for (x, d) in tv.iter_mut().zip(dp) {
        *x += d;
    }
    let out = mul(
        &a,
        &trs_local(tv, q.unwrap_or([0.0, 0.0, 0.0, 1.0]), s.unwrap_or([1.0; 3])),
    );
    for r in 0..3 {
        for c in 0..3 {
            assert!(
                close(out[c * 4 + r], engine[c * 3 + r]),
                "{label}：x[{c},{r}]={} vs 引擎 e[{}]={}",
                out[c * 4 + r],
                c * 3 + r,
                engine[c * 3 + r]
            );
        }
    }
    for c in 0..3 {
        assert!(
            close(out[12 + c], engine[9 + c]),
            "{label}：平移[{c}]={} vs 引擎 {}",
            out[12 + c],
            engine[9 + c]
        );
    }
}

#[test]
fn b1_quat_identity_is_unit_and_file_rotz90_matches_engine() {
    // 恒等键 (0,0,0,1)＝单位旋转（旧读法把它读成绕 z 180°）。
    assert_eq!(
        trs_local([0.0; 3], [0.0, 0.0, 0.0, 1.0], [1.0; 3]),
        IDENTITY
    );
    // pivot-trs-emu F 第 3 行「A·绕 z 90°」（q=(0,0,0.7071068,0.7071068)，引擎 float32 位型）。
    let e3: [f32; 12] = f32s(&[
        0xb400_0000,
        0x3f80_0001,
        0x0000_0000,
        0xbf80_0001,
        0xb400_0000,
        0x0000_0000,
        0x0000_0000,
        0x0000_0000,
        0x3f80_0000,
        0x4120_0000,
        0x41a0_0000,
        0x41f0_0000,
    ])
    .try_into()
    .unwrap();
    check_step(
        None,
        Some([0.0, 0.0, 0.707_106_8, 0.707_106_8]),
        None,
        [0.0; 3],
        &e3,
        "A·绕 z 90°",
    );
}

/// sampler-emu E 节：`this`=RotZ90＋平移行 (10,20,30)（行主序 12 元）、q=(0.3826834,0,0,0.9238795)
/// ⇒ out=[0,-1,0, 0.707107,0,0.707107, -0.707107,0,0.707107, 10,20,30]（`this←S·this`）。
#[test]
fn b1_engine_apply_nonunit_this_matches_trs_local() {
    let this: [f32; 12] = [
        0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 10.0, 20.0, 30.0,
    ];
    let mut a = IDENTITY;
    for r in 0..3 {
        for c in 0..3 {
            a[c * 4 + r] = this[c * 3 + r];
        }
    }
    a[12..15].copy_from_slice(&this[9..12]);
    let out = mul(
        &a,
        &trs_local([0.0; 3], [0.382_683_4, 0.0, 0.0, 0.923_879_5], [1.0; 3]),
    );
    let want = [
        0.0, -1.0, 0.0, 0.707_107, 0.0, 0.707_107, -0.707_107, 0.0, 0.707_107, 10.0, 20.0, 30.0,
    ];
    for r in 0..3 {
        for c in 0..3 {
            assert!(
                close(out[c * 4 + r], want[c * 3 + r]),
                "x[{c},{r}]={}",
                out[c * 4 + r]
            );
        }
    }
    for c in 0..3 {
        assert_eq!(out[12 + c], want[9 + c]);
    }
}

/// 角层 Death 首帧：旧入口整轨采样下 wxyz 读法曾把齿轮骨的首键 (0,0,0,1) 读成绕 z 180°，可见件对文件
/// 原位位移 0.22257（TopLeft）／1.66626（TopRight）（corner-death-pose B 节）；按 (x,y,z,w) 读后归零。
#[test]
fn b1_corner_first_frame_legacy_pose_equals_bind() {
    for (row, name) in [(TOPLEFT, "TopLeft"), (TOPRIGHT, "TopRight")] {
        let Some(m) = extract(row) else {
            continue;
        };
        let r = rig(&m);
        let vis = r.visible_geosets(0);
        assert_eq!(
            vis.len(),
            if name == "TopLeft" { 7 } else { 11 },
            "{name} 首帧可见件数"
        );
        let legacy = r.skinned(&r.sk.evaluate(0.0), false);
        let d = r.maxdisp(&legacy, &r.file_positions(), &|gi| vis.contains(&gi));
        assert!(
            d < 1e-5,
            "{name}：xyzw 读法下首帧可见件位移 {d}（登记读法差 0.22257／1.66626）"
        );
    }
}

/// 置换模型法标定＋e0301「PIVT 补偿证伪锚」对合（corner-death-pose I 节）：「整轨取样首键保持＋四元数按
/// wxyz 读＋无枢轴补偿」对文件原位的位移顶点＝360/1256（TopLeft，max 996.52）、172/780（TopRight，max≈2.83）。
#[test]
fn b1_permuted_model_reproduces_e0301_wxyz_anchor() {
    let rows = [
        (TOPLEFT, "TopLeft", 1256usize, 360usize, 996.52f32),
        (TOPRIGHT, "TopRight", 780, 172, 2.83),
    ];
    for (row, name, verts, want_n, want_max) in rows {
        let Some(m) = extract(row) else {
            continue;
        };
        let r = rig(&permuted_quats(m));
        assert_eq!(r.mesh.vertices.len(), verts, "{name} 全顶点数");
        let legacy = r.skinned(&r.sk.evaluate(0.0), false);
        let file = r.file_positions();
        let all = |_: usize| true;
        let n = r.ndisp(&legacy, &file, &all, 1e-3);
        let mx = r.maxdisp(&legacy, &file, &all);
        println!("{name}: wxyz 读法对文件原位 位移顶点={n}/{verts} max={mx:.2}");
        assert_eq!(n, want_n, "{name} 位移顶点数");
        assert!(near(mx, want_max, 0.05), "{name}: max={mx} vs {want_max}");
    }
}

// ═════════════════════════
// 刀②a 采样核（契约 1／2／5／8）＋刀②b 标量族（契约 3）
// ═════════════════════════

/// 契约 1 帧范围（sampler-emu B 节例）：键 [16653, 23393, 43629, 47535, 54470, 71009]×序列
/// [(0,30554), (30561,43629), (43629,82286)] ⇒ [(0,2), (2,1), (3,3)]——共享端点键 43629 只归前驱序列。
#[test]
fn b2_frame_ranges_cursor_monotonic_example() {
    let frames: Vec<KeyFrameF32> = [16653u32, 23393, 43629, 47535, 54470, 71009]
        .iter()
        .map(|&t| key(t, &[0.0], &[], &[]))
        .collect();
    let seqs = [(0u32, 30554u32), (30561, 43629), (43629, 82286)];
    let got = frame_ranges(&frames, &seqs);
    let want = [
        TrackRange { first: 0, count: 2 },
        TrackRange { first: 2, count: 1 },
        TrackRange { first: 3, count: 3 },
    ];
    assert_eq!(got, want, "first/count（共享端点键 43629 只归前驱序列）");
    // 无序列的轨＝单伪范围 {0,键数}；空轨＝{0,0}。
    assert_eq!(
        frame_ranges(&frames, &[]),
        vec![TrackRange { first: 0, count: 6 }]
    );
    assert_eq!(
        frame_ranges(&[], &seqs),
        vec![TrackRange { first: 0, count: 0 }; 3]
    );
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fam {
    Scalar,
    Vec3,
    Quat,
}

struct V {
    fam: Fam,
    lt: u32,
    gseq: u32,
    seqs: Vec<(u32, u32)>,
    t: i64,
    dur: u32,
    keys: Vec<(u32, Vec<f32>, Vec<f32>, Vec<f32>)>,
    /// 引擎写出参（float32 位型）；None＝不写。
    out: Option<Vec<u32>>,
    /// 引擎槽 (帧 a,帧 b,分母)；None＝域内无键（槽不动）。
    slot: Option<(i64, i64, i64)>,
    label: &'static str,
}

#[allow(clippy::too_many_arguments)]
fn mk(
    fam: Fam,
    lt: u32,
    gseq: u32,
    seqs: &[(u32, u32)],
    t: i64,
    dur: u32,
    keys: Vec<(u32, Vec<f32>, Vec<f32>, Vec<f32>)>,
    out: Option<&[u32]>,
    slot: Option<(i64, i64, i64)>,
    label: &'static str,
) -> V {
    V {
        fam,
        lt,
        gseq,
        seqs: seqs.to_vec(),
        t,
        dur,
        keys,
        out: out.map(<[u32]>::to_vec),
        slot,
        label,
    }
}

fn k(t: u32, v: &[f32]) -> (u32, Vec<f32>, Vec<f32>, Vec<f32>) {
    (t, v.to_vec(), Vec::new(), Vec::new())
}

fn kt(t: u32, v: &[f32], i: &[f32], o: &[f32]) -> (u32, Vec<f32>, Vec<f32>, Vec<f32>) {
    (t, v.to_vec(), i.to_vec(), o.to_vec())
}

/// sampler-emu F 节 29 条（引擎真实执行读数）。无状态对拍说明：引擎「已求值旗置位后 n≤1 不写」＝出参保持
/// 首遍写定值，产品无状态求值恒给首遍值——flags=1 的三条按首遍值对拍（摘要给的是哨兵）。
#[test]
fn b2_sampler_acceptance_vectors() {
    let s = [(0u32, 667u32)];
    let long = [(0u32, 33_333u32)];
    let vecs: Vec<V> = vec![
        mk(
            Fam::Scalar,
            1,
            GSEQ_NONE,
            &s,
            333,
            0,
            vec![k(0, &[1.0]), k(667, &[0.0])],
            Some(&[0x3f00_3120]),
            Some((0, 1, 333)),
            "线性·段内",
        ),
        mk(
            Fam::Scalar,
            1,
            GSEQ_NONE,
            &s,
            667,
            0,
            vec![k(100, &[1.0]), k(500, &[0.0])],
            Some(&[0x3f20_1eaf]),
            Some((1, 0, 167)),
            "线性·末键后（回绕段）",
        ),
        mk(
            Fam::Scalar,
            1,
            GSEQ_NONE,
            &s,
            50,
            0,
            vec![k(100, &[1.0]), k(500, &[0.0])],
            Some(&[0xbe3f_c2a3]),
            Some((1, 0, -50)),
            "线性·首键前（回绕段外推）",
        ),
        mk(
            Fam::Scalar,
            1,
            GSEQ_NONE,
            &s,
            667,
            0,
            vec![k(0, &[1.0]), k(667, &[0.0])],
            Some(&[0x0000_0000]),
            Some((1, 0, 0)),
            "线性·t==end==末键",
        ),
        mk(
            Fam::Scalar,
            0,
            GSEQ_NONE,
            &s,
            600,
            0,
            vec![k(0, &[1.0]), k(300, &[0.5]), k(600, &[0.0])],
            Some(&[0x0000_0000]),
            Some((2, 0, 0)),
            "阶跃·末键",
        ),
        mk(
            Fam::Scalar,
            2,
            GSEQ_NONE,
            &s,
            250,
            0,
            vec![k(100, &[1.0]), k(500, &[0.0])],
            Some(&[0x3f2f_0000]),
            Some((0, 1, 150)),
            "Hermite·段内",
        ),
        mk(
            Fam::Scalar,
            3,
            GSEQ_NONE,
            &s,
            250,
            0,
            vec![
                kt(100, &[1.0], &[0.5], &[0.5]),
                kt(500, &[0.0], &[-0.5], &[-0.5]),
            ],
            Some(&[0x3eaa_0000]),
            Some((0, 1, 150)),
            "Bezier·段内",
        ),
        mk(
            Fam::Scalar,
            4,
            GSEQ_NONE,
            &s,
            250,
            0,
            vec![k(100, &[1.0]), k(500, &[0.0])],
            None,
            Some((0, 1, 150)),
            "lt>3·返 1 不写",
        ),
        mk(
            Fam::Scalar,
            1,
            GSEQ_NONE,
            &s,
            300,
            0,
            vec![k(1000, &[1.0])],
            Some(&[0x3f40_0000]),
            None,
            "域内无键·首遍写缺省",
        ),
        mk(
            Fam::Scalar,
            1,
            GSEQ_NONE,
            &s,
            300,
            0,
            vec![k(1000, &[1.0])],
            Some(&[0x3f40_0000]),
            None,
            "域内无键·旗置位后返 0（首遍值保持）",
        ),
        mk(
            Fam::Scalar,
            1,
            GSEQ_NONE,
            &s,
            300,
            0,
            vec![k(200, &[0.25])],
            Some(&[0x3e80_0000]),
            Some((0, 0, 100)),
            "单键·旗置位后返 0（首遍值保持）",
        ),
        mk(
            Fam::Scalar,
            1,
            GSEQ_NONE,
            &s,
            300,
            0,
            vec![],
            None,
            None,
            "全轨零键·返 0",
        ),
        mk(
            Fam::Scalar,
            1,
            0,
            &s,
            100,
            1000,
            vec![k(0, &[1.0]), k(1000, &[0.0])],
            Some(&[0x3f66_6666]),
            Some((0, 1, 100)),
            "全局·段内",
        ),
        mk(
            Fam::Scalar,
            1,
            0,
            &s,
            800,
            1000,
            vec![k(0, &[1.0]), k(600, &[0.0])],
            Some(&[0x403f_0b76]),
            Some((1, 0, 200)),
            "全局·末键后（跨度=序列长−0.6dur）",
        ),
        mk(
            Fam::Scalar,
            1,
            0,
            &long,
            800,
            1000,
            vec![k(0, &[1.0]), k(600, &[0.0])],
            Some(&[0x3bc8_36bf]),
            Some((1, 0, 200)),
            "全局·末键后（长序列）",
        ),
        // 勘正（2026-11-28 菜单 M2 写码窗·连带一）：本条原锚 out=0x4091_745d、槽 (1,0,−150) 是第 57 轮探针在
        // **手造记录**（文件绝对时刻）上的引擎读数；`e0302.md` 第 61 轮事实㉖定谳引擎记录构造族对全局轨把键时刻
        // 减首键时刻（首键钉在钟 0），手造记录形不可达、「首键前回绕」分支不实现（修订稿契约 5）。现锚＝真实构造体
        // （FUN_6f780270）＋真实采样体（FUN_6f77a940）的执行读数，见 `evidence/summaries/e0302-gseq-firstkey.txt`
        // 首例（键 200／900、钟 50 ⇒ out=0x3f6db6db、槽 [0,1,50]）。其余 28 条输入的首键时刻皆 0，读数不变。
        mk(
            Fam::Scalar,
            1,
            0,
            &s,
            50,
            1000,
            vec![k(200, &[1.0]), k(900, &[0.0])],
            Some(&[0x3f6d_b6db]),
            Some((0, 1, 50)),
            "全局·首键前",
        ),
        mk(
            Fam::Vec3,
            1,
            GSEQ_NONE,
            &s,
            333,
            0,
            vec![k(0, &[1.0, 2.0, 3.0]), k(667, &[5.0, 6.0, 7.0])],
            Some(&[0x403f_cedf, 0x407f_cedf, 0x409f_e770]),
            Some((0, 1, 333)),
            "线性·段内",
        ),
        mk(
            Fam::Vec3,
            1,
            GSEQ_NONE,
            &s,
            667,
            0,
            vec![k(100, &[1.0, 2.0, 3.0]), k(500, &[5.0, 6.0, 7.0])],
            Some(&[0x401f_e151, 0x405f_e152, 0x408f_f0a8]),
            Some((1, 0, 167)),
            "线性·末键后",
        ),
        mk(
            Fam::Vec3,
            1,
            GSEQ_NONE,
            &s,
            50,
            0,
            vec![k(100, &[1.0, 2.0, 3.0]), k(500, &[5.0, 6.0, 7.0])],
            Some(&[0x40b7_f854, 0x40d7_f854, 0x40f7_f855]),
            Some((1, 0, -50)),
            "线性·首键前",
        ),
        mk(
            Fam::Vec3,
            2,
            GSEQ_NONE,
            &s,
            250,
            0,
            vec![
                kt(100, &[1.0, 2.0, 3.0], &[0.0; 3], &[10.0; 3]),
                kt(500, &[5.0, 6.0, 7.0], &[-10.0; 3], &[0.0; 3]),
            ],
            Some(&[0x4093_8000, 0x40b3_8000, 0x40d3_8000]),
            Some((0, 1, 150)),
            "Hermite·段内",
        ),
        mk(
            Fam::Vec3,
            3,
            GSEQ_NONE,
            &s,
            250,
            0,
            vec![
                kt(100, &[1.0, 2.0, 3.0], &[0.5; 3], &[4.0, 5.0, 6.0]),
                kt(500, &[5.0, 6.0, 7.0], &[2.0, 1.0, 0.0], &[7.0; 3]),
            ],
            Some(&[0x4032_c000, 0x4051_0000, 0x406f_4000]),
            Some((0, 1, 150)),
            "Bezier·段内",
        ),
        mk(
            Fam::Vec3,
            4,
            GSEQ_NONE,
            &s,
            250,
            0,
            vec![k(100, &[1.0, 2.0, 3.0]), k(500, &[5.0, 6.0, 7.0])],
            None,
            Some((0, 1, 150)),
            "lt>3·缺省保持",
        ),
        mk(
            Fam::Vec3,
            1,
            GSEQ_NONE,
            &s,
            300,
            0,
            vec![k(1000, &[1.0, 2.0, 3.0])],
            None,
            None,
            "域内无键·返 0",
        ),
        mk(
            Fam::Vec3,
            1,
            0,
            &s,
            800,
            1000,
            vec![k(0, &[1.0, 2.0, 3.0]), k(600, &[5.0, 6.0, 7.0])],
            Some(&[0xc0de_16ed, 0xc0be_16ec, 0xc09e_16ec]),
            Some((1, 0, 200)),
            "全局·末键后",
        ),
        mk(
            Fam::Quat,
            1,
            GSEQ_NONE,
            &s,
            333,
            0,
            vec![
                k(0, &[0.0, 0.0, 0.0, 1.0]),
                k(667, &[0.0, 0.382_683, 0.0, 0.923_879]),
            ],
            Some(&[0x0000_0000, 0x3e47_7915, 0x0000_0000, 0x3f7b_188f]),
            Some((0, 1, 333)),
            "slerp·段内",
        ),
        mk(
            Fam::Quat,
            2,
            GSEQ_NONE,
            &s,
            250,
            0,
            vec![
                kt(
                    100,
                    &[0.0, 0.0, 0.0, 1.0],
                    &[0.0; 4],
                    &[0.0, 0.1, 0.0, 0.994_987_4],
                ),
                kt(
                    500,
                    &[0.0, 0.382_683, 0.0, 0.923_879],
                    &[0.0, -0.1, 0.0, 0.994_987_4],
                    &[0.0, 0.0, 0.0, 1.0],
                ),
            ],
            Some(&[0x0000_0000, 0x3db7_72a5, 0x0000_0000, 0x3f7e_f88e]),
            Some((0, 1, 150)),
            "squad·段内",
        ),
        mk(
            Fam::Quat,
            3,
            GSEQ_NONE,
            &s,
            250,
            0,
            vec![
                k(100, &[0.0, 0.0, 0.0, 1.0]),
                k(500, &[0.0, 0.382_683, 0.0, 0.923_879]),
            ],
            None,
            Some((0, 1, 150)),
            "lt=3·恒等保持",
        ),
        mk(
            Fam::Quat,
            1,
            GSEQ_NONE,
            &s,
            300,
            0,
            vec![k(1000, &[0.0, 0.382_683, 0.0, 0.923_879])],
            None,
            None,
            "域内无键·返 0 恒等",
        ),
        mk(
            Fam::Quat,
            1,
            0,
            &s,
            800,
            1000,
            vec![
                k(0, &[0.0, 0.0, 0.0, 1.0]),
                k(600, &[0.0, 0.382_683, 0.0, 0.923_879]),
            ],
            Some(&[0x0000_0000, 0xbf0d_018b, 0x0000_0000, 0x3f55_aa96]),
            Some((1, 0, 200)),
            "全局·末键后",
        ),
    ];
    assert_eq!(vecs.len(), 29);
    let mut bad = 0usize;
    for v in &vecs {
        let frames: Vec<KeyFrameF32> = v.keys.iter().map(|k| key(k.0, &k.1, &k.2, &k.3)).collect();
        let track = trk(v.lt, v.gseq, frames.clone());
        let ranges = if v.gseq == GSEQ_NONE {
            frame_ranges(&frames, &v.seqs)
        } else {
            Vec::new()
        };
        let durs: Vec<u32> = if v.gseq == GSEQ_NONE {
            Vec::new()
        } else {
            vec![v.dur]
        };
        let times: Vec<u32> = if v.gseq == GSEQ_NONE {
            Vec::new()
        } else {
            vec![v.t as u32]
        };
        let ctx = SeqTime {
            seq: 0,
            t_abs: v.t,
            global_durs: &durs,
            global_times: &times,
        };
        let site = locate(&track, &ranges, &v.seqs, &ctx);
        let slot = site.map(|s| (s.a as i64, s.b as i64, i64::from(s.num)));
        if slot != v.slot {
            bad += 1;
            eprintln!("FAIL 槽 {}：{:?} vs 引擎 {:?}", v.label, slot, v.slot);
        }
        let got: Option<Vec<f32>> = match v.fam {
            Fam::Scalar => sample_scalar(&track, &ranges, &v.seqs, &ctx, 0.75).map(|x| vec![x]),
            Fam::Vec3 => site.as_ref().and_then(|s| eval_vec3(&track, s)),
            Fam::Quat => site
                .as_ref()
                .and_then(|s| eval_quat(&track, s))
                .map(|q| q.to_vec()),
        };
        match (&got, &v.out) {
            (None, None) => {}
            (Some(g), Some(w)) if g.len() == w.len() => {
                for (i, (a, b)) in g.iter().zip(f32s(w)).enumerate() {
                    if !close(*a, b) {
                        bad += 1;
                        eprintln!("FAIL 值 {}：分量 {i} {a:?} vs 引擎 {b:?}", v.label);
                    }
                }
            }
            _ => {
                bad += 1;
                eprintln!("FAIL 写/不写 {}：{:?} vs 引擎 {:?}", v.label, got, v.out);
            }
        }
    }
    assert_eq!(bad, 0, "采样核验收向量不符 {bad} 处");
}

/// corner-death-pose E 节：`_exp` Stand，引擎规则采样对旧整轨采样（四元数同按 xyzw、全局钟首圈同值）
/// 的全顶点最大位移＝279.57053／60.95296／659.42108（t=0／16666／33332）。
#[test]
fn b2_exp_engine_sampling_vs_legacy_whole_track() {
    let Some(m) = extract(EXP) else {
        return;
    };
    let r = rig(&without_pivots(m));
    assert_eq!(r.mesh.vertices.len(), 15_979);
    for (t, want) in [
        (0i64, 279.570_53f32),
        (16_666, 60.952_96),
        (33_332, 659.421_08),
    ] {
        let (durs, times) = r.first_loop_globals(t);
        let eng = r.skinned(&r.sk.evaluate_in_sequence(&r.ctx(t, &durs, &times)), false);
        let legacy = r.skinned(&r.sk.evaluate(t as f32), false);
        let d = r.maxdisp(&eng, &legacy, &|_: usize| true);
        println!("_exp t={t}: max|ENG−旧整轨|={d:.5}");
        assert!(near(d, want, 0.05 + 1e-4 * want), "t={t}: {d} vs {want}");
    }
}

/// corner-death-pose D 节（SEQS[0] 首帧、引擎规则姿态、全顶点）：四元数分量序敏感性
/// max|wxyz−xyzw|＝4720.57996（MainMenu3d，受影响几何集 [4,8,9,11,14,15,24,30]）／8398.03109（`_exp`，
/// [0,2,10,11]）；TopRight-Expansion 首帧序不敏感（Death 内有键 KGRT=0）。wxyz 读法经置换模型法复现。
#[test]
fn b2_quaternion_order_sensitivity_matches_pose_probe() {
    let rows: [((&str, &str, usize), &str, f32, &[usize]); 3] = [
        (
            MAINMENU,
            "MainMenu3d",
            4720.579_96,
            &[4, 8, 9, 11, 14, 15, 24, 30],
        ),
        (EXP, "_exp", 8398.031_09, &[0, 2, 10, 11]),
        (TOPRIGHT, "TopRight", 0.0, &[]),
    ];
    for (row, name, want_max, want_moved) in rows {
        let Some(m) = extract(row) else {
            continue;
        };
        let n_geosets = m.geosets.len();
        let pm = permuted_quats(without_pivots(m.clone()));
        let r = rig(&without_pivots(m));
        let p = rig(&pm);
        let empty: Vec<u32> = Vec::new();
        let px = r.skinned(&r.sk.evaluate_in_sequence(&r.ctx(0, &empty, &empty)), false);
        let pw = p.skinned(&p.sk.evaluate_in_sequence(&p.ctx(0, &empty, &empty)), false);
        let all = |_: usize| true;
        let mx = r.maxdisp(&pw, &px, &all);
        let mut moved: Vec<usize> = Vec::new();
        for gi in 0..n_geosets {
            if r.maxdisp(&pw, &px, &|g| g == gi) > 1e-6 {
                moved.push(gi);
            }
        }
        println!("{name}: 首帧 max|wxyz−xyzw|={mx:.5} 受影响几何集={moved:?}");
        assert_eq!(moved, want_moved, "{name} 受影响几何集");
        assert!(
            near(mx, want_max, 0.05 + 1e-4 * want_max),
            "{name}: {mx} vs {want_max}"
        );
    }
}

/// corner-death-pose F 节：全局序列钟口径差（`_exp`，采样不变只换钟）——引擎累加钟对「区间时刻 mod dur」
/// ＝0（elapsed=16667，首圈）／3976.58422（40000）／4710.26885（50000）／4427.21535（100000）。
#[test]
fn b2_global_sequence_clock_accumulates() {
    let Some(m) = extract(EXP) else {
        return;
    };
    let r = rig(&without_pivots(m));
    for (elapsed, want) in [
        (16_667i64, 0.0f32),
        (40_000, 3976.584_22),
        (50_000, 4710.268_85),
        (100_000, 4427.215_35),
    ] {
        let mut clock = SeqClock::reset_at_phase_with_globals(
            SequenceSpan::new(0, 33_333, true),
            0,
            0,
            r.sk.global_sequences(),
        );
        let s = clock.advance(elapsed);
        assert_eq!(s.frame_ms, elapsed % 33_333, "区间帧内时刻");
        let t_abs = s.t_abs_ms;
        let engine = r.skinned(
            &r.sk.evaluate_in_sequence(&r.ctx(
                t_abs,
                r.sk.global_sequences(),
                clock.global_times(),
            )),
            false,
        );
        let prod: Vec<u32> =
            r.sk.global_sequences()
                .iter()
                .map(|&d| {
                    if d == 0 {
                        0
                    } else {
                        (t_abs % i64::from(d)) as u32
                    }
                })
                .collect();
        let legacy_clock = r.skinned(
            &r.sk
                .evaluate_in_sequence(&r.ctx(t_abs, r.sk.global_sequences(), &prod)),
            false,
        );
        let d = r.maxdisp(&engine, &legacy_clock, &|_: usize| true);
        println!("elapsed={elapsed}: max|引擎全局钟−区间时刻钟|={d:.5}");
        assert!(
            near(d, want, 0.05 + 1e-4 * want),
            "elapsed={elapsed}: {d} vs {want}"
        );
    }
}

/// corner-death-pose B 节：角层 Death 态可见件世界 AABB（x,y）——引擎规则首帧（＝文件原位）与尾帧 t=667。
/// 读数与四元数读法无关（可见件节点在该两帧无施加的旋转：首帧 |ENG−BIND|=0、尾帧纯平移滑出）。
#[test]
fn b2_corner_death_visible_part_aabb() {
    #[derive(Clone, Copy)]
    struct Row {
        gi: usize,
        first: [f32; 4],
        tail: [f32; 4],
    }
    let (tl_vis, tr_vis): (Vec<usize>, Vec<usize>) = (
        (0..7).collect(),
        vec![0, 1, 9, 10, 11, 12, 13, 20, 21, 22, 23],
    );
    let tl = [
        Row {
            gi: 0,
            first: [-0.0304, 0.1045, -0.0384, 0.0601],
            tail: [-0.0304, 0.1045, -0.1299, -0.0314],
        },
        Row {
            gi: 1,
            first: [0.0147, 0.0881, 0.0000, 0.0454],
            tail: [0.0147, 0.0881, -0.0915, -0.0461],
        },
        Row {
            gi: 2,
            first: [0.0187, 0.2415, -0.1049, 0.0710],
            tail: [0.0187, 0.2415, -0.1964, -0.0205],
        },
        Row {
            gi: 3,
            first: [0.0000, 0.2372, -0.1036, 0.0898],
            tail: [0.0000, 0.2372, -0.1951, -0.0017],
        },
        Row {
            gi: 4,
            first: [0.0030, 0.0186, 0.0000, 0.6003],
            tail: [-0.0184, -0.0028, 0.0000, 0.6003],
        },
        Row {
            gi: 5,
            first: [-0.0030, 0.0116, 0.0000, 0.6003],
            tail: [-0.0244, -0.0098, 0.0000, 0.6003],
        },
        Row {
            gi: 6,
            first: [0.0020, 0.1192, -0.0040, 0.0855],
            tail: [0.0020, 0.1192, -0.0955, -0.0060],
        },
    ];
    let tr = [
        Row {
            gi: 0,
            first: [0.7782, 0.7932, 0.0000, 0.6000],
            tail: [0.8017, 0.8167, 0.0000, 0.6000],
        },
        Row {
            gi: 1,
            first: [0.7850, 0.8000, 0.0000, 0.6000],
            tail: [0.8085, 0.8236, 0.0000, 0.6000],
        },
        Row {
            gi: 9,
            first: [0.6960, 0.8310, -0.0384, 0.0601],
            tail: [0.6960, 0.8310, -0.1222, -0.0237],
        },
        Row {
            gi: 10,
            first: [0.7123, 0.7857, 0.0000, 0.0454],
            tail: [0.7123, 0.7857, -0.0838, -0.0384],
        },
        Row {
            gi: 11,
            first: [0.5630, 0.7856, -0.1072, 0.0688],
            tail: [0.5630, 0.7856, -0.1909, -0.0150],
        },
        Row {
            gi: 12,
            first: [0.5673, 0.8056, -0.1059, 0.0874],
            tail: [0.5673, 0.8056, -0.1897, 0.0036],
        },
        Row {
            gi: 13,
            first: [0.6816, 0.7986, -0.0080, 0.0817],
            tail: [0.6816, 0.7986, -0.0918, -0.0021],
        },
        Row {
            gi: 20,
            first: [0.5734, 0.9734, 0.6185, 0.7305],
            tail: [0.5734, 0.9734, 0.6185, 0.7305],
        },
        Row {
            gi: 21,
            first: [0.5562, 0.5812, 0.6347, 0.7197],
            tail: [0.5562, 0.5812, 0.6347, 0.7197],
        },
        Row {
            gi: 22,
            first: [0.5562, 0.9562, 0.6097, 0.7447],
            tail: [0.5562, 0.9562, 0.6097, 0.7447],
        },
        Row {
            gi: 23,
            first: [0.5511, 0.6561, 0.7213, 0.7563],
            tail: [0.5511, 0.6561, 0.7213, 0.7563],
        },
    ];
    for (row, name, vis, table) in [
        (TOPLEFT, "TopLeft", &tl_vis, &tl[..]),
        (TOPRIGHT, "TopRight", &tr_vis, &tr[..]),
    ] {
        let Some(m) = extract(row) else {
            continue;
        };
        let r = rig(&without_pivots(m));
        assert_eq!(r.visible_geosets(0), *vis, "{name} 首帧可见件");
        assert_eq!(r.visible_geosets(667), *vis, "{name} 尾帧可见件");
        for (t, pick) in [(0i64, 0usize), (667, 1)] {
            let empty: Vec<u32> = Vec::new();
            let world = r.sk.evaluate_in_sequence(&r.ctx(t, &empty, &empty));
            let pts = r.skinned(&world, false);
            for row in table.iter() {
                let sel: Vec<usize> = (0..pts.len())
                    .filter(|&i| r.gs_of_vertex[i] == row.gi)
                    .collect();
                assert!(!sel.is_empty(), "{name} gs{} 顶点", row.gi);
                let want = if pick == 0 { row.first } else { row.tail };
                let bb = [
                    sel.iter().map(|&i| pts[i][0]).fold(f32::MAX, f32::min),
                    sel.iter().map(|&i| pts[i][0]).fold(f32::MIN, f32::max),
                    sel.iter().map(|&i| pts[i][1]).fold(f32::MAX, f32::min),
                    sel.iter().map(|&i| pts[i][1]).fold(f32::MIN, f32::max),
                ];
                for c in 0..4 {
                    assert!(
                        near(bb[c], want[c], 2e-4),
                        "{name} t={t} gs[{}] AABB[{c}]={:.5} vs 探针 {:.4}",
                        row.gi,
                        bb[c],
                        want[c]
                    );
                }
            }
        }
    }
}

// ═════════════════════════
// 刀③ 枢轴式（契约 6／7）
// ═════════════════════════

/// pivot-trs-emu F 节 5 条（FUN_6f77fb40；起始矩阵 A＝单位旋转＋平移行 (10,20,30)）。
#[test]
fn b3_node_step_vectors_with_pivot_delta() {
    let dp = [70.0f32, 40.0, -30.0];
    let qz = [0.0f32, 0.0, 0.707_106_8, 0.707_106_8];
    let rows: [(
        &str,
        Option<[f32; 3]>,
        Option<[f32; 4]>,
        Option<[f32; 3]>,
        [f32; 3],
        [u32; 12],
    ); 5] = [
        (
            "A·仅位移",
            Some([5.0, -3.0, 2.0]),
            None,
            None,
            [0.0; 3],
            [
                0x3f80_0000,
                0,
                0,
                0,
                0x3f80_0000,
                0,
                0,
                0,
                0x3f80_0000,
                0x4170_0000,
                0x4188_0000,
                0x4200_0000,
            ],
        ),
        (
            "A·仅枢轴差（无位移键）",
            None,
            None,
            None,
            dp,
            [
                0x3f80_0000,
                0,
                0,
                0,
                0x3f80_0000,
                0,
                0,
                0,
                0x3f80_0000,
                0x42a0_0000,
                0x4270_0000,
                0,
            ],
        ),
        (
            "A·绕 z 90°",
            None,
            Some(qz),
            None,
            [0.0; 3],
            [
                0xb400_0000,
                0x3f80_0001,
                0,
                0xbf80_0001,
                0xb400_0000,
                0,
                0,
                0,
                0x3f80_0000,
                0x4120_0000,
                0x41a0_0000,
                0x41f0_0000,
            ],
        ),
        (
            "A·缩放",
            None,
            None,
            Some([2.0, 3.0, 0.5]),
            [0.0; 3],
            [
                0x4000_0000,
                0,
                0,
                0,
                0x4040_0000,
                0,
                0,
                0,
                0x3f00_0000,
                0x4120_0000,
                0x41a0_0000,
                0x41f0_0000,
            ],
        ),
        (
            "A·全量带枢轴差",
            Some([5.0, -3.0, 2.0]),
            Some(qz),
            Some([2.0, 3.0, 0.5]),
            dp,
            [
                0xb480_0000,
                0x4000_0001,
                0,
                0xc040_0002,
                0xb4c0_0000,
                0,
                0,
                0,
                0x3f00_0000,
                0x42aa_0000,
                0x4264_0000,
                0x4000_0000,
            ],
        ),
    ];
    for (label, t, q, s, d, bits) in rows {
        let e: Vec<f32> = f32s(&bits);
        let e: [f32; 12] = e.as_slice().try_into().unwrap();
        check_step(t, q, s, d, &e, label);
    }
}

/// pivot-trs-emu E 节：单节点骨（父枢轴取原点）、t=0、s=1、绕 z 90°——骨矩阵 `T(−P)·S·T(P)` 的平移行
/// (2441.10,−436.10,0)〔P=(1438.6,1002.5,−50.5)〕／(1080.80,−1414.40,0)〔P=(1247.6,−166.8,69.6)〕／(0,0,0)。
#[test]
fn b3_single_bone_palette_rotates_about_pivot() {
    for (pivot, want) in [
        ([1438.6f32, 1002.5, -50.5], [2441.10f32, -436.10, 0.0]),
        ([1247.6, -166.8, 69.6], [1080.80, -1414.40, 0.0]),
        ([0.0; 3], [0.0; 3]),
    ] {
        let mut m = MdlxModel::default();
        m.sequences.push(seq("Stand", (0, 1000), true));
        m.pivots = vec![pivot];
        m.bones.push(BoneNode {
            node: GenObject {
                name: "Bone".into(),
                object_id: 0,
                parent_id: 0xffff_ffff,
                flags: 0,
                translation: Some(trk(1, GSEQ_NONE, vec![key(0, &[0.0; 3], &[], &[])])),
                rotation: Some(trk(
                    1,
                    GSEQ_NONE,
                    vec![key(0, &[0.0, 0.0, 0.707_106_8, 0.707_106_8], &[], &[])],
                )),
                scale: Some(trk(1, GSEQ_NONE, vec![key(0, &[1.0; 3], &[], &[])])),
            },
            tail: [0xffff_ffff; 2],
        });
        let sk = Skeleton::build(&m);
        assert_eq!(sk.pivots(), &[pivot]);
        let empty: Vec<u32> = Vec::new();
        let world = sk.evaluate_in_sequence(&SeqTime {
            seq: 0,
            t_abs: 0,
            global_durs: &empty,
            global_times: &empty,
        });
        let e = bone_palette_entry(&world[0], sk.pivots()[0]);
        for c in 0..3 {
            assert!(
                near(e[9 + c], want[c], 0.02),
                "P={pivot:?}：骨矩阵平移[{c}]={} vs {}",
                e[9 + c],
                want[c]
            );
        }
        // 基向量＝绕 z 90°（列 0=(0,1,0)、列 1=(−1,0,0)、列 2=(0,0,1)）。
        let basis = [e[0], e[1], e[3], e[4], e[6], e[7], e[8]];
        for (a, b) in basis.iter().zip([0.0f32, 1.0, -1.0, 0.0, 0.0, 0.0, 1.0]) {
            assert!(close(*a, b));
        }
    }
}

/// corner-death-pose I 节（引擎真式 ENG-P 对文件原位／对旧整轨；全顶点；全局钟首圈 gtime=t）：
/// - MainMenu3d Stand：对文件原位 86.24／994.24／556.45／500.61（t=0／5555／8333／16666）；
///   对旧整轨 13170.83（位移顶点 759／5465／5465／4747，阈 1e-3）。
/// - `_exp` Stand：对文件原位 41.33／3824.19／3233.85／4041.98（t=0／11111／16666／33332）；
///   对旧整轨 41.33／3031.80／3827.71／3419.99（位移顶点 1733／3629／3629／3629）。
#[test]
fn b3_corpus_engine_pose_with_pivots() {
    #[allow(clippy::type_complexity)]
    let rows: [(
        (&str, &str, usize),
        &str,
        usize,
        Vec<(i64, f32, f32, usize)>,
    ); 2] = [
        (
            MAINMENU,
            "MainMenu3d",
            9_307,
            vec![
                (0, 86.24, 13170.83, 759),
                (5555, 994.24, 13170.83, 5465),
                (8333, 556.45, 13170.83, 5465),
                (16666, 500.61, 13170.83, 4747),
            ],
        ),
        (
            EXP,
            "_exp",
            15_979,
            vec![
                (0, 41.33, 41.33, 1733),
                (11111, 3824.19, 3031.80, 3629),
                (16666, 3233.85, 3827.71, 3629),
                (33332, 4041.98, 3419.99, 3629),
            ],
        ),
    ];
    let all = |_: usize| true;
    for (row, name, verts, cases) in rows {
        let Some(m) = extract(row) else {
            continue;
        };
        let r = rig(&m);
        assert_eq!(r.mesh.vertices.len(), verts, "{name} 全顶点数");
        let file = r.file_positions();
        for (t, want_file, want_legacy, want_n) in cases {
            let (durs, times) = r.first_loop_globals(t);
            let eng = r.skinned(&r.sk.evaluate_in_sequence(&r.ctx(t, &durs, &times)), true);
            let legacy = r.skinned(&r.sk.evaluate(t as f32), false);
            let d_file = r.maxdisp(&eng, &file, &all);
            let d_legacy = r.maxdisp(&eng, &legacy, &all);
            let n = r.ndisp(&eng, &legacy, &all, 1e-3);
            println!("{name} t={t}: max|ENG-P−文件原位|={d_file:.2}  max|ENG-P−旧整轨|={d_legacy:.2}（位移顶点 {n}/{verts}）");
            assert!(
                near(d_file, want_file, 0.05 + 1e-4 * want_file),
                "{name} t={t} 对文件原位 {d_file} vs {want_file}"
            );
            assert!(
                near(d_legacy, want_legacy, 0.05 + 1e-4 * want_legacy),
                "{name} t={t} 对旧整轨 {d_legacy} vs {want_legacy}"
            );
            // 位移顶点数＝探针 float64 读数（阈 1e-3）；产品 float32 在大量级坐标上枢轴差相消后有 1e-3 量级残差，
            // 阈值附近的顶点归属会漂——按 ±5% 对拍。
            let drift = (want_n / 20).max(1);
            assert!(
                n.abs_diff(want_n) <= drift,
                "{name} t={t} 位移顶点 {n} vs 探针 {want_n}（±{drift}）"
            );
        }
    }
}

/// corner-death-pose I 节：角层与 Logo 的枢轴不参与——引擎真式首帧＝文件原位（可见件位移 0.00000）、
/// 尾帧 t=667 对文件原位 0.09151（TopLeft）／0.08379（TopRight）（纯平移滑出正交域）；Logo 两档
/// Birth t=0／250／499 全 0。菜单路径（`evaluate_in_sequence`＋骨调色板）在该四档上须逐数对上。
#[test]
fn b3_corner_and_logo_pivots_do_not_participate() {
    let empty: Vec<u32> = Vec::new();
    for (row, name, tail) in [
        (TOPLEFT, "TopLeft", 0.091_51f32),
        (TOPRIGHT, "TopRight", 0.083_79),
    ] {
        let Some(m) = extract(row) else {
            continue;
        };
        let r = rig(&m);
        for (t, want) in [(0i64, 0.0f32), (667, tail)] {
            let vis = r.visible_geosets(t);
            let eng = r.skinned(&r.sk.evaluate_in_sequence(&r.ctx(t, &empty, &empty)), true);
            let d = r.maxdisp(&eng, &r.file_positions(), &|gi| vis.contains(&gi));
            println!(
                "{name} t={t}: 引擎真式对文件原位（可见件 {}/{}）max={d:.5}",
                vis.len(),
                r.mesh.vertices.len()
            );
            assert!(near(d, want, 1e-4), "{name} t={t}: {d} vs {want}");
        }
    }
    for (row, name) in [(LOGO, "Logo"), (LOGO_EXP, "Logo_exp")] {
        let Some(m) = extract(row) else {
            continue;
        };
        let r = rig(&m);
        assert_eq!(r.mesh.vertices.len(), 4, "{name} 四顶点");
        for t in [0i64, 250, 499] {
            let eng = r.skinned(&r.sk.evaluate_in_sequence(&r.ctx(t, &empty, &empty)), true);
            let d = r.maxdisp(&eng, &r.file_positions(), &|_: usize| true);
            assert!(d < 1e-5, "{name} t={t}: 枢轴不参与，位移 {d}");
        }
    }
}
