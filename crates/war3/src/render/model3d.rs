//! 模型 3D 渲染（E-0235 刀2 几何首点灯+刀3 纹理化）。
//!
//! **工程承载声明（未证处不实现——沿留登记）**：
//! - 静态绑定姿态：GEOS 顶点=绑定空间原值直绘（蒙皮站 FUN_6f0f1370 已证
//!   =骨矩阵 CPU 变换，动画/骨骼链消费=后续刀）。
//! - 相机=CAMS[0]（E-0189 契约=模型相机节点）。三浮点语义已证（E-0295
//!   事实⑱⑳+E-0297⑱+运行期注记三）：fov/far/near=文件域零换算——
//!   near 取文件域（`_exp`=331），旧 near=100「引擎侧常量」=误读 +0x8c
//!   （轨 id1 ctor 缺省），2026-11-25 退役；投影 z 行须经
//!   [`ndc_z_unit_range`] 适配 wgpu 裁剪体。
//! - **几何集可见度（2026-11-25 消费）**：GEOA alpha 经 E-0235 ㉗量化成
//!   帧字节，字节 0 的部件不进绘制集（E-0274 ③④）——求值按序列分帧
//!   （E-0276 ②）、活动序列：角层＝请求队列头（E-0306 增补节 M9 消费刀）、
//!   背景与其余路径＝SEQS[0]（E-0302，经裁定范围收窄——`set_active_sequence`），
//!   见 [`crate::render::geoset_anim`]。菜单片元 alpha 另按 E-0303 契约 7 调制。
//! - **图元分段（2026-11-19 消费升级）**：GEOS→设备图元=E-0285 定谳链
//!   （PTYP→mode 跳转表 FUN_6f13c200+模合并段写方 FUN_6f13b940——经
//!   [`crate::render::drawpass::geoset_segments`] 单一源；**勘正旧「PTYP=4
//!   条带滑窗展开」工程承载**：PTYP4→mode3→GL_TRIANGLES=每三索引一三角，
//!   旧展开多产 3(n−2) 索引非原版契约）。三角形族设备图元（TRIANGLES/
//!   STRIP/FAN）按 GL 语义展开进 TriangleList 索引流（STRIP 奇数三角绕序
//!   翻转=GL 规范分解）。POINTS/LINES/LINE_STRIP 无三角形等价发射——计数跳过
//!   （结构化承载 [`ModelMesh::line_prim_segments`]，语料三角形族不触）。
//! - **刀3 纹理化**：配对=geoset.material_index()→材质→层0 textureId→
//!   TEXS 路径（三源定谳：消费体 FUN_6f749c10〔`geoset[+0x90]×0xa4+材质
//!   数组`+层 `+8` 域×0x10c TEXS 域+replaceable 分流〕+双档语料越界零
//!   反例）。着色=E-0274 事实③调制公式**菜单缺省恒等承载**（基色/标量/
//!   帧字节写方=求值/安装域未证沿留——同「趟色 A≈1.0」缺省口径；旧
//!   「纹理色×深度 ramp」零证据占位 2026-11-20 消费刀退役——屏幕级像素
//!   对拍定谳其为菜单整体偏暗/贴图平色主根因）；replaceable 贴图
//!   （replaceable≠0）换色域未取=灰阶回退；**UV 集号＝层 `+0x28`
//!   （[`crate::model::MaterialLayer::uv_set_id`]；E-0303 事实㊲，2026-11-28 勘正旧
//!   「层 uvSlot 域〔+0x24〕」读法——+0x24 是纹理动画号，非 UV 集号）：0xffffffff=
//!   无指定→缺省首 UVAS 集〔E-0274 勘误〕；越界引用拒绝+计数如实承载——与
//!   [`crate::render::drawpass::build_menu_pass_table`] 同口径**。
//! - **菜单材质（E-0303 契约 4/7/8）**：LAYS 层0→设备混合档、层 alpha
//!   帧字节和逐部件渲染态。层 alpha 和 KGAO 可见度字节独立调制纹理 alpha，
//!   不写色基 alpha；E-0234 的 alpha 测试取调制后的值。此链只由菜单构造器启用；
//!   对局渲染沿用原承载。
//! - **菜单模型批光照＋雾（E-0304 增补四契约 v4，2026-11-29）**：顶点流
//!   `{pos3,uv2,light4}`——`light`＝逐顶点灯项（引擎灯值域、选灯稳态
//!   `min(上限,候选)`、`att=1/(1+0.0005·d²)`，见 [`crate::render::model_shading`]；
//!   法线 NRMS 经调色板线性臂 CPU 蒙皮）；片元＝灯项×趟色（Unshaded 仅
//!   EMISSION）含 alpha 钳 [0,1]→纹理 MODULATE→雾只混 RGB→alpha 测试/混合。
//!   逐部件旗（记录 bit0 光照／bit1 雾）与雾五字段（`UI\MiscData.txt`
//!   `[MenuZFog]`）由 [`Model3dRenderer::set_scene_shading`] 交入——**只给主菜单
//!   背景渲染器开启**（角层带路径与对局实体路径未证，维持现行承载）。
//! - **菜单背面剔除（E-0303 第 70 轮「CULL 承载契约」，2026-11-30 M4）**：菜单路径
//!   有效态＝基态（LEQUAL＋写深度＋剔除背面）∧ ¬组记录旗（[`menu_effective_state`]）；
//!   引擎不配置绕序（GL 缺省 CCW／BACK），正面判据＝透视相机路
//!   `dot((v1−v0)×(v2−v0), eye−v0)>0`／正交路绕序法向 z＞0；组记录旗式按引擎
//!   `FUN_6f13ca00` 循环尾段（[`MenuMaterial::from_layer`]；深度写关闭位看 shading 位 7）。
//!   对局实体路径不变（不剔除）。
//!
//! 证据：E-0235 事实③⑦+刀3 配对定谳（消费体+双档）+提交站 FUN_6f0f1370；
//! 图元段表=E-0285e（映射表+模合并）×E-0274 事实①（段循环 asm）；E-0304
//! 事实㉓–㉘（光照／雾）；E-0303 第 70 轮增补节（CULL 承载契约／旗式）。

use std::borrow::Cow;

use crate::model::{Camera, MdlxModel};
use crate::render::model_shading::{
    select_lights_e0304, vertex_light_e0304, EngineLight, SceneFog, ShadeLight, LIGHT_CAP_E0304,
};
use crate::render::wgpu;

/// 顶点步长（字节）：`{pos3,uv2,light4}`＝9×f32。
const VERTEX_STRIDE: u64 = 36;
/// 档 uniform 有效负载（字节）：MVP 64＋tone 双 float＋alpha_ref＋垫（80）＋雾四元（16）＋雾色四元（16）。
const UNIFORM_BYTES: usize = 112;

/// 网格部件（一 geoset 一部件；索引区间进共享索引缓冲；纹理槽 None=灰阶）。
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

/// E-0303 ⑪–⑭：层0 的设备混合档、帧字节初值与 +0x04 渲染态。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuMaterial {
    pub blend_mode: u32,
    pub layer_alpha: u8,
    pub render_flags: u32,
    /// 层 shading bit0（Unshaded）：引擎几何集绘制站按此走 `EMISSION=趟色、A&D=(0,0,0,趟色A)`
    /// （E-0304 契约 4；`FUN_6f13a5e0@0x6f13a65b` 的层旗 `&1` 测试）。
    pub unshaded: bool,
}

impl MenuMaterial {
    /// `render_flags`＝引擎组记录（`CMaterial+0x10`，0x24 步；第 65 轮称「槽条目」）+0x04 旗标——`FUN_6f13ca00`
    /// 逐层循环尾段 0x6f13cb7c..0x6f13cbd3 的真实字节执行读数（E-0303 第 70 轮增补事实 F，297 例）：
    /// `(filter==2→0x8) | (filter∈3..=6→0xA) | (shading&0x10) | (shading&0x20→0x2) | (shading&0x40→0x4) |
    /// (shading&0x80→0x8)`。深度写关闭位的 shading 来源是**位 7（0x80）**——判别指令 `test cl, cl; jns` 只看
    /// 低字节符号位；旧式 `(shading>>28)&8`（bit31）系只钉了 `or eax,8` 的地址、没钉其条件，2026-11-30 M4 勘正。
    pub fn from_layer(filter: u32, shading: u32, alpha: f32) -> Self {
        let blend_mode = match filter {
            1 => 1,
            2 => 2,
            3 | 4 => 3,
            5 => 4,
            _ => 0,
        };
        let render_flags = match filter {
            2 => 0x8,
            3..=6 => 0xa,
            _ => 0,
        } | (shading & 0x10)
            | ((shading & 0x20) >> 4)
            | ((shading & 0x40) >> 4)
            | ((shading & 0x80) >> 4);
        Self {
            blend_mode,
            layer_alpha: crate::render::geoset_anim::quantize_byte(alpha),
            render_flags,
            unshaded: shading & 0x1 != 0,
        }
    }
}

impl Default for MenuMaterial {
    fn default() -> Self {
        Self::from_layer(0, 0, 1.0)
    }
}

/// 深度比较函数（部件管线态；审计面枚举 [`PartDepthState`]）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DepthCompare {
    Always,
    Less,
    LessEqual,
}

impl DepthCompare {
    fn wgpu(self) -> wgpu::CompareFunction {
        match self {
            Self::Always => wgpu::CompareFunction::Always,
            Self::Less => wgpu::CompareFunction::Less,
            Self::LessEqual => wgpu::CompareFunction::LessEqual,
        }
    }
}

/// 部件深度/剔除态（审计面：[`Model3dRenderer::part_depth_states`] 的逐部件投影）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartDepthState {
    pub compare: DepthCompare,
    pub write: bool,
    pub cull_back: bool,
}

/// 菜单路径设备基态（E-0303 事实⑭勘误，2026-11-28 M2 追刀⑦；
/// `evidence/summaries/e0303-devstate-polarity.txt`）：引擎 CGxDevice 基类构造把基态掩码 `[ctx+0x388]`
/// 置 0x7f（深度比较/深度写/剔除全开），此后只经全局包装 `FUN_6f0e3480` 改写过位 0（光照）——深度三位
/// 终身恒开。
/// **剔除位＝引擎同值**（E-0303 第 70 轮「CULL 承载契约」，2026-11-30 M4 消费；
/// `evidence/summaries/e0303-devstate-cull-ev.txt`）：引擎全程不调 glFrontFace／glCullFace（导入表与镜像
/// 名串双通道），正面取 GL 缺省 CCW、剔除面 BACK；正面判据（顶点序＝PVTX 索引序）＝透视相机路
/// `dot((v1−v0)×(v2−v0), eye−v0) > 0`、正交路绕序法向 z `> 0`。产品管线以 `FrontFace::Ccw`＋`Face::Back`
/// 承载——枚举口径由 `tests/menu_cull_e0303.rs` 的两条验收三角形（引擎真实字节执行读数）数值钉死，
/// 不凭「GL 缺省＝wgpu 缺省」的类比。旧「剔除位产品承载关」就此作废。
const MENU_BASE_STATE: PartDepthState = PartDepthState {
    compare: DepthCompare::LessEqual,
    write: true,
    cull_back: true,
};

/// 菜单材质的组记录 +0x04 旗标 → 有效渲染态（E-0303 事实⑭勘误）：设备差分体 `FUN_6f0eaa60` 的位值
/// `v = bit(基态) ∧ ¬bit(旗)`——旗标是**关闭掩码**（bit2＝shading 0x40 关深度比较、bit3＝filter 2／3..6 或
/// shading 位 7〔0x80〕关深度写、bit4＝shading 0x10 TwoSided 关剔除）；**旗 0＝零覆盖＝走基态**。
pub fn menu_effective_state(flags: u32) -> PartDepthState {
    PartDepthState {
        compare: if flags & 0x4 == 0 {
            MENU_BASE_STATE.compare
        } else {
            DepthCompare::Always
        },
        write: MENU_BASE_STATE.write && flags & 0x8 == 0,
        cull_back: MENU_BASE_STATE.cull_back && flags & 0x10 == 0,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct PartPipeline {
    mode: u32,
    state: PartDepthState,
}

impl PartPipeline {
    fn for_part(part: &MeshPart, menu_materials: bool) -> Self {
        if menu_materials {
            // Bits 0/1 stay in the material record; E-0303 menu evidence
            // does not call for lighting or fog contributions on this path.
            Self {
                mode: part.menu_material.blend_mode,
                state: menu_effective_state(part.menu_material.render_flags),
            }
        } else {
            // E-0303 本刀只验菜单语料；对局保留旧模型管线。
            let mode = part.filter_mode & !1;
            Self {
                mode: if mode <= 5 { mode } else { 0 },
                state: PartDepthState {
                    compare: DepthCompare::Less,
                    write: true,
                    cull_back: false,
                },
            }
        }
    }

    fn alpha_ref(self) -> f32 {
        // E-0234 m2：档0禁用 alpha test；其余档 GL_GREATER。
        if self.mode == 0 {
            -1.0
        } else {
            crate::render::device::alpha_test_ref_e0234(self.mode).expect("valid blend mode")
        }
    }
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
    /// GEOA 可见度表（E-0235 刀8+E-0276 ②+E-0235 ㉗+E-0274 ③④+E-0302；
    /// [`Model3dRenderer::render`] 逐帧门控单一源）。
    pub geoset_alpha: crate::render::geoset_anim::GeosetAlphaTable,
    /// 逐部件层动画表（E-0303 契约 10 KMTF 翻页轨与契约 11 TXAN 纹理矩阵；菜单路径每帧
    /// 有效纹理号／UV 纹理矩阵的采样源，翻页候选贴图已登记进 `texture_paths`）。
    /// 仅 [`ModelMesh::build_menu`] 建内容；[`ModelMesh::build`]（对局实体／审计）＝空表。
    pub layer_anim: crate::render::layer_anim::LayerAnimTable,
    /// 逐顶点法线 NRMS（与 `vertices` 同序；几何集无 NRMS＝零向量如实承载）——E-0304 契约 3 的逐顶点
    /// 光照输入（GL 缺省不归一化，语料须自带单位法线）。
    pub normals: Vec<[f32; 3]>,
    /// 模型 LITE 灯表（E-0304 事实⑧㉘）——仅 [`ModelMesh::build_menu`] 建内容（菜单背景渲染器经
    /// [`Model3dRenderer::set_scene_shading`] 消费）；[`ModelMesh::build`]（对局实体／审计）＝空表。
    pub lights: Vec<ShadeLight>,
}

impl ModelMesh {
    /// 通用构造（对局实体 `entity_render`／`game_frame`、审计与对拍）：层动画表为**空表**、
    /// 纹理表＝层 0 静态贴图——E-0303 契约 10／11（KMTF 翻页／TXAN 纹理平移）只接菜单路径
    /// （[`Self::build_menu`]），对局实体路径的旧整轨入口不接（对局线要用须另立契约）。
    pub fn build(model: &MdlxModel) -> Self {
        Self::build_impl(model, false)
    }

    /// 菜单路径构造（背景／角层装配 `menuflow::assemble::assemble_model_art`）：在通用构造之上
    /// 建逐部件层动画表（E-0303 契约 10 KMTF 翻页轨、契约 11 TXAN 纹理矩阵），翻页候选贴图
    /// 追加登记进 `texture_paths`（只追加——静态槽号不变）。
    pub fn build_menu(model: &MdlxModel) -> Self {
        Self::build_impl(model, true)
    }

    fn build_impl(model: &MdlxModel, with_layer_anim: bool) -> Self {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        let mut parts = Vec::new();
        let mut texture_paths: Vec<String> = Vec::new();
        let mut uv_slot_rejected = 0usize;
        let mut line_prim_segments = 0usize;
        let mut part_geoset: Vec<u32> = Vec::new();
        let mut part_vertex_range: Vec<(usize, usize)> = Vec::new();
        let mut part_layers: Vec<Option<&crate::model::MaterialLayer>> = Vec::new();
        let mut normals: Vec<[f32; 3]> = Vec::new();
        for (gs_index, gs) in model.geosets.iter().enumerate() {
            if gs.positions.is_empty() || gs.indices.is_empty() {
                continue;
            }
            part_geoset.push(gs_index as u32);
            // 层0 配对前置（三源定谳：材质索引→层0）。**UV 集号＝层 +0x28**
            // （`MaterialLayer::uv_set_id`；E-0303 事实㊲：装载期 `@0x6f13cb3d` 写趟记录
            // +0x14；旧读法取层 +0x24＝纹理动画号——MainMenu3d 层 27 因此被当越界拒绝，
            // 2026-11-28 M2 刀②勘正）。**0xffffffff=无指定→缺省首 UVAS 集**（E-0274⑤⑦
            // 消费勘误 2026-11-20：菜单语料 18/18 geoset 恰 1 UVAS 集、17/18 层=-1，
            // 原版满屏纹理与旧「无流→UV[0,0]」读法机械矛盾——-1 语义=缺省集合，语料域内
            // 与「唯一集」重合；零 UVAS 集=真无流 None；越界值仍拒绝+计数）。
            let layer = model
                .materials
                .get(gs.material_index() as usize)
                .and_then(|m| m.layers.first());
            part_layers.push(layer);
            let uv = match layer.map(|l| l.uv_set_id()).unwrap_or(0xffff_ffff) {
                0xffff_ffff => gs.uv_sets.first(),
                set if (set as usize) < gs.uv_sets.len() => Some(&gs.uv_sets[set as usize]),
                _ => {
                    uv_slot_rejected += 1;
                    None
                }
            };
            let vstart = vertices.len();
            let base = vertices.len() as u32;
            for (i, p) in gs.positions.iter().enumerate() {
                let t = uv.and_then(|s| s.get(i)).copied().unwrap_or([0.0, 0.0]);
                vertices.push([p[0], p[1], p[2], t[0], t[1]]);
                normals.push(gs.normals.get(i).copied().unwrap_or([0.0; 3]));
            }
            part_vertex_range.push((vstart, vertices.len()));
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
            // 纹理槽配对（三源定谳）：层0 textureId→TEXS；replaceable≠0
            // =换色域未取→灰阶回退；层缺席=回退。
            let texture_slot = layer.and_then(|l| {
                crate::render::layer_anim::texture_slot_for(model, l.texture_id, &mut texture_paths)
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
                    .map(|l| MenuMaterial::from_layer(l.filter_mode, l.shading_flags, l.alpha_f32))
                    .unwrap_or_default(),
            });
        }
        // 逐部件层动画表（E-0303 契约 10／11，仅菜单构造）：翻页候选贴图随后登记进同一纹理表。
        let layer_anim = if with_layer_anim {
            crate::render::layer_anim::LayerAnimTable::build(
                model,
                &part_layers,
                &mut texture_paths,
            )
        } else {
            crate::render::layer_anim::LayerAnimTable::default()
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
            layer_anim,
            // E-0304：灯表只接菜单构造（对局实体路径的光照面未证）。
            lights: if with_layer_anim {
                ShadeLight::from_model(model)
            } else {
                Vec::new()
            },
        }
    }
}

/// 逐顶点所属部件下标（自 `ModelMesh::part_vertex_range` 展开；越界段按截断承载）。
fn part_of_vertex(mesh: &ModelMesh) -> Vec<u16> {
    let mut out = vec![0u16; mesh.vertices.len()];
    for (part, &(lo, hi)) in mesh.part_vertex_range.iter().enumerate() {
        let hi = hi.min(out.len());
        if lo < hi {
            out[lo..hi].fill(part as u16);
        }
    }
    out
}

/// 列主序 4×4（wgpu uniform 布局）。
pub type Mat4 = [f32; 16];

pub fn mat_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [0.0f32; 16];
    for c in 0..4 {
        for r in 0..4 {
            out[c * 4 + r] = a[r] * b[c * 4]
                + a[4 + r] * b[c * 4 + 1]
                + a[8 + r] * b[c * 4 + 2]
                + a[12 + r] * b[c * 4 + 3];
        }
    }
    out
}

/// 透视（OpenGL 裁剪空间约定；fov=垂直弧度）。工程承载——原版相机支
/// 透视构造器见 [`perspective_e0295`]（E-0295⑥⑦）。
pub fn perspective(fov: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
    let f = 1.0 / (fov / 2.0).tan();
    let nf = 1.0 / (near - far);
    [
        f / aspect,
        0.0,
        0.0,
        0.0,
        0.0,
        f,
        0.0,
        0.0,
        0.0,
        0.0,
        (far + near) * nf,
        -1.0,
        0.0,
        0.0,
        2.0 * far * near * nf,
        0.0,
    ]
}

/// E-0295②：层插入缺省宿主矩形 `DAT_6f964260`＝{0,0,1,1}（read_bytes 64B
/// 直证，其后即字符串区）——w30 刀10 曾以它钉定角层带正交域的字节级锚。
/// **2026-12-01 E-0306 勘误落定**：角层模型 authored 坐标域＝屏矩形 UI 域
/// x∈[0,0.8]、y∈[0,0.6]（事实②：`TopRightPanel-Expansion` G[01] x∈[0.785,0.800]
/// y∈[0,0.600]、TopLeft G[05] x∈[−0.003,0.0116]——原版右缘竖条贴屏幕右缘），
/// 角层正交域不再从本矩形导出（消费刀＝menuflow/window.rs 角层支
/// `ortho_e0233(0,0.8,0,0.6,500,−500)`；详 `e0306.md` 契约 5、`e0233.md`
/// 勘误落定注记）。字节锚事实本身保留（运行期帧矩形值仍属读点配方）。
pub const LAYER_DEFAULT_HOST_RECT_E0295: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

/// E-0295⑥⑦：`FUN_6f0d31d0` 透视构造器公式转录（体级字节直证）。
/// 与 [`perspective`]（GL 式工程承载）两处差异：
/// - fov 修正式：`tan_half = tan(p1·0.5/√(p2²+1))`——原版以
///   `1/√(aspect²+1)` 因子修正 fov 域（**p2=帧 rect 宽/高**——E-0295
///   增补注记五勘误候选〔w51：`FUN_6f190210` asm 字节公式
///   `([rect+0xc]−[rect+4])/([rect+8]−[rect])`=X 界/Y 界；原⑥注文
///   「高/宽」作废——对角 fov 语义仅 w/h 读法自洽〕，实参序
///   `FUN_6f0d31d0(+0x114, aspect, +0xcc, +0xac)`）；
/// - z 域 D3D 型：`m[11]=+1`、`m[10]=(n+f)/(f−n)`、`m[14]=−2fn/(f−n)`。
/// **已接线**（w46 消费刀+w51 aspect 轴序勘正落地）：fov 单位域闭
/// （E-0297⑱——+0x114=CAMS FieldOfView 位级浮点零换算）⇒
/// [`bg_camera_mvp_e0295`]/[`Model3dRenderer::set_camera`] 菜单背景
/// 相机支消费本式。
pub fn perspective_e0295(fov_param: f32, w_over_h: f32, near: f32, far: f32) -> Mat4 {
    let k = (1.0 / (w_over_h * w_over_h + 1.0).sqrt()) * fov_param * 0.5;
    let t = k.tan();
    let nf = 1.0 / (far - near);
    [
        1.0 / (t * w_over_h),
        0.0,
        0.0,
        0.0,
        0.0,
        1.0 / t,
        0.0,
        0.0,
        0.0,
        0.0,
        (near + far) * nf,
        1.0,
        0.0,
        0.0,
        far * -2.0 * near * nf,
        0.0,
    ]
}

/// D3D 前向 view 基（w46 消费刀承载面）：与 [`look_at_z_up`]（GL 约定，
/// view −z 前向）**同 x/y 行、第三行取反**（z 行=前向 `at−eye`）——
/// `perspective_e0295` 的 `m[11]=+1`（D3D z 域，可见区 z_view∈[n,f]>0）
/// 在矩阵代数上强制前向=+z；x/y 行保持 ⇒ 屏幕方位不变（无镜像/翻转）。
/// **w51 契约对合（E-0295 增补注记五·事实⑮）**：原版基构造器
/// `FUN_6f0d2ad0`（f=norm(at−eye)、s=norm(cross(f,up))、u=norm(cross(s,f))，
/// 行=(s,u,f)，平移=尾调 FUN_6f1ab2d0 写 −(s,u,f)·eye）与本式**逐元素
/// 等价**（up∥ẑ 前提——up 源域=未决④，缺省 (0,0,0,1) 型假设承载）⇒
/// view 基非根因，本刀不改基；等价性由
/// `view_basis_FUN_6f0d2ad0_contract_e0295w51` 测试锁定。
/// 消费方= [`bg_camera_mvp_e0295`]（菜单背景支）。
pub fn look_at_d3d_z_up(eye: [f32; 3], at: [f32; 3]) -> Mat4 {
    let gl = look_at_z_up(eye, at);
    // 第三行（index 2/6/10）与平移 z 项（index 14）取反；x/y 行与列 3 不动。
    let mut m = gl;
    m[2] = -m[2];
    m[6] = -m[6];
    m[10] = -m[10];
    m[14] = -m[14];
    m
}

/// 菜单背景相机 MVP（w46 消费刀+w51 aspect 轴序勘正，单一源）：
/// `透视×相机基`复合（E-0295⑦——`mat_mul(P, V)` 列主序）＝
/// [`perspective_e0295`]（原版 `FUN_6f0d31d0`：fov 修正式+D3D z 域
/// 〔**2026-11-25 勘正**：原注「wgpu NDC z∈[0,1] 同形」不成立——z 行是
/// GL 域式（z/w∈[−1,+1]），须经 [`ndc_z_unit_range`] 适配〕）×
/// [`look_at_d3d_z_up`]（≡原版
/// `FUN_6f0d2ad0` 基，见其注记）。fov/near/far=相机记录域直传
/// （E-0297⑮⑱：CAMS 三 float 零换算；near=文件域，见 [`SceneCamera`]）；**aspect＝帧 rect 宽/高＝
/// 800/600**（E-0295 增补注记五勘误候选——w46 的 600/800 高/宽读法
/// 致 vFOV/hFOV 双倒置 ~48°/~37° vs 原版 36°/46.8°，w51 asm 字节
/// 公式直证后勘正）。[`Model3dRenderer::set_camera`] 消费面；
/// 世界场景相机（E-0254 域）不经此面。
pub fn bg_camera_mvp_e0295(camera: &SceneCamera) -> Mat4 {
    ndc_z_unit_range(&mat_mul(
        &perspective_e0295(camera.fov, 800.0 / 600.0, camera.near, camera.far),
        &look_at_d3d_z_up(camera.eye, camera.at),
    ))
}

/// NDC z 域适配（2026-11-25 勘误，随 near=文件域消费勘误连带）：原版
/// `FUN_6f0d31d0` 的 z 行是 GL 域式（`z/w=(n+f)/(f−n)−2fn/((f−n)·z_view)`，
/// 可见区映 **[−1,+1]**）而 `m[11]=+1`（w=+z_view）。wgpu 裁剪体 z/w∈
/// **[0,1]**——原样送入则 z/w<0 的视段（视深 n..2fn/(n+f)）被近平面裁掉，
/// 等效近裁剪落在 `2fn/(n+f)`（n=100→199.7；n=331→659.0）而非 n。本函数
/// 做域变换 `z'=(z+w)/2`（行 2 ← 0.5·行 2+0.5·行 3）：可见区精确映到
/// [0,1]、近裁剪=n、远裁剪=f；x/y/w 行不动（屏幕方位与深度序不变，仅
/// 近平面与深度精度归位）。纯坐标域换算（证据矩阵式×后端裁剪体语义），
/// 不含行为参数；原版 GL 装载翻转支（`FUN_6f0f1010`，E-0254 事实C）的
/// 最终深度域归属=沿留未决，不影响「可见区映满深度域」这一等价性。
pub fn ndc_z_unit_range(m: &Mat4) -> Mat4 {
    let mut out = *m;
    for c in 0..4 {
        out[c * 4 + 2] = 0.5 * m[c * 4 + 2] + 0.5 * m[c * 4 + 3];
    }
    out
}

/// 正交投影（FUN_6f0d30f0 转录——E-0216④/E-0233③/E-0293②：16 float 列主
/// `m0=2/(x1−x0)、m12=−(x0+x1)/(x1−x0)、m5/m13 同构 y、m10/m14 同构 z、
/// m15=1 余 0`）。z 约定两站（E-0233 第 72 轮增补节勘正——旧注「两条 z 约定
/// 并存」作废）：**合成站**（`FUN_6f175550` 层遍历二，实参 `(层矩形, 0, 500)`，
/// z∈[0,500]）随后被**帧站**（CSpriteFrame 槽 11，(c1−cx,…,−500,+500) 再 z 列
/// ×−1 ⇒ NDC z=−z/500，z=+500 最近）完整重装覆盖——三层帧的最终变换取帧站
/// （E-0304 增补六 事实㊳）。消费形：角层＝`ortho(0,0.8,0,0.6,500,−500)`＋
/// [`ndc_z_unit_range`]（menuflow/window.rs；E-0306 契约 5）。
pub fn ortho_e0233(x0: f32, x1: f32, y0: f32, y1: f32, z0: f32, z1: f32) -> Mat4 {
    let mut m = [0.0f32; 16];
    m[0] = 2.0 / (x1 - x0);
    m[5] = 2.0 / (y1 - y0);
    m[10] = 2.0 / (z1 - z0);
    m[12] = -(x0 + x1) / (x1 - x0);
    m[13] = -(y0 + y1) / (y1 - y0);
    m[14] = -(z0 + z1) / (z1 - z0);
    m[15] = 1.0;
    m
}

/// lookAt（Z 轴向上=war3 模型空间）。
pub fn look_at_z_up(eye: [f32; 3], at: [f32; 3]) -> Mat4 {
    let sub = |a: [f32; 3], b: [f32; 3]| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let norm = |v: [f32; 3]| {
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        [v[0] / l, v[1] / l, v[2] / l]
    };
    let cross = |a: [f32; 3], b: [f32; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let zax = norm(sub(eye, at));
    let xax = norm(cross([0.0, 0.0, 1.0], zax));
    let yax = cross(zax, xax);
    [
        xax[0],
        yax[0],
        zax[0],
        0.0,
        xax[1],
        yax[1],
        zax[1],
        0.0,
        xax[2],
        yax[2],
        zax[2],
        0.0,
        -(xax[0] * eye[0] + xax[1] * eye[1] + xax[2] * eye[2]),
        -(yax[0] * eye[0] + yax[1] * eye[1] + yax[2] * eye[2]),
        -(zax[0] * eye[0] + zax[1] * eye[1] + zax[2] * eye[2]),
        1.0,
    ]
}

// ─────────────────────────
// E-0276 事实⑤ 消费：CAMS ctor 缺省（结构化钉值；未证域不进产品承载）
// ─────────────────────────

/// CAMS 运行期对象 ctor VA（FUN_6f837400——E-0235 未决10 收口）。
pub const CAMS_CTOR: u32 = 0x6f83_7400;
/// ctor 缺省 +0x60（0x447a0000=1000.0f——三 f32 域 {+0x5c,+0x60,+0x64}
/// 之二）。**语义勘正（2026-11-25，E-0295 事实⑱⑳）**：三 f32=fov/far/
/// near——本域=**far** 缺省（旧注「字段名未证」销案）。
pub const CAMS_CTOR_F32_0X60: f32 = 1000.0;
/// ctor 缺省 +0x64（0x41000000=8.0f——同域之三）=**near** 缺省（语义
/// 勘正同上；`SceneCamera::from_first` 文件域非正时的工程守卫值）。
pub const CAMS_CTOR_F32_0X64: f32 = 8.0;
/// ctor 四键轨槽头缺省 lineType（{+0x78,+0x90,+0xb4,+0xcc}=
/// {2,0xffffffff}×4——KCTR/KTTR/KCRL/KCVS；**2=Hermite**，E-0276 事实①
/// 基表勘正后口径）。
pub const CAMS_CTOR_TRACK_LINE_TYPE: u32 = 2;
/// ctor 四键轨槽头缺省 globalSeqId（0xffffffff=非全局序列）。
pub const CAMS_CTOR_TRACK_GSEQ_NONE: u32 = 0xffff_ffff;

/// 相机参数（CAMS[0] 消费形）。
///
/// **near/far=文件域零换算（2026-11-25 勘误·E-0295 事实⑱⑳+E-0297 运行期
/// 注记三）**：转换站 `FUN_6f13f240` 把 CAMS 节点三浮点 MOVSS 直传——
/// +0x5c=fov（轨 #4→+0x114）、+0x60=far（轨 #2→+0xac）、+0x64=near
/// （轨 #3→+0xcc）；运行期 `CCamera` 全字段转储实证 `_exp` 相机
/// +0xcc=**331.0**（文件域）/+0xac=70000.0。旧 `CAMERA_NEAR_RUNTIME_100`
/// （near=100「引擎侧常量」）=E-0297 运行期注记二**误读 +0x8c**（轨 id1
/// ctor 缺省 100.0，非近裁剪域）——本刀退役。文件域非正=不可用值，
/// 近裁剪落 ctor 缺省钉值 [`CAMS_CTOR_F32_0X64`]（工程守卫，语料零触：
/// `_exp`=331/基档=500）。
pub struct SceneCamera {
    pub eye: [f32; 3],
    pub at: [f32; 3],
    pub fov: f32,
    pub near: f32,
    pub far: f32,
}

impl SceneCamera {
    pub fn from_first(cam: &Camera) -> Self {
        Self {
            eye: cam.position,
            at: cam.target,
            fov: if cam.fov > 0.0 { cam.fov } else { 0.54 },
            near: if cam.near_clip > 0.0 {
                cam.near_clip
            } else {
                CAMS_CTOR_F32_0X64
            },
            far: if cam.far_clip > 0.0 {
                cam.far_clip
            } else {
                35000.0
            },
        }
    }

    /// 按时间采样模型相机键轨（P2 摄像机刀·镜头动画面：E-0235 刀5 消费+
    /// **E-0276 事实①基表升级**——KCTR/KTTR dim3 位移键轨经 [`anima::
    /// sample_track`] 基表求值〔lineType 2=Hermite/3=Bezier 真切线域；
    /// 真档锚 MainMenu3d KTTR=lt3 Bezier〕，f0=[0,0,0] 语料互证=相对偏移
    /// 加法承载；KCRL/KCVS dim1 只读投影进 [`CameraAnimFace`]——roll 无
    /// 矩阵消费面（未证），KCVS 语料零样本）。t=毫秒（KeyFrameF32.time
    /// u32 域）。
    pub fn animated_from(cam: &Camera, t_ms: f32) -> (Self, CameraAnimFace) {
        let mut eye = cam.position;
        let mut at = cam.target;
        let mut face = CameraAnimFace::default();
        if let Some(k) = &cam.translation {
            if let Some(v) = crate::render::anima::sample_track(k, t_ms).get(0..3) {
                for i in 0..3 {
                    eye[i] += v[i];
                }
                face.translation_sampled = true;
            }
        }
        if let Some(k) = &cam.target_translation {
            if let Some(v) = crate::render::anima::sample_track(k, t_ms).get(0..3) {
                for i in 0..3 {
                    at[i] += v[i];
                }
                face.target_translation_sampled = true;
            }
        }
        face.roll = cam
            .roll
            .as_ref()
            .and_then(|k| crate::render::anima::sample_track(k, t_ms).first().copied());
        face.visibility = cam
            .visibility
            .as_ref()
            .and_then(|k| crate::render::anima::sample_track(k, t_ms).first().copied());
        let mut s = Self::from_first(cam);
        s.eye = eye;
        s.at = at;
        (s, face)
    }
}

/// 相机键轨动画投影（KCRL/KCVS dim1——矩阵消费面未证，只读承载）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CameraAnimFace {
    /// KCRL roll 采样值（无键轨=None）。
    pub roll: Option<f32>,
    /// KCVS 可见性采样值（语料零样本——通道承载）。
    pub visibility: Option<f32>,
    pub translation_sampled: bool,
    pub target_translation_sampled: bool,
}

const SHADER: &str = r#"
struct Uniforms {
    mvp: mat4x4f,
    tone_near: f32,
    tone_far: f32,
    // alpha 测试阈值（E-0234 m2：glAlphaFunc(GL_GREATER, ref×1/255)——
    // 混合档管线 ref=ALPHA_REF[档]/255；不透明管线=-1.0 恒过）。
    alpha_ref: f32,
    _pad: f32,
    // E-0304 契约 5：雾＝x 起点／y 终点／z 密度／w 模式（0 线性·1 EXP·2 EXP2）。
    fog: vec4f,
    fog_color: vec4f,
};

@group(0) @binding(0) var<uniform> u: Uniforms;
// rgb=色基 RGB；w=层 alpha × KGAO 的帧字节调制量，非色基 alpha。
// flags：x=Unshaded（EMISSION=趟色）、y=光照开（记录 bit0 清）、z=雾开（记录 bit1 清）——E-0304。
struct PartMat {
    modulation: vec4f,
    flags: vec4f,
};
@group(0) @binding(3) var<uniform> part: PartMat;
@group(0) @binding(1) var tex: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;

struct VsOut {
    @builtin(position) pos: vec4f,
    @location(0) depth: f32,
    @location(1) uv: vec2f,
    // E-0304 契约 3：逐顶点灯项（rgb=漫反射和，a=alpha 路）；GL_SMOOTH 语义＝随其他顶点数据插值。
    @location(2) light: vec4f,
};

@vertex
fn vs(@location(0) position: vec3f, @location(1) uv: vec2f, @location(2) light: vec4f) -> VsOut {
    var out: VsOut;
    let clip = u.mvp * vec4f(position, 1.0);
    out.pos = clip;
    out.depth = clip.w;
    out.uv = uv;
    out.light = light;
    return out;
}

@fragment
fn fs(in: VsOut) -> @location(0) vec4f {
    // E-0304 契约 3/4＋2026-12-02 勘误（GL 1.2.1 §2.13.1/§2.13.7）：灯项 RGB×材质 A&D RGB，
    // alpha 恒取材质 d_cm.a（part.modulation.a，光照不改 alpha），后含 alpha 钳 [0,1]；
    // Unshaded 层仅 EMISSION=趟色（A&D=(0,0,0,趟色A) 无灯项）；光照关（记录 bit0 置）＝灯项恒等（现行承载）。
    var lv = in.light;
    if (part.flags.y < 0.5) {
        lv = vec4f(1.0);
    }
    let lit_unclamped = vec4f(
        mix(lv.rgb * part.modulation.rgb, part.modulation.rgb, part.flags.x),
        part.modulation.a,
    );
    let lit = clamp(lit_unclamped, vec4f(0.0), vec4f(1.0));
    // 纹理 MODULATE（再钳 [0,1]）。
    let texel = textureSample(tex, samp, in.uv);
    var rgb = clamp(texel.rgb * lit.rgb, vec3f(0.0), vec3f(1.0));
    let alpha = clamp(texel.a * lit.a, 0.0, 1.0);
    // E-0304 契约 5（GL 1.2.1 §3.10）：雾混 post-texturing 色、只改 RGB；z=片元视空间深度（clip.w）。
    if (part.flags.z > 0.5) {
        var f: f32;
        if (u.fog.w < 0.5) {
            f = (u.fog.y - in.depth) / (u.fog.y - u.fog.x);
        } else if (u.fog.w < 1.5) {
            f = exp(-u.fog.z * in.depth);
        } else {
            let d = u.fog.z * in.depth;
            f = exp(-d * d);
        }
        f = clamp(f, 0.0, 1.0);
        rgb = f * rgb + (1.0 - f) * u.fog_color.rgb;
    }
    // E-0303 契约7 / E-0274③：调制先于 E-0234 的 GL_GREATER 门与混合。
    if (alpha <= u.alpha_ref) {
        discard;
    }
    return vec4f(rgb, alpha);
}
"#;

/// 纹理化模型渲染器（部件级换绑；灰部件=1×1 白贴图）。
pub struct Model3dRenderer {
    bgl: wgpu::BindGroupLayout,
    vertex_buffer: wgpu::Buffer,
    index_buffer: wgpu::Buffer,
    /// 按混合档和设备渲染态去重；同档不同深度/剔除态必须分管线。
    pipelines: Vec<(PartPipeline, wgpu::RenderPipeline)>,
    mode_uniforms: Vec<wgpu::Buffer>,
    part_pipelines: Vec<usize>,
    part_modes: Vec<u32>,
    /// 每部件 vec4：色基 RGB + 独立帧 alpha 调制量。
    part_colors: Vec<wgpu::Buffer>,
    /// 逐部件层 alpha 帧字节的当前值（E-0303 契约 7／8）：初值＝`quantize_byte(层静态 alpha)`；带 KMTA 键轨的层
    /// 每帧由 [`Self::animate`] 采样改写（采样器返 `None` ⇒ 沿留），无 KMTA 的层恒为初值。空表＝非菜单构造
    /// （对局渲染沿用原承载，不走此面）。
    layer_bytes: Vec<u8>,
    /// 逐部件最近一次上传至 `part_colors[i]` 偏移 12 字节处的帧 alpha 调制量（E-0307 事实⑦ 1–2）：
    /// 与 `layer_bytes` 同生命周期（非菜单构造＝空）；脏门比较对象为本缓存而非同序列前后帧，
    /// 上传后同步回写，消除跨序列切换与构造期 `SEQS[0]` 初值死锁。
    uploaded_alpha: Vec<f32>,
    /// 帧 alpha 全量重写脏标记（E-0307 事实⑦ 1／3）：菜单构造期置真（确保首帧与当前活动序列/帧一致），
    /// [`Self::set_active_sequence`] 实际换序时置真并立即全量重写后清零。
    alpha_dirty: bool,
    /// 部件索引区间（与 `part_binds` 同序）。
    part_ranges: Vec<(u32, u32)>,
    part_binds: Vec<wgpu::BindGroup>,
    queue: wgpu::Queue,
    /// 刀10 动画面：骨架+绑定姿态网格快照（CPU 蒙皮逐帧重写顶点缓冲）。
    skeleton: Option<crate::render::anima::Skeleton>,
    bind_pose: Vec<[f32; 5]>,
    /// 组链解析产物（E-0260 ②消费+E-0276 事实④组合升级：GNDX 直索引+
    /// 几何集带选通+调色板构建侧**组员全员表**；`node_of_vertex`=带下标
    /// 审计兼容面）。
    vertex_nodes: crate::render::anima::VertexNodeMap,
    /// 管线目标格式（frame3d 组合层格式前置检消费）。
    format: wgpu::TextureFormat,
    /// 部件纹理槽表（frame3d 组合层缺纹理前置检消费；None=灰部件）。
    part_texture_slots: Vec<Option<usize>>,
    /// 纹理载荷数（槽表越界判据）。
    texture_count: usize,
    /// 顶点/索引总数（frame3d 空模型前置检消费）。
    vertex_total: usize,
    index_total: u32,
    // ── 多实例绘制面（2026-11-18 场景实体驱动链刀；E-0249×E-0235 消费）──
    /// 设备句柄（实例缓冲增长重建用；克隆=ARC 廉价）。
    device: wgpu::Device,
    /// 部件纹理视图（实例 bind group 重建用——与 `part_binds` 同序源）。
    part_tex_views: Vec<wgpu::TextureView>,
    /// 部件当前纹理 wrap 旗标低 2 位（与 `part_binds` 同序；`0x6f13c250`＋`FUN_6f0eb600`）。
    part_tex_wrap: Vec<u8>,
    /// 四档寻址采样器（下标=`wrap & 3`：bit0=U Repeat、bit1=V Repeat，缺位=ClampToEdge）。
    samplers: [wgpu::Sampler; 4],
    /// 深度灰阶 ramp 近端（构造相机 near——单/多实例共用）。
    tone_near: f32,
    /// 深度灰阶 ramp 远端（构造相机 far）。
    tone_far: f32,
    /// 实例 uniform 段缓冲（256B/段；容量不足增长重建）。
    instance_uniforms: wgpu::Buffer,
    /// 实例段容量（段数）。
    instance_capacity: usize,
    /// 部件×实例 bind group（binding 0=实例缓冲 dynamic offset）。
    instance_binds: Vec<wgpu::BindGroup>,
    /// GEOA 可见度表（逐部件，构造自 [`ModelMesh::geoset_alpha`]；
    /// [`Self::render`] 逐帧门控单一源——E-0235 刀8+E-0276 ②+E-0235 ㉗+
    /// E-0274 ③④+E-0302）。
    geoset_alpha: crate::render::geoset_anim::GeosetAlphaTable,
    /// 动画钟（帧内毫秒；[`Self::render_animated`]／
    /// [`Self::render_animated_in_sequence`] 写入，GEOA 门控的采样时刻；未推进=0）。
    anim_frame_ms: i64,
    /// 最近一帧的逐全局序列累加钟 time_g（与 `anim_frame_ms` 同帧；GEOA 门与切序重写共用；未推进=空）。
    anim_globals: Vec<u32>,
    /// 活动序列下标（E-0302 事实①②③：装载不选，态字节清零=SEQS[0]；
    /// 菜单路径无序列切换站）。
    active_sequence: usize,
    /// 逐部件层动画表（E-0303 契约 10 KMTF 翻页轨；菜单构造器以外的模型为空表）。
    layer_anim: crate::render::layer_anim::LayerAnimTable,
    /// 全部纹理视图（槽序＝`ModelMesh::texture_paths`；翻页换绑按槽取）。
    tex_views: Vec<wgpu::TextureView>,
    /// 1×1 白贴图视图（灰部件／无贴图回退）。
    white_view: wgpu::TextureView,
    /// 逐部件当前生效纹理槽（初值＝静态槽；翻页每帧改写）。
    part_tex_slot: Vec<Option<usize>>,
    /// 逐部件当前生效纹理的 TEXS 下标（初值＝层静态纹理号；翻页每帧改写）——逐趟带带内序的排序键
    /// （E-0274 事实④比较器主键「纹理对象指针」的文件域代理，2026-11-28 M2 追刀⑦）。
    part_tex_ids: Vec<u32>,
    /// 翻页换绑缓存：`(部件, 纹理槽, wrap)`→bind group（布局与静态部件绑组同形，只换纹理视图与采样器）。
    flip_binds: std::collections::HashMap<(usize, Option<usize>, u8), wgpu::BindGroup>,
    /// 逐顶点所属部件下标（与 `bind_pose` 同序，自 `ModelMesh::part_vertex_range` 展开；
    /// 逐帧 UV 纹理矩阵按部件取）。
    part_of_vertex: Vec<u16>,
    /// 逐帧看板输入（E-0302 第 59 轮修订契约 9／10：参考向量＋模型世界矩阵；节点旗标位组的看板四臂与
    /// 旗标位 0x40 修正的输入）。构造缺省＝无 CAMS 的界面态 `c=(0,0,−1)`；有相机的模型每帧经
    /// [`Self::set_facing`] 交入本帧相机对（`menuflow/window.rs`）。
    facing: crate::render::anima::Facing,
    /// 提交带刷新序开关（E-0303 事实⑲＋第 56 轮契约 9＋E-0291 事实①；2026-11-28 M2 追刀⑥／⑦）：
    /// `true`＝先画逐趟带件（设备混合档 <2）再画距离带件（≥2）；逐趟带**带内按 TEXS 下标升序**（比较器
    /// 主键的文件域代理，同键按登记序）——[`crate::render::drawpass::draw_order_bands_sorted`]。
    /// 构造缺省 `false`＝登记序；只给主菜单背景模型渲染器开启（运行期实证该模型走提交带；角层模型的
    /// 带路径未证、对局实体路径不走）。
    queue_bands: bool,
    // ── E-0304 增补四契约 v4：菜单模型批光照＋雾 ──
    /// 绑定姿态法线（与 `bind_pose` 同序）——逐顶点光照输入（经调色板线性臂蒙皮）。
    bind_normals: Vec<[f32; 3]>,
    /// 模型 LITE 灯表（仅菜单构造有内容；对局实体／审计构造＝空表）。
    lights: Vec<ShadeLight>,
    /// 逐部件菜单材质快照（旗标改写源——`set_scene_shading` 按记录位重算光照/雾门）。
    part_mats: Vec<MenuMaterial>,
    /// 场景着色开关：构造缺省关（现行承载）；主菜单背景渲染器经 [`Self::set_scene_shading`] 开启。
    shading_on: bool,
    /// 场景雾（CFog 值域＝`UI\MiscData.txt` `[MenuZFog]`；`None`＝有灯无雾）。
    fog: Option<SceneFog>,
    /// 当前 MVP（档 uniform 重写源——`set_view_proj`／`set_scene_shading` 同用）。
    mvp: Mat4,
    /// 最近一次写入顶点缓冲的逐顶点灯项（审计面：[`Self::last_vertex_lights`]）。
    last_light: Vec<[f32; 4]>,
    // ── E-0322：PRE2 粒子发射器 2（与模型几何集共享深度缓冲、同 pass 尾段绘制） ──
    /// 当前相机左手视矩阵（`look_at_d3d_z_up`；`set_camera` 同步）。
    camera_view: Mat4,
    /// 当前相机 NDC [0,1] 投影矩阵（`ndc_z_unit_range(perspective_e0295)`；`set_camera` 同步）。
    camera_proj: Mat4,
    /// 最近一次骨架求值得到的节点世界矩阵表（粒子发射器节点矩阵源）。
    last_world: Vec<crate::render::anima::Xform>,
    /// 最近一次 `animate` 的绝对轴时刻（`Some`=序列路径；`None`=旧整轨）。
    last_eval_t: Option<i64>,
    /// 最近一次 `animate`/`set_scene_shading` 采得的帧灯表（受光粒子源）。
    last_frame_lights: Vec<EngineLight>,
    /// 挂载的 PRE2 GPU 粒子系统（`None`＝无粒子或未挂载）。
    particles2: Option<crate::render::particle2::Particle2Gpu>,
}

/// E-0303 ⑬：先各自量化再合成；缺 KGAO 源为恒等字节，基 alpha 独立恒 1。
fn frame_alpha(layer: u8, geoset: Option<u8>) -> f32 {
    (f32::from(layer) * f32::from(geoset.unwrap_or(255))) / (255.0 * 255.0)
}

/// 档 uniform 有效负载（[`UNIFORM_BYTES`]＝112B）：MVP＋tone 双 float＋alpha_ref＋垫＋雾四元（x 起点／
/// y 终点／z 密度／w 模式）＋雾色四元（E-0304 契约 5；`None`＝无雾占位——雾门关时着色器不读）。
fn uniform_bytes(
    mvp: &Mat4,
    tone_near: f32,
    tone_far: f32,
    alpha_ref: f32,
    fog: Option<&SceneFog>,
) -> Vec<u8> {
    let mut udata = Vec::with_capacity(UNIFORM_BYTES);
    for f in mvp {
        udata.extend_from_slice(&f.to_le_bytes());
    }
    udata.extend_from_slice(&tone_near.to_le_bytes());
    udata.extend_from_slice(&tone_far.to_le_bytes());
    udata.extend_from_slice(&alpha_ref.to_le_bytes());
    udata.extend_from_slice(&0.0f32.to_le_bytes());
    let (start, end, density, mode) = match fog {
        Some(f) => (f.start, f.end, f.density, f.mode as f32),
        None => (0.0, 1.0, 0.0, 0.0),
    };
    for v in [start, end, density, mode] {
        udata.extend_from_slice(&v.to_le_bytes());
    }
    let rgb = fog.map_or([0.0; 3], |f| f.color);
    for v in [rgb[0], rgb[1], rgb[2], 1.0] {
        udata.extend_from_slice(&v.to_le_bytes());
    }
    debug_assert_eq!(udata.len(), UNIFORM_BYTES);
    udata
}

/// E-0304 部件旗标四元（`PartMat.flags`）：x=Unshaded（EMISSION=趟色）、y=光照开、z=雾开。设备有效态＝
/// 基态 ∧ ¬记录（E-0303 事实⑭）：记录 bit0＝光照关、bit1＝雾关（加色件 filter 3..6／Unfogged 件 shading
/// 0x20——E-0303 事实⑭旗式）；着色未开（构造缺省）＝两门全关＝现行承载。
fn part_shading_flags(mat: &MenuMaterial, shading_on: bool, fog_present: bool) -> [f32; 4] {
    let flags = mat.render_flags;
    [
        f32::from(u8::from(mat.unshaded)),
        if shading_on && flags & 0x1 == 0 {
            1.0
        } else {
            0.0
        },
        if shading_on && fog_present && flags & 0x2 == 0 {
            1.0
        } else {
            0.0
        },
        0.0,
    ]
}

/// 选灯位置＝模型实例世界原点（E-0304 事实⑰：对象记录枢轴恒零 × 精灵世界矩阵；菜单背景实例＝恒等，
/// 事实㉘运行期灯位＝枢轴逐位相等）——模型根空间原点。
const MODEL_ORIGIN: [f32; 3] = [0.0; 3];

/// 纹理载荷（尺寸+RGBA8；调用方经 BLP 解码链产出）。
pub struct TexturePayload {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Model3dRenderer {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        mesh: &ModelMesh,
        camera: &SceneCamera,
        textures: &[TexturePayload],
    ) -> Self {
        Self::with_skeleton(
            device,
            queue,
            format,
            mesh,
            camera,
            textures,
            None,
            crate::render::anima::VertexNodeMap::default(),
        )
    }

    /// 刀10 全参构造：骨架在场=CPU 蒙皮逐帧动画（`render_animated`）；
    /// `vertex_nodes`=组链解析产物（E-0260 ②消费+E-0276 事实④组合升级：
    /// GNDX 直索引+几何集带选通+调色板构建侧**组员全员表**；
    /// `node_of_vertex` 面保持审计兼容）。
    #[allow(clippy::too_many_arguments)]
    pub fn with_skeleton(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        mesh: &ModelMesh,
        camera: &SceneCamera,
        textures: &[TexturePayload],
        skeleton: Option<crate::render::anima::Skeleton>,
        vertex_nodes: crate::render::anima::VertexNodeMap,
    ) -> Self {
        Self::with_materials(
            device,
            queue,
            format,
            mesh,
            camera,
            textures,
            skeleton,
            vertex_nodes,
            false,
        )
    }

    /// 菜单背景与角层的模型材质路径（E-0303）。
    #[allow(clippy::too_many_arguments)]
    pub fn with_menu_skeleton(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        mesh: &ModelMesh,
        camera: &SceneCamera,
        textures: &[TexturePayload],
        skeleton: Option<crate::render::anima::Skeleton>,
        vertex_nodes: crate::render::anima::VertexNodeMap,
    ) -> Self {
        Self::with_materials(
            device,
            queue,
            format,
            mesh,
            camera,
            textures,
            skeleton,
            vertex_nodes,
            true,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn with_materials(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        mesh: &ModelMesh,
        camera: &SceneCamera,
        textures: &[TexturePayload],
        skeleton: Option<crate::render::anima::Skeleton>,
        vertex_nodes: crate::render::anima::VertexNodeMap,
        menu_materials: bool,
    ) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("war3-model3d"),
            source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(SHADER)),
        });
        let bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-model3d-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        // 实例段 dynamic offset（2026-11-18 场景实体驱动链刀：
                        // 多实例单 pass 绘制——段步长 [`INSTANCE_UNIFORM_STRIDE]）。
                        has_dynamic_offset: true,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    // 逐部件色基 RGB（E-0303 运行期注记：静态色施加实测——
                    // GL_MODULATE 语义 texel.rgb×基色；缺省白=恒等）。
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let pll = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("war3-model3d-pll"),
            bind_group_layouts: &[Some(&bgl)],
            immediate_size: 0,
        });
        let gl_factor = |c: u32| match c {
            0x1 => wgpu::BlendFactor::One,
            0x302 => wgpu::BlendFactor::SrcAlpha,
            0x303 => wgpu::BlendFactor::OneMinusSrcAlpha,
            0x306 => wgpu::BlendFactor::Dst,
            0x300 => wgpu::BlendFactor::Src,
            _ => wgpu::BlendFactor::Zero,
        };
        let make_pipeline = |state: PartPipeline| {
            let blend_state = (state.mode != 0).then(|| {
                let (src, dst) =
                    crate::render::device::blend_pair_e0234(state.mode).expect("valid blend mode");
                let color = wgpu::BlendComponent {
                    src_factor: gl_factor(src),
                    dst_factor: gl_factor(dst),
                    operation: wgpu::BlendOperation::Add,
                };
                wgpu::BlendState {
                    color,
                    alpha: if menu_materials {
                        // glBlendFunc applies to RGBA; GL_*_COLOR uses the alpha
                        // component when evaluating the alpha blend equation.
                        wgpu::BlendComponent {
                            src_factor: if src == 0x306 {
                                wgpu::BlendFactor::DstAlpha
                            } else {
                                gl_factor(src)
                            },
                            dst_factor: if dst == 0x300 {
                                wgpu::BlendFactor::SrcAlpha
                            } else {
                                gl_factor(dst)
                            },
                            operation: wgpu::BlendOperation::Add,
                        }
                    } else {
                        wgpu::BlendComponent {
                            src_factor: wgpu::BlendFactor::One,
                            dst_factor: wgpu::BlendFactor::One,
                            operation: wgpu::BlendOperation::Add,
                        }
                    },
                }
            });
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("war3-model3d-pipeline"),
                layout: Some(&pll),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some("vs"),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        // E-0304：{pos3,uv2,light4}＝36B（原 20B＋逐顶点灯项）。
                        array_stride: VERTEX_STRIDE,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &[
                            wgpu::VertexAttribute {
                                format: wgpu::VertexFormat::Float32x3,
                                offset: 0,
                                shader_location: 0,
                            },
                            wgpu::VertexAttribute {
                                format: wgpu::VertexFormat::Float32x2,
                                offset: 12,
                                shader_location: 1,
                            },
                            wgpu::VertexAttribute {
                                format: wgpu::VertexFormat::Float32x4,
                                offset: 20,
                                shader_location: 2,
                            },
                        ],
                    })],
                    compilation_options: Default::default(),
                },
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    // E-0303 第 70 轮「CULL 承载契约」：引擎不调 glFrontFace／glCullFace ⇒ 正面＝GL 缺省 CCW、剔除面＝BACK。
                    // `FrontFace::Ccw` 在本管线上的口径由 `tests/menu_cull_e0303.rs` 的两条验收三角形（引擎真实字节执行
                    // 读数）数值钉死：引擎正面者开剔除后存活、交换绕序者被剔除（WARP）。`cull_mode` 只对菜单路径的
                    // 非 TwoSided 件为 Some（`menu_effective_state`）；对局实体管线恒 None。
                    front_face: wgpu::FrontFace::Ccw,
                    cull_mode: state.state.cull_back.then_some(wgpu::Face::Back),
                    ..Default::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: wgpu::TextureFormat::Depth24Plus,
                    depth_write_enabled: Some(state.state.write),
                    depth_compare: Some(state.state.compare.wgpu()),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some("fs"),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: blend_state,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let mut states = Vec::new();
        let part_pipelines: Vec<usize> = mesh
            .parts
            .iter()
            .map(|part| {
                let state = PartPipeline::for_part(part, menu_materials);
                if let Some(i) = states.iter().position(|s| *s == state) {
                    i
                } else {
                    states.push(state);
                    states.len() - 1
                }
            })
            .collect();
        let part_modes = part_pipelines.iter().map(|&i| states[i].mode).collect();
        let pipelines = states.iter().map(|&s| (s, make_pipeline(s))).collect();
        let mut vbytes = Vec::with_capacity(mesh.vertices.len() * VERTEX_STRIDE as usize);
        for v in &mesh.vertices {
            for f in v {
                vbytes.extend_from_slice(&f.to_le_bytes());
            }
            // 灯项初值 0：着色未开时着色器按旗取恒等；开启时整带重写（set_scene_shading／animate）。
            vbytes.extend_from_slice(&[0u8; 16]);
        }
        let mut ibytes = Vec::with_capacity(mesh.indices.len() * 4);
        for n in &mesh.indices {
            ibytes.extend_from_slice(&n.to_le_bytes());
        }
        let vertex_buffer = make_buffer(
            device,
            queue,
            "war3-model3d-vb",
            wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            &vbytes,
        );
        let index_buffer = make_buffer(
            device,
            queue,
            "war3-model3d-ib",
            wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            &ibytes,
        );
        let mvp = mat_mul(
            &perspective(camera.fov, 800.0 / 600.0, camera.near, camera.far),
            &look_at_z_up(camera.eye, camera.at),
        );
        // 逐档 uniform（E-0234 m2：档 0 双 Disable=alpha_ref −1.0 恒过；
        // 档 k=ALPHA_REF[k]/255——glAlphaFunc(GL_GREATER, …) 实参面）。雾四元＝缺省无雾
        // （E-0304：set_scene_shading 交入后整段重写）。
        let mode_uniforms: Vec<wgpu::Buffer> = states
            .iter()
            .map(|&state| {
                let udata = uniform_bytes(&mvp, camera.near, camera.far, state.alpha_ref(), None);
                make_buffer(
                    device,
                    queue,
                    "war3-model3d-ub",
                    wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    &udata,
                )
            })
            .collect();
        // 采样器四档（E-0235＋`0x6f13c250`＋`FUN_6f0eb600`：TEXS.flags bit0=WrapWidth→U Repeat、
        // bit1=WrapHeight→V Repeat，缺位=CLAMP_TO_EDGE；LINEAR 单层）。
        let mk_sampler = |wrap: u8| {
            let mode = |repeat: bool| {
                if repeat {
                    wgpu::AddressMode::Repeat
                } else {
                    wgpu::AddressMode::ClampToEdge
                }
            };
            device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("war3-model3d-samp"),
                address_mode_u: mode(wrap & 1 != 0),
                address_mode_v: mode(wrap & 2 != 0),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                mipmap_filter: wgpu::MipmapFilterMode::Nearest,
                ..Default::default()
            })
        };
        let samplers = [mk_sampler(0), mk_sampler(1), mk_sampler(2), mk_sampler(3)];
        let mut tex_views: Vec<wgpu::TextureView> = Vec::new();
        for t in textures {
            let tex = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("war3-model3d-tex"),
                size: wgpu::Extent3d {
                    width: t.width,
                    height: t.height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &tex,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &t.rgba,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(t.width * 4),
                    rows_per_image: Some(t.height),
                },
                wgpu::Extent3d {
                    width: t.width,
                    height: t.height,
                    depth_or_array_layers: 1,
                },
            );
            tex_views.push(tex.create_view(&wgpu::TextureViewDescriptor::default()));
        }
        // 白贴图垫（灰部件退化=纯深度 ramp）。
        let white = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("war3-model3d-white"),
            size: wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &white,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &[255u8, 255, 255, 255],
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4),
                rows_per_image: Some(1),
            },
            wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
        );
        let white_view = white.create_view(&wgpu::TextureViewDescriptor::default());
        let mut part_ranges = Vec::new();
        let mut part_binds = Vec::new();
        let mut part_tex_views = Vec::new();
        let mut part_tex_wrap = Vec::new();
        // 逐部件色基 RGB 缓冲（E-0303 运行期注记=静态色施加实测；
        // GL_MODULATE 语义=texel×基色，缺省白恒等）。
        let mut uploaded_alpha = if menu_materials {
            Vec::with_capacity(mesh.parts.len())
        } else {
            Vec::new()
        };
        let part_colors: Vec<wgpu::Buffer> = mesh
            .parts
            .iter()
            .enumerate()
            .map(|(i, part)| {
                let rgb = mesh.geoset_alpha.base_color_at(i);
                let alpha = if menu_materials {
                    frame_alpha(
                        part.menu_material.layer_alpha,
                        mesh.geoset_alpha.byte_at(i, 0, 0, &[]),
                    )
                } else {
                    1.0
                };
                if menu_materials {
                    uploaded_alpha.push(alpha);
                }
                let mut bytes = Vec::with_capacity(32);
                for v in [
                    rgb[0] as f32 / 255.0,
                    rgb[1] as f32 / 255.0,
                    rgb[2] as f32 / 255.0,
                    alpha,
                ] {
                    bytes.extend_from_slice(&v.to_le_bytes());
                }
                // E-0304 旗标四元：着色未开（构造缺省）＝光照关/雾关；set_scene_shading 按部件渲染态旗改写。
                for v in part_shading_flags(&part.menu_material, false, false) {
                    bytes.extend_from_slice(&v.to_le_bytes());
                }
                make_buffer(
                    device,
                    queue,
                    "war3-model3d-part-col",
                    wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    &bytes,
                )
            })
            .collect();
        for (part_i, (part, &mi)) in mesh.parts.iter().zip(&part_pipelines).enumerate() {
            let view = match part.texture_slot {
                Some(s) => tex_views.get(s).unwrap_or(&white_view),
                None => &white_view,
            };
            let wrap = part.texture_wrap & 3;
            part_ranges.push(part.index_range);
            part_tex_views.push(view.clone());
            part_tex_wrap.push(wrap);
            part_binds.push(device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("war3-model3d-bg"),
                layout: &bgl,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: mode_uniforms[mi].as_entire_binding(),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(&samplers[wrap as usize]),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: part_colors[part_i].as_entire_binding(),
                    },
                ],
            }));
        }
        // 实例段缓冲初建（16 段=4KB；增长重建见 write_instance_uniforms）。
        let instance_capacity = 16usize;
        let instance_uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-model3d-inst-ub"),
            size: INSTANCE_UNIFORM_STRIDE * instance_capacity as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mk_instance_bg = |view: &wgpu::TextureView, wrap: u8, color: &wgpu::Buffer| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("war3-model3d-inst-bg"),
                layout: &bgl,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                            buffer: &instance_uniforms,
                            offset: 0,
                            size: Some(
                                std::num::NonZero::new(UNIFORM_BYTES as u64)
                                    .expect("uniform 段有效负载"),
                            ),
                        }),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: wgpu::BindingResource::Sampler(&samplers[(wrap & 3) as usize]),
                    },
                    wgpu::BindGroupEntry {
                        binding: 3,
                        resource: color.as_entire_binding(),
                    },
                ],
            })
        };
        let instance_binds: Vec<wgpu::BindGroup> = part_tex_views
            .iter()
            .zip(&part_tex_wrap)
            .zip(&part_colors)
            .map(|((view, &wrap), color)| mk_instance_bg(view, wrap, color))
            .collect();
        Self {
            bgl,
            vertex_buffer,
            index_buffer,
            pipelines,
            mode_uniforms,
            part_pipelines,
            part_modes,
            part_ranges,
            part_binds,
            queue: queue.clone(),
            skeleton,
            bind_pose: mesh.vertices.clone(),
            vertex_nodes,
            format,
            part_colors,
            // 层 alpha 帧字节初值＝quantize_byte(层静态 alpha)（E-0303 契约 7）；非菜单构造＝空表。
            layer_bytes: if menu_materials {
                mesh.parts
                    .iter()
                    .map(|p| p.menu_material.layer_alpha)
                    .collect()
            } else {
                Vec::new()
            },
            uploaded_alpha,
            alpha_dirty: menu_materials,
            part_texture_slots: mesh.parts.iter().map(|p| p.texture_slot).collect(),
            texture_count: textures.len(),
            vertex_total: mesh.vertices.len(),
            index_total: mesh.indices.len() as u32,
            device: device.clone(),
            part_tex_views,
            part_tex_wrap,
            samplers,
            tone_near: camera.near,
            tone_far: camera.far,
            instance_uniforms,
            instance_capacity,
            instance_binds,
            geoset_alpha: mesh.geoset_alpha.clone(),
            anim_frame_ms: 0,
            anim_globals: Vec::new(),
            active_sequence: 0,
            part_tex_slot: mesh.parts.iter().map(|p| p.texture_slot).collect(),
            part_tex_ids: (0..mesh.parts.len())
                .map(|i| mesh.layer_anim.static_texture_id(i))
                .collect(),
            layer_anim: mesh.layer_anim.clone(),
            tex_views,
            white_view,
            flip_binds: std::collections::HashMap::new(),
            part_of_vertex: part_of_vertex(mesh),
            facing: crate::render::anima::Facing::no_camera(),
            queue_bands: false,
            bind_normals: mesh.normals.clone(),
            lights: mesh.lights.clone(),
            part_mats: mesh.parts.iter().map(|p| p.menu_material).collect(),
            shading_on: false,
            fog: None,
            mvp,
            last_light: Vec::new(),
            camera_view: look_at_d3d_z_up(camera.eye, camera.at),
            camera_proj: ndc_z_unit_range(&perspective_e0295(
                camera.fov,
                800.0 / 600.0,
                camera.near,
                camera.far,
            )),
            last_world: Vec::new(),
            last_eval_t: None,
            last_frame_lights: Vec::new(),
            particles2: None,
        }
    }

    /// 提交带刷新序开关（E-0303 事实⑲＋第 56 轮契约 9＋E-0291 事实①；E-0274 事实④带内序）：`true`＝先画
    /// 逐趟带件（设备混合档 <2）再画距离带件（≥2），逐趟带带内按 TEXS 下标升序（同键登记序）。只给主菜单
    /// 背景模型渲染器开启（`menuflow/window.rs`）；缺省关＝登记序。
    pub fn set_queue_bands(&mut self, on: bool) {
        self.queue_bands = on;
    }

    /// 提交带刷新序开关当前值（审计面）。
    pub fn queue_bands(&self) -> bool {
        self.queue_bands
    }

    /// 逐部件深度/剔除态（审计面：管线状态的去重前逐部件投影；序＝部件序）。
    pub fn part_depth_states(&self) -> Vec<PartDepthState> {
        self.part_pipelines
            .iter()
            .map(|&i| self.pipelines[i].0.state)
            .collect()
    }

    /// 逐部件当前生效纹理的 TEXS 下标（审计面；带内序排序键，翻页每帧改写）。
    pub fn part_texture_ids(&self) -> &[u32] {
        &self.part_tex_ids
    }

    /// 交入本帧看板参考向量（E-0302 第 59 轮修订契约 9、第 62 轮增补 9）：有 CAMS 的模型给产品每帧求出的相机对
    /// （`SceneCamera` 的 eye／at，模型根空间；引擎＝行走器入口的带 `+0x30`／`+0x34`＝相机轨 #7／#8），
    /// 无 CAMS 的界面态给 [`crate::render::anima::Facing::no_camera`]。下一次 `render_animated*` 起生效；
    /// 模型无位组／0x40 旗标节点时对结果无影响。
    pub fn set_facing(&mut self, facing: crate::render::anima::Facing) {
        self.facing = facing;
    }

    /// E-0303 契约 10（菜单路径）：翻页轨每帧的有效纹理号——逐部件取有效纹理槽，变了就换绑
    /// （bind group 布局同静态部件绑组，只换纹理视图）。不依赖骨架与绑定表：调用点在 [`Self::animate`]
    /// 的无骨架提前返回之前。模型不含 KMTF 键轨时零动作。
    fn update_flipbook(&mut self, frame_t: i64, eval_t: Option<i64>, globals: &[u32]) {
        if !self.layer_anim.flipbook_enabled() {
            return;
        }
        let ctx = crate::render::anima::SeqTime {
            seq: self.active_sequence,
            t_abs: eval_t.unwrap_or(frame_t),
            global_durs: self.layer_anim.global_durs(),
            global_times: globals,
        };
        // 逐部件本帧有效纹理号（带内序排序键）与其纹理槽＋wrap 旗标（换绑判据）——E-0303 契约 10 采样。
        let sampled: Vec<(usize, u32, Option<usize>, u8)> = (0..self.part_tex_slot.len())
            .map(|part| {
                let id = self.layer_anim.effective_texture_id(part, &ctx);
                (
                    part,
                    id,
                    self.layer_anim.texture_slot_of_id(id),
                    self.layer_anim.texture_wrap_of_id(id) & 3,
                )
            })
            .collect();
        let mut changed: Vec<(usize, Option<usize>, u8)> = Vec::new();
        for (part, id, slot, wrap) in sampled {
            self.part_tex_ids[part] = id;
            if slot != self.part_tex_slot[part] || wrap != self.part_tex_wrap[part] {
                changed.push((part, slot, wrap));
            }
        }
        for (part, slot, wrap) in changed {
            let bind = match self.flip_binds.get(&(part, slot, wrap)) {
                Some(b) => b.clone(),
                None => {
                    let b = self.make_part_bind(part, slot, wrap);
                    self.flip_binds.insert((part, slot, wrap), b.clone());
                    b
                }
            };
            self.part_binds[part] = bind;
            self.part_tex_slot[part] = slot;
            self.part_tex_wrap[part] = wrap;
        }
    }

    /// 部件绑组（纹理槽 `slot`；None＝白贴图垫）——与构造期静态部件绑组同形（binding 0＝档 uniform、
    /// 1＝纹理视图、2＝采样器、3＝部件色基），第 53 轮的 bind group 布局不动。
    fn make_part_bind(&self, part: usize, slot: Option<usize>, wrap: u8) -> wgpu::BindGroup {
        let view = slot
            .and_then(|s| self.tex_views.get(s))
            .unwrap_or(&self.white_view);
        self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("war3-model3d-bg-flip"),
            layout: &self.bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: self.mode_uniforms[self.part_pipelines[part]].as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(view),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Sampler(&self.samplers[(wrap & 3) as usize]),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: self.part_colors[part].as_entire_binding(),
                },
            ],
        })
    }

    /// GLBS 全局序列时长表（调用方 [`crate::render::SeqClock::reset_at_phase_with_globals`]
    /// 的构造输入）。
    pub fn global_sequences(&self) -> &[u32] {
        self.geoset_alpha.global_sequences()
    }

    /// 刀10+E-0260 ②消费+E-0276 事实④组合升级：时刻 T（序列毫秒域）姿态
    /// 重写顶点缓冲——CPU 蒙皮走 **0x30 调色板路径**（FUN_6f0f1370 逐式
    /// 对局实体／旧组合层入口的动画推进：`t_ms`=序列内裸时间，骨架按
    /// `t_ms mod Skeleton::period_ms`（首个循环序列区间长）求值——**不在 E-0302
    /// 契约面**（对局实体路径承载，维持不改）。菜单背景／角层走
    /// [`Self::render_animated_in_sequence`]。
    ///
    /// 转录：骨架世界矩阵→逐几何集调色板带〔条目=**组成员逐分量等权
    /// 平均**——FUN_6f12e200 全分支定谳：1 员直拷/2 员 ×0.5/3 员
    /// ×0.3333333f32/≥4 员累加÷N〕→逐顶点 GNDX u8 直索引选条目→
    /// 行·(x,y,z)+平移；零加权）。UV/深度不参与。
    pub fn render_animated(&mut self, t_ms: f32) {
        // 旧承载的 GEOA 全局轨：按「帧内时间 mod GLBS 时长」取 time_g（与旧整轨骨架
        // 采样同一口径；菜单路径走累加钟，见 render_animated_in_sequence）。
        let frame_t = t_ms as i64;
        let globals: Vec<u32> = self
            .geoset_alpha
            .global_sequences()
            .iter()
            .map(|&dur| {
                if dur == 0 {
                    0
                } else {
                    frame_t.rem_euclid(i64::from(dur)) as u32
                }
            })
            .collect();
        self.animate(frame_t, None, &globals);
    }

    /// 菜单背景／角层路径的动画推进（E-0302 时钟契约＋第 57 轮落码契约 1／2／5／8）：
    /// `frame_ms`=SEQS[0] **帧内时间**（毫秒；由调用方 [`crate::render::SeqClock`] 按
    /// 循环真模回绕／非循环钳尾产出）；`global_times`＝该钟的逐全局序列累加钟
    /// time_g（[`crate::render::SeqClock::global_times`]）。骨架求值走
    /// [`crate::render::anima::Skeleton::evaluate_in_sequence`]（采样时刻＝「区间起点＋
    /// 帧内时间」绝对轴，恒在 SEQS[0] 内）；GEOA 门沿同一上下文采样。模型无 SEQS＝
    /// 退回 [`Self::render_animated`] 的旧承载。
    pub fn render_animated_in_sequence(&mut self, frame_ms: i64, global_times: &[u32]) {
        let eval_t = self
            .sequence_span()
            .map(|span| i64::from(span.start_ms) + frame_ms);
        self.animate(frame_ms, eval_t, global_times);
    }

    /// 活动序列（SEQS[0]，E-0302 事实①②③）的区间与循环位——调用方序列钟的
    /// 区间输入；模型无 SEQS=None。
    pub fn sequence_span(&self) -> Option<crate::render::SequenceSpan> {
        self.geoset_alpha.sequence_span(self.active_sequence)
    }

    /// 显式切换活动序列（E-0306 增补节消费刀，2026-12-01 M9；E-0307 事实⑦ 3 补齐，M10）：
    /// E-0302「装载不选⇒恒 SEQS[0]」的范围经 E-0306 增补节裁定收窄——**限背景模型**
    /// （其 SEQS[0] 恰为 Stand）；角层模型的序列由胶合代码按屏请求（事实⑧⑩
    /// ⑭⑮），活动序列＝请求队列头。GEOA 门、骨架采样键范围与逐全局序列钟
    /// 上下文全部沿 [`Self::active_sequence`] 取值，序列实际变化时立刻标记并全量重写
    /// `part_colors` 帧 alpha（不依赖下次时间变动，同 `frame_t` 或直接渲染即生效）。
    /// 越界序列号拒绝（保持原值——请求匹配只产合法媒体序列号，此支为防御）。
    pub fn set_active_sequence(&mut self, seq: usize) {
        if let Some(span) = self.geoset_alpha.sequence_span(seq) {
            if seq != self.active_sequence {
                self.active_sequence = seq;
                self.alpha_dirty = true;
                let (clamped, _) =
                    crate::render::anima_seqclock::wrap_core(span, self.anim_frame_ms, true);
                let eval_t = Some(i64::from(span.start_ms) + clamped);
                let globals = self.anim_globals.clone();
                self.sync_part_alphas(self.anim_frame_ms, eval_t, &globals);
            }
        }
    }

    /// 活动序列号（审计面；E-0306 M9 起＝请求队列头，背景恒 0）。
    pub fn active_sequence(&self) -> usize {
        self.active_sequence
    }

    /// 逐部件当前已上传至 `part_colors` 缓冲的帧 alpha 调制量（审计面，E-0307 事实⑦；
    /// 非菜单构造＝空片）。
    pub fn part_frame_alphas(&self) -> &[f32] {
        &self.uploaded_alpha
    }

    /// 逐部件同步 `part_colors` 帧 alpha 调制量（E-0307 事实⑦ 1–3）：
    /// 保留 E-0303 契约 8 KMTA `layer_bytes` 更新语义（采样器返 `None` ⇒ 沿留当前值），
    /// 脏门比较对象改为「当前算得的新值 != 已上传值 `uploaded_alpha[i]`」，并在 `alpha_dirty`
    /// 为真时强制全量重写（构造后首帧／`set_active_sequence` 实际换序），上传后同步回写缓存。
    fn sync_part_alphas(&mut self, frame_t: i64, eval_t: Option<i64>, globals: &[u32]) {
        if self.layer_bytes.is_empty() {
            return;
        }
        let layer_ctx = crate::render::anima::SeqTime {
            seq: self.active_sequence,
            t_abs: eval_t.unwrap_or(frame_t),
            global_durs: self.layer_anim.global_durs(),
            global_times: globals,
        };
        let force = self.alpha_dirty;
        for i in 0..self.layer_bytes.len() {
            let next = self
                .geoset_alpha
                .byte_at(i, self.active_sequence, frame_t, globals);
            if let Some(byte) = self.layer_anim.layer_alpha(i, &layer_ctx) {
                self.layer_bytes[i] = byte;
            }
            let alpha = frame_alpha(self.layer_bytes[i], next);
            if force || alpha.to_bits() != self.uploaded_alpha[i].to_bits() {
                self.queue
                    .write_buffer(&self.part_colors[i], 12, &alpha.to_le_bytes());
                self.uploaded_alpha[i] = alpha;
            }
        }
        self.alpha_dirty = false;
    }

    /// 动画钟落账＋蒙皮写回共体：`frame_t`=GEOA 门采样时刻（帧内时间域，毫秒）；
    /// `eval_t`=骨架求值时刻（Some=菜单路径「区间起点＋帧内时间」绝对轴，走
    /// E-0302 采样核；None=旧承载 `frame_t mod period_ms` 整轨采样）；`globals`＝
    /// 本帧逐全局序列累加钟。
    fn animate(&mut self, frame_t: i64, eval_t: Option<i64>, globals: &[u32]) {
        // E-0303 契约 10／11（菜单路径）：翻页轨每帧有效纹理号与逐部件 UV 纹理矩阵——不依赖
        // 骨架与绑定表，先于下方的无骨架提前返回。
        self.update_flipbook(frame_t, eval_t, globals);
        let uv_mats = self.frame_uv_matrices(frame_t, eval_t, globals);
        // 动画钟先行落账（无骨架/无绑定表模型同样按 GEOA 门控与帧 alpha 调制）。
        self.sync_part_alphas(frame_t, eval_t, globals);
        self.anim_frame_ms = frame_t;
        self.anim_globals = globals.to_vec();
        self.last_eval_t = eval_t;
        if !self.has_skeleton() {
            // E-0303 契约 11：无骨架／无绑定表模型仍写逐帧 UV 纹理矩阵（仅有纹理动画层时；
            // 位置＝绑定姿态原值）。E-0304：场景着色开启时每帧重写（灯使能／位置逐帧求值）。
            if uv_mats.iter().any(Option::is_some) || self.shading_on {
                let lights = self.frame_lights(None, eval_t.unwrap_or(frame_t) as f32);
                let lv = self.write_vertex_buffer(
                    &uv_mats,
                    |i| {
                        let v = self.bind_pose[i];
                        [v[0], v[1], v[2]]
                    },
                    |i| self.bind_normals[i],
                    &lights,
                );
                self.last_light = lv;
                self.last_frame_lights = lights;
            }
            return;
        }
        let sk = self.skeleton.as_ref().expect("has_skeleton ⇒ skeleton 在");
        let world = match eval_t {
            Some(t) => sk.evaluate_facing(
                &crate::render::anima::SeqTime {
                    seq: self.active_sequence,
                    t_abs: t,
                    global_durs: sk.global_sequences(),
                    global_times: globals,
                },
                &self.facing,
            ),
            None => {
                let period = sk.period_ms.max(1) as f32;
                sk.evaluate((frame_t as f32).rem_euclid(period))
            }
        };
        // 调色板带（逐消费几何集；逐组组合＝E-0276 事实④等权平均）：
        // - 菜单路径（`eval_t` 有值）：骨调色板 `L·T(−P)·W`（E-0302 第 57 轮落码契约 7＋第 59 轮修订契约 10——
        //   `L`＝节点旗标位 0x40 的修正，未置则 `L=I`；[`anima::Skeleton::bone_palette_band`]），世界矩阵已含
        //   枢轴差（契约 6）与看板臂（契约 9；2026-11-27 菜单第 58 轮刀③、2026-11-28 M2 刀③）。
        // - 旧承载（对局实体／旧组合层入口）：世界变换直乘（E-0265 ①）维持不动。
        // 2026-11-20 回滚的试验式 `T(p)·W·T(−p)`（`anima::pivot_compensate`）不是引擎式
        // （e0302.md 第 57 轮勘正候选；e0301.md 消费注记二「证伪锚」实为四元数 wxyz
        // 读法的指纹，不是对枢轴的否证）。
        let bone = eval_t.is_some();
        let palette: Vec<Vec<crate::render::anima::PaletteEntry>> = self
            .vertex_nodes
            .palette_members
            .iter()
            .map(|band| {
                if bone {
                    sk.bone_palette_band(band, &world, &self.facing)
                } else {
                    crate::render::anima::build_palette_band(band, &world)
                }
            })
            .collect();
        // E-0304：本帧灯对象（位置＝节点世界平移；使能＝可见度>0）。
        let lights = self.frame_lights(Some(&world), eval_t.unwrap_or(frame_t) as f32);
        let entry = |i: usize| -> Option<crate::render::anima::PaletteEntry> {
            self.vertex_nodes
                .geoset_of_vertex
                .get(i)
                .and_then(|&s| palette.get(s))
                .and_then(|band| {
                    self.vertex_nodes
                        .group_of_vertex
                        .get(i)
                        .and_then(|&g| band.get(g as usize))
                })
                .copied()
        };
        let lv = self.write_vertex_buffer(
            &uv_mats,
            |i| {
                let v = self.bind_pose[i];
                match entry(i) {
                    Some(e) => {
                        crate::render::anima::palette_transform_vertex(&e, [v[0], v[1], v[2]])
                    }
                    None => [v[0], v[1], v[2]],
                }
            },
            // 法线臂（FUN_6f0f1370 同矩阵免平移——E-0304 契约 3 输入；GL 缺省不归一化）。
            |i| match entry(i) {
                Some(e) => crate::render::anima::palette_transform_normal(&e, self.bind_normals[i]),
                None => self.bind_normals[i],
            },
            &lights,
        );
        self.last_light = lv;
        self.last_world = world;
        self.last_frame_lights = lights;
    }

    /// E-0304：本帧灯对象表（模型 LITE 灯：有骨架时位置＝节点世界平移 `world[节点]` 的平移列，否则沿用
    /// 绑定姿态枢轴；使能＝KLAV 可见度采样 `>0.0`，无轨恒使能）。非菜单构造＝空表。
    fn frame_lights(
        &self,
        world: Option<&[crate::render::anima::Xform]>,
        t: f32,
    ) -> Vec<EngineLight> {
        self.lights
            .iter()
            .map(|sl| {
                let node_pos = self
                    .skeleton
                    .as_ref()
                    .and_then(|sk| sk.index_of(&sl.node))
                    .and_then(|i| world.and_then(|w| w.get(i)))
                    .map(|m| [m[12], m[13], m[14]]);
                sl.frame_light(node_pos, t)
            })
            .collect()
    }

    /// E-0303 契约 11（菜单路径）：逐部件本帧 UV 纹理矩阵（`None`＝恒等）；模型无纹理动画层＝空表。
    fn frame_uv_matrices(
        &self,
        frame_t: i64,
        eval_t: Option<i64>,
        globals: &[u32],
    ) -> Vec<Option<crate::render::anima::TexAnimMat>> {
        if !self.layer_anim.has_texanim() {
            return Vec::new();
        }
        let ctx = crate::render::anima::SeqTime {
            seq: self.active_sequence,
            t_abs: eval_t.unwrap_or(frame_t),
            global_durs: self.layer_anim.global_durs(),
            global_times: globals,
        };
        (0..self.part_tex_slot.len())
            .map(|part| self.layer_anim.uv_matrix(part, &ctx))
            .collect()
    }

    /// 顶点缓冲写回（[`VERTEX_STRIDE`]＝36B 步长 {pos3,uv2,light4}）：位置＝`pos(i)`；UV＝该顶点所属部件本帧
    /// 纹理动画矩阵作用于绑定姿态 UV（E-0303 契约 11 作用式，float32），无矩阵＝绑定姿态 UV 原值；
    /// 灯项＝E-0304 契约 2/3（着色未开＝恒等 1——着色器按旗不读）：选灯 `min(上限,候选)`（选灯位置＝
    /// [`MODEL_ORIGIN`]）后逐顶点 `vertex_light_e0304(pos, normal)`。返回逐顶点灯项（审计面）。
    fn write_vertex_buffer(
        &self,
        uv_mats: &[Option<crate::render::anima::TexAnimMat>],
        pos: impl Fn(usize) -> [f32; 3],
        nrm: impl Fn(usize) -> [f32; 3],
        lights: &[EngineLight],
    ) -> Vec<[f32; 4]> {
        let selected = if self.shading_on {
            select_lights_e0304(lights, MODEL_ORIGIN, LIGHT_CAP_E0304)
        } else {
            Vec::new()
        };
        let mut bytes = Vec::with_capacity(self.bind_pose.len() * VERTEX_STRIDE as usize);
        let mut light_vals = Vec::with_capacity(self.bind_pose.len());
        for (i, v) in self.bind_pose.iter().enumerate() {
            let p = pos(i);
            let uv = self
                .part_of_vertex
                .get(i)
                .and_then(|&part| uv_mats.get(usize::from(part)))
                .and_then(|m| m.as_ref())
                .map_or([v[3], v[4]], |m| {
                    crate::render::anima::apply_texanim(m, [v[3], v[4]])
                });
            let light = if self.shading_on {
                vertex_light_e0304(p, nrm(i), &selected)
            } else {
                [1.0; 4]
            };
            light_vals.push(light);
            for f in [
                p[0], p[1], p[2], uv[0], uv[1], light[0], light[1], light[2], light[3],
            ] {
                bytes.extend_from_slice(&f.to_le_bytes());
            }
        }
        self.queue.write_buffer(&self.vertex_buffer, 0, &bytes);
        light_vals
    }

    pub fn has_skeleton(&self) -> bool {
        self.skeleton.is_some() && !self.vertex_nodes.node_of_vertex.is_empty()
    }

    /// 相机更新（E-0276 相机键轨消费·w30 刀8：KCTR/KTTR 逐帧采样后重写
    /// 全档 uniform 的 MVP+tone 对——alpha_ref 按档保持）。角层零相机模型
    /// 不经此面（固定相机工程承载维持）。**w46 消费刀+w51 勘正**：投影=
    /// [`bg_camera_mvp_e0295`]（原版 `FUN_6f0d31d0` 公式面〔E-0297⑤〕
    /// ×fov 单位域〔E-0297⑱：CAMS FieldOfView 位级浮点零换算〕×aspect
    /// 宽/高轴序〔E-0295 增补注记五勘误候选〕接线
    /// ——GL 式泛型 [`perspective`] 退役出此面）。
    pub fn set_camera(&mut self, camera: &SceneCamera) {
        self.camera_view = look_at_d3d_z_up(camera.eye, camera.at);
        self.camera_proj = ndc_z_unit_range(&perspective_e0295(
            camera.fov,
            800.0 / 600.0,
            camera.near,
            camera.far,
        ));
        let mvp = mat_mul(&self.camera_proj, &self.camera_view);
        self.set_view_proj(&mvp, camera.near, camera.far);
        if let Some(p2) = &mut self.particles2 {
            p2.sync_uniforms(self.camera_proj, self.fog, self.shading_on);
        }
    }

    /// 直给视图-投影（E-0233① 收口+E-0216④ 消费·w30 刀10：band 层正交
    /// 路）。**2026-12-01 E-0306 勘误落定（M9 消费刀已改述）**：角层坐标域
    /// ＝屏矩形 UI 域 x∈[0,0.8]、y∈[0,0.6]（旧注「authored 于 x/y∈[0,1]
    /// 归一化屏幕域」作废——E-0306 事实②字节面）；z 行＝引擎帧站投影
    /// （`ortho_e0233(0,0.8,0,0.6, 500, −500)` 的 m10/m14 与帧站逐值相同，
    /// NDC z=−z/500、模型 z 越大越近——E-0304 增补六 事实㊳；合成站
    /// `ortho(…,0,500)` 被帧站覆盖，不是三层帧的最终变换）。消费方=
    /// menuflow/window.rs 角层支（经 [`ndc_z_unit_range`] 适配 wgpu 裁剪体）。
    /// tone_near/tone_far=uniform 布局兼容参数（E-0274③
    /// 调制消费刀后片元不再消费——布局与写侧 ABI 保持，缺省恒等承载
    /// 见 fs 注释）。
    pub fn set_view_proj(&mut self, mvp: &Mat4, tone_near: f32, tone_far: f32) {
        self.mvp = *mvp;
        for (i, (state, _)) in self.pipelines.iter().enumerate() {
            let udata = uniform_bytes(
                mvp,
                tone_near,
                tone_far,
                state.alpha_ref(),
                self.fog.as_ref(),
            );
            self.queue.write_buffer(&self.mode_uniforms[i], 0, &udata);
        }
        self.tone_near = tone_near;
        self.tone_far = tone_far;
    }

    /// E-0304 增补四契约 v4：开启菜单模型批光照＋雾——**只给主菜单背景渲染器**（角层带正交路与对局
    /// 实体路径的光照／雾面未证，维持现行承载）。`fog`＝`UI\MiscData.txt` `[MenuZFog]` 第
    /// `[0x6fb592f0]` 组（`SceneFog::from_miscdata`；`None`＝有灯无雾）。
    ///
    /// 调用即：逐部件旗标按渲染态记录改写（bit0 光照／bit1 雾——加色件与 Unfogged 件关雾）、各档 uniform
    /// 的雾四元重写、顶点灯项按当前姿态（绑定姿态）整带重写；此后每帧 `render_animated*` 随蒙皮重算
    /// （灯位＝节点世界平移、使能＝可见度>0）。灯表取自菜单构造 `ModelMesh::lights`（模型无 LITE ⇒ 无灯
    /// ⇒ 受光面全黑——与引擎「无灯＋光照模型环境光恒黑」一致）。
    pub fn set_scene_shading(&mut self, fog: Option<SceneFog>) {
        self.fog = fog;
        self.shading_on = true;
        for (i, mat) in self.part_mats.iter().enumerate() {
            let flags = part_shading_flags(mat, true, fog.is_some());
            let mut bytes = Vec::with_capacity(16);
            for v in flags {
                bytes.extend_from_slice(&v.to_le_bytes());
            }
            self.queue.write_buffer(&self.part_colors[i], 16, &bytes);
        }
        for (i, (state, _)) in self.pipelines.iter().enumerate() {
            let udata = uniform_bytes(
                &self.mvp,
                self.tone_near,
                self.tone_far,
                state.alpha_ref(),
                fog.as_ref(),
            );
            self.queue.write_buffer(&self.mode_uniforms[i], 0, &udata);
        }
        let lights = self.frame_lights(None, 0.0);
        let lv = self.write_vertex_buffer(
            &[],
            |i| {
                let v = self.bind_pose[i];
                [v[0], v[1], v[2]]
            },
            |i| self.bind_normals[i],
            &lights,
        );
        self.last_light = lv;
        self.last_frame_lights = lights;
        if let Some(p2) = &mut self.particles2 {
            p2.sync_uniforms(self.camera_proj, self.fog, self.shading_on);
        }
    }

    /// 挂载 PRE2 粒子系统（E-0322 C4：与模型几何集共享深度缓冲、同 pass 尾段绘制）。
    pub fn attach_particles2(
        &mut self,
        system: crate::render::particle2::Particle2System,
        textures: &[TexturePayload],
    ) {
        if system.is_empty() {
            self.particles2 = None;
            return;
        }
        self.particles2 = Some(crate::render::particle2::Particle2Gpu::new(
            &self.device,
            &self.queue,
            self.format,
            system,
            textures,
            self.camera_proj,
            self.fog,
            self.shading_on,
        ));
    }

    /// 步进挂载的 PRE2 粒子系统（CPU 模拟）并立即重建上传本帧视空间网格到 GPU。
    pub fn step_particles2(&mut self, dt_secs: f32) {
        self.step_particles2_cpu(dt_secs);
        self.upload_particles2();
    }

    /// 仅执行 CPU 步进（预热环用，末帧再统一调用 [`Self::upload_particles2`] 上传 GPU）。
    pub fn step_particles2_cpu(&mut self, dt_secs: f32) {
        let Some(p2) = &mut self.particles2 else {
            return;
        };
        let sk = self.skeleton.as_ref();
        let world = &self.last_world;
        let t_abs = self.last_eval_t.unwrap_or(self.anim_frame_ms);
        let global_durs = p2.system.global_durs.clone();
        let seq_time = self.last_eval_t.map(|t| crate::render::anima::SeqTime {
            seq: self.active_sequence,
            t_abs: t,
            global_durs: &global_durs,
            global_times: &self.anim_globals,
        });
        let node_world = |obj_id: u32| -> Option<crate::render::anima::Xform> {
            let sk = sk?;
            let idx = sk.band_ids().binary_search(&obj_id).ok()?;
            world.get(idx).copied()
        };
        p2.system
            .step_all(dt_secs, t_abs as f32, seq_time.as_ref(), node_world);
    }

    /// 将当前存活粒子网格上传到 GPU 缓冲（须在相机更新与步进之后调用）。
    pub fn upload_particles2(&mut self) {
        if let Some(p2) = &mut self.particles2 {
            p2.upload_frame(&self.camera_view, &self.last_frame_lights);
        }
    }

    /// 审计面：挂载的 PRE2 粒子系统引用。
    pub fn particles2(&self) -> Option<&crate::render::particle2::Particle2System> {
        self.particles2.as_ref().map(|g| &g.system)
    }

    /// 审计面：当前帧待绘制的 PRE2 粒子批数。
    pub fn particles2_batch_count(&self) -> usize {
        self.particles2
            .as_ref()
            .map_or(0, |g| g.active_batch_count())
    }

    /// 对挂载的 PRE2 粒子系统施加全局密度档（E-0326 未决② 消费：角层模型与
    /// 对局单位模型共用 `Model3dRenderer`，本方法覆盖两条渲染路径）。
    ///
    /// 缺省未应用偏好态=发射器 `density_scale=1.0f`
    /// （[`crate::prefs::PARTICLE_DENSITY_UNAPPLIED_INIT`]）——**未挂载/未调用
    /// pref 时零改动**，既有菜单像素回归不受影响。`pref_val`=Options `Particles`
    /// （`0→0.25f/1→0.50f/2→0.90f/_→1.0f`，E-0326 增补一 事实⑥）。
    /// 返回施加后的密度系数；未挂载 PRE2 返 `None`。
    ///
    /// **严禁**对 `render::ribbon`（RIBB）施加密度缩放（E-0326 增补一 事实⑦：
    /// `CRibbonEmitter` 对 `0x6f199e10`/`0x6fb689ec` 零引用）。
    pub fn apply_particles_pref(&mut self, pref_val: i32) -> Option<f32> {
        self.particles2
            .as_mut()
            .map(|g| g.system.apply_particles_pref(pref_val))
    }

    /// 显式设密度系数（`FUN_6f19a2c0` `[0.0,1.0]` 守卫；越界=none 态不改）。
    /// 未挂载 PRE2 → `None`；越界 → `Some(false)`；成功 → `Some(true)`。
    pub fn set_particles_density_scale(&mut self, val: f32) -> Option<bool> {
        self.particles2
            .as_mut()
            .map(|g| g.system.set_density_scale(val))
    }

    /// 审计面：挂载 PRE2 当前密度系数（未挂载=None；与 E-0326 缺省 1.0f 对合）。
    pub fn particles2_density_scale(&self) -> Option<f32> {
        self.particles2
            .as_ref()
            .and_then(|g| g.system.emitters.first().map(|e| e.density_scale))
    }

    /// 场景着色开关（审计面；E-0304）。
    pub fn scene_shading_on(&self) -> bool {
        self.shading_on
    }

    /// 场景雾（审计面；E-0304——`None`＝未开或无雾）。
    pub fn scene_fog(&self) -> Option<SceneFog> {
        self.fog
    }

    /// 最近一次写入顶点缓冲的逐顶点灯项（审计面；E-0304——着色未开时为空）。
    pub fn last_vertex_lights(&self) -> &[[f32; 4]] {
        &self.last_light
    }

    /// 逐部件着色旗标四元（审计面：`x=Unshaded／y=光照开／z=雾开`，与 `PartMat.flags` 同值）。
    pub fn part_shading_flags(&self) -> Vec<[f32; 4]> {
        self.part_mats
            .iter()
            .map(|m| part_shading_flags(m, self.shading_on, self.fog.is_some()))
            .collect()
    }

    /// 画进已给编码器（自开 pass；深度附着=调用方持有跨帧深度纹理视图；
    /// 部件序绘制=逐部件换绑+draw_indexed；绘制序＝登记序，或
    /// [`Self::set_queue_bands`] 开启时逐趟带件（带内按 TEXS 下标升序）先于距离带件）。**GEOA 绘制门**：帧字节=0 的
    /// 部件（活动序列+动画钟下 KGAO alpha 为 0）不进绘制集——
    /// [`crate::render::geoset_anim`]（菜单台账第 44 轮：角层模型把各屏幕
    /// 面板装在一件模型里靠可见度轨分屏显示，旧路径全量叠画致天空被压暗）。
    pub fn render(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        depth: &wgpu::TextureView,
    ) {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("war3-model3d-pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
                depth_slice: None,
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        let part_filter = self.diag_part_filter();
        // GEOA 绘制门（E-0274 ③④：帧字节≠0 才画）——逐部件按活动序列+
        // 动画钟求值；字节 0 的部件整体跳过（不进绘制集）。
        let mut skip: Vec<bool> = (0..self.part_ranges.len())
            .map(|i| {
                !self.geoset_alpha.visible(
                    i,
                    self.active_sequence,
                    self.anim_frame_ms,
                    &self.anim_globals,
                )
            })
            .collect();
        if let Some(f) = part_filter.as_ref() {
            for (i, s) in skip.iter_mut().enumerate() {
                if !f.contains(&i) {
                    *s = true;
                }
            }
        }
        // 绘制序（E-0303 事实⑲＋第 56 轮契约 9＋E-0291 事实①；2026-11-28 M2 追刀⑥／⑦）：开关开＝先逐趟带件
        // （设备混合档 <2，带内按 TEXS 下标升序——E-0274 事实④比较器主键的文件域代理）后距离带件（≥2）；
        // 关＝登记序（角层／对局承载不变）。
        let order = if self.queue_bands {
            crate::render::drawpass::draw_order_bands_sorted(
                &self.part_modes,
                &skip,
                &self.part_tex_ids,
            )
        } else {
            crate::render::drawpass::draw_order_bands(&self.part_modes, &skip, false)
        };
        for i in order {
            pass.set_pipeline(&self.pipelines[self.part_pipelines[i]].1);
            pass.set_bind_group(0, &self.part_binds[i], &[0]);
            let range = self.part_ranges[i];
            pass.draw_indexed(range.0..range.1, 0, 0..1);
        }
        // E-0322 C4：PRE2 粒子在几何集之后同 pass 绘制，共享本模型深度缓冲。
        if let Some(p2) = &self.particles2 {
            if std::env::var_os("WAR3_NO_PARTICLES").is_none() {
                p2.draw(&mut pass);
            }
        }
    }

    /// 工程诊断钩子（环境变量，缺省全画=产品路径零影响）：按渲染器身份
    /// （部件数：18=菜单背景 `_exp`/79=TopLeft 角层/57=TopRight 角层）读取
    /// `WAR3_EXP_PART`/`WAR3_EXP_PART_TL`/`WAR3_EXP_PART_TR`——值为逗号分隔
    /// 部件下标白名单；`!a,b,…`=黑名单（其余全画）；空值=历史固定集
    /// {14,16,17}（E-0301 消费注记二穹顶实验兼容）。**身份门=E-0301 坑实录**
    /// （钩子设在本共用体、角层渲染器同函数——无门时部件二分被角层连带
    /// 污染）。只过滤发射，不改任何契约值。
    fn diag_part_filter(&self) -> Option<std::collections::HashSet<usize>> {
        let n = self.part_ranges.len();
        let key = match n {
            18 => "WAR3_EXP_PART",
            79 => "WAR3_EXP_PART_TL",
            57 => "WAR3_EXP_PART_TR",
            _ => return None,
        };
        let spec = std::env::var(key).ok()?;
        let set = |items: &[usize]| {
            items
                .iter()
                .copied()
                .collect::<std::collections::HashSet<usize>>()
        };
        if let Some(list) = spec.strip_prefix('!') {
            let excl = set(&list
                .split(',')
                .filter_map(|s| s.trim().parse().ok())
                .collect::<Vec<_>>());
            return Some((0..n).filter(|i| !excl.contains(i)).collect());
        }
        if spec.trim().is_empty() {
            return Some(set(&[14, 16, 17]));
        }
        Some(set(&spec
            .split(',')
            .filter_map(|s| s.trim().parse().ok())
            .collect::<Vec<_>>()))
    }

    /// 场景多实例绘制·uniform 段写入（pass 前——`queue.write_buffer` 序
    /// 先于提交执行；2026-11-18 场景实体驱动链刀）。
    ///
    /// 每实例一段（步长 [`INSTANCE_UNIFORM_STRIDE`]）：段内 112B 有效负载（[`UNIFORM_BYTES`]）
    /// =MVP（`view_proj×world`——[`mat_mul`] 同式组合）+tone 双 float+垫。
    /// 容量不足→实例缓冲与部件实例 bind group 重建（增长=需求与容量×2
    /// 取大）。
    pub fn write_instance_uniforms(&mut self, view_proj: &Mat4, worlds: &[Mat4]) {
        if worlds.is_empty() {
            return;
        }
        if worlds.len() > self.instance_capacity {
            let cap = worlds.len().max(self.instance_capacity * 2).max(16);
            let buf = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("war3-model3d-inst-ub"),
                size: INSTANCE_UNIFORM_STRIDE * cap as u64,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let samplers = &self.samplers;
            self.instance_binds = self
                .part_tex_views
                .iter()
                .zip(&self.part_tex_wrap)
                .zip(&self.part_colors)
                .map(|((view, &wrap), color)| {
                    self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                        label: Some("war3-model3d-inst-bg"),
                        layout: &self.bgl,
                        entries: &[
                            wgpu::BindGroupEntry {
                                binding: 0,
                                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                                    buffer: &buf,
                                    offset: 0,
                                    size: Some(
                                        std::num::NonZero::new(UNIFORM_BYTES as u64)
                                            .expect("uniform 段有效负载"),
                                    ),
                                }),
                            },
                            wgpu::BindGroupEntry {
                                binding: 1,
                                resource: wgpu::BindingResource::TextureView(view),
                            },
                            wgpu::BindGroupEntry {
                                binding: 2,
                                resource: wgpu::BindingResource::Sampler(
                                    &samplers[(wrap & 3) as usize],
                                ),
                            },
                            wgpu::BindGroupEntry {
                                binding: 3,
                                resource: color.as_entire_binding(),
                            },
                        ],
                    })
                })
                .collect();
            self.instance_uniforms = buf;
            self.instance_capacity = cap;
        }
        let mut bytes = Vec::with_capacity(worlds.len() * INSTANCE_UNIFORM_STRIDE as usize);
        for world in worlds {
            let mvp = mat_mul(view_proj, world);
            // 段内 alpha_ref=0.0 承载（多实例段无逐部件位——alpha 测试在
            // 实例路=近似恒过〔仅 a==0 丢弃〕；逐部件 alpha_ref=实例段
            // 扩展面沿留注记）。雾四元＝渲染器当前雾（E-0304；实例路构造缺省无雾）。
            let seg = uniform_bytes(&mvp, self.tone_near, self.tone_far, 0.0, self.fog.as_ref());
            bytes.extend_from_slice(&seg);
            bytes.resize(
                bytes.len() + (INSTANCE_UNIFORM_STRIDE as usize - UNIFORM_BYTES),
                0,
            );
        }
        self.queue.write_buffer(&self.instance_uniforms, 0, &bytes);
    }

    /// 场景多实例绘制·pass 内发射（调用方持 pass——**跨渲染器单 pass**
    /// 保实例间深度交互；`count`=已写入段数，逐部件×逐实例 dynamic
    /// offset 绑定+单实例 draw）。
    pub fn draw_instances<'p>(&self, pass: &mut wgpu::RenderPass<'p>, count: usize) {
        if count == 0 || self.instance_binds.is_empty() {
            return;
        }
        pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
        pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        for ((range, bind), &pipeline) in self
            .part_ranges
            .iter()
            .zip(&self.instance_binds)
            .zip(&self.part_pipelines)
        {
            pass.set_pipeline(&self.pipelines[pipeline].1);
            for i in 0..count as u32 {
                pass.set_bind_group(0, bind, &[(i * INSTANCE_UNIFORM_STRIDE as u32)]);
                pass.draw_indexed(range.0..range.1, 0, i..i + 1);
            }
        }
    }

    /// 构造相机视角的单模型 MVP（=构造期 uniforms 同式——单/多实例组合
    /// 同源；宽高比 800/600 与构造面一致）。
    pub fn view_proj_of(camera: &SceneCamera) -> Mat4 {
        mat_mul(
            &perspective(camera.fov, 800.0 / 600.0, camera.near, camera.far),
            &look_at_z_up(camera.eye, camera.at),
        )
    }
}

/// 实例 uniform 段步长（256B 对齐——uniform dynamic offset 绑定粒度）。
const INSTANCE_UNIFORM_STRIDE: u64 = 256;

fn make_buffer(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    label: &str,
    usage: wgpu::BufferUsages,
    data: &[u8],
) -> wgpu::Buffer {
    let buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: data.len().max(1) as u64,
        usage,
        mapped_at_creation: false,
    });
    if !data.is_empty() {
        queue.write_buffer(&buf, 0, data);
    }
    buf
}

impl Model3dRenderer {
    #[allow(dead_code)]
    pub fn layout(&self) -> &wgpu::BindGroupLayout {
        &self.bgl
    }

    /// 管线目标格式（frame3d 组合层格式前置检）。
    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    /// 部件数（空模型判据之一）。
    pub fn part_count(&self) -> usize {
        self.part_texture_slots.len()
    }

    /// 与部件同序的设备混合档。
    pub fn part_blend_modes(&self) -> &[u32] {
        &self.part_modes
    }

    /// 已建混合档管线档集（去重序——结构审计面）。
    pub fn pipeline_modes(&self) -> Vec<u32> {
        let mut modes = Vec::new();
        for (state, _) in &self.pipelines {
            if !modes.contains(&state.mode) {
                modes.push(state.mode);
            }
        }
        modes
    }

    /// GEOA 可见度表（审计面；部件序同 `part_blend_modes`）。
    pub fn geoset_alpha_table(&self) -> &crate::render::geoset_anim::GeosetAlphaTable {
        &self.geoset_alpha
    }

    /// 当前动画钟下被 GEOA 门挡掉的部件下标表（审计面；活动序列=SEQS[0]）。
    pub fn geoset_hidden_parts(&self) -> Vec<usize> {
        self.geoset_alpha
            .hidden_parts(self.active_sequence, self.anim_frame_ms, &self.anim_globals)
    }

    /// 部件纹理槽表（Some(s) 须 s < [`Self::texture_payload_count`]——
    /// frame3d 缺纹理前置检；None=灰部件合法缺席）。
    pub fn part_texture_slots(&self) -> &[Option<usize>] {
        &self.part_texture_slots
    }

    /// 构造时纹理载荷数。
    pub fn texture_payload_count(&self) -> usize {
        self.texture_count
    }

    /// 顶点总数（空模型判据）。
    pub fn draw_vertex_count(&self) -> usize {
        self.vertex_total
    }

    /// 索引总数（空模型判据）。
    pub fn draw_index_count(&self) -> u32 {
        self.index_total
    }

    /// 蒙皮调色板带数=消费几何集数（E-0260 ② 结构化统计面；真档锚
    /// MainMenu3d=33/HeroArchMage=3）。
    pub fn palette_band_count(&self) -> usize {
        self.vertex_nodes.palette_members.len()
    }

    /// 蒙皮调色板条目总数=Σ逐几何集组数（E-0260 ② 结构化统计面；真档锚
    /// MainMenu3d=529/HeroArchMage=92）。
    pub fn palette_entry_total(&self) -> usize {
        self.vertex_nodes.palette_members.iter().map(Vec::len).sum()
    }

    /// 多骨组顶点计数（E-0276 事实④等权平均组合的审计面透传；真档锚
    /// MainMenu3d=910/HeroArchMage=274）。
    pub fn multi_group_vertices(&self) -> usize {
        self.vertex_nodes.multi_group_vertices
    }
}
