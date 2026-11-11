//! E-0030 证据检查：帧类型→工厂注册表（Game.dll `.rdata` 静态面）。
//!
//! 期望值取自 docs/EVIDENCE.md E-0016（注册表 `0x6f956ee8` 逐行清单、终哨/默认槽位置、
//! 类型串三池）与 E-0009（语料 23 帧型分布），不从实现输出倒推。语料缺失=测试红，不跳过。
//!
//! **计数勘误**：E-0016 正文写「32 型」，但其自身逐行清单为 33 行、地址自 `0x6f956ee8`
//! 步进 8 至 `0x6f956fe8` 亦为 33 槽。本测试以逐行为准（33），勘误见 E-0030 登记。

mod common;

use common::sha256;
use std::path::Path;
use war3::frametype::{DerivedType, FrameTypes, Resolved};
use war3::pe::PeImage;

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

/// E-0016 注册表逐行（注册序：BASE 首、SIMPLEMESSAGEFRAME 尾）。
const EXPECTED: [(&str, u32); 33] = [
    ("BASE", 0x6f0775a0),
    ("FRAME", 0x6f077620),
    ("CONTROL", 0x6f0776a0),
    ("BUTTON", 0x6f077720),
    ("SPRITE", 0x6f076820),
    ("MESSAGE", 0x6f077830),
    ("TEXT", 0x6f0777b0),
    ("BACKDROP", 0x6f0768a0),
    ("TEXTBUTTON", 0x6f076920),
    ("CHECKBOX", 0x6f0769a0),
    ("EDITBOX", 0x6f076a20),
    ("SLIDER", 0x6f076aa0),
    ("SCROLL", 0x6f076b20),
    ("SCROLLBAR", 0x6f076ba0),
    ("RADIOGROUP", 0x6f076c20),
    ("LISTBOXITEM", 0x6f076ca0),
    ("LISTBOX", 0x6f076da0),
    ("STATUSBAR", 0x6f076d20),
    ("HIGHLIGHT", 0x6f076e20),
    ("MODEL", 0x6f076ea0),
    ("DIALOG", 0x6f076f20),
    ("MENU", 0x6f076fa0),
    ("POPUPMENU", 0x6f077020),
    ("CHATDISPLAY", 0x6f0770a0),
    ("TEXTAREA", 0x6f077120),
    ("LISTBUTTON", 0x6f0771a0),
    ("SIMPLETOP", 0x6f077220),
    ("SIMPLEFRAME", 0x6f0772a0),
    ("SIMPLEGRID", 0x6f077320),
    ("SIMPLEBUTTON", 0x6f0773a0),
    ("SIMPLECHECKBOX", 0x6f077420),
    ("SIMPLESTATUSBAR", 0x6f0774a0),
    ("SIMPLEMESSAGEFRAME", 0x6f077520),
];

/// `0x6f9517e8` 起 7 条 16B 派生记录 `{派生名, 基名, 工厂, 0}`。
const EXPECTED_DERIVED: [(&str, &str, u32); 7] = [
    ("GLUEBUTTON", "BUTTON", 0x6f025f10),
    ("GLUETEXTBUTTON", "TEXTBUTTON", 0x6f025f90),
    ("GLUECHECKBOX", "CHECKBOX", 0x6f026010),
    ("GLUEPOPUPMENU", "POPUPMENU", 0x6f026090),
    ("GLUEEDITBOX", "EDITBOX", 0x6f026110),
    ("SLASHCHATBOX", "EDITBOX", 0x6f025e00),
    ("TIMERTEXT", "TEXT", 0x6f025e90),
];

/// E-0009 语料 23 帧型（按出现次数降序）。
const CORPUS_TYPES: [&str; 23] = [
    "TEXT",
    "BACKDROP",
    "FRAME",
    "GLUETEXTBUTTON",
    "GLUECHECKBOX",
    "POPUPMENU",
    "TEXTBUTTON",
    "MENU",
    "EDITBOX",
    "BUTTON",
    "SCROLLBAR",
    "SPRITE",
    "SIMPLEFRAME",
    "HIGHLIGHT",
    "DIALOG",
    "SLIDER",
    "TEXTAREA",
    "GLUEBUTTON",
    "CONTROL",
    "SIMPLEBUTTON",
    "MODEL",
    "SIMPLESTATUSBAR",
    "SIMPLECHECKBOX",
];

fn load() -> Vec<u8> {
    let path = Path::new(GAME_DLL);
    let data = std::fs::read(path).unwrap_or_else(|e| panic!("读不到 {}: {e}", path.display()));
    assert_eq!(
        hex(&sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll 摘要不符——证据基线已变，本测试的地址/取值前提失效"
    );
    data
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn registry(data: &[u8]) -> FrameTypes<'_> {
    let pe = PeImage::parse(data).expect("PE 解析");
    FrameTypes::parse(&pe).expect("帧类型注册表解析")
}

/// 直接按 VA 读 u32（绕过 API，用于核对表尾原始布局）。
fn raw_u32(data: &[u8], va: u32) -> u32 {
    let pe = PeImage::parse(data).expect("PE 解析");
    let rva = pe.va_to_rva(va).expect("VA 不在映像内");
    pe.read_u32(rva).expect("读取失败")
}

/// E-0016：32 槽逐行（实为 33 槽）名称/工厂/注册序全等。
#[test]
fn registry_rows_in_registration_order() {
    let data = load();
    let table = registry(&data);
    assert_eq!(table.types().len(), EXPECTED.len(), "条目数");
    for (i, (name, factory)) in EXPECTED.iter().enumerate() {
        let e = table.types()[i];
        assert_eq!(e.index, i, "第 {i} 项序号");
        assert_eq!(e.name, *name, "第 {i} 项名称");
        assert_eq!(e.factory_va, *factory, "第 {i} 项({name}) 工厂");
        assert_eq!(e.name_va > 0, true, "第 {i} 项({name}) 名称串指针非空");
        assert_eq!(
            e.slot_va,
            0x6f95_6ee8 + (i as u32) * 8,
            "第 {i} 项({name}) 槽地址"
        );
    }
}

/// 表尾原始布局：终哨 `{NULL, 0x189}`、默认槽 `{0x6f073bc0, 0}`、其后 `{0,0}`。
///
/// 终哨第二字段 0x189=393 的语义未取证（E-0016 未决），故只钉数据不解释。
#[test]
fn terminator_and_default_slot_layout() {
    let data = load();
    let table = registry(&data);
    assert_eq!(table.terminator_value(), 0x189, "终哨第二字段");
    assert_eq!(table.default_factory_va(), 0x6f073bc0, "默认/兜底工厂");
    assert_eq!(raw_u32(&data, 0x6f95_6ff0), 0, "终哨首字段为 NULL");
    assert_eq!(raw_u32(&data, 0x6f95_6ffc), 0, "默认槽第二字段");
    assert_eq!(raw_u32(&data, 0x6f95_7000), 0, "默认槽后一字");
    // 33 项 + 终哨 + 默认槽 = 0x6f956ee8..0x6f957000，随后为另一结构（未取证）。
    assert_eq!(0x6f95_6ee8 + 33 * 8, 0x6f95_6ff0, "表尾与终哨首尾相接");
}

/// E-0016：类型串三池归属——通用池 26、GLUE 区 6、散点 1（SCROLL）。
///
/// GLUE 区那 6 个串恰是派生表 7 条的**基名去重集**，两表共用同一批串（见下一条测试）。
#[test]
fn type_strings_pool_placement() {
    let data = load();
    let table = registry(&data);
    let mut general = 0;
    let mut glue = 0;
    let mut scatter = 0;
    for e in table.types() {
        match e.name_va {
            0x6f95_7d38..=0x6f95_7e57 => general += 1,
            0x6f95_1868..=0x6f95_18f4 => glue += 1,
            _ => {
                assert_eq!(
                    (e.name, e.name_va),
                    ("SCROLL", 0x6f95_6ba8),
                    "池外串只允许 SCROLL"
                );
                scatter += 1;
            }
        }
    }
    assert_eq!((general, glue, scatter), (26, 6, 1), "池分布");

    // 首末锚与 GLUE 区逐个串地址（E-0016 逐字面值）。
    let by_name = |n: &str| table.get(n).unwrap_or_else(|| panic!("缺 {n}")).name_va;
    assert_eq!(by_name("BASE"), 0x6f95_7d38, "通用池首串");
    assert_eq!(by_name("SIMPLEMESSAGEFRAME"), 0x6f95_7e48, "通用池末串");
    assert_eq!(by_name("BUTTON"), 0x6f95_1868);
    assert_eq!(by_name("TEXTBUTTON"), 0x6f95_1880);
    assert_eq!(by_name("CHECKBOX"), 0x6f95_189c);
    assert_eq!(by_name("POPUPMENU"), 0x6f95_18b8);
    assert_eq!(by_name("EDITBOX"), 0x6f95_18d0);
    assert_eq!(by_name("TEXT"), 0x6f95_18f4);
    assert_eq!(by_name("SCROLL"), 0x6f95_6ba8);
}

/// 派生表 7 条逐行；末字段恒 0（语义未证，只钉值）。
///
/// 串布局自证：`GLUE<基名>` 与 `<基名>` 在池里成对紧邻（5 条），串地址按
/// `align4(名地址 + 名长 + 1)` 相接；另 2 条不复用新串——`TIMERTEXT` 后仍紧邻 `TEXT`，
/// `SLASHCHATBOX` 直指上方已有的 `EDITBOX`（0x6f9518d0）。
#[test]
fn derived_records_seven_rows() {
    let data = load();
    let table = registry(&data);
    assert_eq!(table.derived().len(), EXPECTED_DERIVED.len(), "派生记录数");
    let name_va: [u32; 7] = [
        0x6f95_185c,
        0x6f95_1870,
        0x6f95_188c,
        0x6f95_18a8,
        0x6f95_18c4,
        0x6f95_18d8,
        0x6f95_18e8,
    ];
    let base_va: [u32; 7] = [
        0x6f95_1868,
        0x6f95_1880,
        0x6f95_189c,
        0x6f95_18b8,
        0x6f95_18d0,
        0x6f95_18d0,
        0x6f95_18f4,
    ];
    for (i, (name, base, factory)) in EXPECTED_DERIVED.iter().enumerate() {
        let d: DerivedType = table.derived()[i];
        assert_eq!(d.index, i);
        assert_eq!(d.name, *name, "第 {i} 条派生名");
        assert_eq!(d.base, *base, "第 {i} 条({name}) 基名");
        assert_eq!(d.factory_va, *factory, "第 {i} 条({name}) 工厂");
        assert_eq!(d.flags, 0, "第 {i} 条({name}) 末字段");
        assert_eq!(d.slot_va, 0x6f95_17e8 + (i as u32) * 16, "第 {i} 条槽地址");
        assert_eq!(d.name_va, name_va[i], "第 {i} 条({name}) 名串地址");
        assert_eq!(d.base_va, base_va[i], "第 {i} 条({name}) 基名串地址");
        if d.name.strip_prefix("GLUE") == Some(d.base) {
            let next = (d.name_va + d.name.len() as u32 + 1 + 3) & !3;
            assert_eq!(d.base_va, next, "第 {i} 条({name}) 名/基名串未紧邻");
        }
    }
}

/// 派生表形态自证：7/7 基名落在主表内；5 条 = `GLUE`+基名，另 2 条为独立名。
///
/// 这两条不是 `GLUE` 前缀（`SLASHCHATBOX`←EDITBOX、`TIMERTEXT`←TEXT），
/// 故 E-0016「GLUE 前缀 7 变体」的说法只对 5 条成立，计数 7 与实际一致。
#[test]
fn derived_bases_close_over_main_table() {
    let data = load();
    let table = registry(&data);
    let mut prefixed = 0;
    for d in table.derived() {
        assert!(
            table.get(d.base).is_some(),
            "派生 {} 的基名 {} 不在主表",
            d.name,
            d.base
        );
        if d.name.strip_prefix("GLUE") == Some(d.base) {
            prefixed += 1;
        }
    }
    assert_eq!(prefixed, 5, "GLUE+基名 命中数");
    // GLUE 区 6 串 = 派生表基名去重集（两表共用串池的结构证据）。
    let mut bases: Vec<&str> = table.derived().iter().map(|d| d.base).collect();
    bases.sort_unstable();
    bases.dedup();
    assert_eq!(
        bases,
        [
            "BUTTON",
            "CHECKBOX",
            "EDITBOX",
            "POPUPMENU",
            "TEXT",
            "TEXTBUTTON"
        ],
        "派生基名去重集"
    );
    let glue_pool: Vec<&str> = table
        .types()
        .iter()
        .filter(|e| (0x6f95_1868..=0x6f95_18f4).contains(&e.name_va))
        .map(|e| e.name)
        .collect();
    let mut glue_pool = glue_pool;
    glue_pool.sort_unstable();
    assert_eq!(glue_pool, bases, "GLUE 区串集合与派生基名集不等");
}

/// E-0009 语料 23 型全部可解析：20 条主表 + 3 条派生（GLUETEXTBUTTON/GLUECHECKBOX/GLUEBUTTON）。
///
/// 语料取自 war3.mpq（E-0007），注册表取自 Game.dll——两次独立抽取在此闭环，
/// 是「静态表读法正确」最硬的第三方约束。
#[test]
fn corpus_23_types_all_resolve() {
    let data = load();
    let table = registry(&data);
    let mut direct = 0;
    let mut derived = 0;
    for name in CORPUS_TYPES {
        match table.resolve(name) {
            Some(Resolved::Direct(t)) => {
                assert_eq!(t.name, name);
                direct += 1;
            }
            Some(Resolved::Derived(d)) => {
                assert_eq!(d.name, name);
                assert!(table.get(d.base).is_some(), "{name} 基名不在主表");
                derived += 1;
            }
            None => panic!("语料类型 {name} 在两张表中都查不到"),
        }
    }
    assert_eq!((direct, derived), (20, 3), "语料类型归属分布");
}

/// 查找契约：精确匹配（不做大小写折叠）。
///
/// FDF 语料里类型名全大写（E-0009 逐行），故精确匹配足以覆盖语料；但大小写是否由
/// `Ordinal_590` intern 侧折叠**未经证实**（E-0016/E-0019 未决），此处钉住当前契约。
#[test]
fn lookup_is_exact_match() {
    let data = load();
    let table = registry(&data);
    assert!(matches!(table.resolve("FRAME"), Some(Resolved::Direct(_))));
    assert!(matches!(
        table.resolve("GLUEBUTTON"),
        Some(Resolved::Derived(_))
    ));
    assert_eq!(table.resolve("Frame"), None, "大小写不折叠");
    assert_eq!(table.resolve("GLUE"), None, "前缀本身不是类型");
    assert_eq!(table.resolve(""), None);
    // 语料未出现的注册面类型仍可查（注册表是全集，非语料投影）。
    assert!(table.get("SIMPLETOP").is_some());
    assert!(table.get("TIMERTEXT").is_none(), "TIMERTEXT 只在派生表");
    assert_eq!(table.derived_count(), 7);
}
