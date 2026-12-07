# battle-uanim-ev4-20261207（UANIM-EV4 纯取证窗·对局线×单位动画——按对局台账 R124（UANIM-W4）沿留移交六面取证定谳）

## 目标

把「单位动画接线」余下的证据面一次铺满，交付落码契约给后续纯消费写码窗。六面：
① FUN_6f65a140 创建入口面约 30 方逐一归属定谳（哪些投出生→站立、哪些不投）；
② 宿主侧死亡站切换与死亡转移接线取证（死亡站包装超集的宿主侧切换体）；
③ 复活 0xD01DA 投递取证（复活 native→0xD01DA 消息→FUN_6f3dbe50 链——R124 查证未取证，本窗闭或明确证否）；
④ 'lga+' 状态字节承载取证（FUN_6f03ed40＝产品无状态字节承载只登记不落；本窗定谳承载域与读方）；
⑤ swim 三站触发时机取证（SwimWriteStation 纯站已落；运行期触发时机证据面）；
⑥ init 块真值登记空洞取证（apply_side_init 三来源字段中创建站缺省零登记＝init 块/移动记录真值）。

## 红线与口径

零 crates/ 触碰（读源码只读定位消费面）、零 War3.exe 启动/attach、零运行期探针；
零桥 capstone/uc_emu32 探针为主（配方先例＝probe_e0333e_hud_ev4_static.py／probe_e0336c_unitanim_ev3_static.py，
函数边界沿 probe_e0250e_bodies.py／probe_e0250e_cells.py 规则）；共享 REA 桥留待反编译深体（先 --status 判活）。
不写行为代码；取证粒度按六面一次铺满，登记 E-ID 后退场，消费归后续写码窗。

## 身份核对（开工实跑）

- War3.exe sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`（testdata/WarcraftIIIFrozenThrone/War3.exe）✓
- Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（testdata/WarcraftIIIFrozenThrone/Game.dll）✓
- 开工 HEAD＝`2023ac28`（fetch 无新提交）；工作树在途＝Force/Rect 对齐窗（world_aux/player_trig_geom/collections/records/
  battle_boolexpr/jass_tick_exec＋新任务记录 battle-force-rect-e0292-consume）——本窗零触碰零卷入。

## 号位账

对局台账入库末节＝R137（2023ac28，开工时点）；本窗认领 R138。班中 HEAD 前移至 d1c8ceb5——R138（E0292-W，
65ce2bfd 先提交保号）／R139（JGAP-Q4-W，9a57c1f8）／R140（HUD-W5，d1c8ceb5）三窗相继先落，本窗让号实取
**R141**（追加前重读 HEAD 末节=R140 核定；提交基点=d1c8ceb5）。

## 证据 ID 与依赖（查库先行，命中即引）

- 消费在库：E-0336 事实①–⑩＋增补（UANIM-EV3）（一）–（四）＋消费注记（UANIM-3/R113）＋消费注记二（UANIM-W4/R124）；
  E-0247 增补四（死亡转移树/24 处理器/0xd019f 守卫 FUN_6f65c480/FUN_6f5c8a80 调方 FUN_6f5a8260/FUN_6f5d2140）
  ＋增补三（0xd019f 臂装配体 FUN_6f67ad90、致死阈值 0.4f+0.005f）；E-0333 增补五（'lga+' 写核 FUN_6f03ed40
  六体与五包装）＋增补（HUD-EV2，'lga+' 句柄域 FUN_6f037350 池双表解析）；E-0308 Q5（ReviveHero 0x6f1f3300→
  CUnit_ReviveHero 0x6f678380 五门链）；E-0264（造尸体 FUN_6f630f20＝FUN_6f65a140(…,0x502,1,0xffffffff)＋vt+0x8c）；
  E-0250 事实（FUN_6f65a140 31 直调站分带计数＋doo/WE 带零站负结论；创建核心描述块；[Agile+0x6c/0x70]）；
  E-0332（动画请求环/选序/显式时间推进）。
- 验收向量与探针（在库复用）：`evidence/parsers/probe_e0336c_unitanim_ev3_static.py`（31/31）＋
  `evidence/summaries/e0336c-unitanim-ev3-{static,emu}.txt`；配方先例 `probe_e0333e_hud_ev4_static.py`；
  边界规则 `probe_e0250e_bodies.py`＋`probe_e0250e_cells.py`（Img.call_targets＝全 .text E8 目标集；
  func_range 边界规则；无 cc 填充打包区局限）。
- 本窗新增取证＝六面空洞：30 方站地址/宿主身份清单（E-0250 只有分带计数非站址）；FUN_6f656da0 承伤路径 callers；
  FUN_6f672880/FUN_6f65c620 投递方 callers 与 0xD01DA 常量站；'lga+' [rec+0x94] 写方与 [域+0x3c/0x3f] 读方；
  swim 三体 callers；FUN_6f668680/6f03f510 移动记录链；init 块填充站。

## 未决项（开工时点）

- 面②引擎侧死亡站入口面（FUN_6f656da0 callers 全集）在库只有「slot3 内部键死亡臂 0x6f67e780/0x6f67ead0」
  （E-0247 班G），承伤路径 callers 未取证。
- 面③ FUN_6f672880/6f65c620 的调用方在库零记载。
- 面④ [rec+0x94] 写方与 [域+0x3c/0x3f] 读方在库零记载（E-0333 增补五只登记写核）。
- 面⑤ swim 三体调用方在库零记载（E-0336 增补（四）「三体调用方与触发时机沿运行期配方」）。
- 面⑥ FUN_6f668680/FUN_6f03f510 在库零记载；init 块填充站未取证。

## 实现范围（纯取证窗·六面定谳结论，详录 docs/evidence/e0336.md「增补（UANIM-EV4）」）

- **面①（三十一方归属）**：字节级 E8/E9 站恰 31（E-0250 分带对账）＋线性流验证 18/17 宿主＋prologue 回扫 1；总命题复验＝凡经 FUN_6f65a140 无条件投出生→站立（尾段站 0x6f66ceb9）；已归属＝造尸包装 FUN_6f630f20（push 0x502）/CArtilleryPlagueToss（RTTI）/.rdata 表成员 6/FUN_6f52ce40/FUN_6f5b8ab0；UNRESOLVED 13 站窗形判读在档；**CreateUnit native 反查证否**＝注册臂 FUN_6f1deef0 薄壳链 7 层 E8 不见创建核（断言 C9）＝E-0249「工厂真身」直链缺证（勘误候选）＋e0336 增补（一）「CreateUnit→FUN_6f630f20@0x6f630f36」勘正（该站造尸 0x502 形）。产品 R124 CreateUnit 臂登记＝保守近似维持。
- **面②（死亡站链）**：slot3 分派三层（选择子表→跳转表→stub 带，stub 形 `mov ecx,esi; call 处理器; mov eax,1`）五臂复验＝E-0247 映射全吻合；FUN_6f656da0（七步体）恰 3 方全＝slot3 处理器；0xD0164 投遗体＝FUN_6f676f60（'A'..'Z' 门＋bit30 门，上游含 FUN_6f5afde0 死亡广播去重包装 bit7 一次性门）；FUN_6f65c480 另 2 E8 方＝CAbilityCargo 五 vtable 共用 FUN_6f57dac0＋CAbilityDevourCargo FUN_6f5b6ac0（装填前守卫调用）；**引擎死亡时序＝0xd019f 守卫内死亡转移先于 0xD0164 七步＝death_process_with_death_transition 尾行接线勘正候选**。
- **面③（0xD01DA 证否）**：触点全集恰 4 常量站；投递方上游＝FUN_6f4ab360（CAbilityChaos 三 vtable＝变节族）＋FUN_6f3ec064＋FUN_6f40a7d0（CAbilityInProgress vtable）域；**ReviveHero 证否**（CUnit_ReviveHero 体内间接 call 恰 4 站无 vt+8 自投形、祭坛完成侧 FUN_6f4effe0 零投递站）——R124「复活 native→0xD01DA 未取证」闭合为证否；产品 revive_message_dispatch 模型保留、revive_hero 不动获证否支持。
- **面④（'lga+' 读写面）**：读方A FUN_6f03ecf0（[rec+0x94]→byte [域+0x3f] getter）＋FUN_6f03ed10（byte 置值写形）＋FUN_6f03ed80（第六包装 (0x40,0x70)）＝e0333 增补五漏登三件新发现；ed40/ed10/ecf0/ee00 四体三通道零引用＝容器 vtable 成员形（vt 未定位＝登记）；初始化体调五访问器（区间判据补站）；sym0x80 直调 9 方含 FUN_6f67edd0（0xD0164 处理器死亡时置符号位）。
- **面⑤（swim 触发形）**：bit5 位写站全集恰 4；FUN_6f67a860＝三独立入口族（条件置/清/置——e0336 增补（四）表述勘正）；FUN_6f666d50 撞名定谳＝两档都对（E-0254 相机读出与 swim 支并存＝多段混合体）；FUN_6f631570＝FUN_6f030eb0 双位查询（'lga+' 容器旗位 2∧位 0x40）；FUN_6f655820 唯一进入＝native 臂尾跳（'ChooseRandomNPBuilding' 注册串——语义链存疑登记）。
- **面⑥（init 块真值）**：FUN_6f66c930 头段参数分配（edi=记录、esi=块）；**勘正：[unit+0x1fc]←块+0x6c**（非「移动记录+0x6c」）；块+0x6c＝FUN_6f65b3c0(记录) 类型表项；站序全链＝块+0x6c→[unit+0x1fc]→FUN_6f668680 类型查表（64 项选择子全表 dump）→FUN_6f03f510(容器,N>>1)→[rec+0xa8]→FUN_6f115350＝移动记录+0x88 高 2 位；**块+0x184/0x188 填充站＝零（四通道静态定谳）＝创建时 [unit+0x2f8/0x2fc] 为帧栈残留拷贝**——产品 apply_side_init 缺省零＝安全近似（消费窗注记）；+0x1fc 面可填真值（FUN_6f65b3c0 返回值＝运行期显式输入）。

## 验证结果

- **零桥探针** `evidence/parsers/probe_e0336d_uanim_ev4_static.py`（sha256 `f1c1fa06e868ea35c0299b5648068d41af589a7d090ec6e28f20490cabf1a272`）：断言 **7/7** 全绿（0 身份／A1 造尸包装站复验／A2 字节级 31 站对账／B1 死亡守卫站区间+slot3 stub 0x6f672f83→FUN_6f65c480／B2 转移站 0x6f5c8abf→FUN_6f5c8a80／C1 0xD01DA 常量站≥2／C9 CreateUnit/CreateCorpse 臂零直调创建核）；摘要 `evidence/summaries/e0336d-unitanim-ev4-static.txt`（58,583 B，sha256 `ed57273aa71c3c2f6a8c37eecea8299a859e11a4decd847316621001935358eb`）＝`--write` 双跑同哈希＋`--check` 三跑逐字节一致。零 REA job、零 War3.exe 启动/attach、零运行期探针、零 crates/ 触碰。
- **账目 blob 四件**（自 HEAD=d1c8ceb5 字节构造、锚唯一预验、反向净增核）：e0336.md 增补节（+13,323 B，blob/工作树归一比对一致）、EVIDENCE E-0336 行 token（+97 B）、TRACKS 概要行 R141 段（+1,128 B）、台账 R141 节（+6,535 B）。
- **evidence_index_format**：隔离树实跑（git archive HEAD=d1c8ceb5＋四 blob 置入、独立 CARGO_TARGET_DIR=D:/Temp/uanim-ev4-target、testdata Junction）＝**5/5 全绿 EXIT=0**（首跑 4/5＋1 红＝本窗 E-0336 增补段 60 字超 50——压缩至 46 字后复跑全绿；E-0269 行既有红在本次读数中未复现）。全量未跑（多窗口令 2026-12-05）。

## 收班（回填）

- 提交号与 files changed 回读见提交消息；提交基点 d1c8ceb5（R140 HUD-W5）。
- 号位史：开工认领 R138 → R138/R139/R140 三窗相继先落保号 → 本窗让号实取 **R141**。
- 共享文档全走 BLOBFILE（e0336.md/EVIDENCE/TRACKS/台账四件）；任务记录与探针/摘要直列。evidence_index_format 隔离树＝5/5 全绿（首跑 4/5 红于本窗增补段 60 字超限，压缩 46 字复跑全绿；E-0269 行既有红未复现）。
- 未决沿留（登记不阻塞）：'lga+' 容器 vtable 静态定位；FUN_6f655820 native 语义链；FUN_6f67a860 三入口运行期调用方；CreateUnit native→创建核的间接面闭合；0xd019f 十站投递方逐体；FUN_6f3613d0 读档重建实参形（vt+0x1ac 站窗扫描零命中＝沿留）。
- 后续消费接口：死亡站宿主侧切换窗（execute.rs:481 切换 death_process_with_death_transition 时按引擎时序把转移安置于死亡处理之前或如实登记偏差）；swim/swim 站接线窗（SwimWriteStation 按 FUN_6f666d50 支＋FUN_6f655820＋FUN_6f67a860 三站形建模）；apply_side_init 填真窗（+0x1fc←FUN_6f65b3c0 返回值显式输入）。
