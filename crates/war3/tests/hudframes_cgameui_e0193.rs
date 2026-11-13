//! CGameUI ctor 域契约验收（E-0193 增补消费·2026-11-14 轮6 刀E）。
//!
//! 消费：`hudframes::CGAMEUI_MEMBERS`（27 成员行）/`CGAMEUI_CTOR_FRAMES`
//! （7 帧直建行）/两段注册站点常量——e0193a 事实A/B + e0193d 事实E/F/G 转录。
//! 验收：表自洽（槽位唯一/尺寸非零/同体多槽豁免）+ 39 名域互证
//! （ResourceBarFrame/UpperButtonBarFrame/CinematicPanel ∈ FRAMES 且
//! fdf_archive 命中）+ Game.dll 字节锚（身份门 e04d1716…；MOV ECX 表基/
//! 名串原文/门控与按名 CALL 站点/装填器宿主 disp32）。

mod common;

use common::sha256;
use std::path::Path;
use war3::hudframes::{
    fdf_archive, CtorFrameBuildKind, CGAMEUI_CTOR_FRAMES, CGAMEUI_MEMBERS, REGISTRAR_A, REGISTRAR_B,
};
use war3::pe::PeImage;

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

fn load_image() -> PeImage<'static> {
    let path = Path::new(GAME_DLL);
    assert!(path.exists(), "缺基准目标 Game.dll");
    let data = std::fs::read(path).expect("Game.dll 读取失败");
    assert_eq!(hex(&sha256(&data)), GAME_DLL_SHA256, "Game.dll 身份门");
    let leaked: &'static [u8] = Box::leak(data.into_boxed_slice());
    PeImage::parse(leaked).expect("PE 解析")
}

fn read_at(image: &PeImage<'_>, va: u32, len: usize) -> Vec<u8> {
    let rva = image
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("VA {va:#x} 无映射"));
    image
        .read(rva, len)
        .unwrap_or_else(|| panic!("读 {va:#x}+{len} 失败"))
        .to_vec()
}

/// 窗内是否含 `E8 rel32 → target` 直调（netcmd 字节锚同形）。
fn has_call(image: &PeImage<'_>, va: u32, window: usize, target: u32) -> bool {
    let bytes = read_at(image, va, window);
    for i in 0..bytes.len().saturating_sub(5) {
        if bytes[i] == 0xE8 {
            let rel = i32::from_le_bytes([bytes[i + 1], bytes[i + 2], bytes[i + 3], bytes[i + 4]]);
            let site = (va + i as u32 + 5) as i64 + rel as i64;
            if site == target as i64 {
                return true;
            }
        }
    }
    false
}

fn cstr(image: &PeImage<'_>, va: u32) -> String {
    let bytes = read_at(image, va, 64);
    let end = bytes.iter().position(|b| *b == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).into_owned()
}

/// 成员表自洽：27 行、槽位唯一（同体多槽豁免=CSimpleMessageFrame×4 三 Mode
/// 基构同体）、尺寸非零、ctor 域有效。
#[test]
fn members_table_self_consistent() {
    assert_eq!(CGAMEUI_MEMBERS.len(), 27, "e0193d 事实E 全表 27 行");
    let mut slots: Vec<u16> = CGAMEUI_MEMBERS.iter().filter_map(|m| m.slot).collect();
    slots.sort_unstable();
    slots.dedup();
    // 27 行中 26 驻槽（CSimpleTop 临时体不驻）；四 CSimpleMessageFrame 与三
    // Mode 基构为**同体多槽**（ctor 同址、槽位各异）——槽位全互异。
    let slotted = CGAMEUI_MEMBERS.iter().filter(|m| m.slot.is_some()).count();
    assert_eq!(slotted, 26);
    assert_eq!(slots.len(), slotted, "槽位全互异（同体多槽不共槽）");
    assert!(CGAMEUI_MEMBERS.iter().all(|m| m.size > 0));
    assert!(CGAMEUI_MEMBERS.iter().all(|m| m.ctor >= 0x6f00_0000));
}

/// ctor 帧直建表：7 行；门控三帧中 39 名域内两员与 FRAMES/fdf_archive 互证。
#[test]
fn ctor_frames_table_and_domain_crosscheck() {
    assert_eq!(CGAMEUI_CTOR_FRAMES.len(), 7);
    let gated: Vec<_> = CGAMEUI_CTOR_FRAMES
        .iter()
        .filter(|f| matches!(f.kind, CtorFrameBuildKind::GatedLazyProxy(..)))
        .collect();
    assert_eq!(gated.len(), 3, "门控惰建三帧（e0193d 事实F）");
    // 39 名域互证：两名在 FRAMES 且 FDF 档命中；SimpleConsole 非 39 名。
    for name in ["ResourceBarFrame", "UpperButtonBarFrame", "CinematicPanel"] {
        assert!(
            war3::hudframes::FRAMES.iter().any(|f| f.name == name),
            "{name} 应在 39 名表"
        );
        assert!(fdf_archive(name).is_some(), "{name} 应有 FDF 档映射");
    }
    assert!(
        !war3::hudframes::FRAMES
            .iter()
            .any(|f| f.name == "SimpleConsole"),
        "SimpleConsole 非 39 名表（e0193d 事实F）"
    );
}

/// Game.dll 字节锚：两段注册站点+名串原文+按名/门控 CALL 站点+装填器宿主。
#[test]
fn game_dll_byte_anchors() {
    let image = load_image();
    // 两段注册：MOV ECX,<表基>（B9 disp32）+ 前 MOV EDX,count + CALL 装填器。
    for (site, table, _host, filler) in [REGISTRAR_A, REGISTRAR_B] {
        let bytes = read_at(&image, site, 5);
        assert_eq!(bytes[0], 0xB9, "{site:#x} 应为 MOV ECX,imm32");
        assert_eq!(
            &bytes[1..5],
            &table.to_le_bytes(),
            "{site:#x} disp32=表基 {table:#x}"
        );
        assert!(
            has_call(&image, site, 0x20, filler),
            "{site:#x}+0x20 窗内应 CALL 装填器 {filler:#x}"
        );
    }
    // 计数装载：表A 前 MOV EDX,0x14（0x6f34a2ec）、表B 段 MOV EDX,0x13。
    assert_eq!(read_at(&image, 0x6f34_a2ec, 5), [0xBA, 0x14, 0, 0, 0]);
    assert_eq!(read_at(&image, 0x6f34_a30f, 5), [0xBA, 0x13, 0, 0, 0]);
    // 装填器内表宿主 MOV ECX,imm32（0x6fbb9d24/0x6fbb9d4c）。
    let a_body = read_at(&image, 0x6f09_0bd0, 0x60);
    assert!(a_body
        .windows(5)
        .any(|w| w[0] == 0xB9 && w[1..] == 0x6fbb_9d24u32.to_le_bytes()));
    let b_body = read_at(&image, 0x6f09_0c90, 0x60);
    assert!(b_body
        .windows(5)
        .any(|w| w[0] == 0xB9 && w[1..] == 0x6fbb_9d4cu32.to_le_bytes()));
    // 帧直建站点锚。
    for f in CGAMEUI_CTOR_FRAMES {
        match f.kind {
            CtorFrameBuildKind::ByName(name_va, site) => {
                assert_eq!(cstr(&image, name_va), f.name, "名串 {name_va:#x} 原文");
                // 站点前 MOV ECX,名串（E-0167 按名建帧形）。
                let prev = read_at(&image, site - 5, 5);
                assert_eq!(prev[0], 0xB9);
                assert_eq!(&prev[1..5], &name_va.to_le_bytes());
                assert!(has_call(&image, site - 0x10, 0x18, 0x6f09_09c0));
            }
            CtorFrameBuildKind::GatedLazyProxy(name_va, site) => {
                assert_eq!(cstr(&image, name_va), f.name, "门控名串 {name_va:#x} 原文");
                assert!(has_call(&image, site - 0x10, 0x18, 0x6f09_0a60));
            }
            CtorFrameBuildKind::ContainerFactory(site) => {
                // 容器工厂 CALL 站点（e0193 增补节三）直锚。
                assert!(has_call(&image, site - 0x10, 0x18, 0x6f0a_1760));
            }
            _ => {}
        }
    }
}
