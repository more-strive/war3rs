//! E-0303 增补·菜单背景模型材质表语料锚（2026-11-25 进度评估取证窗）。
//!
//! 真档 `War3x.mpq!UI\Glues\MainMenu\MainMenu3D_exp\MainMenu3D_exp.mdx`（E-0233 事实①：
//! 798,240B）经产品面 `war3::mpq::Archive::read_file`＋`war3::model::parse` 逐几何集读出
//! 层0 `filter_mode`／`shading_flags`／层 alpha 与 GEOA 记录——E-0303 增补「模型路径
//! 材质注册链＋混合档实参」的资源侧输入面。
//!
//! 锚定的事实（任一失配即红）：
//! - 18 个几何集各接单层材质；层0 `filter_mode` 域 {0,1,3}：不透明 10 件、透明 3 件
//!   （Albatross／Chains_silver×2）、加色 5 件（Blue_Glow2／lensflare1Ax／Ice_Ice／
//!   grad1×2）——加色层带非 1 的层 alpha（0.72／0.23／0.35／0.55／0.39）。
//! - GEOA 仅 8 条记录；带 KGAO 轨的 5 件（gs1/2/15/16/17）单键在 Stand Alternate 起点
//!   （95333ms）取 0；加色 5 件中仅 gs6 有 GEOA（静态蓝色、无轨），余无记录。
//! - 我方可见度求值在 Stand 相位对 18 件全可见（无一件被 KGAO 隐藏）。
//!
//! `testdata/` 缺席=skip-with-reason 早退（套件惯例）。`--nocapture` 打印逐件表。

use std::path::Path;

use war3::model::MdlxModel;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::render::model3d::{MenuMaterial, ModelMesh};
use war3::render::GeosetAlphaTable;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

/// E-0233 事实①登记的档内字节数。
const MDX_BYTES: usize = 798_240;
/// 本窗实测并钉入的档内 sha256（摘要 `evidence/summaries/e0303-model-matreg.txt` E 节同值）。
const MDX_SHA256: &str = "d974d4863220d6efb91faa8c0052c051b11efacbd59b5016f24f07107304b8ec";

#[test]
fn material_state_matches_file_enum_and_device_flags() {
    let actual: Vec<_> = [0, 1, 2, 3, 4, 5, 6, 7, u32::MAX]
        .map(|filter| MenuMaterial::from_layer(filter, 0, 1.0))
        .into();
    assert_eq!(
        actual.iter().map(|s| s.blend_mode).collect::<Vec<_>>(),
        [0, 1, 2, 3, 3, 4, 0, 0, 0]
    );
    assert_eq!(
        actual.iter().map(|s| s.render_flags).collect::<Vec<_>>(),
        [0, 0, 8, 10, 10, 10, 10, 0, 0]
    );
    // 深度写关闭位的 shading 来源＝位 7（0x80），非 bit31（E-0303 第 70 轮增补事实 F，2026-11-30 M4 勘正；
    // 旧锚 (1<<31)→8、0x8000_0070→30、0x8f→0 作废）。filter=1 不自带深度写位。
    for (shading, flags) in [
        (0x10, 16),
        (0x20, 2),
        (0x40, 4),
        (0x80, 8),
        (1 << 31, 0),
        (0x8000_0070, 22),
        (0x8f, 8),
    ] {
        assert_eq!(
            MenuMaterial::from_layer(1, shading, 1.0).render_flags,
            flags
        );
    }
    assert_eq!(MenuMaterial::from_layer(3, 16, 0.5).layer_alpha, 127);
}

#[test]
fn sha256_fips_vector() {
    // FIPS 180-4 标准向量（"abc"）——实现自检（本测试首版手抄压缩轮曾写错）。
    assert_eq!(
        sha256::hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

/// 自足 SHA-256（FIPS 180-4；crate 默认无 sha2 依赖，沿语料锚测试同款口径）。
mod sha256 {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    pub fn hex(data: &[u8]) -> String {
        let mut h: [u32; 8] = [
            0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
            0x5be0cd19,
        ];
        let bitlen = (data.len() as u64) * 8;
        let mut msg = data.to_vec();
        msg.push(0x80);
        while msg.len() % 64 != 56 {
            msg.push(0);
        }
        msg.extend_from_slice(&bitlen.to_be_bytes());
        for chunk in msg.chunks(64) {
            let mut w = [0u32; 64];
            for (i, c) in chunk.chunks(4).enumerate() {
                w[i] = u32::from_be_bytes([c[0], c[1], c[2], c[3]]);
            }
            for i in 16..64 {
                let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
                let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
                w[i] = w[i - 16]
                    .wrapping_add(s0)
                    .wrapping_add(w[i - 7])
                    .wrapping_add(s1);
            }
            let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
                (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
            for i in 0..64 {
                let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
                let ch = (e & f) ^ ((!e) & g);
                let t1 = hh
                    .wrapping_add(s1)
                    .wrapping_add(ch)
                    .wrapping_add(K[i])
                    .wrapping_add(w[i]);
                let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
                let maj = (a & b) ^ (a & c) ^ (b & c);
                let t2 = s0.wrapping_add(maj);
                hh = g;
                g = f;
                f = e;
                e = d.wrapping_add(t1);
                d = c;
                c = b;
                b = a;
                a = t1.wrapping_add(t2);
            }
            let v = [a, b, c, d, e, f, g, hh];
            for (x, y) in h.iter_mut().zip(v) {
                *x = x.wrapping_add(y);
            }
        }
        h.iter().map(|x| format!("{x:08x}")).collect()
    }
}

fn load_bg_model() -> Option<MdlxModel> {
    let path = Path::new(INSTALL).join("War3x.mpq");
    if !path.exists() {
        eprintln!("skip-with-reason: corpus missing: {}", path.display());
        return None;
    }
    let crypt = CryptTable::new();
    let Ok(mut arch) = Archive::open(&path) else {
        eprintln!("skip-with-reason: War3x.mpq open failed");
        return None;
    };
    let Ok(data) = arch.read_file(
        &crypt,
        b"UI\\Glues\\MainMenu\\MainMenu3D_exp\\MainMenu3D_exp.mdx",
    ) else {
        eprintln!("skip-with-reason: MainMenu3D_exp.mdx extract failed");
        return None;
    };
    let digest = sha256::hex(&data);
    println!("MDX bytes={} sha256={}", data.len(), digest);
    assert_eq!(data.len(), MDX_BYTES, "档内字节数锚（E-0233 事实①）");
    assert_eq!(digest, MDX_SHA256, "档内 sha256 锚（E-0303 增补 E 节）");
    match war3::model::parse(&data) {
        Ok(m) => Some(m),
        Err(e) => {
            eprintln!("skip-with-reason: parse failed: {e}");
            None
        }
    }
}

#[test]
fn menu_bg_material_table_anchor() {
    let Some(m) = load_bg_model() else {
        return;
    };
    assert_eq!(m.geosets.len(), 18);
    assert_eq!(m.materials.len(), 14);
    assert!(
        m.materials.iter().all(|x| x.layers.len() == 1),
        "全单层材质"
    );

    // 几何集→材质号。
    let gs_mat: Vec<u32> = m.geosets.iter().map(|g| g.material_index()).collect();
    assert_eq!(
        gs_mat,
        [8, 3, 13, 3, 0, 1, 2, 4, 5, 6, 7, 9, 10, 11, 12, 6, 0, 1]
    );
    // 材质→(层0 filter_mode, shading_flags, 层 alpha, 纹理文件名)。
    let expected: [(u32, u32, f32, &str); 14] = [
        (0, 0, 1.0, "Iceberg_New.blp"),
        (0, 0, 1.0, "Ice_Natural01.blp"),
        (3, 161, 0.72, "Blue_Glow2.blp"),
        (0, 0, 1.0, "SnowyRocksdull2.blp"),
        (3, 33, 0.23, "lensflare1Ax.blp"),
        (3, 16, 0.35, "Ice_Ice.blp"),
        (1, 16, 1.0, "Chains_silver.blp"),
        (0, 0, 1.0, "Ice_Icedull.blp"),
        (1, 0, 1.0, "Albatross.blp"),
        (0, 0, 1.0, "FrostWyrm.blp"),
        (3, 33, 0.55, "grad1.blp"),
        (3, 33, 0.39, "grad1.blp"),
        (0, 1, 1.0, "SKY2.blp"),
        (0, 0, 1.0, "Iceberg_New.blp"),
    ];
    println!(
        "geosets={} materials={} textures={} geoas={}",
        m.geosets.len(),
        m.materials.len(),
        m.textures.len(),
        m.geoset_animations.len()
    );
    for (mi, mat) in m.materials.iter().enumerate() {
        let l = &mat.layers[0];
        let path = &m.textures[l.texture_id as usize].path;
        let (ef, es, ea, en) = expected[mi];
        assert_eq!(l.filter_mode, ef, "mat[{mi}] filter_mode");
        assert_eq!(l.shading_flags, es, "mat[{mi}] shading_flags");
        assert!(
            (l.alpha_f32 - ea).abs() < 1e-6,
            "mat[{mi}] alpha {} vs {ea}",
            l.alpha_f32
        );
        assert!(path.ends_with(en), "mat[{mi}] texture {path:?} vs {en}");
        println!(
            "  mat[{mi:2}] filter_mode={} shading_flags={:3} alpha={:.4} tex={}",
            l.filter_mode,
            l.shading_flags,
            l.alpha_f32,
            path.rsplit('\\').next().unwrap_or(path)
        );
    }

    // GEOA 记录：(几何集号, flags, KGAO 单键 (时刻, 值))。
    let mut geoa: Vec<(u32, u32, Option<(u32, f32)>)> = Vec::new();
    for a in &m.geoset_animations {
        assert!(
            (a.alpha - 1.0).abs() < 1e-6,
            "gs{} 静态 alpha=1",
            a.geoset_id
        );
        assert!(a.color_track.is_none(), "gs{} KGAC 零轨", a.geoset_id);
        let key = a.alpha_track.as_ref().map(|t| {
            assert_eq!(t.frames.len(), 1, "gs{} KGAO 单键", a.geoset_id);
            assert_eq!(t.global_seq_id, 0xffff_ffff, "gs{} 非全局轨", a.geoset_id);
            (t.frames[0].time, t.frames[0].values[0])
        });
        if let Some(k) = &key {
            assert_eq!(
                k.0, 95_333,
                "gs{} KGAO 键时刻=Stand Alternate 起点",
                a.geoset_id
            );
            assert_eq!(k.1, 0.0, "gs{} KGAO 键值=0", a.geoset_id);
        }
        geoa.push((a.geoset_id, a.flags, key));
        println!(
            "  GEOA gs[{:2}] flags={} color=({:.6},{:.6},{:.6}) kgao={}",
            a.geoset_id,
            a.flags,
            a.color[0],
            a.color[1],
            a.color[2],
            key.map(|k| format!("t={} v={}", k.0, k.1))
                .unwrap_or_else(|| "none".into())
        );
    }
    let ids: Vec<u32> = geoa.iter().map(|g| g.0).collect();
    assert_eq!(ids, [1, 2, 6, 12, 13, 15, 16, 17]);
    for &(gid, flags, key) in &geoa {
        let want_flags = if matches!(gid, 6 | 12 | 13) { 2 } else { 0 };
        assert_eq!(flags, want_flags, "gs{gid} GEOA flags");
        assert_eq!(
            key.is_some(),
            matches!(gid, 1 | 2 | 15 | 16 | 17),
            "gs{gid} KGAO 有无"
        );
    }
    for (gid, want) in [
        (6u32, [0.0f32, 18.0 / 255.0, 1.0]),
        (12, [92.0 / 255.0, 40.0 / 255.0, 150.0 / 255.0]),
        (13, [40.0 / 255.0, 118.0 / 255.0, 66.0 / 255.0]),
    ] {
        let a = m
            .geoset_animations
            .iter()
            .find(|a| a.geoset_id == gid)
            .unwrap_or_else(|| panic!("gs{gid} GEOA 记录在档"));
        for c in 0..3 {
            assert!(
                (a.color[c] - want[c]).abs() < 1e-6,
                "gs{gid} 静态色[{c}] {} vs {}",
                a.color[c],
                want[c]
            );
        }
    }

    // 经实际网格构建接出层0 状态，断言几何集的材质索引而非直接重读测试表。
    let mesh = ModelMesh::build(&m);
    let actual = |gid| {
        let i = mesh.part_geoset.iter().position(|&id| id == gid).unwrap();
        mesh.parts[i].menu_material
    };
    // E-0304 契约 4 追加面：层 shading bit0（Unshaded）——gs6(0xa1)/gs7(0x21)/gs12/gs13(0x21) 为真，gs8(0x10) 否。
    for (gid, alpha, flags, unshaded) in [
        (6, 183, 10, true),
        (7, 58, 10, true),
        (8, 89, 26, false),
        (12, 140, 10, true),
        (13, 99, 10, true),
    ] {
        assert_eq!(
            actual(gid),
            MenuMaterial {
                blend_mode: 3,
                layer_alpha: alpha,
                render_flags: flags,
                unshaded
            },
            "gs{gid}"
        );
    }
    for (gid, flags) in [(0, 0), (9, 16), (15, 16)] {
        assert_eq!(
            actual(gid),
            MenuMaterial {
                blend_mode: 1,
                layer_alpha: 255,
                render_flags: flags,
                unshaded: false
            },
            "gs{gid}"
        );
    }

    // 我方可见度求值：Stand 相位 18 件全可见；Stand Alternate 下带 KGAO 轨的 5 件隐藏。
    let part_geosets: Vec<u32> = (0..18).collect();
    let tbl = GeosetAlphaTable::build(&m, &part_geosets);
    let none: &[u32] = &[];
    for &t in &[0.0f32, 15.0, 5000.0, 30000.0] {
        let hidden = tbl.hidden_parts(0, t as i64, none);
        assert!(
            hidden.is_empty(),
            "Stand t={t} 我方隐藏件={hidden:?}（应为空）"
        );
    }
    let hidden_alt = tbl.hidden_parts(1, 0, none);
    assert_eq!(hidden_alt, [1, 2, 15, 16, 17], "Stand Alternate 隐藏件");
    println!("our-eval: Stand t=0/15/5000/30000 hidden=[] ; Stand Alternate hidden={hidden_alt:?}");
}
