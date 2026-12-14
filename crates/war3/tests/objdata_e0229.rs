//! E-0229（面1①④+增补面2-A/2-B/面1）+ E-0211 面3 对象数据装载链静态契约测试
//! （对象数据班·刀F2）。
//!
//! 预期权威 = `docs/evidence/e0229.md` + `evidence/summaries/e0229-objdata-hm3w-w3f.txt`
//! （§D1-§D8 断言 108/108）+ `evidence/summaries/e0229-slkdb-playchain.txt`（§B1-§B6）
//! + E-0211 面3。语料：testdata 六图（五图 war3.mpq/War3x.mpq 档内提取 + DotA
//! v6.83d.w3x 磁盘直读；提取全程内存，资产不入库）+ Game.dll 字节锚（哈希门同
//! tests/assetflow_e0157.rs 惯例）。
//!
//! 模块挂载注记：本刀白名单不含 lib.rs（导出行归编排窗统一合并），测试经
//! `#[path]` 直挂模块源；objdata.rs 零 crate 依赖（静态契约面），双编译面同源。

mod common;

use common::sha256;
use std::path::Path;

#[path = "../src/objdata.rs"]
#[allow(dead_code)]
mod objdata;

use war3::mapload::MapArchive;
use war3::mpq::{Archive, CryptTable};
use war3::pe::PeImage;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
/// .text 段界（e0229 摘要 §A：0x6f001000..+0x94d000）。
const TEXT_START: u32 = 0x6f00_1000;
const TEXT_END: u32 = 0x6f00_1000 + 0x94d_000;

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn in_text(va: u32) -> bool {
    (TEXT_START..TEXT_END).contains(&va)
}

/// 六图样本（与 tests/mapload_e0212.rs 六图同源同锚；此处仅装载链消费面）。
struct Sample {
    disp: &'static str,
    /// None = testdata 磁盘直读；Some((外层档, 档内路径)) = MPQ 按名提取。
    src: Option<(&'static str, &'static str)>,
    /// 对象数据七名在档集（可读取口径实测，见 six_map_objdata_presence_matrix）。
    present: &'static [&'static str],
}

const SAMPLES: &[Sample] = &[
    Sample {
        disp: "roc-melee-2p-BootyBay",
        src: Some(("war3.mpq", "(2)BootyBay.w3m")),
        present: &[],
    },
    Sample {
        disp: "roc-melee-8p-Battleground",
        src: Some(("war3.mpq", "(8)Battleground.w3m")),
        present: &[],
    },
    Sample {
        disp: "roc-campaign-Human01",
        src: Some(("war3.mpq", "Maps\\Campaign\\Human01.w3m")),
        present: &["war3map.w3u"],
    },
    Sample {
        disp: "tft-melee-4p-LostTemple",
        src: Some(("War3x.mpq", "(4)LostTemple.w3x")),
        present: &[],
    },
    Sample {
        disp: "tft-melee-6p-GnollWood",
        src: Some(("War3x.mpq", "(6)GnollWood.w3x")),
        present: &[],
    },
    Sample {
        disp: "custom-DotA683d",
        src: None,
        present: &["war3map.w3b", "war3map.w3d", "war3map.w3a"],
    },
];

/// 容器字节（磁盘直读或外层 MPQ 按名提取；内存态，资产不入库）。
fn container_bytes(sample: &Sample) -> Vec<u8> {
    match sample.src {
        None => {
            let p = Path::new(CORPUS).join("../DotA v6.83d.w3x");
            assert!(p.exists(), "缺基准语料 DotA v6.83d.w3x");
            std::fs::read(&p).unwrap_or_else(|e| panic!("{} 读取失败: {e}", sample.disp))
        }
        Some((mpq_name, inner)) => {
            let p = Path::new(CORPUS).join(mpq_name);
            assert!(p.exists(), "缺基准语料 {mpq_name}");
            let mut archive =
                Archive::open(&p).unwrap_or_else(|e| panic!("{mpq_name} 打开失败: {e}"));
            let crypt = CryptTable::new();
            archive
                .read_file(&crypt, inner.as_bytes())
                .unwrap_or_else(|e| panic!("{} 提取失败: {e}", sample.disp))
        }
    }
}

// ---------------------------------------------------------------------------
// ① 选择器契约 + 失败面三态模型
// ---------------------------------------------------------------------------

#[test]
fn selector_contract_and_failure_face() {
    use objdata::*;
    // 体界包住 cmov 段/读档站/失败落点（桥 resolve 定界 0x6f17c020..0x6f17c14a）。
    assert!(FN_SELECTOR_HOST < CMOV_SEG_VA);
    assert!(CMOV_SEG_VA < SELECTOR_READ_CALL_SITE);
    assert!(SELECTOR_READ_CALL_SITE < SELECTOR_FAIL_FALLTHROUGH);
    assert!(SELECTOR_FAIL_FALLTHROUGH < SELECTOR_END);
    // 分翼分配尺寸（Ordinal_401(100)/Ordinal_401(0x68)）。
    assert_eq!(CSLK_ALLOC_SIZE, 100);
    assert_eq!(CDB_ALLOC_SIZE, 0x68);
    assert_eq!(SELECTOR_NAME_BUF, 0x104);
    // cmov 段双录入对合（证据档字面 ↔ 模块常量）。
    let expect: [u8; 24] = [
        0xb9, 0x04, 0x01, 0x00, 0x00, 0xba, 0xb4, 0x45, 0x96, 0x6f, 0x2b, 0xc8, 0x85, 0xf6, 0x51,
        0xb9, 0xac, 0x45, 0x96, 0x6f, 0x0f, 0x45, 0xca, 0x51,
    ];
    assert_eq!(CMOV_SEG, expect, "cmov 段字节双录入失配");
    // 失败面三态（增补面1 汇编钉定）：读档失败优先；两失败面句柄同值 0。
    assert_eq!(
        selector_outcome(false, true, 5),
        SelectorOutcome::ReadFailed
    );
    assert_eq!(
        selector_outcome(false, false, 5),
        SelectorOutcome::ReadFailed
    );
    assert_eq!(
        selector_outcome(true, false, 5),
        SelectorOutcome::AllocFailed
    );
    assert_eq!(
        selector_outcome(true, true, 5),
        SelectorOutcome::Registered(5)
    );
    assert_eq!(selector_outcome(false, true, 5).handle(), HANDLE_FAIL);
    assert_eq!(selector_outcome(true, false, 5).handle(), HANDLE_FAIL);
    assert_eq!(selector_outcome(true, true, 5).handle(), 5);
}

// ---------------------------------------------------------------------------
// ② 消费端站点表（22 站 / 21 站 / 10 站 / HDBENTRY 九站）
// ---------------------------------------------------------------------------

#[test]
fn consumer_site_tables() {
    use objdata::*;
    // 22 站：升序、去重、全落 .text。
    assert_eq!(SELECTOR_CONSUMERS.len(), 22);
    assert!(SELECTOR_CONSUMERS.windows(2).all(|w| w[0] < w[1]));
    assert!(SELECTOR_CONSUMERS.iter().all(|&va| in_text(va)));
    // 首末与关键成员（§B5 族群锚）。
    assert_eq!(SELECTOR_CONSUMERS[0], 0x6f2a_6810);
    assert_eq!(SELECTOR_CONSUMERS[21], 0x6f76_56c0);
    for anchor in [
        0x6f68_edb0, // AbilityDB 惰性 getter 内
        0x6f69_1190, // UpgradeDB 惰性 getter
        FN_CWEDB_CTOR,
        0x6f6c_5900, // CUnitDB 装载序被调
    ] {
        assert!(
            SELECTOR_CONSUMERS.contains(&anchor),
            "锚 {anchor:#x} 应在选择器 22 站表"
        );
    }
    // 0x6f32 版本化名/皮肤前带恰六站。
    let skin_band = SELECTOR_CONSUMERS
        .iter()
        .filter(|&&va| (0x6f32_f000..0x6f330000).contains(&va))
        .count();
    assert_eq!(skin_band, 6);
    // 匿名 HDBFIELD 21 站。
    assert_eq!(ANON_FIELD_CONSUMERS.len(), 21);
    assert!(ANON_FIELD_CONSUMERS.windows(2).all(|w| w[0] < w[1]));
    assert!(ANON_FIELD_CONSUMERS.iter().all(|&va| in_text(va)));
    assert_eq!(ANON_FIELD_CONSUMERS[0], 0x6f02_5d90);
    assert_eq!(ANON_FIELD_CONSUMERS[20], 0x6f76_6f90);
    // 双表交集（既装库又建匿名键的站点——如 CWEDatabase ctor）。
    for both in [0x6f2a_6810, FN_CWEDB_CTOR, 0x6f6d_7640, 0x6f76_55a0] {
        assert!(
            SELECTOR_CONSUMERS.contains(&both) && ANON_FIELD_CONSUMERS.contains(&both),
            "双表交集站 {both:#x} 缺席"
        );
    }
    // 读档原语 10 站：选择器+双校验装载体双消费带。
    assert_eq!(READ_BLOCK_CONSUMERS.len(), 10);
    assert!(READ_BLOCK_CONSUMERS.iter().all(|&va| in_text(va)));
    assert!(READ_BLOCK_CONSUMERS.contains(&FN_SELECTOR_HOST));
    assert!(READ_BLOCK_CONSUMERS.contains(&FN_ROTATE_HASH_UNIT));
    assert!(READ_BLOCK_CONSUMERS.contains(&FN_SHA1_UNIT));
    // HDBENTRY 串九站全落 Database.cpp CRUD 带。
    assert_eq!(HDBENTRY_XREF_SITES.len(), 9);
    assert!(HDBENTRY_XREF_SITES
        .iter()
        .all(|&va| (0x6f17_bcad..=0x6f17_ddef).contains(&va)));
    // 命名索引构造器 callers 恰双翼（面1③）。
    for ctor in [FN_CSLK_DATABASE_CTOR, FN_CDB_DATABASE_CTOR] {
        assert_ne!(ctor, FN_NAMED_INDEX_BUILD);
        assert!(in_text(ctor));
    }
}

// ---------------------------------------------------------------------------
// ③ 描述符表七槽 + 扩展名表 + getter 查询原语
// ---------------------------------------------------------------------------

#[test]
fn descriptor_table_and_queries() {
    use objdata::*;
    let recs = &DESCRIPTOR_RECORDS;
    assert_eq!(recs.len(), 7);
    assert_eq!(DESCRIPTOR_TABLE_VA, recs[0].base);
    // 基址差：0x28 正常步长；记录 1/3 后各嵌 8B 串槽故差 0x30。
    let deltas: Vec<u32> = recs.windows(2).map(|w| w[1].base - w[0].base).collect();
    assert_eq!(deltas, vec![0x28, 0x30, 0x28, 0x30, 0x28, 0x28]);
    // 内嵌串槽位置 == 记录 1/3 尾（base+0x28）。
    assert_eq!(
        INLINE_EXT_SLOTS[0],
        (".w3t", recs[1].base + DESCRIPTOR_STRIDE)
    );
    assert_eq!(
        INLINE_EXT_SLOTS[1],
        (".w3h", recs[3].base + DESCRIPTOR_STRIDE)
    );
    // 七扩展名集合（表序照录）；getter 全唯一。
    let mut exts: Vec<&str> = recs.iter().map(|r| r.ext).collect();
    exts.sort_unstable();
    assert_eq!(
        exts,
        vec![".w3a", ".w3b", ".w3d", ".w3h", ".w3q", ".w3t", ".w3u"]
    );
    let mut getters: Vec<u32> = recs.iter().map(|r| r.getter).collect();
    getters.sort_unstable();
    getters.dedup();
    assert_eq!(getters.len(), 7, "七 getter 应互异");
    // 串槽分布：五项在扩展名槽表、两项内嵌。
    let table_end = EXT_TABLE_VA + EXT_TABLE.len() as u32 * EXT_TABLE_STRIDE;
    let in_table = recs
        .iter()
        .filter(|r| (EXT_TABLE_VA..table_end).contains(&r.ext_slot_va))
        .count();
    assert_eq!(in_table, 5);
    let inline = recs
        .iter()
        .filter(|r| INLINE_EXT_SLOTS.iter().any(|(_, va)| *va == r.ext_slot_va))
        .count();
    assert_eq!(inline, 2);
    // 扩展名槽表 stride 自洽。
    for (i, (ext, va)) in EXT_TABLE.iter().enumerate() {
        assert_eq!(*va, EXT_TABLE_VA + i as u32 * EXT_TABLE_STRIDE);
        assert!(ext.starts_with('.'));
    }
    // 查询原语（正反映射）。
    assert_eq!(getter_for_ext(".w3u"), Some(0x6f68_c970));
    assert_eq!(getter_for_ext(".w3t"), Some(0x6f68_c960));
    assert_eq!(getter_for_ext(".w3a"), Some(0x6f68_c920));
    assert_eq!(getter_for_ext(".w3h"), Some(0x6f68_c930));
    assert_eq!(getter_for_ext(".w3q"), Some(0x6f68_c980));
    assert_eq!(getter_for_ext(".w3b"), Some(0x6f68_c940));
    assert_eq!(getter_for_ext(".w3d"), Some(0x6f68_c950));
    assert_eq!(ext_slot_for_ext(".w3t"), Some(0x6fa4_de38));
    assert_eq!(ext_slot_for_ext(".w3h"), Some(0x6fa4_de90));
    assert_eq!(getter_for_ext(".w3x"), None);
    for r in recs {
        assert_eq!(descriptor_by_ext(r.ext).map(|q| q.getter), Some(r.getter));
        assert_eq!(descriptor_by_getter(r.getter).map(|q| q.ext), Some(r.ext));
    }
    // 工厂七类（case 序——与描述符表序独立，逐对映射未证，见 OPEN_ITEMS）。
    let cases: Vec<u32> = FACTORY_TYPES.iter().map(|(c, _)| *c).collect();
    assert_eq!(cases, vec![0, 1, 2, 3, 4, 5, 6]);
    assert_eq!(factory_class(0), Some("CCustomUnitData"));
    assert_eq!(factory_class(4), Some("CCustomAbilityData"));
    assert_eq!(factory_class(6), Some("CCustomUpgradeData"));
    assert_eq!(factory_class(7), None);
    assert!(FACTORY_TYPES.iter().all(|(_, n)| n.starts_with("CCustom")));
    assert_eq!(FACTORY_CTX_TYPE_OFF, 4);
    assert_eq!(FACTORY_ALLOC_SIZE, 0x8c);
    assert_eq!(FACTORY_ASSERT_LINE_BASE, 0xb3);
    // 未决项登记在位（含记录↔case 配对未证注记）。
    assert!(OPEN_ITEMS.len() >= 7);
    assert!(OPEN_ITEMS
        .iter()
        .any(|(_, d)| d.contains("逐对映射未在证据面")));
}

// ---------------------------------------------------------------------------
// ④ 七数据库标准带
// ---------------------------------------------------------------------------

#[test]
fn db_standard_band_and_queries() {
    use objdata::*;
    assert_eq!(DB_STANDARD_BAND.len(), 8);
    let unit = db_by_name("CUnitDB").expect("CUnitDB");
    assert_eq!(unit.ctor, 0x6f6c_0380);
    assert_eq!(unit.base_slk, "Units\\UnitUI");
    assert_eq!(unit.key, Some("unitUIID"));
    assert_eq!(
        db_by_name("CAbilityDB").map(|d| (d.ctor, d.base_slk, d.key)),
        Some((0x6f6b_f400, "Units\\AbilityData", Some("alias")))
    );
    assert_eq!(
        db_by_name("CBuffDB").map(|d| (d.ctor, d.base_slk, d.key)),
        Some((0x6f6b_f500, "Units\\AbilityBuffData", Some("alias")))
    );
    assert_eq!(
        db_by_name("CDestructableDB").map(|d| (d.ctor, d.base_slk, d.key)),
        Some((
            0x6f6b_f810,
            "Units\\DestructableData",
            Some("DestructableID")
        ))
    );
    assert_eq!(
        db_by_name("CDoodadDB").map(|d| (d.ctor, d.base_slk, d.key)),
        Some((0x6f6b_f8f0, "Doodads\\Doodads", Some("doodID")))
    );
    assert_eq!(
        db_by_name("CItemDB").map(|d| (d.ctor, d.base_slk, d.key)),
        Some((0x6f6b_fae0, "Units\\ItemData", Some("itemID")))
    );
    assert_eq!(
        db_by_name("CUpgradeDB").map(|d| (d.ctor, d.base_slk, d.key)),
        Some((0x6f6c_04e0, "Units\\UpgradeData", Some("upgradeid")))
    );
    // 元表无键列。
    let meta = db_by_name("CBuffMetaDB").expect("CBuffMetaDB");
    assert_eq!(meta.ctor, 0x6f6b_f580);
    assert_eq!(meta.base_slk, "Units\\AbilityBuffMetaData");
    assert_eq!(meta.key, None);
    assert_eq!(db_by_name("CNopeDB"), None);
    // ctor 全唯一、全落 .text。
    let mut ctors: Vec<u32> = DB_STANDARD_BAND.iter().map(|d| d.ctor).collect();
    ctors.sort_unstable();
    ctors.dedup();
    assert_eq!(ctors.len(), 8);
    assert!(DB_STANDARD_BAND.iter().all(|d| in_text(d.ctor)));
    // CUnitDB 辅 SLK 四档 + 种族表 0x42 项（内容 dump 未取=未决12）。
    assert_eq!(
        CUNITDB_AUX_SLKS,
        [
            "Units\\UnitData",
            "Units\\UnitBalance",
            "Units\\UnitAbilities",
            "Units\\UnitWeapons"
        ]
    );
    assert_eq!(RACE_TABLE_ENTRIES, 0x42);
    assert_eq!(FN_CUNITDB_LOAD, unit.ctor);
    // 惰性 getter TLS 槽位（面1④：AbilityDB +0x40 / UpgradeDB +0x24）。
    assert_eq!(ABILITYDB_TLS_SLOT, 0x40);
    assert_eq!(UPGRADEDB_TLS_SLOT, 0x24);
    // CWEDatabase 布局（增补面1 字节化；勘正主文「+2/+0x49/+0x47」误读）。
    assert_eq!(CWEDB_NAME_FIELD, 0x8);
    assert_eq!(CWEDB_DB_HANDLE_FIELD, 0x4);
    assert_eq!(CWEDB_KEY_HDBFIELD_FIELD, 0x11c);
    assert_eq!(CWEDB_KEY_NAME_FIELD, 0x124);
    assert_eq!(CWEDB_AUX_STRIDE, 0x108);
    assert_eq!(CWEDB_FIELD_STRIDE, 0x6c);
}

// ---------------------------------------------------------------------------
// ⑤ 消费环/地图侧链调用边 + 双相位分流
// ---------------------------------------------------------------------------

#[test]
fn loop_edges_and_dispatch() {
    use objdata::*;
    assert_eq!(LOOP_EDGES.len(), 12);
    // (from,to) 全唯一。
    let mut pairs: Vec<(u32, u32)> = LOOP_EDGES.iter().map(|e| (e.from, e.to)).collect();
    pairs.sort_unstable();
    pairs.dedup();
    assert_eq!(pairs.len(), 12);
    assert!(LOOP_EDGES.iter().all(|e| in_text(e.from) && in_text(e.to)));
    // 走查引擎为两链公共汇合点（恰两条入边：走查壳+地图侧壳）。
    let to_engine = LOOP_EDGES.iter().filter(|e| e.to == FN_WALK_ENGINE).count();
    assert_eq!(to_engine, 2);
    // 消费环可达性：入口沿边到走查引擎。
    let mut reach = vec![FN_CONSUMER_ENTRY];
    loop {
        let before = reach.len();
        for e in LOOP_EDGES {
            if reach.contains(&e.from) && !reach.contains(&e.to) {
                reach.push(e.to);
            }
        }
        if reach.len() == before {
            break;
        }
    }
    assert!(reach.contains(&FN_WALK_ENGINE));
    assert!(reach.contains(&FN_APPLY_PHASE));
    assert!(reach.contains(&FN_PARSE_PHASE));
    // 地图侧链从宿主可达走查引擎与回调。
    let mut reach2 = vec![FN_MAPSIDE_HOST];
    loop {
        let before = reach2.len();
        for e in LOOP_EDGES {
            if reach2.contains(&e.from) && !reach2.contains(&e.to) {
                reach2.push(e.to);
            }
        }
        if reach2.len() == before {
            break;
        }
    }
    for target in [
        FN_MAPSIDE_SHELL,
        FN_MAPSIDE_PREP,
        FN_WALK_ENGINE,
        FN_MAPSIDE_CALLBACK,
        FN_MAP_MERGE,
        FN_MAP_BASE,
    ] {
        assert!(reach2.contains(&target), "地图侧链不可达 {target:#x}");
    }
    // 挂载形状：走查壳 vt+0x10 挂回调；地图侧壳 vt+0x68 实参传入回调（勘正二）。
    assert!(LOOP_EDGES
        .iter()
        .any(|e| e.kind == EdgeKind::VtInstall(0x10)
            && e.from == FN_CUSTOM_WALK_SHELL
            && e.to == FN_CUSTOM_WALK_CALLBACK));
    assert!(LOOP_EDGES
        .iter()
        .any(|e| e.kind == EdgeKind::VtArg(MAPSIDE_DRIVE_VT_OFF)
            && e.from == FN_MAPSIDE_SHELL
            && e.to == FN_MAPSIDE_CALLBACK));
    assert_eq!(MAPSIDE_DRIVE_VT_OFF, 0x68);
    assert_eq!(MAPSIDE_GATE_VT_OFF, 0x58);
    assert_eq!(MAPSIDE_TAIL_VT_OFF, 0x90);
    assert_eq!(MAPSIDE_FLAG_FIELD, 0x9c);
    // 双相位分流原语。
    assert_eq!(consumer_callback_target(true), FN_APPLY_PHASE);
    assert_eq!(consumer_callback_target(false), FN_PARSE_PHASE);
    assert_eq!(mapsid_callback_target(true), FN_MAP_MERGE);
    assert_eq!(mapsid_callback_target(false), FN_MAP_BASE);
    // 勘正一锚：自定义对象走查壳 ≠ .wts 串表装载体（另体，0x6f6d7e70）。
    assert_ne!(FN_CUSTOM_WALK_SHELL, WTS_LOADER_VA);
    assert_eq!(WTS_LOADER_VA - FN_CUSTOM_WALK_SHELL, 0x20);
    assert_eq!(CUSTOM_WALK_HOOK_VT_OFF, 0x10);
}

// ---------------------------------------------------------------------------
// ⑥ Game.dll 字节锚（哈希门 + cmov 段/getter 七体/描述符表七槽/串锚）
// ---------------------------------------------------------------------------

#[test]
fn game_dll_byte_anchors() {
    use objdata::*;
    let path = Path::new(CORPUS).join("Game.dll");
    assert!(path.exists(), "缺基准目标 Game.dll");
    let data = std::fs::read(&path).expect("Game.dll 读取失败");
    assert_eq!(hex(&sha256(&data)), GAME_DLL_SHA256, "Game.dll 身份门");
    let image = PeImage::parse(&data).expect("PE 解析");

    fn bytes_at<'a>(image: &'a PeImage, va: u32, n: usize) -> &'a [u8] {
        let rva = image.va_to_rva(va).expect("VA→RVA");
        image.read(rva, n).expect("段内读")
    }
    fn u32_at(image: &PeImage, va: u32) -> u32 {
        u32::from_le_bytes(bytes_at(image, va, 4).try_into().unwrap())
    }
    let cstr_at = |va: u32, want: &str, what: &str| {
        let rva = image.va_to_rva(va).expect("VA→RVA");
        assert_eq!(
            image.cstr(rva, 64).unwrap_or(""),
            want,
            "{what} 锚 @{va:#x}"
        );
    };

    // cmov 段 24B 逐字节（§B1）。
    assert_eq!(
        bytes_at(&image, CMOV_SEG_VA, 24),
        &CMOV_SEG[..],
        "cmov 段字节与证据档不符"
    );
    // 失败面汇编：CALL FUN_6f048c10 → TEST EAX,EAX → JZ 0x6f17c131（动态解码）。
    let call = bytes_at(&image, SELECTOR_READ_CALL_SITE, 5);
    assert_eq!(call[0], 0xe8, "读档站应起于 CALL rel32");
    let rel = i32::from_le_bytes(call[1..5].try_into().unwrap());
    assert_eq!(
        (SELECTOR_READ_CALL_SITE as i64 + 5 + rel as i64) as u32,
        FN_READ_BLOCK,
        "读档站 CALL 目标"
    );
    let jcc = bytes_at(&image, SELECTOR_READ_CALL_SITE + 5, 8);
    assert_eq!(&jcc[..2], &[0x85, 0xc0], "TEST EAX,EAX");
    assert_eq!(&jcc[2..4], &[0x0f, 0x84], "JZ rel32");
    let rel = i32::from_le_bytes(jcc[4..8].try_into().unwrap());
    // JZ rel32 起于读档站+7（CALL 5B+TEST 2B），指令终点=+13。
    assert_eq!(
        (SELECTOR_READ_CALL_SITE as i64 + 13 + rel as i64) as u32,
        SELECTOR_FAIL_FALLTHROUGH,
        "读档失败 JZ 落点"
    );
    // getter 七体：`mov eax,imm32; ret`（return &扩展名串槽）。
    for r in &DESCRIPTOR_RECORDS {
        let body = bytes_at(&image, r.getter, GETTER_BODY_LEN);
        assert_eq!(body[0], 0xb8, "{} getter 应起于 mov eax,imm32", r.ext);
        assert_eq!(body[5], 0xc3, "{} getter 应终于 ret", r.ext);
        assert_eq!(
            u32::from_le_bytes(body[1..5].try_into().unwrap()),
            r.ext_slot_va,
            "{} getter imm32 应指向其串槽",
            r.ext
        );
        // 串槽内容=扩展名字面。
        cstr_at(r.ext_slot_va, r.ext, &format!("扩展名槽 {}", r.ext));
    }
    // 扩展名槽表六项 + 内嵌两项 + 负邻（其后 'Human' 非本表）。
    for (ext, va) in &EXT_TABLE {
        cstr_at(*va, ext, "扩展名槽表");
    }
    for (ext, va) in &INLINE_EXT_SLOTS {
        cstr_at(*va, ext, "内嵌扩展名槽");
    }
    cstr_at(EXT_TABLE_VA + 6 * EXT_TABLE_STRIDE, "Human", "表尾负邻");
    // 描述符表七槽字节对合（+0x00/+0x04/+0x0c/+0x10/+0x14 五列；+0x08/+0x18..+0x24
    // 未决9 不对合）。
    for r in &DESCRIPTOR_RECORDS {
        assert_eq!(u32_at(&image, r.base), r.col, "{} +0x00 COL", r.ext);
        assert_eq!(
            u32_at(&image, r.base + 0x04),
            r.ctor,
            "{} +0x04 ctor",
            r.ext
        );
        assert_eq!(
            u32_at(&image, r.base + 0x0c),
            r.thunk_standard,
            "{} +0x0c 标准库 thunk",
            r.ext
        );
        assert_eq!(
            u32_at(&image, r.base + 0x10),
            r.thunk_custom,
            "{} +0x10 自定义库 thunk",
            r.ext
        );
        assert_eq!(
            u32_at(&image, r.base + 0x14),
            r.getter,
            "{} +0x14 getter",
            r.ext
        );
    }
    // 消费环入口 "war3map" 引用站（push imm32 → STR_WAR3MAP）。
    let push = bytes_at(&image, CONSUMER_ENTRY_WAR3MAP_SITE, 5);
    assert_eq!(push[0], 0x68, "入口引用站应起于 push imm32");
    assert_eq!(
        u32::from_le_bytes(push[1..5].try_into().unwrap()),
        STR_WAR3MAP,
        "入口 push imm32 应指向 \"war3map\" 串"
    );
    // 串锚族（Database.cpp 域/描述符表前导/拼名装载体）。
    cstr_at(STR_HDATABASE, "HDATABASE", "分配标签");
    cstr_at(STR_SLK_EXT, ".slk", "选择器扩展名");
    cstr_at(STR_DB_EXT, ".db", "选择器扩展名");
    cstr_at(STR_HDBENTRY, "HDBENTRY", "句柄型名");
    cstr_at(STR_DATABASE_CPP, "Database.cpp", "PDB 锚");
    cstr_at(STR_CACHE_ABILITY_DATA, "CacheAbilityData", "描述符表前导");
    cstr_at(STR_WAR3MAP, "war3map", "拼名基名");
    cstr_at(STR_FMT_SSS, "%s%s", "拼名格式串");
    cstr_at(STR_WAR3CAMPAIGN, "war3campaign", "战役基名");
    cstr_at(
        STR_UNITS_ABILITYDATA,
        "Units\\AbilityData",
        "AbilityDB 主档串",
    );
    cstr_at(CSLK_DATABASE_RTTI_VA, ".?AVCSLKDatabase@@", "RTTI 串");
}

// ---------------------------------------------------------------------------
// ⑥b 七记录类 DB 懒单例 getter 面 PE 直读机械对拍（E-0340EV 增补二十五⑦，
//    WSIM-W31/R336 消费落码；权威＝probe_wsim_ev35_static.py 摘要 P10/P11
//    ＋raw ev35b-b 在库；哈希门同 game_dll_byte_anchors）
// ---------------------------------------------------------------------------

#[test]
fn db_getter_pins_ev35_seven_record_db() {
    use objdata::*;
    let path = Path::new(CORPUS).join("Game.dll");
    assert!(path.exists(), "缺基准目标 Game.dll");
    let data = std::fs::read(&path).expect("Game.dll 读取失败");
    assert_eq!(hex(&sha256(&data)), GAME_DLL_SHA256, "Game.dll 身份门");
    let image = PeImage::parse(&data).expect("PE 解析");

    fn bytes_at<'a>(image: &'a PeImage, va: u32, n: usize) -> &'a [u8] {
        let rva = image.va_to_rva(va).expect("VA→RVA");
        image.read(rva, n).expect("段内读")
    }
    fn u32_at(image: &PeImage, va: u32) -> u32 {
        u32::from_le_bytes(bytes_at(image, va, 4).try_into().unwrap())
    }
    let contains_dword = |body: &[u8], val: u32, what: &str, va: u32| {
        let pat = val.to_le_bytes();
        assert!(
            body.windows(4).any(|w| w == pat),
            "{what} imm32 {val:#x} 未现于 getter 体 @{va:#x}"
        );
    };

    assert_eq!(DB_GETTER_PINS.len(), 7);
    // 表面自洽：七名=标准带七 DB 行（CBuffMetaDB 不在）；getter/DAT 全唯一。
    for p in &DB_GETTER_PINS {
        let band = db_by_name(p.db_name).expect("标准带行");
        assert_ne!(p.db_name, "CBuffMetaDB");
        let body = bytes_at(&image, p.getter_va, 133); // 同构 133B/5 块 SEH 族
                                                       // E8 站普查：ctor 恰一站（与标准带行交叉互锁）＋Ordinal_401(0x6f120628)
                                                       // 恰一站＝P10 `call 0x6f120628`。
        let mut ctor_hits = 0usize;
        let mut ord_hits = 0usize;
        for i in 0..=body.len() - 5 {
            if body[i] != 0xe8 {
                continue;
            }
            let rel = i32::from_le_bytes(body[i + 1..i + 5].try_into().unwrap());
            let target = (p.getter_va as i64 + i as i64 + 5 + rel as i64) as u32;
            if target == band.ctor {
                ctor_hits += 1;
            }
            if target == 0x6f12_0628 {
                ord_hits += 1;
            }
        }
        assert_eq!(ctor_hits, 1, "{} getter ctor 站数", p.db_name);
        assert_eq!(ord_hits, 1, "{} getter Ordinal_401 站数", p.db_name);
        // imm32 面四钉：DAT 槽 / 源串 VA / WEUtilities.cpp 行号 / 分配尺寸。
        contains_dword(body, p.dat_slot_va, "DAT 槽", p.getter_va);
        contains_dword(body, 0x6fa5_7448, "src 串", p.getter_va);
        contains_dword(body, p.src_line, "源行号", p.getter_va);
        contains_dword(body, p.alloc_bytes, "分配尺寸", p.getter_va);
        // RTTI 链机械走查：vt−4→COL→+12→TD→+8 cstr=类名（P11）。
        let col = u32_at(&image, p.vt_va - 4);
        let td = u32_at(&image, col + 12);
        let rva = image.va_to_rva(td + 8).expect("TD+8 VA→RVA");
        let want = format!(".?AV{}@@", p.db_name);
        assert_eq!(
            image.cstr(rva, 64).unwrap_or(""),
            want,
            "{} RTTI 类名",
            p.db_name
        );
    }
    // getter/DAT/vt 全唯一（七体互异）。
    let mut uniq: Vec<u32> = DB_GETTER_PINS
        .iter()
        .flat_map(|p| [p.getter_va, p.dat_slot_va, p.vt_va])
        .collect();
    uniq.sort_unstable();
    uniq.dedup();
    assert_eq!(uniq.len(), 21);
    // 分配尺寸 census：0x1f0×5（Unit/Item/Ability/Buff/Upgrade）＋0x200
    // （Destructable）＋0x210（Doodad）＝增补二十五⑦。
    let f1f0 = DB_GETTER_PINS
        .iter()
        .filter(|p| p.alloc_bytes == 0x1f0)
        .count();
    assert_eq!(f1f0, 5);
    assert_eq!(db_getter_pin("CDestructableDB").alloc_bytes, 0x200);
    assert_eq!(db_getter_pin("CDoodadDB").alloc_bytes, 0x210);
    // EV34③ 跳表 getter 目标全在本表（表型1..5 同宿 CUnitDB getter）。
    let jump_targets = [
        ("CUnitDB", 0x6f70_6020), // 型 1..5
        ("CItemDB", 0x6f70_4510),
        ("CAbilityDB", 0x6f70_04d0),
        ("CBuffDB", 0x6f70_0b90),
        ("CDestructableDB", 0x6f70_2730),
        ("CDoodadDB", 0x6f70_2ac0),
        ("CUpgradeDB", 0x6f70_61b0),
    ];
    for (name, getter) in jump_targets {
        assert_eq!(db_getter_pin(name).getter_va, getter, "{name} 跳表 getter");
    }
}

// ---------------------------------------------------------------------------
// ⑦ 六图对象数据在档矩阵（语料观察；可读取口径；不对引擎行为下断言）
// ---------------------------------------------------------------------------

#[test]
fn six_map_objdata_presence_matrix() {
    use objdata::*;
    // 探查名 = 描述符表七扩展名 → "war3map"+ext（模块表 ↔ 语料探查面互锁）。
    let probe_names: Vec<String> = DESCRIPTOR_RECORDS
        .iter()
        .map(|r| format!("war3map{}", r.ext))
        .collect();
    {
        let mut sorted = probe_names.clone();
        sorted.sort();
        assert_eq!(
            sorted,
            vec![
                "war3map.w3a",
                "war3map.w3b",
                "war3map.w3d",
                "war3map.w3h",
                "war3map.w3q",
                "war3map.w3t",
                "war3map.w3u",
            ]
        );
    }
    for s in SAMPLES {
        let blob = container_bytes(s);
        let tmp = std::env::temp_dir().join(format!("objdata_e0229_{}.tmp", s.disp));
        std::fs::write(&tmp, &blob).expect("临时容器写盘");
        let mut map = MapArchive::open(&tmp).expect("打开");
        for name in &probe_names {
            // 可读取口径（mapload_e0212 同口径：条目存在≠可读取）。
            // 本断言只登记语料在档/缺席观察；缺档时引擎侧行为不在本面下断言。
            let expect = s.present.contains(&name.as_str());
            assert_eq!(
                map.read(name.as_bytes()).is_ok(),
                expect,
                "{}: 对象数据在档矩阵（可读取口径）不符 @ {name}",
                s.disp
            );
        }
        let _ = std::fs::remove_file(&tmp);
    }
}

/// SLK 剖面名白名单与 w3u 布局常量（e0229 增补四 H-1/H-2 消费）。
#[test]
fn slk_profile_whitelist_and_w3u_layout_consts() {
    assert_eq!(war3::objdata::SLK_PROFILE_WHITELIST.len(), 12);
    assert_eq!(war3::objdata::SLK_PROFILE_WHITELIST[0], "Profile");
    assert_eq!(war3::objdata::SLK_PROFILE_WHITELIST[11], "UpgradeData");
    // 与七数据库标准带交叉（CUnitDB 四辅 SLK=UnitData 域互证）。
    assert!(war3::objdata::SLK_PROFILE_WHITELIST.contains(&"UnitData"));
    assert_eq!(war3::objdata::W3U_RECORD_HEADER_BYTES, 24);
    assert_eq!(war3::objdata::W3U_MOD_ENTRY_BYTES, 1048);
}

/// w3u 文件解析×Human01 语料对拍（e0229 增补四/五 消费）。辅对门
/// （vt+0x14 语义未证）由两假设语料裁决：命中精确 EOF 者为实证形。
#[test]
fn w3u_parse_human01_corpus() {
    use war3::objdata::{parse_w3u, W3uValue};
    let sample = SAMPLES
        .iter()
        .find(|s| s.disp == "roc-campaign-Human01")
        .expect("Human01 样本");
    let blob = container_bytes(sample);
    let tmp = std::env::temp_dir().join("objdata_e0229_w3u.tmp");
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    let mut map = MapArchive::open(&tmp).expect("打开");
    let w3u = map.read(b"war3map.w3u").expect("Human01 应有 war3map.w3u");
    let _ = std::fs::remove_file(&tmp);
    // 两假设裁决：extended∈{false,true} 恰一命中精确 EOF。
    let mut hits = Vec::new();
    for ext in [false, true] {
        match parse_w3u(&w3u, ext) {
            Ok(f) => hits.push((ext, f)),
            Err(e) => println!(
                "W3U-HUMAN01 rejected ext={}: consumed={} / {} ({})",
                ext,
                e.consumed,
                w3u.len(),
                e.reason
            ),
        }
    }
    assert_eq!(hits.len(), 1, "恰一假设命中（实得 {}）", hits.len());
    let (ext, file) = hits.pop().unwrap();
    println!(
        "W3U-HUMAN01 gate={} version={} orig={} custom={}",
        ext,
        file.version,
        file.original.len(),
        file.custom.len()
    );
    // 结构断言（语料钉值登记：变更语料须复核）。
    assert_eq!(file.version, 1, "ROC 战役图版本 1");
    assert_eq!(
        file.original.len(),
        11,
        "原版表 11 记录（Human01 语料钉值）"
    );
    assert_eq!(file.custom.len(), 28, "修改表 28 记录（Human01 语料钉值）");
    for r in file.custom.iter() {
        assert!(r.mods.iter().all(|m| m.vtype <= 3));
        // modId/objId fourCC 可打印性（语料机械校验）。
        for ch in r.obj_id.to_le_bytes() {
            assert!(ch.is_ascii_graphic(), "objId 非四字符：{:#x}", r.obj_id);
        }
        for m in r.mods.iter() {
            for ch in m.id.to_le_bytes() {
                assert!(ch.is_ascii_graphic(), "modId 非四字符：{:#x}", m.id);
            }
        }
    }
    // 值面抽查：至少一条串值与一条数值值在档（语料形态）。
    let has_str = file
        .custom
        .iter()
        .any(|r| r.mods.iter().any(|m| matches!(m.value, W3uValue::Str(_))));
    let has_num = file.custom.iter().any(|r| {
        r.mods
            .iter()
            .any(|m| matches!(m.value, W3uValue::Int(_) | W3uValue::Real(_)))
    });
    assert!(has_str && has_num, "值面两形态应在档");
}

/// w3u 族解析×DotA 三对象档（TFT 形态：extended 假设在 v2 语的裁决）。
#[test]
fn w3u_parse_dota_object_files() {
    use war3::objdata::parse_w3u;
    let sample = SAMPLES
        .iter()
        .find(|s| s.disp == "custom-DotA683d")
        .unwrap();
    let blob = container_bytes(sample);
    let tmp = std::env::temp_dir().join("objdata_e0229_dota.tmp");
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    let mut map = MapArchive::open(&tmp).expect("打开");
    let _ = std::fs::remove_file(&tmp);
    for name in ["war3map.w3b", "war3map.w3d", "war3map.w3a"] {
        let bytes = map.read(name.as_bytes()).expect("DotA 应有 {name}");
        let mut hits = Vec::new();
        for ext in [false, true] {
            if let Ok(f) = parse_w3u(&bytes, ext) {
                hits.push((ext, f));
            }
        }
        assert_eq!(hits.len(), 1, "{name}: 恰一假设命中");
        let (ext, file) = hits.pop().unwrap();
        println!(
            "W3U-DOTA {name} gate={} ver={} orig={} custom={}",
            ext,
            file.version,
            file.original.len(),
            file.custom.len()
        );
        // 语料钉值登记：TFT 版本；**同版本门不一致=辅对门按对象库类型**
        // （vt+0x14 各库虚实现不同——语料级发现：w3b 关/w3d·w3a 开）。
        assert!(
            file.version >= 2,
            "{name}: TFT 形态版本 ≥2（实得 {}）",
            file.version
        );
        let expected_gate = match name {
            "war3map.w3b" => false,
            _ => true,
        };
        assert_eq!(ext, expected_gate, "{name}: 门形态（语料钉值）");
        let (eo, ec) = match name {
            "war3map.w3b" => (2, 8),
            "war3map.w3d" => (29, 4),
            _ => (1364, 0),
        };
        assert_eq!(
            (file.original.len(), file.custom.len()),
            (eo, ec),
            "{name} 双表钉值"
        );
    }
}

/// HDB CRUD 五体契约常量（e0229 增补十消费；66+ 带估勘正=恰五体）。
#[test]
fn hdb_crud_five_body_consts() {
    use war3::objdata::*;
    // 五体地址带内单调（Database.cpp CRUD 带 0x6f17bc..0x6f17dd）。
    let mut vas = [
        FN_HDBENTRY_WRAP_A,
        FN_HDBENTRY_WRAP_B,
        FN_HDB_GETORCREATE_A,
        FN_HDB_GETORCREATE_B,
        FN_HDBFIELD_BUILDER,
    ];
    vas.sort_unstable();
    assert!(vas.windows(2).all(|w| w[0] < w[1]), "五体互异");
    assert!(vas.iter().all(|v| (0x6f17_b000..0x6f17_e000).contains(v)));
}

// ---------------------------------------------------------------------------
// ⑧ 辅对门双假设裁决（e0229 增补四/五/六 消费：auto 裁决 + 语料钉值门表）
// ---------------------------------------------------------------------------

/// 语料钉值门表自检 + 语料档 auto 裁决对拍（裁决门 ≡ 钉值门；双表计数钉值复核）。
#[test]
fn w3u_auto_gate_corpus_adjudication() {
    use war3::objdata::{corpus_aux_gate, parse_object_file_auto};
    // 钉值门表（e0229 消费注记一/二+对象接入窗刀2 语料扩展；.w3h/.w3q 零样本）。
    assert_eq!(corpus_aux_gate(".w3u"), Some(false));
    assert_eq!(corpus_aux_gate(".w3t"), Some(false));
    assert_eq!(corpus_aux_gate(".w3b"), Some(false));
    assert_eq!(corpus_aux_gate(".w3d"), Some(true));
    assert_eq!(corpus_aux_gate(".w3a"), Some(true));
    for zero in [".w3h", ".w3q", ".w3x", "w3u"] {
        assert_eq!(corpus_aux_gate(zero), None, "{zero} 应未知");
    }
    // 语料档：auto 裁决门 ≡ 钉值门（裁决面运行时化=既有对拍方法论）。
    // disp=None → War3x.mpq 按名提取（TFT 官方样例图，刀2 语料扩展）。
    struct Case {
        disp: Option<&'static str>,
        war3x_name: &'static str,
        ext: &'static str,
        name: &'static str,
        ver: u32,
        orig: usize,
        custom: usize,
    }
    let cases = [
        Case {
            disp: Some("roc-campaign-Human01"),
            war3x_name: "",
            ext: ".w3u",
            name: "war3map.w3u",
            ver: 1,
            orig: 11,
            custom: 28,
        },
        Case {
            disp: Some("custom-DotA683d"),
            war3x_name: "",
            ext: ".w3b",
            name: "war3map.w3b",
            ver: 2,
            orig: 2,
            custom: 8,
        },
        Case {
            disp: Some("custom-DotA683d"),
            war3x_name: "",
            ext: ".w3d",
            name: "war3map.w3d",
            ver: 2,
            orig: 29,
            custom: 4,
        },
        Case {
            disp: Some("custom-DotA683d"),
            war3x_name: "",
            ext: ".w3a",
            name: "war3map.w3a",
            ver: 2,
            orig: 1364,
            custom: 0,
        },
        // 刀2 语料扩展（TFT 官方样例图；**w3t 首两样本门=关**、w3a v1 带辅对
        // =门≠版本再实证、TFT w3u 亦关——三样本跨 ROC/TFT）。
        Case {
            disp: None,
            war3x_name: "(4)Monolith.w3x",
            ext: ".w3u",
            name: "war3map.w3u",
            ver: 1,
            orig: 38,
            custom: 34,
        },
        Case {
            disp: None,
            war3x_name: "(4)Monolith.w3x",
            ext: ".w3t",
            name: "war3map.w3t",
            ver: 1,
            orig: 0,
            custom: 1,
        },
        Case {
            disp: None,
            war3x_name: "(4)Monolith.w3x",
            ext: ".w3a",
            name: "war3map.w3a",
            ver: 1,
            orig: 2,
            custom: 7,
        },
        Case {
            disp: None,
            war3x_name: "(8)AzureTowerDefense.w3x",
            ext: ".w3u",
            name: "war3map.w3u",
            ver: 1,
            orig: 95,
            custom: 96,
        },
        Case {
            disp: None,
            war3x_name: "(8)AzureTowerDefense.w3x",
            ext: ".w3t",
            name: "war3map.w3t",
            ver: 1,
            orig: 34,
            custom: 3,
        },
        Case {
            disp: None,
            war3x_name: "(8)AzureTowerDefense.w3x",
            ext: ".w3a",
            name: "war3map.w3a",
            ver: 1,
            orig: 5,
            custom: 0,
        },
    ];
    let crypt = war3::mpq::CryptTable::new();
    for case in &cases {
        let bytes = match case.disp {
            Some(disp) => {
                let sample = SAMPLES.iter().find(|s| s.disp == disp).expect("样本");
                let blob = container_bytes(sample);
                let tmp = std::env::temp_dir().join("objdata_e0229_auto.tmp");
                std::fs::write(&tmp, &blob).expect("临时容器写盘");
                let mut map = MapArchive::open(&tmp).expect("打开");
                let b = map
                    .read(case.name.as_bytes())
                    .unwrap_or_else(|e| panic!("{} 提取失败: {e}", case.name));
                let _ = std::fs::remove_file(&tmp);
                b
            }
            None => {
                let src = Path::new(CORPUS).join("War3x.mpq");
                assert!(src.exists(), "缺基准语料 War3x.mpq");
                let mut archive = war3::mpq::Archive::open(&src).expect("War3x.mpq 打开失败");
                let blob = archive
                    .read_file(&crypt, case.war3x_name.as_bytes())
                    .unwrap_or_else(|e| panic!("{} 提取失败: {e}", case.war3x_name));
                let tmp = std::env::temp_dir().join("objdata_e0229_auto2.tmp");
                std::fs::write(&tmp, &blob).expect("临时容器写盘");
                let mut map = MapArchive::open(&tmp).expect("打开");
                let b = map
                    .read(case.name.as_bytes())
                    .unwrap_or_else(|e| panic!("{} 提取失败: {e}", case.name));
                let _ = std::fs::remove_file(&tmp);
                b
            }
        };
        let parsed = parse_object_file_auto(&bytes)
            .unwrap_or_else(|e| panic!("{} auto 裁决失败: {e:?}", case.name));
        let pinned = corpus_aux_gate(case.ext).expect("钉值门");
        assert_eq!(
            parsed.extended, pinned,
            "{}（{}）: auto 裁决门应 ≡ 语料钉值门",
            case.name, case.war3x_name
        );
        assert!(
            !parsed.gate_indifferent,
            "{}（{}）: 有修改条目非同构形",
            case.name, case.war3x_name
        );
        assert_eq!(
            parsed.file.version, case.ver,
            "{}（{}）version",
            case.name, case.war3x_name
        );
        assert_eq!(
            (parsed.file.original.len(), parsed.file.custom.len()),
            (case.orig, case.custom),
            "{}（{}）双表钉值",
            case.name,
            case.war3x_name
        );
    }
}

/// 合成面四态 + 结构化错误三型（auto 裁决四态机 + parse 错误面，不 panic）。
#[test]
fn w3u_auto_synthetic_outcomes() {
    use war3::objdata::{parse_object_file_auto, parse_w3u, W3uValue};
    fn u32s(vals: &[u32]) -> Vec<u8> {
        vals.iter().flat_map(|v| v.to_le_bytes()).collect()
    }
    fn fourcc(s: &str) -> u32 {
        u32::from_le_bytes(s.as_bytes().try_into().unwrap())
    }
    // (a) 门不可分辨：零修改条目 12B（ver=0/双计数 0）——两假设逐字节同步。
    let empty = u32s(&[0, 0, 0]);
    let p = parse_object_file_auto(&empty).expect("空档应可裁");
    assert!(p.gate_indifferent);
    assert!(!p.extended, "同构形门值不承载语义（缺省记门关）");
    assert_eq!(
        (p.file.version, p.file.original.len(), p.file.custom.len()),
        (0, 0, 0)
    );

    // (b) 歧义档：双门均精确 EOF 且结构相异。构造=ver=1 单记录单 string 条目，
    //     门关读串 "ABCDEFGHhi"（10B+NUL）/门开读辅对 8B+串 "hi"（2B+NUL），
    //     两视各 47B 精确 EOF。
    let mut amb = Vec::new();
    amb.extend_from_slice(&u32s(&[1, 1, fourcc("nban"), 0, 1]));
    amb.extend_from_slice(&u32s(&[fourcc("namz"), 3]));
    amb.extend_from_slice(b"ABCDEFGHhi\0"); // 门关=串值本体；门开=前 8B 辅对+串
    amb.extend_from_slice(&u32s(&[0, 0])); // 尾标 + count_b=0
    assert_eq!(amb.len(), 47, "构造自检：两视各 47B");
    // 双视各自确实单独成立（构造自检，非仅 auto 结论；count_a=1 → original 表）。
    assert!(matches!(
        parse_w3u(&amb, false).unwrap().original[0].mods[0].value,
        W3uValue::Str(ref s) if s == "ABCDEFGHhi"
    ));
    assert!(matches!(
        parse_w3u(&amb, true).unwrap().original[0].mods[0].value,
        W3uValue::Str(ref s) if s == "hi"
    ));
    let err = parse_object_file_auto(&amb).expect_err("歧义档应拒");
    assert_eq!(err.consumed, 47);
    assert!(err.reason.contains("歧义"), "拒因应含歧义：{}", err.reason);

    // (c) 双门皆拒：ver=0 单记录计数 1 但记录体缺（EOF）——保留推进更远错误面。
    let trunc = u32s(&[0, 1]);
    let err = parse_object_file_auto(&trunc).expect_err("双拒");
    assert!(err.reason.contains("双门假设皆拒"), "{}", err.reason);
    assert!(
        err.reason.contains('8'),
        "应含两 consumed 位：{}",
        err.reason
    );

    // (d) 未知条目类型（门关形，type=5）。
    let bad_type = u32s(&[0, 1, fourcc("hpea"), 1, 1, fourcc("namz"), 5, 0, 0]);
    let err = parse_w3u(&bad_type, false).expect_err("type=5 应拒");
    assert!(err.reason.contains("未知条目类型 5"), "{}", err.reason);

    // (e) 字符串无 NUL（type=3 + 无终止）。
    let no_nul = u32s(&[0, 1, fourcc("hpea"), 1, 1, fourcc("namz"), 3])
        .into_iter()
        .chain(b"abc".iter().copied())
        .collect::<Vec<_>>();
    let err = parse_w3u(&no_nul, false).expect_err("无 NUL 应拒");
    assert!(err.reason.contains("字符串无 NUL"), "{}", err.reason);

    // (f) 尾随字节（合法 12B + 4B 垃圾 → 未精确 EOF）。
    let trailing = u32s(&[0, 0, 0, 0]);
    let err = parse_w3u(&trailing, false).expect_err("尾随应拒");
    assert!(err.reason.contains("未精确 EOF"), "{}", err.reason);
}

/// 截断扫：Human01 真档全前缀（0..len）两门皆拒、不 panic、consumed≤前缀长
/// （完整档精确 EOF ⇒ 任何真前缀不可能满足全部计数——不变式）。
#[test]
fn w3u_truncation_sweep_never_panics() {
    use war3::objdata::parse_object_file_auto;
    let sample = SAMPLES
        .iter()
        .find(|s| s.disp == "roc-campaign-Human01")
        .unwrap();
    let blob = container_bytes(sample);
    let tmp = std::env::temp_dir().join("objdata_e0229_trunc.tmp");
    std::fs::write(&tmp, &blob).expect("临时容器写盘");
    let mut map = MapArchive::open(&tmp).expect("打开");
    let w3u = map.read(b"war3map.w3u").expect("Human01 w3u");
    let _ = std::fs::remove_file(&tmp);
    for cut in 0..w3u.len() {
        match parse_object_file_auto(&w3u[..cut]) {
            Ok(p) => panic!(
                "前缀 {}B 不应解析成功（完整档 {}B 精确 EOF 不变式破坏）gate={}",
                cut,
                w3u.len(),
                p.extended
            ),
            Err(e) => assert!(
                e.consumed <= cut,
                "consumed {} 越过前缀长 {cut}",
                e.consumed
            ),
        }
    }
}
