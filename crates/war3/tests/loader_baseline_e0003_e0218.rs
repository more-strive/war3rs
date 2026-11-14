//! P0 资源装载基线（loader 侧）：`-datadir`/注册表/exe 目录定位序 × Allow Local
//! Files 门（#423→FUN_6f021080→#263）× 四档开链覆盖序 × 失败路径。
//!
//! 期望值来源：
//! - docs/evidence/e0003.md（装载序主体 FUN_6f020e20：#423 读 Allow Local Files
//!   → 两表循环 #266 → Patch 直开）+ e0044.md（REA 互证① FUN_6f021080 桩体
//!   `DAT_6fbb7ff8=ECX; 0x497d0(); Storm#263(-(DAT!=0)&3)`、勘误② `-datadir` 槽 4
//!   首字节非 0 才 #270、覆盖方向键序）；
//! - docs/evidence/e0218.md 事实③④（#270 三分支语义/`-datadir` 缺省=exe 目录
//!   懒重建定案）+ 定位刀消费注记（installroot.rs L1–L4）；
//! - docs/evidence/e0172.md（#263=模式全局唯一 setter）+ e0181.md 事实⑤（0x22a90
//!   mode 派生三则）；
//! - docs/evidence/e0130.md（生效链=War3Patch→War3xLocal→War3x→war3；teen 死支）。
//!
//! 源文件哈希与路径记录（本套件消费面）：
//! - testdata/WarcraftIIIFrozenThrone 四档案 sha256 由
//!   `war3::loader::installroot::IDENTITY_ANCHORS` 单源承载（tests/installroot_e0218.rs
//!   与 baseline_corpus_audit 为全量哈希强制面）；本套件对 war3.mpq 实算流式
//!   SHA-256 对锚（451,831,950B，消费面主档）。
//! - 覆盖序记录：链键降序 `[8, 3, 1, 0]`（War3Patch→War3xLocal→War3x→war3，
//!   E-0044 键序=E-0130 生效链）；`UI\war3skins.txt` 生效源=War3Patch.mpq
//!   （E-0130 面二锚 43953B）。
//!
//! 语料缺失=红不跳过。

use std::path::PathBuf;

use war3::loader::baseline::{
    allow_local_files_value, apply_allow_local_files, assemble_baseline, locate_baseline,
    open_baseline, OpenedBaseline,
};
use war3::loader::installroot::{
    sha256_file, BasePathSource, InstallRoot, InstallRootError, IDENTITY_ANCHORS,
};
use war3::mpq::chain::{ArchiveChain, OpenedFile};
use war3::mpq::lookup::LocaleKey;
use war3::mpq::Archive;
use war3::prefs::RegistryStore;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const WAR3_MPQ: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/war3.mpq"
);
const WAR3PATCH_MPQ: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/War3Patch.mpq"
);
const WAR3SKINS: &[u8] = b"UI\\war3skins.txt";

fn corpus() -> PathBuf {
    let p = PathBuf::from(CORPUS);
    assert!(p.exists(), "缺基准语料目录 {CORPUS}");
    p
}

// ---------------------------------------------------------------------------
// Mock RegistryStore（read_int 消费面；text 面仿 installroot_e0218 Mock 形态）
// ---------------------------------------------------------------------------

#[derive(Default)]
struct MockRegistry {
    texts: Vec<(String, String, String)>,
    ints: Vec<(String, String, i32)>,
}

impl MockRegistry {
    fn put_text(&mut self, key: &str, value: &str, data: &str) {
        self.texts.push((key.into(), value.into(), data.into()));
    }
    fn put_int(&mut self, key: &str, value: &str, data: i32) {
        self.ints.push((key.into(), value.into(), data));
    }
}

impl RegistryStore for MockRegistry {
    fn read_int(&mut self, key: &str, value: &str) -> Option<i32> {
        self.ints
            .iter()
            .find(|(k, v, _)| k == key && v == value)
            .map(|(_, _, d)| *d)
    }
    fn read_text(&mut self, key: &str, value: &str) -> Option<String> {
        self.texts
            .iter()
            .find(|(k, v, _)| k == key && v == value)
            .map(|(_, _, d)| d.clone())
    }
    fn write_int(&mut self, _key: &str, _value: &str, _data: i32) -> bool {
        false
    }
    fn write_text(&mut self, _key: &str, _value: &str, _data: &str) -> bool {
        false
    }
}

// ---------------------------------------------------------------------------
// 定位序（C：-datadir 已证 → B：注册表注入 → A：exe 目录已证缺省）
// ---------------------------------------------------------------------------

/// `InstallRoot::locate_from_boot`（FUN_6f020e20 归档闸段，C→A）：
/// `-datadir` 非空（首字节非 0 门，E-0044 勘误②）→ #270 非空分支（0x104 容量+
/// 缺尾杠补）；空串/缺省 → exe 目录回落（两路径观测等价，见 installroot 注记）；
/// 超容 → 0xa1 面不猜、报错。
#[test]
fn locate_from_boot_datadir_face() {
    // C：非空 → 缺尾杠补。
    let root = InstallRoot::locate_from_boot("C:\\games\\w3\\War3.exe", Some("D:\\datadir"))
        .expect("datadir 定位失败");
    assert_eq!(root.base(), "D:\\datadir\\");
    assert_eq!(root.source(), BasePathSource::Datadir);
    // C：已有尾杠不重复补。
    let root = InstallRoot::locate_from_boot("C:\\games\\w3\\War3.exe", Some("D:\\datadir\\"))
        .expect("datadir 定位失败");
    assert_eq!(root.base(), "D:\\datadir\\");
    // 空串 = 首字节 0 门不成立 → 不带值调 #270 → exe 目录回落（E-0044 勘误②）。
    let root =
        InstallRoot::locate_from_boot("C:\\games\\w3\\War3.exe", Some("")).expect("空串回落失败");
    assert_eq!(root.base(), "C:\\games\\w3\\");
    assert_eq!(root.source(), BasePathSource::ExeDir);
    // 缺省 → 同回落（E-0218 事实④）。
    let root =
        InstallRoot::locate_from_boot("C:\\games\\w3\\War3.exe", None).expect("缺省定位失败");
    assert_eq!(root.base(), "C:\\games\\w3\\");
    assert_eq!(root.source(), BasePathSource::ExeDir);
    // 0x104 容量（含 NUL）：补杠后 0x104 字符 → 溢出报错（#270 溢出面=断言 0xa1，
    // 不猜实现）。
    let long = "D:\\".to_string() + &"x".repeat(0x102);
    let err = InstallRoot::locate_from_boot("C:\\g\\War3.exe", Some(&long)).unwrap_err();
    assert!(
        matches!(err, InstallRootError::PathTooLong { .. }),
        "得 {err:?}"
    );
}

/// 基线定位序 C→B→A（`locate_baseline`）：datadir 在场压过注册表命中；datadir
/// 缺省+注册表命中走 B；双缺省回落 A。
#[test]
fn locate_baseline_precedence() {
    let mut store = MockRegistry::default();
    store.put_text("Warcraft III", "InstallPath", "R:\\installed\\");
    // C 压 B。
    let root = locate_baseline("C:\\exe\\dir\\War3.exe", Some("D:\\dd"), Some(&mut store))
        .expect("C>B 定位失败");
    assert_eq!(root.source(), BasePathSource::Datadir);
    // B（datadir 缺省）。
    let root =
        locate_baseline("C:\\exe\\dir\\War3.exe", None, Some(&mut store)).expect("B 定位失败");
    assert_eq!(root.source(), BasePathSource::Registry);
    assert_eq!(root.base(), "R:\\installed\\");
    // A（双缺省）。
    let root =
        locate_baseline::<MockRegistry>("C:\\exe\\dir\\War3.exe", None, None).expect("A 定位失败");
    assert_eq!(root.source(), BasePathSource::ExeDir);
}

// ---------------------------------------------------------------------------
// Allow Local Files 门（#423 → FUN_6f021080 → Storm#263）
// ---------------------------------------------------------------------------

/// `#423("Warcraft III","Allow Local Files")` 读值 → 「成功且值非 0」布尔；门施加
/// `-(DAT!=0)&3` → 模式全局 3/0（E-0044 互证①；#263 唯一 setter，E-0172）。
#[test]
fn allow_local_files_gate_to_mode_global() {
    let mut miss = MockRegistry::default();
    assert!(!allow_local_files_value(&mut miss), "miss → false");
    let mut zero = MockRegistry::default();
    zero.put_int("Warcraft III", "Allow Local Files", 0);
    assert!(!allow_local_files_value(&mut zero), "值 0 → false");
    let mut one = MockRegistry::default();
    one.put_int("Warcraft III", "Allow Local Files", 1);
    assert!(allow_local_files_value(&mut one), "值非 0 → true");

    let mut ch = ArchiveChain::new();
    let gate = apply_allow_local_files(&mut ch, true);
    assert_eq!(gate.dat_flag, true, "DAT_6fbb7ff8 存值");
    assert_eq!(gate.mode_global, 3, "-1&3=3（bit0|bit1 双路本地检查）");
    assert_eq!(ch.mode_global, 3, "Storm#263 施加 [0x1504c44c]");
    let gate = apply_allow_local_files(&mut ch, false);
    assert_eq!(gate.mode_global, 0, "-0&3=0（门全关）");
    assert_eq!(ch.mode_global, 0);
}

// ---------------------------------------------------------------------------
// 基线装配（真语料）：身份锚 + 四档开链覆盖序 + 门 + 读取
// ---------------------------------------------------------------------------

/// 语料装配：war3.mpq 流式哈希对锚（源文件哈希记录）→ 四档全开
/// `override_keys==[8,3,1,0]` → 门缺省关 → 覆盖序读面（war3skins.txt 生效源=
/// War3Patch，内容与 patch 直读逐字节一致）→ 缺失名失败路径（链尽码 2）。
#[test]
fn assemble_baseline_corpus_override_order() {
    // 源哈希实算（IDENTITY_ANCHORS[6]=war3.mpq）。
    let want_war3 = IDENTITY_ANCHORS[6].1;
    let got = sha256_file(std::path::Path::new(WAR3_MPQ)).expect("哈希流读失败");
    assert_eq!(got, want_war3, "war3.mpq 身份锚（源文件哈希记录）");

    let exe = corpus().join("War3.exe");
    let root = InstallRoot::locate_from_exe_path(&exe.to_string_lossy()).expect("定位失败");
    let mut ch = ArchiveChain::new();
    let opened: OpenedBaseline =
        assemble_baseline::<MockRegistry>(&root, None, &mut ch).expect("基线装配失败");
    assert_eq!(
        opened.override_keys,
        vec![8, 3, 1, 0],
        "覆盖优先序（E-0044 键序）"
    );
    assert_eq!(
        opened.install.chain_ids,
        [Some(0), Some(1), Some(2), Some(3)]
    );
    assert_eq!(opened.allow_local_files, None, "store 未注入 → 门读缺省");
    assert_eq!(
        opened.mode_global, 0,
        "缺省门关（#423 miss → false → #263(0)）"
    );

    // 覆盖序读面：war3skins.txt 多档在档 → 键 8 档（War3Patch）胜出。
    let dir = corpus().join("");
    let hit = ch
        .open_file_full(WAR3SKINS, 0, &dir, LocaleKey::NEUTRAL, 0)
        .expect("链查失败");
    let OpenedFile::ArchiveHit {
        filerec: Some(fid), ..
    } = hit
    else {
        panic!("挂载出口");
    };
    let winner = ch.files[fid].volume.expect("父卷");
    assert_eq!(
        ch.archives[winner].key, 8,
        "生效源=War3Patch.mpq（E-0130 面二锚）"
    );
    let real = ch.files[fid].block.as_ref().unwrap().entry.real_size;
    let mut buf = vec![0u8; real as usize];
    let n = ch.read_file_rec(fid, 0, &mut buf).expect("链读失败");
    assert_eq!(n, real as usize);
    let mut patch = Archive::open(std::path::Path::new(WAR3PATCH_MPQ)).expect("patch 直开失败");
    let expect = patch
        .read_file(&ch.crypt, WAR3SKINS)
        .expect("patch 直读失败");
    assert_eq!(
        expect.len(),
        43_953,
        "war3skins.txt 生效版 43953B（E-0130 锚）"
    );
    assert_eq!(buf, expect, "链覆盖序读=生效档直读（逐字节）");

    // 缺失名失败路径：链尽 SetLastError(2)（E-0048 ret0 形）。
    let err = ch
        .open_file_full(b"__baseline_absent__.txt", 0, &dir, LocaleKey::NEUTRAL, 0)
        .expect_err("缺失名应 miss");
    assert_eq!(err.last_error, 2);
}

/// 完整链失败路径（open_baseline=定位→L4 校验→装配）：安装缺失面在哈希前短路
/// （七件在档性先于流式校验，P4 §4.1 顺序）→ 归档闸码 3 / startupstrings 行 3。
#[test]
fn open_baseline_missing_root_short_circuits() {
    let mut ch = ArchiveChain::new();
    let err =
        open_baseline::<MockRegistry>("X:\\__baseline_missing__\\War3.exe", None, None, &mut ch)
            .unwrap_err();
    assert!(
        matches!(
            &err,
            InstallRootError::ArchiveGate3 {
                file: "War3.exe",
                ..
            }
        ),
        "首锚缺失面（得 {err:?}）"
    );
    assert_eq!(err.fatal_code(), Some(3), "归档闸致命码 3（E-0039 闸1）");
    assert_eq!(err.startupstrings_line(), Some(3), "行 3（E-0132 消费链）");
    assert!(ch.chain_empty(), "失败不开链");
}
