//! 菜单模型批光照＋雾（E-0304 增补四契约 v4 消费；2026-11-29 写码窗）。
//!
//! 证据源（`docs/evidence/e0304.md` 事实①–㉘、摘要 `evidence/summaries/e0304-model-light-chain.txt` R–U 段、
//! 运行期实验档 `evidence/experiments/e0304-rt-menu-lights-fog.md`）：
//!
//! - **引擎灯对象 CGxuLight**（事实①）与 **LITE→灯创建体 `FUN_6f13d9c0`**（事实⑧）：类型 Omni（0）⇒ 点光；
//!   漫反射字节＝`int(节点色×255)` 按 B,G,R 存、`+0x20`＝强度原值；环境色字节／强度同理；逐帧步
//!   `FUN_6f77f2d0`：`使能＝(可见度采样>0.0)`（无轨缺省 1.0）、点光位置＝节点世界平移。
//! - **选灯 `FUN_6f0cc650`**（事实③㉓）：权重＝`强度/(1+d·线性+d²·二次)+环境强度`（方向光支＝强度+环境强度）；
//!   堆为 1 基、下标 0 占位 ⇒ 稳态上传 `n=min(上限, 候选)`；方向光在前、点光权重降序；位置恰为 (0,0,1) 的点光
//!   跳过不参选。选灯位置＝模型实例世界原点（事实⑰：对象记录枢轴恒零）。
//! - **衰减对**（事实⑤）：线性 0／二次 0.0005——设备初始化一次性设置站 `0x6f027f9b`；上限静态初值 8。
//! - **雾**（事实㉔㉗）：槽 36 设置器→同步→回放，`glFogf` 实参定名 `+0x378`=起点／`+0x37c`=终点／`+0x380`=密度；
//!   场景雾类 `CFog` 装载器 `FUN_6f2c2d10` 读 `UI\MiscData.txt` 节 `MenuZFog` 元组第 `[0x6fb592f0]` 项
//!   （标量 int 读原语 `FUN_6f02a380`／浮点 `FUN_6f02a2f0`、色 `FUN_6f02a260`＝自下标 `4×组` 起 4 个 int）；
//!   `[DefaultZFog]`＝设备缺省（设备初始化 `0x6f028254` 施加）。
//! - **运行期**（事实㉘）：主菜单模型批五盏 Omni 全上传、记录 0x0/0x10（光照开、雾开）、线性雾起 0 终 7000
//!   色 (178,178,204)＝`[MenuZFog]` 第 2 组；加色件／Unfogged 件记录带 bit1（雾关，E-0303 事实⑭旗式）。
//! - **GL 语义**（OpenGL 1.2.1 规范原文，e0304.md 契约 v4 第 3/5 条出处）：§2.13.1
//!   `c_pri＝e_cm＋a_cm⊗a_cs＋Σ att_i·spot_i·[a_cm⊗a_cli＋(n·VP_pl_i)·d_cm⊗d_cli]`、
//!   `att_i＝1/(k0＋k1·|VP_pl_i|＋k2·|VP_pl_i|²)`、「The value of A produced by lighting is the alpha value
//!   associated with d_cm」；§2.13.7「After lighting … all components of both primary and secondary colors are
//!   clamped to the range [0,1]」；§3.10 雾混 post-texturing 色、「A value is not changed by fog blending」、
//!   `f＝(e−z)/(e−s)`（线性）并钳 [0,1]。
//!
//! **边界**：`GL_LIGHT_MODEL_AMBIENT` 恒黑（事实㉔）故无场景环境项；材质环境色＝漫反射色＝趟色（A&D 同设，
//! E-0303）；镜面项 0（`GL_SPECULAR` 未设＝缺省 0）；雾因子按片元、`z`＝视空间深度（规范允许逐顶点求——
//! 驱动相关未决⑩，验收读数复核）；LITE 无环境四元（v<700 语料未取）时环境项按 0 承载。

use crate::model::{KeyTrackF32, LightNode, MdlxModel};
use crate::render::anima::sample_track;

/// 衰减对·线性系数（事实⑤：设备初始化 `0x6f027f9b` 一次性设 0；`GL_LINEAR_ATTENUATION 0x1208`）。
pub const ATTEN_LINEAR_E0304: f32 = 0.0;
/// 衰减对·二次系数（事实⑤：`0x3a03126f`＝0.0005；`GL_QUADRATIC_ATTENUATION 0x1209`）。
pub const ATTEN_QUADRATIC_E0304: f32 = 0.0005;
/// 设备灯槽环上限静态初值（事实③：`[0x6fb6653c]`=8，设置分派体可改 1/4/8）。
pub const LIGHT_CAP_E0304: usize = 8;

pub(crate) mod gpu;

/// 灯类型（引擎灯对象 `+4`：0＝方向光，非 0＝点光；LITE `light_type==0`（Omni）⇒ 点光）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightKind {
    Directional,
    Point,
}

/// 引擎灯对象 CGxuLight 的值域（事实①布局；颜色按 GL `glLightfv` 实参序 R,G,B 存、字节/255 归一）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EngineLight {
    /// `+0` 使能。
    pub enabled: bool,
    /// `+4` 类型。
    pub kind: LightKind,
    /// `+8..+0x10`：点光＝世界位置；方向光＝方向（引擎回放取负归一后发 `GL_POSITION`）。
    pub pos: [f32; 3],
    /// `+0x18..+0x1a` 漫反射色字节/255。
    pub diffuse: [f32; 3],
    /// `+0x20` 漫反射强度（浮点原值，不钳）。
    pub diffuse_scale: f32,
    /// `+0x14..+0x16` 环境色字节/255。
    pub ambient: [f32; 3],
    /// `+0x1c` 环境强度。
    pub ambient_scale: f32,
}

/// 字节量化（事实⑧：`int(节点色 × 255)`，`cvttss2si` 截断）。
fn byte255(c: f32) -> f32 {
    f32::from((c * 255.0) as u8) / 255.0
}

impl EngineLight {
    /// LITE 记录 → 灯对象值域（事实⑧创建体＋逐帧步的静态形）。`world_pos`＝节点世界平移（＝枢轴，实例矩阵
    /// 恒等时）；`visible`＝本帧可见度采样 `>0.0`。
    pub fn from_lite(light: &LightNode, world_pos: [f32; 3], visible: bool) -> Self {
        let [r, g, b, intensity] = [
            light.floats[2],
            light.floats[3],
            light.floats[4],
            light.floats[5],
        ];
        let (ambient, ambient_scale) = match light.ambient {
            Some([ar, ag, ab, ai]) => ([byte255(ar), byte255(ag), byte255(ab)], ai),
            None => ([0.0; 3], 0.0),
        };
        Self {
            enabled: visible,
            kind: if light.light_type == 0 {
                LightKind::Point
            } else {
                LightKind::Directional
            },
            pos: world_pos,
            diffuse: [byte255(r), byte255(g), byte255(b)],
            diffuse_scale: intensity,
            ambient,
            ambient_scale,
        }
    }

    /// 选灯权重（事实③）：禁用灯与「位置恰为 (0,0,1) 的点光」不参选（`None`）。
    pub fn weight(&self, origin: [f32; 3]) -> Option<f32> {
        if !self.enabled {
            return None;
        }
        match self.kind {
            LightKind::Directional => Some(self.diffuse_scale + self.ambient_scale),
            LightKind::Point if self.pos == [0.0, 0.0, 1.0] => None,
            LightKind::Point => {
                let d = dist(self.pos, origin);
                Some(
                    self.diffuse_scale
                        / (1.0 + d * ATTEN_LINEAR_E0304 + d * d * ATTEN_QUADRATIC_E0304)
                        + self.ambient_scale,
                )
            }
        }
    }
}

/// `att = 1/(k0 + k1·d + k2·d²)`（k0＝`GL_CONSTANT_ATTENUATION` 缺省 1.0，引擎不设）。
pub fn attenuation_e0304(d: f32) -> f32 {
    1.0 / (1.0 + d * ATTEN_LINEAR_E0304 + d * d * ATTEN_QUADRATIC_E0304)
}

fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
}

/// 稳态上传灯数（事实㉓：`n = min(cap, 候选数)`——堆下标 0 为占位槽）。
pub fn upload_count_e0304(candidates: usize, cap: usize) -> usize {
    candidates.min(cap)
}

/// 选灯（事实③㉓）：使能且非原位点光参选；候选 ≤ 上限全量上传（登记序）；超上限取方向光在前、点光权重降序的
/// 前 `cap` 盏（同值后入先出＝稳定序）。`origin`＝选灯位置（模型实例世界原点）。
pub fn select_lights_e0304(
    lights: &[EngineLight],
    origin: [f32; 3],
    cap: usize,
) -> Vec<EngineLight> {
    let mut picked: Vec<(usize, f32)> = lights
        .iter()
        .enumerate()
        .filter_map(|(i, l)| l.weight(origin).map(|w| (i, w)))
        .collect();
    // 键：(方向光 0／点光 1, 权重降序)——取堆序（方向光在前、点光权重降序）；同值后入先出（下标降序）。
    picked.sort_by(|&(ia, wa), &(ib, wb)| {
        let kind = usize::from(lights[ia].kind == LightKind::Point)
            .cmp(&usize::from(lights[ib].kind == LightKind::Point));
        let weight = wb.partial_cmp(&wa).unwrap_or(std::cmp::Ordering::Equal);
        kind.then(weight).then(ib.cmp(&ia))
    });
    picked.truncate(cap);
    picked.into_iter().map(|(i, _)| lights[i]).collect()
}

/// 逐顶点灯项（GL 1.2.1 §2.13.1 光照式的灯侧和；材质项在片元侧乘）：
/// `rgb = Σ_i att_i·[amb_i·ambScale_i + (n·l_i)+·dif_i·difScale_i]`、
/// `a   = 1.0`（E-0304 2026-12-02 勘误增补：GL 1.2.1 §2.13.1「The value of A produced by lighting
/// is the alpha value associated with d_cm」——光照不改 alpha，灯侧乘子恒 1.0）。
/// 场景环境项（`GL_LIGHT_MODEL_AMBIENT`）恒黑，不在式内。
pub fn vertex_light_e0304(pos: [f32; 3], normal: [f32; 3], lights: &[EngineLight]) -> [f32; 4] {
    let mut out = [0.0f32, 0.0, 0.0, 1.0];
    for l in lights {
        if !l.enabled {
            continue;
        }
        let (to_light, att) = match l.kind {
            LightKind::Directional => {
                // 方向光：引擎发 `GL_POSITION=(−x,−y,−z,0)` 归一——指向灯的方向＝−方向。
                let len = (l.pos[0] * l.pos[0] + l.pos[1] * l.pos[1] + l.pos[2] * l.pos[2]).sqrt();
                if len == 0.0 {
                    continue;
                }
                ([-l.pos[0] / len, -l.pos[1] / len, -l.pos[2] / len], 1.0)
            }
            LightKind::Point => {
                let d = [l.pos[0] - pos[0], l.pos[1] - pos[1], l.pos[2] - pos[2]];
                let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                if len == 0.0 {
                    continue;
                }
                ([d[0] / len, d[1] / len, d[2] / len], attenuation_e0304(len))
            }
        };
        let ndl =
            (normal[0] * to_light[0] + normal[1] * to_light[1] + normal[2] * to_light[2]).max(0.0);
        for (o, (amb, dif)) in out.iter_mut().zip(l.ambient.iter().zip(&l.diffuse)) {
            *o += att * (amb * l.ambient_scale + ndl * dif * l.diffuse_scale);
        }
    }
    out
}

/// 片元合成（契约 3/4/5＋2026-12-02 GL 1.2.1 §2.13.1 勘误；着色器 `fs` 的 CPU 侧镜像，测试逐值对拍源）。
///
/// 施加序：灯项 RGB×材质 A&D RGB、alpha 严格取 `mat_a`（Unshaded＝仅 EMISSION）→ 含 alpha 钳 [0,1]（§2.13.7）→
/// 纹理 MODULATE 再钳 → 雾只混 RGB（§3.10）→ 返回（alpha 测试／混合在其后，E-0233/E-0234 域）。
/// `lighting=false`（记录 bit0 置）＝灯项恒等（现行承载：光照关件不受本契约面）。
#[allow(clippy::too_many_arguments)]
pub fn compose_fragment_e0304(
    light: [f32; 4],
    base_rgb: [f32; 3],
    mat_a: f32,
    emission: bool,
    lighting: bool,
    fog: Option<(&SceneFog, f32)>,
    texel: [f32; 4],
) -> [f32; 4] {
    let lv = if lighting { light } else { [1.0; 4] };
    let clamp01 = |v: f32| v.clamp(0.0, 1.0);
    let mut lit = [
        lv[0] * base_rgb[0],
        lv[1] * base_rgb[1],
        lv[2] * base_rgb[2],
        mat_a,
    ];
    if emission {
        lit = [base_rgb[0], base_rgb[1], base_rgb[2], mat_a];
    }
    let mut rgb = [
        clamp01(texel[0] * clamp01(lit[0])),
        clamp01(texel[1] * clamp01(lit[1])),
        clamp01(texel[2] * clamp01(lit[2])),
    ];
    if let Some((fog, z)) = fog {
        let f = fog.factor(z);
        for (c, fc) in rgb.iter_mut().zip(fog.color) {
            *c = clamp01(f * *c + (1.0 - f) * fc);
        }
    }
    [rgb[0], rgb[1], rgb[2], clamp01(texel[3] * clamp01(lit[3]))]
}

/// 场景雾五字段（CFog 五态槽：kind0 色／kind1 模式／kind2 密度／kind3 起点／kind4 终点；事实㉗）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SceneFog {
    /// 模式（0＝线性 `GL_LINEAR`、1＝`GL_EXP`、2＝`GL_EXP2`；表 `DAT_6fb66c60`）。
    pub mode: u32,
    pub start: f32,
    pub end: f32,
    pub density: f32,
    /// 色 RGB（文件序 A,R,G,B → 取 R,G,B/255；引擎 dword＝`A<<24|R<<16|G<<8|B`）。
    pub color: [f32; 3],
}

/// Shared fixed-function fog calculation used by world terrain and splat shaders.
pub(crate) const SCENE_FOG_WGSL: &str = r#"
fn fog_rgb(rgb: vec3f, color: vec3f, params: vec4f, depth: f32) -> vec3f {
    var factor = 1.0;
    if (params.w < 0.5) {
        let span = params.y - params.x;
        if (span != 0.0) {
            factor = (params.y - depth) / span;
        }
    } else if (params.w < 1.5) {
        factor = exp(-params.z * depth);
    } else {
        let d = params.z * depth;
        factor = exp(-d * d);
    }
    let f = clamp(factor, 0.0, 1.0);
    return clamp(f * rgb + (1.0 - f) * color, vec3f(0.0), vec3f(1.0));
}
"#;

impl SceneFog {
    /// Convert the current five scene slots into shader input (E-0323 B5.6).
    pub fn from_terrain_state(
        state: &crate::world_runtime::camera_fog::TerrainFogState,
    ) -> Option<Self> {
        let mode = u32::try_from(state.style).ok().filter(|&mode| mode <= 2)?;
        let [_, r, g, b] = state.color_argb.to_be_bytes();
        let inv255 = f32::from_bits(super::splat_pass::INV255_BITS);
        Some(Self {
            mode,
            start: state.z_start,
            end: state.z_end,
            density: state.density,
            color: [r, g, b].map(|c| f32::from(c) * inv255),
        })
    }

    pub(crate) fn shader_params(self) -> [f32; 4] {
        [self.start, self.end, self.density, self.mode as f32]
    }

    /// `UI\MiscData.txt` 读法（装载器 `FUN_6f2c2d10` 直转录）：节 `section` 五键的元组第 `index` 项——
    /// 标量键取第 `index` 个数、`Color` 取自下标 `4×index` 起 4 个数（A,R,G,B）。缺节／缺键／越界＝`Err` 不猜。
    pub fn from_miscdata(text: &[u8], section: &str, index: usize) -> Result<Self, String> {
        let body = String::from_utf8_lossy(text);
        let mut in_section = false;
        let mut values: std::collections::HashMap<&str, Vec<f32>> =
            std::collections::HashMap::new();
        for raw in body.split(['\r', '\n']) {
            let line = raw.trim();
            if line.starts_with('[') && line.ends_with(']') {
                in_section = &line[1..line.len() - 1] == section;
                continue;
            }
            if !in_section {
                continue;
            }
            if let Some((key, val)) = line.split_once('=') {
                let nums = val
                    .split(',')
                    .filter_map(|p| p.trim().parse::<f32>().ok())
                    .collect::<Vec<_>>();
                values.insert(key.trim(), nums);
            }
        }
        let scalar = |key: &str| -> Result<f32, String> {
            values
                .get(key)
                .and_then(|v| v.get(index))
                .copied()
                .ok_or_else(|| format!("{section}.{key} 第 {index} 项缺席"))
        };
        let color = values
            .get("Color")
            .and_then(|v| v.get(4 * index..4 * index + 4))
            .ok_or_else(|| format!("{section}.Color 第 {index} 组缺席"))?;
        let _alpha = color[0];
        Ok(Self {
            mode: scalar("Style")? as u32,
            start: scalar("Start")?,
            end: scalar("End")?,
            density: scalar("Density")?,
            color: [color[1] / 255.0, color[2] / 255.0, color[3] / 255.0],
        })
    }

    /// 雾因子（GL 1.2.1 §3.10；结果钳 [0,1]）。线性 `(end−z)/(end−start)`；EXP `exp(−density·z)`；
    /// EXP2 `exp(−(density·z)²)`。
    pub fn factor(&self, z: f32) -> f32 {
        let f = match self.mode {
            0 => {
                if self.end == self.start {
                    return 1.0;
                }
                (self.end - z) / (self.end - self.start)
            }
            1 => (-self.density * z).exp(),
            _ => {
                let d = self.density * z;
                (-d * d).exp()
            }
        };
        f.clamp(0.0, 1.0)
    }
}

/// 模型 LITE 灯的装载期承载（菜单构造 `ModelMesh::build_menu` 建；对局构造＝空表）。
#[derive(Debug, Clone, PartialEq)]
pub struct ShadeLight {
    pub node: String,
    /// 灯对象值域（位置＝绑定姿态枢轴；有骨架时每帧以节点世界平移覆写）。
    pub light: EngineLight,
    /// KLAV 可见度轨（逐帧 `使能＝(采样>0.0)`；无轨缺省 1.0 ⇒ 恒使能）。
    pub visibility: Option<KeyTrackF32>,
}

impl ShadeLight {
    /// 模型 LITE 表 → 灯表（枢轴＝`pivots[objectId]`；越界＝原点，如实承载）。
    pub fn from_model(model: &MdlxModel) -> Vec<Self> {
        model
            .lights
            .iter()
            .map(|light| {
                let pivot = model
                    .pivots
                    .get(light.node.object_id as usize)
                    .copied()
                    .unwrap_or([0.0; 3]);
                Self {
                    node: light.node.name.clone(),
                    light: EngineLight::from_lite(light, pivot, true),
                    visibility: light.visibility.clone(),
                }
            })
            .collect()
    }

    /// 本帧灯对象：位置取节点世界平移（`world_pos`），使能取可见度采样 `>0.0`（逐帧步 `FUN_6f77f2d0`；
    /// 零键轨＝缺省 1.0）。
    pub fn frame_light(&self, world_pos: Option<[f32; 3]>, t: f32) -> EngineLight {
        let visible = match &self.visibility {
            Some(tr) => {
                let v = sample_track(tr, t);
                v.first().copied().unwrap_or(1.0) > 0.0
            }
            None => true,
        };
        let mut l = self.light;
        l.enabled = visible;
        if let Some(p) = world_pos {
            l.pos = p;
        }
        l
    }
}
