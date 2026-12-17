//! 「三路出兵与防御塔」脚本侧钉值（DOTA-LANE-W，2026-12-17）：DotA v6.83d
//! `scripts\war3map.j` 的出兵触发器（`SPO`/`ZG`）、路线模型（锚点单位/`O2` 点
//! 数组/区域进入与近距触发器）、防御塔与兵营创建块（`HB1`/`HC1` 近卫与天灾
//! 两侧＋`main` 内联副本）、死亡计分与兵营旗处理器（`AJ2`/`T0O`/`T4O`）逐行
//! 对拍。纯脚本对拍，不起会话。
//!
//! 行号、块归属与证据出处以根套件 `tests/dota_lane_spawn_e0328.rs` 模块头为准。
//! 行号基点＝本仓语料的 `scripts\war3map.j` 原文（3,169,637 字节，E-0212 语料
//! 事实）；两条 init 副本（`HB1`/`HC1` 链与 `main` 内联）行文相同，按各自行号
//! 分别钉值。

use super::{function_owners, line_at};

/// 单块钉值断言：`start` 起，逐行等于 `want`（行文本， 所属函数名）。
fn pin(lines: &[&str], owners: &[Option<&str>], start: usize, want: &[(&str, &str)], tag: &str) {
    for (i, (text, owner)) in want.iter().enumerate() {
        let n = start + i;
        let (line, got) = line_at(lines, owners, n);
        assert_eq!(line.trim(), *text, "{tag} L{n}");
        assert_eq!(got, *owner, "{tag} L{n} 所属函数");
    }
}

pub fn check_script(script: &str) {
    let lines: Vec<&str> = script.lines().collect();
    let owners = function_owners(script);

    // ① 出兵动作 `SPO`：每 7 次执行一次攻城兵（exec count 模 7）＋早退旗 `R70`。
    pin(
        &lines,
        &owners,
        23226,
        &[
            ("function SPO takes nothing returns nothing", "SPO"),
            (
                "local boolean SQO=ModuloInteger(GetTriggerExecCount(ZG),7)==0",
                "SPO",
            ),
            ("if R70 then", "SPO"),
            ("return", "SPO"),
            ("endif", "SPO"),
            ("call SXO(false)", "SPO"),
        ],
        "SPO 头",
    );

    // ② `SPO` 天灾近战一组（`CO[0]`=Player(6)，点位 `RI`=`GetRectCenter(N3)`；
    // `HI`=近卫一号位近战兵营旗——true 时天灾兵用 1969711215，false 用
    // 1966092337；分支语义方向不命名，按行面钉值）。
    pin(
        &lines,
        &owners,
        23259,
        &[
            ("if O2I==false and O7I==false then", "SPO"),
            ("if(HI)then", "SPO"),
            (
                "call CreateNUnitsAtLoc(NI,1969711215,CO[0],RI,bj_UNIT_FACING)",
                "SPO",
            ),
            ("else", "SPO"),
            (
                "call CreateNUnitsAtLoc(NI,1966092337,CO[0],RI,bj_UNIT_FACING)",
                "SPO",
            ),
            ("endif", "SPO"),
            ("call SZO(bj_lastCreatedGroup)", "SPO"),
            ("call SSO(bj_lastCreatedGroup,2)", "SPO"),
            ("endif", "SPO"),
        ],
        "SPO 近战 RI 组",
    );

    // ③ `SPO` 天灾远程 `UI` 组（`GI` 旗；`SVO`＝前 7 分钟增速 buff 组处理）。
    pin(
        &lines,
        &owners,
        23302,
        &[
            ("if O2I==false and O4I==false then", "SPO"),
            ("if(GI)then", "SPO"),
            (
                "call CreateNUnitsAtLoc(SI,1970169187,CO[0],UI,bj_UNIT_FACING)",
                "SPO",
            ),
            ("else", "SPO"),
            (
                "call CreateNUnitsAtLoc(SI,1966092338,CO[0],UI,bj_UNIT_FACING)",
                "SPO",
            ),
            ("endif", "SPO"),
            ("call SVO(bj_lastCreatedGroup)", "SPO"),
            ("call SSO(bj_lastCreatedGroup,4)", "SPO"),
            ("endif", "SPO"),
        ],
        "SPO 远程 UI 组",
    );

    // ④ `SPO` 近卫攻城 `E1` 组（`SQO`＝exec count 模 7；`WI` 旗）。
    pin(
        &lines,
        &owners,
        23389,
        &[
            ("if SQO==true then", "SPO"),
            ("if O2I==false and O7I==false then", "SPO"),
            ("if(WI)then", "SPO"),
            (
                "call CreateNUnitsAtLoc(SI,1700946284,BO[0],E1,bj_UNIT_FACING)",
                "SPO",
            ),
            ("else", "SPO"),
            (
                "call CreateNUnitsAtLoc(SI,1697657398,BO[0],E1,bj_UNIT_FACING)",
                "SPO",
            ),
            ("endif", "SPO"),
            ("call SSO(bj_lastCreatedGroup,2)", "SPO"),
            ("endif", "SPO"),
        ],
        "SPO 攻城 E1 组",
    );

    // ⑤ 十二条兵线生成矩形字面（main；中心=两端坐标算术中点，世界态位置断言的
    // 脚本依据）。
    pin(
        &lines,
        &owners,
        91613,
        &[
            ("set L3=Rect(6176.0,3136.0,6400.0,3392.0)", "main"),
            ("set M3=Rect(3616.0,3584.0,3872.0,3872.0)", "main"),
            ("set N3=Rect(2304.0,5280.0,2752.0,5728.0)", "main"),
            ("set S3=Rect(6176.0,5952.0,6624.0,6240.0)", "main"),
            ("set T3=Rect(-4224.0,-6848.0,-3968.0,-6592.0)", "main"),
            ("set R3=Rect(-6304.0,-4384.0,-6080.0,-4224.0)", "main"),
            ("set P3=Rect(-4928.0,-5760.0,-4736.0,-5536.0)", "main"),
            ("set Q3=Rect(6048.0,3424.0,6304.0,3776.0)", "main"),
            ("set U3=Rect(4128.0,3776.0,4352.0,4032.0)", "main"),
            ("set I4=Rect(2752.0,5408.0,3040.0,5632.0)", "main"),
            ("set O4=Rect(-7040.0,-6912.0,-6688.0,-6656.0)", "main"),
            ("set A4=Rect(-3648.0,-6880.0,-3424.0,-6688.0)", "main"),
            ("set B4=Rect(-6336.0,-4224.0,-5984.0,-3904.0)", "main"),
            ("set C4=Rect(-4896.0,-5504.0,-4608.0,-5184.0)", "main"),
        ],
        "兵线矩形字面",
    );

    // ⑥ 兵线点位＝矩形中心（`HA1`；与 ⑤ 配对）。
    pin(
        &lines,
        &owners,
        7467,
        &[
            ("set TI=GetRectCenter(M3)", "HA1"),
            ("set RI=GetRectCenter(N3)", "HA1"),
            ("set PI=GetRectCenter(L3)", "HA1"),
            ("set QI=GetRectCenter(U3)", "HA1"),
            ("set I1=GetRectCenter(I4)", "HA1"),
            ("set UI=GetRectCenter(Q3)", "HA1"),
            ("set O1=GetRectCenter(C4)", "HA1"),
            ("set B1=GetRectCenter(B4)", "HA1"),
            ("set A1=GetRectCenter(A4)", "HA1"),
            ("set C1=GetRectCenter(P3)", "HA1"),
            ("set E1=GetRectCenter(R3)", "HA1"),
            ("set D1=GetRectCenter(T3)", "HA1"),
        ],
        "兵线点位",
    );

    // ⑦ 路线锚点单位（main 内联：五个 fourCC 单位带字面坐标——`II`/`U0` 等
    // 路线点=`GetUnitLoc` 自这些单位）。
    pin(
        &lines,
        &owners,
        91991,
        &[
            (
                "set BZ=CreateUnit(p,1697656900,-6005.1,5458.6,212.150)",
                "main",
            ),
            (
                "set ZZ=CreateUnit(p,1697656898,-561.7,-651.7,325.600)",
                "main",
            ),
            (
                "set DZ=CreateUnit(p,1697656897,5901.5,-6198.9,64.000)",
                "main",
            ),
            (
                "set CZ=CreateUnit(p,1697656888,-5467.9,-5891.1,307.304)",
                "main",
            ),
            (
                "set OZ=CreateUnit(p,1697656881,4901.8,4536.6,212.110)",
                "main",
            ),
        ],
        "路线锚点单位",
    );

    // ⑧ 路线点数组 `O2[1..5]`（`HA1`）。
    pin(
        &lines,
        &owners,
        7462,
        &[
            ("set O2[1]=II", "HA1"),
            ("set O2[2]=CI", "HA1"),
            ("set O2[3]=BI", "HA1"),
            ("set O2[4]=DI", "HA1"),
            ("set O2[5]=U0", "HA1"),
        ],
        "O2 路线点数组",
    );

    // ⑨ 到基指令条件 `NUO`：进入锚点近距（300）后按队伍向敌基地单位下发
    // "attack" 点指令（近卫=`U0`，天灾=`II`）。
    pin(
        &lines,
        &owners,
        22994,
        &[
            ("function NUO takes nothing returns boolean", "NUO"),
            ("if GetOwningPlayer(GetTriggerUnit())==BO[0]then", "NUO"),
            (
                "call IssuePointOrderLoc(GetTriggerUnit(),\"attack\",U0)",
                "NUO",
            ),
            ("elseif GetOwningPlayer(GetTriggerUnit())==CO[0]then", "NUO"),
            (
                "call IssuePointOrderLoc(GetTriggerUnit(),\"attack\",II)",
                "NUO",
            ),
            ("endif", "NUO"),
            ("return false", "NUO"),
            ("endfunction", "NUO"),
        ],
        "NUO 到基指令",
    );

    // ⑩ 锚点近距触发器（main：`DZ`/`ZZ`/`BZ` 各 300 距离＋条件 `NUO`；共享
    // 条件 `ULI`=恒真）。
    pin(
        &lines,
        &owners,
        97306,
        &[
            ("set t=CreateTrigger()", "main"),
            (
                "call TriggerRegisterUnitInRange(t,DZ,300,Condition(function ULI))",
                "main",
            ),
            (
                "call TriggerRegisterUnitInRange(t,ZZ,300,Condition(function ULI))",
                "main",
            ),
            (
                "call TriggerRegisterUnitInRange(t,BZ,300,Condition(function ULI))",
                "main",
            ),
            (
                "call TriggerAddCondition(t,Condition(function NUO))",
                "main",
            ),
            ("set t=null", "main"),
        ],
        "锚点近距触发器",
    );

    // ⑪ 区域进入触发器（main：`C4`/`P3`/`SA` 三矩形→条件 `S3O`＝天灾单位向
    // `BI` 下发 attack；六组区域触发器的第一组代表块）。
    pin(
        &lines,
        &owners,
        97316,
        &[
            ("set t=CreateTrigger()", "main"),
            ("set S5O=CreateRegion()", "main"),
            ("call RegionAddRect(S5O,C4)", "main"),
            (
                "call TriggerRegisterEnterRegion(t,S5O,Condition(function ULI))",
                "main",
            ),
            ("set S5O=CreateRegion()", "main"),
            ("call RegionAddRect(S5O,P3)", "main"),
            (
                "call TriggerRegisterEnterRegion(t,S5O,Condition(function ULI))",
                "main",
            ),
            ("set S5O=CreateRegion()", "main"),
            ("call RegionAddRect(S5O,SA)", "main"),
            (
                "call TriggerRegisterEnterRegion(t,S5O,Condition(function ULI))",
                "main",
            ),
            (
                "call TriggerAddCondition(t,Condition(function S3O))",
                "main",
            ),
        ],
        "区域进入触发器（S3O 组）",
    );

    // ⑫ 兵线增速 buff 组处理（前 7 分钟＝`TimerGetElapsed(M)` 门）。
    pin(
        &lines,
        &owners,
        23050,
        &[
            ("function SZO takes group g returns nothing", "SZO"),
            ("if(TimerGetElapsed(M))<7*60 then", "SZO"),
            ("call ForGroup(g,function SGO)", "SZO"),
            ("endif", "SZO"),
            ("endfunction", "SZO"),
        ],
        "SZO 增速组",
    );
    pin(
        &lines,
        &owners,
        23061,
        &[
            ("function SVO takes group g returns nothing", "SVO"),
            ("if(TimerGetElapsed(M))<7*60 then", "SVO"),
            ("call ForGroup(g,function SHO)", "SVO"),
            ("endif", "SVO"),
            ("endfunction", "SVO"),
        ],
        "SVO 增速组",
    );

    // ⑬ 出兵触发器 `ZG` 接线（main：创建＋动作 `SPO`）。
    pin(
        &lines,
        &owners,
        97394,
        &[
            ("set ZG=CreateTrigger()", "main"),
            ("call TriggerAddAction(ZG,function SPO)", "main"),
        ],
        "ZG 接线（main）",
    );

    // ⑭ `ZG` 事件注册（`IU2`：30 秒周期＋注册后立即 `TriggerExecute`＝首波
    // 即时生成）。
    pin(
        &lines,
        &owners,
        27878,
        &[
            ("call TriggerRegisterTimerEventPeriodic(ZG,30.00)", "IU2"),
            ("call TriggerExecute(ZG)", "IU2"),
        ],
        "ZG 注册＋首波即时执行（IU2）",
    );

    // ⑮ `IU2` 一次性 GameStart 分支头（`OL` 倒计时归零：GameStart 计分＋自毁
    // 轮询触发器）。
    pin(
        &lines,
        &owners,
        27855,
        &[
            ("if r==0 then", "IU2"),
            ("set TN0=true", "IU2"),
            ("call FL1(\"GameStart\",1)", "IU2"),
            ("call BW1(BX1,BY1,true)", "IU2"),
            ("set CL=true", "IU2"),
            ("set N=TimerGetElapsed(M)", "IU2"),
            ("call S0I(GetTriggeringTrigger())", "IU2"),
        ],
        "IU2 GameStart 分支",
    );

    // ⑯ 倒计时链（`VU2`：0.25 秒轮询条件 `IU2`＋`OL`=`BL+1` 秒单发定时器）。
    pin(
        &lines,
        &owners,
        32820,
        &[
            ("function VU2 takes nothing returns nothing", "VU2"),
            ("local trigger t", "VU2"),
            ("set t=CreateTrigger()", "VU2"),
            ("call TriggerRegisterTimerEvent(t,0.25,true)", "VU2"),
            ("call TriggerAddCondition(t,Condition(function IU2))", "VU2"),
            ("set OL=CreateTimer()", "VU2"),
            ("call TimerStart(OL,BL+1,false,null)", "VU2"),
        ],
        "VU2 倒计时链",
    );

    // ⑰ 兵营旗与波次规模初值（main：六兵营旗全 true；`NI`=3/SI=1）。
    pin(
        &lines,
        &owners,
        92139,
        &[
            ("set EI=true", "main"),
            ("set FI=true", "main"),
            ("set GI=true", "main"),
            ("set HI=true", "main"),
            ("set ZI=true", "main"),
            ("set VI=true", "main"),
            ("set WI=true", "main"),
            ("set XI=true", "main"),
            ("set YI=true", "main"),
            ("set JI=true", "main"),
            ("set KI=true", "main"),
            ("set LI=true", "main"),
            ("set NI=3", "main"),
            ("set SI=1", "main"),
        ],
        "兵营旗与波次规模",
    );

    // ⑱ 近卫建筑创建（`HB1`：四塔型 11 塔＋近战兵营 `eaom` 三座＋远程兵营
    // `eaoe` 首座；塔/兵营边界按死亡处理器键面判定——`I70..IH0`=Tower 计分，
    // `IZ0/IV0/IW0/IX0`=Rax/旗处理器挂接面）。
    pin(
        &lines,
        &owners,
        7633,
        &[
            ("set I70=CreateUnit(BO[0],1697656914,QT,UT,90)", "HB1"),
            ("set I80=CreateUnit(BO[0],1697656914,IR,OR,45)", "HB1"),
            ("set I90=CreateUnit(BO[0],1697656914,BR,CR,0)", "HB1"),
            ("set IA0=CreateUnit(BO[0],1697657137,DR,GR,90)", "HB1"),
            ("set IB0=CreateUnit(BO[0],1697657137,HR,ZR,45)", "HB1"),
            ("set IC0=CreateUnit(BO[0],1697657137,WR,XR,0)", "HB1"),
            ("set ID0=CreateUnit(BO[0],1697656915,YR,JR,90)", "HB1"),
            ("set IE0=CreateUnit(BO[0],1697656915,KR,LR,45)", "HB1"),
            ("set IF0=CreateUnit(BO[0],1697656915,SR,RR,0)", "HB1"),
            ("set IG0=CreateUnit(BO[0],1697657145,PR,QR,45)", "HB1"),
            ("set IH0=CreateUnit(BO[0],1697657145,UR,IP,45)", "HB1"),
            ("set IZ0=CreateUnit(BO[0],1700884333,OP,BP,90)", "HB1"),
            ("set IV0=CreateUnit(BO[0],1700884333,DP,EP,45)", "HB1"),
            ("set IW0=CreateUnit(BO[0],1700884333,FP,GP,0)", "HB1"),
            ("set IX0=CreateUnit(BO[0],1700884325,ZP,VP,90)", "HB1"),
        ],
        "近卫建筑（HB1）",
    );

    // ⑲ 近卫建筑 main 内联副本（与 ⑱ 同行文，独立行号钉值）。
    pin(
        &lines,
        &owners,
        92884,
        &[
            ("set I70=CreateUnit(BO[0],1697656914,QT,UT,90)", "main"),
            ("set I80=CreateUnit(BO[0],1697656914,IR,OR,45)", "main"),
            ("set I90=CreateUnit(BO[0],1697656914,BR,CR,0)", "main"),
            ("set IA0=CreateUnit(BO[0],1697657137,DR,GR,90)", "main"),
            ("set IB0=CreateUnit(BO[0],1697657137,HR,ZR,45)", "main"),
            ("set IC0=CreateUnit(BO[0],1697657137,WR,XR,0)", "main"),
            ("set ID0=CreateUnit(BO[0],1697656915,YR,JR,90)", "main"),
            ("set IE0=CreateUnit(BO[0],1697656915,KR,LR,45)", "main"),
            ("set IF0=CreateUnit(BO[0],1697656915,SR,RR,0)", "main"),
            ("set IG0=CreateUnit(BO[0],1697657145,PR,QR,45)", "main"),
            ("set IH0=CreateUnit(BO[0],1697657145,UR,IP,45)", "main"),
        ],
        "近卫建筑（main 副本）",
    );

    // ⑳ 天灾建筑创建（`HC1`：三塔型 8 塔＋`u00M` 3 塔＋两族兵营首座）。
    pin(
        &lines,
        &owners,
        7857,
        &[
            ("set BQ0=CreateUnit(CO[0],1970172012,ON0,OS0,220)", "HC1"),
            ("set BU0=CreateUnit(CO[0],1966092365,OT0,OR0,270)", "HC1"),
            ("set C00=CreateUnit(CO[0],1966092365,OP0,OQ0,270)", "HC1"),
            ("set CI0=CreateUnit(CO[0],1966092365,OU0,A00,270)", "HC1"),
            ("set C10=CreateUnit(CO[0],1966092356,AI0,A10,270)", "HC1"),
            ("set CO0=CreateUnit(CO[0],1966092356,AO0,A20,270)", "HC1"),
            ("set C20=CreateUnit(CO[0],1966092356,A30,A40,270)", "HC1"),
            ("set C30=CreateUnit(CO[0],1966092366,A50,A60,270)", "HC1"),
            ("set C40=CreateUnit(CO[0],1966092366,A70,A80,270)", "HC1"),
            ("set C50=CreateUnit(CO[0],1966092366,A90,AA0,270)", "HC1"),
            ("set C60=CreateUnit(CO[0],1966092372,AB0,AC0,270)", "HC1"),
            ("set C70=CreateUnit(CO[0],1966092372,AD0,AE0,270)", "HC1"),
            ("set C80=CreateUnit(CO[0],1970496880,AF0,AG0,270)", "HC1"),
            ("set C90=CreateUnit(CO[0],1970496880,AH0,AZ0,270)", "HC1"),
            ("set CA0=CreateUnit(CO[0],1970496880,AV0,AW0,270)", "HC1"),
            ("set CB0=CreateUnit(CO[0],1970564964,AX0,AY0,270)", "HC1"),
        ],
        "天灾建筑（HC1）",
    );

    // ㉑ 天灾建筑 main 内联副本（部分代表行；与 ⑳ 同行文）。
    pin(
        &lines,
        &owners,
        93103,
        &[
            ("set BQ0=CreateUnit(CO[0],1970172012,ON0,OS0,220)", "main"),
            ("set BU0=CreateUnit(CO[0],1966092365,OT0,OR0,270)", "main"),
            ("set C00=CreateUnit(CO[0],1966092365,OP0,OQ0,270)", "main"),
            ("set CI0=CreateUnit(CO[0],1966092365,OU0,A00,270)", "main"),
            ("set C10=CreateUnit(CO[0],1966092356,AI0,A10,270)", "main"),
            ("set CO0=CreateUnit(CO[0],1966092356,AO0,A20,270)", "main"),
            ("set C20=CreateUnit(CO[0],1966092356,A30,A40,270)", "main"),
            ("set C30=CreateUnit(CO[0],1966092366,A50,A60,270)", "main"),
        ],
        "天灾建筑（main 副本）",
    );

    // ㉒ 兵营旗处理器（`T0O`=远程一号旗 `EI` 翻 false＋禁触发器＋Rax 计分；
    // `T4O`=近战一号旗 `HI` 同形）。
    pin(
        &lines,
        &owners,
        23416,
        &[
            ("function T0O takes nothing returns nothing", "T0O"),
            ("set EI=false", "T0O"),
            ("call DisableTrigger(VG)", "T0O"),
            (
                "call FL1(\"Rax\"+I2S(0)+I2S(0)+I2S(1),GetPlayerId(GetOwningPlayer(GetKillingUnit())))",
                "T0O",
            ),
            ("call R6I(GetKillingUnit(),1)", "T0O"),
            ("endfunction", "T0O"),
        ],
        "T0O 兵营旗处理器",
    );
    pin(
        &lines,
        &owners,
        23434,
        &[
            ("function T4O takes nothing returns nothing", "T4O"),
            ("set HI=false", "T4O"),
            ("call DisableTrigger(YG)", "T4O"),
            (
                "call FL1(\"Rax\"+I2S(0)+I2S(0)+I2S(0),GetPlayerId(GetOwningPlayer(GetKillingUnit())))",
                "T4O",
            ),
            ("call R6I(GetKillingUnit(),2)", "T4O"),
            ("endfunction", "T4O"),
        ],
        "T4O 兵营旗处理器",
    );

    // ㉓ 塔亡计分处理器头（`AJ2`：击杀敌对＋1 分；`I70` 亡→Tower010 计分＋
    // 关联旗 `BK1(IA0,false)`）。
    pin(
        &lines,
        &owners,
        28637,
        &[
            ("function AJ2 takes nothing returns nothing", "AJ2"),
            (
                "if IsUnitEnemy(GetTriggerUnit(),GetOwningPlayer(GetKillingUnit()))then",
                "AJ2",
            ),
            (
                "set J[GetPlayerId(GetOwningPlayer(GetKillingUnit()))]=J[GetPlayerId(GetOwningPlayer(GetKillingUnit()))]+1",
                "AJ2",
            ),
            ("endif", "AJ2"),
            ("if(GetDyingUnit()==I70)then", "AJ2"),
            (
                "call FL1(\"Tower\"+I2S(0)+I2S(1)+I2S(0),GetPlayerId(GetOwningPlayer(GetKillingUnit())))",
                "AJ2",
            ),
            ("call BK1(IA0,false)", "AJ2"),
            ("call R3I(GetKillingUnit(),1)", "AJ2"),
            ("call AY2(GetOwningPlayer(GetTriggerUnit()))", "AJ2"),
            ("endif", "AJ2"),
        ],
        "AJ2 塔亡计分",
    );

    // ㉔ 塔目标获取面（`O12`：受击事件内 900 范围枚举＋`OI2` 过滤——结构目标
    // `TS0`/单位目标 `TT0`；行为面归引擎目标域，未取证＝登记沿留）。
    pin(
        &lines,
        &owners,
        27952,
        &[
            ("function O12 takes nothing returns nothing", "O12"),
            ("local unit SQO=GetAttacker()", "O12"),
            ("local unit P8I=GetTriggerUnit()", "O12"),
            ("local group g=NTI()", "O12"),
            (
                "call GroupEnumUnitsInRange(g,GetUnitX(SQO),GetUnitY(SQO),900,Condition(function OI2))",
                "O12",
            ),
        ],
        "O12 塔目标获取",
    );
}
