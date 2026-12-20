//! E-0279 增补⑮/⑯③ ＋ E-0129 事实③④⑦ ＋ E-0127 音频臂——声音选项类别位字与播放门控。
//!
//! 写码窗：AUDIO-CAT-W（2026-12-10，纯消费零 REA job／零 Unicorn／零 War3.exe）。
//! 权威面＝`docs/evidence/e0279.md` 增补⑮（位↔偏键跳表、初值 `0xffffffff`、掩码集）
//! 与增补⑯③（消费站全表＋三态联动）、`docs/evidence/e0129.md` 事实③（bit3 门／
//! bit8 直配）、事实④（bit9∧锁存）、事实⑦（通道门）。
//! 验收向量＝`evidence/summaries/e0279d-audio-ev4.txt`（135/135，sha256 `f129e03f…`）
//! ＋`evidence/parsers/e0279c_static_a.py` `s_catbits` 静态钉（清/置原语、包装、13 站掩码、
//! 文件初值）＋`evidence/summaries/e0300-w44g-cliffskirt-probe.txt` 7122–7420 行
//! `FUN_6f023310` 七臂反汇编（`mov ecx,掩码` 逐条）。
//! 声明：钉值机械引用（地址/掩码/初值）；语义逐句转录（清/置/差集/联动面）。
//! 期望值不取自本实现输出——掩码与初值直接对上表钉值。

use war3::audio::category::{self, DriverUpdate, MusicEntry, PREF_MASKS, WORD_INITIAL};
use war3::audio::music_cascade;
use war3::audio::{
    AudioDirector, AudioPool, BackendCall, LoopFrameState, PlayChannel, PlayRequest,
    RecordingBackend, ScreenMusicOutcome, SoundSource, VariantMode,
};
use war3::prefs::{apply_dispatch, CallArg, EngineProbe, VA_AUDIO_TOGGLE};

/// 类别位字进程单源串行闸（承载形乙·audio 台账轮 82）：本套件 director 行程共享
/// 进程位字（`category::WORD`），cargo test 并行线程必须串行——引擎侧单线程进程，
/// 产品无对应面（测试承载）。
static AUDIO_WORD_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
fn audio_word_guard() -> std::sync::MutexGuard<'static, ()> {
    AUDIO_WORD_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn director(
    flags: u32,
    latch: bool,
) -> AudioDirector<RecordingBackend, fn(&str) -> Option<String>> {
    // 位字＝进程单源（承载形乙）：构造即按实参置字（引擎单帧局部镜像的套件形）。
    category::set_word(flags);
    AudioDirector {
        backend: RecordingBackend::new(),
        resolver: |name| match name {
            "Music_V1" => Some("music.wav".into()),
            "Loop_V1" => Some("loop.wav".into()),
            _ => None,
        },
        master_flags: category::WordView,
        master_alt_gate: latch,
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

/// 合成源（名 → RIFF/WAVE 最小容器）；`reads` 计数＝「零装载」断言面。
#[derive(Default)]
struct CountSource {
    store: Vec<(String, Vec<u8>)>,
    reads: usize,
}

impl CountSource {
    fn with(names: &[(&str, u16)]) -> Self {
        let mut s = CountSource::default();
        for (name, ch) in names {
            s.store.push(((*name).to_string(), wav(*ch)));
        }
        s
    }
}

fn wav(channels: u16) -> Vec<u8> {
    let mut b = Vec::new();
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&36u32.to_le_bytes());
    b.extend_from_slice(b"WAVE");
    b.extend_from_slice(b"fmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&channels.to_le_bytes());
    b.extend_from_slice(&22050u32.to_le_bytes());
    b.extend_from_slice(&22050u32.to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&0u32.to_le_bytes());
    b
}

impl SoundSource for CountSource {
    fn read_sound(&mut self, name: &str) -> Result<Vec<u8>, war3::assetflow::SoundReadError> {
        self.reads += 1;
        self.store
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, b)| b.clone())
            .ok_or_else(|| war3::assetflow::SoundReadError::Missing(name.to_string()))
    }
}

#[test]
fn seven_audio_dispatch_arms_preserve_unrelated_bits_and_ignore_same_values() {
    let _audio_word = audio_word_guard();
    // 级联进程单源复位（轮 103 接线面：bit9 停链臂读级联态——本套件零喂柄＝
    // 空门形零后端站；停播面钉在 audio_hostwire_e0291/audio_music_cascade_e0291）。
    music_cascade::reset_cascade_state();
    let probe = EngineProbe {
        texcolordepth_32bit: true,
        gameplay_object_present: false,
    };
    let expected = [
        (0x18, 0x001),
        (0x19, 0x002),
        (0x1a, 0x200),
        (0x1c, 0x008),
        (0x1e, 0x400),
        (0x1f, 0x010),
        (0x20, 0x020),
    ];
    assert_eq!(WORD_INITIAL, 0xffffffff);
    assert_eq!(PREF_MASKS.map(|row| (row.pref_id, row.mask)), expected);

    for (id, mask) in expected {
        // 同时验证其他位原为清或置时保持原值。
        let original = (WORD_INITIAL & !0x4050_0012) | mask;
        let mut dir = director(original, true);
        let record = apply_dispatch(&probe, id as i32, 0);
        assert!(record.returned);
        let call = record.calls[0].expect("FUN_6f33d2c0");
        assert_eq!((call.callee, call.arg), (VA_AUDIO_TOGGLE, CallArg::Int(0)));
        assert_eq!(record.calls.iter().flatten().count(), 1);
        let clear = record.audio.expect("audio arm");
        assert_eq!((clear.pref_id, clear.mask, clear.enable), (id, mask, false));
        let set = apply_dispatch(&probe, id as i32, -1)
            .audio
            .expect("audio arm");
        assert!(set.enable, "FUN_6f33d2c0 的 edx 非零置位");

        assert!(!dir.apply_audio_toggle(set).changed());
        assert!(dir.backend.calls.is_empty());
        let cleared = dir.apply_audio_toggle(clear);
        assert_eq!(
            (cleared.after, cleared.cleared, cleared.raised),
            (original & !mask, mask, 0)
        );
        assert_eq!(
            cleared.followers(),
            &[
                (0x6f32_9770, None),
                (0x6f32_62c0, None),
                (0x6f14_4700, None)
            ]
        );
        let driver = match mask {
            1 | 2 => Some(DriverUpdate {
                bits: 0,
                level: Some(0),
            }),
            0x400 => Some(DriverUpdate {
                bits: mask,
                level: Some(8),
            }),
            0x8 | 0x10 | 0x20 => Some(DriverUpdate {
                bits: mask,
                level: None,
            }),
            _ => None,
        };
        assert_eq!(cleared.driver_update(), driver);
        if mask == 0x200 {
            assert_eq!(cleared.music_entry(), Some(MusicEntry { rebuild: false }));
            // 级联链面（轮 103 接线刀·替换 R82 StopScope::AllMusic 钉形）：套件零
            // 级联态喂柄（主句柄 0）→ 停链助手空门 ret＝零后端站；停播面钉
            // audio_hostwire_e0291（喂柄级联）/audio_music_cascade_e0291（模型面）。
            assert!(dir.backend.calls.is_empty());
            assert!(!dir.master_alt_gate);
        } else {
            assert!(dir.backend.calls.is_empty());
        }

        let calls = dir.backend.calls.len();
        let same = dir.apply_audio_toggle(clear);
        assert!(!same.changed());
        assert!(same.followers().is_empty());
        assert!(same.driver_update().is_none());
        assert!(same.music_entry().is_none());
        assert_eq!(dir.backend.calls.len(), calls);

        let raised = dir.apply_audio_toggle(set);
        assert_eq!(
            (raised.after, raised.cleared, raised.raised),
            (original, 0, mask)
        );
        assert_eq!(raised.followers(), &[(0x6f32_9770, Some(1))]);
        assert!(dir.master_alt_gate);
        assert_eq!(dir.backend.calls.len(), calls);
    }
    assert!(apply_dispatch(&probe, 0x1b, 50).audio.is_none());
}

#[test]
fn sfx_off_blocks_direct_and_pooled_samples() {
    let _audio_word = audio_word_guard();
    for enabled in [false, true] {
        let word = if enabled {
            WORD_INITIAL
        } else {
            WORD_INITIAL & !0x8
        };
        let mut dir = director(word, true);
        let mut pool = AudioPool::new();
        let mut src = CountSource::with(&[("unit.wav", 1)]);
        let req = PlayRequest::zeroed(PlayChannel::Sample, "unit.wav");
        assert_eq!(dir.play_click_sound("unit.wav", false).is_some(), enabled);
        assert_eq!(dir.play_sound_3d(&req).is_some(), enabled);
        assert_eq!(
            dir.play_unit_sound_pooled(&mut pool, &mut src, &req)
                .played(),
            enabled
        );
        assert_eq!(
            dir.play_unit_sound_variant_pooled(
                &mut pool,
                &mut src,
                "Unit",
                &["unit.wav".into()],
                &req,
                VariantMode::Sequential,
                || 0,
            )
            .played(),
            enabled
        );
        assert_eq!(
            dir.play_event_sound_pooled(&mut pool, &mut src, "unit.wav", false)
                .played(),
            enabled
        );
        assert_eq!(dir.backend.calls.len(), if enabled { 5 } else { 0 });
        assert_eq!(src.reads, usize::from(enabled));
    }
}

#[test]
fn bit8_direct_request_is_shared_by_click_and_pooled_event() {
    let _audio_word = audio_word_guard();
    for (check, bit8, volume) in [(false, true, 1.0), (true, false, 1.0), (true, true, 0.0)] {
        let mut dir = director(
            if bit8 {
                WORD_INITIAL
            } else {
                WORD_INITIAL & !0x100
            },
            true,
        );
        let mut pool = AudioPool::new();
        let mut src = CountSource::with(&[("click.wav", 1)]);
        assert!(dir.play_click_sound("click.wav", check).is_some());
        assert!(dir
            .play_event_sound_pooled(&mut pool, &mut src, "click.wav", check)
            .played());
        assert_eq!(dir.backend.calls.len(), 2);
        for call in dir.backend.calls {
            let BackendCall::Play(req, _) = call else {
                panic!("{call:?}")
            };
            assert_eq!(
                (req.volume, req.priority, req.flags, req.class_tag),
                (volume, 0, 0, 0)
            );
        }
    }
}

#[test]
fn music_gate_uses_bit9_and_latch_in_both_paths() {
    let _audio_word = audio_word_guard();
    for bit9 in [false, true] {
        for latch in [false, true] {
            let word = if bit9 {
                WORD_INITIAL
            } else {
                WORD_INITIAL & !0x200
            };
            let mut dir = director(word, latch);
            let mut pool = AudioPool::new();
            let mut src = CountSource::with(&[("music.wav", 1)]);
            let enabled = bit9 && latch;
            let expected = if enabled {
                ScreenMusicOutcome::Played
            } else {
                ScreenMusicOutcome::Gated
            };
            assert_eq!(dir.enter_screen(Some("Music"), None, 1, 0, 0), expected);
            assert_eq!(
                dir.play_page_music_pooled(&mut pool, &mut src, Some("Music"), 1, 0, 0)
                    .outcome,
                expected
            );
            assert_eq!(src.reads, usize::from(enabled));
            assert_eq!(dir.backend.calls.len(), if enabled { 2 } else { 0 });
        }
    }
}

#[test]
fn loop_frame_uses_sfx_and_ambient_independently_of_music() {
    let _audio_word = audio_word_guard();
    for (mask, enabled) in [(0x200, true), (0x200 | 0x8, false), (0x200 | 0x400, false)] {
        let mut dir = director(WORD_INITIAL & !mask, false);
        assert_eq!(
            dir.enter_screen(Some("Music"), Some("Loop"), 1, 0, 0),
            ScreenMusicOutcome::Gated
        );
        let mut pool = AudioPool::new();
        let mut src = CountSource::with(&[("loop.wav", 1)]);
        assert_eq!(dir.loop_frame.handle != 0, enabled);
        assert_eq!(
            dir.play_loop_frame_pooled(&mut pool, &mut src, Some("Loop"), 1)
                .played(),
            enabled
        );
        assert_eq!(src.reads, usize::from(enabled));
        assert_eq!(dir.backend.calls.len(), if enabled { 3 } else { 0 });
    }
}
