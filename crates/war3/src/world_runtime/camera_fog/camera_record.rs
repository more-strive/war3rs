//! 场景相机记录（mdx CAMS→CCamera 轨记录）eye/up 源域公式纯函数核
//! （CAM-FINISH-W 2026-12-12；E-0323 增补 CAM-EV3 ②＋E-0295 事实⑲ 消费；
//! 消费窗零 REA job——CAM-EV3 R263 取证面在库直读）。
//!
//! 证据锚：
//! - E-0323 增补 CAM-EV3「增补事实（④ eye 侧噪声应用段＝定谳）」第二钉：
//!   `FUN_6f18f9d0`＝mdx 相机记录眼球位公式（33 指令）
//!   `out = at(rec+0x64/68/6c) − d(rec+0x8c)·(cosA6·cosA0, sinA6·cosA0,
//!   sinA0)`；记录域 +0xf0/+0xf4＝cos/sin a0、+0x168/+0x16c＝cos/sin a6
//!   ＝E-0295 事实⑲ 同一记录域读法；a0↔俯仰/AOA、a6↔偏航/ROTATION
//!   记录路径钉死，a5↔ROLL 仅入 up 式。
//! - E-0295 事实⑲（docs/evidence/e0295.md）：up 一般式＝三角度轨三角组合
//!   （对 `FUN_6f190210` 浮点段的符号演算，摘要 A18）：`up.x =
//!   sin(a5)·sin(a6) − sin(a0)·cos(a5)·cos(a6)`、`up.y = −sin(a5)·cos(a6)
//!   − sin(a0)·cos(a5)·sin(a6)`、`up.z = cos(a0)·cos(a5)`；读数域
//!   +0xf0/+0xf4＝cos/sin(a0)、+0x140/+0x144＝cos/sin(a5)、+0x168/+0x16c
//!   ＝cos/sin(a6)；菜单相机 a0=a5=a6=0 ⇒ up=(0,0,1)=ẑ 精确。
//!
//! 承载声明（不冒充原版，逐条登记）：
//! - **纯函数核**：本模块只承载「给定记录域 cos/sin 走值」的求值——记录
//!   读取与每帧同步方＝**沿留㊀**（CAM-EV3：场景相机对象载荷每帧同步方
//!   未定位），本核不承载记录实例与轨采样；cos/sin 入参＝记录域预存
//!   走值（非角度，域内无三角函数站）。
//! - **from_state 维持**：产品 `CameraState` 眼位/视图面维持域值投影＋
//!   up=ẑ（E-0323 增补 CAM-EV3 落码契约④「同步方未定谳前不改」）——
//!   本核为记录路径显式建模面，零接线零行为改动；roll≠0 位姿的原版
//!   up 差异＝沿留原样。
//! - **符号掩码 [0x6f95a590]＝显式未决**：CAM-EV3 ② 钉地址、逐分量角色
//!   未展开——本核按增补钉值分量符号直转录，掩码语义入参不可达＝沿留。
//! - **轨绑定**：轨 id0/id6 关键帧绑定与运行期值未证（E-0295 事实⑲ 沿留
//!   第 4 条原样）；a5 轨（+0x140/+0x144）仅入 up 式（CAM-EV3 ②）。

/// `FUN_6f18f9d0`：mdx 相机记录眼球位公式（E-0323 增补 CAM-EV3 ②钉值直
/// 转录）。`at`＝记录 target 域（rec+0x64/68/6c）、`dist`＝距离域
/// （rec+0x8c）、cos/sin 对＝记录预存走值域（+0xf0/+0xf4＝a0、
/// +0x168/+0x16c＝a6）。逐分量一次 f32 舍入。
pub fn camera_record_eye(
    at: [f32; 3],
    dist: f32,
    cos_a0: f32,
    sin_a0: f32,
    cos_a6: f32,
    sin_a6: f32,
) -> [f32; 3] {
    [
        at[0] - dist * (cos_a6 * cos_a0),
        at[1] - dist * (sin_a6 * cos_a0),
        at[2] - dist * sin_a0,
    ]
}

/// E-0295 事实⑲ up 一般式（三角度轨三角组合，符号逐项直转录）。
/// cos/sin 对＝记录预存走值域（+0xf0/+0xf4＝a0、+0x140/+0x144＝a5、
/// +0x168/+0x16c＝a6）。a5（ROLL 判读轨）仅入本式（CAM-EV3 ②）。
/// 逐分量一次 f32 舍入。
pub fn camera_record_up(
    cos_a0: f32,
    sin_a0: f32,
    cos_a5: f32,
    sin_a5: f32,
    cos_a6: f32,
    sin_a6: f32,
) -> [f32; 3] {
    [
        sin_a5 * sin_a6 - sin_a0 * cos_a5 * cos_a6,
        -(sin_a5 * cos_a6) - sin_a0 * cos_a5 * sin_a6,
        cos_a0 * cos_a5,
    ]
}
