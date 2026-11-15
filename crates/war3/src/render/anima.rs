//! 模型骨架动画求值器（E-0235 刀10·⑤班消费面：主菜单背景动画面）。
//!
//! **工程承载声明（未证处不实现——沿留登记）**：
//! - 插值形：lineType 0=线性/1=线性/2=Bezier/3=Hermite——Bezier/Hermite
//!   分段式样条系数未取 REA 体（切线域在档未消费，首程线性承载+登记；
//!   lineType>1 帧首尾值锚定=线性段与其端点重合，形差有界）。
//! - 旋转：KGRT dim4=四元数（wxyz 或 xyzw 布局未证——首程 wxyz 承载；
//!   归一化+球面插值 slerp；布局若反=视觉差异非崩溃面，登记沿留）。
//! - 骨矩阵域：FUN_6f0f1370 蒙皮站实证=0x30 步进 {3×3 旋转缩放 +平移}
//!   列主序乘位（`pfVar15[1] = m1·x + m4·y + m7·z + m10`）——本面同构
//!   行列乘式组装。
//! - GNDX=每顶点**骨矩阵下标**（提交站字节消费实证）；矩阵下标域=骨序
//!   表（FUN_6f749c10 崖面消费体：`geoset[GNDX]→骨句柄表`——本面以
//!   bones+helpers 声明序承载，跨节节点序未证沿留）。
//! - 序列选一：首程 Stand（sequences[0]）区间循环；nonLooping 门=尾帧
//!   保持（Morph Alternate 形态不进首程）。

use crate::model::{GenObject, KeyTrackF32, MdlxModel};

/// 4×4 变换（列主序；与 model3d::Mat4 同族）。
pub type Xform = [f32; 16];

pub const IDENTITY: Xform = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

fn mul(a: &Xform, b: &Xform) -> Xform {
    let mut o = [0.0f32; 16];
    for c in 0..4 {
        for r in 0..4 {
            o[c * 4 + r] = b[r] * a[c * 4]
                + b[4 + r] * a[c * 4 + 1]
                + b[8 + r] * a[c * 4 + 2]
                + b[12 + r] * a[c * 4 + 3];
        }
    }
    o
}

/// 线性插值键轨采样（lineType>1 切线域未消费=线性承载，模块头声明）。
fn sample_track(track: &KeyTrackF32, t: f32) -> Vec<f32> {
    let frames = &track.frames;
    if frames.is_empty() {
        return Vec::new();
    }
    if frames.len() == 1 || t <= frames[0].time as f32 {
        return frames[0].values.clone();
    }
    let last = &frames[frames.len() - 1];
    if t >= last.time as f32 {
        return last.values.clone();
    }
    for w in frames.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        if t >= a.time as f32 && t <= b.time as f32 {
            let span = (b.time - a.time) as f32;
            let f = if span > 0.0 {
                (t - a.time as f32) / span
            } else {
                0.0
            };
            return a
                .values
                .iter()
                .zip(&b.values)
                .map(|(x, y)| x + (y - x) * f)
                .collect();
        }
    }
    last.values.clone()
}

fn quat_slerp(a: &[f32], b: &[f32], f: f32) -> [f32; 4] {
    let mut d = 0.0f32;
    for i in 0..4 {
        d += a[i] * b[i];
    }
    let mut bb = [b[0], b[1], b[2], b[3]];
    if d < 0.0 {
        for v in bb.iter_mut() {
            *v = -*v;
        }
        d = -d;
    }
    if d > 0.9995 {
        let mut o = [0.0f32; 4];
        for i in 0..4 {
            o[i] = a[i] + (bb[i] - a[i]) * f;
        }
        let l = (o[0] * o[0] + o[1] * o[1] + o[2] * o[2] + o[3] * o[3]).sqrt();
        for v in o.iter_mut() {
            *v /= l;
        }
        return o;
    }
    let th = d.clamp(-1.0, 1.0).acos();
    let (s, _c) = th.sin_cos();
    if s.abs() < 1e-6 {
        return [a[0], a[1], a[2], a[3]];
    }
    let wa = ((1.0 - f) * th).sin() / s;
    let wb = (f * th).sin() / s;
    [
        a[0] * wa + bb[0] * wb,
        a[1] * wa + bb[1] * wb,
        a[2] * wa + bb[2] * wb,
        a[3] * wa + bb[3] * wb,
    ]
}

/// 四元数（wxyz 承载）→3×3（列主序 9 元）。
fn quat_to_mat3(q: &[f32]) -> [f32; 9] {
    let (x, y, z, w) = (q[1], q[2], q[3], q[0]);
    [
        1.0 - 2.0 * (y * y + z * z),
        2.0 * (x * y + z * w),
        2.0 * (x * z - y * w),
        2.0 * (x * y - z * w),
        1.0 - 2.0 * (x * x + z * z),
        2.0 * (y * z + x * w),
        2.0 * (x * z + y * w),
        2.0 * (y * z - x * w),
        1.0 - 2.0 * (x * x + y * y),
    ]
}

/// 节点局部变换（位移/旋转/缩放键轨采样→复合）。
fn node_local(node: &GenObject, t: f32) -> Xform {
    let tr = node
        .translation
        .as_ref()
        .and_then(|k| (k.dim() == 3).then(|| sample_track(k, t)))
        .unwrap_or_else(|| vec![0.0, 0.0, 0.0]);
    let sc = node
        .scale
        .as_ref()
        .and_then(|k| (k.dim() == 3).then(|| sample_track(k, t)))
        .unwrap_or_else(|| vec![1.0, 1.0, 1.0]);
    let mut m = IDENTITY;
    let r3 = node
        .rotation
        .as_ref()
        .and_then(|k| {
            (k.dim() == 4).then(|| {
                if k.frames.len() == 1 {
                    k.frames[0].values.clone()
                } else {
                    // 逐段 slerp（采样窗口与线性同门）。
                    let frames = &k.frames;
                    if t <= frames[0].time as f32 {
                        frames[0].values.clone()
                    } else if t >= frames[frames.len() - 1].time as f32 {
                        frames[frames.len() - 1].values.clone()
                    } else {
                        let mut out = frames[0].values.clone();
                        for w in frames.windows(2) {
                            let (a, b) = (&w[0], &w[1]);
                            if t >= a.time as f32 && t <= b.time as f32 {
                                let span = (b.time - a.time) as f32;
                                let f = if span > 0.0 {
                                    (t - a.time as f32) / span
                                } else {
                                    0.0
                                };
                                out = quat_slerp(&a.values, &b.values, f).to_vec();
                                break;
                            }
                        }
                        out
                    }
                }
            })
        })
        .unwrap_or_else(|| vec![1.0, 0.0, 0.0, 0.0]);
    let rot = quat_to_mat3(&r3);
    // 列主序：旋转×缩放（逐列缩放）+平移。
    for c in 0..3 {
        for r in 0..3 {
            m[c * 4 + r] = rot[c * 3 + r] * sc[c];
        }
    }
    m[12] = tr[0];
    m[13] = tr[1];
    m[14] = tr[2];
    m
}

/// 骨架求值器（预建层级；时刻 T→全骨世界矩阵）。
#[derive(Clone)]
pub struct Skeleton {
    /// 全节点（bones+helpers 声明序）。
    nodes: Vec<GenObject>,
    /// 骨下标→父下标（根=usize::MAX）。
    parents: Vec<usize>,
    /// 节点名→下标（父子解析）。
    index: std::collections::HashMap<String, usize>,
    /// 循环播放序列的毫秒周期。
    pub period_ms: u32,
}

impl Skeleton {
    /// 以模型建（节点域=bones+helpers；序列=首个循环序列）。
    pub fn build(model: &MdlxModel) -> Self {
        let mut nodes: Vec<GenObject> = Vec::new();
        for b in &model.bones {
            nodes.push(b.node.clone());
        }
        for h in &model.helpers {
            nodes.push(h.clone());
        }
        let index: std::collections::HashMap<String, usize> = nodes
            .iter()
            .enumerate()
            .map(|(i, n)| (n.name.clone(), i))
            .collect();
        let parents: Vec<usize> = (0..nodes.len())
            .map(|i| {
                let pid = nodes[i].parent_id;
                if pid == 0xffff_ffff {
                    usize::MAX
                } else {
                    // parent_id=对象 id 域→下标解析（id==下标在真档成立：
                    // E-0235 节点域锚 objectId 顺序零跳）。
                    (pid as usize).min(nodes.len().saturating_sub(1))
                }
            })
            .collect();
        let period_ms = model
            .sequences
            .iter()
            .find(|s| s.non_looping == 0)
            .map(|s| s.interval.1.saturating_sub(s.interval.0))
            .unwrap_or(0);
        Self {
            nodes,
            parents,
            index,
            period_ms,
        }
    }

    /// 时刻 T（毫秒，序列域内已取模）→全骨世界变换。
    pub fn evaluate(&self, t: f32) -> Vec<Xform> {
        let n = self.nodes.len();
        let mut world = vec![IDENTITY; n];
        // 声明序=拓扑序（父 id 恒小于子——真档锚 objectId 顺序；逆序兜底
        // 不做环检测：parent_id 域锚定后环=语料零样本）。
        for i in 0..n {
            let local = node_local(&self.nodes[i], t);
            let p = self.parents[i];
            world[i] = if p == usize::MAX {
                local
            } else {
                mul(&world[p], &local)
            };
        }
        world
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn index_of(&self, name: &str) -> Option<usize> {
        self.index.get(name).copied()
    }
}

/// 顶点蒙皮（GNDX 单骨刚性承载——权重顶点组〔多骨平滑〕语料面未证沿留：
/// 真档 GNDX 逐顶点单值+MTGC 分组，FUN_6f0f1370 蒙皮站亦单矩阵路径）。
pub fn skin_vertex(v: [f32; 3], bone_idx: u8, world: &[Xform]) -> [f32; 3] {
    let m = world.get(bone_idx as usize).copied().unwrap_or(IDENTITY);
    [
        m[0] * v[0] + m[4] * v[1] + m[8] * v[2] + m[12],
        m[1] * v[0] + m[5] * v[1] + m[9] * v[2] + m[13],
        m[2] * v[0] + m[6] * v[1] + m[10] * v[2] + m[14],
    ]
}

// —————————————————
// 测试（真档姿态锚）
// —————————————————

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quat_slerp_identity() {
        let a = [1.0, 0.0, 0.0, 0.0];
        let q = quat_slerp(&a, &a, 0.5);
        assert!((q[0] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn quat_to_mat3_identity() {
        let m = quat_to_mat3(&[1.0, 0.0, 0.0, 0.0]);
        assert!((m[0] - 1.0).abs() < 1e-6 && m[1].abs() < 1e-6);
    }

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
        let mid = sample_track(&k, 500.0);
        assert_eq!(mid, vec![5.0, 10.0, 15.0]);
        let before = sample_track(&k, -10.0);
        assert_eq!(before, vec![0.0, 0.0, 0.0]);
        let after = sample_track(&k, 5000.0);
        assert_eq!(after, vec![10.0, 20.0, 30.0]);
    }

    #[test]
    fn skin_identity_vertex() {
        let w = [IDENTITY];
        let v = skin_vertex([1.0, 2.0, 3.0], 0, &w);
        assert_eq!(v, [1.0, 2.0, 3.0]);
    }
}
