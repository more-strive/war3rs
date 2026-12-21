//! E-0209 R343 C4. Draw the UpperButtonBar SIMPLEBUTTON texture slots and
//! localized strings using the same FDF rectangles as pointer hit testing.

use super::*;
use crate::render::frameui::{layout_px_rects_xy, DrawQuad};

const TEXTURE: &str = "UpperMenuButtonTexture.blp";

/// UpperButtonBarFrame 屏上锚（CGameUI ctor 锚站 `0x6f34acbd`：锚 0(上左)↔
/// `CGameUI+0xb4` 锚 0(上左) 偏移 `(0,0)`——e0333k S6.56 机读站表＋站序
/// 寄存器流 `ecx=eax`（S6.49 存 `[CGameUI+0x3d0]` 的同一 eax）；e0333.md
/// C-EV10-5 叙事「同 2↔2」系转写偏差＝勘误候选已登记）。宽/高＝
/// `UpperButtonBar.fdf` 生效档声明 `0.34 × 0.022`（HUD-PRESENT-EV2 C4
/// sha16 `f185b4f4dc4d7eca`）。走查宿主=本矩形（框自身无 FDF 锚——ctor
/// 代码施加）。
const UPPER_BAR_WIDTH_UI: f32 = 0.34;
const UPPER_BAR_HEIGHT_UI: f32 = 0.022;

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
        // 走查宿主＝UpperButtonBarFrame 证据矩形（锚 0↔0 (0,0)·上左钉定，
        // E-0333 C-EV10-5 站表）；定标仍=屏分轴定标（UI 偏移/宽高的换算
        // 基准=屏域，非框域）。走查发射域相对宿主原点——框原点即屏原点，
        // 四钮矩形与整屏宿主基座逐位同值（Quests 锚 TOPLEFT→框 TOPLEFT
        // +0.002）。
        let sx = self.ctx.width as f32 / 0.8;
        let sy = self.ctx.height as f32 / 0.6;
        let host = LayoutRect {
            c: [0.0, 0.0, UPPER_BAR_HEIGHT_UI * sy, UPPER_BAR_WIDTH_UI * sx],
        };
        let rects = layout_px_rects_xy(
            &self.arena,
            tree,
            binding.frame,
            host,
            UiScale::from_size(self.ctx.width as f32, self.ctx.height as f32),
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
        let hover = hovered_button(&bounds, input).filter(|&i|self.upper_enabled(i));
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
            let row = if !self.upper_enabled(button) {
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
        let hover = hovered_button(&bounds, input).filter(|&i|self.upper_enabled(i));
        let mut keys = upper_buttonbar::STATIC_TEXT_KEYS;
        if !self.quest_view.enabled { keys[0] = "QUESTS"; }
        keys[3] = upper_buttonbar::chat_text_keys(self.upper_multiplayer).0;
        let sx = self.ctx.width as f32 / 0.8;
        let sy = self.ctx.height as f32 / 0.6;
        let font = provider.master_font_skin_face_view();
        let mut quads = Vec::new();
        for (button, rect) in bounds.into_iter().enumerate() {
            let (Some(mut rect), Some(text)) = (rect, strings.get(keys[button], 256)) else {
                continue;
            };
            if input.pressed == Some(button) && self.upper_enabled(button) {
                let (dx, dy) = upper_buttonbar::PUSHED_TEXT_OFFSET;
                rect[0] += dx * sx;
                rect[2] += dx * sx;
                rect[1] -= dy * sy;
                rect[3] -= dy * sy;
            }
            let (r, g, b) = if !self.upper_enabled(button) {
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
    (0..bounds.len()).find(|&i| bounds[i].is_some_and(|rect| contains(rect, cursor)))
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
