//! w3formats 各 chunk 解析器 fuzz：真图提取的字节做种子，变异后走
//! 各 `parse` 入口。`Err` 是合法输出，panic 是 bug。
//! shd 需要真图尺寸——从 w3i 取（解析失败则跳过 shd 段）。

mod common;

use common::{assert_no_panic, iters, map_path};
use w3formats::{blp, doo, imp, mmp, shd, slk, w3e, w3i, w3o, w3r, wpm, wts};
use w3fuzz::mutate::Mutator;
use w3mpq::Archive;

/// 对一个 chunk 跑基线迭代数的变异 + parse
fn fuzz_chunk(label: &str, bytes: &[u8], seed: u64, f: impl Fn(&[u8])) {
    for i in 0..iters(200) {
        let mut m = Mutator::new(seed.wrapping_add(i as u64));
        let data = m.variant(bytes, 6, 4096);
        assert_no_panic(label, seed, i, || f(&data));
    }
}

#[test]
fn format_chunks_never_panic() {
    let Ok(archive) = Archive::open(map_path()) else {
        eprintln!("跳过：无真图语料");
        return;
    };
    let get = |n: &str| archive.read(n).ok();

    if let Some(b) = get("war3map.w3e") {
        fuzz_chunk("w3e", &b, 0xE_0001, |d| {
            let _ = w3e::Terrain::parse(d);
        });
    }
    if let Some(b) = get("war3map.w3i") {
        fuzz_chunk("w3i", &b, 0xE_0002, |d| {
            let _ = w3i::MapInfo::parse(d);
        });
    }
    if let Some(b) = get("war3map.wpm") {
        fuzz_chunk("wpm", &b, 0xE_0003, |d| {
            let _ = wpm::PathingMap::parse(d);
        });
    }
    if let Some(b) = get("war3map.doo") {
        fuzz_chunk("doo", &b, 0xE_0004, |d| {
            let _ = doo::DoodadFile::parse(d);
        });
    }
    if let Some(b) = get("war3mapUnits.doo") {
        fuzz_chunk("units", &b, 0xE_0005, |d| {
            let _ = doo::UnitFile::parse(d);
        });
    }
    if let Some(b) = get("war3map.imp") {
        fuzz_chunk("imp", &b, 0xE_0006, |d| {
            let _ = imp::ImportList::parse(d);
        });
    }
    if let Some(b) = get("war3map.w3r") {
        fuzz_chunk("w3r", &b, 0xE_0007, |d| {
            let _ = w3r::RegionFile::parse(d);
        });
    }
    if let Some(b) = get("war3map.wts") {
        // StringTable::parse 不可失败（宽松解码）——panic 面照样存在
        fuzz_chunk("wts", &b, 0xE_0008, |d| {
            let _ = wts::StringTable::parse(d);
        });
    }
    if let Some(b) = get("war3map.mmp") {
        fuzz_chunk("mmp", &b, 0xE_0009, |d| {
            let _ = mmp::MinimapPreview::parse(d);
        });
    }
    // shd 消费 w3i 的地图尺寸（阴影图宽高 = 地块数，无自带头）
    if let (Some(b), Some(info)) = (get("war3map.shd"), get("war3map.w3i")) {
        if let Ok(info) = w3i::MapInfo::parse(&info) {
            let (w, h) = (info.width as usize, info.height as usize);
            fuzz_chunk("shd", &b, 0xE_000A, |d| {
                let _ = shd::ShadowMap::parse(d, w, h);
            });
        }
    }
    // 小地图贴图（BLP 头 + 调色板/米ipmap 偏移表）
    if let Some(b) = get("war3mapMap.blp") {
        fuzz_chunk("blp", &b, 0xE_000B, |d| {
            let _ = blp::Blp::parse(d);
        });
    }
    // SLK 表：平衡数据真身（objdata 线的源格式）
    for (n, label, seed) in [
        (r"Units\UnitData.slk", "slk", 0xE_000Cu64),
        (r"Units\UnitAbilities.slk", "slk2", 0xE_000D),
    ] {
        if let Some(b) = get(n) {
            fuzz_chunk(label, &b, seed, |d| {
                let _ = slk::Slk::parse(d);
            });
        }
    }
    // 对象改表三件（DotA 在档 w3a/w3b/w3d——第二十一刀实证 w3u/w3t 缺席）
    for (n, label, seed, kind) in [
        ("war3map.w3a", "w3a", 0xE_000Eu64, w3o::ObjKind::Abilities),
        ("war3map.w3b", "w3b", 0xE_000F, w3o::ObjKind::Buffs),
        ("war3map.w3d", "w3d", 0xE_0010, w3o::ObjKind::Doodads),
    ] {
        if let Some(b) = get(n) {
            fuzz_chunk(label, &b, seed, |d| {
                let _ = w3o::ObjectTable::parse(d, kind);
            });
        }
    }
}
