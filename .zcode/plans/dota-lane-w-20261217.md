# DOTA-LANE-W 任务记录（2026-12-17）

## 目标

`docs/DOTA_STATUS.md` §5「三路出兵、推进、小兵仇恨、防御塔攻击｜待验证」行＋§7 建议验证顺序第 5 步后段：headless 世界态链核验落码——三路出兵生成时刻/路线点/小兵单位世界态、防御塔单位存在性与攻击性行为的断言套件。基点 HEAD=94b9e2a8（fetch 后 origin/main 同顶）。

## 证据 ID（全部在库，零新 REA job）

- **E-0211 脚本运行**：TimerEvent 订阅键 0x80204、注册/分发域；`world_events::trigger_sources` 区域进出＝Unsupported 切片（推进面缺口归属）；main 后 TimerEvent 在册 35 行＝TRIG 窗钉值（`dota_trig_callbacks_e0211` 交叉核对）。
- **E-0327**：`GetTriggerExecCount` 空句柄返 0（SPO 显式直调语境的攻城兵旗语义）。
- **E-0318／e0269f**：`IsUnitType` DEAD 臂缺口在档（现状钉拒因的归属域；首攻窗死亡处理器同款拒点先例）。
- **E-0253 U-D3／E-0229**：`ScriptUnitsFace` 世界读面（obj_id/owner/x/y/face 单一数据源，句柄升序=创建序）。
- **E-0250**：放置对账/负坐标钳 0（位置断言选地形在场策略的依据；酒馆窗同款）。
- **E-0212／e0229**：DotA 样本脚本成员 `scripts\war3map.j`（3,169,637 字节）；war3mapUnits.doo 在 DotA 缺档＝防御塔不是预置单位（与脚本创建面对上）。
- **脚本原文**＝出兵/路线/塔面全部钉值的权威输入（原版文件解析数据）。

## 资源依赖

- `testdata/DotA v6.83d.w3x`（SHA-256 `f7bbaad8…2140c`，语料门＋身份断言）＋`testdata/WarcraftIIIFrozenThrone` 四 MPQ。
- 台架 `tests/dota_lane/mod.rs`（本地槽 1，DOTA-TAVERN-W 提交的共享 harness，本窗纯复用）。

## 实现范围

- 新套件 `crates/war3/tests/dota_lane_spawn_e0328.rs`（4 测）＋子模块 `dota_lane_spawn/{mod.rs,pins.rs}`。
- **脚本钉值二十四块逐行对拍**（`pins::check_script`）：出兵动作 `SPO`（exec 模 7 攻城旗/早退旗/三组代表 create 块）、出兵触发器 `ZG` 接线（main 创建+挂动作；`IU2` 内 30.00 周期注册＋注册后立即 `TriggerExecute`＝首波即时）、倒计时链 `VU2`（0.25s 轮询＋`OL`=`BL+1` 单发）、`IU2` GameStart 分支头、十二条兵线矩形字面＋十二点位、路线锚点五单位（字面坐标）＋`O2[1..5]` 点数组、到基指令 `NUO`＋锚点 300 近距触发器＋区域进入触发器代表块、增速 buff 组处理 `SZO`/`SVO`、近卫建筑 `HB1`（四塔型 11 塔＋兵营）与 `main` 内联副本、天灾建筑 `HC1` 与 `main` 内联副本、兵营旗与波次规模初值（`NI`=3/`SI`=1）、兵营旗处理器 `T0O`/`T4O`、塔亡计分 `AJ2`、塔受击目标获取 `O12`。
- **建筑世界态实测断言**（main 后，无走时）：两族塔 11+11（四塔型×族）、兵营 6+6、主堡 `nfoh`（槽 0）/`ndfl`（槽 6）各 1、路线锚点五类各 1（owner 槽 15）、出兵兵型零在册（生成时刻未到的现状面）、TimerEvent 在册 35。
- **首波世界态＝验收位 `#[ignore]`**：30 兵创建序/owner（`CO[0]`=槽 6/`BO[0]`=槽 0）/兵型 fourCC/矩形中心精确位置/face 逐行对拍已备。
- **现状钉测试**：`SPO` 显式运行在 `SXO`→`IC1`（脚本 L4484 `GetUnitTypeId(u)<1 or IsUnitType(u,UNIT_TYPE_DEAD)`；调用站 L23231）撞在档缺口 `IsUnitType` DEAD 臂→`NativeUnsupported`→事务回滚零兵，拒因面逐字钉住。
- 零产品代码改动、零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读；野怪刷新面（TRIG 窗）与 AI 推进/仇恨面（E-0330 G 系沿留归 AI 线）零触碰。

## 未决项

1. **首波运行期面**：`SPO` 显式运行在 `SXO`→`IC1` 处结构化拒（现状钉已钉）；30 兵世界态验收位归 E-0318/e0269f 域窗集成虚调臂后去 ignore。
2. **生成时刻运行期**：GameStart（`OL`=`BL+1` 到期）与 30 秒周期是脚本钉值；运行期推帧验证被计时器重臂缺陷阻塞（E-0211/TRIG 窗现状钉①——周期重臂未承载注册值，推帧到 GameStart 会触发 eps 重臂风暴＋`ZG` 波次爆炸），归定时器域窗；`BL` 普通开局分支值（90/120/150/180 哪支生效）未决。
3. **推进/仇恨面不取**：区域进入/近距触发源侧通路＝Unsupported 切片（E-0211 trigger_sources）＋订单不下发（Y-③ 沿 E-0210）＋AI 目标域未证（E-0330 G 系沿留归 AI 线窗）；塔受击目标获取脚本面（`O12`/`OI2`）已钉，引擎行为面未取证。
4. **兵型分支语义**：`HI..LI` 旗 true/false 两支兵型 id 逐行钉值，升级/基础方向不命名（能力域语义未取证）。
5. **双 init 副本**：`HB1`/`HC1` 链与 `main` 内联行文相同；运行期实测塔＝每族恰 11＝单份创建路径生效，具体哪份路径生效未逐一追（两副本均钉值，世界态读数为权威）。
6. **锚点 owner**：五锚点实测归属玩家槽 15（与酒馆归属玩家 15 同形态；脚本局部 `p` 在该语境的解析面未追）。

## 验证结果（实际输出）

- 新套件 `dota_lane_spawn_e0328`（run3/run4 两次同读数；run5＝严格语料门 `WAR3_REQUIRE_DOTA_CORPUS=1`）：`test result: ok. 3 passed; 0 failed; 1 ignored` EXIT=0（0.77–0.86s）；ignored＝`IsUnitType` DEAD 臂验收位（`--ignored` 下按登记红，拒因已由现状钉测试钉住：`IsUnitType 该 unittype 臂=虚调/走查族…e0269f，内部结构未集成`）。
- 建筑面实测读数（run3 `--nocapture`）：SENT p0＝e00R×3/e011×3/e00S×3/e019×2＋eaom×3/eaoe×3＋nfoh×1；SCG p6＝u00M×3/u00D×3/u00N×3/u00T×2＋utod×3/usep×3＋ndfl×1；锚点五类 n=1 owners=[15]；total_active=122（与回调链窗读数一致）；REG timer_event_rows=35（与回调链窗钉值一致）。
- 同域回归三套件连跑（regression.log，全 EXIT=0）：`dota_castshop_e0328`＝5 过/0 败/1 忽略（施法 fire 通道验收位，他窗既有）；`dota_firstattack_e0328`＝5 过/0 败/1 忽略（订单 Y-③ 验收位，他窗既有；39.32s）；`game_client_dota_entry_e0211`＝1 过/0 败/0 忽略。两忽略均为他窗既有验收位，非本刀引入。
- `cargo check -p war3`：EXIT=0。
- rustfmt --edition 2021 三文件过。
- 迭代说明：run1/run2 为编译期修正（`boot::RunOutcome::Ran` 字段形＝`init_results`/`result`，非 vm_exec 形 `report`）＋现状钉改形；run3 起全绿。
- 全量未跑（多窗口令）。
