# INPUT-W3 纯消费写码窗：E-0335 INPUT-EV3 三件沿留消费（2026-12-07）

## 目标

消费 `docs/evidence/e0335.md`「增补（INPUT-EV3，2026-12-06 纯取证窗；对局台账 R115）」三件沿留（INPUT-W2 消费注记「已取证未消费（登记归 INPUT-W3）」清单）：

1. **①FUN_6f373c00 逐句消费（预算 0xc 消费点）**——Q5 节九步（dump 全文转录 `evidence/parsers/_dump/e0260/0x6f373c00.c` 465 行＋真字节钉）落码：现 `game_input/selection.rs` 只承载预算点与 0xc 常量，四路主分支/预扫环/'lga+' 门/容量两体/快照输出未落。
2. **②注入链与 handler 栈末跳**——0x1a0065 信号→CGameUI slot3 使能门→[0x1b4] handler 转发→模式臂→存档栈顶 slot3 直调的注入链闭环面；handler 切换体 FUN_6f356ac0／存档栈 0x6f34cd50／栈顶取顶器 FUN_6f34f760／三模式 slot3 分派表／注入体 0x6f3a0f50 逐句；**末跳语义落模型**（栈顶 slot3＝显式回调；栈顶对象身份与触发码 fire＝沿留）。
3. **③Q8 三型覆写体**——92 派生类 +0x340/+0x344 普查：基 no-op（0x6f3ea1d0 jmp [eax+0x318]／0x6f3ea220 裸 ret）＋Spell（0x6f3ea1e0）/Aura（0x6f3e1640）/InProgress（0x6f405140）三型逐句覆写体落码。

## 证据 ID 与依赖（查库先行，命中即引零重复取证）

- **上游档**：`docs/evidence/e0335.md` 全档——正文（Q1–Q7）＋增补 INPUT-EV（R109 六件已落）＋增补 INPUT-EV2（R125 三件已落）＋增补 INPUT-EV3（本窗消费面：Q1 注入链／Q2 三全局写站〔R125 已落〕／Q3 走查与注册序〔R125 已落〕／Q4 比较器真值〔R125 已落〕／Q5 FUN_6f373c00 逐句／Q6 广播臂〔沿留〕／Q7 fire 终端〔沿留〕／Q8 +0x340 普查）。
- **摘要与探针**：`evidence/summaries/e0335c-input-ev3-static.txt`（107 断言，LF 归一 sha256 `742927e8b32ace8f9f021ebe097d17d502320908894112fee8cd1017ec0ee634`）＋`evidence/summaries/e0335c-input-ev3-emu.txt`（22 断言，LF 归一 sha256 `c76b641bbb6d69819dfea0e9cc5a44c3b0ec0fb355884c41a08ad6786d8f4e1b`）＋探针源 `evidence/parsers/probe_e0335c_input_ev3_{static,emu}.py`（字节门 b"…" 形）。
- **dump**：`evidence/parsers/_dump/e0260/0x6f373c00.c`（465 行，Ghidra 伪码；`0x6f69c830.c` 备用）。
- **复用既有产品承载**（本窗在其上续接，不重做）：`game_input/selection.rs`（E-0262 消费：SelectionSet/GroupStore/预算点/SEL_BUDGET=0xc/COMMIT_KIND_FORCE_BUDGET=3）、`game_input/modes.rs`（E-0335 Q2 消费：四模式 vt/CDragSelect 三臂/0x1a0068 布局）、`game_input/ability_button.rs`（INPUT-EV2/EV3 消费：事件臂合同/KeyTable/slot5 三形状）、`game_input/input_targets.rs`（INPUT-W2：五全局 setter）、`game_input/pickup.rs`（INPUT-W2：比较器真值）、`game_input/layout_anchors.rs`（锚单一源）。
- **目标二进制**：Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（开工核过）。
- 本窗零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID（纯消费）。

## 实现范围（本窗文件面＝crates/war3/src/game_input/**＋tests/battle_input_e0335c.rs）

- **任务①**：新子模块 `game_input/selection_commit.rs`——FUN_6f373c00 Q5 九步逐句模型（早退/三位有效/预扫环三计数/kind 初写/四路主分支＋大环两遍两形＋零路首成员/容量保障两体/预算 0xc 消费点 cmove+cmovl/快照四槽输出）；引擎内部谓词＝宿主显式输入（MemberFacts/SlotValidBits）；TRefCnt＝显式回调 trait（KeyTableRefs 先例）。
- **任务②**：新子模块 `game_input/handler_stack.rs`（CGameUI slot3 使能门+转发形状/handler 切换体主干序/存档栈 push·top 两原语/注入体 0x6f3a0f50·0x6f3a5da0·0x6f3a0fa0 三臂逐句/0x1a0065 事件构造域布局/slot14 信号总装序/末跳=显式回调）＋`modes.rs` 扩展三模式 slot3 臂表（CDragScroll 四臂/CSignal 五臂/CTarget 六臂——档面列名逐项）。
- **任务③**：新子模块 `game_input/ability_override.rs`——+0x340 普查分型（BaseNoOp/Spell/Aura/InProgress/Named/ShortTable）＋已列名成员表＋三型覆写核逐句（Spell 门序/Aura neg-sbb-and 0xdd 折返/InProgress 恒 1/基 no-op 两体）。
- **测试**：新套件 `tests/battle_input_e0335c.rs`（预期值机械解析自两摘要＋e0335.md 增补节＋探针字节门；钉值＝LF 归一 sha256 身份＋断言行 hex 抽取，不手抄）。
- **账目**：`docs/evidence/e0335.md` 消费注记四（直列追加）＋EVIDENCE E-0335 行开发 token＋TRACKS TR-BATTLE 段＋对局台账节＋本记录。

## 未决项（登记，不猜）

1. **门族旗域字节偏移**：dump `piVar5[0x92]` 为 `int*` 索引＝字节 +0x248；e0335.md 转述「[unit+0x92]&0x200」记法歧义（同档混合 [+0x20] 字节记法与 [obj+8] dword 槽记法）——模型谓词＝显式输入布尔不落偏移，偏移换算差异登记注记归取证窗核。
2. **CDragScrollMode slot3 臂数**：档面标「五臂」但列名恰四（0x1a0064/65/68/c9）——第五臂未转录＝登记，表按列名四项落。
3. **存档栈容量增长**：push 原语 0x6f34cd50 容量满行为未逐（「arr[count++]=*pVal」直写形）——模型直写承载＋容量域记账，增长逻辑未证不造。
4. **末跳**（e0335.md 沿留维持）：栈顶对象身份与「栈顶 slot3→触发码 fire」站＝沿留；模型承载至「slot3 直调」显式回调为止。
5. **Q8 Spell 族名单**：档面「Spell/SimpleSpell/…/AttackMod **等**」＝名单未穷尽——表按已列名成员落＋注记。
6. **Spell +0x344（0x6f3ea290）释放对称体**＝逐句沿留（摘要只钉首 2B 56 57）——不落行为只落锚。
7. **[+0x378] 施法启动槽体逐句**＝沿留（e0310 U-S7 维持）；**FUN_6f654740 订单受理门内层**（前门两体+掩码链）＝锚级承载。
8. **Ghidra 参数显示不全**：FUN_6f24a530 各站显示实参数不一（无参/带参）＝Ghidra 推断签名不准在档先例（「隐匿 thiscall this」）；模型以「收集三体/聚集对」两抽象承载，不按伪码参数面复原签名。
9. **大环 param_8 两形差异**（==0 形第二遍带门族全零门、≠0 形第二遍只 FUN_6f651540 门＋容量保障；==0 形第一遍带门族全零门、≠0 形只 owner 直比）＝dump 逐句转录承载。
10. **路2/路3 无缓冲写入**＝dump 直读（FUN_6f24a530/FUN_6f1bde60 聚集对、收集缓冲 local_40 不涨）→预算点 min(预算,0)=0、快照输出空——控制流如实承载，业务语义不解读。

## 验证结果（回填）

- **取数环境**：班中主目录 lib 曾被他窗在途（tick_exec 域 JGAP-Q5-W/TRIGCLEAR/TIMER-ELAPSED 中间态，GuardChainRecord Copy 等）挡编译——隔离树（git archive HEAD=3d048bbc＋本窗 6 文件叠加、独立 CARGO_TARGET_DIR、testdata Junction）完成全套取数；四窗收班提交后（HEAD=6ed340ac）**主目录复跑同口径全绿**（下读数＝主目录实跑，与隔离树读数一致）。
- 新套件 `battle_input_e0335c`：**10/10**（S1 两摘要 LF 归一 sha256 身份钉＋合计行 107/22 计数钉＋首行目标哈希；S2 'lga+' 门站探针 bytes_at 交叉（0x6f373c7f，摘要行标签 0x6f373c7e 笔误形状在档核）＋预算站族五组恰值（e460/ea60 五站、slot 查询六站、容量两体两站、提交一站）＋Q5 七路行为向量（早退/路1/路1 反形/路2 无缓冲/大环形 A/形 B 逐员容量/零路）；S3 注入链站族（摘要行＋DOC「站 」token 双源）＋三模式臂表 DOC 段切割逐项对拍＋端到端闭环（slot14 构造→门→切换→存档→直调→恢复）；S4 Q8 锚静态（基两体/Spell 四站/InProgress 字节/Aura 门序/92 复现/五直发站）＋普查表 DOC 三段逐名对拍＋三型覆写核行为面——预期值全机械解析自两摘要＋探针源＋DOC 增补节，不手抄）。
- 同域定向回归：battle_input_e0335 **10**＋battle_input_e0335b **9**＋game_input_e0094_e0213 **23**＋input_mouse_click_e0174_e0244 **2**＋input_route_e0094_e0174_e0117 **10**＋window_observer_e0133 **12**＋window_dispatch_e0094 **13**＋window_pump_e0104 **41**＋glue_controls_e0108 **6**＋glue_evtchain_e0101 **6**＋evidence_index_format **5**＝**11 套件 147 测 0 红**（含新套件；隔离树基同读数 137＋e0335c 10 同绿）。
- lib 内嵌：**984/984**（含 game_input:: 66＝新增 selection_commit 5＋handler_stack 5＋ability_override 5＋modes 臂表 1）。
- `cargo check -p war3 --all-targets` EXIT=0 零错误（触及件零新警告——unused import 两处当场修、其余为 HEAD 既有）。
- rustfmt 六触及件 `--edition 2021` clean＋**行尾按 git i/eol 形恢复**（game_input.rs i/crlf＝CRLF 保持 957 CR、modes.rs i/lf＝LF 保持——rustfmt 曾把两件翻 LF 当场按 blob 形还原；四新件纯 LF 一致）；fmt 后复跑三套件＋lib game_input:: 全绿零漂移。
- **全量未跑（多窗口令 2026-12-05）**。

## 未决项更新（班中新增）

11. **'lga+' 门站翻案**（原未决注记 1 关联）：e0335.md 档面原文 0x6f373c7f 与探针 bytes_at 实参 0x6F373C7F（107/107 自检内）一致——**static 摘要行 L78 标签「0x6f373c7e」为标签笔误**（bytes_at 实参为准）。产品 LGA_GATE_SITE=0x6f373c7f；勘误候选（摘要行标签）归取证窗登记。开工时本窗曾按摘要先写 0x6f373c7e（任务记录初版「探针源裁定 0x6f373c7e」读法有误——实读探针 L200 复核翻案），班中经探针字节门解析（拼接形 b"\x81\x78\x0c"+struct.pack）暴露后翻正。

## 台账号位

开工 HEAD=3d048bbc（R141 UANIM-EV4 已入库末节）。本窗初认 R142；班中 HEAD 前移至 6ed340ac——R142（HUD-SESSION 187feccc）/R143（TRIGCLEAR-EV2 45c55a44）/R144（TIMER-ELAPSED-EV f80d4155→f8bea595 撞号修复改号）/R145（JGAP-Q5-W 6ed340ac）四窗相继先落保号，本窗**让号实取 R146**（追加前重读 HEAD 末节=R145 核定）。班中两窗提交信息登记过本窗在途中间态挡编译（JGAP-Q5-W「ability_override.rs 等 4 错」/HUD-SESSION「selection_commit.rs SweepState 中间态」）＝本窗已修复终态，两窗取数均走隔离树未受实际阻塞。
