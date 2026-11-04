//! 几何原语：实心/描边矩形与圆、贴图 blit、3×5 点阵字。
//! 全部用整数比较与平方判定（不调三角函数），保持确定性检查友好。

use super::Raster;
use crate::color::Rgba;

impl Raster {
    pub(super) fn fill_rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: Rgba, alpha: f32) {
        let (lx, hx) = (x0.min(x1).round() as i32, x0.max(x1).round() as i32);
        let (ly, hy) = (y0.min(y1).round() as i32, y0.max(y1).round() as i32);
        for y in ly..=hy {
            for x in lx..=hx {
                if alpha >= 1.0 {
                    self.put(x, y, c);
                } else {
                    self.blend(x, y, c, alpha);
                }
            }
        }
    }

    pub(super) fn stroke_rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: Rgba, width: i32) {
        let (lx, hx) = (x0.min(x1).round() as i32, x0.max(x1).round() as i32);
        let (ly, hy) = (y0.min(y1).round() as i32, y0.max(y1).round() as i32);
        for w in 0..width {
            for x in (lx - w)..=(hx + w) {
                self.put(x, ly - w, c);
                self.put(x, hy + w, c);
            }
            for y in (ly - w)..=(hy + w) {
                self.put(lx - w, y, c);
                self.put(hx + w, y, c);
            }
        }
    }

    /// 实心圆。用半径平方判定，不调三角函数——
    /// 视觉上没有区别，但少一处能在确定性检查里惹麻烦的调用。
    pub(super) fn fill_circle(&mut self, cx: f32, cy: f32, r: f32, c: Rgba, alpha: f32) {
        let (cx, cy) = (cx.round() as i32, cy.round() as i32);
        let ri = r.round() as i32;
        let r2 = (r * r).max(0.0);
        for y in (cy - ri)..=(cy + ri) {
            for x in (cx - ri)..=(cx + ri) {
                let dx = (x - cx) as f32;
                let dy = (y - cy) as f32;
                if dx * dx + dy * dy <= r2 {
                    if alpha >= 1.0 {
                        self.put(x, y, c);
                    } else {
                        self.blend(x, y, c, alpha);
                    }
                }
            }
        }
    }

    pub(super) fn stroke_circle(&mut self, cx: f32, cy: f32, r: f32, c: Rgba, width: i32) {
        let (cxr, cyr) = (cx.round() as i32, cy.round() as i32);
        let ri = r.round() as i32 + width;
        let inner = (r - width as f32).max(0.0);
        let (r2, in2) = (r * r, inner * inner);
        for y in (cyr - ri)..=(cyr + ri) {
            for x in (cxr - ri)..=(cxr + ri) {
                let dx = (x - cxr) as f32;
                let dy = (y - cyr) as f32;
                let d2 = dx * dx + dy * dy;
                if d2 <= r2 && d2 >= in2 {
                    self.put(x, y, c);
                }
            }
        }
    }

    /// 最近邻采样把一张贴图铺到屏幕方块上（单位美术）。
    ///
    /// 不做双线性：图标本身 64px，画到几十像素的 sprite 上，
    /// 最近邻保住图标的"形"，双线性只会糊成一团；也不做旋转——
    /// 俯视图 billboard 没有朝向
    pub(super) fn blit(
        &mut self,
        tex: &w3formats::blp::Texture,
        cx: f32,
        cy: f32,
        side: f32,
        alpha: f32,
    ) {
        let n = side.round().max(1.0) as i32;
        let (x0, y0) = (
            (cx - side * 0.5).round() as i32,
            (cy - side * 0.5).round() as i32,
        );
        let (tw, th) = (tex.width.max(1) as i32, tex.height.max(1) as i32);
        for dy in 0..n {
            let v = ((dy as f32 + 0.5) / n as f32 * th as f32) as i32;
            for dx in 0..n {
                let u = ((dx as f32 + 0.5) / n as f32 * tw as f32) as i32;
                let i = ((v.clamp(0, th - 1) * tw + u.clamp(0, tw - 1)) * 4) as usize;
                let c = Rgba::rgba(
                    tex.rgba[i],
                    tex.rgba[i + 1],
                    tex.rgba[i + 2],
                    tex.rgba[i + 3],
                );
                self.blend(x0 + dx, y0 + dy, c, alpha * c.a as f32 / 255.0);
            }
        }
    }

    pub(super) fn draw_text(&mut self, x: f32, y: f32, text: &str, c: Rgba, alpha: f32) {
        const SCALE: i32 = 2;
        const ADVANCE: i32 = 4 * SCALE; // 3 列字模 + 1 列间距
        let mut cx = x.round() as i32;
        let cy = y.round() as i32;
        for ch in text.chars() {
            let Some(glyph) = glyph_of(ch) else {
                cx += ADVANCE;
                continue;
            };
            for (row, bits) in glyph.iter().enumerate() {
                for col in 0..3 {
                    if bits & (0b100 >> col) == 0 {
                        continue;
                    }
                    for dy in 0..SCALE {
                        for dx in 0..SCALE {
                            self.blend(
                                cx + col * SCALE + dx,
                                cy + row as i32 * SCALE + dy,
                                c,
                                alpha,
                            );
                        }
                    }
                }
            }
            cx += ADVANCE;
        }
    }
}

/// 3×5 点阵字模（每行用低 3 位表示左→右）。
/// 只覆盖伤害飘字真正用到的字符：数字、减号、阵亡标记。
fn glyph_of(c: char) -> Option<[u8; 5]> {
    Some(match c {
        '0' => [0b111, 0b101, 0b101, 0b101, 0b111],
        '1' => [0b010, 0b110, 0b010, 0b010, 0b111],
        '2' => [0b111, 0b001, 0b111, 0b100, 0b111],
        '3' => [0b111, 0b001, 0b111, 0b001, 0b111],
        '4' => [0b101, 0b101, 0b111, 0b001, 0b001],
        '5' => [0b111, 0b100, 0b111, 0b001, 0b111],
        '6' => [0b111, 0b100, 0b111, 0b101, 0b111],
        '7' => [0b111, 0b001, 0b001, 0b001, 0b001],
        '8' => [0b111, 0b101, 0b111, 0b101, 0b111],
        '9' => [0b111, 0b101, 0b111, 0b001, 0b111],
        '-' => [0b000, 0b000, 0b111, 0b000, 0b000],
        // 阵亡用十字符号（点阵里画成实心十字）
        '✝' | '+' => [0b010, 0b010, 0b111, 0b010, 0b010],
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::glyph_of;

    #[test]
    fn glyphs_cover_all_digits_and_signs() {
        for c in "0123456789-✝".chars() {
            assert!(glyph_of(c).is_some(), "缺字模: {c}");
        }
        assert!(glyph_of('x').is_none());
    }
}
