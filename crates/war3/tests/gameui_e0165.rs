//! E-0165 对局内 UI 名→工厂注册表 + E-0177 CGameUI 身份活档锚测试（消费写码刀，零桥）。
//!
//! 断言面（docs/evidence/e0165.md 表⑤⑥ / e0177.md 事实① + summaries/e0165-splash-static.txt）：
//! - 39 项注册表逐项对合（名串 + 工厂 VA，表头 `0x6fb69720`，stride 0xc）；
//! - ctor `FUN_6f349fa0` 体内两处表引用点（`0x6f34a2f6` 表头 / `0x6f34a315` tbl+0xf0）
//!   的 imm32 直锚；
//! - 单例全局 `DAT_6fbe6350` 落在 `.data` 且映像初值零（CRT/ctor 前未初始化）；
//! - RTTI 名串 `.?AVCGameUI@@` 在档存在（运行期身份判据的静态侧对应）。

mod common;

use std::path::Path;

use common::sha256;
use war3::glue::gameui::{self, targets, UiFactory, UI_FACTORY_TABLE};
use war3::pe::PeImage;

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn read_va(pe: &PeImage, va: u32, len: usize) -> Vec<u8> {
    let rva = pe.va_to_rva(va).expect("va mapped");
    pe.read(rva, len).expect("rva readable").to_vec()
}

fn u32le(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes(b[off..off + 4].try_into().unwrap())
}

fn load_image() -> (PeImage<'static>, &'static [u8]) {
    let bytes = std::fs::read(Path::new(GAME_DLL)).expect("Game.dll readable");
    let digest = sha256(&bytes);
    let hex_digest: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(hex_digest, GAME_DLL_SHA256, "Game.dll 哈希门");
    let leaked: &'static [u8] = Box::leak(bytes.into_boxed_slice());
    let image = PeImage::parse(leaked).expect("PE parse");
    (image, leaked)
}

/// 从 PE 读注册表第 `i` 项（名串 + 工厂 VA），与落码常量表互证。
fn registry_entry(pe: &PeImage, i: usize) -> (String, u32) {
    let base_va = targets::UI_FACTORY_TABLE_VA + (i as u32) * targets::UI_FACTORY_STRIDE;
    let rva = pe.va_to_rva(base_va).expect("registry entry mapped");
    let raw = pe.read(rva, 0xc).expect("registry entry readable");
    let name_va = u32le(raw, 0);
    let factory_va = u32le(raw, 4);
    let name_rva = pe.va_to_rva(name_va).expect("name va mapped");
    let name = pe.cstr(name_rva, 64).expect("name readable").to_string();
    (name, factory_va)
}

#[test]
fn ui_factory_table_matches_live_binary() {
    let (pe, _) = load_image();
    assert_eq!(UI_FACTORY_TABLE.len(), targets::UI_FACTORY_COUNT);
    for (i, entry) in UI_FACTORY_TABLE.iter().enumerate() {
        let (name, factory_va) = registry_entry(&pe, i);
        assert_eq!(
            name, entry.name,
            "注册表第 [{i}] 项名串不符（落码 {:?} / 活档 {:?}）",
            entry.name, name
        );
        assert_eq!(
            factory_va, entry.factory_va,
            "注册表第 [{i}] 项（{name}）工厂 VA 不符"
        );
    }
    // 表尾后一项不在表内（`0x6fb69720 + 39*0xc = 0x6fb698f4`，E-0165 表⑤ 区间端点）。
    let tail = targets::UI_FACTORY_TABLE_VA + (targets::UI_FACTORY_COUNT as u32) * 0xc;
    assert_eq!(tail, 0x6fb6_98f4, "注册表区间端点");
}

#[test]
fn ctor_references_registry_head_and_mid() {
    let (pe, _) = load_image();
    // E-0165：ctor 体内 0x6f34a2f6（表头）/0x6f34a315（tbl+0xf0）。
    // 两站按「站点起 32B 窗口内出现目标 imm32」取证（指令起始 vs 立即数字段
    // 的 ±15B 内偏移在档未逐字节钉死，故按窗口扫）。
    let head_target = targets::UI_FACTORY_TABLE_VA;
    let mid_target = targets::UI_FACTORY_TABLE_VA + 0xf0;
    // tbl+0xf0 恰为第 20 项（ConsoleUI @ 0x6fb69810），落码表可交叉确认。
    assert_eq!(mid_target, 0x6fb6_9810);
    assert_eq!(UI_FACTORY_TABLE[20].name, "ConsoleUI");
    assert_eq!(UI_FACTORY_TABLE[20].factory_va, 0x6f34_7d10);

    for (site, want) in [(0x6f34_a2f6u32, head_target), (0x6f34_a315, mid_target)] {
        let win = read_va(&pe, site, 32);
        let hit = (0..win.len().saturating_sub(3)).any(|k| u32le(&win, k) == want);
        assert!(hit, "站 {site:#x} 32B 窗口内未见 imm32 {want:#x}");
    }
}

#[test]
fn singleton_global_lives_in_data_and_starts_zero() {
    let (pe, _) = load_image();
    let va = targets::SINGLETON_VA;
    let rva = pe.va_to_rva(va).expect("单例 VA 应可换算 RVA");
    let section = pe
        .sections()
        .iter()
        .find(|s| {
            let span = s.virtual_size.max(s.raw_size);
            rva >= s.virtual_address && rva < s.virtual_address.saturating_add(span)
        })
        .expect("单例 VA 应落在某个区段内");
    assert!(
        section.name().contains("data"),
        "单例应在 .data，实测区段 {:?}",
        section.name()
    );
    // 映像初值零（CRT 动态初始化；运行期由 ctor 写入）。
    // `.data` 尾部可在未初始化区（盘上无字节），此时不对初值下断言——如实区分
    // 「读不到」与「读到非零」。
    if let Some(raw) = pe.read(rva, 4) {
        assert_eq!(u32le(raw, 0), 0, "单例映像初值应为零");
    } else {
        eprintln!("单例落未初始化区（盘上无字节），初值断言跳过");
    }
}

#[test]
fn rtti_name_string_present() {
    let (pe, _) = load_image();
    // 全段搜索 RTTI 名串（MSVC 名串落段视链接器而定；不预设 .rdata）。
    let needle = gameui::targets::RTTI_NAME.as_bytes();
    let mut hits: Vec<(String, usize)> = Vec::new();
    for section in pe.sections() {
        let bytes = pe
            .read(section.virtual_address, section.virtual_size as usize)
            .unwrap_or(&[]);
        let mut i = 0usize;
        while i + needle.len() <= bytes.len() {
            if &bytes[i..i + needle.len()] == needle {
                hits.push((section.name().to_string(), i));
            }
            i += 1;
        }
    }
    assert!(!hits.is_empty(), "RTTI 名串在全部区段均未命中");
    eprintln!("RTTI 名串命中: {hits:?}");
}

#[test]
fn lazy_domain_ctors_are_callable_text_sites() {
    let (pe, _) = load_image();
    // 四个惰性域 ctor 均应落在 `.text`（首个函数序字节不设限——PUSH EBP/ESI/EDI、
    // MOV EDI,EDI 三种在档皆见，逐字节形态不属本刀取证面）。
    let text = pe.section(".text").expect(".text 段");
    for lazy in gameui::LAZY_DOMAINS.iter() {
        let rva = pe.va_to_rva(lazy.ctor_va).expect("ctor VA 可换算");
        assert!(
            rva >= text.virtual_address
                && rva < text.virtual_address + text.virtual_size.max(text.raw_size),
            "{} ctor {:#x} 不在 .text",
            lazy.class,
            lazy.ctor_va
        );
    }
}

#[test]
fn factory_lookup_agrees_with_table() {
    for entry in UI_FACTORY_TABLE.iter() {
        let by_name: &UiFactory = gameui::factory_by_name(entry.name).expect("按名可查");
        assert_eq!(by_name, entry);
    }
}
