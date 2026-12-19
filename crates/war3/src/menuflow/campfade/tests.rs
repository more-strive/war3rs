//! 屏 7 `SlidingDoors` 淡入淡出精灵装配＋定时器时长源单测（E-0270 增补·MENU-CAMPLOAD-EV
//! 事实⑥；2026-12-20 R514 MENU-CAMPFADE-W）。`super::` 指 `campfade` 模块。
//!
//! 期望值源＝摘要件 `evidence/summaries/menu-campload-ev.txt`（117/117）与探针 PIN
//! `ASSET`；经真实 `assemble` 走生效 MPQ 链（补丁档覆盖序）。

use std::path::{Path, PathBuf};

use super::{timer_durations, CampaignFadeTimerDurations};
use crate::glue::evtrt;
use crate::menuflow::assemble::assemble;
use crate::menuflow::cornerseq::CAMPAIGN_SCREEN;
use crate::menuflow::{MenuConfig, PrefsStoreKind};

fn corpus_gamedir() -> Option<PathBuf> {
    let gamedir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("testdata")
        .join("WarcraftIIIFrozenThrone");
    gamedir.join("War3Patch.mpq").is_file().then_some(gamedir)
}

fn assemble_menu(gamedir: &Path) -> crate::menuflow::runtime::MenuRuntime {
    let cfg = MenuConfig {
        datadir: Some(gamedir.to_string_lossy().into_owned()),
        headless: true,
        prefs_store: PrefsStoreKind::Memory,
        boot_screen: Some(2),
        ..Default::default()
    };
    assemble(&cfg).expect("assemble menu")
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-6
}

/// 装配：屏 7 `SlidingDoors` 帧 `BackgroundArt`（`.mdl` 四档全缺）→ `.mdx` 变体（生效
/// War3Patch.mpq 1752B）→ MDLX 解析；站级请求时长 (7,0x13)/(7,0x15)/(7,0x14)＝1.000s
/// （Birth／Death／Death），入场跟进请求 {stand}＝0.334s。
#[test]
fn campaign_fade_assembles_from_effective_fdf_and_mdx() {
    let Some(gamedir) = corpus_gamedir() else {
        println!("SKIP campaign_fade_assemble: corpus missing");
        return;
    };
    let m = assemble_menu(&gamedir);
    let sprite = m.campaign_fade.as_ref().expect("campaign_fade assembled");
    assert_eq!(
        sprite.art, r"UI\Glues\SinglePlayer\Campaign-Fade\Campaign-Fade.mdl",
        "FDF BackgroundArt 字面"
    );
    assert_eq!(
        sprite.open_path, r"UI\Glues\SinglePlayer\Campaign-Fade\Campaign-Fade.mdx",
        ".mdl 链读 miss→.mdx 变体（E-0183）"
    );
    assert_eq!(sprite.sequences, ["Birth", "Stand", "Death"], "SEQS 名表");
    let durations: Vec<f32> = sprite.seq_meta.iter().map(|s| s.duration_sec).collect();
    assert_eq!(durations.len(), 3, "SEQS 恰 3 条");
    assert!(
        near(durations[0], 1.0) && near(durations[1], 0.334) && near(durations[2], 1.0),
        "SEQS 区间时长 1000/334/1000ms，得 {durations:?}"
    );
    // 站级请求时长查询（与角层 query_corner_media_duration 同型入口）。
    let q = |m: &crate::menuflow::runtime::MenuRuntime, ids: &[u32]| {
        m.query_campaign_fade_media_duration(ids)
    };
    assert!(
        near(q(&m, &evtrt::CAMPAIGN_FADE_REQ_DELAY_PATH), 1.0),
        "延迟路请求 birth→Birth 1.000s"
    );
    assert!(
        near(q(&m, &evtrt::CAMPAIGN_FADE_REQ_BACK_TEARDOWN), 1.0),
        "Back 拆卸支请求 death→Death 1.000s"
    );
    assert!(
        near(q(&m, &evtrt::CAMPAIGN_FADE_REQ_MISSION_TAIL), 1.0),
        "进任务尾请求 death→Death 1.000s"
    );
    assert!(
        near(q(&m, &evtrt::CAMPAIGN_FADE_REQ_ENTRY_FOLLOWUP), 0.334),
        "入场跟进请求 stand→Stand 0.334s"
    );
    assert_eq!(
        timer_durations(m.campaign_fade.as_ref()),
        CampaignFadeTimerDurations {
            delay_path_013: 1.0,
            back_teardown_015: 1.0,
            mission_tail_014: 1.0,
        },
        "三站时长表"
    );
}

/// sync 接线：`sync_timer_media_for_screen(7)` 登记三键（切屏前未登记）；他屏同步不动屏 7
/// 三键；模型缺席＝全 0.0（`FUN_6f7c0480` 停摆臂如实承载）。
#[test]
fn sync_timer_media_for_screen7_registers_three_station_durations() {
    let Some(gamedir) = corpus_gamedir() else {
        println!("SKIP sync_timer_media_screen7: corpus missing");
        return;
    };
    let mut m = assemble_menu(&gamedir);
    // 切屏同步前未登记（0.0）。
    for tag in [0x13u32, 0x15, 0x14] {
        assert_eq!(
            m.rt.timer_media_duration(CAMPAIGN_SCREEN, tag),
            0.0,
            "同步前 (7,{tag:#x}) 未登记"
        );
    }
    m.sync_timer_media_for_screen(CAMPAIGN_SCREEN);
    for tag in [0x13u32, 0x15, 0x14] {
        assert_eq!(
            m.rt.timer_media_duration(CAMPAIGN_SCREEN, tag),
            1.0,
            "同步后 (7,{tag:#x})＝1.000s"
        );
    }
    // 交叉核：sync 三键 ≡ 纯核 timer_durations（同源站级请求 id）。
    let d = timer_durations(m.campaign_fade.as_ref());
    assert_eq!(
        (
            m.rt.timer_media_duration(CAMPAIGN_SCREEN, 0x13),
            m.rt.timer_media_duration(CAMPAIGN_SCREEN, 0x15),
            m.rt.timer_media_duration(CAMPAIGN_SCREEN, 0x14),
        ),
        (d.delay_path_013, d.back_teardown_015, d.mission_tail_014),
        "sync 登记值与纯核时长表逐键相等"
    );
    // 他屏同步不动屏 7 三键。
    m.sync_timer_media_for_screen(4);
    for tag in [0x13u32, 0x15, 0x14] {
        assert_eq!(m.rt.timer_media_duration(CAMPAIGN_SCREEN, tag), 1.0);
    }
    // 模型缺席＝全 0.0。
    m.campaign_fade = None;
    m.sync_timer_media_for_screen(CAMPAIGN_SCREEN);
    for tag in [0x13u32, 0x15, 0x14] {
        assert_eq!(
            m.rt.timer_media_duration(CAMPAIGN_SCREEN, tag),
            0.0,
            "模型缺席 (7,{tag:#x})＝0.0"
        );
    }
    assert!(
        near(
            m.query_campaign_fade_media_duration(&evtrt::CAMPAIGN_FADE_REQ_DELAY_PATH),
            0.0
        ) && m.query_campaign_fade_media_duration(&evtrt::CAMPAIGN_FADE_REQ_DELAY_PATH) == 0.0,
        "模型缺席查询＝0.0"
    );
}
