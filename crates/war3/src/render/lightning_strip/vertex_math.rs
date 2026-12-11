//! 闪电条带·顶点数学叶体双体转录（E13f／EV2 §4 全转录；
//! 2026-12-11 自 `lightning_strip.rs` 外移）。

// ── 顶点数学叶体双体转录（E13f；EV2 §4 全转录对拍 REA job ev_3a23c002…/ev_cad0beeb…） ──

/// **`FUN_6f1aa530(out=ECX, v=EDX, m=[esp+4])`**＝3×4 列主序矩阵×点含平移（E13f；
/// 体 [0x6f1aa530, 0x6f1aa5cd) 158 B，callees 空表双证，返回 EAX=out，RET 4）：
/// `out[i] = Σ_j m[j·3+i]·v[j] + m[9+i]`（i=0..2；第四列 m[9..11]＝平移，
/// E-0265 在档公式逐项对合）。
///
/// **累加序照抄体转录**（EV2 §4 全转录；j=1 项先行——i=0 段 `0x6f1aa54b
/// movss xmm1,[eax+0xc]`；i=1/2 段 j=0 项先行，单加法对 IEEE 可交换＝位型恒等，
/// 统一 j1 先形式）：`out[i] = ((m[3+i]·v1 + m[i]·v0) + m[6+i]·v2) + m[9+i]`
/// （通式 m[j·3+i]：j=0→m[i]、j=1→m[3+i]、j=2→m[6+i]）。
///
/// 条带体绘制中段 4×call（站 0x6f87ac67/acad/af44/af8f）指向本体；各调用点的
/// 操作数（矩阵/向量实例）未定谳＝不接线不猜测（缺席登记面）。
pub fn matrix_point_xform(v: &[f32; 3], m: &[f32; 12]) -> [f32; 3] {
    let mut out = [0.0f32; 3];
    for i in 0..3 {
        let acc = m[3 + i] * v[1] + m[i] * v[0];
        let acc = acc + m[6 + i] * v[2];
        out[i] = acc + m[9 + i];
    }
    out
}

/// **`FUN_6f1ab2d0(M=ECX, v=[esp+4])`**＝平移列累加＝T(v)·M 复合的平移增量式
/// （E13f；体 [0x6f1ab2d0, 0x6f1ab365) 150 B，写站恰 [ecx+0x24/0x28/0x2c] 三条
/// ＝M[9..11]，RET 4；E-0235『平移列+=M·v』／E-0302『M←T(−P)·M 内联同体』对合）：
/// `M[9+i] += Σ_j M[j·3+i]·v[j]`，累加序与 [`matrix_point_xform`] 同形
/// （体转录 `0x6f1ab2d6 movss xmm1,[ecx+0xc]` 族 j1 先：
/// `M[9+i] = ((M[3+i]·v1 + M[i]·v0) + M[6+i]·v2) + M[9+i]`）。
///
/// 基九元 M[0..9] 零触碰；域分立双模型注记：`game_hud::minimap` 对同址体持
/// E-0333 语义级模型（经 FUN_6f0d0c20 复合的状态块视图），本模块＝e0313o 体级
/// 逐指令位型——收敛评估归重复点欠账登记（不改他窗文件）。条带体绘制尾段
/// 1×call（站 0x6f87b041）指向本体，操作数未定谳不接线。
pub fn translate_column_accum(m: &mut [f32; 12], v: &[f32; 3]) {
    for i in 0..3 {
        let acc = m[3 + i] * v[1] + m[i] * v[0];
        let acc = acc + m[6 + i] * v[2];
        m[9 + i] = acc + m[9 + i];
    }
}
