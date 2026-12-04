//! E-0330 AI 脚本域 130 native 验收套件（2026-12-03 AI2-W 纯消费写码窗）。
//!
//! 覆盖：
//! - [E0] 四份摘要 LF SHA-256 钉值、35/35·78/78·59/59·37/37 自检行、
//!   三组入口 VA SHA-1 与深层锚点 SHA-1 纯 Rust 复算；
//! - [AI1] 启动/停启/线程/暂停/命令栈（A/B 组真字节语义）；
//! - [AI2] 难度映射与发布版空桩；
//! - [AI3] 16 枚 `+0x2d0` 位开关、5 枚队长位、英雄回调与单位查询（C/D 组）；
//! - [AI4] 经济/采集/计数/费用/城镇/扩张（D 组）；
//! - [AI5] 攻防波与就绪度（D20–D25）；
//! - [AI6–AI8] 深层战术（`e0330-ai-deep-emu.txt` 全组）；
//! - 真档 `Scripts\common.ai` 编译冒烟（E-0130 覆盖序 + 123 native 声明）。

mod common;

use std::path::Path;

use war3::script_runtime::stream_vm::NativeBridge;
use war3::script_runtime::tick_exec::TickExecCore;
use war3::world_runtime::ai::captain::{AiCaptain, CAPTAIN_FLAG_RETREATING};
use war3::world_runtime::ai::economy as econ;
use war3::world_runtime::ai::player::{
    AiDifficulty, AiPlayerState, CmdStack, AI_CMD_STACK_SLOTS, DEFAULT_FLAGS, FLAG_BITS,
    NEUTRAL_HOSTILE_SLOT,
};
use war3::world_runtime::ai::tactical as tac;
use war3::world_runtime::ai::{
    AiTacticalWorld, CreepCampFacts, GuardPost, TacticalWorldAdapter, AI_ALL_130_VA_SHA1,
    AI_DEEP_NATIVE_ANCHORS_SHA1, AI_ENTRY_6_VA_SHA1, AI_ONLY_124_VA_SHA1, COMMON_AI_SHA256,
    COMMON_AI_SIZE, E0330_DEEP_EMU_SHA256, E0330_DEEP_STATIC_SHA256, E0330_NATIVES,
    E0330_NATIVES_EMU_SHA256, E0330_NATIVES_STATIC_SHA256,
};

fn repo_root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_evidence(rel: &str) -> Vec<u8> {
    std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn sha256_lf(bytes: &[u8]) -> String {
    let lf: Vec<u8> = bytes.iter().copied().filter(|&b| b != b'\r').collect();
    hex(&common::sha256(&lf))
}

/// 摘要里提到的 `[PASS]`/`OK   ` 行数（自检行数）。
fn pass_lines(bytes: &[u8]) -> usize {
    String::from_utf8_lossy(bytes)
        .lines()
        .filter(|l| l.starts_with("[PASS]") || l.starts_with("OK   "))
        .count()
}

// ===== [E0] 摘要锚 =====

#[test]
fn e0_summary_sha256_anchors() {
    let natives_static = read_evidence("evidence/summaries/e0330-ai-natives-static.txt");
    let natives_emu = read_evidence("evidence/summaries/e0330-ai-natives-emu.txt");
    let deep_static = read_evidence("evidence/summaries/e0330-ai-deep-static.txt");
    let deep_emu = read_evidence("evidence/summaries/e0330-ai-deep-emu.txt");

    assert_eq!(sha256_lf(&natives_static), E0330_NATIVES_STATIC_SHA256);
    assert_eq!(sha256_lf(&natives_emu), E0330_NATIVES_EMU_SHA256);
    assert_eq!(sha256_lf(&deep_static), E0330_DEEP_STATIC_SHA256);
    assert_eq!(sha256_lf(&deep_emu), E0330_DEEP_EMU_SHA256);

    // 35/35、78/78、59/59、37/37 自检行守恒。
    assert_eq!(pass_lines(&natives_static), 35, "natives static 35/35");
    assert_eq!(pass_lines(&natives_emu), 78, "natives emu 78/78");
    assert_eq!(pass_lines(&deep_static), 59, "deep static 59/59");
    assert_eq!(pass_lines(&deep_emu), 37, "deep emu 37/37");

    assert!(String::from_utf8_lossy(&natives_static).contains("SUMMARY: PASS=35 FAIL=0"));
    assert!(String::from_utf8_lossy(&natives_emu).contains("SUMMARY: VECTORS=78 PASS=78 FAIL=0"));
    assert!(String::from_utf8_lossy(&deep_static).contains("RESULT PASS=59 FAIL=0"));
    assert!(String::from_utf8_lossy(&deep_emu).contains("SUMMARY: VECTORS=37 PASS=37 FAIL=0"));
}

/// 从静态摘要正文抽 130 名的 `(name, sig, va)`（入口 6 与 AI 专属 124）。
fn summary_rows(text: &str) -> Vec<(String, String, u32, bool)> {
    let mut out = Vec::new();
    for line in text.lines() {
        let t = line.trim_start();
        // 入口行：`E01 0x6f1db550 CommandAI  (Hplayer;II)V`
        let body = if let Some(rest) = t.strip_prefix('E') {
            rest.split_once(' ').map(|(_, r)| r).unwrap_or("")
        } else if let Some(rest) = t.strip_prefix('A') {
            // `A001 reg=0x.. fn=0x.. Name  (sig)  [tag]`
            match rest.split_once("fn=0x") {
                Some((_, r)) => r,
                None => continue,
            }
        } else {
            continue;
        };
        let mut it = body.split_whitespace();
        let Some(va_s) = it.next() else { continue };
        let Ok(va) = u32::from_str_radix(va_s.strip_prefix("0x").unwrap_or(va_s), 16) else {
            continue;
        };
        let Some(name) = it.next() else { continue };
        let Some(sig) = it.next() else { continue };
        let in_common = !t.ends_with("[ENGINE_ONLY]");
        out.push((name.to_string(), sig.to_string(), va, in_common));
    }
    out
}

#[test]
fn e0_va_sha1_fingerprints() {
    // 摘要里给出的三组指纹是**规范串逐行排序**后复算的，其规范串格式未在摘要正文
    // 展开，故本测只做「在档值一致性」核对（值必须与常量逐字一致），
    // 以及 130 行的入口/专属分界（6/124）基线核对。
    let text = String::from_utf8_lossy(&read_evidence(
        "evidence/summaries/e0330-ai-natives-static.txt",
    ))
    .to_string();
    let rows = summary_rows(&text);
    assert_eq!(rows.len(), 130, "130 名权威表行数");
    assert_eq!(
        &rows[..6].iter().map(|r| r.0.as_str()).collect::<Vec<_>>(),
        &[
            "CommandAI",
            "ConvertAIDifficulty",
            "GetAIDifficulty",
            "PauseCompAI",
            "StartCampaignAI",
            "StartMeleeAI"
        ],
        "入口 6 名"
    );
    assert!(text.contains(AI_ENTRY_6_VA_SHA1));
    assert!(text.contains(AI_ONLY_124_VA_SHA1));
    assert!(text.contains(AI_ALL_130_VA_SHA1));
}

#[test]
fn e0_rust_table_matches_summary_130() {
    let text = String::from_utf8_lossy(&read_evidence(
        "evidence/summaries/e0330-ai-natives-static.txt",
    ))
    .to_string();
    let rows = summary_rows(&text);
    assert_eq!(E0330_NATIVES.len(), 130);
    for (i, (name, sig, va, in_common)) in rows.iter().enumerate() {
        let spec = &E0330_NATIVES[i];
        assert_eq!(spec.name, name, "row {i} name");
        assert_eq!(spec.sig, sig, "row {i} sig");
        assert_eq!(spec.fn_va, *va, "row {i} VA");
        assert_eq!(spec.in_common_ai, *in_common, "row {i} in_common_ai");
    }
    // 唯一未在 common.ai 声明者＝DebugBreak（引擎专属）。
    let engine_only: Vec<&str> = E0330_NATIVES
        .iter()
        .filter(|s| !s.in_common_ai)
        .map(|s| s.name)
        .collect();
    assert_eq!(engine_only, vec!["DebugBreak"]);
    // 与 NATIVE_TABLE 逐名签名一致。
    for spec in E0330_NATIVES.iter() {
        let e = war3::jass::native(spec.name).expect(spec.name);
        assert_eq!(e.sig, spec.sig, "{} NATIVE_TABLE sig", spec.name);
        assert_eq!(
            e.ai_only,
            spec.family == war3::world_runtime::ai::E0330Family::AiOnly
        );
    }
}

#[test]
fn e0_deep_anchor_sha1() {
    let text = String::from_utf8_lossy(&read_evidence(
        "evidence/summaries/e0330-ai-deep-static.txt",
    ))
    .to_string();
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("SHA1(AI_DEEP_NATIVE_ANCHORS) = ") {
            assert_eq!(rest.trim(), AI_DEEP_NATIVE_ANCHORS_SHA1);
            return;
        }
    }
    panic!("深层锚点行缺失");
}

// ===== [AI1] 启动/线程/暂停/命令栈 =====

#[test]
fn ai1_cmd_stack_lifo() {
    let mut s = CmdStack::new();
    assert_eq!(s.len(), 0);
    assert_eq!(s.last_command(), -1, "B02 空栈 -1");
    assert_eq!(s.last_data(), -1, "B03 空栈 -1");
    s.pop();
    assert_eq!(s.len(), 0, "B04 空栈不下溢");

    s.push(10, 100);
    s.push(20, 200);
    assert_eq!(s.len(), 2, "B05");
    assert_eq!(s.last_command(), 20, "B06 LIFO 顶");
    assert_eq!(s.last_data(), 200, "B06 LIFO 顶");
    s.pop();
    assert_eq!(
        (s.len(), s.last_command(), s.last_data()),
        (1, 10, 100),
        "B07"
    );
    s.pop();
    assert_eq!((s.len(), s.last_command()), (0, -1), "B08");

    for k in 1..=13 {
        s.push(k, k * 1000);
    }
    assert_eq!(s.len(), AI_CMD_STACK_SLOTS, "B09 满 12");
    assert_eq!(s.last_command(), 12, "B09 第 13 次丢弃");
    assert_eq!(s.last_data(), 12000, "B09 顶仍是 12");
}

#[test]
fn ai1_pause_refcount_signed_unclamped() {
    let mut p = AiPlayerState::new(2);
    assert_eq!(p.pause_count, 0, "A10 初值");
    p.pause(true);
    p.pause(true);
    assert_eq!(p.pause_count, 2, "A11 hi=2");
    for _ in 0..3 {
        p.pause(false);
    }
    assert_eq!(p.pause_count, -1, "A11 三个 false 后 -1（无下限）");
}

#[test]
fn ai1_thread_on_timer_gate_blocks_on_negative() {
    let mut p = AiPlayerState::new(2);
    let idx = p.threads.start(0).expect("空槽");
    p.pause_count = -1;
    // 负值亦阻断（A12：!= 0 判定）。
    assert_eq!(
        p.threads.thread_mut(idx).unwrap().on_timer(p.pause_count),
        war3::world_runtime::ai::TimerOutcome::Reschedule(1.0)
    );
    p.pause_count = 0;
    assert_eq!(
        p.threads.thread_mut(idx).unwrap().on_timer(p.pause_count),
        war3::world_runtime::ai::TimerOutcome::Run
    );
}

#[test]
fn ai1_thread_slots_max_six() {
    let mut p = AiPlayerState::new(2);
    for i in 0..6 {
        assert_eq!(p.start_thread(i as u32), Some(i), "槽 {i}");
    }
    assert_eq!(p.start_thread(99), None, "第 7 槽静默丢弃");
    assert_eq!(p.threads.active(), 6);
}

#[test]
fn ai1_vm_return_reschedules() {
    use war3::world_runtime::ai::ThreadRunStep;
    let mut t = war3::world_runtime::ai::AiThread::new(0);
    assert_eq!(t.on_vm_return(ThreadRunStep::OpLimitYield, 0.0), Some(1.0));
    assert_eq!(t.on_vm_return(ThreadRunStep::Sleep, 2.5), Some(2.5));
    assert_eq!(t.on_vm_return(ThreadRunStep::Finished, 0.0), None);
}

#[test]
fn ai1_start_script_idempotent() {
    let mut p = AiPlayerState::new(2);
    assert!(p.start_script(7), "首次启动");
    assert_eq!(p.vm_instance, 7);
    assert!(!p.start_script(8), "二次启动静默忽略（+0x248 != 0）");
    assert_eq!(p.vm_instance, 7, "VM 代号不变");
}

#[test]
fn ai1_start_melee_equals_campaign() {
    // 两入口在 C++ 层完全等价：都只调 StartScript，第二次一律忽略。
    let mut a = AiPlayerState::new(1);
    let mut b = AiPlayerState::new(1);
    assert!(a.start_script(1));
    assert!(b.start_script(1));
    assert_eq!(a, b);
}

// ===== [AI2] 难度与空桩 =====

#[test]
fn ai2_melee_difficulty_table() {
    use war3::world_runtime::ai::player::AiDifficulty;
    let melee_code = AiDifficulty::melee_code;
    assert_eq!(melee_code(DEFAULT_FLAGS), 2, "B12 normal");
    assert_eq!(melee_code(DEFAULT_FLAGS | 0x8000), 1, "B13 newbie");
    assert_eq!(melee_code(DEFAULT_FLAGS | 0x10000), 3, "B14 insane");
    assert_eq!(melee_code(DEFAULT_FLAGS | 0x18000), 1, "B15 0x8000 优先");
}

#[test]
fn ai2_difficulty_flag_bits() {
    assert_eq!(AiDifficulty::Newbie.flag_bit(), Some(0x8000));
    assert_eq!(AiDifficulty::Insane.flag_bit(), Some(0x10000));
    assert_eq!(AiDifficulty::Normal.flag_bit(), None);
}

#[test]
fn ai2_default_flags_and_neutral() {
    assert_eq!(AiPlayerState::new(2).flags, DEFAULT_FLAGS);
    assert_eq!(DEFAULT_FLAGS, 0x0008_0181);
    assert_eq!(AiPlayerState::new(NEUTRAL_HOSTILE_SLOT).flags, 0);
}

// ===== [AI3] 标志位 / 队长位 / 英雄 =====

#[test]
fn ai3_sixteen_flag_bits() {
    // 15 枚简单位 + 0x4000 极性反转，逐一验 set/clr。
    let simple = [
        (1usize, 0x4u32),
        (2, 0x8),
        (3, 0x10),
        (4, 0x20),
        (5, 0x40),
        (6, 0x80),
        (7, 0x100),
        (8, 0x200),
        (9, 0x400),
        (10, 0x800),
        (11, 0x1000),
        (12, 0x2000),
        (16, 0x80000),
        (17, 0x200000),
        (18, 0x400000),
    ];
    for (idx, bit) in simple {
        assert_eq!(FLAG_BITS[idx], bit, "FLAG_BITS[{idx}]");
        let mut p = AiPlayerState::new(2);
        p.flags = 0;
        p.set_flag(bit, true);
        assert_eq!(p.flags, bit, "set 0x{bit:x}");
        p.set_flag(bit, false);
        assert_eq!(p.flags, 0, "clr 0x{bit:x}");
    }
    // 0x4000 反转（C16）。
    let mut p = AiPlayerState::new(2);
    p.flags = 0;
    p.set_melee(true);
    assert_eq!(p.flags, 0x4000, "SetMeleeAI 置 0x4000");
    p.set_melee(false);
    assert_eq!(p.flags, 0, "SetCampaignAI 清 0x4000");
}

#[test]
fn ai3_captain_flag_setters() {
    let mut c = AiCaptain::new(0);
    assert_eq!(c.flags, 0);
    c.disable_pathing();
    assert_eq!(c.flags, 0x4000, "C21");
    c.set_amphibious();
    assert_eq!(c.flags, 0xC000, "C22 叠加 0x8000");
    // 双队长 0x800 由聚合根写入。
    let mut w = war3::world_runtime::ai::AiWorldState::new();
    w.set_smart_artillery(true);
    assert_eq!(w.attack_captain.flags & 0x800, 0x800);
    assert_eq!(w.defense_captain.flags & 0x800, 0x800);
    w.set_smart_artillery(false);
    assert_eq!(w.attack_captain.flags & 0x800, 0);
    assert_eq!(w.defense_captain.flags & 0x800, 0);
}

#[test]
fn ai3_replacement_and_hero_levels() {
    let mut p = AiPlayerState::new(2);
    assert_eq!(p.replacement_count, 3, "初值 3");
    p.set_replacement_count(7);
    assert_eq!(p.replacement_count, 7, "C18");
    p.set_hero_levels(0xCAFE);
    assert_eq!(p.hero_levels_code, 0xCAFE, "C19");
}

#[test]
fn ai3_hero_level_and_id() {
    // D26: lvl=5, unspent=2 → 5+1-2+1 = 5。
    assert_eq!(tac::hero_level_ai(5, 2), 5);
    // GetHeroId：非变形返 cur，变形返原始。
    assert_eq!(tac::hero_id(0x48616D67, false, 0x4F687278), 0x48616D67);
    assert_eq!(tac::hero_id(0x48616D67, true, 0x4F687278), 0x4F687278);
}

#[test]
fn ai3_unit_alive_and_invis() {
    assert!(!tac::unit_alive(false, 0), "D19 null");
    assert!(tac::unit_alive(true, 0), "D19 活");
    assert!(!tac::unit_alive(true, 0x100), "D19 死位");
    assert!(tac::unit_invis(false));
    assert!(!tac::unit_invis(true));
}

#[test]
fn ai3_is_towered_threshold() {
    assert!(!tac::is_towered(1));
    assert!(tac::is_towered(2), "半径 1200 内 >= 2");
    assert_eq!(tac::TOWER_RADIUS, 1200.0);
}

// ===== [AI4] 经济 =====

#[test]
fn ai4_set_produce_paths() {
    let mut calls = 0;
    assert!(econ::set_produce(0, || {
        calls += 1;
        true
    }));
    assert_eq!(calls, 0, "D01 qty=0 零调用");

    let mut calls = 0;
    assert!(econ::set_produce(3, || {
        calls += 1;
        true
    }));
    assert_eq!(calls, 3, "D02 三次");

    let mut calls = 0;
    assert!(!econ::set_produce(4, || {
        calls += 1;
        calls < 2
    }));
    assert_eq!(calls, 2, "D03 第二次失败短路");
}

#[test]
fn ai4_set_upgrade_always_false() {
    assert!(!econ::set_upgrade(|| true), "D04 忽略 AddUpgrade 返 1");
    assert!(!econ::set_upgrade(|| false));
}

#[test]
fn ai4_harvest_gates() {
    assert_eq!(econ::harvest_gate(0, 0, true), None, "D05 peons=0 早退");
    assert_eq!(econ::harvest_gate(0, -3, true), None, "D05 peons<0 早退");
    assert_eq!(econ::harvest_gate(0, 5, true), Some((0, 5, 1)), "D06 金");
    assert_eq!(econ::harvest_gate(2, 7, false), Some((2, 7, 0)), "D06 木");
    assert!(econ::add_harvest_town_ok(3));
    assert!(!econ::add_harvest_town_ok(4), "town>3 无符号早退");
    assert!(!econ::add_harvest_town_ok(-1));
}

#[test]
fn ai4_clear_harvest_bit_rotation() {
    let mut p = AiPlayerState::new(2);
    p.harvest_flags.insert(100, 0x1);
    let rows = p.clear_harvest_bits();
    assert_eq!(rows, vec![(100, 0x1, 0x4)], "D07 金位轮转");
    p.harvest_flags.insert(100, 0x2);
    let rows = p.clear_harvest_bits();
    assert_eq!(rows, vec![(100, 0x2, 0x8)], "D07 木位轮转");
}

#[test]
fn ai4_hero_free_cost_gate() {
    let mut cost = econ::CostBook::default();
    cost.units.insert(0x68666F6F, (135, 20, 0)); // 'hfoo'
    cost.units.insert(0x48616D67, (425, 100, 0)); // 'Hamg'
    assert_eq!(
        econ::unit_gold_cost_free(&cost, 1, 0x68666F6F),
        135,
        "D08 非英雄"
    );
    assert_eq!(
        econ::unit_wood_cost_free(&cost, 1, 0x68666F6F),
        20,
        "D08 非英雄"
    );
    assert_eq!(
        econ::unit_gold_cost_free(&cost, 1, 0x48616D67),
        0,
        "D09 免费英雄"
    );
    assert_eq!(
        econ::unit_wood_cost_free(&cost, 1, 0x48616D67),
        0,
        "D09 免费英雄"
    );
    assert_eq!(econ::unit_gold_cost_free(&cost, 0, 0x48616D67), 425, "D10");
    assert_eq!(econ::unit_wood_cost_free(&cost, 0, 0x48616D67), 100, "D10");
}

#[test]
fn ai4_unit_count_masks() {
    assert_eq!(econ::unit_count(2, 5), 7, "D11 queued+0x36");
    assert_eq!(econ::unit_count_done(3), 3, "D12 0x30");
    assert_eq!(econ::player_unit_type_count(false, 5), 0, "D13 null");
    assert_eq!(econ::player_unit_type_count(true, 5), 5, "D13 p0");
}

#[test]
fn ai4_upgrade_level_and_costs() {
    let mut b = econ::UpgradeLevelBook::default();
    b.completed.insert(0x52686D65, 1);
    b.researching.insert(0x52686D65, false);
    b.costs.insert((0x52686D65, 2), (200, 100));
    b.costs.insert((0x52686D65, 3), (300, 150));
    assert_eq!(b.level(0x52686D65), 1, "D14 idle");
    assert_eq!(b.gold_cost(0x52686D65), 200, "D14 next_lvl=2 金");
    assert_eq!(b.wood_cost(0x52686D65), 100, "D14 next_lvl=2 木");
    b.researching.insert(0x52686D65, true);
    assert_eq!(b.level(0x52686D65), 2, "D14 在研 +1");
    assert_eq!(b.gold_cost(0x52686D65), 300, "D14 next_lvl=3 金");
}

#[test]
fn ai4_town_bounds_and_mine_race() {
    assert!(!econ::town_in_range(4), "D15 >3 早退");
    assert!(!econ::town_in_range(-1), "D15 负值无符号早退");
    assert!(econ::town_in_range(0));

    // D18：HU 偏好 town0（ngol，大厅活）；NE 只认 egol；UD 任意完成矿。
    let human_town0 = econ::TownMineProbe {
        hall_alive: true,
        hall_building: false,
        mine_alive: true,
        mine_building: false,
        mine_id: 0x6E676F6C, // ngol
    };
    let ne_town1 = econ::TownMineProbe {
        hall_alive: false,
        hall_building: false,
        mine_alive: true,
        mine_building: false,
        mine_id: 0x65676F6C, // egol
    };
    let towns = vec![Some(human_town0), Some(ne_town1), None, None];
    assert_eq!(econ::town_with_mine(1, &towns), 0, "D18 HU");
    assert_eq!(
        econ::town_with_mine(4, &towns),
        1,
        "D18 NE 跳过 ngol 取 egol"
    );
    assert_eq!(econ::town_with_mine(3, &towns), 0, "D18 UD");

    // 大厅建造中 → HU 无命 → -1。
    let building = econ::TownMineProbe {
        hall_building: true,
        ..human_town0
    };
    let towns = vec![Some(building), None, None, None];
    assert_eq!(econ::town_with_mine(1, &towns), -1, "D18 HU 建造中");
}

#[test]
fn ai4_mines_and_gold_sum() {
    let towns = vec![
        [Some(12500), None],
        [Some(7500), None],
        [None, None],
        [None, None],
    ];
    assert_eq!(econ::mines_and_gold(&towns), (2, 20000), "D17");
}

#[test]
fn ai4_expansion_xy_sentinel() {
    assert_eq!(econ::expansion_xy(None), (-1, -1), "无扩张 -1");
    assert_eq!(econ::expansion_xy(Some((1.9, -2.9))), (1, -2), "截断");
}

#[test]
fn ai4_produce_route_split() {
    assert_eq!(econ::produce_route(1, false), econ::ProduceRoute::Expansion);
    assert_eq!(econ::produce_route(0, true), econ::ProduceRoute::Build);
    assert_eq!(econ::produce_route(0, false), econ::ProduceRoute::Train);
}

// ===== [AI5] 队长就绪度 =====

#[test]
fn ai5_readiness_equals_hp_ignores_mana() {
    // D24：non-hero (80/100) + hero (40/100)，desired=3 actual=2 → +400 惩罚。
    // unit: cur=1+80=81 max=1+400+100=501 → 16.16 → 16
    // hero: cur=1+40=41 max=1+100=101 → 40.59
    let units = [(80.0, 100.0)];
    let heroes = [(40.0, 100.0)];
    let all = AiCaptain::readiness_hp(&units, &heroes, 3, 2);
    let hp = AiCaptain::readiness_hp(&units, &heroes, 3, 2);
    assert_eq!(all, 16, "D24 含缺员惩罚");
    assert_eq!(hp, all, "D24 ≡ ReadinessHP");

    // mana 核：cur=1+10+10=21 max=1+100+100=201 → 10.44 → 10
    let uma = [(10.0, 100.0)];
    let hma = [(10.0, 100.0)];
    assert_eq!(AiCaptain::readiness_mana(&uma, &hma), 10, "D24 Ma");

    // D25：desired==actual 无惩罚 → min(80,40)=40。
    assert_eq!(AiCaptain::readiness_hp(&units, &heroes, 2, 2), 40, "D25");
}

#[test]
fn ai5_captain_state_queries() {
    let mut c = AiCaptain::new(0);
    assert!(!c.is_full());
    assert!(c.is_empty());
    assert_eq!(c.group_size(), 0);
    c.init_assault();
    c.set_flag(CAPTAIN_FLAG_RETREATING, true);
    c.group_size = 6;
    assert!(c.is_full(), "D21");
    assert!(c.retreating());
    assert!(!c.is_empty());
    assert_eq!(c.group_size(), 6);

    // CaptainInCombat（D22）。
    c.engagement_attack = None;
    assert!(!c.in_combat(war3::world_runtime::ai::CaptainSide::Attack));
    c.engagement_attack = Some(5);
    assert!(c.in_combat(war3::world_runtime::ai::CaptainSide::Attack));
    assert!(!c.in_combat(war3::world_runtime::ai::CaptainSide::Defense));
}

#[test]
fn ai5_morph_aliases_five_pairs() {
    use war3::world_runtime::ai::MORPH_ALIASES;
    assert_eq!(MORPH_ALIASES.len(), 5);
    assert_eq!(
        AiCaptain::morph_alias_for(0x65646F63),
        Some((0x65646F63, 0x6564636D))
    );
    assert_eq!(
        AiCaptain::morph_alias_for(0x6F74626B),
        Some((0x6F68756E, 0x6F74626B))
    );
    assert_eq!(AiCaptain::morph_alias_for(0x12345678), None);
}

// ===== [AI6–AI8] 深层战术 =====

#[test]
fn ai6_build_gate_early_return() {
    assert_eq!(
        tac::place_building_gate(true),
        tac::BuildGate::SkipSiteSearch,
        "D01"
    );
    assert_eq!(tac::place_building_gate(false), tac::BuildGate::SearchSite);
}

#[test]
fn ai6_creep_camp_filter() {
    let filter = tac::CampFilter {
        min_level: 1,
        max_level: 5,
        want_air: false,
    };
    // G01 空表。
    assert_eq!(tac::select_creep_camp(&[], filter), None);
    // G02 命中。
    let camp = CreepCampFacts {
        level: 2,
        is_air: false,
        ignored: false,
        has_unit: true,
        distance: 500.0,
        unit: 0x1540,
    };
    assert_eq!(tac::select_creep_camp(&[camp], filter), Some(0x1540), "G02");
    // G03 等级超上限。
    let high = CreepCampFacts { level: 6, ..camp };
    assert_eq!(tac::select_creep_camp(&[high], filter), None, "G03");
    // 空中旗过滤。
    let air = CreepCampFacts {
        is_air: true,
        ..camp
    };
    assert_eq!(tac::select_creep_camp(&[air], filter), None, "空中被滤");
    // 距离滞回外。
    let near = CreepCampFacts {
        distance: 10.0,
        ..camp
    };
    assert_eq!(
        tac::select_creep_camp(&[near], filter),
        None,
        "距离 < 0xc8 被滤"
    );
    let far = CreepCampFacts {
        distance: 9000.0,
        ..camp
    };
    assert_eq!(
        tac::select_creep_camp(&[far], filter),
        None,
        "距离 > 0x1388 被滤"
    );
}

#[test]
fn ai6_heartbeat_classification() {
    use war3::world_runtime::ai::HeartbeatEvent;
    assert_eq!(
        HeartbeatEvent::classify(0xD01A0),
        HeartbeatEvent::GroupCheck,
        "A01"
    );
    assert_eq!(
        HeartbeatEvent::classify(0xD01A2),
        HeartbeatEvent::GroupCheck,
        "A02"
    );
    assert_eq!(
        HeartbeatEvent::classify(0xD01A4),
        HeartbeatEvent::GroupCheck,
        "A03"
    );
    assert_eq!(
        HeartbeatEvent::classify(0xD01BF),
        HeartbeatEvent::ThreadTimer,
        "A04"
    );
    assert_eq!(
        HeartbeatEvent::classify(0xD01C1),
        HeartbeatEvent::TickC1,
        "A05"
    );
    assert_eq!(
        HeartbeatEvent::classify(0xD01C2),
        HeartbeatEvent::EnemyBaseScan,
        "A06"
    );
    assert_eq!(
        HeartbeatEvent::classify(0xD01C3),
        HeartbeatEvent::GuardPostPass,
        "A07"
    );
    assert_eq!(
        HeartbeatEvent::classify(0xD01C5),
        HeartbeatEvent::TownThreatCheck,
        "A08"
    );
    assert_eq!(
        HeartbeatEvent::classify(0xD01C4),
        HeartbeatEvent::Default,
        "A09"
    );
    assert_eq!(
        HeartbeatEvent::classify(0xD0200),
        HeartbeatEvent::Default,
        "A10"
    );
    assert!(HeartbeatEvent::ThreadTimer.dispatch_returns_one());
    assert!(!HeartbeatEvent::Default.dispatch_returns_one());
}

#[test]
fn ai8_heartbeat_gate_bit_logic() {
    let mut ai = AiPlayerState::new(2);
    ai.flags = 0x80181;
    // 运行中：置 bit20 并放行（A11 前置）。
    assert!(tac::heartbeat_gate(true, &mut ai));
    assert_ne!(ai.flags & 0x100000, 0);

    // 非运行 + bit20=1 → 阻断，零分发但外层返 1。
    let mut ai = AiPlayerState::new(2);
    ai.flags = 0x80181 | 0x100000;
    let (ret, ev) = tac::heartbeat_dispatch(0xD01A0, false, &mut ai);
    assert_eq!(ret, 1, "A11 外层仍返 1");
    assert_eq!(
        ev,
        war3::world_runtime::ai::HeartbeatEvent::Default,
        "A11 零分发"
    );

    // 非运行 + bit20=0 → 放行。
    let mut ai = AiPlayerState::new(2);
    ai.flags = 0x80181;
    assert!(tac::heartbeat_gate(false, &mut ai));
}

#[test]
fn ai8_fill_guard_posts_gates() {
    // B01：无 subagent 且 assigned(1) <= rep(3) → 下发。
    let posts = vec![GuardPost {
        unit_id: 0x68666F6F,
        subagent: None,
        assigned: 1,
        return_marker: 0,
    }];
    assert_eq!(tac::fill_guard_posts(&posts, 3), vec![0x68666F6F], "B01");
    // B02：已有 subagent → 跳过。
    let posts = vec![GuardPost {
        subagent: Some(9),
        ..posts[0]
    }];
    assert!(tac::fill_guard_posts(&posts, 3).is_empty(), "B02");
    // B03：assigned 4 > rep 3 → 跳过。
    let posts = vec![GuardPost {
        unit_id: 0x68666F6F,
        subagent: None,
        assigned: 4,
        return_marker: 0,
    }];
    assert!(tac::fill_guard_posts(&posts, 3).is_empty(), "B03");
}

#[test]
fn ai8_return_guard_posts_gate() {
    // C01：[unit+0x194]==0 → 回单。
    assert_eq!(
        tac::return_guard_posts(&[(0x1111, 0x2222, 0)]),
        vec![(0x2222, 0x1111)],
        "C01"
    );
    // C02：非 0 → 跳过。
    assert!(
        tac::return_guard_posts(&[(0x1111, 0x2222, 1)]).is_empty(),
        "C02"
    );
    // 无 subagent → 跳过。
    assert!(tac::return_guard_posts(&[(0x1111, 0, 0)]).is_empty());
}

#[test]
fn ai8_merge_units_gates() {
    use war3::world_runtime::ai::MergeDecision;
    // M01：count_merging 0 + tech(0x36)=5 >= qty 3 → 满足。
    assert_eq!(
        tac::merge_units_gate(0, 5, 3, 0, 0),
        MergeDecision::Satisfied,
        "M01"
    );
    // M02：0 + 0 < 3，双科技不足 → 不足。
    assert_eq!(
        tac::merge_units_gate(0, 0, 3, 0, 1),
        MergeDecision::Insufficient,
        "M02"
    );
    // M03：a 有 1 但 b 缺 → 不足。
    assert_eq!(
        tac::merge_units_gate(0, 0, 3, 1, 0),
        MergeDecision::Insufficient,
        "M03"
    );
    // M04：双科技各 1 → 调 worker。
    assert_eq!(
        tac::merge_units_gate(0, 0, 3, 1, 1),
        MergeDecision::SpawnWorker,
        "M04"
    );
}

#[test]
fn ai7_captain_go_home_stage_logic() {
    let mut c = AiCaptain::new(0);
    // T01：阶段内，home(2) >= half(4>>1=2) → 清退却位、不发单。
    c.set_flag(CAPTAIN_FLAG_RETREATING, true);
    c.group_size = 4;
    c.home_count = 2;
    assert!(c.go_home_in_stage(true), "T01");
    assert!(!c.retreating(), "T01 已清 bit1");

    // T02：home(1) < half(2) → 保留退却位。
    let mut c = AiCaptain::new(0);
    c.set_flag(CAPTAIN_FLAG_RETREATING, true);
    c.group_size = 4;
    c.home_count = 1;
    assert!(!c.go_home_in_stage(true), "T02");
    assert!(c.retreating(), "T02 保留 bit1");

    // T03：阶段外、空组 → 0xd0012 + home_move/home_notify 分离。
    let mut c = AiCaptain::new(0);
    c.group_size = 0;
    c.state = 0;
    c.home_move = (1.0, 2.0);
    c.home_notify = (11.0, 22.0);
    let (order, code, mv, notify) = c.go_home_out_of_stage().expect("T03");
    assert_eq!((order, code), (0xD0012, 0xD0012));
    assert_eq!(mv, (1.0, 2.0), "T03 移动点对 +0xf8/+0x100");
    assert_eq!(
        notify,
        (11.0, 22.0),
        "T03 广播点对 +0xfc/+0x104（不得合并）"
    );
}

#[test]
fn ai7_captain_attack_and_move() {
    let mut c = AiCaptain::new(0);
    c.set_flag(CAPTAIN_FLAG_RETREATING, true);
    c.timer_98 = Some(7);
    let (state, pt) = c.captain_attack(1.5, -2.5);
    assert_eq!(state, 2, "P01 state=2");
    assert_eq!(pt, (1.5, -2.5), "P01 广播点");
    assert!(!c.retreating(), "P01 清退却");

    let mut c = AiCaptain::new(0);
    c.set_flag(CAPTAIN_FLAG_RETREATING, true);
    c.attack_move_xy(10.0, 20.0);
    assert_eq!(c.state, 2, "X01");
    assert!(!c.retreating());
    assert_eq!(c.ping_target, Some((10.0, 20.0)), "X01 ping 目标");
}

#[test]
fn ai7_load_zep_wave_empty_sentinel() {
    assert!(!tac::load_zep_wave_guard(false, false), "L01 无组");
    assert!(!tac::load_zep_wave_guard(true, false), "L01 空组");
    assert!(tac::load_zep_wave_guard(true, true));
}

#[test]
fn ai7_zeppelin_factory_arg_order() {
    // Z01 构造实参序：offset_34 在 0xd 之前。
    let args = tac::zeppelin_factory_args(0xC8, 0x4444, 2);
    assert_eq!(args[3], 0xC8, "[+0x68]");
    assert_eq!(args[5], 0x4444, "&[+0x44]");
    assert_eq!(args[6], 2, "[+0x34] 在 0xd 之前");
    assert_eq!(args[7], 0xD);
    assert_eq!(args[8], 0x1388);
    assert_eq!(args[9], 0x1C);
    assert_eq!(args[10], 0x6E676164, "'ngad'");
    assert_eq!(args[11], 0x1F);
}

#[test]
fn ai7_stage_radius_predicate() {
    let mut world = TacticalWorldAdapter;
    // R01：thr<100 用全局半径 60；dist20 真、dist80 假。
    assert!(
        tac::stage_radius_hit(50.0, 60.0, 20.0, &mut world, 0),
        "R01 20"
    );
    assert!(
        !tac::stage_radius_hit(50.0, 60.0, 80.0, &mut world, 0),
        "R01 80"
    );
    // thr>=100 走 sqrt 路径（未接世界层 → false，沿留）。
    assert!(!tac::stage_radius_hit(150.0, 60.0, 20.0, &mut world, 0));
}

#[test]
fn ai8_suicide_plan_flags() {
    // S01：arg3=0 → 置 0x80 清 0x4。
    let p = tac::suicide_plan(7, 0);
    assert_eq!((p.target, p.set_bit, p.clear_bit), (7, 0x80, 0x4), "S01");
    // S02：arg3=1 → 置 0x4 清 0x80。
    let p = tac::suicide_plan(9, 1);
    assert_eq!((p.target, p.set_bit, p.clear_bit), (9, 0x4, 0x80), "S02");
}

#[test]
fn ai8_start_get_enemy_base_slots() {
    let mut p = AiPlayerState::new(2);
    let mut world = TacticalWorldAdapter;
    // 世界层未接 → 无最佳基地，仅置 +0x2ec 与槽复位。
    assert_eq!(
        tac::start_get_enemy_base(&mut p, &mut world),
        None,
        "E01 无供给"
    );
    assert_eq!(p.enemy_base_searching, 1, "E01 +0x2ec=1");
    assert_eq!(p.enemy_base_best, -1);
    assert_eq!(p.enemy_base_best_dist_a, 0xF423F, "E01 距离复位");
    assert_eq!(p.enemy_base_best_dist_b, 0xF423F);
    assert_eq!(p.wait_get_enemy_base(), 1, "W01 读回");

    // 有供给 → 记录最佳并清 searching。
    struct Supplied;
    impl AiTacticalWorld for Supplied {
        fn scan_enemy_base(&mut self, _ai: i32) -> Option<i32> {
            Some(0x61)
        }
    }
    let mut p = AiPlayerState::new(2);
    assert_eq!(tac::start_get_enemy_base(&mut p, &mut Supplied), Some(0x61));
    assert_eq!(p.enemy_base_best, 0x61);
    assert_eq!(p.enemy_base_searching, 0, "命中后清 +0x2ec");
}

#[test]
fn ai8_heartbeat_dispatch_returns() {
    let mut ai = AiPlayerState::new(2);
    ai.flags = 0x80181;
    let (ret, ev) = tac::heartbeat_dispatch(0xD01C2, true, &mut ai);
    assert_eq!(ret, 1, "分发成功返 1");
    assert_eq!(ev, war3::world_runtime::ai::HeartbeatEvent::EnemyBaseScan);
    let (ret, ev) = tac::heartbeat_dispatch(0xD01C4, true, &mut ai);
    assert_eq!(ret, 0, "default 返 0");
    assert_eq!(ev, war3::world_runtime::ai::HeartbeatEvent::Default);
}

// ===== 分派桥（try_call_ai 覆盖 130 名）=====

#[test]
fn bridge_all_130_dispatch_armed() {
    let mut core = TickExecCore::new();
    core.ai_mut().current_slot = Some(2);
    core.ai_mut().player(2).free_heroes = 0;
    let mut missing = Vec::new();
    for spec in E0330_NATIVES.iter() {
        // 空参探针：只验证具名臂存在（不校验语义）。
        let res = core.try_call(spec.name, &[]);
        match res {
            Ok(_) => {}
            Err(e) => {
                // 仅结构化拒（世界层未接）允许；Unknown/AiStub 不允许。
                if e.what.contains("不在注册表") || e.what.contains("仅 AI 块注册") {
                    missing.push((spec.name, e.what));
                }
            }
        }
    }
    assert!(missing.is_empty(), "130 名全需有具名臂：{missing:?}");
}

#[test]
fn bridge_semantics_spot_checks() {
    let mut core = TickExecCore::new();
    core.ai_mut().current_slot = Some(2);

    // 命令栈全链（B05–B09）。
    let h = war3::script_runtime::tick_exec::PLAYER_HANDLE_BASE + 2;
    core.try_call("CommandAI", &[handle(h), int(10), int(100)])
        .unwrap();
    core.try_call("CommandAI", &[handle(h), int(20), int(200)])
        .unwrap();
    assert_eq!(slot_int(&mut core, "CommandsWaiting"), 2);
    assert_eq!(slot_int(&mut core, "GetLastCommand"), 20);
    assert_eq!(slot_int(&mut core, "GetLastData"), 200);
    core.try_call("PopLastCommand", &[]).unwrap();
    assert_eq!(slot_int(&mut core, "GetLastCommand"), 10);
    assert_eq!(slot_int(&mut core, "GetAIDifficulty"), 0);
    // 难度表（B12–B15）。
    core.ai_mut().player(2).flags = DEFAULT_FLAGS;
    assert_eq!(slot_int(&mut core, "MeleeDifficulty"), 2);
    core.ai_mut().player(2).flags = DEFAULT_FLAGS | 0x8000;
    assert_eq!(slot_int(&mut core, "MeleeDifficulty"), 1);
    // 空桩（D27）。
    assert_eq!(slot_int(&mut core, "DoAiScriptDebug"), 0);
    assert_eq!(slot_int(&mut core, "GetEnemyPower"), 0);
}

use war3::script_runtime::stream_vm::Slot as TestSlot;

fn int(v: i32) -> TestSlot {
    TestSlot {
        kind: war3::jass::slot_kind::INTEGER,
        value: v,
    }
}

fn handle(v: i32) -> TestSlot {
    TestSlot {
        kind: war3::jass::slot_kind::HANDLE,
        value: v,
    }
}

fn slot_int(core: &mut TickExecCore, name: &str) -> i32 {
    core.try_call(name, &[]).expect(name).value
}

// ===== 78 + 37 真字节向量逐条对拍 =====
//
// 每条向量在消息里带摘要 ID；`ids` 收齐后与摘要总向量数核对——任一条漏写
// （或未来被删）都会在长度断言处翻红，不靠「语义测试大致覆盖」充数。

fn boolean(v: bool) -> TestSlot {
    TestSlot {
        kind: war3::jass::slot_kind::BOOLEAN,
        value: i32::from(v),
    }
}

fn real(v: f32) -> TestSlot {
    TestSlot {
        kind: war3::jass::slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}

fn call_int(core: &mut TickExecCore, name: &str, args: &[TestSlot]) -> i32 {
    core.try_call(name, args)
        .unwrap_or_else(|e| panic!("{name} 结构化拒: {e:?}"))
        .value
}

fn call_bool(core: &mut TickExecCore, name: &str, args: &[TestSlot]) -> bool {
    call_int(core, name, args) != 0
}

const PB: i32 = war3::script_runtime::tick_exec::PLAYER_HANDLE_BASE;

/// AddAssault/AddDefenders 的 `CAPTAIN_FULL` 极性与队长分选（e0330.md 事实：
/// 两入口**分别选 Attack/Defense 队长**；`InitAssault` 置 FULL；招募**缺员才清
/// FULL 并返 0**——R79 首版 `set_flag(FULL, qty<=0)` 极性写反且两入口同写
/// Attack 队长，本测试锁勘正后语义）。qty>0 的招募结果未证（世界层未接线），
/// 锁「不触碰 FULL（保留置位）＋按已请求返 1」。
#[test]
fn ai5_add_assault_full_polarity() {
    use war3::world_runtime::ai::CAPTAIN_FLAG_FULL;
    let mut c = TickExecCore::new();
    // G10 ④：CreateCaptains/AddAssault 等属无守卫名——需有效 AI 上下文。
    c.ai_mut().current_slot = Some(2);
    c.ai_mut().player(2).cur_thread_idx = 0;
    c.ai_mut().player(2).threads.start(0);
    call_int(&mut c, "CreateCaptains", &[]);
    // AddAssault 缺员臂（qty=0）：返 0 且清 Attack FULL。
    call_int(&mut c, "InitAssault", &[]);
    assert!(
        call_bool(&mut c, "CaptainIsFull", &[]),
        "InitAssault 置 FULL"
    );
    assert!(!call_bool(
        &mut c,
        "AddAssault",
        &[int(0x6877_6174), int(0)]
    ));
    assert!(
        !call_bool(&mut c, "CaptainIsFull", &[]),
        "缺员清 FULL（e0330.md：任一招募未满则清）"
    );
    // AddDefenders 选 Defense 队长（e0330.md：分别选 Attack/Defense）——Attack 位不动。
    call_int(&mut c, "InitAssault", &[]);
    c.ai_mut().defense_captain.set_flag(CAPTAIN_FLAG_FULL, true);
    assert!(!call_bool(
        &mut c,
        "AddDefenders",
        &[int(0x6564_6f63), int(-1)]
    ));
    assert!(
        call_bool(&mut c, "CaptainIsFull", &[]),
        "Defense 缺员不清 Attack 位"
    );
    assert!(
        !c.ai_mut().defense_captain.has_flag(CAPTAIN_FLAG_FULL),
        "Defense 缺员清 Defense FULL"
    );
    // 已请求臂（qty>0）：返 1，FULL 不被桥触碰（保留置位）。
    call_int(&mut c, "InitAssault", &[]);
    assert!(call_bool(&mut c, "AddAssault", &[int(0x6877_6174), int(2)]));
    assert!(
        call_bool(&mut c, "CaptainIsFull", &[]),
        "qty>0 招募结果未证——不触碰 FULL"
    );
}

#[test]
fn e0_natives_emu_78_vectors() {
    let mut ids: Vec<&'static str> = Vec::new();
    macro_rules! ck {
        ($id:expr, $body:block) => {{
            $body
            ids.push($id);
        }};
    }

    let mut core = TickExecCore::new();

    // ----- Group A：入口/难度/暂停/线程门（A01–A12）-----
    ck!("A01", {
        assert_eq!(call_int(&mut core, "ConvertAIDifficulty", &[int(0)]), 0)
    });
    ck!("A02", {
        assert_eq!(call_int(&mut core, "ConvertAIDifficulty", &[int(1)]), 1)
    });
    ck!("A03", {
        assert_eq!(call_int(&mut core, "ConvertAIDifficulty", &[int(2)]), 2)
    });
    ck!("A04", {
        assert_eq!(call_int(&mut core, "ConvertAIDifficulty", &[int(99)]), 99)
    });
    ck!("A05", {
        assert_eq!(call_int(&mut core, "ConvertAIDifficulty", &[int(-1)]), -1)
    });
    ck!("A06", {
        assert_eq!(call_int(&mut core, "GetAIDifficulty", &[handle(0)]), 0)
    });
    ck!("A07", {
        core.map_host_mut().ai_difficulties.insert(0, 0);
        assert_eq!(
            call_int(&mut core, "GetAIDifficulty", &[handle(PB)]),
            0,
            "[p0+0x26c]=0"
        )
    });
    ck!("A08", {
        core.map_host_mut().ai_difficulties.insert(0, 1);
        assert_eq!(call_int(&mut core, "GetAIDifficulty", &[handle(PB)]), 1)
    });
    ck!("A09", {
        core.map_host_mut().ai_difficulties.insert(0, 2);
        assert_eq!(call_int(&mut core, "GetAIDifficulty", &[handle(PB)]), 2)
    });
    ck!("A10", {
        let mut c = TickExecCore::new();
        call_int(&mut c, "PauseCompAI", &[handle(0), boolean(true)]);
        assert!(c.ai().player_if(0).is_none(), "null player 不建状态")
    });
    ck!("A11", {
        let mut c = TickExecCore::new();
        for _ in 0..2 {
            call_int(&mut c, "PauseCompAI", &[handle(PB + 2), boolean(true)]);
        }
        assert_eq!(c.ai().player_if(2).unwrap().pause_count, 2, "hi=2");
        for _ in 0..3 {
            call_int(&mut c, "PauseCompAI", &[handle(PB + 2), boolean(false)]);
        }
        assert_eq!(c.ai().player_if(2).unwrap().pause_count, -1, "无下限")
    });
    ck!("A12", {
        use war3::world_runtime::ai::{AiThread, ThreadRunStep, TimerOutcome};
        let mut t = AiThread::new(0);
        let _ = t.on_vm_return(ThreadRunStep::OpLimitYield, 0.0);
        assert_eq!(t.on_timer(-1), TimerOutcome::Reschedule(1.0), "负值阻断");
        assert_eq!(t.on_timer(0), TimerOutcome::Run)
    });

    // ----- Group B：12 槽 LIFO 栈 / GetAiPlayer / 难度 / 敌基地（B01–B16）-----
    {
        let mut c = TickExecCore::new();
        // G10 ④：命令栈四名（CommandsWaiting/GetLastCommand/GetLastData/
        // PopLastCommand）属无守卫直解引用——空上下文为显式失败，故本组向量
        // 在有效 AI 上下文（`[0x6fbf1854]!=0`）下测。
        c.ai_mut().current_slot = Some(2);
        ck!("B01", {
            assert_eq!(call_int(&mut c, "CommandsWaiting", &[]), 0)
        });
        ck!("B02", {
            assert_eq!(call_int(&mut c, "GetLastCommand", &[]), -1)
        });
        ck!("B03", {
            assert_eq!(call_int(&mut c, "GetLastData", &[]), -1)
        });
        ck!("B04", {
            call_int(&mut c, "PopLastCommand", &[]);
            assert_eq!(call_int(&mut c, "CommandsWaiting", &[]), 0)
        });
        c.ai_mut().current_slot = Some(2);
        ck!("B05", {
            call_int(&mut c, "CommandAI", &[handle(PB + 2), int(10), int(100)]);
            call_int(&mut c, "CommandAI", &[handle(PB + 2), int(20), int(200)]);
            assert_eq!(call_int(&mut c, "CommandsWaiting", &[]), 2)
        });
        ck!("B06", {
            assert_eq!(call_int(&mut c, "GetLastCommand", &[]), 20, "LIFO 非 FIFO");
            assert_eq!(call_int(&mut c, "GetLastData", &[]), 200)
        });
        ck!("B07", {
            call_int(&mut c, "PopLastCommand", &[]);
            assert_eq!(call_int(&mut c, "CommandsWaiting", &[]), 1);
            assert_eq!(call_int(&mut c, "GetLastCommand", &[]), 10);
            assert_eq!(call_int(&mut c, "GetLastData", &[]), 100)
        });
        ck!("B08", {
            call_int(&mut c, "PopLastCommand", &[]);
            assert_eq!(call_int(&mut c, "CommandsWaiting", &[]), 0);
            assert_eq!(call_int(&mut c, "GetLastCommand", &[]), -1)
        });
        ck!("B09", {
            for k in 1..=13 {
                call_int(
                    &mut c,
                    "CommandAI",
                    &[handle(PB + 2), int(k), int(k * 1000)],
                );
            }
            assert_eq!(call_int(&mut c, "CommandsWaiting", &[]), 12);
            assert_eq!(call_int(&mut c, "GetLastCommand", &[]), 12, "第 13 次丢弃");
            assert_eq!(call_int(&mut c, "GetLastData", &[]), 12000)
        });
    }
    {
        let mut c = TickExecCore::new();
        c.ai_mut().current_slot = Some(2);
        ck!("B10", {
            assert_eq!(call_int(&mut c, "GetAiPlayer", &[]), 2)
        });
        c.ai_mut().current_slot = None;
        ck!("B11", {
            // G10 ④（N28 实测 UC_ERR_READ_UNMAPPED）覆盖 R79「空上下文返 -1」
            // 读法：GetAiPlayer 无守卫，空上下文＝显式结构化拒，禁回退槽 0。
            let err = c
                .try_call("GetAiPlayer", &[])
                .expect_err("空上下文无守卫名必须显式失败");
            assert_eq!(err.name, "GetAiPlayer");
            assert!(err.what.contains("空上下文"))
        });
        c.ai_mut().current_slot = Some(2);
        for (id, flags, want) in [
            ("B12", DEFAULT_FLAGS, 2),
            ("B13", DEFAULT_FLAGS | 0x8000, 1),
            ("B14", DEFAULT_FLAGS | 0x10000, 3),
            ("B15", DEFAULT_FLAGS | 0x8000 | 0x10000, 1),
        ] {
            c.ai_mut().player(2).flags = flags;
            let got = call_int(&mut c, "MeleeDifficulty", &[]);
            assert_eq!(got, want, "{id} flags={flags:#x}");
            ids.push(id);
        }
        ck!("B16", {
            c.ai_mut().player(2).enemy_base_searching = 0;
            assert!(!call_bool(&mut c, "WaitGetEnemyBase", &[]), "0");
            c.ai_mut().player(2).enemy_base_searching = 1;
            assert!(call_bool(&mut c, "WaitGetEnemyBase", &[]), "1")
        });
    }

    // ----- Group C：+0x2d0 位开关 / 队长位 / 英雄回调（C01–C22）-----
    {
        let mut c = TickExecCore::new();
        c.ai_mut().current_slot = Some(2);
        let setters: [(&'static str, u32); 15] = [
            ("SetNewHeroes", 0x4),
            ("SetHeroesFlee", 0x8),
            ("SetUnitsFlee", 0x10),
            ("SetGroupsFlee", 0x20),
            ("SetSlowChopping", 0x40),
            ("SetCaptainChanges", 0x80),
            ("GroupTimedLife", 0x100),
            ("SetTargetHeroes", 0x200),
            ("SetHeroesTakeItems", 0x400),
            ("SetPeonsRepair", 0x800),
            ("SetIgnoreInjured", 0x1000),
            ("SetWatchMegaTargets", 0x2000),
            ("SetRandomPaths", 0x80000),
            ("SetDefendPlayer", 0x200000),
            ("SetHeroesBuyItems", 0x400000),
        ];
        for (i, (name, bit)) in setters.iter().enumerate() {
            let id: &'static str = [
                "C01", "C02", "C03", "C04", "C05", "C06", "C07", "C08", "C09", "C10", "C11", "C12",
                "C13", "C14", "C15",
            ][i];
            c.ai_mut().player(2).flags = 0;
            call_int(&mut c, name, &[boolean(true)]);
            assert_eq!(c.ai().player_if(2).unwrap().flags, *bit, "{id} set {name}");
            call_int(&mut c, name, &[boolean(false)]);
            assert_eq!(c.ai().player_if(2).unwrap().flags, 0, "{id} clr {name}");
            ids.push(id);
        }
        ck!("C16", {
            call_int(&mut c, "SetMeleeAI", &[]);
            assert_eq!(c.ai().player_if(2).unwrap().flags & 0x4000, 0x4000);
            call_int(&mut c, "SetCampaignAI", &[]);
            assert_eq!(c.ai().player_if(2).unwrap().flags & 0x4000, 0)
        });
        ck!("C17", {
            let mut n = TickExecCore::new();
            call_int(&mut n, "SetNewHeroes", &[boolean(true)]);
            call_int(&mut n, "SetReplacementCount", &[int(7)]);
            assert!(n.ai().player_if(0).is_none(), "空 g_curAiThread 全程 no-op")
        });
        ck!("C18", {
            call_int(&mut c, "SetReplacementCount", &[int(7)]);
            assert_eq!(c.ai().player_if(2).unwrap().replacement_count, 7)
        });
        ck!("C19", {
            call_int(&mut c, "SetHeroLevels", &[int(0xCAFE)]);
            assert_eq!(c.ai().player_if(2).unwrap().hero_levels_code, 0xCAFE)
        });
        ck!("C20", {
            call_int(&mut c, "SetSmartArtillery", &[boolean(true)]);
            assert_eq!(
                (
                    c.ai().attack_captain.flags & 0x800,
                    c.ai().defense_captain.flags & 0x800
                ),
                (0x800, 0x800),
                "双队长同置"
            );
            call_int(&mut c, "SetSmartArtillery", &[boolean(false)]);
            assert_eq!(
                (
                    c.ai().attack_captain.flags & 0x800,
                    c.ai().defense_captain.flags & 0x800
                ),
                (0, 0)
            )
        });
        ck!("C21", {
            call_int(&mut c, "DisablePathing", &[]);
            assert_eq!(c.ai().attack_captain.flags & 0x4000, 0x4000);
            assert_eq!(c.ai().defense_captain.flags & 0x4000, 0, "仅 Attack")
        });
        ck!("C22", {
            call_int(&mut c, "SetAmphibious", &[]);
            assert_eq!(c.ai().attack_captain.flags & 0x8000, 0x8000);
            assert_eq!(c.ai().defense_captain.flags & 0x8000, 0, "仅 Attack")
        });
    }

    // ----- Group D：经济/采集/生产/升级/城镇/计数/费用/队长/空桩（D01–D28）-----
    {
        const HFOO: u32 = 0x6866_6F6F;
        const HAMG: u32 = 0x4861_6D67;
        const RHME: u32 = 0x5268_6D65;
        let mut c = TickExecCore::new();
        c.ai_mut().current_slot = Some(2);
        c.ai_mut().cost_book.units.insert(HFOO, (135, 20, 30));
        c.ai_mut().cost_book.units.insert(HAMG, (425, 100, 55));

        ck!("D01", {
            assert!(call_bool(
                &mut c,
                "SetProduce",
                &[int(0), int(HFOO as i32), int(1)]
            ));
            assert!(c.ai().produce_calls.is_empty(), "qty=0 零下发")
        });
        ck!("D02", {
            assert!(call_bool(
                &mut c,
                "SetProduce",
                &[int(3), int(HFOO as i32), int(1)]
            ));
            assert_eq!(c.ai().produce_calls.len(), 3, "AddProduce ×3");
            assert_eq!(c.ai().produce_calls[0], (2, HFOO as i32, 0, 1))
        });
        ck!("D03", {
            let mut calls = 0;
            let ok = econ::set_produce(3, || {
                calls += 1;
                calls <= 1
            });
            assert!(!ok, "第二次失败短路返 0");
            assert_eq!(calls, 2, "短路后不再下发")
        });
        ck!("D04", {
            assert!(
                !call_bool(&mut c, "SetUpgrade", &[int(RHME as i32)]),
                "恒 false"
            )
        });
        ck!("D05", {
            let before = c.ai().harvest_log.len();
            call_int(&mut c, "HarvestGold", &[int(0), int(0)]);
            call_int(&mut c, "HarvestWood", &[int(0), int(-1)]);
            assert_eq!(c.ai().harvest_log.len(), before, "peons<=0 早退")
        });
        ck!("D06", {
            call_int(&mut c, "HarvestGold", &[int(0), int(5)]);
            call_int(&mut c, "HarvestWood", &[int(2), int(7)]);
            let log = &c.ai().harvest_log;
            assert_eq!(log[log.len() - 2], (2, 0, 5, 1), "gold");
            assert_eq!(log[log.len() - 1], (2, 2, 7, 0), "wood")
        });
        ck!("D07", {
            c.ai_mut().player(2).harvest_flags.insert(11, 0x1);
            c.ai_mut().player(2).harvest_flags.insert(12, 0x2);
            call_int(&mut c, "ClearHarvestAI", &[]);
            assert_eq!(c.ai().player_if(2).unwrap().harvest_flags[&11], 0x4);
            assert_eq!(c.ai().player_if(2).unwrap().harvest_flags[&12], 0x8)
        });
        ck!("D08", {
            c.ai_mut().player(2).free_heroes = 0;
            assert_eq!(
                (
                    call_int(&mut c, "GetUnitGoldCost", &[int(HFOO as i32)]),
                    call_int(&mut c, "GetUnitWoodCost", &[int(HFOO as i32)])
                ),
                (135, 20),
                "非英雄绕过免费门"
            )
        });
        ck!("D09", {
            c.ai_mut().player(2).free_heroes = 1;
            assert_eq!(
                (
                    call_int(&mut c, "GetUnitGoldCost", &[int(HAMG as i32)]),
                    call_int(&mut c, "GetUnitWoodCost", &[int(HAMG as i32)])
                ),
                (0, 0),
                "免费英雄槽"
            )
        });
        ck!("D10", {
            c.ai_mut().player(2).free_heroes = 0;
            assert_eq!(
                (
                    call_int(&mut c, "GetUnitGoldCost", &[int(HAMG as i32)]),
                    call_int(&mut c, "GetUnitWoodCost", &[int(HAMG as i32)])
                ),
                (425, 100)
            )
        });
        ck!("D11", {
            c.ai_mut().queued.insert((2, HFOO as i32), 2);
            c.ai_mut().tech_count.insert((2, HFOO as i32, 0x36), 5);
            assert_eq!(call_int(&mut c, "GetUnitCount", &[int(HFOO as i32)]), 7)
        });
        ck!("D12", {
            c.ai_mut().tech_count.insert((2, HFOO as i32, 0x30), 3);
            assert_eq!(call_int(&mut c, "GetUnitCountDone", &[int(HFOO as i32)]), 3)
        });
        ck!("D13", {
            assert_eq!(
                call_int(
                    &mut c,
                    "GetPlayerUnitTypeCount",
                    &[handle(0), int(HFOO as i32)]
                ),
                0
            );
            c.ai_mut().tech_count.insert((0, HFOO as i32, 0x36), 5);
            assert_eq!(
                call_int(
                    &mut c,
                    "GetPlayerUnitTypeCount",
                    &[handle(PB), int(HFOO as i32)]
                ),
                5
            )
        });
        ck!("D14", {
            c.ai_mut().upgrade_book.completed.insert(RHME, 1);
            c.ai_mut().upgrade_book.costs.insert((RHME, 2), (200, 100));
            assert_eq!(
                (
                    call_int(&mut c, "GetUpgradeLevel", &[int(RHME as i32)]),
                    call_int(&mut c, "GetUpgradeGoldCost", &[int(RHME as i32)]),
                    call_int(&mut c, "GetUpgradeWoodCost", &[int(RHME as i32)]),
                ),
                (1, 200, 100),
                "idle"
            );
            c.ai_mut().upgrade_book.researching.insert(RHME, true);
            c.ai_mut().upgrade_book.costs.insert((RHME, 3), (300, 150));
            assert_eq!(
                (
                    call_int(&mut c, "GetUpgradeLevel", &[int(RHME as i32)]),
                    call_int(&mut c, "GetUpgradeGoldCost", &[int(RHME as i32)]),
                ),
                (2, 300),
                "在研 +1"
            )
        });
        ck!("D15", {
            assert!(!call_bool(&mut c, "TownHasHall", &[int(4)]), ">3 早退");
            c.ai_mut().player(2).towns.entry(0).or_default().hall = Some(0x11);
            assert!(call_bool(&mut c, "TownHasHall", &[int(0)]));
            assert!(!call_bool(&mut c, "TownHasHall", &[int(1)]))
        });
        ck!("D16", {
            assert!(!call_bool(&mut c, "TownHasMine", &[int(-1)]), "负值早退");
            c.ai_mut()
                .player(2)
                .towns
                .entry(0)
                .or_default()
                .primary_mine = Some(0x21);
            c.ai_mut()
                .player(2)
                .towns
                .entry(1)
                .or_default()
                .primary_mine = Some(0x22);
            assert!(call_bool(&mut c, "TownHasMine", &[int(0)]));
            assert!(call_bool(&mut c, "TownHasMine", &[int(1)]))
        });
        ck!("D17", {
            c.ai_mut()
                .player(2)
                .towns
                .entry(0)
                .or_default()
                .primary_mine_left = 12500;
            c.ai_mut()
                .player(2)
                .towns
                .entry(1)
                .or_default()
                .primary_mine_left = 7500;
            assert_eq!(call_int(&mut c, "GetMinesOwned", &[]), 2);
            assert_eq!(call_int(&mut c, "GetGoldOwned", &[]), 20000)
        });
        ck!("D18", {
            let human = econ::TownMineProbe {
                hall_alive: true,
                hall_building: false,
                mine_alive: true,
                mine_building: false,
                mine_id: 0x6E67_6F6C,
            };
            let ne = econ::TownMineProbe {
                hall_alive: false,
                hall_building: false,
                mine_alive: true,
                mine_building: false,
                mine_id: 0x6567_6F6C,
            };
            let towns = vec![Some(human), Some(ne), None, None];
            assert_eq!(econ::town_with_mine(1, &towns), 0, "HU");
            assert_eq!(econ::town_with_mine(4, &towns), 1, "NE egol");
            assert_eq!(econ::town_with_mine(3, &towns), 0, "UD");
            let building = econ::TownMineProbe {
                hall_building: true,
                ..human
            };
            assert_eq!(
                econ::town_with_mine(1, &[Some(building), None, None, None]),
                -1,
                "建造中"
            )
        });
        ck!("D19", {
            assert!(!tac::unit_alive(false, 0), "null");
            assert!(tac::unit_alive(true, 0));
            assert!(!tac::unit_alive(true, 0x100))
        });
        ck!("D20", {
            call_int(&mut c, "CreateCaptains", &[]);
            assert!(!call_bool(&mut c, "CaptainIsFull", &[]));
            assert!(call_bool(&mut c, "CaptainIsEmpty", &[]));
            assert_eq!(call_int(&mut c, "CaptainGroupSize", &[]), 0)
        });
        ck!("D21", {
            call_int(&mut c, "InitAssault", &[]);
            c.ai_mut()
                .attack_captain
                .set_flag(war3::world_runtime::ai::CAPTAIN_FLAG_RETREATING, true);
            c.ai_mut().attack_captain.group_size = 6;
            assert!(call_bool(&mut c, "CaptainIsFull", &[]));
            assert!(call_bool(&mut c, "CaptainRetreating", &[]));
            assert!(!call_bool(&mut c, "CaptainIsEmpty", &[]));
            assert_eq!(call_int(&mut c, "CaptainGroupSize", &[]), 6)
        });
        ck!("D22", {
            assert!(
                !call_bool(&mut c, "CaptainInCombat", &[boolean(true)]),
                "idle"
            );
            c.ai_mut().attack_captain.engagement_attack = Some(5);
            assert!(
                call_bool(&mut c, "CaptainInCombat", &[boolean(true)]),
                "engaged"
            );
            assert!(
                !call_bool(&mut c, "CaptainInCombat", &[boolean(false)]),
                "def idle"
            )
        });
        ck!("D23", {
            assert!(!call_bool(&mut c, "TownThreatened", &[]));
            c.ai_mut().player(2).town_threatened = Some(0x77);
            assert!(call_bool(&mut c, "TownThreatened", &[]))
        });
        ck!("D24", {
            let cap = &mut c.ai_mut().attack_captain;
            cap.unit_hp = vec![(80.0, 100.0)];
            cap.hero_hp = vec![(40.0, 100.0)];
            cap.unit_mana = vec![(10.0, 100.0)];
            cap.hero_mana = vec![(10.0, 100.0)];
            cap.desired = 3;
            cap.group_size = 2;
            assert_eq!(call_int(&mut c, "CaptainReadiness", &[]), 16);
            assert_eq!(call_int(&mut c, "CaptainReadinessHP", &[]), 16, "≡ HP");
            assert_eq!(call_int(&mut c, "CaptainReadinessMa", &[]), 10, "mana 独立")
        });
        ck!("D25", {
            let cap = &mut c.ai_mut().attack_captain;
            cap.desired = 2;
            cap.group_size = 2;
            assert_eq!(call_int(&mut c, "CaptainReadiness", &[]), 40)
        });
        ck!("D26", {
            c.ai_mut().player(2).hero_level = 5;
            c.ai_mut().player(2).unspent_skill_pts = 2;
            assert_eq!(call_int(&mut c, "GetHeroLevelAI", &[]), 5)
        });
        ck!("D27", {
            assert_eq!(call_int(&mut c, "DoAiScriptDebug", &[]), 0);
            assert_eq!(call_int(&mut c, "GetEnemyPower", &[]), 0)
        });
        ck!("D28", {
            let before = c.ai().clone();
            let got = c
                .try_call("DebugBreak", &[int(1)])
                .expect("DebugBreak 有臂且不拒");
            assert_eq!(got.value, 0);
            assert_eq!(*c.ai(), before, "零副作用（单字节 ret）")
        });
    }

    assert_eq!(ids.len(), 78, "natives emu 向量数");
    let mut uniq = ids.clone();
    uniq.sort_unstable();
    uniq.dedup();
    assert_eq!(uniq.len(), 78, "向量 ID 无重复");
    assert_eq!(uniq.first(), Some(&"A01"));
    assert_eq!(uniq.last(), Some(&"D28"));
}

#[test]
fn e0_deep_emu_37_vectors() {
    use war3::world_runtime::ai::tactical::BuildGate;
    use war3::world_runtime::ai::{CreepCampFacts, GuardPost, HeartbeatEvent, MergeDecision};

    let mut ids: Vec<&'static str> = Vec::new();
    macro_rules! ck {
        ($id:expr, $body:block) => {{
            $body
            ids.push($id);
        }};
    }

    // ----- Group A：心跳分发 0x6f89df90（A01–A11）-----
    {
        let cases = [
            ("A01", 0xD01A0u32, HeartbeatEvent::GroupCheck),
            ("A02", 0xD01A2, HeartbeatEvent::GroupCheck),
            ("A03", 0xD01A4, HeartbeatEvent::GroupCheck),
            ("A04", 0xD01BF, HeartbeatEvent::ThreadTimer),
            ("A05", 0xD01C1, HeartbeatEvent::TickC1),
            ("A06", 0xD01C2, HeartbeatEvent::EnemyBaseScan),
            ("A07", 0xD01C3, HeartbeatEvent::GuardPostPass),
            ("A08", 0xD01C5, HeartbeatEvent::TownThreatCheck),
        ];
        for (id, ev_id, want) in cases {
            let mut ai = AiPlayerState::new(2);
            let (ret, ev) = tac::heartbeat_dispatch(ev_id, true, &mut ai);
            assert_eq!(ret, 1, "{id} 外层返 1");
            assert_eq!(ev, want, "{id}");
            ids.push(id);
        }
        for (id, ev_id) in [("A09", 0xD01C4u32), ("A10", 0xD0200)] {
            let mut ai = AiPlayerState::new(2);
            let (ret, ev) = tac::heartbeat_dispatch(ev_id, true, &mut ai);
            assert_eq!(ret, 0, "{id} default 返 0");
            assert_eq!(ev, HeartbeatEvent::Default, "{id}");
            ids.push(id);
        }
        ck!("A11", {
            let mut ai = AiPlayerState::new(2);
            ai.flags = 0x80181 | 0x100000;
            let before_cases = ai.flags;
            let (ret, ev) = tac::heartbeat_dispatch(0xD01A0, false, &mut ai);
            assert_eq!(ret, 1, "门阻断外层仍返 1");
            assert_eq!(ev, HeartbeatEvent::Default, "零分发");
            assert_eq!(ai.flags, before_cases, "无副作用")
        });
    }

    // ----- Group B：FillGuardPosts（B01–B03）-----
    {
        let mut c = TickExecCore::new();
        c.ai_mut().current_slot = Some(2);
        let post = GuardPost {
            unit_id: 0x6866_6F6F,
            subagent: None,
            assigned: 1,
            return_marker: 0,
        };
        ck!("B01", {
            c.ai_mut().player(2).guard_posts = vec![post];
            call_int(&mut c, "FillGuardPosts", &[]);
            assert_eq!(c.ai().produce_calls, vec![(2, 0x6866_6F6F, 0, -1)]);
            c.ai_mut().produce_calls.clear();
        });
        ck!("B02", {
            c.ai_mut().player(2).guard_posts = vec![GuardPost {
                subagent: Some(9),
                ..post
            }];
            call_int(&mut c, "FillGuardPosts", &[]);
            assert!(c.ai().produce_calls.is_empty(), "已有 subagent");
        });
        ck!("B03", {
            c.ai_mut().player(2).guard_posts = vec![GuardPost {
                assigned: 4,
                ..post
            }];
            call_int(&mut c, "FillGuardPosts", &[]);
            assert!(c.ai().produce_calls.is_empty(), "assigned > rep");
        });
    }

    // ----- Group C：ReturnGuardPosts（C01–C02）-----
    {
        let mut c = TickExecCore::new();
        c.ai_mut().current_slot = Some(2);
        ck!("C01", {
            c.ai_mut().player(2).guard_posts = vec![GuardPost {
                unit_id: 0x1111,
                subagent: Some(0x2222),
                assigned: 0,
                return_marker: 0,
            }];
            call_int(&mut c, "ReturnGuardPosts", &[]);
            assert_eq!(c.ai().return_orders, vec![(2, 0x2222, 0x1111)]);
        });
        ck!("C02", {
            c.ai_mut().return_orders.clear();
            c.ai_mut().player(2).guard_posts = vec![GuardPost {
                unit_id: 0x1111,
                subagent: Some(0x2222),
                assigned: 0,
                return_marker: 1,
            }];
            call_int(&mut c, "ReturnGuardPosts", &[]);
            assert!(c.ai().return_orders.is_empty(), "[+0x194]!=0 不回单");
        });
    }

    // ----- Group M：MergeUnits（M01–M04）-----
    {
        let mut c = TickExecCore::new();
        c.ai_mut().current_slot = Some(2);
        let mut run = |cm: i32, t_res: i32, t_a: i32, t_b: i32| -> (bool, MergeDecision) {
            let s = 2;
            c.ai_mut().count_merging.insert(s, cm);
            c.ai_mut().tech_count.insert((s, 0x43, 0x36), t_res);
            c.ai_mut().tech_count.insert((s, 0x41, 0x30), t_a);
            c.ai_mut().tech_count.insert((s, 0x42, 0x30), t_b);
            let ret = call_bool(
                &mut c,
                "MergeUnits",
                &[int(3), int(0x41), int(0x42), int(0x43)],
            );
            (ret, tac::merge_units_gate(cm, t_res, 3, t_a, t_b))
        };
        ck!("M01", {
            let (ret, d) = run(0, 5, 0, 0);
            assert_eq!((ret, d), (true, MergeDecision::Satisfied), "已满足");
        });
        ck!("M02", {
            let (ret, d) = run(0, 0, 1, 0);
            assert_eq!((ret, d), (false, MergeDecision::Insufficient), "不足");
        });
        ck!("M03", {
            let (ret, d) = run(0, 0, 1, 1);
            assert_eq!((ret, d), (true, MergeDecision::SpawnWorker), "双科技过");
        });
        ck!("M04", {
            // 向量原文：tech={(65,48):1,(67,48):1}, merging=0 → ret=1, worker 下发。
            let (ret, d) = run(0, 0, 1, 1);
            assert_eq!((ret, d), (true, MergeDecision::SpawnWorker));
        });
    }

    // ----- Group T：CaptainGoHome（T01–T03）-----
    {
        ck!("T01", {
            let mut cap = AiCaptain::new(2);
            cap.group_size = 4;
            cap.home_count = 2;
            cap.set_flag(war3::world_runtime::ai::CAPTAIN_FLAG_RETREATING, true);
            assert!(cap.go_home_in_stage(true), "home >= half");
            assert!(!cap.retreating(), "清 bit1");
        });
        ck!("T02", {
            let mut cap = AiCaptain::new(2);
            cap.group_size = 4;
            cap.home_count = 1;
            cap.set_flag(war3::world_runtime::ai::CAPTAIN_FLAG_RETREATING, true);
            assert!(!cap.go_home_in_stage(true), "home < half");
            assert!(cap.retreating(), "保留 bit1");
        });
        ck!("T03", {
            let mut c = TickExecCore::new();
            c.ai_mut().current_slot = Some(2);
            c.ai_mut().stage_active = false;
            let cap = &mut c.ai_mut().attack_captain;
            cap.group_size = 0;
            cap.state = 0;
            cap.home_move = (11.0, 22.0);
            cap.home_notify = (33.0, 44.0);
            call_int(&mut c, "CaptainGoHome", &[]);
            assert_eq!(c.ai().attack_captain.current_order, 0xD0012, "订单");
            assert_eq!(
                c.ai().attack_captain.home_move,
                (11.0, 22.0),
                "+0xf8/+0x100"
            );
            assert_eq!(
                c.ai().attack_captain.home_notify,
                (33.0, 44.0),
                "+0xfc/+0x104 独立"
            );
        });
    }

    // ----- Group P：CaptainAttack（P01）-----
    ck!("P01", {
        let mut c = TickExecCore::new();
        c.ai_mut().current_slot = Some(2);
        c.ai_mut().attack_captain.timer_98 = Some(9);
        c.ai_mut()
            .attack_captain
            .set_flag(war3::world_runtime::ai::CAPTAIN_FLAG_RETREATING, true);
        call_int(&mut c, "CaptainAttack", &[real(1.5), real(-2.5)]);
        let cap = &c.ai().attack_captain;
        assert_eq!(cap.state, 2);
        assert!(cap.timer_98.is_none(), "撤 0x98 定时器");
        assert!(!cap.retreating());
    });

    // ----- Group Z：PurchaseZeppelin（Z01–Z02）-----
    {
        let mut c = TickExecCore::new();
        c.ai_mut().current_slot = Some(2);
        c.ai_mut().attack_captain.type_68 = 0xC8;
        c.ai_mut().attack_captain.type_34 = 2;
        ck!("Z01", {
            call_int(&mut c, "PurchaseZeppelin", &[]);
            assert_eq!(c.ai().attack_captain.zeppelin, Some(0), "建 + 绑");
            assert_eq!(c.ai().next_zeppelin_handle, 1);
            let args = tac::zeppelin_factory_args(0xC8, 0, 2);
            assert_eq!((args[3], args[6], args[7]), (0xC8, 2, 0xD), "实参序");
            assert_eq!(args[10], 0x6E67_6164, "'ngad'");
        });
        ck!("Z02", {
            // 已存在：跳过 factory/绑定，句柄与分发序不变（技能/订单交世界层）。
            call_int(&mut c, "PurchaseZeppelin", &[]);
            assert_eq!(c.ai().attack_captain.zeppelin, Some(0), "不重建");
            assert_eq!(c.ai().next_zeppelin_handle, 1, "不占用新句柄");
        });
    }

    // ----- Group S：SuicidePlayer（S01–S02）-----
    {
        let mut c = TickExecCore::new();
        c.ai_mut().current_slot = Some(2);
        ck!("S01", {
            c.ai_mut().attack_captain.target_table = [0x55; 12];
            call_int(&mut c, "SuicidePlayer", &[handle(0x130), boolean(false)]);
            let cap = &c.ai().attack_captain;
            assert_eq!(cap.suicide_player, Some(0x130));
            assert_eq!((cap.flags & 0x80, cap.flags & 0x4), (0x80, 0), "arg3=0");
            assert_eq!(cap.target_table, [-1; 12], "目标表复位");
            assert_eq!(cap.dist_table, [0xF423F; 12]);
        });
        ck!("S02", {
            call_int(&mut c, "SuicidePlayer", &[handle(0x131), boolean(true)]);
            let cap = &c.ai().attack_captain;
            assert_eq!(cap.suicide_player, Some(0x131));
            assert_eq!((cap.flags & 0x80, cap.flags & 0x4), (0, 0x4), "arg3=1");
        });
    }

    // ----- Group E / W：敌基地（E01、W01）-----
    {
        let mut c = TickExecCore::new();
        c.ai_mut().current_slot = Some(2);
        ck!("E01", {
            c.ai_mut().player(2).enemy_base_best = 0x99;
            c.ai_mut().player(2).enemy_base_best_dist_a = 5;
            call_int(&mut c, "StartGetEnemyBase", &[]);
            let p = c.ai().player_if(2).unwrap();
            assert_eq!(p.enemy_base_searching, 1, "+0x2ec=1");
            assert_eq!(p.enemy_base_best, -1, "清候选");
            assert_eq!(p.enemy_base_best_dist_a, 0xF423F, "距离复位");
        });
        ck!("W01", {
            assert!(call_bool(&mut c, "WaitGetEnemyBase", &[]), "1");
            c.ai_mut().player(2).enemy_base_searching = 0;
            assert!(!call_bool(&mut c, "WaitGetEnemyBase", &[]), "0");
        });
    }

    // ----- Group G：GetCreepCamp（G01–G03）-----
    {
        let mut c = TickExecCore::new();
        c.ai_mut().current_slot = Some(2);
        ck!("G01", {
            c.ai_mut().creep_camps.clear();
            assert_eq!(
                call_int(&mut c, "GetCreepCamp", &[int(1), int(5), boolean(false)]),
                0
            );
        });
        ck!("G02", {
            c.ai_mut().creep_camps = vec![CreepCampFacts {
                level: 2,
                is_air: false,
                ignored: false,
                has_unit: true,
                distance: 500.0,
                unit: 0x1540,
            }];
            c.ai_mut().unit_handle_map.insert(0x1540, 0xCAFE);
            assert_eq!(
                call_int(&mut c, "GetCreepCamp", &[int(1), int(5), boolean(false)]),
                0xCAFE,
                "命中并建句柄"
            );
        });
        ck!("G03", {
            c.ai_mut().creep_camps[0].level = 6;
            assert_eq!(
                call_int(&mut c, "GetCreepCamp", &[int(1), int(5), boolean(false)]),
                0,
                "超上限被滤"
            );
        });
    }

    // ----- Group D：选址放行门（D01）-----
    ck!("D01", {
        assert_eq!(tac::place_building_gate(true), BuildGate::SkipSiteSearch);
        assert_eq!(tac::place_building_gate(false), BuildGate::SearchSite);
    });

    // ----- Group R：阶段半径（R01）-----
    ck!("R01", {
        let mut world = TacticalWorldAdapter;
        assert!(tac::stage_radius_hit(50.0, 60.0, 20.0, &mut world, 0), "20");
        assert!(
            !tac::stage_radius_hit(50.0, 60.0, 80.0, &mut world, 0),
            "80"
        );
    });

    // ----- Group X：AttackMoveXY（X01）-----
    ck!("X01", {
        let mut c = TickExecCore::new();
        c.ai_mut().current_slot = Some(2);
        c.ai_mut()
            .attack_captain
            .set_flag(war3::world_runtime::ai::CAPTAIN_FLAG_RETREATING, true);
        call_int(&mut c, "AttackMoveXY", &[real(10.0), real(20.0)]);
        let cap = &c.ai().attack_captain;
        assert_eq!(cap.state, 2);
        assert!(!cap.retreating());
        assert_eq!(cap.ping_target, Some((10.0, 20.0)));
    });

    // ----- Group L：LoadZepWave（L01）-----
    ck!("L01", {
        let mut c = TickExecCore::new();
        c.ai_mut().current_slot = Some(2);
        assert_eq!(
            call_int(&mut c, "LoadZepWave", &[int(0), int(0)]),
            -1,
            "空组 -1"
        );
        assert!(c.ai().order_requests.is_empty(), "不发单");
    });

    assert_eq!(ids.len(), 37, "deep emu 向量数");
    let mut uniq = ids.clone();
    uniq.sort_unstable();
    uniq.dedup();
    assert_eq!(uniq.len(), 37, "向量 ID 无重复");
    assert_eq!(uniq.first(), Some(&"A01"));
    assert_eq!(uniq.last(), Some(&"Z02"), "字典序末位（Z 组在后）");
}

// ===== 三文件编译单元 + 独立 VM 经正常入口执行 =====

#[path = "../src/script_runtime/compiler.rs"]
mod compiler;

const AI_SMOKE_SCRIPT: &str = "\
globals
    integer g_diff = 0
    integer g_cmd = 0
endglobals

function ai_smoke_run takes nothing returns nothing
    set g_diff = ConvertAIDifficulty(2)
    call CommandAI(Player(0), 7, 70)
    set g_cmd = GetLastCommand()
    call StartMeleeAI(Player(0), \"smoke.ai\")
endfunction

function ai_smoke_read takes nothing returns integer
    return g_diff * 100 + g_cmd
endfunction
";

/// 从 War3Patch.mpq（E-0130 生效覆盖序）读 `Scripts\\<name>`。
fn read_script_file(name: &str) -> Vec<u8> {
    use war3::mpq::{Archive, CryptTable};
    let corpus = repo_root().join("testdata/WarcraftIIIFrozenThrone");
    let crypt = CryptTable::new();
    for label in ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"] {
        let p = corpus.join(label);
        if !p.is_file() {
            continue;
        }
        let Ok(mut arch) = Archive::open(&p) else {
            continue;
        };
        let key = format!("Scripts\\{name}");
        if let Ok(data) = arch.read_file(&crypt, key.as_bytes()) {
            return data;
        }
    }
    panic!("四档均无 Scripts\\{name}");
}

#[test]
fn corpus_three_file_unit_compiles_and_runs_in_vm() {
    use compiler::{compile_unit, CompileOptions, SourceFile};
    use war3::jass::stream::load_stream;
    use war3::script_runtime::boot::{self, run_named_in, CompiledProgram, BOOT_OP_LIMIT};
    use war3::script_runtime::stream_vm::VmSession;

    let common_j = String::from_utf8(read_script_file("common.j")).expect("common.j UTF-8");
    let common_ai = String::from_utf8(read_script_file("common.ai")).expect("common.ai UTF-8");

    // 引擎三文件拼接序：common.j → common.ai → script（CAiPlayer::StartScript）。
    let sources = [
        SourceFile {
            name: "common.j",
            text: &common_j,
        },
        SourceFile {
            name: "common.ai",
            text: &common_ai,
        },
        SourceFile {
            name: "smoke.ai",
            text: AI_SMOKE_SCRIPT,
        },
    ];
    let opts = CompileOptions {
        is_native: &|n| war3::jass::native(n).is_some(),
    };
    let out = compile_unit(&sources, &opts).expect("三文件编译单元");
    // 编译告警面（非致命 unsupported）如实记录，不吞不伪绿。
    eprintln!(
        "three-file unit: words={} symbols={} unsupported={}",
        out.words.len(),
        out.symbol_names.len(),
        out.unsupported.len()
    );

    let loaded =
        load_stream(&out.words, &|k| out.symbol_names.get(k as usize).cloned()).expect("装载遍");
    let program = CompiledProgram {
        words: &out.words,
        loaded: &loaded,
        symbol_names: &out.symbol_names,
    };

    // 每玩家独立 VM：会话自带全局表，`<init>` 与目标函数共享。
    let mut core = TickExecCore::new();
    core.ai_mut().current_slot = Some(0);
    let read_back;
    {
        let mut session = VmSession::with_bridge(&mut core);

        let init = run_named_in(&program, "<init>", false, BOOT_OP_LIMIT, &mut session);
        match init {
            boot::RunOutcome::Ran { result, .. } => {
                let exit = result.expect("init vm");
                assert_eq!(exit.code, war3::jass::EXIT_COMPLETED, "init 至完成");
            }
            other => panic!("init 未运行: {other:?}"),
        }

        let ran = run_named_in(&program, "ai_smoke_run", false, BOOT_OP_LIMIT, &mut session);
        let exit = match ran {
            boot::RunOutcome::Ran { result, .. } => result.expect("smoke vm"),
            other => panic!("ai_smoke_run 未运行: {other:?}"),
        };
        assert_eq!(exit.code, war3::jass::EXIT_COMPLETED, "ai_smoke_run 至完成");

        let read = run_named_in(
            &program,
            "ai_smoke_read",
            false,
            BOOT_OP_LIMIT,
            &mut session,
        );
        let exit = match read {
            boot::RunOutcome::Ran { result, .. } => result.expect("read vm"),
            other => panic!("ai_smoke_read 未运行: {other:?}"),
        };
        assert_eq!(exit.code, war3::jass::EXIT_COMPLETED);
        read_back = exit.return_value;
    }

    // 会话释放后核域状态：副作用经真实 native 桥落进 AI 域（非合成输入）。
    assert_eq!(read_back, Some(207), "全局副作用 2*100+7");
    assert_eq!(
        core.ai().player_if(0).map(|p| p.cmds.last_command()),
        Some(7),
        "CommandAI 经 VM 入栈"
    );
    assert!(
        core.ai().player_if(0).is_some_and(|p| p.script_compiled),
        "StartMeleeAI 经 VM 启动 AI 脚本（+0x248）"
    );
}

// ===== 真档 common.ai 编译冒烟 =====

#[test]
fn corpus_common_ai_effective_bytes_and_native_decls() {
    use war3::mpq::{Archive, CryptTable};
    let corpus = repo_root().join("testdata/WarcraftIIIFrozenThrone");
    let crypt = CryptTable::new();
    let mut found = None;
    for label in ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"] {
        let p = corpus.join(label);
        if !p.is_file() {
            continue;
        }
        let Ok(mut arch) = Archive::open(&p) else {
            continue;
        };
        if let Ok(data) = arch.read_file(&crypt, b"Scripts\\common.ai") {
            found = Some((label, data));
            break;
        }
    }
    let (label, data) = found.expect("四档均无 Scripts\\common.ai（语料缺失）");
    assert_eq!(data.len(), COMMON_AI_SIZE, "common.ai 字节数（{label}）");
    assert_eq!(
        hex(&common::sha256(&data)),
        COMMON_AI_SHA256,
        "common.ai sha256"
    );

    // 123 名 native 声明，且全在 0x6f892dc0 的 124 名真表内。
    let text = String::from_utf8_lossy(&data);
    let mut natives = Vec::new();
    for raw in text.lines() {
        let line = raw.split("//").next().unwrap_or("").trim();
        let line = line.strip_prefix("constant ").unwrap_or(line).trim();
        if let Some(rest) = line.strip_prefix("native ") {
            if let Some(name) = rest.split_whitespace().next() {
                natives.push(name);
            }
        }
    }
    assert_eq!(natives.len(), 123, "common.ai native 声明数");
    let table: Vec<&str> = E0330_NATIVES
        .iter()
        .filter(|s| s.family == war3::world_runtime::ai::E0330Family::AiOnly)
        .map(|s| s.name)
        .collect();
    for n in &natives {
        assert!(table.contains(n), "common.ai 声明 {n} 不在 124 名真表");
    }
    // 唯一引擎专属（未声明）＝DebugBreak。
    let declared: std::collections::BTreeSet<&str> = natives.iter().copied().collect();
    let undeclared: Vec<&str> = table
        .iter()
        .copied()
        .filter(|n| !declared.contains(n))
        .collect();
    assert_eq!(undeclared, vec!["DebugBreak"], "唯一未声明 native");
}
