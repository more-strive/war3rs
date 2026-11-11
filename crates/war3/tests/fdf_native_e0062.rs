//! E-0062 证据检查：语句级 6 槽派发面（静态表字节直读序+字典名权威——事实②
//! 勘误后形态）+ 66 档语料对拍（全量=顶层+嵌套双源口径）。
//!
//! 期望值取自静态表 0x6f956690 六行字节直读、关键字字典 0x6f958634（列值=
//! token+1）与 E-0010/E-0023/E-0042 语料锚，不从实现输出倒推。语料缺失/计数
//! 不符=红。

mod common;

use common::sha256;
use std::path::Path;
use war3::fdf::dfa::Dfa;
use war3::fdf::native::{
    count_of, dispatch, statement_counts, StatementKind, StatementSlot, STATEMENT_SLOTS,
    STATEMENT_TABLE_VA, TABLE_OBJECT_VA,
};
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
const WAR3_MPQ_SHA256_8: &str = "0516a94a";

const TEMPLATE_DOCS: [&str; 3] = [
    "UI\\FrameDef\\Glue\\StandardTemplates.fdf",
    "UI\\FrameDef\\UI\\EscMenuTemplates.fdf",
    "UI\\FrameDef\\Glue\\BattleNetTemplates.fdf",
];

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// 测试辅助消噪：把 `/*...*/` 块注释与 `//...` 行注释替换为等长空格（保字节
/// 偏移）。**非原版行为声明**——原版注释跳段 FUN_6f06d610 未取证复刻
/// （E-0086 头注），语句 token 在注释体内会产噪声（实测 Frame +41）。
fn strip_comments(data: &[u8]) -> Vec<u8> {
    let mut out = data.to_vec();
    let mut i = 0;
    while i + 1 < out.len() {
        if out[i] == b'/' && out[i + 1] == b'*' {
            let mut j = i + 2;
            while j + 1 < out.len() && !(out[j] == b'*' && out[j + 1] == b'/') {
                j += 1;
            }
            let end = (j + 2).min(out.len());
            for b in &mut out[i..end] {
                if *b != b'\n' {
                    *b = b' ';
                }
            }
            i = end;
        } else if out[i] == b'/' && out[i + 1] == b'/' {
            let mut j = i;
            while j < out.len() && out[j] != b'\n' {
                out[j] = b' ';
                j += 1;
            }
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

/// ① 常量面对表（静态表 0x6f956690 字节直读序 + 字典名权威——E-0062 事实②
/// 勘误：0x118-0x11a/0x120 语义名重排，三薄包装新锚）。
#[test]
fn statement_table_matches_static_bytes() {
    assert_eq!(STATEMENT_TABLE_VA, 0x6f95_6690);
    assert_eq!(TABLE_OBJECT_VA, 0x6fb_b8a7c);
    let expect: [(u32, StatementKind, Option<u32>, u32); 6] = [
        (
            0x118,
            StatementKind::StringList,
            Some(0x6f06_0bd0),
            0x6f06_0bd0,
        ),
        (0x117, StatementKind::Frame, Some(0x6f06_0e30), 0x6f07_c2b0),
        (
            0x119,
            StatementKind::Texture,
            Some(0x6f06_0e50),
            0x6f07_c990,
        ),
        (0x11a, StatementKind::String, Some(0x6f06_0e60), 0x6f07_b770),
        (
            0x120,
            StatementKind::Backdrop,
            Some(0x6f06_0e70),
            0x6f07_b2c0,
        ),
        (
            0x11b,
            StatementKind::IncludeFile,
            Some(0x6f06_0e80),
            0x6f06_0e80,
        ),
    ];
    for (slot, e) in STATEMENT_SLOTS.iter().zip(expect) {
        assert_eq!((slot.token, slot.kind, slot.entry_va, slot.body_va), e);
    }
    let mut toks: Vec<u32> = STATEMENT_SLOTS
        .iter()
        .map(|s: &StatementSlot| s.token)
        .collect();
    toks.sort();
    toks.dedup();
    assert_eq!(toks.len(), 6);
}

/// ② 派发语义（E-0062 事实③：键=token；未命中=None=解析终止）。
#[test]
fn dispatch_semantics() {
    assert_eq!(dispatch(0x117), Some(StatementKind::Frame));
    assert_eq!(dispatch(0x118), Some(StatementKind::StringList));
    assert_eq!(dispatch(0x119), Some(StatementKind::Texture));
    assert_eq!(dispatch(0x11a), Some(StatementKind::String));
    assert_eq!(dispatch(0x11b), Some(StatementKind::IncludeFile));
    assert_eq!(dispatch(0x120), Some(StatementKind::Backdrop));
    for t in [0x1eau32, 0x102, 0x100, 0x116, 0x121, 0x7b] {
        assert_eq!(dispatch(t), None, "token 0x{t:x} 未注册");
    }
    let counts = statement_counts(&[0x117, 0x102, 0x117, 0x11b, 0x1ea, 0x117]);
    assert_eq!(count_of(&counts, StatementKind::Frame), 3);
    assert_eq!(count_of(&counts, StatementKind::IncludeFile), 1);
    assert_eq!(count_of(&counts, StatementKind::StringList), 0);
}

/// ③ 66 档语料对拍（全量=顶层+嵌套双源；注释消噪预处理后）。
#[test]
fn corpus_66_statement_anchors() {
    let data = std::fs::read(Path::new(GAME_DLL)).expect("Game.dll 读取失败");
    assert_eq!(hex(&sha256(&data)), GAME_DLL_SHA256);
    let pe = PeImage::parse(&data).expect("PE 解析失败");
    let dfa = Dfa::from_pe(&pe).expect("dfa 七表装载失败");

    let mpq = Path::new(WAR3_MPQ);
    assert!(mpq.exists(), "缺基准语料 war3.mpq");
    let mpq_bytes = std::fs::read(mpq).unwrap();
    assert_eq!(&hex(&sha256(&mpq_bytes))[..8], WAR3_MPQ_SHA256_8);

    let crypt = CryptTable::new();
    let mut arch = Archive::open(mpq).expect("归档打开失败");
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

    let mut totals = [0usize; 6];
    for name in &names {
        let doc = arch
            .read_file(&crypt, name.as_bytes())
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let clean = strip_comments(&doc);
        let lex = dfa.tokenize(&clean);
        let tokens: Vec<u32> = lex
            .tokens
            .iter()
            .filter_map(|sp| sp.token(&clean))
            .collect();
        let counts = statement_counts(&tokens);
        for i in 0..6 {
            totals[i] += counts[i];
        }
    }
    // 全量（顶层+嵌套容器）：IncludeFile=57 与 E-0042 顶层锚全等（该语句无嵌套
    // 形态）；其余全量为本刀实测登记（顶层锚见 E-0010/E-0023：Frame 281、
    // Texture 7、String 17、StringList 3——差值即块内嵌套容器书写）；Backdrop
    // 语料零出现（E-0062 未决①张力定案：0x120 字典名=Backdrop）。
    assert_eq!(
        count_of(&totals, StatementKind::Frame),
        1812,
        "Frame 全量（顶层 281〔E-0023 锚〕+嵌套 1531）"
    );
    assert_eq!(
        count_of(&totals, StatementKind::IncludeFile),
        57,
        "IncludeFile = E-0042 57 条锚（无嵌套形态）"
    );
    assert_eq!(
        count_of(&totals, StatementKind::StringList),
        3,
        "StringList = E-0010 顶层锚全等（无嵌套书写）"
    );
    assert_eq!(
        count_of(&totals, StatementKind::Texture),
        31,
        "Texture 全量（顶层 7〔E-0010 锚〕+嵌套 24）"
    );
    assert_eq!(
        count_of(&totals, StatementKind::String),
        63,
        "String 全量（顶层 17〔E-0010 锚〕+嵌套 46）"
    );
    assert_eq!(
        count_of(&totals, StatementKind::Backdrop),
        0,
        "Backdrop 语料零出现"
    );
}
