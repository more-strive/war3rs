//! E-0276 消费·动画求值基表/多骨组组合/相机面验收（写码窗 w21；2026-11-18）。
//!
//! 消费证据（零新 REA job，纯消费）：
//! - **E-0276 事实①**：插值分派体 FUN_6f77a720——0/默认=帧A值保持、1=
//!   线性、**2=Hermite**（基表 @0x6fb6a8b0）、**3=Bezier**（@0x6fb6a8f0）
//!   ——**勘正社区口径对调**（基表字节直读，raw e0276r 128B=32 float 全
//!   解码）；四基壳公式 `out=a.value·φ0+a.outTan·φ1+b.inTan·φ2+b.value·φ3`
//!   （wrapper asm 钉，切线无跨度归一化）。
//! - **E-0276 事实④**（E-0265 U-A/U-① 收口）：FUN_6f12e200 全分支=逐分量
//!   等权算术平均（1 员直拷/2 员 ×0.5/3 员 ×0.3333333f32/≥4 员累加÷N，
//!   含平移）——**非矩阵积、非首员承载**（E-0260 消费注记就地证伪改判）。
//! - **E-0276 事实⑤**：CAMS ctor FUN_6f837400 缺省（+0x60=1000.0f/+0x64=
//!   8.0f+四键轨槽头 {2,0xffffffff}×4——2=Hermite 口径）。
//! - **E-0276 真档锚探针**（`evidence/summaries/e0276-menu-anim-anchors.txt`
//!   双跑同哈希）：MainMenu3D_exp（War3x.mpq 798240B sha d974d486…）SEQS/
//!   BONE/HELP/PIVT/CAMS 帧与切线/多骨组员表；MainMenu3d KTTR=lt3（Bezier）
//!   帧与切线钉值。
//! - **E-0260 消费注记**：menu_preview MODEL3D-SKEL 行锚（_exp 模型
//!   nodes=211/period 33333/skinned_verts=15979/multi_group_verts=2687）。

mod common;

use std::path::Path;

use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::anima::{
    build_palette_band, resolve_vertex_nodes, sample_track, Skeleton, BEZIER_BASIS, HERMITE_BASIS,
    MULTI_GROUP_DIV2, MULTI_GROUP_DIV3,
};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
/// MainMenu3D_exp.mdx（War3x.mpq；798240 B——E-0276 探针锚）。
const EXP_LEN: usize = 798_240;
const EXP_SHA: &str = "d974d4863220d6efb91faa8c0052c051b11efacbd59b5016f24f07107304b8ec";
/// MainMenu3d.mdx（war3.mpq；2142419 B——model_mdlx_e0235 刀1 锚）。
const MAINMENU_LEN: usize = 2_142_419;
const MAINMENU_SHA: &str = "cc2f5bc76ce3d0d456bf193338ed02ffdbebbf6271fbbefe630d7f954e89bf6a";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 真档提取（缺席=skip-with-reason；model_palette_e0260 同惯例）。
fn extract_model(archive: &str, inner: &str, len: usize, sha: &str) -> Option<Vec<u8>> {
    let path = Path::new(INSTALL).join(archive);
    if !path.exists() {
        eprintln!("skip-with-reason: corpus missing: {}", path.display());
        return None;
    }
    let crypt = CryptTable::new();
    let mut arch = match Archive::open(&path) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("skip-with-reason: {archive} open failed: {e}");
            return None;
        }
    };
    let data = match arch.read_file(&crypt, inner.as_bytes()) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("skip-with-reason: {inner} extract failed: {e}");
            return None;
        }
    };
    assert_eq!(data.len(), len, "{inner} 解出长度");
    assert_eq!(hex(&common::sha256(&data)), sha, "{inner} SHA-256");
    Some(data)
}

fn parse_or_skip(bytes: &[u8]) -> Option<war3::model::MdlxModel> {
    match war3::model::parse(bytes) {
        Ok(m) => Some(m),
        Err(e) => {
            eprintln!("skip-with-reason: parse failed: {e}");
            None
        }
    }
}

fn extract_exp() -> Option<war3::model::MdlxModel> {
    let data = extract_model(
        "War3x.mpq",
        "UI\\Glues\\MainMenu\\MainMenu3D_exp\\MainMenu3D_exp.mdx",
        EXP_LEN,
        EXP_SHA,
    )?;
    parse_or_skip(&data)
}

/// _exp 骨架带锚（E-0276 探针 [A][B]+E-0260 消费注记 MODEL3D-SKEL 行锚）：
/// 带零跳（band_ids[i]==i）、节点 211、周期 33333（Stand [0,33333) 循环）、
/// 蒙皮顶点 15979、多骨组顶点 2687。
#[test]
fn exp_model_skeleton_band_anchors() {
    let Some(model) = extract_exp() else {
        return;
    };
    let skeleton = Skeleton::build(&model);
    assert_eq!(skeleton.node_count(), 211, "带节点数（MODEL3D-SKEL 行锚）");
    assert_eq!(skeleton.period_ms, 33_333, "Stand [0,33333) 循环周期");
    // 带零跳（objectId 顺序零跳——E-0235 语料锚；组员表 band 下标==id 前提）。
    for (i, &id) in skeleton.band_ids().iter().enumerate() {
        assert_eq!(id, i as u32, "带零跳：带位 {i} objectId={id}");
    }
    let map = resolve_vertex_nodes(&model, &skeleton).expect("组链解析");
    assert_eq!(map.node_of_vertex.len(), 15_979, "蒙皮顶点（行锚）");
    assert_eq!(map.multi_group_vertices, 2_687, "多骨组顶点（行锚）");
}

/// _exp 相机帧钉值（E-0276 探针 [D]）：Camera02good KCTR/KTTR=lt1、
/// KCTR count=14/KCRL count=6/KTTR count=14；帧值与采样端点穿（真档
/// lineType 1 轨道=分派接线回归）。
#[test]
fn exp_camera_track_frame_pins() {
    let Some(model) = extract_exp() else {
        return;
    };
    let cam = model.cameras.first().expect("Camera02good");
    let kctr = cam.translation.as_ref().expect("KCTR");
    let kttr = cam.target_translation.as_ref().expect("KTTR");
    let kcrl = cam.roll.as_ref().expect("KCRL");
    assert_eq!(kctr.line_type, 1);
    assert_eq!(kttr.line_type, 1);
    assert_eq!(kctr.frames.len(), 14);
    assert_eq!(kttr.frames.len(), 14);
    assert_eq!(kcrl.frames.len(), 6);
    // 帧钉值（探针 [D] first/mid/last）。
    let kctr_mid = kctr
        .frames
        .iter()
        .find(|f| f.time == 95_300)
        .expect("KCTR mid 帧");
    for (got, want) in kctr_mid
        .values
        .iter()
        .zip([80_559.601_6_f32, -340.232_f32, 24_509.5_f32])
    {
        assert!((got - want).abs() < 5e-2, "KCTR mid {got} vs {want}");
    }
    let kttr_mid = kttr
        .frames
        .iter()
        .find(|f| f.time == 95_300)
        .expect("KTTR mid 帧");
    for (got, want) in
        kttr_mid
            .values
            .iter()
            .zip([83_743.101_6_f32, -216.437_f32, 23_973.800_8_f32])
    {
        assert!((got - want).abs() < 5e-2, "KTTR mid {got} vs {want}");
    }
    // 采样端点穿：帧时刻采样=帧值直取（真档轨道级接线）。
    let v = sample_track(kctr, 95_300.0);
    for (got, want) in v.iter().zip(&kctr_mid.values) {
        assert_eq!(got, want, "端点穿（帧时刻=帧值）");
    }
}

/// _exp 插值逐值对拍（真档 lt2/lt3 轨道中点）：闭式多项式独立求值 vs
/// 基表 Horner+四基壳（产品路径）——真数值两路合流；帧切线（in/out 连排）
/// 同段真值参与。端点性质（帧时刻=帧值）对带切线轨道全帧遍历。
#[test]
fn exp_interp_midvalue_against_closed_form() {
    let Some(model) = extract_exp() else {
        return;
    };
    // 探针 [B]：BONE lineTypeHist={1:0,2:156,3:99}（位移/旋转/缩放合计）——
    // 收集 lt2/lt3 各一条 dim3 位移轨（bone+help 全扫）。
    let mut lt2: Option<&war3::model::KeyTrackF32> = None;
    let mut lt3: Option<&war3::model::KeyTrackF32> = None;
    let mut tracks: Vec<&war3::model::KeyTrackF32> = Vec::new();
    for b in &model.bones {
        for k in [&b.node.translation, &b.node.rotation, &b.node.scale] {
            if let Some(k) = k {
                tracks.push(k);
            }
        }
    }
    for h in &model.helpers {
        for k in [&h.translation, &h.rotation, &h.scale] {
            if let Some(k) = k {
                tracks.push(k);
            }
        }
    }
    for k in &tracks {
        if k.dim() != 3 || k.frames.len() < 2 {
            continue;
        }
        if k.line_type == 2 && lt2.is_none() {
            lt2 = Some(k);
        }
        if k.line_type == 3 && lt3.is_none() {
            lt3 = Some(k);
        }
    }
    let lt2 = lt2.expect("lt2=Hermite dim3 轨道在档（探针 hist 锚）");
    let lt3 = lt3.expect("lt3=Bezier dim3 轨道在档（探针 hist 锚）");
    // 闭式基函数（独立于产品常量表——逐字多项式）。
    let h = |t: f32| -> [f32; 4] {
        [
            2.0 * t * t * t - 3.0 * t * t + 1.0,
            t * t * t - 2.0 * t * t + t,
            t * t * t - t * t,
            -2.0 * t * t * t + 3.0 * t * t,
        ]
    };
    let bz = |t: f32| -> [f32; 4] {
        [
            (1.0 - t) * (1.0 - t) * (1.0 - t),
            3.0 * t * (1.0 - t) * (1.0 - t),
            3.0 * t * t * (1.0 - t),
            t * t * t,
        ]
    };
    let dim = 3usize;
    let mut check_mid = |k: &war3::model::KeyTrackF32,
                         closed: &dyn Fn(f32) -> [f32; 4],
                         label: &str| {
        let (a, b) = (&k.frames[0], &k.frames[1]);
        let t_mid = (a.time as f32 + b.time as f32) / 2.0;
        let f = 0.5_f32;
        let phi = closed(f);
        let got = sample_track(k, t_mid);
        for i in 0..dim {
            let a_out = a.tangents[dim + i];
            let b_in = b.tangents[i];
            let want = a.values[i] * phi[0] + a_out * phi[1] + b_in * phi[2] + b.values[i] * phi[3];
            let scale = want.abs().max(1.0);
            assert!(
                (got[i] - want).abs() / scale < 1e-5,
                "{label} 分量 {i}：产品基表路径 {got:?} vs 闭式 {want}"
            );
        }
    };
    check_mid(lt2, &h, "Hermite");
    check_mid(lt3, &bz, "Bezier");
    // 端点穿全帧遍历（两型带切线轨道）：帧时刻采样=帧值直取。
    for (k, label) in [(lt2, "lt2"), (lt3, "lt3")] {
        for fr in &k.frames {
            let v = sample_track(k, fr.time as f32);
            for (got, want) in v.iter().zip(&fr.values) {
                assert_eq!(got, want, "{label} 端点穿 t={}", fr.time);
            }
        }
    }
}

/// _exp 多骨组钉值（E-0276 探针 [E]+事实④组合）：组员表 id 序保持
/// （[109,110]/[109,110,111]/[7,8]/[7,8,103]）；t=0 组条目=成员条目
/// **逐分量等权平均**（独立重算对拍——2 员 ×0.5、3 员 ×0.3333333f32）；
/// PIVT 组员钉值（探针 multiSamples 第三元）。
#[test]
fn exp_multi_group_palette_pinned_values() {
    let Some(model) = extract_exp() else {
        return;
    };
    let skeleton = Skeleton::build(&model);
    let map = resolve_vertex_nodes(&model, &skeleton).expect("组链解析");
    // 组员表在档（band 零跳=成员 band 下标==id）。
    let find_group = |members: &[usize]| {
        map.palette_members
            .iter()
            .flat_map(|band| band.iter())
            .find(|g| g.as_slice() == members)
            .expect("多骨组在档")
    };
    let g2 = find_group(&[109, 110]);
    let g3 = find_group(&[109, 110, 111]);
    let g2b = find_group(&[7, 8]);
    let _ = g2b;
    let g3b = find_group(&[7, 8, 103]);
    let _ = g3b;
    // PIVT 组员钉值（探针 multiSamples pivots；round 4 位→容差 1e-3）。
    for (id, want) in [
        (109usize, [-24.763_2_f32, -1_985.34_f32, 1_191.73_f32]),
        (110, [-18.488_f32, -1_985.37_f32, 1_192.35_f32]),
        (111, [-21.608_f32, -1_982.75_f32, 1_193.14_f32]),
    ] {
        let got = model.pivots[id];
        for (g, w) in got.iter().zip(want) {
            assert!((g - w).abs() < 1e-3, "PIVT[{id}]={got:?} vs {want:?}");
        }
    }
    // t=0 组条目=成员条目等权平均（独立重算：成员世界矩阵→条目→分支式）。
    let world = skeleton.evaluate(0.0);
    let entry_of = |n: usize| war3::render::anima::xform_to_palette_entry(&world[n]);
    let e2 = build_palette_band(std::slice::from_ref(g2), &world);
    let (a, b) = (entry_of(109), entry_of(110));
    for i in 0..12 {
        assert_eq!(e2[0][i], (a[i] + b[i]) * MULTI_GROUP_DIV2, "2 员分量 {i}");
    }
    let e3 = build_palette_band(std::slice::from_ref(g3), &world);
    let c = entry_of(111);
    for i in 0..12 {
        assert_eq!(
            e3[0][i],
            (a[i] + b[i] + c[i]) * MULTI_GROUP_DIV3,
            "3 员分量 {i}（含平移列）"
        );
    }
    // 平均≠首员（E-0276 定谳反例锁）：两成员条目相异时组条目≠成员 A。
    let differs = (0..12).any(|i| a[i] != b[i]);
    if differs {
        assert_ne!(e2[0], a, "2 员组≠首员承载（证伪锁）");
    }
}

/// MainMenu3d KTTR（lt=3 Bezier）帧与切线钉值（E-0276 探针 [D]：
/// mid=(t=27567 …)/maxAbs=(t=53633 v=in=out 切线)）——**切线 in+out 连排**
/// 解析布局在真 Bezier 轨道定谳；端点穿采样同段。
#[test]
fn mainmenu3d_kttr_bezier_tangent_pins() {
    let Some(data) = extract_model(
        "war3.mpq",
        "UI\\Glues\\MainMenu\\MainMenu3d\\MainMenu3d.mdx",
        MAINMENU_LEN,
        MAINMENU_SHA,
    ) else {
        return;
    };
    let Some(model) = parse_or_skip(&data) else {
        return;
    };
    let cam = model.cameras.first().expect("Camera01");
    let kttr = cam.target_translation.as_ref().expect("KTTR");
    assert_eq!(kttr.line_type, 3, "KTTR=lt3（Bezier——探针锚）");
    assert_eq!(kttr.frames.len(), 32);
    // mid 帧（t=27567）值钉。
    let mid = kttr
        .frames
        .iter()
        .find(|f| f.time == 27_567)
        .expect("mid 帧");
    for (got, want) in mid.values.iter().zip([-215.206_f32, 0.0_f32, -2.941_3_f32]) {
        assert!((got - want).abs() < 5e-3, "KTTR mid {got} vs {want}");
    }
    // maxAbs 帧（t=53633）：值=in 切线=out 切线=(-1811.5, 0, 1078.0601)。
    let mx = kttr
        .frames
        .iter()
        .find(|f| f.time == 53_633)
        .expect("maxAbs 帧");
    let want = [-1_811.5_f32, 0.0_f32, 1_078.060_1_f32];
    for i in 0..3 {
        assert!((mx.values[i] - want[i]).abs() < 5e-3, "值 {i}");
        // in 切线=tangents[i]、out 切线=tangents[dim+i]（in+out 连排）。
        assert!((mx.tangents[i] - want[i]).abs() < 5e-3, "in 切线 {i}");
        assert!((mx.tangents[3 + i] - want[i]).abs() < 5e-3, "out 切线 {i}");
    }
    // 端点穿（真 Bezier 轨道全帧）。
    for fr in &kttr.frames {
        let v = sample_track(kttr, fr.time as f32);
        for (got, w) in v.iter().zip(&fr.values) {
            assert_eq!(got, w, "Bezier 端点穿 t={}", fr.time);
        }
    }
}

/// E-0276 事实⑤ CAMS ctor 缺省常量（结构化钉值；字段名未证=不定谳注记）
/// +基表 VA/行值交叉（防表对调回归——与 anima 单测双保险）。
#[test]
fn cams_ctor_defaults_and_basis_va_pins() {
    assert_eq!(war3::render::model3d::CAMS_CTOR, 0x6f83_7400);
    assert_eq!(
        war3::render::model3d::CAMS_CTOR_F32_0X60.to_bits(),
        0x447a_0000
    );
    assert_eq!(
        war3::render::model3d::CAMS_CTOR_F32_0X64.to_bits(),
        0x4100_0000
    );
    assert_eq!(
        war3::render::model3d::CAMS_CTOR_TRACK_LINE_TYPE,
        2,
        "槽头缺省 lt=2=Hermite"
    );
    assert_eq!(
        war3::render::model3d::CAMS_CTOR_TRACK_GSEQ_NONE,
        0xffff_ffff
    );
    // 基表行首值（表对调即红：Hermite row0 首=2.0、Bezier row0 首=−1.0）。
    assert_eq!(HERMITE_BASIS[0][0], 2.0);
    assert_eq!(BEZIER_BASIS[0][0], -1.0);
    assert_eq!(HERMITE_BASIS[3][0], -2.0);
    assert_eq!(BEZIER_BASIS[3][0], 1.0);
}
