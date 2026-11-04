//! 节点 `flags` 的语义实现（R2.6）：不继承与 billboard。
//!
//! 两类旗标落在同一个地方——**父矩阵 / 本节点矩阵怎么拼**：
//!
//! - `DontInherit*`（`0x1` 平移 / `0x2` 旋转 / `0x4` 缩放）：把父矩阵里对应的
//!   分量剪掉再左乘。注意是**分量裁剪**，不是"父矩阵换成单位阵"——父节点放大
//!   3 倍时子节点还得跟着变大，只有旋转该被丢掉。
//! - `Billboarded`（`0x8`）与三个 `lock` 位（`0x10/0x20/0x40`）：把节点的旋转
//!   换成"面片朝向镜头"。朝向轴由**只属于这根骨骼**的几何反推（见 `facing_of`），
//!   不能写死：真语料里 2 142/2 315 是 `+X`，剩下 7% 是 `-X`/`+Z`/斜向。
//!
//! 相机锚定（`0x80`，语料里 19 个）**不做**：它的语义是跟随相机平移，正交静帧
//! 里没有对应概念。

use w3assets::mdx::node::flags as node_flags;
use w3assets::mdx::Mdx;

use super::super::{cross, dot, normalize};
use super::{mul, Mat4, IDENTITY};

/// 去掉矩阵的旋转，只留缩放（对角取三列的模长）
///
/// 这是 `DontInheritRotation` 的实现口径：父节点转过 30°，子节点不该跟着转，
/// 但父节点被拉大 2 倍时子节点还得跟着变大——所以不能把父矩阵整个换成单位阵。
pub(super) fn strip_rotation(m: &Mat4) -> Mat4 {
    let mut out = IDENTITY;
    for c in 0..3 {
        let col = [m[0][c], m[1][c], m[2][c]];
        out[c][c] = dot(col, col).sqrt();
        out[c][3] = m[c][3];
    }
    out
}

/// 去掉矩阵的缩放，只留旋转（三列各自归一化）
pub(super) fn strip_scaling(m: &Mat4) -> Mat4 {
    let mut out = *m;
    for c in 0..3 {
        let col = [m[0][c], m[1][c], m[2][c]];
        let len = dot(col, col).sqrt().max(1e-6);
        out[0][c] = m[0][c] / len;
        out[1][c] = m[1][c] / len;
        out[2][c] = m[2][c] / len;
    }
    out
}

/// 按节点 `flags` 剪掉父矩阵里"不该继承"的部分
pub(super) fn strip_inherited(m: &Mat4, bits: u32) -> Mat4 {
    let mut out = *m;
    if bits & node_flags::DONT_INHERIT_ROTATION != 0 {
        out = strip_rotation(&out);
    }
    if bits & node_flags::DONT_INHERIT_SCALING != 0 {
        out = strip_scaling(&out);
    }
    if bits & node_flags::DONT_INHERIT_TRANSLATION != 0 {
        out[0][3] = 0.0;
        out[1][3] = 0.0;
        out[2][3] = 0.0;
    }
    out
}

/// billboard 的锁定轴（`0x10/0x20/0x40`）：只绕这一根轴转
pub(super) fn lock_axis(bits: u32) -> Option<[f32; 3]> {
    if bits & node_flags::BILLBOARDED_LOCK_X != 0 {
        Some([1.0, 0.0, 0.0])
    } else if bits & node_flags::BILLBOARDED_LOCK_Y != 0 {
        Some([0.0, 1.0, 0.0])
    } else if bits & node_flags::BILLBOARDED_LOCK_Z != 0 {
        Some([0.0, 0.0, 1.0])
    } else {
        None
    }
}

/// 让一根"朝向轴"转到指定方向的旋转矩阵（球面 billboard）
pub(super) fn spherical(facing: [f32; 3], target: [f32; 3], cam_up: [f32; 3]) -> Mat4 {
    let e1 = normalize(facing);
    // 参考上方向不能与朝向平行，否则叉乘退化——Z 向上为主，撞上了换 Y
    let up_ref = if e1[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let e2 = normalize(sub(up_ref, mul3(e1, dot(up_ref, e1))));
    let e3 = cross(e1, e2);

    let t1 = normalize(target);
    let t2 = normalize(sub(cam_up, mul3(t1, dot(cam_up, t1))));
    let t3 = cross(t1, t2);

    // R = [t1 t2 t3] · [e1 e2 e3]ᵀ（基是正交的，转置即逆）
    mul(&basis(t1, t2, t3), &transpose3(&basis(e1, e2, e3)))
}

/// 锁定单轴的 billboard：绕 `axis` 转，另一维保持不动
///
/// 朝向轴沿锁定轴的分量必须**原样保留**（绕该轴转改变不了它），只把垂直
/// 分量尽量转向镜头。`None` = 退化（朝向与轴线平行），交给球面版本兜底。
pub(super) fn locked(facing: [f32; 3], target: [f32; 3], axis: [f32; 3]) -> Option<Mat4> {
    let pf = sub(facing, mul3(axis, dot(facing, axis)));
    let pn = sub(target, mul3(axis, dot(target, axis)));
    let (lf, ln) = (dot(pf, pf).sqrt(), dot(pn, pn).sqrt());
    if lf < 1e-4 || ln < 1e-4 {
        return None;
    }
    let e1 = mul3(pf, 1.0 / lf);
    let e2 = axis;
    let e3 = cross(e1, e2);
    let t1 = mul3(pn, 1.0 / ln);
    let t2 = axis;
    let t3 = cross(t1, t2);
    Some(mul(&basis(t1, t2, t3), &transpose3(&basis(e1, e2, e3))))
}

fn transpose3(m: &Mat4) -> Mat4 {
    [
        [m[0][0], m[1][0], m[2][0], 0.0],
        [m[0][1], m[1][1], m[2][1], 0.0],
        [m[0][2], m[1][2], m[2][2], 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(super) fn mul3(v: [f32; 3], k: f32) -> [f32; 3] {
    [v[0] * k, v[1] * k, v[2] * k]
}

/// 法线朝向兜底：真语料 2 349 个 billboard 骨骼里 2 142 个的几何朝 +X，
/// 也就是"模型正面"。取不到几何时用它，至少方向不是瞎猜的。
pub(super) const FALLBACK_FACING: [f32; 3] = [1.0, 0.0, 0.0];

/// 从**只属于这根骨骼**的几何反推它的面片朝向（模型空间）
///
/// 不能拿整块网格的平均法线：一个骨骼常常出现在全身网格的矩阵组里，那样
/// 算出来的"朝向"是身体的平均法线，把身体转去朝镜头就是灾难。所以只认
/// `matrix_groups` 里**只有它一个**的那些组。
///
/// 权重用**面积**（叉积不归一化）：交叉面片（两片互相垂直）求和会部分抵消，
/// 归一化后落在两片之间，属于"哪边都能看见一点"的折中，比随便挑一片稳。
pub(super) fn facing_of(mdx: &Mdx, node_ix: usize) -> [f32; 3] {
    let mut acc = [0.0f64; 3];
    for g in &mdx.geosets {
        // 每个矩阵组在 matrix_indices 里的起点
        let mut starts = Vec::with_capacity(g.matrix_groups.len());
        let mut at = 0usize;
        for n in &g.matrix_groups {
            starts.push(at);
            at += *n as usize;
        }
        for (gi, &cnt) in g.matrix_groups.iter().enumerate() {
            let Some(ixs) = g.matrix_indices.get(starts[gi]..starts[gi] + cnt as usize) else {
                continue;
            };
            if ixs.len() != 1 || ixs[0] != node_ix as u32 {
                continue;
            }
            for f in g.faces.as_chunks::<3>().0 {
                let (ia, ib, ic) = (f[0] as usize, f[1] as usize, f[2] as usize);
                let (Some(a), Some(b), Some(c)) =
                    (g.vertices.get(ia), g.vertices.get(ib), g.vertices.get(ic))
                else {
                    continue;
                };
                // 三个顶点都得属于这个组，否则这块面其实由别的骨骼主导
                let same = [ia, ib, ic]
                    .iter()
                    .all(|i| g.vertex_groups.get(*i).copied().unwrap_or(0) as usize == gi);
                if !same {
                    continue;
                }
                let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                let e2 = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
                let n = cross(e1, e2); // 模长即两倍面积
                acc[0] += n[0] as f64;
                acc[1] += n[1] as f64;
                acc[2] += n[2] as f64;
            }
        }
    }
    let v = [acc[0] as f32, acc[1] as f32, acc[2] as f32];
    if dot(v, v).sqrt() < 1e-4 {
        FALLBACK_FACING
    } else {
        normalize(v)
    }
}

/// 三根列向量拼成矩阵（不含平移）
pub(super) fn basis(e1: [f32; 3], e2: [f32; 3], e3: [f32; 3]) -> Mat4 {
    [
        [e1[0], e2[0], e3[0], 0.0],
        [e1[1], e2[1], e3[1], 0.0],
        [e1[2], e2[2], e3[2], 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
}
