//! E-0232 证据检查：启动壳尾部与 GameMain 闸门记录源。
//!
//! 期望值取自 docs/evidence/e0232.md（面A 壳尾部零桥探针 + 面B 桥汇编 + 面C
//! Storm!279）：CRT 退出门控两标志写站/宿主/静态取值、blizzard.ax 降级支四态
//! 锚、初始化器两表与五个 SSE 非注册形、BN 装载宿主三面零引用、`font\font.*`
//! 四档在档矩阵与 srand(0x150b) 密钥流、版本闸 count≥阈值语义。
//! 语料缺失=红，不做跳过（loader_e0034 同口径）。

mod common;

use common::sha256;
use std::path::Path;
use war3::loader::shelltail::{
    blizzard_ax_path, crt_exit_route, gate_prng_key, initterm_entries, managed_app_flag,
    observe_crt_exit, pointer_references, sse_initializer_entries, BlizzardAxPath, CrtExitRoute,
    BN_LOADER_HOSTS, DEGRADE_CONVERGE_RVA, DEGRADE_DIGEST_JNE_RVA, DEGRADE_LOAD_JE_RVA,
    DEGRADE_PROC_JE_RVA, DEGRADE_READ_TEST_RVA, GATE_EXPECTED_IDS, GATE_MARKER,
    GATE_RECORD_FILE_SIZE, GATE_RECORD_NAMES, GATE_THRESHOLDS, H4_IMMEDIATE, INITTERM_E_RANGE,
    INITTERM_RANGE, MANAGED_CHECK_HOST_RVA, SSE_INITIALIZER_ENTRIES,
};
use war3::loader::{self, LoadError};
use war3::mpq::{Archive, CryptTable};
use war3::pe::PeImage;

fn corpus(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../testdata/WarcraftIIIFrozenThrone")
        .join(name)
}

fn load_exe() -> Vec<u8> {
    let p = corpus("War3.exe");
    assert!(p.exists(), "缺基准语料 War3.exe");
    std::fs::read(&p).expect("语料读取失败")
}

const WAR3_EXE_SHA256: &str = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2";
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn parse_exe() -> PeImage<'static> {
    let raw = load_exe();
    assert_eq!(hex(&sha256(&raw)), WAR3_EXE_SHA256, "War3.exe 身份门");
    // 'static：语料字节在整个测试进程内存活（Box 泄漏避免生命周期纠缠）。
    let leaked: &'static [u8] = Box::leak(raw.into_boxed_slice());
    PeImage::parse(leaked).expect("War3.exe 解析失败")
}

#[test]
fn war3_exe_identity_and_crt_exit_gate() {
    let image = parse_exe();
    let gate = observe_crt_exit(&image).expect("CRT 退出门控读数失败");
    // 引用全景：0x46c214 双写一读（E-0154）；0x46c218 写1+cmp2；0x46c210 写1+cmp1。
    assert_eq!(gate.mainret_refs.len(), 3);
    assert_eq!(gate.managed_refs.len(), 3);
    assert_eq!(gate.cctor_refs.len(), 2);
    assert_eq!(gate.managed_write, 0x44e8);
    assert_eq!(gate.cctor_write, 0x4646);
    // 写站宿主=0x44a0（_initterm_e 表1 首成员）。
    let (t1, _t2) = initterm_entries(&image).expect("初始化器表读数失败");
    assert_eq!(
        t1.first(),
        Some(&(MANAGED_CHECK_HOST_RVA + 0x400000)),
        "表1 首成员=0x44a0（0x46c218 写站宿主）"
    );
    // 本映像静态取值：COM 描述符目录空 ⇒ managedapp=0。
    assert!(!managed_app_flag(&image), "War3.exe COM 目录须为空");
    // ⇒ 启动体两尾路由：GameMain 返回值（恒 0，E-0035）→ exit(0)。
    assert_eq!(
        crt_exit_route(managed_app_flag(&image), false, 0, false),
        CrtExitRoute::Terminate {
            code: 0,
            exception_path: false
        }
    );
    assert_eq!(
        crt_exit_route(managed_app_flag(&image), false, 0x1d, true),
        CrtExitRoute::Terminate {
            code: 0x1d,
            exception_path: true
        }
    );
}

#[test]
fn initterm_tables_and_sse_nonregistering_entries() {
    let image = parse_exe();
    let (t1, t2) = initterm_entries(&image).expect("初始化器表读数失败");
    assert_eq!(INITTERM_E_RANGE, (0x45c960, 0x45c970));
    assert_eq!(t1.len(), 3, "表1 三成员（E-0171 登记）");
    assert_eq!(t1, [0x4044a0, 0x404384, 0x404bed]);
    assert_eq!(INITTERM_RANGE, (0x45c7fc, 0x45c95c));
    assert_eq!(t2.len(), 87, "表2 88 槽 87 非零");
    assert_eq!(t2.first(), Some(&0x404559), "表2 首项=pre_cpp_init");
    // 五个非注册形=SSE 浮点全局初始化器（入口形锚分类）。
    let sse = sse_initializer_entries(&image, &t2);
    assert_eq!(sse, SSE_INITIALIZER_ENTRIES);
    assert_eq!(sse.len(), 5, "非注册形恰五项（82+5=87）");
}

#[test]
fn blizzard_ax_degrade_anchors_and_path_model() {
    let image = parse_exe();
    // 降级支四锚（字节位）：读判位/摘要不等/装载失败/取址失败。
    for (rva, want) in [
        (DEGRADE_READ_TEST_RVA, &[0x85u8, 0xc0][..]),
        (DEGRADE_DIGEST_JNE_RVA, &[0x75, 0x35][..]),
        (DEGRADE_LOAD_JE_RVA, &[0x74, 0x19][..]),
        (DEGRADE_PROC_JE_RVA, &[0x74, 0x02][..]),
    ] {
        assert_eq!(
            image.read(rva, want.len()),
            Some(want),
            "降级支锚 {rva:#x} 字节不符"
        );
    }
    // 汇聚点=push "Game.dll"。
    assert_eq!(DEGRADE_CONVERGE_RVA, 0x237e);
    assert_eq!(image.read(0x237e, 1), Some(&[0x68][..]));
}

#[test]
fn h4_immediate_unique_in_text() {
    // h4 立即数（0xdeeefc6a 小端）在 .text 的唯一性：显式重扫（.text 文件偏移
    // 0x400、RVA 0x1000，loader_e0034 同口径基址）。
    let raw = load_exe();
    // .text 文件偏移 0x400、RVA 0x1000（loader_e0034 同口径基址）。
    let pat = H4_IMMEDIATE;
    let mut hits = Vec::new();
    let text = &raw[0x400..0x400 + 0x5a400];
    let mut i = 0;
    while i + 4 <= text.len() {
        if &text[i..i + 4] == &pat {
            hits.push(0x1000 + i as u32);
        }
        i += 1;
    }
    assert_eq!(
        hits,
        vec![0x22db],
        "h4 立即数唯一=桩内写入点（无第二比较点）"
    );
}

#[test]
fn bn_loader_hosts_dead_code_negative_evidence() {
    let raw = load_exe();
    // 三面负证据：0x31040/0x311f0/0x30a80 的 VA 4 字节等值全文件零命中。
    for host_va in [
        BN_LOADER_HOSTS[0] + 0x400000,
        BN_LOADER_HOSTS[1] + 0x400000,
        0x4030a80,
    ] {
        assert!(
            pointer_references(&raw, host_va).is_empty(),
            "BN 装载宿主 {host_va:#x} 出现指针引用（应为死码孤岛）"
        );
    }
    // 0x30a80 仅被岛内互调（0x3110f/0x31287）。
    let image = PeImage::parse(Box::leak(load_exe().into_boxed_slice())).unwrap();
    let callers = loader::direct_callers(&image, 0x30a80).expect("直调扫描失败");
    assert_eq!(callers, [0x3110f, 0x31287]);
}

#[test]
fn gate_record_files_corpus_matrix() {
    // 四档 × 四名在档矩阵 + 块元数据（e0232-recordsrc.txt ④节钉值）。
    let expect: &[(&str, [&str; 4])] = &[
        // (archive, [gid, exp, clh, ccd]——值=块号字符串或 "MISS")
        ("war3.mpq", ["10704", "MISS", "10705", "10706"]),
        ("War3x.mpq", ["MISS", "5863", "MISS", "5864"]),
        ("War3xLocal.mpq", ["MISS", "MISS", "MISS", "MISS"]),
        ("War3Patch.mpq", ["109", "108", "107", "106"]),
    ];
    let crypt = CryptTable::new();
    for (arc_name, want_blocks) in expect {
        let arch = Archive::open(&corpus(arc_name)).expect("归档打开失败");
        for (i, name) in GATE_RECORD_NAMES.iter().enumerate() {
            match arch.find(&crypt, name.as_bytes()) {
                Some((_slot, block)) => {
                    assert_ne!(
                        want_blocks[i], "MISS",
                        "{arc_name}:{name} 应为 MISS（E-0232 在档矩阵）"
                    );
                    assert_eq!(
                        block.to_string(),
                        want_blocks[i],
                        "{arc_name}:{name} 块号不符"
                    );
                    let b = &arch.block_table[block as usize];
                    assert_eq!(
                        b.real_size, GATE_RECORD_FILE_SIZE,
                        "{arc_name}:{name} 实长=72"
                    );
                    assert!(b.exists(), "{arc_name}:{name} 存在位置位");
                }
                None => {
                    assert_eq!(
                        want_blocks[i],
                        "MISS",
                        "{arc_name}:{name} 应在档（期望块 {want}）",
                        want = want_blocks[i]
                    );
                }
            }
        }
    }
}

#[test]
fn gate_expected_tables_and_marker() {
    assert_eq!(GATE_EXPECTED_IDS, [[0xe, 0xf, 0x10], [0x12, 0x13, 0]]);
    assert_eq!(GATE_THRESHOLDS, [1, 2]);
    assert_eq!(GATE_MARKER, "sgubon");
    assert_eq!(GATE_MARKER.chars().rev().collect::<String>(), "nobugs");
}

#[test]
fn gate_prng_key_stream() {
    let key = gate_prng_key(0x150b);
    assert_eq!(
        key,
        [
            0xde, 0x88, 0x2a, 0x14, 0xdb, 0x23, 0xe3, 0x8f, 0xb3, 0xfb, 0x7b, 0xa4, 0x22, 0xeb,
            0x34, 0x18, 0x22, 0x15, 0x7a, 0x00
        ],
        "srand(0x150b) 密钥流与探针钉值不符"
    );
}

#[test]
fn version_gate_record_count_semantics() {
    use war3::loadsrc::VersionGate;
    // count≥阈值（无符号 ≥，E-0232 事实⑧定案）：
    let mut g = VersionGate::new();
    g.probe(0, true, 1, 0xe); // gid 到手（count=1）：ROC 旗标置位
    assert!(g.flag(0));
    g.probe(1, true, 1, 0x12); // exp 未到手（count=1<2）：TFT 旗标不动
    assert!(!g.flag(1));
    g.probe(1, true, 2, 0x12); // 两记录齐（count=2）：TFT 旗标置位
    assert!(g.flag(1));
    // 外门 group<count：count=0 时两组均不写。
    let mut g0 = VersionGate::new();
    g0.probe(0, true, 0, 0xe);
    assert!(!g0.flag(0));
    // 期望表 miss（id=0x99）不写旗标。
    let mut gm = VersionGate::new();
    gm.probe(0, true, 2, 0x99);
    assert!(!gm.flag(0));
    // 0x13=TFT 备选域（语言门联动，e0232 事实⑧）。
    let mut gl = VersionGate::new();
    gl.probe(1, true, 2, 0x13);
    assert!(gl.flag(1));
}

#[test]
fn blizzard_ax_path_model_four_variants() {
    assert_eq!(
        blizzard_ax_path(false, false, false, false),
        BlizzardAxPath::NoFile
    );
    assert_eq!(
        blizzard_ax_path(true, false, true, true),
        BlizzardAxPath::DigestMismatch
    );
    assert_eq!(
        blizzard_ax_path(true, true, false, true),
        BlizzardAxPath::DigestMismatch
    );
    assert_eq!(
        blizzard_ax_path(true, true, true, false),
        BlizzardAxPath::LoadedWithoutRegister
    );
    assert_eq!(
        blizzard_ax_path(true, true, true, true),
        BlizzardAxPath::Registered
    );
}

#[test]
fn game_dll_identity_for_record_face() {
    let p = corpus("Game.dll");
    assert!(p.exists(), "缺基准语料 Game.dll");
    let raw = std::fs::read(&p).expect("语料读取失败");
    assert_eq!(hex(&sha256(&raw)), GAME_DLL_SHA256, "Game.dll 身份门");
    // 四名常量在 Game.dll .rdata 原文（E-0232 事实⑦）。
    for name in GATE_RECORD_NAMES {
        assert!(
            raw.windows(name.len()).any(|w| w == name.as_bytes()),
            "缺名字常量 {name}"
        );
    }
    assert!(raw.windows(6).any(|w| w == GATE_MARKER.as_bytes()));
}

// 消极路径：错误锚点须产生结构化错误而非静默通过（失败分支面）。
#[test]
fn crt_exit_route_combinations() {
    // observe 的锚点校验在语料上恒过；这里锁路由模型的 managed/cctor 组合面。
    let routes = [
        crt_exit_route(false, false, 0, false),
        crt_exit_route(true, false, 0, false),
        crt_exit_route(true, true, 0, false),
    ];
    assert_eq!(
        routes[0],
        CrtExitRoute::Terminate {
            code: 0,
            exception_path: false
        }
    );
    assert_eq!(routes[1], CrtExitRoute::CexitReturn { mainret: 0 });
    assert_eq!(routes[2], CrtExitRoute::CexitReturn { mainret: 0 });
}

// 未用 import 收口（LoadError 仅在 doc 链接中提及；显式使用一次以固证面）。
#[test]
fn load_error_variant_surface() {
    let e = LoadError::Shape {
        what: "E-0232",
        at: 0,
    };
    assert!(matches!(e, LoadError::Shape { .. }));
}

// ---------------------------------------------------------------------------
// E-0232 面B 消费刀：解码器转录（loadsrc::codec）值锚与单元锚。
// 值锚来源=evidence/summaries/e0232-codec.txt（零桥探针双跑同 sha256，
// 尾校验 oracle 全过=内建正确性门）。
// ---------------------------------------------------------------------------

use war3::loadsrc::codec::{
    decode_record, idea_apply, idea_inv, idea_ks_dk, idea_ks_ek, idea_mul, sha1le_compress,
    RecordCodec, RecordDecodeError, SHA1LE_IV,
};

/// 读一档记录内容（基档=明文直读、Patch=扇区偏移表+zlib，`read_file` 同口径）。
fn read_record(archive: &str, record: &str) -> Vec<u8> {
    let mut arch = Archive::open(&corpus(archive)).expect("归档打开失败");
    let crypt = CryptTable::new();
    let name = format!("font\\font.{record}");
    arch.read_file(&crypt, name.as_bytes())
        .unwrap_or_else(|e| panic!("{archive}:{record} 抽取失败: {e}"))
}

#[test]
fn gate_record_decoder_unit_anchors() {
    // FUN_6f315c60 逆元（零桥钉定：0/1 直返、mod 65537、结果 &0xffff）。
    assert_eq!(idea_inv(0), 0);
    assert_eq!(idea_inv(1), 1);
    assert_eq!(idea_inv(2), 0x8001);
    assert_eq!(idea_inv(0x8001), 2);
    assert_eq!(idea_inv(0xffff), 0x8000);
    // 群自洽：mul(a, inv(a)) == 1（0 经 0↔65536 约定同样成立）。
    for a in [0u16, 1, 2, 0x8001, 0xffff] {
        assert_eq!(idea_mul(a, idea_inv(a)), 1, "a={a}");
    }
    // FUN_6f315cd0 乘法 0 支：mul(0,5) = 1-5（65536·5 mod 65537 的 16 位表示）。
    assert_eq!(idea_mul(0, 5), 0xfffc);
    assert_eq!(idea_mul(5, 0), 0xfffc);
    assert_eq!(idea_mul(2, 0x8001), 1);

    // FUN_6f315b30 密钥编排滑窗（推进基 ROL-25；探针钉值）。
    let key16: [u8; 16] = core::array::from_fn(|i| i as u8);
    let ek = idea_ks_ek(&key16);
    assert_eq!(
        &ek[..8],
        &[0x0100, 0x0302, 0x0504, 0x0706, 0x0908, 0x0b0a, 0x0d0c, 0x0f0e]
    );
    assert_eq!(
        &ek[8..16],
        &[0x040a, 0x080e, 0x0c12, 0x1016, 0x141a, 0x181e, 0x1c02, 0x0006]
    );
    assert_eq!(&ek[48..], &[0xc081, 0x4101, 0xc182, 0x4202]);

    // FUN_6f3159e0 逆编排（dk 布局=教科书 IDEA 逆表）。
    let dk = idea_ks_dk(&ek);
    assert_eq!(&dk[0..6], &[0x64ce, 0xbeff, 0x3e7e, 0x953e, 0x41a1, 0x81e1]);
    assert_eq!(&dk[48..], &[0xff01, 0xfcfe, 0xfafc, 0x816d]);

    // FUN_6f3155d0 SHA1LE 变体锚（LE W+SAR 移位——值≠标准 SHA-1 即变体锁）。
    let block: [u8; 64] = core::array::from_fn(|i| i as u8);
    let h = sha1le_compress(&SHA1LE_IV, &block);
    assert_eq!(
        h,
        [
            0xbdb7_2594,
            0x9915_60f1,
            0x8e7c_53af,
            0x2c26_9fee,
            0xa74f_d67c
        ]
    );

    // FUN_6f3158e0 轮函数锚。
    let src8: [u8; 8] = core::array::from_fn(|i| i as u8);
    assert_eq!(
        idea_apply(&src8, &dk),
        [0x09, 0x15, 0x74, 0x5b, 0x56, 0x03, 0xd9, 0xcf]
    );

    // FUN_6f315320 init（ctx 0，闸门密钥）摘要态锚。
    let codec = RecordCodec::new(&gate_prng_key(0x150b));
    assert_eq!(
        codec.digest20(),
        [
            0x34, 0x6d, 0x6e, 0x84, 0xc7, 0xd5, 0x8a, 0x65, 0xb5, 0xf2, 0x9c, 0xef, 0xc6, 0x02,
            0x88, 0x2f, 0xd4, 0x7e, 0x5b, 0xa4
        ]
    );
}

#[test]
fn gate_record_decode_value_anchors() {
    let gate = gate_prng_key(0x150b);

    // 基档三明文记录（srand(0x150b) 密钥）。
    let mut gid = read_record("war3.mpq", "gid");
    assert_eq!(decode_record(&mut gid, &gate).unwrap(), 27);
    assert_eq!(&gid[..27], b"444NJRRBRXVXE9G6TFCFMW68ZK\0");
    assert!(
        gid[27..64].iter().all(|&b| b == 0),
        "解码物 26 键符后零垫（块区 27..64）"
    );

    let mut exp = read_record("War3x.mpq", "exp");
    assert_eq!(decode_record(&mut exp, &gate).unwrap(), 27);
    assert_eq!(&exp[..27], b"X9K79PWXRK7YDPGTP84K24VGCD\0");

    let mut clh = read_record("war3.mpq", "clh");
    assert_eq!(decode_record(&mut clh, &gate).unwrap(), 6);
    assert_eq!(&clh[..6], b"YuJun\0");

    // ccd 密钥=同档首条记录解码物（war3 族=gid、War3x 族=exp；尾校验 oracle 钉定）。
    let mut ccd = read_record("war3.mpq", "ccd");
    assert_eq!(decode_record(&mut ccd, &gid).unwrap(), 7);
    assert_eq!(&ccd[..7], b"sgubon\0");
    let mut ccdx = read_record("War3x.mpq", "ccd");
    assert_eq!(decode_record(&mut ccdx, &exp).unwrap(), 7);
    assert_eq!(&ccdx[..7], b"sgubon\0");

    // War3Patch 层：内容对合（gid/exp/clh=基档、ccd=War3x TFT 族）+ 同族密钥解码。
    let pgid = read_record("War3Patch.mpq", "gid");
    let pexp = read_record("War3Patch.mpq", "exp");
    let pclh = read_record("War3Patch.mpq", "clh");
    let pccd = read_record("War3Patch.mpq", "ccd");
    let base_gid = read_record("war3.mpq", "gid");
    let base_exp = read_record("War3x.mpq", "exp");
    let base_clh = read_record("war3.mpq", "clh");
    let base_ccdx = read_record("War3x.mpq", "ccd");
    assert_eq!(pgid, base_gid, "patch gid 内容=基档");
    assert_eq!(pexp, base_exp, "patch exp 内容=基档");
    assert_eq!(pclh, base_clh, "patch clh 内容=基档");
    assert_eq!(pccd, base_ccdx, "patch ccd 内容=War3x（TFT 族）");

    let mut p = pgid;
    assert_eq!(decode_record(&mut p, &gate).unwrap(), 27);
    assert_eq!(&p[..27], b"444NJRRBRXVXE9G6TFCFMW68ZK\0");
    let mut p = pexp;
    assert_eq!(decode_record(&mut p, &gate).unwrap(), 27);
    assert_eq!(&p[..27], b"X9K79PWXRK7YDPGTP84K24VGCD\0");
    let mut p = pclh;
    assert_eq!(decode_record(&mut p, &gate).unwrap(), 6);
    assert_eq!(&p[..6], b"YuJun\0");
    let mut p = pccd;
    assert_eq!(decode_record(&mut p, &exp).unwrap(), 7);
    assert_eq!(&p[..7], b"sgubon\0");
}

#[test]
fn gate_record_decode_negative_paths() {
    let gate = gate_prng_key(0x150b);
    // 尺寸门：72-1=71 非 8+0x40k 形。
    let mut bad_len = read_record("war3.mpq", "gid");
    bad_len.pop();
    assert_eq!(
        decode_record(&mut bad_len, &gate),
        Err(RecordDecodeError::Size { len: 71 })
    );
    // 尾校验 oracle 咬合：篡改密文首字节 → 摘要差减链破坏 → TailDigest。
    let mut tampered = read_record("war3.mpq", "gid");
    tampered[0] ^= 0xff;
    assert!(matches!(
        decode_record(&mut tampered, &gate),
        Err(RecordDecodeError::TailDigest { .. })
    ));
    // 错密钥（gid 内容当 war3 族 clh 的密钥）→ 同失败面。
    let mut wrong_key = read_record("war3.mpq", "clh");
    let gid_key = {
        let mut g = read_record("war3.mpq", "gid");
        decode_record(&mut g, &gate).unwrap();
        g
    };
    assert!(matches!(
        decode_record(&mut wrong_key, &gid_key),
        Err(RecordDecodeError::TailDigest { .. })
    ));
}
