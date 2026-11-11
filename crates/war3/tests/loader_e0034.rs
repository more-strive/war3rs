//! E-0034 证据检查：War3.exe → Game.dll 动态装载链。
//!
//! 期望值取自 docs/EVIDENCE.md E-0034（装载桩 RVA 0x2280..0x23ea、`ret 0x10`、
//! 唯一调用点 0x46d5、返回值落 0x46C214）与 E-0001（War3.exe 身份、Game.dll 不在静态
//! 导入表）、E-0033（Game.dll 唯一导出 `GameMain` @ RVA 0x297d0）。
//! 语料缺失=红，不做跳过。

mod common;

use common::sha256;
use std::path::Path;
use war3::loader::{
    self, ErrorSite, LaunchChain, ERROR_CAPTION, ERROR_MESSAGES, GAME_ENTRY, GAME_MODULE,
    OPTIONAL_ENTRY, OPTIONAL_MODULE, RESULT_SINK_RVA, STUB_CALLER_RVA, STUB_END_RVA, STUB_PROLOGUE,
    STUB_RVA,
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

/// 基准身份（docs/EVIDENCE.md 基准身份表）。
const WAR3_EXE_SHA256: &str = "487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2";
const WAR3_EXE_LEN: usize = 514_536;
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const GAME_MAIN_RVA: u32 = 0x297d0;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn corpus_identity() {
    let exe = load("War3.exe");
    assert_eq!(exe.len(), WAR3_EXE_LEN, "War3.exe 长度不符");
    assert_eq!(hex(&sha256(&exe)), WAR3_EXE_SHA256, "War3.exe 身份不符");
    let game = load("Game.dll");
    assert_eq!(hex(&sha256(&game)), GAME_DLL_SHA256, "Game.dll 身份不符");
}

/// 装载链读出来必须逐字段等于证据值（不是「至少找到」）。
#[test]
fn launch_chain_observed() {
    let exe = load("War3.exe");
    let image = PeImage::parse(&exe).expect("PE 头解析失败");
    let chain = loader::observe(&image).expect("装载链读取失败");

    assert_eq!(
        chain,
        LaunchChain {
            module_name_rva: 0x5ca20,
            entry_symbol_rva: 0x5ca4c,
            load_call_rva: 0x2383,
            getproc_call_rva: 0x23aa,
            invoke_rva: 0x23ca,
            free_call_rva: 0x23cf,
            error_sites: vec![
                ErrorSite {
                    text_rva: 0x5ca34,
                    call_rva: 0x239c,
                },
                ErrorSite {
                    text_rva: 0x5ca58,
                    call_rva: 0x23c1,
                },
            ],
        }
    );

    // 链的语义锚：模块名/入口名/失败文案必须逐字就是这些串。
    assert_eq!(image.cstr(chain.module_name_rva, 16), Some(GAME_MODULE));
    assert_eq!(image.cstr(chain.entry_symbol_rva, 16), Some(GAME_ENTRY));
    assert_eq!(
        image.cstr(chain.error_sites[0].text_rva, 32),
        Some(ERROR_MESSAGES[0])
    );
    assert_eq!(
        image.cstr(chain.error_sites[1].text_rva, 32),
        Some(ERROR_MESSAGES[1])
    );
    // 两处对话框标题共用一个 "Error" 常量（RVA 0x5ca2c，被两处 push 复用）。
    assert_eq!(image.cstr(0x5ca2c, 8), Some(ERROR_CAPTION));

    // 可选模块与它的入口符号也在同一张字符串区（先于 Game.dll 尝试）。
    assert_eq!(image.cstr(0x5c9f4, 16), Some(OPTIONAL_MODULE));
    assert_eq!(image.cstr(0x5ca0c, 24), Some(OPTIONAL_ENTRY));

    // 调用顺序：装载 → 取址 → 间接调用 → 释放。
    assert!(chain.load_call_rva < chain.getproc_call_rva);
    assert!(chain.getproc_call_rva < chain.invoke_rva);
    assert!(chain.invoke_rva < chain.free_call_rva);
}

/// 桩的字节锚：函数序、`ret 0x10`、唯一调用点、返回值落点。
#[test]
fn stub_anchor_bytes() {
    let exe = load("War3.exe");
    let image = PeImage::parse(&exe).expect("PE 头解析失败");

    assert_eq!(
        image.read(STUB_RVA, STUB_PROLOGUE.len()),
        Some(&STUB_PROLOGUE[..]),
        "桩函数序不符"
    );
    assert_eq!(
        loader::stub_ret_imm(&image, STUB_END_RVA),
        Some(0x10),
        "桩尾应为 ret 0x10（4 个栈参）"
    );

    assert_eq!(
        loader::direct_callers(&image, STUB_RVA).expect("调用点扫描失败"),
        vec![STUB_CALLER_RVA],
        "桩应只有一个直接调用点"
    );

    // 调用点后紧接 `mov [全局], eax`：GameMain 返回值存这里。
    let at = STUB_CALLER_RVA + 5;
    assert_eq!(
        image.read(at, 1).map(|b| b[0]),
        Some(0xa3),
        "缺少 mov [全局],eax"
    );
    assert_eq!(image.read_u32(at + 1), Some(RESULT_SINK_RVA));
    // 调用前压的第一个实参是映像基址（0x400000）。
    assert_eq!(image.read_u32(STUB_CALLER_RVA - 4), Some(0x0040_0000));
}

/// 交接两侧对得上：War3.exe 静态导入表里没有 Game.dll，而 Game.dll 唯一导出就叫 GameMain。
#[test]
fn handoff_resolves_to_single_export() {
    let exe = load("War3.exe");
    let war3 = PeImage::parse(&exe).expect("PE 头解析失败");
    let descriptors = war3.import_directory().expect("导入表解析失败");
    assert!(
        descriptors
            .iter()
            .all(|d| !d.dll.eq_ignore_ascii_case(GAME_MODULE)),
        "Game.dll 不应出现在 War3.exe 的静态导入表里（否则不是动态装载）"
    );
    let kernel = descriptors
        .iter()
        .find(|d| d.dll.eq_ignore_ascii_case("KERNEL32.dll"))
        .expect("缺 KERNEL32.dll 描述符");
    for want in ["LoadLibraryA", "GetProcAddress", "FreeLibrary"] {
        assert!(
            kernel
                .symbols
                .iter()
                .any(|s| s.name == war3::pe::ImportName::Name(want)),
            "KERNEL32 缺按名导入 {want}"
        );
    }

    let game = load("Game.dll");
    let engine = PeImage::parse(&game).expect("Game.dll PE 头解析失败");
    let exports = engine
        .export_directory()
        .expect("导出表解析失败")
        .expect("Game.dll 应有导出目录");
    assert_eq!(exports.exported_count(), 1, "Game.dll 应只有 1 个非空导出");
    let only = &exports.symbols[0];
    assert_eq!(only.name, Some(GAME_ENTRY), "唯一导出名应为 GameMain");
    assert_eq!(only.rva, GAME_MAIN_RVA, "GameMain 入口 RVA 不符");
}
