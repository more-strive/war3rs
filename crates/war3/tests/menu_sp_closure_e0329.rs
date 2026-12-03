//! E-0329 单人菜单收官五项尾项闭合验收套件（M22-W 纯消费写码窗，2026-12-03）。
//!
//! 覆盖契约：
//! - T0: E-0329 静态与 Unicorn 真字节摘要 SHA-256 钉死；
//! - T1 (C1): `Campaigns.w3p` 纯文本 INI 读写、4 组 `%I64d` 往返、逗号自动双引号、`Profile%d` 扫描、`PROFILE_NEEDDISKSPACE`；
//! - T2 (C2): `CustomCampaign` OK 空选弹 `NETERROR_NOCAMPAIGNSELECTED`、选 `.w3n` 写 `DAT_6fbe5388`+`-3` 哨兵、
//!   `%s_%s` 进度键、`unlocked || (visible & 1)` 任务列表构造、切屏 7 与 Cancel `(DAT_6fbe5388[0]!=0)*2+4` 分叉；
//! - T3 (C3): `ViewReplay` `.w3g` 与 `LoadSaved` `.w3z` 元数据直读填入 `MapInfoPane`、`NumPlayersValue` 与 `SetMapPath` 脏标；
//! - T4 (C4): `war3map.mmp` 二进制解析、`tint_bgra_u32` 4 组＋`overlay_mmp_icons_bgra` 8 组真字节像素向量逐字节对拍；
//! - T5 (C5): `FUN_6f282960` 1,600 组穷举权限矩阵逐位一致＋外层 `[CPlayerSlot+0x190]` 门＋越界/invalid 门。

use std::collections::BTreeMap;
use std::path::Path;

use war3::glue::campaign::{
    build_custom_campaign_mission_items, campaign_cancel_target, campaigns_w3p_path,
    custom_campaign_progress_key, find_first_free_profile_slot, format_mask_i64_decimal,
    parse_mask_i64_decimal, profile_dir_path, profile_slot_name, w3n_stem, CampaignCatalog,
    CampaignProfileIni, CampaignProgress, CustomCampaignProgressEntry, CAMPAIGNS_W3P_NAME,
    CAMPAIGNS_W3V_NAME, CUSTOM_CAMPAIGN_SENTINEL, DEFAULT_LOCKED_INITIAL_MASK,
    DEFAULT_OPEN_INITIAL_MASK, ITEM_TYPE_MISSION_MAP, NETERROR_NOCAMPAIGNSELECTED_KEY,
    PROFILE_NEEDDISKSPACE_KEY,
};
use war3::glue::mapinfo::{
    mmp_art_key, overlay_mmp_icons_bgra, parse_mmp_bytes, tint_bgra_u32, MapInfoPaneState,
    MmpIconRecord, MMP_ARCHIVE_ENTRY, MMP_ICON_ART_KEYS, MMP_ICON_PIXELS,
    MMP_WORLD_EDIT_ART_SECTION,
};
use war3::glue::maplist::FilterMode;
use war3::glue::screenmgr::GlueMgr;
use war3::glue::slot_perm::{
    player_slot_control_enabled, player_slot_control_mask, PlayerSlotControl, SlotPermissionContext,
};
use war3::glue::sp_meta::{
    decode_w3g_stat_string, encode_w3g_stat_string, extract_w3g_metadata, extract_w3z_metadata,
    parse_decoded_stat_map_and_host,
};
use war3::glue::teamsetup::SlotRecord9B;
use war3::glue::w3f::parse_w3f_bytes;
use war3::menuflow::campaign::CampaignRuntimeState;
use war3::menuflow::maplist::SkirmishMapListState;
use war3::replay::{W3gBuilder, MAGIC_PX3W};
use war3::save::{write_savegame, ClockFace, MapSessionFace, SavegameContent, SlotRecordFace};

const EXPECTED_STATIC_SUMMARY_SHA256: &str =
    "dffd5ac926f739399946fd17272ceac5efcac15cb91aca32e80755e39f87a107";
const EXPECTED_EMU_SUMMARY_SHA256: &str =
    "24e4502dd8bff6bc87d86f88724fd3b08403862427a9e182497d16c15d5639df";

/// 标准 FIPS 180-4 SHA-256（零外部依赖，用于摘要与像素向量逐字节校验）。
fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64) * 8;
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes(chunk[i * 4..i * 4 + 4].try_into().unwrap());
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    let mut out = String::with_capacity(64);
    for word in h {
        out.push_str(&format!("{word:08x}"));
    }
    out
}

fn repo_root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .to_path_buf()
}

fn sample_w3f_bytes() -> Vec<u8> {
    let mut b = Vec::new();
    b.extend_from_slice(&1u32.to_le_bytes()); // version = 1
    b.extend_from_slice(&9u32.to_le_bytes()); // save_count = 9
    b.extend_from_slice(&6059u32.to_le_bytes()); // editor_version
    b.extend_from_slice(b"Exodus of the Horde\0");
    b.extend_from_slice(b"Normal\0");
    b.extend_from_slice(b"Blizzard\0");
    b.extend_from_slice(b"Custom campaign test description.\0");
    b.extend_from_slice(&1u32.to_le_bytes()); // flags = variable difficulty
    b.extend_from_slice(&0i32.to_le_bytes()); // bg_screen_index
    b.extend_from_slice(b"CustomCampaignBg.mdx\0");
    b.extend_from_slice(b"\0"); // minimap_path
    b.extend_from_slice(&0i32.to_le_bytes()); // ambient_sound_index
    b.extend_from_slice(b"\0");
    // v1 fog 6 fields
    b.extend_from_slice(&0i32.to_le_bytes());
    b.extend_from_slice(&0.0f32.to_le_bytes());
    b.extend_from_slice(&1000.0f32.to_le_bytes());
    b.extend_from_slice(&0.1f32.to_le_bytes());
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(&0i32.to_le_bytes());
    // 3 buttons: btn0 visible=1, btn1 visible=0 (unlocked in progress), btn2 visible=0 (locked)
    b.extend_from_slice(&3i32.to_le_bytes());
    b.extend_from_slice(&1u32.to_le_bytes());
    b.extend_from_slice(b"Prologue\0Chasing Visions\0Orc01.w3x\0");
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(b"Chapter One\0Departures\0Orc02.w3x\0");
    b.extend_from_slice(&0u32.to_le_bytes());
    b.extend_from_slice(b"Chapter Two\0Hidden Mission\0Orc03.w3x\0");
    // 0 maps
    b.extend_from_slice(&0i32.to_le_bytes());
    b
}

/// 摘要锚字节取 git blob（`git show HEAD:`）而非工作树副本：本机
/// `core.autocrlf=true` 时 pull 重检出的工作树副本会被 smudge 成 CRLF、
/// 哈希随之漂移（2026-12-03 实证：blob 与锚一致而工作树副本差）；
/// 共享文档口径＝「从 `git show HEAD:path` 出发」。
fn summary_blob(rel: &str) -> Vec<u8> {
    let out = std::process::Command::new("git")
        .current_dir(repo_root())
        .args(["show", &format!("HEAD:{rel}")])
        .output()
        .expect("git show 摘要 blob");
    assert!(out.status.success(), "git show HEAD:{rel} 失败");
    out.stdout
}

#[test]
fn t0_e0329_summary_sha256_anchors() {
    let static_bytes = summary_blob("evidence/summaries/e0329-menu-sp-closure-static.txt");
    let emu_bytes = summary_blob("evidence/summaries/e0329-menu-sp-closure-emu.txt");
    assert_eq!(sha256_hex(&static_bytes), EXPECTED_STATIC_SUMMARY_SHA256);
    assert_eq!(sha256_hex(&emu_bytes), EXPECTED_EMU_SUMMARY_SHA256);
}

#[test]
fn t1_c1_campaigns_w3p_ini_roundtrip_and_disk_gate() {
    assert_eq!(CAMPAIGNS_W3P_NAME, "Campaigns.w3p");
    assert_eq!(CAMPAIGNS_W3V_NAME, "Campaigns.w3v");
    assert_ne!(CAMPAIGNS_W3P_NAME, CAMPAIGNS_W3V_NAME);

    // FUN_6f20db00 1..=99999 空位扫描与路径拼接
    let slot = find_first_free_profile_slot(|idx| idx < 3).expect("free slot");
    assert_eq!(slot, 3);
    assert_eq!(profile_slot_name(slot), "Profile3");
    let pdir = profile_dir_path("C:\\Warcraft III\\", slot);
    assert_eq!(pdir, "C:\\Warcraft III\\Save\\Profile3");
    assert_eq!(
        campaigns_w3p_path(&pdir),
        "C:\\Warcraft III\\Save\\Profile3\\Campaigns.w3p"
    );

    // 4 组 %I64d 有符号十进制真字节往返（E-0329 Q1-RT-*）
    let rt_vecs = [
        (DEFAULT_OPEN_INITIAL_MASK, "-4035225266123964415"),
        (DEFAULT_LOCKED_INITIAL_MASK, "576460752303423488"),
        (0u64, "0"),
        (u64::MAX, "-1"),
    ];
    for (mask, exp_s) in rt_vecs {
        let s = format_mask_i64_decimal(mask);
        assert_eq!(s, exp_s);
        assert_eq!(parse_mask_i64_decimal(&s), mask);
    }

    // 整档案序列化：逗号自动加双引号、磁盘门 PROFILE_NEEDDISKSPACE、磁盘读写往返
    let cat_txt = "\
[Index]
CampaignList=NightElfExp,HumanExp
[NightElfExp]
Header=Sentinel
Name=Terror of the Tides
DefaultOpen=1
[HumanExp]
Header=Alliance
Name=Curse of the Blood Elves
DefaultOpen=0
";
    let catalog = CampaignCatalog::parse(cat_txt);
    let mut progress = CampaignProgress::new_for_profile("Arthas, Crown Prince", 1, &catalog);
    progress.difficulty = 2;
    progress.tutorial_cleared = 1;
    let mut custom = BTreeMap::new();
    custom.insert(
        "Arthas, Crown Prince_Demo".to_string(),
        CustomCampaignProgressEntry {
            save_count: 9,
            difficulty: 2,
            mask: 0x8000_0000_0000_0003,
        },
    );

    let ini = CampaignProfileIni::from_campaign_progress(&progress, &catalog, &custom);
    let text = ini.serialize_text();
    assert!(text.contains("[Campaign1]\n"));
    assert!(text.contains("PlayerName=\"Arthas, Crown Prince\"\n"));
    assert!(text.contains("NightElfExp=-4035225266123964415\n"));
    assert!(text.contains("HumanExp=576460752303423488\n"));
    assert_eq!(ini.check_disk_space(8), Err(PROFILE_NEEDDISKSPACE_KEY));

    let tmp_path = std::env::temp_dir().join("war3rs_e0329_t1_campaigns.w3p");
    let written = ini
        .write_to_file_checked(&tmp_path, Some(65536))
        .expect("write w3p");
    assert_eq!(written, text.len());
    let loaded = CampaignProfileIni::read_from_file(&tmp_path).expect("read w3p");
    let _ = std::fs::remove_file(&tmp_path);

    let restored = loaded.to_campaign_progress(1, &catalog);
    assert_eq!(restored, progress);
    assert_eq!(
        loaded.get_custom_campaign_entry("Arthas, Crown Prince_Demo"),
        Some(CustomCampaignProgressEntry {
            save_count: 9,
            difficulty: 2,
            mask: 0x8000_0000_0000_0003,
        })
    );
    assert_eq!(loaded.get_i64_mask_or_zero("Campaign1", "AbsentKey"), 0);
}

#[test]
fn t2_c2_custom_campaign_ok_to_screen7_and_cancel_fork() {
    // 静态单元：w3n_stem / %s_%s 键 / Cancel 分叉公式 / FUN_6f2e5d40 哨兵
    assert_eq!(w3n_stem("Campaigns\\Demo.w3n"), "Demo");
    assert_eq!(
        custom_campaign_progress_key("Thrall", "Campaigns\\Demo.w3n"),
        "Thrall_Demo"
    );
    assert_eq!(campaign_cancel_target(Some("Campaigns\\Demo.w3n")), 6);
    assert_eq!(campaign_cancel_target(Some("")), 4);
    assert_eq!(campaign_cancel_target(None), 4);

    let mut mgr = GlueMgr::new();
    mgr.set_custom_campaign_path(Some("Campaigns\\Demo.w3n"));
    assert_eq!(
        mgr.custom_campaign_path.as_deref(),
        Some("Campaigns\\Demo.w3n")
    );
    assert_eq!(mgr.custom_campaign_sentinel, Some(CUSTOM_CAMPAIGN_SENTINEL));
    assert_eq!(CUSTOM_CAMPAIGN_SENTINEL, 0xFFFF_FFFD);
    // Q2-E2: NULL 路径不改写 [0x6fb69018]
    mgr.custom_campaign_sentinel = Some(0x1234);
    mgr.set_custom_campaign_path(None);
    assert_eq!(mgr.custom_campaign_sentinel, Some(0x1234));

    // FUN_6f2eae90 任务列表构造：unlocked || (visible & 1)
    let w3f = parse_w3f_bytes(&sample_w3f_bytes(), 2).expect("parse sample w3f");
    let mut entry = CustomCampaignProgressEntry::default();
    entry.set_button_unlocked(1, true); // 解锁 btn1，保留 btn2 锁定
    let items = build_custom_campaign_mission_items(&w3f, &entry);
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].item_type, ITEM_TYPE_MISSION_MAP);
    assert_eq!(items[0].header, "Prologue");
    assert_eq!(items[0].target, "Orc01.w3x");
    assert_eq!(items[1].header, "Chapter One");
    assert_eq!(items[1].target, "Orc02.w3x");

    // CampaignRuntimeState 自定义战役进入、进度同步、难度返回与离开
    let mut crt = CampaignRuntimeState::from_mpq_texts("", "", 1, "Thrall");
    let key = custom_campaign_progress_key("Thrall", "Campaigns\\Demo.w3n");
    crt.custom_progress.insert(key.clone(), entry);
    let ret_key = crt.enter_custom_campaign("Campaigns\\Demo.w3n", &w3f, 2);
    assert_eq!(ret_key, key);
    assert_eq!(crt.current_name, "Exodus of the Horde");
    assert!(crt.current_header.is_empty());
    assert!(crt.mission_select_visible);
    assert_eq!(crt.current_items.len(), 2);
    assert_eq!(crt.select_difficulty_and_writeback(0), 2);
    assert_eq!(crt.custom_progress[&key].save_count, 9);
    assert_eq!(
        crt.active_background_model.as_deref(),
        Some("CustomCampaignBg.mdx")
    );
    assert_eq!(
        NETERROR_NOCAMPAIGNSELECTED_KEY,
        "NETERROR_NOCAMPAIGNSELECTED"
    );
    crt.leave_custom_campaign();
    assert!(crt.custom_campaign_path.is_none());
    assert!(!crt.mission_select_visible);
}

#[test]
fn t3_c3_view_replay_and_load_saved_metadata_to_map_info_pane() {
    // 1) SetMapPath 精确复现 E-0329 Q3-E1
    let mut pane = MapInfoPaneState {
        last_set_ms: 4900,
        ..Default::default()
    };
    pane.set_map_path("Maps\\(2)BootyBay.w3m", 5000);
    assert_eq!(pane.pending_path, "Maps\\(2)BootyBay.w3m");
    assert!(pane.dirty);
    assert_eq!(pane.last_set_ms, 5000);
    pane.set_map_path_opt(None, 5100);
    assert!(pane.pending_path.is_empty());
    assert!(!pane.dirty);

    // 2) ViewReplay 屏 13：构造合法 .w3g（含 0x10 编码设置字节串 + 2 条 0x16 额外玩家 → 总计 3 人）
    let stat_bytes = encode_w3g_stat_string(
        0x0000_0001,
        128,
        128,
        0x1234_5678,
        "Maps\\(2)BootyBay.w3m",
        "HostPlayer",
    );
    assert!(!stat_bytes.contains(&0));
    let decoded = decode_w3g_stat_string(&stat_bytes);
    assert_eq!(
        parse_decoded_stat_map_and_host(&decoded),
        Some((
            "Maps\\(2)BootyBay.w3m".to_string(),
            "HostPlayer".to_string()
        ))
    );

    // 按 E-0219 0x10 + 0x16 精确布局构造明文流并经 W3gBuilder 打包为合法 .w3g 容器
    let mut plain_stream = Vec::new();
    plain_stream.push(0x10);
    plain_stream.extend_from_slice(&1u32.to_le_bytes()); // dword1
    plain_stream.push(1); // byte1 (host player id)
    plain_stream.extend_from_slice(b"HostPlayer\0"); // str1
    plain_stream.push(1); // blob4 len
    plain_stream.push(0); // blob4 data
    plain_stream.extend_from_slice(b"BootyBay 1v1v1\0"); // str5 game_name
    plain_stream.push(0); // str6 empty
    plain_stream.extend_from_slice(&stat_bytes); // str7 encoded settings (raw bytes, NUL-terminated)
    plain_stream.push(0);
    plain_stream.extend_from_slice(&4u32.to_le_bytes()); // dword8 slots
    plain_stream.extend_from_slice(&1u32.to_le_bytes()); // dword9
    plain_stream.extend_from_slice(&0u32.to_le_bytes()); // dword10
    for (pid, pname) in [
        (2u8, b"PlayerTwo\0".as_slice()),
        (3u8, b"PlayerThree\0".as_slice()),
    ] {
        plain_stream.push(0x16);
        plain_stream.push(pid);
        plain_stream.extend_from_slice(pname);
        plain_stream.push(1);
        plain_stream.push(0);
        plain_stream.extend_from_slice(&0u32.to_le_bytes());
    }
    let mut wb = W3gBuilder::new();
    wb.push_stored(&plain_stream);
    let w3g_bytes = wb.build(MAGIC_PX3W);

    let w3g_meta = extract_w3g_metadata(&w3g_bytes).expect("extract w3g meta");
    assert_eq!(w3g_meta.map_path, "Maps\\(2)BootyBay.w3m");
    assert_eq!(w3g_meta.num_players, 3);
    assert_eq!(w3g_meta.format_num_players(), "3");

    let mut prefs = war3::prefs::RuntimePreferences::default();
    let mut vr = SkirmishMapListState::new_file_list(13, FilterMode::Replay, ".", None);
    let w3g_clone = w3g_bytes.clone();
    vr.set_scan(Box::new(|_| Ok(vec![("Match01.w3g".to_string(), false)])));
    vr.set_file_bytes_loader(Box::new(move |_| Some(w3g_clone.clone())));
    vr.load_from_root();
    let _ = vr.browser.select_row(0, &mut prefs);
    vr.on_selection_changed(0);
    let _ = vr.tick_map_info(201);
    assert_eq!(vr.map_info.active_path, "Maps\\(2)BootyBay.w3m");
    assert_eq!(vr.map_info.num_players_value, "3");
    assert_eq!(vr.last_replay_meta.as_ref().map(|m| m.num_players), Some(3));
    // 无效选中清空 MapInfoPane 与 NumPlayersValue
    vr.browser.selected_row = None;
    vr.browser.selected = None;
    vr.on_selection_changed(1000);
    assert!(vr.map_info.pending_path.is_empty());
    assert!(vr.map_info.num_players_value.is_empty());

    // 3) LoadSaved 屏 14：构造合法 .w3z（经 save::write_savegame）
    let mut content = SavegameContent::default();
    content.map = MapSessionFace {
        map_name: b"Maps\\FrozenThrone\\(4)TwistedMeadows.w3x".to_vec(),
        w3i_version: 25,
        declared_player_slots: 4,
        session_paused: false,
    };
    content.clock = ClockFace {
        state_0278: 7,
        budget_2250: 12345,
        ..Default::default()
    };
    content.slots.push(SlotRecordFace::default());
    let w3z_session = write_savegame(&content);
    let w3z_bytes = w3z_session.archive_bytes().to_vec();

    let w3z_meta = extract_w3z_metadata(&w3z_bytes).expect("extract w3z meta");
    assert_eq!(
        w3z_meta.map_path,
        "Maps\\FrozenThrone\\(4)TwistedMeadows.w3x"
    );
    assert_eq!(w3z_meta.version_words[0], 25);
    assert_eq!(w3z_meta.version_words[1], 4);
    assert_eq!(w3z_meta.version_words[2], 1);
    assert_eq!(w3z_meta.version_words[3], 7);

    let mut ls = SkirmishMapListState::new_file_list(14, FilterMode::SignedReplay, ".", Some("P1"));
    let w3z_clone = w3z_bytes.clone();
    ls.set_scan(Box::new(|_| Ok(vec![("QuickSave.w3z".to_string(), false)])));
    ls.set_file_bytes_loader(Box::new(move |_| Some(w3z_clone.clone())));
    ls.load_from_root();
    let _ = ls.browser.select_row(0, &mut prefs);
    ls.on_selection_changed(0);
    let _ = ls.tick_map_info(201);
    assert_eq!(
        ls.map_info.active_path,
        "Maps\\FrozenThrone\\(4)TwistedMeadows.w3x"
    );
    assert!(ls.map_info.save_summary.is_some());
    assert_eq!(ls.map_info.save_version_words[0], 25);
    assert!(!ls.needs_list_refresh);

    // 损坏 .w3z → 清空面板并置 needs_list_refresh = true
    ls.set_file_bytes_loader(Box::new(|_| Some(b"not-a-valid-w3z".to_vec())));
    ls.on_selection_changed(2000);
    assert!(ls.map_info.display.is_none());
    assert!(ls.needs_list_refresh);
}

#[test]
fn t4_c4_war3map_mmp_12_byte_exact_vectors() {
    assert_eq!(MMP_ARCHIVE_ENTRY, "war3map.mmp");
    assert_eq!(MMP_WORLD_EDIT_ART_SECTION, "WorldEditArt");
    assert_eq!(
        MMP_ICON_ART_KEYS,
        [
            "MinimapIconGold",
            "MinimapIconNeutralBuilding",
            "MinimapIconStartLoc",
            "MinimapIconCreepCampSmall",
            "MinimapIconCreepCampLarge",
        ]
    );
    assert_eq!(mmp_art_key(0), Some("MinimapIconGold"));
    assert_eq!(mmp_art_key(4), Some("MinimapIconCreepCampLarge"));
    assert_eq!(mmp_art_key(5), None);

    // 4 组 Q4-TINT-0..3 真字节着染对拍
    let tint_vecs = [
        (0xFF80_4020u32, 0xFFFF_FFFFu32, 0xFF80_4020u32),
        (0xFF80_4020u32, 0x80FF_0080u32, 0x8080_0010u32),
        (0xC07F_55AAu32, 0x40CC_9933u32, 0x3065_3322u32),
        (0x0011_2233u32, 0xFF44_5566u32, 0x0004_0B14u32),
    ];
    for (c1, c2, exp) in tint_vecs {
        assert_eq!(tint_bgra_u32(c1, c2), exp);
    }

    // 构造与 probe_e0329_menu_sp_closure_emu.py 完全一致的 5 张 16×16 图标与 32×32 底图
    let mut icon_storage = [[0u32; MMP_ICON_PIXELS]; 5];
    for (itype, tex) in icon_storage.iter_mut().enumerate() {
        for y in 0..16usize {
            for x in 0..16usize {
                let a: u32 = if (4..=11).contains(&x) && (4..=11).contains(&y) {
                    0xFF
                } else if (x + y) % 2 == 0 {
                    0x80
                } else {
                    0x00
                };
                let r = ((itype * 40 + x * 12) & 0xFF) as u32;
                let g = ((itype * 30 + y * 12) & 0xFF) as u32;
                let b = (((x ^ y) * 15) & 0xFF) as u32;
                tex[y * 16 + x] = (a << 24) | (r << 16) | (g << 8) | b;
            }
        }
    }
    let icon_refs: [Option<&[u32; MMP_ICON_PIXELS]>; 5] = [
        Some(&icon_storage[0]),
        Some(&icon_storage[1]),
        Some(&icon_storage[2]),
        Some(&icon_storage[3]),
        Some(&icon_storage[4]),
    ];

    const W: usize = 32;
    const H: usize = 32;
    let base_pixels: Vec<u8> = (0..(W * H * 4))
        .map(|i| ((i * 37 + 13) & 0xFF) as u8)
        .collect();

    // 8 组 Q4-MMP-* 真字节光栅叠加对拍（同步验证 parse_mmp_bytes 与目标 dst.A 不变）
    let cases: [(&str, &[(u32, i32, i32, u32)], &str); 8] = [
        (
            "Gold_Center_White",
            &[(0, 16, 16, 0xFFFF_FFFF)],
            "bd22a4a7cd0d999a",
        ),
        (
            "Neutral_TintRed",
            &[(1, 16, 16, 0xFFFF_0000)],
            "4d5b6c50efdfd18f",
        ),
        (
            "StartLoc_TopLeftClamp",
            &[(2, 2, 3, 0xFF00_FF00)],
            "50ef20450afc21e5",
        ),
        (
            "CreepSmall_BottomRightClip",
            &[(3, 30, 29, 0xFF00_80FF)],
            "af342decbeabdbb2",
        ),
        (
            "CreepLarge_NegCoordClamp",
            &[(4, -5, -2, 0x80FF_FFFF)],
            "c7d9516f41a413cd",
        ),
        (
            "InvalidType5_Skip",
            &[(5, 16, 16, 0xFFFF_FFFF)],
            "5b8d1e559b0f247e",
        ),
        (
            "Multi_3Icons",
            &[
                (0, 10, 10, 0xFFFF_FFFF),
                (2, 14, 14, 0xFFFF_4020),
                (4, 20, 20, 0xC020_FF40),
            ],
            "1f46e4419c7ed84e",
        ),
        (
            "RightEdge_Out",
            &[(1, 40, 16, 0xFFFF_FFFF)],
            "5b8d1e559b0f247e",
        ),
    ];

    for (name, raw_icons, exp_sha16) in cases {
        let mut raw_mmp = Vec::with_capacity(8 + raw_icons.len() * 16);
        raw_mmp.extend_from_slice(&0xDEAD_BEEFu32.to_le_bytes()); // version 忽略
        raw_mmp.extend_from_slice(&(raw_icons.len() as i32).to_le_bytes());
        for &(t, x, y, c) in raw_icons {
            raw_mmp.extend_from_slice(&t.to_le_bytes());
            raw_mmp.extend_from_slice(&x.to_le_bytes());
            raw_mmp.extend_from_slice(&y.to_le_bytes());
            raw_mmp.extend_from_slice(&c.to_le_bytes());
        }
        let parsed = parse_mmp_bytes(&raw_mmp).expect("parse mmp");
        assert_eq!(parsed.icons.len(), raw_icons.len());
        assert_eq!(
            parsed.icons[0],
            MmpIconRecord {
                icon_type: raw_icons[0].0,
                x: raw_icons[0].1,
                y: raw_icons[0].2,
                bgra_color: raw_icons[0].3,
            }
        );

        let mut buf = base_pixels.clone();
        overlay_mmp_icons_bgra(W, H, &mut buf, &parsed.icons, &icon_refs);
        let got_sha16 = &sha256_hex(&buf)[..16];
        assert_eq!(got_sha16, exp_sha16, "Q4-MMP-{name} pixel sha256 mismatch");
        // 断言全部 1024 像素目标 alpha 通道严格保持不变
        for px in 0..(W * H) {
            assert_eq!(buf[px * 4 + 3], base_pixels[px * 4 + 3]);
        }
    }
}

#[test]
fn t5_c5_player_slot_permission_matrix_1600_exhaustive() {
    let slot_profiles = [
        (0u8, 0u8, 0u8, 0x01u8),    // Open
        (1u8, 0u8, 0u8, 0x01u8),    // Closed
        (2u8, 0u8, 0u8, 0x01u8),    // Human
        (2u8, 1u8, 0u8, 0x01u8),    // Computer
        (2u8, 0u8, 0x0Cu8, 0x01u8), // Observer
    ];

    let mut total = 0usize;
    let mut matched = 0usize;
    for ctrl_id in 0u32..5 {
        for is_host in [false, true] {
            for is_local in [false, true] {
                for &(status, is_comp_flag, team, base_race) in &slot_profiles {
                    for custom_forces in [false, true] {
                        for rand_races in [false, true] {
                            for race_sel in [false, true] {
                                for allow_edit in [false, true] {
                                    let rec = SlotRecord9B::decode([
                                        0,
                                        100,
                                        status,
                                        is_comp_flag,
                                        team,
                                        0,
                                        base_race | if race_sel { 0x40 } else { 0 },
                                        1,
                                        100,
                                    ]);
                                    let ctx = SlotPermissionContext {
                                        valid: true,
                                        slot_count: 2,
                                        allow_edit,
                                        is_custom_forces: custom_forces,
                                        is_random_races: rand_races,
                                        slot_fixed_player: custom_forces,
                                    };
                                    let got = player_slot_control_enabled(
                                        &ctx, ctrl_id, 0, &rec, is_host, is_local,
                                    );
                                    let is_comp = status == 2 && is_comp_flag != 0;
                                    let can_edit = is_local || (is_host && is_comp);
                                    let is_obs = team == 0x0C;
                                    let exp = match ctrl_id {
                                        0 => allow_edit && is_host && !is_local && !custom_forces,
                                        1 => {
                                            allow_edit
                                                && (!custom_forces || race_sel)
                                                && can_edit
                                                && !is_obs
                                                && !rand_races
                                        }
                                        2 => {
                                            allow_edit && ((!custom_forces && can_edit) || is_local)
                                        }
                                        3 => allow_edit && !custom_forces && can_edit && !is_obs,
                                        4 => {
                                            allow_edit
                                                && !is_obs
                                                && ((!custom_forces && can_edit) || is_local)
                                        }
                                        _ => false,
                                    };
                                    total += 1;
                                    if got == exp {
                                        matched += 1;
                                    }
                                    assert_eq!(got, exp);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert_eq!(total, 1600);
    assert_eq!(matched, 1600);

    // 外层门 [CPlayerSlot+0x190] == 0：禁用 Name/Team/Color/Handicap，仅保留 Race (bit 0x02)
    let human_rec = SlotRecord9B::decode([0, 100, 2, 0, 0, 0, 0x41, 1, 100]);
    let ctx = SlotPermissionContext::default();
    let mask_full = player_slot_control_mask(true, &ctx, 0, &human_rec, true, true);
    assert_eq!(
        mask_full,
        PlayerSlotControl::Race.enable_bit()
            | PlayerSlotControl::Team.enable_bit()
            | PlayerSlotControl::Color.enable_bit()
            | PlayerSlotControl::Handicap.enable_bit()
    );
    let mask_locked_outer = player_slot_control_mask(false, &ctx, 0, &human_rec, true, true);
    assert_eq!(mask_locked_outer, PlayerSlotControl::Race.enable_bit());

    // 前置门：valid=false 或 slot_idx >= slot_count 恒返 false
    let invalid_ctx = SlotPermissionContext {
        valid: false,
        ..Default::default()
    };
    assert!(!player_slot_control_enabled(
        &invalid_ctx,
        1,
        0,
        &human_rec,
        true,
        true
    ));
    assert!(!player_slot_control_enabled(
        &ctx,
        1,
        ctx.slot_count,
        &human_rec,
        true,
        true
    ));
}
