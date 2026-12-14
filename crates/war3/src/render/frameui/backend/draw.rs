//! FramePipeline bind group 构建、pass 绘制与离屏 RGBA8 渲染。

use super::*;

impl FramePipeline {
    /// 按逐纹理 AlphaMode 选管（E-0085⑤ 六档域：1=ALPHAKEY（色键 discard
    /// 192/255）/2=BLEND/3=ADD（加色）；0/缺省=不透明——0=DISABLE 引擎双
    /// Disable 面；合成纯色载体档 [`SOLID_FILL_BLEND_MODE`]〔产品内建值，
    /// 非原版枚举〕走载体管线；**4/5（MODULATE/MODULATE2X）＝承载沿留走
    /// 不透明臂**——引擎 RGB 语义=(DST_COLOR,ZERO)→src×dst／(DST_COLOR,
    /// SRC_COLOR)→2·src·dst＝目的缓冲反馈乘（含场景内容），两段合成 UI 层
    /// 目标不含场景＝架构不可达（E-0234 表对档 4/5 在库＋语料零声明，
    /// e0223 消费注记九登记））。
    fn pipeline_for_mode(&self, mode: u8) -> &wgpu::RenderPipeline {
        match mode {
            1 => &self.pipeline_alphakey,
            2 => &self.pipeline_blend2,
            3 => &self.pipeline_add,
            SOLID_FILL_BLEND_MODE => &self.pipeline_solid_fill,
            _ => &self.pipeline,
        }
    }

    /// 单纹理 bind group（寻址按纹理生产端 flags 分流：平铺位→REPEAT——
    /// E-0223⑤；flags 表缺席〔外部手构列表〕＝缺省 0x11=CLAMP_TO_EDGE）。
    /// 全部建组面的单源构造体（刀C：稠密/惰性两入口共用；刀D：直绘跨帧
    /// 缓存路径〔`crate::render::gpu_ui`〕经 pub(crate) 消费）。
    pub(crate) fn bind_group_for_texture(
        &self,
        device: &wgpu::Device,
        tex: &wgpu::Texture,
        flags: u8,
    ) -> wgpu::BindGroup {
        let sampler = if flags & UI_TEXTURE_FLAGS_TILE_BITS != 0 {
            &self.sampler_repeat
        } else {
            &self.sampler
        };
        let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("war3-s2-frameui-bg"),
            layout: &self.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(sampler),
                },
            ],
        })
    }

    /// 每纹理 bind group（全表稠密面）。[`FramePipeline::render_list_to_rgba8`]
    /// 的共用面；纹理下标越界返回 [`FrameRenderError::TextureMissing`]。
    /// 在窗直绘路径走 [`FramePipeline::bind_groups_for_indices`]（runs 引用
    /// 面惰性建组，刀C）。
    pub fn bind_groups_for(
        &self,
        device: &wgpu::Device,
        list: &DrawList,
        textures: &[wgpu::Texture],
    ) -> Result<Vec<wgpu::BindGroup>, FrameRenderError> {
        check_texture_bounds(list, textures)?;
        let mut bind_groups = Vec::with_capacity(textures.len());
        for (i, tex) in textures.iter().enumerate() {
            let flags = list
                .texture_flags
                .get(i)
                .copied()
                .unwrap_or(UI_TEXTURE_FLAGS_BASE);
            bind_groups.push(self.bind_group_for_texture(device, tex, flags));
        }
        Ok(bind_groups)
    }

    /// 指定下标集的 bind group（runs 引用面惰性建组，资源生命周期刀C）：
    /// `indices` 与返回序一一对应——直绘路径只为
    /// [`run_texture_indices`] 实际引用的纹理建组，未引用表项（atlas 页集
    /// 等）零对象创建。像素契约：未引用纹理的 bind group 属「创建未绑定」
    /// 对象，不创建不改变输出帧（测试承载）。采样器分流/flags 语义与
    /// [`FramePipeline::bind_groups_for`] 单源（[`FramePipeline::
    /// bind_group_for_texture`]）。
    pub fn bind_groups_for_indices(
        &self,
        device: &wgpu::Device,
        list: &DrawList,
        textures: &[wgpu::Texture],
        indices: &[u32],
    ) -> Result<Vec<wgpu::BindGroup>, FrameRenderError> {
        let mut bind_groups = Vec::with_capacity(indices.len());
        for &i in indices {
            let tex = textures
                .get(i as usize)
                .ok_or(FrameRenderError::TextureMissing { index: i })?;
            let flags = list
                .texture_flags
                .get(i as usize)
                .copied()
                .unwrap_or(UI_TEXTURE_FLAGS_BASE);
            bind_groups.push(self.bind_group_for_texture(device, tex, flags));
        }
        Ok(bind_groups)
    }

    /// 在**已开的 render pass** 上按预计算纹理段直绘（直接绘制路径核心，
    /// [`crate::render::gpu_ui`] 消费）：绑定顶点/索引 buffer，逐段换绑+
    /// `draw_indexed`；**逐段按 [`DrawList::texture_modes`] 选管**（段内同
    /// 纹理⇒同 AlphaMode——E-0223 批记录逐纹理携带同构；mode 0=不透明/
    /// 1=ALPHAKEY/2=BLEND/3=ADD/0xff=载体，4/5 沿留走不透明臂）。`bind_groups`＝按下标稀疏表（`textures.len()` 槽位，
    /// `None`=未建组——本帧未引用；run 引用到 `None` 槽＝纹理下标越界，
    /// 返回 [`FrameRenderError::TextureMissing`]）；`modes`＝逐纹理 AlphaMode
    /// 表（短/缺＝全 0）；`runs` 由调用方经 [`texture_runs_into`] 预计算
    /// （painter 序保持）；`index_count`＝已写入索引数（0=仅绑定不绘制）。
    pub fn draw_runs_into_pass(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        runs: &[TextureRun],
        bind_groups: &[Option<wgpu::BindGroup>],
        vertex_buffer: &wgpu::Buffer,
        index_buffer: &wgpu::Buffer,
        index_count: u32,
        modes: &[u8],
    ) -> Result<(), FrameRenderError> {
        pass.set_vertex_buffer(0, vertex_buffer.slice(..));
        pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint16);
        if index_count == 0 {
            return Ok(());
        }
        for run in runs {
            let bg = bind_groups
                .get(run.texture as usize)
                .and_then(|slot| slot.as_ref())
                .ok_or(FrameRenderError::TextureMissing { index: run.texture })?;
            let mode = modes.get(run.texture as usize).copied().unwrap_or(0);
            pass.set_pipeline(self.pipeline_for_mode(mode));
            pass.set_bind_group(0, bg, &[]);
            let first = run.start * 6;
            let end = first + run.count * 6;
            pass.draw_indexed(first..end.min(index_count), 0, 0..1);
        }
        Ok(())
    }

    /// 把 `list` 光栅化到 `width×height` offscreen 目标并 read back RGBA8
    /// 行主序字节（顶行在前）。`textures` 与 [`DrawList::textures`] 下标对应
    /// （经 [`upload_rgba8_mips`] 上传）。清屏色透明 (0,0,0,0)＝**验证面约定**
    /// （α>0 覆盖度口径的消费方 runtime_host/game_hud 依赖透明底）；呈现环
    /// 清屏契约（不透明黑 0xff000000，E-0142⑦）由 shell `CLEAR_COLOR` 承载，
    /// 直绘路径经 `clear` 参数对拍时取同值。
    ///
    /// 这是**离屏+read back 验证面**（WARP 逐位口径，ADR-0002 审定点②）；
    /// 在窗/任意目标直绘（无 read back）走 [`crate::render::gpu_ui`]。
    pub fn render_list_to_rgba8(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        list: &DrawList,
        textures: &[wgpu::Texture],
        width: u32,
        height: u32,
    ) -> Result<Vec<u8>, FrameRenderError> {
        // 顶点/索引（CPU 预换算 NDC；像素空间顶行在上）。
        let (verts, indices) = assemble_quad_geometry(list, width as f32, height as f32);
        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-s2-frameui-vb"),
            size: verts.len().max(1) as u64 * 4,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let index_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-s2-frameui-ib"),
            size: indices.len().max(1) as u64 * 2,
            usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        if !verts.is_empty() {
            let mut bytes = Vec::with_capacity(verts.len() * 4);
            for f in &verts {
                bytes.extend_from_slice(&f.to_le_bytes());
            }
            queue.write_buffer(&vertex_buffer, 0, &bytes);
        }
        if !indices.is_empty() {
            let mut bytes = Vec::with_capacity(indices.len() * 2);
            for i in &indices {
                bytes.extend_from_slice(&i.to_le_bytes());
            }
            queue.write_buffer(&index_buffer, 0, &bytes);
        }
        // 每纹理 bind group（寻址按生产端 flags 分流——共用面，见
        // bind_groups_for）。
        let bind_groups = self.bind_groups_for(device, list, textures)?;
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("war3-s2-frameui-offscreen"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("war3-s2-frameui-enc"),
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("war3-s2-frameui-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target.create_view(&wgpu::TextureViewDescriptor::default()),
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.0,
                            g: 0.0,
                            b: 0.0,
                            a: 0.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_vertex_buffer(0, vertex_buffer.slice(..));
            pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint16);
            for (i, quad) in list.quads.iter().enumerate() {
                let bg = bind_groups.get(quad.texture as usize).ok_or(
                    FrameRenderError::TextureMissing {
                        index: quad.texture,
                    },
                )?;
                let mode = list
                    .texture_modes
                    .get(quad.texture as usize)
                    .copied()
                    .unwrap_or(0);
                pass.set_pipeline(self.pipeline_for_mode(mode));
                pass.set_bind_group(0, bg, &[]);
                pass.draw_indexed((i * 6) as u32..(i * 6 + 6) as u32, 0, 0..1);
            }
        }
        let bytes_per_row = width * 4;
        let padded = bytes_per_row.next_multiple_of(256);
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("war3-s2-frameui-readback"),
            size: (padded as u64) * height as u64,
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
        slice.map_async(wgpu::MapMode::Read, |_| {});
        device
            .poll(wgpu::PollType::Wait {
                submission_index: None,
                timeout: None,
            })
            .map_err(|_| FrameRenderError::MapFailed)?;
        let data = slice
            .get_mapped_range()
            .map_err(|_| FrameRenderError::MapFailed)?;
        let mut out = Vec::with_capacity((bytes_per_row * height) as usize);
        for row in 0..height as usize {
            let start = row * padded as usize;
            out.extend_from_slice(&data[start..start + bytes_per_row as usize]);
        }
        drop(data);
        readback.unmap();
        Ok(out)
    }
}
