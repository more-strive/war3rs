//! E-0178 证据契约：CDialogWar3 装配函数族 + 两层包装接线（CRT 桩→IG 全局带）
//! + CAgent 24 槽静态表 + 59 槽族同基类判等 + 网络命令静态表（刀B，2026-11-12）。
//!
//! 期望值全部取自 E-0178 登记（`docs/evidence/e0178.md` 详情档 H1-H4 +
//! 自足摘要 `evidence/summaries/e0178-static.txt`（§1-§6，断言 66/66）与
//! `evidence/summaries/e0178-bridge.txt`（§A1/A2/A4/B/C2/D/E，断言 51/51）），
//! 不从实现输出倒推、不自造。语料缺失=测试红（沿 dialog_e0089 先例）。
//!
//! 网络命令**接线面**（命令泵 FUN_6f3086a0/序列化对/fire 终端 FUN_6f30ada0）
//! 本刀不落码——E-0178 H3 的分发序结论仅登记在 dialog.rs 注释，静态表
//! （2 槽壳/三构造体/vt 引用/消费直调位点）收进 dialog.rs 并在此活档复现。

mod common;

use common::sha256;
use std::path::Path;
use war3::dialog::{
    verify_fifty_nine_family, verify_fifty_nine_secondary, AgentSlot, AssemblyBind, BaseVtRow,
    Family59Row, IgFactory, IgStub, NetCmdCtor, ASSEMBLY_NAME_BAND_TOTAL, ASSEMBLY_RESOLVE_SITES,
    ASSEMBLY_SIBLINGS, ASSEMBLY_SIBLING_NAME_SITES, ATEXIT_REGISTER_VA, ATEXIT_THUNK_BAND_BASE,
    CAGENT_BASE_CHAIN, CAGENT_DISPATCH_CASES, CAGENT_EMPTY_SLOTS, CAGENT_VT_SLOTS, CDIALOG_BASE,
    CDIALOG_WAR3_ALLOC_SIZE, CDIALOG_WAR3_BINDS, CDIALOG_WAR3_FRAME_TYPE,
    CDIALOG_WAR3_MAINFRAME_OFFSET, CDIALOG_WAR3_PTR_REF_VA, CFRAME_BASE, CFRAME_TO_CDELTA_DELTAS,
    DIALOGWAR3_FDF_PATH, FAMILY_59, GAMERESULT_CTOR_VA, GAMERESULT_SLOT3_VA,
    GAMERESULT_SLOT3_ZERO_EVENT_VA, GAMERESULT_SLOT55_VA, HASH_CTOR_E8_SITE_COUNT, IG_CRT_STUBS,
    IG_FACTORIES, IG_THUNK_DESTRUCTOR_VA, IG_VT_CALLIANCES_SLOTS, JASS_DISPATCH_GATE,
    JASS_TYPE_ID_CAGENT, NETCMD_BASE_CHAIN, NETCMD_BUTTONCLICK_VT_REFS,
    NETCMD_BUTTONCLICK_VT_SLOTS, NETCMD_CLICK_VT_REFS, NETCMD_CLICK_VT_SLOTS,
    NETCMD_CONSUME_CALL_SITES, NETCMD_CTORS, REGISTRY_INSERT_VA,
};
use war3::pe::PeImage;

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
/// E-0002 RTTI 类名全表（基表/基类链名独立互证面）。
const E0002_RTTI_NAMES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0002-rtti-all-classes.txt"
);

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn load() -> Vec<u8> {
    let path = Path::new(GAME_DLL);
    assert!(path.exists(), "缺基准目标 Game.dll");
    let data = std::fs::read(path).expect("Game.dll 读取失败");
    assert_eq!(
        hex(&sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll 哈希与 E-0178 登记不符"
    );
    data
}

/// VA 处代码字节（.text 零桥机械读）。
fn code_bytes<'a>(pe: &PeImage<'a>, va: u32, len: usize) -> &'a [u8] {
    pe.read(pe.va_to_rva(va).expect("va 映射"), len)
        .expect("读字节")
}

/// .text 内 E8 rel32 直调 `target` 的全部位点（static §5 同口径扫描）。
fn e8_call_sites(pe: &PeImage<'_>, target: u32) -> Vec<u32> {
    let sec = pe.section(".text").expect(".text");
    let data = pe
        .read(sec.virtual_address, sec.raw_size as usize)
        .expect(".text 字节");
    let base = pe.image_base() + sec.virtual_address;
    let mut out = Vec::new();
    for i in 0..data.len().saturating_sub(5) {
        if data[i] != 0xe8 {
            continue;
        }
        let rel = i32::from_le_bytes(data[i + 1..i + 5].try_into().unwrap());
        let site = base + i as u32;
        if site.wrapping_add(5).wrapping_add(rel as u32) == target {
            out.push(site);
        }
    }
    out
}

/// .rdata/.data 内 4 对齐 dword==`value` 的全部存放位 VA。
fn dword_refs(pe: &PeImage<'_>, value: u32) -> Vec<u32> {
    let mut out = Vec::new();
    for name in [".rdata", ".data"] {
        let Some(sec) = pe.section(name) else {
            continue;
        };
        let data = pe
            .read(sec.virtual_address, sec.raw_size as usize)
            .expect("节字节");
        let base = pe.image_base() + sec.virtual_address;
        for i in (0..data.len().saturating_sub(3)).step_by(4) {
            if u32::from_le_bytes(data[i..i + 4].try_into().unwrap()) == value {
                out.push(base + i as u32);
            }
        }
    }
    out
}

/// `mov ecx,<名串>` 位点复现：0xb9 + imm32 → C 串==登记名（static §D 形态）。
fn assert_name_site(pe: &PeImage<'_>, site_va: u32, expect: &str) {
    let b = code_bytes(pe, site_va, 5);
    assert_eq!(b[0], 0xb9, "{site_va:#x} 应为 mov ecx,imm32（§D 扫描形态）");
    let imm = u32::from_le_bytes(b[1..5].try_into().unwrap());
    let s = pe
        .cstr(pe.va_to_rva(imm).expect("名串 va 映射"), 96)
        .unwrap_or_else(|| panic!("{site_va:#x} 名串不可读"));
    assert_eq!(s, expect, "{site_va:#x} 名串与 §D 登记不符");
}

/// COL+0x10 → CHD → 基类数组（x86 VA 布局），返回修饰名链（static §1 口径）。
fn rtti_base_chain<'a>(pe: &PeImage<'a>, col_va: u32) -> Vec<&'a str> {
    let chd = pe
        .read_u32(pe.va_to_rva(col_va + 0x10).expect("col 映射"))
        .expect("CHD va");
    let num = pe.read_u32(pe.va_to_rva(chd + 8).unwrap()).expect("基类数");
    let bca = pe
        .read_u32(pe.va_to_rva(chd + 0xc).unwrap())
        .expect("基类数组");
    let mut out = Vec::new();
    for i in 0..num {
        let bcd = pe
            .read_u32(pe.va_to_rva(bca + i * 4).unwrap())
            .expect("BCD");
        let td = pe.read_u32(pe.va_to_rva(bcd).unwrap()).expect("TD");
        out.push(
            pe.cstr(pe.va_to_rva(td + 8).unwrap(), 96)
                .unwrap_or_else(|| panic!("基类 {i} 名不可读")),
        );
    }
    out
}

// ---------------------------------------------------------------------------
// H1 装配函数族
// ---------------------------------------------------------------------------

/// 名字带 26 处（static §D 全表）：8 绑定 + 兄弟 18 位点逐条 mov ecx 门复现；
/// 兄弟归属分组 3/3/12（resolve 四位点 + H1 正文点名）。
#[test]
fn assembly_name_band_26_sites_live() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE");
    assert_eq!(
        ASSEMBLY_NAME_BAND_TOTAL, 26,
        "名字带合计 26 处（e0178.md H1/static §D）"
    );
    // 8 绑定位点（§D 首组；A1 同体 8 连伪码对齐）。
    for bind in CDIALOG_WAR3_BINDS.iter() {
        assert_name_site(&pe, bind.site_va, bind.name);
    }
    // 兄弟体 18 位点（§D 其余；owner=0x6f28ff90/0x6f290210/0x6f2902c0）。
    for (owner, site, name) in ASSEMBLY_SIBLING_NAME_SITES.iter() {
        assert_name_site(&pe, *site, name);
        assert!(
            ASSEMBLY_SIBLINGS.contains(owner),
            "兄弟位点 {site:#x} owner {owner:#x} 不在装配族 4 体内"
        );
    }
    // 分组计数（H1：0x6f28ff90 带 3 / 0x6f290210 带 3 / 0x6f2902c0 带 12）。
    let count_of = |owner: u32| {
        ASSEMBLY_SIBLING_NAME_SITES
            .iter()
            .filter(|(o, _, _)| *o == owner)
            .count()
    };
    assert_eq!(
        count_of(0x6f28_ff90),
        3,
        "ListScrollBar 变体带（H1 正文点名）"
    );
    assert_eq!(
        count_of(0x6f29_0210),
        3,
        "ConfirmOKButton 变体带（H1 正文点名）"
    );
    assert_eq!(
        count_of(0x6f29_02c0),
        12,
        "GameplayPanel 变体带（resolve 定界 0x6f290450）"
    );
    assert_eq!(
        CDIALOG_WAR3_BINDS.len() + ASSEMBLY_SIBLING_NAME_SITES.len(),
        26
    );
    // 3 Backdrop（刀面口径：8 绑定中恰 3 名带 Backdrop 后缀）。
    assert_eq!(
        CDIALOG_WAR3_BINDS
            .iter()
            .filter(|b| b.name.ends_with("Backdrop"))
            .count(),
        3,
        "3 Backdrop（H1：OK/Yes/NoBackdrop）"
    );
    // resolve 四位点归属实测（bridge §C2）逐条复现：位点属 owner 体而非 0x6f28fcf0。
    assert_eq!(
        ASSEMBLY_RESOLVE_SITES,
        [
            (0x6f28_ff99, 0x6f28_ff90),
            (0x6f29_0215, 0x6f29_0210),
            (0x6f29_0326, 0x6f29_02c0),
            (0x6f29_0450, 0x6f29_02c0),
        ],
        "job-d resolve 四位点（bridge §C2）"
    );
    for (_, owner) in ASSEMBLY_RESOLVE_SITES.iter() {
        assert!(
            war3::rtti::is_code(&pe, *owner),
            "兄弟体 {owner:#x} 应落 .text"
        );
    }
}

/// 8 按名绑定对（static §D 位点 + bridge §A1 伪码写入偏移）：偏移带
/// 0x18c..0x1a8 步长 4；主帧槽 0x188；帧类型 0x2ed；分配 0x2a4=676B。
#[test]
fn assembly_binds_offsets_and_constants() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE");
    // 偏移带：A1 伪码 in_ECX[99..0x6a]（99*4=0x18c..0x6a*4=0x1a8）。
    for (i, bind) in CDIALOG_WAR3_BINDS.iter().enumerate() {
        assert_eq!(
            bind.member_offset,
            0x18c + (i as u32) * 4,
            "绑定 {i} 偏移：§A1 伪码写下标序（序对齐=伪码 8 连写下标序↔§D 位点地址升序）"
        );
        assert!(war3::rtti::is_code(&pe, bind.site_va), "位点应落 .text");
    }
    // A1 常量面（e0178.md H1「0x6f28fcf0 体定案」）。
    assert_eq!(
        CDIALOG_WAR3_MAINFRAME_OFFSET, 0x188,
        "主帧槽 in_ECX[0x62]（§A1）"
    );
    assert_eq!(
        CDIALOG_WAR3_FRAME_TYPE, 0x2ed,
        "帧类型 0x2ed=749（0x2ee=CDialog，E-0070 相邻）"
    );
    assert_eq!(
        CDIALOG_WAR3_ALLOC_SIZE, 0x2a4,
        "Ordinal_401(0x2a4,..) 分配 676B（§A1）"
    );
    assert_eq!(CDIALOG_WAR3_ALLOC_SIZE as u32, 676);
    // FDF 档名引用锚（H1：E-0007 语料行 24 引用，不重读 MPQ）。
    assert_eq!(DIALOGWAR3_FDF_PATH, "UI\\FrameDef\\Glue\\DialogWar3.fdf");
}

/// 0x6f28fcf0 静态引用面（e0178.md H1）：E8 直调零 + .rdata/.data dword
/// 引用唯一=0x6f97723c（调用机制未逐句=未决①沿留，仅登记引用位）。
#[test]
fn assembly_entry_static_reference_face() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE");
    assert!(
        e8_call_sites(&pe, 0x6f28_fcf0).is_empty(),
        "0x6f28fcf0 E8 直调=零（static §5）"
    );
    let refs = dword_refs(&pe, 0x6f28_fcf0);
    assert_eq!(
        refs,
        vec![CDIALOG_WAR3_PTR_REF_VA],
        "dword 引用唯一 0x6f97723c（H1；表属与消费方未逐句=未决①）"
    );
    assert_eq!(CDIALOG_WAR3_PTR_REF_VA, 0x6f97_723c);
}

// ---------------------------------------------------------------------------
// H1 两层包装接线：CRT 桩带 → InstanceGenerator 全局带
// ---------------------------------------------------------------------------

/// CRT 桩 10 处指令级复现（static §4 三件套 + §4b thunk 头）：
/// `call FUN_6f04d0a0`→`push <thunk>`→`mov dword [全局], <IG vt>`→
/// `call 0x6f77121f`（atexit 注册）→`pop; ret`。
#[test]
fn ig_crt_stubs_byte_level() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE");
    assert_eq!(
        IG_CRT_STUBS.len(),
        10,
        "10 桩（E-0178 H1：10 类型静态 IG 全局对象）"
    );
    for stub in IG_CRT_STUBS.iter() {
        // 桩标记位 = mov 指令 imm32(vt) 字段（§4 桩行 <-- 标记口径）。
        // [stub-6]=c7 05 [disp32=全局][imm32=IG vt] [e8 rel32=atexit] [59 c3]
        let mov = code_bytes(&pe, stub.stub_va - 6, 16);
        assert_eq!(&mov[0..2], &[0xc7, 0x05], "{} mov dword ptr:", stub.class);
        assert_eq!(
            u32::from_le_bytes(mov[2..6].try_into().unwrap()),
            stub.global_va,
            "{} 全局对象 disp32（§4 解码行）",
            stub.class
        );
        assert_eq!(
            u32::from_le_bytes(mov[6..10].try_into().unwrap()),
            stub.ig_vt_va,
            "{} IG vftable imm32（§4 解码行）",
            stub.class
        );
        let site = stub.stub_va + 4;
        assert_eq!(mov[10], 0xe8, "{} atexit call", stub.class);
        let rel = i32::from_le_bytes(mov[11..15].try_into().unwrap());
        assert_eq!(
            site.wrapping_add(5).wrapping_add(rel as u32),
            ATEXIT_REGISTER_VA,
            "{} atexit 注册 0x6f77121f（§4）",
            stub.class
        );
        let tail = code_bytes(&pe, stub.stub_va + 9, 2);
        assert_eq!(tail, &[0x59, 0xc3], "{} pop; ret（§4 桩尾）", stub.class);
        // 桩前体：push <thunk>（stub-11）+ call FUN_6f04d0a0（stub-16）。
        let push = code_bytes(&pe, stub.stub_va - 11, 5);
        assert_eq!(push[0], 0x68, "{} push thunk", stub.class);
        assert_eq!(
            u32::from_le_bytes(push[1..5].try_into().unwrap()),
            stub.thunk_va,
            "{} atexit thunk（§4 解码行）",
            stub.class
        );
        let call = code_bytes(&pe, stub.stub_va - 16, 5);
        assert_eq!(call[0], 0xe8, "{} 哈希表构造器 call", stub.class);
        let rel = i32::from_le_bytes(call[1..5].try_into().unwrap());
        assert_eq!(
            (stub.stub_va - 16).wrapping_add(5).wrapping_add(rel as u32),
            REGISTRY_INSERT_VA,
            "{} FUN_6f04d0a0（E-0178 精化：通用哈希表构造器）",
            stub.class
        );
    }
    // atexit thunk 带首例（§4b）：mov ecx,0x6fbe44cc; jmp 0x6f04d0e0
    // （对象=0x6fbe44c8+4——析构内嵌哈希表子对象）。
    assert_eq!(ATEXIT_THUNK_BAND_BASE, 0x6f94_6190, "thunk 带首址（§4b）");
    let head = code_bytes(&pe, ATEXIT_THUNK_BAND_BASE, 10);
    assert_eq!(head[0], 0xb9, "mov ecx,imm32");
    assert_eq!(
        u32::from_le_bytes(head[1..5].try_into().unwrap()),
        0x6fbe_44cc,
        "thunk 对象=全局+4（§4b）"
    );
    assert_eq!(head[5], 0xe9, "jmp rel32");
    let rel = i32::from_le_bytes(head[6..10].try_into().unwrap());
    assert_eq!(
        (ATEXIT_THUNK_BAND_BASE + 10).wrapping_add(rel as u32),
        IG_THUNK_DESTRUCTOR_VA,
        "jmp IG 析构 0x6f04d0e0（§4b；目标从 jmp 指令末尾起算）"
    );
    // IG vtable 3 槽样本（H1「IG vtable 3 槽≠工厂」static 外快验）：
    // IG<CAlliances> vt 0x6f96fe94 三槽。
    let vt = war3::rtti::read_vtable(&pe, 0x6f96_fe94).expect("IG<CAlliances> 表");
    assert_eq!(
        vt.slots,
        IG_VT_CALLIANCES_SLOTS.to_vec(),
        "IG<CAlliances> 3 槽（H1）"
    );
}

/// 工厂 10 体（bridge §A2）+ 与 GENERATOR_PAIRS/GENERATOR_FACTORIES 既有面对齐；
/// FUN_6f04d0a0 全 .text E8 位点 3819（static §5）。
#[test]
fn ig_factories_and_pair_consistency() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE");
    assert_eq!(
        IG_FACTORIES.len(),
        10,
        "工厂 10 体（H1：前 7=E-0084 面，+3 增补）"
    );
    // 前 7 体与 E-0084 GENERATOR_FACTORIES 完全一致（勘误候选①：精化不推翻旧面）。
    for (i, f) in IG_FACTORIES.iter().take(7).enumerate() {
        assert_eq!(
            f.va,
            war3::dialog::GENERATOR_FACTORIES[i],
            "工厂 {i} 与 E-0084 面一致"
        );
    }
    for f in IG_FACTORIES.iter() {
        assert!(
            war3::rtti::is_code(&pe, f.va),
            "工厂 {} {:#x} 落 .text",
            f.class,
            f.va
        );
        assert_ne!(f.ctor_imm, 0);
    }
    // 每工厂类 ↔ CRT 桩全局带 ↔ GENERATOR_PAIRS 三面同集（10 类）。
    let pair_classes: Vec<&str> = war3::dialog::GENERATOR_PAIRS
        .iter()
        .map(|p| p.class)
        .collect();
    let stub_classes: Vec<&str> = IG_CRT_STUBS.iter().map(|s| s.class).collect();
    let factory_classes: Vec<&str> = IG_FACTORIES.iter().map(|f| f.class).collect();
    for class in &factory_classes {
        assert!(
            pair_classes.contains(class),
            "{class} 缺生成器对（E-0084 面）"
        );
        assert!(
            stub_classes.contains(class),
            "{class} 缺 CRT 桩（E-0178 面）"
        );
    }
    // 桩的 IG vt 与生成器对同类 vt 一致（两层登记互证）。
    for stub in IG_CRT_STUBS.iter() {
        let pair = war3::dialog::GENERATOR_PAIRS
            .iter()
            .find(|p| p.class == stub.class)
            .expect("桩类应有生成器对");
        assert_eq!(
            stub.ig_vt_va, pair.gen_vt_va,
            "{} IG vt 两面一致",
            stub.class
        );
    }
    // FUN_6f04d0a0 全 .text E8 位点计数（static §5：3819 处）。
    assert_eq!(HASH_CTOR_E8_SITE_COUNT, 3819, "位点数登记（static §5）");
    assert_eq!(
        e8_call_sites(&pe, REGISTRY_INSERT_VA).len(),
        HASH_CTOR_E8_SITE_COUNT,
        "活档复算 E8 位点 3819（通用哈希表构造器，非注册表专器）"
    );
}

// ---------------------------------------------------------------------------
// H2 CAgent 24 槽
// ---------------------------------------------------------------------------

/// CAgent vt 0x6f950bd0 24 槽活档直读（static §1）+ 定名表 + 空体/实质划分
/// + 槽7/22 双自证门 + 分发 case 域 + 基类链。
#[test]
fn cagent_24_slots_live() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE");
    let vt = war3::rtti::read_vtable(&pe, 0x6f95_0bd0).expect("CAgent 表");
    assert_eq!(vt.slots.len(), 24, "24 槽（H2）");
    for (i, slot) in CAGENT_VT_SLOTS.iter().enumerate() {
        assert_eq!(vt.slot(i), Some(slot.va), "槽 {i} 值（static §1 直读表）");
        assert!(war3::rtti::is_code(&pe, slot.va), "槽 {i} 落 .text");
        assert!(!slot.name.is_empty());
    }
    // 空体 10 槽/实质 14 槽（H2：3/8/10/11/12/13/16/17/18/19 空）。
    assert_eq!(CAGENT_EMPTY_SLOTS, [3, 8, 10, 11, 12, 13, 16, 17, 18, 19]);
    assert_eq!(24 - CAGENT_EMPTY_SLOTS.len(), 14, "实质槽 14（H2）");
    // 槽7 类型 ID getter：return 0x2b616761（B §slot7；与第十四面常量互证）。
    assert_eq!(CAGENT_VT_SLOTS[7].va, 0x6f03_8b90);
    // 槽22 类型名 getter：mov eax,<"CAgent">; ret（B §slot22 自证）。
    assert_eq!(CAGENT_VT_SLOTS[22].va, 0x6f02_19b0);
    let b = code_bytes(&pe, CAGENT_VT_SLOTS[22].va, 5);
    assert_eq!(b[0], 0xb8, "mov eax,imm32");
    let sva = u32::from_le_bytes(b[1..5].try_into().unwrap());
    let s = pe
        .cstr(pe.va_to_rva(sva).expect("串 va"), 16)
        .expect("类型名串");
    assert_eq!(s, "CAgent", "槽22 return \"CAgent\"（H2 自证）");
    // 槽6 分发器 case 域（B §slot6：param_1 四字符码 switch）+ 槽23 门码。
    assert_eq!(
        CAGENT_DISPATCH_CASES,
        [
            0x6370_2661,
            0x6370_2662,
            0x6070_656f,
            0x6070_6965,
            0x6072_746c
        ],
        "分发 case 五码（B §slot6；语义名未证=未决③）"
    );
    let _ = JASS_TYPE_ID_CAGENT; // 0x2b616761（第十四面已有常量，槽7 体锚在 e0197 测试）
    let _ = JASS_DISPATCH_GATE; // 0x2b61676c（槽6/23 会话门）
                                // 基类链（static §1 COL+0x10：CAgent←CObserver←TRefCnt——非帧类）。
    assert_eq!(
        CAGENT_BASE_CHAIN,
        [".?AVCAgent@@", ".?AVCObserver@@", ".?AVTRefCnt@@"]
    );
    assert_eq!(
        rtti_base_chain(&pe, 0x6fa6_afd4),
        CAGENT_BASE_CHAIN.to_vec(),
        "活档基类链（static §1）"
    );
}

// ---------------------------------------------------------------------------
// H4 59 槽族同基类判等
// ---------------------------------------------------------------------------

/// CDialog/CFrame 基表四件套（static §2 正向链）+ CFrame→CDialog 增量三槽。
#[test]
fn base_tables_and_frame_delta() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE");
    for (row, raw) in [
        (CDIALOG_BASE, ".?AVCDialog@@"),
        (CFRAME_BASE, ".?AVCFrame@@"),
    ] {
        let name = pe
            .cstr(pe.va_to_rva(row.td_va + 8).unwrap(), 96)
            .expect("TD 名");
        assert_eq!(name, raw, "{} TD 名（static §2）", row.name);
        let back = pe
            .read_u32(pe.va_to_rva(row.vt_va - 4).unwrap())
            .expect("vt-4 回指");
        assert_eq!(back, row.col_va, "{} vt-4 回指（static §2）", row.name);
        let col = war3::rtti::read_locator(&pe, row.col_va).expect("COL");
        assert_eq!(col.type_descriptor.va, row.td_va, "{} COL→TD", row.name);
        let vt = war3::rtti::read_vtable(&pe, row.vt_va).expect("基表");
        assert_eq!(vt.slots.len(), row.slots, "{} 槽数（static §2）", row.name);
    }
    assert_eq!(
        (CDIALOG_BASE.slots, CFRAME_BASE.slots),
        (59, 57),
        "59/57 槽"
    );
    // CFrame→CDialog 增量恰槽1/3/27（static §2 末行），其余 54 槽同值。
    let dlg = war3::rtti::read_vtable(&pe, CDIALOG_BASE.vt_va).unwrap();
    let frm = war3::rtti::read_vtable(&pe, CFRAME_BASE.vt_va).unwrap();
    for &(slot, frame_v, dialog_v) in CFRAME_TO_CDELTA_DELTAS.iter() {
        assert_eq!(
            frm.slot(slot),
            Some(frame_v),
            "CFrame 槽 {slot}（static §2）"
        );
        assert_eq!(
            dlg.slot(slot),
            Some(dialog_v),
            "CDialog 槽 {slot}（static §2）"
        );
        assert_ne!(frame_v, dialog_v);
    }
    let same = (0..57).filter(|&i| frm.slot(i) == dlg.slot(i)).count();
    assert_eq!(same, 54, "同值 54/57（H4：差恰三槽）");
    // CDialog 基表槽3/27 即「族共享槽」真身（E-0070 覆写面 {1,3,27,55} 对合）。
    assert_eq!(dlg.slot(3), Some(0x6f0a_c020));
    assert_eq!(dlg.slot(27), Some(0x6f0a_c050));
}

/// 六类 59 槽族判等（static §2 差分表活档复现）：覆写槽==登记值，
/// 其余 57 槽全等 CDialog 基表 → 同基类定案（非平行演化）。
#[test]
fn fifty_nine_family_same_base_adjudication() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE");
    assert_eq!(
        verify_fifty_nine_family(&pe).expect("六类主表判等"),
        6,
        "六类主表活档判等（static §2 差分复现）"
    );
    // 覆写面登记锚（static §2 逐行）：五类恰 {1,55}、GameResult {1,3,55}。
    for row in FAMILY_59.iter() {
        let expect: Vec<usize> = row.overrides.iter().map(|(s, _)| *s).collect();
        if row.name == "CGameResultDialog" {
            assert_eq!(expect, vec![1, 3, 55], "GameResult 三覆写（H4）");
        } else {
            assert_eq!(expect, vec![1, 55], "{} 恰两覆写（H4）", row.name);
        }
    }
    // 与既有产品面对齐：IN_GAME 注册行三类的 vt/次表 vt（E-0084/E-0089 面）。
    for (name, main, sec) in [
        ("CGameResultDialog", 0x6f99_0c08, 0x6f99_0cf8),
        ("CSuspendDialog", 0x6f99_4314, 0x6f99_4404),
        ("CUnresponsiveDialog", 0x6f99_4a90, 0x6f99_4b80),
    ] {
        let row = FAMILY_59
            .iter()
            .find(|r| r.name == name)
            .unwrap_or_else(|| panic!("{name} 应在六类族表"));
        assert_eq!(
            (row.main_vt_va, row.secondary_vt_va),
            (main, sec),
            "{name} 与 IN_GAME 面一致"
        );
    }
    // 与 hudframes（E-0209/E-0165 面）交叉互证：vt/slot55/槽3/ctor 四行对齐。
    for (name, wrap, ctor) in [
        ("GameResultDialog", 0x6f34_8520, GAMERESULT_CTOR_VA),
        ("SuspendDialog", 0x6f34_8fc0, 0x6f38_4360),
        ("UnresponsiveDialog", 0x6f34_7f90, 0x6f38_52a0),
        ("GameSaveSplashDialog", 0x6f34_8310, 0x6f38_0940),
    ] {
        let f = war3::hudframes::FRAMES
            .iter()
            .find(|f| f.name == name)
            .unwrap_or_else(|| panic!("hudframes 缺 {name}"));
        let row = FAMILY_59
            .iter()
            .find(|r| r.name.trim_start_matches('C') == name)
            .unwrap_or_else(|| panic!("族表缺 {name}"));
        assert_eq!(f.vt, row.main_vt_va, "{name} vt 两面一致");
        let slot55 = row
            .overrides
            .iter()
            .find(|(s, _)| *s == 55)
            .map(|(_, v)| *v)
            .expect("59 槽族覆写面必含槽55");
        assert_eq!(f.slot55, slot55, "{name} slot55 两面一致");
        assert_eq!(f.ctor, ctor, "{name} ctor（bridge §A4/hudframes）");
        let _ = wrap; // 工厂 wrap 见 hudframes 面（E-0178 §E 复读互证存在即可）
    }
    // GameResult 槽3 本类专有分发器（bridge §A4：event+8==0→0x6f3a5940；
    // else→FUN_6f0ac020 族共享）。
    assert_eq!(GAMERESULT_SLOT3_VA, 0x6f3a_01b0);
    assert_eq!(
        GAMERESULT_SLOT3_ZERO_EVENT_VA, 0x6f3a_5940,
        "零码事件处理（未决⑥ 沿留）"
    );
    assert_eq!(
        GAMERESULT_SLOT55_VA, 0x6f39_5940,
        "槽55 4 按名绑定体（§A4）"
    );
    assert_eq!(
        GAMERESULT_CTOR_VA, 0x6f38_0910,
        "ctor（CDialog 基构造+双 vtable 写）"
    );
}

/// 次表（9 槽）互差分（static §2）：QuickReplayDialog 次表为基，五类仅槽2
/// 异==各自 adjustor thunk（sub ecx,0xb4; jmp 本类析构），其余 8 槽全等。
#[test]
fn fifty_nine_secondary_diff() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE");
    assert_eq!(
        verify_fifty_nine_secondary(&pe).expect("次表互差分"),
        6,
        "六类次表判等（static §2 次表互差分复现）"
    );
    // adjustor thunk 头形（static §2 字节锚）：81 e9 b4 00 00 00 e9
    // = sub ecx,0xb4; jmp rel32。
    for row in FAMILY_59.iter() {
        let head = code_bytes(&pe, row.secondary_thunk2, 7);
        assert_eq!(
            head,
            &[0x81, 0xe9, 0xb4, 0x00, 0x00, 0x00, 0xe9],
            "{} 次表槽2 adjustor thunk 头（sub ecx,0xb4; jmp）",
            row.name
        );
    }
}

// ---------------------------------------------------------------------------
// H3 网络命令静态表（接线面沿留后续刀）
// ---------------------------------------------------------------------------

/// 2 槽壳 + 三构造体指令级复现（static §3）+ vt 引用 + 消费直调位点
/// （static §5）。
#[test]
fn netcmd_static_tables_live() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE");
    // 2 槽壳（static §3：槽0 共享 TRefCnt 释放壳、槽1 各类标量析构）。
    let click = war3::rtti::read_vtable(&pe, 0x6f97_32c4).expect("Click vt");
    let button = war3::rtti::read_vtable(&pe, 0x6f97_32b8).expect("ButtonClick vt");
    assert_eq!(
        click.slots,
        NETCMD_CLICK_VT_SLOTS.to_vec(),
        "Click 2 槽（static §3）"
    );
    assert_eq!(
        button.slots,
        NETCMD_BUTTONCLICK_VT_SLOTS.to_vec(),
        "ButtonClick 2 槽（static §3）"
    );
    assert_eq!(click.slots.len(), 2);
    assert_eq!(
        click.slots[0], button.slots[0],
        "槽0=TRefCnt 引用计数释放壳共享"
    );
    // 基类链五层（static §3）。
    assert_eq!(
        NETCMD_BASE_CHAIN,
        [
            ".?AVCNetCommandDialogClick@@",
            ".?AVCNetCommandBase@@",
            ".?AVCNetEventBase@@",
            ".?AVCEvent@@",
            ".?AVTRefCnt@@",
        ],
        "五层基类链（H3）"
    );
    assert_eq!(
        rtti_base_chain(&pe, 0x6fa7_b28c),
        NETCMD_BASE_CHAIN.to_vec(),
        "Click 活档基类链（static §3）"
    );
    // 三构造体（static §3 无定义带字节定案）。前两体全指令复现；第三体
    // 「邻族」仅 H3 登记命令码 0xa60——vt/子码/-1 带未逐句（活档 -1 带
    // 用 byte mov c6，非 dword c7——非同构，未证不猜），只验体首+命令码。
    assert_eq!(NETCMD_CTORS.len(), 3);
    for ctor in NETCMD_CTORS.iter() {
        // 体形（H3，前两体）：+0 mov [ecx+4],0；+0x9 c7 41 08 <cmd32>；
        // +0x1e 66 c7 41 14 <sub16>；+0x24 c7 01 <vt32>；+0x2a 起四个
        // dword -1（间距 7）；+0x46 ret。
        let head = code_bytes(&pe, ctor.body_va, 7);
        assert_eq!(
            &head[0..3],
            &[0xc7, 0x41, 0x04],
            "{} mov [ecx+4],0",
            ctor.label
        );
        assert_eq!(&head[3..7], &[0, 0, 0, 0]);
        let cmd = code_bytes(&pe, ctor.body_va + 0x9, 7);
        assert_eq!(
            &cmd[0..3],
            &[0xc7, 0x41, 0x08],
            "{} 命令码 mov dword",
            ctor.label
        );
        assert_eq!(
            u32::from_le_bytes(cmd[3..7].try_into().unwrap()),
            ctor.cmd_code,
            "{} 命令码 imm32（H3 速记 0xa69/0xa6a/0xa60 的活档 dword 真值）",
            ctor.label
        );
        let fully_evidenced = ctor.sub_code != 0 && ctor.vt_va != 0;
        if !fully_evidenced {
            continue; // 第三体：仅体首+命令码已证（H3 唯一登记锚）
        }
        let sub = code_bytes(&pe, ctor.body_va + 0x1e, 6);
        assert_eq!(
            &sub[0..4],
            &[0x66, 0xc7, 0x41, 0x14],
            "{} 子码 mov word",
            ctor.label
        );
        assert_eq!(
            u16::from_le_bytes(sub[4..6].try_into().unwrap()),
            ctor.sub_code,
            "{} 子码（H3：0x69/0x6a）",
            ctor.label
        );
        let vt = code_bytes(&pe, ctor.body_va + 0x24, 6);
        assert_eq!(&vt[0..2], &[0xc7, 0x01], "{} vtable 写", ctor.label);
        assert_eq!(
            u32::from_le_bytes(vt[2..6].try_into().unwrap()),
            ctor.vt_va,
            "{} vt 写入（static §3 引用带）",
            ctor.label
        );
        // -1 四字段带（+0x18/+0x1c/+0x20/+0x24，间距 7）+ 尾 ret（+0x46）。
        for (k, off) in [0x18u32, 0x1c, 0x20, 0x24].iter().enumerate() {
            let neg = code_bytes(&pe, ctor.body_va + 0x2a + (k as u32) * 7, 7);
            assert_eq!(
                &neg[0..3],
                &[0xc7, 0x41, *off as u8],
                "{} +{off:#x} 清 -1",
                ctor.label
            );
            assert_eq!(&neg[3..7], &[0xff, 0xff, 0xff, 0xff]);
        }
        assert_eq!(
            code_bytes(&pe, ctor.body_va + 0x46, 1),
            &[0xc3],
            "{} 尾 ret",
            ctor.label
        );
    }
    // vt .text 引用三处×2（static §3 末两行；消费点 0x6f2fa155/0x6f2fa075 在列）。
    for (refs, vt_va) in [
        (NETCMD_CLICK_VT_REFS, 0x6f97_32c4),
        (NETCMD_BUTTONCLICK_VT_REFS, 0x6f97_32b8),
    ] {
        assert_eq!(refs.len(), 3);
        for site in refs.iter() {
            assert!(war3::rtti::is_code(&pe, *site), "引用位 {site:#x} 落 .text");
            let b = code_bytes(&pe, *site, 4);
            assert_eq!(
                u32::from_le_bytes(b.try_into().unwrap()),
                vt_va,
                "引用位 {site:#x} 处 vt 即时数（static §3）"
            );
        }
    }
    // 消费直调位点（static §5：命令泵体内 case 分支各恰一处）。
    assert_eq!(
        NETCMD_CONSUME_CALL_SITES,
        [(0x6f2f_a030, 0x6f30_919e), (0x6f2f_a110, 0x6f30_91cd)],
        "消费点直调位（H3/static §5）"
    );
    for (target, site) in NETCMD_CONSUME_CALL_SITES.iter() {
        assert_eq!(
            e8_call_sites(&pe, *target),
            vec![*site],
            "call {target:#x} 全 .text 恰一位于 {site:#x}"
        );
    }
}

/// 本刀新增 RTTI 名与 E-0002 全表互证（Ghidra 侧抽取 vs 本测试 PE 解析）。
#[test]
fn new_raw_names_match_e0002_rtti_dump() {
    let _ = load();
    let names = std::fs::read_to_string(E0002_RTTI_NAMES)
        .unwrap_or_else(|e| panic!("读不到 {E0002_RTTI_NAMES}: {e}"));
    let check = |raw: &str| {
        assert!(
            names.lines().any(|l| l.trim() == raw),
            "{raw} 不在 E-0002 RTTI 全表"
        );
    };
    check(CDIALOG_BASE.raw_name);
    check(CFRAME_BASE.raw_name);
    for raw in CAGENT_BASE_CHAIN.iter() {
        check(raw);
    }
    for raw in NETCMD_BASE_CHAIN.iter() {
        check(raw);
    }
}

/// 结构形状静态断言（编译期契约的运行时抽查：表长与类型形状）。
#[test]
fn table_shapes() {
    assert_eq!(CDIALOG_WAR3_BINDS.len(), 8);
    assert_eq!(ASSEMBLY_SIBLING_NAME_SITES.len(), 18);
    assert_eq!(FAMILY_59.len(), 6);
    assert_eq!(CAGENT_VT_SLOTS.len(), 24);
    let _: [AssemblyBind; 8] = CDIALOG_WAR3_BINDS;
    let _: [IgStub; 10] = IG_CRT_STUBS;
    let _: [IgFactory; 10] = IG_FACTORIES;
    let _: [AgentSlot; 24] = CAGENT_VT_SLOTS;
    let _: [BaseVtRow; 2] = [CDIALOG_BASE, CFRAME_BASE];
    let _: [Family59Row; 6] = FAMILY_59;
    let _: [NetCmdCtor; 3] = NETCMD_CTORS;
}
