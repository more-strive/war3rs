//! Window input for the in-match menu exit path. E-0340 `FUN_6f3520f0`
//! opens CEscMenu on F10, E-0167 routes Escape within it, and E-0192 supplies
//! MainPanel event cases. The quit action is E-0340 `FUN_6f3a56d0`.

use war3::game_hud::esc_menu::MenuView;
use war3::game_hud::HudRuntime;
use war3::game_input::esc_state_route;
use war3::glue::cases::ESC_MAIN_CASES;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::keyboard::{KeyCode, PhysicalKey};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Button {
    Menu,
    Case(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Exit {
    Match,
    Program,
}

#[derive(Default)]
pub(super) struct MatchMenu {
    panel: u32,
    pressed: Option<Button>,
    mouse: Option<[f32; 2]>,
    pub(super) exit: Option<Exit>,
}

impl MatchMenu {
    pub(super) fn view(&self, hud: &HudRuntime) -> Option<MenuView> {
        if self.panel == 0 {
            return None;
        }
        let frame_of = |button| {
            let Button::Case(code) = button else {
                return None;
            };
            hud.esc_menu_buttons(self.panel)
                .into_iter()
                .find(|b| b.code == code)
                .map(|b| b.frame)
        };
        Some(MenuView {
            panel: self.panel,
            hovered: self.hit(hud).and_then(frame_of),
            pressed: self.pressed.and_then(frame_of),
        })
    }

    fn hit(&self, hud: &HudRuntime) -> Option<Button> {
        let [x, y] = self.mouse?;
        let inside = |[x0, y0, x1, y1]: [f32; 4]| x0 <= x && y0 <= y && x < x1 && y < y1;
        if self.panel == 0 {
            return hud
                .upper_menu_button_bounds()
                .filter(|&r| inside(r))
                .map(|_| Button::Menu);
        }
        hud.esc_menu_buttons(self.panel)
            .into_iter()
            .rev()
            .find(|b| inside(b.bounds))
            .map(|b| Button::Case(b.code))
    }

    fn activate(&mut self, button: Button) {
        self.pressed = None;
        self.panel = match (self.panel, button) {
            (0, Button::Menu) => 1,
            (1, Button::Case(7)) => 2,
            (1, Button::Case(8)) => 0,
            (2, Button::Case(9)) => 1,
            (2, Button::Case(0xb)) => {
                self.exit = Some(Exit::Match);
                0
            }
            (2, Button::Case(0xc)) => 3,
            (3, Button::Case(0xd)) => {
                self.exit = Some(Exit::Program);
                0
            }
            (3, Button::Case(0xe)) => 2,
            _ => self.panel,
        };
    }

    fn back(&mut self) {
        let route = esc_state_route(self.panel, self.panel != 0);
        if let Some(case) = ESC_MAIN_CASES
            .iter()
            .find(|c| c.handler_va == route.target_va)
        {
            self.activate(Button::Case(case.code));
        }
    }

    pub(super) fn on_event(
        &mut self,
        hud: &HudRuntime,
        event: &WindowEvent,
        window: [u32; 2],
    ) -> bool {
        let modal = self.panel != 0;
        match event {
            WindowEvent::Focused(false) => {
                self.pressed = None;
                self.mouse = None;
                false
            }
            WindowEvent::CursorMoved { position, .. } => {
                let ctx = hud.asset_context();
                self.mouse = Some(war3::game_hud::first_frame::cursor_to_ctx_px(
                    [position.x as i32, position.y as i32],
                    window,
                    [ctx.width as f32, ctx.height as f32],
                ));
                modal
            }
            WindowEvent::CursorLeft { .. } => {
                self.mouse = None;
                modal
            }
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } => {
                let hit = self.hit(hud);
                if *state == ElementState::Pressed {
                    self.pressed = hit;
                    modal || hit.is_some()
                } else {
                    let pressed = self.pressed.take();
                    if let Some(button) = pressed.filter(|&button| Some(button) == hit) {
                        self.activate(button);
                    }
                    modal || pressed.is_some()
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if event.state == ElementState::Pressed && !event.repeat {
                    match event.physical_key {
                        PhysicalKey::Code(KeyCode::F10) if modal => self.back(),
                        PhysicalKey::Code(KeyCode::F10) => self.activate(Button::Menu),
                        PhysicalKey::Code(KeyCode::Escape) if modal => self.back(),
                        PhysicalKey::Code(code) if modal => {
                            let shortcut =
                                war3::game_input::winit_host::vk_of(code).and_then(char::from_u32);
                            if let Some(button) = hud
                                .esc_menu_buttons(self.panel)
                                .into_iter()
                                .find(|b| shortcut.is_some() && shortcut == b.shortcut)
                            {
                                self.activate(Button::Case(button.code));
                            }
                        }
                        _ => {}
                    }
                }
                modal || event.physical_key == PhysicalKey::Code(KeyCode::F10)
            }
            WindowEvent::MouseInput { .. } | WindowEvent::MouseWheel { .. } => modal,
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn esc_match_menu_quit_requires_the_end_game_panel() {
        let mut menu = MatchMenu::default();
        menu.activate(Button::Menu);
        menu.activate(Button::Case(0xb));
        assert_eq!(menu.exit, None);
        menu.activate(Button::Case(7));
        menu.back();
        assert_eq!(menu.panel, 1);
        menu.activate(Button::Case(7));
        menu.activate(Button::Case(0xb));
        assert_eq!(menu.exit, Some(Exit::Match));
        assert_eq!(menu.panel, 0);
    }

    #[test]
    fn esc_match_menu_uses_live_fdf_button_rectangles() {
        use std::path::Path;
        use war3::game_hud::HudAssetContext;
        use war3::game_session::{LoadPolicy, LoadSession, StartOutcome};

        let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata");
        let root = corpus.join("WarcraftIIIFrozenThrone");
        let map = corpus.join("DotA v6.83d.w3x");
        if !root.join("Game.dll").is_file() || !map.is_file() {
            assert_ne!(
                std::env::var("WAR3_REQUIRE_DOTA_CORPUS").as_deref(),
                Ok("1")
            );
            return;
        }
        let StartOutcome::Started(session) = LoadSession::new(map, LoadPolicy::MENU_PLAY).run()
        else {
            panic!("DotA load failed");
        };
        let mut hud = HudRuntime::bind(&session, HudAssetContext::new(root)).unwrap();
        let [x0, y0, x1, y1] = hud.upper_menu_button_bounds().expect("upper menu button");
        let mut menu = MatchMenu {
            mouse: Some([(x0 + x1) / 2.0, (y0 + y1) / 2.0]),
            ..MatchMenu::default()
        };
        assert!(menu.hit(&hud) == Some(Button::Menu));
        println!("menu center {:?}", menu.mouse);
        menu.activate(Button::Menu);
        for code in [7, 0xb] {
            let (list, _) = hud.first_frame_with_menu(menu.view(&hud));
            assert!(!list.quads.is_empty());
            let [x0, y0, x1, y1] = hud
                .esc_menu_buttons(menu.panel)
                .into_iter()
                .find(|b| b.code == code)
                .unwrap()
                .bounds;
            assert!(x0 < x1 && y0 < y1, "case={code:#x}");
            menu.mouse = Some([(x0 + x1) / 2.0, (y0 + y1) / 2.0]);
            println!("case {code:#x} center {:?}", menu.mouse);
            let button = menu.hit(&hud).unwrap();
            assert!(button == Button::Case(code));
            menu.activate(button);
        }
        assert_eq!(menu.exit, Some(Exit::Match));
    }
}
