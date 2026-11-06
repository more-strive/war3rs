//! 真语料锁：`UnitAckSounds.slk` 声音表 + **表里引用的每个文件都真能读出来**。
//!
//! A3a 的数据面没有回归锁就只是一段解析代码——表在 MPQ 里被换/被裁、文件名
//! 笔误、素材缺席，全都没人说话。本文件把三件事钉住：
//!
//! 1. **表本身**：四档级联取到的有效版（War3Patch，1 155 行）的行数、基名数、
//!    六种事件后缀分布、唯一一条不归属行——任何一项漂移都点名；
//! 2. **文件真在**：3 150 条引用逐条 `Archive::read`（**不能用 listfile 判断**：
//!    实测 listfile 不全，`HeroTinker`/`LavaSpawn` 等按哈希读得出但 listfile
//!    里没有，按 listfile 统计会误报 108 条「缺失」）；
//! 3. **真能播**：读出来的 `.wav` 全部过一遍 [`w3audio::wav::parse`]。
//!
//! 依据 `testdata/WarcraftIIIFrozenThrone`（不入库）；缺失即跳过。
//!
//! # 实测（2026-11-06 二换语料重锚，四档级联；首锚数字见 AUDIO.md §4.7）
//!
//! 3 150 条引用 = 3 148 有效 + 2 条笔误 token；有效里 **3 115 可读**、
//! **33 真缺席**（9 个目录，见 [`KNOWN_ABSENT`]）、**0 条读出错**
//! （首锚的 `GhoulWarcry1` 末扇区坏已随纯净版二换痊愈——白名单留空）。
//! 缺席形态很整齐：要么整组语音不在包内（`HeroRanger` 战役游侠 22 条全缺），
//! 要么单点零散（建筑环境音、`DreadLordMorphed*` 变身形态、`IceTrollPissed5`
//! 等）——**不是解析问题**，同目录其它条目照样读得出。

use std::collections::BTreeMap;
use std::path::Path;

use w3audio::sound_table::{split_name, SoundEvent, SoundTable, SLK_PATH};
use w3mpq::{Archive, MpqError};

const GAME: &str = "../../testdata/WarcraftIIIFrozenThrone";
/// 游戏加载序（后开者覆盖）——表取**最后**读到的那个版本
const ARCHIVES: [&str; 4] = ["war3.mpq", "war3x.mpq", "War3xLocal.mpq", "War3Patch.mpq"];

/// 语料里确实读不出的声音目录（按目录聚合计数，`(目录, 条数)`）
///
/// 合计 33 条。全部是素材没随包，不是解析器读不出：同目录同前缀的别的条目
/// 照样命中。形态两类——整组缺席（`HeroRanger` 22 条全缺，战役游侠）与单点
/// 零散（建筑环境音 4 条、`DreadLordMorphed*` 变身形态 4 条等）。
const KNOWN_ABSENT: [(&str, usize); 9] = [
    ("Units\\Human\\HeroRanger\\", 22),
    ("Units\\Undead\\HeroDreadLord\\", 4),
    ("Buildings\\Orc\\OrcLumbermill\\", 1),
    ("Buildings\\Orc\\PigFarm\\", 1),
    ("Buildings\\Other\\DraeneiHut0\\", 1),
    ("Buildings\\Other\\SacrificialAltar\\", 1),
    ("Units\\Creeps\\IceTroll\\", 1),
    ("Units\\NightElf\\HeroMoonPriestess\\", 1),
    ("Units\\Orc\\HeroShadowHunter\\", 1),
];

/// 能查到块但**读不出来**的条目（二换语料重锚后为空——首锚唯一成员
/// `GhoulWarcry1.wav` 坏尾已愈；机制保留，与 `wav_corpus.rs` 同步）
const KNOWN_UNREADABLE: [&str; 0] = [];

/// 数据笔误白名单：`(行名, 非法 token)`——`FrostwyrmPissed5,wav` 逗号当点
const KNOWN_MALFORMED: [(&str, &str); 2] = [
    ("FrostWyrmPissed", "FrostwyrmPissed5"),
    ("FrostWyrmPissed", "wav"),
];

fn open_cascade() -> Vec<(String, Archive)> {
    let mut out = Vec::new();
    for arc_name in ARCHIVES {
        let path = format!("{GAME}/{arc_name}");
        if !Path::new(&path).is_file() {
            continue;
        }
        let arc = Archive::open(&path).unwrap_or_else(|e| panic!("{arc_name} 打不开: {e}"));
        out.push((arc_name.to_string(), arc));
    }
    out
}

/// 级联里最后一份成功读到的 SLK（= 游戏实际加载的那份）
fn load_effective_slk(arcs: &[(String, Archive)]) -> Option<(String, Vec<u8>)> {
    let mut found: Option<(String, Vec<u8>)> = None;
    for (name, arc) in arcs {
        if let Ok(data) = arc.read(SLK_PATH) {
            found = Some((name.clone(), data));
        }
    }
    found
}

fn base_name(path: &str) -> &str {
    path.rsplit('\\').next().unwrap_or(path)
}

#[test]
fn sound_table_matches_corpus_shape() {
    if !Path::new(GAME).is_dir() {
        eprintln!("跳过：语料目录 {GAME} 不在场");
        return;
    }
    let arcs = open_cascade();
    let (from, data) = load_effective_slk(&arcs).expect("四档里都读不到声音表");
    let table = SoundTable::from_slk(&data).expect("声音表解析失败");

    let mut hist: BTreeMap<&'static str, usize> = BTreeMap::new();
    for entry in table.iter() {
        if let Some(event) = entry.event() {
            *hist.entry(event.suffix()).or_default() += 1;
        }
    }
    let unclassified: Vec<&str> = table
        .unclassified()
        .iter()
        .map(|e| e.name.as_str())
        .collect();
    eprintln!(
        "声音表取自 {from}：{} 行 / {} 基名 / {} 文件引用；后缀分布 {:?}；不归属 {:?}",
        table.len(),
        table.bases().len(),
        table.total_files(),
        hist,
        unclassified
    );

    assert_eq!(
        table.len(),
        1155,
        "声音表行数漂移（有效版应为 War3Patch 1 155 行）"
    );
    assert_eq!(table.bases().len(), 303, "基名数漂移");
    assert_eq!(table.total_files(), 3150, "文件引用总数漂移");
    assert_eq!(
        hist,
        [
            ("Pissed", 155),
            ("Ready", 166),
            ("Warcry", 135),
            ("What", 302),
            ("Yes", 204),
            ("YesAttack", 192),
        ]
        .into_iter()
        .collect::<BTreeMap<_, _>>()
    );
    // 唯一不归属行：绵羊环境音（不是某单位的某个事件）
    assert_eq!(unclassified, vec!["SheepRandomSounds"]);
    // 语料无 Death 后缀——单位死亡声走 AnimSounds/UnitCombatSounds，别在这里找
    assert!(
        SoundEvent::from_suffix("Death").is_none(),
        "Death 不该被当成事件后缀"
    );
    // 旗标面：WANT3D 满覆盖，NODUPEUSERNAMES 绝大多数
    let want3d = table.iter().filter(|e| e.is_3d()).count();
    let no_dupe = table
        .iter()
        .filter(|e| e.flags_text.contains("NODUPEUSERNAMES"))
        .count();
    eprintln!(
        "WANT3D 条目 {want3d} / {}；带 NODUPEUSERNAMES {no_dupe}",
        table.len()
    );
    assert_eq!(
        want3d,
        table.len(),
        "WANT3D 该满覆盖（语料实测 1 155/1 155）"
    );
    assert!(no_dupe > 1000, "NODUPEUSERNAMES 覆盖骤降：{no_dupe}");
}

#[test]
fn every_sound_file_is_readable_and_parsable() {
    if !Path::new(GAME).is_dir() {
        eprintln!("跳过：语料目录 {GAME} 不在场");
        return;
    }
    let arcs = open_cascade();
    let (_, data) = load_effective_slk(&arcs).expect("四档里都读不到声音表");
    let table = SoundTable::from_slk(&data).expect("声音表解析失败");

    let (mut tried, mut readable, mut parsed) = (0usize, 0usize, 0usize);
    let mut absent: BTreeMap<String, (usize, String)> = BTreeMap::new();
    let mut unreadable: Vec<(String, String)> = Vec::new();
    let mut malformed: Vec<(String, String)> = Vec::new();
    let mut unparsable: Vec<String> = Vec::new();

    for entry in table.iter() {
        for token in &entry.files {
            // 笔误 token 单独记档，不拿去查档（否则必然「缺失」，污染真缺席统计）
            if entry.malformed_files().any(|bad| bad == token) {
                malformed.push((entry.name.clone(), token.clone()));
                continue;
            }
            let path = entry.file_path(token);
            tried += 1;
            // 倒序找：级联里最后开的归档优先（与游戏加载序一致）。
            // 区分「真没有这个文件」（NotFound → 继续找下一档）与「文件在但
            // 读不出」（其它错误 → 记档，不再往下找）。
            let mut absent_here = true;
            for (_, arc) in arcs.iter().rev() {
                match arc.read(&path) {
                    Ok(bytes) => {
                        absent_here = false;
                        readable += 1;
                        // 表里引用的 .wav 必须能被容器走读（尾部填充已是常态，
                        // 见 wav_corpus.rs；这里失败说明引用了非 wav 素材）
                        if token.to_ascii_lowercase().ends_with(".wav") {
                            match w3audio::wav::parse(&bytes) {
                                Ok(_) => parsed += 1,
                                Err(e) => unparsable.push(format!("{path}: {e}")),
                            }
                        }
                        break;
                    }
                    Err(MpqError::NotFound(_)) => continue,
                    Err(e) => {
                        absent_here = false;
                        unreadable.push((path.clone(), e.to_string()));
                        break;
                    }
                }
            }
            if absent_here {
                let slot = absent
                    .entry(entry.directory_base.clone())
                    .or_insert((0, path.clone()));
                slot.0 += 1;
            }
        }
    }

    let absent_total: usize = absent.values().map(|(n, _)| n).sum();
    eprintln!(
        "文件引用 {tried} 条（另有笔误 token {}）：可读 {readable}，真缺席 {absent_total}，\
         读出错 {}，其中 wav 走读成功 {parsed}",
        malformed.len(),
        unreadable.len()
    );
    for (dir, (count, sample)) in &absent {
        eprintln!("  缺席 {dir} × {count}（例：{sample}）");
    }

    assert_eq!(tried + malformed.len(), 3150, "引用总数漂移");
    // 笔误白名单：恰好这两条，一条不多
    assert_eq!(
        malformed,
        KNOWN_MALFORMED
            .iter()
            .map(|(n, t)| (n.to_string(), t.to_string()))
            .collect::<Vec<_>>(),
        "声音表出现新的文件名笔误（白名单外）"
    );
    // 真缺席：目录+条数必须与白名单逐项相同（多一个目录/条数变化都失败）
    let observed: Vec<(String, usize)> = absent
        .iter()
        .map(|(dir, (count, _))| (dir.clone(), *count))
        .collect();
    let mut expected: Vec<(String, usize)> = KNOWN_ABSENT
        .iter()
        .map(|(dir, count)| ((*dir).to_string(), *count))
        .collect();
    // 观测面来自 BTreeMap（按目录名升序），白名单按「缺席规模」排——比对前对齐
    expected.sort();
    assert_eq!(observed, expected, "缺席目录与白名单不符（素材/表被换？）");
    assert_eq!(absent_total, 33, "缺席总数漂移");
    // 读出错：只允许素材坏尾那一条
    let bad: Vec<&str> = unreadable
        .iter()
        .map(|(p, _)| base_name(p))
        .filter(|n| !KNOWN_UNREADABLE.iter().any(|k| k.eq_ignore_ascii_case(n)))
        .collect();
    assert!(
        bad.is_empty(),
        "白名单外的读取失败 {} 条：{:?}",
        bad.len(),
        unreadable
            .iter()
            .take(5)
            .map(|(p, e)| format!("{p}: {e}"))
            .collect::<Vec<_>>()
    );
    assert_eq!(unreadable.len(), KNOWN_UNREADABLE.len(), "读取失败条数漂移");
    assert!(
        unparsable.is_empty(),
        "表内引用但走读失败的 wav {} 条（前 10）：\n{}",
        unparsable.len(),
        unparsable
            .iter()
            .take(10)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    );
    assert_eq!(readable, 3115, "可读文件数漂移（二换语料锚）");
    assert_eq!(parsed, 3115, "可走读 wav 数漂移（应与可读数相同）");
}

/// A5 空间三列（MinDistance/MaxDistance/DistanceCutoff）的分布锁——
/// 衰减曲线的参数面：语料被换/表被裁时分布漂移即知。
#[test]
fn spatial_columns_distribution_lock() {
    if !Path::new(GAME).is_dir() {
        eprintln!("跳过：语料目录 {GAME} 不在场");
        return;
    }
    let arcs = open_cascade();
    let (_, data) = load_effective_slk(&arcs).expect("四档里都读不到声音表");
    let table = SoundTable::from_slk(&data).expect("声音表解析失败");

    let histo = |get: &dyn Fn(&w3audio::sound_table::SoundEntry) -> f64| -> Vec<(i64, usize)> {
        let mut m = BTreeMap::new();
        for e in table.iter() {
            *m.entry(get(e) as i64).or_insert(0usize) += 1;
        }
        m.into_iter().collect()
    };
    // 首跑实测（2026-11-07）：三列全表同值——Min=3000 / Max=10000 /
    // Cutoff=100000（1155 行无一例外）。语义：3000 世界单位内全音量
    // （约一屏）、3000..10000 线性滚降、100000 截断形同虚设（地图跨度
    // 16384 永达不到）——原版事件声的模板值口径，A5 衰减曲线照此消费。
    assert_eq!(
        histo(&|e| e.min_distance),
        vec![(3000, 1155)],
        "MinDistance 分布漂移"
    );
    assert_eq!(
        histo(&|e| e.max_distance),
        vec![(10000, 1155)],
        "MaxDistance 分布漂移"
    );
    assert_eq!(
        histo(&|e| e.distance_cutoff),
        vec![(100000, 1155)],
        "DistanceCutoff 分布漂移"
    );
    assert_eq!(table.len(), 1155, "总行数漂移（A3a 锚）");
}

/// 事件接线的正门：举个真单位走一遍「事件 → 行名 → 文件」。
///
/// 用 Footman（步兵）——最经典的人类单位，六个事件齐、文件全在包里。
#[test]
fn footman_events_resolve_to_real_files() {
    if !Path::new(GAME).is_dir() {
        eprintln!("跳过：语料目录 {GAME} 不在场");
        return;
    }
    let arcs = open_cascade();
    let (_, data) = load_effective_slk(&arcs).expect("四档里都读不到声音表");
    let table = SoundTable::from_slk(&data).expect("声音表解析失败");

    let events = table.events("Footman");
    eprintln!(
        "Footman 事件：{:?}",
        events
            .iter()
            .map(|(e, entry)| (e.suffix(), entry.files.len()))
            .collect::<Vec<_>>()
    );
    let suffixes: Vec<&str> = events.iter().map(|(e, _)| e.suffix()).collect();
    assert_eq!(
        suffixes,
        vec!["What", "Yes", "YesAttack", "Ready", "Pissed", "Warcry"],
        "Footman 的六个事件不齐"
    );
    for (event, entry) in &events {
        let (base, parsed_event) = split_name(&entry.name);
        assert_eq!((base, parsed_event), ("Footman", Some(*event)));
        assert!(!entry.files.is_empty(), "{} 没有文件名", entry.name);
        // 每个事件至少第一条文件真能读出来（全量可读性由上一条测试兜底）
        let first = entry.file_path(&entry.files[0]);
        assert!(
            arcs.iter().rev().any(|(_, arc)| arc.read(&first).is_ok()),
            "Footman {} 的首选文件读不出：{first}",
            event.suffix()
        );
    }
}
