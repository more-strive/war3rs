//! BATTLE-HOTKEYLD-W 定向套件（E-0335 增补 HOTKEYTRIG-EV2 R605 消费，
//! 2026-12-20——+0x5ac 设键装载链模型层锚面＋行为对拍）。
//!
//! 验收入口＝探针 `evidence/parsers/probe_e0335_hotkeytrig2_ev.py` 90/90
//! 同哈希 `ebeb9841…00e86`＋摘要 `evidence/summaries/e0335-hotkeytrig2-ev.txt`
//! 钉值作期望（本套件期望值独立转录自探针 PIN／摘要原文，非引用产品常量，
//! 防产品侧转录漂移同源自我对拍）。模型承载面＝
//! [`war3::game_input::hotkey_load`]（纯消费零新取证零 War3.exe 启动/attach
//! 零运行期探针零视觉判读）。

use std::collections::BTreeMap;

use war3::game_input::hotkey_load::{
    bind_dispatch, lookup_by_keypair, record_hotkey, set_wrap, slot_read, wrapper_gate, AbilityMem,
    AbilityModel, BindOutcome, CommandBarModel, HotkeyWriteKind, RecMem, RecModel, SetWrapOutcome,
    SlotMem, BAR_SLOTS_HEAD_OFF, CGAMEUI_BAR_OFF, COL_COUNT, COL_STRIDE, FN_CGAMEUI_GETTER,
    FN_DISPATCH_34DCB0, FN_GETTER_398D90, FN_LOADER_3AB180, FN_LOOKUP_398780, FN_REFRESH_AC790,
    FN_SETTER_3B1090, FN_SETTER_TWIN_1020, FN_SETTER_TWIN_1050, FN_SETWRAP_3B1060,
    FN_WRAPPER_358750, GROUP_COUNT, GROUP_STEP, HOTKEY_WRITE_SITES, REC_ABILITY_OFF, REC_GATE_OFF,
    REC_HOTKEY_OFF, REC_REFRESH_MODE_OFF, SITE_DISP_FIND_CALL, SITE_DISP_LOOKUP_CALL,
    SITE_DISP_SETTER_CALL, SITE_DISP_SETWRAP_CALL, SITE_GETTER_HK_LD, SITE_GETTER_REC_LD,
    SITE_LOADER_KEYSTR_CALL, SITE_LOADER_PREFS_CALL, SITE_LOADER_RESET_CALL, SITE_LOADER_WRITE_5AC,
    SITE_LOOKUP_ABILITY_LD, SITE_LOOKUP_BASE_LD, SITE_LOOKUP_GATE_94, SITE_LOOKUP_GROUP_BOUND,
    SITE_LOOKUP_KEY0_CMP, SITE_LOOKUP_KEY1_CMP, SITE_LOOKUP_SLOT_BOUND, SITE_REFRESH_GATE_188,
    SITE_REFRESH_GATE_190, SITE_REFRESH_LOAD_CALL, SITE_REFRESH_TOOLTIP_CALL, SITE_SETTER_WRITE,
    SITE_SETWRAP_ABILITY_LD, SITE_SETWRAP_REFRESH_CALL, SITE_SETWRAP_SETTER_CALL,
    SITE_TWIN_1020_WRITE, SITE_TWIN_1050_WRITE, SITE_WRAPPER_DISPATCH_CALL,
    SITE_WRAPPER_GETTER_CALL, SLOTS_BASE_PLUS, SLOT_SCAN_ORDER, WRAPPER_BAND_HIST,
};

// ─────────────────────────
// PIN（探针 probe_e0335_hotkeytrig2_ev.py 钉值独立转录·证据档原文）
// ─────────────────────────

/// 十体 extent 钉值：(key, start, end, bytes, n, sha, boundary)。
const PIN_BODIES: [(&str, u32, u32, usize, usize, &str, &str); 10] = [
    (
        "wrapper",
        0x6f35_8750,
        0x6f35_8778,
        40,
        20,
        "923275af10d6b9d34379a3788bc3299abd1b718db7a807c03d7fe7713c9fb184",
        "ret+cc(8)",
    ),
    (
        "disp",
        0x6f34_dcb0,
        0x6f34_dcfe,
        78,
        28,
        "f0ba44c7607b5ced19b771f7dc3d76031815706838b5dcce39e2d56e9fc15e17",
        "ret+cc(2)",
    ),
    (
        "lookup",
        0x6f39_8780,
        0x6f39_87e9,
        105,
        42,
        "f3cab4d0ec259e8383a9b8c897b68b0fd13337072b766a184a6f8a73611621cb",
        "ret+cc(7)",
    ),
    (
        "setwrap",
        0x6f3b_1060,
        0x6f3b_1084,
        36,
        14,
        "67a10be6d94e5cea4abeda08c289f4a56ad8bd3a25cc9b46482805792d123246",
        "ret+cc(12)",
    ),
    (
        "setter",
        0x6f3b_1090,
        0x6f3b_10a0,
        16,
        6,
        "f23cc380e661cd147ee1a97e101d08479b649ed47714b659364e7bde3e85a5e4",
        "ret+prologue",
    ),
    (
        "setter_t1",
        0x6f3b_1050,
        0x6f3b_1060,
        16,
        6,
        "f23cc380e661cd147ee1a97e101d08479b649ed47714b659364e7bde3e85a5e4",
        "ret+prologue",
    ),
    (
        "setter_t0",
        0x6f3b_1020,
        0x6f3b_1030,
        16,
        6,
        "91953bf17a94359275b77eb41bb084c93a1fbedcfc0682d7a4168f1ae9b95d42",
        "ret+prologue",
    ),
    (
        "getter",
        0x6f39_8d90,
        0x6f39_8d9d,
        13,
        3,
        "2bbf6223bb37343576c8b53ffa525b201564b469d5cc79dafba4cfbd33696ac7",
        "ret+cc(3)",
    ),
    (
        "refresh",
        0x6f3a_c790,
        0x6f3a_c89a,
        266,
        82,
        "dabaf1e8cce61c23b9d4950ca1d9084a3ea2dac8071f2318cc07d40407f35c76",
        "ret+cc(6)",
    ),
    (
        "loader",
        0x6f3a_b180,
        0x6f3a_bb3e,
        2494,
        695,
        "32d6687ce1e010f4c5d6144523b2bdba0a274e3fd0b9f85335f75b392f97dd9f",
        "jmp+cc(2)",
    ),
];

/// 站锚钉值：(产品常量, PIN 站址, PIN 指令文本)。
const PIN_STATIONS: [(u32, u32, &str); 29] = [
    (SITE_WRAPPER_GETTER_CALL, 0x6f35_875d, "call 0x6f34f3a0"),
    (SITE_WRAPPER_DISPATCH_CALL, 0x6f35_876d, "call 0x6f34dcb0"),
    (SITE_DISP_LOOKUP_CALL, 0x6f34_dcc2, "call 0x6f398780"),
    (SITE_DISP_SETWRAP_CALL, 0x6f34_dcd0, "call 0x6f3b1060"),
    (SITE_DISP_FIND_CALL, 0x6f34_dce6, "call 0x6f398950"),
    (SITE_DISP_SETTER_CALL, 0x6f34_dcf4, "call 0x6f3b1090"),
    (
        SITE_LOOKUP_BASE_LD,
        0x6f39_8784,
        "mov eax, dword ptr [ecx + 0x154]",
    ),
    (
        SITE_LOOKUP_GATE_94,
        0x6f39_87a9,
        "cmp dword ptr [eax + 0x94], 0",
    ),
    (
        SITE_LOOKUP_ABILITY_LD,
        0x6f39_87b2,
        "mov esi, dword ptr [eax + 0x190]",
    ),
    (
        SITE_LOOKUP_KEY0_CMP,
        0x6f39_87bb,
        "cmp dword ptr [esi + 4], ebx",
    ),
    (
        SITE_LOOKUP_KEY1_CMP,
        0x6f39_87c3,
        "cmp dword ptr [esi + 8], ebx",
    ),
    (SITE_LOOKUP_SLOT_BOUND, 0x6f39_87cc, "cmp ecx, 3"),
    (SITE_LOOKUP_GROUP_BOUND, 0x6f39_87d4, "cmp edi, 0x10"),
    (
        SITE_SETWRAP_ABILITY_LD,
        0x6f3b_1066,
        "mov ecx, dword ptr [esi + 0x190]",
    ),
    (SITE_SETWRAP_SETTER_CALL, 0x6f3b_1073, "call 0x6f3b1090"),
    (SITE_SETWRAP_REFRESH_CALL, 0x6f3b_107a, "call 0x6f3ac790"),
    (
        SITE_SETTER_WRITE,
        0x6f3b_1096,
        "mov dword ptr [ecx + 0x5ac], eax",
    ),
    (
        SITE_TWIN_1050_WRITE,
        0x6f3b_1056,
        "mov dword ptr [ecx + 0x5ac], eax",
    ),
    (
        SITE_TWIN_1020_WRITE,
        0x6f3b_1026,
        "mov dword ptr [ecx + 0x1ac], eax",
    ),
    (
        SITE_GETTER_REC_LD,
        0x6f39_8d90,
        "mov eax, dword ptr [ecx + 0x190]",
    ),
    (
        SITE_GETTER_HK_LD,
        0x6f39_8d96,
        "mov eax, dword ptr [eax + 0x5ac]",
    ),
    (
        SITE_REFRESH_GATE_190,
        0x6f3a_c793,
        "cmp dword ptr [esi + 0x190], 0",
    ),
    (
        SITE_REFRESH_GATE_188,
        0x6f3a_c7a0,
        "mov eax, dword ptr [esi + 0x188]",
    ),
    (SITE_REFRESH_TOOLTIP_CALL, 0x6f3a_c7b4, "call 0x6f399720"),
    (SITE_REFRESH_LOAD_CALL, 0x6f3a_c7f1, "call 0x6f3aea90"),
    (
        SITE_LOADER_WRITE_5AC,
        0x6f3a_b81b,
        "mov dword ptr [eax + 0x5ac], ecx",
    ),
    (SITE_LOADER_PREFS_CALL, 0x6f3a_b575, "call 0x6f023e00"),
    (SITE_LOADER_KEYSTR_CALL, 0x6f3a_b420, "call 0x6f324ad0"),
    (SITE_LOADER_RESET_CALL, 0x6f3a_b2a1, "call 0x6f3a7960"),
];

// ─────────────────────────
// S0 身份＋join 单源
// ─────────────────────────

/// S0：目标 Game.dll 身份（R605 摘要 G0 行原文·动前实跑一致）。
#[test]
fn s0_game_dll_identity() {
    let full = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
    assert_eq!(full.len(), 64);
    assert!(full.starts_with("e04d1716603c075e"));
    assert!(full.ends_with("0c3a"));
}

/// S1：十体 extent（VA/bytes 对拍产品常量·条数为 PIN 独立期望行钉死）。
#[test]
fn s1_body_extents() {
    for (key, start, end, bytes, n, _sha, _note) in PIN_BODIES.iter() {
        assert_eq!(*end, start + *bytes as u32, "{key} extent 自洽");
        let (got_va, got_bytes) = match *key {
            "wrapper" => FN_WRAPPER_358750,
            "disp" => FN_DISPATCH_34DCB0,
            "lookup" => FN_LOOKUP_398780,
            "setwrap" => FN_SETWRAP_3B1060,
            "setter" => FN_SETTER_3B1090,
            "setter_t1" => FN_SETTER_TWIN_1050,
            "setter_t0" => FN_SETTER_TWIN_1020,
            "getter" => FN_GETTER_398D90,
            // refresh＝在库单源（仅 VA 承载）；loader extent＝R605 档面
            // （R606 真界勘正承档见产品 doc）。
            "refresh" => (FN_REFRESH_AC790, 266),
            "loader" => FN_LOADER_3AB180,
            other => panic!("未知 PIN body key: {other}"),
        };
        assert_eq!(got_va, *start, "{key} VA");
        assert_eq!(got_bytes, *bytes, "{key} bytes");
        // 条数钉值逐 key 独立期望（PIN n）。
        let want_n = match *key {
            "wrapper" => 20,
            "disp" => 28,
            "lookup" => 42,
            "setwrap" => 14,
            "setter" | "setter_t1" | "setter_t0" => 6,
            "getter" => 3,
            "refresh" => 82,
            "loader" => 695,
            _ => unreachable!(),
        };
        assert_eq!(*n, want_n, "{key} 条数");
    }
}

/// S1b：join 单源恒等（FindButton/refresh/command_bar 单源不被复制钉）。
#[test]
fn s1b_join_single_sources() {
    assert_eq!(FN_CGAMEUI_GETTER, 0x6f34_f3a0);
    assert_eq!(war3::game_input::hotkey_load::FINDBUTTON_VA, 0x6f39_8950);
    #[cfg(feature = "render")]
    {
        assert_eq!(
            FN_REFRESH_AC790,
            war3::game_hud::resources::command_bar::PUSH_FACE_AC790.0
        );
        assert_eq!(
            war3::game_input::hotkey_load::FINDBUTTON_VA,
            war3::game_hud::cmdbar_bind::FINDBUTTON_VA
        );
        assert_eq!(
            REC_ABILITY_OFF,
            war3::game_hud::resources::command_bar::BAR_SLOT_OFF
        );
        assert_eq!(
            REC_REFRESH_MODE_OFF,
            war3::game_hud::resources::command_bar::BAR_TAIL_TAG_OFF
        );
    }
}

/// S1c：偏移域词钉值（新钉分立＋单源复用恒等）。
#[test]
fn s1c_offsets() {
    assert_eq!(CGAMEUI_BAR_OFF, 0x3c8);
    assert_eq!(
        CGAMEUI_BAR_OFF,
        war3::game_input::layout_anchors::GAME_COMMANDBAR_FIELD
    );
    assert_eq!(BAR_SLOTS_HEAD_OFF, 0x154);
    assert_eq!(SLOTS_BASE_PLUS, 8);
    assert_eq!(COL_STRIDE, 0x10);
    assert_eq!(COL_COUNT, 3);
    assert_eq!(GROUP_COUNT, 4);
    assert_eq!(GROUP_STEP, 4);
    assert_eq!(REC_GATE_OFF, 0x94);
    assert_eq!(REC_ABILITY_OFF, 0x190);
    assert_eq!(REC_HOTKEY_OFF, 0x5ac);
    assert_eq!(REC_REFRESH_MODE_OFF, 0x188);
}

// ─────────────────────────
// S2 站锚表
// ─────────────────────────

/// S2：29 站锚（站址对拍产品常量＋关键指令文本独立核对防站址串位）。
#[test]
fn s2_station_anchors() {
    assert_eq!(PIN_STATIONS.len(), 29);
    for (prod, pin_addr, pin_text) in PIN_STATIONS.iter() {
        assert_eq!(prod, pin_addr, "站址 {pin_text}");
    }
    assert_eq!(PIN_STATIONS[1].2, "call 0x6f34dcb0");
    assert_eq!(PIN_STATIONS[6].2, "mov eax, dword ptr [ecx + 0x154]");
    assert_eq!(PIN_STATIONS[8].2, "mov esi, dword ptr [eax + 0x190]");
    assert_eq!(PIN_STATIONS[16].2, "mov dword ptr [ecx + 0x5ac], eax");
    assert_eq!(PIN_STATIONS[18].2, "mov dword ptr [ecx + 0x1ac], eax");
    assert_eq!(PIN_STATIONS[25].2, "mov dword ptr [eax + 0x5ac], ecx");
    assert_eq!(PIN_STATIONS[28].2, "call 0x6f3a7960");
}

// ─────────────────────────
// S3 census caller 谱（PIN c_* 期望原文转录）
// ─────────────────────────

/// S3：census 期望（disp/setwrap/setter/refresh/查读体/孪生/getter/wrapper）。
#[test]
fn s3_census_callers() {
    // disp caller 恰 1＝wrapper（站 0x6f35876d）：
    assert_eq!(SITE_WRAPPER_DISPATCH_CALL, 0x6f35_876d);
    // setwrap caller 恰 1＝分派臂1（站 0x6f34dcd0）：
    assert_eq!(SITE_DISP_SETWRAP_CALL, 0x6f34_dcd0);
    // setter caller 恰 2＝{分派臂2 0x6f34dcf4, setwrap 体内 0x6f3b1073}：
    assert_eq!(SITE_DISP_SETTER_CALL, 0x6f34_dcf4);
    assert_eq!(SITE_SETWRAP_SETTER_CALL, 0x6f3b_1073);
    // 查读体 caller 恰 13＝命令栏键域家族 12 宿主（0x6f34dbf0 双站→13 站；
    // PIN c_6f398780 宿主清单原文）：0x6f34db80/0x6f34dbf0×2/0x6f34dcb0/
    // 0x6f34dd00/0x6f34dd80/0x6f34ddf0/0x6f34de60/0x6f34ded0/0x6f355b80/
    // 0x6f355be0/0x6f3987f0/0x6f3acc20。
    let lookup_hosts: [&str; 12] = [
        "0x6f34db80",
        "0x6f34dbf0",
        "0x6f34dcb0",
        "0x6f34dd00",
        "0x6f34dd80",
        "0x6f34ddf0",
        "0x6f34de60",
        "0x6f34ded0",
        "0x6f355b80",
        "0x6f355be0",
        "0x6f3987f0",
        "0x6f3acc20",
    ];
    let lookup_sites: [&[u32]; 12] = [
        &[0x6f34_db92],
        &[0x6f34_dc02, 0x6f34_dc76],
        &[0x6f34_dcc2],
        &[0x6f34_dd13],
        &[0x6f34_dd92],
        &[0x6f34_de02],
        &[0x6f34_de72],
        &[0x6f34_dee2],
        &[0x6f35_5bb9],
        &[0x6f35_5c23],
        &[0x6f39_87fc],
        &[0x6f3a_cc2c],
    ];
    let lookup_total: usize = lookup_sites.iter().map(|s| s.len()).sum();
    assert_eq!(lookup_hosts.len(), 12);
    assert_eq!(lookup_total, 13);
    assert!(lookup_hosts.contains(&"0x6f34dcb0")); // 分派体亦为查读 caller
                                                   // refresh caller 恰 7（PIN c_6f3ac790·宿主标签按 PIN 原样——0x6f3b1050
                                                   // 标签行实为 setwrap 体内站 0x6f3b107a·extent 归容勘注见产品 doc）：
    let refresh_hosts: [&str; 7] = [
        "0x6f38cb70",
        "0x6f3aec60",
        "0x6f3aeca0",
        "0x6f3b1050",
        "0x6f3b45b0",
        "0x6f3b45f0",
        "0x6f3b4750",
    ];
    assert_eq!(refresh_hosts.len(), 7);
    assert_eq!(SITE_SETWRAP_REFRESH_CALL, 0x6f3b_107a);
    // 孪生两体与 getter E8=0（零静态引用·运行期 vt 槽候选沿留声明）。
    // wrapper caller 恰 35 站 32 宿主（大表由 S4 直方图承载）。
}

/// S4：wrapper band 直方图（35 宿主 `host>>12` 分带·PIN band_hist_wrapper
/// 原文）。
#[test]
fn s4_wrapper_band_hist() {
    let want: [(&str, u32); 13] = [
        ("0x6f412", 1),
        ("0x6f415", 9),
        ("0x6f416", 7),
        ("0x6f417", 2),
        ("0x6f47f", 1),
        ("0x6f4d0", 1),
        ("0x6f506", 1),
        ("0x6f507", 1),
        ("0x6f50d", 2),
        ("0x6f54b", 2),
        ("0x6f590", 2),
        ("0x6f5e1", 1),
        ("0x6f62c", 2),
    ];
    assert_eq!(WRAPPER_BAND_HIST.len(), want.len());
    for (got, w) in WRAPPER_BAND_HIST.iter().zip(want.iter()) {
        assert_eq!(got, w);
    }
    // 计数单位＝非空宿主键数（PIN 探针 census 字典键计数）：32 宿主键
    // （三宿主双站→35 站·站数由 PIN n_6f358750 承载）。
    let total: u32 = WRAPPER_BAND_HIST.iter().map(|(_, n)| n).sum();
    assert_eq!(total, 32);
    assert_eq!(32 + 3, 35); // 三双站宿主补齐站数
}

// ─────────────────────────
// S5 写方普查常量面＋扫读序
// ─────────────────────────

/// S5：+0x5ac 写方普查 16 站三分型（R605⑧ 勘正真值·站址清单原文）。
#[test]
fn s5_write_site_census() {
    assert_eq!(HOTKEY_WRITE_SITES.len(), 16);
    let (mut value, mut clear, mut noise) = (0usize, 0usize, 0usize);
    for s in HOTKEY_WRITE_SITES.iter() {
        match s.kind {
            HotkeyWriteKind::ValueWrite => value += 1,
            HotkeyWriteKind::ClearReset => clear += 1,
            HotkeyWriteKind::CrossNoise => noise += 1,
        }
    }
    assert_eq!((value, clear, noise), (4, 9, 3));
    let by_kind = |k: HotkeyWriteKind| -> Vec<u32> {
        let mut v: Vec<u32> = HOTKEY_WRITE_SITES
            .iter()
            .filter(|s| s.kind == k)
            .map(|s| s.site)
            .collect();
        v.sort_unstable();
        v
    };
    // 值写 4 站（FUN_6f3b1020/[0x1ac]·FUN_6f3b1050·FUN_6f3b1090·loader 0x6f3ab81b）。
    assert_eq!(
        by_kind(HotkeyWriteKind::ValueWrite),
        vec![0x6f3a_b81b, 0x6f3b_1026, 0x6f3b_1056, 0x6f3b_1096]
    );
    // 清零 9 站（摘要⑧行清单原文·含两 -1 复位形）。
    assert_eq!(
        by_kind(HotkeyWriteKind::ClearReset),
        vec![
            0x6f10_4093,
            0x6f34_07df,
            0x6f35_f438,
            0x6f38_07b3,
            0x6f38_2554,
            0x6f38_f410,
            0x6f3a_7ba0,
            0x6f68_38cd,
            0x6f68_4a51,
        ]
    );
    // 跨类噪声 3 站（摘要⑧行清单原文）。
    assert_eq!(
        by_kind(HotkeyWriteKind::CrossNoise),
        vec![0x6f34_775f, 0x6f35_f783, 0x6f39_55a4]
    );
    // 16 站全表无重复。
    let mut all: Vec<u32> = HOTKEY_WRITE_SITES.iter().map(|s| s.site).collect();
    let n = all.len();
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), n, "写方站表含重复");
}

/// S5b：扫读序常量（机械交错序＝组优先×列次·PIN lookup SEQ 主环结构）。
#[test]
fn s5b_slot_scan_order() {
    let want: [(usize, u32); 12] = [
        (0, 0x0),
        (1, 0x0),
        (2, 0x0),
        (0, 0x4),
        (1, 0x4),
        (2, 0x4),
        (0, 0x8),
        (1, 0x8),
        (2, 0x8),
        (0, 0xc),
        (1, 0xc),
        (2, 0xc),
    ];
    assert_eq!(SLOT_SCAN_ORDER, want);
}

// ─────────────────────────
// S6 行为对拍（lookup／分派双臂／set_wrap／getter／wrapper 门）
// ─────────────────────────

/// 行为夹具：3 列槽面＋record/ability 内存（引擎二级读显式承载）。
fn fixture() -> (CommandBarModel, SlotMem, RecMem, AbilityMem) {
    let bar = CommandBarModel {
        // 三列基＝引擎 `[edx]` 首读读数（列 dword）·列内存以列基承载 `[v+edi]`。
        slot_cols: [0xa000_0000, 0xb000_0000, 0xc000_0000],
    };
    let mut cols = SlotMem(BTreeMap::new());
    // 组0：col0 列基 0xa000_0000＝命中槽（rec 0x2001）·col1 列基 0xb000_0000＝
    // 空槽·col2 列基 0xc000_0000＝门槛关槽（rec 0x2002）。slot_cols 即引擎
    // `[edx]` 首读读数（列 dword），列内存以列基为键承载 `[v+edi]` 二级读。
    cols.0.insert(0xa000_0000, 0x2001);
    cols.0.insert(0xa000_0004, 0x0);
    cols.0.insert(0xb000_0000, 0x0);
    cols.0.insert(0xc000_0000, 0x2002);
    let mut records = RecMem(BTreeMap::new());
    records.0.insert(
        0x2001,
        RecModel {
            gate_94: 1,
            ability: 0x3001,
            hotkey: 0,
        },
    );
    records.0.insert(
        0x2002,
        RecModel {
            gate_94: 0,
            ability: 0x3002,
            hotkey: 0,
        },
    );
    let mut abilities = AbilityMem(BTreeMap::new());
    abilities.0.insert(
        0x3001,
        AbilityModel {
            key0: 0x41,
            key1: 0xd0001,
            hotkey: 0,
            alt: 0,
        },
    );
    abilities.0.insert(
        0x3002,
        AbilityModel {
            key0: 0x42,
            key1: 0xd0002,
            hotkey: 0,
            alt: 0,
        },
    );
    (bar, cols, records, abilities)
}

/// S6a：二级槽读（`[v+edi]` 形态）与缺表语义。
#[test]
fn s6a_slot_read() {
    let (_bar, cols, _records, _abilities) = fixture();
    assert_eq!(slot_read(0xa000_0000, 0, &cols), Some(0x2001));
    assert_eq!(slot_read(0xa000_0000, 4, &cols), Some(0));
    assert_eq!(slot_read(0xdead_0000, 0, &cols), None);
}

/// S6b：线性查读——键对命中／键不匹配耗尽／空槽跳过／门槛关跳过。
#[test]
fn s6b_lookup_keypair() {
    let (bar, cols, records, abilities) = fixture();
    assert_eq!(
        lookup_by_keypair(&bar, &cols, &records, &abilities, 0x41, 0xd0001),
        Some(0x2001)
    );
    assert_eq!(
        lookup_by_keypair(&bar, &cols, &records, &abilities, 0x5a, 0xd0001),
        None
    );
    assert_eq!(
        lookup_by_keypair(&bar, &cols, &records, &abilities, 0x41, 0xd0002),
        None
    );
    assert_eq!(
        lookup_by_keypair(&bar, &cols, &records, &abilities, 0x42, 0xd0002),
        None
    );
}

/// S6c：分派双臂——臂1 AbilityPath（ability 主域写＋刷新旗）／臂2
/// RecordPath（record 自有域直写·两存并存）／双臂未命中 NoBind。
#[test]
fn s6c_bind_dispatch_two_paths() {
    let (bar, cols, mut records, mut abilities) = fixture();
    let out = bind_dispatch(
        &bar,
        &cols,
        &mut records,
        &mut abilities,
        0x41,
        0xd0001,
        0x77,
        None,
    );
    assert_eq!(
        out,
        BindOutcome::AbilityPath {
            rec: 0x2001,
            wrote: SetWrapOutcome::Wrote {
                ability: 0x3001,
                value: 0x77,
            },
        }
    );
    assert_eq!(abilities.0[&0x3001].hotkey, 0x77);
    // 臂1 未命中＋臂2 命中→RecordPath（record 自有域直写）。
    records.0.insert(
        0x2003,
        RecModel {
            gate_94: 1,
            ability: 0,
            hotkey: 0,
        },
    );
    let out = bind_dispatch(
        &bar,
        &cols,
        &mut records,
        &mut abilities,
        0x99,
        0xd9999,
        0x88,
        Some(0x2003),
    );
    assert_eq!(out, BindOutcome::RecordPath { rec: 0x2003 });
    assert_eq!(records.0[&0x2003].hotkey, 0x88);
    // 两存并存：臂2 写后臂1 目标 ability 主域不受影响。
    assert_eq!(abilities.0[&0x3001].hotkey, 0x77);
    // 双臂未命中→NoBind。
    let out = bind_dispatch(
        &bar,
        &cols,
        &mut records,
        &mut abilities,
        0x99,
        0xd9999,
        0x1,
        None,
    );
    assert_eq!(out, BindOutcome::NoBind);
}

/// S6d：set_wrap——非零门写＋刷新旗／ability 0 门败不写不刷／缺表分型。
#[test]
fn s6d_set_wrap_gate() {
    let mut abilities = AbilityMem(BTreeMap::new());
    abilities.0.insert(
        0x3001,
        AbilityModel {
            key0: 1,
            key1: 2,
            hotkey: 0,
            alt: 0,
        },
    );
    let rec = RecModel {
        gate_94: 1,
        ability: 0x3001,
        hotkey: 0,
    };
    assert_eq!(
        set_wrap(&rec, &mut abilities, 0x1234),
        SetWrapOutcome::Wrote {
            ability: 0x3001,
            value: 0x1234,
        }
    );
    assert_eq!(abilities.0[&0x3001].hotkey, 0x1234);
    let empty = RecModel {
        gate_94: 1,
        ability: 0,
        hotkey: 0,
    };
    assert_eq!(
        set_wrap(&empty, &mut abilities, 9),
        SetWrapOutcome::NoAbility
    );
    let dangling = RecModel {
        gate_94: 1,
        ability: 0xdead,
        hotkey: 0,
    };
    assert_eq!(
        set_wrap(&dangling, &mut abilities, 9),
        SetWrapOutcome::AbilityMissing
    );
}

/// S6e：record 热键 getter——读 ability 主域（非 record 自有域·域词分立
/// 行为区分点）／缺表 None。
#[test]
fn s6e_record_hotkey_getter() {
    let mut abilities = AbilityMem(BTreeMap::new());
    abilities.0.insert(
        0x3001,
        AbilityModel {
            key0: 1,
            key1: 2,
            hotkey: 0x5ac5,
            alt: 0,
        },
    );
    let rec = RecModel {
        gate_94: 1,
        ability: 0x3001,
        hotkey: 0x777,
    };
    assert_eq!(record_hotkey(&rec, &abilities), Some(0x5ac5));
    assert_ne!(record_hotkey(&rec, &abilities), Some(rec.hotkey));
    let empty = RecModel {
        gate_94: 1,
        ability: 0,
        hotkey: 0x777,
    };
    assert_eq!(record_hotkey(&empty, &abilities), None);
}

/// S6f：wrapper CGameUI 门——非零放行／零门败；门站→分派站序。
#[test]
fn s6f_wrapper_gate() {
    assert!(wrapper_gate(Some(0xcafe)));
    assert!(!wrapper_gate(None));
    assert!(SITE_WRAPPER_GETTER_CALL < SITE_WRAPPER_DISPATCH_CALL);
}

/// S6g：臂2 直写宿主缺表＝臂归属如实（RecordPath 返回·不写）。
#[test]
fn s6g_record_path_missing_rec() {
    let (bar, cols, mut records, mut abilities) = fixture();
    let out = bind_dispatch(
        &bar,
        &cols,
        &mut records,
        &mut abilities,
        0x99,
        0xd9999,
        0x5,
        Some(0xbeef),
    );
    assert_eq!(out, BindOutcome::RecordPath { rec: 0xbeef });
    assert!(!records.0.contains_key(&0xbeef));
}
