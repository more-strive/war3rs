//! E-0278 增补（JGAP-EV）§Q6 AI guard 三调用体消费验收
//! （2026-12-07 JGAP-Q5-W 纯消费写码窗，对局台账 R145）。
//!
//! 覆盖（预期值机械解析自 `evidence/summaries/jgap-ev-static.txt` §Q6 [PASS]
//! 行＋`evidence/summaries/jgap-ev-emu.txt` §E8/E9 ＋消费窗补录两截断面
//! 〔e0278.md 消费注记：FUN_6f6608c0 flag=0 支＝`and ~2`＋vt+0xc4、
//! FUN_6f88e130 尾段＝十二槽广播循环〕）：
//! - 0x6f1f2980 门：null 静默零副作用；
//! - emu E9a/E9b 对拍：guard 链空→FUN_6f89ea30 零站∧FUN_6f6698f0 读面
//!   分立；链+单位侧齐→注册站；子链门→FUN_6f8aa520 站；
//! - emu E8 对拍：置旗支写后旗=2；补录清旗支写后=0；
//! - FUN_6f88e130 门序：0x100 门/vt+0x114 bit0x10 门/中立招募三门位；
//! - 主线置位路径（`or 4`＋FUN_6f6608c0(unit,1) 早出口）与 eb 支十二槽
//!   广播循环（本窗补录尾段）；
//! - 深体 callee＝依赖接口沿留（站级记录承载面只登记门命中面）。

use std::path::Path;

use war3::jass::{slot_kind, NATIVE_TABLE};
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::{GuardChainRecord, TickExecCore};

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

fn chain(head: i32) -> GuardChainRecord {
    GuardChainRecord {
        mask_lo: 0,
        mask_hi: 0,
        head: Some(head),
    }
}

fn empty_chain() -> GuardChainRecord {
    GuardChainRecord {
        mask_lo: 0xffff_ffff,
        mask_hi: 0xffff_ffff,
        head: None,
    }
}

/// 证据锚：NATIVE_TABLE 形状＋static 摘要 §Q6 [PASS] 4 行＋emu E8/E9 7 行全在。
#[test]
fn e0278q6_evidence_anchors() {
    let entry = NATIVE_TABLE
        .iter()
        .find(|e| e.name == "RecycleGuardPosition")
        .expect("RecycleGuardPosition 应在 NATIVE_TABLE");
    assert_eq!(entry.fn_va, 0x6f1f_2980, "RecycleGuardPosition fn_va 漂移");
    assert_eq!(entry.sig, "(Hunit;)V");

    let st = std::fs::read_to_string(repo_root().join("evidence/summaries/jgap-ev-static.txt"))
        .expect("static 摘要在库");
    for anchor in [
        "[PASS] Q6.三调用序=6f893810→6f6608c0(0)→尾跳 6f88e130",
        "[PASS] Q6.6f88e130 门前位 [esi+0x5c]&0x100",
    ] {
        assert!(st.contains(anchor), "static 摘要缺锚：{anchor}");
    }
    // §Q6 转录锚（asm 站直录——摘要体行）。
    for anchor in [
        "0x6f1f2992: jmp 0x6f892d20",
        "0x6f892d34: jmp 0x6f88e130",
        "0x6f893829: lea ecx, [eax + 0x2d4]",
        "0x6f893858: call 0x6f89ea30",
        "0x6f893876: call 0x6f8aa520",
        "0x6f6608e8: cmp dword ptr [esi + 0x3c], 0",
        "0x6f6608ee: or dword ptr [esi + 0x20], 2",
        "0x6f88e172: call 0x6f88ca30",
        "0x6f88e188: call 0x6f46f440",
        "0x6f88e195: call 0x6f88cb10",
        "0x6f88e1cf: call 0x6f898560",
        "0x6f88e1da: or dword ptr [esi + 0x5c], 4",
    ] {
        assert!(st.contains(anchor), "static 摘要缺 §Q6 站锚：{anchor}");
    }

    let em = std::fs::read_to_string(repo_root().join("evidence/summaries/jgap-ev-emu.txt"))
        .expect("emu 摘要在库");
    for anchor in [
        "[PASS] E8.flag≠0 支：迭代原语命中→item 返回",
        "[PASS] E8.[item+0x3c]≤0 → 旗 or 2 + vt+0xc8 调",
        "[PASS] E8.写后旗=2",
        "[PASS] E9a.守卫域空（对全 1）→ 0x6f89ea30 不调",
        "[PASS] E9a.FUN_6f6698f0(unit) 仍命中",
        "[PASS] E9b.守卫域非空 → 0x6f89ea30(guard,unit) 调",
        "[PASS] E9b.第二实体门后 0x6f8aa520 调",
    ] {
        assert!(em.contains(anchor), "emu 摘要缺锚：{anchor}");
    }
}

/// 0x6f1f2980 门：null 句柄（FUN_6f1d1550 miss）→静默 ret＝零副作用零登记。
#[test]
fn q6_entry_null_handle_silent() {
    let mut core = TickExecCore::new();
    let out = call_ok(&mut core, "RecycleGuardPosition", &[h_s(0)]);
    assert_eq!(out.value, 0, "V 型静默返 null 槽");
    assert!(
        core.guard_registrations().is_empty()
            && core.guard_flags_walks().is_empty()
            && core.guard_refreshes().is_empty(),
        "null 门零站零登记"
    );
    // 未知句柄（表外域）同静默。
    let out = call_ok(&mut core, "RecycleGuardPosition", &[h_s(0x1234_5678)]);
    assert_eq!(out.value, 0);
    assert!(core.guard_registrations().is_empty());
}

/// emu E9a 对拍：守卫域空（对全 1）→FUN_6f89ea30 零站；FUN_6f6698f0 读面
/// 仍命中（显式注入非 0＝读面分立）；FUN_6f6608c0(unit,0) 清旗支照走。
#[test]
fn q6_emu_e9a_empty_guard_chain_zero_registration() {
    let mut core = TickExecCore::new();
    let p0 = player(&mut core, 0);
    let u = make_unit(&mut core, p0, fourcc(b"hfoo"));
    // 单位侧实体注入非 0（emu E9a「FUN_6f6698f0 仍命中」）。
    core.set_unit_side_entity(u, 0x7777);
    // 玩家域 guard 链缺省缺席＝掩码对全 1 空链语义（产品缺省=空）。
    call_ok(&mut core, "RecycleGuardPosition", &[h_s(u)]);
    let regs = core.guard_registrations();
    assert_eq!(regs.len(), 1, "FUN_6f893810 每次恰一条登记");
    assert!(
        regs[0].guard_head.is_none(),
        "emu E9a：守卫域空→0x6f89ea30 不调"
    );
    assert!(regs[0].second_head.is_none());
    // FUN_6f6698f0 读面在档（登记面之外——本套件以显式注入读回语义分立）。
    // walk：FUN_6f892d20 串接 push 0＝清旗支（能力链空→零成员 walk）。
    let walks = core.guard_flags_walks();
    assert_eq!(walks.len(), 1);
    assert!(!walks[0].set, "FUN_6f6608c0(unit,0)＝flag=0 清旗支");
    assert!(walks[0].members.is_empty(), "能力链空→零成员");
    // refresh 站面（主线到达＝三门未触发）。
    let refs = core.guard_refreshes();
    assert_eq!(refs.len(), 1);
    assert_eq!(refs[0].early_exit, None, "三门未触发");
}

/// emu E9b 对拍前半：守卫域非空→FUN_6f89ea30(guard,unit) 站（登记面
/// guard_head=Some）；子链缺席→FUN_6f8aa520 零站。
#[test]
fn q6_emu_e9b_first_registration() {
    let mut core = TickExecCore::new();
    let p0 = player(&mut core, 0);
    let u = make_unit(&mut core, p0, fourcc(b"hfoo"));
    core.set_unit_side_entity(u, 0x8888);
    core.set_guard_chain(0, chain(0x6f89));
    call_ok(&mut core, "RecycleGuardPosition", &[h_s(u)]);
    let regs = core.guard_registrations();
    assert_eq!(regs.len(), 1);
    assert_eq!(
        regs[0].guard_head,
        Some(0x6f89),
        "emu E9b：非空→0x6f89ea30(guard,unit) 调"
    );
    assert!(regs[0].second_head.is_none(), "子链缺席→0x6f8aa520 门不过");
}

/// emu E9b 对拍后半：第二实体门（`[ebx+0x34]&[ebx+0x30]`≠全 1＋FUN_6f044150
/// 首取非 0）→FUN_6f8aa520(第二实体,unit) 站。
#[test]
fn q6_emu_e9b_second_registration() {
    let mut core = TickExecCore::new();
    let p0 = player(&mut core, 0);
    let u = make_unit(&mut core, p0, fourcc(b"hfoo"));
    core.set_unit_side_entity(u, 0x8888);
    core.set_guard_chain(0, chain(0x6f89));
    core.set_unit_side_subchain(u, chain(0x6f8a));
    call_ok(&mut core, "RecycleGuardPosition", &[h_s(u)]);
    let regs = core.guard_registrations();
    assert_eq!(regs.len(), 1);
    assert_eq!(regs[0].guard_head, Some(0x6f89));
    assert_eq!(
        regs[0].second_head,
        Some(0x6f8a),
        "emu E9b：第二实体门后 0x6f8aa520 调"
    );
    // 单位侧 miss→双实体门不过→两站全零（门序 ④ test ebx 前置）。
    let mut core2 = TickExecCore::new();
    let p0 = player(&mut core2, 0);
    let u2 = make_unit(&mut core2, p0, fourcc(b"hfoo"));
    core2.set_guard_chain(0, chain(0x6f89));
    call_ok(&mut core2, "RecycleGuardPosition", &[h_s(u2)]);
    assert!(
        core2.guard_registrations()[0].guard_head.is_none(),
        "FUN_6f6698f0 miss（缺省 0）→FUN_6f89ea30 门不过"
    );
}

/// emu E8 对拍＋补录对拍：置旗支写后旗=2（E8）；FUN_6f88e130 置位路径
/// FUN_6f6608c0(unit,1)→`or 2`；随后 RecycleGuardPosition 主串接清旗支
/// →`and ~2`＝写后旗=0（本窗补录 flag=0 支）。
#[test]
fn q6_emu_e8_flag_walk_bit_level() {
    let mut core = TickExecCore::new();
    let p0 = player(&mut core, 0);
    let u = make_unit(&mut core, p0, fourcc(b"hfoo"));
    let abil = fourcc(b"AIat");
    call_ok(&mut core, "UnitAddAbility", &[h_s(u), int_s(abil)]);
    // 置位路径触发（链非空→FUN_6f6608c0(unit,1) 置旗支——emu E8 flag≠0 支）。
    core.set_unit_side_entity(u, 0x9999);
    core.set_guard_chain(0, chain(0x6f8b));
    call_ok(&mut core, "RecycleGuardPosition", &[h_s(u)]);
    assert_eq!(core.ability_flag_20(u, abil), 2, "emu E8：置旗支写后旗=2");
    let walks = core.guard_flags_walks();
    assert_eq!(walks.len(), 2, "主串接清旗支＋刷新置旗支各一条");
    assert!(!walks[0].set, "第一条＝FUN_6f892d20 串接 flag=0 支");
    assert!(walks[1].set, "第二条＝FUN_6f88e130 置位路径 flag=1 支");
    assert_eq!(walks[1].members, vec![abil], "成员=能力链成员序");
    // 清旗支（本窗补录 flag=0 支＝`and ~2`＋vt+0xc4）——再跑主串接。
    call_ok(&mut core, "RecycleGuardPosition", &[h_s(u)]);
    assert_eq!(
        core.ability_flag_20(u, abil),
        0,
        "补录：清旗支写后旗=0（and ~2 位级）"
    );
    let walks = core.guard_flags_walks();
    // 第二跑时 bit4 已置（第一跑置位）→FUN_6f88e130 走 0x6f88e226 收尾
    //（不置旗）→第二跑恰主串接清旗支 1 条。
    assert_eq!(
        walks.len(),
        3,
        "第二跑：仅主串接清旗支（bit4 已置零置旗站）"
    );
    assert!(!walks[2].set, "第二跑条目＝清旗支");
}

/// FUN_6f88e130 门序：`[unit+0x5c]&0x100`（死亡/移除族位）→三门早退
/// （零站收尾）；vt+0x114 bit0x10 注入→三门早退。
#[test]
fn q6_refresh_gates_early_exit() {
    let mut core = TickExecCore::new();
    let p0 = player(&mut core, 0);
    let u = make_unit(&mut core, p0, fourcc(b"hfoo"));
    core.set_guard_chain(0, chain(0x6f8c));
    core.set_unit_side_entity(u, 0x6666);
    core.set_unit_flags_5c(u, 0x100);
    call_ok(&mut core, "RecycleGuardPosition", &[h_s(u)]);
    let refs = core.guard_refreshes();
    assert_eq!(refs.len(), 1);
    assert_eq!(refs[0].early_exit, Some(1), "0x100 门早退");
    assert!(
        core.guard_registrations()[0].guard_head == Some(0x6f8c),
        "FUN_6f893810 注册站在 FUN_6f88e130 门之前（串接序不拦）"
    );
    assert!(
        !refs[0].guard_notify_call && !refs[0].set_mark && !refs[0].set_flags_walk,
        "早退零站"
    );
    assert!(
        core.guard_registrations()[0].guard_head.is_some(),
        "FUN_6f893810 注册站在 FUN_6f88e130 门之前（串接序不拦）"
    );

    let mut core2 = TickExecCore::new();
    let p0 = player(&mut core2, 0);
    let u2 = make_unit(&mut core2, p0, fourcc(b"hfoo"));
    core2.set_guard_chain(0, chain(0x6f8d));
    core2.set_vt114_flag10(u2, true);
    call_ok(&mut core2, "RecycleGuardPosition", &[h_s(u2)]);
    let refs = core2.guard_refreshes();
    assert_eq!(refs[0].early_exit, Some(2), "vt+0x114 bit0x10 门早退");
}

/// 中立招募三门位：owner==0xc∧`[unit+0x248]` bit4==0→FUN_6f88ca30 站；
/// SUMMONED 置位/owner 非 0xc→零站。
#[test]
fn q6_neutral_recruit_gate_triple() {
    let mut core = TickExecCore::new();
    let neutral = player(&mut core, 0xc);
    let u = make_unit(&mut core, neutral, fourcc(b"nfig"));
    call_ok(&mut core, "RecycleGuardPosition", &[h_s(u)]);
    assert!(
        core.guard_refreshes()[0].neutral_recruit_call,
        "owner==0xc∧非 SUMMONED→0x6f88ca30 站"
    );

    let mut core2 = TickExecCore::new();
    let neutral = player(&mut core2, 0xc);
    let u2 = make_unit(&mut core2, neutral, fourcc(b"nfig"));
    core2.set_unit_class_bits(u2, 0x4);
    call_ok(&mut core2, "RecycleGuardPosition", &[h_s(u2)]);
    assert!(
        !core2.guard_refreshes()[0].neutral_recruit_call,
        "SUMMONED 置位→招募门不过"
    );

    let mut core3 = TickExecCore::new();
    let p0 = player(&mut core3, 0);
    let u3 = make_unit(&mut core3, p0, fourcc(b"hfoo"));
    call_ok(&mut core3, "RecycleGuardPosition", &[h_s(u3)]);
    assert!(
        !core3.guard_refreshes()[0].neutral_recruit_call,
        "owner 非 0xc→招募门不过"
    );
}

/// 能力键显式输入：FUN_6f5c6050(1,0,1,1) 体未逐＝键缺省 miss；注入命中→
/// FUN_6f88cb10 站（ebx≠0 门）。
#[test]
fn q6_ability_key_explicit_input() {
    let mut core = TickExecCore::new();
    let p0 = player(&mut core, 0);
    let u = make_unit(&mut core, p0, fourcc(b"hfoo"));
    let abil = fourcc(b"Agld");
    call_ok(&mut core, "UnitAddAbility", &[h_s(u), int_s(abil)]);
    // 缺省 miss（键体未逐＝不猜）。
    call_ok(&mut core, "RecycleGuardPosition", &[h_s(u)]);
    let refs = core.guard_refreshes();
    assert!(
        !refs[0].ability_hit && !refs[0].refresh_call,
        "键缺省 miss→FUN_6f46f440 零命中→0x6f88cb10 零站"
    );
    // 注入命中。
    core.set_guard_ability_key(Some(abil));
    call_ok(&mut core, "RecycleGuardPosition", &[h_s(u)]);
    let refs = core.guard_refreshes();
    assert!(
        refs[1].ability_hit && refs[1].refresh_call,
        "命中→0x6f88cb10 站"
    );
}

/// 主线置位路径：链非空→FUN_6f898560(guard,unit) 站＋`or [unit+0x5c],4`
/// ＋FUN_6f6608c0(unit,1) 早出口＝eb 支不走（零广播）。
#[test]
fn q6_mainline_set_mark_early_exit_no_broadcast() {
    let mut core = TickExecCore::new();
    let p0 = player(&mut core, 0);
    let u = make_unit(&mut core, p0, fourcc(b"hfoo"));
    let abil = fourcc(b"Agld");
    call_ok(&mut core, "UnitAddAbility", &[h_s(u), int_s(abil)]);
    core.set_guard_ability_key(Some(abil));
    core.set_guard_chain(0, chain(0x6f8e));
    call_ok(&mut core, "RecycleGuardPosition", &[h_s(u)]);
    let refs = core.guard_refreshes();
    assert!(refs[0].guard_notify_call, "0x6f898560(guard,unit) 站命中");
    assert!(refs[0].set_mark, "`or 4` 置位");
    assert!(refs[0].set_flags_walk, "FUN_6f6608c0(unit,1) 置旗走查");
    assert!(
        refs[0].broadcasts.is_empty(),
        "早出口（0x6f88e1ea）＝eb 支不走"
    );
    let flags = core.unit_flags_5c(u).expect("unit 在表");
    assert!(flags & 0x4 != 0, "[unit+0x5c] bit4 置位位级");
}

/// 主线 bit4 已置→0x6f88e226 收尾（不置位不置旗、零广播站）。
#[test]
fn q6_mark_already_set_tail_exit() {
    let mut core = TickExecCore::new();
    let p0 = player(&mut core, 0);
    let u = make_unit(&mut core, p0, fourcc(b"hfoo"));
    core.set_unit_flags_5c(u, 0x4);
    core.set_guard_chain(0, chain(0x6f8f));
    call_ok(&mut core, "RecycleGuardPosition", &[h_s(u)]);
    let refs = core.guard_refreshes();
    assert_eq!(refs[0].early_exit, None);
    assert!(refs[0].guard_notify_call);
    assert!(
        !refs[0].set_mark && !refs[0].set_flags_walk,
        "bit4 已置零写站"
    );
    assert!(refs[0].broadcasts.is_empty());
}

/// eb 支十二槽广播循环（本窗补录尾段）：owner 槽链空＋ebx≠0→slot 0..0xc
/// 逐槽 FUN_6f1c3330→掩码对≠全 1→FUN_6f635580(unit;guard,1) 站；广播序＝
/// 槽升序。owner 槽（7）不在广播注入集＝主线 miss 走 eb 支。
#[test]
fn q6_eb_branch_twelve_slot_broadcasts() {
    let mut core = TickExecCore::new();
    let p7 = player(&mut core, 7);
    let u = make_unit(&mut core, p7, fourcc(b"hfoo"));
    let abil = fourcc(b"Agld");
    call_ok(&mut core, "UnitAddAbility", &[h_s(u), int_s(abil)]);
    core.set_guard_ability_key(Some(abil));
    // 十二槽：0/5/11 注入非空链（owner 槽 7 缺席＝主线 miss）→广播序=槽升序。
    core.set_guard_chain(0, chain(0x1100));
    core.set_guard_chain(5, chain(0x1500));
    core.set_guard_chain(11, chain(0x1b00));
    // 空链显式注入（掩码对全 1）＝缺省缺席同语义，一处核对面。
    core.set_guard_chain(3, empty_chain());
    call_ok(&mut core, "RecycleGuardPosition", &[h_s(u)]);
    let refs = core.guard_refreshes();
    assert!(
        !refs[0].guard_notify_call,
        "owner 槽 guard 链空＝主线 eb 支进入条件"
    );
    assert!(refs[0].ability_hit, "ebx≠0 门");
    assert_eq!(
        refs[0].broadcasts,
        vec![0x1100, 0x1500, 0x1b00],
        "十二槽循环（cmp edi,0xc 界）空槽跳过＝FUN_6f635580 站实参序"
    );
}

/// FUN_6f893810 门序补拍：掩码对空但 head 有值（不一致态＝掩码对门优先）→
/// FUN_6f89ea30 零站；子链掩码对全 1→FUN_6f8aa520 门不过。
#[test]
fn q6_mask_pair_gate_precedence() {
    let mut core = TickExecCore::new();
    let p0 = player(&mut core, 0);
    let u = make_unit(&mut core, p0, fourcc(b"hfoo"));
    core.set_unit_side_entity(u, 0x7777);
    core.set_guard_chain(
        p0,
        GuardChainRecord {
            mask_lo: 0xffff_ffff,
            mask_hi: 0xffff_ffff,
            head: Some(0x6f90),
        },
    );
    call_ok(&mut core, "RecycleGuardPosition", &[h_s(u)]);
    let regs = core.guard_registrations();
    assert!(
        regs[0].guard_head.is_none(),
        "掩码对全 1（空）→FUN_6f044150 门不过（head 值不越门）"
    );
    // 主链通＋子链空掩码对→第二站零。
    let mut core2 = TickExecCore::new();
    let p0 = player(&mut core2, 0);
    let u2 = make_unit(&mut core2, p0, fourcc(b"hfoo"));
    core2.set_unit_side_entity(u2, 0x7777);
    core2.set_guard_chain(0, chain(0x6f91));
    core2.set_unit_side_subchain(u2, empty_chain());
    call_ok(&mut core2, "RecycleGuardPosition", &[h_s(u2)]);
    let regs = core2.guard_registrations();
    assert_eq!(regs[0].guard_head, Some(0x6f91));
    assert!(
        regs[0].second_head.is_none(),
        "`[ebx+0x34]&[ebx+0x30]`==全 1→FUN_6f8aa520 门不过"
    );
}
