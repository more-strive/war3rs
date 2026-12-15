//! 屏 11 `GameChatroom` StartGame 臂阵容走查门＋大厅换队重排链验收套件（2026-12-15 用户报障
//! 「切换队伍不重排＋对方队伍无人无提示」修复窗；纯消费零新取证）。
//!
//! 证据面：
//! - StartGame 臂三支非法阵容：`FUN_6f2dc570`＝网络槽门＋TeamSetup getter 门→阵容走查
//!   `FUN_6f287280`（9B 步长：`[+2]==2` 占用、`[+4]` 队伍号、`==0xc` 裁判队、跨队混杂位）→
//!   `FUN_6f2820b0` 门→非法支取串＋`FUN_6f29e8f0` 弹窗 (0,0,0,4,0)＝不放行（e0338.md S6
//!   「StartGame 臂收口」＋S6 勘正注记 R208 保留面；evidence/summaries/e0341ev3-six-anchors.txt
//!   S6.illegal-strings 三串 0x6f9830d8/`0x6f9830ec`/`0x6f983100`）；
//! - 三支取串键＝`GlobalStrings.fdf` `NEED_MORE_THAN_ONE`/`NEED_AT_LEAST_TWO`/`NEED_MORE_TEAMS`
//!   （语料键值机械截取，T2 逐键钉原文）；
//! - 换队重排链＝E-0321 增补 Q2 双路排布（`FUN_6f2998f0` 自定义势力分组）× `apply_popup_selection`
//!   Team 支回写 `rec[4]` ＋权限矩阵 `FUN_6f282960` Team 使能（自定义势力下 `is_local` 槽可改队，
//!   E-0329⑤ Q5-MATRIX-1600）。
//!
//! 期望值一律由语料/证据式独立推导，不取实现输出。声明：钉值机械引用；消费窗零 REA job；
//! 全量未跑（多窗口令 2026-12-05）。
//!
//! - T1：`start_lineup_violation` 三支判定矩阵（单占用／占用−裁判<2／同队多占用／合法支）；
//! - T2：`GlobalStrings.fdf` 三键原文钉值（语料机械截取，与产品 `resolve_str` 同链）；
//! - T3：真语料 DotA v6.83d 换队重排链（队伍 1→队伍 2→队伍 1 两向，行随势力组迁移）。

use std::path::{Path, PathBuf};

use war3::fdf::cframe::{def_node_from_tree, FrameArena};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::{LayoutRect, UiScale};
use war3::fdf::tree::{Definitions, FrameTree};
use war3::fdf::value::ValueFaces;
use war3::glue::mapinfo::MapLobbyMeta;
use war3::glue::teamsetup::{start_lineup_violation, SlotRecord9B, TEAM_OBSERVER_SENTINEL};
use war3::loader::installroot::open_install_root_default;
use war3::menuflow::lan::subscreen::SubScreenInstance;
use war3::menuflow::lan::teamsetup_ui::{
    compute_teamsetup_layout_xy, handle_teamsetup_press_xy, SlotMutation, TeamSetupStrings,
    TeamSetupUiState,
};
use war3::menuflow::lan::LanChatroomState;
use war3::menuflow::maplist::SkirmishMapListState;
use war3::mpq::chain::{ArchiveChain, OpenedFile};
use war3::render::frameui::{layout_px_rects_with_widgets_xy, WidgetRenderOverlay};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const HOST: LayoutRect = LayoutRect {
    c: [0.0, 0.0, 640.0, 480.0],
};

fn read_mpq(chain: &mut ArchiveChain, gamedir: &Path, name: &str) -> Vec<u8> {
    let OpenedFile::ArchiveHit {
        filerec: Some(fid), ..
    } = chain
        .open_file(name.as_bytes(), 0, gamedir)
        .expect("open_file")
    else {
        panic!("missing archive file {name}");
    };
    let size = chain.files[fid].block.as_ref().unwrap().entry.real_size as usize;
    let mut buf = vec![0u8; size];
    let mut done = 0;
    while done < size {
        let n = chain
            .read_file_rec(fid, done as u64, &mut buf[done..])
            .unwrap();
        assert!(n > 0);
        done += n;
    }
    buf
}

fn rec(status: u8, team: u8) -> SlotRecord9B {
    SlotRecord9B {
        player_id: 0,
        download_percent: 100,
        slot_status: status,
        is_computer: 0,
        team,
        color: 0,
        race: 0x20,
        ai_difficulty: 1,
        handicap: 100,
    }
}

/// T1：三支判定矩阵。期望值＝e0338 S6 三支条件序×三串指针序转录（不走实现）。
#[test]
fn t1_start_lineup_violation_branch_matrix() {
    // 全开（0 占用）：占用−裁判<2 支（0<2）——可开局前态必含房主占用，此形仅作域完备钉。
    assert_eq!(
        start_lineup_violation(&[rec(0, 0), rec(0, 0)]),
        Some("NEED_AT_LEAST_TWO"),
        "0 占用＝占用−裁判<2 支"
    );
    // ①单占用：房主独占（slot_status=2 恰 1 条）。
    assert_eq!(
        start_lineup_violation(&[rec(2, 0), rec(0, 0), rec(0, 1)]),
        Some("NEED_MORE_THAN_ONE"),
        "单占用支（S6 条件①）"
    );
    // ②占用−裁判<2：1 玩家＋1 观战（占用 2−裁判 1=1<2）。
    assert_eq!(
        start_lineup_violation(&[rec(2, 0), rec(2, TEAM_OBSERVER_SENTINEL)]),
        Some("NEED_AT_LEAST_TWO"),
        "占用−裁判<2 支（S6 条件②）"
    );
    // ③同队多占用：2 玩家同队（无跨队混杂）。
    assert_eq!(
        start_lineup_violation(&[rec(2, 0), rec(2, 0)]),
        Some("NEED_MORE_TEAMS"),
        "同队多占用支（S6 条件③）"
    );
    // ③变体：2 玩家同队＋观战在场仍同队多占用（观战不参与跨队混杂位）。
    assert_eq!(
        start_lineup_violation(&[rec(2, 0), rec(2, 0), rec(2, TEAM_OBSERVER_SENTINEL)]),
        Some("NEED_MORE_TEAMS"),
        "同队多占用＋观战（混杂位只计玩家队）"
    );
    // 合法支：2 玩家异队。
    assert_eq!(
        start_lineup_violation(&[rec(2, 0), rec(2, 1)]),
        None,
        "异队 2 玩家＝合法支放行"
    );
    // 合法支：2 玩家异队＋观战。
    assert_eq!(
        start_lineup_violation(&[rec(2, 0), rec(2, 1), rec(2, TEAM_OBSERVER_SENTINEL)]),
        None,
        "异队＋观战＝合法支放行"
    );
    // 合法支：3 玩家 3 队。
    assert_eq!(
        start_lineup_violation(&[rec(2, 0), rec(2, 1), rec(2, 2)]),
        None,
        "3 玩家 3 队＝合法支放行"
    );
}

/// T2：`GlobalStrings.fdf` 三键原文钉值（产品 `resolve_str` 同链：编译器串域解析）。
#[test]
fn t2_globalstrings_need_keys_pinned() {
    let root = Path::new(CORPUS);
    if !root.join("War3xLocal.mpq").exists() {
        println!("SKIP: 语料根缺席 ({CORPUS})");
        return;
    }
    let gamedir_str = format!("{}\\", root.canonicalize().unwrap().to_string_lossy());
    let mut chain = ArchiveChain::new();
    let opened = open_install_root_default(&gamedir_str, &mut chain).expect("打开安装根");
    let gamedir = PathBuf::from(opened.root.base());
    let game_dll = std::fs::read(gamedir.join("Game.dll")).expect("读取 Game.dll");
    let pe = war3::pe::PeImage::parse(&game_dll).expect("解析 Game.dll");
    let dfa = Dfa::from_pe(&pe).expect("解析 FDF DFA");
    let faces = ValueFaces::from_pe(&pe).expect("解析 FDF ValueFaces");
    let toc = String::from_utf8_lossy(&read_mpq(
        &mut chain,
        &gamedir,
        "UI\\FrameDef\\FrameDef.toc",
    ))
    .into_owned();
    let mut paths: Vec<String> = toc.split_whitespace().map(str::to_owned).collect();
    for extra in [
        "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
        "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
        "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
    ] {
        paths.push(extra.to_string());
    }
    let defs = Definitions::load(paths, |p| {
        Ok::<Vec<u8>, std::io::Error>(read_mpq(&mut chain, &gamedir, p))
    })
    .expect("装载 FDF 定义");
    let compiler = defs.compiler().expect("构造 TreeCompiler");
    let strings = compiler.strings().expect("串域");
    let resolve = |k: &str| {
        strings
            .resolve(k)
            .map(str::to_string)
            .unwrap_or_else(|_| k.to_string())
    };
    assert_eq!(
        resolve("NEED_MORE_THAN_ONE"),
        "为了开始游戏，你必须有一个对手。",
        "NEED_MORE_THAN_ONE 原文（GlobalStrings.fdf 机械截取）"
    );
    assert_eq!(
        resolve("NEED_AT_LEAST_TWO"),
        "必须有至少两个非观看者玩家才能开始游戏。",
        "NEED_AT_LEAST_TWO 原文"
    );
    assert_eq!(
        resolve("NEED_MORE_TEAMS"),
        "所有玩家现在都在同一个队里。|n|n必须有至少两个不同的队伍才能开始游戏。",
        "NEED_MORE_TEAMS 原文（|n|n 换行转义原样）"
    );
}

/// `PlayerSlot` 模板子帧在宿主像素空间的矩形（同 teamsetup_ui 内测 helper）。
fn control_rect(template: &FrameTree, row: [f32; 4], name: &str) -> [f32; 4] {
    let p_def = def_node_from_tree(template, template.root());
    let mut p_arena = FrameArena::new();
    let p_root = p_arena.build_from_defs(&p_def);
    let ov = WidgetRenderOverlay::default();
    let p_rects = layout_px_rects_with_widgets_xy(
        &p_arena,
        template,
        p_root,
        SubScreenInstance::root_rect(row, HOST),
        UiScale::from_host(&HOST),
        &ov,
    );
    let r = p_rects
        .iter()
        .find_map(|&(fid, r)| (p_arena.body(fid).fdf_name.as_deref() == Some(name)).then_some(r))
        .unwrap_or_else(|| panic!("PlayerSlot 应含 {name}"));
    [row[0] + r[0], row[1] + r[1], row[0] + r[2], row[1] + r[3]]
}

fn press_at(
    chat: &mut LanChatroomState,
    meta: &MapLobbyMeta,
    ts_px: [f32; 4],
    x: f32,
    y: f32,
) -> Option<(usize, SlotMutation)> {
    handle_teamsetup_press_xy(
        &mut chat.teamsetup_ui,
        &mut chat.slots,
        ts_px,
        HOST,
        UiScale::from_host(&HOST),
        true,
        1,
        &chat.host_player,
        &chat.player_names,
        chat.adv_flags,
        Some(meta),
        x,
        y,
    )
}

/// T3：真语料 DotA v6.83d 换队重排链（两向）。期望值＝语料 w3i 势力掩码独立推导
/// （近卫=槽0..4 team0／天灾=槽5..9 team1，真语料机械事实）＋E-0321 Q2 分组式。
#[test]
fn t3_dota_lobby_teamswitch_regroup_chain() {
    let root = Path::new(CORPUS);
    if !root.join("War3xLocal.mpq").exists() {
        println!("SKIP: 语料根缺席 ({CORPUS})");
        return;
    }
    let mut ml = SkirmishMapListState::new_lm_create(root);
    let dota_map = "Maps\\DotA v6.83d.w3x";
    let meta = ml
        .load_lobby_meta_for(dota_map)
        .expect("DotA meta 解析失败");
    // 语料机械事实：自定义势力＋固定玩家设置＋双势力（10 槽）。
    assert!(
        meta.is_custom_forces && meta.fixed_player_settings && meta.team_count == 2,
        "DotA w3i 旗：custom_forces ∧ fixed_settings ∧ team_count=2"
    );
    assert_eq!(meta.initial_slots.len(), 10, "DotA 10 玩家槽");
    for (i, s) in meta.initial_slots.iter().enumerate() {
        assert_eq!(s.team, if i < 5 { 0 } else { 1 }, "槽{i} 势力归属");
    }

    // ── Scene 装配（产品同路：FDF 编译＋PlayerSlot 模板）──
    let gamedir_str = format!("{}\\", root.canonicalize().unwrap().to_string_lossy());
    let mut chain = ArchiveChain::new();
    let opened = open_install_root_default(&gamedir_str, &mut chain).expect("打开安装根");
    let gamedir = PathBuf::from(opened.root.base());
    let game_dll = std::fs::read(gamedir.join("Game.dll")).expect("读取 Game.dll");
    let pe = war3::pe::PeImage::parse(&game_dll).expect("解析 Game.dll");
    let dfa = Dfa::from_pe(&pe).expect("解析 FDF DFA");
    let faces = ValueFaces::from_pe(&pe).expect("解析 FDF ValueFaces");
    let toc = String::from_utf8_lossy(&read_mpq(
        &mut chain,
        &gamedir,
        "UI\\FrameDef\\FrameDef.toc",
    ))
    .into_owned();
    let mut paths: Vec<String> = toc.split_whitespace().map(str::to_owned).collect();
    for extra in [
        "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
        "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
        "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
    ] {
        paths.push(extra.to_string());
    }
    let defs = Definitions::load(paths, |p| {
        Ok::<Vec<u8>, std::io::Error>(read_mpq(&mut chain, &gamedir, p))
    })
    .expect("装载 FDF 定义");
    let compiler = defs.compiler().expect("构造 TreeCompiler");
    let strings = compiler.strings().expect("串域");
    let resolve = |k: &str| {
        strings
            .resolve(k)
            .map(str::to_string)
            .unwrap_or_else(|_| k.to_string())
    };
    let mut chat = LanChatroomState::default();
    chat.teamsetup_ui = TeamSetupUiState::build(&compiler, &dfa, &faces, &resolve);
    assert!(
        chat.teamsetup_ui.template.is_some(),
        "PlayerSlot 模板须编译"
    );
    let mm = ml.resolve_minimap_for(dota_map, None);
    chat.open_hosted(
        "%s's Game",
        "瑞思约翰",
        Some(dota_map.to_string()),
        None,
        0x648,
        1,
        8,
    );
    chat.set_lobby_meta_and_minimap(Some(meta.clone()), mm, true);
    chat.multiplayer = true;
    chat.my_pid = 1;
    assert_eq!(chat.slots[0].team, 0, "房主安置槽 0＝近卫（team0）");
    assert_eq!(chat.slots[0].player_id, 1, "房主 pid=1");

    // GameChatroom 编译树＋TeamSetupContainer 宿主矩形（产品同路）。
    let game = compiler
        .build("GameChatroom", &dfa, &faces)
        .expect("编译 GameChatroom");
    let game_def = def_node_from_tree(&game, game.root());
    let mut arena = FrameArena::new();
    let game_root = arena.build_from_defs(&game_def);
    let ov = WidgetRenderOverlay::default();
    let rects = layout_px_rects_with_widgets_xy(
        &arena,
        &game,
        game_root,
        HOST,
        UiScale::from_host(&HOST),
        &ov,
    );
    let ts_px = rects
        .iter()
        .find_map(|&(fid, r)| {
            (arena.body(fid).fdf_name.as_deref() == Some("TeamSetupContainer")).then_some(r)
        })
        .expect("TeamSetupContainer");

    let template = chat.teamsetup_ui.template.as_ref().unwrap().clone();
    let strings_ts = chat.teamsetup_ui.strings.clone();
    let row_y_of = |slots: &[SlotRecord9B], slot: usize| {
        compute_teamsetup_layout_xy(
            ts_px,
            UiScale::from_host(&HOST),
            slots,
            Some(&meta),
            &strings_ts,
        )
        .rows
        .iter()
        .find(|r| r.slot_idx == slot)
        .unwrap_or_else(|| panic!("槽{slot} 行应在布局内"))
        .rect_px[1]
    };
    let second_header_y = |slots: &[SlotRecord9B]| {
        compute_teamsetup_layout_xy(
            ts_px,
            UiScale::from_host(&HOST),
            slots,
            Some(&meta),
            &strings_ts,
        )
        .headers[1]
            .rect_px[1]
    };

    // 初始：房主行在第一组（y < 第二势力标题 y）。
    let y_before = row_y_of(&chat.slots, 0);
    assert!(
        y_before < second_header_y(&chat.slots),
        "初始房主行在近卫组（{y_before}）"
    );

    // ── 换队 1→2：点自己行 TeamButton → 选异队项 ──
    let row0 = compute_teamsetup_layout_xy(
        ts_px,
        UiScale::from_host(&HOST),
        &chat.slots,
        Some(&meta),
        &strings_ts,
    )
    .rows
    .iter()
    .find(|r| r.slot_idx == 0)
    .expect("行在")
    .rect_px;
    let team_btn = control_rect(&template, row0, "TeamButton");
    press_at(
        &mut chat,
        &meta,
        ts_px,
        (team_btn[0] + team_btn[2]) * 0.5,
        (team_btn[1] + team_btn[3]) * 0.5,
    )
    .expect("队伍弹窗应展开");
    let (_pick, ir) = {
        let popup = chat.teamsetup_ui.active_popup.as_ref().expect("弹窗在");
        let pick = popup
            .team_values
            .iter()
            .position(|&t| t != chat.slots[0].team)
            .expect("应有异队项");
        (pick, popup.item_pxs[pick])
    };
    let (slot_idx, mutation) = press_at(
        &mut chat,
        &meta,
        ts_px,
        (ir[0] + ir[2]) * 0.5,
        (ir[1] + ir[3]) * 0.5,
    )
    .expect("选项应命中");
    assert_eq!(slot_idx, 0);
    assert_eq!(mutation, SlotMutation::HostChanged, "房主改队＝HostChanged");
    // 槽位重派语义（FUN_6f286670 自定义势力路＋FUN_6f281df0/FUN_6f282ea0 零桥定谳）：
    // 房主占天灾首个空槽（槽 5），槽 0 回 Open；全体 rec[4] 不动＝势力槽数守恒 5+5；
    // color/race/handicap 不随移（自定义势力旗 FUN_6f282ae0=[+0x28]&2）＝继承目标槽色。
    assert_eq!(chat.slots[0].team, 0, "槽 0 队伍字节不动（势力绑定守恒）");
    assert_eq!(chat.slots[5].team, 1, "槽 5 队伍字节不动");
    assert_eq!(chat.slots[0].slot_status, 0, "源槽回 Open");
    assert_eq!(chat.slots[0].player_id, 0, "源槽 pid 清零");
    assert_eq!(chat.slots[0].download_percent, 0xff, "源槽 download=0xff");
    assert_eq!(chat.slots[0].ai_difficulty, 1, "源槽 ai=1");
    assert_eq!(chat.slots[0].color, 1, "源槽色不随移（自定义势力）");
    assert_eq!(chat.slots[0].race, 0x4, "源槽种族不随移");
    assert_eq!(chat.slots[5].slot_status, 2, "目标槽占用");
    assert_eq!(chat.slots[5].player_id, 1, "目标槽＝房主 pid");
    assert_eq!(chat.slots[5].color, 7, "玩家继承目标槽色（天灾首槽色）");
    assert_eq!(chat.slots[5].race, 0x8, "目标槽种族保留（不死）");
    assert_eq!(chat.slots[5].handicap, 100, "目标槽残障保留");
    let y_after = row_y_of(&chat.slots, 5);
    assert!(
        y_after > second_header_y(&chat.slots),
        "房主行迁入天灾组（槽 5 行 y={y_after}）"
    );
    // 组规模守恒：近卫 5 行（槽 0..4 全 Open）＋天灾 5 行。
    let layout_after = compute_teamsetup_layout_xy(
        ts_px,
        UiScale::from_host(&HOST),
        &chat.slots,
        Some(&meta),
        &strings_ts,
    );
    assert_eq!(layout_after.rows.len(), 10, "10 行全在");
    assert_eq!(layout_after.headers.len(), 2, "双势力标题");

    // ── 换回 2→1：新位置（槽 5 行）按钮 → 异队项 ──
    let row0b = compute_teamsetup_layout_xy(
        ts_px,
        UiScale::from_host(&HOST),
        &chat.slots,
        Some(&meta),
        &strings_ts,
    )
    .rows
    .iter()
    .find(|r| r.slot_idx == 5)
    .expect("行在")
    .rect_px;
    let team_btn_b = control_rect(&template, row0b, "TeamButton");
    press_at(
        &mut chat,
        &meta,
        ts_px,
        (team_btn_b[0] + team_btn_b[2]) * 0.5,
        (team_btn_b[1] + team_btn_b[3]) * 0.5,
    )
    .expect("队伍弹窗应再展开");
    let (_pick_b, ir_b) = {
        let popup = chat.teamsetup_ui.active_popup.as_ref().expect("弹窗在");
        let pick_b = popup
            .team_values
            .iter()
            .position(|&t| t != chat.slots[5].team)
            .expect("应有异队项");
        (pick_b, popup.item_pxs[pick_b])
    };
    press_at(
        &mut chat,
        &meta,
        ts_px,
        (ir_b[0] + ir_b[2]) * 0.5,
        (ir_b[1] + ir_b[3]) * 0.5,
    )
    .expect("选项应命中");
    // 回切＝从槽 6 环绕扫首个近卫开放槽＝槽 0（FUN_6f281df0 环绕语义）。
    assert_eq!(chat.slots[0].slot_status, 2, "回切占回槽 0");
    assert_eq!(chat.slots[0].player_id, 1, "回切 pid=1");
    assert_eq!(chat.slots[5].slot_status, 0, "槽 5 回 Open");
    assert_eq!(chat.slots[5].player_id, 0, "槽 5 pid 清零");
    let y_back = row_y_of(&chat.slots, 0);
    assert!(
        y_back < second_header_y(&chat.slots),
        "回切后房主行迁回近卫组（{y_after}→{y_back}）"
    );
    assert!(
        (y_back - y_before).abs() < 1e-3,
        "回切行位与初始一致（双向链闭合）"
    );
}

/// T4：`apply_team_change` 分支矩阵（零桥定谳语义独立推导，不取实现输出）。
#[test]
fn t4_apply_team_change_branch_matrix() {
    use war3::glue::teamsetup::{apply_team_change, TEAM_OBSERVER_SENTINEL};
    let fixed = [false; 10];
    let mut slots: Vec<SlotRecord9B> = (0..10)
        .map(|i| SlotRecord9B {
            player_id: if i == 0 { 1 } else { 0 },
            download_percent: if i == 0 { 100 } else { 0xff },
            slot_status: if i == 0 { 2 } else { 0 },
            is_computer: 0,
            team: if i < 5 { 0 } else { 1 },
            color: i as u8,
            race: 0x20,
            ai_difficulty: 1,
            handicap: 100,
        })
        .collect();
    // 标准势力：rec[4] 直写。
    let mut std_slots = slots.clone();
    assert!(apply_team_change(
        &mut std_slots,
        0,
        1,
        false,
        false,
        &fixed
    ));
    assert_eq!(std_slots[0].team, 1, "标准势力＝直写 rec[4]");
    assert_eq!(std_slots[0].slot_status, 2, "标准势力槽不动");
    // 自定义势力：移槽（同 T3 语义，紧凑形）。
    let mut cf_slots = slots.clone();
    assert!(apply_team_change(&mut cf_slots, 0, 1, true, true, &fixed));
    assert_eq!(cf_slots[5].player_id, 1, "目标槽＝首个新队开放槽");
    assert_eq!(cf_slots[0].slot_status, 0, "源槽回 Open");
    // DotA 无观战槽：转观战＝整笔拒绝。
    let mut obs_slots = slots.clone();
    assert!(
        !apply_team_change(
            &mut obs_slots,
            0,
            TEAM_OBSERVER_SENTINEL,
            true,
            true,
            &fixed
        ),
        "无 rec[4]==0xc 开放槽＝拒绝"
    );
    assert_eq!(obs_slots[0].slot_status, 2, "拒绝＝零变化");
    // 占用电脑槽不得转观战（0x6f286711 bail）。
    let mut comp_slots = slots.clone();
    comp_slots[6].slot_status = 2;
    comp_slots[6].is_computer = 1;
    assert!(
        !apply_team_change(
            &mut comp_slots,
            6,
            TEAM_OBSERVER_SENTINEL,
            true,
            true,
            &fixed
        ),
        "占用电脑槽转观战＝拒绝"
    );
    // 目标势力全满：无开放槽＝拒绝。
    let mut full_slots = slots.clone();
    for s in full_slots.iter_mut().skip(5) {
        s.slot_status = 2;
        s.player_id = 9;
    }
    assert!(
        !apply_team_change(&mut full_slots, 0, 1, true, true, &fixed),
        "天灾全满＝拒绝"
    );
    assert_eq!(full_slots[0].slot_status, 2, "拒绝＝零变化");
    // 固定槽门：源固定＝拒绝。
    let mut fix_slots = slots.clone();
    let fix_true = {
        let mut f = [false; 10];
        f[0] = true;
        f
    };
    assert!(
        !apply_team_change(&mut fix_slots, 0, 1, true, true, &fix_true),
        "源槽固定＝拒绝"
    );
    // 环绕查找：源＝末槽 9（天灾占用），从 10 环绕回 0 扫近卫开放槽＝槽 0（槽 1..4 同队但序在后）。
    let mut wrap_slots = slots.clone();
    wrap_slots[0].slot_status = 0;
    wrap_slots[0].player_id = 0;
    wrap_slots[9].slot_status = 2;
    wrap_slots[9].player_id = 3;
    assert!(apply_team_change(&mut wrap_slots, 9, 0, true, true, &fixed));
    assert_eq!(wrap_slots[0].player_id, 3, "环绕＝扫到近卫槽 0");
    assert_eq!(wrap_slots[9].slot_status, 0, "源槽回 Open");
}
