//! 软件光栅化：把 [`Scene`] 画进一块 RGBA 缓冲区。
//!
//! 这条路径的用途不是替代 GPU，而是**让渲染逻辑可被机器检查**：
//! CI 里没有窗口、没有显示服务器，但可以出 PNG 并断言像素。
//! 与 Bevy 路径共享同一个 `Scene`，所以这里的几何错了，窗口里也一样错。
//!
//! 只做必需品：底图、实体块、描边、血条、点阵飘字。
//! 没有抗锯齿、没有混合模式、没有粒子——那些属于表现层打磨，
//! 而当前要证明的是"客户端只画它该看见的东西"。
//!
//! 域文件分层（§4.1）：本文件持位图核心（分配/取色/写点/混合）；
//! [`shapes`]（几何原语与点阵字模）、[`compose`]（`Scene` → 像素的合成序）。

use crate::color::Rgba;

mod compose;
mod shapes;

#[cfg(test)]
mod tests;

/// 一块 CPU 侧位图（行主序 RGBA，可直接写 PNG 或上传 GPU）
#[derive(Debug, Clone, PartialEq)]
pub struct Raster {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Raster {
    pub fn new(width: u32, height: u32, fill: Rgba) -> Self {
        let mut rgba = Vec::with_capacity((width * height * 4) as usize);
        for _ in 0..(width * height) {
            rgba.extend_from_slice(&fill.to_array());
        }
        Self {
            width,
            height,
            rgba,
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

    fn put(&mut self, x: i32, y: i32, c: Rgba) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let i = ((y as usize * self.width as usize) + x as usize) * 4;
        self.rgba[i] = c.r;
        self.rgba[i + 1] = c.g;
        self.rgba[i + 2] = c.b;
        self.rgba[i + 3] = c.a;
    }

    /// 半透明混合（alpha = 0 全透，255 全盖）
    fn blend(&mut self, x: i32, y: i32, c: Rgba, alpha: f32) {
        if alpha <= 0.0 {
            return;
        }
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let a = alpha.clamp(0.0, 1.0);
        let i = ((y as usize * self.width as usize) + x as usize) * 4;
        let dst = Rgba::rgba(
            self.rgba[i],
            self.rgba[i + 1],
            self.rgba[i + 2],
            self.rgba[i + 3],
        );
        let out = Rgba::lerp(dst, c, a);
        self.rgba[i..i + 4].copy_from_slice(&out.to_array());
    }
}
