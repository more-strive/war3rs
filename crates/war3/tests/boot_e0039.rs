//! E-0039 证据检查：`GameMain` 门控体 `0x27fb0` 的启动流程 + Storm 命令行选项族。
//!
//! 期望值取自 docs/EVIDENCE.md E-0039（73 条指令 / 292 字节 / 34 处 call / 3 处出口
//! 0·0·1；单实例具名事件、`WARCRAFT_III_OK` 信号、偏好 selector 0x50、四道闸顺序、
//! 主运行段 12 处 call 与 9 项命令行开关），并与 E-0035（入口 0x297d0 调用 0x27fb0）、
//! E-0032（Selector::All = 0x50）、E-0010（`0x6f0280e0` 是 FrameDef 装载链）互证。
//! 语料缺失=红，不做跳过。

mod common;

use common::sha256;
use std::path::Path;
use war3::boot::{
    self, phase_of, Boot, Phase, CMDLINE_NAMES, CMDLINE_SETUP_RVA, CMDLINE_SLOTS, EXPECTED_CALLS,
    GATE_BYTES, GATE_CALLS, GATE_INSTRUCTIONS, GATE_RVA, MAP_RESOURCES, OK_EVENT,
    PREF_SELECTOR_ALL, RUN_CALLS, RUN_RVA,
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

fn boot() -> (Vec<u8>, Boot) {
    let data = load("Game.dll");
    let image = PeImage::parse(&data).expect("PE 头解析失败");
    let b = boot::observe(&image).expect("门控体结构读取失败");
    (data, b)
}

/// 语料身份：换档即红，避免在别的 Game.dll 上「验出」旧结论。
#[test]
fn corpus_identity() {
    let game = load("Game.dll");
    assert_eq!(hex(&sha256(&game)), GAME_DLL_SHA256, "Game.dll 身份不符");
    assert_eq!(game.len(), GAME_DLL_LEN);
}

/// 边界：`0x27fb0` 起 292 字节 73 条 34 处 call，三处出口 eax 为 0 / 0 / 1。
#[test]
fn gate_bounds_and_exits() {
    let (_data, b) = boot();
    assert_eq!(
        b.encoded_len, GATE_BYTES,
        "覆盖字节数不符（应止于 0x280d4 的 CC 填充）"
    );
    assert_eq!(b.instructions, GATE_INSTRUCTIONS, "指令条数不符");
    assert_eq!(b.calls.len(), GATE_CALLS, "call 处数不符");
    assert_eq!(b.exits.len(), 3, "出口数不符");
    let sites: Vec<(u32, Option<u32>)> = b.exits.iter().map(|e| (e.rva, e.code)).collect();
    assert_eq!(
        sites,
        vec![(0x27fcc, Some(0)), (0x28063, Some(0)), (0x280d3, Some(1))],
        "三条出口必须落在 0x27fcc / 0x28063 / 0x280d3 且 eax 分别为 0 / 0 / 1"
    );
    assert_eq!(GATE_RVA, 0x27fb0);
}

/// 调用序即位置契约：34 处目标逐一核对（E-0039 摘要逐行）。
#[test]
fn call_sequence_matches_evidence() {
    let (_data, b) = boot();
    let got: Vec<u32> = b.calls.iter().map(|c| c.target).collect();
    assert_eq!(got, EXPECTED_CALLS.to_vec(), "call 目标序与证据不符");
    // 三处是导入桩：Storm 567/565/460/469/568 一族在注册命名段。
    let thunked: Vec<(u32, String)> = b
        .calls
        .iter()
        .filter(|c| c.via_thunk)
        .map(|c| (c.rva, c.symbol.clone().unwrap_or_default()))
        .collect();
    let syms: Vec<&str> = thunked.iter().map(|(_, s)| s.as_str()).collect();
    assert_eq!(
        syms,
        vec![
            "Storm.dll!#567",
            "Storm.dll!#565",
            "Storm.dll!#460",
            "Storm.dll!#469",
            "Storm.dll!#568",
        ],
        "注册命名段应恰好是 Storm 567/565/460/469/568 五个导入桩"
    );
}

/// 单实例门：`CreateEventA(NULL,TRUE,FALSE,name)` 的事件名、OK 信号名、退出路径顺序。
#[test]
fn instance_gate_is_named_event() {
    let (_data, b) = boot();
    assert_eq!(b.instance_event, "Warcraft III Game Application");
    assert_eq!(b.ok_event, OK_EVENT);
    assert_eq!(OK_EVENT, "WARCRAFT_III_OK");
    // 门控段：检测 → （已在运行）OK 信号 → 致命退出(0) → ret
    let gate: Vec<u32> = b
        .calls
        .iter()
        .zip(b.phases.iter())
        .filter(|(_, p)| **p == Phase::Gate)
        .map(|(c, _)| c.target)
        .collect();
    assert_eq!(gate, vec![0x155890, 0x02b490, 0x0277c0]);
    // 占用段第一条：同一个事件名的 CreateEventA
    assert_eq!(b.calls[3].target, 0x155880, "第 4 处 call 应是占用事件名");
    assert_eq!(phase_of(b.calls[3].rva), Phase::Identify);
}

/// 注册命名：应用标题/构建号来自 Storm 565/460 前的 `push`。
#[test]
fn app_identity_registered_with_storm() {
    let (_data, b) = boot();
    assert_eq!(b.app_title, "Warcraft III (build 52240)");
    assert_eq!(b.app_build, 0xcc10);
    assert_eq!(b.app_build, 52240);
}

/// 偏好：单例在前、All 选择器全量装载在后（E-0032 的 `0x50` 语义）。
#[test]
fn preferences_load_all_at_boot() {
    let (_data, b) = boot();
    assert_eq!(b.pref_selector, PREF_SELECTOR_ALL);
    assert_eq!(PREF_SELECTOR_ALL, 0x50);
    let store = b
        .calls
        .iter()
        .position(|c| c.target == 0x023e00)
        .expect("缺偏好单例");
    let load = b
        .calls
        .iter()
        .position(|c| c.target == 0x024bf0)
        .expect("缺偏好装载");
    assert!(store < load, "必须先建单例再装载");
    assert_eq!(phase_of(b.calls[load].rva), Phase::Init);
}

/// 四道闸的顺序：归档 → 版本 → 渲染 → （0x175d40）→ 末闸 → 失败清理。
#[test]
fn four_checks_in_order() {
    let (_data, b) = boot();
    let targets: Vec<u32> = b.calls.iter().map(|c| c.target).collect();
    let idx = |t: u32| {
        targets
            .iter()
            .position(|x| *x == t)
            .unwrap_or_else(|| panic!("缺 {t:#x}"))
    };
    let (archive, version, render, final_check) = (
        idx(boot::CHECK_ARCHIVE_RVA),
        idx(boot::CHECK_VERSION_RVA),
        idx(boot::CHECK_RENDER_RVA),
        idx(boot::CHECK_LOCALE_RVA),
    );
    assert!(
        archive < version && version < render && render < final_check,
        "四道闸顺序不符"
    );
    assert_eq!(
        targets[render + 1],
        0x0017_5d40,
        "渲染闸之后应先跑 0x175d40 再进末闸"
    );
    assert_eq!(targets[final_check + 1], 0x0277c0, "末闸失败走致命退出");
    assert_eq!(targets[final_check + 2], 0x0002_7660, "失败清理 0x27660");
    assert_eq!(phase_of(targets_rva(&b, final_check)), Phase::Init);
    assert_eq!(phase_of(targets_rva(&b, final_check + 1)), Phase::Fail);
}

fn targets_rva(b: &Boot, idx: usize) -> u32 {
    b.calls[idx].rva
}

/// 主运行段：12 处 call、两张地图预览名、三个注册的函数指针。
#[test]
fn run_segment_registers_resources_and_callbacks() {
    let (_data, b) = boot();
    let run: Vec<u32> = b
        .calls
        .iter()
        .filter(|c| c.rva >= RUN_RVA)
        .map(|c| c.target)
        .collect();
    assert_eq!(run.len(), RUN_CALLS, "主运行段 call 处数不符");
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
            0x02b_490,
            0x028b_50,
        ],
        "主运行段目标序不符"
    );
    assert_eq!(b.map_resources, MAP_RESOURCES.to_vec());
    assert_eq!(MAP_RESOURCES, ["war3mapMap.blp", "war3mapMap.tga"]);
    assert_eq!(
        b.registered_code,
        vec![0x6f02_7700, 0x6f02_80e0, 0x6f02_9530],
        "主运行段应注册三个 .text 函数指针"
    );
    // 0x6f0280e0 是 E-0010 定位的 FrameDef 装载链入口（RVA 0x280e0）。
    assert_eq!(0x6f02_80e0u32 - 0x6f00_0000, 0x0002_80e0);
    assert_eq!(
        phase_of(b.calls.iter().find(|c| c.rva >= RUN_RVA).unwrap().rva),
        Phase::Run
    );
}

/// 命令行选项族：9 项开关、其中 3 项带值（flags 0x20000）。
#[test]
fn storm_cmdline_option_table() {
    let (_data, b) = boot();
    let names: Vec<&str> = b.options.iter().map(|o| o.name.as_str()).collect();
    assert_eq!(names, CMDLINE_NAMES.to_vec(), "选项名或顺序不符");
    assert_eq!(b.options.len(), CMDLINE_SLOTS);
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
    for (i, opt) in b.options.iter().enumerate() {
        assert_eq!(opt.index as usize, i, "index 应与表内位置一致");
    }
    // 表就在初始化段第一处 call（Storm!476 注册 → Storm!479 解析）用到的那个常量上。
    assert_eq!(boot::CMDLINE_TABLE_VA, 0x6f95_2b30);
    assert_eq!(b.calls[11].target, CMDLINE_SETUP_RVA);
    assert_eq!(b.calls[11].symbol, None, "0x475d0 是内部包装，不是导入桩");
}
