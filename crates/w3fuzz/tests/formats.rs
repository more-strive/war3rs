//! w3formats 各 chunk 解析器 fuzz：真图提取的字节做种子，变异后走
//! 各 `parse` 入口。`Err` 是合法输出，panic 是 bug。
//! shd 需要真图尺寸——从 w3i 取（解析失败则跳过 shd 段）。

mod common;

use common::{assert_no_panic, iters, map_path};
use w3formats::{doo, imp, mmp, shd, w3e, w3i, wpm, w3r, wts};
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
}
