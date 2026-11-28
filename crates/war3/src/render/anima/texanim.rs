//! TXAN 纹理动画矩阵（E-0303 第 59 轮事实㉔、第 62 轮落码契约 11「采样侧」；矩阵环 `FUN_6f77c730`）。
//! `anima.rs` 已超 1000 行——矩阵代数落本子模块；消费端（每趟逐层的层标签门）见
//! [`crate::render::layer_anim`]。
//!
//! **证据契约（`docs/evidence/e0303.md`「落码契约（第 62 轮更新）」第 11 条；本面只做消费）**：
//! - 矩阵 i（i＝层纹理动画号）＝单位阵 → KTAR 有采样 ⇒ `out ← T(−p)·S(q)·T(p)·out` → KTAS 有采样 ⇒
//!   `out ← T(−p)·D(s)·T(p)·out` → KTAT 有采样 ⇒ `out ← T(t)·out`，p=(0.5,0.5,0)；三轨采样规则＝节点轨
//!   （[`locate`]＋[`eval_quat`]／[`eval_vec3`]；域内无键／线型>3 不施加；全局轨取累加钟）；每帧重算，无跨帧状态。
//! - 数域＝引擎式 12 浮点：行主序 3×4、行向量约定（三个基向量行＋平移行），与节点矩阵同一代数（`out ← A·out`）。
//!   `S(q)`＝`anima::quat_to_mat3` 的 9 元按行主序读（引擎 `this←S·this` 的行向量形；E-0302 第 57 轮已对拍）。
//! - **UV 作用式**（事实㊷；GL `glTexCoordPointer(2,…)`×`glLoadMatrixf` 展开阵）：行向量 (s,t,0,1)·M4×4 取 x,y ⇒
//!   `(s', t') = (s·m0 + t·m3 + m9, s·m1 + t·m4 + m10)`，float32；第三分量与投影除法皆无。
//! - 验收：`tests/menu_texanim_e0303.rs`（`evidence/summaries/e0303-txan-emu.txt` L 节 15 条的引擎执行读数）。
//!
//! **边界（如实，未证处不外推）**：D3D 路径的作用式不立论（事实㊸）；菜单三条轨皆只有 KTAT（旋转／缩放臂按
//! 事实㉔ 的公式实现、无在档验收向量）；同层 KTAT＋KMTF 并存的消费序未取（语料无例）。

use crate::model::{KeyTrackF32, TextureAnimation};
use crate::render::anima::{
    eval_quat, eval_vec3, frame_ranges, locate, quat_to_mat3, SeqTime, TrackRange,
};

/// 引擎式 12 浮点矩阵（行主序 3×4，行向量约定）。
pub type TexAnimMat = [f32; 12];

/// 3×4 单位阵（`0x6fb66e48`）。
pub const TEXANIM_IDENTITY: TexAnimMat =
    [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0];

/// 旋转／缩放的枢轴 p=(0.5,0.5,0)。
const PIVOT: [f32; 3] = [0.5, 0.5, 0.0];

/// `A·B`（`FUN_6f1aa2b0`：out=A·B）：3×3 相乘；平移行＝A 平移行·B 的 3×3＋B 平移行。
fn mul34(a: &TexAnimMat, b: &TexAnimMat) -> TexAnimMat {
    let mut o = [0.0f32; 12];
    for i in 0..3 {
        for j in 0..3 {
            o[i * 3 + j] = a[i * 3] * b[j] + a[i * 3 + 1] * b[3 + j] + a[i * 3 + 2] * b[6 + j];
        }
    }
    for j in 0..3 {
        o[9 + j] = a[9] * b[j] + a[10] * b[3 + j] + a[11] * b[6 + j] + b[9 + j];
    }
    o
}

/// `T(v)·m`（`FUN_6f1ab2d0`：平移行 += v·R）。
fn translate(m: &TexAnimMat, v: [f32; 3]) -> TexAnimMat {
    let mut o = *m;
    for j in 0..3 {
        o[9 + j] = m[9 + j] + v[0] * m[j] + v[1] * m[3 + j] + v[2] * m[6 + j];
    }
    o
}

/// `S(q)·m`（`FUN_6f1aac70`：M ← S(q)·M；S＝按 (x,y,z,w) 读的旋转阵的行向量形）。
fn rotate(m: &TexAnimMat, q: &[f32; 4]) -> TexAnimMat {
    let r = quat_to_mat3(q);
    let mut s = TEXANIM_IDENTITY;
    for i in 0..3 {
        for j in 0..3 {
            s[i * 3 + j] = r[i * 3 + j];
        }
    }
    mul34(&s, m)
}

/// `D(v)·m`（`FUN_6f780230`→`FUN_6f1ab240`：行 i ×= v_i）。
fn scale(m: &TexAnimMat, v: &[f32; 3]) -> TexAnimMat {
    let mut o = *m;
    for i in 0..3 {
        for j in 0..3 {
            o[i * 3 + j] = m[i * 3 + j] * v[i];
        }
    }
    o
}

/// 纹理动画三轨（KTAR／KTAS／KTAT）的逐序列帧范围（契约 1：非全局轨建；全局轨＝空表）。
pub fn texanim_ranges(anim: &TextureAnimation, sequences: &[(u32, u32)]) -> [Vec<TrackRange>; 3] {
    let r = |k: &Option<KeyTrackF32>| {
        k.as_ref()
            .filter(|k| k.global_seq_id == 0xffff_ffff)
            .map_or_else(Vec::new, |k| frame_ranges(&k.frames, sequences))
    };
    [r(&anim.rotation), r(&anim.scale), r(&anim.translation)]
}

/// 节点轨采样（域内无键／零键轨／线型>3 ⇒ `None`＝不施加）。
fn sample_vec3(
    k: &Option<KeyTrackF32>,
    ranges: &[TrackRange],
    sequences: &[(u32, u32)],
    ctx: &SeqTime,
) -> Option<[f32; 3]> {
    let k = k.as_ref().filter(|k| k.dim() == 3)?;
    let site = locate(k, ranges, sequences, ctx)?;
    let v = eval_vec3(k, &site)?;
    Some([v[0], v[1], v[2]])
}

fn sample_quat(
    k: &Option<KeyTrackF32>,
    ranges: &[TrackRange],
    sequences: &[(u32, u32)],
    ctx: &SeqTime,
) -> Option<[f32; 4]> {
    let k = k.as_ref().filter(|k| k.dim() == 4)?;
    let site = locate(k, ranges, sequences, ctx)?;
    eval_quat(k, &site)
}

/// 契约 11「采样侧」：纹理动画 i 的本帧 3×4 矩阵（`FUN_6f77c730(文档记录, 定位槽记录, 出参)`）。
pub fn texanim_matrix(
    anim: &TextureAnimation,
    ranges: &[Vec<TrackRange>; 3],
    sequences: &[(u32, u32)],
    ctx: &SeqTime,
) -> TexAnimMat {
    let mut out = TEXANIM_IDENTITY;
    if let Some(q) = sample_quat(&anim.rotation, &ranges[0], sequences, ctx) {
        out = translate(
            &rotate(&translate(&out, PIVOT), &q),
            [-PIVOT[0], -PIVOT[1], -PIVOT[2]],
        );
    }
    if let Some(s) = sample_vec3(&anim.scale, &ranges[1], sequences, ctx) {
        out = translate(
            &scale(&translate(&out, PIVOT), &s),
            [-PIVOT[0], -PIVOT[1], -PIVOT[2]],
        );
    }
    if let Some(t) = sample_vec3(&anim.translation, &ranges[2], sequences, ctx) {
        out = translate(&out, t);
    }
    out
}

/// 契约 11「UV 作用式」（事实㊷）：`(s', t') = (s·m0 + t·m3 + m9, s·m1 + t·m4 + m10)`，float32。
pub fn apply_texanim(m: &TexAnimMat, uv: [f32; 2]) -> [f32; 2] {
    [
        uv[0] * m[0] + uv[1] * m[3] + m[9],
        uv[0] * m[1] + uv[1] * m[4] + m[10],
    ]
}
