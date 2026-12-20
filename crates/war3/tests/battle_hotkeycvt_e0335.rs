//! BATTLE-HOTKEYCVT-W 定向套件（E-0335 增补 HOTKEYTRIG-EV R603 消费，
//! 2026-12-20——热键字符→按钮触发码换算链模型层锚面＋行为对拍）。
//!
//! 验收入口＝探针 `evidence/parsers/probe_e0335_hotkeytrig_ev.py` 98/98
//! 同哈希 `eb9b9c3a…d7c91cd`＋摘要 `evidence/summaries/e0335-hotkeytrig-ev.txt`
//! 钉值作期望（本套件期望值独立转录自探针 PIN／摘要／e0335 档原文，非引用
//! 产品常量，防产品侧转录漂移同源自我对拍）。模型承载面＝
//! [`war3::game_input::hotkey_convert`]（纯消费零新取证零 War3.exe
//! 启动/attach 零运行期探针零视觉判读）。

use std::collections::BTreeMap;

use war3::game_input::ctrlgroup::{route_ctrl_key, CtrlKeyRoute, BYTE_TABLE, JUMP_TABLE};
use war3::game_input::hotkey_convert::{
    convert_head_route, convert_tail_route, hotkey_scan_12slots, order_id_chain_route,
    scan_outputs, slot3_arm_for_code, subdispatch_route, AbilityCodeRead, AbilityCodeReadMem,
    ConvertArm, ConvertGateInputs, OrderChainOutcome, RecMemExt, RecModelExt, ScanArm, ScanOutputs,
    SubDispatchRoute, CLONE_VT_TRIPLE, CONVERT_DISPATCH_VA, CONV_CALLERS, CSELECTMODE_VT,
    CSELECTMODE_VT11, FN_CLONE_371760, FN_CONVERT_376360, FN_SCAN_39C5B0, FN_SLOT3_ARMTBL_3756A0,
    FN_SUBDISP_3752C0, FN_THIN_34E100, FN_THIN_34E180, ORDER_CMP_SITES, ORDER_ID_TABLE_27,
    ORDER_TABLE_ADDR, SCAN_CALLERS, SENTINEL_VALUE, SLOT3_ARM_TABLE, SUB_BYTE_TABLE,
    SUB_BYTE_TABLE_ADDR, SUB_CALLERS, SUB_JUMP_TABLE, SUB_JUMP_TABLE_ADDR,
};
use war3::game_input::hotkey_load::{
    AbilityMem, AbilityModel, CommandBarModel, SlotMem, SLOT_SCAN_ORDER,
};
use war3::game_input::selection::FN_GROUP_DEFINE_UI;

// ───────── S0 身份与单源 join ─────────

/// G0 换算分派体 extent＋join 单源恒等（探针 G0 行 `conv376360＝[0x6f376360,
/// 0x6f376cf6) 2454B/746`；ctrlgroup::FN_CSELECT_EVENT_HANDLER＝selection::
/// FN_GROUP_DEFINE_UI＝0x6f376360 同体单源）。
#[test]
fn s0_identity_and_join() {
    assert_eq!(FN_CONVERT_376360, (0x6f37_6360, 2454));
    assert_eq!(CONVERT_DISPATCH_VA, 0x6f37_6360);
    assert_eq!(CONVERT_DISPATCH_VA, FN_GROUP_DEFINE_UI);
    assert_eq!(
        CONVERT_DISPATCH_VA,
        war3::game_input::ctrlgroup::FN_CSELECT_EVENT_HANDLER
    );
}

/// G0 其余五体 extent 钉值（摘要 G0 行逐 key 转录）。
#[test]
fn s1_extents() {
    // lookup39c5b0＝[0x6f39c5b0,0x6f39c71f) 367B/141
    assert_eq!(FN_SCAN_39C5B0, (0x6f39_c5b0, 367));
    // sub3752c0＝[0x6f3752c0,0x6f37568c) 972B/381
    assert_eq!(FN_SUBDISP_3752C0, (0x6f37_52c0, 972));
    // ctor371760＝[0x6f371760,0x6f37179a) 58B/17
    assert_eq!(FN_CLONE_371760, (0x6f37_1760, 58));
    // cselectmode_slot3_3756a0＝[0x6f3756a0,0x6f375808) 392B/150
    assert_eq!(FN_SLOT3_ARMTBL_3756A0, (0x6f37_56a0, 392));
    // thin34e100/34e180＝各 15B/5
    assert_eq!(FN_THIN_34E100, (0x6f34_e100, 15));
    assert_eq!(FN_THIN_34E180, (0x6f34_e180, 15));
}

// ───────── S2 站锚表（摘要/机械 dump 逐站转录） ─────────

/// G1 换算体站锚（互斥门/模态门/头三门/施令/组唤回/订单链/薄壳/尾出）。
#[test]
fn s2_convert_stations() {
    use war3::game_input::hotkey_convert::*;
    // 互斥/使能门（机械 dump：cmp [eax+0x1ac],0 @0x6f376392·jne 放行）。
    assert_eq!(SITE_MUTEX_GATE, 0x6f37_6392);
    assert_eq!(SITE_MUTEX_JNE, 0x6f37_6399);
    // 模态门 FUN_6f0576f0(2)/(1) 调站。
    assert_eq!(SITE_MODAL2_CALL, 0x6f37_63c3);
    assert_eq!(SITE_MODAL1_CALL, 0x6f37_63d0);
    // 头三门（>0x113 jg／0x112 jge）。
    assert_eq!(SITE_KV_TOP_JG, 0x6f37_63e4);
    assert_eq!(SITE_KEYSTATE_JGE, 0x6f37_63f0);
    // 数字臂公共段在局门＋本机槽＋快照＋施令双站（档面 0x6f3765ac/0x6f3765b6）。
    assert_eq!(SITE_IN_GAME_GATE_DIGIT, 0x6f37_6468);
    assert_eq!(SITE_SLOT_GETTER_1C3330, 0x6f37_6483);
    assert_eq!(SITE_SEL_SNAPSHOT, 0x6f37_64e8);
    assert_eq!(SITE_ISSUE_2753F0, 0x6f37_65ac);
    assert_eq!(SITE_ISSUE_69F5F0, 0x6f37_65b6);
    // modal1==0 路：子组＋组唤回（caller 恰 1 站 0x6f3768a5）＋时间戳＋重复门。
    assert_eq!(SITE_SUBGRP_272320, 0x6f37_6643);
    assert_eq!(SITE_GROUP_RECALL, 0x6f37_68a5);
    assert_eq!(SITE_TIMESTAMP, 0x6f37_68b2);
    assert_eq!(SITE_REPEAT_GATE, 0x6f37_6921);
    // 尾段：0x300 系（add -0x300 站 0x6f3769de）→thin100（0x6f3769e4）。
    assert_eq!(SITE_KV300_SUB, 0x6f37_69de);
    assert_eq!(SITE_THIN100_CALL, 0x6f37_69e4);
    assert_eq!(SITE_THIN100_TAIL_JMP, 0x6f37_69e9);
    // 尾段模态双门出＋0x300 带界（cmp 0x300/0x305 jge＝带内 0x300..0x304）。
    assert_eq!(SITE_MODAL2_EXIT_JNE, 0x6f37_69bc);
    assert_eq!(SITE_MODAL1_EXIT_JNE, 0x6f37_69c4);
    assert_eq!(SITE_300_BOUND_LOW, 0x6f37_69cd);
    assert_eq!(SITE_300_BOUND_HIGH, 0x6f37_69d4);
    // 尾段在局门（call 0x6f30e9a0 @0x6f3769ee·jne 尾出）。
    assert_eq!(SITE_IN_GAME_GATE_TAIL, 0x6f37_69ee);
    assert_eq!(SITE_IN_GAME_TAIL_JNE, 0x6f37_69f5);
    // 0x307/0x100 特码比较站。
    assert_eq!(SITE_307_CMP, 0x6f37_69fe);
    assert_eq!(SITE_100_CMP, 0x6f37_6a09);
    // 字母域：克隆→查读→订单链→声音→子分派→信息条路→thin180→尾出。
    assert_eq!(SITE_CLONE_CALL_A, 0x6f37_6a2d);
    assert_eq!(SITE_ORDER_CMP_FIRST, 0x6f37_6a5f);
    assert_eq!(SITE_NET_A_CALL, 0x6f37_6a67);
    assert_eq!(SITE_C_MERGE_SWAP, 0x6f37_6b39);
    assert_eq!(SITE_NET_B_CALL, 0x6f37_6b45);
    assert_eq!(SITE_SOUND_CALL, 0x6f37_6b4a);
    assert_eq!(SITE_INFOBAR_CLONE_B, 0x6f37_6b92);
    assert_eq!(SITE_INFOBAR_CALL, 0x6f37_6bb8);
    assert_eq!(SITE_THIN180_CALL, 0x6f37_6bd1);
    assert_eq!(SITE_TAIL_EXIT, 0x6f37_6bd6);
}

/// G2 查读体站锚＋哨兵常量（机械 dump：基址/双门槛/比对站/哨兵/位读）。
#[test]
fn s2b_scan_stations() {
    use war3::game_input::hotkey_convert::*;
    assert_eq!(SITE_SCAN_BASE_LD, 0x6f39_c5d2);
    assert_eq!(SITE_SCAN_GATE_94, 0x6f39_c5ef);
    assert_eq!(SITE_SCAN_GATE_138, 0x6f39_c5f8);
    assert_eq!(SITE_SCAN_ABILITY_LD, 0x6f39_c601);
    assert_eq!(SITE_SCAN_HK_CMP, 0x6f39_c607);
    assert_eq!(SITE_SCAN_LOOP_SKIP, 0x6f39_c60f);
    assert_eq!(SITE_SCAN_EXHAUST, 0x6f39_c714);
    assert_eq!(SITE_SCAN_PRIMARY_CALL, 0x6f39_c63f);
    assert_eq!(SITE_SCAN_SECONDARY_CALL, 0x6f39_c64b);
    assert_eq!(SITE_SCAN_SENTINEL_LD, 0x6f39_c650);
    assert_eq!(SITE_SCAN_SENT_CMP_PRIMARY, 0x6f39_c65b);
    assert_eq!(SITE_SCAN_SENT_CMP_SECONDARY, 0x6f39_c663);
    assert_eq!(SITE_SCAN_BITREAD_CALL, 0x6f39_c66b);
    assert_eq!(SITE_SCAN_ARM_BIT1, 0x6f39_c683);
    assert_eq!(SITE_SCAN_ARM_BIT0, 0x6f39_c6a0);
    assert_eq!(SITE_SCAN_ARM_SEC_SENT, 0x6f39_c6bd);
    assert_eq!(SITE_SCAN_ARM_PRI_SENT, 0x6f39_c6e8);
    assert_eq!(SITE_SCAN_ARM_BOTH_SENT, 0x6f39_c706);
    // 哨兵 [0x6fa4a5d8]=0xd0142（PIN tbl_sentinel=852290）。
    assert_eq!(SENTINEL_ADDR, 0x6fa4_a5d8);
    assert_eq!(SENTINEL_VALUE, 0xd_0142);
    assert_eq!(SENTINEL_VALUE, 852_290);
}

/// G3 子分派站锚（flags 站 0x6f375308＋三臂站＋跳表项臂站）。
#[test]
fn s2c_sub_stations() {
    use war3::game_input::hotkey_convert::*;
    assert_eq!(SITE_SUB_FLAGS, 0x6f37_5308);
    assert_eq!(SITE_SUB_ARM_BIT0, 0x6f37_532e);
    assert_eq!(SITE_SUB_ARM_280, 0x6f37_5358);
    assert_eq!(SITE_SUB_ARM_18, 0x6f37_5385);
    assert_eq!(SITE_SUB_JTBL_0, 0x6f37_53ac);
    assert_eq!(SITE_SUB_JTBL_1, 0x6f37_53cb);
    assert_eq!(SITE_SUB_JTBL_DEF, 0x6f37_53e6);
    // 投递链站级（G5⑧ PIN：cmp@0x6f351b7c/命中站/尾跳站）。
    assert_eq!(SITE_EXTRA_CMP_40060064, 0x6f35_1b7c);
    assert_eq!(SITE_EXTRA_HIT_JCC, 0x6f35_1bbe);
    assert_eq!(SITE_EXTRA_JMP_3520F0, 0x6f35_1bc2);
    // slot3 两站并存（L23/L45 比较站 0x6f375766＋本窗臂调站 0x6f3757c7）。
    assert_eq!(SITE_SLOT3_CODE_CMP, 0x6f37_5766);
    assert_eq!(SITE_SLOT3_CONV_CALL, 0x6f37_57c7);
    assert_eq!(SITE_SUB_CALL, 0x6f37_6b60);
    assert_eq!(SITE_SCAN_CALL, 0x6f37_6a4d);
}

// ───────── S3 slot3 臂表＋vt ─────────

/// G5⑨ slot3 码域臂表 9 项逐项＋五项表＋vt 11 槽逐槽（PIN cselectmode_vt
/// 十进制转录：1862475696→0x6f031fb0 … 1865888768→0x6f373400）。
#[test]
fn s3_slot3_arm_table_and_vt() {
    assert_eq!(CSELECTMODE_VT, 0x6f98_e0ec);
    let vt_expect: [u32; 11] = [
        0x6f03_1fb0,
        0x6f37_2530,
        0x6f05_6af0,
        0x6f37_56a0,
        0x6f05_62e0,
        0x6f05_6300,
        0x6f35_0ba0,
        0x6f35_0db0,
        0x6f35_0100,
        0x6f37_2590,
        0x6f37_3400,
    ];
    assert_eq!(CSELECTMODE_VT11, vt_expect);
    assert_eq!(CSELECTMODE_VT11[3], FN_SLOT3_ARMTBL_3756A0.0); // slot3
    assert_eq!(CSELECTMODE_VT11[6], 0x6f35_0ba0); // slot6 转发门

    let arms_expect: [(u32, u32); 9] = [
        (0x1_0064, 0x6f37_6d70),
        (0x1_0065, 0x6f3a_0250),
        (0x3_0064, 0x6f37_5500),
        (0x3_0065, 0x6f37_6170),
        (0x3_0066, 0x6f37_7c80),
        (0x5_0065, 0x6f37_5ca0),
        (0x5_006e, 0x6f37_7cf0),
        (0x400_60064, 0x6f37_6360),
        (0x400_60066, 0x6f37_6c60),
    ];
    assert_eq!(SLOT3_ARM_TABLE, arms_expect);
    // 五项表：0x1a0064..0x1a0068（@0x6f3757ec）。
    assert_eq!(
        war3::game_input::hotkey_convert::SLOT3_PENT_CODES,
        [0x1a0064, 0x1a0065, 0x1a0066, 0x1a0067, 0x1a0068]
    );
    assert_eq!(
        war3::game_input::hotkey_convert::SLOT3_PENT_TABLE_ADDR,
        0x6f37_57ec
    );
    // slot3 臂查找行为（转录判序）。
    assert_eq!(slot3_arm_for_code(0x400_60064), Some(0x6f37_6360));
    assert_eq!(slot3_arm_for_code(0x3_0064), Some(0x6f37_5500));
    assert_eq!(slot3_arm_for_code(0x1a_0066), Some(0x6f37_57ec));
    assert_eq!(slot3_arm_for_code(0x5_006e), Some(0x6f37_7cf0));
    assert_eq!(slot3_arm_for_code(0x2_0001), None);
}

// ───────── S4 数字键两级表单源恒等（探针 tbl_key_byte/tbl_key_jump） ─────────

/// G1② 探针 PIN `tbl_key_byte`＝"00"+"0b"*45+"0102030405060708090a"（56B）
/// 与 ctrlgroup::BYTE_TABLE 逐字节恒等；`tbl_key_jump` 12 项（1865902399→
/// 0x6f37693f…1865902517→0x6f3769b5）与 ctrlgroup::JUMP_TABLE 恒等。
#[test]
fn s4_two_level_table_single_source() {
    let pin_key_byte_hex: String = {
        let mut s = String::from("00");
        s.push_str(&"0b".repeat(45));
        s.push_str("0102030405060708090a");
        s
    };
    let pin_key_byte = (0..56)
        .map(|i| u8::from_str_radix(&pin_key_byte_hex[i * 2..i * 2 + 2], 16).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(pin_key_byte.len(), 56);
    assert_eq!(BYTE_TABLE.as_slice(), pin_key_byte.as_slice());

    // PIN tbl_key_jump 十进制（探针机械读数·完整 VA）逐项恒等转录。
    let pin_key_jump_dec: [u32; 12] = [
        1865902399, 1865901072, 1865901081, 1865901090, 1865901099, 1865901108, 1865901117,
        1865901126, 1865901135, 1865901144, 1865901153, 1865902517,
    ];
    for (i, &dec) in pin_key_jump_dec.iter().enumerate() {
        assert_eq!(JUMP_TABLE[i], dec, "jump table slot {i} drift");
    }
    assert_eq!(JUMP_TABLE[0], 0x6f37_693f);
    assert_eq!(JUMP_TABLE[11], 0x6f37_69b5);

    // 数字键映射（G1②：'0'→9·'1'→0·…·'9'→8）。
    let expect: [(u32, u8); 10] = [
        (0x30, 9),
        (0x31, 0),
        (0x32, 1),
        (0x33, 2),
        (0x34, 3),
        (0x35, 4),
        (0x36, 5),
        (0x37, 6),
        (0x38, 7),
        (0x39, 8),
    ];
    for (k, g) in expect {
        assert_eq!(
            route_ctrl_key(k),
            CtrlKeyRoute::Digit { group: g },
            "digit {k:#x} route"
        );
    }
    // 头三门归属（ctrlgroup 单源对拍）。
    assert_eq!(route_ctrl_key(0x112), CtrlKeyRoute::KeyState);
    assert_eq!(route_ctrl_key(0x113), CtrlKeyRoute::KeyState);
    assert_eq!(route_ctrl_key(2), CtrlKeyRoute::KeyState); // byte[0]=0→项 0
    assert_eq!(route_ctrl_key(0x114), CtrlKeyRoute::Default);
    assert_eq!(route_ctrl_key(0x45), CtrlKeyRoute::Default); // 45 默认键
    assert_eq!(route_ctrl_key(1), CtrlKeyRoute::Default); // k−2 下溢
}

// ───────── S5 子分派两级表＋路由 ─────────

/// G3⑥ PIN `tbl_sub_byte`＝255B 机械转录：例外恰 {(0,0),(2,0),(4,0),(30,1),
/// (254,0)}·余 2（本窗机械 check 输出 exceptions all 逐位转录）；表基址
/// 0x6f375400·表尾 bt[254]=0 后接 cc 垫（0x6f3754FF）。
#[test]
fn s5_sub_table() {
    assert_eq!(SUB_BYTE_TABLE.len(), 255);
    assert_eq!(SUB_BYTE_TABLE_ADDR, 0x6f37_5400);
    assert_eq!(SUB_JUMP_TABLE_ADDR, 0x6f37_53f4);
    let exc: Vec<(usize, u8)> = SUB_BYTE_TABLE
        .iter()
        .enumerate()
        .filter(|(_, &v)| v != 2)
        .map(|(i, &v)| (i, v))
        .collect();
    assert_eq!(
        exc,
        vec![(0, 0), (2, 0), (4, 0), (30, 1), (254, 0)],
        "sub byte table exceptions must match PIN tbl_sub_byte"
    );
    // 抽检位（机械 raw@0x6f375400 对拍：[0,2,0,2,0,2,…,bt29=2,bt30=1,bt31=2]）。
    assert_eq!(SUB_BYTE_TABLE[0], 0);
    assert_eq!(SUB_BYTE_TABLE[1], 2);
    assert_eq!(SUB_BYTE_TABLE[2], 0);
    assert_eq!(SUB_BYTE_TABLE[3], 2);
    assert_eq!(SUB_BYTE_TABLE[4], 0);
    assert_eq!(SUB_BYTE_TABLE[5], 2);
    assert_eq!(SUB_BYTE_TABLE[29], 2);
    assert_eq!(SUB_BYTE_TABLE[30], 1);
    assert_eq!(SUB_BYTE_TABLE[31], 2);
    assert_eq!(SUB_BYTE_TABLE[253], 2);
    assert_eq!(SUB_BYTE_TABLE[254], 0);
    // PIN tbl_sub_jump＝[1865896876, 1865896907, 1865896934]（完整 VA）→
    // 0x6f3753ac/cb/e6。
    let pin_sub_jump_dec: [u32; 3] = [1865896876, 1865896907, 1865896934];
    for (i, &dec) in pin_sub_jump_dec.iter().enumerate() {
        assert_eq!(SUB_JUMP_TABLE[i], dec);
    }
    assert_eq!(SUB_JUMP_TABLE, [0x6f37_53ac, 0x6f37_53cb, 0x6f37_53e6]);
}

/// G3⑥ subdispatch_route 行为矩阵（flags 三支＋码−2 表值）。
#[test]
fn s5b_subdispatch_route_matrix() {
    // bit0 臂。
    assert_eq!(subdispatch_route(0x1), SubDispatchRoute::Bit0);
    assert_eq!(subdispatch_route(0x3ff), SubDispatchRoute::Bit0);
    // 0x280／0x18 特支。
    assert_eq!(subdispatch_route(0x280), SubDispatchRoute::Flag280);
    assert_eq!(subdispatch_route(0x18), SubDispatchRoute::Flag18);
    // 键值 {2,4,6,0x100}→FindButtonArm（bt[0]=bt[2]=bt[4]=bt[254]=0）。
    assert_eq!(subdispatch_route(2), SubDispatchRoute::FindButtonArm);
    assert_eq!(subdispatch_route(4), SubDispatchRoute::FindButtonArm);
    assert_eq!(subdispatch_route(6), SubDispatchRoute::FindButtonArm);
    assert_eq!(subdispatch_route(0x100), SubDispatchRoute::FindButtonArm);
    // 键值 0x20→SpaceArm（bt[30]=1）。
    assert_eq!(subdispatch_route(0x20), SubDispatchRoute::SpaceArm);
    // 其余→Default（bt=2·奇码被 bit0 臂截走＝矩阵选偶码）。
    assert_eq!(subdispatch_route(8), SubDispatchRoute::Default);
    assert_eq!(subdispatch_route(0x30), SubDispatchRoute::Default);
    assert_eq!(subdispatch_route(0x32), SubDispatchRoute::Default); // 偶码·bt[48]=2
                                                                    // 模型侧表域外保守承载（偶码·flags 码−2>254）。
    assert_eq!(subdispatch_route(0x102), SubDispatchRoute::Default);
}

// ───────── S6 订单 id 对拍链 ─────────

/// G1④ PIN `tbl_const27`＝[852000, 851994, …, 851975]（十进制机械读数）
/// 逐值转录；表基址 0x6fa4a618；23 站表首末站（0x6f376a5f/0x6f376b31）。
#[test]
fn s6_order_table() {
    let pin_tbl27_dec: [u32; 27] = [
        852000, 851994, 851995, 851996, 851997, 851998, 852467, 852027, 852028, 852029, 852030,
        852031, 852032, 852033, 852034, 852035, 852036, 852037, 852038, 852462, 852463, 852464,
        852465, 852002, 852001, 851984, 851975,
    ];
    assert_eq!(ORDER_TABLE_ADDR, 0x6fa4_a618);
    for (i, &dec) in pin_tbl27_dec.iter().enumerate() {
        assert_eq!(ORDER_ID_TABLE_27[i], dec, "order table slot {i}");
    }
    // 十六进制形态抽检（摘要 G4④ 分组值）。
    assert_eq!(ORDER_ID_TABLE_27[0], 0xd0020);
    assert_eq!(ORDER_ID_TABLE_27[1], 0xd001a);
    assert_eq!(ORDER_ID_TABLE_27[5], 0xd001e);
    assert_eq!(ORDER_ID_TABLE_27[6], 0xd01f3);
    assert_eq!(ORDER_ID_TABLE_27[7], 0xd003b);
    assert_eq!(ORDER_ID_TABLE_27[18], 0xd0046);
    assert_eq!(ORDER_ID_TABLE_27[19], 0xd01ee);
    assert_eq!(ORDER_ID_TABLE_27[22], 0xd01f1);
    // 表尾 4 槽不参与 cmp 链。
    assert_eq!(ORDER_ID_TABLE_27[23], 0xd0022);
    assert_eq!(ORDER_ID_TABLE_27[24], 0xd0021);
    assert_eq!(ORDER_ID_TABLE_27[25], 0xd0010);
    assert_eq!(ORDER_ID_TABLE_27[26], 0xd0007);
    // 23 站表（首站/末站＋站数）。
    assert_eq!(ORDER_CMP_SITES.len(), 23);
    assert_eq!(ORDER_CMP_SITES[0], 0x6f37_6a5f);
    assert_eq!(ORDER_CMP_SITES[22], 0x6f37_6b31);
    assert_eq!(ORDER_CMP_SITES[1], 0x6f37_6a71);
    assert_eq!(ORDER_CMP_SITES[7], 0x6f37_6ab9);
}

/// G1④ order_id_chain_route 三分组＋耗尽行为（摘要：[0]=0xd0020→A；
/// [1..5]=0xd001a..0xd001e＋[6]=0xd01f3→B；[7..22]→C(交换)；耗尽→汇合）。
#[test]
fn s6b_order_chain_route() {
    assert_eq!(order_id_chain_route(0xd0020), OrderChainOutcome::NetA);
    for id in [0xd001a, 0xd001b, 0xd001c, 0xd001d, 0xd001e, 0xd01f3] {
        assert_eq!(order_id_chain_route(id), OrderChainOutcome::NetB);
    }
    for id in [
        0xd003b, 0xd003c, 0xd003d, 0xd003e, 0xd003f, 0xd0040, 0xd0041, 0xd0042, 0xd0043, 0xd0044,
        0xd0045, 0xd0046, 0xd01ee, 0xd01ef, 0xd01f0, 0xd01f1,
    ] {
        assert_eq!(order_id_chain_route(id), OrderChainOutcome::Swap);
    }
    // 表尾 4 值不参与链→NoMatch（机械：末站 jne 直落汇合点）。
    for id in [0xd0022, 0xd0021, 0xd0010, 0xd0007] {
        assert_eq!(order_id_chain_route(id), OrderChainOutcome::NoMatch);
    }
    assert_eq!(order_id_chain_route(0x12345), OrderChainOutcome::NoMatch);
    assert_eq!(order_id_chain_route(0xd0019), OrderChainOutcome::NoMatch);
}

// ───────── S7 查读体行为（扫序＋门槛＋比对＋五支装配） ─────────

/// G2 扫序＝hotkey_load::SLOT_SCAN_ORDER 单源（4 组×3 槽·组优先）；构造
/// 12 槽宿主含 1 命中槽＋门槛/比对路径对拍。
#[test]
fn s7_scan_12slots_hit_path() {
    assert_eq!(SLOT_SCAN_ORDER.len(), 12);
    // 显式宿主：槽 3（列 0·组内偏移 0x4）＝命中卡（[rec+0x190]→ability
    // hotkey=0x41('A')）。
    let bar = CommandBarModel {
        slot_cols: [0x3000, 0x3001, 0x3002],
    };
    let mut cols = SlotMem::default();
    // 列 dword 0x3000 下 12 槽位句柄：组 0..3×列 0..2（v=0x3000+col*?）——
    // 引擎二级读 [edi+eax]：eax=[esi]=[列 dword]；edi=组内偏移。句柄键＝
    // col_dword+edi（slot_read 承载）。
    for (i, &(col, edi)) in SLOT_SCAN_ORDER.iter().enumerate() {
        let base = 0x3000u32 + col as u32 * 0x10;
        cols.0.insert(base + edi, 0x10_0000 + i as u32); // 每槽一 rec 句柄
    }
    // slot3（i=3：col0/edi0x4）＝命中槽；其余槽 rec 空转。
    let hit_rec = 0x10_0003u32;
    let mut records = RecMemExt::default();
    for i in 0..12u32 {
        records.0.insert(
            0x10_0000 + i,
            RecModelExt {
                gate_94: if i == 3 { 1 } else { 0 },
                gate_138: if i == 3 { 1 } else { 0 },
                ability: if i == 3 { 0xab_cd } else { 0 },
            },
        );
    }
    let mut abilities = AbilityMem::default();
    abilities.0.insert(
        0xab_cd,
        AbilityModel {
            key0: 0,
            key1: 0,
            hotkey: 0x41,
            alt: 0,
        },
    );
    let mut reads = AbilityCodeReadMem::default();
    reads.0.insert(
        0xab_cd,
        AbilityCodeRead {
            field_4: 0x1111,
            field_8: 0x2222,
            field_c: 0x3333,
            field_10: 0x4444,
            field_14: 0x5555,
            primary: 0xaaaa,
            secondary: 0xbbbb,
            bit_read: 1,
        },
    );
    // 命中（位读==1 支：out={+4,+0xc,+0x14,次码}）。
    let hit = hotkey_scan_12slots(&bar, &cols, &records, &abilities, &reads, 0x41);
    assert_eq!(hit.as_ref().map(|(r, _, _)| *r), Some(hit_rec));
    let (_, outs, arm) = hit.unwrap();
    assert_eq!(arm, ScanArm::BitSet1);
    assert_eq!(
        outs,
        ScanOutputs {
            out0: 0x1111,
            out1: 0x3333,
            out2: 0x5555,
            out3: Some(0xbbbb),
        }
    );
    // 未命中键→None（耗尽 xor eax,eax）。
    assert_eq!(
        hotkey_scan_12slots(&bar, &cols, &records, &abilities, &reads, 0x5a),
        None
    );
    // 门槛二 gate_138=0→跳过（双门槛转录）。
    let mut records2 = records.clone();
    records2.0.insert(
        hit_rec,
        RecModelExt {
            gate_94: 1,
            gate_138: 0,
            ability: 0xab_cd,
        },
    );
    assert_eq!(
        hotkey_scan_12slots(&bar, &cols, &records2, &abilities, &reads, 0x41),
        None
    );
}

/// G2 scan_outputs 机械五支（判序：主域哨兵→次域哨兵→位读两支；双哨兵
/// 零写）＋哨兵 0xd0142 两路对拍域 {+8,+0xc}。
#[test]
fn s7b_scan_outputs_five_arms() {
    let base = AbilityCodeRead {
        field_4: 0xf4,
        field_8: 0xf8,
        field_c: 0xfc,
        field_10: 0xf10,
        field_14: 0xf14,
        primary: 0x1_0000,
        secondary: 0x2_0000,
        bit_read: 0,
    };
    // 位读==1 支。
    let (o, a) = scan_outputs(
        &AbilityCodeRead {
            bit_read: 1,
            ..base
        },
        SENTINEL_VALUE,
    );
    assert_eq!(a, ScanArm::BitSet1);
    assert_eq!(
        (o.out0, o.out1, o.out2, o.out3),
        (0xf4, 0xfc, 0xf14, Some(0x2_0000))
    );
    // 位读≠1 支。
    let (o, a) = scan_outputs(&base, SENTINEL_VALUE);
    assert_eq!(a, ScanArm::BitClear0);
    assert_eq!(
        (o.out0, o.out1, o.out2, o.out3),
        (0xf4, 0xf8, 0xf10, Some(0x1_0000))
    );
    // 主域哨兵（+8==哨兵·+0xc 非）。
    let (o, a) = scan_outputs(
        &AbilityCodeRead {
            field_8: SENTINEL_VALUE,
            ..base
        },
        SENTINEL_VALUE,
    );
    assert_eq!(a, ScanArm::PrimarySentinel);
    assert_eq!(
        (o.out0, o.out1, o.out2, o.out3),
        (0xf4, 0xfc, 0xf14, Some(0x2_0000))
    );
    // 次域哨兵（+0xc==哨兵·+8 非）。
    let (o, a) = scan_outputs(
        &AbilityCodeRead {
            field_c: SENTINEL_VALUE,
            ..base
        },
        SENTINEL_VALUE,
    );
    assert_eq!(a, ScanArm::SecondarySentinel);
    assert_eq!(
        (o.out0, o.out1, o.out2, o.out3),
        (0xf4, 0xf8, 0xf10, Some(0x1_0000))
    );
    // 双哨兵零写（out1/out2/out3 均 None/零＝机械零出参写 ret 1）。
    let (o, a) = scan_outputs(
        &AbilityCodeRead {
            field_8: SENTINEL_VALUE,
            field_c: SENTINEL_VALUE,
            ..base
        },
        SENTINEL_VALUE,
    );
    assert_eq!(a, ScanArm::BothSentinel);
    assert_eq!((o.out0, o.out1, o.out2, o.out3), (0xf4, 0, 0, None));
    // 摘要 G2⑤ 哨兵值＝[0x6fa4a5d8] 机械读数 0xd0142。
    assert_eq!(SENTINEL_VALUE, 0xd_0142);
}

// ───────── S8 换算分派体门序路由 ─────────

/// G1①② convert_head_route：互斥门方向（==0→MutexBlocked·非零放行）＋
/// 头三门＋两级表 Digit 臂（ctrlgroup 单源）。
#[test]
fn s8_convert_head_route() {
    let g = |mutex: u32, kv: u32| ConvertGateInputs {
        mutex_1ac: mutex,
        modal2: 0,
        modal1: 0,
        key_value: kv,
    };
    // 互斥门：0x1ac==0→禁用返 0（SITE_MUTEX_GATE cmp/jne 放行形）。
    assert_eq!(
        convert_head_route(&g(0, 0x41)),
        Some(ConvertArm::MutexBlocked)
    );
    assert_eq!(convert_head_route(&g(1, 0x41)), None); // 放行→落尾段
                                                       // 0x112/0x113 直落键态段。
    assert_eq!(
        convert_head_route(&g(1, 0x112)),
        Some(ConvertArm::KeyStateModal)
    );
    // 数字键（'5'→组 4·'0'→组 9）。
    assert_eq!(
        convert_head_route(&g(1, 0x35)),
        Some(ConvertArm::DigitGroup { group: 4 })
    );
    assert_eq!(
        convert_head_route(&g(1, 0x30)),
        Some(ConvertArm::DigitGroup { group: 9 })
    );
    // 其余（0x41 字母/0x100/0x302）→None 落尾段。
    assert_eq!(convert_head_route(&g(1, 0x41)), None);
    assert_eq!(convert_head_route(&g(1, 0x302)), None);
    assert_eq!(convert_head_route(&g(1, 0x100)), None);
}

/// G1③④ convert_tail_route 机械序：模态双门出→0x300..0x304 带界→在局门→
/// 0x307/0x100 特码→字母域。
#[test]
fn s8b_convert_tail_route() {
    // 模态双门（modal2/modal1 任一非零→尾出·不进 0x300 系）。
    assert_eq!(convert_tail_route(1, 0, 0, 0x302), ConvertArm::LetterDomain);
    assert_eq!(convert_tail_route(0, 1, 0, 0x41), ConvertArm::LetterDomain);
    // 0x300..0x304 带（cmp 0x305 jge 界）→Thin100{sub=k−0x300}。
    assert_eq!(
        convert_tail_route(0, 0, 0, 0x300),
        ConvertArm::Thin100 { sub: 0 }
    );
    assert_eq!(
        convert_tail_route(0, 0, 0, 0x302),
        ConvertArm::Thin100 { sub: 2 }
    );
    assert_eq!(
        convert_tail_route(0, 0, 0, 0x304),
        ConvertArm::Thin100 { sub: 4 }
    );
    // 0x305 带外（jge 排除）→继续在局门判据。
    assert_eq!(convert_tail_route(0, 0, 0, 0x305), ConvertArm::LetterDomain);
    // 在局门非零→尾出（SITE_IN_GAME_TAIL_JNE）。
    assert_eq!(convert_tail_route(0, 0, 1, 0x307), ConvertArm::LetterDomain);
    // 0x307/0x100 特码→Thin180。
    assert_eq!(convert_tail_route(0, 0, 0, 0x307), ConvertArm::Thin180);
    assert_eq!(convert_tail_route(0, 0, 0, 0x100), ConvertArm::Thin180);
    // 其余键值＝字母域主臂。
    assert_eq!(convert_tail_route(0, 0, 0, 0x41), ConvertArm::LetterDomain);
    assert_eq!(
        convert_tail_route(0, 0, 0, 0x113),
        ConvertArm::LetterDomain // 域词机械归属（头段已截·防御对拍）
    );
}

// ───────── S9 census／克隆／薄壳／域词 ─────────

/// G6 caller census 三表（PIN census_conv/lookup/sub 逐站转录）。
#[test]
fn s9_census() {
    assert_eq!(CONV_CALLERS.len(), 3);
    assert_eq!(CONV_CALLERS[0], ("0x6f3756a0", 0x6f37_57c7));
    assert_eq!(CONV_CALLERS[1], ("0x6f3a1cb0", 0x6f3a_1cf8));
    assert_eq!(CONV_CALLERS[2], ("0x6f3a1f30", 0x6f3a_206d));
    assert_eq!(SCAN_CALLERS.len(), 1);
    assert_eq!(SCAN_CALLERS[0], ("0x6f376a29", 0x6f37_6a4d));
    assert_eq!(SUB_CALLERS.len(), 6);
    assert_eq!(SUB_CALLERS[0], ("0x6f375500", 0x6f37_5675));
    assert_eq!(SUB_CALLERS[1], ("0x6f376243", 0x6f37_62e0));
    assert_eq!(SUB_CALLERS[2], ("0x6f376a29", 0x6f37_6b60));
    assert_eq!(SUB_CALLERS[3], ("0x6f377cf0", 0x6f37_7d34));
    assert_eq!(SUB_CALLERS[4], ("0x6f39f3e0", 0x6f39_f4c7));
    assert_eq!(SUB_CALLERS[5], ("0x6f3c2b90", 0x6f3c_2c44));
}

/// G4⑦ 事件克隆体（vt 三段覆写＋字段原样承载）＋G1③ 薄壳 extent＋
/// 薄壳宿主域词（[CGameUI+0x3dc]/[CGameUI+0x3e0]）＋信息条域词
/// （[CGameUI+0x3c4]+0x148）。
#[test]
fn s9b_clone_thin_fields() {
    assert_eq!(CLONE_VT_TRIPLE, [0x6f95_214c, 0x6f95_2160, 0x6f95_6550]);
    let e = war3::game_input::hotkey_convert::EngineEvent {
        f4: 0xa,
        code: 0x400_60064,
        f_c: 0xc,
        key_value: 0x41,
        tail: [7; 16],
    };
    let c = war3::game_input::hotkey_convert::clone_event_fields(&e);
    assert_eq!(c, e); // [事件+4..+0x1f] 0x1cB 原样承载
                      // 薄壳 extent（G0 thin34e100/180）＋域词。
    assert_eq!(
        war3::game_input::hotkey_convert::CGAMEUI_THIN_3DC_FIELD,
        0x3dc
    );
    assert_eq!(
        war3::game_input::hotkey_convert::CGAMEUI_THIN_3E0_FIELD,
        0x3e0
    );
    // 信息条域词（返 0 路 [CGameUI+0x3c4]+0x148）。
    assert_eq!(
        war3::game_input::hotkey_convert::CGAMEUI_INFOBAR_FIELD,
        0x3c4
    );
    assert_eq!(war3::game_input::hotkey_convert::INFOBAR_148_OFF, 0x148);
    // 互斥/使能域（INPUT-EV4② 写方既档域）＋模态第二实参域。
    assert_eq!(war3::game_input::hotkey_convert::CGAMEUI_MUTEX_FIELD, 0x1ac);
    assert_eq!(
        war3::game_input::hotkey_convert::CGAMEUI_MODAL_24C_FIELD,
        0x24c
    );
    // record 门槛二域词（本件新钉）。
    assert_eq!(war3::game_input::hotkey_convert::REC_GATE_138_OFF, 0x138);
    // key 分发主臂靶（INPUT-EV4① 既档 join）。
    assert_eq!(
        war3::game_input::hotkey_convert::KEY_DISPATCH_MAIN_ARM,
        0x6f35_20f0
    );
}

/// G4⑦ 冒烟：BTreeMap 显式输入承载（读数表缺表＝宿主输入缺失→跳过）。
#[test]
fn s9c_scan_missing_host_inputs_skip() {
    let bar = CommandBarModel {
        slot_cols: [0x10, 0, 0],
    };
    let mut cols = SlotMem::default();
    cols.0.insert(0x10, 0x50);
    cols.0.insert(0x54, 0x51); // 槽 3（col0·edi4）
    let mut records = RecMemExt::default();
    records.0.insert(
        0x51,
        RecModelExt {
            gate_94: 1,
            gate_138: 1,
            ability: 0x99,
        },
    );
    let abilities = AbilityMem::default(); // ability 缺表
    let reads = AbilityCodeReadMem(BTreeMap::new());
    assert_eq!(
        hotkey_scan_12slots(&bar, &cols, &records, &abilities, &reads, 0x41),
        None
    );
}
