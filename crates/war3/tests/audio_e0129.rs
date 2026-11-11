//! E-0129 证据检查：音频消费链静态契约活档互证。
//!
//! 期望值取自 docs/evidence/e0129.md 事实①-⑩ 与摘要
//! `evidence/summaries/e0129-audio.txt`（§1 导入面 / §3 包装层映射 / §4 消费方
//! 调用面），不从实现输出倒推。语料缺失/任何一处活档字节与编入常量不符 = 测试红，
//! 不做跳过。

mod common;

use common::sha256;
use std::collections::BTreeSet;
use std::path::Path;
use war3::audio::{chain, global, mss, strings};
use war3::glue::controls;
use war3::imports;
use war3::pe::PeImage;
use war3::rtti;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const WAR3_EXE_SHA256: &str = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn load(name: &str, expect_sha: &str) -> Vec<u8> {
    let path = Path::new(CORPUS).join(name);
    assert!(path.exists(), "缺基准目标 {name}");
    let data = std::fs::read(&path).expect("{name} 读取失败");
    assert_eq!(hex(&sha256(&data)), expect_sha, "{name} 哈希与登记不符");
    data
}

/// ① 常量面对表（事实①②⑧；摘要 §1/§3 期望值）。
#[test]
fn family_table_matches_e0129_summary() {
    // 分族计数和=110（事实②）
    let total: usize = mss::FAMILY_COUNTS.iter().map(|(_, n)| n).sum();
    assert_eq!(total, mss::IMPORT_TOTAL, "八族计数和");
    assert_eq!(mss::IMPORT_TOTAL, 110);
    assert_eq!(mss::DIRECT_CALL_SITES, 184);

    // 包装层 18 行：AIL 名无重复、包装体都在音频模块区 0x6f141000–0x6f172000
    assert_eq!(mss::AIL_WRAPPERS.len(), 18);
    let names: BTreeSet<&str> = mss::AIL_WRAPPERS.iter().map(|w| w.ail_name).collect();
    assert_eq!(names.len(), 18, "AIL 名无重复");
    for w in &mss::AIL_WRAPPERS {
        assert!(
            (0x6f14_1000..0x6f17_2000).contains(&w.wrapper_va),
            "{} 包装体 0x{:08x} 不在音频模块区",
            w.ail_name,
            w.wrapper_va
        );
    }
    // 一体启动体被四行共享（startup/open/close/redist；shutdown 独立包装体 0x6f145a60，事实⑧）
    let startup_users = mss::AIL_WRAPPERS
        .iter()
        .filter(|w| w.wrapper_va == mss::SUBSYS_STARTUP)
        .count();
    assert_eq!(startup_users, 4, "SUBSYS_STARTUP 四行共享");

    // 与 E-0108 控件族点击音锚交叉（同址对合）
    assert_eq!(chain::CLICK_FIND, controls::behavior::CLICK_SOUND);
    assert_eq!(chain::CHECK_FIND, controls::behavior::CHECK_SOUND);

    // 断言串四条与详情档逐字
    assert_eq!(
        strings::NO_DRIVER,
        "Error, cannot open Miles digital sound driver!"
    );
}

/// ② 双二进制 mss32 导入面（事实①：名集完全同一/110/THUNK_ONLY 两名在场）。
#[test]
fn mss32_import_sets_identical_across_binaries() {
    let game = load("Game.dll", GAME_DLL_SHA256);
    let war3exe = load("War3.exe", WAR3_EXE_SHA256);
    let game_img = PeImage::parse(&game).expect("Game.dll PE 解析失败");
    let exe_img = PeImage::parse(&war3exe).expect("War3.exe PE 解析失败");

    let game_names = imports::imported_names(&game_img, "Mss32.dll").expect("Game.dll mss32 导入");
    let exe_names = imports::imported_names(&exe_img, "Mss32.dll").expect("War3.exe mss32 导入");
    assert_eq!(game_names.len(), mss::IMPORT_TOTAL, "Game.dll mss32 导入数");
    assert_eq!(exe_names.len(), mss::IMPORT_TOTAL, "War3.exe mss32 导入数");

    let g: BTreeSet<&str> = game_names.iter().map(String::as_str).collect();
    let e: BTreeSet<&str> = exe_names.iter().map(String::as_str).collect();
    assert_eq!(g, e, "双二进制 mss32 导入名集完全同一（delta=空）");

    for name in mss::THUNK_ONLY {
        assert!(g.contains(name), "THUNK_ONLY 名 {name} 不在导入名集");
    }
    // 包装层 18 行 AIL 名全部在导入名集
    for w in &mss::AIL_WRAPPERS {
        assert!(g.contains(w.ail_name), "{} 不在 mss32 导入名集", w.ail_name);
    }
}

/// ③ 活档互证：18 包装体 is_code + 首呼点 FF15 字节 + 消费链 FUN 全落 .text。
#[test]
fn wrappers_and_chain_live_in_game_dll() {
    let game = load("Game.dll", GAME_DLL_SHA256);
    let image = PeImage::parse(&game).expect("Game.dll PE 解析失败");

    for w in &mss::AIL_WRAPPERS {
        assert!(
            rtti::is_code(&image, w.wrapper_va),
            "{} 包装体 0x{:08x} 不在 .text",
            w.ail_name,
            w.wrapper_va
        );
        // 首呼点两字节 = FF 15（call [IAT 槽]，摘要 §3 的 IAT 前缀模式）
        let rva = image
            .va_to_rva(w.first_call_va)
            .unwrap_or_else(|| panic!("{} 首呼点不在映射", w.ail_name));
        let bytes = image
            .read(rva, 2)
            .unwrap_or_else(|| panic!("{} 首呼点读不出", w.ail_name));
        assert_eq!(
            bytes,
            [0xFF, 0x15],
            "{} 首呼点 0x{:08x} 非 FF15",
            w.ail_name,
            w.first_call_va
        );
    }

    // 消费链 FUN 全落 .text（事实③-⑩逐体）
    let chain_fns: [(u32, &str); 22] = [
        (chain::CLICK_FIND, "CLICK_FIND"),
        (chain::CHECK_FIND, "CHECK_FIND"),
        (chain::SCREEN_MUSIC_LOOKUP, "SCREEN_MUSIC_LOOKUP"),
        (chain::VARIANT_ENUM_START, "VARIANT_ENUM_START"),
        (chain::SCREEN_MUSIC_PLAY, "SCREEN_MUSIC_PLAY"),
        (chain::SCREEN_MUSIC_TRACK, "SCREEN_MUSIC_TRACK"),
        (chain::PLAY_CORE, "PLAY_CORE"),
        (chain::VOLUME_JITTER, "VOLUME_JITTER"),
        (chain::NAME_BUILD, "NAME_BUILD"),
        (chain::SUBMIT_ENGINE, "SUBMIT_ENGINE"),
        (chain::SCREEN_MUSIC_STOP, "SCREEN_MUSIC_STOP"),
        (chain::STOP_INNER, "STOP_INNER"),
        (chain::STOP_BY_CLASS, "STOP_BY_CLASS"),
        (chain::LOOP_FRAME, "LOOP_FRAME"),
        (chain::LOOP_CREATE, "LOOP_CREATE"),
        (chain::LOOP_START, "LOOP_START"),
        (chain::UI_VOLUME, "UI_VOLUME"),
        (chain::UI_VOLUME_FINISH, "UI_VOLUME_FINISH"),
        (chain::CHANNEL_GATE, "CHANNEL_GATE"),
        (chain::SND_LOAD, "SND_LOAD"),
        (chain::SESSION_STORE, "SESSION_STORE"),
        (chain::SESSION_INIT, "SESSION_INIT"),
    ];
    for (va, name) in chain_fns {
        assert!(rtti::is_code(&image, va), "{name} 0x{va:08x} 不在 .text");
    }

    // 全局锚：可读、非 .text（.data/.rdata 区数据）
    let globals: [(u32, &str); 21] = [
        (global::MASTER_FLAGS, "MASTER_FLAGS"),
        (global::MASTER_OBJECT, "MASTER_OBJECT"),
        (global::MASTER_ALT_GATE, "MASTER_ALT_GATE"),
        (global::MUSIC_LOAD_FAILED, "MUSIC_LOAD_FAILED"),
        (global::LISTENER_3D, "LISTENER_3D"),
        (global::HSOUND_CAP, "HSOUND_CAP"),
        (global::DIGITAL_DRIVER, "DIGITAL_DRIVER"),
        (global::CLASS_TABLE_A, "CLASS_TABLE_A"),
        (global::CLASS_TABLE_B, "CLASS_TABLE_B"),
        (global::SND_HASH_TABLE, "SND_HASH_TABLE"),
        (global::AUDIO_SESSION, "AUDIO_SESSION"),
        (global::PENDING_MUSIC, "PENDING_MUSIC"),
        (global::MUSIC_ACTIVE, "MUSIC_ACTIVE"),
        (global::MUSIC_HANDLES, "MUSIC_HANDLES"),
        (global::LOOP_SINGLETON, "LOOP_SINGLETON"),
        (global::LOOP_FLAG, "LOOP_FLAG"),
        (global::LOOP_QUERY, "LOOP_QUERY"),
        (global::VARIANT_COUNT, "VARIANT_COUNT"),
        (global::VARIANT_CAPACITY, "VARIANT_CAPACITY"),
        (global::UI_AUDIO_TAG, "UI_AUDIO_TAG"),
        (global::CHANNEL_GATE_FLAGS, "CHANNEL_GATE_FLAGS"),
    ];
    for (va, name) in globals {
        // 全局锚合法位 = 落在某段虚拟范围内（含 .data 未初始化尾部=BSS 运行期
        // 分配区，如 LISTENER_3D/PENDING_MUSIC 族——文件无映射是 PE 正常语义）
        // 且不在 .text。
        let rva = image.va_to_rva(va).expect("{name} VA 换算失败");
        let in_virtual = image.sections().iter().any(|s| {
            rva >= s.virtual_address
                && rva
                    < s.virtual_address
                        .saturating_add(s.virtual_size.max(s.raw_size))
        });
        assert!(in_virtual, "{name} 0x{va:08x} 不在映像段虚拟范围");
        assert!(!rtti::is_code(&image, va), "{name} 不应落在 .text");
    }
}

/// ④ 断言串四条在 Game.dll 数据段逐字可寻（事实⑤⑥⑧）。
#[test]
fn assertion_strings_present_in_game_dll() {
    let game = load("Game.dll", GAME_DLL_SHA256);
    let image = PeImage::parse(&game).expect("Game.dll PE 解析失败");

    let probes: [(&str, &str); 4] = [
        (strings::CUTOFF, "CUTOFF"),
        (strings::ALL_DISABLED, "ALL_DISABLED"),
        (strings::NO_DRIVER, "NO_DRIVER"),
        (strings::ZERO_VOLUME, "ZERO_VOLUME"),
    ];
    for (needle, name) in probes {
        let needle_b = needle.as_bytes();
        let mut found = false;
        for sec in image.sections() {
            // 只在已初始化原始数据里找（.rdata/.data 等）
            let Some(bytes) = image.read(sec.virtual_address, sec.raw_size as usize) else {
                continue;
            };
            if find_sub(bytes, needle_b) {
                found = true;
                break;
            }
        }
        assert!(found, "断言串 {name} 未在数据段找到：{needle:?}");
    }
}

fn find_sub(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}
