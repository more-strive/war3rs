use crate::model::MdlxModel;

use super::{Skeleton, Xform, IDENTITY};

/// 顶点蒙皮·带下标形（历史承载；**现役蒙皮面=下方 0x30 调色板路径**，
/// 本体保留=交叉对拍面+零骨架兼容面）。`node`=**节点带下标**〔经 GNDX→
/// 组→组员解析，u16 域〕；单骨组=证据闭合；多骨组此路径无原版对应
/// （引擎组条目=成员等权平均，E-0276 事实④——调色板路径见
/// [`palette_entry_for_group`]；本形对多骨组仅为审计兼容承载）。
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
    /// 组员〔**审计兼容面**——E-0276 证伪首员承载后仅为旧带下标交叉对
    /// 拍域与空判据，非调色板构建源〕）。
    pub node_of_vertex: Vec<u16>,
    /// 多骨组顶点计数（等权平均组合的审计面——E-0276 事实④定谳消费）。
    pub multi_group_vertices: usize,
    /// 逐顶点 GNDX 原值（**0x30 调色板直索引承载**——E-0260 ② 蒙皮核的
    /// 索引域：引擎逐顶点 u8 读带→`[palette]+idx*0x30` 选条目）。
    pub group_of_vertex: Vec<u8>,
    /// 逐顶点消费几何集序（调色板带选通；下标进 [`Self::palette_members`]）
    pub geoset_of_vertex: Vec<usize>,
    /// 逐消费几何集调色板构建侧**组员全员表**：`palette_members[s][g]`=
    /// 几何集 s 组 g 的组员节点带下标序列（MATS 域序）——条目=该组经
    /// [`palette_entry_for_group`] 组合（单员=直拷、多员=逐分量等权平均，
    /// E-0276 事实④定谳）。
    pub palette_members: Vec<Vec<Vec<usize>>>,
}

impl VertexNodeMap {
    pub(in crate::render) fn palette_entry<'a>(
        &self,
        palette: &'a [Vec<PaletteEntry>],
        vertex: usize,
    ) -> Option<&'a PaletteEntry> {
        let band = *self.geoset_of_vertex.get(vertex)?;
        let group = usize::from(*self.group_of_vertex.get(vertex)?);
        palette.get(band)?.get(group)
    }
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

/// 调色板写入体 VA（FUN_6f12e600：节点组数 +0xf0==0→节点矩阵直拷 12 浮点；
/// ≠0→逐组 FUN_6f12e200 写 0x30 连续条目——E-0276 事实④）。
pub const FN_PALETTE_WRITE: u32 = 0x6f12_e600;
/// 多骨组组合体 VA（FUN_6f12e200(count, out)：成员条目=调色板槽表
/// `*in_EDX·0x30+基` 取址——分支见 [`palette_entry_for_group`]）。
pub const FN_MULTI_GROUP_COMBINE: u32 = 0x6f12_e200;
/// 3 员除数常量地址（@0x6f96183c=0x3EAAAAAA=0.3333333f32——本地零桥
/// 字节读钉谳：非 1/3 f32 的 0x3EAAAAAB）。
pub const MULTI3_CONST_ADDR: u32 = 0x6f96_183c;
/// 2 员除数常量地址（@0x6f950d88=0.5f）。
pub const MULTI2_CONST_ADDR: u32 = 0x6f95_0d88;

/// 3 员分支除数（FUN_6f12e200 体常量 0.3333333f32——字节钉
/// 0x3EAAAAAA，与 1/3 f32 差 1 ulp）。
pub const MULTI_GROUP_DIV3: f32 = 0.3333333_f32;
/// 2 员分支除数（体常量 0.5f）。
pub const MULTI_GROUP_DIV2: f32 = 0.5_f32;

/// 组→调色板条目（**E-0276 事实④ U-① 定谳消费：FUN_6f12e200 全分支
/// 逐式转录**）：
/// - 1 员：条目直拷（12 浮点）；
/// - 2 员：`(A+B)×0.5`（常量 @0x6f950d88）；
/// - 3 员：`(A+B+C)×0.3333333f32`（常量 @0x6f96183c=0x3EAAAAAA）；
/// - ≥4 员：首员拷贝+FUN_6f1aaba0 逐员累加+FUN_6f1aac20 除以 N（除数=
///   `(double)N+DAT_6f9517c0[−(N>>31)]`——N>0 恒 `(double)N`；除法取
///   f64 域后回 f32）。
///
/// **逐分量等权算术平均（含平移列），非矩阵积、非首员承载**（引擎体
/// 另有别名重叠守护——out 与源条目 12 浮点区重叠时改偏移读形，数学同
/// 式；本面分离目标条目无重叠面）。成员带下标越界=恒等承载（resolve
/// 拒绝面外防御）；空组=引擎 `else` 支直读首槽的档损面，产品侧由
/// [`resolve_vertex_nodes`] 结构化拒。
pub fn palette_entry_for_group(members: &[usize], world: &[Xform]) -> PaletteEntry {
    combine_group(members, &|n| {
        xform_to_palette_entry(world.get(n).unwrap_or(&IDENTITY))
    })
}

/// E-0276 事实④组合分支共体（1 员直拷／2 员 ×0.5／3 员 ×0.3333333／≥4 员
/// 累加÷N）——成员条目由调用方给（世界变换直乘条目，或骨调色板 `T(−P)·W`
/// 条目 [`bone_palette_entry`]：引擎同为「先逐节点写条目、再逐组平均」）。
pub(super) fn combine_group(
    members: &[usize],
    entry_of: &dyn Fn(usize) -> PaletteEntry,
) -> PaletteEntry {
    match members.len() {
        0 => [0.0; 12],
        1 => entry_of(members[0]),
        2 => {
            let a = entry_of(members[0]);
            let b = entry_of(members[1]);
            let mut out = [0.0f32; 12];
            for i in 0..12 {
                out[i] = (a[i] + b[i]) * MULTI_GROUP_DIV2;
            }
            out
        }
        3 => {
            let a = entry_of(members[0]);
            let b = entry_of(members[1]);
            let c = entry_of(members[2]);
            let mut out = [0.0f32; 12];
            for i in 0..12 {
                out[i] = (a[i] + b[i] + c[i]) * MULTI_GROUP_DIV3;
            }
            out
        }
        n => {
            // ≥4 员：首员拷贝+逐员累加+除以 N（除数=(double)N——f64 除后回
            // f32 承载；FUN_6f1aaba0/6f1aac20 体内细节未逐=形态转录）。
            let mut out = entry_of(members[0]);
            for &m in &members[1..] {
                let e = entry_of(m);
                for i in 0..12 {
                    out[i] += e[i];
                }
            }
            for v in out.iter_mut() {
                *v = ((*v as f64) / (n as f64)) as f32;
            }
            out
        }
    }
}

/// 逐消费几何集调色板带构建（单一源：`FUN_6f12e600` 语义——逐组
/// [`palette_entry_for_group`]；entity_render::snapshot/model3d::
/// render_animated 两装配方同源）。
pub fn build_palette_band(members: &[Vec<usize>], world: &[Xform]) -> Vec<PaletteEntry> {
    members
        .iter()
        .map(|group| palette_entry_for_group(group, world))
        .collect()
}

/// **PIVT 枢轴补偿条目——2026-11-20 回滚的试验式，非引擎式**（原注：用户定谳「部分格子
/// 没有缩放」的修复面；`T(p)·W·T(−p)` 矩阵代数上仅改平移项 `t' = t + p − R·p`）。
/// **2026-11-27 定谳（E-0302 第 57 轮事实⑬、勘正候选）**：引擎式＝局部位移含枢轴差
/// `t + P本 − P父`（[`sampler::Skeleton::evaluate_in_sequence`]）＋骨调色板 `T(−P)·W`
/// （[`bone_palette_entry`]，平移 `t − R·p`，比本式少一项 `+p`；对无枢轴的 W 单层式
/// 链式不等价）。本函数族只余审计套件（`model_hole_audit`／`model_coverage_audit`）作
/// 对照量，**不在任何渲染路径上**。
fn pivot_compensate(mut e: PaletteEntry, p: [f32; 3]) -> PaletteEntry {
    // R·p（基向量列 0..2 内存序：e[0..3]/e[3..6]/e[6..9]）。
    let rp = [
        e[0] * p[0] + e[3] * p[1] + e[6] * p[2],
        e[1] * p[0] + e[4] * p[1] + e[7] * p[2],
        e[2] * p[0] + e[5] * p[1] + e[8] * p[2],
    ];
    e[9] += p[0] - rp[0];
    e[10] += p[1] - rp[1];
    e[11] += p[2] - rp[2];
    e
}

/// 回滚试验式的组条目（成员先各自套 [`pivot_compensate`] 再进等权平均）——**非引擎式**，
/// 仅审计套件作对照量；引擎式＝[`build_bone_palette_band`]。
pub fn palette_entry_for_group_pivoted(
    members: &[usize],
    world: &[Xform],
    pivots: &[[f32; 3]],
) -> PaletteEntry {
    let entry_of = |n: usize| {
        let base = xform_to_palette_entry(world.get(n).unwrap_or(&IDENTITY));
        let p = pivots.get(n).copied().unwrap_or([0.0, 0.0, 0.0]);
        pivot_compensate(base, p)
    };
    match members.len() {
        0 => [0.0; 12],
        1 => entry_of(members[0]),
        2 => {
            let a = entry_of(members[0]);
            let b = entry_of(members[1]);
            let mut out = [0.0f32; 12];
            for i in 0..12 {
                out[i] = (a[i] + b[i]) * MULTI_GROUP_DIV2;
            }
            out
        }
        3 => {
            let a = entry_of(members[0]);
            let b = entry_of(members[1]);
            let c = entry_of(members[2]);
            let mut out = [0.0f32; 12];
            for i in 0..12 {
                out[i] = (a[i] + b[i] + c[i]) * MULTI_GROUP_DIV3;
            }
            out
        }
        n => {
            let mut out = entry_of(members[0]);
            for &m in &members[1..] {
                let e = entry_of(m);
                for i in 0..12 {
                    out[i] += e[i];
                }
            }
            for v in out.iter_mut() {
                *v = ((*v as f64) / (n as f64)) as f32;
            }
            out
        }
    }
}

/// 回滚试验式的调色板带——**非引擎式、不在渲染路径上**（仅审计套件对照量；
/// 2026-11-21 已撤出 model3d／entity_render，引擎式落码见 [`build_bone_palette_band`]；
/// pivots=逐带枢轴〔`Skeleton::pivots`〕）。
pub fn build_palette_band_pivoted(
    members: &[Vec<usize>],
    world: &[Xform],
    pivots: &[[f32; 3]],
) -> Vec<PaletteEntry> {
    members
        .iter()
        .map(|group| palette_entry_for_group_pivoted(group, world, pivots))
        .collect()
}

/// GNDX→组→组员节点带下标解析+调色板构建侧表（单一源：entity_render/
/// game_frame/menu_preview 三装配方同源；`matrix_indices.get(k)
/// .copied().unwrap_or(0)` 直寻旧承载全数退役——非恒等映射常态下直寻=
/// 错骨）。单走查同时产出带下标审计视图与 0x30 调色板输入视图
/// （组员全员表——E-0276 事实④组合消费面）。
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
        // 调色板构建侧（逐组一次）：组 g 组员全员→带下标（空组=组门失败面
        // ；任一组员查带 miss=节点门失败面——全员校验，非首员）。
        let mut palette_band: Vec<Vec<usize>> = Vec::with_capacity(groups.len());
        for members in &groups {
            let mut band_group: Vec<usize> = Vec::with_capacity(members.len());
            for &node in members.iter() {
                let band =
                    id_to_index
                        .get(&node)
                        .copied()
                        .ok_or(VertexNodeMapError::NodeOutOfBand {
                            geoset: gi,
                            node,
                            band_size,
                        })?;
                band_group.push(band);
            }
            if band_group.is_empty() {
                return Err(VertexNodeMapError::GroupIndexOutOfRange {
                    geoset: gi,
                    group: palette_band.len() as u8,
                    group_count: groups.len(),
                });
            }
            palette_band.push(band_group);
        }
        for k in 0..gs.positions.len() {
            let g = gs.matrix_indices.get(k).copied().unwrap_or(0);
            let group =
                palette_band
                    .get(g as usize)
                    .ok_or(VertexNodeMapError::GroupIndexOutOfRange {
                        geoset: gi,
                        group: g,
                        group_count: groups.len(),
                    })?;
            if group.len() > 1 {
                map.multi_group_vertices += 1;
            }
            map.group_of_vertex.push(g);
            map.geoset_of_vertex.push(map.palette_members.len());
            // 审计兼容视图：单骨组=组员；多骨组=首组员（非构建源，见字段注）。
            map.node_of_vertex.push(group[0] as u16);
        }
        map.palette_members.push(palette_band);
    }
    Ok(map)
}
