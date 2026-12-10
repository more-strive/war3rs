//! E-0086 认领面（未决⑤消费面 + 前端切换）证据检查：
//! `fdf::frontend`（DFA tokenizer → Parser 桥）× 66 档语料等价 + 类 0/1 过滤面。
//!
//! 期望值全部取自已登记证据，错位即红、不跳过：
//! - E-0086（e0086.md）：事实⑤类 0/1/2 计数与 token 0x100 路径、事实⑥死点 30
//!   全归因、块注释 20、适用范围与未决④⑤；
//! - E-0091（fdf::dfa 转录锚）：66 档原始 tokenize 总 token 73972；
//! - E-0010（fdf_e0010.rs 同口径计数锚）：57/281/7/17/3/861/305/164/未闭合 0；
//! - 既有 `fdf::lexer` 路径（E-0010/E-0023 语料归纳面）作为等价基线。
//!
//! **等价性结论面**（本刀实测登记）：66 档中 65 档 token 流（token+行号）与
//! lexer 路径逐项全等；唯一差异 = GlobalStrings.fdf（E-0086 事实⑥登记面：
//! 内嵌引号提前收串 + 30 死点尾巴，lexer 按 E-0010 口径吸收为标识符、
//! 前端按登记重构口径跳过），Document 差异恰收敛于 WEB_WARNING_LADDER_MAC
//! 一条 StringList 条目的值形。

mod common;

use common::sha256;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use war3::fdf::dfa::{classes, token_of_class, Dfa};
use war3::fdf::frontend::{
    self, FrontendErrorKind, LITERAL_FLOAT_TOKEN, LITERAL_INT_TOKEN, NON_GRAMMAR_CLASSES,
    NUMERIC_LITERAL_TOKENS,
};
use war3::fdf::lexer::{self, Token};
use war3::fdf::{self, ElementKind, Entry, Stmt, Value};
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

/// E-0086 事实⑤登记的原始 tokenize 口径类计数（dfa::tokenize 全文走查，
/// 含块注释体内 span；对照用——前端桥口径见 `frontend_class01_filter_face`）。
const RAW_CLASS_COUNTS: [(u32, usize); 3] = [
    (classes::WHITESPACE, 31_079),
    (classes::LINE_COMMENT, 624),
    (classes::BOM, 3),
];
/// 前端桥口径丢弃计数（块注释跳段桥消费区内不再产出 span）：
/// 类 0 31079−849、类 1 624−5（849/5 = 20 处块注释体内的空白/行注释 span）。
const FRONTEND_DROPPED_COUNTS: [(u32, usize); 3] = [
    (classes::WHITESPACE, 30_230),
    (classes::LINE_COMMENT, 619),
    (classes::BOM, 3),
];
/// 前端桥口径全量 token 总数 = 原始 73972 − 丢弃 30852 − 块注释体内噪声 1990。
const FRONTEND_TOTAL_TOKENS: usize = 41_130;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn load_dfa() -> Dfa {
    let data = std::fs::read(Path::new(GAME_DLL)).expect("读不到 Game.dll");
    assert_eq!(hex(&sha256(&data)), GAME_DLL_SHA256, "Game.dll sha256 基线");
    let pe = PeImage::parse(&data).expect("Game.dll PE 解析失败");
    Dfa::from_pe(&pe).expect("七表装载失败")
}

/// 66 档语料装载（toc 63 + 3 模板档；war3.mpq sha256 前 8 断言）。
fn load_corpus(arch: &mut Archive, crypt: &CryptTable) -> Vec<String> {
    let mpq_bytes = std::fs::read(Path::new(WAR3_MPQ)).expect("缺基准语料 war3.mpq");
    assert_eq!(
        &hex(&sha256(&mpq_bytes))[..8],
        WAR3_MPQ_SHA256_8,
        "war3.mpq sha256 前 8 == E-0042 登记"
    );
    let toc = arch
        .read_file(crypt, b"UI\\FrameDef\\FrameDef.toc")
        .expect("FrameDef.toc 抽取失败");
    let mut names: Vec<String> = std::str::from_utf8(&toc)
        .expect("toc 应为 ASCII")
        .split_whitespace()
        .map(str::to_string)
        .collect();
    assert_eq!(names.len(), 63, "toc 63 档");
    names.extend(TEMPLATE_DOCS.iter().map(|s| s.to_string()));
    assert_eq!(names.len(), 66, "63+3=66 档全装载");
    names
}

// ---------- 1. 66 档语料等价性 + E-0010 计数锚 ----------

/// E-0010 §顶层统计的同构收集器（与 fdf_e0010.rs 同口径）。
struct Stats {
    includes: usize,
    top_frames: usize,
    top_textures: usize,
    top_strings: usize,
    string_lists: usize,
    stringlist_entries: usize,
    frame_types: BTreeMap<String, usize>,
    tpl_def: BTreeSet<String>,
    tpl_ref: BTreeSet<String>,
}

fn collect_block(block: &fdf::Block, st: &mut Stats) {
    for e in &block.entries {
        match e {
            Entry::Layer { body, .. } => collect_block(body, st),
            Entry::Frame(f) => {
                st.frame_types
                    .entry(f.kind.clone())
                    .and_modify(|c| *c += 1)
                    .or_insert(1);
                if let Some(inh) = &f.inherits {
                    st.tpl_ref.insert(inh.template.clone());
                }
                collect_block(&f.body, st);
            }
            Entry::Element(el) => {
                if let Some(inh) = &el.inherits {
                    st.tpl_ref.insert(inh.template.clone());
                }
                collect_block(&el.body, st);
            }
            Entry::Property { .. } => {}
        }
    }
}

fn collect(doc: &fdf::Document, st: &mut Stats) {
    for s in &doc.stmts {
        match s {
            Stmt::IncludeFile { .. } => st.includes += 1,
            Stmt::Frame(f) => {
                st.top_frames += 1;
                st.frame_types
                    .entry(f.kind.clone())
                    .and_modify(|c| *c += 1)
                    .or_insert(1);
                st.tpl_def.insert(f.name.clone());
                if let Some(inh) = &f.inherits {
                    st.tpl_ref.insert(inh.template.clone());
                }
                collect_block(&f.body, st);
            }
            Stmt::Template(t) => {
                match t.kind {
                    ElementKind::Texture => st.top_textures += 1,
                    ElementKind::String => st.top_strings += 1,
                }
                if let Some(n) = &t.name {
                    st.tpl_def.insert(n.clone());
                }
                if let Some(inh) = &t.inherits {
                    st.tpl_ref.insert(inh.template.clone());
                }
                collect_block(&t.body, st);
            }
            Stmt::StringList(entries) => {
                st.string_lists += 1;
                st.stringlist_entries += entries.len();
            }
        }
    }
}

#[test]
fn frontend_corpus_equivalence_and_e0010_anchors() {
    let dfa = load_dfa();
    let crypt = CryptTable::new();
    let mut arch = Archive::open(Path::new(WAR3_MPQ)).expect("归档打开失败");
    let names = load_corpus(&mut arch, &crypt);

    let mut st = Stats {
        includes: 0,
        top_frames: 0,
        top_textures: 0,
        top_strings: 0,
        string_lists: 0,
        stringlist_entries: 0,
        frame_types: BTreeMap::new(),
        tpl_def: BTreeSet::new(),
        tpl_ref: BTreeSet::new(),
    };
    let mut identical = 0usize;
    let mut globalstrings_seen = false;

    for name in &names {
        let data = arch
            .read_file(&crypt, name.as_bytes())
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let text = std::str::from_utf8(&data).unwrap_or_else(|e| panic!("{name}: {e}"));
        let lexer_toks = lexer::tokenize(text).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let lexed =
            frontend::lex(&dfa, &data).unwrap_or_else(|e| panic!("{name} 前端词法失败: {e:?}"));
        let doc = frontend::parse(&dfa, &data)
            .unwrap_or_else(|e| panic!("{name} 前端解析失败（验收硬锚 0 错）: {e:?}"));
        collect(&doc, &mut st);

        if name.ends_with("GlobalStrings.fdf") {
            globalstrings_seen = true;
            // 唯一差异面（E-0086 事实⑥）：lexer 流恰多一个尾巴标识符。
            assert_eq!(
                lexer_toks.len(),
                lexed.tokens.len() + 1,
                "{name}: lexer 应恰多 1 token"
            );
            let removable: Vec<usize> = (0..lexer_toks.len())
                .filter(|&i| {
                    let mut c = lexer_toks.clone();
                    c.remove(i);
                    c == lexed.tokens
                })
                .collect();
            assert_eq!(
                removable,
                vec![2143],
                "{name}: 应恰一处移除即与前端流全等（含行号）"
            );
            assert_eq!(
                lexer_toks[2143].0,
                Token::Ident("连接到排行榜网页吗".to_string()),
                "{name}: lexer 多出的 token = E-0010 口径吸收的 zh-CN 尾巴"
            );
        } else {
            assert_eq!(
                lexer_toks, lexed.tokens,
                "{name}: token 流（token+行号）应与 lexer 路径全等"
            );
            identical += 1;
        }
        // Document 等价（GlobalStrings 的单条目差异面在下一测试单独裁决）
        let lexer_doc = fdf::parse(text).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        if !name.ends_with("GlobalStrings.fdf") {
            assert_eq!(lexer_doc, doc, "{name}: Document 应与 lexer 路径全等");
        }
    }
    assert!(globalstrings_seen, "语料应含 GlobalStrings.fdf");
    assert_eq!(identical, 65, "65/66 档 token 流全等");

    // E-0010 计数锚（与 fdf_e0010 同值：281 顶层帧/861 条目等）
    assert_eq!(st.includes, 57, "IncludeFile 总数");
    assert_eq!(st.string_lists, 3, "StringList 总数");
    assert_eq!(st.top_textures, 7, "顶层 Texture");
    assert_eq!(st.top_strings, 17, "顶层 String");
    assert_eq!(st.top_frames, 281, "顶层 Frame（63 档 128 + 3 模板档 153）");
    assert_eq!(st.stringlist_entries, 861, "StringList 条目数");
    assert_eq!(st.tpl_def.len(), 305, "模板/帧名定义数");
    assert_eq!(st.tpl_ref.len(), 164, "INHERITS 引用名数");
    let unclosed: Vec<_> = st.tpl_ref.difference(&st.tpl_def).collect();
    assert!(unclosed.is_empty(), "模板未闭合: {unclosed:?}");
    // 语料 23 帧型覆盖（模板档同名嵌套帧只增不减；与 fdf_e0010 同锚）
    for (kind, count) in [
        ("TEXT", 616),
        ("BACKDROP", 233),
        ("FRAME", 183),
        ("GLUETEXTBUTTON", 156),
        ("GLUECHECKBOX", 56),
        ("POPUPMENU", 35),
        ("TEXTBUTTON", 33),
        ("MENU", 27),
        ("EDITBOX", 24),
        ("BUTTON", 23),
        ("SCROLLBAR", 20),
        ("SPRITE", 19),
        ("SIMPLEFRAME", 18),
        ("HIGHLIGHT", 17),
        ("DIALOG", 15),
        ("SLIDER", 13),
        ("TEXTAREA", 11),
        ("GLUEBUTTON", 9),
        ("CONTROL", 8),
        ("SIMPLEBUTTON", 5),
        ("MODEL", 4),
        ("SIMPLESTATUSBAR", 4),
        ("SIMPLECHECKBOX", 1),
    ] {
        let got = st.frame_types.get(kind).copied().unwrap_or(0);
        assert!(got >= count, "帧型 {kind} 计数 {got} 低于语料锚 {count}");
    }
}

// ---------- 2. 类 0/1 过滤面（桥边界丢弃 + 未决⑤契约） ----------

#[test]
fn frontend_class01_filter_face() {
    let dfa = load_dfa();
    let crypt = CryptTable::new();
    let mut arch = Archive::open(Path::new(WAR3_MPQ)).expect("归档打开失败");
    let names = load_corpus(&mut arch, &crypt);

    // 契约面：非文法类恰为 0/1/2，三者**不产出 token**（原版 default 分支消费
    // span 后重扫——E-0014 伪码在库、E-0187 对账定案）；前端在桥边界丢弃与之
    // 行为等价，不是「按 token 编号过滤」。
    assert_eq!(
        NON_GRAMMAR_CLASSES,
        [classes::WHITESPACE, classes::LINE_COMMENT, classes::BOM]
    );
    for class in NON_GRAMMAR_CLASSES {
        assert_eq!(
            token_of_class(class, b' '),
            None,
            "类 {class} 不产出 token（与 0x100 整型字面量不同域）"
        );
    }
    // 字面量 token 域：0x100/0x101 属数值类，任何一层都不得丢弃。
    assert_eq!(
        NUMERIC_LITERAL_TOKENS,
        [LITERAL_INT_TOKEN, LITERAL_FLOAT_TOKEN]
    );
    for class in [classes::INT_DEC, classes::INT_HEX, classes::INT_OCT] {
        assert_eq!(
            token_of_class(class, b'0'),
            Some(LITERAL_INT_TOKEN),
            "类 {class} → 整型字面量 token"
        );
    }
    assert_eq!(
        token_of_class(classes::FLOAT, b'.'),
        Some(LITERAL_FLOAT_TOKEN),
        "类 8 → 浮点字面量 token"
    );

    let mut dropped: BTreeMap<u32, usize> = BTreeMap::new();
    let mut total_tokens = 0usize;
    let mut dead_by_file: Vec<(String, usize)> = Vec::new();
    let mut blocks = 0usize;
    let mut bom_files = 0usize;
    for name in &names {
        let data = arch
            .read_file(&crypt, name.as_bytes())
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let lexed = frontend::lex(&dfa, &data).unwrap();
        total_tokens += lexed.tokens.len();
        for (&cls, &n) in &lexed.dropped_by_class {
            *dropped.entry(cls).or_default() += n;
        }
        blocks += lexed.block_comments;
        dead_by_file.push((name.clone(), lexed.dead_bytes));
        if data.starts_with(&[0xEF, 0xBB, 0xBF]) {
            bom_files += 1;
            assert_eq!(
                lexed
                    .dropped_by_class
                    .get(&classes::BOM)
                    .copied()
                    .unwrap_or(0),
                1,
                "{name}: BOM 文件应恰丢 1 个类 2 span"
            );
        }
    }

    // 桥口径丢弃计数（差于原始口径的部分 = 块注释桥消费区内 span）
    for (cls, want) in FRONTEND_DROPPED_COUNTS {
        assert_eq!(
            dropped.get(&cls).copied().unwrap_or(0),
            want,
            "类 {cls} 桥口径丢弃计数"
        );
    }
    // 丢弃面只含非文法类 0/1/2（无他类被桥丢弃）
    let keys: Vec<u32> = dropped.keys().copied().collect();
    assert_eq!(keys, vec![0, 1, 2], "丢弃类集合恰为 {{0,1,2}}");
    // 原始口径对合（E-0086 事实⑤）：dfa::tokenize 全文计数含块注释体内 span
    let mut raw_counts: BTreeMap<u32, usize> = BTreeMap::new();
    for name in &names {
        let data = arch
            .read_file(&crypt, name.as_bytes())
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        for span in dfa.tokenize(&data).tokens {
            *raw_counts.entry(span.class).or_default() += 1;
        }
    }
    for (cls, raw_want) in RAW_CLASS_COUNTS {
        let bridge = dropped.get(&cls).copied().unwrap_or(0);
        let raw = raw_counts.get(&cls).copied().unwrap_or(0);
        assert!(raw >= bridge, "类 {cls} 原始口径应 ≥ 桥口径");
        assert_eq!(raw, raw_want, "类 {cls} 原始口径 == E-0086 事实⑤登记");
    }
    // 死点：恰 30、全在 GlobalStrings.fdf（E-0086 事实⑥）
    let with_dead: Vec<&(String, usize)> = dead_by_file.iter().filter(|(_, d)| *d > 0).collect();
    assert_eq!(with_dead.len(), 1, "死点只在单档");
    assert!(
        with_dead[0].0.ends_with("GlobalStrings.fdf"),
        "死点档名 {}",
        with_dead[0].0
    );
    assert_eq!(with_dead[0].1, 30, "死点总数 30");
    // 块注释桥：20 处（E-0086 事实⑤类 3 计数）
    assert_eq!(blocks, 20, "块注释 opener 消费数");
    assert_eq!(bom_files, 3, "BOM 文件数（3 档文件头）");
    // 前端桥口径全量 token 总数（对合：73972 − 30852 丢弃 − 1990 块内噪声）
    assert_eq!(total_tokens, FRONTEND_TOTAL_TOKENS, "前端 token 总数");
}

// ---------- 3. GlobalStrings 差异面：恰收敛于一条 StringList 条目 ----------

#[test]
fn frontend_globalstrings_difference_confined_to_registered_face() {
    let dfa = load_dfa();
    let crypt = CryptTable::new();
    let mut arch = Archive::open(Path::new(WAR3_MPQ)).expect("归档打开失败");
    let data = arch
        .read_file(&crypt, b"UI\\FrameDef\\GlobalStrings.fdf")
        .expect("GlobalStrings.fdf 抽取失败");
    let text = std::str::from_utf8(&data).unwrap();
    let lexer_doc = fdf::parse(text).unwrap();
    let frontend_doc = frontend::parse(&dfa, &data).unwrap();
    assert_ne!(lexer_doc, frontend_doc, "差异面应存在（E-0086 事实⑥）");

    // 双侧定位 WEB_WARNING_LADDER_MAC 条目
    fn find(doc: &fdf::Document) -> &war3::fdf::StringListEntry {
        for s in &doc.stmts {
            if let Stmt::StringList(entries) = s {
                if let Some(e) = entries.iter().find(|e| e.ident == "WEB_WARNING_LADDER_MAC") {
                    return e;
                }
            }
        }
        panic!("WEB_WARNING_LADDER_MAC 条目缺席");
    }
    let a = find(&lexer_doc);
    let b = find(&frontend_doc);
    // lexer 路径（E-0010 口径）：提前收串 + 尾巴吸收为标识符 → 2 值（E-0111
    // 登记的 unresolved 面：fdf_tree_e0116 断言 unresolved 恰此一条）。
    assert_eq!(
        a.values,
        vec![
            Value::Str(
                "你已经点击了一个网络链接。|N|N如果你选择继续，魔兽争霸三将会最小化而且你的网络浏览器将会被开启|N|N"
                    .to_string()
            ),
            Value::Ident("连接到排行榜网页吗".to_string()),
        ],
        "lexer 路径值形"
    );
    // DFA 前端（登记重构口径）：同一提前收串 + 30 死点跳过 → 1 值（截断串）
    assert_eq!(
        b.values,
        vec![Value::Str(
            "你已经点击了一个网络链接。|N|N如果你选择继续，魔兽争霸三将会最小化而且你的网络浏览器将会被开启|N|N"
                .to_string()
        )],
        "前端路径值形（截断串）"
    );

    // Document 差异恰收敛于该条值形：把前端条目值替换为 lexer 值后应全等。
    let mut patched = frontend_doc.clone();
    'outer: for s in &mut patched.stmts {
        if let Stmt::StringList(entries) = s {
            for e in entries {
                if e.ident == "WEB_WARNING_LADDER_MAC" {
                    e.values = a.values.clone();
                    break 'outer;
                }
            }
        }
    }
    assert_eq!(lexer_doc, patched, "差异应恰收敛于该条目的值形");
}

// ---------- 4. 前端错误面（文法外字节） ----------

#[test]
fn frontend_rejects_non_grammar_punct_byte() {
    let dfa = load_dfa();
    // `.` 为单字符类 0x25（token=字节自身，E-0086 阶梯），不在 FDF 文法标点集
    // { } , 内 → 前端错误；与 lexer 路径（ASCII 未知字符报错）同向。
    let e = frontend::lex(&dfa, b"Frame . x").unwrap_err();
    assert_eq!(e.kind, FrontendErrorKind::UnexpectedByte(b'.'));
    assert_eq!(e.line, 1);
    // lexer 路径同错（等价面）
    assert!(lexer::tokenize("Frame . x").is_err());
}

// ---------- 4. 字面量不得被过滤（E-0187 对账：0x100/0x101 是文法值） ----------

/// 桥只丢非文法**类**（0/1/2），绝不按 token 编号丢：合成源含 BOM/空白/换行/
/// `//` 行注释与四种实际受支持的数字形（带符号十进制/十六进制/八进制形/浮点），
/// 非文法类零 token、四个数字全部成为 `Num`。
///
/// 判别力：若按 E-0187 事实① 的字面读法实现「token==0x100 即丢弃」，则
/// `100`/`0x10`/`010` 三枚整型字面量与浮点 `0.5` 会整体消失、文档值面全空——
/// 本向量就是该误读的回归锁。
#[test]
fn literal_tokens_survive_bridge() {
    let dfa = load_dfa();
    let src = "\u{feff}Frame \"F\" \"T\" {\n    Width 0.5,\n    Height 100, // note\n    Alpha 0x10,\n    X 010,\n}\n";
    let lexed = frontend::lex(&dfa, src.as_bytes()).expect("合成源词法失败");

    // 丢弃面恰为非文法类 0/1/2（BOM 1、行注释 1、空白若干），无他类被丢。
    let dropped_classes: Vec<u32> = lexed.dropped_by_class.keys().copied().collect();
    assert_eq!(
        dropped_classes,
        vec![classes::WHITESPACE, classes::LINE_COMMENT, classes::BOM],
        "桥只丢非文法类"
    );
    assert_eq!(
        lexed.dropped_by_class[&classes::BOM],
        1,
        "BOM 恰一 span（类 2）"
    );
    assert_eq!(
        lexed.dropped_by_class[&classes::LINE_COMMENT],
        1,
        "`//` 注释恰一 span（类 1）"
    );
    assert!(
        lexed.dropped_by_class[&classes::WHITESPACE] > 0,
        "空白/换行 span 在列（类 0）"
    );

    // 四种数字形全部进 token 流（文本取自合成源原文）。
    let nums: Vec<&str> = lexed
        .tokens
        .iter()
        .filter_map(|(t, _)| match t {
            Token::Num(s) => Some(s.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(
        nums,
        ["0.5", "100", "0x10", "010"],
        "数字字面量不得被任何一层按 token 编号过滤"
    );
    // 行注释文本不得漏成 token；死点不得出现。
    assert!(
        !lexed
            .tokens
            .iter()
            .any(|(t, _)| matches!(t, Token::Ident(s) if s == "note")),
        "行注释文本不得进入 token 流"
    );
    assert_eq!(lexed.dead_bytes, 0, "合成源无死点");
}

/// 收集 Document 内全部 `Value::Num` 文本（属性值 + 语句块内嵌层）。
fn collect_nums_block(block: &fdf::Block, out: &mut Vec<String>) {
    for e in &block.entries {
        match e {
            Entry::Layer { body, .. } => collect_nums_block(body, out),
            Entry::Frame(f) => collect_nums_block(&f.body, out),
            Entry::Element(el) => collect_nums_block(&el.body, out),
            Entry::Property { values, .. } => {
                for v in values {
                    if let Value::Num(s) = v {
                        out.push(s.clone());
                    }
                }
            }
        }
    }
}

fn collect_nums(doc: &fdf::Document) -> Vec<String> {
    let mut out = Vec::new();
    for s in &doc.stmts {
        match s {
            Stmt::Frame(f) => collect_nums_block(&f.body, &mut out),
            Stmt::Template(t) => collect_nums_block(&t.body, &mut out),
            Stmt::StringList(entries) => {
                for e in entries {
                    for v in &e.values {
                        if let Value::Num(s) = v {
                            out.push(s.clone());
                        }
                    }
                }
            }
            Stmt::IncludeFile { .. } => {}
        }
    }
    out
}

/// 真档验证：66 档语料里每个数字字面量 token 都落在属性值上（有效数字仍进入
/// 属性解析），且数字面覆盖与 E-0086 事实⑤ 的数值类计数同量级。
#[test]
fn corpus_numeric_literals_reach_attribute_values() {
    let dfa = load_dfa();
    let crypt = CryptTable::new();
    let mut arch = Archive::open(Path::new(WAR3_MPQ)).expect("归档打开失败");
    let names = load_corpus(&mut arch, &crypt);

    let mut files_with_nums = 0usize;
    let mut total_lex_nums = 0usize;
    let mut missing: Vec<(String, String)> = Vec::new();
    for name in &names {
        let data = arch
            .read_file(&crypt, name.as_bytes())
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let lexed = frontend::lex(&dfa, &data).unwrap();
        let lex_nums: Vec<String> = lexed
            .tokens
            .iter()
            .filter_map(|(t, _)| match t {
                Token::Num(s) => Some(s.clone()),
                _ => None,
            })
            .collect();
        let doc = frontend::parse(&dfa, &data).unwrap();
        let doc_nums: BTreeSet<String> = collect_nums(&doc).into_iter().collect();
        for n in &lex_nums {
            if !doc_nums.contains(n) {
                missing.push((name.clone(), n.clone()));
            }
        }
        if !lex_nums.is_empty() {
            files_with_nums += 1;
            total_lex_nums += lex_nums.len();
        }
    }
    assert!(
        missing.is_empty(),
        "数字字面量未进入属性值：{:?}（前 5 例）",
        {
            missing.truncate(5);
            missing
        }
    );
    // E-0086 事实⑤ 数值类原始计数 114+0+122+4963=5199（含块注释体内 span）；
    // 桥跳块注释后应少于该值、且远大于 0——语料级证明字面量未被过滤。
    assert!(
        total_lex_nums > 0 && total_lex_nums < 5_199,
        "前端数字 token 总数 {total_lex_nums} 应在 (0, 5199) 内（E-0086 事实⑤ 口径）"
    );
    assert!(
        files_with_nums >= 60,
        "含数字字面量的档数 {files_with_nums} 应 ≥60（66 档语料）"
    );
    println!(
        "前端数字 token：{total_lex_nums} 处 / {files_with_nums} 档（E-0086 事实⑤ 原始口径 5199）"
    );
}
