//! E-0303 契约 10（KMTF 层纹理翻页轨）＋E-0302 第 61 轮修订稿契约 5（全局轨键时刻减首键时刻）验收
//! （菜单 M2 写码窗·刀①＋连带一，2026-11-28；纯消费零新取证）。
//!
//! 证据契约＝`docs/evidence/e0303.md`「落码契约（第 61 轮更新）」第 10 条与「可直接落码清单（第 61 轮）」；
//! `docs/evidence/e0302.md`「落码契约（第 61 轮修订稿）」第 5 条。预期值全部由本套件**直接解析在档摘要**
//! （引擎真实字节执行读数；不手抄）：
//! - `evidence/summaries/e0303-flipbook-emu.txt` K／K3／L 节：`MainMenu3D_exp` 层 13 的翻页轨（线型 0、全局序列 21、
//!   30 键＝`43k→18+k`）与 Stand 下 14 个全局钟时刻的引擎采样纹理号；
//! - 同摘要 D2 节：记录构造族对全局轨的键时刻归零（键 500／1000／2000、时长 4000 ⇒ 钟 0／100／499／500／1499／1500／
//!   3999 → 1／1／1／2／2／3／3）。
//!
//! 合成例（契约文字的直接推论，非引擎读数）：启用门＝模型含 KMTF 键轨；无键层恒取静态纹理号；有键层域内无键取 0；
//! 翻页贴图进纹理表；WARP 接线＝无骨架模型逐帧换贴图（有效纹理号不挂在 `animate` 的无骨架提前返回之后）。
//!
//! `testdata/` 缺席=skip-with-reason 早退（套件惯例）；摘要档在仓内，缺席即红。

use std::path::Path;

use war3::model::{
    FlipbookKey, FlipbookTrack, Geoset, KeyFrameF32, KeyTrackF32, Material, MaterialLayer,
    MdlxModel, Sequence, Texture,
};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::anima::{locate, locate_u32, sample_scalar, SeqTime, VertexNodeMap};
use war3::render::model3d::{Model3dRenderer, ModelMesh, SceneCamera, TexturePayload};
use war3::render::wgpu;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const SUMMARY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0303-flipbook-emu.txt"
);
const SUMMARY_GSEQ: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0302-gseq-firstkey.txt"
);
const GSEQ_NONE: u32 = 0xffff_ffff;

fn summary() -> String {
    std::fs::read_to_string(SUMMARY).unwrap_or_else(|e| panic!("在档摘要读入失败 {SUMMARY}: {e}"))
}

/// 语料装载：只有 MPQ 缺席才 skip；语料在场时开档／提取／解析失败一律硬红（本窗首版沿用「解析失败＝skip」
/// 惯例，`layer_tracks` 的游标 bug 让四条语料向量测试空转通过——由菜单装配回归套件抓出，2026-11-28）。
fn load_exp() -> Option<MdlxModel> {
    let path = Path::new(INSTALL).join("War3x.mpq");
    if !path.exists() {
        eprintln!("skip-with-reason: corpus missing: {}", path.display());
        return None;
    }
    let crypt = CryptTable::new();
    let mut arch = Archive::open(&path).expect("War3x.mpq open");
    let data = arch
        .read_file(
            &crypt,
            b"UI\\Glues\\MainMenu\\MainMenu3D_exp\\MainMenu3D_exp.mdx",
        )
        .expect("MainMenu3D_exp.mdx extract");
    assert_eq!(
        data.len(),
        798_240,
        "MainMenu3D_exp.mdx 档内字节数（E-0233 事实①）"
    );
    Some(war3::model::parse(&data).expect("MainMenu3D_exp.mdx parse"))
}

/// 节标题行形如「K. …」「D2. …」（行首大写字母＋可选数字＋句点）。
fn is_section_head(l: &str) -> bool {
    let b = l.trim_start().as_bytes();
    b.len() >= 2
        && b[0].is_ascii_uppercase()
        && (b[1] == b'.' || (b.len() >= 3 && b[1].is_ascii_digit() && b[2] == b'.'))
}

/// 节内行（自指定标题行起到下一节标题前）。
fn section<'a>(text: &'a str, head: &str) -> Vec<&'a str> {
    let mut lines = text
        .lines()
        .skip_while(|l| !l.trim_start().starts_with(head));
    let first = lines.next().unwrap_or_else(|| panic!("节标题在档：{head}"));
    std::iter::once(first)
        .chain(lines.take_while(|l| !is_section_head(l)))
        .collect()
}

// ─────────────────────────
// 合成模型小工具
// ─────────────────────────

fn tex(path: &str) -> Texture {
    Texture {
        replaceable: 0,
        path: path.into(),
        flags: 3,
    }
}

fn layer(texture_id: u32, flipbook: Option<FlipbookTrack>) -> MaterialLayer {
    MaterialLayer {
        filter_mode: 0,
        shading_flags: 0,
        texture_id,
        uv_slot: GSEQ_NONE,
        alpha_u32: 0,
        alpha_f32: 1.0,
        flipbook,
        alpha_track: None,
    }
}

fn flip(global_seq_id: u32, keys: &[(u32, u32)]) -> FlipbookTrack {
    FlipbookTrack {
        global_seq_id,
        keys: keys
            .iter()
            .map(|&(time, value)| FlipbookKey { time, value })
            .collect(),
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

/// `materials` 每材质一几何集（全覆盖四边形，材质号＝下标）。
fn model_of(materials: Vec<Material>, sequences: Vec<Sequence>) -> MdlxModel {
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
        gs.uv_sets
            .push(vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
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

fn ctx<'a>(t_abs: i64, durs: &'a [u32], times: &'a [u32]) -> SeqTime<'a> {
    SeqTime {
        seq: 0,
        t_abs,
        global_durs: durs,
        global_times: times,
    }
}

// ═════════════════════════
// 语料：K／K3／L 节（`MainMenu3D_exp` 层 13）
// ═════════════════════════

/// K 节：仅层 13 含 KMTF 轨；线型 0、全局序列 21（时长 1290）、30 键＝摘要所列 `(时刻, 纹理号)`；静态纹理号 0。
/// K3 节：翻页层被几何集 2 使用；TEXS[18]＝ocean_h.01、TEXS[47]＝ocean_h.30。
#[test]
fn k_section_parse_and_enable() {
    let Some(m) = load_exp() else {
        return;
    };
    let text = summary();
    let k = section(&text, "K. 语料读数");
    // 「层 13：静态纹理号 0、纹理动画号 4294967295；KMTF 线型 0、全局序列 21（时长 1290）、键 30：0→18 43→19 …」
    let key_line = k
        .iter()
        .find(|l| l.contains("KMTF 线型"))
        .expect("K 节键列行");
    let head = key_line.split("键 ").nth(1).expect("键列");
    let (n_keys, list) = head.split_once("：").expect("键数：键列");
    let want_keys: Vec<(u32, u32)> = list
        .split_whitespace()
        .map(|tok| {
            let (a, b) = tok.split_once("→").expect("k→v");
            (a.parse().expect("时刻"), b.parse().expect("纹理号"))
        })
        .collect();
    assert_eq!(want_keys.len(), n_keys.trim().parse::<usize>().unwrap());
    let kf_layers = k
        .iter()
        .find(|l| l.contains("含 KMTF 的层＝"))
        .expect("含 KMTF 的层行");
    let want_layers: Vec<usize> = kf_layers
        .split("含 KMTF 的层＝[")
        .nth(1)
        .unwrap()
        .split(']')
        .next()
        .unwrap()
        .split(',')
        .map(|s| s.trim().parse().unwrap())
        .collect();

    let layers: Vec<&MaterialLayer> = m.materials.iter().flat_map(|x| x.layers.iter()).collect();
    assert_eq!(layers.len(), 14, "层 14");
    let have: Vec<usize> = layers
        .iter()
        .enumerate()
        .filter(|(_, l)| l.flipbook.is_some())
        .map(|(i, _)| i)
        .collect();
    assert_eq!(have, want_layers, "含 KMTF 轨的层（全局层号）");
    let track = layers[13].flipbook.as_ref().expect("层 13 KMTF 轨");
    assert_eq!(track.global_seq_id, 21);
    assert_eq!(m.global_sequences[21], 1290, "全局序列 21 时长");
    let got: Vec<(u32, u32)> = track.keys.iter().map(|k| (k.time, k.value)).collect();
    assert_eq!(got, want_keys, "KMTF 键（时刻, 纹理号）逐值同摘要");
    assert_eq!(layers[13].texture_id, 0, "层静态纹理号 0");
    assert_eq!(layers[13].field_24(), GSEQ_NONE, "层纹理动画号 −1（K 节）");

    let mesh = ModelMesh::build_menu(&m);
    assert!(mesh.layer_anim.flipbook_enabled(), "含 KMTF 旗＝1 ⇒ 启用");
    assert_eq!(mesh.layer_anim.part_count(), mesh.parts.len());
    // K3：使用层 13 的几何集＝[2]（5285 顶点）。
    let part = mesh
        .part_geoset
        .iter()
        .position(|&g| g == 2)
        .expect("gs2 部件");
    assert_eq!(
        m.geosets[2].positions.len(),
        5285,
        "几何集 2 顶点数（K3 节）"
    );
    let mi = m.geosets[2].material_index() as usize;
    assert_eq!(mi, 13, "几何集 2 的材质＝13");
    assert!(m.materials[mi].layers[0].flipbook.is_some());
    let _ = part;
}

/// L 节 14 条：`MainMenu3D_exp` 层 13 在 Stand 的 14 个全局钟时刻的引擎采样纹理号，经产品装载链
/// （`model::parse`→`ModelMesh::build_menu`→`LayerAnimTable`）逐值相同。
#[test]
fn l_section_14_vectors() {
    let Some(m) = load_exp() else {
        return;
    };
    let text = summary();
    let l = section(&text, "L. 验收向量");
    let rows: Vec<(i64, u32, u32)> = l
        .iter()
        .filter(|s| s.contains("KMTF Stand @t="))
        .map(|s| {
            let t: i64 = s
                .split("@t=")
                .nth(1)
                .unwrap()
                .split("（")
                .next()
                .unwrap()
                .parse()
                .unwrap();
            let clock: u32 = s
                .split("时钟=")
                .nth(1)
                .unwrap()
                .split("）")
                .next()
                .unwrap()
                .parse()
                .unwrap();
            let id: u32 = s.split("纹理号 ").nth(1).unwrap().trim().parse().unwrap();
            (t, clock, id)
        })
        .collect();
    assert_eq!(rows.len(), 14, "L 节 14 条");

    let mesh = ModelMesh::build_menu(&m);
    let part = mesh
        .part_geoset
        .iter()
        .position(|&g| g == 2)
        .expect("gs2 部件");
    let durs: Vec<u32> = m.global_sequences.clone();
    for &(t, clock, want) in &rows {
        // 探针口径：全局序列 21 的累加钟＝t mod 1290 自 0 起与序列同步累加（其余条目 0）。
        let mut times = vec![0u32; durs.len()];
        times[21] = clock;
        let got = mesh
            .layer_anim
            .effective_texture_id(part, &ctx(t, &durs, &times));
        assert_eq!(got, want, "t={t}（全局序列 21 时钟={clock}）");
        assert_eq!(
            t % i64::from(durs[21]),
            i64::from(clock),
            "摘要时钟列＝t mod 1290"
        );
    }
}

/// 翻页候选贴图进纹理表（契约 10「消费」）：`ocean_h.01..30` 各占一槽且与静态槽（Iceberg_New）不同；
/// 有效纹理槽逐帧跟随 L 节向量。
#[test]
fn texture_table_registers_flipbook_textures() {
    let Some(m) = load_exp() else {
        return;
    };
    let text = summary();
    let k3 = section(&text, "K3. 波及面");
    let texs_line = k3
        .iter()
        .find(|l| l.contains("TEXS[18]＝"))
        .expect("K3 TEXS 行");
    let name_of = |id: usize| -> String {
        texs_line
            .split(&format!("TEXS[{id}]＝"))
            .nth(1)
            .unwrap()
            .split("；")
            .next()
            .unwrap()
            .split("（")
            .next()
            .unwrap()
            .to_owned()
    };
    let (n18, n47) = (name_of(18), name_of(47));
    assert_eq!(m.textures.len(), 49, "TEXS 49");
    assert_eq!(m.textures[18].path, n18, "TEXS[18] 路径同摘要");
    assert_eq!(m.textures[47].path, n47, "TEXS[47] 路径同摘要");

    let mesh = ModelMesh::build_menu(&m);
    let part = mesh
        .part_geoset
        .iter()
        .position(|&g| g == 2)
        .expect("gs2 部件");
    let static_slot = mesh.parts[part].texture_slot.expect("静态槽");
    assert!(
        mesh.texture_paths[static_slot].ends_with("Iceberg_New.blp"),
        "静态槽＝Iceberg_New.blp（K3 节 TEXS[0]）"
    );
    for id in 18..=47u32 {
        let slot = mesh
            .layer_anim
            .texture_slot_of_id(id)
            .unwrap_or_else(|| panic!("TEXS[{id}] 应进纹理表"));
        assert_ne!(slot, static_slot, "TEXS[{id}] 与静态槽不同");
        assert_eq!(mesh.texture_paths[slot], m.textures[id as usize].path);
    }
    assert_eq!(
        mesh.layer_anim.flipbook_texture_count(),
        30,
        "翻页贴图 30 张"
    );
    assert_eq!(
        mesh.texture_paths.len(),
        12 + 30,
        "纹理表＝静态 12＋翻页 30"
    );

    let durs: Vec<u32> = m.global_sequences.clone();
    let mut times = vec![0u32; durs.len()];
    times[21] = 0;
    let at0 = mesh
        .layer_anim
        .effective_texture_slot(part, &ctx(0, &durs, &times));
    assert_eq!(
        at0,
        mesh.layer_anim.texture_slot_of_id(18),
        "t=0 ⇒ ocean_h.01"
    );
    times[21] = 1289;
    let at1289 = mesh
        .layer_anim
        .effective_texture_slot(part, &ctx(1289, &durs, &times));
    assert_eq!(
        at1289,
        mesh.layer_anim.texture_slot_of_id(47),
        "t=1289 ⇒ ocean_h.30"
    );
    // 其余部件无翻页轨 ⇒ 恒静态槽。
    for (p, part_info) in mesh.parts.iter().enumerate() {
        if p == part {
            continue;
        }
        assert_eq!(
            mesh.layer_anim
                .effective_texture_slot(p, &ctx(645, &durs, &times)),
            part_info.texture_slot
        );
    }
}

/// 翻页贴图按装配链同一解码路（MPQ 覆盖序→`assetflow::decode_blp_bytes`→`rgba8_payload`）全部可解
/// （装配日志 `tex_fail=0` 的套件侧对应物）。
#[test]
fn flipbook_textures_decode_through_assembly_chain() {
    let Some(m) = load_exp() else {
        return;
    };
    let mesh = ModelMesh::build_menu(&m);
    let flip_ids: Vec<u32> = m.materials[13].layers[0]
        .flipbook
        .as_ref()
        .expect("层 13 KMTF 轨")
        .keys
        .iter()
        .map(|k| k.value)
        .collect();
    let crypt = CryptTable::new();
    let mut opened = Vec::new();
    for arch_name in ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"] {
        let p = Path::new(INSTALL).join(arch_name);
        if p.exists() {
            if let Ok(a) = Archive::open(&p) {
                opened.push(a);
            }
        }
    }
    assert!(!opened.is_empty(), "MPQ 链");
    let mut decoded = 0usize;
    let mut slots = std::collections::HashSet::new();
    for id in &flip_ids {
        let slot = mesh
            .layer_anim
            .texture_slot_of_id(*id)
            .unwrap_or_else(|| panic!("TEXS[{id}] 应在纹理表"));
        if !slots.insert(slot) {
            continue;
        }
        let path = &mesh.texture_paths[slot];
        let mut raw = None;
        for a in &mut opened {
            if let Ok(d) = a.read_file(&crypt, path.as_bytes()) {
                raw = Some(d);
                break;
            }
        }
        let raw = raw.unwrap_or_else(|| panic!("{path} 在 MPQ 链内缺席"));
        let surface = war3::assetflow::decode_blp_bytes(&raw, 0)
            .unwrap_or_else(|e| panic!("{path} BLP 解码失败 {e:?}"));
        let rgba = war3::render::rgba8_payload(&surface.pixels, 0)
            .unwrap_or_else(|e| panic!("{path} RGBA 展开 {e:?}"));
        assert!(rgba.len() >= 4);
        decoded += 1;
    }
    assert_eq!(decoded, 30, "翻页贴图 30 张全部可解");
}

// ═════════════════════════
// 合成例（契约 10 的直接推论）
// ═════════════════════════

/// 启用后：有键层按「域内帧 A 键值」取号（域内无键取 0）；无键层恒取静态纹理号。
#[test]
fn synthetic_enabled_mixed_layers() {
    let mut m = model_of(
        vec![
            mat(vec![layer(5, Some(flip(GSEQ_NONE, &[(0, 1), (100, 2)])))]),
            mat(vec![layer(7, None)]),
        ],
        vec![seq((0, 1000)), seq((5000, 6000))],
    );
    for i in 0..8 {
        m.textures.push(tex(&format!("flip_t{i}.blp")));
    }
    let mesh = ModelMesh::build_menu(&m);
    assert!(mesh.layer_anim.flipbook_enabled());
    let empty: Vec<u32> = Vec::new();
    for (seq, t, want) in [
        (0usize, 0i64, 1u32),
        (0, 50, 1),
        (0, 100, 2),
        (0, 999, 2),
        (0, 1000, 2),
        (1, 5000, 0),
        (1, 5500, 0),
    ] {
        let c = SeqTime {
            seq,
            t_abs: t,
            global_durs: &empty,
            global_times: &empty,
        };
        assert_eq!(
            mesh.layer_anim.effective_texture_id(0, &c),
            want,
            "seq={seq} t={t} 有键层"
        );
        assert_eq!(
            mesh.layer_anim.effective_texture_id(1, &c),
            7,
            "seq={seq} t={t} 无键层恒静态"
        );
    }
}

/// 未启用（模型无 KMTF 键）：全层恒取静态纹理号；全局轨键时刻按累加钟取「时刻≤钟的末键」。
#[test]
fn synthetic_disabled_and_global_track() {
    let mut m = model_of(vec![mat(vec![layer(3, None)])], vec![seq((0, 10_000))]);
    for i in 0..6 {
        m.textures.push(tex(&format!("flip_g{i}.blp")));
    }
    let mesh = ModelMesh::build_menu(&m);
    assert!(!mesh.layer_anim.flipbook_enabled());
    assert_eq!(mesh.layer_anim.flipbook_texture_count(), 0);
    assert_eq!(
        mesh.layer_anim
            .effective_texture_id(0, &ctx(1234, &[], &[])),
        3
    );

    let layer_g = layer(0, Some(flip(0, &[(0, 1), (430, 2), (860, 3)])));
    let mut g = model_of(vec![mat(vec![layer_g])], vec![seq((0, 100_000))]);
    g.global_sequences = vec![1290];
    for i in 0..4 {
        g.textures.push(tex(&format!("flip_h{i}.blp")));
    }
    let mesh = ModelMesh::build_menu(&g);
    let durs = [1290u32];
    for (tg, want) in [
        (0u32, 1u32),
        (429, 1),
        (430, 2),
        (859, 2),
        (860, 3),
        (1289, 3),
    ] {
        assert_eq!(
            mesh.layer_anim
                .effective_texture_id(0, &ctx(i64::from(tg), &durs, &[tg])),
            want,
            "全局钟 {tg}"
        );
    }
}

// ═════════════════════════
// 连带一：D2 节（全局轨键时刻减首键时刻）
// ═════════════════════════

/// D2 节：标量记录构造体对全局轨的键时刻归零——键 500／1000／2000（全局序列 0 时长 4000），
/// 全局钟 0／100／499／500／1499／1500／3999 ⇒ 1／1／1／2／2／3／3（按文件绝对时刻读则 100→3、1500→2，引擎不然）。
/// 整数族（`locate_u32`）同式。
#[test]
fn d2_global_first_key_zeroing() {
    let text = summary();
    let d2 = section(&text, "D2. 记录构造族");
    let line = d2
        .iter()
        .find(|l| l.contains("引擎采样（全局钟 tg→值）"))
        .expect("D2 节采样行");
    let engine = line
        .split("引擎采样（全局钟 tg→值）：")
        .nth(1)
        .unwrap()
        .split("；")
        .next()
        .unwrap();
    let rows: Vec<(i64, f32)> = engine
        .split_whitespace()
        .map(|tok| {
            let (a, b) = tok.split_once("→").expect("tg→值");
            (a.parse().unwrap(), b.parse().unwrap())
        })
        .collect();
    assert_eq!(rows.len(), 7, "D2 节 7 个采样点");
    let contrast = line
        .split("对照（绝对时刻手造记录）：")
        .nth(1)
        .unwrap()
        .trim();
    assert_eq!(contrast, "100→3 1500→2", "摘要对照列（旧读法）");

    let frame = |time: u32, v: f32| KeyFrameF32 {
        time,
        values: vec![v],
        tangents: Vec::new(),
    };
    let track = KeyTrackF32 {
        line_type: 0,
        global_seq_id: 0,
        frames: vec![frame(500, 1.0), frame(1000, 2.0), frame(2000, 3.0)],
    };
    let seqs = [(0u32, 4000u32)];
    let durs = [4000u32];
    for (tg, want) in &rows {
        let times = [*tg as u32];
        let got = sample_scalar(&track, &[], &seqs, &ctx(*tg, &durs, &times), 1.0);
        assert_eq!(got, Some(*want), "标量全局轨 tg={tg}");
    }
    // 旧读法对照：按绝对时刻比较则 tg=100 回绕到末键 3、tg=1500 取次键 2——与引擎读数不同（产品不再出现）。
    let keys = [
        FlipbookKey {
            time: 500,
            value: 10,
        },
        FlipbookKey {
            time: 1000,
            value: 20,
        },
        FlipbookKey {
            time: 2000,
            value: 30,
        },
    ];
    for (tg, want_a) in [
        (0i64, 0usize),
        (100, 0),
        (499, 0),
        (500, 1),
        (1499, 1),
        (1500, 2),
        (3999, 2),
    ] {
        let times = [tg as u32];
        let site = locate_u32(&keys, 0, &[], &seqs, &ctx(tg, &durs, &times))
            .unwrap_or_else(|| panic!("整数全局轨 tg={tg} 应有定位"));
        assert_eq!(site.a, want_a, "整数全局轨 tg={tg} 帧 A 下标");
        assert_eq!(keys[site.a].value, [10u32, 20, 30][want_a]);
    }
}

/// `evidence/summaries/e0302-gseq-firstkey.txt` B 节（M2 写码窗补证：**真实记录构造体** `FUN_6f780270`＋**真实标量
/// 采样体** `FUN_6f77a940` 的固定向量；第 57 轮 F 节「全局·首键前」的手造记录形在引擎构造的记录上不可达）：
/// 全局轨首键时刻 200／300 时键时刻归零、钟取「rel≤钟的末键」、末键后回绕段跨度负加节点当前序列长，
/// 线型 0／1／2／3（后两者零切线）逐例对拍——定位槽 (a,b,dt) 全等、出参 float32 位型容差 rel/abs 1e-5。
#[test]
fn gseq_firstkey_fixed_vectors_from_real_constructor() {
    let text = std::fs::read_to_string(SUMMARY_GSEQ)
        .unwrap_or_else(|e| panic!("在档摘要读入失败 {SUMMARY_GSEQ}: {e}"));
    assert!(
        text.trim_end().ends_with("-- 断言 5/5 PASS"),
        "摘要自检须 5/5"
    );
    let mut cases: Vec<(
        Vec<(u32, f32)>,
        u32,
        u32,
        Vec<(u32, u32)>,
        Vec<(i64, u32, [i64; 3])>,
    )> = Vec::new();
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with("case=") {
            cases.push((Vec::new(), 0, 0, Vec::new(), Vec::new()));
        } else if t.starts_with("文件键=") {
            let case = cases.last_mut().expect("case 先于文件键");
            for tok in t
                .strip_prefix("文件键=")
                .unwrap()
                .split(" lt=")
                .next()
                .unwrap()
                .split_whitespace()
            {
                let (time, bits) = tok.split_once(':').expect("time:bits");
                case.0.push((
                    time.parse().unwrap(),
                    f32::from_bits(u32::from_str_radix(&bits[2..], 16).unwrap()),
                ));
            }
            let num = |key: &str| -> u32 {
                t.split(key)
                    .nth(1)
                    .unwrap()
                    .split_whitespace()
                    .next()
                    .unwrap()
                    .parse()
                    .unwrap()
            };
            case.1 = num("lt=");
            assert_eq!(num("gseq="), 0, "全部全局序列 0");
            case.2 = num("dur=");
            let seqs = t.split("seqs=[").nth(1).unwrap();
            let mut rest = seqs;
            while let Some(open) = rest.find('(') {
                let close = open + rest[open..].find(')').unwrap();
                let (a, b) = rest[open + 1..close].split_once(',').unwrap();
                case.3
                    .push((a.trim().parse().unwrap(), b.trim().parse().unwrap()));
                rest = &rest[close + 1..];
            }
        } else if t.starts_with("tg=") {
            let case = cases.last_mut().expect("case 先于采样行");
            let tg: i64 = t
                .split("tg=")
                .nth(1)
                .unwrap()
                .split_whitespace()
                .next()
                .unwrap()
                .parse()
                .unwrap();
            let out = u32::from_str_radix(
                t.split("out=0x")
                    .nth(1)
                    .unwrap()
                    .split_whitespace()
                    .next()
                    .unwrap(),
                16,
            )
            .unwrap();
            let slot = t.split("slot=[").nth(1).unwrap().split(']').next().unwrap();
            let slot: Vec<i64> = slot.split(',').map(|x| x.parse().unwrap()).collect();
            assert!(t.contains("ret=1"), "采样体写出参");
            case.4.push((tg, out, [slot[0], slot[1], slot[2]]));
        }
    }
    assert_eq!(cases.len(), 6, "摘要 6 例");
    let mut rows = 0usize;
    for (keys, lt, dur, seqs, samples) in &cases {
        let track = KeyTrackF32 {
            line_type: *lt,
            global_seq_id: 0,
            frames: keys
                .iter()
                .map(|&(time, v)| KeyFrameF32 {
                    time,
                    values: vec![v],
                    tangents: Vec::new(),
                })
                .collect(),
        };
        let durs = [*dur];
        for &(tg, out, slot) in samples {
            let times = [tg as u32];
            let c = ctx(0, &durs, &times);
            let site =
                locate(&track, &[], seqs, &c).unwrap_or_else(|| panic!("lt={lt} tg={tg} 应有定位"));
            assert_eq!(
                [site.a as i64, site.b as i64, i64::from(site.num)],
                slot,
                "lt={lt} tg={tg} 槽"
            );
            let got = sample_scalar(&track, &[], seqs, &c, 0.75).expect("写出参");
            assert!(
                close(got, f32::from_bits(out)),
                "lt={lt} tg={tg} 出参 {got:?} vs 引擎 {}",
                f32::from_bits(out)
            );
            rows += 1;
        }
    }
    assert_eq!(rows, 38, "摘要采样行数");
    // 第 57 轮 F 节「全局·首键前」同输入（首例首行）：引擎构造记录上的读数（anima_sampler_e0302 该向量已据此勘正）。
    let first = &cases[0].4[0];
    assert_eq!(first.0, 50);
    assert_eq!(first.1, 0x3f6d_b6db);
    assert_eq!(first.2, [0, 1, 50]);
}

/// 引擎 float32 中间量的对拍容差。
fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 1e-5 * (1.0 + a.abs().max(b.abs()))
}

// ═════════════════════════
// WARP 接线：无骨架模型逐帧换贴图
// ═════════════════════════

const SIZE: u32 = 32;
const CLEAR: wgpu::Color = wgpu::Color {
    r: 0.0,
    g: 0.0,
    b: 1.0,
    a: 1.0,
};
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
            eprintln!("SKIP_ENV: menu_layer_flipbook_e0303 WARP 测试空转绿——适配器不可得（{e:?}）");
            None
        }
    }
}

/// 清屏→模型绘制→回读中心像素。
fn center_pixel(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    renderer: &Model3dRenderer,
    view: &wgpu::TextureView,
    depth: &wgpu::TextureView,
    instanced: bool,
) -> [u8; 4] {
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("flipbook-enc"),
    });
    {
        let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("flipbook-clear"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(CLEAR),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
    }
    if instanced {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("world-material-test"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        renderer.draw_instances(&mut pass, 1);
    } else {
        renderer.render(&mut encoder, view, depth);
    }

    let padded = (SIZE * 4).next_multiple_of(256);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("flipbook-readback"),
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
    let row = (SIZE / 2) as usize;
    let col = (SIZE / 2) as usize;
    let start = row * padded as usize + col * 4;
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

/// 无骨架模型（`animate` 的骨架支提前返回）：翻页轨 `[(0,TEXS0),(500,TEXS1)]`——t<500 画红贴图、t≥500 画绿贴图
/// （有效纹理号的每帧更新不挂在无骨架提前返回之后）。
#[test]
fn warp_renderer_switches_texture_per_frame_without_skeleton() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let mut m = model_of(
        vec![mat(vec![layer(
            0,
            Some(flip(GSEQ_NONE, &[(0, 0), (500, 1)])),
        )])],
        vec![seq((0, 1000))],
    );
    m.textures = vec![tex("flip_red.blp"), tex("flip_green.blp")];
    let mesh = ModelMesh::build_menu(&m);
    assert_eq!(mesh.texture_paths.len(), 2, "静态 1＋翻页新增 1");
    assert_eq!(mesh.texture_paths[0], "flip_red.blp");
    assert_eq!(mesh.texture_paths[1], "flip_green.blp");
    let camera = SceneCamera {
        eye: [0.0, -120.0, 0.0],
        at: [0.0, 0.0, 0.0],
        fov: 0.9,
        near: 1.0,
        far: 35000.0,
    };
    let solid = |rgb: [u8; 3]| TexturePayload {
        width: 2,
        height: 2,
        rgba: vec![rgb[0], rgb[1], rgb[2], 255].repeat(4),
    };
    let textures = [solid(RED), solid(GREEN)];
    let mut r = Model3dRenderer::with_menu_skeleton(
        &device,
        &queue,
        wgpu::TextureFormat::Rgba8Unorm,
        &mesh,
        &camera,
        &textures,
        None,
        VertexNodeMap::default(),
    );
    assert!(!r.has_skeleton(), "无骨架");
    let extent = wgpu::Extent3d {
        width: SIZE,
        height: SIZE,
        depth_or_array_layers: 1,
    };
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("flipbook-target"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let depth = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("flipbook-depth"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth24Plus,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let depth_view = depth.create_view(&wgpu::TextureViewDescriptor::default());
    let empty: Vec<u32> = Vec::new();
    for (frame_ms, want) in [
        (0i64, RED),
        (250, RED),
        (499, RED),
        (500, GREEN),
        (750, GREEN),
        (999, GREEN),
        (300, RED),
    ] {
        r.render_animated_in_sequence(frame_ms, &empty);
        let px = center_pixel(&device, &queue, &r, &view, &depth_view, false);
        assert_eq!(
            &px[..3],
            &want[..],
            "frame_ms={frame_ms}：中心像素 {:?} vs 贴图色 {want:?}",
            &px[..3]
        );
        assert_eq!(px[3], 255);
    }
}

#[test]
fn world_instances_refresh_flipbook_and_composed_alpha_on_both_buffer_sizes() {
    use war3::model::{GeosetAnimation, KeyFrameF32, KeyTrackF32};
    use war3::render::entity_binding::ModelTransform;

    let Some((device, queue)) = warp_device() else {
        return;
    };
    let mut material = layer(0, Some(flip(GSEQ_NONE, &[(2000, 0), (2500, 1)])));
    material.alpha_track = Some(KeyTrackF32 {
        line_type: 0,
        global_seq_id: GSEQ_NONE,
        frames: [(2000, 1.0), (2500, 128.0 / 255.0)]
            .into_iter()
            .map(|(time, alpha)| KeyFrameF32 {
                time,
                values: vec![alpha],
                tangents: Vec::new(),
            })
            .collect(),
    });
    let mut model = model_of(vec![mat(vec![material])], vec![seq((2000, 3000))]);
    model.textures = vec![tex("red.blp"), tex("green.blp")];
    model.geoset_animations.push(GeosetAnimation {
        alpha: 128.0 / 255.0,
        flags: 0,
        color: [1.0; 3],
        geoset_id: 0,
        color_track: None,
        alpha_track: None,
    });
    let mesh = ModelMesh::build_world(&model, None);
    assert_eq!(mesh.texture_paths, ["red.blp", "green.blp"]);
    let camera = SceneCamera {
        eye: [0.0, -120.0, 0.0],
        at: [0.0; 3],
        fov: 0.9,
        near: 1.0,
        far: 35000.0,
    };
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let textures = [RED, GREEN].map(|rgb| TexturePayload {
        width: 2,
        height: 2,
        rgba: vec![rgb[0], rgb[1], rgb[2], 255].repeat(4),
    });
    let mut renderer = Model3dRenderer::new(&device, &queue, format, &mesh, &camera, &textures);
    let make_target = |format, usage| {
        device
            .create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d {
                    width: SIZE,
                    height: SIZE,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage,
                view_formats: &[],
            })
            .create_view(&wgpu::TextureViewDescriptor::default())
    };
    let view = make_target(
        format,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
    );
    let depth = make_target(
        wgpu::TextureFormat::Depth24Plus,
        wgpu::TextureUsages::RENDER_ATTACHMENT,
    );
    let matrix = Model3dRenderer::view_proj_of(&camera);
    let world = ModelTransform {
        translation: [0.0; 3],
        rotation_z: 0.0,
        scale: [1.0; 3],
    }
    .matrix();
    for (time, capacity, rgb, alpha) in [
        (0.0, 1, RED, 128),
        (500.0, 1, GREEN, 64),
        (750.0, 33, GREEN, 64),
        (1100.0, 1, RED, 128),
    ] {
        renderer.render_animated(time);
        renderer.write_instance_uniforms(&matrix, &vec![world; capacity]);
        let pixel = center_pixel(&device, &queue, &renderer, &view, &depth, true);
        assert_eq!(
            pixel,
            [rgb[0], rgb[1], rgb[2], alpha],
            "time={time}, capacity={capacity}"
        );
    }
}
