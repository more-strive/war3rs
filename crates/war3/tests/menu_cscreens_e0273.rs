//! E-0273 余 C 类屏消费刀集成回归（2026-12-19 MENU-CSCREENS-W）。
//!
//! 四件公开面从证据侧复钉（`docs/evidence/e0273.md` 事实①②④⑤＋刀二①）：
//! - C2 Realm 语义面 [`war3::glue::evtrt::realm_mode`]（OK/Cancel/模式切换/
//!   对话框栈/gateway 对话框体）
//! - C4 BN 状态机 [`war3::glue::bnet_state`]（init 两支/case0x1b 支路表/
//!   case1 状态写站）
//! - C1 Credits 行为序 [`war3::glue::credits_launch`]（版本化名/两支步骤）
//! - C5 档案余面 [`war3::menuflow::sp_profile`]（回车复选/Options 应用族/
//!   三装备链）
//!
//! 纯消费零新 job；Game.dll sha256 `e04d1716…9d0c3a` 动前核对在任务记录。

use war3::glue::bnet_state as bn;
use war3::glue::credits_launch as cl;
use war3::glue::evtrt::realm_mode as rm;
use war3::menuflow::sp_profile as sp;

/// C2：OK 共体门序（可见门→+0x4a8 门→域界查询→存 +0x4c0→激活）与退出支
/// ——事实②逐支；域界查询公式逐字 `+0x4 < +0x1c+0xc ? +0x4 : -1`。
#[test]
fn c2_realm_ok_and_mode_switch_flow() {
    // 域界查询两界（0x1c 基＋0xc 偏移）。
    assert_eq!(rm::realm_index_probe(4, 0x1c), 4);
    assert_eq!(rm::realm_index_probe(0x28, 0x1c), -1);
    // 未激活→激活支（查询结果存 +0x4c0 先于激活）。
    let mut st = rm::RealmModeState::default();
    match rm::realm_ok_case(&st, 4) {
        rm::RealmOkOutcome::Activate { selected } => rm::realm_ok_activate(&mut st, selected),
        other => panic!("expected Activate, got {other:?}"),
    }
    assert_eq!(st.selected_realm_4c0, Some(4));
    assert_eq!(st.realm_active_4a8, 1);
    // 已激活→退出支；Cancel 应用实参（+0x4c0,1）。
    assert_eq!(rm::realm_ok_case(&st, 4), rm::RealmOkOutcome::Deactivate);
    assert_eq!(rm::realm_cancel_case(&st), Some((4, 1)));
    // 模式切换 p=1（激活）：push＋Logo 态；p=0（退出）：音频 tag0x10＋清。
    let mut st2 = rm::RealmModeState::default();
    let steps = rm::realm_mode_switch(&mut st2, 1);
    assert_eq!(steps.first(), Some(&rm::RealmModeStep::DialogPush));
    assert!(steps.contains(&rm::RealmModeStep::LogoArm));
    let steps = rm::realm_mode_switch(&mut st2, 0);
    assert!(steps.contains(&rm::RealmModeStep::ExitAudio));
    assert_eq!(st2.audio_field_220, rm::REALM_EXIT_AUDIO_TAG);
    assert_eq!(st2.realm_active_4a8, 0);
    assert_eq!(rm::REALM_EXIT_AUDIO_TAG, 0x10);
}

/// C2：MM slot21 栈支三分支＋空栈 None＋0x200 门 relaunch 支——事实②。
#[test]
fn c2_slot21_stack_dispatch_and_gateway() {
    let mut stack = rm::DialogStack::default();
    assert_eq!(rm::slot21_stack_dispatch(&stack), None, "空栈支未转录");
    stack.items = vec![0];
    stack.count = 1;
    assert_eq!(
        rm::slot21_stack_dispatch(&stack),
        Some(rm::Slot21Outcome::Exit)
    );
    stack.items = vec![7, 1];
    stack.count = 2;
    assert_eq!(
        rm::slot21_stack_dispatch(&stack),
        Some(rm::Slot21Outcome::RealmCancel)
    );
    stack.items = vec![1, 3];
    stack.count = 2;
    assert_eq!(
        rm::slot21_stack_dispatch(&stack),
        Some(rm::Slot21Outcome::BnClose)
    );
    // 双门：event+0x10==0x200 ∧ +0x5d8!=0 → 点击音+relaunch。
    assert!(rm::slot21_relaunch_gate(0x200, 1));
    assert!(!rm::slot21_relaunch_gate(0x200, 0));
    // gateway 对话框体（刀二①）：成功支 +0x5d8=1 写站；失败支形状。
    assert_eq!(
        rm::gateway_dialog_body(true, 5),
        rm::GatewayDialogOutcome::Built
    );
    assert_eq!(
        rm::gateway_dialog_body(false, 0xe),
        rm::GatewayDialogOutcome::Failed { code: 0xe }
    );
    let mut st = rm::RealmModeState::default();
    rm::gateway_dialog_mark(&mut st);
    assert_eq!(st.gateway_flag_5d8, 1);
    assert_eq!(rm::GATEWAY_DIALOG_BUILD_STEPS.len(), 8);
}

/// C4：case0x1b 支路表全分类＋init 两支＋case1 状态写站——事实④逐支。
#[test]
fn c4_bn_state_machine_and_init() {
    assert_eq!(
        bn::bn_state_machine_case(1),
        bn::BnStateMachineCase::GatewayConfig
    );
    assert_eq!(
        bn::bn_state_machine_case(0x10),
        bn::BnStateMachineCase::GatewayDialog
    );
    for c in [0xb, 0x11, 0x13, 0x16] {
        assert_eq!(bn::bn_state_machine_case(c), bn::BnStateMachineCase::Empty);
    }
    for c in [0x14, 0x15, 0x17] {
        assert_eq!(
            bn::bn_state_machine_case(c),
            bn::BnStateMachineCase::ErrorText
        );
    }
    assert_eq!(
        bn::bn_state_machine_case(0x19),
        bn::BnStateMachineCase::Fallback
    );
    // init：==-1→缺省网关串（续链未转录）；else→ConnectInit 全链。
    assert_eq!(bn::bn_init_case(-1), bn::BnInitOutcome::DefaultGateway);
    assert_eq!(
        bn::bn_init_case(2),
        bn::BnInitOutcome::ConnectInit { realm_index: 2 }
    );
    assert_eq!(bn::DEFAULT_GATEWAY_FMT, "%s.WAR3.battle.net;%s");
    assert_eq!(bn::BNET_CONNECT_INIT, "BNET_CONNECT_INIT");
    assert_eq!(bn::INIT_CONNECT_STEPS.len(), 6);
    // case1 状态写站：+0x5dc=0xb／+0x5d4=0／+0x5ec+位4；三门 1/2/8。
    let mut gw = bn::GwConfigState::default();
    bn::gw_config_apply(&mut gw);
    assert_eq!(gw.field_5dc, 0xb);
    assert_eq!(gw.field_5d4, 0);
    assert_eq!(gw.field_5ec, 1 << 4);
    assert_eq!(bn::GW_TRIPLE_GATE_ARGS, [1, 2, 8]);
    // 失败回退族尾站＝弹窗 (0,0,0,4,1)。
    assert_eq!(bn::bnet_state_va::FALLBACK_POPUP, 0x6f29_e8f0);
    assert_eq!(bn::FALLBACK_STEPS.len(), 5);
}

/// C1：MM case5 行为序（版本化名→解析→装载请求／失败弹窗）——事实①；
/// 装载执行面归 E-0338 裁定不接线（形状级）。
#[test]
fn c1_credits_launch_shape() {
    assert_eq!(cl::credits_versioned_name(1), "CreditsFile_V1");
    let ok = cl::credits_launch_steps(true);
    assert_eq!(ok.last(), Some(&cl::CreditsLaunchStep::LoadRequest));
    let fail = cl::credits_launch_steps(false);
    assert_eq!(fail.last(), Some(&cl::CreditsLaunchStep::FailPopup));
    assert_eq!(cl::LOAD_AUTHOR, "Blizzard");
    assert_eq!(cl::LOAD_FIXED_ARGS, [1, 0, 2, 0, 0]);
    assert_eq!(cl::FAIL_POPUP_ARGS, [0, 0, 0, 4, 1]);
    assert_eq!(
        cl::CREDITS_MAP_PATHS,
        [
            r"maps\campaign\WarcraftIIICredits.w3m",
            r"maps\campaign\BonusCredits.w3m"
        ]
    );
    // 与 E-0338 S1 填充族 join（同体：delivery_code 0x14／fork 站）。
    assert_eq!(cl::credits_launch_va::LOAD_DELIVERY_CODE, 0x14);
    assert_eq!(cl::credits_launch_va::LOAD_FORK_SITE, 0x6f2d_893a);
    assert_eq!(
        war3::menuflow::lmload_e0338::LOAD_REQUEST_FILL_SITES[1].va,
        cl::credits_launch_va::LOAD_FILL_BODY
    );
    // 装载执行面不接线裁定（E-0338 增补③）。
    assert!(war3::menuflow::lmload_e0338::PRODUCT_UNWIRED_FILL_VAS
        .contains(&cl::credits_launch_va::LOAD_FILL_BODY));
}

/// C5：档案行回车复选＋Options 应用族＋三装备链——事实⑤余面。
#[test]
fn c5_profile_row_toggle_and_arm_chains() {
    // 回车复选：门 0x201＋有选中→翻转；空选/门未过→None。
    assert_eq!(
        sp::profile_row_enter_toggle(0x201, true, false),
        Some(sp::ProfileRowToggleOutcome::Toggled { new_value: true })
    );
    assert_eq!(sp::profile_row_enter_toggle(0x201, false, false), None);
    assert_eq!(sp::profile_row_enter_toggle(0x19, true, false), None);
    assert_eq!(sp::PROFILE_ROW_CHECK_FIELD, 0x48);
    assert_eq!(sp::PROFILE_ROW_TOGGLE_MARK_FIELD, 0x210);
    // Options case0x17/0x18 应用族步骤＋字段。
    assert_eq!(sp::OPTIONS_PROFILE_SELECTED_FIELD, 0x1ec);
    assert_eq!(sp::OPTIONS_PROFILE_APPLY_STEPS.len(), 3);
    // Skirmish：存在→0／不存在→1（类比参照读法）。
    assert_eq!(sp::skirmish_arm(true), sp::SkirmishArmOutcome::ExistsWrite0);
    assert_eq!(
        sp::skirmish_arm(false),
        sp::SkirmishArmOutcome::MissingWrite1
    );
    // ViewReplay：有选中→四步链（勘误② 按名选读法）；无选中→空序。
    assert_eq!(sp::viewreplay_arm_steps(true).len(), 4);
    assert!(sp::viewreplay_arm_steps(false).is_empty());
    // LoadSaved：门 1＋进度零→通知 (0,1)。
    assert_eq!(
        sp::loadsaved_arm(0, 0),
        sp::LoadSavedArmOutcome::GateBlocked
    );
    match sp::loadsaved_arm(1, 0) {
        sp::LoadSavedArmOutcome::Armed {
            campaign_progress: 0,
            zero_progress_notify: true,
        } => {}
        other => panic!("expected Armed zero-progress, got {other:?}"),
    }
    assert_eq!(sp::LOADSAVED_ZERO_PROGRESS_NOTIFY, (0, 1));
}
