//! 光源节点（LITE）求值带——E-0235 增补 aq..au 消费刀（w38）。
//!
//! 证据源（`docs/evidence/e0235.md` 增补·aq..au 事实㉚）：
//!
//! - **LITE 求值臂 `FUN_6f77daa0`**（db20 case2）：LITE 运行期记录经指针
//!   数组 `[[ctx+0x18]+node+0xa8·4]` 取址→`FUN_6f77a940` 可见度采样
//!   （记录 +0x28/+0x34 双轨域，**缺省 1.0**）→当前矩阵栈顶 3×4 整体
//!   拷贝至 `[[palette+0x24]+node+0xac·0x30]` **灯位带**（0x30 步=调色板
//!   条目步长）。
//! - **求值驱动链**：`FUN_6f77c260`（ctx+0x54 bit0x80 双入口选择）→
//!   `cc30/cab0` 走查器；callers=`FUN_6f12e900/6f12eb70`（渲染对象帧
//!   更新体）。
//! - **可见度门**：fb40 走查族 `0.0 < v` 门。
//! - **可见度量化 `FUN_6f77c440`**（asm）：`f = v·255 + 512`（f32）→
//!   位型读 `bits(f) >> 14` → 截 `i8` 写节点域（实测 0→0/0.25→63/
//!   0.5→127/1→255 线性 floor 级）。
//!
//! E-0304 事实⑧与 E-0313 的昼夜灯复核确定了 LITE 轨到 `EngineLight`
//! 的逐帧写入。灯的创建值由 `EngineLight::from_lite` 提供。两个 DNC
//! 槽的序列相位由 `world_scene::daynight` 驱动。

use crate::model::{LightNode, MdlxModel, NodeKind};
use crate::render::anima::{
    eval_vec3, frame_ranges, locate, palette_transform_normal, sample_track, PaletteEntry, SeqTime,
    Skeleton, Xform, IDENTITY,
};
use crate::render::model_shading::{EngineLight, LightKind};

/// LITE 求值带条目（daa0 臂输出+值轨采样的结构化承载）。
#[derive(Debug, Clone, PartialEq)]
pub struct LightBandEntry {
    pub node_id: u32,
    pub name: String,
    /// daa0：矩阵栈顶=节点世界变换（`Skeleton::evaluate` 同源）。
    pub world: Xform,
    /// 灯位带条目（palette+0x24 域 0x30 步承载；3×4 列主序）。
    pub palette: PaletteEntry,
    /// KLAV 可见度采样（FUN_6f77a940 缺省 1.0）。
    pub visibility: f32,
    /// fb40 走查族门 `0.0 < v`。
    pub visible_gate: bool,
    /// c440 位型量化字节（节点域写方；0..255）。
    pub visibility_byte: u8,
    /// KLAI 采样（无轨=None，由灯对象保留强度）。
    pub intensity: Option<Vec<f32>>,
    /// KLBI 采样。
    pub intensity_b: Option<Vec<f32>>,
    /// KLAC 采样（dim3）。
    pub color: Option<Vec<f32>>,
    /// KLBC 采样（dim3）。
    pub color_b: Option<Vec<f32>>,
    /// KLAS 采样。
    pub atten_start: Option<Vec<f32>>,
    /// KLAE 采样。
    pub atten_end: Option<Vec<f32>>,
}

/// 可见度量化（FUN_6f77c440 asm 转录）：`bits(v·255 + 512) >> 14` 取低
/// 字节（原版 MOV DL 存 char=低 8 位承载；值域 0..255）。
///
/// 实测锚（e0235.md 事实㉗）：0→0/0.25→63/0.5→127/1→255（线性 floor 级）。
pub fn visibility_quantize(v: f32) -> u8 {
    let f = v * 255.0 + 512.0;
    (f.to_bits() >> 14) as u8
}

impl LightBandEntry {
    /// Apply the E-0313 DNC light update to the light created from this LITE node.
    pub fn update_engine_light(&self, light: &mut EngineLight) {
        light.enabled = self.visible_gate;
        if !light.enabled {
            return;
        }

        if let Some([b, g, r]) = self.color.as_deref() {
            light.diffuse = [*r, *g, *b].map(quantize_track_color);
        }
        if let Some([b, g, r]) = self.color_b.as_deref() {
            light.ambient = [*r, *g, *b].map(quantize_track_color);
        }
        update_intensity(&mut light.diffuse_scale, self.intensity.as_deref());
        update_intensity(&mut light.ambient_scale, self.intensity_b.as_deref());
        light.pos = match light.kind {
            LightKind::Directional => palette_transform_normal(&self.palette, [0.0, 0.0, -1.0]),
            LightKind::Point => [self.palette[9], self.palette[10], self.palette[11]],
        };
    }
}

fn quantize_track_color(channel: f32) -> f32 {
    f32::from(visibility_quantize(channel.clamp(0.0, 1.0))) / 255.0
}

fn update_intensity(value: &mut f32, sample: Option<&[f32]>) {
    if let Some(&sample) = sample.and_then(|values| values.first()) {
        *value = sample;
    }
    if *value < 0.0 {
        *value = 0.0;
    }
}

/// 采样（缺省值承载 FUN_6f77a940 族语义：无轨=缺省；LITE 可见度缺省
/// 1.0，值轨无采样交给消费方处理）。
fn sample_or_none(track: &Option<crate::model::KeyTrackF32>, t: f32) -> Option<Vec<f32>> {
    track.as_ref().map(|tr| sample_track(tr, t))
}

/// LITE 求值带（daa0 臂逐灯转录）。
///
/// `world_at(i)`=骨架求值结果取灯节点带位的世界变换（调用方持
/// `Vec<Xform>` 与带映射；本函数不重算骨架——单一求值源纪律）。
pub fn evaluate_light_band(
    model: &MdlxModel,
    skeleton: &Skeleton,
    world: &[Xform],
    t: f32,
) -> Vec<LightBandEntry> {
    evaluate_band(model, skeleton, world, |track| sample_or_none(track, t))
}

/// Sample DNC tracks within the selected sequence and its independent global clock.
pub(super) fn evaluate_light_band_in_sequence(
    model: &MdlxModel,
    skeleton: &Skeleton,
    world: &[Xform],
    time: &SeqTime<'_>,
) -> Vec<LightBandEntry> {
    let sequences = skeleton.sequences();
    evaluate_band(model, skeleton, world, |track| {
        let track = track.as_ref()?;
        let ranges = frame_ranges(&track.frames, sequences);
        let site = locate(track, &ranges, sequences, time)?;
        eval_vec3(track, &site)
    })
}

fn evaluate_band(
    model: &MdlxModel,
    skeleton: &Skeleton,
    world: &[Xform],
    sample: impl Fn(&Option<crate::model::KeyTrackF32>) -> Option<Vec<f32>>,
) -> Vec<LightBandEntry> {
    let mut out = Vec::with_capacity(model.lights.len());
    for light in &model.lights {
        // 带位=骨架节点下标（Skeleton::build 十节 gen 全 id 带；名字零
        // 冲突前提与 anima 既有承载一致——同名时取首见）。
        let idx = skeleton.index_of(&light.node.name);
        let w = idx.and_then(|i| world.get(i).copied()).unwrap_or(IDENTITY);
        let vis = sample(&light.visibility)
            .and_then(|values| values.first().copied())
            .unwrap_or(1.0);
        out.push(LightBandEntry {
            node_id: light.node.object_id,
            name: light.node.name.clone(),
            world: w,
            palette: crate::render::anima::xform_to_palette_entry(&w),
            visibility: vis,
            visible_gate: 0.0 < vis,
            visibility_byte: visibility_quantize(vis),
            intensity: sample(&light.intensity),
            intensity_b: sample(&light.intensity_b),
            color: sample(&light.color),
            color_b: sample(&light.color_b),
            atten_start: sample(&light.atten_start),
            atten_end: sample(&light.atten_end),
        });
    }
    out
}

/// LITE 节点在骨架带中的下标审计（带外=dae0 灯位带不写=如实 None）。
pub fn light_band_index(skeleton: &Skeleton, light: &LightNode) -> Option<usize> {
    skeleton.index_of(&light.node.name)
}

/// NodeKind 门（LITE 求值带仅收 Light 节点——防御面，正常输入恒过）。
pub fn is_light_kind(kind: NodeKind) -> bool {
    matches!(kind, NodeKind::Light)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dnc_light_updates_bgra_channels_intensities_and_direction() {
        let sample = LightBandEntry {
            node_id: 0,
            name: "FDirectSun".to_owned(),
            world: IDENTITY,
            palette: [0., 1., 0., 0., 0., 1., 2., 0., 0., 10., 20., 30.],
            visibility: 1.0,
            visible_gate: true,
            visibility_byte: 255,
            intensity: None,
            intensity_b: Some(vec![]),
            color: Some(vec![-0.25, 0.5, 1.25]),
            color_b: Some(vec![1.0, 0.25, 0.0]),
            atten_start: None,
            atten_end: None,
        };
        let mut light = EngineLight {
            enabled: false,
            kind: LightKind::Directional,
            pos: [0.; 3],
            diffuse: [0.5; 3],
            diffuse_scale: 0.75,
            ambient: [0.5; 3],
            ambient_scale: -0.25,
        };
        sample.update_engine_light(&mut light);
        assert!(light.enabled);
        assert_eq!(light.pos, [-2., 0., 0.]);
        assert_eq!(light.diffuse, [1., 127. / 255., 0.]);
        assert_eq!(light.ambient, [0., 63. / 255., 1.]);
        assert_eq!(light.diffuse_scale, 0.75);
        assert_eq!(light.ambient_scale, 0.);

        let mut sample = sample;
        sample.color = Some(vec![]);
        sample.color_b = None;
        sample.intensity = Some(vec![2.]);
        sample.intensity_b = Some(vec![-0.5]);
        let previous = light;
        sample.update_engine_light(&mut light);
        assert_eq!(light.diffuse, previous.diffuse);
        assert_eq!(light.ambient, previous.ambient);
        assert_eq!(light.diffuse_scale, 2.);
        assert_eq!(light.ambient_scale, 0.);

        sample.visible_gate = false;
        sample.intensity = Some(vec![1.]);
        let mut expected = light;
        expected.enabled = false;
        sample.update_engine_light(&mut light);
        assert_eq!(light, expected);
    }
}
