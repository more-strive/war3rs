//! 对局逐实例姿态面（E-0332 消费注记二：契约 7 采样核的顶点流出口＋逐实例绘制；2026-12-05 UANIM-2）。
//!
//! 姿态字节与本渲染器顶点缓冲同形（步长 [`POSE_VERTEX_STRIDE`]＝`{pos3,uv2,light4}`）——由
//! [`crate::render::entity_render::skin_pose`]（E-0332 落码契约 7 采样核，与有状态快照同单一源）
//! 按采样上下文求一帧、交调用方自持的顶点缓冲承载；绘制＝[`Model3dRenderer::draw_pose_instance`]
//! （管线／索引缓冲／部件实例 bind group／实例 uniform 段动态偏移沿实例路既有对象，只换顶点流）。
//! UV＝绑定姿态原值；灯项恒 `[1;4]`＝实例路着色关的现行承载。
//!
//! 承载边界（[`Model3dRenderer::pose_vertex_bytes`] 返 `None`＝不产姿态字节，调用方回退共享顶点缓冲）：
//! 无骨架；场景着色开启（逐顶点灯项属菜单模型批路径）；含纹理动画层（UV 纹理矩阵逐帧改写）；
//! 采样序列号越本模型序列数。**菜单路径零改动**：本面只读渲染器既有字段，不写渲染器状态。

use crate::render::anima::SeqTime;
use crate::render::wgpu;

use super::pipeline::VERTEX_STRIDE;
use super::shading::pack_vertex;
use super::Model3dRenderer;

/// 逐实例姿态顶点流步长（字节）＝渲染器顶点缓冲步长 `{pos3,uv2,light4}`。
pub const POSE_VERTEX_STRIDE: usize = VERTEX_STRIDE as usize;

impl Model3dRenderer {
    /// 姿态顶点字节数（`顶点数 × [`POSE_VERTEX_STRIDE`]`）；无骨架＝0。
    pub fn pose_vertex_len(&self) -> usize {
        if self.has_skeleton() {
            self.bind_pose.len() * POSE_VERTEX_STRIDE
        } else {
            0
        }
    }

    /// 按采样上下文求一帧姿态的顶点字节流（模型局部域；放置由实例 uniform 段承载）。
    /// 返 `None` 的边界见模块头。
    pub fn pose_vertex_bytes(&self, ctx: &SeqTime) -> Option<Vec<u8>> {
        let skinned = self.sample_pose_vertices(ctx)?;
        Some(self.pack_pose_vertices(&skinned))
    }

    pub(in crate::render) fn sample_pose_vertices(&self, ctx: &SeqTime) -> Option<Vec<[f32; 3]>> {
        let skeleton = self.instance_pose_skeleton(ctx)?;
        let (_, skinned) = crate::render::entity_render::skin_pose(
            skeleton,
            &self.vertex_nodes,
            &self.bind_pose,
            ctx,
        );
        Some(skinned)
    }

    pub(super) fn instance_pose_skeleton(
        &self,
        ctx: &SeqTime,
    ) -> Option<&crate::render::anima::Skeleton> {
        let skeleton = self.skeleton.as_ref()?;
        (!self.shading_on && !self.layer_anim.has_texanim() && ctx.seq < skeleton.sequences().len())
            .then_some(skeleton)
    }

    pub(in crate::render) fn pack_pose_vertices(&self, skinned: &[[f32; 3]]) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(skinned.len() * POSE_VERTEX_STRIDE);
        for (p, v) in skinned.iter().zip(&self.bind_pose) {
            pack_vertex(&mut bytes, *p, [v[3], v[4]], [1.0; 4]);
        }
        bytes
    }

    /// 逐实例姿态绘制（调用方持 pass）：顶点流取 `vertex`，实例 uniform 段下标 `instance`
    /// （须与 [`Self::write_instance_uniforms`] 的段序一致——该实例在其渲染器绘制清单里的位置）。
    pub fn draw_pose_instance<'p>(
        &self,
        pass: &mut wgpu::RenderPass<'p>,
        vertex: &wgpu::Buffer,
        instance: u32,
    ) {
        self.emit_instances(pass, 1, Some(vertex), Some(instance), None);
    }

    /// 逐实例姿态绘制的分相形（HUD-CONSOLEFIX 2026-12-14 R329；`phase` 语义与
    /// 相序见 [`super::DrawPhase`]）——只发射归属该相的部件，实参同
    /// [`Self::draw_pose_instance`]。
    pub fn draw_pose_instance_phase<'p>(
        &self,
        pass: &mut wgpu::RenderPass<'p>,
        vertex: &wgpu::Buffer,
        instance: u32,
        phase: super::DrawPhase,
    ) -> usize {
        self.emit_instances(pass, 1, Some(vertex), Some(instance), Some(phase))
    }
}
