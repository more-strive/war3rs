//! 三角形光栅化：z-buffer + 双线性采样 + War3 的混合模式。
//!
//! 刻意只做正交投影：R1 的验收对象是"几何/UV/材质对不对"，透视会引入额外变量。
//! 正交下 uv 与深度都可以按屏幕重心**线性**插值（无需 1/w 校正），代码因此短一半。
//!
//! 混合模式照 `filter_mode` 的语义实现：
//! - 不透明 / alpha 测试：写深度，后画的被前画的挡住
//! - alpha 混合 / 加色：**不写深度**（战3 的发光层、队伍色光晕都靠这个不挡自己）
//! - 调制：乘积（阴影、地面贴花）

use crate::model::ModelTexture;
use crate::Rgba;

/// 一个已投影到屏幕的顶点
#[derive(Debug, Clone, Copy)]
pub struct Vertex {
    pub x: f32,
    pub y: f32,
    /// 视空间深度，越大越远
    pub z: f32,
    pub u: f32,
    pub v: f32,
    /// 顶点光照系数（1.0 = 满亮）
    pub shade: f32,
    /// 顶点 alpha 乘子（1.0 = 不衰减），三角形内线性插值。
    ///
    /// R4.3 为地形过渡加的：同一块几何叠画多层贴图时，每层的角权重就是
    /// 它四个顶点的 `a`——三角形上双线性=线性，所以这恰好等价于 2D 烘焙
    /// 的逐像素四角混合。模型路径恒传 1.0。
    pub a: f32,
}

/// 混合模式（与 `w3assets::mdx::FilterMode` 一一对应，但这里是渲染语义）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blend {
    /// 直接覆盖（含 alpha 测试）
    Opaque,
    /// src over dst
    Alpha,
    /// dst + src
    Add,
    /// dst + src·a
    AddAlpha,
    /// dst · src
    Modulate,
    /// dst · src · 2
    Modulate2x,
}

impl Blend {
    /// 是否写深度：只有不透明路径写，否则发光层会把自己后面的部分挡掉
    pub fn writes_depth(self) -> bool {
        matches!(self, Self::Opaque | Self::Modulate | Self::Modulate2x)
    }
}

/// 一块带深度的画布
pub struct Target {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    depth: Vec<f32>,
}

impl Target {
    pub fn new(width: u32, height: u32, background: Rgba) -> Self {
        let n = (width * height) as usize;
        let mut rgba = Vec::with_capacity(n * 4);
        for _ in 0..n {
            rgba.extend_from_slice(&background.to_array());
        }
        Self {
            width,
            height,
            rgba,
            depth: vec![f32::INFINITY; n],
        }
    }

    pub fn pixel(&self, x: u32, y: u32) -> Rgba {
        let i = ((y as usize * self.width as usize) + x as usize) * 4;
        Rgba::rgba(
            self.rgba[i],
            self.rgba[i + 1],
            self.rgba[i + 2],
            self.rgba[i + 3],
        )
    }

    /// 画一个三角形。`alpha` 是材质层 alpha；`tint` 是网格级染色（GEOA 颜色，
    /// 白 = 不改动）；`two_sided` 关掉背面剔除
    pub fn triangle(
        &mut self,
        v: [Vertex; 3],
        tex: &ModelTexture,
        blend: Blend,
        alpha: f32,
        tint: [f32; 3],
        two_sided: bool,
    ) {
        let area = edge(&v[0], &v[1], &v[2]);
        // 屏幕空间 y 向下，正面呈顺时针 → 面积取负；零面积直接跳
        if area.abs() < 1e-6 {
            return;
        }
        if !two_sided && area >= 0.0 {
            return;
        }

        let min_x = v.iter().map(|p| p.x).fold(f32::INFINITY, f32::min).floor();
        let max_x = v
            .iter()
            .map(|p| p.x)
            .fold(f32::NEG_INFINITY, f32::max)
            .ceil();
        let min_y = v.iter().map(|p| p.y).fold(f32::INFINITY, f32::min).floor();
        let max_y = v
            .iter()
            .map(|p| p.y)
            .fold(f32::NEG_INFINITY, f32::max)
            .ceil();

        let x0 = min_x.max(0.0) as i32;
        let x1 = (max_x.min(self.width as f32 - 1.0)) as i32;
        let y0 = min_y.max(0.0) as i32;
        let y1 = (max_y.min(self.height as f32 - 1.0)) as i32;
        if x0 > x1 || y0 > y1 {
            return;
        }

        let inv_area = 1.0 / area;
        let write_depth = blend.writes_depth();

        for py in y0..=y1 {
            for px in x0..=x1 {
                let p = Vertex {
                    x: px as f32 + 0.5,
                    y: py as f32 + 0.5,
                    z: 0.0,
                    u: 0.0,
                    v: 0.0,
                    shade: 1.0,
                    a: 1.0,
                };
                // 重心坐标（未归一化）
                let w0 = edge(&v[1], &v[2], &p) * inv_area;
                let w1 = edge(&v[2], &v[0], &p) * inv_area;
                let w2 = edge(&v[0], &v[1], &p) * inv_area;
                if w0 < -1e-5 || w1 < -1e-5 || w2 < -1e-5 {
                    continue;
                }

                let z = w0 * v[0].z + w1 * v[1].z + w2 * v[2].z;
                let idx = (py as usize * self.width as usize) + px as usize;
                if z >= self.depth[idx] {
                    continue;
                }

                let u = w0 * v[0].u + w1 * v[1].u + w2 * v[2].u;
                let vv = w0 * v[0].v + w1 * v[1].v + w2 * v[2].v;
                let shade = w0 * v[0].shade + w1 * v[1].shade + w2 * v[2].shade;
                let v_alpha = w0 * v[0].a + w1 * v[1].a + w2 * v[2].a;

                let mut src = tex.sample(u, vv);
                src = src.shaded(shade);
                if tint != [1.0, 1.0, 1.0] {
                    src = tinted(src, tint);
                }
                let src_a =
                    (src.a as f32 / 255.0) * alpha.clamp(0.0, 1.0) * v_alpha.clamp(0.0, 1.0);
                if src_a <= 0.002 {
                    continue;
                }
                // alpha 测试：战3 的硬边（树叶、锁甲）靠这个出锯齿边，不能软化
                if blend == Blend::Opaque && src_a < 0.75 {
                    continue;
                }

                let dst = Rgba::rgba(
                    self.rgba[idx * 4],
                    self.rgba[idx * 4 + 1],
                    self.rgba[idx * 4 + 2],
                    self.rgba[idx * 4 + 3],
                );
                let out = match blend {
                    Blend::Opaque => src,
                    Blend::Alpha => Rgba::lerp(dst, src, src_a),
                    Blend::Add => add(dst, src.shaded(src_a)),
                    Blend::AddAlpha => add(dst, src.shaded(src_a * src_a)),
                    Blend::Modulate => mul(dst, src),
                    Blend::Modulate2x => mul(dst, src).shaded(2.0),
                };
                self.rgba[idx * 4..idx * 4 + 4].copy_from_slice(&out.to_array());
                if write_depth {
                    self.depth[idx] = z;
                }
            }
        }
    }
}

/// 边函数（重心坐标的两次叉积，符号即朝向）
fn edge(a: &Vertex, b: &Vertex, c: &Vertex) -> f32 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

fn add(dst: Rgba, src: Rgba) -> Rgba {
    let f = |x: u8, y: u8| (x as u16 + y as u16).min(255) as u8;
    Rgba::rgba(f(dst.r, src.r), f(dst.g, src.g), f(dst.b, src.b), 255)
}

fn mul(dst: Rgba, src: Rgba) -> Rgba {
    let f = |x: u8, y: u8| ((x as u16 * y as u16) / 255) as u8;
    Rgba::rgba(f(dst.r, src.r), f(dst.g, src.g), f(dst.b, src.b), 255)
}

/// 逐通道染色（GEOA 的颜色是乘法调制，白 = 恒等）
fn tinted(c: Rgba, t: [f32; 3]) -> Rgba {
    let ch = |x: u8, k: f32| (x as f32 * k).clamp(0.0, 255.0) as u8;
    Rgba::rgba(ch(c.r, t[0]), ch(c.g, t[1]), ch(c.b, t[2]), c.a)
}
