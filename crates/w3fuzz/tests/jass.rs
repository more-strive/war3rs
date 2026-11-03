//! w3jass 解析面 fuzz：词法+语法（parse 成功再喂类型检查）对任意文本
//! 要么 Err/Diagnostic 要么成功——panic 即 bug。地图脚本是用户塞进来的
//! 不可信文本（地图内嵌 JASS），与二进制 chunk 同一威胁模型。
//!
//! 种子双层：合成小函数（小体积高迭代，变异密度高）+ 真图 war3map.j
//! 整本（parse 成本高，基线低配，MULT 放大）。字节经 lossy UTF-8 解码
//! ——变异允许产非法 UTF-8，解析器须扛住替换字符。

mod common;

use common::{assert_no_panic, iters, map_path};
use w3fuzz::mutate::Mutator;
use w3jass as jass;
use w3mpq::Archive;

const SEED: u64 = 0x4A41_5353_667A_7A7A; // "JASSfzzz"

fn run_jass(data: &[u8]) {
    let src = String::from_utf8_lossy(data);
    if let Ok(prog) = jass::parse(&src) {
        let _ = jass::check(&[prog]);
    }
}

#[test]
fn jass_parse_never_panic() {
    // 合成小函数：语法面样本（函数体/全局区/native 头三类形状）
    const SNIPPETS: &[&[u8]] = &[
        b"function main takes nothing returns nothing\nendfunction\n",
        b"globals\ninteger i = 0\nendglobals\n",
        b"function F takes integer x returns integer\n    return x + 1\nendfunction\n",
        b"native CreateUnit takes player id, integer unitid, real x, real y, real face returns unit\n",
    ];
    for (si, s) in SNIPPETS.iter().enumerate() {
        for i in 0..iters(150) {
            let mut m = Mutator::new(SEED ^ ((si as u64 + 1) * 0x100) ^ i as u64);
            let data = m.variant(s, 6, 512);
            assert_no_panic("jass-snippet", SEED, i, || run_jass(&data));
        }
    }

    // 真图整本：DotA 条目挂 scripts\war3map.j（与 w3cli coverage 同一兼容）
    let Ok(archive) = Archive::open(map_path()) else {
        eprintln!("跳过：无真图语料");
        return;
    };
    let name = if archive.find("war3map.j").is_some() {
        "war3map.j"
    } else {
        r"scripts\war3map.j"
    };
    let Ok(script) = archive.read(name) else {
        eprintln!("跳过：归档内无 war3map.j");
        return;
    };
    for i in 0..iters(12) {
        let mut m = Mutator::new(SEED.wrapping_mul(7).wrapping_add(i as u64));
        let data = m.variant(&script, 4, 4096);
        assert_no_panic("jass-realscript", SEED, i, || run_jass(&data));
    }
}
