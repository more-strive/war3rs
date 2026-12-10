//! E-0086/E-0050 证据检查：原版词法器 DFA 表驱动转录 × 冻结档/语料互证。
//!
//! 期望值全部取自已登记证据，转录错位或语料缺失即红、不跳过：
//! - `evidence/summaries/e0050-fdf-tables.txt`（E-0050 七表物理面：RVA/项数/非零/值域）
//! - `evidence/summaries/e0057-lexer-dfa.txt`（E-0086 契约闭合摘要：176/176 断言——
//!   转移/接受规则、232-case 阶梯含 7 交换点、154 名三角回环、语句 6 槽 token、
//!   66 档语料锚：总 token 73972/字典覆盖关键字 7232 处零失配/死点 30 全归因/
//!   类直方图 top12/特殊类逐类计数）
//! - E-0079（`framedef::ATTR_DICT_*`：字典 78×24B×3 槽，列值=词法 token+1）

mod common;

use common::sha256;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use war3::fdf::dfa::{
    classes, token_of_class, Dfa, DfaSpan, ACCEPT_COUNT, CHECK_COUNT, DEFAULT_COUNT, FAIL_STATE,
    LADDER_SWAP_POINTS, NEXT_COUNT, PACK_BOUND, ROWBASE_COUNT, TABLE_ACCEPT_RVA, TABLE_CHECK_RVA,
    TABLE_DEFAULT_RVA, TABLE_NEXT_RVA, TABLE_ROWBASE_RVA, TABLE_TOKEN_DESC_RVA, TOKEN_DESC_COUNT,
};
use war3::framedef::{ATTR_DICT_COUNT, ATTR_DICT_STRIDE, ATTR_DICT_VA};
use war3::mpq::{crypt::CryptTable, Archive};
use war3::pe::PeImage;

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const WAR3_MPQ: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/war3.mpq"
);
/// war3.mpq sha256 前 8（E-0042 登记）。
const WAR3_MPQ_SHA256_8: &str = "0516a94a";

/// 语料外的 3 个模板档（E-0010 §模板闭包；与 fdf_e0010 同名单）。
const TEMPLATE_DOCS: [&str; 3] = [
    "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
    "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
    "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
];

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// 装载冻结 Game.dll（sha256 断言）并解析 PE。测试一次性装档，直接泄漏页换
/// 'static 借用（进程退出统一回收，释放顺序无关）。
fn load_game_pe() -> PeImage<'static> {
    let data: &'static [u8] = Box::leak(
        std::fs::read(Path::new(GAME_DLL))
            .unwrap_or_else(|e| panic!("读不到 {GAME_DLL}: {e}"))
            .into_boxed_slice(),
    );
    assert_eq!(hex(&sha256(data)), GAME_DLL_SHA256, "Game.dll sha256 基线");
    PeImage::parse(data).expect("Game.dll PE 解析失败")
}

/// 字典 78 条 × 3 槽装载（E-0079 布局：{名指针@+j*8, 列值@+j*8+4}，j=0..2）。
fn load_dict<'p>(pe: &'p PeImage<'p>) -> Vec<[(&'p str, u32); 3]> {
    let dict_rva = ATTR_DICT_VA - pe.image_base();
    let mut out = Vec::new();
    for k in 0..ATTR_DICT_COUNT {
        let base = dict_rva + k * ATTR_DICT_STRIDE;
        let mut slots: [(&str, u32); 3] = [("", 0); 3];
        for (j, slot) in slots.iter_mut().enumerate() {
            let j = j as u32;
            let name_ptr = pe.read_u32(base + j * 8).expect("字典名指针越界");
            let col = pe.read_u32(base + j * 8 + 4).expect("字典列值越界");
            let name = pe
                .cstr(name_ptr - pe.image_base(), 64)
                .unwrap_or_else(|| panic!("字典条目 {k} 槽 {j} 名指针 0x{name_ptr:x} 不可读"));
            *slot = (name, col);
        }
        out.push(slots);
    }
    out
}

// ---------- 1. 七表物理面（E-0050 登记值逐项相等） ----------

#[test]
fn tables_load_with_e0050_physical_face() {
    let pe = load_game_pe();
    let dfa = Dfa::from_pe(&pe).expect("七表装载失败");

    // {表 RVA, 项数, 非零计数} == E-0050 登记表
    let faces: [(u32, usize, usize, &[u32]); 6] = [
        (
            TABLE_TOKEN_DESC_RVA,
            TOKEN_DESC_COUNT,
            1976,
            dfa.token_desc(),
        ),
        (TABLE_ACCEPT_RVA, ACCEPT_COUNT, 1777, dfa.accept()),
        (TABLE_NEXT_RVA, NEXT_COUNT, 2711, dfa.next()),
        (TABLE_CHECK_RVA, CHECK_COUNT, 2617, dfa.check()),
        (TABLE_DEFAULT_RVA, DEFAULT_COUNT, 1778, dfa.default()),
        (TABLE_ROWBASE_RVA, ROWBASE_COUNT, 1778, dfa.rowbase()),
    ];
    for (rva, count, nonzero, table) in faces {
        assert_eq!(table.len(), count, "表 0x{rva:x} 项数");
        assert_eq!(
            table.iter().filter(|&&v| v != 0).count(),
            nonzero,
            "表 0x{rva:x} 非零计数 != E-0050 登记"
        );
    }
    assert_eq!(dfa.check()[0], 0xFFFF_FFFF, "D[0]==0xffffffff（E-0050）");
    assert_eq!(dfa.rowbase()[4], 0x897, "F[4]==0x897 首个≥0x800（E-0050）");
    assert_eq!(
        *dfa.rowbase().iter().max().unwrap(),
        PACK_BOUND,
        "max(F)==0xa97（E-0050）"
    );
    assert_eq!(
        dfa.accept_mask(),
        &[1, 2, 4, 8, 16, 32, 64, 128],
        "G 掩码 8 字节（E-0050）"
    );
    assert_eq!(FAIL_STATE, 0x6F2, "失败态常量（E-0086/E-0050）");
}

// ---------- 2. token 阶梯（232 case + 7 交换点，E-0086 事实①） ----------

#[test]
fn ladder_232_cases_with_seven_swaps() {
    // 9..0x1c → 0x103..0x116 线性（20 case）
    for cls in 9u32..=0x1C {
        assert_eq!(
            token_of_class(cls, b'?'),
            Some(0x103 + (cls - 9)),
            "阶梯线性段 0x{cls:x}"
        );
    }
    // 0x1d..0x37 → 字节自身（27 类；token=字节非类 id）
    for b in 0x20u8..=0x7E {
        assert_eq!(
            token_of_class(0x30, b),
            Some(b as u32),
            "单字符类返字节自身"
        );
    }
    // 0x38..0x10b → 0x117..0x1ea 线性除 7 交换点（212 case）；两段合计 232 case
    let mut swaps = BTreeMap::new();
    for cls in 0x38u32..=0x10B {
        let linear = 0x117 + (cls - 0x38);
        let got = token_of_class(cls, b'?').expect("阶梯段类应命中");
        if got != linear {
            swaps.insert(cls, got);
        }
    }
    let swaps: Vec<(u32, u32)> = swaps.into_iter().collect();
    assert_eq!(
        swaps,
        LADDER_SWAP_POINTS.to_vec(),
        "非线性点恰 7 个交换（三组交换）"
    );
    assert_eq!(
        token_of_class(0x10B, b'?'),
        Some(0x1EA),
        "0x10b→0x1ea 标识符类"
    );
    // 特判族（E-0086 事实⑤）
    assert_eq!(
        token_of_class(classes::BLOCK_COMMENT, b'?'),
        None,
        "类 3 注释无 token"
    );
    assert_eq!(token_of_class(classes::STRING, b'"'), Some(0x102));
    for cls in [classes::INT_DEC, classes::INT_HEX, classes::INT_OCT] {
        assert_eq!(token_of_class(cls, b'0'), Some(0x100), "数值族→0x100");
    }
    assert_eq!(token_of_class(classes::FLOAT, b'.'), Some(0x101));
    // 类 0/1/2 = 伪码 default 分支：span 消费后回 LAB 重扫，**不出 token**
    // （E-0014 伪码在库；E-0187 对账）。若这里退回 Some(0x100)，0x100 就同时
    // 代表「空白」与「整型字面量」，ReadFloat（E-0085）会把空白当整数 0。
    for cls in [classes::WHITESPACE, classes::LINE_COMMENT, classes::BOM] {
        assert_eq!(
            token_of_class(cls, b' '),
            None,
            "类 {cls} 无 token（default 分支重扫，非 strtol→0x100 路径）"
        );
    }
    // 阶梯外类 → None（0x10c 起伪码 switch 无 case）
    assert_eq!(token_of_class(0x10C, b'?'), None);
    assert_eq!(token_of_class(0x1FF, b'?'), None);
}

// ---------- 2b. 比较站入值域判别（E-0187 对账，2026-12-10） ----------

/// E-0187 事实① 的六处 `cmp 0x100/0x101` 读的是**词法器 token 值**，不是 DFA
/// 类 id，也不是数字转换路径的产物：类 id 与 token 值必须能区分开。
///
/// 判读依据（在库）：`FUN_6f07f8b0` ReadFloat 伪码 `iVar1 = FUN_6f07fcf0(...)`
/// 后 `if (iVar1 == 0x101) … if (iVar1 == 0x100) …`（E-0085；字节层 `call`
/// 目标 0x6f07fcf0=NextValue，紧接 `3d 01 01 00 00`／`3d 00 01 00 00`）；
/// `FUN_6f07fdc0` TokenName `in_ECX < 0x100` 短表边界（E-0100 事实④）。
/// 空白/行注释类 id 是 0/1，而 0x100 是整型字面量的 **token**——两者不同域。
#[test]
fn comparison_site_input_domain_is_token_not_class() {
    let pe = load_game_pe();
    let dfa = Dfa::from_pe(&pe).expect("七表装载失败");

    // 空白串：类 id 0，无 token（default 分支）。
    let ws_src: &[u8] = b"  \r\n\t";
    let ws = dfa.walk(ws_src).expect("空白串应被接受");
    assert_eq!(
        ws.matched_class(),
        classes::WHITESPACE,
        "空白 span 类 id = 0（不是 token 0x100）"
    );
    let span = DfaSpan {
        class: ws.matched_class(),
        start: 0,
        len: ws.len,
    };
    assert_eq!(span.token(ws_src), None, "空白 span 无 token");

    // 行注释：类 id 1，无 token。
    let lc_src: &[u8] = b"// note\r";
    let lc = dfa.walk(lc_src).expect("行注释应被接受");
    assert_eq!(lc.matched_class(), classes::LINE_COMMENT, "行注释类 id = 1");
    let span = DfaSpan {
        class: lc.matched_class(),
        start: 0,
        len: lc.len,
    };
    assert_eq!(span.token(lc_src), None, "行注释 span 无 token");

    // 整数字面量：类 id 5（带符号十进制），token 0x100——比较站读的是后者。
    let int_src: &[u8] = b"100";
    let int = dfa.walk(int_src).expect("十进制字面量应被接受");
    assert_eq!(int.matched_class(), classes::INT_DEC, "十进制类 id = 5");
    assert_eq!(int.len, 3, "整串消费");
    let span = DfaSpan {
        class: int.matched_class(),
        start: 0,
        len: int.len,
    };
    assert_eq!(span.token(int_src), Some(0x100), "整型字面量 token = 0x100");

    // 浮点字面量：类 id 8，token 0x101。
    let flt_src: &[u8] = b"0.5";
    let flt = dfa.walk(flt_src).expect("浮点字面量应被接受");
    assert_eq!(flt.matched_class(), classes::FLOAT, "浮点类 id = 8");
    let span = DfaSpan {
        class: flt.matched_class(),
        start: 0,
        len: flt.len,
    };
    assert_eq!(span.token(flt_src), Some(0x101), "浮点字面量 token = 0x101");
}

// ---------- 3. 字典 78×3 槽 + 关键字名三角回环（E-0086 事实②③ + E-0079 布局） ----------

#[test]
fn dict_3pair_layout_and_keyword_triangle() {
    let pe = load_game_pe();
    let dfa = Dfa::from_pe(&pe).expect("七表装载失败");
    let dict = load_dict(&pe);
    assert_eq!(dict.len(), ATTR_DICT_COUNT as usize, "字典 78 条");

    // E-0079 面：234 槽列值域 0x101..0x1ea 严格连续 +1（列值=词法 token+1）
    let cols: Vec<u32> = dict
        .iter()
        .flat_map(|slots| slots.iter().map(|s| s.1))
        .collect();
    assert_eq!(cols.len(), 234, "234 槽");
    for (i, &c) in cols.iter().enumerate() {
        assert_eq!(c, 0x101 + i as u32, "列值严格连续 +1（槽 {i}）");
    }

    // E-0086 三角（77 条 + 1 标签行）：名 token = 本槽列值 − 1；条目 0 两名类 0x10b
    // （标签行）；槽 2 名同构（列值连续 + DFA 决定性，本刀复算面）
    let mut label_rows = 0usize;
    let mut ok_triplets = 0usize;
    for (k, slots) in dict.iter().enumerate() {
        let classes_of: Vec<u32> = slots
            .iter()
            .map(|s| {
                let m = dfa.walk(s.0.as_bytes()).expect("字典名 DFA 可达");
                m.matched_class()
            })
            .collect();
        if classes_of[0] == classes::IDENT || classes_of[1] == classes::IDENT {
            label_rows += 1;
            continue;
        }
        for (j, &cls) in classes_of.iter().enumerate() {
            assert_eq!(
                token_of_class(cls, b'?'),
                Some(slots[j].1 - 1),
                "条目 {k} 槽 {j} 名 token=列值−1"
            );
        }
        ok_triplets += 1;
    }
    assert_eq!(ok_triplets, 77, "77 条三角一致（E-0086）");
    assert_eq!(
        label_rows, 1,
        "恰 1 条标签行（E-0086；条目 0 两名类 0x10b）"
    );
    // 标签行位置锚：E-0086「154 名=78×2−条目0 标签对」⇒ 标签行=条目 0
    let label0 = dict[0];
    let cls = |name: &str| {
        dfa.walk(name.as_bytes())
            .expect("字典名 DFA 可达")
            .matched_class()
    };
    assert!(
        cls(label0[0].0) == classes::IDENT || cls(label0[1].0) == classes::IDENT,
        "条目 0 应为标签行"
    );

    // 关键字名回环：3 槽全名表 232 非标签名（E-0086 的 154 名 ⊂ 本集）全回环
    let tok2name: BTreeMap<u32, &str> = dict
        .iter()
        .flat_map(|slots| slots.iter())
        .map(|s| (s.1 - 1, s.0))
        .collect();
    let mut round_trip = 0usize;
    let mut ident_labels: Vec<&str> = Vec::new();
    for slots in &dict {
        for s in slots.iter() {
            let m = dfa.walk(s.0.as_bytes()).expect("关键字 DFA 可达");
            let cls = m.matched_class();
            if cls == classes::IDENT {
                ident_labels.push(s.0);
                continue; // 标签名（类 0x10b → token 0x1ea，非关键字域）
            }
            assert_eq!(m.len, s.0.len(), "关键字 {} 全串消费", s.0);
            let tk = token_of_class(cls, b'?').expect("关键字类在阶梯域");
            assert_eq!(
                tok2name.get(&tk).copied(),
                Some(s.0),
                "token 0x{tk:x} 字典名回环"
            );
            round_trip += 1;
        }
    }
    // 标签行=条目 0 三名全类 0x10b（3 槽视图：'Literal Long/Float/String'——E-0086 的
    // 2 槽读法只见其两名；234−3=231 非标签名全回环，E-0086 的 154 名 ⊂ 本集）
    assert_eq!(
        ident_labels,
        vec!["Literal Long", "Literal Float", "Literal String"],
        "标签行三名（条目 0，全类 0x10b）"
    );
    assert_eq!(round_trip, 231, "231 非标签名全回环（234−3 标签）");
}

/// 语句级 6 槽 token（E-0086 事实③，闭 E-0062 未决①）。
#[test]
fn stmt_six_slot_tokens() {
    let pe = load_game_pe();
    let dfa = Dfa::from_pe(&pe).expect("七表装载失败");
    let expect = [
        ("Frame", 0x117u32),
        ("StringList", 0x118),
        ("Texture", 0x119),
        ("String", 0x11A),
        ("IncludeFile", 0x11B),
        ("Layer", 0x18C),
    ];
    for (name, token) in expect {
        let m = dfa.walk(name.as_bytes()).expect("语句关键字 DFA 可达");
        assert_eq!(m.len, name.len(), "{name} 全串消费");
        assert_eq!(
            token_of_class(m.matched_class(), b'?'),
            Some(token),
            "{name} token"
        );
    }
}

/// INHERITS/WITHCHILDREN token 裁决锚：本转录实测 INHERITS=0x18a（类 0xab）、
/// WITHCHILDREN=0x18b（类 0xac）——类 0xab 经阶梯线性映射 0x117+(0xab−0x38)=0x18a，
/// 复现 E-0079 对 E-0086 摘要「0x16a/0x16b」誊写误的勘误（0x16b=Font 行 165；
/// E-0069 walk 类 0xab/0xac 合）。
#[test]
fn inherits_withchildren_tokens() {
    let pe = load_game_pe();
    let dfa = Dfa::from_pe(&pe).expect("七表装载失败");
    for (name, token, class) in [
        ("INHERITS", 0x18Au32, 0xABu32),
        ("WITHCHILDREN", 0x18Bu32, 0xACu32),
    ] {
        let m = dfa.walk(name.as_bytes()).expect("关键字 DFA 可达");
        assert_eq!(m.matched_class(), class, "{name} 类 id");
        assert_eq!(
            token_of_class(m.matched_class(), b'?'),
            Some(token),
            "{name} token"
        );
    }
}

// ---------- 4. 66 档语料全走查（E-0086 事实⑤⑥ 登记锚） ----------

#[test]
fn corpus_66_files_anchors() {
    let pe = load_game_pe();
    let dfa = Dfa::from_pe(&pe).expect("七表装载失败");
    let dict = load_dict(&pe);

    // 探针口径 tok2name：条目 1..78 槽 0/1 两名（名2=槽0列值、名1=列值−1），恰 154 名
    let mut tok2name_probe: BTreeMap<u32, &str> = BTreeMap::new();
    for slots in dict.iter().skip(1) {
        let c0 = slots[0].1;
        tok2name_probe.insert(c0, slots[1].0);
        tok2name_probe.insert(c0 - 1, slots[0].0);
    }
    assert_eq!(tok2name_probe.len(), 154, "探针口径 154 名");

    let mpq_path = Path::new(WAR3_MPQ);
    assert!(mpq_path.exists(), "缺基准语料 war3.mpq");
    let mpq_bytes = std::fs::read(mpq_path).unwrap();
    assert_eq!(
        &hex(&sha256(&mpq_bytes))[..8],
        WAR3_MPQ_SHA256_8,
        "war3.mpq sha256 前 8 == E-0042 登记"
    );

    let crypt = CryptTable::new();
    let mut arch = Archive::open(mpq_path).expect("归档打开失败");
    let toc = arch
        .read_file(&crypt, b"UI\\FrameDef\\FrameDef.toc")
        .expect("FrameDef.toc 抽取失败");
    let mut names: Vec<String> = std::str::from_utf8(&toc)
        .expect("toc 应为 ASCII")
        .split_whitespace()
        .map(str::to_string)
        .collect();
    assert_eq!(names.len(), 63, "toc 63 档");
    names.extend(TEMPLATE_DOCS.iter().map(|s| s.to_string()));
    assert_eq!(names.len(), 66, "63+3=66 档全装载");

    let mut total_tokens = 0usize;
    let mut covered_kw = 0usize;
    let mut gap_kw = 0usize;
    let mut kw_mismatch: Vec<(String, u32)> = Vec::new();
    let mut hist: BTreeMap<u32, usize> = BTreeMap::new();
    let mut dead_by_file: Vec<(String, Vec<usize>)> = Vec::new();

    for name in &names {
        let data = arch
            .read_file(&crypt, name.as_bytes())
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let lex = dfa.tokenize(&data);
        total_tokens += lex.tokens.len();
        for span in &lex.tokens {
            *hist.entry(span.class).or_default() += 1;
            if let Some(tk) = span.token(&data) {
                if (0x103..=0x1E9).contains(&tk) && span.class != classes::IDENT {
                    match tok2name_probe.get(&tk) {
                        Some(dict_name) => {
                            covered_kw += 1;
                            if dict_name.as_bytes() != span.text(&data) {
                                kw_mismatch.push((name.clone(), tk));
                            }
                        }
                        None => gap_kw += 1, // 探针口径外 token（未编名），登记 E-0091 记录
                    }
                }
            }
        }
        dead_by_file.push((name.clone(), lex.dead));
    }

    // 登记锚（E-0086 事实⑤⑥）
    assert_eq!(total_tokens, 73_972, "66 档全量 token 总数");
    assert!(
        kw_mismatch.is_empty(),
        "字典覆盖关键字零失配：{:?}（前 3 例）",
        {
            kw_mismatch.truncate(3);
            kw_mismatch
        }
    );
    assert_eq!(covered_kw, 7_232, "字典覆盖关键字处数（探针口径 154 名）");
    println!("gap_kw（探针口径外 token 处数，登记 E-0091）= {gap_kw}");
    // 特殊类逐类计数（E-0086 事实⑤）
    for (cls, want, label) in [
        (classes::WHITESPACE, 31_079, "类 0 空白"),
        (classes::LINE_COMMENT, 624, "类 1 行注释"),
        (classes::BOM, 3, "类 2 BOM"),
        (classes::INT_DEC, 114, "类 5 十进制"),
        (classes::INT_HEX, 0, "类 6 十六进制"),
        (classes::INT_OCT, 122, "类 7 八进制形"),
        (classes::FLOAT, 4_963, "类 8 浮点"),
    ] {
        assert_eq!(
            hist.get(&cls).copied().unwrap_or(0),
            want,
            "{label} 语料计数"
        );
    }
    assert_eq!(
        hist.get(&classes::STRING).copied().unwrap_or(0),
        9_245,
        "类 4 串语料计数"
    );
    // 类直方图 top12（E-0086 摘要第三节，逐类精确计数）
    for (cls, count) in [
        (0x24u32, 11_071usize),
        (0x1f, 1_954),
        (0x20, 1_954),
        (0x38, 1_853),
        (0xab, 1_298),
        (0xd9, 1_040),
        (0x10b, 1_000),
        (0xdf, 538),
    ] {
        assert_eq!(
            hist.get(&cls).copied().unwrap_or(0),
            count,
            "直方图类 0x{cls:x}"
        );
    }
    // 死点恰 30 处、全在 GlobalStrings.fdf、100% 紧随内嵌引号终止的类 4 串
    let dead_all: Vec<(&str, &Vec<usize>)> = dead_by_file
        .iter()
        .filter(|(_, d)| !d.is_empty())
        .map(|(n, d)| (n.as_str(), d))
        .collect();
    assert_eq!(dead_all.len(), 1, "死点只在单档（GlobalStrings.fdf）");
    let (dead_name, dead_pos) = dead_all[0];
    assert!(
        dead_name.ends_with("GlobalStrings.fdf"),
        "死点档名 {dead_name}"
    );
    assert_eq!(dead_pos.len(), 30, "死点总数 30");

    let data = arch.read_file(&crypt, dead_name.as_bytes()).unwrap();
    let lex = dfa.tokenize(&data);
    let mut deadset: BTreeSet<usize> = lex.dead.iter().copied().collect();
    let mut attributed = 0usize;
    for sp in &lex.spans {
        let prev = Some((sp.class, sp.start, sp.len));
        let mut p = sp.start + sp.len;
        while deadset.remove(&p) {
            if let Some((cls, st, ln)) = prev {
                if cls == classes::STRING && data[st + ln - 1] == 0x22 {
                    attributed += 1;
                }
            }
            p += 1;
        }
    }
    assert_eq!(attributed, 30, "死点 100% 归因于内嵌引号提前收串的类 4 串");
}
