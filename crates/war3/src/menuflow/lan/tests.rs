//! 局域网四屏单测＋语料门 e2e（2026-12-11 第三轮拆分班自根文件外移；`use super::*` 语义不变）。

use super::*;
use crate::glue::lansession::{
    format_chat_line, format_lan_game_name, game_speed_key, PROVIDER_TCPN,
};
use crate::render::frameui::layout_px_rects_with_widgets;

#[test]
fn lan_join_pref_0x41_and_max_len() {
    let mut prefs = RuntimePreferences::new();
    let mut join = LanJoinState::default();
    assert!(!join.has_player_name());
    for ch in "WarcraftPlayer12345".chars() {
        join.handle_char(ch);
    }
    assert_eq!(join.player_name.text.len(), LAN_PLAYER_NAME_MAX_CHARS);
    assert!(join.save_to_prefs(&mut prefs));

    let mut join2 = LanJoinState::default();
    join2.load_from_prefs(&mut prefs);
    assert_eq!(join2.player_name.text, join.player_name.text);
    assert_eq!(PROVIDER_TCPN.to_be_bytes(), *b"TCPN");
}

#[test]
fn lan_create_speed_and_chatroom_format() {
    // ctor 缺省（E-0315 事实③ value=0.0）→ 键 SLOW；值域取屏 9 语料
    // （`SliderMinValue 0`/`SliderMaxValue 2`/`SliderStepSize 1`；FDF apply 面
    // 的真语料向量见 `menu_lmcreate_widgets_e0325`）。
    let mut extras = LanCreateExtras::default();
    assert_eq!(extras.game_speed, 0);
    assert_eq!(game_speed_key(extras.game_speed), "SLOW");
    extras.speed_slider.min = 0.0;
    extras.speed_slider.max = 2.0;
    extras.speed_slider.set_step_size(1.0);
    assert_eq!(extras.set_speed(0), "SLOW");
    assert_eq!(extras.set_speed(1), "NORMAL");
    assert_eq!(extras.set_speed(2), "FAST");
    assert_eq!(game_speed_key(9), "UNKNOWN");

    assert_eq!(
        format_chat_line("Thrall", "gl hf"),
        "|CFFFED312Thrall:|R gl hf"
    );
    assert_eq!(format_lan_game_name("%s's Game", "Thrall"), "Thrall's Game");

    let mut chat = LanChatroomState::default();
    chat.open_hosted("%s's Game", "Thrall", None, None, 0x648, 2, 8);
    assert_eq!(chat.game_name, "Thrall's Game");
    for ch in "hello".chars() {
        assert!(chat.handle_char(ch));
    }
    assert_eq!(chat.handle_edit_key(0x201), ChatKeyOutcome::Submitted);
    // 历史＝单一缓存串（E-0325 增补三契约 C5）；行解析需断行度量源——此处按 `\n` 硬换行拆行。
    assert_eq!(
        chat.chat_area.cache_text(),
        Some("|CFFFED312Thrall:|R hello")
    );
    assert!(chat.chat_area.pending_parse());
    chat.chat_area
        .parse_lines(Some([0.0, 0.0, 0.461_875, 0.094_375]), &mut |s, _| {
            s.split('\n')
                .map(|l| crate::glue::textarea::RowSegment {
                    bytes: l.to_owned(),
                    lead: None,
                })
                .collect()
        });
    assert_eq!(
        chat.chat_lines_in_order(),
        vec!["|CFFFED312Thrall:|R hello"]
    );
    assert_eq!(chat.chat_area.cache_text(), None);
    assert!(chat.chat_input.text.is_empty());
    assert_eq!(chat.consume_return_screen(), 8);
    assert_eq!(chat.return_screen, 0x11);
}

const TEST_CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

pub(super) fn test_corpus_ready() -> bool {
    std::path::Path::new(TEST_CORPUS).join("War3.mpq").is_file()
}

pub(super) fn assemble_lan_test_menu() -> crate::menuflow::runtime::MenuRuntime {
    let cfg = crate::menuflow::MenuConfig {
        datadir: Some(TEST_CORPUS.to_string()),
        prefs_store: crate::menuflow::PrefsStoreKind::Memory,
        boot_screen: Some(2),
        ..Default::default()
    };
    crate::menuflow::assemble::assemble(&cfg).expect("assemble LAN test menu")
}

pub(super) fn click_test_control(
    m: &mut crate::menuflow::runtime::MenuRuntime,
    screen: u8,
    name: &str,
) {
    let slot = m.slots[screen as usize]
        .as_ref()
        .unwrap_or_else(|| panic!("screen {screen} slot missing"));
    let rects = crate::render::frameui::layout_px_rects(
        &m.rt.mgr.arena,
        &slot.tree,
        slot.root,
        m.host,
        1000.0,
    );
    let (_, [x0, y0, x1, y1]) = rects
        .iter()
        .rev()
        .find(|(fid, _)| m.rt.mgr.arena.body(*fid).fdf_name.as_deref() == Some(name))
        .unwrap_or_else(|| panic!("control {name} not visible on screen {screen}"));
    let cx = ((x0 + x1) * 0.5) as i32;
    let cy = ((y0 + y1) * 0.5) as i32;
    crate::menuflow::mouse::feed_button(
        m,
        crate::game_input::source::InputOrigin::Host,
        1,
        true,
        cx,
        cy,
    );
    crate::menuflow::mouse::feed_button(
        m,
        crate::game_input::source::InputOrigin::Host,
        1,
        false,
        cx,
        cy,
    );
}

/// 倒计时链驱动（COUNTDOWN-W R205，E-0341 事实③）：StartGame 武装后按 0.5s
/// 步进泵 `(11, tag=2)` 墙钟定时器直至完成支切屏（装载屏在案）。返回泵出步数
/// （0.5s×12 步＝6s 全链；上限 24 步防死环）。
pub(super) fn drive_countdown_to_loading(m: &mut crate::menuflow::runtime::MenuRuntime) -> usize {
    let mut t = m.rt.timer_clock_secs;
    for steps in 1..=24 {
        t += 0.5;
        m.pump_case_timers(t);
        if m.rt.mgr.current == Some(1) {
            return steps;
        }
    }
    panic!("倒计时链 24 步内未达完成支切屏（tag2 链断裂？）");
}

#[test]
fn e2e_t1_main_menu_lan_entry_reaches_lmjoin_screen8() {
    if !test_corpus_ready() {
        return;
    }
    let mut m = assemble_lan_test_menu();
    assert_eq!(m.rt.mgr.current, Some(2));
    assert_eq!(m.rt.lan_gate, crate::glue::lansession::LanGate::Attached);
    click_test_control(&mut m, 2, "LocalAreaNetworkButton");
    assert_eq!(
        m.rt.mgr.current,
        Some(8),
        "点主菜单局域网按钮应经 TCPN 挂接＋case 0x1c(kind=1) 切入屏 8 LocalMultiplayerJoin"
    );
}

#[test]
fn e2e_t2_lmjoin_player_name_gate_pref_0x41_and_routes() {
    if !test_corpus_ready() {
        return;
    }
    use crate::glue::evtrt::KeyFace;
    use crate::menuflow::runtime::InputReadings;

    let mut m = assemble_lan_test_menu();
    click_test_control(&mut m, 2, "LocalAreaNetworkButton");
    assert_eq!(m.rt.mgr.current, Some(8));

    // 1. 空玩家名点 CreateButton → 停屏 8、弹 DialogWar3 (NETERROR_NOPLAYERNAMESPECIFIED)。
    click_test_control(&mut m, 8, "CreateButton");
    assert_eq!(m.rt.mgr.current, Some(8), "空玩家名不得切屏");
    assert!(m.dialog_visible(), "空玩家名应弹 DialogWar3 报错");
    assert_eq!(
        m.lan_join.as_ref().and_then(|lj| lj.last_error_key),
        Some("NETERROR_NOPLAYERNAMESPECIFIED")
    );
    m.feed_face(KeyFace::Return, &InputReadings::default());
    assert!(!m.dialog_visible(), "回车应关闭弹窗");

    // 2. 键入玩家名 "Thrall" → Cancel 返回主菜单，验证偏好 0x41 持久化并重进自动读回。
    for ch in "Thrall".chars() {
        assert!(m.feed_lan_char(ch), "屏 8 应消费玩家名输入 '{ch}'");
    }
    assert_eq!(
        m.lan_join.as_ref().map(|lj| lj.player_name.text.as_str()),
        Some("Thrall")
    );
    click_test_control(&mut m, 8, "CancelButton");
    assert_eq!(m.rt.mgr.current, Some(2), "LMJoin Cancel 应返回主菜单");
    assert_eq!(
        m.rt.prefs.read_text(LAN_PLAYER_NAME_PREF_ID).as_deref(),
        Some("Thrall"),
        "离开屏 8 应保存非空玩家名到偏好 0x41"
    );

    click_test_control(&mut m, 2, "LocalAreaNetworkButton");
    assert_eq!(m.rt.mgr.current, Some(8));
    assert_eq!(
        m.lan_join.as_ref().map(|lj| lj.player_name.text.as_str()),
        Some("Thrall")
    );

    // 3. 无选中局点 JoinButton → 弹 NETERROR_NOGAMESPECIFIED 停屏 8。
    click_test_control(&mut m, 8, "JoinButton");
    assert_eq!(m.rt.mgr.current, Some(8));
    assert!(m.dialog_visible());
    assert_eq!(
        m.lan_join.as_ref().and_then(|lj| lj.last_error_key),
        Some("NETERROR_NOGAMESPECIFIED")
    );
    m.feed_face(KeyFace::Return, &InputReadings::default());
    assert!(!m.dialog_visible());

    // 4. CreateButton → 屏 9 → CancelButton → 回屏 8。
    click_test_control(&mut m, 8, "CreateButton");
    assert_eq!(m.rt.mgr.current, Some(9));
    click_test_control(&mut m, 9, "CancelButton");
    assert_eq!(m.rt.mgr.current, Some(8));

    // 5. LoadButton → 屏 10 → CancelButton → 回屏 8 → ESC 回屏 2。
    click_test_control(&mut m, 8, "LoadButton");
    assert_eq!(m.rt.mgr.current, Some(10));
    click_test_control(&mut m, 10, "CancelButton");
    assert_eq!(m.rt.mgr.current, Some(8));
    m.feed_face(KeyFace::Escape, &InputReadings::default());
    assert_eq!(m.rt.mgr.current, Some(2));
}

#[test]
fn e2e_t3_lmcreate_maplist_speed_panels_and_host_to_chatroom() {
    if !test_corpus_ready() {
        return;
    }
    use crate::glue::maplist::PREF_ID_BASE_LMCREATE;
    use crate::glue::teamsetup::{SkirmishPanelMode, ADV_OPT_DEFAULT_FLAGS};
    use crate::menuflow::maplist::SkirmishMapListState;
    use crate::render::frameui::SLOT9_GUARD_VISIBLE_MASK;

    let mut m = assemble_lan_test_menu();
    click_test_control(&mut m, 2, "LocalAreaNetworkButton");
    for ch in "Thrall".chars() {
        assert!(m.feed_lan_char(ch));
    }
    click_test_control(&mut m, 8, "CreateButton");
    assert_eq!(m.rt.mgr.current, Some(9));

    let lmc = m.lm_create_list.as_ref().expect("lm_create_list");
    assert_eq!(lmc.browser.pref_id, PREF_ID_BASE_LMCREATE + 1);
    assert_eq!(lmc.adv_options.pair_enabled, [true; 7]);
    assert_eq!(lmc.adv_options.pack_flags(), ADV_OPT_DEFAULT_FLAGS | 0x30);
    assert_eq!(lmc.panel_mode, SkirmishPanelMode::MapInfo);

    let root9 = m.slots[9].as_ref().unwrap().root;
    let adv_fid = SkirmishMapListState::find_descendant_by_name(
        &m.rt.mgr.arena,
        root9,
        "AdvancedOptionsPanel",
    )
    .expect("屏 9 AdvancedOptionsPanel");
    let info_fid =
        SkirmishMapListState::find_descendant_by_name(&m.rt.mgr.arena, root9, "MapInfoPanel")
            .expect("屏 9 MapInfoPanel");
    assert_eq!(
        m.rt.mgr.arena.body(info_fid).flags_c & SLOT9_GUARD_VISIBLE_MASK,
        0
    );
    assert_ne!(
        m.rt.mgr.arena.body(adv_fid).flags_c & SLOT9_GUARD_VISIBLE_MASK,
        0
    );

    // 点击切换面板。
    click_test_control(&mut m, 9, "MapInfoButton");
    assert_eq!(
        m.lm_create_list.as_ref().unwrap().panel_mode,
        SkirmishPanelMode::AdvancedOptions
    );
    assert_eq!(
        m.rt.mgr.arena.body(adv_fid).flags_c & SLOT9_GUARD_VISIBLE_MASK,
        0
    );
    click_test_control(&mut m, 9, "AdvancedOptionsButton");
    assert_eq!(
        m.lm_create_list.as_ref().unwrap().panel_mode,
        SkirmishPanelMode::MapInfo
    );

    // 入屏态＝FDF `SliderInitialValue 2` → 槽 55 序内 `FUN_6f2e6440` → `FAST`
    // （E-0315 C3／E-0331 事实①／E-0325 ③）。
    let ex = m.lan_create_extras.as_ref().expect("lan_create_extras");
    assert_eq!(game_speed_key(ex.game_speed), "FAST");
    assert_eq!(ex.speed_slider.value, 2.0);

    {
        let lmc = m.lm_create_list.as_mut().unwrap();
        lmc.set_scan(Box::new(|_| Ok(vec![("BootyBay.w3x".to_string(), false)])));
        lmc.loaded = false;
    }
    m.refresh();
    click_test_control(&mut m, 9, "PlayButton");
    assert_eq!(m.rt.mgr.current, Some(11));
    let chat = m.lan_chatroom.as_ref().expect("lan_chatroom");
    assert_eq!(
        chat.game_name,
        format_lan_game_name(&m.lan_gamename_template, "Thrall")
    );
    assert!(chat.game_name.len() <= 31 && !chat.game_name.is_empty());
    assert_eq!(chat.return_screen, 8);
    assert_eq!(chat.game_speed, 2);
    assert!(!chat.slots.is_empty());
    assert_eq!(chat.slots[0].slot_status, 2);
}

#[test]
fn e2e_t4_lmload_empty_gate_ok_to_chatroom_and_return_to_10() {
    if !test_corpus_ready() {
        return;
    }
    use crate::glue::evtrt::KeyFace;
    use crate::menuflow::runtime::InputReadings;

    let mut m = assemble_lan_test_menu();
    click_test_control(&mut m, 2, "LocalAreaNetworkButton");
    for ch in "Jaina".chars() {
        assert!(m.feed_lan_char(ch));
    }
    click_test_control(&mut m, 8, "LoadButton");
    assert_eq!(m.rt.mgr.current, Some(10));

    {
        let lml = m.lm_load_list.as_mut().unwrap();
        lml.set_scan(Box::new(|_| Ok(Vec::new())));
        lml.loaded = false;
    }
    m.refresh();
    click_test_control(&mut m, 10, "OKButton");
    assert_eq!(m.rt.mgr.current, Some(10));
    assert!(m.dialog_visible());
    assert_eq!(
        m.lan_join.as_ref().and_then(|lj| lj.last_error_key),
        Some("NETERROR_NOSAVEDGAMESELECTED")
    );
    m.feed_face(KeyFace::Return, &InputReadings::default());

    {
        let lml = m.lm_load_list.as_mut().unwrap();
        lml.set_scan(Box::new(|_| {
            Ok(vec![
                ("lan_save_a.w3z".to_string(), false),
                ("lan_save_b.w3z".to_string(), false),
            ])
        }));
        lml.loaded = false;
    }
    m.refresh();
    assert_eq!(
        m.lm_load_list.as_ref().unwrap().browser.selected_row,
        Some(1)
    );
    click_test_control(&mut m, 10, "OKButton");
    assert_eq!(m.rt.mgr.current, Some(11));
    assert_eq!(m.lan_chatroom.as_ref().unwrap().return_screen, 10);

    click_test_control(&mut m, 11, "CancelButton");
    assert_eq!(m.rt.mgr.current, Some(10));
    assert_eq!(m.lan_chatroom.as_ref().unwrap().return_screen, 0x11);
}

#[test]
fn e2e_t8_lmload_source_start_game_hands_off() {
    if !test_corpus_ready() {
        return;
    }
    let mut m = assemble_lan_test_menu();
    click_test_control(&mut m, 2, "LocalAreaNetworkButton");
    for ch in "Jaina".chars() {
        assert!(m.feed_lan_char(ch));
    }
    click_test_control(&mut m, 8, "LoadButton");
    assert_eq!(m.rt.mgr.current, Some(10));
    {
        let lml = m.lm_load_list.as_mut().unwrap();
        lml.set_scan(Box::new(|_| {
            Ok(vec![
                ("lan_save_a.w3z".to_string(), false),
                ("lan_save_b.w3z".to_string(), false),
            ])
        }));
        lml.loaded = false;
    }
    m.refresh();
    // 入场懒装载 `count>1` 自动选下标 1（`load_mode_root(…, true)`；E-0320 C2 同 e2e_t4）。
    assert_eq!(
        m.lm_load_list.as_ref().unwrap().browser.selected_row,
        Some(1)
    );
    click_test_control(&mut m, 10, "OKButton");
    assert_eq!(m.rt.mgr.current, Some(11));
    assert_eq!(m.lan_chatroom.as_ref().unwrap().return_screen, 10);
    // 交接只在 StartGame 臂登记（屏 10 OK 只创房进大厅）。
    assert!(m.play_handoff.is_none());

    // E-0338 S6 非法阵容门前置：solo 开局＝单占用支被拦（NEED_MORE_THAN_ONE 弹窗），
    // 测试链先补一名占用玩家（槽 1 置电脑）再点开始。
    admit_second_occupied(&mut m);
    click_test_control(&mut m, 11, "StartGameButton");
    // 倒计时武装后不再同批切屏（E-0341 事实④，COUNTDOWN-W R205）：屏 11 保持
    // 在场至 tick 链走完（5..1 逐秒追加 ChatTextArea＋播音），完成支切屏 1。
    assert_eq!(
        m.rt.mgr.current,
        Some(11),
        "StartGame 武装＝屏 11 保持（倒计时面在场）"
    );
    assert!(
        m.play_handoff.is_none(),
        "交接挂倒计时完成支（武装时零交接）"
    );
    drive_countdown_to_loading(&mut m);
    assert_eq!(m.rt.mgr.current, Some(1));
    // 读档源世界交接（E-0338 增补 LMLOAD-EV S6 定谳：原版 `FUN_6f2dc570`
    // create/load **不分叉**，零装载请求填充／零会话生成／零通知——装载链经
    // 会话通道后继；LMLOAD-W R190 据此放宽 R185 的产品门 `return_screen != 10`）。
    // 读档局装载全链产品承载＝LMLOAD-SAVEDGAME-W（R191）：交接载荷携
    // `game_type_flags`（+0xa0 域）＝S3 读档源 `0x200` 字面，世界相位
    // `LoadSession` 按装载执行体存档局支路由；带门 bit9 命中不建玩家带
    // （EV2 事实⑫）。
    let handoff = m
        .play_handoff
        .as_ref()
        .expect("读档源 StartGame 应登记世界交接");
    assert!(
        handoff.request.gate_bit(),
        "请求 +0xc 门位（0x200 字面同值异域）"
    );
    assert_eq!(
        handoff.request.game_type_flags,
        crate::game_session::savedgame::SAVED_GAME_GATE_BIT,
        "读档源交接 game_type_flags=S3 0x200 字面（存档局路由触发位）"
    );
    let path = handoff.request.map_path.to_string_lossy().to_string();
    assert!(path.ends_with(".w3z"), "交接路径＝屏 10 选中存档：{path}");
    // 带门：读档源进入装载屏时 `enter_loading_screen(0x200)` 带门拒建玩家带
    // 且不注册就绪观察者（E-0287 EV2 事实⑫）；pending 已被屏 1 切入钩消费。
    let loading = m.loading.as_ref().expect("读档源装载屏运行态应在位");
    assert!(
        loading.band.is_none(),
        "读档源带门拒建玩家带（bit9 存档局位）"
    );
    assert!(
        !loading.ready_observer_armed,
        "读档源不注册就绪观察者（同门）"
    );
    assert!(
        loading.log.iter().any(|e| matches!(
            e,
            crate::glue::loadingpump::LoadingEvent::BandGateSavedGameSkipped {
                game_type_flags: 0x200
            }
        )),
        "带门结构化拒绝事件在案（0x200）"
    );
    assert_eq!(m.loading_gate_pending, 0, "pending 已被屏 1 切入钩消费");
}

/// E-0338 存档读取交接验收（验收窗 2026-12-11）：屏 10 LMLoad case0→屏 11
/// StartGame(k=0) 交接→组合根路径解析→`LoadSession` 存档局路由→WaitWorld→
/// `WorldEntryChain::begin_world`=WorldInitialized。全程真实输入链（点击→
/// 槽3 case→臂），不直调 helper 绕入口；组合根解析＝game_client main.rs
/// `root.join(request.map_path)` 同序（安装根解析域文档化承载）。
#[test]
fn e2e_t9_lmload_savedgame_formal_entry_reaches_world_initialized() {
    if !test_corpus_ready() {
        return;
    }
    use std::num::NonZeroUsize;
    use std::path::Path;
    use std::sync::atomic::{AtomicU32, Ordering};

    static SEQ: AtomicU32 = AtomicU32::new(0);
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    // 合成台（TEMP 子目录落盘——rust 进程写 TEMP 根 code 5 机器级护栏）：
    // 嵌入地图=真语料 BootyBay 提取；自产 .w3z 的 map_name=嵌入地图绝对路径
    // （读面单源 `savedgame::embedded_map_path` 域，链输入按存在门消费）。
    let corpus = Path::new(TEST_CORPUS);
    let mut archive = crate::mpq::Archive::open(&corpus.join("war3.mpq")).expect("war3.mpq 打开");
    let crypt = crate::mpq::CryptTable::new();
    let blob = archive
        .read_file(&crypt, b"(2)BootyBay.w3m")
        .expect("BootyBay 提取");
    let root = std::env::temp_dir().join(format!("lmload_savedgame_formal_{seq}"));
    let maps_dir = root.join("Maps");
    let save_dir = root.join("Save").join("Default");
    std::fs::create_dir_all(&maps_dir).expect("临时 Maps 目录建");
    std::fs::create_dir_all(&save_dir).expect("临时 Save 目录建");
    let map_abs = maps_dir.join("(2)BootyBay.w3m");
    std::fs::write(&map_abs, &blob).expect("临时容器写盘");
    let content = crate::save::SavegameContent {
        map: crate::save::MapSessionFace {
            map_name: map_abs.display().to_string().into_bytes(),
            w3i_version: 25,
            declared_player_slots: 2,
            session_paused: false,
        },
        slots: vec![Default::default(), Default::default()],
        timers: crate::save::TimerDomainFace {
            families: vec![Default::default(); 4],
            ..Default::default()
        },
        ..Default::default()
    };
    let save_bytes = crate::save::write_savegame(&content)
        .archive_bytes()
        .to_vec();
    let save_abs = save_dir.join("lan_save_b.w3z");
    std::fs::write(&save_abs, &save_bytes).expect("临时存档写盘");
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _cleanup = Cleanup(root.clone());

    // 正式菜单输入链。
    let mut m = assemble_lan_test_menu();
    click_test_control(&mut m, 2, "LocalAreaNetworkButton");
    for ch in "Jaina".chars() {
        assert!(m.feed_lan_char(ch));
    }
    click_test_control(&mut m, 8, "LoadButton");
    assert_eq!(m.rt.mgr.current, Some(10));
    {
        let lml = m.lm_load_list.as_mut().unwrap();
        lml.set_scan(Box::new(|_| {
            Ok(vec![
                ("lan_save_a.w3z".to_string(), false),
                ("lan_save_b.w3z".to_string(), false),
            ])
        }));
        lml.loaded = false;
    }
    m.refresh();
    assert_eq!(
        m.lm_load_list.as_ref().unwrap().browser.selected_row,
        Some(1),
        "入场懒装载 count>1 自动选下标 1（E-0320 C2）"
    );
    click_test_control(&mut m, 10, "OKButton");
    assert_eq!(m.rt.mgr.current, Some(11));
    assert_eq!(m.lan_chatroom.as_ref().unwrap().return_screen, 10);
    assert!(
        m.play_handoff.is_none(),
        "屏 10 OK 只创房进大厅（交接只在 StartGame 臂）"
    );

    // E-0338 S6 非法阵容门前置：solo 开局＝单占用支被拦（NEED_MORE_THAN_ONE 弹窗），
    // 测试链先补一名占用玩家（槽 1 置电脑）再点开始。
    admit_second_occupied(&mut m);
    click_test_control(&mut m, 11, "StartGameButton");
    // 倒计时武装后不再同批切屏（E-0341 事实④，COUNTDOWN-W R205）：屏 11 保持
    // 在场至 tick 链走完（5..1 逐秒追加 ChatTextArea＋播音），完成支切屏 1。
    assert_eq!(
        m.rt.mgr.current,
        Some(11),
        "StartGame 武装＝屏 11 保持（倒计时面在场）"
    );
    assert!(
        m.play_handoff.is_none(),
        "交接挂倒计时完成支（武装时零交接）"
    );
    drive_countdown_to_loading(&mut m);
    assert_eq!(m.rt.mgr.current, Some(1));
    // 交接载荷：game_type_flags=0x200 字面（S3 读档源）＋gate_bit=true（+0xc 域）。
    let mut handoff = m
        .play_handoff
        .take()
        .expect("读档源 StartGame 应登记世界交接");
    assert!(handoff.request.gate_bit());
    assert_eq!(
        handoff.request.game_type_flags,
        crate::game_session::savedgame::SAVED_GAME_GATE_BIT,
        "读档源交接 game_type_flags=0x200 字面"
    );
    assert!(
        handoff.request.map_path.to_string_lossy().ends_with(".w3z"),
        "交接路径=屏 10 选中存档：{}",
        handoff.request.map_path.display()
    );
    // 已证实的会话注册和装载泵：load_request 登记（flags=0x200）＋GameStart
    // 观察者布防＋带门结构化拒绝（EV2 事实⑫）。
    {
        let loading = m.loading.as_ref().expect("读档源装载屏运行态");
        let req = loading.load_request.as_ref().expect("装载请求记录登记");
        assert_eq!(req.flags, crate::game_session::PLAY_REQUEST_GATE_BIT);
        assert!(
            req.map_path.ends_with(".w3z"),
            "泵请求路径=.w3z：{}",
            req.map_path
        );
        assert!(loading.game_start_observer_armed, "GameStart 观察者布防");
        assert!(loading.log.iter().any(|e| matches!(
            e,
            crate::glue::loadingpump::LoadingEvent::LoadRequestRegistered
        )));
        assert!(loading.log.iter().any(|e| matches!(
            e,
            crate::glue::loadingpump::LoadingEvent::GameStartObserverArmed
        )));
        assert!(
            loading.log.iter().any(|e| matches!(
                e,
                crate::glue::loadingpump::LoadingEvent::BandGateSavedGameSkipped {
                    game_type_flags: 0x200
                }
            )),
            "带门 bit9 存档局位拒绝事件（EV2 事实⑫）"
        );
    }
    // 组合根路径解析（game_client main.rs 同序：相对路径按安装根接绝对）。
    handoff.request.map_path = root.join(&handoff.request.map_path);
    assert_eq!(
        handoff.request.map_path, save_abs,
        "组合根解析后=临时档真身"
    );
    // 会话装载入口：存档局路由（bit9 门→CSaveGame 读面→S5 安装记录→
    // 嵌入地图链）→ WaitWorld。
    let session = match crate::game_session::LoadSession::from_play_request(
        handoff.request,
        crate::game_session::LoadPolicy {
            base_files: &["war3map.w3i"],
        },
    )
    .run()
    {
        crate::game_session::StartOutcome::Started(s) => s,
        other => panic!("读档源请求应入会话，得 {other:?}"),
    };
    assert_eq!(
        session.origin(),
        crate::game_session::LoadOrigin::MenuPlay { gate_bit: true }
    );
    let face = session.saved_game().expect("存档局路由应落读档局会话面");
    assert_eq!(
        face.install.save_name_installed,
        save_abs.display().to_string(),
        "FUN_6f1bfba0 在场支安装值=交接存档路径"
    );
    assert_eq!(
        face.install.map_path_installed,
        map_abs.display().to_string(),
        "FUN_6f051310(FUN_6f1c62b0()) getter 二次安装域"
    );
    assert_eq!(face.content.slots.len(), 2, "存档内容 wire 面随行");
    assert!(session.transitions().iter().any(|t| matches!(
        t,
        crate::game_session::Transition::SaveRead { slots: 2, .. }
    )));
    assert!(session.transitions().iter().any(|t| matches!(
        t,
        crate::game_session::Transition::SavedGameInstall {
            save_name_present: true
        }
    )));
    assert_eq!(session.phase(), crate::glue::ingame::Phase::WaitWorld);
    assert_eq!(
        session.hud_snapshot().map_name,
        "Booty Bay",
        "嵌入地图链产物"
    );

    // 世界相位终门（E-0231 事实B 接缝；integration t3 同法）。
    struct GateOpenHost;
    impl crate::worldstart::WorldStartHost for GateOpenHost {
        fn world_init(&mut self) -> bool {
            true
        }
        fn gate_flag(&mut self) -> bool {
            true
        }
        fn session_switch_reset(&mut self) -> bool {
            true
        }
        fn gate_0x104(&mut self) -> bool {
            true
        }
        fn mapset_ready(&mut self) -> bool {
            true
        }
        fn jass_session(&mut self, _arg: u32, _extras_ok: bool) -> bool {
            true
        }
        fn rate_idx_param(&mut self) -> u32 {
            0
        }
        fn probe_0210a0(&mut self) -> bool {
            true
        }
        fn cgameui_present(&mut self) -> bool {
            true
        }
        fn in_game_mode(&mut self) -> bool {
            true
        }
        fn has_pending_result(&mut self) -> bool {
            false
        }
    }
    let mut chain =
        crate::world_entry::WorldEntryChain::new(session, NonZeroUsize::new(2).unwrap(), 1);
    let mut host = GateOpenHost;
    chain
        .begin_world(&mut host, true, 0, 0)
        .expect("读档局会话世界启动编排过终门");
    assert_eq!(
        chain.chain_phase(),
        crate::world_entry::ChainPhase::WorldInitialized,
        "世界相位终门已过（.w3z 交接推进到世界相位）"
    );
}

/// E-0338 存档读取交接验收（验收窗 2026-12-11）：`(return_screen=10)` 下
/// kind=1（Cancel 臂）与 kind=0（StartGame 臂）路径不混淆——Cancel 回屏 10
/// 零交接零 pending 零装载屏（哨兵 0x11，E-0325 C5）；同态重入后 StartGame
/// 照常交接 0x200（S3 读档源字面）。
#[test]
fn e2e_t10_lmload_kind0_start_and_kind1_cancel_do_not_cross() {
    if !test_corpus_ready() {
        return;
    }
    let mut m = assemble_lan_test_menu();
    click_test_control(&mut m, 2, "LocalAreaNetworkButton");
    for ch in "Jaina".chars() {
        assert!(m.feed_lan_char(ch));
    }
    click_test_control(&mut m, 8, "LoadButton");
    assert_eq!(m.rt.mgr.current, Some(10));
    {
        let lml = m.lm_load_list.as_mut().unwrap();
        lml.set_scan(Box::new(|_| {
            Ok(vec![
                ("lan_save_a.w3z".to_string(), false),
                ("lan_save_b.w3z".to_string(), false),
            ])
        }));
        lml.loaded = false;
    }
    m.refresh();
    // kind=1：Cancel 臂回屏 10，零交接零 pending 零装载屏。
    click_test_control(&mut m, 10, "OKButton");
    assert_eq!(m.rt.mgr.current, Some(11));
    click_test_control(&mut m, 11, "CancelButton");
    assert_eq!(m.rt.mgr.current, Some(10));
    assert!(m.play_handoff.is_none(), "kind=1 退房零交接");
    assert_eq!(m.loading_gate_pending, 0, "kind=1 退房零带门 pending");
    assert!(m.loading.is_none(), "kind=1 退房未进装载屏");
    assert_eq!(
        m.lan_chatroom.as_ref().unwrap().return_screen,
        0x11,
        "退房消费后哨兵（E-0325 C5）"
    );
    // 同态重入：OK→11（ret=10）→StartGame（kind=0）→交接 0x200（不混淆）。
    click_test_control(&mut m, 10, "OKButton");
    assert_eq!(m.rt.mgr.current, Some(11));
    assert_eq!(m.lan_chatroom.as_ref().unwrap().return_screen, 10);
    // E-0338 S6 非法阵容门前置：solo 开局＝单占用支被拦（NEED_MORE_THAN_ONE 弹窗），
    // 测试链先补一名占用玩家（槽 1 置电脑）再点开始。
    admit_second_occupied(&mut m);
    click_test_control(&mut m, 11, "StartGameButton");
    // 倒计时武装后不再同批切屏（E-0341 事实④，COUNTDOWN-W R205）：屏 11 保持
    // 在场至 tick 链走完（5..1 逐秒追加 ChatTextArea＋播音），完成支切屏 1。
    assert_eq!(
        m.rt.mgr.current,
        Some(11),
        "StartGame 武装＝屏 11 保持（倒计时面在场）"
    );
    assert!(
        m.play_handoff.is_none(),
        "交接挂倒计时完成支（武装时零交接）"
    );
    drive_countdown_to_loading(&mut m);
    assert_eq!(m.rt.mgr.current, Some(1));
    let handoff = m.play_handoff.take().expect("重入后 StartGame 应交接");
    assert_eq!(
        handoff.request.game_type_flags,
        crate::game_session::savedgame::SAVED_GAME_GATE_BIT,
        "kind=0 交接=存档局位（与 kind=1 退房路径分立）"
    );
    assert!(
        handoff.request.map_path.to_string_lossy().ends_with(".w3z"),
        "kind=0 交接路径仍=.w3z 选中存档"
    );
}

/// E-0338 S6 非法阵容门测试前置：槽 1 置电脑占用并强制异队（≥2 非观战占用玩家且跨队混杂
/// ＝合法支；带 meta 槽带可能全同队，须显式岔开）。
fn admit_second_occupied(m: &mut crate::menuflow::runtime::MenuRuntime) {
    let chat = m.lan_chatroom.as_mut().unwrap();
    let host_team = chat.slots.first().map(|s| s.team).unwrap_or(0);
    let other_team = if host_team == 0 { 1u8 } else { 0 };
    if let Some(s) = chat.slots.get_mut(1) {
        s.slot_status = 2;
        s.is_computer = 1;
        s.team = other_team;
    }
}

/// COUNTDOWN-W R205（E-0341 事实③④ 消费）：StartGame 武装→屏 11 保持→tick 链
/// 5..1 逐秒追加 `ChatTextArea`（TIMER_COUNTDOWN 语料形）＋tag2 到期事件带→
/// 完成支切屏 1＋交接在案；武装中退房＝清防面（零交接零 pending＋tag2 拆防＋
/// 承载态回 ctor 形）。
#[test]
fn e2e_t11_chatroom_countdown_arm_tick_complete_and_cancel_disarm() {
    if !test_corpus_ready() {
        return;
    }
    // ── 甲段：完成支全链 ──
    let mut m = assemble_lan_test_menu();
    click_test_control(&mut m, 2, "LocalAreaNetworkButton");
    for ch in "Jaina".chars() {
        assert!(m.feed_lan_char(ch));
    }
    click_test_control(&mut m, 8, "CreateButton");
    assert_eq!(m.rt.mgr.current, Some(9));
    click_test_control(&mut m, 9, "PlayButton");
    assert_eq!(m.rt.mgr.current, Some(11));
    // E-0338 S6：只占用房主槽时展示错误框，留在大厅且不启动倒计时。
    click_test_control(&mut m, 11, "StartGameButton");
    let dialog = m.rt.mgr.war3_dialog.as_ref().unwrap();
    assert_eq!(dialog.mode(), Some(1));
    assert_eq!(dialog.text(), "为了开始游戏，你必须有一个对手。");
    assert_eq!(m.rt.mgr.current, Some(11));
    assert!(!m.lan_chatroom.as_ref().unwrap().countdown.armed);
    assert!(m.play_handoff.is_none());
    let shown = m.frame.as_ref().unwrap();
    let icon = shown
        .list
        .textures
        .iter()
        .position(|path| path == "ui\\widgets\\glues\\dialogbox-error.blp")
        .expect("错误图标采用模式 1 纹理");
    assert!(shown.payloads[icon].0 > 1, "原版图标载荷已解码");
    assert!(shown.list.quads.iter().any(|q| q.texture as usize == icon));
    let root = dialog_test_rect(&m, "DialogWar3");
    let ui_scale = m.ui_scale_xy();
    assert!((root[2] - root[0] - 0.35 * ui_scale.x).abs() < 0.01);
    assert!((root[0] + root[2] - (m.host.c[3] - m.host.c[1])).abs() < 0.01);
    assert!((root[1] + root[3] - (m.host.c[2] - m.host.c[0])).abs() < 0.01);
    let text = dialog_test_rect(&m, "DialogText");
    let expected_height = (0.133375 * ui_scale.y + text[3] - text[1]).max(0.1613 * ui_scale.y);
    assert!((root[3] - root[1] - expected_height).abs() < 0.01);
    assert_eq!(dialog_test_rect(&m, "DialogBackdrop"), root);
    click_dialog_ok(&mut m);
    assert!(!m.dialog_visible());
    assert_eq!(m.rt.mgr.current, Some(11));

    // 确认关闭后补异队电脑，原开始按钮仍能武装倒计时。
    admit_second_occupied(&mut m);
    click_test_control(&mut m, 11, "StartGameButton");
    assert_eq!(
        m.rt.mgr.current,
        Some(11),
        "武装＝屏 11 保持（E-0341 事实④ case6 到达面）"
    );
    assert!(m.play_handoff.is_none(), "交接挂完成支（武装时零交接）");
    assert!(
        m.rt.case_timers
            .iter()
            .any(|t| t.screen == 11 && t.tag == 2),
        "tag2 1.0f 布防在案（FUN_6f7c0480(1.0f,2,this,0) 形）"
    );
    assert!(
        m.lan_chatroom.as_ref().unwrap().countdown.armed,
        "承载态武装位在案"
    );
    let steps = drive_countdown_to_loading(&mut m);
    assert_eq!(steps, 12, "0.5s 步进×12＝6.0f 全链（6 个 tag2 到期）");
    assert_eq!(m.rt.mgr.current, Some(1), "完成支（remaining≤0）切屏 1");
    let handoff = m.play_handoff.as_ref().expect("完成支交接在案");
    assert!(
        handoff.request.gate_bit(),
        "请求 +0xc 门位随行（E-0229 面2⑤）"
    );
    assert!(
        m.pending_chatroom_start.is_none(),
        "完成支消费 pending（一次性）"
    );
    let chat = m.lan_chatroom.as_ref().unwrap();
    assert!(
        !chat.countdown.armed && chat.countdown.counter == 6.0,
        "完成支：armed 置否＋计数域=6.0（FUN_6f7c0420 持有释放面）"
    );
    // tick 链显示面：末 5 行＝TIMER_COUNTDOWN 语料形（|R%d|C 五舍四三二一序）。
    let history: Vec<String> = match chat.chat_area.cache_text() {
        Some(cache) => cache.split('\n').map(str::to_string).collect(),
        None => chat
            .chat_lines_in_order()
            .iter()
            .map(|s| s.to_string())
            .collect(),
    };
    assert!(history.len() >= 5, "至少 5 条倒计时行：{history:?}");
    let tail = &history[history.len() - 5..];
    for (i, expected) in [5, 4, 3, 2, 1].iter().enumerate() {
        let needle = format!("|R{expected}|C");
        assert!(
            tail[i].contains(&needle),
            "tick {i} 行应含 {needle}（语料形 |Cffff0000游戏将在|R%d|C…）：{:?}",
            tail[i]
        );
    }
    // tag2 事件带：TimerExpired(11,2) 恰 6 次＝5 显示 tick＋1 完成支 tick。
    let expired =
        m.rt.log
            .iter()
            .filter(|e| {
                matches!(
                    e,
                    crate::glue::evtrt::ActionEvent::TimerExpired { screen: 11, tag: 2 }
                )
            })
            .count();
    assert_eq!(expired, 6, "tag2 到期恰 6 次（E-0341 事实③ 链长）");

    // ── 乙段：武装中退房＝清防面（原版拆除站＝退房 FUN_6f2e4220 双拆 [+0x1c0]/[+0x1dc]〔EV2 事实⑨〕——产品单布防 tag2 故工程清防只拆 tag2）──
    let mut m2 = assemble_lan_test_menu();
    click_test_control(&mut m2, 2, "LocalAreaNetworkButton");
    for ch in "Jaina".chars() {
        assert!(m2.feed_lan_char(ch));
    }
    click_test_control(&mut m2, 8, "CreateButton");
    click_test_control(&mut m2, 9, "PlayButton");
    // E-0338 S6 非法阵容门前置：solo 开局＝单占用支被拦，先补一名占用玩家。
    admit_second_occupied(&mut m2);
    click_test_control(&mut m2, 11, "StartGameButton");
    assert!(
        m2.lan_chatroom.as_ref().unwrap().countdown.armed,
        "乙段前置＝武装在案"
    );
    click_test_control(&mut m2, 11, "CancelButton");
    assert_eq!(m2.rt.mgr.current, Some(8), "退房族回屏 8（E-0325 C5）");
    assert!(m2.play_handoff.is_none(), "退房零交接");
    assert!(
        m2.pending_chatroom_start.is_none(),
        "退房撤销完成支 pending"
    );
    assert!(
        !m2.rt
            .case_timers
            .iter()
            .any(|t| t.screen == 11 && t.tag == 2),
        "tag2 拆防（FUN_6f7c0420 拆柄形＝arm_case_timer delay≤0 支）"
    );
    assert_eq!(
        m2.lan_chatroom.as_ref().unwrap().countdown,
        crate::menuflow::lan::countdown::ChatroomCountdownState::default(),
        "承载态回 ctor 形"
    );
}

#[test]
fn e2e_t5_chatroom_chat_echo_start_and_escape() {
    if !test_corpus_ready() {
        return;
    }
    use crate::game_input::source::InputOrigin;
    use crate::glue::evtrt::KeyFace;
    use crate::menuflow::runtime::InputReadings;
    use crate::menuflow::{mouse, window::route_editbox_press};
    use winit::keyboard::KeyCode;

    let mut m = assemble_lan_test_menu();
    click_test_control(&mut m, 2, "LocalAreaNetworkButton");
    for ch in "Arthas".chars() {
        assert!(m.feed_lan_char(ch));
    }
    click_test_control(&mut m, 8, "CreateButton");
    {
        let lmc = m.lm_create_list.as_mut().unwrap();
        lmc.set_scan(Box::new(|_| {
            Ok(vec![("TurtleRock.w3x".to_string(), false)])
        }));
        lmc.loaded = false;
    }
    m.refresh();
    click_test_control(&mut m, 9, "PlayButton");
    assert_eq!(m.rt.mgr.current, Some(11));

    let click = |m: &mut crate::menuflow::runtime::MenuRuntime, x, y| {
        mouse::feed_move(m, true, x, y, true);
        let (x, y) = m.cursor.unwrap();
        for pressed in [true, false] {
            mouse::feed_button(m, InputOrigin::Host, 1, pressed, x as i32, y as i32);
        }
    };
    let press = |m: &mut crate::menuflow::runtime::MenuRuntime, code, text| {
        route_editbox_press(m, 0.0, &InputReadings::default(), code, text)
    };
    let rejected_before = m.tally.rejected;
    for (w, h) in [(800, 600), (1280, 720)] {
        m.resize_host(w, h);
        let slot = m.slots[11].as_ref().unwrap();
        let arena = &m.rt.mgr.arena;
        let root_name = arena.body(slot.root).fdf_name.as_deref();
        assert_eq!(root_name, Some("GameChatroom"));
        let ui = m.ui_scale_xy();
        let ov = m
            .lan_chatroom
            .as_ref()
            .unwrap()
            .build_render_overlay_xy(arena, &slot.tree, slot.root, m.host, ui);
        let rects = layout_px_rects_with_widgets_xy(arena, &slot.tree, slot.root, m.host, ui, &ov);
        let edit = find_rect_by_name(arena, &rects, "ChatEditBox").unwrap();
        let list = &m.frame.as_ref().unwrap().list;
        let drawn = list
            .quads
            .iter()
            .filter(|q| {
                list.textures[q.texture as usize]
                    .to_ascii_lowercase()
                    .ends_with("bnet-inputbox-border.blp")
            })
            .map(|q| q.dst)
            .reduce(|a, b| {
                [
                    a[0].min(b[0]),
                    a[1].min(b[1]),
                    a[2].max(b[2]),
                    a[3].max(b[3]),
                ]
            })
            .expect("ChatEditBox inherited backdrop was drawn");
        println!(
            "CHAT-FOCUS-TEST host={w}x{h} scale={ui:?} root={root_name:?} edit={edit:?} drawn={drawn:?}"
        );
        // E-0325 增补三：高与锚来自两框及 StandardEditBoxTemplate 的胜出字段。
        let expected = [
            0.011_25 * ui.x,
            0.546_875 * ui.y,
            0.480_625 * ui.x,
            0.586_875 * ui.y,
        ];
        for (i, expected_edge) in expected.into_iter().enumerate() {
            assert!(
                (edit[i] - expected_edge).abs() < 0.001,
                "hit={edit:?} expected={expected:?}"
            );
            assert!(
                (drawn[i] - expected_edge).abs() < 0.001,
                "drawn={drawn:?} expected={expected:?}"
            );
        }
        // R160 探针点在绘制矩形上方（文本区）：E-0244④＋增补七事实㉓ 舞步＝槽43
        // 试接走改派路自拒（域B bit7，slot55 站 0x6f2bcea5-b0）⇒点击文本区不清焦
        // ＋键入仍入编辑框（CHATFOCUS-W R174 勘正；原断言 focused=false／键入被拒
        // ＝无条件 set_focused(hit) 残留模型）。
        click(&mut m, (191 * w / 800) as i32, (336 * h / 600) as i32);
        assert!(m.lan_chatroom.as_ref().unwrap().chat_input.focused);
        assert!(press(&mut m, KeyCode::KeyX, Some("x")));
        assert_eq!(m.lan_chatroom.as_ref().unwrap().chat_input.text, "x");
        assert!(press(&mut m, KeyCode::Backspace, None));
        assert!(m.lan_chatroom.as_ref().unwrap().chat_input.text.is_empty());
        // 框内点击＝接受支（重申置焦＋光标帧显）。
        click(
            &mut m,
            ((drawn[0] + drawn[2]) * 0.5) as i32,
            ((drawn[1] + drawn[3]) * 0.5) as i32,
        );
        let input = &m.lan_chatroom.as_ref().unwrap().chat_input;
        assert!(input.focused && input.caret_visible);
    }
    assert!(press(&mut m, KeyCode::KeyG, Some("gl hfx")));
    assert_eq!(m.lan_chatroom.as_ref().unwrap().chat_input.text, "gl hfx");
    assert!(press(&mut m, KeyCode::Backspace, None));
    assert_eq!(m.lan_chatroom.as_ref().unwrap().chat_input.text, "gl hf");
    let log_start = m.rt.log.len();
    assert!(press(&mut m, KeyCode::Enter, None));
    assert!(m.rt.log[log_start..].iter().any(|event| matches!(
        event,
        crate::glue::evtrt::ActionEvent::Dispatched {
            screen: 11,
            case: 5,
            ..
        }
    )));
    let chat = m.lan_chatroom.as_ref().unwrap();
    // 历史＝单一缓存串（未解析）或行解析后的 ring（fontraster 档下 refresh 发射站已按
    // `+0x228` 解析并释放缓存）——两表示的色码前缀大小写归一后同值（E-0325 增补三契约 C5）。
    let line = format_chat_line("Arthas", "gl hf").to_ascii_uppercase();
    let history: Vec<String> = match chat.chat_area.cache_text() {
        Some(cache) => cache.split('\n').map(str::to_ascii_uppercase).collect(),
        None => chat
            .chat_lines_in_order()
            .iter()
            .map(|s| s.to_ascii_uppercase())
            .collect(),
    };
    assert_eq!(history, vec![line]);
    assert!(chat.chat_input.text.is_empty());
    assert_eq!(
        m.tally.rejected, rejected_before,
        "chat releases pair with handled presses"
    );

    m.resize_host(800, 600);
    m.feed_face(KeyFace::Escape, &InputReadings::default());
    assert_eq!(m.rt.mgr.current, Some(8));

    click_test_control(&mut m, 8, "CreateButton");
    click_test_control(&mut m, 9, "PlayButton");
    assert_eq!(m.rt.mgr.current, Some(11));
    // E-0338 S6 非法阵容门前置：solo 开局＝单占用支被拦（NEED_MORE_THAN_ONE 弹窗），
    // 测试链先补一名占用玩家（槽 1 置电脑）再点开始。
    admit_second_occupied(&mut m);
    click_test_control(&mut m, 11, "StartGameButton");
    // 倒计时武装后不再同批切屏（E-0341 事实④，COUNTDOWN-W R205）：屏 11 保持
    // 在场至 tick 链走完（5..1 逐秒追加 ChatTextArea＋播音），完成支切屏 1。
    assert_eq!(
        m.rt.mgr.current,
        Some(11),
        "StartGame 武装＝屏 11 保持（倒计时面在场）"
    );
    assert!(
        m.play_handoff.is_none(),
        "交接挂倒计时完成支（武装时零交接）"
    );
    drive_countdown_to_loading(&mut m);
    assert_eq!(m.rt.mgr.current, Some(1));
    // 世界交接（第二生产调用点，2026-12-11 补承）：StartGame 臂同 Skirmish Play
    // 形登记 `play_handoff`（E-0323 C5 世界交接＋E-0229 面2⑧ 启动体尾世界启动面；
    // 载图验收窗沿留「LAN StartGame 臂记录不验收」闭合）——请求=大厅地图＋门位
    // 0x200＋创房高级选项旗标随行；菜单相位终止→组合根 `from_play_request` 进
    // 世界相位（游戏界面）。
    let handoff = m
        .play_handoff
        .as_ref()
        .expect("LAN StartGame 应登记世界交接");
    assert!(
        handoff.request.gate_bit(),
        "请求 +0xc 门位（E-0229 面2⑤ 档内路径探测形）"
    );
    let handoff_map = handoff.request.map_path.to_string_lossy().to_string();
    assert!(
        !handoff_map.is_empty() && (handoff_map.ends_with(".w3m") || handoff_map.ends_with(".w3x")),
        "交接路径=大厅选中地图（新对局域；非存档路径）：{handoff_map}"
    );
}

fn dialog_test_rect(m: &crate::menuflow::runtime::MenuRuntime, name: &str) -> [f32; 4] {
    let (dtree, droot) = (
        m.dialog_tree.as_ref().expect("dialog_tree"),
        m.dialog_root.expect("dialog_root"),
    );
    let scale = m.ui_scale_xy();
    let (rect, [x, y]) = crate::menuflow::runtime::dialog::bounds(dtree, m.host, scale).unwrap();
    let drects = crate::render::frameui::layout_px_rects_with_widgets_xy(
        &m.rt.mgr.arena,
        dtree,
        droot,
        rect,
        scale,
        &WidgetRenderOverlay::adaptive(None),
    );
    let r = find_rect_by_name(&m.rt.mgr.arena, &drects, name)
        .unwrap_or_else(|| panic!("DialogWar3 应解算 {name} 矩形"));
    [r[0] + x, r[1] + y, r[2] + x, r[3] + y]
}

fn click_dialog_ok(m: &mut crate::menuflow::runtime::MenuRuntime) {
    let ok_r = dialog_test_rect(m, "DialogButtonOK");
    assert!(ok_r[2] > ok_r[0] && ok_r[3] > ok_r[1]);
    let cx = ((ok_r[0] + ok_r[2]) * 0.5) as i32;
    let cy = ((ok_r[1] + ok_r[3]) * 0.5) as i32;
    crate::menuflow::mouse::feed_button(
        m,
        crate::game_input::source::InputOrigin::Host,
        1,
        true,
        cx,
        cy,
    );
    crate::menuflow::mouse::feed_button(
        m,
        crate::game_input::source::InputOrigin::Host,
        1,
        false,
        cx,
        cy,
    );
}

#[test]
fn e2e_t6_dialog_ok_click_closes_and_lmcreate_wheel_scrolls() {
    if !test_corpus_ready() {
        return;
    }
    let mut m = assemble_lan_test_menu();
    click_test_control(&mut m, 2, "LocalAreaNetworkButton");
    assert_eq!(m.rt.mgr.current, Some(8));

    click_test_control(&mut m, 8, "CreateButton");
    assert!(m.dialog_visible(), "空玩家名应弹出 DialogWar3");
    let text_r = dialog_test_rect(&m, "DialogText");
    assert!(text_r[2] > text_r[0] && text_r[3] > text_r[1]);
    click_dialog_ok(&mut m);
    assert!(!m.dialog_visible(), "鼠标点击 DialogButtonOK 应关闭弹窗");

    // 2. 输入玩家名并切入屏 9 LMCreate，注入多地图验证滚轮向下滚动（feed_wheel 覆盖屏 9）。
    for ch in "Jaina".chars() {
        assert!(m.feed_lan_char(ch));
    }
    click_test_control(&mut m, 8, "CreateButton");
    assert_eq!(m.rt.mgr.current, Some(9));
    {
        let lmc = m.lm_create_list.as_mut().unwrap();
        lmc.set_scan(Box::new(|_| {
            Ok((0..30).map(|i| (format!("Map{i:02}.w3x"), false)).collect())
        }));
        lmc.loaded = false;
    }
    m.refresh();
    let before = m.lm_create_list.as_ref().unwrap().first_visible;
    crate::menuflow::mouse::feed_wheel(&mut m, 200, -120);
    let after = m.lm_create_list.as_ref().unwrap().first_visible;
    assert!(
        after > before,
        "屏 9 地图列表应响应向下滚轮（before={before}, after={after}）"
    );
}

/// E-0315 C5 光标面（M-CARET-W，2026-12-05）：屏 8 玩家名框入屏即聚焦（`LanJoinState`
/// 缺省＝`FUN_6f0b0260(1)` 终态），`MenuRuntime::pump_case_timers` 每帧推进槽 11
/// `FUN_6f0afbe0`——累加每满 0.5 s 翻转一次光标显隐并重走画面；点编辑框外失焦后不再
/// 推进；点回编辑框光标立显、相位归零。`fontraster` 门内另验画面载体：可见相文本容器内
/// 有且仅有一个窄条字形 quad（`'|'`），隐相/失焦无。
#[test]
fn e2e_t7_lmjoin_caret_blinks_through_case_timer_pump() {
    if !test_corpus_ready() {
        return;
    }
    type Menu = crate::menuflow::runtime::MenuRuntime;
    fn state(m: &Menu) -> (bool, bool, f32) {
        let eb = &m.lan_join.as_ref().expect("lan_join").player_name;
        (eb.focused, eb.caret_visible, eb.blink_acc)
    }
    /// 屏 8 玩家名框像素矩形（自适应文本叠层布局——编辑框矩形须带叠层才可解）。
    fn editbox_rect(m: &Menu) -> [f32; 4] {
        let slot = m.slots[8].as_ref().expect("screen 8 slot");
        let ov = WidgetRenderOverlay::adaptive(None);
        let rects = layout_px_rects_with_widgets(
            &m.rt.mgr.arena,
            &slot.tree,
            slot.root,
            m.host,
            m.ui_scale(),
            &ov,
        );
        find_rect_by_name(&m.rt.mgr.arena, &rects, "PlayerNameEditBox").expect("PlayerNameEditBox")
    }
    /// 鼠标左键按下＋抬起（宿主源）。
    fn press_at(m: &mut Menu, x: i32, y: i32) {
        for down in [true, false] {
            crate::menuflow::mouse::feed_button(
                m,
                crate::game_input::source::InputOrigin::Host,
                1,
                down,
                x,
                y,
            );
        }
    }
    /// 文本容器（编辑框按 0.009 边框内缩）内的窄条 quad 数——`'|'` 字形判据
    /// （边框贴片全在容器外的边带、背板贴片整框宽，皆不入计）。
    #[cfg(feature = "fontraster")]
    fn caret_quad_count(m: &Menu) -> usize {
        let eb = editbox_rect(m);
        let inset = 0.009 * m.ui_scale();
        let c = [
            eb[0] + inset - 0.5,
            eb[1] + inset - 0.5,
            eb[2] - inset + 0.5,
            eb[3] - inset + 0.5,
        ];
        m.frame
            .as_ref()
            .expect("frame visual")
            .list
            .quads
            .iter()
            .filter(|q| {
                let d = q.dst;
                d[0] >= c[0] && d[2] <= c[2] && d[1] >= c[1] && d[3] <= c[3] && d[2] - d[0] <= 4.0
            })
            .count()
    }

    let mut m = assemble_lan_test_menu();
    click_test_control(&mut m, 2, "LocalAreaNetworkButton");
    assert_eq!(m.rt.mgr.current, Some(8));
    // 入屏即聚焦：光标立显、相位 0。
    assert_eq!(state(&m), (true, true, 0.0));
    #[cfg(feature = "fontraster")]
    assert_eq!(
        caret_quad_count(&m),
        1,
        "聚焦可见相：容器内恰一个 '|' 字形 quad"
    );

    // 泵（首拍记时基 dt=0）：0.25 s 未满周期不翻转；再 0.25 s 恰满 0.5 s → 隐并重走画面。
    assert_eq!(m.pump_case_timers(10.0), 0);
    assert_eq!(m.pump_case_timers(10.25), 0);
    assert_eq!(state(&m), (true, true, 0.25));
    let epoch0 = m.visual_epoch;
    assert_eq!(m.pump_case_timers(10.5), 0);
    assert_eq!(state(&m), (true, false, 0.0));
    assert!(m.visual_epoch > epoch0, "光标翻转应重走画面");
    #[cfg(feature = "fontraster")]
    assert_eq!(caret_quad_count(&m), 0, "闪烁隐相：无光标 quad");

    // 再 0.5 s → 显。
    assert_eq!(m.pump_case_timers(11.0), 0);
    assert_eq!(state(&m), (true, true, 0.0));

    // 键入 3 字后点空白处（编辑框外）＝舞步形零焦点写：焦点保持、光标照常闪烁
    // （MENU-FOCUS3-W 勘正旧粗模型「空白处失焦」——E-0244④ 屏根链＝CSimpleFrame
    // 槽14 rect 自测无子命中无舞步／CScreenFrame thunk 尾跳 fire，空白处按下不变
    // 焦点；断言随证据改写＝R177 window.rs T5b/T6 先例）。旧模型此处泵 2 s 断言
    // 停摆＝(false,false)；现按焦点保持断言闪烁机照常推进（单调时间线逐半周期）。
    for ch in "abc".chars() {
        assert!(m.feed_lan_char(ch));
    }
    let eb = editbox_rect(&m);
    press_at(&mut m, 10, 10);
    assert!(10.0 < eb[0] || 10.0 > eb[2], "测试点须在编辑框外");
    assert_eq!(
        state(&m),
        (true, true, 0.0),
        "空白处按下＝零焦点写⇒焦点保持（光标显、相位沿留）"
    );
    assert_eq!(m.pump_case_timers(11.25), 0);
    assert_eq!(state(&m), (true, true, 0.25), "焦点保持⇒相位照常累积");
    assert_eq!(m.pump_case_timers(11.5), 0);
    assert_eq!(state(&m), (true, false, 0.0), "焦点保持⇒0.5 s 满周期翻隐");
    assert_eq!(m.pump_case_timers(12.0), 0);
    assert_eq!(state(&m), (true, true, 0.0), "焦点保持⇒再 0.5 s 翻显");

    // 点回 PlayerNameEditBox（按下槽 14 → `FUN_6f0b0260(1)`）：光标立显、相位归零；
    // 泵 0.5 s 再翻隐。
    press_at(
        &mut m,
        ((eb[0] + eb[2]) * 0.5) as i32,
        ((eb[1] + eb[3]) * 0.5) as i32,
    );
    assert_eq!(state(&m), (true, true, 0.0));
    assert_eq!(m.pump_case_timers(12.25), 0);
    assert_eq!(m.pump_case_timers(12.5), 0);
    assert_eq!(state(&m), (true, false, 0.0));
}

/// 2026-12-08 用户报障：局域网玩家名称输入框（`PlayerNameEditBox`）输入中文显示方框。
///
/// 根因＝编辑框出字站传主 face（FRIZQT 无汉字 ⇒ `.notdef` 方块）；编辑框主文字帧
/// `+0x254` 无帧字体名（E-0334 事实①/契约 C1·C4）落**缺省档**，中文语料
/// `UI\war3skins.txt` `[Default]` 六键全部＝`Fonts\dfst-m3u.ttf`（E-0275 事实②/⑦）
/// ⇒ 缺省档出字面应由 CJK face 承接（用户令 2026-11-19「跟随本机实测行为」）。
///
/// 判据（图集放置键＝字形像素来源，不依赖视觉判读）：带面标记键（bit31）的「玩」
/// 「家」字形有放置，且主 face 无同字放置——修复前（编辑框走主 face）恰相反。
#[cfg(feature = "fontraster")]
#[test]
fn e2e_lmjoin_player_name_chinese_glyphs_come_from_cjk_face() {
    if !test_corpus_ready() {
        return;
    }
    let mut m = assemble_lan_test_menu();
    click_test_control(&mut m, 2, "LocalAreaNetworkButton");
    assert_eq!(m.rt.mgr.current, Some(8));
    for ch in "玩家".chars() {
        assert!(m.feed_lan_char(ch), "玩家名输入框应接受中文 {ch}");
    }
    assert_eq!(m.lan_join.as_ref().unwrap().player_name.text, "玩家");
    let f = m.font.as_ref().expect("fontraster 门内应有 FontRuntime");
    assert!(
        f.cjk_cache.is_some(),
        "CJK face 应装载成功（Fonts\\dfst-m3u.ttf）"
    );
    // 旧锚核实（2026-12-08 MENU-FONT-W，E-0334 增补 MENU-EV9 §A / E2.chain_600_stdroot）：
    // 屏 8 屏根 `LocalMultiplayerJoin` 继承 `StandardFrameTemplate`（`FrameFont "MasterFont", 0.015`），
    // `PlayerNameEditBox` 出字走屏根继承链分支 2（Y=600 句柄回算高 `0x3c75c290` / 15px，替代旧缺省档 0.012 / 12px）。
    let viewport_y = m.host.c[2] - m.host.c[0];
    let (expected_px, expected_h_ui) = screen_root_quantized_height_ui(0.015, viewport_y);
    let px_h = crate::font::metrics::pixel_height_e0236(
        expected_h_ui * m.ui_scale(),
        crate::menuflow::MENU_Y_SCALE,
    );
    assert_eq!(
        px_h as u32, expected_px,
        "Y={viewport_y} 屏根分支 2 像素高应为 15px"
    );
    let atlas = f.atlas.borrow();
    for ch in ['玩', '家'] {
        let key_cjk = crate::render::glyph_cache_key(px_h, ch) | (1u32 << 31);
        let key_main = crate::render::glyph_cache_key(px_h, ch);
        assert!(
            atlas.placement(key_cjk).is_some(),
            "{ch}@{px_h}: 编辑框字形应由 CJK face 出字（带面标记键有放置）"
        );
        assert!(
            atlas.placement(key_main).is_none(),
            "{ch}@{px_h}: 编辑框字形不应走主 face（FRIZQT 缺字方块）"
        );
    }
}

/// MENU-EV9（契约 MF-2 / MF-3）活 `MenuRuntime` 端到端验收：
/// 1. 屏 2 `MainMenuFrame` 版本串 `"1.27.0.52240"`（类III 无名代码建帧）走屏根分支 2
///    `dfst @ 15px`（图集带 bit31 键，不走 FRIZQT 主面）；
/// 2. 屏 11 `GameChatroom ChatEditBox` 经 `UI\MiscUI.txt`＋`FUN_6f2a1f40` 换接（`0.015` / 15px）：
///    偏好 `0x4e = 0`（`ChatFont0 = dfst`）出中文 `"聊天"` 落 bit31 槽；
///    偏好 `0x4e = 2`（`ChatFont2 = frizqt__`）出 `"zz"` 落 FRIZQT 主面（无 bit31）。
#[cfg(feature = "fontraster")]
#[test]
fn e2e_version_string_dfst_and_screen11_chat_editbox_pref_4e_switch() {
    if !test_corpus_ready() {
        return;
    }
    let mut m = assemble_lan_test_menu();
    assert_eq!(m.rt.mgr.current, Some(2));
    assert_eq!(
        m.misc_ui.font_texture.as_deref(),
        Some("dfst-m3u.ttf"),
        "装配期应装载 UI\\MiscUI.txt"
    );
    {
        let f = m.font.as_ref().expect("fontraster 门内应有 FontRuntime");
        let atlas = f.atlas.borrow();
        for ch in ['1', '2', '7', '0', '5', '4', '.'] {
            let key_cjk = crate::render::glyph_cache_key(15, ch) | (1u32 << 31);
            let key_main = crate::render::glyph_cache_key(15, ch);
            assert!(
                atlas.placement(key_cjk).is_some(),
                "版本串 {ch}@15 应由 dfst (bit31) 出字"
            );
            assert!(
                atlas.placement(key_main).is_none(),
                "版本串 {ch}@15 不应走 FRIZQT 主面"
            );
        }
    }
    // 进入屏 11（pref 0x4e 缺省 0 → ChatFont0 = Fonts\dfst-m3u.ttf @ 0.015 / 15px）
    m.switch_with_audio(11, "test-screen11-pref0");
    assert_eq!(m.rt.mgr.current, Some(11));
    assert_eq!(
        m.lan_chatroom.as_ref().unwrap().chat_font_path,
        "Fonts\\dfst-m3u.ttf"
    );
    for ch in "聊天".chars() {
        assert!(m.feed_lan_char(ch));
    }
    m.refresh();
    {
        let f = m.font.as_ref().unwrap();
        let atlas = f.atlas.borrow();
        for ch in ['聊', '天'] {
            let key_cjk = crate::render::glyph_cache_key(15, ch) | (1u32 << 31);
            let key_main = crate::render::glyph_cache_key(15, ch);
            assert!(
                atlas.placement(key_cjk).is_some(),
                "屏 11 pref 0 {ch}@15 应走 dfst (bit31)"
            );
            assert!(
                atlas.placement(key_main).is_none(),
                "屏 11 pref 0 {ch}@15 不应走主面"
            );
        }
    }
    // 切偏好 0x4e = 2 → ChatFont2 = Fonts\frizqt__.ttf，重入屏 11 应走 FRIZQT 主面
    m.rt.prefs
        .write_int(crate::font::misc_ui::CHAT_FONT_PREF_ID, 2);
    m.switch_with_audio(11, "test-screen11-pref2");
    assert_eq!(
        m.lan_chatroom.as_ref().unwrap().chat_font_path,
        "Fonts\\frizqt__.ttf"
    );
    if let Some(chat) = m.lan_chatroom.as_mut() {
        chat.chat_input.set_text("zz");
    }
    m.refresh();
    {
        let f = m.font.as_ref().unwrap();
        let atlas = f.atlas.borrow();
        let key_main = crate::render::glyph_cache_key(15, 'z');
        let key_cjk = key_main | (1u32 << 31);
        assert!(
            atlas.placement(key_main).is_some(),
            "屏 11 pref 2 'z'@15 应走 FRIZQT 主面"
        );
        assert!(
            atlas.placement(key_cjk).is_none(),
            "屏 11 pref 2 'z'@15 不应走 CJK bit31 槽"
        );
    }
}

/// MENU-CHAT-FONTS-W（MENU-EV10 契约①／MENU-EV11 契约①消费）活 `MenuRuntime`
/// 端到端验收：屏 11 `GameChatroom ChatEditBox` 偏好 `0x4e` 五档切档出字——
/// 1/3/4 档（dffn_b31／tt5500m_／DFHeiMd）各走自有 face 图集键族（不再折入
/// 同一 CJK cache）＋切回档 0 重入不重打包。
#[cfg(feature = "fontraster")]
#[test]
fn e2e_screen11_chat_font_tiers_1_3_4_and_reentry() {
    use crate::render::glyph_cache_key;
    const TAG_DFFN: u32 = 0x4000_0000;
    const TAG_TT5500: u32 = 0xC000_0000;
    const TAG_DFHEIMD: u32 = 0x2000_0000;
    const TAG_DFST: u32 = 1 << 31;
    if !test_corpus_ready() {
        return;
    }
    let mut m = assemble_lan_test_menu();
    {
        let f = m.font.as_ref().expect("fontraster 门内应有 FontRuntime");
        assert!(
            f.chat_extra.iter().all(|c| c.is_some()),
            "三档扩展 chat face 应装载成功（dffn_b31/tt5500m_/DFHeiMd）"
        );
    }

    // 档 1（dffn_b31，繁中面 13068 汉字——MENU-EV11 §A.5）：'中' 落 0x4000_0000 槽。
    m.rt.prefs
        .write_int(crate::font::misc_ui::CHAT_FONT_PREF_ID, 1);
    m.switch_with_audio(11, "test-screen11-pref1");
    assert_eq!(
        m.lan_chatroom.as_ref().unwrap().chat_font_path,
        "Fonts\\dffn_b31.ttf"
    );
    assert!(m.feed_lan_char('中'));
    m.refresh();
    {
        let f = m.font.as_ref().unwrap();
        let atlas = f.atlas.borrow();
        assert!(
            atlas
                .placement(glyph_cache_key(15, '中') | TAG_DFFN)
                .is_some(),
            "屏 11 pref 1 '中'@15 应走 dffn_b31 face（0x4000_0000 槽）"
        );
        assert!(
            atlas
                .placement(glyph_cache_key(15, '中') | TAG_DFST)
                .is_none(),
            "屏 11 pref 1 '中'@15 不应折入 dfst bit31 槽"
        );
    }

    // 档 3（tt5500m_，繁中面无简体——MENU-EV11 §A.5）：'中' 落 0xC000_0000 槽，
    // 与档 1 的繁中 face 分流（同码点两繁中 face 独立身份）。
    m.rt.prefs
        .write_int(crate::font::misc_ui::CHAT_FONT_PREF_ID, 3);
    m.switch_with_audio(11, "test-screen11-pref3");
    assert_eq!(
        m.lan_chatroom.as_ref().unwrap().chat_font_path,
        "Fonts\\tt5500m_.ttf"
    );
    if let Some(chat) = m.lan_chatroom.as_mut() {
        chat.chat_input.set_text("中");
    }
    m.refresh();
    {
        let f = m.font.as_ref().unwrap();
        let atlas = f.atlas.borrow();
        assert!(
            atlas
                .placement(glyph_cache_key(15, '中') | TAG_TT5500)
                .is_some(),
            "屏 11 pref 3 '中'@15 应走 tt5500m_ face（0xC000_0000 槽）"
        );
    }

    // 档 4（DFHeiMd，韩文面 11172——MENU-EV11 §A.5）：'가' 落 0x2000_0000 槽。
    m.rt.prefs
        .write_int(crate::font::misc_ui::CHAT_FONT_PREF_ID, 4);
    m.switch_with_audio(11, "test-screen11-pref4");
    assert_eq!(
        m.lan_chatroom.as_ref().unwrap().chat_font_path,
        "Fonts\\DFHeiMd.ttf"
    );
    if let Some(chat) = m.lan_chatroom.as_mut() {
        chat.chat_input.set_text("가");
    }
    m.refresh();
    {
        let f = m.font.as_ref().unwrap();
        let atlas = f.atlas.borrow();
        assert!(
            atlas
                .placement(glyph_cache_key(15, '가') | TAG_DFHEIMD)
                .is_some(),
            "屏 11 pref 4 '가'@15 应走 DFHeiMd face（0x2000_0000 槽）"
        );
    }

    // 切回档 0（dfst）：'聊' 走 bit31 槽；再 refresh（切档重入）＝图集放置
    // 不增（命中不重打包）。
    m.rt.prefs
        .write_int(crate::font::misc_ui::CHAT_FONT_PREF_ID, 0);
    m.switch_with_audio(11, "test-screen11-pref0-back");
    assert_eq!(
        m.lan_chatroom.as_ref().unwrap().chat_font_path,
        "Fonts\\dfst-m3u.ttf"
    );
    if let Some(chat) = m.lan_chatroom.as_mut() {
        chat.chat_input.set_text("聊");
    }
    m.refresh();
    let len_after_first;
    {
        let f = m.font.as_ref().unwrap();
        {
            let atlas = f.atlas.borrow();
            assert!(
                atlas
                    .placement(glyph_cache_key(15, '聊') | TAG_DFST)
                    .is_some(),
                "屏 11 pref 0 '聊'@15 应走 dfst bit31 槽"
            );
            len_after_first = atlas.len();
        }
    }
    m.refresh();
    {
        let f = m.font.as_ref().unwrap();
        let atlas = f.atlas.borrow();
        assert_eq!(
            atlas.len(),
            len_after_first,
            "切档重入再刷新＝图集放置不增（命中不重打包）"
        );
    }
}
