//! w3mpq 结构面 fuzz：整图字节变异后走 `Archive::from_bytes`（头/表
//! 校验），归档仍合法则继续抽取真文件名（扇区解压/解密路径）。
//! 头部变异大多被校验拒绝（廉价迭代）；数据区变异可让归档仍合法、
//! 块表指向被篡改——那是 read 深处的真攻击面。

mod common;

use common::{assert_no_panic, iters, map_path};
use w3fuzz::mutate::Mutator;
use w3mpq::Archive;

const SEED: u64 = 0x4D50_515F_667A_7A7A; // "MPQ_fzzz"

#[test]
fn mpq_mutations_never_panic() {
    let Ok(original) = std::fs::read(map_path()) else {
        eprintln!("跳过：无真图语料");
        return;
    };
    const READ: &[&str] = &[
        r"scripts\war3map.j",
        "war3map.w3e",
        "war3map.w3i",
        "war3map.wpm",
        "war3map.doo",
        "war3mapUnits.doo",
        "war3map.imp",
        "war3map.w3r",
        "war3map.wts",
        "war3map.shd",
        "war3map.mmp",
    ];
    for i in 0..iters(300) {
        let mut m = Mutator::new(SEED.wrapping_add(i as u64));
        let data = m.variant(&original, 6, 4096);
        assert_no_panic("mpq", SEED, i, || {
            if let Ok(a) = Archive::from_bytes(data) {
                for name in READ {
                    let _ = a.read(name);
                }
            }
        });
    }
}
