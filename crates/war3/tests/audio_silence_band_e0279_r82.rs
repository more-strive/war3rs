//! 世界启动静音带宿主接线验收向量（E-0279 消费注记十八② 配方落码＝audio 台账
//! 轮 82；AUDIO-W13-SILENCE-W 2026-12-18·续跑令恢复轮；tr-audio 可写刀②）。
//!
//! 证据契约（在档，零新取证——纯消费零 REA job）：
//! - 站序：保存站 `FUN_6f1bb270`@0x6f1c802e（世界初始化 `FUN_6f76e960(1,1)` 之前、
//!   `FUN_6f339520(0)` 之后）／恢复站 `FUN_6f1bd9e0`@0x6f1c83e0（全出口汇入）／
//!   异常展开函子 0x6f8bde40 尾跳恢复体——`FUN_6f1c7fe0`（extent
//!   [0x6f1c7fe0,0x6f1c83f6)＝E-0238 §1）正常/异常各恰好一次恢复（E-0211 J3 全伪码
//!   raw `evidence/raw/out-20261114052555-job-qn8o.json` × `e0279d_static.py`
//!   `1a:*` × 消费注记十八① 三源 join；摘要 `evidence/summaries/audio-w12-silence-host.txt`
//!   sha256 `fb73a3ad2e1109e22897ba269828075b0a14e6fe755c98a70a4a06dae112917d`）。
//! - 字节值：保存 `local := word & 8`（**原值承载**，恒 0/8）；入带
//!   `FUN_6f33d2c0(8,0,0)` 清 bit3；出带 `enable := local != 0` 回写（同值零差集
//!   早退）；带内他位不受恢复影响。
//! - 承载形乙（消费注记十八④ 调度裁决）：位字＝进程级单源
//!   [`war3::audio::category`] `WORD`（引擎 `DAT_6fb694a4` 同形·文件后备初值
//!   0xffffffff）；[`AudioDirector.master_flags`]＝`WordView` 零尺寸视图。
//! - 产品接线（step_9 源面·V7）：带块＝begin_world 成功后→4.5 末；4.2 挂载站＋
//!   相机站＋4.5 main 带内；开跑站链（5）与 4.3/4.4 相对带界未证＝不入带
//!   （消费注记十八② 原文）。
//!
//! 验收向量（输入＝合成启动与退出行程，预期＝每出口后位字值与引擎站序一致）：
//! V0 站序/初值钉；V1 正常行程（守卫形＋显式字节对）；V2 已静音入带零差集；
//! V3 带内 Err 早退行程（恢复）；V4 带内 panic 展开行程（恢复＝展开函子产品
//! 对位）；V5 带内只回写 bit3；V6 进程单源视图（director 门消费）；V7 产品接线
//! 结构（step_9 源面机械断言）。`--nocapture` 输出 `SILENCE-BAND` 行。

use std::path::Path;

use war3::audio::category::silence_band::{
    restore_global, save_and_mute_global, SavedSfxBit, SilenceBandGuard, FN_BIT_GETTER, FN_RESTORE,
    FN_SAVE, RESTORE_CALL_SITE, SAVE_CALL_SITE, UNWIND_FUNCLET, WORLD_START,
};
use war3::audio::category::{self, WORD_INITIAL};
use war3::audio::{AudioDirector, LoopFrameState, RecordingBackend};
use war3::prefs::AudioToggle;

/// 类别位字进程单源串行闸（承载形乙）：本套件行程共享进程位字，并行线程串行
/// 承载——引擎侧单线程进程，产品无对应面。
static AUDIO_WORD_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
fn audio_word_guard() -> std::sync::MutexGuard<'static, ()> {
    AUDIO_WORD_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn repo_root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// V0 站序/初值钉（消费注记十八① 在档值复钉；extent 关系＝E-0238 §1）。
#[test]
fn v0_station_sequence_pins() {
    let _w = audio_word_guard();
    category::reset_to_initial();
    assert_eq!(WORLD_START, 0x6f1c_7fe0);
    assert_eq!(FN_SAVE, 0x6f1b_b270);
    assert_eq!(FN_BIT_GETTER, 0x6f33_a240);
    assert_eq!(FN_RESTORE, 0x6f1b_d9e0);
    assert_eq!(SAVE_CALL_SITE, 0x6f1c_802e);
    assert_eq!(RESTORE_CALL_SITE, 0x6f1c_83e0);
    assert_eq!(UNWIND_FUNCLET, 0x6f8b_de40);
    // 站序相对体界：入带站/恢复站都在 `FUN_6f1c7fe0` 体内，恢复站在体尾侧。
    assert!(SAVE_CALL_SITE > WORLD_START && SAVE_CALL_SITE < 0x6f1c_83f6);
    assert!(RESTORE_CALL_SITE > SAVE_CALL_SITE && RESTORE_CALL_SITE < 0x6f1c_83f6);
    // 位字进程初值＝文件后备全开（`c:file-init-all-on`）。
    assert_eq!(WORD_INITIAL, 0xffff_ffff);
    assert_eq!(category::word(), WORD_INITIAL, "进程初值＝文件后备全开");
    println!("SILENCE-BAND v0 station pins ok");
}

/// V1 正常行程（产品形＝守卫；字节值＝显式保存/恢复对）。
#[test]
fn v1_normal_journey_mutes_and_restores() {
    let _w = audio_word_guard();
    category::reset_to_initial();
    // 守卫形（step_9 产品形）：入带→出带（正常块尾 Drop）。
    let band = SilenceBandGuard::enter();
    assert_eq!(category::word(), WORD_INITIAL & !0x8, "带内 bit3 清");
    drop(band);
    assert_eq!(category::word(), WORD_INITIAL, "出带回全开");
    // 字节值形：保存值＝`word & 8` 原值承载；入带清位差集 0x8；出带按保存值回写。
    let (saved, muted) = save_and_mute_global();
    assert_eq!(saved.raw(), 0x8, "保存值＝word&8 原值承载");
    assert_eq!((muted.cleared, muted.raised), (0x8, 0), "入带清 bit3");
    assert_eq!(category::word(), 0xffff_fff7);
    let restored = restore_global(saved);
    assert_eq!(
        (restored.cleared, restored.raised),
        (0, 0x8),
        "出带置回 bit3"
    );
    assert_eq!(category::word(), WORD_INITIAL);
    println!("SILENCE-BAND v1 normal journey ok");
}

/// V2 已静音入带＝零差集（saved=0 → 出带清位零差集）。
#[test]
fn v2_already_muted_entry_is_noop() {
    let _w = audio_word_guard();
    category::set_word(0xffff_fff7);
    let band = SilenceBandGuard::enter();
    assert_eq!(category::word(), 0xffff_fff7, "已静音入带零差集");
    drop(band);
    assert_eq!(category::word(), 0xffff_fff7, "saved=0 → 出带零差集");
    // 显式字节对同判。
    let (saved, muted) = save_and_mute_global();
    assert_eq!(saved.raw(), 0);
    assert!(!muted.changed());
    let restored = restore_global(saved);
    assert!(!restored.changed());
    assert_eq!(category::word(), 0xffff_fff7);
    println!("SILENCE-BAND v2 already-muted entry ok");
}

/// V3 带内 Err 早退行程（4.2 None／4.5 Blocked 的产品形）：`return` 穿过守卫
/// 作用域 → Drop 恢复（`goto LAB_6f1c83d6` 汇入恢复站的产品对位）。
#[test]
fn v3_err_early_exit_restores() {
    let _w = audio_word_guard();
    category::reset_to_initial();
    fn band_body<F: FnOnce() -> Result<(), i32>>(f: F) -> Result<(), i32> {
        let _band = SilenceBandGuard::enter();
        f()
    }
    let out = band_body(|| Err(8));
    assert_eq!(out, Err(8), "早退码原样出");
    assert_eq!(category::word(), WORD_INITIAL, "Err 早退恢复");
    println!("SILENCE-BAND v3 err early-exit ok");
}

/// V4 带内 panic 展开行程＝异常展开函子 0x6f8bde40 尾跳恢复体的产品对位：
/// 守卫随 unwind Drop，位字恢复。
#[test]
fn v4_panic_unwind_restores() {
    let _w = audio_word_guard();
    category::reset_to_initial();
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _band = SilenceBandGuard::enter();
        assert_eq!(category::word(), 0xffff_fff7, "带内 bit3 清");
        panic!("band unwind probe");
    }));
    std::panic::set_hook(prev);
    assert!(out.is_err());
    assert_eq!(
        category::word(),
        WORD_INITIAL,
        "panic 展开恢复＝展开函子产品对位"
    );
    println!("SILENCE-BAND v4 panic unwind ok");
}

/// V5 恢复只回写 bit3：带内他位改写（屏乐门清）在出带后保留。
#[test]
fn v5_restore_touches_bit3_only() {
    let _w = audio_word_guard();
    category::reset_to_initial();
    let band = SilenceBandGuard::enter();
    let applied = category::apply_global(0x200, false);
    assert!(applied.changed());
    assert_eq!(category::word(), 0xffff_fdf7, "带内 bit3+bit9 皆清");
    drop(band);
    assert_eq!(category::word(), 0xffff_fdff, "bit3 恢复；带内 bit9 清保留");
    println!("SILENCE-BAND v5 restore touches bit3 only ok");
}

/// V6 进程单源视图：两 director 实例同源、toggle 经单源互见、带对 director 门
/// 消费可见（E-0129 事实⑤ 播放核头部门）。
#[test]
fn v6_process_single_source_view() {
    let _w = audio_word_guard();
    category::reset_to_initial();
    let mk = || AudioDirector {
        backend: RecordingBackend::new(),
        resolver: |_n: &str| None::<String>,
        master_flags: category::WordView,
        master_alt_gate: true,
        listener: [0.0; 3],
        cutoff_cap: 0.0,
        loop_frame: LoopFrameState {
            flag: false,
            handle: 0,
        },
        ui_volume: None,
        music_load_failed: false,
        session_present: false,
    };
    let mut a = mk();
    let mut b = mk();
    assert_eq!(
        a.master_flags.get(),
        b.master_flags.get(),
        "两实例读同一进程位字"
    );
    let applied = a.apply_audio_toggle(AudioToggle {
        pref_id: 0x1a,
        mask: 0x200,
        enable: false,
    });
    assert!(applied.changed());
    assert_eq!(
        b.master_flags.get(),
        WORD_INITIAL & !0x200,
        "toggle 经单源互见"
    );
    // 带对 director 门可见：入带清 bit3 → 点击音门关；出带恢复 → 门开。
    let band = SilenceBandGuard::enter();
    assert!(
        b.play_click_sound("x.wav", false).is_none(),
        "带内 bit3 清＝门关"
    );
    drop(band);
    assert!(b.play_click_sound("x.wav", false).is_some(), "带外门开");
    println!("SILENCE-BAND v6 single-source view ok");
}

/// V7 产品接线结构（step_9 源面机械断言；消费注记十八② 原文逐条）：
/// 守卫恰一站；带块含 4.2 挂载站＋相机站＋4.5 main；带块在开跑站链前闭合；
/// 带内恰两 Err 早退（EXIT_SCRIPT）且无其他退出码；开跑站链/4.3/4.4 全在带外。
#[test]
fn v7_step9_wiring_shape() {
    let src =
        std::fs::read_to_string(repo_root().join("crates/war3/src/bin/game_client/world_build.rs"))
            .expect("world_build.rs 可读")
            .replace("\r\n", "\n");
    // 守卫恰一站。
    let guard_token = "SilenceBandGuard::enter()";
    assert_eq!(src.matches(guard_token).count(), 1, "step_9 守卫恰一站");
    let i_enter = src.find(guard_token).unwrap();
    // 入带站序：begin_world 成功后（begin_world 站先于守卫站）。
    let i_begin = src
        .find("chain.begin_world(host, true, 0, 0)")
        .expect("begin_world 站");
    assert!(i_begin < i_enter, "begin_world 先于入带站");
    // 带块闭合＝紧邻开跑站链注释（块界在此闭合＝开跑站链带外）。
    let tail_pin = "        }\n\n        // 5. 开跑站链";
    let i_tail = src
        .find(tail_pin)
        .expect("带块闭合形（带块 } + 空行 + 开跑站链注释）");
    assert!(i_enter < i_tail, "守卫在带块内");
    // 带内站点：4.2 挂载站＋相机站＋4.5 main 全在 [入带, 带块闭合] 窗内。
    for token in [
        "install_hero_misc_constants",
        "initialize_camera_from_player_start",
        "run_main_at_world_start",
    ] {
        let i = src.find(token).expect(token);
        assert!(i_enter < i && i < i_tail, "{token} 应在带块窗内");
    }
    // 带内退出集合：恰两 Err 早退（EXIT_SCRIPT＝4.2 None／4.5 Blocked）；带内
    // 零其他退出码（EXIT_WORLD/JASS/MAP/USAGE）；panic 路＝expect 站在带内。
    let band_text = &src[i_enter..i_tail];
    assert_eq!(
        band_text.matches("return Err(").count(),
        2,
        "带内恰两 Err 早退"
    );
    for bad in ["EXIT_WORLD", "EXIT_JASS", "EXIT_MAP", "EXIT_USAGE"] {
        assert!(!band_text.contains(bad), "带内不得出现 {bad} 出口");
    }
    assert!(
        band_text.contains("return Err(EXIT_SCRIPT)"),
        "带内 Err 早退＝EXIT_SCRIPT"
    );
    assert!(
        band_text.contains(".expect(\"装载核期引导成功后车道必在场\")"),
        "panic 路（装载核期 expect）在带内＝守卫展开恢复覆盖"
    );
    // 带外站点：开跑站链（open_gate/记录流 0x1c GameReady）与 4.3/4.4
    // （misc_sources/row_selector）全部在带块闭合之后。misc_sources/
    // row_selector 在文件头 WorldLaunch 结构体字段有早出现（类型路径）——按
    // 末现（4.3/4.4 调用站）取位。open_gate 亦控制步骤 4 的 0x10/0x1b 世界
    // 启动记录支（须在入带前），故开跑站 0x1c 取末现、世界启动记录取首现。
    let i_step5 = src.find(tail_pin).unwrap() + tail_pin.len();
    let i_rec_start = src
        .find("ChainRecord::new(0x10")
        .expect("步骤 4 记录流世界启动站应存在");
    assert!(i_rec_start < i_enter, "世界启动记录流站应在入带前");
    for token in [
        "args.open_gate",
        "world_entry::local_ready::game_ready_record()",
    ] {
        let i = src.rfind(token).unwrap_or_else(|| panic!("{token} 应存在"));
        assert!(i > i_step5, "{token} 应在带外（带块闭合之后）");
    }
    for token in [
        "game_hud::resources::misc_sources",
        "game_hud::resources::row_selector",
    ] {
        let i = src.rfind(token).unwrap_or_else(|| panic!("{token} 应存在"));
        assert!(i > i_step5, "{token} 末现（调用站）应在带外");
    }
    println!("SILENCE-BAND v7 step_9 wiring shape ok");
}

/// V8 保存值原值承载形（SavedSfxBit 位读取原语直检；`FUN_6f33a240` 无布尔归一）。
#[test]
fn v8_saved_bit_raw_shape() {
    assert_eq!(SavedSfxBit::read(0xffff_ffff).raw(), 0x8);
    assert_eq!(SavedSfxBit::read(0xffff_fff7).raw(), 0x0);
    assert!(SavedSfxBit::read(0x8).was_enabled());
    assert!(!SavedSfxBit::read(0x0).was_enabled());
    println!("SILENCE-BAND v8 saved-bit raw shape ok");
}
