//! E-0229 面1②③ 消费刀（对象数据班·刀F1）：SLK 状态机 + .db 读侧测试。
//!
//! 断言面（docs/evidence/e0229.md）：
//! - 真档语料（E-0044 生效链序抽取，登记实际档源）：Units\UnitData 族
//!   B 头声明值/表头行/条目列/数值格/E 终止/extent 在 0x61 stride 域内；
//! - 状态机合成样本：头门、B;X/Y（含 `;D0` 旁路子键容忍）、牛耕式
//!   续格（C 无 X 续列/无 X 无 Y 续格）、F 记录游标、引号剥离；
//! - 错误面：引擎码 -1000/-1001/-1002/-1005/-1006 逐码 + 产品侧
//!   ColOverflow/UnknownRecord/DuplicateValueKey；
//! - .db 合成往返（零 .db 语料，字节面验证沿留=E-0229 未决12 口径）：
//!   头两 u32 + 8B stride + 'S' 重定基 + getter 三型语义 + 截断面。
//!
//! 语料缺失/读取失败=测试红，不跳过（assetflow_e0157 惯例）。

mod common;

use common::sha256;
use war3::mpq::{Archive, CryptTable};
use war3::slk::{db_tag, parse_slk, DbError, SlkDoc, SlkError, HEADER_SIGNATURE, ROW_STRIDE};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
/// war3.mpq 档级哈希（crates/war3/src/mpq/mod.rs 登记值；四档链序取档
/// 时的身份门取实际命中档）。
const WAR3_MPQ_SHA256: &str = "0516a94a2b31ddbf63a305ee59c95e602eee817c1e7f4eb6d1968f522c74799c";

/// E-0044 生效链序（查找优先序；登记实际命中档）。
const ORDER: [&str; 4] = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"];

fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

fn read_effective(name: &str) -> (String, Vec<u8>) {
    let crypt = CryptTable::new();
    let full = format!("{name}.slk");
    for arc in ORDER {
        let p = std::path::Path::new(CORPUS).join(arc);
        if !p.exists() {
            panic!("缺基准语料 MPQ {}", p.display());
        }
        let mut a = Archive::open(&p).unwrap();
        if let Ok(data) = a.read_file(&crypt, full.as_bytes()) {
            return (arc.to_string(), data);
        }
    }
    panic!("{name} 四档全缺");
}

/// 地面真值：B 记录 X/Y 值独立扫描（与被测解析器无共享代码）。
fn b_record_dims(data: &[u8]) -> Option<(u32, u32)> {
    let text = String::from_utf8_lossy(data);
    for l in text.lines() {
        if l.starts_with("B;") {
            let mut x = None;
            let mut y = None;
            for part in l.split(';') {
                if let Some(n) = part.strip_prefix('X') {
                    x = n.parse::<u32>().ok();
                } else if let Some(n) = part.strip_prefix('Y') {
                    y = n.parse::<u32>().ok();
                }
            }
            if let (Some(x), Some(y)) = (x, y) {
                return Some((x, y));
            }
        }
    }
    None
}

fn corpus_gate() {
    // 战网四档在位 + war3.mpq 身份门（链序取档的身份底座）。
    let p = std::path::Path::new(CORPUS).join("war3.mpq");
    let data = std::fs::read(&p).unwrap();
    assert_eq!(
        hex(&sha256(&data)),
        WAR3_MPQ_SHA256,
        "war3.mpq 哈希与登记不符"
    );
}

// ---------------------------------------------------------------------------
// ① 真档语料：Units\UnitData 全要素
// ---------------------------------------------------------------------------

#[test]
fn corpus_unit_data_full_elements() {
    corpus_gate();
    let (src, data) = read_effective("Units\\UnitData");
    assert_eq!(src, "War3Patch.mpq", "生效档=链序首命中（E-0044 覆盖序）");
    let doc = parse_slk(&data).expect("UnitData 解析");
    assert!(doc.e_terminated, "真档经 E 记录终止");
    assert_eq!(
        (doc.declared_cols, doc.declared_rows),
        (Some(32), Some(837)),
        "B;X32;Y837;D0 声明"
    );
    // 表头行（Y1 ↔ 行索引 0）。
    assert_eq!(doc.column_name(0), Some(&b"unitID"[..]));
    assert_eq!(doc.column_name(1), Some(&b"sort"[..]));
    assert_eq!(doc.column_name(2), Some(&b"comment(s)"[..]));
    assert_eq!(doc.column_name(3), Some(&b"race"[..]));
    // 条目列（X1 ↔ 列索引 0）。
    assert_eq!(doc.row_key(1), Some(&b"Hamg"[..]));
    assert_eq!(doc.row_key(2), Some(&b"Hblm"[..]));
    assert_eq!(doc.row_key(3), Some(&b"Hmkg"[..]));
    assert_eq!(doc.row_key(4), Some(&b"Hpal"[..]));
    // 混合格：带引号串 + 裸数值（`C;X5;K9`/`C;X6;K1`）。
    let name = doc.cell(2, 1).expect("Hamg comment 格");
    assert_eq!(name.value, b"HeroArchMage");
    assert!(name.quoted);
    assert_eq!(doc.cell(4, 1).unwrap().as_int(), 9, "Hamg prio=K9");
    assert!(!doc.cell(4, 1).unwrap().quoted);
    assert_eq!(doc.cell(5, 1).unwrap().as_int(), 1, "Hamg threat=K1");
    // extent（零基）在 0x61 stride 域内。
    let (mr, mc) = doc.extent();
    assert_eq!(
        (mr, mc),
        (836, 30),
        "Y837/X31 写格 → 零基 836/30（X32 仅声明）"
    );
    assert!(mc < ROW_STRIDE, "列域内（行域无界）");
    // 尾段数据格（tail: C;X30;K0 / C;X31;K0 续最后行）。
    assert_eq!(doc.cell(29, 836).unwrap().as_int(), 0);
    assert_eq!(doc.cell(30, 836).unwrap().as_int(), 0);
    assert_eq!(doc.cell(31, 836), None, "X32 声明列未写格");
}

// ---------------------------------------------------------------------------
// ② 真档语料族：十档声明值 + 终止 + 域内
// ---------------------------------------------------------------------------

#[test]
fn corpus_family_declared_dimensions() {
    corpus_gate();
    // 期望值=B 行独立扫描（测试内第二解析器地面真值；防单解析器自证）。
    let names = [
        "Units\\UnitData",
        "Units\\UnitBalance",
        "Units\\UnitAbilities",
        "Units\\UnitWeapons",
        "Units\\AbilityData",
        "Units\\UpgradeData",
        "Units\\ItemData",
        "Units\\AbilityBuffData",
    ];
    for name in names {
        let (_src, data) = read_effective(name);
        let doc = parse_slk(&data).unwrap_or_else(|e| panic!("{name}: {e}"));
        let (bx, by) =
            b_record_dims(&data).unwrap_or_else(|| panic!("{name} 缺 B 记录（地面真值扫描）"));
        assert_eq!(
            (doc.declared_cols, doc.declared_rows),
            (Some(bx), Some(by)),
            "{name} B 头声明=地面真值扫描"
        );
        assert!(doc.e_terminated, "{name} E 终止");
        let (mr, mc) = doc.extent();
        assert!(mc < ROW_STRIDE, "{name} 列域内（行域无界）");
        assert!(mr + 1 <= by as usize, "{name} 写格行域≤声明行数");
        // 行 0 表头在位（对象数据装载键名列）。
        assert!(doc.column_name(0).is_some(), "{name} 行 0 表头");
    }
    // 绝对锚（探针直读语料，2026-11-13）：UnitData=B;X32;Y837、
    // UnitBalance=B;X61;Y837、AbilityData=B;X95;Y804（95<97 列上限）。
    for (name, bx, by) in [
        ("Units\\UnitData", 32u32, 837u32),
        ("Units\\UnitBalance", 61, 837),
        ("Units\\AbilityData", 95, 804),
    ] {
        let (_src, data) = read_effective(name);
        let doc = parse_slk(&data).unwrap();
        assert_eq!(
            (doc.declared_cols, doc.declared_rows),
            (Some(bx), Some(by)),
            "{name} 绝对锚"
        );
    }
    // 语料在档但声明值未预录的两档：解析成功 + 终止 + 域内。
    for name in ["Units\\DestructableData", "Doodads\\Doodads"] {
        let (_src, data) = read_effective(name);
        let doc = parse_slk(&data).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(doc.e_terminated, "{name} E 终止");
        let (_, mc) = doc.extent();
        assert!(mc < ROW_STRIDE, "{name} 列域内（行域无界）");
    }
}

// ---------------------------------------------------------------------------
// ③ 合成样本：状态机语义（B/C/F 记录 + 牛耕式续格 + 引号剥离）
// ---------------------------------------------------------------------------

#[test]
fn synthetic_state_machine_semantics() {
    let src = b"ID;PWXL;N;E\r\n\
                B;X3;Y3;D0\r\n\
                C;X1;Y1;K\"a\"\r\n\
                C;X2;K\"b\"\r\n\
                C;X3;K7\r\n\
                C;X1;Y2;K\"c\"\r\n\
                F;X2;Y3\r\n\
                C;K\"e\"\r\n\
                C;X1;Y3;K\"z\"\r\n\
                N;PWXL2\r\n\
                E\r\n";
    let doc = parse_slk(src).expect("合成样本");
    assert_eq!((doc.declared_cols, doc.declared_rows), (Some(3), Some(3)));
    assert!(doc.e_terminated);
    // B;X3;Y3;D0：D 子键旁路（语料事实），X/Y 消费。
    // C;X1;Y1;K"a" → (0,0)；C;X2 续同行列进 (1,0)；C;X3 裸值 (2,0)。
    assert_eq!(doc.cell(0, 0).unwrap().value, b"a");
    assert_eq!(doc.cell(1, 0).unwrap().value, b"b");
    assert_eq!(doc.cell(2, 0).unwrap().as_int(), 7);
    // C;X1;Y2 → (0,1)；F;X2;Y3 后 C;K 续 → (1,2)。
    assert_eq!(doc.cell(0, 1).unwrap().value, b"c");
    assert_eq!(doc.cell(1, 2).unwrap().value, b"e");
    // C;X1;Y3 显式 → (0,2)。
    assert_eq!(doc.cell(0, 2).unwrap().value, b"z");
    // N 记录跳过。
    // 未写格 None。
    assert_eq!(doc.cell(2, 1), None);
    // 引号剥离：终止引号去除、引号形态标记。
    assert!(doc.cell(0, 0).unwrap().quoted);
    assert!(!doc.cell(2, 0).unwrap().quoted);
    // 截断引号（无终止引号）保持原样值。
    let doc2 = parse_slk(b"ID;PWXL;N;E\nB;X1;Y1\nC;X1;Y1;K\"abc\nE\n").unwrap();
    assert_eq!(doc2.cell(0, 0).unwrap().value, b"abc");
}

// ---------------------------------------------------------------------------
// ④ 错误面：引擎码逐码 + 产品侧显式错误
// ---------------------------------------------------------------------------

#[test]
fn error_faces_engine_codes() {
    // -1000 空入参。
    assert_eq!(parse_slk(b"").unwrap_err(), SlkError::Empty);
    assert_eq!(parse_slk(b"").unwrap_err().engine_code(), Some(-1000));
    // -1001 头不符（内容变体）。
    let e = parse_slk(b"ID;PWXL;N;X\nE\n").unwrap_err();
    assert_eq!(e, SlkError::BadHeader);
    assert_eq!(e.engine_code(), Some(-1001));
    // -1001 头行截断（短于签名且无行界）。
    let e = parse_slk(b"ID;PWXL").unwrap_err();
    assert_eq!(e, SlkError::TruncatedHeader);
    assert_eq!(e.engine_code(), Some(-1001));
    // -1002 记录无 ';'（B/C/F 令牌化面；首字母分发序在门之前——裸 `E`
    // 终止合法、无分号 N 记录=跳过）。
    let e = parse_slk(b"ID;PWXL;N;E\nB;X2;Y2\nBX2\n").unwrap_err();
    assert_eq!(e, SlkError::MissingSemicolon { line: 3 });
    assert_eq!(e.engine_code(), Some(-1002));
    // -1005 K 值列游标未置（B 只置 Y）。
    let e = parse_slk(b"ID;PWXL;N;E\nB;Y2\nC;K5\n").unwrap_err();
    assert_eq!(e, SlkError::BadColCursor { line: 3 });
    assert_eq!(e.engine_code(), Some(-1005));
    // -1006 K 值行游标未置（B 只置 X）。
    let e = parse_slk(b"ID;PWXL;N;E\nB;X2\nC;K5\n").unwrap_err();
    assert_eq!(e, SlkError::BadRowCursor { line: 3 });
    assert_eq!(e.engine_code(), Some(-1006));
}

#[test]
fn error_faces_product_guards() {
    // 列索引 ≥97（0x61 stride 域外；引擎越界行为未证显式拒）。
    let e = parse_slk(b"ID;PWXL;N;E\nB;X98;Y1\nC;X98;Y1;K1\n").unwrap_err();
    assert_eq!(e, SlkError::ColOverflow { line: 3, col: 97 });
    assert_eq!(e.engine_code(), None);
    // 未知首字母记录=**静默跳过**（引擎体 if-链 {'B','C','F'} 无臂直落；
    // e0229 勘误 2026-11-19：原 UnknownRecord=错误臂与引擎分叉——真档
    // DialogSounds.slk 头部 P 记录族即此形）。
    let doc = parse_slk(b"ID;PWXL;N;E\nP;P0.00\nQ;X1\nB;X1;Y1\nC;X1;Y1;K\"v\"\n").unwrap();
    assert_eq!(
        doc.cell(0, 0).map(|c| c.value),
        Some(&b"v"[..]),
        "P/Q 记录跳过后单元格可达"
    );
    // 未知首字母**无分号**=-1002（引擎 `[1]!=';'` 检查先于 if-链，
    // 作用面=全部非 'N' 记录）。
    let e = parse_slk(b"ID;PWXL;N;E\nQX1\n").unwrap_err();
    assert_eq!(e, SlkError::MissingSemicolon { line: 2 });
    assert_eq!(e.engine_code(), Some(-1002));
    // 同 C 记录双 K（引擎覆写语义未证显式拒）。
    let e = parse_slk(b"ID;PWXL;N;E\nB;X1;Y1\nC;X1;Y1;K1;K2\n").unwrap_err();
    assert_eq!(e, SlkError::DuplicateValueKey { line: 3 });
    // 头门常量自证。
    assert_eq!(HEADER_SIGNATURE, b"ID;PWXL;N;E");
}

// ---------------------------------------------------------------------------
// ⑤ .db 合成往返（零语料；'S' 重定基 + getter 三型 + 截断面）
// ---------------------------------------------------------------------------

fn build_db() -> Vec<u8> {
    // cols=2 rows=2；字符串池在单元格区后。
    // 格序（行主序）：(0,0)='S'→"alpha"、(1,0)='I'=7、(0,1)='F'=bits(2.0)、(1,1)='S'→"beta"
    let cells_size = 4 * 8;
    let s1_off = (8 + cells_size) as u32;
    let s1 = b"alpha\0";
    let s2_off = s1_off + s1.len() as u32;
    let s2 = b"beta\0";
    let mut v = Vec::new();
    v.extend_from_slice(&2u32.to_le_bytes());
    v.extend_from_slice(&2u32.to_le_bytes());
    let mut cell = |tag: u32, val: u32| {
        v.extend_from_slice(&tag.to_le_bytes());
        v.extend_from_slice(&val.to_le_bytes());
    };
    cell(db_tag::STRING, s1_off);
    cell(db_tag::INT, 7);
    cell(db_tag::FLOAT, 2.0f32.to_bits());
    cell(db_tag::STRING, s2_off);
    v.extend_from_slice(s1);
    v.extend_from_slice(s2);
    v
}

#[test]
fn db_synthetic_roundtrip() {
    let file = build_db();
    let t = war3::slk::DbTable::parse(&file).expect(".db 解析");
    assert_eq!((t.cols, t.rows), (2, 2));
    // 'S' 重定基：value=文件内偏移 → 解引用字符串。
    let c00 = t.cell(0, 0).unwrap();
    assert_eq!(c00.tag, db_tag::STRING);
    assert_eq!(t.string_at(&file, c00), Some(&b"alpha"[..]));
    let c11 = t.cell(1, 1).unwrap();
    assert_eq!(t.string_at(&file, c11), Some(&b"beta"[..]));
    // 'I' 直读。
    let c10 = t.cell(1, 0).unwrap();
    assert_eq!(t.int_at(c10), 7);
    // 'F' cvttss2si 截断语义。
    let c01 = t.cell(0, 1).unwrap();
    assert_eq!(t.float_trunc_i32(c01), 2);
    // getter else 支：非 I/F tag 整读=0（'S' 亦 0——引擎 getter 语义）。
    assert_eq!(t.int_at(c00), 0);
    assert_eq!(t.float_trunc_i32(c10), 0, "非 F tag 浮读=0");
    // 负浮点截断（cvttss2si 向零）。
    let mut f = file.clone();
    let off = 8 + 2 * 8 + 4;
    f[off..off + 4].copy_from_slice(&(-3.7f32).to_bits().to_le_bytes());
    let t2 = war3::slk::DbTable::parse(&f).unwrap();
    assert_eq!(t2.float_trunc_i32(t2.cell(0, 1).unwrap()), -3);
}

#[test]
fn db_error_faces() {
    // 截断头。
    assert_eq!(
        war3::slk::DbTable::parse(&[0u8; 4]),
        Err(DbError::TruncatedHeader)
    );
    // 截断单元格区（切在格区内——字符串池短切不触发头/格计数门）。
    let file = build_db();
    assert_eq!(
        war3::slk::DbTable::parse(&file[..8 + 3 * 8]),
        Err(DbError::TruncatedCells {
            expect: 40,
            got: 32
        })
    );
    // 网格越 0x61 stride 域。
    let mut big = Vec::new();
    big.extend_from_slice(&98u32.to_le_bytes());
    big.extend_from_slice(&1u32.to_le_bytes());
    assert_eq!(
        war3::slk::DbTable::parse(&big),
        Err(DbError::GridOverflow { cols: 98 })
    );
}

// ---------------------------------------------------------------------------
// ⑥ 跨变体纪律：真档族牛耕式形态密度（xnoy 主导=续格语义在档背书）
// ---------------------------------------------------------------------------

#[test]
fn corpus_boustrophedon_continuation_density() {
    corpus_gate();
    let (_src, data) = read_effective("Units\\UnitData");
    let text = String::from_utf8_lossy(&data);
    let mut with_y = 0usize;
    let mut x_only = 0usize;
    for l in text.lines() {
        if l.starts_with("C;") {
            if l.contains(";Y") {
                with_y += 1;
            } else {
                x_only += 1;
            }
        }
    }
    // 续格（X 无 Y）为主导形态；显式 Y 仅出现在行首格（=Y837 行）。
    assert_eq!(with_y, 837, "显式 Y 记录数=声明行数（行首格）");
    assert!(
        x_only > with_y,
        "牛耕式续格主导（xnoy={x_only} > {with_y}）"
    );
    // 解析结果行覆盖：行 0..=836 均有条目键。
    let doc: SlkDoc = parse_slk(&data).unwrap();
    for row in 0..837usize {
        assert!(doc.row_key(row).is_some(), "行 {row} 缺条目键（列 0）");
    }
}
