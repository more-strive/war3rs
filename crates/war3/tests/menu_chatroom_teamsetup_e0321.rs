//! 屏 11 `GameChatroom` `TeamSetup`/`PlayerSlot` 真控件＋`war3map.wts` `TRIGSTR_` 展开＋小地图真图验收套件
//! （E-0321 增补 TEAMSETUP-EV，2026-12-08）。
//!
//! 覆盖范围：
//! - T1：摘要 `evidence/summaries/e0321b-teamsetup-ui.txt`（14/14 PASS）LF 归一 sha256 锚；
//! - T2：`WtsTable::parse`＋`expand_in_place`（BOM、`//` 注释、多行正文、`TRIGSTR_50000`、miss→空串、非前缀保留）；
//! - T3：`.w3i`＋`war3map.wts` `TRIGSTR_` 展开与 `MapLobbyMeta`（自定义势力名＋初始槽位），含真语料地图校验；
//! - T4：Q1 纯核（`NAME_MENU_KEYS`、`name_menu_encode`/`decode` 6 态双射、`slot_controls_visible` 12/12 真值、`team_color_texture_path`）；
//! - T5：Q2 `compute_teamsetup_layout` 标准平铺 vs 自定义势力分组（含金色标题与观战组 `COLON_OBSERVERS`）；
//! - T6：真 MPQ 语料下 `PlayerSlot.fdf` 编译、`TeamSetup` 5 组控件弹出菜单（含 `FUN_6f29eac0` 翻向、悬停、房主/客机权限矩阵 `FUN_6f282960`、写回 `SlotRecord9B` 与 `SlotMutation`）及屏 11 小地图归档真图装载。

use std::path::{Path, PathBuf};

use war3::fdf::cframe::{def_node_from_tree, FrameArena};
use war3::fdf::dfa::Dfa;
use war3::fdf::layout::LayoutRect;
use war3::fdf::tree::Definitions;
use war3::fdf::value::ValueFaces;
use war3::glue::mapinfo::{parse_map_info_from_w3i_and_wts, parse_map_lobby_meta, MapLobbyMeta};
use war3::glue::teamsetup::{
    name_menu_decode, name_menu_encode, slot_controls_visible, team_color_texture_path,
    SlotRecord9B, NAME_MENU_KEYS, TEAMSETUP_ROW_HEIGHT_UI, TEAMSETUP_Y_START_STANDARD_UI,
    TEAM_OBSERVER_SENTINEL,
};
use war3::glue::w3gs::{
    CHAT_FLAG_COLOR_CHANGE, CHAT_FLAG_HANDICAP_CHANGE, CHAT_FLAG_RACE_CHANGE, CHAT_FLAG_TEAM_CHANGE,
};
use war3::loader::installroot::open_install_root_default;
use war3::mapload::wts::WtsTable;
use war3::menuflow::lan::teamsetup_ui::{
    compute_teamsetup_layout, SlotMutation, SlotPopupKind, TeamSetupStrings, TeamSetupUiState,
};
use war3::menuflow::lan::LanChatroomState;
use war3::menuflow::maplist::SkirmishMapListState;
use war3::menuflow::minimap::MinimapImageSource;
use war3::mpq::chain::{ArchiveChain, OpenedFile};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const SUMMARY_REL: &str = "evidence/summaries/e0321b-teamsetup-ui.txt";
const SUMMARY_SHA256: &str = "b6b26f05d1f23123f11a8e5bb0e11c553d753da48e49f33f283c0393fb9cfad6";

const HOST: LayoutRect = LayoutRect {
    c: [0.0, 0.0, 600.0, 800.0],
};
const UI_SCALE: f32 = 1000.0;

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
    let bitlen = (data.len() as u64) * 8;
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bitlen.to_be_bytes());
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
        for (dst, v) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *dst = dst.wrapping_add(v);
        }
    }
    let mut out = String::with_capacity(64);
    for v in h {
        out.push_str(&format!("{v:08x}"));
    }
    out
}

fn push_cstr(buf: &mut Vec<u8>, s: &str) {
    buf.extend_from_slice(s.as_bytes());
    buf.push(0);
}

/// 构造最小 TFT `war3map.w3i`（ver=25），用于单测验证 `.w3i`＋`war3map.wts` `TRIGSTR_` 展开与自定义势力解析。
fn build_synthetic_w3i(
    map_name: &str,
    author: &str,
    desc: &str,
    suggested: &str,
    flags: u32,
    players: &[(u32, u32, u32, &str)],
    forces: &[(u32, u32, &str)],
) -> Vec<u8> {
    let mut b = Vec::new();
    b.extend_from_slice(&25u32.to_le_bytes()); // format version = 25 (TFT)
    b.extend_from_slice(&1u32.to_le_bytes()); // saves
    b.extend_from_slice(&6059u32.to_le_bytes()); // editor version
    push_cstr(&mut b, map_name);
    push_cstr(&mut b, author);
    push_cstr(&mut b, desc);
    push_cstr(&mut b, suggested);
    b.extend_from_slice(&[0u8; 32]); // camera bounds (8 floats)
    b.extend_from_slice(&[0u8; 16]); // camera complements (4 ints)
    b.extend_from_slice(&128u32.to_le_bytes()); // playable width
    b.extend_from_slice(&128u32.to_le_bytes()); // playable height
    b.extend_from_slice(&flags.to_le_bytes());
    b.push(b'L'); // tileset
    b.extend_from_slice(&(-1i32).to_le_bytes()); // loading screen idx
    push_cstr(&mut b, ""); // custom loading model
    push_cstr(&mut b, ""); // loading text
    push_cstr(&mut b, ""); // loading title
    push_cstr(&mut b, ""); // loading subtitle
    b.extend_from_slice(&0u32.to_le_bytes()); // game data set
    push_cstr(&mut b, ""); // prologue path
    push_cstr(&mut b, ""); // prologue text
    push_cstr(&mut b, ""); // prologue title
    push_cstr(&mut b, ""); // prologue subtitle
    b.extend_from_slice(&[0u8; 20]); // fog (type, zStart, zEnd, density, color)
    b.extend_from_slice(&0u32.to_le_bytes()); // weather
    push_cstr(&mut b, ""); // sound env
    b.push(0); // light env
    b.extend_from_slice(&[0u8; 4]); // water tint
                                    // players
    b.extend_from_slice(&(players.len() as u32).to_le_bytes());
    for &(pnum, ptype, prace, pname) in players {
        b.extend_from_slice(&pnum.to_le_bytes());
        b.extend_from_slice(&ptype.to_le_bytes());
        b.extend_from_slice(&prace.to_le_bytes());
        b.extend_from_slice(&0u32.to_le_bytes()); // fixed start
        push_cstr(&mut b, pname);
        b.extend_from_slice(&0f32.to_le_bytes()); // start x
        b.extend_from_slice(&0f32.to_le_bytes()); // start y
        b.extend_from_slice(&0u32.to_le_bytes()); // ally low
        b.extend_from_slice(&0u32.to_le_bytes()); // ally high
    }
    // forces
    b.extend_from_slice(&(forces.len() as u32).to_le_bytes());
    for &(fflags, fmask, fname) in forces {
        b.extend_from_slice(&fflags.to_le_bytes());
        b.extend_from_slice(&fmask.to_le_bytes());
        push_cstr(&mut b, fname);
    }
    b
}

#[test]
fn t1_evidence_summary_sha256_pin() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(SUMMARY_REL);
    let raw = std::fs::read(&path).expect("e0321b-teamsetup-ui.txt 应存在");
    let lf: Vec<u8> = raw.into_iter().filter(|&b| b != b'\r').collect();
    let got = sha256_hex(&lf);
    assert_eq!(got, SUMMARY_SHA256, "E-0321 增补摘要 sha256 应严格锁定");
    let text = String::from_utf8(lf).unwrap();
    assert!(text.contains("SUMMARY: 14/14 PASS"));
}

#[test]
fn t2_wts_parse_and_trigstr_expand() {
    let raw = concat!(
        "\u{feff}// war3map.wts sample\r\n",
        "STRING 50000\r\n",
        "{\r\n",
        "DotA Allstars 6.83d\r\n",
        "}\r\n",
        "\r\n",
        "STRING 12\r\n",
        "// 注释行应跳过\r\n",
        "{\r\n",
        "近卫军团\r\n",
        "}\r\n",
        "STRING 13\r\n",
        "{\r\n",
        "天灾军团\r\n",
        "第二行说明\r\n",
        "}\r\n",
    );
    let wts = WtsTable::parse(raw.as_bytes());
    assert_eq!(wts.len(), 3);
    assert_eq!(wts.expand_in_place("TRIGSTR_50000"), "DotA Allstars 6.83d");
    assert_eq!(wts.expand_in_place("TRIGSTR_012"), "近卫军团");
    assert_eq!(wts.expand_in_place("TRIGSTR_13"), "天灾军团\n第二行说明");
    // Q4-E3：miss 写空串（DAT_6f950d90）
    assert_eq!(wts.expand_in_place("TRIGSTR_99999"), "");
    // 非 TRIGSTR_ 或小写前缀原样保留
    assert_eq!(wts.expand_in_place("Booty Bay"), "Booty Bay");
    assert_eq!(wts.expand_in_place("trigstr_50000"), "trigstr_50000");
}

#[test]
fn t3_w3i_plus_wts_expands_map_info_and_custom_forces() {
    let wts = WtsTable::parse(
        b"STRING 50000\n{\nDotA v6.83d\n}\nSTRING 50001\n{\n5v5\n}\nSTRING 50002\n{\n\xe8\xbf\x91\xe5\x8d\xab\xe5\x86\x9b\xe5\x9b\xa2\n}\nSTRING 50003\n{\n\xe5\xa4\xa9\xe7\x81\xbe\xe5\x86\x9b\xe5\x9b\xa2\n}\n",
    );
    // flags: bit6 (0x40)=custom forces, bit5 (0x20)=fixed player settings
    let w3i = build_synthetic_w3i(
        "TRIGSTR_50000",
        "IceFrog",
        "TRIGSTR_50001",
        "TRIGSTR_50001",
        0x60,
        &[
            (1, 1, 1, "P1"),
            (2, 1, 1, "P2"),
            (6, 1, 4, "P6"),
            (7, 2, 4, "AI7"),
        ],
        &[
            (0x01, (1 << 1) | (1 << 2), "TRIGSTR_50002"),
            (0x01, (1 << 6) | (1 << 7), "TRIGSTR_50003"),
        ],
    );
    let disp =
        parse_map_info_from_w3i_and_wts("Maps\\DotA.w3x", Some(&w3i), Some(&wts), None, None);
    assert_eq!(disp.map_name, "DotA v6.83d");
    assert_eq!(disp.suggested_players, "5v5");
    assert_eq!(disp.map_desc, "5v5");

    let meta = parse_map_lobby_meta(&w3i, Some(&wts)).expect("应解析出 MapLobbyMeta");
    assert!(meta.is_custom_forces);
    assert!(meta.fixed_player_settings);
    assert_eq!(meta.force_names, vec!["近卫军团", "天灾军团"]);
    assert_eq!(meta.initial_slots.len(), 4);
    assert_eq!(meta.initial_slots[0].team, 0);
    assert_eq!(meta.initial_slots[1].team, 0);
    assert_eq!(meta.initial_slots[2].team, 1);
    assert_eq!(meta.initial_slots[3].team, 1);
    assert_eq!(meta.initial_slots[3].is_computer, 1);
    assert!(meta.slot_fixed_player[3]);
    assert!(!meta.slot_fixed_player[0]);
}

#[test]
fn t4_q1_name_menu_bijection_visibility_matrix_and_teamcolor_paths() {
    assert_eq!(
        NAME_MENU_KEYS,
        [
            "OPEN",
            "CLOSED",
            "COMPUTER_NEWBIE",
            "COMPUTER_NORMAL",
            "COMPUTER_INSANE"
        ]
    );
    // 6 态双射（E-0321 增补 Q1-E1）
    for idx in 0..=4 {
        let (st, comp, diff) = name_menu_decode(idx);
        assert_eq!(name_menu_encode(st, comp, diff), idx);
    }
    assert_eq!(name_menu_decode(-1), (2, 0, 0));
    assert_eq!(name_menu_encode(2, 0, 0), -1);

    // 12/12 显隐矩阵（E-0321 增补 Q1-E2）
    for &show_all in &[false, true] {
        for &idx in &[-1, 0, 1, 2, 3, 4] {
            let (dl, other) = slot_controls_visible(show_all, idx);
            assert_eq!(dl, idx == -1);
            let exp_other = show_all || matches!(idx, -1 | 2 | 3 | 4);
            assert_eq!(other, exp_other);
        }
    }

    // 12 队色路径（E-0264③）
    assert_eq!(
        team_color_texture_path(0),
        "ReplaceableTextures\\TeamColor\\TeamColor00.blp"
    );
    assert_eq!(
        team_color_texture_path(11),
        "ReplaceableTextures\\TeamColor\\TeamColor11.blp"
    );
}

#[test]
fn t5_q2_teamsetup_layout_standard_and_custom_forces() {
    let ts_px = [40.0, 120.0, 440.0, 420.0];
    let strings = TeamSetupStrings::default();
    let slots = vec![
        SlotRecord9B {
            player_id: 1,
            download_percent: 100,
            slot_status: 2,
            is_computer: 0,
            team: 0,
            color: 0,
            race: 0x20,
            ai_difficulty: 1,
            handicap: 100,
        },
        SlotRecord9B {
            player_id: 0,
            download_percent: 100,
            slot_status: 0,
            is_computer: 0,
            team: 1,
            color: 1,
            race: 0x20,
            ai_difficulty: 1,
            handicap: 100,
        },
        SlotRecord9B {
            player_id: 0,
            download_percent: 100,
            slot_status: 0,
            is_computer: 0,
            team: TEAM_OBSERVER_SENTINEL,
            color: 2,
            race: 0x20,
            ai_difficulty: 1,
            handicap: 100,
        },
    ];

    // 1. 标准自由分组：零标题、首行顶 y = ts_px[1] + 0.0025 * ui_scale，步长 0.025 * ui_scale
    let std_layout = compute_teamsetup_layout(ts_px, UI_SCALE, &slots, None, &strings);
    assert!(std_layout.headers.is_empty());
    assert_eq!(std_layout.rows.len(), 3);
    let exp_y0 = ts_px[1] - TEAMSETUP_Y_START_STANDARD_UI * UI_SCALE;
    assert!((std_layout.rows[0].rect_px[1] - exp_y0).abs() < 1e-3);
    assert!(
        (std_layout.rows[1].rect_px[1] - (exp_y0 + TEAMSETUP_ROW_HEIGHT_UI * UI_SCALE)).abs()
            < 1e-3
    );

    // 2. 自定义势力分组：3 组各有金色标题（Team 0 / Team 1 / Observers）
    let meta = MapLobbyMeta {
        is_custom_forces: true,
        fixed_player_settings: false,
        force_names: vec!["近卫军团".to_string(), "天灾军团".to_string()],
        initial_slots: slots.clone(),
        slot_fixed_player: vec![false; 3],
        team_count: 2,
    };
    let custom_layout = compute_teamsetup_layout(ts_px, UI_SCALE, &slots, Some(&meta), &strings);
    assert_eq!(custom_layout.headers.len(), 3);
    assert_eq!(custom_layout.headers[0].text, "近卫军团");
    assert_eq!(custom_layout.headers[1].text, "天灾军团");
    assert_eq!(custom_layout.headers[2].text, "Observers:");
    assert_eq!(custom_layout.rows.len(), 3);
    assert!(custom_layout.rows[0].rect_px[1] > custom_layout.headers[0].rect_px[1]);
    assert!(custom_layout.headers[1].rect_px[1] >= custom_layout.rows[0].rect_px[3] - 1e-3);
}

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

#[test]
fn t6_real_corpus_playerslot_controls_popups_permissions_and_minimap() {
    let root = Path::new(CORPUS);
    if !root.join("War3xLocal.mpq").exists() {
        println!("SKIP t6: 语料根缺席 ({CORPUS})");
        return;
    }

    let gamedir_str = format!("{}\\", root.canonicalize().unwrap().to_string_lossy());
    let mut chain = ArchiveChain::new();
    let opened = open_install_root_default(&gamedir_str, &mut chain).expect("打开安装根");
    let gamedir = PathBuf::from(opened.root.base());
    // 校验 12 队色 BLP 在真实 MPQ 链内可读
    for c in 0..12u8 {
        let p = team_color_texture_path(c);
        let bytes = read_mpq(&mut chain, &gamedir, &p);
        assert!(
            bytes.starts_with(b"BLP1"),
            "真实 MPQ 链应存在有效队色 BLP {p}"
        );
    }

    // 编译 GameChatroom 与 PlayerSlot FDF（与产品 assemble 同路）
    let game_dll_bytes = std::fs::read(gamedir.join("Game.dll")).expect("读取 Game.dll");
    let pe = war3::pe::PeImage::parse(&game_dll_bytes).expect("解析 Game.dll");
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
    let tree = compiler
        .build("GameChatroom", &dfa, &faces)
        .expect("编译 GameChatroom");
    let def_root = def_node_from_tree(&tree, tree.root());
    let mut arena = FrameArena::new();
    let root_fid = arena.build_from_defs(&def_root);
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
        "真语料下 PlayerSlot.fdf 必须成功编译"
    );

    // 打开一个真实地图（检验 wts 展开 + 小地图真图解码）
    let mut ml = SkirmishMapListState::new_lm_create(root);
    let bootymap = "Maps\\FrozenThrone\\(4)BootyBay.w3x";
    if root.join(bootymap.replace('\\', "/")).exists() {
        let meta = ml.load_lobby_meta_for(bootymap);
        let mm = ml.resolve_minimap_for(bootymap, None);
        assert!(
            matches!(mm, MinimapImageSource::Decoded(_)),
            "真实地图 {bootymap} 应解码出归档小地图真图，实得 {mm:?}"
        );
        chat.open_hosted(
            "%s's Game",
            "玩家测试",
            Some(bootymap.to_string()),
            None,
            0x648,
            1,
            8,
        );
        chat.set_lobby_meta_and_minimap(meta, mm, true);
    } else {
        chat.open_hosted("%s's Game", "玩家测试", None, None, 0x648, 1, 8);
    }
    chat.multiplayer = true;
    chat.my_pid = 1;
    assert!(chat.slots.len() >= 2);
    // 槽 1 置 Open，确保槽 0(房主)与槽 1 均有按钮
    chat.slots[1].slot_status = 0;
    chat.slots[1].is_computer = 0;
    chat.slots[1].player_id = 0;

    // 定位 TeamSetupContainer 与槽 0/1 按钮坐标
    let base_ov = war3::render::frameui::WidgetRenderOverlay::default();
    let rects = war3::render::frameui::layout_px_rects_with_widgets(
        &arena, &tree, root_fid, HOST, UI_SCALE, &base_ov,
    );
    let ts_px = rects
        .iter()
        .find_map(|&(fid, r)| {
            (arena.body(fid).fdf_name.as_deref() == Some("TeamSetupContainer")).then_some(r)
        })
        .expect("GameChatroom 应含 TeamSetupContainer");
    let layout = compute_teamsetup_layout(
        ts_px,
        UI_SCALE,
        &chat.slots,
        chat.map_lobby_meta.as_ref(),
        &chat.teamsetup_ui.strings,
    );
    assert!(layout.rows.len() >= 2);

    // 1. 房主点击槽 1 的 NameMenu（左侧）打开 5 项菜单，悬停第 3 项，再点击选为 Computer (Normal)
    let row1 = layout.rows[1].rect_px;
    let name_x = row1[0] + 50.0;
    let name_y = (row1[1] + row1[3]) * 0.5;
    let (handled, mut_kind) =
        chat.handle_mouse_press_ex(&arena, &tree, root_fid, HOST, UI_SCALE, name_x, name_y);
    assert!(handled);
    assert_eq!(mut_kind, Some(SlotMutation::VisualOnly));
    let popup = chat
        .teamsetup_ui
        .active_popup
        .clone()
        .expect("点击 NameMenu 应展开 5 项弹窗");
    assert_eq!(popup.kind, SlotPopupKind::Name);
    assert_eq!(popup.labels.len(), 5);

    // 悬停到 index=3 (Computer Normal)
    let item3 = popup.item_pxs[3];
    let ix = (item3[0] + item3[2]) * 0.5;
    let iy = (item3[1] + item3[3]) * 0.5;
    assert!(chat.handle_mouse_move(ix, iy));
    assert_eq!(
        chat.teamsetup_ui.active_popup.as_ref().unwrap().hover_idx,
        Some(3)
    );

    // 点击选中 Computer Normal
    let (handled2, mut_kind2) =
        chat.handle_mouse_press_ex(&arena, &tree, root_fid, HOST, UI_SCALE, ix, iy);
    assert!(handled2);
    assert_eq!(mut_kind2, Some(SlotMutation::HostChanged));
    assert!(chat.teamsetup_ui.active_popup.is_none());
    assert_eq!(chat.slots[1].slot_status, 2);
    assert_eq!(chat.slots[1].is_computer, 1);
    assert_eq!(chat.slots[1].ai_difficulty, 1);

    // 2. 切换为客机身份（my_pid = 2 占槽 1，槽 0 为房主 pid=1）：
    //    - 客机点击槽 0（房主槽）任何控件均被 FUN_6f282960 权限矩阵拦截，不弹菜单；
    //    - 客机点击自己槽 1 的 RaceMenu / TeamButton / ColorButton / HandicapMenu 产出 ClientRequest。
    chat.slots[1].player_id = 2;
    chat.slots[1].is_computer = 0;
    chat.slots[1].slot_status = 2;
    chat.my_pid = 2;
    chat.player_names.insert(2, "客机玩家".to_string());

    let row0 = layout.rows[0].rect_px;
    let r0_y = (row0[1] + row0[3]) * 0.5;
    for frac in [0.2f32, 0.45, 0.65, 0.78, 0.92] {
        let rx = row0[0] + (row0[2] - row0[0]) * frac;
        let _ = chat.handle_mouse_press_ex(&arena, &tree, root_fid, HOST, UI_SCALE, rx, r0_y);
        assert!(
            chat.teamsetup_ui.active_popup.is_none(),
            "客机点击房主槽 (frac={frac}) 不得弹出菜单"
        );
    }

    // 辅助：用 PlayerSlot 真实子帧矩形精确点客机槽 1 的 4 个可编辑控件
    let tmpl = chat.teamsetup_ui.template.clone().unwrap();
    let p_def = def_node_from_tree(&tmpl, tmpl.root());
    let mut p_arena = FrameArena::new();
    let p_root = p_arena.build_from_defs(&p_def);
    let p_rr = war3::menuflow::lan::subscreen::SubScreenInstance::root_rect(row1, HOST);
    let p_rects = war3::render::frameui::layout_px_rects_with_widgets(
        &p_arena, &tmpl, p_root, p_rr, UI_SCALE, &base_ov,
    );
    let ctrl_center = |name: &str| -> (f32, f32) {
        let r = p_rects
            .iter()
            .find_map(|&(fid, r)| {
                (p_arena.body(fid).fdf_name.as_deref() == Some(name)).then_some(r)
            })
            .unwrap_or_else(|| {
                let got: Vec<_> = p_rects
                    .iter()
                    .map(|&(fid, r)| (p_arena.body(fid).fdf_name.clone(), r))
                    .collect();
                let nodes: Vec<_> = tmpl
                    .nodes()
                    .iter()
                    .map(|n| {
                        (
                            n.name.clone(),
                            n.layout.width,
                            n.layout.height,
                            n.layout.points.clone(),
                        )
                    })
                    .collect();
                panic!("PlayerSlot 应含 {name}; p_rects={got:?}; nodes={nodes:?}")
            });
        (row1[0] + (r[0] + r[2]) * 0.5, row1[1] + (r[1] + r[3]) * 0.5)
    };

    for (ctrl_name, exp_kind, exp_flag, pick_idx) in [
        (
            "RaceMenu",
            SlotPopupKind::Race,
            CHAT_FLAG_RACE_CHANGE,
            1usize,
        ),
        (
            "TeamButton",
            SlotPopupKind::Team,
            CHAT_FLAG_TEAM_CHANGE,
            0usize,
        ),
        (
            "ColorButton",
            SlotPopupKind::Color,
            CHAT_FLAG_COLOR_CHANGE,
            3usize,
        ),
        (
            "HandicapMenu",
            SlotPopupKind::Handicap,
            CHAT_FLAG_HANDICAP_CHANGE,
            2usize,
        ),
    ] {
        let (cx, cy) = ctrl_center(ctrl_name);
        let (h, _) = chat.handle_mouse_press_ex(&arena, &tree, root_fid, HOST, UI_SCALE, cx, cy);
        assert!(h, "点击 {ctrl_name} 应被消费");
        let pop = chat
            .teamsetup_ui
            .active_popup
            .clone()
            .unwrap_or_else(|| panic!("客机点击自己槽 {ctrl_name} 应展开弹窗"));
        assert_eq!(pop.kind, exp_kind);
        let ir = pop.item_pxs[pick_idx];
        let (_, m) = chat.handle_mouse_press_ex(
            &arena,
            &tree,
            root_fid,
            HOST,
            UI_SCALE,
            (ir[0] + ir[2]) * 0.5,
            (ir[1] + ir[3]) * 0.5,
        );
        match m {
            Some(SlotMutation::ClientRequest { flag, .. }) => assert_eq!(flag, exp_flag),
            other => panic!(
                "客机修改 {ctrl_name} 应产出 ClientRequest(flag={exp_flag:#x})，实得 {other:?}"
            ),
        }
    }
    assert_eq!(chat.slots[1].color, 3);
    assert_eq!(chat.slots[1].handicap, 80); // index 2 = 80%
}
