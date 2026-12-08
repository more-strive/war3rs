//! HUD-EV7 契约 G1–G5 消费验收（E-0333 增补（HUD-EV7）；HUD-W8 纯消费
//! 写码窗，2026-12-08；零 REA job、零 War3.exe 启动/attach、零运行期探
//! 针、零新 E-ID）。
//!
//! 预期值机械解析源＝`evidence/summaries/e0333h-hud-ev7-{static,emu}.txt`
//! （LF 归一 sha256 身份钉）＋`evidence/parsers/probe_e0333h_hud_ev7_emu.py`
//! （S1 73 项 OUT_SEQ＝执行台导出）＋`evidence/summaries/e0333g-hud-ev6-
//! static.txt`（§3 Draw 钉序＝子序列对拍源）；站钉/向量逐行解析不手抄。

#![allow(dead_code)]

use std::path::Path;

use war3::game_hud::aunp_factory as af;
use war3::game_hud::frame_chain as fc;
use war3::game_hud::frame_slot14 as s14;
use war3::game_hud::minimap::draw as dr;
use war3::game_hud::minimap::Mat3;
use war3::game_hud::panel_ctrl as pc;

const EVIDENCE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../evidence");
/// 仓库根（详情档基点——evidence/ 与 docs/ 同根）。
const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
const STATIC_SUMMARY: &str = "summaries/e0333h-hud-ev7-static.txt";
const EMU_SUMMARY: &str = "summaries/e0333h-hud-ev7-emu.txt";
const EMU_PROBE: &str = "parsers/probe_e0333h_hud_ev7_emu.py";
const EV6_SUMMARY: &str = "summaries/e0333g-hud-ev6-static.txt";
/// E-0333 详情档（通道写站点表/K17 语义行的注册源——两摘要不载）。
const EV7_DOC: &str = "docs/evidence/e0333.md";
/// EV7 两摘要 LF 归一 sha256（登记值）。
const EV7_STATIC_SHA: &str = "b92597f23f07ad5abacec3d21d369a050371d7dfd0358d14312c14cdbeaf96c7";
const EV7_EMU_SHA: &str = "ebf464413d8369a866bf59aeeca12a313918ed1eec4fd85f19e82dff468f782a";
/// EV6 摘要 LF 归一 sha256（e0333g 套件同钉＝§3 钉序对拍源身份）。
const EV6_SUMMARY_SHA: &str = "04083f2ab88f2d58ec3a835fbd77c2073fe67cbeff6a1d68f403d3dff0e19504";

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

fn sha256_lf(b: &[u8]) -> String {
    let mut lf = b.to_vec();
    lf.retain(|&c| c != b'\r');
    hex(&common::sha256(&lf))
}

fn read(rel: &str) -> Vec<u8> {
    let p = Path::new(EVIDENCE).join(rel);
    match std::fs::read(&p) {
        Ok(b) => b,
        Err(e) => panic!("证据件缺失（语料门不静默绿）：{} — {}", p.display(), e),
    }
}

fn lines_of(rel: &str) -> Vec<String> {
    String::from_utf8_lossy(&read(rel))
        .lines()
        .map(|l| l.to_string())
        .collect()
}

/// E-0333 详情档行（通道站点表/K17 语义行解析源）。
fn doc_lines() -> Vec<String> {
    let p = Path::new(ROOT).join(EV7_DOC);
    match std::fs::read(&p) {
        Ok(b) => String::from_utf8_lossy(&b)
            .lines()
            .map(|l| l.to_string())
            .collect(),
        Err(e) => panic!("详情档缺失：{} — {}", p.display(), e),
    }
}

/// 取含 `needle` 的首行（缺失即 panic＝钉不静默）。
fn pin<'a>(lines: &'a [String], needle: &str) -> &'a str {
    lines
        .iter()
        .find(|l| l.contains(needle))
        .map(|l| l.as_str())
        .unwrap_or_else(|| panic!("摘要缺钉：{}", needle))
}

/// 行内十六进制串解析（`0x` 前缀）。
fn hx(s: &str) -> u32 {
    let t = s.trim().trim_start_matches("0x");
    u32::from_str_radix(t, 16).unwrap_or_else(|e| panic!("非十六进制 {}：{}", s, e))
}

/// 行内列表段定位（锚＝「实测 [」；缺锚回退行内首个中括号——基体行
/// 「mov eax,[ecx]」等指令括号会干扰裸首个中括号取段）。
fn bracket_seg(line: &str) -> &str {
    match line.find("实测 [") {
        Some(p) => &line[p + "实测 ".len()..],
        None => {
            &line[line
                .find('[')
                .unwrap_or_else(|| panic!("行缺列表：{}", line))..]
        }
    }
}

/// `['0x..', '0x..']` 形列表机械抽取（收口＝段内末个 `]`——内嵌 `[ecx]`
/// 形指令文本的首个 `]` 会提前截断）。
fn bracket_hex_list(line: &str) -> Vec<u32> {
    let seg = bracket_seg(line);
    let b = seg
        .rfind(']')
        .unwrap_or_else(|| panic!("列表未闭合：{}", line));
    seg[1..b]
        .split(',')
        .filter_map(|t| {
            let t = t.trim().trim_matches('\'').trim();
            t.starts_with("0x").then(|| hx(t))
        })
        .collect()
}

/// `['-50.0', '50.0', ...]` 浮点列表机械抽取（U+2212 归一）。
fn bracket_f32_list(line: &str) -> Vec<f32> {
    let line = line.replace('−', "-");
    let seg = bracket_seg(&line);
    let b = seg
        .rfind(']')
        .unwrap_or_else(|| panic!("列表未闭合：{}", line));
    seg[1..b]
        .split(',')
        .filter_map(|t| {
            let t = t.trim().trim_matches('\'').trim();
            (!t.is_empty() && t.contains('.')).then(|| t.parse::<f32>().unwrap())
        })
        .collect()
}

/// `['push ebp', ...]` 串列表机械抽取（按 `', '` 引号界切分——指令文本
/// 自带逗号，如「mov ebp, esp」）。
fn bracket_str_list(line: &str) -> Vec<String> {
    let seg = bracket_seg(line);
    let b = seg
        .rfind(']')
        .unwrap_or_else(|| panic!("列表未闭合：{}", line));
    seg[1..b]
        .split("', '")
        .map(|t| t.trim().trim_matches('\'').trim().to_string())
        .filter(|t| !t.is_empty())
        .collect()
}

/// fixture 行 z 集 `z={0,0.5,-0.5}` 机械抽取（U+2212 已归一）。
fn z_set(line: &str) -> Option<Vec<f32>> {
    let a = line.find("z={")?;
    let b = line[a..].find('}')? + a;
    Some(
        line[a + 3..b]
            .split(',')
            .map(|t| t.trim().parse::<f32>().unwrap())
            .collect(),
    )
}

/// `＝总 N（实测 M）` 实测数机械抽取。
fn measured_total(line: &str) -> u32 {
    let needle = "（实测 ";
    let p = line
        .rfind(needle)
        .unwrap_or_else(|| panic!("行缺实测数：{}", line));
    let rest = &line[p + needle.len()..];
    let d: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    d.parse()
        .unwrap_or_else(|e| panic!("实测数非数字：{}（{}）", line, e))
}

/// 探针 OUT_SEQ（73 项 S1 实测全序）机械抽取。
fn out_seq() -> Vec<u32> {
    let text = String::from_utf8_lossy(&read(EMU_PROBE)).to_string();
    let start = text
        .find("OUT_SEQ = [")
        .unwrap_or_else(|| panic!("探针缺 OUT_SEQ"));
    let rest = &text[start..];
    let end = rest.find(']').unwrap_or_else(|| panic!("OUT_SEQ 未闭合"));
    rest["OUT_SEQ = [".len()..end]
        .split(',')
        .filter(|t| !t.trim().is_empty())
        .map(|t| hx(t.trim()))
        .collect()
}

/// EV6 §3 Draw 钉序目标序列机械抽取（e0333g 摘要 §3 内 `含「call 0x..」`
/// 直接调用行，按行序）。
fn ev6_pin_targets() -> Vec<u32> {
    let lines = lines_of(EV6_SUMMARY);
    let mut in3 = false;
    let mut out = Vec::new();
    for l in &lines {
        if l.starts_with("§3 ") {
            in3 = true;
            continue;
        }
        if in3 && l.starts_with("§4 ") {
            break;
        }
        if in3 {
            if let Some(rest) = l.strip_prefix("PASS 0x") {
                if let Some(p) = rest.find("含「call 0x") {
                    let after = &rest[p + "含「call 0x".len()..];
                    let end = after
                        .find('」')
                        .unwrap_or_else(|| panic!("EV6 钉行未闭合：{}", l));
                    out.push(hx(&after[..end]));
                }
            }
        }
    }
    out
}

fn is_subsequence(needle: &[u32], hay: &[u32]) -> bool {
    let mut it = hay.iter();
    needle.iter().all(|&x| it.any(|&y| y == x))
}

// ═══════════════════════ 身份钉 ═══════════════════════

#[test]
fn ev7_identity_pins() {
    let s = read(STATIC_SUMMARY);
    assert_eq!(sha256_lf(&s), EV7_STATIC_SHA, "EV7 static 摘要 LF sha256");
    let e = read(EMU_SUMMARY);
    assert_eq!(sha256_lf(&e), EV7_EMU_SHA, "EV7 emu 摘要 LF sha256");
    assert_eq!(
        sha256_lf(&read(EV6_SUMMARY)),
        EV6_SUMMARY_SHA,
        "EV6 摘要 LF sha256"
    );
    let sl = lines_of(STATIC_SUMMARY);
    assert!(pin(&sl, "断言合计：202 PASS / 0 FAIL").contains("202"));
    let el = lines_of(EMU_SUMMARY);
    assert!(pin(&el, "断言合计：30 PASS / 0 FAIL").contains("30"));
    // Draw 整函数钉（emu §1）与深体真体钉（static §1）。
    assert!(pin(&el, "FUN_6f3a3120 整函数钉 837 条 sha16=2071ec7cf82fb960").contains("837"));
    assert!(pin(&sl, "FUN_6f3655d0 整函数钉 1403 条 sha16=1448c7243e482bce").contains("1403"));
    // T 常量像内值。
    assert!(!pin(&el, "T 常量 [0x6fb69bac] 原像＝1.0f").is_empty());
}

// ═══════════════════════ G1 槽14 双进入形 ═══════════════════════

#[test]
fn g1_station_pins() {
    let sl = lines_of(STATIC_SUMMARY);
    // 基体 thunk 5 条（实测列表与产品常量逐条对拍）。
    let base_line = pin(&sl, "基体 FUN_6f09ba20＝5 条 thunk");
    let got = bracket_str_list(base_line);
    assert_eq!(got.len(), 5, "基体 thunk 条数");
    for (i, g) in got.iter().enumerate() {
        assert_eq!(*g, s14::BASE_BODY_THUNK[i], "基体 thunk[{}]", i);
    }
    // 87 表共享＋覆写类不在共享集。
    assert!(!pin(&sl, "槽14 共享：.rdata 站恰 87、CFrame 基表＝0x6f95a760").is_empty());
    assert!(!pin(&sl, "覆写类（CMinimap/CWorldFrameWar3 等）不在共享集").is_empty());
    // thunk 带三形。
    assert!(!pin(&sl, "捕获覆盖形（0x6f09ba50 族）＝mov eax,[0x6fbb9d84]").is_empty());
    assert!(!pin(&sl, "焦点链体 FUN_6f09b7e0＝[esi+0x2c] 门").is_empty());
    // 覆写体先行。
    assert!(!pin(&sl, "0x6f3a2e3d 含「call 0x6f09ba20」").is_empty());
    assert!(!pin(&sl, "基体 E8 callers＝覆写体集").is_empty());
    // 单帧派发七站。
    for (site, ins) in [
        ("0x6f09bb67", "mov eax, dword ptr [esi + 0x14]"),
        ("0x6f09bb6d", "not eax"),
        ("0x6f09bb90", "call dword ptr [eax + 0x1c]"),
        ("0x6f09bb9e", "mov ecx, dword ptr [0x6fbb9d80]"),
        ("0x6f09bbac", "cmovne ecx, eax"),
        ("0x6f09bbb6", "call dword ptr [eax + 0x38]"),
        ("0x6f09bbb9", "mov eax, 1"),
    ] {
        let needle = format!("{} 含「{}」", site, ins);
        assert!(!pin(&sl, &needle).is_empty(), "缺钉 {}", needle);
    }
    assert!(!pin(&sl, "派发体唯一调用方＝FUN_6f09b490").is_empty());
    // 树走查六站。
    for (site, ins) in [
        ("0x6f0b8006", "call 0x6f058560"),
        ("0x6f0b801e", "movdqu xmmword ptr [ebx + 0x8d4], xmm0"),
        ("0x6f0b8048", "mov dword ptr [ebx + 0x168], 1"),
        ("0x6f0b8073", "call dword ptr [eax + 0x38]"),
        ("0x6f0b8091", "mov dword ptr [ebx + 0x16c], edi"),
        ("0x6f0b809d", "call dword ptr [eax + 0x60]"),
    ] {
        let needle = format!("{} 含「{}」", site, ins);
        assert!(!pin(&sl, &needle).is_empty(), "缺钉 {}", needle);
    }
    assert!(!pin(&sl, "树走查环＝[ebx+0x8ac] 子帧数组").is_empty());
    assert!(!pin(&sl, "树走查体唯一调用方＝FUN_6f0b8470").is_empty());
    // K14 改写（G1 两形依据）。
    assert!(!pin(&sl, "K14 裁决：29 站中 CFrame 域宿主").is_empty());
    // 产品锚与 whole 钉条数对拍（static §1）。
    assert!(pin(&sl, "FUN_6f09bb60 整函数钉 38 条").contains("38"));
    assert!(pin(&sl, "FUN_6f0b7fd0 整函数钉 85 条").contains("85"));
    assert!(pin(&sl, "FUN_6f09b490 整函数钉 282 条").contains("282"));
    assert!(pin(&sl, "FUN_6f09b7e0 整函数钉 38 条").contains("38"));
}

#[test]
fn g1_behavior_vectors() {
    // 覆写形＝基体先行、返非零即出。
    assert_eq!(s14::override_form_base_first(1, 7), 1);
    assert_eq!(s14::override_form_base_first(0, 7), 7);
    assert_eq!(s14::override_form_base_first(0, 0), 0);
    // 单帧派发计划：捕获通知＝捕获帧；焦点链 cmovne 优先覆写缺省。
    let plan = s14::dispatch_single_plan(Some(0xaabb), Some(0x1111), Some(0x2222));
    assert_eq!(plan.captured_notify, Some(0xaabb));
    assert_eq!(plan.dispatch_target, Some(0x2222));
    let plan2 = s14::dispatch_single_plan(None, Some(0x1111), None);
    assert_eq!(plan2.captured_notify, None);
    assert_eq!(plan2.dispatch_target, Some(0x1111));
    // 恒返 1。
    assert_eq!(s14::DISPATCH_RETURN, 1);
    // 树走查：返非零断（edi=命中帧）＋命中写＋旧焦点通知。
    let mut host = s14::TreeWalkHost {
        children: vec![0x10, 0x20, 0x30],
        old_hit_frame: Some(0x99),
    };
    let log = s14::tree_walk(&mut host, |c| if c == 0x30 { 5 } else { 0 });
    assert!(log.preprocessed && log.event_copied && log.flag_set);
    assert_eq!(
        log.dispatched,
        vec![(0x10, 0), (0x20, 0), (0x30, 5)],
        "逐子帧序（返非零断于第三）"
    );
    assert_eq!(log.hit_frame, Some(0x30));
    assert_eq!(log.hit_written, Some(0x30));
    assert_eq!(log.old_focus_notified, Some(0x99), "旧焦点 slot24 通知站");
    assert_eq!(host.old_hit_frame, Some(0x30), "命中帧写 [+0x16c] 后域更新");
    // 无命中：环走完。
    let mut host2 = s14::TreeWalkHost {
        children: vec![0x1, 0x2],
        old_hit_frame: None,
    };
    let log2 = s14::tree_walk(&mut host2, |_| 0);
    assert_eq!(log2.dispatched.len(), 2);
    assert_eq!(log2.hit_frame, None);
    assert_eq!(log2.hit_written, None);
    assert_eq!(log2.old_focus_notified, None);
    // 首个即命中：断环。
    let mut host3 = s14::TreeWalkHost {
        children: vec![0x5, 0x6],
        old_hit_frame: None,
    };
    let log3 = s14::tree_walk(&mut host3, |c| if c == 0x5 { 3 } else { 0 });
    assert_eq!(log3.dispatched, vec![(0x5, 3)], "返非零断＝环不走后续");
}

// ═══════════════════════ G2 'AUnP' 创建链五站 ═══════════════════════

#[test]
fn g2_station_pins() {
    let sl = lines_of(STATIC_SUMMARY);
    // 站① CRT init。
    assert!(!pin(
        &sl,
        "站1 CRT 初始化：FUN_6f010c00 挂 .rdata 初始化表站 0x6f95002c"
    )
    .is_empty());
    assert!(!pin(&sl, "0x6f010c07 含「mov ecx, 0x6fbea8b8」").is_empty());
    assert!(!pin(
        &sl,
        "0x6f010c16 含「mov dword ptr [0x6fbea8b4], 0x6fa175e4」"
    )
    .is_empty());
    // 站② boot 注册。
    assert!(!pin(&sl, "0x6f58c430 含「push 0x6fbea8b4」").is_empty());
    assert!(!pin(&sl, "0x6f58c441 含「call 0x6f0308c0」").is_empty());
    assert!(!pin(&sl, "站6 boot 带调用方＝FUN_6f1c1cb0/FUN_6f1ce5d0").is_empty());
    assert!(!pin(&sl, "站6 子带 FUN_6f4692b0 唯一调用方＝FUN_6f1c9460 带").is_empty());
    assert!(!pin(&sl, "站6 FUN_6f1c9460＝纯 call 带").is_empty());
    // 站③ 工厂身份。
    assert!(!pin(
        &sl,
        "站2 工厂身份：vt 0x6fa175e4 RTTI=.?AV?$InstanceGenerator@VCAbilityUpgradeInProgress@@@@"
    )
    .is_empty());
    let slots_line = pin(&sl, "站2 工厂三槽＝create/destroy/recycle");
    assert!(
        slots_line.contains("0x6f575180")
            && slots_line.contains("0x6f56c590")
            && slots_line.contains("0x6f567770")
    );
    assert!(!pin(&sl, "站3 单例槽 getter FUN_6f57c8a0").is_empty());
    // 站④ create 体。
    assert!(!pin(
        &sl,
        "站4 create 槽体 FUN_6f578ad0 唯一调用方＝slot0 FUN_6f575180"
    )
    .is_empty());
    assert!(!pin(&sl, "0x6f575180 含「push 0」").is_empty());
    assert!(!pin(&sl, "0x6f578afe 含「call 0x6f04d150」").is_empty());
    assert!(!pin(&sl, "0x6f578b18 含「call 0x6f3cb090」").is_empty());
    assert!(!pin(&sl, "0x6f578b1d 含「mov dword ptr [esi], 0x6fa175f4」").is_empty());
    assert!(!pin(
        &sl,
        "0x6f578b37 含「mov dword ptr [esi + 0xa0], 0x6f96fd80」"
    )
    .is_empty());
    assert!(!pin(&sl, "0x6f578b41 含「mov eax, dword ptr [0x6fbb81d4]」").is_empty());
    assert!(!pin(&sl, "0x6f578b4c 含「mov dword ptr [esi + 0xa8], 0」").is_empty());
    // 站⑤ 记录侧。
    assert!(!pin(
        &sl,
        "站5 记录类：vt 0x6fa175f4 RTTI=.?AVCAbilityUpgradeInProgress@@"
    )
    .is_empty());
    let tag_line = pin(&sl, "站5 记录 vt slot7（[vt+0x1c]）＝FUN_6f57e900");
    assert!(tag_line.contains("0x6f57e900"));
    let wt_line = pin(&sl, "站5 记录 vt 写站恰 2");
    assert!(wt_line.contains("0x6f556240") && wt_line.contains("0x6f578ad0"));
    // whole 钉条数（static §1）。
    assert!(pin(&sl, "FUN_6f575180 整函数钉 5 条").contains("5"));
    assert!(pin(&sl, "FUN_6f56c590 整函数钉 17 条").contains("17"));
    assert!(pin(&sl, "FUN_6f567770 整函数钉 7 条").contains("7"));
    assert!(pin(&sl, "FUN_6f578ad0 整函数钉 40 条").contains("40"));
    assert!(pin(&sl, "FUN_6f010c00 整函数钉 9 条").contains("9"));
    assert!(pin(&sl, "FUN_6f58c430 整函数钉 6 条").contains("6"));
    assert!(pin(&sl, "FUN_6f3cb090 整函数钉 19 条").contains("19"));
    assert!(pin(&sl, "FUN_6f556240 整函数钉 13 条").contains("13"));
    assert!(pin(&sl, "FUN_6f1c9460 整函数钉 137 条").contains("137"));
}

#[test]
fn g2_create_face_vector() {
    // create 记录初值面（位型；[0x6fbb81d4] 像内 0.0f）。
    let face = af::CREATE_RECORD_FACE;
    assert_eq!(face.record_vt, 0x6fa1_75f4);
    assert_eq!(face.float_mini_vt, 0x6f96_fd80);
    assert_eq!(face.a4_cell.to_bits(), 0f32.to_bits(), "+0xa4＝0.0f 位型");
    assert_eq!(face.a8, 0, "+0xa8 类型键覆盖域清零");
    // 三槽表与 getter/记录侧锚。
    assert_eq!(af::GENERATOR_SLOTS[0], (0, 0x6f57_5180, "create"));
    assert_eq!(af::GENERATOR_SLOTS[1], (1, 0x6f56_c590, "destroy"));
    assert_eq!(af::GENERATOR_SLOTS[2], (2, 0x6f56_7770, "recycle"));
    assert_eq!(af::SINGLETON_SLOT_VA, 0x6fbe_a8b4);
    assert_eq!(af::GENERATOR_INSTANCE_VA, 0x6fbe_a8b8);
    assert_eq!(af::GENERATOR_VT, 0x6fa1_75e4);
    assert_eq!(af::RECORD_TAG_GETTER_VA, 0x6f57_e900);
    assert_eq!(af::RECORD_TAG_VT_SLOT, 0x1c, "对合施加臂 call [edx+0x1c]");
    assert_eq!(af::RECORD_VT_WRITE_SITES, [0x6f55_6240, 0x6f57_8ad0]);
    assert_eq!(af::BOOT_BAND_WHOLE_COUNT, 137);
    assert_eq!(af::BOOT_BAND_CALL_COUNT, 116);
    // 创建链决策模型。
    assert_eq!(
        af::create_chain(false, true),
        af::CreateChainOutcome::NotDispatched
    );
    assert_eq!(
        af::create_chain(true, false),
        af::CreateChainOutcome::NotDispatched
    );
    assert_eq!(
        af::create_chain(true, true),
        af::CreateChainOutcome::Created(face),
        "站①单例在＋虚调面注入 ⇒ create 体站序"
    );
    // 销毁/回收链。
    assert_eq!(
        af::destroy_chain(false, 1),
        af::DestroyChainOutcome::NoRecord
    );
    assert_eq!(
        af::destroy_chain(true, 1),
        af::DestroyChainOutcome::Destroyed
    );
    assert_eq!(
        af::destroy_chain(true, 2),
        af::DestroyChainOutcome::Recycled
    );
    assert_eq!(af::RECYCLE_ARGS, [1, (-2i32) as u32, 0x6fba_1354]);
}

// ═══════════════════════ G3 建帧链＋栏体矩形缺省面 ═══════════════════════

#[test]
fn g3_station_pins() {
    let sl = lines_of(STATIC_SUMMARY);
    // CGameUI ctor 注册站序。
    assert!(!pin(&sl, "0x6f349fe7 含「mov dword ptr [edi], 0x6f98c3ec」").is_empty());
    assert!(!pin(&sl, "0x6f34a304 含「mov dword ptr [0x6fbe6350], edi」").is_empty());
    assert!(!pin(&sl, "0x6f34a2f5 含「mov ecx, 0x6fb69720」").is_empty());
    assert!(!pin(&sl, "0x6f34a30a 含「call 0x6f090bd0」").is_empty());
    assert!(!pin(&sl, "0x6f34a314 含「mov ecx, 0x6fb69810」").is_empty());
    assert!(!pin(&sl, "0x6f34a319 含「call 0x6f090c90」").is_empty());
    assert!(!pin(&sl, "0x6f090c02 含「mov ecx, 0x6fbb9d24」").is_empty());
    assert!(!pin(&sl, "0x6f090cc2 含「mov ecx, 0x6fbb9d4c」").is_empty());
    // 已钉条目（fn 带 0x 前缀、名串 VA 无前缀形＝摘要行原样）。
    let entry_line = pin(&sl, "工厂表条目@0x6fb69828");
    assert!(entry_line.contains("fn=0x6f348db0") && entry_line.contains("6f98b658"));
    assert!(!pin(&sl, "工厂名串＝'ResourceBarFrame'（0x6f98b658）").is_empty());
    assert!(!pin(
        &sl,
        "同表邻条目＝fdf 帧名注册表（表2[01] 'UpperButtonBarFrame'→0x6f348090）"
    )
    .is_empty());
    // 双表形检。
    let shape = pin(&sl, "双表全量形检");
    assert!(
        shape.contains("20/20") && shape.contains("19/19"),
        "形检 20/19"
    );
    // 查找器两体。
    assert!(!pin(&sl, "0x6f090e35 含「mov ecx, 0x6fbb9d24」").is_empty());
    assert!(!pin(&sl, "0x6f090e4c 含「mov ecx, dword ptr [eax + 0x1c]」").is_empty());
    assert!(!pin(&sl, "0x6f090e51 含「mov eax, dword ptr [eax + 0x18]」").is_empty());
    assert!(!pin(
        &sl,
        "0x6f090e59 含「mov eax, dword ptr [esi*4 + 0x6fb66230]」"
    )
    .is_empty());
    assert!(!pin(
        &sl,
        "0x6f090eb9 含「mov eax, dword ptr [esi*4 + 0x6fb66248]」"
    )
    .is_empty());
    // 实例化与工厂。
    assert!(!pin(&sl, "0x6f09079c 含「call eax」").is_empty());
    assert!(!pin(&sl, "0x6f0907c3 含「call dword ptr [eax + 0xdc]」").is_empty());
    assert!(!pin(&sl, "0x6f348dda 含「push 0x53」").is_empty());
    assert!(!pin(&sl, "0x6f348de1 含「push 0x164」").is_empty());
    assert!(!pin(&sl, "0x6f348de6 含「call 0x6f120628」").is_empty());
    assert!(!pin(&sl, "0x6f348dff 含「call 0x6f383c30」").is_empty());
    assert!(!pin(&sl, "工厂分配文件串＝ui/CResourceBar.h").is_empty());
    // fdf 与锚负结论三通道。
    assert!(pin(&sl, "ResourceBar.fdf 全文在档").contains("1584B sha16=88a62703a9a8a023"));
    let anchor_line = pin(&sl, "通道①：帧级");
    assert!(anchor_line.contains("0.33828125") && anchor_line.contains("0.0218"));
    assert!(!pin(&sl, "全文 Anchor 恰 8＝全在子 Texture/String 模板内").is_empty());
    assert!(!pin(&sl, "通道②：实例化 FUN_6f090750 体零锚原语调用").is_empty());
    assert!(!pin(&sl, "通道③：锚原语 FUN_6f0bd8a0 全镜像 347 站/146 宿主").is_empty());
    assert!(!pin(&sl, "通道③补：CFrame 基 ctor FUN_6f0b8c00 几何域零初始化").is_empty());
    // whole 钉。
    assert!(pin(&sl, "FUN_6f349fa0 整函数钉 1461 条").contains("1461"));
    assert!(pin(&sl, "FUN_6f348db0 整函数钉 42 条").contains("42"));
    assert!(pin(&sl, "FUN_6f090750 整函数钉 64 条").contains("64"));
    assert!(pin(&sl, "FUN_6f090e30 整函数钉 22 条").contains("22"));
    assert!(pin(&sl, "FUN_6f090e90 整函数钉 22 条").contains("22"));
    assert!(pin(&sl, "FUN_6f0b8c00 整函数钉 84 条").contains("84"));
}

#[test]
fn g3_lookup_and_default_rect() {
    // 双表连续布局（精化恒等）＋形检。
    assert!(fc::tables_contiguous(), "表1 基+20×12＝表2 基");
    assert_eq!(
        fc::TABLE1,
        fc::FactoryTable {
            base: 0x6fb6_9720,
            len: 20,
            map: 0x6fbb_9d24,
            register_body: 0x6f09_0bd0,
            label: "菜单对话框族"
        }
    );
    assert_eq!(
        fc::TABLE2,
        fc::FactoryTable {
            base: 0x6fb6_9810,
            len: 19,
            map: 0x6fbb_9d4c,
            register_body: 0x6f09_0c90,
            label: "对局 UI 族"
        }
    );
    assert_eq!(fc::TABLE_SHAPE_CHECK, [(20, 20), (19, 19)]);
    assert_eq!(fc::LEGACY_REGISTRY_BASE, 0x6fb6_9720, "E-0165 旧统读同基");
    // 查找模型：已钉条目册（乱序供给＝表序扫描按 site 排序）。
    let mut entries = vec![fc::UPPER_BUTTON_BAR_ENTRY, fc::RESOURCE_BAR_ENTRY];
    assert_eq!(
        fc::find_factory("ResourceBarFrame", &entries),
        Some(0x6f34_8db0)
    );
    assert_eq!(
        fc::find_factory("UpperButtonBarFrame", &entries),
        Some(0x6f34_8090)
    );
    assert_eq!(
        fc::find_factory("MissingFrame", &entries),
        None,
        "miss ⇒ None（缺省表支沿留）"
    );
    entries.sort_by_key(|e| e.site);
    assert_eq!(entries[0].name, "UpperButtonBarFrame", "表2[01] 在前");
    // 实例化链。
    assert_eq!(
        fc::instantiate(Some(0x6f34_8db0), true),
        fc::InstantiateLog {
            factory_called: true,
            slot55_installed: true,
            failure_slot_d8: false
        }
    );
    assert_eq!(
        fc::instantiate(Some(0x6f34_8db0), false),
        fc::InstantiateLog {
            factory_called: true,
            slot55_installed: false,
            failure_slot_d8: true
        }
    );
    assert_eq!(
        fc::instantiate(None, false),
        fc::InstantiateLog {
            factory_called: false,
            slot55_installed: false,
            failure_slot_d8: false
        }
    );
    // 工厂分配面。
    assert_eq!(fc::RESOURCE_BAR_ALLOC_LINE, 0x53);
    assert_eq!(fc::RESOURCE_BAR_ALLOC_SIZE, 0x164);
    // 栏体矩形缺省面（宽/高＝摘要行机械解析对拍）。
    let sl = lines_of(STATIC_SUMMARY);
    let anchor_line = pin(&sl, "通道①：帧级");
    let w = anchor_line
        .split('宽')
        .nth(1)
        .unwrap()
        .split('/')
        .next()
        .unwrap()
        .trim()
        .parse::<f32>()
        .unwrap();
    let h = anchor_line
        .split('高')
        .nth(1)
        .unwrap()
        .split('（')
        .next()
        .unwrap()
        .trim()
        .parse::<f32>()
        .unwrap();
    assert_eq!(w, fc::FDF_RESOURCE_BAR_W, "fdf 宽 0.33828125");
    assert_eq!(h, fc::FDF_RESOURCE_BAR_H, "fdf 高 0.0218");
    assert_eq!(
        fc::resource_bar_default_rect(),
        (0.0, 0.0, fc::FDF_RESOURCE_BAR_W, fc::FDF_RESOURCE_BAR_H)
    );
    // 锚负结论承载。
    assert_eq!(fc::FDF_ANCHOR_TOTAL, 8);
    assert_eq!(fc::ANCHOR_SITE_TOTAL, 347);
    assert_eq!(fc::ANCHOR_HOST_TOTAL, 146);
    assert_eq!(fc::GEOM_ZERO_RANGE, (0xa0, 0xb4));
}

// ═══════════════════════ G4 深体结构面 ═══════════════════════

#[test]
fn g4_station_pins() {
    let sl = lines_of(STATIC_SUMMARY);
    // 真体边界与数据尾。
    assert!(!pin(
        &sl,
        "真体边界：FUN_6f3655d0 真体 [0x6f3655d0,0x6f36683a)＝1191 条"
    )
    .is_empty());
    assert!(!pin(&sl, "尾垫：0x6f36683d＝8d 49 00").is_empty());
    let jt = pin(&sl, "跳表 0x6f366840 恰 4 项");
    let seg = jt.split('＝').nth(1).unwrap();
    let seg = seg.split('（').next().unwrap();
    let jump_parsed: Vec<u32> = seg.split('/').map(|t| hx(t.trim())).collect();
    assert_eq!(jump_parsed, pc::JUMP_TABLE, "跳表四项机械对拍");
    let lt = pin(&sl, "查表 0x6f366850..0x6f36694d");
    assert!(lt.contains("254B") && lt.contains("{0,1,3}"));
    let six_str = lt.split("首六字节 ").nth(1).unwrap();
    let six_str = six_str.split('；').next().unwrap();
    let six: Vec<u8> = six_str
        .split_whitespace()
        .map(|t| u8::from_str_radix(t, 16).unwrap())
        .collect();
    assert_eq!(six, pc::LOOKUP_FIRST_SIX, "查表首六字节");
    // 读站与四路派发。
    assert!(!pin(
        &sl,
        "0x6f366435 含「movzx eax, byte ptr [eax + 0x6f366850]」"
    )
    .is_empty());
    assert!(!pin(&sl, "0x6f366439 含「jmp dword ptr [eax*4 + 0x6f366840]」").is_empty());
    assert!(!pin(&sl, "臂 臂0 入口 6f366440 可解码＝call 0x6f359d40").is_empty());
    assert!(!pin(&sl, "臂 臂3 入口 6f36656e 可解码＝mov ecx, 0x6fbe64dc").is_empty());
    // 头段。
    assert!(!pin(&sl, "0x6f365605 含「mov ecx, dword ptr [0x6fbe4238]」").is_empty());
    assert!(!pin(&sl, "0x6f365614 含「call 0x6f1c3330」").is_empty());
    assert!(!pin(&sl, "0x6f36562a 含「call 0x6f2725e0」").is_empty());
    assert!(!pin(&sl, "0x6f36563c 含「test cl, 1」").is_empty());
    assert!(!pin(&sl, "0x6f3656b8 含「test cl, 2」").is_empty());
    assert!(!pin(&sl, "0x6f365734 含「test cl, 4」").is_empty());
    assert!(!pin(&sl, "0x6f365660 含「mov ecx, 0x6fbe642c」").is_empty());
    assert!(!pin(&sl, "0x6f365695 含「call 0x6f0caea0」").is_empty());
    assert!(!pin(&sl, "0x6f365f30 含「mov ecx, 0x6fbe649c」").is_empty());
    assert!(!pin(&sl, "0x6f365fae 含「mov ecx, 0x6fbe64bc」").is_empty());
    assert!(!pin(&sl, "0x6f366030 含「mov ecx, 0x6fbe64dc」").is_empty());
    assert!(!pin(&sl, "0x6f3660b2 含「mov ecx, 0x6fbe64fc」").is_empty());
    assert!(!pin(&sl, "0x6f365f65 含「call 0x6f364ef0」").is_empty());
    // 几何段与网格查询族。
    assert!(!pin(&sl, "0x6f3658df 含「call 0x6f771f7a」").is_empty());
    assert!(!pin(&sl, "0x6f365949 含「call 0x6f76d940」").is_empty());
    assert!(!pin(&sl, "0x6f365a97 含「call 0x6f76fab0」").is_empty());
    assert!(!pin(&sl, "0x6f365a14 含「movss xmm4, dword ptr [0x6f98e00c]」").is_empty());
    assert!(!pin(&sl, "0x6f365b7b 含「call 0x6f0cacd0」").is_empty());
    assert!(!pin(&sl, "0x6f365b8d 含「cmp eax, 1」").is_empty());
    // tag getter/类型门/间接站。
    assert!(!pin(&sl, "0x6f36619d 含「call edx」").is_empty());
    assert!(!pin(&sl, "0x6f3661a3 含「call 0x6f02fbf0」").is_empty());
    assert!(!pin(&sl, "0x6f366204 含「call dword ptr [eax]」").is_empty());
    // 结果装配。
    assert!(!pin(&sl, "0x6f3667f7 含「xor eax, eax」").is_empty());
    assert!(!pin(&sl, "0x6f3667fe 含「inc eax」").is_empty());
    assert!(!pin(&sl, "0x6f36680a 含「cmp dword ptr [esp + 0x7c], eax」").is_empty());
    assert!(!pin(&sl, "0x6f366812 含「mov edx, 2」").is_empty());
    assert!(!pin(&sl, "0x6f36681f 含「mov ecx, dword ptr [esp + 0x1c]」").is_empty());
    assert!(!pin(&sl, "0x6f36683a 含「ret 0x14」").is_empty());
    // 真体计数与唯一调用方。
    assert!(!pin(&sl, "真体 E8 目标恰 34").is_empty());
    assert!(!pin(&sl, "真体间接 call 站恰 5").is_empty());
    assert!(!pin(&sl, "唯一调用方＝FUN_6f366950").is_empty());
}

#[test]
fn g4_structure_vectors() {
    // 惰初始化位族七表（位/表基/ctor/vt/init/atexit 全表）。
    let want_a: [(u32, u32, u32); 3] = [
        (1, 0x6fbe_642c, 0x6f94_7c00),
        (2, 0x6fbe_6450, 0x6f94_7c30),
        (4, 0x6fbe_6470, 0x6f94_7c70),
    ];
    for (i, t) in pc::LAZY_TABLES_A.iter().enumerate() {
        assert_eq!((t.bit, t.table, t.atexit), want_a[i], "A 族表[{}]", i);
        assert_eq!(t.ctor, pc::LAZY_CTOR_A_VA);
        assert_eq!(t.vt, pc::LAZY_VT_A);
        assert_eq!(t.init, pc::LAZY_INIT_A_VA);
    }
    let want_b: [(u32, u32, u32); 4] = [
        (0x40, 0x6fbe_649c, 0x6f94_7c50),
        (0x80, 0x6fbe_64bc, 0x6f94_7bd0),
        (0x100, 0x6fbe_64dc, 0x6f94_7bb0),
        (0x200, 0x6fbe_64fc, 0x6f94_7b90),
    ];
    for (i, t) in pc::LAZY_TABLES_B.iter().enumerate() {
        assert_eq!((t.bit, t.table, t.atexit), want_b[i], "B 族表[{}]", i);
        assert_eq!(t.ctor, pc::LAZY_CTOR_B_VA);
        assert_eq!(t.vt, pc::LAZY_VT_B);
        assert_eq!(t.init, pc::LAZY_INIT_B_VA);
    }
    assert_eq!(pc::LAZY_TABLES_ALL.len(), 7);
    // 惰初始化计划与确保位。
    let plan = pc::lazy_init_plan(0);
    assert_eq!(plan.len(), 7, "全零旗 ⇒ 七表全建");
    let plan2 = pc::lazy_init_plan(1 | 0x40);
    assert_eq!(plan2.len(), 5);
    assert!(plan2.iter().all(|t| t.bit != 1 && t.bit != 0x40));
    let mut flags = 0u32;
    assert!(pc::ensure_table(&mut flags, &pc::LAZY_TABLES_A[0]));
    assert!(
        !pc::ensure_table(&mut flags, &pc::LAZY_TABLES_A[0]),
        "位已置 ⇒ 跳过"
    );
    assert_eq!(flags, 1);
    // 三色。
    assert_eq!(pc::COLOR_TRIPLE_VA[0], (0x6fbe_6490, 0xffff_0000));
    assert_eq!(pc::COLOR_TRIPLE_VA[1], (0x6fbe_6494, 0xff00_ffff));
    assert_eq!(pc::COLOR_TRIPLE_VA[2], (0x6fbe_6498, 0xff00_0040));
    // 四路派发（跳表值→臂入口；值域 {0,1,3}＋缺 2 臂在档维持）。
    assert_eq!(pc::dispatch_arm(0), Some(0x6f36_6494));
    assert_eq!(pc::dispatch_arm(1), Some(0x6f36_6440));
    assert_eq!(
        pc::dispatch_arm(2),
        Some(0x6f36_64e5),
        "臂 2＝查表值不产（值域缺 2）"
    );
    assert_eq!(pc::dispatch_arm(3), Some(0x6f36_656e));
    assert_eq!(pc::dispatch_arm(4), None, "越界 ⇒ None");
    // 查表读模型（254B 表内容＝宿主供给显式输入）。
    let table: [u8; 6] = pc::LOOKUP_FIRST_SIX;
    assert_eq!(pc::lookup_value(0, &table), Some(0x00));
    assert_eq!(pc::lookup_value(1, &table), Some(0x03));
    assert_eq!(pc::lookup_value(2, &table), Some(0x01));
    assert_eq!(pc::lookup_value(9, &table), None, "界外 ⇒ None");
    // 结果装配（站级 outcome；分支条件显式输入）。
    assert_eq!(pc::result_a(true), 2);
    assert_eq!(pc::result_a(false), 1);
    assert_eq!(pc::result_b(1, true), 2);
    assert_eq!(pc::result_b(1, false), 1);
    assert_eq!(pc::result_three(2), 3);
    assert_eq!(pc::DeepResult::One.value(), 1);
    assert_eq!(pc::DeepResult::Two.value(), 2);
    assert_eq!(pc::DeepResult::Three.value(), 3);
    assert_eq!(pc::RESULT_ENTRY_OFF, 0x8);
    // 网格查询族计数与间接站。
    assert_eq!(pc::GRID_QUERY_FAMILY.len(), 6);
    assert_eq!(pc::GRID_QUERY_FAMILY[0], (0x6f0c_acd0, 6, "旗组查询核"));
    assert_eq!(
        pc::COUNT_GATE_GLOBALS,
        [0x6fbe_6448, 0x6fbe_646c, 0x6fbe_648c]
    );
    assert_eq!(pc::INDIRECT_SITES.len(), 5);
    assert_eq!(pc::TRUE_BODY_E8_COUNT, 34);
    assert_eq!(pc::TRUE_BODY_INDIRECT_COUNT, 5);
    assert_eq!(pc::TRUE_BODY, (0x6f36_55d0, 0x6f36_683a));
    assert_eq!(pc::TRUE_BODY_INSTR, 1191);
    assert_eq!(pc::DATA_TAIL_PSEUDO, 212);
    assert_eq!(pc::WHOLE_INSTR, 1403);
    assert_eq!(pc::HOST_CALL_SITE, 0x6f36_6a3d);
}

// ═══════════════════════ G5 Draw 执行台面 ═══════════════════════

#[test]
fn g5_channel_and_gate_pins() {
    let el = lines_of(EMU_SUMMARY);
    // S1 全路径与调用日志。
    assert!(!pin(&el, "S1 执行完成（eax=0x00000000，调用日志 73 项）").is_empty());
    assert!(!pin(&el, "S1 调用序＝执行台实测全序 73 项逐一相等").is_empty());
    assert!(!pin(&el, "S1 FUN_6f1ab2d0 调用恰 6＝pass1 全绘 3+2+1").is_empty());
    // 通道1 三写（T=1.0 t=0.5 fixture）。
    let ch1 = pin(&el, "S1 通道1 三写");
    let got = bracket_hex_list(ch1);
    assert_eq!(
        got,
        vec![0xff00_0000, 0xbf00_0000, 0x0],
        "通道1 三写机械对拍"
    );
    // 三门早退面（S2/S3/S4 调用恰 3 项）。
    for (name, gate) in [
        ("S2 门1", "[+0xb0]&3≠0"),
        ("S3 门2", "[+0x624]==0"),
        ("S4 门3", "[+0x1cc]==0"),
    ] {
        let l = pin(&el, name);
        assert!(l.contains(gate), "{} 门描述", name);
        assert_eq!(
            bracket_hex_list(l),
            dr::EARLY_EXIT_CALLS,
            "{} 早退面调用序",
            name
        );
    }
    // 通道写站点全表（注册源＝e0333.md 增补①节——两摘要不载站点表，
    // 站点值在档文；底色/脉冲/尾段与通道2 四站）。
    let doc = doc_lines();
    let ch_tbl = pin(&doc, "通道写站点全表");
    for site in [
        "0x6f3a36dd",
        "0x6f3a37d1",
        "0x6f3a3fec",
        "0x6f3a36f0",
        "0x6f3a3821",
        "0x6f3a3a99",
        "0x6f3a3ffc",
    ] {
        assert!(ch_tbl.contains(site), "通道站点 {} 未在档", site);
    }
    // K17/pass 语义站钉（同源＝e0333.md 增补①节）。
    let k17 = pin(&doc, "pass1/pass2 真语义定谳");
    for needle in [
        "0x6fbe6584",
        "0x2FC+0x10g",
        "0x6f3a37d6",
        "0x6f3a3935",
        "0x6f3a389e",
        "0x6f3a3900",
        "0x6f3a3a13",
    ] {
        assert!(k17.contains(needle), "K17 站 {} 未在档", needle);
    }
    // 视口片段窗（emu §2 头）与四角位型行。
    assert!(!pin(&el, "视口四角片段模型细对拍（0x6f3a34b5..0x6f3a3619").is_empty());
    assert!(!pin(&el, "S1 四角 12 浮位型").is_empty());
    assert!(!pin(&el, "复位观察：t=2.5≥2.0 → 0x6f3a3a5b").is_empty());
}

#[test]
fn g5_corner_fragments_bit_exact() {
    let el = lines_of(EMU_SUMMARY);
    // emu §1/§2 实测 12 浮位型机械抽取。
    let want = bracket_f32_list(pin(&el, "S1 四角 12 浮位型"));
    assert_eq!(want.len(), 12);
    // 单位阵+平移(7,8)（列主序）；顶点方阵半对角 ±50 ⇒ dx=dy=100。
    let m: Mat3 = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 7.0, 8.0, 0.0];
    let got = dr::corner_fragments(&m, 100.0, 100.0);
    let flat: Vec<f32> = got.iter().flat_map(|v| v.iter().copied()).collect();
    assert_eq!(flat, want, "四角 12 浮位型精确（f32 位型）");
    // 负号＝符号掩码（+0.0 → −0.0 位型）。
    assert_eq!(got[0][0].to_bits(), 0x8000_0000 | 50.0f32.to_bits());
    // 与既有 H12 viewport_corners（两角差式）同值域（常数列相消）。
    let h12 = war3::game_hud::minimap::viewport_corners(&m, 0.0, 0.0, 100.0, 100.0);
    assert_eq!(got, h12, "EV7 差积式＝H12 两角差式（本 fixture）");
    // z=−1 直通事实常量与环站锚。
    assert_eq!(dr::Z_PASSTHROUGH, -1.0);
    assert_eq!(dr::CLIP_RING_SITE, 0x6f3a_3382);
    assert_eq!(dr::MINMAX_RING_SITE, 0x6f3a_3450);
}

#[test]
fn g5_alpha_pulse_vectors() {
    let el = lines_of(EMU_SUMMARY);
    // §3 行机械抽取：T/t/α 全量对拍（U+2212 归一；T=1.0 行「1.0（原像）t=0.0」
    // 无空格分隔＝前导浮点取段；t=nan 直判）。
    let mut checked = 0;
    for raw in &el {
        let l = raw.replace('−', "-");
        let Some(rest) = l.strip_prefix("PASS T=") else {
            continue;
        };
        let period_str: String = rest
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        let Ok(period) = period_str.parse::<f32>() else {
            continue;
        };
        let Some(tpos) = rest.find("t=") else {
            continue;
        };
        let after_t = &rest[tpos + 2..];
        let t = if after_t.starts_with("nan") {
            f32::NAN
        } else {
            let t_str: String = after_t
                .chars()
                .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
                .collect();
            t_str.parse::<f32>().unwrap()
        };
        let Some(apos) = rest.find("脉冲 α=") else {
            continue;
        };
        let after_a = &rest[apos + "脉冲 α=".len()..];
        let a_str: String = after_a.chars().take_while(|c| c.is_ascii_digit()).collect();
        let want_alpha: u32 = a_str.parse().unwrap();
        // 通道1 三写序列（底色=fixture 0xff000000）。
        let writes = dr::channel1_writes(0xff00_0000, t, period);
        assert_eq!(writes[1].1 >> 24, want_alpha, "T={} α 位型", period_str);
        assert_eq!(writes[0].0, dr::CH1_BASE_SITE);
        assert_eq!(writes[1].0, dr::CH1_PULSE_SITE);
        assert_eq!(writes[2].0, dr::CH1_TAIL_SITE);
        assert_eq!(writes[2].1, 0, "尾段恢复 0");
        checked += 1;
    }
    assert_eq!(checked, 11, "11 向量（T=2.0 八＋T=1.0 三）");
    // 复位观察：t=2.5≥2.0 → [+0x404]=0。
    let reset_line = pin(&el, "复位观察：t=2.5≥2.0");
    assert!(reset_line.contains("0x6f3a3a5b"));
    assert_eq!(dr::pulse_reset(2.5), Some(0.0));
    assert_eq!(dr::pulse_reset(2.0), Some(0.0));
    assert_eq!(dr::pulse_reset(1.5), None);
    assert_eq!(dr::pulse_reset(f32::NAN), None, "无序不触发");
    assert_eq!(dr::RESET_THRESHOLD, 2.0);
}

#[test]
fn g5_pass_fixtures() {
    let el = lines_of(EMU_SUMMARY);
    // §5/§6 fixture 机械抽取（z 集行＝`z={..}`；无 z 集行＝「全 z≠0 计数N」
    // ／「闸=0 z 全 0」两形，按行内 gate 构造等价组）。
    let mut checked = 0;
    for raw in &el {
        if !raw.starts_with("PASS 闸=") {
            continue;
        }
        let l = raw.replace('−', "-");
        let gate: u32 = if l.contains("闸=1") { 1 } else { 0 };
        let total = measured_total(&l);
        let groups: Vec<Vec<[f32; 3]>> = match z_set(&l) {
            Some(zs) => vec![zs.iter().map(|&z| [1.0, 2.0, z]).collect()],
            None if gate == 1 => vec![vec![[0.0, 0.0, 0.5], [1.0, 1.0, -0.5]]],
            None => vec![vec![[0.0, 0.0, 0.0], [1.0, 1.0, 0.0]]],
        };
        let log = dr::pass_filter(gate, &groups);
        assert_eq!(log.len() as u32, total, "fixture：{}", l);
        checked += 1;
    }
    assert_eq!(checked, 5, "闸 fixture 五组在摘要");
    // 组内 pass 标签（闸=1 z={0,0.5,−0.5} → [1,2,2]；闸=0 → [1,1,1]）。
    let groups: Vec<Vec<[f32; 3]>> = vec![vec![[0.0, 0.0, 0.0], [1.0, 2.0, 0.5], [3.0, 4.0, -0.5]]];
    let log1 = dr::pass_filter(0, &groups);
    assert_eq!(
        log1.iter().map(|p| p.pass).collect::<Vec<_>>(),
        vec![1, 1, 1],
        "闸=0 全绘 pass1"
    );
    let log2 = dr::pass_filter(1, &groups);
    assert_eq!(
        log2.iter().map(|p| (p.pass, p.index)).collect::<Vec<_>>(),
        vec![(1, 0), (2, 1), (2, 2)],
        "闸=1：z==0 pass1 绘、z≠0 pass2 补绘"
    );
    // 全 z≠0：pass1 零绘＋pass2 全绘。
    let groups2: Vec<Vec<[f32; 3]>> = vec![vec![[0.0, 0.0, 0.5], [1.0, 1.0, -0.5]]];
    let log3 = dr::pass_filter(1, &groups2);
    assert!(log3.iter().all(|p| p.pass == 2), "z≠0 全走 pass2");
    // z==0 判定位型（−0.0 equal；NaN 不等）。
    assert!(dr::z_eq_zero(0.0));
    assert!(dr::z_eq_zero(-0.0));
    assert!(!dr::z_eq_zero(0.5));
    assert!(!dr::z_eq_zero(f32::NAN));
    // 16 组截取。
    let many: Vec<Vec<[f32; 3]>> = (0..20).map(|_| vec![[0.0, 0.0, 0.0]; 1]).collect();
    assert_eq!(dr::pass_filter(0, &many).len(), 16, "超 16 组截取");
    // 结构常量。
    assert_eq!(dr::GROUP_COUNT, 16);
    assert_eq!(dr::GROUP_STRIDE, 0x10);
    assert_eq!(dr::COUNT_ARRAY_OFF, 0x2e4);
    assert_eq!(dr::GROUP_TABLE_BASE_OFF, 0x2fc);
    assert_eq!(dr::FLAG_STACK_SLOT, 0x108);
    assert_eq!(dr::PASS1_GATE_VA, 0x6fbe_6584);
    assert_eq!(dr::PASS1_DRAW_EDGE, 0x6f3a_389e);
    assert_eq!(dr::FLAG_LOOPBACK_EDGE, 0x6f3a_3900);
    assert_eq!(dr::PASS2_SKIP_SITE, 0x6f3a_3935);
    assert_eq!(dr::PASS2_SKIP_EDGE, 0x6f3a_3a13);
    assert_eq!(dr::FLAG_CLEAR_SITE, 0x6f3a_37d6);
    assert_eq!(dr::ACCUM_VA, 0x6f1a_b2d0);
}

#[test]
fn g5_call_order_out_seq() {
    let seq = out_seq();
    assert_eq!(seq.len(), dr::S1_CALL_LOG_LEN, "OUT_SEQ 73 项");
    // 首二＝门清→恒等阵；fire① 在恒等阵后 CGameUI 取用前。
    assert_eq!(&seq[..2], &[0x6f0e_44a0, 0x6f0d_0af0]);
    assert_eq!(seq[2], dr::FIRE1_SITE, "fire① 站");
    assert_eq!(seq[3], 0x6f34_f3a0, "CGameUI 取用");
    // 尾段收尾。
    assert_eq!(*seq.last().unwrap(), 0x6f77_1125, "尾段在末");
    // FUN_6f1ab2d0 调用恰 6。
    assert_eq!(
        seq.iter().filter(|&&t| t == dr::ACCUM_VA).count(),
        dr::S1_ACCUM_CALLS
    );
    // EV6 §3 钉序对拍（实测精化）：S1 fixture 中 0x6f0cb480 出现恰 1——
    // EV6 §3 对该目标钉两次（0x6f3a3725 地形图＋0x6f3a3fc7 通道2 纹理列表
    // 提交），通道2 提交站 fixture 条件未触发（纹理列表空＝显式输入域），
    // 增补档「钉序全含」按去重目标子序列成立。
    let pins = ev6_pin_targets();
    assert!(!pins.is_empty(), "EV6 §3 钉序非空");
    let mut cb480 = 0;
    let mut pins_capped = Vec::new();
    for t in &pins {
        if *t == 0x6f0c_b480 {
            cb480 += 1;
            if cb480 > 1 {
                continue;
            }
        }
        pins_capped.push(*t);
    }
    assert_eq!(cb480, 2, "EV6 §3 对 0x6f0cb480 钉恰两次");
    assert_eq!(
        seq.iter().filter(|&&t| t == 0x6f0c_b480).count(),
        1,
        "S1 fixture 实测 0x6f0cb480 恰一次（通道2 提交站条件未触发）"
    );
    assert!(
        is_subsequence(&pins_capped, &seq),
        "EV6 §3 钉序（目标去重）⊆ OUT_SEQ"
    );
}

mod common;
