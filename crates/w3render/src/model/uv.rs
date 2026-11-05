//! 贴图动画的空间变换（R5.6）：TXAN 的三条轨道 → UV 仿射
//!
//! 战3 的贴图动画没有"枢轴"字段，但缩放/旋转必须绕某个点做。这里取
//! **贴图中心 `(0.5, 0.5)`**，理由是语料本身：
//!
//! - 7 条缩放轨全是近 1 的脉动（0.885..1.32），全部挂在"贴在图元中央的光晕"
//!   层上。绕 `(0,0)` 缩放会把整张贴图压向 UV 原点，光晕从中间滑到角落；
//!   绕中心缩放才是"一胀一缩"。
//! - 旋转轨同理，绕原点的旋转会让法阵绕角落打转。
//!
//! 平移不受枢轴影响（平移是最后一步的加法），而语料里 138 条轨道有 125 条
//! **只有平移**——所以枢轴的选择只影响那十几条旋转/缩放轨。
//!
//! 组合顺序取 `scale → rotate → translate`（业界通用读法：先缩放形状，再转
//! 方向，最后挪位置）。旋转角取四元数绕 Z 的分量 `2·atan2(z, w)`：TXAN 里
//! 的四元数语料实测都是绕 Z（`UI-Cooldown-Indicator` 的第一帧是恒等旋转
//! `0,0,0,1`，第二帧 `0,0,-0.7071,0.7071` 即 -90°），绕 X/Y 的分量在这些
//! 轨道里只出现在"整圈 = 恒等"的位置，故不参与。

use w3assets::mdx::{Mdx, TextureAnim};

use super::tri::Vertex;

/// UV 仿射：`u' = m0·u + m1·v + t0`，`v' = m2·u + m3·v + t1`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UvXform {
    m: [f32; 4],
    t: [f32; 2],
}

impl Default for UvXform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl UvXform {
    /// 恒等：逐位不动 UV（没有动画的层走这条，像素与 R5.5 完全一致）
    pub const IDENTITY: Self = Self {
        m: [1.0, 0.0, 0.0, 1.0],
        t: [0.0, 0.0],
    };

    /// 贴图动画在 `frame`（模型时间，毫秒）处的 UV 变换
    pub fn from_anim(anim: &TextureAnim, frame: f32) -> Self {
        let (t, q, s) = anim.at(frame);
        // 四元数插值后不保证单位长
        let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
        // 渲染不承担位级确定性义务（本 crate 既定口径）；同输入同输出
        #[allow(clippy::disallowed_methods)]
        let angle = if len > 1e-12 {
            2.0 * (q[2] / len).atan2(q[3] / len)
        } else {
            0.0
        };
        #[allow(clippy::disallowed_methods)]
        let (sin, cos) = (angle.sin(), angle.cos());
        let (sx, sy) = (s[0], s[1]);
        // M = R(θ) · diag(sx, sy)
        let m = [cos * sx, -sin * sy, sin * sx, cos * sy];
        // 绕 (0.5, 0.5)：T = p + t − M·p
        let [m0, m1, m2, m3] = m;
        let t2 = [0.5 + t[0] - 0.5 * (m0 + m1), 0.5 + t[1] - 0.5 * (m2 + m3)];
        Self { m, t: t2 }
    }

    /// 是否等于恒等（恒等时跳过整趟顶点改写）
    pub fn is_identity(&self) -> bool {
        self.m == Self::IDENTITY.m && self.t == Self::IDENTITY.t
    }

    /// 单点变换
    pub fn apply(&self, u: f32, v: f32) -> [f32; 2] {
        [
            self.m[0] * u + self.m[1] * v + self.t[0],
            self.m[2] * u + self.m[3] * v + self.t[1],
        ]
    }

    /// 整批顶点改写（只动 UV，几何/光照不动）
    pub fn apply_to(&self, verts: &mut [Vertex]) {
        if self.is_identity() {
            return;
        }
        for x in verts.iter_mut() {
            let [u, v] = self.apply(x.u, x.v);
            x.u = u;
            x.v = v;
        }
    }
}

/// 某个材质层的 UV 变换：`frame` 为 `None`（绑定姿势）或层没有动画时恒等
pub fn layer_uv(mdx: &Mdx, tex_anim_id: i32, frame: Option<f32>) -> UvXform {
    match frame.map(|f| (mdx.texture_anim(tex_anim_id), f)) {
        Some((Some(anim), f)) => UvXform::from_anim(anim, f),
        _ => UvXform::IDENTITY,
    }
}
