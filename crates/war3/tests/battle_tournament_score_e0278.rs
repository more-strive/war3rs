//! E-0278 面③＋增补（2026-11-18 e 批）未决②定谳：锦标赛分走查 visitor
//! FUN_6f24d610 消费验收（2026-12-07 JGAP-Q7-W 纯消费写码窗，对局台账认领 R 号
//! 见任务记录）。
//!
//! 覆盖（预期值机械解析自 `evidence/summaries/jgap-ev-static.txt` §Q7 查库已闭锚
//! ＋`evidence/summaries/e0278e-parity-gaps.txt` §Score visitor 伪码全文；
//! 模型＝转录，消费窗零 REA job、零 War3.exe 启动/attach、零运行期探针）：
//! - 入口 `GetTournamentScore` 0x6f1e5b40（(Hplayer;)I）：player 解析门→
//!   FUN_6f24d5e0 核＝FUN_6f661060(visitor,&out,0x18,byte[player+0x30]槽,6,0x1f)
//!   走查累加返和（walker=SEH 通用对象枚举查询，e0250 沿留⑳——产品=owner==slot
//!   ∧非 removed 行遍历）；
//! - visitor 体级（raw 伪码全文）：`[unit+0x5c]&0x40000000` 跳过门**括全累加体**
//!   →贡献=`FUN_6f66a020()`+`FUN_6f671380()`+`max(0,[[unit+0x1f0]+0x8c])`
//!   （英雄段门=race 字节 `[+0x33]∈'A'..'Z'`∧`[+0x1f0]≠0`——产品承载=`rec.hero`
//!   （E-0308 'AHer' CAbilityHero 记录指针）＋`HeroState.xp`（[+0x8c]）＋
//!   `is_hero_unit_id` 同谓词 race 门）；
//! - 双 stat `FUN_6f66a020`/`FUN_6f671380` 两体未入档＝依赖接口显式输入域
//!   （`tournament_unit_stat_register` 注入；缺行=0 贡献）。
//!
//! 边界注记：负英雄分钳 0（max(0,·)）按伪码转录，负 xp 状态经 JASS 桥不可达
//! （SetHeroXP 负 diff≤0 no-op、AddHeroXP raw≤0 早退）＝行为面按可达态验收；
//! 走查序引擎未钉（和可交换）＝产品 BTreeMap 句柄序（确定性）。

use std::path::Path;

use war3::jass::{slot_kind, NATIVE_TABLE};
use war3::script_runtime::stream_vm::{NativeBridge, Slot};
use war3::script_runtime::tick_exec::TickExecCore;

fn repo_root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn sl_i(v: i32) -> Slot {
    Slot {
        kind: slot_kind::INTEGER,
        value: v,
    }
}

fn sl_r(v: f32) -> Slot {
    Slot {
        kind: slot_kind::REAL,
        value: v.to_bits() as i32,
    }
}

fn call_ok(core: &mut TickExecCore, name: &str, args: &[Slot]) -> Slot {
    core.try_call(name, args)
        .unwrap_or_else(|e| panic!("native {name} 应成功，实际错误：{e:?}"))
}

fn player(core: &mut TickExecCore, slot: i32) -> i32 {
    call_ok(core, "Player", &[sl_i(slot)]).value
}

fn create_unit(core: &mut TickExecCore, owner: i32, fourcc: i32, x: f32) -> i32 {
    call_ok(
        core,
        "CreateUnit",
        &[sl_i(owner), sl_i(fourcc), sl_r(x), sl_r(0.0), sl_r(0.0)],
    )
    .value
}

/// 证据锚：NATIVE_TABLE 形状＋jgap §Q7 [锚行]＋e0278e raw visitor 伪码关键行
/// 全在（机械解析，不重取）。
#[test]
fn e0278q7_evidence_anchors() {
    let entry = NATIVE_TABLE
        .iter()
        .find(|e| e.name == "GetTournamentScore")
        .expect("GetTournamentScore 应在 NATIVE_TABLE");
    assert_eq!(entry.fn_va, 0x6f1e_5b40, "GetTournamentScore fn_va 漂移");
    assert_eq!(entry.sig, "(Hplayer;)I", "单 player 参整返回签名");

    let q7 = std::fs::read_to_string(repo_root().join("evidence/summaries/jgap-ev-static.txt"))
        .expect("jgap static 摘要在库");
    for anchor in [
        "-- Q7 锦标赛分走查 visitor FUN_6f24d610——查库已闭，不重取 --",
        "[unit+0x5c]&0x40000000 跳过门→累加",
        "FUN_6f66a020()+FUN_6f671380()+max(0,[[unit+0x1f0]+0x8c])",
        "GetTournamentScore=Σ 玩家单位分",
    ] {
        assert!(q7.contains(anchor), "jgap §Q7 锚缺失：{anchor}");
    }

    let raw =
        std::fs::read_to_string(repo_root().join("evidence/summaries/e0278e-parity-gaps.txt"))
            .expect("e0278e raw 摘要在库");
    for anchor in [
        "### Score visitor 0x6f24d610 [procedure_pseudo_code]",
        "if ((*(uint *)(in_ECX + 0x5c) & 0x40000000) == 0) {",
        "iVar1 = FUN_6f66a020();",
        "iVar2 = FUN_6f671380();",
        "if (((*(byte *)(in_ECX + 0x33) - 0x41 < 0x1a) && ((*(uint *)(in_ECX + 0x5c) & 0x40000000) == 0))",
        "iVar4 = *(int *)(*(int *)(in_ECX + 0x1f0) + 0x8c);",
        "*in_EDX = *in_EDX + iVar3 + iVar2 + iVar1;",
    ] {
        assert!(raw.contains(anchor), "e0278e visitor 伪码锚缺失：{anchor}");
    }
}

/// T1 和基形＋T4 缺行 0 贡献＋T7 多单位可交换和：slot1 三单位——非英雄
/// 'hfoo' 注入 (3,5)、'hfoo' 缺行（0 贡献）、英雄 'Hpal' SetHeroXP(120) 缺行
/// stat——Σ=3+5+120=128。GetHeroXP 回读自检（注入通道有效性）。
#[test]
fn tournament_score_sum_visitor_formula() {
    let mut core = TickExecCore::new();
    let p1 = player(&mut core, 1);
    const HFOO: i32 = 0x6866_6f6f; // 'hfoo'
    const HPAL: i32 = 0x4870_616c; // 'Hpal'

    let ua = create_unit(&mut core, p1, HFOO, 1.0);
    let _ub = create_unit(&mut core, p1, HFOO, 2.0); // 缺行=0 贡献参与者。
    let hero = create_unit(&mut core, p1, HPAL, 3.0);

    // 双 stat 显式注入（FUN_6f66a020/6f671380 依赖接口面）；hero 缺行=0。
    core.tournament_unit_stat_register(ua, 3, 5);

    // SetHeroXP（E-0308 H 桥通道——jass 直加形）→ [rec+0x8c]=120；回读自检。
    call_ok(&mut core, "SetHeroXP", &[sl_i(hero), sl_i(120), sl_i(0)]);
    assert_eq!(
        call_ok(&mut core, "GetHeroXP", &[sl_i(hero)]).value,
        120,
        "SetHeroXP 注入通道自检"
    );

    let score = call_ok(&mut core, "GetTournamentScore", &[sl_i(p1)]).value;
    assert_eq!(score, 128, "Σ=3+5+120（缺行=0 贡献；hero.xp=[+0x8c] 读）");

    // T4 边界：hero.xp=0（CreateUnit 缺省）→ max(0,0)=0——贡献只来自 stat。
    let mut core2 = TickExecCore::new();
    let p = player(&mut core2, 0);
    let h0 = create_unit(&mut core2, p, HPAL, 1.0);
    core2.tournament_unit_stat_register(h0, 7, 0);
    assert_eq!(
        call_ok(&mut core2, "GetTournamentScore", &[sl_i(p)]).value,
        7,
        "hero.xp=0 边界（max 下界）＋非英雄缺行=0"
    );
}

/// T3 幻象位跳过门括全累加体＋T5 player 门＋T6 owner/removed 过滤：
/// - 幻象单位（flags_5c|=0x40000000）双 stat 与英雄分**全不计**（raw 伪码
///   skip 门括号层级＝整个累加体在其内）；
/// - null player/域外句柄 → 0（解析失败返 0 同形）；
/// - owner≠slot 不计入；RemoveUnit 后 removed 行不计入。
#[test]
fn tournament_score_gates_and_filters() {
    let mut core = TickExecCore::new();
    let p1 = player(&mut core, 1);
    let p2 = player(&mut core, 2);
    const HFOO: i32 = 0x6866_6f6f;
    const HPAL: i32 = 0x4870_616c;

    // T6 owner 过滤：p1 两单位、p2 一单位。
    let ua = create_unit(&mut core, p1, HFOO, 1.0);
    let ub = create_unit(&mut core, p1, HFOO, 2.0);
    let foreign = create_unit(&mut core, p2, HFOO, 3.0);
    core.tournament_unit_stat_register(ua, 10, 0);
    core.tournament_unit_stat_register(ub, 0, 20);
    core.tournament_unit_stat_register(foreign, 500, 500);
    assert_eq!(
        call_ok(&mut core, "GetTournamentScore", &[sl_i(p1)]).value,
        30,
        "owner 过滤（p2 的 1000 不入 p1）"
    );
    assert_eq!(
        call_ok(&mut core, "GetTournamentScore", &[sl_i(p2)]).value,
        1000,
        "p2 自身视角"
    );

    // T3 幻象位：ua 整体跳过（双 stat 括全）→ p1 Σ=20。
    core.set_unit_flags_5c(ua, 0x4000_0000);
    assert_eq!(
        call_ok(&mut core, "GetTournamentScore", &[sl_i(p1)]).value,
        20,
        "幻象位跳过门括全累加体（stat 同不计）"
    );

    // T6 removed：RemoveUnit(ub) → p1 Σ=0（引擎移除写方⑨沿留＝产品 removed 旗口径）。
    call_ok(&mut core, "RemoveUnit", &[sl_i(ub)]);
    assert_eq!(
        call_ok(&mut core, "GetTournamentScore", &[sl_i(p1)]).value,
        0,
        "removed 行不入走查"
    );

    // T3 英雄段同面：p2 英雄幻象位 → 英雄分不计。
    let hero2 = create_unit(&mut core, p2, HPAL, 4.0);
    call_ok(&mut core, "SetHeroXP", &[sl_i(hero2), sl_i(90), sl_i(0)]);
    assert_eq!(
        call_ok(&mut core, "GetTournamentScore", &[sl_i(p2)]).value,
        1000 + 90,
        "p2＝foreign stat＋英雄分 90"
    );
    core.set_unit_flags_5c(hero2, 0x4000_0000);
    assert_eq!(
        call_ok(&mut core, "GetTournamentScore", &[sl_i(p2)]).value,
        1000,
        "幻象英雄分同被跳过门括含"
    );

    // T5 player 门：null → 0；域外句柄 → 0。
    assert_eq!(
        call_ok(&mut core, "GetTournamentScore", &[sl_i(0)]).value,
        0,
        "null player→0"
    );
    assert_eq!(
        call_ok(&mut core, "GetTournamentScore", &[sl_i(0x1234)]).value,
        0,
        "域外句柄→0（解析失败返 0 同形）"
    );

    // 空走查域：p1 Σ=0（无单位）。
    assert_eq!(
        call_ok(&mut core, "GetTournamentScore", &[sl_i(p1)]).value,
        0,
        "空域→0（Σ 初值）"
    );
}
