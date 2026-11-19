//! 光源节点（LITE）求值带验收（E-0235 增补 aq..au 消费·w38：
//! `render/model_lights.rs`——daa0 臂世界矩阵+KLAV 可见度+c440 量化；
//! 真档 `MainMenu3d.mdx` LITE 5 灯锚〔刀7 语料〕）。
//!
//! 真档锚（e0235.md 刀7）：LITE 5 灯 Omni01/Omni02/Omni03/Omni05boom/
//! Omni05 全 type=0；Omni05boom KLAV lineType=0（None 型）8 帧；四元恒
//! [1,1,1,0]；KLAC/KLBC 语料零样本（MainMenu3d 无色轨）。

mod common;

use std::path::Path;

use common::sha256;
use war3::model::parse;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::anima::Skeleton;
use war3::render::model_lights::{evaluate_light_band, visibility_quantize};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const MDLX_LEN: usize = 2_142_419;
const MDLX_SHA256: &str = "cc2f5bc76ce3d0d456bf193338ed02ffdbebbf6271fbbefe630d7f954e89bf6a";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn menuscene_from_mpq() -> Option<Vec<u8>> {
    let path = Path::new(INSTALL).join("war3.mpq");
    if !path.exists() {
        eprintln!("skip-with-reason: corpus missing: {}", path.display());
        return None;
    }
    let crypt = CryptTable::new();
    let mut arch = match Archive::open(&path) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("skip-with-reason: war3.mpq open failed: {e}");
            return None;
        }
    };
    let data = match arch.read_file(&crypt, b"UI\\Glues\\MainMenu\\MainMenu3d\\MainMenu3d.mdx") {
        Ok(d) => d,
        Err(e) => {
            eprintln!("skip-with-reason: MainMenu3d.mdx extract failed: {e}");
            return None;
        }
    };
    assert_eq!(data.len(), MDLX_LEN, "MainMenu3d.mdx 解出长度");
    assert_eq!(hex(&sha256(&data)), MDLX_SHA256, "MainMenu3d.mdx SHA-256");
    Some(data)
}

/// c440 可见度量化实测锚（e0235.md 事实㉗：0→0/0.25→63/0.5→127/1→255）。
#[test]
fn visibility_quantize_measured_points() {
    assert_eq!(visibility_quantize(0.0), 0);
    assert_eq!(visibility_quantize(0.25), 63);
    assert_eq!(visibility_quantize(0.5), 127);
    assert_eq!(visibility_quantize(1.0), 255);
}

/// 真档 LITE 求值带：5 灯、世界变换=骨架同源、可见度缺省/轨采样。
#[test]
fn mainmenu_light_band_anchor() {
    let Some(data) = menuscene_from_mpq() else {
        return;
    };
    let model = parse(&data).expect("MainMenu3d 解析");
    assert_eq!(model.lights.len(), 5, "LITE 5 灯（刀7 锚）");
    let names: Vec<&str> = model.lights.iter().map(|l| l.node.name.as_str()).collect();
    assert_eq!(
        names,
        vec!["Omni01", "Omni02", "Omni03", "Omni05boom", "Omni05"]
    );
    // Omni05boom KLAV lineType=0 8 帧（刀7 锚）。
    let boom = &model.lights[3];
    let klav = boom.visibility.as_ref().expect("Omni05boom KLAV 在档");
    assert_eq!(klav.line_type, 0);
    assert_eq!(klav.frames.len(), 8);
    // KLAC/KLBC 语料零样本。
    assert!(model
        .lights
        .iter()
        .all(|l| l.color.is_none() && l.color_b.is_none()));

    let skeleton = Skeleton::build(&model);
    let world = skeleton.evaluate(0.0);
    let band = evaluate_light_band(&model, &skeleton, &world, 0.0);
    assert_eq!(band.len(), 5);
    // 带位：LITE 节点在骨架带内（index_of 命中）。
    for e in &band {
        assert!(skeleton.index_of(&e.name).is_some(), "{} 带位", e.name);
    }
    // daa0：世界变换=骨架求值同源（取 Omni05boom 对拍）。
    let idx = skeleton.index_of("Omni05boom").unwrap();
    assert_eq!(band[3].world, world[idx]);
    // 灯位带条目=3×4 恒等形拷贝（xform_to_palette_entry 同源）。
    assert_eq!(
        band[3].palette,
        war3::render::anima::xform_to_palette_entry(&world[idx])
    );
    // 可见度：无 KLAV 灯缺省 1.0（FUN_6f77a940）+门真+量化 255。
    for e in &band[..3] {
        assert_eq!(e.visibility, 1.0);
        assert!(e.visible_gate);
        assert_eq!(e.visibility_byte, 255);
    }
    // Omni05boom KLAV lineType=0（None 型=恒首帧值承载）采样非负。
    assert!(band[3].visibility >= 0.0);
    // 值轨采样：MainMenu3d 六 f32 模式原样透传+轨采样仅 KLAV 域在档。
    assert!(band[3].intensity.is_none());
    assert!(band[3].atten_start.is_none());
    // 双跑确定性。
    let band2 = evaluate_light_band(&model, &skeleton, &world, 0.0);
    assert_eq!(band, band2);
}

/// 时间推进锚：KLAV 轨随 t 采样（Omni05boom 8 帧——帧时域取值变化）。
#[test]
fn klav_track_sampling_over_time() {
    let Some(data) = menuscene_from_mpq() else {
        return;
    };
    let model = parse(&data).expect("MainMenu3d 解析");
    let skeleton = Skeleton::build(&model);
    let boom = &model.lights[3];
    let klav = boom.visibility.as_ref().unwrap();
    // lineType=0：采样=帧A 保持（anima::eval_pair 0/默认=A 拷贝）。
    let t0 = skeleton.evaluate(0.0);
    let t1 = skeleton.evaluate(30_000.0);
    let b0 = evaluate_light_band(&model, &skeleton, &t0, 0.0);
    let b1 = evaluate_light_band(&model, &skeleton, &t1, 30_000.0);
    let _ = klav;
    assert_eq!(b0[3].visibility, b1[3].visibility, "lt0=恒值");
}
