//! E-0218 R1 定案消费验收：安装根定位器（定位 → 身份校验 → 四档开链，
//! P4_PACK_RESEARCH §3.4 L1–L4）。
//!
//! 消费证据：E-0218（exe 目录回落=已证缺省；Storm!270 空串清缓存/懒重建/补尾杠/
//! 0x104 上限）、E-0037（InstallPath/键名常量）、E-0038（hive 序 HKCU→HKLM+根前缀
//! 拼接模型）、E-0130（经 P4 §2 表：七件身份锚）、E-0039/E-0132（经 P4 §4.2：
//! 归档闸码 3/版本闸 0x104 面与 startupstrings 行号映射）、E-0044（四档
//! key 0/1/3/8、flags 2/2/2/6、仅 key0 失败致命、链降序=查找优先序）。
//!
//! 语料门：目录缺席＝显式跳过并注明（`baseline_corpus_audit.rs` 先例——
//! eprintln+return，不静默绿）；目录在但要件缺/哈希漂＝红（诚实失败）。
//! 篡改/缺失分支用临时目录构造（不触语料本体）；错误哈希分支拷真实
//! War3Patch.mpq 冒充 war3.mpq（可解析 MPQ+哈希不符 → 版本闸面）。

mod common;

use std::path::{Path, PathBuf};

use war3::loader::installroot::{
    exe_dir_gamedir, full_registry_key, hex_lower, hive_walk, open_archive_chain,
    open_install_root_default, open_install_root_with_registry, verify_identity, ArchiveGateReason,
    BasePathSource, Hive, InstallRoot, InstallRootError, Sha256, ARCHIVE_OPEN_TABLE,
    HIVE_READ_ORDER, IDENTITY_ANCHORS, MAX_PATH_CAP,
};
use war3::mpq::chain::ArchiveChain;
use war3::prefs::RegistryStore;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

// ---------------------------------------------------------------------------
// Mock RegistryStore（仿 tests/prefs_runtime_e0036.rs 的 MockRegistry 模式：
// 值池+写入/读取调用日志）
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
enum Call {
    ReadText(String, String),
}

#[derive(Default)]
struct MockRegistry {
    texts: Vec<(String, String, String)>, // (key, value, data)
    calls: Vec<Call>,
}

impl MockRegistry {
    fn put_text(&mut self, key: &str, value: &str, data: &str) {
        self.texts.push((key.into(), value.into(), data.into()));
    }

    fn hit(&self, key: &str, value: &str) -> Option<String> {
        self.texts
            .iter()
            .find(|(k, v, _)| k == key && v == value)
            .map(|(_, _, d)| d.clone())
    }
}

impl RegistryStore for MockRegistry {
    fn read_int(&mut self, _key: &str, _value: &str) -> Option<i32> {
        None // 定位面只消费 read_text；int 路与本刀无关。
    }

    fn read_text(&mut self, key: &str, value: &str) -> Option<String> {
        self.calls.push(Call::ReadText(key.into(), value.into()));
        self.hit(key, value)
    }

    fn write_int(&mut self, _key: &str, _value: &str, _data: i32) -> bool {
        false
    }

    fn write_text(&mut self, _key: &str, _value: &str, _data: &str) -> bool {
        false
    }
}

// ---------------------------------------------------------------------------
// 单元：exe 目录回落（E-0218 R1 定案）
// ---------------------------------------------------------------------------

#[test]
fn exe_dir_fallback_unit_e0218() {
    // 截最后 '\' 保尾反斜杠（E-0218 三体：strrchr 截断+补尾杠）。
    assert_eq!(
        exe_dir_gamedir(r"C:\Games\War3\War3.exe").unwrap(),
        r"C:\Games\War3\"
    );
    assert_eq!(exe_dir_gamedir(r"C:\a\b\c\Game.exe").unwrap(), r"C:\a\b\c\");
    assert_eq!(exe_dir_gamedir(r"D:\Host.exe").unwrap(), r"D:\");

    // 无反斜杠：strrchr NULL 的原版行为未证——不猜，报错（不猜实现面）。
    assert_eq!(
        exe_dir_gamedir("Game.exe"),
        Err(InstallRootError::NoSeparator)
    );

    // 0x104 容量（含 NUL）：dir.len()+1 ≤ 0x104 过界；原版 GMFA 截断面未证
    // （E-0037 未决④）——不静默截断，报错。
    let mk = |dir_len: usize| {
        let body = "a".repeat(dir_len - 4); // "C:\"(3) + body + "\"(1) = dir_len
        format!(r"C:\{body}\e.exe")
    };
    assert_eq!(
        exe_dir_gamedir(&mk(MAX_PATH_CAP - 1)).unwrap().len(),
        MAX_PATH_CAP - 1
    );
    assert_eq!(
        exe_dir_gamedir(&mk(MAX_PATH_CAP)),
        Err(InstallRootError::PathTooLong { len: MAX_PATH_CAP })
    );

    // 定位器（来源 A）：base+source。
    let root = InstallRoot::locate_from_exe_path(r"C:\Games\War3\War3.exe").unwrap();
    assert_eq!(root.base(), r"C:\Games\War3\");
    assert_eq!(root.source(), BasePathSource::ExeDir);
    // 相对名拼接（wsprintfA("%s%s") 形）。
    assert_eq!(
        root.path_bytes("war3.mpq"),
        r"C:\Games\War3\war3.mpq".as_bytes()
    );
}

// ---------------------------------------------------------------------------
// 单元：流式 SHA-256 与 tests/common 整缓冲实现交叉验证（复用而非重写）
// ---------------------------------------------------------------------------

#[test]
fn sha256_streaming_cross_check_e0218() {
    // FIPS 180-4 标准向量（e0130 先例同款自校验）。
    assert_eq!(
        hex_lower(&Sha256::new().finalize()),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );

    // 确定性伪随机 100,003B（非 64 倍数，覆盖尾块/分块喂入路径）：
    // 产品流式实现 vs tests/common/mod.rs 整缓冲实现（复用既有助手）。
    let mut data = Vec::with_capacity(100_003);
    let mut x: u32 = 0x1234_5678;
    for _ in 0..100_003 {
        x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        data.push((x >> 24) as u8);
    }
    let mut h = Sha256::new();
    h.update(&data[..64]);
    h.update(&data[64..]);
    assert_eq!(hex_lower(&h.finalize()), hex_lower(&common::sha256(&data)));
}

// ---------------------------------------------------------------------------
// 单元：注册表注入分支（Mock）+ E-0038 hive/前缀模型
// ---------------------------------------------------------------------------

#[test]
fn registry_branch_mock_e0218() {
    // 命中：键/值名=E-0037 写入面常量（"Warcraft III"/"InstallPath"）；
    // 值缺尾反斜杠 → Storm!270 非空分支补尾杠（E-0218 事实③）。
    let mut store = MockRegistry::default();
    store.put_text("Warcraft III", "InstallPath", r"C:\Games\Warcraft III");
    let root = InstallRoot::locate_with_registry(r"C:\Elsewhere\War3.exe", &mut store).unwrap();
    assert_eq!(root.base(), r"C:\Games\Warcraft III\");
    assert_eq!(root.source(), BasePathSource::Registry);
    assert_eq!(
        store.calls,
        vec![Call::ReadText("Warcraft III".into(), "InstallPath".into())],
        "定位读恰好一次、键值名与 E-0037 写入面常量一致"
    );

    // 未命中：回落已证缺省 A（exe 目录）。
    let mut miss = MockRegistry::default();
    let root = InstallRoot::locate_with_registry(r"C:\Elsewhere\War3.exe", &mut miss).unwrap();
    assert_eq!(root.base(), r"C:\Elsewhere\");
    assert_eq!(root.source(), BasePathSource::ExeDir);

    // 溢出：InstallPath 值超 0x104 上限 → 报错不截断（Storm!270 溢出 0xa1 面，
    // 此处不猜实现、以工程错误上浮）。
    let mut long = MockRegistry::default();
    long.put_text(
        "Warcraft III",
        "InstallPath",
        &format!(r"C:\{}", "a".repeat(MAX_PATH_CAP)),
    );
    assert!(matches!(
        InstallRoot::locate_with_registry(r"C:\x\e.exe", &mut long),
        Err(InstallRootError::PathTooLong { .. })
    ));
}

#[test]
fn hive_model_and_prefix_e0038() {
    // 根前缀拼接（E-0038：Software\Blizzard Entertainment\ @0x15043e7c，bit1=0）。
    assert_eq!(
        full_registry_key("Warcraft III"),
        r"Software\Blizzard Entertainment\Warcraft III"
    );
    assert_eq!(
        full_registry_key("Warcraft III\\Video"),
        r"Software\Blizzard Entertainment\Warcraft III\Video"
    );
    // 读侧 hive 序（0x35e20 flags=0：HKCU 0x80000001 优先、失败回落 HKLM 0x80000002）。
    assert_eq!(HIVE_READ_ORDER, [Hive::Hkcu, Hive::Hklm]);
    // 走线纯模型：HKCU 命中优先 / HKLM 回落 / 双空=失败（win32 后端按同序实现）。
    assert_eq!(hive_walk(Some(1), Some(2)), Some((1, Hive::Hkcu)));
    assert_eq!(hive_walk(None::<u32>, Some(2)), Some((2, Hive::Hklm)));
    assert_eq!(hive_walk::<u32>(None, None), None);
}

// ---------------------------------------------------------------------------
// 单元：错误面映射（E-0132 码→行；文案面只留接口，不硬编码）
// ---------------------------------------------------------------------------

#[test]
fn error_face_mapping_e0132() {
    let gate3 = InstallRootError::ArchiveGate3 {
        file: "war3.mpq",
        reason: ArchiveGateReason::Missing,
    };
    assert_eq!(gate3.fatal_code(), Some(3)); // E-0039 闸1 0x277c0(3)
    assert_eq!(gate3.startupstrings_line(), Some(3)); // E-0132 行 3
    assert_eq!(ArchiveGateReason::Unopenable.as_str(), "unopenable");

    let gate104 = InstallRootError::VersionGate0x104 {
        file: "war3.mpq",
        expected: "0000000000000000000000000000000000000000000000000000000000000000",
        actual: "1111111111111111111111111111111111111111111111111111111111111111".to_string(),
    };
    assert_eq!(gate104.fatal_code(), Some(0x104)); // E-0039 闸2 0x277c0(0x104)
    assert_eq!(gate104.startupstrings_line(), Some(6)); // code≥6 读满 6 行留末行

    // 前置工程错误无原版面对应（E-0037 未决④沿留）。
    assert_eq!(InstallRootError::NoSeparator.fatal_code(), None);
    assert_eq!(InstallRootError::NoSeparator.startupstrings_line(), None);
    assert_eq!(InstallRootError::CurrentExeUnavailable.fatal_code(), None);
}

// ---------------------------------------------------------------------------
// 单元：身份锚/开链表钉值（P4_PACK_RESEARCH §2/§3.3 表；防锚值漂移）
// ---------------------------------------------------------------------------

#[test]
fn anchors_and_open_table_pinned() {
    // 七件锚=P4 §2 表（=EVIDENCE 基准表/E-0130 面一清单；与
    // tests/baseline_corpus_audit.rs BIN_IDENTITY/ARCHIVE_BASELINE 同值）。
    let pinned: [(&str, &str); 7] = [
        (
            "War3.exe",
            "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2",
        ),
        (
            "Game.dll",
            "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
        ),
        (
            "Storm.dll",
            "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb",
        ),
        (
            "War3Patch.mpq",
            "873825f51ea7213e6a62a40f52967036d6f980411d1f7d76172febe12723b53f",
        ),
        (
            "War3xLocal.mpq",
            "973f32a69d4f4587eb386b85cf4a672be2e86e78e06307a4023b9d695094f86e",
        ),
        (
            "War3x.mpq",
            "511889af46359e9c01dd421c1d61818f0d5ea320f016cd281ef22e68d8bbd5da",
        ),
        (
            "war3.mpq",
            "0516a94a2b31ddbf63a305ee59c95e602eee817c1e7f4eb6d1968f522c74799c",
        ),
    ];
    assert_eq!(IDENTITY_ANCHORS, pinned);
    assert_eq!(MAX_PATH_CAP, 0x104);

    // 四档开链表（E-0003 装载序+E-0044 参形：key 0/1/3/8、flags 2/2/2/6）。
    assert_eq!(
        ARCHIVE_OPEN_TABLE,
        [
            ("war3.mpq", 0, 2),
            ("War3x.mpq", 1, 2),
            ("War3xLocal.mpq", 3, 2),
            ("War3Patch.mpq", 8, 6),
        ]
    );
}

// ---------------------------------------------------------------------------
// 临时目录助手（篡改/缺失分支；不触语料本体）
// ---------------------------------------------------------------------------

fn temp_root(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "war3rs_installroot_e0218_{tag}_{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn fake(dir: &Path, name: &str) {
    std::fs::write(dir.join(name), b"not-an-mpq").expect("write fake");
}

fn root_over(dir: &Path) -> InstallRoot {
    InstallRoot::locate_from_exe_path(&format!("{}\\War3.exe", dir.display())).unwrap()
}

#[test]
fn missing_or_fake_war3mpq_is_gate3_e0218() {
    // 分支①：war3.mpq 缺失（其余六件小文件冒充在场）→ 码 3（E-0039 闸1/E-0132 行 3）。
    let dir = temp_root("missing");
    for (name, _) in IDENTITY_ANCHORS {
        if name != "war3.mpq" {
            fake(&dir, name);
        }
    }
    let err = verify_identity(&root_over(&dir)).unwrap_err();
    assert_eq!(
        err,
        InstallRootError::ArchiveGate3 {
            file: "war3.mpq",
            reason: ArchiveGateReason::Missing,
        }
    );
    assert_eq!(err.fatal_code(), Some(3));
    assert_eq!(err.startupstrings_line(), Some(3));

    // 分支②：war3.mpq 在档但开不了（小文件冒充）→ 码 3「开不了」面。
    let dir2 = temp_root("fake");
    for (name, _) in IDENTITY_ANCHORS {
        fake(&dir2, name);
    }
    let err2 = verify_identity(&root_over(&dir2)).unwrap_err();
    assert_eq!(
        err2,
        InstallRootError::ArchiveGate3 {
            file: "war3.mpq",
            reason: ArchiveGateReason::Unopenable,
        }
    );

    // 分支③：非 war3.mpq 件缺失 → 同归安装缺失面（码 3；P4 §4.2 表对三二进制
    // 的扩展=重建侧设计决策，见 e0218 消费注记）。
    let dir3 = temp_root("missdll");
    for (name, _) in IDENTITY_ANCHORS {
        if name != "Game.dll" {
            fake(&dir3, name);
        }
    }
    let err3 = verify_identity(&root_over(&dir3)).unwrap_err();
    assert_eq!(
        err3,
        InstallRootError::ArchiveGate3 {
            file: "Game.dll",
            reason: ArchiveGateReason::Missing,
        }
    );

    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::remove_dir_all(&dir2);
    let _ = std::fs::remove_dir_all(&dir3);
}

#[test]
fn wrong_hash_is_version_gate_0x104_e0218() {
    let corpus = Path::new(CORPUS);
    if !corpus.is_dir() {
        eprintln!(
            "skip: corpus absent ({CORPUS}) - wrong-hash branch needs a real parseable MPQ copy"
        );
        return;
    }
    // 拷真实 War3Patch.mpq 冒充 war3.mpq：在档+可开（结构真 MPQ）→ 越过码 3 面；
    // 哈希不符（表序首件 War3.exe 为小文件冒充）→ 版本闸 0x104 面。
    let dir = temp_root("wronghash");
    for (name, _) in IDENTITY_ANCHORS {
        if name != "war3.mpq" {
            fake(&dir, name);
        }
    }
    std::fs::copy(corpus.join("War3Patch.mpq"), dir.join("war3.mpq")).expect("copy real mpq");

    let err = verify_identity(&root_over(&dir)).unwrap_err();
    match &err {
        InstallRootError::VersionGate0x104 { file, .. } => assert_eq!(*file, "War3.exe"),
        other => panic!("expect VersionGate0x104, got {other:?}"),
    }
    assert_eq!(err.fatal_code(), Some(0x104));
    assert_eq!(err.startupstrings_line(), Some(6));

    let _ = std::fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------------------------
// 真语料定位链（语料门：缺席=显式跳过；在=七件校验+四档开链全过）
// ---------------------------------------------------------------------------

#[test]
fn corpus_locate_verify_open_e0218() {
    let corpus = Path::new(CORPUS);
    if !corpus.is_dir() {
        eprintln!(
            "skip: corpus absent ({CORPUS}) - installroot corpus chain not applicable; \
             dir present but missing/tampered files still fail hard"
        );
        return;
    }

    let exe = corpus.join("War3.exe");
    assert!(exe.is_file(), "corpus present but War3.exe missing");

    // 定位（来源 A）+ 身份校验 + 四档开链（运行时链缺省档）。
    let opened = open_install_root_default(&exe.to_string_lossy(), &mut ArchiveChain::new())
        .expect("corpus identity + chain");
    assert_eq!(opened.root.source(), BasePathSource::ExeDir);
    assert_eq!(opened.root.base(), format!("{}\\", corpus.display()));
    assert!(opened.chain_ids.iter().all(Option::is_some), "四档全开");

    // 链序：按键降序=查找优先序（E-0044 0x20af0 插入序）。
    let mut chain = ArchiveChain::new();
    let ids = open_archive_chain(&mut chain, &opened.root).unwrap();
    let keys: Vec<i32> = chain
        .order
        .iter()
        .map(|&id| chain.archives[id].key)
        .collect();
    assert_eq!(keys, vec![8, 3, 1, 0]);
    assert_eq!(ids, opened.chain_ids);

    // 定位（来源 B 注入档，Mock 命中 InstallPath=语料目录）→ 同根同链。
    let mut store = MockRegistry::default();
    store.put_text(
        "Warcraft III",
        "InstallPath",
        &format!("{}\\", corpus.display()),
    );
    let opened_b = open_install_root_with_registry(
        &exe.to_string_lossy(),
        &mut store,
        &mut ArchiveChain::new(),
    )
    .expect("registry-branch corpus chain");
    assert_eq!(opened_b.root.source(), BasePathSource::Registry);
    assert_eq!(opened_b.root.base(), format!("{}\\", corpus.display()));
    assert!(opened_b.chain_ids.iter().all(Option::is_some));
}
