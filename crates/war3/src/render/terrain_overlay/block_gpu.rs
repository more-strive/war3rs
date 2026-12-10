//! E-0299 事实②的逐块 GPU 挂接，复用覆盖层子格桶网格和绘制管线。
//!
//! raw e0299d：`FUN_6f7178d0` 在有子格入桶时建 CModel（`FUN_6f12a400`，
//! raw e0299e），写块 `+0x64` 后注册最多 20 个非空桶。这里以每块一份
//! `TerrainOverlayGpu` 承载挂接，用同一分派体收集本帧绘制序。
//!
//! 这是 NDC 验证入口。逐块网格及纯色桶计划显式供给，世界坐标投影、
//! 显示 plane0 实时生产及可见块带接线沿留。

use std::collections::HashMap;

use super::gpu::TerrainOverlayGpu;
use super::mesh::TerrainOverlayMesh;
use super::plan::OverlayTexturePlan;
use super::{submit_overlay_blocks, OverlayBlockHost, OverlayBlockId, OverlayModelHandle};
use crate::render::wgpu;

/// 单块子格网格（`TerrainOverlayMesh::build_subgrid`）和对应的纯色桶计划。
pub struct OverlayBlockResources {
    pub mesh: TerrainOverlayMesh,
    pub plan: OverlayTexturePlan,
    /// E-0252 ③ `storm406_bits`，显式供给验证管线。
    pub storm406_bits: u8,
}

/// 逐块挂接的 GPU 资源。实例随同一地形与设备跨帧持有。
pub struct OverlayBlockGpuSet<'a> {
    device: &'a wgpu::Device,
    queue: &'a wgpu::Queue,
    format: wgpu::TextureFormat,
    sources: HashMap<OverlayBlockId, OverlayBlockResources>,
    attached: HashMap<OverlayBlockId, (OverlayModelHandle, TerrainOverlayGpu)>,
    draw_order: Vec<OverlayBlockId>,
}

impl<'a> OverlayBlockGpuSet<'a> {
    pub fn new(
        device: &'a wgpu::Device,
        queue: &'a wgpu::Queue,
        format: wgpu::TextureFormat,
    ) -> Self {
        Self {
            device,
            queue,
            format,
            sources: HashMap::new(),
            attached: HashMap::new(),
            draw_order: Vec::new(),
        }
    }

    /// 供给或补供尚未挂接的块。返回 false 表示该块已有句柄。
    pub fn supply(&mut self, block: OverlayBlockId, resources: OverlayBlockResources) -> bool {
        if self.attached.contains_key(&block) {
            return false;
        }
        self.sources.insert(block, resources);
        true
    }

    pub fn format(&self) -> wgpu::TextureFormat {
        self.format
    }

    /// 逐帧消费显式输入。门关或空带也会清空上一帧的绘制序。
    pub fn advance_frame(&mut self, flags_970: u8, visible_band: &[OverlayBlockId]) {
        self.draw_order.clear();
        submit_overlay_blocks(flags_970, visible_band, self);
    }

    pub fn draw_order(&self) -> &[OverlayBlockId] {
        &self.draw_order
    }

    /// 按本帧块带顺序绘制各模型的非空桶。
    pub fn draw_band(&self, pass: &mut wgpu::RenderPass<'_>) {
        for block in &self.draw_order {
            self.attached[block].1.draw_all(pass);
        }
    }
}

impl OverlayBlockHost for OverlayBlockGpuSet<'_> {
    fn handle(&self, block: OverlayBlockId) -> Option<OverlayModelHandle> {
        self.attached.get(&block).map(|(handle, _)| *handle)
    }

    fn generate(&mut self, block: OverlayBlockId) {
        let Some(source) = self.sources.get(&block) else {
            return;
        };
        // raw e0299d 的 bVar2 门：至少一个子格入桶才建 CModel。
        if source.mesh.bucket_indices.iter().all(Vec::is_empty) {
            return;
        }
        let Ok(gpu) = TerrainOverlayGpu::new(
            self.device,
            self.queue,
            &source.mesh,
            self.format,
            &source.plan,
            &[],
            source.storm406_bits,
        ) else {
            return;
        };
        // 地形内局部句柄，账目只增长于成功挂接。
        let handle = OverlayModelHandle::new((self.attached.len() + 1) as u32)
            .expect("逐块 GPU 资源数超过非零句柄域");
        self.attached.insert(block, (handle, gpu));
        self.sources.remove(&block);
    }

    fn draw(&mut self, block: OverlayBlockId, handle: OverlayModelHandle) {
        if self.handle(block) == Some(handle) {
            self.draw_order.push(block);
        }
    }
}
