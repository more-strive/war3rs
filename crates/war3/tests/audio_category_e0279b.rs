//! E-0279 增补⑯①甲——世界启动静音带（入口保存体 `FUN_6f1bb270`／出口恢复体
//! `FUN_6f1bd9e0`）消费刀（批次 b；批次 a＝`audio_category_e0279.rs`）。
//!
//! 写码窗：AUDIO-W5R 对账核转窗（2026-12-11；纯消费零 REA job／零 Unicorn／零
//! War3.exe）。权威面＝`docs/evidence/e0279.md` 增补⑯①（两寄存器掩码站宿主定谳）
//! 与增补⑯③（执行台③ `t7`：`FUN_6f33d2c0` 7 掩码清/置位字终值）；指令级钉＝
//! `evidence/parsers/e0279d_static.py` `s1_silence_band`（`1a:*` 十检）与
//! `evidence/parsers/e0279c_static_a.py` `s_catbits`（`c:wrapper`：`test edx,edx`）；
//! 摘要＝`evidence/summaries/e0279d-audio-ev4.txt`（135/135，LF 归一 sha256
//! `f129e03f…`）。声明：钉值机械引用——每个断言先复读摘要锚串与静态钉元组，再对
//! 产品做位型断言；期望值不取自本实现输出（B1/B2 位字终值＝`t7`「清 m→~m；置 m→
//! 全开」m=8；保存值形＝`and eax,ecx`＋`mov [esi],eax` 原值 0 或 8）。消费窗零 REA
//! job。**全量未跑（多窗口令 2026-12-05）**。

mod common;

use std::path::Path;

use war3::audio::category::silence_band::{
    restore, restore_global, save_and_mute, save_and_mute_global, SavedSfxBit, FN_APPLY_WRAPPER,
    FN_BIT_GETTER, FN_RESTORE, FN_SAVE, RESTORE_CALL_SITE, SAVE_CALL_SITE, UNWIND_FUNCLET,
    WORLD_START,
};
use war3::audio::category::{self, apply, DriverUpdate, AMBIENT, MUSIC, SFX, WORD_INITIAL};
use war3::audio::{AudioDirector, LoopFrameState, PlayChannel, PlayRequest, RecordingBackend};

/// 详情档（权威面）。
const EV0279_DOC: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/evidence/e0279.md");
/// 执行台④摘要（`1a:*` 静音带十检的落盘面；`t7` 位字终值）。
const EV4_SUMMARY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0279d-audio-ev4.txt"
);
const EV4_SUMMARY_SHA256_LF: &str =
    "f129e03f314baa75c526f60dbd4e33bebbb3c7b90cf21e40a8ce232ec3cf9c7b";
/// 静音带静态钉（`s1_silence_band`）。
const EV4_STATIC: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/parsers/e0279d_static.py"
);
/// 清/置原语与包装静态钉（`s_catbits`）。
const EV3C_STATIC: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/parsers/e0279c_static_a.py"
);

fn sha256_hex(bytes: &[u8]) -> String {
    let d = common::sha256(bytes);
    let mut s = String::with_capacity(64);
    for b in d {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 读证据文件并归一 LF（autocrlf 检出形免疫）；文件缺席＝skip-with-reason。
fn read_lf(path: &str) -> Option<String> {
    let p = Path::new(path);
    let Ok(bytes) = std::fs::read(p) else {
        eprintln!("skip-with-reason: evidence missing: {}", p.display());
        return None;
    };
    let text = String::from_utf8(bytes).expect("证据文件为 UTF-8");
    Some(text.replace("\r\n", "\n"))
}

fn director(flags: u32) -> AudioDirector<RecordingBackend, fn(&str) -> Option<String>> {
    // 位字＝进程单源（承载形乙）：构造即按实参置字（引擎单帧局部镜像的套件形）。
    category::set_word(flags);
    AudioDirector {
        backend: RecordingBackend::new(),
        resolver: |name| Some(name.to_string()),
        master_flags: category::WordView,
        master_alt_gate: true,
        listener: [0.0; 3],
        cutoff_cap: 0.0,
        loop_frame: LoopFrameState {
            flag: true,
            handle: 0,
        },
        ui_volume: None,
        music_load_failed: false,
        session_present: false,
    }
}

// ===== 钉值复读（摘要锚串＋静态钉元组＋产品常量） =====

/// 先复读证据再断言产品：摘要 LF 归一 sha256 钉＋静音带两体的摘要锚串与指令级
/// 钉元组逐条在场；产品站址常量＝钉址。
#[test]
fn static_and_summary_anchors_restate_the_band_contract() {
    let Some(summary) = read_lf(EV4_SUMMARY) else {
        return;
    };
    assert_eq!(
        sha256_hex(summary.as_bytes()),
        EV4_SUMMARY_SHA256_LF,
        "e0279d 摘要 LF 归一 sha256 钉"
    );
    for anchor in [
        "FUN_6f33a240 读位字 bit3→[局部]；再 FUN_6f33d2c0(ecx=8,edx=0,push 0)=关 sfx",
        "[局部]→FUN_6f33d2c0(ecx=8,edx=值)",
        "保存站 0x6f1c802e",
        "恢复站 0x6f1c83e0",
        "异常展开函子 0x6f8bde40",
        "世界启动全程（含跑 main）sfx（bit3）静音、退出（含异常展开）还原",
        // 执行台③ t7：FUN_6f33d2c0(mask,enable,X=0) 位字终值
        "清 m→~m；置 m→全开",
    ] {
        assert!(summary.contains(anchor), "摘要锚串缺席：{anchor}");
    }
    let Some(pins) = read_lf(EV4_STATIC) else {
        return;
    };
    for anchor in [
        // 位读取原语 FUN_6f33a240：word & mask 原值
        "(0x6F33A240, \"mov\", \"eax,[0x6fb694a4]\")",
        "(0x6F33A245, \"and\", \"eax,ecx\")",
        // 入口保存体 FUN_6f1bb270：存值→关 sfx
        "(0x6F1BB273, \"mov\", \"ecx,8\")",
        "(0x6F1BB278, \"call\", \"0x6f33a240\")",
        "(0x6F1BB27D, \"xor\", \"edx,edx\")",
        "(0x6F1BB27F, \"mov\", \"[esi],eax\")",
        "(0x6F1BB283, \"lea\", \"ecx,[edx+8]\")",
        "(0x6F1BB286, \"call\", \"0x6f33d2c0\")",
        // 出口恢复体 FUN_6f1bd9e0：存值为 edx
        "(0x6F1BD9E0, \"mov\", \"edx,[ecx]\")",
        "(0x6F1BD9E2, \"mov\", \"ecx,8\")",
        "(0x6F1BD9E7, \"push\", \"0\")",
        "(0x6F1BD9E9, \"call\", \"0x6f33d2c0\")",
        // 两调用站＋异常展开函子
        "(0x6F1C802B, \"lea\", \"ecx,[ebp-0x18]\")",
        "(0x6F1C802E, \"call\", \"0x6f1bb270\")",
        "(0x6F1C83E0, \"call\", \"0x6f1bd9e0\")",
        "(0x6F8BDE40, \"lea\", \"ecx,[ebp-0x18]\")",
        "(0x6F8BDE43, \"jmp\", \"0x6f1bd9e0\")",
    ] {
        assert!(pins.contains(anchor), "静态钉元组缺席：{anchor}");
    }
    let Some(pins_c) = read_lf(EV3C_STATIC) else {
        return;
    };
    for anchor in [
        // 包装 FUN_6f33d2c0：test edx,edx → 置 FUN_6f339a60／清 FUN_6f3399d0
        "(0x6F33D2C3, \"test\", \"edx,edx\")",
        "(0x6F33D2CA, \"call\", \"0x6f339a60\")",
        "(0x6F33D2D3, \"call\", \"0x6f3399d0\")",
    ] {
        assert!(pins_c.contains(anchor), "包装钉元组缺席：{anchor}");
    }
    // 产品站址常量＝钉址
    assert_eq!(WORLD_START, 0x6f1c_7fe0, "世界启动编排本体");
    assert_eq!(FN_BIT_GETTER, 0x6f33_a240, "位读取原语");
    assert_eq!(FN_SAVE, 0x6f1b_b270, "入口保存体");
    assert_eq!(FN_RESTORE, 0x6f1b_d9e0, "出口恢复体");
    assert_eq!(FN_APPLY_WRAPPER, 0x6f33_d2c0, "位字改写包装");
    assert_eq!(SAVE_CALL_SITE, 0x6f1c_802e, "保存调用站");
    assert_eq!(RESTORE_CALL_SITE, 0x6f1c_83e0, "恢复调用站");
    assert_eq!(UNWIND_FUNCLET, 0x6f8b_de40, "异常展开函子");
    assert!(
        Path::new(EV0279_DOC).is_file(),
        "详情档 docs/evidence/e0279.md 在位"
    );
}

// ===== 验收向量 B1–B6（预期＝指令钉＋t7 执行级向量） =====

/// B1 全开态进入：保存值 `0x8`（`and eax,ecx` 原值）；位字 `0xffff_ffff`→
/// `0xffff_fff7`（t7 清 8）；差集 cleared=8；联动＝清臂三连；bit3 差集从动位请求
/// bits=8；无音乐链入口。
#[test]
fn b1_enter_from_all_on_saves_8_and_clears_only_bit3() {
    let mut word = WORD_INITIAL;
    let (saved, muted) = save_and_mute(&mut word);
    assert_eq!(saved.raw(), 0x8, "保存值＝word & 8 原值（mov [esi],eax）");
    assert!(saved.was_enabled(), "非零＝进入时 sfx 开");
    assert_eq!(
        (muted.before, muted.after, muted.cleared, muted.raised),
        (0xffff_ffff, 0xffff_fff7, 0x8, 0),
        "t7 清 m→~m（m=8）"
    );
    assert!(muted.changed());
    assert_eq!(
        muted.followers(),
        &[
            (0x6f32_9770, None),
            (0x6f32_62c0, None),
            (0x6f14_4700, None)
        ],
        "清臂三连"
    );
    assert_eq!(
        muted.driver_update(),
        Some(DriverUpdate {
            bits: 0x8,
            level: None,
        }),
        "bit3 差集从动位更新请求（位级沿既有口径）"
    );
    assert!(muted.music_entry().is_none());
}

/// B2 以保存值 `0x8` 恢复：`0xffff_fff7`→`0xffff_ffff`（t7 置→全开）；raised=8；
/// 联动＝置臂单站；无从动位请求、无音乐链入口。
#[test]
fn b2_restore_with_saved_8_sets_bit3_back_to_all_on() {
    let mut word = WORD_INITIAL;
    let (saved, _) = save_and_mute(&mut word);
    let restored = restore(&mut word, saved);
    assert_eq!(
        (
            restored.before,
            restored.after,
            restored.cleared,
            restored.raised
        ),
        (0xffff_fff7, 0xffff_ffff, 0, 0x8),
        "t7 置 m→全开（m=8；包装 test edx,edx 非零置位）"
    );
    assert_eq!(restored.followers(), &[(0x6f32_9770, Some(1))], "置臂单站");
    assert!(restored.driver_update().is_none());
    assert!(restored.music_entry().is_none());
}

/// B3 sfx 已关态进入：保存值 0；清位零差集不写回（位字不变、无联动）。
#[test]
fn b3_enter_with_sfx_already_off_saves_0_and_is_noop() {
    let mut word = WORD_INITIAL & !SFX;
    let (saved, muted) = save_and_mute(&mut word);
    assert_eq!(saved.raw(), 0, "保存值 0");
    assert!(!saved.was_enabled());
    assert!(!muted.changed(), "同值清位零差集（清原语 je 早退）");
    assert!(muted.followers().is_empty());
    assert!(muted.driver_update().is_none());
    assert_eq!(word, WORD_INITIAL & !SFX, "位字不动");
}

/// B4 以保存值 0 恢复：清位零差集——bit3 保持清，带内他位变动原样保留。
#[test]
fn b4_restore_with_saved_0_keeps_sfx_off_and_preserves_in_band_changes() {
    let mut word = WORD_INITIAL & !SFX;
    let (saved, _) = save_and_mute(&mut word);
    apply(&mut word, MUSIC, false);
    let inside = word;
    let restored = restore(&mut word, saved);
    assert!(!restored.changed(), "edx=0 → 清位，同值零差集");
    assert!(restored.followers().is_empty());
    assert_eq!(word, inside, "bit3 保持清；带内 music 位变动保留");
    assert_eq!(word & SFX, 0);
}

/// B5 带内他位变动不受恢复影响：恢复只动 bit3（`before ^ after == 0x8`）。
#[test]
fn b5_restore_touches_bit3_only() {
    let mut word = WORD_INITIAL;
    let (saved, _) = save_and_mute(&mut word);
    apply(&mut word, MUSIC, false);
    apply(&mut word, AMBIENT, false);
    let inside = word;
    assert_eq!(inside & (SFX | MUSIC | AMBIENT), 0, "带内三位皆清");
    let restored = restore(&mut word, saved);
    assert_eq!(restored.before ^ restored.after, SFX, "恢复只翻 bit3");
    assert_eq!(word, inside | SFX);
    assert_eq!((restored.cleared, restored.raised), (0, SFX));
    // 位读取原语对带内态的读数＝0（再次进入即 B3 形）
    assert_eq!(SavedSfxBit::read(inside).raw(), 0);
}

/// B6 经运行期承载 `AudioDirector.master_flags`：带内 bit3 清＝播放核总门关
/// （E-0129 事实⑤；点击/3D 零后端调用），恢复后门开。
/// 类别位字进程单源串行闸（承载形乙·audio 台账轮 82）：B6 行程共享进程位字，
/// cargo test 并行线程必须串行——引擎侧单线程进程，产品无对应面（测试承载）。
static AUDIO_WORD_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
fn audio_word_guard() -> std::sync::MutexGuard<'static, ()> {
    AUDIO_WORD_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

#[test]
fn b6_band_on_director_gates_playback_and_restores() {
    let _audio_word = audio_word_guard();
    let mut dir = director(WORD_INITIAL);
    assert!(
        dir.play_click_sound("click.wav", false).is_some(),
        "带外 sfx 门开"
    );
    let calls = dir.backend.calls.len();
    let (saved, muted) = save_and_mute_global();
    assert!(saved.was_enabled());
    assert_eq!(muted.cleared, SFX);
    assert!(
        dir.play_click_sound("click.wav", false).is_none(),
        "带内 bit3 清＝点击音禁"
    );
    assert!(
        dir.play_sound_3d(&PlayRequest::zeroed(PlayChannel::Sample, "unit.wav"))
            .is_none(),
        "带内 bit3 清＝3D 音效禁"
    );
    assert_eq!(dir.backend.calls.len(), calls, "带内零后端调用");
    let restored = restore_global(saved);
    assert_eq!(restored.raised, SFX);
    assert_eq!(dir.master_flags.get(), WORD_INITIAL, "位字回全开");
    assert!(
        dir.play_click_sound("click.wav", false).is_some(),
        "恢复后 sfx 门开"
    );
    assert_eq!(dir.backend.calls.len(), calls + 1);
}
