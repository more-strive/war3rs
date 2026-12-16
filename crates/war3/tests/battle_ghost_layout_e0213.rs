//! CGhostImage（'+wgh'）类布局锚验收（E-0213 增补 CTARGET-TAIL-EV R398
//! ctor/vt＋CTARGET-TAIL-EV2 R400 九槽体级＋BATTLE-ORDREAL-EV R416 聚合终表
//! 消费套件，2026-12-16 BATTLE-PWIRE-W·对局台账 R418）。
//!
//! 验收＝Game.dll 字节门：主 vt 0x6fa50c78 26 槽 dword 逐项对拍模块表
//! [`war3::game_input::layout_anchors::GHOST_IMAGE_VT_TABLE`]；+0x30 内嵌
//! Position vt 0x6f98b2ec 8 槽逐项；ctor/类型 id/字段带锚与 word+0x48 位域
//! 收敛模块面断言。钉值全自证据档在档数值（零手抄字节推导）；本套件纯消费
//! 零 REA job。testdata 语料缺席（两机分布）→字节门整段跳过（R414 t04 同
//! 口径）。

mod common;

use std::path::Path;

use war3::game_input::layout_anchors as la;
use war3::pe::PeImage;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn game_dll() -> Option<Vec<u8>> {
    let path = Path::new(INSTALL).join("Game.dll");
    if !path.exists() {
        return None;
    }
    let data = std::fs::read(&path).expect("读 Game.dll");
    assert_eq!(common::sha256(&data), {
        let mut h = [0u8; 32];
        for (i, b) in GAME_DLL_SHA256.as_bytes().chunks(2).enumerate() {
            h[i] = u8::from_str_radix(std::str::from_utf8(b).unwrap(), 16).unwrap();
        }
        h
    });
    Some(data)
}

fn u32_at(img: &PeImage, va: u32) -> u32 {
    let rva = img
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("VA {va:#010x} 不在镜像"));
    let b = img
        .read(rva, 4)
        .unwrap_or_else(|| panic!("读 {va:#010x}×4 失败"));
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

#[test]
fn t00_layout_module_shape() {
    assert_eq!(la::GHOST_IMAGE_TYPE_ID, 0x2b77_6768);
    assert_eq!(la::GHOST_IMAGE_CTOR, 0x6f6b_c900);
    assert_eq!(la::GHOST_IMAGE_BASE_VT, 0x6f95_0bd0);
    assert_eq!(la::GHOST_IMAGE_VT, 0x6fa5_0c78);
    assert_eq!(la::GHOST_IMAGE_VT_SLOTS, 26);
    assert_eq!(la::GHOST_IMAGE_VT_TABLE.len(), 26);
    // 字段带终表锚形（R416 字段带逐槽终表）
    assert_eq!(la::ghost_fields::OFF_MODEL_PATH, 0x2c);
    assert_eq!(la::ghost_fields::OFF_POSITION, 0x30);
    assert_eq!(la::ghost_fields::OFF_CLONE_HANDLE, 0x44);
    assert_eq!(la::ghost_fields::OFF_TEAM_COLOR_WORD, 0x48);
    assert_eq!(la::ghost_fields::OFF_LAYOUT_TAIL, 0x60);
    // word+0x48 位域收敛（R416 勘误①②：bit10 唯一挂接旗·bit8 死位候选）
    assert_eq!(la::ghost_word48::BIT10_HOLD_ITEM, 0x400);
    assert_eq!(la::ghost_word48::BIT8_DEAD_CANDIDATE, 0x100);
    // 双借出体同构异型（R398 ③）
    assert_eq!(la::ghost_borrow::FN_BORROW_GHOST, 0x6f1f_daa0);
    assert_eq!(la::ghost_borrow::FN_BORROW_UNIT, 0x6f1b_9690);
    // 内嵌 Position vt（E-0250 join）
    assert_eq!(la::GHOST_IMAGE_POSITION_VT, 0x6f98_b2ec);
    assert_eq!(la::GHOST_IMAGE_POSITION_VT_TABLE.len(), 8);
}

#[test]
fn t01_vt_table_byte_gate() {
    // 主 vt 0x6fa50c78 26 槽 dword 逐项对拍（R398 逐槽＋R400＋R416 聚合终表）
    let Some(data) = game_dll() else {
        return;
    };
    let img = PeImage::parse(&data).expect("Game.dll PE 解析");
    for (slot, expect) in la::GHOST_IMAGE_VT_TABLE.iter().enumerate() {
        let va = la::GHOST_IMAGE_VT + 4 * slot as u32;
        assert_eq!(
            u32_at(&img, va),
            *expect,
            "slot{slot} @{va:#010x} 与模块表不符"
        );
    }
    // 表尾 slot26=0x6fa50cdc 处非 .text（+0x68 表尾·R398 断言口径：读到
    // 值 0x6fa50cdc 自身＝slot22 返址常量，独立于表项域）
    assert_eq!(
        u32_at(&img, la::GHOST_IMAGE_VT + 4 * 22),
        0x6f6b_d0a0,
        "slot22=mov eax,0x6fa50cdc;ret"
    );
    // +0x30 内嵌 Position vt 0x6f98b2ec 8 槽逐项对拍（E-0250 join）
    for (slot, expect) in la::GHOST_IMAGE_POSITION_VT_TABLE.iter().enumerate() {
        let va = la::GHOST_IMAGE_POSITION_VT + 4 * slot as u32;
        assert_eq!(
            u32_at(&img, va),
            *expect,
            "Position slot{slot} @{va:#010x} 与模块表不符"
        );
    }
    // ctor 唯一换装站域读法（站 0x6f6bc957＝ctor 体内偏移 +0x57）
    assert_eq!(
        la::GHOST_IMAGE_CTOR + 0x57,
        0x6f6b_c957,
        "换装站落 ctor 209B 窗内"
    );
}
