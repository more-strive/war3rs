//! E-0279 增补⑱ SM 控制台命令族消费（写码窗 AUDIO-W6，2026-12-12）＋增补⑲ 消费
//! 注记级对齐（消费窗 AUDIO-W7，2026-12-12：SMVerbose 空体正名/分发链体级/注册键
//! 定谳/重复注册与未注册注销定谳/X 槽四通道——零行为改动）＋增补⑳ 消费注记级
//! 对齐（消费窗 AUDIO-W8，2026-12-12：X 快照值 8/3/4 业务语义解锁＝8 串参/
//! 3 整参/4 浮点参＋flag＝参数个数＋FUN_6f78a8c0 分发参数解析体级＋勘误裁定
//! 0x6f736280 定谳闭账＋表内层七体＋下游十体＋释放面⑤登记面——零行为改动）。
//! ＋增补⑲① 重复注册/未注册注销幂等面断言钉死（消费窗 AUDIO-W10，2026-12-12：
//! 可写刀①同名重复向量对账收口＝SM 面注记核验零漂移＋套件断言面两钉；零行为改动）。
//!
//! 注册/注销/分发承载面（`war3::audio::sm_console`）：重建体 FUN_6f339df0 经
//! 注册原语 FUN_6f179ce0 恰 11 站（0x6f33a05a..0x6f33a18a）＋拆除体 FUN_6f33d380
//! 经注销原语 FUN_6f179e60 同 11 站（0x6f33d3b6..0x6f33d41a）同序＋名↔处理函数
//! 配对表 11 对＋X dword 常量槽六件；分发＝`Cheat` native 已知名集合命中
//! （E-0328 在档）。
//!
//! 权威面＝`docs/evidence/e0279.md` 增补⑱①–④＋增补⑲①–⑤＋增补⑳①-⑤；验收向量＝确定性摘要
//! `evidence/summaries/e0279f-audio-ev6.txt`（自检 52/52，sha256
//! `d137cf7b…3971` 本套件钉死）＋机械源 `evidence/parsers/probe_e0279f_audio_ev6.py`
//! （REG_SITES/TEAR_SITES/X_DWORDS/BODIES 四钉表，逐行机械引用）。声明：钉值
//! 机械引用摘要锚串与探针元组——期望值不取自本实现输出；消费窗零 REA job、
//! 零新 E-ID。**全量未跑（多窗口令 2026-12-05）**。

mod common;

use std::path::Path;

use war3::audio::sm_console::{
    register_console_commands, unregister_console_commands, x_slot_value, SM_CONSOLE_COMMANDS,
    X_CONSTANT_SLOTS,
};
use war3::jass::slot_kind;
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::TickExecCore;

/// EV6 确定性摘要（权威落盘面）。
const EV6_SUMMARY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0279f-audio-ev6.txt"
);
/// 摘要 sha256（`--write` 双跑同哈希；文件纯 LF，raw＝LF 归一）。
const EV6_SUMMARY_SHA256: &str = "d137cf7bf97f1cc370ee0e332fc0b4c50b191aeff7c60c9f5029b66119253971";
/// EV6 探针（机械源：REG_SITES/TEAR_SITES/X_DWORDS/BODIES）。
const EV6_PROBE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/parsers/probe_e0279f_audio_ev6.py"
);

/// EV8 确定性摘要（AUDIO-REG-FIX-W 2026-12-12 补写定稿＝探针 main() 已补
/// build_summary() 调用；勘误注记一＝旧 1B 标记 sha 作废、新 sha 接替）。
const EV8_SUMMARY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0279h-audio-ev8.txt"
);
/// EV8 摘要 sha256＝补写定稿（--write/--check 双跑同哈希复验；旧 1B 标记
/// sha256("\n")＝01ba4719…546b 作废随勘误注记一）。
const EV8_SUMMARY_SHA256: &str = "7cc8b959f9a197dc172aad179f268d4779dff6d67849c1322ab3e4729563d03c";
/// EV8 探针（机械源：RAW_SHA 九件＋BODIES/CALLERS/CALLEES/asm 钉表）。
const EV8_PROBE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/parsers/probe_e0279h_audio_ev8.py"
);
/// E-0279 详情档（增补⑳①-⑤ 权威文本面）。
const E0279_DETAIL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/evidence/e0279.md");

fn sha256_hex(bytes: &[u8]) -> String {
    let d = common::sha256(bytes);
    let mut s = String::with_capacity(64);
    for b in d {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// 读证据文件并归一 LF（autocrlf 检出形免疫）；缺席＝skip-with-reason。
fn read_lf(path: &str) -> Option<String> {
    let p = Path::new(path);
    let Ok(bytes) = std::fs::read(p) else {
        eprintln!("skip-with-reason: evidence missing: {}", p.display());
        return None;
    };
    let text = String::from_utf8(bytes).expect("证据文件为 UTF-8");
    Some(text.replace("\r\n", "\n"))
}

fn slot(kind: u8, value: i32) -> Slot {
    Slot { kind, value }
}

/// 字面量表：id 0＝null 串（`text_arg` 对 0 早退），有效串自 1 起。
fn literals(core: &mut TickExecCore, names: &[&str]) {
    let mut v = vec!["#null".to_string()];
    v.extend(names.iter().map(|n| n.to_string()));
    core.set_literal_strings(&v);
}

/// 经 `Cheat` native 驱动一次分发（`literals` 表 id0＝null 占位，实参＝id+1）。
fn cheat_native(core: &mut TickExecCore, idx: i32) {
    core.try_call("Cheat", &[slot(slot_kind::STRING, idx + 1)])
        .unwrap_or_else(|e| panic!("Cheat: {}", e.what));
}

fn cheat_counts(core: &TickExecCore) -> (u32, u32) {
    let ch = core.misc_ui_flow().cheat.clone();
    (ch.dispatched, ch.unmatched)
}

// ════════════ 摘要＋探针锚串复读（证据完整性门）════════════

/// 先复读证据再断言产品：EV6 摘要 sha256 钉＋配对表/勘正/沿留锚串；探针
/// REG_SITES 六代表行＋TEAR_SITES/X_DWORDS 全件＋BODIES 置位/清位/钳写站。
#[test]
fn ev6_summary_and_probe_anchors_restate_the_contract() {
    let Some(summary) = read_lf(EV6_SUMMARY) else {
        return;
    };
    assert_eq!(
        sha256_hex(summary.as_bytes()),
        EV6_SUMMARY_SHA256,
        "e0279f 摘要 sha256 钉（--write 双跑同哈希）"
    );
    for anchor in [
        // ①注册站计数定谳（勘正两旧读法）
        "FUN_6f179ce0 注册站恰 11",
        "全 .text 恰 16＝11 SM 族＋邻接 5 站宿主",
        "注销站同 11、注销序＝注册序",
        // ②配对表代表行（首行/旗2 行/X 槽区分行/末行）
        "SMReload(0x6f989c3c)",
        "ps(0x6f989c48)",
        "ChannelVolume(0x6f989c8c)",
        "X=&3(0x6f989c2c)",
        "SM3DVolumeScale(0x6f989cb8)",
        "X=&4(0x6f989c38)",
        // ②勘正⑯① 四记法＋X 槽沿留
        "名单四记法无站对应",
        "X=dword 常量槽 {0x6f989c24=8, 0x6f989c28=3, 0x6f989c2c=3,",
        "'MusicToggle'（界外）",
        // ③处理体调用面代表（W5R 移交件＋钳写体＋打印形）
        "SMEnable(位序 shl→置位 FUN_6f339a60，站 0x6f3208d1)＝AUDIO-W5R 移交件闭合",
        "SM3DVolumeScale→FUN_6f145160",
        "报告打印形",
    ] {
        assert!(summary.contains(anchor), "摘要锚串缺席：{anchor}");
    }
    let Some(probe) = read_lf(EV6_PROBE) else {
        return;
    };
    for anchor in [
        // REG_SITES 代表行（首/旗1 X 槽/旗2 区分槽/末）
        "(0x6F33A05A, 0x6F989C3C, 0, 0, 0x6F320970),",
        "(0x6F33A079, 0x6F989C48, 1, 0x6F989C24, 0x6F320920),",
        "(0x6F33A0EF, 0x6F989C74, 1, 0x6F989C28, 0x6F3208C0),",
        "(0x6F33A12D, 0x6F989C8C, 2, 0x6F989C2C, 0x6F320880),",
        "(0x6F33A18A, 0x6F989CB8, 1, 0x6F989C38, 0x6F320860),",
        // TEAR_SITES 11 站（逐址在场）
        "0x6F33D3B6",
        "0x6F33D3C0",
        "0x6F33D3CA",
        "0x6F33D3D4",
        "0x6F33D3DE",
        "0x6F33D3E8",
        "0x6F33D3F2",
        "0x6F33D3FC",
        "0x6F33D406",
        "0x6F33D410",
        "0x6F33D41A",
        // X_DWORDS 六件（含未引用两槽＝全谱承载）
        "(0x6F989C24, 8)",
        "(0x6F989C28, 3)",
        "(0x6F989C2C, 3)",
        "(0x6F989C30, 4)",
        "(0x6F989C34, 3)",
        "(0x6F989C38, 4)",
        // BODIES 调用站抽查（SMEnable 置位/SMDisable 清位/SM3DVolumeScale 钳写）
        "(0x6F3208D1, \"call 0x6f339a60\")",
        "(0x6F3208B1, \"call 0x6f3399d0\")",
        "(0x6F32086E, \"call 0x6f145160\")",
    ] {
        assert!(probe.contains(anchor), "探针锚串缺席：{anchor}");
    }
}

// ════════════ 配对表位型断言（产品表 vs 机械源 11 行）════════════

/// 产品 [`SM_CONSOLE_COMMANDS`] 逐行＝探针 REG_SITES＋NAMES＋TEAR_SITES 机械
/// 转录：11 行、站序单调、逐字段钉值。
#[test]
fn pair_table_matches_ev6_mechanical_source() {
    assert_eq!(SM_CONSOLE_COMMANDS.len(), 11, "注册站恰 11（增补⑱①）");
    // 期望行（站址, 名串址, 名, 旗, X 槽, 回调, 注销站）＝REG_SITES/TEAR_SITES。
    let want: [(u32, u32, &str, u32, Option<u32>, u32, u32); 11] = [
        (
            0x6f33a05a, 0x6f989c3c, "SMReload", 0, None, 0x6f320970, 0x6f33d3b6,
        ),
        (
            0x6f33a079,
            0x6f989c48,
            "ps",
            1,
            Some(0x6f989c24),
            0x6f320920,
            0x6f33d3c0,
        ),
        (
            0x6f33a098,
            0x6f989c4c,
            "ptm",
            1,
            Some(0x6f989c24),
            0x6f320950,
            0x6f33d3ca,
        ),
        (
            0x6f33a0b7,
            0x6f989c50,
            "SMLoadCustomSLK",
            1,
            Some(0x6f989c24),
            0x6f320900,
            0x6f33d3d4,
        ),
        (
            0x6f33a0d0,
            0x6f989c60,
            "SMUnloadCustomSLK",
            0,
            None,
            0x6f320980,
            0x6f33d3de,
        ),
        (
            0x6f33a0ef,
            0x6f989c74,
            "SMEnable",
            1,
            Some(0x6f989c28),
            0x6f3208c0,
            0x6f33d3e8,
        ),
        (
            0x6f33a10e,
            0x6f989c80,
            "SMDisable",
            1,
            Some(0x6f989c28),
            0x6f3208a0,
            0x6f33d3f2,
        ),
        (
            0x6f33a12d,
            0x6f989c8c,
            "ChannelVolume",
            2,
            Some(0x6f989c2c),
            0x6f320880,
            0x6f33d3fc,
        ),
        (
            0x6f33a14c,
            0x6f989c9c,
            "SMEnvironment",
            1,
            Some(0x6f989c24),
            0x6f3208e0,
            0x6f33d406,
        ),
        (
            0x6f33a16b,
            0x6f989cac,
            "SMVerbose",
            1,
            Some(0x6f989c28),
            0x6f320990,
            0x6f33d410,
        ),
        (
            0x6f33a18a,
            0x6f989cb8,
            "SM3DVolumeScale",
            1,
            Some(0x6f989c38),
            0x6f320860,
            0x6f33d41a,
        ),
    ];
    for (i, ((st, nv, name, flag, xs, cb, ts), row)) in
        want.iter().zip(SM_CONSOLE_COMMANDS.iter()).enumerate()
    {
        assert_eq!(row.station, *st, "行{i} 注册站@0x{st:x}");
        assert_eq!(row.name_va, *nv, "行{i} 名串址@0x{nv:x}");
        assert_eq!(row.name, *name, "行{i} 名串机械转写");
        assert_eq!(row.flag, *flag, "行{i} edx 旗@站 0x{st:x}");
        assert_eq!(row.x_slot, *xs, "行{i} X 槽@站 0x{st:x}");
        assert_eq!(row.callback, *cb, "行{i} 处理体@站 0x{st:x}");
        assert_eq!(
            row.teardown_station, *ts,
            "行{i} 注销站@0x{ts:x}（注销序＝注册序）"
        );
    }
    // 站序单调（0x6f33a05a..0x6f33a18a）与注销带界（0x6f33d3b6..0x6f33d41a）。
    assert_eq!(SM_CONSOLE_COMMANDS[0].station, 0x6f33a05a);
    assert_eq!(SM_CONSOLE_COMMANDS[10].station, 0x6f33a18a);
    assert_eq!(SM_CONSOLE_COMMANDS[0].teardown_station, 0x6f33d3b6);
    assert_eq!(SM_CONSOLE_COMMANDS[10].teardown_station, 0x6f33d41a);
    for w in SM_CONSOLE_COMMANDS.windows(2) {
        assert!(w[0].station < w[1].station, "站序单调");
        assert!(
            w[0].teardown_station < w[1].teardown_station,
            "注销站序单调"
        );
    }
}

/// X 常量槽单源：六件钉值；11 对引用槽逐槽解析；`None` 行恰＝SMReload/
/// SMUnloadCustomSLK 两行（push 0 字面零）；未引用两槽仍在档全谱承载。
#[test]
fn x_constant_slots_single_source() {
    assert_eq!(
        X_CONSTANT_SLOTS,
        [
            (0x6f989c24, 8),
            (0x6f989c28, 3),
            (0x6f989c2c, 3),
            (0x6f989c30, 4),
            (0x6f989c34, 3),
            (0x6f989c38, 4)
        ],
        "X dword 常量槽六件（增补⑱② 全谱；增补⑲② 定谳＝按址快照 dword 值源→+0x24→分发参数解析消费面，值语义定谳＝增补⑳①）"
    );
    for row in SM_CONSOLE_COMMANDS.iter() {
        match row.x_slot {
            Some(slot) => {
                let v = x_slot_value(slot)
                    .unwrap_or_else(|| panic!("行 {} X 槽 0x{slot:x} 未在槽表", row.name));
                assert!(
                    [8u32, 3, 4].contains(&v),
                    "{} X 槽 0x{slot:x} 值 {v} ∈ {{8,3,4}}（在档槽值域）",
                    row.name
                );
            }
            None => assert!(
                row.name == "SMReload" || row.name == "SMUnloadCustomSLK",
                "字面 0 行恰为 SMReload/SMUnloadCustomSLK，实得 {}",
                row.name
            ),
        }
    }
    // 未被 11 对引用的两槽（0x6f989c30=4／0x6f989c34=3）在档全谱承载。
    assert_eq!(x_slot_value(0x6f989c30), Some(4));
    assert_eq!(x_slot_value(0x6f989c34), Some(3));
    assert_eq!(x_slot_value(0x6f989cc8), None, "名带邻接槽不入 X 槽表");
}

/// 逐行调用面注记钉处理体 callee（增补⑱③ 调用面机械转写）。
#[test]
fn call_faces_pin_body_callees() {
    let want: [(&str, &str); 11] = [
        ("SMReload", "call FUN_6f33c300"),
        ("ps", "call FUN_6f144e30"),
        ("ptm", "call FUN_6f33bb90"),
        ("SMLoadCustomSLK", "call FUN_6f33a6d0"),
        ("SMUnloadCustomSLK", "call FUN_6f33d9d0"),
        ("SMEnable", "call FUN_6f339a60"),
        ("SMDisable", "call FUN_6f3399d0"),
        ("ChannelVolume", "call FUN_6f33ccd0"),
        ("SMEnvironment", "call FUN_6f33afa0"),
        ("SMVerbose", "call FUN_6f179f20"),
        ("SM3DVolumeScale", "call FUN_6f145160"),
    ];
    for (name, callee) in want.iter() {
        let row = SM_CONSOLE_COMMANDS
            .iter()
            .find(|r| r.name == *name)
            .unwrap_or_else(|| panic!("配对行 {name} 缺席"));
        assert!(
            row.call_face.contains(callee),
            "{} 调用面缺 {callee}：{}",
            row.name,
            row.call_face
        );
    }
    // W5R 移交件与打印形细节注记在场。
    let enable = &SM_CONSOLE_COMMANDS[5];
    assert_eq!(enable.name, "SMEnable");
    assert!(
        enable.call_face.contains("0x6f3208d1"),
        "SMEnable 体置位站 0x6f3208d1 注记"
    );
    let verbose = &SM_CONSOLE_COMMANDS[9];
    assert_eq!(verbose.name, "SMVerbose");
    assert!(
        verbose.call_face.contains("[ecx+0xc]") && verbose.call_face.contains("报告打印形"),
        "SMVerbose 虚槽分发打印形注记"
    );
    // 增补⑲④ 正名：callee 自身＝1B 纯 RET 空体（零操作），报告经处理体虚槽完成。
    assert!(
        verbose.call_face.contains("空体") && verbose.call_face.contains("零操作"),
        "SMVerbose callee 空体正名（增补⑲④）"
    );
}

// ════════════ 增补⑳ 证据锚复读（AUDIO-EV8＝X 语义解锁＋勘误裁定定谳）════════════

/// EV8 摘要件＝AUDIO-REG-FIX-W 2026-12-12 补写定稿（探针 main() 已补
/// build_summary() 调用；--write 双跑同哈希复验；消费注记九 1B 标记观察经
/// 勘误注记一收口＝旧 sha 作废新 sha 接替）；本测钉定稿哈希作存续门＋增补⑳
/// 定谳锚串直接复读详情档＋探针 RAW_SHA 九件代表钉。
#[test]
fn ev8_amendment_anchors_restate_x_semantics() {
    let Some(summary) = read_lf(EV8_SUMMARY) else {
        return;
    };
    assert_eq!(
        sha256_hex(summary.as_bytes()),
        EV8_SUMMARY_SHA256,
        "e0279h 摘要 sha256 钉（补写定稿＝勘误注记一接替）"
    );
    let Some(detail) = read_lf(E0279_DETAIL) else {
        return;
    };
    for anchor in [
        // 增补⑳① X 值语义解锁＋flag 语义升级＋ABI/缺参面
        "X 快照值语义定谳＝8→1 个字符串参/3→1 个 strtoul 整参/4→1 个 atof 浮点参",
        "+0x20「旗」语义升级＝参数个数（非布尔旗）",
        "callers=[FUN_6f179230] 全引擎唯一消费站",
        "ABI＝(ECX=strtok 上下文值",
        "每命令独立解析全参、分词状态不回传 dispatch",
        "2＝串布尔",
        "3＝strtoul(s,0,0)",
        "5＝atoi",
        "8＝字符串",
        "缺参＝解析失败返 0",
        // 增补⑳② trampoline＋表内层
        "哈希先行 trampoline",
        // 增补⑳④ 勘误裁定（⑲⑤⑦ 双读并录闭账）
        "应勘正为 FUN_6f736280",
        // 增补⑳⑤ 释放面维持
        "维持「泄漏面静态不可证」",
    ] {
        assert!(detail.contains(anchor), "e0279.md 增补⑳ 锚串缺席：{anchor}");
    }
    let Some(probe) = read_lf(EV8_PROBE) else {
        return;
    };
    for anchor in [
        // RAW_SHA 九件代表（首/中/末）
        "\"bcbff1a1c1d73ec61d1175d852f73678b991d2cc8112c419420a72f33f9d494e\"",
        "\"69518f42372228ff5f720476b9c69930debd484f25bbf36c5a71eb43f28a23bc\"",
        "\"d1fabac0bf74396513a5b8dd354f5ce256685225d6e064e764219eca36095c6e\"",
    ] {
        assert!(
            probe.contains(anchor),
            "EV8 探针 RAW_SHA 锚串缺席：{anchor}"
        );
    }
}

/// 增补⑳① 定谳消费（机械 join 断言，零行为）：flag＝节点 +0x20＝参数个数
/// （0 参＝SMReload/SMUnloadCustomSLK 且 X=None、2 参＝ChannelVolume、其余＝
/// 1 参且 X=Some）；X 槽值语义 8→串参/3→整参/4→浮点参逐行一致；ChannelVolume
/// 类型码数组＝0x6f989c2c 起 2 dword＝[3,4]＝(整参,浮点参)＝(通道,音量)
/// （勘误注记一② 字节级实证定谳＝ev7c raw read_bytes(0x6f989c24,40) 复读
/// 0x6f989c2c=3/0x6f989c30=4；处理体读参形 [ebp+8] int/[ebp+0xc] float 对合）。
#[test]
fn x_snapshot_value_semantics_unlocked_amendment20() {
    for row in SM_CONSOLE_COMMANDS.iter() {
        match row.flag {
            0 => assert!(
                row.x_slot.is_none() && (row.name == "SMReload" || row.name == "SMUnloadCustomSLK"),
                "{} 0 参行应 X=None 且仅 SMReload/SMUnloadCustomSLK，实得 {}",
                row.name,
                row.x_slot.is_some()
            ),
            1 => assert!(
                row.x_slot.is_some(),
                "{} 1 参行应有类型码数组源 X 槽",
                row.name
            ),
            2 => assert!(
                row.name == "ChannelVolume" && row.x_slot == Some(0x6f989c2c),
                "2 参行恰＝ChannelVolume@0x6f989c2c，实得 {}@{:?}",
                row.name,
                row.x_slot
            ),
            other => panic!("{} flag 值域外 {other}（登记值域 0/1/2）", row.name),
        }
        if let Some(slot) = row.x_slot {
            let v = x_slot_value(slot)
                .unwrap_or_else(|| panic!("{} X 槽 0x{slot:x} 未在槽表", row.name));
            match v {
                8 => assert!(
                    matches!(row.name, "ps" | "ptm" | "SMLoadCustomSLK" | "SMEnvironment"),
                    "8→串参行名不符：{}",
                    row.name
                ),
                3 => assert!(
                    matches!(row.name, "SMEnable" | "SMDisable" | "SMVerbose")
                        || row.name == "ChannelVolume", // [3,4] 双参首码＝3（定谳）
                    "3→整参行名不符：{}",
                    row.name
                ),
                4 => assert!(
                    row.name == "SM3DVolumeScale",
                    "4→浮点参行名不符：{}",
                    row.name
                ),
                other => panic!(
                    "{} X 槽值 {other} 不在 SM 现役值域 8/3/4（增补⑳⑥⑥：2/5 现役宿主＝邻接注册带）",
                    row.name
                ),
            }
        }
    }
    // ChannelVolume 类型码数组 [3,4] 数据钉（邻接两 dword 在档值）。
    assert_eq!(
        x_slot_value(0x6f989c2c),
        Some(3),
        "ChannelVolume 类型码[0]＝strtoul 整参（通道）"
    );
    assert_eq!(
        x_slot_value(0x6f989c30),
        Some(4),
        "ChannelVolume 类型码[1]＝atof 浮点参（音量；数据带第二 dword，非 X 槽址）"
    );
    // 8 串参族四行共享 X 槽 0x6f989c24。
    let ps_slot = SM_CONSOLE_COMMANDS
        .iter()
        .find(|r| r.name == "ps")
        .unwrap()
        .x_slot;
    assert_eq!(ps_slot, Some(0x6f989c24));
    for name in ["ptm", "SMLoadCustomSLK", "SMEnvironment"] {
        let row = SM_CONSOLE_COMMANDS
            .iter()
            .find(|r| r.name == name)
            .unwrap_or_else(|| panic!("配对行 {name} 缺席"));
        assert_eq!(row.x_slot, ps_slot, "{name} 与 ps 共享串参类型码槽");
    }
}

// ════════════ 注册/注销/分发行为面（TickExecCore 名集合承载）════════════

/// 注册面：11 名注入后经 `Cheat` native 全数命中（dispatched=11）；未知名未命中。
/// CheatState 零漂移面：初值 (0,0)、命中/未命中计数、`"="` 复用。
#[test]
fn register_face_dispatches_eleven_names_via_cheat_native() {
    let mut core = TickExecCore::new();
    assert_eq!(
        cheat_counts(&core),
        (0, 0),
        "CheatState 初值零（flow_save 零漂移复读）"
    );
    register_console_commands(&mut core);
    let names: Vec<&str> = SM_CONSOLE_COMMANDS.iter().map(|r| r.name).collect();
    let mut lit: Vec<&str> = names.clone();
    lit.push("NoSuchSmCmd");
    lit.push("=");
    literals(&mut core, &lit);
    // 全 11 名逐一经 Cheat native 命中（分发面＝名集合命中；回调不执行＝沿留）。
    for idx in 0..11 {
        cheat_native(&mut core, idx);
    }
    assert_eq!(
        cheat_counts(&core),
        (11, 0),
        "11 名全命中（注册站恰 11＝增补⑱①）"
    );
    // `"="` 复用上一条（E-0328 既有形；本窗复读零漂移）——上一条＝表末名
    // SM3DVolumeScale（在集合内→命中）。
    cheat_native(&mut core, 12);
    assert_eq!(
        cheat_counts(&core),
        (12, 0),
        "\"=\" 复用上一条（SM3DVolumeScale，在集合内→命中）"
    );
    assert_eq!(
        core.misc_ui_flow().cheat.last.as_deref(),
        Some("SM3DVolumeScale"),
        "上一条＝SM3DVolumeScale（\"=\" 不更新 last）"
    );
    // 未知名未命中（此后上一条＝NoSuchSmCmd；"=" 若再复用将未命中＝引擎形）。
    cheat_native(&mut core, 11);
    assert_eq!(cheat_counts(&core), (12, 1), "未知名未命中");
    // `"="` 而无上一条（CheatState 直驱；E-0328 登记未决面不计）。
    let mut fresh = TickExecCore::new();
    assert_eq!(
        fresh.misc_ui_flow_mut().cheat.cheat("=", |_| false),
        None,
        "\"=\" 无上一条返 None"
    );
}

/// 注销面：11 名同序移除后全数未命中；再注册恢复命中（重建/拆除两体对称承载；
/// 原语自身定谳＝增补⑲①：未注册注销＝零命中零操作静默返幂等、注销匹配键＝回调
/// 指针——产品名集合承载对同回调双名不可区分＝差异面如实保留）。
#[test]
fn unregister_face_removes_eleven_names_in_order() {
    let mut core = TickExecCore::new();
    let names: Vec<&str> = SM_CONSOLE_COMMANDS.iter().map(|r| r.name).collect();
    literals(&mut core, &names);
    register_console_commands(&mut core);
    unregister_console_commands(&mut core);
    for idx in 0..11 {
        cheat_native(&mut core, idx);
    }
    assert_eq!(
        cheat_counts(&core),
        (0, 11),
        "注销后 11 名全未命中（拆除体 FUN_6f33d380 面＝增补⑱①）"
    );
    // 再注册恢复（重建体 FUN_6f339df0 面可重复承载）。
    register_console_commands(&mut core);
    cheat_native(&mut core, 0);
    assert_eq!(cheat_counts(&core), (1, 11), "再注册后 SMReload 复命中");
}

/// 重复注册／未注册注销幂等面（增补⑲① 定谳的产品承载断言＝AUDIO-W10 可写刀①
/// 同名重复向量对账收口；注记面＝`register_console_commands`/
/// `unregister_console_commands` doc「产品名集合重复注入＝幂等等价面」「未注册名
/// 注销＝零命中零操作静默返（幂等）」的机械钉死）。引擎差异面不入集合层＝如实
/// 保留（增补⑲①：同键 GetOrAdd 全域覆写／注销匹配键＝回调指针／同回调双名一次
/// 全摘；消费窗按需升级＝宿主耦合 E-0328/U-M4 未到位前不造）。
#[test]
fn duplicate_register_and_unregistered_unregister_are_idempotent_amendment19() {
    let mut core = TickExecCore::new();
    let names: Vec<&str> = SM_CONSOLE_COMMANDS.iter().map(|r| r.name).collect();
    literals(&mut core, &names);
    // 空集合注销＝零命中零操作静默返（增补⑲① 未注册注销定谳的产品承载面）。
    unregister_console_commands(&mut core);
    // 重复注册（同键 GetOrAdd 覆写的集合层幂等等价面）：11 名仍恰各命中一次。
    register_console_commands(&mut core);
    register_console_commands(&mut core);
    for idx in 0..11 {
        cheat_native(&mut core, idx);
    }
    assert_eq!(
        cheat_counts(&core),
        (11, 0),
        "重复注册后 11 名恰各命中一次（增补⑲① 同名重复＝GetOrAdd 覆写的产品等价面＝注入幂等）"
    );
    // 重复注销（拆除体重复调用形）：集合移除幂等，全数未命中。
    unregister_console_commands(&mut core);
    unregister_console_commands(&mut core);
    for idx in 0..11 {
        cheat_native(&mut core, idx);
    }
    assert_eq!(
        cheat_counts(&core),
        (11, 11),
        "重复注销后 11 名全未命中（增补⑲① 未注册注销＝静默返幂等的产品承载面）"
    );
}
