//! E-0113 F-BOOT-CHAIN 启动链链路级整合测试（进程内，非成品入口）。
//!
//! 把 loader / gamemain / boot / window(契约) / mpq(语料) 既有产品面串成一条启动链：
//! 语料在位 → 壳入口门控契约 → Game.dll 装载链参数 → GameMain 结构读数 →
//! 窗口创建序列记录断言。每个断言都指认 E-ID（链节→证据指认表见
//! docs/evidence/e0113.md）；不闭合的链节显式留未决，不写推测断言。
//!
//! 消费证据：
//! - E-0033：PE 导入/导出面（Game.dll 唯一导出 `GameMain`@0x297d0；Storm 导出形状
//!   base 101 / 函数表 814 / 具名 54 / 非空 460；Game.dll 的 Storm 序号导入全命中非空导出）；
//! - E-0034：War3.exe → Game.dll 装载链（桩 0x2280..0x23ea、`ret 0x10`、唯一调用点
//!   0x46d5、返回值落点 0x46C214、两处失败对话框）；
//! - E-0035：`GameMain` 入口结构（42 指令 / 155 字节 / `ret 4` / 13 call / 返回恒 0 /
//!   门控交接 0x27fb0 / 成功收尾三连）；
//! - E-0039：门控体 0x27fb0（73/292/34、出口 0·0·1、单实例具名事件、Storm 注册五桩、
//!   命令行 9 项、主运行段 12 call）；
//! - E-0003：归档名四元组字符串表 0x6f950ae8 + 引用表 0x6fb59000 + 安装目录四档实存；
//! - E-0093：war3.mpq 探查锚（`UI\FRAMEDEF\FRAMEDEF.TOC` = Exact(0x1fac) / block 7156）；
//! - E-0078：窗口创建契约（contract 常量面 + recording 后端序列，即 E-0012/E-0018 转录）。
//!
//! 语料缺失=红，不做跳过。

mod common;

use common::sha256;
use std::path::Path;
use war3::boot::{self, Phase};
use war3::gamemain;
use war3::loader;
use war3::mpq::crypt::CryptTable;
use war3::mpq::lookup::{LocaleKey, ProbeHit};
use war3::mpq::Archive;
use war3::pe::{ImportName, PeImage};
use war3::window::contract;
use war3::window::recording::{Call, RecordingBackend};
use war3::window::{create_blizplay_window, create_main_window, BlizPlayState, CursorName, Mode};

const WAR3_EXE_SHA256: &str = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2";
const WAR3_EXE_LEN: usize = 514_536; // E-0034
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const GAME_DLL_LEN: usize = 13_187_048; // E-0033/E-0035/E-0039
const STORM_DLL_SHA256: &str = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb";
const STORM_DLL_LEN: usize = 334_312; // E-0033/E-0093

/// E-0003：安装目录实存四档（磁盘名大小写不敏感比对）。
const ARCHIVES: [&str; 4] = ["War3.mpq", "War3X.mpq", "War3XLocal.mpq", "War3Patch.mpq"];
/// E-0003：归档名四元组字符串表锚（VA；Game.dll 基址 0x6f000000）。
const ARCHIVE_NAME_TABLE_VA: u32 = 0x6f95_0ae8;
/// E-0003：引用表锚（VA）。
const REF_TABLE_VA: u32 = 0x6fb5_9000;

fn corpus(name: &str) -> String {
    format!(
        "{}/../../testdata/WarcraftIIIFrozenThrone/{name}",
        env!("CARGO_MANIFEST_DIR")
    )
}

fn load(name: &str) -> Vec<u8> {
    let path = corpus(name);
    assert!(Path::new(&path).exists(), "缺基准语料 {name}");
    std::fs::read(&path).expect("语料读取失败")
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// E-0093 语料锚：FrameDef.toc 严格命中槽 0x1fac、block 7156。
const FRAMEDEF_TOC: &[u8] = b"UI\\FrameDef\\FrameDef.toc";

// ---------------------------------------------------------------------------
// 链节①：语料在位（E-0033/E-0034/E-0035/E-0039 目标哈希 + E-0003 四档实存）
// ---------------------------------------------------------------------------

/// 三档可执行体哈希+长度实算，四档 MPQ 在位。换任一基准档即红。
#[test]
fn chain1_corpus_in_place() {
    let war = load("War3.exe");
    assert_eq!(hex(&sha256(&war)), WAR3_EXE_SHA256, "War3.exe 身份不符");
    assert_eq!(war.len(), WAR3_EXE_LEN);

    let game = load("Game.dll");
    assert_eq!(hex(&sha256(&game)), GAME_DLL_SHA256, "Game.dll 身份不符");
    assert_eq!(game.len(), GAME_DLL_LEN);

    let storm = load("Storm.dll");
    assert_eq!(hex(&sha256(&storm)), STORM_DLL_SHA256, "Storm.dll 身份不符");
    assert_eq!(storm.len(), STORM_DLL_LEN);

    // E-0003：安装目录实存四档（目录项大小写不敏感比对，不假设磁盘字面大小写）。
    let dir = corpus(".");
    let dir = Path::new(&dir);
    let mut found = [false; ARCHIVES.len()];
    for entry in std::fs::read_dir(dir).expect("安装目录列举失败") {
        let name = entry.expect("目录项读取失败").file_name();
        let name = name.to_string_lossy();
        for (i, want) in ARCHIVES.iter().enumerate() {
            if name.eq_ignore_ascii_case(want) {
                found[i] = true;
            }
        }
    }
    assert!(
        found.iter().all(|f| *f),
        "安装目录四档缺一：期待 {ARCHIVES:?}，实得 {found:?}"
    );
}

/// 链节①b：E-0003 归档名表锚——字符串表 0x6f950ae8 + 引用表 0x6fb59000 的字节事实。
///
/// 只断「指针值 → 串」的直接读数；槽位/优先级语义不在测试内重推导
/// （E-0003 与 E-0039 的表框架表述不一致，见 e0113.md 未决②）。
#[test]
fn chain1b_archive_name_table_anchor_e0003() {
    let game = load("Game.dll");
    let image = PeImage::parse(&game).expect("Game.dll PE 头解析失败");
    assert_eq!(image.image_base(), 0x6f00_0000, "Game.dll 映像基址");

    let table_rva = ARCHIVE_NAME_TABLE_VA - 0x6f00_0000;
    assert_eq!(
        image.cstr(table_rva, 32),
        Some("War3.mpq"),
        "E-0003 字符串表锚 0x6f950ae8 处应为 \"War3.mpq\""
    );

    // 引用表指针直接读数：[0]→表锚自身（War3.mpq）、[1]→War3X.mpq、[3]→War3XLocal.mpq。
    let ref_rva = REF_TABLE_VA - 0x6f00_0000;
    assert_eq!(
        image.read_u32(ref_rva),
        Some(ARCHIVE_NAME_TABLE_VA),
        "引用表 [0] 应指向字符串表锚"
    );
    let p1 = image.read_u32(ref_rva + 4).expect("引用表 [1] 读取失败");
    assert_eq!(image.cstr(p1 - 0x6f00_0000, 32), Some("War3X.mpq"));
    let p3 = image.read_u32(ref_rva + 12).expect("引用表 [3] 读取失败");
    assert_eq!(image.cstr(p3 - 0x6f00_0000, 32), Some("War3XLocal.mpq"));

    // 表窗（0x200B）分片含全部四名（War3Patch.mpq 的落点不做布局假设）。
    let window = image.read(table_rva, 0x200).expect("字符串表窗读取失败");
    let frags: Vec<&[u8]> = window
        .split(|b| *b == 0)
        .filter(|f| !f.is_empty())
        .collect();
    for want in ARCHIVES {
        assert!(
            frags.contains(&want.as_bytes()),
            "归档名 {want} 不在 E-0003 字符串表窗内"
        );
    }
}

/// 链节①c：FrameDef 语料在档（E-0093 真档锚）——0x6f0280e0 回调链（链节⑤）的消费面。
#[test]
fn chain1c_framedef_corpus_probeable_e0093() {
    let war3_mpq = corpus("war3.mpq");
    let path = Path::new(&war3_mpq);
    assert!(path.exists(), "缺基准语料 war3.mpq");
    let c = CryptTable::new();
    let arch = Archive::open(path).expect("war3.mpq 打开失败");
    let hit = arch
        .lookup_slot(&c, FRAMEDEF_TOC, LocaleKey::NEUTRAL)
        .expect("FrameDef.toc 探查未命中");
    assert_eq!(
        hit,
        ProbeHit::Exact(0x1fac),
        "slot 锚与 E-0093/E-0006 登记不符"
    );
    assert_eq!(
        arch.hash_table[hit.slot()].block_index,
        7156,
        "block 锚与 E-0093/E-0006 登记不符"
    );
}

// ---------------------------------------------------------------------------
// 链节②：壳入口门控契约（E-0034 装载链产品）
// ---------------------------------------------------------------------------

/// `loader::observe` 从真档 War3.exe 读出的装载链逐字段 = E-0034 登记值。
#[test]
fn chain2_launcher_load_chain_matches_e0034() {
    let war = load("War3.exe");
    let image = PeImage::parse(&war).expect("War3.exe PE 头解析失败");

    // E-0034 常量面：模块/符号/可选模块/错误文案。
    assert_eq!(loader::LAUNCHER, "War3.exe");
    assert_eq!(loader::GAME_MODULE, "Game.dll");
    assert_eq!(loader::GAME_ENTRY, "GameMain");
    assert_eq!(loader::OPTIONAL_MODULE, "blizzard.ax");
    assert_eq!(loader::OPTIONAL_ENTRY, "DllRegisterServer");
    assert_eq!(
        loader::ERROR_MESSAGES,
        ["Couldn't open Game.dll.", "Game.dll is corrupt."]
    );
    assert_eq!(loader::ERROR_CAPTION, "Error");

    let chain = loader::observe(&image).expect("War3.exe 装载链读取失败");
    assert_eq!(chain.module_name_rva, 0x5ca20, "\"Game.dll\" 字符串 RVA");
    assert_eq!(chain.entry_symbol_rva, 0x5ca4c, "\"GameMain\" 字符串 RVA");
    assert_eq!(chain.load_call_rva, 0x2383, "call [LoadLibraryA]");
    assert_eq!(chain.getproc_call_rva, 0x23aa, "call [GetProcAddress]");
    assert_eq!(chain.invoke_rva, 0x23ca, "call eax");
    assert_eq!(chain.free_call_rva, 0x23cf, "call [FreeLibrary]");
    assert_eq!(
        chain.error_sites,
        vec![
            loader::ErrorSite {
                text_rva: 0x5ca34,
                call_rva: 0x239c,
            },
            loader::ErrorSite {
                text_rva: 0x5ca58,
                call_rva: 0x23c1,
            },
        ],
        "两处失败对话框（文案 RVA → MessageBoxA 调用点）"
    );

    // 桩字节锚：函数序 + ret 0x10 + 唯一直接调用点；返回值落点常量。
    assert_eq!(
        image.read(loader::STUB_RVA, 8),
        Some(loader::STUB_PROLOGUE.as_slice()),
        "装载桩函数序不符"
    );
    assert_eq!(
        loader::stub_ret_imm(&image, loader::STUB_END_RVA),
        Some(0x10),
        "桩尾应 `ret 0x10`（4 个栈参）"
    );
    assert_eq!(
        loader::direct_callers(&image, loader::STUB_RVA).expect("桩调用点扫描失败"),
        vec![loader::STUB_CALLER_RVA],
        "桩唯一直接调用点 0x46d5"
    );
    assert_eq!(loader::RESULT_SINK_RVA, 0x46c214, "GameMain 返回值落点");

    // 调用点单序（E-0034 摘要逐行）。
    assert!(
        chain.load_call_rva < chain.error_sites[0].call_rva
            && chain.error_sites[0].call_rva < chain.getproc_call_rva
            && chain.getproc_call_rva < chain.error_sites[1].call_rva
            && chain.error_sites[1].call_rva < chain.invoke_rva
            && chain.invoke_rva < chain.free_call_rva,
        "装载链调用点应按 E-0034 顺序单调"
    );
}

// ---------------------------------------------------------------------------
// 链节③：接口闭合（E-0033 × E-0034 × E-0035）
// ---------------------------------------------------------------------------

/// 壳要的符号 = 引擎唯一导出：装载链接口一对一，无歧义。
#[test]
fn chain3_interface_closure_e0033_e0034() {
    let war = load("War3.exe");
    let wimg = PeImage::parse(&war).expect("War3.exe PE 头解析失败");
    let game = load("Game.dll");
    let gimg = PeImage::parse(&game).expect("Game.dll PE 头解析失败");

    // 壳侧（E-0034 交接）：无 Game.dll 静态描述符；KERNEL32 三符号具名。
    let descs = wimg.import_directory().expect("War3.exe 导入表解析失败");
    assert_eq!(descs.len(), 14, "War3.exe 导入描述符数（E-0034：14 个）");
    assert!(
        !descs
            .iter()
            .any(|d| d.dll.eq_ignore_ascii_case(loader::GAME_MODULE)),
        "War3.exe 不应静态导入 Game.dll（动态装载是唯一通路）"
    );
    let k32 = descs
        .iter()
        .find(|d| d.dll.eq_ignore_ascii_case("KERNEL32.dll"))
        .expect("缺 KERNEL32 描述符");
    for want in ["LoadLibraryA", "GetProcAddress", "FreeLibrary"] {
        assert!(
            k32.symbols
                .iter()
                .any(|s| matches!(&s.name, ImportName::Name(n) if *n == want)),
            "KERNEL32 缺具名导入 {want}"
        );
    }

    // 引擎侧（E-0033）：唯一导出就是 `GameMain`@0x297d0。
    let exp = gimg
        .export_directory()
        .expect("Game.dll 导出表解析失败")
        .expect("Game.dll 应有导出表");
    assert_eq!(exp.base, 1, "E-0033：Base=1");
    assert_eq!(exp.function_count, 1, "E-0033：函数表 1");
    assert_eq!(exp.name_count, 1, "E-0033：具名 1");
    assert_eq!(exp.exported_count(), 1, "非空导出只有 GameMain");
    let gm = exp
        .by_name(loader::GAME_ENTRY)
        .expect("缺 GameMain 具名导出");
    assert_eq!(
        gm.rva,
        gamemain::GAMEMAIN_RVA,
        "导出 RVA = GameMain 入口常量"
    );
    assert_eq!(gamemain::GAMEMAIN_RVA, 0x297d0);

    // 栈参契约双事实并立：桩 `ret 0x10`（压 4 参）× GameMain `ret 4`（消费 1 参）。
    // 其余 3 参的语义 = e0113.md 未决①（E-0035 未决沿留），不猜。
    assert_eq!(
        loader::stub_ret_imm(&wimg, loader::STUB_END_RVA),
        Some(0x10)
    );
    let e = gamemain::observe(&gimg).expect("GameMain 结构读取失败");
    assert_eq!(e.param_bytes, 4, "GameMain 只有一个栈参数");
}

// ---------------------------------------------------------------------------
// 链节④：GameMain 结构读数 → 门控体（E-0035 / E-0039）
// ---------------------------------------------------------------------------

/// GameMain 交接边：第 9 处 call = 门控体；成功路径收尾三连（E-0035）。
#[test]
fn chain4_gamemain_handoff_to_gate_e0035() {
    let game = load("Game.dll");
    let image = PeImage::parse(&game).expect("Game.dll PE 头解析失败");
    let e = gamemain::observe(&image).expect("GameMain 结构读取失败");

    assert_eq!(e.calls.len(), 13, "E-0035：13 处直接 call");
    assert!(e.returns_zero, "E-0035：GameMain 返回恒 0");
    assert!(e.ends_at_padding, "函数体止于 CC 填充");

    // 门控交接边：calls[7]=错误报告器 0x27d40，calls[8]=门控 0x27fb0（内部函数）。
    assert_eq!(boot::GATE_RVA, 0x27fb0);
    assert_eq!(e.calls[7].target, 0x27d40, "门控前导应为错误报告器 0x27d40");
    assert_eq!(
        e.calls[8].target,
        boot::GATE_RVA,
        "GameMain 第 9 处 call = 门控体 0x27fb0（启动链主交接边）"
    );
    assert!(!e.calls[8].via_thunk, "门控体是内部函数，不是导入桩");

    // 成功收尾三连（E-0035：只有正常跑完才 0x57240 + 0x27660 清理 + 0x153e30 注销 tag）。
    assert_eq!(
        e.calls[9..12].iter().map(|c| c.target).collect::<Vec<_>>(),
        vec![0x57240, 0x27660, 0x153e30],
        "门控返回后的收尾三连"
    );
    assert_eq!(
        e.calls[12].target, 0x0077_1125,
        "末位 call（E-0035 登记值）"
    );

    // 启动时刻来源与 "game" tag 常量锚（E-0035）。
    assert_eq!(
        e.calls[1].symbol.as_deref(),
        Some("KERNEL32.dll!GetTickCount"),
        "第 2 处 call = 启动时刻来源"
    );
    assert_eq!(gamemain::GAME_TAG, 0x6761_6d65, "4CC 应为 \"game\"");
}

/// 门控体契约：位置契约全等 + 三出口 + 门控面常量（E-0039）。
#[test]
fn chain4b_gate_body_contract_e0039() {
    let game = load("Game.dll");
    let image = PeImage::parse(&game).expect("Game.dll PE 头解析失败");
    let b = boot::observe(&image).expect("门控体读取失败");

    assert_eq!(b.encoded_len, boot::GATE_BYTES, "292 字节");
    assert_eq!(b.instructions, boot::GATE_INSTRUCTIONS, "73 条指令");
    assert_eq!(b.calls.len(), boot::GATE_CALLS, "34 处 call");
    let got: Vec<u32> = b.calls.iter().map(|c| c.target).collect();
    assert_eq!(
        got,
        boot::EXPECTED_CALLS.to_vec(),
        "34 处 call 目标序 = E-0039 位置契约"
    );

    let exits: Vec<(u32, Option<u32>)> = b.exits.iter().map(|x| (x.rva, x.code)).collect();
    assert_eq!(
        exits,
        vec![(0x27fcc, Some(0)), (0x28063, Some(0)), (0x280d3, Some(1))],
        "三出口 eax = 0 / 0 / 1"
    );

    assert_eq!(b.instance_event, boot::INSTANCE_EVENT);
    assert_eq!(boot::INSTANCE_EVENT, "Warcraft III Game Application");
    assert_eq!(b.ok_event, boot::OK_EVENT);
    assert_eq!(boot::OK_EVENT, "WARCRAFT_III_OK");
    assert_eq!(b.app_title, boot::APP_TITLE);
    assert_eq!(boot::APP_TITLE, "Warcraft III (build 52240)");
    assert_eq!(b.app_build, boot::APP_BUILD);
    assert_eq!(boot::APP_BUILD, 0xcc10);
    assert_eq!(b.pref_selector, boot::PREF_SELECTOR_ALL);
    assert_eq!(boot::PREF_SELECTOR_ALL, 0x50, "偏好 All 选择器（E-0032）");

    // 五阶段齐：门控 → 注册命名 → 初始化/四闸 → 失败收尾 → 主运行段。
    for p in [
        Phase::Gate,
        Phase::Identify,
        Phase::Init,
        Phase::Fail,
        Phase::Run,
    ] {
        assert!(b.phases.contains(&p), "缺阶段 {p:?}");
    }

    // 注册命名段恰好是 Storm 567/565/460/469/568 五个导入桩（E-0039）。
    let storm_syms: Vec<&str> = b
        .calls
        .iter()
        .filter(|c| c.via_thunk)
        .map(|c| c.symbol.as_deref().expect("桩必有符号"))
        .collect();
    assert_eq!(
        storm_syms,
        vec![
            "Storm.dll!#567",
            "Storm.dll!#565",
            "Storm.dll!#460",
            "Storm.dll!#469",
            "Storm.dll!#568",
        ],
        "注册命名段 Storm 桩序不符"
    );
}

/// Storm.dll 导出侧交叉：E-0039 用到的序号逐个非空命中（E-0033 全命中定案）。
#[test]
fn chain4b_storm_exports_cross_check_e0033() {
    let storm = load("Storm.dll");
    let simg = PeImage::parse(&storm).expect("Storm.dll PE 头解析失败");
    let exp = simg
        .export_directory()
        .expect("Storm 导出表解析失败")
        .expect("Storm 应有导出表");
    assert_eq!(exp.base, 101, "E-0033：Base=101");
    assert_eq!(exp.function_count, 814, "E-0033：函数表 814（含空槽）");
    assert_eq!(exp.name_count, 54, "E-0033：具名 54");
    assert_eq!(exp.exported_count(), 460, "E-0033：非空 460");

    // 注册命名段五序号（E-0039）+ 命令行族四序号（Storm!476/479/472/474）。
    for o in [460u32, 469, 472, 474, 476, 479, 565, 567, 568] {
        let s = exp
            .by_ordinal(o)
            .unwrap_or_else(|| panic!("Storm 序号 {o} 不在导出表"));
        assert_ne!(s.rva, 0, "Storm 序号 {o} 是空槽（应全命中非空导出）");
    }
}

// ---------------------------------------------------------------------------
// 链节⑤：主运行段交接（E-0039 + E-0035 订正）
// ---------------------------------------------------------------------------

/// 主运行段：12 call 序、资源与回调、OK 事件 → 渲染初始化收尾、退出码订正、命令行族。
#[test]
fn chain5_run_segment_handoff_e0039() {
    let game = load("Game.dll");
    let image = PeImage::parse(&game).expect("Game.dll PE 头解析失败");
    let b = boot::observe(&image).expect("门控体读取失败");

    // 主运行段 12 call 目标序（E-0039 逐项）。
    let run: Vec<u32> = b
        .calls
        .iter()
        .filter(|c| c.rva >= boot::RUN_RVA)
        .map(|c| c.target)
        .collect();
    assert_eq!(run.len(), boot::RUN_CALLS, "主运行段 call 处数");
    assert_eq!(
        run,
        vec![
            0x0004_f0d0,
            0x0005_2b40,
            0x0004_8b20,
            0x0004_8da0,
            0x0004_9720,
            0x0004_9720,
            0x0005_7390,
            0x0005_7210,
            0x0005_7b70,
            0x0002_fbe0,
            boot::OK_SIGNAL_RVA,
            boot::RENDER_INIT_RVA,
        ],
        "主运行段目标序不符"
    );

    // 成功路径交接：置 OK 事件（外部启动器据此判定游戏起来了）→ 末 call 渲染初始化收尾。
    assert_eq!(run[10], boot::OK_SIGNAL_RVA, "倒数第二处 = OK 事件");
    assert_eq!(
        run[11],
        boot::RENDER_INIT_RVA,
        "主运行段最后一步 = 渲染初始化收尾"
    );

    // 资源与回调（E-0039 主运行段 + E-0010 交叉锚）。
    assert_eq!(b.map_resources, boot::MAP_RESOURCES.to_vec());
    assert_eq!(boot::MAP_RESOURCES, ["war3mapMap.blp", "war3mapMap.tga"]);
    assert_eq!(
        b.registered_code,
        vec![0x6f02_7700, 0x6f02_80e0, 0x6f02_9530],
        "主运行段注册三个 .text 函数指针"
    );
    assert_eq!(
        0x6f02_80e0 - image.image_base(),
        0x0002_80e0,
        "0x6f0280e0 = FrameDef 装载链入口 RVA（E-0010，经 E-0039 交叉锚；链节①c 语料即其消费面）"
    );

    // 退出码订正（E-0035 订正 E-0034）：门控成功 eax=1，GameMain 仍恒 0，
    // 桩把返回值存 0x46C214——不可当进程退出码。
    assert_eq!(
        b.exits.iter().filter(|x| x.code == Some(1)).count(),
        1,
        "成功出口唯一"
    );
    let e = gamemain::observe(&image).expect("GameMain 结构读取失败");
    assert!(e.returns_zero, "GameMain 返回恒 0（与门控 eax=1 无关）");
    assert_eq!(loader::RESULT_SINK_RVA, 0x46c214);

    // Storm 命令行选项族（E-0039）：9 项、带值 {datadir, loadfile, gametype}
    // ——四道闸消费 -datadir/-loadfile 的实参来源。
    let names: Vec<&str> = b.options.iter().map(|o| o.name.as_str()).collect();
    assert_eq!(names, boot::CMDLINE_NAMES.to_vec(), "选项名或顺序不符");
    assert_eq!(boot::CMDLINE_SLOTS, 9);
    let valued: Vec<&str> = b
        .options
        .iter()
        .filter(|o| o.takes_value)
        .map(|o| o.name.as_str())
        .collect();
    assert_eq!(
        valued,
        vec!["datadir", "loadfile", "gametype"],
        "带值项不符"
    );
    assert_eq!(boot::CMDLINE_TABLE_VA, 0x6f95_2b30, "选项表 VA 锚");
}

// ---------------------------------------------------------------------------
// 链节⑥：窗口创建序列记录断言（E-0078）
// ---------------------------------------------------------------------------

/// 主窗双分支 + 光标回退 + 注册短路 + 图标钳位（E-0012 常量面，E-0078 口径）。
#[test]
fn chain6_window_creation_contract_e0078() {
    // 主窗·窗口化分支（E-0012 分支一）：5 调用逐参数。
    let mut backend = RecordingBackend::new();
    let hwnd = create_main_window(&mut backend, 0, Mode::Windowed, 0x1234);
    assert_ne!(hwnd, 0, "窗口化分支应创建成功（0=失败）");
    assert_eq!(
        backend.calls,
        vec![
            Call::GetModuleHandle,
            Call::LoadImageIcon {
                name: "WAR3.ICO".to_string(),
            },
            Call::LoadCursor {
                name: CursorName::File(contract::CURSOR_FILE),
            },
            Call::RegisterClassEx {
                style: contract::CLASS_STYLE_MAIN,
                wndproc: contract::WNDPROC_MAIN,
                class: contract::CLASS_MAIN.to_string(),
            },
            Call::CreateWindowEx {
                ex: contract::EX_WINDOWED,
                class: contract::CLASS_MAIN.to_string(),
                title: contract::TITLE_MAIN.to_string(),
                style: contract::STYLE_WINDOWED,
                x: contract::CW_USEDEFAULT,
                y: contract::CW_USEDEFAULT,
                w: contract::CW_USEDEFAULT,
                h: contract::CW_USEDEFAULT,
                param: 0x1234,
            },
        ],
        "窗口化分支调用序列/参数不符"
    );
    assert_eq!(contract::CLASS_STYLE_MAIN, 0x20, "CS_OWNDC 位值");
    assert_eq!(contract::WNDPROC_MAIN, 0x6F0E_7E50, "主窗 wndproc 锚");

    // 主窗·全屏分支（E-0012 分支二）：icon 1 → WAR3X.ICO；尺寸取参数结构。
    let mut backend = RecordingBackend::new();
    create_main_window(
        &mut backend,
        1,
        Mode::Fullscreen {
            width: 800,
            height: 600,
        },
        0,
    );
    assert_eq!(
        backend.calls[1],
        Call::LoadImageIcon {
            name: "WAR3X.ICO".to_string(),
        },
        "icon_slot(1) 应取 WAR3X.ICO"
    );
    assert_eq!(
        backend.calls[4],
        Call::CreateWindowEx {
            ex: contract::EX_FULLSCREEN,
            class: contract::CLASS_MAIN.to_string(),
            title: contract::TITLE_MAIN.to_string(),
            style: contract::STYLE_FULLSCREEN,
            x: 0,
            y: 0,
            w: 800,
            h: 600,
            param: 0,
        },
        "全屏分支创建参数不符"
    );

    // 图标钳位（E-0078 勘误锚：-(p<2)&p → 越界值回落槽 0）。
    assert_eq!(contract::icon_slot(0), 0);
    assert_eq!(contract::icon_slot(1), 1);
    assert_eq!(contract::icon_slot(2), 0);
    assert_eq!(contract::icon_slot(u32::MAX), 0);
    let mut backend = RecordingBackend::new();
    create_main_window(&mut backend, u32::MAX, Mode::Windowed, 0);
    assert_eq!(
        backend.calls[1],
        Call::LoadImageIcon {
            name: "WAR3.ICO".to_string(),
        },
        "越界图标索引应钳回槽 0（WAR3.ICO）"
    );

    // 光标回退支不中止（E-0012/E-0018）：失败后回退 0x7f00，注册照常。
    let mut backend = RecordingBackend::new();
    backend.cursor_fail = true;
    create_main_window(&mut backend, 0, Mode::Windowed, 0);
    assert!(
        matches!(
            &backend.calls[2],
            Call::LoadCursor {
                name: CursorName::File(_)
            }
        ),
        "先尝试光标文件"
    );
    assert!(
        matches!(
            &backend.calls[3],
            Call::LoadCursor {
                name: CursorName::Id(contract::IDC_ARROW)
            }
        ),
        "回退支应取 0x7f00 资源号"
    );
    assert!(
        matches!(&backend.calls[4], Call::RegisterClassEx { .. }),
        "光标失败不中止：注册仍发生"
    );
    assert!(
        matches!(&backend.calls[5], Call::CreateWindowEx { .. }),
        "光标失败不中止：窗口仍创建"
    );

    // 注册失败短路（E-0078）：RegisterClassEx 返 0 即整体返 0，不 CreateWindowEx。
    let mut backend = RecordingBackend::new();
    backend.register_ex_fail = true;
    assert_eq!(create_main_window(&mut backend, 0, Mode::Windowed, 0), 0);
    assert!(
        !backend
            .calls
            .iter()
            .any(|c| matches!(c, Call::CreateWindowEx { .. })),
        "注册失败后不应创建窗口"
    );

    // 样式分解（E-0078 契约钉死项）：0x6cf0000 七位全中公开名；
    // 0x87000000 仅三位命中，位 0x0100_0000 留空不命名。
    let windowed = contract::decompose_style(contract::STYLE_WINDOWED);
    for name in [
        "WS_CLIPSIBLINGS",
        "WS_CLIPCHILDREN",
        "WS_CAPTION",
        "WS_SYSMENU",
        "WS_THICKFRAME",
        "WS_MINIMIZEBOX",
        "WS_MAXIMIZEBOX",
    ] {
        assert!(windowed.contains(&name), "窗口化样式缺 {name}");
    }
    assert_eq!(contract::STYLE_FULLSCREEN & 0x0100_0000, 0x0100_0000);
    assert_eq!(
        contract::decompose_style(contract::STYLE_FULLSCREEN),
        vec!["WS_POPUP", "WS_CLIPSIBLINGS", "WS_CLIPCHILDREN"],
        "全屏样式分解：位 0x0100_0000 不在公开 WS_ 表——留空不命名"
    );
}

/// BlizPlay 窗：一次注册守卫 + 创建/ShowWindow(1) + 失败守卫不置位（E-0012/E-0078）。
#[test]
fn chain6_blizplay_sequence_e0078() {
    // 两次调用只注册一次；创建参数逐项；ShowWindow(hwnd, 1)。
    let mut state = BlizPlayState::new();
    let mut backend = RecordingBackend::new();
    create_blizplay_window(&mut backend, &mut state, 320, 240, 0);
    create_blizplay_window(&mut backend, &mut state, 320, 240, 0);
    assert_eq!(
        backend
            .calls
            .iter()
            .filter(|c| matches!(c, Call::RegisterClass { .. }))
            .count(),
        1,
        "BlizPlay 类只注册一次（DAT_6fbc5dd4 守卫语义）"
    );
    assert!(
        matches!(
            &backend.calls[0],
            Call::RegisterClass { style, wndproc, class }
                if *style == contract::CLASS_STYLE_BLIZPLAY
                    && *wndproc == contract::WNDPROC_BLIZPLAY
                    && class == contract::CLASS_BLIZPLAY
        ),
        "BlizPlay 注册参数不符"
    );
    assert!(
        matches!(
            &backend.calls[1],
            Call::CreateWindowEx { ex, class, title, style, x, y, w, h, .. }
                if *ex == contract::EX_BLIZPLAY
                    && class == contract::CLASS_BLIZPLAY
                    && title == contract::TITLE_BLIZPLAY
                    && *style == contract::STYLE_BLIZPLAY
                    && *x == 0 && *y == 0 && *w == 320 && *h == 240
        ),
        "BlizPlay 创建参数不符"
    );
    assert_eq!(state.hwnd(), 2, "第二次创建的句柄");
    assert!(
        matches!(&backend.calls[2], Call::ShowWindow { cmd, .. } if *cmd == 1),
        "创建后应 ShowWindow(hwnd, 1)"
    );
    assert_eq!(contract::CLASS_STYLE_BLIZPLAY, 0, "类样式 0");
    assert_eq!(
        contract::WNDPROC_BLIZPLAY,
        0x6F0E_A020,
        "BlizPlay wndproc 锚"
    );

    // 注册失败：不创建、守卫不置位；下次调用补注册（E-0078）。
    let mut state = BlizPlayState::new();
    let mut backend = RecordingBackend::new();
    backend.register_fail = true;
    create_blizplay_window(&mut backend, &mut state, 100, 100, 0);
    assert_eq!(state.hwnd(), 0, "注册失败不应创建");
    let mut backend = RecordingBackend::new();
    create_blizplay_window(&mut backend, &mut state, 100, 100, 0);
    assert_eq!(
        backend
            .calls
            .iter()
            .filter(|c| matches!(c, Call::RegisterClass { .. }))
            .count(),
        1,
        "守卫未置位时下次调用应补注册"
    );
    assert_eq!(state.hwnd(), 1, "补注册后创建成功");
}

// ---------------------------------------------------------------------------
// 全链整合：按链序串跑 + 跨链节交接不变量
// ---------------------------------------------------------------------------

/// 语料 → 壳装载链 → 接口闭合 → GameMain 门控交接 → 门控出口 → run 段收尾 → 窗口契约。
#[test]
fn full_chain_launcher_to_window() {
    // 链节①：语料身份（换档即红）。
    let war = load("War3.exe");
    assert_eq!(hex(&sha256(&war)), WAR3_EXE_SHA256);
    let game = load("Game.dll");
    assert_eq!(hex(&sha256(&game)), GAME_DLL_SHA256);
    let wimg = PeImage::parse(&war).expect("War3.exe PE 头解析失败");
    let gimg = PeImage::parse(&game).expect("Game.dll PE 头解析失败");

    // 链节①b：归档名表锚（E-0003）。
    assert_eq!(gimg.image_base(), 0x6f00_0000);
    assert_eq!(
        gimg.cstr(ARCHIVE_NAME_TABLE_VA - 0x6f00_0000, 32),
        Some("War3.mpq"),
        "归档门要开的第一档名就在 E-0003 表锚上"
    );

    // 链节②：壳装载链（E-0034）。
    let chain = loader::observe(&wimg).expect("装载链读取失败");
    assert_eq!(chain.invoke_rva, 0x23ca);

    // 链节③：接口闭合（E-0033）——桩要的符号 = 引擎唯一导出。
    let exp = gimg
        .export_directory()
        .expect("导出表解析失败")
        .expect("Game.dll 应有导出表");
    assert_eq!(exp.exported_count(), 1);
    assert_eq!(
        exp.by_name(loader::GAME_ENTRY).map(|s| s.rva),
        Some(gamemain::GAMEMAIN_RVA),
        "loader::GAME_ENTRY 应正中 Game.dll 唯一导出"
    );

    // 链节④：GameMain → 门控交接边（E-0035）与门控三出口（E-0039）。
    let e = gamemain::observe(&gimg).expect("GameMain 读取失败");
    assert_eq!(e.calls[8].target, boot::GATE_RVA);
    let b = boot::observe(&gimg).expect("门控体读取失败");
    assert_eq!(b.exits.len(), 3);
    assert_eq!(
        b.exits.iter().filter(|x| x.code == Some(1)).count(),
        1,
        "成功出口唯一（eax=1）"
    );

    // 链节⑤：run 段以渲染初始化收尾（E-0039），其后即链节⑥的窗口契约层。
    let last_run = b
        .calls
        .iter()
        .rfind(|c| c.rva >= boot::RUN_RVA)
        .expect("run 段不应为空");
    assert_eq!(
        last_run.target,
        boot::RENDER_INIT_RVA,
        "主运行段最后一步 = 渲染初始化收尾（E-0039：其调 E-0022 引擎初始化入口）"
    );

    // 链节⑥：窗口创建契约（E-0078）——主窗 + BlizPlay 两条 E-0012 转录序列。
    let mut backend = RecordingBackend::new();
    assert_ne!(
        create_main_window(&mut backend, 0, Mode::Windowed, 0),
        0,
        "主窗创建成功"
    );
    let mut state = BlizPlayState::new();
    create_blizplay_window(&mut backend, &mut state, 640, 480, 0);
    assert_ne!(state.hwnd(), 0, "BlizPlay 创建成功");
    assert!(
        matches!(
            backend.calls.last(),
            Some(Call::ShowWindow { cmd, .. }) if *cmd == 1
        ),
        "链尾应停在 BlizPlay ShowWindow(1)"
    );

    // 全链收口不变量（E-0035 订正 E-0034）：门控成功 eax=1 也不改变
    // GameMain 恒 0 返回；桩落点 0x46C214 的值不可当进程退出码。
    assert!(e.returns_zero);
    assert_eq!(loader::RESULT_SINK_RVA, 0x46c214);
}
