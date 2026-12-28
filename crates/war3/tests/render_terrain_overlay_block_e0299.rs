//! E-0299 事实①②。验收块门、带序、句柄重读及 WARP 合帧读回。
//! 跨帧向量（TOBX-W）另验离带不出绘、回场复用原句柄、他块独立绘制。
//! 契约和原始证据见 `docs/evidence/e0299.md` 及本刀任务记录。

use std::cell::RefCell;
use std::collections::HashMap;

use war3::render::frame3d::{Frame3d, TerrainLayer};
use war3::render::terrain_blend::BUCKET_SKIP;
use war3::render::terrain_overlay::{
    submit_overlay_blocks, OverlayBlockGpuSet, OverlayBlockHost, OverlayBlockId,
    OverlayBlockResourceError, OverlayBlockResources, OverlayBlockSource, OverlayBucketTexture,
    OverlayCornerSources, OverlayCoverage, OverlayModelHandle, OverlaySubgrid, OverlayTexturePlan,
    TerrainOverlayMesh, CTX970_OVERLAY_PASS_BIT,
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

/// 管线 alpha 色洗（R291/E-0234：color=SrcAlpha/OneMinusSrcAlpha，
/// alpha=One/OneMinusSrcAlpha，Add）在 Rgba8Unorm 目标的混合结果。
fn blend_over(dst: [u8; 4], src: [u8; 4]) -> [u8; 4] {
    let sa = src[3] as u32;
    let rgb = |sc: u8, dc: u8| (((sc as u32 * sa) + dc as u32 * (255 - sa) + 127) / 255) as u8;
    let a = ((sa * 255 + dst[3] as u32 * (255 - sa) + 127) / 255) as u8;
    [
        rgb(src[0], dst[0]),
        rgb(src[1], dst[1]),
        rgb(src[2], dst[2]),
        a,
    ]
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

    // c 没有子格入桶，a/b 首建后按带序提交，后绘的 b 按 alpha 色洗混合 a。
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
    let clear = [0u8, 0, 0, 0];
    let a_raw = OverlayTexturePlan::pure_color_rgba(4, 1).unwrap();
    let b_raw = OverlayTexturePlan::pure_color_rgba(4, 2).unwrap();
    let a_alone = blend_over(clear, a_raw);
    let b_alone = blend_over(clear, b_raw);
    assert_eq!(pixels, blend_over(a_alone, b_raw).repeat(2));

    // 补供 c 涵盖空槽重试（c 改以 coverage=0x01 入桶、class3 不透明绿），
    // 反转带序 [b,c,a] 并复用已挂接资源：b→c(绿)覆盖→a(白半透明)混合。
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
    let c_raw = OverlayTexturePlan::pure_color_rgba(4, 3).unwrap();
    assert_eq!(
        pixels,
        blend_over(blend_over(b_alone, c_raw), a_raw).repeat(2)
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

// E-0299 事实②、E-0300 增补十 F、E-0298 四期 O/Q 的显式输入向量。
struct BlockInputs {
    cells: [u32; 2],
    subgrid: OverlaySubgrid,
    words: Vec<u32>,
    z: Vec<f32>,
    attrs: Vec<[u8; 12]>,
}

impl BlockInputs {
    fn new(cells: [u32; 2], word: u32) -> Self {
        let [width, height] = cells.map(|n| n * 4);
        let corner_count = (width + 1) * (height + 1);
        Self {
            cells,
            subgrid: OverlaySubgrid { width, height },
            words: vec![word; (width * height) as usize],
            z: (0..corner_count).map(|i| i as f32).collect(),
            attrs: (0..corner_count)
                .map(|i| i.to_le_bytes().repeat(3).try_into().unwrap())
                .collect(),
        }
    }

    fn set(&mut self, x: usize, y: usize, word: u32) {
        self.words[y * self.subgrid.width as usize + x] = word;
    }

    fn corners(&self) -> OverlayCornerSources<'_> {
        OverlayCornerSources {
            z: &self.z,
            attrs: &self.attrs,
        }
    }

    fn source(&self) -> OverlayBlockSource<'_> {
        OverlayBlockSource::new(self.cells, self.subgrid, &self.words, self.corners(), false)
            .unwrap()
    }
}

fn screen_xy([x, y]: [u32; 2], _z: f32) -> [f32; 2] {
    [x as f32 / 64.0, y as f32 / 64.0]
}

#[test]
fn cpu_block_reads_interior_plane0_with_global_row_stride() {
    // plane3 单独有位，或和当前 plane0 的位／0x40 特标冲突。
    let mut input = BlockInputs::new([9, 10], 0x0900_0000);
    input.set(15, 16, 0x0100_0001);
    input.set(16, 16, 0x4100_0002);
    input.set(17, 16, 0x0200_0004);
    input.set(16, 17, 0x0400_0008);
    input.set(31, 31, 0x0800_0001);
    input.set(32, 31, 0x0100_0001);
    let mut plan = OverlayTexturePlan::empty();
    plan.buckets[2] = Some(OverlayBucketTexture::PureColor { class: 3 });
    let block = input
        .source()
        .build_block([1, 1], &plan, 0x4e, screen_xy)
        .unwrap();
    assert_eq!((block.mesh.width, block.mesh.height), (16, 16));

    let mut expect = vec![BUCKET_SKIP; 256];
    for (tile, bucket) in [(0, 2), (1, 1), (16, 8), (255, 4)] {
        expect[tile] = bucket;
        assert_eq!(block.mesh.bucket_indices[bucket as usize].len(), 6);
    }
    assert_eq!(block.mesh.tile_buckets, expect);
    assert_eq!(block.mesh.bucket_indices[2], [0, 1, 2, 2, 1, 3]);
    assert_eq!(block.mesh.vertices[0].pos, [4.0, 4.0, 610.0]);
    assert_eq!(
        block.mesh.vertices[0].corner_attr,
        [0x60, 0x02, 0, 0].repeat(3).as_slice()
    );
    assert_eq!(block.plan, plan);
    assert_eq!(block.storm406_bits, 0x4e);
}

#[test]
fn cpu_block_clamps_edge_and_includes_last_map_corner() {
    let mut input = BlockInputs::new([9, 10], 0);
    input.set(35, 39, 1);
    let block = input
        .source()
        .build_block([2, 2], &OverlayTexturePlan::empty(), 0, screen_xy)
        .unwrap();
    assert_eq!((block.mesh.width, block.mesh.height), (4, 8));
    assert_eq!(block.mesh.tile_buckets[..31], [BUCKET_SKIP; 31]);
    assert_eq!(block.mesh.tile_buckets[31], 4);
    assert_eq!(block.mesh.vertices.len(), 4);
    let corner = block.mesh.vertices[3];
    assert_eq!(corner.pos, [2.25, 5.0, 1518.0]);
    assert_eq!(corner.corner_attr, [0xec, 0x05, 0, 0].repeat(3).as_slice());
}

#[test]
fn cpu_adjacent_blocks_share_global_corner_samples() {
    let input = BlockInputs::new([5, 6], 1);
    let source = input.source();
    let plan = OverlayTexturePlan::empty();
    let nw = source
        .build_block([0, 0], &plan, 0, screen_xy)
        .unwrap()
        .mesh;
    let ne = source
        .build_block([1, 0], &plan, 0, screen_xy)
        .unwrap()
        .mesh;
    let sw = source
        .build_block([0, 1], &plan, 0, screen_xy)
        .unwrap()
        .mesh;
    for i in 0..16 {
        let nw_east = nw.vertices[(i * 16 + 15) * 4 + 1];
        let ne_west = ne.vertices[i * 4 * 4];
        assert_eq!(nw_east.pos[0] / 16.0, ne_west.pos[0] / 4.0);
        assert_eq!(nw_east.pos[1..], ne_west.pos[1..]);
        assert_eq!(nw_east.corner_attr, ne_west.corner_attr);

        let nw_south = nw.vertices[(15 * 16 + i) * 4 + 2];
        let sw_north = sw.vertices[i * 4];
        assert_eq!(nw_south.pos[0], sw_north.pos[0]);
        assert_eq!(nw_south.pos[1] / 16.0, sw_north.pos[1] / 8.0);
        assert_eq!(nw_south.pos[2].to_bits(), sw_north.pos[2].to_bits());
        assert_eq!(nw_south.corner_attr, sw_north.corner_attr);
    }
    let nw_se = nw.vertices[255 * 4 + 3];
    assert_eq!(
        nw_se.pos[2].to_bits(),
        ne.vertices[60 * 4 + 2].pos[2].to_bits()
    );
    assert_eq!(nw_se.corner_attr, sw.vertices[15 * 4 + 1].corner_attr);
}

#[test]
fn cpu_block_plane3_only_stays_empty() {
    let input = BlockInputs::new([1, 2], 0x8100_0000);
    let block = input
        .source()
        .build_block([0, 0], &OverlayTexturePlan::empty(), 0, |_, _| {
            panic!("空桶无需投影顶点")
        })
        .unwrap();
    assert_eq!((block.mesh.width, block.mesh.height), (4, 8));
    assert_eq!(block.mesh.tile_buckets, [BUCKET_SKIP; 32]);
    assert!(block.mesh.vertices.is_empty());
    assert_eq!(block.mesh.index_count(), 0);
    assert_eq!(block.plan, OverlayTexturePlan::empty());
}

#[test]
fn cpu_block_rejects_invalid_source_dimensions_and_indices() {
    use OverlayBlockResourceError::*;

    let input = BlockInputs::new([1, 2], 0);
    let make_source =
        |cells, grid, words, corners| OverlayBlockSource::new(cells, grid, words, corners, false);
    for cells in [[0, 2], [1, 0], [u32::MAX, 2]] {
        assert_eq!(
            make_source(cells, input.subgrid, &input.words, input.corners()).unwrap_err(),
            MapSize { cells }
        );
    }
    let wrong = OverlaySubgrid {
        width: 8,
        height: 4,
    };
    assert_eq!(
        make_source(input.cells, wrong, &input.words, input.corners()).unwrap_err(),
        DisplaySize {
            got: wrong,
            expect: input.subgrid
        }
    );
    assert_eq!(
        make_source(
            input.cells,
            input.subgrid,
            &input.words[..31],
            input.corners()
        )
        .unwrap_err(),
        DisplayLen {
            got: 31,
            expect: 32
        }
    );
    for (z, attrs) in [(44, 45), (45, 44)] {
        let corners = OverlayCornerSources {
            z: &input.z[..z],
            attrs: &input.attrs[..attrs],
        };
        assert_eq!(
            make_source(input.cells, input.subgrid, &input.words, corners).unwrap_err(),
            CornerLen {
                z,
                attrs,
                expect: 45
            }
        );
    }
    for block in [[1, 0], [0, 1], [u32::MAX, 0]] {
        assert!(
            matches!(input.source().build_block(block, &OverlayTexturePlan::empty(), 0, screen_xy),
            Err(BlockOutOfRange { block: got, map_cells: [1, 2] }) if got == block)
        );
    }
}

#[test]
fn gpu_cpu_built_blocks_supply_in_visible_band_order() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let mut input = BlockInputs::new([5, 1], 0x0200_0001);
    for y in 0..4 {
        for x in 16..20 {
            input.set(x, y, 0x4100_0002);
        }
    }
    let source = input.source();
    let project = |[x, y]: [u32; 2], _z| [x as f32 / 20.0, y as f32 / 4.0];
    let mut plan = OverlayTexturePlan::empty();
    plan.buckets[4] = Some(OverlayBucketTexture::PureColor { class: 1 });
    plan.buckets[2] = Some(OverlayBucketTexture::PureColor { class: 3 });

    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut blocks = OverlayBlockGpuSet::new(&device, &queue, format);
    let mut frame = Frame3d::new(&device, &queue, format);
    let [left, right] = [11, 73].map(OverlayBlockId);
    assert!(blocks.supply(
        left,
        source.build_block([0, 0], &plan, 0x4e, project).unwrap()
    ));
    assert!(blocks.supply(
        right,
        source.build_block([1, 0], &plan, 0x4e, project).unwrap()
    ));
    blocks.advance_frame(CTX970_OVERLAY_PASS_BIT, &[right, left]);
    assert_eq!(blocks.draw_order(), &[right, left]);
    assert_eq!(blocks.handle(right), Some(handle(1)));
    assert_eq!(blocks.handle(left), Some(handle(2)));
    let (pixels, outcome) = compose_and_read(
        &mut frame,
        &device,
        &queue,
        20,
        4,
        TerrainLayer::OverlayBlocks(&blocks),
    );
    assert!(outcome.terrain_drawn);
    let clear = [0u8, 0, 0, 0];
    let left_px = blend_over(clear, OverlayTexturePlan::pure_color_rgba(4, 1).unwrap());
    let right_px = blend_over(clear, OverlayTexturePlan::pure_color_rgba(2, 3).unwrap());
    for row in pixels.chunks_exact(20 * 4) {
        assert_eq!(row[..16 * 4], left_px.repeat(16));
        assert_eq!(row[16 * 4..], right_px.repeat(4));
    }
}

// 跨帧向量（TOBX-W，2026-12-10）：块 A 挂接后离开可见块带数帧，期间块 B
// 挂接并单独绘制，随后 A 重新入带。权威面=E-0299 事实①② raw e0299d
// `FUN_6f7374a0`（门后逐带项：零槽生成、重读非零才绘，非零槽离带不清）＋
// raw e0299e `FUN_6f7216e0`（唯一清零站：释放并写 0，仅生成体首调）＋
// `docs/evidence/e0299.md` TOB-W/TOBR-W 消费注记。消费窗零 REA job；合成
// 32×4 网格＋显式块 ID（A=11、B=27）＋纯色桶类；期望值由零桥钉值表
// （`pure_color_rgba`）推出，不取自本实现输出。逐帧期望（每帧 readback
// 四行同字节；A=屏 [0,16)、B=屏 [16,32)，逐行 128B）：
//   帧  旗标  带序      draw_order  句柄 A/B  逐行字节
//   f0  0x04  [A]       [A]         1/None    A色 clear
//   f1  0x04  [B]       [B]         1/2       clear B色
//   f2  0x04  []        []          1/2       clear clear
//   f3  0x00  [A,B]     []          1/2       clear clear
//   f4  0x04  [B,A]     [B,A]       1/2       A色 B色
//   f5  0x04  [A,B]     [A,B]       1/2       A色 B色
// A色=pure_color_rgba(4,1)=[ff,ff,ff,80]（plane0 字节 0x01→桶 4）经 R291
// alpha 色洗后=[80,80,80,80]；B色=pure_color_rgba(2,3)=[00,ff,00,ff]（字节
// 0x02→桶 2，α=ff 不变）；clear=[0;4]（Frame3d 透明黑 clear）。f1/f2 即 B
// 资源与绘制序的单独验证；f4 验 A 回场复用原句柄 1。
#[test]
fn gpu_block_out_of_band_frames_skip_draw_and_reentry_reuses_handle() {
    let Some((device, queue)) = warp_device() else {
        return;
    };
    let mut input = BlockInputs::new([8, 1], 0x0100_0001);
    for y in 0..4 {
        for x in 16..32 {
            // plane0=最低字节：0x02→桶 2（plan_b 只映射桶 2）。
            input.set(x, y, 0x0100_0002);
        }
    }
    let source = input.source();
    let project = |[x, y]: [u32; 2], _z| [x as f32 / 32.0, y as f32 / 4.0];
    let mut plan_a = OverlayTexturePlan::empty();
    plan_a.buckets[4] = Some(OverlayBucketTexture::PureColor { class: 1 });
    let mut plan_b = OverlayTexturePlan::empty();
    plan_b.buckets[2] = Some(OverlayBucketTexture::PureColor { class: 3 });

    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut blocks = OverlayBlockGpuSet::new(&device, &queue, format);
    let mut frame = Frame3d::new(&device, &queue, format);
    let [a, b] = [11, 27].map(OverlayBlockId);
    assert!(blocks.supply(
        a,
        source.build_block([0, 0], &plan_a, 0x4e, project).unwrap()
    ));
    assert!(blocks.supply(
        b,
        source.build_block([1, 0], &plan_b, 0x4e, project).unwrap()
    ));

    let clear = [0u8; 4];
    let a_color = blend_over(clear, OverlayTexturePlan::pure_color_rgba(4, 1).unwrap());
    let b_color = blend_over(clear, OverlayTexturePlan::pure_color_rgba(2, 3).unwrap());
    let expect_row = |left: [u8; 4], right: [u8; 4]| -> Vec<u8> {
        let mut row = left.repeat(16);
        row.extend_from_slice(&right.repeat(16));
        row
    };
    let expect_frame = |row: &[u8]| -> Vec<u8> { row.repeat(4) };

    // f0：A 首挂即绘；B 未挂接（屏右半保持 clear）。
    blocks.advance_frame(CTX970_OVERLAY_PASS_BIT, &[a]);
    assert_eq!(blocks.draw_order(), &[a]);
    assert_eq!(blocks.handle(a), Some(handle(1)));
    assert_eq!(blocks.handle(b), None);
    let (pixels, outcome) = compose_and_read(
        &mut frame,
        &device,
        &queue,
        32,
        4,
        TerrainLayer::OverlayBlocks(&blocks),
    );
    assert!(outcome.terrain_drawn);
    assert_eq!(pixels, expect_frame(&expect_row(a_color, clear)));

    // f1：A 离带第 1 帧——绘制序只剩 B；A 槽跨帧持留，重供被拒。
    blocks.advance_frame(CTX970_OVERLAY_PASS_BIT, &[b]);
    assert_eq!(blocks.draw_order(), &[b]);
    assert_eq!(blocks.handle(b), Some(handle(2)));
    assert_eq!(blocks.handle(a), Some(handle(1)));
    assert!(!blocks.supply(a, block_resources(0x01, 1)));
    let (pixels, outcome) = compose_and_read(
        &mut frame,
        &device,
        &queue,
        32,
        4,
        TerrainLayer::OverlayBlocks(&blocks),
    );
    assert!(outcome.terrain_drawn);
    assert_eq!(pixels, expect_frame(&expect_row(clear, b_color)));

    // f2：空带帧整帧不绘（Frame3d clear 恒黑），句柄不变。
    blocks.advance_frame(CTX970_OVERLAY_PASS_BIT, &[]);
    assert!(blocks.draw_order().is_empty());
    let (pixels, outcome) = compose_and_read(
        &mut frame,
        &device,
        &queue,
        32,
        4,
        TerrainLayer::OverlayBlocks(&blocks),
    );
    assert!(!outcome.terrain_drawn);
    assert_eq!(pixels, expect_frame(&expect_row(clear, clear)));
    assert_eq!(blocks.handle(a), Some(handle(1)));
    assert_eq!(blocks.handle(b), Some(handle(2)));

    // f3：关门帧带非空仍清绘制序（旗标 0x00，bit2 未置）。
    blocks.advance_frame(0, &[a, b]);
    assert!(blocks.draw_order().is_empty());
    let (pixels, outcome) = compose_and_read(
        &mut frame,
        &device,
        &queue,
        32,
        4,
        TerrainLayer::OverlayBlocks(&blocks),
    );
    assert!(!outcome.terrain_drawn);
    assert_eq!(pixels, expect_frame(&expect_row(clear, clear)));

    // f4：A 重新入带（带序 [B,A]）——复用原句柄 1 不重建；两块各自计划
    // （桶 4/类 1 与桶 2/类 3）同帧呈现；重供仍被拒。
    blocks.advance_frame(CTX970_OVERLAY_PASS_BIT, &[b, a]);
    assert_eq!(blocks.draw_order(), &[b, a]);
    assert_eq!(blocks.handle(a), Some(handle(1)));
    assert_eq!(blocks.handle(b), Some(handle(2)));
    assert!(!blocks.supply(b, block_resources(0x01, 3)));
    let (pixels, outcome) = compose_and_read(
        &mut frame,
        &device,
        &queue,
        32,
        4,
        TerrainLayer::OverlayBlocks(&blocks),
    );
    assert!(outcome.terrain_drawn);
    assert_eq!(pixels, expect_frame(&expect_row(a_color, b_color)));

    // f5：带序反转 [A,B]——绘制序随带序；屏区不相交，字节面不变。
    blocks.advance_frame(CTX970_OVERLAY_PASS_BIT, &[a, b]);
    assert_eq!(blocks.draw_order(), &[a, b]);
    assert_eq!(blocks.handle(a), Some(handle(1)));
    assert_eq!(blocks.handle(b), Some(handle(2)));
    let (pixels, outcome) = compose_and_read(
        &mut frame,
        &device,
        &queue,
        32,
        4,
        TerrainLayer::OverlayBlocks(&blocks),
    );
    assert!(outcome.terrain_drawn);
    assert_eq!(pixels, expect_frame(&expect_row(a_color, b_color)));
}
