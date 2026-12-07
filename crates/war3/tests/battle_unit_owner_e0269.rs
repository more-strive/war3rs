//! E-0269 增补（JGAP-EV）Q4 owner 写原语 FUN_6f67b5b0 体级消费验收
//! （2026-12-07 JGAP-Q4-W 纯消费写码窗，对局台账 R138）。
//!
//! 覆盖（预期值机械解析自 `evidence/summaries/jgap-ev-emu.txt` §E6 与
//! `evidence/summaries/jgap-ev-static.txt` §Q4 [PASS] 行）：
//! - E6a 对拍：同主快路零副作用（零人口调用＋`[unit+0x58]` 保持＋零登记）；
//! - E6b 对拍：跨主人口转移两次位级（旧 −3=0xFFFFFFFD／新 +3）＋终写 0x22；
//! - §Q4 ⑥⑧ food 掩码域（`[player+0x80]` 格 ±delta＋`[player+0x248]`
//!   无符号 max 上限维护——jbe 门）；
//! - §Q4 ⑤ 科技树对偶 else-if 两对；④ 选区支；③ USER 控制器门；
//!   ⑨ 本机槽门 `[host+0x28]`；⑤′ 型别顶替显式输入；
//! - 深尾段 0xd01a2 事件记录六字段（vt+0x10 post 派发体沿留＝只承载）；
//! - 补记九包装门：未知单位/玩家句柄静默 void＋零登记零写。

use std::path::Path;

use war3::jass::{slot_kind, NATIVE_TABLE};
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::{OwnerChangeEvent, TickExecCore, PLAYER_HANDLE_BASE};
use war3::world_runtime::unit_attrs::{unit_field_bits, UnitTypeDataFace};

fn repo_root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fourcc(s: &[u8; 4]) -> i32 {
    i32::from_be_bytes(*s)
}

fn int_s(v: i32) -> Slot {
    Slot {
        kind: slot_kind::INTEGER,
        value: v,
    }
}

fn bool_s(b: bool) -> Slot {
    Slot {
        kind: slot_kind::BOOLEAN,
        value: i32::from(b),
    }
}

fn real_s(f: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: f.to_bits() as i32,
    }
}

fn h_s(h: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: h,
    }
}

fn call_ok(core: &mut TickExecCore, name: &str, args: &[Slot]) -> Slot {
    core.try_call(name, args)
        .unwrap_or_else(|e| panic!("native {name} 应成功，实际错误：{e:?}"))
}

fn player(core: &mut TickExecCore, slot: i32) -> i32 {
    call_ok(core, "Player", &[int_s(slot)]).value
}

fn make_unit(core: &mut TickExecCore, owner: i32, type_id: i32) -> i32 {
    call_ok(
        core,
        "CreateUnit",
        &[
            h_s(owner),
            int_s(type_id),
            real_s(0.0),
            real_s(0.0),
            real_s(270.0),
        ],
    )
    .value
}

/// 基型/顶替型 type_data 注册（FUN_6f662900/6f662960 产品面源）。
fn register_food_type(core: &mut TickExecCore, type_id: i32, made: i32, used: i32) {
    core.unit_attrs_mut().register_type_data(
        type_id,
        UnitTypeDataFace {
            food_made: made,
            food_used: used,
            ..UnitTypeDataFace::default()
        },
    );
}

fn set_flags64(core: &mut TickExecCore, unit: i32, flags: u32) {
    core.unit_attrs_mut().record_or_default_mut(unit).flags_64 = flags;
}

/// emu E6 钉值机械解析：行前缀→`'0x…'`／`=0x…` 形十六进制 token→i32
///（u32 回绕读法——0xfffffffd=−3 位级）。
fn emu_pin(summary: &str, line_prefix: &str) -> Vec<i32> {
    let line = summary
        .lines()
        .find(|l| l.contains(line_prefix))
        .unwrap_or_else(|| panic!("emu 摘要缺行：{line_prefix}"));
    let bytes = line.as_bytes();
    let mut out = Vec::new();
    for (idx, _) in line.match_indices("0x") {
        // 仅取钉值语境：引号列表项（'0x…'）或等号右值（=0x…）；
        // 行内锚文本（如 [unit+0x58] 的 +0x58）不入选。
        if idx == 0 || (bytes[idx - 1] != b'\'' && bytes[idx - 1] != b'=') {
            continue;
        }
        let start = idx + 2;
        let mut end = start;
        while end < bytes.len() && bytes[end].is_ascii_hexdigit() {
            end += 1;
        }
        if end > start {
            out.push(
                u32::from_str_radix(&line[start..end], 16)
                    .unwrap_or_else(|e| panic!("钉值解析 {}: {e}", &line[start..end]))
                    as i32,
            );
        }
    }
    assert!(!out.is_empty(), "emu 行无钉值：{line_prefix}");
    out
}

/// 证据锚：NATIVE_TABLE 形状＋摘要 §Q4 [PASS] 8 行＋emu E6 6 行全在。
#[test]
fn e0269q4_evidence_anchors() {
    let entry = NATIVE_TABLE
        .iter()
        .find(|e| e.name == "SetUnitOwner")
        .expect("SetUnitOwner 应在 NATIVE_TABLE");
    assert_eq!(entry.fn_va, 0x6f1f_7870, "SetUnitOwner fn_va 漂移");
    assert_eq!(entry.sig, "(Hunit;Hplayer;B)V");

    let st = std::fs::read_to_string(repo_root().join("evidence/summaries/jgap-ev-static.txt"))
        .expect("static 摘要在库");
    for anchor in [
        "[PASS] Q4.同主快路 cmp esi,edi→je 0x6f67baae",
        "[PASS] Q4.旧主槽=[ebx+0x58]",
        "[PASS] Q4.双解析 FUN_6f1c3330（旧/新槽→玩家对象，≥2 站）",
        "[PASS] Q4.选区事件键 0xd0004（FUN_6f673200 后 FUN_6f662bf0）",
        "[PASS] Q4.科技树对偶四支（6f23e630/6f249350/6f24d520/6f23ddd0）",
        "[PASS] Q4.人口转移对（6f662960→neg→6f23dac0）",
        "[PASS] Q4.food 掩码域写（+0x80 FUN_6f039860/900 对）",
        "[PASS] Q4.终写 [ebx+0x58]=新槽",
    ] {
        assert!(st.contains(anchor), "static 摘要缺锚：{anchor}");
    }

    let em = std::fs::read_to_string(repo_root().join("evidence/summaries/jgap-ev-emu.txt"))
        .expect("emu 摘要在库");
    for anchor in [
        "[PASS] E6a.同主快路零人口调用",
        "[PASS] E6a.同主快路 [unit+0x58] 保持",
        "[PASS] E6b.人口对两次（旧退新计）",
        "[PASS] E6b.旧主 food=-3 位级（ecx=oldp）",
        "[PASS] E6b.新主 food=+3（ecx=newp）",
        "[PASS] E6b.终写 [unit+0x58]=0x22",
    ] {
        assert!(em.contains(anchor), "emu 摘要缺锚：{anchor}");
    }
}

/// emu E6a 对拍：同主快路零副作用（零人口调用＋owner 保持＋零登记＋
/// unit_attrs 记录零建）。
#[test]
fn e0269q4_emu_e6a_same_owner_fast_path_zero_side_effects() {
    let mut core = TickExecCore::new();
    let p0 = player(&mut core, 0);
    let u = make_unit(&mut core, p0, fourcc(b"hfoo"));

    call_ok(&mut core, "SetUnitOwner", &[h_s(u), h_s(p0), bool_s(true)]);

    assert_eq!(
        call_ok(&mut core, "GetOwningPlayer", &[h_s(u)]).value,
        p0,
        "① 同主快路 [unit+0x58] 保持"
    );
    assert!(
        core.owner_transfers().is_empty(),
        "① 同主快路零登记（零副作用口径）"
    );
    assert!(
        core.unit_attrs().record(u).is_none(),
        "① 同主快路不触 unit_attrs 记录域"
    );
    // 零人口调用：player_states 无 (0, FOOD_USED) 写入（GetPlayerState miss=0
    // 同缺省，此处直接以读面=0 核对）。
    assert_eq!(
        call_ok(&mut core, "GetPlayerState", &[h_s(p0), int_s(5)]).value,
        0
    );
}

/// emu E6b 对拍（钉值机械解析）：跨主 flags_64=0x300（bit0x200|0x100）→
/// 人口对两次位级（旧 0xFFFFFFFD／新 0x3）＋终写 [unit+0x58]=0x22。
#[test]
fn e0269q4_emu_e6b_cross_owner_food_used_bit_level() {
    let em =
        std::fs::read_to_string(repo_root().join("evidence/summaries/jgap-ev-emu.txt")).unwrap();
    // ["0x10000300","0xfffffffd","0x10000700","0x3"]→旧 delta=-3、新 delta=+3。
    let pair = emu_pin(&em, "E6b.人口对两次");
    assert_eq!(pair.len(), 4, "emu E6b 人口对钉值形状");
    let old_delta = pair[1];
    let new_delta = pair[3];
    assert_eq!(old_delta, -3, "emu 位级 0xfffffffd");
    assert_eq!(new_delta, 3);
    let new_slot_pin = emu_pin(&em, "E6b.终写")[0];
    assert_eq!(new_slot_pin, 0x22, "emu 终写钉值 0x22");

    let mut core = TickExecCore::new();
    let p_old = player(&mut core, 0);
    let food_used = -old_delta; // 3——FUN_6f662960 面值
    register_food_type(&mut core, fourcc(b"hfoo"), 0, food_used);
    let u = make_unit(&mut core, p_old, fourcc(b"hfoo"));
    // emu 同形：直接置 [unit+0x64]=0x200|0x100（无先期 +food 补助）。
    set_flags64(&mut core, u, unit_field_bits::FLAGS_64_FOOD_MASK);
    // 新主槽=emu 终写钉值 0x22（player_slot_of 域 0..0x1000 内）。
    let p_new = player(&mut core, new_slot_pin);

    call_ok(
        &mut core,
        "SetUnitOwner",
        &[h_s(u), h_s(p_new), bool_s(true)],
    );

    assert_eq!(
        call_ok(&mut core, "GetPlayerState", &[h_s(p_old), int_s(5)]).value,
        old_delta,
        "⑦ 旧主 food 位级（FUN_6f23dac0(−food)@旧主）"
    );
    assert_eq!(
        call_ok(&mut core, "GetPlayerState", &[h_s(p_new), int_s(5)]).value,
        new_delta,
        "⑦ 新主 food 位级（FUN_6f23dac0(+food)@新主）"
    );
    assert_eq!(
        call_ok(&mut core, "GetOwningPlayer", &[h_s(u)]).value,
        PLAYER_HANDLE_BASE + new_slot_pin,
        "⑪ 终写 [unit+0x58]=0x22"
    );
    let log = core.owner_transfers();
    assert_eq!(log.len(), 1, "跨主转移恰一条登记");
    let r = &log[0];
    assert_eq!(r.food_used_old_delta, Some(old_delta));
    assert_eq!(r.food_used_new_delta, Some(new_delta));
    assert_eq!(
        r.ownership_event,
        OwnerChangeEvent {
            tag: 0x6fa4_bb2c,
            zero: 0,
            key: 0xd01a2,
            unit: u,
            old_slot: 0,
            new_slot: new_slot_pin,
        },
        "0xd01a2 事件记录六字段（0x6f67ba40..ba6d 直录）"
    );
}

/// §Q4 ⑥⑧ food 掩码域：`[player+0x80]` 格 ±delta＋`[player+0x248]` 无符号
/// max 上限维护（jbe 门）；bit0x800 旧主减／bit0x400 新主加两门独立。
#[test]
fn e0269q4_food_made_mask_cell_and_unsigned_cap() {
    // 旧主减：cell(7)−3=4≤cap(7)→cap 保持（jbe 跳写）。
    let mut core = TickExecCore::new();
    let p_old = player(&mut core, 1);
    let p_new = player(&mut core, 2);
    register_food_type(&mut core, fourcc(b"hfoo"), 3, 0);
    let u = make_unit(&mut core, p_old, fourcc(b"hfoo"));
    core.set_player_food_made_cell(1, 7);
    core.set_player_food_made_cap(1, 7);
    set_flags64(&mut core, u, 0x800);
    call_ok(
        &mut core,
        "SetUnitOwner",
        &[h_s(u), h_s(p_new), bool_s(true)],
    );
    assert_eq!(core.player_food_made_cell(1), 4, "⑥ +0x80 格减");
    assert_eq!(core.player_food_made_cap(1), 7, "⑥ cap 保持（4≤7 jbe）");
    assert_eq!(core.player_food_made_cell(2), 0);
    assert_eq!(core.player_food_made_cap(2), 0);
    let r = &core.owner_transfers()[0];
    assert_eq!(r.food_made_old_delta, Some(-3));
    assert_eq!(r.food_made_new_delta, None);

    // 新主加：cell(2)+3=5>cap(2)→cap=5（无符号 max 维护）。
    let mut core = TickExecCore::new();
    let p_old = player(&mut core, 1);
    let p_new = player(&mut core, 2);
    register_food_type(&mut core, fourcc(b"hfoo"), 3, 0);
    let u = make_unit(&mut core, p_old, fourcc(b"hfoo"));
    core.set_player_food_made_cell(2, 2);
    core.set_player_food_made_cap(2, 2);
    set_flags64(&mut core, u, 0x400);
    call_ok(
        &mut core,
        "SetUnitOwner",
        &[h_s(u), h_s(p_new), bool_s(true)],
    );
    assert_eq!(core.player_food_made_cell(2), 5, "⑧ +0x80 格加");
    assert_eq!(core.player_food_made_cap(2), 5, "⑧ cap=5（5>2 写）");
    let r = &core.owner_transfers()[0];
    assert_eq!(r.food_made_new_delta, Some(3));
    assert_eq!(r.food_made_old_delta, None);

    // 回绕形：缺省格 0−5=−5（32 位回绕）→ 无符号比较 (−5 as u32)>0 → cap=−5
    //（jbe 无符号语义直录）。
    let mut core = TickExecCore::new();
    let p_old = player(&mut core, 1);
    let p_new = player(&mut core, 2);
    register_food_type(&mut core, fourcc(b"hfoo"), 5, 0);
    let u = make_unit(&mut core, p_old, fourcc(b"hfoo"));
    set_flags64(&mut core, u, 0x800);
    call_ok(
        &mut core,
        "SetUnitOwner",
        &[h_s(u), h_s(p_new), bool_s(true)],
    );
    assert_eq!(core.player_food_made_cell(1), -5);
    assert_eq!(core.player_food_made_cap(1), -5, "⑥ cap 无符号 max 回绕形");
}

/// §Q4 ⑤ 科技树对偶 else-if 两对（bit8/bit0x10 互斥先、bit1/bit2 互斥先；
/// 基型=[unit+0x30]；callee 深体沿留＝只登记支面）。
#[test]
fn e0269q4_tech_tree_else_if_pairs() {
    let run = |flags: u32| {
        let mut core = TickExecCore::new();
        let p_old = player(&mut core, 1);
        let p_new = player(&mut core, 2);
        let u = make_unit(&mut core, p_old, fourcc(b"hfoo"));
        set_flags64(&mut core, u, flags);
        call_ok(
            &mut core,
            "SetUnitOwner",
            &[h_s(u), h_s(p_new), bool_s(true)],
        );
        core.owner_transfers()[0].clone()
    };

    // bit8|bit0x10 同置→else-if 对首选 bit8 命中、bit0x10 跳过（je 链）。
    let r = run(0x8 | 0x10);
    assert!(r.tech_release_bit8 && !r.tech_release_bit10);
    // 单置 bit0x10→次选命中。
    let r = run(0x10);
    assert!(!r.tech_release_bit8 && r.tech_release_bit10);
    // 全清→两支都不走。
    let r = run(0x0);
    assert!(!r.tech_release_bit8 && !r.tech_release_bit10);
    // bit1|bit2 同置→bit1 命中、bit2 跳过。
    let r = run(0x1 | 0x2);
    assert!(r.tech_grant_bit1 && !r.tech_grant_bit2);
    // 单置 bit2→次选命中。
    let r = run(0x2);
    assert!(!r.tech_grant_bit1 && r.tech_grant_bit2);
    // 四支同置→两对各走首选。
    let r = run(0x8 | 0x10 | 0x1 | 0x2);
    assert!(r.tech_release_bit8 && !r.tech_release_bit10);
    assert!(r.tech_grant_bit1 && !r.tech_grant_bit2);
}

/// §Q4 ④ 选区支：缺省（两门全清）→重建支；`[unit+0x20]` bit0 置或
/// `[unit+0x5c]` bit0x100 置→FUN_6f656750 支。
#[test]
fn e0269q4_selection_branch_gates() {
    let mut core = TickExecCore::new();
    let p_old = player(&mut core, 1);
    let p_new = player(&mut core, 2);
    let u = make_unit(&mut core, p_old, fourcc(b"hfoo"));
    call_ok(
        &mut core,
        "SetUnitOwner",
        &[h_s(u), h_s(p_new), bool_s(true)],
    );
    assert!(
        core.owner_transfers()[0].selection_reissue_branch,
        "④ 缺省两门全清→FUN_6f673200(0xd0004)→FUN_6f662bf0 重建支"
    );

    // [unit+0x20] bit0 置→else 支。
    let mut core = TickExecCore::new();
    let p_old = player(&mut core, 1);
    let p_new = player(&mut core, 2);
    let u = make_unit(&mut core, p_old, fourcc(b"hfoo"));
    core.unit_attrs_mut().record_or_default_mut(u).flags_20 = 0x1;
    call_ok(
        &mut core,
        "SetUnitOwner",
        &[h_s(u), h_s(p_new), bool_s(true)],
    );
    assert!(!core.owner_transfers()[0].selection_reissue_branch);

    // [unit+0x5c] bit0x100 置→else 支。
    let mut core = TickExecCore::new();
    let p_old = player(&mut core, 1);
    let p_new = player(&mut core, 2);
    let u = make_unit(&mut core, p_old, fourcc(b"hfoo"));
    core.set_unit_flags_5c(u, 0x100);
    call_ok(
        &mut core,
        "SetUnitOwner",
        &[h_s(u), h_s(p_new), bool_s(true)],
    );
    assert!(!core.owner_transfers()[0].selection_reissue_branch);
}

/// §Q4 ③ USER 控制器门：`[新玩家+0x268]==0`（SetPlayerController 写域）→
/// 命中；缺省 controller=5（MAP_CONTROL_NONE）→未命中。
#[test]
fn e0269q4_attach_user_controller_gate() {
    let mut core = TickExecCore::new();
    let p_old = player(&mut core, 1);
    let p_new = player(&mut core, 2);
    let u = make_unit(&mut core, p_old, fourcc(b"hfoo"));
    call_ok(&mut core, "SetPlayerController", &[h_s(p_new), int_s(0)]);
    call_ok(
        &mut core,
        "SetUnitOwner",
        &[h_s(u), h_s(p_new), bool_s(true)],
    );
    assert!(
        core.owner_transfers()[0].attach_user_branch,
        "③ 新玩家 controller==0（USER）门命中"
    );

    // 缺省 5→未命中。
    let mut core = TickExecCore::new();
    let p_old = player(&mut core, 1);
    let p_new = player(&mut core, 2);
    let u = make_unit(&mut core, p_old, fourcc(b"hfoo"));
    call_ok(
        &mut core,
        "SetUnitOwner",
        &[h_s(u), h_s(p_new), bool_s(true)],
    );
    assert!(!core.owner_transfers()[0].attach_user_branch);
}

/// §Q4 ⑨ 本机槽门：`[host+0x28]`==旧槽（显式输入）命中＋`[unit+0x248]`
/// bit0x10/bit0x40 两臂；None/异槽→未命中。
#[test]
fn e0269q4_local_slot_gate_and_arms() {
    let mut core = TickExecCore::new();
    let p_old = player(&mut core, 3);
    let p_new = player(&mut core, 4);
    let u = make_unit(&mut core, p_old, fourcc(b"hfoo"));
    core.set_unit_class_bits(u, 0x10 | 0x40);
    core.set_local_slot_host28(Some(3));
    call_ok(
        &mut core,
        "SetUnitOwner",
        &[h_s(u), h_s(p_new), bool_s(true)],
    );
    let r = &core.owner_transfers()[0];
    assert!(r.local_slot_gate_hit, "⑨ [host+0x28]==旧槽 门命中");
    assert!(r.local_arm_bit10 && r.local_arm_bit40, "⑨ 两臂随位命中");

    // 本机槽 None（缺省）→未命中零臂。
    let mut core = TickExecCore::new();
    let p_old = player(&mut core, 3);
    let p_new = player(&mut core, 4);
    let u = make_unit(&mut core, p_old, fourcc(b"hfoo"));
    core.set_unit_class_bits(u, 0x10 | 0x40);
    call_ok(
        &mut core,
        "SetUnitOwner",
        &[h_s(u), h_s(p_new), bool_s(true)],
    );
    let r = &core.owner_transfers()[0];
    assert!(!r.local_slot_gate_hit);
    assert!(!r.local_arm_bit10 && !r.local_arm_bit40);

    // 本机槽==新槽（非旧槽）→未命中。
    let mut core = TickExecCore::new();
    let p_old = player(&mut core, 3);
    let p_new = player(&mut core, 4);
    let u = make_unit(&mut core, p_old, fourcc(b"hfoo"));
    core.set_unit_class_bits(u, 0x10 | 0x40);
    core.set_local_slot_host28(Some(4));
    call_ok(
        &mut core,
        "SetUnitOwner",
        &[h_s(u), h_s(p_new), bool_s(true)],
    );
    let r = &core.owner_transfers()[0];
    assert!(!r.local_slot_gate_hit);
    assert!(!r.local_arm_bit10 && !r.local_arm_bit40);
}

/// §Q4 ⑤′ 型别顶替：显式输入 `[rec+0xe0]` 仅替换 ⑥⑦⑧ 所用型（vt+0x368
/// 门沿留＝命中面显式）；⑤ 用基型不随顶替。无顶替→基型。
#[test]
fn e0269q4_type_override_face() {
    let base = fourcc(b"hfoo");
    let ovr = fourcc(b"opeo");
    // 无顶替：基型 food_used=3 → ±3。
    let mut core = TickExecCore::new();
    let p_old = player(&mut core, 1);
    let p_new = player(&mut core, 2);
    register_food_type(&mut core, base, 0, 3);
    register_food_type(&mut core, ovr, 0, 9);
    let u = make_unit(&mut core, p_old, base);
    set_flags64(&mut core, u, 0x200 | 0x100);
    call_ok(
        &mut core,
        "SetUnitOwner",
        &[h_s(u), h_s(p_new), bool_s(true)],
    );
    let r = &core.owner_transfers()[0];
    assert_eq!(r.type_override, None);
    assert_eq!(r.food_used_old_delta, Some(-3));
    assert_eq!(r.food_used_new_delta, Some(3));

    // 顶替生效：⑥⑦⑧ 用顶替型 ±9（基型 3 不生效）。
    let mut core = TickExecCore::new();
    let p_old = player(&mut core, 1);
    let p_new = player(&mut core, 2);
    register_food_type(&mut core, base, 0, 3);
    register_food_type(&mut core, ovr, 0, 9);
    let u = make_unit(&mut core, p_old, base);
    set_flags64(&mut core, u, 0x200 | 0x100);
    core.set_owner_transfer_type_override(u, ovr);
    call_ok(
        &mut core,
        "SetUnitOwner",
        &[h_s(u), h_s(p_new), bool_s(true)],
    );
    let r = &core.owner_transfers()[0];
    assert_eq!(r.type_override, Some(ovr));
    assert_eq!(r.food_used_old_delta, Some(-9));
    assert_eq!(r.food_used_new_delta, Some(9));
    assert_eq!(
        call_ok(&mut core, "GetPlayerState", &[h_s(p_old), int_s(5)]).value,
        -9
    );
}

/// 补记九包装门：未知单位/未知玩家句柄→静默 void＋零登记零写；同主快路
/// 优先于 ④–⑨（带旗同主零副作用）。
#[test]
fn e0269q4_wrapper_gates_silent_void_and_fast_path_precedence() {
    let mut core = TickExecCore::new();
    let p0 = player(&mut core, 0);
    let p1 = player(&mut core, 1);
    let u = make_unit(&mut core, p0, fourcc(b"hfoo"));
    set_flags64(&mut core, u, 0x300);
    register_food_type(&mut core, fourcc(b"hfoo"), 0, 3);

    // 未知单位句柄→静默 void。
    call_ok(
        &mut core,
        "SetUnitOwner",
        &[h_s(0x1_2345), h_s(p1), bool_s(true)],
    );
    assert!(core.owner_transfers().is_empty());
    // 未知玩家句柄→静默 void。
    call_ok(
        &mut core,
        "SetUnitOwner",
        &[h_s(u), h_s(PLAYER_HANDLE_BASE + 0x2000), bool_s(true)],
    );
    assert!(core.owner_transfers().is_empty());
    assert_eq!(call_ok(&mut core, "GetOwningPlayer", &[h_s(u)]).value, p0);
    // 同主快路优先（带 0x300 位仍零人口调用零登记）。
    call_ok(&mut core, "SetUnitOwner", &[h_s(u), h_s(p0), bool_s(true)]);
    assert!(core.owner_transfers().is_empty());
    assert_eq!(
        call_ok(&mut core, "GetPlayerState", &[h_s(p0), int_s(5)]).value,
        0,
        "① 同主快路零人口调用（emu E6a）"
    );
    // flag（JASS bool 第三参）原样入账。
    call_ok(&mut core, "SetUnitOwner", &[h_s(u), h_s(p1), bool_s(false)]);
    assert_eq!(core.owner_transfers()[0].flag, 0);
    assert_eq!(core.owner_transfers()[0].flag3, 1, "包装常数第三实参=1");
}
