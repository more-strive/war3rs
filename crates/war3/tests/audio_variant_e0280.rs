//! E-0280 消费刀·证据检查：音频变体选择核（FUN_6f3327a0 体级转录）+
//! 池尾序号记忆 + 单位音效变体全链接线。
//!
//! 消费面：
//! - E-0280（事实① 选择核体级：三模式/重试≤11/count1→0/尾序号记忆；
//!   事实② 调用点上下文——随机公式 `hi32(rand×count)` 与优先级 +0x70 读）；
//! - E-0129（事实⑤ 播放核内序：master 门→3D 裁剪→变体选择→提交）。
//!
//! 边界：本文件零语料依赖（合成源）；真档变体表（E-0279 slk）→池→播放的
//! 全链验收归 D5（audio_pool 族扩展）。E-0280 未决①（da10 +0x70
//! save/restore asm 两读法）不建模——池面以 picker 自身写回为记忆单一源。

use war3::assetflow::SoundReadError;
use war3::audio::{
    category, master, select_variant_core, AudioDirector, AudioPool, LoopFrameState, NameResolver,
    PlayChannel, PlayRequest, RecordingBackend, SoundFamily, SoundSource, VariantMode,
};

/// 合成源：两名 RIFF/WAVE 最小容器（名 → 字节），未知名=缺失。
#[derive(Default)]
struct MemSource {
    store: std::collections::BTreeMap<String, Vec<u8>>,
}

impl MemSource {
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
}

impl SoundSource for MemSource {
    fn read_sound(&mut self, name: &str) -> Result<Vec<u8>, SoundReadError> {
        self.store
            .get(name)
            .cloned()
            .ok_or_else(|| SoundReadError::Missing(name.to_string()))
    }
}

fn director() -> AudioDirector<RecordingBackend, fn(&str) -> Option<String>> {
    // 位字＝进程单源（承载形乙）：构造即置初值（引擎单帧局部镜像的套件形）。
    category::set_word(master::WORD_INITIAL);
    AudioDirector {
        backend: RecordingBackend::new(),
        resolver: (|_n: &str| None) as fn(&str) -> Option<String>,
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
    }
}

/// hi32(rand×count) 已知值钉定：rand=0x80000000,count=4 → 0x2_00000000>>32=2；
/// rand=0xA0000000,count=4 → 0x2_80000000>>32=2；rand=0xFFFFFFFF,count=4 → 3。
#[test]
fn core_random_formula_known_values() {
    let pick = |r: u64, n: u64| (r * n) >> 32;
    assert_eq!(pick(0x8000_0000, 4), 2);
    assert_eq!(pick(0xA000_0000, 4), 2);
    assert_eq!(pick(0xFFFF_FFFF, 4), 3);
    assert_eq!(pick(0, 4), 0);
}

#[test]
fn core_zero_and_single_variants() {
    // 零变体：零即退（出柄 0、last 原样不动）。
    let mut calls = 0;
    let (idx, last) = select_variant_core(0, 3, VariantMode::Random, || {
        calls += 1;
        0
    });
    assert_eq!((idx, last), (None, 3));
    assert_eq!(calls, 0, "零变体不抽 RNG");
    // count==1：恒 0 且不抽 RNG（体：uVar1==1 分支直接 index=0）。
    let mut calls = 0;
    let (idx, last) = select_variant_core(1, -1, VariantMode::Random, || {
        calls += 1;
        1
    });
    assert_eq!((idx, last), (Some(0), 0));
    assert_eq!(calls, 0);
}

#[test]
fn core_random_retry_until_differs() {
    // last=2 且 rand 恒产出 2：重试满 11 次后沿用当前值（体：循环退出直接消费）。
    let mut calls = 0;
    let (idx, last) = select_variant_core(4, 2, VariantMode::Random, || {
        calls += 1;
        0xA000_0000
    });
    assert_eq!((idx, last), (Some(2), 2));
    assert_eq!(calls, 11, "重试上限 11 次（uVar3 0..10）");
    // 首抽即不同：单次 RNG 即断。
    let mut calls = 0;
    let (idx, last) = select_variant_core(4, 1, VariantMode::Random, || {
        calls += 1;
        0x8000_0000
    });
    assert_eq!((idx, last), (Some(2), 2));
    assert_eq!(calls, 1);
    // last=-1：任何首抽即断（无偏模选首用）。
    let (idx, last) = select_variant_core(4, -1, VariantMode::Random, || 0);
    assert_eq!((idx, last), (Some(0), 0));
}

#[test]
fn core_sequential_and_explicit() {
    // 顺序轮转：(last+1)%count；last=-1 回绕 → 0（体：u32 回绕算术）。
    assert_eq!(
        select_variant_core(4, -1, VariantMode::Sequential, || 0),
        (Some(0), 0)
    );
    assert_eq!(
        select_variant_core(4, 2, VariantMode::Sequential, || 0),
        (Some(3), 3)
    );
    assert_eq!(
        select_variant_core(4, 3, VariantMode::Sequential, || 0),
        (Some(0), 0),
        "回绕 3→0"
    );
    // 显式索引：域内直用；越界即败（last 复位 -1）。
    assert_eq!(
        select_variant_core(4, 0, VariantMode::Explicit(3), || 0),
        (Some(3), 3)
    );
    assert_eq!(
        select_variant_core(4, 2, VariantMode::Explicit(4), || 0),
        (None, -1),
        "index==count 越界"
    );
}

#[test]
fn pool_variant_memory_walk() {
    let mut pool = AudioPool::new();
    // 顺序模式逐次走 0→1→2→3→0（记忆按标签驻留池内）。
    let picks: Vec<usize> = (0..5)
        .map(|_| {
            pool.pick_variant("PeasantWhat", 4, VariantMode::Sequential, || 0)
                .0
                .unwrap()
        })
        .collect();
    assert_eq!(picks, vec![0, 1, 2, 3, 0]);
    // 显式越界即败：记忆复位 -1，下一顺序步从 0 重启。
    assert!(pool
        .pick_variant("PeasantWhat", 4, VariantMode::Explicit(9), || 0)
        .0
        .is_none());
    assert_eq!(pool.variant_last["PeasantWhat"], -1);
    assert_eq!(
        pool.pick_variant("PeasantWhat", 4, VariantMode::Sequential, || 0),
        (Some(0), 0)
    );
    // 零变体：记忆不动（沿用旧值）。
    let (idx, _) = pool.pick_variant("Absent", 0, VariantMode::Random, || 0);
    assert!(idx.is_none());
    assert!(!pool.variant_last.contains_key("Absent"));
    // 标签独立记忆。
    pool.pick_variant("PeasantReady", 1, VariantMode::Random, || 0);
    assert_eq!(pool.variant_last["PeasantReady"], 0);
    assert_eq!(pool.variant_last["PeasantWhat"], 0);
}

#[test]
fn director_variant_chain_gates_and_play() {
    // 类别位字进程单源串行闸（承载形乙·audio 台账轮 82）：director 行程共享进程
    // 位字，cargo test 并行线程必须串行（测试承载）。
    static AUDIO_WORD_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _audio_word = AUDIO_WORD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut src = MemSource::default();
    let variants: Vec<String> = ["a.wav", "b.wav", "c.wav"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    for v in &variants {
        src.store.insert(v.clone(), MemSource::wav(1));
    }
    let mut pool = AudioPool::new();
    let mut dir = director();
    let req = PlayRequest {
        channel: PlayChannel::Sample,
        name: String::new(),
        volume: 1.0,
        priority: 0,
        flags: 0,
        class_tag: 0,
        looping: false,
        position3d: None,
    };
    // 顺序模式：两次播放走变体 0→1；请求名被选中变体覆写。
    let p0 = dir.play_unit_sound_variant_pooled(
        &mut pool,
        &mut src,
        "L",
        &variants,
        &req,
        VariantMode::Sequential,
        || 0,
    );
    assert!(p0.played());
    assert_eq!(p0.name, "a.wav");
    assert_eq!(p0.family, SoundFamily::Unit);
    let p1 = dir.play_unit_sound_variant_pooled(
        &mut pool,
        &mut src,
        "L",
        &variants,
        &req,
        VariantMode::Sequential,
        || 0,
    );
    assert_eq!(p1.name, "b.wav");
    // 装载查重：第三步 c.wav 首载 +1；第四步回绕 a.wav 已驻留零新载。
    let before = pool.loads;
    dir.play_unit_sound_variant_pooled(
        &mut pool,
        &mut src,
        "L",
        &variants,
        &req,
        VariantMode::Sequential,
        || 0,
    );
    assert_eq!(pool.loads, before + 1, "c.wav 首载");
    dir.play_unit_sound_variant_pooled(
        &mut pool,
        &mut src,
        "L",
        &variants,
        &req,
        VariantMode::Sequential,
        || 0,
    );
    assert_eq!(pool.loads, before + 1, "回绕 a.wav 已驻留零新载");
    // master 门（bit3 清＝禁）：零后端调用零装载。
    dir.master_flags.clear(master::SFX_ENABLED);
    let gated = dir.play_unit_sound_variant_pooled(
        &mut pool,
        &mut src,
        "L",
        &variants,
        &req,
        VariantMode::Sequential,
        || 0,
    );
    assert!(!gated.played() && gated.pooled.is_none() && gated.error.is_none());
    // 3D 裁剪先行：越限不选择（记忆不动）不装载不播。
    dir.master_flags.set(master::WORD_INITIAL);
    dir.cutoff_cap = 1.0;
    let mut far = req.clone();
    far.position3d = Some([100.0, 0.0, 0.0]);
    let cut = dir.play_unit_sound_variant_pooled(
        &mut pool,
        &mut src,
        "L",
        &variants,
        &far,
        VariantMode::Sequential,
        || 0,
    );
    assert!(!cut.played() && cut.pooled.is_none() && cut.error.is_none());
    // 零变体：未达装载步（出柄 0 路——原版名缓冲保持空走断言路不播）。
    let zero = dir.play_unit_sound_variant_pooled(
        &mut pool,
        &mut src,
        "L",
        &[],
        &req,
        VariantMode::Random,
        || 0,
    );
    assert!(!zero.played() && zero.pooled.is_none() && zero.error.is_none());
    // 显式越界：同形（不装载不播）。
    let oob = dir.play_unit_sound_variant_pooled(
        &mut pool,
        &mut src,
        "L",
        &variants,
        &req,
        VariantMode::Explicit(7),
        || 0,
    );
    assert!(!oob.played() && oob.pooled.is_none() && oob.error.is_none());
    // 后端受理序：前两次 Play 的名字序列。
    let names: Vec<String> = dir
        .backend
        .calls
        .iter()
        .filter_map(|c| match c {
            war3::audio::BackendCall::Play(r, _) => Some(r.name.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(names, vec!["a.wav", "b.wav", "c.wav", "a.wav"]);
}
