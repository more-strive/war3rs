//! E-0150 证据检查：字体栅格化器本体产品化 × 活档互证。
//!
//! 期望值取自 docs/evidence/e0150.md + evidence/summaries/e0150-raster-origin.txt
//! （41/41 PASS，双跑同哈希 cd112173）：FreeType 2 静态链接六锚（FT_ENCODING_
//! UNICODE 立即数/charmap 选择原语/服务串四锚/错误码形状/truetype=TT 驱动名/
//! 表标签反证）、FACEDATA RTTI 三件套+3 槽 vtable、face 装载链体域与 caller 位、
//! 字形缓存容器族体域、E-0096 收敛面。**敏感串常量一律独立字节序数组构造**
//! （工具链换位污染纪律——e0150.md 转写污染注记实案），与 `war3::font` 常量、
//! 活档三方互证，任一侧转写错位即红。语料缺失=红不跳过。

mod common;

use common::sha256;
use std::path::Path;
use war3::font::{
    ATLAS_PLACE_FN, ATLAS_UPLOAD_FN, FACEDATA_COL, FACEDATA_CTOR_FN, FACEDATA_TD, FACEDATA_VTABLE,
    FACEDATA_VT_SLOTS, FACE_BUCKET_INIT_FN, FACE_CACHE_LOOKUP_FN, FACE_LOAD_FN,
    FACE_METRIC_INIT_CALLERS, FACE_METRIC_INIT_FN, FACE_NAME_REGISTER_FN, FACE_REGISTRY_ADDR,
    FONTS_DEAD_STR_VAS, FONT_REGISTRY_FILL_FN, FONT_REGISTRY_FILL_SITES, FT_ENCODING_UNICODE,
    FT_READ_WRAPPER_FN, FT_SELECT_CHARMAP_FN, FT_SERVICE_STR_VA, FT_UNICODE_IMM_SITE,
    GLYPHBITMAPDATA_INIT_ONE_OFF, GLYPHBITMAPDATA_SIZE_OVERHEAD, GLYPH_CACHE_BUCKETS,
    GLYPH_CACHE_BUCKET_INIT_FN, GLYPH_CACHE_BUCKET_STRIDE, GLYPH_CACHE_GROW_FN,
    GLYPH_CACHE_INSERT_FN, GLYPH_CACHE_LOOKUP_FN, GLYPH_CACHE_LRU_LIMIT, GLYPH_LOAD_ORCHESTRATE_FN,
    HFACE_POOL_ID, HFACE_POOL_STR_VA, OS_FONTS_FALLBACK_DEAD_FN, POOL_LOOKUP_FN, POOL_REGISTER_FN,
    STPL_INSERT_FN, TRUETYPE_DRIVER_NAME_REF, TRUETYPE_DRIVER_STR_VA,
};
use war3::pe::PeImage;

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

// --- 独立字节序 needle（不经字面量转写，防换位污染——与 war3::font 常量、
// --- 活档三方互证） ---
const N_SFNT: &[u8] = b"sfnt\0";
const N_PSNAMES: &[u8] = &[0x70, 0x73, 0x6E, 0x61, 0x6D, 0x65, 0x73, 0x00];
const N_GET_SFNT: &[u8] = &[0x67, 0x65, 0x74, 0x5F, 0x73, 0x66, 0x6E, 0x74, 0x00];
const N_GLYPH_NAME: &[u8] = b"gly\x70\x68\x5F\x6E\x61\x6D\x65\x00";
const N_TRUETYPE: &[u8] = &[0x74, 0x72, 0x75, 0x65, 0x74, 0x79, 0x70, 0x65, 0x00];
const N_HFACE: &[u8] = &[0x48, 0x46, 0x41, 0x43, 0x45, 0x00];
// "IGxuFontGlyph.cpp\0"（真身 49 47 78 75 …——换位污染实案串，字节序钉死）
const N_IGXU: &[u8] = &[
    0x49, 0x47, 0x78, 0x75, 0x46, 0x6F, 0x6E, 0x74, 0x47, 0x6C, 0x79, 0x70, 0x68, 0x2E, 0x63, 0x70,
    0x70, 0x00,
];
const N_FACEDATA_TD: &[u8] = b".?AUFACEDATA@@\0";
/// 12 个 TrueType 表标签（自研解析器反证面）。
const TTF_TAGS: [&[u8]; 12] = [
    b"head", b"hhea", b"maxp", b"glyf", b"loca", b"cmap", b"hmtx", b"cvt ", b"fpgm", b"OS/2",
    b"prep", b"name",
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

fn read_va(pe: &PeImage, va: u32, len: usize) -> Vec<u8> {
    let rva = pe.va_to_rva(va).expect("VA 不在映像内");
    pe.read(rva, len).expect("读字节").to_vec()
}

fn read_u32_va(pe: &PeImage, va: u32) -> u32 {
    let rva = pe.va_to_rva(va).expect("VA 不在映像内");
    pe.read_u32(rva).expect("读 u32")
}

/// ① FreeType 2 身份锚：服务串四锚（needle×常量名×活档三方互证）+
/// FT_ENCODING_UNICODE 立即数字节 + 12 表标签 .text 反证。
#[test]
fn freetype_identity_anchors() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE 解析");
    let needles: [(&str, &[u8]); 4] = [
        ("sfnt", N_SFNT),
        ("psnames", N_PSNAMES),
        ("get_sfnt", N_GET_SFNT),
        ("glyph_name", N_GLYPH_NAME),
    ];
    for (i, (name, needle)) in needles.iter().enumerate() {
        let (const_name, va, band_ref) = FT_SERVICE_STR_VA[i];
        assert_eq!(const_name, *name, "服务串名序（转写错位即红）");
        let live = read_va(&pe, va, needle.len());
        assert_eq!(&live, needle, "{name}@{va:#x} 活档内容");
        if band_ref != 0 {
            // 带内引用位：0x6f7c 引擎带内该位邻域应含指向串 VA 的 4 字节
            //（服务描述符 {串指针, 数据} 的数据引用形态）。
            let around = read_va(&pe, band_ref.saturating_sub(0x24), 0x48);
            let va_le = va.to_le_bytes();
            assert!(
                around.windows(4).any(|w| w == va_le),
                "{name} 引用位 {band_ref:#x} 邻域应指向串 {va:#x}"
            );
        }
    }
    // FT_ENCODING_UNICODE 立即数：MOV EDX, imm32 = BA 63 69 6E 75
    let site = read_va(&pe, FT_UNICODE_IMM_SITE, 5);
    assert_eq!(
        site,
        [0xBA, 0x63, 0x69, 0x6E, 0x75],
        "FT_MAKE_TAG('u','n','i','c') 立即数位点"
    );
    assert_eq!(FT_ENCODING_UNICODE, 0x756E_6963);
    assert_eq!(
        war3::font::FT_ERR_INVALID_ARGUMENT,
        6,
        "FT_Err_Invalid_Argument 形状"
    );
    // 12 表标签 .text 零命中（自研解析器反证）
    let text = pe.section(".text").expect(".text 段");
    let blob = pe
        .read(text.virtual_address, text.raw_size as usize)
        .expect("读 .text");
    for tag in TTF_TAGS {
        assert!(
            !blob.windows(tag.len()).any(|w| w == tag),
            "TrueType 表标签 {:?} 不应出现在 .text（自研解析器反证）",
            tag
        );
    }
}

/// ② truetype=TT 驱动名：串内容+数据引用恰 1+.text 零引用。
#[test]
fn truetype_driver_name() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE 解析");
    assert_eq!(read_va(&pe, TRUETYPE_DRIVER_STR_VA, 9), N_TRUETYPE);
    assert_eq!(
        read_u32_va(&pe, TRUETYPE_DRIVER_NAME_REF),
        TRUETYPE_DRIVER_STR_VA,
        "驱动类名数据引用位指向串（FT_Module_Class.name 形态）"
    );
    let text = pe.section(".text").expect(".text 段");
    let blob = pe
        .read(text.virtual_address, text.raw_size as usize)
        .expect("读 .text");
    let needle = TRUETYPE_DRIVER_STR_VA.to_le_bytes();
    assert!(
        !blob.windows(4).any(|w| w == needle),
        "truetype 串 .text abs32 零引用（E-0128 未决⑤收口口径）"
    );
}

/// ③ FACEDATA wrapper：RTTI 三件套+3 槽 vtable+ctor 字节+HFACE/IGxu 邻串
/// （换位污染实案串按字节序 needle）。
#[test]
fn facedata_rtti_and_pool() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE 解析");
    assert_eq!(
        read_u32_va(&pe, FACEDATA_VTABLE - 4),
        FACEDATA_COL,
        "vt-4=COL"
    );
    assert_eq!(read_u32_va(&pe, FACEDATA_COL + 0xC), FACEDATA_TD, "COL→TD");
    let td_name = read_va(&pe, FACEDATA_TD + 8, N_FACEDATA_TD.len());
    assert_eq!(&td_name, N_FACEDATA_TD, "TD 类名");
    for (i, want) in FACEDATA_VT_SLOTS.iter().enumerate() {
        assert_eq!(
            read_u32_va(&pe, FACEDATA_VTABLE + i as u32 * 4),
            *want,
            "槽{i}"
        );
    }
    // 槽 3=非代码（vtable 实 3 槽）
    let slot3 = read_u32_va(&pe, FACEDATA_VTABLE + 0xC);
    assert!(
        slot3 > 0x6F90_0000 && slot3 < 0x7000_0000,
        "槽3 为 .rdata 指针"
    );
    // ctor：mov [ecx], vtable（C7 01 EC D6 95 6F）
    let ctor = read_va(&pe, FACEDATA_CTOR_FN + 0x2C, 6);
    let mut want = vec![0xC7, 0x01];
    want.extend_from_slice(&FACEDATA_VTABLE.to_le_bytes());
    assert_eq!(ctor, want, "ctor 写 vtable");
    assert_eq!(read_va(&pe, HFACE_POOL_STR_VA, 6), N_HFACE, "池名串 HFACE");
    assert_eq!(HFACE_POOL_ID, 0x2C);
    // vtable 后邻：HFACE 串（+0x20）与 IGxuFontGlyph.cpp 串（+0x28）——真身字节序
    assert_eq!(read_va(&pe, FACEDATA_VTABLE + 0x20, 6), N_HFACE);
    let igxu = read_va(&pe, FACEDATA_VTABLE + 0x28, N_IGXU.len());
    assert_eq!(&igxu, N_IGXU, "IGxuFontGlyph.cpp（49 47 78 75 真身序）");
}

/// ④ face 装载链体域+face-init caller 位 E8 目标复核+注册表/池带。
#[test]
fn face_chain_domains_and_callers() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE 解析");
    let in_text = |va: u32| {
        let t = pe.section(".text").expect(".text 段");
        let lo = pe.image_base() + t.virtual_address;
        let hi = lo + t.virtual_size.max(t.raw_size);
        va >= lo && va < hi
    };
    let chain = [
        FACE_LOAD_FN,
        FACEDATA_CTOR_FN,
        FACE_NAME_REGISTER_FN,
        STPL_INSERT_FN,
        FACE_CACHE_LOOKUP_FN,
        FACE_METRIC_INIT_FN,
        FACE_BUCKET_INIT_FN,
        ATLAS_PLACE_FN,
        ATLAS_UPLOAD_FN,
    ];
    for va in chain {
        assert!(in_text(va), "装载链体 {va:#x} 在 .text");
        assert!(
            (0x6F0E_1000..0x6F0E_3000).contains(&va),
            "体 {va:#x} 在 face 带"
        );
    }
    for (pool_fn, lo, hi) in [
        (POOL_REGISTER_FN, 0x6F04_F000, 0x6F05_0000),
        (POOL_LOOKUP_FN, 0x6F04_F000, 0x6F05_0000),
    ] {
        assert!(
            in_text(pool_fn) && pool_fn >= lo && pool_fn < hi,
            "池对 {pool_fn:#x}"
        );
    }
    let cache = [
        GLYPH_CACHE_INSERT_FN,
        GLYPH_CACHE_BUCKET_INIT_FN,
        GLYPH_CACHE_LOOKUP_FN,
        GLYPH_CACHE_GROW_FN,
        GLYPH_LOAD_ORCHESTRATE_FN,
    ];
    for va in cache {
        assert!(in_text(va), "缓存族体 {va:#x} 在 .text");
        assert!(
            (0x6F0D_9000..0x6F0E_0000).contains(&va),
            "体 {va:#x} 在字形带"
        );
    }
    assert_eq!(FACE_REGISTRY_ADDR, 0x6FBC_53F8);
    // caller 位：E8 rel32 目标 == FACE_METRIC_INIT_FN
    for site in FACE_METRIC_INIT_CALLERS {
        let bytes = read_va(&pe, site, 5);
        assert_eq!(bytes[0], 0xE8, "caller 位 {site:#x} 为 E8 call");
        let rel = i32::from_le_bytes(bytes[1..5].try_into().unwrap());
        assert_eq!(
            (site as i64 + 5 + rel as i64) as u32,
            FACE_METRIC_INIT_FN,
            "caller {site:#x} 目标=度量初始化体"
        );
    }
}

/// ⑤ E-0096 收敛面：填充侧 E8 双址+OS 回退/Fonts 三串零引用。
#[test]
fn registry_fill_convergence() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE 解析");
    let text = pe.section(".text").expect(".text 段");
    let blob = pe
        .read(text.virtual_address, text.raw_size as usize)
        .expect("读 .text");
    let base = pe.image_base() + text.virtual_address;
    let mut sites: Vec<u32> = Vec::new();
    for (i, w) in blob.windows(5).enumerate() {
        if w[0] == 0xE8 {
            let rel = i32::from_le_bytes(w[1..5].try_into().unwrap());
            if (base + i as u32 + 5).wrapping_add(rel as u32) == FONT_REGISTRY_FILL_FN {
                sites.push(base + i as u32);
            }
        }
    }
    assert_eq!(sites, FONT_REGISTRY_FILL_SITES, "填充侧调用位恰 2 自域");
    let mut os_refs = 0;
    for (i, w) in blob.windows(5).enumerate() {
        if w[0] == 0xE8 {
            let rel = i32::from_le_bytes(w[1..5].try_into().unwrap());
            if (base + i as u32 + 5).wrapping_add(rel as u32) == OS_FONTS_FALLBACK_DEAD_FN {
                os_refs += 1;
            }
        }
    }
    assert_eq!(os_refs, 0, "OS fonts 回退体零调用（死代码）");
    for sv in FONTS_DEAD_STR_VAS {
        let needle = sv.to_le_bytes();
        assert!(
            !blob.windows(4).any(|w| w == needle),
            "Fonts 串 {sv:#x} .text 零引用"
        );
    }
}

/// ⑥ 常量域自洽（容器族参数+FT 原语域）。
#[test]
fn container_constants() {
    assert!((0x6F7C_0000..0x6F7C_8000).contains(&FT_SELECT_CHARMAP_FN));
    assert!((0x6F7C_0000..0x6F7C_8000).contains(&FT_READ_WRAPPER_FN));
    assert_eq!(
        (
            GLYPH_CACHE_BUCKETS,
            GLYPH_CACHE_BUCKET_STRIDE,
            GLYPH_CACHE_LRU_LIMIT
        ),
        (4, 0xC, 13)
    );
    assert_eq!(
        (GLYPHBITMAPDATA_SIZE_OVERHEAD, GLYPHBITMAPDATA_INIT_ONE_OFF),
        (0x5C, 0x24)
    );
}
