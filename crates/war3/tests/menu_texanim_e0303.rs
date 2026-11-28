//! E-0303 契约 11（TXAN 纹理动画矩阵消费端）＋连带二（层 `+0x24`＝纹理动画号／`+0x28`＝UV 集号读法勘正）验收
//! （菜单 M2 写码窗·刀②，2026-11-28；纯消费零新取证）。
//!
//! 证据契约＝`docs/evidence/e0303.md`「落码契约（第 62 轮更新）」第 11 条与「可直接落码清单（第 62 轮）」；事实㉕㊲㊹。
//! 预期值全部由本套件**直接解析在档摘要**（引擎真实字节执行读数；不手抄）：
//! - `evidence/summaries/e0303-txan-emu.txt` L 节 15 条：`MainMenu3d` TXAN0／TXAN1、`MainMenu3D_exp` TXAN0 各 5 个全局钟时刻的
//!   12 浮点矩阵（矩阵环 `FUN_6f77c730`→装载链→GL `glLoadMatrixf`）＋四角 UV 作用读数；K 节：带纹理动画的 3 层、其余 6 模型零条。
//! - `evidence/summaries/e0303-kmta-emu.txt` F 节：TXAN 的 KTAT 键（解析侧对账）。
//!
//! 连带二（E-0303 事实㊲：装载期 `FUN_6f13ca00@0x6f13caf0` 把层 `+0x24` 写进趟记录 `+0xc`＝纹理动画号、`@0x6f13cb3d` 把层 `+0x28`
//! 写进 `+0x14`＝UV 集号）：`ModelMesh::build`／`build_menu_pass_table` 改读层 `+0x28`——`MainMenu3d` 几何集 27 的顶点 UV 取
//! UVAS[0] 实值（旧读法把层 27 的纹理动画号 1 当 UV 集号、当越界拒绝 ⇒ UV 落 (0,0)），越界拒绝计数全 0。
//!
//! 合成例与 WARP 接线＝契约文字的直接推论（非引擎读数）。语料缺席=skip-with-reason 早退；语料在场时开档／解析失败硬红。

use std::path::Path;

use war3::model::{
    BoneNode, FlipbookKey, FlipbookTrack, GenObject, Geoset, KeyFrameF32, KeyTrackF32, Material,
    MaterialLayer, MdlxModel, Sequence, Texture, TextureAnimation,
};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::anima::{
    apply_texanim, resolve_vertex_nodes, texanim_matrix, texanim_ranges, SeqTime, Skeleton,
    VertexNodeMap,
};
use war3::render::drawpass::build_menu_pass_table;
use war3::render::model3d::{Model3dRenderer, ModelMesh, SceneCamera, TexturePayload};
use war3::render::wgpu;
use war3::render::LayerAnimTable;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const SUMMARY_TXAN: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0303-txan-emu.txt"
);
const SUMMARY_KMTA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0303-kmta-emu.txt"
);
const GSEQ_NONE: u32 = 0xffff_ffff;

/// (模型名, 档, 档内路径, 档内字节数)。
type ModelRow = (&'static str, &'static str, &'static str, usize);
const MAINMENU: ModelRow = (
    "MainMenu3d",
    "war3.mpq",
    "UI\\Glues\\MainMenu\\MainMenu3d\\MainMenu3d.mdx",
    2_142_419,
);
const EXP: ModelRow = (
    "MainMenu3D_exp",
    "War3x.mpq",
    "UI\\Glues\\MainMenu\\MainMenu3D_exp\\MainMenu3D_exp.mdx",
    798_240,
);
const TOPLEFT: ModelRow = (
    "TopLeftPanel",
    "War3x.mpq",
    "UI\\Glues\\SpriteLayers\\Expansion\\TopLeftPanel-Expansion.mdx",
    360_016,
);
const TOPRIGHT: ModelRow = (
    "TopRightPanel",
    "War3Patch.mpq",
    "UI\\Glues\\SpriteLayers\\Expansion\\TopRightPanel-Expansion.mdx",
    339_976,
);

/// 语料装载：只有 MPQ 缺席才 skip；开档／提取／解析失败硬红。
fn load(row: ModelRow) -> Option<MdlxModel> {
    let (name, archive, inner, bytes) = row;
    let path = Path::new(INSTALL).join(archive);
    if !path.exists() {
        eprintln!("skip-with-reason: corpus missing: {}", path.display());
        return None;
    }
    let crypt = CryptTable::new();
    let mut arch = Archive::open(&path).unwrap_or_else(|e| panic!("{name}: {archive} open {e:?}"));
    let data = arch
        .read_file(&crypt, inner.as_bytes())
        .unwrap_or_else(|e| panic!("{name}: {inner} extract {e:?}"));
    assert_eq!(data.len(), bytes, "{name} 档内字节数");
    Some(war3::model::parse(&data).unwrap_or_else(|e| panic!("{name}: {inner} parse {e}")))
}

fn summary(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("在档摘要读入失败 {path}: {e}"))
}

/// 引擎 float32 中间量的对拍容差（摘要建议 rel/abs 1e-5；摘要按 6 位有效数字打印）。
fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1e-5 * (1.0 + a.abs().max(b.abs()))
}

fn closev(a: &[f32], b: &[f32]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| close(*x, *y))
}

fn parse_list(s: &str) -> Vec<f32> {
    s.split(|c: char| c == '[' || c == ']' || c == '(' || c == ')')
        .flat_map(|x| x.split(','))
        .map(str::trim)
        .filter(|x| !x.is_empty())
        .map(|x| x.parse::<f32>().expect("浮点"))
        .collect()
}

fn sequences_of(m: &MdlxModel) -> Vec<(u32, u32)> {
    m.sequences.iter().map(|s| s.interval).collect()
}

/// L 节的一行：`(模型名, TXAN 下标, 全局钟, 12 浮点矩阵, 四角 [(s,t),(s',t')]×4)`。
struct LRow {
    model: &'static str,
    tx: usize,
    time: i64,
    mat: [f32; 12],
    corners: Vec<([f32; 2], [f32; 2])>,
}

fn parse_l_section(text: &str) -> Vec<LRow> {
    let lines = text
        .lines()
        .map(str::trim)
        .skip_while(|l| !l.starts_with("L. 验收向量"));
    let mut body: Vec<&str> = lines.collect();
    // 节尾「-- 断言」之后的行不属于本节。
    if let Some(end) = body.iter().position(|l| l.starts_with("--")) {
        body.truncate(end);
    }
    assert!(
        body.iter().any(|l| l.starts_with("[PASS] 15 条向量")),
        "L 节 PASS 行（15 条向量）"
    );
    let mut rows = Vec::new();
    let mut i = 0usize;
    while i < body.len() {
        let t = body[i];
        if !t.contains("全局钟 t=") {
            i += 1;
            continue;
        }
        let mut it = t.split_whitespace();
        let model = match it.next().unwrap() {
            "MainMenu3d" => "MainMenu3d",
            "MainMenu3D_exp" => "MainMenu3D_exp",
            other => panic!("L 节模型名 {other}"),
        };
        let tx: usize = it
            .next()
            .unwrap()
            .trim_start_matches("TXAN")
            .parse()
            .expect("TXAN 下标");
        let time: i64 = t
            .split("全局钟 t=")
            .nth(1)
            .unwrap()
            .split_whitespace()
            .next()
            .unwrap()
            .parse()
            .unwrap();
        let mat = parse_list(t.split("M3×4=[").nth(1).unwrap().split(']').next().unwrap());
        let mat: [f32; 12] = mat.try_into().expect("12 浮点");
        let uv = body
            .get(i + 1)
            .filter(|l| l.starts_with("UV 作用"))
            .unwrap_or_else(|| panic!("t={time} 缺 UV 作用行"));
        let corners: Vec<([f32; 2], [f32; 2])> = uv
            .split("取 x,y）")
            .nth(1)
            .unwrap()
            .trim_start_matches('：')
            .split_whitespace()
            .map(|tok| {
                let (a, b) = tok.split_once("→").unwrap();
                let a: Vec<f32> = parse_list(a);
                let b: Vec<f32> = parse_list(b);
                ([a[0], a[1]], [b[0], b[1]])
            })
            .collect();
        assert_eq!(corners.len(), 4, "四角");
        rows.push(LRow {
            model,
            tx,
            time,
            mat,
            corners,
        });
        i += 2;
    }
    rows
}

// ─────────────────────────
// 合成模型小工具
// ─────────────────────────

fn tex(path: &str, replaceable: u32) -> Texture {
    Texture {
        replaceable,
        path: path.into(),
        flags: 3,
    }
}

fn layer(texture_id: u32, tex_anim: u32, uv_set: u32, shading: u32) -> MaterialLayer {
    MaterialLayer {
        filter_mode: 0,
        shading_flags: shading,
        texture_id,
        uv_slot: tex_anim,
        alpha_u32: uv_set,
        alpha_f32: 1.0,
        flipbook: None,
        alpha_track: None,
    }
}

fn seq(interval: (u32, u32)) -> Sequence {
    Sequence {
        name: "Stand".into(),
        interval,
        move_speed: 0.0,
        non_looping: 0,
        rarity: 0.0,
        sync_point: 0,
        extent: 0.0,
        bounds_min: [0.0; 3],
        bounds_max: [0.0; 3],
    }
}

/// `materials` 每材质一几何集（全覆盖四边形，材质号＝下标）；`uv`＝四顶点 UV。
fn model_of(materials: Vec<Material>, sequences: Vec<Sequence>, uv: [[f32; 2]; 4]) -> MdlxModel {
    let mut m = MdlxModel::default();
    m.sequences = sequences;
    for (mi, mat) in materials.into_iter().enumerate() {
        let mut gs = Geoset::default();
        gs.positions = vec![
            [-100.0, 0.0, -100.0],
            [100.0, 0.0, -100.0],
            [100.0, 0.0, 100.0],
            [-100.0, 0.0, 100.0],
        ];
        gs.indices = vec![0, 1, 2, 0, 2, 3];
        gs.primitive_types = vec![4];
        gs.primitive_counts = vec![6];
        gs.uv_sets.push(uv.to_vec());
        gs.matrix_indices = vec![0; 4];
        gs.matrix_group_counts = vec![1];
        gs.matrix_nodes = vec![0];
        gs.tail.0[0] = mi as u32;
        m.geosets.push(gs);
        m.materials.push(mat);
    }
    m
}

fn mat(layers: Vec<MaterialLayer>) -> Material {
    Material {
        priority: 0,
        flags1: 0,
        layers,
    }
}

/// 纯平移纹理动画：KTAT 阶跃轨（非全局）`keys`。
fn ktat_anim(keys: &[(u32, [f32; 3])]) -> TextureAnimation {
    TextureAnimation {
        rotation: None,
        scale: None,
        translation: Some(KeyTrackF32 {
            line_type: 0,
            global_seq_id: GSEQ_NONE,
            frames: keys
                .iter()
                .map(|&(time, v)| KeyFrameF32 {
                    time,
                    values: v.to_vec(),
                    tangents: Vec::new(),
                })
                .collect(),
        }),
    }
}

// ═════════════════════════
// 解析侧对账（kmta-emu F 节／txan-emu K 节）
// ═════════════════════════

/// K 节：带纹理动画的层共 3 层（`MainMenu3d` 层 3／27＝cloudstile2.blp、`_exp` 层 12＝SKY2.blp），纹理动画号 0／1／0，
/// UV 集号 0，TEXS 旗标 3；其余模型 TXAN 0 条。F 节：KTAT 键逐值同摘要。
#[test]
fn k_section_layers_and_f_section_keys() {
    let Some(menu) = load(MAINMENU) else {
        return;
    };
    let Some(exp) = load(EXP) else {
        return;
    };
    let text = summary(SUMMARY_TXAN);
    // 「层3：滤色=4 旗标=0xa1 纹理=3(Textures\cloudstile2.blp，TEXS 旗标=0x3) 纹理动画号=0 UV 集号=0 KMTF=无 ⇒ 材质[3]←几何集[13]」
    let mut rows: Vec<(&str, usize, u32, u32, usize, usize)> = Vec::new();
    let mut model = "";
    let mut tx_counts: Vec<(&str, usize)> = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        if t.contains("生效档=") && t.contains("TXAN") {
            model = t.split_whitespace().next().unwrap();
            let n: usize = t
                .split("TXAN ")
                .nth(1)
                .unwrap()
                .split(" 条")
                .next()
                .unwrap()
                .parse()
                .unwrap();
            tx_counts.push((model, n));
        } else if t.starts_with("层") && t.contains("纹理动画号=") {
            let li: usize = t
                .split('层')
                .nth(1)
                .unwrap()
                .split('：')
                .next()
                .unwrap()
                .parse()
                .unwrap();
            let aid: u32 = t
                .split("纹理动画号=")
                .nth(1)
                .unwrap()
                .split_whitespace()
                .next()
                .unwrap()
                .parse()
                .unwrap();
            let uv: u32 = t
                .split("UV 集号=")
                .nth(1)
                .unwrap()
                .split_whitespace()
                .next()
                .unwrap()
                .parse()
                .unwrap();
            let mat: usize = t
                .split("材质[")
                .nth(1)
                .unwrap()
                .split(']')
                .next()
                .unwrap()
                .parse()
                .unwrap();
            let gs: usize = t
                .split("几何集[")
                .nth(1)
                .unwrap()
                .split(']')
                .next()
                .unwrap()
                .parse()
                .unwrap();
            let flags: u32 = u32::from_str_radix(
                t.split("TEXS 旗标=0x")
                    .nth(1)
                    .unwrap()
                    .split(')')
                    .next()
                    .unwrap(),
                16,
            )
            .unwrap();
            assert_eq!(flags, 3, "三张生效贴图 TEXS 旗标皆 3（双轴 wrap）");
            rows.push((model, li, aid, uv, mat, gs));
        }
    }
    assert_eq!(tx_counts.len(), 8, "K 节 8 模型");
    assert_eq!(
        tx_counts
            .iter()
            .filter(|&&(_, n)| n > 0)
            .collect::<Vec<_>>(),
        vec![&("MainMenu3d", 2usize), &("MainMenu3D_exp", 1)],
        "带 TXAN 的模型"
    );
    assert_eq!(
        (menu.texture_animations.len(), exp.texture_animations.len()),
        (2, 1)
    );
    assert_eq!(rows.len(), 3, "K 节：带纹理动画的层共 3 层");
    for (model, li, aid, uv, mat, gs) in &rows {
        let m = if *model == "MainMenu3d" { &menu } else { &exp };
        let layers: Vec<&MaterialLayer> =
            m.materials.iter().flat_map(|x| x.layers.iter()).collect();
        let l = layers[*li];
        assert_eq!(l.field_24(), *aid, "{model} 层{li} 层 +0x24＝纹理动画号");
        assert_eq!(l.uv_set_id(), *uv, "{model} 层{li} 层 +0x28＝UV 集号");
        assert_eq!(l.tex_anim_id(), *aid, "tex_anim_id 访问器");
        assert!(l.flipbook.is_none(), "{model} 层{li} KMTF=无");
        assert_eq!(m.geosets[*gs].material_index() as usize, *mat);
        assert_eq!(
            m.materials[*mat].layers.len(),
            1,
            "{model} 材质[{mat}] 单层"
        );
        assert_eq!(m.materials[*mat].layers[0].field_24(), *aid);
        // 三条轨皆只有 KTAT（L 节标题段）。
        let anim = &m.texture_animations[*aid as usize];
        assert!(
            anim.rotation.is_none() && anim.scale.is_none(),
            "{model} TXAN{aid} 仅 KTAT"
        );
        assert!(anim.translation.is_some());
    }

    // F 节（kmta-emu）：「MainMenu3d KTAT 键：0:(0,0,0) 144967:(-3.99503,0.00138425,-10.218)」
    let kmta = summary(SUMMARY_KMTA);
    let mut checked = 0usize;
    for t in kmta.lines().map(str::trim) {
        if let Some(rest) = t.strip_prefix("MainMenu3d KTAT 键：") {
            let ktat = menu.texture_animations[checked]
                .translation
                .as_ref()
                .expect("KTAT 在");
            for tok in rest.split_whitespace() {
                let (time, v) = tok.split_once(':').unwrap();
                let k = ktat
                    .frames
                    .iter()
                    .find(|f| f.time == time.parse::<u32>().unwrap())
                    .expect("键在");
                assert!(
                    closev(&k.values, &parse_list(v)),
                    "MainMenu3d TXAN{checked} 键 {time}"
                );
            }
            checked += 1;
        }
        if let Some(rest) = t.strip_prefix("MainMenu3D_exp KTAT 键：") {
            let ktat = exp.texture_animations[0]
                .translation
                .as_ref()
                .expect("_exp KTAT 在");
            for tok in rest.split_whitespace() {
                let (time, v) = tok.split_once(':').unwrap();
                let k = ktat
                    .frames
                    .iter()
                    .find(|f| f.time == time.parse::<u32>().unwrap())
                    .expect("键在");
                assert!(closev(&k.values, &parse_list(v)), "_exp TXAN0 键 {time}");
            }
            checked += 100;
        }
    }
    assert_eq!(checked, 102, "F 节三条 KTAT 键列");
}

// ═════════════════════════
// L 节 15 条
// ═════════════════════════

/// 某模型某 TXAN 在全局钟 `time` 的采样上下文（全局序列累加钟＝time mod 该轨时长；三条轨皆全局）。
fn ctx_at(m: &MdlxModel, g: usize, time: i64) -> (Vec<u32>, Vec<u32>, i64) {
    let durs: Vec<u32> = m.global_sequences.clone();
    assert!(g < durs.len() && durs[g] > 0, "全局序列 {g} 时长");
    let mut times = vec![0u32; durs.len()];
    times[g] = (time % i64::from(durs[g])) as u32;
    let seq_len = m.sequences[0].interval.1.saturating_sub(1);
    let t_abs = time.min(i64::from(seq_len));
    (durs, times, t_abs)
}

fn ktat_gseq(anim: &TextureAnimation) -> usize {
    anim.translation.as_ref().expect("KTAT").global_seq_id as usize
}

/// L 节 15 条：矩阵环 `FUN_6f77c730` 的 12 浮点矩阵与四角 UV 作用（`glTexCoordPointer(2)`×展开阵）逐值相同——
/// 直接调采样核与经装载链（`ModelMesh::build`→`LayerAnimTable::uv_matrix`）两路都对。
#[test]
fn l_section_15_vectors() {
    let Some(menu) = load(MAINMENU) else {
        return;
    };
    let Some(exp) = load(EXP) else {
        return;
    };
    let rows = parse_l_section(&summary(SUMMARY_TXAN));
    assert_eq!(rows.len(), 15, "L 节 15 条");
    let meshes: [(&str, ModelMesh); 2] = [
        ("MainMenu3d", ModelMesh::build_menu(&menu)),
        ("MainMenu3D_exp", ModelMesh::build_menu(&exp)),
    ];
    for row in &rows {
        let m = if row.model == "MainMenu3d" {
            &menu
        } else {
            &exp
        };
        let sequences = sequences_of(m);
        let anim: &TextureAnimation = &m.texture_animations[row.tx];
        let ranges = texanim_ranges(anim, &sequences);
        let (durs, times, t_abs) = ctx_at(m, ktat_gseq(anim), row.time);
        let ctx = SeqTime {
            seq: 0,
            t_abs,
            global_durs: &durs,
            global_times: &times,
        };
        let got = texanim_matrix(anim, &ranges, &sequences, &ctx);
        assert!(
            closev(&got, &row.mat),
            "{} TXAN{} t={}：{:?} vs 引擎 {:?}",
            row.model,
            row.tx,
            row.time,
            got,
            row.mat
        );
        for (uv, want) in &row.corners {
            let out = apply_texanim(&got, *uv);
            assert!(
                close(out[0], want[0]) && close(out[1], want[1]),
                "{} TXAN{} t={}：UV {:?} ⇒ {:?} vs 引擎 {:?}",
                row.model,
                row.tx,
                row.time,
                uv,
                out,
                want
            );
        }
        // 经装载链：使用该纹理动画的层所在部件。
        let mesh = &meshes[usize::from(row.model != "MainMenu3d")].1;
        let g = ktat_gseq(anim);
        let (durs2, times2, t_abs2) = ctx_at(m, g, row.time);
        let ctx2 = SeqTime {
            seq: 0,
            t_abs: t_abs2,
            global_durs: &durs2,
            global_times: &times2,
        };
        let parts: Vec<usize> = (0..mesh.parts.len())
            .filter(|&p| {
                let mi = mesh.part_geoset[p] as usize;
                let l = &m.materials[m.geosets[mi].material_index() as usize].layers[0];
                l.tex_anim_id() as usize == row.tx
            })
            .collect();
        assert!(!parts.is_empty(), "{} TXAN{} 的使用部件", row.model, row.tx);
        for p in parts {
            let via = mesh
                .layer_anim
                .uv_matrix(p, &ctx2)
                .unwrap_or_else(|| panic!("{} 部件 {p} 应取矩阵", row.model));
            assert!(
                closev(&via, &row.mat),
                "{} 部件 {p} t={}",
                row.model,
                row.time
            );
        }
    }
}

// ═════════════════════════
// 连带二：层 +0x28＝UV 集号
// ═════════════════════════

/// `MainMenu3d` 层 27＝纹理动画号 1、UV 集号 0（K 节）：几何集 27 的顶点 UV 取 UVAS[0] 实值（旧读法把它当越界 UV 集
/// 拒绝、UV 落 (0,0)——E-0274 所记「原版数据怪癖」即此误读，见 E-0303 事实㊲㊹）；越界拒绝计数全 0；趟面同口径。
#[test]
fn uv_set_id_read_from_plus_28() {
    let mut ran = 0usize;
    for (row, gs_index, tex_anim_of_layer) in [
        (MAINMENU, 27usize, 1u32),
        (EXP, 14, 0),
        (TOPLEFT, 0, GSEQ_NONE),
        (TOPRIGHT, 0, GSEQ_NONE),
    ] {
        let Some(m) = load(row) else {
            continue;
        };
        ran += 1;
        let mesh = ModelMesh::build(&m);
        assert_eq!(mesh.uv_slot_rejected, 0, "{} 越界拒绝计数", row.0);
        let gs = &m.geosets[gs_index];
        let layer = &m.materials[gs.material_index() as usize].layers[0];
        assert_eq!(layer.uv_set_id(), 0, "{} gs{gs_index} 层 UV 集号", row.0);
        if tex_anim_of_layer != GSEQ_NONE {
            assert_eq!(
                layer.field_24(),
                tex_anim_of_layer,
                "{} gs{gs_index} 层纹理动画号",
                row.0
            );
        }
        let part = mesh
            .part_geoset
            .iter()
            .position(|&g| g == gs_index as u32)
            .unwrap();
        assert!(part < mesh.parts.len(), "{} gs{gs_index} 部件序", row.0);
        // 顶点序＝非空几何集声明序串接。
        let vbase: usize = m.geosets[..gs_index]
            .iter()
            .filter(|g| !g.positions.is_empty() && !g.indices.is_empty())
            .map(|g| g.positions.len())
            .sum();
        let uv0 = &gs.uv_sets[0];
        for (i, want) in uv0.iter().enumerate() {
            let v = mesh.vertices[vbase + i];
            assert_eq!(
                [v[3], v[4]],
                *want,
                "{} gs{gs_index} 顶点 {i} UV＝UVAS[0]",
                row.0
            );
        }
        let table = build_menu_pass_table(&m);
        assert_eq!(table.uv_slot_rejected, 0, "{} 趟面越界拒绝计数", row.0);
        assert_eq!(
            table.passes.len(),
            table.segments.len(),
            "{} 每几何集一趟",
            row.0
        );
        assert!(
            table.passes.iter().all(|p| p.uv_a == 0),
            "{} 趟面 uv_a＝0",
            row.0
        );
    }
    assert!(ran > 0 || Path::new(INSTALL).join("war3.mpq").exists());
    if ran == 0 {
        eprintln!("skip-with-reason: 全部语料缺席");
    }
}

// ═════════════════════════
// 合成例（契约 11 消费侧条件的直接推论）
// ═════════════════════════

const UV01: [[f32; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.1]];

/// 消费侧条件（事实㊴㊵㊹）：层纹理动画号≠−1、贴图在、UV 集号≠−1、旗标无 bit1 ⇒ 该层取矩阵；其余恒等（`None`）。
#[test]
fn synthetic_layer_conditions() {
    let anims = vec![
        ktat_anim(&[(0, [0.0, 0.0, 0.0]), (500, [-0.5, 0.25, 0.0])]),
        ktat_anim(&[(0, [1.0, 2.0, 0.0])]),
    ];
    let mut m = model_of(
        vec![
            // 0：生效（纹理动画 0、UV 集 0、旗标 0）。
            mat(vec![layer(0, 0, 0, 0)]),
            // 1：纹理动画号 −1 ⇒ 恒等。
            mat(vec![layer(0, GSEQ_NONE, 0, 0)]),
            // 2：纹理动画号越界（2 ≥ TXAN 条数）⇒ 恒等。
            mat(vec![layer(0, 2, 0, 0)]),
            // 3：贴图 replaceable≠0（贴图不在）⇒ 恒等。
            mat(vec![layer(1, 0, 0, 0)]),
            // 4：UV 集号 −1 ⇒ 恒等。
            mat(vec![layer(0, 0, GSEQ_NONE, 0)]),
            // 5：旗标 bit1 ⇒ 恒等。
            mat(vec![layer(0, 0, 0, 0x2)]),
            // 6：旗标其它位（0x10）不碍 ⇒ 取矩阵（纹理动画 1）。
            mat(vec![layer(0, 1, 0, 0x10)]),
        ],
        vec![seq((0, 1000))],
        UV01,
    );
    m.textures = vec![tex("syn_a.blp", 0), tex("syn_b.blp", 7)];
    m.texture_animations = anims;
    let mesh = ModelMesh::build_menu(&m);
    assert!(mesh.layer_anim.has_texanim());
    let empty: Vec<u32> = Vec::new();
    for (t, u0, v0, u6) in [
        (0i64, 0.0f32, 0.0f32, 1.0f32),
        (250, 0.0, 0.0, 1.0),
        (500, -0.5, 0.25, 1.0),
        (999, -0.5, 0.25, 1.0),
    ] {
        let ctx = SeqTime {
            seq: 0,
            t_abs: t,
            global_durs: &empty,
            global_times: &empty,
        };
        for p in [1usize, 2, 3, 4, 5] {
            assert!(
                mesh.layer_anim.uv_matrix(p, &ctx).is_none(),
                "部件 {p} t={t} 恒等"
            );
        }
        let m0 = mesh.layer_anim.uv_matrix(0, &ctx).expect("部件 0 取矩阵");
        assert_eq!(
            [m0[0], m0[1], m0[2], m0[3], m0[4], m0[5], m0[6], m0[7], m0[8]],
            [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]
        );
        assert_eq!(
            [m0[9], m0[10], m0[11]],
            [u0, v0, 0.0],
            "部件 0 t={t} 平移行"
        );
        let m6 = mesh.layer_anim.uv_matrix(6, &ctx).expect("部件 6 取矩阵");
        assert_eq!(
            [m6[9], m6[10], m6[11]],
            [u6, 2.0, 0.0],
            "部件 6 t={t} 平移行"
        );
        // 作用式：(s', t') = (s·m0 + t·m3 + m9, s·m1 + t·m4 + m10)
        let out = apply_texanim(&m0, [0.25, 0.75]);
        assert_eq!(out, [0.25 + u0, 0.75 + v0]);
    }
}

// ═════════════════════════
// 边界守卫：层动画只接菜单路径
// ═════════════════════════

/// 契约适用面＝菜单渲染路径（E-0303 契约 10、11；任务记录「证据契约」第 3 条）：对局实体路径
/// （`entity_render`／`game_frame` 走 [`ModelMesh::build`]）不接翻页与纹理平移——通用构造的层动画表恒为
/// 空表、纹理表不含翻页候选贴图；只有菜单构造 [`ModelMesh::build_menu`] 建表并登记候选贴图（只追加，静态槽号不变）。
#[test]
fn generic_build_keeps_entity_path_off_layer_anim() {
    let flip = FlipbookTrack {
        global_seq_id: GSEQ_NONE,
        keys: vec![
            FlipbookKey { time: 0, value: 1 },
            FlipbookKey {
                time: 500,
                value: 2,
            },
        ],
    };
    let mut m = model_of(
        vec![
            // 0：KMTF 翻页层（静态纹理 1；500 ms 起纹理 2）＋纹理动画 0。
            mat(vec![MaterialLayer {
                flipbook: Some(flip),
                alpha_track: None,
                ..layer(1, 0, 0, 0)
            }]),
            // 1：静态层（纹理 0）。
            mat(vec![layer(0, GSEQ_NONE, 0, 0)]),
        ],
        vec![seq((0, 1000))],
        UV01,
    );
    m.textures = vec![
        tex("static_a.blp", 0),
        tex("flip_b.blp", 0),
        tex("flip_c.blp", 0),
    ];
    m.texture_animations = vec![ktat_anim(&[(0, [0.0, 0.0, 0.0]), (500, [-0.5, 0.0, 0.0])])];

    let generic = ModelMesh::build(&m);
    assert_eq!(
        generic.layer_anim,
        LayerAnimTable::default(),
        "通用构造：层动画表恒为空表"
    );
    assert!(!generic.layer_anim.flipbook_enabled());
    assert!(!generic.layer_anim.has_texanim());
    assert_eq!(
        generic.texture_paths,
        vec!["flip_b.blp".to_string(), "static_a.blp".to_string()],
        "通用构造：纹理表只有层 0 静态贴图"
    );

    let menu = ModelMesh::build_menu(&m);
    assert!(menu.layer_anim.flipbook_enabled());
    assert!(menu.layer_anim.has_texanim());
    assert_eq!(
        menu.texture_paths,
        vec![
            "flip_b.blp".to_string(),
            "static_a.blp".to_string(),
            "flip_c.blp".to_string()
        ],
        "菜单构造：翻页候选贴图只追加"
    );
    // 除层动画表与纹理表追加项外，两种构造逐字段相同。
    assert_eq!(menu.vertices, generic.vertices);
    assert_eq!(menu.indices, generic.indices);
    assert_eq!(menu.part_geoset, generic.part_geoset);
    assert_eq!(menu.part_vertex_range, generic.part_vertex_range);
    assert_eq!(menu.uv_slot_rejected, generic.uv_slot_rejected);
    assert_eq!(
        menu.parts
            .iter()
            .map(|p| p.texture_slot)
            .collect::<Vec<_>>(),
        generic
            .parts
            .iter()
            .map(|p| p.texture_slot)
            .collect::<Vec<_>>(),
        "静态纹理槽号不变"
    );
}

// ═════════════════════════
// WARP 接线：无骨架／有骨架模型逐帧 UV 平移
// ═════════════════════════

const SIZE: u32 = 32;
const RED: [u8; 3] = [200, 0, 0];
const GREEN: [u8; 3] = [0, 200, 0];

fn warp_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = war3::render::headless_instance();
    match war3::render::pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::None,
        force_fallback_adapter: true,
        compatible_surface: None,
        apply_limit_buckets: false,
    })) {
        Ok(adapter) => {
            let (device, queue) = war3::render::pollster::block_on(
                adapter.request_device(&wgpu::DeviceDescriptor::default()),
            )
            .expect("request_device");
            Some((device, queue))
        }
        Err(e) => {
            eprintln!("SKIP_ENV: menu_texanim_e0303 WARP 测试空转绿——适配器不可得（{e:?}）");
            None
        }
    }
}

fn target(device: &wgpu::Device) -> (wgpu::TextureView, wgpu::TextureView) {
    let extent = wgpu::Extent3d {
        width: SIZE,
        height: SIZE,
        depth_or_array_layers: 1,
    };
    let color = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("texanim-target"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let depth = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("texanim-depth"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth24Plus,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    (
        color.create_view(&wgpu::TextureViewDescriptor::default()),
        depth.create_view(&wgpu::TextureViewDescriptor::default()),
    )
}

/// 清屏（蓝）→模型绘制→回读中心像素。
fn center_pixel(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Model3dRenderer,
    view: &wgpu::TextureView,
    depth: &wgpu::TextureView,
) -> [u8; 4] {
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("texanim-enc"),
    });
    {
        let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("texanim-clear"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.0,
                        g: 0.0,
                        b: 1.0,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
    }
    renderer.render(&mut encoder, view, depth);
    let padded = (SIZE * 4).next_multiple_of(256);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("texanim-readback"),
        size: u64::from(padded * SIZE),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: view.texture(),
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: None,
            },
        },
        wgpu::Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(Some(encoder.finish()));
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| {});
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .expect("poll");
    let data = slice.get_mapped_range().expect("map");
    let start = (SIZE / 2) as usize * padded as usize + (SIZE / 2) as usize * 4;
    let px = [
        data[start],
        data[start + 1],
        data[start + 2],
        data[start + 3],
    ];
    drop(data);
    readback.unmap();
    px
}

fn assert_tint(px: [u8; 4], want: [u8; 3], label: &str) {
    assert_eq!(px[3], 255, "{label} alpha");
    for c in 0..3 {
        assert!(
            (i32::from(px[c]) - i32::from(want[c])).abs() <= 12,
            "{label}：中心像素 {:?} vs 贴图主色 {want:?}",
            &px[..3]
        );
    }
}

/// 四边形 UV 取 u∈[0,0.5]（只覆盖 2×1 贴图的左半＝红）；KTAT 阶跃轨 t=500 起平移 (−0.5,0,0) ⇒ 中心像素红→绿
/// （u'=−0.25 经 Repeat wrap 取右半＝绿）。无骨架（`animate` 的骨架支提前返回）与有骨架两路都验：逐帧 UV 纹理矩阵
/// 不挂在提前返回之后；t<500 的帧不写纹理矩阵（恒等）。
#[test]
fn warp_renderer_applies_uv_matrix_per_frame() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let mut m = model_of(
        vec![mat(vec![layer(0, 0, 0, 0)])],
        vec![seq((0, 1000))],
        [[0.0, 0.0], [0.5, 0.0], [0.5, 1.0], [0.0, 1.0]],
    );
    m.textures = vec![tex("half_red_green.blp", 0)];
    m.texture_animations = vec![ktat_anim(&[(0, [0.0, 0.0, 0.0]), (500, [-0.5, 0.0, 0.0])])];
    // 骨架：单骨、零轨（恒等姿态）。
    m.bones.push(BoneNode {
        node: GenObject {
            name: "Bone_root".into(),
            object_id: 0,
            parent_id: GSEQ_NONE,
            flags: 0,
            translation: None,
            rotation: None,
            scale: None,
        },
        tail: [GSEQ_NONE; 2],
    });
    let mesh = ModelMesh::build_menu(&m);
    assert!(mesh.layer_anim.has_texanim());
    let camera = SceneCamera {
        eye: [0.0, -120.0, 0.0],
        at: [0.0, 0.0, 0.0],
        fov: 0.9,
        near: 1.0,
        far: 35000.0,
    };
    // 2×1：左半红、右半绿。
    let textures = [TexturePayload {
        width: 2,
        height: 1,
        rgba: vec![
            RED[0], RED[1], RED[2], 255, GREEN[0], GREEN[1], GREEN[2], 255,
        ],
    }];
    let empty: Vec<u32> = Vec::new();
    for with_skeleton in [false, true] {
        let (skeleton, vertex_nodes) = if with_skeleton {
            let sk = Skeleton::build(&m);
            let vn = resolve_vertex_nodes(&m, &sk).expect("组链解析");
            (Some(sk), vn)
        } else {
            (None, VertexNodeMap::default())
        };
        let mut r = Model3dRenderer::with_menu_skeleton(
            &device,
            &queue,
            wgpu::TextureFormat::Rgba8Unorm,
            &mesh,
            &camera,
            &textures,
            skeleton,
            vertex_nodes,
        );
        assert_eq!(r.has_skeleton(), with_skeleton);
        let (view, depth) = target(&device);
        for (frame_ms, want, label) in [
            (0i64, RED, "t=0 恒等"),
            (250, RED, "t=250 恒等"),
            (499, RED, "t=499 恒等"),
            (500, GREEN, "t=500 平移 −0.5"),
            (999, GREEN, "t=999 平移 −0.5"),
            (300, RED, "时刻回退 t=300 恒等"),
        ] {
            r.render_animated_in_sequence(frame_ms, &empty);
            let px = center_pixel(&device, &queue, &r, &view, &depth);
            assert_tint(px, want, &format!("骨架={with_skeleton} {label}"));
        }
    }
}
