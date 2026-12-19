//! 控制组键派发模型核验（可写刀⑦消费——E-0328 增补五十三定谳①／①-b／
//! ①-d／①-e；BATTLE-CTRLGROUP-W2 R580，2026-12-20）＋组唤回契约常量与
//! 谓词面核验（可写刀⑧消费——E-0328 增补五十四定谳①·ev42 gates 钉值
//! 同源·R582 续棒）。
//!
//! 证据契约（在库，零新取证——纯消费）：`docs/evidence/e0328.md` 增补
//! 五十三＋battle 台账 R578 节＋探针摘要
//! `evidence/summaries/e0328-cinegate-ev41.txt`（sha256
//! `0438e56820b86f5e0e4b15b1d1bfc7ed300025331580c4cafd35908fac7fc3d3`·
//! 8156B 纯 LF——**git show HEAD blob 权威面读**，skip-worktree 盲区沿守）。
//! 模型来源＝探针 `evidence/parsers/probe_e0328_cinegate_ev41.py`
//! （E1i/E1l 钉值 P 表同源字节·sha256 5eca9e8c291ab11ef340ed8d90f5b7c2a
//! 9876adf966b8c1f80204edfaa208a8b 86189B）；伪码 dump
//! `evidence/parsers/_dump/e0260/0x6f376360.c`（双击支两形机读）。
//!
//! 产品承载＝`game_input/ctrlgroup.rs`（键码→支路纯函数 `route_ctrl_key`
//! ＋跳表/字节表逐项转录＋控制组写入契约常量面＋组唤回双击账两支）。
//!
//! 验收向量（任务书口径）：摘要「E1 派发全表」行＋探针 E1i/E1l 钉值——
//! 全键域向量（含边界 0x2f/0x30/0x39/0x3a、0x112/0x113、k−2=0x37 上界
//! 与越界）与常量面。
//!
//! 显式边界（沿留不猜·E-0328 可写刀⑦边界明列）：不接线事件管线／不实现
//! 选集容器（CUnitSet 清空/加入循环＝selection 域 GroupStore 承载·原体
//! 组链变更段未逐句）；键态段 S4／4×4 表热键回落支 S5／组唤回体逐支／
//! FUN_6f0576f0 参数业务名＝后续域窗沿留（组唤回静态面 R579 取证已闭·
//! 落码消费归可写刀⑧）；命中支相机跟随副作用
//! （FUN_6f34dae0）沿留——本套件只核支路归属＋常量＋字段更新规则。
//! `--nocapture` 输出 `CTRLKEY` 行。

#![allow(dead_code)]

mod common;

use std::path::Path;

use common::sha256;
use war3::game_input::ctrlgroup::{
    keep_single_gate, recall_flag_f4, recall_flag_f5, recall_scan_arm, recall_wire_send_on_no_fail,
    route_ctrl_key, snapshot_slot, write_slot, CtrlGroupDblClickState, CtrlKeyRoute,
    KeepSingleGateReadings, RecallScanArm, RecallScanGateReadings, RecallScanPre, ARM_GROUPS,
    BYTE_TABLE, BYTE_TABLE_ADDR, BYTE_TABLE_INDEX_MAX, DEFAULT_ARM, DEFAULT_TABLE_VALUE,
    DEFAULT_TAIL, DISPATCH_MOVCVT_SITES, DISPATCH_SITES, DOUBLE_CLICK_HIT_RESET,
    DOUBLE_CLICK_WINDOW, DOUBLE_CLICK_WINDOW_ADDR, FN_CSELECT_EVENT_HANDLER, FN_GROUP_RECALL,
    FN_GROUP_SNAPSHOT, FN_GROUP_WRITE, GROUP_CAP, GROUP_SLOT_STRIDE, GROUP_SNAPSHOT_REGION_OFF,
    GROUP_WRITE_DOMAIN, GROUP_WRITE_REGION_OFF, JUMP_TABLE, JUMP_TABLE_ADDR, KEY_STATE_DIRECT_MAX,
    KEY_STATE_DIRECT_MIN, KEY_STATE_ENTRY, PREV_GROUP_OFF, PREV_TIME_OFF, RECALL_AGENT_PTR_TAG,
    RECALL_AGENT_PTR_TD, RECALL_APPLY120_CALL_SITE, RECALL_BUDGET_SITE, RECALL_GROUP_JA_SITE,
    RECALL_GROUP_JA_TARGET, RECALL_KEY_CALLERS, RECALL_Q0_CALL_SITE, RECALL_REALIZE_CALL_SITE,
    RECALL_REFRESH_CALL_SITE, RECALL_SLOT101_SITE, RECALL_SNAP34_CALL_SITE,
    RECALL_SNAP3C00_CALL_SITE, RECALL_WIRE_CALL_SITE,
};
use war3::game_input::selection::{
    recall, RecallGateReadings, SelectionMember, SelectionSet, SelectionSnapshot,
    FN_GROUP_DEFINE_UI, FN_GROUP_RECALL_UI, GROUP_INDEX_MAX, SEL_BUDGET,
};

// ===== 探针 P 表同源钉值（evidence/parsers/probe_e0328_cinegate_ev41.py E1i/E1l） =====

/// 摘要身份钉（增补五十三登记值；LF 归一 sha256）。
const EVIDENCE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../evidence");
const SUMMARY: &str = "summaries/e0328-cinegate-ev41.txt";
const SUMMARY_SHA256: &str = "0438e56820b86f5e0e4b15b1d1bfc7ed300025331580c4cafd35908fac7fc3d3";
/// 探针身份钉（增补五十三登记值·86189B 纯 LF；`dispatch_ins` 数组原文
/// 承载档——真实对拍源）。
const PROBE: &str = "parsers/probe_e0328_cinegate_ev41.py";
const PROBE_SHA256: &str = "5eca9e8c291ab11ef340ed8d90f5b7c2a9876adf966b8c1f80204edfaa208a8b";

/// E1i 跳表 12 项（P 表 `jump_table`）。
const PIN_JUMP_TABLE: [u32; 12] = [
    0x6f37693f, 0x6f376410, 0x6f376419, 0x6f376422, 0x6f37642b, 0x6f376434, 0x6f37643d, 0x6f376446,
    0x6f37644f, 0x6f376458, 0x6f376461, 0x6f3769b5,
];
/// E1i 字节表 56 项（P 表 `byte_table`）。
const PIN_BYTE_TABLE: [u8; 56] = [
    0, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11,
    11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 11, 1, 2,
    3, 4, 5, 6, 7, 8, 9, 10,
];
/// E1i 十臂组号（P 表 `arms`·跳表项 1..10 顺序）。
const PIN_ARM_GROUPS: [u8; 10] = [9, 0, 1, 2, 3, 4, 5, 6, 7, 8];
/// E1i `dispatch_ins` 六条渲染（三指令站＋movzx＋jmp＋首臂 mov）。
const PIN_DISPATCH_INS: [&str; 6] = [
    "sub ecx, 2",
    "cmp ecx, 0x37",
    "ja 0x6f3769b8",
    "movzx eax, byte ptr [ecx + 0x6f376c20]",
    "jmp dword ptr [eax*4 + 0x6f376bf0]",
    "mov dword ptr [ebp - 0x10], 9",
];
/// E1i `jt_ends`：跳表项 0/11 目标。
const PIN_JT_ENDS: [u32; 2] = [0x6f37693f, 0x6f3769b5];
/// E1i `keymap`：键→[字节表值, 跳表目标]。
const PIN_KEYMAP: [(u32, u8, u32); 10] = [
    (0x30, 1, 0x6f376410),
    (0x31, 2, 0x6f376419),
    (0x32, 3, 0x6f376422),
    (0x33, 4, 0x6f37642b),
    (0x34, 5, 0x6f376434),
    (0x35, 6, 0x6f37643d),
    (0x36, 7, 0x6f376446),
    (0x37, 8, 0x6f37644f),
    (0x38, 9, 0x6f376458),
    (0x39, 10, 0x6f376461),
];
/// E1l `consts.fp`：[0x6f950d88] LE 字节序 hex＋f32 值。
const PIN_FP_LE_HEX: &str = "0000003f";
/// E1l `consts.cgamestate_sites`（体内 CGameState 全局引用站·审计面）。
const PIN_CGAMESTATE_SITES: [u32; 1] = [0x6f376475];

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256_lf(b: &[u8]) -> String {
    let mut lf = b.to_vec();
    lf.retain(|&c| c != b'\r');
    hex(&sha256(&lf))
}

fn read_evidence(rel: &str) -> Vec<u8> {
    let p = Path::new(EVIDENCE).join(rel);
    std::fs::read(&p)
        .unwrap_or_else(|e| panic!("证据件缺失（语料门不静默绿）：{} — {}", p.display(), e))
}

fn summary_text() -> String {
    String::from_utf8(read_evidence(SUMMARY)).expect("摘要 UTF-8")
}

// ===== E1i 派发全表（摘要行复读＋表转录对拍） =====

#[test]
fn e1i_summary_identity_and_dispatch_line() {
    // 摘要身份钉（增补五十三登记值）。
    let blob = read_evidence(SUMMARY);
    assert_eq!(sha256_lf(&blob), SUMMARY_SHA256, "摘要身份钉 {SUMMARY}");
    let text = summary_text();
    // 「E1 派发全表」行复读：跳表 12 项＋直方图＋数字键映射（逐 token；
    // 摘要行映射列举在档至 0x32 后以…续——全 10 键映射走 PIN_KEYMAP 对拍）。
    let line = text
        .lines()
        .find(|l| l.contains("E1 派发全表"))
        .expect("摘要含 E1 派发全表行");
    assert!(
        line.contains("0x6f37693f"),
        "键态支 token 在摘要行（跳表项 0 值）"
    );
    assert!(
        line.contains("0x6f3769b5"),
        "default 臂 token 在摘要行（跳表项 11 值）"
    );
    for want in ["0x30('0')→9", "0x31('1')→0", "0x32('2')→1"] {
        assert!(line.contains(want), "摘要行数字键映射 token {want}");
    }
    let hist = "[[0, 1], [1, 1], [2, 1], [3, 1], [4, 1], [5, 1], [6, 1], [7, 1], [8, 1], [9, 1], [10, 1], [11, 45]]";
    assert!(line.contains(hist), "摘要行字节表直方图 token（56 项）");
    let jt = "['0x6f37693f', '0x6f376410', '0x6f376419', '0x6f376422', '0x6f37642b', '0x6f376434', '0x6f37643d', '0x6f376446', '0x6f37644f', '0x6f376458', '0x6f376461', '0x6f3769b5']";
    assert!(
        line.contains(jt),
        "摘要行跳表 12 项 token（P 表 jump_table 同源）"
    );
    // CTRLKEY 标记行（--nocapture 账目）。
    println!("CTRLKEY E1i 摘要身份钉＋派发全表行复读 PASS（{SUMMARY}）");
}

#[test]
fn e1i_tables_transcribed_match_pins() {
    // 跳表 12 项逐项＋字节表 56 项逐项（P 表同源字节）。
    assert_eq!(JUMP_TABLE, PIN_JUMP_TABLE, "E1i jump_table 12 项逐项");
    assert_eq!(BYTE_TABLE, PIN_BYTE_TABLE, "E1i byte_table 56 项逐项");
    // 跳表项 0/11 目标（jt_ends）。
    assert_eq!(JUMP_TABLE[0], PIN_JT_ENDS[0], "跳表项 0=键态支 0x6f37693f");
    assert_eq!(
        JUMP_TABLE[11], PIN_JT_ENDS[1],
        "跳表项 11=default 臂 0x6f3769b5"
    );
    assert_eq!(KEY_STATE_ENTRY, PIN_JT_ENDS[0]);
    assert_eq!(DEFAULT_ARM, PIN_JT_ENDS[1]);
    // 表基址锚。
    assert_eq!(JUMP_TABLE_ADDR, 0x6f376bf0);
    assert_eq!(BYTE_TABLE_ADDR, 0x6f376c20);
    // 十臂组号表（E1i arms 机读序）。
    assert_eq!(
        ARM_GROUPS, PIN_ARM_GROUPS,
        "E1i arms 0x30('0')→9..0x39('9')→8"
    );
    // 键→[表值,跳表目标]（keymap 全 10 键逐项）。
    for (key, bt, jt) in PIN_KEYMAP {
        let idx = (key - 2) as usize;
        assert_eq!(
            BYTE_TABLE[idx], bt,
            "k={key:#x} 字节表[{idx}]={bt}（E1i keymap）"
        );
        assert_eq!(
            JUMP_TABLE[bt as usize], jt,
            "k={key:#x} 跳表项 {bt}→{jt:#x}"
        );
        assert_eq!(
            route_ctrl_key(key),
            CtrlKeyRoute::Digit {
                group: PIN_ARM_GROUPS[(bt - 1) as usize]
            },
            "k={key:#x} 派发臂组号（E1i arms）"
        );
    }
    println!("CTRLKEY E1i 表转录对拍 PASS（跳表 12＋字节表 56＋arms 10＋keymap 10）");
}

#[test]
fn e1i_dispatch_ins_and_anchors() {
    // 派发站锚（E1i dispatch_ins 站址序）。
    assert_eq!(
        DISPATCH_SITES,
        [0x6f3763f6, 0x6f3763f9, 0x6f3763fc],
        "三指令站 sub/cmp/ja"
    );
    assert_eq!(
        DISPATCH_MOVCVT_SITES,
        [0x6f376402, 0x6f376409],
        "movzx/jmp 站"
    );
    // 默认尾＝ja 目标（PIN_DISPATCH_INS[2] 渲染串 token）。
    assert_eq!(DEFAULT_TAIL, 0x6f3769b8);
    // 六条渲染串逐条＝探针文件 P["dispatch_ins"] 数组原文 token 复读
    // （探针 sha256 门防漂移——真实对拍，非套件自洽空转）。
    let probe = read_evidence(PROBE);
    assert_eq!(sha256_lf(&probe), PROBE_SHA256, "探针身份钉 {PROBE}");
    let probe_text = String::from_utf8(probe).expect("探针 UTF-8");
    for ins in PIN_DISPATCH_INS {
        assert!(
            probe_text.contains(ins),
            "E1i dispatch_ins 渲染 {ins} 在探针 P 表原文"
        );
    }
    // 本体/原语地址锚（定谳①/①-d）。
    assert_eq!(
        FN_CSELECT_EVENT_HANDLER, 0x6f376360,
        "CSelectMode 0x40060064 事件总处理体"
    );
    assert_eq!(
        FN_GROUP_DEFINE_UI, 0x6f376360,
        "selection 域单一源 join（R578 精化前旧名）"
    );
    assert_eq!(
        FN_GROUP_RECALL, FN_GROUP_RECALL_UI,
        "组唤回 UI 写方单一源 join"
    );
    assert_eq!(FN_GROUP_RECALL, 0x6f379b40);
    assert_eq!(FN_GROUP_WRITE, 0x6f2753f0, "控制组写入原语 83B/38 ret 8");
    assert_eq!(FN_GROUP_SNAPSHOT, 0x6f272320, "控制组快照原语 32B/12 ret 8");
    // CGameState 全局体内引用站（E1l consts.cgamestate_sites）。
    assert_eq!(PIN_CGAMESTATE_SITES, [0x6f376475]);
    println!("CTRLKEY E1i 派发站＋锚 PASS");
}

// ===== 全键域向量（含任务书明列边界） =====

#[test]
fn full_key_domain_scan() {
    // 任务书边界向量逐点。
    let cases: [(u32, CtrlKeyRoute); 14] = [
        (0, CtrlKeyRoute::Default),               // k−2 下溢 → ja default 尾
        (1, CtrlKeyRoute::Default),               // k−2 下溢 → ja default 尾
        (2, CtrlKeyRoute::KeyState),              // 表值 0 → 跳表项 0 键态支
        (3, CtrlKeyRoute::Default),               // 表值 11 → default 臂（带内首键）
        (0x2e, CtrlKeyRoute::Default),            // 表值 11（0x2f 前一键）
        (0x2f, CtrlKeyRoute::Default),            // 表值 11（表门带内末键·任务书边界）
        (0x30, CtrlKeyRoute::Digit { group: 9 }), // 0x30('0')→9（任务书边界）
        (0x31, CtrlKeyRoute::Digit { group: 0 }),
        (0x32, CtrlKeyRoute::Digit { group: 1 }),
        (0x38, CtrlKeyRoute::Digit { group: 7 }),
        (0x39, CtrlKeyRoute::Digit { group: 8 }), // 0x39('9')→8·k−2=0x37 上界（任务书边界）
        (0x3a, CtrlKeyRoute::Default),            // k−2=0x38>0x37 越界（任务书边界）
        (0x112, CtrlKeyRoute::KeyState),          // 顶层直落键态段
        (0x113, CtrlKeyRoute::KeyState),          // 顶层直落键态段
    ];
    for (k, want) in cases {
        assert_eq!(route_ctrl_key(k), want, "任务书边界 k={k:#x}");
    }
    assert_eq!(
        route_ctrl_key(0x114),
        CtrlKeyRoute::Default,
        "k>0x113 顶层 ja"
    );
    assert_eq!(
        route_ctrl_key(0x111),
        CtrlKeyRoute::Default,
        "0x111 表门外（0x112 前一键）"
    );
    // 门值常量自洽。
    assert_eq!(KEY_STATE_DIRECT_MIN, 0x112);
    assert_eq!(KEY_STATE_DIRECT_MAX, 0x113);
    assert_eq!(BYTE_TABLE_INDEX_MAX, 0x37);
    assert_eq!(DEFAULT_TABLE_VALUE, 11);
    assert_eq!(BYTE_TABLE.len(), 56, "表长 0x38=56（k−2≤0x37 全域覆盖）");
    println!("CTRLKEY 全键域边界向量 PASS（14 点＋2 邻域）");
}

#[test]
fn full_domain_census() {
    // k∈[0, 0x200] 全域分类普查：支路总数与集合构成。
    let mut key_state: Vec<u32> = Vec::new();
    let mut digits: Vec<(u32, u8)> = Vec::new();
    let mut defaults = 0u32;
    for k in 0..0x200u32 {
        match route_ctrl_key(k) {
            CtrlKeyRoute::KeyState => key_state.push(k),
            CtrlKeyRoute::Digit { group } => digits.push((k, group)),
            CtrlKeyRoute::Default => defaults += 1,
        }
    }
    // 键态支恰 3 键（2·0x112·0x113）。
    assert_eq!(key_state, vec![2, 0x112, 0x113], "键态支恰 3 键");
    // 数字键恰 10 键（0x30..0x39），键/组号对按 ARM_GROUPS 位序直核
    // （0x30→9·0x31→0·…·0x39→8），组号 0..9 双射互异。
    assert_eq!(digits.len(), 10, "数字键恰 10 键");
    let mut seen: Vec<u8> = Vec::new();
    for (i, g) in ARM_GROUPS.iter().enumerate() {
        assert_eq!(digits[i], (0x30 + i as u32, *g), "位次 {i} 键/组号对");
        assert!(!seen.contains(g), "组号 {g} 双射不重");
        seen.push(*g);
    }
    // default 占其余 0x200−13 键。
    assert_eq!(defaults, 0x200 - 13, "default 键数=全域−键态 3−数字 10");
    println!("CTRLKEY 全域普查 PASS（[0,0x200)：键态 3·数字 10·default {defaults}）");
}

// ===== 常量面（定谳①-d 写入契约） =====

#[test]
fn write_contract_constants() {
    // 组号域/每组上限/stride/两区偏移。
    assert_eq!(GROUP_WRITE_DOMAIN, 0xa, "n≥0xa 退出＝组号域 0..9");
    assert_eq!(GROUP_CAP, 0xc, "环 i<min(count,0xc)＝每组上限 12 单位");
    assert_eq!(GROUP_SLOT_STRIDE, 0x14, "槽 stride 20B=(n×5)×4");
    assert_eq!(GROUP_SNAPSHOT_REGION_OFF, 0x14, "快照读区 (n×5+5)×4 基");
    assert_eq!(GROUP_WRITE_REGION_OFF, 0xdc, "写入区 (n×5+0x37)×4 基");
    assert_eq!(
        GROUP_WRITE_REGION_OFF - GROUP_SNAPSHOT_REGION_OFF,
        0xc8,
        "两区恰差十组 0xC8"
    );
    // 双击阈值位型（E1l consts.fp：LE hex 0000003f＝0.5f）。
    assert_eq!(DOUBLE_CLICK_WINDOW, 0.5f32);
    assert_eq!(
        DOUBLE_CLICK_WINDOW.to_bits(),
        0x3f00_0000,
        "位型 0x3f000000"
    );
    let le = DOUBLE_CLICK_WINDOW.to_le_bytes();
    assert_eq!(
        hex(&le),
        PIN_FP_LE_HEX,
        "LE 字节序 0000003f（E1l consts.fp）"
    );
    assert_eq!(DOUBLE_CLICK_WINDOW_ADDR, 0x6f950d88, "阈值常量槽");
    // 字段偏移/复位值。
    assert_eq!(PREV_GROUP_OFF, 0xc, "[this+0xc] 上次组号");
    assert_eq!(PREV_TIME_OFF, 0x10, "[this+0x10] 上次时刻");
    assert_eq!(DOUBLE_CLICK_HIT_RESET, -1, "命中复位 −1（伪码 0xffffffff）");
    println!("CTRLKEY 写入契约常量面 PASS");
}

#[test]
fn slot_arithmetic_full_table() {
    // n=0..9 全表：快照槽/写入槽（原体 (n×5+K)×4 形态·机械算术对拍）。
    let container: u32 = 0x1000_0000;
    for n in 0..GROUP_WRITE_DOMAIN {
        // 原体公式形态（证据逐句）：this+(n×5+K)×4。
        let snap_expect = container + (n as u32 * 5 + 5) * 4;
        let write_expect = container + (n as u32 * 5 + 0x37) * 4;
        assert_eq!(
            snapshot_slot(container, n),
            Some(snap_expect),
            "快照槽 n={n}（(n×5+5)×4）"
        );
        assert_eq!(
            write_slot(container, n),
            Some(write_expect),
            "写入槽 n={n}（(n×5+0x37)×4）"
        );
        // 加法基等价形（base+n×20）——两形态机械同值对拍。
        assert_eq!(
            snap_expect,
            container + GROUP_SNAPSHOT_REGION_OFF + GROUP_SLOT_STRIDE * n as u32,
            "快照槽 n={n} 等价形"
        );
        assert_eq!(
            write_expect,
            container + GROUP_WRITE_REGION_OFF + GROUP_SLOT_STRIDE * n as u32,
            "写入槽 n={n} 等价形"
        );
    }
    // n=0xa 域外＝引擎退出支。
    assert_eq!(snapshot_slot(container, GROUP_WRITE_DOMAIN), None);
    assert_eq!(write_slot(container, GROUP_WRITE_DOMAIN), None);
    // 两区同槽差 0xC8（十组）逐槽。
    for n in 0..GROUP_WRITE_DOMAIN {
        let d = write_slot(container, n).unwrap() - snapshot_slot(container, n).unwrap();
        assert_eq!(d, 0xc8, "n={n} 两区槽差 0xC8");
    }
    println!("CTRLKEY 槽址算术全表 PASS（n=0..9×2 区＋域外拒绝）");
}

// ===== 双击账两支（定谳①-e S3·伪码 dump 机读） =====

#[test]
fn double_click_branches() {
    let mut st = CtrlGroupDblClickState::default();
    // 未命中（首按）：记账。
    assert!(!st.note(3, 100.0), "首按不命中");
    assert_eq!(st.prev_group, 3);
    assert_eq!(st.prev_time, 100.0);
    // 命中：同组 ∧ t<prev+0.5 → 复位 −1（严格不等：恰窗沿不命中）。
    assert!(st.note(3, 100.499), "窗内同组命中");
    assert_eq!(st.prev_group, DOUBLE_CLICK_HIT_RESET, "命中复位 −1");
    // 复位后再按=记新账（−1≠组号）。
    assert!(!st.note(3, 100.6));
    assert_eq!(st.prev_group, 3);
    assert_eq!(st.prev_time, 100.6);
    // 恰窗沿不命中（伪码 t < prev+0.5 严格）。
    assert!(!st.note(3, 101.1));
    assert_eq!(st.prev_group, 3);
    assert_eq!(st.prev_time, 101.1);
    // 异组不命中（同窗内）。
    st.prev_time = 200.0;
    assert!(!st.note(5, 200.3));
    assert_eq!(st.prev_group, 5, "异组记新账");
    // 大时刻向量（GetTickCount×0.001f 典型值域；f32 运算与引擎同型硬件）。
    let t: f32 = 100000.0;
    let mut s2 = CtrlGroupDblClickState {
        prev_group: 7,
        prev_time: t,
    };
    assert!(s2.note(7, t + 0.25), "大时刻窗内命中（差值远超 f32 精度）");
    assert_eq!(s2.prev_group, -1);
    println!("CTRLKEY 双击账两支 PASS（记账/命中复位/复位后再按/窗沿/异组）");
}

#[test]
fn double_click_field_offsets_match_evidence() {
    // 字段偏移与伪码 dump 语句形态对拍（0x6f376360.c 机读·复位语句在
    // 主单位双 if 门花括号外＝复位不依赖主单位门）：
    // *(undefined4 *)(in_ECX + 0xc) = 0xffffffff 命中复位／
    // *(int *)(in_ECX + 0xc) = iVar4·*(undefined1 **)(in_ECX + 0x10) = t 未命中。
    assert_eq!(PREV_GROUP_OFF, 0xc);
    assert_eq!(PREV_TIME_OFF, 0x10);
    // 0.5f 常量槽址＋位型（E1l consts.fp）。
    assert_eq!(DOUBLE_CLICK_WINDOW_ADDR, 0x6f950d88);
    assert_eq!(DOUBLE_CLICK_WINDOW.to_le_bytes(), [0x00, 0x00, 0x00, 0x3f]);
    // 复位值位型（i32 −1＝dword 0xffffffff）。
    assert_eq!(DOUBLE_CLICK_HIT_RESET.to_le_bytes(), [0xff; 4]);
    println!("CTRLKEY 双击字段偏移/位型 PASS");
}

// ===== E2 组唤回契约常量与谓词面（可写刀⑧·增补五十四定谳①·ev42 同源） =====

/// ev42 摘要身份钉（增补五十四登记值·7853B 纯 LF）。
const SUMMARY_EV42: &str = "summaries/e0328-cinegate-ev42.txt";
const SUMMARY_EV42_SHA256: &str =
    "6285b38862e89e32cd1780af54ff30e616c270191fa50e8860af6788bb095403";
/// ev42 探针身份钉（增补五十四登记值·66032B 纯 LF·gates 钉值承载档）。
const PROBE_EV42: &str = "parsers/probe_e0328_cinegate_ev42.py";
const PROBE_EV42_SHA256: &str = "9dbe7988ad9069d93658cbc7061ea4452baf2c7eee252dbccb582cb5a19e9b80";
/// ev42 `gates` 站点钉值（P 表同源·11 项）。
const PIN_GATES: [(&str, u32); 11] = [
    ("group_ja_site", 0x6f379ba3),
    ("group_ja_target", 0x6f379b7e),
    ("budget_site", 0x6f379beb),
    ("q0_call", 0x6f379bdf),
    ("snap34_call", 0x6f379c14),
    ("apply120_call", 0x6f379e85),
    ("snap3c00_call", 0x6f379eca),
    ("wire_call", 0x6f37a051),
    ("realize_call", 0x6f37a05e),
    ("refresh_call", 0x6f37a065),
    ("slot101_call", 0x6f37a02e),
];
/// ev42 三数组释放 tag 槽与 TD 串。
const PIN_TAG: u32 = 0x6fb82838;
const PIN_TAG_TD: &str = ".?AV?$CAgentPtr@VCUnit@@@@";
/// ev42 `key_callers` 六项（探针 JSON 原文 token 对拍形）。
const PIN_KEY_CALLERS: [(&str, u32); 6] = [
    ("0x6f1ccf30", 51),
    ("0x6f24a530", 33),
    ("0x6f272380", 45),
    ("0x6f30e9a0", 124),
    ("0x6f34f3a0", 479),
    ("0x6f3a7730", 20),
];

#[test]
fn e2_identity_and_summary_line() {
    // ev42 摘要/探针身份钉。
    let blob = read_evidence(SUMMARY_EV42);
    assert_eq!(sha256_lf(&blob), SUMMARY_EV42_SHA256, "ev42 摘要身份钉");
    let probe = read_evidence(PROBE_EV42);
    assert_eq!(sha256_lf(&probe), PROBE_EV42_SHA256, "ev42 探针身份钉");
    // 摘要「E1 主面①」行 token 复读（组号域/预算/专用原语/位面）。
    let text = String::from_utf8(blob).expect("摘要 UTF-8");
    let line = text
        .lines()
        .find(|l| l.starts_with("E1 主面①"))
        .expect("ev42 摘要含 E1 主面①行");
    for want in [
        "组唤回 SelectControlGroup UI 写方 own-body 543 条全 SEQ",
        "组号 unsigned ja >10 拒＝0..10 十一组",
        "与写入支 0..9 恰差一",
        "预算＝q(0) 真→12−FUN_6f272610(sel)：12",
        "FUN_6f272340(sel, 组号, &snap)＝组内 TRef 数组取",
        "f4=[u+0x5c]>>4&1",
        "f5=[u+0x60]>>5&1",
    ] {
        assert!(line.contains(want), "ev42 摘要 E1 行 token {want}");
    }
    println!("CTRLKEY E2 ev42 身份钉＋E1 行复读 PASS");
}

#[test]
fn e2_gates_pins_and_callers() {
    // gates 站点 11 项逐项（P 表同源）。
    assert_eq!(RECALL_GROUP_JA_SITE, PIN_GATES[0].1, "group_ja_site");
    assert_eq!(RECALL_GROUP_JA_TARGET, PIN_GATES[1].1, "group_ja_target");
    assert_eq!(RECALL_BUDGET_SITE, PIN_GATES[2].1, "budget_site");
    assert_eq!(RECALL_Q0_CALL_SITE, PIN_GATES[3].1, "q0_call");
    assert_eq!(RECALL_SNAP34_CALL_SITE, PIN_GATES[4].1, "snap34_call");
    assert_eq!(RECALL_APPLY120_CALL_SITE, PIN_GATES[5].1, "apply120_call");
    assert_eq!(RECALL_SNAP3C00_CALL_SITE, PIN_GATES[6].1, "snap3c00_call");
    assert_eq!(RECALL_WIRE_CALL_SITE, PIN_GATES[7].1, "wire_call");
    assert_eq!(RECALL_REALIZE_CALL_SITE, PIN_GATES[8].1, "realize_call");
    assert_eq!(RECALL_REFRESH_CALL_SITE, PIN_GATES[9].1, "refresh_call");
    assert_eq!(RECALL_SLOT101_SITE, PIN_GATES[10].1, "slot101_call");
    // 模块常量与 PIN 键名序一致（防错位）。
    assert_eq!(PIN_GATES[0].0, "group_ja_site");
    assert_eq!(PIN_GATES[10].0, "slot101_call");
    // tag 槽＋TD 串。
    assert_eq!(RECALL_AGENT_PTR_TAG, PIN_TAG);
    assert_eq!(RECALL_AGENT_PTR_TD, PIN_TAG_TD);
    // key_callers 六项（模块常量＝探针 JSON 原文 token 逐项）。
    assert_eq!(
        RECALL_KEY_CALLERS, PIN_KEY_CALLERS,
        "key_callers 全镜像计数"
    );
    let probe_text = String::from_utf8(read_evidence(PROBE_EV42)).expect("探针 UTF-8");
    for (addr, n) in PIN_KEY_CALLERS {
        let token = format!("\"{addr}\":{n}");
        assert!(
            probe_text.contains(&token),
            "探针 key_callers token {token}"
        );
    }
    // 组号门渲染串（gates.group_ja）在探针原文。
    assert!(probe_text.contains("ja 0x6f379b7e"), "gates.group_ja 渲染");
    // 伪码 dump 在档（谓词面机读承载）。
    let dump = read_evidence("parsers/_dump/e0260/0x6f379b40.c");
    let dump_text = String::from_utf8_lossy(&dump);
    for want in [
        "0x2b61676c",                    // 'lga+' tag 门
        "piVar9[0x17] >> 4 & 1",         // f4 提取
        "uVar8 >> 5 & 1",                // f5 提取
        "+ 0x194))(1,1,0,0,0xffffffff)", // slot101 总装虚调形
    ] {
        assert!(dump_text.contains(want), "组唤回伪码 dump token {want}");
    }
    println!("CTRLKEY E2 gates 钉值＋key_callers＋伪码 dump token PASS");
}

#[test]
fn e2_budget_formula_and_domain_off_by_one() {
    // 预算公式指令渲染（ev42 gates.budget_true/else·探针原文 token）。
    let probe_text = String::from_utf8(read_evidence(PROBE_EV42)).expect("探针 UTF-8");
    for want in [
        "\"mov eax, 0xc\"",
        "\"sub eax, esi\"",
        "\"mov dword ptr [ebp - 0x1c], 0xc\"",
    ] {
        assert!(probe_text.contains(want), "ev42 预算指令 token {want}");
    }
    // 组号域差一：写入支 0..9（GROUP_WRITE_DOMAIN=0xa 拒）vs 唤回域
    // 0..10（GROUP_INDEX_MAX=10）＝恰差一组。
    assert_eq!(GROUP_WRITE_DOMAIN, 0xa);
    assert_eq!(GROUP_INDEX_MAX, 10);
    assert_eq!(
        usize::from(GROUP_INDEX_MAX) + 1 - usize::from(GROUP_WRITE_DOMAIN),
        1,
        "唤回十一组/写入十组恰差一"
    );
    // 预算公式行为对合（selection.recall＝q(0) 真→12−count:12）：
    // 现选 5 单位∧模态门开→7；模态门关→12。
    let members5: Vec<SelectionMember> = (1..=5).map(SelectionMember).collect();
    let snap5 = SelectionSnapshot::from_members(&members5);
    let mut sel5 = SelectionSet::new();
    sel5.apply_with_budget(&snap5, 0, 1, SEL_BUDGET);
    assert_eq!(sel5.count(), 5, "现选 5 单位就位");
    let groups = war3::game_input::selection::GroupStore::new();
    let out_open = recall(
        &groups,
        &mut sel5,
        3,
        &RecallGateReadings {
            ui_active: true,
            replay_active: false,
            modal_gate_open: true,
        },
    )
    .expect("三门过");
    assert_eq!(out_open.budget, SEL_BUDGET - 5, "q(0) 真→12−5=7");
    let out_closed = recall(
        &groups,
        &mut SelectionSet::new(),
        3,
        &RecallGateReadings {
            ui_active: true,
            replay_active: false,
            modal_gate_open: false,
        },
    )
    .expect("三门过");
    assert_eq!(out_closed.budget, SEL_BUDGET, "模态门关→12");
    // 组号域外拒（11>10）。
    let err = recall(
        &groups,
        &mut SelectionSet::new(),
        11,
        &RecallGateReadings {
            ui_active: true,
            replay_active: false,
            modal_gate_open: false,
        },
    )
    .expect_err("组号 11 拒");
    assert!(
        matches!(
            err,
            war3::game_input::selection::RecallReject::GroupIndexOutOfRange(11)
        ),
        "组号>10 拒形"
    );
    // wire 发送条件（失败旗==0）。
    assert!(recall_wire_send_on_no_fail(false));
    assert!(!recall_wire_send_on_no_fail(true));
    // 谓词面引用自检（模块内真值表已覆盖·此处防套件侧 import 失联）。
    let _ = (
        recall_flag_f4(0x10),
        recall_flag_f5(0x20),
        recall_scan_arm(
            &RecallScanPre {
                handle_resolved: true,
                is_live_agile: true,
                obj_active: true,
            },
            &RecallScanGateReadings {
                alive: true,
                sel_bit0_set: false,
                f4: false,
                f5: false,
                owner_match: true,
            },
        ),
        keep_single_gate(&KeepSingleGateReadings {
            collect_count_eq1: true,
            equals_prev_first: true,
            valid: true,
            vt1b0_nonzero: true,
            bit20_clear: true,
            bit5c_bit4_clear: true,
            bit60_bit5_clear: true,
            owner_match: true,
        }),
    );
    println!("CTRLKEY E2 预算公式＋域差一＋域外拒 PASS");
}
