//! 骨骼姿势与蒙皮（R2）：节点层级 → 世界矩阵 → 顶点变形。
//!
//! 三步，每一步都有个容易踩的点：
//!
//! 1. **局部变换绕轴心**：`T(pivot)·T(trans)·R(quat)·S(scale)·T(-pivot)`。
//!    少了 `T(-pivot)` 那对，手臂会绕身体中心甩，而不是绕肩关节转。
//! 2. **层级**：父节点的世界矩阵左乘子节点的局部矩阵。父下标可能比子大
//!    （文件里的顺序不保证拓扑序），所以用带栈的递归而不是一遍 for。
//! 3. **蒙皮不是权重**：战3 的顶点只有一个「矩阵组」下标，组里若有多根骨骼，
//!    顶点被**每根骨骼都变换一次再取平均**。没有权重、没有 4 骨上限，
//!    这也是为什么它不需要 skin 索引缓冲。
//!
//! 确定性：这里只用 `sqrt`（四元数归一化），不碰 sin/cos，也不做任何顺序
//! 不确定的求和——同一份模型 + 同一个帧号，逐位同输出。

use w3assets::mdx::{Geoset, Mdx};

/// 4×4 行主序矩阵
pub type Mat4 = [[f32; 4]; 4];

/// 单位矩阵
pub const IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

/// `a · b`（先应用 b 再应用 a）
pub fn mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for (r, row) in out.iter_mut().enumerate() {
        for (c, cell) in row.iter_mut().enumerate() {
            *cell = a[r][0] * b[0][c] + a[r][1] * b[1][c] + a[r][2] * b[2][c] + a[r][3] * b[3][c];
        }
    }
    out
}

fn translate(t: [f32; 3]) -> Mat4 {
    let mut m = IDENTITY;
    m[0][3] = t[0];
    m[1][3] = t[1];
    m[2][3] = t[2];
    m
}

fn scale(s: [f32; 3]) -> Mat4 {
    let mut m = IDENTITY;
    m[0][0] = s[0];
    m[1][1] = s[1];
    m[2][2] = s[2];
    m
}

/// 四元数 → 旋转矩阵（`q = (x, y, z, w)`，与 MDX 存储一致）
fn rotate(q: [f32; 4]) -> Mat4 {
    let [x, y, z, w] = q;
    let (xx, yy, zz) = (x * x, y * y, z * z);
    let (xy, xz, yz) = (x * y, x * z, y * z);
    let (wx, wy, wz) = (w * x, w * y, w * z);
    [
        [1.0 - 2.0 * (yy + zz), 2.0 * (xy - wz), 2.0 * (xz + wy), 0.0],
        [2.0 * (xy + wz), 1.0 - 2.0 * (xx + zz), 2.0 * (yz - wx), 0.0],
        [2.0 * (xz - wy), 2.0 * (yz + wx), 1.0 - 2.0 * (xx + yy), 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

fn transform_point(m: &Mat4, p: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2] + m[0][3],
        m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2] + m[1][3],
        m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2] + m[2][3],
    ]
}

/// 只用旋转部分变换方向（法线不该被平移影响）
fn transform_dir(m: &Mat4, p: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2],
        m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2],
        m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2],
    ]
}

/// 某一帧的整副骨架（按节点下标）
#[derive(Debug, Clone, PartialEq)]
pub struct Pose {
    pub world: Vec<Mat4>,
}

impl Pose {
    /// 采样 `frame`（毫秒，模型全局时间轴）处的姿势
    pub fn sample(mdx: &Mdx, frame: f32) -> Self {
        let n = mdx.nodes.len();
        let mut world = vec![IDENTITY; n];
        let mut done = vec![false; n];
        for i in 0..n {
            resolve(mdx, i, frame, &mut world, &mut done, 0);
        }
        Self { world }
    }

    pub fn matrix(&self, i: usize) -> Option<&Mat4> {
        self.world.get(i)
    }
}

/// 递归求一个节点的世界矩阵。
///
/// `depth` 是防环护栏：损坏文件里父子互相指（或自指）不该把栈打穿，
/// 超过 64 层就当根节点处理——比 abort 好，也比静默 NaN 好。
fn resolve(mdx: &Mdx, i: usize, frame: f32, world: &mut [Mat4], done: &mut [bool], depth: usize) {
    if done[i] {
        return;
    }
    let node = &mdx.nodes[i];
    if depth < 64 {
        if let Some(p) = node.parent(mdx.nodes.len()) {
            if p != i && !done[p] {
                resolve(mdx, p, frame, world, done, depth + 1);
            }
            if p != i && done[p] {
                world[i] = world[p];
            }
        }
    }

    let trans = node.translation.eval(frame).unwrap_or([0.0, 0.0, 0.0]);
    let rot = node.rotation.eval(frame).unwrap_or([0.0, 0.0, 0.0, 1.0]);
    let scl = node.scaling.eval(frame).unwrap_or([1.0, 1.0, 1.0]);
    let pivot = mdx.pivots.get(i).copied().unwrap_or([0.0, 0.0, 0.0]);

    // T(pivot) · T(trans) · R · S · T(-pivot)
    let local = mul(
        &mul(
            &mul(&translate(pivot), &translate(trans)),
            &mul(&rotate(rot), &scale(scl)),
        ),
        &translate([-pivot[0], -pivot[1], -pivot[2]]),
    );
    world[i] = mul(&world[i], &local);
    done[i] = true;
}

/// 蒙皮后的几何（位置 + 法线，与 `Geoset` 的顶点一一对应）
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Skinned {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
}

/// 按姿势变形一个网格。
///
/// 顶点组 → 矩阵组 → 节点下标：组里有多根骨骼时**取平均**（战3 没有权重）。
/// 组为空或下标越界时保持原坐标——宁可画一个静止的顶点，也不要整块模型消失。
pub fn skin(g: &Geoset, pose: &Pose) -> Skinned {
    // 每个矩阵组在 matrix_indices 里的起始偏移
    let mut starts = Vec::with_capacity(g.matrix_groups.len());
    let mut acc = 0usize;
    for n in &g.matrix_groups {
        starts.push(acc);
        acc += *n as usize;
    }

    let mut out = Skinned {
        positions: Vec::with_capacity(g.vertices.len()),
        normals: Vec::with_capacity(g.vertices.len()),
    };
    for (i, v) in g.vertices.iter().enumerate() {
        let n = g.normals.get(i).copied().unwrap_or([0.0, 0.0, 1.0]);
        let group = g.vertex_groups.get(i).copied().unwrap_or(0) as usize;
        let Some(&start) = starts.get(group) else {
            out.positions.push(*v);
            out.normals.push(n);
            continue;
        };
        let count = g.matrix_groups[group] as usize;
        let Some(indices) = g.matrix_indices.get(start..start + count) else {
            out.positions.push(*v);
            out.normals.push(n);
            continue;
        };
        let mut p = [0.0f32; 3];
        let mut nr = [0.0f32; 3];
        let mut used = 0usize;
        for idx in indices {
            let Some(m) = pose.matrix(*idx as usize) else {
                continue;
            };
            let tp = transform_point(m, *v);
            let tn = transform_dir(m, n);
            p[0] += tp[0];
            p[1] += tp[1];
            p[2] += tp[2];
            nr[0] += tn[0];
            nr[1] += tn[1];
            nr[2] += tn[2];
            used += 1;
        }
        if used == 0 {
            out.positions.push(*v);
            out.normals.push(n);
            continue;
        }
        let k = used as f32;
        out.positions.push([p[0] / k, p[1] / k, p[2] / k]);
        let len = (nr[0] * nr[0] + nr[1] * nr[1] + nr[2] * nr[2]).sqrt();
        out.normals.push(if len > 1e-6 {
            [nr[0] / len, nr[1] / len, nr[2] / len]
        } else {
            n
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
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
            n.translation.keys.push(w3assets::mdx::node::Key {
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
        n.rotation.keys.push(w3assets::mdx::node::Key {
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
}
