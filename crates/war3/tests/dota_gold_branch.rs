//! DotA v6.83d 开局黄金分支：只读地图脚本与默认菜单车道，不补金币或槽状态。
//!
//! E-0328 写金站与 E-0245 §2/§6、E-0211 J3、E-0231 沿留项的共同入口：
//! `main` → `Z91` 的 `4375 / TAI(...)` 写金受 `T3I` 两个槽 getter 门控，
//! 而 `TAI` 的 `ForForce` 回调计数依赖 `bj_forceCountPlayers`。产品默认车道
//! 的 `GetPlayerSlotState` 为 EMPTY（缺写方），故写金分支未进入；若只注入
//! 槽状态还缺少同步 ForForce 回调（`forforce_pending` 需 `drive_forforce`
//! 驱动），会暴露除数 0。两类缺口都留待取证，不写入产品行为。

mod common;
mod dota_lane;
#[path = "../src/bin/game_client/script_bootstrap.rs"]
mod script_bootstrap;

#[test]
fn gold_write_sites_depend_on_slot_state_controller_and_forforce_count() {
    let script = match dota_lane::read_dota_script() {
        Ok(script) => script,
        Err(path) => {
            dota_lane::skip_or_fail(path);
            return;
        }
    };
    let funcs = common::jass_corpus::jass_functions(&script);
    let body = |name: &str| {
        funcs
            .get(name)
            .unwrap_or_else(|| panic!("missing map function {name}"))
            .join("\n")
    };

    let z91 = body("Z91");
    assert!(z91.contains("set ZB1=TAI(OO)"));
    assert!(z91.contains("set ZA1=TAI(AO)"));
    assert!(z91.contains("if(T3I(BO[TGI]))then"));
    assert!(z91.contains("call SetPlayerState(BO[TGI],PLAYER_STATE_RESOURCE_GOLD,(4375/ZB1))"));
    assert!(z91.contains("if(T3I(CO[TGI]))then"));
    assert!(z91.contains("call SetPlayerState(CO[TGI],PLAYER_STATE_RESOURCE_GOLD,(4375/ZA1))"));
    assert!(z91.contains("call SetPlayerState(BO[TGI],PLAYER_STATE_RESOURCE_LUMBER,0)"));
    assert!(z91.contains("call SetPlayerState(CO[TGI],PLAYER_STATE_RESOURCE_LUMBER,0)"));

    let t3i = body("T3I");
    assert!(t3i.contains("GetPlayerSlotState(T4I)==PLAYER_SLOT_STATE_PLAYING"));
    assert!(t3i.contains("GetPlayerController(T4I)==MAP_CONTROL_USER"));

    let tai = body("TAI");
    assert!(tai.contains("set bj_forceCountPlayers=0"));
    assert!(tai.contains("call ForForce(f,function T9I)"));
    assert!(tai.contains("return bj_forceCountPlayers"));
    let t9i = body("T9I");
    assert!(t9i.contains("GetPlayerSlotState(GetEnumPlayer())==PLAYER_SLOT_STATE_PLAYING"));
    assert!(t9i.contains("set bj_forceCountPlayers=bj_forceCountPlayers+1"));

    let config = body("config");
    for slot in [1, 2, 3, 4, 5, 7, 8, 9, 10, 11] {
        assert!(
            config.contains(&format!(
                "call SetPlayerController(Player({slot}),MAP_CONTROL_USER)"
            )),
            "config must seed controller for slot {slot}"
        );
    }
}

#[test]
fn default_menu_lane_keeps_slot_state_empty_and_has_no_gold_write() {
    use war3::jass::slot_kind;
    use war3::script_runtime::stream_vm::{NativeBridge, Slot};

    let mut boot = match dota_lane::boot_dota_lane() {
        Ok(boot) => boot,
        Err(path) => {
            dota_lane::skip_or_fail(path);
            return;
        }
    };
    dota_lane::open_tick_gate(&mut boot.chain, &mut boot.host);
    for frame in 0..=241 {
        dota_lane::push_frame(&mut boot.chain, &mut boot.host, frame * dota_lane::FRAME_MS);
    }
    let core = &mut boot.chain.script_exec_mut().unwrap().core;
    for slot in [1, 7] {
        let int = |value| Slot {
            kind: slot_kind::INTEGER,
            value,
        };
        let player = core.try_call("Player", &[int(slot)]).expect("Player");
        let state = core
            .try_call("GetPlayerSlotState", &[player])
            .expect("GetPlayerSlotState")
            .value;
        let controller = core
            .try_call("GetPlayerController", &[player])
            .expect("GetPlayerController")
            .value;
        assert_eq!(state, 0, "slot {slot}: default GetPlayerSlotState=EMPTY");
        assert_eq!(controller, 0, "slot {slot}: config seeded MAP_CONTROL_USER");
        assert_eq!(
            core.player_state(slot, 1),
            None,
            "slot {slot}: no initial gold write in default menu lane"
        );
    }
}
