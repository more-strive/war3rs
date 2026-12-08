//! 对局输入与命令链消费验收（E-0335＋INPUT-EV2 增补——INPUT-W 纯消费写码窗
//! 2026-12-06）。
//!
//! 预期值**全自两摘要机械解析**（`evidence/summaries/e0335-input-chain.txt`
//! 54 断言＋`evidence/summaries/e0335b-input-ev2.txt` 58 断言，sha256 身份
//! 钉）与**探针源**（`evidence/parsers/probe_e0335_input_chain.py`／
//! `probe_e0335b_input_ev2.py` 内的机器可读值表——15 项注册 expect 字典、
//! 基类槽族八槽、包装观察者六槽、字节门 b"…" 形），不手抄。行为面测试的
//! 期望产出=契约形状（E-0335/INPUT-EV2 档文转录），不携带实现输出。
//!
//! 分节：S1 摘要身份与解析器自检；S2 路由分档与三级目标（(a)）；S3 世界帧
//! 态机（(b)）；S4 模式族与 0x1a0068（(c)）；S5 能力按钮与派发合同（(d)）；
//! S6 命令分发注册链（(e)）；S7 拾取与光标前置门（(f)）；S8 布局锚字节门；
//! S9 slot10 世界拾取单次分派（E-0313 FHDRV-EV3 §A 窗口＋E-0335 Q3）。

use std::path::Path;

mod common;

use war3::game_input::{
    ability_button, cmd_dispatch, layout_anchors as la, modes, pickup, router_arms as ra,
    selection, worldframe,
};
use war3::glue::mousehit::HitRect;

const SUM_A: &str = "evidence/summaries/e0335-input-chain.txt";
const SUM_B: &str = "evidence/summaries/e0335b-input-ev2.txt";
const PROBE_A: &str = "evidence/parsers/probe_e0335_input_chain.py";
const PROBE_B: &str = "evidence/parsers/probe_e0335b_input_ev2.py";
const SHA_A: &str = "b32e167e604ab27642d647a00ea7ada0a0acc86c647b9e74baffc1c85831eb75";
const SHA_B: &str = "ab72840ce2d3dc30f5b6796c6f4ddc92d80929d21fd20f5e3db6bc94e85cb2ef";

/// slot10 指令窗口原始结果（E-0313 增补 FHDRV-EV2 §3；R171）。
const SUM_C: &str = "evidence/summaries/e0313g-fhdrv-ev2-static.txt";
/// slot10 逐句读法（E-0313 增补 FHDRV-EV3 §1；R174）。
const SUM_D: &str = "evidence/summaries/e0313h-fhdrv-ev3-static.txt";
const SHA_C: &str = "8d44addf14049537fd0cb401661729d4ceb56067f340df82aa868af335717424";
const SHA_D: &str = "558d23f52aeed5e45f81a813c584932628b20b22115f14ad66237583e7610d10";

// ─────────────────────────
// 机械解析器（行定位＋十六进制 token＋探针 b"…" 解码）
// ─────────────────────────

/// 测试用 TRefCnt 台账（INPUT-W2 改锚配套——KeyTable 换持显式回调承载）。
#[derive(Default)]
struct RefTallyB {
    retained: Vec<u32>,
    released: Vec<u32>,
}

impl ability_button::KeyTableRefs for RefTallyB {
    fn retain(&mut self, obj: u32) {
        self.retained.push(obj);
    }
    fn release(&mut self, obj: u32) {
        self.released.push(obj);
    }
}

fn read_repo(p: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../").join(p);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("读 {p} 失败：{e}（仓库根=本套件路径推定）"))
}

fn assert_sha(p: &str, want: &str) {
    use std::fmt::Write as _;
    let bytes = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../").join(p))
        .unwrap_or_else(|e| panic!("读 {p} 失败：{e}"));
    let digest = common::sha256(&bytes);
    let mut h = String::new();
    for b in &digest {
        write!(&mut h, "{b:02x}").unwrap();
    }
    assert_eq!(h, want, "{p} 身份钉");
}

/// 首个含 needle 的行（无则 panic——解析器自检）。
fn line_of<'a>(text: &'a str, needle: &str) -> &'a str {
    text.lines()
        .find(|l| l.contains(needle))
        .unwrap_or_else(|| panic!("摘要行缺失：{needle}"))
}

/// 行内全部 `0x` 十六进制 token（顺序保留）。
fn hexes(line: &str) -> Vec<u32> {
    let mut out = Vec::new();
    let bytes = line.as_bytes();
    let mut i = 0;
    while i + 1 < bytes.len() {
        if bytes[i] == b'0' && (bytes[i + 1] == b'x' || bytes[i + 1] == b'X') {
            let start = i + 2;
            let mut end = start;
            while end < bytes.len() && bytes[end].is_ascii_hexdigit() {
                end += 1;
            }
            if end > start {
                out.push(u32::from_str_radix(&line[start..end], 16).unwrap());
                i = end;
                continue;
            }
        }
        i += 1;
    }
    out
}

fn first_hex(line: &str) -> u32 {
    hexes(line)
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("行无 0x token：{line}"))
}

/// 引号内十六进制串列表（摘要跳表/站清单形：['6f09b545', …]／['0x6f35f000',
/// …]——裸带与 0x 带两形皆收）。
fn quoted_hex_list(line: &str) -> Vec<u32> {
    line.split('\'')
        .map(|s| s.trim_start_matches("0x"))
        .filter(|s| s.len() >= 4 && s.chars().all(|c| c.is_ascii_hexdigit()))
        .map(|s| u32::from_str_radix(s, 16).unwrap())
        .collect()
}

/// 行内 `FUN_` 后的裸六/八位十六进制体 VA（摘要「FUN_6f379120 …」形）。
fn fun_va(line: &str) -> u32 {
    let pos = line.find("FUN_").expect("缺 FUN_") + 4;
    let rest = &line[pos..];
    let end = rest
        .find(|c: char| !c.is_ascii_hexdigit())
        .unwrap_or(rest.len());
    u32::from_str_radix(&rest[..end], 16).unwrap()
}

/// 探针源 `bytes.fromhex("…")` 解码（marker 后首个）。
fn fromhex_after(probe: &str, marker: &str) -> Vec<u8> {
    let pos = probe
        .find(marker)
        .unwrap_or_else(|| panic!("探针缺 marker：{marker}"));
    let rest = &probe[pos..];
    let open = rest.find("bytes.fromhex(\"").expect("缺 bytes.fromhex");
    let after = &rest[open + "bytes.fromhex(\"".len()..];
    let close = after.find('"').expect("fromhex 未闭合");
    (0..close / 2)
        .map(|i| u8::from_str_radix(&after[i * 2..i * 2 + 2], 16).unwrap())
        .collect()
}

/// 探针源 `b"…"` 字面解码（\xNN 转义＋直通 ASCII；marker 后首个）。
fn py_bytes_after(probe: &str, marker: &str) -> Vec<u8> {
    let pos = probe
        .find(marker)
        .unwrap_or_else(|| panic!("探针缺 marker：{marker}"));
    let rest = &probe[pos..];
    let open = rest.find("b\"").expect("缺 b\"");
    let body = &rest[open + 2..];
    let mut out = Vec::new();
    let mut chars = body.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => break,
            '\\' => {
                let n = chars.next().expect("转义残缺");
                assert_eq!(n, 'x', "仅支持 \\xNN 转义（机械解码自检）");
                let h1 = chars.next().unwrap();
                let h2 = chars.next().unwrap();
                out.push(u8::from_str_radix(&format!("{h1}{h2}"), 16).unwrap());
            }
            other => out.push(other as u8),
        }
    }
    out
}

// ─────────────────────────
// S1 摘要身份与解析器自检
// ─────────────────────────

#[test]
fn s1_summary_identity_and_parser() {
    assert_sha(SUM_A, SHA_A);
    assert_sha(SUM_B, SHA_B);
    let a = read_repo(SUM_A);
    let b = read_repo(SUM_B);
    // 摘要断言总数（54/58）——解析器自检兼「验收向量完整性」钉。
    let pass_a = a.matches("[PASS]").count();
    let pass_b = b.matches("[PASS]").count();
    assert_eq!(pass_a, 54, "e0335 摘要断言数");
    assert_eq!(pass_b, 58, "e0335b 摘要断言数");
    // 合计行。
    assert!(line_of(&a, "合计 54 PASS").contains("0 FAIL"));
    assert!(line_of(&b, "合计 58 PASS").contains("0 FAIL"));
    // 十六进制 token 解析器自检（跳表行 5 项）。
    let jt = quoted_hex_list(line_of(&a, "路由器 0x400500c9..cd 跳表"));
    assert_eq!(jt.len(), 5);
}

// ─────────────────────────
// S2 路由分档与三级目标（(a)）
// ─────────────────────────

#[test]
fn s2_router_anchors_mechanical() {
    let a = read_repo(SUM_A);
    // 跳表五址。
    let jt = quoted_hex_list(line_of(&a, "路由器 0x400500c9..cd 跳表"));
    assert_eq!(jt, ra::JUMP_TABLE);
    // 五臂 vt 偏移（c9..cd 摘要五行：0x3c/0x40/0x44/0x48/0x4c）。
    let mut offsets = Vec::new();
    for code in ['9', 'a', 'b', 'c', 'd'] {
        let l = line_of(&a, &format!("c{code} 臂→call [vt+"));
        offsets.push(first_hex(l));
    }
    assert_eq!(offsets, vec![0x3c, 0x40, 0x44, 0x48, 0x4c]);
    // 行为面槽偏移逐条对合：c9 主（PressArm 主臂=+0x3c 契约）、ca（MoveArm
    // 契约=+0x40）、cb/cc/cd（SlotArm 偏移）。
    let t = ra::InputTargets {
        capture: None,
        active: Some(1),
        takeover: None,
    };
    let mut ev = ra::InputEventSnapshot { body: [0; 12] };
    ev.body[1] = ra::mouse_codes::CA_MOVE;
    match ra::route_mouse(&ev, ra::GATE_MOUSE, &t) {
        ra::MouseDispatch::MoveArm { .. } => {}
        other => panic!("ca 臂形状 {other:?}"),
    }
    for (code, off) in [
        (ra::mouse_codes::CB, 0x44u32),
        (ra::mouse_codes::CC, 0x48),
        (ra::mouse_codes::CD, 0x4c),
    ] {
        ev.body[1] = code;
        match ra::route_mouse(&ev, ra::GATE_MOUSE, &t) {
            ra::MouseDispatch::SlotArm { vtable_offset, .. } => assert_eq!(vtable_offset, off),
            other => panic!("臂形状 {other:?}"),
        }
    }
}

#[test]
fn s2_target_priority_and_arms_behavior() {
    let a = read_repo(SUM_A);
    // 世界帧 slot 锚（摘要 A 节逐行）。
    assert_eq!(
        la::wf_slots::SLOT10_WORLD_PICKUP,
        fun_va(line_of(&a, "vt[10]=FUN_6f3683f0"))
    );
    assert_eq!(
        la::wf_slots::SLOT11_STATE_UPDATE,
        fun_va(line_of(&a, "vt[11]=FUN_6f368480"))
    );
    assert_eq!(
        la::wf_slots::SLOT12_CURSOR_REFRESH,
        fun_va(
            a.split('\n')
                .find(|l| l.contains("vt[12]=FUN_6f3681c0"))
                .unwrap()
        )
    );
    assert_eq!(
        la::wf_slots::SLOT14_SIGNAL_ASSEMBLY,
        fun_va(line_of(&a, "vt[14]=FUN_6f367c70"))
    );
    assert_eq!(
        la::wf_slots::SLOT16_MOVE_ARM,
        fun_va(line_of(&a, "vt[16]=FUN_6f368160"))
    );
    // ctor 副 vt 字段行：`ctor 写 [this+0xb4]=0x6f98ddb8`。
    let alt = line_of(&a, "[this+0xb4]=0x6f98ddb8");
    let hs = hexes(alt);
    assert_eq!(hs[0], 0xb4);
    assert_eq!(hs[1], la::CWORLDFRAME_ALT_VT);
    // vt 写站恰 2。
    let st = quoted_hex_list(line_of(&a, "CWorldFrameWar3 vt 写站恰 2"));
    assert_eq!(st.len(), 2);
    // 三级目标生效序（E-0335 契约行为面——raw 四 helper 嵌套 if 裁定，
    // E-0244 事实③「80→8c→90」勘误候选在消费注记登记）。
    let all = ra::InputTargets {
        capture: Some(0xAA),
        active: Some(0xBB),
        takeover: Some(0xCC),
    };
    assert_eq!(ra::resolve_target(&all), Some(0xAA), "捕获最优先");
    let no_cap = ra::InputTargets {
        capture: None,
        ..all
    };
    assert_eq!(ra::resolve_target(&no_cap), Some(0xBB), "活动控件＞接管者");
    let only_takeover = ra::InputTargets {
        active: None,
        ..no_cap
    };
    assert_eq!(ra::resolve_target(&only_takeover), Some(0xCC), "接管者兜底");
    // c8 守卫＋接管激活支（FUN_6f09bb60 raw 形）。
    let mut ev = ra::InputEventSnapshot { body: [0; 12] };
    ev.body[1] = ra::mouse_codes::C8_GUARD;
    ev.body[4] = 0b01;
    ev.body[5] = 0b01;
    let t2 = ra::InputTargets {
        capture: None,
        active: None,
        takeover: Some(7),
    };
    match ra::route_mouse(&ev, ra::GATE_MOUSE, &t2) {
        ra::MouseDispatch::GuardArm {
            target,
            takeover_activated,
        } => {
            assert_eq!(target, 7);
            assert!(takeover_activated);
        }
        other => panic!("c8 形状 {other:?}"),
    }
    // 门位（raw 体）：鼠标族 &2／键族 &1——门关注记不派发。
    let press = {
        let mut e = ra::InputEventSnapshot { body: [0; 12] };
        e.body[1] = ra::mouse_codes::C9_PRESS;
        e
    };
    assert!(matches!(
        ra::route_mouse(&press, 0, &t2),
        ra::MouseDispatch::Noted { .. }
    ));
    // ca 臂无总门（镜像+坐标写无条件过）。
    let ca = {
        let mut e = ra::InputEventSnapshot { body: [0; 12] };
        e.body[1] = ra::mouse_codes::CA_MOVE;
        e
    };
    assert!(matches!(
        ra::route_mouse(&ca, 0, &t2),
        ra::MouseDispatch::MoveArm { .. }
    ));
}

// ─────────────────────────
// S3 世界帧态机（(b)）
// ─────────────────────────

#[test]
fn s3_worldframe_machine() {
    let a = read_repo(SUM_A);
    // 节流门限 0.12（摘要 A 节 slot10 行注记）。
    assert!(line_of(&a, "vt[10]=FUN_6f3683f0").contains("0.12"));
    assert_eq!(worldframe::THROTTLE_GATE_SECS, 0.12);
    // 门形：[wf+0x1c4]≠0 ∨ [wf+0x390]≥0.12（域偏移锚=行内 0x1c4/0x390）。
    let gate_line = line_of(&a, "vt[10]=FUN_6f3683f0");
    assert!(gate_line.contains("0x1c4") && gate_line.contains("0x390"));
    let mut s = worldframe::WorldFrameInputState::default();
    assert!(!worldframe::world_pickup_gate(&s));
    s.throttle_acc = 0.12;
    assert!(worldframe::world_pickup_gate(&s));
    s.throttle_acc = 0.0;
    s.f1c4 = 1;
    assert!(worldframe::world_pickup_gate(&s));
    // slot11 节流累积复位（acc+=step; step=0）。
    let mut s2 = worldframe::WorldFrameInputState {
        throttle_acc: 0.04,
        throttle_step: 0.08,
        ..Default::default()
    };
    assert_eq!(worldframe::throttle_reset(&mut s2), 0.12);
    assert_eq!(s2.throttle_step, 0.0);
    assert!(worldframe::world_pickup_gate(&s2), "复位后累积过门限");
    // slot9 连调序 [vt+0x2c]→[vt+0x30]→[vt+0x34]。
    assert_eq!(worldframe::SLOT9_CALL_SEQ, [0x2c, 0x30, 0x34]);
    // 门翻转两向写（0x6f34ebd0；域 +0x1c0/+0x1c4/[CGameUI+0x1ac]）。
    assert_eq!(worldframe::FN_GATE_FLIP, 0x6f34_ebd0);
    let mut s3 = worldframe::WorldFrameInputState {
        f1b4: 5,
        ..Default::default()
    };
    let rec = worldframe::gate_flip(&mut s3, worldframe::GateFlip::Enable);
    assert_eq!(rec.f1c0_write, Some(0));
    assert_eq!(rec.f1c4_write, Some(1));
    let rec2 = worldframe::gate_flip(&mut s3, worldframe::GateFlip::Disable);
    assert_eq!(rec2.f1c0_write, Some(1));
    assert_eq!(rec2.f1c4_write, None);
    assert!(rec2.cancel_boxselect_called, "f1b4≠0 → 取消框选边");
    assert_eq!(rec2.cgameui_f1ac_write, Some(0));
    assert_eq!(s3.f1c0, 1);
    assert_eq!(s3.cgameui_f1ac, 0);
    // 世界帧容器归属（E-0193a：[CGameUI+0x3bc]）。
    assert_eq!(la::CGAMEUI_WORLDFRAME_FIELD, 0x3bc);
    // ctor 锚（探针 A F3 段：m3.call(0x6f35efb0,…) 机械解析）。
    let pa = read_repo(PROBE_A);
    assert_eq!(
        la::CWORLDFRAME_CTOR,
        first_hex(line_of(&pa, "m3.call(0x6f35efb0"))
    );
}

// ─────────────────────────
// S4 模式族与 0x1a0068（(c)）
// ─────────────────────────

#[test]
fn s4_modes_and_drag_signal() {
    let a = read_repo(SUM_A);
    let pb = read_repo(PROBE_A);
    // 四模式 vt（摘要＋探针双源）。
    assert_eq!(
        modes::MODE_VTS[1],
        first_hex(line_of(&a, "CDragSelectMode vt=0x6f98beb0"))
    );
    let pl = line_of(&pb, "mode_vt(\"CTargetMode\") == 0x6f98be80");
    let hs = hexes(pl);
    assert_eq!(modes::MODE_VTS[0], hs[0]);
    assert_eq!(modes::MODE_VTS[2], hs[1]);
    assert_eq!(modes::MODE_VTS[3], hs[2]);
    // slot3 与取消槽体。
    assert_eq!(
        modes::DRAG_SELECT_SLOT3_BODY,
        first_hex(line_of(&a, "CDragSelectMode slot3=0x6f39fd20"))
    );
    assert_eq!(
        modes::DRAG_SELECT_SLOT10_CANCEL,
        first_hex(line_of(&a, "CDragSelectMode vt[10]=0x6f3908f0"))
    );
    // 信号码与站清单（恰 10；含 slot14 体站与 slot3 比对站）。
    assert_eq!(modes::SIG_DRAG_COMPLETE, 0x1a_0068);
    let sig_line = line_of(&a, "0x1a0068 dword 站恰 10");
    assert_eq!(first_hex(sig_line), modes::SIG_DRAG_COMPLETE);
    let stations = quoted_hex_list(sig_line);
    assert_eq!(stations.len(), 10);
    assert!(stations.contains(&0x6f367e35), "slot14 发送体站");
    assert!(stations.contains(&0x6f39fd2a), "slot3 比对站");
    // slot3 三臂分派核（行为面）。
    assert_eq!(
        modes::drag_select_slot3_dispatch(modes::SIG_DRAG_COMPLETE),
        Some(0x6f3a_6a70)
    );
    assert_eq!(
        modes::drag_select_slot3_dispatch(ra::mouse_codes::C9_PRESS),
        Some(0x6f3a_4fe0)
    );
    assert_eq!(
        modes::drag_select_slot3_dispatch(ra::key_codes::ESC_MAIN),
        Some(0x6f3a_1cb0)
    );
    assert_eq!(modes::drag_select_slot3_dispatch(0x4005_00cc), None);
    // 0x1a0068 事件布局与消费门（[+0x28]==1→FUN_6f373ac0→FUN_6f379120）。
    let ev = modes::DragCompleteEvent {
        key_bit: 1,
        rect_a: (1.0, 2.0),
        rect_b: (3.0, 4.0),
        pt: (5.0, 1.0),
        tail: 0,
    };
    let rec = ev.consume(0x24c0).expect("左键拖拽门过");
    assert_eq!(rec.apply_fn, modes::FN_DRAG_APPLY);
    assert_eq!(rec.selection_apply, selection::FN_SELECTION_APPLY);
    assert_eq!(
        selection::FN_SELECTION_APPLY,
        fun_va(line_of(&a, "FUN_6f379120 E8 调用站恰 7"))
    );
    // 七站清单（恰 7）。
    let hosts_line = line_of(&a, "FUN_6f379120 E8 调用站恰 7");
    assert_eq!(quoted_hex_list(hosts_line).len(), 7);
    assert_eq!(modes::SELECTION_APPLY_HOSTS.len(), 6, "六宿主");
    // 布局偏移锚（md 文本：[+0x10]/[+0x14]/[+0x1c]/[+0x24]/[+0x28]/[+0x30]）。
    assert_eq!(modes::sig_layout::KEY_BIT_OFF, 0x10);
    assert_eq!(modes::sig_layout::RECT_A_OFF, 0x14);
    assert_eq!(modes::sig_layout::RECT_B_OFF, 0x1c);
    assert_eq!(modes::sig_layout::PT_OFF, 0x24);
    assert_eq!(modes::sig_layout::TAIL_OFF, 0x30);
}

// ─────────────────────────
// S5 能力按钮与派发合同（(d)）
// ─────────────────────────

#[test]
fn s5_ability_button_anchors_mechanical() {
    let b = read_repo(SUM_B);
    let pb = read_repo(PROBE_B);
    // vt/槽数/事件臂（摘要 A 节）。
    assert_eq!(
        la::CABILITYBUTTON_VT,
        first_hex(line_of(&b, "vt=0x6f997a60 210 槽"))
    );
    assert_eq!(la::CABILITYBUTTON_VT_SLOTS, 210);
    assert_eq!(
        la::CABILITY_SLOT3_EVENT_ARM,
        hexes(line_of(&b, "vt=0x6f997a60 210 槽"))[2]
    );
    // 基类槽族八槽逐值（探针源机械解析：偏移元组＋值表）。
    let fam_line = line_of(&pb, "== [0x6f409480");
    let offs_line = line_of(&pb, "for d in (0x308, 0x318");
    let offs_all = hexes(offs_line);
    let offs = &offs_all[1..]; // 行首 token=vt 基（rd32(0x6f997a60 + d)）
    let vals = {
        let pos = fam_line.find("== [").unwrap();
        let seg = &fam_line[pos + 4..];
        let end = seg.find(']').unwrap();
        seg[..end]
            .split(',')
            .map(|s| u32::from_str_radix(s.trim().trim_start_matches("0x"), 16).unwrap())
            .collect::<Vec<u32>>()
    };
    assert_eq!(offs, la::ABILITY_SLOT_FAMILY_OFFSETS);
    assert_eq!(vals, la::ABILITY_SLOT_FAMILY_VALUES);
    // 哨兵（摘要＋探针双源）。
    let sen = line_of(&b, "哨兵 [0x6fa4a5d8]=0xd0142");
    let hs = hexes(sen);
    assert_eq!(hs[0], la::ABILITY_SENTINEL_ADDR);
    assert_eq!(hs[1], la::ABILITY_SENTINEL);
    // 92 站。
    assert!(line_of(&b, "站恰 92").contains("92"));
    assert_eq!(la::CABILITY_DERIVED_STATIONS, 92);
    // 键事件布局（摘要 B 节行内三 hex：槽3 体／双码／键值域）。
    let kb = line_of(&b, "CButtonFrame 槽3=0x6f0aac60");
    let hs = hexes(kb);
    assert_eq!(la::CBUTTONFRAME_SLOT3_KEY, hs[0]);
    assert_eq!(la::KEY_EVT_CODES[0], hs[1]);
    assert_eq!(la::KEY_EVT_CODES[1], hs[2]);
    assert_eq!(la::KEY_EVT_CODE_OFF, 0x8);
    assert_eq!(la::KEY_EVT_VALUE_OFF, 0x10);
    // 走查体双锚（摘要行两 hex：体 VA＋匹配站）。
    let walk_hs = hexes(line_of(&b, "走查体 0x6f056340"));
    assert_eq!(ability_button::FN_KEY_TABLE_WALK, walk_hs[0]);
    let walk_site = walk_hs[1];
    // 键臂字节门（探针续行 b"…\x8b\x48\x08"/b"…\x8b\x40\x10"——位移域与布局
    // 常量机械对合）。
    let kbcont = line_of(&pb, "and b\"\\x8b\\x48\\x08");
    let b1 = py_bytes_after(kbcont, "and b\"");
    assert_eq!(&b1, &[0x8b, 0x48, 0x08], "mov ecx,[eax+8]");
    let b2 = py_bytes_after(kbcont, "and b\"\\x8b\\x40\\x10");
    assert_eq!(&b2, &[0x8b, 0x40, 0x10], "mov eax,[eax+0x10]");
    // 走查匹配站字节门（14B）与尾 call 站（3B）。
    let walk = py_bytes_after(&pb, "seg(0x6f056446, 14)");
    assert_eq!(
        &walk[7..10],
        &[0x89, 0x41, 0x08],
        "mov [ecx+8],eax＝注册码写 [事件+8]"
    );
    assert_eq!(ability_button::WALK_MATCH_SITE, walk_site);
    assert_eq!(
        ability_button::WALK_CALL_SITE,
        walk_site + 14,
        "seg 14B 尾=call 站"
    );
    let call = py_bytes_after(&pb, "seg(0x6f056454, 3)");
    assert_eq!(&call, &[0xff, 0x50, 0x0c], "call [node_vt+0xc]＝slot3");
    // 哨兵返回体行（探针：0xa1 前奏＋哨兵地址＋0xc3 尾）。
    let sen_line = line_of(&pb, "sentinel_ret = b\"");
    assert!(sen_line.contains("\\xa1"), "mov eax,[imm32] 前奏");
    assert!(sen_line.contains("\\xc3"), "ret 尾");
    assert_eq!(
        hexes(sen_line)[0],
        la::ABILITY_SENTINEL_ADDR,
        "哨兵地址（机械对合）"
    );
}

#[test]
fn s5_ability_button_behavior() {
    // 事件臂合同：主键/次键/锁存/尾转（INPUT-EV2 Q1 契约形状）。
    let mut inp = ability_button::AbilityArmInputs {
        primary_key: 0x11,
        secondary_key: 0x22,
        state: 0,
    };
    match ability_button::handle_event(0x11, &mut inp) {
        ability_button::AbilityArmOutcome::Primary {
            pressed,
            state_after,
            tail_slot,
        } => {
            assert!(pressed);
            assert_eq!(state_after, ability_button::button_layout::LATCH_BIT);
            assert_eq!(tail_slot, 0x340);
        }
        other => panic!("主键形状 {other:?}"),
    }
    match ability_button::handle_event(0x11, &mut inp) {
        ability_button::AbilityArmOutcome::Primary { pressed, .. } => assert!(!pressed),
        other => panic!("释放形状 {other:?}"),
    }
    match ability_button::handle_event(0x22, &mut inp) {
        ability_button::AbilityArmOutcome::Secondary { unit_call, .. } => assert!(unit_call),
        other => panic!("次键形状 {other:?}"),
    }
    // 哨兵=无次键（基类读数恒 NoMatch）。
    let mut base = ability_button::AbilityArmInputs::default();
    assert_eq!(
        ability_button::handle_event(la::ABILITY_SENTINEL, &mut base),
        ability_button::AbilityArmOutcome::NoMatch
    );
    // 禁用支直发门（三支或）。
    let r = ability_button::DisabledDirectFireReadings {
        unit_flags_5c: 0x100_000,
        unit_54: 0,
    };
    assert!(r.gate_open());
    assert!(ability_button::DisabledDirectFireReadings {
        unit_flags_5c: 0,
        unit_54: 2
    }
    .gate_open());
    assert!(ability_button::DisabledDirectFireReadings {
        unit_flags_5c: 0x200_000,
        unit_54: 0
    }
    .gate_open());
    assert!(!ability_button::DisabledDirectFireReadings::default().gate_open());
    // 直发链锚（COrderImm 构造→提交；E-0310 事实五同源）。
    let rec = ability_button::DirectFireRecord::build(7, 0x11);
    assert_eq!(rec.ctor, ability_button::CORDER_IMM_CTOR);
    assert_eq!(rec.submit, ability_button::FN_SUBMIT_ORDER);
    // 派发走查（INPUT-W2 改锚——INPUT-EV3 Q1/Q3 定谳〔emu B/C 节 13 向量〕：
    // 旧平铺切片「首个命中定谳」形与走查体逐句相悖撤除，改容器模型 KeyTable
    // ＝命中改写事件码、死节点顶层摘链；深度对拍在新套件 battle_input_e0335b
    // S3/S4）。
    let mut refs = RefTallyB::default();
    let mut tbl = ability_button::KeyTable::new();
    assert_eq!(
        tbl.register(0x10, 0xa0010, 0xf00, &mut refs),
        ability_button::RegisterOutcome::Created {
            bucket: 0,
            resize_check: true
        }
    );
    let mut ev = ability_button::WalkEvent {
        code: 0x1122,
        stamp_c: 0,
    };
    let rep = tbl.walk(0x10, &mut ev, &mut |_, _| false);
    assert_eq!(rep.hits, vec![0xa0010], "命中＝注册码改写值入 hits");
    assert_eq!(ev.code, 0xa0010, "[事件+8] 改写＝注册码（站 0x6f05644c）");
    // 失效节点（obj=0）顶层走查摘链（INPUT-EV3 C7 形）。
    tbl.buckets[0][0].obj = 0;
    let rep2 = tbl.walk(0x10, &mut ev, &mut |_, _| false);
    assert_eq!(rep2.unlinked.len(), 1, "死节点摘链");
    assert!(tbl.buckets[0].is_empty(), "空桶清零");
    // 无同键节点＝空报（旧 Miss 形的容器承载）。
    let rep3 = tbl.walk(0x13, &mut ev, &mut |_, _| false);
    assert!(rep3.hits.is_empty() && !rep3.any_nonzero);
    // 刷新侧链锚（摘要 B 节壳行＋边行；FindButton 体 VA 在摘要 A C 节）。
    let b = read_repo(SUM_B);
    let a = read_repo(SUM_A);
    assert_eq!(
        la::FN_REFRESH_SHELL,
        first_hex(line_of(&b, "0x6f358b10=壳"))
    );
    assert_eq!(la::FN_REFRESH_BODY, hexes(line_of(&b, "0x6f358b10=壳"))[1]);
    assert_eq!(la::FN_BUTTON_REPAINT, hexes(line_of(&b, "刷新侧链边"))[0]);
    assert_eq!(
        la::FN_FIND_BUTTON,
        first_hex(line_of(&a, "CCommandBar_FindButton@0x6f398950"))
    );
    // 刷新链行为面：命中重绘／未命中信息条回落／bar 空整链不触发。
    let rec = ability_button::refresh_side(Some(0x3c80), &[1, 2], 2).expect("bar 在");
    assert_eq!(rec.found_rec, Some(2));
    assert!(!rec.infobar_fallback);
    assert_eq!(rec.repaint, la::FN_BUTTON_REPAINT);
    assert!(
        ability_button::refresh_side(Some(0x3c80), &[1], 9)
            .expect("bar 在")
            .infobar_fallback
    );
    assert!(ability_button::refresh_side(None, &[1], 1).is_none());
}

// ─────────────────────────
// S6 命令分发注册链（(e)）
// ─────────────────────────

#[test]
fn s6_cmd_dispatch_registry() {
    let b = read_repo(SUM_B);
    let pb = read_repo(PROBE_B);
    // 15 项表（探针 expect 字典逐项机械解析→(码, 执行体) 对集）。
    let dict_line_start = pb.find("expect = {").expect("缺 expect 字典");
    let dict_seg = &pb[dict_line_start..];
    let dict_end = dict_seg.find('}').unwrap();
    let mut pairs: Vec<(u32, u32)> = dict_seg[..dict_end]
        .split(',')
        .filter_map(|item| {
            let h = hexes(item);
            if h.len() == 2 {
                Some((h[1], h[0])) // (码, 执行体)——字典序 fn: code
            } else {
                None
            }
        })
        .collect();
    pairs.sort_unstable();
    let mut mine: Vec<(u32, u32)> = cmd_dispatch::REGISTRY_TABLE
        .iter()
        .map(|&(cl, fnv)| (cl as u32, fnv))
        .collect();
    mine.sort_unstable();
    assert_eq!(pairs, mine, "15 项表逐项对合（探针 expect 字典）");
    assert_eq!(cmd_dispatch::REGISTRY_TABLE.len(), 15);
    // 注册/注销体与对称站（探针单行四 hex：注册体/注册站/注销体/注销站）。
    let sym4 = hexes(line_of(&pb, "e8_callers(0x6f6a05c0)"));
    assert_eq!(sym4[0], cmd_dispatch::FN_REGISTER_BODY);
    assert_eq!(sym4[1], cmd_dispatch::REGISTER_CALL_SITE);
    assert_eq!(sym4[2], cmd_dispatch::FN_UNREGISTER_BODY);
    assert_eq!(sym4[3], cmd_dispatch::UNREGISTER_CALL_SITE);
    let hs = hexes(line_of(&b, "注册体 E8 站=0x6f1cd125"));
    assert_eq!(hs[0], cmd_dispatch::REGISTER_CALL_SITE);
    assert_eq!(hs[1], cmd_dispatch::UNREGISTER_CALL_SITE);
    // 注册前奏字节门（and 0xffff / or 立即数机械对合 CODE_BASE）。
    let pre = fromhex_after(&pb, "0x6f30ed63, 17");
    assert_eq!(&pre[0..3], &[0x0f, 0xb6, 0xc9], "movzx ecx,cl");
    assert_eq!(
        &pre[3..9],
        &[0x81, 0xe1, 0xff, 0xff, 0x00, 0x00],
        "and ecx,0xffff"
    );
    assert_eq!(
        &pre[9..15],
        &[0x81, 0xc9, 0x00, 0x00, 0x0a, 0x00],
        "or ecx,0xa0000"
    );
    assert_eq!(
        cmd_dispatch::CODE_BASE,
        u32::from_le_bytes([pre[11], pre[12], pre[13], pre[14]]),
        "or 立即数＝码基"
    );
    assert_eq!(
        cmd_dispatch::wire_code(0x12),
        cmd_dispatch::CODE_BASE | 0x12
    );
    // 查表体 64 桶（and eax,0x3f→桶数=0x3f+1）。
    let lk = py_bytes_after(&pb, "seg(0x6f30c18c, 3)");
    assert_eq!(&lk, &[0x83, 0xe0, 0x3f], "and eax,0x3f");
    assert_eq!(cmd_dispatch::BUCKETS, (lk[2] as usize) + 1);
    assert_eq!(
        cmd_dispatch::FN_LOOKUP,
        first_hex(line_of(&b, "查表体 0x6f30c180"))
    );
    // 包装观察者（thunk 字节门＋vt 六槽逐值探针解析）。
    let thunk = fromhex_after(&pb, "seg(0x6f30fee0, 20)");
    assert_eq!(&thunk[0..3], &[0x55, 0x8b, 0xec], "push ebp; mov ebp,esp");
    assert_eq!(&thunk[5..8], &[0x8b, 0x4d, 0x08], "mov ecx,[ebp+0x8]＝事件");
    assert_eq!(&thunk[8..11], &[0x8b, 0x50, 0x18], "mov edx,[eax+0x18]");
    assert_eq!(&thunk[11..14], &[0x8b, 0x40, 0x14], "mov eax,[eax+0x14]");
    assert_eq!(&thunk[14..16], &[0xff, 0xd0], "call eax");
    assert_eq!(&thunk[17..20], &[0xc2, 0x04, 0x00], "ret 4");
    assert_eq!(
        cmd_dispatch::FN_WRAPPER_THUNK,
        first_hex(line_of(&b, "包装观察者 slot3=0x6f30fee0"))
    );
    assert_eq!(
        cmd_dispatch::WRAPPER_VT,
        first_hex(line_of(&b, "包装观察者 vt=0x6f986ff4"))
    );
    let wvt_line = line_of(&pb, "wvt == [0x6f031fb0");
    let wpos = wvt_line.find("== [").unwrap();
    let wseg = &wvt_line[wpos + 4..];
    let wend = wseg.find(']').unwrap();
    let wvt: Vec<u32> = wseg[..wend]
        .split(',')
        .map(|s| u32::from_str_radix(s.trim().trim_start_matches("0x"), 16).unwrap())
        .collect();
    assert_eq!(wvt.len(), 6);
    assert_eq!(
        wvt[3],
        cmd_dispatch::FN_WRAPPER_THUNK,
        "vt 前 6 槽 slot3=thunk"
    );
    // fire 终端字节门（[edi+4]/lea/call [eax+0x10]）。
    let fire = fromhex_after(&pb, "0x6f30adac, 9");
    assert_eq!(&fire[0..3], &[0x8b, 0x47, 0x04], "mov eax,[edi+0x4]");
    assert_eq!(&fire[6..9], &[0xff, 0x50, 0x10], "call [eax+0x10]");
    assert_eq!(
        cmd_dispatch::FN_FIRE_TERMINAL,
        first_hex(line_of(&b, "fire 终端 0x6f30ada0"))
    );
    // 命令对象布局（聊天旁证行：+0x15 槽／+0x18 串载荷）。
    let chat1 = line_of(&b, "movzx eax,byte[edi+0x15]");
    assert!(chat1.contains("0x15"));
    assert_eq!(cmd_dispatch::cmd_layout::SLOT_OFF, 0x15);
    let chat2 = line_of(&b, "lea esi,[edi+0x18]");
    assert!(chat2.contains("0x18"));
    assert_eq!(cmd_dispatch::cmd_layout::FLAGS_OFF, 0x18);
    // 泵统计域。
    assert_eq!(
        cmd_dispatch::FN_PUMP_STATS,
        first_hex(line_of(&b, "泵统计层 0x6f310c80"))
    );
    assert_eq!(cmd_dispatch::TAG_TABLE_STRIDE, 0x304);
    // 注册表纯核（建/改/摘链/同码异 fn）。
    let mut reg = cmd_dispatch::CommandRegistry::new();
    assert_eq!(
        reg.register(0x12, 0x6f69_c830, 0xBEEF),
        cmd_dispatch::RegisterOutcome::Created { bucket: 0x12 }
    );
    assert_eq!(
        reg.register(0x12, 0x6f69_c830, 0xDEAD),
        cmd_dispatch::RegisterOutcome::ContextReplaced { bucket: 0x12 }
    );
    assert_eq!(reg.bucket(0xa0012)[0].ctx, 0xDEAD);
    assert_eq!(
        reg.unregister(0x12, 0x6f69_c830),
        cmd_dispatch::UnregisterOutcome::Removed { bucket: 0x12 }
    );
    assert_eq!(
        reg.unregister(0x12, 0x6f69_c830),
        cmd_dispatch::UnregisterOutcome::NotFound
    );
    // thunk 派发形状（edx=ctx、eax=handler——G3 契约）。
    let node = cmd_dispatch::RegNode {
        code: 0xa0012,
        handler: 0x6f69_c830,
        ctx: 0xBEEF,
    };
    assert_eq!(cmd_dispatch::wrapper_thunk(&node), (0x6f69_c830, 0xBEEF));
    // fire 终端双臂账。
    let pair = cmd_dispatch::ObserverPair {
        a: Some(1),
        b: Some(2),
    };
    assert_eq!(cmd_dispatch::fire_terminal(&pair), vec![(0, 1), (1, 2)]);
    // 负结论勘误面（摘要 E 节四外层体＝本表 handler）。
    let a = read_repo(SUM_A);
    for f in ["0x6f69c830", "0x6f69d360", "0x6f69d910", "0x6f69e240"] {
        let va = u32::from_str_radix(f.trim_start_matches("0x"), 16).unwrap();
        assert!(
            cmd_dispatch::REGISTRY_TABLE.iter().any(|&(_, h)| h == va),
            "外层体 {f} 应在 15 项表（E 节负结论×C 节 B8 形翻案对合）"
        );
        assert!(line_of(&a, &format!("{f}: E8=0")).contains("push=0"));
    }
}

// ─────────────────────────
// S7 拾取与光标前置门（(f)）
// ─────────────────────────

#[test]
fn s7_pickup_and_cursor_gates() {
    let b = read_repo(SUM_B);
    let pb = read_repo(PROBE_B);
    // 谓词锚（摘要 E 节逐行）。
    assert_eq!(
        pickup::FN_PICKUP,
        first_hex(line_of(&b, "拾取谓词 0x6f37a620"))
    );
    assert_eq!(
        pickup::PROJECTION_VT_OFF,
        hexes(line_of(&b, "拾取谓词 0x6f37a620"))[1]
    );
    let dist = line_of(&b, "距离²基点=[this+0x90]/[+0x94]");
    let hs = hexes(dist);
    assert_eq!(hs[0], pickup::CURSOR_X_FIELD);
    assert_eq!(hs[1], pickup::CURSOR_Y_FIELD);
    let chain = line_of(&b, "拾取链边");
    let hs2 = hexes(chain);
    assert_eq!(hs2[0], pickup::FN_PICKUP_INIT);
    assert_eq!(hs2[1], pickup::FN_INSERT_SORT);
    assert_eq!(hs2[2], pickup::FN_QSORT);
    assert_eq!(
        pickup::FN_COMPARATOR,
        first_hex(line_of(&b, "qsort 比较器 push 0x6f373160"))
    );
    // 阈值地址与位型（摘要 comiss 行第二 hex＋探针位型行机械对合 0.577f）。
    let th = hexes(line_of(&b, "comiss y,[0x6f98e000]"));
    assert_eq!(th[0], pickup::FN_CURSOR_CLASS);
    assert_eq!(th[1], pickup::CURSOR_Y_THRESHOLD_ADDR);
    let bits = hexes(line_of(&pb, "rd32(0x6f98e000) == 0x3f13b646"))[1];
    assert_eq!(f32::from_bits(bits), pickup::CURSOR_Y_THRESHOLD);
    assert_eq!(pickup::CURSOR_Y_THRESHOLD, 0.577);
    // 拖拽零尺寸门四域。
    let dz = line_of(&b, "拖拽零尺寸门");
    let hs3 = hexes(dz);
    assert_eq!(hs3, vec![0x138, 0x130, 0x134, 0x12c]);
    assert_eq!(pickup::DRAG_X1_OFF, 0x138);
    assert_eq!(pickup::DRAG_X0_OFF, 0x130);
    assert_eq!(pickup::DRAG_Y1_OFF, 0x134);
    assert_eq!(pickup::DRAG_Y0_OFF, 0x12c);
    // 光标判定链边（门族＋命中＋深判——探针 set 行）。
    let set_line = line_of(&pb, "{0x6f0a19d0, 0x6f3655d0, 0x6f350a70, 0x6f0e2df0}");
    let sset = hexes(set_line);
    assert_eq!(pickup::FN_HIT_TEST, sset[0]);
    assert_eq!(pickup::FN_DEEP_JUDGE, sset[1]);
    assert_eq!(pickup::FN_GATE_MODE_HINT, sset[2]);
    assert_eq!(pickup::FN_GATE_UI_ACCESSOR_HINT, sset[3]);
    assert_eq!(
        pickup::FN_CURSOR_CLASS,
        first_hex(line_of(&b, "光标判定 0x6f366950"))
    );
    // CCommandBar 光标读法双句柄对。
    assert_eq!(
        pickup::cbar_cursor::FN_HANDLE_PAIR_A,
        first_hex(line_of(&b, "CCommandBar 光标读法 0x6f399560"))
    );
    assert_eq!(
        pickup::cbar_cursor::FN_HANDLE_PAIR_B,
        first_hex(line_of(&b, "0x6f3995d0"))
    );
    // 拾取行为：近优先＋可选门取最近（INPUT-W2 改锚——INPUT-EV3 Q4：旧
    // partial_cmp().unwrap() 对等距返 Equal/遇 NaN panic 与比较器真值相悖
    // 撤除；pick_nearest 返 PickupScan＝有限近优先＋d²=NaN 单列，向量对拍在
    // 新套件 battle_input_e0335b S2/S7）。
    let units = [
        pickup::PickupUnit {
            id: 1,
            proj: (13.0, 20.0),
            selectable: true,
        },
        pickup::PickupUnit {
            id: 2,
            proj: (10.0, 21.0),
            selectable: true,
        },
    ];
    let out = pickup::pick_nearest(&units, (10.0, 20.0), pickup::SortStability::Stable)
        .nearest
        .expect("可选在");
    assert_eq!(out.id, 2, "近优先");
    assert_eq!(out.dist_sq, 1.0);
    let mixed = [
        pickup::PickupUnit {
            id: 1,
            proj: (10.0, 21.0),
            selectable: false,
        },
        pickup::PickupUnit {
            id: 2,
            proj: (13.0, 20.0),
            selectable: true,
        },
    ];
    assert_eq!(
        pickup::pick_nearest(&mixed, (10.0, 20.0), pickup::SortStability::Unstable)
            .nearest
            .expect("可选在")
            .id,
        2,
        "近者不可选→次近可选"
    );
    // 前置门链：四门→零尺寸→y<0.577→深判。
    let full = pickup::CursorGateInputs {
        ui_accessor_open: true,
        gate2_open: true,
        gate3_open: true,
        f108_nonzero: true,
        drag_x0: 1.0,
        drag_y0: 2.0,
        drag_x1: 5.0,
        drag_y1: 6.0,
        world_y: 0.5,
        hit_test_hit: true,
    };
    assert!(matches!(
        pickup::cursor_class_gates(&full),
        pickup::CursorGateOutcome::DeepJudge { hit_test_hit: true }
    ));
    let zero = pickup::CursorGateInputs {
        drag_x1: full.drag_x0,
        drag_y1: full.drag_y0,
        ..full
    };
    assert_eq!(
        pickup::cursor_class_gates(&zero),
        pickup::CursorGateOutcome::ZeroSizeDrag
    );
    let above = pickup::CursorGateInputs {
        world_y: 0.577,
        ..full
    };
    assert_eq!(
        pickup::cursor_class_gates(&above),
        pickup::CursorGateOutcome::AboveWorldBound
    );
    let mut blocked = full;
    blocked.gate3_open = false;
    assert_eq!(
        pickup::cursor_class_gates(&blocked),
        pickup::CursorGateOutcome::Blocked { stage: 3 }
    );
}

// ─────────────────────────
// S8 布局锚字节门（CSelectionWar3 ctor／CCommandBar／CWorldFrameWar3）
// ─────────────────────────

#[test]
fn s8_layout_anchors_bytes() {
    let a = read_repo(SUM_A);
    let b = read_repo(SUM_B);
    let pb = read_repo(PROBE_B);
    // CCommandBar（探针 A C 节行四 hex：vt 地址／vt[0]／vt+0x38 站／vt[2] 覆写）。
    let pa = read_repo(PROBE_A);
    let cbar = hexes(line_of(&pa, "rd32(0x6f990030) == 0x6f0baa00"));
    assert_eq!(cbar[0], la::CCOMMANDBAR_VT);
    assert_eq!(cbar[3], la::CCOMMANDBAR_VT2_DTOR);
    assert_eq!(la::CCOMMANDBAR_VT_SLOTS, 27);
    // 表界行（摘要 A C 节）与 ctor 锚（探针 A 单行两 hex 的第二值）。
    assert!(line_of(&a, "表界 vt[27]=0").contains("27"));
    let ctor_hs = hexes(line_of(
        &pa,
        "e8_callers(0x6f990030 if False else 0x6f37fc80)",
    ));
    assert_eq!(ctor_hs[1], la::CCOMMANDBAR_CTOR);
    // CSelectionWar3 ctor 写站字节（摘要 D 节 C7 06 08 4A 97 6F——imm32=vt）。
    let byteline = line_of(&a, "ctor 写站字节 C7 06 08 4A 97 6F");
    let mut bytes = Vec::new();
    for tok in byteline.replace(['（', '）'], " ").split_whitespace() {
        let t = tok.trim_matches(',');
        if t.len() == 2 && t.chars().all(|c| c.is_ascii_hexdigit()) {
            bytes.push(u8::from_str_radix(t, 16).unwrap());
        }
    }
    assert_eq!(&bytes[..2], &[0xc7, 0x06], "mov [esi],imm32");
    assert_eq!(
        &bytes[2..6],
        &la::CSELECTION_VT.to_le_bytes(),
        "vt 立即数机械对合"
    );
    // 内嵌 CUnitSet（[+0x1c4]=vt）与唯一 E8 站。
    let emb = line_of(&b, "内嵌 CUnitSet 定谳字节");
    let hs2 = hexes(emb);
    assert_eq!(hs2[0], la::CUNITSET_VT_FIELD);
    assert_eq!(hs2[1], la::CUNITSET_VT);
    assert_eq!(
        la::CSELECTION_CTOR_CALLER,
        first_hex(line_of(&b, "ctor 唯一 E8 站=0x6f238867"))
    );
    assert_eq!(
        la::CSELECTION_VT,
        hexes(line_of(&b, "ctor 体内双 vt 写"))[0]
    );
    // ctor 逐写站清单结构（字节面在探针 F 节：内嵌 vt 写站机械对合）。
    let emb_bytes = py_bytes_after(&pb, "seg(0x6f26ee57, 10)");
    assert_eq!(
        &emb_bytes,
        &[0xc7, 0x86],
        "mov [esi+disp32],imm32 操作码（struct.pack 段另行对合）"
    );
    let emb_hs = hexes(line_of(&pb, "seg(0x6f26ee57, 10)"));
    assert_eq!(emb_hs[1], la::CUNITSET_VT_FIELD, "[+0x1c4] 偏移域");
    assert_eq!(emb_hs[2], la::CUNITSET_VT, "内嵌 vt 立即数");
    // CWorldFrameWar3 ctor／CSelection ctor（探针机械解析）与槽数。
    assert_eq!(
        la::CWORLDFRAME_CTOR,
        first_hex(line_of(&pa, "m3.call(0x6f35efb0"))
    );
    assert_eq!(
        la::CSELECTION_CTOR,
        first_hex(line_of(&pb, "ctor = seg(0x6f26ed70"))
    );
    assert_eq!(la::CWORLDFRAME_VT_SLOTS, 57);
    assert_eq!(la::CWORLDFRAME_VT, 0x6f98_dcd0);
    // 同步选表容器域（摘要 F 节 F1 行 [this+0x1c0]）。
    let f1 = line_of(&a, "FUN_6f272110");
    assert!(f1.contains("0x1c0"));
    assert_eq!(la::CSELECTION_SYNC_CONTAINER_FIELD, 0x1c0);
    // ctor 写站清单结构自洽（尾站=内嵌 CUnitSet）。
    let last = la::CSELECTION_CTOR_STATIONS.last().unwrap();
    assert_eq!(last.kind, la::StationKind::EmbeddedUnitSet);
    assert_eq!(last.offset, la::CUNITSET_EMBEDDED_BASE);
}

// ─────────────────────────
// S9 slot10 世界拾取单次分派（E-0313 FHDRV-EV3 §A 窗口＋E-0335 Q3）
// ─────────────────────────

/// 摘要反汇编行的字节串列（`  0xADDR  BYTES  mnemonic…` 形）。
fn insn_bytes<'a>(text: &'a str, addr: u32) -> &'a str {
    let a = format!("0x{addr:08x}");
    let line = text
        .lines()
        .find(|l| l.trim_start().starts_with(&a))
        .unwrap_or_else(|| panic!("窗口行缺失：{a}"));
    line.trim_start()[a.len()..]
        .split_whitespace()
        .next()
        .unwrap_or_else(|| panic!("窗口行无字节列：{a}"))
}

/// 矩形门（valid=true；域 [x0,x1]×[y0,y1] 闭区间）。
fn wf_gate(x0: f32, y0: f32, x1: f32, y1: f32) -> worldframe::WorldPickupRectGate {
    worldframe::WorldPickupRectGate {
        valid: true,
        rect: HitRect { x0, x1, y0, y1 },
    }
}

/// 窗口字节与返回值顺序：0x6f3683f0–0x6f368478 逐站钉（覆盖非 OR）。
#[test]
fn s9_slot10_window_bytes_and_return_order() {
    let c = read_repo(SUM_C);
    assert_sha(SUM_C, SHA_C);
    let d = read_repo(SUM_D);
    assert_sha(SUM_D, SHA_D);

    // 体界：0x6f3683f0 `push ebp` … 0x6f368478 `ret 4`（下一头 0x6f368480=slot11）。
    assert_eq!(insn_bytes(&c, 0x6f3683f0), "55");
    assert!(line_of(&c, "0x6f368478").contains("ret 4"));
    // L1 事件坐标域 [ebx+0x24]/[ebx+0x28]。
    assert_eq!(la::MOUSE_EVT_U_OFF, 0x24);
    assert_eq!(la::MOUSE_EVT_V_OFF, 0x28);
    assert!(line_of(&c, "0x6f368401").contains("[ebx + 0x24]"));
    assert!(line_of(&c, "0x6f36840b").contains("[ebx + 0x28]"));
    // L2 布局矩形查询：lea ecx,[esi+0xb4] → call FUN_6f0bd460。
    assert_eq!(la::WF_LAYOUT_RECT_OFF, 0xb4);
    assert_eq!(la::WF_LAYOUT_RECT_VALID_OFF, 0x54);
    assert!(line_of(&c, "0x6f368410").contains("[esi + 0xb4]"));
    assert!(line_of(&c, "0x6f36841c").contains("call 0x6f0bd460"));
    assert_eq!(
        la::wf_slots::FN_RECT_PREDICATE,
        *hexes(line_of(&c, "0x6f36841c")).last().unwrap()
    );
    // 首查询结果进 EDI（mov edi,eax @0x6f368428）。
    assert_eq!(insn_bytes(&c, 0x6f368428), "8bf8");
    // L3 门：cmp [esi+0x1c4],0 / comiss [esi+0x390] / jb 跳过。
    assert!(line_of(&c, "0x6f368421").contains("[esi + 0x1c4]"));
    assert_eq!(
        insn_bytes(&c, 0x6f36842c),
        "f30f108690030000",
        "movss xmm0,[esi+0x390]（+0x390 读站归属 slot10）"
    );
    assert!(line_of(&c, "0x6f368434").contains("comiss"));
    assert_eq!(
        insn_bytes(&c, 0x6f36843b),
        "7221",
        "jb 0x6f36845e（< 才跳过）"
    );
    // L3 拾取：call FUN_6f36ec40。
    assert!(line_of(&c, "0x6f368457").contains("call 0x6f36ec40"));
    assert_eq!(
        la::wf_slots::FN_WORLD_PICKUP_DOWNSTREAM,
        *hexes(line_of(&c, "0x6f368457")).last().unwrap()
    );
    // 覆盖写回：0x6f36845c `mov edi,eax`（整寄存器覆盖，非 or）。
    assert_eq!(insn_bytes(&c, 0x6f36845c), "8bf8", "覆盖非 OR");
    // L4 尾矩形自测：call FUN_6f0a22b0（恒调用，门未开也走）。
    assert!(line_of(&c, "0x6f368461").contains("call 0x6f0a22b0"));
    assert_eq!(la::wf_slots::FN_CFRAME_SLOT10_RECT_SELFTEST, 0x6f0a22b0);
    assert_eq!(
        la::wf_slots::FN_CFRAME_SLOT10_RECT_SELFTEST,
        *hexes(line_of(&c, "0x6f368461")).last().unwrap()
    );
    // 尾非零强制 1：mov ecx,1 ＋ cmovne edi,ecx。
    assert_eq!(insn_bytes(&c, 0x6f368468), "b901000000");
    assert_eq!(insn_bytes(&c, 0x6f36846d), "0f45f9", "cmovne edi,ecx");
    assert_eq!(insn_bytes(&c, 0x6f368470), "8bc7", "mov eax,edi");
    // 阈值字节钉：[0x6f98dffc]=8fc2f53d（f32 0.12，EV3 §0）。
    assert!(line_of(&d, "[0x6f98dffc]").contains("8fc2f53d"));
    assert_eq!(worldframe::THROTTLE_GATE_SECS.to_bits(), 0x3df5_c28f);
    // EV3 §1 逐句读法在库（L2/L3/L4 站号互指）。
    assert!(line_of(&d, "L2 lea ecx,[esi+0xb4]").contains("FUN_6f0bd460"));
    assert!(line_of(&d, "L3 [wf+0x1c4]==0").contains("FUN_6f36ec40"));
    assert!(line_of(&d, "L4 FUN_6f0a22b0").contains("FUN_6f0a22b0"));
}

/// 强制放行、0.12f 上下与等值、NaN 无序分支。
#[test]
fn s9_gate_forced_threshold_and_nan() {
    let p = worldframe::WorldPickupPoint { u: 0.25, v: 0.5 };
    let g = wf_gate(0.0, 0.0, 1.0, 1.0);
    let limit = worldframe::THROTTLE_GATE_SECS;

    // 强制放行：f1c4≠0（累积为 0 亦调拾取）。
    let forced = worldframe::WorldFrameInputState {
        f1c4: 1,
        throttle_acc: 0.0,
        ..Default::default()
    };
    let mut called = 0u32;
    let out = worldframe::world_pickup_dispatch(
        &forced,
        p,
        g,
        |pt| {
            called += 1;
            assert_eq!(pt, p);
            4
        },
        worldframe::cframe_slot10_rect_self_test,
    );
    assert_eq!(called, 1, "强放行支调用一次");
    assert!(out.gate_open);
    assert_eq!(out.result, 1, "尾查询命中→置 1（覆盖拾取返 4）");

    // 门限上下与等值（comiss＋jb：严格小于才跳；等值放行）。
    let below = f32::from_bits(limit.to_bits() - 1);
    assert!(below < limit, "下邻 f32");
    for (acc, want) in [
        (below, false),
        (limit, true),
        (0.13f32, true),
        (0.0f32, false),
    ] {
        let s = worldframe::WorldFrameInputState {
            throttle_acc: acc,
            ..Default::default()
        };
        assert_eq!(worldframe::world_pickup_gate(&s), want, "acc={acc}");
    }

    // NaN 无序：comiss 置 CF=ZF=PF=1 ⇒ jb 取跳 ⇒ 门关、不调拾取。
    let nan = worldframe::WorldFrameInputState {
        throttle_acc: f32::NAN,
        ..Default::default()
    };
    assert!(!worldframe::world_pickup_gate(&nan), "NaN 无序按跳过");
    let mut nan_calls = 0u32;
    let out = worldframe::world_pickup_dispatch(
        &nan,
        p,
        g,
        |_| {
            nan_calls += 1;
            0
        },
        worldframe::cframe_slot10_rect_self_test,
    );
    assert_eq!(nan_calls, 0, "NaN 门不放行");
    assert_eq!(out.pickup_result, None);
    assert_eq!(
        out.steps,
        vec![
            worldframe::WorldPickupStep::LayoutRect,
            worldframe::WorldPickupStep::ThrottleGate,
            worldframe::WorldPickupStep::TailRect
        ],
        "门未开无 Pickup 站"
    );
    assert_eq!(out.result, 1, "矩形命中保留");
}

/// 门未开：跳过拾取调用，EDI 保留首矩形结果。
#[test]
fn s9_closed_gate_skips_pickup() {
    let p = worldframe::WorldPickupPoint { u: 0.5, v: 0.5 };
    // 矩形不命中且门关：结果 0，尾查询 0。
    let closed = worldframe::WorldFrameInputState {
        throttle_acc: 0.05,
        ..Default::default()
    };
    let mut calls = 0u32;
    let out = worldframe::world_pickup_dispatch(
        &closed,
        p,
        wf_gate(2.0, 2.0, 3.0, 3.0),
        |_| {
            calls += 1;
            1
        },
        worldframe::cframe_slot10_rect_self_test,
    );
    assert_eq!(calls, 0);
    assert!(!out.gate_open);
    assert!(!out.rect_hit);
    assert_eq!(out.edi_after_pickup, 0);
    assert_eq!(out.tail_rect_result, 0);
    assert_eq!(out.result, 0);
    assert_eq!(out.steps.len(), 3);
}

/// 矩形闭区间（四边/四角命中，1 ULP 外不命中）与 +0x54 有效标志。
#[test]
fn s9_rect_closed_interval_and_valid_flag() {
    let g = wf_gate(-0.5, -0.25, 0.5, 0.75);
    for (u, v) in [
        (-0.5, -0.25),
        (0.5, 0.75),
        (-0.5, 0.75),
        (0.5, -0.25),
        (0.5, 0.0),
        (0.0, 0.75),
        (-0.5, 0.0),
        (0.0, -0.25),
    ] {
        assert!(
            g.hit(worldframe::WorldPickupPoint { u, v }),
            "边界点（{u},{v}）命中"
        );
    }
    let x_out = f32::from_bits(0.5f32.to_bits() + 1);
    // 负值下邻＝位型 +1（更负），减一反而更靠近 0。
    let y_out = f32::from_bits((-0.25f32).to_bits() + 1);
    assert!(!g.hit(worldframe::WorldPickupPoint { u: x_out, v: 0.0 }));
    assert!(!g.hit(worldframe::WorldPickupPoint { u: 0.0, v: y_out }));
    // [+0x54] 有效标志为 0 ⇒ 谓词首判即返 0（E-0297 事实㉓）。
    let invalid = worldframe::WorldPickupRectGate {
        valid: false,
        rect: g.rect,
    };
    assert!(!invalid.hit(worldframe::WorldPickupPoint { u: 0.0, v: 0.0 }));
}

/// 拾取返 0 覆盖首项后尾查询回填；尾非零强置 1；拾取非零不被尾 0 抹除。
#[test]
fn s9_pickup_zero_overwrites_first_rect_hit() {
    let p = worldframe::WorldPickupPoint { u: 0.3, v: 0.7 };
    let hit = wf_gate(0.0, 0.0, 1.0, 1.0);
    let miss = wf_gate(2.0, 2.0, 3.0, 3.0);
    let open = worldframe::WorldFrameInputState {
        f1c4: 1,
        ..Default::default()
    };

    // 门开＋拾取 0：EDI 被覆盖为 0（真实中间态），尾查询回填 1。
    let out = worldframe::world_pickup_dispatch(
        &open,
        p,
        hit,
        |_| 0,
        worldframe::cframe_slot10_rect_self_test,
    );
    assert!(out.rect_hit);
    assert_eq!(out.pickup_result, Some(0));
    assert_eq!(out.edi_after_pickup, 0, "0x6f36845c 覆盖首个命中");
    assert_eq!(out.tail_rect_result, 1);
    assert_eq!(out.result, 1);

    // 尾自定义返 7：强置 1（不是 7）——0x6f368468/46d 形。
    let out = worldframe::world_pickup_dispatch(&open, p, hit, |_| 0, |_, _| 7);
    assert_eq!(out.result, 1, "尾非零一律置 1");

    // 矩形不命中＋拾取 0＋尾 0 ⇒ 0（覆盖值保留，无回填）。
    let out = worldframe::world_pickup_dispatch(
        &open,
        p,
        miss,
        |_| 0,
        worldframe::cframe_slot10_rect_self_test,
    );
    assert_eq!(out.edi_after_pickup, 0);
    assert_eq!(out.result, 0);

    // 拾取非零且矩形不命中：尾 0 不覆写，拾取值原样返回。
    let out = worldframe::world_pickup_dispatch(&open, p, miss, |_| 9, |_, _| 0);
    assert_eq!(out.result, 9);
}

/// 回调次数/次序/坐标：站序与实参逐位对拍。
#[test]
fn s9_call_order_count_and_coords() {
    let p = worldframe::WorldPickupPoint {
        u: 0.125,
        v: -0.375,
    };
    let g = wf_gate(-1.0, -1.0, 1.0, 1.0);
    let open = worldframe::WorldFrameInputState {
        throttle_acc: 0.2,
        ..Default::default()
    };
    let log = std::cell::RefCell::new(Vec::new());
    let out = worldframe::world_pickup_dispatch(
        &open,
        p,
        g,
        |pt| {
            log.borrow_mut().push(("pickup", pt.u, pt.v));
            0
        },
        |pt, gate| {
            log.borrow_mut().push(("tail", pt.u, pt.v));
            u32::from(gate.hit(pt))
        },
    );
    assert_eq!(
        *log.borrow(),
        vec![("pickup", p.u, p.v), ("tail", p.u, p.v)],
        "拾取先于尾查询，坐标同源"
    );
    assert_eq!(
        out.steps,
        vec![
            worldframe::WorldPickupStep::LayoutRect,
            worldframe::WorldPickupStep::ThrottleGate,
            worldframe::WorldPickupStep::Pickup,
            worldframe::WorldPickupStep::TailRect
        ]
    );

    // 门关：仅尾查询一次（拾取零调用）。
    let closed = worldframe::WorldFrameInputState::default();
    let log2 = std::cell::RefCell::new(Vec::new());
    let _ = worldframe::world_pickup_dispatch(
        &closed,
        p,
        g,
        |pt| {
            log2.borrow_mut().push(("pickup", pt.u, pt.v));
            0
        },
        |pt, _| {
            log2.borrow_mut().push(("tail", pt.u, pt.v));
            0
        },
    );
    assert_eq!(*log2.borrow(), vec![("tail", p.u, p.v)]);
}
