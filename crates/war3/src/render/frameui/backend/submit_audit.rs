//! E-0234 提交带审计派生面（纯函数零 wgpu 改动）。

use super::*;

// ---------------------------------------------------------------------------
// 提交带审计面（E-0234 提交带班消费——2026-11-15 审计刀；从 DrawList 派生
// 原版提交记账的等价形状，纯函数零 wgpu 路径改动）
// ---------------------------------------------------------------------------

/// 单纹理段的原版绘制调用形状（E-0234 k..l 事实2 GL 槽 28 发射面）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubmitRunAuditE0234 {
    /// [`DrawList::textures`] 下标。
    pub texture: u32,
    /// `mode=PRIM_GL_MODE[TRIANGLES]=4`（GL_TRIANGLES）。
    pub mode: u32,
    /// 索引数＝段内 quad 数×6（E-0224③ 六索引模板 {0,1,2,0,2,3}=两三角）。
    pub index_count: u32,
    /// 索引型恒 0x1403=GL_UNSIGNED_SHORT（u16 索引域）。
    pub index_type: u32,
    /// glFinish 门读数（`[0x504]&0x20==0`→开——模型输入，设备域供给）。
    pub finish_gate_open: bool,
}

/// 一帧 DrawList 的原版提交记账审计（基类统计域+逐段发射形状）。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SubmitAuditE0234 {
    /// 基类统计（`SubmitBandStats`：+0x5c 绘制数/+0x60 图元数/+0x64 调用数）。
    pub stats: crate::render::device::SubmitBandStats,
    /// 逐纹理段发射形状（painter 序=texture_runs 产出序）。
    pub runs: Vec<SubmitRunAuditE0234>,
}

/// 从 DrawList 派生原版提交记账等价形状（E-0234 提交带班证据链：
/// 每帧一次提交区间 `band_begin(1)`；每连续同纹理段一次纹理提交
/// `tex_submit_stage(TRIANGLES, 段×6)`+`core`（图元=段×2——六索引/3）；
/// 发射面=GL 槽 28 形状〔mode/count/0x1403〕。**审计派生面，非 wgpu 路径
/// 仪表化**——重建管线自身的绘制经 wgpu；本函数镜像原版记账代数）。
/// `flag_504_20`=glFinish 门设备读数（输入供给）。
pub fn submit_audit_e0234(list: &DrawList, flag_504_20: bool) -> SubmitAuditE0234 {
    use crate::render::device::{gl_draw_elements_e0234, PrimKind};
    let mut audit = SubmitAuditE0234::default();
    audit.stats.band_begin_05c(1); // 提交区间进（帧一次）
    for run in texture_runs(list, MAX_QUADS_PER_BATCH) {
        let index_count = run.count * 6;
        audit
            .stats
            .tex_submit_stage_074_078(PrimKind::Triangles as u32, index_count);
        let _ = audit.stats.tex_submit_core_060_064(); // 域内恒 Some
        let call = gl_draw_elements_e0234(
            PrimKind::Triangles as u32,
            index_count,
            run.start * 6, // 帧内索引元素偏移（设备指针域=模型输入注记）
            flag_504_20,
        )
        .expect("TRIANGLES 恒域内");
        audit.runs.push(SubmitRunAuditE0234 {
            texture: run.texture,
            mode: call.mode,
            index_count: call.count,
            index_type: call.index_type,
            finish_gate_open: call.finish_gate_open,
        });
    }
    audit
}
