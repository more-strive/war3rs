//! E-0177 消费验收：`glue::gameover` 与既有静态面对合。
//!
//! 对合对象：`dialog`（GOM ClassRow / GRD Family59Row）、`hudframes`（39 项
//! 注册表 GRD 行 + FDF 档映射 + slot55 锚）、`glue::gameui`（宿主域/惰性
//! getter/工厂表）。全部为已登记证据的交叉校验，不引入新取证。

use war3::dialog;
use war3::glue::gameover;
use war3::glue::gameover::frame_vt::{HIDE, SHOW};
use war3::glue::gameui;
use war3::hudframes;

#[test]
fn gom_row_matches_dialog_class_table() {
    let row = dialog::IN_GAME
        .iter()
        .find(|r| r.name == "CGameOverMenu")
        .expect("dialog::IN_GAME 缺 CGameOverMenu 行");
    assert_eq!(row.raw_name, gameover::RTTI_NAME);
    assert_eq!(row.vt_va, gameover::targets::VT_VA);
    assert_eq!(row.slots as usize, gameover::SLOTS.len());
    assert_eq!(row.writers.len(), 1);
    assert_eq!(row.writers[0], gameui::targets::GOM_CTOR_VA);
}

#[test]
fn grd_row_matches_family59_table() {
    let row = dialog::FAMILY_59
        .iter()
        .find(|r| r.name == "CGameResultDialog")
        .expect("dialog::FAMILY_59 缺 CGameResultDialog 行");
    assert_eq!(row.main_vt_va, 0x6f99_0c08);
    assert_eq!(row.secondary_vt_va, 0x6f99_0cf8);
    assert!(row
        .overrides
        .contains(&(3, gameover::targets::GRD_SLOT3_VA)));
    assert!(row
        .overrides
        .contains(&(55, gameover::targets::GRD_SLOT55_VA)));
    assert_eq!(gameover::GRD_RTTI_NAME, ".?AVCGameResultDialog@@");
    assert_eq!(gameover::targets::GRD_SLOT3_VA, dialog::GAMERESULT_SLOT3_VA);
    assert_eq!(
        gameover::targets::GRD_RESTART_BODY_VA,
        dialog::GAMERESULT_SLOT3_ZERO_EVENT_VA
    );
    assert_eq!(
        gameover::targets::GRD_SLOT55_VA,
        dialog::GAMERESULT_SLOT55_VA
    );
}

#[test]
fn grd_row_matches_hudframes_registry() {
    let frame = hudframes::FRAMES
        .iter()
        .find(|f| f.name == gameover::targets::GRD_NAME)
        .expect("hudframes::FRAMES 缺 GameResultDialog");
    assert_eq!(frame.wrap, gameover::targets::GRD_FACTORY_VA);
    assert_eq!(frame.size, gameover::targets::GRD_OBJECT_SIZE);
    assert_eq!(frame.ctor, dialog::GAMERESULT_CTOR_VA);
    assert_eq!(frame.slot3, gameover::targets::GRD_SLOT3_VA);
    assert_eq!(frame.slot55, gameover::targets::GRD_SLOT55_VA);
    assert_eq!(frame.vt, 0x6f99_0c08);
    assert_eq!(frame.slots, 59);

    assert_eq!(
        hudframes::fdf_archive(gameover::targets::GRD_NAME),
        Some(("GameResultDialog.fdf", "War3Patch"))
    );
}

#[test]
fn slot55_anchors_cover_binding_table_and_text() {
    let anchors = hudframes::slot55_anchors(gameover::targets::GRD_NAME);
    assert_eq!(anchors.len(), 4);
    for b in &gameover::GRD_BUTTONS {
        assert!(anchors.contains(&b.name), "FDF 锚缺 {}", b.name);
    }
    assert!(anchors.contains(&gameover::GRD_TEXT.name));
    // 档序：文本在前、三按钮随后。
    assert_eq!(anchors[0], gameover::GRD_TEXT.name);
    assert_eq!(anchors[1], gameover::GRD_BUTTONS[0].name);
    assert_eq!(anchors[2], gameover::GRD_BUTTONS[1].name);
    assert_eq!(anchors[3], gameover::GRD_BUTTONS[2].name);
}

#[test]
fn gameui_host_face_matches() {
    assert_eq!(gameover::HOST_DOMAIN_OFF, gameui::domain::GAME_OVER_MENU);
    let lazy = gameui::lazy_at(gameover::HOST_DOMAIN_OFF).expect("gameui 惰性域表缺 +0x22c");
    assert_eq!(lazy.class, "CGameOverMenu");
    assert_eq!(lazy.ctor_va, gameui::targets::GOM_CTOR_VA);
    assert_eq!(lazy.lazy_by, gameui::targets::GOM_LAZY_GETTER_VA);
    assert_eq!(lazy.object_size, gameover::targets::OBJECT_SIZE);

    let entry = gameui::factory_by_name(gameover::targets::GRD_NAME)
        .expect("39 项工厂表缺 GameResultDialog");
    assert_eq!(entry.factory_va, gameover::targets::GRD_FACTORY_VA);
}

#[test]
fn frame_polarity_documented_orientation() {
    // E-0177 三行为证据：0xd4=显示、0xd0=隐藏。
    assert_eq!(SHOW, 0xd4);
    assert_eq!(HIDE, 0xd0);
    assert_eq!(gameover::SLOTS[9].role, gameover::SlotRole::OnActivate);
    assert_eq!(gameover::SLOTS[10].role, gameover::SlotRole::OnDeactivate);
}

#[test]
fn ctor_registers_both_button_keys() {
    let keys: Vec<u32> = gameover::CTOR_REGISTRATIONS.iter().map(|r| r.key).collect();
    assert_eq!(keys, vec![0x4012_0064, 0x4012_0065]);
    let payloads: Vec<u32> = gameover::CTOR_REGISTRATIONS
        .iter()
        .map(|r| r.payload)
        .collect();
    assert_eq!(
        payloads,
        vec![gameover::event::CONTINUE, gameover::event::QUIT]
    );
}

#[test]
fn leave_branch_reaches_score_screen_or_ss_family() {
    let score = gameover::leave_route(gameover::field::EXIT_FLAG_DEFAULT);
    assert!(score.contains(&gameover::ExitStep::SetScreen {
        screen: gameover::SCORE_SCREEN_ENUM
    }));
    let ss = gameover::leave_route(0);
    assert!(ss.contains(&gameover::ExitStep::SsExitFamily {
        no_screen_sentinel: gameover::NO_SCREEN_SENTINEL
    }));
    // 两路共同前缀：类别注销→glue 复位→屏容器显。
    for route in [score, ss] {
        assert_eq!(
            route[0],
            gameover::ExitStep::UnregisterCategory {
                key: gameover::LEAVE_CATEGORY_KEY
            }
        );
        assert_eq!(route[1], gameover::ExitStep::GlueReset { arg: 0 });
        assert_eq!(route[2], gameover::ExitStep::ShowScreenFrame);
    }
}

#[test]
fn e0196_anchor_sites_cross_checked() {
    // 结果码壳的转发源=观察者计数（fdf::slot55 已登记同址）。
    assert_eq!(
        gameover::result_code::SOURCE_VA,
        war3::fdf::slot55::loading_targets::OBSERVER_COUNT
    );
    // GRD 槽55 锚绑定站的父域=gameui 帧建锚域。
    let grd = gameover::ANCHOR_BINDS
        .iter()
        .find(|b| b.body_va == gameover::targets::GRD_SLOT55_VA)
        .expect("缺 GRD 槽55 锚绑定站");
    assert_eq!(grd.anchor_off, gameui::domain::FRAME_ANCHOR);
    // 显示装配站是另一处锚绑定（同原语不同参数）。
    let show = gameover::ANCHOR_BINDS
        .iter()
        .find(|b| b.body_va == gameover::inner::SHOW_ASSEMBLY_VA)
        .expect("缺显示装配锚绑定站");
    assert_eq!(show.anchor_off, gameover::inner::SHOW_ANCHOR_OFF);
    assert_ne!(show.slot, grd.slot);

    // 文案双参站内联于文案变体体（E-0196 事实④），非跨函数参数序。
    assert_eq!(
        gameover::GAMEOVER_TEXT_HOST_VA,
        gameover::targets::VARIANT_BODY_VA
    );
    assert_eq!(
        gameover::GAMEOVER_TEXT_SITES.map(|s| s.key.0),
        ["GAMEOVER_DISCONNECTED", "GAMEOVER_NEUTRAL"]
    );
    // GOM 接收侧消费码全集与三 case 一致。
    assert_eq!(gameover::event::CONSUMED_CODES, [0, 1, 2]);
}

#[test]
fn variant_codes_and_visibility_are_consistent() {
    for code in 0..=3u32 {
        let v = gameover::variant(code).expect("0..=3 应有变体");
        let vis = gameover::variant_visibility(v);
        assert!(vis.quit_button, "Quit 恒显示（code {code}）");
        let expected =
            (u32::from(vis.continue_button) + u32::from(vis.restart_button)) as f32 * 0.4 + 0.112;
        let h = gameover::dialog_height(vis.restart_button, vis.continue_button);
        assert!((h - expected).abs() < 1e-6);
    }
    assert!(gameover::variant(4).is_none());
}
