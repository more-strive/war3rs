//! MENU-EV3 三件消费套件之三（MENU-S34TRANS-W·menu 台账 R519，2026-12-20）。
//!
//! 权威面＝`docs/evidence/e0244.md` 勘误节 L200 后半句「§S3/S4 逐体指令表
//! 未逐句落产品面」（R518 位形刀消费注记沿留①点名转录面域窗兑现）；产品面
//! ＝`game_input::router_arms::instr_table` 站级指令表转录层。
//!
//! 预期值全部**机械解析**自两份取证摘要（R518 动前对合同款，blob 真身哈希）：
//! - `evidence/summaries/e0244b-menu-ev3-static.txt`（39/39；§S1 体界＋
//!   §S3 七站＋§S4 五站）；
//! - `evidence/summaries/e0244b-menu-ev3-emu.txt`（30/30；§E2 bits0 两形＋
//!   §E3 bits=1 九行主派＋sec_* 位形 got 派发序）。
//!
//! 模型来源＝`evidence/parsers/probe_e0244b_menu_ev3_{static,emu}.py`（零桥
//! capstone＋uc_emu32·cdba4aab9 在档）。消费窗零 REA job 零 War3.exe 零
//! 视觉判读；站址/链形/槽/参形不手推——本套件把产品转录表与摘要断言行逐行
//! 机械对表，并把位形层（R518）与交叉面常量（input_targets 写站登记／
//! frame_slot14 HUD 语义名域）join 钉死。

mod common;

use std::path::Path;

use common::sha256;
use war3::game_hud::frame_slot14 as s14;
use war3::game_input::input_targets as it;
use war3::game_input::router_arms as ra;
use war3::game_input::router_arms::instr_table as itab;

// ─────────────────────────
// 摘要身份钉（LF 归一；blob 真身哈希＝勘误节 L190/R518 登记值）
// ─────────────────────────

const SUMMARY_STATIC: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0244b-menu-ev3-static.txt"
);
const SUMMARY_EMU: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0244b-menu-ev3-emu.txt"
);
const SUMMARY_STATIC_SHA256_LF: &str =
    "7faec8dbac5ef0cf79063d3b4708849808d744d440da2cb94e4bee81ef056706";
const SUMMARY_EMU_SHA256_LF: &str =
    "a3f75d1944cedc596e616810a66b4eabfb292264c0cd0b1f43817bd64b2e6dba";

fn load_summary_lf(path: &str) -> String {
    let bytes = std::fs::read(Path::new(path)).expect("read summary");
    let lf: Vec<u8> = bytes.into_iter().filter(|&b| b != b'\r').collect();
    String::from_utf8(lf).expect("summary utf8")
}

fn sha256_lf(path: &str) -> String {
    let bytes = std::fs::read(Path::new(path)).expect("read summary");
    let lf: Vec<u8> = bytes.into_iter().filter(|&b| b != b'\r').collect();
    sha256(&lf).iter().map(|b| format!("{b:02x}")).collect()
}

/// `anchor` 对应的 §S3/§S4 断言行（`[PASS] anchor：desc`）。
fn s34_line<'a>(s: &'a str, anchor: &str) -> &'a str {
    let needle = format!("[PASS] {anchor}：");
    s.lines()
        .find(|l| l.contains(&needle))
        .unwrap_or_else(|| panic!("§S3/S4 断言行未找到：{anchor}"))
}

/// 断言行首个 `＝`（全角）后段＝站转录体（与产品 [`itab::Station::desc`]
/// 首个 `＝` 后段对表；desc 无 `＝` 时整段对表——S4.reload 无名前缀形）。
fn station_body(line: &str) -> &str {
    line.split_once('＝')
        .map(|(_, b)| b)
        .expect("断言行含全角＝")
}

fn station_body_of_desc(desc: &str) -> &str {
    desc.split_once('＝').map(|(_, b)| b).unwrap_or(desc)
}

/// 断言行站址（首个 `0x6f` 六位十六进制）。
fn s34_site(line: &str) -> u32 {
    let bytes = line.as_bytes();
    let mut i = 0;
    while i + 10 <= bytes.len() {
        if &bytes[i..i + 4] == b"0x6f" {
            let hex = &line[i + 2..i + 10];
            if hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                return u32::from_str_radix(hex, 16).expect("site hex");
            }
        }
        i += 1;
    }
    panic!("断言行无站址：{line}")
}

// ─────────────────────────
// 台架夹具（emu 三对象三值互异·ACT=0x10000550＝§E3 行「保持 0x10000550」）
// ─────────────────────────

const CAP: u32 = 0x1000_0330;
const ACT: u32 = 0x1000_0550;
const TAKE: u32 = 0x1000_0440;

fn ev(code: u32, new_bits: u32) -> ra::InputEventSnapshot {
    let mut body = [0u32; 12];
    body[1] = code;
    body[5] = new_bits;
    ra::InputEventSnapshot { body }
}

fn targets(c: Option<u32>, a: Option<u32>, t: Option<u32>) -> ra::InputTargets {
    ra::InputTargets {
        capture: c,
        active: a,
        takeover: t,
    }
}

fn combo_targets(combo: &str) -> ra::InputTargets {
    targets(
        combo.contains('C').then_some(CAP),
        combo.contains('A').then_some(ACT),
        combo.contains('T').then_some(TAKE),
    )
}

fn bool_targets(c: bool, a: bool, t: bool) -> ra::InputTargets {
    targets(c.then_some(CAP), a.then_some(ACT), t.then_some(TAKE))
}

/// 派发来源→emu 摘要名（CAP/ACT/TAKE）。
fn src_name(s: ra::DispatchSource) -> &'static str {
    match s {
        ra::DispatchSource::Capture => "CAP",
        ra::DispatchSource::Active => "ACT",
        ra::DispatchSource::Takeover => "TAKE",
    }
}

// ─────────────────────────
// ① 摘要身份＋§S1 体界 join
// ─────────────────────────

#[test]
fn summary_identity_and_s1_body_extents() {
    assert_eq!(
        sha256_lf(SUMMARY_STATIC),
        SUMMARY_STATIC_SHA256_LF,
        "static 摘要"
    );
    assert_eq!(sha256_lf(SUMMARY_EMU), SUMMARY_EMU_SHA256_LF, "emu 摘要");
    // §S1 体界（c8 len=99／c9 len=118——本套件只取界，sha256 钉登记面＝
    // menu_misc_ev3_consume1 BODIES，不复制）。
    let s = &load_summary_lf(SUMMARY_STATIC);
    let l8 = s34_line(s, "S1.FUN_6f09bb60_c8");
    let l9 = s34_line(s, "S1.FUN_6f09bcc0_c9");
    assert!(l8.contains("len=99"), "S1 c8 体长行");
    assert!(l9.contains("len=118"), "S1 c9 体长行");
    assert_eq!(itab::C8_BODY, 0x6f09_bb60);
    assert_eq!(itab::C8_BODY_LEN, 99);
    assert_eq!(itab::C9_BODY, 0x6f09_bcc0);
    assert_eq!(itab::C9_BODY_LEN, 118);
    assert_eq!(ra::helpers::FN_C8_GUARD, itab::C8_BODY);
    assert_eq!(ra::helpers::FN_C9_PRESS, itab::C9_BODY);
}

// ─────────────────────────
// ② §S3/§S4 断言行逐行对表（站址＋站转录体逐字节）
// ─────────────────────────

#[test]
fn s34_station_tables_line_join() {
    let s = &load_summary_lf(SUMMARY_STATIC);
    // 断言行计数＝表行数（表不缺行不添行）。
    let c9_lines: Vec<&str> = s.lines().filter(|l| l.contains("[PASS] S3.")).collect();
    let c8_lines: Vec<&str> = s.lines().filter(|l| l.contains("[PASS] S4.")).collect();
    assert_eq!(
        c9_lines.len(),
        itab::C9_STATIONS.len(),
        "§S3 行数＝c9 表行数"
    );
    assert_eq!(
        c8_lines.len(),
        itab::C8_STATIONS.len(),
        "§S4 行数＝c8 表行数"
    );
    for table in [&itab::C9_STATIONS[..], &itab::C8_STATIONS[..]] {
        for st in table {
            let line = s34_line(s, st.anchor);
            assert_eq!(s34_site(line), st.site, "{} 站址", st.anchor);
            assert_eq!(
                station_body_of_desc(st.desc),
                station_body(line),
                "{} 站转录体逐字节",
                st.anchor
            );
        }
    }
    // 摘要行序＝表站序（双序恒等——站序转录不重排）。
    let want_order_c9 = [
        "S3.chain1",
        "S3.primary",
        "S3.gate",
        "S3.sec94",
        "S3.chain2",
        "S3.clear",
        "S3.sec98",
    ];
    for (st, want) in itab::C9_STATIONS.iter().zip(want_order_c9) {
        assert_eq!(st.anchor, want, "c9 站序");
    }
    let want_order_c8 = [
        "S4.guard",
        "S4.act_gate",
        "S4.act_call",
        "S4.reload",
        "S4.chain",
    ];
    for (st, want) in itab::C8_STATIONS.iter().zip(want_order_c8) {
        assert_eq!(st.anchor, want, "c8 站序");
    }
}

// ─────────────────────────
// ③ 指令表×位形层 join（R518 行为面↔R519 站级面）
// ─────────────────────────

#[test]
fn s34_dispatch_facts_join_bitform() {
    // c9：主派/副派1/副派2 事实↔位形层字段（全 8 组合靶恒等）。
    let primary = &itab::C9_STATIONS[1].dispatch.unwrap();
    let sec94 = &itab::C9_STATIONS[3].dispatch.unwrap();
    let sec98 = &itab::C9_STATIONS[6].dispatch.unwrap();
    assert_eq!(primary.vt_off, 0x3c, "§S3.primary slot15");
    assert_eq!(primary.arg, ra::DispatchArg::EventPtr);
    assert_eq!(
        (sec94.target, sec94.vt_off, sec94.arg),
        (
            itab::DispatchTarget::FixedActive,
            0x94,
            ra::DispatchArg::None
        )
    );
    assert_eq!(
        (sec98.target, sec98.vt_off, sec98.arg),
        (
            itab::DispatchTarget::WinnerChain2,
            0x98,
            ra::DispatchArg::None
        )
    );
    for c in [None, Some(CAP)] {
        for a in [None, Some(ACT)] {
            for t in [None, Some(TAKE)] {
                let tg = targets(c, a, t);
                let d = ra::c9_dispatch(&ev(ra::mouse_codes::C9_PRESS, 0), &tg);
                match d.main.as_ref() {
                    Some(m) => {
                        assert_eq!(m.vtable_offset, primary.vt_off);
                        assert_eq!(Some(m.target), ra::resolve_target(&tg));
                    }
                    None => assert_eq!(ra::resolve_target(&tg), None, "全空＝无主派"),
                }
                if let Some(s1) = d.secondary1 {
                    assert_eq!(
                        (s1.target, s1.vtable_offset, s1.arg),
                        (ACT, 0x94, ra::DispatchArg::None)
                    );
                    assert_eq!(s1.source, ra::DispatchSource::Active, "副派1＝9d90 本体");
                }
                if let Some(s2) = d.secondary2 {
                    assert_eq!(s2.vtable_offset, sec98.vt_off);
                    assert_eq!(s2.arg, ra::DispatchArg::None);
                }
            }
        }
    }
    // c8：激活站/尾链事实↔位形层派发步（门开夹具＝00T）。
    let act_call = &itab::C8_STATIONS[2].dispatch.unwrap();
    let chain = &itab::C8_STATIONS[4].dispatch.unwrap();
    assert_eq!(
        (act_call.target, act_call.vt_off, act_call.arg),
        (
            itab::DispatchTarget::FixedTakeover,
            0x1c,
            ra::DispatchArg::Const1
        )
    );
    assert_eq!(chain.vt_off, 0x38, "§S4.chain slot14");
    let steps = ra::c8_dispatch_steps(&ev(ra::mouse_codes::C8_GUARD, 1), &combo_targets("0T"));
    assert_eq!(steps.len(), 2, "§E2 00T＝激活站先于主链站");
    assert_eq!(
        (steps[0].source, steps[0].vtable_offset, steps[0].arg),
        (
            ra::DispatchSource::Takeover,
            act_call.vt_off,
            ra::DispatchArg::Const1
        )
    );
    assert_eq!(
        (steps[1].source, steps[1].vtable_offset, steps[1].arg),
        (
            ra::DispatchSource::Takeover,
            chain.vt_off,
            ra::DispatchArg::EventPtr
        )
    );
    // WinnerChain1 靶恒等 resolve_target（主链序单源 join——位形层契约延续；
    // 全空＝空序＝resolve_target None）。
    for c in [None, Some(CAP)] {
        for a in [None, Some(ACT)] {
            for t in [None, Some(TAKE)] {
                let tg = targets(c, a, t);
                let steps = ra::c8_dispatch_steps(&ev(ra::mouse_codes::C8_GUARD, 1), &tg);
                match steps.last() {
                    Some(main) => {
                        assert_eq!(main.vtable_offset, chain.vt_off);
                        assert_eq!(Some(main.target), ra::resolve_target(&tg));
                    }
                    None => assert_eq!(ra::resolve_target(&tg), None, "全空＝空序"),
                }
            }
        }
    }
}

/// §S3.chain2「无 90 项」＝全 8 组合副派2 来源∈{捕获,接管者}（90 只在主链
/// 生效——emu §E3 sec_0AT 位形实证的表侧契约）。
#[test]
fn s34_chain2_form_no_active_90() {
    assert_eq!(
        itab::C9_STATIONS[4].chain,
        Some(itab::ChainForm::CaptureElseTakeover),
        "§S3.chain2 链形"
    );
    assert_eq!(
        itab::C9_STATIONS[0].chain,
        Some(itab::ChainForm::ThreeLevel),
        "§S3.chain1 链形"
    );
    assert_eq!(
        itab::C8_STATIONS[4].chain,
        Some(itab::ChainForm::ThreeLevel),
        "§S4.chain 链形（与四 helper 同构）"
    );
    for c in [false, true] {
        for a in [false, true] {
            for t in [false, true] {
                let d = ra::c9_dispatch(&ev(ra::mouse_codes::C9_PRESS, 0), &bool_targets(c, a, t));
                if let Some(s2) = d.secondary2 {
                    assert_ne!(
                        s2.source,
                        ra::DispatchSource::Active,
                        "链2 无 90 项（C={c} A={a} T={t}）"
                    );
                }
            }
        }
    }
}

// ─────────────────────────
// ④ emu §E3 got 派发序机械解析 join（含清站在派发序中的位）
// ─────────────────────────

/// `vt+N`（十进制或 0x 十六进制）→槽偏移；映射域＝§S3 三派发槽
/// {0x3c,0x94,0x98}。
fn vtdec_to_off(n: u32) -> u32 {
    match n {
        60 => 0x3c,
        148 => 0x94,
        152 => 0x98,
        other => panic!("§E3 vt 值域外：{other}"),
    }
}

fn parse_vt(vt: &str) -> u32 {
    if let Some(hex) = vt.strip_prefix("0x") {
        u32::from_str_radix(hex, 16).expect("vt hex")
    } else {
        vt.parse::<u32>().expect("vt 十进制")
    }
}

/// emu 行 `（got A vt+n→B vt+m→…）` 派发序解析（无 got 段＝空序）。
fn parse_got(line: &str) -> Vec<(&str, u32)> {
    let Some(i) = line.find("（got ") else {
        return Vec::new();
    };
    let start = i + "（got ".len();
    let end = line[start..].find('）').expect("got 段收尾") + start;
    line[start..end]
        .split('→')
        .map(|tok| {
            let (name, vt) = tok
                .split_once(" vt+")
                .unwrap_or_else(|| panic!("got 段 token 形：{tok}"));
            (name, vtdec_to_off(parse_vt(vt)))
        })
        .collect()
}

/// emu bits=1 行 `主派=CAP vt+0x3c`（或 `主派=无`）主派解析。
fn parse_main(line: &str) -> Vec<(&str, u32)> {
    let i = line.find("主派=").expect("主派段") + "主派=".len();
    let rest = &line[i..];
    let end = rest.find('；').unwrap_or(rest.len());
    let tok = &rest[..end];
    if tok == "无" {
        return Vec::new();
    }
    let (name, vt) = tok
        .split_once(" vt+")
        .unwrap_or_else(|| panic!("主派 token 形：{tok}"));
    vec![(name, vtdec_to_off(parse_vt(vt)))]
}

/// 位形层可观测派发序（清站非虚调用不在 got 序；sec94→sec98 顺序＝emu got 序）。
fn observable(d: &ra::C9Dispatch) -> Vec<(&'static str, u32)> {
    [
        d.main.as_ref(),
        d.secondary1.as_ref(),
        d.secondary2.as_ref(),
    ]
    .into_iter()
    .flatten()
    .map(|s| (src_name(s.source), s.vtable_offset))
    .collect()
}

#[test]
fn s34_emu_sec_rows_got_sequence_join() {
    let s = &load_summary_lf(SUMMARY_EMU);
    // sec_* 四行：got 序↔c9_dispatch 可观测派发序（清站夹在 sec94 求解后、
    // sec98 前——got 序只列虚调用，清站副作用单独断言）。
    for (combo, clear_want) in [
        ("sec_CAT", true),
        ("sec_0AT", true),
        ("sec_0A0", true),
        ("sec_C0T", false),
    ] {
        let line = s34_line(s, &format!("E3.c9.{combo}"));
        let want = parse_got(line);
        let letters = combo.trim_start_matches("sec_");
        let d = ra::c9_dispatch(&ev(ra::mouse_codes::C9_PRESS, 0), &combo_targets(letters));
        assert_eq!(observable(&d), want, "E3.c9.{combo} got 派发序");
        assert_eq!(
            d.clear_active_station, clear_want,
            "E3.c9.{combo} 清站副作用（副派路径恒执行·sec_C0T 整段不执行）"
        );
    }
    // sec94 派发槽＝got vt+148↔§S3.sec94 0x94（十进制↔十六进制交叉）。
    assert_eq!(
        vtdec_to_off(148),
        itab::C9_STATIONS[3].dispatch.unwrap().vt_off
    );
    assert_eq!(
        vtdec_to_off(60),
        itab::C9_STATIONS[1].dispatch.unwrap().vt_off
    );
    assert_eq!(
        vtdec_to_off(152),
        itab::C9_STATIONS[6].dispatch.unwrap().vt_off
    );
}

#[test]
fn s34_emu_bits1_rows_main_join() {
    let s = &load_summary_lf(SUMMARY_EMU);
    // bits=1 九行：主派=…（或 无）↔c9_dispatch 主派；副派整段跳过（含清站）。
    for combo in ["CAT", "CA0", "C0T", "C00", "0AT", "0A0", "00T", "000"] {
        let line = s34_line(s, &format!("E3.c9.{combo}"));
        assert!(line.contains("bits=1"), "行 {combo} 应为 bits=1 形");
        assert!(line.contains("副派整段跳过（含清站）"), "行 {combo} 跳过句");
        let want = parse_main(line);
        let d = ra::c9_dispatch(&ev(ra::mouse_codes::C9_PRESS, 1), &combo_targets(combo));
        assert_eq!(observable(&d), want, "E3.c9.{combo} bits=1 主派");
        assert!(
            d.secondary1.is_none() && d.secondary2.is_none() && !d.clear_active_station,
            "E3.c9.{combo} 副派整段（含清站）不执行"
        );
    }
    // allzero：三全局全零 →零派发（无 got 段；产品空转）。
    let line = s34_line(s, "E3.c9.allzero");
    assert!(line.contains("零派发"));
    let d = ra::c9_dispatch(&ev(ra::mouse_codes::C9_PRESS, 0), &combo_targets("000"));
    assert_eq!(observable(&d), Vec::<(&str, u32)>::new());
}

// ─────────────────────────
// ⑤ 交叉面 join（写站登记面／HUD 同址异名域／守卫公式）
// ─────────────────────────

#[test]
fn s34_cross_face_joins() {
    // 清站↔input_targets 写站登记面（9d90 三站之第二站）。
    assert_eq!(itab::C9_STATIONS[5].site, 0x6f09_bd16);
    assert_eq!(itab::C9_STATIONS[5].site, it::ACTIVE_CLEAR_HELPER_SITE);
    assert_eq!(itab::C9_BODY, it::FN_ACTIVE_CLEAR_HELPER);
    // c8 体↔HUD 派发体（同体 FUN_6f09bb60 双面转录——E-0333 HUD 语义名域）。
    assert_eq!(itab::C8_BODY, s14::DISPATCH_BODY_VA);
    // 三全局同址异名域：捕获[9d80]／活动控件[9d90]／接管者[9d8c]。
    assert_eq!(ra::GLOBAL_CAPTURE, s14::FOCUS_FRAME_VA);
    assert_eq!(ra::GLOBAL_ACTIVE, s14::FOCUS_PRIORITY_FRAME_VA);
    assert_eq!(ra::GLOBAL_TAKEOVER, s14::CAPTURED_FRAME_VA);
    // 事件域偏移与激活/尾链槽偏移同址。
    assert_eq!(itab::EVT_BITS_OFF, s14::EVT_MASK_OFF as u32);
    assert_eq!(itab::EVT_NEW_BITS_OFF, s14::EVT_MASK2_OFF as u32);
    assert_eq!(
        itab::C8_STATIONS[2].dispatch.unwrap().vt_off,
        s14::CAPTURED_NOTIFY_VT_OFF as u32
    );
    assert_eq!(
        itab::C8_STATIONS[4].dispatch.unwrap().vt_off,
        s14::SLOT14_VT_OFF as u32
    );
    // 守卫公式↔HUD mask_gate_open（同公式异名域——两面均＝new & !bits==0
    // 守卫开；取值域穷举对拍恒等）。
    let vals = [
        0u32,
        1,
        2,
        3,
        0x0f,
        0x10,
        0xff,
        0x100,
        0xffff,
        0x8000_0000,
        0xffff_ffff,
        0xa5a5_a5a5,
    ];
    for &bits in &vals {
        for &new_bits in &vals {
            assert_eq!(
                itab::guard_open(bits, new_bits),
                s14::mask_gate_open(bits, new_bits),
                "guard_open({bits:#x},{new_bits:#x})↔mask_gate_open"
            );
        }
    }
    // 守卫公式↔文本层 route_mouse c8 臂（新按⊆已按才派发）。
    let tg = targets(None, Some(ACT), None);
    let mut bad = ev(ra::mouse_codes::C8_GUARD, 0b10);
    bad.body[4] = 0b01; // [事件+0x14] 钮掩码
    assert!(!itab::guard_open(0b01, 0b10));
    assert!(matches!(
        ra::route_mouse(&bad, ra::GATE_MOUSE, &tg),
        ra::MouseDispatch::Noted { .. }
    ));
    let mut good = ev(ra::mouse_codes::C8_GUARD, 0b01);
    good.body[4] = 0b01;
    assert!(itab::guard_open(0b01, 0b01));
    assert!(matches!(
        ra::route_mouse(&good, ra::GATE_MOUSE, &tg),
        ra::MouseDispatch::GuardArm { .. }
    ));
    // c8 激活门三连（[9d90]==0 ∧ [e+0x18]≠0 ∧ [9d8c]≠0）↔§S4.act_gate 站在表。
    assert_eq!(itab::C8_STATIONS[1].anchor, "S4.act_gate");
    assert!(ra::c8_activation_gate(
        &ev(ra::mouse_codes::C8_GUARD, 1),
        &targets(None, None, Some(TAKE))
    ));
    assert!(!ra::c8_activation_gate(
        &ev(ra::mouse_codes::C8_GUARD, 1),
        &targets(None, Some(ACT), Some(TAKE))
    ));
    // §E2 bits0（[事件+0x18]==0 →激活支不触发直派主链）位形面站侧再对拍。
    let steps = ra::c8_dispatch_steps(&ev(ra::mouse_codes::C8_GUARD, 0), &combo_targets("0T"));
    assert_eq!(steps.len(), 1, "§E2 bits0＝无激活支");
    assert_eq!(steps[0].vtable_offset, 0x38);
}
