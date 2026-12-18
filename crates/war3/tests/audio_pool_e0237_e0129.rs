//! P1/P2 音频消费刀·证据检查：MPQ 解码产物接入音频资源池 + 四契约
//! （页面音乐/过渡音/单位音效/事件音效）+ 缺失/格式错误/停止切换生命周期。
//!
//! 消费面：
//! - E-0237（多法链解码 `mpq::CHAIN_ORDER`——真档内容锚 RainOfFireLoop1/
//!   AllianceGlueScreen FNV-1a64 + 缺陷扇区 `GhoulWarcry1.wav` 末扇区
//!   〔未决④ 本窗定谳：消费面显式报错不容忍〕）；
//! - E-0130（生效清单逐文件 SHA-256——headless 资源哈希 oracle）；
//! - E-0029（描述符音频槽表）× E-0129（事实③④⑤⑥⑧⑨ 播放/停/查重环）。
//!
//! 边界：真机声音验证归 TR-HARNESS 单独登记；本文件只验证**事件序与资源
//! 哈希**（后端=记录替身）。语料缺失/回放失败 = 测试红，不跳过。

mod common;

use std::collections::BTreeMap;
use std::path::Path;

use common::sha256;
use war3::assetflow::{AssetFlow, SoundReadError};
use war3::audio::{
    category, master, AudioDirector, AudioPool, AudioPoolError, BackendCall, LoopFrameState,
    NameResolver, PlayChannel, PlayRequest, RecordingBackend, ScreenMusicOutcome, SoundFamily,
    SoundKind, SoundSource, StopScope,
};
use war3::glue::Screens;

/// 类别位字进程单源串行闸（承载形乙·audio 台账轮 82）：本套件 director 行程共享
/// 进程位字（`category::WORD`），cargo test 并行线程必须串行——引擎侧单线程进程，
/// 产品无对应面（测试承载）。
static AUDIO_WORD_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
fn audio_word_guard() -> std::sync::MutexGuard<'static, ()> {
    AUDIO_WORD_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}
use war3::mpq::{Archive, CryptTable};
use war3::pe::PeImage;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
/// E-0130 生效清单行：War3x.mpq `Sound\Music\mp3Music\War3XMainScreen.mp3`
/// （exact, 1123163 B, sha256 …5b55b3）。
const WAR3X_MAINSCREEN_SHA256: &str =
    "554256e6448e40de01946b9636c6c6f4243c84541cf2de61622a5ecc585b55b3";
const WAR3X_MAINSCREEN_LEN: usize = 1123163;
/// E-0237 事实③/事实⑤ 内容锚（解码产物 FNV-1a64）。
const ALLIANCE_GLUE_SCREEN_FNV: u64 = 0x3ff8_03dd_d805_9430;
const RAIN_OF_FIRE_LOOP1_FNV: u64 = 0x3d43_eb96_8380_f95a;

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// Game.dll 活档（哈希门）+ Screens 描述符表。
fn screens() -> Screens<'static> {
    let path = Path::new(CORPUS).join("Game.dll");
    let data = std::fs::read(&path).expect("Game.dll 读取失败");
    assert_eq!(
        hex(&sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll 哈希与登记不符"
    );
    let leaked: &'static [u8] = Box::leak(data.into_boxed_slice());
    let pe = Box::leak(Box::new(PeImage::parse(leaked).expect("PE 解析")));
    Screens::parse(pe).expect("描述符表解析")
}

/// E-0130 生效链四源 AssetFlow（War3Patch(8)→War3xLocal(3)→War3x(1)→war3(0)）。
fn full_flow() -> AssetFlow {
    let roots = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"];
    let paths: Vec<_> = roots.iter().map(|r| Path::new(CORPUS).join(r)).collect();
    AssetFlow::open(&paths).expect("四源开档")
}

/// War3Patch war3skins 注册表解析闭包（独立流——与池源分置，只读面）。
fn patch_resolver() -> impl Fn(&str) -> Option<String> {
    let mut archive =
        Archive::open(&Path::new(CORPUS).join("War3Patch.mpq")).expect("War3Patch.mpq 开档");
    let crypt = CryptTable::new();
    let skins = archive
        .read_file(&crypt, b"UI\\war3skins.txt")
        .expect("patch war3skins.txt 抽取");
    let mut flow = AssetFlow::open(&[Path::new(CORPUS).join("War3Patch.mpq")]).expect("开源");
    flow.install_skins_content(&skins);
    move |name: &str| flow.resolve_hit(name).ok()
}

fn pooled_director<R: NameResolver>(
    resolver: R,
    master_flags: u32,
    loop_flag: bool,
) -> AudioDirector<RecordingBackend, R> {
    // 位字＝进程单源（承载形乙）：构造即按实参置字（引擎单帧局部镜像的套件形）。
    category::set_word(master_flags);
    AudioDirector {
        backend: RecordingBackend::new(),
        resolver,
        master_flags: category::WordView,
        master_alt_gate: true,
        listener: [0.0; 3],
        cutoff_cap: 0.0,
        loop_frame: LoopFrameState {
            flag: loop_flag,
            handle: 0,
        },
        ui_volume: None,
        music_load_failed: false,
        session_present: false,
    }
}

/// 内存计数源（缺失/查重/格式错误面）。
#[derive(Default)]
struct MemSource {
    files: BTreeMap<String, Vec<u8>>,
    reads: usize,
}

impl MemSource {
    fn insert(&mut self, name: &str, bytes: Vec<u8>) {
        self.files.insert(name.to_string(), bytes);
    }
}

impl SoundSource for MemSource {
    fn read_sound(&mut self, name: &str) -> Result<Vec<u8>, SoundReadError> {
        self.reads += 1;
        self.files
            .get(name)
            .cloned()
            .ok_or_else(|| SoundReadError::Missing(name.to_string()))
    }
}

/// 规整 PCM WAV 载荷（头字段全由本函数写入——机械面）。
fn pcm_wav(channels: u16, rate: u32, bits: u16, payload: &[u8]) -> Vec<u8> {
    let block_align = channels * bits / 8;
    let mut out = Vec::new();
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&((36 + payload.len()) as u32).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&rate.to_le_bytes());
    out.extend_from_slice(&(rate * block_align as u32).to_le_bytes());
    out.extend_from_slice(&block_align.to_le_bytes());
    out.extend_from_slice(&bits.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(payload);
    out
}

// ---------------------------------------------------------------------------
// 池解析面 + 三错误面 + 查重（内存源）
// ---------------------------------------------------------------------------

#[test]
fn pool_parse_dedup_and_error_faces() {
    let mut mem = MemSource::default();
    mem.insert("ok.wav", pcm_wav(2, 22050, 16, &[0xAB; 32]));
    // RIFF 起头但缺 data 块（格式错误面——不静默不猜测）。
    let mut malformed = Vec::new();
    malformed.extend_from_slice(b"RIFF");
    malformed.extend_from_slice(&28u32.to_le_bytes());
    malformed.extend_from_slice(b"WAVE");
    malformed.extend_from_slice(b"fmt ");
    malformed.extend_from_slice(&16u32.to_le_bytes());
    malformed.extend_from_slice(&1u16.to_le_bytes());
    malformed.extend_from_slice(&1u16.to_le_bytes());
    malformed.extend_from_slice(&22050u32.to_le_bytes());
    malformed.extend_from_slice(&22050u32.to_le_bytes());
    malformed.extend_from_slice(&2u16.to_le_bytes());
    malformed.extend_from_slice(&16u16.to_le_bytes());
    mem.insert("bad.wav", malformed);
    mem.insert("opaque.mp3", b"\xff\xfb\x90\x00rest".to_vec());

    let mut pool = AudioPool::new();
    // WAV：头字段机械命中（非听感）。
    let ok = pool.load(&mut mem, "ok.wav").expect("装载").clone();
    match ok.kind {
        SoundKind::Wav(w) => {
            assert_eq!(
                (w.channels, w.sample_rate_hz, w.bits_per_sample),
                (2, 22050, 16)
            );
            assert_eq!(w.data_len, 32);
            assert_eq!(w.data_offset, 44);
        }
        SoundKind::Opaque { .. } => unreachable!("RIFF 起头必走 WAV 面"),
    }
    assert_eq!(ok.byte_len, 76);
    assert_eq!(ok.bytes.len(), 76);
    // 查重：同名二载命中不读（E-0129 事实⑨ 查重面——同名单次读取）。
    let again = pool.load(&mut mem, "ok.wav").expect("命中");
    assert_eq!(again.byte_len, ok.byte_len);
    assert_eq!(pool.loads, 1, "命中不计装载");
    assert_eq!(mem.reads, 1, "命中不触源");
    // 非 RIFF：Opaque（不解析——Miles ASI 域），识别面登记前 4 字节。
    let mp3 = pool.load(&mut mem, "opaque.mp3").expect("装载").clone();
    assert_eq!(
        mp3.kind,
        SoundKind::Opaque {
            lead4: [0xff, 0xfb, 0x90, 0x00]
        }
    );
    // 缺失面。
    assert_eq!(
        pool.load(&mut mem, "Sound\\Nope\\none.wav"),
        Err(AudioPoolError::Missing("Sound\\Nope\\none.wav".to_string()))
    );
    // 格式错误面（RIFF 畸形：缺 data）。
    match pool.load(&mut mem, "bad.wav") {
        Err(AudioPoolError::Format { name, detail }) => {
            assert_eq!(name, "bad.wav");
            assert!(detail.contains("data"), "错误串指向缺块：{detail}");
        }
        other => unreachable!("格式错误面：{other:?}"),
    }
    // 失败不入池：重试仍触源（读取计数含失败尝试）。
    assert!(pool.load(&mut mem, "bad.wav").is_err());
    assert_eq!(mem.reads, 5, "ok×1 + mp3×1 + miss×1 + bad×2（失败不缓存）");
}

// ---------------------------------------------------------------------------
// 真档内容锚（E-0237 解码产物 × E-0130 逐文件哈希 oracle）
// ---------------------------------------------------------------------------

#[test]
fn pool_real_corpus_content_anchors() {
    let mut flow = full_flow();
    let mut pool = AudioPool::new();
    // 页面音乐 mp3（Stream 通道载荷——Opaque 面）：E-0130 逐文件 SHA-256 oracle。
    let music = pool
        .load(&mut flow, "Sound\\Music\\mp3Music\\War3XMainScreen.mp3")
        .expect("装载")
        .clone();
    assert_eq!(music.byte_len, WAR3X_MAINSCREEN_LEN);
    assert_eq!(
        hex(&sha256(&music.bytes)),
        WAR3X_MAINSCREEN_SHA256,
        "E-0130 生效清单逐文件哈希对拍"
    );
    assert!(matches!(music.kind, SoundKind::Opaque { .. }));
    // E-0237 双通道锚：AllianceGlueScreen.wav（ch=2、data 881728、全档 881772）。
    let stereo = pool
        .load(&mut flow, "Sound\\Ambient\\AllianceGlueScreen.wav")
        .expect("装载")
        .clone();
    assert_eq!(stereo.fnv1a_64, ALLIANCE_GLUE_SCREEN_FNV, "E-0237 事实③ 锚");
    assert_eq!(stereo.byte_len, 881772);
    match stereo.kind {
        SoundKind::Wav(w) => {
            assert_eq!(w.channels, 2, "E-0237 事实③：ch=2");
            assert_eq!(w.data_len, 881728, "E-0237 事实③：data 881728");
        }
        SoundKind::Opaque { .. } => unreachable!(),
    }
    // E-0237 单通道锚：RainOfFireLoop1.wav（mpq/mod.rs 头注：全程 176444B）。
    let mono = pool
        .load(
            &mut flow,
            "Abilities\\Spells\\Demon\\RainOfFire\\RainOfFireLoop1.wav",
        )
        .expect("装载")
        .clone();
    assert_eq!(mono.fnv1a_64, RAIN_OF_FIRE_LOOP1_FNV, "E-0237 事实⑤ 锚");
    assert_eq!(mono.byte_len, 176444);
    // 缺陷扇区定谳（E-0237 未决④）：GhoulWarcry1.wav 末扇区缺通道初值——
    // 消费面**显式报错**，不做拼接猜测。
    match pool.load(&mut flow, "Units\\Undead\\Ghoul\\GhoulWarcry1.wav") {
        Err(AudioPoolError::Decode { name, detail }) => {
            assert_eq!(name, "Units\\Undead\\Ghoul\\GhoulWarcry1.wav");
            assert!(
                detail.contains("通道初值"),
                "E-0237 缺陷扇区错误串透传：{detail}"
            );
        }
        other => unreachable!("缺陷扇区 = 解码失败面：{other:?}"),
    }
}

// ---------------------------------------------------------------------------
// 页面音乐契约（E-0029 槽 → E-0129 事实④ 环 + 池装载步；真档全链）
// ---------------------------------------------------------------------------

#[test]
fn page_music_contract_corpus() {
    let _audio_word = audio_word_guard();
    let screens = screens();
    let s2 = screens.audio_for(2).expect("屏 2 音频槽");
    let mut flow = full_flow();
    let mut pool = AudioPool::new();
    // 播放（pick=0）：GlueMusic → GlueMusic_V1 → War3XMainScreen.mp3 双变体同值。
    let mut dir = pooled_director(patch_resolver(), master::WORD_INITIAL, false);
    let played = dir.play_page_music_pooled(&mut pool, &mut flow, s2.music, 1, 0, 0);
    assert_eq!(played.outcome, ScreenMusicOutcome::Played);
    assert!(dir.session_present, "会话交接旗（SESSION_STORE 形）");
    assert!(played.play.played());
    let summary = played.play.pooled.expect("池装载摘要");
    assert_eq!(summary.byte_len, WAR3X_MAINSCREEN_LEN);
    match dir.backend.calls.as_slice() {
        [BackendCall::Play(req, h)] => {
            assert_eq!(req.name, "Sound\\Music\\mp3Music\\War3XMainScreen.mp3");
            assert_eq!(req.channel, PlayChannel::Stream);
            assert_eq!(played.play.handle, Some(*h));
        }
        other => unreachable!("恰好一次 Stream 播放：{other:?}"),
    }
    // pick=1（第二变体同名）→ 查重命中不重装载。
    let again = dir.play_page_music_pooled(&mut pool, &mut flow, s2.music, 1, 1, 0);
    assert_eq!(again.outcome, ScreenMusicOutcome::Played);
    assert_eq!(pool.loads, 1, "同名变体命中查重（E-0129 事实⑨ 面）");
    // 门关（bit9 清）：Gated——零装载零播放。
    dir.master_flags
        .set(master::WORD_INITIAL & !master::SCREEN_MUSIC);
    let gated = dir.play_page_music_pooled(&mut pool, &mut flow, s2.music, 1, 0, 0);
    assert_eq!(gated.outcome, ScreenMusicOutcome::Gated);
    assert!(gated.play.pooled.is_none());
    assert_eq!(dir.backend.calls.len(), 2, "门关不触后端");
    // 无槽：NoMusic。
    let none = dir.play_page_music_pooled(&mut pool, &mut flow, None, 1, 0, 0);
    assert_eq!(none.outcome, ScreenMusicOutcome::NoMusic);
    // 音频缺失面：解析值指向不存在路径 → Rejected + 装载失败旗标 + 零播放。
    let mut miss = pooled_director(
        |name: &str| match name {
            "GlueMusic" => Some("Sound\\Nope\\MissingMusic.mp3".to_string()),
            _ => None,
        },
        master::WORD_INITIAL,
        false,
    );
    let rejected = miss.play_page_music_pooled(&mut pool, &mut flow, Some("GlueMusic"), 1, 0, 0);
    assert_eq!(rejected.outcome, ScreenMusicOutcome::Rejected);
    assert!(
        miss.music_load_failed,
        "装载失败旗标（DAT_6fb69494 + 0.08f 形）"
    );
    assert!(rejected.play.pooled.is_none());
    assert_eq!(
        rejected.play.error,
        Some(AudioPoolError::Missing(
            "Sound\\Nope\\MissingMusic.mp3".to_string()
        ))
    );
    assert!(miss.backend.calls.is_empty(), "装载失败零后端调用");
}

// ---------------------------------------------------------------------------
// 过渡音契约（离屏停链 → 页面音乐 → 循环帧；生命周期事件序）
// ---------------------------------------------------------------------------

#[test]
fn transition_lifecycle_order() {
    let _audio_word = audio_word_guard();
    let mut mem = MemSource::default();
    mem.insert("music.wav", pcm_wav(1, 22050, 16, &[0x11; 16]));
    mem.insert("loop.wav", pcm_wav(2, 22050, 16, &[0x22; 8]));
    let mut pool = AudioPool::new();
    let mut dir = pooled_director(
        |name: &str| match name {
            "GlueMusic" => Some("music.wav".to_string()),
            "GlueScreenLoop" => Some("loop.wav".to_string()),
            _ => None,
        },
        master::WORD_INITIAL,
        true,
    );
    // 首渡：离屏停链（无旧循环帧柄）→ 屏乐 Stream → 循环帧 Sample（0 音量）。
    let t1 = dir.screen_transition_pooled(
        &mut pool,
        &mut mem,
        Some("GlueMusic"),
        Some("GlueScreenLoop"),
        1,
        0,
        0,
    );
    assert_eq!(t1.music.outcome, ScreenMusicOutcome::Played);
    assert!(t1.loop_frame.played());
    let loop1 = dir.loop_frame.handle;
    assert_eq!(loop1, 2, "记录后端第二柄");
    match dir.backend.calls.as_slice() {
        [BackendCall::Stop(StopScope::ByClass(0)), BackendCall::Stop(StopScope::AllMusic), BackendCall::Play(m, _), BackendCall::Play(l, _)] =>
        {
            assert_eq!(m.channel, PlayChannel::Stream);
            assert_eq!(l.channel, PlayChannel::Sample);
            assert_eq!(l.volume, 0.0, "循环帧 0 音量启动（ZERO_VOLUME 告警路仍播）");
            assert_eq!(l.flags, 0x408);
            assert!(l.looping);
        }
        other => unreachable!("首渡调用序（按类停→音乐全停→Stream→Sample）：{other:?}"),
    }
    // 再渡（切换）：旧循环帧柄在按类停与音乐全停之间停（leave_screen 三形态序）。
    let t2 = dir.screen_transition_pooled(
        &mut pool,
        &mut mem,
        Some("GlueMusic"),
        Some("GlueScreenLoop"),
        1,
        0,
        0,
    );
    assert!(t2.music.play.played() && t2.loop_frame.played());
    let loop2 = dir.loop_frame.handle;
    assert_ne!(loop1, loop2, "旧柄停后新柄懒建");
    match dir.backend.calls[4..].to_vec().as_slice() {
        [BackendCall::Stop(StopScope::ByClass(0)), BackendCall::Stop(StopScope::Handle(h)), BackendCall::Stop(StopScope::AllMusic), BackendCall::Play(m, _), BackendCall::Play(l, _)] =>
        {
            assert_eq!(*h, loop1);
            assert_eq!(m.channel, PlayChannel::Stream);
            assert_eq!(l.channel, PlayChannel::Sample);
        }
        other => unreachable!("再渡调用序（含旧柄停）：{other:?}"),
    }
    assert_eq!(pool.loads, 2, "music/loop 各一次（二渡查重命中）");
    // 无槽屏渡：NoMusic + 循环帧独立运行。
    let t3 =
        dir.screen_transition_pooled(&mut pool, &mut mem, None, Some("GlueScreenLoop"), 1, 0, 0);
    assert_eq!(t3.music.outcome, ScreenMusicOutcome::NoMusic);
    assert!(t3.loop_frame.played());
    // 循环帧名两段解析 miss = 资源缺失面（显式，不猜路径拼装）。
    let t4 = dir.screen_transition_pooled(
        &mut pool,
        &mut mem,
        Some("GlueMusic"),
        Some("UnevidencedLabel"),
        1,
        0,
        0,
    );
    assert_eq!(
        t4.loop_frame.error,
        Some(AudioPoolError::Missing("UnevidencedLabel".to_string()))
    );
    assert!(!t4.loop_frame.played());
}

// ---------------------------------------------------------------------------
// 单位音效与事件音效契约（E-0129 事实⑤/③ + 池装载步）
// ---------------------------------------------------------------------------

#[test]
fn unit_and_event_sound_contracts() {
    let _audio_word = audio_word_guard();
    let mut flow = full_flow();
    let mut pool = AudioPool::new();
    // 单位音效：真档路径直查（名→文件链 = 档内全路径；变体枚举体未取证不猜）。
    let mut dir = pooled_director(|_n: &str| None, master::WORD_INITIAL, false);
    let req = PlayRequest {
        channel: PlayChannel::Sample,
        name: "Units\\Human\\Peasant\\PeasantDeath.wav".to_string(),
        volume: 1.0,
        priority: 0,
        flags: 0,
        class_tag: 0,
        looping: false,
        position3d: None,
    };
    let unit = dir.play_unit_sound_pooled(&mut pool, &mut flow, &req);
    assert!(unit.played());
    assert_eq!(unit.family, SoundFamily::Unit);
    let summary = unit.pooled.expect("池装载");
    match summary.kind {
        SoundKind::Wav(w) => assert_eq!(w.channels, 1, "PeasantDeath 单通道"),
        SoundKind::Opaque { .. } => unreachable!(),
    }
    // 3D 距离裁剪先行（越限不装载不播——E-0129 事实⑤ 核序：裁剪在拼名前）。
    dir.cutoff_cap = 50.0;
    let far = PlayRequest {
        position3d: Some([100.0, 0.0, 0.0]),
        ..req.clone()
    };
    let cut = dir.play_unit_sound_pooled(&mut pool, &mut flow, &far);
    assert!(!cut.played() && cut.pooled.is_none() && cut.error.is_none());
    // master 门（bit3 清＝禁）：零装载零播放。
    dir.master_flags.clear(master::SFX_ENABLED);
    let muted = dir.play_unit_sound_pooled(&mut pool, &mut flow, &req);
    assert!(!muted.played() && muted.pooled.is_none());
    assert_eq!(pool.loads, 1, "裁剪/master 均不触装载");
    // 音频缺失面：单位音效名不在档 → 显式 Missing 零播放。
    dir.master_flags.set(master::WORD_INITIAL);
    let missing = PlayRequest {
        name: "Units\\Orc\\NoUnit\\NoSound1.wav".to_string(),
        ..req.clone()
    };
    let miss = dir.play_unit_sound_pooled(&mut pool, &mut flow, &missing);
    assert_eq!(
        miss.error,
        Some(AudioPoolError::Missing(
            "Units\\Orc\\NoUnit\\NoSound1.wav".to_string()
        ))
    );
    assert!(!miss.played());

    // 事件音效：解析 → 装载 → Sample 播放（真档语料路径承载）。
    let mut edir = pooled_director(
        |name: &str| match name {
            "InterfaceClick" => Some("Units\\Human\\Peasant\\PeasantPissed1.wav".to_string()),
            _ => None,
        },
        master::WORD_INITIAL,
        false,
    );
    let event = edir.play_event_sound_pooled(&mut pool, &mut flow, "InterfaceClick", false);
    assert!(event.played());
    assert_eq!(event.family, SoundFamily::Event);
    match edir.backend.calls.as_slice() {
        [BackendCall::Play(r, _)] => {
            assert_eq!(r.name, "Units\\Human\\Peasant\\PeasantPissed1.wav");
            assert_eq!(r.volume, 1.0, "正常参播（扰动前值满幅）");
        }
        other => unreachable!("一次事件音播放：{other:?}"),
    }
    // 解析 miss → 原名透传 → 档内 miss → 显式缺失零播放。
    let miss_event = edir.play_event_sound_pooled(&mut pool, &mut flow, "NoSuchEvent", false);
    assert_eq!(
        miss_event.error,
        Some(AudioPoolError::Missing("NoSuchEvent".to_string()))
    );
    assert!(!miss_event.played());
    assert_eq!(edir.backend.calls.len(), 1, "缺失零后端调用");
    // bit3 总门（事件族同门；清位＝禁）。
    edir.master_flags.clear(master::SFX_ENABLED);
    let gated = edir.play_event_sound_pooled(&mut pool, &mut flow, "InterfaceClick", false);
    assert!(!gated.played() && gated.error.is_none() && gated.pooled.is_none());
}
