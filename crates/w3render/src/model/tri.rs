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

/// 距离雾参数（R4.5）：值来自地图 w3i（`fog_type/start_z/end_z/density/rgba`），
/// 逐像素按**视空间深度**把结果色拉向雾色——正交光栅里深度就是插值 z，
/// 与原版「远物发雾」同一语义
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fog {
    pub color: Rgba,
    pub style: FogStyle,
    /// 线性式起止（视空间深度，世界单位）
    pub start: f32,
    pub end: f32,
    /// 指数式密度
    pub density: f32,
}

/// w3i 的雾类型：0=关 1=线性 2=指数（3=指数 2 未见于语料，按指数处理）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FogStyle {
    Linear,
    Exponential,
}

impl Fog {
    /// 深度 `z` 处的雾占比（0 = 无雾，1 = 全雾）
    ///
    /// 这里用了 `exp`——渲染不承担位级确定性义务（本 crate 的既定口径），
    /// 同参数两次出图仍然逐位相同
    #[allow(clippy::disallowed_methods)]
    pub fn factor(&self, z: f32) -> f32 {
        match self.style {
            FogStyle::Linear => {
                if self.end <= self.start {
                    (z >= self.end).into()
                } else {
                    ((z - self.start) / (self.end - self.start)).clamp(0.0, 1.0)
                }
            }
            FogStyle::Exponential => 1.0 - (-self.density.max(0.0) * z.max(0.0)).exp(),
        }
    }
}

/// 一层材质在绘制时的全部状态（R5.7）。
///
/// 原本 `triangle` 收六个散参，加层旗标后无处安放——`LayerState` 把
/// 「怎么混、多不透明、染什么色、哪面剔除、吃不吃光照/雾、动不动深度」
/// 收成一个入参。`Default` 就是旧调用的等价物（不透明 / 满 alpha / 不染色 /
/// 单面 / 吃光照 / 吃雾 / 正常深度），所以未接旗标的路径行为逐位不变。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayerState {
    pub blend: Blend,
    /// 材质层 alpha（`KMTA` × `GEOA`）
    pub alpha: f32,
    /// 网格级染色（`GEOA` 颜色，白 = 不改动）
    pub tint: [f32; 3],
    /// 关掉背面剔除
    pub two_sided: bool,
    /// `UNSHADED`：跳过顶点光照压暗（发光层、法术特效层）
    pub unshaded: bool,
    /// `UNFOGGED`：跳过雾混合（远处的辉光不被雾色吞掉）
    pub unfogged: bool,
    /// `false` = 不做深度测试（`NO_DEPTH_TEST`）
    pub depth_test: bool,
    /// `false` = 不写深度（`NO_DEPTH_WRITE`）；混合路径本来也不写
    pub depth_write: bool,
}

impl Default for LayerState {
    fn default() -> Self {
        Self {
            blend: Blend::Opaque,
            alpha: 1.0,
            tint: [1.0, 1.0, 1.0],
            two_sided: false,
            unshaded: false,
            unfogged: false,
            depth_test: true,
            depth_write: true,
        }
    }
}

/// 一块带深度的画布
pub struct Target {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
    depth: Vec<f32>,
    /// 开了就逐像素按深度渐变到雾色（`None` = 关）
    pub fog: Option<Fog>,
    /// 是否按屏幕足迹选 mip 级（`false` = 永远第 0 级，对照/排查用）
    pub mip: bool,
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
            fog: None,
            mip: true,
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

    /// 画一个三角形。混合/alpha/染色/双面/层旗标全在 `LayerState` 里
    pub fn triangle(&mut self, v: [Vertex; 3], tex: &ModelTexture, st: LayerState) {
        let area = edge(&v[0], &v[1], &v[2]);
        // 屏幕空间 y 向下，正面呈顺时针 → 面积取负；零面积直接跳
        if area.abs() < 1e-6 {
            return;
        }
        if !st.two_sided && area >= 0.0 {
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
        let write_depth = st.blend.writes_depth() && st.depth_write;

        let lod = if self.mip { triangle_lod(&v, tex) } else { 0.0 };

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
                if st.depth_test && z >= self.depth[idx] {
                    continue;
                }

                let u = w0 * v[0].u + w1 * v[1].u + w2 * v[2].u;
                let vv = w0 * v[0].v + w1 * v[1].v + w2 * v[2].v;
                let shade = w0 * v[0].shade + w1 * v[1].shade + w2 * v[2].shade;
                let v_alpha = w0 * v[0].a + w1 * v[1].a + w2 * v[2].a;

                let mut src = tex.sample_lod(u, vv, lod);
                // UNSHADED：发光层不吃方向光。压暗只发生在颜色上，alpha 不动
                if !st.unshaded {
                    src = src.shaded(shade);
                }
                if st.tint != [1.0, 1.0, 1.0] {
                    src = tinted(src, st.tint);
                }
                let src_a =
                    (src.a as f32 / 255.0) * st.alpha.clamp(0.0, 1.0) * v_alpha.clamp(0.0, 1.0);
                if src_a <= 0.002 {
                    continue;
                }
                // alpha 测试：战3 的硬边（树叶、锁甲）靠这个出锯齿边，不能软化
                if st.blend == Blend::Opaque && src_a < 0.75 {
                    continue;
                }

                let dst = Rgba::rgba(
                    self.rgba[idx * 4],
                    self.rgba[idx * 4 + 1],
                    self.rgba[idx * 4 + 2],
                    self.rgba[idx * 4 + 3],
                );
                let out = match st.blend {
                    Blend::Opaque => src,
                    Blend::Alpha => Rgba::lerp(dst, src, src_a),
                    Blend::Add => add(dst, src.shaded(src_a)),
                    Blend::AddAlpha => add(dst, src.shaded(src_a * src_a)),
                    Blend::Modulate => mul(dst, src),
                    Blend::Modulate2x => mul(dst, src).shaded(2.0),
                };
                // UNFOGGED：雾只影响颜色，不影响深度与混合次序
                let out = match self.fog {
                    Some(fog) if !st.unfogged => Rgba::lerp(out, fog.color, fog.factor(z)),
                    _ => out,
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

/// 加色合成（直 alpha 目标）。
///
/// 不透明底（dst.a=255，离线整图路径）：退化为 `dst + src`、alpha 保持
/// 255——与旧行为一致。**透明底**（R3 impostor 画布——本混合器第一个
/// 透明背景消费者）：旧实现把 alpha 写死 255，加色层（队伍辉光/英雄光环）
/// 会把整片画布烧成不透明暗板——窗口黑底板的根因。覆盖度按「加进来的
/// 亮度」算（调用点的 src 已按层 alpha 压过）：纯黑加色纹素（辉光遮罩的
/// 常见形态——黑 RGB + 满 alpha）对画面零贡献，不该占有任何覆盖
fn add(dst: Rgba, src: Rgba) -> Rgba {
    let da = dst.a as f32 / 255.0;
    let cov = src.r.max(src.g).max(src.b) as f32 / 255.0;
    let oa = da + cov * (1.0 - da);
    if oa <= 0.0 {
        return Rgba::rgba(0, 0, 0, 0);
    }
    let ch = |d: u8, s: u8| ((d as f32 * da + s as f32) / oa).clamp(0.0, 255.0).round() as u8;
    Rgba::rgba(
        ch(dst.r, src.r),
        ch(dst.g, src.g),
        ch(dst.b, src.b),
        (oa * 255.0).round() as u8,
    )
}

/// 乘法调制（直 alpha）：alpha 也相乘——透明底不再被烧成不透明
fn mul(dst: Rgba, src: Rgba) -> Rgba {
    let f = |x: u8, y: u8| ((x as u16 * y as u16) / 255) as u8;
    Rgba::rgba(
        f(dst.r, src.r),
        f(dst.g, src.g),
        f(dst.b, src.b),
        f(dst.a, src.a),
    )
}

/// 逐通道染色（GEOA 的颜色是乘法调制，白 = 恒等）
fn tinted(c: Rgba, t: [f32; 3]) -> Rgba {
    let ch = |x: u8, k: f32| (x as f32 * k).clamp(0.0, 255.0) as u8;
    Rgba::rgba(ch(c.r, t[0]), ch(c.g, t[1]), ch(c.b, t[2]), c.a)
}

/// 一张三角形该采第几级 mip：`log2(屏幕每像素跨多少纹素)`
///
/// 三角形上的 uv 对屏幕是**仿射**的（正交投影 + 线性插值），所以导数在整块
/// 三角形上是常数，一次求完不必逐像素。舍入到 `0..=最后一级`：`lod=0` 就是
/// 原图，不会因为浮点误差把近景糊掉。
pub(crate) fn triangle_lod(v: &[Vertex; 3], tex: &ModelTexture) -> f32 {
    let det = (v[1].x - v[0].x) * (v[2].y - v[0].y) - (v[2].x - v[0].x) * (v[1].y - v[0].y);
    if det == 0.0 || tex.width == 0 || tex.height == 0 {
        return 0.0;
    }
    // 属性 a/b/c 落在三个顶点上 → 对屏幕 x（或 y）的偏导
    let dx = |a: f32, b: f32, c: f32| -> f32 {
        ((b - a) * (v[2].y - v[0].y) - (c - a) * (v[1].y - v[0].y)) / det
    };
    let dy = |a: f32, b: f32, c: f32| -> f32 {
        ((c - a) * (v[1].x - v[0].x) - (b - a) * (v[2].x - v[0].x)) / det
    };
    let (u0, u1, u2) = (v[0].u, v[1].u, v[2].u);
    let (t0, t1, t2) = (v[0].v, v[1].v, v[2].v);
    let (du_dx, du_dy) = (dx(u0, u1, u2), dy(u0, u1, u2));
    let (dv_dx, dv_dy) = (dx(t0, t1, t2), dy(t0, t1, t2));
    // 平方用乘法写：clippy 的 disallowed_methods 挡浮点 powi/sqrt 那一族，
    // 这里只需要「一个屏幕像素跨多少纹素」的量级，不涉及超越函数
    let fu = (du_dx * du_dx + du_dy * du_dy).sqrt() * tex.width as f32;
    let fv = (dv_dx * dv_dx + dv_dy * dv_dy).sqrt() * tex.height as f32;
    // 渲染不承担位级确定性义务（本 crate 既定口径）；同输入同输出，两次出图仍逐位相同
    #[allow(clippy::disallowed_methods)]
    {
        let l = fu.max(fv).max(1.0).log2();
        l.clamp(0.0, tex.level_count() as f32 - 1.0)
    }
}
