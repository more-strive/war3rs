//! huffman 域单测：建树结构不变式 + 拒收形 + no-panic。
//! 合法位流由真语料（w3cli audio scan，war3x 加密声音块）验收——
//! 压缩方向不在本 crate，合成往返不可得（实证纪律：合成锁不住自适应流）。

use super::*;

fn build_tree(data_type: u32) -> Tree {
    let mut t = Tree::new();
    t.build(data_type).unwrap();
    t
}

/// 叶子 = 无 child_lo 的非哨兵项
fn leaf_count(t: &Tree) -> usize {
    (0..t.items_used)
        .filter(|&i| t.items[i].child_lo == NONE && i != HEAD as usize)
        .count()
}

#[test]
fn build_adpcm4_topology() {
    let t = build_tree(0x04);
    // ADPCM4 表恰前 16 字节非零 → 叶子 = 16 字节 + EOS + NYT
    let nonzero = DIST_ADPCM4.iter().filter(|&&w| w != 0).count();
    assert_eq!(nonzero, 16);
    assert_eq!(leaf_count(&t), nonzero + 2);
    // 内部节点 = 叶子 - 1（满二叉）
    let internal = (1..t.items_used)
        .filter(|i| t.items[*i].child_lo != NONE)
        .count();
    assert_eq!(internal, leaf_count(&t) - 1);
    // 根 = 哨兵 next，无父；根权重 = 叶子权重和
    let root = t.items[HEAD as usize].next;
    assert_ne!(root, HEAD);
    assert_eq!(t.items[root as usize].parent, NONE);
    let total: u32 = (0..t.items_used)
        .filter(|&i| t.items[i].child_lo == NONE && i != HEAD as usize)
        .map(|i| t.items[i].weight)
        .sum();
    assert_eq!(t.items[root as usize].weight, total);
}

#[test]
fn build_list_is_weight_sorted() {
    let t = build_tree(0x05); // ADPCM6：64 个非零字节
    assert_eq!(DIST_ADPCM6.iter().filter(|&&w| w != 0).count(), 64);
    // 沿 next（低权重方向）遍历：权重单调不增，且全体已建项都在链上
    let mut item = t.items[HEAD as usize].next;
    let mut last_weight = u32::MAX;
    let mut count = 0usize;
    while item != HEAD {
        let w = t.items[item as usize].weight;
        assert!(w <= last_weight, "链表权重序破坏 @{}", count);
        last_weight = w;
        count += 1;
        item = t.items[item as usize].next;
    }
    assert_eq!(count, t.items_used - 1);
}

#[test]
fn rejects_invalid_inputs() {
    // 空流
    assert!(decompress(&[], 16).is_err());
    // DataType 越界（> 8）
    assert!(decompress(&[0x09, 0x00], 16).is_err());
    assert!(decompress(&[0xFF, 0x00], 16).is_err());
    // 合法 DataType 但位流立刻耗尽 → Err 而非 panic
    assert!(decompress(&[0x04], 16).is_err());
}

#[test]
fn no_panic_on_arbitrary_bytes() {
    // w3fuzz no-panic 契约：任意位流不 panic；输出有界
    let junk = [0x04u8, 0xFF, 0x00, 0xAA, 0x55, 0xEE];
    if let Ok(out) = decompress(&junk, 4096) {
        assert!(out.len() <= 4096);
    }
}
