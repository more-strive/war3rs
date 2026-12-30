//! Window input for the in-match menu exit path. E-0340 `FUN_6f3520f0`
//! opens CEscMenu on F10, E-0167 routes Escape within it, and E-0192 supplies
//! MainPanel event cases. The quit action is E-0340 `FUN_6f3a56d0`.

use war3::game_hud::{HudRuntime, UpperDialog};
use war3::game_hud::esc_menu::MenuView;
use war3::game_input::esc_state_route;
use war3::glue::cases::ESC_MAIN_CASES;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::keyboard::{KeyCode, PhysicalKey};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Button {
    Menu,
    Dialog(UpperDialog),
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
    upper_pressed: Option<usize>,
    mouse: Option<[f32; 2]>,
    pub(super) exit: Option<Exit>,
}

impl MatchMenu {
    pub(super) fn is_modal(&self)->bool {self.panel!=0}

    pub(super) fn quests_open(&self)->bool {self.panel == UpperDialog::Quests as u32}

    fn upper_button(hud:&HudRuntime,index:usize)->Option<Button>{
        if !hud.upper_enabled(index) {return None}
        let dialog=match index {
            0=>UpperDialog::Quests,
            1=>return Some(Button::Menu),
            2=>UpperDialog::Allies,
            3=>UpperDialog::Chat,
            _=>return None,
        };
        hud.binding(hud.upper_dialog_name(dialog))?.tree.as_ref()?;
        Some(Button::Dialog(dialog))
    }

    // E-0335 FUN_6f3520f0 cases 308..30b in a live non-replay match.
    fn upper_key(&mut self,hud:&HudRuntime,key:KeyCode,press:bool)->bool{
        let index=match key {
            KeyCode::F9=>0,KeyCode::F10=>1,KeyCode::F11=>2,KeyCode::F12=>3,
            _=>return false
        };
        if press {
            if self.is_modal(){
                if key==KeyCode::F10 && UpperDialog::from_panel(self.panel).is_none() {self.back()}
            } else if let Some(button)=Self::upper_button(hud,index) {
                self.activate(button)
            }
        }
        true
    }

    pub(super) fn upper_view(&self, _hud: &HudRuntime) -> war3::game_hud::UpperButtonInput {
        if self.panel != 0 {
            return Default::default();
        }
        war3::game_hud::UpperButtonInput {
            cursor: self.mouse,
            // E-0209 C4 CSimpleButton: state 2 (Pushed) persists while the
            // cursor leaves the button; only release/leave/focus clears it.
            pressed: self.upper_pressed,
        }
    }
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
            return Self::upper_button(hud,hud.upper_button_at([x,y])?);
        }
        hud.esc_menu_buttons(self.panel)
            .into_iter()
            .rev()
            .find(|b| inside(b.bounds))
            .map(|b| Button::Case(b.code))
    }

    fn activate(&mut self, button: Button) {
        self.pressed = None;
        self.upper_pressed=None;
        self.panel = match (self.panel, button) {
            (0, Button::Dialog(dialog))=>dialog as u32,
            (panel, Button::Case(_)) if UpperDialog::from_panel(panel).is_some()=>0,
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
        if UpperDialog::from_panel(self.panel).is_some() {
            self.panel=0;
            self.pressed=None;
            self.upper_pressed=None;
            return
        }
        let route = esc_state_route(self.panel, self.panel != 0);
        if let Some(case) = ESC_MAIN_CASES
            .iter()
            .find(|c| c.handler_va == route.target_va)
        {
            self.activate(Button::Case(case.code));
        }
    }

    pub(super) fn set_cursor_position(&mut self, x: f32, y: f32) {
        self.mouse = Some([x, y]);
    }

    pub(super) fn on_event(&mut self, hud: &HudRuntime, event: &WindowEvent) -> bool {
        let modal = self.panel != 0;
        match event {
            WindowEvent::Focused(false) => {
                self.pressed = None;
                self.upper_pressed = None;
                self.mouse = None;
                false
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.set_cursor_position(position.x as f32, position.y as f32);
                modal
            }
            WindowEvent::CursorLeft { .. } => {
                self.mouse = None;
                self.pressed = None;
                self.upper_pressed = None;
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
                    if !modal {
                        // Disabled upper buttons never enter Pushed (CSimpleButton
                        // press gate) and their press is not consumed here.
                        self.upper_pressed = hit.and_then(|_| {
                            self.mouse.and_then(|p| hud.upper_button_at(p))
                        });
                    }
                    modal || self.upper_pressed.is_some()
                } else {
                    let upper_pressed = self.upper_pressed.take().is_some();
                    let pressed = self.pressed.take();
                    if let Some(button) = pressed.filter(|&button| Some(button) == hit) {
                        self.activate(button);
                    }
                    modal || upper_pressed || pressed.is_some()
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(code)=event.physical_key {
                    if self.upper_key(hud,code,event.state==ElementState::Pressed && !event.repeat){return true}
                }
                if event.state == ElementState::Pressed && !event.repeat {
                    match event.physical_key {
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
                modal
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
        let [Some(quests), Some(menu_rect), Some(_), Some(_)] = hud.upper_button_bounds() else {
            panic!("all four FDF upper buttons must resolve");
        };
        let p = [
            (menu_rect[0] + menu_rect[2]) / 2.0,
            (menu_rect[1] + menu_rect[3]) / 2.0,
        ];
        let input = war3::game_hud::UpperButtonInput {
            cursor: Some(p),
            pressed: Some(1),
        };
        let (upper, _) = hud.first_frame_with_controls(None, Some(input));
        let button_quads: Vec<_> = upper
            .quads
            .iter()
            .filter(|q| {
                upper.textures[q.texture as usize]
                    .to_ascii_lowercase()
                    .ends_with("console-buttonstates2.blp")
            })
            .collect();
        assert_eq!(
            button_quads.len(),
            5,
            "four buttons and the hovered ADD quad"
        );
        assert!(
            button_quads
                .iter()
                .any(|q| q.dst == quests && q.uv[1] == 0.5)
        );
        assert!(
            button_quads
                .iter()
                .any(|q| q.dst == menu_rect && q.uv[1] == 0.25)
        );
        assert!(
            button_quads
                .iter()
                .any(|q| q.dst == menu_rect && upper.texture_modes[q.texture as usize] == 3)
        );
        #[cfg(feature = "fontraster")]
        {
            use war3::fdf::tree::StringDomain;
            use war3::glue::getstr::GetStringTables;
            use war3::render::atlas::AtlasGlyphProvider;

            let bytes = hud.read_bytes("UI\\FrameDef\\GlobalStrings.fdf").unwrap();
            let doc = war3::fdf::parse(std::str::from_utf8(&bytes).unwrap()).unwrap();
            let domain = StringDomain::from_documents([&doc].into_iter()).unwrap();
            let strings = GetStringTables::from_domains(&domain, &StringDomain::default());
            let font =
                war3::menuflow::assemble::font::assemble_font_reads(&mut |p| hud.read_bytes(p))
                    .unwrap();
            let mut provider =
                AtlasGlyphProvider::new(font.cache, font.atlas, 0).with_font_file(font.file);
            if let Some(cache) = font.cjk_cache {
                provider = provider.with_cjk_cache(cache);
            }
            for [width, height] in [[800.0, 600.0], [1280.0, 720.0], [640.0, 480.0]] {
                let fps = war3::render::frameui::fps_overlay_quads(
                    "FPS: 60",
                    [width, height],
                    0.015625,
                    &provider.unnamed_code_frame_face_view(),
                );
                assert!(!fps.is_empty());
                assert!(fps.iter().all(|q| {
                    q.dst[0] > 0.0
                        && q.dst[2] < 0.12 * width
                        && q.dst[1] > 0.95 * height
                        && q.dst[3] <= height
                }));
            }
            let glyphs = hud.upper_button_text(input, &provider, &strings);
            for (button, [x0, _, x1, _]) in
                hud.upper_button_bounds().into_iter().flatten().enumerate()
            {
                assert!(
                    glyphs.iter().any(|q| x0 < q.dst[2] && q.dst[0] < x1),
                    "button {button}: bounds [{x0}, {x1}], glyphs {:?}, quests {:?}",
                    glyphs.iter().map(|q| q.dst).collect::<Vec<_>>(),
                    strings.get("QUESTS", 256)
                );
            }
        }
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

        let base_upper = hud.upper_menu_button_bounds().unwrap();
        menu.panel = 1;
        hud.first_frame_with_menu(menu.view(&hud));
        let base_panel = hud.esc_menu_buttons(1);
        assert!(!base_panel.is_empty());
        for (width, height) in [(1280, 720), (640, 480), (800, 600)] {
            hud.resize_viewport(width, height);
            hud.resize_viewport(0, 0);
            let check_scale = |old: [f32; 4], new: [f32; 4]| {
                let factors = [width as f32 / 800.0, height as f32 / 600.0];
                for i in 0..4 {
                    assert!((old[i] * factors[i % 2] - new[i]).abs() < 0.002);
                }
            };
            let upper = hud.upper_menu_button_bounds().unwrap();
            check_scale(base_upper, upper);
            let center = |r: [f32; 4]| [(r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0];
            menu.panel = 0;
            menu.mouse = Some(center(upper));
            assert!(menu.hit(&hud) == Some(Button::Menu));
            menu.panel = 1;
            let panel = hud.esc_menu_buttons(1);
            assert_eq!(panel.len(), base_panel.len());
            for (old, new) in base_panel.iter().zip(panel) {
                assert_eq!(old.frame, new.frame);
                check_scale(old.bounds, new.bounds);
                if new.code == 7 {
                    menu.mouse = Some(center(new.bounds));
                    assert!(menu.hit(&hud) == Some(Button::Case(7)));
                }
            }
        }
    }
}

#[cfg(test)]
pub(super) fn verify_upper_disabled_quests(hud:&HudRuntime){
    assert!(!hud.upper_enabled(0));
    let mut menu=MatchMenu::default();
    let pointer=|state| WindowEvent::MouseInput{device_id:winit::event::DeviceId::dummy(),state,button:MouseButton::Left};
    let bounds=hud.upper_button_bounds();
    let Some(r)=bounds[0] else {panic!("Quests bounds {bounds:?}")};
    menu.mouse=Some([(r[0]+r[2])/2.,(r[1]+r[3])/2.]);
    assert_eq!(menu.hit(hud),None);
    assert!(!menu.on_event(hud,&pointer(ElementState::Pressed)));
    assert_eq!(menu.upper_view(hud).pressed,None);
    assert!(!menu.on_event(hud,&pointer(ElementState::Released)));
    assert!(!menu.is_modal());
    assert!(menu.upper_key(hud,KeyCode::F9,true));
    assert!(!menu.is_modal());
}

#[cfg(test)]
pub(super) fn verify_upper_controls(hud:&mut HudRuntime){
    let mut menu=MatchMenu::default();
    let pointer=|state| WindowEvent::MouseInput{device_id:winit::event::DeviceId::dummy(),state,button:MouseButton::Left};
    let press=pointer(ElementState::Pressed);
    let release=pointer(ElementState::Released);
    let center=|r:[f32;4]|[(r[0]+r[2])/2.,(r[1]+r[3])/2.];
    let moved=|p:[f32;2]| WindowEvent::CursorMoved{
        device_id:winit::event::DeviceId::dummy(),
        position:winit::dpi::PhysicalPosition::new(p[0] as f64,p[1] as f64),
    };
    let away=[0.5,0.5];
    for (i,key) in [KeyCode::F9,KeyCode::F10,KeyCode::F11,KeyCode::F12].into_iter().enumerate(){
        let target=center(hud.upper_button_bounds()[i].unwrap());
        // A press only activates when released over the same button.
        menu.set_cursor_position(target[0], target[1]);
        assert!(menu.on_event(hud,&press));
        assert_eq!(menu.upper_view(hud).pressed,Some(i));
        // E-0209 C4: losing focus clears Pushed and the cursor.
        assert!(!menu.on_event(hud,&WindowEvent::Focused(false)));
        let uv=menu.upper_view(hud);
        assert!(uv.pressed.is_none() && uv.cursor.is_none(),"focus lost: Pushed cleared");
        // 恢复按下进入拖离段（既有流照旧）。
        menu.mouse=Some(target);
        assert!(menu.on_event(hud,&press));
        assert_eq!(menu.upper_view(hud).pressed,Some(i));
        // E-0209 C4 CSimpleButton: Pushed persists while the cursor leaves;
        // releasing away cancels, then re-pressing and releasing back over the
        // same button activates.
        assert!(!menu.on_event(hud,&moved(away)));
        assert_eq!(menu.upper_view(hud).pressed,Some(i));
        assert!(menu.on_event(hud,&release));
        assert!(!menu.is_modal());
        menu.mouse=Some(target);
        assert!(menu.on_event(hud,&press));
        assert_eq!(menu.upper_view(hud).pressed,Some(i));
        assert!(!menu.on_event(hud,&moved(away)));
        assert_eq!(menu.upper_view(hud).pressed,Some(i));
        assert!(!menu.on_event(hud,&moved(target)));
        assert_eq!(menu.upper_view(hud).pressed,Some(i));
        assert!(menu.on_event(hud,&release));
        let panel=menu.panel;
        assert_eq!(panel,[0x240,1,0x238,0x23c][i]);
        // E-0333 H 系模态拦截面：模态打开 ⇒ 顶栏悬停输入清空（光标/按态
        // 不向顶栏发射；upper_view 返回默认视图）。
        let uv=menu.upper_view(hud);
        assert!(uv.cursor.is_none() && uv.pressed.is_none(),"modal upper_view must default");
        let (draw,stats)=hud.first_frame_with_controls(menu.view(hud),Some(menu.upper_view(hud)));
        let (bare,_)=hud.first_frame_with_controls(None,Some(Default::default()));
        assert!(draw.quads.len()>bare.quads.len(),"panel={panel:#x} {:?}",stats.missing_textures);
        // While modal, background clicks and other top keys are consumed.
        menu.mouse=Some(away);
        assert!(menu.on_event(hud,&press));
        assert!(menu.on_event(hud,&release));
        assert_eq!(panel,menu.panel);
        assert_eq!(menu.view(hud).unwrap().pressed,None);
        for other in [KeyCode::F9,KeyCode::F11,KeyCode::F12] {
            assert!(menu.upper_key(hud,other,true));
            assert_eq!(panel,menu.panel);
        }
        // Releases cannot activate without the same-button press.
        menu.mouse=None;
        assert!(menu.on_event(hud,&press));
        assert!(menu.on_event(hud,&release));
        assert_eq!(panel,menu.panel);
        let close=hud.esc_menu_buttons(panel).into_iter().find(|b|panel!=1 || b.code==8).unwrap();
        assert!(close.bounds[2]>close.bounds[0] && close.bounds[3]>close.bounds[1],"{panel} {:?}",close.bounds);
        menu.mouse=Some(center(close.bounds));
        assert!(menu.on_event(hud,&press));
        assert!(menu.on_event(hud,&release));
        assert!(!menu.is_modal());
        // 模态关闭 ⇒ 顶栏悬停恢复（光标重新进入 upper_view）。
        let uv=menu.upper_view(hud);
        assert_eq!(uv.cursor,Some(center(close.bounds)),"modal closed: hover restored");
        assert!(menu.upper_key(hud,key,true));
        assert_eq!(menu.panel,panel);
        menu.back();
        assert!(!menu.is_modal());
    }
    // 单机/多人 Chat 第 4 钮：文案键对（chat_text_keys，E-0209 C4 单人改写
    // KEY_LOG/LOG）与对话框帧名同门（单机 LogDialog／多人 ChatDialog）。
    assert_eq!(hud.upper_dialog_name(UpperDialog::Chat),"LogDialog");
    hud.set_upper_multiplayer(true);
    assert_eq!(hud.upper_dialog_name(UpperDialog::Chat),"ChatDialog");
    hud.set_upper_multiplayer(false);
    assert_eq!(hud.upper_dialog_name(UpperDialog::Chat),"LogDialog");
}
