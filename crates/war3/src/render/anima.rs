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
//! - **节点域=跨节全局 id 带**（E-0235 事实㉑ 消费·带升级刀）：终结体
//!   `FUN_6f81dd60` 的 id 表（`index|typeId` 十臂）即「注册序=声明序×
//!   节内序」的跨节全局带，parentId 在终结期经该表换算为对象指针——
//!   节点带取 BONE/LITE/HELP/ATCH/PREM/EVTS/PRE2/CLID/RIBB/SNEM 十节
//!   gen 核按 objectId 升序（GEOA 无注册面不入）；父链=parent_id 经带
//!   解析（旧承载 bones+helpers 拼接会把 LITE 段 id 误映射到 helpers
//!   前段、helper 自身带位偏移——本刀修复）。**带序≠拓扑序（真档
//!   实测）**：全带含后向父链（子 id<父 id），求值=备忘录递归非声明序
//!   单遍（旧「声明序=拓扑序」为双节拼接下的推论，全带面证伪）。
//! - GNDX=每顶点 u8 **矩阵组下标**（提交站字节消费实证）；直寻带承载
//!   =刀10·⑤班既有 carry（GNDX→MTGC/MATS→节点 id 间接链未证=沿留④）。
//!   **带升级刀语料普查佐证（MainMenu3d.mdx）**：逐 geoset GNDX max
//!   ∈{0..129}（全部 ≪ u8 域上限 255），MTGC 首 dword 串呈
//!   `[组员数,骨 id,…]` 扁平形候选——u8 值域与「扁平矩阵表下标」候选
//!   相容、与「全局骨 id 直寻」在 >256 骨模型上不相容；间接链真身
//!   （FUN_6f749c10「矩阵组 u16 展开」体）=沿留④ 下一取证向量，本刀
//!   不改承载语义（直寻带=组带前段重合域，两假说在同值域内输出一致）。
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
/// crate 内公开=相机键轨（KCTR/KTTR/KCRL）镜头动画面复用（P2 摄像机刀）。
pub(crate) fn sample_track(track: &KeyTrackF32, t: f32) -> Vec<f32> {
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
    /// 全节点（跨节全局 id 带序，objectId 升序——E-0235 事实㉑）。
    nodes: Vec<GenObject>,
    /// 带序节点 id（审计面；带下标↔文件 objectId 一一对应——语料锚
    /// 「objectId 顺序零跳」下 `band_ids()[i] == i as u32`）。
    band_ids: Vec<u32>,
    /// 带下标→父带下标（根=usize::MAX；带外父 id=根承载——终结体对带外
    /// parent_id 无注册行为面，语料零样本，注记不猜）。
    parents: Vec<usize>,
    /// 节点名→带下标（父子解析；同名后见覆盖——与带序一致）。
    index: std::collections::HashMap<String, usize>,
    /// 循环播放序列的毫秒周期。
    pub period_ms: u32,
}

impl Skeleton {
    /// 以模型建（节点域=跨节全局 id 带：十节 gen 核按 objectId 升序，
    /// E-0235 事实㉑ id 表序；序列=首个循环序列）。
    pub fn build(model: &MdlxModel) -> Self {
        // 十节 gen 核收集（顺序无关——收尾统一按 id 升序成带；与
        // `MdlxModel::node_registry` 同节集合，GEOA/TXAN/CAMS 无 id 注册
        // 面不入）。
        let mut band: Vec<GenObject> = Vec::new();
        for b in &model.bones {
            band.push(b.node.clone());
        }
        for l in &model.lights {
            band.push(l.node.clone());
        }
        for h in &model.helpers {
            band.push(h.clone());
        }
        for a in &model.attachments {
            band.push(a.node.clone());
        }
        for e in &model.particle_emitters1 {
            band.push(e.node.clone());
        }
        for e in &model.events {
            band.push(e.node.clone());
        }
        for e in &model.particle_emitters2 {
            band.push(e.node.clone());
        }
        for c in &model.collision_shapes {
            band.push(c.node.clone());
        }
        for r in &model.ribbon_emitters {
            band.push(r.node.clone());
        }
        for e in &model.sound_emitters {
            band.push(e.node.clone());
        }
        // id 升序成带（稳定序：同 id 语料零样本，后见覆盖注记）。
        band.sort_by_key(|n| n.object_id);
        let band_ids: Vec<u32> = band.iter().map(|n| n.object_id).collect();
        let id_to_band: std::collections::HashMap<u32, usize> = band_ids
            .iter()
            .enumerate()
            .map(|(i, id)| (*id, i))
            .collect();
        let index: std::collections::HashMap<String, usize> = band
            .iter()
            .enumerate()
            .map(|(i, n)| (n.name.clone(), i))
            .collect();
        let parents: Vec<usize> = band
            .iter()
            .map(|n| {
                if n.parent_id == 0xffff_ffff {
                    usize::MAX
                } else {
                    id_to_band.get(&n.parent_id).copied().unwrap_or(usize::MAX)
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
            nodes: band,
            band_ids,
            parents,
            index,
            period_ms,
        }
    }

    /// 时刻 T（毫秒，序列域内已取模）→全骨世界变换。
    ///
    /// **带序≠拓扑序（真档定谳·带升级刀实测）**：跨节全局 id 带按
    /// objectId 升序，但真档含**后向父链**（子 id<父 id——如骨父定在
    /// 后节节点；旧 bones+helpers 双节拼接不暴露此形，十节全带必现）。
    /// 故求值=备忘录递归（父链深度优先，结果与遍历序无关）；环=语料
    /// 零样本（in_progress 抵达=按根局部承载+debug 断言在册）。
    pub fn evaluate(&self, t: f32) -> Vec<Xform> {
        let n = self.nodes.len();
        let mut world = vec![None; n];
        let mut visiting = vec![false; n];
        for i in 0..n {
            self.eval_node(i, t, &mut world, &mut visiting);
        }
        world.into_iter().map(|w| w.unwrap_or(IDENTITY)).collect()
    }

    /// 备忘录递归求值单节点（父链深度优先；环=根局部承载）。
    fn eval_node(
        &self,
        i: usize,
        t: f32,
        world: &mut [Option<Xform>],
        visiting: &mut [bool],
    ) -> Xform {
        if let Some(w) = world[i] {
            return w;
        }
        if visiting[i] {
            // 环=语料零样本面：按根局部承载（不 panic 不死循环），调试
            // 档断言在册。
            debug_assert!(false, "父链环（语料零样本）：节点带位 {i}");
            let local = node_local(&self.nodes[i], t);
            world[i] = Some(local);
            return local;
        }
        visiting[i] = true;
        let local = node_local(&self.nodes[i], t);
        let p = self.parents[i];
        let w = if p == usize::MAX {
            local
        } else {
            mul(&self.eval_node(p, t, world, visiting), &local)
        };
        visiting[i] = false;
        world[i] = Some(w);
        w
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// 带序节点 id（审计面；带下标↔objectId 对应关系见字段注）。
    pub fn band_ids(&self) -> &[u32] {
        &self.band_ids
    }

    /// 带下标→父带下标（`None`=根：parent_id 0xffffffff 或带外 id 承载）。
    pub fn parent_index(&self, i: usize) -> Option<usize> {
        match self.parents.get(i) {
            Some(&p) if p != usize::MAX => Some(p),
            _ => None,
        }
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
}
