//! DrawList CPU 几何装配、纹理分批与越界预检。

use super::super::*;

/// DrawList → 顶点/索引载荷（CPU 预换算 NDC；像素空间顶行在上）——
/// [`FramePipeline::render_list_to_rgba8`]（离屏+read back 面）与直接绘制
/// 路径（[`crate::render::gpu_ui`]）共用的几何装配面。顶点布局=pos+UV+
/// 顶点色（8 float/顶点），4 顶点+6 索引/quad；索引 u16 ⇒ 单批上限
/// 16384 quad（[`MAX_QUADS_PER_BATCH`] 承载，超限列表由调用方分段绘制）。
pub fn assemble_quad_geometry(list: &DrawList, vp_w: f32, vp_h: f32) -> (Vec<f32>, Vec<u16>) {
    let mut verts: Vec<f32> = Vec::with_capacity(list.quads.len() * 32);
    let mut indices: Vec<u16> = Vec::with_capacity(list.quads.len() * 6);
    assemble_quad_geometry_into(list, vp_w, vp_h, &mut verts, &mut indices);
    (verts, indices)
}

/// [`assemble_quad_geometry`] 的复用承载面（资源生命周期刀B，纯工程零
/// 语义改动）：清空并复用调用方缓冲容量（帧循环稳态零堆分配——直绘路径
/// [`crate::render::gpu_ui::GpuUiRenderer`] 的持久 scratch 消费面）。逐
/// quad 算术与返回值版**单点同源**（返回值版即本函数包装），输出逐字节
/// 相等由测试承载。
pub fn assemble_quad_geometry_into(
    list: &DrawList,
    vp_w: f32,
    vp_h: f32,
    verts: &mut Vec<f32>,
    indices: &mut Vec<u16>,
) {
    verts.clear();
    indices.clear();
    verts.reserve(list.quads.len() * 32);
    indices.reserve(list.quads.len() * 6);
    for quad in &list.quads {
        debug_assert!(
            verts.len() / 8 <= u16::MAX as usize - 4,
            "u16 索引域：单批 >16384 quad 须由 texture_runs 分段"
        );
        let base = (verts.len() / 8) as u16;
        let [x0, y0, x1, y1] = quad.dst;
        let [uv_tl, uv_tr, uv_br, uv_bl] = quad.corner_uvs();
        let corners = [
            (x0, y0, uv_tl[0], uv_tl[1]),
            (x1, y0, uv_tr[0], uv_tr[1]),
            (x1, y1, uv_br[0], uv_br[1]),
            (x0, y1, uv_bl[0], uv_bl[1]),
        ];
        for (px, py, u, v) in corners {
            verts.push((px / vp_w) * 2.0 - 1.0); // NDC x
            verts.push(1.0 - (py / vp_h) * 2.0); // NDC y（顶行在上 → 翻转）
            verts.push(u);
            verts.push(v);
            verts.extend_from_slice(&quad.color);
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

/// 连续同纹理绘制段（直接绘制路径的批量面）。**painter 序保持**：段按
/// DrawList 序扫描产出，段内/段间顺序均不变——同纹理连续 quad 合并为一次
/// draw call，与逐 quad 绘制在无混合（S1 先例）/无深度（FramePipeline 面）
/// 下逐位等价；纹理交替处不合并（bind group 换绑即分段）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextureRun {
    /// [`DrawList::textures`] 下标。
    pub texture: u32,
    /// 段首 quad 下标。
    pub start: u32,
    /// 段内 quad 数。
    pub count: u32,
}

/// u16 索引域单批 quad 上限（4 顶点/quad ⇒ 65536/4）。
pub const MAX_QUADS_PER_BATCH: usize = 16384;

/// 扫描 DrawList 产出连续同纹理绘制段（`max_quads_per_batch` 上限切段，
/// 防御取 `max(1)`）。纯函数。
pub fn texture_runs(list: &DrawList, max_quads_per_batch: usize) -> Vec<TextureRun> {
    let mut runs = Vec::new();
    texture_runs_into(list, max_quads_per_batch, &mut runs);
    runs
}

/// [`texture_runs`] 的复用承载面（资源生命周期刀C：直绘路径持久 scratch
/// 消费，clear+容量复用；扫描算术与返回值版单点同源）。
pub fn texture_runs_into(list: &DrawList, max_quads_per_batch: usize, out: &mut Vec<TextureRun>) {
    let max = (max_quads_per_batch.max(1)) as u32;
    out.clear();
    out.reserve(list.quads.len().min(16));
    for (i, quad) in list.quads.iter().enumerate() {
        let i = i as u32;
        match out.last_mut() {
            Some(run)
                if run.texture == quad.texture && run.count < max && run.start + run.count == i =>
            {
                run.count += 1;
            }
            _ => out.push(TextureRun {
                texture: quad.texture,
                start: i,
                count: 1,
            }),
        }
    }
}

/// runs 实际引用的纹理下标去重序（首见序；资源生命周期刀C 的惰性建组面
/// ——纹理表含未被本帧引用的项〔atlas 页集等〕时只为引用项建 bind
/// group）。纯函数。
pub fn run_texture_indices(runs: &[TextureRun]) -> Vec<u32> {
    let mut indices = Vec::new();
    run_texture_indices_into(runs, &mut indices);
    indices
}

/// [`run_texture_indices`] 的复用承载面（刀C：直绘路径持久 scratch 消费，
/// clear+容量复用；去重序与返回值版单点同源）。
pub fn run_texture_indices_into(runs: &[TextureRun], out: &mut Vec<u32>) {
    out.clear();
    for run in runs {
        if !out.contains(&run.texture) {
            out.push(run.texture);
        }
    }
}

/// quad 纹理下标越界预检（绘制前统一暴露，与逐 quad 路径同错误面：取
/// painter 序首个越界 quad 的下标）。刀C：稠密/惰性两建组入口单源。
pub(crate) fn check_texture_bounds(
    list: &DrawList,
    textures: &[wgpu::Texture],
) -> Result<(), FrameRenderError> {
    if let Some(quad) = list
        .quads
        .iter()
        .find(|q| q.texture as usize >= textures.len())
    {
        return Err(FrameRenderError::TextureMissing {
            index: quad.texture,
        });
    }
    Ok(())
}

/// DrawList 光栅化失败原因。
#[derive(Debug)]
pub enum FrameRenderError {
    /// quad 纹理下标越界（DrawList 与纹理表不一致）。
    TextureMissing { index: u32 },
    /// read back 映射失败（设备/适配器异常；无头 WARP 下不应出现）。
    MapFailed,
}
