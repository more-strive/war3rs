//! E-0279 增补⑯②×增补⑰×增补⑪×增补㉑×增补㉒×E-0221 增补 消费刀（AUDIO-W4 2026-12-10＋
//! AUDIO-W5 扩容重分布升级同日＋AUDIO-W11 同名重复向量族消费 2026-12-12＋AUDIO-W12
//! 折叠定谳向量族 W1–W5/SplatData Name 唯一性消费同日＋**AUDIO-W13 折叠对齐落码
//! 同日**＝Storm!590 引擎真值哈希 normalize 前置＋名门 fold 两面 gate 落码，e0279.md
//! 消费注记十四）：贴花名注册表（`TSHashTable<CSplatKeys>`）＋`Splats\SplatData` 列
//! 映射勘正＋SPL/FPT 臂音频切片＋扩容重分布/衰减缓存触发建模向量 v1–v5＋同名重复
//! 向量族 V6–V10＋折叠向量族 W1–W5（对齐后＝引擎读法承载）＋Name 唯一性定谳面＋
//! Storm!590 真值向量族机械锚。
//!
//! 证据面：
//! - 注册表宿主/节点/列映射勘正/缺省支/执行台① T1–T4：`e0279.md` 增补⑯②；
//!   摘要 `evidence/summaries/e0279d-audio-ev4.txt`（自检 135/135，sha256
//!   `f129e03f…`；T2 `t2:*`／T3 `t3:default-node`／T4 `t4:*` 断言行）。
//! - 扩容重分布体 `FUN_6f765b80` 语义定谳＋触发定谳＋勘正候选＋模型向量 v1–v5：
//!   `e0279.md` 增补⑰；摘要 `evidence/summaries/e0279e-audio-ev5.txt`（自检 51/51，
//!   sha256 `0d527aaa…`；**验收向量＝摘要 L11–15，预期值机械摘自摘要不取自实现输出**）。
//! - 同名重复向量族 V6–V10＋甲面三通道机械闭合＝零查找支/查询双门定谳：`e0279.md`
//!   增补㉑；摘要 `evidence/summaries/e0279i-audio-ev9.txt`（自检 60/60，sha256
//!   `711be98e…`；**验收向量＝摘要 L17–21，预期值机械摘自摘要不取自实现输出**；
//!   AUDIO-W11 消费＝get_or_create 删同名命中早退段＋query 名门落码）。
//! - 折叠定谳＋SplatData Name 唯一性＋折叠向量族 W1–W5：`e0279.md` 增补㉒＋消费注记
//!   十三/勘误注记二；摘要 `evidence/summaries/e0279j-audio-ev10.txt`（自检 47/47，
//!   sha256 `9e0f1fec…`；fnv 常数系 bench #590 替身＝勘误注记二）。
//! - **Storm!590 引擎真值哈希位精确转录＋真值向量族（AUDIO-W13 改钉验收向量）**：
//!   `e0221.md` 增补 AUDIO-EV11①②③⑤（normalize 48 指令＋核 195 指令逐指令钉表＋
//!   真字节解释器/寄存器级/公式级三模型 759 向量互证）；摘要
//!   `evidence/summaries/audio-ev11-storm590.txt`（自检 91/91，sha256 `3ef01f14…`；
//!   TRUE/REM 0..24 全臂/截断/替身差面向量＝探针 S5/S6 表机械摘抄，不取自实现输出）。
//!   **勘误正名（消费注记十四）**：既有 fnv 替身模型钉值与引擎真值冲突者按真值向量
//!   族改钉；桶梯/触发/衰减/保序等结构面（哈希函数无关）零改动。
//! - SPL/FPT 臂音频门与执行台②向量：`e0279.md` 增补⑪；摘要
//!   `evidence/summaries/e0279c-audio-ev3.txt`（自检 174/174，`f429af34…`）。
//! - 节点域归属与缺省节点：`e0293.md` 事实①（RTTI 定谳、四 dword＝文件解析、
//!   ext1="SUCK"@0x6fa5a900/ext2="NULL"@0x6fa5a8f8）。
//! - 真档语料：`Splats\SplatData.slk`（War3x.mpq，AUDIO-W4 直读实测 sha256＋行数＋
//!   Sound 分布＋hdr col29=Water/col30=Sound 勘正互证）；`Splats\UberSplatData.slk`
//!   （War3Patch.mpq；INIT 行 Sound=INIT 自名——勘正增补⑪「全 NULL」）。
//!
//! 模型来源＝`evidence/parsers/e0279d_bench.py`（fnv 与 T1–T4）＋
//! `evidence/parsers/e0279c_bench_events.py`（臂以已裁名直调）＋
//! `evidence/parsers/probe_e0279e_audio_ev5.py`（扩容重分布 Sim 模型与 v1–v5 向量构
//! 造式）。钉值机械引用／模型逐句转录；消费窗零 REA job。**全量未跑（多窗口令
//! 2026-12-05）**。

mod common;

use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use war3::mpq::{crypt::CryptTable, Archive};
use war3::soundinfo::animlookups::{AnimLookups, ANIM_LOOKUPS_PATH, ANIM_LOOKUPS_SHA256};
use war3::soundinfo::splatkeys::{
    ext_cap5, fnv1, probe_cache_decay, splat_audio_label, storm590_hash, storm590_normalize,
    FptGate, SplatAudioOutcome, SplatDataTable, SplatEventKind, SplatKeysRegistry,
    DEFAULT_SOUND_EXT, DEFAULT_WATER_EXT, FN_ARM, FN_ASSEMBLER, FN_CAPACITY_GROW, FN_CELL_CLEAR,
    FN_COLUMN_MAPPER, FN_DB_OPEN, FN_FPT_GATE, FN_GET_OR_ADD, FN_GET_OR_CREATE, FN_GROW,
    FN_LAZY_BUCKETS, FN_LAZY_HOST, FN_NODE_FACTORY, FN_QUERY, FN_RESERVE, FN_RESIZE, FN_RESOLVER,
    FN_UBER_COLUMN_MAPPER, FN_WRITER, GET_OR_CREATE_CALL_GET_OR_ADD_SITE,
    GET_OR_CREATE_CALL_ORDINAL590_SITE, GROW_CACHE_THRESHOLD, GROW_NEW_BUCKETS, MASK_CAP,
    NODE_EXT1_OFFSET, NODE_EXT2_OFFSET, NODE_FIELDS_OFFSET, NODE_HASH_OFFSET, NODE_NAME_OFFSET,
    NODE_RECORD_OFFSET, PROBE_CACHE_DECAY, QUERY_HASH_GATE_SITE, QUERY_NAME_GATE_SITE,
    RECORD_SOUND_SLOT, RECORD_WATER_SLOT, REGISTRY_HOST, RESERVE_CAP_GATE, RESERVE_DECAY_STATION,
    RESERVE_GROW_CALL_SITE, RESERVE_THRESHOLD_STATION, SPLAT_DATA_ARCHIVE,
    SPLAT_DATA_HDR_SOUND_COL, SPLAT_DATA_HDR_WATER_COL, SPLAT_DATA_PATH, SPLAT_DATA_ROWS,
    SPLAT_DATA_SHA256, STORM_CORE_GOLDEN, STORM_EXPORT_ORDINAL_BASE, STORM_HASH_CORE,
    STORM_HASH_THUNK, STORM_NAME_THUNK, STORM_NORMALIZE_CAP, STORM_ORDINAL_509, STORM_ORDINAL_590,
    STORM_STRNICMP_IAT,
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
/// fnv1 替身模型同桶（mod 8）名组（机械推导：fnv1&7==1 的前 5 个 `N%04d` 名；桶 1）。
/// **勘正采纳**（增补⑰⑥）：e0279d 登记「T4 5 个 mod-8 碰撞名」勘正候选＝colliding_
/// names(5,8) 实返 `['N0000']` 1 名（N0000..N0007 恰散满 mod-8 八桶，函数返回＝最长
/// 桶列表截断，「5」为实参非返回）——本组 5 名为独立机械推导（fnv1&7==1），数值面
/// 与 1 名实况自洽零冲突。**AUDIO-W13 起 T4 同桶组改由 [`storm590_hash`] 机械推导**
/// （`storm_bucket_names`；真值哈希同桶面）＝本组仅替身钉值测引用（勘误注记二）。
const COLLISION_NAMES: [&str; 5] = ["N0000", "N0008", "N0013", "N0022", "N0035"];

/// 真值哈希同桶名族机械生成（[`bucket_members`] 同式；哈希＝[`storm590_hash`]＝
/// E-0221 增补① 位精确转录，真值向量族锁死＝机械推导合法性底座）。
fn storm_bucket_names(
    prefix: &str,
    width: usize,
    mask: u32,
    target: u32,
    count: usize,
) -> Vec<String> {
    bucket_members(prefix, width, mask, target, count, None)
}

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
    // 扩容伴从体（e0279e 摘要 L9：resize 包装/cell 清空/容量扩真身）
    assert_eq!(FN_RESIZE, 0x6f76_be60, "resize FUN_6f76be60（增补⑰②）");
    assert_eq!(FN_CELL_CLEAR, 0x6f76_cdf0, "cell 清空 FUN_6f76cdf0");
    assert_eq!(FN_CAPACITY_GROW, 0x6f76_ade0, "容量扩 FUN_6f76ade0");
    // SPL/FPT 臂（摘要 e0279c L45–47）
    assert_eq!(FN_ARM, 0x6f76_46d0);
    assert_eq!(FN_FPT_GATE, 0x6f76_e7d0);
    assert_eq!(FN_RESOLVER, 0x6f33_b210);
    // 桶参（摘要 L20/L23：ctor 4 桶/掩码 3；e0279e L8 触发站族）
    assert_eq!(
        GROW_CACHE_THRESHOLD, 13,
        "衰减累积阈 13（>13 触发，勘正⑰③）"
    );
    assert_eq!(PROBE_CACHE_DECAY, 3, "衰减步长 −3（≤3→0）");
    assert_eq!(MASK_CAP, 0x1fff);
    // 扩容实参＝mask×2+2＝新桶数（摘要 L8 LEA EAX,[EDI*2+2]、L11 grow_log[0]=8；
    // 勘正旧读「2n+2 之 n=桶数 4→10」——增补⑰③ n=掩码 3→8）
    assert_eq!(GROW_NEW_BUCKETS(3), 8, "mask 3→8 桶（grow_log[0]）");
    assert_eq!(GROW_NEW_BUCKETS(8191), 16384, "梯顶理论值（封顶门永不达）");
    assert_eq!(
        RESERVE_GROW_CALL_SITE, 0x6f76_9129,
        "扩容调用站（E8 全库恰 1）"
    );
    assert_eq!(RESERVE_CAP_GATE, 0x6f76_90b9, "封顶门 cmp 0x1fff/jb");
    assert_eq!(RESERVE_DECAY_STATION, 0x6f76_90cb, "衰减站 cmp 3/jbe");
    assert_eq!(
        RESERVE_THRESHOLD_STATION, 0x6f76_90fa,
        "累积阈站 cmp 0xd/ja"
    );
    // 同名重复定谳站址（增补㉑①：e0279i 摘要 L6/L8）
    assert_eq!(
        GET_OR_CREATE_CALL_ORDINAL590_SITE, 0x6f76_979c,
        "GetOrCreate CALL Ordinal_590@0x6f76979c（哈希先行）"
    );
    assert_eq!(
        GET_OR_CREATE_CALL_GET_OR_ADD_SITE, 0x6f76_97ac,
        "GetOrCreate 无条件 CALL FUN_6f7682d0@0x6f7697ac（零查找支）"
    );
    assert_eq!(
        QUERY_HASH_GATE_SITE, 0x6f76_a442,
        "查询哈希门 cmp@0x6f76a442"
    );
    assert_eq!(
        QUERY_NAME_GATE_SITE, 0x6f76_a44f,
        "查询名门 Ordinal_509 call@0x6f76a44f/452"
    );
}

/// fnv1 替身钉值（`e0279d_bench.py` fnv 算法机械转录）。**勘误注记二**（增补㉒① 候选
/// →AUDIO-W12 域窗裁定闭账）：「执行台哈希」＝bench **#590 替身**桩环境核值——管路
/// 面钉值非引擎真值哈希。**AUDIO-W13 正名勘误落地**：函数名原 `fnv1_matches_
/// execution_hash`「与执行哈希一致」读法随勘误作废——fnv1 与引擎执行哈希**不一致**
/// （替身差面＝E-0221 增补②），产品注册表哈希已改 [`storm590_hash`]；本函数与钉值
/// 存留为 bench 桩面模型锚（T2/T3/T4 桩面「+8=fnv」钉值的模型参数）。
#[test]
fn fnv1_bench_standin_pins_and_diff_face() {
    assert_eq!(fnv1("WSL0"), 0x130a_399b, "T2 节点 WSL0 +8（替身模型钉）");
    assert_eq!(
        fnv1("ZZZZ"),
        0xe6ea_c4a5,
        "T3 缺省节点 ZZZZ +8（替身模型钉）"
    );
    assert_eq!(
        fnv1("N0000"),
        0x1735_d401,
        "v6:fnv-pins N0000 +8（替身模型钉）"
    );
    // T4 共链拆分桶位（e0279e 摘要 L13 替身模型面：&3 同桶 1；&7 拆桶 ZZZZ→5、N0000→1）
    assert_eq!(fnv1("ZZZZ") & 3, 1, "ZZZZ&3 桶 1（替身模型钉）");
    assert_eq!(fnv1("N0000") & 3, 1, "N0000&3 桶 1（同桶共链，替身模型钉）");
    assert_eq!(fnv1("ZZZZ") & 7, 5, "ZZZZ&7 桶 5（mask7 拆分，替身模型钉）");
    assert_eq!(
        fnv1("N0000") & 7,
        1,
        "N0000&7 桶 1（mask7 拆分，替身模型钉）"
    );
    // 惰建/保桶形（T4 替身模型：碰撞名组全同桶）
    let buckets: BTreeMap<u32, Vec<&str>> =
        COLLISION_NAMES.iter().fold(BTreeMap::new(), |mut m, n| {
            m.entry(fnv1(n) & 7).or_default().push(n);
            m
        });
    assert_eq!(buckets.len(), 1, "碰撞名组单桶 mod 8（替身模型）");
    assert_eq!(*buckets.keys().next().unwrap(), 1, "桶 1（N0000 锚）");
    // 替身差面（E-0221 增补② S6：引擎真值≠替身在档钉＝正名勘误的位级底座）
    assert_ne!(
        fnv1("N0000"),
        storm590_hash("N0000"),
        "替身差面：fnv1(N0000)=1735d401≠引擎 e0318022"
    );
    assert_ne!(
        fnv1("ZZZZ"),
        storm590_hash("ZZZZ"),
        "替身差面：fnv1(ZZZZ)=e6eac4a5≠引擎 a5e3519a"
    );
    assert_ne!(
        fnv1("WSL0"),
        storm590_hash("WSL0"),
        "替身差面：fnv1(WSL0)=130a399b≠引擎 c94bc0cf"
    );
}

/// **Storm!590 引擎真值哈希链站址/导出钉**（E-0221 增补①③＝增补㉒① 同值复核；
/// AUDIO-W13 落码的产品常量单源＝`soundinfo::splatkeys::STORM_*`）。
#[test]
fn storm590_chain_pins_ev11() {
    assert_eq!(STORM_EXPORT_ORDINAL_BASE, 101, "导出序基 101（nfuncs=814）");
    assert_eq!(
        STORM_NAME_THUNK, 0x6f12_0682,
        "名门 thunk（jmp [0x6f94e6b4]）"
    );
    assert_eq!(
        STORM_HASH_THUNK, 0x6f12_0694,
        "哈希 thunk（jmp [0x6f94e6c0]）"
    );
    assert_eq!(STORM_ORDINAL_509, 0x1503_a680, "Storm!#509 导出 VA");
    assert_eq!(STORM_ORDINAL_590, 0x1503_aad0, "Storm!#590 导出 VA");
    assert_eq!(STORM_STRNICMP_IAT, 0x1504_12c0, "strnicmp IAT 槽");
    assert_eq!(STORM_HASH_CORE, 0x1503_ba80, "Jenkins 族核 0x1503ba80");
    assert_eq!(STORM_NORMALIZE_CAP, 0x3ff, "normalize 1023 字符封顶界");
    assert_eq!(STORM_CORE_GOLDEN, 0x9e37_79b9, "核车道初值 a=b");
    // 查询/插入站＝同一 import join（增补㉒①：0x6f76a428/0x6f76979c）
    assert_eq!(QUERY_HASH_GATE_SITE, 0x6f76_a442);
    assert_eq!(QUERY_NAME_GATE_SITE, 0x6f76_a44f);
    assert_eq!(
        GET_OR_CREATE_CALL_ORDINAL590_SITE, 0x6f76_979c,
        "GetOrCreate 哈希先行站"
    );
}

/// **Storm!590 真值向量族（E-0221 增补②＝探针 S6 表；AUDIO-W13 改钉验收向量主锚）**：
/// normalize 折叠后哈希＋&3 桶并录；大小写直对同值（W1/W2 底座）/斜杠折叠同值（W3
/// 底座）/多块路径折叠同值/rem16 复现——全表机械摘自探针 TRUE_VECTORS，不取自实现
/// 输出。
#[test]
fn storm590_truth_vector_family_ev11() {
    // (名，期望哈希，&3)——E-0221 增补② 原表逐条。
    let vectors: [(&str, u32, u32); 18] = [
        ("N0000", 0xE031_8022, 2),
        ("n0000", 0xE031_8022, 2),
        ("ZZZZ", 0xA5E3_519A, 2),
        ("WSL0", 0xC94B_C0CF, 3),
        ("AB\\CD", 0xC5BD_B2EE, 2),
        ("AB/CD", 0xC5BD_B2EE, 2),
        ("U3TI12V2", 0x98AB_3A30, 0),
        ("u3ti12v2", 0x98AB_3A30, 0),
        ("KGNAUBWE", 0x0F8F_EFDE, 2),
        ("kgnaubwe", 0x0F8F_EFDE, 2),
        ("INIT", 0x34A7_203E, 2),
        ("", 0xBD49_D10D, 1),
        ("abcdefghijklmnop", 0x0B60_BAC8, 0),
        ("ABCDEFGHIJKLMNOP", 0x0B60_BAC8, 0),
        ("ab/cd/ef", 0xF90C_537C, 0),
        ("ab\\cd\\ef", 0xF90C_537C, 0),
        ("aBc/DeF\\gHi/0123456789xyz", 0x7AD7_A6C4, 0),
        ("ABC/DEF\\GHI/0123456789XYZ", 0x7AD7_A6C4, 0),
    ];
    for (name, want, bucket) in vectors {
        assert_eq!(
            storm590_hash(name),
            want,
            "storm590({name:?}) 应={want:#x}（E-0221 ②）"
        );
        assert_eq!(
            storm590_hash(name) & 3,
            bucket,
            "storm590({name:?}) &3={bucket}"
        );
    }
}

/// **Storm!590 rem 0..24 全臂＋0x3ff 截断＋首 NUL 截停（E-0221 增补①②＝探针 S5/S6；
/// 本体变体钉位级面）**：rem 臂＝'A'+(i%26) 逐字节名族全臂（c 车移位 8/16/24 变体；
/// rem12=`ABCDEFGHIJKL`=ea9c4f7a＝12 界）；截断类＝'m'*1023＝1024/2000 同值≠1022；
/// NUL 截停＝`AB\0CD`≡`AB`（interp S5 性质钉同形）。
#[test]
fn storm590_rem_truncation_nul_ev11() {
    // rem 类 0..24 全臂（E-0221 增补② REM 表逐条；'A'+(i%26)）
    let rem: [(usize, u32); 25] = [
        (0, 0xBD49_D10D),
        (1, 0xA161_4B4D),
        (2, 0xB0A9_479A),
        (3, 0x3E36_495D),
        (4, 0x1C31_FD95),
        (5, 0xFD48_70C0),
        (6, 0xE019_DD73),
        (7, 0x2BB0_0418),
        (8, 0x77FC_8C38),
        (9, 0x9295_2498),
        (10, 0xEBF3_00C1),
        (11, 0x98AB_491F),
        (12, 0xEA9C_4F7A),
        (13, 0xC9A8_AD4D),
        (14, 0xBDE3_8428),
        (15, 0x3779_C16D),
        (16, 0x0B60_BAC8),
        (17, 0x3E3A_2F64),
        (18, 0x1D96_220D),
        (19, 0xEF0E_C20D),
        (20, 0xB562_5799),
        (21, 0xD5C8_11E6),
        (22, 0x7403_9BC2),
        (23, 0x28A2_0317),
        (24, 0x22C4_5C3A),
    ];
    for (len, want) in rem {
        let name: String = (0..len).map(|i| (b'A' + (i % 26) as u8) as char).collect();
        assert_eq!(
            storm590_hash(&name),
            want,
            "rem{len}（{name:?}）应={want:#x}"
        );
    }
    // 截断类（0x3ff 封顶位级实证：1023/1024/2000 同值、1022 异值）
    let m: String = std::iter::repeat('m').take(2000).collect();
    assert_eq!(storm590_hash(&m[..1023]), 0x2492_016F, "'m'*1023（封顶界）");
    assert_eq!(storm590_hash(&m[..1022]), 0x1897_D499, "'m'*1022（异值）");
    assert_eq!(
        storm590_hash(&m[..1024]),
        0x2492_016F,
        "'m'*1024（截停=1023）"
    );
    assert_eq!(storm590_hash(&m), 0x2492_016F, "'m'*2000（截停=1023）");
    // normalize 单元面（E-0221 增补① 体语义）
    assert_eq!(storm590_normalize("n0000"), b"N0000", "a-z→大写");
    assert_eq!(storm590_normalize("ab/cd"), b"AB\\CD", "'/'→'\\'");
    assert_eq!(
        storm590_normalize("AB\0CD"),
        b"AB",
        "首 NUL 截停＝strlen 语义"
    );
    assert_eq!(
        storm590_normalize(&m[..2000]),
        vec![b'M'; 1023],
        "0x3ff 截停（1023 字节封顶；m→M 折叠后）"
    );
    // NUL 截停哈希等值（探针 S5 性质钉同形：interp(AB\0CD)==A(AB)≠A(ABCD)）
    assert_eq!(
        storm590_hash("AB\0CD"),
        storm590_hash("AB"),
        "NUL 截停≡短名"
    );
    assert_eq!(storm590_hash("AB\0CD"), 0xB0A9_479A, "≡rem2（\"AB\"）");
    assert_ne!(
        storm590_hash("AB\0CD"),
        storm590_hash("ABCD"),
        "NUL 截停≠内嵌 NUL 全串（rem4=1C31FD95）"
    );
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
    assert_eq!(
        node.hash,
        storm590_hash("WSL0"),
        "t2:getorcreate-node +8=Storm!590 引擎真值哈希"
    );
    assert_eq!(node.hash, 0xC94B_C0CF, "WSL0 真值钉（E-0221 ②）");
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
    assert_eq!(
        node.hash,
        storm590_hash("ZZZZ"),
        "t3 +8=Storm!590(ZZZZ) 引擎真值"
    );
    assert_eq!(node.hash, 0xA5E3_519A, "ZZZZ 真值钉（E-0221 ②）");
    assert_eq!(idx, 0);
    assert_eq!(reg.node_count(), 1);
}

/// T4 形：5 个真值同桶（mod 8）名共链——查询回环全命中＋桶链走查总数=节点数＋
/// 不触发扩容（衰减缓存累积器：5 次探测 cache 轨 0→1→2→3→4，恒 ≤13；勘正⑰③⑥：
/// 「链深阈值 13」精化为衰减累积器语义——重分布建模后此形仍零扩容）。
/// **AUDIO-W13 改钉**（勘误正名）：同桶名组由 [`storm590_hash`] 机械推导（旧
/// COLLISION_NAMES＝fnv1 替身模型组，真值哈希下不同桶）——推导合法性底座＝真值
/// 向量族锁死哈希函数（E-0221 增补①）。
#[test]
fn t4_collision_chain_no_grow() {
    let target = storm590_hash("N0000") & 7;
    let names = storm_bucket_names("N", 4, 7, target, 5);
    assert_eq!(names.len(), 5, "真值同桶名族 5 名");
    let buckets: BTreeMap<u32, Vec<&str>> = names.iter().fold(BTreeMap::new(), |mut m, n| {
        m.entry(storm590_hash(n) & 7).or_default().push(n.as_str());
        m
    });
    assert_eq!(buckets.len(), 1, "真值同桶名组单桶 mod 8");
    let mut reg = SplatKeysRegistry::new();
    for name in &names {
        reg.write_loaded(name, [0; 4], 1, name, name);
    }
    assert_eq!(reg.node_count(), 5, "t4:all-created 5 节点");
    assert_eq!(reg.mask(), Some(3), "t4:no-grow-yet 掩码保持 3");
    assert_eq!(reg.grow_requests(), 0, "衰减缓存累积未越阈（cache 4≤13）");
    assert_eq!(reg.probe_cache(), 4, "5 次同桶探测累积 cache=4");
    for name in &names {
        let node = reg.query(name).expect("t4:roundtrip-hit-all");
        assert_eq!(node.hash, storm590_hash(name), "节点 {name} +8=Storm!590");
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

// ===== 增补⑰ 扩容重分布＋衰减缓存触发：验收向量 v1–v5（AUDIO-W5） =====
//
// 预期值全部机械摘自 `evidence/summaries/e0279e-audio-ev5.txt` L11–15（摘要
// `--write/--check` 三跑同 sha256 `0d527aaa…`；探针自检 51/51），不取自实现输出；
// 向量输入构造式＝`evidence/parsers/probe_e0279e_audio_ev5.py` s4_model 逐句转录。

/// 同桶名族机械生成（探针同式：升序 `N%04d`/`W%05d` 名、`storm590&mask==target`；
/// `exclude`＝剔除指定哈希——v3 剔 `storm590(N0000)`＝同名剔除承载）。**AUDIO-W13
/// 改钉**：哈希由 fnv1 改 [`storm590_hash`]（真值向量族锁死＝机械推导底座；桶梯/
/// 触发/衰减结构面哈希函数无关零改动，桶位与名族随真值哈希再推导）。
fn bucket_members(
    prefix: &str,
    width: usize,
    mask: u32,
    target: u32,
    count: usize,
    exclude: Option<u32>,
) -> Vec<String> {
    let mut out = Vec::with_capacity(count);
    let mut i = 0u32;
    while out.len() < count {
        let nm = format!("{}{:0width$}", prefix, i, width = width);
        let h = storm590_hash(&nm);
        if h & mask == target && exclude.map_or(true, |x| h != x) {
            out.push(nm);
        }
        i += 1;
    }
    out
}

/// v1 封顶梯（摘要 L11）：全同桶 &0x1fff 向量 400 名——mask 序列 [3,7,…,8191]＝
/// 11 次 grow（grow_log=[8,…,8192]）；mask=0x1fff 后探测恒不扩容（封顶门守卫）。
#[test]
fn ev5_v1_cap_ladder() {
    let target = storm590_hash("W00000") & 0x1fff;
    let pool = bucket_members("W", 5, 0x1fff, target, 400, None);
    assert_eq!(pool.len(), 400, "全同桶向量 400 名");
    let mut reg = SplatKeysRegistry::new();
    let mut seen: Vec<u32> = Vec::new();
    for nm in &pool {
        reg.write_default(nm);
        let m = reg.mask().expect("插入后必已惰建");
        if !seen.contains(&m) {
            seen.push(m);
        }
    }
    assert_eq!(
        seen,
        [3, 7, 15, 31, 63, 127, 255, 511, 1023, 2047, 4095, 8191],
        "v1:ladder mask 梯（摘要 L11）"
    );
    assert_eq!(reg.mask(), Some(MASK_CAP), "v1:cap 封顶 0x1fff（8192 桶）");
    assert_eq!(
        reg.grow_log(),
        &[8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096, 8192],
        "v1 grow_log＝11 次（每次新桶数=mask×2+2）"
    );
    assert_eq!(reg.grow_requests(), 11, "扩容次数=log 长度");
    // 封顶后探测恒不扩容（cmp 0x1fff/jb 守门；探针 v1:cap 同式直探末名桶）
    let last_bucket = (storm590_hash(pool.last().expect("非空")) & MASK_CAP) as usize;
    assert!(!reg.reserve_probe(last_bucket), "v1 封顶后探测恒不扩容");
}

/// v2 T4 实况重放（摘要 L12）：ZZZZ＋N0000 同桶共链（&3=1）；头插序 walk=
/// [N0000, ZZZZ]；total==2、mask==3、cache==1——与在档 bench 断言逐值对合
/// （t4:walk-total／t4:no-grow-yet／t4:roundtrip-hit-all）。
#[test]
fn ev5_v2_t4_replay() {
    let mut reg = SplatKeysRegistry::new();
    reg.write_default("ZZZZ");
    reg.write_default("N0000");
    assert_eq!(reg.chain_walk().len(), 2, "v2:total total==len(names)+1==2");
    assert_eq!(reg.mask(), Some(3), "v2:no-grow-yet mask==3");
    assert_eq!(reg.probe_cache(), 1, "cache=1（探 1 节点链）");
    // AUDIO-W13 改钉（真值向量族 E-0221 ②）：ZZZZ&3=2、N0000&3=2——同桶共链保持
    // （桶位 1→2；共链结构面＝摘要 L12 walk=[N0000,ZZZZ] 零改动）
    assert_eq!(storm590_hash("ZZZZ"), 0xA5E3_519A, "ZZZZ 真值钉");
    assert_eq!(storm590_hash("N0000"), 0xE031_8022, "N0000 真值钉");
    assert_eq!(storm590_hash("ZZZZ") & 3, 2, "ZZZZ&3==2（真值）");
    assert_eq!(
        storm590_hash("N0000") & 3,
        2,
        "N0000&3==2（真值，同桶共链）"
    );
    assert_eq!(
        reg.bucket_chain(2),
        ["N0000", "ZZZZ"],
        "v2:cochain 头插序 walk=[N0000, ZZZZ]（桶 2）"
    );
}

/// v3 扩容分布（摘要 L13）：自 v2 态续插同桶（&3=1）名至触发——触发插入＝第 6 名
/// N0031（0 基 ext[6]；探时链长 8）→grow mask 3→7（8 桶）；T4 共链拆分＝ZZZZ→桶 5
/// （&7=5）、N0000→桶 1（&7=1）；保序搬运＝扩容后各桶链＝扩入序倒读（工厂头插
/// walk 序）按 fnv&新掩码过滤；桶分布逐名断言。
#[test]
fn ev5_v3_grow_split_order() {
    let mut reg = SplatKeysRegistry::new();
    let mut ins_order: Vec<String> = vec!["ZZZZ".to_string(), "N0000".to_string()];
    reg.write_default("ZZZZ");
    reg.write_default("N0000");
    // AUDIO-W13 改钉：目标桶＝真值 &3（ZZZZ/N0000 均 2，E-0221 ②）；剔名＝
    // storm590(N0000) 同名剔除承载（旧 fnv 模型名族/触发名 N0031 作废，机械再推导）。
    let ext = bucket_members(
        "N",
        4,
        3,
        storm590_hash("ZZZZ") & 3,
        8,
        Some(storm590_hash("N0000")),
    );
    assert_eq!(ext.len(), 8, "v3 续插同桶名族 8 名");
    let mut trigger: Option<(usize, String, usize)> = None;
    for (k, nm) in ext.iter().enumerate() {
        let before = reg
            .bucket_chain((storm590_hash(nm) & reg.mask().expect("已惰建")) as usize)
            .len();
        let m0 = reg.mask();
        reg.write_default(nm);
        ins_order.push(nm.clone());
        if trigger.is_none() && reg.mask() != m0 {
            trigger = Some((k, nm.clone(), before));
        }
    }
    let (k, nm, before) = trigger.expect("v3:trigger 触发必现");
    assert_eq!(
        k, 6,
        "v3 触发＝0 基 ext[6]（结构面：探时链长 8、衰减 13→10＋8>13＝摘要 L13 同构）"
    );
    assert_eq!(nm, ext[6], "v3 触发名＝ext[6]（真值名族机械推导）");
    assert_eq!(before, 8, "v3 探时链长 8");
    assert_eq!(reg.mask(), Some(7), "grow 后 mask 3→7（8 桶）");
    assert_eq!(reg.grow_log(), &[8], "grow_log=[8]");
    assert_eq!(reg.node_count(), 10, "ZZZZ+N0000+8 ext");
    // 真值同桶面（勘误正名差异面）：storm ZZZZ&7=2 与 N0000&7=2 同桶——旧 fnv 模型
    // 「拆桶 ZZZZ→5、N0000→1」面作废（勘误注记二替身参数面）。
    assert_eq!(storm590_hash("ZZZZ") & 7, 2, "ZZZZ→桶 2（真值）");
    assert_eq!(storm590_hash("N0000") & 7, 2, "N0000→桶 2（真值，同桶）");
    let shared = (storm590_hash("ZZZZ") & 7) as usize;
    let chain_shared = reg.bucket_chain(shared);
    assert!(chain_shared.contains(&"ZZZZ"), "桶 {shared} 含 ZZZZ");
    assert!(
        chain_shared.contains(&"N0000"),
        "桶 {shared} 含 N0000（真值同桶共链面）"
    );
    // 保序搬运关系（摘要 L13 结构维持）：各桶链＝扩入序倒读按真值 &7 过滤
    let mut expect: BTreeMap<usize, Vec<&str>> = BTreeMap::new();
    for nm in ins_order.iter().rev() {
        expect
            .entry((storm590_hash(nm) & 7) as usize)
            .or_default()
            .push(nm.as_str());
    }
    for (b, names) in &expect {
        assert_eq!(reg.bucket_chain(*b), *names, "v3:order-preserved 桶 {b}");
    }
    // 分布闭合：非期望桶全空
    for b in 0..8usize {
        if !expect.contains_key(&b) {
            assert!(reg.bucket_chain(b).is_empty(), "桶 {b} 应空");
        }
    }
}

/// v4 单探针阈（摘要 L14）：探前链长 13→cache 13 不越（13 不>13）不扩容；14→
/// cache 14>13 扩容——「单探针阈 14/缓存累积阈 >13」双通道。13/14 节点桶＝隔离
/// 插入期缓存累积构造（E＝空桶 0 直探＝纯衰减步；与探针「手工构造」同语义）。
#[test]
fn ev5_v4_probe_threshold() {
    let bnames = bucket_members("N", 4, 3, storm590_hash("N0000") & 3, 14, None);
    assert_eq!(bnames.len(), 14);
    let b = (storm590_hash(&bnames[0]) & 3) as usize;
    let mut reg = SplatKeysRegistry::new();
    // 构造 13 节点桶（B＝插名；E＝reserve_probe(0) 空桶纯衰减；cache 轨机械核算）
    for nm in &bnames[0..8] {
        reg.write_default(nm); // cache 轨 0,1,2,3,4,6,9,13
    }
    assert_eq!(reg.probe_cache(), 13, "B8 后 cache=13");
    assert_eq!(reg.mask(), Some(3), "构造期不触发");
    reg.reserve_probe(0);
    reg.reserve_probe(0); // 13→10→7
    reg.write_default(&bnames[8]); // B9：4+8=12
    reg.reserve_probe(0);
    reg.reserve_probe(0); // 12→9→6
    reg.write_default(&bnames[9]); // B10：3+9=12
    reg.reserve_probe(0);
    reg.reserve_probe(0); // 12→9→6
    reg.write_default(&bnames[10]); // B11：3+10=13（不>13）
    reg.reserve_probe(0);
    reg.reserve_probe(0);
    reg.reserve_probe(0); // 13→10→7→4
    reg.write_default(&bnames[11]); // B12：1+11=12
    reg.reserve_probe(0);
    reg.reserve_probe(0);
    reg.reserve_probe(0); // 12→9→6→3
    reg.write_default(&bnames[12]); // B13：0+12=12 → 13 节点桶建成
    reg.reserve_probe(0);
    reg.reserve_probe(0);
    reg.reserve_probe(0);
    reg.reserve_probe(0); // 12→9→6→3→0
    assert_eq!(reg.probe_cache(), 0, "直探前 cache 归 0");
    assert_eq!(reg.max_chain_depth(), 13, "13 节点桶");
    assert!(
        !reg.reserve_probe(b),
        "v4:thresh-13 探前链长 13 不触发（13 不>13）"
    );
    assert_eq!(reg.probe_cache(), 13, "cache 13 不越");
    assert_eq!(reg.mask(), Some(3), "仍 4 桶");
    // 续建 14 节点桶再直探
    reg.reserve_probe(0);
    reg.reserve_probe(0);
    reg.reserve_probe(0);
    reg.reserve_probe(0); // 13→10→7→4→1
    reg.write_default(&bnames[13]); // B14：0+13=13 → 14 节点桶建成
    reg.reserve_probe(0);
    reg.reserve_probe(0);
    reg.reserve_probe(0);
    reg.reserve_probe(0);
    reg.reserve_probe(0); // 13→10→7→4→1→0
    assert!(reg.reserve_probe(b), "v4:thresh-14 探前链长 14 触发");
    assert_eq!(reg.mask(), Some(7), "grow 3→7");
    assert_eq!(reg.grow_log(), &[8]);
    assert_eq!(reg.probe_cache(), 0, "触发前清 0");
}

/// v5 衰减算术钉（摘要 L15）：{0,1,3→0; 4→1; 5→2; 13→10; 14→11}（先衰减后累加
/// 0 节点＝空桶探针；空链不触发）。纯衰减函数＝[`probe_cache_decay`] 直探＋
/// 产品空桶探测行为面双核。
#[test]
fn ev5_v5_decay_table() {
    assert_eq!(probe_cache_decay(0), 0, "v5:decay 0→0");
    assert_eq!(probe_cache_decay(1), 0, "v5:decay 1→0");
    assert_eq!(probe_cache_decay(3), 0, "v5:decay 3→0");
    assert_eq!(probe_cache_decay(4), 1, "v5:decay 4→1");
    assert_eq!(probe_cache_decay(5), 2, "v5:decay 5→2");
    assert_eq!(probe_cache_decay(13), 10, "v5:decay 13→10");
    assert_eq!(probe_cache_decay(14), 11, "v5:decay 14→11");
    // 空链不触发（空桶探针行为面）
    let mut reg = SplatKeysRegistry::new();
    reg.write_default("ZZZZ"); // 惰建 4 桶；ZZZZ→桶 2（真值 &3=2，AUDIO-W13 改钉）
    assert!(!reg.reserve_probe(0), "空桶探针不触发");
    assert_eq!(reg.probe_cache(), 0, "空桶探针 cache 不动");
}

// ===== 增补㉑ 同名重复向量族 V6–V10（AUDIO-W11 消费） =====
//
// 预期值全部机械摘自 `evidence/summaries/e0279i-audio-ev9.txt` L17–21（探针自检
// 60/60；--write 双跑＋复写三跑同 sha256 `711be98e…`；详情档 `e0279.md` 增补㉑②），
// 不取自实现输出；v2 态基座＝ev5_v2 同式（write_default ZZZZ→N0000）；产品承载＝
// get_or_create 零查找支（每次必探测必建新节点头插）＋query 双门（哈希∧名串折叠）。
// **AUDIO-W13 勘误正名**：摘要桶位/哈希值系 fnv1 替身参数面——结构面（链序/cache/
// mask 梯）零改动维持；哈希相关值按真值向量族（E-0221 增补②）改钉，V7 梯表 8–10
// 行随 mask7/15 同桶差异再推导（下详）。

/// v2 态基座（摘要 L17 前置：ZZZZ#1→N0000#2＝total 2·mask 3·cache 1·链
/// [N0000, ZZZZ]；真值哈希下共桶 2——AUDIO-W13 桶位改钉）。
fn v2_state() -> SplatKeysRegistry {
    let mut reg = SplatKeysRegistry::new();
    reg.write_default("ZZZZ");
    reg.write_default("N0000");
    assert_eq!(reg.node_count(), 2, "v2 基座 total 2");
    assert_eq!(reg.mask(), Some(3), "v2 基座 mask 3");
    assert_eq!(reg.probe_cache(), 1, "v2 基座 cache 1");
    assert_eq!(
        reg.bucket_chain(2),
        ["N0000", "ZZZZ"],
        "v2 基座链序（桶 2）"
    );
    reg
}

/// V6 甲·同名重复注册（摘要 L17）：v2 态续调 `GetOrCreate("N0000")`——节点 3／
/// cache 2／mask 3 零扩容／桶 1 链 **[N0000#3, N0000#2, ZZZZ#1]**（头插＝新节点在
/// 链头）；query("N0000")＝链头最新 #3、query("ZZZZ")＝#1。轮 19 模型预期（消费注记六
/// 甲）逐值对合。
#[test]
fn ev9_v6_same_name_get_or_create() {
    let mut reg = v2_state();
    reg.write_default("N0000");
    assert_eq!(reg.node_count(), 3, "V6 节点 3（序号 3/2/1）");
    assert_eq!(reg.probe_cache(), 2, "V6 cache 2（探 2 节点链）");
    assert_eq!(reg.mask(), Some(3), "V6 mask 3 零扩容");
    assert_eq!(reg.grow_requests(), 0, "V6 零扩容");
    assert_eq!(
        reg.bucket_chain(2),
        ["N0000", "N0000", "ZZZZ"],
        "V6 桶 2 链 [N0000#3, N0000#2, ZZZZ#1]（头插＝新节点在链头；真值共桶 2）"
    );
    // 查询取链头最新
    let latest = reg.query("N0000").expect("V6 query(N0000) 命中");
    assert_eq!(reg.node(2), Some(latest), "V6 query(N0000)＝链头最新 #3");
    assert_eq!(reg.node(0), reg.query("ZZZZ"), "V6 query(ZZZZ)＝#1");
}

/// V7 甲·同名连调扩容点（摘要 L18）：v2 态续调 `GetOrCreate("ZZZZ")`×10，逐调用表
/// (续调次, 探时链长, 探前 cache, 探后 cache, mask) 十行全断；首次扩容＝**续调第 7 次
/// ＝全程第 9 次 GetOrAdd**（探时链长 8、衰减 13→10、走查至 14>13 断、grow(8) mask
/// 3→7）；扩容后桶 5 链 8 节点（z7..z1+ZZZZ#1 全同名）／桶 1=[N0000#2]／节点 9；
/// 续调第 9 次再扩容（mask 7→15）。计数基并录：消费注记六 甲 散文「第 9 次」＝全程
/// GetOrAdd 序；验收以摘要 L18 逐调用表为准。
#[test]
fn ev9_v7_same_name_grow_ladder() {
    // (续调次 k, 探时链长, 探前 cache, 探后 cache, mask)。**AUDIO-W13 改钉**：
    // 行 1–7＝摘要 L18 结构面同值（链长/缓存序列哈希函数无关）；行 8–10 真值哈希
    // 再推导——mask7/15 下 storm ZZZZ&7=2 与 N0000&7=2 同桶（fnv 模型拆桶 5/1 面
    // 作废）→扩容后 ZZZZ 桶含 N0000 节点→行 8 探长 9、行 9 探长 10（触发）。
    let table: [(usize, usize, u32, u32, u32); 10] = [
        (1, 2, 1, 2, 3),
        (2, 3, 2, 3, 3),
        (3, 4, 3, 4, 3),
        (4, 5, 4, 6, 3),
        (5, 6, 6, 9, 3),
        (6, 7, 9, 13, 3),
        (7, 8, 13, 0, 7),
        (8, 9, 0, 9, 7),
        (9, 10, 9, 0, 15),
        (10, 10, 0, 10, 15),
    ];
    let mut reg = v2_state();
    let mut grow_ks: Vec<usize> = Vec::new();
    for &(k, probe_len, cache_before, cache_after, mask_after) in &table {
        let mask = reg.mask().expect("v2 后已惰建");
        let bucket = (storm590_hash("ZZZZ") & mask) as usize;
        let len_before = reg.bucket_chain(bucket).len();
        let cache0 = reg.probe_cache();
        let mask0 = mask;
        reg.write_default("ZZZZ");
        assert_eq!(len_before, probe_len, "V7 行 {k} 探时链长");
        assert_eq!(cache0, cache_before, "V7 行 {k} 探前 cache");
        assert_eq!(reg.probe_cache(), cache_after, "V7 行 {k} 探后 cache");
        assert_eq!(reg.mask(), Some(mask_after), "V7 行 {k} mask");
        if mask0 != mask_after {
            grow_ks.push(k);
        }
        if k == 7 {
            // 首次扩容后形态（全程 GetOrAdd 序＝ZZZZ#1(1)＋N0000(2)＋续调 z1..z7(3..9)
            // ⇒ 续调第 7 次触发＝全程第 9 次 GetOrAdd；摘要 L18 计数基对合维持）。
            // 真值同桶面：redistribute 后 ZZZZ 桶（&7=2）含 N0000#2＋z1..z7＋ZZZZ#1。
            assert_eq!(reg.node_count(), 9, "V7 首次扩容后节点 9");
            assert_eq!(storm590_hash("ZZZZ") & 7, 2, "V7 ZZZZ&7=2（真值）");
            assert_eq!(storm590_hash("N0000") & 7, 2, "V7 N0000&7=2（真值同桶）");
            assert_eq!(
                reg.bucket_chain(2),
                ["ZZZZ", "ZZZZ", "ZZZZ", "ZZZZ", "ZZZZ", "ZZZZ", "ZZZZ", "N0000", "ZZZZ"],
                "V7 扩容后桶 2 链 9（头插序＝[z7..z1, N0000#2, ZZZZ#1]）"
            );
        }
    }
    assert_eq!(
        grow_ks,
        [7, 9],
        "V7 首次扩容＝续调第 7 次；续调第 9 次再扩容"
    );
    assert_eq!(
        reg.grow_log(),
        &[8, 16],
        "V7 grow(8) mask 3→7＋再扩容 grow(16) mask 7→15（mask×2+2）"
    );
    assert_eq!(reg.node_count(), 12, "V7 终态节点 12（基座 2＋续调 10）");
    // 终态分布（真值 &15：ZZZZ→桶 10、N0000→桶 2；勘误正名再推导）
    assert_eq!(storm590_hash("ZZZZ") & 15, 10, "V7 终态 ZZZZ&15=10");
    assert_eq!(reg.bucket_chain(2), ["N0000"], "V7 终态桶 2=[N0000#2]");
    assert_eq!(reg.bucket_chain(10).len(), 11, "V7 终态桶 10 链 11");
    assert!(
        reg.bucket_chain(10).iter().all(|n| *n == "ZZZZ"),
        "V7 终态桶 10 全同名 ZZZZ"
    );
}

/// V8 覆写态·写侧同名（摘要 L19）：write("W0000",recA) 后 write("W0000",recB)——
/// 节点 2 共存（写方每次经 GetOrCreate 必建新节点＝无就地覆写）；query("W0000") 返回
/// 最新节点 #2（recB 查询时胜）；旧节点 #1 携旧记录 recA 滞留链上（查询不可达）——
/// 旧产品「同名命中早退＋就地覆写＝单节点」的区分验收向量。
#[test]
fn ev9_v8_write_side_no_inplace_overwrite() {
    let mut reg = SplatKeysRegistry::new();
    let i1 = reg.write_loaded("W0000", [1, 1, 1, 1], 0xA, "WAT1", "AWBS");
    let i2 = reg.write_loaded("W0000", [2, 2, 2, 2], 0xB, "WAT2", "AWST");
    assert_ne!(i1, i2, "V8 两次写＝两个节点（零查找支）");
    assert_eq!(reg.node_count(), 2, "V8 节点 2 共存");
    let latest = reg.query("W0000").expect("V8 query 命中");
    assert_eq!(
        reg.node(i2),
        Some(latest),
        "V8 query＝最新节点 #2（查询时胜）"
    );
    assert_eq!(latest.fields, [2, 2, 2, 2], "V8 recB 四 dword");
    assert_eq!(latest.record, 0xB, "V8 recB 记录");
    assert_eq!(
        (latest.ext1.as_str(), latest.ext2.as_str()),
        ("WAT2", "AWST"),
        "V8 recB 双 ext"
    );
    // 旧节点滞留链上（查询不可达）：链 2 节点共存、旧节点携 recA 原值
    let stale = reg.node(i1).expect("V8 旧节点滞留");
    assert_eq!(stale.record, 0xA, "V8 旧记录 recA 滞留");
    assert_eq!(stale.fields, [1, 1, 1, 1], "V8 recA 四 dword 原值");
    let b = (storm590_hash("W0000") & 3) as usize;
    assert_eq!(
        reg.bucket_chain(b).len(),
        2,
        "V8 同桶链 2 节点（[#2, #1] 头插序）"
    );
}

/// V9 查询态三面（摘要 L20）：惰建前（mask==-1）查询早退返 0（0x6f76a416/420 字节钉）；
/// 同名多节点命中取链头最新（M0001×2→#2）；异名各返己节点（M0002→#3）；缺席名 miss
/// 返 0。
#[test]
fn ev9_v9_query_three_states() {
    let mut reg = SplatKeysRegistry::new();
    assert_eq!(reg.mask(), None, "V9 mask==-1 惰建态");
    assert!(reg.query("M0001").is_none(), "V9 惰建前早退返 0");
    let i1 = reg.write_default("M0001");
    let i2 = reg.write_default("M0001");
    let i3 = reg.write_default("M0002");
    assert_eq!((i1, i2, i3), (0, 1, 2), "V9 节点序号 #1/#2/#3");
    let hit = reg.query("M0001").expect("V9 同名命中");
    assert_eq!(reg.node(i2), Some(hit), "V9 同名多节点命中取链头最新 #2");
    let m2 = reg.query("M0002").expect("V9 异名命中");
    assert_eq!(reg.node(i3), Some(m2), "V9 异名各返己节点 #3");
    assert!(reg.query("MMMM").is_none(), "V9 缺席名 miss 返 0");
}

/// V10 乙·同名异串对查询（摘要 L21 推导史＋勘误注记二/W4 引擎读法定谳）：原碰撞对
/// ('u3ti12v2', 'kgnaubwe')系 **fnv1 替身参数面**（替身同哈希 0x69332cfd、&3=1 同桶
/// ＝EV9 推导史）；**引擎真值读法＝异哈希**（storm `U3TI12V2`=0x98AB3A30 vs
/// `KGNAUBWE`=0x0F8FEFDE，桶 0≠2）——插入 u3ti12v2 后 query("kgnaubwe")＝**哈希门
/// 拒**（0x6f76a442，勘误注记二 读法收窄：注册读法旧措辞「哈希门过∧名门拒」作废）
/// ＝链尽 miss 返 None；query("u3ti12v2") 命中该节点（W4：miss 结论对两读法稳健）。
#[test]
fn ev9_v10_collision_double_gate() {
    // 替身推导史（EV9 摘要 L21 derivation face；非引擎读法＝勘误注记二）
    assert_eq!(
        fnv1("u3ti12v2"),
        1764961533,
        "替身模型：fnv(u3ti12v2)=0x69332cfd"
    );
    assert_eq!(
        fnv1("kgnaubwe"),
        fnv1("u3ti12v2"),
        "替身模型：异串同哈希（推导史）"
    );
    // 引擎真值（E-0221 ②；W4 复核）＝异哈希异桶
    assert_eq!(storm590_hash("u3ti12v2"), 0x98AB_3A30, "V10 真值 U3TI12V2");
    assert_eq!(storm590_hash("kgnaubwe"), 0x0F8F_EFDE, "V10 真值 KGNAUBWE");
    assert_ne!(
        storm590_hash("u3ti12v2"),
        storm590_hash("kgnaubwe"),
        "V10 引擎真值异哈希＝哈希门拒底座"
    );
    assert_eq!(storm590_hash("u3ti12v2") & 3, 0, "V10 真值桶 0");
    assert_eq!(storm590_hash("kgnaubwe") & 3, 2, "V10 真值桶 2（异桶）");
    let mut reg = SplatKeysRegistry::new();
    let idx = reg.write_default("u3ti12v2");
    assert!(
        reg.query("kgnaubwe").is_none(),
        "V10 引擎读法＝哈希门拒（真值异哈希）＝miss 稳健（W4）"
    );
    let hit = reg.query("u3ti12v2").expect("V10 query(u3ti12v2) 命中");
    assert_eq!(reg.node(idx), Some(hit), "V10 命中该节点");
}

// ===== 增补㉒ 折叠定谳向量族 W1–W5＋SplatData Name 唯一性（AUDIO-W12 消费→AUDIO-W13 落码） =====
//
// W 族原始登记＝`e0279.md` 增补㉒①＋摘要 `evidence/summaries/e0279j-audio-ev10.txt`
// （探针自检 47/47，sha256 `9e0f1fec…c2d1`）：两读法并录——注册读法（raw+exact）＝
// AUDIO-W12 前产品承载；引擎读法（norm+fold）＝哈希门 Storm!#590 normalize＋名门
// strnicmp 折叠。**AUDIO-W13 折叠对齐落码（e0279.md 消费注记十四；E-0221 增补① 真值
// 转录为哈希底座）**：两面 gate 两面同改达成（W5）＝产品即引擎读法——W1–W5 断言面
// 随对齐改写（原「产品 miss/引擎命中」区分面消解；哈希钉值全数取 E-0221 增补② 真值
// 向量族，不取自实现输出；站址钉＝产品 `STORM_*` 常量单源）。

/// W1/W2 甲乙·大小写直对（增补㉒① W1/W2；AUDIO-W13 对齐后＝**命中**）：插入 "N0000"
/// 查询 "n0000"（及反向对称）——哈希门 normalize 前置（大小写折叠，真值同值
/// `e0318022`）∧名门 strnicmp 大小写折叠＝**命中**。旧「注册读法 miss」区分面随对
/// 齐消解（消费注记十四）；真实语料触发面＝零（增补㉒②，行为对真实语料零差）。
#[test]
fn ev10_w1_w2_case_fold_distinction() {
    // 折叠链节站址/导出钉（产品常量单源＝STORM_*；增补㉒①/E-0221 增补③ 同值）
    assert_eq!(STORM_NAME_THUNK, 0x6f12_0682, "名门 thunk 0x6f120682");
    assert_eq!(STORM_HASH_THUNK, 0x6f12_0694, "哈希 thunk 0x6f120694");
    assert_eq!(STORM_ORDINAL_509, 0x1503_a680, "Storm!#509 导出 VA");
    assert_eq!(STORM_ORDINAL_590, 0x1503_aad0, "Storm!#590 导出 VA");
    assert_eq!(STORM_STRNICMP_IAT, 0x1504_12c0, "strnicmp IAT 槽");
    assert_eq!(STORM_HASH_CORE, 0x1503_ba80, "Jenkins 族核 0x1503ba80");
    // 真值同值（E-0221 ②）：大小写折叠哈希门面
    assert_eq!(storm590_hash("N0000"), 0xE031_8022, "W1 storm590(N0000)");
    assert_eq!(
        storm590_hash("n0000"),
        0xE031_8022,
        "W1 storm590(n0000) 同值（normalize 前置）"
    );
    assert_eq!(storm590_hash("N0000") & 3, 2, "W1 &3 桶 2");
    // W1：插入 "N0000" 查询 "n0000"＝命中（对齐后引擎读法承载）
    let mut reg = SplatKeysRegistry::new();
    reg.write_default("N0000");
    assert_eq!(reg.bucket_chain(2), ["N0000"], "W1 插入链（桶 2）");
    let hit = reg
        .query("n0000")
        .expect("W1 大小写直对命中（哈希 normalize 前置∧名门 fold）");
    assert_eq!(hit.name, "N0000", "W1 命中节点存 intern 原名");
    assert!(reg.query("N0000").is_some(), "W1 同名自查询命中");
    // W2 反向对称：插入 "n0000" 查询 "N0000"＝命中
    let mut reg2 = SplatKeysRegistry::new();
    reg2.write_default("n0000");
    let hit2 = reg2.query("N0000").expect("W2 反向对称命中");
    assert_eq!(hit2.name, "n0000", "W2 命中节点存 intern 原名");
    assert!(reg2.query("n0000").is_some(), "W2 同名自查询命中");
}

/// W3 丙·斜杠归一双门交互（增补㉒① W3；AUDIO-W13 对齐后哈希门**过**、名门**拒**）：
/// 插入 "AB/CD" 查询 "AB\CD"——哈希门 normalize 折叠斜杠（真值同值 `c5bdb2ee`，
/// E-0221 ② 斜杠折叠实证）而**名门拒（strnicmp 折叠大小写不折叠斜杠，'/'≠'\'）＝
/// miss**；同名自查询命中。两门折叠域不同面＝哈希门（大小写＋斜杠）⊇名门（大小写）
/// ——名门独立活跃面即本向量（W5 两面同改的名门侧证据）。
#[test]
fn ev10_w3_slash_variant_unreachable() {
    assert_eq!(storm590_hash("AB/CD"), 0xC5BD_B2EE, "W3 storm590(AB/CD)");
    assert_eq!(
        storm590_hash("AB\\CD"),
        0xC5BD_B2EE,
        "W3 storm590(AB\\CD) 同值（normalize '/'→'\\'）"
    );
    assert_eq!(storm590_hash("AB/CD") & 3, 2, "W3 &3 桶 2");
    let mut reg = SplatKeysRegistry::new();
    reg.write_default("AB/CD");
    assert!(
        reg.query("AB\\CD").is_none(),
        "W3 名门拒斜杠（哈希门同值过∧名门拒）＝miss"
    );
    assert!(
        reg.query("AB/CD").is_some(),
        "W3 同名自查询命中（名门等值域内）"
    );
}

/// W4 丁·V10 折叠读法复核（增补㉒① W4＋勘误注记二；AUDIO-W13 真值面）：碰撞对双
/// 读法皆 miss——引擎真值＝**哈希门拒**（storm `U3TI12V2`=0x98AB3A30≠`KGNAUBWE`=
/// 0x0F8FEFDE，E-0221 ②；旧「normalize 后 fnv 替身值」钉作废）；同名自查询双读法
/// 皆命中。V10 门链读法收窄（「哈希门过∧名门拒」系注册读法措辞）＝勘误注记二。
#[test]
fn ev10_w4_v10_fold_reading_robust() {
    assert_eq!(storm590_hash("U3TI12V2"), 0x98AB_3A30, "W4 真值 U3TI12V2");
    assert_eq!(storm590_hash("KGNAUBWE"), 0x0F8F_EFDE, "W4 真值 KGNAUBWE");
    assert_ne!(
        storm590_hash("u3ti12v2"),
        storm590_hash("kgnaubwe"),
        "W4 引擎读法哈希门拒（真值异哈希）"
    );
    let mut reg = SplatKeysRegistry::new();
    let idx = reg.write_default("u3ti12v2");
    assert!(
        reg.query("kgnaubwe").is_none(),
        "W4 引擎读法 miss（哈希门拒）＝双读法 miss 维持（稳健）"
    );
    let hit = reg.query("u3ti12v2").expect("W4 同名自查询命中");
    assert_eq!(reg.node(idx), Some(hit), "W4 命中该节点");
}

/// W5 戊·两面同改对齐验收（增补㉒① W5「仅修名门不足」消费依赖＝AUDIO-W13 兑现）：
/// 历史裁定＝raw 哈希门先行拒使仅修名门不足——对齐＝**哈希门 normalize 前置＋名门
/// fold 两面同改**（本窗落码）。断言面＝两 face 机械分离：哈希 face（normalize 前
/// 置使大小写变体同值）＋名门 face（W3 斜杠拒证明名门独立活跃且折叠域不含斜杠；
/// W1 命中证明名门折叠域含大小写）。
#[test]
fn ev10_w5_name_gate_only_insufficient() {
    // 哈希 face：normalize 前置（大小写折叠在哈希门内闭合）
    assert_eq!(
        storm590_hash("n0000"),
        storm590_hash("N0000"),
        "W5 哈希 face：normalize 前置＝大小写变体同值"
    );
    // 名门 face 之一（折叠域含大小写）：W1 命中形——同桶同哈希下大小写变体查询命中
    let mut reg = SplatKeysRegistry::new();
    reg.write_default("N0000");
    assert!(
        reg.query("n0000").is_some(),
        "W5 名门 face：大小写折叠等值命中"
    );
    // 名门 face 之二（折叠域不含斜杠）：W3 形——同哈希下斜杠变体查询仍拒＝名门
    // 独立活跃（若仅哈希门单门则会假命中＝旧「仅比哈希」面）
    reg.write_default("AB/CD");
    assert!(
        reg.query("AB\\CD").is_none(),
        "W5 名门 face：斜杠敏感＝双门缺一不可（W3 同构）"
    );
    assert!(reg.query("AB/CD").is_some(), "W5 同名自查询命中（基线）");
}

/// SplatData.slk Name 列唯一性定谳消费（摘要②；AUDIO-W12）：141 行 Name exact/
/// upper-fold/normalize-fold 三读法重计数全零重复＋零空名＋字符普查＝纯大写+数字
/// （`01234ABCDEFHIKLMNOPRSTUWX`，零小写零斜杠＝折叠读法与精确读法语料无差别面）
/// ＋141 名真值哈希零重值（旧「141 名 fnv 零重值」＝e0279j 替身面在档留档；AUDIO-W13
/// 勘误正名＝行为相关唯一性面改 [`storm590_hash`]）——**真实语料同名（含折叠读法）
/// 可达性＝零**：get_or_create 零查找支（必建新节点）在真实语料装载恰 141 异名节点、
/// 链上零同名（桶共链系哈希碰撞面非同名）＝早退段删除对真实语料零行为差（增补㉒②）。
#[test]
fn splat_data_name_uniqueness_ev10() {
    let Some(table) = splat_data_table() else {
        return;
    };
    let names: Vec<&str> = table.rows().iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names.len(), SPLAT_DATA_ROWS, "141 行 Name");
    // 零空名＋字符普查（纯大写+数字，零小写零斜杠）
    const CHARSET: &[u8] = b"01234ABCDEFHIKLMNOPRSTUWX";
    for n in &names {
        assert!(!n.is_empty(), "零空名");
        assert!(
            n.bytes().all(|b| CHARSET.contains(&b)),
            "Name {n} 字符 ⊆ 普查集（纯大写+数字）"
        );
    }
    // 三读法重计数全零重复＋141 名真值哈希零重值（AUDIO-W13 勘误正名）
    let mut exact: HashSet<&str> = HashSet::new();
    let mut upper: HashSet<String> = HashSet::new();
    let mut normed: HashSet<String> = HashSet::new();
    let mut hashes: HashSet<u32> = HashSet::new();
    for n in &names {
        assert!(exact.insert(n), "exact 重复：{n}");
        let up = n.to_ascii_uppercase();
        assert!(upper.insert(up.clone()), "upper-fold 重复：{n}");
        assert!(
            normed.insert(up.replace('/', "\\")),
            "normalize-fold 重复：{n}"
        );
        assert!(hashes.insert(storm590_hash(n)), "真值哈希重值：{n}");
    }
    // 装载安全性（零查找支在真实语料零同名节点＝早退段删除零行为差；链上零**同名**
    // ——桶共链系哈希碰撞面〔异名同桶〕非同名，唯一性定谳下 141 行恰 141 异名节点）
    let reg = load_registry(&table);
    assert_eq!(
        reg.node_count(),
        SPLAT_DATA_ROWS,
        "141 行→141 节点（零同名建节点）"
    );
    let mut walked: HashSet<&str> = HashSet::new();
    for (_h, n) in reg.chain_walk() {
        assert!(walked.insert(n), "链上同名节点：{n}（唯一性定谳违背）");
    }
    assert_eq!(walked.len(), SPLAT_DATA_ROWS, "走查 141 异名");
    for n in &names {
        assert!(reg.query(n).is_some(), "Name {n} 查询可达");
    }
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

/// 臂门序向量（AUDIO-SPLAT-W 契约＝E-0134④ 增补 AUDIO-EV14/16）：SPLxWSL0→
/// BigWaterStep〔SPL 不检门：旗=0 门关仍直行〕／FPTxWSS0 旗=0 门开→WaterStep／
/// FPT 旗=1 越门（门关）→WaterStep〔0x6f76475a jmp 0x6f764783 站级钉〕／FPT 旗=0
/// 门关→零送达返 1〔0x6f764aac mov eax,1〕／NULL 零调／表外码 INIT 调而未送达／
/// 未就绪返 0／位字 0x7f 拒 AWBS／查询 miss。
#[test]
fn spl_fpt_arm_audio_vectors() {
    let Some(table) = splat_data_table() else {
        return;
    };
    let Some(anim) = anim_lookups() else {
        return;
    };
    let registry = load_registry(&table);

    // SPLxWSL0→节点 AWBS→'BigWaterStep'（e0279c L46）；SPL 不检门＝旗=0 臂 SPL 走
    // FUN_6f1859d0 比例因子（E-0134④ 增补 AUDIO-EV14 S6①），门关件显式给死
    let closed_gate = FptGate {
        arm_branch_flag: false,
        record_mgmt_field: 0,
    };
    assert_eq!(
        splat_audio_label(
            &registry,
            &anim,
            SplatEventKind::Spl,
            "WSL0",
            0xffff_ffff,
            closed_gate
        ),
        SplatAudioOutcome::Label("BigWaterStep"),
        "SPLxWSL0→AWBS→BigWaterStep（SPL 不检门）"
    );
    // FPTxWSS0 旗=0 门开（[AGILE_TYPE_DATA+0x124]≠0）→AWST→'WaterStep'
    let open_gate = FptGate {
        arm_branch_flag: false,
        record_mgmt_field: 0x1,
    };
    assert_eq!(
        splat_audio_label(
            &registry,
            &anim,
            SplatEventKind::Fpt,
            "WSS0",
            0xffff_ffff,
            open_gate
        ),
        SplatAudioOutcome::Label("WaterStep"),
        "FPTxWSS0 旗=0 门开→WaterStep"
    );
    // FPT 旗=1 越门（0x6f76475a jmp 0x6f764783＝旗=1 臂直落查询，门关件不检）
    let bypassed_gate = FptGate {
        arm_branch_flag: true,
        record_mgmt_field: 0,
    };
    assert_eq!(
        splat_audio_label(
            &registry,
            &anim,
            SplatEventKind::Fpt,
            "WSS0",
            0xffff_ffff,
            bypassed_gate
        ),
        SplatAudioOutcome::Label("WaterStep"),
        "FPT 旗=1 越门→WaterStep"
    );
    // FPT 旗=0 门关→零送达返 1（站 0x6f764aac mov eax,1）
    assert_eq!(
        splat_audio_label(
            &registry,
            &anim,
            SplatEventKind::Fpt,
            "WSS0",
            0xffff_ffff,
            closed_gate
        ),
        SplatAudioOutcome::FptGateClosed,
        "FPT 旗=0 门关零送达"
    );
    // 标签 NULL→零调用解析器（DBL0 行 Sound=NULL）
    assert_eq!(
        splat_audio_label(
            &registry,
            &anim,
            SplatEventKind::Spl,
            "DBL0",
            0xffff_ffff,
            closed_gate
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
            closed_gate
        ),
        SplatAudioOutcome::UnknownCode,
        "表外码 INIT 调而未送达"
    );
    // 类别字 0x7f（bit7 清）→AWBS 被首字 'A' 门拒
    assert_eq!(
        splat_audio_label(
            &registry,
            &anim,
            SplatEventKind::Spl,
            "WSL0",
            0x7f,
            closed_gate
        ),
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
            closed_gate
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
            closed_gate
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
