//! menuflow 在窗单元测（2026-12-11 第三轮拆分班自根文件外移；`use super::*` 语义不变）。

use super::*;

#[test]
fn vk_of_maps_menu_key_domain() {
    use winit::keyboard::KeyCode;
    assert_eq!(vk_of(KeyCode::Tab), Some(0x09));
    assert_eq!(vk_of(KeyCode::Enter), Some(0x0D));
    assert_eq!(vk_of(KeyCode::Space), Some(0x20));
    assert_eq!(vk_of(KeyCode::Escape), Some(0x1B));
    assert_eq!(vk_of(KeyCode::ShiftLeft), Some(0x10));
    assert_eq!(vk_of(KeyCode::ControlLeft), Some(0x11));
    assert_eq!(vk_of(KeyCode::AltLeft), Some(0x12));
    assert_eq!(vk_of(KeyCode::KeyA), None);
}

#[test]
fn edit_engine_key_of_covers_edit_keys() {
    assert_eq!(edit_engine_key_of(KeyCode::Escape), Some(0x200));
    assert_eq!(edit_engine_key_of(KeyCode::Enter), Some(0x201));
    assert_eq!(edit_engine_key_of(KeyCode::NumpadEnter), Some(0x201));
    assert_eq!(edit_engine_key_of(KeyCode::Backspace), Some(0x202));
    assert_eq!(edit_engine_key_of(KeyCode::ArrowLeft), Some(0x204));
    assert_eq!(edit_engine_key_of(KeyCode::ArrowRight), Some(0x206));
    assert_eq!(edit_engine_key_of(KeyCode::Delete), Some(0x209));
    assert_eq!(edit_engine_key_of(KeyCode::Home), Some(0x20a));
    assert_eq!(edit_engine_key_of(KeyCode::End), Some(0x20b));
    assert_eq!(edit_engine_key_of(KeyCode::KeyA), None);
}

/// E-0233 第 70 轮事实⑤：三层帧写方只有构造与 ScoreScreen 退场族，SetScreen 不触 ⇒ 常规启动下全部胶合屏
/// （屏描述符表 0x6fb69040 的屏号 0..=16）常显；无当前屏不画。旧承载 `[0, 2]` 作废。
#[test]
fn model_bg_layers_visible_on_every_glue_screen() {
    for s in 0..=16u8 {
        assert!(model_bg_layers_visible(Some(s)), "screen {s}");
    }
    assert!(
        model_bg_layers_visible(Some(255)),
        "屏域外的当前屏值同样有屏即画（写方与屏号无关）"
    );
    assert!(!model_bg_layers_visible(None), "无当前屏不画");
}

// ── 屏 4 `NewProfileEditBox` 窗口键入路由（SP4KB-W，C-SP4-KB；2026-12-10 R161）──
// 驱动面＝`route_editbox_press`/`route_ime_commit`（window.rs 事件臂逐字委托的同一
// 函数体＝Some(4) 分派真覆盖），非直调 runtime 接口；入场与聚焦走真实点击
// （`mouse::feed_button`），助手生态与 runtime.rs sp4 形同源（E-0315 消费注记七）。

const SP4WIN_TEST_CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

fn sp4win_corpus_ready() -> bool {
    std::path::Path::new(SP4WIN_TEST_CORPUS)
        .join("War3.mpq")
        .is_file()
}

fn sp4win_assemble() -> MenuRuntime {
    let cfg = crate::menuflow::MenuConfig {
        datadir: Some(SP4WIN_TEST_CORPUS.to_string()),
        prefs_store: crate::menuflow::PrefsStoreKind::Memory,
        boot_screen: Some(2),
        ..Default::default()
    };
    crate::menuflow::assemble::assemble(&cfg).expect("assemble")
}

fn sp4win_click(m: &mut MenuRuntime, x: i32, y: i32) {
    crate::menuflow::mouse::feed_button(
        m,
        crate::game_input::source::InputOrigin::Host,
        1,
        true,
        x,
        y,
    );
    crate::menuflow::mouse::feed_button(
        m,
        crate::game_input::source::InputOrigin::Host,
        1,
        false,
        x,
        y,
    );
}

/// 屏 2 点 `SinglePlayerButton` 走真实入场（延迟切换经泵；sp4_enter 同形）。
fn sp4win_enter_screen4(m: &mut MenuRuntime) {
    let slot2 = m.slots[2].as_ref().expect("screen 2 slot");
    let rects2 = crate::render::frameui::layout_px_rects(
        &m.rt.mgr.arena,
        &slot2.tree,
        slot2.root,
        m.host,
        crate::menuflow::runtime::ui_scale_of(&m.host),
    );
    let (cx, cy) = rects2
        .iter()
        .rev()
        .find(|(fid, _)| {
            m.rt.mgr.arena.body(*fid).fdf_name.as_deref() == Some("SinglePlayerButton")
        })
        .map(|(_, r)| (((r[0] + r[2]) * 0.5) as i32, ((r[1] + r[3]) * 0.5) as i32))
        .expect("SinglePlayerButton rect");
    sp4win_click(m, cx, cy);
    for step in 0..80u32 {
        if m.rt.mgr.current == Some(4) {
            break;
        }
        m.pump_case_timers(0.25 * (step as f64 + 1.0));
    }
    assert_eq!(m.rt.mgr.current, Some(4), "should enter screen 4");
    m.refresh();
}

/// 屏 4 布局矩形（`layout_px_rects_with_widgets` 真测叠层＝refresh/命中同一求解面，
/// E-0315 消费注记七 C1 自适应族前提）。
fn sp4win_rect(m: &MenuRuntime, name: &str) -> Option<[f32; 4]> {
    let slot = m.slots[4].as_ref().expect("screen 4 slot");
    #[cfg(feature = "fontraster")]
    let ov = crate::render::WidgetRenderOverlay::adaptive(
        m.text_measurer.as_ref().map(|mm| mm.handle().0),
    );
    #[cfg(not(feature = "fontraster"))]
    let ov = crate::render::WidgetRenderOverlay::adaptive(None);
    crate::render::frameui::layout_px_rects_with_widgets(
        &m.rt.mgr.arena,
        &slot.tree,
        slot.root,
        m.host,
        m.ui_scale(),
        &ov,
    )
    .iter()
    .rev()
    .find(|(fid, _)| m.rt.mgr.arena.body(*fid).fdf_name.as_deref() == Some(name))
    .map(|(_, r)| *r)
}

fn sp4win_edit(m: &MenuRuntime) -> &crate::glue::widgets::EditBoxState {
    &m.sp_profile.as_ref().expect("sp_profile").edit
}

fn sp4win_press(m: &mut MenuRuntime, code: winit::keyboard::KeyCode, text: Option<&str>) -> bool {
    route_editbox_press(m, 0.0, &InputReadings::default(), code, text)
}

/// T1/T2/T3/T4/T5/T6：屏 4 分派面向量组——字符逐字入框、槽 21 编辑键、
/// Enter 0x201 登记读数、IME 逐字、Ctrl 门、失焦门、模态弹窗门。
#[test]
fn sp4win_screen4_keyboard_routes_typing_edit_keys_gates() {
    if !sp4win_corpus_ready() {
        println!("SKIP sp4win_screen4: corpus missing");
        return;
    }
    use winit::keyboard::KeyCode;
    let mut m = sp4win_assemble();
    assert_eq!(m.rt.mgr.current, Some(2));
    sp4win_enter_screen4(&mut m);

    // T5a 未聚焦：字符不入框（handle_char 未聚焦门），路由不消费。
    assert!(
        !sp4win_press(&mut m, KeyCode::KeyA, Some("a")),
        "未聚焦字符不消费"
    );
    assert_eq!(sp4win_edit(&m).text, "", "未聚焦零写入");

    // T1 点击编辑框获焦 → 字符域逐字入框。
    let r = sp4win_rect(&m, "NewProfileEditBox").expect("NewProfileEditBox 帧在场");
    let (cx, cy) = ((r[0] + r[2]) * 0.5, (r[1] + r[3]) * 0.5);
    sp4win_click(&mut m, cx as i32, cy as i32);
    assert!(sp4win_edit(&m).focused, "框内按下＝获焦（E-0315 事实⑤）");
    for ch in "Hero".chars() {
        assert!(
            sp4win_press(&mut m, KeyCode::KeyH, Some(&ch.to_string())),
            "字符 {ch} 应消费"
        );
    }
    assert_eq!(sp4win_edit(&m).text, "Hero", "T1 字符逐字入框");

    // T2 编辑键（CEditBox 槽 21 键表）经路由消费即止。
    assert!(sp4win_press(&mut m, KeyCode::Backspace, None), "退格 0x202");
    assert_eq!(sp4win_edit(&m).text, "Her");
    assert!(sp4win_press(&mut m, KeyCode::ArrowLeft, None), "← 0x204");
    assert_eq!(sp4win_edit(&m).cursor, 2, "左移一字符");
    assert!(sp4win_press(&mut m, KeyCode::ArrowRight, None), "→ 0x206");
    assert_eq!(sp4win_edit(&m).cursor, 3, "右移还原");
    assert!(sp4win_press(&mut m, KeyCode::Home, None), "Home 0x20a");
    assert_eq!(sp4win_edit(&m).cursor, 0, "到首");
    assert!(sp4win_press(&mut m, KeyCode::ArrowRight, None), "→");
    assert!(sp4win_press(&mut m, KeyCode::Delete, None), "Delete 0x209");
    assert_eq!(sp4win_edit(&m).text, "Hr", "删 'e'（cursor 前向删）");
    assert_eq!(sp4win_edit(&m).cursor, 1, "删后 cursor 不动");
    assert!(sp4win_press(&mut m, KeyCode::End, None), "End 0x20b");
    assert_eq!(sp4win_edit(&m).cursor, 2, "到尾");
    assert!(
        !sp4win_press(&mut m, KeyCode::Delete, None),
        "cursor==len 时 Delete 零消费（delete() 空前向门）"
    );

    // T3 Enter＝0x201 登记读数（不派发 case——sp_profile 未决①口径），屏号不变。
    assert!(
        sp4win_press(&mut m, KeyCode::Enter, Some("\r")),
        "Enter 消费"
    );
    assert_eq!(
        m.sp_profile.as_ref().unwrap().last_enter_engine_key,
        Some(0x201),
        "0x201 登记读数"
    );
    assert_eq!(m.rt.mgr.current, Some(4), "Enter 不切屏（未决①不派发）");

    // T4 IME 提交（Some(4) 臂逐字；控制字符滤除形与屏 3/8|11 同）。
    route_ime_commit(&mut m, 0.0, "雷\u{0}神");
    assert_eq!(sp4win_edit(&m).text, "Hr雷神", "IME 逐字入框");

    // Ctrl 按住＝字符域不放行（字母无编辑键→落导航→unrouted 面）。
    let mut ctrl_mods = InputReadings::default();
    ctrl_mods.ctrl = true;
    assert!(
        !route_editbox_press(&mut m, 0.0, &ctrl_mods, KeyCode::KeyA, Some("a")),
        "Ctrl 按住字符域不放行"
    );
    assert_eq!(sp4win_edit(&m).text, "Hr雷神", "Ctrl 输入零写入");

    // T5b 框外点击＝零焦点写（焦点舞步形 MENU-FOCUS2-W：屏根按下无舞步＝焦点保持；
    // E-0325 增补六事实㉓ 域B bit7 置位站普查恰三类＝屏类无关静态链——旧「框外
    // 失焦」粗模型断言随 handle_press_at 舞步形改写作废）⇒键入照常消费。
    sp4win_click(&mut m, 8, 8);
    assert!(
        sp4win_edit(&m).focused,
        "框外按下＝零焦点写（焦点保持，R177 舞步形）"
    );
    assert!(
        sp4win_press(&mut m, KeyCode::KeyA, Some("a")),
        "焦点保持⇒字符照常消费"
    );
    assert_eq!(sp4win_edit(&m).text, "Hr雷神a", "键入照常入框");

    // T6 模态弹窗不消费（dialog_visible 门经路由面命中；menuflow.rs 同形开窗）。
    crate::menuflow::mouse::show_war3_dialog(&mut m, 1, "sp4win-modal", 5, None);
    assert!(crate::menuflow::mouse::dialog_blocks(&m), "弹窗在场");
    assert!(
        !sp4win_press(&mut m, KeyCode::KeyA, Some("a")),
        "模态字符不消费"
    );
    assert!(
        !sp4win_press(&mut m, KeyCode::Backspace, None),
        "模态编辑键不消费"
    );
    assert_eq!(
        sp4win_edit(&m).text,
        "Hr雷神a",
        "模态输入零写入（T5b 后基线）"
    );
}

/// T7：聚焦态 ESC 不被屏 4 臂吞（0x200 过滤＝C-SP4-KB 调用方保留），落既有导航尾
/// （`vk_of`→`key_face`→`feed_face`）退回原导航屏。
#[test]
fn sp4win_screen4_escape_not_consumed_returns_to_navigation() {
    if !sp4win_corpus_ready() {
        println!("SKIP sp4win_screen4: corpus missing");
        return;
    }
    use winit::keyboard::KeyCode;
    let mut m = sp4win_assemble();
    sp4win_enter_screen4(&mut m);
    let r = sp4win_rect(&m, "NewProfileEditBox").expect("NewProfileEditBox 帧在场");
    sp4win_click(
        &mut m,
        ((r[0] + r[2]) * 0.5) as i32,
        ((r[1] + r[3]) * 0.5) as i32,
    );
    assert!(sp4win_edit(&m).focused, "聚焦态按 ESC");

    assert!(
        !sp4win_press(&mut m, KeyCode::Escape, Some("\u{1b}")),
        "ESC 0x200 被路由过滤＝不消费"
    );
    assert_eq!(sp4win_edit(&m).text, "", "ESC 不改变正文");

    // 导航尾＝window.rs 事件臂既有后段逐字（vk_of→key_face→feed_face）。
    let vk = vk_of(KeyCode::Escape).expect("ESC in vk_of");
    assert_eq!(vk, 0x1B, "E-0174 键码门：Escape→0x1B");
    let face = evtrt::key_face(vk);
    m.feed_face(face, &InputReadings::default());
    for step in 0..80u32 {
        if m.rt.mgr.current != Some(4) {
            break;
        }
        m.pump_case_timers(0.25 * (step as f64 + 1.0));
    }
    assert_eq!(m.rt.mgr.current, Some(2), "ESC 退回原导航（屏 4→2）");
}
