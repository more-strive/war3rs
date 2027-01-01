//! E-0313 normal CUnit batches use the unit DNC group at world frame +0x33c.
//! E-0304 selects lamps per instance and evaluates their terms at skinned vertices.

use crate::render::anima::{
    palette_transform_normal, palette_transform_vertex, xform_to_palette_entry, PaletteEntry,
    SeqTime, TexAnimMat,
};
use crate::render::entity_binding::ModelTransform;
use crate::render::entity_render::unit_pose_palette;
use crate::render::model_shading::{
    select_lights_e0304, vertex_light_e0304, EngineLight, LIGHT_CAP_E0304,
};

use super::instance_pose::POSE_VERTEX_STRIDE;
use super::shading::pack_vertex;
use super::Model3dRenderer;

pub(in crate::render) struct LightVertex {
    pub position: [f32; 3],
    normal: [f32; 3],
    uv: [f32; 2],
}

impl Model3dRenderer {
    pub(in crate::render) fn sample_unit_light_vertices(
        &self,
        ctx: &SeqTime,
    ) -> Option<Vec<LightVertex>> {
        let skeleton = self.instance_pose_skeleton(ctx)?;
        let world = skeleton.evaluate_in_sequence(ctx);
        let palette = unit_pose_palette(skeleton, &self.vertex_nodes, &world);
        Some(self.light_vertices(&palette, &[]))
    }

    /// Sample the shared world animation path when the instance has no independent pose.
    pub(in crate::render) fn shared_light_vertices(&self, now_ms: f32) -> Vec<LightVertex> {
        let frame = now_ms as i64;
        let globals = self.shared_animation_globals(frame);
        let palette = if self.has_skeleton() {
            self.animation_pose(frame, None, &globals).1
        } else {
            Vec::new()
        };
        let uv = self.frame_uv_matrices(frame, None, &globals);
        self.light_vertices(&palette, &uv)
    }

    fn light_vertices(
        &self,
        palette: &[Vec<PaletteEntry>],
        uv: &[Option<TexAnimMat>],
    ) -> Vec<LightVertex> {
        self.bind_pose
            .iter()
            .enumerate()
            .map(|(i, &[x, y, z, _, _])| {
                let position = [x, y, z];
                let normal = self.bind_normals.get(i).copied().unwrap_or([0.0; 3]);
                let (position, normal) = self.vertex_nodes.palette_entry(palette, i).map_or(
                    (position, normal),
                    |entry| {
                        (
                            palette_transform_vertex(entry, position),
                            palette_transform_normal(entry, normal),
                        )
                    },
                );
                LightVertex {
                    position,
                    normal,
                    uv: self.vertex_uv(i, uv),
                }
            })
            .collect()
    }
}

pub(in crate::render) fn pack_lit_vertices(
    vertices: &[LightVertex],
    placement: ModelTransform,
    lights: &[EngineLight],
) -> Vec<u8> {
    let selected = select_lights_e0304(lights, placement.translation, LIGHT_CAP_E0304);
    let world = xform_to_palette_entry(&placement.matrix());
    // Inverse transpose of Rz·S. A collapsed placement axis contributes no normal component.
    let normal_world = xform_to_palette_entry(
        &ModelTransform {
            translation: [0.0; 3],
            scale: placement
                .scale
                .map(|s| if s == 0.0 { 0.0 } else { s.recip() }),
            ..placement
        }
        .matrix(),
    );
    let mut bytes = Vec::with_capacity(vertices.len() * POSE_VERTEX_STRIDE);
    for vertex in vertices {
        let point = palette_transform_vertex(&world, vertex.position);
        let normal = palette_transform_normal(&normal_world, vertex.normal);
        let light = vertex_light_e0304(point, normal, &selected);
        pack_vertex(&mut bytes, vertex.position, vertex.uv, light);
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::model_shading::LightKind;

    #[test]
    fn lamp_uses_world_vertex_and_rotated_inverse_transpose_normal() {
        let vertex = LightVertex {
            position: [0.0, 0.0, 1.0],
            normal: [1.0, 0.0, 0.0],
            uv: [0.25, 0.75],
        };
        let placement = ModelTransform {
            translation: [15.0, 20.0, 30.0],
            rotation_z: std::f32::consts::FRAC_PI_2,
            scale: [2.0; 3],
        };
        let lamp = EngineLight {
            enabled: true,
            kind: LightKind::Point,
            pos: [15.0, 21.0, 32.0],
            diffuse: [0.5, 1.0, 0.25],
            diffuse_scale: 1.0,
            ambient: [0.0; 3],
            ambient_scale: 0.0,
        };
        let bytes = pack_lit_vertices(&[vertex], placement, &[lamp]);
        let words: Vec<_> = bytes
            .chunks_exact(4)
            .map(|word| f32::from_le_bytes(word.try_into().unwrap()))
            .collect();
        assert_eq!(&words[..5], &[0.0, 0.0, 1.0, 0.25, 0.75]);
        let expected = vertex_light_e0304([15.0, 20.0, 32.0], [0.0, 0.5, 0.0], &[lamp]);
        assert_eq!(&words[5..], &expected);
        assert!(expected[1] > 0.49);
    }
}
