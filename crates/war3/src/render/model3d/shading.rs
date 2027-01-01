//! 模型灯光、雾与带光照的顶点流写回。

use crate::render::anima::{apply_texanim, TexAnimMat};
use crate::render::model_shading::{
    select_lights_e0304, vertex_light_e0304, EngineLight, SceneFog, LIGHT_CAP_E0304,
};

use super::pipeline::{uniform_bytes, VERTEX_STRIDE};
use super::{MenuMaterial, Model3dRenderer};

/// 基态 ∧ ¬记录（E-0303 事实⑭）：记录 bit0＝光照关、bit1＝雾关（加色件 filter 3..6／Unfogged 件 shading
/// 0x20——E-0303 事实⑭旗式）；着色未开（构造缺省）＝两门全关＝现行承载。
pub(super) fn part_shading_flags(
    mat: &MenuMaterial,
    shading_on: bool,
    fog_present: bool,
) -> [f32; 4] {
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

impl Model3dRenderer {
    /// Modulate the mesh's base material RGB while preserving its alpha and render flags.
    pub fn set_material_tint(&self, tint: [u8; 3]) {
        let tint = tint.map(|value| f32::from(value) / 255.0);
        for (i, buffer) in self.part_colors.iter().enumerate() {
            let base = self.geoset_alpha.base_color_at(i);
            let mut bytes = [0; 12];
            for ((dst, base), factor) in bytes.chunks_exact_mut(4).zip(base).zip(tint) {
                dst.copy_from_slice(&(f32::from(base) / 255.0 * factor).to_le_bytes());
            }
            self.queue.write_buffer(buffer, 0, &bytes);
        }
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
        self.write_part_shading_flags(fog.is_some());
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
            None,
        );
        self.last_light = lv;
        self.last_frame_lights = lights;
        if let Some(p2) = &mut self.particles2 {
            p2.sync_uniforms(self.camera_proj, self.fog, self.shading_on);
        }
    }

    /// World buffers carry their own lamp terms. A shared or unlit stream carries white.
    pub(in crate::render) fn enable_world_vertex_lights(&self) {
        self.write_part_shading_flags(false);
    }

    fn write_part_shading_flags(&self, fog_present: bool) {
        for (i, mat) in self.part_mats.iter().enumerate() {
            let flags = part_shading_flags(mat, true, fog_present);
            let mut bytes = Vec::with_capacity(16);
            for v in flags {
                bytes.extend_from_slice(&v.to_le_bytes());
            }
            self.queue.write_buffer(&self.part_colors[i], 16, &bytes);
        }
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

    /// E-0304：本帧灯对象表（模型 LITE 灯：有骨架时位置＝节点世界平移 `world[节点]` 的平移列，否则沿用
    /// 绑定姿态枢轴；使能＝KLAV 可见度采样 `>0.0`，无轨恒使能）。非菜单构造＝空表。
    pub(super) fn frame_lights(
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

    /// 顶点缓冲写回（[`VERTEX_STRIDE`]＝36B 步长 {pos3,uv2,light4}）：位置＝`pos(i)`；UV＝该顶点所属部件本帧
    /// 纹理动画矩阵作用于绑定姿态 UV（E-0303 契约 11 作用式，float32），无矩阵＝绑定姿态 UV 原值；
    /// 灯项＝E-0304 契约 2/3（着色未开＝恒等 1——着色器按旗不读）：选灯 `min(上限,候选)`（选灯位置＝
    /// [`MODEL_ORIGIN`]）后逐顶点 `vertex_light_e0304(pos, normal)`。返回逐顶点灯项（审计面）。
    pub(super) fn write_vertex_buffer(
        &self,
        uv_mats: &[Option<crate::render::anima::TexAnimMat>],
        pos: impl Fn(usize) -> [f32; 3],
        nrm: impl Fn(usize) -> [f32; 3],
        lights: &[EngineLight],
        mut bounds: Option<&mut crate::render::clip_volume::Bounds>,
    ) -> Vec<[f32; 4]> {
        let selected = if self.shading_on {
            select_lights_e0304(lights, MODEL_ORIGIN, LIGHT_CAP_E0304)
        } else {
            Vec::new()
        };
        let mut bytes = Vec::with_capacity(self.bind_pose.len() * VERTEX_STRIDE as usize);
        let mut light_vals = Vec::with_capacity(self.bind_pose.len());
        for i in 0..self.bind_pose.len() {
            let p = pos(i);
            if let Some(bounds) = bounds.as_deref_mut() {
                bounds.include(p);
            }
            let uv = self.vertex_uv(i, uv_mats);
            let light = if self.shading_on {
                vertex_light_e0304(p, nrm(i), &selected)
            } else {
                [1.0; 4]
            };
            light_vals.push(light);
            pack_vertex(&mut bytes, p, uv, light);
        }
        self.queue.write_buffer(&self.vertex_buffer, 0, &bytes);
        light_vals
    }

    pub(super) fn vertex_uv(&self, i: usize, matrices: &[Option<TexAnimMat>]) -> [f32; 2] {
        let [_, _, _, u, v] = self.bind_pose[i];
        self.part_of_vertex
            .get(i)
            .and_then(|&part| matrices.get(usize::from(part)))
            .and_then(Option::as_ref)
            .map_or([u, v], |m| apply_texanim(m, [u, v]))
    }
}

pub(super) fn pack_vertex(bytes: &mut Vec<u8>, pos: [f32; 3], uv: [f32; 2], light: [f32; 4]) {
    for value in pos.into_iter().chain(uv).chain(light) {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
}
