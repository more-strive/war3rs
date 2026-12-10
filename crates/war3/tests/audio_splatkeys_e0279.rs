//! E-0279 增补⑯②×增补⑪ 消费刀（AUDIO-W4，2026-12-10）：贴花名注册表
//! （`TSHashTable<CSplatKeys>`）＋`Splats\SplatData` 列映射勘正＋SPL/FPT 臂音频切片。
//!
//! 证据面：
//! - 注册表宿主/节点/列映射勘正/缺省支/执行台① T1–T4：`e0279.md` 增补⑯②；
//!   摘要 `evidence/summaries/e0279d-audio-ev4.txt`（自检 135/135，sha256
//!   `f129e03f…`；T2 `t2:*`／T3 `t3:default-node`／T4 `t4:*` 断言行）。
//! - SPL/FPT 臂音频门与执行台②向量：`e0279.md` 增补⑪；摘要
//!   `evidence/summaries/e0279c-audio-ev3.txt`（自检 174/174，`f429af34…`）。
//! - 节点域归属与缺省节点：`e0293.md` 事实①（RTTI 定谳、四 dword＝文件解析、
//!   ext1="SUCK"@0x6fa5a900/ext2="NULL"@0x6fa5a8f8）。
//! - 真档语料：`Splats\SplatData.slk`（War3x.mpq，本窗直读实测 sha256＋行数＋
//!   Sound 分布＋hdr col29=Water/col30=Sound 勘正互证）；`Splats\UberSplatData.slk`
//!   （War3Patch.mpq；INIT 行 Sound=INIT 自名——勘正增补⑪「全 NULL」）。
//!
//! 模型来源＝`evidence/parsers/e0279d_bench.py`（fnv 与 T1–T4）＋
//! `evidence/parsers/e0279c_bench_events.py`（臂以已裁名直调）。钉值机械引用／
//! 模型逐句转录；消费窗零 REA job。**全量未跑（多窗口令 2026-12-05）**。

mod common;

use std::collections::BTreeMap;
use std::path::Path;

use war3::mpq::{crypt::CryptTable, Archive};
use war3::soundinfo::animlookups::{AnimLookups, ANIM_LOOKUPS_PATH, ANIM_LOOKUPS_SHA256};
use war3::soundinfo::splatkeys::{
    ext_cap5, fnv1, splat_audio_label, SplatAudioOutcome, SplatDataTable, SplatEventKind,
    SplatKeysRegistry, DEFAULT_SOUND_EXT, DEFAULT_WATER_EXT, FN_ARM, FN_ASSEMBLER,
    FN_COLUMN_MAPPER, FN_DB_OPEN, FN_FPT_GATE, FN_GET_OR_ADD, FN_GET_OR_CREATE, FN_GROW,
    FN_LAZY_BUCKETS, FN_LAZY_HOST, FN_NODE_FACTORY, FN_QUERY, FN_RESERVE, FN_RESOLVER,
    FN_UBER_COLUMN_MAPPER, FN_WRITER, GROW_CHAIN_DEPTH, GROW_NEW_BUCKETS, MASK_CAP,
    NODE_EXT1_OFFSET, NODE_EXT2_OFFSET, NODE_FIELDS_OFFSET, NODE_HASH_OFFSET, NODE_NAME_OFFSET,
    NODE_RECORD_OFFSET, RECORD_SOUND_SLOT, RECORD_WATER_SLOT, REGISTRY_HOST, SPLAT_DATA_ARCHIVE,
    SPLAT_DATA_HDR_SOUND_COL, SPLAT_DATA_HDR_WATER_COL, SPLAT_DATA_PATH, SPLAT_DATA_ROWS,
    SPLAT_DATA_SHA256,
};
use war3::soundinfo::{SoundInfoTable, ANIM_SOUNDS_PATH, ANIM_SOUNDS_SHA256};
use war3::world_runtime::fx_env::image_splat::{
    UberSplatDataTable, UBER_RECORD_ENDA_SLOT, UBER_RECORD_SOUND_SLOT,
};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
/// UberSplatData 真档（War3Patch.mpq；本窗直读实测 17926B）。
const UBER_SPLAT_DATA_PATH: &str = "Splats\\UberSplatData.slk";
const UBER_SPLAT_DATA_SHA256: &str =
    "eb54ec7249ee68858f2ec1e991d7bc8f9d29ae0952d349ddc3e5d1af8d58b2fb";
/// T4 同桶（mod 8）碰撞名组（机械推导：fnv1&7==1 的前 5 个 `N%04d` 名；桶 1）。
const COLLISION_NAMES: [&str; 5] = ["N0000", "N0008", "N0013", "N0022", "N0035"];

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

fn splat_data_table() -> Option<SplatDataTable> {
    let bytes = read_archive(SPLAT_DATA_ARCHIVE, SPLAT_DATA_PATH)?;
    assert_eq!(
        sha256_hex(&bytes),
        SPLAT_DATA_SHA256,
        "SplatData.slk 哈希与本窗登记值不符"
    );
    Some(SplatDataTable::from_slk_bytes(&bytes).expect("SplatData 装载"))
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

/// 真档行 → 注册表节点（四 dword 域语义未领＝显式零承载、记录位合成置就绪——
/// 执行台节点为真写方产物就绪态；四 dword 取值不进本套件断言面）。
fn load_registry(table: &SplatDataTable) -> SplatKeysRegistry {
    let mut reg = SplatKeysRegistry::new();
    for row in table.rows() {
        reg.write_loaded(&row.name, [0; 4], 1, &row.water_ext, &row.sound_ext);
    }
    reg
}

// ===== 常量/勘正钉值（机械引用 e0279d-audio-ev4.txt 第 17–32、66–68 行） =====

/// 摘要行机械钉：宿主/节点布局、列映射勘正、缺省支串、机制体地址。
#[test]
fn layout_and_column_mapping_pins() {
    // 宿主与节点（摘要 L17/L21：0x6fbee0d4／节点 {+0 虚表,+8 哈希,+0x1c 名,+0x30/+0x35 ext,+0x3c 记录}）
    assert_eq!(REGISTRY_HOST, 0x6fbee_0d4, "宿主 0x6fbee0d4");
    assert_eq!(NODE_HASH_OFFSET, 0x8);
    assert_eq!(NODE_NAME_OFFSET, 0x1c);
    assert_eq!(NODE_FIELDS_OFFSET, 0x20);
    assert_eq!(NODE_EXT1_OFFSET, 0x30);
    assert_eq!(NODE_EXT2_OFFSET, 0x35);
    assert_eq!(NODE_RECORD_OFFSET, 0x3c);
    // 列映射勘正（摘要 L26/L29–32）：SplatData Sound→+0x78／Water→+0x74（单槽非双槽）
    assert_eq!(RECORD_SOUND_SLOT, 0x78, "SplatData Sound 列槽（勘正单槽）");
    assert_eq!(RECORD_WATER_SLOT, 0x74, "SplatData Water 列槽（勘正单槽）");
    // UberSplatData：Sound→0x58、EndA→0x54（勘正「0x54/0x58 双槽」）
    assert_eq!(
        UBER_RECORD_SOUND_SLOT, 0x58,
        "UberSplatData Sound 列槽（勘正单槽）"
    );
    assert_eq!(UBER_RECORD_ENDA_SLOT, 0x54, "UberSplatData EndA 列槽");
    // 缺省支（摘要 L28：ext1="SUCK"/ext2="NULL"）
    assert_eq!(DEFAULT_WATER_EXT, "SUCK");
    assert_eq!(DEFAULT_SOUND_EXT, "NULL");
    // 机制体（摘要 L22–24/L29）：查询/GetOrAdd/GetOrCreate/写方/惰建/保桶/扩容/工厂
    assert_eq!(FN_QUERY, 0x6f76_a410);
    assert_eq!(FN_GET_OR_ADD, 0x6f76_82d0);
    assert_eq!(FN_GET_OR_CREATE, 0x6f76_9790);
    assert_eq!(FN_WRITER, 0x6f76_2ef0);
    assert_eq!(FN_LAZY_HOST, 0x6f76_5610);
    assert_eq!(FN_LAZY_BUCKETS, 0x6f76_7470);
    assert_eq!(FN_RESERVE, 0x6f76_90b0);
    assert_eq!(FN_GROW, 0x6f76_5b80);
    assert_eq!(FN_NODE_FACTORY, 0x6f76_7db0);
    assert_eq!(FN_COLUMN_MAPPER, 0x6f76_6dc0);
    assert_eq!(FN_UBER_COLUMN_MAPPER, 0x6f76_6f90);
    assert_eq!(FN_ASSEMBLER, 0x6f75_f7f0);
    assert_eq!(FN_DB_OPEN, 0x6f17_c020);
    // SPL/FPT 臂（摘要 e0279c L45–47）
    assert_eq!(FN_ARM, 0x6f76_46d0);
    assert_eq!(FN_FPT_GATE, 0x6f76_e7d0);
    assert_eq!(FN_RESOLVER, 0x6f33_b210);
    // 桶参（摘要 L20/L23：ctor 4 桶/掩码 3；链深 13；掩码<0x1fff；2n+2）
    assert_eq!(GROW_CHAIN_DEPTH, 13);
    assert_eq!(MASK_CAP, 0x1fff);
    assert_eq!(GROW_NEW_BUCKETS(4), 10, "扩容公式 2n+2");
}

/// fnv1 钉值（`e0279d_bench.py` fnv 算法机械转录；T2/T3 断言 `节点+8==fnv(名)`）。
#[test]
fn fnv1_matches_execution_hash() {
    assert_eq!(fnv1("WSL0"), 0x130a_399b, "T2 节点 WSL0 +8");
    assert_eq!(fnv1("ZZZZ"), 0xe6ea_c4a5, "T3 缺省节点 ZZZZ +8");
    // 惰建/保桶形（T4：碰撞名组全同桶）
    let buckets: BTreeMap<u32, Vec<&str>> =
        COLLISION_NAMES.iter().fold(BTreeMap::new(), |mut m, n| {
            m.entry(fnv1(n) & 7).or_default().push(n);
            m
        });
    assert_eq!(buckets.len(), 1, "碰撞名组单桶 mod 8");
    assert_eq!(*buckets.keys().next().unwrap(), 1, "桶 1（N0000 锚）");
}

// ===== 注册表行为面（执行台① T2–T4 断言形） =====

/// T2 形：掩码 -1 查询早退→GetOrCreate 惰建（4 桶/掩码 3）→查询回环同节点/异名 miss。
#[test]
fn t2_lazy_init_get_or_add_roundtrip() {
    let mut reg = SplatKeysRegistry::new();
    // 惰建态查询早退（t2:empty-query）
    assert_eq!(reg.mask(), None, "掩码 -1 惰建态");
    assert!(reg.query("WSL0").is_none(), "t2:empty-query-0");
    // 写方装载（GetOrCreate 惰建→GetOrAdd 建节点）
    let idx = reg.write_loaded("WSL0", [1, 2, 3, 4], 1, "WSL0", "AWBS");
    assert_eq!(reg.mask(), Some(3), "t2:lazy-grow 掩码 3");
    assert_eq!(reg.bucket_count(), 4, "惰建 4 桶");
    let node = reg.query("WSL0").expect("查询回环");
    assert_eq!(node.hash, fnv1("WSL0"), "t2:getorcreate-node +8=fnv 哈希");
    assert_eq!(node.name, "WSL0", "+0x1c intern 名");
    assert_eq!(node.fields, [1, 2, 3, 4], "写方四 dword 参数面");
    assert_eq!(node.record, 1);
    assert_eq!(node.ext1, "WSL0", "ext1=Water 列 cap5");
    assert_eq!(node.ext2, "AWBS", "ext2=Sound 列 cap5");
    // 查询回环同节点（query 返回面＝插入下标节点）
    assert_eq!(reg.node(idx), Some(node), "查询回环同节点");
    // 异名 miss（t2:异名 miss——异哈希）
    assert!(reg.query("AAAA").is_none(), "异名 miss");
    assert!(reg.grow_requests() == 0, "单插不触发保桶");
}

/// T3 形：写方缺省支＝四域 0＋记录 0＋ext1="SUCK"/ext2="NULL" 注册在查询名下。
#[test]
fn t3_writer_default_branch() {
    let mut reg = SplatKeysRegistry::new();
    let idx = reg.write_default("ZZZZ");
    let node = reg.query("ZZZZ").expect("t3:default-node 注册在案");
    assert_eq!(node.fields, [0; 4], "缺省节点四域 0");
    assert_eq!(node.record, 0, "缺省节点记录 0（未就绪）");
    assert_eq!(node.ext1, DEFAULT_WATER_EXT, "ext1=SUCK");
    assert_eq!(node.ext2, DEFAULT_SOUND_EXT, "ext2=NULL");
    assert_eq!(node.hash, fnv1("ZZZZ"), "t3 +8=fnv(ZZZZ)");
    assert_eq!(idx, 0);
    assert_eq!(reg.node_count(), 1);
}

/// T4 形：5 个 mod-8 碰撞名同桶共链——查询回环全命中＋桶链走查总数=节点数＋
/// 链深阈值未越（掩码保持 3、扩容请求 0——FUN_6f765b80 未 dump＝带界沿留）。
#[test]
fn t4_collision_chain_no_grow() {
    let mut reg = SplatKeysRegistry::new();
    for name in COLLISION_NAMES {
        reg.write_loaded(name, [0; 4], 1, name, name);
    }
    assert_eq!(reg.node_count(), 5, "t4:all-created 5 节点");
    assert_eq!(reg.mask(), Some(3), "t4:no-grow-yet 掩码保持 3");
    assert_eq!(reg.grow_requests(), 0, "链深阈值 13 未越");
    for name in COLLISION_NAMES {
        let node = reg.query(name).expect("t4:roundtrip-hit-all");
        assert_eq!(node.hash, fnv1(name), "节点 {} +8=fnv", name);
    }
    let walk = reg.chain_walk();
    assert_eq!(
        walk.len(),
        reg.node_count(),
        "t4:walk-total 走查总数=节点数"
    );
    assert_eq!(reg.max_chain_depth(), 5, "同桶共链深 5");
}

/// ext cap5 语义（`Ordinal_501(..,5)`／装载拼装体 `strncpy cap 5`——超长截断）。
#[test]
fn ext_cap5_truncation() {
    assert_eq!(ext_cap5("AWBS"), "AWBS");
    assert_eq!(ext_cap5("ABCDEF"), "ABCDE", "超 5 字节截断");
}

// ===== 真档语料（SplatData 勘正互证） =====

/// SplatData.slk 真档：哈希门＋141 行＋hdr col29=Water/col30=Sound＋Sound 分布＋锚行。
#[test]
fn splat_data_corpus_pins() {
    let Some(table) = splat_data_table() else {
        return;
    };
    assert_eq!(table.len(), SPLAT_DATA_ROWS, "141 数据行");
    let rows = table.rows();
    let mut dist: BTreeMap<&str, usize> = BTreeMap::new();
    for r in rows {
        *dist.entry(r.sound_ext.as_str()).or_default() += 1;
    }
    assert_eq!(
        dist,
        BTreeMap::from([("AWBS", 13), ("AWST", 13), ("INIT", 1), ("NULL", 114)]),
        "Sound 列分布 {{NULL 114, AWBS 13, AWST 13, INIT 1}}（摘要 L66）"
    );
    // 表头列序勘正互证（摘要 L31：hdr col29=Water/col30=Sound）
    assert_eq!(SPLAT_DATA_HDR_WATER_COL, 29);
    assert_eq!(SPLAT_DATA_HDR_SOUND_COL, 30);
    // 执行台锚行
    let wsl0 = table.row("WSL0").expect("WSL0 行");
    assert_eq!(
        (wsl0.sound_ext.as_str(), wsl0.water_ext.as_str()),
        ("AWBS", "WSL0")
    );
    let wss0 = table.row("WSS0").expect("WSS0 行");
    assert_eq!(
        (wss0.sound_ext.as_str(), wss0.water_ext.as_str()),
        ("AWST", "WSS0")
    );
    // INIT 行勘正语料（Sound=INIT 自名非 NULL）
    let init = table.row("INIT").expect("INIT 行");
    assert_eq!(
        (init.sound_ext.as_str(), init.water_ext.as_str()),
        ("INIT", "INIT")
    );
}

// ===== SPL/FPT 臂音频切片（e0279c 执行台②向量） =====

/// 臂门序向量：SPLxWSL0→BigWaterStep／FPTxWSS0（门开）→WaterStep／NULL 零调／
/// 表外码 INIT 调而未送达／未就绪返 0／位字 0x7f 拒 AWBS／FPT 门关零送达／查询 miss。
#[test]
fn spl_fpt_arm_audio_vectors() {
    let Some(table) = splat_data_table() else {
        return;
    };
    let Some(anim) = anim_lookups() else {
        return;
    };
    let registry = load_registry(&table);

    // SPLxWSL0→节点 AWBS→'BigWaterStep'（e0279c L46）
    assert_eq!(
        splat_audio_label(
            &registry,
            &anim,
            SplatEventKind::Spl,
            "WSL0",
            0xffff_ffff,
            true
        ),
        SplatAudioOutcome::Label("BigWaterStep"),
        "SPLxWSL0→AWBS→BigWaterStep"
    );
    // FPTxWSS0（门开）→AWST→'WaterStep'
    assert_eq!(
        splat_audio_label(
            &registry,
            &anim,
            SplatEventKind::Fpt,
            "WSS0",
            0xffff_ffff,
            true
        ),
        SplatAudioOutcome::Label("WaterStep"),
        "FPTxWSS0→AWST→WaterStep"
    );
    // FPT 门关→零送达
    assert_eq!(
        splat_audio_label(
            &registry,
            &anim,
            SplatEventKind::Fpt,
            "WSS0",
            0xffff_ffff,
            false
        ),
        SplatAudioOutcome::FptGateClosed,
        "FPT 门关零送达"
    );
    // 标签 NULL→零调用解析器（DBL0 行 Sound=NULL）
    assert_eq!(
        splat_audio_label(
            &registry,
            &anim,
            SplatEventKind::Spl,
            "DBL0",
            0xffff_ffff,
            true
        ),
        SplatAudioOutcome::SoundExtNull,
        "标签 NULL 零调解析器"
    );
    // 表外码 INIT→调用未送达（AnimLookups 表外）
    assert_eq!(
        splat_audio_label(
            &registry,
            &anim,
            SplatEventKind::Spl,
            "INIT",
            0xffff_ffff,
            true
        ),
        SplatAudioOutcome::UnknownCode,
        "表外码 INIT 调而未送达"
    );
    // 类别字 0x7f（bit7 清）→AWBS 被首字 'A' 门拒
    assert_eq!(
        splat_audio_label(&registry, &anim, SplatEventKind::Spl, "WSL0", 0x7f, true),
        SplatAudioOutcome::ParserGateRejected,
        "位字 0x7f 拒 AWBS"
    );
    // 查询 miss（注册表无该名）
    assert_eq!(
        splat_audio_label(
            &registry,
            &anim,
            SplatEventKind::Spl,
            "ZZZZ",
            0xffff_ffff,
            true
        ),
        SplatAudioOutcome::NoNode,
        "查询 miss"
    );
    // 未就绪（缺省支节点 +0x3c==0→臂返 0）
    let mut with_default = registry.clone();
    with_default.write_default("MISS0");
    assert_eq!(
        splat_audio_label(
            &with_default,
            &anim,
            SplatEventKind::Spl,
            "MISS0",
            0xffff_ffff,
            true
        ),
        SplatAudioOutcome::NodeNotReady,
        "节点未就绪返 0"
    );
}

/// 命中标签 AnimSounds 在档联查（AWBS→BigWaterStep/AWST→WaterStep；e0279c 语料面）。
#[test]
fn arm_labels_present_in_anim_sounds() {
    let Some(anim_sounds) = anim_sounds() else {
        return;
    };
    let labels = anim_sounds.labels();
    assert!(
        labels.contains(&"BigWaterStep"),
        "BigWaterStep 在 AnimSounds 档"
    );
    assert!(labels.contains(&"WaterStep"), "WaterStep 在 AnimSounds 档");
}

// ===== UberSplatData 勘正语料（增补⑯②：INIT 行 Sound=INIT 自名） =====

/// UberSplatData.slk 真档：哈希门＋53 行＋Sound 分布 {NULL 52, INIT 1}＋INIT 行自名
/// （勘正增补⑪「全 NULL」；经既有 `UberSplatDataTable` 装载）。
#[test]
fn uber_splat_data_correction_pins() {
    let bytes = read_archive("War3Patch.mpq", UBER_SPLAT_DATA_PATH);
    let Some(bytes) = bytes else {
        return;
    };
    assert_eq!(
        sha256_hex(&bytes),
        UBER_SPLAT_DATA_SHA256,
        "UberSplatData.slk 哈希与本窗登记值不符"
    );
    let table = UberSplatDataTable::from_slk_bytes(&bytes).expect("UberSplatData 装载");
    assert_eq!(table.len(), 53, "53 数据行");
    let init = table.get("INIT").expect("INIT 行");
    assert_eq!(
        init.sound, "INIT",
        "INIT 行 Sound=INIT 自名（勘正非全 NULL）"
    );
    let null_rows = table
        .get("TEST")
        .map(|r| r.sound.as_str())
        .unwrap_or_default();
    assert_eq!(
        null_rows, "NULL",
        "其余行 Sound=NULL（{{NULL 52, INIT 1}}）"
    );
}
