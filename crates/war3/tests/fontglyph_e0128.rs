//! E-0128 证据检查：字形栅格化消费链产品化 × 活档互证。
//!
//! 期望值取自 docs/evidence/e0128.md + evidence/summaries/e0128-font-glyph.txt
//! （44/44 PASS，双跑同哈希 807cab54…）：GDI32 25/IMM32 9 导入名单×IAT 槽、
//! thunk 双块 FF25 字节形、105 abs32 位=71 FF15+34 FF25 五带分布 21/50/9、
//! GDI 归含体 27 体双表互逆、IMM 30 调用位逐址 E8→thunk、vtable 槽位 10+6、
//! 字形带零 IAT 引用、字形轮廓/字库安装族 12 名零导入、DrawCaptions/truetype
//! 串锚。静态转录错位或证据基线漂移即红；语料缺失=红不跳过。

mod common;

use common::sha256;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use war3::font::{
    gdi_consumers_of, ABSENT_GLYPH_PIPELINE_IMPORTS, ATLAS_MATERIALIZE_FN, CAPTIONS_TEXT_ALIGN,
    CGXFONT_CREATE_FN, CGXFONT_KEY_LOAD_FN, CGXSTRING_POOL_FN, CHARSET_BY_ACP, CREATE_FONT_HEIGHT,
    CREATE_FONT_OUT_PRECISION, DRAW_CAPTIONS_FILE_OFF, FACE_LOAD_FN, FACE_LOAD_INNER_FN,
    FALLBACK_STOCK_OBJECT, GDI32_IMPORTS, GDI32_IMPORT_COUNT, GDI_CONSUMERS, GDI_SLOT_CONSUMERS,
    GDI_THUNK_BLOCK_VA, GLYPHBITMAPDATA_RTTI, GLYPH_BAND_HI, GLYPH_BAND_LO, GLYPH_CACHE_PAGES,
    GLYPH_CACHE_SLOT_FN, GLYPH_KERNING_FN, GLYPH_LOAD_FN, GLYPH_METRICS_SCALE, GLYPH_RUN_VERTEX_FN,
    GLYPH_WIDTH_FN, GLYPH_WIDTH_LOCALE_READER_VA, IMM32_IMPORTS, IMM32_IMPORT_COUNT,
    IMM_CALL_BODIES, IMM_THUNK_BLOCK_VA, IMM_VTABLE_SLOTS, OSGUI_BAND, OSGUI_BAND_REF_COUNT,
    OSGUI_VTABLE_BINDINGS, THUNK_STRIDE, TRUETYPE_STR_VA, W32_BAND, W32_BAND_REF_COUNT,
};
use war3::pe::{ImportName, PeImage};

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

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

fn read_u32_va(pe: &PeImage, va: u32) -> u32 {
    let rva = pe.va_to_rva(va).expect("VA 不在映像内");
    pe.read_u32(rva).expect("读 u32")
}

fn read_va(pe: &PeImage, va: u32, len: usize) -> Vec<u8> {
    let rva = pe.va_to_rva(va).expect("VA 不在映像内");
    pe.read(rva, len).expect("读字节").to_vec()
}

/// 全部 34 槽 VA（GDI 25 + IMM 9）。
fn all_slots() -> Vec<u32> {
    GDI32_IMPORTS
        .iter()
        .chain(IMM32_IMPORTS.iter())
        .map(|(_, va)| *va)
        .collect()
}

/// 活档 IMM thunk 块解名：thunk VA → IMM 导入名（由字节 FF25<槽> 反查，不预设序）。
fn imm_thunk_names(pe: &PeImage) -> HashMap<u32, &'static str> {
    let slot_to_name: HashMap<u32, &'static str> =
        IMM32_IMPORTS.iter().map(|(n, va)| (*va, *n)).collect();
    let mut out = HashMap::new();
    for i in 0..IMM32_IMPORT_COUNT {
        let thunk_va = IMM_THUNK_BLOCK_VA + (i as u32) * THUNK_STRIDE;
        let bytes = read_va(pe, thunk_va, 6);
        assert_eq!(&bytes[..2], &[0xff, 0x25], "IMM thunk {thunk_va:#x} 前缀");
        let slot = u32::from_le_bytes(bytes[2..6].try_into().unwrap());
        out.insert(
            thunk_va,
            *slot_to_name
                .get(&slot)
                .unwrap_or_else(|| panic!("IMM thunk 槽 {slot:#x} 不在导入表")),
        );
    }
    out
}

/// ① GDI32/IMM32 名单×槽 VA × 活档导入表逐对全等（名字集 + image_base+iat_rva）。
#[test]
fn import_tables_match_live() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE 解析");
    let imports = pe.import_directory().expect("导入目录");
    let find = |dll: &str| {
        imports
            .iter()
            .find(|d| d.dll.eq_ignore_ascii_case(dll))
            .unwrap_or_else(|| panic!("缺 {dll} 描述符"))
    };
    let tables: [(&str, &[(&str, u32)]); 2] =
        [("GDI32.dll", &GDI32_IMPORTS), ("IMM32.dll", &IMM32_IMPORTS)];
    for (dll, table) in tables {
        let desc = find(dll);
        assert_eq!(
            desc.symbols.len(),
            table.len(),
            "{dll} 名称导入数（E-0128 事实①②）"
        );
        for sym in &desc.symbols {
            let ImportName::Name(name) = sym.name else {
                panic!("{dll} 出现序号导入——与「名称导入恰 {}」矛盾", table.len());
            };
            let expect = table
                .iter()
                .find(|(n, _)| *n == name)
                .unwrap_or_else(|| panic!("{dll} 活档多出导入 {name}"));
            let slot_va = pe.image_base() + sym.iat_rva;
            assert_eq!(slot_va, expect.1, "{name} IAT 槽 VA");
        }
    }
}

/// 导入表切片类型（避免元组数组类型复杂度告警）。
type ImportTable = &'static [(&'static str, u32)];

/// ② thunk 双块逐字节 `FF 25 <槽>`（6B 步进）+ 槽集合==导入槽集合。
#[test]
fn thunk_blocks_bytes_and_slot_sets() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE 解析");
    let blocks: [(u32, usize, ImportTable); 2] = [
        (GDI_THUNK_BLOCK_VA, GDI32_IMPORT_COUNT, &GDI32_IMPORTS),
        (IMM_THUNK_BLOCK_VA, IMM32_IMPORT_COUNT, &IMM32_IMPORTS),
    ];
    for (block, count, table) in blocks {
        let import_slots: HashSet<u32> = table.iter().map(|(_, va)| *va).collect();
        let mut thunk_slots = HashSet::new();
        for i in 0..count {
            let va = block + i as u32 * THUNK_STRIDE;
            let bytes = read_va(&pe, va, 6);
            assert_eq!(&bytes[..2], &[0xff, 0x25], "thunk {va:#x} 前缀");
            let slot = u32::from_le_bytes(bytes[2..6].try_into().unwrap());
            assert!(
                import_slots.contains(&slot),
                "thunk {va:#x} 槽 {slot:#x} 不在导入表"
            );
            thunk_slots.insert(slot);
        }
        assert_eq!(thunk_slots, import_slots, "槽集合==导入槽集合");
    }
}

/// ③ 裸 abs32 普查（与探针同口径：步进 1 窗口扫 4 字节 LE==槽 VA）：
/// 105 位=34 FF25 thunk 位（恰为双 thunk 块）+71 代码位（63 `FF 15` 直呼+
/// 8 `8B /r` 寄存器装载——OsGui 带 SetTextColor/SetBkMode/DeleteObject；
/// e0128.md「全部 FF15 直呼」的小幅勘误，结论不动）；代码位全落 W32 带 21+
/// OsGui 带 50、两带之外（含字形带）零。
#[test]
fn iat_ref_census_105_and_bands() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE 解析");
    let text = pe.section(".text").expect(".text 段");
    let blob = pe
        .read(text.virtual_address, text.raw_size as usize)
        .expect("读 .text");
    let slots: HashSet<u32> = all_slots().into_iter().collect();
    let mut sites: Vec<(usize, u32)> = Vec::new();
    for (i, w) in blob.windows(4).enumerate() {
        let v = u32::from_le_bytes(w.try_into().unwrap());
        if slots.contains(&v) {
            sites.push((i, v));
        }
    }
    assert_eq!(sites.len(), 105, "abs32 位总数（E-0128 §0 普查口径）");

    let base = pe.image_base();
    let site_va = |off: usize| -> u32 { base + text.virtual_address + off as u32 };
    let gdi_block_end = GDI_THUNK_BLOCK_VA + GDI32_IMPORT_COUNT as u32 * THUNK_STRIDE;
    let imm_block_end = IMM_THUNK_BLOCK_VA + IMM32_IMPORT_COUNT as u32 * THUNK_STRIDE;
    let mut code_sites: Vec<u32> = Vec::new();
    for (off, _) in &sites {
        let va = site_va(*off);
        let in_gdi = va >= GDI_THUNK_BLOCK_VA && va < gdi_block_end;
        let in_imm = va >= IMM_THUNK_BLOCK_VA && va < imm_block_end;
        if in_gdi || in_imm {
            // thunk 块内的位：字节形必为 FF25（块内容②已核，这里核站点前缀）。
            assert_eq!(&blob[off - 2..*off], &[0xff, 0x25], "thunk 位 {va:#x}");
        } else {
            code_sites.push(va);
        }
    }
    assert_eq!(code_sites.len(), 71, "代码引用位（63 FF15+8 装载）");

    let in_band = |va: u32, band: (u32, u32)| va >= band.0 && va < band.1;
    let w32 = code_sites
        .iter()
        .filter(|va| in_band(**va, W32_BAND))
        .count();
    let osgui = code_sites
        .iter()
        .filter(|va| in_band(**va, OSGUI_BAND))
        .count();
    assert_eq!(w32, W32_BAND_REF_COUNT, "W32 窗带 21 位");
    assert_eq!(osgui, OSGUI_BAND_REF_COUNT, "OsGui 带 50 位");
    assert_eq!(w32 + osgui, 71, "代码位全部落入两带（带外零）");
    // 字形带零命中是「自有引擎」定案第 1 条互锁（带内全量口径另见④）。
    assert!(code_sites
        .iter()
        .all(|va| !in_band(*va, (GLYPH_BAND_LO, GLYPH_BAND_HI))));
}

/// ④ 字形带步进 1 窗口扫描：34 槽 VA 的 LE 序列在带内出现 0 次——比 FF 前缀
/// 更宽的口径（含 MOV-imm32 等任意形态），活档复核探针「无漏报」断言。
#[test]
fn glyph_band_zero_iat_references() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE 解析");
    let slots: HashSet<u32> = all_slots().into_iter().collect();
    let band_lo_rva = pe.va_to_rva(GLYPH_BAND_LO).expect("带下界在映像内");
    let band_hi_rva = pe.va_to_rva(GLYPH_BAND_HI).expect("带上界在映像内");
    let blob = pe
        .read(band_lo_rva, (band_hi_rva - band_lo_rva) as usize)
        .expect("读字形带");
    for (i, w) in blob.windows(4).enumerate() {
        let v = u32::from_le_bytes(w.try_into().unwrap());
        assert!(
            !slots.contains(&v),
            "字形带 +{i:#x}（VA {:#x}）出现槽 VA {v:#x}——自有引擎定案被破坏",
            GLYPH_BAND_LO + i as u32
        );
    }
}

/// ⑤ GDI 双表互逆（正表 27 体 fn→imports × 逆表 25 名→fns 独立转录）+每导入
/// ≥1 消费体（无死导入）+名字域封闭。
#[test]
fn gdi_tables_inverse_and_no_dead_imports() {
    let known: HashSet<&str> = GDI32_IMPORTS.iter().map(|(n, _)| *n).collect();
    assert_eq!(known.len(), GDI32_IMPORT_COUNT, "25 名无重复");
    // 正表 → name -> sorted fns
    let mut forward: HashMap<&str, Vec<u32>> = HashMap::new();
    for c in GDI_CONSUMERS.iter() {
        for name in c.imports {
            assert!(known.contains(name), "未知导入名 {name}");
            forward.entry(name).or_default().push(c.fn_va);
        }
    }
    let mut reverse: HashMap<&str, Vec<u32>> = HashMap::new();
    for (name, fns) in GDI_SLOT_CONSUMERS.iter() {
        assert!(known.contains(name), "逆表未知导入名 {name}");
        reverse.entry(name).or_default().extend(fns.iter().copied());
    }
    assert_eq!(reverse.len(), GDI32_IMPORT_COUNT, "逆表 25 名全量");
    for name in &known {
        let mut f = forward.get(name).cloned().unwrap_or_default();
        let mut r = reverse.get(name).cloned().unwrap_or_default();
        assert!(!f.is_empty(), "{name} 无消费体——死导入与 E-0128 矛盾");
        f.sort_unstable();
        r.sort_unstable();
        assert_eq!(f, r, "{name} 双表转录不一致");
    }
    // 关键锚（E-0128 定案行）：CreateFontA/TextOutW 全档唯一、SetDeviceGammaRamp 4 体。
    assert_eq!(gdi_consumers_of("CreateFontA"), Some(&[0x6f0e_8ee0][..]));
    assert_eq!(gdi_consumers_of("TextOutW"), Some(&[0x6f0e_8c70][..]));
    assert_eq!(
        gdi_consumers_of("SetDeviceGammaRamp").map(<[u32]>::len),
        Some(4)
    );
    assert_eq!(
        gdi_consumers_of("CreateDIBitmap").map(<[u32]>::len),
        Some(2)
    );
}

/// ⑥ vtable 槽位活档直读：IMM 十位（5 类 EditBox×槽 24/68）与 OsGui 六位
/// （5 类 COs*×6 绑定）的槽值==证据函数 VA。
#[test]
fn vtable_slots_match_live() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE 解析");
    for s in IMM_VTABLE_SLOTS.iter() {
        assert_eq!(
            read_u32_va(&pe, s.slot_va),
            s.fn_va,
            "{} 槽 {} @ {:#x}",
            s.class,
            s.slot,
            s.slot_va
        );
    }
    for b in OSGUI_VTABLE_BINDINGS.iter() {
        let slot_va = b.vtable_base + b.slot * 4;
        assert_eq!(
            read_u32_va(&pe, slot_va),
            b.fn_va,
            "{} 槽 {} @ {slot_va:#x}",
            b.class,
            b.slot
        );
    }
}

/// ⑦ IMM 30 调用位逐址：位上字节=E8、目标=IMM thunk 块内某 thunk、thunk 解名
/// ∈ 该体期望导入多重集；并按名合计（GetContext4/CompStr6/Release8/CandList4/
/// NotifyIME2/OpenStatus1/ConvStatus1/AssocCtx3/AssocCtxEx1）。
#[test]
fn imm_call_sites_target_thunks() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE 解析");
    let thunk_names = imm_thunk_names(&pe);
    let block_lo = IMM_THUNK_BLOCK_VA;
    let block_hi = IMM_THUNK_BLOCK_VA + IMM32_IMPORT_COUNT as u32 * THUNK_STRIDE;
    let mut total: HashMap<&'static str, u32> = HashMap::new();
    let mut site_count = 0usize;
    for body in IMM_CALL_BODIES.iter() {
        assert_eq!(
            body.imports.len(),
            body.sites.len(),
            "体 {:#x} 期望多重集与位计数一致",
            body.fn_va
        );
        let mut got: Vec<&'static str> = Vec::new();
        for &site in body.sites {
            let bytes = read_va(&pe, site, 5);
            assert_eq!(bytes[0], 0xe8, "位 {site:#x} 非 E8 call");
            let rel = i32::from_le_bytes(bytes[1..5].try_into().unwrap());
            let target = (site as i64 + 5 + rel as i64) as u32;
            assert!(
                target >= block_lo && target < block_hi,
                "位 {site:#x} 目标 {target:#x} 不在 IMM thunk 块"
            );
            let name = thunk_names[&target];
            got.push(name);
            *total.entry(name).or_default() += 1;
            site_count += 1;
        }
        let mut expect: Vec<&'static str> = body.imports.to_vec();
        got.sort_unstable();
        expect.sort_unstable();
        assert_eq!(got, expect, "体 {:#x} 目标多重集", body.fn_va);
    }
    assert_eq!(site_count, 30, "thunk 调用位总数（E-0128 事实②）");
    let want = [
        ("ImmGetContext", 4),
        ("ImmGetCompositionStringA", 6),
        ("ImmReleaseContext", 8),
        ("ImmGetCandidateListA", 4),
        ("ImmNotifyIME", 2),
        ("ImmGetOpenStatus", 1),
        ("ImmGetConversionStatus", 1),
        ("ImmAssociateContext", 3),
        ("ImmAssociateContextEx", 1),
    ];
    for (name, n) in want {
        assert_eq!(total.get(name), Some(&n), "{name} 调用位计数");
    }
}

/// ⑧ 串锚：`"DrawCaptions\n\0"`@file_off 9825704、`"truetype\0"`@VA
/// 0x6fa62ee4、且 .text 内 truetype 串 VA 的 abs32 引用=0（死串）。
#[test]
fn string_anchors() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE 解析");
    assert_eq!(
        &data[DRAW_CAPTIONS_FILE_OFF..DRAW_CAPTIONS_FILE_OFF + 14],
        b"DrawCaptions\n\0"
    );
    assert_eq!(read_va(&pe, TRUETYPE_STR_VA, 9), b"truetype\0");
    let text = pe.section(".text").expect(".text 段");
    let blob = pe
        .read(text.virtual_address, text.raw_size as usize)
        .expect("读 .text");
    let needle = TRUETYPE_STR_VA.to_le_bytes();
    assert!(
        !blob.windows(4).any(|w| w == needle),
        "truetype 串存在 .text abs32 引用——「死串」定案被破坏"
    );
}

/// ⑨ 字形轮廓/字库安装族 12 名零静态导入（全部描述符的具名符号域内不存在）。
#[test]
fn glyph_pipeline_imports_absent() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE 解析");
    let imports = pe.import_directory().expect("导入目录");
    for desc in &imports {
        for sym in &desc.symbols {
            if let ImportName::Name(name) = sym.name {
                assert!(
                    !ABSENT_GLYPH_PIPELINE_IMPORTS.contains(&name),
                    "{} 出现 {name}——字形管道不在静态导入面的定案被破坏",
                    desc.dll
                );
            }
        }
    }
}

/// ⑩ 关键体域：11 体（§157 九体+face 装载两体）全落 .text 且在字形带内；
/// GDI/IMM 消费体域自洽（正表体全落对应带）。另核纯常量面（charset 表/
/// CreateFontA 参数/atlas 字段/1÷64/页槽）。
#[test]
fn key_bodies_and_constant_domains() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE 解析");
    let text = pe.section(".text").expect(".text 段");
    let lo = pe.image_base() + text.virtual_address;
    let hi = lo + text.virtual_size.max(text.raw_size);
    let in_band = |va: u32, band: (u32, u32)| va >= band.0 && va < band.1;
    let band_bodies = [
        CGXFONT_CREATE_FN,
        CGXFONT_KEY_LOAD_FN,
        FACE_LOAD_FN,
        FACE_LOAD_INNER_FN,
        GLYPH_LOAD_FN,
        ATLAS_MATERIALIZE_FN,
        GLYPH_RUN_VERTEX_FN,
        GLYPH_WIDTH_FN,
        GLYPH_KERNING_FN,
        GLYPH_CACHE_SLOT_FN,
        CGXSTRING_POOL_FN,
    ];
    for va in band_bodies {
        assert!(va >= lo && va < hi, "体 {va:#x} 越出 .text");
        assert!(
            in_band(va, (GLYPH_BAND_LO, GLYPH_BAND_HI)),
            "体 {va:#x} 不在字形带"
        );
    }
    assert!(in_band(
        GLYPH_WIDTH_LOCALE_READER_VA,
        (GLYPH_WIDTH_FN, GLYPH_WIDTH_FN + 0x200)
    ));
    for c in GDI_CONSUMERS.iter() {
        let band = match c.band {
            war3::font::GdiBand::W32Window => W32_BAND,
            war3::font::GdiBand::OsGui => OSGUI_BAND,
        };
        assert!(
            in_band(c.fn_va, band),
            "体 {:#x} 不在其带 {band:?}",
            c.fn_va
        );
    }

    // 纯常量面（E-0128 事实① charset 表 + atlas/metrics/页槽）。
    let acps: HashSet<u32> = CHARSET_BY_ACP.iter().map(|(a, _)| *a).collect();
    assert_eq!(acps.len(), CHARSET_BY_ACP.len(), "ACP 键无重复");
    assert_eq!(
        war3::font::charset_for_acp(936),
        Some(0x88),
        "936→Big5 quirk"
    );
    assert_eq!(war3::font::charset_for_acp(950), Some(0x88));
    assert_eq!(war3::font::charset_for_acp(1252), Some(0));
    assert_eq!(
        war3::font::charset_for_acp(0x409),
        None,
        "表外走 stock 回退"
    );
    assert_eq!(FALLBACK_STOCK_OBJECT, 0x11);
    assert_eq!(
        (
            CREATE_FONT_HEIGHT,
            CREATE_FONT_OUT_PRECISION,
            CAPTIONS_TEXT_ALIGN
        ),
        (0x1e, 2, 6)
    );
    assert_eq!(GLYPH_METRICS_SCALE, 0.015_625_f32);
    assert_eq!(
        (GLYPH_CACHE_PAGES, war3::font::GLYPH_CACHE_PAGE_STRIDE),
        (8, 0x20)
    );
    assert_eq!(GLYPHBITMAPDATA_RTTI.len(), 3);
    for c in CHARSET_BY_ACP {
        assert!(c.1 <= 0xff, "charset 字节域");
    }
}
