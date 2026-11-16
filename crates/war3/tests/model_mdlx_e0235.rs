//! MDL/MDLX 模型解析验收（E-0235 消费刀·刀1：容器+六节全链——真档
//! `MainMenu3d.mdx` 锚+合成错误面；`crates/war3/src/model.rs` 模块档头
//! 证据声明为契约）。
//!
//! 语料锚（真档 `UI\Glues\MainMenu\MainMenu3d\MainMenu3d.mdx`，2142419B，
//! sha256 `cc2f5bc7…89bf6a`，python 外部真值对拍）：16 分节声明序/VERS=800/
//! MODL 头（名/包围盒/尾 150）/SEQS 4（Stand×2+Stand Alternate+Morph
//! Alternate，nonLooping=1 仅 Morph）/GLBS 37/TEXS 33（首三路径+旗 3）/
//! PIVT 417。

use std::path::Path;

mod common;

use common::sha256;
use war3::model::{parse, MdlxError, SectionTag};
use war3::mpq::{crypt::CryptTable, Archive};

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

/// 真档提取（缺席=skip-with-reason）。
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

/// 第二语料：HeroArchMage.mdx（ATCH 面；war3.mpq）。
fn archmage_from_mpq() -> Option<Vec<u8>> {
    let path = Path::new(INSTALL).join("war3.mpq");
    if !path.exists() {
        return None;
    }
    let crypt = CryptTable::new();
    let mut arch = Archive::open(&path).ok()?;
    let data = arch
        .read_file(&crypt, b"Units\\Human\\HeroArchMage\\HeroArchMage.mdx")
        .ok()?;
    assert_eq!(data.len(), 182_613, "HeroArchMage.mdx 解出长度");
    assert_eq!(
        hex(&sha256(&data)),
        "693d6a438cbe7620227e4bf1fb4b772cb956038d72efadeb025593f2b530baea"
    );
    Some(data)
}

/// 第三语料：ReviveDemon.mdx（PREM 面；war3.mpq）。
fn revive_from_mpq() -> Option<Vec<u8>> {
    let path = Path::new(INSTALL).join("war3.mpq");
    if !path.exists() {
        return None;
    }
    let crypt = CryptTable::new();
    let mut arch = Archive::open(&path).ok()?;
    let data = arch
        .read_file(
            &crypt,
            b"Abilities\\Spells\\Demon\\ReviveDemon\\ReviveDemon.mdx",
        )
        .ok()?;
    assert_eq!(data.len(), 29_924, "ReviveDemon.mdx 解出长度");
    assert_eq!(
        hex(&sha256(&data)),
        "9026ef8862fd65a7f1fdc04a0c4c83020f7e181499b7b146e441579b3baa5550"
    );
    Some(data)
}

/// 第四语料：InvisibilityTarget.mdx（RIBB 面；war3.mpq）。
fn invis_from_mpq() -> Option<Vec<u8>> {
    let path = Path::new(INSTALL).join("war3.mpq");
    if !path.exists() {
        return None;
    }
    let crypt = CryptTable::new();
    let mut arch = Archive::open(&path).ok()?;
    let data = arch
        .read_file(
            &crypt,
            b"Abilities\\Spells\\Human\\Invisibility\\InvisibilityTarget.mdx",
        )
        .ok()?;
    assert_eq!(data.len(), 20_087, "InvisibilityTarget.mdx 解出长度");
    assert_eq!(
        hex(&sha256(&data)),
        "b85baadbc3c6dabda6bbde96b4a7ae0036fc115472b4f0236bbf45ea9b774b23"
    );
    Some(data)
}

/// 真档全链锚（分节表+六节字段）。
#[test]
fn menuscene_full_parse_anchors() {
    let data = match menuscene_from_mpq() {
        Some(d) => d,
        None => return,
    };
    let model = parse(&data).expect("MainMenu3d.mdx 解析");
    // 分节声明序（16 节；容器级节含区间）。
    let order: Vec<SectionTag> = model.sections.iter().map(|s| s.tag).collect();
    assert_eq!(
        order,
        vec![
            SectionTag::Vers,
            SectionTag::Modl,
            SectionTag::Seqs,
            SectionTag::Glbs,
            SectionTag::Mtls,
            SectionTag::Texs,
            SectionTag::Txan,
            SectionTag::Geos,
            SectionTag::Geoa,
            SectionTag::Bone,
            SectionTag::Lite,
            SectionTag::Help,
            SectionTag::Pivt,
            SectionTag::Pre2,
            SectionTag::Cams,
            SectionTag::Evts,
        ],
        "16 分节声明序（真档锚）"
    );
    // 区间对账：区间连续且覆盖全档（8B 头+载荷步进）。
    assert_eq!(model.sections[0].start, 12, "首节载荷起点");
    assert_eq!(
        model.sections.last().unwrap().end,
        MDLX_LEN,
        "末节尾==全档长（走查对账）"
    );
    // VERS。
    assert_eq!(model.version, Some(800), "VERS=800（真档锚）");
    // MODL 头。
    let h = model.header.as_ref().expect("MODL 头");
    assert_eq!(h.name, "MainMenu3d");
    assert_eq!(h.path, "");
    assert_eq!(h.scalar, 0.0);
    assert_eq!(
        h.bounds_min,
        [-51864.19921875, -29875.80078125, -4882.6201171875],
        "包围盒低角（真档锚）"
    );
    assert_eq!(
        h.bounds_max,
        [34801.5, 31632.30078125, 7945.35986328125],
        "包围盒高角（真档锚）"
    );
    assert_eq!(h.trailing, 150);
    // SEQS 4。
    let names: Vec<&str> = model.sequences.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(
        names,
        vec!["Stand", "Stand", "Stand Alternate", "Morph Alternate"],
        "四序列名（真档锚）"
    );
    assert_eq!(model.sequences[0].interval, (0, 16667));
    assert_eq!(model.sequences[1].interval, (19833, 36500));
    assert_eq!(model.sequences[2].interval, (36933, 53600));
    assert_eq!(model.sequences[3].interval, (67700, 69767));
    assert_eq!(model.sequences[0].non_looping, 0);
    assert_eq!(model.sequences[3].non_looping, 1, "Morph Alternate 非循环");
    assert_eq!(model.sequences[0].extent, 53134.8984375);
    // GLBS 37。
    assert_eq!(model.global_sequences.len(), 37, "GLBS 37（真档锚）");
    assert_eq!(
        &model.global_sequences[..6],
        &[144967, 46333, 31700, 10400, 6200, 0]
    );
    // TEXS 33。
    assert_eq!(model.textures.len(), 33, "TEXS 33（真档锚）");
    assert_eq!(model.textures[0].replaceable, 0);
    assert_eq!(
        model.textures[0].path,
        "ui\\Glues\\MainMenu\\MainMenu3d\\Wetrock1.blp"
    );
    assert_eq!(
        model.textures[1].path,
        "ui\\Glues\\MainMenu\\MainMenu3d\\Dirt1.blp"
    );
    assert_eq!(model.textures[2].path, "Textures\\Dirt2c.blp");
    assert_eq!(model.textures[0].flags, 3, "贴图旗=3（平铺族；真档锚）");
    // PIVT 417。
    assert_eq!(model.pivots.len(), 417, "PIVT 417（真档锚）");
    // 刀2 面（GEOS/MTLS/CAMS 全链；真档锚）。
    assert_eq!(model.geosets.len(), 33, "GEOS 33 集");
    let tot_v: usize = model.geosets.iter().map(|g| g.positions.len()).sum();
    let tot_i: usize = model.geosets.iter().map(|g| g.indices.len()).sum();
    assert_eq!(tot_v, 9307, "顶点总数（真档锚）");
    assert_eq!(tot_i, 27324, "条带索引总数（真档锚）");
    let g0 = &model.geosets[0];
    assert_eq!(g0.positions.len(), 378);
    assert_eq!(g0.indices.len(), 2040);
    assert_eq!(g0.matrix_indices.len(), 378, "GNDX=每顶点骨索引（真档锚）");
    assert_eq!(g0.uv_sets.len(), 1);
    assert_eq!(g0.uv_sets[0].len(), 378);
    assert_eq!(g0.primitive_types, vec![4], "PTYP=4=条带（E-0234 表同域）");
    // 刀3 配对锚（三源定谳：消费体 FUN_6f749c10+双档越界零反例）。
    for (i, g) in model.geosets.iter().enumerate() {
        assert!(
            (g.material_index() as usize) < model.materials.len(),
            "geoset#{i} 材质索引 {} 越界（配对回归）",
            g.material_index()
        );
    }
    assert_eq!(g0.material_index(), 1, "g0 材质 1（真档尾值锚；Dirt1 链）");
    assert_eq!(model.materials.len(), 31, "MTLS 31 材质（48B/件精确）");
    assert!(model.materials.iter().all(|m| m.layers.len() == 1));
    assert_eq!(model.materials[0].layers[0].texture_id, 0);
    assert_eq!(model.materials[0].layers[0].alpha_f32, 1.0);
    assert_eq!(model.materials[0].layers[0].uv_slot, 0xffff_ffff);
    assert_eq!(model.cameras.len(), 1);
    let cam = &model.cameras[0];
    assert_eq!(cam.name, "Camera01");
    assert_eq!(cam.fov, 0.5403019785881042);
    assert_eq!(cam.unknown_f32, 35000.0);
    assert_eq!(
        cam.position,
        [3119.43994140625, 139.8249969482422, 157.781005859375]
    );
    assert_eq!(
        cam.target,
        [1241.800048828125, 104.37100219726562, 140.00599670410156]
    );
    assert_eq!(
        model.pivots[0],
        [-618.7739868164062, 395.0350036621094, -35.410499572753906]
    );
}

/// 刀4 节点域锚（BONE/HELP+键轨真档；python 外部真值对拍——gen 核
/// FUN_6f81d7b0/键轨读体族 FUN_6f81bb20·bc30·bd40/BONE FUN_6f82f6e0/
/// HELP FUN_6f832300 转录面）。
#[test]
fn menuscene_node_domain_anchors() {
    let data = match menuscene_from_mpq() {
        Some(d) => d,
        None => return,
    };
    let model = parse(&data).expect("MainMenu3d.mdx 解析");
    // BONE 374（真档锚）。
    assert_eq!(model.bones.len(), 374, "BONE 374 节点");
    let b0 = &model.bones[0];
    assert_eq!(b0.node.name, "Plane546", "首骨名");
    assert_eq!(b0.node.object_id, 0);
    assert_eq!(b0.node.parent_id, 0xffff_ffff, "首骨=根（0xffffffff）");
    assert_eq!(b0.node.flags, 0x100, "首骨 flags（真档值）");
    assert!(
        b0.node.translation.is_none() && b0.node.rotation.is_none() && b0.node.scale.is_none(),
        "首骨纯头节点（total=0x60 无子块）"
    );
    assert_eq!(b0.tail, [0xffff_ffff; 2], "首骨尾双 u32（真档值）");
    let animated = model
        .bones
        .iter()
        .filter(|b| {
            b.node.translation.is_some() || b.node.rotation.is_some() || b.node.scale.is_some()
        })
        .count();
    assert_eq!(animated, 371, "371/374 骨带键轨（真档锚）");
    // HELP 11；objectId 全局带（374 骨+5 LITE 后=379 起，文件域真值）。
    assert_eq!(model.helpers.len(), 11, "HELP 11 节点");
    assert_eq!(model.helpers[0].name, "Dummy01");
    assert_eq!(model.helpers[0].object_id, 379, "HELP 首 id=379（真档锚）");
    assert_eq!(model.helpers[0].flags, 0);
    // Box045d KGTR：count=4 lineType=1（线性）gseq=none；首帧 36933=
    // 「Stand Alternate」区间首界（SEQS 对合）。
    let box045d = model
        .bones
        .iter()
        .find(|b| b.node.name == "Box045d")
        .expect("Box045d 在档");
    let tr = box045d.node.translation.as_ref().expect("Box045d KGTR");
    assert_eq!(tr.line_type, 1);
    assert_eq!(tr.global_seq_id, 0xffff_ffff);
    assert_eq!(tr.frames.len(), 4);
    assert_eq!(tr.dim(), 3, "KGTR dim3");
    assert_eq!(tr.frames[0].time, 36933, "首帧=Stand Alternate 首界");
    assert_eq!(
        tr.frames[0].values,
        vec![0.0, 0.0, -363.5159912109375],
        "首帧位移（真档锚）"
    );
    assert!(tr.frames[0].tangents.is_empty(), "lineType=1 无切线");
    assert_eq!(tr.frames.last().unwrap().time, 69767, "尾帧=Morph 尾界");
    // grass KGRT：count=30 lineType=2（Hermite 带切线）首帧四元数恒等。
    let grass = model
        .bones
        .iter()
        .find(|b| b.node.name == "grass")
        .expect("grass 在档");
    let rt = grass.node.rotation.as_ref().expect("grass KGRT");
    assert_eq!(rt.line_type, 2);
    assert_eq!(rt.frames.len(), 30);
    assert_eq!(rt.dim(), 4, "KGRT dim4");
    assert_eq!(rt.frames[0].time, 0);
    assert_eq!(rt.frames[0].values, vec![0.0, 0.0, 0.0, 1.0], "恒等四元数");
    assert_eq!(rt.frames[0].tangents.len(), 8, "dim4×2 切线对在档");
    // Dummy01（HELP）KGTR lineType=3（Bezier）。
    let dtr = model.helpers[0].translation.as_ref().expect("Dummy01 KGTR");
    assert_eq!(dtr.line_type, 3);
    assert_eq!(dtr.frames.len(), 25);
    assert_eq!(dtr.frames[0].time, 0);
    // KGSC 存在性（Mesh05 族）+PIVT 覆盖不变式（节点数不越骨架点数）。
    assert!(
        model.bones.iter().any(|b| b.node.scale.is_some()),
        "KGSC 在档"
    );
    assert!(
        model.bones.len() + model.helpers.len() <= model.pivots.len(),
        "BONE+HELP ≤ PIVT（417）"
    );
}

/// 刀5 相机键轨锚（FUN_6f837b10 全链：定长头 0x78+KCTR/KTTR dim3+
/// KCRL/KCVS dim1 子块族〔KCVS=asm 0x5356434b 字节序〕；真档 Camera01 三轨）。
#[test]
fn menuscene_camera_track_anchors() {
    let data = match menuscene_from_mpq() {
        Some(d) => d,
        None => return,
    };
    let model = parse(&data).expect("MainMenu3d.mdx 解析");
    assert_eq!(model.cameras.len(), 1);
    let cam = &model.cameras[0];
    assert_eq!(cam.name, "Camera01");
    // 三 f32 序（+0x5c/+0x60/+0x64 真档 0.5403/35000/500）。
    assert_eq!(cam.fov, 0.5403019785881042);
    assert_eq!(cam.unknown_f32, 35000.0);
    assert_eq!(cam.far_z_hint, 500.0);
    // KCTR：13 帧线性、f0=(0,[0,0,0])、尾帧 69767=Morph 尾界。
    let kctr = cam.translation.as_ref().expect("KCTR 在档");
    assert_eq!(kctr.line_type, 1);
    assert_eq!(kctr.global_seq_id, 0xffff_ffff);
    assert_eq!(kctr.frames.len(), 13);
    assert_eq!(kctr.dim(), 3);
    assert_eq!(kctr.frames[0].time, 0);
    assert_eq!(kctr.frames[0].values, vec![0.0, 0.0, 0.0]);
    assert_eq!(kctr.frames.last().unwrap().time, 69767);
    // KTTR：32 帧 Bezier（lineType=3）、尾帧 85567（越 SEQS 尾界=真档值）。
    let kttr = cam.target_translation.as_ref().expect("KTTR 在档");
    assert_eq!(kttr.line_type, 3);
    assert_eq!(kttr.frames.len(), 32);
    assert_eq!(kttr.frames[0].tangents.len(), 6, "dim3×2 切线对");
    assert_eq!(kttr.frames.last().unwrap().time, 85567);
    // KCRL：11 帧线性 dim1、f0=0。
    let kcrl = cam.roll.as_ref().expect("KCRL 在档");
    assert_eq!(kcrl.line_type, 1);
    assert_eq!(kcrl.frames.len(), 11);
    assert_eq!(kcrl.dim(), 1);
    assert_eq!(kcrl.frames[0].values, vec![0.0]);
    // KCVS：本档无可见性轨。
    assert!(cam.visibility.is_none());
}

/// 刀7 光源锚（FUN_6f831740 全链：gen 核+type+6f32+环境光四元+KLA* 族；
/// 真档五灯全 type=0）。
#[test]
fn menuscene_light_anchors() {
    let data = match menuscene_from_mpq() {
        Some(d) => d,
        None => return,
    };
    let model = parse(&data).expect("MainMenu3d.mdx 解析");
    assert_eq!(model.lights.len(), 5, "LITE 5 灯（真档锚）");
    let names: Vec<&str> = model.lights.iter().map(|l| l.node.name.as_str()).collect();
    assert_eq!(
        names,
        vec!["Omni01", "Omni02", "Omni03", "Omni05boom", "Omni05"],
        "五灯名序（真档锚）"
    );
    for l in &model.lights {
        assert_eq!(l.light_type, 0, "全 type=0（真档）");
        assert_eq!(
            l.ambient,
            Some([1.0, 1.0, 1.0, 0.0]),
            "环境光四元（800 版）"
        );
        assert_eq!(l.floats[0], 80.0);
        assert_eq!(l.floats[1], 200.0);
    }
    // Omni01 六 f32 全值锚（语义未证=原样承载）。
    let o1 = &model.lights[0];
    assert_eq!(
        o1.floats,
        [
            80.0,
            200.0,
            0.17254899442195892,
            0.35686299204826355,
            0.23921599984169006,
            40.0,
        ],
        "Omni01 六 f32（python 对拍真值；三色带=44/91/61÷255 字节定标模式）"
    );
    // Omni05boom：KLAV 8 帧 lineType=0（None 型——帧值直读无切线）。
    let boom = &model.lights[3];
    let vis = boom.visibility.as_ref().expect("Omni05boom KLAV");
    assert_eq!(vis.line_type, 0, "lineType=0 在档");
    assert_eq!(vis.frames.len(), 8);
    assert_eq!(vis.dim(), 1);
    assert!(vis.frames[0].tangents.is_empty());
    assert!(boom.intensity.is_none() && boom.color.is_none());
    // 无 KLA* 的灯：四槽全空。
    assert!(model.lights[0].visibility.is_none());
}

/// 刀9 粒子发射器 2 锚（FUN_6f836d80/6f836840 全链；真档 12 发射器）。
#[test]
fn menuscene_pre2_anchors() {
    let data = match menuscene_from_mpq() {
        Some(d) => d,
        None => return,
    };
    let model = parse(&data).expect("MainMenu3d.mdx 解析");
    assert_eq!(
        model.particle_emitters2.len(),
        12,
        "PRE2 12 发射器（真档锚）"
    );
    let e0 = &model.particle_emitters2[0];
    assert_eq!(e0.node.name, "BlizParticle01");
    // 尾字段全值锚（python 对拍；语义细分未证=原样承载）。
    assert_eq!(e0.floats8[2], 37.5);
    assert_eq!(e0.floats8[6], 2000.0);
    assert_eq!(e0.dwords4, [1, 1, 1, 0]);
    assert_eq!(e0.floats11[0], 1.0);
    assert_eq!(e0.bytes3, [0, 255, 0]);
    assert_eq!(e0.floats3, [500.0; 3]);
    assert_eq!(e0.dwords12[2], 1);
    assert_eq!(e0.dwords4b[0], 11);
    // KP2V 58 帧线性可见性轨。
    let v = e0.visibility.as_ref().expect("KP2V 在档");
    assert_eq!(v.line_type, 0);
    assert_eq!(v.frames.len(), 58);
    assert_eq!(v.dim(), 1);
    // 名单+键轨种（真档：rain 对=lineType=3 Bezier 发射率轨）。
    assert_eq!(model.particle_emitters2[3].node.name, "BlizParticle02rain");
    let er = model.particle_emitters2[3]
        .emission_rate
        .as_ref()
        .expect("rain KP2E");
    assert_eq!(er.line_type, 3, "rain 发射率=Bezier（真档）");
    assert_eq!(er.frames.len(), 8);
    assert_eq!(er.frames[0].tangents.len(), 2);
    // dandilion：KP2E 17 帧线性。
    let d = model.particle_emitters2[2]
        .emission_rate
        .as_ref()
        .expect("dandilion KP2E");
    assert_eq!(d.line_type, 0);
    assert_eq!(d.frames.len(), 17);
}

/// 刀10 挂接点+粒子发射器 1 锚（FUN_6f832be0/6f832ad0+FUN_6f834910/
/// 6f834630 全链；第二/第三语料）。
#[test]
fn archmage_attach_and_revive_prem_anchors() {
    // HeroArchMage：ATCH 16 挂接位。
    if let Some(data) = archmage_from_mpq() {
        let model = parse(&data).expect("HeroArchMage.mdx 解析");
        assert_eq!(model.attachments.len(), 16, "ATCH 16 挂接位（真档锚）");
        let a0 = &model.attachments[0];
        assert_eq!(a0.node.name, "Foot Right Ref ");
        assert_eq!(a0.residual, 0);
        assert_eq!(a0.path, "", "挂接名族=空路径");
        let names: Vec<&str> = model
            .attachments
            .iter()
            .map(|a| a.node.name.as_str())
            .collect();
        assert_eq!(names[2], "Head Mount - Ref");
        assert_eq!(names[13], "Hand Right Ref ");
        assert_eq!(names[15], "OverHead Ref ");
        for (i, a) in model.attachments.iter().enumerate() {
            assert_eq!(a.residual as usize, i, "residual=0..15 顺列（真档）");
        }
    }
    // ReviveDemon：PREM 1 发射器（.MDL 大写路径+E-0183 改写输入面）。
    if let Some(data) = revive_from_mpq() {
        let model = parse(&data).expect("ReviveDemon.mdx 解析");
        assert_eq!(model.particle_emitters1.len(), 1);
        let e = &model.particle_emitters1[0];
        assert_eq!(e.node.name, "SuperSpray01");
        assert_eq!(e.floats4[0], 144.0, "发射率（真档锚）");
        assert_eq!(e.floats4[2], 3.141590118408203, "重力角=π（真档锚）");
        assert_eq!(e.path, "SharedModels\\Glow1_red.MDL", ".MDL 大写形路径");
        assert_eq!(e.floats2[1], 5.4);
        let v = e.visibility.as_ref().expect("KPEV 在档");
        assert_eq!(v.line_type, 0);
        assert_eq!(v.frames.len(), 3);
        assert_eq!(v.dim(), 1);
    }
}

/// 刀11 条带发射器+碰撞形状锚（FUN_6f83b730/6f83b440+FUN_6f839920 全链；
/// 第四语料+CLID 第二语料复用）。
#[test]
fn invis_ribb_and_archmage_clid_anchors() {
    // InvisibilityTarget：RIBB 3 条带。
    if let Some(data) = invis_from_mpq() {
        let model = parse(&data).expect("InvisibilityTarget.mdx 解析");
        assert_eq!(model.ribbon_emitters.len(), 3, "RIBB 3 条带（真档锚）");
        let r0 = &model.ribbon_emitters[0];
        assert_eq!(r0.node.name, "BlizRibbon02");
        assert_eq!(r0.floats7[0], 18.0);
        assert_eq!(r0.floats7[2], 0.699999988079071, "高度带（真档锚）");
        assert_eq!(r0.dwords4, [0, 30, 1, 1]);
        assert_eq!(r0.dword5, 6, "纹理槽数（真档锚）");
        let v = r0.visibility.as_ref().expect("KRVS 在档");
        assert_eq!(v.line_type, 0);
        assert_eq!(v.frames.len(), 2);
    }
    // HeroArchMage：CLID 3 碰撞形状（球×2+盒×1）。
    if let Some(data) = archmage_from_mpq() {
        let model = parse(&data).expect("HeroArchMage.mdx 解析");
        assert_eq!(model.collision_shapes.len(), 3, "CLID 3 记录（真档锚）");
        let c0 = &model.collision_shapes[0];
        assert_eq!(c0.node.name, "Collision Sphere01");
        assert_eq!(c0.node.object_id, 79);
        assert_eq!(c0.shape, 2, "球变体（真档）");
        assert_eq!(c0.fields[0], 61.96080017089844);
        assert_eq!(c0.fields[3], 44.64789962768555);
        let c2 = &model.collision_shapes[2];
        assert_eq!(c2.node.name, "Collision3");
        assert_eq!(c2.shape, 0, "盒变体");
        assert_eq!(c2.fields[5], 117.47799682617188, "盒高角 z（真档锚）");
    }
}

/// 刀12 纹理动画/事件对象/声音通知锚（FUN_6f82a1c0/6f8387e0/6f83c390
/// 全链——容器节覆盖收尾）。
#[test]
fn menuscene_txan_evts_anchors() {
    let data = match menuscene_from_mpq() {
        Some(d) => d,
        None => return,
    };
    let model = parse(&data).expect("MainMenu3d.mdx 解析");
    // TXAN 2 记录（全 KTAT：一线性一 Bezier）。
    assert_eq!(model.texture_animations.len(), 2, "TXAN 2 记录（真档锚）");
    let t0 = model.texture_animations[0]
        .translation
        .as_ref()
        .expect("KTAT");
    assert_eq!(t0.line_type, 3, "首记录=Bezier（真档锚）");
    assert_eq!(t0.frames.len(), 2);
    assert!(model.texture_animations[0].rotation.is_none());
    let t1 = model.texture_animations[1]
        .translation
        .as_ref()
        .expect("KTAT");
    assert_eq!(t1.line_type, 1, "第二记录=线性（真档锚）");
    assert_eq!(t1.frames.len(), 2);
    assert_eq!(t0.frames[0].tangents.len(), 6, "dim3×2 切线对");
    // EVTS 15 事件对象（SPN* 族，全 KEVT）。
    assert_eq!(model.events.len(), 15, "EVTS 15 记录（真档锚）");
    assert_eq!(model.events[0].node.name, "SPN1INFR");
    let (gs, times) = model.events[0].event.as_ref().expect("KEVT 在档");
    assert_eq!(*gs, 0xffff_ffff);
    assert_eq!(times.len(), 2, "首事件 2 时间帧（真档锚）");
    assert!(model.events.iter().all(|e| e.event.is_some()));
    // SNDS：语料零样本=合成面见下。
}

/// 刀12 合成面（SNDS 定长记录+整除门）。
#[test]
fn synthetic_txan_evts_snds_faces() {
    // SNDS 往返：0x110 定长（路径+f32×2+u32）。
    let mut rec = Vec::new();
    let mut path = [0u8; 0x104];
    path[..5].copy_from_slice(b"sound");
    rec.extend_from_slice(&path);
    rec.extend_from_slice(&[0.5f32, 2.5f32].map(f32::to_le_bytes).concat());
    rec.extend_from_slice(&7u32.to_le_bytes());
    let mut m = b"MDLXSNDS".to_vec();
    m.extend_from_slice(&(rec.len() as u32).to_le_bytes());
    m.extend_from_slice(&rec);
    let model = parse(&m).expect("SNDS 合成解析");
    assert_eq!(model.sounds.len(), 1);
    assert_eq!(model.sounds[0].path, "sound");
    assert_eq!(model.sounds[0].floats, [0.5, 2.5]);
    assert_eq!(model.sounds[0].dword, 7);
    // SNDS 整除门（SNDX 讹拼串面）。
    let mut bad = b"MDLXSNDS   ".to_vec();
    bad.truncate(8);
    let mut bad = b"MDLXSNDS".to_vec();
    bad.extend_from_slice(&5u32.to_le_bytes());
    bad.extend_from_slice(&[0u8; 5]);
    assert!(matches!(
        parse(&bad),
        Err(MdlxError::NonIntegralSounds { length: 5 })
    ));
    // EVTS：gen+KEVT 最小记录。
    let mut ev = Vec::new();
    ev.extend_from_slice(&0x60u32.to_le_bytes());
    let mut nm = [0u8; 0x50];
    nm[..2].copy_from_slice(b"EV");
    ev.extend_from_slice(&nm);
    ev.extend_from_slice(&[0u32, 0xffff_ffff, 0].map(u32::to_le_bytes).concat());
    ev.extend_from_slice(b"KEVT");
    ev.extend_from_slice(&1u32.to_le_bytes());
    ev.extend_from_slice(&0xffff_ffffu32.to_le_bytes());
    ev.extend_from_slice(&1234u32.to_le_bytes());
    let mut me = b"MDLXEVTS".to_vec();
    me.extend_from_slice(&(ev.len() as u32).to_le_bytes());
    me.extend_from_slice(&ev);
    let model = parse(&me).expect("EVTS 合成解析");
    assert_eq!(model.events.len(), 1);
    assert_eq!(model.events[0].node.name, "EV");
    let (gs, times) = model.events[0].event.as_ref().unwrap();
    assert_eq!(*gs, 0xffff_ffff);
    assert_eq!(times, &vec![1234u32]);
    // SNEM：gen+KSEK 整型值轨最小记录（语料零样本——体级合成验证）。
    let mut se = Vec::new();
    se.extend_from_slice(&0x60u32.to_le_bytes());
    let mut nm2 = [0u8; 0x50];
    nm2[..2].copy_from_slice(b"SE");
    se.extend_from_slice(&nm2);
    se.extend_from_slice(&[0u32, 0xffff_ffff, 0].map(u32::to_le_bytes).concat());
    se.extend_from_slice(b"KSEK");
    se.extend_from_slice(&1u32.to_le_bytes());
    se.extend_from_slice(&1u32.to_le_bytes());
    se.extend_from_slice(&0xffff_ffffu32.to_le_bytes());
    se.extend_from_slice(&10u32.to_le_bytes());
    se.extend_from_slice(&5u32.to_le_bytes());
    let mut ms = b"MDLXSNEM".to_vec();
    ms.extend_from_slice(&(se.len() as u32).to_le_bytes());
    ms.extend_from_slice(&se);
    let model = parse(&ms).expect("SNEM 合成解析");
    assert_eq!(model.sound_emitters.len(), 1);
    assert_eq!(model.sound_emitters[0].node.name, "SE");
    let tr = model.sound_emitters[0].sound.as_ref().expect("KSEK");
    assert_eq!(tr.frames.len(), 1);
    assert_eq!(tr.frames[0].time, 10);
    assert_eq!(tr.frames[0].values[0].to_bits(), 5, "整型值按位承载");
    // TXAN：KTAR dim4 最小记录（节载荷=[incl][子块]）。
    let mut blk = b"KTAR".to_vec();
    blk.extend_from_slice(&1u32.to_le_bytes());
    blk.extend_from_slice(&1u32.to_le_bytes());
    blk.extend_from_slice(&0xffff_ffffu32.to_le_bytes());
    blk.extend_from_slice(&0u32.to_le_bytes());
    blk.extend_from_slice(&[0.0f32; 4].map(f32::to_le_bytes).concat());
    let mut tx = b"MDLXTXAN".to_vec();
    tx.extend_from_slice(&((4 + blk.len()) as u32).to_le_bytes());
    tx.extend_from_slice(&((4 + blk.len()) as u32).to_le_bytes());
    tx.extend_from_slice(&blk);
    let model = parse(&tx).expect("TXAN 合成解析");
    let r = model.texture_animations[0].rotation.as_ref().expect("KTAR");
    assert_eq!(r.dim(), 4);
    assert_eq!(r.frames.len(), 1);
}

/// 刀8 几何集动画锚（FUN_6f82dd50/6f82bd70 全链；真档 12 记录）。
#[test]
fn menuscene_geoset_anim_anchors() {
    let data = match menuscene_from_mpq() {
        Some(d) => d,
        None => return,
    };
    let model = parse(&data).expect("MainMenu3d.mdx 解析");
    assert_eq!(model.geoset_animations.len(), 12, "GEOA 12 记录（真档锚）");
    let a0 = &model.geoset_animations[0];
    assert_eq!(a0.alpha, 1.0);
    assert_eq!(a0.flags, 2, "flags=2（真档全档同值）");
    assert_eq!(
        a0.color,
        [0.5058820247650146, 0.7960789799690247, 0.9960780143737793],
        "首记录静态色（129/203/254÷255 字节定标）"
    );
    assert_eq!(a0.geoset_id, 5);
    assert!(a0.color_track.is_none() && a0.alpha_track.is_none());
    // 全记录：geoset_id 落界内+alpha 恒 1.0。
    for a in &model.geoset_animations {
        assert_eq!(a.alpha, 1.0);
        assert!(
            (a.geoset_id as usize) < model.geosets.len(),
            "geoset_id {} 落界（配对不变式）",
            a.geoset_id
        );
    }
    // 尾三记录（geoset 30/31/32）带 KGAO 8 帧 lineType=0 alpha 轨。
    let ids: Vec<u32> = model
        .geoset_animations
        .iter()
        .map(|a| a.geoset_id)
        .collect();
    assert_eq!(&ids[..5], &[5, 6, 13, 14, 15]);
    assert_eq!(&ids[9..], &[30, 31, 32]);
    for a in &model.geoset_animations[9..] {
        let t = a.alpha_track.as_ref().expect("KGAO 在档");
        assert_eq!(t.line_type, 0);
        assert_eq!(t.frames.len(), 8);
        assert_eq!(t.dim(), 1);
    }
}

/// 刀9 粒子发射器 2 合成面（171B 尾+KP2 分派+门）。
#[test]
fn synthetic_pre2_faces() {
    // 记录=[incl][gen 0x60 纯头][171B 尾]+subs。
    fn pre2_record(subs: &[u8]) -> Vec<u8> {
        let incl = 4 + 0x60 + 171 + subs.len();
        let mut v = Vec::new();
        v.extend_from_slice(&(incl as u32).to_le_bytes());
        v.extend_from_slice(&0x60u32.to_le_bytes());
        let mut nm = [0u8; 0x50];
        nm[..2].copy_from_slice(b"P2");
        v.extend_from_slice(&nm);
        v.extend_from_slice(&[0u32, 0xffff_ffff, 0].map(u32::to_le_bytes).concat());
        v.extend_from_slice(&[0.5f32; 8].map(f32::to_le_bytes).concat());
        v.extend_from_slice(&[1u32; 4].map(u32::to_le_bytes).concat());
        v.extend_from_slice(&[1.0f32; 11].map(f32::to_le_bytes).concat());
        v.extend_from_slice(&[7u8; 3]);
        v.extend_from_slice(&[2.0f32; 3].map(f32::to_le_bytes).concat());
        v.extend_from_slice(&[0u32; 12].map(u32::to_le_bytes).concat());
        v.extend_from_slice(&[9u32; 4].map(u32::to_le_bytes).concat());
        v.extend_from_slice(subs);
        v
    }
    let mut kp2e = b"KP2E".to_vec();
    kp2e.extend_from_slice(&2u32.to_le_bytes());
    kp2e.extend_from_slice(&1u32.to_le_bytes());
    kp2e.extend_from_slice(&0xffff_ffffu32.to_le_bytes());
    for i in 0..2u32 {
        kp2e.extend_from_slice(&(i * 4).to_le_bytes());
        kp2e.extend_from_slice(&(i as f32 * 3.0).to_le_bytes());
    }
    let r = pre2_record(&kp2e);
    let mut m = b"MDLXPRE2".to_vec();
    m.extend_from_slice(&(r.len() as u32).to_le_bytes());
    m.extend_from_slice(&r);
    let model = parse(&m).expect("PRE2 合成解析");
    let e = &model.particle_emitters2[0];
    assert_eq!(e.node.name, "P2");
    assert_eq!(e.floats8[0], 0.5);
    assert_eq!(e.bytes3, [7; 3]);
    assert_eq!(e.dwords4b, [9; 4]);
    let er = e.emission_rate.as_ref().expect("KP2E");
    assert_eq!(er.frames.len(), 2);
    assert_eq!(er.frames[1].values, vec![3.0]);
    // 门：KP2S count==0=读体返 0（「speed portion」面）。
    let mut bad = b"KP2S".to_vec();
    bad.extend_from_slice(&0u32.to_le_bytes());
    bad.extend_from_slice(&1u32.to_le_bytes());
    bad.extend_from_slice(&0xffff_ffffu32.to_le_bytes());
    let r2 = pre2_record(&bad);
    let mut m2 = b"MDLXPRE2".to_vec();
    m2.extend_from_slice(&(r2.len() as u32).to_le_bytes());
    m2.extend_from_slice(&r2);
    assert!(matches!(
        parse(&m2),
        Err(MdlxError::Emitter2KeyRead { subtag, .. }) if subtag == 0x5332_504b
    ));
}

/// 刀8 几何集动画合成面（KGAC/KGAO 分派+门）。
#[test]
fn synthetic_geoset_anim_faces() {
    // 记录=[incl][alpha][flags][color 3f][geosetId]+subs。
    fn rec(subs: &[u8]) -> Vec<u8> {
        let mut v = Vec::new();
        v.extend_from_slice(&((28 + subs.len()) as u32).to_le_bytes());
        v.extend_from_slice(&0.75f32.to_le_bytes());
        v.extend_from_slice(&2u32.to_le_bytes());
        v.extend_from_slice(&[0.25f32; 3].map(f32::to_le_bytes).concat());
        v.extend_from_slice(&7u32.to_le_bytes());
        v.extend_from_slice(subs);
        v
    }
    let mut kgo = b"KGAO".to_vec();
    kgo.extend_from_slice(&2u32.to_le_bytes());
    kgo.extend_from_slice(&0u32.to_le_bytes());
    kgo.extend_from_slice(&0xffff_ffffu32.to_le_bytes());
    for (t, v) in [(0u32, 1.0f32), (50, 0.0)] {
        kgo.extend_from_slice(&t.to_le_bytes());
        kgo.extend_from_slice(&v.to_le_bytes());
    }
    let r = rec(&kgo);
    let mut m = b"MDLXGEOA".to_vec();
    m.extend_from_slice(&(r.len() as u32).to_le_bytes());
    m.extend_from_slice(&r);
    let model = parse(&m).expect("GEOA 合成解析");
    let a = &model.geoset_animations[0];
    assert_eq!(a.alpha, 0.75);
    assert_eq!(a.geoset_id, 7);
    let t = a.alpha_track.as_ref().expect("KGAO");
    assert_eq!(t.frames.len(), 2);
    assert_eq!(t.frames[1].values, vec![0.0]);
    // 门：KGAO count==0（读体返 0——原版调用点不检、本面结构化拒绝）。
    let mut bad = b"KGAO".to_vec();
    bad.extend_from_slice(&0u32.to_le_bytes());
    bad.extend_from_slice(&0u32.to_le_bytes());
    bad.extend_from_slice(&0xffff_ffffu32.to_le_bytes());
    let r2 = rec(&bad);
    let mut m2 = b"MDLXGEOA".to_vec();
    m2.extend_from_slice(&(r2.len() as u32).to_le_bytes());
    m2.extend_from_slice(&r2);
    assert!(matches!(
        parse(&m2),
        Err(MdlxError::GenObjectKeyRead { subtag, .. }) if subtag == 0x4f41_474b
    ));
}

/// 刀7 光源合成面（版本门+KLA* 分派+错误门）。
#[test]
fn synthetic_light_faces() {
    // 光记录=[incl][gen 核 0x60 纯头][type][6f32][四元?][subs]。
    fn light_record(name: &str, ambient: bool, subs: &[u8]) -> Vec<u8> {
        let incl = 4 + 0x60 + 4 + 24 + if ambient { 16 } else { 0 } + subs.len();
        let mut v = Vec::new();
        v.extend_from_slice(&(incl as u32).to_le_bytes());
        v.extend_from_slice(&0x60u32.to_le_bytes()); // gen 总长=纯头
        let mut nm = [0u8; 0x50];
        nm[..name.len()].copy_from_slice(name.as_bytes());
        v.extend_from_slice(&nm);
        v.extend_from_slice(&[0u32, 0xffff_ffff, 0].map(u32::to_le_bytes).concat());
        v.extend_from_slice(&0u32.to_le_bytes()); // type=0
        v.extend_from_slice(&[1.0f32; 6].map(f32::to_le_bytes).concat());
        if ambient {
            v.extend_from_slice(&[0.5f32; 4].map(f32::to_le_bytes).concat());
        }
        v.extend_from_slice(subs);
        v
    }
    fn klav(count: u32) -> Vec<u8> {
        let mut v = b"KLAV".to_vec();
        v.extend_from_slice(&count.to_le_bytes());
        v.extend_from_slice(&0u32.to_le_bytes()); // lineType=0（None 型）
        v.extend_from_slice(&0xffff_ffffu32.to_le_bytes());
        for i in 0..count {
            v.extend_from_slice(&(i * 3).to_le_bytes());
            v.extend_from_slice(&(i as f32).to_le_bytes());
        }
        v
    }
    // 版本门：无 VERS 节（运行值 0≤699）→无环境光四元。
    let rec = light_record("L1", false, &klav(2));
    let mut m = b"MDLXLITE".to_vec();
    m.extend_from_slice(&(rec.len() as u32).to_le_bytes());
    m.extend_from_slice(&rec);
    let model = parse(&m).expect("无版本光源解析");
    assert_eq!(model.lights.len(), 1);
    assert_eq!(model.lights[0].ambient, None, "v≤699 无四元");
    let vis = model.lights[0].visibility.as_ref().expect("KLAV");
    assert_eq!(vis.line_type, 0);
    assert_eq!(vis.frames.len(), 2);
    assert_eq!(vis.frames[1].values, vec![1.0]);
    // VERS=800 在前 →四元在读。
    let mut head = b"MDLXVERS".to_vec();
    head.extend_from_slice(&4u32.to_le_bytes());
    head.extend_from_slice(&800u32.to_le_bytes());
    let rec2 = light_record("L2", true, &[]);
    let mut sec = b"LITE".to_vec();
    sec.extend_from_slice(&(rec2.len() as u32).to_le_bytes());
    sec.extend_from_slice(&rec2);
    let full = [head, sec].concat();
    let model2 = parse(&full).expect("800 版光源解析");
    assert_eq!(model2.lights[0].ambient, Some([0.5; 4]));
    // 门：KLAC count==0=读体返 0（「color keys」面）。
    let mut bad = b"KLAC".to_vec();
    bad.extend_from_slice(&0u32.to_le_bytes());
    bad.extend_from_slice(&1u32.to_le_bytes());
    bad.extend_from_slice(&0xffff_ffffu32.to_le_bytes());
    let rec3 = light_record("L3", false, &bad);
    let mut m3 = b"MDLXLITE".to_vec();
    m3.extend_from_slice(&(rec3.len() as u32).to_le_bytes());
    m3.extend_from_slice(&rec3);
    assert!(matches!(
        parse(&m3),
        Err(MdlxError::LightKeyRead { subtag, .. }) if subtag == 0x4341_4c4b
    ));
}

/// 刀5 相机合成面（记录头 0x78+四轨读写+错误门）。
#[test]
fn synthetic_camera_faces() {
    fn cam_header(name: &[u8; 4], tracks_len: u32) -> Vec<u8> {
        let mut v = Vec::new();
        v.extend_from_slice(&(0x78 + tracks_len).to_le_bytes());
        let mut nm = [0u8; 0x50];
        nm[..4].copy_from_slice(name);
        v.extend_from_slice(&nm);
        v.extend_from_slice(&[1.0f32; 3].map(f32::to_le_bytes).concat());
        v.extend_from_slice(&[0.5f32, 2.5, 3.5].map(f32::to_le_bytes).concat());
        v.extend_from_slice(&[9.0f32; 3].map(f32::to_le_bytes).concat());
        v
    }
    fn track(tag: &[u8; 4], count: u32, line_type: u32, dim: usize) -> Vec<u8> {
        let mut v = tag.to_vec();
        v.extend_from_slice(&count.to_le_bytes());
        v.extend_from_slice(&line_type.to_le_bytes());
        v.extend_from_slice(&0xffff_ffffu32.to_le_bytes());
        for i in 0..count {
            v.extend_from_slice(&(i * 5).to_le_bytes());
            for d in 0..dim {
                v.extend_from_slice(&(d as f32 * 0.5 + i as f32).to_le_bytes());
            }
            if line_type > 1 {
                for _ in 0..(dim * 2) {
                    v.extend_from_slice(&0.125f32.to_le_bytes());
                }
            }
        }
        v
    }
    fn wrap(section_payload: &[u8]) -> Vec<u8> {
        let mut m = b"MDLXCAMS".to_vec();
        m.extend_from_slice(&(section_payload.len() as u32).to_le_bytes());
        m.extend_from_slice(section_payload);
        m
    }
    // 往返：KCTR dim3 线性+KCVS dim1 带切线混合。
    let mut tr = track(b"KCTR", 2, 1, 3);
    tr.extend_from_slice(&track(b"KCVS", 2, 2, 1));
    let mut rec = cam_header(b"CamA", tr.len() as u32);
    rec.extend_from_slice(&tr);
    let model = parse(&wrap(&rec)).expect("相机合成解析");
    assert_eq!(model.cameras.len(), 1);
    let cam = &model.cameras[0];
    assert_eq!(cam.name, "CamA");
    assert_eq!(cam.fov, 0.5);
    assert_eq!(cam.unknown_f32, 2.5);
    assert_eq!(cam.far_z_hint, 3.5);
    let t = cam.translation.as_ref().expect("KCTR");
    assert_eq!(t.frames.len(), 2);
    assert_eq!(t.frames[1].time, 5);
    assert_eq!(t.frames[1].values, vec![1.0, 1.5, 2.0]);
    let vis = cam.visibility.as_ref().expect("KCVS");
    assert_eq!(vis.dim(), 1);
    assert_eq!(vis.frames[0].tangents, vec![0.125, 0.125]);
    assert!(cam.target_translation.is_none() && cam.roll.is_none());
    // 未知子块（len 自洽）→跳段成功。
    let mut u = b"ZZZZ".to_vec();
    u.extend_from_slice(&8u32.to_le_bytes());
    u.extend_from_slice(&[7u8; 4]);
    let mut rec2 = cam_header(b"CamU", u.len() as u32);
    rec2.extend_from_slice(&u);
    let model2 = parse(&wrap(&rec2)).expect("未知子块相机解析");
    assert!(model2.cameras[0].translation.is_none());
    // 门 1：count==0 键轨=读体返 0（「roll keys」面）。
    let bad = track(b"KCRL", 0, 1, 1);
    let mut rec3 = cam_header(b"CamZ", bad.len() as u32);
    rec3.extend_from_slice(&bad);
    assert!(matches!(
        parse(&wrap(&rec3)),
        Err(MdlxError::CameraKeyRead { subtag, .. }) if subtag == 0x4c52_434b
    ));
    // 门 2：键轨帧越记录长（读体步长门）——声明 3 帧只留 1 帧字节。
    let mut short = b"KTTR".to_vec();
    short.extend_from_slice(&3u32.to_le_bytes());
    short.extend_from_slice(&1u32.to_le_bytes());
    short.extend_from_slice(&0xffff_ffffu32.to_le_bytes());
    short.extend_from_slice(&track(b"XXXX", 1, 1, 3)[16..]);
    let mut rec4 = cam_header(b"CamS", short.len() as u32);
    rec4.extend_from_slice(&short);
    assert!(matches!(
        parse(&wrap(&rec4)),
        Err(MdlxError::CameraKeyRead { subtag, .. }) if subtag == 0x5254_544b
    ));
    // 门 3：子块消费越记录长（「Camera」）——记录 1 的键轨跨读记录 2 头字节。
    let mut r1tr = b"KCTR".to_vec();
    r1tr.extend_from_slice(&2u32.to_le_bytes());
    r1tr.extend_from_slice(&1u32.to_le_bytes());
    r1tr.extend_from_slice(&0xffff_ffffu32.to_le_bytes());
    r1tr.extend_from_slice(&track(b"XXXX", 1, 1, 3)[16..]); // 仅 1 帧在记录内
    let mut r1 = cam_header(b"CamO", r1tr.len() as u32);
    r1.extend_from_slice(&r1tr);
    let r2 = cam_header(b"Cam2", 0);
    let mut section = r1;
    section.extend_from_slice(&r2);
    assert!(matches!(
        parse(&wrap(&section)),
        Err(MdlxError::CameraOverrun { .. })
    ));
}

/// 刀4 合成面（错误门+往返；读体三门/越界门/未知子块跳段钳制）。
#[test]
fn synthetic_gen_object_faces() {
    fn node_header(total: u32, name: &str, obj: u32, parent: u32, flags: u32) -> Vec<u8> {
        let mut v = Vec::new();
        v.extend_from_slice(&total.to_le_bytes());
        let mut nm = [0u8; 0x50];
        nm[..name.len()].copy_from_slice(name.as_bytes());
        v.extend_from_slice(&nm);
        v.extend_from_slice(&obj.to_le_bytes());
        v.extend_from_slice(&parent.to_le_bytes());
        v.extend_from_slice(&flags.to_le_bytes());
        v
    }
    fn track_block(tag: &[u8; 4], count: u32, line_type: u32, dim: usize) -> Vec<u8> {
        let mut v = tag.to_vec();
        v.extend_from_slice(&count.to_le_bytes());
        v.extend_from_slice(&line_type.to_le_bytes());
        v.extend_from_slice(&0xffff_ffffu32.to_le_bytes());
        let with_tan = line_type > 1;
        for i in 0..count {
            v.extend_from_slice(&(i * 10).to_le_bytes());
            for d in 0..dim {
                v.extend_from_slice(&(d as f32 + i as f32).to_le_bytes());
            }
            if with_tan {
                for _ in 0..(dim * 2) {
                    v.extend_from_slice(&0.25f32.to_le_bytes());
                }
            }
        }
        v
    }
    // 往返：HELP 节=0x60 头+KGTR 线性 2 帧。
    let blk = track_block(b"KGTR", 2, 1, 3);
    let mut node = node_header(0x60 + blk.len() as u32, "bone_a", 7, 0xffff_ffff, 0x100);
    node.extend_from_slice(&blk);
    let mut m = b"MDLXHELP".to_vec();
    m.extend_from_slice(&(node.len() as u32).to_le_bytes());
    m.extend_from_slice(&node);
    let model = parse(&m).expect("HELP 合成解析");
    assert_eq!(model.helpers.len(), 1);
    assert_eq!(model.helpers[0].name, "bone_a");
    assert_eq!(model.helpers[0].object_id, 7);
    let tr = model.helpers[0].translation.as_ref().expect("KGTR");
    assert_eq!(tr.frames.len(), 2);
    assert_eq!(tr.frames[1].time, 10);
    assert_eq!(tr.frames[1].values, vec![1.0, 2.0, 3.0]);
    assert!(tr.frames[1].tangents.is_empty());
    // 往返：KGRT Hermite（切线对）。
    let blk4 = track_block(b"KGRT", 2, 2, 4);
    let mut node4 = node_header(0x60 + blk4.len() as u32, "b4", 0, 0xffff_ffff, 0);
    node4.extend_from_slice(&blk4);
    let mut m4 = b"MDLXHELP".to_vec();
    m4.extend_from_slice(&(node4.len() as u32).to_le_bytes());
    m4.extend_from_slice(&node4);
    let model4 = parse(&m4).expect("KGRT 合成解析");
    let rt = model4.helpers[0].rotation.as_ref().expect("KGRT");
    assert_eq!(rt.dim(), 4);
    assert_eq!(rt.frames[0].tangents.len(), 8);
    assert_eq!(rt.frames[0].tangents, vec![0.25; 8]);
    // 门 1：count==0=读体返 0 面。
    let bad = track_block(b"KGSC", 0, 1, 3);
    let mut nb = node_header(0x60 + 4 + bad.len() as u32, "z", 0, 0xffff_ffff, 0);
    nb.extend_from_slice(b"KGSC");
    nb.extend_from_slice(&bad[4..]);
    let mut mz = b"MDLXHELP".to_vec();
    mz.extend_from_slice(&(nb.len() as u32).to_le_bytes());
    mz.extend_from_slice(&nb);
    assert!(matches!(
        parse(&mz),
        Err(MdlxError::GenObjectKeyRead { subtag, .. }) if subtag == 0x4353_474b
    ));
    // 门 2：步长×count 越节余量（3 帧声明只留 2 帧字节）。
    let mut over = node_header(0xffff, "o", 0, 0xffff_ffff, 0);
    over.extend_from_slice(&track_block(b"KGTR", 3, 1, 3)[..4 + 12 + 2 * 16]);
    let mut mo = b"MDLXHELP".to_vec();
    mo.extend_from_slice(&(over.len() as u32).to_le_bytes());
    mo.extend_from_slice(&over);
    assert!(matches!(
        parse(&mo),
        Err(MdlxError::GenObjectKeyRead { subtag, .. }) if subtag == 0x5254_474b
    ));
    // 门 3：子块消费越节点总长（「Genobject keys」）。
    let mut no = node_header(0x68, "n", 0, 0xffff_ffff, 0);
    no.extend_from_slice(&track_block(b"KGTR", 2, 1, 3));
    let mut mn = b"MDLXHELP".to_vec();
    mn.extend_from_slice(&(no.len() as u32).to_le_bytes());
    mn.extend_from_slice(&no);
    assert!(matches!(
        parse(&mn),
        Err(MdlxError::GenObjectKeysOverrun { tag, .. }) if tag == 0x504c_4548
    ));
    // 门 4：BONE 尾越节长（gen 纯头节点后无 8B 尾空间）。
    let bone = node_header(0x60, "b", 0, 0xffff_ffff, 0x100);
    let mut mb = b"MDLXBONE".to_vec();
    mb.extend_from_slice(&(bone.len() as u32).to_le_bytes());
    mb.extend_from_slice(&bone);
    assert!(matches!(
        parse(&mb),
        Err(MdlxError::GenObjectSectionOverrun { tag, .. }) if tag == 0x454e_4f42
    ));
    // BONE 正常尾：纯头+8B 尾。
    let mut okb = b"MDLXBONE".to_vec();
    okb.extend_from_slice(&((bone.len() + 8) as u32).to_le_bytes());
    okb.extend_from_slice(&bone);
    okb.extend_from_slice(&[0xff; 8]);
    let modelb = parse(&okb).expect("BONE 合成解析");
    assert_eq!(modelb.bones.len(), 1);
    assert_eq!(modelb.bones[0].tail, [0xffff_ffff; 2]);
    // 门 5：未知子块跳段钳制（len 越余量→钳到节尾→消费≠总长=越界门）。
    let mut u = node_header(0x68, "u", 0, 0xffff_ffff, 0);
    u.extend_from_slice(b"ZZZZ");
    u.extend_from_slice(&0xffff_ffffu32.to_le_bytes());
    u.extend_from_slice(&[0u8; 4]);
    let mut mu = b"MDLXHELP".to_vec();
    mu.extend_from_slice(&(u.len() as u32).to_le_bytes());
    mu.extend_from_slice(&u);
    assert!(
        matches!(parse(&mu), Err(MdlxError::GenObjectKeysOverrun { .. })),
        "钳制跳段后消费≠总长→越界门（不 panic）"
    );
    // 未知子块正常跳段（len 自洽）→解析成功、键轨三槽空。
    let mut u2 = node_header(0x60 + 12, "u2", 0, 0xffff_ffff, 0);
    u2.extend_from_slice(b"ZZZZ");
    u2.extend_from_slice(&8u32.to_le_bytes());
    u2.extend_from_slice(&[9u8; 4]);
    let mut mu2 = b"MDLXHELP".to_vec();
    mu2.extend_from_slice(&(u2.len() as u32).to_le_bytes());
    mu2.extend_from_slice(&u2);
    let modelu = parse(&mu2).expect("未知子块跳段解析");
    assert_eq!(modelu.helpers.len(), 1);
    assert!(modelu.helpers[0].translation.is_none());
}

/// 错误面（合成档；装载头/分节门语义）。
#[test]
fn synthetic_error_faces() {
    // 魔数门。
    assert_eq!(parse(b"MDLZ...."), Err(MdlxError::NotBinaryModel));
    assert_eq!(parse(b""), Err(MdlxError::NotBinaryModel));
    // 头截断。
    assert_eq!(
        parse(b"MDLX\x00\x00"),
        Err(MdlxError::Truncated { offset: 4 })
    );
    // VERS 长度门（原版 len!=4 报错）。
    let bad_vers = b"MDLXVERS\x08\x00\x00\x00\x00\x00\x00\x00".to_vec();
    // 注：len=8 越过长度门后在 VERS 门挂——构造 8B 载荷。
    let mut v = b"MDLXVERS\x08\x00\x00\x00".to_vec();
    v.extend_from_slice(&[0u8; 8]);
    assert_eq!(
        parse(&v),
        Err(MdlxError::InvalidVersLength { length: 8 }),
        "VERS len!=4"
    );
    // SEQS 整除门。
    let mut s = b"MDLXSEQS\x05\x00\x00\x00".to_vec();
    s.extend_from_slice(&[0u8; 5]);
    assert_eq!(
        parse(&s),
        Err(MdlxError::NonIntegralSequences { length: 5 })
    );
    // GLBS 整除门。
    let mut g = b"MDLXGLBS\x02\x00\x00\x00".to_vec();
    g.extend_from_slice(&[0u8; 2]);
    assert_eq!(
        parse(&g),
        Err(MdlxError::NonIntegralGlobalSequences { length: 2 })
    );
    // TEXS 整除门。
    let mut t = b"MDLXTEXS\x03\x00\x00\x00".to_vec();
    t.extend_from_slice(&[0u8; 3]);
    assert_eq!(parse(&t), Err(MdlxError::NonIntegralTextures { length: 3 }));
    // 节长越界（length 超余量）。
    let o = b"MDLXVERS\xff\xff\x00\x00".to_vec();
    assert!(matches!(
        parse(&o),
        Err(MdlxError::SectionLengthOverrun { tag, .. }) if tag == 0x5352_4556
    ));
}

/// 未知标记=Warning 跳段不致命（分派尾臂语义）；最小有效档（VERS+未知节）。
#[test]
fn unknown_tag_skips_and_minimal_parse() {
    let mut m = b"MDLXVERS\x04\x00\x00\x00".to_vec();
    m.extend_from_slice(&800u32.to_le_bytes());
    m.extend_from_slice(b"ZZZZ\x04\x00\x00\x00");
    m.extend_from_slice(&[1, 2, 3, 4]);
    let model = parse(&m).expect("未知节跳段=可解析");
    assert_eq!(model.version, Some(800));
    assert_eq!(model.sections.len(), 2);
    assert_eq!(model.sections[1].tag, SectionTag::Unknown(0x5a5a_5a5a));
    assert_eq!(model.sections[1].start, 24, "未知节载荷起点（4+8+4+8）");
    assert_eq!(model.sections[1].end, 28);
}

/// MODL 长度门 + 正常最小 MODL。
#[test]
fn modl_length_gate_and_fields() {
    let mut bad = b"MDLXMODL\x04\x00\x00\x00".to_vec();
    bad.extend_from_slice(&[0u8; 4]);
    assert_eq!(parse(&bad), Err(MdlxError::InvalidModlLength { length: 4 }));
    // 最小 MODL（0x174 载荷：名/路径 NUL 清零）。
    let mut m = b"MDLXMODL\x74\x01\x00\x00".to_vec();
    let mut payload = vec![0u8; 0x174];
    payload[..3].copy_from_slice(b"abc");
    let (name_off, path_off) = (0, 0x50);
    payload[path_off..path_off + 2].copy_from_slice(b"xy");
    payload[0x50 + 0x104..0x50 + 0x104 + 4].copy_from_slice(&1.5f32.to_le_bytes());
    let tail = payload.len() - (0x50 + 0x104 + 4);
    for i in 0..(tail / 4) {
        let off = 0x50 + 0x104 + 4 + i * 4;
        let bytes: [u8; 4] = if i < 3 {
            (-(i as f32)).to_le_bytes()
        } else if i < 6 {
            ((i as f32) * 10.0).to_le_bytes()
        } else {
            7u32.to_le_bytes()
        };
        payload[off..off + 4].copy_from_slice(&bytes);
    }
    m.extend_from_slice(&payload);
    let _ = (name_off,);
    let model = parse(&m).expect("MODL 解析");
    let h = model.header.expect("头");
    assert_eq!(h.name, "abc");
    assert_eq!(h.path, "xy");
    assert_eq!(h.scalar, 1.5);
    assert_eq!(h.bounds_min, [0.0, -1.0, -2.0]);
    assert_eq!(h.bounds_max, [30.0, 40.0, 50.0]);
    assert_eq!(h.trailing, 7);
}
/// 刀10 骨架求值锚（带升级刀更新）：真档骨架（跨节全局 id 带=417；374
/// 骨带 371 键轨）时刻采样——两时刻世界矩阵分异（动画面生效证明）+时刻 0
/// 姿态确定性（双建双评逐位一致）。
#[test]
fn menuscene_skeleton_pose_anchors() {
    let data = match menuscene_from_mpq() {
        Some(d) => d,
        None => return,
    };
    let model = parse(&data).expect("MainMenu3d.mdx 解析");
    let sk = war3::render::Skeleton::build(&model);
    assert_eq!(sk.node_count(), 417, "节点域=跨节全局 id 带（事实㉑）");
    assert_eq!(sk.period_ms, 16667, "Stand 序列周期（真档锚）");
    let w0 = sk.evaluate(0.0);
    let w1 = sk.evaluate(8000.0);
    let mut moved = 0usize;
    for i in 0..w0.len() {
        for k in 0..16 {
            if (w0[i][k] - w1[i][k]).abs() > 1e-4 {
                moved += 1;
                break;
            }
        }
    }
    assert!(moved > 100, "两时刻动骨数 {moved}（371 键轨骨的显著子集）");
    // 确定性：重建重评逐位一致。
    let sk2 = war3::render::Skeleton::build(&model);
    assert_eq!(sk2.evaluate(0.0), w0, "时刻 0 姿态确定性");
    // 蒙皮（组链消费刀）：GNDX=组下标→组员节点带下标。
    // 集0=静态集（组0=[0] 单员根骨，GNDX 全 0）；集4=126 组非恒等带（组0=
    // [255]、组1=[255,256] 多骨组——直寻承载的错骨面）。
    let g0 = &model.geosets[0];
    let v0 = g0.positions[0];
    assert_eq!(
        g0.matrix_groups().expect("集0 组表"),
        &[&[0u32][..]],
        "集0=静态根骨组"
    );
    let g4 = &model.geosets[4];
    let groups4 = g4.matrix_groups().expect("集4 组表");
    assert_eq!(groups4.len(), 126, "集4 组数（真档锚）");
    assert_eq!(groups4[0], &[255], "集4 组0 员=[255]（非恒等映射锚）");
    assert_eq!(groups4[1], &[255, 256], "集4 组1=[255,256]（多骨组锚）");
    let map = war3::render::anima::resolve_vertex_nodes(&model, &sk).expect("组链解析");
    assert_eq!(map.node_of_vertex[0], 0, "集0 首顶点=组0 员 node0");
    // 集4 首顶点：偏移=前四集顶点和；期望=其 GNDX 组的首员（非恒等域）。
    let off4: usize = model.geosets[..4].iter().map(|g| g.positions.len()).sum();
    let g4_first = g4.matrix_indices[0] as usize;
    assert_eq!(
        map.node_of_vertex[off4], groups4[g4_first][0] as u16,
        "集4 首顶点=组{g4_first} 首员（带下标==id 零跳带）"
    );
    assert_ne!(map.node_of_vertex[off4], g4_first as u16, "非恒等域在档");
    assert!(map.multi_group_vertices > 0, "多骨组顶点在档（审计面）");
    let skinned = war3::render::skin_vertex(v0, map.node_of_vertex[0], &w1);
    assert_eq!(skinned.len(), 3);
    // 全集不变式：sum(MTGC)==MATS 数（33 集；语料普查 54/54 的库内侧）。
    for (gi, gs) in model.geosets.iter().enumerate() {
        assert!(gs.matrix_groups().is_some(), "集{gi} 组表自洽（sum==MATS）");
    }
}
