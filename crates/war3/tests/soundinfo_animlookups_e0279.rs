//! E-0279 增补⑥⑦⑩⑪⑭⑮⑯③ 消费刀（MODEL-SNDX-ANIMLOOKUPS-W，2026-12-10）：
//! 已触发 MDX EVTS 音效事件（`SNDX`+4 码）→ AnimLookups 准则 → 声音标签。
//!
//! 证据面：
//! - 表装载/查询/桶增长：`e0279.md` 增补⑥⑭；执行锚 `evidence/parsers/e0279c_bench_table.py`
//!   ①A5（合成 200 行→9 次扩容/2048 桶/最深链 4）与①B（真档 613 行→11 次/8192 桶/链深分布）。
//! - 解析器首字门与 b890 通道门：增补⑮⑯③＋`e0279c_static_a.py` `c:resolver-gate`＋
//!   `e0279d_bench.py` t8 矩阵。
//! - 事件名形与语料：增补⑦（Peasant.mdx EVTS 8 名、死亡钉、SND 码联查）。
//! - 资源真档：AnimLookups.slk/AnimSounds.slk（War3Patch.mpq）、Peasant.mdx（war3.mpq），
//!   逐文件 SHA-256 门。
//!
//! 边界：运行期触发链（`FUN_6f77cdd0` 站）未实现——本套件只验「已触发事件名＋显式位字」的解析入口；
//! 装载期零点火（禁止遍播 KEVT）。播放编排（bit3/3D/池）归既有 `AudioDirector` 入口，本套件只验
//! 三门分立与标签命中/声音条目缺席。

mod common;

use std::collections::BTreeMap;
use std::path::Path;

use war3::audio::{
    master, AudioDirector, AudioPool, LoopFrameState, PlayChannel, PlayRequest, RecordingBackend,
    VariantMode,
};
use war3::model::parse as parse_model;
use war3::mpq::{crypt::CryptTable, Archive};
use war3::soundinfo::animlookups::{
    channel_gate, key4, parser_gate_open, resolve_event, sound_event_code, AnimLookups,
    ChannelGate, ResolveMiss, ANIM_LOOKUPS_CODES, ANIM_LOOKUPS_DATA_ROWS, ANIM_LOOKUPS_PATH,
    ANIM_LOOKUPS_SHA256, DUPLICATE_CODE, DUPLICATE_FIRST_LABEL, DUPLICATE_LAST_LABEL,
};
use war3::soundinfo::{SoundInfoTable, ANIM_SOUNDS_PATH, ANIM_SOUNDS_SHA256};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const PEASANT_MDX: &str = "Units\\Human\\Peasant\\Peasant.mdx";
const PEASANT_SHA256: &str = "072ef5f90f96bd737e569d6e6ae4bcdcb8e11f4144d47d2377ce806575f6b58a";

fn sha256_hex(bytes: &[u8]) -> String {
    let d = common::sha256(bytes);
    let mut s = String::with_capacity(64);
    for b in d {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 单档抽取（缺席＝skip-with-reason）。
fn read_archive(archive: &str, path: &str) -> Option<Vec<u8>> {
    let p = Path::new(CORPUS).join(archive);
    if !p.exists() {
        eprintln!("skip-with-reason: corpus missing: {}", p.display());
        return None;
    }
    let mut arch = Archive::open(&p).expect("开档");
    let crypt = CryptTable::new();
    match arch.read_file(&crypt, path.as_bytes()) {
        Ok(d) => Some(d),
        Err(e) => {
            eprintln!("skip-with-reason: {archive}:{path} 抽取失败：{e}");
            None
        }
    }
}

fn anim_lookups() -> Option<AnimLookups> {
    let bytes = read_archive("War3Patch.mpq", ANIM_LOOKUPS_PATH)?;
    assert_eq!(
        sha256_hex(&bytes),
        ANIM_LOOKUPS_SHA256,
        "AnimLookups.slk 哈希与 E-0279 登记值不符"
    );
    Some(AnimLookups::load(&bytes).expect("AnimLookups 装载"))
}

fn anim_sounds() -> Option<SoundInfoTable> {
    let bytes = read_archive("War3Patch.mpq", ANIM_SOUNDS_PATH)?;
    assert_eq!(sha256_hex(&bytes), ANIM_SOUNDS_SHA256, "AnimSounds 哈希门");
    Some(SoundInfoTable::load(&bytes).expect("AnimSounds 装载"))
}

/// 类别位字进程单源串行闸（承载形乙·audio 台账轮 82）：本套件 director 行程共享
/// 进程位字（three_gates 传非初值 0x90），cargo test 并行线程必须串行——引擎侧
/// 单线程进程，产品无对应面（测试承载）。锁须罩住整个行程（非仅构造）。
static AUDIO_WORD_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn director(flags: u32) -> AudioDirector<RecordingBackend, fn(&str) -> Option<String>> {
    // 位字＝进程单源（承载形乙）：构造即按实参置字（引擎单帧局部镜像的套件形）。
    war3::audio::category::set_word(flags);
    AudioDirector {
        backend: RecordingBackend::new(),
        resolver: (|_n: &str| None) as fn(&str) -> Option<String>,
        master_flags: war3::audio::category::WordView,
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

fn req() -> PlayRequest {
    PlayRequest {
        channel: PlayChannel::Sample,
        name: String::new(),
        volume: 1.0,
        priority: 0,
        flags: 0,
        class_tag: 0,
        looping: false,
        position3d: None,
    }
}

/// 真档 613 行/612 码、8192 桶/11 次扩容/链深分布＝执行台①B 逐值。
#[test]
fn animlookups_corpus_shape_and_bucket_anchors() {
    let Some(table) = anim_lookups() else {
        return;
    };
    assert_eq!(table.rows(), ANIM_LOOKUPS_DATA_ROWS, "613 数据行");
    assert_eq!(table.code_count(), ANIM_LOOKUPS_CODES, "612 独立码");
    assert_eq!(table.bucket_count(), 8192, "终态 8192 桶（0x1fff 掩码）");
    assert_eq!(table.grows(), 11, "扩容 11 次（执行台①B）");
    let expect: BTreeMap<usize, usize> = [
        (0, 7896),
        (1, 147),
        (2, 76),
        (3, 33),
        (4, 19),
        (5, 6),
        (6, 7),
        (7, 2),
        (8, 4),
        (10, 1),
        (11, 1),
    ]
    .into_iter()
    .collect();
    assert_eq!(table.depth_histogram(), expect, "链深分布（执行台①B）");
    // 码首字母分布（增补⑦/①B）。
    let mut letters = BTreeMap::new();
    let mut seen = std::collections::BTreeSet::new();
    for code in table.codes() {
        if seen.insert(code) {
            *letters.entry(code.as_bytes()[0]).or_insert(0usize) += 1;
        }
    }
    assert_eq!(
        letters,
        [
            (b'A', 218usize),
            (b'D', 220),
            (b'F', 8),
            (b'G', 1),
            (b'K', 58),
            (b'M', 98),
            (b'S', 9),
        ]
        .into_iter()
        .collect::<BTreeMap<u8, usize>>()
    );
    // 唯一重复码 ALSD（码序出现两次）。
    assert_eq!(
        table
            .codes()
            .iter()
            .filter(|c| **c == DUPLICATE_CODE)
            .count(),
        2
    );
}

/// 死亡钉＋重复码覆盖＋同桶异哈希跳过。
#[test]
fn death_pins_duplicate_override_and_same_bucket_hash_miss() {
    let Some(table) = anim_lookups() else {
        return;
    };
    // 死亡钉（增补⑦；MDCL 是 M 首字，解析门在 resolve 侧，查表本身无门）。
    for (code, label) in [
        ("DPES", "PeasantDeath"),
        ("DFOO", "FootmanDeath"),
        ("DACO", "AcolyteDeath"),
        ("DCEN", "CentaurDeath"),
        ("MDCL", "DeathCoilMissile"),
    ] {
        assert_eq!(table.lookup(code), Some(label), "{code}");
    }
    // 重复码：链头＝末行；首行留链第二节点。
    assert_eq!(table.lookup(DUPLICATE_CODE), Some(DUPLICATE_LAST_LABEL));
    assert_eq!(
        table.code_hits(DUPLICATE_CODE),
        vec![DUPLICATE_LAST_LABEL, DUPLICATE_FIRST_LABEL],
        "同哈希节点链序"
    );
    assert_eq!(table.bucket_of(DUPLICATE_CODE), 4932, "ALSD 桶号");
    assert_eq!(table.bucket_len(4932), 6, "该桶六节点");
    // 同桶异哈希：AAAG 与 DMAG/AOAG 同桶（327），表内无该哈希 ⇒ miss（跳过规则）。
    assert_eq!(table.bucket_of("AAAG"), 327);
    assert_eq!(table.bucket_of("DMAG"), 327);
    assert_ne!(key4("AAAG"), key4("DMAG"), "键是完整 4 字节打包，非桶号");
    assert_eq!(table.bucket_len(327), 2);
    assert_eq!(
        table.chain_nodes(327),
        vec![("DMAG", "MagnataurDeath"), ("AOAG", "WardBirth")]
    );
    assert_eq!(table.lookup("AAAG"), None, "同桶异哈希不命中");
    assert!(!table.codes().contains(&"AAAG"));
    // 未知码。
    assert_eq!(table.lookup("ZZZZ"), None);
}

/// 解析器首字门：六档位字拒码数（612 独立码；增补⑯③/执行台①B）。
#[test]
fn parser_category_gate_rejects_by_bit_word() {
    let Some(table) = anim_lookups() else {
        return;
    };
    let mut distinct: Vec<&str> = table.codes();
    distinct.sort_unstable();
    distinct.dedup();
    assert_eq!(distinct.len(), ANIM_LOOKUPS_CODES);
    for (word, expect) in [
        (0x7f_u32, 218usize),
        (0x08, 382),
        (0x18, 374),
        (0x48, 226),
        (0x9f, 156),
        (0xff, 0),
    ] {
        let rejected = distinct
            .iter()
            .filter(|code| {
                let name = format!("SNDX{code}");
                matches!(
                    resolve_event(&table, &name, word).miss,
                    Some(ResolveMiss::ParserGate)
                )
            })
            .count();
        assert_eq!(rejected, expect, "位字 0x{word:02x} 拒码数");
    }
    // D 首字无解析门：bit3-only 位字也解出标签（b890 播放门在下游）。
    let r = resolve_event(&table, "SNDXDPES", 0x08);
    assert_eq!(r.label, Some("PeasantDeath"));
    assert_eq!(r.miss, None);
    // M 首字需 bit6：0x08 拒、0x48 过（表命中 MDCL）。
    assert_eq!(
        resolve_event(&table, "SNDXMDCL", 0x08).miss,
        Some(ResolveMiss::ParserGate)
    );
    assert_eq!(
        resolve_event(&table, "SNDXMDCL", 0x48).label,
        Some("DeathCoilMissile")
    );
    // A 首字需 bit7：0x1f 拒、0x9f 过。
    assert_eq!(
        resolve_event(&table, "SNDXAAMS", 0x1f).miss,
        Some(ResolveMiss::ParserGate)
    );
    assert_eq!(
        resolve_event(&table, "SNDXAAMS", 0x9f).label,
        Some("AntiMagicshell")
    );
    // 纯函数面一致性。
    assert_eq!(
        parser_gate_open(b'A', 0x1f),
        !matches!(
            resolve_event(&table, "SNDXAAMS", 0x1f).miss,
            Some(ResolveMiss::ParserGate)
        )
    );
}

/// 事件名分派：非 SND 魔数、未知码、K 首字门。
#[test]
fn event_name_dispatch_non_snd_unknown_and_magic() {
    let Some(table) = anim_lookups() else {
        return;
    };
    assert_eq!(sound_event_code("SNDXDPES"), Some("DPES"));
    assert_eq!(sound_event_code("SNDxAGMT"), Some("AGMT"));
    for name in [
        "SPLxHBL1", "SPLxHBS2", "SPLxHBS0", "FPTxFBL1", "FPTxFBR1", "SPNxHBP0",
    ] {
        let r = resolve_event(&table, name, 0xffff_ffff);
        assert_eq!(r.miss, Some(ResolveMiss::NotSoundEvent), "{name}");
        assert_eq!(r.label, None);
        assert_eq!(r.code, None);
    }
    assert_eq!(
        resolve_event(&table, "SNDXZZZZ", 0xffff_ffff).miss,
        Some(ResolveMiss::UnknownCode)
    );
    // K 首字需 bit6（表内 K 码 58 个；K 门关即拒，门开查表）。
    let k_code = table
        .codes()
        .into_iter()
        .find(|c| c.starts_with('K'))
        .expect("K 码");
    let name = format!("SNDX{k_code}");
    assert_eq!(
        resolve_event(&table, &name, 0x08).miss,
        Some(ResolveMiss::ParserGate)
    );
    assert!(resolve_event(&table, &name, 0x48).label.is_some());
    // b890 通道门与解析门分立：SND 路径 tag=0，只剩 master bit3。
    assert_eq!(channel_gate(0, 0xffff_ffff, 0x08), ChannelGate::Pass);
    assert_eq!(
        channel_gate(0, 0xffff_ffff, 0x00),
        ChannelGate::MasterDisabled
    );
}

/// Peasant.mdx 真档 EVTS → 标签：SNDXDPES→PeasantDeath、SNDXAREP→Repair；非 SND 不查表；
/// 装载与解析零后端调用（禁止装载时遍播 KEVT）。
#[test]
fn peasant_mdx_events_resolve_to_sound_labels() {
    let _audio_word = AUDIO_WORD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let Some(table) = anim_lookups() else {
        return;
    };
    let Some(data) = read_archive("war3.mpq", PEASANT_MDX) else {
        return;
    };
    assert_eq!(sha256_hex(&data), PEASANT_SHA256, "Peasant.mdx 哈希门");
    let dir = director(master::WORD_INITIAL);
    let model = parse_model(&data).expect("Peasant.mdx 解析");
    let names: Vec<&str> = model.events.iter().map(|e| e.node.name.as_str()).collect();
    assert_eq!(
        names,
        vec![
            "SNDXDPES", "FPTxFBL1", "FPTxFBR1", "SPLxHBL1", "SPLxHBS2", "SPLxHBS0", "SNDXAREP",
            "SPNxHBP0",
        ],
        "EVTS 事件对象名（增补⑦ 语料钉）"
    );
    assert!(model.events.iter().all(|e| e.event.is_some()), "KEVT 子块");
    assert!(dir.backend.calls.is_empty(), "装载期零播放（禁遍播 KEVT）");

    // 逐事件解析：4 个 SND 事件得到标签，其余 NotSoundEvent。
    let mut hits = Vec::new();
    for ev in &model.events {
        let r = resolve_event(&table, &ev.node.name, 0xffff_ffff);
        match r.label {
            Some(label) => hits.push((r.code.expect("码"), label)),
            None => assert_eq!(r.miss, Some(ResolveMiss::NotSoundEvent), "{}", ev.node.name),
        }
    }
    assert_eq!(
        hits,
        vec![("DPES", "PeasantDeath"), ("AREP", "Repair")],
        "SNDX 事件→标签（DPES/AREP）"
    );
    // DFOO 死亡钉（同表；无 Footman.mdx 模型依赖）。
    assert_eq!(
        resolve_event(&table, "SNDXDFOO", 0xffff_ffff).label,
        Some("FootmanDeath")
    );
    assert!(dir.backend.calls.is_empty(), "解析零播放");
}

/// 标签命中：解析出的标签在 AnimSounds 在档且变体可解；声音条目缺席：6 码标签不在任何表。
#[test]
fn label_hit_and_sound_entry_absence() {
    let _audio_word = AUDIO_WORD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let Some(table) = anim_lookups() else {
        return;
    };
    let Some(sounds) = anim_sounds() else {
        return;
    };
    let mut dir = director(master::WORD_INITIAL);
    let mut pool = AudioPool::new();
    let mut flow = war3::assetflow::AssetFlow::open(&[
        Path::new(CORPUS).join("War3Patch.mpq"),
        Path::new(CORPUS).join("War3xLocal.mpq"),
        Path::new(CORPUS).join("War3x.mpq"),
        Path::new(CORPUS).join("war3.mpq"),
    ])
    .expect("四源开档");

    // 标签命中：DPES→PeasantDeath（单变体，E-0237 多法链解码）真档装载并受理。
    let label = resolve_event(&table, "SNDXDPES", 0xffff_ffff)
        .label
        .expect("DPES 命中");
    assert_eq!(label, "PeasantDeath");
    let entry = sounds.entry(label).expect("AnimSounds 在档");
    assert_eq!(
        entry.variant_paths(),
        vec!["Units\\Human\\Peasant\\PeasantDeath.wav"]
    );
    let play = dir.play_unit_sound_label_pooled(
        &mut pool,
        &mut flow,
        &sounds,
        label,
        &req(),
        VariantMode::Random,
        || 0,
    );
    assert!(play.played(), "PeasantDeath 受理：{:?}", play.error);
    assert_eq!(play.name, "Units\\Human\\Peasant\\PeasantDeath.wav");
    assert!(play.pooled.is_some(), "E-0237 多法链解码驻留");

    // 第二命中：AREP→Repair（三变体；rand=0→PeonRepair1.wav 在档）。
    let repair = resolve_event(&table, "SNDXAREP", 0xffff_ffff)
        .label
        .expect("AREP 命中");
    assert_eq!(repair, "Repair");
    let r = dir.play_unit_sound_label_pooled(
        &mut pool,
        &mut flow,
        &sounds,
        repair,
        &req(),
        VariantMode::Random,
        || 0,
    );
    assert!(r.played());
    assert_eq!(r.name, "Abilities\\Spells\\Other\\Repair\\PeonRepair1.wav");

    // 大小写折叠面（E-0283 增补事实⑤）：AAMS 解析给 `AntiMagicshell`，AnimSounds 档内写
    // `AntiMagicShell`（仅大小写差）——标签查找折叠相等 ⇒ **命中**而非缺席。证据档增补⑮
    // 「6 码标签不在任何表」是**大小写敏感**的语料联查结果；按引擎折叠语义只有 5 码真缺席
    // （记勘误候选，不改证据事实）。
    let ams = resolve_event(&table, "SNDXAAMS", 0xffff_ffff)
        .label
        .expect("AAMS 命中");
    assert_eq!(ams, "AntiMagicshell");
    let ams_entry = sounds.entry(ams).expect("折叠命中 AnimSounds");
    assert_eq!(ams_entry.label, "AntiMagicShell", "档内原大小写");
    assert_eq!(
        ams_entry.variant_paths(),
        vec!["Abilities\\Spells\\Undead\\AntiMagicShell\\AntiMagicShellBirth1.wav"]
    );
    let ams_play = dir.play_unit_sound_label_pooled(
        &mut pool,
        &mut flow,
        &sounds,
        ams,
        &req(),
        VariantMode::Random,
        || 0,
    );
    assert!(
        ams_play.played(),
        "AntiMagicShell 在档受理：{:?}",
        ams_play.error
    );

    // 声音条目缺席：解析仍给标签，但 AnimSounds 无此条目（大小写折叠后仍无）⇒ 播放面
    // Missing（零装载零播放）。
    let absent = [
        ("DBSF", "BlackStagFemaleDeath"),
        ("DICT", "IceTrollDeath"),
        ("DKBS", "KoboldShovelerDeath"),
        ("DSPV", "SpiritOfVengeanceDeath"),
        ("DVNG", "VengeanceDeath"),
    ];
    let before_loads = pool.loads;
    let before_calls = dir.backend.calls.len();
    for (code, want) in absent {
        let name = format!("SNDX{code}");
        let r = resolve_event(&table, &name, 0xffff_ffff);
        assert_eq!(r.label, Some(want), "{code} 解析仍命中标签");
        assert!(sounds.entry(want).is_none(), "{want} 不在 AnimSounds");
        let p = dir.play_unit_sound_label_pooled(
            &mut pool,
            &mut flow,
            &sounds,
            want,
            &req(),
            VariantMode::Random,
            || 0,
        );
        assert!(!p.played());
        assert!(matches!(
            p.error,
            Some(war3::audio::AudioPoolError::Missing(_))
        ));
    }
    assert_eq!(pool.loads, before_loads, "缺席标签零装载");
    assert_eq!(dir.backend.calls.len(), before_calls, "缺席标签零播放");

    // 同池记忆：DPES 再播复用（顺序轮转面单变体恒 0）。
    let again = dir.play_unit_sound_label_pooled(
        &mut pool,
        &mut flow,
        &sounds,
        "PeasantDeath",
        &req(),
        VariantMode::Sequential,
        || 0,
    );
    assert!(again.played());
    assert_eq!(again.name, "Units\\Human\\Peasant\\PeasantDeath.wav");
}

/// 三门分立：解析器门过、b890 门关（bit3 清）时标签仍返回而播放被下层总门拦。
#[test]
fn three_gates_are_separate() {
    let _audio_word = AUDIO_WORD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let Some(table) = anim_lookups() else {
        return;
    };
    let Some(sounds) = anim_sounds() else {
        return;
    };
    // 位字 0x90＝bit4|bit7（F/A 门开，master bit3 清）。
    let word = 0x90u32;
    let r = resolve_event(&table, "SNDXDPES", word);
    assert_eq!(r.label, Some("PeasantDeath"), "解析器门不依赖 bit3");
    assert_eq!(
        channel_gate(0, 0xffff_ffff, word),
        ChannelGate::MasterDisabled
    );
    let mut dir = director(word);
    let mut pool = AudioPool::new();
    let mut flow = war3::assetflow::AssetFlow::open(&[Path::new(CORPUS).join("war3.mpq")])
        .expect("war3.mpq 开档");
    let p = dir.play_unit_sound_label_pooled(
        &mut pool,
        &mut flow,
        &sounds,
        "PeasantDeath",
        &req(),
        VariantMode::Random,
        || 0,
    );
    assert!(!p.played(), "下层播放总门（bit3）拦");
    assert_eq!(pool.loads, 0, "门关零装载");
    assert!(dir.backend.calls.is_empty(), "门关零播放");
    // F 门关（0x90 有 bit4 ⇒ F 过；0x80 无 bit4 ⇒ F 拒）。
    assert_eq!(
        resolve_event(&table, "SNDXFBCL", 0x80).miss,
        Some(ResolveMiss::ParserGate)
    );
    assert!(resolve_event(&table, "SNDXFBCL", 0x90).label.is_some());
    // 类别 tag 矩阵（b890 类别表只在 tag≠0 时活）：0x7f 下 {2,0x20,0x40} 过 / {0x100,0x200,0x400} 拒。
    for tag in [2u32, 0x20, 0x40] {
        assert_eq!(
            channel_gate(tag, 0xffff_ffff, 0x7f),
            ChannelGate::Pass,
            "{tag:#x}"
        );
    }
    for tag in [0x100u32, 0x200, 0x400] {
        assert_eq!(
            channel_gate(tag, 0xffff_ffff, 0x7f),
            ChannelGate::ClassRejected,
            "{tag:#x}"
        );
    }
}
