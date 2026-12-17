//! 「击杀与死亡结算」脚本侧钉值（DOTA-KILLSETTLE-W，2026-12-17）：DotA v6.83d
//! 死亡结算链的 GetKillingUnit/IsUnitType DEAD 脚本消费面逐行对拍＋脚本侧总量
//! （`common::jass_corpus` 机械解析）。纯脚本对拍，不起会话。
//!
//! 行号、块归属与证据出处以根套件 `tests/dota_killsettle_e0318.rs` 模块头为准。

/// `GetKillingUnit` 全脚本调用站数（jass_corpus 全函数体机械计数，2026-12-17
/// 语料钉值）。
pub const SCRIPT_GET_KILLING_UNIT_SITES: usize = 198;
/// 使用 `GetKillingUnit` 的脚本函数数（46 个——击杀归因消费面广度）。
pub const SCRIPT_KILLING_UNIT_FUNCTIONS: usize = 46;
/// 逐行所属函数名表（先例 `dota_firstattack/harness::function_owners` 同形）。
pub fn function_owners(script: &str) -> Vec<Option<&str>> {
    let mut owners: Vec<Option<&str>> = Vec::new();
    let mut current: Option<&str> = None;
    for raw in script.lines() {
        let t = raw.trim_start();
        if let Some(rest) = t.strip_prefix("function ") {
            let name = rest.split_whitespace().next().unwrap_or("");
            if !name.is_empty() {
                current = Some(name);
            }
        }
        owners.push(current);
        if t.starts_with("endfunction") {
            current = None;
        }
    }
    owners
}

/// 1-based 行号取行（行文本＋所属函数名）。
pub fn line_at<'a>(lines: &[&'a str], owners: &[Option<&'a str>], n: usize) -> (&'a str, &'a str) {
    (
        lines[n - 1],
        match owners[n - 1] {
            Some(owner) => owner,
            None => "main",
        },
    )
}

pub fn check_script(script: &str, killing_unit_sites: usize, killing_unit_fns: usize) {
    // ① 脚本侧总量（机械解析，钉值）。
    assert_eq!(
        killing_unit_sites, SCRIPT_GET_KILLING_UNIT_SITES,
        "GetKillingUnit 全脚本调用站数（jass_corpus 机械计数）"
    );
    assert_eq!(
        killing_unit_fns, SCRIPT_KILLING_UNIT_FUNCTIONS,
        "使用 GetKillingUnit 的脚本函数数"
    );

    let lines: Vec<&str> = script.lines().collect();
    let owners = function_owners(script);

    // ② IC1 死亡闸（L4483–4485）：IsUnitType DEAD 的脚本消费面——出兵前奏
    //    SXO→IC1（lane 套件验收位）与其他 IC1 调用站的共用判据。
    for (n, text, owner) in [
        (4483, "function IC1 takes unit u returns boolean", "IC1"),
        (
            4484,
            "return GetUnitTypeId(u)<1 or IsUnitType(u,UNIT_TYPE_DEAD)==true",
            "IC1",
        ),
        (4485, "endfunction", "IC1"),
    ] {
        let (line, got) = line_at(&lines, &owners, n);
        assert_eq!(line.trim(), text, "L{n} IC1 死亡闸");
        assert_eq!(got, owner, "L{n} 所属函数");
    }

    // ③ UP1 击杀计分臂（L12565）：`C[pid(killer)]+1`——死亡处理器对
    //    GetKillingUnit 的计分消费（DG 触发器动作；`DO=Player(12)` 分支）。
    {
        let (line, got) = line_at(&lines, &owners, 12565);
        assert_eq!(
            line.trim(),
            "set C[GetPlayerId(GetOwningPlayer(GetKillingUnit()))]=C[GetPlayerId(GetOwningPlayer(GetKillingUnit()))]+1",
            "L12565 UP1 击杀计分臂"
        );
        assert_eq!(got, "UP1", "L12565 所属函数");
    }

    // ④ OPO 英雄击杀结算头（L13231–13233）：GetDyingUnit/GetKillingUnit/
    //    GetOwningPlayer(killer) 三读入——结算链（赏金/资源/播报）的归因源。
    for (n, text) in [
        (13231, "local unit AD1=GetDyingUnit()"),
        (13232, "local unit UX1=GetKillingUnit()"),
        (13233, "local player AB1=GetOwningPlayer(UX1)"),
    ] {
        let (line, got) = line_at(&lines, &owners, n);
        assert_eq!(line.trim(), text, "L{n} OPO 结算读入");
        assert_eq!(got, "OPO", "L{n} 所属函数");
    }

    // ⑤ DG 死亡触发器装配块（L93496–93500）：三玩家死亡事件注册（BO[0]/CO[0]/
    //    DO）＋动作挂 UP1——击杀计分消费面的注册链。
    for (n, text, owner) in [
        (93496, "set DG=CreateTrigger()", "main"),
        (
            93497,
            "call TriggerRegisterPlayerUnitEvent(DG,BO[0],EVENT_PLAYER_UNIT_DEATH,Condition(function ULI))",
            "main",
        ),
        (
            93498,
            "call TriggerRegisterPlayerUnitEvent(DG,CO[0],EVENT_PLAYER_UNIT_DEATH,Condition(function ULI))",
            "main",
        ),
        (
            93499,
            "call TriggerRegisterPlayerUnitEvent(DG,DO,EVENT_PLAYER_UNIT_DEATH,Condition(function ULI))",
            "main",
        ),
        (93500, "call TriggerAddAction(DG,function UP1)", "main"),
    ] {
        let (line, got) = line_at(&lines, &owners, n);
        assert_eq!(line.trim(), text, "L{n} DG 装配块");
        assert_eq!(got, owner, "L{n} 所属函数");
    }
}
