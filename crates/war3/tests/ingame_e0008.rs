//! E-0008 屏索引 × `glue::ingame` 相位常量 的真档互锁。
//!
//! `glue::ingame` 只取生命周期用到的四个屏号（`0/1/2/12`）与无屏哨兵 `0x11`。
//! 这些号若与描述符表物理序脱钩，相位机就会在错误的屏上推进——所以此处**逐项
//! 对合活档**（sha256 门），而不是让常量自己对自己。
//!
//! 语料缺失=测试红，不做跳过（与 `glue_e0029` 同纪律）。

mod common;

use common::sha256;
use std::path::Path;
use war3::glue::{ingame, Screens};
use war3::pe::PeImage;

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 读活档并把 `Screens` 交给闭包（借用随闭包结束释放，不做泄漏）。
fn with_screens<R>(f: impl FnOnce(&Screens<'_>) -> R) -> R {
    let path = Path::new(GAME_DLL);
    assert!(path.exists(), "缺基准目标 Game.dll");
    let data = std::fs::read(path).expect("Game.dll 读取失败");
    assert_eq!(
        hex(&sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll 哈希与登记不符"
    );
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    let screens = Screens::parse(&image).expect("描述符表解析失败");
    f(&screens)
}

/// 生命周期用到的四个屏号与描述符表逐项同名。
#[test]
fn phase_screen_indices_match_descriptor_table() {
    with_screens(|s| {
        let expect = [
            (ingame::screen::TITLE, "Title"),
            (ingame::screen::LOADING, "Loading"),
            (ingame::screen::MAIN_MENU, "MainMenuFrame"),
            (ingame::screen::SCORE_SCREEN, "ScoreScreenFrame"),
        ];
        for (idx, name) in expect {
            let desc = s
                .descriptor(idx as usize)
                .unwrap_or_else(|| panic!("屏 {idx} 不在描述符表内"));
            assert_eq!(desc.index, idx as usize);
            assert_eq!(desc.title, name, "屏 {idx} 标题与 ingame 常量不符");
        }
    });
}

/// 无屏哨兵 `0x11` 与描述符表枚举 `17=QuickReplayDialog` **数字同而命名空间异**。
///
/// E-0008 增补的关键澄清。若哪天有人把 `NO_SCREEN` 改成别的值、或把 `0x11`
/// 当装载/对局屏处理，本测试立刻红。
#[test]
fn no_screen_sentinel_is_not_a_descriptor_screen() {
    with_screens(|s| {
        assert_eq!(ingame::screen::NO_SCREEN, 0x11);
        let desc = s.descriptor(0x11).expect("枚举 17 应在表内");
        assert_eq!(desc.title, "QuickReplayDialog");
        assert_ne!(desc.title, "Loading", "0x11 不得被当成装载屏");
        // 哨兵不是主屏枚举（0..0x10），也不是本模块用到的任一屏号。
        for idx in [
            ingame::screen::TITLE,
            ingame::screen::LOADING,
            ingame::screen::MAIN_MENU,
            ingame::screen::SCORE_SCREEN,
        ] {
            assert_ne!(idx, ingame::screen::NO_SCREEN);
        }
    });
}

/// §13 实测时间线：屏序与描述符表一致，且毫秒单调（否则回放乱序）。
#[test]
fn observed_timeline_is_well_formed() {
    with_screens(|s| {
        for sample in ingame::OBSERVED_LOAD_TO_GAME.iter() {
            if sample.screen_enum == ingame::screen::NO_SCREEN {
                continue; // 哨兵不在描述符表命名空间内。
            }
            assert!(
                s.descriptor(sample.screen_enum as usize).is_some(),
                "采样屏 {} 不在描述符表内",
                sample.screen_enum
            );
        }
        let mut prev = 0;
        for sample in ingame::OBSERVED_LOAD_TO_GAME.iter() {
            assert!(sample.t_ms > prev, "时间线非升序：{}", sample.t_ms);
            prev = sample.t_ms;
        }
        // 时序事实：CGameUI 首次在位时屏仍是装载屏（§13 读数，非推断）。
        let first_ui = ingame::OBSERVED_LOAD_TO_GAME
            .iter()
            .find(|s| s.ui_present)
            .expect("时间线应含 CGameUI 在位样本");
        assert_eq!(
            first_ui.screen_enum,
            ingame::screen::LOADING,
            "构造期落在装载屏之外，与 §13 实测冲突"
        );
    });
}
