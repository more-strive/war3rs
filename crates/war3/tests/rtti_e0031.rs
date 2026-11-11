//! E-0031 证据检查：CGlueMgr/CAdManager vtable 与 RTTI 定位器（Game.dll `.rdata`）。
//!
//! 期望值取自 E-0004b（真 vtable 基址与构造汇编存储对）、E-0002（RTTI 类名全表）与
//! 本条现场只读转储，不从实现输出倒推。语料缺失=测试红，不跳过。

mod common;

use common::sha256;
use std::path::Path;
use war3::pe::PeImage;
use war3::rtti::{demangle_class_name, is_code, read_locator, read_vtable};

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

/// E-0004b 的构造汇编原始结果（`MOV [ESI],0x6f97c3f8` / `MOV [ESI+0xb4],0x6f97c4e0`）。
const CTOR_ASM_RAW: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/raw/out-20261110024036-p0-vtable5-4dph.json"
);
/// E-0002 RTTI 类名全表（Ghidra 侧独立抽取）。
const RTTI_NAMES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0002-rtti-all-classes.txt"
);

fn load() -> Vec<u8> {
    let path = Path::new(GAME_DLL);
    let data = std::fs::read(path).unwrap_or_else(|e| panic!("读不到 {}: {e}", path.display()));
    assert_eq!(
        hex(&sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll 摘要不符——证据基线已变"
    );
    data
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// `0x6f97c3f8`：57 代码槽 + 表尾 `0x6fa8018c`（COL 名 `CGlueMgr`，offset 0xb4）。
#[test]
fn gluemgr_vtable_57_slots() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE");
    let vt = read_vtable(&pe, 0x6f97_c3f8).expect("读 vtable");
    assert_eq!(vt.len(), 57, "槽数");
    assert_eq!(vt.slots.iter().filter(|v| is_code(&pe, **v)).count(), 57);
    for (i, s) in vt.slots.iter().enumerate() {
        assert_eq!(*s, vt.slot(i).unwrap(), "第 {i} 槽");
    }
    assert_eq!(vt.terminator_va, 0x6f97_c4dc, "表尾指针地址 = 基址+57*4");
    assert_eq!(vt.terminator, 0x6fa8_018c, "表尾指针");
    let col = vt.locator.expect("表尾应为 RTTI 定位器");
    assert_eq!(col.signature, 0);
    assert_eq!(col.offset, 0xb4, "COL offset（非布局判据，见下一条测试）");
    assert_eq!(col.cd_offset, 0);
    assert_eq!(col.type_descriptor.va, 0x6fb8_9eec);
    assert_eq!(col.type_descriptor.raw_name, ".?AVCGlueMgr@@");
    assert_eq!(col.type_descriptor.class_name, Some("CGlueMgr"));
    assert_eq!(col.class_hierarchy_va, 0x6fa8_0140);

    // E-0004b 已定的三槽语义锚（析构/渲染覆写/thunk）。
    assert_eq!(vt.slot(1), Some(0x6f2a_df70), "vt1 标量析构");
    assert_eq!(vt.slot(11), Some(0x6f2d_8110), "vt11 渲染覆写");
    assert_eq!(vt.slot(12), Some(0x6f2d_7e50), "vt12 thunk");
}

/// `0x6f97c4e0`：9 代码槽 + 表尾 `0x6fa801a0`（COL 名 `CAdManager`，offset 0）。
///
/// 这条**纠正 E-0004b**「副 vtable=0x6f97c4e0 属 CGlueMgr」的类归属：RTTI 说它是 CAdManager。
#[test]
fn admanager_vtable_9_slots() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE");
    let vt = read_vtable(&pe, 0x6f97_c4e0).expect("读 vtable");
    assert_eq!(vt.len(), 9, "槽数（E-0004b 记为 16 槽系扫描越界）");
    assert_eq!(vt.terminator, 0x6fa8_01a0);
    let col = vt.locator.expect("表尾应为 RTTI 定位器");
    assert_eq!(col.offset, 0);
    assert_eq!(col.type_descriptor.raw_name, ".?AVCAdManager@@");
    assert_eq!(col.type_descriptor.class_name, Some("CAdManager"));
    assert_eq!(col.class_hierarchy_va, 0x6fa8_01b4);
}

/// `0x6f97c508`：6 个代码指针后直接是 `__FILE__` 串 → **无 RTTI 定位器**。
///
/// 故不能断定它是 vtable（也可能是静态回调表）；E-0004b 所说「CAdManager.cpp 断言
/// 0x6f2cf9b0」正是本表第 3 槽。形态未定，只钉数据。
#[test]
fn six_slot_table_has_no_locator() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE");
    let vt = read_vtable(&pe, 0x6f97_c508).expect("读表");
    assert_eq!(vt.len(), 6);
    assert_eq!(
        vt.slots,
        vec![
            0x6f03_1fb0,
            0x6f2a_d600,
            0x6f056af0,
            0x6f2c_f9b0,
            0x6f0562e0,
            0x6f056300
        ]
    );
    assert_eq!(vt.terminator_va, 0x6f97_c520);
    assert_eq!(
        vt.terminator, 0x625c_3a64,
        "表尾不是指针而是 __FILE__ 串起始字节"
    );
    assert!(vt.locator.is_none(), "无 RTTI 定位器");
    // 该地址处确为 `d:\buildserver\…` 路径串（E-0004b「副表邻接暴露 CAdManager.cpp」同源）。
    let name = pe.cstr(pe.va_to_rva(0x6f97_c520).unwrap(), 128).unwrap();
    assert!(name.starts_with("d:\\buildserver\\"), "表尾串：{name}");
    assert!(name.ends_with(".h"), "表尾串应为头文件名：{name}");
}

/// **COL.offset 与构造函数存储偏移不一致**——本条最重要的勘定。
///
/// RTTI 侧：CGlueMgr 的 COL 写 `offset=0xb4`、CAdManager 的写 `offset=0`；
/// 构造函数侧（E-0004b 原始汇编）：`MOV [ESI],0x6f97c3f8`（CGlueMgr 表在 +0）、
/// `MOV [ESI+0xb4],0x6f97c4e0`（CAdManager 表在 +0xb4）。
/// 两侧正好对调，说明 `COL.offset` 只在某个最派生布局下成立（CGlueMgr 层次含 7 基类），
/// **不能单独用来判断对象布局**。布局以构造/使用点汇编为准。
#[test]
fn col_offset_contradicts_ctor_stores() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE");
    let glue = read_locator(&pe, 0x6fa8_018c).expect("CGlueMgr COL");
    let ad = read_locator(&pe, 0x6fa8_01a0).expect("CAdManager COL");
    assert_eq!(glue.type_descriptor.class_name, Some("CGlueMgr"));
    assert_eq!(glue.offset, 0xb4);
    assert_eq!(ad.type_descriptor.class_name, Some("CAdManager"));
    assert_eq!(ad.offset, 0);

    // 构造函数原始汇编（E-0004b 结果文件）：存储对与上述 offset 相反。
    let asm = std::fs::read_to_string(CTOR_ASM_RAW).unwrap_or_else(|e| {
        panic!("读不到 {CTOR_ASM_RAW}: {e}");
    });
    assert!(
        asm.contains("MOV dword ptr [ESI], 0x6f97c3f8"),
        "构造汇编缺 CGlueMgr 表存入 +0"
    );
    assert!(
        asm.contains("MOV dword ptr [ESI + 0xb4], 0x6f97c4e0"),
        "构造汇编缺 CAdManager 表存入 +0xb4"
    );
    // 表基址与 COL offset 对调：这一行就是矛盾本身，改任何一侧都会让本测试红。
    assert_ne!(
        glue.offset, 0,
        "CGlueMgr COL offset 若变 0，矛盾消失，需重核"
    );
    assert_ne!(
        ad.offset, 0xb4,
        "CAdManager COL offset 若变 0xb4，矛盾消失，需重核"
    );
}

/// 类名与 E-0002 的 RTTI 全表互证（Ghidra 侧抽取 vs 本实现 PE 解析）。
#[test]
fn class_names_match_e0002_rtti_dump() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE");
    let names = std::fs::read_to_string(RTTI_NAMES).unwrap_or_else(|e| {
        panic!("读不到 {RTTI_NAMES}: {e}");
    });
    for va in [0x6fa8_018c_u32, 0x6fa8_01a0] {
        let col = read_locator(&pe, va).unwrap_or_else(|| panic!("COL 0x{va:08x} 读取失败"));
        let raw = col.type_descriptor.raw_name;
        assert!(
            names.lines().any(|l| l.trim() == raw),
            "{raw} 不在 E-0002 RTTI 全表"
        );
    }
}

/// 反修饰只认 `. ?AV/. ?AU + 纯标识符 + @@`；模板/嵌套/限定名返回 `None`（不做近似）。
#[test]
fn demangling_is_conservative() {
    assert_eq!(demangle_class_name(".?AVCGlueMgr@@"), Some("CGlueMgr"));
    assert_eq!(
        demangle_class_name(".?AUAGILE_TYPE_DATA@@"),
        Some("AGILE_TYPE_DATA")
    );
    assert_eq!(
        demangle_class_name(".?AV?$InstanceGenerator@VCAgentWar3@@@@"),
        None
    );
    assert_eq!(
        demangle_class_name(".?AV?$TSHashTable@UPrefString@@VHASHKEY_NONE@@@@"),
        None
    );
    assert_eq!(demangle_class_name(".?AVOuter@Inner@@"), None);
    assert_eq!(demangle_class_name("CGlueMgr"), None);
    assert_eq!(demangle_class_name(".?AV@@"), None);
    assert_eq!(demangle_class_name(""), None);
}
