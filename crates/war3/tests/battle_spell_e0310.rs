//! E-0310 非攻击技能／施法链（Spell/Ability）＋订单下发（`Issue*Order`）首批可落码
//! 契约 S1–S6 验收测试（S2-W 纯消费写码窗，2026-12-02；零 REA job、零 War3.exe 启动）。
//!
//! 证据契约＝`docs/evidence/e0310.md` Q1–Q5 与 S1–S6。共四层对拍：
//!
//! 1. **身份钉值**：四份在档证据的 sha256 与两份摘要的自检行（`101/101`、`140/140`）。
//! 2. **真字节 101 组向量**（`evidence/parsers/probe_e0310_spell_emu.py` 的 `chk(...)`
//!    调用点，按 §1–§8 源序机械镜像；见 [`probe_emu_101_vectors`]）。探针读的是 32 位
//!    寄存器／内存 dword（无符号），产品读面为 `i32`／`f32`——浮点一律按 **位型** 比较。
//! 3. **真档 SLK 解析**：`Units\AbilityData.slk`（799 行×95 列）与
//!    `Units\AbilityMetaData.slk`（748 行×26 列）经 `objdb::EffectChain` 四档覆盖序取。
//! 4. **JASS 桥**：S2/S3/S5/S6 已闭合 native 的正向值、null 门、`Unsupported` 具名拒。
//!
//! 边界：U-S1/U-S2/U-S3/U-S4 已于 SPELL-CLOSURE-W 窗结清（见 `battle_spell_closure_e0310.rs`
//! 与 `docs/evidence/e0310.md` 消费注记二）：20 名 `IssueBuild/Neutral/Instant/Group*Order`
//! 变体、`GetOrderFlags` 运行期表、超距追击、引导波次与 `vt+0x3c0` 派发均已落码。
//! 本档保留 S1–S6 的首批契约断言；U-S3 那段「显式拒」改为「已入桥、不再 Unsupported」。

#![allow(dead_code)]

mod common;

use std::path::Path;

use war3::jass::slot_kind;
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::TickExecCore;
use war3::world_runtime::spell::ability::{
    dec_level, get_level, inc_level, make_permanent, set_level, CAbility, PlayerAbilityAvailability,
};
use war3::world_runtime::spell::cast::{
    on_effect_cost_cd, CastEvents, CastMachine, CastPhase, CastTimings, EffectAction, EffectHook,
    NoEffectHook,
};
use war3::world_runtime::spell::data::{
    fourcc, AbilityDataSlk, AbilityDefData, AbilityMetaDataSlk, LevelRecord, DEF_LEVEL_STRIDE,
    DEF_NULL_MAX_LEVEL,
};
use war3::world_runtime::spell::events::{
    self, SpellEventContext, EV_PLAYER_SPELL_EFFECT, EV_UNIT_SPELL_EFFECT,
};
use war3::world_runtime::spell::orders::{
    self, ability_order_error, can_issue_immediate, chain_order_error, get_issued_order_id,
    order_error_ok, OrderFlags, OrderTable, ORDER_EVENT_PLAYER_ID, ORDER_EVENT_UNIT_ID,
    ORDER_HOLD_ALIAS, ORDER_ID_NULL_SENTINEL, ORDER_QUEUE_LIMIT, ORDER_STOP,
};
use war3::world_runtime::spell::precast::{
    on_cooldown_done, phase_check, precheck, reset_cooldown, start_cooldown, PreCheckProbes,
    PRECHECK_DISABLED, PRECHECK_NOT_AVAILABLE, PRECHECK_NO_CHARGE, PRECHECK_NO_MANA, PRECHECK_OK,
    PRECHECK_ON_COOLDOWN, PRECHECK_SILENCED, RESET_CD_DURATION_BITS, UNIT_FLAG_ILLUSION,
};

const CORPUS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone"
);

// ===========================================================================
// 对拍脚手架（与探针 `chk(name, got, exp)` 同形）
// ===========================================================================

/// 逐项对拍累加器（探针 `checks` 列表的产品同形）。
#[derive(Default)]
struct Checks {
    total: usize,
    fails: Vec<String>,
}

impl Checks {
    fn chk<T: PartialEq + std::fmt::Debug>(&mut self, name: &str, got: T, exp: T) {
        self.total += 1;
        if got != exp {
            self.fails.push(format!("{name}: got={got:?} exp={exp:?}"));
        }
    }

    fn assert_clean(self, expect_total: usize) {
        assert_eq!(
            self.total, expect_total,
            "对拍项数 {} ≠ 探针登记 {expect_total}",
            self.total
        );
        assert!(
            self.fails.is_empty(),
            "{} 项不符（共 {} 项）：\n{}",
            self.fails.len(),
            self.total,
            self.fails.join("\n")
        );
    }
}

fn fbits(v: f32) -> u32 {
    v.to_bits()
}

/// 探针 §1 的三级 def（`lv_specs` 原值）。
fn probe_def() -> AbilityDefData {
    let specs = [
        (
            0x0011_u32, 0.25_f32, 6.0_f32, 3.0_f32, 75_i32, 10.0_f32, 200.0_f32, 600.0_f32,
        ),
        (0x0033, 0.50, 8.0, 4.0, 90, 8.5, 250.0, 700.0),
        (0x0077, 0.75, 10.0, 5.0, 110, 7.0, 300.0, 800.0),
    ];
    AbilityDefData {
        valid: true,
        code: fourcc("AHbz"),
        alias: fourcc("AHbz"),
        levels: 3,
        records: specs
            .into_iter()
            .map(
                |(targs, cast, dur, hero_dur, cost, cool, area, rng)| LevelRecord {
                    targs,
                    cast,
                    dur,
                    hero_dur,
                    cost,
                    cool,
                    area,
                    rng,
                    ..Default::default()
                },
            )
            .collect(),
    }
}

fn probe_abil() -> CAbility {
    CAbility::new(fourcc("AHbz"), Some(probe_def()))
}

const PROBE_LV_SPECS: [(u32, f32, f32, f32, i32, f32, f32, f32); 3] = [
    (0x0011, 0.25, 6.0, 3.0, 75, 10.0, 200.0, 600.0),
    (0x0033, 0.50, 8.0, 4.0, 90, 8.5, 250.0, 700.0),
    (0x0077, 0.75, 10.0, 5.0, 110, 7.0, 300.0, 800.0),
];

// ===========================================================================
// 1) 证据身份钉值（四份在档证据 + 两份摘要自检行）
// ===========================================================================

/// 证据根（仓库根）。
fn repo_root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read_evidence(rel: &str) -> Vec<u8> {
    std::fs::read(repo_root().join(rel)).unwrap_or_else(|e| panic!("{rel} 读取失败：{e}"))
}

fn hex32(d: &[u8; 32]) -> String {
    d.iter().map(|b| format!("{b:02x}")).collect()
}

/// 文本证据的 LF 归一化 sha256。
///
/// 在档证据是 LF 文本（`git ls-files --eol` = `i/lf w/lf`），登记的钉值即 LF 内容；
/// 但 `git archive` 导出会按 `.gitattributes` 的 `eol` 属性写 CRLF，使同一份内容
/// 出现两个哈希。此处先把 `\r\n` 折成 `\n` 再哈希——钉值仍能咬住内容变化，
/// 又不受导出/检出换行策略影响。
fn sha256_lf_normalized(bytes: &[u8]) -> [u8; 32] {
    let mut norm = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\r' && bytes.get(i + 1) == Some(&b'\n') {
            norm.push(b'\n');
            i += 2;
        } else {
            norm.push(bytes[i]);
            i += 1;
        }
    }
    common::sha256(&norm)
}

#[test]
fn evidence_identity_pins() {
    // sha256 钉值＝`docs/evidence/e0310.md` 登记与本次在档实测一致（两份摘要
    // 与登记值逐字相同；两份探针按在档内容钉住，防悄悄改写）。
    let pins = [
        (
            "evidence/parsers/probe_e0310_spell_static.py",
            "6fe23f55b0377925f3beaa83f3da6608cc69e0c8eb50347b5874674efc97722b",
        ),
        (
            "evidence/summaries/e0310-spell-static.txt",
            "a8f6fc8de2e473e3cbf7d1e9492f5da8f438bcd51a7c34b0a0bd42ebcc36336d",
        ),
        (
            "evidence/parsers/probe_e0310_spell_emu.py",
            "9fb4ad7beec262b8a9d4a769968cf165ca5bd15ab7a9cde206fb1a59dc455c0f",
        ),
        (
            "evidence/summaries/e0310-spell-emu.txt",
            "c53dd8a8a6d686fb604640ba3839c72dbd8368a4a969de6461be8c589e97189d",
        ),
    ];
    for (rel, want) in pins {
        let got = hex32(&sha256_lf_normalized(&read_evidence(rel)));
        assert_eq!(got, want, "{rel} sha256 与钉值不符");
        eprintln!("E0310 pin {rel} sha256={got}");
    }

    // 摘要自检行：emu 101/101、static 140/140（探针自身 PASS 计数）。
    let emu = String::from_utf8(read_evidence("evidence/summaries/e0310-spell-emu.txt")).unwrap();
    let stat =
        String::from_utf8(read_evidence("evidence/summaries/e0310-spell-static.txt")).unwrap();
    assert!(
        emu.contains("## 自检结果: 101/101 PASS"),
        "emu 摘要自检行缺失或计数不符"
    );
    assert!(
        stat.contains("## 自检结果: 140/140 PASS"),
        "static 摘要自检行缺失或计数不符"
    );

    // 二进本身份（探针头 `EXPECTED_GAME_SHA256`），摘要行内亦登记。
    let game = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
    );
    let bytes = std::fs::read(game).expect("Game.dll 在档");
    assert_eq!(
        hex32(&common::sha256(&bytes)),
        "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
        "Game.dll sha256 ≠ e0310 登记"
    );
}

// ===========================================================================
// 2) 真字节 101 组向量（探针 §1–§8 源序）
// ===========================================================================

/// 探针 §1：`CAbilityDefData` stride-0x68 逐级读取（17 项）。
fn vec_q1_def(c: &mut Checks) {
    assert_eq!(DEF_LEVEL_STRIDE, 0x68);
    let def = probe_def();
    c.chk("def_max_level", def.max_level(), 3);
    for (i, (targs, _cast, _dur, _hdur, cost, cool, _area, rng)) in
        PROBE_LV_SPECS.iter().enumerate()
    {
        c.chk(&format!("def_lv{i}_targs"), def.targs(i as i32), *targs);
        c.chk(&format!("def_lv{i}_cost"), def.cost(i as i32), *cost);
        c.chk(
            &format!("def_lv{i}_cool"),
            fbits(def.cool(i as i32)),
            fbits(*cool),
        );
        c.chk(
            &format!("def_lv{i}_rng"),
            fbits(def.rng(i as i32)),
            fbits(*rng),
        );
    }
    // 越界 3 与负 1：cost=0、cool 位型 0（0.0f）。
    c.chk("def_oob_cost", def.cost(3), 0);
    c.chk("def_neg_cost", def.cost(-1), 0);
    c.chk("def_oob_cool", fbits(def.cool(3)), 0u32);
    // 空 def → GetMaxLevel=1。
    c.chk(
        "def_null_max_level",
        AbilityDefData::default().max_level(),
        DEF_NULL_MAX_LEVEL,
    );
}

/// 探针 §2：Get/Set/Inc/Dec/永久（18 项）。
fn vec_q1_levels(c: &mut Checks) {
    // null unit / null abil → 0。
    c.chk("get_lv_null_unit", get_level(None), 0);
    let mut a = probe_abil();
    c.chk("get_lv_null_abil", get_level(None), 0); // 同一 null 面（链上无技能）
                                                   // 0-based 0 → 1；0-based 2 → 3。
    a.level_50 = 0;
    c.chk("get_lv_0based_0", get_level(Some(&a)), 1);
    a.level_50 = 2;
    c.chk("get_lv_0based_2", get_level(Some(&a)), 3);

    // Set：clamp [1, max=3]，刷新 targs。
    a.level_50 = 0;
    c.chk("set_lv_clamp_high", set_level(&mut a, 9), 3);
    c.chk("set_lv_targs_3", a.targs_4c, 0x0077);
    c.chk("set_lv_clamp_low", set_level(&mut a, 0), 1);
    c.chk("set_lv_targs_1", a.targs_4c, 0x0011);
    c.chk("set_lv_mid", set_level(&mut a, 2), 2);
    c.chk("set_lv_targs_2", a.targs_4c, 0x0033);

    // Inc 原版 max+1 越界特性：0-based 1 → 2(返3) → 3(返4) → 停(返4)。
    a.level_50 = 1;
    c.chk("inc_lv_2_to_3", inc_level(&mut a), 3);
    c.chk("inc_lv_3_to_4_quirk", inc_level(&mut a), 4);
    c.chk("inc_lv_4_cap", inc_level(&mut a), 4);

    // Dec 最低 0-based 0：1 → 0(返1) → 停(返1)。
    a.level_50 = 1;
    c.chk("dec_lv_2_to_1", dec_level(&mut a), 1);
    c.chk("dec_lv_1_floor", dec_level(&mut a), 1);

    // 永久引用计数：+0x38 0→1→2→1。
    a.perm_38 = 0;
    let p1 = make_permanent(Some(&mut a), true);
    c.chk("perm_inc1", (p1, a.perm_38), (1, 1));
    let p2 = make_permanent(Some(&mut a), true);
    c.chk("perm_inc2", (p2, a.perm_38), (1, 2));
    let p3 = make_permanent(Some(&mut a), false);
    c.chk("perm_dec1", (p3, a.perm_38), (1, 1));
}

/// 探针 §3：玩家禁用门（3 项）。
fn vec_q1_player_avail(c: &mut Checks) {
    let mut tbl = PlayerAbilityAvailability::default();
    let id = fourcc("AHbz");
    c.chk("player_avail_default", tbl.is_available(0x10000, id), true);
    tbl.set_available(0x10000, id, false);
    c.chk("player_avail_disable", tbl.is_available(0x10000, id), false);
    tbl.set_available(0x10000, id, true);
    c.chk("player_avail_enable", tbl.is_available(0x10000, id), true);
}

/// 探针 §4：冷却启动／0.01f 重置／到期（5 项）。
fn vec_q1_cooldown(c: &mut Checks) {
    let mut a = probe_abil();
    a.flags_20 = 0;
    let sched = start_cooldown(&mut a, 12.0);
    c.chk("cd_start_bit9", (a.flags_20 >> 9) & 1, 1u32);
    c.chk(
        "cd_start_timer",
        (sched.event, sched.duration_bits),
        (0xD01BE_u32, fbits(12.0)),
    );

    // 剩余 0.005 ≤ 0.01f → 跳过（不取消、不重排）。
    c.chk("cd_reset_skip_small", reset_cooldown(&a, 0.005), None);

    // 剩余 5.0 > 0.01f → 取消 1 个并重排 0.01f（位型 0x3c23d70a，事件 0xd01be）。
    let resched = reset_cooldown(&a, 5.0);
    c.chk(
        "cd_reset_resched",
        resched.map(|(n, s)| (n, s.event, s.duration_bits)),
        Some((1u32, 0xD01BE_u32, RESET_CD_DURATION_BITS)),
    );
    assert_eq!(RESET_CD_DURATION_BITS, 0x3C23_D70A);

    on_cooldown_done(&mut a);
    c.chk("cd_done_clears_bit9", (a.flags_20 >> 9) & 1, 0u32);
}

/// 探针 §5：`PreCheck` 全 7 级门控 11 组（11 项）。
fn vec_q2_precheck(c: &mut Checks) {
    struct Case {
        name: &'static str,
        probes: PreCheckProbes,
        u5c: u32,
        c3c: i32,
        fl: u32,
        c44: i32,
        sm: bool,
        ss: bool,
        exp: u32,
    }
    let ok = PreCheckProbes {
        has_mana: true,
        can_use: true,
        is_item: false,
        item_has_charge: true,
    };
    let cases = [
        Case {
            name: "disable_3c",
            probes: ok,
            u5c: 0,
            c3c: 1,
            fl: 0,
            c44: 0,
            sm: false,
            ss: false,
            exp: PRECHECK_DISABLED,
        },
        Case {
            name: "illusion_u5c",
            probes: ok,
            u5c: UNIT_FLAG_ILLUSION,
            c3c: 0,
            fl: 0,
            c44: 0,
            sm: false,
            ss: false,
            exp: PRECHECK_DISABLED,
        },
        Case {
            name: "no_mana",
            probes: PreCheckProbes {
                has_mana: false,
                ..ok
            },
            u5c: 0,
            c3c: 0,
            fl: 0,
            c44: 0,
            sm: false,
            ss: false,
            exp: PRECHECK_NO_MANA,
        },
        Case {
            name: "no_mana_skipped",
            probes: PreCheckProbes {
                has_mana: false,
                ..ok
            },
            u5c: 0,
            c3c: 0,
            fl: 0,
            c44: 0,
            sm: true,
            ss: false,
            exp: PRECHECK_OK,
        },
        Case {
            name: "on_cooldown",
            probes: ok,
            u5c: 0,
            c3c: 0,
            fl: 0x200,
            c44: 0,
            sm: false,
            ss: false,
            exp: PRECHECK_ON_COOLDOWN,
        },
        Case {
            name: "cd_bit31_bypass",
            probes: ok,
            u5c: 0,
            c3c: 0,
            fl: 0x8000_0200,
            c44: 0,
            sm: false,
            ss: false,
            exp: PRECHECK_OK,
        },
        Case {
            name: "silenced_44",
            probes: ok,
            u5c: 0,
            c3c: 0,
            fl: 0,
            c44: 1,
            sm: false,
            ss: false,
            exp: PRECHECK_SILENCED,
        },
        Case {
            name: "silence_skipped",
            probes: ok,
            u5c: 0,
            c3c: 0,
            fl: 0,
            c44: 1,
            sm: false,
            ss: true,
            exp: PRECHECK_OK,
        },
        Case {
            name: "player_disabled",
            probes: PreCheckProbes {
                can_use: false,
                ..ok
            },
            u5c: 0,
            c3c: 0,
            fl: 0,
            c44: 0,
            sm: false,
            ss: false,
            exp: PRECHECK_NOT_AVAILABLE,
        },
        Case {
            name: "item_no_charge",
            probes: PreCheckProbes {
                is_item: true,
                item_has_charge: false,
                ..ok
            },
            u5c: 0,
            c3c: 0,
            fl: 0,
            c44: 0,
            sm: false,
            ss: false,
            exp: PRECHECK_NO_CHARGE,
        },
        Case {
            name: "all_pass",
            probes: ok,
            u5c: 0,
            c3c: 0,
            fl: 0,
            c44: 0,
            sm: false,
            ss: false,
            exp: PRECHECK_OK,
        },
    ];
    for case in cases {
        let mut a = probe_abil();
        a.disable_3c = case.c3c;
        a.disable_44 = case.c44;
        a.flags_20 = case.fl;
        c.chk(
            &format!("precheck_{}", case.name),
            precheck(&a, case.u5c, &case.probes, case.ss, case.sm),
            case.exp,
        );
    }
}

/// 探针 §6：`PhaseCheck` 四态 + `OnEffectCostCD` 三段序列（7 项）。
fn vec_q2_effect(c: &mut Checks) {
    c.chk("phasechk_m0_cd0", phase_check(false, false), false);
    c.chk("phasechk_m0_cd1", phase_check(false, true), false);
    c.chk("phasechk_m1_cd1", phase_check(true, true), false);
    c.chk("phasechk_m1_cd0", phase_check(true, false), true);

    struct AbortHook;
    impl EffectHook for AbortHook {
        fn apply(&mut self, _: &CAbility) -> bool {
            false
        }
    }

    let mut a = probe_abil();
    let mut noop = NoEffectHook;
    a.flags_20 = 0;
    c.chk(
        "eff_normal_seq",
        on_effect_cost_cd(&mut a, &mut noop, 75.0, 10.0, false),
        vec![
            EffectAction::SpendMana(75.0),
            EffectAction::Effect,
            EffectAction::StartCooldown(10.0),
        ],
    );
    a.flags_20 = 0;
    c.chk(
        "eff_abort_no_cd",
        on_effect_cost_cd(&mut a, &mut AbortHook, 50.0, 10.0, false),
        vec![EffectAction::SpendMana(50.0), EffectAction::Effect],
    );
    a.flags_20 = 0;
    c.chk(
        "eff_zero_cost_cd",
        on_effect_cost_cd(&mut a, &mut noop, 0.0, 0.0, false),
        vec![EffectAction::Effect],
    );
}

/// 探针 §7：`GetSpellAbilityId` 10 码 + SimpleSpell 目标坐标（16 项）。
fn vec_q3_events(c: &mut Checks) {
    let ctx_abil = fourcc("AHbz"); // 玩家桶
    let ctx_unit = fourcc("AHhb"); // 单位桶（探针 rig 的两条事件对象）
    for ev in [
        271_u32, 272, 273, 274, 275, 276, 277, 288, 289, 290, 291, 292, 293, 294,
    ] {
        // 探针按事件桶分派：272..276 读玩家对象（'AHbz'）、289..293 读单位对象（'AHhb'）。
        let id = if (272..=276).contains(&ev) {
            ctx_abil
        } else if (289..=293).contains(&ev) {
            ctx_unit
        } else {
            0
        };
        let ctx = SpellEventContext {
            ability_id: id,
            ..Default::default()
        };
        let exp = if (272..=276).contains(&ev) {
            ctx_abil
        } else if (289..=293).contains(&ev) {
            ctx_unit
        } else {
            0
        };
        c.chk(
            &format!("get_spell_id_ev{ev}"),
            events::get_spell_ability_id(&ctx, ev),
            exp,
        );
    }

    // SimpleSpell_GetTgtX/Y：`[+0xf8]`/`[+0x100]`（位型对拍）。
    let sctx = SpellEventContext {
        ability_id: ctx_abil,
        derived_aasm: true,
        target_x: -512.25,
        target_y: 1024.75,
        ..Default::default()
    };
    c.chk(
        "simplespell_tgt_x",
        fbits(events::get_spell_target_x(&sctx, EV_PLAYER_SPELL_EFFECT)),
        fbits(-512.25),
    );
    c.chk(
        "simplespell_tgt_y",
        fbits(events::get_spell_target_y(&sctx, EV_PLAYER_SPELL_EFFECT)),
        fbits(1024.75),
    );
}

/// 探针 §8：`OrderErrorOk`／`CanIssueImm` 三重禁用／`GetIssuedOrderId`（24 项）。
fn vec_q4_orders(c: &mut Checks) {
    for (err, exp) in [
        (0u32, true),
        (0xDC, true),
        (0xDD, false),
        (0xB9, false),
        (0xD1, false),
        (0xD2, false),
    ] {
        c.chk(&format!("order_err_ok_{err:#x}"), order_error_ok(err), exp);
    }

    // 内置码：0xd0005 恒 0；0xd0004 存活 0 / 死亡（+0x5c&0x100）0xdd。
    c.chk(
        "can_imm_d0005",
        can_issue_immediate(ORDER_HOLD_ALIAS, 0, 0),
        0,
    );
    c.chk(
        "can_imm_d0004_alive",
        can_issue_immediate(ORDER_STOP, 0, 0),
        0,
    );
    c.chk(
        "can_imm_d0004_dead",
        can_issue_immediate(ORDER_STOP, 0x100, 0),
        0xDD,
    );

    // 三重禁用计数：+0x40→0xdd、+0x3c/+0x44→0xb9、全 0→0。
    c.chk("can_imm_hidden_40", ability_order_error(0, 1, 0), 0xDD);
    c.chk("can_imm_disable_3c", ability_order_error(1, 0, 0), 0xB9);
    c.chk("can_imm_silence_44", ability_order_error(0, 0, 1), 0xB9);
    c.chk("can_imm_ready", ability_order_error(0, 0, 0), 0);

    // GetIssuedOrderId：38..40→0xd0079、75..77→0xd007c、其余 0、空订单 0xd0142。
    for ev in [37_i32, 38, 39, 40, 41, 74, 75, 76, 77, 78] {
        let exp = if (38..=40).contains(&ev) {
            ORDER_EVENT_PLAYER_ID
        } else if (75..=77).contains(&ev) {
            ORDER_EVENT_UNIT_ID
        } else {
            0
        };
        c.chk(
            &format!("get_order_id_ev{ev}"),
            get_issued_order_id(ev, false),
            exp,
        );
    }
    c.chk(
        "get_order_id_null_sentinel",
        get_issued_order_id(75, true),
        ORDER_ID_NULL_SENTINEL,
    );
}

/// 真字节 101 组向量总驱动：项数与探针摘要自检行 `101/101` 对齐。
#[test]
fn probe_emu_101_vectors() {
    let mut c = Checks::default();
    vec_q1_def(&mut c);
    vec_q1_levels(&mut c);
    vec_q1_player_avail(&mut c);
    vec_q1_cooldown(&mut c);
    vec_q2_precheck(&mut c);
    vec_q2_effect(&mut c);
    vec_q3_events(&mut c);
    vec_q4_orders(&mut c);
    // 17 + 18 + 3 + 5 + 11 + 7 + 16 + 24 = 101（探针 `## 自检结果: 101/101 PASS`）。
    c.assert_clean(101);

    // 探针之外的产品面补充（不计入 101）：全链归并取最小非零错误码。
    assert_eq!(
        chain_order_error([0u32, 0xDD, 0xB9]),
        0xB9,
        "全链最小非零码"
    );
    assert_eq!(chain_order_error([0u32, 0]), 0, "全链可发");
}

/// 5 阶段状态机（S4）：正常序与打断序（探针 §6 时序的机层投影）。
#[test]
fn cast_machine_five_phases_and_interrupt() {
    let timings = CastTimings {
        cast: 0.25,
        castpt: 0.5,
        castbsw: 0.0,
    };
    let ev = CastEvents::player();
    let mut a = probe_abil();
    let mut m = CastMachine::new(ev);
    m.begin_channel(&mut a, timings);
    assert_eq!(m.phase, CastPhase::Channel);
    assert_eq!(m.phase_timer, Some(0.25));
    m.advance_to_cast(&mut a, timings);
    assert_eq!(m.phase, CastPhase::Cast);
    assert_eq!(m.phase_timer, Some(0.5));
    m.advance_to_effect(&mut a, timings, 75.0, 10.0, false, &mut NoEffectHook);
    assert_eq!(m.phase, CastPhase::EndCast);
    assert_eq!(
        m.emitted,
        vec![ev.channel, ev.cast, ev.effect, ev.finish, ev.endcast]
    );

    // 打断（0xd0144）：清 0x1000、跳过 FINISH 直发 ENDCAST。
    let ev2 = CastEvents::unit();
    let mut a2 = probe_abil();
    let mut m2 = CastMachine::new(ev2);
    m2.begin_channel(&mut a2, timings);
    assert!(m2.interrupt(&mut a2));
    assert_eq!(m2.phase, CastPhase::EndCast);
    assert_eq!(m2.emitted, vec![ev2.channel, ev2.endcast]);
    assert!(!m2.emitted.contains(&ev2.finish), "打断必须跳过 FINISH");
}

// ===========================================================================
// 3) 真档 SLK 解析（799×95 / 748×26）
// ===========================================================================

#[test]
fn real_slk_ability_data_and_metadata() {
    let mut chain = war3::objdb::EffectChain::open(Path::new(CORPUS)).expect("生效链打开");

    let hit = chain
        .read_effective(b"Units\\AbilityData.slk")
        .expect("AbilityData.slk 在档");
    assert_eq!(hit.winner, 0, "标准带胜出档＝War3Patch");
    assert_eq!(
        hex32(&common::sha256(&hit.bytes)),
        "ddc360800784f808219bbc2518b16b0f12413082aada2755cc00944adcc31cec",
        "AbilityData.slk 内容 sha256 ≠ e0310 登记"
    );
    assert_eq!(hit.bytes.len(), 828_693);

    let slk = AbilityDataSlk::parse(&hit.bytes).expect("AbilityData.slk 解析");
    assert_eq!(slk.row_count(), 799, "行数");
    assert_eq!(slk.column_count(), 95, "列数");
    // 行键＝列 0 alias；`code` 是能力类 fourCC（E-0309 同型教训）。
    assert!(slk.row_ids().iter().any(|r| *r == "AHbz"), "AHbz 行在档");
    let defs = slk.build_defs();
    assert!(defs.len() > 700, "def 表规模 {} 偏小", defs.len());
    let bz = defs.get(&fourcc("AHbz")).expect("AHbz alias 在 def 表");
    assert!(bz.valid && bz.levels >= 1, "AHbz levels={}", bz.levels);
    assert_eq!(bz.max_level(), bz.levels);
    assert_eq!(bz.alias, fourcc("AHbz"));
    // 逐级越界读返 0 / 0.0f。
    assert_eq!(bz.cost(bz.levels), 0);
    assert_eq!(fbits(bz.cool(bz.levels)), 0u32);
    assert_eq!(fbits(bz.rng(-1)), 0u32);

    let hit = chain
        .read_effective(b"Units\\AbilityMetaData.slk")
        .expect("AbilityMetaData.slk 在档");
    assert_eq!(
        hex32(&common::sha256(&hit.bytes)),
        "42249bc577463896a9b1fece959c6bd5f815eb42c4899b8c899620b547a5b3f6",
        "AbilityMetaData.slk 内容 sha256 ≠ e0310 登记"
    );
    assert_eq!(hit.bytes.len(), 216_026);
    let meta = AbilityMetaDataSlk::parse(&hit.bytes).expect("AbilityMetaData.slk 解析");
    assert_eq!(meta.row_count(), 748, "行数");
    assert_eq!(meta.column_count(), 26, "列数");
    assert!(!meta.row_ids().is_empty());
    assert!(meta.column_names().iter().any(|c| !c.is_empty()));
}

// ===========================================================================
// 4) S6 静态订单表（348 条真字节）
// ===========================================================================

#[test]
fn static_order_table_348() {
    // 静态注册体 348 次注册；其中 `recharge`（0xd00bd）被重复注册两次（真字节原样），
    // 故按名去重后 347 条。
    assert_eq!(
        war3::world_runtime::spell::order_table::ORDER_TABLE.len(),
        348,
        "静态注册体 0x6f46a570 注册次数"
    );
    let mut t = OrderTable::default();
    t.install_static_table();
    assert_eq!(t.len(), 347, "去重后名条数（recharge 重复注册）");
    assert_eq!(t.order_id("recharge"), 0xD00BD, "重复名同一 ID");
    // 首尾锚（证据 §6）。
    assert_eq!(t.order_id("attack"), 0xD000F);
    assert_eq!(t.order_id("neutralspell"), 0xD0296);
    assert_eq!(t.order_id2string(0xD000F), "attack");
    assert_eq!(t.order_id2string(0xD0296), "neutralspell");
    assert_eq!(t.order_id2string(0), "");
    // 未命中回退对象名表。
    assert_eq!(t.order_id("no_such_order"), 0);
    t.register_object("hpea", 0xD0123);
    assert_eq!(t.order_id("hpea"), 0, "OrderId 不回退对象名表");
    assert_eq!(
        t.str_to_order_id("hpea"),
        0xD0123,
        "StrToOrderId 回退对象名表"
    );
    // 队列上限 500。
    let mut q = orders::OrderQueue::default();
    for i in 0..ORDER_QUEUE_LIMIT {
        assert!(q.submit(0xD000F, false), "第 {i} 条应入队");
    }
    assert!(!q.submit(0xD000F, false), "第 501 条应被上限丢弃");
    assert_eq!(q.current(), 0xD000F);
    assert!(!q.submit(0xD0079, true), "死亡静默丢");
    // 目标订单降级点订单（flags bit1）。
    let out = orders::issue_target_gate(0xDD, 0, OrderFlags(0x2));
    assert!(out.downgraded_to_point && out.submitted);
    let out = orders::issue_target_gate(0xDD, 0, OrderFlags(0));
    assert!(!out.downgraded_to_point && !out.submitted);
    assert_eq!(orders::select_min_priority(&[9, 2, 7]), Some(1));
}

// ===========================================================================
// 5) JASS 桥（S2/S3/S5/S6）
// ===========================================================================

fn int_s(v: i32) -> Slot {
    Slot {
        kind: slot_kind::INTEGER,
        value: v,
    }
}
fn real_s(v: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}
fn h_s(v: i32) -> Slot {
    Slot {
        kind: slot_kind::HANDLE,
        value: v,
    }
}
fn bool_s(v: bool) -> Slot {
    Slot {
        kind: slot_kind::BOOLEAN,
        value: i32::from(v),
    }
}

/// 装配一个带真档 def 表与静态订单表的 core，并造一个步兵单位。
fn bridge_core() -> (TickExecCore, i32) {
    let mut chain = war3::objdb::EffectChain::open(Path::new(CORPUS)).expect("生效链打开");
    let hit = chain
        .read_effective(b"Units\\AbilityData.slk")
        .expect("AbilityData.slk 在档");
    let slk = AbilityDataSlk::parse(&hit.bytes).expect("解析");
    let defs = slk.build_defs();

    let mut core = TickExecCore::new();
    core.install_ability_defs(defs);
    core.install_order_table();

    let p0 = core.try_call("Player", &[int_s(0)]).expect("Player").value;
    let u = core
        .try_call(
            "CreateUnit",
            &[
                h_s(p0),
                int_s(fourcc("hfoo") as i32),
                real_s(0.0),
                real_s(0.0),
                real_s(0.0),
            ],
        )
        .expect("CreateUnit")
        .value;
    (core, u)
}

#[test]
fn bridge_ability_lifecycle() {
    let (mut core, u) = bridge_core();
    let id = fourcc("AHbz") as i32;

    // UnitAddAbility：首次 true，二次 false（查重门）。
    assert_eq!(
        core.try_call("UnitAddAbility", &[h_s(u), int_s(id)])
            .unwrap()
            .value,
        1
    );
    assert_eq!(
        core.try_call("UnitAddAbility", &[h_s(u), int_s(id)])
            .unwrap()
            .value,
        0
    );

    // 等级 1 → Set 99 clamp 到真档 max_level → Inc 原版 max+1 特性。
    assert_eq!(
        core.try_call("GetUnitAbilityLevel", &[h_s(u), int_s(id)])
            .unwrap()
            .value,
        1
    );
    let max = core
        .spell_ability(u, fourcc("AHbz"))
        .unwrap()
        .def
        .as_ref()
        .unwrap()
        .max_level();
    assert!(max >= 1, "AHbz 真档 max_level={max}");
    assert_eq!(
        core.try_call("SetUnitAbilityLevel", &[h_s(u), int_s(id), int_s(99)])
            .unwrap()
            .value,
        max,
        "Set 超上限应 clamp 到 max"
    );
    // 此刻 0-based = max-1 < max → Inc 可再进一级，返回 max+1（原版越界特性）。
    assert_eq!(
        core.try_call("IncUnitAbilityLevel", &[h_s(u), int_s(id)])
            .unwrap()
            .value,
        max + 1,
        "Inc 原版 0-based<max 直接比较导致可越到 max+1"
    );
    assert_eq!(
        core.try_call("IncUnitAbilityLevel", &[h_s(u), int_s(id)])
            .unwrap()
            .value,
        max + 1,
        "已到 0-based max 后停住"
    );
    assert_eq!(
        core.try_call("DecUnitAbilityLevel", &[h_s(u), int_s(id)])
            .unwrap()
            .value,
        max,
        "Dec 退一级"
    );
    assert_eq!(
        core.try_call("SetUnitAbilityLevel", &[h_s(u), int_s(id), int_s(1)])
            .unwrap()
            .value,
        1
    );

    // UnitMakeAbilityPermanent：+0x38 引用计数单源同步。
    assert_eq!(
        core.try_call(
            "UnitMakeAbilityPermanent",
            &[h_s(u), bool_s(true), int_s(id)]
        )
        .unwrap()
        .value,
        1
    );
    assert_eq!(core.spell_ability(u, fourcc("AHbz")).unwrap().perm_38, 1);
    assert_eq!(
        core.try_call(
            "UnitMakeAbilityPermanent",
            &[h_s(u), bool_s(true), int_s(id)]
        )
        .unwrap()
        .value,
        1
    );
    assert_eq!(core.spell_ability(u, fourcc("AHbz")).unwrap().perm_38, 2);
    assert_eq!(
        core.try_call(
            "UnitMakeAbilityPermanent",
            &[h_s(u), bool_s(false), int_s(id)]
        )
        .unwrap()
        .value,
        1
    );
    assert_eq!(core.spell_ability(u, fourcc("AHbz")).unwrap().perm_38, 1);

    // UnitResetCooldown：剩余 >0.01f 时清 bit9（重排核见 precast）。
    assert_eq!(
        core.spell_ability(u, fourcc("AHbz")).unwrap().flags_20 & 0x200,
        0
    );
    let a = core.spell_ability_mut(u, fourcc("AHbz")).expect("技能在链");
    start_cooldown(a, 12.0);
    assert_eq!(
        core.spell_ability(u, fourcc("AHbz")).unwrap().flags_20 & 0x200,
        0x200
    );
    core.set_spell_reset_remaining(5.0);
    core.try_call("UnitResetCooldown", &[h_s(u)]).unwrap();
    assert_eq!(
        core.spell_ability(u, fourcc("AHbz")).unwrap().flags_20 & 0x200,
        0,
        ">0.01f 应清冷却位"
    );

    // 再置冷却，剩余 ≤0.01f 时不清位（0.01f 门）。
    let a = core.spell_ability_mut(u, fourcc("AHbz")).expect("技能在链");
    start_cooldown(a, 12.0);
    core.set_spell_reset_remaining(0.005);
    core.try_call("UnitResetCooldown", &[h_s(u)]).unwrap();
    assert_eq!(
        core.spell_ability(u, fourcc("AHbz")).unwrap().flags_20 & 0x200,
        0x200,
        "≤0.01f 跳过"
    );

    // UnitRemoveAbility：命中 true、再从 GetUnitAbilityLevel 读 0。
    assert_eq!(
        core.try_call("UnitRemoveAbility", &[h_s(u), int_s(id)])
            .unwrap()
            .value,
        1
    );
    assert_eq!(
        core.try_call("GetUnitAbilityLevel", &[h_s(u), int_s(id)])
            .unwrap()
            .value,
        0
    );
    assert_eq!(
        core.try_call("UnitRemoveAbility", &[h_s(u), int_s(id)])
            .unwrap()
            .value,
        0
    );

    // SetPlayerAbilityAvailable 不改变等级读面（玩家门在 PreCheck 侧）。
    core.try_call(
        "SetPlayerAbilityAvailable",
        &[h_s(0), int_s(id), bool_s(false)],
    )
    .unwrap();
    assert!(core
        .try_call("GetUnitAbilityLevel", &[h_s(u), int_s(id)])
        .is_ok());
}

#[test]
fn bridge_get_spell_star() {
    let (mut core, u) = bridge_core();
    // null 门：ctx 缺席 → 具名 Unsupported。
    assert!(
        core.try_call("GetSpellAbilityId", &[]).is_err(),
        "未置 ctx 应显式拒"
    );
    assert!(core.try_call("GetSpellTargetLoc", &[]).is_err());

    let ctx = SpellEventContext {
        ability_id: fourcc("AHbz"),
        ability_handle: 0x1122,
        caster_handle: u,
        derived_abil: true,
        derived_aasm: true,
        target_widget: 0x3344,
        target_kind: fourcc("unit"),
        target_x: -512.25,
        target_y: 1024.75,
    };
    core.set_spell_event_ctx(Some(ctx));
    core.set_event_ctx(EV_PLAYER_SPELL_EFFECT, 0);

    assert_eq!(
        core.try_call("GetSpellAbilityId", &[]).unwrap().value,
        fourcc("AHbz") as i32
    );
    assert_eq!(core.try_call("GetSpellAbility", &[]).unwrap().value, 0x1122);
    assert_eq!(core.try_call("GetSpellAbilityUnit", &[]).unwrap().value, u);
    assert_eq!(
        core.try_call("GetSpellTargetUnit", &[]).unwrap().value,
        0x3344
    );
    assert_eq!(
        core.try_call("GetSpellTargetItem", &[]).unwrap().value,
        0,
        "目标类型非 item"
    );
    assert_eq!(
        core.try_call("GetSpellTargetX", &[]).unwrap().value,
        fbits(-512.25) as i32
    );
    let loc = core.try_call("GetSpellTargetLoc", &[]).unwrap();
    assert_eq!(loc.kind, slot_kind::HANDLE);
    assert_ne!(loc.value, 0, "Location 句柄应产生");

    // 非施法事件码 → 0（跳表门）。
    core.set_event_ctx(271, 0);
    assert_eq!(core.try_call("GetSpellAbilityId", &[]).unwrap().value, 0);
    // 'AAsm' 门关：目标取值全部退化。
    core.set_event_ctx(EV_UNIT_SPELL_EFFECT, 0);
    let mut ctx = core.spell_event_ctx().unwrap().clone();
    ctx.derived_aasm = false;
    core.set_spell_event_ctx(Some(ctx));
    assert_eq!(core.try_call("GetSpellTargetUnit", &[]).unwrap().value, 0);
    assert_eq!(core.try_call("GetSpellTargetX", &[]).unwrap().value, 0);
}

#[test]
fn bridge_order_table_and_issue() {
    let (mut core, u) = bridge_core();
    core.set_literal_strings(&["attack".to_string(), "blizzard".to_string()]);

    // 名↔ID：字面量串 id 走 literal_text 解析面。
    assert_eq!(
        core.try_call("OrderId", &[int_s(0)]).unwrap().value,
        0xD000F
    );
    // `StrToOrderId` 是引擎内部解析器（不在 native 表）——产品面直接读表。
    assert_eq!(core.spell_orders().str_to_order_id("blizzard"), 0xD0079);
    let s = core.try_call("OrderId2String", &[int_s(0xD0079)]).unwrap();
    assert_eq!(s.kind, slot_kind::STRING);
    assert_ne!(s.value, 0);
    assert_eq!(
        core.try_call("OrderId", &[int_s(99)]).unwrap().value,
        0,
        "越界串 id → 0"
    );

    // IssueImmediateOrderById：存活 → 提交并入队；GetUnitCurrentOrder 读队头。
    assert_eq!(
        core.try_call("IssueImmediateOrderById", &[h_s(u), int_s(0xD0079)])
            .unwrap()
            .value,
        1
    );
    assert_eq!(
        core.try_call("GetUnitCurrentOrder", &[h_s(u)])
            .unwrap()
            .value,
        0xD0079
    );
    // 0xd0004（stop）在死亡位下拒（`+0x5c&0x100`）。
    core.set_unit_flags_5c(u, 0x100);
    assert_eq!(
        core.try_call(
            "IssueImmediateOrderById",
            &[h_s(u), int_s(ORDER_STOP as i32)]
        )
        .unwrap()
        .value,
        0
    );
    core.set_unit_flags_5c(u, 0);

    // E-0310 R4: flags == 0 submits the point order and returns false.
    assert_eq!(
        core.try_call(
            "IssuePointOrderById",
            &[h_s(u), int_s(0xD0079), real_s(1.0), real_s(2.0)]
        )
        .unwrap()
        .value,
        0
    );
    assert_eq!(
        core.try_call("IssueTargetOrderById", &[h_s(u), int_s(0xD007C), h_s(u)])
            .unwrap()
            .value,
        1
    );
    assert_eq!(
        core.try_call(
            "IssuePointOrder",
            &[h_s(u), int_s(0), real_s(-2.5), real_s(3.0)]
        )
        .unwrap()
        .value,
        1
    );
    let loc = core.try_call("Location", &[real_s(77.5), real_s(-8.25)]).unwrap();
    for (name, order) in [("IssuePointOrderLoc", 0), ("IssuePointOrderByIdLoc", 0xD000F)] {
        for (target, expected) in [(h_s(0), 0), (loc, 1)] {
            assert_eq!(core.try_call(name, &[h_s(u), int_s(order), target]).unwrap().value, expected);
        }
    }
    assert_eq!(
        core.try_call("IssuePointOrderLoc", &[h_s(u), int_s(99), loc]).unwrap().value,
        0
    );
    let points = &core.units()[&u].point_orders;
    assert_eq!(points.iter().map(|order| (order.order_id, order.widget, order.point)).collect::<Vec<_>>(), [
        (0xD0079, None, Some((1.0, 2.0))),
        (0xD000F, None, Some((-2.5, 3.0))),
        (0xD000F, None, Some((77.5, -8.25))),
        (0xD000F, None, Some((77.5, -8.25))),
    ]);

    // GetIssuedOrderId：fire 窗缺席 → 具名拒；置 38 → 0xd0079；置 41 → 0。
    assert!(core.try_call("GetIssuedOrderId", &[]).is_err());
    core.set_order_event(Some(38));
    assert_eq!(
        core.try_call("GetIssuedOrderId", &[]).unwrap().value,
        ORDER_EVENT_PLAYER_ID as i32
    );
    core.set_order_event(Some(75));
    assert_eq!(
        core.try_call("GetIssuedOrderId", &[]).unwrap().value,
        ORDER_EVENT_UNIT_ID as i32
    );
    core.set_order_event(Some(41));
    assert_eq!(core.try_call("GetIssuedOrderId", &[]).unwrap().value, 0);

    // S9 结清：原 U-S3 的 20 名变体已全部入桥（不再是 Unsupported）。
    // 断言「能被分派」而非具体返回值——返回值语义见 `battle_spell_closure_e0310.rs`。
    for name in [
        "IssueBuildOrder",
        "IssueBuildOrderById",
        "IssueNeutralImmediateOrderById",
        "IssueInstantPointOrder",
        "GroupTargetOrderById",
    ] {
        assert!(
            core.try_call(name, &[h_s(u), int_s(0), h_s(u)]).is_ok(),
            "{name} 应已实现（原 U-S3 拒臂已移除）"
        );
    }

    // 已证 native 覆盖：本窗入桥名与保留臂名均须在 native 表登记（无「Unknown」）。
    for name in [
        "UnitAddAbility",
        "UnitMakeAbilityPermanent",
        "UnitRemoveAbility",
        "GetUnitAbilityLevel",
        "SetUnitAbilityLevel",
        "IncUnitAbilityLevel",
        "DecUnitAbilityLevel",
        "SetPlayerAbilityAvailable",
        "UnitResetCooldown",
        "IssueImmediateOrder",
        "IssueImmediateOrderById",
        "IssuePointOrder",
        "IssuePointOrderById",
        "IssuePointOrderLoc",
        "IssuePointOrderByIdLoc",
        "IssueTargetOrder",
        "IssueTargetOrderById",
        "GetIssuedOrderId",
        "GetUnitCurrentOrder",
    ] {
        assert!(core.info(name).is_some(), "native 表缺 {name}");
    }
    // `OrderId` 家族在 native 表内的实名（`StrToOrderId` 不在表内——见桥注记）。
    for name in ["OrderId", "OrderId2String"] {
        assert!(core.info(name).is_some(), "native 表缺 {name}");
    }
    assert!(
        core.info("StrToOrderId").is_none(),
        "StrToOrderId 非 JASS native"
    );
    for name in [
        "GetSpellAbility",
        "GetSpellAbilityId",
        "GetSpellAbilityUnit",
        "GetSpellTargetUnit",
        "GetSpellTargetItem",
        "GetSpellTargetDestructable",
        "GetSpellTargetLoc",
        "GetSpellTargetX",
        "GetSpellTargetY",
    ] {
        assert!(core.info(name).is_some(), "native 表缺 {name}");
    }
}
