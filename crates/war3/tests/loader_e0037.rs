//! E-0037 证据检查：启动壳自注册安装根 InstallPath/GamePath 写入链（静态面）。
//!
//! 期望值取自 docs/EVIDENCE.md E-0037 与 `evidence/summaries/e0037-war3-installroot.txt`
//! 完整反汇编（函数 `0x2150` 两分支、`0x30c0` 包装、Storm#570/#425 桩 `0x4330`/`0x433c`、
//! 调用点 `0x22a2` 先于 `LoadLibraryA`@`0x2383`）；串归属三锚与注册表根归属按摘要的
//! 跨二进制计数表做**活档字节扫描**；E-0034 装载链对合复用 `loader::observe`。
//! 交叉引用：E-0032/E-0033（Storm 序号族；根 `Software\Blizzard Entertainment\` 归 Storm，
//! 425 写串/写 DWORD 档张力不裁决）。语料缺失=红，不做跳过。

mod common;

use common::sha256;
use std::path::Path;
use war3::loader::{
    self, InstallRootChain, InstallWrite, DIR_SEPARATOR, INSTALLROOT_CALL_SITE_RVA,
    INSTALLROOT_END_RVA, INSTALLROOT_RVA, PATH_BUFFER_SIZE,
};
use war3::pe::PeImage;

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

/// 字节串出现次数（不重叠；与证据侧文件偏移计数同口径）。
fn count(hay: &[u8], needle: &[u8]) -> usize {
    let mut n = 0usize;
    let mut i = 0usize;
    while i + needle.len() <= hay.len() {
        if &hay[i..i + needle.len()] == needle {
            n += 1;
            i += needle.len();
        } else {
            i += 1;
        }
    }
    n
}

/// 基准身份（docs/EVIDENCE.md 基准身份表；三档都参与本刀的跨二进制计数）。
const WAR3_EXE_SHA256: &str = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2";
const WAR3_EXE_LEN: usize = 514_536;
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const STORM_DLL_SHA256: &str = "f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb";

#[test]
fn corpus_identity() {
    let exe = load("War3.exe");
    assert_eq!(exe.len(), WAR3_EXE_LEN, "War3.exe 长度不符");
    assert_eq!(hex(&sha256(&exe)), WAR3_EXE_SHA256, "War3.exe 身份不符");
    let game = load("Game.dll");
    assert_eq!(hex(&sha256(&game)), GAME_DLL_SHA256, "Game.dll 身份不符");
    let storm = load("Storm.dll");
    assert_eq!(hex(&sha256(&storm)), STORM_DLL_SHA256, "Storm.dll 身份不符");
}

/// 安装根写入链读出来必须逐字段等于证据值（不是「至少找到」）。
#[test]
fn installroot_chain_observed() {
    let exe = load("War3.exe");
    let image = PeImage::parse(&exe).expect("PE 头解析失败");
    let chain = loader::observe_installroot(&image).expect("安装根链读取失败");

    assert_eq!(
        chain,
        InstallRootChain {
            install_value_rva: 0x5c9d8,
            game_value_rva: 0x5c9cc,
            key_name_rva: 0x5c9e4,
            wrapper_rva: 0x30c0,
            module_path_disp: -0xc34,
            dir_disp: -0x61c,
            get_module_call_rva: 0x216e,
            strcpy_call_rva: 0x2186,
            empty_check_rva: 0x218f,
            early_exit_rva: 0x2198,
            normal_path_rva: 0x21a8,
            sep_find_call_rva: 0x21b0,
            storm570_thunk_rva: 0x4330,
            truncate_rva: 0x21b9,
            writes: [
                InstallWrite {
                    value_push_rva: 0x21c6,
                    src_disp: -0x61c,
                    call_rva: 0x21d0,
                },
                InstallWrite {
                    value_push_rva: 0x21de,
                    src_disp: -0xc34,
                    call_rva: 0x21e8,
                },
            ],
            storm425_thunk_rva: 0x433c,
            cookie_check_rva: 0x448a,
            cookie_global_va: 0x4690b8,
        }
    );

    // 语义锚：三个字符串逐字就是这些串。
    assert_eq!(image.cstr(chain.install_value_rva, 16), Some("InstallPath"));
    assert_eq!(image.cstr(chain.game_value_rva, 16), Some("GamePath"));
    assert_eq!(image.cstr(chain.key_name_rva, 16), Some("Warcraft III"));

    // 常量面锚定。
    assert_eq!(INSTALLROOT_RVA, 0x2150);
    assert_eq!(INSTALLROOT_END_RVA, 0x21fb);
    assert_eq!(INSTALLROOT_CALL_SITE_RVA, 0x22a2);
    assert_eq!(PATH_BUFFER_SIZE, 0x618);
    assert_eq!(DIR_SEPARATOR, b'\\');

    // 写入语义：InstallPath ← 截断目录缓冲；GamePath ← 完整模块路径缓冲；先 I 后 G。
    assert_eq!(chain.writes[0].src_disp, chain.dir_disp);
    assert_eq!(chain.writes[1].src_disp, chain.module_path_disp);
    assert!(chain.writes[0].call_rva < chain.writes[1].call_rva);
    // 早退在两次写入之前（空路径/无反斜杠都不写）。
    assert!(chain.early_exit_rva < chain.normal_path_rva);
    assert!(chain.normal_path_rva < chain.writes[0].call_rva);
}

/// 调用点 0x22a2 在 E-0034 装载桩内、先于 LoadLibraryA@0x2383——写入先于 Game.dll 装载。
#[test]
fn installroot_write_precedes_game_load_e0034() {
    let exe = load("War3.exe");
    let image = PeImage::parse(&exe).expect("PE 头解析失败");

    assert_eq!(
        loader::direct_callers(&image, INSTALLROOT_RVA).expect("调用点扫描失败"),
        vec![INSTALLROOT_CALL_SITE_RVA],
        "安装根函数应只有一个直接调用点 0x22a2"
    );
    // 调用点在装载桩 0x2280..0x23ea 函数体内。
    assert!(
        loader::STUB_RVA <= INSTALLROOT_CALL_SITE_RVA
            && INSTALLROOT_CALL_SITE_RVA < loader::STUB_END_RVA,
        "调用点应落在 E-0034 装载桩内"
    );

    // 与既有 E-0034 桩序读取对合：写入先于装载链的每个环节。
    let chain34 = loader::observe(&image).expect("E-0034 装载链读取失败");
    assert_eq!(chain34.load_call_rva, 0x2383, "LoadLibraryA 调用点");
    assert!(
        INSTALLROOT_CALL_SITE_RVA < chain34.load_call_rva,
        "安装根写入必须先于 Game.dll 装载"
    );
    assert!(INSTALLROOT_CALL_SITE_RVA < chain34.getproc_call_rva);
    assert!(INSTALLROOT_CALL_SITE_RVA < chain34.invoke_rva);
}

/// 串归属三锚：InstallPath/GamePath/"Warcraft III" 在 War3.exe 各恰 1 处（活档字节扫描），
/// 跨二进制计数与 E-0037 摘要的核对表逐项相等（路径写入方只有启动壳）。
#[test]
fn string_anchors_unique() {
    let war = load("War3.exe");
    assert_eq!(
        count(&war, b"InstallPath"),
        1,
        "InstallPath 应在 War3.exe 恰 1 处"
    );
    assert_eq!(
        count(&war, b"GamePath"),
        1,
        "GamePath 应在 War3.exe 恰 1 处"
    );
    assert_eq!(
        count(&war, b"Warcraft III"),
        1,
        "Warcraft III 应在 War3.exe 恰 1 处"
    );

    let game = load("Game.dll");
    assert_eq!(count(&game, b"InstallPath"), 0);
    assert_eq!(count(&game, b"GamePath"), 0);
    assert_eq!(count(&game, b"Warcraft III"), 19);

    let storm = load("Storm.dll");
    assert_eq!(count(&storm, b"InstallPath"), 0);
    assert_eq!(count(&storm, b"GamePath"), 0);
    assert_eq!(count(&storm, b"Warcraft III"), 0);
}

/// 注册表口径（E-0032/E-0033 交叉）：根 `Software\Blizzard Entertainment\` 归 Storm——
/// 启动壳内 0 处、Storm.dll 内各 1 处；两个序号导出（#425/#570）非空且 RVA 与登记一致。
/// 425「写串（本刀调用形状）/写 DWORD（E-0033 档）」张力如实沿留，不裁决。
#[test]
fn registry_root_owned_by_storm() {
    let war = load("War3.exe");
    let root = b"Software\\Blizzard Entertainment\\";
    let bnet = b"Software\\Battle.net\\";
    assert_eq!(count(&war, root), 0, "War3.exe 不应自带 Blizzard 注册表根");
    assert_eq!(
        count(&war, bnet),
        0,
        "War3.exe 不应自带 Battle.net 注册表根"
    );

    let storm_bytes = load("Storm.dll");
    assert_eq!(count(&storm_bytes, root), 1, "Blizzard 根应只在 Storm.dll");
    assert_eq!(
        count(&storm_bytes, bnet),
        1,
        "Battle.net 根应只在 Storm.dll"
    );

    let storm = PeImage::parse(&storm_bytes).expect("Storm.dll PE 头解析失败");
    let exports = storm
        .export_directory()
        .expect("Storm 导出表解析失败")
        .expect("Storm 应有导出表");
    let s425 = exports.by_ordinal(425).expect("Storm 序号 425 不在导出表");
    assert_eq!(s425.rva, 0x03_66a0, "#425 导出 RVA（E-0037 摘要登记值）");
    let s570 = exports.by_ordinal(570).expect("Storm 序号 570 不在导出表");
    assert_eq!(s570.rva, 0x03_a610, "#570 导出 RVA（E-0037 摘要登记值）");
}
