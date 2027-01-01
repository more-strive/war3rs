//! Shared GL vertex lighting and uniform records for terrain and UberSplat.

use super::{EngineLight, LightKind, ATTEN_QUADRATIC_E0304, LIGHT_CAP_E0304};

pub(crate) const LIGHTS_BYTES: usize = 48 * LIGHT_CAP_E0304;

pub(crate) const LIGHT_WGSL: &str = r#"
struct GpuLight {
    pos_kind: vec4f,
    diffuse: vec4f,
    ambient_atten: vec4f,
};

fn vertex_light(
    position: vec3f,
    normal: vec3f,
    lights: array<GpuLight, 8>,
    count: u32,
) -> vec3f {
    var lrgb = vec3f(0.0, 0.0, 0.0);
    for (var i: u32 = 0u; i < 8u; i = i + 1u) {
        if (i >= count) {
            break;
        }
        let lt = lights[i];
        if (lt.diffuse.w < 0.5) {
            continue;
        }
        var to_light = vec3f(0.0, 0.0, 0.0);
        var att: f32 = 1.0;
        if (lt.pos_kind.w < 0.5) {
            let len = length(lt.pos_kind.xyz);
            if (len <= 0.0) {
                continue;
            }
            to_light = -lt.pos_kind.xyz / len;
        } else {
            let d = lt.pos_kind.xyz - position;
            let len = length(d);
            if (len <= 0.0) {
                continue;
            }
            to_light = d / len;
            att = 1.0 / (1.0 + len * len * lt.ambient_atten.w);
        }
        let ndl = max(dot(normal, to_light), 0.0);
        lrgb = lrgb + att * (lt.ambient_atten.xyz + ndl * lt.diffuse.xyz);
    }
    return lrgb;
}
"#;

pub(crate) fn write_lights(dst: &mut [u8], lights: &[EngineLight]) {
    debug_assert_eq!(dst.len(), LIGHTS_BYTES);
    dst.fill(0);
    for (record, light) in dst.chunks_exact_mut(48).zip(lights) {
        let kind = match light.kind {
            LightKind::Directional => 0.0,
            LightKind::Point => 1.0,
        };
        let values = light
            .pos
            .into_iter()
            .chain([kind])
            .chain(light.diffuse.map(|value| value * light.diffuse_scale))
            .chain([if light.enabled { 1.0 } else { 0.0 }])
            .chain(light.ambient.map(|value| value * light.ambient_scale))
            .chain([ATTEN_QUADRATIC_E0304]);
        for (field, value) in record.chunks_exact_mut(4).zip(values) {
            field.copy_from_slice(&value.to_le_bytes());
        }
    }
}
