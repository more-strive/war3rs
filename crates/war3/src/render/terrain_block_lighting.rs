//! E-0300 block light selection and dynamic vertex uniform.

use crate::render::{
    model_shading::{
        gpu::{write_lights, LIGHTS_BYTES},
        select_lights_e0304, EngineLight, LightKind, LIGHT_CAP_E0304,
    },
};

const RECORD_BYTES: usize = 16 + LIGHTS_BYTES;

pub(super) const BLOCK_LIGHTS_WGSL: &str = r#"
struct BlockLights {
    flags: vec4u,
    lights: array<GpuLight, 8>,
};

@group(2) @binding(0) var<uniform> block: BlockLights;
"#;

pub(super) struct BlockLighting {
    pub(super) bind: wgpu::BindGroup,
    buffer: wgpu::Buffer,
    stride: u32,
    centers: Vec<[f32; 3]>,
    point_selection: bool,
    current: Option<Vec<EngineLight>>,
}

impl BlockLighting {
    pub(super) fn new(
        device: &wgpu::Device,
        centers: Vec<[f32; 3]>,
    ) -> (Self, wgpu::BindGroupLayout) {
        let alignment = device.limits().min_uniform_buffer_offset_alignment;
        let stride = (RECORD_BYTES as u32).div_ceil(alignment) * alignment;
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("war3-terrain-lights-layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: true,
                    min_binding_size: wgpu::BufferSize::new(RECORD_BYTES as u64),
                },
                count: None,
            }],
        });
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-terrain-lights"),
            size: u64::from(stride) * (1 + centers.len() as u64),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("war3-terrain-lights-bind"),
            layout: &layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: &buffer,
                    offset: 0,
                    size: wgpu::BufferSize::new(RECORD_BYTES as u64),
                }),
            }],
        });
        (
            Self {
                bind,
                buffer,
                stride,
                centers,
                point_selection: false,
                current: None,
            },
            layout,
        )
    }

    pub(super) fn set_centers(&mut self, centers: &[[f32; 3]]) {
        self.centers.copy_from_slice(centers);
    }

    pub(super) fn write(&mut self, queue: &wgpu::Queue, lights: Option<&[EngineLight]>) {
        if !self.point_selection && lights == self.current.as_deref() {
            return;
        }
        self.current = lights.map(<[EngineLight]>::to_vec);
        self.point_selection = lights.is_some_and(|lights| {
            lights
                .iter()
                .any(|light| light.enabled && light.kind == LightKind::Point)
        });
        let centers = if self.point_selection {
            self.centers.as_slice()
        } else {
            &[]
        };
        let stride = self.stride as usize;
        let mut bytes = vec![0; stride * (centers.len() + 1)];
        if let Some(lights) = lights {
            for (record, origin) in bytes
                .chunks_exact_mut(stride)
                .zip(std::iter::once([0.0; 3]).chain(centers.iter().copied()))
            {
                let selected = select_lights_e0304(lights, origin, LIGHT_CAP_E0304);
                record[..4].copy_from_slice(&1u32.to_le_bytes());
                record[4..8].copy_from_slice(&(selected.len() as u32).to_le_bytes());
                write_lights(&mut record[16..RECORD_BYTES], &selected);
            }
        }
        queue.write_buffer(&self.buffer, 0, &bytes);
    }

    pub(super) fn offset(&self, block: u32) -> u32 {
        if self.point_selection && (block as usize) < self.centers.len() {
            (block + 1) * self.stride
        } else {
            0
        }
    }
}
