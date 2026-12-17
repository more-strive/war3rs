//! E-0209 R343 C4. Draw the UpperButtonBar SIMPLEBUTTON texture slots and
//! localized strings using the same FDF rectangles as pointer hit testing.

use super::*;
use crate::render::frameui::{layout_px_rects_xy, DrawQuad};

const TEXTURE: &str = "UpperMenuButtonTexture.blp";

#[derive(Debug, Clone, Copy, Default)]
pub struct UpperButtonInput {
    pub cursor: Option<[f32; 2]>,
    pub pressed: Option<usize>,
}

impl HudRuntime {
    pub fn set_upper_multiplayer(&mut self, multiplayer: bool) {
        self.upper_multiplayer = multiplayer;
    }

    pub fn upper_button_bounds(&self) -> [Option<[f32; 4]>; 4] {
        let Some(binding) = self.binding("UpperButtonBarFrame") else {
            return [None; 4];
        };
        let Some(tree) = &binding.tree else {
            return [None; 4];
        };
        let host = LayoutRect {
            c: [0.0, 0.0, self.ctx.height as f32, self.ctx.width as f32],
        };
        let rects = layout_px_rects_xy(
            &self.arena,
            tree,
            binding.frame,
            host,
            UiScale::from_host(&host),
        );
        upper_buttonbar::BUTTONS.map(|name| {
            rects.iter().find_map(|(frame, rect)| {
                (self.arena.body(*frame).fdf_name.as_deref() == Some(name)).then_some(*rect)
            })
        })
    }

    pub fn upper_button_at(&self, point: [f32; 2]) -> Option<usize> {
        self.upper_button_bounds()
            .iter()
            .position(|rect| rect.is_some_and(|r| contains(r, point)))
    }

    pub(super) fn append_upper_buttons(&self, list: &mut DrawList, input: UpperButtonInput) {
        let bounds = self.upper_button_bounds();
        let hover = hovered_button(&bounds, input);
        let base = list.textures.len() as u32;
        list.textures.push(TEXTURE.to_owned());
        list.texture_flags.push(0x11);
        list.texture_modes.push(0);
        if hover.is_some() {
            list.textures.push(TEXTURE.to_owned());
            list.texture_flags.push(0x11);
            list.texture_modes
                .push(upper_buttonbar::HIGHLIGHT_ALPHA_MODE_ADD);
        }
        for (button, rect) in bounds.into_iter().enumerate() {
            let Some(dst) = rect else { continue };
            let row = if button == 0 {
                2
            } else if input.pressed == Some(button) {
                1
            } else {
                0
            };
            list.quads.push(button_quad(dst, row, base));
            if hover == Some(button) {
                list.quads.push(button_quad(dst, 3, base + 1));
            }
        }
    }

    #[cfg(feature = "fontraster")]
    pub fn upper_button_text(
        &self,
        input: UpperButtonInput,
        provider: &crate::render::atlas::AtlasGlyphProvider<'_>,
        strings: &crate::glue::getstr::GetStringTables,
    ) -> Vec<DrawQuad> {
        use crate::render::frameui::{text_markup_quads_e0224_anchored, MarkupVAlign};

        let bounds = self.upper_button_bounds();
        let hover = hovered_button(&bounds, input);
        let mut keys = upper_buttonbar::STATIC_TEXT_KEYS;
        keys[0] = "QUESTS";
        keys[3] = upper_buttonbar::chat_text_keys(self.upper_multiplayer).0;
        let sx = self.ctx.width as f32 / 0.8;
        let sy = self.ctx.height as f32 / 0.6;
        let font = provider.master_font_skin_face_view();
        let mut quads = Vec::new();
        for (button, rect) in bounds.into_iter().enumerate() {
            let (Some(mut rect), Some(text)) = (rect, strings.get(keys[button], 256)) else {
                continue;
            };
            if input.pressed == Some(button) && button != 0 {
                let (dx, dy) = upper_buttonbar::PUSHED_TEXT_OFFSET;
                rect[0] += dx * sx;
                rect[2] += dx * sx;
                rect[1] -= dy * sy;
                rect[3] -= dy * sy;
            }
            let (r, g, b) = if button == 0 {
                upper_buttonbar::TEXT_COLOR_DISABLED
            } else if hover == Some(button) {
                upper_buttonbar::TEXT_COLOR_HIGHLIGHT
            } else {
                upper_buttonbar::TEXT_COLOR_NORMAL
            };
            quads.extend(text_markup_quads_e0224_anchored(
                &text,
                (0.01 * sy).round() as u16,
                0,
                crate::font::MarkupAlign::Center,
                MarkupVAlign::Middle,
                rect[2] - rect[0],
                [r, g, b, 1.0],
                rect,
                0.01,
                sy,
                0.0,
                &font,
            ));
        }
        quads
    }
}

fn contains([x0, y0, x1, y1]: [f32; 4], [x, y]: [f32; 2]) -> bool {
    x0 <= x && x < x1 && y0 <= y && y < y1
}

fn hovered_button(bounds: &[Option<[f32; 4]>; 4], input: UpperButtonInput) -> Option<usize> {
    let cursor = input.cursor?;
    (1..bounds.len()).find(|&i| bounds[i].is_some_and(|rect| contains(rect, cursor)))
}

fn button_quad(dst: [f32; 4], row: usize, texture: u32) -> DrawQuad {
    let (left, right, top, bottom) = upper_buttonbar::STATE_SLICES[row];
    DrawQuad {
        dst,
        uv: [left, top, right, bottom],
        uv_corners: None,
        texture,
        color: [1.0; 4],
        frame_alpha: 1.0,
        z: None,
    }
}
