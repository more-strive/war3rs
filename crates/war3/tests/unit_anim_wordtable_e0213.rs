//! 单位动画词表家族两张新表验收（E-0213 增补三 BATTLE-TAIL2-EV R403 定谳① 消费，
//! 2026-12-16 UNITACK-W 选做③·对局台账 R413）。
//!
//! 权威面＝`docs/evidence/e0213.md` 增补三（R403）定谳①：`FUN_6f6a74c0`＝
//! [0x6fbed144] 挂接点/变体词表 27 项／`FUN_6f6a73e0`＝[0x6fbed140] bone_ 骨骼
//! 变体词表 10 项；期望值机械解析自 `evidence/summaries/battle-tail2-ev-20261216.txt`
//! S1b／S1c「全表（机械读出 N 项）」行（探针 `probe_battle_tail2_ev.py` 79 PASS
//! 双跑同哈希 `918167b5…2dc14f`）。
//!
//! 覆盖：表形 27/10＋id 两两不同＋登记站升序／全表逐项对拍摘要／id 规则（词去
//! bone_ 前缀后前 4 字符 BE 打包）／三件套槽位族／查词函数／Game.dll 字节门
//! （登记体线性解码 27/10 站与模块表互证＋head 字节钉＋尾 ret+int3）。

mod common;

use std::path::{Path, PathBuf};

use war3::pe::PeImage;
use war3::world_runtime::unit_anim::wordtable;

const INSTALL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const TAIL2: &str = "evidence/summaries/battle-tail2-ev-20261216.txt";
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn summary_text() -> &'static str {
    let bytes = std::fs::read(repo_root().join(TAIL2)).expect("read battle-tail2 summary");
    Box::leak(String::from_utf8(bytes).expect("utf8").into_boxed_str())
}

/// 解析 S1b/S1c「全表（机械读出 N 项）＝[(0xID,'word'), ...]」行。
fn parse_table_line(tag: &str, count: usize) -> Vec<(u32, String)> {
    let text = summary_text();
    let needle = format!("  {tag} 全表（机械读出 {count} 项）＝[");
    let line = text
        .lines()
        .find(|l| l.starts_with(&needle))
        .unwrap_or_else(|| panic!("摘要缺 `{needle}` 行"));
    let body = &line[needle.len()..];
    let body = body.strip_suffix(']').expect("全表行尾 ]");
    let mut out = Vec::new();
    for item in body.split("), (") {
        let it = item.trim_start_matches('(').trim_end_matches(')');
        let (id_part, word_part) = it.split_once(',').expect("id,word");
        let id = u32::from_str_radix(id_part.trim().trim_start_matches("0x"), 16).unwrap();
        let word = word_part.trim().trim_matches('\'').to_string();
        out.push((id, word));
    }
    assert_eq!(out.len(), count, "{tag} 全表解析项数");
    out
}

/// 词去 bone_ 前缀后前 4 字符 BE 打包（不足 4 补 0）。
fn id_rule(word: &str) -> u32 {
    let stripped = word.strip_prefix("bone_").unwrap_or(word);
    let mut b = [0u8; 4];
    for (i, ch) in stripped.bytes().take(4).enumerate() {
        b[i] = ch;
    }
    u32::from_be_bytes(b)
}

#[test]
fn t00_table_shape() {
    // 27 项 [0x6fbed144]／10 项 [0x6fbed140]（R403 S1b/S1c）
    assert_eq!(wordtable::ANIM_SUB_WORD_TABLE.len(), 27);
    assert_eq!(wordtable::ANIM_KIND_WORD_TABLE.len(), 10);

    for table in [
        &wordtable::ANIM_SUB_WORD_TABLE[..],
        &wordtable::ANIM_KIND_WORD_TABLE[..],
    ] {
        let mut ids: Vec<u32> = table.iter().map(|w| w.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), table.len(), "id 两两不同");
        for i in 1..table.len() {
            assert!(table[i - 1].site < table[i].site, "登记站升序（index {i}）");
        }
        for w in table {
            assert_eq!(w.id, id_rule(w.word), "id 规则 词='{}'", w.word);
        }
    }
}

#[test]
fn t01_sub_table_matches_summary() {
    let expected = parse_table_line("S1b", 27);
    for (i, (id, word)) in expected.iter().enumerate() {
        let w = &wordtable::ANIM_SUB_WORD_TABLE[i];
        assert_eq!(w.id, *id, "S1b 第 {i} 行 id");
        assert_eq!(w.word, word.as_str(), "S1b 第 {i} 行词");
    }
    // 摘要代表项抽查（R403 定谳① 列举序）
    let words: Vec<&str> = wordtable::ANIM_SUB_WORD_TABLE
        .iter()
        .map(|w| w.word)
        .collect();
    assert_eq!(
        words,
        [
            "chest",
            "feet",
            "foot",
            "hand",
            "head",
            "origin",
            "overhead",
            "sprite",
            "weapon",
            "alternate",
            "left",
            "right",
            "mount",
            "rear",
            "smart",
            "first",
            "second",
            "third",
            "fourth",
            "fifth",
            "sixth",
            "small",
            "medium",
            "large",
            "gold",
            "rallypoint",
            "eattree",
        ]
    );
    assert_eq!(wordtable::ANIM_SUB_WORD_TABLE[0].id, 0x6368_6573);
    assert_eq!(wordtable::ANIM_SUB_WORD_TABLE[25].id, 0x7261_6c6c);
    assert_eq!(wordtable::ANIM_SUB_WORD_TABLE[26].id, 0x6561_7474);
}

#[test]
fn t02_kind_table_matches_summary() {
    let expected = parse_table_line("S1c", 10);
    for (i, (id, word)) in expected.iter().enumerate() {
        let w = &wordtable::ANIM_KIND_WORD_TABLE[i];
        assert_eq!(w.id, *id, "S1c 第 {i} 行 id");
        assert_eq!(w.word, word.as_str(), "S1c 第 {i} 行词");
    }
    let words: Vec<&str> = wordtable::ANIM_KIND_WORD_TABLE
        .iter()
        .map(|w| w.word)
        .collect();
    assert_eq!(
        words,
        [
            "bone_chest",
            "bone_foot",
            "bone_hand",
            "bone_head",
            "bone_turret",
            "alternate",
            "left",
            "right",
            "mount",
            "smart",
        ]
    );
    // 跨表同键：'bone_chest'→0x63686573 与 [0x6fbed144] 'chest' 同键（S1c 定谳）
    assert_eq!(wordtable::ANIM_KIND_WORD_TABLE[0].id, 0x6368_6573);
    assert_eq!(wordtable::ANIM_SUB_WORD_TABLE[0].id, 0x6368_6573);
}

#[test]
fn t03_slot_family_and_lookup() {
    // 三件套族槽位（R403：三槽 ×三填充体 ×三取用器）
    assert_eq!(wordtable::ANIM_KIND_WORD_TABLE_SLOT, 0x6fbe_d140);
    assert_eq!(wordtable::ANIM_SUB_WORD_TABLE_SLOT, 0x6fbe_d144);
    assert_eq!(wordtable::WORD_TABLE_SLOT, 0x6fbe_d148);
    assert_eq!(
        wordtable::ANIM_WORD_TABLE_FAMILY_SLOTS,
        [0x6fbe_d140, 0x6fbe_d144, 0x6fbe_d148]
    );
    assert_eq!(wordtable::ANIM_KIND_WORD_TABLE_BODY, 0x6f6a_73e0);
    assert_eq!(wordtable::ANIM_SUB_WORD_TABLE_BODY, 0x6f6a_74c0);
    assert_eq!(wordtable::WORD_TABLE_REGISTER_BODY, 0x6f6a_6f50);
    assert_eq!(wordtable::WORD_TABLE_REGISTER_FN, 0x6f18_e490);

    // 查词（大小写不敏感；表外 None）
    assert_eq!(wordtable::lookup_anim_sub_word("chest"), Some(0x6368_6573));
    assert_eq!(wordtable::lookup_anim_sub_word("CHEST"), Some(0x6368_6573));
    assert_eq!(
        wordtable::lookup_anim_sub_word("eattree"),
        Some(0x6561_7474)
    );
    assert_eq!(wordtable::lookup_anim_sub_word("bone_chest"), None);
    assert_eq!(wordtable::lookup_anim_sub_word("stand"), None);
    assert_eq!(
        wordtable::lookup_anim_kind_word("bone_chest"),
        Some(0x6368_6573)
    );
    assert_eq!(
        wordtable::lookup_anim_kind_word("BONE_TURRET"),
        Some(0x7475_7272)
    );
    assert_eq!(wordtable::lookup_anim_kind_word("chest"), None);
}

fn game_dll() -> Option<Vec<u8>> {
    let path = Path::new(INSTALL).join("Game.dll");
    if !path.exists() {
        eprintln!("skip-with-reason: corpus missing: {}", path.display());
        return None;
    }
    let data = std::fs::read(&path).expect("读 Game.dll");
    assert_eq!(hex(&common::sha256(&data)), GAME_DLL_SHA256);
    Some(data)
}

fn bytes_at<'a>(img: &'a PeImage, va: u32, n: usize) -> &'a [u8] {
    let rva = img
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("VA {va:#010x} 不在镜像"));
    img.read(rva, n)
        .unwrap_or_else(|| panic!("读 {va:#010x}×{n} 失败"))
}

fn u32_at(img: &PeImage, va: u32) -> u32 {
    let b = bytes_at(img, va, 4);
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

fn cstr_va<'a>(img: &'a PeImage, va: u32) -> &'a str {
    let rva = img
        .va_to_rva(va)
        .unwrap_or_else(|| panic!("VA {va:#010x} 不在镜像"));
    img.cstr(rva, 64)
        .unwrap_or_else(|| panic!("读串 {va:#010x} 失败"))
}

/// 线性解码登记体：四 token 任意序（8B 0D 槽／BA 串／6A 或 68 id／E8 rel32），
/// 止于 ret——返回 (site=call 站, id, word, slot, target)。
fn decode_register_body(img: &PeImage, start: u32) -> Vec<(u32, u32, String, u32, u32)> {
    let mut va = start;
    let (mut slot, mut strva, mut id) = (None::<u32>, None::<u32>, None::<u32>);
    let mut rows = Vec::new();
    loop {
        let b = bytes_at(img, va, 6);
        match b[0] {
            0xC3 => break,
            0x8B if b[1] == 0x0D => {
                slot = Some(u32_at(img, va + 2));
                va += 6;
            }
            0xBA => {
                strva = Some(u32_at(img, va + 1));
                va += 5;
            }
            0x6A => {
                id = Some((b[1] as i8 as i32 as u32) & 0xFFFF_FFFF);
                va += 2;
            }
            0x68 => {
                id = Some(u32_at(img, va + 1));
                va += 5;
            }
            0xE8 => {
                let rel = i32::from_le_bytes([b[1], b[2], b[3], b[4]]);
                let target = va.wrapping_add(5).wrapping_add(rel as u32);
                rows.push((
                    va,
                    id.expect("id"),
                    cstr_va(img, strva.expect("strva")).to_string(),
                    slot.expect("slot"),
                    target,
                ));
                slot = None;
                strva = None;
                id = None;
                va += 5;
            }
            other => panic!("登记体意外指令字节 {other:#04x} @0x{va:08x}"),
        }
    }
    rows
}

#[test]
fn t04_byte_gate_register_bodies() {
    let Some(data) = game_dll() else {
        return;
    };
    let img = PeImage::parse(&data).expect("Game.dll PE 解析");

    // head 字节钉（S1b/S1c）
    assert_eq!(
        bytes_at(&img, 0x6f6a_74c0, 12),
        &[0x8B, 0x0D, 0x44, 0xD1, 0xBE, 0x6F, 0xBA, 0xD8, 0x03, 0xA5, 0x6F, 0x68]
    );
    assert_eq!(
        bytes_at(&img, 0x6f6a_73e0, 12),
        &[0x8B, 0x0D, 0x40, 0xD1, 0xBE, 0x6F, 0xBA, 0x9C, 0x03, 0xA5, 0x6F, 0x68]
    );
    // 尾 ret+int3（extent 钉）
    assert_eq!(bytes_at(&img, 0x6f6a_76f7, 4), &[0xC3, 0xCC, 0xCC, 0xCC]);
    assert_eq!(bytes_at(&img, 0x6f6a_74b2, 4), &[0xC3, 0xCC, 0xCC, 0xCC]);

    // 27 项表：字节解码 vs 模块表逐项
    let rows27 = decode_register_body(&img, wordtable::ANIM_SUB_WORD_TABLE_BODY);
    assert_eq!(rows27.len(), 27, "S1b 注册 27 项");
    for (i, (site, id, word, slot, target)) in rows27.iter().enumerate() {
        assert_eq!(*slot, wordtable::ANIM_SUB_WORD_TABLE_SLOT);
        assert_eq!(*target, wordtable::WORD_TABLE_REGISTER_FN);
        let w = &wordtable::ANIM_SUB_WORD_TABLE[i];
        assert_eq!(w.id, *id, "27 表第 {i} 项 id");
        assert_eq!(w.word, word.as_str(), "27 表第 {i} 项词");
        assert_eq!(w.site, *site, "27 表第 {i} 项登记站");
    }

    // 10 项表：字节解码 vs 模块表逐项
    let rows10 = decode_register_body(&img, wordtable::ANIM_KIND_WORD_TABLE_BODY);
    assert_eq!(rows10.len(), 10, "S1c 注册 10 项");
    for (i, (site, id, word, slot, target)) in rows10.iter().enumerate() {
        assert_eq!(*slot, wordtable::ANIM_KIND_WORD_TABLE_SLOT);
        assert_eq!(*target, wordtable::WORD_TABLE_REGISTER_FN);
        let w = &wordtable::ANIM_KIND_WORD_TABLE[i];
        assert_eq!(w.id, *id, "10 表第 {i} 项 id");
        assert_eq!(w.word, word.as_str(), "10 表第 {i} 项词");
        assert_eq!(w.site, *site, "10 表第 {i} 项登记站");
    }
}
