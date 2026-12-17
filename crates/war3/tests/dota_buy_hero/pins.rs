//! 「购买英雄」脚本侧钉值（DOTA-BUY-W，2026-12-17）：DotA v6.83d 出售处理体、登记
//! 块、登记站归属与全局初值的逐行对拍，以及 E-0323 OPENING-A 摘要里酒馆 `n008` 的
//! Sellunits 清单。纯脚本／摘要对拍，不起会话。
//!
//! 行号、函数体与证据出处以根套件 `tests/dota_buy_hero_e0328.rs` 模块头为准（脚本
//! 原文＝原版文件解析数据）。

use std::collections::BTreeMap;

use super::harness::{cc, fourcc};

/// E-0323 摘要路径（`evidence/summaries/e0323-opening-camera-a.txt`）。
pub const OPENING_A_SUMMARY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../evidence/summaries/e0323-opening-camera-a.txt"
);
/// 摘要 `NEUTRAL n008` 行钉的 Sellunits 清单（12 项，原序）。
pub const N008_SELLUNITS: [&str; 12] = [
    "Hmbr", "Hjai", "H004", "Hblm", "N00B", "N0EG", "H00A", "Emoo", "Emns", "H00S", "N01A", "E02J",
];

/// 函数体行（去首尾空白；先例 `dota_tavern_select_e0328`）。
pub fn body<'a>(funcs: &'a BTreeMap<String, Vec<String>>, name: &str) -> Vec<&'a str> {
    funcs
        .get(name)
        .unwrap_or_else(|| panic!("脚本应有函数 {name}"))
        .iter()
        .map(String::as_str)
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect()
}

/// 逐行所属函数名（行扫；函数体外＝None）——登记站归属对拍用。
pub fn function_owners(script: &str) -> Vec<Option<&str>> {
    let mut owners = Vec::new();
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

/// 第 n 行的（原文，所属函数名）；函数体外记 `<函数体外>`。
pub fn line_at<'a>(lines: &[&'a str], owners: &[Option<&'a str>], n: usize) -> (&'a str, &'a str) {
    (
        lines[n - 1],
        match owners[n - 1] {
            Some(owner) => owner,
            None => "<函数体外>",
        },
    )
}

/// 脚本对拍：出售处理体、登记块、登记站归属与全局初值。
pub fn check_script(script: &str) {
    let funcs = crate::common::jass_corpus::jass_functions(script);
    let lines: Vec<&str> = script.lines().collect();
    let owners = function_owners(script);

    // ① 条件与动作（E-0328 第三刀已钉，此处复核后接续）。
    assert_eq!(
        body(&funcs, "U11"),
        ["return IsUnitType(GetSoldUnit(),UNIT_TYPE_HERO)==true"],
        "U11 条件：售出单位是英雄"
    );
    assert_eq!(
        body(&funcs, "UO1"),
        [
            "local unit SFI=GetSoldUnit()",
            "local player T4I=GetOwningPlayer(SFI)",
            "call TFI(T4I)",
        ],
        "UO1 动作"
    );

    // ② TFI：TK 为真时对 DC0[DE0..DF0]、DC0[DG0..DH0] 逐项置科技上限 0。
    assert_eq!(
        body(&funcs, "TFI"),
        [
            "local integer TGI=DE0",
            "local integer THI=DF0",
            "if TK then",
            "loop",
            "exitwhen TGI>THI",
            "call SetPlayerTechMaxAllowed(T4I,DC0[TGI],0)",
            "set TGI=TGI+1",
            "endloop",
            "set TGI=DG0",
            "set THI=DH0",
            "loop",
            "exitwhen TGI>THI",
            "call SetPlayerTechMaxAllowed(T4I,DC0[TGI],0)",
            "set TGI=TGI+1",
            "endloop",
            "endif",
        ],
        "TFI 全体"
    );

    // ③ ENO：按点值阈分 EMO／D7O，恒返假。
    let eno = body(&funcs, "ENO");
    assert_eq!(eno[0], "if SS==false then", "ENO 外门");
    assert_eq!(
        eno[1], "if GetUnitPointValue(GetSoldUnit())>=200 then",
        "ENO 点值阈"
    );
    assert_eq!(eno[2], "call EMO()", "ENO 过阈支");
    let d7o_at = eno
        .iter()
        .position(|l| *l == "call D7O()")
        .expect("ENO 应有 D7O 支");
    assert_eq!(eno[d7o_at - 1], "else", "D7O 在 else 支");
    assert_eq!(*eno.last().expect("ENO 尾"), "return false", "ENO 恒返假");

    // ④ EMO 尾段：加 Aloc、隐藏、限时生命 2 秒。
    let emo = body(&funcs, "EMO");
    assert_eq!(
        &emo[emo.len() - 5..emo.len() - 2],
        &[
            "call UnitAddAbility(u,1097625443)",
            "call ShowUnit(u,false)",
            "call UnitApplyTimedLife(u,1112820806,2)",
        ][..],
        "EMO 尾段"
    );
    assert_eq!(cc(1097625443), "Aloc", "EMO 加的能力");
    assert_eq!(cc(1112820806), "BTLF", "EMO 限时生命 buff");

    // ⑤ D7O：首分支与四个各以 KillUnit 收尾的类型分支。
    let d7o = body(&funcs, "D7O");
    assert_eq!(
        d7o[0], "if GetUnitTypeId(GetSoldUnit())==1747990581 then",
        "D7O 首分支"
    );
    assert_eq!(
        d7o.iter()
            .filter(|l| **l == "call KillUnit(GetSoldUnit())")
            .count(),
        4,
        "D7O 四分支各一次 KillUnit"
    );

    // ⑥ 全局初值：TK 真（两段循环都跑）、SS 假（ENO 外门开）。
    for (n, want) in [(704usize, "boolean TK=true"), (793, "boolean SS=false")] {
        let (line, owner) = line_at(&lines, &owners, n);
        assert_eq!(line.trim(), want, "L{n} 全局初值");
        assert_eq!(owner, "<函数体外>", "L{n} 是全局声明");
    }
    assert_eq!(
        lines
            .iter()
            .filter(|l| l.trim().starts_with("set SS="))
            .count(),
        0,
        "SS 无写站"
    );
    let tk_writes: Vec<(&str, &str)> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| l.trim().starts_with("set TK="))
        .map(|(i, _)| line_at(&lines, &owners, i + 1))
        .map(|(l, o)| (o, l.trim()))
        .collect();
    assert_eq!(tk_writes, [("B02", "set TK=false")], "TK 唯一写站在 B02");

    // ⑦ 科技表边界（ZE1）与 DC0 填充行数。
    for (n, want) in [
        (8509usize, "set DE0=1"),
        (9240, "set DF0=59"),
        (9242, "set DG0=60"),
        (9906, "set DH0=112"),
    ] {
        let (line, owner) = line_at(&lines, &owners, n);
        assert_eq!(line.trim(), want, "L{n} 科技表边界");
        assert_eq!(owner, "ZE1", "L{n} 在 ZE1 体内");
    }
    assert_eq!(
        lines
            .iter()
            .filter(|l| l.trim().starts_with("set DC0["))
            .count(),
        112,
        "DC0 填充行数＝DF0−DE0+1＋DH0−DG0+1"
    );

    // ⑧ EV0 的使能／禁用站都在模式函数内。
    for (n, owner, want) in [
        (34036usize, "YE2", "call EnableTrigger(EV0)"),
        (35888, "KW2", "call EnableTrigger(EV0)"),
        (37972, "M72", "call EnableTrigger(EV0)"),
        (34930, "WU2", "call DisableTrigger(EV0)"),
        (38012, "MB2", "call DisableTrigger(EV0)"),
    ] {
        let (line, got) = line_at(&lines, &owners, n);
        assert_eq!(line.trim(), want, "L{n} EV0 使能站");
        assert_eq!(got, owner, "L{n} 所属函数");
    }

    // ⑨ YB2／KV2／L72（移除售卖方并 CreateUnit 的出售处理）只登记在模式函数内。
    for (n, owner, want) in [
        (
            34034usize,
            "YE2",
            "call TriggerAddCondition(t,Condition(function YB2))",
        ),
        (
            35886,
            "KW2",
            "call TriggerAddCondition(t,Condition(function KV2))",
        ),
        (
            36432,
            "XH2",
            "call TriggerAddCondition(U60,Condition(function L72))",
        ),
    ] {
        let (line, got) = line_at(&lines, &owners, n);
        assert_eq!(line.trim(), want, "L{n} 模式出售处理登记站");
        assert_eq!(got, owner, "L{n} 所属函数");
    }

    // ⑩ main：DN（区域进入英雄登记）与三处出售登记块。
    let main_head = lines
        .iter()
        .position(|l| l.starts_with("function main takes"))
        .expect("main");
    let main_tail = main_head
        + lines[main_head..]
            .iter()
            .position(|l| *l == "endfunction")
            .expect("main endfunction");
    let main_body = &lines[main_head + 1..main_tail];
    let sell_lines: Vec<usize> = main_body
        .iter()
        .enumerate()
        .filter(|(_, l)| l.trim() == "call UMI(t,EVENT_PLAYER_UNIT_SELL)")
        .map(|(i, _)| main_head + 2 + i)
        .collect();
    assert_eq!(sell_lines, [93462, 93478, 97119], "main 内出售登记行号");
    let block = |from: usize, to: usize| -> Vec<String> {
        (from..=to)
            .map(|n| lines[n - 1].trim().to_string())
            .collect()
    };
    assert_eq!(
        block(93453, 93465),
        [
            "set t=CreateTrigger()",
            "call UMI(t,EVENT_PLAYER_HERO_REVIVE_FINISH)",
            "call TriggerAddAction(t,function WD1)",
            "set t=CreateTrigger()",
            "call TriggerRegisterEnterRectSimple(t,bj_mapInitialPlayableArea)",
            "call TriggerAddCondition(t,Condition(function QX1))",
            "call TriggerAddAction(t,function QP1)",
            "set DN=t",
            "set t=CreateTrigger()",
            "call UMI(t,EVENT_PLAYER_UNIT_SELL)",
            "call TriggerAddAction(t,function UO1)",
            "call TriggerAddCondition(t,Condition(function U11))",
            "set EV0=t",
        ],
        "main L93453–93465：DN 与 EV0"
    );
    assert_eq!(
        block(93476, 93479),
        [
            "set t=CreateTrigger()",
            "call TriggerRegisterTimerEvent(t,0.5,true)",
            "call UMI(t,EVENT_PLAYER_UNIT_SELL)",
            "call TriggerAddCondition(t,Condition(function UD1))",
        ],
        "main L93476–93479"
    );
    assert_eq!(
        block(97118, 97121),
        [
            "set t=CreateTrigger()",
            "call UMI(t,EVENT_PLAYER_UNIT_SELL)",
            "call TriggerAddCondition(t,Condition(function ENO))",
            "set t=null",
        ],
        "main L97118–97121"
    );
    assert!(
        main_body.iter().all(|l| {
            let t = l.trim();
            !t.starts_with("call DisableTrigger(EV0)") && !t.starts_with("call DisableTrigger(DN)")
        }),
        "main 不禁用 EV0／DN"
    );

    // ⑪ DN 的条件与动作：新英雄的清选、加选、镜头、K1 登记、移位。
    assert_eq!(
        body(&funcs, "QX1"),
        [
            "return IsUnitType(GetTriggerUnit(),UNIT_TYPE_HERO)==true and \
             IsUnitIllusion(GetTriggerUnit())==false and \
             HaveSavedBoolean(LY,GetHandleId(GetTriggerUnit()),85)==false and QW1(GetTriggerUnit())",
        ],
        "QX1 条件"
    );
    for (n, want) in [
        (11698usize, "call ClearSelectionForPlayer(T4I)"),
        (11700, "call SelectUnitAddForPlayer(PKI,T4I)"),
        (11705, "set K1[GetPlayerId(T4I)]=PKI"),
    ] {
        let (line, owner) = line_at(&lines, &owners, n);
        assert_eq!(line.trim(), want, "L{n} 英雄登记");
        assert_eq!(owner, "QP1", "L{n} 在 QP1 体内");
    }
    let (gate, _) = line_at(&lines, &owners, 11693);
    assert_eq!(gate.trim(), "if(not B3 or G3)then", "清选加选的门");

    // ⑫ 出售处理体内无选择与界面调用（E-0328 §⑤ 状态矩阵同结论）。
    for name in [
        "UO1", "TFI", "ENO", "EMO", "D7O", "EHO", "EDO", "EK1", "EZO", "PZI",
    ] {
        for line in body(&funcs, name) {
            assert!(
                !line.contains("Select")
                    && !line.contains("PanCamera")
                    && !line.contains("EnableUser")
                    && !line.contains("ShowInterface"),
                "{name} 体内不应有选择／界面调用：{line}"
            );
        }
    }

    eprintln!(
        "SCRIPT eno_lines={} emo_lines={} d7o_lines={} main_sell_lines={sell_lines:?}",
        eno.len(),
        emo.len(),
        d7o.len()
    );
}

/// 摘要 `NEUTRAL n008` 行的 Sellunits 清单（证据表→钉值逐项对拍）。
pub fn summary_sellunits() -> Vec<String> {
    let text = std::fs::read_to_string(OPENING_A_SUMMARY).expect("读 E-0323 OPENING-A 摘要");
    let line = text
        .lines()
        .find(|l| l.starts_with("NEUTRAL n008 "))
        .expect("摘要应有 NEUTRAL n008 行");
    assert!(
        line.contains("name=Name=\"Intelligence (Sentinel - 1)\""),
        "n008 行名称：{line}"
    );
    let items: Vec<String> = line
        .split("sellunits=Sellunits=")
        .nth(1)
        .expect("n008 行应有 Sellunits 清单")
        .trim_end()
        .split(',')
        .map(str::to_string)
        .collect();
    assert_eq!(
        items,
        N008_SELLUNITS.map(str::to_string),
        "n008 Sellunits 清单＝钉值"
    );
    eprintln!("SUMMARY n008 sellunits={items:?}");
    items
}

/// n008 首个售出类型的 fourCC（摘要清单机械推出，不手抄）。
pub fn first_sold_type() -> i32 {
    let name = &summary_sellunits()[0];
    fourcc(name.as_bytes().try_into().expect("fourCC 四字节"))
}
