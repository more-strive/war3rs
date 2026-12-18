//! E-0029/E-0129 认领刀（线三子窗·刀②）证据检查：音频播放器注入接口与编排。
//!
//! 消费面：`audio` §注入接口与编排（docs/evidence/e0029.md 认领块 + e0129.md
//! 事实③④⑤⑥⑦⑧——查找门序/屏乐变体枚举/3D 距离裁剪/UI 音状态机/循环帧/
//! 流样本双通道）+ E-0029 描述符表消费（Screens::audio_for）+ 资产域解析
//! （assetflow 注册表只读消费，E-0151/E-0156 域）。
//!
//! 边界（认领块）：真实输出设备面（WASAPI/mss32 本体）不实现——TR-HARNESS
//! 后置；播放核运行期行为（负缓存活插入消费端）沿留。语料缺失/回放失败 =
//! 测试红，不跳过。

mod common;

use common::sha256;
use std::path::Path;
use war3::assetflow::AssetFlow;
use war3::audio::{
    category, distance_cutoff, master, select_variant, ui_volume_route, AudioBackend,
    AudioDirector, BackendCall, LoopFrameState, NameResolver, NullBackend, PlayChannel,
    PlayRequest, RecordingBackend, ScreenMusicOutcome, StopScope, UiVolumeEntry,
};
use war3::glue::Screens;
use war3::mpq::{Archive, CryptTable};
use war3::pe::PeImage;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

/// 类别位字进程单源串行闸（承载形乙·audio 台账轮 82）：本套件 director 行程共享
/// 进程位字（`category::WORD`），cargo test 并行线程必须串行——引擎侧单线程进程，
/// 产品无对应面（测试承载）。
static AUDIO_WORD_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
fn audio_word_guard() -> std::sync::MutexGuard<'static, ()> {
    AUDIO_WORD_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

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

/// 真档注册表绑定：War3Patch.mpq war3skins 内容安装后的流（只读解析闭包）。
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

fn recording_director<R: NameResolver>(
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

// ---------------------------------------------------------------------------
// 后端注入面（trait 形状 + null/可测后端 + &mut 透传）
// ---------------------------------------------------------------------------

#[test]
fn backend_shapes_null_and_recording() {
    // null 后端：play 恒 None（无输出设备替身——TR-HARNESS 替换点）。
    let mut null = NullBackend;
    assert_eq!(
        null.play(&PlayRequest::zeroed(PlayChannel::Sample, "x")),
        None
    );
    null.stop(&StopScope::AllMusic);
    null.set_volume(None, 1.0);

    // 可测后端：调用序全录 + 句柄自 1 自增。
    let mut rec = RecordingBackend::new();
    let req = PlayRequest::zeroed(PlayChannel::Stream, "a.mp3");
    let h1 = rec.play(&req).expect("记录后端发柄");
    let h2 = rec.play(&req).expect("第二次发柄");
    assert_eq!((h1, h2), (1, 2));
    rec.stop(&StopScope::ByClass(7));
    rec.set_volume(Some(h1), 0.5);
    assert_eq!(
        rec.calls,
        vec![
            BackendCall::Play(req.clone(), 1),
            BackendCall::Play(req, 2),
            BackendCall::Stop(StopScope::ByClass(7)),
            BackendCall::Volume(Some(1), 0.5),
        ]
    );
    assert_eq!(rec.last_play_name(), Some("a.mp3"));
}

// ---------------------------------------------------------------------------
// E-0029 描述符表消费（真档 Game.dll）
// ---------------------------------------------------------------------------

#[test]
fn descriptor_audio_slots_e0029() {
    let screens = screens();
    // E-0029 实测闭环两屏：屏 2→GlueMusic+GlueScreenLoop、屏 16→ChatMusic+
    // GlueScreenBnetLoop。
    let s2 = screens.audio_for(2).expect("屏 2 有音频槽");
    assert_eq!(s2.music, Some("GlueMusic"));
    assert_eq!(s2.loop_frame, Some("GlueScreenLoop"));
    let s16 = screens.audio_for(16).expect("屏 16 有音频槽");
    assert_eq!(s16.music, Some("ChatMusic"));
    assert_eq!(s16.loop_frame, Some("GlueScreenBnetLoop"));
    // 槽 0 音乐 NULL（E-0029：区分 NULL 指针与空串常量——music=None）。
    let s0 = screens.audio_for(0).expect("屏 0 有音频槽");
    assert_eq!(s0.music, None);
    // 音频 -1 屏：audio_for → None（E-0029 值域）。
    assert!(screens.audio_for(17).is_none());
}

// ---------------------------------------------------------------------------
// 入屏编排全链（真档：描述符槽名 → 版本化名 → 真档注册表 → 后端）
// ---------------------------------------------------------------------------

#[test]
fn enter_screen_full_chain_replay() {
    let _audio_word = audio_word_guard();
    let screens = screens();
    let mut dir = recording_director(patch_resolver(), master::WORD_INITIAL, true);
    // 屏 2 槽名（E-0029 描述符）→ 版本 1 → patch 注册表（GlueMusic_V1/
    // GlueScreenLoop_V1 真档键值）→ 变体首项（pick=0）。
    let s2 = screens.audio_for(2).expect("屏 2");
    let outcome = dir.enter_screen(s2.music, s2.loop_frame, 1, 0, 0);
    assert_eq!(outcome, ScreenMusicOutcome::Played);
    assert!(dir.session_present, "会话交接（SESSION_STORE 形）");
    // 屏乐：GlueMusic_V1 → War3XMainScreen.mp3 ×2 变体，pick=0 取首项
    // （调用序：屏乐 Stream 先于循环帧 Sample——E-0129 事实④⑥ 环序）。
    match dir.backend.calls.first() {
        Some(BackendCall::Play(req, _)) => {
            assert_eq!(req.name, "Sound\\Music\\mp3Music\\War3XMainScreen.mp3");
            assert_eq!(req.channel, PlayChannel::Stream);
        }
        _ => unreachable!(),
    }
    // 循环帧：GlueScreenLoop_V1 → ExpansionGlueScreenWind（0 音量启动 =
    // ZERO_VOLUME 告警路仍播；flags|0x408、looping）。
    let last = dir.backend.calls.last().expect("循环帧播放记录");
    match last {
        BackendCall::Play(req, h) => {
            assert_eq!(req.name, "ExpansionGlueScreenWind");
            assert_eq!(req.channel, PlayChannel::Sample);
            assert!(req.looping);
            assert_eq!(req.flags, 0x408);
            assert_eq!(req.volume, 0.0);
            assert_eq!(dir.loop_frame.handle, *h, "懒建单例句柄落位");
        }
        _ => unreachable!(),
    }
    // 变体模选（pick=1 → 第二变体 = 同名第二项）。
    let outcome = dir.enter_screen(s2.music, None, 1, 1, 0);
    assert_eq!(outcome, ScreenMusicOutcome::Played);
    assert_eq!(
        dir.backend.last_play_name(),
        Some("Sound\\Music\\mp3Music\\War3XMainScreen.mp3")
    );
}

#[test]
fn screen_music_fallback_and_outcomes() {
    let _audio_word = audio_word_guard();
    // 解析失败回退原柄（E-0129 事实④：FUN_6f324ad0 失败回退原柄）——
    // 版本化名 miss → 原名命中。
    let mut dir = recording_director(
        |name: &str| match name {
            "GlueMusic" => Some("Sound\\Music\\mp3Music\\Mainscreen.mp3".to_string()),
            _ => None,
        },
        master::WORD_INITIAL,
        false,
    );
    let outcome = dir.enter_screen(Some("GlueMusic"), None, 1, 0, 0);
    assert_eq!(outcome, ScreenMusicOutcome::Played);
    assert_eq!(
        dir.backend.last_play_name(),
        Some("Sound\\Music\\mp3Music\\Mainscreen.mp3")
    );

    // 零变体（版本化 miss + 原名 miss）→ 变体枚举零即退（枚举先于播放门，
    // E-0129 事实④ 环序：零即退在 FUN_6f33b670 门之前）。
    let mut dir2 = recording_director(|_n: &str| None, master::WORD_INITIAL, false);
    assert_eq!(
        dir2.enter_screen(Some("Nope"), None, 1, 0, 0),
        ScreenMusicOutcome::NoVariant
    );
    // 槽 music = NULL（E-0029 槽 0 形）→ NoMusic。
    assert_eq!(
        dir2.enter_screen(None, None, 1, 0, 0),
        ScreenMusicOutcome::NoMusic
    );
    // 屏乐门关（bit9 未置 + 变体在场）→ Gated。
    let mut dir2b = recording_director(
        |name: &str| match name {
            "GlueMusic_V1" => Some("a.mp3".to_string()),
            _ => None,
        },
        master::WORD_INITIAL & !master::SCREEN_MUSIC,
        false,
    );
    assert_eq!(
        dir2b.enter_screen(Some("GlueMusic"), None, 1, 0, 0),
        ScreenMusicOutcome::Gated
    );
    // 引擎拒（null 后端）→ Rejected + 装载失败旗标（0.08f 定时形）。
    category::set_word(master::WORD_INITIAL);
    let mut dir3 = AudioDirector {
        backend: NullBackend,
        resolver: |name: &str| match name {
            "GlueMusic_V1" => Some("a.mp3".to_string()),
            _ => None,
        },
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
    assert_eq!(
        dir3.enter_screen(Some("GlueMusic"), None, 1, 0, 0),
        ScreenMusicOutcome::Rejected
    );
    assert!(dir3.music_load_failed);
}

// ---------------------------------------------------------------------------
// 点击/复选音门序 + 3D 距离裁剪 + UI 音状态机 + 离屏停链
// ---------------------------------------------------------------------------

#[test]
fn click_sound_gates_e0129() {
    let _audio_word = audio_word_guard();
    let mut dir = recording_director(patch_resolver(), master::WORD_INITIAL, false);
    // master bit3 总门：**清位＝禁音**（FUN_6f33bc20 清位早退；E-0279 增补⑯③）。
    dir.master_flags.clear(master::SFX_ENABLED);
    assert!(dir.play_click_sound("IdlePeon", false).is_none());
    assert!(dir.backend.calls.is_empty());
    // 门开（bit3 置） + 资产域解析（E-0151/E-0156 域只读消费）：IdlePeon → 真档键值路径。
    dir.master_flags.set(master::WORD_INITIAL);
    let h = dir.play_click_sound("IdlePeon", false).expect("播");
    assert_eq!(
        dir.backend.last_play_name(),
        Some("ReplaceableTextures\\CommandButtons\\BTNPeon.blp")
    );
    assert_eq!(h, 1);
    // 解析 miss → 原名透传（拼名/装载归播放核域）。
    dir.play_click_sound("NoSuchClickKey", false).expect("播");
    assert_eq!(dir.backend.last_play_name(), Some("NoSuchClickKey"));
    // bit8 直配线（check=true 且 bit8 置）：全零参播（PlayRequest::zeroed 形）。
    dir.master_flags.raise(master::CLICK_DIRECT);
    dir.play_click_sound("IdlePeon", true).expect("播");
    match dir.backend.calls.last() {
        Some(BackendCall::Play(req, _)) => {
            assert_eq!(req.volume, 0.0);
            assert_eq!(req.priority, 0);
            assert_eq!(req.flags, 0);
            assert_eq!(req.class_tag, 0);
        }
        _ => unreachable!(),
    }
    // check=true 但 bit8 未置：正常参播（音量满幅）。
    dir.master_flags.clear(master::CLICK_DIRECT);
    dir.play_click_sound("IdlePeon", true).expect("播");
    match dir.backend.calls.last() {
        Some(BackendCall::Play(req, _)) => assert_eq!(req.volume, 1.0),
        _ => unreachable!(),
    }
}

#[test]
fn play_sound_3d_cutoff() {
    let _audio_word = audio_word_guard();
    let mut dir = recording_director(|_n: &str| None, master::WORD_INITIAL, false);
    dir.cutoff_cap = 50.0;
    // 3D 源距 100 > cap 50 → 距离裁剪断言路（strings::CUTOFF）不播。
    let req3d = PlayRequest {
        channel: PlayChannel::Sample,
        name: "far".to_string(),
        volume: 1.0,
        priority: 0,
        flags: 0,
        class_tag: 0,
        looping: false,
        position3d: Some([10.0, 0.0, 0.0]),
    };
    assert!(dir.play_sound_3d(&req3d).is_none());
    assert!(dir.backend.calls.is_empty());
    // 距内 → 播；2D（position3d=None）→ 直播。
    let near = PlayRequest {
        position3d: Some([5.0, 0.0, 0.0]),
        ..req3d.clone()
    };
    assert!(dir.play_sound_3d(&near).is_some());
    assert_eq!(dir.backend.last_play_name(), Some("far"));
    let flat = PlayRequest {
        position3d: None,
        name: "flat".to_string(),
        ..req3d.clone()
    };
    assert!(dir.play_sound_3d(&flat).is_some());
    assert_eq!(dir.backend.last_play_name(), Some("flat"));
}

#[test]
fn distance_cutoff_and_variant_models() {
    // 3D 距离裁剪（距离平方 vs 上限 +0x50；等界不裁——比较为严格大于）。
    assert!(
        distance_cutoff([10.0, 0.0, 0.0], [0.0; 3], 50.0),
        "100 > 50 → 裁"
    );
    assert!(
        !distance_cutoff([5.0, 0.0, 0.0], [0.0; 3], 50.0),
        "25 ≤ 50 → 不裁"
    );
    // 变体选择（E-0129 事实④：pick<0 随机 % 计数/否则模选/零即退）。
    let v = ["a", "b", "c"];
    assert_eq!(select_variant(&v, 0, 0), Some("a"));
    assert_eq!(select_variant(&v, 2, 0), Some("c"));
    assert_eq!(select_variant(&v, 5, 0), Some("c"), "模选回绕（5%3=2）");
    assert_eq!(select_variant(&v, -1, 2), Some("c"), "随机 2%3=2");
    assert_eq!(select_variant(&v, -1, 7), Some("b"), "随机 7%3=1");
    assert_eq!(select_variant(&[], -1, 0), None, "零即退");
}

#[test]
fn ui_volume_state_machine_e0129() {
    let _audio_word = audio_word_guard();
    // 三态映射（+0x34：2 忙拒/0 收尾/1 直配；域外 None）。
    assert_eq!(
        ui_volume_route(2),
        Some(war3::audio::UiVolumeRoute::BusyRejected)
    );
    assert_eq!(
        ui_volume_route(0),
        Some(war3::audio::UiVolumeRoute::FinishThenSet)
    );
    assert_eq!(
        ui_volume_route(1),
        Some(war3::audio::UiVolumeRoute::DirectSet)
    );
    assert_eq!(ui_volume_route(3), None);

    let mut dir = recording_director(|_n: &str| None, 0, false);
    let entry = UiVolumeEntry {
        time: 100,
        volume: 0.8,
        handle: 7,
        callback_obj: 0x1234,
        tag: 0x13,
    };
    // 忙拒：无后端调用、寄存位不动。
    assert_eq!(
        dir.apply_ui_volume(2, entry),
        Some(war3::audio::UiVolumeRoute::BusyRejected)
    );
    assert!(dir.backend.calls.is_empty());
    assert!(dir.ui_volume.is_none());
    // 直配：寄存 + 后端音量。
    assert_eq!(
        dir.apply_ui_volume(1, entry),
        Some(war3::audio::UiVolumeRoute::DirectSet)
    );
    assert_eq!(dir.ui_volume, Some(entry));
    assert_eq!(
        dir.backend.calls.last(),
        Some(&BackendCall::Volume(Some(7), 0.8))
    );
    // 收尾路：寄存 + 音量（FUN_6f09ca50(0xff,0) 预呼运行期面归 harness）。
    assert_eq!(
        dir.apply_ui_volume(0, entry),
        Some(war3::audio::UiVolumeRoute::FinishThenSet)
    );
    assert_eq!(
        dir.backend.calls.last(),
        Some(&BackendCall::Volume(Some(7), 0.8))
    );
    // 双门：音量 0 → 只返路由不应用（事实⑦「柄/音量非零」门）。
    let zero = UiVolumeEntry {
        volume: 0.0,
        ..entry
    };
    assert_eq!(
        dir.apply_ui_volume(1, zero),
        Some(war3::audio::UiVolumeRoute::DirectSet)
    );
    assert_eq!(
        dir.backend.calls.last(),
        Some(&BackendCall::Volume(Some(7), 0.8)),
        "零音量未应用"
    );
}

#[test]
fn leave_screen_stop_chain() {
    let _audio_word = audio_word_guard();
    let mut dir2 = recording_director(
        |name: &str| match name {
            "GlueScreenLoop_V1" => Some("ExpansionGlueScreenWind".to_string()),
            "GlueMusic_V1" => Some("a.mp3".to_string()),
            _ => None,
        },
        master::WORD_INITIAL,
        true,
    );
    dir2.enter_screen(Some("GlueMusic"), Some("GlueScreenLoop"), 1, 0, 0);
    let loop_handle = dir2.loop_frame.handle;
    assert_ne!(loop_handle, 0, "循环帧懒建柄");
    dir2.backend.calls.clear();
    dir2.leave_screen();
    // 离屏停链：按类停（vt+0x14c 当前屏音频停形）→ 循环帧柄停（句柄清零）
    // → 音乐全停（三全局句柄逐清面）；会话在场旗清。
    assert_eq!(
        dir2.backend.calls,
        vec![
            BackendCall::Stop(StopScope::ByClass(0)),
            BackendCall::Stop(StopScope::Handle(loop_handle)),
            BackendCall::Stop(StopScope::AllMusic),
        ]
    );
    assert_eq!(dir2.loop_frame.handle, 0);
    assert!(!dir2.session_present);
}

// ---------------------------------------------------------------------------
// 资产域解析 trait 面（assetreg/assetflow 只读消费的接线证明）
// ---------------------------------------------------------------------------

#[test]
fn name_resolver_trait_blanket_impl() {
    fn takes<R: NameResolver>(r: &R, n: &str) -> Option<String> {
        r.resolve(n)
    }
    let flow_resolver = patch_resolver();
    assert_eq!(
        takes(&flow_resolver, "GlueMusic_V1"),
        Some(
            "Sound\\Music\\mp3Music\\War3XMainScreen.mp3;Sound\\Music\\mp3Music\\War3XMainScreen.mp3"
                .to_string()
        )
    );
    assert_eq!(takes(&flow_resolver, "Nope_Xyz"), None);
}
