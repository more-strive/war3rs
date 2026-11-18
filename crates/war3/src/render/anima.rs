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
//! - GNDX=每顶点 u8 **矩阵组下标**（提交站字节消费实证）；**组链消费刀
//!   （E-0235 ac 班 raw 直读）定谳**：FUN_6f749c10 逐组循环——组尺寸读
//!   `doc+0x58`（MTGC，×4 步）+运行偏移 `local_14` 步进，`Ordinal_405(旧,
//!   组尺寸×2)` u16 数组+逐 u16 拷贝 `MATS[off+i]`（源=`doc+0x68`）——
//!   **GNDX→组→组员节点 id 表**三段间接链（旧「直寻带」承载退役）。语料
//!   普查（三模型 54 集）：sum(MTGC)==MATS 数 54/54、GNDX max<组数全过、
//!   非恒等映射常态（MainMenu3d 509/529 组——组 0=[255]、组 1=[255,256]）、
//!   节点 id 域越 u8（mats_max=373——引擎 u16 数组同证，本面 `u16` 域）。
//!   **ak 班装载侧定谳**（事实㉓）：运行期矩阵组带=FUN_6f749a00 三段装载
//!   ——源 `[文档+0x70 计数]/[+0x74 基]` 0x18 步长记录 `{+0 值,+0xc 长,
//!   +0x10 u16 指针}`→槽 `[模型对象+0x74]`（与 FUN_6f749c10 准备体互补）
//!   ——**u16 域证据闭合**；渲染分派形=FUN_6f7c0c20 侵入链循环虚调
//!   `节点+0x10 对象 vtable 槽 0x10c`（this=[帧对象+4]——求值本体未达，
//!   多骨组合语义维持沿留）。
//!   **多骨组组合语义未证**（等权/加权混合沿留 vt+0x10c 求值真身取证）：
//!   首组员刚性承载+`multi_group_vertices` 审计计数，不宣称原版行为。
//! - **蒙皮施加形=E-0260 ② 定谳消费（0x30 调色板路径）**：FUN_6f0f1370
//!   蒙皮核逐式转录——逐顶点 u8 索引（GNDX）→调色板条目 `[palette]+
//!   idx*0x30`（12 浮点=4x3 列主序：三基列+平移列）→`out=行·(x,y,z)+平移`
//!   ；法线=同矩阵免平移。**顶点级零多骨加权（u8 直索引，无权重域无混合
//!   算术=定谳如实转录）**；多骨组语义唯一落点=调色板构建侧（U-① 组合
//!   积 vs 首员未定谳——本面首员承载+审计注记原样，不升级不定谳）。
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
            // 列主序 A·B：eval_node 传入 parent、local；反序会把子平移
            // 留在世界轴，纯平移测试因可交换而无法检出。
            o[c * 4 + r] = a[r] * b[c * 4]
                + a[4 + r] * b[c * 4 + 1]
                + a[8 + r] * b[c * 4 + 2]
                + a[12 + r] * b[c * 4 + 3];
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

/// 顶点蒙皮·带下标形（历史承载；**现役蒙皮面=下方 0x30 调色板路径**，
/// 本体保留=交叉对拍面+零骨架兼容面）。`node`=**节点带下标**〔经 GNDX→
/// 组→组员解析，u16 域〕；单骨组=证据闭合，多骨组=首组员刚性承载——
/// 组合语义未证沿留 U-① 调色板构建体。
pub fn skin_vertex(v: [f32; 3], node: u16, world: &[Xform]) -> [f32; 3] {
    let m = world.get(node as usize).copied().unwrap_or(IDENTITY);
    [
        m[0] * v[0] + m[4] * v[1] + m[8] * v[2] + m[12],
        m[1] * v[0] + m[5] * v[1] + m[9] * v[2] + m[13],
        m[2] * v[0] + m[6] * v[1] + m[10] * v[2] + m[14],
    ]
}

// —————————————————
// E-0260 ②消费：0x30 蒙皮调色板路径（FUN_6f0f1370 蒙皮核逐式转录）
// —————————————————

/// 蒙皮调色板条目（0x30 字节=12 浮点；4x3 列主序内存序：3 浮点一列，
/// 列 0..2=基向量、列 3=平移——E-0260 ②「行 0={m0,m3,m6,m9}/行 1={m1,m4,
/// m7,m10}/行 2={m2,m5,m8,m11}，平移=每行第 4 列」的内存序对合：e[i]=mi，
/// 行 r 第 c 列=e[3c+r]）。
pub type PaletteEntry = [f32; 12];

/// 4×4 列主序世界变换 → 0x30 调色板条目（第 4 行舍弃——引擎条目=3x4
/// 仿射：三基列+平移列；平移=Xform 第 3 列 m[12..15]）。
pub fn xform_to_palette_entry(m: &Xform) -> PaletteEntry {
    [
        m[0], m[1], m[2], // 列 0
        m[4], m[5], m[6], // 列 1
        m[8], m[9], m[10], // 列 2
        m[12], m[13], m[14], // 列 3=平移
    ]
}

/// 顶点经调色板条目变换（FUN_6f0f1370 位置臂逐式转录——e235u raw 伪码
/// `pfVar15[1]=p1·x+p4·y+p7·z+p10`／`pfVar15[2]=p2·x+p5·y+p8·z+p11`／
/// `pfVar15[0]=p0·x+p3·y+p6·z+p9`；u8 索引选单条目，零加权无混合算术）。
pub fn palette_transform_vertex(e: &PaletteEntry, v: [f32; 3]) -> [f32; 3] {
    [
        e[0] * v[0] + e[3] * v[1] + e[6] * v[2] + e[9],
        e[1] * v[0] + e[4] * v[1] + e[7] * v[2] + e[10],
        e[2] * v[0] + e[5] * v[1] + e[8] * v[2] + e[11],
    ]
}

/// 法线经调色板条目变换（FUN_6f0f1370 法线臂逐式转录：同矩阵免平移——
/// 线性部分与位置臂逐项一致）。当前网格面（`{pos3,uv2}` 20B 步长）无
/// NRMS 带，本函数=证据面完备承载（E-0235 NRMS 载荷在档未消费）。
pub fn palette_transform_normal(e: &PaletteEntry, n: [f32; 3]) -> [f32; 3] {
    [
        e[0] * n[0] + e[3] * n[1] + e[6] * n[2],
        e[1] * n[0] + e[4] * n[1] + e[7] * n[2],
        e[2] * n[0] + e[5] * n[1] + e[8] * n[2],
    ]
}

// —————————————————
// GNDX→MTGC/MATS 组链解析（E-0235 ac 班 FUN_6f749c10 消费·组链刀）
// —————————————————

/// 逐顶点节点带下标+蒙皮调色板输入表（`ModelMesh::build` 顶点序对齐——
/// 非空几何集按声明序串接；零骨架/零组几何集不消费=bind pose 承载）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct VertexNodeMap {
    /// 逐顶点节点带下标（GNDX 组链解析产物——单骨组=组员 id；多骨组=首
    /// 组员〔组合语义未证的首程承载〕；0x30 调色板路径的交叉对拍面）。
    pub node_of_vertex: Vec<u16>,
    /// 多骨组顶点计数（首组员承载的审计面——U-① 取证前不宣称原版）。
    pub multi_group_vertices: usize,
    /// 逐顶点 GNDX 原值（**0x30 调色板直索引承载**——E-0260 ② 蒙皮核的
    /// 索引域：引擎逐顶点 u8 读带→`[palette]+idx*0x30` 选条目）。
    pub group_of_vertex: Vec<u8>,
    /// 逐顶点消费几何集序（调色板带选通；下标进 [`Self::palette_nodes`]）
    pub geoset_of_vertex: Vec<usize>,
    /// 逐消费几何集调色板构建侧带下标表：`palette_nodes[s][g]`=几何集 s
    /// 组 g **首组员**的节点带下标（条目=该节点世界变换经
    /// [`xform_to_palette_entry`] 折算）。
    ///
    /// **U-① 未定谳承载原样**：多骨组语义唯一落点=调色板构建侧（E-0260
    /// ③——逐组矩阵=成员矩阵组合积 vs 首员承载未定谳）；本面=首员承载+
    /// 审计注记，不升级为定谳、不猜组合式。
    pub palette_nodes: Vec<Vec<usize>>,
}

/// 组链解析失败面（结构化拒绝——语料零命中，档损承载）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VertexNodeMapError {
    /// GNDX 越组数（组下标域外）。
    GroupIndexOutOfRange {
        geoset: usize,
        group: u8,
        group_count: usize,
    },
    /// 组员节点 id 越骨架带（带 id→下标解析 miss）。
    NodeOutOfBand {
        geoset: usize,
        node: u32,
        band_size: usize,
    },
    /// MTGC/MATS 表失配（sum ≠ MATS 数——引擎越界读信任域，产品侧结构化拒）。
    GroupTableMismatch {
        geoset: usize,
        sum: usize,
        mats: usize,
    },
}

// ─────────────────────────
// ak 班消费（E-0235 增补 ak：管理器/装载带/渲染分派形——2026-11-17）
// ─────────────────────────

/// 模型管理器静态槽（0x6fbedf5c；FUN_6f748610@0x6f7486e3 后 CALL
/// FUN_6f748c90 GetOrInsert——.bss 全零=CRT 初始化器表注册，E-0232 表2 同族）。
pub const MODEL_MANAGER_SLOT: u32 = 0x6fbe_df5c;
/// 管理器 ctor VA（FUN_6f94ca70——TSHashTable<CliffModelHash,
/// HASHKEY_STRI>::vftable，RTTI 直名三站互证）。
pub const MODEL_MANAGER_CTOR: u32 = 0x6f94_ca70;
/// 节点分配标签（`AUCliffModelHash`——Ordinal_401(…,param_3|8)+侵入双链插入）。
pub const MODEL_NODE_TAG: &str = "AUCliffModelHash";
/// 渲染分派体 VA（FUN_6f7c0c20：侵入链 for 循环，虚调=节点+0x10 对象
/// vtable **槽 0x10c**；this=[帧对象+4] 渲染宿主——62 callers 站表在 raw L）。
pub const FN_RENDER_DISPATCH: u32 = 0x6f7c_0c20;
/// 求值槽位（vtable+0x10c——**求值本体未达**〔ak 沿留：渲染链对象 ctor
/// 两跳负结果〕：插值语义/四元数布局/多骨组合语义维持沿留）。
pub const EVAL_VTABLE_SLOT: u32 = 0x10c;
/// 矩阵组带装载体 VA（FUN_6f749a00：geoset 环+序列环+矩阵组带三段——
/// 源 `[文档+0x70 计数]/[+0x74 基]` 0x18 步长记录→槽 `[模型对象+0x74]`）。
pub const FN_MATRIX_BAND_LOAD: u32 = 0x6f74_9a00;
/// 渲染档位映射体 VA（FUN_6f7499e0——16B：4→3/5→4/其余→0；事实⑭「游标
/// 对」措辞收窄为档位映射）。
pub const FN_RENDER_TIER_MAP: u32 = 0x6f74_99e0;

/// 渲染档位映射（FUN_6f7499e0 体级：4→3、5→4、其余→0）。
pub const fn render_tier_map(input: u32) -> u32 {
    match input {
        4 => 3,
        5 => 4,
        _ => 0,
    }
}

/// 运行期矩阵组带记录（事实㉓ 装载侧形状：0x18 步长 `{+0 值,+0xc 长,
/// +0x10 u16 指针}`→模型对象+0x74——**u16 域证据闭合**）。
///
/// `value`（+0）业务语义未证（矩阵槽候选——求值本体未达）；`members`
/// （+0x10 u16 指针）=组员节点 id 表（长度域 +0xc 由 Vec 承载）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeMatrixGroup {
    pub value: u32,
    pub members: Vec<u16>,
}

/// 解析域→运行期带形状（装载体消费面：`Geoset::matrix_groups` 域成员表
/// →`{value,members}` 记录族；`value`=组下标承载注记〔+0 值域未证〕；
/// 表失配=结构化 Err 同 [`VertexNodeMapError::GroupTableMismatch`] 口径）。
pub fn runtime_matrix_band(
    model: &crate::model::MdlxModel,
) -> Result<Vec<Vec<RuntimeMatrixGroup>>, crate::model::MdlxError> {
    let mut out = Vec::with_capacity(model.geosets.len());
    for gs in &model.geosets {
        let groups = gs
            .matrix_groups()
            .ok_or(crate::model::MdlxError::SectionLengthOverrun {
                tag: u32::from_le_bytes(*b"GEOS"),
                offset: 0,
                length: 0,
            })?;
        let band = groups
            .iter()
            .enumerate()
            .map(|(gi, members)| RuntimeMatrixGroup {
                value: gi as u32,
                members: members.iter().map(|&m| m as u16).collect(),
            })
            .collect();
        out.push(band);
    }
    Ok(out)
}

/// GNDX→组→组员节点带下标解析+调色板构建侧表（单一源：entity_render/
/// game_frame/menu_preview 三装配方同源；`matrix_indices.get(k)
/// .copied().unwrap_or(0)` 直寻旧承载全数退役——非恒等映射常态下直寻=
/// 错骨）。单走查同时产出带下标视图与 0x30 调色板输入视图。
pub fn resolve_vertex_nodes(
    model: &MdlxModel,
    skeleton: &Skeleton,
) -> Result<VertexNodeMap, VertexNodeMapError> {
    let band_size = skeleton.node_count();
    if band_size == 0 {
        return Ok(VertexNodeMap::default());
    }
    // 带 id→带下标（零跳带=恒等；带外 id 带（语料零样本）经查表不误映射）。
    let mut id_to_index: std::collections::HashMap<u32, usize> =
        std::collections::HashMap::with_capacity(band_size);
    for (i, &id) in skeleton.band_ids().iter().enumerate() {
        id_to_index.entry(id).or_insert(i);
    }
    let mut map = VertexNodeMap::default();
    for (gi, gs) in model.geosets.iter().enumerate() {
        if gs.positions.is_empty() || gs.indices.is_empty() {
            continue;
        }
        let groups = gs
            .matrix_groups()
            .ok_or(VertexNodeMapError::GroupTableMismatch {
                geoset: gi,
                sum: gs.matrix_group_counts.iter().map(|&c| c as usize).sum(),
                mats: gs.matrix_nodes.len(),
            })?;
        // 调色板构建侧（逐组一次）：组 g 首组员→带下标（空组=组门失败面
        // 同 resolve 既有口径；非空组查带 miss=节点门失败面）。
        let mut palette_band: Vec<usize> = Vec::with_capacity(groups.len());
        for members in &groups {
            let first =
                members
                    .first()
                    .copied()
                    .ok_or(VertexNodeMapError::GroupIndexOutOfRange {
                        geoset: gi,
                        group: palette_band.len() as u8,
                        group_count: groups.len(),
                    })?;
            let band =
                id_to_index
                    .get(&first)
                    .copied()
                    .ok_or(VertexNodeMapError::NodeOutOfBand {
                        geoset: gi,
                        node: first,
                        band_size,
                    })?;
            palette_band.push(band);
        }
        for k in 0..gs.positions.len() {
            let g = gs.matrix_indices.get(k).copied().unwrap_or(0);
            let band =
                *palette_band
                    .get(g as usize)
                    .ok_or(VertexNodeMapError::GroupIndexOutOfRange {
                        geoset: gi,
                        group: g,
                        group_count: groups.len(),
                    })?;
            if groups[g as usize].len() > 1 {
                map.multi_group_vertices += 1;
            }
            map.group_of_vertex.push(g);
            map.geoset_of_vertex.push(map.palette_nodes.len());
            map.node_of_vertex.push(band as u16);
        }
        map.palette_nodes.push(palette_band);
    }
    Ok(map)
}

// —————————————————
// 测试（真档姿态锚）
// —————————————————

#[cfg(test)]
mod tests {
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
    /// 非恒等映射（组0 员=255——直寻承载的错骨面修复）+多骨组首员承载
    /// +审计计数+失败三面。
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
        // 非恒等映射+多骨组首员承载双证）。
        gs.matrix_indices = vec![0, 1, 0, 0];
        gs.matrix_group_counts = vec![1, 2];
        gs.matrix_nodes = vec![255, 0, 255];
        m.geosets.push(gs.clone());
        let sk = Skeleton::build(&m);
        assert_eq!(sk.node_count(), 256);
        let map = resolve_vertex_nodes(&m, &sk).expect("组链解析");
        assert_eq!(map.node_of_vertex, &[255, 0, 255, 255]);
        assert_eq!(map.multi_group_vertices, 1, "仅 GNDX=1 顶点入多骨组");
        // 0x30 调色板输入视图（E-0260 ②消费）：GNDX 原值+几何集序+构建侧
        // 首员带下标表（组0=[255]→带255；组1=[0,255]→首员 0→带0）。
        assert_eq!(map.group_of_vertex, &[0, 1, 0, 0], "GNDX 原值直索引");
        assert_eq!(map.geoset_of_vertex, &[0, 0, 0, 0], "单几何集带选通");
        assert_eq!(
            map.palette_nodes,
            vec![vec![255, 0]],
            "首员承载（U-① 注记）"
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
        let mut bad = m.clone();
        bad.geosets[0].matrix_nodes = vec![255, 300, 0]; // 300 越带 256。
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
}
