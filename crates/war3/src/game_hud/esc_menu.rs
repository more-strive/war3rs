//! In-game menu presentation and hit geometry. E-0167 `FUN_6f380050` anchors
//! EscMenuBackdrop at center +0.06. E-0192 `FUN_6f3b1ea0` sizes it from the
//! active panel; button bounds and shortcuts come from EscMenuMainPanel.fdf.

use super::*;
use crate::fdf::Value;
use crate::glue::cases::{esc_main_state, CaseSource, ESC_MAIN_CASES, ESC_MAIN_PANEL_FRAMES};
use crate::render::frameui::{layout_px_rects_xy, walk_screen_with_control_state_xy};

const ROOT: &str = "EscMenuMainPanel";

#[derive(Clone, Copy)]
pub struct MenuView {
    pub panel: u32,
    pub hovered: Option<FrameId>,
    pub pressed: Option<FrameId>,
}

#[derive(Clone, Copy)]
pub struct MenuButton {
    pub frame: FrameId,
    pub code: u32,
    pub shortcut: Option<char>,
    pub bounds: [f32; 4],
}

impl HudRuntime {
    fn esc_panel_rect(&self, panel: u32, host: LayoutRect, scale: UiScale) -> Option<LayoutRect> {
        let name = esc_main_state(panel)?.4;
        let tree = self.binding(ROOT)?.tree.as_ref()?;
        let layout = &tree
            .nodes()
            .iter()
            .find(|n| n.name.as_deref() == Some(name))?
            .layout;
        let width = layout.width? as f32 * scale.x;
        let height = layout.height? as f32 * scale.y;
        let cx = (host.c[1] + host.c[3]) / 2.0;
        let cy = (host.c[0] + host.c[2]) / 2.0 + 0.06 * scale.y;
        Some(LayoutRect {
            c: [
                cy - height / 2.0,
                cx - width / 2.0,
                cy + height / 2.0,
                cx + width / 2.0,
            ],
        })
    }

    fn esc_host(&self) -> LayoutRect {
        LayoutRect {
            c: [0.0, 0.0, self.ctx.height as f32, self.ctx.width as f32],
        }
    }

    pub(super) fn append_esc_menu(
        &mut self,
        list: &mut DrawList,
        host: LayoutRect,
        scale: UiScale,
        menu: MenuView,
    ) {
        let Some(rect) = self.esc_panel_rect(menu.panel, host, scale) else {
            return;
        };
        let Some(root) = self.binding(ROOT).map(|b| b.frame) else {
            return;
        };
        let active_name = esc_main_state(menu.panel).unwrap().4;
        for (_, name) in ESC_MAIN_PANEL_FRAMES {
            if let Some(frame) = find_descendant(&self.arena, root, name) {
                let flags = &mut self.arena.body_mut(frame).flags_c;
                *flags = (*flags & !1) | u32::from(name != active_name);
            }
        }
        let binding = self.binding(ROOT).expect("menu root checked");
        let Some(tree) = binding.tree.as_ref() else {
            return;
        };
        let hover: Vec<_> = menu.hovered.into_iter().collect();
        let pressed: Vec<_> = menu.pressed.into_iter().collect();
        if let Some((backdrop, frame)) = &self.esc_backdrop {
            let mut sub = walk_screen_with_widgets_xy(
                &self.arena,
                backdrop,
                *frame,
                rect,
                scale,
                bg_resolver,
                &[],
                None,
                None,
            );
            translate_to_host(&mut sub, &rect, &host);
            merge_draw_list(list, sub);
        }
        let mut sub = walk_screen_with_control_state_xy(
            &self.arena,
            tree,
            root,
            rect,
            scale,
            bg_resolver,
            &[],
            &hover,
            &pressed,
            None,
            None,
        );
        translate_to_host(&mut sub, &rect, &host);
        merge_draw_list(list, sub);
    }

    pub fn upper_menu_button_bounds(&self) -> Option<[f32; 4]> {
        let binding = self.binding("UpperButtonBarFrame")?;
        let frame = find_descendant(
            &self.arena,
            binding.frame,
            upper_buttonbar::MENU_BUTTON_FRAME,
        )?;
        let host = self.esc_host();
        layout_px_rects_xy(
            &self.arena,
            binding.tree.as_ref()?,
            binding.frame,
            host,
            UiScale::from_host(&host),
        )
        .into_iter()
        .find_map(|(f, bounds)| (f == frame).then_some(bounds))
    }

    pub fn esc_menu_buttons(&self, panel: u32) -> Vec<MenuButton> {
        let host = self.esc_host();
        let scale = UiScale::from_host(&host);
        let Some(rect) = self.esc_panel_rect(panel, host, scale) else {
            return Vec::new();
        };
        let Some(binding) = self.binding(ROOT) else {
            return Vec::new();
        };
        let Some(tree) = &binding.tree else {
            return Vec::new();
        };
        let Some(active) =
            esc_main_state(panel).and_then(|s| find_descendant(&self.arena, binding.frame, s.4))
        else {
            return Vec::new();
        };
        let rects = layout_px_rects_xy(&self.arena, tree, binding.frame, rect, scale);
        let x = rect.c[1] - host.c[1];
        let y = host.c[2] - rect.c[2];
        ESC_MAIN_CASES
            .iter()
            .filter_map(|case| {
                let CaseSource::Fdf(name) = case.source else {
                    return None;
                };
                let frame = find_descendant(&self.arena, active, name)?;
                let shortcut = tree
                    .nodes()
                    .iter()
                    .find(|n| n.name.as_deref() == Some(name))?
                    .properties
                    .iter()
                    .find(|p| p.name == "ControlShortcutKey")
                    .and_then(|p| match p.values.first()? {
                        Value::Str(text) => text.chars().next(),
                        _ => None,
                    });
                let bounds = rects
                    .iter()
                    .find_map(|(f, r)| {
                        (*f == frame).then_some([r[0] + x, r[1] + y, r[2] + x, r[3] + y])
                    })
                    .unwrap_or_default();
                Some(MenuButton {
                    frame,
                    code: case.code,
                    shortcut,
                    bounds,
                })
            })
            .collect()
    }

    #[cfg(feature = "fontraster")]
    pub fn esc_menu_text(
        &self,
        menu: MenuView,
        provider: &crate::render::atlas::AtlasGlyphProvider<'_>,
        strings: &crate::glue::getstr::GetStringTables,
    ) -> Vec<crate::render::frameui::DrawQuad> {
        use crate::render::atlas::emit_screen_text_quads_with_state_xy;
        use crate::render::frameui::widgets::{RuntimeText, RuntimeTextMap};

        let host = self.esc_host();
        let scale = UiScale::from_host(&host);
        let Some(rect) = self.esc_panel_rect(menu.panel, host, scale) else {
            return Vec::new();
        };
        let Some(binding) = self.binding(ROOT) else {
            return Vec::new();
        };
        let Some(tree) = &binding.tree else {
            return Vec::new();
        };
        let text: RuntimeTextMap = tree
            .nodes()
            .iter()
            .filter_map(|n| {
                let frame = find_descendant(&self.arena, binding.frame, n.name.as_deref()?)?;
                let text = strings.get(&n.text.as_ref()?.value, 1024)?;
                Some((frame, RuntimeText { text, valign: None }))
            })
            .collect();
        let mut list = DrawList {
            quads: emit_screen_text_quads_with_state_xy(
                &self.arena,
                tree,
                binding.frame,
                rect,
                scale,
                1.0,
                provider,
                menu.hovered,
                menu.pressed,
                &[],
                Some(&text),
            )
            .quads,
            ..DrawList::default()
        };
        translate_to_host(&mut list, &rect, &host);
        list.quads
    }
}
