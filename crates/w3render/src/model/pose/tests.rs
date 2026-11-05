//! 姿势层单测：层级、轴心、旗标、billboard

use super::*;
use w3assets::mdx::node::Key;
use w3assets::mdx::{Mdx, Node, NodeKind};

fn node(name: &str, parent: i32, tracks: bool) -> Node {
    let mut n = Node {
        kind: NodeKind::Bone,
        name: name.into(),
        object_id: 0,
        parent_id: parent,
        flags: 0,
        translation: Default::default(),
        rotation: Default::default(),
        scaling: Default::default(),
        geoset_id: -1,
        geoset_animation_id: -1,
    };
    if tracks {
        n.translation.keys.push(Key {
            frame: 0,
            value: [0.0, 0.0, 28.0],
            in_tan: [0.0; 3],
            out_tan: [0.0; 3],
        });
    }
    n
}

fn model(nodes: Vec<Node>, pivots: Vec<[f32; 3]>) -> Mdx {
    Mdx {
        particles: Vec::new(),
        ribbons: Vec::new(),
        events: Vec::new(),
        texture_anims: Vec::new(),
        version: 800,
        header_offset: 0,
        chunks: Vec::new(),
        sequences: Vec::new(),
        textures: Vec::new(),
        global_sequences: Vec::new(),
        pivots,
        nodes,
        geosets: Vec::new(),
        geoset_anims: Vec::new(),
        materials: Vec::new(),
        trailing: 0,
    }
}

#[test]
fn child_inherits_parent_translation() {
    let m = model(
        vec![node("root", -1, true), node("child", 0, false)],
        vec![[0.0; 3], [0.0; 3]],
    );
    let pose = Pose::sample(&m, 0.0);
    // 根平移 28 → 子节点的世界原点应落在这里
    let p = transform_point(&pose.world[1], [0.0, 0.0, 0.0]);
    assert!((p[2] - 28.0).abs() < 1e-4, "子节点未继承父平移: {p:?}");
}

#[test]
fn pivot_offsets_rotation() {
    // 只有一根骨骼，绕 pivot (0,0,10) 转 180°，顶点 (1,0,10) 应到 (-1,0,10)
    let mut n = node("bone", -1, false);
    n.rotation.keys.push(Key {
        frame: 0,
        // 绕 Z 轴 180°：(0,0,sin90,cos90)
        value: [0.0, 0.0, 1.0, 0.0],
        in_tan: [0.0; 4],
        out_tan: [0.0; 4],
    });
    let m = model(vec![n], vec![[0.0, 0.0, 10.0]]);
    let pose = Pose::sample(&m, 0.0);
    let p = transform_point(&pose.world[0], [1.0, 0.0, 10.0]);
    assert!((p[0] + 1.0).abs() < 1e-4, "绕轴心旋转错: {p:?}");
    assert!((p[2] - 10.0).abs() < 1e-4, "轴心高度被改了: {p:?}");
}

#[test]
fn parent_index_may_follow_child() {
    // 父下标比子大：文件里的顺序不保证拓扑序，递归必须能兜住
    let m = model(
        vec![node("child", 1, false), node("root", -1, true)],
        vec![[0.0; 3], [0.0; 3]],
    );
    let pose = Pose::sample(&m, 0.0);
    let p = transform_point(&pose.world[0], [0.0, 0.0, 0.0]);
    assert!((p[2] - 28.0).abs() < 1e-4, "逆序父子未生效: {p:?}");
}

/// 父节点绕 Z 转 90°，子节点的方向不该跟着转——但位置还得跟
#[test]
fn dont_inherit_rotation_keeps_own_orientation() {
    let mut root = node("root", -1, true);
    root.rotation.keys.push(Key {
        frame: 0,
        value: [0.0, 0.0, 1.0, 0.0],
        in_tan: [0.0; 4],
        out_tan: [0.0; 4],
    });
    let mut child = node("child", 0, false);
    child.flags = node_flags::DONT_INHERIT_ROTATION;
    let m = model(vec![root, child], vec![[0.0; 3], [0.0; 3]]);
    let pose = Pose::sample(&m, 0.0);

    // 位置照旧继承（父节点把原点抬到 z=28）
    let p = transform_point(&pose.world[1], [0.0, 0.0, 0.0]);
    assert!((p[2] - 28.0).abs() < 1e-4, "位置该继承: {p:?}");
    // 方向不该被父节点的 90° 带走：(1,0,0) 仍指向 +X
    let d = transform_dir(&pose.world[1], [1.0, 0.0, 0.0]);
    assert!((d[0] - 1.0).abs() < 1e-4, "儿子跟着转了: {d:?}");
}

#[test]
fn dont_inherit_translation_keeps_own_place() {
    let root = node("root", -1, true); // 平移到 z=28
    let mut child = node("child", 0, false);
    child.flags = node_flags::DONT_INHERIT_TRANSLATION;
    let m = model(vec![root, child], vec![[0.0; 3], [0.0; 3]]);
    let pose = Pose::sample(&m, 0.0);
    let p = transform_point(&pose.world[1], [0.0, 0.0, 0.0]);
    assert!(p[2].abs() < 1e-4, "父平移不该传下来: {p:?}");
}

#[test]
fn dont_inherit_scaling_keeps_own_size() {
    let mut root = node("root", -1, false);
    root.scaling.keys.push(Key {
        frame: 0,
        value: [3.0, 3.0, 3.0],
        in_tan: [0.0; 3],
        out_tan: [0.0; 3],
    });
    let mut child = node("child", 0, false);
    child.flags = node_flags::DONT_INHERIT_SCALING;
    let m = model(vec![root, child], vec![[0.0; 3], [0.0; 3]]);
    let pose = Pose::sample(&m, 0.0);
    let p = transform_point(&pose.world[1], [1.0, 0.0, 0.0]);
    assert!((p[0] - 1.0).abs() < 1e-4, "父缩放不该传下来: {p:?}");
}

/// billboard：不管相机从哪个方位看，面片的朝向轴都指向镜头
// 测试里用 cos/sin 造相机方位：确定性纪律管的是模拟，不管测试脚手架
#[allow(clippy::disallowed_methods)]
#[test]
fn billboard_faces_camera_from_any_yaw() {
    let mut n = node("plane", -1, false);
    n.flags = node_flags::BILLBOARDED;
    let m = model(vec![n], vec![[0.0; 3]]);

    // 相机绕 Z 转一圈：面片朝向（+X）必须一直朝着相机
    for deg in [0.0f32, 45.0, 90.0, 180.0, 270.0] {
        let a = deg.to_radians();
        // 与 model::View 同一套约定：fwd 从眼睛指向模型
        let fwd = [-a.cos(), a.sin(), 0.0];
        let cam = Camera {
            right: [a.sin(), a.cos(), 0.0],
            up: [0.0, 0.0, 1.0],
            fwd,
        };
        let pose = Pose::sample_with(&m, 0.0, Some(cam));
        assert_eq!(pose.billboarded, 1, "billboard 没生效");
        let d = transform_dir(&pose.world[0], [1.0, 0.0, 0.0]);
        // 应该指向相机 = -fwd
        let want = [-fwd[0], -fwd[1], -fwd[2]];
        let dot = d[0] * want[0] + d[1] * want[1] + d[2] * want[2];
        assert!(dot > 0.999, "{deg}° 时面片没朝镜头: {d:?} vs {want:?}");
    }
}

/// 拍平的面片在锁轴模式下只绕那一根轴转
#[test]
fn billboard_lock_keeps_axis_component() {
    let mut n = node("plane", -1, false);
    n.flags = node_flags::BILLBOARDED | node_flags::BILLBOARDED_LOCK_Z;
    let m = model(vec![n], vec![[0.0; 3]]);
    // 朝向 +X、相机在 +Y 上方斜看：锁 Z 时朝向的 Z 分量必须还是 0
    let cam = Camera {
        right: [0.0, 0.0, 1.0],
        up: [0.5, 0.0, 0.0],
        fwd: [-0.5, -0.86, 0.0],
    };
    let pose = Pose::sample_with(&m, 0.0, Some(cam));
    let d = transform_dir(&pose.world[0], [1.0, 0.0, 0.0]);
    assert!(d[2].abs() < 1e-4, "锁 Z 却动了 Z 分量: {d:?}");
}
