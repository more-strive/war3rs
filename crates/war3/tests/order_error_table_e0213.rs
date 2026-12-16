//! 命令错误码→串键表＋选集订单尝试聚合＋kind→发送码/光标映射验收
//! （E-0213 增补 CTARGET-NAMES-EV R395/R396 消费套件，2026-12-16
//! ORDERERR-W·对局台账 R409）。
//!
//! 期望 217 项数组机械生成自 `.local/ctarget-names-ev/keys_6f353620.txt`
//! （取证窗 FUN_6f353620 全表机械导出·200 键三列）——与模块手抄表
//! （摘要附录 B）对拍，手抄错即本套件红。
//!
//! 覆盖：表形（217/200/17 NULL）／全 217 逐项／入出表边界／聚合四向量／
//! 返码交付面／kind→发送码映射／光标 token 与着色 RGB。

use war3::game_input::order_error as oe;

/// 期望全表（机械生成自 keys_6f353620.txt；None=缺省 NULL 项）。
const EXPECTED_KEYS: [Option<&str>; oe::ERROR_KEY_TABLE_LEN] = [
    Some("Nofood"),                 // 0x03
    Some("Invalidcontrolgroup"),    // 0x04
    Some("Emptycontrolgroup"),      // 0x05
    Some("Nonunitincontrolgroup"),  // 0x06
    Some("Maxsupply"),              // 0x07
    Some("Nogold"),                 // 0x08
    Some("Nolumber"),               // 0x09
    Some("Noroom"),                 // 0x0a
    Some("Canttransport"),          // 0x0b
    Some("Cantdevour"),             // 0x0c
    Some("Cantcyclone"),            // 0x0d
    Some("Cantspiritwolf"),         // 0x0e
    Some("Cantpossess"),            // 0x0f
    Some("Cantmanaburn"),           // 0x10
    Some("Inventoryfull"),          // 0x11
    Some("Needinventory"),          // 0x12
    Some("Inventoryinteract"),      // 0x13
    Some("Onlyattackers"),          // 0x14
    None,                           // 0x15
    Some("Cantfindcorpse"),         // 0x16
    Some("Cantfindfriendlycorpse"), // 0x17
    Some("Heromaxed"),              // 0x18
    Some("HPmaxed"),                // 0x19
    Some("Manamaxed"),              // 0x1a
    Some("HPmanamaxed"),            // 0x1b
    Some("UnitHPmaxed"),            // 0x1c
    Some("UnitManaMaxed"),          // 0x1d
    Some("RepairHPmaxed"),          // 0x1e
    Some("Targetrepair"),           // 0x1f
    None,                           // 0x20
    Some("Notentangledmine"),       // 0x21
    Some("Notblightedmine"),        // 0x22
    Some("Alreadyentangled"),       // 0x23
    Some("Alreadyblightedmine"),    // 0x24
    Some("Targetwispresources"),    // 0x25
    Some("Targetblightedmine"),     // 0x26
    Some("Entangleminefirst"),      // 0x27
    Some("Blightminefirst"),        // 0x28
    Some("Entangledminefull"),      // 0x29
    Some("Blightringfull"),         // 0x2a
    Some("Nototherplayersmine"),    // 0x2b
    Some("Targgetmine"),            // 0x2c
    Some("Targgetresources"),       // 0x2d
    Some("Treeoccupied"),           // 0x2e
    Some("Humanbuilding"),          // 0x2f
    Some("Undeadbuilding"),         // 0x30
    Some("Underconstruction"),      // 0x31
    Some("Alreadyrebuilding"),      // 0x32
    Some("Creeptoopowerful"),       // 0x33
    Some("Hibernating"),            // 0x34
    Some("Magicleashed"),           // 0x35
    Some("Immunetomagic"),          // 0x36
    Some("Holybolttarget"),         // 0x37
    Some("Deathcoiltarget"),        // 0x38
    Some("Dispelmagictarget"),      // 0x39
    Some("Coupletarget"),           // 0x3a
    Some("Mounthippogryphtarget"),  // 0x3b
    Some("Archerridertarget"),      // 0x3c
    Some("Targetarmoredtransport"), // 0x3d
    Some("Needretrainablehero"),    // 0x3e
    Some("Neednearbyhero"),         // 0x3f
    Some("Neednearbypatron"),       // 0x40
    Some("Canttargetloc"),          // 0x41
    Some("Cantattackloc"),          // 0x42
    Some("Offblight"),              // 0x43
    Some("Cantplace"),              // 0x44
    None,                           // 0x45
    Some("Outofbounds"),            // 0x46
    Some("Tooclosetomine"),         // 0x47
    Some("Tooclosetohall"),         // 0x48
    Some("Buildingblocked"),        // 0x49
    Some("Teleportfail"),           // 0x4a
    Some("Stumpblocked"),           // 0x4b
    Some("Cantland"),               // 0x4c
    Some("Cantroot"),               // 0x4d
    Some("Cantrootunit"),           // 0x4e
    Some("Mustroottoentangle"),     // 0x4f
    Some("Minenotentangleable"),    // 0x50
    Some("Mustbeclosertomine"),     // 0x51
    Some("Notinrange"),             // 0x52
    Some("UnderRange"),             // 0x53
    None,                           // 0x54
    None,                           // 0x55
    Some("Cantdrop"),               // 0x56
    Some("Cantpawn"),               // 0x57
    Some("Outofstock"),             // 0x58
    Some("Cooldownstock"),          // 0x59
    Some("Nottownhall"),            // 0x5a
    Some("Notownportalhalls"),      // 0x5b
    Some("Notthisunit"),            // 0x5c
    Some("Targetunit"),             // 0x5d
    Some("Targetground"),           // 0x5e
    Some("Targetair"),              // 0x5f
    Some("Targetstructure"),        // 0x60
    Some("Targetward"),             // 0x61
    Some("Targetitem"),             // 0x62
    Some("Targettree"),             // 0x63
    None,                           // 0x64
    None,                           // 0x65
    None,                           // 0x66
    Some("Targetbridge"),           // 0x67
    None,                           // 0x68
    Some("Targetmoveable"),         // 0x69
    Some("Targetnaval"),            // 0x6a
    None,                           // 0x6b
    Some("Targetowned"),            // 0x6c
    Some("Targetally"),             // 0x6d
    Some("Targetneutral"),          // 0x6e
    Some("Targetenemy"),            // 0x6f
    Some("Targetcontrol"),          // 0x70
    None,                           // 0x71
    Some("Targethero"),             // 0x72
    Some("Targetenemyhero"),        // 0x73
    Some("Targetcorpse"),           // 0x74
    Some("Targetfleshycorpse"),     // 0x75
    Some("Targetbonecorpse"),       // 0x76
    Some("Targetmechanical"),       // 0x77
    Some("Targetstructuretree"),    // 0x78
    Some("Targetorganicground"),    // 0x79
    Some("Targetancient"),          // 0x7a
    Some("Targetundead"),           // 0x7b
    None,                           // 0x7c
    Some("Targetmanauser"),         // 0x7d
    Some("Targetbunkerunit"),       // 0x7e
    Some("Targetwisp"),             // 0x7f
    Some("Targetacolyte"),          // 0x80
    Some("Targetpit"),              // 0x81
    Some("Needemptytree"),          // 0x82
    Some("Needowltree"),            // 0x83
    Some("Notowned"),               // 0x84
    Some("Notself"),                // 0x85
    Some("Notfriendly"),            // 0x86
    Some("Notneutral"),             // 0x87
    Some("Notenemy"),               // 0x88
    Some("Nounits"),                // 0x89
    Some("Noground"),               // 0x8a
    Some("Noair"),                  // 0x8b
    Some("Nostructure"),            // 0x8c
    Some("Noward"),                 // 0x8d
    Some("Noitem"),                 // 0x8e
    Some("Notree"),                 // 0x8f
    Some("Nowall"),                 // 0x90
    Some("Nodebris"),               // 0x91
    None,                           // 0x92
    Some("Nobridge"),               // 0x93
    None,                           // 0x94
    Some("Nonaval"),                // 0x95
    Some("Notinvulnerable"),        // 0x96
    Some("Nohero"),                 // 0x97
    Some("Notcorpse"),              // 0x98
    Some("Notfleshycorpse"),        // 0x99
    Some("Notbonecorpse"),          // 0x9a
    Some("Notmechanical"),          // 0x9b
    Some("Notorganic"),             // 0x9c
    Some("Notsapper"),              // 0x9d
    Some("Notancient"),             // 0x9e
    Some("Notsummoned"),            // 0x9f
    Some("Nottransport"),           // 0xa0
    Some("Notunsummoned"),          // 0xa1
    Some("Notillusion"),            // 0xa2
    Some("Notmorphing"),            // 0xa3
    Some("Notdot"),                 // 0xa4
    Some("Illusionscantharvest"),   // 0xa5
    Some("Illusionscantpickup"),    // 0xa6
    Some("Cantpolymorphunit"),      // 0xa7
    Some("Notundead"),              // 0xa8
    Some("Notcargo"),               // 0xa9
    Some("Nothidden"),              // 0xaa
    Some("Nothiddenitem"),          // 0xab
    Some("Notdisabled"),            // 0xac
    Some("Notfrozenbldg"),          // 0xad
    Some("Alreadybeinghealed"),     // 0xae
    Some("Alreadybeingrepaired"),   // 0xaf
    Some("Acolytealreadymining"),   // 0xb0
    Some("Pitalreadysacrificing"),  // 0xb1
    Some("Calltoarms"),             // 0xb2
    Some("Backtowork"),             // 0xb3
    Some("Calltoarmspeasant"),      // 0xb4
    Some("Backtoworkmilitia"),      // 0xb5
    Some("Battlestations"),         // 0xb6
    None,                           // 0xb7
    None,                           // 0xb8
    None,                           // 0xb9
    Some("Cantsee"),                // 0xba
    Some("Notliquidfirebldg"),      // 0xbb
    Some("Notethereal"),            // 0xbc
    Some("Needstealbuff"),          // 0xbd
    Some("Needmeleeattacker"),      // 0xbe
    Some("Needrangedattacker"),     // 0xbf
    Some("Needspecialattacker"),    // 0xc0
    Some("Needattacker"),           // 0xc1
    Some("Needcaster"),             // 0xc2
    Some("Needattackerorcaster"),   // 0xc3
    Some("Nopreservationtarget"),   // 0xc4
    Some("Canttransformitem"),      // 0xc5
    Some("Notmocunit"),             // 0xc6
    Some("Cantimpale"),             // 0xc7
    Some("Needpositivebuff"),       // 0xc8
    Some("Needposbufforsummoned"),  // 0xc9
    Some("Neednegativebuff"),       // 0xca
    Some("Absorbmana"),             // 0xcb
    Some("Cantfindcoupletarget"),   // 0xcc
    Some("Resistantskin"),          // 0xcd
    Some("Needsummoned"),           // 0xce
    Some("Cantsubmergethere"),      // 0xcf
    Some("Alreadydoomed"),          // 0xd0
    Some("Nomana"),                 // 0xd1
    Some("Cooldown"),               // 0xd2
    Some("Cantdropitem"),           // 0xd3
    Some("Canttakeitem"),           // 0xd4
    Some("Cantuseitem"),            // 0xd5
    Some("Notpowerup"),             // 0xd6
    Some("Itemcooldown"),           // 0xd7
    Some("Notonshoreline"),         // 0xd8
    Some("Notdisabledinventory"),   // 0xd9
    Some("Notinvulnerablespell"),   // 0xda
    Some("Replaceme"),              // 0xdb
];

#[test]
fn t00_anchor_pins() {
    assert_eq!(oe::FN_ERROR_KEY_TABLE, 0x6f35_3620);
    assert_eq!(oe::ERROR_KEY_JUMPTABLE, 0x6f35_3ed8);
    assert_eq!(oe::FN_KEY_DISPLAY, 0x6f35_0700);
    assert_eq!(oe::FN_ORDER_AGGREGATE, 0x6f27_65e0);
    assert_eq!(oe::FN_POINT_ORDER_PRIMITIVE, 0x6f68_06d0);
    assert_eq!(oe::FN_COMMAND_FEEDBACK_SOUND, 0x6f34_fc10);
    assert_eq!(oe::COMMAND_FEEDBACK_SWITCH_SITE, 0x6f34_fd0c);
    assert_eq!(oe::FN_RIGHT_CLICK_DISPATCH, 0x6f38_b940);
    assert_eq!(oe::FN_CURSOR_TINT, 0x6f36_d1a0);
    assert_eq!(oe::CURSOR_TINT_TABLE_ADDR, 0x6f98_dc24);
}

#[test]
fn t01_table_shape() {
    assert_eq!(oe::ERROR_KEY_TABLE.len(), 217);
    let non_null = oe::ERROR_KEY_TABLE.iter().filter(|k| k.is_some()).count();
    assert_eq!(non_null, 200, "非空串键恰 200");
    // 表内缺省(NULL)码＝索引回算与钉值序双断言
    let nulls: Vec<i32> = (0..217)
        .filter(|i| oe::ERROR_KEY_TABLE[*i].is_none())
        .map(|i| (i as i32) + oe::ERROR_KEY_TABLE_LO)
        .collect();
    assert_eq!(nulls, oe::ERROR_KEY_NULL_CODES.to_vec());
    assert_eq!(
        oe::ERROR_KEY_NULL_CODES,
        [
            0x15, 0x20, 0x45, 0x54, 0x55, 0x64, 0x65, 0x66, 0x68, 0x6b, 0x71, 0x7c, 0x92, 0x94,
            0xb7, 0xb8, 0xb9,
        ]
    );
    assert_eq!(oe::ERROR_KEY_TABLE_LO, 0x03);
    assert_eq!(oe::ERROR_KEY_TABLE_HI, 0xdb);
}

#[test]
fn t02_full_transcription() {
    // 逐项对拍：模块手抄表（摘要附录 B）vs keys_6f353620.txt 机械导出
    for i in 0..oe::ERROR_KEY_TABLE_LEN {
        assert_eq!(
            oe::ERROR_KEY_TABLE[i],
            EXPECTED_KEYS[i],
            "index {i} (code 0x{:02x})",
            i as i32 + 3
        );
    }
    assert_eq!(oe::ERROR_KEY_TABLE, EXPECTED_KEYS);
}

#[test]
fn t03_table_boundaries() {
    // 入表域两端
    assert_eq!(oe::error_string_key(0x03), Some("Nofood"));
    assert_eq!(oe::error_string_key(0xdb), Some("Replaceme"));
    // 下出界/上出界（无符号 ja 语义）
    assert_eq!(oe::error_string_key(0x02), None);
    assert_eq!(oe::error_string_key(0xdc), None, "0xdc-3=0xd9>0xd8 出界");
    // 0xdd＝出表（R395② 钉：0xda>0xd8→缺省返 0＝无文本无音效）
    assert_eq!(oe::error_string_key(0xdd), None);
    assert_eq!(oe::error_string_key(0x100), None);
    assert_eq!(oe::error_string_key(-1), None);
    // 钉值抽查（探针 S7 join 键族）
    assert_eq!(oe::error_string_key(0x04), Some("Invalidcontrolgroup"));
    assert_eq!(oe::error_string_key(0x08), Some("Nogold"));
    assert_eq!(oe::error_string_key(0x09), Some("Nolumber"));
    assert_eq!(oe::error_string_key(0x11), Some("Inventoryfull"));
    assert_eq!(oe::error_string_key(0x43), Some("Offblight"));
    assert_eq!(oe::error_string_key(0x44), Some("Cantplace"));
    assert_eq!(oe::error_string_key(0x47), Some("Tooclosetomine"));
    assert_eq!(oe::error_string_key(0x4d), Some("Cantroot"));
    assert_eq!(oe::error_string_key(0x57), Some("Cantpawn"));
    assert_eq!(oe::error_string_key(0x5a), Some("Nottownhall"));
    assert_eq!(oe::error_string_key(0x5b), Some("Notownportalhalls"));
    assert_eq!(oe::error_string_key(0xd1), Some("Nomana"));
    assert_eq!(oe::error_string_key(0x58), Some("Outofstock"));
    assert_eq!(oe::error_string_key(0xd8), Some("Notonshoreline"));
    // 17 缺省码逐项（探针 S7 断言集）
    for &code in oe::ERROR_KEY_NULL_CODES.iter() {
        assert_eq!(
            oe::error_string_key(code),
            None,
            "code 0x{code:02x} 应为表内缺省 NULL"
        );
    }
}

#[test]
fn t04_aggregate_empty_selection() {
    // V1 空选集→0xdd（[sel+0x20c]==0 je 直返；空链同返）
    let called = std::cell::Cell::new(0usize);
    let r = oe::aggregate_order_attempt(std::iter::empty::<u32>(), |_| {
        called.set(called.get() + 1);
        oe::ORDER_ACCEPTED
    });
    assert_eq!(r, oe::ORDER_UNRECOGNIZED);
    assert_eq!(called.get(), 0, "空选集不触点单原语");
    assert_eq!(oe::ORDER_UNRECOGNIZED, 0xdd);
    assert_eq!(oe::ORDER_ACCEPTED, 0);
    assert_eq!(oe::ORDER_CANT_PAWN, 0x57);
}

#[test]
fn t05_aggregate_first_accepted_short_circuit() {
    // V2 首员受理即返 0（xor edi,edi @0x6f276660＝后续员不触）
    let seen: std::cell::RefCell<Vec<u32>> = std::cell::RefCell::new(Vec::new());
    let r = oe::aggregate_order_attempt([10u32, 11, 12], |m| {
        seen.borrow_mut().push(m);
        if m == 10 {
            0
        } else {
            0xb9
        }
    });
    assert_eq!(r, oe::ORDER_ACCEPTED);
    assert_eq!(seen.into_inner(), vec![10], "受理即出·后续员不触");
}

#[test]
fn t06_aggregate_min_on_all_fail() {
    // V3 全员失败→最小返码（cmp/cmovl 有符号 @0x6f276652/54）
    let r = oe::aggregate_order_attempt([0u32, 1, 2], |m| match m {
        0 => 0xb9,
        1 => 0x62,
        _ => 0x57,
    });
    assert_eq!(r, 0x57);
    // 初值语义：失败码大于初值 0xdd 不降（cmovl 不动 edi）
    let r2 = oe::aggregate_order_attempt([0u32], |_| 0x100);
    assert_eq!(r2, oe::ORDER_UNRECOGNIZED);
    // 顺序无关
    let r3 = oe::aggregate_order_attempt([0u32, 1, 2], |m| match m {
        0 => 0x57,
        1 => 0xb9,
        _ => 0x62,
    });
    assert_eq!(r3, 0x57);
}

#[test]
fn t07_aggregate_single_member() {
    // V4 单员
    assert_eq!(oe::aggregate_order_attempt([0u32], |_| 0x57), 0x57);
    assert_eq!(oe::aggregate_order_attempt([0u32], |_| 0xdd), 0xdd);
    assert_eq!(oe::aggregate_order_attempt([0u32], |_| 0), 0);
    assert_eq!(oe::aggregate_order_attempt([0u32], |_| 0x03), 0x03);
}

#[test]
fn t08_feedback_delivery() {
    // 0xdd＝零提示（无串键→无文本无音效直退·R395②③）
    assert_eq!(
        oe::feedback_delivery(0xdd, true),
        oe::FeedbackDelivery {
            text_key: None,
            sound: false,
        }
    );
    // 0x57＝只交付串键（串键在案＋音效表无此码→sound_present=false 承载）
    assert_eq!(
        oe::feedback_delivery(0x57, false),
        oe::FeedbackDelivery {
            text_key: Some("Cantpawn"),
            sound: false,
        }
    );
    // 有串键＋调用方音效判定两面
    assert_eq!(
        oe::feedback_delivery(0x03, true),
        oe::FeedbackDelivery {
            text_key: Some("Nofood"),
            sound: true,
        }
    );
    assert_eq!(
        oe::feedback_delivery(0x03, false),
        oe::FeedbackDelivery {
            text_key: Some("Nofood"),
            sound: false,
        }
    );
    // 出表码一律零提示（sound=true 也不发）
    assert_eq!(
        oe::feedback_delivery(0xdc, true),
        oe::FeedbackDelivery {
            text_key: None,
            sound: false,
        }
    );
}

#[test]
fn t09_sender_kind_mapping() {
    assert_eq!(oe::sender_codes_for_kind(2, false), &[0xa00_11]);
    assert_eq!(oe::sender_codes_for_kind(2, true), &[0xa00_11]);
    assert_eq!(oe::sender_codes_for_kind(4, false), &[0xa00_12]);
    assert_eq!(oe::sender_codes_for_kind(6, false), &[0xa00_12]);
    assert_eq!(oe::sender_codes_for_kind(4, true), &[0xa00_14]);
    assert_eq!(oe::sender_codes_for_kind(6, true), &[0xa00_14]);
    // kind 0x100＝两发送体并存（臂选条件未证＝成对返回不择一）
    assert_eq!(
        oe::sender_codes_for_kind(0x100, false),
        &[0xa00_13, 0xa00_15]
    );
    assert_eq!(
        oe::sender_codes_for_kind(0x100, true),
        &[0xa00_13, 0xa00_15]
    );
    // 未证 kind＝空
    assert!(oe::sender_codes_for_kind(0, false).is_empty());
    assert!(oe::sender_codes_for_kind(1, true).is_empty());
    assert!(oe::sender_codes_for_kind(5, false).is_empty());
    assert!(oe::sender_codes_for_kind(0x101, false).is_empty());
    // 五码名（E-0210）
    assert_eq!(oe::sender_code_name(0xa00_11), Some("UnitOrderTargetPoint"));
    assert_eq!(oe::sender_code_name(0xa00_12), Some("UnitOrderTargetImage"));
    assert_eq!(
        oe::sender_code_name(0xa00_13),
        Some("UnitOrderTargetImage2")
    );
    assert_eq!(
        oe::sender_code_name(0xa00_14),
        Some("UnitOrderTargetImageFogged")
    );
    assert_eq!(
        oe::sender_code_name(0xa00_15),
        Some("UnitOrderTargetImageFogged2")
    );
    // 0xa0010 UnitOrderBasic 回落臂不建模（R396 勘误追记一：分派条件未证）
    assert_eq!(oe::sender_code_name(0xa00_10), None);
    // 五发送体锚（分派族尾 call 目标＋码＋名）
    assert_eq!(oe::SENDER_BODIES.len(), 5);
    assert_eq!(oe::SENDER_BODIES[0].body, 0x6f69_fcd0);
    assert_eq!(oe::SENDER_BODIES[1].body, 0x6f69_feb0);
    assert_eq!(oe::SENDER_BODIES[2].body, 0x6f69_fda0);
    assert_eq!(oe::SENDER_BODIES[3].body, 0x6f6a_0180);
    assert_eq!(oe::SENDER_BODIES[4].body, 0x6f6a_02b0);
}

#[test]
fn t10_cursor_tokens() {
    assert_eq!(
        oe::CURSOR_TOKENS,
        [
            "Normal",
            "Select",
            "Target",
            "TargetSelect",
            "InvalidTarget",
            "HoldItem",
            "Scroll",
            "Left",
            "Right",
            "Up",
            "Down",
        ]
    );
    // id 4..7 业务名钉值（R395④ 字节重证）
    assert_eq!(oe::cursor_token_for_id(4), Some("InvalidTarget"));
    assert_eq!(oe::cursor_token_for_id(5), Some("HoldItem"));
    assert_eq!(oe::cursor_token_for_id(6), Some("Scroll"));
    assert_eq!(oe::cursor_token_for_id(7), Some("Left"));
    // 其余 id↔token 对应未钉
    for id in [0u32, 1, 2, 3, 8, 9, 10, 11, 100] {
        assert_eq!(oe::cursor_token_for_id(id), None, "id {id} 未钉");
    }
}

#[test]
fn t11_cursor_tints() {
    // 表域 18 项（0x6f98dc24 起 3B/项·id*3 步进）
    assert_eq!(oe::CURSOR_TINT_TABLE_LEN, 18);
    let expected: [[u8; 3]; 9] = [
        [0xff, 0xff, 0xff],
        [0xff, 0xff, 0x00],
        [0xff, 0x00, 0x00],
        [0x00, 0xff, 0x00],
        [0xff, 0xff, 0xff],
        [0xff, 0xff, 0x00],
        [0xff, 0x00, 0x00],
        [0x00, 0xff, 0x00],
        [0xff, 0x0a, 0x20],
    ];
    for id in 0u32..9 {
        assert_eq!(oe::cursor_tint(id), Some(expected[id as usize]), "id {id}");
    }
    // id4..7 业务面钉值（R395④：id4=ffffff/id5=ffff00/id6=ff0000/id7=00ff00）
    assert_eq!(oe::cursor_tint(4), Some([0xff, 0xff, 0xff]));
    assert_eq!(oe::cursor_tint(5), Some([0xff, 0xff, 0x00]));
    assert_eq!(oe::cursor_tint(6), Some([0xff, 0x00, 0x00]));
    assert_eq!(oe::cursor_tint(7), Some([0x00, 0xff, 0x00]));
    // id9..17 表域内未钉＝沿留（探针只断言前 9 组）
    for id in 9u32..=17 {
        assert_eq!(oe::cursor_tint(id), None, "id {id} 未钉沿留");
    }
    // 出表域
    assert_eq!(oe::cursor_tint(18), None);
    assert_eq!(oe::cursor_tint(0xff), None);
    assert!(!oe::ERROR_TINTS_OPEN.is_empty());
}
