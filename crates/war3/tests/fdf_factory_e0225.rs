//! E-0225 证据检查：FDF 工厂机制面（被调通道/IFD→包装桥接/+0x48 掩码/包装表/
//! 兜底表/重复属性守卫/bit==32 别名）。
//!
//! 期望值全部取自 docs/evidence/e0225.md（事实①-⑦）+ evidence/summaries/
//! e0225-factory-face.txt + raw（out-2026111305*-{e0225a,b,c,d}-*.json，构造体
//! OR 字面/FUN_6f090e30 体/FUN_6f078700 体/FUN_6f077a90 体逐行溯源）+ 探针
//! parsers/e0225-factory-face.out（DAT_6fb66230/0x6f95a4a0 全 dump、E8 扫描表）。
//! 活档锚全走 tests 直读 Game.dll 对拍，不从实现输出倒推。语料缺失=测试红，不跳过。
//!
//! 收口对合（e0225.md「待编排回填」）：E-0052 未决②（桥接链）=事实②④；E-0059
//! 未决⑤⑥（FUN_6f06aef0 对象=FRAMEHASHNODE 名查节点；+0x100 构建器槽=按型默认
//! 包装表 DAT_6fb66230+GLUE 换装+惰性解析）=事实②。勘误候选按档注记三条：
//! E-0052 未决③（无包装 8→3）、E-0069 未决②（valB=可重复旗标）、E-0066 未决③/
//! E-0069 事实④/E-0073（缺 3/26=守卫尾派发槽读法作废）——注记承载，不改原档。

mod common;

use common::sha256;
use std::collections::HashMap;
use std::path::Path;
use war3::fdf::registry::{
    alias_bit, compat_gate, compose_mask, factory_targets as ftg, fallback_branch_taken,
    resolve_wrap, row_mask, runtime_id_of_registration, wrapper_at, AttrRowCopy, LazyResolve,
    WrapSource, ASSEMBLY_DISPATCH_TABLE_VALUES, TRUE_NO_WRAPPER, TYPE_CTOR_ROWS,
    WRAPPER_TABLE_VALUES,
};
use war3::fdf::registry::{install_channels, VariantDispatch, VariantRegistry};
use war3::frametype::{
    FrameTypes, DEFAULT_SLOT_VA, FACTORY_FIELD_OFF, FACTORY_FIELD_TABLE_VA, SLOT_FACTORY_CALLER,
    TABLE_VA,
};
use war3::pe::PeImage;

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

/// E-0015 主表 33 行（槽序=注册序；frametype_e0030.rs 独立钉死，此处作消费面锚）。
const EXPECTED_MAIN: [(&str, u32); 33] = [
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

/// 33 型 +0x48 掩码终值（**raw 伪码 OR 字面合成**=本实现 [`compose_mask`] 的期望；
/// 摘要转写六行与 raw 不符——BACKDROP 摘要 0x83 漏 MODEL 位 0x80000（raw 合成
/// 0x80083）+SIMPLE 族五行，新发现注记见 registry.rs 段注，此处以 raw 为准）。
const EXPECTED_MASKS: [(&str, u32); 33] = [
    ("BASE", 0x0000_0001),
    ("FRAME", 0x0000_0003),
    ("CONTROL", 0x0000_0017),
    ("BUTTON", 0x0000_0017),
    ("SPRITE", 0x0000_0013),
    ("MESSAGE", 0x0000_0023),
    ("TEXT", 0x0000_0057),
    ("BACKDROP", 0x0008_0083),
    ("TEXTBUTTON", 0x0000_011F),
    ("CHECKBOX", 0x0000_0217),
    ("EDITBOX", 0x0000_0417),
    ("SLIDER", 0x0000_0817),
    ("SCROLL", 0x0000_1003),
    ("SCROLLBAR", 0x0000_2817),
    ("RADIOGROUP", 0x0000_4017),
    ("LISTBOXITEM", 0x0000_8057),
    ("LISTBOX", 0x0001_0017),
    ("STATUSBAR", 0x0002_0013),
    ("HIGHLIGHT", 0x0004_0003),
    ("MODEL", 0x0008_0003),
    ("DIALOG", 0x0010_0003),
    ("MENU", 0x0020_0017),
    ("POPUPMENU", 0x0040_0017),
    ("CHATDISPLAY", 0x0080_0017),
    ("TEXTAREA", 0x0100_0017),
    ("LISTBUTTON", 0x0200_0017),
    ("SIMPLETOP", 0x0400_0003),
    ("SIMPLEFRAME", 0x0800_0001),
    ("SIMPLEGRID", 0x1800_0001),
    ("SIMPLEBUTTON", 0x2800_0001),
    ("SIMPLECHECKBOX", 0x6800_0001),
    ("SIMPLESTATUSBAR", 0x8800_0001),
    ("SIMPLEMESSAGEFRAME", 0x0800_0001),
];

/// 33 型构造体 VA（e0225 摘要 33 型全表构造体列=job A/B 批解地址；BUTTON/
/// CONTROL 共用 0x6f07fe00）。
const EXPECTED_CTORS: [u32; 33] = [
    0x6f06f570, 0x6f06f750, 0x6f07fe00, 0x6f07fe00, 0x6f080e50, 0x6f081200, 0x6f081530, 0x6f082490,
    0x6f083ed0, 0x6f084340, 0x6f0848f0, 0x6f085530, 0x6f085e10, 0x6f086110, 0x6f086930, 0x6f087ee0,
    0x6f088380, 0x6f089ff0, 0x6f08a540, 0x6f08af40, 0x6f08b1a0, 0x6f08b7d0, 0x6f08c150, 0x6f08c810,
    0x6f08ce40, 0x6f08d420, 0x6f08d5a0, 0x6f06fbf0, 0x6f08d630, 0x6f08d7e0, 0x6f08ddb0, 0x6f08df70,
    0x6f08e0d0,
];

/// E-0030 派生表七行（表序=注册序；E-0173 消费面锚复用）。
const DERIVED_ROWS: [(&str, &str, u32); 7] = [
    ("GLUEBUTTON", "BUTTON", 0x6f025f10),
    ("GLUETEXTBUTTON", "TEXTBUTTON", 0x6f025f90),
    ("GLUECHECKBOX", "CHECKBOX", 0x6f026010),
    ("GLUEPOPUPMENU", "POPUPMENU", 0x6f026090),
    ("GLUEEDITBOX", "EDITBOX", 0x6f026110),
    ("SLASHCHATBOX", "EDITBOX", 0x6f025e00),
    ("TIMERTEXT", "TEXT", 0x6f025e90),
];

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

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

fn frame_types(data: &[u8]) -> FrameTypes<'_> {
    let pe = PeImage::parse(data).expect("PE 解析");
    FrameTypes::parse(&pe).expect("帧类型注册表解析")
}

fn read_u32(pe: &PeImage<'_>, va: u32) -> u32 {
    pe.read_u32(
        pe.va_to_rva(va)
            .unwrap_or_else(|| panic!("VA {va:#x} 不在映射内")),
    )
    .unwrap_or_else(|| panic!("VA {va:#x} 读不出"))
}

/// .text 全段 E8 rel32 直调扫描（探针 D 节同式）：返（调用点 VA → 目标 VA）集。
fn e8_scan(pe: &PeImage<'_>) -> Vec<(u32, u32)> {
    let text = pe.section(".text").expect(".text 段");
    let bytes = pe
        .read(text.virtual_address, text.raw_size as usize)
        .expect(".text 全段读出");
    let mut out = Vec::new();
    for i in 0..bytes.len().saturating_sub(5) {
        if bytes[i] != 0xE8 {
            continue;
        }
        let rel = i32::from_le_bytes([bytes[i + 1], bytes[i + 2], bytes[i + 3], bytes[i + 4]]);
        let site_rva = text.virtual_address + i as u32;
        let target = site_rva.wrapping_add(5).wrapping_add(rel as u32);
        out.push((
            pe.image_base() + site_rva,
            pe.image_base().wrapping_add(target),
        ));
    }
    out
}

/// 活档锚逐条钉死（e0225.md 事实①-⑦+摘要；转录错位即红）。
#[test]
fn anchor_constants_pinned() {
    // 事实①：被调通道/构造体直调计数锚/节点字段。
    assert_eq!(ftg::SLOT_CALL_BODY, 0x6f078a00, "FUN_6f078a00（事实①）");
    assert_eq!(
        ftg::SLOT_CALL_BODY,
        SLOT_FACTORY_CALLER,
        "两段同一锚（registry/frametype 追加段同源）"
    );
    assert_eq!(
        ftg::DEFAULT_FACTORY,
        0x6f073bc0,
        "默认厂值（=E-0016 默认槽首字段）"
    );
    assert_eq!(
        DEFAULT_SLOT_VA, 0x6f956ff8,
        "默认槽址（E-0016）——值/址两锚分立"
    );
    assert_eq!(ftg::MAIN_TABLE, 0x6f956ee8, "主表（=frametype::TABLE_VA）");
    assert_eq!(ftg::MAIN_TABLE, TABLE_VA);
    assert_eq!(
        ftg::FACTORY_FIELD_TABLE,
        0x6f956eec,
        "PTR_FUN_6f956eec（槽读式基址）"
    );
    assert_eq!(
        ftg::FACTORY_FIELD_TABLE,
        FACTORY_FIELD_TABLE_VA,
        "槽读式基址=主表+4（两段同源）"
    );
    assert_eq!(FACTORY_FIELD_OFF, 4, "条目内工厂 dword 偏移");
    assert_eq!(ftg::MAIN_TABLE_TYPES, 33, "主表 33 型");
    assert_eq!(ftg::BASE_CTOR, 0x6f06f570, "BASE 构造体");
    assert_eq!(
        ftg::BASE_CTOR_DIRECT_CALLS,
        5,
        "BASE 构造直调恰 5（探针 D 节）"
    );
    assert_eq!(
        ftg::FRAME_CTOR,
        0x6f06f750,
        "FRAME 构造体（+0x100 清零执行者）"
    );
    assert_eq!(ftg::FRAME_CTOR_DIRECT_CALLS, 8, "FRAME 构造直调恰 8");
    assert_eq!(
        ftg::SIMPLEFRAME_CTOR,
        0x6f06fbf0,
        "SIMPLEFRAME 构造体（族根）"
    );
    assert_eq!(
        ftg::SIMPLEFRAME_CTOR_DIRECT_CALLS,
        5,
        "SIMPLEFRAME 构造直调恰 5"
    );
    assert_eq!(ftg::CONTROL_CTOR, 0x6f07fe00, "CONTROL/BUTTON 共用构造体");
    assert_eq!(ftg::CONTROL_CTOR_DIRECT_CALLS, 15, "共用构造直调恰 15");
    assert_eq!(
        ftg::TEXTBUTTON_CTOR,
        0x6f083ed0,
        "TEXTBUTTON 构造体（额外置 BUTTON 位 8）"
    );
    assert_eq!(
        ftg::SIMPLEMESSAGEFRAME_CTOR,
        0x6f08e0d0,
        "SMF 构造体（无 own 位）"
    );
    assert_eq!(ftg::DEF_OFF_TYPE_BITS, 0x48, "def+0x48 位掩码字段");
    assert_eq!(
        ftg::DEF_OFF_TYPE_ID,
        0x2c,
        "def+0x2c 类型 id 字段（BASE 构造存 param_1）"
    );
    assert_eq!(ftg::BASE_NODE_SIZE, 0x50, "BASE 节点不含 +0x100");
    assert_eq!(ftg::COMPLEX_NODE_SIZE, 0x104, "COMPLEX 节点恰含 +0x100");
    assert_eq!(
        ftg::FRAME_CTOR_ZERO_DWORD,
        0x40,
        "in_ECX[0x40]=0 → 字节 +0x100"
    );

    // 事实②：桥接链（E-0052 未决②收口/E-0059 未决⑤⑥收口）。
    assert_eq!(ftg::WRAP_READER, 0x6f090750, "+0x100 读方唯一");
    assert_eq!(ftg::WRAP_SLOT_OFF, 0x100, "读方槽偏移 this+0x100");
    assert_eq!(
        ftg::WRAP_READER_CALLERS,
        [0x6f0909c0, 0x6f094510, 0x6f0957b0, 0x6f095cb0],
        "callers 恰四（job A）"
    );
    assert_eq!(
        ftg::SETSCREEN_GATE,
        0x6f0909c0,
        "SetScreen 就绪门（E-0059）"
    );
    assert_eq!(
        ftg::NAME_LOOKUP,
        0x6f06aef0,
        "FRAMEHASHNODE 名查体（E-0059 未决⑤收口）"
    );
    assert_eq!(ftg::LAZY_RESOLVER, 0x6f090e30, "惰性解析体");
    assert_eq!(ftg::NAMED_TEMPLATE_LOOKUP, 0x6f092050, "具名模板哈希查");
    assert_eq!(ftg::CURRENT_TEMPLATE_NAME, 0x6f0516f0, "当前模板名取值");
    assert_eq!(ftg::NAMED_NODE_RET_OFF, 0x18, "命中返节点+0x18");
    assert_eq!(ftg::NAMED_NODE_OUT_OFF, 0x1c, "命中 *out=节点+0x1c");
    assert_eq!(ftg::ASSEMBLY_WALKER, 0x6f095a50, "建成后装配走查器");
    assert_eq!(ftg::ASSEMBLY_DISPATCH_TABLE, 0x6f95a4a0, "装配分发表");
    assert_eq!(ftg::ASSEMBLY_DISPATCH_ENTRY_OFF, 0x2c, "分发索引 obj+0x2c");
    assert_eq!(ftg::SLOT55_INIT_OFF, 0xdc, "槽55 FDF 初始化");
    assert_eq!(ftg::SLOT54_UNLOAD_OFF, 0xd8, "槽54 失败卸载");
    assert_eq!(ftg::MENU_ASSEMBLY, 0x6f094510, "MENU 装配函数");
    assert_eq!(
        ftg::MENU_ASSEMBLY_SLOT,
        20,
        "MENU 装配 0 基槽位（活档为准，段注记）"
    );
    assert_eq!(ftg::FRAME_ASSEMBLY, 0x6f092a90, "FRAME 装配函数");
    assert_eq!(ftg::FRAME_ASSEMBLY_SLOT, 1, "FRAME 装配 0 基槽位");
    assert_eq!(ftg::BATCH_WALKER, 0x6f0957b0, "批量走查器（+0x44 子链）");
    assert_eq!(ftg::SAME_BAND_WALKER, 0x6f095cb0, "同带走查器");
    assert_eq!(ftg::CHILD_CHAIN_OFF, 0x44, "子帧链字段");
    assert_eq!(ftg::CHILD_GATE_MASK, 0x2, "def+0x48&2 门");
    assert_eq!(ftg::MENU_PAYLOAD_GATE_OFF, 0x128, "MENU 走查门 +0x128");
    assert_eq!(ftg::MENU_PAYLOAD_OFF, 0x168, "MENU 走查载荷 +0x168");
    assert_eq!(ftg::MENU_CHILD_A_OFF, 0x12c, "+0x12c 子件通道");
    assert_eq!(ftg::MENU_CHILD_B_OFF, 0x130, "+0x130 子件通道");
    assert_eq!(ftg::MENU_CHILD_A_POST, 0x6f0ac110, "+0x12c 建成后处理");
    assert_eq!(ftg::MENU_CHILD_B_POST, 0x6f0ac160, "+0x130 建成后处理");

    // 事实④/⑤：包装表/兜底表。
    assert_eq!(ftg::WRAPPER_TABLE, 0x6fb66230, "DAT_6fb66230 表基址");
    assert_eq!(ftg::WRAPPER_TABLE_SLOTS, 39, "39 槽");
    assert_eq!(ftg::FALLBACK_TABLE_OBJ, 0x6fbb9050, "兜底表对象");
    assert_eq!(ftg::FALLBACK_BUCKETS, 0x6fbb906c, "桶全局=对象+0x1c");
    assert_eq!(ftg::FALLBACK_MASK, 0x6fbb9074, "掩码全局=对象+0x24");
    assert_eq!(
        ftg::FALLBACK_BUCKETS,
        ftg::FALLBACK_TABLE_OBJ + 0x1c,
        "桶偏移 +0x1c 自洽"
    );
    assert_eq!(
        ftg::FALLBACK_MASK,
        ftg::FALLBACK_TABLE_OBJ + 0x24,
        "掩码偏移 +0x24 自洽"
    );
    assert_eq!(ftg::FALLBACK_CTOR, 0x6f077a90, "空表构造体");
    assert_eq!(
        ftg::FALLBACK_READ_SIDE,
        0x6f0785b0,
        "读侧体（CMP -1; JZ 短路）"
    );
    assert_eq!(
        ftg::FALLBACK_XREFS,
        [0x6f002900, 0x6f00290f, 0x6f9434f4, 0x6f943505, 0x6f8b2670],
        "0x6fbb9050 全库 xrefs 恰五址（零业务引用）"
    );
    assert_eq!(
        ftg::FALLBACK_VFTABLE_NAME,
        "TSHashTable<FRAMETYPETAGS,HASHKEY_NONE>",
        "vftable 实锚（E-0075 标注勘误候选按档注记）"
    );

    // 事实⑥：重复属性守卫（E-0085 未决③闭合）。
    assert_eq!(ftg::DUPLICATE_GUARD, 0x6f078700, "守卫体");
    assert_eq!(
        ftg::DUPLICATE_GUARD_CALLSITE,
        0x6f078678,
        "callsite（MOV ECX,[EBP+0x14]）"
    );
    assert_eq!(ftg::DUPLICATE_GUARD_HOST, 0x6f07c2b0, "宿主=Frame 语句链");
    assert_eq!(
        ftg::DUPLICATE_ERROR_FACE,
        0x6f07fa10,
        "duplicate 错误面（E-0085 在档）"
    );
    assert_eq!(ftg::GUARD_COPY_DWORDS, 0x101, "0x101 dword 行栈副本");
    assert_eq!(
        (
            ftg::GUARD_OFF_COUNT,
            ftg::GUARD_OFF_TOKEN,
            ftg::GUARD_OFF_VALC
        ),
        (0x00, 0x01, 0x41),
        "副本布局 [0]/[1..0x40]/[0x41..0x80]"
    );
    assert_eq!(
        (ftg::GUARD_OFF_VALB, ftg::GUARD_OFF_SEEN),
        (0x81, 0xc1),
        "副本布局 [0x81..0xc0]/[0xc1..0x100]"
    );
    assert_eq!(
        (ftg::ROW_OFF_VALC, ftg::ROW_OFF_VALB, ftg::ROW_OFF_SEEN),
        (0x108, 0x208, 0x308),
        "源行三数组偏移"
    );
    assert_eq!(ftg::ENTRY_OFF_VALB, 0xc, "条目 valB 偏移");
    assert_eq!(
        war3::framedef::ATTR_ROW_SIZE,
        0x430,
        "行宽 0x430（framedef 既有锚互证）"
    );

    // 事实⑦：bit==32 别名六条（token|fnA 同序）。
    assert_eq!(
        ftg::UNIVERSAL_BIT0_TOKENS,
        [0x1a5, 0x16b, 0x1d9, 0x173, 0x174, 0x170],
        "六条 token（#164..#169，E-0066 建表器在档）"
    );
    assert_eq!(
        ftg::UNIVERSAL_BIT0_FNA,
        [0x6f08e2f0, 0x6f08e260, 0x6f08e580, 0x6f08e400, 0x6f08e510, 0x6f08e360],
        "六条 fnA（与 token 同序）"
    );
}

/// 事实①活档复扫：33 注册工厂+默认厂零 E8 直调（唯一被调通道=按槽读）；每厂
/// 全库恰 1 处 dword 引用=主表槽位；构造体直调计数 BASE=5/FRAME=8/SF=5/CO=15。
#[test]
fn factory_channel_zero_direct_calls_and_unique_dword_ref() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE 解析");
    let ft = frame_types(&data);

    // 主表 33 行对拍（E-0015 锚）。
    assert_eq!(ft.types().len(), 33, "主表 33 型");
    assert_eq!(ft.derived_count(), 7, "派生表 7 条");
    for (i, (name, factory)) in EXPECTED_MAIN.iter().enumerate() {
        let t = &ft.types()[i];
        assert_eq!(t.name, *name, "第 {i} 槽名");
        assert_eq!(t.factory_va, *factory, "第 {i} 槽工厂");
        // 槽读通道目标字段活对读：工厂字段 VA 处 dword == 工厂 VA。
        assert_eq!(
            t.factory_field_va(),
            FACTORY_FIELD_TABLE_VA + (i as u32) * 8,
            "第 {i} 槽工厂字段寻址"
        );
        assert_eq!(
            read_u32(&pe, t.factory_field_va()),
            t.factory_va,
            "第 {i} 槽工厂字段活对读"
        );
    }
    // FUN_6f078a00 槽读模型：槽位→表项；越界 None。
    assert!(ft.slot_factory(0).is_some());
    assert!(ft.slot_factory(32).is_some());
    assert!(ft.slot_factory(33).is_none(), "槽读通道只覆盖 33 槽");

    // E8 全 .text 扫描：33 注册工厂+默认厂零直调。
    let calls = e8_scan(&pe);
    let mut by_target: HashMap<u32, Vec<u32>> = HashMap::new();
    for (site, target) in &calls {
        by_target.entry(*target).or_default().push(*site);
    }
    for t in ft.types() {
        assert!(
            !by_target.contains_key(&t.factory_va),
            "工厂 {} ({:#x}) 出现 E8 直调——唯一通道判据破",
            t.name,
            t.factory_va
        );
    }
    assert!(
        !by_target.contains_key(&ftg::DEFAULT_FACTORY),
        "默认厂出现 E8 直调——唯一通道判据破"
    );
    assert_eq!(SLOT_FACTORY_CALLER, 0x6f078a00, "唯一被调通道体锚");
    // 默认槽首字段活对读==默认厂锚（E-0016 {0x6f073bc0,0}）。
    assert_eq!(
        read_u32(&pe, DEFAULT_SLOT_VA),
        ftg::DEFAULT_FACTORY,
        "默认槽值活对读"
    );

    // 每厂全库恰 1 处 dword 引用=主表槽位（对齐 dword 全文件扫描）。
    let mut refs: HashMap<u32, Vec<usize>> = HashMap::new();
    let mut targets: HashMap<u32, ()> = HashMap::new();
    for t in ft.types() {
        targets.insert(t.factory_va, ());
    }
    targets.insert(ftg::DEFAULT_FACTORY, ());
    for off in (0..data.len().saturating_sub(3)).step_by(4) {
        let v = u32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]]);
        if targets.contains_key(&v) {
            refs.entry(v).or_default().push(off);
        }
    }
    for t in ft.types() {
        let locs = refs
            .get(&t.factory_va)
            .unwrap_or_else(|| panic!("工厂 {} 全库零 dword 引用——主表唯一引用判据破", t.name));
        assert_eq!(locs.len(), 1, "工厂 {} 全库 dword 引用恰 1 处", t.name);
        let want = pe
            .rva_to_offset(pe.va_to_rva(t.factory_field_va()).expect("rva"))
            .expect("主表工厂字段文件偏移");
        assert_eq!(
            locs[0], want as usize,
            "工厂 {} 唯一引用落主表槽位（{:#x}）",
            t.name, t.factory_va
        );
    }
    // 默认厂同判据（E-0016 默认槽 {0x6f073bc0,0}；活档同恰 1 处）。
    let dl = refs.get(&ftg::DEFAULT_FACTORY).expect("默认厂 dword 引用");
    assert_eq!(dl.len(), 1, "默认厂全库 dword 引用恰 1 处");

    // 构造体直调计数锚（探针 D 节；全落工厂带+父构造链）。
    let sites_of = |va: u32| -> &[u32] { by_target.get(&va).map(|v| v.as_slice()).unwrap_or(&[]) };
    assert_eq!(
        sites_of(ftg::BASE_CTOR),
        &[0x6f068b84, 0x6f06a5a5, 0x6f06f77d, 0x6f06fc1c, 0x6f0775ed],
        "BASE 构造直调 5 点全表（探针 D 节）"
    );
    assert_eq!(
        sites_of(ftg::FRAME_CTOR),
        &[
            0x6f077670, 0x6f080e7d, 0x6f081209, 0x6f085e19, 0x6f08a56d, 0x6f08af6d, 0x6f08b1cd,
            0x6f08d5a9
        ],
        "FRAME 构造直调 8 点全表"
    );
    assert_eq!(
        sites_of(ftg::SIMPLEFRAME_CTOR),
        &[0x6f0772f0, 0x6f08d639, 0x6f08d7e9, 0x6f08df79, 0x6f08e0fd],
        "SIMPLEFRAME 构造直调 5 点全表"
    );
    let co = sites_of(ftg::CONTROL_CTOR);
    assert_eq!(co.len(), 15, "CONTROL/BUTTON 共用构造直调恰 15");
    // 摘要截断列前 8 点——子集承载（余 7 点以计数承载）。
    for s in [
        0x6f0776f0, 0x6f077773, 0x6f077c69, 0x6f081539, 0x6f083efd, 0x6f08436d, 0x6f08491d,
        0x6f08555d,
    ] {
        assert!(co.contains(&s), "共用构造调用点 {s:#x} 缺");
    }
}

/// 事实③：33 型构造链全表——掩码合成==raw 字面合成期望；结构性发现逐条；
/// E-0027 相容门全行自洽；位 0x2/0x8000000 逐型闭合（E-0173 未决①收口）。
#[test]
fn type_ctor_rows_masks_compose() {
    assert_eq!(TYPE_CTOR_ROWS.len(), 33, "33 型全表");
    // 行序=主表注册序；名/槽/构造体 VA 逐行钉死。
    for (i, (name, mask)) in EXPECTED_MASKS.iter().enumerate() {
        let row = &TYPE_CTOR_ROWS[i];
        assert_eq!(row.slot, i, "第 {i} 行槽位=表序");
        assert_eq!(row.name, *name, "第 {i} 行型名");
        assert_eq!(
            row.ctor_va, EXPECTED_CTORS[i],
            "第 {i} 行 {} 构造体 VA",
            name
        );
        // 掩码合成==raw 字面合成期望（摘要 SIMPLE 族五行转写偏差以 raw 为准）。
        let composed = row_mask(row);
        assert_eq!(composed, *mask, "第 {i} 行 {} 掩码合成", name);
        assert_eq!(
            composed,
            compose_mask(row.chain, row.writes),
            "第 {i} 行 compose_mask 直行自洽"
        );
        // 合成规则自证：链槽位位 ∪ 字面量，逐字段重建。
        let mut rebuilt = 0u32;
        for &s in row.chain {
            rebuilt |= 1u32 << (s as u32 & 31);
        }
        for &w in row.writes {
            rebuilt |= w;
        }
        assert_eq!(composed, rebuilt, "第 {i} 行合成可重建");
        assert_ne!(rebuilt, 0, "第 {i} 行掩码非空");
    }
    // 勘误候选③承载：位 3（TEXTBUTTON |=8）/位 26（SIMPLETOP |=0x4000000）均可达。
    let textbutton = TYPE_CTOR_ROWS
        .iter()
        .find(|r| r.name == "TEXTBUTTON")
        .expect("TEXTBUTTON 行");
    assert!(
        textbutton.writes.contains(&0x8),
        "位 3 由 TEXTBUTTON 构造置（|=8）——「缺 3=守卫尾派发槽」读法作废"
    );
    assert_eq!(row_mask(textbutton) & 0x8, 0x8, "位 3 可达");
    let simpletop = TYPE_CTOR_ROWS
        .iter()
        .find(|r| r.name == "SIMPLETOP")
        .expect("SIMPLETOP 行");
    assert_eq!(
        row_mask(simpletop) & 0x4000000,
        0x4000000,
        "位 26 可达——「缺 26」读法作废"
    );

    // 结构性发现：SIMPLE 族根=BASE 不经 FRAME（位 1 恒缺）；派生谱系链。
    for r in TYPE_CTOR_ROWS.iter().skip(27) {
        assert!(
            !r.chain.contains(&1),
            "{} 链不含 FRAME——SIMPLE 族根=BASE",
            r.name
        );
        assert_ne!(row_mask(r) & 0x2, 0x2, "{} 位 1 恒缺", r.name);
        assert_ne!(row_mask(r) & 0x8000000, 0, "{} 含 SIMPLEFRAME 位", r.name);
    }
    let backdrop = TYPE_CTOR_ROWS
        .iter()
        .find(|r| r.name == "BACKDROP")
        .unwrap();
    assert!(backdrop.chain.contains(&19), "BACKDROP 派自 MODEL");
    let scrollbar = TYPE_CTOR_ROWS
        .iter()
        .find(|r| r.name == "SCROLLBAR")
        .unwrap();
    assert!(scrollbar.chain.contains(&11), "SCROLLBAR 派自 SLIDER");
    let lbi = TYPE_CTOR_ROWS
        .iter()
        .find(|r| r.name == "LISTBOXITEM")
        .unwrap();
    assert!(lbi.chain.contains(&6), "LISTBOXITEM 派自 TEXT");
    // BUTTON 与 CONTROL 共用构造（同 VA）、无 own 位（写入字面 4=CONTROL 位）。
    let button = TYPE_CTOR_ROWS.iter().find(|r| r.name == "BUTTON").unwrap();
    let control = TYPE_CTOR_ROWS.iter().find(|r| r.name == "CONTROL").unwrap();
    assert_eq!(button.ctor_va, control.ctor_va, "BUTTON/CONTROL 共用构造体");
    assert_eq!(
        button.writes, control.writes,
        "共用构造同字面（4=CONTROL 位）"
    );
    assert_eq!(row_mask(button) & 0x8, 0, "BUTTON 无 own 位 3");
    assert_eq!(
        row_mask(button),
        0x17,
        "BUTTON 掩码=BASE|FRAME|SPRITE|CONTROL 位"
    );

    // E-0027 相容门（字段同源闭合）逐行定谳：32 行自槽位相容；**BUTTON 行自槽位
    // 不相容**（共用构造无 own 位、掩码 0x17 缺位 3——原版若以 BUTTON 型 def 为
    // INHERITS 目标即 conflicting types；本刀只落公式事实，语料/运行面后果沿留）；
    // SIMPLEMESSAGEFRAME（槽 32）经 &0x1f 别名命中位 0 恒相容（事实⑦）。
    for r in &TYPE_CTOR_ROWS {
        let gate = compat_gate(row_mask(r), r.slot);
        if r.name == "BUTTON" {
            assert!(
                !gate,
                "BUTTON 自槽位门=0x17&0x8=0（共用构造无 own 位——逐行事实）"
            );
        } else {
            assert!(
                gate,
                "{} 相容门失败（mask={:#x} id={}）",
                r.name,
                row_mask(r),
                r.slot
            );
        }
    }
    // 位 0x2/0x8000000 逐型闭合（E-0173 未决①收口）：位 0x2=FRAME 谱系（含
    // +0x100 字段的型），位 0x8000000=SIMPLE 谱系；BASE 两通道皆无。
    let base = &TYPE_CTOR_ROWS[0];
    assert_eq!(row_mask(base) & (0x2 | 0x8000000), 0, "BASE 两通道皆无");
    for r in TYPE_CTOR_ROWS.iter().take(27).skip(1) {
        assert_ne!(row_mask(r) & 0x2, 0, "{} 位 0x2（FRAME 谱系）", r.name);
        assert_eq!(row_mask(r) & 0x8000000, 0, "{} 非 SIMPLE 谱系", r.name);
    }
    for r in TYPE_CTOR_ROWS.iter().skip(27) {
        assert_eq!(row_mask(r) & 0x2, 0, "{} 位 0x2 恒缺", r.name);
        assert_ne!(
            row_mask(r) & 0x8000000,
            0,
            "{} 位 0x8000000（SIMPLE 谱系）",
            r.name
        );
    }
}

/// 事实④活档对读：DAT_6fb66230 39 槽逐槽==表模型；四空洞；真无默认包装=3 型
/// （E-0052 未决③修正=勘误候选①承载）；SIMPLE 族注册槽洞走运行时 id 续段
/// （未决③推断注记）。
#[test]
fn wrapper_table_live_crossread() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE 解析");
    let ft = frame_types(&data);

    assert_eq!(WRAPPER_TABLE_VALUES.len(), 39, "39 槽全景");
    for (i, want) in WRAPPER_TABLE_VALUES.iter().enumerate() {
        let got = read_u32(&pe, ftg::WRAPPER_TABLE + (i as u32) * 4);
        assert_eq!(got, *want, "DAT_6fb66230[{}] 活对读", i);
    }
    // 四空洞：[0]/[2]/[27..32]/[38]（探针 B 节断言同式）。
    assert_eq!(WRAPPER_TABLE_VALUES[0], 0, "[0] BASE 空");
    assert_eq!(WRAPPER_TABLE_VALUES[2], 0, "[2] CONTROL 空");
    assert_eq!(
        WRAPPER_TABLE_VALUES[38], 0,
        "[38] SIMPLEMESSAGEFRAME 运行时 id 空"
    );
    for i in 27..=32 {
        assert_eq!(WRAPPER_TABLE_VALUES[i], 0, "[{i}] 注册槽洞");
    }
    // 非空槽计数=30（33 注册型口径：30 有默认包装——勘误候选①承载）。
    let nonnull = WRAPPER_TABLE_VALUES.iter().filter(|&&v| v != 0).count();
    assert_eq!(nonnull, 30, "30 槽有默认包装、真无=3");

    // 真无默认包装三型（经运行时 id 映射=未决③表几何推断）。
    assert_eq!(TRUE_NO_WRAPPER, ["BASE", "CONTROL", "SIMPLEMESSAGEFRAME"]);
    for name in TRUE_NO_WRAPPER {
        let row = TYPE_CTOR_ROWS
            .iter()
            .find(|r| r.name == name)
            .unwrap_or_else(|| panic!("{name} 行在档"));
        let rt =
            runtime_id_of_registration(row.slot).unwrap_or_else(|| panic!("{name} 运行时 id 映射"));
        assert_eq!(
            wrapper_at(rt),
            Some(0),
            "{name}（槽 {}→运行时 id {}）无默认包装",
            row.slot,
            rt
        );
    }
    // 注册槽 27..32=洞（同槽查表得 0 但语义为「洞」非「无包装」——运行时 id 落续段）。
    let sf = runtime_id_of_registration(27).expect("SIMPLEFRAME 映射");
    assert_eq!(sf, 33, "SIMPLEFRAME 运行时 id=33（+6 推断）");
    assert_ne!(
        wrapper_at(sf),
        Some(0),
        "运行时 id 33 命中续段包装（CSimpleFrame 行121）——洞≠缺包装"
    );
    let smf = runtime_id_of_registration(32).expect("SMF 映射");
    assert_eq!(smf, 38, "SIMPLEMESSAGEFRAME 运行时 id=38");
    // 逐型有值抽查（job B 四缺口行+CFrame 槽[1]+SIMPLE 续段锚）。
    assert_eq!(
        wrapper_at(1),
        Some(0x6f0a1760),
        "[1] FRAME→CFrame.cpp 0xe2 体"
    );
    assert_eq!(
        wrapper_at(6),
        Some(0x6f08edd0),
        "[6] TEXT 跳板→FUN_6f0a9560"
    );
    assert_eq!(
        wrapper_at(8),
        Some(0x6f08e790),
        "[8] TEXTBUTTON 跳板→FUN_6f0b2230"
    );
    assert_eq!(
        wrapper_at(10),
        Some(0x6f08e830),
        "[10] EDITBOX CEditBox.h 体"
    );
    assert_eq!(
        wrapper_at(18),
        Some(0x6f08ee70),
        "[18] HIGHLIGHT CHighlightFrame.h 体"
    );
    assert_eq!(
        wrapper_at(33),
        Some(0x6f08f2f0),
        "[33] CSimpleFrame（vftable 直锚带）"
    );
    assert_eq!(wrapper_at(37), Some(0x6f08f4f0), "[37] CSimpleStatusBar");
    assert_eq!(wrapper_at(39), None, "越出 39 槽=未决③面（不建模）");
    let _ = ft;
}

/// 事实②装配分发面活档对读：0x6f95a4a0 39 槽==表模型；[27..32] 空洞；MENU
/// 装配=0 基槽 20（摘要「[21]」转写偏差注记）；E-0188「27+6=33 型」勘误候选注记。
#[test]
fn assembly_dispatch_table_live_crossread() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE 解析");
    assert_eq!(ASSEMBLY_DISPATCH_TABLE_VALUES.len(), 39, "39 槽");
    for (i, want) in ASSEMBLY_DISPATCH_TABLE_VALUES.iter().enumerate() {
        let got = read_u32(&pe, ftg::ASSEMBLY_DISPATCH_TABLE + (i as u32) * 4);
        assert_eq!(got, *want, "0x6f95a4a0[{}] 活对读", i);
    }
    for i in 27..=32 {
        assert_eq!(ASSEMBLY_DISPATCH_TABLE_VALUES[i], 0, "装配表[{i}] 空洞");
    }
    assert_ne!(
        ASSEMBLY_DISPATCH_TABLE_VALUES[33], 0,
        "[33..38] SIMPLE 族运行时 id 续段有值"
    );
    // MENU/FRAME 装配槽位（0 基；同一索引口径）。
    assert_eq!(
        ASSEMBLY_DISPATCH_TABLE_VALUES[ftg::FRAME_ASSEMBLY_SLOT],
        ftg::FRAME_ASSEMBLY,
        "装配表[1]=FRAME 装配"
    );
    assert_eq!(
        ASSEMBLY_DISPATCH_TABLE_VALUES[ftg::MENU_ASSEMBLY_SLOT],
        ftg::MENU_ASSEMBLY,
        "装配表[20]=MENU 装配（0x6f094510）"
    );
    // 勘误候选①承载注记：[27..32] 恒空+六值在 +0x84（0x6f95a524）=同一索引空间
    // 续段，「27+6 恰对合 33 型主表」不成立（[33..38] 对 SIMPLE 族运行时 id）。
    assert_eq!(
        ftg::ASSEMBLY_DISPATCH_TABLE + 0x84,
        0x6f95a524,
        "六值续段址=0x6f95a4a0+0x84（xrefs 全库空→非独立二表）"
    );
}

/// 事实②收口对合（E-0052 未决②/E-0059 未决⑤⑥）：+0x100 读方唯一、装入三通道、
/// MENU 装配 +0x12c/+0x130 通道、FRAME 构造 +0x100 清零的存在性守卫、惰性解析
/// 两分支（raw 体直译）。
#[test]
fn bridge_channels_e0052_e0059_closure() {
    // E-0059 未决⑤收口锚：名查体+就绪门=obj+0x48&2（门=FRAME 谱系位，事实③）。
    assert_eq!(ftg::NAME_LOOKUP, 0x6f06aef0);
    assert_eq!(ftg::SETSCREEN_GATE, 0x6f0909c0);
    assert_eq!(ftg::CHILD_GATE_MASK, 0x2);
    // 就绪门派生对合：obj+0x48&2 命中面=FRAME 谱系 26 型；BASE+SIMPLE 族 7 型
    // 恒不过门（位 1 恒缺）。
    let gate_on: Vec<&str> = TYPE_CTOR_ROWS
        .iter()
        .filter(|r| row_mask(r) & 0x2 != 0)
        .map(|r| r.name)
        .collect();
    assert_eq!(gate_on.len(), 26, "FRAME 谱系 26 型过 +0x48&2 门");
    assert!(!gate_on.contains(&"BASE"));
    for r in TYPE_CTOR_ROWS.iter().skip(27) {
        assert!(!gate_on.contains(&r.name), "{} 不过门", r.name);
    }

    // E-0059 未决⑥/E-0052 未决②收口：读方槽+0x100=按型默认包装表+GLUE 换装+惰性。
    // 装入/读取两侧同一偏移（E-0173 装入点 IFD+0x100）。
    assert_eq!(
        ftg::WRAP_SLOT_OFF,
        war3::fdf::registry::variant_targets::IFD_OFF_GLUE_FACTORY,
        "+0x100 装入（E-0173）=读取（本档）同槽"
    );
    // 模型路径 1：已装值短路（GLUE 换装/先前惰性结果）。
    assert_eq!(
        resolve_wrap(Some(0x6f025f10), None, 3),
        Some(WrapSource::Installed(0x6f025f10)),
        "已装值短路"
    );
    // 模型路径 2：空槽惰性——具名模板命中（raw 体：*out=节点+0x1c、返节点+0x18）。
    // 命中面节点实值未取证（FUN_6f092050 具名模板哈希运行时态）——以合成值承载
    // 分支语义，不宣称任何真实节点地址。
    assert_eq!(
        resolve_wrap(None, Some((0x1000_0018, 0x1000_001c)), 8),
        Some(WrapSource::Lazy(LazyResolve::NamedTemplate {
            ret_node_18: 0x1000_0018,
            out_node_1c: 0x1000_001c
        })),
        "具名模板命中分支（合成值承载，偏移语义=raw 体）"
    );
    // 模型路径 3：未中→按型默认包装表（值 0=真无默认包装——BASE/CONTROL/SMF）。
    assert_eq!(
        resolve_wrap(None, None, 1),
        Some(WrapSource::Lazy(LazyResolve::DefaultTable(0x6f0a1760))),
        "[1] FRAME 默认包装"
    );
    assert_eq!(
        resolve_wrap(None, None, 0),
        Some(WrapSource::Lazy(LazyResolve::DefaultTable(0))),
        "[0] BASE 槽 0=真无默认包装"
    );
    assert_eq!(
        resolve_wrap(None, None, 2),
        Some(WrapSource::Lazy(LazyResolve::DefaultTable(0))),
        "[2] CONTROL 槽 0=真无默认包装"
    );
    assert_eq!(
        resolve_wrap(None, None, 38),
        Some(WrapSource::Lazy(LazyResolve::DefaultTable(0))),
        "[38] SIMPLEMESSAGEFRAME 运行时 id=真无默认包装（创建路径未闭=未决④沿留）"
    );
    assert_eq!(
        resolve_wrap(None, None, 39),
        None,
        "越界 id 不建模（未决③）"
    );

    // MENU 装配子件通道（job C 体）：+0x12c/+0x130 两门各经 FUN_6f090750(0,0,..)
    // 实例化→FUN_6f0ac110/0ac160——+0x12c 通道装配消费实证（E-0173 未决①后半闭合）。
    assert_eq!(
        ftg::MENU_CHILD_A_OFF,
        war3::fdf::registry::variant_targets::IFD_OFF_ALT_CHANNEL,
        "+0x12c=E-0173 备用通道同一偏移（装配侧消费实证）"
    );
    // MENU 装配打底=FRAME 装配（表[1]）；走查门 def+0x48&2 沿 +0x44 子链。
    assert_eq!(
        ASSEMBLY_DISPATCH_TABLE_VALUES[ftg::FRAME_ASSEMBLY_SLOT],
        ftg::FRAME_ASSEMBLY,
        "MENU 装配先调表[1] FRAME 打底"
    );

    // FRAME 构造 +0x100 清零的存在性守卫（字节级自洽）：COMPLEX 节点 0x104 恰含
    // +0x100；BASE 节点 0x50 不含——位 0x2 门=字段存在性。
    assert_eq!(
        ftg::FRAME_CTOR_ZERO_DWORD * 4,
        ftg::WRAP_SLOT_OFF,
        "in_ECX[0x40]→+0x100"
    );
    assert!(
        ftg::COMPLEX_NODE_SIZE > ftg::WRAP_SLOT_OFF,
        "COMPLEX 节点含 +0x100"
    );
    assert!(
        ftg::BASE_NODE_SIZE <= ftg::WRAP_SLOT_OFF,
        "BASE 节点不含 +0x100"
    );
    // 位 0x2 恰=「有 +0x100 字段」的存在面：FRAME 谱系 26 型有位、BASE+SIMPLE 7 型无。
    let with_100: Vec<&str> = TYPE_CTOR_ROWS
        .iter()
        .filter(|r| row_mask(r) & 0x2 != 0)
        .map(|r| r.name)
        .collect();
    assert_eq!(with_100.len(), 26);
}

/// E-0173×E-0225 交叉对合：七 GLUE 变体派发→基型谱系位 0x2 命中→Glue 工厂装入
/// +0x100→读方 Installed 短路；七基型全 FRAME 谱系（无 SIMPLE 谱系基）——备用
/// +0x12c 通道对七变体恒不取（活注册器 node+0x20 恒 0 同象）。
#[test]
fn e0173_glue_swap_to_installed_cross() {
    let data = load();
    let ft = frame_types(&data);
    let reg = VariantRegistry::boot(&ft).expect("boot 变体注册");

    for (name, base, derived_factory) in DERIVED_ROWS {
        let node = reg
            .find_derived(name)
            .unwrap_or_else(|| panic!("{name} 节点"));
        assert_eq!((node.name.as_str(), node.base.as_str()), (name, base));
        assert_eq!(node.factory_va, derived_factory, "{name} 派生工厂");
        let base_row = TYPE_CTOR_ROWS
            .iter()
            .find(|r| r.name == base)
            .unwrap_or_else(|| panic!("基型 {base} 在 33 型全表"));
        let bits = row_mask(base_row);
        // 位域门（E-0173 install_channels 以位域为入参——此处位域=raw 全表定谳）。
        let install = install_channels(bits, node);
        assert_eq!(
            install.glue_factory,
            Some(derived_factory),
            "{name}：基型 {base} 位 0x2 命中→Glue 工厂装 +0x100"
        );
        assert_eq!(
            install.alt_factory, None,
            "{name}：位 0x2 命中则不走 +0x12c 通道"
        );
        // 读方视角：+0x100 已装值短路（Installed=派生工厂）。
        assert_eq!(
            resolve_wrap(install.glue_factory, None, base_row.slot),
            Some(WrapSource::Installed(derived_factory)),
            "{name} 读方短路面"
        );
        // 七基型全 FRAME 谱系：备用通道基型不存在（位 0x8000000 恒缺）。
        assert_eq!(bits & 0x8000000, 0, "{name} 基型 {base} 非 SIMPLE 谱系");
    }
    // GLUEBUTTON 硬锚对合（E-0030 行+E-0016 槽）。
    let bt = ft.get("BUTTON").expect("BUTTON 主表");
    assert_eq!((bt.index, bt.factory_va), (3, 0x6f077720));
    match reg.dispatch("GLUEBUTTON") {
        VariantDispatch::DerivedFallback {
            base_index,
            base_factory_va,
            ..
        } => {
            assert_eq!((base_index, base_factory_va), (3, 0x6f077720));
        }
        other => panic!("GLUEBUTTON 应派生兜底，遇 {other:?}"),
    }
    // 工厂层 33 型不含派生名（E-0065 ⑦ 收口沿 e0173 先例复钉）。
    for (name, _, _) in DERIVED_ROWS {
        assert!(war3::framedef::factory(name).is_none(), "{name} 不在工厂层");
    }
}

/// 事实⑥：FUN_6f078700 重复属性守卫（raw 体直译）——数组3=可重复旗标（E-0069
/// 未决②修正=勘误候选②承载）、数组4=运行时已出现位图、数组2=死列；E-0085
/// 未决③（0x101 栈副本消费方=FUN_6f078700）闭合注记。
#[test]
fn duplicate_guard_e0069_e0085_closure() {
    // valB=0（块内仅首见）：首见放行→重复拒（→FUN_6f07fa10 duplicate 错误面）。
    let mut c = AttrRowCopy::new(vec![0x10, 0x20, 0x30], vec![0, 0, 0], vec![0, 0, 0]);
    assert!(c.duplicate_guard(0x10), "首见放行");
    assert!(!c.duplicate_guard(0x10), "重复+valB=0 → 拒");
    assert!(c.duplicate_guard(0x99), "未命中（count 尽）放行");
    assert_eq!(c.seen(), &[1, 0, 0], "数组4=运行时已出现位图（仅首见置位）");

    // valB=1（允许多次，如 SetPoint/Backdrop 族 19 条）：重复放行。
    let mut d = AttrRowCopy::new(vec![0x40], vec![0], vec![1]);
    assert!(d.duplicate_guard(0x40), "首见放行");
    assert!(d.duplicate_guard(0x40), "重复+valB=1 → 放行");
    assert!(d.duplicate_guard(0x40), "三次仍放行");
    assert_eq!(d.seen(), &[1], "位图置位不回退");

    // seen!=0 && valb==0 是唯一拒面；seen=0 时不拒（体序：先 seen 后 valb）。
    let mut e = AttrRowCopy::new(vec![0x50], vec![1], vec![1]);
    assert!(e.duplicate_guard(0x50));
    assert!(e.duplicate_guard(0x50), "valB=1 → seen 已置仍放行");

    // 数组2（valC）=死列：任意值不改变判定（无消费方——170 条恒 0 的结构性对应）。
    let seq = [0x61u32, 0x62, 0x61, 0x62, 0x63];
    let run = |valc_val: u32| {
        let mut g = AttrRowCopy::new(vec![0x61, 0x62, 0x63], vec![valc_val; 3], vec![0, 1, 0]);
        seq.iter()
            .map(|&t| g.duplicate_guard(t))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        run(0),
        run(0xdead_beef),
        "valC 恒 0 列与任意值列判定全同=死列"
    );
    assert_eq!(
        run(0),
        vec![true, true, false, true, true],
        "基线序列（首见/允重复/拒/未中）"
    );

    // 空行（count=0）恒放行（体首判 *in_ECX!=0）。
    let mut f = AttrRowCopy::new(vec![], vec![], vec![]);
    assert!(f.duplicate_guard(0x1));
    // 副本布局锚（0x101 dword）与源行偏移（0x430 行内）互证。
    assert_eq!(
        ftg::GUARD_OFF_SEEN - ftg::GUARD_OFF_VALB,
        0x40,
        "数组3→数组4 段距 0x40 dword"
    );
    assert_eq!(
        ftg::ROW_OFF_VALB - ftg::ROW_OFF_VALC,
        0x100,
        "行内数组2→数组3 段距 0x100"
    );
    assert_eq!(
        ftg::ROW_OFF_SEEN - ftg::ROW_OFF_VALB,
        0x100,
        "行内数组3→数组4 段距 0x100"
    );
    assert!(
        ftg::ROW_OFF_SEEN + 0x100 <= war3::framedef::ATTR_ROW_SIZE as usize,
        "四数组段收于行内（0x308+0x100=0x408 ≤ 行宽 0x430；行其余字段 0x408..0x430 \
         属 E-0066/E-0073 行布局面，本刀不宣称）"
    );
}

/// 事实⑦：bit==32 别名=全类型通用六条——alias 机制、BASE 位 0 恒置前提、
/// SIMPLEMESSAGEFRAME 经别名命中自身（E-0066 未决③定案承载）。
#[test]
fn bit32_alias_universal_entries() {
    // 建表器过滤式 `test mask,1<<(bit&31)`：bit==32 → 1<<0。
    assert_eq!(alias_bit(32), 1, "1<<(32&31)=1<<0");
    assert_eq!(alias_bit(0), 1);
    assert_eq!(alias_bit(31), 0x80000000, "槽 31 已占位（SIMPLESTATUSBAR）");
    // 前提：全体构造链根 BASE 恒置位 0 → 33 行掩码位 0 全 1。
    for r in &TYPE_CTOR_ROWS {
        assert_eq!(row_mask(r) & 1, 1, "{} 位 0 恒置（BASE 根）", r.name);
    }
    // 六条 bit==32 条目 → 位 0 → 全 33 型命中=全类型通用。
    for &tok in &ftg::UNIVERSAL_BIT0_TOKENS {
        let _ = tok; // token 锚已在 anchor_constants_pinned 钉死
        for r in &TYPE_CTOR_ROWS {
            assert_ne!(
                row_mask(r) & alias_bit(32),
                0,
                "{} 命中 bit==32 条目（别名→位 0）",
                r.name
            );
        }
    }
    // SIMPLEMESSAGEFRAME（槽 32）经同一别名命中自身（相容门 &0x1f 别名侧）。
    let smf = TYPE_CTOR_ROWS
        .iter()
        .find(|r| r.name == "SIMPLEMESSAGEFRAME")
        .expect("SMF 行");
    assert_eq!(smf.slot, 32);
    assert!(smf.writes.is_empty(), "SMF 构造无 own 位可置");
    assert!(compat_gate(row_mask(smf), 32), "SMF 相容门经别名位 0 恒过");
    // 连带：位 3/26 可达（勘误候选③已在前测承载）——别名六条与守卫尾槽无涉。
}

/// 事实⑤：兜底表无静态填充方——静态文件字节=初始化前零态；构造体运行时写
/// 掩码 -1（raw 体 in_ECX[9]=0xffffffff）；读侧 FUN_6f0785b0 活字节含两处
/// `CMP EAX,-1; JZ` 短路序（行内槽 +0x42c 检查与全局掩码 [0x6fbb9074] 检查）
/// ⇒ 兜底分支静态永不命中（E-0066 未决①定案）。
#[test]
fn fallback_table_static_zero_and_read_side_shortcircuit() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE 解析");

    // 静态文件字节：桶/掩码两址落 .data 未初始化尾（VSZ 0xa163c > raw 0x5f000）
    // ——文件无字节，运行时才经 CRT 桩→FUN_6f077a90 建表（「CRT 构空表」的
    // 字节级对应）。掩码=-1 为运行时态，由 raw 构造体定谳（in_ECX[9]=0xffffffff）。
    for (label, va) in [
        ("桶 +0x1c", ftg::FALLBACK_BUCKETS),
        ("掩码 +0x24", ftg::FALLBACK_MASK),
    ] {
        let rva = pe
            .va_to_rva(va)
            .unwrap_or_else(|| panic!("{label} VA {va:#x} 段归属"));
        assert!(
            pe.read_u32(rva).is_none(),
            "{label} ({va:#x}) 静态文件竟然可读——BSS 定位前提变化，重新取证"
        );
    }
    // 运行时态（raw 体定谳）：掩码=-1 → 读侧短路判据恒 false。
    assert!(!fallback_branch_taken(-1), "掩码 -1 → JZ 跳过兜底");
    assert!(
        fallback_branch_taken(0),
        "非 -1 才可能走兜底（活档永不出现）"
    );

    // 读侧活字节（本窗新钉，补摘要转录）：FUN_6f0785b0 序首含
    // `imul edx,[eax+0x2c],0x430; add edx,[0x6fbb898c]; mov eax,[edx+0x42c];
    //  cmp eax,-1; jz`（行内槽 -1 哨兵）与 `mov eax,[0x6fbb9074]; cmp eax,-1; jz`
    // （全局掩码）两处短路。
    let body = pe
        .read(pe.va_to_rva(ftg::FALLBACK_READ_SIDE).expect("读侧 VA"), 160)
        .expect("读侧体字节");
    let row_gate: [u8; 23] = [
        0x69, 0x50, 0x2c, 0x30, 0x04, 0x00, 0x00, // imul edx,[eax+0x2c],0x430
        0x03, 0x15, 0x8c, 0x89, 0xbb, 0x6f, // add edx,[0x6fbb898c]
        0x8b, 0x82, 0x2c, 0x04, 0x00, 0x00, // mov eax,[edx+0x42c]
        0x83, 0xf8, 0xff, 0x74, // cmp eax,-1 ; jz
    ];
    assert!(
        body.windows(row_gate.len()).any(|w| w == row_gate),
        "读侧行内槽短路序缺失：{}",
        hex(body)
    );
    let mask_gate: [u8; 9] = [
        0xa1, 0x74, 0x90, 0xbb, 0x6f, // mov eax,[0x6fbb9074]
        0x83, 0xf8, 0xff, 0x74, // cmp eax,-1 ; jz
    ];
    assert!(
        body.windows(mask_gate.len()).any(|w| w == mask_gate),
        "读侧全局掩码短路序缺失：{}",
        hex(body)
    );
    // 0x430 行宽与注册表对象基址同源互证（imul/add 两立即数已在 row_gate 钉死）。
    assert_eq!(0x430u32, war3::framedef::ATTR_ROW_SIZE);
    assert_eq!(
        0x6fbb898c,
        war3::fdf::registry::variant_targets::RUNTIME_DERIVED_TABLE - 8,
        "读侧行基=[0x6fbb898c]（注册表对象 DAT_6fbb898c=E-0173 同源锚 -8 自洽）"
    );
}

/// 勘误候选注记汇总（按档不改原档）：三条直接承载面+另三条锚面，逐条以常量
/// 对合钉住（归属窗复核后落原档）。
#[test]
fn correction_candidates_annotations() {
    // ①E-0052 未决③/摘要二「无包装 8 型」→ 3 型（事实④；前测活档承载）。
    assert_eq!(TRUE_NO_WRAPPER.len(), 3);
    assert_eq!(
        WRAPPER_TABLE_VALUES.iter().filter(|&&v| v != 0).count(),
        30,
        "33 型口径 30 有默认包装（带内 29 体+跨单元体同象）"
    );
    // ②E-0069 未决②「valB 疑块内语句位」→ 可重复旗标（事实⑥；前测行为承载）。
    let mut g = AttrRowCopy::new(vec![7, 7], vec![0, 0], vec![1, 0]);
    assert!(
        g.duplicate_guard(7) && g.duplicate_guard(7),
        "valB=1 允重复"
    );
    // ③E-0066 未决③/E-0069 事实④/E-0073「缺 3/26」→ 两位可达（事实⑦；前测承载）。
    assert_ne!(row_mask(&TYPE_CTOR_ROWS[8]) & 0x8, 0, "位 3");
    assert_ne!(row_mask(&TYPE_CTOR_ROWS[26]) & 0x4000000, 0, "位 26");
    // 另三条锚面：E-0188 续段址/E-0075 vftable 名/E-0085 消费方 callsite。
    assert_eq!(ftg::ASSEMBLY_DISPATCH_TABLE + 0x84, 0x6f95a524);
    assert!(ftg::FALLBACK_VFTABLE_NAME.starts_with("TSHashTable<FRAMETYPETAGS"));
    assert_eq!(ftg::DUPLICATE_GUARD, 0x6f078700);
    assert_eq!(ftg::DUPLICATE_GUARD_CALLSITE, 0x6f078678);
    // 新发现注记锚：SIMPLE 族掩码 raw 合成值（摘要转写偏差以 raw 为准——
    // 前测 EXPECTED_MASKS 已逐行钉）+ MENU 装配槽位活档 20。
    let ssb = TYPE_CTOR_ROWS
        .iter()
        .find(|r| r.name == "SIMPLESTATUSBAR")
        .expect("SSB 行");
    assert_eq!(
        row_mask(ssb),
        0x88000001,
        "SIMPLESTATUSBAR=BASE|SIMPLEFRAME|位31（raw in_ECX|=0x80000000；事实⑦自洽）"
    );
    assert_eq!(
        ASSEMBLY_DISPATCH_TABLE_VALUES[20], 0x6f094510,
        "MENU 装配活档 0 基槽 20"
    );
}
