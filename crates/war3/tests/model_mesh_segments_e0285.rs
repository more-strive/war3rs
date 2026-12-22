//! E-0285 消费刀验收：`ModelMesh::build` 真实提交路径段表消费
//! （勘正旧 PTYP=4 条带滑窗展开工程承载）。
//!
//! 证据契约（写码前置）：
//! - **段表单一源**：`ModelMesh::build` 经
//!   [`war3::render::drawpass::geoset_segments`] 消费 E-0285e 定谳链
//!   （PTYP→mode 跳转表 FUN_6f13c200+模合并 FUN_6f13b940+G1/G2 构建断言）。
//! - **PTYP4→mode3→GL_TRIANGLES**：每三索引一三角（floor(n/3)，不完整尾
//!   三角不画=GL 语义）；**旧条带展开产 3(n−2) 索引非原版契约**——本测
//!   以真档锚证词数=Σgs.indices.len()（无展开放大）。
//! - **STRIP/FAN GL 规范分解**：mode4 三角 j=(j,j+1,j+2) 奇数绕序翻转
//!   (j+1,j,j+2)；mode5=(0,j,j+1)。
//! - **POINTS/LINES/LINE_STRIP 无三角形等价**：计数跳过
//!   （`line_prim_segments` 结构化承载）。
//! - **uv 槽选择（E-0274 事实⑤⑦；2026-11-20 消费勘误）**：层 uvSlot
//!   0xffffffff=无指定→**缺省首 UVAS 集**（非「无流→UV[0,0]」——语料
//!   机械矛盾定谳，详 e0274.md 勘误段）；越界拒绝+计数（MainMenu3d
//!   g27=1 怪癖锚）；有效槽=选对应 UVAS 集。

mod common;

use std::path::Path;

use war3::model::{Geoset, Material, MaterialLayer, MdlxModel};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::ModelMesh;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// 菜单 8 模型真档锚（E-0274 摘要表；与 drawpass_e0274 同源）。
const MENU8: &[(&str, &str, usize, &str)] = &[
    (
        "war3.mpq",
        "UI\\Glues\\MainMenu\\MainMenu3d\\MainMenu3d.mdx",
        2_142_419,
        "cc2f5bc76ce3d0d4",
    ),
    (
        "War3x.mpq",
        "UI\\Glues\\MainMenu\\MainMenu3D_exp\\MainMenu3D_exp.mdx",
        798_240,
        "d974d4863220d6ef",
    ),
    (
        "War3x.mpq",
        "UI\\Glues\\SpriteLayers\\TopLeftPanel.mdx",
        344_228,
        "14ffa1f215517d1a",
    ),
    (
        "War3x.mpq",
        "UI\\Glues\\SpriteLayers\\Expansion\\TopLeftPanel-Expansion.mdx",
        360_016,
        "b028fb844f38a68d",
    ),
    (
        "War3x.mpq",
        "UI\\Glues\\SpriteLayers\\TopRightPanel.mdx",
        319_376,
        "a830cf7339b34e1d",
    ),
    (
        "War3Patch.mpq",
        "UI\\Glues\\SpriteLayers\\Expansion\\TopRightPanel-Expansion.mdx",
        339_976,
        "cc7794778679554e",
    ),
    (
        "war3.mpq",
        "UI\\Glues\\MainMenu\\WarCraftIIILogo\\WarCraftIIILogo.mdx",
        1_820,
        "97f400788363da5e",
    ),
    (
        "War3x.mpq",
        "UI\\Glues\\MainMenu\\WarCraftIIILogo_exp\\WarCraftIIILogo_exp.mdx",
        1_820,
        "578245c64bc103b4",
    ),
];

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn extract(archive: &str, inner: &str, len: usize, sha16: &str) -> Option<MdlxModel> {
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
    assert_eq!(data.len(), len, "{inner} 解出长度");
    assert!(
        hex(&common::sha256(&data)).starts_with(sha16),
        "{inner} SHA-256 前 16 位"
    );
    match war3::model::parse(&data) {
        Ok(m) => Some(m),
        Err(e) => {
            eprintln!("skip-with-reason: parse failed: {e}");
            None
        }
    }
}

/// 真档锚：菜单 8 模型（全 PTYP=4 单段语料）mesh 索引词数=Σ文件索引词数
/// （**无条带展开放大**——旧路径产 Σ3(n−2)≈3×）；部件数=非空 geoset 数；
/// 线族段=0；越界 UV 集号计数全 0（旧锚「MainMenu3d 1 处其余 0」于 2026-11-28 M2 刀②
/// 连带二勘正——依据见 `uv_slot_stream_semantics` 注释与 `drawpass_e0274::menu8_uv_slot_quirk_counts`）。
#[test]
fn menu8_mesh_index_counts_no_strip_expansion() {
    let mut ran = 0;
    for &(archive, inner, len, sha16) in MENU8 {
        let Some(model) = extract(archive, inner, len, sha16) else {
            continue;
        };
        ran += 1;
        let mesh = ModelMesh::build(&model);
        let nonempty = model
            .geosets
            .iter()
            .filter(|g| !g.positions.is_empty() && !g.indices.is_empty());
        let src_total: usize = nonempty.clone().map(|g| g.indices.len()).sum();
        let nonempty_count = nonempty.count();
        // 部件数=非空 geoset 数（部件序=geoset 序）。
        assert_eq!(
            mesh.parts.len(),
            nonempty_count,
            "{inner} 部件数=非空 geoset 数"
        );
        // 三角形族语料：floor 语义零损失（PCNT 均为 3 的倍数）⇒词数=Σ文件词数。
        assert_eq!(
            mesh.indices.len(),
            src_total,
            "{inner} 索引词数=Σ文件索引（无展开放大）"
        );
        // 部件区间连续全覆盖（合批缓冲拓扑自洽）。
        let covered: u32 = mesh
            .parts
            .iter()
            .map(|p| p.index_range.1 - p.index_range.0)
            .sum();
        assert_eq!(
            covered as usize,
            mesh.indices.len(),
            "{inner} 部件区间覆盖=索引总数"
        );
        assert_eq!(mesh.line_prim_segments, 0, "{inner} 三角形族语料零线族段");
        // E-0303 事实㊲㊹（2026-11-28 M2 刀②连带二）：UV 集号读层 +0x28——旧锚「MainMenu3d
        // 1 处越界」是把该模型层 27 的纹理动画号（层 +0x24＝1）当成了 UV 集号；8 模型全 0。
        assert_eq!(
            mesh.uv_slot_rejected, 0,
            "{inner} 越界 UV 集号计数（读层 +0x28，全 0）"
        );
    }
    assert!(ran > 0 || Path::new(INSTALL).join("war3.mpq").join("").exists());
    eprintln!("menu8_mesh_index_counts_no_strip_expansion ran={ran}");
}

/// 合成钉值：GL 族图元分解（TRIANGLES floor/STRIP 绕序翻转/FAN 扇出）。
#[test]
fn gl_family_decomposition_pins() {
    // PTYP=4（mode3 TRIANGLES）PCNT=4：floor(4/3)=1 三角=(0,1,2)。
    let mesh = mesh_of(&[4], &[4], &[0, 1, 2, 3], 4);
    assert_eq!(mesh.indices, vec![0, 1, 2], "TRIANGLES floor 尾三角丢弃");
    assert_eq!(mesh.line_prim_segments, 0);
    // PTYP=5（mode4 STRIP）PCNT=5：三角 j 偶 (j,j+1,j+2)/奇 (j+1,j,j+2)。
    let mesh = mesh_of(&[5], &[5], &[0, 1, 2, 3, 4], 5);
    assert_eq!(
        mesh.indices,
        vec![0, 1, 2, 2, 1, 3, 2, 3, 4],
        "STRIP GL 规范分解（奇数三角绕序翻转）"
    );
    // PTYP=6（mode5 FAN）PCNT=4：(0,1,2),(0,2,3)。
    let mesh = mesh_of(&[6], &[4], &[0, 1, 2, 3], 4);
    assert_eq!(mesh.indices, vec![0, 1, 2, 0, 2, 3], "FAN 首顶点扇出");
    // 多段：PTYP[4,4]（模合并 run）⇒ 单段 count=Σ。
    let mesh = mesh_of(&[4, 4], &[3, 3], &[0, 1, 2, 0, 2, 3], 4);
    assert_eq!(mesh.indices.len(), 6, "同模 run 合并段");
    // PTYP2 终止哨兵：首段后 break。
    let mesh = mesh_of(&[4, 2, 4], &[3, 3, 3], &[0, 1, 2, 0, 1, 2, 0, 1, 2], 3);
    assert_eq!(mesh.indices, vec![0, 1, 2], "PTYP2 终止——后续不消费");
}

/// 合成钉值：线族设备图元（mode0/1/2）无三角形等价发射——计数跳过。
#[test]
fn line_family_skipped_and_counted() {
    let mesh = mesh_of(&[0, 1, 3], &[2, 2, 2], &[0, 1, 0, 1, 0, 1], 2);
    assert!(
        mesh.indices.is_empty(),
        "POINTS/LINES/LINE_STRIP 零三角形发射"
    );
    assert_eq!(mesh.line_prim_segments, 3, "三线族段各自计数");
    assert_eq!(mesh.parts.len(), 1, "部件仍建（空区间=绘制零次）");
}

/// 合成钉值：UV 集号选择——**旧锚勘正（2026-11-28 菜单 M2 写码窗刀②连带二）**。旧钉值与旧实现把 UV 集号
/// 放在 `MaterialLayer::uv_slot`（层 +0x24）：依据 `docs/evidence/e0303.md` 事实㊲㊹，层 +0x24 是**纹理动画号**
/// （装载期 `FUN_6f13ca00@0x6f13caf0` 写趟记录 +0xc）、层 **+0x28**（`alpha_u32`／`uv_set_id()`）才是 UV 集号
/// （`@0x6f13cb3d` 写趟记录 +0x14）；合成助手与实现同步改读写 +0x28，并加一例「纹理动画号=1、UV 集号=0 ⇒ 取首集」
/// （旧读法在此越界拒绝——`MainMenu3d` 层 27 的形）。2026-11-20 勘误（0xffffffff=无指定→缺省首 UVAS 集，非
/// 「无流→UV[0,0]」）不变。
#[test]
fn uv_slot_stream_semantics() {
    // UV 集号=0xffffffff=无指定→缺省首集（集 0 u 值 [0,1,0]——非 [0,0]）。
    let mesh = mesh_uv(0xffff_ffff, 2);
    assert_eq!(mesh.vertices[0][3], 0.0);
    assert_eq!(mesh.vertices[1][3], 1.0, "无指定=缺省首集（集 0 实值消费）");
    assert_eq!(mesh.uv_slot_rejected, 0);
    // 有效 UV 集号=选对应 UVAS 集（第二集 u 值 [1,2,1]）。
    let mesh = mesh_uv(1, 2);
    assert_eq!(mesh.vertices[0][3], 1.0, "UV 集号=1→第二集");
    assert_eq!(mesh.vertices[1][3], 2.0);
    assert_eq!(mesh.uv_slot_rejected, 0);
    // 越界 UV 集号=拒绝+计数+无流（[0,0]）。
    let mesh = mesh_uv(5, 1);
    assert_eq!(mesh.vertices[0][3], 0.0, "越界=无流");
    assert_eq!(mesh.uv_slot_rejected, 1);
    // 层 +0x24（纹理动画号）不参与 UV 集选择：纹理动画号 1、UV 集号 0 ⇒ 取首集、不拒绝。
    let mesh = mesh_uv_with(layer_uv(1, 0), 1);
    assert_eq!(mesh.vertices[0][3], 0.0, "纹理动画号=1 不当 UV 集号");
    assert_eq!(mesh.uv_slot_rejected, 0);
    // 层缺席=同一缺省语义（集 0 实值消费；不 reject）。
    let mut m = MdlxModel::default();
    let mut gs = Geoset::default();
    gs.positions = vec![[0.0; 3], [1.0; 3]];
    gs.indices = vec![0, 1, 2];
    gs.primitive_types = vec![4];
    gs.primitive_counts = vec![3];
    gs.uv_sets.push(vec![[1.0, 1.0], [1.0, 1.0], [1.0, 1.0]]);
    m.geosets.push(gs);
    let mesh = ModelMesh::build(&m);
    assert_eq!(mesh.vertices[0][3], 1.0, "层缺席=缺省首集（与 -1 同语义）");
    assert_eq!(mesh.uv_slot_rejected, 0);
}

#[test]
fn distinct_material_uv_streams_keep_indices_and_skin_groups_aligned() {
    use war3::model::{BoneNode, GenObject};
    use war3::render::anima::Skeleton;

    let mut model = MdlxModel::default();
    model.bones.extend((0..=1).map(|object_id| BoneNode {
        node: GenObject {
            name: format!("bone{object_id}"),
            object_id,
            parent_id: u32::MAX,
            flags: 0,
            translation: None,
            rotation: None,
            scale: None,
        },
        tail: [u32::MAX; 2],
    }));
    model.geosets.push(Geoset {
        positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        normals: vec![[0.0, 0.0, 1.0]; 3],
        indices: vec![0, 1, 2, 2, 1, 0],
        primitive_types: vec![4],
        primitive_counts: vec![6],
        uv_sets: vec![vec![[0.0, 0.25]; 3], vec![[0.5, 0.75]; 3]],
        matrix_indices: vec![0, 1, 0],
        matrix_group_counts: vec![1, 2],
        matrix_nodes: vec![1, 0, 1],
        ..Default::default()
    });
    model.materials.push(Material {
        priority: 0,
        flags1: 0,
        layers: vec![
            layer_uv(u32::MAX, u32::MAX),
            layer_uv(u32::MAX, 1),
            layer_uv(u32::MAX, 9),
            layer_uv(u32::MAX, 0),
        ],
    });
    let mesh = ModelMesh::build(&model);
    let nodes = mesh
        .resolve_vertex_nodes(&model, &Skeleton::build(&model))
        .unwrap();
    assert_eq!(mesh.uv_slot_rejected, 1);
    assert_eq!(mesh.part_geoset, [0; 4]);
    assert_eq!(mesh.part_vertex_range, [(0, 3), (3, 6), (6, 9), (0, 3)]);
    assert_eq!(nodes.group_of_vertex, [0, 1, 0, 0, 1, 0, 0, 1, 0]);
    assert_eq!(nodes.multi_group_vertices, 3);
    assert_eq!(nodes.geoset_of_vertex, [0; 9]);

    let base = mesh.parts[0].index_range;
    for (part, [u, v]) in mesh
        .parts
        .iter()
        .zip([[0.0, 0.25], [0.5, 0.75], [0.0, 0.0], [0.0, 0.25]])
    {
        let (first, end) = part.index_range;
        let original = &mesh.indices[base.0 as usize..base.1 as usize];
        let indices = &mesh.indices[first as usize..end as usize];
        assert_eq!(indices.len(), original.len());
        for (&index, &source) in indices.iter().zip(original) {
            let [x, y, z, _, _] = mesh.vertices[source as usize];
            assert_eq!(mesh.vertices[index as usize], [x, y, z, u, v]);
            assert_eq!(mesh.normals[index as usize], mesh.normals[source as usize]);
        }
    }
}

/// 合成 geoset 助手：positions=n 顶点（可区分 UV 由 mesh_uv 承载）。
fn mesh_of(ptyps: &[u32], pcnts: &[u32], idx: &[u16], verts: usize) -> ModelMesh {
    let mut m = MdlxModel::default();
    let mut gs = Geoset::default();
    gs.positions = (0..verts).map(|i| [i as f32, 0.0, 0.0]).collect();
    gs.indices = idx.to_vec();
    gs.primitive_types = ptyps.to_vec();
    gs.primitive_counts = pcnts.to_vec();
    m.geosets.push(gs);
    ModelMesh::build(&m)
}

/// 合成层：`layer_uv(纹理动画号〔层 +0x24〕, UV 集号〔层 +0x28〕)`。
fn layer_uv(tex_anim: u32, uv_set: u32) -> MaterialLayer {
    MaterialLayer {
        filter_mode: 0,
        shading_flags: 0,
        texture_id: 0,
        uv_slot: tex_anim,
        alpha_u32: uv_set,
        alpha_f32: 1.0,
        flipbook: None,
        alpha_track: None,
    }
}

/// `uv_sets` 个 UVAS 集（集 s 的 u 值 [s,s+1,s]）+UV 集号（无纹理动画）。
fn mesh_uv(uv_set: u32, uv_sets: usize) -> ModelMesh {
    mesh_uv_with(layer_uv(0xffff_ffff, uv_set), uv_sets)
}

/// `uv_sets` 个 UVAS 集（集 s 的 u 值 [s,s+1,s]）+给定层。
fn mesh_uv_with(layer: MaterialLayer, uv_sets: usize) -> ModelMesh {
    let mut m = MdlxModel::default();
    let mut gs = Geoset::default();
    gs.positions = vec![[0.0; 3], [1.0; 3]];
    gs.indices = vec![0, 1, 0];
    gs.primitive_types = vec![4];
    gs.primitive_counts = vec![3];
    for s in 0..uv_sets {
        gs.uv_sets.push(vec![
            [s as f32, 0.0],
            [s as f32 + 1.0, 0.0],
            [s as f32, 0.0],
        ]);
    }
    m.geosets.push(gs);
    m.materials.push(Material {
        priority: 0,
        flags1: 0,
        layers: vec![layer],
    });
    ModelMesh::build(&m)
}

/// Logo 模型结构锚（MainMenu.fdf L12 SPRITE "WarCraftIIILogo" BackgroundArt
/// =WarCraftIIILogo.mdx——e0124 语料；绘制面相机源裁决输入）。
#[test]
fn logo_model_structure_anchor() {
    let Some(model) = extract(
        "War3x.mpq",
        r"UI\Glues\MainMenu\WarCraftIIILogo_exp\WarCraftIIILogo_exp.mdx",
        1_820,
        "578245c64bc103b4",
    ) else {
        eprintln!("skip: corpus missing");
        return;
    };
    let mesh = ModelMesh::build(&model);
    eprintln!(
        "LOGO-STRUCT cameras={} geosets={} verts={} indices={} materials={} textures={} sequences={}",
        model.cameras.len(),
        model.geosets.len(),
        mesh.vertices.len(),
        mesh.indices.len(),
        model.materials.len(),
        model.textures.len(),
        model.sequences.len(),
    );
    for (i, c) in model.cameras.iter().enumerate() {
        eprintln!(
            "LOGO-CAM{i} pos={:?} target={:?} fov={} far={} near={}",
            c.position, c.target, c.fov, c.far_clip, c.near_clip
        );
    }
    assert_eq!(model.geosets.len(), 1, "Logo 单 geoset（menu8 锚）");
    let mut mn = [f32::MAX; 3];
    let mut mx = [f32::MIN; 3];
    for v in &mesh.vertices {
        for i in 0..3 {
            mn[i] = mn[i].min(v[i]);
            mx[i] = mx[i].max(v[i]);
        }
    }
    eprintln!(
        "LOGO-BOUNDS min={mn:?} max={mx:?} tex_paths={:?} uv0={:?} seqs={:?}",
        mesh.texture_paths,
        mesh.vertices.first().map(|v| [v[3], v[4]]),
        model
            .sequences
            .iter()
            .map(|s| s.name.clone())
            .collect::<Vec<_>>()
    );
    assert_eq!(mesh.vertices.len(), 4, "Logo=4 顶点平面 quad");
    let gs = &model.geosets[0];
    let layer = model
        .materials
        .get(gs.material_index() as usize)
        .and_then(|m| m.layers.first());
    eprintln!(
        "LOGO-UV tex_anim(+0x24)={:x} uv_set(+0x28)={:x} uv_sets={} raw0={:?}",
        layer.map(|l| l.tex_anim_id()).unwrap_or(0xffff_ffff),
        layer.map(|l| l.uv_set_id()).unwrap_or(0xffff_ffff),
        gs.uv_sets.len(),
        gs.uv_sets.first().map(|s| s.as_slice())
    );
}

/// 材质透明消费（E-0290①×E-0234）：部件 filter_mode 透传+菜单语料剥位域
/// {0,2,4} 锚（E-0290「菜单语料 filter∈{0,1,2,3,4}⇒剥位 {0,2,4}」）。
#[test]
fn menu8_filter_mode_stripped_domain() {
    let mut ran = 0;
    for &(archive, inner, len, sha16) in MENU8 {
        let Some(model) = extract(archive, inner, len, sha16) else {
            continue;
        };
        ran += 1;
        let mesh = ModelMesh::build(&model);
        let stripped: Vec<u32> = mesh.parts.iter().map(|p| p.filter_mode & !1).collect();
        assert!(
            stripped.iter().all(|&m| m <= 5),
            "{inner} 剥位域 ⊆ 设备六档 {{0..5}}"
        );
        // E-0290① 语料锚：剥位值域 {0,2,4}。
        assert!(
            stripped.iter().all(|&m| matches!(m, 0 | 2 | 4)),
            "{inner} 剥位域 {{0,2,4}}（实测 {stripped:?}）"
        );
    }
    assert!(ran > 0 || Path::new(INSTALL).join("war3.mpq").join("").exists());
    eprintln!("menu8_filter_mode_stripped_domain ran={ran}");
}

/// filter_mode 部件透传+层缺席缺省 0（合成）。
#[test]
fn filter_mode_passthrough_synthetic() {
    // 层 filter_mode=3 → 部件原值 3（剥位=2——渲染侧剥）。
    let mesh = mesh_of(&[4], &[3], &[0, 1, 2], 3);
    assert_eq!(mesh.parts[0].filter_mode, 0, "mesh_of 无材质层=缺省 0");
    // 带层构造。
    let mut m = MdlxModel::default();
    let mut gs = Geoset::default();
    gs.positions = vec![[0.0; 3], [1.0; 3], [0.0, 1.0, 0.0]];
    gs.indices = vec![0, 1, 2];
    gs.primitive_types = vec![4];
    gs.primitive_counts = vec![3];
    gs.uv_sets.push(vec![[0.0; 2]; 3]);
    m.geosets.push(gs);
    m.materials.push(Material {
        priority: 0,
        flags1: 0,
        layers: vec![MaterialLayer {
            filter_mode: 3,
            shading_flags: 0,
            texture_id: 0,
            uv_slot: 0,
            alpha_u32: 0,
            alpha_f32: 1.0,
            flipbook: None,
            alpha_track: None,
        }],
    });
    let mesh = ModelMesh::build(&m);
    assert_eq!(mesh.parts[0].filter_mode, 3, "层 filter_mode 原值透传");
}

/// 菜单背景相机键轨结构锚（E-0276 相机面：KCTR/KTTR 采样消费输入）。
#[test]
fn menu_bg_camera_tracks_anchor() {
    for &(archive, inner, len, sha16) in &[
        (
            "war3.mpq",
            r"UI\Glues\MainMenu\MainMenu3d\MainMenu3d.mdx",
            2_142_419,
            "cc2f5bc76ce3d0d4",
        ),
        (
            "War3x.mpq",
            r"UI\Glues\MainMenu\MainMenu3D_exp\MainMenu3D_exp.mdx",
            798_240,
            "d974d4863220d6ef",
        ),
        (
            "War3x.mpq",
            r"UI\Glues\SpriteLayers\Expansion\TopLeftPanel-Expansion.mdx",
            360_016,
            "b028fb844f38a68d",
        ),
        (
            "War3Patch.mpq",
            r"UI\Glues\SpriteLayers\Expansion\TopRightPanel-Expansion.mdx",
            339_976,
            "cc7794778679554e",
        ),
    ] {
        let Some(model) = extract(archive, inner, len, sha16) else {
            continue;
        };
        let is_bg = inner.contains("MainMenu3");
        if is_bg {
            assert_eq!(model.cameras.len(), 1, "{inner} 单相机（menu8 锚）");
            let c = &model.cameras[0];
            let kctr = c.translation.as_ref().expect("KCTR 在场");
            let kttr = c.target_translation.as_ref().expect("KTTR 在场");
            assert!(kctr.frames.len() >= 13, "{inner} KCTR 帧数 ≥13");
            assert!(kttr.frames.len() >= 14, "{inner} KTTR 帧数 ≥14");
            assert!(
                matches!(kctr.line_type, 1 | 2 | 3),
                "{inner} KCTR lt∈{{1,2,3}}"
            );
        } else {
            assert!(
                model.cameras.is_empty(),
                "{inner} 角层零相机（固定相机工程承载前提）"
            );
        }
    }
}

/// 角层模型坐标域锚（E-0233① 收口：band 帧矩形=SetAllPoints 满屏+
/// E-0216④ 正交 z∈[0,500]——ortho 直射坐标域输入）。
#[test]
fn corner_model_coord_domain() {
    for &(archive, inner, len, sha16) in &[
        (
            "War3x.mpq",
            r"UI\Glues\SpriteLayers\Expansion\TopLeftPanel-Expansion.mdx",
            360_016,
            "b028fb844f38a68d",
        ),
        (
            "War3Patch.mpq",
            r"UI\Glues\SpriteLayers\Expansion\TopRightPanel-Expansion.mdx",
            339_976,
            "cc7794778679554e",
        ),
    ] {
        let Some(model) = extract(archive, inner, len, sha16) else {
            continue;
        };
        let mesh = ModelMesh::build(&model);
        let mut mn = [f32::MAX; 3];
        let mut mx = [f32::MIN; 3];
        for v in &mesh.vertices {
            for i in 0..3 {
                mn[i] = mn[i].min(v[i]);
                mx[i] = mx[i].max(v[i]);
            }
        }
        eprintln!(
            "CORNER-BOUNDS {inner} min={mn:?} max={mx:?} cams={}",
            model.cameras.len()
        );
        assert!(
            model.cameras.is_empty(),
            "{inner} 零相机（identity view 前提）"
        );
        // 正交域锚：x/y∈[0,1] 归一化屏幕域+z∈[497.9,498.6]⊂band 正交
        // z∈[0,500]（E-0216④ 层遍历 (rect,0,500)——模型 authored 在该域）。
        assert!(
            mn[0] > -0.2 && mx[0] < 1.2 && (mx[0] - mn[0]) > 0.4,
            "{inner} x 归一化域带出血（实测 {mn:?}..{mx:?}）"
        );
        assert!(mn[1] < 0.0 && mx[1] > 1.0, "{inner} y 域满高出血");
        assert!(
            mn[2] > 490.0 && mx[2] < 500.0,
            "{inner} z∈(490,500)⊂band 正交远半域（实测 {mn:?}..{mx:?}）"
        );
    }
}

/// 正交矩阵公式钉值（FUN_6f0d30f0 转录——E-0216④/E-0293②：m0=2/(x1−x0)、
/// m12=−(x0+x1)/(x1−x0) 列主；band 域 (0,1,0,1,0,500)）。
#[test]
fn ortho_e0233_formula_pins() {
    use war3::render::ortho_e0233;
    let m = ortho_e0233(0.0, 1.0, 0.0, 1.0, 0.0, 500.0);
    // 对角：m0=2/(1−0)=2、m5=2、m10=2/500=0.004、m15=1。
    assert_eq!(m[0], 2.0, "m0=2/(x1−x0)");
    assert_eq!(m[5], 2.0, "m5=2/(y1−y0)");
    assert!((m[10] - 0.004).abs() < 1e-7, "m10=2/(z1−z0)=0.004");
    assert_eq!(m[15], 1.0);
    // 平移：x∈[0,1]⇒m12=−(0+1)/1=−1（域心 0.5→NDC 0）；z∈[0,500]⇒−1。
    assert_eq!(m[12], -1.0, "m12=−(x0+x1)/(x1−x0)=−1（[0,1]→NDC 心 0）");
    assert_eq!(m[13], -1.0);
    assert_eq!(m[14], -1.0, "m14=−(z0+z1)/(z1−z0)=−1（z∈[0,500]）");
    // 非对称域平移钉值：x∈[−0.5,0.5]→m12=0；x∈[1,3]→m0=1、m12=−2。
    let n = ortho_e0233(1.0, 3.0, 0.0, 2.0, -500.0, 500.0);
    assert_eq!(n[0], 1.0, "m0=2/2");
    assert_eq!(n[12], -2.0, "m12=−(1+3)/2");
    assert_eq!(n[14], 0.0, "z 对称 ⇒ m14=0（CSpriteFrame 支）");
    // 角层顶点映射抽检：模型 (0.5, 1.0, 498) → clip x=0、y=+1、z∈(−1,1)。
    let v = [0.5f32, 1.0, 498.0, 1.0];
    let cx = m[0] * v[0] + m[12] * v[3];
    let cy = m[5] * v[1] + m[13] * v[3];
    let cz = m[10] * v[2] + m[14] * v[3];
    assert_eq!(cx, 0.0, "x=0.5 → NDC 0（域心）");
    assert_eq!(cy, 1.0, "y=1.0 → NDC +1（上缘）");
    assert!(
        (cz - (0.004 * 498.0 - 1.0)).abs() < 1e-6 && cz < 1.0 && cz > -1.0,
        "z=498 → NDC 0.992∈(−1,1)（远侧在场）"
    );
}
