//! cliff 带（H/L 码路）／字母码路带的放置·变换·吸附·绘制形验收（w44⑥ 写码窗；E-0300
//! 增补八 E 节 1–8 纯消费；零新 REA job）。
//!
//! 证据契约=`crates/war3/src/render/terrain_cliff_band.rs` 与
//! `crates/war3/src/render/terrain_cliff_draw.rs` 模块文档；预期值=探针机械生成（不手算）：
//! - `evidence/parsers/e0300-w44f-cliffband-probe.py`（任务书三图 Booty Bay／Lost Temple／
//!   DotA v6.83d 真档：独立 Python 实现 格记录→法线载荷→枚举→放置→变换→吸附→类型纹理→发射序；
//!   复用 w44d 模型探针与 w44e 位级模型，自检对合已登记摘要）；摘要
//!   `evidence/summaries/e0300-w44f-cliffband-probe.txt` 双跑 ALL-MATCH。
//! - 位型锚（I-N-1／2／4）转录自已登记 `evidence/summaries/e0300-w44e-matrix-probe.txt`
//!   （探针自检已把 R／Mv／Mn 与该摘要行机械对合）。
//!
//! 验收面：
//! 1. 静态锚：地址、常量位型、角 `bfc90fdb`、`z(L)=128·L−256`、方位表放置偏移（+8/+0xc）；
//! 2. 矩阵原语位型锚（R／Mv／Mn／顶点／法线）＋I-S 式的独立重算对拍；
//! 3. 吸附门／回写门／双线性样例（I-N-4）；世界→格与 cvttss2si 边界；矩形层号域内外；
//! 4. 三图：变换后／吸附后几何规范串 sha256、cliff 纹理面发射序 sha256、阴影投影节点段
//!    sha256、各类计数＝探针逐项相等；旗=0 重放置后几何逐位不变；
//! 5. 对局入口：`SCENE-CLIFFBAND` 审计行＝探针 Booty Bay 钉值；`SCENE-CLIFFMODEL` 尾巴更新。
//!
//! 边界声明：以上为放置·变换·吸附的数据面与设备调用边界上的发射序等价验证；带**不入呈现**
//! （w44⑧ 起设备层调用边界、裙边空操作、重放置后处理已落；注册表沿留项＝`ShadowProjection`
//! 的呈现：投影 pass／回退绘制的设备状态未取证），不宣称原版带外观。边界角法线载荷为继承未决（E-0298 六期 T）：取到它的吸附法线以 `?`
//! 入规范串、不入哈希。

mod common;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use common::sha256;
use war3::assetflow::AssetFlow;
use war3::mapload::{parse_w3e_terrain, MapArchive};
use war3::render::terrain_cliff_band::{
    bilinear, build_cliff_band, build_cliff_band_observed, cvttss2si, dispatch_dirty_bit0,
    entry_geom_lines, geom_text, geom_text_from, mat_axis_angle, mat_compose, mat_identity,
    mat_rotate_into, mat_transform, mat_translate, near_corner_gate, rect_layer_range,
    world_to_cell, writeback_gate, BandIssue, CliffBandCtx, CliffEntry, EntryKind, GeomStage,
    CELL_KEY_MASK, CELL_UNITS, CORNER_DX, CORNER_DY, DEFAULT_BUCKET_COLOR, DEG_TO_RAD,
    FN_AXIS_ANGLE, FN_BILINEAR, FN_CORNER_HEIGHT, FN_DIRTY_DISPATCH, FN_IDENTITY_EAX,
    FN_IDENTITY_VOID, FN_MAT_COMPOSE, FN_MAT_ROTATE_INTO, FN_MAT_TRANSFORM, FN_MAT_TRANSLATE,
    FN_NORMAL_REFRESH, FN_PLACE_HL, FN_PLACE_LETTER, FN_RECT_LAYERS, FN_REPLACE_BLOCK,
    FN_SNAP_ENTRY, FN_SNAP_VERTEX, FN_TRANSFORM_ENTRY, FN_WORLD_TO_CELL, GATE_HI, GATE_LO,
    LAYER_ADDENDUM, NEAR_GATE, PLACE_ANGLE, PLACE_ANGLE_DEG, PLACE_AXIS, WRITEBACK_EPS,
};
use war3::render::terrain_cliff_draw::{
    cliff_face_plan, plan_counts, plan_text, shadow_projection_plan, texture_key_text, DrawPass,
};
use war3::render::terrain_cliff_model::TextureKey;
use war3::render::terrain_cliff_types::{CliffTypesTable, CLIFF_TYPES_SLK_PATH};
use war3::render::terrain_geoset::GEOSET_UNSUPPORTED;
use war3::render::terrain_model_load::{load_terrain_models, orientation_index, ORIENTATION_TABLE};
use war3::render::terrain_normal::{
    loadtail_normal_pass, CornerRecordLoad, CONST_LAYER_ADDENDUM, CONST_QUANT_BIAS,
    CONST_QUANT_SCALE, CONST_STEP_128, CONST_XY_OFFSET, CONST_Z_OFFSET, S_TYPE_TABLE,
};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const DOTA: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/DotA v6.83d.w3x"
);
const CASCADE: [&str; 4] = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"];
const LAYER_CAP: u8 = 15;

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn text_sha256(s: &str) -> String {
    hex(&sha256(s.as_bytes()))
}

fn hxs(v: &[f32]) -> String {
    v.iter()
        .map(|x| format!("{:08x}", x.to_bits()))
        .collect::<Vec<_>>()
        .join(" ")
}

fn corpus_ready() -> bool {
    Path::new(CORPUS).join("war3.mpq").exists()
}

fn skip_env(reason: &str) {
    eprintln!("SKIP_ENV: {reason}（本测试空转绿）");
}

/// 三图钉值（探针摘要逐行转录）。
struct MapPin {
    label: &'static str,
    map: Option<&'static str>,
    file: Option<&'static str>,
    dims: (u32, u32),
    origin: (f32, f32),
    ref_ids: &'static [&'static str],
    /// (hl 条目, 字母条目, 节点, 顶点, 有条目的块数)。
    entries: (u32, u32, u32, u32, u32),
    /// (近角 snap 数, z 回写数, 双线性门不过数, 越界数, 边界角占位数)。
    snap: (u32, u32, u32, u32, u32),
    /// (类型纹理 Resolved 数, 缺省桶数)。
    type_tex: (usize, usize),
    geom_post_sha: &'static str,
    geom_final_sha: &'static str,
    /// (ops, binds, emits, draws, ends)。
    face: (u32, u32, u32, u32, u32),
    plan_sha: &'static str,
    /// (节点发射数, 绘制数)。
    shadow: (u32, u32),
    shadow_sha: &'static str,
    /// 首个 H/L 码路条目：序、格、方位、类型号、名。
    first_hl: (u32, u32, u32, u32, u32, &'static str),
}

const MAPS: &[MapPin] = &[
    MapPin {
        label: "(2)BootyBay.w3m",
        map: Some("(2)BootyBay.w3m"),
        file: None,
        dims: (193, 97),
        origin: (-12544.0, -6400.0),
        ref_ids: &["CLdi", "CLgr"],
        // W12-2（增补十一 B.5，FUN_6f72d1d0 4-角/格勘正）独立探针重钉；旧 1-角/格 (12,2393,2405,51275,442) 作废。
        entries: (20, 2393, 2413, 51531, 444),
        snap: (11690, 18886, 0, 0, 190),
        type_tex: (1, 0),
        geom_post_sha: "df2a217efe188f51b14d1b6672049c39177231bba11ffd8ded60d0639753713e",
        geom_final_sha: "f8ac27d570e661227b819d524ea397be1f2f67877a88617587b3fb3e6a520922",
        face: (19748, 2413, 2413, 2413, 2413),
        plan_sha: "9a4d9dfa0611a922287e2408cb55cf7dcb9c71dbbda1003e39baad98a5701302",
        shadow: (2413, 2413),
        shadow_sha: "252626412b9f8b54c209417574781a3ca5b46a8cef5f646b02d16d3463a0ec7b",
        first_hl: (
            399,
            56,
            29,
            13,
            1,
            "Doodads\\Terrain\\CliffTrans\\CliffTransALHB0.mdl",
        ),
    },
    MapPin {
        label: "(4)LostTemple.w3m",
        map: Some("(4)LostTemple.w3m"),
        file: None,
        dims: (161, 161),
        origin: (-9984.0, -10496.0),
        ref_ids: &["CLdi", "CLgr", "CYsq"],
        // W12-2（增补十一 B.5，FUN_6f72d1d0 4-角/格勘正）独立探针重钉；旧 1-角/格 (28,3154,3182,64702,586) 作废。
        entries: (58, 3154, 3212, 65652, 592),
        snap: (15450, 47590, 0, 0, 247),
        type_tex: (1, 0),
        geom_post_sha: "5d9a620e32ed1dadd5db2ad2b5bb0513f25d2b2130103ca7836bb70dee33d449",
        geom_final_sha: "9895c886461de6d22b9fb2c67aa94f042949760768d4c8c85a389d7e38787abd",
        face: (26288, 3212, 3212, 3212, 3212),
        plan_sha: "c8557430d9a2c36798cb54b88d1b9d56e16aa40d8e274f45807d98de6b30bd1a",
        shadow: (3212, 3212),
        shadow_sha: "a17144a3f960eafb06be1c70da4520fae456def77654325c18231f13e1cc1373",
        first_hl: (
            347,
            63,
            22,
            9,
            1,
            "Doodads\\Terrain\\CliffTrans\\CliffTransLHBA0.mdl",
        ),
    },
    MapPin {
        label: "DotA v6.83d.w3x",
        map: None,
        file: Some(DOTA),
        dims: (129, 129),
        origin: (-8192.0, -8192.0),
        ref_ids: &["CCgr", "CCdi"],
        // W12-2（增补十一 B.5，FUN_6f72d1d0 4-角/格勘正）独立探针重钉；旧 1-角/格 (39,2153,2192,46490,378) 作废。
        entries: (79, 2154, 2233, 47772, 387),
        snap: (11065, 907, 0, 0, 957),
        type_tex: (2, 0),
        geom_post_sha: "f0b7c222d449f46f07f086f1e38cac127fa2a0600d065fef749e8e3455f3a971",
        geom_final_sha: "0df8a0ef11067aae430db5b1e26dd1ebcf8ef90e2255ec25c6846755f5fbf8c4",
        face: (18251, 2233, 2233, 2233, 2233),
        plan_sha: "a884d6fd86e0b1b7ff55a5076cf8982433aad27eecc0e8b3bf153dd609d39977",
        shadow: (2233, 2233),
        shadow_sha: "7b4d7318e38f568620d131ae23dd1e731f7eebe69676c6b579a8b43ce7c2ab2f",
        first_hl: (
            22,
            43,
            3,
            12,
            1,
            "Doodads\\Terrain\\CliffTrans\\CliffTransBHLA0.mdl",
        ),
    },
];

/// Booty Bay 入口审计行（W12-2 增补十一 B.5 `FUN_6f72d1d0` 4-角/格独立探针重钉；
/// 旧 1-角/格 blocks=442/hl12/nodes=2405 作废；`gl=` 保持 W11 钉值）。
const BOOTY_AUDIT: &str =
    "SCENE-CLIFFBAND blocks=444 entries=hl20,letter2393 nodes=2413 vertices=51531 \
snap=near11690,write18886,gate0,oob0,pending190 type-tex=R1,D0 face=ops19748,binds2413,emits2413,\
draws2413 shadow=nodes2413,draws2413 geom-post=df2a217e geom=f8ac27d5 face-sha=9a4d9dfa \
shadow-sha=25262641 skirt=gate0,calls2413 replace-upload=off wire=unreachable mask-tex=1152 \
gl=proj(rec0,unit1,blend2,alpha4,eff3f)+fb(class4,rec8,fmt2,eff37) body-draws=2413 \
shadow-data-present=yes shadow-presented=no lighting-consumed=no \
shadow-pending=shadow-pixel-grid-writer seam-special=2433 seam-points=9732 seam-unmatched=0 \
seam-over=0 seam-max=0.000 seam-sha=e14b0b38793d611ca6cbd1659512f012b5c8e5e3506d53ca921b95f6ddc4431e";

/// 地址锚与常量位型（探针「常量与静态表」节）。
#[test]
fn static_anchors_and_constant_bits() {
    assert_eq!(FN_AXIS_ANGLE, 0x6f1ad5f0);
    assert_eq!(FN_MAT_COMPOSE, 0x6f1ab770);
    assert_eq!(FN_MAT_TRANSLATE, 0x6f1ade60);
    assert_eq!(FN_MAT_ROTATE_INTO, 0x6f1ad590);
    assert_eq!(FN_MAT_TRANSFORM, 0x6f1ab630);
    assert_eq!(FN_IDENTITY_EAX, 0x6f0d0af0);
    assert_eq!(FN_IDENTITY_VOID, 0x6f729040);
    assert_eq!(FN_TRANSFORM_ENTRY, 0x6f73e130);
    assert_eq!(FN_PLACE_HL, 0x6f742080);
    assert_eq!(FN_PLACE_LETTER, 0x6f73f610);
    assert_eq!(FN_RECT_LAYERS, 0x6f726380);
    assert_eq!(FN_SNAP_ENTRY, 0x6f714650);
    assert_eq!(FN_SNAP_VERTEX, 0x6f714520);
    assert_eq!(FN_WORLD_TO_CELL, 0x6f722900);
    assert_eq!(FN_CORNER_HEIGHT, 0x6f7279d0);
    assert_eq!(FN_BILINEAR, 0x6f72c2f0);
    assert_eq!(FN_REPLACE_BLOCK, 0x6f73f750);
    assert_eq!(FN_DIRTY_DISPATCH, 0x6f721a50);
    assert_eq!(FN_NORMAL_REFRESH, 0x6f741770);
    assert_eq!(DEG_TO_RAD.to_bits(), 0x3c8e_fa35);
    assert_eq!(PLACE_ANGLE_DEG.to_bits(), 0xc2b4_0000);
    assert_eq!(CELL_UNITS.to_bits(), 0x4300_0000);
    assert_eq!(CONST_XY_OFFSET.to_bits(), 0x47c0_0000);
    assert_eq!(CONST_Z_OFFSET.to_bits(), 0x45c0_0000);
    assert_eq!(CONST_QUANT_BIAS.to_bits(), 0x4700_0000);
    assert_eq!(CONST_QUANT_SCALE.to_bits(), 0x3c00_0000);
    assert_eq!(
        war3::render::terrain_cliff_band::INV_CELL.to_bits(),
        0x3c00_0000
    );
    assert_eq!(GATE_LO.to_bits(), 0xba83_126f);
    assert_eq!(GATE_HI.to_bits(), 0x3f80_20c5);
    assert_eq!(NEAR_GATE.to_bits(), 0x4080_0000);
    assert_eq!(WRITEBACK_EPS.to_bits(), 0x3480_0000);
    assert_eq!(WRITEBACK_EPS, 2.0f32.powi(-22));
    assert_eq!(LAYER_ADDENDUM.to_bits(), 0xc380_0000);
    assert_eq!(CONST_LAYER_ADDENDUM, LAYER_ADDENDUM);
    assert_eq!(CONST_STEP_128, CELL_UNITS);
    assert_eq!(CELL_KEY_MASK, 0x3_ffff);
    assert_eq!(DEFAULT_BUCKET_COLOR, 0xffff_0000);
    assert_eq!((CORNER_DX, CORNER_DY), ([0, 1, 0, 1], [0, 0, 1, 1]));
    assert_eq!(PLACE_AXIS, [0.0, 0.0, 1.0]);
    assert_eq!(S_TYPE_TABLE, [0, 0, 0, 2, 2, 0, 2, 2]);
    // 角=(π/180)f32×(−90.0)f32（I-N-1：bfc90fdb）。
    assert_eq!(PLACE_ANGLE.to_bits(), 0xbfc9_0fdb);
    assert_eq!(PLACE_ANGLE, DEG_TO_RAD * PLACE_ANGLE_DEG);
    assert_eq!(PLACE_ANGLE.to_bits(), (-1.5707964f32).to_bits());
    // z(L)=f32(L)×128.0+(−256.0)（I-N-1）。
    for (layer, bits) in [
        (0u32, 0xc380_0000u32),
        (1, 0xc300_0000),
        (2, 0x0000_0000),
        (3, 0x4300_0000),
        (7, 0x4420_0000),
        (15, 0x44d0_0000),
    ] {
        assert_eq!(
            (layer as f32 * CELL_UNITS + LAYER_ADDENDUM).to_bits(),
            bits,
            "z(层 {layer})"
        );
    }
    // 方位表放置偏移＝+8/+0xc（FUN_6f742080 读 0x6fa58410/414；增补八 I-N-3 (F8,Fc)）；
    // +0x10/+0x14＝条目范围偏移（FUN_6f713700 读 0x6fa58418/41c）。w44④ 旧标注对调→本刀对账补丁。
    let place: Vec<(i32, i32)> = ORIENTATION_TABLE
        .iter()
        .map(|o| (o.place_x, o.place_y))
        .collect();
    assert_eq!(
        place,
        vec![
            (0, 0),
            (-1, 0),
            (0, 0),
            (-1, 0),
            (0, -1),
            (0, 0),
            (0, -1),
            (0, 0),
            (0, 0),
            (-1, 0),
            (0, 0),
            (-1, 0),
            (0, -1),
            (0, 0),
            (0, -1),
            (0, 0)
        ]
    );
    let range: Vec<(i32, i32)> = ORIENTATION_TABLE
        .iter()
        .map(|o| (o.range_dx, o.range_dy))
        .collect();
    assert_eq!(
        range,
        vec![
            (1, 0),
            (-1, 0),
            (1, 0),
            (-1, 0),
            (0, -1),
            (0, 1),
            (0, -1),
            (0, 1),
            (1, 0),
            (-1, 0),
            (1, 0),
            (-1, 0),
            (0, -1),
            (0, 1),
            (0, -1),
            (0, 1)
        ]
    );
    // 字段名（w44⑥ 对账补丁）：place_x/place_y＝放置偏移（+8/+0xc），range_dx/range_dy＝条目范围偏移。
    assert_eq!(
        (ORIENTATION_TABLE[1].place_x, ORIENTATION_TABLE[1].range_dx),
        (-1, -1)
    );
    assert_eq!(
        (ORIENTATION_TABLE[4].place_y, ORIENTATION_TABLE[4].range_dy),
        (-1, -1)
    );
    assert_eq!(
        ORIENTATION_TABLE[0].mirror, *b"RLAA",
        "镜像串随表钉值，本链不消费"
    );
}

/// 矩阵原语位型锚（I-N-2 cliff 形；位置 (1234.5, −567.25, 0.0)）＋I-S 式独立重算。
#[test]
fn matrix_primitive_bit_anchors() {
    let pos = [1234.5f32, -567.25, 0.0];
    let r = mat_axis_angle(PLACE_ANGLE, PLACE_AXIS, true);
    assert_eq!(
        hxs(&r),
        "b33bbd2e bf800000 00000000 00000000 3f800000 b33bbd2e 00000000 00000000 \
         00000000 00000000 3f7fffff 00000000 00000000 00000000 00000000 3f800000"
    );
    // FUN_6f73e130：Mv＝恒等→恒等（冗余）→平移写入→绕轴旋转；Mn＝恒等→绕轴旋转。
    let mut mv = mat_identity();
    mat_translate(&mut mv, pos);
    mat_rotate_into(&mut mv, PLACE_ANGLE, PLACE_AXIS, true);
    assert_eq!(
        hxs(&mv),
        "b33bbd2e bf800000 00000000 00000000 3f800000 b33bbd2e 00000000 00000000 \
         00000000 00000000 3f7fffff 00000000 449a5000 c40dd000 00000000 3f800000"
    );
    let mut mn = mat_identity();
    mat_rotate_into(&mut mn, PLACE_ANGLE, PLACE_AXIS, true);
    assert_eq!(hxs(&mn), hxs(&r));
    assert_eq!(
        hxs(&mat_transform(&mv, [0.0, 0.0, 0.0])),
        "449a5000 c40dd000 00000000"
    );
    assert_eq!(
        hxs(&mat_transform(&mn, [0.0, 0.0, 1.0])),
        "00000000 00000000 3f7fffff"
    );
    // I-S 导出式的独立重算（FUN_6f1ab770／6f1ade60／6f1ab630 逐槽）。
    let a = [
        0.5f32, -1.25, 3.0, 0.0, 4.0, 0.25, -0.5, 0.0, 1.0, 2.0, -3.0, 0.0, 10.0, -20.0, 30.0, 1.0,
    ];
    let b = [
        0.75f32, 0.5, -2.0, 0.0, -0.125, 1.5, 0.75, 0.0, 2.5, -1.0, 0.5, 0.0, -4.0, 6.0, 8.0, 1.0,
    ];
    let out = mat_compose(&a, &b);
    for i in 0..4 {
        for j in 0..4 {
            let expect = ((a[j] * b[4 * i] + a[4 + j] * b[4 * i + 1]) + a[8 + j] * b[4 * i + 2])
                + a[12 + j] * b[4 * i + 3];
            assert_eq!(
                out[4 * i + j].to_bits(),
                expect.to_bits(),
                "out[{}]",
                4 * i + j
            );
        }
    }
    let mut m = a;
    mat_translate(&mut m, [3.0, -7.0, 0.5]);
    let expect12 = ((a[4] * -7.0 + 3.0 * a[0]) + a[8] * 0.5) + a[12];
    let expect13 = ((a[1] * 3.0 + a[5] * -7.0) + a[9] * 0.5) + a[13];
    let expect14 = ((a[2] * 3.0 + a[6] * -7.0) + a[10] * 0.5) + a[14];
    assert_eq!(
        [m[12].to_bits(), m[13].to_bits(), m[14].to_bits()],
        [expect12.to_bits(), expect13.to_bits(), expect14.to_bits()]
    );
    for k in 0..12 {
        assert_eq!(m[k].to_bits(), a[k].to_bits(), "平移只写 12/13/14：m[{k}]");
    }
    let v = [1.5f32, -2.25, 0.75];
    let t = mat_transform(&m, v);
    assert_eq!(
        hxs(&t),
        hxs(&[
            (((m[4] * v[1]) + (v[0] * m[0])) + (m[8] * v[2])) + m[12],
            (((m[1] * v[0]) + (m[5] * v[1])) + (m[9] * v[2])) + m[13],
            (((m[2] * v[0]) + (m[6] * v[1])) + (m[10] * v[2])) + m[14],
        ])
    );
    // B 先作用、A 后作用（A 节）：v·(A⊗B) = (v·B)·A。
    let ab = mat_compose(&a, &b);
    let lhs = mat_transform(&ab, v);
    let rhs = mat_transform(&a, mat_transform(&b, v));
    assert_eq!(hxs(&lhs), hxs(&rhs));
    // 恒等阵上直接得平移。
    let mut id = mat_identity();
    mat_translate(&mut id, pos);
    assert_eq!(hxs(&id[12..15]), hxs(&pos));
    // normalize=0 支（轴按 1/F(sqrt_d(D(len2))) 归一）：z 轴已是单位向量 ⇒ 与 normalize=1 同值。
    assert_eq!(
        hxs(&mat_axis_angle(0.5, [0.0, 0.0, 1.0], false)),
        hxs(&mat_axis_angle(0.5, [0.0, 0.0, 1.0], true))
    );
    // 非单位轴归一后与显式单位轴一致（位级：inv·x 等于单位分量）。
    let (x, y, z) = (3.0f32, 4.0, 5.0);
    let len2 = (y * y + x * x) + (z * z);
    let inv = 1.0f32 / (len2 as f64).sqrt() as f32;
    assert_eq!(
        hxs(&mat_axis_angle(0.5, [x, y, z], false)),
        hxs(&mat_axis_angle(0.5, [inv * x, inv * y, inv * z], true))
    );
}

/// 吸附门／回写门／双线性样例（I-N-4）与世界→格边界。
#[test]
fn snap_gates_bilinear_and_world_to_cell_faces() {
    // 近角门：flag≠0 时 a=min(|dx|,|dx−128|)、c=min(|dy|,|dy−128|)，4.0≤a 或 4.0≤c（或无序）→不吸。
    assert!(near_corner_gate(1.0, 1.0));
    assert!(near_corner_gate(3.9, 125.0), "|dx−128|=3<4");
    assert!(!near_corner_gate(4.0, 64.0), "恰 4 不过");
    assert!(near_corner_gate(-1.0, 129.0));
    assert!(!near_corner_gate(64.0, 64.0));
    assert!(!near_corner_gate(f32::NAN, 1.0), "NaN 不吸");
    // 回写门：eps>|新−旧| 不回写（差恰等于 ε 即回写；NaN 回写）。
    assert!(!writeback_gate(0.0, 0.0));
    assert!(!writeback_gate(0.0, 1.192_092_9e-07));
    assert!(writeback_gate(0.0, 2.384_185_8e-07));
    assert!(writeback_gate(1.0, 1.000_001));
    assert!(writeback_gate(2.0, 1.999_999_8));
    assert!(
        writeback_gate(0.0, f32::NAN),
        "NaN：comiss 无序→seta=0→回写"
    );
    // 双线性样例（I-N-4）。
    let h = [50.0f32, 64.0, 40.0, 88.0];
    let n = [
        [0.0f32, 0.0, 1.0],
        [0.1, 0.0, 0.99],
        [0.0, 0.2, 0.98],
        [-0.3, 0.3, 0.9],
    ];
    let mut io = [32.0f32, 64.0, 5.0];
    let (gate, nrm) = bilinear(&mut io, &h, true, &n);
    assert!(gate);
    assert_eq!(io[2].to_bits(), 0x4267_0000, "z=57.75");
    assert_eq!(
        hxs(&nrm.expect("snap 写法线")),
        "bccfcf96 3de9c988 3f7e3e5e"
    );
    let mut io = [-1.0f32, 64.0, 5.0];
    let (gate, nrm) = bilinear(&mut io, &h, true, &n);
    assert!(!gate, "门不过（u<K1）");
    assert!(nrm.is_none());
    assert_eq!(io[2].to_bits(), 0x40a0_0000, "io 不写");
    let mut io = [128.2f32, 1.0, 5.0];
    let (gate, _) = bilinear(&mut io, &h, false, &n);
    assert!(!gate);
    assert_eq!(io[2].to_bits(), 0x40a0_0000);
    let mut io = [64.0f32, 64.0, 0.0];
    let (gate, nrm) = bilinear(&mut io, &h, true, &n);
    assert!(gate);
    assert!(nrm.is_some());
    // snap=0：只写 z、不写法线。
    let mut io = [64.0f32, 64.0, 0.0];
    let (gate, nrm) = bilinear(&mut io, &h, false, &n);
    assert!(gate);
    assert!(nrm.is_none());
    // NaN 过门（comiss+ja：无序不触发退出）。
    let mut io = [f32::NAN, 64.0, 5.0];
    let (gate, nrm) = bilinear(&mut io, &h, true, &n);
    assert!(gate, "NaN 不触发退出");
    assert!(io[2].is_nan());
    assert!(nrm.expect("snap 写法线").iter().all(|c| c.is_nan()));
    // 四角载荷全零（边界角占位形）：len2=0 ⇒ inv=+inf ⇒ 法线 NaN（IEEE；占位=继承未决）。
    let mut io = [32.0f32, 64.0, 5.0];
    let (gate, nrm) = bilinear(&mut io, &h, true, &[[0.0; 3]; 4]);
    assert!(gate);
    assert!(nrm.expect("写法线").iter().all(|c| c.is_nan()));
    // cvttss2si：向零截断；NaN／越界＝0x80000000。
    assert_eq!(cvttss2si(1.9), 1);
    assert_eq!(cvttss2si(-1.9), -1);
    assert_eq!(cvttss2si(-0.5), 0);
    assert_eq!(cvttss2si(0.0), 0);
    assert_eq!(cvttss2si(-0.0), 0);
    assert_eq!(cvttss2si(f32::NAN), i32::MIN);
    assert_eq!(cvttss2si(f32::INFINITY), i32::MIN);
    assert_eq!(cvttss2si(2147483648.0), i32::MIN);
    assert_eq!(cvttss2si(2147483520.0), 2147483520);
}

/// 合成地形 ctx：世界→格、四角钳位、矩形层号域内外。
#[test]
fn synthetic_world_to_cell_and_rect_layer_range() {
    // 6×5 角点（W=5、H=4；探针自检夹具同形）；原点 (−128, −256)；层号 lay(c,r)=(2c+3r)%5；
    // 格键=线性下标。
    let (cols, rows) = (6u32, 5u32);
    let mut records = Vec::new();
    for i in 0..cols * rows {
        records.push(CornerRecordLoad {
            rec0: 0,
            rec1: i,
            byte8: 0,
            byte9: 0,
            byte10: (((i % 6) * 7 + (i / 6) * 3) % 5) as u8,
            flags12: 0,
        });
    }
    let normals = vec![[0.0; 3]; (cols * rows) as usize];
    let ctx = CliffBandCtx::new(
        &records,
        &normals,
        cols,
        rows,
        (-128.0, -256.0),
        u32::from(LAYER_CAP),
    )
    .expect("ctx");
    assert_eq!((ctx.w(), ctx.h()), (5, 4));
    let cell = |x: f32, y: f32| world_to_cell(&ctx, x, y);
    assert_eq!(cell(-128.0, -256.0), Some(0));
    assert_eq!(cell(-128.0 + 128.0, -256.0), Some(1), "col=1");
    assert_eq!(cell(-128.0, -256.0 + 128.0), Some(6), "row=1");
    assert_eq!(cell(-128.0 - 0.5, -256.0), Some(0), "(−0.5)×1/128 截断为 0");
    assert_eq!(cell(-128.0 - 128.0, -256.0), None, "col=−1 无符号>W");
    assert_eq!(
        cell(-128.0 + 5.0 * 128.0, -256.0),
        Some(5),
        "col=W 在界内（≤W）"
    );
    assert_eq!(cell(-128.0 + 6.0 * 128.0, -256.0), None);
    assert_eq!(cell(-128.0, -256.0 + 4.0 * 128.0), Some(24), "row=H 在界内");
    assert_eq!(cell(-128.0, -256.0 + 5.0 * 128.0), None);
    assert_eq!(cell(f32::NAN, 0.0), None, "NaN→0x80000000→越界");
    assert_eq!(cell(1e30, 0.0), None);
    // 记录解码：格键=rec1&0x3ffff（低 18 位，bit0–17）；层=byte10&0xf。
    // 样例：bit18 置位的 0x4_1234 → 0x1_234；0x7_1234（bit16–18）→ 0x3_1234。
    let mut rec = CornerRecordLoad {
        rec0: (158u32 << 23) | (206u32 << 14) | 0x3ff,
        rec1: 0x4_1234,
        byte8: 0,
        byte9: 0,
        byte10: 0xab,
        flags12: 0,
    };
    assert_eq!(
        war3::render::terrain_cliff_band::record_cell_key(&rec),
        0x1_234
    );
    rec.rec1 = 0x7_1234;
    assert_eq!(
        war3::render::terrain_cliff_band::record_cell_key(&rec),
        0x3_1234
    );
    rec.rec1 = 0xf_1234;
    assert_eq!(war3::render::terrain_cliff_band::record_layer(&rec), 0xb);
    assert_eq!(
        hxs(&war3::render::terrain_cliff_band::record_origin(&rec)),
        hxs(&[rec.decode_x(), rec.decode_y(), rec.decode_z()])
    );
    // 矩形层号（FUN_6f726380；无钳位）：层号表 lay(c,r)=(2c+3r)%5（I-N-5 同表）。
    assert_eq!(rect_layer_range(&ctx, [1, 2, 1, 2], 15).unwrap(), (0, 4));
    assert_eq!(rect_layer_range(&ctx, [3, 1, 1, 3], 15).unwrap(), (0, 4));
    assert_eq!(rect_layer_range(&ctx, [0, 0, 3, 4], 15).unwrap(), (0, 4));
    assert_eq!(rect_layer_range(&ctx, [2, 3, 3, 2], 15).unwrap(), (0, 4));
    // min 初值 cap：格 (0,2) 四角层 {1,3,4,1}。
    assert_eq!(rect_layer_range(&ctx, [2, 0, 2, 0], 2).unwrap(), (1, 4));
    assert_eq!(rect_layer_range(&ctx, [2, 0, 2, 0], 0).unwrap(), (0, 4));
    assert_eq!(rect_layer_range(&ctx, [2, 0, 2, 0], 3).unwrap(), (1, 4));
    assert!(
        rect_layer_range(&ctx, [2, 5, 2, 5], 15).is_err(),
        "格列=W 越界"
    );
    assert!(
        rect_layer_range(&ctx, [4, 4, 4, 4], 2).is_err(),
        "格行=H 越界"
    );
    assert!(rect_layer_range(&ctx, [0, -1, 0, 0], 15).is_err(), "负列");
}

/// 覆盖序首中档取地图字节。
fn map_blob(name: &str) -> Option<(String, Vec<u8>)> {
    for archive_name in CASCADE {
        let src = Path::new(CORPUS).join(archive_name);
        let Ok(mut archive) = war3::mpq::Archive::open(&src) else {
            continue;
        };
        let crypt = war3::mpq::CryptTable::new();
        if let Ok(blob) = archive.read_file(&crypt, name.as_bytes()) {
            return Some((archive_name.to_string(), blob));
        }
    }
    None
}

fn map_w3e(blob: &[u8], tag: &str) -> Option<Vec<u8>> {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    let tmp = std::env::temp_dir().join(format!("w44f_{seq}_{tag}.map"));
    std::fs::write(&tmp, blob).ok()?;
    let mut map = MapArchive::open(&tmp).ok()?;
    let raw = map.read(b"war3map.w3e").ok();
    let _ = std::fs::remove_file(&tmp);
    raw
}

fn asset_flow() -> Option<AssetFlow> {
    let paths = CASCADE
        .iter()
        .map(|n| Path::new(CORPUS).join(n))
        .collect::<Vec<PathBuf>>();
    AssetFlow::open(&paths).ok()
}

/// 注册表销案：CliffBand／WaterBand 退出（w44⑥）；增补九 G 销案表再销四项（w44⑧）；
/// W13 销案 11→9；W15 销案 9→8；W19-W 增补十四 D 销案 ConvPath/InlineEntryBand/TileVariantFlagSource（8→5）。
#[test]
fn geoset_unsupported_registry_w44f() {
    assert_eq!(GEOSET_UNSUPPORTED.len(), 5);
    use war3::render::terrain_geoset::GeosetUnsupported as U;
    // w44⑥ 销案项（CliffBand／WaterBand——放置·变换·吸附·发射序已落）：证据串不再在册。
    for gone in [
        "增补五 R+消费注记六",
        "增补五 S+消费注记六",
        "变换原语 FUN_6f1ad590",
    ] {
        assert!(
            !GEOSET_UNSUPPORTED
                .iter()
                .any(|v| v.evidence().contains(gone)),
            "w44⑥ 销案项残留：{gone}"
        );
    }
    // w44⑧／w44⑫：ShadowProjection 同步 W10/W11 静态 GL 站闭合、残余仅 J6 他机像素。
    assert!(GEOSET_UNSUPPORTED.contains(&U::ShadowProjection));
    let evidence = |u: U| {
        GEOSET_UNSUPPORTED
            .iter()
            .find(|&&v| v == u)
            .map(|v| v.evidence())
            .unwrap_or("")
    };
    let sp = evidence(U::ShadowProjection);
    assert!(
        sp.contains("数据面已落")
            && sp.contains("GL 站")
            && sp.contains("J6")
            && !sp.contains("仍缺②④"),
        "{sp}"
    );
    for gone in [
        "E-0300 增补八 E 节仍缺①",
        "E-0300 增补八 E 节仍缺③",
        "E-0300 增补八 E 节仍缺⑤⑥",
        "E-0300 增补八 E 节仍缺⑦⑧",
        "6f0c44a0",
        "余=+0x154/+0x158 装载写方",
    ] {
        assert!(
            !GEOSET_UNSUPPORTED
                .iter()
                .any(|v| v.evidence().contains(gone)),
            "w44⑧／w44⑫ 销案项残留：{gone}"
        );
    }
    for u in GEOSET_UNSUPPORTED {
        assert!(!u.evidence().is_empty());
    }
}

/// 三图放置·变换·吸附·发射序对拍（探针钉值）＋旗=0 重放置逐位不变。
#[test]
fn three_maps_band_matches_probe() {
    if !corpus_ready() {
        skip_env("缺安装根语料");
        return;
    }
    if !Path::new(DOTA).exists() {
        skip_env("缺基准语料 DotA v6.83d.w3x");
        return;
    }
    let Some(mut flow) = asset_flow() else {
        skip_env("AssetFlow 开档失败");
        return;
    };
    let cslk = flow
        .read_asset(CLIFF_TYPES_SLK_PATH)
        .expect("CliffTypes.slk");
    let cliff_types = CliffTypesTable::parse(&cslk).expect("CliffTypes 解析");
    assert_eq!(cliff_types.len(), 36);
    for pin in MAPS {
        let blob = match (pin.map, pin.file) {
            (Some(name), _) => map_blob(name).map(|(_, b)| b),
            (None, Some(path)) => std::fs::read(path).ok(),
            _ => unreachable!(),
        }
        .unwrap_or_else(|| panic!("{} 语料缺失", pin.label));
        let raw = map_w3e(&blob, pin.label).unwrap_or_else(|| panic!("{} w3e", pin.label));
        let parsed = parse_w3e_terrain(&raw).expect("w3e 解析");
        assert_eq!((parsed.width, parsed.height), pin.dims, "{}", pin.label);
        let refs = cliff_types.ref_rows(&parsed.ref_ids).expect("ref 行全解析");
        let ref_names = refs
            .iter()
            .map(|r| String::from_utf8_lossy(&r.cliff_id).into_owned())
            .collect::<Vec<_>>();
        assert_eq!(ref_names, pin.ref_ids, "{} ref_ids", pin.label);
        let (a, b) = parsed.tail10.expect("v11 原点");
        let origin = (f32::from_bits(a), f32::from_bits(b));
        assert_eq!(origin, pin.origin, "{} 原点", pin.label);
        let width = parsed.width as usize;
        let records = parsed
            .tiles
            .iter()
            .enumerate()
            .map(|(i, t)| CornerRecordLoad::from_w3e(i as u32, parsed.width, t, origin))
            .collect::<Vec<_>>();
        let normals = loadtail_normal_pass(&records, width, parsed.height as usize, LAYER_CAP);
        let ctx = CliffBandCtx::new(
            &records,
            &normals,
            parsed.width,
            parsed.height,
            origin,
            u32::from(LAYER_CAP),
        )
        .expect("ctx");
        let mut src = |p: &str| flow.read_asset(p);
        let (scan, pool, _cache) = load_terrain_models(
            &records,
            parsed.width,
            parsed.height,
            &refs,
            LAYER_CAP,
            &mut src,
        );
        assert!(scan.issues.is_empty(), "{} 装载链结构化拒须空", pin.label);
        // 逐条目变换后快照（观察器）＋合成构建。
        let mut per_entry: Vec<Vec<String>> = Vec::new();
        let band = build_cliff_band_observed(&ctx, &scan, &pool, &refs, &mut src, |ei, entry| {
            per_entry.push(entry_geom_lines(entry, ei, GeomStage::PostTransform))
        });
        assert_eq!(per_entry.len(), scan.requests.len());
        assert_eq!(
            text_sha256(&geom_text_from(&band, &per_entry)),
            pin.geom_post_sha,
            "{} 变换后几何规范串",
            pin.label
        );
        let final_text = geom_text(&band, GeomStage::Final);
        assert_eq!(
            text_sha256(&final_text),
            pin.geom_final_sha,
            "{} 吸附后几何规范串",
            pin.label
        );
        // 合成构建==逐步构建（无观察器形）。
        let band2 = build_cliff_band(&ctx, &scan, &pool, &refs, &mut src);
        assert_eq!(
            geom_text(&band2, GeomStage::Final),
            final_text,
            "{} 合成构建复跑",
            pin.label
        );
        // 计数。
        let st = &band.stats;
        assert_eq!(
            (
                st.hl,
                st.letter,
                st.nodes,
                st.vertices,
                st.blocks_with_entries
            ),
            pin.entries,
            "{} 条目/节点/顶点/块计数",
            pin.label
        );
        assert_eq!(
            (
                st.near,
                st.written,
                st.gate_miss,
                st.out_of_range,
                st.boundary_payload
            ),
            pin.snap,
            "{} 吸附计数",
            pin.label
        );
        assert_eq!(
            (st.type_resolved, st.type_defaulted),
            pin.type_tex,
            "{} 类型纹理",
            pin.label
        );
        assert_eq!(band.type_textures.len(), pin.type_tex.0 + pin.type_tex.1);
        for (_, tex) in band.type_textures.iter() {
            assert_eq!(tex.load_flags, 0x11, "类型纹理旗标=(类型号&~0x2e)|0x11");
            assert_eq!(tex.default_color, None);
        }
        // 结构化拒清单：仅边界角占位一类（继承未决），数量=探针 boundary_payload。
        let pending = band
            .issues
            .iter()
            .filter(|i| matches!(i, BandIssue::BoundaryPayload { .. }))
            .count() as u32;
        assert_eq!(pending, pin.snap.4, "{} 边界角占位条目数", pin.label);
        assert!(
            band.issues
                .iter()
                .all(|i| matches!(i, BandIssue::BoundaryPayload { .. })),
            "{} 不得有其它结构化拒：{:?}",
            pin.label,
            band.issues
                .iter()
                .filter(|i| !matches!(i, BandIssue::BoundaryPayload { .. }))
                .take(4)
                .collect::<Vec<_>>()
        );
        // 首个 H/L 码路条目：方位偏移放置原点。
        let (ei, x, y, orient, type_no, name) = pin.first_hl;
        let entry = band
            .blocks
            .iter()
            .flat_map(|b| b.entries.iter())
            .find(|e| e.kind == EntryKind::Hl)
            .expect("H/L 条目");
        assert_eq!(
            (
                band.blocks
                    .iter()
                    .flat_map(|b| b.entries.iter())
                    .position(|e| std::ptr::eq(e, entry))
                    .unwrap() as u32,
                entry.cell.0,
                entry.cell.1,
                entry.placement.as_ref().unwrap().orient.unwrap() as u32,
                entry.type_no,
                entry.name.as_str()
            ),
            (ei, x, y, orient, type_no, name),
            "{} 首个 H/L 条目",
            pin.label
        );
        // 发射序。
        let face = cliff_face_plan(&band);
        let c = plan_counts(&face);
        assert_eq!(
            (c.ops, c.binds, c.emits, c.draws, c.ends),
            pin.face,
            "{} cliff 纹理面计数",
            pin.label
        );
        assert_eq!(
            text_sha256(&plan_text(&face, DrawPass::CliffFace)),
            pin.plan_sha,
            "{} cliff 纹理面发射序",
            pin.label
        );
        let shadow = shadow_projection_plan(&band);
        let sc = plan_counts(&shadow);
        assert_eq!(
            (sc.emits, sc.draws),
            pin.shadow,
            "{} 阴影投影节点段计数",
            pin.label
        );
        assert_eq!(
            text_sha256(&plan_text(&shadow, DrawPass::ShadowProjection)),
            pin.shadow_sha,
            "{} 阴影投影节点段发射序",
            pin.label
        );
        // E7：脏位 bit0 → 法线流刷新 → 旗=0 重放置：几何与法线逐位不变（规范串全等）。
        let mut band3 = band.clone();
        let mut normals3 = normals.clone();
        for block in &mut band3.blocks {
            block.dirty |= 1;
            block.gate |= 2;
            match dispatch_dirty_bit0(
                &records,
                &mut normals3,
                width,
                parsed.height as usize,
                origin,
                LAYER_CAP,
                block,
            )
            .expect("重放置")
            {
                war3::render::terrain_cliff_band::DirtyBit0::Done { replaced, .. } => {
                    assert_eq!(replaced as usize, block.entries.len());
                }
                other => panic!("{} 重放置须 Done：{other:?}", pin.label),
            }
            // 段级件只落前三段、不清脏位（bit0 支全序与清位见 render_terrain_cliff_shadow）。
            assert_eq!(block.dirty & 1, 1);
        }
        assert_eq!(
            geom_text(&band3, GeomStage::Final),
            final_text,
            "{} 旗=0 重放置后",
            pin.label
        );
        assert_eq!(
            normals3, normals,
            "{} 法线流刷新在静态地形上为恒等",
            pin.label
        );
    }
}

/// 入口审计行（BootyBay headless smoke）：SCENE-CLIFFBAND＝探针钉值；SCENE-CLIFFMODEL
/// 尾巴由「band=blocked」改为指向新行（数值钉值不变）；SCENE-GEOSET 既有钉值保持。
#[test]
fn game_client_entry_audit_lines() {
    if !corpus_ready() {
        skip_env("缺安装根语料");
        return;
    }
    let root = Path::new(CORPUS);
    let ready = root.join("Game.dll").is_file() && CASCADE.iter().all(|n| root.join(n).is_file());
    if !ready {
        skip_env("缺安装根四档");
        return;
    }
    let Ok(mut archive) = war3::mpq::Archive::open(&root.join("war3.mpq")) else {
        skip_env("war3.mpq 开档失败");
        return;
    };
    let crypt = war3::mpq::CryptTable::new();
    let Ok(blob) = archive.read_file(&crypt, b"(2)BootyBay.w3m") else {
        skip_env("BootyBay 提取失败");
        return;
    };
    let booty = std::env::temp_dir().join(format!("w44f_booty_{}.w3m", std::process::id()));
    std::fs::write(&booty, &blob).expect("写临时地图");
    let mut cmd = std::process::Command::new(env!("CARGO_BIN_EXE_game_client"));
    cmd.args([
        "--headless",
        "--frames",
        "8",
        "--open-gate",
        "--credit",
        "64",
        "--datadir",
        CORPUS,
        "--map",
        booty.to_str().expect("临时路径 UTF-8"),
    ]);
    if let Ok(path) = std::env::var("PATH") {
        let kept: Vec<PathBuf> = std::env::split_paths(&path)
            .filter(|p| !p.to_string_lossy().contains("Windows Kits"))
            .collect();
        if let Ok(joined) = std::env::join_paths(kept) {
            cmd.env("PATH", joined);
        }
    }
    let out = cmd.output().expect("game_client 子进程启动失败");
    let _ = std::fs::remove_file(&booty);
    let code = out.status.code();
    let out = String::from_utf8_lossy(&out.stdout).into_owned();
    assert_eq!(code, Some(0), "EXIT=0：\n{out}");
    for needle in [
        "SCENE-GEOSET blocks=1152 slots=3875 emissions=2723 ground_textures=6 cells=192x96 p=64 rebuild=refs2,nonE4265",
        // W12-2（增补十一 B.5，FUN_6f72d1d0 4-角/格勘正）重钉；旧 1-角/格 cliff12/orient28/pool78 作废。
        "SCENE-CLIFFMODEL requests=cliff20,ramp2393 skips=complex166,orient20 issues=0 pool=82 loaded=82 failed=0 asm-ok=82 asm-fail=0 band=see-SCENE-CLIFFBAND",
        BOOTY_AUDIT,
        "PRESENTED",
    ] {
        assert!(out.contains(needle), "缺结构化行 `{needle}`：\n{out}");
    }
    assert!(
        !out.contains("SCENE-CLIFFBAND-UNRESOLVED") && !out.contains("SCENE-CLIFFMODEL-UNRESOLVED"),
        "cliff 审计行不得落 unresolved：\n{out}"
    );
}

/// 纯函数面：方位匹配、纹理键文本、发射序文本形（合成条目，无需语料）。
#[test]
fn naming_and_plan_text_faces() {
    assert_eq!(orientation_index(b"AHRA"), Some(4));
    assert_eq!(orientation_index(b"AHLA"), None);
    assert_eq!(
        texture_key_text(&TextureKey::Resolved("A\\B.blp".into())),
        "R:A\\B.blp"
    );
    assert_eq!(
        texture_key_text(&TextureKey::Path("A\\B.tga".into())),
        "P:A\\B.tga"
    );
    assert_eq!(texture_key_text(&TextureKey::DefaultBucket), "D:ffff0000");
    // 未放置条目（空节点链、无放置结果）只有 E 行。
    let empty = CliffEntry::new_letter(3, 4, 1, "N.mdl", Vec::new());
    let lines = entry_geom_lines(&empty, 7, GeomStage::Final);
    assert_eq!(lines, vec!["E 7 letter 3 4 - 1 N.mdl".to_string()]);
    let entry = CliffEntry::new_hl(5, 6, 4, 1, "M.mdl", Vec::new());
    assert_eq!(entry.kind, EntryKind::Hl);
    assert_eq!(
        entry.rect,
        [6, 5, 5, 5],
        "+0=y、+4=x、+8=y+F14、+0xc=x+F10（方位 4：F10=0、F14=−1）"
    );
    assert_eq!(entry.cell, (5, 6));
    assert_eq!(entry.placement, None);
    assert!(entry.snap_flags.is_empty());
    let entry = CliffEntry::new_hl(5, 6, 1, 1, "M.mdl", Vec::new());
    assert_eq!(entry.rect, [6, 5, 6, 4], "方位 1：F10=−1、F14=0");
}
