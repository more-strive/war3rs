//! 模型骨架动画求值器（E-0235 刀10·⑤班消费面：主菜单背景动画面）。
//!
//! **工程承载声明（未证处不实现——沿留登记）**：
//! - 插值形（**E-0276 事实①定谳·基表字节**）：分派体 FUN_6f77a720——
//!   lineType 0/默认=帧A值保持（out=*(帧A+4)）、1=线性、**2=Hermite**
//!   （基表 @0x6fb6a8b0）、**3=Bezier(Bernstein)**（基表 @0x6fb6a8f0）；
//!   **勘正社区口径对调**（通行 MDX 说明相反，基表字节直证——与社区
//!   文档不一致处以证据档为准）；>3=引擎不写 out（语料零样本，本面帧A
//!   承载注记）。四基壳公式（FUN_6f789ab0 wrapper asm 钉）：
//!   `out = a.value·φ0 + a.outTan·φ1 + b.inTan·φ2 + b.value·φ3`——
//!   切线直接作控制点/切矢，无跨度归一化。
//! - 旋转：KGRT dim4=四元数，**分量序＝(x,y,z,w)、实部在末**（E-0302 事实⑨＋第 57
//!   轮勘正 5：施加原语 FUN_6f1aac70 的 `this←S·this`、this＝12 浮点行主序 3×4；
//!   文件＝引擎＝(x,y,z,w)，恒等=(0,0,0,1)——原「wxyz 承载」首程假设证伪，2026-11-27
//!   菜单第 58 轮刀①改读）。
//!   **插值定谳消费（E-0235 ao 事实㉖·w30 消费刀）**：lineType 1=slerp
//!   真身 FUN_6f883ca0（dot<0.9 球面+符号翻转+2⁻²¹ 守卫/dot≥0.9 nlerp
//!   归一）、2=球面 Hermite FUN_6f883fa0（squad 形双 slerp+2t(1−t) 中参，
//!   不走基表张量）、3/>3=空桩保持缺省、0=帧 A 拷贝（d180/ae30 双路）。
//!   T·R·S 施加序与 PIVT 消费＝E-0302 第 57 轮事实⑫⑬（菜单路径的局部步
//!   [`sampler::trs_local`]／骨调色板 [`sampler::bone_palette_entry`]；本文件
//!   旧入口 `evaluate` 不含枢轴差）。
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
//!   `节点+0x10 对象 vtable 槽 0x10c`（this=[帧对象+4]——求值本体未达）。
//!   **多骨组组合=E-0276 事实④定谳**（FUN_6f12e200 全分支+E-0265 U-①
//!   收口）：**逐分量等权算术平均（含平移分量与别名重叠守护）**——
//!   1 员=直拷/2 员=(A+B)×0.5/3 员=(A+B+C)×0.3333333f32（常量
//!   0x3EAAAAAA 字节级钉）/≥4 员=首员拷贝+逐员累加+除以 N（除数=
//!   (double)N）——非矩阵积、**非首员承载（E-0260 消费注记「首组员
//!   刚性承载维持」就地证伪改判）**；构建侧=调色板写入 FUN_6f12e600
//!   （节点组数 +0xf0==0→节点矩阵直拷，≠0→逐组 FUN_6f12e200 写 0x30
//!   连续条目）。
//! - **蒙皮施加形=E-0260 ② 定谳消费（0x30 调色板路径）**：FUN_6f0f1370
//!   蒙皮核逐式转录——逐顶点 u8 索引（GNDX）→调色板条目 `[palette]+
//!   idx*0x30`（12 浮点=4x3 列主序：三基列+平移列）→`out=行·(x,y,z)+平移`
//!   ；法线=同矩阵免平移。**顶点级零多骨加权（u8 直索引，无权重域无混合
//!   算术=定谳如实转录）**；多骨组组合语义=调色板构建侧（上方定谳）。
//! - 序列时间域（E-0276 事实②采样核结构＋**E-0302 时间生产方定谳**，第 55 轮
//!   消费）：每序列时间＝「区间起点＋帧内时间」绝对轴值；装载不选恒 SEQS[0]；
//!   循环序列帧内真模回绕、非循环钳尾停活、首帧 dt=0——推进与回绕见
//!   [`crate::render::anima_seqclock`]（菜单背景模型路径的消费面：骨架轨／
//!   相机轨以该时刻直接喂本模块采样器）。本模块 [`Skeleton::period_ms`]（首个
//!   循环序列区间长）＝对局实体路径的取模周期承载（`render/entity_render.rs`），
//!   不在 E-0302 契约面、维持不改。
//! - **采样核（E-0302 第 57 轮落码契约 1–5、8，2026-11-27 菜单第 58 轮刀②消费；第 59 轮修订契约 7／9／10 与
//!   第 62 轮增补 9——看板四臂／旗标位 0x40 修正／参考向量，2026-11-28 菜单 M2 刀③消费）**：菜单路径走
//!   [`Skeleton::evaluate_facing`]（带看板臂；不带看板的形＝[`Skeleton::evaluate_in_sequence`]；子模块 [`sampler`]／
//!   [`billboard`]：逐序列帧范围＝游标单调闭区间、域内无键＝不施加、末键后回绕首键插值、全局轨取累加钟
//!   time_g；节点旗标位组的看板四臂与旗标位 0x40 修正按逐帧参考向量 [`Facing`] 施加）。
//!   **本文件的 [`sample_track`] 与旧入口 [`Skeleton::evaluate`] 保持整轨前向定位＋首／尾键保持**——相机键轨
//!   （运行期采样路＝`e0302.md` 第 59 轮事实㉒；带渲染路逐相机体 `FUN_6f77cdd0` 体级未对拍＝第 62 轮未决 13，
//!   Stand 内现行承载与引擎逐时刻等价——`FUN_6f77d460` 是 TXAN 旋转轨采样体、非相机轨）、模型灯光轨与对局
//!   实体路径的工程承载，不在 E-0302 落码契约适用面。

use crate::model::{GenObject, KeyTrackF32, MdlxModel};

mod billboard;
mod interpolation;
mod palette;
mod sampler;
mod texanim;

pub use billboard::{
    billboard_arm, lock_z_fix, reference_vector, root_axes, row34_to_xform, xform_to_row34, Facing,
    Row34, NO_CAMERA_C,
};
pub(crate) use interpolation::eval_pair;
use interpolation::{quat_eval, quat_slerp, quat_squad, quat_to_mat3};
pub use interpolation::{
    sample_track, wrap_span, BASIS_TABLE_BEZIER, BASIS_TABLE_HERMITE, BEZIER_BASIS,
    FN_BASIS_HORNER, FN_INTERP_DISPATCH, FN_LINEAR_EVAL, FN_SPAN_WRAP, HERMITE_BASIS,
};
use palette::combine_group;
pub use palette::{
    build_palette_band, build_palette_band_pivoted, palette_entry_for_group,
    palette_entry_for_group_pivoted, palette_transform_normal, palette_transform_vertex,
    resolve_vertex_nodes, skin_vertex, xform_to_palette_entry, PaletteEntry, VertexNodeMap,
    VertexNodeMapError, FN_MULTI_GROUP_COMBINE, FN_PALETTE_WRITE, MULTI2_CONST_ADDR,
    MULTI3_CONST_ADDR, MULTI_GROUP_DIV2, MULTI_GROUP_DIV3,
};
pub use sampler::{
    bone_palette_entry, build_bone_palette_band, eval_quat, eval_scalar, eval_vec3, frame_ranges,
    frame_ranges_u32, locate, locate_u32, node_step, sample_scalar, trs_local, SampleSite, SeqTime,
    TrackRange,
};
pub use texanim::{apply_texanim, texanim_matrix, texanim_ranges, TexAnimMat, TEXANIM_IDENTITY};

/// 4×4 变换（列主序；与 model3d::Mat4 同族）。
pub type Xform = [f32; 16];

pub const IDENTITY: Xform = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

/// 列主序 4×4 积 `a·b`（列向量约定：先施 `b` 再施 `a`；骨架求值传 `parent`、`local`）。
pub fn mul(a: &Xform, b: &Xform) -> Xform {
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

/// 节点局部变换（位移/旋转/缩放键轨采样→复合）。
/// 轨时间域解析（GLBS 全局序列回绕——2026-11-21 消费刀：BG 语料 ~350
/// 节点轨仅 8 条非全局，其余全挂 GLBS〔933ms..999033ms 各自周期〕；裸 t
/// 采样过轨尾即钳末键=场景冻结。语义=解析侧「GLBS 下标」注记的消费面：
/// `t_track = t % GLBS[global_seq_id]`；非全局（0xffffffff）=原样 t〔按播放序列
/// 区间：对局侧调用方已 rem_euclid(period)；菜单侧=E-0302「区间起点＋帧内时间」
/// 经 `Model3dRenderer::render_animated_in_sequence`〕）。
fn track_time(gseqs: &[u32], track: &crate::model::KeyTrackF32, t: f32) -> f32 {
    if track.global_seq_id == 0xffff_ffff {
        t
    } else {
        let dur = gseqs
            .get(track.global_seq_id as usize)
            .copied()
            .unwrap_or(0)
            .max(1) as f32;
        t.rem_euclid(dur)
    }
}

fn node_local(node: &GenObject, t: f32, gseqs: &[u32]) -> Xform {
    let tr = node
        .translation
        .as_ref()
        .and_then(|k| (k.dim() == 3).then(|| sample_track(k, track_time(gseqs, k, t))))
        .unwrap_or_else(|| vec![0.0, 0.0, 0.0]);
    let sc = node
        .scale
        .as_ref()
        .and_then(|k| (k.dim() == 3).then(|| sample_track(k, track_time(gseqs, k, t))))
        .unwrap_or_else(|| vec![1.0, 1.0, 1.0]);
    let mut m = IDENTITY;
    let r3 = node
        .rotation
        .as_ref()
        .and_then(|k| {
            let trt = track_time(gseqs, k, t);
            (k.dim() == 4).then(|| {
                if k.frames.len() == 1 {
                    k.frames[0].values.clone()
                } else {
                    // 逐段 slerp（采样窗口与线性同门）。
                    let frames = &k.frames;
                    if trt <= frames[0].time as f32 {
                        frames[0].values.clone()
                    } else if trt >= frames[frames.len() - 1].time as f32 {
                        frames[frames.len() - 1].values.clone()
                    } else {
                        let mut out = frames[0].values.clone();
                        for w in frames.windows(2) {
                            let (a, b) = (&w[0], &w[1]);
                            if trt >= a.time as f32 && trt <= b.time as f32 {
                                let span = (b.time - a.time) as f32;
                                let f = if span > 0.0 {
                                    (trt - a.time as f32) / span
                                } else {
                                    0.0
                                };
                                // E-0235 ao 事实㉖：lineType 分派（1=slerp/
                                // 2=squad/0=A 拷贝/3·>3 空桩缺省）。
                                out = quat_eval(k.line_type, a, b, f).to_vec();
                                break;
                            }
                        }
                        out
                    }
                }
            })
        })
        .unwrap_or_else(|| vec![0.0, 0.0, 0.0, 1.0]);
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
    /// 逐带 PIVT 枢轴（band_ids[i]↔objectId 恒等带锚下 `model.pivots[id]`；
    /// 带外/缺席=[0,0,0] 承载——枢轴补偿零效应）。
    pivots: Vec<[f32; 3]>,
    /// GLBS 全局序列时长表（毫秒——轨 `global_seq_id` 解引用源；菜单路径经
    /// [`crate::render::anima_seqclock::SeqClock`] 的累加钟取 time_g，旧入口
    /// [`Skeleton::evaluate`] 按 `t mod dur`）。
    global_sequences: Vec<u32>,
    /// SEQS 逐条区间 `(start,end)`（E-0302 契约 1 帧范围构造的序列表）。
    sequences: Vec<(u32, u32)>,
    /// 逐节点 `{KGTR,KGRT,KGSC}` 的逐序列帧范围（装载期构造，FUN_6f78a090
    /// 同位；全局轨＝空表）。
    ranges: Vec<[Vec<TrackRange>; 3]>,
    /// 首个循环序列的区间长（毫秒；无循环序列=0）——对局实体路径的取模周期
    /// 承载（`render/entity_render.rs`），不在 E-0302 契约面；菜单背景模型经
    /// [`crate::render::anima_seqclock`] 取时刻，不读本字段。
    pub period_ms: u32,
}

impl Skeleton {
    /// 以模型建（节点域=跨节全局 id 带：十节 gen 核按 objectId 升序，
    /// E-0235 事实㉑ id 表序；`period_ms`=首个循环序列的区间长）。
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
        // PIVT 枢轴带（PIVT 记录按 objectId 稠密序——MainMenu3d 417 枢轴
        // ↔ 417 对象锚；带 id→pivots[id]，带外/缺席=[0,0,0]）。
        let pivots: Vec<[f32; 3]> = band_ids
            .iter()
            .map(|&id| {
                model
                    .pivots
                    .get(id as usize)
                    .copied()
                    .unwrap_or([0.0, 0.0, 0.0])
            })
            .collect();
        let sequences: Vec<(u32, u32)> = model.sequences.iter().map(|s| s.interval).collect();
        // 逐节点轨的逐序列帧范围（E-0302 契约 1）：非全局轨装载期建；全局轨不建。
        let ranges: Vec<[Vec<TrackRange>; 3]> = band
            .iter()
            .map(|n| {
                let r = |k: &Option<KeyTrackF32>| {
                    k.as_ref()
                        .filter(|k| k.global_seq_id == 0xffff_ffff)
                        .map_or_else(Vec::new, |k| frame_ranges(&k.frames, &sequences))
                };
                [r(&n.translation), r(&n.rotation), r(&n.scale)]
            })
            .collect();
        Self {
            nodes: band,
            band_ids,
            pivots,
            global_sequences: model.global_sequences.clone(),
            sequences,
            ranges,
            parents,
            index,
            period_ms,
        }
    }

    /// 时刻 T（毫秒）→全骨世界变换——**旧整轨入口**（对局实体路径
    /// `render/entity_render.rs`／旧组合层 `frame3d.rs`：调用方已取模的序列内
    /// 时间）。采样语义＝整轨前向定位＋首／尾键保持、全局轨 `t mod dur`
    /// （工程承载，不在 E-0302 契约适用面）；**菜单路径走
    /// [`Skeleton::evaluate_in_sequence`]**。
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
            let local = node_local(&self.nodes[i], t, &self.global_sequences);
            world[i] = Some(local);
            return local;
        }
        visiting[i] = true;
        let local = node_local(&self.nodes[i], t, &self.global_sequences);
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

    /// 逐带 PIVT 枢轴（消费面＝菜单路径骨调色板 [`build_bone_palette_band`]——引擎式
    /// `T(−P)·W` 的成员枢轴源；[`build_palette_band_pivoted`]＝回滚试验式的审计面）。
    pub fn pivots(&self) -> &[[f32; 3]] {
        &self.pivots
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

// —————————————————
// 测试（真档姿态锚）
// —————————————————

#[cfg(test)]
mod tests;
