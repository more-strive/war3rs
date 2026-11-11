//! E-0138 F-LOADSRC 装载序三支产品化测试（主契约 E-0132，零桥写码刀）。
//!
//! 断言面（逐项指认见 docs/evidence/e0138.md「验收输入/预期」）：
//! - 语料门：Game.dll 身份 + 四档在位（沿 E-0113 模式，缺语料=红不跳过）；
//! - Game.dll 数据面直读：名表 12 槽 / 版本门五表 / 质量槽哨兵 —— 与常量表逐值互证；
//! - 字节锚：FUN_6f029930 序言+cmovnz（末命中语义锁，勘误①）/ 分隔字符集 / "%s" /
//!   日志格式串 / 回退常量 / "(teen)" 全档唯一；
//! - 质量三态决策表（幂等/关旧含哨兵/三档重开计划）；
//! - 版本闸矩阵（probe 四条件链 / merged 末命中胜 / 缓存不重算）；
//! - startupstrings 实抽（War3Patch.mpq 覆盖份 + war3.mpq 加密份块锚）+ 行选择语义；
//! - t.mpq/tx.mpq 嵌套实体与 teen 标记零样本；
//! - 失败面 hwnd/uType 映射 + Storm 回调对装配。
//!
//! 语料缺失=红，不做跳过。

mod common;

use common::sha256;
use std::path::Path;
use war3::loadsrc::{
    self, ApplyOutcome, HwndSource, Quality, QualityGate, ReopenPlan, VersionGate,
};
use war3::mpq::crypt::CryptTable;
use war3::mpq::Archive;
use war3::pe::PeImage;

const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const GAME_DLL_LEN: usize = 13_187_048; // E-0033/E-0035/E-0039
/// war3.mpq 身份（实测与 E-0134/E-0124 探针登记全哈希一致；`mpq/mod.rs` 头注释
/// 的 `…17c1 7f f4…` 为笔误，e0138.md「附带发现」登记，本刀不触 mpq 面）。
const WAR3_MPQ_SHA256: &str = "0516a94a2b31ddbf63a305ee59c95e602eee817c1e7f4eb6d1968f522c74799c";
/// E-0003：安装目录四档。
const ARCHIVES: [&str; 4] = ["War3.mpq", "War3X.mpq", "War3XLocal.mpq", "War3Patch.mpq"];
/// Game.dll image base（E-0113 同锚）。
const IMAGE_BASE: u32 = 0x6f00_0000;

fn corpus(name: &str) -> String {
    format!(
        "{}/../../testdata/WarcraftIIIFrozenThrone/{name}",
        env!("CARGO_MANIFEST_DIR")
    )
}

fn load(name: &str) -> Vec<u8> {
    let path = corpus(name);
    assert!(Path::new(&path).exists(), "missing corpus {name}");
    std::fs::read(&path).expect("corpus read failed")
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn game_image() -> PeImage<'static> {
    // 单测进程内一次性持有语料换取 'static 借用（E-0113 测试为各链节内联 parse；
    // 本文件六个数据面/字节锚测试共用一个 helper，语义相同）。
    static ONCE: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    let bytes: &'static Vec<u8> = ONCE.get_or_init(|| load("Game.dll"));
    PeImage::parse(bytes).expect("Game.dll PE parse failed")
}

/// VA 直读 u32（read 以 RVA 寻址，E-0113/loader 同口径）。
fn u32_va(image: &PeImage<'_>, va: u32) -> u32 {
    let b = image
        .read(va - IMAGE_BASE, 4)
        .unwrap_or_else(|| panic!("read failed at VA {va:#x}"));
    u32::from_le_bytes(b.try_into().unwrap())
}

fn bytes_va(image: &PeImage<'_>, va: u32, n: usize) -> Vec<u8> {
    image
        .read(va - IMAGE_BASE, n)
        .unwrap_or_else(|| panic!("read failed at VA {va:#x}"))
        .to_vec()
}

/// NUL 起点串扫描（loader.rs find_cstr 同式：前一字节须 0，排除长串子串）。
fn count_cstr(image: &PeImage<'_>, needle: &str) -> usize {
    let raw = needle.as_bytes();
    let mut hits = 0;
    for section in image.sections() {
        let Some(blob) = image.read(section.virtual_address, section.raw_size as usize) else {
            continue;
        };
        let mut i = 0;
        while i + raw.len() < blob.len() {
            if &blob[i..i + raw.len()] == raw
                && blob[i + raw.len()] == 0
                && (i == 0 || blob[i - 1] == 0)
            {
                hits += 1;
            }
            i += 1;
        }
    }
    hits
}

// ---------------------------------------------------------------------------
// ① 语料门
// ---------------------------------------------------------------------------

#[test]
fn corpus_in_place() {
    let game = load("Game.dll");
    assert_eq!(hex(&sha256(&game)), GAME_DLL_SHA256, "Game.dll identity");
    assert_eq!(game.len(), GAME_DLL_LEN);

    let war3mpq = load("War3.mpq");
    assert_eq!(hex(&sha256(&war3mpq)), WAR3_MPQ_SHA256, "war3.mpq identity");

    let dir = corpus(".");
    let dir = Path::new(&dir);
    let mut found = [false; ARCHIVES.len()];
    for entry in std::fs::read_dir(dir).expect("install dir listing") {
        let name = entry.expect("dir entry").file_name();
        let name = name.to_string_lossy();
        for (i, want) in ARCHIVES.iter().enumerate() {
            if name.eq_ignore_ascii_case(want) {
                found[i] = true;
            }
        }
    }
    assert!(
        found.iter().all(|f| *f),
        "archives missing: want {ARCHIVES:?}, got {found:?}"
    );
}

// ---------------------------------------------------------------------------
// ② 数据面直读 == 常量表
// ---------------------------------------------------------------------------

#[test]
fn name_table_matches_constants() {
    let image = game_image();
    let table = loadsrc::read_name_table(&image);
    assert_eq!(table.len(), loadsrc::NAME_TABLE_LEN);
    for (i, (got, want)) in table.iter().zip(loadsrc::NAME_TABLE.iter()).enumerate() {
        match (got, want) {
            (None, None) => {}
            (Some(s), Some(w)) => assert_eq!(s, *w, "name table slot {i}"),
            (got, want) => panic!("name table slot {i} mismatch: got {got:?}, want {want:?}"),
        }
    }
}

#[test]
fn version_tables_match_constants() {
    let image = game_image();
    let (thresholds, expected, cache) =
        loadsrc::read_version_tables(&image).expect("version tables readable");
    assert_eq!(thresholds, loadsrc::VERSION_THRESHOLDS);
    assert_eq!(expected, loadsrc::EXPECTED_VERSION_IDS);
    assert_eq!(cache, loadsrc::MERGE_CACHE_INIT);

    // 版本门名表两指针 → 串（与 0x6f950ae8 四元组表同源，E-0003）。
    for (i, want) in loadsrc::VERSION_ARCHIVE_NAMES.iter().enumerate() {
        let ptr = u32_va(&image, loadsrc::VA_VERSION_ARCHIVE_NAMES + (i * 4) as u32);
        let raw = bytes_va(&image, ptr, 32);
        let end = raw.iter().position(|&b| b == 0).unwrap();
        assert_eq!(&raw[..end], want.as_bytes(), "version gate name {i}");
    }
}

#[test]
fn quality_slots_runtime_init() {
    let image = game_image();
    // raw 区内磁盘值：低槽 0。
    assert_eq!(
        u32_va(&image, loadsrc::VA_QUALITY_SLOT_LO),
        0,
        "slot 0x6fbb7ffc disk 0"
    );

    // BSS 边界字节事实（e0138 勘误③）：.data 节 raw 尺寸 0x5f000，而
    // 0x6fbb8000-0x6fb59000 == 0x5f000 —— 高槽/幂等位/版本旗标对/teen 槽全落
    // BSS 区（磁盘无字节、装载清零）；「0xffffffff/0xfffff 初值」系越界映射伪影。
    let data_sec = image
        .sections()
        .iter()
        .find(|s| s.name().eq_ignore_ascii_case(".data"))
        .expect(".data section");
    assert_eq!(data_sec.raw_size, 0x5f000, ".data SizeOfRawData");
    assert_eq!(
        loadsrc::VA_QUALITY_SLOT_HI - 0x6fb5_9000,
        data_sec.raw_size,
        "0x6fbb8000 sits exactly at the .data raw boundary"
    );
    // PeImage 按 raw 深度读：BSS 区读不到（返回 None），磁盘侧无「哨兵」字节。
    assert!(
        image
            .read(loadsrc::VA_QUALITY_SLOT_HI - IMAGE_BASE, 4)
            .is_none(),
        "BSS range has no file-backed bytes"
    );
    assert_eq!(loadsrc::QUALITY_IDEMPOTENT_INIT, 0, "BSS-zero runtime init");
}

// ---------------------------------------------------------------------------
// ③ 字节锚
// ---------------------------------------------------------------------------

#[test]
fn merge_bytes_lock_last_winner() {
    let image = game_image();
    let body = bytes_va(&image, 0x6f00_0000 + loadsrc::FN_MERGE_FLAGS, 28);
    assert_eq!(
        body[..12],
        loadsrc::MERGE_PROLOGUE_BYTES,
        "FUN_6f029930 prologue (mov esi,[DAT_6fb592f4]; cmp esi,-1; jne)"
    );
    assert_eq!(
        body[25..28],
        loadsrc::MERGE_CMOVNZ_BYTES,
        "cmovnz esi,edi @0x29949 — last-winner merge (E-0132 erratum 1)"
    );
}

#[test]
fn delimiter_and_format_anchors() {
    let image = game_image();
    assert_eq!(
        bytes_va(&image, 0x6f95_1dec, 4),
        [0x0a, 0x0d, 0x00, 0x00],
        "line delimiter set bytes"
    );
    assert_eq!(
        bytes_va(&image, 0x6f95_193c, 4),
        b"%s\0\0".to_vec(),
        "storm write format"
    );
    assert_eq!(count_cstr(&image, loadsrc::STORM_LOG_FORMAT), 1);
    assert_eq!(count_cstr(&image, loadsrc::FALLBACK_MESSAGE), 1);
    assert_eq!(
        count_cstr(&image, loadsrc::TEEN_MARKER),
        1,
        "'(teen)' whole-file count == 1 (E-0132 C)"
    );
    assert_eq!(
        count_cstr(&image, loadsrc::FAIL_CAPTION),
        2,
        "'Warcraft III' twice in image (caption + registry path family)"
    );
}

// ---------------------------------------------------------------------------
// ④ 质量三态决策表
// ---------------------------------------------------------------------------

fn plan(name_slot: usize, archive: &'static str, priority: u32, slot: usize) -> ReopenPlan {
    ReopenPlan {
        name_slot,
        archive,
        priority,
        flags: loadsrc::QUALITY_REOPEN_FLAGS,
        slot,
    }
}

#[test]
fn quality_low_medium_high_matrix() {
    let mut g = QualityGate::new();

    // v=0：运行初值两槽皆 0（BSS 勘误③）→ 首调无旧可关；重开先高后低。
    let out = g.apply(Quality::Low);
    assert_eq!(
        out,
        ApplyOutcome {
            short_circuit: false,
            closed_slots: vec![],
            reopens: vec![
                plan(5, "War3X_low.mpq", loadsrc::QUALITY_PRI_HI, 1),
                plan(4, "War3_low.mpq", loadsrc::QUALITY_PRI_LO, 0),
            ],
            returns_one: true,
        }
    );

    // 幂等：同 v 二次短路。
    assert!(g.apply(Quality::Low).short_circuit);

    // 重开成功回填（高槽真句柄、低槽 0=失败形态）。
    g.note_reopen(1, 0x1234);
    g.note_reopen(0, 0);

    // v=1：关旧=[高槽]（0x1234 非零；低槽 0 不关）。
    let out = g.apply(Quality::Medium);
    assert_eq!(out.closed_slots, vec![1]);
    assert_eq!(
        out.reopens,
        vec![
            plan(7, "War3X_med.mpq", loadsrc::QUALITY_PRI_HI, 1),
            plan(6, "War3_med.mpq", loadsrc::QUALITY_PRI_LO, 0),
        ]
    );

    // v=2：两轮名表 [9]/[8] 均 NULL 跳过；关旧仍按槽值。
    g.note_reopen(1, 0x5678);
    g.note_reopen(0, 0x9abc);
    let out = g.apply(Quality::High);
    assert_eq!(out.reopens, Vec::<ReopenPlan>::new());
    assert_eq!(
        out.closed_slots,
        vec![0, 1],
        "both slots non-zero get closed"
    );
    assert!(out.returns_one, "uVar2 stays 1 when both rounds skipped");

    // 幂等位存 v+1。
    assert_eq!(g.idempotent(), Quality::High.raw() + 1);
}

// ---------------------------------------------------------------------------
// ⑤ 版本闸矩阵
// ---------------------------------------------------------------------------

#[test]
fn version_probe_condition_chain() {
    let mut g = VersionGate::new();

    // 查档未命中：不写。
    g.probe(0, false, 5, 0xe);
    assert!(!g.flag(0));

    // 外门 group < holder 不满足（组 1 vs holder 1）：不写。
    g.probe(1, true, 1, 0x12);
    assert!(!g.flag(1));

    // 折叠 id 不在期望集：不写。
    g.probe(0, true, 5, 0x99);
    assert!(!g.flag(0));

    // 全满足 + 阈值<=holder：写 1。
    g.probe(0, true, 1, 0xe);
    assert!(g.flag(0), "threshold[0]=1 <= holder=1");

    // 全满足但阈值>holder：写 0（false 也写——只在 id 命中分支内）。
    let mut g2 = VersionGate::new();
    g2.probe(1, true, 2, 0x13);
    assert!(g2.flag(1), "threshold[1]=2 <= holder=2");
    let mut g3 = VersionGate::new();
    g3.probe(1, true, 1, 0x13);
    assert!(!g3.flag(1), "threshold[1]=2 > holder=1 writes 0");

    // 期望集第三值 0 是哨兵：永不命中（组 1 期望 {0x12,0x13,0}）。
    let mut g4 = VersionGate::new();
    g4.probe(1, true, 5, 0);
    assert!(!g4.flag(1), "expected id 0 is sentinel, never matches");
}

#[test]
fn merge_last_winner_and_cache() {
    // (F,F) → −1。
    let mut a = VersionGate::new();
    assert_eq!(a.merged_result(), -1);

    // (T,F) → 0。
    let mut b = VersionGate::new();
    b.probe(0, true, 1, 0xe);
    assert_eq!(b.merged_result(), 0);

    // (F,T) → 1。
    let mut c = VersionGate::new();
    c.probe(1, true, 2, 0x13);
    assert_eq!(c.merged_result(), 1);

    // (T,T) → 1：cmovnz 覆盖扫描=末命中胜（E-0132「首个命中」勘误①的字节级行为）。
    let mut d = VersionGate::new();
    d.probe(0, true, 2, 0xf);
    d.probe(1, true, 2, 0x12);
    assert_eq!(
        d.merged_result(),
        1,
        "both flags set -> group 1 (last winner)"
    );

    // 缓存：merged 后翻转旗标不再重算（jne 路径直返不写回）。
    d.probe(0, true, 2, 0xe);
    assert_eq!(d.merged_result(), 1, "cached result survives flag change");
}

// ---------------------------------------------------------------------------
// ⑥ teen 对与装载序常量
// ---------------------------------------------------------------------------

#[test]
fn teen_pair_and_load_order_constants() {
    assert_eq!(
        loadsrc::TEEN_PAIR,
        [
            loadsrc::TeenReopen {
                archive: "tx.mpq",
                priority: 0x13,
                slot_va: 0x6fbb_800c,
            },
            loadsrc::TeenReopen {
                archive: "t.mpq",
                priority: 0x12,
                slot_va: 0x6fbb_8008,
            },
        ],
        "execution order: i=2 (tx) then i=1 (t), pri=i+0x11"
    );
    assert_eq!(loadsrc::TEEN_FLAGS, 6);
    assert_eq!(loadsrc::PATCH_ARCHIVE_NAME, "War3Patch.mpq");
    assert_eq!(loadsrc::PATCH_ARCHIVE_PRI, 8);
    assert_eq!(loadsrc::PATCH_ARCHIVE_FLAGS, 6);
    assert_eq!(loadsrc::LOCAL_ARCHIVE_PRI, 3);
    assert_eq!(loadsrc::BASE_ARCHIVE_FLAGS, 2);
}

// ---------------------------------------------------------------------------
// ⑦ startupstrings 实抽 + 行选择
// ---------------------------------------------------------------------------

#[test]
fn startupstrings_patch_override_extraction() {
    let crypt = CryptTable::new();
    let mut patch = Archive::open(Path::new(&corpus("War3Patch.mpq"))).expect("open War3Patch.mpq");

    // 块锚（E-0132 探针 E 节）：off 0x28e6067 / 321→577 / flags 0x80000200。
    let (_, block) = patch
        .find(&crypt, loadsrc::STARTUP_STRINGS_PATH.as_bytes())
        .expect("startupstrings in War3Patch.mpq");
    let b = patch.block_table[block as usize];
    assert_eq!(b.offset, 0x28e6067);
    assert_eq!(b.disk_size, 321);
    assert_eq!(b.real_size, 577);
    assert_eq!(b.flags, 0x8000_0200);

    let raw = patch
        .read_file(&crypt, loadsrc::STARTUP_STRINGS_PATH.as_bytes())
        .expect("extract startupstrings (0x200 zlib family)");
    assert_eq!(raw.len(), 577);
    assert_eq!(&raw[..3], b"\xef\xbb\xbf", "UTF-8 BOM");

    // 分隔字符集断行：CRLF 语料 → 恰 6 行、无残留换行。
    let body = std::str::from_utf8(&raw[3..]).expect("utf-8 body");
    let body = body.strip_suffix('\0').unwrap_or(body);
    assert!(
        body.as_bytes().windows(2).any(|w| w == b"\r\n"),
        "CRLF present in corpus"
    );
    let lines = loadsrc::split_startup_lines(body);
    assert_eq!(lines.len(), loadsrc::STARTUP_MAX_LINES, "exactly 6 lines");
    assert!(lines.iter().all(|l| !l.contains('\r') && !l.contains('\n')));

    // 行 0/3/5 前缀锚（探针 E 节同款；退出码 0/3/5 互证）。
    assert!(
        lines[0].starts_with("魔兽争霸III已经在运行了"),
        "line0 = exit code 0"
    );
    assert!(
        lines[3].starts_with("魔兽争霸III不能打开War3.mpq"),
        "line3 = exit code 3"
    );
    assert!(
        lines[5].starts_with("此版本之魔兽争霸III需要特定语言版本之Windows"),
        "line5 = exit code 5"
    );

    // 行选择：code 0..5 对行；code>=6 留末行；行表语义摘要逐行。
    for code in 0..6u32 {
        assert_eq!(
            loadsrc::select_startup_line(&lines, code),
            lines[code as usize],
            "code {code}"
        );
    }
    assert_eq!(
        loadsrc::select_startup_line(&lines, 6),
        lines[5],
        "code>=6 keeps last line (version gate 0x104 lands here)"
    );
    assert_eq!(
        loadsrc::select_startup_line(&lines, loadsrc::MERGE_FAILED_EXIT_CODE),
        lines[5]
    );
    // 行不足取末个成功行；空行/空表回退常量。
    assert_eq!(loadsrc::select_startup_line(&["only"], 5), "only");
    assert_eq!(
        loadsrc::select_startup_line(&["a", ""], 1),
        loadsrc::FALLBACK_MESSAGE
    );
    assert_eq!(
        loadsrc::select_startup_line(&[], 0),
        loadsrc::FALLBACK_MESSAGE
    );
}

#[test]
fn startupstrings_war3_encrypted_family_in_place() {
    // war3.mpq 份：块锚在档（off/243→296/flags 0x80030200 = 0x10000 扇区密钥族，
    // E-0006/E-0007 密钥面归 mpq::read_file；块字段即身份）。
    let crypt = CryptTable::new();
    let war3 = Archive::open(Path::new(&corpus("War3.mpq"))).expect("open war3.mpq");
    let (_, block) = war3
        .find(&crypt, loadsrc::STARTUP_STRINGS_PATH.as_bytes())
        .expect("startupstrings in war3.mpq");
    let b = war3.block_table[block as usize];
    assert_eq!(b.offset, 0x13485873);
    assert_eq!(b.disk_size, 243);
    assert_eq!(b.real_size, 296);
    assert_eq!(b.flags, 0x8003_0200);
}

// ---------------------------------------------------------------------------
// ⑧ t.mpq/tx.mpq 嵌套实体 + teen 标记零样本
// ---------------------------------------------------------------------------

#[test]
fn nested_teen_payloads_and_zero_samples() {
    let crypt = CryptTable::new();

    // war3.mpq：t.mpq block#6527、payload MPQ\x1a 起。
    let mut war3 = Archive::open(Path::new(&corpus("War3.mpq"))).expect("open war3.mpq");
    let (_, block) = war3.find(&crypt, b"t.mpq").expect("t.mpq in war3.mpq");
    assert_eq!(block, 6527);
    let b = war3.block_table[block as usize];
    assert_eq!(b.offset, 0x1025fd97);
    assert_eq!(b.real_size, 203_516);
    assert_eq!(b.flags, 0x8000_0000, "no compression: direct payload");
    let payload = war3
        .read_file(&crypt, b"t.mpq")
        .expect("read t.mpq payload");
    assert_eq!(&payload[..4], b"MPQ\x1a", "nested MPQ payload");

    // War3x.mpq：block#3806。
    let mut warx = Archive::open(Path::new(&corpus("War3X.mpq"))).expect("open War3X.mpq");
    let (_, block) = warx.find(&crypt, b"t.mpq").expect("t.mpq in War3X.mpq");
    assert_eq!(block, 3806);
    let b = warx.block_table[block as usize];
    assert_eq!(b.offset, 0xcc34f6f);
    assert_eq!(b.real_size, 991_637);
    assert_eq!(b.flags, 0x8000_0000);
    let payload = warx
        .read_file(&crypt, b"t.mpq")
        .expect("read t.mpq payload (War3X)");
    assert_eq!(&payload[..4], b"MPQ\x1a");

    // tx.mpq 四档 miss；t.mpq 在另两档 miss；"(teen)" 标记不在任何档内。
    let mut local =
        Archive::open(Path::new(&corpus("War3XLocal.mpq"))).expect("open War3XLocal.mpq");
    let mut patch = Archive::open(Path::new(&corpus("War3Patch.mpq"))).expect("open War3Patch.mpq");
    for (name, arc) in [
        ("war3.mpq", &mut war3),
        ("War3X.mpq", &mut warx),
        ("War3XLocal.mpq", &mut local),
        ("War3Patch.mpq", &mut patch),
    ] {
        assert!(
            arc.find(&crypt, b"tx.mpq").is_none(),
            "tx.mpq miss in {name}"
        );
        assert!(
            arc.find(&crypt, loadsrc::TEEN_MARKER.as_bytes()).is_none(),
            "'(teen)' miss in {name}"
        );
    }
    assert!(local.find(&crypt, b"t.mpq").is_none());
    assert!(patch.find(&crypt, b"t.mpq").is_none());
}

// ---------------------------------------------------------------------------
// ⑨ 失败面映射
// ---------------------------------------------------------------------------

#[test]
fn fail_surface_hwnd_utype() {
    assert_eq!(loadsrc::resolve_hwnd_source(0), HwndSource::Global);
    assert_eq!(loadsrc::resolve_hwnd_source(1), HwndSource::ActiveWindow);
    assert_eq!(
        loadsrc::resolve_hwnd_source(2),
        HwndSource::ForegroundWindow
    );
    assert_eq!(loadsrc::resolve_hwnd_source(3), HwndSource::Null);
    assert_eq!(loadsrc::resolve_hwnd_source(0xffffffff), HwndSource::Null);

    assert_eq!(loadsrc::map_message_utype(0), 0);
    assert_eq!(loadsrc::map_message_utype(1), 1);
    assert_eq!(loadsrc::map_message_utype(2), 4, "edx 2 -> MB uType 4");
    assert_eq!(loadsrc::map_message_utype(3), 3);
    assert_eq!(
        loadsrc::map_message_utype(9),
        0,
        "switch fallthrough keeps init 0"
    );
}

// ---------------------------------------------------------------------------
// ⑩ Storm 回调对
// ---------------------------------------------------------------------------

#[test]
fn storm_log_callback_surface() {
    assert_eq!(
        loadsrc::format_storm_log(1, "fac", "SFile.cpp", 260, "msg"),
        "1 : fac : SFile.cpp(260) : msg\n"
    );
    assert!(loadsrc::is_replay_special(-0x7af0_0000));
    assert!(loadsrc::is_replay_special(-0x7aef_ff7c));
    assert!(!loadsrc::is_replay_special(0));
    assert!(!loadsrc::is_replay_special(-1));
    // 特码补码形态与 e0132 登记一致（0x85100000/0x85100084）。
    assert_eq!(loadsrc::SPECIAL_REPLAY_CODES[0] as u32, 0x8510_0000);
    assert_eq!(loadsrc::SPECIAL_REPLAY_CODES[1] as u32, 0x8510_0084);
}
