//! E-0029 证据检查：CGlueMgr 屏幕描述符表 + GlueScreen 音频槽表（Game.dll 静态表）。
//!
//! 期望值取自 docs/EVIDENCE.md E-0008（描述符表 0x6fb69040 24×12B 逐行、音频槽表
//! 0x6f97b980 17 对、`%s_V%d` 版本化命名）与 E-0020（构造包装/类归属），
//! 不从实现输出倒推。语料缺失=测试红，不做跳过。

mod common;

use common::sha256;
use std::path::Path;
use war3::glue::{AudioSlot, Screens, NO_AUDIO};
use war3::pe::PeImage;

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

/// E-0008c：24 行逐行（枚举 | 标题 | 构建函数 | 音频索引）。
const EXPECTED: [(&str, u32, i32); 24] = [
    ("Title", 0x6f2a4630, 0),
    ("Loading", 0x6f2a2ed0, 1),
    ("MainMenuFrame", 0x6f2a45b0, 2),
    ("OptionsMenu", 0x6f2a2d50, 3),
    ("SinglePlayerMenu", 0x6f2a3260, 4),
    ("Skirmish", 0x6f2a3160, 5),
    ("CustomCampaignMenu", 0x6f2a28c0, 6),
    ("CampaignMenu", 0x6f2a3e00, 7),
    ("LocalMultiplayerJoin", 0x6f2a35e0, 8),
    ("LocalMultiplayerCreate", 0x6f2a3a60, 9),
    ("LocalMultiplayerLoad", 0x6f2a3c70, 10),
    ("GameChatroom", 0x6f2a29c0, 11),
    ("ScoreScreenFrame", 0x6f2a39e0, 12),
    ("ViewReplayScreen", 0x6f2a3760, 13),
    ("LoadSavedGameScreen", 0x6f2a2bd0, 14),
    ("BattleNetMainFrame", 0x6f2a4730, 15),
    ("BattleNetChatroom", 0x6f2a3bf0, 16),
    ("QuickReplayDialog", 0x6f2a33e0, -1),
    ("QuickReplayConfirmDialog", 0x6f2a3660, -1),
    ("TeamSetup", 0x6f2a4520, -1),
    ("PlayerSlot", 0x6f2a3ae0, -1),
    ("TeamColorMenu", 0x6f2a3360, -1),
    ("LoadingPlayerSlot", 0x6f2a2840, -1),
    ("MinimapImage", 0x6f2a4400, -1),
];

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn load() -> Vec<u8> {
    let path = Path::new(GAME_DLL);
    assert!(path.exists(), "缺基准目标 Game.dll");
    let data = std::fs::read(path).expect("Game.dll 读取失败");
    assert_eq!(
        hex(&sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll 哈希与登记不符"
    );
    data
}

/// 24 屏描述符逐行比对（E-0008c 表）。
#[test]
fn screen_descriptors_match_e0008c() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    let screens = Screens::parse(&image).expect("描述符表解析失败");

    assert_eq!(screens.descriptors().len(), 24, "描述符项数与 E-0008 不符");
    for (i, desc) in screens.descriptors().iter().enumerate() {
        let (title, builder, audio) = EXPECTED[i];
        assert_eq!(desc.index, i);
        assert_eq!(desc.title, title, "第 {i} 屏标题不符");
        assert_eq!(desc.builder_va, builder, "第 {i} 屏构建函数不符");
        assert_eq!(desc.audio_slot, audio, "第 {i} 屏音频索引不符");
    }

    // 主屏枚举 0..0x10 有音频，17..23 对话框/子屏音频 -1（E-0008）。
    assert_eq!(screens.main_screen_count(), 17);
    for i in 0..17 {
        assert_ne!(screens.descriptors()[i].audio_slot, NO_AUDIO);
    }
    for i in 17..24 {
        assert_eq!(screens.descriptors()[i].audio_slot, NO_AUDIO);
    }
}

/// 构建函数族地址范围（E-0008 未决项：24 个构建函数 0x6f2a2xxx–0x6f2a4xxx 族）。
#[test]
fn builders_stay_in_glue_constructor_family() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    let screens = Screens::parse(&image).expect("描述符表解析失败");
    for desc in screens.descriptors() {
        assert!(
            (0x6f2a2000..=0x6f2a5000).contains(&desc.builder_va),
            "{} 的构建函数 {:x} 不在构建器族内",
            desc.title,
            desc.builder_va
        );
    }
}

/// GlueScreen 音频槽表 17 对（E-0008：A=音乐名 / B=背景循环帧名；
/// 三取值 A∈{"","GlueMusic","ChatMusic"}、B∈{"","GlueScreenLoop","GlueScreenBnetLoop"}）。
#[test]
fn audio_slots_match_e0008() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    let screens = Screens::parse(&image).expect("描述符表解析失败");
    let slots = screens.audio_slots();
    assert_eq!(slots.len(), 17, "音频槽数与 E-0008 不符");

    let glue = Some("GlueMusic");
    let chat = Some("ChatMusic");
    let loop_frame = Some("GlueScreenLoop");
    let bnet_loop = Some("GlueScreenBnetLoop");
    let empty = Some("");
    let expect: [(Option<&str>, Option<&str>); 17] = [
        (None, empty), // 0 Title：音乐指针为 NULL
        (empty, empty),
        (glue, loop_frame),
        (empty, loop_frame),
        (empty, loop_frame),
        (glue, loop_frame),
        (glue, loop_frame),
        (glue, empty),
        (glue, loop_frame),
        (glue, loop_frame),
        (glue, loop_frame),
        (empty, loop_frame),
        (empty, empty),
        (glue, loop_frame),
        (glue, loop_frame),
        (empty, empty),
        (chat, bnet_loop),
    ];
    for (i, (music, frame)) in expect.into_iter().enumerate() {
        assert_eq!(slots[i].music, music, "第 {i} 槽音乐名不符");
        assert_eq!(slots[i].loop_frame, frame, "第 {i} 槽循环帧名不符");
    }
}

/// 屏→音频槽索引（E-0008：经描述符 +8 索引；音频 -1 的屏无音频）。
#[test]
fn screen_to_audio_resolution() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    let screens = Screens::parse(&image).expect("描述符表解析失败");

    // 主菜单（枚举 2）= GlueMusic + GlueScreenLoop。
    let main = screens.audio_for(2).expect("主菜单应有音频槽");
    assert_eq!(main.music, Some("GlueMusic"));
    assert_eq!(main.loop_frame, Some("GlueScreenLoop"));

    // Battle.net 聊天室（枚举 16）= ChatMusic + GlueScreenBnetLoop。
    let bnet = screens.audio_for(16).expect("Battle.net 聊天室应有音频槽");
    assert_eq!(bnet.music, Some("ChatMusic"));
    assert_eq!(bnet.loop_frame, Some("GlueScreenBnetLoop"));

    // 对话框/子屏（音频 -1）解析不出槽位。
    assert_eq!(screens.audio_for(17), None);
    assert_eq!(screens.audio_for(23), None);
    // 越界枚举同样返回 None，不 panic。
    assert_eq!(screens.audio_for(24), None);

    // 槽 0 音乐指针为 NULL（原版数据如此，不代表"无音乐"语义——语义未证）。
    let title = screens.audio_for(0).expect("Title 屏应有音频槽");
    assert_eq!(title.music, None);
    assert_eq!(title.loop_frame, Some(""));
    assert_eq!(AudioSlot::new(None, Some("")).music, None);
}

/// `%s_V%d` 版本化命名（E-0008 音频名拼装 / E-0020 CampaignFile 同源格式；
/// 参数即 `DAT_6fb592f0` 原值，ROC/TFT 到数值的映射未单独取证）。
#[test]
fn version_suffixed_names() {
    assert_eq!(war3::glue::versioned_name("GlueMusic", 0), "GlueMusic_V0");
    assert_eq!(war3::glue::versioned_name("GlueMusic", 1), "GlueMusic_V1");
    assert_eq!(
        war3::glue::versioned_name("GlueScreenLoop", 1),
        "GlueScreenLoop_V1"
    );
    assert_eq!(
        war3::glue::versioned_name("CampaignFile", 0),
        "CampaignFile_V0"
    );
}
