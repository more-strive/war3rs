//! E-0073 证据检查：FDF 属性派发静态注册表 × 活档互证。
//!
//! 期望值取自 docs/EVIDENCE.md E-0066（属性环 FUN_6f0785b0 + 建表器 FUN_6f07ac70 +
//! 静态表 0x6f956ff0×170 条全量 + 每型行 0x430 布局 + fnA 直方图）、E-0062（Frame
//! 语句处理器=属性环宿主）、E-0016/E-0019/E-0030 勘误（0x6f956ff0=属性表首条非类型
//! 注册表终哨）。静态转录表与冻结 Game.dll 逐值互证——转录错位即红。语料缺失=红。

mod common;

use common::sha256;
use std::path::Path;
use war3::framedef::{
    attr_entries_for_mask, AttrEntry, ATTR_BIT_OFF, ATTR_ENTRIES, ATTR_ENTRY_COUNT,
    ATTR_ENTRY_SIZE, ATTR_HANDLER_OFF, ATTR_HASH_CHAIN_STRIDE, ATTR_NODE_HANDLER_OFF,
    ATTR_NODE_TOKEN_OFF, ATTR_ROW_BUCKETS_OFF, ATTR_ROW_CAP, ATTR_ROW_HASH_OFF, ATTR_ROW_MASK_OFF,
    ATTR_ROW_SIZE, ATTR_ROW_TOKENS_OFF, ATTR_ROW_VAL_B_OFF, ATTR_ROW_VAL_C_OFF, ATTR_ROW_ZERO_OFF,
    ATTR_TABLE_VA, ATTR_TOKEN_OFF, ATTR_VAL_B_OFF, ATTR_VAL_C_OFF, DEFAULT_FACTORY_VA, FACTORIES,
};
use war3::pe::PeImage;

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn load() -> Vec<u8> {
    let path = Path::new(GAME_DLL);
    let data = std::fs::read(path).unwrap_or_else(|e| panic!("读不到 {}: {e}", path.display()));
    assert_eq!(
        hex(&sha256(&data)),
        GAME_DLL_SHA256,
        "Game.dll 摘要不符——证据基线已变，本测试的地址/取值前提失效"
    );
    data
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// ① 静态注册表 170 条 × 活档 `0x6f956ff0` 逐值互证（五字段全等，步进 0x14）。
#[test]
fn attr_table_matches_live() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE 解析");
    let read_u32 = |va: u32| -> u32 {
        let rva = pe.va_to_rva(va).expect("VA 不在映像内");
        pe.read_u32(rva).expect("读 u32")
    };
    assert_eq!(ATTR_ENTRIES.len(), ATTR_ENTRY_COUNT, "170 条");
    for (i, e) in ATTR_ENTRIES.iter().enumerate() {
        let base = ATTR_TABLE_VA + i as u32 * ATTR_ENTRY_SIZE;
        assert_eq!(e.bit, read_u32(base + ATTR_BIT_OFF), "第 {i} 条 bit");
        assert_eq!(e.token, read_u32(base + ATTR_TOKEN_OFF), "第 {i} 条 token");
        assert_eq!(
            e.handler_va,
            read_u32(base + ATTR_HANDLER_OFF),
            "第 {i} 条 fnA"
        );
        assert_eq!(e.val_b, read_u32(base + ATTR_VAL_B_OFF), "第 {i} 条 valB");
        assert_eq!(e.val_c, read_u32(base + ATTR_VAL_C_OFF), "第 {i} 条 valC");
    }
}

/// ② 首条锚：`{bit=0, token=0x189, fnA=默认工厂}`——E-0016/E-0019/E-0030 终哨
/// 界址勘误的消费（0x189=一属性 token，默认工厂兼任其处理器）。
#[test]
fn first_entry_anchor_default_factory() {
    let e0 = ATTR_ENTRIES[0];
    assert_eq!(
        (e0.bit, e0.token, e0.handler_va, e0.val_b, e0.val_c),
        (0, 0x189, DEFAULT_FACTORY_VA, 0, 0),
        "首条应把默认工厂挂为 0x189 属性处理器（E-0066 勘误）"
    );
}

/// ③ 域断言（活档互证之外的结构自检，全部可由①再复核）：
/// fnA 全 .text 非零、bit≤31×164 / ==32×6、valB∈{0,1}、valC 恒 0、
/// token∈[0x101,0x1e9]（E-0016 关键字 token 域）、(bit,token) 对唯一。
#[test]
fn entry_domains() {
    let data = load();
    let pe = PeImage::parse(&data).expect("PE 解析");
    let text = pe.section(".text").expect(".text 段");
    let lo = pe.image_base() + text.virtual_address;
    let hi = lo + text.virtual_size.max(text.raw_size);
    for e in &ATTR_ENTRIES {
        assert_ne!(e.handler_va, 0, "fnA 非零");
        assert!(
            e.handler_va >= lo && e.handler_va < hi,
            "token 0x{:x} 的 fnA 0x{:x} 越出 .text",
            e.token,
            e.handler_va
        );
        assert!(e.bit <= 32, "bit 域 0..=32");
        assert!(
            (0x101..=0x1e9).contains(&e.token),
            "token 0x{:x} 越出关键字 token 域（E-0016）",
            e.token
        );
        assert!(e.val_b <= 1, "valB 值域 {{0,1}}，实得 {}", e.val_b);
        assert_eq!(e.val_c, 0, "valC 本表恒 0（E-0066）");
    }
    assert_eq!(ATTR_ENTRIES.iter().filter(|e| e.bit <= 31).count(), 164);
    assert_eq!(ATTR_ENTRIES.iter().filter(|e| e.bit == 32).count(), 6);
    assert_eq!(ATTR_ENTRIES.iter().filter(|e| e.val_b == 1).count(), 19);

    // (bit,token) 对 170 全唯一（同 token 跨 bit 重复注册是常态，同对不重复）。
    let mut pairs: Vec<(u32, u32)> = ATTR_ENTRIES.iter().map(|e| (e.bit, e.token)).collect();
    let n = pairs.len();
    pairs.sort_unstable();
    pairs.dedup();
    assert_eq!(pairs.len(), n, "(bit,token) 对应全唯一");

    // token 域界与去重数：min 0x117 / max 0x1e9 / 去重 154（活档实测登记）。
    let mut toks: Vec<u32> = ATTR_ENTRIES.iter().map(|e| e.token).collect();
    toks.sort_unstable();
    assert_eq!(*toks.first().unwrap(), 0x117);
    assert_eq!(*toks.last().unwrap(), 0x1e9);
    toks.dedup();
    assert_eq!(
        toks.len(),
        154,
        "去重 token 数（E-0066 未决④曾记 164，与其自表 16 对重复 token 不符——档内直读为准勘误，与 E-0069 事实②「枚举∩字典 154/154」合）"
    );

    // 缺位登记：位 3 与 26 无条目（其余 0..=32 除 3/26 外皆有）；
    // E-0069 事实④跨表互证：bit=型注册槽位，缺位槽=两守卫尾派发槽
    // BUTTON/SIMPLETOP（无自有属性）——与本库 FACTORIES 对合。
    let absent: Vec<u32> = (0..=32u32)
        .filter(|b| !ATTR_ENTRIES.iter().any(|e| e.bit == *b))
        .collect();
    assert_eq!(absent, vec![3, 26], "兼容位缺位恰 3 与 26");
    assert_eq!(
        FACTORIES[3].name, "BUTTON",
        "缺位 3 槽=BUTTON（E-0069 事实④）"
    );
    assert_eq!(FACTORIES[26].name, "SIMPLETOP", "缺位 26 槽=SIMPLETOP");
}

/// ④ fnA 去重直方图：E-0066 摘要所列 20 对逐对相等（其文未称完备）；
/// 完整「频次≥2」普查共 35 个处理器（摘要 20 + 漏列 15 个×2，本刀活档复核登记）、
/// 去重总数 106。
#[test]
fn handler_histogram_top20() {
    let hist: [(u32, usize); 20] = [
        (0x6f08_37d0, 7),
        (0x6f07_4130, 5),
        (0x6f07_3ee0, 5),
        (0x6f08_0ac0, 4),
        (0x6f08_1a60, 4),
        (0x6f08_3700, 4),
        (0x6f08_5930, 4),
        (0x6f08_64c0, 4),
        (0x6f08_d0c0, 3),
        (0x6f08_4fb0, 3),
        (0x6f08_5890, 3),
        (0x6f08_b690, 3),
        (0x6f08_bcf0, 3),
        (0x6f08_c6f0, 3),
        (0x6f08_db40, 3),
        (0x6f08_dab0, 3),
        (0x6f07_3b60, 2),
        (0x6f07_4570, 2),
        (0x6f07_4010, 2),
        (0x6f07_4f80, 2),
    ];
    for (va, cnt) in hist {
        assert_eq!(
            ATTR_ENTRIES.iter().filter(|e| e.handler_va == va).count(),
            cnt,
            "fnA 0x{va:x} 频次与摘要不等"
        );
    }
    // 完整 ≥2 名单：摘要 20 对 + 漏列 15 对（均 ×2，档内直读复核）。
    let extra: [(u32, usize); 15] = [
        (0x6f07_3b30, 2),
        (0x6f07_4540, 2),
        (0x6f07_4c20, 2),
        (0x6f07_4c80, 2),
        (0x6f08_0b50, 2),
        (0x6f08_1c90, 2),
        (0x6f08_1e90, 2),
        (0x6f08_47f0, 2),
        (0x6f08_4f50, 2),
        (0x6f08_51e0, 2),
        (0x6f08_5a30, 2),
        (0x6f08_5e80, 2),
        (0x6f08_80f0, 2),
        (0x6f08_cca0, 2),
        (0x6f08_cd30, 2),
    ];
    for (va, cnt) in extra {
        assert_eq!(
            ATTR_ENTRIES.iter().filter(|e| e.handler_va == va).count(),
            cnt,
            "漏列 fnA 0x{va:x} 频次"
        );
    }
    // 去重处理器总数 106；≥2 名单封闭（35 个）。
    let mut hvs: Vec<u32> = ATTR_ENTRIES.iter().map(|e| e.handler_va).collect();
    hvs.sort_unstable();
    hvs.dedup();
    assert_eq!(hvs.len(), 106, "去重 fnA 总数");
    for va in hvs {
        let c = ATTR_ENTRIES.iter().filter(|e| e.handler_va == va).count();
        if c >= 2 {
            assert!(
                hist.iter().any(|(h, n)| *h == va && *n == c)
                    || extra.iter().any(|(h, n)| *h == va && *n == c),
                "频次≥2 的 fnA 0x{va:x}(×{c}) 应在 35 名单内"
            );
        }
    }
}

/// ⑤ 每型行布局常量自洽（E-0066 第三节表）：四数组 64 槽步进 0x100、
/// 头 0x1c、桶→掩码 8、总 0x430；链步 0xc；node token@+0 / 处理器@+0x18。
#[test]
fn row_layout_arithmetic() {
    assert_eq!(ATTR_ROW_TOKENS_OFF + 0x100, ATTR_ROW_VAL_C_OFF);
    assert_eq!(ATTR_ROW_VAL_C_OFF + 0x100, ATTR_ROW_VAL_B_OFF);
    assert_eq!(ATTR_ROW_VAL_B_OFF + 0x100, ATTR_ROW_ZERO_OFF);
    assert_eq!(ATTR_ROW_ZERO_OFF + 0x100, ATTR_ROW_HASH_OFF);
    assert_eq!(ATTR_ROW_HASH_OFF + 0x1c, ATTR_ROW_BUCKETS_OFF);
    assert_eq!(ATTR_ROW_BUCKETS_OFF + 8, ATTR_ROW_MASK_OFF);
    assert_eq!(ATTR_ROW_MASK_OFF + 4, ATTR_ROW_SIZE);
    assert_eq!(ATTR_ROW_SIZE, 0x430);
    assert_eq!(ATTR_ROW_CAP, 0x40);
    assert_eq!(ATTR_HASH_CHAIN_STRIDE, 0xc);
    assert_eq!(ATTR_NODE_TOKEN_OFF, 0x0);
    assert_eq!(ATTR_NODE_HANDLER_OFF, 0x18);
    assert_eq!(ATTR_ENTRY_SIZE, 0x14);
    assert_eq!(ATTR_VAL_C_OFF + 4, ATTR_ENTRY_SIZE);
    // 计数上限与四数组容量一致（cap 64 = 每数组 0x100/4 槽）。
    assert_eq!(ATTR_ROW_CAP * 4, 0x100);
}

/// ⑥ 掩码过滤查询镜像建表器 `1<<(bit&31)` 别名语义（bit==32 → 位 0）。
#[test]
fn mask_filter_mirrors_initializer() {
    assert_eq!(
        attr_entries_for_mask(1).count(),
        9,
        "位 0：bit==0 三条 + bit==32 六条别名"
    );
    assert_eq!(attr_entries_for_mask(1 << 1).count(), 22);
    assert_eq!(attr_entries_for_mask(1 << 27).count(), 14);
    assert_eq!(attr_entries_for_mask(1 << 3).count(), 0, "缺位 3");
    assert_eq!(attr_entries_for_mask(1 << 26).count(), 0, "缺位 26");
    assert_eq!(
        attr_entries_for_mask(u32::MAX).count(),
        170,
        "全掩码含全部别名条目"
    );

    // 注册序保持（首条即注册表第 4 条 token 0x117）。
    let bit1: Vec<u32> = attr_entries_for_mask(1 << 1).map(|e| e.token).collect();
    assert_eq!(bit1.first(), Some(&0x117));

    // 抽样锚：位 16 恰 5 条，含 {token 0x197, fnA 0x6f089870, valB=1}。
    let m16: Vec<&AttrEntry> = attr_entries_for_mask(1 << 16).collect();
    assert_eq!(m16.len(), 5);
    assert!(m16
        .iter()
        .any(|e| e.token == 0x197 && e.handler_va == 0x6f08_9870 && e.val_b == 1));
}
