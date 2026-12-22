//! GEOS 网格与材质层组装。

use crate::model::MdlxModel;
use crate::render::model_shading::ShadeLight;
use crate::render::team_colors::texture_slot::TeamColorInput;

use super::MenuMaterial;

/// 队色建网格输入（TEAMCOLOR-W 消费 (d) 逐实例绑定的建网格面）：队色下标＋两张
/// 队色纹理路径——构造期先登记进 `texture_paths`（去重同既有登记）换算成
/// [`TeamColorInput`] 槽对，再按层 replaceable==1/2 分派队色槽。路径格式归
/// [`crate::render::team_colors::corpus_paths`]（装载域=render 装载域，同选圈
/// 边界沿留）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamColorMeshInput {
    /// 队色下标（消费链落定的索引）。
    pub index: u32,
    /// 键 1（TeamColor）已装纹理路径。
    pub color_path: String,
    /// 键 2（TeamGlow）已装纹理路径。
    pub glow_path: String,
}

/// 网格部件（一 geoset 每材质层一部件〔层序=LAYS 文件序；无层材质一 geoset 一部件〕；
/// 同 geoset 各层共享索引区间与顶点窗；纹理槽 None=灰阶）。
pub struct MeshPart {
    pub index_range: (u32, u32),
    /// 纹理表下标（`ModelMesh::texture_paths`）；None=灰阶（1×1 白贴图）。
    pub texture_slot: Option<usize>,
    /// TEXS.flags 低 2 位（`0x6f13c250`＋`FUN_6f0eb600`：bit0=WrapWidth→U Repeat、
    /// bit1=WrapHeight→V Repeat，缺位=ClampToEdge；无层/越界默认 3）。
    pub texture_wrap: u8,
    /// 层0 filter_mode 文件原值；对局旧承载仍读取此字段。
    pub filter_mode: u32,
    pub menu_material: MenuMaterial,
}

/// 展开后的网格（全 geoset 合批顶点 {pos3,uv2}×20B；段表→TriangleList
/// 索引流 CPU 展开）。
#[derive(Default)]
pub struct ModelMesh {
    pub vertices: Vec<[f32; 5]>,
    pub indices: Vec<u32>,
    pub parts: Vec<MeshPart>,
    /// 唯一 TEXS 路径表（部件 texture_slot 解引用源；原样大小写）。
    pub texture_paths: Vec<String>,
    /// 越界 UV 集号拒绝计数。旧注「E-0274 事实⑦怪癖——MainMenu3d g27 uv_slot=1 仅 1 UVAS 集」
    /// 系把层 `+0x24`（纹理动画号）误当 UV 集号的读法（E-0303 事实㊲㊹，2026-11-28 勘正）：
    /// UV 集号读层 `+0x28` 后菜单 8 模型本计数全 0；与 [`crate::render::drawpass::MenuPassTable`]
    /// 同口径。
    pub uv_slot_rejected: usize,
    /// 非三角形设备图元段计数（POINTS/LINES/LINE_STRIP——TriangleList 管线
    /// 无等价发射；跳过并计数=结构化承载，三角形族语料不触）。
    pub line_prim_segments: usize,
    /// 逐部件 geoset 下标（与 `parts` 同序——GEOA 可见度表的配对键）。
    pub part_geoset: Vec<u32>,
    /// 逐部件顶点区间 `[起,止)`（与 `parts` 同序；`vertices` 下标——逐帧层动画写顶点用）。
    pub part_vertex_range: Vec<(usize, usize)>,
    /// Original vertex ranges copied at the end of the mesh for alternate material UV streams.
    pub extra_vertex_sources: Vec<std::ops::Range<usize>>,
    /// GEOA 可见度表（E-0235 刀8+E-0276 ②+E-0235 ㉗+E-0274 ③④+E-0302；
    /// [`super::Model3dRenderer::render`] 逐帧门控单一源）。
    pub geoset_alpha: crate::render::geoset_anim::GeosetAlphaTable,
    /// 逐部件层动画表（E-0303 契约 10 KMTF 翻页轨与契约 11 TXAN 纹理矩阵；菜单路径每帧
    /// 有效纹理号／UV 纹理矩阵的采样源，翻页候选贴图已登记进 `texture_paths`）。
    /// [`ModelMesh::build_world`] 提供 KMTF/KMTA，[`ModelMesh::build_menu`] 另提供 TXAN。
    pub layer_anim: crate::render::layer_anim::LayerAnimTable,
    /// 逐顶点法线 NRMS（与 `vertices` 同序；几何集无 NRMS＝零向量如实承载）——E-0304 契约 3 的逐顶点
    /// 光照输入（GL 缺省不归一化，语料须自带单位法线）。
    pub normals: Vec<[f32; 3]>,
    /// 模型 LITE 灯表（E-0304 事实⑧㉘）——仅 [`ModelMesh::build_menu`] 建内容（菜单背景渲染器经
    /// [`super::Model3dRenderer::set_scene_shading`] 消费）；[`ModelMesh::build`]（对局实体／审计）＝空表。
    pub lights: Vec<ShadeLight>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum MaterialTracks {
    Static,
    World,
    Menu,
}

impl ModelMesh {
    /// 静态装配入口，用于实体姿态、审计与对拍。每层一部件，保留各自的贴图槽。
    pub fn build(model: &MdlxModel) -> Self {
        Self::build_impl(model, MaterialTracks::Static, None)
    }

    /// 菜单路径构造（背景／角层装配 `menuflow::assemble::assemble_model_art`）：在通用构造之上
    /// 建逐部件层动画表（E-0303 契约 10 KMTF 翻页轨、契约 11 TXAN 纹理矩阵），翻页候选贴图
    /// 追加登记进 `texture_paths`（只追加——静态槽号不变）。
    pub fn build_menu(model: &MdlxModel) -> Self {
        Self::build_impl(model, MaterialTracks::Menu, None)
    }

    /// 队色建网格（TEAMCOLOR-W 消费 (d)，2026-12-06）：两张队色纹理路径先登记进
    /// `texture_paths`（槽 0/1），层 replaceable==1/2 部件取对应队色槽（e0279 增补
    /// （SPLAT-EV）B 节匹配键字节背书）；逐实例＝每实体独立建网格（引擎形＝逐模型
    /// 对象写自身 geoset 材质表 FUN_6f339390 的 7 宿主形——产品逐实例方案是产品
    /// 架构面，引擎侧「模型是否跨单位共享、队列形何时冲刷」未取证）。菜单路径
    /// （层动画表）无队色入口＝沿留。
    pub fn build_with_team(model: &MdlxModel, team: &TeamColorMeshInput) -> Self {
        Self::build_impl(model, MaterialTracks::Static, Some(team))
    }

    /// World scene mesh with per-layer KMTF and KMTA tracks and optional team textures.
    pub fn build_world(model: &MdlxModel, team: Option<&TeamColorMeshInput>) -> Self {
        Self::build_impl(model, MaterialTracks::World, team)
    }

    fn build_impl(
        model: &MdlxModel,
        tracks: MaterialTracks,
        team_spec: Option<&TeamColorMeshInput>,
    ) -> Self {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        let mut parts = Vec::new();
        let mut texture_paths: Vec<String> = Vec::new();
        let mut uv_slot_rejected = 0usize;
        let mut alternate_uvs = Vec::new();
        let mut line_prim_segments = 0usize;
        let mut part_geoset: Vec<u32> = Vec::new();
        let mut part_vertex_range: Vec<(usize, usize)> = Vec::new();
        let mut part_layers: Vec<Option<&crate::model::MaterialLayer>> = Vec::new();
        let mut normals: Vec<[f32; 3]> = Vec::new();
        // 队色输入换算（槽对）：两张队色路径先登记（去重同既有登记语义），部件
        // 循环与层动画表才能按 replaceable==1/2 分派队色槽。
        let team: Option<TeamColorInput> = team_spec.map(|t| {
            let slot_of = |paths: &mut Vec<String>, path: &str| {
                if let Some(pos) = paths.iter().position(|p| p == path) {
                    pos
                } else {
                    paths.push(path.to_string());
                    paths.len() - 1
                }
            };
            TeamColorInput {
                index: t.index,
                color_slot: slot_of(&mut texture_paths, &t.color_path),
                glow_slot: slot_of(&mut texture_paths, &t.glow_path),
            }
        });
        let team = team.as_ref();
        for (gs_index, gs) in model.geosets.iter().enumerate() {
            if gs.positions.is_empty() || gs.indices.is_empty() {
                continue;
            }
            // 逐层 → 逐部件（E-0274 事实⑦ 装载层环 / E-0303 事实⑤ 逐层趟记录形状）：
            // 一个 geoset 的材质层表每层各出一件绘制部件（层序=LAYS 文件序；层0 先行、
            // 后层叠加）。原版建筑模型层0=TeamColor 平色、层1=真实贴图（blend/alpha
            // test），旧实现只取层0 故盖面只见队色不见纹理。无层材质保持单部件灰阶回退。
            let layers: &[crate::model::MaterialLayer] = model
                .materials
                .get(gs.material_index() as usize)
                .map(|m| m.layers.as_slice())
                .unwrap_or(&[]);
            let layer0 = layers.first();
            // **UV 集号＝层 +0x28**
            // （`MaterialLayer::uv_set_id`；E-0303 事实㊲：装载期 `@0x6f13cb3d` 写趟记录
            // +0x14；旧读法取层 +0x24＝纹理动画号——MainMenu3d 层 27 因此被当越界拒绝，
            // 2026-11-28 M2 刀②勘正）。**0xffffffff=无指定→缺省首 UVAS 集**（E-0274⑤⑦
            // 消费勘误 2026-11-20：菜单语料 18/18 geoset 恰 1 UVAS 集、17/18 层=-1，
            // 原版满屏纹理与旧「无流→UV[0,0]」读法机械矛盾——-1 语义=缺省集合，语料域内
            // 与「唯一集」重合；零 UVAS 集=真无流 None；越界值仍拒绝+计数）。
            let mut uv_slot = |layer: Option<&crate::model::MaterialLayer>| match layer
                .map(|layer| layer.uv_set_id())
                .unwrap_or(u32::MAX)
            {
                u32::MAX => (!gs.uv_sets.is_empty()).then_some(0),
                set if (set as usize) < gs.uv_sets.len() => Some(set as usize),
                _ => {
                    uv_slot_rejected += 1;
                    None
                }
            };
            let first_uv = uv_slot(layer0);
            let uv = first_uv.map(|set| &gs.uv_sets[set]);
            let vstart = vertices.len();
            let base = vertices.len() as u32;
            for (i, p) in gs.positions.iter().enumerate() {
                let t = uv.and_then(|s| s.get(i)).copied().unwrap_or([0.0, 0.0]);
                vertices.push([p[0], p[1], p[2], t[0], t[1]]);
                normals.push(gs.normals.get(i).copied().unwrap_or([0.0; 3]));
            }
            let v_end = vertices.len();
            // 段表（E-0285 定谳链单一源：PTYP→mode 映射+模合并+G1/G2 不变式
            // 构建断言）；三角形族设备图元按 GL 语义展开（GL_TRIANGLES=
            // floor(n/3) 三角〔GL 语义：不完整尾三角不画〕；STRIP 奇数三角
            // 绕序翻转；FAN 首顶点扇出）。
            let segs = crate::render::drawpass::geoset_segments(gs);
            let start = indices.len() as u32;
            let mut cursor = 0usize;
            for seg in &segs {
                let chunk = &gs.indices[cursor..cursor + seg.count as usize];
                cursor += seg.count as usize;
                match seg.mode {
                    // mode3=GL_TRIANGLES。
                    3 => {
                        for tri in chunk.chunks_exact(3) {
                            indices.extend_from_slice(&[
                                base + u32::from(tri[0]),
                                base + u32::from(tri[1]),
                                base + u32::from(tri[2]),
                            ]);
                        }
                    }
                    // mode4=GL_TRIANGLE_STRIP（GL 规范分解：三角 j=(j,j+1,j+2)，
                    // 奇数 j 绕序翻转 (j+1,j,j+2)——绕序保持是语义：菜单路径剔除
                    // 开后它决定正面；对局路径剔除关=视觉等价）。
                    4 => {
                        for j in 0..chunk.len().saturating_sub(2) {
                            let (a, b, c) = (j, j + 1, j + 2);
                            let tri = if j % 2 == 0 { [a, b, c] } else { [b, a, c] };
                            indices.extend_from_slice(&[
                                base + u32::from(chunk[tri[0]]),
                                base + u32::from(chunk[tri[1]]),
                                base + u32::from(chunk[tri[2]]),
                            ]);
                        }
                    }
                    // mode5=GL_TRIANGLE_FAN（首顶点扇出：(0,j,j+1)）。
                    5 => {
                        for j in 1..chunk.len().saturating_sub(1) {
                            indices.extend_from_slice(&[
                                base + u32::from(chunk[0]),
                                base + u32::from(chunk[j]),
                                base + u32::from(chunk[j + 1]),
                            ]);
                        }
                    }
                    // mode0/1/2=POINTS/LINES/LINE_STRIP——无三角形等价发射。
                    _ => line_prim_segments += 1,
                }
            }
            // 逐层出部件（LAYS 层序）：纹理槽配对（三源定谳）：层 textureId→TEXS；
            // replaceable==1/2 且有队色输入＝队色槽（TEAMCOLOR-W 消费，e0279 增补
            // （SPLAT-EV）B 节）；无输入/其余 replaceable 值＝灰阶回退维持；
            // 无层材质＝单部件回退（旧形）。
            for (li, layer) in (0..layers.len().max(1)).map(|li| (li, layers.get(li))) {
                let selected_uv = if li == 0 { first_uv } else { uv_slot(layer) };
                if selected_uv != first_uv {
                    alternate_uvs.push((
                        parts.len(),
                        selected_uv.map(|set| gs.uv_sets[set].as_slice()),
                    ));
                }
                part_geoset.push(gs_index as u32);
                part_vertex_range.push((vstart, v_end));
                part_layers.push(layer);
                let texture_slot = layer.and_then(|l| {
                    crate::render::layer_anim::texture_slot_for(
                        model,
                        l.texture_id,
                        &mut texture_paths,
                        team,
                    )
                });
                let texture_wrap = layer
                    .and_then(|l| model.textures.get(l.texture_id as usize))
                    .map(|t| (t.flags & 3) as u8)
                    .unwrap_or(3);
                parts.push(MeshPart {
                    index_range: (start, indices.len() as u32),
                    texture_slot,
                    texture_wrap,
                    filter_mode: layer.map(|l| l.filter_mode).unwrap_or(0),
                    menu_material: layer
                        .map(|l| {
                            MenuMaterial::from_layer(l.filter_mode, l.shading_flags, l.alpha_f32)
                        })
                        .unwrap_or_default(),
                });
            }
        }
        // Append alternate streams after the original GEOS vertices so existing skin
        // indices still address the same base vertices.
        let mut extra_vertex_sources = Vec::with_capacity(alternate_uvs.len());
        for (part, uv) in alternate_uvs {
            let (lo, hi) = part_vertex_range[part];
            let new_base = vertices.len();
            for (local, source) in (lo..hi).enumerate() {
                let [x, y, z, _, _] = vertices[source];
                let [u, v] = uv
                    .and_then(|set| set.get(local))
                    .copied()
                    .unwrap_or([0.0; 2]);
                vertices.push([x, y, z, u, v]);
                normals.push(normals[source]);
            }
            let (first, last) = parts[part].index_range;
            let new_first = indices.len() as u32;
            for i in first as usize..last as usize {
                indices.push(indices[i] + (new_base - lo) as u32);
            }
            parts[part].index_range = (new_first, indices.len() as u32);
            part_vertex_range[part] = (new_base, vertices.len());
            extra_vertex_sources.push(lo..hi);
        }

        let layer_anim = if tracks == MaterialTracks::Static {
            crate::render::layer_anim::LayerAnimTable::default()
        } else {
            let table = crate::render::layer_anim::LayerAnimTable::build(
                model,
                &part_layers,
                &mut texture_paths,
                team,
            );
            if tracks == MaterialTracks::World {
                table.into_world_tracks()
            } else {
                table
            }
        };
        Self {
            vertices,
            normals,
            indices,
            parts,
            texture_paths,
            uv_slot_rejected,
            line_prim_segments,
            geoset_alpha: crate::render::geoset_anim::GeosetAlphaTable::build(model, &part_geoset),
            part_geoset,
            part_vertex_range,
            extra_vertex_sources,
            layer_anim,
            // E-0304：灯表只接菜单构造（对局实体路径的光照面未证）。
            lights: if tracks == MaterialTracks::Menu {
                ShadeLight::from_model(model)
            } else {
                Vec::new()
            },
        }
    }

    /// Resolve the original GEOS skin groups and copy the entries for alternate UV streams.
    pub fn resolve_vertex_nodes(
        &self,
        model: &MdlxModel,
        skeleton: &crate::render::anima::Skeleton,
    ) -> Result<crate::render::anima::VertexNodeMap, crate::render::anima::VertexNodeMapError> {
        let mut map = crate::render::anima::resolve_vertex_nodes(model, skeleton)?;
        if map.node_of_vertex.is_empty() {
            return Ok(map);
        }
        for range in &self.extra_vertex_sources {
            for i in range.clone() {
                let geoset = map.geoset_of_vertex[i];
                let group = map.group_of_vertex[i];
                map.multi_group_vertices +=
                    usize::from(map.palette_members[geoset][usize::from(group)].len() > 1);
            }
            map.node_of_vertex.extend_from_within(range.clone());
            map.group_of_vertex.extend_from_within(range.clone());
            map.geoset_of_vertex.extend_from_within(range.clone());
        }
        Ok(map)
    }
}

/// 逐顶点所属部件下标（自 `ModelMesh::part_vertex_range` 展开；越界段按截断承载）。
pub(super) fn part_of_vertex(mesh: &ModelMesh) -> Vec<u16> {
    let mut out = vec![0u16; mesh.vertices.len()];
    for (part, &(lo, hi)) in mesh.part_vertex_range.iter().enumerate() {
        let hi = hi.min(out.len());
        if lo < hi {
            out[lo..hi].fill(part as u16);
        }
    }
    out
}
