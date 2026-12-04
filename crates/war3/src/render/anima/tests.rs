use crate::model::{GenObject, MdlxModel};

use super::interpolation::basis_row;
use super::*;

/// E-0260 ② 转录锚：调色板条目布局+顶点/法线双路径字面值（e235u raw
/// 伪码逐式——`pfVar15[1]=p1·x+p4·y+p7·z+p10`／`pfVar15[2]=p2·x+p5·y+
/// p8·z+p11`／`pfVar15[0]=p0·x+p3·y+p6·z+p9`；法线臂同矩阵免平移）。
#[test]
fn palette_entry_transcription_anchors() {
    // 恒等条目布局：列 0..2=基向量、列 3=平移。
    assert_eq!(
        xform_to_palette_entry(&IDENTITY),
        [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0]
    );
    // 平移=Xform 第 3 列。
    let mut m = IDENTITY;
    m[12] = 7.0;
    m[13] = -2.0;
    m[14] = 3.5;
    assert_eq!(
        xform_to_palette_entry(&m)[9..12],
        [7.0, -2.0, 3.5],
        "平移列=条目第 4 列"
    );
    // 位置臂字面值：条目 [1,2,3, 4,5,6, 7,8,9, 10,11,12]、顶点 (2,3,5)
    // → out=(1·2+4·3+7·5+10, 2·2+5·3+8·5+11, 3·2+6·3+9·5+12)=(59,70,81)。
    let e: PaletteEntry = [
        1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0,
    ];
    assert_eq!(
        palette_transform_vertex(&e, [2.0, 3.0, 5.0]),
        [59.0, 70.0, 81.0]
    );
    // 法线臂=线性部分免平移：(2+12+35, 4+15+40, 6+18+45)=(49,59,69)。
    assert_eq!(
        palette_transform_normal(&e, [2.0, 3.0, 5.0]),
        [49.0, 59.0, 69.0]
    );
    // 与带下标形对合：同矩阵两路径同值（公式等价——调色板条目=Xform
    // 列子集）。
    let v = [1.5, -2.5, 4.0];
    let pv = palette_transform_vertex(&xform_to_palette_entry(&m), v);
    assert_eq!(
        pv,
        skin_vertex(v, 0, &[m]),
        "调色板路径≡带下标路径（同矩阵）"
    );
}

/// ak 班消费面：档位映射+运行期带形状（合成）。
#[test]
fn ak_tier_map_and_band_shape() {
    assert_eq!(render_tier_map(4), 3);
    assert_eq!(render_tier_map(5), 4);
    assert_eq!(render_tier_map(0), 0);
    assert_eq!(render_tier_map(9), 0, "其余→0");
    assert_eq!(MODEL_MANAGER_SLOT, 0x6fbe_df5c);
    assert_eq!(MODEL_MANAGER_CTOR, 0x6f94_ca70);
    assert_eq!(MODEL_NODE_TAG, "AUCliffModelHash");
    assert_eq!(FN_RENDER_DISPATCH, 0x6f7c_0c20);
    assert_eq!(EVAL_VTABLE_SLOT, 0x10c);
    assert_eq!(FN_MATRIX_BAND_LOAD, 0x6f74_9a00);
    assert_eq!(FN_RENDER_TIER_MAP, 0x6f74_99e0);
    // 带形状（合成模型：两组——单员+双员）。
    let mut gs = crate::model::Geoset::default();
    gs.positions = vec![[0.0; 3]; 3];
    gs.indices = vec![0, 1, 2];
    gs.matrix_indices = vec![0, 1, 1];
    gs.matrix_group_counts = vec![1, 2];
    gs.matrix_nodes = vec![255, 0, 256];
    let mut m = crate::model::MdlxModel::default();
    m.geosets.push(gs);
    let band = runtime_matrix_band(&m).expect("带构建");
    assert_eq!(band.len(), 1);
    assert_eq!(band[0].len(), 2);
    assert_eq!(band[0][0].members, &[255]);
    assert_eq!(band[0][1].members, &[0, 256], "u16 域（256>u8）");
    assert_eq!(band[0][1].value, 1, "组下标承载注记");
}

#[test]
fn quat_slerp_identity() {
    let a = [0.0, 0.0, 0.0, 1.0];
    let q = quat_slerp(&a, &a, 0.5);
    assert!((q[3] - 1.0).abs() < 1e-6);
}

/// 四元数分量序（E-0302 事实⑨＋第 57 轮勘正 5）：文件＝引擎＝(x,y,z,w)。引擎真实执行读数
/// （`evidence/summaries/e0302-pivot-trs-emu.txt` F 第 3 行、`e0302-sampler-emu.txt` E 节）。
#[test]
fn quat_to_mat3_xyzw_identity_and_engine_vectors() {
    // 恒等键 (0,0,0,1)＝单位旋转（旧 wxyz 读法把它读成 diag(1,−1,−1)）。
    let m = quat_to_mat3(&[0.0, 0.0, 0.0, 1.0]);
    assert_eq!(m, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
    // (1,0,0,0)＝绕 x 180°（实部 0）。
    let mx = quat_to_mat3(&[1.0, 0.0, 0.0, 0.0]);
    assert_eq!(mx, [1.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, -1.0]);
    // 绕 z 90° (0,0,0.7071068,0.7071068)：引擎 12 元基向量块（行主序行向量，与列主序
    // 列向量同数列）＝[0xb4000000,0x3f800001,0, 0xbf800001,0xb4000000,0, 0,0,0x3f800000]。
    let e = [
        0xb400_0000u32,
        0x3f80_0001,
        0x0000_0000,
        0xbf80_0001,
        0xb400_0000,
        0x0000_0000,
        0x0000_0000,
        0x0000_0000,
        0x3f80_0000,
    ]
    .map(f32::from_bits);
    let mz = quat_to_mat3(&[0.0, 0.0, 0.707_106_8, 0.707_106_8]);
    for i in 0..9 {
        assert!((mz[i] - e[i]).abs() < 1e-5, "绕 z 90° [{i}]={}", mz[i]);
    }
}

/// 引擎施加原语 FUN_6f1aac70 读数（sampler-emu E 节）：this=RotZ90＋平移行 (10,20,30)，
/// q=(0.3826834,0,0,0.9238795) ⇒ out=[0,-1,0, 0.707107,0,0.707107, -0.707107,0,0.707107,
/// 10,20,30]（`this←S·this`；引擎行主序行向量 12 元＝产品列主序列向量 Xform 同数列）。
#[test]
fn quat_order_engine_apply_nonunit_this() {
    let this: [f32; 12] = [
        0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 10.0, 20.0, 30.0,
    ];
    let mut a = IDENTITY;
    for c in 0..3 {
        for r in 0..3 {
            a[c * 4 + r] = this[c * 3 + r];
        }
    }
    a[12..15].copy_from_slice(&this[9..12]);
    let mut node = synth_node(0, 0xffff_ffff, None);
    node.rotation = Some(crate::model::KeyTrackF32 {
        line_type: 1,
        global_seq_id: 0xffff_ffff,
        frames: vec![crate::model::KeyFrameF32 {
            time: 0,
            values: vec![0.382_683_4, 0.0, 0.0, 0.923_879_5],
            tangents: vec![],
        }],
    });
    let out = mul(&a, &node_local(&node, 0.0, &[]));
    let want = [
        0.0, -1.0, 0.0, 0.707_107, 0.0, 0.707_107, -0.707_107, 0.0, 0.707_107, 10.0, 20.0, 30.0,
    ];
    for c in 0..3 {
        for r in 0..3 {
            assert!((out[c * 4 + r] - want[c * 3 + r]).abs() < 1e-5);
        }
    }
    for c in 0..3 {
        assert_eq!(out[12 + c], want[9 + c]);
    }
}

#[test]
fn quat_to_mat3_identity() {
    let m = quat_to_mat3(&[0.0, 0.0, 0.0, 1.0]);
    assert!((m[0] - 1.0).abs() < 1e-6 && m[1].abs() < 1e-6);
}

/// **E-0235 ao 事实㉖消费（w30 刀）**：slerp 真身 FUN_6f883ca0——
/// 阈值 0.9 两支（球面/nlerp）、负 dot 翻转、端点恒等。
#[test]
fn quat_slerp_e0235ao_two_branches() {
    // dot≈0.707<0.9 球面支：90° 弧中点=22.5°（球面精确，非 nlerp）。四元数
    // (x,y,z,w)：恒等 (0,0,0,1)、绕 z 90° (0,0,0.707,0.707)。
    let a = [0.0f32, 0.0, 0.0, 1.0];
    let b = [
        0.0,
        0.0,
        45.0f32.to_radians().sin(),
        45.0f32.to_radians().cos(),
    ];
    let m = quat_slerp(&a, &b, 0.5);
    let exp = [
        0.0,
        0.0,
        22.5f32.to_radians().sin(),
        22.5f32.to_radians().cos(),
    ];
    for i in 0..4 {
        assert!(
            (m[i] - exp[i]).abs() < 1e-6,
            "球面支中点 22.5°（m[{i}]={}",
            m[i]
        );
    }
    // dot≥0.9 nlerp 支：dot=0.95——线性组合归一（角度线性中点=半角
    // 的 nlerp 近似；断言=单位范数+落在 a,b 之间单调）。
    let c = [0.0, 0.0, (1.0f32 - 0.95 * 0.95).sqrt(), 0.95f32];
    let n = quat_slerp(&a, &c, 0.5);
    let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2] + n[3] * n[3]).sqrt();
    assert!((l - 1.0).abs() < 1e-6, "nlerp 归一（|q|={l}）");
    assert!(n[3] < a[3] && n[3] > c[3], "nlerp 介间");
    // 负 dot 翻转：d=（−cos30°,+sin30°）与 a 反半球——dot=−cos30°<0 →
    // 翻转 b′=（cos30°，−sin30°），a↔b′ 30° 弧中点=（cos15°，−sin15°）。
    let d = [
        0.0,
        0.0,
        30.0f32.to_radians().sin(),
        -30.0f32.to_radians().cos(),
    ];
    let neg = quat_slerp(&a, &d, 0.5);
    let exp_neg = [
        0.0,
        0.0,
        -15.0f32.to_radians().sin(),
        15.0f32.to_radians().cos(),
    ];
    for i in 0..4 {
        assert!(
            (neg[i] - exp_neg[i]).abs() < 1e-6,
            "负 dot 翻转球面（neg[{i}]={}）",
            neg[i]
        );
    }
    // 端点恒等。
    let e0 = quat_slerp(&a, &b, 0.0);
    let e1 = quat_slerp(&a, &b, 1.0);
    for i in 0..4 {
        assert!((e0[i] - a[i]).abs() < 1e-6);
        assert!((e1[i] - b[i]).abs() < 1e-6);
    }
}

/// **E-0235 ao 事实㉖消费**：quat lineType 分派（d180/ae30 双路）——
/// 0=A 拷贝/1=slerp/2=squad/3=空桩缺省。
#[test]
fn quat_line_type_dispatch_e0235ao() {
    // tangents 布局=[inTan(4), outTan(4)]（E-0235 读体）——a 出切线=槽
    // [4..8]、b 入切线=槽 [0..4]。值序 (x,y,z,w)：a=恒等、b=绕 z 90°。
    let mk = |tan_a: [f32; 8], tan_b: [f32; 8]| {
        (
            crate::model::KeyFrameF32 {
                time: 0,
                values: vec![0.0, 0.0, 0.0, 1.0],
                tangents: tan_a.to_vec(),
            },
            crate::model::KeyFrameF32 {
                time: 1000,
                values: vec![0.0, 0.0, 1.0, 0.0],
                tangents: tan_b.to_vec(),
            },
        )
    };
    let f = 0.5f32;
    let plain = mk([0.0; 8], [0.0; 8]);
    // 0=帧 A 拷贝（d180 default 支）。
    assert_eq!(quat_eval(0, &plain.0, &plain.1, f), [0.0, 0.0, 0.0, 1.0]);
    // 1=slerp：dot=0<0.9 球面——90° 弧中点 45°（z=w=√2/2）。
    let m = quat_eval(1, &plain.0, &plain.1, f);
    let s2 = 2.0f32.sqrt() / 2.0;
    for i in 2..4 {
        assert!((m[i] - s2).abs() < 1e-6, "lt1 球面中点（m[{i}]={}）", m[i]);
    }
    // 2=squad：退化切线（a.outTan=a.values、b.inTan=b.values）⇒
    // r1=slerp(a,b)、r2=slerp(a,b) → 终值=slerp(a,b)（slerp 自洽退化）。
    let degen = mk(
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    );
    let sq = quat_eval(2, &degen.0, &degen.1, f);
    let sl = quat_eval(1, &degen.0, &degen.1, f);
    for i in 0..4 {
        assert!(
            (sq[i] - sl[i]).abs() < 1e-6,
            "退化切线 squad==slerp（sq[{i}]={}）",
            sq[i]
        );
    }
    // squad 端点连续性：t=0→A.values、t=1→B.values。
    let sq0 = quat_eval(2, &degen.0, &degen.1, 0.0);
    let sq1 = quat_eval(2, &degen.0, &degen.1, 1.0);
    for i in 0..4 {
        assert!((sq0[i] - degen.0.values[i]).abs() < 1e-6, "t=0→A.values");
        assert!((sq1[i] - degen.1.values[i]).abs() < 1e-6, "t=1→B.values");
    }
    // 非退化切线：squad≠slerp（中参 2t(1−t)=0.5 混入切线对）。
    let rich = mk(
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0],
        [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    );
    let sqn = quat_eval(2, &rich.0, &rich.1, f);
    let sln = quat_eval(1, &rich.0, &rich.1, f);
    assert!(
        (sqn[2] - sln[2]).abs() > 1e-3 || (sqn[3] - sln[3]).abs() > 1e-3,
        "非退化切线 squad≠slerp"
    );
    // 3=空桩（FUN_6f789a90 无操作）+>3 不写（d180 前置 return）=缺省恒等 (0,0,0,1)。
    assert_eq!(quat_eval(3, &plain.0, &plain.1, f), [0.0, 0.0, 0.0, 1.0]);
    assert_eq!(quat_eval(9, &plain.0, &plain.1, f), [0.0, 0.0, 0.0, 1.0]);
}

/// 边界采样（E-0276 事实①分派语义勘正后口径）：**lineType 0/默认=帧A
/// 值保持**（旧「0=线性」承载就地勘正——分派体 default 支=帧A直取）；
/// 1=线性；界外=帧值直取。
#[test]
fn track_sample_bounds() {
    let k = crate::model::KeyTrackF32 {
        line_type: 0,
        global_seq_id: 0xffff_ffff,
        frames: vec![
            crate::model::KeyFrameF32 {
                time: 0,
                values: vec![0.0, 0.0, 0.0],
                tangents: vec![],
            },
            crate::model::KeyFrameF32 {
                time: 1000,
                values: vec![10.0, 20.0, 30.0],
                tangents: vec![],
            },
        ],
    };
    // lt0/默认=帧A值保持（中点不再线性）。
    let mid = sample_track(&k, 500.0);
    assert_eq!(mid, vec![0.0, 0.0, 0.0], "default 支=帧A值保持");
    let before = sample_track(&k, -10.0);
    assert_eq!(before, vec![0.0, 0.0, 0.0]);
    let after = sample_track(&k, 5000.0);
    assert_eq!(after, vec![10.0, 20.0, 30.0]);
    // lt1=线性（中点 (5,10,15)）。
    let lin = crate::model::KeyTrackF32 {
        line_type: 1,
        ..k.clone()
    };
    assert_eq!(sample_track(&lin, 500.0), vec![5.0, 10.0, 15.0]);
}

#[test]
fn skin_identity_vertex() {
    let w = [IDENTITY];
    let v = skin_vertex([1.0, 2.0, 3.0], 0, &w);
    assert_eq!(v, [1.0, 2.0, 3.0]);
}

#[test]
fn parent_rotation_scale_transforms_child_translation() {
    // 父：Rz(90°)·S(2,3,1)，再平移 (10,20,30)。
    // 子：局部平移 (1,2,3)。独立手算：(10-3*2,20+2*1,30+3)。
    let parent = [
        0.0, 2.0, 0.0, 0.0, -3.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 10.0, 20.0, 30.0, 1.0,
    ];
    let mut local = IDENTITY;
    local[12..15].copy_from_slice(&[1.0, 2.0, 3.0]);
    let world = mul(&parent, &local);
    assert_eq!(skin_vertex([0.0; 3], 0, &[world]), [4.0, 22.0, 33.0]);
    assert_eq!(skin_vertex([1.0, 0.0, 0.0], 0, &[world]), [4.0, 24.0, 33.0]);
}

#[test]
fn skeleton_parent_scale_applies_to_child_local_offset() {
    let mut parent = synth_node(0, 0xffff_ffff, None);
    parent.scale = Some(crate::model::KeyTrackF32 {
        line_type: 0,
        global_seq_id: 0xffff_ffff,
        frames: vec![crate::model::KeyFrameF32 {
            time: 0,
            values: vec![2.0, 3.0, 4.0],
            tangents: vec![],
        }],
    });
    let mut m = MdlxModel::default();
    m.helpers = vec![parent, synth_node(1, 0, Some(5.0))];
    let world = Skeleton::build(&m).evaluate(0.0);
    assert_eq!(skin_vertex([1.0, 1.0, 1.0], 1, &world), [12.0, 3.0, 4.0]);
}

/// 合成 gen 核（最小区分：id/parent/平移轨）。
fn synth_node(id: u32, parent: u32, tx: Option<f32>) -> GenObject {
    GenObject {
        name: format!("n{id}"),
        object_id: id,
        parent_id: parent,
        flags: 0,
        translation: tx.map(|x| crate::model::KeyTrackF32 {
            line_type: 0,
            global_seq_id: 0xffff_ffff,
            frames: vec![crate::model::KeyFrameF32 {
                time: 0,
                values: vec![x, 0.0, 0.0],
                tangents: vec![],
            }],
        }),
        rotation: None,
        scale: None,
    }
}

/// 带升级承载面（E-0235 事实㉑）：BONE/LITE/HELP 交错 id 带按
/// objectId 升序成带；父链经 id 解析（LITE 段不再被误映射到 helpers
/// 前段——旧 bones+helpers 拼接承载的修复面）；带外父 id=根承载。
#[test]
fn skeleton_band_interleved_and_parent_resolution() {
    let mut m = MdlxModel::default();
    // 带：bone0(id0) … bone2(id2)｜light(id3,4)｜helper(id5,6)。
    m.bones = (0..3)
        .map(|i| crate::model::BoneNode {
            node: synth_node(i, if i == 0 { 0xffff_ffff } else { i - 1 }, Some(1.0)),
            tail: [0, 0],
        })
        .collect();
    m.lights = vec![
        crate::model::LightNode {
            node: synth_node(3, 0, Some(2.0)),
            light_type: 0,
            floats: [0.0; 6],
            ambient: None,
            intensity: None,
            intensity_b: None,
            color: None,
            color_b: None,
            atten_start: None,
            atten_end: None,
            visibility: None,
        },
        crate::model::LightNode {
            node: synth_node(4, 3, None),
            light_type: 0,
            floats: [0.0; 6],
            ambient: None,
            intensity: None,
            intensity_b: None,
            color: None,
            color_b: None,
            atten_start: None,
            atten_end: None,
            visibility: None,
        },
    ];
    m.helpers = vec![synth_node(5, 4, None), synth_node(6, 3, None)];
    let sk = Skeleton::build(&m);
    assert_eq!(sk.node_count(), 7, "带=十节全域（含 LITE）");
    assert_eq!(sk.band_ids(), &[0, 1, 2, 3, 4, 5, 6]);
    // 父链经 id 解析：light4→light3→bone0；helper5→light4。
    assert_eq!(sk.parent_index(4), Some(3));
    assert_eq!(sk.parent_index(3), Some(0));
    assert_eq!(sk.parent_index(5), Some(4));
    assert_eq!(sk.parent_index(0), None, "根");
    // 位移复合：bone0(+1)←light3(+2)←light4(0)→helper5 挂 light4 不
    // 乘自身位移带（helper 无轨=恒等局部）。
    let w = sk.evaluate(0.0);
    assert!((w[3][12] - 3.0).abs() < 1e-6, "light3=bone0+自身");
    assert!((w[4][12] - 3.0).abs() < 1e-6, "light4 继承 light3");
    // 名字面=带下标（真 id 位）。
    assert_eq!(sk.index_of("n5"), Some(5));
}

/// 带外父 id=根承载（终结体无注册行为面——语料零样本注记）。
#[test]
fn skeleton_out_of_band_parent_is_root() {
    let mut m = MdlxModel::default();
    m.bones = vec![crate::model::BoneNode {
        node: synth_node(0, 0xffff_ffff, None),
        tail: [0, 0],
    }];
    m.helpers = vec![synth_node(1, 99, None)];
    let sk = Skeleton::build(&m);
    assert_eq!(sk.parent_index(1), None, "带外父 id=根承载");
}

/// 组链解析（FUN_6f749c10 语义消费）：GNDX=组下标→组员节点带下标；
/// 非恒等映射（组0 员=255——直寻承载的错骨面修复）+多骨组全员表
/// +审计计数+失败三面（节点门=全员校验——E-0276 组合消费面）。
#[test]
fn vertex_node_map_group_chain() {
    let mut m = MdlxModel::default();
    // 带：id 0..255（骨 0..254+helper 255——非恒等组的成员域）。
    for i in 0..255u32 {
        m.bones.push(crate::model::BoneNode {
            node: synth_node(i, if i == 0 { 0xffff_ffff } else { i - 1 }, None),
            tail: [0, 0],
        });
    }
    m.helpers.push(synth_node(255, 0, None));
    let mut gs = crate::model::Geoset::default();
    gs.positions = vec![[0.0; 3]; 4];
    gs.indices = vec![0, 1, 2];
    // 组表：组0=[255] 单员、组1=[0,255] 双员（首员 0≠组下标 1——
    // 非恒等映射+多骨组全员表双证）。
    gs.matrix_indices = vec![0, 1, 0, 0];
    gs.matrix_group_counts = vec![1, 2];
    gs.matrix_nodes = vec![255, 0, 255];
    m.geosets.push(gs.clone());
    let sk = Skeleton::build(&m);
    assert_eq!(sk.node_count(), 256);
    let map = resolve_vertex_nodes(&m, &sk).expect("组链解析");
    // 审计兼容视图：单骨组=组员、多骨组=首组员（非构建源——E-0276 注记）。
    assert_eq!(map.node_of_vertex, &[255, 0, 255, 255]);
    assert_eq!(map.multi_group_vertices, 1, "仅 GNDX=1 顶点入多骨组");
    // 0x30 调色板输入视图（E-0276 事实④组合消费面）：GNDX 原值+几何
    // 集序+构建侧**全员表**（组0=[255]；组1=[0,255] 序保持 MATS 域序）。
    assert_eq!(map.group_of_vertex, &[0, 1, 0, 0], "GNDX 原值直索引");
    assert_eq!(map.geoset_of_vertex, &[0, 0, 0, 0], "单几何集带选通");
    assert_eq!(
        map.palette_members,
        vec![vec![vec![255], vec![0, 255]]],
        "全员表（E-0276 定谳组合输入）"
    );
    // 失败三面。
    let mut bad = m.clone();
    bad.geosets[0].matrix_indices = vec![0, 2, 0, 0];
    assert_eq!(
        resolve_vertex_nodes(&bad, &sk),
        Err(VertexNodeMapError::GroupIndexOutOfRange {
            geoset: 0,
            group: 2,
            group_count: 2,
        })
    );
    // 节点门=全员校验：非首员越带同拒（E-0276 组合消费——旧承载仅查
    // 首员的空洞）。
    let mut bad = m.clone();
    bad.geosets[0].matrix_nodes = vec![255, 0, 300]; // 300 越带 256（组1 末员）。
    assert_eq!(
        resolve_vertex_nodes(&bad, &sk),
        Err(VertexNodeMapError::NodeOutOfBand {
            geoset: 0,
            node: 300,
            band_size: 256,
        })
    );
    let mut bad = m.clone();
    bad.geosets[0].matrix_nodes = vec![255, 255]; // sum(3)≠MATS(2)。
    assert_eq!(
        resolve_vertex_nodes(&bad, &sk),
        Err(VertexNodeMapError::GroupTableMismatch {
            geoset: 0,
            sum: 3,
            mats: 2,
        })
    );
    // 零骨架=空表（bind pose 承载）。
    let mut none = MdlxModel::default();
    none.geosets.push(gs.clone());
    let sk0 = Skeleton::build(&none);
    assert_eq!(
        resolve_vertex_nodes(&none, &sk0).unwrap(),
        VertexNodeMap::default()
    );
}

/// E-0276 事实① 基表字节锚：四行系数=0x6fb6a8b0/0x6fb6a8f0 直读值；
/// Horner 展开=闭式多项式（独立计算对拍——非同式复制）。
#[test]
fn basis_tables_bytes_and_horner() {
    assert_eq!(BASIS_TABLE_HERMITE, 0x6fb6_a8b0);
    assert_eq!(BASIS_TABLE_BEZIER, 0x6fb6_a8f0);
    assert_eq!(FN_INTERP_DISPATCH, 0x6f77_a720);
    assert_eq!(FN_SPAN_WRAP, 0x6f78_a1b0);
    assert_eq!(FN_BASIS_HORNER, 0x6f78_97f0);
    assert_eq!(FN_LINEAR_EVAL, 0x6f78_9510);
    // Hermite 行值（raw e0276r read_bytes 128B 解码 32 float 行 0..3）。
    assert_eq!(
        HERMITE_BASIS,
        [
            [2.0, -3.0, 0.0, 1.0],
            [1.0, -2.0, 1.0, 0.0],
            [1.0, -1.0, 0.0, 0.0],
            [-2.0, 3.0, 0.0, 0.0]
        ]
    );
    // Bezier(Bernstein) 行值（同读行 4..7=@0x6fb6a8f0）。
    assert_eq!(
        BEZIER_BASIS,
        [
            [-1.0, 3.0, -3.0, 1.0],
            [3.0, -6.0, 3.0, 0.0],
            [-3.0, 3.0, 0.0, 0.0],
            [1.0, 0.0, 0.0, 0.0]
        ]
    );
    // Horner=闭式对拍（独立多项式求值——t 采样含 0/½/1 与非对称点）。
    for t in [0.0f32, 0.25, 1.0 / 3.0, 0.5, 0.75, 1.0] {
        let (t2, t3) = (t * t, t * t * t);
        // Hermite 闭式。
        let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
        let h10 = t3 - 2.0 * t2 + t;
        let h01 = t3 - t2;
        let h11 = -2.0 * t3 + 3.0 * t2;
        assert!(
            (basis_row(&HERMITE_BASIS[0], t) - h00).abs() < 1e-6,
            "h00@t={t}"
        );
        assert!(
            (basis_row(&HERMITE_BASIS[1], t) - h10).abs() < 1e-6,
            "h10@t={t}"
        );
        assert!(
            (basis_row(&HERMITE_BASIS[2], t) - h01).abs() < 1e-6,
            "h01@t={t}"
        );
        assert!(
            (basis_row(&HERMITE_BASIS[3], t) - h11).abs() < 1e-6,
            "h11@t={t}"
        );
        // Bernstein 闭式。
        let b0 = (1.0 - t) * (1.0 - t) * (1.0 - t);
        let b1 = 3.0 * t * (1.0 - t) * (1.0 - t);
        let b2 = 3.0 * t * t * (1.0 - t);
        let b3 = t3;
        assert!(
            (basis_row(&BEZIER_BASIS[0], t) - b0).abs() < 1e-6,
            "B0@t={t}"
        );
        assert!(
            (basis_row(&BEZIER_BASIS[1], t) - b1).abs() < 1e-6,
            "B1@t={t}"
        );
        assert!(
            (basis_row(&BEZIER_BASIS[2], t) - b2).abs() < 1e-6,
            "B2@t={t}"
        );
        assert!(
            (basis_row(&BEZIER_BASIS[3], t) - b3).abs() < 1e-6,
            "B3@t={t}"
        );
        // 分割恒一（Bezier 四基和=1）；Hermite 值基恒等 φ0+φ3=1
        // （切线基 h10+h01=t(2t−1)(t−1) 非恒零——仅端点/中点过零）。
        assert!(
            (b0 + b1 + b2 + b3 - 1.0).abs() < 1e-6,
            "Bernstein 和=1@t={t}"
        );
        assert!((h00 + h11 - 1.0).abs() < 1e-6, "h00+h11=1@t={t}");
    }
}

/// E-0276 事实① 分派语义逐值：0/默认=帧A保持、1=线性、2=Hermite、
/// 3=Bezier、>3=不写（帧A承载注记）；端点穿性质（t=0/1→帧值）与
/// 非对称切线中值（两表可区分——防对调回归）。
#[test]
fn interp_dispatch_pair_values() {
    // dim1 帧对（asm 钉语境：+4 value、+8 inTan、+0xc outTan）。
    let frame = |time: u32, value: f32, in_t: f32, out_t: f32| crate::model::KeyFrameF32 {
        time,
        values: vec![value],
        tangents: vec![in_t, out_t],
    };
    let a = frame(0, 0.0, -9.0, 10.0);
    let b = frame(1000, 4.0, 0.0, 8.0);
    // 0/默认：帧A值保持。
    assert_eq!(eval_pair(0, &a, &b, 0.5), vec![0.0]);
    // >3：不写 out（帧A承载注记，语料零样本）。
    assert_eq!(eval_pair(4, &a, &b, 0.5), vec![0.0]);
    // 1：线性中点=2。
    assert_eq!(eval_pair(1, &a, &b, 0.5), vec![2.0]);
    // 端点穿性质（两样条基同过控制点值）。
    assert_eq!(eval_pair(2, &a, &b, 0.0), vec![0.0]);
    assert_eq!(eval_pair(2, &a, &b, 1.0), vec![4.0]);
    assert_eq!(eval_pair(3, &a, &b, 0.0), vec![0.0]);
    assert_eq!(eval_pair(3, &a, &b, 1.0), vec![4.0]);
    // 中值手算（a.value=0, a.outTan=10, b.inTan=0, b.value=4）：
    // Hermite@0.5：φ=(0.5, 0.125, −0.125, 0.5)→0+10·0.125+0+4·0.5=3.25。
    assert!((eval_pair(2, &a, &b, 0.5)[0] - 3.25).abs() < 1e-6);
    // Bezier@0.5：φ=(0.125, 0.375, 0.375, 0.125)→10·0.375+4·0.125=4.25。
    assert!((eval_pair(3, &a, &b, 0.5)[0] - 4.25).abs() < 1e-6);
    // @0.25 手算：Hermite φ=(0.84375, 0.140625, −0.046875, 0.15625)
    // →10·0.140625+4·0.15625=2.03125；Bezier φ=(0.421875, 0.421875,
    // 0.140625, 0.015625)→10·0.421875+4·0.015625=4.28125。
    assert!((eval_pair(2, &a, &b, 0.25)[0] - 2.03125).abs() < 1e-6);
    assert!((eval_pair(3, &a, &b, 0.25)[0] - 4.28125).abs() < 1e-6);
    // 回绕跨度（FUN_6f78a1b0）：正跨度直返、负跨度 +dur、零保持。
    assert_eq!(wrap_span(100, 300, 1000), 200);
    assert_eq!(wrap_span(900, 100, 1000), 200, "回绕：100−900+1000");
    assert_eq!(wrap_span(500, 500, 1000), 0);
}

/// E-0276 事实① 帧内比例驱动（sample_track→eval_pair 接线）：非整
/// 比例点按 (t−t(a))/span 进基；轨道级线性回归不变。
#[test]
fn sample_track_basis_wiring() {
    let k = crate::model::KeyTrackF32 {
        line_type: 2,
        global_seq_id: 0xffff_ffff,
        frames: vec![
            crate::model::KeyFrameF32 {
                time: 0,
                values: vec![0.0],
                tangents: vec![-9.0, 10.0],
            },
            crate::model::KeyFrameF32 {
                time: 2000,
                values: vec![4.0],
                tangents: vec![0.0, 8.0],
            },
        ],
    };
    // t=500→f=0.25（同 interp_dispatch_pair_values 手算 2.03125）。
    assert!((sample_track(&k, 500.0)[0] - 2.03125).abs() < 1e-6);
    // 边界=帧值直取（尾帧保持承载）。
    assert_eq!(sample_track(&k, 0.0), vec![0.0]);
    assert_eq!(sample_track(&k, 2000.0), vec![4.0]);
    assert_eq!(sample_track(&k, 9999.0), vec![4.0]);
    // 线性轨道回归（既有 track_sample_bounds 语义不漂移）。
    let lin = crate::model::KeyTrackF32 {
        line_type: 1,
        global_seq_id: 0xffff_ffff,
        frames: vec![
            crate::model::KeyFrameF32 {
                time: 0,
                values: vec![0.0, 0.0, 0.0],
                tangents: vec![],
            },
            crate::model::KeyFrameF32 {
                time: 1000,
                values: vec![10.0, 20.0, 30.0],
                tangents: vec![],
            },
        ],
    };
    assert_eq!(sample_track(&lin, 500.0), vec![5.0, 10.0, 15.0]);
}

/// E-0276 事实④ 多骨组组合钉值：1/2/3/≥4 员分支逐分量（含平移列）
/// 等权平均；3 员=×0.3333333f32（字节钉常量非 1/3）；≥4 员=累加÷N。
#[test]
fn multi_group_combine_pinned_values() {
    // 三成员平移各异、基向量恒等——平均语义只看逐分量。
    let mk = |x: f32| {
        let mut m = IDENTITY;
        m[12] = x;
        m
    };
    let world = [mk(0.0), mk(3.0), mk(9.0), mk(30.0), mk(70.0)];
    let translation = |e: &PaletteEntry| [e[9], e[10], e[11]];
    // 1 员=直拷。
    assert_eq!(
        translation(&palette_entry_for_group(&[1], &world)),
        [3.0, 0.0, 0.0]
    );
    // 2 员=(A+B)×0.5：(3+9)/2=6。
    assert_eq!(
        translation(&palette_entry_for_group(&[1, 2], &world)),
        [6.0, 0.0, 0.0]
    );
    // 3 员=(A+B+C)×0.3333333（字节钉常量 0x3EAAAAAA——**非 1/3 f32**）：
    // 成员 [0,1,3] 平移 (0,3,30)→33.0×0.3333333f32 舍入到
    // 10.9999990463（0x412FFFFF，≠11.0）；若为 1/3 f32（0x3EAAAAAB）
    // 则恰=11.0——**常量对调即红**的钉值。
    let e3 = palette_entry_for_group(&[0, 1, 3], &world);
    assert_eq!(translation(&e3), [33.0f32 * MULTI_GROUP_DIV3, 0.0, 0.0]);
    assert_eq!((33.0f32 * MULTI_GROUP_DIV3).to_bits(), 0x412F_FFFF);
    // ≥4 员=首员+累加÷N：(3+9+30+70)/4=28。
    assert_eq!(
        translation(&palette_entry_for_group(&[1, 2, 3, 4], &world)),
        [28.0, 0.0, 0.0]
    );
    // 基向量分量同平均（平移非特例——含平移分量定谳）。
    let rot_world = {
        let mut w = world;
        w[0] = {
            let mut m = IDENTITY;
            m[0] = 4.0;
            m
        };
        w[1] = {
            let mut m = IDENTITY;
            m[0] = 8.0;
            m
        };
        w
    };
    let e2 = palette_entry_for_group(&[0, 1], &rot_world);
    assert_eq!(e2[0], 6.0, "基向量 e[0]=(4+8)×0.5");
    // 组合≠矩阵积（平移非线性）与≠首员（E-0276 定谳双反例）：
    // 首员承载=3、矩阵积（A·B⁻¹形）≠6——本断言锁平均语义。
    assert_ne!(
        translation(&palette_entry_for_group(&[1, 2], &world))[0],
        3.0
    );
    // 带构建：逐组同源（build_palette_band）。
    let band = build_palette_band(&[vec![1], vec![1, 2]], &world);
    assert_eq!(band.len(), 2);
    assert_eq!(translation(&band[1]), [6.0, 0.0, 0.0]);
    // 常量字节锚：0.3333333f32=0x3EAAAAAA（非 1/3 的 0x3EAAAAAB）。
    assert_eq!(MULTI_GROUP_DIV3.to_bits(), 0x3EAA_AAAA);
    assert_eq!(FN_MULTI_GROUP_COMBINE, 0x6f12_e200);
    assert_eq!(FN_PALETTE_WRITE, 0x6f12_e600);
    assert_eq!(MULTI3_CONST_ADDR, 0x6f96_183c);
    assert_eq!(MULTI2_CONST_ADDR, 0x6f95_0d88);
}
