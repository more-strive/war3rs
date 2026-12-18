//! E-0279/E-0280 消费刀+D5 验收·证据检查：单位音效变体表 → E-0280 选择核
//! → 池装载（E-0237 多法链解码）→ 播放——真档语料锚 headless 全链。
//!
//! 消费面：
//! - E-0279（事实② UnitAckSounds.slk 15 列/1155 行/Peasant 锚/Flags 恒一值；
//!   全路径=DirectoryBase+FileName）；
//! - E-0280（选择核三模式+池尾序号记忆）；
//! - E-0237（多法链 WAV 解码——PeasantWhat/PeasantDeath 族语料在档）；
//! - E-0130（胜出档逐文件 SHA-256 主清单——slk 哈希门）。
//!
//! 边界：死亡音不在 SoundInfo（E-0279 边界①）——PeasantDeath 以档内全路径
//! 直查形沿 audio_pool 族契约验收。真机声音输出归 TR-HARNESS。

mod common;

use std::path::Path;

use war3::assetflow::AssetFlow;
use war3::audio::{
    AudioDirector, AudioPool, LoopFrameState, NameResolver, PlayChannel, PlayRequest,
    RecordingBackend, SoundKind, SoundSource, VariantMode,
};
use war3::mpq::{Archive, CryptTable};
use war3::soundinfo::{
    SoundInfoTable, UNIT_ACK_DATA_ROWS, UNIT_ACK_FLAGS_VALUE, UNIT_ACK_PATH, UNIT_ACK_SHA256,
};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

fn sha256_hex(bytes: &[u8]) -> String {
    let d = common::sha256(bytes);
    let mut s = String::with_capacity(64);
    for b in d {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// E-0130 生效链四源（War3Patch(8)→War3xLocal(3)→War3x(1)→war3(0)）。
fn full_flow() -> AssetFlow {
    let roots = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"];
    let paths: Vec<_> = roots.iter().map(|r| Path::new(CORPUS).join(r)).collect();
    AssetFlow::open(&paths).expect("四源开档")
}

fn load_unit_ack() -> SoundInfoTable {
    let mut archive =
        Archive::open(&Path::new(CORPUS).join("War3Patch.mpq")).expect("War3Patch 开档");
    let crypt = CryptTable::new();
    let bytes = archive
        .read_file(&crypt, UNIT_ACK_PATH.as_bytes())
        .unwrap_or_else(|e| panic!("抽取 {UNIT_ACK_PATH} 失败：{e}"));
    assert_eq!(
        sha256_hex(&bytes),
        UNIT_ACK_SHA256,
        "UnitAckSounds.slk 哈希与 E-0130/E-0279 登记值不符"
    );
    SoundInfoTable::load(&bytes).expect("SoundInfo 表装载")
}

fn director() -> AudioDirector<RecordingBackend, fn(&str) -> Option<String>> {
    AudioDirector {
        backend: RecordingBackend::new(),
        resolver: (|_n: &str| None) as fn(&str) -> Option<String>,
        // 位字＝进程单源（承载形乙·audio 台账轮 82）；本套件只读初值门（无字值
        // 变化，免串行闸）。进程初值即全开——构造零置字。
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

/// 表形态锚（E-0279 事实②）：1155 行/Peasant 变体锚/全路径拼接/Flags
/// 恒一值/死亡音缺席（边界①）。
#[test]
fn table_shape_anchors() {
    let table = load_unit_ack();
    assert_eq!(table.len(), UNIT_ACK_DATA_ROWS, "数据行数");
    let what = table.entry("PeasantWhat").expect("PeasantWhat");
    assert_eq!(
        what.files,
        vec![
            "PeasantWhat1.wav",
            "PeasantWhat2.wav",
            "PeasantWhat3.wav",
            "PeasantWhat4.wav"
        ],
        "FileNames 逗号切分（档内行序）"
    );
    assert_eq!(what.dir_base, "Units\\Human\\Peasant\\", "DirectoryBase");
    assert_eq!(
        what.variant_paths(),
        vec![
            "Units\\Human\\Peasant\\PeasantWhat1.wav",
            "Units\\Human\\Peasant\\PeasantWhat2.wav",
            "Units\\Human\\Peasant\\PeasantWhat3.wav",
            "Units\\Human\\Peasant\\PeasantWhat4.wav"
        ],
        "全路径=DirectoryBase+FileName"
    );
    assert_eq!(table.entry("PeasantReady").expect("单变体").files.len(), 1);
    assert_eq!(
        table.entry("ArthasWhat").expect("Arthas 锚").flags,
        UNIT_ACK_FLAGS_VALUE,
        "Flags 列恒一值（1155/1155 普查）"
    );
    // E-0283 消费：位域折算——UnitAck 全体 WANT3D|NODUPEUSERNAMES|
    // CHANNELFULLPREEMPT|RANDOMPITCH = 0x1|0x80|0x2|0x1000 = 0x1083。
    assert_eq!(
        what.flags_bits, 0x1083,
        "ArthasWhat 位域（E-0283 语料对合）"
    );
    for e in table.flags_bits_iter() {
        assert_eq!(e, 0x1083u32, "全体 1155 行位域恒一值（E-0283 事实① 对合）");
    }
    assert!(
        table.entry("PeasantDeath").is_none(),
        "死亡音不在 SoundInfo（E-0279 边界①——走单位数据域）"
    );
}

/// E-0283 增补班三消费：标签查找大小写不敏感（`FUN_6f332c80` 双验证
/// 净语义：Ordinal_590 大写化哈希+E-0058 终裁 509=_strnicmp）+池记忆
/// 实例同一性（+0x70 变体序号单节点——大小写混拼不分叉）。
#[test]
fn label_lookup_case_fold_and_pool_memory() {
    let table = load_unit_ack();
    // 大小写变体=同一实例（哈希归一+strnicmp 双验证）。
    let canon = table.entry("PeasantWhat").expect("规范形");
    for probe in ["peasantwhat", "PEASANTWHAT", "PeAsAnTwHaT"] {
        assert_eq!(table.entry(probe).expect(probe), canon, "大小写变体同实例");
    }
    // 条目 label 保留档内原大小写（折叠键不外泄）。
    assert_eq!(canon.label, "PeasantWhat");
    assert!(table.labels().contains(&"PeasantWhat"), "labels 原大小写");

    // 池记忆键=条目规范名：跨大小写混拼序号记忆连续（顺序轮转 0→1→2）。
    let mut flow = full_flow();
    let mut pool = AudioPool::new();
    let mut dir = director();
    let mut names = Vec::new();
    for spelling in ["PeasantWhat", "peasantwhat", "PEASANTWHAT"] {
        let play = dir.play_unit_sound_label_pooled(
            &mut pool,
            &mut flow,
            &table,
            spelling,
            &req(),
            VariantMode::Sequential,
            || 0,
        );
        assert!(play.error.is_none(), "混拼装载播放零错误：{:?}", play.error);
        names.push(play.name);
    }
    assert_eq!(
        names,
        vec![
            "Units\\Human\\Peasant\\PeasantWhat1.wav",
            "Units\\Human\\Peasant\\PeasantWhat2.wav",
            "Units\\Human\\Peasant\\PeasantWhat3.wav",
        ],
        "顺序轮转跨大小写混拼连续（记忆不分叉——单节点语义）"
    );
}

/// 姊妹表真档锚（E-0279 面① SoundInfo 族）：UISounds（War3x）+
/// DialogSounds（War3Patch，六列变体形——slk P 记录跳过〔e0229 勘误〕
/// 为其装载前置）。
#[test]
fn sibling_tables_corpus_anchors() {
    use war3::soundinfo::{
        DIALOG_SOUNDS_PATH, DIALOG_SOUNDS_ROWS, DIALOG_SOUNDS_SHA256, UISOUNDS_PATH,
        UISOUNDS_SHA256,
    };
    let war3 = Archive::open(&Path::new(CORPUS).join("war3.mpq")).expect("开 war3.mpq");
    let crypt = CryptTable::new();
    // UISounds（War3x）：列名寻址对表尾列序差异（version/InBeta 对调）免疫。
    let mut x = Archive::open(&Path::new(CORPUS).join("War3x.mpq")).expect("开 War3x.mpq");
    let bytes = x
        .read_file(&crypt, UISOUNDS_PATH.as_bytes())
        .unwrap_or_else(|e| panic!("抽取 {UISOUNDS_PATH} 失败：{e}"));
    assert_eq!(sha256_hex(&bytes), UISOUNDS_SHA256, "UISounds 哈希门");
    let ui = SoundInfoTable::load(&bytes).expect("UISounds 装载");
    let click = ui.entry("InterfaceClick").expect("InterfaceClick");
    assert_eq!(click.files, vec!["MouseClick1.wav"]);
    assert_eq!(click.dir_base, "Sound\\Interface\\");
    assert_eq!(click.flags, "0", "数值 0 原文格（bare 值）");
    assert_eq!(click.flags_bits, 0, "数值 0=未知名 token 零贡献");
    let drop_ = ui.entry("ItemDrop").expect("ItemDrop");
    assert_eq!(drop_.flags, "WANT3D");
    assert_eq!(drop_.flags_bits, 0x1);
    let path = click.variant_paths()[0].clone();
    assert_eq!(path, "Sound\\Interface\\MouseClick1.wav");
    assert!(war3.find(&crypt, path.as_bytes()).is_some(), "{path} 在档");
    // DialogSounds（War3Patch）：P 记录带越过（引擎跳过臂）+六列变体形。
    let mut patch = Archive::open(&Path::new(CORPUS).join("War3Patch.mpq")).expect("开 War3Patch");
    let bytes = patch
        .read_file(&crypt, DIALOG_SOUNDS_PATH.as_bytes())
        .unwrap_or_else(|e| panic!("抽取 {DIALOG_SOUNDS_PATH} 失败：{e}"));
    assert_eq!(
        sha256_hex(&bytes),
        DIALOG_SOUNDS_SHA256,
        "DialogSounds 哈希门"
    );
    let dlg = SoundInfoTable::load(&bytes).expect("DialogSounds 装载（P 记录跳过）");
    assert_eq!(dlg.len(), DIALOG_SOUNDS_ROWS, "2438 标签（游标承接行含）");
    let h01 = dlg.entry("H01Arthas02").expect("首条对白");
    assert_eq!(h01.files, vec!["H01Arthas02.mp3"], ";E 公式残迹剥离");
    assert_eq!(h01.dir_base, "Sound\\Dialogue\\HumanCampaign\\Human01\\");
    assert_eq!(
        h01.flags, "CHANNELFULLPREEMPT|LISTFULLPREEMPT",
        "管道分隔串原文格"
    );
    assert_eq!(
        h01.flags_bits, 0,
        "管道=E-0283 分词器分隔符集外：整 token 不中=位值 0（引擎分词器机械输出）"
    );
    let path = h01.variant_paths()[0].clone();
    assert_eq!(
        path,
        "Sound\\Dialogue\\HumanCampaign\\Human01\\H01Arthas02.mp3"
    );
    assert!(war3.find(&crypt, path.as_bytes()).is_some(), "{path} 在档");
    assert!(dlg.entry("PHMusic").is_some(), "末条标签 PHMusic（Y2433）");
}

/// 轮 11：Ambience/AnimSounds 表真档锚（E-0279 面① SoundInfo 族全量五表）。
#[test]
fn ambience_anim_tables_corpus_anchors() {
    use war3::soundinfo::{
        AMBIENCE_SOUNDS_PATH, AMBIENCE_SOUNDS_ROWS, AMBIENCE_SOUNDS_SHA256, ANIM_SOUNDS_PATH,
        ANIM_SOUNDS_ROWS, ANIM_SOUNDS_SHA256,
    };
    let war3 = Archive::open(&Path::new(CORPUS).join("war3.mpq")).expect("开 war3.mpq");
    let crypt = CryptTable::new();
    let mut patch = Archive::open(&Path::new(CORPUS).join("War3Patch.mpq")).expect("开 War3Patch");
    // AmbienceSounds：15 列同族；HumanKnightMovement 三变体。
    let bytes = patch
        .read_file(&crypt, AMBIENCE_SOUNDS_PATH.as_bytes())
        .unwrap_or_else(|e| panic!("抽取 {AMBIENCE_SOUNDS_PATH} 失败：{e}"));
    assert_eq!(
        sha256_hex(&bytes),
        AMBIENCE_SOUNDS_SHA256,
        "Ambience 哈希门"
    );
    let amb = SoundInfoTable::load(&bytes).expect("Ambience 装载");
    assert_eq!(amb.len(), AMBIENCE_SOUNDS_ROWS, "90 数据行（B;X15;Y91）");
    let knight = amb
        .entry("HumanKnightMovement")
        .expect("HumanKnightMovement");
    assert_eq!(knight.files.len(), 3, "HorseLoop1..3 三变体");
    assert_eq!(knight.dir_base, "Units\\Human\\Knight\\");
    let p0 = knight.variant_paths()[0].clone();
    assert_eq!(p0, "Units\\Human\\Knight\\HorseLoop1.wav");
    assert!(war3.find(&crypt, p0.as_bytes()).is_some(), "{p0} 在档");
    // AnimSounds：16 列声明（名集=15 标准名）；DeepFootstep 四变体+位域。
    let bytes = patch
        .read_file(&crypt, ANIM_SOUNDS_PATH.as_bytes())
        .unwrap_or_else(|e| panic!("抽取 {ANIM_SOUNDS_PATH} 失败：{e}"));
    assert_eq!(sha256_hex(&bytes), ANIM_SOUNDS_SHA256, "Anim 哈希门");
    let anim = SoundInfoTable::load(&bytes).expect("Anim 装载");
    assert_eq!(anim.len(), ANIM_SOUNDS_ROWS, "593 数据行（B;X16;Y594）");
    let deep = anim.entry("DeepFootstep").expect("DeepFootstep");
    assert_eq!(deep.files.len(), 4, "Step1..4 四变体");
    assert_eq!(deep.dir_base, "Sound\\Units\\Footsteps\\");
    assert_eq!(deep.flags, "WANT3D,RANDOMPITCH");
    assert_eq!(deep.flags_bits, 0x1001, "WANT3D|RANDOMPITCH");
    let p0 = deep.variant_paths()[0].clone();
    assert_eq!(p0, "Sound\\Units\\Footsteps\\Step1.wav");
    assert!(war3.find(&crypt, p0.as_bytes()).is_some(), "{p0} 在档");
}

/// E-0283 事实①+增补事实④：18 名位值表折算原语+五分隔符分词器。
#[test]
fn flags_bit_table_parsing() {
    use war3::soundinfo::parse_flags;
    // 增补事实④：分隔符集 " ,\r\t\n" 全集（空格/逗号/CR/TAB/LF 同形）。
    assert_eq!(parse_flags("WANT3D\tRANDOMPITCH"), 0x1001);
    assert_eq!(parse_flags("SCALEPRIORITY\r\nNOECHODELAY"), 0x600);
    assert_eq!(parse_flags(" WANT3D , ,\tNODUPLICATES\n"), 0x21);
    // UnitCombatSounds 全体值（含前导空格变体——分隔符集含空格）。
    assert_eq!(parse_flags("WANT3D,RANDOMPITCH, DYNAMICOCCLUSION"), 0x5001);
    // UnitAck 全体值。
    assert_eq!(parse_flags(UNIT_ACK_FLAGS_VALUE), 0x1083);
    // 对调位钉定：SCALEPRIORITY=0x400、NOECHODELAY=0x200（非 1<<索引序）。
    assert_eq!(parse_flags("SCALEPRIORITY"), 0x400);
    assert_eq!(parse_flags("NOECHODELAY"), 0x200);
    assert_eq!(parse_flags("SCALEPRIORITY,NOECHODELAY"), 0x600);
    // 未知名贡献 0（查表环 miss 返 0 直过）；空串/空段零贡献。
    assert_eq!(parse_flags("NOSUCHFLAG"), 0);
    assert_eq!(parse_flags(""), 0);
    assert_eq!(parse_flags(",,"), 0);
    assert_eq!(parse_flags("WANT3D,,NODUPLICATES,"), 0x21);
    // 全 18 名逐名对表（表序位值一致性——防手抄错位）。
    for (name, bit) in war3::soundinfo::FLAG_BITS {
        assert_eq!(parse_flags(name), bit, "{name}");
    }
}

/// D5 验收：真档标签 → 选择核 → 多法链解码 → 池驻留 → 播放——headless
/// 全链（事件序+资源哈希断言面；RecordingBackend 替身）。
#[test]
fn d5_label_to_play_full_chain() {
    let table = load_unit_ack();
    let mut flow = full_flow();
    let mut pool = AudioPool::new();
    let mut dir = director();
    let r = req();
    // PeasantWhat（4 变体）：随机核注入确定性 rand=0 → hi32(0×4)=0 → 变体 1。
    let p1 = dir.play_unit_sound_label_pooled(
        &mut pool,
        &mut flow,
        &table,
        "PeasantWhat",
        &r,
        VariantMode::Random,
        || 0,
    );
    assert!(p1.played(), "首播受理");
    assert_eq!(p1.name, "Units\\Human\\Peasant\\PeasantWhat1.wav");
    let s1 = p1.pooled.expect("池装载（E-0237 多法链解码）");
    match s1.kind {
        SoundKind::Wav(w) => {
            assert_eq!(w.channels, 1, "Peasant 单通道");
            assert!(w.sample_rate_hz > 0, "采样率机械解析非零");
            assert!(w.data_len > 0, "data 载荷长非零");
        }
        SoundKind::Opaque { .. } => unreachable!("PeasantWhat 为 WAV"),
    }
    // 顺序核：第二次播放推进到变体 2（尾序号记忆跨模式共用）。
    let p2 = dir.play_unit_sound_label_pooled(
        &mut pool,
        &mut flow,
        &table,
        "PeasantWhat",
        &r,
        VariantMode::Sequential,
        || 0,
    );
    assert_eq!(p2.name, "Units\\Human\\Peasant\\PeasantWhat2.wav");
    assert!(p2.pooled.is_some(), "变体 2 首载");
    // 池查重：变体 1 复用（零新装载）。
    let loads_after_2 = pool.loads;
    let p1b = dir.play_unit_sound_label_pooled(
        &mut pool,
        &mut flow,
        &table,
        "PeasantWhat",
        &r,
        VariantMode::Explicit(0),
        || 0,
    );
    assert_eq!(p1b.name, "Units\\Human\\Peasant\\PeasantWhat1.wav");
    assert_eq!(pool.loads, loads_after_2, "变体 1 已驻留复用");
    // PeasantReady（单变体）：count==1 → 0 不抽 RNG。
    let pr = dir.play_unit_sound_label_pooled(
        &mut pool,
        &mut flow,
        &table,
        "PeasantReady",
        &r,
        VariantMode::Random,
        || 0,
    );
    assert_eq!(pr.name, "Units\\Human\\Peasant\\PeasantReady1.wav");
    assert!(pr.played());
    // 标签 miss：显式 Missing（零装载零播放）。
    let miss = dir.play_unit_sound_label_pooled(
        &mut pool,
        &mut flow,
        &table,
        "NoSuchLabel",
        &r,
        VariantMode::Random,
        || 0,
    );
    assert!(!miss.played() && miss.pooled.is_none());
    assert!(matches!(
        miss.error,
        Some(war3::audio::AudioPoolError::Missing(_))
    ));
    // PeasantDeath（边界①：档内全路径直查形——audio_pool 族契约）真档解码锚。
    let mut death_req = req();
    death_req.name = "Units\\Human\\Peasant\\PeasantDeath.wav".to_string();
    let death = dir.play_unit_sound_pooled(&mut pool, &mut flow, &death_req);
    assert!(death.played(), "PeasantDeath 池装载+受理");
    // 后端序：变体 1→变体 2→变体 1（显式）→Ready→Death。
    let names: Vec<&str> = dir
        .backend
        .calls
        .iter()
        .filter_map(|c| match c {
            war3::audio::BackendCall::Play(r, _) => Some(r.name.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(
        names,
        vec![
            "Units\\Human\\Peasant\\PeasantWhat1.wav",
            "Units\\Human\\Peasant\\PeasantWhat2.wav",
            "Units\\Human\\Peasant\\PeasantWhat1.wav",
            "Units\\Human\\Peasant\\PeasantReady1.wav",
            "Units\\Human\\Peasant\\PeasantDeath.wav",
        ]
    );
}
