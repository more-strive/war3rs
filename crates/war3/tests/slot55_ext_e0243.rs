//! E-0243 扩屏八页槽55 绑定表消费验收（`fdf::slot55::tables_ext`）。
//!
//! 两层向量：
//! 1. 静态层：九屏真入口 VA（含 12 SS=E-0166 已闭屏）↔ events.rs 单一源
//!    互证；helper(名,id) 与 events.rs named 注册集八屏全等（E-0243 断言
//!    锁死面）；行计数/字段锚/extras（音频宿主/子屏工厂/直接注册对/
//!    Campaign 晚写引用计数字段）。
//! 2. 真档层：基档==生效档五屏（5/8/9/13/14——E-0243 事实④）经 war3.mpq
//!    FDF 通道构建，字段域满绑（76 名零缺失的消费侧复现）；生效档异源
//!    三屏（6 仅 War3xLocal/7·11 生效≠基档）对生效档字节做名声明命中
//!    断言（E-0243 §③ 同口径）。

mod common;

use std::path::Path;

use war3::fdf::slot55::{
    bind_table_for, ext_extra_for, BindRow, CAMPAIGN_TABLE, CHATROOM_TABLE, CUSTOM_CAMPAIGN_TABLE,
    EXT_EXTRAS, LM_CREATE_TABLE, LM_JOIN_TABLE, LOAD_SAVED_TABLE, SKIRMISH_TABLE,
    VIEW_REPLAY_TABLE,
};
use war3::glue::events::{screen_events, RegForm};
use war3::mpq::{crypt::CryptTable, Archive};

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 九屏真入口（主 vtable+0xdc）：bind 表 slot55_va ↔ events.rs 单一源互证
/// （E-0243 事实① 9/9——含 12 SS）。
#[test]
fn nine_slot55_entry_vas_cross_source() {
    let cases: [(u8, u32); 9] = [
        (5, 0x6f2b_fcd0),
        (6, 0x6f2b_ca60),
        (7, 0x6f2b_c760),
        (8, 0x6f2b_dd90),
        (9, 0x6f2b_da90),
        (11, 0x6f2b_cd60),
        (12, 0x6f2b_ed30),
        (13, 0x6f2b_ffd0),
        (14, 0x6f2b_d290),
    ];
    for (index, va) in cases {
        let table = bind_table_for(index).unwrap_or_else(|| panic!("屏 {index} 对表在案"));
        assert_eq!(table.slot55_va, va, "屏 {index} 槽55 真入口 VA");
        let ev = screen_events(index as usize).expect("events.rs 行在案");
        assert_eq!(ev.slot55_va, va, "屏 {index} events.rs 单一源同址");
        assert_eq!(table.class, ev.class, "屏 {index} RTTI 类名互证");
    }
}

/// helper(名,id) 对与 events.rs named 注册集八屏逐屏全等（E-0243 断言
/// 锁死面——注册对 id 域 8/0xb/2/4/5/2/2/2 逐屏）。
#[test]
fn helper_rows_equal_events_named_sets() {
    for index in [5u8, 6, 7, 8, 9, 11, 13, 14] {
        let table = bind_table_for(index).unwrap();
        let mut helpers: Vec<(&str, u32)> = table
            .rows
            .iter()
            .filter_map(|r| match r {
                BindRow::Fixed {
                    name,
                    event: Some(e),
                    ..
                } => Some((*name, *e)),
                _ => None,
            })
            .collect();
        helpers.sort();
        let mut named: Vec<(&str, u32)> = screen_events(index as usize)
            .unwrap()
            .registrations
            .iter()
            .filter(|r| r.form == RegForm::Named)
            .map(|r| (r.name, r.event))
            .collect();
        named.sort();
        assert_eq!(
            helpers, named,
            "屏 {index} helper(名,id) ↔ events.rs named 集全等"
        );
    }
}

/// 行计数与字段锚（E-0243 §② 汇编序转录面）。
#[test]
fn row_counts_and_field_anchors() {
    let counts: [(u8, usize); 8] = [
        (5, 6),
        (6, 17),
        (7, 7),
        (8, 10),
        (9, 9),
        (11, 7),
        (13, 4),
        (14, 3),
    ];
    for (index, n) in counts {
        assert_eq!(
            bind_table_for(index).unwrap().rows.len(),
            n,
            "屏 {index} 字段行计数"
        );
    }
    // 实名勘正锚：LMCreate Play(推定)→PlayButton@0x200（0x6f984fb0 直证）。
    let lmc = bind_table_for(9).unwrap();
    let play = lmc
        .rows
        .iter()
        .find_map(|r| match r {
            BindRow::Fixed {
                name: "PlayButton",
                field,
                ..
            } => *field,
            _ => None,
        })
        .expect("PlayButton 行在案");
    assert_eq!(play, 0x200);
    // 抽样字段锚（E-0243 §②）。
    assert!(field_of(&LM_CREATE_TABLE, "GameSpeedSlider").is_some_and(|f| f == 0x1dc));
    assert!(field_of(&CHATROOM_TABLE, "StartGameBackdrop").is_some_and(|f| f == 0x210));
    assert!(field_of(&VIEW_REPLAY_TABLE, "NumPlayersValue").is_some_and(|f| f == 0x2f8));
    assert!(field_of(&CAMPAIGN_TABLE, "WarCraftIIILogo").is_some_and(|f| f == 0x3fc));
    assert!(field_of(&CUSTOM_CAMPAIGN_TABLE, "DifficultySelect").is_some_and(|f| f == 0x338));
    assert!(field_of(&SKIRMISH_TABLE, "PlayGameButton").is_some_and(|f| f == 0x300));
    assert!(field_of(&LM_JOIN_TABLE, "PlayerNameEditBox").is_some_and(|f| f == 0x1c4));
    assert!(field_of(&LOAD_SAVED_TABLE, "OKButton").is_some_and(|f| f == 0x310));
}

fn field_of(table: &war3::fdf::slot55::BindTable, name: &str) -> Option<u32> {
    table.rows.iter().find_map(|r| match r {
        BindRow::Fixed { name: n, field, .. } if *n == name => *field,
        _ => None,
    })
}

/// extras 锚：音频宿主/子屏工厂字段/直接注册对/Campaign 晚写引用计数
/// 字段/寄存器暂存行（E-0243 §② 尾注+事实⑤）。
#[test]
fn extras_anchors() {
    assert_eq!(EXT_EXTRAS.len(), 8);
    let hosts: [(u8, u32); 8] = [
        (5, 0x2d4),
        (6, 0x1a8),
        (7, 0x168),
        (8, 0x170),
        (9, 0x168),
        (11, 0x16c),
        (13, 0x168),
        (14, 0x168),
    ];
    for (index, host) in hosts {
        assert_eq!(
            ext_extra_for(index).unwrap().audio_host,
            host,
            "屏 {index} 音频挂接宿主偏移"
        );
    }
    // 直接注册对 id 域（E-0243 事实③：8/0xb·2/0·2·4/2·5/0·〔11 无〕2/0·2/0）。
    let reg_ids: [(u8, &[(u32, u32)]); 8] = [
        (5, &[(0x8, 0x6f29_aa70), (0xb, 0x6f29_a980)]),
        (6, &[(0x2, 0x6f29_aa70), (0x0, 0x6f29_a980)]),
        (7, &[(0x2, 0x6f29_aa70)]),
        (8, &[(0x4, 0x6f29_aa70), (0x2, 0x6f29_a980)]),
        (9, &[(0x5, 0x6f29_aa70), (0x0, 0x6f29_a980)]),
        (11, &[]),
        (13, &[(0x2, 0x6f29_aa70), (0x0, 0x6f29_a980)]),
        (14, &[(0x2, 0x6f29_aa70), (0x0, 0x6f29_a980)]),
    ];
    for (index, expect) in reg_ids {
        let e = ext_extra_for(index).unwrap();
        assert_eq!(e.direct_registers, expect, "屏 {index} 直接注册对");
    }
    // 子屏工厂字段（Skirmish 四容器/LMJoin·LMCreate·Chatroom 三容器/
    // VR·LS 双容器/CC·Campaign 单）。
    let subscreens: [(u8, usize); 8] = [
        (5, 4),
        (6, 1),
        (7, 1),
        (8, 3),
        (9, 3),
        (11, 3),
        (13, 2),
        (14, 2),
    ];
    for (index, n) in subscreens {
        assert_eq!(
            ext_extra_for(index).unwrap().subscreen_fields.len(),
            n,
            "屏 {index} 子屏工厂数"
        );
    }
    // Campaign 晚写引用计数字段（事实② 要点：SlidingDoors→0x3d4/
    // CampaignBackdrop→0x400）。
    let camp = ext_extra_for(7).unwrap();
    assert_eq!(
        camp.late_refcount_fields,
        &[("SlidingDoors", 0x3d4), ("CampaignBackdrop", 0x400)]
    );
    assert_eq!(camp.audio_arg_rows, &["DifficultySelectLabel"]);
    // 寄存器暂存行：FileListFrame×3（6/13/14）+Campaign 双 SPRITE。
    assert_eq!(
        ext_extra_for(6).unwrap().register_temps,
        &[("FileListFrame", "FRAME")]
    );
    // 字段不重叠：行字段 ∪ 子屏工厂字段 ∪ 晚写字段逐屏互斥（重写语义面）。
    for index in [5u8, 6, 7, 8, 9, 11, 13, 14] {
        let table = bind_table_for(index).unwrap();
        let mut fields: Vec<u32> = table
            .rows
            .iter()
            .filter_map(|r| match r {
                BindRow::Fixed { field: Some(f), .. } => Some(*f),
                _ => None,
            })
            .collect();
        let e = ext_extra_for(index).unwrap();
        fields.extend(e.subscreen_fields.iter().copied());
        fields.extend(e.late_refcount_fields.iter().map(|(_, f)| *f));
        fields.sort_unstable();
        let before = fields.len();
        fields.dedup();
        assert_eq!(fields.len(), before, "屏 {index} 字段偏移互斥");
    }
}

// ─────────────────────────
// 真档层
// ─────────────────────────

fn corpus_present() -> bool {
    let ok = Path::new(INSTALL).join("Game.dll").exists()
        && Path::new(INSTALL).join("war3.mpq").exists();
    if !ok {
        eprintln!("skip-with-reason: 语料缺失 {INSTALL:?}");
    }
    ok
}

/// 基档==生效档五屏（E-0243 事实④：War3Patch 副本与基档逐字节一致）经
/// war3.mpq FDF 通道构建——字段域满绑（装载行全命中）。
#[test]
fn real_fdf_binding_fills_field_domain() {
    if !corpus_present() {
        return;
    }
    let game_path = Path::new(INSTALL).join("Game.dll");
    let game = std::fs::read(&game_path).expect("Game.dll 读取");
    assert_eq!(
        hex(&common::sha256(&game)),
        GAME_DLL_SHA256,
        "Game.dll 身份门"
    );
    use war3::fdf::dfa::Dfa;
    use war3::fdf::tree::Definitions;
    use war3::fdf::value::ValueFaces;
    use war3::pe::PeImage;
    let pe = PeImage::parse(&game).expect("PE 解析");
    let dfa = Dfa::from_pe(&pe).expect("DFA");
    let faces = ValueFaces::from_pe(&pe).expect("ValueFaces");
    let crypt = CryptTable::new();
    let mut archive = Archive::open(&Path::new(INSTALL).join("war3.mpq")).expect("war3.mpq");
    let toc = archive
        .read_file(&crypt, b"UI\\FrameDef\\FrameDef.toc")
        .expect("TOC");
    let mut paths: Vec<String> = std::str::from_utf8(&toc)
        .expect("TOC UTF-8")
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    paths.extend(
        [
            "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
            "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
            "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
        ]
        .map(str::to_owned),
    );
    let defs = Definitions::from_archive(&mut archive, &crypt, &paths).expect("语料装载");
    let compiler = defs.compiler().expect("编译器");

    use war3::glue::pageface;
    use war3::glue::screenmgr::GlueMgr;
    // (屏, 期望绑定数=E-0243 字段行计数)。
    let expect: [(u8, usize); 5] = [(5, 6), (8, 10), (9, 9), (13, 4), (14, 3)];
    for (index, bound) in expect {
        let name = pageface::page(index)
            .map(|p| p.fdf().to_owned())
            .unwrap_or_default();
        let tree = compiler
            .build(&name, &dfa, &faces)
            .unwrap_or_else(|e| panic!("屏 {index}（{name}）定义树：{e:?}"));
        let node = war3::fdf::cframe::def_node_from_tree(&tree, tree.root());
        let mut mgr = GlueMgr::new();
        mgr.set_ready();
        mgr.build_screen(index, Some(&node))
            .unwrap_or_else(|e| panic!("屏 {index} 构建：{e:?}"));
        let s = mgr.screen(index).expect("屏对象在册");
        assert_eq!(
            s.field_domain.bound_count(),
            bound,
            "屏 {index} 字段域满绑（E-0243 §③ 零缺失的消费侧）"
        );
    }
}

/// 生效档异源三屏名声明命中（6=仅 War3xLocal/7·11 生效≠基档——对生效档
/// 字节做 `"<名>"` 命中断言，E-0243 §③ scan 同口径）。
#[test]
fn effective_archive_declares_all_names() {
    if !corpus_present() || !Path::new(INSTALL).join("War3xLocal.mpq").exists() {
        eprintln!("skip-with-reason: War3xLocal.mpq 缺失");
        return;
    }
    let crypt = CryptTable::new();
    let mut arch =
        Archive::open(&Path::new(INSTALL).join("War3xLocal.mpq")).expect("War3xLocal.mpq");
    let cases: [(u8, &str); 3] = [
        (6, "UI\\FrameDef\\Glue\\CustomCampaignMenu.fdf"),
        (7, "UI\\FrameDef\\Glue\\CampaignMenu.fdf"),
        (11, "UI\\FrameDef\\Glue\\GameChatroom.fdf"),
    ];
    for (index, path) in cases {
        let raw = arch
            .read_file(&crypt, path.as_bytes())
            .unwrap_or_else(|e| panic!("生效档 {path} 读取：{e:?}"));
        let text = String::from_utf8_lossy(&raw);
        let table = bind_table_for(index).unwrap();
        let extra = ext_extra_for(index).unwrap();
        let mut names: Vec<&str> = table
            .rows
            .iter()
            .filter_map(|r| match r {
                BindRow::Fixed { name, .. } => Some(*name),
                _ => None,
            })
            .collect();
        names.extend(extra.anchor_rows.iter().map(|(n, _, _)| *n));
        names.extend(extra.register_temps.iter().map(|(n, _)| *n));
        names.extend(extra.audio_arg_rows.iter().copied());
        names.extend(extra.late_refcount_fields.iter().map(|(n, _)| *n));
        assert!(!names.is_empty());
        for n in names {
            assert!(
                text.contains(&format!("\"{n}\"")),
                "屏 {index} 名 {n} 未在生效档 {path} 声明"
            );
        }
    }
}
