//! E-0299 事实①②。验收块门、带序、句柄重读及 WARP 合帧读回。
//! 契约和原始证据见 `docs/evidence/e0299.md` 及本刀任务记录。

use std::cell::RefCell;
use std::collections::HashMap;

use war3::render::frame3d::{Frame3d, TerrainLayer};
use war3::render::terrain_overlay::{
    submit_overlay_blocks, OverlayBlockGpuSet, OverlayBlockHost, OverlayBlockId,
    OverlayBlockResources, OverlayBucketTexture, OverlayCornerSources, OverlayCoverage,
    OverlayModelHandle, OverlaySubgrid, OverlayTexturePlan, TerrainOverlayMesh,
    CTX970_OVERLAY_PASS_BIT,
};
use war3::render::wgpu;

#[derive(Debug, PartialEq, Eq)]
enum Call {
    Read(OverlayBlockId),
    Generate(OverlayBlockId),
    Draw(OverlayBlockId, OverlayModelHandle),
}

#[derive(Default)]
struct RecordingHost {
    slots: HashMap<OverlayBlockId, OverlayModelHandle>,
    supplied: HashMap<OverlayBlockId, OverlayModelHandle>,
    calls: RefCell<Vec<Call>>,
}

impl OverlayBlockHost for RecordingHost {
    fn handle(&self, block: OverlayBlockId) -> Option<OverlayModelHandle> {
        self.calls.borrow_mut().push(Call::Read(block));
        self.slots.get(&block).copied()
    }

    fn generate(&mut self, block: OverlayBlockId) {
        self.calls.get_mut().push(Call::Generate(block));
        if let Some(&handle) = self.supplied.get(&block) {
            self.slots.insert(block, handle);
        }
    }

    fn draw(&mut self, block: OverlayBlockId, handle: OverlayModelHandle) {
        self.calls.get_mut().push(Call::Draw(block, handle));
    }
}

fn handle(value: u32) -> OverlayModelHandle {
    OverlayModelHandle::new(value).unwrap()
}

#[test]
fn closed_gate_and_empty_band_do_not_touch_slots() {
    let block = OverlayBlockId(3);
    let mut host = RecordingHost::default();
    host.slots.insert(block, handle(31));
    submit_overlay_blocks(0xfb, &[block], &mut host);
    submit_overlay_blocks(0x04, &[], &mut host);
    assert!(host.calls.get_mut().is_empty());
    assert_eq!(host.slots[&block], handle(31));
}

#[test]
fn noncontiguous_band_builds_and_draws_in_order() {
    use Call::*;
    let [a, b, c] = [7, 2, 9].map(OverlayBlockId);
    let [ha, hb, hc] = [107, 102, 109].map(handle);
    let mut host = RecordingHost::default();
    host.supplied.extend([(a, ha), (b, hb), (c, hc)]);
    submit_overlay_blocks(0x05, &[a, b, c], &mut host);
    assert_eq!(
        host.calls.into_inner(),
        [
            Read(a),
            Generate(a),
            Read(a),
            Draw(a, ha),
            Read(b),
            Generate(b),
            Read(b),
            Draw(b, hb),
            Read(c),
            Generate(c),
            Read(c),
            Draw(c, hc),
        ]
    );
}

#[test]
fn existing_handle_draws_without_rebuild() {
    use Call::*;
    let block = OverlayBlockId(5);
    let existing = handle(55);
    let mut host = RecordingHost::default();
    host.slots.insert(block, existing);
    submit_overlay_blocks(0x04, &[block, block], &mut host);
    assert_eq!(
        host.calls.into_inner(),
        [
            Read(block),
            Read(block),
            Draw(block, existing),
            Read(block),
            Read(block),
            Draw(block, existing)
        ]
    );
}

#[test]
fn unattached_block_does_not_stop_band_and_retries_next_frame() {
    use Call::*;
    let [a, b] = [1, 9].map(OverlayBlockId);
    let [ha, hb] = [21, 29].map(handle);
    let mut host = RecordingHost::default();
    host.slots.insert(b, hb);
    submit_overlay_blocks(0x04, &[a, b], &mut host);
    assert_eq!(
        std::mem::take(host.calls.get_mut()),
        [Read(a), Generate(a), Read(a), Read(b), Read(b), Draw(b, hb)]
    );
    assert!(!host.slots.contains_key(&a));
    host.supplied.insert(a, ha);
    submit_overlay_blocks(0x04, &[a], &mut host);
    assert_eq!(
        host.calls.into_inner(),
        [Read(a), Generate(a), Read(a), Draw(a, ha)]
    );
}

fn block_resources(coverage: u8, class: u8) -> OverlayBlockResources {
    let subgrid = OverlaySubgrid {
        width: 2,
        height: 1,
    };
    let coverage = OverlayCoverage {
        bytes: vec![coverage; 2],
        alternate: false,
        dirty_version: false,
    };
    let corners = OverlayCornerSources {
        z: &[0.0; 6],
        attrs: &[[0; 12]; 6],
    };
    let mesh = TerrainOverlayMesh::build_subgrid(subgrid, &coverage, &corners).unwrap();
    let mut plan = OverlayTexturePlan::empty();
    plan.buckets[4] = Some(OverlayBucketTexture::PureColor { class });
    OverlayBlockResources {
        mesh,
        plan,
        storm406_bits: 0x4e,
    }
}

fn warp_device() -> Option<(war3::render::wgpu::Device, war3::render::wgpu::Queue)> {
    let instance = war3::render::headless_instance();
    match war3::render::pollster::block_on(instance.request_adapter(
        &war3::render::wgpu::RequestAdapterOptions {
            power_preference: war3::render::wgpu::PowerPreference::None,
            force_fallback_adapter: true,
            compatible_surface: None,
            apply_limit_buckets: false,
        },
    )) {
        Ok(adapter) => {
            let info = adapter.get_info();
            assert_eq!(
                info.device_type,
                war3::render::wgpu::DeviceType::Cpu,
                "无头验收要求软件适配器，枚举到 {info:?}"
            );
            let (device, queue) = war3::render::pollster::block_on(
                adapter.request_device(&war3::render::wgpu::DeviceDescriptor::default()),
            )
            .expect("request_device");
            Some((device, queue))
        }
        Err(e) => {
            eprintln!("skip-with-reason: WARP 适配器不可得（{e:?}）");
            None
        }
    }
}

/// frame3d 合帧+读回（`encode_frame`→copy_texture_to_buffer）。
fn compose_and_read(
    f3d: &mut war3::render::frame3d::Frame3d,
    device: &war3::render::wgpu::Device,
    queue: &war3::render::wgpu::Queue,
    width: u32,
    height: u32,
    terrain: war3::render::frame3d::TerrainLayer<'_>,
) -> (Vec<u8>, war3::render::frame3d::FrameOutcome) {
    use war3::render::frame3d::{ModelSlot, RenderFrame};
    use war3::render::wgpu;
    use war3::render::DrawList;
    let hud = DrawList::default();
    let no_tex: Vec<wgpu::Texture> = Vec::new();
    let frame = RenderFrame {
        terrain,
        model: ModelSlot::Absent,
        world_models: None,
        model_anim_ms: None,
        hud: &hud,
        hud_textures: &no_tex,
        camera: None,
        splats: None,
    };
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("overlay-block-frame3d-target"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let clear = wgpu::Color {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.0,
    };
    let (mut encoder, outcome) = f3d
        .encode_frame(device, queue, &view, frame, clear)
        .expect("合帧");
    let padded = (width * 4).next_multiple_of(256);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("overlay-block-frame3d-readback"),
        size: padded as u64 * height as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &target,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded),
                rows_per_image: None,
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(Some(encoder.finish()));
    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |_| ());
    device
        .poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        })
        .expect("WARP poll");
    let data = slice.get_mapped_range().expect("读回映射");
    let mut out = Vec::with_capacity((width * height * 4) as usize);
    for row in 0..height as usize {
        let start = row * padded as usize;
        out.extend_from_slice(&data[start..start + (width * 4) as usize]);
    }
    drop(data);
    readback.unmap();
    (out, outcome)
}

#[test]
fn gpu_per_block_composes_in_band_order_and_keeps_attachments() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut blocks = OverlayBlockGpuSet::new(&device, &queue, format);
    let mut frame = Frame3d::new(&device, &queue, format);
    let [a, b, c] = [7, 2, 9].map(OverlayBlockId);
    assert!(blocks.supply(a, block_resources(0x01, 1)));
    assert!(blocks.supply(b, block_resources(0x01, 2)));
    assert!(blocks.supply(c, block_resources(0x00, 3)));

    // c 没有子格入桶，a/b 首建后按带序提交，后绘的 b 覆盖 a。
    blocks.advance_frame(CTX970_OVERLAY_PASS_BIT, &[a, c, b]);
    assert_eq!(blocks.draw_order(), &[a, b]);
    assert_eq!(blocks.handle(c), None);
    assert_eq!(blocks.handle(a), Some(handle(1)));
    assert_eq!(blocks.handle(b), Some(handle(2)));
    let (pixels, outcome) = compose_and_read(
        &mut frame,
        &device,
        &queue,
        2,
        1,
        TerrainLayer::OverlayBlocks(&blocks),
    );
    assert!(outcome.terrain_drawn);
    assert_eq!(
        pixels,
        OverlayTexturePlan::pure_color_rgba(4, 2).unwrap().repeat(2)
    );

    // 补供 c 涵盖空槽重试，反转 a/b 带序并复用已挂接资源。
    assert!(blocks.supply(c, block_resources(0x01, 3)));
    assert!(!blocks.supply(a, block_resources(0x01, 3)));
    blocks.advance_frame(CTX970_OVERLAY_PASS_BIT, &[b, c, a]);
    assert_eq!(blocks.draw_order(), &[b, c, a]);
    assert_eq!(blocks.handle(c), Some(handle(3)));
    assert_eq!(blocks.handle(a), Some(handle(1)));
    assert_eq!(blocks.handle(b), Some(handle(2)));
    let (pixels, _) = compose_and_read(
        &mut frame,
        &device,
        &queue,
        2,
        1,
        TerrainLayer::OverlayBlocks(&blocks),
    );
    assert_eq!(
        pixels,
        OverlayTexturePlan::pure_color_rgba(4, 1).unwrap().repeat(2)
    );

    for (flags, band) in [(0, &[a][..]), (CTX970_OVERLAY_PASS_BIT, &[][..])] {
        blocks.advance_frame(flags, band);
        assert!(blocks.draw_order().is_empty());
        let (pixels, outcome) = compose_and_read(
            &mut frame,
            &device,
            &queue,
            2,
            1,
            TerrainLayer::OverlayBlocks(&blocks),
        );
        assert!(!outcome.terrain_drawn);
        assert_eq!(pixels, [0; 8]);
        assert_eq!(blocks.handle(a), Some(handle(1)));
    }
}
