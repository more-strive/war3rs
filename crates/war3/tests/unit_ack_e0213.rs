//! 单位点击/订单确认音反馈验收（E-0213 增补 CTARGET-NAMES-EV R395⑤／R396①＋
//! CLICKCONFIRM-EV R399＋CTARGET-TAIL-EV R398 消费套件，2026-12-16 UNITACK-W·
//! 对局台账 R411）。
//!
//! 验收向量＝evidence/summaries/clickconfirm-ev-20261216.txt（70 断言）＋
//! evidence/summaries/ctarget-names-ev-20261216.txt 附录 A（174 断言）＋
//! evidence/summaries/ctarget-tail-ev-20261216.txt（R398 S2）。钉值机械引用
//! 探针 S1/S2/S3/S6/S11 站钉；本套件纯消费零 REA job。
//!
//! 覆盖：址锚／种族字母门／确认音路由四向量＋两支回落／战吼节流三支（正计数、
//! 负重填、返 2 清计数）＋门关／通用确认体布尔化／点击尾段四向量＋哨兵+
//! Pissed 门／彩蛋记录布局（offset/size 逐字段）／彩蛋提交臂门。

mod common;

use std::mem::{offset_of, size_of};

use war3::game_input::unit_ack as ua;

#[test]
fn t00_anchor_pins() {
    // R395⑤／R396①／R399／R398 站钉（探针 S6/S11/S1/S2/S3）
    assert_eq!(ua::FN_CONFIRM_ROUTE, 0x6f38_b940);
    assert_eq!(ua::FN_WARCRY_CONFIRM, 0x6f67_37c0);
    assert_eq!(ua::FN_COMMON_CONFIRM, 0x6f67_3640);
    assert_eq!(ua::FN_YESATTACK_CONFIRM, 0x6f67_35c0);
    assert_eq!(ua::FN_AUTOCAST_CLICK_TRUE_HOST, 0x6f67_3620);
    assert_eq!(ua::FN_PISSED_BRANCH, 0x6f67_36a0);
    assert_eq!(ua::FN_CLICK_CONFIRM_TAIL, 0x6f67_a2e0);
    assert_eq!(ua::FN_ACK_GATE, 0x6f33_d980);
    assert_eq!(ua::FN_ACK_RESET, 0x6f67_7e90);
    assert_eq!(ua::FN_ACK_GROUP, 0x6f33_bcb0);
    assert_eq!(ua::FN_ACK_PRNG, 0x6f19_9400);
    assert_eq!(ua::FN_TARGET_POINT_CACHE, 0x6f66_6d50);
    assert_eq!(ua::FN_CHEAT_CRITTER_SEND, 0x6f35_df10);
    assert_eq!(ua::FN_CHEAT_COMMIT_ARM, 0x6f35_a390);
    assert_eq!(ua::FN_BIT25_PREDICATE, 0x6f66_e310);
    assert_eq!(ua::FN_BIT26_PREDICATE, 0x6f66_ecd0);
    assert_eq!(ua::FN_FLAGS_5C_GATE, 0x6f66_ea60);
    assert_eq!(ua::FN_BORROW_DELEGATE, 0x6f35_9940);
    assert_eq!(ua::FN_CLICK_SOUND_COLUMN, 0x6f33_b410);
    // 单源引用：audio.rs 既有常量（零复制）
    assert_eq!(
        ua::FN_CONSTRUCTING_SOUND,
        war3::audio::click_wrappers::CONSTRUCTING_BUILDING
    );
    assert_eq!(
        ua::FN_CLICK_SOUND_LOOKUP,
        war3::audio::click_stations::LOOKUP
    );
    assert_eq!(ua::SITE_AUTOCAST_CLICK_LABEL, 0x6f67_362a);
    // 单源引用：订单 id／右键分派带
    assert_eq!(ua::ORDER_ATTACK_ID, 0x000d_000f);
    assert_eq!(ua::ORDER_ATTACKGROUND, 0x000d_0010);
    assert_eq!(
        ua::ORDER_ATTACK_ID,
        war3::world_runtime::unit_orders::ORDER_ATTACK
    );
    assert_eq!(ua::FN_CONFIRM_ROUTE, 0x6f38_b940);
    // 全局址锚（R398 S2 全引擎站钉）
    assert_eq!(ua::WARCRY_THROTTLE_ADDR, 0x6fb6_a018);
    assert_eq!(ua::PRNG_SOURCE_ADDR, 0x6fbe_610c);
    assert_eq!(ua::PISSED_COUNTER_ADDR, 0x6fbe_c284);
    assert_eq!(ua::CLICK_COUNTER_ADDR, 0x6fbe_c288);
    assert_eq!(ua::CLICK_SENTINEL_A_ADDR, 0x6fb6_9e70);
    assert_eq!(ua::CLICK_SENTINEL_B_ADDR, 0x6fb6_9e74);
    // 常量
    assert_eq!(ua::CLICK_COMBO_THRESHOLD, 42);
    assert_eq!(ua::PISSED_THRESHOLD, 3);
    assert_eq!(ua::CHEAT_CRITTER_VT, 0x6f98_6ecc);
    assert_eq!(ua::CHEAT_CRITTER_COMMAND_CODE, 0x000a_0021);
    assert_eq!(ua::CHEAT_CRITTER_SUBCODE, 0x21);
    assert_eq!(ua::CHEAT_CRITTER_PAYLOAD_KIND, 2);
    // CUnit 偏移/位
    assert_eq!(ua::CUNIT_RACE_OFF, 0x30);
    assert_eq!(ua::CUNIT_FLAGS_5C_OFF, 0x5c);
    assert_eq!(ua::CUNIT_FLAGS_BIT16, 0x1_0000);
    assert_eq!(ua::CUNIT_FLAGS_BIT19, 0x8_0000);
    assert_eq!(ua::CUNIT_FLAGS_BIT25, 0x200_0000);
    assert_eq!(ua::CUNIT_FLAGS_BIT26, 0x400_0000);
    assert_eq!(ua::CUNIT_FLAGS_BIT27, 0x800_0000);
    // ack 后缀（0x6fb696b4 前六项）
    assert_eq!(ua::ack_suffix::WHAT, 0);
    assert_eq!(ua::ack_suffix::PISSED, 1);
    assert_eq!(ua::ack_suffix::YES, 2);
    assert_eq!(ua::ack_suffix::YES_ATTACK, 3);
    assert_eq!(ua::ack_suffix::READY, 4);
    assert_eq!(ua::ack_suffix::WARCRY, 5);
}

#[test]
fn t01_race_letter_gate() {
    // (dword >> 0x18) - 0x41 <= 0x19（'A'..'Z'）
    for ch in b'A'..=b'Z' {
        assert!(
            ua::race_letter_gate((ch as u32) << 24),
            "race byte 0x{ch:02x} 应过门"
        );
    }
    assert!(!ua::race_letter_gate(0));
    assert!(!ua::race_letter_gate(0x40u32 << 24), "@ 不过");
    assert!(!ua::race_letter_gate(0x5bu32 << 24), "[ 不过");
    assert!(!ua::race_letter_gate(0xffu32 << 24));
    // 低 24 位不参与
    assert!(ua::race_letter_gate(0x41ff_ffff));
}

#[test]
fn t02_confirm_route_four_vectors() {
    let race_h = 0x48u32 << 24; // 'H'

    // 向量一：attack→Warcry 受理停链
    let (mut w, mut a, mut y) = (0u32, 0u32, 0u32);
    let r = ua::confirm_route(
        ua::ORDER_ATTACK_ID,
        true,
        race_h,
        || {
            w += 1;
            1
        },
        || {
            a += 1;
            1
        },
        || {
            y += 1;
            1
        },
    );
    assert_eq!(r.arm, ua::ConfirmArm::Warcry);
    assert_eq!(r.value, 1);
    assert!(r.warcry_called && !r.autocast_called);
    assert_eq!((w, a, y), (1, 0, 0), "Warcry 受理停链");

    // 向量二：Warcry 返 0 → YesAttack 确认体受理停链（R415 勘误归名）
    let (mut w, mut a, mut y) = (0u32, 0u32, 0u32);
    let r = ua::confirm_route(
        ua::ORDER_ATTACK_ID,
        true,
        race_h,
        || {
            w += 1;
            0
        },
        || {
            a += 1;
            5
        },
        || {
            y += 1;
            1
        },
    );
    assert_eq!(r.arm, ua::ConfirmArm::YesAttack);
    assert_eq!(r.value, 5);
    assert!(r.warcry_called && r.autocast_called);
    assert_eq!((w, a, y), (1, 1, 0));

    // attackground 同特判集
    let (mut w, mut a, mut y) = (0u32, 0u32, 0u32);
    let r = ua::confirm_route(
        ua::ORDER_ATTACKGROUND,
        true,
        race_h,
        || {
            w += 1;
            1
        },
        || {
            a += 1;
            1
        },
        || {
            y += 1;
            1
        },
    );
    assert_eq!(r.arm, ua::ConfirmArm::Warcry);
    assert_eq!((w, a, y), (1, 0, 0));

    // 向量三：Warcry 0 → AutoCast 0 → Yes
    let (mut w, mut a, mut y) = (0u32, 0u32, 0u32);
    let r = ua::confirm_route(
        ua::ORDER_ATTACK_ID,
        true,
        race_h,
        || {
            w += 1;
            0
        },
        || {
            a += 1;
            0
        },
        || {
            y += 1;
            7
        },
    );
    assert_eq!(r.arm, ua::ConfirmArm::Yes);
    assert_eq!(r.value, 7);
    assert!(r.warcry_called && r.autocast_called);
    assert_eq!((w, a, y), (1, 1, 1));

    // 向量四：他订单（move 0xd0012）→ 直走 Yes
    let (mut w, mut a, mut y) = (0u32, 0u32, 0u32);
    let r = ua::confirm_route(
        0xd0012,
        true,
        race_h,
        || {
            w += 1;
            1
        },
        || {
            a += 1;
            1
        },
        || {
            y += 1;
            3
        },
    );
    assert_eq!(r.arm, ua::ConfirmArm::Yes);
    assert_eq!(r.value, 3);
    assert!(!r.warcry_called && !r.autocast_called);
    assert_eq!((w, a, y), (0, 0, 1));

    // 附：attack 但种族字母门不过 → 跳过 Warcry 直走 AutoCast
    let (mut w, mut a, mut y) = (0u32, 0u32, 0u32);
    let r = ua::confirm_route(
        ua::ORDER_ATTACK_ID,
        true,
        0x0011_0000, // 顶字节 0x11 不过
        || {
            w += 1;
            1
        },
        || {
            a += 1;
            1
        },
        || {
            y += 1;
            1
        },
    );
    assert_eq!(r.arm, ua::ConfirmArm::YesAttack);
    assert!(!r.warcry_called && r.autocast_called);
    assert_eq!((w, a, y), (0, 1, 0), "ja 0x6f38b9eb 跳过 Warcry");

    // 附：attack 但对象空 → 直走 Yes
    let (mut w, mut a, mut y) = (0u32, 0u32, 0u32);
    let r = ua::confirm_route(
        ua::ORDER_ATTACK_ID,
        false,
        race_h,
        || {
            w += 1;
            1
        },
        || {
            a += 1;
            1
        },
        || {
            y += 1;
            1
        },
    );
    assert_eq!(r.arm, ua::ConfirmArm::Yes);
    assert!(!r.warcry_called && !r.autocast_called);
    assert_eq!((w, a, y), (0, 0, 1), "对象空→je 0x6f38b9f4 直走 Yes");
}

#[test]
fn t03_warcry_throttle_branches() {
    use ua::{ack_suffix, AckCall, ClickSession};

    // 计数正：dec 后 ≥0 → 返 0，不重填不呼音（R396① 0x6f6737e3..7f1）
    let mut session = ClickSession {
        pissed_counter: 9,
        click_counter: 0,
        sentinel_a: 1,
        sentinel_b: 2,
    };
    let mut throttle = 5i32;
    let mut prng_called = 0;
    let mut ack_called = 0;
    let r = ua::warcry_confirm(
        &mut session,
        true,
        &mut throttle,
        || {
            prng_called += 1;
            0x4000_0000
        },
        || {
            assert!(false, "计数正不应取点");
            [0.0; 3]
        },
        |_c: AckCall| {
            ack_called += 1;
            0
        },
    );
    assert_eq!(r, 0);
    assert_eq!(throttle, 4, "dec 一次");
    assert_eq!(prng_called, 0, "不重填");
    assert_eq!(ack_called, 0, "不呼音组");
    // 复位原语已跑（四写站）
    assert_eq!(session, ClickSession::reset_state());

    // 负重填：throttle=-1→dec=-2<0→js 重填 high32(5p)+4
    let mut throttle = -1i32;
    let mut prng_called = 0;
    let mut ack_calls: Vec<AckCall> = Vec::new();
    let r = ua::warcry_confirm(
        &mut session,
        true,
        &mut throttle,
        || {
            prng_called += 1;
            0x4000_0000
        },
        || [1.5, 2.5, 3.5],
        |c| {
            ack_calls.push(c);
            0
        },
    );
    // high32(5*0x40000000) = high32(0x1_4000_0000) = 1 → 1+4=5
    assert_eq!(throttle, 5, "重填 high32(5p)+4");
    assert_eq!(prng_called, 1);
    assert_eq!(ack_calls.len(), 1);
    assert_eq!(ack_calls[0].suffix, ack_suffix::WARCRY, "后缀 5");
    assert_eq!(ack_calls[0].point, [1.5, 2.5, 3.5]);
    assert_eq!(ack_calls[0].arg_a, 0);
    assert_eq!(ack_calls[0].arg_b, 0x10);
    assert_eq!(ack_calls[0].arg_c, 0);
    // bcb0 返 0 → setne → 1
    assert_eq!(r, 1);

    // 负重填公式多点对拍（unicorn 八值实证：0→4, 1→4, 0x40000000→5,
    // 0x7fffffff→6, 0x80000000→6, 0xffffffff→8, 0xcccccccd→8, 0x66666667→6）
    for (p, exp) in [
        (0u32, 4i32),
        (1, 4),
        (0x4000_0000, 5),
        (0x7fff_ffff, 6),
        (0x8000_0000, 6),
        (0xffff_ffff, 8),
        (0xcccc_cccd, 8),
        (0x6666_6667, 6),
    ] {
        let mut throttle = -1i32;
        let _ = ua::warcry_confirm(&mut session, true, &mut throttle, || p, || [0.0; 3], |_| 1);
        assert_eq!(throttle, exp, "prng=0x{p:08x}");
    }

    // 返 2 清计数（cmove ecx,eax @0x6f673848；setne → 1）
    let mut throttle = -1i32;
    let r = ua::warcry_confirm(&mut session, true, &mut throttle, || 0, || [0.0; 3], |_| 2);
    assert_eq!(throttle, 0, "返 2 清计数");
    assert_eq!(r, 1, "setne(2) = 1");

    // 返 1 → 返 0（setne(1)=0）
    let mut throttle = -1i32;
    let r = ua::warcry_confirm(&mut session, true, &mut throttle, || 0, || [0.0; 3], |_| 1);
    assert_eq!(r, 0);

    // 返 3 → 返 1
    let mut throttle = -1i32;
    let r = ua::warcry_confirm(&mut session, true, &mut throttle, || 0, || [0.0; 3], |_| 3);
    assert_eq!(r, 1);
    assert_eq!(throttle, 4, "返 3 不清计数");

    // 门关（FUN_6f33d980 返零）→ 返 1 且计数/PRNG/音组零触（复位仍跑）
    let mut session = ClickSession {
        pissed_counter: 7,
        click_counter: 7,
        sentinel_a: 3,
        sentinel_b: 4,
    };
    let mut throttle = 2i32;
    let (mut t_prng, mut t_point, mut t_ack) = (0u32, 0u32, 0u32);
    let r = ua::warcry_confirm(
        &mut session,
        false,
        &mut throttle,
        || {
            t_prng += 1;
            0
        },
        || {
            t_point += 1;
            [0.0; 3]
        },
        |_| {
            t_ack += 1;
            0
        },
    );
    assert_eq!(r, 1);
    assert_eq!(throttle, 2, "门关不动计数");
    assert_eq!((t_prng, t_point, t_ack), (0, 0, 0));
    assert_eq!(session, ClickSession::reset_state(), "复位先于门");
}

#[test]
fn t04_common_confirm_booleanization() {
    use ua::{ack_suffix, AckCall, ClickSession};

    // 字节级 dec/neg/sbb/neg @0x6f673687 = (r != 1)；r=1→0，其余→1
    for (r, exp) in [(0i32, 1i32), (1, 0), (2, 1), (3, 1), (-1, 1)] {
        let mut session = ClickSession::reset_state();
        let mut calls: Vec<AckCall> = Vec::new();
        let got = ua::common_confirm(
            &mut session,
            true,
            || [4.0, 5.0, 6.0],
            |c| {
                calls.push(c);
                r
            },
        );
        assert_eq!(got, exp, "bcb0 返 {r}");
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].suffix, ack_suffix::YES, "后缀 2=Yes");
        assert_eq!(calls[0].point, [4.0, 5.0, 6.0]);
        assert_eq!((calls[0].arg_a, calls[0].arg_b, calls[0].arg_c), (0, 0, 0));
    }

    // 门关→返 1，零音组调用（复位仍跑）
    let mut session = ClickSession {
        pissed_counter: 1,
        click_counter: 1,
        sentinel_a: 9,
        sentinel_b: 9,
    };
    let (mut c_point, mut c_ack) = (0u32, 0u32);
    let got = ua::common_confirm(
        &mut session,
        false,
        || {
            c_point += 1;
            [0.0; 3]
        },
        |_| {
            c_ack += 1;
            1
        },
    );
    assert_eq!(got, 1);
    assert_eq!((c_point, c_ack), (0, 0));
    assert_eq!(session, ClickSession::reset_state());
}

#[test]
fn t05_click_tail_four_vectors() {
    use ua::{ClickSession, ClickTailBranch, ClickTailInput};

    // 向量一：bit25（+bit16 基旗）→ ConstructingBuilding 反馈臂；main 支：
    // 复位+哨兵→借出臂→bit25→建造中→ret（slot103 不调）
    let mut session = ClickSession::reset_state();
    let mut pissed_called = 0;
    let out = ua::click_confirm_tail(
        ClickTailInput {
            flags_5c: ua::CUNIT_FLAGS_BIT16 | ua::CUNIT_FLAGS_BIT25,
            handle_a: 0x11,
            handle_b: 0x22,
            same_object_gate: true,
            predicate_esi: true,
            chain_nonzero: false,
        },
        &mut session,
        |_s| pissed_called += 1,
    );
    assert_eq!(out.branch, ClickTailBranch::Main);
    assert!(out.reset_called, "sentinel 未命中→复位");
    assert!(out.sentinel_written);
    assert!(out.borrow_arm_called);
    assert!(out.constructing_building, "bit25→ConstructingBuilding");
    assert!(!out.cheat_critter);
    assert!(!out.pissed_called);
    assert!(!out.column_click);
    assert!(!out.slot103_called, "建造中臂 ret 直出（0x6f67a716）");
    assert_eq!(pissed_called, 0);
    assert_eq!(session.sentinel_a, 0x11);
    assert_eq!(session.sentinel_b, 0x22);

    // bit26 同臂（同构仅位异）；需 bit16 基旗∧bit7 清（位基门三级）
    let mut session = ClickSession::reset_state();
    let out = ua::click_confirm_tail(
        ClickTailInput {
            flags_5c: ua::CUNIT_FLAGS_BIT16 | ua::CUNIT_FLAGS_BIT26,
            handle_a: 1,
            handle_b: 2,
            same_object_gate: true,
            predicate_esi: true,
            chain_nonzero: false,
        },
        &mut session,
        |_| {},
    );
    assert!(out.constructing_building, "bit26→ConstructingBuilding");

    // 向量二：bit19 计数到 42 → 彩蛋发送体（41→42）
    let mut session = ClickSession {
        pissed_counter: 0,
        click_counter: 41,
        sentinel_a: 0xabc,
        sentinel_b: 0xdef,
    };
    let out = ua::click_confirm_tail(
        ClickTailInput {
            flags_5c: ua::CUNIT_FLAGS_BIT19,
            handle_a: 0xabc,
            handle_b: 0xdef,
            same_object_gate: true,
            predicate_esi: false,
            chain_nonzero: false,
        },
        &mut session,
        |_| {},
    );
    assert_eq!(out.branch, ClickTailBranch::Main);
    assert_eq!(session.click_counter, 42, "++→42");
    assert!(out.cheat_critter, ">=0x2a 触发彩蛋");
    let rec = out.cheat_record.expect("彩蛋记录");
    assert_eq!(rec.zero_04, 0, "记录 +4=0");
    assert_eq!(rec.command_code, ua::CHEAT_CRITTER_COMMAND_CODE);
    assert_eq!(rec.vt, ua::CHEAT_CRITTER_VT);
    assert_eq!(rec.handle_a, 0xabc);
    assert_eq!(rec.handle_b, 0xdef);
    // 计数 40→41 不触发
    let mut session = ClickSession {
        pissed_counter: 0,
        click_counter: 40,
        sentinel_a: 1,
        sentinel_b: 2,
    };
    let out = ua::click_confirm_tail(
        ClickTailInput {
            flags_5c: ua::CUNIT_FLAGS_BIT19,
            handle_a: 1,
            handle_b: 2,
            same_object_gate: true,
            predicate_esi: false,
            chain_nonzero: false,
        },
        &mut session,
        |_| {},
    );
    assert_eq!(session.click_counter, 41);
    assert!(!out.cheat_critter, "41 未到阈值");
    assert!(out.cheat_record.is_none());
    assert!(out.slot103_called, "无彩蛋无 Pissed 时走 slot103");

    // 向量三：副支（无旗 esi==0∧!bit19）→ 复位 + 列点击音
    let mut session = ClickSession {
        pissed_counter: 2,
        click_counter: 41,
        sentinel_a: 5,
        sentinel_b: 6,
    };
    let out = ua::click_confirm_tail(
        ClickTailInput {
            flags_5c: 0,
            handle_a: 5,
            handle_b: 6,
            same_object_gate: true,
            predicate_esi: false,
            chain_nonzero: false,
        },
        &mut session,
        |_| {},
    );
    assert_eq!(out.branch, ClickTailBranch::Secondary);
    assert!(out.reset_called, "副支先复位（0x6f67a6fc）");
    assert!(!out.sentinel_written, "副支不写哨兵");
    assert!(out.column_click, "副支 FUN_6f33b410 列点击音");
    assert!(!out.borrow_arm_called);
    assert!(!out.constructing_building && !out.cheat_critter && !out.pissed_called);
    assert!(!out.slot103_called, "副支 ret 0x14 @0x6f67a70c");
    assert_eq!(session, ClickSession::reset_state());

    // 向量四：无旗零反馈（esi!=0 → 主支 0x6f67a64d；flags=0 无 bit25/26/19）→
    // 仅 slot103 尾调；无 ConstructingBuilding／彩蛋／点击音
    let mut session = ClickSession::reset_state();
    let out = ua::click_confirm_tail(
        ClickTailInput {
            flags_5c: 0,
            handle_a: 7,
            handle_b: 8,
            same_object_gate: true,
            predicate_esi: true,
            chain_nonzero: false,
        },
        &mut session,
        |_| {},
    );
    assert_eq!(out.branch, ClickTailBranch::Main);
    assert!(out.reset_called && out.sentinel_written && out.borrow_arm_called);
    assert!(!out.constructing_building);
    assert!(!out.cheat_critter);
    assert!(!out.column_click);
    assert!(out.pissed_called == false);
    assert!(out.slot103_called, "主支无反馈旗→slot103 尾调");
}

#[test]
fn t06_click_tail_sentinel_and_pissed() {
    use ua::{ClickSession, ClickTailBranch, ClickTailInput};
    let base = ClickTailInput {
        flags_5c: 0,
        handle_a: 0x10,
        handle_b: 0x20,
        same_object_gate: true,
        predicate_esi: true,
        chain_nonzero: false,
    };

    // 哨兵命中（同对象）→ 跳过复位与哨兵写
    let mut session = ClickSession {
        pissed_counter: 0,
        click_counter: 0,
        sentinel_a: 0x10,
        sentinel_b: 0x20,
    };
    let out = ua::click_confirm_tail(base, &mut session, |_| {});
    assert_eq!(out.branch, ClickTailBranch::Main);
    assert!(!out.reset_called, "同对象哨兵命中跳过复位");
    assert!(!out.sentinel_written);
    assert!(out.borrow_arm_called);
    assert!(out.slot103_called);

    // same_object_gate=false → 即使哨兵值相同也复位
    let mut session = ClickSession {
        pissed_counter: 0,
        click_counter: 0,
        sentinel_a: 0x10,
        sentinel_b: 0x20,
    };
    let mut inp = base;
    inp.same_object_gate = false;
    let out = ua::click_confirm_tail(inp, &mut session, |_| {});
    assert!(out.reset_called, "[ebp-0x14]==0→复位");
    assert!(out.sentinel_written);
    assert_eq!(session.sentinel_a, 0x10);

    // Pissed 门：counter=3→调 Pissed 支；其后仍≥3→跳 slot103（0x6f67a6d2 jae）
    let mut session = ClickSession {
        pissed_counter: 3,
        click_counter: 0,
        sentinel_a: 0x10,
        sentinel_b: 0x20,
    };
    let mut called = 0;
    let out = ua::click_confirm_tail(base, &mut session, |s| {
        called += 1;
        s.pissed_counter = 5; // 模拟 Pissed 支返非 -1/3 计数自增
    });
    assert_eq!(called, 1);
    assert!(out.pissed_called);
    assert!(!out.slot103_called, "Pissed 后仍≥3→ret @0x6f67a71c");

    // Pissed 后计数清零（<3）→ 继续 slot103
    let mut session = ClickSession {
        pissed_counter: 3,
        click_counter: 0,
        sentinel_a: 0x10,
        sentinel_b: 0x20,
    };
    let out = ua::click_confirm_tail(base, &mut session, |s| s.pissed_counter = 0);
    assert!(out.pissed_called);
    assert!(out.slot103_called, "Pissed 后 <3→slot103");

    // counter=2<3→不调 Pissed
    let mut session = ClickSession {
        pissed_counter: 2,
        click_counter: 0,
        sentinel_a: 0x10,
        sentinel_b: 0x20,
    };
    let mut called = 0;
    let out = ua::click_confirm_tail(base, &mut session, |_| called += 1);
    assert_eq!(called, 0);
    assert!(!out.pissed_called);
    assert!(out.slot103_called);
}

#[test]
fn t07_cheat_record_layout() {
    // FUN_6f35df10 栈记录逐字段（R399 S3：+8=0xa0021 @0x6f35df43／+0x10=2
    // @0x6f35df51／word+0x14=0x21 @0x6f35df55／vt 0x6f986ecc @0x6f35df5e／
    // +0x18/+0x1c=[unit+0xc/0x10] @0x6f35df62/68）
    assert_eq!(offset_of!(ua::CheatCritterRecord, vt), 0x00);
    assert_eq!(offset_of!(ua::CheatCritterRecord, zero_04), 0x04);
    assert_eq!(offset_of!(ua::CheatCritterRecord, command_code), 0x08);
    assert_eq!(offset_of!(ua::CheatCritterRecord, zero_0c), 0x0c);
    assert_eq!(offset_of!(ua::CheatCritterRecord, payload_kind), 0x10);
    assert_eq!(offset_of!(ua::CheatCritterRecord, subcode), 0x14);
    assert_eq!(offset_of!(ua::CheatCritterRecord, handle_a), 0x18);
    assert_eq!(offset_of!(ua::CheatCritterRecord, handle_b), 0x1c);
    assert_eq!(size_of::<ua::CheatCritterRecord>(), 32);

    // for_unit 字段值
    let rec = ua::CheatCritterRecord::for_unit(0x1122_3344, 0x5566_7788);
    assert_eq!(rec.vt, 0x6f98_6ecc);
    assert_eq!(rec.zero_04, 0);
    assert_eq!(rec.command_code, 0x000a_0021);
    assert_eq!(rec.zero_0c, 0);
    assert_eq!(rec.payload_kind, 2);
    assert_eq!(rec.subcode, 0x21);
    assert_eq!(rec.handle_a, 0x1122_3344);
    assert_eq!(rec.handle_b, 0x5566_7788);
    // 原始字节序（引擎栈记录 +0x00..+0x20）
    let mut raw: Vec<u8> = Vec::new();
    raw.extend_from_slice(&rec.vt.to_le_bytes());
    raw.extend_from_slice(&rec.zero_04.to_le_bytes());
    raw.extend_from_slice(&rec.command_code.to_le_bytes());
    raw.extend_from_slice(&rec.zero_0c.to_le_bytes());
    raw.extend_from_slice(&rec.payload_kind.to_le_bytes());
    raw.extend_from_slice(&rec.subcode.to_le_bytes());
    raw.extend_from_slice(&[0u8; 2]); // +0x16..+0x18 对齐填充（word 后接 u32）
    raw.extend_from_slice(&rec.handle_a.to_le_bytes());
    raw.extend_from_slice(&rec.handle_b.to_le_bytes());
    assert_eq!(raw.len(), 32);
    assert_eq!(&raw[0x08..0x0c], &0x000a_0021u32.to_le_bytes());
    assert_eq!(&raw[0x14..0x16], &0x21u16.to_le_bytes());
    assert_eq!(&raw[0x18..0x1c], &0x1122_3344u32.to_le_bytes());
    assert_eq!(&raw[0x1c..0x20], &0x5566_7788u32.to_le_bytes());
}

#[test]
fn t08_cheat_critter_send_gate() {
    // ecx==0 门（0x6f35df35 test ecx,ecx; je 0x6f35df7d）：零对象零记录零提交
    let mut committed: Vec<ua::CheatCritterRecord> = Vec::new();
    let none = ua::cheat_critter_send(false, 1, 2, |r| committed.push(*r));
    assert!(none.is_none());
    assert!(committed.is_empty());

    // ecx!=0：建记录并交 FUN_6f35a390 提交臂
    let some = ua::cheat_critter_send(true, 0xaa, 0xbb, |r| committed.push(*r));
    let rec = some.expect("记录");
    assert_eq!(committed.len(), 1);
    assert_eq!(committed[0], rec);
    assert_eq!(rec.handle_a, 0xaa);
    assert_eq!(rec.handle_b, 0xbb);
}

#[test]
fn t09_flags_5c_gate_and_predicates() {
    // FUN_6f66ea60 位基门（ret 4）：bit16 基旗→arg≠0 时 byte0 bit7→bit27 精化
    let bit16 = ua::CUNIT_FLAGS_BIT16;
    assert!(!ua::flags5c_gate(0, 1), "无 bit16→0");
    assert!(ua::flags5c_gate(bit16, 1), "bit16 且 bit7 清→1");
    assert!(ua::flags5c_gate(bit16, 0), "arg=0 且 bit16→1");
    assert!(
        !ua::flags5c_gate(bit16 | ua::CUNIT_FLAGS_BIT7, 1),
        "bit16+bit7 且无 bit27→0"
    );
    assert!(
        ua::flags5c_gate(bit16 | ua::CUNIT_FLAGS_BIT7 | ua::CUNIT_FLAGS_BIT27, 1),
        "bit27 精化→1"
    );

    // FUN_6f66e310 / FUN_6f66ecd0：前门 gate(unit,1) ∧ 对应位
    let mut flags = bit16;
    assert!(!ua::bit25_predicate(flags));
    assert!(!ua::bit26_predicate(flags));
    flags |= ua::CUNIT_FLAGS_BIT25;
    assert!(ua::bit25_predicate(flags));
    assert!(!ua::bit26_predicate(flags));
    flags |= ua::CUNIT_FLAGS_BIT26;
    assert!(ua::bit26_predicate(flags));
    // bit16 缺→两谓词皆假（即使位25/26 置）
    assert!(!ua::bit25_predicate(ua::CUNIT_FLAGS_BIT25));
    assert!(!ua::bit26_predicate(ua::CUNIT_FLAGS_BIT26));
    // bit7 置且 bit27 清→gate(unit,1)=0→谓词假
    assert!(!ua::bit25_predicate(
        ua::CUNIT_FLAGS_BIT25 | ua::CUNIT_FLAGS_BIT7
    ));
}

// ─────────────────────────
// R418 增补（BATTLE-ORDREAL-EV R415 ⑤⑥＋R417 消费·BATTLE-PWIRE-W）
// ─────────────────────────

use std::path::Path;

use war3::pe::PeImage;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// testdata 语料缺席（两机分布）→ 字节门整段跳过（R414 t04 同口径）。
fn game_dll() -> Option<Vec<u8>> {
    let path = Path::new(INSTALL).join("Game.dll");
    if !path.exists() {
        return None;
    }
    let data = std::fs::read(&path).expect("读 Game.dll");
    assert_eq!(common::sha256(&data), {
        let mut h = [0u8; 32];
        for (i, b) in GAME_DLL_SHA256.as_bytes().chunks(2).enumerate() {
            h[i] = u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16).unwrap();
        }
        h
    });
    Some(data)
}

fn bytes_at<'a>(img: &'a PeImage, va: u32, n: usize) -> &'a [u8] {
    let rva = img
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("VA {va:#010x} 不在镜像"));
    img.read(rva, n)
        .unwrap_or_else(|| panic!("读 {va:#010x}×{n} 失败"))
}

#[test]
fn t10_ack_fold_and_outcome_domain() {
    // 折叠器映射（R415 定谳⑤c：`sub ecx,0/dec/sub 2` 四站）
    assert_eq!(ua::ack_fold(0), 0);
    assert_eq!(ua::ack_fold(1), 1);
    assert_eq!(ua::ack_fold(3), 2);
    assert_eq!(ua::ack_fold(2), 4);
    assert_eq!(ua::ack_fold(4), 4);
    assert_eq!(ua::ack_fold(7), 4);
    assert_eq!(ua::ack_fold(-1), 4);

    // 返值域终表 {0=门拒,1=负缓存,2=播放成功,3=缺音,4=环境面拒}
    assert_eq!(
        ua::AckOutcome::from_code(0),
        Some(ua::AckOutcome::GateRefused)
    );
    assert_eq!(
        ua::AckOutcome::from_code(1),
        Some(ua::AckOutcome::NegativeCached)
    );
    assert_eq!(ua::AckOutcome::from_code(2), Some(ua::AckOutcome::Played));
    assert_eq!(
        ua::AckOutcome::from_code(3),
        Some(ua::AckOutcome::LabelMissing)
    );
    assert_eq!(
        ua::AckOutcome::from_code(4),
        Some(ua::AckOutcome::EnvRejected)
    );
    // Pissed 支 −1＝返值域外防御死值（域无 −1·保守判断）
    assert_eq!(ua::AckOutcome::from_code(-1), None);

    // 字节门：折叠器 34B 全形（R415 字节钉）——语料缺席跳过
    let Some(data) = game_dll() else {
        return;
    };
    let img = PeImage::parse(&data).expect("Game.dll PE 解析");
    assert_eq!(
        hex(bytes_at(&img, ua::FN_ACK_FOLD, 34)),
        "83e900741a49741183e9027406b804000000c3b802000000c3b801000000c333c0c3"
    );
}

#[test]
fn t11_ack_throttle_table_250ms() {
    // 门内表锚（R415 定谳⑤d）
    assert_eq!(ua::FN_ACK_FOLD, 0x6f33_dea0);
    assert_eq!(ua::FN_GETTICKCOUNT_THUNK, 0x6f15_4d30);
    assert_eq!(ua::ACK_GATE_TABLE_BASE_ADDR, 0x6fbe_5ef4);
    assert_eq!(ua::ACK_GATE_TABLE_MASK_ADDR, 0x6fbe_5efc);
    assert_eq!(ua::ACK_GATE_CONTAINER_ADDR, 0x6fbe_5ed8);
    assert_eq!(ua::FN_ACK_THROTTLE_REGISTER, 0x6f33_5ae0);
    assert_eq!(ua::FN_ACK_THROTTLE_GETORADD, 0x6f32_d8d0);
    assert_eq!(ua::FN_ACK_THROTTLE_REMOVE, 0x6f33_c290);
    assert_eq!(ua::FN_ACK_THROTTLE_HOST, 0x6f33_ddd0);
    assert_eq!(ua::FN_ACK_CLEANUP_HOST, 0x6f65_c480);
    assert_eq!(ua::FN_ROTATE_INCREMENT, 0x6f66_b440);
    assert_eq!(ua::THROTTLE_WINDOW_TICKS, 0xfa, "250ms 窗");

    // 门语义：键未命中→门开；tick≤截止→门关；tick>截止→门开
    let mut t = ua::AckThrottleTable::new();
    assert!(t.gate_open(7, 1000), "未命中→门开");
    assert_eq!(t.deadline(7), None);
    t.register(7, 1000);
    assert_eq!(t.deadline(7), Some(1250), "now+0xfa 截止");
    assert!(!t.gate_open(7, 1250), "tick==截止→门关（返 1）");
    assert!(!t.gate_open(7, 1001), "窗内→门关");
    assert!(t.gate_open(7, 1251), "tick>截止→门开（返 0）");
    assert!(t.gate_open(8, 1000), "他键不受影响");

    // 撤销体：命中摘除；未命中 false
    assert!(t.remove(7));
    assert_eq!(t.deadline(7), None);
    assert!(t.gate_open(7, 1000), "撤节点→门开");
    assert!(!t.remove(7), "未命中撤销=false");

    // 环绕加法（GetTickCount 环绕语义）＋GetOrAdd 命中复用
    t.register(9, u32::MAX - 4);
    assert_eq!(t.deadline(9), Some(245), "wrapping now+0xfa");
    t.register(9, 0);
    assert_eq!(t.deadline(9), Some(0xfa));
}

#[test]
fn t12_yesattack_errata_byte_gates() {
    // R415 勘误⑥②：FUN_6f6735c0=YesAttack 确认体；AutoCastButtonClick
    // 真宿主=FUN_6f673620（站 0x6f67362a∈该体）。语料缺席跳过字节门。
    let Some(data) = game_dll() else {
        return;
    };
    let img = PeImage::parse(&data).expect("Game.dll PE 解析");
    // mov edx,3 @0x6f6735fa（YesAttack 后缀 3·R415 站钉）
    assert_eq!(
        bytes_at(&img, 0x6f67_35fa, 5),
        &[0xba, 0x03, 0x00, 0x00, 0x00]
    );
    // FUN_6f673620 体 21B：首指令 call FUN_6f677e90（E8 复位）
    let body = bytes_at(&img, ua::FN_AUTOCAST_CLICK_TRUE_HOST, 21);
    assert_eq!(body[0], 0xE8, "首指令=复位 call");
    // 体内 mov ecx,0x6fa4cf58（B9 算子·imm32 机械扫描）
    let found = body
        .windows(5)
        .any(|w| w[0] == 0xB9 && u32::from_le_bytes([w[1], w[2], w[3], w[4]]) == 0x6fa4_cf58);
    assert!(found, "体内应有 mov ecx,0x6fa4cf58");
    // 静态站 0x6f67362a∈FUN_6f673620 体内且 E8 靶=FUN_6f33bc20（LOOKUP 单源）
    assert!(
        ua::SITE_AUTOCAST_CLICK_LABEL > ua::FN_AUTOCAST_CLICK_TRUE_HOST
            && ua::SITE_AUTOCAST_CLICK_LABEL < ua::FN_AUTOCAST_CLICK_TRUE_HOST + 21,
        "站 0x6f67362a 落真宿主 21B 窗内"
    );
    let site = bytes_at(&img, ua::SITE_AUTOCAST_CLICK_LABEL, 5);
    assert_eq!(site[0], 0xE8, "站首字节=E8");
    let rel = i32::from_le_bytes([site[1], site[2], site[3], site[4]]);
    let target = ua::SITE_AUTOCAST_CLICK_LABEL
        .wrapping_add(5)
        .wrapping_add(rel as u32);
    assert_eq!(target, ua::FN_CLICK_SOUND_LOOKUP, "站靶=FUN_6f33bc20");
}

#[test]
fn t13_named_flags_and_rotate() {
    // R417 五位业务名终表（e0318 增补节位表补条）
    assert_eq!(
        ua::FLAGS_5C_NAMED_BITS,
        [
            (0x1_0000, "morph 形态写入旗"),
            (0x8_0000, "42 击彩蛋资格旗"),
            (0x200_0000, "建造中反馈旗 A"),
            (0x400_0000, "建造中反馈旗 B"),
            (0x800_0000, "slot60 位基门末判"),
        ]
    );
    assert_eq!(ua::CUNIT_FLAGS_BIT7, 0x80);

    // 轮转计数自增原语（FUN_6f66b440＝inc [0x6fbec284]）
    let mut s = ua::ClickSession::reset_state();
    assert_eq!(s.pissed_counter, 0);
    s.rotate();
    s.rotate();
    assert_eq!(s.pissed_counter, 2, "rotate=inc");
    assert_eq!(s.click_counter, 0, "rotate 不动连击计数");
}
