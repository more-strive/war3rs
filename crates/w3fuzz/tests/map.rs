//! w3map 整图装载面 fuzz：变异归档 → `Archive::from_bytes` → `Map::load`
//! 全管线。补 mpq.rs 没盖住的组合路径：块表指向被篡改时，格式解析器吃到
//! 的是「变异归档 → 定位 → 解压」之后的坏字节——单文件抽取面拼不出这条链。
//! 装配层自身（LoadReport 汇总、wts 套用、坐标换算）也在链上。

mod common;

use common::{assert_no_panic, iters, map_path};
use w3fuzz::mutate::Mutator;
use w3map::Map;
use w3mpq::Archive;

const SEED: u64 = 0x4D41_5021_667A_7A7A; // "MAP!fzzz"

#[test]
fn map_full_load_never_panic() {
    let Ok(original) = std::fs::read(map_path()) else {
        eprintln!("跳过：无真图语料");
        return;
    };
    for i in 0..iters(80) {
        let mut m = Mutator::new(SEED.wrapping_add(i as u64));
        let data = m.variant(&original, 6, 4096);
        assert_no_panic("map", SEED, i, || {
            if let Ok(arc) = Archive::from_bytes(data) {
                let _ = Map::load(&arc);
            }
        });
    }
}
