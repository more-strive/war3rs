//! E-0095 证据检查：ProfileInternal 文法层产品化（profile 模块）。
//!
//! 期望值来源：docs/evidence/e0055.md（六态语义/值切分/一键多值）、
//! e0058.md（分隔集终裁 SET={CR,LF,NUL}/值=整段可含空格/509 大小写不敏感/
//! 575 atoi）、e0021.md + e0025.md（AUGATEWAY 消费面 + bnserver-WAR3.ini
//! 语料实体：357B/sha256/VER=1001/数字键地址/ZONE 8,6,-9,-1/ENU 显示名）。
//! 语料回放同时闭合 E-0058 未决②（bnserver/realms 语料对拍）。
//! 语料缺失=红不跳过。

use war3::mpq::{Archive, CryptTable};
use war3::profile::{atoi, gateways, parse, server_list_version, Gateway};

const MPQ: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/war3.mpq"
);
const BNSERVER: &[u8] = b"BattleNet\\bnserver-WAR3.ini";

/// 语料回放（闭合 E-0058 未决②）：bnserver-WAR3.ini 全结构逐值相等。
#[test]
fn bnserver_corpus_replay() {
    let path = std::path::Path::new(MPQ);
    assert!(
        path.exists(),
        "缺基准语料 war3.mpq（scripts/fetch-testdata.sh）"
    );
    let crypt = CryptTable::new();
    let mut archive = Archive::open(path).expect("打开基准档");
    let data = archive.read_file(&crypt, BNSERVER).expect("bnserver 抽取");
    assert_eq!(data.len(), 357, "实长 357B（E-0025）");
    let doc = parse(&data);

    // 节序与节名（E-0025 实体：数字是键名，节名为服务器地址）。
    let names: Vec<&str> = doc.sections().iter().map(|s| s.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "Server List Version",
            "Server Gateways",
            "uswest.battle.net",
            "useast.battle.net",
            "asia.battle.net",
            "europe.battle.net"
        ],
        "节序/节名与语料不符"
    );
    // 条目计数：1 + 4 + 4×2 = 13；语义未决行零。
    let counts: Vec<usize> = doc.sections().iter().map(|s| s.entries().len()).collect();
    assert_eq!(counts, [1, 4, 2, 2, 2, 2]);
    assert!(doc.unparsed().is_empty(), "语料不得有未决形态行");
    // 逐值锚（含负 ZONE 与含空格括号的 ENU）。
    let ver = doc.section("Server List Version").unwrap();
    assert_eq!(ver.values("VER"), ["1001"]);
    let gw = doc.section("Server Gateways").unwrap();
    assert_eq!(gw.values("1"), ["uswest.battle.net"]);
    assert_eq!(gw.values("2"), ["useast.battle.net"]);
    assert_eq!(gw.values("3"), ["asia.battle.net"]);
    assert_eq!(gw.values("4"), ["europe.battle.net"]);
    let west = doc.section("uswest.battle.net").unwrap();
    assert_eq!(west.values("ZONE"), ["8"]);
    assert_eq!(west.values("ENU"), ["Lordaeron (U.S. West)"]);
    assert_eq!(
        doc.section("asia.battle.net").unwrap().values("ZONE"),
        ["-9"]
    );
    assert_eq!(
        doc.section("europe.battle.net").unwrap().values("ENU"),
        ["Northrend (Europe)"]
    );
    // AUGATEWAY 视图：VER 门 1000<1001 过，四网关逐字段相等（E-0025）。
    assert_eq!(server_list_version(&doc), Some(1001));
    let expect = [
        Gateway {
            index: 1,
            address: "uswest.battle.net".into(),
            zone: 8,
            enu: "Lordaeron (U.S. West)".into(),
        },
        Gateway {
            index: 2,
            address: "useast.battle.net".into(),
            zone: 6,
            enu: "Azeroth (U.S. East)".into(),
        },
        Gateway {
            index: 3,
            address: "asia.battle.net".into(),
            zone: -9,
            enu: "Kalimdor (Asia)".into(),
        },
        Gateway {
            index: 4,
            address: "europe.battle.net".into(),
            zone: -1,
            enu: "Northrend (Europe)".into(),
        },
    ];
    assert_eq!(gateways(&doc).as_deref(), Some(&expect[..]));
}

/// 文法：行首 `//` 注释跳过（508 前缀判定）；行中 `//` 属值内容（态5 消费
/// 至行尾，E-0058）。
#[test]
fn comment_line_start_only() {
    let doc = parse(b"// head note\r\n[a]\r\nk=v // tail is value\r\n");
    let a = doc.section("a").expect("节 [a] 丢失");
    assert_eq!(a.values("k"), ["v // tail is value"]);
    assert!(doc.unparsed().is_empty());
}

/// 文法：UTF-8 BOM 仅在缓冲起点跳过（E-0055 ③）；行中 BOM 属值内容。
#[test]
fn bom_skip_at_buffer_start_only() {
    let with_bom = b"\xef\xbb\xbf[s]\r\nk=1\r\n";
    let doc = parse(with_bom);
    assert_eq!(doc.section("s").expect("BOM 后节丢失").values("k"), ["1"]);
    let mid = parse(b"[s]\r\nk=\xef\xbb\xbfz\r\n");
    let v = mid.section("s").unwrap().values("k");
    assert_eq!(v.len(), 1);
    assert!(v[0].starts_with('\u{feff}'), "行中 BOM 应保留为值内容");
}

/// 文法：行尾集 {CR,LF,NUL}（E-0058 SET 终裁）；CRLF 单行尾；NUL 终止解析
/// （C 串口径）。
#[test]
fn eol_set_and_nul_termination() {
    assert_eq!(
        parse(b"[s]\nk=1\nj=2\n")
            .section("s")
            .unwrap()
            .entries()
            .len(),
        2,
        "LF 行尾"
    );
    assert_eq!(
        parse(b"[s]\rk=1\rj=2\r")
            .section("s")
            .unwrap()
            .entries()
            .len(),
        2,
        "CR 行尾"
    );
    assert_eq!(
        parse(b"[s]\r\nk=1\r\nj=2\r\n")
            .section("s")
            .unwrap()
            .entries()
            .len(),
        2,
        "CRLF 单行尾"
    );
    let doc = parse(b"[s]\rk=1\x00j=2\x00");
    let s = doc.section("s").unwrap();
    assert_eq!(s.entries().len(), 1, "NUL 后不得再解析");
    assert!(s.values("j").is_empty(), "NUL 后不得再解析");
}

/// 值切分 FUN_6f18bde0：逗号切分 + 双引号感知（引号段可含逗号且剥引号）+
/// 值整段可含空格（E-0058）。
#[test]
fn value_split_comma_and_quotes() {
    let doc = parse(b"[s]\r\na=1,2,3\r\nb=\"x,y\",z\r\nc=\r\nd=  spaced  \r\n");
    let s = doc.section("s").unwrap();
    assert_eq!(s.values("a"), ["1", "2", "3"], "逗号切分一键多值");
    assert_eq!(s.values("b"), ["x,y", "z"], "引号段含逗号且剥引号");
    assert_eq!(s.values("c"), [""], "空值=单空串 token");
    assert_eq!(s.values("d"), ["  spaced  "], "值整段保留空格（不裁剪）");
}

/// 509 `_strnicmp`：节/键查找大小写不敏感。
#[test]
fn lookup_case_insensitive() {
    let doc = parse(b"[Servers]\r\nVER=2\r\n");
    assert!(doc.section("SERVERS").is_some());
    assert!(doc.section("servers").is_some());
    assert_eq!(doc.section("SeRvErS").unwrap().value("ver", 0), Some("2"));
}

/// FUN_6f1897b0 按序号取值（+0x1c 链走 param_2 步取 +0x18 值）。
#[test]
fn multi_value_indexed_access() {
    let doc = parse(b"[s]\r\na=x,y,z\r\n");
    let s = doc.section("s").unwrap();
    assert_eq!(s.value("a", 0), Some("x"));
    assert_eq!(s.value("a", 1), Some("y"));
    assert_eq!(s.value("a", 2), Some("z"));
    assert_eq!(s.value("a", 3), None, "越界 None");
}

/// 未证处置可观测：无 `'='` 键行 / 无 `']'` 节头 / 无前导节的键行 →
/// Unparsed（不静默丢弃、不猜归属）。
#[test]
fn unparsed_lines_observable() {
    let doc = parse(b"nokey\r\n[nope\r\norphan=1\r\n[s]\r\nk=2\r\n");
    assert_eq!(
        doc.unparsed(),
        ["nokey", "[nope", "orphan=1"],
        "三种未决形态行须全部可观测"
    );
    assert_eq!(doc.section("s").unwrap().values("k"), ["2"]);
}

/// 575 atoi 语义（可选 `'-'`，前导空白跳过，非数字即止）。
#[test]
fn atoi_matches_storm_575() {
    assert_eq!(atoi("1001"), 1001);
    assert_eq!(atoi("-9"), -9);
    assert_eq!(atoi(" 12"), 12);
    assert_eq!(atoi("8x"), 8);
    assert_eq!(atoi("x"), 0);
    assert_eq!(atoi("-"), 0);
}

/// AUGATEWAY VER 门（E-0021：1000 < VER）与异常即止（异常处置语义未证，
/// 已提取前缀按序返回）。
#[test]
fn gateways_ver_gate_and_anomaly_stop() {
    let mk = |ver: &str, rest: &str| {
        parse(format!("[Server List Version]\r\nVER={ver}\r\n{rest}").as_bytes())
    };
    assert_eq!(gateways(&mk("999", "")), None, "VER=999 不过门");
    assert_eq!(gateways(&mk("1000", "")), None, "1000<1000 不过门");
    assert_eq!(
        gateways(&mk("1002", "")),
        None,
        "过门但无 [Server Gateways] 节=节缺失形态"
    );
    // 键 2 的节缺失 → 迭代即止，已提取前缀返回。
    let partial = mk(
        "1001",
        "[Server Gateways]\r\n1=a.b.net\r\n2=x.b.net\r\n[a.b.net]\r\nZONE=1\r\nENU=A\r\n",
    );
    let expect = [Gateway {
        index: 1,
        address: "a.b.net".into(),
        zone: 1,
        enu: "A".into(),
    }];
    assert_eq!(
        gateways(&partial).as_deref(),
        Some(&expect[..]),
        "异常即止保前缀"
    );
    // VER 节缺失 → None。
    assert_eq!(gateways(&parse(b"[Server Gateways]\r\n1=a\r\n")), None);
}
