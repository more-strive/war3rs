//! E-0159 请求带生产者链产品化测试。
//!
//! 断言面（逐项指认见 docs/evidence/e0159.md 事实①-⑤+未决①收口注记）：
//! - 活档字节门（Game.dll sha256 `e04d1716…` 哈希门）：生产体
//!   FUN_6f28b160 序言/关键立即数（0x214 分配、0x61/0x104 拷贝长、虚槽
//!   0x15c、+0x210 置位）、+0x10e lea 五位点、窥视体 +0x1F4 协议三锚、
//!   进度选择器三映射字节链、三源体序言指纹；
//! - 队列容器 RTTI 身份链（E-0159 未决①零桥收口）：CCampaignListBox/
//!   CCampaignListBoxData 双 vftable-4 链 + 基类数组 + 入队链槽 87→86 +
//!   CListBoxWar3Node 标签串 + 分配站；
//! - 语义模型：case2/case8 mode 分发（含 mode6 跳过与门 &3）、进度选择器
//!   三映射、GetOrAdd 掩码寻桶+LRU 头插+命中返已有、TRefCnt 借用协议。
//! 敏感/魔法串以 const 字节序数组构造；语料缺失/失真=红（诚实失败）。

mod common;

use std::path::Path;

use common::sha256;
use war3::assetreg;
use war3::glue::cases;
use war3::pe::PeImage;
use war3::rtti;

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn load() -> Vec<u8> {
    let path = Path::new(GAME_DLL);
    assert!(path.exists(), "缺基准目标 Game.dll");
    let data = std::fs::read(path).expect("Game.dll 读取失败");
    assert_eq!(
        hex(&sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll 哈希与登记不符"
    );
    data
}

fn read_bytes<'a>(image: &PeImage<'a>, va: u32, len: usize) -> &'a [u8] {
    let rva = image
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("VA {va:#x} 不在映射"));
    image
        .read(rva, len)
        .unwrap_or_else(|| panic!("VA {va:#x} 读不出 {len}B"))
}

fn read_u32(image: &PeImage<'_>, va: u32) -> u32 {
    let rva = image
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("VA {va:#x} 不在映射"));
    image
        .read_u32(rva)
        .unwrap_or_else(|| panic!("VA {va:#x} 读不出"))
}

fn cstr(image: &PeImage<'_>, va: usize, max: usize) -> String {
    let rva = image
        .va_to_rva(va as u32)
        .unwrap_or_else(|| panic!("VA {va:#x} 不在映射"));
    image.cstr(rva, max).expect("串读不出").to_string()
}

/// 解析 e8 rel32 调用目标。
fn call_target(image: &PeImage<'_>, site: u32) -> u32 {
    let b = read_bytes(image, site, 5);
    assert_eq!(b[0], 0xe8, "{site:#x} 非 call e8");
    let rel = i32::from_le_bytes([b[1], b[2], b[3], b[4]]);
    site.wrapping_add(5).wrapping_add(rel as u32)
}

// ---------------------------------------------------------------------------
// ① 生产体 FUN_6f28b160 活档字节锚（E-0159 事实③）
// ---------------------------------------------------------------------------

#[test]
fn producer_body_anchors() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    let p = assetreg::FN_TODO_PRODUCER;

    // 序言：push ebp; mov ebp,esp; push ebx,esi,edi（152B 体 @0x6f28b160..0x6f28b1f7）。
    assert_eq!(
        read_bytes(&image, p, 6),
        [0x55, 0x8b, 0xec, 0x53, 0x56, 0x57],
        "生产体序言"
    );
    // 源行号 0x10f（push 序：0 → 0x10f → 文件 → 0x214；Ordinal_401(0x214, 文件, 0x10f, 0)）。
    assert_eq!(
        read_bytes(&image, p + 8, 5),
        [0x68, 0x0f, 0x01, 0x00, 0x00],
        "push 0x10f"
    );
    assert_eq!(
        read_bytes(&image, p + 13, 5),
        [0x68, 0xe0, 0x90, 0x97, 0x6f],
        "push 源文件串 VA"
    );
    // 分配尺寸 0x214。
    assert_eq!(
        read_bytes(&image, p + 18, 5),
        [0x68, 0x14, 0x02, 0x00, 0x00],
        "push 0x214"
    );
    // 分配调用 → Ordinal_401 import 桩。
    assert_eq!(
        call_target(&image, p + 25),
        assetreg::FN_IMPORT_ALLOC_THUNK,
        "Ordinal_401 调用目标"
    );
    // 引用计数清零 [node+4]=0 与 vtable 立即数 CCampaignListBoxData::vftable。
    assert_eq!(
        read_bytes(&image, p + 36, 7),
        [0xc7, 0x47, 0x04, 0x00, 0x00, 0x00, 0x00],
        "mov dword [edi+4],0"
    );
    assert_eq!(
        read_bytes(&image, p + 43, 6),
        [0xc7, 0x07, 0xdc, 0x8d, 0x97, 0x6f],
        "mov dword [edi],0x6f978ddc"
    );
    // mode 拷贝 +0x48（mov eax,[esi+0x48]; mov [edi+0x48],eax）。
    assert_eq!(
        read_bytes(&image, p + 58, 6),
        [0x8b, 0x46, 0x48, 0x89, 0x47, 0x48],
        "mode 拷贝"
    );
    // 三段拷贝容量 0x61/0x61/0x104（两 push 0x61 + 一 push 0x104）。
    assert_eq!(read_bytes(&image, p + 56, 2), [0x6a, 0x61], "名1 cap");
    assert_eq!(read_bytes(&image, p + 77, 2), [0x6a, 0x61], "名2 cap");
    assert_eq!(
        read_bytes(&image, p + 98, 5),
        [0x68, 0x04, 0x01, 0x00, 0x00],
        "路径 cap 0x104"
    );
    // 三次 Ordinal_501 同桩。
    for off in [72u32, 93, 117] {
        assert_eq!(
            call_target(&image, p + off),
            assetreg::FN_IMPORT_STRCPY_THUNK,
            "Ordinal_501 调用目标 @+{off}"
        );
    }
    // import 桩字节（jmp [IAT]）。
    assert_eq!(
        read_bytes(&image, assetreg::FN_IMPORT_ALLOC_THUNK, 6),
        [0xff, 0x25, 0x78, 0xe6, 0x94, 0x6f],
        "Ordinal_401 桩"
    );
    assert_eq!(
        read_bytes(&image, assetreg::FN_IMPORT_STRCPY_THUNK, 6),
        [0xff, 0x25, 0x80, 0xe6, 0x94, 0x6f],
        "Ordinal_501 桩"
    );
    // 入队虚槽调用：mov eax,[ebx]; mov ecx,ebx; push -1; push edi; call [eax+0x15c]。
    assert_eq!(
        read_bytes(&image, p + 122, 13),
        [0x8b, 0x03, 0x8b, 0xcb, 0x6a, 0xff, 0x57, 0xff, 0x90, 0x5c, 0x01, 0x00, 0x00],
        "入队虚槽 0x15c 调用组"
    );
    // this+0x210 dword 置 1 + ret 4。
    assert_eq!(
        read_bytes(&image, p + 137, 10),
        [0xc7, 0x83, 0x10, 0x02, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00],
        "mov dword [ebx+0x210],1"
    );
    assert_eq!(read_bytes(&image, p + 149, 3), [0xc2, 0x04, 0x00], "ret 4");
    // 源文件串内容（活档）。
    let file_str = cstr(&image, assetreg::PRODUCER_FILE_STR_VA as usize, 120);
    assert!(file_str.ends_with("Glue/CCampaignListBox.cpp"), "源串尾段");
    assert!(file_str.contains("warcraft3-repository"));
}

// ---------------------------------------------------------------------------
// ② +0x10e 访问全集（E-0159 事实②：lea 五位点/3 函数、mov 双零）
// ---------------------------------------------------------------------------

#[test]
fn path_lea_universe() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");

    assert_eq!(assetreg::PATH_LEA_SITES.len(), 5, "lea 位点恰 5");
    for (va, modrm, func) in assetreg::PATH_LEA_SITES {
        let b = read_bytes(&image, va, 6);
        assert_eq!(b[0], 0x8d, "{va:#x} lea 操作码");
        assert_eq!(b[1], modrm, "{va:#x} ModRM");
        assert_eq!(&b[2..6], &assetreg::PATH_DISP32, "{va:#x} disp32 +0x10e");
        assert!(
            rtti::is_code(&image, func),
            "{va:#x} 所在函数 {func:#x} 在 .text"
        );
    }
    // 位点归属：生产体两处 / case8 一处 / case2 两处。
    let producer_sites = assetreg::PATH_LEA_SITES
        .iter()
        .filter(|(_, _, f)| *f == assetreg::FN_TODO_PRODUCER)
        .count();
    let case2_sites = assetreg::PATH_LEA_SITES
        .iter()
        .filter(|(_, _, f)| *f == assetreg::FN_REQUEST_EVENT_BODY)
        .count();
    assert_eq!(producer_sites, 2, "生产体两处");
    assert_eq!(case2_sites, 2, "case2 两处");
    let (_, _, case8_fn) = assetreg::PATH_LEA_SITES[2];
    assert_eq!(
        case8_fn,
        cases::DISPATCH_CAMPAIGN,
        "case8 位点=FUN_6f2d1770"
    );
    // mov 读/写形 disp32 双零命中（零桥扫描冻结值）。
    assert_eq!(assetreg::PATH_MOV_READ_SITES, 0, "读形零命中");
    assert_eq!(assetreg::PATH_MOV_WRITE_SITES, 0, "写形零命中");
}

// ---------------------------------------------------------------------------
// ③ 窥视体与进度选择器活档锚（E-0159 事实④）
// ---------------------------------------------------------------------------

#[test]
fn peek_and_selector_anchors() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");

    // FUN_6f291d50：SEH 序言 + *(this+0x1F4) 门 + *(container+8) 载荷 + node[1]++。
    let peek = assetreg::FN_QUEUE_PEEK;
    assert_eq!(
        read_bytes(&image, peek, 17),
        [
            0x55, 0x8b, 0xec, 0x6a, 0xff, 0x68, 0x69, 0xfb, 0x8c, 0x6f, 0x64, 0xa1, 0x00, 0x00,
            0x00, 0x00, 0x50
        ],
        "窥视体序言"
    );
    assert_eq!(
        read_bytes(&image, peek + 47, 6),
        [0x8b, 0xb1, 0xf4, 0x01, 0x00, 0x00],
        "mov esi,[ecx+0x1F4]"
    );
    assert_eq!(
        read_bytes(&image, peek + 57, 3),
        [0x8b, 0x76, 0x08],
        "mov esi,[esi+8]"
    );
    assert_eq!(
        read_bytes(&image, peek + 67, 3),
        [0xff, 0x46, 0x04],
        "inc dword [esi+4] 借用"
    );

    // FUN_6f2c09e0：字节门 DAT_6fbe5388 + (glue+0x3f0)+0x1f0 + {0,1,2}→{1,2,3} 字节链。
    let sel = assetreg::FN_PROGRESS_TIER;
    assert_eq!(
        read_bytes(&image, sel, 7),
        [0x80, 0x3d, 0x88, 0x53, 0xbe, 0x6f, 0x00],
        "cmp byte [0x6fbe5388],0"
    );
    assert_eq!(
        read_bytes(&image, sel + 35, 6),
        [0x8b, 0x81, 0xf0, 0x03, 0x00, 0x00],
        "mov eax,[ecx+0x3f0]"
    );
    assert_eq!(
        read_bytes(&image, sel + 47, 6),
        [0x8b, 0x80, 0xf0, 0x01, 0x00, 0x00],
        "mov eax,[eax+0x1f0]"
    );
    // 映射链：esi=1 缺省 → sub eax,0/jz(0→1)；dec/jz(1→2)；dec/jnz/lea esi,[eax+3](2→3)。
    assert_eq!(
        read_bytes(&image, sel + 42, 5),
        [0xbe, 0x01, 0x00, 0x00, 0x00],
        "mov esi,1"
    );
    assert_eq!(
        read_bytes(&image, sel + 53, 14),
        [0x83, 0xe8, 0x00, 0x74, 0x10, 0x48, 0x74, 0x08, 0x48, 0x75, 0x0a, 0x8d, 0x70, 0x03],
        "三映射比较链"
    );
    assert_eq!(
        read_bytes(&image, sel + 69, 5),
        [0xbe, 0x02, 0x00, 0x00, 0x00],
        "mov esi,2（中继）"
    );
    // 旗标全局可映射（.data 文件后备）。
    assert!(image.va_to_rva(assetreg::COMPLETED_FLAG_VA).is_some());
}

// ---------------------------------------------------------------------------
// ④ 队列容器 RTTI 身份链（E-0159 未决①零桥收口）
// ---------------------------------------------------------------------------

#[test]
fn queue_container_rtti_chain() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");

    // CCampaignListBox 主虚表：vftable-4 → COL → TD → 修饰名。
    let vt = assetreg::CCAMPAIGNLISTBOX_VTABLE_VA;
    let col_va = read_u32(&image, vt - 4);
    assert_eq!(col_va, assetreg::CCAMPAIGNLISTBOX_COL_VA, "主 COL 直读");
    let col = rtti::read_locator(&image, col_va).expect("主 COL 解析");
    assert_eq!(col.signature, 0);
    assert_eq!(col.offset, 0, "主 COL offset=0");
    assert_eq!(col.cd_offset, 0);
    assert_eq!(col.type_descriptor.va, assetreg::CCAMPAIGNLISTBOX_TD_VA);
    assert_eq!(col.type_descriptor.raw_name, ".?AVCCampaignListBox@@");
    assert_eq!(col.type_descriptor.class_name, Some("CCampaignListBox"));
    assert_eq!(
        assetreg::CCAMPAIGNLISTBOX_RTTI_STR_VA,
        assetreg::CCAMPAIGNLISTBOX_TD_VA + 8,
        "TD+8 内联名串自洽（MSVC TypeDescriptor 名字内联存储非指针）"
    );
    assert_eq!(
        read_bytes(&image, assetreg::CCAMPAIGNLISTBOX_TD_VA + 8, 4),
        [0x2e, 0x3f, 0x41, 0x56],
        "TD+8 内联前缀 .?AV"
    );

    // 基类数组（CHD：+8 numBases=9、+0xc 基类数组）。
    let chd = col.class_hierarchy_va;
    assert_eq!(read_u32(&image, chd + 8), 9, "numBases=9");
    let arr = read_u32(&image, chd + 0xc);
    for (i, (want_td, want_name)) in assetreg::CCAMPAIGNLISTBOX_PRIMARY_BASES.iter().enumerate() {
        let bcd = read_u32(&image, arr + 4 * i as u32);
        let td = read_u32(&image, bcd);
        assert_eq!(td, *want_td, "基类[{i}] TD");
        assert_eq!(read_u32(&image, bcd + 8), 0, "基类[{i}] mdisp=0（主链）");
        let name = cstr(&image, (td + 8) as usize, 64);
        assert_eq!(name, *want_name, "基类[{i}] 名");
    }
    // 第 9 基类=CLayoutFrame（mdisp=0xB4 副基）；副虚表定位器的完整对象名
    // 仍=CCampaignListBox（次级基子对象语义），offset=0xB4 与位移对合。
    let (sec_td, sec_mdisp, sec_col, sec_vt) = assetreg::CLAYOUTFRAME_SECONDARY_BASE;
    let bcd8 = read_u32(&image, arr + 4 * 8);
    assert_eq!(read_u32(&image, bcd8), sec_td, "CLayoutFrame TD");
    assert_eq!(read_u32(&image, bcd8 + 8), sec_mdisp, "CLayoutFrame mdisp");
    assert_eq!(
        cstr(&image, (sec_td + 8) as usize, 48),
        ".?AVCLayoutFrame@@",
        "CLayoutFrame 本名（TD+8 内联）"
    );
    assert_eq!(read_u32(&image, sec_vt - 4), sec_col, "副 vtable-4=副 COL");
    let sec = rtti::read_locator(&image, sec_col).expect("副 COL 解析");
    assert_eq!(sec.offset, sec_mdisp, "副 COL offset=mdisp");
    assert_eq!(
        sec.type_descriptor.raw_name, ".?AVCCampaignListBox@@",
        "副 COL 完整对象名=CCampaignListBox"
    );

    // 入队链：槽 87(+0x15c)=薄转发体 → 槽 86(+0x158)=真插入体。
    let fwd = read_u32(&image, vt + assetreg::PRODUCER_ENQUEUE_VT_OFF);
    assert_eq!(fwd, assetreg::ENQUEUE_FORWARD_VA, "槽87=转发体");
    let ins = read_u32(&image, vt + assetreg::ENQUEUE_INSERT_VT_OFF);
    assert_eq!(ins, assetreg::ENQUEUE_INSERT_VA, "槽86=插入体");
    assert!(rtti::is_code(&image, fwd) && rtti::is_code(&image, ins));
    assert_eq!(
        read_bytes(&image, fwd, 23),
        [
            0x55, 0x8b, 0xec, 0xff, 0x75, 0x0c, 0x8b, 0x01, 0x6a, 0x00, 0xff, 0x75, 0x08, 0xff,
            0x90, 0x58, 0x01, 0x00, 0x00, 0x5d, 0xc2, 0x08, 0x00
        ],
        "转发体全 23B（call [eax+0x158]; ret 8）"
    );

    // 真插入体：链节点标签=RTTI 名 + 两处分配调用 → Ordinal_401 桩。
    let tag = cstr(&image, assetreg::CLISTBOXWAR3NODE_TAG_STR_VA as usize, 48);
    assert_eq!(
        tag,
        assetreg::CLISTBOXWAR3NODE_TAG,
        "CListBoxWar3Node 标签串"
    );
    for (push_va, call_va) in assetreg::LINK_TAG_PUSH_SITES
        .iter()
        .zip(assetreg::LINK_ALLOC_CALL_SITES.iter())
    {
        assert_eq!(
            read_bytes(&image, *push_va, 8),
            [
                0x68,
                (assetreg::CLISTBOXWAR3NODE_TAG_STR_VA & 0xff) as u8,
                ((assetreg::CLISTBOXWAR3NODE_TAG_STR_VA >> 8) & 0xff) as u8,
                ((assetreg::CLISTBOXWAR3NODE_TAG_STR_VA >> 16) & 0xff) as u8,
                ((assetreg::CLISTBOXWAR3NODE_TAG_STR_VA >> 24) & 0xff) as u8,
                0x6a,
                assetreg::LINK_NODE_SIZE as u8,
                0xe8
            ],
            "标签 push + push 0x10 + call 序列 @{push_va:#x}"
        );
        assert_eq!(
            call_target(&image, *call_va),
            assetreg::FN_IMPORT_ALLOC_THUNK,
            "链节点分配 → Ordinal_401 @{call_va:#x}"
        );
    }
    // 链头锚 this+0x1E8 与载荷 TRefCnt 协议（借/还/归零虚析构）在插入体内。
    let ins_body = read_bytes(&image, assetreg::ENQUEUE_INSERT_VA, 420);
    let contains = |pat: &[u8]| ins_body.windows(pat.len()).any(|w| w == pat);
    assert!(
        contains(&[
            0x8d,
            0x97,
            assetreg::LIST_HEAD_FIELD as u8,
            0x01,
            0x00,
            0x00
        ]),
        "lea edx,[edi+0x1E8] 链头锚"
    );
    assert!(
        contains(&[
            0x8b,
            0x9f,
            assetreg::LIST_COUNT_FIELD as u8,
            0x01,
            0x00,
            0x00
        ]),
        "mov ebx,[edi+0x1EC] 计数边界"
    );
    assert!(contains(&[0xff, 0x43, 0x04]), "载荷引用 ++（link+8 载荷）");
    assert!(
        contains(&[0xff, 0x49, 0x04, 0x75, 0x04, 0x8b, 0x01, 0xff, 0x10]),
        "载荷引用 --==0 → vtable 槽0 虚析构"
    );

    // CCampaignListBoxData：vftable-4 链 + 三基类（含 TRefCnt 根基）。
    let nvt = assetreg::CCAMPAIGNLISTBOXDATA_VTABLE_VA;
    assert_eq!(
        read_u32(&image, nvt - 4),
        assetreg::CCAMPAIGNLISTBOXDATA_COL_VA,
        "节点 COL 直读"
    );
    let ncol = rtti::read_locator(&image, assetreg::CCAMPAIGNLISTBOXDATA_COL_VA).expect("节点 COL");
    assert_eq!(ncol.signature, 0);
    assert_eq!(ncol.offset, 0);
    assert_eq!(
        ncol.type_descriptor.va,
        assetreg::CCAMPAIGNLISTBOXDATA_TD_VA
    );
    assert_eq!(ncol.type_descriptor.raw_name, ".?AVCCampaignListBoxData@@");
    assert_eq!(
        read_u32(&image, ncol.class_hierarchy_va + 8),
        3,
        "节点 numBases=3"
    );
    let narr = read_u32(&image, ncol.class_hierarchy_va + 0xc);
    for (i, (want_td, want_name)) in assetreg::CCAMPAIGNLISTBOXDATA_BASES.iter().enumerate() {
        let td = read_u32(&image, read_u32(&image, narr + 4 * i as u32));
        assert_eq!(td, *want_td, "节点基类[{i}] TD");
        assert_eq!(cstr(&image, (td + 8) as usize, 64), *want_name);
    }
    // TRefCnt 根基串（0x6f2eae90 尾段定名的 RTTI 侧直证）。
    assert_eq!(
        cstr(&image, assetreg::TREFCNT_RTTI_STR_VA as usize, 32),
        ".?AVTRefCnt@@"
    );
    // 节点 vtable 立即数与生产体写入一致（互证）。
    assert_eq!(
        read_u32(&image, assetreg::FN_TODO_PRODUCER + 45),
        assetreg::CCAMPAIGNLISTBOXDATA_VTABLE_VA,
        "生产体 c7 07 立即数=节点 vtable"
    );
}

// ---------------------------------------------------------------------------
// ⑤ 三源体序言指纹（E-0159 事实③）
// ---------------------------------------------------------------------------

#[test]
fn three_source_anchors() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");

    // (源体 VA, SEH 作用域 handler 立即数, 栈帧尺寸) 三元组——各源体唯一指纹。
    let sources: [(u32, [u8; 5], [u8; 6]); 3] = [
        (
            assetreg::FN_SOURCE_CAMPAIGN_LIST,
            [0x68, 0x4b, 0x3a, 0x8d, 0x6f],
            [0x81, 0xec, 0x28, 0x02, 0x00, 0x00], // local_228（Ghidra 局部名互证）
        ),
        (
            assetreg::FN_SOURCE_CUSTOM_CAMPAIGN,
            [0x68, 0x96, 0x3a, 0x8d, 0x6f],
            [0x81, 0xec, 0x78, 0x09, 0x00, 0x00],
        ),
        (
            assetreg::FN_SOURCE_CAMPAIGN_CHAPTERS,
            [0x68, 0xcb, 0x3a, 0x8d, 0x6f],
            [0x81, 0xec, 0x30, 0x03, 0x00, 0x00], // local_32c
        ),
    ];
    for (va, seh, frame) in sources {
        assert_eq!(
            read_bytes(&image, va, 3),
            [0x55, 0x8b, 0xec],
            "{va:#x} 序言"
        );
        assert_eq!(
            read_bytes(&image, va + 5, 5),
            seh,
            "{va:#x} SEH handler 立即数"
        );
        assert_eq!(read_bytes(&image, va + 17, 6), frame, "{va:#x} 栈帧尺寸");
    }
    // 三源体均调用生产体（call e8 → FUN_6f28b160）。
    for va in [
        assetreg::FN_SOURCE_CAMPAIGN_LIST,
        assetreg::FN_SOURCE_CUSTOM_CAMPAIGN,
        assetreg::FN_SOURCE_CAMPAIGN_CHAPTERS,
    ] {
        let body = read_bytes(&image, va, 0x600);
        let mut hit = false;
        for i in 0..body.len().saturating_sub(4) {
            if body[i] == 0xe8 {
                let rel = i32::from_le_bytes([body[i + 1], body[i + 2], body[i + 3], body[i + 4]]);
                let target = va
                    .wrapping_add(i as u32)
                    .wrapping_add(5)
                    .wrapping_add(rel as u32);
                if target == assetreg::FN_TODO_PRODUCER {
                    hit = true;
                    break;
                }
            }
        }
        assert!(hit, "{va:#x} 前部应直呼 FUN_6f28b160");
    }
}

// ---------------------------------------------------------------------------
// ⑥ 消费者带与跨模块锚（E-0159 事实①④）
// ---------------------------------------------------------------------------

#[test]
fn consumer_and_cross_anchors() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");

    // 三站=消费者（E-0157 已表；E-0159 定案收口——caller 两址在 .text）。
    assert_eq!(
        assetreg::QUEUE_CONSUMERS,
        [0x6f2c_91f0, 0x6f2c_df10, 0x6f2c_df80]
    );
    assert!(rtti::is_code(&image, assetreg::CONSUMER_SETTER_CALLER));
    assert!(rtti::is_code(&image, assetreg::CONSUMER_FAMILY_CALLER));
    assert!(rtti::is_code(&image, assetreg::FN_RUN_TEXT_SETTER));
    assert!(rtti::is_code(&image, assetreg::FN_POPUP));
    for f in assetreg::CAMPAIGN_PROGRESS_FAMILY {
        assert!(rtti::is_code(&image, f), "战役族 {f:#x} 在 .text");
    }
    // 门常量（0x6f2cdf10 的 (param+0x10)==1 / 弹窗 0x200/种类 0xe）。
    assert_eq!(assetreg::CONSUMER_GATE_FIELD, 0x10);
    assert_eq!(assetreg::POPUP_BUF_SIZE, 0x200);
    assert_eq!(assetreg::POPUP_KIND_CINEMATIC_MSG, 0xe);

    // 进度选择器 callers 全集：0x6f2ce650 = glue::cases::FN_CAMPAIGN_MISSION_LOAD
    // （E-0123 战役装载 case 同体——跨模块互证）。
    assert_eq!(assetreg::PROGRESS_TIER_CALLERS.len(), 4);
    assert_eq!(
        assetreg::PROGRESS_TIER_CALLERS[0],
        cases::FN_CAMPAIGN_MISSION_LOAD
    );
    assert_eq!(cases::FN_CAMPAIGN_MISSION_LOAD, 0x6f2c_e650);
    // case8 位点=DISPATCH_CAMPAIGN、case2 位点=FN_REQUEST_EVENT_BODY（既有面）。
    assert_eq!(assetreg::PROGRESS_TIER_CALLERS[1], cases::DISPATCH_CAMPAIGN);
    assert_eq!(cases::DISPATCH_CAMPAIGN, 0x6f2d_1770);
    assert_eq!(assetreg::FN_REQUEST_EVENT_BODY, 0x6f2d_62a0);
    for f in assetreg::PROGRESS_TIER_CALLERS {
        assert!(rtti::is_code(&image, f), "选择器 caller {f:#x} 在 .text");
    }
    assert_eq!(assetreg::FN_PROGRESS_TIER, 0x6f2c_09e0);
    assert_eq!(assetreg::PROGRESS_HOST_FIELD, 0x3f0);
    assert_eq!(assetreg::PROGRESS_SUB_FIELD, 0x1f0);
    assert_eq!(assetreg::COMPLETED_FLAG_VA, 0x6fbe_5388);
    assert_eq!(assetreg::FN_COMPLETED_PROGRESS, 0x6f21_4890);

    // case2 解析门（E-0151 对合）与请求字段族。
    assert_eq!(assetreg::RESOLVE_GATE_HOST_FIELD, 0x3e0);
    assert_eq!(assetreg::RESOLVE_GATE_SUBFIELD, 0xb0);
    assert_eq!(assetreg::RESOLVE_GATE_MASK, 3);
    assert_eq!(assetreg::REQUEST_MODE_FIELD, 0x48);
    assert_eq!(assetreg::REQUEST_PATH_FIELD, 0x10e);
    assert_eq!(assetreg::QUEUE_FIELD, 0x1f4);
    assert_eq!(assetreg::PEEK_PAYLOAD_FIELD, 0x8);
    assert_eq!(assetreg::TREFCNT_REFCOUNT_FIELD, 0x4);
    assert_eq!(assetreg::TREFCNT_DTOR_VT_SLOT, 0);
    assert_eq!(assetreg::ORDINAL_FILE_CHECK, 289);

    // mode 枚举域恰 {0,1,3,4}（未决④命名口径）。
    assert_eq!(
        [
            assetreg::MODE_BROWSE,
            assetreg::MODE_CUSTOM_CAMPAIGN,
            assetreg::MODE_CINEMATIC,
            assetreg::MODE_CAMPAIGN_MAP
        ],
        [0, 1, 3, 4]
    );
}

// ---------------------------------------------------------------------------
// ⑦ GetOrAdd 五核成对表（E-0159 事实⑤）
// ---------------------------------------------------------------------------

#[test]
fn getoradd_pair_tables() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");

    let cores = assetreg::GET_OR_ADD_CORES;
    for (i, (core, stub)) in assetreg::CORE_REHASH_STUBS.iter().enumerate() {
        assert_eq!(*core, cores[i], "rehash 表核序一致");
        assert!(rtti::is_code(&image, *stub), "rehash 桩 {stub:#x} 在 .text");
    }
    for (i, (core, alloc)) in assetreg::CORE_BUCKET_ALLOCATORS.iter().enumerate() {
        assert_eq!(*core, cores[i], "分配器表核序一致");
        assert!(
            rtti::is_code(&image, *alloc),
            "桶项分配器 {alloc:#x} 在 .text"
        );
    }
    // 首尾对与 E-0151「grow/find 助手」逐址一致（同物异名正名注记）。
    for (core, grow) in &assetreg::CORE_GROW_HELPERS {
        assert!(
            assetreg::CORE_REHASH_STUBS
                .iter()
                .any(|(c, s)| c == core && s == grow),
            "grow 助手 {grow:#x} ∈ rehash 桩表"
        );
    }
    for (core, find) in &assetreg::CORE_FIND_HELPERS {
        assert!(
            assetreg::CORE_BUCKET_ALLOCATORS
                .iter()
                .any(|(c, a)| c == core && a == find),
            "find 助手 {find:#x} ∈ 桶项分配器表"
        );
    }
    // 核机制常量。
    assert_eq!(assetreg::CORE_UNINIT_MASK, u32::MAX);
    assert_eq!(assetreg::CORE_INSERT_CB_VT_OFF, 4);
    assert_eq!(assetreg::CORE_LRU_HEAD_FIELD, 0x8);
    assert_eq!(assetreg::HOST_MASK_FIELD, 0x24);
    assert_eq!(assetreg::BUCKET_STRIDE, 0xc);
}

// ---------------------------------------------------------------------------
// ⑧ 语义模型：case2/case8/进度选择器
// ---------------------------------------------------------------------------

#[test]
fn semantic_case2_case8_tier() {
    use assetreg::{case2_read, case8_read, progress_tier, Case2Action, Case8Action};

    // case2：mode6 空退；mode1 四分支（缺档/门 1·2·3/门 0）；mode 0/3/4 无登记分支。
    assert_eq!(
        case2_read(6, true, 0),
        Some(Case2Action::SkipMode6),
        "mode6 跳过（在档与否不影响）"
    );
    assert_eq!(case2_read(6, false, 3), Some(Case2Action::SkipMode6));
    assert_eq!(
        case2_read(1, false, 0),
        Some(Case2Action::PopupMissingFile),
        "在档检查失败 → 弹窗 0x200"
    );
    assert_eq!(
        case2_read(1, true, 0),
        Some(Case2Action::Install),
        "过门 &3==0 → 安装"
    );
    for gate in [1u32, 2, 3] {
        assert_eq!(
            case2_read(1, true, gate),
            Some(Case2Action::ResolveBlockedByGate),
            "门 &3={gate} 不安装"
        );
    }
    for mode in [0u32, 3, 4] {
        assert_eq!(case2_read(mode, true, 0), None, "mode{mode} 无登记分支");
    }

    // case8：mode1/3/4 三路分发；其余 None。
    assert_eq!(case8_read(1), Some(Case8Action::CampaignCatalog));
    assert_eq!(case8_read(3), Some(Case8Action::CinematicPrepare));
    assert_eq!(case8_read(4), Some(Case8Action::CinematicPlay));
    for mode in [0u32, 2, 6] {
        assert_eq!(case8_read(mode), None);
    }

    // 进度选择器三映射（域恰 {0,1,2}）。
    assert_eq!(progress_tier(0), Some(1));
    assert_eq!(progress_tier(1), Some(2));
    assert_eq!(progress_tier(2), Some(3));
    assert_eq!(progress_tier(3), None, "域外未证");
}

// ---------------------------------------------------------------------------
// ⑨ 语义模型：TRefCnt 借用协议
// ---------------------------------------------------------------------------

#[test]
fn semantic_trefcnt_borrow() {
    let mut n = assetreg::TRefCntBorrow::new();
    assert_eq!(n.refcount(), 0, "生产体 [node+4]=0");
    assert_eq!(n.dtor_calls(), 0);

    // 窥视体形：单借单还 → 归零虚析构恰一次。
    n.borrow();
    assert_eq!(n.refcount(), 1);
    assert!(n.release(), "1→0 触发虚析构");
    assert_eq!(n.dtor_calls(), 1);

    // 双借两还：第一次不触发，第二次触发。
    n.borrow();
    n.borrow();
    assert_eq!(n.refcount(), 2);
    assert!(!n.release(), "2→1 不触发");
    assert!(n.release(), "1→0 触发");
    assert_eq!(n.dtor_calls(), 2);

    // 从 0 再减（x86 回绕 ≠0）：不触发——忠实编译形判据。
    assert!(!n.release());
    assert_eq!(n.dtor_calls(), 2, "回绕不重复析构");
    assert_eq!(n.refcount(), u32::MAX);
}

// ---------------------------------------------------------------------------
// ⑩ 语义模型：GetOrAdd 掩码寻桶 + LRU 头插 + 命中返已有
// ---------------------------------------------------------------------------

#[test]
fn semantic_getoradd_model() {
    let mut m = assetreg::GetOrAddModel::uninit(8);
    assert_eq!(m.mask(), u32::MAX, "未初始化掩码 this[9]==-1");

    // 首次访问触发惰性 rehash（容量策略未证——8 桶/掩码 7 为测试侧给定）。
    let (v, created) = m.get_or_add(0x1234_5678, 10, 100);
    assert_eq!((v, created), (100, true));
    assert_eq!(m.mask(), 7, "rehash 后掩码=桶数-1");

    // 命中返已有：值不变、不新插、LRU 不动。
    let (v2, created2) = m.get_or_add(0x1234_5678, 10, 999);
    assert_eq!((v2, created2), (100, false), "命中返已有");
    assert_eq!(m.lru_head_order(), &[10], "命中不惊动 LRU");

    // 掩码寻桶：hash&mask 同桶的异键仍各自入桶（0xc 桶项建模）。
    let (v3, c3) = m.get_or_add(0x1234_5678 & 7, 20, 200); // 与 10 同桶（hash 低 3 位同）
    assert_eq!((v3, c3), (200, true));
    let (v4, c4) = m.get_or_add(0x1234_5678, 20, 201);
    assert_eq!((v4, c4), (200, false), "同键命中（值 200 不被 201 覆盖）");

    // 新项 LRU 双向链头插：插入序 10,20,30 → 头序 [30,20,10]。
    m.get_or_add(3, 30, 300);
    assert_eq!(m.lru_head_order(), &[30, 20, 10], "头插序");
}

// ---------------------------------------------------------------------------
// ⑪ 敏感/魔法串 const 字节序构造（防换位/防静默改写）
// ---------------------------------------------------------------------------

/// "Header\0"
const HEADER_KEY: [u8; 7] = [0x48, 0x65, 0x61, 0x64, 0x65, 0x72, 0x00];
/// "Name\0"
const NAME_KEY: [u8; 5] = [0x4e, 0x61, 0x6d, 0x65, 0x00];
/// "CampaignList\0"
const CAMPAIGNLIST_SECTION: [u8; 13] = [
    0x43, 0x61, 0x6d, 0x70, 0x61, 0x69, 0x67, 0x6e, 0x4c, 0x69, 0x73, 0x74, 0x00,
];
/// "IntroCinematic\0"
const INTRO_KEY: [u8; 15] = [
    0x49, 0x6e, 0x74, 0x72, 0x6f, 0x43, 0x69, 0x6e, 0x65, 0x6d, 0x61, 0x74, 0x69, 0x63, 0x00,
];
/// "OpenCinematic\0"
const OPEN_KEY: [u8; 14] = [
    0x4f, 0x70, 0x65, 0x6e, 0x43, 0x69, 0x6e, 0x65, 0x6d, 0x61, 0x74, 0x69, 0x63, 0x00,
];
/// ".?AUCListBoxWar3Node@@\0"
const WAR3NODE_TAG: [u8; 23] = [
    0x2e, 0x3f, 0x41, 0x55, 0x43, 0x4c, 0x69, 0x73, 0x74, 0x42, 0x6f, 0x78, 0x57, 0x61, 0x72, 0x33,
    0x4e, 0x6f, 0x64, 0x65, 0x40, 0x40, 0x00,
];

#[test]
fn sensitive_strings_const_bytes() {
    let data = load();
    let image = PeImage::parse(&data).expect("PE 头解析失败");

    // 常量面与字节序构造逐位相等。
    fn tail(s: &str) -> Vec<u8> {
        let mut v = s.as_bytes().to_vec();
        v.push(0);
        v
    }
    assert_eq!(
        HEADER_KEY.as_slice(),
        tail(assetreg::CAMPAIGNLIST_NAME1_KEY)
    );
    assert_eq!(NAME_KEY.as_slice(), tail(assetreg::CAMPAIGNLIST_NAME2_KEY));
    assert_eq!(
        CAMPAIGNLIST_SECTION.as_slice(),
        tail(assetreg::CAMPAIGNLIST_SECTION)
    );
    assert_eq!(
        INTRO_KEY.as_slice(),
        tail(assetreg::CHAPTER_SECTION_KEYS[0])
    );
    assert_eq!(OPEN_KEY.as_slice(), tail(assetreg::CHAPTER_SECTION_KEYS[1]));
    assert_eq!(
        WAR3NODE_TAG.as_slice(),
        tail(assetreg::CLISTBOXWAR3NODE_TAG)
    );

    // 名2键内联串活档直读（DAT_6f97bb24=内联串非指针）。
    assert_eq!(
        read_bytes(&image, assetreg::CAMPAIGNLIST_NAME2_KEY_VA, 5),
        NAME_KEY.as_slice(),
        "DAT_6f97bb24 内联 \"Name\\0\""
    );
    // 标签串活档直读。
    assert_eq!(
        read_bytes(
            &image,
            assetreg::CLISTBOXWAR3NODE_TAG_STR_VA,
            WAR3NODE_TAG.len()
        ),
        WAR3NODE_TAG.as_slice(),
        "CListBoxWar3Node 标签串逐字节"
    );

    // 三源体常量对合。
    assert_eq!(assetreg::FN_SOURCE_CAMPAIGN_LIST, 0x6f2e_ac70);
    assert_eq!(assetreg::FN_SOURCE_CUSTOM_CAMPAIGN, 0x6f2e_ae90);
    assert_eq!(assetreg::FN_SOURCE_CAMPAIGN_CHAPTERS, 0x6f2e_b500);
    assert_eq!(assetreg::CUSTOM_CAMPAIGN_RECORD_STRIDE, 0x1cc);
    assert_eq!(
        assetreg::CUSTOM_CAMPAIGN_RECORD_FIELDS,
        [(0x04, 0x61), (0x65, 0x61), (0x0c6, 0x104)]
    );
    assert_eq!(assetreg::CUSTOM_CAMPAIGN_RECORD_GATE_BIT, 1);
}
