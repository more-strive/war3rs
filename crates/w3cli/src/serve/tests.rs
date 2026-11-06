//! 规范视点是地图原生玩家，计分板收件人必须转换为网络座位。
use super::*;

#[test]
fn canonical_scoreboard_routes_to_its_network_seat_and_never_to_a_computer() {
    let p = w3jass::parse(
        r#"
native CreateMultiboard takes nothing returns multiboard
native MultiboardSetTitleText takes multiboard b, string s returns nothing
native MultiboardSetRowCount takes multiboard b, integer n returns nothing
native MultiboardSetColumnCount takes multiboard b, integer n returns nothing
native MultiboardDisplay takes multiboard b, boolean s returns nothing
function main takes nothing returns nothing
    local multiboard b = CreateMultiboard()
    call MultiboardSetTitleText(b, "private")
    call MultiboardSetRowCount(b, 1)
    call MultiboardSetColumnCount(b, 1)
    call MultiboardDisplay(b, true)
endfunction
"#,
    )
    .unwrap();
    let programs = Box::leak(Box::new(vec![p]));
    for (native, recipient) in [
        (1, Some(0)),
        (5, Some(4)),
        (7, Some(5)),
        (11, Some(9)),
        (6, None),
    ] {
        let mut vm = w3jassvm::Interp::new();
        vm.load(programs);
        vm.init_globals().unwrap();
        let mut game = w3bridge::ScriptedGame::with_unit_data_and_layout(
            vm,
            World::empty(w3sim::Arena::from_cells(4, 4, vec![1; 16])),
            None,
            w3objdata::UnitCatalog::default(),
            dota_player_layout(),
        );
        game.set_local_player(native);
        game.call("main").unwrap();
        let mut pump = ScriptedPump {
            game,
            control_shadow: Default::default(),
        };
        let boards = pump.scoreboards();
        assert_eq!(
            boards.iter().map(|(p, _)| *p).collect::<Vec<_>>(),
            recipient.into_iter().collect::<Vec<_>>()
        );
    }
}

// ==== serve 12 槽换装刀：w3i → 对局槽布局推导 ====

use w3formats::w3i::{player_type, ForceInfo, MapInfo, PlayerInfo};

fn human(id: i32) -> PlayerInfo {
    PlayerInfo {
        id,
        kind: player_type::HUMAN,
        ..Default::default()
    }
}

fn force(mask: u32) -> ForceInfo {
    ForceInfo {
        players_bitmask: mask,
        ..Default::default()
    }
}

/// DotA 6.83d 同形 w3i（10 人 #1-5/#7-11、势力 0xfffff07f/0x0f80）→
/// 与原 `new_scripted` 硬编码 5v5（0..10, p/5）逐位同形——换装行为
/// 保持的合成锚（真图锚见 [`real_dota_w3i_derives_the_legacy_5v5_layout`]）
#[test]
fn dota_shaped_w3i_derives_the_legacy_5v5_layout() {
    let mut info = MapInfo::default();
    for id in [1, 2, 3, 4, 5, 7, 8, 9, 10, 11] {
        info.players.push(human(id));
    }
    info.forces.push(force(0xffff_f07f)); // Sentinel：位 0-6 + 高位填充
    info.forces.push(force(0x0000_0f80)); // Scourge：位 7-11
    assert_eq!(
        match_layout(&info).unwrap(),
        (0..10u8).map(|p| (p, p / 5)).collect::<Vec<_>>()
    );
}

/// 12 人类图：不再被 5v5 硬编码挡住（199 传输容量 12 的 serve 侧兑现，
/// 对齐 w3net「12+4 满员 16 槽形」的对局侧形状）
#[test]
fn twelve_human_w3i_derives_twelve_seats() {
    let mut info = MapInfo::default();
    for id in 0..12 {
        info.players.push(human(id));
    }
    info.forces.push(force(0x0000_003f)); // 前 6 人
    info.forces.push(force(0x0000_0fc0)); // 后 6 人
    assert_eq!(
        match_layout(&info).unwrap(),
        (0..12u8)
            .map(|p| (p, if p < 6 { 0 } else { 1 }))
            .collect::<Vec<_>>()
    );
}

/// 电脑/中立不占真人座位（DotA 的电脑槽由脚本自建，w3i 里即使出现
/// 也不该让真人连进无世界挂接的座）
#[test]
fn computers_and_neutrals_do_not_take_human_seats() {
    let mut info = MapInfo::default();
    for (id, kind) in [
        (0, player_type::COMPUTER),
        (1, player_type::HUMAN),
        (2, player_type::NEUTRAL),
        (3, player_type::HUMAN),
    ] {
        info.players.push(PlayerInfo {
            id,
            kind,
            ..Default::default()
        });
    }
    info.forces.push(force(0x0000_000f));
    assert_eq!(match_layout(&info).unwrap(), vec![(0u8, 0u8), (1, 0)]);
}

/// 三组势力如实拒——Match `last_seen` 视野记忆恒两份，队号必须 ∈ {0,1}
#[test]
fn three_human_groups_are_rejected_honestly() {
    let mut info = MapInfo::default();
    for id in 0..3 {
        info.players.push(human(id));
    }
    for i in 0..3 {
        info.forces.push(force(1 << i));
    }
    let err = match_layout(&info).unwrap_err();
    assert!(err.contains("二队"), "拒因要点名二队视野模型：{err}");
}

/// 超 12 人如实拒（w3net::SLOT_COUNT 传输玩家池容量；观察位另有 12..=15）
#[test]
fn more_than_twelve_humans_are_rejected() {
    let mut info = MapInfo::default();
    for id in 0..13 {
        info.players.push(human(id));
    }
    info.forces.push(force(0x0000_1fff));
    let err = match_layout(&info).unwrap_err();
    assert!(err.contains("传输槽容量"), "拒因要点名传输容量：{err}");
}

/// 不属任何势力的人类自成一组（防御面——编辑器总会分组；两组内合法）
#[test]
fn forceless_humans_form_their_own_group() {
    let mut info = MapInfo::default();
    info.players.push(human(0));
    info.players.push(human(1)); // 不进任何势力
    info.forces.push(force(0x0000_0001));
    assert_eq!(match_layout(&info).unwrap(), vec![(0u8, 0u8), (1, 1)]);
}

/// 真图语料锁：DotA 6.83d 的 w3i 推导与原硬编码 5v5 逐位同形（换装刀
/// 行为保持的字段级实证——serve_map 系 e2e 全绿之外的钉）。语料缺席
/// 跳过（serve_map.rs 先例；/testdata 不跨机同步）
#[test]
fn real_dota_w3i_derives_the_legacy_5v5_layout() {
    use w3mpq::VirtualFileSystem as _;
    let Ok(arc) = Archive::open("../../testdata/DotA v6.83d.w3x") else {
        return;
    };
    let Ok(bytes) = arc.read_file("war3map.w3i") else {
        return;
    };
    let info = MapInfo::parse(&bytes).expect("DotA w3i 应解析");
    assert_eq!(info.players.len(), 10, "语料锚：6.83d w3i 恰 10 玩家");
    assert_eq!(info.forces.len(), 2, "语料锚：两势力");
    assert_eq!(
        match_layout(&info).unwrap(),
        (0..10u8).map(|p| (p, p / 5)).collect::<Vec<_>>(),
        "真图推导必须与原 5v5 硬编码逐位同形"
    );
}

// ==== AI 接管刀：SetPlayerController VM→server 回灌 ====

/// 差分上报语义：DotA 布局 VM 槽 3 → 座位 2。首拍全 USER 零上报
/// （首报即基准，与服务器默认同值不噪声）；翻 COMPUTER 报 (2,1)、
/// 同值抑制、回 USER 报 (2,0)；布局外槽（DotA 电脑位 native 0）翻走
/// 只记影子零上报
#[test]
fn scripted_controller_flips_report_seat_changes_only() {
    let p = w3jass::parse(
        r#"
native ConvertMapControl takes integer i returns mapcontrol
native SetPlayerController takes player whichPlayer, mapcontrol controlType returns nothing
native Player takes integer i returns player
function flip takes nothing returns nothing
    call SetPlayerController(Player(3), ConvertMapControl(1))
endfunction
function flip_back takes nothing returns nothing
    call SetPlayerController(Player(3), ConvertMapControl(0))
endfunction
function flip_offlayout takes nothing returns nothing
    call SetPlayerController(Player(0), ConvertMapControl(1))
endfunction
"#,
    )
    .unwrap();
    let programs = Box::leak(Box::new(vec![p]));
    let mut vm = w3jassvm::Interp::new();
    vm.load(programs);
    vm.init_globals().unwrap();
    let mut pump = ScriptedPump {
        game: w3bridge::ScriptedGame::with_unit_data_and_layout(
            vm,
            World::empty(w3sim::Arena::from_cells(4, 4, vec![1; 16])),
            None,
            w3objdata::UnitCatalog::default(),
            dota_player_layout(),
        ),
        control_shadow: Default::default(),
    };
    assert_eq!(
        pump.controller_flips(),
        Vec::new(),
        "首拍全 USER：首报即基准，零噪声"
    );
    pump.game.call("flip").unwrap();
    assert_eq!(
        pump.controller_flips(),
        vec![(2, 1)],
        "VM 槽 3 → 座位 2，接管上报"
    );
    assert_eq!(pump.controller_flips(), Vec::new(), "同值抑制");
    pump.game.call("flip_back").unwrap();
    assert_eq!(pump.controller_flips(), vec![(2, 0)], "交还上报");
    pump.game.call("flip_offlayout").unwrap();
    assert_eq!(
        pump.controller_flips(),
        Vec::new(),
        "布局外槽翻走只记影子，零上报"
    );
}
