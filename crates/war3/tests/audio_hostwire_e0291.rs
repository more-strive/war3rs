//! 宿主接线验收向量（E-0291 消费注记七沿留①兑现＝audio 台账轮 104
//! AUDIO-HOSTWIRE-W 消费落码窗·零新 REA job）。
//!
//! 证据契约（在档，零新取证）：
//! - 权威面＝`docs/evidence/e0291.md` 取证注记十六③⑤（旗门 `FUN_6f339290` 存锁存
//!   ＋停播级联/装载臂双支；停链助手 `FUN_6f33b120` 三全局句柄；B `FUN_6f144e00`
//!   主句柄不清零）、注记十八④（判定门 E8 恰七站宿主含 `0x6f33d870`＝e0129④ 音乐
//!   全停；装载臂 E9 恰四站宿主含旗门旗≠0 支）、消费注记七（宿主接线沿留定义＋
//!   `regress_director_toggle_unchanged` R82 钉形说明——本刀翻面）；
//!   `docs/evidence/e0129.md` 事实④（停止链三全局句柄 `DAT_6fbe61cc/61d0/5b5c`
//!   逐清＝`stop_screen_music` 句柄清面出典；屏乐链建乐轨＝主句柄承载角色）。
//! - 模型面＝`crates/war3/src/audio/music_cascade.rs`（轮 100 七体逐句转录·套件
//!   `audio_music_cascade_e0291` 14/14）＋进程级单源（轮 104 承载形裁决·
//!   `category::WordView` 承载形乙同族）。
//! - 未证面接线替身（不补猜）：检查体 `FUN_6f144c10` 恒 1（本体语义未证·轮 100
//!   沿留②承原样）；旗门等值路 edx 取 0＝等值零联动面（轮 100 沿留③承原样）；
//!   杀柄/定时/清核 no-op/0。
//!
//! 验收向量（期望值＝证据档原文转抄，绝不取自实现输出）：
//! H1 差集清臂级联（喂柄三槽→`Stop(Handle)`＋主句柄不清零＋双清＋锁存镜像清）；
//! H2 差集置臂装载（检查体非零 ret＝SEQ 机读支→零后端站）；H3 清置往返＋等值零
//! 联动面；H4 空门形（零态）；H5 d870 三全局句柄逐清（`stop_screen_music`/
//! `leave_screen` 复合链沿守）；H6 主句柄承载点（Played 即位/Gated 零写）。
//! `--nocapture` 输出 `HOSTWIRE` 行。

use war3::audio::category::{self, WordView, WORD_INITIAL};
use war3::audio::music_cascade::{self, MusicCascadeState};
use war3::audio::{
    AudioDirector, BackendCall, LoopFrameState, NameResolver, RecordingBackend, ScreenMusicOutcome,
    StopScope,
};
use war3::prefs::AudioToggle;

/// 级联进程单源＋类别位字双单源串行闸（测试承载：引擎单线程进程，产品无对应面）。
static AUDIO_WORD_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
fn audio_word_guard() -> std::sync::MutexGuard<'static, ()> {
    AUDIO_WORD_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn music_toggle(enable: bool) -> AudioToggle {
    AudioToggle {
        pref_id: 0x1a,
        mask: category::MUSIC,
        enable,
    }
}

/// director 装配（进程双单源复位＝套件级隔离；引擎单帧局部镜像的套件形）。
fn director<R: NameResolver>(resolver: R, latch: bool) -> AudioDirector<RecordingBackend, R> {
    category::reset_to_initial();
    music_cascade::reset_cascade_state();
    AudioDirector {
        backend: RecordingBackend::new(),
        resolver,
        master_flags: WordView,
        master_alt_gate: latch,
        listener: [0.0; 3],
        cutoff_cap: 0.0,
        loop_frame: LoopFrameState {
            flag: false,
            handle: 0,
        },
        ui_volume: None,
        music_load_failed: false,
        session_present: false,
    }
}

/// 停播级联态装配（锁存 1＝旗≠0 域＋三句柄喂柄；`alt_gate`/三句柄＝注记十六③
/// 停链助手读面）。
fn armed_state(main: u32, armed: u32, pending: u32) -> MusicCascadeState {
    MusicCascadeState {
        alt_gate: 1,
        main_handle: main,
        armed_handle: armed,
        pending_handle: pending,
        ..MusicCascadeState::default()
    }
}

/// H1 差集清臂级联：喂柄三槽 → `Stop(Handle(0x1234))`（替换 R82
/// `StopScope::AllMusic`）；主句柄不清零（B 体 SEQ 零 [0x6fbe5b5c] 写站·机读）；
/// 布防/挂起双清（停链助手机读序·先布防后挂起）；锁存镜像清。
#[test]
fn h1_clear_arm_cascade_stops_fed_main_handle() {
    let _w = audio_word_guard();
    let mut dir = director(|_: &str| None, true);
    music_cascade::set_cascade_state(armed_state(0x1234, 0x111, 0x222));
    let applied = dir.apply_audio_toggle(music_toggle(false));
    assert_eq!(applied.cleared, category::MUSIC, "H1 bit9 差集清");
    assert_eq!(
        dir.backend.calls,
        vec![BackendCall::Stop(StopScope::Handle(0x1234))],
        "H1 差集清臂＝级联停播面（旗门 ecx=0→判定门→停链助手→B）——R82 AllMusic 臂已替换"
    );
    assert!(!dir.master_alt_gate, "H1 锁存读出镜像清");
    let st = music_cascade::cascade_state();
    assert_eq!(
        st.alt_gate, 0,
        "H1 旗存 [0x6fb6949c]=0（SEQ mov [6fb6949c],ecx）"
    );
    assert_eq!(
        st.main_handle, 0x1234,
        "H1 主句柄不清零（B 体 SEQ 零 [5b5c] 写站·机读）"
    );
    assert_eq!(st.armed_handle, 0, "H1 布防槽清 [0x6fbe61cc]");
    assert_eq!(st.pending_handle, 0, "H1 挂起槽清 [0x6fbe61d0]");
    println!("HOSTWIRE H1 差集清臂级联 Stop(Handle) ＋ 主句柄保持/双清/镜像清");
}

/// H2 差集置臂装载：旗门旗≠0 支 → 装载臂 `FUN_6f33c360`；检查体接线替身恒 1 →
/// 「检查体非零 ret」SEQ 机读支＝零后端站（R82 置臂零停播站行为沿守；「就地
/// 重播」未证沿守）；锁存镜像置。
#[test]
fn h2_raise_arm_load_arm_zero_backend_stations() {
    let _w = audio_word_guard();
    let mut dir = director(|_: &str| None, false);
    // 位字先清 bit9（音乐关态）→ 置位产生差集（零差集零联动＝既有契约）。
    category::set_word(WORD_INITIAL & !category::MUSIC);
    music_cascade::set_cascade_state(MusicCascadeState {
        alt_gate: 0,
        main_handle: 0x1234,
        ..MusicCascadeState::default()
    });
    let applied = dir.apply_audio_toggle(music_toggle(true));
    assert_eq!(applied.raised, category::MUSIC, "H2 bit9 差集置");
    assert!(
        dir.backend.calls.is_empty(),
        "H2 置臂＝装载臂检查体非零 ret（SEQ 机读支·零后端站）"
    );
    assert!(dir.master_alt_gate, "H2 锁存读出镜像置");
    assert_eq!(
        music_cascade::cascade_state().alt_gate,
        1,
        "H2 旗存 [0x6fb6949c]=1"
    );
    println!("HOSTWIRE H2 差集置臂装载面零后端站 ＋ 旗存/镜像置");
}

/// H3 清→置→清往返（锁存差集路每次级联/装载）＋等值零联动面（bit9 差集清成立而
/// 旗门等值 latch==ecx==0 → edx=0 纯 ret＝接线未决承接面）。
#[test]
fn h3_toggle_roundtrip_and_equal_face_zero_linkage() {
    let _w = audio_word_guard();
    let mut dir = director(|_: &str| None, true);
    music_cascade::set_cascade_state(armed_state(0x1234, 0, 0));
    dir.apply_audio_toggle(music_toggle(false));
    assert_eq!(dir.backend.calls.len(), 1, "H3 第一清＝级联一站");
    dir.apply_audio_toggle(music_toggle(true));
    assert_eq!(dir.backend.calls.len(), 1, "H3 置臂＝装载零站");
    dir.apply_audio_toggle(music_toggle(false));
    assert_eq!(
        dir.backend.calls.len(),
        2,
        "H3 往返第二清仍级联（锁存 1→0 差集路）"
    );
    // 等值路：位字 bit9=1∧锁存已 0 → apply 差集清成立（bit9 1→0）而旗门等值
    // （[0x6fb6949c]==ecx==0）→ edx=0 纯 ret＝零停播站（edx 实参态未证·轮 100
    // 沿留③承原样，接线取 0＝等值零联动面登记）。
    let mut dir2 = director(|_: &str| None, true);
    music_cascade::set_cascade_state(MusicCascadeState {
        alt_gate: 0,
        main_handle: 0x1234,
        ..MusicCascadeState::default()
    });
    let applied = dir2.apply_audio_toggle(music_toggle(false));
    assert_eq!(applied.cleared, category::MUSIC, "H3 等值路位字差集清成立");
    assert!(
        dir2.backend.calls.is_empty(),
        "H3 等值零联动面：旗门等值 edx=0 纯 ret（SEQ je 0x6f3392bd）"
    );
    assert_eq!(
        music_cascade::cascade_state().main_handle,
        0x1234,
        "H3 等值面零级联零改写"
    );
    println!("HOSTWIRE H3 清置往返＋等值零联动面");
}

/// H4 空门形：进程单源零态（主句柄 0＝引擎 BSS 形）清臂 → 停链助手
/// `cmp [0x6fbe5b5c],0 → je ret`＝零停播站。
#[test]
fn h4_zero_state_clear_arm_empty_gate() {
    let _w = audio_word_guard();
    let mut dir = director(|_: &str| None, true);
    let applied = dir.apply_audio_toggle(music_toggle(false));
    assert_eq!(applied.cleared, category::MUSIC, "H4 bit9 差集清");
    assert!(
        dir.backend.calls.is_empty(),
        "H4 空门形：主句柄 0＝零停播站"
    );
    assert!(!dir.master_alt_gate, "H4 锁存镜像清（旗存差集路照写）");
    assert_eq!(music_cascade::cascade_state().alt_gate, 0, "H4 旗存=0");
    println!("HOSTWIRE H4 空门形零后端站");
}

/// H5 d870 三全局句柄逐清：`stop_screen_music`＝e0129④ 停止链机读
/// （`DAT_6fbe61cc/61d0/5b5c` 逐清＋AllMusic 面沿守）；`leave_screen` 复合链形
/// 不变（ByClass(0) 前置＋AllMusic＋会话旗清）。
#[test]
fn h5_stop_screen_music_clears_three_process_handles() {
    let _w = audio_word_guard();
    let mut dir = director(|_: &str| None, true);
    music_cascade::set_cascade_state(armed_state(0x1234, 0x111, 0x222));
    dir.stop_screen_music();
    assert_eq!(
        dir.backend.calls,
        vec![BackendCall::Stop(StopScope::AllMusic)],
        "H5 d870 形 AllMusic 面沿守"
    );
    let st = music_cascade::cascade_state();
    assert_eq!(
        (st.armed_handle, st.pending_handle, st.main_handle),
        (0, 0, 0),
        "H5 三全局句柄逐清（e0129④ 61cc/61d0/5b5c）"
    );
    // leave_screen 复合链沿守（E-0129 事实④＋case2 vt+0x14c 形；调用面自 mark 起
    // 切片＝RecordingBackend.calls 累积面）。
    music_cascade::set_cascade_state(armed_state(0x1234, 0x111, 0x222));
    let mark = dir.backend.calls.len();
    dir.leave_screen();
    assert_eq!(
        dir.backend.calls[mark..],
        vec![
            BackendCall::Stop(StopScope::ByClass(0)),
            BackendCall::Stop(StopScope::AllMusic)
        ],
        "H5 leave_screen 复合链形不变"
    );
    assert!(!dir.session_present, "H5 会话在场旗清");
    assert_eq!(
        music_cascade::cascade_state().main_handle,
        0,
        "H5 复合链内主句柄残置由 stop_screen_music 消化"
    );
    println!("HOSTWIRE H5 d870 三全局句柄逐清 ＋ leave_screen 复合链沿守");
}

/// H6 主句柄承载点：门开＋解析命中 → `enter_screen` Played → 进程单源
/// `main_handle`＝播放柄（写站未证〔登记未决·取证域窗〕，产品承载点＝播放成功
/// 即位）；门关（Gated）→ 零写。
#[test]
fn h6_enter_screen_feeds_main_handle_on_played() {
    let _w = audio_word_guard();
    let mut dir = director(
        |name: &str| (name == "Music_V1").then(|| "music.wav".to_string()),
        true,
    );
    let outcome = dir.enter_screen(Some("Music"), None, 1, 0, 0);
    assert_eq!(outcome, ScreenMusicOutcome::Played, "H6 门开播放");
    assert_eq!(
        music_cascade::cascade_state().main_handle,
        1,
        "H6 主句柄承载点＝Played 即位（RecordingBackend 首柄 1）"
    );
    // Gated：bit9 清（解析命中在先＝NoVariant 门序在 gate 之前）→ 屏乐门关 → 零写。
    let mut dir2 = director(
        |name: &str| (name == "Music_V1").then(|| "music.wav".to_string()),
        true,
    );
    category::set_word(WORD_INITIAL & !category::MUSIC);
    let outcome = dir2.enter_screen(Some("Music"), None, 1, 0, 0);
    assert_eq!(outcome, ScreenMusicOutcome::Gated, "H6 bit9 清＝门关");
    assert!(dir2.backend.calls.is_empty(), "H6 Gated＝零后端站");
    assert_eq!(
        music_cascade::cascade_state().main_handle,
        0,
        "H6 Gated 零写（承载点只在播放成功面）"
    );
    println!("HOSTWIRE H6 主句柄承载点 Played 即位/Gated 零写");
    music_cascade::reset_cascade_state();
}
