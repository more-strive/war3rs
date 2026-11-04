//! 骨骼姿势与蒙皮（R2/R2.6）：节点层级 → 世界矩阵 → 顶点变形。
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
//! R2.6 补上节点 `flags` 的两类语义，实现都搬到了 [`flags`] 子模块：
//! **不继承**（`0x1` 平移 / `0x2` 旋转 / `0x4` 缩放）决定父矩阵的哪几部分传下来，
//! **billboard**（`0x8` + 三个 `lock` 位）把面片的朝向换成相机朝向。
//! 后者是整个姿势层唯一"依赖视图"的地方——所以相机是 `Option`，不传就是绑定姿势。
//!
//! 确定性：这里只用 `sqrt`（归一化），不碰 sin/cos，也不做任何顺序
//! 不确定的求和——同一份模型 + 同一个帧号，逐位同输出。

use w3assets::mdx::node::flags as node_flags;
use w3assets::mdx::{Geoset, Mdx};

mod flags;

// 旗标语义全在 `flags` 子模块；这里只管"父矩阵 × 本节点局部矩阵"的拼装
use flags::{
    facing_of, lock_axis, locked, mul3, spherical, strip_inherited, strip_rotation, FALLBACK_FACING,
};

/// 4×4 行主序矩阵
pub type Mat4 = [[f32; 4]; 4];

/// 单位矩阵
pub const IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

/// 相机在**模型空间**的三根轴（billboard 用：面片要转向镜头）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera {
    pub right: [f32; 3],
    pub up: [f32; 3],
    /// 从眼睛指向模型
    pub fwd: [f32; 3],
}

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

pub(super) fn transform_point(m: &Mat4, p: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2] + m[0][3],
        m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2] + m[1][3],
        m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2] + m[2][3],
    ]
}

/// 组装一个对象（骨骼/发射器）的局部矩阵：`T(pivot)·T(trans)·R·S·T(-pivot)`。
///
/// R5 特效层复用同一条式子——发射器挂点与骨骼共用「绕轴心变换」的语义，
/// 分开写两份迟早漂移。
pub(super) fn node_local(pivot: [f32; 3], t: [f32; 3], r: [f32; 4], s: [f32; 3]) -> Mat4 {
    mul(
        &mul(
            &mul(&translate(pivot), &translate(t)),
            &mul(&rotate(r), &scale(s)),
        ),
        &translate([-pivot[0], -pivot[1], -pivot[2]]),
    )
}

/// 只用旋转部分变换方向（法线不该被平移影响）
pub(super) fn transform_dir(m: &Mat4, p: [f32; 3]) -> [f32; 3] {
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
    /// 这一帧真正被转向镜头的 billboard 节点数
    pub billboarded: usize,
}

impl Pose {
    /// 采样 `frame`（毫秒，模型全局时间轴）处的姿势，**不含** billboard
    pub fn sample(mdx: &Mdx, frame: f32) -> Self {
        Self::sample_with(mdx, frame, None)
    }

    /// 同上，但把相机喂进来——`Some` 时 billboard 面片会转向镜头
    pub fn sample_with(mdx: &Mdx, frame: f32, camera: Option<Camera>) -> Self {
        let n = mdx.nodes.len();
        let mut world = vec![IDENTITY; n];
        let mut done = vec![false; n];
        // 朝向只在真要用的时候算（要扫几何，别让不用 billboard 的路径白付钱）
        let facing: Option<Vec<Option<[f32; 3]>>> = camera.map(|_| {
            mdx.nodes
                .iter()
                .enumerate()
                .map(|(i, node)| {
                    (node.flags & node_flags::BILLBOARD_MASK != 0).then(|| facing_of(mdx, i))
                })
                .collect()
        });
        let mut billboarded = 0usize;
        for i in 0..n {
            resolve(
                mdx,
                i,
                frame,
                camera.as_ref(),
                facing.as_deref(),
                &mut world,
                &mut done,
                0,
                &mut billboarded,
            );
        }
        Self { world, billboarded }
    }

    pub fn matrix(&self, i: usize) -> Option<&Mat4> {
        self.world.get(i)
    }
}

/// 递归求一个节点的世界矩阵。
///
/// `depth` 是防环护栏：损坏文件里父子互相指（或自指）不该把栈打穿，
/// 超过 64 层就当根节点处理——比 abort 好，也比静默 NaN 好。
#[allow(clippy::too_many_arguments)]
fn resolve(
    mdx: &Mdx,
    i: usize,
    frame: f32,
    camera: Option<&Camera>,
    facing: Option<&[Option<[f32; 3]>]>,
    world: &mut [Mat4],
    done: &mut [bool],
    depth: usize,
    billboarded: &mut usize,
) {
    if done[i] {
        return;
    }
    let node = &mdx.nodes[i];
    let mut base = IDENTITY;
    if depth < 64 {
        if let Some(p) = node.parent(mdx.nodes.len()) {
            if p != i && !done[p] {
                resolve(
                    mdx,
                    p,
                    frame,
                    camera,
                    facing,
                    world,
                    done,
                    depth + 1,
                    billboarded,
                );
            }
            if p != i && done[p] {
                base = world[p];
            }
        }
    }

    // billboard 的朝向由相机决定，祖先的旋转因此必须整个剪掉——不然挂点一转头，
    // 面片就跟着甩，转了个寂寞。
    let billboard = camera.filter(|_| node.flags & node_flags::BILLBOARD_MASK != 0);
    if billboard.is_some() {
        base = strip_rotation(&base);
    }
    base = strip_inherited(&base, node.flags);

    let trans = node.translation.eval(frame).unwrap_or([0.0, 0.0, 0.0]);
    let rot = node.rotation.eval(frame).unwrap_or([0.0, 0.0, 0.0, 1.0]);
    let scl = node.scaling.eval(frame).unwrap_or([1.0, 1.0, 1.0]);
    let pivot = mdx.pivots.get(i).copied().unwrap_or([0.0, 0.0, 0.0]);

    let rot_mat = match billboard {
        Some(cam) => {
            let f = facing
                .and_then(|t| t.get(i).copied().flatten())
                .unwrap_or(FALLBACK_FACING);
            // 相机在模型空间里"朝我"的方向
            let target = mul3(cam.fwd, -1.0);
            *billboarded += 1;
            match lock_axis(node.flags).and_then(|a| locked(f, target, a)) {
                Some(m) => m,
                None => spherical(f, target, cam.up),
            }
        }
        None => rotate(rot),
    };

    // T(pivot) · T(trans) · R · S · T(-pivot)
    let local = mul(
        &mul(
            &mul(&translate(pivot), &translate(trans)),
            &mul(&rot_mat, &scale(scl)),
        ),
        &translate([-pivot[0], -pivot[1], -pivot[2]]),
    );
    world[i] = mul(&base, &local);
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
mod tests;
