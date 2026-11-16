//! P0 资源装载基线（链侧）：locale 显式查询 × mode 派生查询形（0x22a90/#288）×
//! 嵌套 MPQ 生命周期（293 重开→装配卷解析→链序覆盖→读面）。
//!
//! 期望值来源：
//! - docs/evidence/e0093.md + e0048.md（探查环严格/宽限两级、0x1f850 编排、
//!   `#288` 导出锚 0x22250、locale/platform 键拆解）；
//! - docs/evidence/e0098.md（293 嵌套建档字段写序/0x1ff00 门/268 挂载密钥公式
//!   `(block.offset−[卷+0x130]+HashString(basename,3))^real`）+ e0044.md（链键
//!   降序=查找优先序）；
//! - docs/evidence/e0181.md 事实⑤（0x22a90 mode 派生三则）+ e0172.md（#263 唯一
//!   setter）；
//! - docs/evidence/e0130.md（嵌套 MPQ 实体面：T.mpq 双版本/war3 内
//!   War3_low·War3_med；locale_platform 全 0 语言维定案）。
//!
//! 源文件哈希与路径记录（本套件消费面）：
//! - war3.mpq = testdata/WarcraftIIIFrozenThrone/war3.mpq，sha256
//!   `0516a94a2b31ddbf63a305ee59c95e602eee817c1e7f4eb6d1968f522c74799c`
//!   （installroot::IDENTITY_ANCHORS 单源引用，tests/installroot_e0218.rs 与
//!   baseline_corpus_audit 为哈希强制面；本套件经 exists 校验在档+块表钉值
//!   间接锚定身份）；
//! - 嵌套实体块级钉值（2026-11-14 探针实测，本档登记）：
//!   war3.mpq 内 T.mpq=block6527@0x1025fd97 real=203516 flags=0x80000000、
//!   War3_low.mpq=block10569@0x18eae15e real=5479767、
//!   War3_med.mpq=block10570@0x193e7eb5 real=6591551、
//!   A.mpq=block16@0x7f9902 real=1926282（全 STORED，0x1ff00=0）；
//!   T.mpq 内嵌档头 ver=0/shift=3（扇区 0x1000）/hash_size=16/block_count=11，
//!   其 (listfile)=block9@0x31804 real=503 flags=0x80030200（fix-key+加密）。
//! - 覆盖序（E-0044 键序/E-0130 生效链）：嵌套档键 0x12 先于基档键 0；
//!   `(listfile)` 嵌套版（real 503）覆盖 war3 基档版（real 529368）。
//!
//! 语料缺失=红不跳过。

use std::path::PathBuf;

use war3::mpq::chain::{ArchiveChain, OpenedFile, HANDLE_INVALID, LAST_ERROR_INVALID_PARAM};
use war3::mpq::lookup::{LocaleKey, Outcome, LAST_ERROR_BLOCK_REJECTED};
use war3::mpq::Archive;

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);
const WAR3_MPQ: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/war3.mpq"
);
const WAR3X_MPQ: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/War3x.mpq"
);

const TOC: &[u8] = b"UI\\FrameDef\\FrameDef.toc";

fn corpus() -> PathBuf {
    let p = PathBuf::from(CORPUS);
    assert!(p.exists(), "缺基准语料目录 {CORPUS}");
    p
}

/// 0x1f850 相对路本地检查要求 gamedir 以分隔符结尾（resolve_local 直拼）。
fn gamedir() -> PathBuf {
    corpus().join("")
}

// ---------------------------------------------------------------------------
// locale/platform 显式查询（E-0093 纪律：显式传参不猜；语料=全 0 中性条目）
// ---------------------------------------------------------------------------

/// 语料 locale_platform 全 `0x0`（E-0130 语言维定案）→ 非零 locale/platform 查询
/// 经**宽限链**命中（entry locale==0 或 ==查询、platform==0 或 ==查询，E-0048 批
/// E/G 两级谓词）；命中与中性键同槽同 block。严格比对面（非零条目）语料零样本，
/// 合成探查环覆盖在 tests/mpq_e0093.rs。
#[test]
fn open_file_with_locale_grace_on_neutral_corpus() {
    let dir = gamedir();
    let mut ch = ArchiveChain::new();
    ch.open_archive(WAR3_MPQ.as_bytes(), 0, 0)
        .expect("开档失败");
    for key in [
        LocaleKey {
            locale: 0x409,
            platform: 0,
        },
        LocaleKey {
            locale: 0x409,
            platform: 0x1,
        },
        LocaleKey {
            locale: 0,
            platform: 0x2,
        },
    ] {
        let opened = ch
            .open_file_full(TOC, 0, &dir, key, 0)
            .unwrap_or_else(|e| panic!("宽限键 {key:?} 应命中: {e:?}"));
        let OpenedFile::ArchiveHit {
            filerec: Some(fid), ..
        } = opened
        else {
            panic!("挂载出口（{key:?}）");
        };
        // FrameDef.toc=block7156 real 2355B（E-0006 槽锚，与 locale 无关）。
        assert_eq!(
            ch.files[fid].block.as_ref().unwrap().entry.real_size,
            2355,
            "宽限命中同 block（{key:?}）"
        );
        // 与中性键探查同槽：链视图直接对照。
        let views = ch.node_views();
        assert_eq!(
            war3::mpq::lookup::lookup(&views, None, TOC, 0, key, &dir.to_string_lossy(), &ch.crypt),
            war3::mpq::lookup::lookup(
                &views,
                None,
                TOC,
                0,
                LocaleKey::NEUTRAL,
                &dir.to_string_lossy(),
                &ch.crypt
            ),
            "中性条目对任意查询键与中性键同出（{key:?}）"
        );
    }
}

// ---------------------------------------------------------------------------
// mode 派生查询形（0x22a90/E-0181 事实⑤ × #288/E-0048 导出锚）
// ---------------------------------------------------------------------------

/// #288 存在性形：flags 由 mode 全局派生（bit0/bit1/链空∧0 兜底）——mode 0 且链
/// 非空 → flags 0 → 本地盘门关（散文件不可见）；mode 3 → 双路本地检查开。
#[test]
fn exists_288_gate_follows_mode_global() {
    let dir = gamedir();
    let mut ch = ArchiveChain::new();
    ch.open_archive(WAR3_MPQ.as_bytes(), 0, 0)
        .expect("开档失败");
    // 门关（mode 0，链非空 → 派生 flags=0）：档内名可见、散文件不可见。
    assert!(ch.exists_288(TOC, &dir.to_string_lossy(), LocaleKey::NEUTRAL));
    let loose = corpus().join("_e0093x_gate.bin");
    std::fs::write(&loose, b"x").expect("写散文件失败");
    let loose_name = b"_e0093x_gate.bin";
    assert!(
        !ch.exists_288(loose_name, &dir.to_string_lossy(), LocaleKey::NEUTRAL),
        "mode 0：本地盘门关，散文件不可见"
    );
    // 门开（mode 3 → 派生 flags=3：basename+relative 双路）：散文件可见。
    ch.set_mode_global(3); // Storm#263（0x22220）
    assert!(ch.exists_288(loose_name, &dir.to_string_lossy(), LocaleKey::NEUTRAL));
    assert!(ch.exists_288(TOC, &dir.to_string_lossy(), LocaleKey::NEUTRAL));
    let _ = std::fs::remove_file(&loose);
}

/// 0x22a90 形文件开档：mode 3 → 本地盘出口（CreateFileA 路）；mode 0 → 档内 miss
/// （链尽 SetLastError(2)）。
#[test]
fn open_file_derived_local_disk_via_mode() {
    let dir = gamedir();
    let mut ch = ArchiveChain::new();
    ch.open_archive(WAR3_MPQ.as_bytes(), 0, 0)
        .expect("开档失败");
    let loose = corpus().join("_e0093x_open.bin");
    std::fs::write(&loose, b"loose-bytes").expect("写散文件失败");
    let name = b"_e0093x_open.bin";
    ch.set_mode_global(3);
    let opened = ch
        .open_file_derived(name, &dir, LocaleKey::NEUTRAL)
        .expect("mode 3：本地盘出口");
    assert!(
        matches!(
            opened,
            OpenedFile::LocalDisk {
                filerec: Some(_),
                ..
            }
        ),
        "268 ret2 本地盘系"
    );
    ch.set_mode_global(0);
    let err = ch
        .open_file_derived(name, &dir, LocaleKey::NEUTRAL)
        .expect_err("mode 0：门关+档内无 → miss");
    assert_eq!(err.last_error, 2, "链尽 SetLastError(2)");
    let _ = std::fs::remove_file(&loose);
}

// ---------------------------------------------------------------------------
// 嵌套 MPQ 生命周期（E-0098 293/0x1ff00 门 × attach 卷解析 × 覆盖序）
// ---------------------------------------------------------------------------

/// T.mpq 嵌套实体块级钉值（war3.mpq 内，2026-11-14 探针；293 重开的前置条件）。
#[test]
fn nested_entities_pinned_stored_flags() {
    let arch = Archive::open(std::path::Path::new(WAR3_MPQ)).expect("开档失败");
    let crypt = &mut war3::mpq::CryptTable::new();
    for (name, want_block, want_off, want_real) in [
        (&b"T.mpq"[..], 6527u32, 0x1025fd97u32, 203516u32),
        (b"War3_low.mpq", 10569, 0x18eae15e, 5479767),
        (b"War3_med.mpq", 10570, 0x193e7eb5, 6591551),
        (b"A.mpq", 16, 0x7f9902, 1926282),
    ] {
        let (_, bi) = arch
            .find(crypt, name)
            .unwrap_or_else(|| panic!("{} 探查失败", String::from_utf8_lossy(name)));
        assert_eq!(bi, want_block, "{} block 号", String::from_utf8_lossy(name));
        let b = arch.block_table[bi as usize];
        assert_eq!(b.offset, want_off, "{} 偏移", String::from_utf8_lossy(name));
        assert_eq!(
            b.real_size,
            want_real,
            "{} real",
            String::from_utf8_lossy(name)
        );
        assert_eq!(
            b.flags,
            0x8000_0000,
            "{} STORED（0x1ff00=0）",
            String::from_utf8_lossy(name)
        );
    }
    // War3x 侧 T.mpq 胜出版（E-0132 锚：block3806 real 991637）。
    let w3x = Archive::open(std::path::Path::new(WAR3X_MPQ)).expect("War3x 开档失败");
    let (_, bi) = w3x.find(crypt, b"T.mpq").expect("War3x T.mpq 探查失败");
    assert_eq!(bi, 3806);
    assert_eq!(w3x.block_table[3806].real_size, 991_637);
    // 压缩族反例：(listfile) flags 0x84000200（0x1ff00=0x200）→ 293 嵌套拒收门。
    let (_, bi) = arch
        .find(crypt, b"(listfile)")
        .expect("(listfile) 探查失败");
    assert_eq!(arch.block_table[bi as usize].flags, 0x8400_0200);
}

/// 293 重开 T.mpq（STORED 过 0x1ff00 门）→ 装配卷解析（`Archive::open_at` 双表）
/// → 链序嵌套键最高 → `(listfile)` 覆盖序落嵌套版 → **fix-key 链读面可解**。
///
/// 裁决史（E-0098 增补段）：268 挂载密钥公式 `(block.offset−[卷+0x130]+key)^real`
/// （逐址 0x22f12-0x22f28）与 2026-11-14 探针「不减嵌套基址」口径（T.mpq 内
/// (listfile) 密钥自洽可解 503B）曾登记为矛盾候选。2026-11-16 裁决定谳
/// （probe_e0098_fixkey_rebase，18 断言双跑同哈希）：**表装载体 0x15020a90 的
/// 重定基环**（0x15020d3b：`cmp [卷+0x130],0` 基准档跳过；循环体逐节点
/// `node[0]+=[卷+0x130]`，0 节点跳过，步进 0x2C）把内存块节点 offset 重定基为
/// archive_pos+盘上相对——268 减法项减回的正是该重定基，净算术=盘上相对
/// offset 直接进键，基准/嵌套档统一；探针两口径=同算术异坐标系，矛盾销案。
/// 产品 `mount_filerec` 按「重定基（跳 0）+减回」净算术建模，链面读Err钉死
/// 随之解除；offset==0 怪癖（不重定基→减法产生 0−archive_pos 回绕）一并
/// 转录（语料无该形态样本，无断言面）。沿留：装载体静态零直引=间接接口
/// 调用链未定位（不碍算术，三环字节钉死）。
#[test]
fn nested_reopen_t_mpq_attach_and_override() {
    let dir = gamedir();
    let mut ch = ArchiveChain::new();
    ch.open_archive(WAR3_MPQ.as_bytes(), 0, 0)
        .expect("开档失败");

    // 293 重开（mode 派生：mode 0+链非空 → flags 0；嵌套 STORED 过门）。
    let nid = ch
        .reopen_archive(b"T.mpq", 0x12, 6, &dir)
        .expect("293 嵌套重开失败");
    let rec = &ch.archives[nid];
    assert_eq!(rec.archive_pos, 0x1025_fd97, "+0x130=[block+0]（探针钉值）");
    assert_eq!(
        rec.file_size,
        203_516u32.wrapping_add(0x1025_fd97),
        "+0x134=[block+8]+[block+0]"
    );
    assert_eq!(
        ch.order.first(),
        Some(&nid),
        "嵌套键 0x12 最高，先于基档键 0"
    );

    // 装配卷解析（attach 前缺卷=查询跳过）。
    assert!(
        ch.archives[nid].volume.is_none(),
        "建档段不解析表（E-0098）"
    );
    let views = ch.node_views();
    assert!(
        matches!(
            war3::mpq::lookup::lookup(
                &views, None, b"(listfile)", 0, LocaleKey::NEUTRAL,
                &dir.to_string_lossy(), &ch.crypt
            ),
            Outcome::Archive { node, .. } if ch.order[node] == 0,
        ),
        "attach 前：嵌套节点无卷，(listfile) 命中基档（键 0）"
    );
    ch.attach_nested_volume(nid).expect("嵌套卷解析失败");
    let vol = ch.archives[nid].volume.as_ref().expect("attach 后有卷");
    // T.mpq 内嵌档头钉值（探针 2026-11-14）。
    assert_eq!(vol.hash_table.len(), 16, "hash_size=16");
    assert_eq!(vol.block_table.len(), 11, "block_count=11");
    assert_eq!(vol.sector_size(), 0x1000, "shift=3（扇区 0x1000）");

    // 覆盖序到嵌套档：(listfile) 命中嵌套版（real 503）而非基档版（529368）。
    let opened = ch
        .open_file(b"(listfile)", 0, &dir)
        .expect("(listfile) 链挂载失败");
    let OpenedFile::ArchiveHit {
        filerec: Some(fid), ..
    } = opened
    else {
        panic!("挂载出口");
    };
    assert_eq!(ch.files[fid].volume, Some(nid), "父卷=嵌套档（覆盖序生效）");
    assert_eq!(
        ch.files[fid].block.as_ref().unwrap().entry.real_size,
        503,
        "嵌套版 (listfile)（基档版 529368 被覆盖）"
    );
    assert_eq!(
        ch.files[fid].os_handle, HANDLE_INVALID,
        "挂载 FILEREC 句柄=-1"
    );

    // 直读口径（open_at，archive_pos=0）：explode（marker 0x08）503B 可解。
    let mut direct =
        Archive::open_at(std::path::Path::new(WAR3_MPQ), 0x1025_fd97).expect("直开嵌套档失败");
    let plain = direct
        .read_file(&ch.crypt, b"(listfile)")
        .expect("直读口径应可解（探针双案对照的 A 案）");
    assert_eq!(plain.len(), 503);

    // 链面口径（重定基+减回净算术，2026-11-16 裁决）：读面可解，且与直读
    // 口径逐字节全等——两口径在净算术下统一（矛盾销案，见本测头注）。
    let mut buf = vec![0u8; 503];
    let n = ch
        .read_file_rec(fid, 0, &mut buf)
        .expect("链面读应可解（重定基+减回净算术）");
    assert_eq!(n, 503);
    assert_eq!(buf, plain, "链面与直读口径字节级全等");
}

/// attach 的边界：非嵌套档（无父 FILEREC，266 基准建档）→ 0x57 断言面。
#[test]
fn attach_nested_volume_rejects_base_archive() {
    let mut ch = ArchiveChain::new();
    let vol = ch
        .open_archive(WAR3_MPQ.as_bytes(), 0, 0)
        .expect("开档失败");
    let err = ch.attach_nested_volume(vol).unwrap_err();
    assert_eq!(err.last_error, LAST_ERROR_INVALID_PARAM, "NULL 断言码 0x57");
}

/// 293 压缩族拒收门第二语料样本：(listfile)（0x1ff00=0x200）→ 0x3ee
/// （tests/mpq_chain_e0110.rs 已有 TOC 变体；本测以 (listfile) 收录第二钉值）。
#[test]
fn reopen_293_rejects_compressed_listfile() {
    let dir = gamedir();
    let mut ch = ArchiveChain::new();
    ch.open_archive(WAR3_MPQ.as_bytes(), 0, 0)
        .expect("开档失败");
    let err = ch.reopen_archive(b"(listfile)", 4, 6, &dir).unwrap_err();
    assert_eq!(err.last_error, LAST_ERROR_BLOCK_REJECTED, "0x1ff00 → 0x3ee");
}
