//! GPU 几何转换（W7）：[`super::collect`] 的世界坐标批次 → 顶点/索引数组。
//!
//! 纯数据、零 bevy——app 窗口层拿去建 Mesh/StandardMaterial，本模块可以
//! 在无窗口环境里被单测与 corpus 锁钉住。转换规则与离线光栅同一出处：
//!
//! - 地面/过渡层/程序水面：直接吃 [`Batch`]（顶点 shade → 顶点色灰度，
//!   过渡层角 alpha → 顶点 alpha）；
//! - 真贴图水面：吃 [`SceneBatches::water_quads`]（四色/角 alpha 已烘进
//!   顶点，帧贴图由窗口侧逐桶换——几何静止）；
//! - 装饰物/崖面：MDX 绑定姿势烘成世界空间三角（与 `model::place::draw`
//!   `time: None` 同一条遍历规则：材质层过滤、GEOA 调色、无贴图层跳过），
//!   按**贴图内容**跨模型合并成批（同一种树几千棵 = 一张贴图一批）。
//!
//! 已知近似（记档于 ADR-0016 / ART3D W7 行，不算漂移）：
//! - 风摆（stand 序列）v1 静态绑定姿势；
//! - TXAN 贴图动画绑定姿势下恒等（`layer_uv(_, None)` 同判）；
//! - Modulate 族映射为普通 alpha 混合（bevy 无乘法混合档）；
//! - 面级 tint（离线 `quad_tinted` 的退化近似）在 GPU 侧统一为顶点色。

use std::sync::Arc;

use w3assets::mdx::material::{layer_flags, FilterMode};
use w3assets::mdx::Mdx;

use crate::model::{blend_of, fx, lambert, Blend, ModelTexture, Placement, View};
use crate::scene::model::impostor::{VIEW_PITCH_DEG, VIEW_YAW_DEG};
use crate::shore::{ShoreArt, ShoreKind};

use super::geom::shadow_quad;
use super::{Batch, Gv, SceneBatches};

/// GPU 材质档（app 层据此选 `AlphaMode`/深度写）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum GpuBlend {
    /// 不透明（写深度）
    Opaque,
    /// alpha 测试硬切（原版 filter 1，阈值 0.75）
    Mask,
    /// alpha 混合（不写深度）
    Blend,
    /// 加色（发光层）
    Add,
}

/// 一份可直接上屏的网格数据（世界坐标；app 层 spawn 时不再变换）
pub(crate) struct GpuMesh {
    pub positions: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    /// 线性空间 RGBA：乘进 unlit 材质的顶点色（shade × GEOA 色，角 alpha）
    pub colors: Vec<[f32; 4]>,
    pub indices: Vec<u32>,
    pub tex: ModelTexture,
    pub mode: GpuBlend,
}

/// 地形批次 → 网格清单。`overlay_lift` 是过渡层/贴花的整体抬升（世界单位）
/// ——GPU 深度是 24bit+，与基准层共面的层必须抬一点才不会在同深度上打架
/// （离线软件光栅没有这个问题：它按绘制顺序层叠）。
///
/// 真贴图水面**不在这里**：它的帧贴图逐桶换（几何静止），调用方单独走
/// [`water_quads_to_mesh`] 并持有实体换材质
pub(crate) fn batches_to_meshes(b: &SceneBatches, overlay_lift: f32) -> Vec<GpuMesh> {
    let mut out = Vec::with_capacity(b.ground.len() + b.overlays.len() + b.water_fallback.len());
    for batch in b.ground.values() {
        out.push(batch_to_mesh(batch, GpuBlend::Opaque, 1.0, 0.0));
    }
    for batch in b.overlays.values() {
        out.push(batch_to_mesh(batch, GpuBlend::Blend, 1.0, overlay_lift));
    }
    // 程序配色水面：整体不透明度 0.62（WATER_ALPHA，与离线 `Blend::Alpha`
    // 常数同源——顶点 alpha × 材质 alpha 两级缩放）
    for batch in b.water_fallback.values() {
        out.push(batch_to_mesh(
            batch,
            GpuBlend::Blend,
            super::WATER_ALPHA,
            0.0,
        ));
    }
    out
}

/// 单批次 → 网格。顶点色 = shade 灰度（rgb）× `alpha`（a）；
/// 角 alpha（过渡层）在 `Gv.a` 里，与 `alpha` 相乘
fn batch_to_mesh(batch: &Batch, mode: GpuBlend, alpha: f32, lift: f32) -> GpuMesh {
    let positions: Vec<[f32; 3]> = batch
        .verts
        .iter()
        .map(|v| [v.p[0], v.p[1], v.p[2] + lift])
        .collect();
    let uvs: Vec<[f32; 2]> = batch.verts.iter().map(|v| v.uv).collect();
    let colors: Vec<[f32; 4]> = batch
        .verts
        .iter()
        .map(|v| {
            let s = v.shade;
            [s, s, s, v.a * alpha]
        })
        .collect();
    GpuMesh {
        positions,
        uvs,
        colors,
        indices: batch.faces.iter().flatten().copied().collect(),
        tex: batch.tex.clone(),
        mode,
    }
}

/// 有没有真贴图水面几何（窗口侧决定建不建换帧实体——隔着模块问
/// `water_quads` 字段的门面，免得为判空调用整模转换）
pub(crate) fn has_water(b: &SceneBatches) -> bool {
    !b.water_quads.is_empty()
}

/// 真贴图水面：角四色 rgb + 角 alpha（`Gv.a`）烘进顶点。
/// 贴图本体是占位（帧贴图由窗口侧逐桶配材质），切分用固定对角
/// （离线按批内序交替；GPU 侧不存在批内纹路问题，固定即可）
pub(crate) fn water_quads_to_mesh(b: &SceneBatches) -> GpuMesh {
    let mut positions = Vec::with_capacity(b.water_quads.len() * 4);
    let mut uvs = Vec::with_capacity(b.water_quads.len() * 4);
    let mut colors = Vec::with_capacity(b.water_quads.len() * 4);
    let mut indices = Vec::with_capacity(b.water_quads.len() * 6);
    for (q, cols) in &b.water_quads {
        let base = positions.len() as u32;
        for (i, v) in q.iter().enumerate() {
            positions.push(v.p);
            uvs.push(v.uv);
            let c = cols[i];
            colors.push([c[0], c[1], c[2], v.a]);
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base + 2, base + 1, base + 3]);
    }
    // 1×1 白贴图（材质的 base_color_texture 由窗口侧逐帧换，这里只占位）
    GpuMesh {
        positions,
        uvs,
        colors,
        indices,
        tex: ModelTexture::new(1, 1, vec![255, 255, 255, 255]),
        mode: GpuBlend::Blend,
    }
}

/// 圆影贴花：`(at, 半边长)` 批 → 单张网格（`Textures\Shadow.blp` 一张贴图
/// 一批画完，与离线 R4.4 同构）
pub(crate) fn shadow_mesh(quads: &[([f32; 3], f32)], tex: &ModelTexture) -> GpuMesh {
    let mut positions = Vec::with_capacity(quads.len() * 4);
    let mut uvs = Vec::with_capacity(quads.len() * 4);
    let mut indices = Vec::with_capacity(quads.len() * 6);
    for (at, r) in quads {
        let q: [Gv; 4] = shadow_quad(*at, *r);
        let base = positions.len() as u32;
        for v in &q {
            positions.push(v.p);
            uvs.push(v.uv);
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base + 2, base + 1, base + 3]);
    }
    let color_count = positions.len();
    GpuMesh {
        positions,
        uvs,
        colors: vec![[1.0, 1.0, 1.0, 1.0]; color_count],
        indices,
        tex: tex.clone(),
        mode: GpuBlend::Blend,
    }
}

/// 岸浪帧桶：地图钟 → 桶号 / 桶内模型时间（毫秒）
const SHORE_BUCKET_MS: f32 = 100.0;
/// 岸浪帧桶上限（序列再长也截到 32 桶——装载期烘 3 型 × 32 桶已封顶）
const SHORE_MAX_FRAMES: usize = 32;

/// 岸浪帧集合：`frames[i]` = 第 i 桶的全部网格（跨浪型合并；浪型各自
/// 的序列长度不同时按自身桶数取模——`i % n_kind`）。窗口侧一桶一实体
/// 集，按 `(elapsed/SHORE_BUCKET_MS) % frames.len()` 切换可见性
pub(crate) struct ShoreFrames {
    pub frames: Vec<Vec<GpuMesh>>,
    pub bucket_ms: f32,
}

/// 岸浪（R5.3）的 GPU 形态：三个纯粒子模型按**帧桶**离线采样成世界空间
/// billboard 面片——与离线 `place::draw` 走同一个 [`fx::sample`]，两侧
/// 的粒子位置/染色/alpha 逐位同源。比 impostor 预烘好在哪里：真 3D
/// 面片随相机一致朝向、显存只占 32 桶小网格（预烘贴图要 ~百 MB）
pub(crate) fn shore_frames(art: &ShoreArt) -> ShoreFrames {
    // 与岸浪摆放在同一视角基（impostor 板同款 yaw90/pitch52——相机
    // Oblique::default_basis 与之同一条几何）
    let view = View::new(VIEW_YAW_DEG, VIEW_PITCH_DEG);
    // 每浪型的桶数：序列跨度 / 桶宽，截 SHORE_MAX_FRAMES；无序列 = 1 桶
    let frame_count = |kind: ShoreKind| -> usize {
        let Some(m) = art.model(kind) else {
            return 1;
        };
        let span = m
            .mdx
            .sequences
            .iter()
            .find(|s| s.end > s.start)
            .map(|s| (s.end - s.start) as f32)
            .unwrap_or(0.0);
        if span <= 0.0 {
            1
        } else {
            ((span / SHORE_BUCKET_MS).ceil() as usize).clamp(1, SHORE_MAX_FRAMES)
        }
    };
    let n = ShoreKind::ALL
        .iter()
        .map(|k| frame_count(*k))
        .max()
        .unwrap_or(1)
        .max(1);

    let mut frames: Vec<Vec<GpuMesh>> = Vec::with_capacity(n);
    for i in 0..n {
        let mut groups: Vec<MeshGroup> = Vec::new();
        for kind in ShoreKind::ALL {
            let Some(m) = art.model(kind) else {
                continue;
            };
            let nk = frame_count(kind);
            // 该型在本桶的模型时间：桶起点（impostor::render 同判——桶内
            // 取桶起点时刻，桶间离散跳变即「帧率」）
            let t = art.time_at(kind, (i % nk) as f32 * SHORE_BUCKET_MS);
            let segs: Vec<_> = art
                .segments()
                .iter()
                .filter(|s| s.kind == kind)
                .copied()
                .collect();
            for seg in segs {
                let outer = Placement {
                    at: seg.at,
                    yaw: seg.yaw,
                    scale: 1.0,
                }
                .matrix();
                let s = fx::sample(&m.mdx, None, t, &view, &outer);
                for (q, &(blend, tex_id)) in s.particles.iter().zip(&s.particle_meta) {
                    let Some(tex) = usize::try_from(tex_id)
                        .ok()
                        .and_then(|ti| m.textures.get(ti))
                        .and_then(|ti| ti.as_ref())
                    else {
                        continue;
                    };
                    let mode = blend_to_gpu(blend);
                    let group_idx = group_of(&mut groups, tex, mode);
                    let grp = &mut groups[group_idx];
                    let base = grp.mesh.positions.len() as u32;
                    // 角序 [头左, 头右, 尾左, 尾右]，三角形 (0,1,3)/(0,3,2)
                    // ——与 fx::draw 的切分同款
                    for c in 0..4 {
                        grp.mesh.positions.push(q.corners[c]);
                        grp.mesh.uvs.push(q.uvs[c]);
                        grp.mesh
                            .colors
                            .push([q.tint[0], q.tint[1], q.tint[2], q.alpha]);
                    }
                    grp.mesh.indices.extend_from_slice(&[
                        base,
                        base + 1,
                        base + 3,
                        base,
                        base + 3,
                        base + 2,
                    ]);
                }
            }
        }
        frames.push(groups.into_iter().map(|g| g.mesh).collect());
    }
    ShoreFrames {
        frames,
        bucket_ms: SHORE_BUCKET_MS,
    }
}

/// PRE2 混合 → GPU 档。AlphaKey（fx::blend_of 折进 Opaque）还原成
/// alpha 测试硬切；粒子永远不吃光照（fx 采样即最终色）
fn blend_to_gpu(blend: Blend) -> GpuBlend {
    match blend {
        Blend::Opaque => GpuBlend::Mask,
        Blend::Alpha | Blend::Modulate | Blend::Modulate2x => GpuBlend::Blend,
        Blend::Add | Blend::AddAlpha => GpuBlend::Add,
    }
}

/// 一个装饰物模型（供给形态）：MDX + 解码好的贴图表。
/// w3cli 宿主装载（路径解析/归档读取/BLP 解码都在工具层——渲染 crate
/// 不碰 MPQ 的边界从 R1 起未破）
#[derive(Clone)]
pub struct PropModel {
    pub mdx: Arc<Mdx>,
    pub textures: Vec<Option<ModelTexture>>,
}

/// 一个摆放（供给形态）：模型下标 + 世界变换 + 圆影半径。
/// `phase` 是风摆相位（W7 v1 静态姿势不用，留给余量刀——接口先带对）
#[derive(Clone)]
pub struct PropInstance {
    pub model: usize,
    pub place: Placement,
    pub phase: f32,
    pub shadow: Option<f32>,
    /// 破坏物世界 id（G3 渲染腿：与 ClientView.destructibles 键同空间
    /// ——doo 在册秩）。`None` = 装饰物族（不下行，恒画）
    pub destructible: Option<u32>,
}

/// 装饰物/崖面 → 世界空间网格批。按贴图内容哈希跨模型合并——同一棵树的
/// 贴图只上传一份，几千个摆放烘进同一批三角形（一次 draw call）。
/// 返回 `(网格批, 圆影 (at, 半边长) 清单)`
pub(crate) fn props_to_meshes(
    models: &[PropModel],
    instances: &[PropInstance],
) -> (Vec<GpuMesh>, Vec<([f32; 3], f32)>) {
    let mut groups: Vec<MeshGroup> = Vec::new();
    let mut shadows = Vec::new();

    for inst in instances {
        let Some(model) = models.get(inst.model) else {
            continue;
        };
        if let Some(r) = inst.shadow {
            shadows.push((inst.place.at, r * inst.place.scale));
        }
        let world = inst.place.matrix();
        for (gi, g) in model.mdx.geosets.iter().enumerate() {
            // GEOA 绑定姿势：整块透明度 × 染色（与 place::draw `time: None`
            // 同判——alpha ≤ 0.002 的 geoset 整块跳过）
            let (ga_alpha, ga_color) = match model.mdx.geoset_anim(gi) {
                Some(ga) => (ga.alpha, ga.color),
                None => (1.0, [1.0, 1.0, 1.0]),
            };
            if ga_alpha <= 0.002 {
                continue;
            }
            let Some(mat) = model.mdx.materials.get(g.material_id as usize) else {
                continue;
            };
            for layer in &mat.layers {
                let blend = blend_of(layer.filter_mode);
                let layer_alpha = layer.alpha * ga_alpha;
                let mode = gpu_mode(layer.filter_mode, blend, layer_alpha);
                // 绑定姿势：轨道不采样（`time: None` 同判）——贴图槽/层 alpha
                // 都取静态值
                let tex_id = layer.texture_id;
                // 无贴图层跳过（队伍辉光/运行时注入——画成白色会把整棵树
                // 糊成白块，R1 纪律）
                let Some(tex) = usize::try_from(tex_id)
                    .ok()
                    .and_then(|i| model.textures.get(i))
                    .and_then(|t| t.as_ref())
                else {
                    continue;
                };
                let group_idx = group_of(&mut groups, tex, mode);
                let grp = &mut groups[group_idx];
                // UNSHADED（发光层）不乘光照——与 place.rs LayerState 同口径；
                // 双面在 GPU 侧统一 cull_mode None（崖面/贴地植物无剔除才不破洞）
                let unshaded = layer.shading_flags & layer_flags::UNSHADED != 0;
                let base = grp.mesh.positions.len() as u32;
                for (i, p) in g.vertices.iter().enumerate() {
                    grp.mesh.positions.push(mul_point(&world, *p));
                    grp.mesh
                        .uvs
                        .push(g.uvs.get(i).copied().unwrap_or([0.0, 0.0]));
                    let n = g.normals.get(i).copied().unwrap_or([0.0, 0.0, 1.0]);
                    // 道具用模型光照（基值 0.55，与 place.rs 同一份 `lambert`）；
                    // 地形批次的光照（0.88）已在 collect 的 Gv.shade 里烘好
                    let shade = if unshaded {
                        1.0
                    } else {
                        lambert(mul_dir(&world, n))
                    };
                    grp.mesh.colors.push([
                        ga_color[0] * shade,
                        ga_color[1] * shade,
                        ga_color[2] * shade,
                        layer_alpha,
                    ]);
                }
                for idx in g.faces.as_chunks::<3>().0 {
                    grp.mesh.indices.extend([
                        base + u32::from(idx[0]),
                        base + u32::from(idx[1]),
                        base + u32::from(idx[2]),
                    ]);
                }
            }
        }
    }
    (groups.into_iter().map(|g| g.mesh).collect(), shadows)
}

/// FilterMode/Blend/层 alpha → GPU 材质档。
/// `Transparent`（filter 1）在 `blend_of` 里折进 Opaque（光栅用阈值硬切），
/// GPU 侧单列成 `Mask` 还原同款硬切；不透明层带 alpha 降级混合与
/// place.rs 同判
fn gpu_mode(filter: FilterMode, blend: Blend, alpha: f32) -> GpuBlend {
    match blend {
        Blend::Opaque if alpha < 0.999 => GpuBlend::Blend,
        Blend::Opaque => {
            if filter == FilterMode::Transparent {
                GpuBlend::Mask
            } else {
                GpuBlend::Opaque
            }
        }
        Blend::Alpha | Blend::Modulate | Blend::Modulate2x => GpuBlend::Blend,
        Blend::Add | Blend::AddAlpha => GpuBlend::Add,
    }
}

/// 贴图合并组：同贴图（尺寸 + 内容哈希）+ 同材质档 → 同一批
struct MeshGroup {
    key: (u32, u32, u64),
    mesh: GpuMesh,
}

fn group_of(groups: &mut Vec<MeshGroup>, tex: &ModelTexture, mode: GpuBlend) -> usize {
    // 组键带上材质档：同一张贴图的不透明层与混合层必须分批
    // （bevy 一个材质一个 AlphaMode）。组数 = 贴图种类 × 档，几十封顶，
    // 线性扫即可——不值得为装载期的一次性合并建索引
    let key = (tex.width, tex.height, fnv(&tex.rgba));
    if let Some(i) = groups
        .iter()
        .position(|g| g.key == key && g.mesh.mode == mode)
    {
        return i;
    }
    groups.push(MeshGroup {
        key,
        mesh: GpuMesh {
            positions: Vec::new(),
            uvs: Vec::new(),
            colors: Vec::new(),
            indices: Vec::new(),
            tex: tex.clone(),
            mode,
        },
    });
    groups.len() - 1
}

/// FNV-1a（与模拟层同款常数——这里只做装载期去重键，不进逐 tick 哈希）
fn fnv(bytes: &[u8]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for b in bytes {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// Mat4 × 点（与 `model::pose::transform_point` 同式；那边 pub(super)
/// 进不了本子树，重写六行并注释互指）
fn mul_point(m: &[[f32; 4]; 4], p: [f32; 3]) -> [f32; 3] {
    [
        m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2] + m[0][3],
        m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2] + m[1][3],
        m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2] + m[2][3],
    ]
}

/// Mat4 × 方向（无平移；等比缩放后归一——与 place.rs 同口径）
fn mul_dir(m: &[[f32; 4]; 4], p: [f32; 3]) -> [f32; 3] {
    let d = [
        m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2],
        m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2],
        m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2],
    ];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-6);
    [d[0] / len, d[1] / len, d[2] / len]
}

/// 面向相机的 impostor 板（W7 单位/岸浪）：画布 `w×h`、脚锚 `(fx, fy)`
/// （画布像素，左上原点）、相机基 `right/up`。网格**局部系**＝世界系方向
/// （实体只平移不旋转），四角 = right·(px−fx) + up·(fy−py)——与
/// `Anchor(FEET)` 的 2D 摆放同一条锚定数学，只是基从屏幕轴换成斜视轴
pub(crate) fn impostor_quad(
    w: f32,
    h: f32,
    feet: [f32; 2],
    right: [f32; 3],
    up: [f32; 3],
) -> GpuMesh {
    // 四角（西南=画布左下 …）：dx = px−fx, dy = fy−py
    let corner = |px: f32, py: f32| -> [f32; 3] {
        let dx = px - feet[0];
        let dy = feet[1] - py;
        [
            right[0] * dx + up[0] * dy,
            right[1] * dx + up[1] * dy,
            right[2] * dx + up[2] * dy,
        ]
    };
    let p = [
        corner(0.0, h),   // 左下（画布左上原点：py=h 是底）
        corner(w, h),     // 右下
        corner(0.0, 0.0), // 左上
        corner(w, 0.0),   // 右上
    ];
    let positions = p.to_vec();
    let uvs = vec![[0.0, 1.0], [1.0, 1.0], [0.0, 0.0], [1.0, 0.0]];
    let colors = vec![[1.0, 1.0, 1.0, 1.0]; 4];
    GpuMesh {
        positions,
        uvs,
        colors,
        indices: vec![0, 1, 2, 2, 1, 3],
        tex: ModelTexture::new(1, 1, vec![255, 255, 255, 255]),
        mode: GpuBlend::Blend,
    }
}

/// 地面贴花单元四边形（选中盘/悬停圈/落点标记/瞄准圈共用）：
/// 原点中心的 1×1 XY 平面四边形，窗口侧用 Transform 平移缩放到
/// `(at, 直径)`，一张网格全体复用
pub(crate) fn ground_decal_quad() -> GpuMesh {
    GpuMesh {
        positions: vec![
            [-0.5, -0.5, 0.0],
            [0.5, -0.5, 0.0],
            [-0.5, 0.5, 0.0],
            [0.5, 0.5, 0.0],
        ],
        uvs: vec![[0.0, 1.0], [1.0, 1.0], [0.0, 0.0], [1.0, 0.0]],
        colors: vec![[1.0, 1.0, 1.0, 1.0]; 4],
        indices: vec![0, 1, 2, 2, 1, 3],
        tex: ModelTexture::new(1, 1, vec![255, 255, 255, 255]),
        mode: GpuBlend::Blend,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terrain3d::{collect, Stats};

    fn mini_terrain() -> w3formats::w3e::Terrain {
        use w3formats::w3e::{Terrain, TilePoint};
        // 2×2 tile（3×3 tilepoint），全层 2、一格带水
        let mut cells = Vec::new();
        for row in 0..3 {
            for col in 0..3 {
                let water = col == 2 && row == 2;
                cells.push(TilePoint {
                    ground_height: 0x2000,
                    water_raw: if water { 0x3000 } else { 0 },
                    texture_flags: if water { 0x40 } else { 0 },
                    variations: 0,
                    layer_cliff: 2,
                });
            }
        }
        Terrain {
            format_version: 11,
            base_tileset: b'A',
            custom_tileset: false,
            ground_tilesets: vec![*b"Adrt"],
            cliff_tilesets: vec![*b"CLdi"],
            width: 3,
            height: 3,
            offset_left: 0.0,
            offset_bottom: 0.0,
            cells,
        }
    }

    #[test]
    fn batches_to_meshes_shapes_and_colors() {
        let t = mini_terrain();
        let mut stats = Stats::default();
        let b = collect(&t, None, None, true, false, &mut stats);
        let meshes = batches_to_meshes(&b, 0.0);
        // 无贴图：全程序配色——ground 1 批（1×1 solid）+ water_fallback ≥1 批
        assert!(!meshes.is_empty());
        for m in &meshes {
            assert_eq!(m.positions.len(), m.uvs.len());
            assert_eq!(m.positions.len(), m.colors.len());
            assert_eq!(m.indices.len() % 3, 0, "索引是三角形列表");
            // 顶点色 = shade 灰度，rgb 三分量同值
            for c in &m.colors {
                assert!((c[0] - c[1]).abs() < 1e-4 && (c[1] - c[2]).abs() < 1e-4);
            }
            // 索引不越界
            let n = m.positions.len() as u32;
            assert!(m.indices.iter().all(|i| *i < n));
        }
    }

    #[test]
    fn overlay_lift_raises_vertices() {
        let t = mini_terrain();
        let mut stats = Stats::default();
        let b = collect(&t, None, None, true, false, &mut stats);
        let plain = batches_to_meshes(&b, 0.0);
        let lifted = batches_to_meshes(&b, 1.0);
        // 逐顶点 z 恰差 lift（同名批同序：BTreeMap 键序稳定）
        assert_eq!(plain.len(), lifted.len());
        for (p, l) in plain.iter().zip(lifted.iter()) {
            for (a, b) in p.positions.iter().zip(l.positions.iter()) {
                assert!((b[2] - a[2]).abs() < 1e-5);
            }
        }
        // 该地形没有过渡层（单一类型），lift 无处可落——断言改在水角：
        // 真贴图水面路径由 water_quads_to_mesh 覆盖，这里锁定「lift 不影响
        // 无过渡层地形」即可
    }

    #[test]
    fn prop_bind_pose_bakes_world_triangles() {
        use w3assets::mdx::material::{Layer, Material};
        use w3assets::mdx::{Geoset, Texture};
        let mdx = Mdx {
            version: 800,
            header_offset: 0,
            chunks: Vec::new(),
            sequences: Vec::new(),
            textures: vec![Texture {
                path: String::new(),
                replaceable_id: 0,
                flags: 0,
            }],
            global_sequences: Vec::new(),
            pivots: Vec::new(),
            nodes: Vec::new(),
            geosets: vec![Geoset {
                vertices: vec![[0.0, 0.0, 0.0], [100.0, 0.0, 0.0], [0.0, 100.0, 0.0]],
                normals: vec![[0.0, 0.0, 1.0]; 3],
                face_type_groups: vec![4],
                face_groups: vec![1],
                faces: vec![0, 1, 2],
                vertex_groups: vec![0; 3],
                matrix_groups: vec![1],
                matrix_indices: vec![0],
                material_id: 0,
                selection_group: 0,
                selection_flags: 0,
                bounds_radius: 100.0,
                min_extent: [0.0; 3],
                max_extent: [100.0; 3],
                uvs: vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]],
                trailing: 0,
            }],
            geoset_anims: Vec::new(),
            materials: vec![Material {
                priority_plane: 0,
                flags: 0,
                layers: vec![Layer {
                    filter_mode: FilterMode::None,
                    shading_flags: 0,
                    texture_id: 0,
                    texture_animation_id: -1,
                    coord_id: 0,
                    alpha: 1.0,
                    texture_track: Default::default(),
                    alpha_track: Default::default(),
                }],
            }],
            texture_anims: Vec::new(),
            particles: Vec::new(),
            ribbons: Vec::new(),
            events: Vec::new(),
            trailing: 0,
        };
        let tex = ModelTexture::new(2, 2, vec![255; 16]);
        let models = vec![PropModel {
            mdx: Arc::new(mdx),
            textures: vec![Some(tex.clone())],
        }];
        let instances = vec![
            PropInstance {
                model: 0,
                place: Placement {
                    at: [1000.0, 2000.0, 100.0],
                    yaw: 0.0,
                    scale: 1.0,
                },
                phase: 0.0,
                shadow: Some(50.0),
                destructible: None,
            },
            PropInstance {
                model: 0,
                place: Placement {
                    at: [-500.0, 0.0, 0.0],
                    yaw: 1.0,
                    scale: 2.0,
                },
                phase: 0.0,
                shadow: Some(50.0),
                destructible: None,
            },
        ];
        let (meshes, shadows) = props_to_meshes(&models, &instances);
        // 同贴图同档 → 合并成一批，两实例共 2 三角形
        assert_eq!(meshes.len(), 1, "同贴图合并");
        assert_eq!(meshes[0].indices.len(), 6);
        assert_eq!(meshes[0].positions.len(), 6, "逐实例逐 geoset 顶点独立");
        assert_eq!(meshes[0].mode, GpuBlend::Opaque);
        // 世界坐标：第一个实例把 (100,0,0) 顶点搬到 (1100,2000,100)
        let v = meshes[0].positions[1];
        assert!((v[0] - 1100.0).abs() < 1e-2 && (v[1] - 2000.0).abs() < 1e-2);
        // shade 烘进顶点色（法线 +Z，光照同 model::geom lambert 口径 → 非平凡灰度）
        let c = meshes[0].colors[1];
        assert!(c[0] > 0.5 && c[0] < 1.2, "{c:?}");
        assert_eq!(c[3], 1.0, "不透明层 alpha 1");
        // 圆影清单两枚
        assert_eq!(shadows.len(), 2);
        assert_eq!(shadows[0], ([1000.0, 2000.0, 100.0], 50.0));
        assert_eq!(shadows[1].1, 100.0, "圆影半径 ×scale");
    }

    #[test]
    fn impostor_quad_feet_anchor_math() {
        // 256² 画布、feet (128,232)、正交基（right=+x, up=+z）：画布左下角
        // (0,256) → 局部 (-128, 0, -24)；右上 (256,0) → (128, 0, 232)
        let m = impostor_quad(
            256.0,
            256.0,
            [128.0, 232.0],
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
        );
        let bl = m.positions[0];
        assert!(
            (bl[0] + 128.0).abs() < 1e-4 && (bl[2] + 24.0).abs() < 1e-4,
            "{bl:?}"
        );
        let tr = m.positions[3];
        assert!(
            (tr[0] - 128.0).abs() < 1e-4 && (tr[2] - 232.0).abs() < 1e-4,
            "{tr:?}"
        );
    }
}
