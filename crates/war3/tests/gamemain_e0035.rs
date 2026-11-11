//! E-0035 证据检查：`Game.dll` 唯一导出 `GameMain` 的入口结构。
//!
//! 期望值取自 docs/EVIDENCE.md E-0035（42 条指令 / 155 字节 / `ret 4` / 13 处 call /
//! 返回恒 0；标签表 0x6fbdab98 八个槽、启动时刻 0x6fbdabe4 都在 `.data` 无后备尾部）
//! 与 E-0033（`GameMain` 是唯一非空导出、RVA 0x297d0）、E-0006（Storm 503 = strncat）。
//! 语料缺失=红，不做跳过。

mod common;

use common::sha256;
use std::path::Path;
use war3::gamemain::{
    self, CallSite, Entry, GAMEMAIN_BYTES, GAME_TAG, START_TICK_VA, TAG_SLOTS, TAG_TABLE_VA,
};
use war3::pe::PeImage;

const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";
const GAME_DLL_LEN: usize = 13_187_048;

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

fn entry() -> (Vec<u8>, Entry) {
    let data = load("Game.dll");
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    let entry = gamemain::observe(&image).expect("GameMain 结构读取失败");
    (data, entry)
}

/// 语料身份：换档即红，避免在别的 Game.dll 上「验出」旧结论。
#[test]
fn corpus_identity() {
    let game = load("Game.dll");
    assert_eq!(hex(&sha256(&game)), GAME_DLL_SHA256, "Game.dll 身份不符");
    assert_eq!(game.len(), GAME_DLL_LEN);
}

/// 签名与边界：`ret 4`、42 条、155 字节、出口后即填充、返回恒 0。
#[test]
fn signature_and_bounds() {
    let (_data, e) = entry();
    assert_eq!(
        e.prologue,
        [0x55, 0x8b, 0xec, 0x81, 0xec, 0x08, 0x01, 0x00],
        "函数序不符"
    );
    assert_eq!(e.param_bytes, 4, "应只有一个栈参数（`ret 4`）");
    assert_eq!(e.instructions, 42, "指令条数与 E-0035 不符");
    assert_eq!(e.encoded_len, GAMEMAIN_BYTES, "覆盖长度与 E-0035 不符");
    assert!(e.ends_at_padding, "函数体应止于 `CC` 填充");
    assert!(e.returns_zero, "出口前应有 `xor eax,eax`（返回值恒 0）");
}

/// 调用序逐项：13 处直接 call，目标与「是否导入桩」都对得上。
#[test]
fn call_sequence() {
    let (_data, e) = entry();
    let got: Vec<(u32, Option<&str>)> = e
        .calls
        .iter()
        .map(|c| (c.target, c.symbol.as_deref()))
        .collect();
    let want: Vec<(u32, Option<&str>)> = vec![
        (0x002b_ee0, None),
        (0x0015_4d30, Some("KERNEL32.dll!GetTickCount")),
        (0x0015_4940, None),
        (0x0015_4630, None),
        (0x0015_3f60, None),
        (0x0012_063a, Some("Storm.dll!#503")),
        (0x0012_06c4, Some("Storm.dll!#585")),
        (0x0002_7d40, None),
        (0x0002_7fb0, None),
        (0x0005_7240, None),
        (0x0002_7660, None),
        (0x0015_3e30, None),
        (0x0077_1125, None),
    ];
    assert_eq!(got, want, "调用序与 E-0035 不符");

    // 只有三处是导入桩，其余都是内部函数。
    assert_eq!(e.calls.iter().filter(|c| c.via_thunk).count(), 3);
    for c in &e.calls {
        assert_eq!(c.via_thunk, c.symbol.is_some(), "桩标记与符号必须同真同假");
    }
}

/// 负证据：`GameMain` 本体没有引用 USER32 —— 「它是消息循环 / WndProc」不成立。
///
/// 判据是「调用目标里没有一个落在 USER32 的 IAT 槽上」，且 Game.dll 确有一批
/// USER32 槽（104 个，E-0033 的导入面统计），所以这不是「USER32 槽为空」的空真。
#[test]
fn no_user32_dependency() {
    let (data, e) = entry();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    let mut user32_slots = 0usize;
    let mut user32_targets = Vec::new();
    for desc in image.import_directory().expect("导入表解析失败") {
        if !desc.dll.eq_ignore_ascii_case("USER32.dll") {
            continue;
        }
        user32_slots += desc.symbols.len();
        for symbol in &desc.symbols {
            if e.calls.iter().any(|c: &CallSite| {
                c.symbol.as_deref()
                    == Some(&format!(
                        "USER32.dll!{}",
                        match symbol.name {
                            war3::pe::ImportName::Name(n) => n.to_string(),
                            war3::pe::ImportName::Ordinal(o) => format!("#{o}"),
                        }
                    ))
            }) {
                user32_targets.push(symbol.iat_rva);
            }
        }
    }
    assert_eq!(user32_slots, 104, "USER32 导入符号数与 E-0033 不符");
    assert!(
        user32_targets.is_empty(),
        "GameMain 不应调用 USER32：{user32_targets:?}"
    );
}

/// 两个全局都在 `.data` 的无文件后备尾部：静态读取必须为空，运行期初值为 0。
#[test]
fn globals_are_zero_initialised() {
    let (data, _e) = entry();
    let image = PeImage::parse(&data).expect("PE 头解析失败");

    let data_section = image
        .sections()
        .iter()
        .find(|s| s.name() == ".data")
        .expect("缺 .data");
    assert!(
        data_section.raw_size < data_section.virtual_size,
        ".data 应存在未初始化尾部（raw 0x{:x} < vsize 0x{:x}）",
        data_section.raw_size,
        data_section.virtual_size
    );

    for va in [START_TICK_VA, TAG_TABLE_VA] {
        let rva = va - image.image_base();
        assert!(
            !gamemain::has_file_backing(&image, rva),
            "{va:#x} 应在无后备尾部（否则静态初值不为 0）"
        );
        assert_eq!(image.rva_to_offset(rva), None, "{va:#x} 不应有文件偏移");
    }

    // 标签表紧邻启动时刻全局之前：tag 区 8×8，handle 字段固定在 +4。
    assert_eq!(START_TICK_VA - TAG_TABLE_VA, 0x4c, "相对位置不符");
    assert_eq!(TAG_SLOTS, 8);
    assert_eq!(GAME_TAG, 0x6761_6d65, "4CC 应为 \"game\"");
    assert_eq!(GAME_TAG.to_le_bytes(), *b"emag", "小端落地为 emag 字节序");
}

/// 注册 / 注销的字节锚：8 槽线性扫 + `[eax*8 + 表]` 寻址；注销命中即双清零。
#[test]
fn tag_table_access_shape() {
    let (data, _e) = entry();
    let image = PeImage::parse(&data).expect("PE 头解析失败");

    // 0x154630 注册：`cmp eax, 8`（83 f8 08），tag 槽 +0x0、handle 槽 +0x4。
    let reg = image.read(0x15_4630, 0x45).expect("读取 0x154630 失败");
    assert!(
        reg.windows(3).any(|w| w == [0x83, 0xf8, 0x08]),
        "注册函数应有 `cmp eax, 8`（8 槽上界）"
    );
    assert!(
        reg.windows(7)
            .any(|w| w == [0x89, 0x0c, 0xc5, 0x98, 0xab, 0xbd, 0x6f]),
        "注册应写 `[eax*8+0x6fbdab98]`"
    );
    assert!(
        reg.windows(7)
            .any(|w| w == [0x89, 0x14, 0xc5, 0x9c, 0xab, 0xbd, 0x6f]),
        "注册应写 `[eax*8+0x6fbdab9c]`"
    );

    // 0x153e30 注销：两处 `mov dword [eax*8+…], 0`。
    let unreg = image.read(0x15_3e30, 0x29).expect("读取 0x153e30 失败");
    assert!(
        unreg
            .windows(8)
            .any(|w| w == [0xc7, 0x04, 0xc5, 0x98, 0xab, 0xbd, 0x6f, 0x00]),
        "注销应清 tag 槽"
    );
    assert!(
        unreg
            .windows(8)
            .any(|w| w == [0xc7, 0x04, 0xc5, 0x9c, 0xab, 0xbd, 0x6f, 0x00]),
        "注销应清 handle 槽"
    );

    // 0x154940 写启动时刻：`mov [0x6fbdabe4], ecx; ret`。
    let store = image.read(0x15_4940, 7).expect("读取 0x154940 失败");
    assert_eq!(store, [0x89, 0x0d, 0xe4, 0xab, 0xbd, 0x6f, 0xc3]);
}

/// 门控函数 `0x27fb0` 的成功出口返回 1（这正是 GameMain 收尾分支的依据）。
#[test]
fn gate_returns_one_on_success() {
    let (data, _e) = entry();
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    let gate = image.read(0x02_7fb0, 0x124).expect("读取 0x27fb0 失败");
    assert!(
        gate.windows(6)
            .any(|w| w == [0xb8, 0x01, 0x00, 0x00, 0x00, 0xc3]),
        "门控成功路径应为 `mov eax, 1; ret`"
    );
    // 首指令把 "Warcraft III Game Application" 交给单实例检查。
    let name = image.cstr(0x95_1d50, 0x40).expect("缺应用名单例串");
    assert_eq!(name, "Warcraft III Game Application");
    assert!(
        gate.windows(5).any(|w| w == [0xb9, 0x50, 0x1d, 0x95, 0x6f]),
        "门控应把该串地址装入 ecx"
    );
}
