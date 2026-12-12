# 对局玩法纵深驱动窗台账（battle-parity，w25）

开工：2026-11-18。worktree=`../war3rs-w25`（私有 index + 独立 target dir）。
基准哈希班前实测：War3.exe `487622df…` / Game.dll `e04d1716…` 吻合 EVIDENCE 基准表。

总目标：melee 对局从「main 码 1 跑通」推进到「完整开局可玩链」——创建/采集/生产/
建造/攻击/死亡/腐化/迷雾/触发事件全链证据闭合 + 三图 headless e2e 对拍绿。

撞面声明（本窗）：主域 world_runtime/*、battle/*、netcmd、replay、
render/{selection_circle,ground_pass,viewport_station,vstream_station,world_coords,camview}；
禁触 glue 菜单面与 render/{anima,model3d,submitband,frameui}（菜单循环在途）。

## DoD 状态（2026-11-18 开工基线）

| 项 | 内容 | 开工基线 | 状态 |
|---|---|---|---|
| B1 | melee 116 名闭合度（e0269 刀10 台账） | **Armed=91/Unsupported=25/NotInTable=0**（刀10 基线 80/36 → 刀11..14+w8 净增 11） | R1 取证+R2 消费 |
| B2 | E-0264 残面：血条/队色/影子+队色索引未决④ | 选圈+腐化已落码；血条偏好域/队色总装 16+16/影子位 0x100 在档未消费；未决①③④是取证缺口 | R3+ |
| B3 | E-0256 建造进度/完成段 | ②④已闭（增补段二）；未决①（槽写入/推进站 6f3da830 未 dump）③（完成落位/农民释放未见） | R4 |
| B4 | E-0250 G1..G12 取证清单逐项 | 12 项全在档（ev-motionchain 任务档） | R5 |
| B5 | 攻击包生效站 FUN_6f6620e0 定谳 | 体未档（w10 未决⑤′，caseD_1 承伤前置，dt==0x2 攻击护甲生效站最大嫌疑） | R6 |
| B6 | JASS 沿留：TriggerEvaluate 两体+事件注册族 | FUN_6f278bb0（单条件求值）/FUN_6f039860（算子取）体未取（E-0211 M①）；P② kind↔ctor 映射未闭 | R6 |
| B7 | 录像回放全流：E-0219 未决③ 0x10/0x22 schema | u2 0x22 体=5B 由真档周期性强制、体未逐句；u1 读宽/批缓冲；u6 块 0 族文法 | R7 |
| B8 | 三图 e2e headless N tick 全链 journal 确定性对拍 | 待 B1..B7 面闭合度提升后收口 | R8+ |

## B1 残 25 名分类（2026-11-18 审计实测 + 全库查重）

契约级已在档（纯消费即可臂）5 名：
- CreateBlightedGoldmine 0x6f1dd900（e0253 §3 全链：player 门→缺省朝向 0.01746→工厂同体+能力施加）
- UnitAddItemById 0x6f1fa700（e0253 §3：位置读→6f63a040 创建→双门→[item+0x20]|=0x100→句柄；CItem 深域沿留）
- IssueTargetOrder 0x6f1e96a0（e0253 §3：串查 FUN_6f1f1900 miss→0→核 FUN_6f1e96c0 未逐）
- SetBlightLoc 0x6f1f3f80（e0253 §6 表：player+loc 双门→slot byte→FUN_6f472160 写方未逐）
- RecycleGuardPosition 0x6f1f2980（e0253 §5：unit 门→FUN_6f892d20 AI 域后置）

体级缺口 16 名（R1 批量 job）：
- Dialog 族 5：DialogAddButton 0x6f1df9a0 / DialogAddQuitButton 0x6f1df9f0 / DialogCreate 0x6f1dfa60 / DialogDisplay 0x6f1dfb70 / DialogSetMessage 0x6f1dfbe0（邻带 0x6f1df9a0..0x6f1dfc40）
- 限时文本 2：DisplayTimedTextFromPlayer 0x6f1dfd90 / DisplayTimedTextToPlayer 0x6f1dfe70（邻带）
- 锦标赛 3：GetTournamentFinishNowRule 0x6f1e5ae0 / GetTournamentFinishSoonTimeRemaining 0x6f1e5b10 / GetTournamentScore 0x6f1e5b40（邻带三连）
- 作弊门 2：IsNoDefeatCheat 0x6f1e7fb0 / IsNoVictoryCheat 0x6f1e7fe0（邻对）
- TimerDialog 2：TimerDialogDisplay 0x6f1f8de0 / TimerDialogSetRealTimeRemaining 0x6f1f8e00（邻对）
- 杂读 5：CripplePlayer 0x6f1df100 / CachePlayerHeroData 0x6f1da970 / GetLocalizedHotkey 0x6f1e31a0 / GetPlayerStructureCount 0x6f1e40e0 / GetPlayerTypedUnitCount 0x6f1e4230

AI 域分类 1 名：StartMeleeAI 0x6f1f8150（E-0172 注册锚在档，体后置——job 附带分类）

callee 补体 3（解锁真消费）：FUN_6f1e96c0（IssueTargetOrder 订单下发核）/ FUN_6f472160（SetBlightLoc blight 写方）/ FUN_6f892d20（RecycleGuardPosition AI guard——判桩）

辅助域证据：e0266（CripplePlayer=视野暴露/CachePlayerHeroData/作弊门=AllowVictoryDefeat 读侧/GetPlayerStructureCount=Σ同盟含 not-defeated 门变体/GetPlayerTypedUnitCount=关键建筑族{townhall,greathall,treeoflife,necropolis}——脚本侧语义在档，引擎体待 R1）。

## 轮次日志

### R1（2026-11-18）B1 残 25 名·体级取证班（E-0278）——已收班

- 查库：25 名逐名 grep docs/evidence/ 全文；e0253/e0266 命中 5 名契约级（不走 job）。
- 认领：E-0278（b865e266 先提交占号；并行窗守规让号取 E-0279/E-0280）。
- job a（25 pseudo+5 邻带锚）/b（4 asm 补空体+16 一层下核体）/c（goldmine
  288B+锦标赛状态读+作弊解析器）三批零 isError；d（作弊解析器指令探针）
  共享桥冷排队中——未决①沿留。
- 四体块界未定义（伪码 asm 双空）走**字节面手解**：锦标赛双读=ctx 键
  0x80302/0x80301 门形+[事件+0x20] 载荷；作弊门=flags 字节+4 bit0x40/0x80；
  goldmine 'ngol' fourCC 字节钉值（e0253 形吞收口）。

### R2（2026-11-18）B1 消费刀——25 臂全落，**审计 116/0/0（B1 计数归零）**

- tick_exec 25 臂：真实现 17（dialog 记录域×5/限时文本×2/锦标赛双读挂
  ctx_event_key/作弊门×2/TimerDialog×2/cripple 掩码/hotkey/goldmine/
  IssueTargetOrder）+带证据结构化拒 8；DIALOG/BUTTON_HANDLE_BASE 新分域。
- 验收：tests/melee_e0278 8/8+审计 Armed=116/TableUnsupported=0/NotInTable=0
  （91/25 基线）；全量 war3rs.ps1 test **2630/0**+build exit 0（5 警告全为
  在档基线族——motion_chain/unit_decay 他窗文件，本刀零新警）。
- 登记：e0278.md（含消费注记）+e0269 消费注记六（台账终态）+EVIDENCE 索引
  行（274 条）+E-0269 增补 token+TRACKS 挂号行。
- B1 达成 DoD（计数归零）；后续深化=逐拒面域取证（E-0278 未决①..⑤+
  [player+0x2d0] 计数器写方面/Score visitor/AI 域）。

## 事故与坑（本窗累积）

- w23/w24 均为并行窗在途（w23=菜单 drawpass、w24=audio-asset ledger）；本窗=w25。
- 误 cp 到 w24/.cargo/config.toml 一次——实害为零（内容与 HEAD 等价，仅 eol 噪声）；教训：多窗路径操作先验归属。
- .cargo/config.toml 为入库文件，独立 target-dir 用 Edit 合并进既有 `[build]` 表（勿 printf 追加——TOML 重复表定义炸 cargo）。

### R3（2026-11-18）B2 E-0264 残面消费刀——已收班

- 面③ 队色总装 render/team_colors（16 全谱+皮肤覆写+装载分流+关系色键）
  ∥面④ 影子域 render/unit_shadow（偏好位 0x100 双支+影态哨兵+复位表）
  ∥面② 血条语料锚 9+9（偏好域写面=prefs 0x2b 在库）。
- 语料发现：影子族 85=四档生效清单并集（war3.mpq 单档 74——探针口径
  证合）；TeamGlow 独立目录（与选圈交叉锚同形）。
- 验收：team_shadow_e0264 8/8+全量见下；B2 DoD 收口（未决③④=取证候选）。

### R3 落库事故与修复（2026-11-18 深夜——第四起 CAS 竞速+一次陈旧基分叉）

- **现象**：R3 CAS 撞第四次竞速；rebase 中 EVIDENCE 冲突未解完时回退脚本
  误把 mid-rebase tip（菜单 D1 重放 e831be72）CAS 上 main。图谱核查=他窗
  更早从陈旧基（e07ebe69）分叉落库，已把菜单 D1+我的 E-0278 刀一起挤出
  main 祖先链（main 缺我 +696 行）。
- **修复配方**：图谱定位（merge-base --is-ancestor 逐 commit 验在链）
  →完成 rebase（冲突=索引计数行 278/277→279 并集；行区双方自动并）
  →终树四套件快验+全量 2697/0→CAS（再撞一次→再 rebase 零冲突→快验
  3 套件→CAS 成 d1306ee8）。
- **配方沉淀**：①CAS 回退分支绝不 update-ref mid-rebase tip——rebase
  成功（"Successfully rebased"）后才许 CAS；②CAS 后必验
  `merge-base --is-ancestor <我的提交> main`（内容在链确认——防他窗
  同型事故静默丢刀）；③多窗极端活跃期（几分钟一刀）全量 test 期间必被
  超车——快验+CAS 与全量+CAS 交替使用。

### R4（2026-11-18）B5/B6/B3①+E-0278 未决①② 小批取证——已登记

- job e0278e-parity-gaps（11 调用零 isError）→ 四档增补（e0257 B5 重构/
  e0211 M① 闭/e0256 未决①闭/e0278 未决①②闭）。
- 关键定谳：FUN_6f6620e0=能力带 0x1b..0x29 查询派发体（B5 护甲生效站
  =能力 vt+0x154 族面）；kind∈{2,6}=AND 聚合（M①/E-0269 双向直证）；
  槽写入站 6f3da830 全式（+0xa4 槽/+0x9c 旗/+0x11c 第二队列）。
- B5=销案重构（收窄不定谳）；B3 完成落位③/推进站沿留；消费侧=R5。

### R5（2026-11-18）B4 G 清单取证班（E-0284）——已登记

- job e0284a（11 调用零 isError）：G1 clamp 全式/G2+G5半（锚域 +0x68/
  +0x6c 写方）/G3 全尸 raw/G4 双体/G7 键分发闭/G9 双 setup（AGILE tag
  锚对）/G10 半闭（vt+0xe4=渲染位置同体——速度假说对位失败）。
- 沿留：G6/G8/G11（探索型）/G12（归 B7）；消费刀=后续轮（G3 逐句+锚域
  接线+预步旗标）。

### R6（2026-11-18）B3 完成落位探查——入队方闭环，完成站沿留

- job e0256f：入队路径闭环（6f3da830 callers=6f3eeec0 扣账站）+尾调
  =通知/UI 刷新+门双体定谳；完成站=+0x324 虚槽+模板墙静态不可达（12
  事件类 callers 空）；字节搜索批 e0256g（call [reg+0x32c] 四形）在途
  ——桥冷排队，产出回后 R6b 补录。
- B3 状态：未决①全闭+入队闭环；③完成落位沿留（消费侧=完成事件经
  显式输入承载已在 production.rs）。

### R6b/R7 投递事故（2026-11-19 凌晨——--calls 误用毒丸打死共享驱动）

- **根因（本窗责任）**：`rea-job.mjs --calls` 实参应为**裸 calls 数组或
  单调用对象**；本窗两次传整 job JSON（{name,subject,calls}）→CLI 包成
  `{calls:{…job…}}` →驱动 `for (const c of job.calls)` 抛 TypeError
  崩溃→重启→再崩（毒丸文件滞留队列）——16:22 起共享桥反复冷死，堵全
  部窗 REA 作业（累计 16 件）。
- **修复配方**：①`driver.log` 尾部定位崩溃栈；②逐 pending JSON 验
  `calls` 数组性（python glob 校验）锁定毒丸；③**原地重写为正形**
  {name,subject,calls:[…]}（保队列位）+正规 job 文件入 evidence/jobs；
  ④`--warm` 暖桥排空。**教训：--calls 只传调用数组；整 job 走 job 文件
  路径。**
- e0278d（作弊解析器）/e0256g/e0219g 三件=--calls 误用族，e0278d 已被
  早前驱动消化或覆盖（无 out 件=未取得证据如实沿留）。

### R7（2026-11-19）B7 录像泵三体入库——已登记

- job e0219g（open_binary 头+3 体）：6f30bac0 记录链装填全尸/6f30ade0
  走查事件分派 pseudo+asm/6f30fbb0 记录对象 ctor 五域定谳（刀16 记录
  对象闭合）。消费=replay 走查器全流解锁（归 replay 写码窗后续刀）。

### R6b（2026-11-19）vt+0x32c 搜索命中——完成站候选×2

- job e0256g（四形 search_bytes）：call [eax+0x32c] 恰 1@0x6f39c954（6f39c*
  泵带）/mov [ecx+0x32c],0 恰 1@0x6f250174（trigger 域）。容器解析
  e0256h 在途。

### R8（2026-11-19）B8 三图 e2e v1——melee 双图全绿

- `tests/melee_parity_e2e_b8`（纯测试零 src 例外：tick_consumers 到期
  批修复——period==0 退化节点同批无限环→每节点每步至多一 fire 批形状，
  引擎 0 周期跨步行为未证=沿留注记）。
- 三面：melee 双图 main 码 1+开跑站（F3 三站）+120 帧（25ms 步→1.8s
  游戏时）驱动 fire>0+game_ms=1800 钉值；双跑 digest 全等+跨图互异；
  DotA=env 门控深跑（B8_DOTA=1——巨脚本双编译不入套件预算）。
- **驱动接通修复链**（本窗三连发现）：①命令缓冲信用（command_chain_step
  恒供 50B=实时节拍，worldclock_e0231 先例）；②speed 1/1 ctor 位形
  （WorldEntryChain::new 已设——无需手改）；③到期批收集。
- **未决①（B8 v1 边界）**：bj 2.0s 启动补检动作环 fire 后挂起（某 JASS
  loop 出口 native 返回面分叉嫌疑）——窗口上界=2.0s 前（120 帧=1.8s），
  定位归下一轮（插桩 fire handler 落点）。
- 验收：b8_melee 1/1+b8_det 1/1（dota 门控 skip）——全量见收尾。

### B8 未决①精化（2026-11-19 凌晨——动作链定谳+矛盾点）

- **2.0s 臂动作链定谳**（e0266 blizzard.j 摘要 L9614）：
  `TimerStart(CreateTimer(), 2.0, false, MeleeTriggerActionAllianceChange)`
  →`MeleeCheckForLosersAndVictors`+`MeleeCheckForCrippledPlayers`——逐玩家
  `MeleeGetAllyStructureCount`（→**GetPlayerStructureCount=E-0278 拒面**）
  /`MeleeGetAllyCount`（→PlayersAreCoAllied+bj_meleeDefeated 数组）。
- **矛盾点**：拒面=VmError 应**中止**动作环（非挂起），实测=挂起——嫌疑
  收窄到**车道 fire/重入排空的错误路径**（0x15 尾排空遇错误态的再入环/
  帧栈残留重执行），非 JASS loop 出口分叉。定位刀=读 tick_exec 动作环
  错误路径+重入队列（下一循环首选）。
- e0256h（vt+0x32c 容器解析）：三次暖桥均被环境压死（多窗编译并发挤
  内存），job 在队+已入档——下次成功暖桥自动产出，回报后补录。

### B8 未决①销案（2026-11-19 凌晨——幻影勘正+完全体）

- **勘正**：早记「2.0s 动作环 fire 后挂起」=**编译竞争假象**（多窗并发
  下 lib 全量重编 5-10 分钟，测试进程挂的是编译不是运行）。真 bug=
  period==0 同批无限环——tick 到期批修复已收口。**200 帧穿火窗实测
  0.09s 全绿。**
- B8 升级完全体：默认 200 帧（3.0s 游戏时含 2.0s 火窗）+`alliance_
  check_rejected` 断言（journal TimerHandlerRun→Err NativeUnsupported
  {GetPlayerStructureCount}——**2.0s 补检动作环真实执行至首拒面的运行
  期直证**）。3/3 绿。
- 台账口径：B8 v1=melee 双图全链（main 码1→F3 开跑站→200 帧驱动→
  补检动作环至拒面）+双跑确定性+跨图互异；**B8 v2 前置=拒面解锁**
  （[player+0x2d0] 计数器写方面——已入下一取证清单）。

### R9（2026-11-19）B8 v2 前置=计数容器安装源定谳+e0256h 销案

- e0278f/g/h 三小批：player 带 +0x2d0 唯一写方=CPlayerWar3 ctor
  0x6f2387b0（容器安装源）；+0x54/+0x58 增量写方=沿留（下轮从 ctor
  邻带反查）。e0256h=网命令 ctor 误配销案；真站 0x6f39c954 未定义体。
- **毒丸根因闭合**：--calls 族第三件=e0256h 自身（前两件修复时漏网）
  ——修正后 --warm 排水 19 件全清（全场 REA 恢复）。

### R10（2026-11-19）计数器写方全解+GetPlayerStructureCount 真臂

- e0278i/j/k/l 四批：[player+0x2d0]=CTechTree（FUN_6f2013a0 ctor）；
  写方四体（GetOrAdd 分类门 bit4/bit8+211a10/21d400/20b240 计数转移）
  ——+0x54 在建/+0x58 完成结构定谳。
- 消费：TechTreeRecord 域+注入 API+真臂（分类器位义+生灭接线=显式
  供给沿留）；melee_e0278 9/9；**B8 前沿=DestroyTimer 拒面**（下一臂
  候选=E-0245 未决⑦ vt+0x5c 销毁链）。

### R11（2026-11-19）认领：E-0292 DestroyTimer 拒面·vt+0x5c 销毁槽族定谳

- 撞号核对：E-0289 菜单窗在途（d674ad72 未落 main 认领在先）→认 E-0292
  （建档前 grep 零占用）。
- 查库定界：调用形状（e0231w raw 0x6f1df790）/解析门 FUN_6f1d0dd0
  （E-0269 补记九）/槽族四成员（E-0245/E-0253 §7/E-0269 §8）在库不重投；
  真空洞=槽目标体未取（E-0245 未决⑦）+0x6f0385d0 语义冲突
  （e0178 查询/重建 vs e0211 销毁链）。
- job e0290a 计划：①FUN_6f1d0dd0 体；②0x6f0385d0 asm+FUN_6f108da0/
  FUN_6f10aa60 体；③dword d085036f vt 表引用扫描；④0x6f1df790 asm。
- 消费：槽族定谳后 DestroyTimer 臂解锁（同策或体级按证据定）+
  melee_parity_e2e_b8 推进至下一拒面。
- 同班刀2：E-0284 G 清单消费（G1/G2/G4/G7/G9/G10）——纯消费零新 job。

### R11（2026-11-19）E-0292 DestroyTimer 拒面定谳班——取证收口

- 撞号核对：E-0289 菜单窗在途（d674ad72 认领在先）→认 E-0292
  （3011de02 保号）。
- 查库定界：调用形状（e0231w raw）/解析门（E-0269 补记九）/槽族
  四成员调用形状在库不重投；真空洞=槽目标体+0x6f0385d0 语义冲突。
- 14 批零 isError 全链定谳：**vt+0x5c=延迟关系解除请求登记槽非
  立即销毁**（Destroy*=解析门三重静默门→尾跳槽23=0x6f0385d0 薄壳
  →0x6f10a830 登记 CSiRequest<VPrRelation> 一次性幂等）；槽23
  继承三表直证（CTimerWar3/CForce/CRectWar3 RTTI 名串→槽22→
  反搜法）；四档勘误（e0211 M③/e0245/e0253 §7/e0269 §8）；
  RTTI 方法学（COL 绝对地址+vt[-1] 无 COL）。
- 消费：DestroyTimer 臂=destroy_requested 一次性旗标（不立即
  除名；泵沿留未决①）；DestroyGroup/RemoveLocation 先例=勘误
  候选（立即 remove 时序分叉）归下刀对齐。

### R12（2026-11-19）E-0284 G 清单消费刀——六面落码

- 纯消费零新 job（R5 取证材料=e0284.md+摘要 asm 权威）。
- 落码面：G1 clamp 位级公式+两臂五连/G2 步进锚域（MotionComp 新域
  anchor_current）/G4 预步双体（prestep_detach+ensure_scheduled，
  sched_link 新域）/G7 键分发形/G9 装载双 setup/G10 vt 槽钉。
- G1 负值向量实测勘正：符号保留同缩放（−1.0→−0.03125）非「负号洗除」。
- 验证：motion_g_e0284 8/8+motion_chain 3/3+unit_cmdexec 6/6。
- B4 DoD：G1/G2/G4/G7/G9/G10 落码待验；G3 逐句+G6/G8/G11 沿留。

### 收刀（2026-11-19 w25 续班 R11+R12）

- 三提交：3011de02（E-0292 认领保号）→f611c651（E-0292 定谳+消费
  41 文件）→e53bd2e1（E-0284 G 六面消费）→22379131（拒面样本退役
  涟漪修复）。
- 验证：全量 `war3rs.ps1 test`（powershell 调）exit 0；workspace
  cargo test **2722 passed/0 FAILED**（271 套件行 ok；基线 2712+本班
  +10）。
- 函数带纪律：e0290 14 job 全在声明带（0x6f26/0x6f1d/0x6f10/0x6f03
  函数带+0x6f93..0x6fb0 数据区扫描）；E-0284 消费零新 job。
- 坑：①cargo fmt -p 带文件参仍整 crate（第三次复发—— victims 25 文件
  全还原，本刀改用 rustfmt --edition 2021 直调）；②war3rs.ps1 必须
  powershell 调（bash 直跑 BOM 炸）；③后台 tail 截统计（验收数字须
  另行汇总）。

### 落 main（2026-11-19 w25 续班收口）

- **让号实录**：E-0290 原认领（w25 私有 3011de02）→他窗渲染 D2 面
  0a0fab6b 08:24 先落 main 保号（HMATERIAL 材质域）+E-0291 被占
  （7d6be922）→按「先提交保号、后到让号」让至 **E-0292**；jobs/raw
  文件名循 E-0120 先例保留 e0290 前缀（e0292.md 让号注记在档）。
- **落库**：五提交（3011de02 认领→f611c651 定谳+消费→e53bd2e1 E-0284
  消费→22379131 涟漪修复→473af5b9 让号收口）在撞号后以**重放终态法**
  合并为单提交 0b3f89ec（基=a4ca4552；EVIDENCE 冲突=他窗 0289/0290/
  0291 行∪我方 E-0292 行+计数 288）；快验 5 套件绿后 CAS 一次通过
  （pre=a4ca4552→post=0b3f89ec），merge-base 双向验证零丢刀。
- **下一轮入口**：B8 前沿=GetPlayerTypedUnitCount 拒面（E-0278 面⑥：
  FUN_6f1c2870 类型名查+FUN_6f215f40 类型树递归计数体——取证+TechTree
  消费接线）；DestroyGroup/RemoveLocation 先例=立即 remove 勘误候选
  （E-0292 登记在档）归下刀对齐。


### R13（2026-11-19 w36 开窗）B7 判读刀——bac0 typed 分派定谳+E-0219 未决③收口

- 判读刀（零新 job 起点）+补证三小批（e0219h2 19 调/h3 9 调/h4 3 调，
  全 JSON 数组零 isError；jobs/raw/探针/摘要入 evidence/）。
- **勘误一（极性倒置）**：bac0 装载循环=装完一条 0x1f（含尾）退出、
  0x1e 与非 0x1f 记录续读（asm 0x6f30c075 TEST ESI,JZ 回边钉定）；
  ade0 走查侧在 0x1e/0x1f 处理完后 break——装载/走查两级极性分别钉定。
- **勘误二（文法以偏概全）**：bac0=typed 子码分派（跳表 0x6f30c0fc），
  N u16 帧文法仅 0x1e/0x1f；typed 读器全表逐型定谳（0x10/0x16/0x17/
  0x19/0x1a/0x1b/0x1c/0x20/0x21/0x22/0x23/0x2f）；default=消费 1B。
- **0x22=[len u8≤0x60][data] 缓存回声记录**（写侧=CDataStoreCache<97>
  →FUN_6f2feb10；读侧全消费校验=CNetObserver::ParseError）；
  **0x10=游戏创建记录**（CNetEventGameCreate+POOL/NONE 态机）。
- 真档全流对拍判读闭：runA 组 723/0x22×722、A2 1420/1419、A3 1387/1386
  ——与 E-0230 增补 6 登记计数逐一闭合；探针双跑同哈希 d8c4897a…。
- 登记：e0219.md 增补节+索引行+摘要 e0219h-typed-dispatch.txt。

### R14（2026-11-19 w36）B7 消费刀——走查器全流解锁+ReplayPlayback 全流对拍

- replay.rs：next_load_group 极性勘误落地+typed 记录族装载
  （typed_read/cstr_len/blob_u8/blob_u16 定界族；LoadGroup.others）；
  PlaybackStop::UnprovenRecord 收窄至 0x30/0x31（元素读器未证不猜）；
  cap 越限=EOF 哨兵止流并入 Truncated。
- replay_driver.rs：typed 直方图入 PlaybackSummary（typed_records）；
  with_start 缺省 0=全流回放（块 0 前缀可走查）；模块文档极性同步。
- 测试：replay_playback_e0214 8/8——真档三档全流（组数/直方图/尾截断
  终局对拍探针）+全流双跑 journal+summary 逐字节等值+合成向量极性重导
  +typed 定界向量（0x10 全文法/0x1a/0x22 cap 越限/0x30 止步）。
- 「单组一帧即止步」退役；melee_parity_e2e_b8 基线随全量回归核对。


### R15（2026-11-19 w36）B8 面⑥——GetPlayerTypedUnitCount 真臂+补检环全通

- 判读：体在库复用（e0278b 三体）+补证一小批 e0278m（7 调零 isError）。
- **FUN_6f215f40 递归计数 asm 定谳**：per 节点=旗选域和（bit0→+0x1c
  互斥 else bit4→+0x28；bit1→+0x20；bit2→+0x24；EAX=子树和）；bit5 停
  子递归；子项=config 子列表同旗；bit3→第二族逐项**旗|2**。6f04f110=
  fourCC→cstring（调试名，非迭代前置——勘正 e0278b 判读）。
- 消费：tick_exec 三显式供给面（typed_unit_names/children/second_family
  ——objdb U-D1 沿留同策）+字面量串表接线（两 VmSession 站点）+
  typed_unit_count 递归+native 真臂；melee_e0278 11/11。
- **B8 前沿里程碑：2.0s 补检动作环全通无拒面**（b8 双图 frontier=None，
  断言=防倒退闸）。登记：e0278.md 增补+索引行+E-0278m job/raw。


### R16（2026-11-19 w36）E-0292 勘误对齐——槽族延迟请求形全齐

- DestroyGroup/RemoveLocation 臂改判：destroy_requested 一次性旗标
  （幂等静默）不立即除名容器（真回收=请求泵沿留未决①；已请求对象
  后续操作仍命中=泵未跑行为）；GroupRecord/LocationRecord 加旗标域
  +groups() 读面。jass_enum_rng_e0269 两测翻转 19/19；melee/e2e 复跑绿。
- 登记：e0292.md 消费注记二+索引行。


### 收刀（2026-11-19 w36 对局纵深窗）

- 三刀落 main：e8031df2（B7 判读+消费双刀——E-0219 typed 分派定谳+
  未决③收口+极性双勘误+走查器/ReplayPlayback 全流解锁 2781/0）→
  25c72b1c（B8 面⑥ TypedUnitCount 递归计数真臂+**补检动作环全通
  里程碑** frontier=None 2782/0）→ 53089685（E-0292 槽族延迟请求对齐
  2782/0；两次 rebase 撞 w34/w35 在途提交零冲突）。
- 取证账：补证四小批全 JSON 数组零 isError（e0219h2 19 调/h3 9 调/
  h4 3 调/e0278m 7 调）；判读起点全在库复用（e2219e 98d0/e0219d16
  abc0 asm/e0278b 三体）——查库先行纪律执行。
- 坑复发×1：heredoc/内联双引号反引号 bash 吞字（e0292.md 尾段被
  command substitution 削——当场发现修复；配方=一律 Write 脚本）。
- 沿留（下一窗入口）：B7 u9（Cache<97> 内容生产方→Recorder 0x22
  回写接线）/u8（0x30/0x31 元素读器 6f83eaa0/6f83eac0）/u10；B8 补检
  环全通后下一推进=延长 e2e 帧窗或深局 native 面；备选 E-0284
  G6/G8/G11/G12（w25 声明带）。


### R17（2026-11-19 w36 续班）B7 u9/u8——0x22 载荷源定谳+typed 全表完备

- 查库先行：6f2feb10（0x22 写方）在库（e0210g）；6f304920=写 dword 已谄
  （E-0231 事实G）；FUN_6f3130c0 摘要在档（E-0231）。
- 补证两小批（e0219i 6 调/e0219j 5 调零 isError）：98d0 尾段 asm 直证
  **0x22 载荷=[env+0x1c64] dword LE**（LEA EDX,[ESI+0x1c64]→6f304920→
  cache<97> 读回→6f2feb10）；env+0x1c64=**FUN_6f3130c0 回合哈希**（五项
  rotl3 折叠 asm 全解——desync 哈希）；u8 收口：0x30/0x31=计数数组族
  （6f83eaa0/eac0/d680 定谳）。
- 登记：e0219.md 增补二+摘要七节+索引行（u8u9 闭）。

### R18（2026-11-19 w36 续班）B7 消费——typed 全表完备+0x22 回写

- replay.rs：0x30/0x31 typed 读器（count_header/elements_0x30_len/
  elements_0x31_len）——**UnprovenRecord 止步面退役**（PlaybackStop 仅
  Truncated；typed 分派 0x10..0x31 全型+default 零未证面）。
- Recorder：**push_round_hash(hash)**——0x22 回声写方（[0x22][04]
  [hash LE]，块宽自动封同 push_frame）；哈希=宿主显式供给（引擎
  6f3130c0 五项=运行期域，公式在档）。
- 测试：replay_playback 8/8（0x30 计数数组/0x31 定长数组向量替换旧止步
  断言）；replay_record 7/7（+recorder_round_hash_echo_true_form：三周期
  11B 逐字节锚+typed 走查读回组形）——真档主流 [1f|02 00|6d 00][22 04
  hash] 产品复刻闭合。


### R19（2026-11-19 w36 续班）Recorder 块 0 typed 前缀写方——真档对齐收口

- 纯消费（R17 typed 全表的写侧对偶）：push_game_create（0x10 十一域）/
  push_slot_blob（0x19）/push_typed_dword（0x1a/0x1b/0x1c）+
  InvalidTypedBody 门面（cap/NUL/子码域外）。
- replay_record 8/8（+block0_typed_prefix_true_form：首组形态+字节锚+
  四门面）；全量 2792/0。
- E-0214 沿留「Recorder vs 真档 0x10 实锤」面退役；块 0 字段业务名
  未定名=沿留。


### 收刀（2026-11-19 w36 续班）

- 两刀落 main：47913a78（R17/R18——0x22 回合哈希定谳+typed 全表完备+
  push_round_hash 回声写方 2791/0）→489dd345（R19——块 0 typed 前缀
  写方=真档对齐收口 2792/0；一次 rebase 撞 w34 edfa29c8 零冲突）。
- **B7 四件齐**：走查器全流（前节）+typed 分派全表（UnprovenRecord
  退役）+0x22 回声+块 0 前缀写方——E-0214 沿留对合面全退役。
- 取证账：e0219i 6 调/e0219j 5 调零 isError；查库先行（6f2feb10/
  6f304920/6f3130c0 摘要均在库——判读零重复）。
- 坑：补丁脚本无缩进锚+模块级项误入 impl（现场定位修复——配方=锚带
  缩进+两级插入点分离核验）。


### R20（2026-11-20 w43 开窗；开局误入 w40 worktree 与资产窗撞面——文件零交叠经备份-还原-迁移撤离，本窗定驻 w43）E-0284 增补二——G 清单十二项全处置收口

- 开窗：w40 worktree（预建 HEAD=b195b373=main）；任务书阶段一/二
  （B7/B1）经查库确认已被 w25/w36 收口——本轮入口=阶段三残件
  E-0284 G6/G8/G11/G12+G3 逐句。
- 判读（零新 job）：G3 全尸（e0284a raw call3 20868 字符）勘正=
  **FUN_6f651920=AUPlacement 放置批量体**（尾部调试名钉定；e0250
  「stop→复位站行为带」期待作废）；新事实 0xd0012 订单+
  FUN_6f67e640/6f662bf0 绕队列直执行+三轴阈值轴数计数+返回码族。
- 取证两小批（e0284b 10 调/e0284c 10 调零 isError）：**G8 定谳**
  （FUN_6f6b2480：[this+0xb4] 计数递减→归零/门关/到达双门/目标
  miss→vt+0xa8 终局；否则 FUN_6f6b6700 再施加=装载首施加同体；
  ⑰ FUN_6f52d670=AGILE 借出包装）；**G10 vt+0x118 定谳**
  （FUN_6f66b120 混合双域读出器：+0x228/+0x22c 双域+GetOrAdd
  （FUN_6f46f440 E-0253 同原语）覆写+0x1fc==0x20∧0x280&0x20 位门
  二选一）；**G6 销案**（观察者对=+4/+0x10 内嵌 CObserver 各调
  vt+0x10〔FUN_6f30ada0 asm 补证+E-0231af vftable 0x6f95651c 互证〕；
  装配方=E-0229L FUN_6f3119c0+0x6f30ed20 在库零新取证；附带负观察
  FUN_6f306e60=per-player 记录构造非 G6 目标）；**G11 负观察**
  （bit31 写方 OR×6+BTS×6 十二形全库零命中 complete=单队列承载
  维持）；**G12 销案归 netcmd 域**（wire 形 [word,dword×3]=E-0210
  刀18 在库；发侧域语义=e0210 未决⑥′；运动链不接 0x10 维持）。
- 消费：motion_exec 增补二节（deferred_step/DeferredMotionState/
  DeferredOutcome/vt118_mixed_read/Vt118Inputs+CUNIT_VT_118 注释）
  +motion_chain 五注记（FN_DEFERRED_BODY/WRAPPER 两锚+G3 引用勘正
  退役+G8 终局口径+G11 单队列注记+UnitOrderBandPending G6·G12 口径）
  +world_entry MemberA 位形注记。
- 验证：motion_g_e0284 **10/10**（+g8 四支+g10 五向量）+motion_chain
  3/3+unit_cmdexec 6/6+entry_cmdqueue 5/5+evidence_index_format 5/5；
  全量见收尾。
- 登记：e0284.md 增补二+索引行（状态→契约闭合）+TRACKS 收口行+
  jobs/job-e0284b/c+raw 两件（8f6c7b60…/01d7a509…）+摘要
  e0284b-g2-g12-closeout.txt。
- 坑×2 复发当场修：①rustfmt 单文件直调仍重排文件内既有非 clean
  段（motion_chain/world_entry 还原重做编辑，最终 diff 四文件全净）；
  ②bash 内联反引号吞字（e0284.md 追加段——Write 脚本配方重写）。
- 下一轮入口：攻击链 w10 八项（未决④ case 判读=dump 在库零新 job
  起步）/E-0256 完成落位③（真站 0x6f39c954 未定义体）/B8 深局
  native 面。

### R20 事故：开局误占 w40 worktree 与资产窗撞面（2026-11-20 01:05 撤离）

- **现象**：开工时 w40 已存在且 HEAD=b195b373 干净无 plans 私有标记，
  判为预建空树占用；01:03 git status 发现 render 域 modified/
  untracked（anima/scene_lights/e235 jobs，01:02 仍在写入）+git log
  --all 见 e95861c5「w40 R1」/cb91e62b「w40 R26」他窗提交——w40 实为
  资产窗（E-0235/E-0297 面）活跃 worktree；w41=世界渲染窗/w42=菜单窗
  同期在途。
- **处置**：本窗 13 文件（motion 域+docs/evidence e0284+台账）与对方
  render 域零交叠——D:/Temp/w40-evac 全量备份→w40 逐一 checkout/
  rm 还原（对方 index 干净未 add，零误伤）→主树 worktree add
  ../war3rs-w43 --detach 498f7e92+Junction→迁移（共享文档 EVIDENCE/
  TRACKS 在 w43 版重放编辑，其余直接覆盖）→五套件复验绿。
- **教训**：开工建树前必须 `git worktree list`+抽查目标树
  `git log --all --oneline -- <树路径>` 的他窗提交痕迹（干净 HEAD
  ≠空树——并行窗可能在 rebase/落库间隙）；plans 目录无本窗台账不
  足为凭（对方台账在别的文件名）。

### R21（2026-11-20 w43）E-0257 增补一——Execute case 全谱+效果六槽消费

- 判读（零新 job）：`_dump/e0257-atk/6f476f80.txt` case 全谱——
  **引擎序勘正**（掷算+伤害包在 switch 前恒发〔default 亦然〕，
  caseD_1 只做 miss/弹道/应用门/承伤）；case 4=param_1 恒 1；应用门
  FUN_6f6620e0=第七槽 vt+0x154。
- 补证一批 e0257g（19 调零 isError）：效果六体同构=能力带
  0x1b..0x29 六槽查询派发（槽 0x13c..0x150）；回退六体同构=效果
  对象重挂+引用转移；**沿留①勘正**（五换算体=Str/Agi/Int 属性
  加成非通道换算——名串 StrAttackBonus 等直读）；挂接链收窄
  （Execute callers 两站：6f47ce80 已档+6f4eded0 新站）。
- 消费：attack_chain E-0257 增补一节——ops 序勘正落地
  （DamageRolled/PacketBuilt 前移 switch 前）+WeaponBranchUnsupported
  →EffectDispatched/EffectBranch 骨架（深域结构化拒）+
  EFFECT_CASE_SLOTS/APPLY_GATE_SLOT_154/ATTR_BONUS_KEYS/
  attr_bonus_anchor/EXECUTE_CALLERS+missile_flag 输入门（case 4 恒
  投掷直证）。
- 验证：attack_chain_e0257_e0247 **17/17**（+三新向量：槽表/名表/
  挂接锚、case4 恒投掷+旗门、handled 供给臂；T2 效果臂断言翻转+
  伤害包前置断言）；战斗域回归 receive_damage 19+damage_native 12+
  battle_state 6+death_source 5+combat_rules 11 全绿；全量见提交。
- 登记：e0257.md 增补一+索引行+TRACKS 行+jobs/raw（efa87877…）+
  摘要 e0257g-atk-case-closeout.txt。
- 沿留：六效果深域（装配/效果/回退三段体族逐句）/两段弹道条件差/
  6f4eded0+6f47cec0 体/可视判定段 FUN_6f47b120·6f66eb20 语义。

### R22（2026-11-20 w43）E-0256 增补七——vt+0x32c 全链定谳（完成落位③收窄）

- 三小批（e0256i/j/k 共 13 调零 isError）：块边界手解=0x6f39c8c0..
  0x6f39c980 **虚槽桩农场**（Instance Generator 模板墙实体）；
  call@0x6f39c954 所在=0x6f39c950 起 8B 转发桩（push 0→vt+0x32c）。
- 三槽值+三槽体：BuildQueue 恒 0/Queue 恒 0x2100001（语义未证）/
  Research=队首推进校验链（依赖 0xdd→FUN_6f1c3330 编排→门一 8→
  门二 9→0——返码族对齐 §4 训练门序分层）。
- **完成落位③收窄**：vt+0x32c=校验槽非完成动作体（农民释放/完成
  动作负观察排除）；真完成站沿留（四体+桩+三槽体全链已查）。
- 消费：production_queue 增补七节（FN_VT32C_THUNK/
  VT32C_BUILDQUEUE_RET/VT32C_QUEUE_RET/research_advance_gate）；
  economy_harvest 17/17；全量见提交。
- 登记：e0256.md 增补七+索引行+TRACKS+jobs/raw 三件+摘要并入增补节。

### 收刀（2026-11-20 w43 对局纵深总驱动窗三轮）

- **三刀落 main**：7a25c117→（w42 插队 rebase 后在链）/907b309e
  （E-0257 增补一 2813/0）/946b4279（E-0256 增补七 2829/0——rebase
  越他窗 w40 终记+菜单窗提交零冲突）。
- **取证账**：五小批全 JSON 数组零 isError（e0284b 10 调/e0284c 10 调/
  e0257g 19 调/e0256i 6 调+j 4 调+k 3 调=52 调）；判读起点查库先行
  （G3 raw 复用零新投/G6 销案在库/攻击 case dump 在库复用）。
- **三大定谳**：①E-0284 G 清单十二项全处置（G3 勘正=AUPlacement
  放置批量体/G8 延迟体体级/G10 vt+0x118 混合读出器/G6·G12 销案/
  G11 十二形负观察）；②E-0257 Execute case 全谱（引擎序勘正+效果
  六槽 0x13c..0x150+第七槽 0x154+回退六体+沿留①勘正=属性加成换算）；
  ③E-0256 vt+0x32c 全链（虚槽桩农场+三槽体+Research 校验链 0xdd/8/9→
  完成落位③收窄负观察）。
- **DoD 对照**：B1✓（w36）/B2✓（w25 116/0/0）/B3 残件清零或登记✓
  （本轮三面+剩余沿留全在档：六效果深域/6f4eded0+6f47cec0/真完成站/
  E-0219 u10）/B4 全量绿✓（2829/0 三次全量+melee e2e 基线在链维持）。
- 事故两起当场修：w40 误占撞窗（备份-还原-迁 w43，零交叠零误伤——
  教训已入记忆）；rustfmt 单文件仍重排既有段（还原重做编辑配方）+
  bash 内联反引号吞字（Write 脚本配方，第 N 次复发）。
- **下一窗入口**：六效果深域（装配 FUN_6f3f8xx/6f3f67x0 族+效果槽
  语义+回退逐句——e0257g raw 在库起步）/攻击挂接链 6f4eded0+
  6f47cec0 体/B8 延长 e2e 帧窗或深局 native 面/E-0219 u10
  （6f3048c0 dword 读目标=env 运行期域非阻塞）。

### R23（2026-11-20 w43 续班）E-0257 增补二——挂接链闭+六效果深域骨架

- 一批 e0257h（10 调零 isError）：**未决②挂接链闭**（到期发射体
  FUN_6f4eded0→Execute〔param_3=1〕∥订单分发器 FUN_6f47cec0
  0xd01b1 臂→6f47ce80→Execute——callers=[] 间接调用同 E-0256
  12 事件类判）；六效果深域骨架（构造器同构对+FUN_6f47efd0 六域
  拷贝+case2/3 装配体+FUN_6f3f6cc0 公共尾）；caseD_1 前置门双体
  （FUN_6f47b120 三支门/FUN_6f66eb20 目标域分派）。
- 消费：attack_chain 三常量（FN_ATK_DUE_LAUNCHER/FN_ORDER_DISPATCH/
  ORDER_DISPATCH_ATK_ARM）+挂接注记+测试。
- 沿留：FUN_6f3f6cc0 公共装配尾/FUN_6f479450 武器槽选择/case5..8
  装配族（6f3f8790/6f3f86f0/6f3f8740/6f3f6750·720）/分发器上游。

### R24（2026-11-20 w43 续班）E-0257 增补三——武器槽选择全式+装配族收敛

- 一批 e0257i（8 调零 isError）：FUN_6f479450=武器槽选择体全式
  （两槽迭代+E-0269 有效体复用+TFT 版本门+自目标双旗+门体→选中
  {slot,0}；失败码族 0xdd/0x36/0xbc）；装配族收敛（六 case=两基体
  FUN_6f3f8930+FUN_6f3f6a50·6a00+per-case 前缀域写）；FUN_6f3f6cc0
  公共尾（owner+四虚槽+FUN_6f3ff2e0）；到期发射体 callers=[]
  （计时器族间接挂接）。
- 消费：attack_chain FN_WEAPON_SLOT_SELECT/FN_EFFECT_TAIL/
  EFFECT_ASSEMBLY_BASES 三常量+EffectDispatched 注记+测试。
- 沿留：门体四体（6f68aa30/6f695270/6f6952b0/6f691240）/
  FUN_6f3ff2e0/FUN_6f68c7b0/上游间接。

### R25（2026-11-20 w43 续班）E-0257 增补四——门体瀑布+攻击域六批收口

- 一批 e0257j（6 调零 isError）：FUN_6f68aa30 位掩码瀑布门（码族
  0/0xdd/0xf/0xcd/0x72/0x5c/0x96..0x9e）；FUN_6f691240 位组装体
  （自目标大位串）；双旗体（ECX==4/∈{1,2,3,5,6}）；FUN_6f3ff2e0
  发布体；FUN_6f68c7b0 归一化。
- **攻击域六批（g/h/i/j）全链在档**：行为级落码（位组装+瀑布门
  逐句）=下一窗写码面；尾体五小件（6f690dd0/6f68a650/6f470a60/
  6f185a40/6f6a0ad0）+上游间接沿留。
- 消费：attack_chain 瀑布码族常量+注记+测试。

### 收刀（2026-11-20 w43 续班 R4..R6——攻击域六批收口轮）

- **三刀落 main**：70968098（R4 挂接链闭+效果深域骨架+**台账四次
  追加翻倍修复**〔'a'+write(t+add) 同错 2→4→8→16 份，重建 548 行
  ——配方='a'只 write(add) 或 'w' 才 write(t+add)，提交前 grep 主
  标题恒 1〕）/ce82a598（R5 武器槽选择全式+装配族收敛两基体）/
  cfb5aae0（R6 门体瀑布+位组装+发布体）。全量 2830/2831/2832/0。
- **E-0257 攻击域六批（e0257g/h/i/j 共 43 调零 isError）全链在档**：
  Execute case 全谱+六槽效果（0x13c..0x150+第七槽 0x154）+回退六体+
  属性换算勘正+挂接双路径（订单分发器 0xd01b1 臂∥到期发射体
  param_3=1）+武器槽选择全式（E-0269 有效体复用+TFT 版本门+自目标
  双旗 0x36/0xbc）+装配两基体+公共尾+**攻击允许位掩码瀑布门**
  （FUN_6f68aa30 码族 0/0xdd/0xf/0xcd/0x72/0x5c/0x96..0x9e）+
  位组装体+发布体（0x10 dt 同现）。
- **下一窗写码面**（纯消费零新 job）：位组装（FUN_6f691240 逐句）+
  瀑布门（FUN_6f68aa30 位段序）落 attack_exec/attack_chain——e0257j
  摘要即 oracle；尾体五小件（6f690dd0/6f68a650/6f470a60/6f185a40/
  6f6a0ad0）按需补证。

### R26（2026-11-23 写码窗）E-0257 增补四消费——位组装+瀑布门行为落码

- 盘点（四摘要 e0257g/h/i/j × attack_chain/attack_exec 现状——「证据已闭、行为码未落」清单）：
  1. FUN_6f68c7b0 位掩码归一化体（e0257j raw 全式）——零常量零码 → **本刀**（瀑布门 callee）。
  2. FUN_6f691240 攻击条件位组装体（e0257j raw 全式）——仅 FN_BITS_ASSEMBLER 常量+注记 → **本刀**。
  3. FUN_6f68aa30 攻击允许位掩码瀑布门（e0257j raw 全式；尾体 6f690dd0/6f68a650/6f470a60 未取=显式输入承载）——仅 FN_ATTACK_GATE_WATERFALL+ATTACK_GATE_CODES 常量 → **本刀**。
  4. FUN_6f695270/6f6952b0 自目标双旗判定体（e0257j raw 全式）——本体纯函数未转录（receive_damage 侧以布尔显式供给消费=E-0240 域，不重写）→ **本刀**（小件）。
  5. FUN_6f479450 武器槽选择体全式（e0257i raw 在库）——行为未落=**沿留**（下一窗入口；本刀瀑布门即其中游门体）。
  6. 效果装配族（构造器/拷贝体/两基体/公共尾/发布体 6f3ff2e0——e0257h/i/j raw 在库）——骨架级在档、行为未落=**沿留**（EffectBranch 红线维持）。
- 证据契约：oracle=e0257j raw 六体伪码直算；摘要数值三处勘正登记（收尾入 e0257.md 消费注记）：
  ①瀑布门位段一变体 0x9c→**0x74**（raw `(-c&0xffffffdc)+0x98`＝−36+152=116=0x74；0xffffffdc 非 ±4 对差）；
  ②位组装自目标 0x1000000 族缺变体——raw select 惯用式 m=0x1000000/b=0x1000000→真值 **0x2000000**（[this+0x5c]&0x100 位）；
  ③非自目标 vt+0x13c 同形→≠0 时 **0x2000000**。
- 结构负观察（转录注记）：归一化末项 `|原值` ⇒ uVar3=mask∧normalized≡mask 恒等 → 尾体 6f690dd0 臂+全部七位段变体值（0x74/0x96/0x9b/0x97/0x9d/0x9e）结构不可达（变体判定位皆属其位段——段 0x3000000=bits 24,25 含判定位 0x1000000=bit24；盘点初记「位段一可达」为段位图手算滑位，当场勘正）；可达返回族=0/0xdd/0x98/0x5c/0x9c/0x72/0xcd/子门值。
- 落码面（收尾补记）：attack_exec.rs 新节「攻击允许门」——
  normalize_attack_mask（FUN_6f68c7b0 八段 select 惯用式解码：m=−b ⇒
  段非空贡献 0/段空贡献 b+末项 |原值）/assemble_attack_bits
  （FUN_6f691240 自目标大位串+非自目标小位串，A..Z 无符号域检按摘要
  判读）/attack_gate_waterfall（FUN_6f68aa30：目标旗 0xf 覆写→头门
  0xdd→归一化交→七位段序+内块 0x1e 门+子门/0xcd；尾体三件显式输入）/
  self_target_flag_a4·12356（FUN_6f695270/6f6952b0）+常量锚四组；
  attack_chain.rs ATTACK_GATE_CODES 勘正收窄（14→13：0xf/0x36/0xbc 移
  注记=非本门返回，+0x74/0x98 raw 直算值）。
- 验证：attack_chain_e0257_e0247 **24/24**（+r26 四向量组：归一化段补/
  不动点/超集恒等、位组装自/非自目标+A..Z 边界、瀑布门全梯〔头门三态/
  位段序/子门三态/0xcd 三反例/内块跳过〕、双旗体）；战斗域逐套件直跑
  全绿=receive_damage 19+damage_native 12+battle_state 11+combat_rules
  6+death_source 5+trigger_journal 5+melee_armed 3+melee_closure 1+
  melee_e0278 11+melee_world_units 3；melee_parity_e2e_b8 3/3（双图
  基线不回退）；evidence_index_format 5/5；cargo check --tests 零新警。
- **全量 ./war3rs.ps1 test 未取得绿**（环境阻塞，如实登记）：LNK1104
  杀软风暴 2026-11-23 晨活跃——deps exe 总数实测 2217→2178（**杀软在
  隔离删除新链接 exe**⇒指纹失效⇒每轮全量重链⇒每轮随机死 1-7 个链接）；
  ps1 整跑 10 次+--no-run 烧穿环 20+ 轮（-j2/-j1/逐套件单建——单建
  100% 成功、整跑恒新死）无一次全绿；治本=target/ 杀软加白**仍待用户
  手动**（在档 2026-11-16 基线注记同源）。全部运行日志留
  .local/r26-e0257-gates/（full-test-run2..8/final2+norun-*/bd-*/）。
- 未决：尾体三件（6f690dd0/6f68a650/6f470a60）+EDX 旗来源+
  FUN_6f02a380 体+归一化寄存器 plumbing（asm 面——恒等破则变体臂复活）
  ＝取证窗候选；武器槽选择体 FUN_6f479450 全式+效果装配族/发布体深域
  =下一写码窗入口；备选 E-0292 未动（验证时间被环境风暴吃尽——留窗）。

> 合并注记（2026-11-24）：本轮 R26 与下轮 R27 平行开工（本机未推送，R27
> 开工核实「主线无其码」如实）；合并时落码面被 R27 收编——勘正①②③经核
> 与 R27 勘正同判，R26 函数名/单表形退出工作树，学术记录见 e0257.md 注记三。

### R27（2026-11-23 对局线写码窗）E-0257 增补三/四行为落码——武器槽选择体+效果装配族+发布体

- **开工核实**：任务书称 R26 已落码（自目标双旗/瀑布门），主线无其码、
  本台账无其条、`git log --all`/stash 无其提交——按刀面标题「已在库但
  未写成行为码」并入：位组装/瀑布门/归一化/双旗与本刀面一并落码。
- 证据（零新 job，全在库）：e0257h #0/#5/#6、e0257i #0..#7、e0257j
  #0..#5、E-0269 e0269h/e0269f、e0258h（FUN_6f667470 常量体）、e0258n
  （FUN_6f02a380）、e0297b（FUN_6f185a40 转发壳）、hudbd-a（FUN_6f051310）、
  Execute dump。任务档 `battle-r27-attack-consume-20261123.md`（契约
  G1..G10+未决七项）。
- 实现范围：`attack_exec.rs`（归一化/位组装/瀑布门/双旗/走查/槽有效体/
  槽选择体）；`attack_chain.rs`（装配族八路径/公共尾/发布体/到期发射体/
  `execute_attack` 效果臂接线/`ATTACK_GATE_CODES` 勘正）。
- 验证：attack_chain_e0257_e0247 32/32（R27 新增 12 测，含 256 场景
  随机对拍）；melee_parity_e2e_b8 3/3；evidence_index_format 5/5；
  全量war3rs.ps1 test 2856 passed/0 failed/0 ignored（284 结果块；LNK1104 0 次）。
- 摘要/既有常量判读勘正六处（详见 e0257.md 消费注记四）：码族混表漏
  0x98/0x74、归一化八段、槽选择体走查非空支读反、min 取携带码、启用位
  `0x80000<<slot`、位组装 `[+0x24c]` 整字。
- 未决项：门体 ECX/EDX 逐调用点来源；位组装在选择体内的 ECX 与去向；
  FUN_6f02a380 键名与双旗 ECX 来源；无体十三件（6f3f6a00/6f3f88b0/
  6f3fa750/6f66edb0/6f038ae0/6f690dd0/6f68a650/6f6a0ad0/6f67ef60/
  6f3246d0/6f671a50/6f47bfc0/6f39c990）；公共尾四虚槽与发布体
  param_4..6；Execute 臂装配后域覆写。
- 下一刀=取证（写码面余量小）：FUN_6f479450 与 FUN_6f3f6cc0 的 asm
  （寄存器参/被吞压栈）+FUN_6f3f6a00/6f3f88b0/6f3fa750/6f66edb0/
  6f038ae0 体级。

### R28（2026-11-24 对局攻击域取证窗）E-0257 增补五——槽选择/公共尾 asm+无体七件+门调用点全谱（纯取证零码）

- 基点：origin/main=dab0939c（开工 fetch 复核同步）；Game.dll e04d1716… 开工
  sha256sum 吻合，五 raw subject.digest 同值。撞面=零 crates/ 触碰。
- 共享桥：冷死复热（--warm 后台拉起 pid 26348）；**e0257k 首投缺 open_binary
  头全员工 target_unavailable**（--warm≠会话 open，e0219 配方同型复发；误投
  out-…042322 未入仓）——补 open_binary（game127.snapshot+ghidra）重投全绿。
- 证据（五 job 五 raw，全零 isError）：e0257k（槽选择/公共尾 asm+七体伪码 asm
  +门/组装/回退三 xrefs）/e0257l（四站归属）/e0257m（四簇宿主体+门体自身 asm）
  /e0257n（门第 6 站薄壳）/e0257o（两常量直读）。自足摘要=
  summaries/e0257k-atk-asm.txt；登记=e0257.md 增补五。
- **门③臂勘正（重大）**：`MOV ECX,EDX; CALL 6f68c7b0`——门内归一化实参=**EDX
  旗**非 ECX 掩码，交值=掩码∧n(旗)。R26/R27「恒等⇒④臂+六段空变体臂死码」
  结构负观察**翻案**（R26 护栏条款触发）；RET 0x10 四栈参；0xcd 臂位测试=
  n(旗)&0x400000；咨询体实参=(n(旗),p1..p4)。
- R27 未决①②③⑤ 收口：门六调用点全谱（选择体两站=组装(目标)掩码+武器卡
  EDX；第二选择体 FUN_6f479620 两站=[p1+0x4] 预组装域；复合体 FUN_6f68abb0=
  组装(自身)+效果面目标族+0xa9/0xaa 早退；薄壳 FUN_6f68acb0=[ctx+4]+EDX 透传）
  ；组装四站 ECX 谱（目标/自身/自身快照 FUN_6f685560/目标弹道编排 FUN_6f6bd110
  位强制后作发射掩码种子）；双旗 ECX=[this+0xf4+slot*4]（objdb rec[0x13]）；
  复查门 EDX=逐槽 n(卡) OR 累积；发布体 param_4..6=2c4/2c8 栈弹跳驻栈出参区。
- 无体七件定谳：6f3f6a00 基体 B′/6f3f88b0=默认弹道艺术串按索引解析（名串
  "CAbility::GetMissileArt"）/6f3fa750=0x68 步长记录表取条/6f66edb0=坐标 vec3
  合成/6f038ae0=owner 回退原语（'lga+' 0x2b61676c 门；xrefs 3048 站引擎级）
  /6f690dd0=低段枚举体/6f68a650=关系咨询体（0x6fbe4238 单例两性检查）。
- 预算裁定：备选④（0xd019c 供给层）**不扩面**——纯攻击域窗纪律，归 TR-BATTLE
  前沿③不动。
- 产出落位：e0257.md 增补五+EVIDENCE 索引行增补列联动+TRACKS TR-BATTLE 前沿
  刷新（下一刀=门勘正消费刀）+本条目。
- 验证：纯取证窗零行为码。本窗会话继承旧环境误判「cargo 不在 PATH」——
  事后查明=工具链本日 10:26 已迁 D:\c-migrated（他窗操作；曾误跑 C: 残壳
  rustup「修复」拉下载，已停并清残件复原迁移残壳态）。D: 真工具链
  （cargo/rustc 1.96.0）下原生 evidence_index_format 两次尝试均被**邻窗在途
  bin 编译红**挡住（game_client E0061/E0308/E0609，其 mtime 13:41 仍在编辑
  ——相邻共享面纪律：混合态不作提交态验证，不改他人文件救编译）。实际执行
  的验证=该测试源码的逐条 Python 复刻全过（rows=300/头计数/表结构/行序/
  标题56/状态枚举/日期/单段45·50/链接在档；脚本=.local/r28-attack-forensics
  -20261124/evidence_index_replica.py）。**原生回归随后补跑绿**：邻窗存盘后
  `cargo test -p war3 --test evidence_index_format`（D: 工具链 1.96.0）=
  5 passed / 0 failed（复刻与原生双口径一致，收刀验证闭合）。
- 事故补记：R28 首笔提交（d3ddbd4d）经 window_stage --no-filters 把 e0257.md
  盘面残留 CRLF（fa2409f3 事故盘面半步未竟）整文翻转入库——勘正笔 96ded665
  行尾归位（勘正后 blob CR=0；对基点净 diff=增补五 19 行纯增）。防再犯：触及
  该域文件先核盘面 CR。

### R29（2026-11-24 对局线写码窗）E-0257 增补五落码——门③臂勘正消费刀（纯消费零新 job）

- 基点：origin/main=24630e50（开工 fetch 复核，ahead/behind 0/0）；任务书引用 d3ddbd4d/
  d5462495 在 main 祖先链；Game.dll e04d1716… 开工 sha256sum 吻合。工作树唯一他窗在途
  改动=`.gitignore`，不碰不提交。提交前复核 HEAD=5af67d97（作业期间他窗落
  `scripts/window_stage.py` 行尾守卫一笔，仅动 scripts/，与本窗零交叠）。
- 证据（零新 job，全在库）：e0257m #5（门体 asm）/e0257k #1（槽选择体 asm）/#2（公共尾 asm）/
  #9·#10（④臂/咨询体 asm）；e0257j #0/#3/#4/#5 伪码（R27 面）；job-522c #0。五 raw sha256
  与登记值吻合。任务档 `battle-r29-gate-consume-20261124.md`（契约 C1..C5+验收 V1..V5）。
- **oracle 方法**：预期值不手算——微型 x86 解释器直接执行两份 raw asm listing（选择体
  `CALL 6f68aa30` 真跳入门体）；手算锚点自检 40/40。工具=`.local/r29-attack-gate-consume-
  20261124/`。
- 落码五项：①`attack_gate` ③臂归一化实参=EDX 旗（0x6f68aa69 `MOV ECX,EDX`）、交值=掩码∧n(旗)；
  ②④臂与六段空变体臂复活、`ATTACK_GATE_DEAD_VARIANTS` 撤销（并入 `ATTACK_GATE_CODES`
  十三值）；③0xcd 臂位测试=n(旗)&0x400000、咨询体实参=(n(旗),EDI,p2,p3,p4)、走查体 ECX=p2；
  ④`weapon_slot_select` 四处接线真接门体（组装返值=门掩码/门 EDX=武器卡/归一化 OR 累积+复查门
  EDX=累积/双旗 ECX=[this+0xf4+slot*4]）；⑤公共尾 `publish_p3..p6` 独立输入撤销→`publish_bounce`
  驻栈出参区四字、`TailVt2d0/2cc`「返值弃」改正。
- **根因单点**：门体伪码与 asm 只差一处——`FUN_6f68c7b0()` 的 ECX 被 Ghidra 折叠，R27 默认为门
  掩码；R26/R27 的死码结论全系于此。
- R27 既有判读的实质修正（asm 语义）：「各段仅一位不触发」12 条全 0 → 旗=0 时清 bit24=0x98、
  清 bit20=0x96；R27 的 0xcd 向量（旗=0∧掩码缺 bit22）现为 0。R27 的 27 条槽选择体定向场景
  经解释器复核全等。
- 验证：attack_chain_e0257_e0247 **41/41**（R27 32→41；含门体随机扫描两遍直方图+轨迹 FNV、真门
  4096 场景直方图+轨迹 FNV、脚本门码流 256 场景重生）；melee_parity_e2e_b8 3/3；
  evidence_index_format 5/5；全量 war3rs.ps1 test 2894 passed/0 failed/0 ignored（286 结果块全 ok、退出码 0；LNK1104 风暴下前两轮全量止于链接阶段零测试运行，经累计 57 轮 `cargo test --workspace --no-run` 预热后正式轮零 LNK1104）。
- 实录：手算滑位 9 次全由解释器纠正；解释器侧三处自身转录/生成错（位组装钩子两支漏
  `+0x1000000` 基项、槽有效钩子卡 1/0x80 误判、脚本生成器缺省 [+0x24c] 不一致）由逐场景
  轨迹对比钉出、以 raw 伪码原文裁决——Rust 侧零错。
- **LNK1104 风暴实录**（360 主动防御在跑，target2 未加白）：定向轮偶发单次、重试即过；全量前两轮
  均止于链接阶段（零测试运行）；`cargo test --workspace --no-run` 预热前两批（10+40 轮）未收敛——
  机制=每个测试二进制的**首链**大概率失败（杀软占用新建 exe）、立即重试即过，而 cargo 见错即停、
  每轮只有约 8 个链接进入第一波、净推进 1–5 个（盘上缺失 exe 76→43→0）；第三批第 7 轮归零，累计
  57 轮。正式轮（20:15:36–20:23:20）286 结果块零 LNK1104。治本=target2 杀软加白，归用户。
- 沿留：四虚槽目标体与驻栈字↔发布体 param 对位（未证边界）；门尾两体转录（FUN_6f690dd0 可
  全闭/FUN_6f68a650）；门其余四调用站行为落码；R28 所列其余不变。
- 下一刀=写码（门尾两体+门其余四调用站，asm 在库）；其后取证班=四虚槽目标体+unit 域写站。

### R30（2026-11-24 对局线写码窗）E-0257 增补五余面落码——门尾两体转录+门其余四调用站宿主（纯消费零新 job）

- 基点：开工 HEAD=origin/main=83c27ac4（R29 落位）；作业期间他窗落三笔纯文档提交（ef9de063/d02ca15b/
  b3d5775f），提交前复核 HEAD=origin/main=b3d5775f，域内文件零交叠。工作树他窗在途改动=`.gitignore`，
  不碰不提交。Game.dll e04d1716… 开工 sha256sum 吻合。
- 证据（零新 job，全在库）：e0257k #9/#10（④臂体/咨询体 asm）、e0257m #1/#2/#3（第二选择体/复合查询体/
  快照体 asm）、e0257n #2（薄壳 asm）；门体 e0257m #5 与槽选择体 e0257k #1 沿用。任务档
  `battle-r30-attack-gate-rest-20261124.md`（契约 C1..C6+验收 V1..V9）。
- **oracle 方法**：R29 解释器不改，扩展模块并入六份 listing（门尾两体由脚本钩子改为被解释）；回归=
  R29 旧 oracle 同流 4096 样本逐样本同码、④臂触达集合一致。定向向量逐字序列/矩阵表/直方图由脚本从
  oracle 输出机械拼入测试。工具=`.local/r30-attack-gate-rest-20261124/`。
- 落码：①`attack_gate_tail.rs`——`gate_low_enum`（FUN_6f690dd0 全闭：`EDX&0x7fe` 单例位型→
  0x5e..0x67/0x78；多位型按原始掩码低位枚举 0x89..0x93 或 0）/`gate_consult`（FUN_6f68a650：段满放行→
  自比较臂 bit12→同效果面臂 bit13→检查一 bit16→检查二 bit14/bit15；位置位=返 0）；②`attack_gate` ④/⑦臂
  真调，两脚本返值入参与哨兵撤销；`AttackBitsInputs.byte_20`→`byte_08`（R27 命名/文档勘正）；③新
  `attack_gate_hosts.rs`——第二选择体 `context_slot_select`（掩码=[ctx+4]）/快照体
  `attack_context_snapshot`（五域+is-derived 引用增减）/复合查询体 `attack_query`（早退域 0xa9/0xaa+
  记录检查前置+主路门）/薄壳 `snapshot_gate`。
- **R28/R27 判读勘正三条**：咨询体「或 0x100」笔误（位置位实返 0——33×12 穷举矩阵无 0x100）；掩码侧
  bit1/bit2 为两值（0x89/0x8a、0x89/0x8b）；R27 `byte_20` 字段名/文档「+0x20」错（实读 [obj+8]）。
- 验证：attack_chain_e0257_e0247 **41/41**（门尾真接后扫描段/真门流/W1 预期值重导）；
  新 attack_gate_e0257 **16/16**（低段枚举穷举 51200 码 FNV、咨询体 33×12 矩阵、门体 34 向量、W1..W4、
  四宿主定向向量逐字+四条随机流 FNV）；melee_parity_e2e_b8 3/3；evidence_index_format 5/5；
  全量 war3rs.ps1 test 2912 passed/0 failed/0 ignored（287 结果块全 ok、退出码 0；LNK1104 风暴下 41 轮
  `cargo test --workspace --no-run` 预热后正式轮零 LNK1104，22:26:54–22:34:52）。
- 实录：D2 扫描红一轮=测试侧 p3 仍留 R29 常量（两侧逐样本 dump 4096 行全等后钉出，实现零错）；宿主
  首稿占位句柄与两处注释地址错、oracle 初稿三处输入面缺口、新测试首稿写入损坏作废重写——详见任务档
  「实录」。
- 沿留：库内无体被调（两检查/类型常量/记录构造与检查/错误对象/is-derived/位置展开/vt+0xb8·0xec·0）
  显式输入；四宿主未接上层调用方；e0257k #4..#8 五体 asm 在库未转录；R29 沿留不变。
- 下一刀=写码（零新 job）：FUN_6f3f6a00/FUN_6f3f88b0/FUN_6f3fa750/FUN_6f66edb0/FUN_6f038ae0 五体
  转录（效果装配族「结构化未支持」各缝）；其后取证班=四虚槽目标体+unit 域写站。
- 收班后自查·勘误候选（同日夜，详见 e0257.md 消费注记六末条）：R28 摘要称 `6f1b9690`「错误对象」、R30 沿用
  作命名——无证据；库内伪码显示它是类型校验的单位引用获取体（是 CUnit 则写出参并加引用）。行为转录不受影响，
  命名与建模勘正归 R31。另：四虚槽目标体地址已在库（vtable dump a6m9，四体=6f47b870/6f47b4d0/6f47b4a0/
  6f47b4f0），R32 登记后取体。


## R31（2026-11-25 写码窗：效果装配族五体转录+6f1b9690 命名勘正；纯消费零新 job）

- 目标：闭 R30 沿留「e0257k #4..#8 五体 asm 在库未转录」+注记六自查勘误①；任务档
  `battle-r31-attack-assembly-20261125.md`（契约 C1..C6+验收 V1..V5）。
- 证据（全在库，零新 job）：e0257k #3 batch items[0..4] 伪码+#4..#8 asm（B′/88b0/3fa750/66edb0/
  038ae0）；e0257k #2 公共尾 asm；e0211r #8 6f037350 asm（ev-r2h #7 同文复核）；e0250-d1 dump
  6f0529d0 软浮点加 asm；6f1b9690 伪码（parallel-ev-damage #0 items[7]）；Execute 站实参形=
  `evidence/parsers/_dump/e0257-atk/6f476f80.txt` case3/c8 0x200 置位支（B′ 三坐标外部源
  FUN_6f67ef60()+0x38/+0x40+`&param_1` 现值）。
- 落码（`attack_chain.rs`）：①`effect_base_b_prime`（B′ 五写+尾）；②`missile_art_6f3f88b0`
  （主/回退表+count 门+CMOVC 夹取）；③`record_entry_3fa750`（JS 负界/惰建 6f68edf0 journal 行/
  三门/0x68 步长条目）；④`coords_66edb0`（6f66ed10→v={D81d4,D81d4,D81d8}→vt+0xb8→vt+0x1c(&h)→
  6f8826f0→6f4df530 12B→6f669be0 附件点→三分量 `soft_add` 真算）；⑤`owner_fallback_038ae0`+
  `resolve_6f037350`（主/副表界/tag==-2/[+0x18] 校验→lga+ 门→[+0x30]/[+0x20]/[+0x54] 链）；⑥公共尾
  EDX=p2∨88b0(0)（asm 0x6f3f6d1f 直证——R27 publish_string_edx 显式域撤销）；`EffectAssemblyUnsupported`
  收窄至 PublishOwnerFaceMissing；陈旧注释（:25/:1173/:1207/:1251/:1272/:1300 等「库内无体」）改正。
- 落码（`attack_gate_hosts.rs`，行为不变）：FN_ERROR_OBJECT→FN_UNIT_REF_ACQUIRE；新增
  `unit_ref_acquire_6f1b9690` 转录（伪码；置换式旧值释放支=首句清 0 下死码不建模）；查询体输入面
  err_obj/err_refcount/err_obj_5c_bit4→unit_is_cunit/unit_refcount（INC 前）/unit_5c_bit4；
  AttackQueryOp 三事件与报告字段中性命名；早退域注释重述。
- oracle：`x86emu_r31`（并入七 listing+新指令 SAR/SHR/SHL·CL/CDQ/IMUL/MOVQ；软加真解释+NLZ 语义钩；
  6f1b9690 伪码语义钩）。**栈平衡直证**：发布体清 5 参（EDI×2+区₂this+区₁this+区₁r2；Ghidra 6 参含
  已被 vt+0x2cc RET 0x4 清掉的 r1=渲染多算）；**LCG 勘误**=首版生成器 1103515245 系错（Rust/r30 均为
  1664525 系 `(next>>8)%k`/`>>16&1`），逐样本词数 69484 对拍钉出后重生成全部常量。
- 验证（隔离 HEAD 树 `.local/r31-verify/`——主树他窗在途 model3d 红挡编译）：attack_chain_e0257_e0247
  **47/47**（r27 五处重导+r31 新六测）；attack_gate_e0257 **16/16**（H 段 15 向量+随机 4096 重导：
  words=69484/FNV 0x3ec9b03b）；melee_parity_e2e_b8 3/3；evidence_index_format 5/5；全量见下。
- 全量：隔离树（提交前基 7d7decaf+本窗增量——本机他窗字体刀前移 main 后重建树重验）war3rs.ps1 test **2922 passed/0 failed/0 ignored**（287 结果块全 ok、退出码 0；testdata 以 Junction 接入隔离树；LNK1104 预热一轮即收敛——独立 target 无竞速；084ad8e8 基首轮=2918/0 同构）。
- 实录：①主树他窗（字体/菜单窗）在途 8 文件红挡编译——隔离 HEAD 树验证（git archive+五文件叠加，
  独立 target）；①′本机他窗两次前移 main（7d7decaf→8fd5d2fc）且字体刀把我工作树在途的 EVIDENCE.md
  E-0257 行卷入其提交（已成 main 事实，本刀不重提）；TRACKS.md 旧基（会回退菜单窗 43/44 轮行）——
  checkout 新基重放四行、7d7decaf 基重建隔离树全量重验；
②位型 1/2/3 是次正规非 1.0f/2.0f/3.0f，g9 期望一度写错（软加「对侧直取」臂）；
  ③heredoc `
` 被降级两度咬人（gen 脚本改 print() 空行+Write 工具直写）；④隔离/主树 cwd 漂移一轮
  假红（ndc_z 报错行=主树文件）。详见任务档「实录」。
- 沿留：无体被调读数显式（6f3fac30/6f322c30/6f68edf0/6f66ed10/6f8826f0/6f4df530/6f669be0/
  6f67ef60/四虚槽与发布体目标体/两检查/6f63a8d0/6f53b6f0/6f46f440/6f52b590/6f02fbf0）；6f1b9690
  asm；驻栈字↔param_3..6 对位余半；B′ 惰建缓存写回以 journal 行承载；R29/R30 沿留不变。
- 下一刀=取证班：四虚槽目标体（a6m9 四体 6f47b870/6f47b4d0/6f47b4a0/6f47b4f0——R32 先登记后取体）
  与栈清理约定、unit 域写站、门宿主无体被调、6f1b9690 asm。

## R32（2026-11-25 取证窗：攻击域 E-0257 增补六——四虚槽目标体全链/门宿主被调七件/unit 域写站/余量十六件；纯取证零码）

- 窗口：battle 台账 R32（R31 收刀「下一刀=取证班」）。目标 sha256 `e04d1716…09d0c3a` 开工复核吻合；共享桥 node 26348 沿用，七 job 串行零 isError 零切目标；每 job 带 open_binary 头。**查库先行**：A..E 各面目标地址 grep `docs/evidence/` 全文与 summaries——全部只有地址级引用（体级空洞）；6f46f440/6f02fbf0/6f1c4fe0/6f1ccfd0 逐档核实无体级在库；CUnit vtable 0x6fa4a704 在档（E-0240/0247/0265）。
- job/raw 七份（`evidence/jobs/job-e0257p..v`，raw 同名前缀；sha256 见 e0257.md 增补六表）：p=A 四体+Evasion 四槽+B 发布体 asm+C 6f1b9690 asm；q=D 七件+四宿主 xrefs；r=位组装 asm+写站 search_bytes 四 pattern+CUnit/CWidget vtable 槽段；s/t=余量十六件（66edb0 链/88b0 两表/惰建/67ef60/R27 余六件/6fbd110 伪码）；u=6f3256c0/670/6f0 三体+回退名串三读；v=四槽体+6f327020+表名串三读+写站宿主 resolve 12 站。摘要=`evidence/summaries/e0257r32-atk-ev.txt`；落档=docs/evidence/e0257.md 增补六（含落码契约 C1..C6）。
- **A 面定谳**（四虚槽全链+栈对位机械直证）：四槽值=a6m9 直读+本班复核一致（6f47b870/6f47b4d0/6f47b4a0/6f47b4f0；Evasion 同槽=6f3fae20/6f3f8910/6f3f8840/6f3f8980）。vt+0x2d0=`this[0xe8+idx*4]`（attacktype，裸 RET）；vt+0x2cc=尾跳 FUN_6f3256c0（查表核 6f327020(ECX=owner[+0x30], EDX="rangeMissileHoming" 名串)→arr[min(idx,count−1)]，**RET 0**）；vt+0x2c4/0x2c8=出参区写（FUN_6f325670 "rangeMissileArc"/FUN_6f3256f0 "rangeMissileSpeed"，RET 0x4，缺省臂=[0x6fbb81d4]/[0x6fbe617c]）。**发布体 6 参={owner,owner,B1,A1,r2,r1}**（B1=Speed 写值/A1=Arc 写值/r2=Homing 返值/r1=attacktype 幽灵参），RET 0x18 清 6 参——**R31「清 5 参/r1 已被 2cc 清（不驻栈）」两处翻案**；R29「{this,r2} 压栈」半翻案。6f327020=名串哈希缓存（DAT_6fbe6130/6138、FUN_6f17a710 哈希、FUN_6f32d970 惰建），**无栈参/RET 0=全链栈平衡唯一自洽解**（`.local/r32-atk-ev-20261125/tailsim_r32.py` 扫描 n∈{0,4,8}；体级 asm 沿留）。
- **B 面**：6f3ff2e0 asm 逐句核对通过（store 序/owner 三分支/坐标 6f66edb0 直调/缩放/[0x28] 与 R31 现行码一致）；唯 **RET 0x18=清 6 参**（R31 直证翻案）；param_2 栈槽复用作 vt+0x1c 输出缓冲注记。
- **C 面**：6f1b9690 asm=RET 0x4；旧==新短路；DEC 释放支**单次调用语境死码=结构性非偶然**（通用置换原语形+首句清 0）——R31 判读成立，行为码不动。
- **D 面**：6f63a8d0=常量 **'item'**（0x6974656d）、6f53b6f0=常量 **'AInv'**（0x41496e76）；**6f46f440 勘正=FindAbility 非 GetOrAdd**（快表五槽 'AInv'→[+0x1f8]/'AHre'→[+0x1f0]/'Atak'→[+0x1e8]/'Amov'→[+0x1ec]/六商店族→[+0x1f4]+链遍历）；6f1c4fe0/6f1ccfd0=**单例 stat(+0x38/+0x78) 位测试对**（FUN_6f039860 stat 读核同体、RET 0x8 无 ECX 参）；6f52b590=「AInv 容器含 item」（[+0x6c] 容量循环 FUN_6f53bbf0）；6f02fbf0=is-derived（`a==b || b=='aga+'`→1，E-0239 互证）；查询体早退域语义=判读候选（'item' 目标持有者物品栏含被查 unit 检查；0xaa=AInv 缺/不含、0xa9=p1 空/丢弃/非 item——行为面维持 R30 asm 转录）。四宿主 xrefs 站级（查询体 17/第二选择体 3/快照体 8/薄壳 1——薄壳与查询体同函数 0x6f654a1c/a3c 连调）。
- **E 面**：位组装 asm 全式——`byte[+0x33]` 与 'Z'(0x5a) 比较只分两支（≤'Z'→0x800000/>='['→0x400000）；`[+0x248]` 低字节 bit5/bit3/bit7→三位；`[+0x24c]` 整字 OR（R27 勘正⑥ asm 复核）；非自目标支=vt+0x114() 返值直 OR+vt+0x13c()≠0。CUnit vt+0x114=`0x6f6693e0`=**`[+0x24c]` 直读**、vt+0x13c=`0x6f671fc0`=**bit8**（与自目标支 [+0x5c]&0x100 汇同）；CWidget 同槽=恒 0/`vt+0x12c()<=0.0f` 谓词。写站=152 站候选（四 pattern），CUnit 核区 12 站 resolve=9 体（FUN_6f66c930 初始化器与 FUN_6f656da0 死亡处理器库内互证；噪声甄别=沿留）。**低段位（bits 1..10）生产链=写站+FUN_6f6693e0 直读**。
- **余量面**：66edb0 链四件（6f66ed10=owner 位置快照带 'AInv' 修正/6f8826f0=vec3×4x3 变换/6f4df530=3x3 乘/6f669be0=附件点+**vt+0xe4 高度槽**+常量点覆盖）；88b0 两表（6f3fac30=[+0x54] 惰建+游标域/6f322c30=同构哈希缓存 DAT_6fbe6158/6160）；惰建 6f68edf0；B′ 外部源 6f67ef60=walker 首能力；R27 余六件全取（6f6a0ad0=[+0x28] getter/6f3246d0=查表 [0x40]/[0x44]/6f671a50=**低段施加族 0xb..0x1a 双遍**（vt+0x130 kind/vt+0x134 施加）/6f47bfc0+6f39c990=互补卡集谓词）；6f6bd110 弹道编排伪码全谱（asm 沿留）。表名串="rangeMissileArc/Speed/Homing"、回退名="CAbility::GetMissile{Arc,Speed,Homing}"。
- 验证：evidence_index_format 5/5（零码改不重跑全量门——见任务档）。
- 下一刀=**写码**：消费 e0257.md 增补六「落码契约 C1..C6」（槽族真算/发布体六参对位/门宿主真算候选/位组装三点补真算/命名勘正 C6——FindAbility/AInv/item 中性名）。残面沿留=e0257.md 增补六沿留清单。

## R33（2026-11-26 写码窗：E-0257 增补六消费刀——落码契约 C1..C6；纯消费零新 job）

- 窗口：battle 台账 R33（R32 收刀「下一刀=写码」）。判读出处=e0257.md 增补六+落码契约+摘要；**七 raw
  逐体 asm 回读**（摘要「自足」不采信）：e0257p（四槽体/6f3ff2e0/6f1b9690/Evasion 四槽）、e0257q（D 七件）、
  e0257r（位组装）、e0257u（三查表体+回退名串）、e0257v（四槽体+6f327020+表名串）。
- **判读出入三处（asm 直读仲裁）**：①`byte[+0x33]` 极性——增补六摘要/契约记「≤'Z'→0x800000、
  >'Z'→0x400000」；asm 逐句（CMP 0x19,c−0x41→SBB→INC→CMOVNZ，同段 bit5/3/7 三处交叉钉 CMOV 语义）
  =**'A'..'Z'→0x400000、其余→0x800000**，与 R27/R29 oracle 及现行码一致——按「asm 为权威」维持现行，
  摘要极性登记勘正候选（台账 R32 行同句同错）；②6f327020 两出口裸 RET=**asm 直读升格**（沿留①「平衡
  推导」前半闭）；③Evasion 2c4/2c8 两表全空时**不写出参**（与 CAbilityAttack 版缺省臂必写不同形）。
- 落码：新模块 `attack_tail_slots.rs`（C1：tail_vt_2d0/三查表体/tail_vt_slots 聚合——槽族 owner 解析
  独立于发布尾 p3 链；RET n 序 [0,0,4,4,0x18] 常量；Evasion 四槽=登记注记）+`attack_find_ability.rs`
  （C3：'item'/'AInv' 常量体+find_ability_6f46f440〔快表五槽+链遍历+门二分+param_3 匹配二分+is-derived
  兜底〕+record_contains_6f52b590+is_derived_6f02fbf0）；`attack_chain.rs` C2 六参对位（EffectTailInputs
  显式四字域撤销改 slots 真算；发布六参 {owner,owner,B1,A1,r2,r1}；R29/R31 旧注记按 asm 改写）；
  `attack_gate_hosts.rs` 常量真算（type_const/record 输入域撤销）+AttackQueryOp 四事件改名；
  `attack_exec.rs` C4 NonUnitBitsFace（CUnit/CWidget/Other）+四槽体锚+byte33/248 注记；C6 命名勘正
  （FN_FIND_ABILITY/FN_FOURCC_AINV/FN_FOURCC_ITEM/FN_RECORD_CONTAINS+两检查/附件高度注记）。
  两检查=单例 stat(+0x38/+0x78) 位测试对——6f1c3330/6f23de10 转发体不在库，按契约维持显式不转录。
- 测试：新 `tests/attack_tail_e0257r32.rs` 11 测（A 面三态×三态×三键矩阵+缺省臂+槽 owner 独立；对位=
  六参真值序+journal 序+RET n 序+case 2 全链；D 面边界；E 面 byte33 边界按 asm 极性/248 八组合/非自目标
  三支含 NaN）。H 段 oracle 再生成（`.local/r33-atk-consume-20261126/`：gen_r33_h.py+fmt_tables.py 复用
  x86emu_r31 注入钉死常量；抽取序=type_const 撤一抽+type 池换入 'item'；words 69484→70056/FNV
  0x3ec9b03b→0x4045a51c/直方图 29→36 项）。attack_chain G8 四字断言+W_PUBLISH 改真算派生值。
- 验证：定向 attack_chain_e0257_e0247 47/47、attack_gate_e0257 16/16、attack_tail_e0257r32 11/11、
  melee_parity_e2e_b8 5/5、evidence_index_format 3/3、lib 内联（attack_* 单测 16/16）；
  全量+build=**隔离 HEAD 树**（6c0059bc 基+本刀 12 文件叠加；主树他窗在途 terrain_cliff_types.rs 未跟踪
  红挡+工具链迁移清理尾段——旧 .cargo/.rustup 当场删除、按记忆切 D:/c-migrated/{cargo,rustup} 新套）：
  war3rs.ps1 test 2961 passed/0 failed/0 ignored（292 结果块全 ok、Doc-tests war3 块 0 测试通过（旧工具链态 E0462 在新套下不复现））；
  build --release exit 0。共享树同日全量=291 块全 ok/0 failed（11:55 轮；唯一败笔 Doc-tests war3
  E0462=std 以 .dll.lib 形态被 rustdoc 拾取——工具链态非代码面，随后旧家消失证实）。
- 实录：①H 段两表 python 拼接事故——块尾搜索 '];' 命中表头 `[&[u32]; 15]` 内同形子串（新表插表头中段+
  旧表残行滞留；二次修复又误删 Q 表与 HIST 间 SHELL_H_WORDS/SELECT620_HIST 两表）——教训=大表拼接必须
  行首/行尾锚整行匹配；②内联向量三处自伤由全量 lib 目标跑出（定向集成目标不覆盖 lib 单测）：'AInv' 误作
  搜索 kind（快表 kind 恒先于链门直返）×2+is-derived 兜底期望错（6f02fc20(b) 只依赖 kind⇒兜底值对全部
  a≠b 成员一致、命中必为首个过门成员）；③LNK1104 风暴 40+ 轮不收敛后转投隔离树（与 R31 同判）。
- 沿留：增补六沿留①（余半）..⑥ 不变；查询体 find/contains 链面真算接线（契约可选项）与
  NonUnitBitsFace 并入 AttackBitsInputs 改型均未做；下一刀=**取证班**（沿留①..⑥ 或 0xd019c 供给层）。

## R34（2026-11-26 取证窗：运动域 E-0250 增补四——运行期 cell 写站/到期派发目标体/未闭边界；纯取证零码）

- 窗口：battle 台账 R34（B1 取证窗；任务=对局主线「单位按命令持续移动」静态证据补齐）。目标 sha256 `e04d1716…09d0c3a`
  开工复核吻合；开工基 89722cbd、收口基 a518cb72。**共享 REA 桥开工判活=冷、全程未热**（已报用户；未预热、
  未投任何 job）——全窗零桥 capstone 5.0.7 盘面字节直读，asm 为权威。**查库先行**：六 cell 地址、派发目标
  （FUN_6f037190／FUN_6f6b2480／vtable 表窗）与未闭边界各函数 grep `docs/evidence/`＋`evidence/summaries/`——
  只有地址级引用（E-0250 事实M/T、E-0261 N8、E-0269 增补段补记四对 1.0f 的数值反推），体级与写站全空。
- 材料（入库，双跑同哈希）：`evidence/parsers/probe_e0250e_cells.py`→`evidence/summaries/e0250e-cells-scan.txt`
  （sha256 7230a438…6945，2028 行，自检 a–d 全过）；`evidence/parsers/probe_e0250e_bodies.py`→
  `evidence/summaries/e0250e-bodies-asm.txt`（sha256 d6e55ed3…2ea，6674 行）；判读摘要
  `evidence/summaries/e0250e-cells-dispatch.txt`。落档=docs/evidence/e0250.md 增补四（事实U..Y＋勘正候选＋落码契约）。
- **A 面（cell 写站）定谳**：七个 cell（任务六枚＋旁证 DAT_6fbb8240）磁盘上都在 .data raw 之后；全镜像出现点逐一
  定界，**每个恰一处写站=静态初始化器 thunk**，同被指针表 [0x6f94eb54,0x6f950a94) 收录，由 MSVCR120!_initterm 在
  DLL_PROCESS_ATTACH 时逐项调用（链：PE 入口 0x6f77190a→0x6f77192d→0x6f771713〔仅 reason==1〕→
  `push 0x6f950a94; push 0x6f94eb54; call 0x6f77267c`→IAT=MSVCR120!_initterm→盘面 msvcr120 体逐项 call）。
  真值：DAT_6fbb81d4=Float(0)；DAT_6fbb81d8=Float(1)=1.0；DAT_6fbb8238=Float(32)；DAT_6fbb8240=Float(60)；
  DAT_6fbb82d4=Float(299)；DAT_6fbc6a4c=Float(−4)；**DAT_6fbc6a48=软除(1,100)=0x3C23D70B（比 IEEE 0.01f 高 1 ulp）**。
  无其他写方：直接写站点 0；取址落 ECX 的站逐站有归宿，被调体数据流只有七个 thunk 的被调体命中。
- **B 面（派发目标与类身份）定谳**：**运动组件 comp=`NIpse::CBhPoProjectile`**（RTTI：vftable 0x6f960af8、
  构造 0x6f0fbc40 的字段初始化与 fba0 写的 comp 布局逐项吻合；基类 CPrBehavior 19 槽、+0x44=_purecall）。
  **vt+0x48=FUN_6f120440**（`entry==[comp+0x1c]`→预步 FUN_6f11f9d0；否则摘 `[entry+0x1c]` 对象的后续条目并发
  监听者通知）——抛射体定时条目到期=锚定＋速度清零＋挂后续请求，自身不重新施加一步。队列模板族四实例
  （walker 4×52 条归一化零差异）；**comp 队列=类型 #1（mgr+0xbc／mgr+0x110，派发 FUN_6f037140）**。
  **两线索不是同一对象**：E-0250 的「延迟对象」是 `.?AVCMissileBounce@@`（vftable 0x6f9ebe4c，FUN_6f6b2480=其
  +0xBC 槽），经 `FUN_6f773bf0(this=对象+0x78)→FUN_6f773b90→comp=*(*(X+0xa8))` 取到 comp。
- **C 面（未闭边界八项）**：角度=门（比 |v| 非 v²，门值 1e-5）＋acos 核 FUN_6f052db0＋2π 折叠；FLT_MAX 三连=
  `[prov+0x88]`/`[comp+0xc4]`/`[comp+0xc8]` 三写；ce30=加速度增量原语（冲零阈 2e-7／超上限缩放／节点旗 bit29／
  vt+0x50 通知）；预步 callee、重插臂 0x6f036530、堆弹核 0x6f0321e0、sift-up 0x6f032700 全录；walker 同一性
  升格直证；prov+0x70/+0x74 写方=仿射写尾 `FUN_6f10d7e0→FUN_6f108e40`（自时钟头 mgr+0x14／mgr+0x68 拷贝）。
- **勘正候选（归 e0250）**：DAT_6fb59470=8e-7（非 2.133e-6；现行 WALKER_TOL 偏差）；DAT_6fb59398=0.001
  （非 9.7656e-4；现行 SNAP_EPS 偏差）；comp 队列派发=FUN_6f037140 非 037190；默认 comp 队列 mgr+0xbc 由
  GameTick 门体 FUN_6f02efc0 驱动（不在 AsyncIdle 泵）；角度门比较量=|v|；ce30 不止 `vel+=delta`；
  延迟对象类名=CMissileBounce（沿留⑰ 闭）。
- 验证：`cargo test --workspace --test evidence_index_format` **5 passed / 0 failed / 0 ignored**（exit 0；共享
  工作区态，仅编译 war3；本窗 EVIDENCE blob=HEAD＋仅 E-0250 行，逐行检查可加）；零桥脚本自检 a–d 全过、两份
  机器产物双跑同哈希；零行为代码不跑全量门。
- 沿留：acos 核数值转录；类型 #1 重插臂/时同步/堆弹核逐句；`e~jp` 后续请求条目的到期消费站（vt+0x48 第二支把
  `[entry+0x1c]` 当对象指针，而该条目的 +0x1c 是 fourCC——对合未证）；CMissileBounce 角色、`X` 的类与
  `X+0xa8` 写方、FUN_6f661060 跳表各臂；零元／1.0 cell 按址传参站的写穿；待桥项=新转录各体的伪码与 xrefs。
- 下一刀=**写码**：消费 e0250.md 增补四「落码契约 C1..C10」（cell 真值常量＋常量勘正＋角度＋ce30＋三连＋
  vt+0x48 目标体＋驱动归属注记＋条目布局＋comp 字段表＋锚帧同步）；写码窗先拿 V-C1b 对拍产品 `soft_mul`。

## R35（2026-11-26 写码窗：E-0250 增补四消费刀——落码契约 C1..C10；纯消费零新 job）

- 窗口：battle 台账 R35（B2 写码窗；R34 下一刀=写码）。判读出处=e0250.md 增补四+落码契约；**B1 入库 asm 产物
  `e0250e-bodies-asm.txt`（6674 行）逐体回读**（判读摘要只作导航）。零 REA job、零 War3.exe 启动、零 attach；
  `tick_exec.rs`／`world_entry.rs` 入口段未改。
- **判读出入五处（asm 直读仲裁，落码按 asm）**：①契约 C5「[comp+0xc4]／[comp+0xc8]」——`FUN_6f120320` 三次调用
  this 同为 `FUN_6f11ef20` 返回的 provider（`mov ecx,ebx`×3）=**三连写 provider**；②事实Y.2「`|v|>cap` 才清速」／
  摘要「bf30({0,0},0) 清速度」——该支=零增量（cb20 再锚定＋ce30 零 delta），**速度不变**，超限速度由 ce30 的
  `speed>cap` 支带进 `FUN_6f10c3c0`（未闭）；③*p4 指针槽表内序号 55→56；④契约 C1 验收「OUT_A={−20,+20}」为理想值
  （产品 OUT_A[0]=−19.999733）；⑤ce30 非冲零支 bit29 两向写（cap≤零元走 0x6f10cecc **清**，摘要只记置位一支）。
  另登记现行码注记候选：`motion_chain::reset_station` 把 `FUN_6f11da90` 的 +0xc0/+0xc4 记为 comp 快照槽，asm 显示
  this=provider（本刀不改行为）。归档=e0250.md 消费注记四「勘正候选 10..14」。
- 落码（五个新子模块，`crates/war3/src/world_runtime/`）：`motion_values.rs`（C1/C2：七 thunk 地址、写入位型、
  `_initterm` 指针槽常量；`MotionCells::default`／`MotionChainCells::default`＝静态初值）；`motion_angle.rs`（C3：
  `angle_of` 门比 |v|＋acos 核 `FUN_6f052db0` 两表定点插值转录＋2π 折叠）；`motion_provider.rs`（C4/C5：ce30 全式
  `accel_increment`、bf30 `reanchor_accel`、6c690 `set_cap_6c690`、120320 `install_velocity`——`TrioUnclosed` 撤）；
  `motion_dispatch.rs`（C6..C9：vt+0x48 `vt48_dispatch`、预步 `prestep_f9d0`、重插臂 `reinsert_364c0`、复位站
  vt+0x0c、CBhPoProjectile vtable/字段锚）；`motion_supply.rs`（事实X 0xd019c 实参供给层，中性命名纯函数——只转录
  不改承载）。`motion_exec.rs`／`motion_chain.rs` 改写：`QueueEntry` 增 t′／argC／槽位，comp +0x1c/+0x20 改条目
  serial 身份，`apply_step` 接 ce30/角度主臂/锚帧同步，链点火臂先过 vt+0x48 目标体（定时条目到期=预步，自身不
  重新施加），`detach` 只撤定时槽条目，头注「未闭边界」按增补四逐项改写。
- 测试：新 `tests/motion_truth_e0250.rs` 19 测（C1 七位型+thunk 复现+1 ulp 决定步进门+尾乘窗+泵量子+夹取减数／
  C2 冲零容差与吸附阈／C4 ce30 四支／C5 三连／C6 目标体三支／C7 重插臂／C8 条目布局／C9 复位站／C10 锚帧同步／
  供给层三测／链级缺省 cell 两测／地图域余量）；`motion_angle.rs` 模块内 7 测（两表逐词锁、格点位型、锚值、
  IEEE 对照+单调、**独立位级模型 2001 点逐位相等**、截断、角度门）；`melee_parity_e2e_b8.rs` 新增
  `b8_motion_position_chain_real_map`（Booty Bay 真图：开跑站→农民 (−8256,1568) umvs 190→公开 API 挂入→0x11 提交
  →逐帧位置=起点+方向·速度·t→到达 (0,1536)→冻结；1739 帧、最大偏差 0.1074；零 `set_motion_cells`、不调
  `apply_step`）。独立模型探针入库：`evidence/parsers/probe_e0250f_acos_model.py`→`evidence/summaries/
  e0250f-acos-model.txt`（sha256 c56fadef…8f5，双跑同哈希）。
- 验证：**全量门在主目录出正式数**（前后 `git status --porcelain` 一致、无他窗在途；`--no-run` 预热 61 轮收敛
  〔累计 242 次 LNK1104〕）：`war3rs.ps1 test` **exit 0，296 结果块全 ok，3026 passed／0 failed／0 ignored**
  （Doc-tests war3 块 0/0/0 通过；本窗套件 motion_truth_e0250 19/0、melee_parity_e2e_b8 4/0、motion_chain_e0250
  3/0、motion_g_e0284 10/0、unit_cmdexec_e0250 6/0、evidence_index_format 5/0、lib 649/0）；
  `war3rs.ps1 build` **exit 0**（release 25.32s）。
- 实录：①acos 表转录错 1 处（T1[912]）与尾支负数折叠用了未缩放值——均被自写向量抓到（机械对拍+单调性）；
  ②e2e 末条 journal 断言失败→根因=到达帧惰建的 `'e~jp'` 条目被 `detach` 连带撤队，改 `detach` 只撤定时槽条目；
  ③`vec![(x; 3)]`、`|v|==cap` 边界（软开方近似式下不成立）等测试期望错若干，逐个修正；④Git Bash
  `grep -c $'\r'` 对纯 LF 文件报全行命中（假阳性）——判行尾一律用 python 字节计数。
- 现象登记（如实记，非缺陷）：地图域下界 `[Agile+0x6c/0x70]` 不在增补四契约内、产品缺省 0 ⇒ 负坐标目标被钳到
  x=0（占位位形，非引擎值）；产品侧 `attach_unit`／`set_unit_speed`／`set_motion_domain_face`／`set_motion_cells`
  在 `src/` 零调用方 ⇒ 真实对局里运动链为空——装配期挂接=`world_entry` 接线面，**登记给整合窗**。
- 沿留：`FUN_6f10c3c0` 缩放支（内调 `FUN_6f054380` 体不在库）；`'e~jp'` 条目到期消费站；类型 #1 时同步／堆弹核
  逐句；provider 域单位（÷32 未证）；`FUN_6f11da90` 调用站与 this 身份；产品承载近似三条（再施加节拍／单
  `drive`／延迟体承载）。
- 下一刀=**取证班**（运动线沿留：6f10c3c0 与 6f054380、`'e~jp'` 消费站、provider 域单位、6f11da90 调用站）或
  **整合窗**（world_entry 装配期单位挂接+地图域下界供给）。

## R36（2026-11-26 写码窗：运动链装配期挂接——E-0250 消费注记四「登记给整合窗」消费；纯消费零新 job）

- 窗口：battle 台账 R36（J 整合窗；R35 下一刀=整合窗）。消费对象=消费注记四「登记给整合窗」两项：装配期
  单位挂接＋地图域下界占位。零 REA job、零 War3.exe 启动、零 attach，未读盘面。`tick_exec.rs`／
  `worldstart.rs`／两个 bin／`melee_parity_e2e_b8.rs` 未改（R35 的 `b8_motion_position_chain_real_map`
  保留作对照，仍过）。任务记录=`.zcode/plans/battle-motion-wire-20261126.md`；账目=e0250.md 消费注记五。
- **挂接站（源码定站）**：世界单位集＝脚本序活性集（`TickExecCore::units` 非 removed 行，E-0253 U-B6），成员
  只在 `create_unit_world`／`RemoveUnit` 变化，而该域拿不到链侧运动运行时 ⇒ 链侧在「脚本刚跑完」的三处对账：
  `script_run_named` 尾（〈init〉／config／main／宿主具名推进全经此）／帧内脚本 tick 钩 `script_game_tick`／
  `frame` 帧首（兜住宿主帧间显式推进）。新子模块 `world_runtime/motion_wire.rs::reconcile`，幂等：不在链内
  的活性单位→`attach_unit`；挂接面自挂而已不在活性集→`remove_unit`（E-0264 停单承载）；已在链内不重挂
  （`attach_unit` 是整体覆写）。运动链键＝落世界实体锚 `EntityId::get()`。`motion_chain.rs` 只增两个只读面
  （`unit_rows`／`domain_face_present`）。入口不调 `set_motion_cells`（缺省＝静态初值）／
  `set_motion_domain_face`（无域面装配面＝缺席零修正）。
- **四个挂接输入**：①位置＝放置事实（脚本单位行 x/y；提供者初始锚的引擎写方未证）；doo 放置单位不挂——
  产品里是静态审计快照（`is_operational_units` 恒 false），没有物化站。②速度＝对象库 `umvs`（标准值全量＋
  会话 `.w3u` 覆盖；供给站 `assemble_prelude`／`install_unit_object_db`，晚供给回填；钳制对未证不施加）。
  ③订单掩码真值取不到（E-0250 事实K 只有订单 id 集；e0257 把同一对读作「能力链非空」，两读法并存未裁定）
  →**工程承载**：可移动单位开门位形、其余用产品既有的关断位形；死亡旗＝`UnitRecord::flags_5c` 现值。
  ④地图域下界不填：产品缺省 (0,0)＝占位，入口审计两行明示「负坐标目标被钳到 0，不是引擎值」。
- 测试：新 `tests/motion_wire_e0250.rs` 4 测——真图零手工挂接（Booty Bay 沿 `b8_open` 装配开到开跑站、库侧
  输入经 `assemble_prelude` 供给：main 前 0/0，开跑站后 `world_units=chain_units=71`〔CreateAllUnits 59＋
  StartingUnits 12〕、`world_movable=chain_movable=61`、零速度未解；农民 (−8256,1568) umvs 190 经 0x11 正式
  提交 1739 帧、最大偏差 0.1074、到达 (0,1536)，与 R35 手工挂接对照逐数相同）／对局中创建与移除（自定义
  脚本叠加真图会话：具名运行站与帧内 timer 回调两站入链，同站创建即移除者从未入链，在途单位第 20 帧被移除
  →`UnitRemoved`＋速度清零＋位置冻结）／对象库晚供给的速度回填／入口零手工挂接源码回归锁；`motion_wire.rs`
  模块内 6 测。`melee_parity_e2e_b8.rs` 零改动。
- 验证：**全量门在主目录出正式数**（`crates/` 下只含本窗改动，跑前后 `git status --porcelain` 在档）：
  `war3rs.ps1 test` **exit 0，297 结果块全 ok，3036 passed／0 failed／0 ignored**（本窗套件 motion_wire_e0250
  4/0、melee_parity_e2e_b8 4/0、motion_truth_e0250 19/0、motion_chain_e0250 3/0、motion_g_e0284 10/0、
  unit_cmdexec_e0250 6/0、evidence_index_format 5/0）；`war3rs.ps1 build` **exit 0**（release）。
- 现象登记（如实记，非缺陷）：`WorldEntryChain::unit_position` 注记原称「JASS 查询／实体快照／呈现接口共此
  一面」，核对后该面在 `src/` 零调用方——脚本侧 GetUnitX/Y/Loc 与范围枚举、`world_state::script_units_face`、
  HUD 与世界场景都读单位记录的放置事实，单位走动后读到的仍是放置坐标。本刀未改它们，注记已按现状改写
  （核对表=e0250.md 消费注记五）。
- 未接项：doo 放置单位；死亡→停单（脚本单位记录面无死亡标记）；地图域下界占位；速度钳制对；掩码与死亡旗
  初值（工程承载）；域面缺席；脚本点单 native 未实现；位置单一源未贯通；两个 bin 未打印审计行。
- 下一刀=**取证班**（T1 在途：地图域下界来源＋挂接输入的引擎侧读点对照表＋R35 沿留）→出后一小刀接下界
  真值并按对照表对拍四个输入。


## R37（2026-11-27 取证窗：运动域 E-0250 增补五——地图域下界来源/装配期挂接引擎读点/沿留收口＋施加核适用范围；纯取证零码零 job）

- 窗口：battle 台账 R37（T1 取证窗；R36 末「下一刀=取证班」）。零 REA job（共享桥全程冷、未预热）、零
  War3.exe 启动、零 attach、零 `crates/` 触碰；全部结论出自盘面字节直读（capstone 5.0.7，asm 为权威）。
  任务记录=`.zcode/plans/battle-motion-ev2-20261126.md`；账目=e0250.md 增补五。
- 材料：`evidence/parsers/probe_e0250g_agile.py`（sha256 `943e5bf9…e5f2`）→`evidence/summaries/e0250g-agile-asm.txt`
  （`d5402eb2…6a5f`，10735 行，自检 a–s 全过，双跑同哈希，LF）；判读摘要=`evidence/summaries/e0250g-agile-judgement.txt`
  （`4c11eef5…a3d8`）。位型值全由位级模型算出（软浮点沿 R34 模型，本窗新增软开方/整数开方/世界↔provider 位型模型）。
- **地图域下界（任务①）**：`[Agile+0x6c/0x70]`＝宿主单例 `UAGILE_DATA`（指针槽 `DAT_6fbb82bc`）的地图矩形左下角，
  世界坐标。写方恰两处（别名追踪＋字段地址传出两路通道）：地图装载 `FUN_6f02f680`（矩形来自地形点表
  `FUN_6f724e60`：`x_min=T(Xfirst)`、`y_min=T(Yfirst)`、`x_max=T(Xlast)`、`y_max=T(Ylast)`，
  `T(n)=128·(n−256)`，角坐标＝首/末记录 dword0 的 9 位段；常量 C＝Float(−98304)）与读档 `FUN_6f02fcf0`
  （流读写穿、往返保持）。构造缺省 0。钳制 `FUN_6f02f150`：`x∈[x_min, x_max−32]`、`y∈[y_min, y_max−32]`。
  **Booty Bay 期望 (−12544,−6400)…(12032,5888)**，与 E-0268 地形原点相等是静态推导结论（同常量、同角坐标源）
  ——消费注记五「等同关系未证」可销。
- **世界↔provider 域**：provider＝世界÷32、原点＝矩形左下角（W2P＝软减下界后指数域减 5；P2W＝指数域加 5
  后软加下界）；GetUnitX/Y 核心 `FUN_6f03d790` 即 P2W——消费注记四「provider 域是否÷32 未证」可销。
- **装配期挂接的引擎读点（任务②）＋对照表**（e0250.md 事实AB）：位置＝放置体 `[unit vt+0xd8]`＝`FUN_6f635de0`
  （地图域钳制→邻位搜索→碰撞调整→写 provider→**终值写回描述块**：CreateUnit 实参只是期望位置）；速度＝类型表项
  →描述块 +0x154→`[unit+0xe4]`，当前移速走 `[unit+0x1ec]` 子对象；订单「掩码对」＝句柄对，构造 −1/−1（门关），
  运行期赋值站未定界；死亡门位 `+0x5c` bit8 构造 0，创建核心 2 条＋初始化器 11 条写均不触 ⇒ 创建后＝0。
  五个挂接输入逐项判：位置/速度/死亡旗 bit8 初值/地图域下界＝同源；订单掩码＝工程承载（维持）。
- **施加核适用范围（本窗最重要的一条，勘正候选 15）**：步进核 `FUN_6f11fba0`/`FUN_6f11fde0` 的全部静态来路
  是 `FUN_6f773bf0`←`FUN_6f6b6700`←弹道族四个虚槽方法（CMissileBounce +0xbc 等）；四体函数指针字为零；路径带
  997 处直接站零指向施加核；CBhPoProjectile 只经 `ProjectilePosition`（驱动体 +0x78；provider＝CPoPosBh）
  的 vt+0x0c 惰建；CUnit 内嵌的是 `SmartPosition`（+0x164；provider＝CPoPosCl），初始化时放进 provider +0xa8 的
  是 **`CLrPath`**（路径带＝其方法族）。⇒ 增补三「运动执行链」是**弹道/驱动体**的运动步进，不是单位行走；
  R35 `b8_motion_position_chain_real_map` 与 R36 挂接 e2e 证明的是「投射步进核在单位输入上自洽」，不是引擎
  单位行走的还原口径。单位行走的步进体在路径带，**未取证**。
- **沿留收口（任务③）**：缩放支 `FUN_6f10c3c0`＋`FUN_6f054380`＋软开方 `FUN_6f054290`/整数开方 `FUN_6f054340`
  （位级模型，对 IEEE 最大相对误差 2.04e-05）；'e~jp' 到期消费第二支（不把 `[entry+0x1c]` 当对象指针：清
  `comp+0x20` 槽＋以事件码通知）；复位站 `FUN_6f11da90` 四站 this 均＝provider（勘正候选 14 成立）；类型 #1/#2
  五对体归一化零差异；`FUN_6f661060` 跳表 32 臂；`FUN_6f6afb60` 主路 callee 十体；`[prov+0x88]` 构造初值
  FLT_MAX；X 的类（CPoPosBh／CPoPosCl 两种）与 X+0xa8 三写方。勘正候选 15..19、落码契约 C11..C17 在档。
- 验证（聚焦口径，零行为代码不跑全量）：`evidence_index_format` 套件须绿（结果见任务记录）；探针双跑同哈希、
  自检 a–s 全过。`crates/` 零触碰，无构建面变化。
- 未决（e0250.md 增补五「沿留」）：路径带（CLrPath 族）每帧步进体＝下一取证面；'umvs'→类型表项列映射；
  +0x1dc/+0x1e0 赋值站；[Agile+0x7c/0x80] 语义；'e~jp' 监听者 vt+0x18；provider 行为数组头登记站；单位包装器
  绑 provider 站；+0x5c bit8 置位站对象类型（死亡域）；Ghidra 伪码与 xrefs（待桥，非阻塞）。
- 下一刀=**写码窗**（消费 C11..C17）：C11 入口供给地图域矩形（下界＋上界）→审计行翻「已供给」；C14 把步进核
  与 0xd019c 到期链的口径改标「弹道/驱动体运动步进」；C15 缩放支（`ScaleToCapUnclosed` 撤）；C16 'e~jp'
  到期消费补正（`DueTargetUnclosed` 撤）；C17 复位站 this 注记。写码后的取证面=路径带 CLrPath 步进体。


## R38（2026-11-30 写码窗：E-0250 增补五消费刀——落码契约 C11..C17；纯消费零新 job）

- 窗口：battle 台账 R38（B4 写码窗；R37 下一刀=写码）。消费对象=e0250.md 增补五「落码契约」C11..C17。零
  REA job、零 War3.exe 启动、零 attach；依据＝入库产物 `e0250g-agile-asm.txt`（探针只读复跑一次、输出 sha256
  与在库产物相同）与 R34 产物 `e0250e-bodies-asm.txt`（ce30／fba0 体），判读摘要只作导航。任务记录=
  `.zcode/plans/battle-motion-mapdomain-20261130.md`；账目=e0250.md 消费注记六。
- **任务书与现状的出入（以 asm 与源码为准，落码照 asm）**：①现行 `map_domain_clamp`（R35）读法「低于下界取
  下界，否则减余量」与 asm 不符——`FUN_6f02f150` 是每轴 `clamp(v, 下界, soft_sub(上界, 余量))`（伪码档的
  `pfVar3` 是上界结果指针；勘正候选 20）⇒ R35「到达点两轴各减余量」、R36 e2e 到达点 `(0, sy−32)` 作废；
  ②`soft_sqrt`／整数开方／`soft_rcp` 库里已有（2026-11-17 转录），W2P 六指令＝`motion_exec::clamp_bits`
  同式——按「以源码为准」复用并单独对拍；③地形点表读取面在 render 特性门内、会话只留宽高——地图装载侧最小
  读取＝`TerrainInfo` 增留 w3e 头部原点，角坐标打包式在对局线独立承载并加同值锁；④事实 AA 冲零表述、
  事实 AE.2「八字段」是摘要（勘正候选 21／22）。
- 落码（`crates/war3/src/`）：新子模块 `world_runtime/motion_mapdomain.rs`（`corner_to_world`／`MapDomainRect`／
  `corner_coords`／`rect_of_terrain`／`clamp_axis`）、`motion_convert.rs`（`grow_exp5`／`world_to_provider*`／
  `provider_to_world*`）、`motion_scale.rs`（`rcp_sqrt`／`scale_to_cap`）；`MotionChainCells` 增 `map_hi_x/y`；
  `motion_wire::supply_map_domain`＋`reconcile` 增地形入参（先供给后对账）＋挂接位过地图域钳制＋审计行翻
  「已供给」并给上界；`WorldEntryChain` 三处对账站随同（桥增 `terrain` 字段）；`game_session/load.rs`
  `TerrainInfo.origin`；`accel_increment` 超限支写缩放后速度（`ScaledToCap`）；`vt48_dispatch` 第二支按 asm
  （撤 `arg_comp`／`ArgObjectUnclosed`）；journal `DueTargetUnclosed`→`DueSchedDetachNotify`；步进核口径改标
  「弹道／驱动体运动步进」（勘正候选 15 文档面）；复位站注记。
- 测试：新 `tests/motion_mapdomain_e0250.rs` 11 测（位型期望机械解析自在库产物：六节 T(n) 6 行／12.2 软开方锚
  11／12.3 缩放 8 行／12.4 世界点 10 行＋边界 11 行；真图会话独立读数；与 render 角坐标面同值锁 >9 万点；
  ce30 缩放；'e~jp' 第二支；供给对账）；`motion_wire_e0250.rs` 新增 V-W5（域外放置位在挂接时过地图域钳制）
  ＋三测期望随契约改；本地宽采样（不入库）软开方 200,011／W2P 200,101／P2W 200,101／缩放 200,000 点与探针
  位级模型逐位相等。既有套件的必要最小改动清单＝任务记录 §6（全是占位／未闭承载的期望值）。
- **C16 的二阶效应（如实登记）**：第二支按 asm 清 `[comp+0x20]` 槽后，下一次预步见空槽再惰建 'e~jp'
  （due＝last+1e-4），而 fba0 在同一调用里以 `[queue+0x48]−夹取减数` 钳重臂 t ⇒ 被钳到 1e-4 ⇒ 下一帧两条目
  先后到期，周而复始——产品链在**首次中途到期之后转为逐帧再施加**（R35 的 p4 整秒节拍靠的是 +0x20 槽永不
  摘）。静态推导、前提是产品的再施加承载（引擎节拍未证）。实测缺省 cell 位形不变（单员／两员 108 帧 journal
  仅泵行）；夹具 p4=1.0 三员 200 帧预步 240 次、journal +1160 行 ⇒ 两条模块向量（V-M1、双员共队）按新节拍
  改期望，journal 节流＝产品承载面待办。
- 验证：隔离树（`git archive d85ceec7`＋本窗文件叠加，testdata Junction；基准 d85ceec7；会话以工具链真身
  目录前置 PATH 绕开 rustup 代理——环境事件见任务记录 §10）`war3rs.ps1 test`＝**exit 0，309 结果块全 ok，
  3133 passed／0 failed／0 ignored**（Doc-tests war3 块 0/0/0；较基线 d85ceec7 的 308 块 3115 增 1 块 18 测＝本窗
  新增：`motion_mapdomain_e0250` 11＋`motion_wire_e0250` 1＋lib 模块内 6）；`war3rs.ps1 build`＝**exit 0**
  （release 1m45s）；`cargo check --workspace --all-targets` exit 0。本窗套件读数：motion_mapdomain_e0250 11/0、
  motion_wire_e0250 5/0、melee_parity_e2e_b8 4/0、motion_truth_e0250 19/0、motion_chain_e0250 3/0、
  motion_g_e0284 10/0、unit_cmdexec_e0250 6/0、evidence_index_format 5/0、lib 663/0。零 REA job、零 War3.exe
  启动、零 attach。
- 未接项：e0250.md 消费注记六（放置链邻位搜索／碰撞调整／终值写回单位记录；链仍以世界单位承载；复位站承载
  位形；逐帧再施加的 journal 节流；角坐标打包式两处承载；bin 未打印审计行；位置单一源未贯通）。
- 下一刀=**取证班**（路径带 CLrPath 族每帧步进体＝单位行走；再施加节拍〔`FUN_6f6b6700` 来路＝弹道更新体
  路由〕；放置链邻位搜索／碰撞调整）。


## R39（2026-11-30 取证窗：运动域 E-0250 增补六——单位行走＝路径带每帧步进体／再施加节拍引擎侧对照／放置链邻位搜索与碰撞调整；纯取证零码零 job）

- 窗口：battle 台账 R39（B5 取证窗；R38 下一刀=取证班）。产出=e0250.md 增补六（事实 AF..AM、勘正候选
  24..28、落码契约 C18..C23）。零 REA job、零 War3.exe 启动、零 attach、零 `crates/` 触碰；依据＝入库探针
  `probe_e0250h_walk.py`（零桥 capstone 静态转录＋调用站＋调用图闭包＋字段写站；自检 224/224）与
  `probe_e0250h_walk_emu.py`（unicorn 跑 Game.dll 真字节；自检 61/61），产物 `e0250h-walk-asm.txt`／
  `e0250h-walk-emu.txt` 双跑同哈希。任务记录=`.zcode/plans/battle-motion-pathev-20261130.md`。
- **问题①每帧步进体（可落码）**：入口 `FUN_6f26b620`→`FUN_6f030850`→帧更新 `FUN_6f1071d0`（链 mgr+0x3b8＝
  CPrCluster）→`FUN_6f1188a0`→`FUN_6f1189a0`→步进体 `FUN_6f116ee0`→`FUN_6f11c320`（到点判定 `FUN_6f11b060`／
  速度积分与限速转向 `FUN_6f11cfd0`）→装速 `FUN_6f11c570`（再锚定）。类与布局由 RTTI＋真构造器落定（CLrPath
  17 槽、CPrCluster 17 槽且无更新虚槽、CPoPosCl 24 槽、CUnit/CWidget 放置槽）。位置读链＝`FUN_6f03d790` 每次
  实时算 provider 仿射外插现位（无缓存副本）⇒ R38 未接项 8 的接法＝读穿（C20）。真字节向量（C19）：直线到点
  帧 103、停止位型 `c5f2b667/44c3ffbc`；原地转向前 5 帧每帧 −0.4；速度渐升 `3f800000…40be0000`。独立 IEEE
  参考模型逐帧对拍全部在容差内（位置 ≤0.10、速度 ≤0.0355、朝向 ≤0.006 rad；直线与转向场景速度位型逐帧
  相等）。对拍纠正两处手推：角度差 fold 只折一次且 ±π 不动；速度累加基数是 `|vel|`。朝向 ±0.005 rad 抖动＝
  软开方相对误差经 acos 表放大（角度原语钉值在产物）。
- **`FUN_6f115650` 与 `FUN_6f118440` 的角色**：前者是「沿路径后退」支的搬移体（flag=0 写 provider），不是
  每帧步进；后者是下单尾站（this＝簇生成器 CPrClusterGen，每占用槽建一个 CPrCluster）——E-0261 事实D 成立
  并细化，增补五的入口候选清单作废（勘正候选 26）。
- **路径层与寻路核**：周期重算 `FUN_6f1135e0`→`FUN_6f0f4860`→A\* 型搜索（`FUN_6f0f7170`／主循环
  `FUN_6f0f6c20`／8 邻域 `FUN_6f0f7ec0`／开表 `FUN_6f0f4390`；预算 `[C+0x9c]`、掩码 `[C+0xb4]=[P+0x90]`；
  格值＝覆盖链下标＋标签，非位掩码）——E-0261「A\* 未见」在路径带一侧不成立（勘正候选 24，归 E-0261 窗
  复核）；+0x74 是航点数组下标而非段数（勘正候选 25）。**台内寻路层为退化态**（移动类型调度表全零→搜索预算
  0→A\* 首判即退出、回退「只压终点」；路径上下文为裸构造态），故「航点切换帧」向量未取得。
- **问题②再施加节拍（两通道负结论）**：四直调站里只有 CMissileBounce vt+0xbc `FUN_6f6b2480` 是再施加
  （E-0284 G8 四支门），其余三站（`FUN_6f6b2c70`／`6f6b2dd0`／vt+0xc0 `FUN_6f6b57d0`）是发射；字节通道＝
  帧更新前向闭包 8412 个函数桶不含再施加族 11 成员、再施加核反向闭包 133 个函数桶不含路径带与行走链函数、
  行走链 7 类 vtable 与之不相交；执行通道＝154 帧真字节帧更新零调用。**对 R38「逐帧再施加」的判定＝不相容**
  （C21）：单位行走不得挂再施加。
- **问题③放置链（静态面）**：放置体 `FUN_6f635de0` 五步逐句，第⑤步终值写回 0x6f635ebc／0x6f635ec2；
  CUnit vt+0xdc 是薄包装（门＝创建旗 bit16、种子＝`trunc((x−minx)/32)` 格号经 `FUN_6f76e560`），基类核
  两支：单位支 `FUN_6f03baf0`→`FUN_6f11b410`（未转录，阻塞）、非单位支 `FUN_6f03be10`（≤5 轮外扩〔半宽
  8.0、步长 4.0〕×20 次尝试×格心候选；空格上吸附到格心，执行台五点向量）；碰撞调整 `FUN_6f211780` 不是找
  空位，是按足迹图样把世界坐标吸附到 64 单位格架（±32、±16〔[0x6fbe4608]=16.0〕）。doo 同链问题＝创建核心
  31 个直调站无 doo/WE 带站、消费宿主静态缺席（E-0241 未决①）⇒ 仍阻塞。
- **问题④余量**：`[Agile+0x80]`＝单位速度上限钳（单位移动路径上加速度＝上限）；+0x1dc/+0x1e0 单位带 10
  写站登记（对象类型未核；`FUN_6f64e810` 两站写 eax＝运行期赋值候选）。`[Agile+0x7c]`／'umvs' 列映射／
  'e~jp' vt+0x18／数组头登记站未做。
- 验证：两探针 exit 0、自检 224/224 与 61/61、双跑同值（静态产物输出 sha256 `2d014e11…ba5e`、执行台
  `ae483f7e…deb1`）；索引格式专项 `cargo test --workspace --test evidence_index_format` 结果见任务记录。
  零行为代码、不跑全量（任务书口径）。
- 未接项：e0250.md 增补六「未决项」七条（路径层与航点切换帧／三角三原语位级／多成员簇／记录旗 0x200000
  支／放置链单位支与足迹数据／问题④余项／待桥项）。
- 下一刀=**写码**（C18..C21：单位行走每帧步进链＋三场景真字节向量回归＋位置读穿单一源＋不挂再施加；
  C22 钳制后写回），再取证=路径层〔地图装载态〕／三角表位级／放置链单位支。


## R40（2026-12-01 写码窗：运动域 E-0250 增补六消费刀——落码契约 C18..C22；纯消费零新 job）

- 窗口：battle 台账 R40（B6 写码窗；R39 下一刀=写码）。消费对象=e0250.md 增补六
  「落码契约」C18..C22（C23 寻路层＝阻塞登记不落）。零 REA job、零桥、零
  War3.exe 启动、零 attach；依据＝入库产物 `e0250h-walk-asm.txt`（asm 权威，
  步进链 30 余体逐句回读）与 `e0250h-walk-emu.txt`（验收向量，测试机械解析）；
  本窗新增盘面只读 .data 核对与两个执行台读数探针（`probe_e0269_trig_emu.py`→
  `e0269-trig-emu.txt`、`probe_e0250h_place_emu.py`→`e0250h-place-emu.txt`，
  各双跑同哈希）。任务记录=`.zcode/plans/battle-unitwalk-consume-20261201.md`；
  账目=e0250.md 消费注记七（勘正候选 29..33）＋e0269.md 增补段勘正。
- 落码（`crates/war3/src/`）：新子模块 `world_runtime/motion_walk_step.rs`
  （`WalkProvider`〔CPoPosCl；基点/速度/锚/cap 复用库内 provider 族四体〕／
  `WalkRecord`／`fold_angle`〔FUN_6f11fe70 新转录〕／`arrive_check`〔到点判定〕／
  `turn_diff`／`integrate_turn`〔速度积分＋限速转向〕／`install_speed`＋
  `cluster_limit_install`〔装速·簇内 T=min〕）、`world_runtime/motion_walk.rs`
  （`WalkClock`〔FUN_6f036fb0〕／`UnitWalkRuntime`〔attach／issue_move〔
  FUN_6f03d3e0→尾站序〕／advance〔到点后一帧清簇〕／position_world〔
  FUN_6f03d790 读穿〕／WalkPositionSource）；`tick_exec.rs` 位置读穿源
  （`UnitPositionSource` trait＋`TickExecCore::unit_position` 唯一取位函数——
  GetUnitX/Y/Loc、GroupEnumUnitsInRange/OfLoc、`world_state::script_units_face`
  经同一函数）；`motion_wire.rs` 对账增行走链并行挂接＋钳制后写回
  （C22＝放置链第⑤步）＋审计行三数与读穿两数；`world_entry.rs` 三处对账站与
  `motion_due_batch` 钩随同；C21 注记改标（motion_exec/chain/provider/dispatch/
  world_runtime.rs——再施加只属弹道核承载，弹道核行为零触碰）。
- **C19 验收（全量逐位）**：`tests/motion_walk_e0250.rs` 机械解析产物——直线
  20 行／原地转向 11 行／速度渐升 14 行的世界坐标／速度向量／基点／记录速度
  位型逐位相等（朝向＝活跃记录行逐位）；直线到点帧 103、停止位型
  `c5f2b667/44c3ffbc`、记录旗 `00010000`、帧 104 簇清空。入口 e2e（V-W8，
  真图 Booty Bay）：审计三数 61/61/61；接单后读穿＝脚本读侧＝实体快照逐位；
  到点＝入半径即停不吸附；`booty_walk arrived: frame=104`（产品帧 104＝执行台
  帧 103——第一步只装速、位置读数仍在起点）。
- **勘正候选 29..33**（消费注记七）：29＝契约/事实AH 的 cos/sin 地址对调
  （`6f054090`=sin、`6f0535a0`=cos——`6f0535a0` 体含象限 +1 相移）；30＝到点
  判定「返回 |diff|≥0.1」→ asm `|diff|≤[0x6fb593cc]` 才返 1，盘面位型
  3e4ccccd＝**0.2**（执行台计数 11cfd0=103/104 佐证）；31＝`[P+0xc4]`＝
  fold(rec.facing−P.facing)（事实AH 符号相反）；32＝「三角三原语位级模型未建」
  相对源码不成立（acos=C4 在库、sin/cos=E-0269 在库——C19 全量逐位即证）；
  33＝（归 E-0269）`jass_math::sin_cos_core` 两处转录错（插值参 0x0101→
  0x01010101、偶象限斜率差方向反写；旧五点锚值出自同源 oracle 误读
  sin(1.0)=0.84963，引擎真值 0.84147；已修＋锚点换引擎真值 26 点，
  `jass_enum_rng_e0269` 19/19）。
- **放置路径量化（新增登记）**：引擎设置位置 `FUN_6f03f020`＝哨兵量级
  （`FUN_6f10b490` 写 cell `[0x6fb66dec]`≈−1.28e5）上的截断式增量路径——
  读回世界坐标落在 0.25 单位格（(3599.4,2077.1) 读回 (3599.25,2077.0)；格点
  恒等）；产品读穿因此只对接过行走订单的单位作答，未在管单位回退放置事实
  （逐位不变）。
- 入口 0x11 点单流未切换（弹道步进链承载不变——`b8_motion_position_chain_real_map`
  到达点＝目标不动）；行走链订单面 `issue_move`＝宿主/测试显式；切换＝整合窗
  决策。
- 验证：隔离树（`git archive 839fe885`＋本窗文件叠加，testdata Junction）——
  定向 14 套件全绿（motion_walk_e0250 8/0、motion_wire_e0250 6/0、
  melee_parity_e2e_b8 4/0、motion_truth_e0250 19/0、motion_chain_e0250 3/0、
  motion_g_e0284 10/0、unit_cmdexec_e0250 6/0、motion_mapdomain_e0250 11/0、
  evidence_index_format 5/0、jass_enum_rng_e0269 19/0、melee_armed_e0269 3/0、
  melee_closure_audit_e0269 1/0、world_read_units_e0253 5/0、
  melee_world_units_e0253 3/0）；`cargo check --workspace --all-targets` exit 0
  （本窗文件零警告）；全量门与 build 见任务记录 §9。零 REA job、零
  War3.exe 启动、零 attach。
- 未接项：e0250.md 消费注记七（C23 寻路层／多成员簇／放置链单位支／清簇触发
  链本体／FUN_6f053df0／入口流切换／驱动站门控等价性／运行期值）。
- 下一刀=**取证班**（路径层〔地图装载态：查询对象 B 路径上下文/移动类型调度表
  初始化/`[P+0x90]` 来源/wpm 格〕／放置链单位支 `FUN_6f11b410`／放置路径量化
  闭合〔哨兵 cell 写方语境〕）＋运行期验证〔他机〕。

## R41（2026-12-01 取证窗：运动域 E-0250 增补七——路径层装载态＋A\* 逐式＋航点切换帧向量／放置链单位支／放置路径量化；纯取证零码零 job）

- 窗口：battle 台账 R41（B7 取证窗；R40 下一刀=取证班）。取证对象=e0250.md 增补六
  未决（路径层逐句与航点切换帧＝C23 阻塞、放置链单位支、放置路径量化语境）＋
  R40 新登记放置路径量化。零 REA job、零桥、零 War3.exe 启动、零 attach、零
  crates 触碰；依据＝Game.dll 真实字节（sha256 `e04d1716…c3a8`，副本
  `/d/Temp/w3-shot-20261123/Game.dll`）静态反汇编＋ unicorn `uc_emu32` 执行台。
  任务记录=`.zcode/plans/battle-pathev2-20261201.md`；账目=e0250.md 增补七
  （事实 AN..AR、勘正候选 34..36、落码契约 C24..C27、未决 1..6）。红线：装载态以
  「静态写站＋装载序钉值」闭，运行期值（[Agile+0x6c/0x70] 实值／BSS cell／调度表
  运行期内容）一概不读、不足写他机配方；步进/寻路式不入契约除非真字节对拍；R40 未接项
  与勘正候选只引用。
- **Q1 装载态写站＋装载序钉值（事实 AN）**：查询对象 B（`[mgr+0x250]`）路径上下文＝
  CLrPath 族；复位站 FUN_6f1127b0 钉 `[C+0x9c]=0`、`[C+0xb4]=[0x6fbb81d4]=0`、
  `[C+0x88]=0x200000`、`[C+0x74]=-1`、`[C+0x84]=0x19002bc`（懒建→`0x138802bc`）、
  `[C+0x48]=0x80`、`[C+0x78]=-1`、`[C+0x68]=0x80`；CPoPos 复位 FUN_6f10b490 写
  `[P+0x78/0x7c]=[0x6fb66dec]`（c7fa0040≈−128000.5 哨兵）、`[P+0x80/0x84/0x90/0x8c]=0`。
  移动类型调度表 0x6fbc5ff8（16×0x70）由静态初始化器 FUN_6f944720 经 CRT init 表
  0x6f003811（∈0x6f003470）构建（builder FUN_6f771b16、ctor FUN_6f1120c0＝bare ret）
  →盘面全零（装载序产物，运行期内容他机配方）。上下文全局 0x6fbc5fe8/5fec/5ff0/5ff4
  写方 FUN_6f114c20／FUN_6f113870；模式字由 `[C+0xb4]` 对常量 0.5(`0x6fb593f0`)／
  0(`0x6fbb81d8`)／1.5(`0x6fb59418`) 映到 {0,1,2,3}。
- **Q2 A\* 四体逐式（事实 AO）**：起估值 FUN_6f0f7170＝整数 octile——`max=15·max(|Δx|,|Δy|)`、
  `min=15·min`，`max>>2≥min` 走直线分支 `h=max`，否则定点细化（对角代价 21＝0x15、
  正交 15＝0xf）；纯函数钉值 h(16,0)=240、h(0,9)=135、h(7,7)=140、h(1,1)=20。优先式
  FUN_6f0f6c20＝`f=g+h`（f 落 node[+0x10]）；扩展 FUN_6f0f7ec0 弹堆取 f 最小、
  松弛 FUN_6f0f4390 写 g/parent。搜索预算 `[pf+0x68]=字[C+0x84]&0xffff`（=0x2bc=700）。
  单格可走性 FUN_6f0f5100：`(格值 & [pf+0xa4]) & 0xff000000≠0`→阻（边界另判）；
  格值 `&0xffffff==0xffffff` 走可走快径。
- **Q2 航点切换帧三向量（事实 AP，C23 验收向量）**：执行台 `probe_e0250i_pathev_emu.py`
  复用 walk_emu 台架（真管理器/格族/provider/簇生成器/CLrPath 真下发链），路径器
  pf=`[mgr+0x24c]`、真网格 768×384（格基 `[grid+0x28]`、每格 4 字节）。墙注入法＝
  目标格值高字节置 1（`0x01ffffff`）＋在 FUN_6f0f5100 入口单站钩子把
  `[pf+0xa4]` 强置 `0xff000000`——用真字节判定、零改指令，空格（`0x00ffffff`）与起点格
  （`0x00000000`）照常放行。三场景：
  - 场景 A 直行：17 节点沿行 249，起节点 h 真字节＝octile 模型逐位，g 步进∈{15,21}。
  - 场景 B 绕障：竖墙列 142 行 240..259 全实心→23 节点绕到墙顶行 239，零穿墙格。
  - 场景 C 穿障：同墙留缺口 (142,245)→17 节点经缺口穿障，零实心墙格。
  自检 21/21、exit 0、双跑同哈希（输出 sha256 `53032ff9…0312`、文件 sha256
  `98a34208…020d`）；末行给出此前全部输出 sha256 供独立复核。
- **勘正 34（重要）**：增补六 事实AI 称「A\* 退化、只推终点、航点切换帧不可得」——
  **仅适用于查询对象 B**（`[mgr+0x250]`，裸 1×1 退化态）。真实搜索走路径器
  pf=`[mgr+0x24c]` 的 768×384 真网格，做多格 A\*（扩展/松弛真实发生），绕障/穿障
  向量可稳定产出。勘正 35/36 见 e0250.md 增补七（模式字来源／装载序钉值口径细化）。
- **Q3 放置链单位支（事实 AQ）**：入口 FUN_6f03baf0 → 延迟条目构造 FUN_6f11b410
  （0x2c 字节条目，入环 `[0x6fbc6740]×0x2c+0x6fbc6850`）；谓词 FUN_6f11b550＝格距
  ≤entry[+8]；核心 FUN_6f0f6940（**未转录**，体级留他机/后续窗）。足迹数据
  `[rec+0xcc]='pPathingFootprint'` 经 FUN_6f327020（登记表 0x6fbe6114）取用。
- **Q4 放置路径量化（事实 AR，承 R40）**：FUN_6f03f020＝哨兵量级上的截断式增量路径；
  FUN_6f10b490 写哨兵 `[0x6fb66dec]≈−1.28e5`；读回世界坐标落 0.25 单位格（格点恒等）。
  C20（读穿单一源）兼容＝仅对接过行走订单的单位作答、未在管单位回退放置事实逐位不变——
  **只报告不改动**。
- 落码契约 C24..C27：C24 路径上下文装载态静态初值（供整合窗按装载序钉值填充）；C25
  A\* 估值/优先/扩展/松弛四体整数内核；C26 航点切换帧三向量作验收输入；C27 放置链
  单位支接口（entry 环/谓词/足迹，核体待补）。未决 6 条（真图装载态运行期填充/
  FUN_6f0f6940 搜索核体级/足迹数据/多成员簇 FUN_6f117d10 族/记录旗 0x200000 支
  FUN_6f11c4e0/清簇触发链）见 e0250.md 增补七。
- 验证：`probe_e0250i_pathev.py` 静态转录+扫描 8/8（`e0250i-pathev-asm.txt`，
  sha256 `426439f8…`）；`probe_e0250i_pathev_emu.py` 执行台 21/21 双跑同哈希
  （`e0250i-pathev-emu.txt`）。零 REA job、零 War3.exe 启动、零 attach、零 crates 触碰。
- 下一刀=**取证班**（运行期验证〔他机〕：真图装载态 [C+0x9c]/[P+0x90] 填充／
  FUN_6f0f6940 搜索核体级／足迹数据 [rec+0xcc] 填充／多成员簇与记录旗 0x200000 支／
  清簇触发链）→ 再写码窗消费 C24..C27。

## R42（2026-12-01 取证窗：运动域 E-0250 增补八——运动域路径收口五问〔放置搜索核／足迹 TGA 编码／多成员簇／旗 0x200000 与清簇触发链／调度表与掩码静态穷举〕；纯取证零码零 job）

- 窗口：battle 台账 R42（B8 取证窗；承接 R41 增补七）。取证对象=增补七未决项中无需启动
  War3.exe 即可静态闭合的五项（Q1..Q5），将真图运行期依赖收窄到不可再静态缩的最小集。
  零 REA job、零桥、零 War3.exe 启动/attach、零 `crates/` 触碰；依据＝Game.dll 真实字节
  （`e04d1716…0c3a`）零桥 capstone 静态转录＋全 `.text` 3,422,585 条指令穷举＋`uc_emu32`
  真字节对拍＋本地四档 MPQ 覆盖序（`War3Patch→War3xLocal→War3x→war3`）五份 SLK 与 161 份
  真档 `PathTextures\*.tga` 静态解析。任务记录=`.zcode/plans/battle-motion-pathclose-ev-20261201.md`；
  账目=e0250.md 增补八（事实 AS..AW、勘正候选 37..40、落码契约 C28..C32、收窄后他机配方）。
  R40/R41 既定勘正候选（24..36）只引用不重裁。
- **Q1 放置搜索核闭合（事实 AS，C28）**：`FUN_6f0f6940`（217 条全尸）与 `FUN_6f0f67b0` 共享
  slot 四档分类 `{<0.5→0, [0.5,1.0)→1, [1.0,1.5)→2, ≥1.5→3}`；单点先查首格、失败减预算进
  四向逆时针外扩环扫（跳表 `0x6f0f6bd4`：`0→6f0f77d0 上` / `1→6f0f7980 左` / `2→6f0f7ce0 下`
  / `3→6f0f7b30 右`；勘正候选 40），命中按 `out_flag` 输出整格或格心 `+0.5`；`FUN_6f03be10`
  以 `±8.0` 首宽、每轮外扩 `4.0` 至多 5 轮调 `FUN_6f0f67b0`（20 次采样，伪随机依赖 CRT thunk
  `0x6f001d80` 写 `[0x6fbb81d0]=−1.0`）。执行台三向量（首格可放 / 3×3 受阻 4 向×2 输出外扩命中 /
  9×9 全阻失败）＋slot 8 点＋5 轮外扩＋`FUN_6f11b410` 延迟条目环全与独立模型逐位一致。
- **Q2 足迹数据 `[rec+0xcc]` 对象库静态对接（事实 AT，C29）**：写链 `FUN_6f335730` →
  `FUN_6f20dfa0`（哈希表 `0x6fbe4610`）→ `CPathingFootprint` 构造器 **`FUN_6f200b00`**
  （`CPathingFootprint.cpp` vtable `0x6f970be8`），经 E-0046 `FUN_6f6f0640` 读 BGRA 后按
  **`R&1→0xD2`、`G≠0→|=0x04`（置 `[+0x64]|=1`）、`B&1→|=0x08`（忽略 Alpha）** 写入列主序格
  `grid[x*tga_h+y]`（`[+8]=tga_h`, `[+0xc]=tga_w`, 半尺寸 `×16.0`）。MPQ 五份 SLK 跨表 162 个
  `pathTex`/`pathTexDeath` 中 161/161 份真档 TGA 全部解出（编码恰好 5 值 `{0x00,0x08,0x0C,0xDA,0xDE}`）；
  执行台 8 份代表真档 TGA 跑 `FUN_6f200b00` 逐字节 100% 相等＋`FUN_6f211780` 格架吸附 64/64 逐位相等。
- **Q3 多成员簇逐句与向量（事实 AU，C30）**：`FUN_6f117f00` 递归聚类（纯欧氏阈 40/90；路径支
  `FUN_6f10ef30` 依赖查询对象 B）；`FUN_6f11a5a0` 先调 `FUN_6f116640` 算质心入 `[K+0x54/+0x58]`
  交 `FUN_6f11a030` 算群组方向，再以领队现位覆写 `[K+0x54/+0x58]`；群组限速 `FUN_6f1162a0` 门开时
  `FUN_6f1177b0` 取 `T=min(非 0x200000 成员 P.cap)`，`FUN_6f117d10` 钳 `min(T, rec.spd)`（含领队
  `0.95` 减速支）。执行台 4 场景（2 员 / 3+1 拆簇 / 4 员全簇 / 裸 ctxB 退化对照）质心与限速全过。
- **Q4 记录旗 `0x200000` 支与清簇触发链（事实 AV，C31）**：全 `.text` 仅两写站（`FUN_6f117a40`
  编队投影排序按优先级 `([P+0xd8]>>12)&0xf` 置位礼让、`FUN_6f11a2e0` 助手）；置位成员走
  `FUN_6f11c4e0`（`gate=1` 强制 `spd=0` 仅原地转向＋清路径）；`FUN_6f053df0` 朝向归一化＝软浮点
  `fmod(x,|y|)`（12 点真字节对拍，销 R40 `facing_mod_unclosed`）；清簇精确两阶段：帧 103 尾部
  `8ae0→9c30→da90→d6f0(0)` 解绑 `P.cluster=(−1,−1)`，帧 104 首部 `8360→9910` 摘除成员至 `K.n=0`
  触发 `FUN_6f116110` 清簇摘链（另 `K+0x80 bit 0x1000` 无领队门首帧即清簇）。
- **Q5 调度表与上下文静态穷举＋三则重要勘正（事实 AW，C32；勘正候选 37..39）**：
  - 移动类型调度表 `[0x6fbc5ff8,0x6fbc66f8)` 全 `.text` 恰 25 处引用：**16 项由 CRT `0x6f003470`
    调 `FUN_6f111e20` 静态写死相同 4 档** `{档0:(5000,3,800), 档1:(2000,2,300), 档2:(400,2,900),
    档3:(700,1,1100)}`，`FUN_6f944720` 实为 `_atexit` 析构器（勘正 37），零运行期 SLK 写站；
    间隔表 `0x6f9612ec = [10,10,64,32]` 为 `.rdata` 只读常量；CRT 11 个运动带常量全静算钉值。
  - **`[P+0x90]`/`[C+0xb4]` 实为 `flush_div32(max(collision,1.0))` 碰撞半径**（勘正 38）；
    **`[C+0x9c]` 实为 `movetp` 静态映射出的通行阻挡掩码 `(blk&0xffffff)|(blk<<24)`**（勘正 39：
    `foot/horse/hover→0x02000002`, `fly→0x04000004`, `float→0x40000040`, `amph→0x80000080`,
    `unbuild/_/none→0`，自身占格 `0xCA/0x00/0x08/0x00`），搜索预算真在 `word [C+0x84]`。
  - 他机配方由 6 项收窄至最小 2 项：①查询对象 B `[mgr+0x250]` 真图距离场态；②主路径器
    `[mgr+0x24c]` WPM/足迹叠写样本与 `[Agile+0x80]`/`[0x6fb593cc]` 现值核验。
- 验证：`probe_e0250j_pathclose.py` 180/180 PASS 双跑文件 sha256 `1b21c33e…20d5`；
  `probe_e0250j_pathclose_emu.py` 169/169 PASS 双跑文件 sha256 `30ae6a05…bc26`；
  `cargo test --workspace --test evidence_index_format` 见任务记录。零行为码不跑全量。
- 下一刀=**写码窗**（消费 E-0250 增补七 C24..C27 ＋ 增补八 C28..C32：A\* 路径层＋静态调度表/掩码半径＋放置搜索核/足迹 TGA 编码/格架吸附＋多成员簇限速/质心/礼让＋朝向归一化＋两阶段清簇）或他机最小 2 项运行期核验。

## R43（2026-12-01 B8-W 写码窗：E-0250 增补七「落码契约」C24..C27 消费——A\* 四体整数内核＋768×384 格编码与单格通行＋三场景真字节父链回归＋CLrPath/CPoPos 复位与重算节流＋单位行走 C24 瞄点接口＋放置链单位支 0x2c 延迟条目环与谓词；纯消费零新 job）

- 窗口：battle 台账 R43（B8-W 写码窗；消费 E-0250 增补七 C24..C27；开工基 `38e59e60`，零 REA job、零 War3.exe 启动/attach）。任务记录=`.zcode/plans/battle-pathfind-consume-20261201.md`；消费注记=`docs/evidence/e0250.md` 消费注记八。注：R42 增补八（C28..C32）已先落 main，本刀严守 C24..C27 范围并在字段注记/阈值上对齐 R42 勘正（`DAT_6fbb81d8=1.0`、`[C+0x9c]`＝阻挡掩码、`[C+0xb4]`/`[P+0x90]`＝碰撞半径）。
- **落码面**：
  - `crates/war3/src/world_runtime/motion_pathfind.rs`：**C25** 768×384 `PathGrid`（4B/格、空可走 `0x00ffffff`、覆盖链 `[grid+0x78]`、`FUN_6f0f5100` `cell_passable` 与外部覆盖链 hook、`FUN_6f0f5460` `ring8_blocked_mask`）；**C26** A\* 四体整数内核（`octile_h` `FUN_6f0f7170` 正交 15 / 对角 21、36B 等价 `AStarNode`、1-based `f=g+h` 最小堆——盘面只读复核 `FUN_6f0f4b50` 入堆 `<=` 上滤与 `FUN_6f0f49a0` 出堆 `<=` 选右子、8 邻禁切角扩展 `FUN_6f0f7ec0/7ff0`、单邻松弛 `FUN_6f0f6cc0`、预算 `[pf+0x68]` 耗尽回退最佳节点 `[pf+0x9c]`）；**C24** `WaypointPath`（A/B 航点数组，`FUN_6f0f4520` 格心 `+0.5` 与首末点替换）。
  - `crates/war3/src/world_runtime/motion_pathfind/ctx.rs`：**C27** `LrPathContext`（`FUN_6f1127b0` 复位→懒建 `0x138802bc`）、`CPoPosResetState`（`FUN_6f10b490` `-128000.5`=`0xc7fa0040`）、`MoveTypeDispatchTable`（16×0x70 静态零表与 `FUN_6f114a60` 门，不填运行期猜测值）、`RecalcThrottle`（`FUN_6f115060` 节流槽）；**放置链单位支** `PlacementDeferredEntry`（0x2c 字节 `FUN_6f11b410`）、`PlacementDeferredRing`（`[0x6fbc6740]`/`0x6fbc6850`）、`placement_distance_predicate_b550`（`FUN_6f11b550`），搜索核 `FUN_6f0f6940` 与足迹数据 `[rec+0xcc]` 显式 `Unsupported`。
  - `crates/war3/src/world_runtime.rs` 注册 `pub mod motion_pathfind;`；`motion_walk_step.rs` 开放 `step_record_with_aim`（不改 C18 步进公式）；`motion_walk.rs` 开放 `set_path_grid` / `waypoint_path_of` / `current_aim_of`（未装网格默认沿用下单目标回退，装有网格按 A/B 航点切瞄点）。
- **验收**：新套件 `crates/war3/tests/motion_pathfind_e0250.rs` **9/9**（机械解析 `e0250i-pathev-emu.txt`：`octile_h` 8/8、场景 A 直行 17 节点 / 场景 B 绕障 23 节点 / 场景 C 穿障 17 节点全部 `(idx, cell, key, g, h, parent)` 及 `f7ec0`/`f5100` 调用数 **100% 逐位一致**，另验预算截断、覆盖链阻挡、C27 复位/节流、0x2c 谓词/`Unsupported`、`motion_walk` 绕障航点切换）；运动全套与 e2e 零回归（12 套全绿）；`cargo check --workspace --all-targets` 零新告警；隔离树（基 `38e59e60`，他窗在途改 `render/`）`./war3rs.ps1 test` **EXIT=0，321 块 3233 passed / 0 failed / 0 ignored / 0 SKIP_ENV**，`./war3rs.ps1 build` **EXIT=0**（release 1m 11s）。
- **边界与未决补记**：① `motion_walk.rs::advance` 中间航点切换阈 `min(radius, 0.5)` 为工程承载（非引擎值；引擎推进体 `FUN_6f112230`/`1123b0`/`1137c0`/`112890` 汇编在库但未立契约与向量）；② 预算耗尽回退支按 `FUN_6f0f4860` (`0x6f0f4902..0x6f0f4930`) 调 `FUN_6f0f4520(best_node)` 沿父链压多点实现（对应增补六 事实AI 简述），尚缺 `uc_emu32` 真字节向量。
- 下一刀=**写码窗**（消费 E-0250 增补八 C28..C32：放置搜索核 `FUN_6f0f6940/6f0f67b0`、足迹 TGA 编码与 64 格架吸附、多成员簇聚类/质心/限速、旗 `0x200000` 礼让与朝向归一化/两阶段清簇、16×4 CRT 静态调度表与 `movetp`/`collision` 映射）或他机最小 2 项运行期核验。

## R44（2026-12-01 H1 取证窗：对局线英雄系统 E-0308——Q1–Q5 静态全链＋uc_emu32 真字节对拍＋四档 MPQ 解析；纯取证零码零 job）

- 窗口：battle 台账 R44（H1 纯取证窗；开工基 `38e59e60`，提交基 `a40cd9fd`；零 `crates/` 行为码、零 REA job、零 War3.exe 启动/attach）。任务记录=`.zcode/plans/battle-hero-ev-20261201.md`；新登证据档=`docs/evidence/e0308.md`（全库核号零占用）。
- **Q1 英雄判定与 `CAbilityHero` 布局**：`IsHeroUnitId(0x6f1e7b50)` 为纯位运算 `((id>>24)-0x41)<=0x19`；全部 18 名 `Hunit` 英雄 native 共用统一门（含 `IsUnitIllusion@0x6f1e88c0` bit30=`0x40000000` 排斥）；`FindAbility(0x6f46f440)` 快表槽 `0x41486572`=`'AHer'`→`[CUnit+0x1f0]`（登记 E-0257 L572/L627 `'AHre'` 字面拼写勘误候选）；`CAbilityHero` RTTI `TD=0x6fb9b7d4`/`COL=0x6faa1a6c`/`vt=0x6f9e8270`/`sizeof=0x144`（CRT `0x6f00e580`），`+0x6c..+0x140` 全字段偏移由 ctor(`0x6f5097d0`)/Setup(`0x6f50b930`)/Save·Load(`0x6f50c950/0x6f50be90`) 三通道锁定；`Primary` 编码（`0x6f64f61b`）为 `1=STR`/`2=INT`/`3=AGI`。
- **Q2 经验表与升降级**：全部 46 项英雄常量位于 **`Units\MiscGame.txt`**（`War3Patch.mpq` 6145B 生效；`Units\MiscData.txt` 零英雄键）；`MiscInit_XPTables(0x6f02adb0)` 用截断软浮点递推 `NeedHeroXP`（`x=i+2` 且末项复制倒数第二项，默认 `[200,500,900,1400,2000,2700,3500,4400,5400,5400]`）、`GrantHeroXP`、`HeroFactorXP`、`GrantNormalXP`；`AddHeroXP(0x6f50a9d0)` 闭合 JASS 通道（`rate/creep/TWN` 三旗=0）、`SuspendHeroXP`（`[+0xec]`）、战斗野怪跨级折算（`raw=1000,hXP=0.8,creep=1 → Lv3 xp=573`）、技能点 5 槽总上限截断与升级事件 `0x80229`/`0x8024e`；实锤 `SetHeroXP` 仅升不降与 **`SetHeroLevel(u,1)` 怪癖**（Lv1 0 XP 升至 Lv2 200 XP）；闭合 `UnitStripHeroLevel(0x6f50df50/0x6f50dd30)` 4 步降级与技能回收。
- **Q3 三围读写与 8 项衍生刷新**：`[+0x94]`/`[+0xa8]`/`AGILE[+0x7c]` 已含绿字加成，`includeBonuses=0` 经 `Unit_CollectHeroBonuses(0x6f46f570)` 扣回；`SetHeroStr/Int` 的 `permanent` 仅透传为 `ModifyMaxLife(0x6f633000)`/`ModifyMaxMana(0x6f652fa0)` 的 `mode=2/1`（`mode=1` 保百分比、`mode=2` 同幅增减且活体 HP 保底 1.0）；`SetHeroAgi` 忽略 `permanent`；8 项衍生公式全部采用 E-0250 截断软浮点增量应用（含 Str 加血乘玩家 Handicap `[player+0x29c]`），3 英雄×2 等级真字节 0 ULP 全对拍。
- **Q4 技能点与学习**：`AHer_GetSkillReqHeroLevel(0x6f50c880)` 为 `reqLevel + (levelSkip ?: HeroAbilityLevelSkip) * curLv`；`SelectHeroSkill(0x6f50bd70)` 闭合 5 槽匹配（含 `'AUfa'→'AUfu'` 别名）、上限/前置校验、`FindAbility` 添加/升级、扣点与双事件 `0x8022a`/`0x8024f`。
- **Q5 复活与玩家英雄表**：`ReviveHero(0x6f678380)` 经 5 门控（含人口上限 `FoodCeiling`）→清 `[player+0x2b4]` 待复活槽→发 `REVIVE_START(0x8022c/0x80251)`→`vt+0x180(0x6f67a920)→0x6f635de0→vt+0xdc(0x6f661d60)→0x6f633ec0→FUN_6f03baf0`（对接 E-0250 放置链邻位搜索）→`Unit_ReviveFinalize(0x6f677ef0, flags=0x502)` 置**满血 + `mana0`（区分祭坛复活 `0x6f3e4a20` 的 `HeroReviveLifeFactor`）**、清死旗→特效→发 `REVIVE_FINISH(0x8022e/0x80253)`；`CachePlayerHeroData(0x6f23e390)` 排名分 `score=(lv*100000+xp)*10+S+I+A`（同分按 `[unit+0xc]` 升序）维护 `[player+0x2e4..0x2ec]` 单调最优快照。
- **验收与产物**：`probe_e0308_hero_static.py` **123/123 PASS**（双跑 sha256 `be3e8935…520a7`）、`probe_e0308_hero_emu.py` **62/62 PASS**（双跑 sha256 `5120a075…19ca`）；`cargo test --workspace --test evidence_index_format` 5/5 绿；零行为码不跑全量。首批可落码契约 **H1–H6** 与未决 **U-H1..U-H6** 见 `docs/evidence/e0308.md`。
- 下一刀=**写码窗**（消费 E-0308 契约 H1–H6：英雄状态容器＋`MiscGame.txt` XP 表＋升降级＋三围/8 项软浮点衍生刷新＋技能学习＋复活与英雄排名缓存），或继续运动线 C28..C32 消费刀。

## R45（2026-12-01 I1 取证窗：对局线物品与库存系统 E-0309——Q1–Q5 静态全链＋uc_emu32 真字节对拍＋四档 MPQ 解析；同步闭合 E-0308 U-H5 物品三围绿字面；纯取证零码零 job）

- 窗口：battle 台账 R45（I1 纯取证窗；开工基 `998d0f81`；零 `crates/` 行为码、零 REA job、零 War3.exe 启动/attach）。任务记录=`.zcode/plans/battle-item-ev-20261201.md`；新登证据档=`docs/evidence/e0309.md`（全库核号零占用）。
- **Q1 `CItem` 布局与 `ItemData.slk`**：`CItem` `vt=0x6fa4a2ec`；锁定 `+0x20` 10 枚标志位（`0x1` hidden、`0x8` invulnerable、`0x40` perishable、`0x80` dropOnDeath、`0x100` pickedUpOnce、`0x200` usable、`0x400` droppable、`0x800` powerup、`0x1000` zeroCharges 哨兵、`0x2000` pawnable）与 `+0x30` type_id、`+0x80` user_data、`+0x84` charges、`+0x8c..90` 持有者、`+0x98/+0x9c` 4 槽能力数组；`CItemClass` 串→枚举 `0x6f63a8e0`（含原版拼写 `'miscellanous'`→6、未知→7）真字节 9/9 对拍；`SetItemCharges@0x6f1f5b50` 夹紧与 `0x1000` 哨兵真字节 6/6 对拍；`Units\ItemData.slk` 在 `War3Patch.mpq` 胜出（130848B，273 行×35 列）。
- **Q2 `CAbilityInventory` 6 格槽与增删查**：`CAbilityInventory` `vt=0x6f9fab6c`（`[CUnit+0x1f8]`，`+0x6c` 容量、`+0x70` 槽数组 stride `0xc`）；真字节对拍 `Unit_HasInventory@0x6f6518d0`（5 态）、`AInv_GetSize@0x6f53b1e0`（`min(level_slots, cap)` 4 态）、`Unit_CanAddItem@0x6f651470`（全部 6 路错误码 `0x00/0x12/0x98/0xd4/0xd6/0x11`）；闭合 `Unit_AddItem@0x6f64be90` powerup 分流（入槽 `0x6f524800` vs 即用 `0x6f54e550`）、`Unit_RemoveItem@0x6f6775b0` 脱槽落地与 6 枚物品事件码（`0x80230..232` / `0x80255..257`）。
- **Q3 使用、4 槽能力挂载与 `GetManipulatedItem`**：`UnitUseItem/Point` 经 `CItem_GetOrder@0x6f63ab40`（门控 `usable 0x200`）派发命令；`CItem_Activate@0x6f6387f0` 解析 `abilList` 上限 4 槽挂载，powerup 即发 `PICKUP` 并经 `[+0x54]->vt[0]` 销毁；`CItem_Detach@0x6f63d220` 发 `DROP` 并倒序卸载；`GetManipulatedItem@0x6f1e32e0` 跳表精确覆盖上述 6 枚事件码。
- **Q4 物品被动加成对接英雄三围（闭合 E-0308 U-H5 物品三围写入槽）**：全镜像 499 个 `CAbility*`/`CItem*` TypeDescriptor 扫描锁定 `CAbility*` 的 `vt+0x2d4` 共有 16 个实现（基类 `0x6f3fa600` + 15 个覆写）；真字节对拍 `CAbilityAttributeBonus@0x6f53d100`（`+0x94/+0x8c/+0x90` → `buf1+0x50(STR)/+0x54(AGI)/+0x58(INT)`）、`CAbilityAttributeModSkill@0x6f53d510`（`+0x88/+0x80/+0x84` → 同三槽）以及 Defense/MoveSpeed/AttackSpeedBonus 写入槽。
- **Q5 商店库存与物品池**：`AddItemToStock@0x6f3d85a0` 维护 `+0xcc` 槽表、`AddItemToAllStock@0x6f3d8770` 广播 `'Asid'`；`CItemPool` (`vt=0x6f970898`) stride-8 权重表与 `ItemPool_Add@0x6f2098a0` 真字节 5/5 对拍；`ChooseRandomItem/Ex@0x6f639b20` 遍历 `CItemDB` 链表过滤。
- **验收与产物**：`probe_e0309_item_static.py` **50/50 PASS**（双跑 sha256 `fe93698c…53d5`）、`probe_e0309_item_emu.py` **45/45 PASS**（双跑 sha256 `9d01cccf…3826`）；`cargo test --workspace --test evidence_index_format` 5/5 绿；零行为码不跑全量。首批可落码契约 **I1–I6** 与未决 **U-I1..U-I4** 见 `docs/evidence/e0309.md`。
- **增补一（同窗续班）**：闭合 `U-I1`（`CItem_ConsumeCharge@0x6f63df90` 四态真字节对拍 + `Unit_EmitUseItem@0x6f660470` `0x80232/0x80257`）、`U-I2`（`vt+0x1c`=`'AIab'`/`'Aamk'`、`vt+0x80@0x6f53f5f0` 读 `DataA1/DataB1/DataC1`→`+0x8c/+0x90/+0x94`）、`U-I4`（`PlaceRandomItem@0x6f222820` 全局 RNG `[0x6fbc5fb0]` 权重抽取 + `ItemPoolRemove@0x6f226c60` 保序左移，真字节 5/5 对拍）；探针升至静态 **65/65 PASS**（sha256 `486d349e…7413`）+ 真字节 **62/62 PASS**（sha256 `1505d869…d051`），仅余 `U-I3`。
- 下一刀=**写码窗**（消费 E-0309 契约 I1–I6：物品对象与 `ItemData.slk`＋6 格库存状态机与 6 事件码＋4 槽能力挂载与英雄三围绿字加成对接＋物品池权重表），或消费 E-0308 英雄契约 H1–H6。

## R46（2026-12-01 H2-W 写码窗：E-0308 英雄系统首批契约 H1–H6 消费＋20 个已证英雄 native 接入 JASS 桥；纯消费零新 job）

- 窗口：battle 台账 R46（H2-W 纯消费写码窗；消费 E-0308 H1–H6；开工基 `92644a79`，零 REA job、零 War3.exe 启动/attach）。任务记录=`.zcode/plans/battle-hero-consume-20261201.md`；消费注记=`docs/evidence/e0308.md` 消费注记一。
- **落码面**：
  - `crates/war3/src/world_runtime/hero.rs` + `hero/{xp,attrs,skills,revive}.rs`：
    - **H1**：`is_hero_unit_id`、`PrimaryAttr`、`HeroAbilitySlot`、`HeroState`（挂入 `UnitRecord::hero: Option<HeroState>`，幻象 `flags_5c & 0x4000_0000 != 0` 在全部 18 名 `Hunit` native 入口被拒）。
    - **H2**：`MiscGameHeroConstants::parse_misc_text`（支持 `war3mapMisc.txt` 覆盖）＋`HeroXpTables::from_constants`（E-0250 截断软浮点建四表）＋`AddHeroXP`（JASS 通道＋野怪跨级折算＋`0x80229`/`0x8024e`）、`GetHeroXP`、`SetHeroXP`（只升不降）、`SuspendHeroXP`、`GetHeroLevel`、`SetHeroLevel`（含 Lv1 0 XP 传 `target=1` 升 Lv2 200 XP 怪癖）、`UnitStripHeroLevel`（4 步降级与技能回收）。
    - **H3**：`GetHeroStr/Agi/Int(includeBonuses)`（预留绿字扣回钩子）＋`SetHeroStr/Agi/Int(val, permanent)`（`SetHeroAgi` 忽略 `permanent`；`Str/Int` 映射 `mode=2/1` 且活体 HP≥1.0）＋8 项衍生软浮点增量刷新（含 Str 加血乘 `player_handicap`）。
    - **H4**：`GetHeroSkillPoints`＋`SelectHeroSkill`（5 槽含 `'AUfa'→'AUfu'` 别名、`req = reqLevel + (levelSkip ?: HeroAbilityLevelSkip) * curLv`、双事件 `0x8022a`/`0x8024f`）。
    - **H5/H6**：`ReviveHero`/`ReviveHeroLoc`（5 门控含 `FoodCeiling`、待复活槽移出、放置链回调接口、满血+`mana0`、清死旗、顺序发 `0x8022c/0x80251` 与 `0x8022e/0x80253`）、`CachePlayerHeroData`（打分排名＋单调最优快照）、`SetReservedLocalHeroButtons` headless 计数记录。
  - `crates/war3/src/script_runtime/hero_natives.rs` + `tick_exec.rs`（最小增量路由）：接入 20 个已证英雄 native；`GetHeroProperName` 因 U-H1 保留显式 `TableUnsupported`。
- **验证（聚焦口径，全量未跑）**：`battle_hero_e0308` **7/7**（机械对拍 `e0308-hero-emu.txt` V1–V6 含 `War3Patch.mpq\Units\MiscGame.txt` 真档解析、3 英雄×2 等级 8 项衍生 0 ULP、20 native JASS 桥 e2e）；`native_coverage_audit_e0211` **2/2**（英雄族 `20/21` 有臂）；`melee_closure_audit_e0269` **1/1**、`melee_parity_e2e_b8` **4/4**、`attack_chain_e0257_e0247` **47/47**、`evidence_index_format` **5/5**；`cargo check --workspace --all-targets` 零错误零新告警；单文件 `rustfmt --edition 2021` 完毕。
- **下一刀**：消费 E-0309 契约 I1–I6（物品与库存），或消费 E-0250 增补八 C28..C32（运动线）。

## R47（2026-12-01 S1 取证窗：对局线非攻击技能与施法链（Spell/Ability）＋订单下发（Issue*Order）桥接 E-0310——Q1–Q5 静态全链＋uc_emu32 真字节对拍＋四档 MPQ 解析；纯取证零码零 job）

- 窗口：battle 台账 R47（S1 纯取证窗；开工基 `92644a79`，提交前对账至 `3b7ffcd2` 顺延 R47；零 `crates/` 行为码、零 REA job、零 War3.exe 启动/attach）。任务记录=`.zcode/plans/battle-spell-ev-20261201.md`；新登证据档=`docs/evidence/e0310.md`（全库核号零占用）。
- **Q1 技能挂载、等级、永久位、玩家禁用门与 `AbilityData.slk`**：全镜像 RTTI 锁定 493 个 `CAbility*` 与 7 个 `COrder*`；`CAbility` (`vt=0x6f9957ec`, `'abil'`) 布局钉定（`+0x20` 标志、`+0x24/+0x28` 链表 `next`、`+0x30` unit、`+0x34` abilityId、`+0x38` 永久引用计数、`+0x3c/+0x40/+0x44` 三重禁用/隐藏计数门、`+0x4c` `targs`、`+0x50` 0-based 等级、`+0x54` `CAbilityDefData`）；真字节对拍 `CAbilityDefData` 逐级 `stride 0x68` 读取核（20 个 getter 静态映射 `AbilityData.slk` 799 行×95 列与 `AbilityMetaData.slk` 748 行×26 列，`War3Patch.mpq` 生效）、`Get/Set/Inc/DecUnitAbilityLevel`（**实锤 `IncUnitAbilityLevel@0x6f1e7340` 0-based 对比 1-based `GetMaxLevel` 的原版 `max+1` 特性**）、`UnitMakeAbilityPermanent@0x6f1fafa0`、`Player_SetAbilAvail@0x6f229900`/`Player_IsAbilAvail@0x6f2097e0`（`[player+0x2d0]`，默认可用=1）。
- **Q2 `CAbilitySpell` (`'AAsp'`, `vt=0x6f997dbc`) 通用施法状态机与冷却**：`OnEvent@0x6f408360` 9 路跳表（`0xd0144` 打断、`0xd015f/160` 就位、`0xd01bb/bc/bd/be` 四计时器）；真字节 11/11 对拍 `AAsp_vt3dc_PreCheck@0x6f3ded20` 全部 7 级门控（`0xdd` 禁用/幻象、`0xd1` 蓝量、`0xd2` 冷却、`0xb9` 沉默、`0xb8` 玩家禁用/科技、`0x54` 物品无充能、`0x00` 通过）；闭合 `CAbilitySpell_Init@0x6f3fea20` 三时间槽（`+0x84 Cast`、`+0x8c castpt`、`+0x94 castbsw`）、5 阶段施法链（`CHANNEL 0x6f3de440` → `CAST 0x6f3dde90` → `EFFECT 0x6f3edc40` + `Spell_OnEffectCostCD 0x6f3da3c0` 扣蓝→`vt+0x394`→冷却真字节 3/3 时序对拍 → `FINISH 0x6f3f0c60` → `ENDCAST 0x6f3eecb0` + `CItem_ConsumeCharge@0x6f63df90`）与打断跳过 `FINISH` 直发 `ENDCAST`；真字节对拍 `UnitResetCooldown` → `Abil_ResetCooldown@0x6f3da2a0`（仅剩余 `> 0.01f` `0x3c23d70a` 时取消并重排 `0.01f` `0xd01be`）。
- **Q3 5 阶段双事件码与 `GetSpell*`**：锁定 10 枚事件码（玩家 `0x80310..314` / 单位 `0x80321..325`）、5 发射站唯一/全部 callers、事件对象偏移（`+0x20/+0x24` unit、`+0x2c/+0x30` ability）与 `CAbilitySimpleSpell` (`'AAsm'`, `vt=0x6f9981b4`) 目标三槽（`+0xe4/+0xe8` widget、`+0xf8` X、`+0x100` Y）；`GetSpellAbilityId@0x6f1e4dd0` 14/14 真字节对拍（含非施法事件 null 门）。
- **Q4 `IssueImmediate/Point/TargetOrder*` 桥接闭环**：提取 `0x6f46a570` 348 条静态订单名↔ID 表；真字节对拍 `Unit_CanIssueImm@0x6f680540`（`0xd0004/0xd0005` + 三重禁用门）、`OrderErrorOk@0x6f1f1930`（`0`/`0xdc` 允许）、`GetIssuedOrderId@0x6f1e2b60`（6 事件码 `0x80226..228`/`0x8024b..24d` + `0xd0142` 空哨兵）；闭合 `Unit_SubmitOrder@0x6f662bf0`（瞬发 `vt+0x22c` + 500 条队列上限 `[+0x1b4]`）→ `OrderStart@0x6f65d4b0` → `OrderDispatch@0x6f65c590`（`0x6f6680b0` 按 `vt+0x248` 最小优先级路由）→ `abil->vt[0x0c]` 闭环；Q5 明确划出 300+ 具体派生技能 `vt+0x394` 效果体留待后续分族窗。
- **验收与产物**：`probe_e0310_spell_static.py` **140/140 PASS**（双跑 sha256 `a8f6fc8d…336d`）、`probe_e0310_spell_emu.py` **101/101 PASS**（双跑 sha256 `c53dd8a8…189d`）；`cargo test --workspace --test evidence_index_format` 5/5 绿；零行为码不跑全量。首批可落码契约 **S1–S6** 与未决 **U-S1..U-S4** 见 `docs/evidence/e0310.md`。
- **下一刀**：**写码窗**消费 E-0310 契约 S1–S6（技能容器与 `AbilityData.slk`＋通用施法状态机＋10 枚施法事件/`GetSpell*`＋`Issue*Order*` 桥接），或消费 E-0309 契约 I1–I6（物品与库存），或消费 E-0250 增补八 C28..C32（运动线）。

## R48（2026-12-01 Q1 取证窗：对局线任务／排行榜／多面板系统 E-0311——Q1–Q4 静态全链＋uc_emu32 真字节对拍＋75 native 全归档；纯取证零码零 job）

- 窗口：battle 台账 R48（Q1 纯取证窗；开工基 `92644a79`，提交前对账至 `40e65e2b` 顺延 R48；零 `crates/` 行为码、零 REA job、零 War3.exe 启动/attach）。任务记录=`.zcode/plans/battle-quest-board-ev-20261201.md`；新登证据档=`docs/evidence/e0311.md`（全库核号 E-0311 零占用）。
- **Q1 任务系统（`CQuest`/`CQuestItem`/`CQuestManager`）**：锁定 3 类 CRT 精确 `sizeof`（`0x58`/`0x34`/`0x3c`）、`CQuest+0x24` 5 枚位标志（`0x01` completed、`0x02` required、`0x04` discovered、`0x08` failed、`0x10` enabled；`CreateQuest` 初值 `0x16`）、3 串偏移（`+0x34`/`+0x40` 经 `0x6f1fba20` 含 TRIGSTR，`+0x4c` iconPath 经 `0x6f0516f0` 绕过 TRIGSTR）、`TSExplicitList` 尾插序、`FlashQuestDialogButton`/`ForceQuestDialogUpdate` 经 `CGameUI` (`0x6f355170`/`0x6f34eb60`/`0x6f34f230` 播 `'QuestLogModified'`) 刷新链；真字节实证 `CQuest::vt+0x5c@0x6f210000` 递归销毁子项但未调自身基类 `CAgent::vt+0x5c@0x6f0385d0`。
- **Q2 排行榜（`CLeaderboardWar3`/`CLeaderboard`/`CLeaderboardList`）**：锁定双层懒建架构（`0x6f214320`→`"Leaderboard"`）、`CLeaderboardWar3` (`0x44` B) / `CLeaderboard` (`0x198` B) / `CLeaderboardItemData` (`0x70` B，`showIcon` 创建硬编码 `0`、颜色默认取 `0x6f3266a0` 玩家队色）、ARGB8888 低 8 位截断无夹紧打包、`CPlayer+0x2f0/2f4` 绑定槽与 `LeaderboardDisplay` 本地玩家门、`CLB_UpdateSize` 24 行上限；真字节嵌套执行 `CLeaderboardList::SortItems@0x6f3b5260` 全部 6 个真实 x86 比较器（`MSVCR120!qsort`＋`Storm!#508`=`strncmp` 大小写敏感）。
- **Q3 多面板（`CMultiboardWar3`/`CMultiboardItemWar3`/`CMultiboard`）**：锁定 `CMultiboardWar3` (`0x50` B)、`CMultiboardItemWar3` (`0x30` B 坐标句柄，不校验越界且 `ReleaseItem` 仅释句柄)、`CMultiboard` (`0x1bc` B，缺省宽 `0.03f` / 图标 `'MultiboardDefaultIcon'`)、`CMultiboardRowData` (`0x58` B) / `CMultiboardElementData` (`0x34` B，ctor 宽 `0.01f`)；真字节对拍扩缩容全链（扩容新行拷 6 项含 `defaultValue` vs 新列拷 5 项无 `defaultValue`；缩列释放尾格；**缩行 `4×1→1×1` 实证原版递增下标删行 bug：`[mb+0x1b0]=1` 但底层链表残留 2 行 `["R0C0","R2C0"]`**）；闭合 E-0209 未决 #3 三事件（`0x1a0387` 最小化 / `0x1a0388` 展开 / `0x1a0389` 同盟资源共享 4 列重建）与 `CGameUI+0x3b0` 压制位。
- **Q4 75 native 全归档与验证**：全表 75 个 native（Quest 21 + Leaderboard 27 + Multiboard 27）归档为 `DATA_PURE=31 / DATA_UI=41 / UI_ONLY=3`；`probe_e0311_quest_board_static.py` **142/142 PASS**（双跑 sha256 `7098c44a…1cd9c9`）、`probe_e0311_quest_board_emu.py` **96/96 PASS**（双跑 sha256 `f0dee624…8de927f`）；`cargo test --workspace --test evidence_index_format` 5/5 绿；零行为码不跑全量。首批可落码契约 **Q1–Q6** 与未决 **U-Q1..U-Q5** 见 `docs/evidence/e0311.md`。
- **下一刀**：**写码窗**消费 E-0311 契约 Q1–Q6（任务／排行榜／多面板三套容器与 75 native JASS 桥接），或消费 E-0310 S1–S6 / E-0309 I1–I6 / E-0250 增补八 C28..C32。

## R49（2026-12-02 I2-W 写码窗：E-0309 物品与库存系统首批契约 I1–I6＋增补一 U-I1/U-I2/U-I4 消费＋已证物品 native 接入 JASS 桥；纯消费零新 job）

- 窗口：battle 台账 R49（I2-W 纯消费写码窗；开工基 `6932967a`〔任务书所记 `6ce6e3d4` 已被 M13/W15 两次提交前移〕；零 REA job、零 War3.exe 启动/attach）。任务记录=`.zcode/plans/battle-item-consume-20261202.md`；消费注记=`docs/evidence/e0309.md` 消费注记一。
- **落码面**：
  - `crates/war3/src/world_runtime/item.rs`＋`item/{slk,inventory,pool,bonus}.rs`：
    - **I1**：`CItem` `+0x20` 十标志位、`SetItemCharges@0x6f1f5b50` 夹紧＋`0x1000` 哨兵、`CItemClass` 串→枚举 `0x6f63a8e0`（含原版拼写 `'miscellanous'`→6、未知→7）、`Units\ItemData.slk` 行视图（覆盖序读档复用 `objdb::EffectChain`）。
    - **I2/I3/I4**：`AbilityInventory`（'AInv'）六格槽、`Unit_HasInventory` 5 态、`AInv_GetSize=min(level_slots,[+0x6c])`、`Unit_CanAddItem` 六路返回码（`0x00/0x12/0x98/0xd4/0xd6/0x11`）、`Unit_AddItem` 入槽 vs powerup 分流、`Unit_RemoveItem`、`CItem_Activate` 4 槽 `abilList` 挂载／`CItem_Detach` 倒序卸载、`CItem_GetOrder` usable 门、6 枚物品事件码（`0x80230..232`/`0x80255..257`）与三发射体键对、`GetManipulatedItem` 跳表两路、`CItem_ConsumeCharge@0x6f63df90` 四态（U-I1）。
    - **I5＋U-I2**：`vt+0x2d4` 写入槽（`CAbilityAttributeBonus` 'AIab'／`CAbilityAttributeModSkill` 'Aamk'／Defense／MoveSpeed／AttackSpeed＋基类空桩）、`Unit_CollectHeroBonuses` 三围汇总、`'AIab'` `DataA1/B1/C1` 装载；`hero/attrs.rs` 增 `apply_attr_bonus_delta{,_with_targets}`（绿字注入三槽＋8 项衍生缓存刷新）。
    - **I6＋U-I4**：`CItemPool` 权重表（新增／同键覆写／`RemoveItemType` 保序左移）与 `PlaceRandomItem` 抽取核（软浮点累加、严格 `acc > r`、兜底槽 0；阈值 r 显式给定）。
  - `crates/war3/src/script_runtime/item_natives.rs`＋`tick_exec.rs` 最小增量：19 native 入桥、3 名显式拒（`PlaceRandomItem`〔阈值生成体 `0x6f8806a0` 未证〕／`ChooseRandomItem`／`ChooseRandomItemEx`〔过滤核 `0x6f639b20` 未证〕）、物品/物品池容器、`TickExecDomain::emit_item_event`（玩家键→单位键两键序走注册表分发）与 fire 窗口 `GetManipulatedItem` 读回；`hero_natives.rs` 三围读写九臂改接真实绿字收集。
  - 测试适配（既有锚按证据更新）：`tests/melee_e0278.rs` 结构化拒名单移出 `UnitAddItemById`（E-0253 体＋E-0309 核入桥）与 `CachePlayerHeroData`（H2-W `3b7ffcd2` 已入桥——该旧锚自 H2-W 起即基线红）；`tests/death_source_e0263.rs`／`tests/trigger_journal_e0211_e0231.rs` 的 journal 判别函数补物品事件两边。
- **消费中确认**：`'AIab'` 是 `AbilityData.slk` `code` 列值（能力类 fourCC）**非行键**——装载体按实例行键（如 `'AIx5'`）取 `Data{A,B,C}{level}`；行→类绑定（`code` 列）引擎规则未证，产品由宿主显式登记。新登未决 **U-I5..U-I13**（InitFromType 装载规则／`Unit_AddItem` 内层实参与三谓词体／冷却组键／阈值生成体／`ChooseRandomItem` 过滤／'Aamk' 装载字段／事件填充与解析体／绿字注入站实参／ItemPool 构造）。
- **验证（隔离树 `.local/i2w-iso/`，基 `6932967a`）**：`battle_item_e0309` **15/15**（探针 62 断言向量两源机械对拍＋`ItemData.slk`/`AbilityData.slk` 真档＋英雄拾取/丢弃联调＋JASS 桥 e2e＋物品事件 fire 窗口）；同域回归 14 套件全绿（`battle_hero_e0308` 7/7、`melee_e0278` 11/11、`melee_closure_audit_e0269` 1/1〔Armed=116〕、`native_coverage_audit_e0211` 2/2〔全表 `ArmedOk=238 ArmedReject=36 TableUnsupported=1017`；物品族 63｜24｜39〕、`melee_parity_e2e_b8` 4/4、`death_source_e0263` 5/5、`trigger_journal_e0211_e0231` 5/5、`player_result_e0266` 4/4、`region_fire_e0267` 5/5、`jass_tick_exec_e0211_e0231` 18/18、`jass_enum_rng_e0269` 19/19、`melee_world_units_e0253` 3/3、`attack_chain_e0257_e0247` 47/47、`evidence_index_format` 5/5）；`cargo check --workspace --all-targets` exit 0、本窗文件零告警。**全量门**：`./war3rs.ps1 test` **EXIT=101**（fail-fast：176 块 2148 passed／1 failed／0 ignored，停在基线既有红 `menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand`〔菜单线 WARP 像素基线 4331≠4446〕，其后目标未跑）；同树 `cargo test --workspace --no-fail-fast` **328 块 3297 passed／1 failed／0 ignored**（唯一失败＝上述基线既有红；对基线 +1 块＝新套件、passed +30＝新套件 15＋lib 单元测试 14＋`melee_e0278` 修复 1）；`./war3rs.ps1 build` **EXIT=0**（lib 13 warnings，与基线同数）。日志=`.local/i2w/full-{nff-test,test,build}.log`。
- **基线对照（同基 `6932967a`，不含本窗改动的 `--no-fail-fast` 全量）**：327 块 3267 passed／2 failed——`melee_e0278::structured_rejections_carry_evidence`（H2-W 引入，本窗按证据修复）与 `menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand`（菜单线 WARP 像素基线 4331≠4446，三次复跑稳定红；菜单线面，本窗不代修）；`build` exit 0。
- **下一刀**：**取证班**补 U-I5..U-I13（`CItem_InitFromType@0x6f63b4e0` 装载规则／`Unit_AddItem` 内层 `CanAddItem` 实参与 `AInv_IsFull`·`AInv_CanPowerup`·`FUN_6f6528a0`·`AInv_UsePowerup` 体／`FUN_6f639ed0`／`0x6f8806a0`／`0x6f639b20`／'Aamk' 装载／事件填充体与 `GetManipulatedItem` 解析体／绿字注入站实参／`CreateItemPool`·`DestroyItemPool`），或消费 E-0310 S1–S6／E-0311 Q1–Q6。

## R50（2026-12-02 Q2-W 写码窗：E-0311 任务／排行榜／多面板首批契约 Q1–Q6 消费＋75 native 全量接入 JASS 桥；纯消费零新 job）

- 窗口：battle 台账 R50（Q2-W 纯消费写码窗；开工基 `6932967a`，提交前对账至 `b684b6c8`〔I2-W 先落 R49，本轮让号顺延〕；零 REA job、零 War3.exe 启动/attach）。任务记录=`.zcode/plans/battle-quest-board-consume-20261202.md`；消费注记=`docs/evidence/e0311.md` 消费注记一。
- **落码面**：
  - `crates/war3/src/world_runtime/quest_board/{mod,quest,leaderboard,multiboard}.rs`：
    - **Q1**：`QuestStore`／`Quest`／`QuestItem`——`create_quest` 位映射与尾插（JASS `CreateQuest` 固定 `flags=0x16`）、5 位标志独立读写、`QuestCreateItem` 尾插、`DestroyQuest` 摘链并级联登记子项销毁请求而**不登记自身**（原版边界：摘链后 `Hquest` 仍可读写）。
    - **Q2/Q3**：`LeaderboardStore`——`add_item` 尾插（`show_icon` 强制 `false`、`show_label/value` 继承板级缺省、双色＝队色）、`get_player_index`／`remove_item`／`remove_player_item`／`clear`、板级缺省＋全量覆写、6 比较器（Value／Player 有符号 32 位差、降序＝交换实参、Label＝`Storm!#508` `strncmp` 大小写敏感）、`pack_argb` ARGB8888 低 8 位截断无夹紧。
    - **Q4/Q5**：`MultiboardStore`——单元格缺省六项（`width=0.03f`／`icon=MultiboardDefaultIcon` 皮肤键供给面）、`get_item` 代理坐标句柄不校验越界、`release_item` 仅释句柄、`set_row_count`（扩容拷 6 项含 `default_value`；缩容＝契约 Q5 严格对拍模式复现递增下标残留，`GetRowCount` 恒返逻辑行数）、`set_column_count`（扩容拷 5 项 `value=""`；缩容释尾格）、`clear`＝行 0→列 0。
    - **Q6**：`HudBoardState`＋聚合根 `QuestBoardState`——`active_leaderboard`(`CGameUI+0x3a8`)／`active_multiboard`(`+0x3ac`)／`multiboard_suppressed`(`+0x3b0`)／`minimized`(`0x1a0387`／`0x1a0388`) 状态机、每玩家绑定槽与本地玩家显示门、任务按钮三态与脏计数；TRIGSTR 解析链直接消费 E-0211 增补V `FUN_6f1fba20` 体。
  - `crates/war3/src/script_runtime/quest_board_natives.rs`＋`tick_exec.rs`/`script_runtime.rs`/`world_runtime.rs` 最小增量：75 native 全量入桥（Quest 21＋Leaderboard 27＋Multiboard 27），统一 null 句柄门（void 静默、bool/int/handle/string 返 0、唯 `LeaderboardGetPlayerIndex` 返 −1；已销毁句柄同门）。
- **验证（隔离树 `.local/q2w-iso/`，基 `b684b6c8`）**：`battle_quest_board_e0311` **12/12**（机械解析探针源全部 96 组 `chk` 向量——Q1 34／Q2 32／Q3 30 逐名按 32 位位型一致、驱动按 `m.call`/`get_cell` 源序消费实参；摘要行字面值二次对拍；75 native 正向全覆盖＋null 门＋已销毁句柄门）；`native_coverage_audit_e0211` **3/3**（本族 `75｜75｜0`；全表 `ArmedOk=313 ArmedReject=36 TableUnsupported=942 NotInTable=0 Panic=0`；common.j 声明面 `ArmedOk=313 ArmedReject=36 TableUnsupported=811 NotInTable=0 Panic=0`）；同域回归 9 套件 76/0（`battle_item_e0309` 15/15、`battle_hero_e0308` 7/7、`jass_tick_exec_e0211_e0231` 18/18、`melee_e0278` 11/11、`melee_parity_e2e_b8` 4/4、`melee_closure_audit_e0269` 1/1、`evidence_index_format` 5/5，并含本窗两套件）；`cargo check --workspace --all-targets` exit 0、本窗文件零告警。**全量门**：`./war3rs.ps1 test` **EXIT=101**（fail-fast：177 块 2160 passed／1 failed／0 ignored，停在基线既有红 `menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand`〔菜单线 WARP 像素基线，I2-W R49 同基同红〕，其后目标未跑）；同树 `cargo test --workspace --no-fail-fast` **329 块 3310 passed／1 failed／0 ignored（EXIT=101；唯一失败＝上述基线既有红；对 I2-W 同基线全量 328 块 3297/1＝+1 块〔新套件〕、passed +13＝新套件 12＋审计新测试 1）**；`./war3rs.ps1 build` **EXIT=0**（lib 13 warnings，与基线同数）。日志=`.local/q2w/full-*.log`。
- **消费中新登未决**：**U-QB-1..U-QB-12**（运行期串堆不达桥／队色读取体 `0x6f3266a0` 未入档／`strncmp` maxlen 未入档／四名带 `S` native 的 TRIGSTR 解析未注／缩行循环上界读源／`CLeaderboardWar3+0x3c` 初值／帧懒建对最小化位的继承／`Display(0)`·`DestroyMultiboard` 的帧卸载细节／标题显隐合成规则／负行列计数／相等键置换／HUD 线显式输入面），详见 `docs/evidence/e0311.md` 消费注记一。
- **下一刀**：**取证班**补 U-QB-1..U-QB-12（会话串堆 intern 通道归 JASS 会话域窗；`0x6f3266a0` 队色体／`Storm!#508` 调用点 maxlen／`0x6f20ff40`·`0x6f22bdf0(flag=0)` 卸帧体／`LeaderboardSetLabel` 等四名的 `0x6f1fba20` 调用有无／`SetRowCount` 上界读源），或 **HUD 线**消费 Q6 状态机接 FDF 帧渲染（`CQuestDialog`／`LeaderBoard.fdf`／`MultiBoard.fdf`）。

## R51（2026-12-02 T1 纯取证窗：E-0314 地形通行与形变＋Widget 生命与坐标 16 native 全链静态＋真字节对拍；零码零 job）

- 窗口：battle 台账 **R51**（T1 纯取证窗；开工基 `6932967a`，收班对账 HEAD=`75bbe6cc`〔依赖刷新刀；R49=I2-W、R50=Q2-W 先落，本窗按让号惯例顺延〕；零 REA job、零 `crates/` 行为码、零 War3.exe 启动/attach）。任务记录=`.zcode/plans/battle-terrain-widget-ev-20261202.md`；证据档=`docs/evidence/e0314.md`（契约 T1–T5＋未决 U-1..U-6＋勘正候选 K-1/K-2）。
- **取证面**：`docs/matrix.md` §3.3 两块空白 native 面——地形通行与形变 14 名＋Widget 生命与坐标 4 名：
  - **Q1 地形格读写**：格键 `FUN_6f7231a0`（负值不取负，原点左侧不越界）、钳制 `FUN_6f02f150`（M=`[0x6fbb8238]`=32.0f 真静态初始化体）、`SetTerrainType` 刷涂 20 场景整表逐 dword（shape==0=圆〔勘正候选 K-2 反直觉序〕、'NOTH' 旗位 0x40、等价跳写、旗 bit2、byteB 保留、area≤0/越界中心空刷）＋默认变化权重表**内联** `mgr+0xa0`（+0xa4 计数/+0xa8 数据，计数 ≤0→0、1..7 标量段，r=1+rand()%(Σ−1)）＋装载标志尾段三桩（标志=0 运行期路径全不调）——825 项读比对＋刷涂全绿。
  - **Q2 通行格网**：掩码跳转表（t=0→0xff、1..7→1<<t、>7 无符号→0）、Set 位操作（flag=false=置位阻挡）、`IsTerrainPathable` **极性反转**（阻挡位=TRUE，真字节定谳）、越界→true＋`[pf+0xd0]=1`、链对象在本查询通道不阻挡——2304 Set＋1152 Is 全绿；pf 布局与 E-0250 A* 层互证（Set 写的就是 A* 每帧消费的格数组；联动零通知需求）。
  - **Q3 地形形变**：管理器 `CTerrain+0x790`（懒建 `FUN_6f725ca0`、类型表 crat/ripp/mvwv/rand→`0x6f7707d0/0x6f770dd0/0x6f770920/0x6f770c20`）、条目 0x78B（`+0xc`=时长负 sets、句柄从 0 起、槽位复用）、四高度函数 ≈7900 点直拍（crater 相位分支序/ripple 波数×π+limitNeg 原 dword/wave 方向键符号翻转+speed=0→负时长/random 系数=2.0−[1,2) 值）、13 条并发 26 帧全链（回卷计次/间隔门无符号/到期烘焙/淡出缩放/Stop=重起/StopAll 立即失活不烘焙/负时长回卷不到期/负间隔恒跳）——条目 25 字段＋网格＋角点表＋替身调用数全绿；渲染脏位锚=`FUN_6f740e00`（矩形）＋烘焙逐格 `FUN_6f742890(…,1)`。
  - **Q4 Widget**：四类虚槽（+0xb8/+0x124/+0x12c 全钉；CWidget 基槽 Get=0.0/Set=空体）、单位 delta 写链（`FUN_6f03afb0`/`FUN_6f10e2c0`，无致死门）、dstr/item 致死门 **0.4f+0.001f 容差带**边界扫描（0.4009/0.401/0.4005/0.40099/0.3/0.4/−5/NaN 触发；0.4012/0.4015 不触发；旧值>0.4f 门）、位置链 provider×32+域原点（指数域非零才放大）——60 读＋150 写＋180 坐标全绿。
- **验证**：静态探针 234/234（494 指令钉，其中 emu 裁定补钉 154）＋emu 探针 190/190；双跑同哈希（静态摘要 sha256 `567d53a4…26c3`、emu 摘要文件 `68f2acc0…d093`）；对拍不符逐条回 asm 裁定（修模型七处＋两处虚测修成实测：变体权重表内联读法、SIMD 段跳过≠返回）；`cargo test --workspace --test evidence_index_format` 5/5。
- **勘正候选**：**K-1** `DAT_6fb593e0`=0.4f（盘面初值 0x3ecccccd；E-0247 档与产品码 entity_store/trigger_events/receive_damage 记 0.1f 待勘——E-0247 勘误＋产品码修正留后续窗）；**K-2** 无 0.405f 常量（0x3ECF5C29 全文件 0 次）、shape 语义反直觉序。**未决 U-1..U-6**（权重表装载态/装载标志写方/邻接体五件/烘焙掩码可达性/修正链替身/CWidget 实例化面）。
- **下一刀**：写码窗消费 **T1–T5**（渲染脏位锚已给；A* 联动=同格数组）；或 **K-1 勘误窗**（E-0247 勘误＋产品码 0.1→0.4＋死亡门行为面复验）；U-QB-1..12（R50 遗留）仍开。

## R52（2026-12-02 E1 纯取证窗：E-0313 昼夜/天空・天气/闪电/特效・图像/漂浮文字/地面贴花 71+2 native 全链静态＋真字节对拍；零码零 job）

- 窗口：battle 台账 **R52**（E1 纯取证窗；开工基 `6932967a`，收班对账 HEAD=`e3145463`〔M15；R49=I2-W、R50=Q2-W、R51=T1 先落，本窗顺延让号〕；零 REA job、零 `crates/` 行为码、零 War3.exe 启动/attach；`docs/evidence/e0300.md` 与 `worldrender-parity-ledger.md` 零触碰）。任务记录=`.zcode/plans/battle-fx-env-ev-20261202.md`；证据档=`docs/evidence/e0313.md`（契约 E1–E6＋未决 U-1..U-7＋E-0211 增补N 软浮点勘误候选）。
- **取证面**：`docs/matrix.md` §3.3 三块空白 native 行（昼夜/天空 5＋天气/闪电/特效 18+＋图像 10＋贴花 7＋漂浮文字 13＋Handle 存取与交叉引用共 71+2 名）：
  - **Q1 昼夜与天空**：`CGameState+0x28` 浮点格 2/`+0x5c` scale/`+0x6c` 暂停位域/`+0x70..+0x80` 令牌与 isDay；`DayLength=480/Dawn=6/Dusk=18/DayHours=24/EffectDeathTime=5` 全落 `Units\MiscData.txt`（勘正非 `Units\MiscGame.txt`）；`FUN_6f26df90` 速率 `fdiv(fmul(scale,24),480)`（12 向量逐位对拍，`scale=1→0x3d4ccccd`）、`SuspendTimeOfDay(false)` 清零即重挂、`FUN_6f26b550` 19 键跳表 24h 回卷 `0x80262` 与 `Dawn/Dusk±0.01` 判昼 `0x80264/0x80265`（16 向量）；光照域 `[CGameUI+0x3bc]` 昼夜惰建复用 vs 天空先释重建。
  - **Q2 特效与闪电**：特效 `AddSpecialEffect*`/`AddSpellEffect*` 地面高/位置/目标附加点切段（空串→null）、`effecttype` 6+1 跳表（`AddSpellEffectTarget` 未知名码 0 例外）、`DestroyEffect` 三分支（`hostDead&&dur==0` 立即 / `hostDead&&dur!=0` 定时旗 1 / `!hostDead` `EffectDeathTime` 旗 0）；闪电 `LightningData.slk` 13 列（`Dir=""` 仍拼 `"\"`）、句柄 `idx+1`、0x8c 记录、无钳制颜色打包 `cvttss2si(c*255)&0xff` 与软浮点 getter、同句柄双销别名怪癖。
  - **Q3 天气**：管理器 `[world+0x78c]` 惰建（null rect 不建）、512 格网列主序覆盖与坐标钳制（退化 rect→0 格）、最小未用句柄（首条=0=JASS null）、`effectId` 字节翻转入记录（native 数据面不查 `Weather.slk` 44 列）、`Enable` 去重＋`[world+0x22ec]` 音区回调、`Remove` 末条覆盖删除、未知句柄本地化警告 `WESTRING_WARNING_BADWEATHEREFFECT`。
  - **Q4 图像／地面贴花／漂浮文字**：图像 0xa0 无上限池（bit0 复用、细分 `2-trunc(size*-0.0078125)`、`sizeZ/originZ` 丢弃、`type==0` Shadows 前缀、`AboveWater` bit9/10 第 3 栈槽怪癖、9 native 无上界检查）；贴花 0x50 LIFO 无上限池（`UberSplatData.slk` 22 列、内建 `type=4` 图像槽、tick `trunc(v*256)`、`Reset/Finish` 状态机、双销别名）；TextTag 内嵌池 `CGameState+0x2c8`（硬上限 `[0x6fb78224]=100`、逆序创建 `99→0`、满池返 0、0x34 记录、`Suspended`(bit1) 与 `Visibility`(bit2) 分离、双销被位 4 拦截安全）。
  - **§S 软浮点整数模型谱**：`FUN_6f0529d0/6f0528b0/6f0527e0/6f052af0` 有限数域各 3000 向量（共 12000）对整数模型 **0 不符**；对比 IEEE 呈截断偏差（乘 1 ulp 37%、除 0 ulp 仅 24%）→ 登记 **E-0211 增补N「+−×=IEEE」勘误候选**。
- **验证**：静态探针 `probe_e0313_fx_env_static.py` **16/16**（双跑 sha256 `910cbad6…6835`）＋emu 探针 `probe_e0313_fx_env_emu.py` **90/90**（双跑 sha256 `1483ba5a…aa1b`）；`cargo test --workspace --test evidence_index_format` **5/5**。
- **下一刀**：写码窗消费 **E1–E6**（headless 数据面与全 71 native 入桥，渲染/音频提交边界显式记事件不阻塞）；未决 U-1..U-7（`CWeatherEmitter` 物理绘制、闪电段几何/贴花逐帧相位/TextTag 老化、MDX 时长与附加点、软浮点 NaN/Inf、图像上界与栈槽口径、光照域回调、TextTag UI 排版）留后续取证/渲染线；E-0211 增补N 勘误留专项窗回写。

## R53（2026-12-02 U1-EV 纯取证窗：E-0318 单位状态与属性 140 native 全链静态＋首批真字节对拍；零码零 job）

- 窗口：battle 台账 **R53**（U1-EV 纯取证窗；开工基 `67b59a4b`、收班对账 HEAD=`017bd5a3`；零 REA job、零 `crates/` 行为码、零 War3.exe 启动/attach；菜单线／`harness/`／`worldrender-parity-ledger.md` 零触碰）。认领：16:16:40 在 `docs/evidence/e0318.md` 正式认领 E-0318/R53（后开 G1-EV 窗让号 E-0319/R54，见下节）。任务记录=`.zcode/plans/battle-unit-state-ev-20261202.md`；证据档=`docs/evidence/e0318.md`（契约 U1–U8＋未决①–⑩＋勘正 K-1..K-4）。
- **取证面**：`docs/matrix.md` §3.3「单位状态与属性 native 族 163｜23｜140」——机械分组 Unit 桶 140 个未转录实现体：
  - **Q1 普查**：E1 Unit 桶 163；已实现 23＝`tick_exec` 显式臂 21＋`vm_exec` 恒等转换 2；未转录 140。140 名有序表 sha1 `8b8277e1…a621`、`name=fn` 钉址表 sha1 `ab920990…f98`；140 体全在 `.text [0x6f001000,0x6f94de9a)` 且以 ret/尾跳收束；句柄门 `0x6f1d1550` 直调覆盖 92/140；tag 校验体 11；Q2–Q6 显式分桶 21/14/36/41/28。`UnitApplyTimedLife` 因 `family()` Timer 桶先命中而**不在** 140（留邻接采样）。
  - **Q2 位置/朝向/翼高/寻路/参数**：`SetUnitPosition 0x6f1f7930`＝打断 `0x6f662cc0`＋`vt+0x180` 十参移动令 `[&x,&y,1,1,-1,0,0,0,-1,0]`；`SetUnitX/Y`＝`vt+0xb8`→`0x6f03b720`→`vt+0xb8`→`0x6f03b630` 直写（z=`0x6fbb81d4`=0.0f），**无打断/无 0x180**；`SetUnitPositionLoc` 读地点 `+0x24/+0x28` 委派；朝向 `0x6f0527e0` 双向常量 `57.29578`/`0.0174533`；`SetUnitFlyHeight` ≤0 夹 `0x6fb5939c`=0.01f；寻路真假支（`vt+0x164/+0x160/+0x15c` vs `0x6f03da80`）；移动/转向/转向窗/acquire 与 Default* 核全钉。
  - **Q3 生命/状态/伤害/食物**：`GetUnitState` state<4 放行；`KillUnit`→`vt+0x124(0.0f)` 无门；无敌 `vt+0xa8`、暂停分派 `0x6f67a040/0x6f67a090`＋bit21、爆炸 0x2000、creep bit2、alt icon 0x200、食物 0x300；建造进度无符号 min(,100)；`UnitSuspendDecay` 前置 `([+0x5c]&0xc00)&&&0x100`；`UnitDamagePoint` 参数界＋延迟/立即分流（事件 `0xfdd1f00e`、flag 0x100）、`UnitDamageTarget`→`vt+0x120`；`UnitApplyTimedLife` 0x200 食物结清支真字节采样。
  - **Q4 外观/动画/库存/池**：顶点色无符号夹 0..255→ARGB 写 `+0x2d4`＋`vt+0xb4`；指示器写模型 `+0x3bc`；队伍色 `vt+0x64`；比例 `0x6f18ed50`；动画四式共核 `0x6f1f7280`（rarity 1→0x10 其余→0x20）；`ShowUnit` 隐藏 `vt+0x84`/显示枚举→`vt+0xd0`→`vt+0x80`；名字/标识/点值/食物/等级/种族/集结/共享视野/库存/商店/池入口全钉。
  - **Q5 谓词/型别/增益/睡眠/组**：`IsUnitAlly` 经 `vt+0xec` 属主→`0x6f23de10(+0x38)`→`0x6f039860` 掩码、Enemy 取反；型别表 `0x6f966448`（9 型：1/4/2/8/0x10/0x20/0x40/0x80/0x800）＋双表字节门 `00 00 01 01 01…`（11/12/13 拒），Add `or`/Remove `and~` `[+0x248]`；增益计数/有无/移除三核；睡眠 `0x6f4f7900/0x6f4f7b30`＋`[+0x20]` bit7＋`vt+0x300(1,0)`；组增删 `0x6f209ef0/0x6f2270f0`。
  - **Q6 事件/恢复/放置/创建**：19 个事件取值全经事件泵 `0x6f1e5d90`（`GetFilterUnit` 例外走 `0x6f26b670`）；`RestoreUnit`/`PlaceRandomUnit`/`CreateUnitByName*`/`SetUnitPlayerUnitsOwner`/`SetUnitRescuable(Range)` 入口链钉。
- **验证**：静态 `probe_e0318_unit_static.py`（sha256 `3504ca40…36dfeb`）→ 摘要 244 行（`6ced7953…23749cb`）**99/99 PASS 双跑同哈希**；emu `probe_e0318_uemu.py`（sha256 `2b0bf1e5…ab2030`）→ 摘要 143 行（`9a62eb79…24145daa`）**111/111 PASS 双跑同哈希**（payload `28aa23f3…f524`）；`cargo test -p war3 --test evidence_index_format` 5/5 绿。
- **勘正**：K-1 `UnitApplyTimedLife` 归 Timer 桶；K-2 顶点色 `(-1,300,256,0)` 实为 `0x0000ffff`（非 0）；K-3 `GetUnitPointValueByType` 无句柄门；K-4 `vt+0xec` 是属主 id 非玩家句柄。**未决①–⑩**（ShowUnit/RallyUnit SEH、池布局、动画词表、等级幻象体、掩码助手内部、伤害域与事件 `0xfdd1f00e` 载荷、事件码映射、`0x6f0527e0` 精确语义、商店/池/集结下游、包点体对齐）。
- **下一刀**：写码窗消费 **U1–U8**（140 native 入桥）；未决优先 ⑥ 伤害域与 ⑦ 事件码映射分窗补取证。

## R54（2026-12-02 G1-EV 纯取证窗：E-0319 游戏缓存／同步存储／哈希表 45＋存档句柄序列化 77 native 全链静态＋真字节对拍；零码零 job）

- 窗口：battle 台账 **R54**（G1-EV 纯取证窗；开工基 `67b59a4b`〔`git fetch` 后 main〕；零 REA job、零 `crates/` 行为码、零 War3.exe 启动/attach；菜单线／`harness/`／`worldrender-parity-ledger.md` 零触碰）。**让号记录**：开工取 E-0318，并开 U1-EV 窗于 16:16:40 在正式档 `docs/evidence/e0318.md` 认领同号（并取 R53）——本窗按「先认领者保号、后到让号」让号 **E-0319**、轮号顺延 **R54**；`e0318.md` 零触碰。任务记录=`.zcode/plans/battle-cache-hashtable-ev-20261202.md`；证据档=`docs/evidence/e0319.md`（契约 H1–H6＋未决五项＋勘正 K-1..K-4）。
- **取证面**：`docs/matrix.md` §3.3 最大两块空白行——「游戏缓存／同步存储／哈希表」（45｜0｜45）与「存档句柄序列化 `Save/Load*Handle`」（77｜0｜77），共 122 native：
  - **Q1 122 名归档与分类**：`native_table.rs` 全表（含跨行 `n(`）机械抽取 → 按 `native_coverage_audit_e0211::family()` 全序复现得 **45＋77**，与矩阵数字逐一吻合；122 名在 `War3Patch.mpq` 的 `scripts\common.j`（sha256 `9cb04da1…`、1162 声明）缺失 **0**；逐名入口指纹（8–10 条薄壳／19–27B）＋call 目标聚类入静态摘要。
  - **Q2 `CGameCache`**：`InitGameCache 0x6f1e73c0`（C 串化→空名返 0→`+0x400` 上下文惰建→`6f219980` 名字注册去重）；`Store*` 五型＝`6f1cf890` resolve→`6f1c3170` ctx→missionKey `6f050d00`(=`jmp 6f0516f0`)→key `6f0516f0`→类型写核 `6f22c160/680/970/cc60/cf30`；`StoreUnit` 额外过 `6f1d1550`；`Get/Have/Flush*` 同链（Flush 落地 `6f211b50..6f212120`／`StoredMission 6f211ea0`／`GameCache 6f211a80`）；非命中缺省 0/0.0/空串/false；null 句柄整链静默（真字节 D-2）；`SaveGameCache 0x6f1f3790` 仅存档交界（E-0080/E-0092）；`ReloadGameCachesFromDisk→6f1da950`。
  - **Q3 `CHashtable`**：`InitHashtable 0x6f1e74d0`（`6f1c31a0`＋`6f2151e0`）；句柄解析 `6f1cf9d0`（null→0）；`hashtable+0x24`=槽 id；两层＝桶 `6f215230(parentKey)`＋值表 `childKey`；**标量四型分表**：`Bool 6f22c190→6f22c2b0`／`Int 6f22c6b0→6f22c7c0→6f22c710`／`Real 6f22c9a0→6f22cab0`／`Str 6f22cc90→6f22cd80`，真字节同 key 四型各命中自身终核（C 节定谳：跨类型不共享槽）；删/判/清 `6f211b80/6f211ca0/6f211da0/6f211f00/6f212030`、`FlushChild 6f211a60`、`FlushParent 6f211a90`。
  - **Q4 77 句柄**：38 Load＋39 Save，入口壳实参装载 77/77 真跑对拍；67 独立核心（`0x6f1d1910..0x6f1d2db0` 步长 0x50）＋10 共享核心（Load `0x6f1f09c0`／Save `0x6f1f3a90`，入口 `mov ecx,<tag>`：FogState=6/Ubersplat=5/Image=4/Lightning=3/TextTag=2）；统一值表写 `6f22c470(槽,parent,child,value,tag)`／读 `6f2157c0`；**按类型校验器阶梯 `0x6f1ce990` 起步长 0x140**（同类型 Save/Load 共用；36 份体逐字节同构，4CC 常量全为 `0x2b61676c`）→ **非 `IsDerivedFrom`、非按类型 RTTI/fourCC**；Save 校验失败静默不写、Load `neg/sbb/and` 失败返 null（防悬空，F2）；5 共享型读侧 `cmp eax,[ebp-4]` tag 比对失配返 null（F1）；67 型跨类型 Load 不判型、互相覆盖（实现须复刻）。
  - **Q5 `SyncStored*`**：五型 native 本地 Store 语义＋E-0210 发包边界（收侧 `SyncStoreString 0xa006f` 零消费），不展开 P3。
- **验证**：静态 `probe_e0319_cache_hashtable_static.py`（sha256 `b3aa0897…a14ef6e2`）→ 摘要 602 行（`2585141f…047c6a0`）**双跑同哈希**；emu `probe_e0319_cache_hashtable_emu.py`（sha256 `ea07e266…81da7379`）→ 摘要 320 行（`8610d14e…1b77ed9`）**PASS=90 FAIL=0 双跑同哈希**；`cargo test --workspace --test evidence_index_format` 5/5 绿。
- **下一刀**：写码窗消费 **H1–H6**（122 native 入桥：Hashtable 双层 key＋标量四分表、句柄族统一值表＋存活门、5 型 tag 门、GameCache 双层串 key＋null 静默）；未决① 4CC `0x2b61676c` 命名归属、② 值表 record 布局、③ `RestoreUnit 0x6f1f3210` 体（不在 122 口径）、④ `[obj+0x20]` 存活位语义、⑤ `SaveGameCache` 写档体与 E-0080/E-0092 逐字节映射，留后续取证。

## R55（2026-12-02 B9-W 写码窗：E-0250 增补八「落码契约」C28..C32 消费——放置链搜索核四档环扫与非单位支＋足迹 TGA 编码与 64 格架吸附＋多成员簇聚类/质心/群速限＋记录旗 `0x200000` 支/朝向归一化/两阶段清簇＋16×4 静态调度表与 `movetp`/`collision` 映射；纯消费零新 job）

- 窗口：battle 台账 **R55**（B9-W 纯消费写码窗；开工基 `67b59a4b`〔main〕；轮号按提交时最新台账顺延 R54→R55；零 REA job、零 `crates/` 行为码外取证、零 War3.exe 启动/attach；`script_runtime/`／`spell*`／`glue/`／`menuflow/`／`fdf/`／`prefs/`／`harness/`／`render/` 零触碰）。任务记录=`.zcode/plans/battle-pathclose-consume-20261202.md`；证据档=`docs/evidence/e0250.md` 消费注记九；目标 `Game.dll` sha256 `e04d1716…0c3a`。
- **落码面**（替换增补七遗留 `FUN_6f0f6940`／`[rec+0xcc]` 的 `Unsupported`）：
  - **C28** `motion_pathfind/place_search.rs`：`RingRect`／`ring_cells`／`ring_search`（`FUN_6f0f6940` 四边逆时针 mode 0..3、退化矩形首格返输入角、`out_flag` 0=格心/1=整格、预算耗尽返 `None` 不改输出）／`slot_cat`→`classify_radius_tier`／`nonunit_search`（`FUN_6f03be10→FUN_6f0f67b0` 5 轮外扩首半宽 8.0、外扩 4.0）／`deferred_ring_search`。
  - **C29** `motion_footprint.rs`：`PathingFootprint{rows,cols,flag64,grid}`／`from_tga`（`FUN_6f200b00` 列主编码 `R&1→0xD2`、`G!=0→0x04`＋`flag64=1`、`B&1→0x08`、忽略 A；`grid[esi*tga_h+edx]`、`half=[rows*16,cols*16]`）／`half`／`snap64`（`FUN_6f211780` 4 档×4 旋转×4 象限）。
  - **C30** `motion_cluster.rs`：`flush_div32`／`provider_speed_cap`／`euclid_clusters`（`FUN_6f117f00` 纯欧氏阈 40／`flag&0x100→90`）／`centroid`（`FUN_6f116640` softfloat 累加×`soft_rcp(n)`）／`group_speed_cap`（`FUN_6f1177b0` `T=min(非 0x200000 成员 [P+0x88])`）。
  - **C31** `motion_cluster.rs`：`limit_gate`（`FUN_6f1162a0`）／`normalize_facing`（`FUN_6f053df0` `frac(x·rcp(|y|))·|y|`）／`ClusterClearState`（两阶段：`K+0x80&0x1000` 帧首立即清→到点解绑置 rec `0x10000`→次帧摘除清簇）。
  - **C32** `motion_pathfind/ctx.rs`：`MoveTypeDispatchTable::static_tiers`（四档 `(5000,3,800)/(2000,2,300)/(400,2,900)/(700,1,1100)`×16）／`MoveTypeSubScheduler::tick_46f0`（`FUN_6f1146f0`）／`movetp_mapping`（`movetp→(enum,blk,occ)`）／`path_block_mask_field`（`[C+0x9c]=(blk&0xFFFFFF)|(blk<<24)`）／`collision_to_radius90`（`[P+0x90]=flush_div32`）；间隔表 `[10,10,64,32]`。
- **验收**（`crates/war3/tests/motion_pathclose_e0250.rs` 19/19，期望机械解析自 `e0250j-pathclose-emu.txt`，先红后绿）：Q1a 环扫首格/四 mode×两 out_flag/全阻失败/`slot_cat` 四档；Q1b 非单位支空格与 60×60 全阻 5 轮；Q1c `6f11b410(seed=-1)` 透传；Q2a 8 档真实 MPQ `PathTextures\*.tga` 解码 `sha16` 全等（4x4SimpleSolid `b94f4bbc…` 等）；Q2b 64/64 格架吸附逐位；Q3 四场景簇数/成员/质心/`T=min` 位型；Q4a 帧 102..105 两阶段清簇＋Q4a2 `0x1000` 立即清；Q4b `0x200000` 支装速；Q4c 朝向 12 点；Q5a 静态四档 16 项、Q5b 推进 6 帧、Q5c CRT 13 常量、Q5d `movetp` 9 档、Q5e `collision` 6 档。
- **验证**（隔离快照 `.local/verify`＝`git archive HEAD`＋仅叠加本窗文件；共享工作树 lib 因他窗 `glue/`/`menuflow/`/`render/` 在途编辑暂红，本窗模块零错）：`motion_pathclose_e0250` 19/0、`motion_pathfind_e0250` 9/0、`motion_walk_e0250` 8/0、`motion_wire_e0250` 6/0、`motion_mapdomain_e0250` 11/0、`evidence_index_format` 5/0；`cargo check --workspace --all-targets` EXIT=0；本窗文件 rustfmt 零 diff。正式 `./war3rs.ps1 test` 因他窗在途不可跑，如实登记。
- **下一步**：C28..C32 已全落；未决① 朝向归一化 4 个精确 2π 整倍点位型（`FUN_6f053df0` 多助手 softfloat 链无逐位模型，按 `|Δ|≤3e-6` 同号界验收）、② 领队选取 `FUN_6f118e20`／编队方向 `FUN_6f11a030`／礼让判定 `FUN_6f117a40` 体不在库（领队位/礼让身份不建模）、③ 路径聚类支 `FUN_6f10ef30`（context B，`M4_ctxB_degen`）与群组对象归并支 `[K+0x7c]` 未建、④ 他机运行期路径真图距离场收窄核验。

## R56（2026-12-02 S2-W 写码窗：E-0310「首批可落码契约」S1–S6 消费——通用技能容器与 SLK 数据层＋增删/等级/永久/玩家禁用＋7 级前置门与冷却＋5 阶段施法状态机＋10 枚双码施法事件与 `GetSpell*`＋348 条静态订单表与 `Issue*Order*` 路由；纯消费零新 job）

- 窗口：battle 台账 **R56**（S2-W 纯消费写码窗；开工基 `67b59a4b`，落库时 HEAD 已前移 `36468fb7`〔B9-W R55〕——按纪律重基到新 HEAD 后重放增量；零 REA job、零 War3.exe 启动/attach；`motion_*`／`glue/`／`menuflow/`／`fdf/`／`prefs/`／`harness/`／`render/` 零触碰）。任务记录=`.zcode/plans/battle-spell-consume-20261202.md`；证据档=`docs/evidence/e0310.md` 消费注记一；目标 `Game.dll` sha256 `e04d1716…0c3a`。
- **落码面**（新域 `world_runtime/spell/` 六子模块＋真字节表＋桥）：
  - **S1** `spell/data.rs`：`AbilityData.slk`（799×95）/`AbilityMetaData.slk`（748×26）经 `objdb::EffectChain` 四档覆盖序取用（War3Patch 胜出）、行键＝列 0 alias（`code` 是能力类 fourCC）、`CAbilityDefData` stride-`0x68` 逐级（targs/Cast/Dur/HeroDur/Cost/Cool/Area/Rng/DataA..I/UnitID/BuffID×2/EfctID×2）、越界返 0/0.0f、`null def → maxLevel=1`；`spell/ability.rs`：`CAbility` 全字段布局（`+0x20` 标志/`+0x34` 4CC/`+0x38` 永久计数/`+0x3c·40·44` 三重禁用/`+0x4c` targs/`+0x50` 0-based 等级）、7 硬编码槽（`AInv/AHer/Aatk/Amov`＋6 建造共槽）＋单链表 `FindAbility`（`[+0x20]&0x20` 过滤）。
  - **S2**：`UnitAddAbility` 查重门/`UnitRemoveAbility`、`Get/Set/Inc/DecUnitAbilityLevel`（`Inc` 原版 `max+1` 越界实证；升降级刷新 `+0x4c`）、`UnitMakeAbilityPermanent` `+0x38` 引用计数、`SetPlayerAbilityAvailable`（未登记默认可用=1）。
  - **S3** `spell/precast.rs`：`PreCheck` 全 7 路（`0xdd`/幻象 `0x40000000`/`0xd1`/`0xd2`〔bit31 旁路〕/`0xb9`/`0xb8`/`0x54`/`0x00`）＋`skip_mana`/`skip_silence`；`StartCooldown`（bit9=`0x200`，排 `0xd01be`）；`Abil_ResetCooldown`（剩余 `>0.01f` 取消并重排 `0.01f`〔位型 `0x3c23d70a`〕）；`OnCooldownDone` 清 bit9；`PhaseCheck`。
  - **S4** `spell/cast.rs`：`CHANNEL→CAST→EFFECT→FINISH→ENDCAST` 五阶段（计时器 `0xd01bb/bc/bd`）、`OnEffectCostCD`（扣蓝→`vt+0x394` 钩→冷却，钩返 0 早退）、打断 `0xd0144`（清 `0x1000` **跳过 FINISH** 直发 ENDCAST）、ENDCAST 物品充能钩（接 E-0309）；双码事件组以 `CastEvents{player,unit}` 显式给定（状态机不自判身份）。
  - **S5** `spell/events.rs`：10 枚双码（键形 `0x80310..314`/`0x80321..325`；增量形 272..276/289..293，键=基址 `0x80200`+增量）＋9 个 `GetSpell*`（`abil`/`AAsm` `IsDerivedFrom` 门、目标 widget 类型分流、X/Y `vt+0x3cc/3d0`）。
  - **S6** `spell/orders.rs`＋`spell/order_table.rs`：`0x6f46a570` 真字节提取 **348** 次注册（`recharge` 重复注册两次→去重 347 名）、`OrderId`/`OrderId2String`（`StrToOrderId@0x6f1f1900` 为引擎内部解析器、不在 JASS native 表，留在 `OrderTable::str_to_order_id` 回退对象名表）、`IssueImmediate/Point/TargetOrder*` 门控（`OrderErrorOk` 允许 `0`/`0xdc`、`+0x5c&0x100` 死亡门、三重禁用归并取最小非零码）、目标失败且 `flags&2` 降级点订单、500 队列上限、`GetIssuedOrderId`（6 码＋`0xd0142` 哨兵）/`GetUnitCurrentOrder`、`vt+0x248` 最小优先级路由。
  - **桥** `script_runtime/spell_natives.rs`（`tick_exec` 仅加状态字段＋一行 `try_call_spell`；保留既有 4 臂并在 `UnitAddAbility`/`UnitMakeAbilityPermanent` 臂内单源同步 spell 域）：S2/S3/S5/S6 已证 native 全接入；U-S3 的 `IssueBuild·Neutral·Instant*`/`Group*Order` 20 名具名 `Unsupported`（锚 `GetOrderFlags@0x6f399290`）。
- **验收**（`crates/war3/tests/battle_spell_e0310.rs` 8/8，先红后绿）：① 四份证据 sha256 钉值（LF 归一化）＋两摘要自检行 `101/101`、`140/140`＋`Game.dll` 身份；② 探针 `chk(...)` 源序机械镜像 **101 组**（§1 17／§2 18／§3 3／§4 5／§5 11／§6 7／§7 16／§8 24；项数与摘要自检行对齐）——浮点按**位型**比较；③ 真档 `AbilityData.slk`（828,693B/799×95、内容 sha256 钉住）与 `AbilityMetaData.slk`（216,026B/748×26）；④ 订单表 348 注册/347 名＋首尾锚＋500 队列＋降级；⑤ 桥：等级 clamp/`Inc max+1`/永久计数/`UnitResetCooldown` 0.01f 双分支/9 个 `GetSpell*` 正向与 null 门/`OrderId` 字面量面/`Issue*` 提交与队头/`GetIssuedOrderId` 6 码与窗口缺席拒/U-S3 具名拒/native 表覆盖。
- **覆盖审计**（`native_coverage_audit_e0211` 5/5，新增两锁）：技能/能力族 **32｜17｜15**（17 有臂＝S2/S3/S5 名集＋`tick_exec` 保留 2 臂；15 未转录＝特效族/学技族邻窗面）；命令/订单族 **38｜32｜6**（32 有臂＝24 具名实现＋20 名 U-S3 具名拒中的重计；6 未转录＝`GetOrder*` 取值器）。matrix §3.3 两行按实测回填。
- **验证**（隔离树＝`git worktree` 自 `36468fb7` 检出后仅叠本窗文件；共享工作树有他窗 `menuflow/`/`render/`/`glue/` 在途编辑，未触碰）：`battle_spell_e0310` 8/0、`jass_tick_exec_e0211_e0231`、`native_coverage_audit_e0211` 5/0、`battle_hero_e0308`、`battle_item_e0309`、`melee_parity_e2e_b8`、`evidence_index_format`；`cargo check --workspace --all-targets` EXIT=0；本窗文件 `rustfmt --edition 2021` 零 diff。
- **下一步**：S1–S6 已全落；未决① U-S3 `GetOrderFlags@0x6f399290` 静态初始化表与 Build/Neutral/Instant/Group 变体下发体、② U-S1 超距追击子订单接缝、③ U-S2 引导/持续施法通道波次、④ U-S4 300+ 派生技能 `vt+0x394` 效果体与 fourCC 工厂绑定、⑤ `UnitResetCooldown` 剩余时间未建模（宿主经 `set_spell_reset_remaining` 供给，真计时器体沿留）、⑥ `OrderId2String` 返回串 id 为哈希承载（未接可写串表）。

## R57（2026-12-02 T2-W 写码窗：E-0314「上游契约 T1–T5」消费——地形格读写与刷涂＋与 E-0250 共享 `PathGrid` 通行格网＋形变管理器与四高度函数逐帧烘焙＋四类 Widget 生命致死门与坐标链＋16 native 全量入桥；纯消费零新 job）

- 窗口：battle 台账 **R57**（T2-W 纯消费写码窗；开工基 `e8ad6ccf`，收班对账最新 `HEAD`；零 REA job、零 War3.exe 启动/attach；`glue/`／`menuflow/`／`fdf/`／`prefs/`／`harness/`／`render/`／E-0247 既有 `0.1f` 零触碰）。任务记录=`.zcode/plans/battle-terrain-widget-consume-20261202.md`；证据档=`docs/evidence/e0314.md` 消费注记一；目标 `Game.dll` sha256 `e04d1716…0c3a`。
- **落码面**（新域 `world_runtime/terrain_widget/` 五子模块＋桥）：
  - **T1** `terrain_widget/terrain_tile.rs`：`CornerRecord`（`0x1c` 字节角点镜像＋`decode_xy`/`decode_base_z`）、`TerrainDomain`（`FUN_6f02f150` M=32 钳制）、`TerrainGrid`（`FUN_6f7231a0` 逻辑右移 31 位符号还原负值不取负、`GetTerrainType/Variance/CliffLevel` 四分之一格 `div32_trick+round4`、`SetTerrainType` 刷涂 `shape==0` 圆/非零方/`'NOTH'` −64 偏移与 `0x40` 旗/`bit0` 锁/`FUN_6f742d40` 等价跳写/`bit2` 清/`byte+0xb` 保留/`FUN_6f742890(key,4)` 脏通知/`load_flag` 尾段、内联权重表 `weighted_pick`）。
  - **T2** `terrain_widget/pathing_ops.rs`：直写并直读 `motion_pathfind::PathGrid` 同一 `cells` 数组（零复制）；8 项掩码跳表 `[0xFF, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80]`、`SetTerrainPathable`（`flag=false` 置阻挡/`true` 清位）、`IsTerrainPathable` 反转极性（阻挡=true）、越界返 `true` 且写 `pf_blocked_d0`、低 24 位对象链不阻挡；与 `Pathfinder::search_cells` A\* 实时绕障联动。
  - **T3** `terrain_widget/deform.rs`：`DeformManager`（句柄 `0` 起不回退、复用首个非活槽）＋四高度求值器（`eval_crater`/`eval_random`/`eval_ripple`/`eval_wave`，精确 f32 位型常量 `F32_PI=0x40490fdb`/`EDGE0=0x3f4ccccd`/`EDGE1=0x3e4ccccc`/`END0=0x3f666666`/`END1=0x3dccccd0`）＋`step`（`FUN_6f73fa20` 回卷计次/无符号间隔门/到期收尾）/`eval_entry`（`FUN_6f73f7a0` 淡出缩放与失活）/`bake_entry`（`FUN_6f7232a0` 保留 U-4 未掩码 `or` 写回＋`FUN_6f742890(key,1)` 通知）＋`stop`/`stop_all`（立即失活不淡出不烘焙、逐活条发矩形通知）。
  - **T4 / T5** `terrain_widget/widget.rs`：四类 `WidgetKind::{Unit,Destructable,Item,Base}`；null/未知句柄返 `0.0f`/静默；CUnit 夹取读＋delta 写链（无致死门）；CDestructable/CItem `FloatMiniB` 夹取＋`0.4f`/`0.001f` 软减致死门且 `!(0.4f >= old)`（item 保留 NaN 且不发 `event`）；`GetWidgetX/Y` 经 `pos(v)=base+vel*v`、`grow32` 指数非零才 ×32、软加域原点、`z=0.0f`。
  - **桥** `script_runtime/terrain_widget_natives.rs`＋`tick_exec.rs` 最小接线（加 `terrain_widget` 字段＋单行 `try_call_terrain_widget`）：16 名 E-0314 native 全量入桥，空参探针 `ArmedOk` 16/16。
- **验收**（`crates/war3/tests/battle_terrain_widget_e0314.rs`＋`tests/terrain_widget_e0314/mod.rs` 7/7 绿）：① 四份证据档 LF 归一化 SHA-256 钉值与自检行 `234/234`/`190/190`；② T1 275 点×3=825 地形读 SHA-256（`5b05a031…`）＋4 组非精确软浮点＋M=32/0 钳制＋20 刷涂场景全表逐 dword SHA-256（`20eaea9f…`）＋权重表 13 组 rand 与计数门；③ T2 掩码跳表 16 例＋2304 Set（`08145a68…`）＋1152 Is（`476d415b…`）逐位 SHA-256＋极性/越界/链不阻挡＋共享 `PathGrid` A\* 实时绕障；④ T3 四高度函数（`ee0796b2…`）＋13 条并发 26 帧终态（`dd6c1b3b…`、`t=8964ms`、活动 `[4,5,10,11]`、烘焙/到期时刻全吻合）＋Stop/StopAll/淡出烘焙/叠加与负时长负间隔；⑤ T4/T5 CUnit 12 例逐位 SHA-256（`80d1c5f3…`）＋dstr `[9,9,9,2,9]`＋item `[5,5,4,1]`＋180 组坐标逐位 SHA-256（`174a54ed…`）；⑥ 16 native JASS 桥正向/null 门/空参探针全覆。
- **覆盖审计**（`native_coverage_audit_e0211` 6/6，新增 `terrain_widget_family_armed_16` 锁）：`地形/可通行/水面` 族 **14｜12｜2**（余 2 名水面 native 非本窗范围）、`生命值/法力/血条` 族 **4｜4｜0**；全表有臂 **411 / 1291**（`ArmedOk=345, ArmedReject=66`）。
- **验证**：`battle_terrain_widget_e0314` 7/0、`motion_pathfind_e0250` 9/0、`native_coverage_audit_e0211` 6/0、`jass_tick_exec_e0211_e0231` 18/0、`evidence_index_format` 5/0；`cargo check --workspace --all-targets` EXIT=0（本窗新增模块零 warning）；全部触及 Rust 文件 `rustfmt --edition 2021` 零 diff。
- **下一步**：T1–T5 已全落；未决 U-1..U-6 沿留（默认权重表/装载标志运行期态、U-4 未掩码烘焙边界、CUnit 修正链真体）；K-1（E-0247 `0.1f→0.4f` 勘误）留专门勘误窗独立裁决。

## R58（2026-12-02 E2-W 写码窗：E-0313「首批契约 E1–E6」消费——昼夜时钟与天空＋闪电与 `LightningData.slk`＋特效/技能特效跳表与 `DestroyEffect` 三分支＋天气 512 格网与 `Weather.slk`＋图像/贴花池（U-5 安全口径）＋TextTag 100 槽池＋61 名 native 入桥；纯消费零新 job）

- 窗口：battle 台账 **R58**（E2-W 纯消费写码窗；开工基 `0ba1823d`，收班对账最新 `HEAD`；零 REA job、零 War3.exe 启动/attach；10 名 `Save/Load*Handle` 留 E-0319 不越界）。任务记录=`.zcode/plans/battle-fx-env-consume-20261202.md`；证据档=`docs/evidence/e0313.md` 消费注记一；目标 `Game.dll` sha256 `e04d1716…0c3a`。
- **落码面**（新域 `world_runtime/fx_env/` 六子模块＋桥）：
  - **E1** `fx_env/daynight.rs`：`Units\MiscData.txt` `[Misc]` 五键解析、`FloatStatAttr` 钳制与差报、`SuspendTimeOfDay` 令牌释放/清零重挂、软浮点推进率 `soft_div(soft_mul(scale, DayHours), DayLength)`（A3 12 组逐位）、19 键事件跳表、`Dawn/Dusk±0x3c23d70a` 16 组判昼与 `0x80264/0x80265`、光照域 `day/night` 惰建复用 vs `sky` 先释重建；`DayNightState::new()` 零初始化（U-8 不猜 ctor 初值）；`tick_exec` 格 2 `SetFloatGameState` 同步写入 `daynight.time_of_day`。
  - **E2** `fx_env/lightning.rs`：`Splats\LightningData.slk` 13 列读入（`Dir=""` 仍拼 `"\\"`）、句柄 `idx+1`、地面高先终点后起点、`checkVisibility` 短路、无钳制颜色打包 `cvttss2si(c*255)&0xff`（B1 9 组）、软浮点通道读取（B2 7×4 逐位）、双销别名怪癖。
  - **E3** `fx_env/effect.rs`：`effecttype` 6+1 跳表、`AddSpecialEffect*`/`AddSpellEffect*`/`GetAbilityEffect*`（含 `AddSpellEffectTarget` 门比较 `-1` 例外）、`DestroyEffect` 句柄门＋8 组 `(dur,hostDead)` 三分支＋Fogged 宿主通知链。
  - **E4** `fx_env/weather.rs`：`TerrainArt\Weather.slk` 读入、管理器惰建与 512 格网列主序、最小未用句柄（首条 0）、`effectId` 字节翻转、钳制不改退化序、使能去重与音区回调、末条覆盖删除与 `WESTRING_WARNING_BADWEATHEREFFECT: <h>`。
  - **E5** `fx_env/image_splat.rs`：图像 0xa0 池（细分 `2-trunc(size*-0.0078125)`、`sizeZ/originZ` 丢弃、`type==0` Shadows 前缀、失败槽立复用、U-5 安全口径：边界检查拒越界写＋`SetImageAboveWater` 桥默认 `use_water_alpha=false` 与 `raw` 4 组对拍口）＋地面贴花 0x50 池（`Splats\UberSplatData.slk` 22 列、LIFO、内建 `imageType=4` 槽、ticks `trunc(v*256)`、`noBirthTime/forcePaused`、`Reset/Finish`、双销别名）。
  - **E6** `fx_env/texttag.rs`：内嵌池硬上限 100、`99→0` 分配、满池返 0、记录初值、`Suspended(bit1)`/`Visibility(bit2)` 分离、bit4 双销安全拦截。
  - **桥** `script_runtime/fx_env_natives.rs`＋`tick_exec.rs` 最小接线（加 `fx_env` 字段＋单行 `try_call_fx_env`＋`SetDayNightModels` 与格 2 同步）：61 名主目标全量入桥（59 新臂＋2 既有臂），空参探针 `ArmedOk` 61/61。
- **验收**（`crates/war3/tests/battle_fx_env_e0313.rs`＋`tests/fx_env_e0313/mod.rs` 8/8 绿）：四份证据 LF SHA-256 与自检行 `16/16`、`90/90`；四份 MPQ 真档内容 SHA-256 与行数（`MiscData` 2248B、`LightningData` 15 行、`Weather` 21 行、`UberSplatData` 53 行）；A1–A6、B1–B9、C1–C2、D1–D3 全量对拍＋61 native 桥端到端。
- **覆盖审计**（`native_coverage_audit_e0211` 7/7，新增 `fx_env_family_armed_61` 锁、更新 `spell_ability_family_armed_25`）：`昼夜/天空` **5/5**、`天气/闪电/特效` **18/18**、`图像` **10/10** 全清零，`技能/能力` **25/32**，`对话/文本` **26/40**（`common.j` 26/39，`SetTextTagVisibility` 归 `战争迷雾/可见性` **5/29**）；全表有臂 **470 / 1291**（`ArmedOk=404, ArmedReject=66`，`common.j` 470 / 1160）。
- **验证**：`battle_fx_env_e0313` 8/0、`native_coverage_audit_e0211` 7/0、`jass_tick_exec_e0211_e0231` 18/0、`battle_terrain_widget_e0314` 7/0、`battle_spell_e0310` 8/0、`evidence_index_format` 5/0（合计 53/53）；`cargo check --workspace --all-targets` EXIT=0（本窗新增模块零 warning）；全部触及 Rust 文件 `rustfmt --edition 2021` 零 diff。
- **下一步**：E1–E6 首批 headless 数据面全落；10 名 `Save/Load*Handle` 由 E-0319 消费窗统一承接；U-1..U-3/U-6/U-7 渲染与逐帧推进归后续渲染/取证窗；U-8 ctor 初值按需补证。
## R59（2026-12-02 C1-EV 纯取证窗：E-0323 镜头 Camera 37＋战争迷雾/可见性 Fog/Visibility 24＝61 native 全链静态＋`uc_emu32` 真字节）

- 窗口：battle 台账 **R59**（C1-EV 纯取证窗；开工基 `38037ae0`，认领提交 `b5c89f71`，终交对账最新 `HEAD`；零 `crates/` 行为码、零 REA job、零 War3.exe 启动/attach）。任务记录=`.zcode/plans/battle-camera-fog-ev-20261202.md`，证据详情=`docs/evidence/e0323.md`。
- **Q1（61 名机械名表对齐）**：严格镜像 `native_coverage_audit_e0211::family()`，镜头 46（已武装 9｜缺口 37）＋战争迷雾/可见性 29（已武装 5｜缺口 24）＝61 名与 `War3Patch.mpq\Scripts\common.j`（166,690 B，1162 native）全对齐（缺 0）；入口 VA 有序名表 sha1 钉死（`CAM_37=c6c8520c…`、`FOG_24=75146f99…`、`ALL_61=d9f552fd…`）；域邻接归他族 14 名（`IsMaskedToPlayer`/`IsLocationMaskedToPlayer`/`IsUnitMasked`＋电影滤镜 11 名）单列备查。
- **Q2（镜头 `CCameraWar3` / `CCameraSetup`）**：`+cam`（vtable `0x6f98b37c`）10 字段偏移/补间代理槽/`FUN_6f3428e0` 钳位界（distance/farz `[100,10000]`、FOV `[20°,120°]`、ZOffset `[-4096,4096]`、NearZ `[0,100]`）、6 档 Reset 预设表、度入弧出不对称、`|dur|<0.001` 立即切换门、`FUN_6f11fe70` 最短弧角差、源/目标噪声阈值与缩放系数、`CameraSetSmoothingFactor` `[0,10]`、`SetCamera{Target,Orient}Controller(null)` 静默保旧；定谳两处原版怪癖（`FUN_6f209f40` 非强制时长路径 ROLL 误读 FOV 时长槽 `+0xe0`、`FUN_6f3426a0` `x>=+2π` 不回卷）。
- **Q3（战争迷雾与可见性 `CFogOfWarMap` / `CFogModifier`，承 E-0259）**：闭合 `FUN_6f1ce680` 世界→格网换算（`+0x44/+0x48` 原点、`+0x70/+0x74` 逆格距、`FUN_6f052f30` 向零截断+钳位）、`FUN_6f1f5180` 左闭右开矩形写核与 SSE2 快路、`FUN_6f1f4dd0` 圆写核（`R=0/1(2×2)/2(8格)/≥3` 标准 Bresenham `FUN_6f2331d0`＋`2R` 行×闭区间写核）、`CFogModifier`（`+fgm` / vtable `0x6f9704d8`）完整位域（`0x08/0x10/0x20` 三形状、`0x40=ACTIVE`、`0x80=useSharedVision`、`0x100=afterUnits`）与 E-0319 `tag=6`（FogState）vs `tag=1`（CFogModifier）互证、`SetTerrainFog`/`SetUnitFog` 1B `c3` 空桩、`SetTerrainFogEx` ARGB 打包、`ResetTerrainFog` `TerrainZFog` 五键；勘正 E-0259 四处手读偏差。
- **探针与验收**：`probe_e0323_camera_fog_static.py` → `e0323-camera-fog-static.txt`（35/35 PASS，sha256 `2e7feffd…aa7b86`）；`probe_e0323_camera_fog_emu.py` → `e0323-camera-fog-emu.txt`（72/72 PASS：镜头 41＋迷雾 30＋身份 1，sha256 `7fbf1c10…7457df`）；双跑同哈希；`evidence_index_format` 5/5 绿。
- **下一步**：首批可落码契约 **C1–C5** 就绪，交下一纯消费写码窗（C2-W）全量落码 61 native；未决①–④（负时长补间 tick 终止、`SetCinematicCamera` `.mdx` 采样、战役按钮存档键细节、`CCameraWar3::Tick` 噪声积分）留对应渲染/战役续证面。

## R60（2026-12-02 D1-EV 纯取证窗：E-0324 可破坏物/装饰物/可跟踪物 33＋声音/音乐 33/37〔＋跨族 4〕JASS 桥全链静态＋`uc_emu32` 真字节）

- 窗口：battle 台账 **R60**（D1-EV 纯取证窗；开工基 `38037ae0`，终交对账 `60891d98`；避让 `E-0322`/`E-0323` 领号 `E-0324`，轮次顺延 `R60`；零 `crates/` 行为码、零 REA job、零 War3.exe 启动/attach）。任务记录=`.zcode/plans/battle-doodad-audio-ev-20261202.md`，证据详情=`docs/evidence/e0324.md`。
- **Q1（66/70＋4 名机械名表对齐）**：严格镜像 `native_coverage_audit_e0211::family()`，可破坏物/可跟踪物/装饰物 35（已落 2｜缺口 33，`ROSTER_SHA1=d19d437c…`）＋声音/音乐 `common.j` 41（已落 8｜缺口 33，`ROSTER_SHA1=7badfade…`；全表 45 另含 4 名堆叠音原语，`ROSTER_SHA1_37=2660e0b1…`）＋跨族 4 名（`GetAbilitySound*`/`VolumeGroup*`，`ROSTER_SHA1=53396cc7…`），确认 `PlaySound` 属 BJ 非 native。
- **Q2（`CDestructable` / `CDoodads` / `CTrackable` 33＋2 名）**：`CDestructable` vtable `0x6fa4ffbc` 15 核心槽＋位域 `+0x20`（bit0 隐藏/bit3 无敌）/`+0x30` typeId/`+0x40` occluderHeight/`+0x5c` animSpeed/`+0x60` FloatMiniB；`Create*Destructable*` 软浮点度转弧 `0x3c8efa35`、`fixedRot >= 0` 覆写、`scale ∈ [0.1,10.0]`、无符号 `variation` 夹取 `numVar-1`、非 Z 版 `GetZ_2900` `|r|<0.001→-2` 否则 `min(trunc(r/128),3)`；`GetDestructableLife` 死态强返 `0.0f`；`DestructableRestoreLife` 死态门＋`|req|<0.001→MaxLife` 否则 `max(req,0.5f)`＋`birth` 动画队列；`SetDestructableMaxLife` `mode=1` 比例缩放与 `0.0f`/`1.0f` 下限；`EnumDestructablesInRect` 槽 9 过滤→槽 12 动作；`SetDoodadAnimation*` 4CC `bswap32`＋严格 `d^2<r^2`＋`nearestOnly` 截断为 1＋5 枚特殊字面量（`soundon`/`soundoff`/`show`/`hide`/`death` 前缀关音）；`CTrackable` `'+trk'` 与 `0x80207`/`0x80208` 双事件读回。
- **Q3（声音/音乐 JASS 桥 33/37＋跨族 4＋已落 8 对账，承 E-0279/0280/0283）**：`CSound` `'+snd'` 代理＋`CSoundInternal` (`0x1d4`B) 独占门 `[+0x13c]` 拦截共享标签写修改；`SndDef` 11 项默认字段真字节验真；`Snd_FadeRates` 无符号下限 `1`；`Snd_FlagsConvert` (`0x6f3229f0`) 11 位完整映射（`bit0..6` 左移 1、`bit7/8→0x400/0x800`、`bit9 NOECHODELAY` 清默认 `0x2000`）；`SetSoundDistanceCutoff` 预存平方 `+0x50`；`SetSoundDistances` 写覆写区 `+0x140 |= 1/+0x144/+0x148`；`SetSoundParamsFromLabel` 保留 `WANT3D` bit0；`SetSoundPosition` 释放并清零附加单位 `+0x134`；`VolClampOrMap`/`SetMusicVolume` 无符号夹 `127`（负数夹 127）；`SndChan_SetVol` 听者 `[0x6fbda938..40]` 与 3D 衰减 `1.5^(d/minDist-1)` 精准送入 `_AIL_set_3D_sample_volume@8`；**`SndChan_SetPitch` `1.0f` no-op 原版怪癖实证**；`SndDef_CalcPitch` `RANDOMPITCH (0x1000)` `2.0-u`/`u-2.0` 对称扰动；`ClearMapMusic` (`0x6f339530`)＋`PlayMusic*`/`PlayThematicMusic*`/`EndThematicMusic`；`VolumeGroupSetVolume`/`Reset` 8 组 1000ms 淡变；`GetAbilitySound*` (`effectSound`/`effectSoundLooped`)；`TriggerWaitForSound` 帧写 `+0x34/+0x38/+0x40`。
- **探针与验收**：`probe_e0324_doodad_audio_static.py` → `e0324-doodad-audio-static.txt`（142/142 PASS，sha256 `169ed4fd…87e6db9a`）；`probe_e0324_doodad_audio_emu.py` → `e0324-doodad-audio-emu.txt`（85/85 PASS：Q2=40＋Q3=45，sha256 `39dc4c2b…46f1327a`）；双跑同哈希；`evidence_index_format` 5/5 绿。
- **下一步**：首批可落码契约 **D1–D5**（headless 状态面 vs 渲染/音频设备输出边界）就绪，交下一纯消费写码窗（D2-W）全量落码；未决 U1–U4（`0x6fbe3810` 128 项非线性音量表运期初值、寻路脚印/视野树底层写格、文件头时长多格式解码、Trackable 鼠标拾取射线）留对应渲染/音频/运行期窗。

## R61（2026-12-02 G2-W 写码窗：E-0319「首批契约 H1–H6」消费——`CHashtable` 双层 key 与四标量分表＋77 名句柄族统一值表与类型无关存活门/5 共享 tag 门＋`CGameCache` 双串五型分表与 `SyncStored*` 三参入 E-0210 Store/Clear 队＋122＋5〔`HaveSaved*`〕名全量入桥；纯消费零新 job）

- 窗口：battle 台账 **R61**（G2-W 纯消费写码窗；开工基 `≥38037ae0`，R59 由 C1-EV／E-0323 提交于 `60891d98`、R60 由 D1-EV／E-0324 提交于 `7d775136`，本窗顺延 R61；零 REA job、零 War3.exe 启动/attach、零新取证；`RestoreUnit` 留 E-0318 不越界）。任务记录=`.zcode/plans/battle-cache-hashtable-consume-20261202.md`；证据档=`docs/evidence/e0319.md` 消费注记一；目标 `Game.dll` sha256 `e04d1716…0c3a`。
- **落码面**（新域 `world_runtime/cache_hashtable/` 四子模块＋桥）：
  - **H1 / H2 / H3** `cache_hashtable/{mod,hashtable}.rs`：`CacheHashtableState`（hashtable/gamecache 句柄分配与名字去重、E-0210 `sync_outbox`、存档交界事件）＋`Hashtable`（`slot_id` 对应 `+0x24`、双层 key `(parentKey, childKey)`、null 句柄静默、`parentKey == 0` 早退、四标量独立值表〔`Boolean/Integer/Real(u32 位型)/Str`〕互不覆盖、缺省 `false/0/0.0/""`、`RemoveSaved*`/`HaveSaved*`/`FlushChildHashtable`/`FlushParentHashtable`）。
  - **H4 / H5** `cache_hashtable/handle_store.rs`：`HandleValueTable` 77 名共用一张句柄值表——67 独立核心写 `tag=1`、读不校验 tag，`Save` 类型门先于桶查找，`Load` 读后过同一存活门（销毁/悬空返 null），跨类型互相覆盖不判型；5 共享核心 `SharedHandleKind::{TextTag=2, Lightning=3, Image=4, Ubersplat=5, FogState=6}` `Save` 绕过类型门直写（B-5）、`Load` 校验 `stored_tag == req_tag` 失配返 null（F1），与 67 型共存同表。
  - **H6** `cache_hashtable/gamecache.rs`：`GameCache` `InitGameCache("")→0`、同名复用、`(missionKey, key)` 双串五型分表、`StoreUnit` 额外过单位门、`SyncStored*`（三参 `(Hgamecache;SS)V`）读本地存量入 E-0210 队（命中 `0xa006b..0xa006f`／未命中不污染本地表走 `0xa0070..0xa0074` Clear 对，`SyncStoredUnit` 入口无 `0x6f1d1550` 不重过门）；`SaveGameCache`/`ReloadGameCachesFromDisk` 留交界事件并具名结构化拒（未决⑤，不以成功冒充）。
  - **桥** `script_runtime/cache_hashtable_natives.rs`＋`world_runtime.rs`/`script_runtime.rs`/`script_runtime/tick_exec.rs` 最小接线（加 1 字段＋单行 `try_call_cache_hashtable`）：122 名＋`HaveSaved*` 5 名＝127 名全量入桥；`CoreLiveness` 对接 `TickExecCore` 既有句柄域（含 `DestroyQuest` 的 `detached` 旗与 `DestroyEffect` 的 `ImmediateDestroy` 区分；5 共享型 `fx_env` 池句柄不在存活门集）。
- **验收**（`crates/war3/tests/battle_cache_hashtable_e0319.rs`＋`tests/cache_hashtable_e0319/handles.rs` 8/8 绿）：四份在档证据 LF SHA-256 与 `PASS=90 FAIL=0`、`family CACHE=45 HANDLE=77 TOTAL=122`；122 名册与 `NATIVE_TABLE`、A2 5 tag 机械互证；H1–H6 全契约＋B/C/D/F1/F2 向量重放＋67 型跨类型覆盖与销毁防悬空（timer/group/location/quest/effect ImmediateDestroy/item/unit）＋5×5 tag 矩阵与共存＋77 名正反路径＋127 名空参探针全覆。
- **覆盖审计**（`native_coverage_audit_e0211` 8/8，新增 `cache_hashtable_family_armed_45_77` 锁）：`游戏缓存/同步存储/哈希表` **45/45**（43 Ok＋2 存档交界 Reject）、`存档句柄序列化（Save/Load*Handle）` **77/77** 全清零，`对局流程/存读档` **16/35**（含 `HaveSaved*` 5 名）；全表有臂 **597 / 1291**（`ArmedOk=529, ArmedReject=68`，`common.j` 597 / 1160）。
- **验证**（聚焦口径，全量未跑）：`battle_cache_hashtable_e0319` 8/0、`native_coverage_audit_e0211` 8/0、`jass_tick_exec_e0211_e0231` 18/0、`battle_fx_env_e0313` 8/0、`battle_quest_board_e0311` 12/0、`evidence_index_format` 5/0、`cargo test -p war3 --lib cache_hashtable` 23/0（合计 82/82）；`cargo check --workspace --all-targets` EXIT=0（本窗新增模块零 warning）；全部触及 Rust 文件 `rustfmt --edition 2021 --check` 零 diff。
- **下一步**：H1–H6 首批契约全落；勘正候选 K-5（桶查找键归属：`6f22c570`/`6f214770` 体）、K-6（`HaveSaved*` 5 名入口体）、K-7（`GetStoredUnit` 不存在）与未决⑥–⑩（返 B 成功值、共享 Load 后段、GameCache 分表真字节、`SyncStored*` Clear 分支、`SaveGameCache`/`ReloadGameCachesFromDisk` 写读档体）留后续取证/存档交界窗。

## R62（2026-12-03 P1-EV 纯取证窗：E-0327 玩家 22/24＋触发器/条件/事件 32＋组/点/矩形/区域 25＋计时器/时间 8 JASS 桥全链静态＋`uc_emu32` 真字节）

- 窗口：battle 台账 **R62**（P1-EV 纯取证窗；零 `crates/` 行为码修改、零 REA job、零 War3.exe 启动/attach；避让在途 B10-EV、U2-W 及 E-0328/E-0329）。开工基 `HEAD=fbb9a143`（提交前同步 `43403eba`，E-0327/R62 零撞号）；任务记录=`.zcode/plans/battle-player-trig-geom-timer-ev-20261203.md`；证据档=`docs/evidence/e0327.md`；目标 `Game.dll` sha256 `e04d1716…0c3a`、`War3.exe` `487622df…e5e0f2`、`Scripts\common.j` `9cb04da1…cde924`。
- **取证覆盖（Q1–Q5，四族 87 `common.j` / 89 全表一次闭合）**：
  - **Q1 机械名表对齐与 VA SHA-1**：严格复现 `native_coverage_audit_e0211::family()` 与 `common.j` 交集，合并指纹 `ALL_89_VA_SHA1=7aff2e1f…2b76db`、`ALL_87_VA_SHA1=7564f28d…a1a82a`（玩家 22/24，2 名仅注册表为 `GetPlayerStartLocationX/Y`；触发器/事件 32；组/点/矩形/区域 25；计时器/时间 8）。
  - **Q2 玩家族（24/22，真字节 A1–A10 共 31 组）**：`Get/SetPlayerHandicap{,XP}`（空返 `1.0f`、`|diff|<0.001f` 早退、`0x6f1da800->0x6f64ca50` 回调与 `[0.01,100]` 钳位）；`GetPlayerStartLocationX/Y`（Y 折叠 `(idx+4)*0x2c`）与 `ForcePlayerStartLocation`（`c4/d4/274`）；`Get/SetPlayerTaxRate`（`MAP_LOCK_RESOURCE_TRADING 0x100` 门＋无符号 `min(u32,100)`，`-1→100`）；`IsPlayerRacePrefSet` 强制屏蔽 `0x40`；`IsPlayerAlly/Enemy` 查 `+0x38` 双向空安全；`GetPlayerScore` 25 臂跳表 `@0x6f1e3f58`；`ForceEnumPlayersCounted` 12 槽上界（排除中立 12..15）＋独立计数 `[force+0x40]` 无符号比较（对 E-0245 两处勘正候选）；`Is{,Location}MaskedToPlayer` 对接 E-0323 `0x6f1c3010 == 1`。
  - **Q3 触发器/条件/事件族（32，真字节 B1–B11 共 24 组）**：`CTriggerWar3` 布局（`+0x38/+0x44/+0x58/+0x5c/+0x64/+0x78`）与清理/卸载/DefeatCondition (`'+dfc'`)；全表 `GetEvent*` 门控钉死——`GetEventDamage{,Source}` 无门控、**`GetEventDetectingPlayer` 原版 1.27 双支恒返 0 bug**、`GetEventPlayerChatString{,Matched}` 门控内部转发事件 **`0x80260`**（由 `0x6f25edc0` 接收 `0x80210` 过滤后转发）；`TriggerSleepAction`/`SyncStart`/`SyncReady`（TLS5 线程帧 `+0x34/+0x38/+0x3c/+0x40`＋`CNetCommand 0xa0063`）。
  - **Q4 组/点/矩形/区域族（25，真字节 C1–C8 共 19 组）**：`FirstOfGroup`/`GroupClear`、`MoveLocation`/`DefineStartLocationLoc`、`GetLocationZ`（`max(terrain, walkable)`）、`GetRectCenter{X,Y}`、`SetRect`/`SetRectFromLoc`/`RectFromLoc`（钳 `[min,max-32]` 并折叠）vs `MoveRectTo{,Loc}`（不钳位）、`Region*`（`'+rag'`、`/32+floor` 格量化、矩形 `max+1` 闭区间）、`SetBlightRect`（128 格对齐＋寻路位 `0x20`＋`0x6f473a70`）、`VolumeGroup*`（交叉引用 E-0324 D5）。
  - **Q5 计时器/时间族（8，真字节 D1–D4 共 18 组）**：`CTimerWar3` `TimerGetTimeout/Remaining`/`ResumeTimer`（暂停态读 `+0x50` 重挂 `0x80272`、运行态 no-op）；`UnitApplyTimedLife`/`UnitPauseTimedLife`（承接 E-0318 K-1：7+1 族 4CC `BUan/BFig/BEfn/Bhwd/Bplg/Brai/BHwe`＋默认 `BTLF`、`SUMMONED(4)`、人口退还与防重退、`dur>0` 置 `bit80` 挂 `0xd01c4`、到期经 `vt+0x1a8` 调 `unit->vt[+0x124](&0.0f)` 致死、pause/unpause 存取 `+0xac/+0xa4`）；`SetUnitBlendTime`（`[0,1]`＋`2.384e-7` 门）、`SetUnitTimeScale`（无钳位＋暂停同步门）、`SetUnitFacingTimed`（`<=0.1f` 转即时、否则 `0.03s` 步长最短弧角速率＋`2e-7` 早退门）。
- **探针与验收**：`probe_e0327_player_trig_geom_timer_static.py` → `e0327-player-trig-geom-timer-static.txt`（**199/199 PASS**，sha256 `3d8d62a5…bc4ab0`）；`probe_e0327_player_trig_geom_timer_emu.py` → `e0327-player-trig-geom-timer-emu.txt`（**93/93 PASS**，sha256 `5b7ccdea…5b4512`）；双跑同哈希；`evidence_index_format` 5/5 绿。
- **下一步**：首批可落码契约 **P1–P5**（headless 数据面 vs 渲染/协程/网络同步边界）就绪，交下一纯消费写码窗（P2-W）全量落码；对 E-0245 两处勘正候选（`ForceEnumPlayersCounted` 12 槽/独立计数、`GetFilterPlayer` 槽 8 vs `GetEnumPlayer` 槽 11）与未决 U1–U4 留后续消费/渲染/联机窗。

## R63（2026-12-03 M1-EV 纯取证窗：E-0328 非 AI 剩余六族 152/153 native 全链静态＋`uc_emu32` 真字节——收官 §3.3 摘要行全部 366 名非 AI 余量）

- 窗口：battle 台账 **R63**（M1-EV 纯取证窗；零 `crates/` 行为码修改、零 REA job、零 `War3.exe` 启动/attach；避让在途 B10-EV、U2-W 及 P1-EV/E-0327、S7-EV/E-0329）。开工基 `HEAD=fbb9a143`（终交对账 `fdb8b9a4`，领号 `E-0328` 顺延轮号 `R63`）；任务记录=`.zcode/plans/battle-misc-ui-flow-ev-20261203.md`；证据档=`docs/evidence/e0328.md`；目标 `War3.exe` `487622df…e5e0f2`、`Game.dll` `e04d1716…0c3a`、`Storm.dll` `f8f519cf…8e63eb`。
- **取证覆盖（Q1–Q5，六族 152 `common.j` / 153 全表全链闭合，零与 P1-EV 重叠）**：
  - **Q1 机械名表对齐与 VA SHA-1**：镜像 `native_coverage_audit_e0211::family()`，选择 10（`6b4018be…`）＋对话/文本 13/14（含非 `common.j` `DialogSetAsync @ 0x6f1dfbc0`，`fafa25b1…`）＋科技升级 4（`8d01c130…`）＋地图标志/作弊/预载 11（`9b9e7e76…`）＋对局流程/存读档 19（`ae802f84…`）＋其他 95（`1c7fdab0…`），总表 `common.j(152)=c0e950c3…` / `full(153)=70759385…`；勘正 K-1：`VolumeGroup*` 属 `组/点/矩形/区域` 非 `其他`。
  - **Q2 选择＋对话/文本＋电影滤镜/过场**：`CSelectionWar3` 12 单位上限、同步/本地双表、`SyncSelections` 线程挂起、`Enable*Select` 三旗与清选副作用、`GetPlayerSelectable` bit 6；`DialogSetAsync` `[+0x34]=1`、`GetClickedDialog/Button` 双事件码 `0x8025a`/`0x8025c`、`DisplayTextToPlayer` 自动时长 `0.1*len+3.0`；`CCineFilter` 5 项跳表(1..5)+默认 0、`SetCineFilterTexMapFlags` 位变换 `((v&1)<<2)|(v&0xffffffc1)|1`、过场 `[CGameUI+0x180]` 1..4。
  - **Q3 世界辅助交互**：荒地格宽 `128.0f`/`64.0f`（`0x6f017b90/ba0`）与寻路 bit `0x20`；Waygate 5 名统一查 `'Awrp'` 1..=255 槽、stride 12、位 0 激活＋`floor` 存格与 `+0.5f` 格子中心读回；小地图 16 槽环缓冲、偏好 `0x38`/`0x39`；`IsSuspendedXP` 对 null/非英雄/幻象一律返 `1`；`GetObjectName` 缺省 `"Default string"`；资源/尸体/警报位/事件取值/杂项全齐。
  - **Q4 数学/字符串/转换/`ExecuteFunc`（`uc_emu32` 位级定谳）**：`Acos`/`Asin` 越界返 `0.0f`、`Pow(0,-1)=0.0f`、`R2I` 饱和；**`StringHash` 定谳 `Storm.dll!#590`**（ASCII 大写+`/`→`\`+1023 截断+Jenkins `lookup2`，Unicorn 实跑 `Storm.dll` 15/15 逐位吻合）；勘正 **K-2** `SubString` `i16`+原地 NUL 哨兵（`end<start<=len` 返 `src[start..len]`）、**K-3** `R2SW` 内联 `0x666e69` `"inf\0"`/`max(1,w-p)`/`2^31→"2147483840.000"`、**K-4** `S2R` 不跳前导空白且超 9 位续推指数、**K-5** `SetRandomSeed` 4 素数序 `(%47,%53,%59,%61)*4`；`ExecuteFunc` `+tex`/`+tac`。
  - **Q5 科技/流程/存读档/战役解锁/地图标志/作弊/预载**：`SetPlayerTechResearched` 单调增、`GetPlayerTechCount` `0x10`/`0x18`、勘正 **K-6** `UnitSetUpgradeProgress` 无符号 `cmovb` 致负数钳 `100`；`VersionCompatible` 2×2 矩阵 `[[1,0],[1,1]]`、`SetGameSpeed` 尊重 `MAP_LOCK_SPEED 0x4000`、`SetCampaignMenuRace` RoC-only 1-based `[1,3,2,4]`、`SetMapFlag`/`Cheat`/`Preload*` 及 `CopySaveGame`（事件门+16 上限）/`SaveGame` 磁盘 I/O 边界。
- **探针与验收**：`probe_e0328_misc_ui_flow_static.py` → `e0328-misc-ui-flow-static.txt`（**69/69 PASS**，sha256 `fc0e1514…ef98c28`）；`probe_e0328_misc_ui_flow_emu.py` → `e0328-misc-ui-flow-emu.txt`（**98/98 PASS**，sha256 `de1d5af3…666f3ed`）；双跑同哈希；`evidence_index_format` 5/5 绿。
- **下一步**：首批可落码契约 **M1–M5**（清晰划定 headless 数据面 vs 渲染/UI 呈现边界 vs 磁盘存读档 I/O 边界）就绪，交下一纯消费写码窗（M2-W）全量落码；非阻塞未决 U-M1..U-M7 留后续联机/存档/渲染窗。

## R64（2026-12-03 U2-W 纯消费写码窗：E-0318 单位状态与属性 140 native 首批契约 U1–U8 消费刀）

- 窗口：battle 台账 **R64**（U2-W 纯消费写码窗，接力 G2-W `b322552f`，顺延避让 P1-EV R62 / M1-EV R63；零 REA job、零零桥新取证、零 War3.exe 启动/attach）。开工基 `HEAD=fbb9a143`（提交同步 `43403eba`）；任务记录=`.zcode/plans/battle-unit-attrs-consume-20261202.md`；消费证据=**E-0318**（消费注记一已入 `docs/evidence/e0318.md`）。
- **落码面**（新域 `world_runtime/unit_attrs/` 七子模块＋`script_runtime/unit_attrs_natives/` 三子模块，单源码文件 164–712 行）：
  - **U1** `unit_attrs/{mod,registry}.rs`：140 名权威分派表（`names sha1=8b8277e1…`、`name=fn sha1=ab920990…`、Q2 21/Q3 14/Q4 36/Q5 41/Q6 28、11 个 tag 校验体、K-3 `GetUnitPointValueByType` 无单位门、K-1 `apply_timed_life_adjacent` 邻接函数）＋`UnitAttrState` 聚合根与 `UnitKernelTrace`。
  - **U2 / U3** `unit_attrs/movement.rs`：位置三通道分叉（`SetUnitPosition`/`Loc` 先 `0x6f662cc0(1)` 打断再 `vt+0x180` 十参移动令 vs `SetUnitX/Y` `vt+0xb8`×2→`0x6f03b720`→`0x6f03b630` 直写 `z=0.0f`，并与 `unit_position`/`write_back_unit_position` 协同）；朝向 `RAD2DEG`/`DEG2RAD` 经 `soft_mul`、翼高 `<=0` 夹 `0.01f`、寻路与移动/默认参数 21 名。
  - **U4 / U5** `unit_attrs/state.rs`：`GetUnitState <4` 门、`KillUnit`（无 tag 门 `vt+0x124(0.0f)` 同步 `WidgetRecord`）、无敌/暂停 bit21/爆炸 `0x2000`/守卫 bit2/替代图标 `0x200`/建造进度无符号 `min(,100)`（`-1→100`）/`UnitSuspendDecay`/`SetUnitUseFood`（E-0256 幂等传导）；U5 伤害入口复用 E-0240 `world_runtime::damage`（记录伤害包，内部公式留未决⑥）。
  - **U6** `unit_attrs/appearance.rs`：用户数据、`SetUnitVertexColor` K-2 无符号钳位打包 ARGB（`(-1,300,256,0)→0x0000FFFF`）、指示器/队色/缩放、动画四式共核（rarity 1→`0x10` 其余→`0x20`）、`ShowUnit`、点值/食物/等级/种族、`UnitShareVision`（E-0259）、`UnitInventorySize`（接 E-0309 6 格）、商店与单位池 36 名。
  - **U7** `unit_attrs/predicates.rs`：基础谓词、K-4 归属与同盟、`0x6f966448` 9 型掩码＋11/12/13 字节门、T22 `UnitRemoveBuffsEx` 九实参栈序 `[d,c,e,f,g,a,b,0,1]`、睡眠/警觉（T13/T14/T21）、组增删与枚举 41 名。
  - **U8** `unit_attrs/pool_events.rs`：19 名事件取值统一经 `UnitEventPump`（`0x6f1e5d90`）、`GetFilterUnit`、命名创建、`RestoreUnit`（直接复用 G2-W `CacheHashtableState::gamecache`）、`PlaceRandomUnit`、救援与玩家单位计数 28 名。
  - **桥与接线** `script_runtime/unit_attrs_natives/{mod,q4,q5_q6}.rs`＋`world_runtime.rs`/`script_runtime.rs`/`tick_exec.rs` 最小接线（派发 139 臂；`UnitResetCooldown` 由链路前部 E-0310 `spell_natives.rs` 接管不遮蔽，合 140/140）。
- **验收与覆盖审计**：`crates/war3/tests/battle_unit_attrs_e0318.rs` 6/6（摘要/探针 LF SHA-256 与 99/99、111/111 钉值、140 名 sha1 复算、T01–T27 全 27 组真字节向量、U5–U8 端到端、140 名桥全覆）；`native_coverage_audit_e0211` 9/9（新增 `unit_attrs_e0318_family_armed_163_of_163` 锁：`单位` 族 **163/163** 清零〔161 Ok + 2 Reject〕，全表 **736/1291**、`common.j` **736/1160**）；`jass_tick_exec_e0211_e0231` 18/18（退役已入桥拒面样本 `UnitDamageTarget` → `CaptainAtGoal`）。
- **验证**（聚焦口径，全量未跑）：9 套件合计 **83 passed / 0 failed**（`battle_unit_attrs_e0318` 6/0、`native_coverage_audit_e0211` 9/0、`jass_tick_exec_e0211_e0231` 18/0、`battle_cache_hashtable_e0319` 8/0、`battle_terrain_widget_e0314` 7/0、`battle_hero_e0308` 7/0、`battle_item_e0309` 15/0、`battle_spell_e0310` 8/0、`evidence_index_format` 5/0）；`cargo check --workspace --all-targets` EXIT=0（本窗新代码零 warning）；`rustfmt --edition 2021` EXIT=0。
- **下一步**：U1–U8 首批契约全落；E-0318 未决①..⑩与消费注记一新增口径张力（`GetUnitLevel` vs E-0308、`IsUnitAlly` 默认类型、`GetFilterUnit` 槽号、`*Counted` 截断序）留后续取证窗；`UnitApplyTimedLife`（K-1）归 Timer 桶随 P2-W 消费。

## R65（2026-12-03 B10-EV 纯取证窗：E-0310 U-S3 订单旗标与 20 变体＋E-0309 U-I3/U-I8/U-I9 商店链·阈值体·过滤核＋E-0308 U-H1 英雄称谓＋E-0247 K-1 勘误终裁——四档增补、零新 E-ID、零码零 job）

- 窗口：battle 台账 **R65**（B10-EV 纯取证窗，2026-12-02 开工、12-03 收班；零 `crates/` 行为码修改、零 REA job〔全程零桥 capstone 盘面直读＋`evidence/parsers/uc_emu32.py` 真字节执行台〕、零新 E-ID、零 War3.exe 启动/attach；避让在途 U2-W／M1-EV／P1-EV／W18-EV）。开工基 `HEAD=38037ae0`（提交同步 `64be3ff7`；台账末节 R64→顺延 R65）；任务记录=`.zcode/plans/battle-rejects-k1-ev-20261202.md`；写回档＝四档增补节：`docs/evidence/e0310.md` 增补二／`e0309.md` 增补二／`e0308.md` 增补一／`e0247.md` 增补三；目标 `War3.exe` `487622df…e5e0f2`、`Game.dll` `e04d1716…0c3a`、`Storm.dll` `f8f519cf…8e63eb`。
- **取证覆盖（Q1–Q4，四档增补；零新 E-ID）**：
  - **Q1 E-0310 增补二（U-S3 清剿；264 项）**：`GetOrderFlags@0x6f399290` 真体＝`CCommandBar[game+0x3c8]` 内 OrderTypeReg 运行期哈希表查找（`TSHash_Hash4`；未命中返 0；**无静态初始化表**——勘正本档 Q4「表体」表述）；写方链 `CCommandBar::RegisterOrder@0x6f3aca90`（按钮记录表＋OrderTypeReg「**首次注册者胜**」）←`Game_RegisterIfAbsent@0x6f3552c0`（已有按钮记录不注册）←`Reg5_Static@0x6f359a80`／`Reg7_Static@0x6f359ac0`／`Game_ReRegister@0x6f34df50`；两外壳 E8 调用站全集 **50 站**机械解码（真字节截获 46 站 113 次互证、不符 0）；真实旗标表（attack `0x28006`／move·patrol `6`／stop·holdposition `1`／attackground `0x1000002`；`0xd0007`／`0xd0032` 受注册序约束）；两核 `IssuePt_Core@0x6f1e94b0`／`IssueTgt_Core@0x6f1e9710` 逐位路由（未注册 id「已下发但返 0」、目标置空、降级点订单、尾段二查）；20 名变体入口→门→构造→提交 157 项（`IssueInstantTargetOrder` 以 7／5 触发 4／9 拒、无 `==7` 判定；群组点／目标成员上限 12、群组立即无上限且仅 0 放行；单位 `Loc` 外壳读 `[loc+0x24]/[loc+0x28]`）；TSHashTable 扩容（Storm #405「搬移／就地」两路径）；契约 **S7–S9**；新未决 U-S7..U-S13；E-0250 L212/L215（`patrol=0xd0016`、`holdposition=0xd0019`）勘误建议。
  - **Q2 E-0309 增补二（U-I8／U-I9 闭合＋U-I3 四面闭合；155 项）**：软浮点身份（`0x6f0527e0`＝截断式软乘、`0x6f0529d0`＝软加；E-0269 标签对调勘误候选）与阈值体 `RandThreshold_Gen@0x6f8806a0`＝`base×ₛ((1.0f+(rand mod 2²³)/2²³)−ₛ1.0f)`；`PlaceRandomItem@0x6f222820` 全软浮点、首个 `cum>thr`、空池不抽随机数；过滤核 `Item_ChooseRandomItemCore@0x6f639b20` 五谓词（`exclude`／类与等级键甲乙〔ANY 7、8 特例〕／`level≠−1`／过滤位甲乙）＋TLS 槽 `0x23` RNG 抽取；商店 `'Asid'` 12 槽布局与上架 `0x6f3d85a0`／数据初始化 `0x6f3fe780`／起计时到点 `0x6f41c9e0`／售后 `0x6f3e80e0`／补货 `0x6f406410`／售卖门 `0x6f3e0820` 七步（`0x59` 先于 `0x58`、未登记 `0x40`、满包 `0x11`）／验价 `0x6f3dc780`（金先木后）／购买核 `0x6f407cd0`（买不起不扣资源、先金后木、`CanAddItem≠0` 不入包仍扣资源并售后）／`SetItemTypeSlots@0x6f414520`／全店增删；购买距离门不在本能力体内→U-I14；契约 **I7–I9**；新未决 U-I14..U-I19。
  - **Q3 E-0308 增补一（U-H1 闭合；78 项）**：`GetHeroProperName@0x6f1e28d0` 六门→格式体 `0x6f50b550`（Storm #501／#503 真字节；后缀 2..99 罗马数字、100..65535 十进制、缓冲截断）→读取体 `0x6f325590`（名数取模回绕、`"Default string"`；`"The Unknown Hero"` 仅空指针回退）→分配器 `0x6f26c800`（`n≤1` 不抽随机、最少使用优先＋随机起点＋冲突顺延、返 `count<<16|idx`）；勘正 Q1 事实 5「拼 `" %d"`、缺省 `"The Unknown Hero"`」表述；契约 **H7**；新未决 U-H7（Profile 装载核、`0x6f6743e0`、宿主与调用站等）。
  - **Q4 E-0247 增补三（K-1 勘误终裁；28 项）**：盘面 `[0x6fb593e0]=0x3ecccccd`(0.4f)／`[0x6fb593bc]=0x3dcccccd`(0.1f)；`CUnit_AttachEarlyWarn@0x6f67ad90` 以 `&DAT_6fb593e0`＋键 `0xd019f` 自挂、`CBuffDrain_0p1f_Listener@0x6f5aa9f0` 以 `&DAT_6fb593bc`＋键 `0xd01e6`；判据体 `FloatListener_EntersBand@0x6f10e8c0`＝`(near(old)?armed≠0:old>L)∧(near(new)∨new<L)`、`eps=[0x6fbc5fd8]=0.005f`（静态初始化器 `0x6f003450`）；守卫体 `0x6f65c480` 三路径、`CUnit_BucketHooks@0x6f4e4420` 零次 Attach；**终裁：单位臂阈值 `0.4f`＋`0.005f` 带（旧值带外且 `>0.4f` 时等价新值 ≤`0x3ECF_5C29`；带内滞回须 `armed≠0`）、`0.1f` 属增益 `0xd01e6`、与 E-0314 内联门（`0.4f`＋`0.001f`）对象不同不互斥**；勘误契约＋受影响产品文件清单（`entity_store.rs`／`trigger_events.rs`／`receive_damage.rs`；`terrain_widget/widget.rs` 不动）；新未决 ⑦⑧⑨。
- **探针与验收**：`evidence/parsers/probe_e0310_e0309_e0308_e0247_closure.py`（静态件：契约函数指纹 178＋绝对数据格 113＋注册站实参机械解码）＋`probe_e0310_e0309_e0308_e0247_closure_emu.py`（真字节件）→ `evidence/summaries/e0310-e0309-e0308-e0247-closure.txt`（**1077/1077 PASS**＝静态指纹 552＋真字节 525〔Q4 28／Q2a 28／Q2b 88／Q3 78／N 39／Q1 264〕，sha256 `e4e6ebd4…b68d1d`）；`python -I … --write` 双跑同哈希；`evidence_index_format` 5/5 绿（本窗零 `crates/` 改动，按聚焦口径仅跑该套件）。
- **下一步**：增补契约 **S7–S9／I7–I9／H7** 与 K-1 勘误契约（产品 `entity_store::death_gate_e0247`／`trigger_events::death_gate` 的 `0.1f`→`0.4f`＋`0.005f` 带改码、`receive_damage.rs` 注记同步）就绪，交下一纯消费写码窗；沿留未决 U-S7..U-S13／U-I14..U-I19／U-H7／E-0247 ⑦⑧⑨ 留后续取证窗；E-0250／E-0269 勘误建议留归属窗复核。

## R66（2026-12-03 C2-W 纯消费写码窗：E-0323 镜头 37 ＋ 战争迷雾/可见性 24 ＝ 61 native 首批契约 C1–C5 消费刀）

- 窗口：battle 台账 **R66**（C2-W 纯消费写码窗，接力 U2-W `eb58b5f6`、续 R65 `ed025d1b`；零 REA job、零零桥新取证、零 `War3.exe` 启动/attach）。开工基 `HEAD=ed025d1b`；任务记录=`.zcode/plans/battle-camera-fog-consume-20261203.md`；消费证据=**E-0323**（消费注记一已入 `docs/evidence/e0323.md`）。
- **落码面**（新域 `world_runtime/camera_fog/` 五子模块＋`script_runtime/camera_fog_natives.rs`，单源码文件 141–610 行）：
  - **C1** `camera_fog/mod.rs`（247 行）：`CAMERA_FOG_NATIVES` 61 名权威表（`CAM_37_VA_SHA1=c6c8520c…`、`FOG_24_VA_SHA1=75146f99…`、`ALL_61_VA_SHA1=d9f552fd…`）、`CameraFogState` 聚合根、`+cst`/`+fgm` 句柄域与战役按钮表；
  - **C2** `camera_fog/camera.rs`（454 行）：`CCameraWar3` 10 字段钳位与度入弧出、`wrap_angle_0_2pi`（`FUN_6f045760`）与 `wrap_angle_6f3426a0_quirk`（K-3 ② `>=+2π` 原样、`<-2π` 回卷）、`shortest_arc_diff`（`FUN_6f11fe70`）、`|dur|<0.001f` 立即/补间门（负时长进补间）、Source/Target 噪声缩放与阈值（`2.384e-7`/`2.0e-7`）、平滑因子 `[0,10]`、控制器 null 保旧（A6.4）、Pan/Stop（`[1,7,3,4,5,2,0,6,8,9]`）/Reset 6 档 3 预设、过场/旋转模式、Eye/Target 位置；
  - **C3** `camera_fog/camera_setup.rs`（141 行）：`CCameraSetup`（`+cst`）8 默认字段原始度数 `[1650,5000,304,70,0,90,0,100]`、9 时长槽、`CameraSetupApply` 原版 K-3 ① 怪癖（ROLL(4) 误读 FOV(3) `+0xe0` 时长槽）与 `ApplyForceDuration*`/`ApplyWithZ`；
  - **C4** `camera_fog/fog_map.rs`（428 行）：`CFogOfWarMap` `world_to_cell` 向零截断+钳位、半开 `[x0,x1)×[y0,y1)` 矩形核、`FUN_6f1f4dd0` `R=0/1(2×2)/2(8格)/≥3(Bresenham 2R 行×闭区间)`、`FUN_6f1c3010` 4×3 矩阵＋中立 `0xf000` 哨兵、`FUN_6f2321d0` 共享视野、`FogEnable`/`FogMaskEnable`（`clear=0` 保留黑掩）、`TerrainFogState` ARGB 打包与 5 槽 `[1,3,4,2,0]`；
  - **C5** `camera_fog/fog_modifier.rs`（193 行）：`CFogModifier`（`+fgm`）`+0x20` 位域、创建即应用（`ACTIVE=0`）、`Start`/`Stop` 翻转 `0x40`、延迟销毁与两轮应用；
  - **桥与接线** `script_runtime/camera_fog_natives.rs`（610 行）＋`world_runtime.rs`/`script_runtime.rs`/`script_runtime/tick_exec.rs`/`script_runtime/cache_hashtable_natives.rs` 最小接线（61 名全量入桥，同步 `map_host.fog_{enabled,mask_enabled}`，`CoreLiveness` 纳入 `+cst`/`+fgm` 存活门，与 E-0319 `Save/LoadFogModifierHandle`/`Save/LoadFogStateHandle` 互通）。
- **验收与覆盖审计**：`crates/war3/tests/battle_camera_fog_e0323.rs` **6/6**（4 份证据 LF SHA-256 与 35/35、72/72 钉值、61 名 VA SHA-1 与 `NATIVE_TABLE` 三方互证、全部 72 条真字节向量重放、E-0319 对接、61 名桥全覆）；`native_coverage_audit_e0211` **10/10**（新增 `camera_fog_e0323_families_armed_46_and_29` 锁：`镜头` **46/46**、`战争迷雾/可见性` **29/29** 全清零；`NATIVE_TABLE` **797/1291**、`common.j` **797/1160**，`ArmedOk=728, ArmedReject=69`）。
- **验证**（聚焦口径，全量未跑）：6 套件合计 **53 passed / 0 failed**（`battle_camera_fog_e0323` 6/0、`native_coverage_audit_e0211` 10/0、`jass_tick_exec_e0211_e0231` 18/0、`battle_unit_attrs_e0318` 6/0、`battle_cache_hashtable_e0319` 8/0、`evidence_index_format` 5/0）；`cargo check --workspace --all-targets` EXIT=0（本窗新代码零 warning）；`rustfmt --edition 2021 --check` EXIT=0。
- **下一步**：C1–C5 首批契约全落；E-0323 未决①..④（负时长补间帧步进、`.mdx` 过场相机轨迹、战役按钮落盘键格式、噪声/旋转逐帧积分）留后续渲染/战役/时间轴窗；对局线 §3.3 摘要行余 E-0324 / E-0327 / E-0328（305 非 AI）及 R65 增补（S7–S9/I7–I9/H7/K-1）待后续消费窗逐批落码。

## R67（2026-12-03 A1-EV 纯取证窗：E-0257 增补七攻击域沿留①..⑥＋E-0258 增补一 UD 侍僧采集链与未决①–⑦——两档增补、零新 E-ID、零码零 job）

- 窗口：battle 台账 **R67**（A1-EV 纯取证窗，原拟 R66，因 C2-W `58905b1c` 占 R66 顺延至 **R67**；零 `crates/` 行为码修改、零 REA job〔全程零桥 Capstone 静态反汇编＋`evidence/parsers/uc_emu32.py` 真字节执行台〕、零新 E-ID、零 War3.exe 启动/attach；并行避让 `crates/`、`e0213/e0323/e0329/e0235/e0300/e0326` 及菜单/世界渲染台账）。开工基 `HEAD=ed025d1b`（提交同步 `0bb441c2`）；任务记录=`.zcode/plans/battle-attack-gather-ev-20261203.md`；写回档=`docs/evidence/e0257.md`（增补七）、`docs/evidence/e0258.md`（增补一）；目标 `War3.exe` `487622df…e5e0f2`、`Game.dll` `e04d1716…0c3a`。
- **取证覆盖（Q1–Q2，两档增补；零新 E-ID）**：
  - **Q1 E-0257 增补七（闭合增补六沿留①..⑥＋四处勘正；`uc_emu32` 36 组真字节对拍）**：
    - `FUN_6f17a710`（`HASHKEY_4CC::Hash`，16 项 LUT @ `0x6f964420`，6 组逐位对拍）与两缓存表基 RTTI 身份（`0x6fbe6114`=`UnitUIDef` 128 槽、`0x6fbe613c`=`AbilityUIDef` 32 槽）；两查表核 `0x6f327020`/`0x6f322c30` 均裸 `RET 0` 且 **`EDX` 未用**（勘正一，6 组对拍）。
    - **`byte[unit+0x33]` 极性终裁（勘正二）**：`FUN_6f691240` (`0x6f691288..0x6f6912e3`) 实为 `'A'(0x41)..='Z'(0x5A) → 0x400000 TARGET_HERO`，其余（含 `0x40/0x5b/'h'/0/0xff`）`→ 0x800000 TARGET_NONHERO`（8 组边界实证，确认 R33 勘正候选、废止增补六摘要反向表述）。
    - **`FUN_6f6bd110` 弹道发射编排体（260 指令，`RET 0x14`）与 `'+agl'` (`0x2b61676c`)**：经 `0x6f037350` 解句柄校验 `'+agl'` 托管标记并复制弱句柄（否则双写 `-1`），`(bits & 0xfdffffff) | 0x1000000` 强清死亡位、`CUnit` vs 非 `CUnit` `word[+0x48]` 分流、`vt+0x170 in {-2,-3}` 保留否则 `1`、`vt+0x40()` 触发（6 组真字节全过）。
    - **四宿主 29 处上层调用全函数级 resolve + 勘正三**：`0x6f68abb0`（17 站）、`0x6f479620`（3 站）、`0x6f685560`（8 站）、`0x6f68acb0`（1 站 @ `0x6f654a3c`）；以 `0x6f654a25: int3` 证实 `0x6f654a10` 与 `0x6f654a30` 是两个独立函数。
    - **`FUN_6f02a380` 键名 / `Execute` 八臂 / `0x6fbe4238` 勘正四**：TLS `0x0d` MiscData 键 `"Misc"`/`"MagicImmunesResistDamage"`·`"AllowMultiBounce"`·`"LowGoldAmount"`；`CAbilityAttack::Execute` 八臂跳表 `0x6f477a2c` 与 `0x6f47efd0`/`0x6f47f220`（4 组）；`[0x6fbe4238]=CGameState`（非 `OrderTypeReg`），`FUN_6f1c4fe0(+0x38)=ALLIANCE_PASSIVE(0)`、`FUN_6f1ccfd0(+0x78)=ALLIANCE_SHARED_SPELLS(4)`（6 组解耦对拍）。
    - 落码契约 **A7-1..A7-3** 就绪。
  - **Q2 E-0258 增补一（UD 侍僧闹鬼金矿全链＋四族差异＋未决①–⑦全闭；`uc_emu32` 46 组真字节对拍）**：
    - 12 类采集/金矿 RTTI 与 vtable 谱系完整建档（含 `'Agmb'`=`CAbilityGoldMineBase` 矿基类勘正未决④）。
    - **UD 侍僧 `'Aaha'` ＋闹鬼金矿 `'Abgm'` 5 槽链**：`CheckTarget 0x6f3df040`（`CastToLiveUnit 0x6f667a80` 验 `'+agl'`、`0x28/0x2a/0xb0/0xdd/0`）、`BlightMine::vt+0x2f4 0x6f4a0440`（`race==3` 不死族→`0x22`、同主→`0x2b`、无 `'Buns'`→`0xa1`、基类 `0x6f5ac4c0` 恒 0 不检静音）、`maxMiners=min(DataA,8)`（UD=5）、`SetRate 0x6f4cbe90`（`ratio<=1e-5` 停表，否则 `effective_interval=base/ratio`）、`OnGoldTick 0x6f4d22f0`（跳中立 `0xd/0xf`、直调 `0x6f23db10` 入账不返城、跨 `LowGoldAmount` 发 `0xdf`、耗尽发 `0xde` + `'Buns'/'Auns'` 反召唤自毁）、`OnUnsummon 0x6f49d090` 驱逐全槽、`OnMineDeath 0x6f4ab0b0`（残金 0 同步杀原矿，否则写回残金并恢复原矿）。
    - **NE 小精灵 `'Awha'` ＋缠绕金矿 `'Aegm'`**：`0x6f528100` 校验 `race==4`（`0x21`）+ `'ewsp'`（`0x23`）+ 同主（`0x2b`）；采木 `0x6f592140` 周期直调 `0x6f23db50` 不伤树不返城。
    - **未决②③⑤⑥⑦全闭**：`0x6f5ac320` `[+0xac]` 占有槽（`0xf=PLAYER_NEUTRAL_PASSIVE` 允许全员、否则互盟或 `0x2b`、建造中 `0x31`、静音 `0xdd`、转发 `'Agmb'`）；`FUN_6f675070(5)`→`'tskA'` `0xd0162` 参 5 与 `0x6f3edc40` 唯一写 `bit30(0x40000000)` 后摇锁；`Harvest::CheckTreeTarget 0x6f3e1ec0` 树 `TARGET_TREE(0x40)`/`vt+0x13c`/无木 `0x2e` 对接 `war3map.doo` `CDestructable`；`FUN_6f668e40` 查 `[0x6fbec48c]->[+0x1c0]` 四种族枚举（`1..4`, miss `0`）；SLK `DataC/Area/DataA/DataB` 装载 `+0x194/+0x198` 及 `UpgradeEffect` `0x6f698dd0`/`0x6f698f90 → vt+0x33c/338`（`0x6f3de1c0`/`0x6f3de190` 非零门控）；`GoldMine::TakeGold 0x6f5c8d80` 钳位 `min(req,rem)` 并在归零时 `vt+0x124(0.0f)` 爆矿。
    - 落码契约 **H1..H4** 就绪。
- **探针与验收**：`evidence/parsers/probe_e0257_e0258_attack_gather_static.py` → `evidence/summaries/e0257-e0258-attack-gather-static.txt`（**40/40 PASS**，双跑同 `sha256=ef9817c0…fd4b6`）；`evidence/parsers/probe_e0257_e0258_attack_gather_emu.py` → `evidence/summaries/e0257-e0258-attack-gather-emu.txt`（**83/83 PASS**＝ID 1＋Q1 36＋Q2 46，双跑同 `sha256=d9f6789b…cd8c`）；`evidence_index_format` 5/5 绿（本窗零 `crates/` 改动）。
- **下一步**：增补契约 **A7-1..3**（攻击域哈希/发射编排/联盟位/MiscData/Execute 覆写）与 **H1..H4**（UD 侍僧 5 槽周期直入账、NE 小精灵/缠绕矿、普通金矿占位爆矿与升级容量非零门）就绪，交后续纯消费写码窗；仅余非阻塞 152 写站全表去噪（E-0257）与低矿告警音频/小地图表现接线（E-0258）。

## R68（2026-12-03 B11-EV 纯取证窗：E-0311 增补一 U-QB-1..12 ＋ E-0309 增补三余留未决 U-I5/6/7/11/13——两档增补、零新 E-ID、零码零 job）

- **范围与纪律**：纯取证窗（零 `crates/` 修改、零新 E-ID、零 REA job、零 War3.exe 启动），基点 `e4a2e1e7`，任务记录 `.zcode/plans/battle-qb-item-closure-ev-20261203.md`。
- **核心定谳**：
  - **Q1 E-0311 增补一（32 组真字节）**：`FUN_6f3266a0` 队色指针表 `[0x6fbe6194]+slot*4`；`0x6f3b54a0` 比较器 `maxlen=0x7fffffff`（全长比较）；`LeaderboardAddItem` / `LeaderboardSetLabel` / `MultiboardSetItemsValue` / `MultiboardSetItemsIcon` **四名全经 `0x6f1fba20` 展开 TRIGSTR**；`SetRowCount@0x6f3c1f70` 缩行上界读 `[mb+0x1b0]` 且为无符号 `jae`/`jb`（负计数非法）；`CLeaderboardWar3` ctor 不显式写 `+0x3c`；`MultiboardDisplay(0)` 确经 `SetMultiboard(NULL)` 卸载；`DestroyMultiboard@0x6f20ff40` 不改 `[proxy+0x28]`；`PlayerSetLeaderboard@0x6f1f1f00` 勘误候选终裁＝传 null 不解绑（产品一致）。增补契约 **Q7** 就绪。
  - **Q2 E-0309 增补三（32 组真字节，跳过 B10-EV 已闭 U-I3/U-I8/U-I9）**：`CItem_InitFromType@0x6f63b4e0` 7 项位掩码（含 `uses==0 → 0x1000`）＋`charges`/`life`/`abilList`；`AInv_IsFull@0x6f540cc0` / `AInv_CanPowerup@0x6f5272e0` / `FUN_6f6528a0` 三谓词体；`FUN_6f639ed0` 查 `CItemDB` 返 `[node+0x70]` `cooldownID`；物品事件三填充体 `0x6f24d0b0/24d3c0/24ce50`（`'+agl'` 校验写 `+0x20/+0x2c/+0x44`）与 `GetManipulatedItem` 两路解析体 `0x6f248040`/`0x6f6678d0`；`CreateItemPool@0x6f1de230` / `DestroyItemPool@0x6f1df680`。增补契约 **I10–I12** 就绪。
- **探针与验收**：`probe_e0311_e0309_closure_static.py` **25/25 PASS**（双跑同 sha256 `2d7a362b…c2b952`）；`probe_e0311_e0309_closure_emu.py` **66/66 PASS**（双跑同 sha256 `a27aaba5…57013`）；`evidence_index_format` **5/5 PASS**。
- **下一步**：交后续纯消费写码窗消费 E-0311 契约 **Q7**（补接四名 TRIGSTR、负计数拒、`SetMultiboard(None)`）与 E-0309 契约 **I10–I12**（`ItemState::init_from_type`、`AInv` 三谓词、`ItemPool` 句柄入桥）。

## R69（2026-12-03 D2-W 纯消费写码窗：E-0324 可破坏物/装饰物/可跟踪物 33 ＋ 声音/音乐 33/37〔＋跨族 4〕首批契约 D1–D5 消费刀）

- 窗口：battle 台账 **R69**（D2-W 纯消费写码窗；开工基 `e4a2e1e7`，提交前对账最新 `HEAD == origin/main == 8e18e182`〔已含 R67 A1-EV、R68 B11-EV〕顺延 R69；零 REA job、零 War3.exe 启动/attach、零新取证）。任务记录=`.zcode/plans/battle-doodad-audio-consume-20261203.md`；证据档=`docs/evidence/e0324.md` 消费注记一；目标 `Game.dll` sha256 `e04d1716…0c3a`。
- **落码面**（新域 `world_runtime/doodad_audio/` 五子模块＋桥）：
  - **D1** `doodad_audio/destructable.rs`：`CDestructable` 四枚创建原语共用构造核（`soft_mul` 度转弧 `0x3c8efa35`、`fixedRot >= 0` 覆写、`scale ∈ [0.1,10.0]`、无符号 `variation` 夹取、非 Z `ground_z_tier`）、`GetDestructableLife` 死态强制返 `0.0f`、`DestructableRestoreLife` `0.001f`/`0.5f` 与 `birth` 队列、`SetDestructableMaxLife` `delta==0` 早退＋比例缩放＋`0.0f`/`1.0f` 下限、`ShowDestructable`/无敌/视野遮挡高度/动画分词与速率/`RemoveDestructable`。
  - **D2** `doodad_audio/doodad_trackable.rs`：`EnumDestructablesInRect` 槽 9 过滤栈与槽 12 枚举栈嵌套压弹＋枚举计划、`GetTriggerDestructable` 存活校验、`GetOrderTargetDestructable`（`0x80228`/`0x8024d` 门）、`GetUnitRallyDestructable`、`SetDoodadAnimation{,Rect}`（`bswap32`、`-1` 通配、严格 `d^2 < r^2`、`nearestOnly` 截断为 1、4 枚控制字面量 `soundon/soundoff/show/hide`、`"death"` 5 字节前缀音控）、`CreateTrackable`（`+trk`）与 `GetTriggeringTrackable`（`0x80207`/`0x80208` 门）。
  - **D3** `doodad_audio/sound.rs`：`SndDef` 默认构造、`clamp_fade_rates_unsigned`、`convert_slk_flags_to_miles` 11 位映射、四大创建入口旗标分派、`[+0x13c]` 独占门（`SetSoundChannel 0..=15`/`SetSoundDistanceCutoff` 预存 `cutoff^2`/`SetSoundDistances`/`SetSoundConeAngles`/`SetSoundParamsFromLabel` 保留 `WANT3D bit0`）、`SetSoundPosition` 解绑 `[+0x134]` 附加单位、`VolClampOrMap` 无符号夹 127、`calc_3d_channel_vol` `1.5^(d/min-1)` 衰减、`SndChanState::set_pitch` `0.001f` 下限＋**`1.0f` no-op 原版怪癖**＋缓存、`SndDef::calc_pitch` `RANDOMPITCH` 对称扰动、`Set/GetSoundDuration` `bit0`/`bit1` 状态机。
  - **D4 / D5** `doodad_audio/music_volume.rs`：堆叠音 6 名（含全表 4 名非 `common.j` 原语）、`MusicState`（`ClearMapMusic` `idx=-1`/`buf0=0`、`PlayMusic{,Ex}` 分曲、`PlayThematicMusic{,Ex}` `0x21`、`EndThematicMusic→ResumeMusic`、`SetMusicVolume` 无符号夹 127）、`VolumeGroupState` 8 组 1000ms 线性淡变与选择性复位、`GetAbilitySound{,ById}`（`soundType==1` 读 `effectSoundLooped` 其余 `effectSound`）、`TriggerWaitForSound` 帧挂起状态。
  - **桥与最小接线** `script_runtime/doodad_audio_natives.rs`＋`world_runtime.rs`/`script_runtime.rs`/`script_runtime/tick_exec.rs`/`script_runtime/cache_hashtable_natives.rs`：74 名全量入桥，与既有 8 名声音 native 共用 `SOUND_HANDLE_BASE` 分配序与镜像同步钩子（零破坏既有回归），`CoreLiveness` 增补可破坏物/可跟踪物/声音句柄识别。
- **验收**（`crates/war3/tests/battle_doodad_audio_e0324.rs`＋`tests/doodad_audio_e0324/q3_vectors.rs` 4/4 绿）：四份证据 LF SHA-256 与自检行 `142/142`、`85/85`；纯 Rust SHA-1 复算全部 6 个 `ROSTER_SHA1`；完整对拍 E-0324 全部 85 组真字节向量（Q2=40 ＋ Q3=45）；74 新增＋10 既有全覆。
- **覆盖审计**（`native_coverage_audit_e0211` 11/11，更新 `spell_ability_family_armed_27` 并新增 `doodad_audio_e0324_families_armed_35_and_45` 锁）：`可破坏物/可跟踪物/装饰物` **35/35**、`声音/音乐` **45/45**（`common.j` **41/41**）双双清零，`技能/能力` **27/32**，`组/点/矩形/区域` **20/43**；全表有臂 **871 / 1291**（`ArmedOk=802, ArmedReject=69`，`common.j` **867 / 1160**）。
- **验证**（聚焦口径，全量未跑）：`battle_doodad_audio_e0324` 4/0、`native_coverage_audit_e0211` 11/0、`jass_tick_exec_e0211_e0231` 18/0、`battle_camera_fog_e0323` 6/0、`battle_terrain_widget_e0314` 7/0、`evidence_index_format` 5/0、`cargo test -p war3 --lib doodad_audio` 9/0（合计 60/60）；`cargo check --workspace --all-targets` EXIT=0（本窗新增模块零 warning）；全部触及 Rust 文件 `rustfmt --edition 2021 --check` 零 diff。
- **下一步**：D1–D5 首批 headless 数据面全落；残余 U1–U4（128 项非线性音量表、寻路脚印/视野树写入、文件头时长解码、可跟踪物射线拾取）与 K-1（`CDoodad_SetAnim` 栈参归属复核）留对应音频/渲染/取证窗；§3.3 摘要行余量收窄至 E-0327（P2-W）与 E-0328（M2-W）。

## R70（2026-12-03 S3-EV 纯取证窗：E-0310 增补三 U-S1 超距追击＋U-S2 引导波次＋U-S4 代表簇与 `vt+0x394` 勘正＋U-S6 冷却余时与 `OrderId2String`——单档增补、零新 E-ID、零码零 job）

- **范围与纪律**：纯取证窗（零 `crates/` 修改、零新 E-ID、零 REA job、零 War3.exe 启动/attach；并行避让 `crates/`、`e0213/e0324/e0330/e0169/e0279/e0294` 及菜单/世界渲染台账），开工基 `8e18e182`（提交前同步最新 `HEAD == origin/main == 1d377623`〔R69 D2-W〕后顺延 **R70**）；任务记录 `.zcode/plans/battle-spell-deep-ev-20261203.md`；写回档 `docs/evidence/e0310.md` 增补三（不改 B10-EV 增补二正文）。
- **核心定谳**：
  - **Q1｜U-S1 超距追击与恢复施法（14 组真字节）**：`AAsm_vt400_StartCastTargetPt@0x6f3ed060` 瞬发直通 `Phase1(0)`，非瞬发按对象/点分别测 `castRange` 与 `0.2 rad (0x6fb593cc)` 朝向，派发 `0xd0174` / `0xd016b`（超距带 `castRange`，偏角带 `FLT_MAX`）＋`0xd015f` / `0xd0160`（经 `0x6f408360` 跳表恢复 Phase 1）；`AAsm_vt380_ValidateInRange@0x6f3e5110` 抬手期调 `vt+0x408(useBuffer=1)` 加 `Misc::SpellCastRangeBuffer`（250.0），超距且可移＋目标可见（`0x6f6526a0`）置 `bit 18 (0x40000)`，由 `AAsm_vt39c_FinishOrRechase@0x6f3f08f0` 无缝重推追击；丢视野/不可移/目标失效则不置 `bit 18` 清目标撤警报彻底终止。
  - **Q2｜U-S2 引导波次与打断链（10 组真字节）**：`Phase3@0x6f3edc40` 在 `[+0x94]>0.001f` 时置 `bit 30` 排 `0xd01bd` 通道计时器；`AAsp_OnInterrupt@0x6f41ba20` 清 `0x1000` 并调 `vt+0x388 (OnEndCast)`→`SPELL_ENDCAST`＋取消 `[+0xbc]`；实证 `ANcl`（`DataE` 锁其他技能、`DataA` 写 `[+0x90]`、`DataD` 排 `0xd01c1` 周期特效）、`AHbz`（独立波次实体＋`BlizzardEffect_Stop@0x6f49b220` 截停未发波保留在途波＋连续 3 次空波自停）、`AHfs`（打断 `completed==0` 跳过火圈）、`AUdd`/`AEsf`。
  - **Q3｜U-S4 `vt+0x394` 勘正＋17 核心 4CC 代表簇（14 组真字节）**：全盘 272/272 RTTI 具名 `CAbilitySpell` 派生类零覆写 `vt+0x394`，全继承通用守卫 `CanCommitEffect@0x6f3dccc0`；真效果分发在 `vt+0x3c0`（直系子类覆写）与 `CAbilitySimpleSpell::vt+0x3c0@0x6f3ecb70` 四路分发（单位 `vt+0x424`〔前置 `vt+0x414` + `0x6f46e2a0` Spell Shield 拦截〕/可破坏物 `vt+0x420`/物品 `vt+0x41c`/点 `vt+0x418`/无目标 `vt+0x428`）；完整归档 `AbilityDataLevel` stride `0x68` 13 枚取值核、`HolyBolt`/`DeathCoil` 8 项 3-bit 查表与 `EtherealHealBonus`，及 17 核心对战 4CC 派生类参数契约。
  - **Q4｜U-S6 冷却余时与 `OrderId2String`（12 组真字节）**：`[abil+0xd0]` 由 ctor 初始化为虚表 `0x6f95254c`，`vt+0x18@0x6f0438c0` 经 `0x6f0528b0` 实算 `expire - queue.now`（空节点返 `0.0f`），`Abil_ResetCooldown@0x6f3da2a0` 按 IEEE-754 严格 `rem > 0.01f` 重排 `0.01f`（`rem <= 0.01f` 跳过不延长）；`OrderId2String@0x6f1f18a0` 经 `TSHash_Hash4@0x6f17a710` 查 `[host+0x20]+0x11c`，未命中/空串返 `0`（JASS null），非空串经 `Jass_InternString@0x6f1da520→0x6f7f1540` 入 VM 串表返非零 string id；`OrderId` 负一转零。
- **探针与验收**：`probe_e0310_us1_us2_us4_static.py` **81/81 PASS**（双跑同 `sha256=70483d08…a5977c`）；`probe_e0310_us1_us2_us4_emu.py` **51/51 PASS**（双跑同 `sha256=ea271473…fc51932`）；`evidence_index_format` **5/5 PASS**。
- **下一步**：增补契约 **S10–S13** 就绪，与 B10-EV 契约 **S7–S9** 合流交后续纯消费写码窗（S3-W）一次性落码闭合技能/施法/订单深层行为面。

## R71（2026-12-03 AI1-EV 纯取证窗：E-0330 AI 脚本域全链——AI 入口 6 名＋AI 专属 124 名真分发注册表与行为语义——收官 `docs/matrix.md` §3.3 最后一块空白 native 族、零码零 job）

- **范围与纪律**：纯取证窗（零 `crates/` 修改、零 REA job、零 War3.exe 启动/attach；并行避让 `crates/`、`e0213/e0310/e0324/e0327/e0169/e0279/e0294` 及菜单/世界渲染台账），开工基 `1d377623`（提交前同步至最新 `HEAD == 412e3f59`〔S3-EV R70〕后顺延 **R71**）；新领 **E-0330**（`docs/evidence/e0330.md`，闭合 **E-0211 未决⑥**）；任务记录 `.zcode/plans/battle-ai-natives-ev-20261203.md`。
- **核心定谳（Q1–Q5）**：
  - **Q1｜真运行期注册表与 `E-0211` 未决⑥ 闭合**：`JassRegisterNative@0x6f7e3710` 全盘 2,582 处直调严格三分——主块 `0x6f1e9a50`（1,167）、语法校验占位块 `0x6f6f5d00`（1,291 全绑空桩 `0x6f70a0c0` `33 c0 c3`）、**运行期真 AI 块 `0x6f892dc0`（124 名 0 桩，由 `0x6f1c9465 → 0x6f892d80 → 0x6f892d90` 注册 7 枚 AI Agent RTTI 4CC `AI-1/AI-U/AIts/AIcs/AIgp/AI-C/AItr` 后尾跳，注册进与主脚本同一张全局 JASS native 哈希表）**；审计 `family()` 机械对齐 AI 入口 6 名（`CommandAI`/`ConvertAIDifficulty`/`GetAIDifficulty`/`PauseCompAI`/`StartCampaignAI`/`StartMeleeAI`）＋AI 专属 124 名（100% 同名同签名）；MPQ 生效 `Scripts\common.ai`（`War3Patch.mpq`，98,429 B，`sha256=29f51929…`）含 123 `native`＋120 JASS 函数（唯一差为引擎内建 `DebugBreak@0x6f88e5b0`）；VA SHA-1：`AI_ENTRY_6=d7d4263f…`、`AI_ONLY_124=26222b69…`、`AI_ALL_130=5c2a30a2…`。
  - **Q2｜启动、VM、6 线程调度器与 12 槽 LIFO 命令栈**：`StartMeleeAI ≡ StartCampaignAI`（`0x6f895040` 忽略 `is_melee` 栈参直接 `ret 4`；Melee/Campaign 由脚本内 `SetMeleeAI`/`SetCampaignAI` 写位 `0x4000`）；`CAiPlayer::StartScript@0x6f8a0b00` 编译 `{common.j, common.ai, script}` 建独立 VM（`[+0x248]/[+0x24c]`，二次启动静默忽略）；`CAiPlayer::StartThread@0x6f89dc10` 至多 6 线程槽（`+0x254`），`CAiThread::Run@0x6f890960` 每轮 `op_limit=300,000 (0x493e0)`，超限/`Sleep` 排 `0xd01bf` 定时事件；`PauseCompAI` 为无下限有符号引用计数（`[+0x1d8] != 0` 阻断每 `1.0s` 重试）；`CommandAI` 12 槽为 **LIFO 栈**（满 12 丢弃、空栈返 `-1`、空弹不负）；`MeleeDifficulty` 映 `{1,2,3}`（`0x8000` 优先 `0x10000`）；8 枚 `Debug*`/`DisplayText*` 为单字节 `ret`，`DoAiScriptDebug`/`GetEnemyPower` 恒返 `0`。
  - **Q3｜经济、采集、建造/升级与城镇/费用查询**：`SetProduce` 循环短路三路分流；`SetUpgrade` 调 `0x6f8a10b0` 后**无条件 `xor eax,eax` 返 `0`**；`HarvestGold`/`HarvestWood` 门控 `peons<=0` 早退；`ClearHarvestAI` 轮转 `CAiUnit+0x28` 采集位 `0→2/1→3`；`GetUnitGoldCost`/`WoodCost` 对英雄 4CC（首字节 `'A'..'Z'`）且免费英雄数 `>=1` 归零；`GetUpgradeLevel` 在研 `+1`、`GetUpgrade*Cost` 查 `lvl+1`；4 城槽 `TownWithMine` 按种族分流（HU/OR 须完成大厅、NE 须 `'egol'`、UD 无大厅要求）。
  - **Q4｜攻防波、Captain 与 18 枚标志位**：完整钉死 `CAiPlayer+0x2d0`（默认 `0x80181`，中立敌对 12 为 `0`）16 枚标志位＋`CAiCaptain+0x6c` 5 枚标志位（`SetSmartArtillery` 双队长写 `0x800`）；`AddWaveUnits@0x6f898450` 内置 5 组变形别名（`edoc↔edcm`/`edot↔edtm`/`ohun↔otbk`/`ospw↔ospm`/`ugar↔ugrm`）；**`CAiCaptain::Readiness@0x6f8aa1d0` 忽略 `arg2` 法力旗 ⇒ `CaptainReadiness ≡ CaptainReadinessHP = trunc(min(unit_hp%, hero_hp%))`（含缺员 `×400` 惩罚），仅 `CaptainReadinessMa` 返 `mana%`**；`IsTowered` 查半径 `1200.0` 可攻建筑 `>=2`；`UnitAlive` 验 `!bit8 (0x100)`；`GetHeroLevelAI = lvl + 2 - unspent`。
- **探针与验收**：`probe_e0330_ai_natives_static.py` **35/35 PASS**（双跑同 `sha256=34d2b1bc…38f8d8`）；`probe_e0330_ai_natives_emu.py` **78/78 PASS**（双跑同 `sha256=eff7f702…239b5b`）；`evidence_index_format` **5/5 PASS**。
- **下一步**：首批可落码契约 **AI1–AI5**（含 headless AI VM/状态机与世界反馈接口边界）就绪，交后续纯消费写码窗（AI2-W）一次性入桥闭合 `docs/matrix.md` §3.3 最后一块空白 native 族。

## R72（2026-12-03 AI2-EV 纯取证窗：E-0330 增补一——U-AI1..U-AI3 战术深层行为面真字节闭合、契约 AI6–AI8；不占新 E-ID）

- **范围与纪律**：纯取证窗（零 `crates/` 修改、零 REA job、零 War3.exe 启动/attach；并行避让 `crates/`、`e0213` 残改与同窗 `battle-hero-item-tail`/`battle-prod-order`/`ui-audio-render-tail` 在途文件），开工基 `7271d848`（任务书引用 `5635c6cb` 为其祖先），提交基 `ac887e31`（E-0325 增补二 LAN 窗先行）；仅增补 `docs/evidence/e0330.md`；任务记录 `.zcode/plans/battle-ai-deep-ev-20261203.md`。
- **核心定谳（Q1–Q3）**：
  - **Q1｜U-AI1 主链闭合**：`0x6f8a06c0` 先调门 `0x6f89e180`，门真直接返 `0` 跳过选址；选址链锚玩家建筑定时器 `+0x188`、城镇点表 `+0x1b8`、`'ugol'` 闹鬼金矿、评分核 `0x6f88f2f0`、重试 `0xd01c4`/tag `0x6fbb81fc`。`0x6f890110` 扩张评估缓存 `+0x19c`、金矿门 `>0x258`、spot 表 `[0x6fbf17e0/fc]`、距离 `[0x6fbf17f0]`、无候选 `-1`。`0x6f88f940`（ret 8 = min,max）经 `0x6f891140`/`0x6f88eb10`/`0x6f88ff40`/`0x6f890e80`/`0x6f03c310` 过滤等级与空中旗、距离滞回 `0xc8/0x1388`，命中 `0x6f2651d0(unit,0)` 建句柄，空/全滤返 `0`（真字节 G01–G03）。
  - **Q2｜U-AI2 主链闭合**：`CaptainGoHome 0x6f8a7570` 阶段内半数退却判定（`[+0xbc]>>1` 对 `[+0xc4]`），阶段外以 `+0xf8/+0x100` 点对移动并 `0xd0012` 广播 `+0xfc/+0x104`——**两对字段相隔 4 字节，消费须拆分**；`CaptainAttack 0x6f8a6580`/`AttackMoveXY 0x6f8a4fa0` 置 `[+0x64]=2`、清 `0x2`、广播 `0x6fbf190c`；`PurchaseZeppelin 0x6f8aa0a0` 构造 `'ngad'` 实参序 `[0,0,0x10,[+0x68],0xc,&[+0x44],[+0x34],0xd,0x1388,0x1c,'ngad',0x1f]`、绑定 `+0x22c`、`'lseA'`（立即数 `0x4173656C`）、`'nzep'`、`0x6f8a9510` 运输单；`LoadZepWave 0x6f8a8910` 空组返 `-1`；`0x6f8a7de0` `thr<100` 全局半径 `[0x6fbf1930]`。
  - **Q3｜U-AI3 主链闭合**：分发 `0x6f89df90`（id−`0xd01a0`≤`0x25`；`0xd01a0/2/4→0x6f8a2050`、`0xd01bf→0x6f8953d0`、`0xd01c1→0x6f8a1ad0`、`0xd01c2→0x6f89f5f0`、`0xd01c3→0x6f89ad00`、`0xd01c5→0x6f895620`；`0xd01c4`/越界 default 返 `0`）；门 `0x6f89e780`：`[world+0x3e0]!=0` → 置 `[ai+0x2d0]|0x100000` 放行，否则返 `!bit20`；`FillGuardPosts` 缺员门 `assigned<=[+0x1d4]` → `AddProduce(id,0,-1)`；`ReturnGuardPosts` `[unit+0x194]==0` → `0x6f895a00`；`MergeUnits` 双科技门 `0x36/0x30` → worker `0x6f89d930(ai, qty, a, b)` 组 `0xd00ad/0xd021b`；`StartGetEnemyBase 0x6f8a14d0` 清 `+0x2e0`、注册 `0x6f89b540`、`[+0x2ec]=1`、`0xd01c2` 定时与槽复位，`WaitGetEnemyBase` 读 `[+0x2ec]`；`SuicidePlayer 0x6f8ac150` 目标 `+0x130`＋`0x80/0x4` 旗位＋12 槽复位＋`0xd01c2` 回调。
- **探针与验收**：`probe_e0330_ai_deep_static.py` **59/59 PASS**（双跑同 `sha256=d1b4baf5…3a2ce4`；锚点指纹 `9d7e43d1…`）；`probe_e0330_ai_deep_emu.py` **37/37 PASS**（双跑同 `sha256=c3f359fc…557b46e7`）；均零 REA job、零 `crates/` 修改。
- **下一步**：契约 **AI6–AI8**（headless 选址/扩张/营地选择、队长战术与运输、心跳分发/守卫点/合并/敌基地/自杀；世界反馈边界显式切分）就绪，交 AI2-W 消费窗；余项（`0x6f88f2f0` 评分核、`0x6f890110` 权重、`0x6f897cc0` 节点字段、`0x6f8a7de0` sqrt 路径、`0x6f8a9eb0`/`0x6f8ac550` 体、`0x6f89ad00` case4）沿留。

## 附：LAN 对局内同步取证（2026-12-03，菜单线窗补录·E-0325 增补二；不占 R 号）

- **范围**：菜单线第 98 轮取证窗（E-0325 增补二，`docs/evidence/e0325.md`）补录对局内 W3GS 面——本台账只记对局侧接口锚点，登记主体在菜单台账与证据档。核心接口锚：回合下发体 `0x6f874a10`（op `0x48/0x0C`＋gap cap `latency×4`）、锁步收包核 `0x6f8628a0`（EMA×8 延迟+64 槽 journal）、`0x27` ACK 到齐归并 `0x6f870250`、节拍链 `0x6f86e860→0x6f86e6b0`（state6=回合+lag 看门 `0x6f86e130` 60s）、命令载荷=泵批次 `[sender u8][len u16][cmd_stream]`（E-0219）接 E-0210 命令泵/E-0250 执行域。
- **交接**：契约 **C9–C12** 就绪（e0325.md 增补二节）；LAN 对局内消费写码窗落码时，`0x0C/0x48` 解出的泵批次命令流应入 tick_exec 等价执行域并回连 world_runtime；未决①..⑦（归并体逐句/0x40 16B 块/对局内 0x07 通道/lag 投票载荷等）沿留取证窗。



## R73（2026-12-03 HIT-EV 纯取证窗：E-0309 增补四 商店购买距离门全链 ＋ E-0308 增补二 击杀分经验/复活/回复/Profile——两档增补、零新 E-ID、零码零 job）

- **范围与纪律**：纯取证窗（零 `crates/` 修改、零 REA job、零 War3.exe 启动/attach；并行避让 `docs/evidence/e0213.md`、`docs/evidence/e0325.md`、`lan-ingame-ev`、`ui-audio-render-tail`、`probe_e0318_deep_static.py`、`probe_e0325_w3gs_ingame_static.py` 等在途文件），开工基 `7271d848`；仅增补 `docs/evidence/e0309.md`（增补四）与 `docs/evidence/e0308.md`（增补二）；任务记录 `.zcode/plans/battle-hero-item-tail-ev-20261203.md`。
- **核心定谳（Q1＝E-0309）**：
  - **U-I14 距离门闭合**：`SaleRange_Gate@0x6f5e35e0(ecx=selector; edx=target; [searcher],[0]) ret 8`——`vt+0xec` owner 槽 **`<12` 即退**（只对中立商店生效，`jl 0x6f5e3726`）；selector `0/1/2 → ItemSaleAggroRange(0x6fa35344)/UnitSaleAggroRange(0x6fa35358)/AbilSaleAggroRange(0x6fa3536c)` 经 `0x6f02a4b0(edx=0x6f951b14)` 取值，其它值返 0；`comiss 0.0f` / `jae` 使 **range ≤ 0 恒短路**（原版数据 Item/Abil 键＝0 ⇒ 仅单位售卖 600 生效）；`searcher==0` → `Unit_FindClosestInRange@0x6f661060(filter 0x0e, flags 0x1f)`，过 `0x6f3ffab0` 后 `0x6f673ae0(hit, 0xd000f)`。调用站仅三：`0x6f3db5a6`（`mov ecx,2`＝能力售卖）/`0x6f407ee8`/`0x6f4081e2`。
  - **顾客选择与报错码闭合**：`0x6f3d8040`（`vt+0x64` 目标 + `0x6f1cd000` 校验，唯一调用站 `0x6f3d8074`）→ `0x6f3d80b0` 决策树（`GetBuyer` 空→回退；`0x6f3fd450==0` 退；`u8[buyer+0x33]∉'A'..'Z'`→回退；`[buyer+0x5c]&0x40000000==0` 退；回退 `0x6f3dcee0` 报错码非 0 中止，否则 `0x6f3da8d0(ability,unit,1)` 提交）。`0x6f3fd450` 为 **`neg/sbb/inc` 取反**：返回 1 当且仅当 `((0x80<<idx)&[abil+0x20])==0`。报错码表 `0xdd/0x52/0x8d/0xa2/0xaa/0x72/0x13/0xd9/0x8c/0`。
  - **U-I10/U-I12 闭合**：`0x6f3f7410/7470/74d0`（DataA/B/C）同形 `f(ecx=node; [out],[idx]) ret 8`，`idx<0`/`[node+0x54]==0`/`[容器+0x2c]==0`/`idx>=[容器+0x50]` 四门取默认 `[0x6fbb81d4]`，否则 int 取 `[容器+0x54]+idx*0x68+0x20/0x24/0x28`；`0x6f525900` 注入站先卸（负值）后装（正值）各三次 `AHer_ModifyAgi/Int/Str`，**`permanent` 六处全 0**；owner＝`[unit+0x1f0]` 空则 `+0x80/+0x84/+0x88` 清零。
  - **U-I15/U-I16/U-I19**：`GetBuyer@0x6f3f9370` 槽基 `enu+0xc0` / stride `0xc` / 偏移 `(idx+0x10)*3*4`、`(a&b)==-1` 哨兵、`a1!=0` 回退臂（`0x6f1ccf30(mgr,0,playerIdx)` + `0x6f651470` 收物门）、`ret 0x10`；`ItemData.slk` 15 列名全命中（`stockMax/stockRegen/stockStart/goldcost/lumbercost/cooldownID/ignoreCD/abilList/pickRandom/powerup/perishable/droppable/pawnable/sellable/usable`，抽档 274×35）；`0x6f3fd930` 初始化只 `[+0x20]|=0x10000000`、`[+0x468]=[0x6fa4a5d8]`、清 `+0x46c..+0x478`，**不触 `+0x47c/+0x480`**；**负结论：`'Aenu'`(0x41656e75) 全映像零命中，只有 `'Aneu'`**。
- **核心定谳（Q2＝E-0308）**：
  - **U-H2 收人链**：`0x6f66aa80(ecx=mgr; [unit]) ret 4` 门 `[0x6fb69e68]`(MaxLevelHeroesDrainExp) 或 `0x6f66e760==0`、拒 `[unit+0x5c]&0x40000100`、`0x6f1cd090` 归属、`0x6f46ffc0` 附体、`vt+0xb8`+`0x6f03b720` 取位；`[0x6fb69e64]`(GlobalExperience)≠0 ⇒ `0x6f671e30(mgr+0xdc)` 全局表，否则两轮 `[mgr+4]`/`[mgr+0xc]` 距离比较入 `0x6f671e30(mgr+0x10)` 范围表；thunk `0x6f66aa40`（owner `[self+0x30] ?: 0x6f038ae0`，恒返 1）；`0x6f66aa60` = `0x6f668890()[+0x334] − [hero+0x138]` 英雄序数。
  - **U-H2 等级衰减口**：`xpFactorCount@0x6f327450` → `[node+0x2f8]`；`xpFactor@0x6f327400` → `[node+0x2fc][min(idx,count−1)]`（`cmovb` 夹取），空/0 层 → `[0x6fbb81d4]`=0.0f。
  - **U-H3 勘正**：原記「`0x6f327400/450` 为 `TWN1..9` 读出体」**作废**——二者是 xpFactor 取值对；`TWN1..TWN9` 在映像内只有 `WESTRING_SPECEQUIV_TWN1..9`/`_HERO` 展示串（`0x6fa51740` 起），`SpecEquiv`/`HeroEquiv` 数值键零命中。
  - **U-H4 复活链**：`0x6f3e4a20`（唯一调用站 `0x6f407b16`）`[+0xa0/+0xa4]` 句柄对+`-1` 哨兵 → `0x6f044150` 解目标 → `0x6f672a90(unit,this,0)` → `vt+0xb8` 取位 → `0x6f3f8250(1,1,0,0)` → `0x6f46f440`；槽分配 `0x6f23d960` 走 `[player+0x2b0]` 计数 / `[+0x2b4]` 槽表 / `[+0x2c4]` 优先级，首个空槽（`cmove`）+ 满则驱逐最低优先级（`0x6f35a220(slot,1)`+`0x6f678740`）。
  - **U-H5 回复核**：`0x6f03afb0` = `v = [+0x78] ⊕ ([+0x7c] ⊗ dt)`（软乘 `0x6f0527e0` / 软加 `0x6f0529d0`），`comiss/ja/cmova` 钳到 `[+0x80]..[+0x84]`（**单调不减**），`0x6f10e2c0` 写回；**勘正**：`0x6f4007b0` 是 `0x6f03af40` 事件/音效派发壳（11 调用站），非回复核。
  - **U-H7 Profile**：`0x6f327020(ecx=typeId)` 为按 typeId 的节点缓存（容器 `0x6fbe6114`，ctor `0x6f32d970`，命中 `[node+4]==hash && [node+0x18]==typeId`），Init = `0x6f338a20`，逐列装载 41 个字段名（`Dependencyor/Builds(Count)/Researches(Count)/Trains(Count)/Makeitems(Count)/Sellunits(Count)/Sellitems(Count)/Upgrade(sCount)/Revive/Reviveat(count)/Name/Description/Propernames/ScoreScreenIcon/...`）；**勘误**：`0x6f327020` 全函数**不读 `edx`**（首次触及为 `0x6f327048: lea edx,[eax+eax*2]` 写），故 `"GetProperName"` 是死实参，节点语义与列名无关；源档链路 = `Units\UnitMetaData.slk`（field 名→短 ID）→ `Units\UnitData.slk`（短 ID 列值）。
- **探针与验收**：`probe_e0308_e0309_tail_static.py` **73/73 PASS**（双跑同 `sha256=7a88b86e…3e491f9f`）；`probe_e0308_e0309_tail_emu.py` **41/41 PASS**（双跑同 `sha256=7a225b2812…7f11c1`）；均零 REA job、零 `crates/` 修改。真字节覆盖：服务掩码 6、初始化写域 3、xpFactor 7、三列取值 9、距离门 8、顾客选择 5。
- **下一步**：契约 **I13–I17**（E-0309）与 **H8–H12**（E-0308）就绪，交后续纯消费写码窗；余项（计时器四原语、`ItemData` 逐列偏移、`ItemPoolAddItemType` 权重重源、RNG 双源、槽标志位 1 写方、经验平分与 `GrantHeroXPFormula` 消费体、`+0x84` 上限写方、`0x6f6743e0` 名数取用）沿留取证窗。

## R74（2026-12-03 E0318-D 纯取证窗：E-0318 增补一——Q1 四项终裁＋Q2/Q3 深层体真字节闭合；不占新 E-ID、零码零 job）

- **范围与纪律**：纯取证窗（零 `crates/` 修改、零 REA job、零 War3.exe 启动/attach；并行避让 `docs/evidence/e0213.md`、`docs/evidence/e0325.md`、`probe_e0325_w3gs_ingame_static.py`、`battle-prod-order-ev`、`lan-ingame-ev`、`ui-audio-render-tail` 等在途文件），开工基 `646291ca`（后另有 HIT-EV 提交 `619cbe9e`/`e4702eb6` 占 R73，本窗顺延 **R74**）；仅增补 `docs/evidence/e0318.md`（增补一）；任务记录 `.zcode/plans/battle-e0318-deep-ev-20261203.md`。
- **通道勘正（本窗首要）**：任务书沿用的「SEH 体在 unicorn 内不可执行、须站点钩子替换开场」**作废**——`uc_emu32.Machine` 建好后 `mu.mem_map(0, 0x1000)` 可成功、32 位 `fs_base` 恒 0，故 `push -1 / push handler / mov eax,fs:[0] / push eax / lea eax,[ebp-0xc] / mov fs:[0],eax` 与收尾 `mov fs:[0],ecx` 均按原字节跑通。`ShowUnit`/`GetUnitRallyUnit`/`0x6f2162f0` 三体因此可整段真跑（真字节件 R00 三条断言锁该前提）。先前「零页不可映射」的印象源于错误时机调用。
- **Q1 四项终裁（关消费注记一遗留张力）**：
  - **等级**：`GetUnitLevel 0x6f1e6210` 与 `GetHeroLevel 0x6f1e2870` 同门同分派——`byte[+0x33]∈'A'..'Z'` **且** `[+0x5c]&0x40000000==0` → 尾跳 `0x6f667a20`（`[[+0x1f0]+0x6c]` AGILE 取值 **+1**；`[+0x1f0]==0` 时**体内**回退 `0x6f667100`），否则夹取体。与 E-0308 一致，**非冲突**（K-5）。
  - **联盟**：`IsUnitAlly 0x6f1e8520(hUnit, whichPlayer)` **两实参 cdecl、无 alliancetype**；`(1<<(vt+0xec &31)) & AGILE([player+0x38 域根]+0x38).+0x78`，归一 0/1；属主 32 位移回卷、第三实参无影响（K-6）。
  - **槽号**：`GetFilterUnit`＝ctx **槽 7**（`[ctx+slot*16+0x94/98/9c]`＝容量/计数/基址，读顶 `0x6f26b670`、压 `0x6f26b980`→`0x6f2651d0` 派生句柄、弹 `0x6f26b710` flag=1 释放）；与 E-0263 互证（K-7）。
  - **截断**：`*Counted` 在终端 `0x6f2162f0`——`[req+0x48]` 上限/`[+0x4c]` 计数/`[+0x40]` 型别/`[+0x44]` 属主/`[+0x38]` filter；`计数>=上限` 无符号 `jb` 早退返 **0**；受入序＝解句柄→型别→属主→槽 7 压→filter→组 contains（命中不计）→`inc`→槽 7 弹→释放引用；与 E-0327 同构（K-8）。
- **Q2 深层体**：`ShowUnit` 全路径（收集 `0x6f634510`→第一趟 `vt+0xd0(1)`→`vt+0x80`→第二趟经全局注册表 `0x6fbe40a8`（`[+0x1c]` 上限/`[+0xc]` 表/`-2` 哨兵/`[obj+0x18]==[elem+0x10]`）复验→`vt+0xd0(0)`→`0x6f1205ce(vec,0x6fb830b4,-2,0)`→逐元素 dec 引用；隐藏支仅 `vt+0x84`）；`GetUnitRallyUnit`（`0x6f3f8250(0,0,1,1)`→`0x6f46f440`→`0x6f3fa1f0`→`0x6f1b9690`→`0x6f037810`→`0x6f2651d0` 登记，**不占槽 7**）；伤害两入口（`UnitDamageTarget` 包字段 `+0x0/+0x4/+0xc/+0x10/+0x14=1<<(pid&31)/+0x18=0x6fbb81d4/+0x1c`、**`+0x20` 与栈局部 `[ebp-8]` 同址回填伤害类型**、`vt+0x120(&标志,&pkg,0,0)`；`UnitDamagePoint` `comiss 0.0f,[delay]; jb` ⇒ `>0` 延迟核 `0x6f1df4d0`９栈实参、`<=0`/NaN 即时核 `0x6f6b19e0` 12 实参含 `0xfdd1f00e`）。19 名事件取值器白名单仍以静态跳表/比较链解码为准（Q2-25/26），**新未决⑪**：该族无 `55 8b ec` 开场，真入口 VA 未逐条钉。
- **Q3 深层体**：`0x6f227cb0` 重建体（`0x6f214680(name,0)`→`0x6f227cf0` 五实参，`ret 0x18`）；`0x6f222910` 池抽取（`[+0x24]` 数/`[+0x28]` 项步长 8、权重 `+4`；软浮点加 `0x6f0529d0(ecx=dst,edx=&a,[esp+4]=&b)`、减 `0x6f0528b0`、比例 `0x6f0527e0`、熵 `0x6f199400`；阈值 `[0,总权)`、首个「累计>阈值」项、`-1` 回退 `items[0]`；**软浮点不桩、真字节真算**）；迷雾核 `0x6f1e7e70`（`idx=(gy<<[mgr+0x68])+gx`、字偏移 `idx*2`、`hi=0xf000|word[[mgr+0x30]+…]`、`lo=word[[mgr+0x2c]+…]&0xfff`、`0x6f1c3010` 三态 **==1** 为真；管理器＝`[[0x6fbe4238]+0x34]`）；`IsUnitMasked`/`IsUnitDetected`（掩码 `1<<byte[player+0x30]`、核实参 `(unit, byte, -1)`）；`IsUnitInTransport`（容器恒取第二实参）；`IsUnitIdType` **真分派**（`byte[0x6f1e889c+cat]→jmp[0x6f1e887c+4*idx]`，类别 0 判 `param>>24∈'A'..'Z'`，`cat>0x1a` 返 0）——「ArmedReject」只适用参数域外而非整名恒拒。
- **探针与验收**：`evidence/parsers/probe_e0318_deep_static.py` **74/74 PASS**（stdout 双跑同 `sha256=60ef4744…6cb9c0`；探针 sha256 `1231757f…4bdc76`）→ `evidence/summaries/e0318-deep-static.txt`；`evidence/parsers/probe_e0318_deep_emu.py` **130/130 PASS**（stdout 双跑同 `sha256=610440b8…392a2`；探针 sha256 `61aae73c…94b327`）→ `evidence/summaries/e0318-deep-emu.txt`。真字节分组：R00 3／E01 10／E02 11／E03 12／E04 10／E05 10／E06 10／E07 14／E08 13／E09 4／E10 8／E11 8／E12 7／E13 10。
- **下一步**：契约 **V1–V6** 就绪，交后续纯消费写码窗（影响面清单已入证据增补一：`unit_attrs/{state,predicates,pool_events,registry,mod,appearance}.rs`，`movement.rs` 无涉）；未决⑪（19 名真入口 VA）／⑫（`1<<(pid&31)` 语义）／⑬（`<=0x18` 界语义）与结转②⑤⑧⑩沿留取证窗。

## R75（2026-12-03 PROD-ORDER-EV 纯取证窗：E-0256 增补八 生产真完成站全链 ＋ E-0310 增补四 剩余 11 名 native 清零——两档增补、零新 E-ID、零码零 job）

- **范围与纪律**：纯取证窗（零 `crates/` 修改、零 REA job、零 War3.exe 启动/attach；并行避让 `docs/evidence/e0213.md`、`docs/evidence/e0325.md`、`.zcode/plans/lan-ingame-ev-20261203.md`、`.zcode/plans/ui-audio-render-tail-ev-20261203.md`、`probe_e0318_deep_static.py`、`probe_e0325_w3gs_ingame_static.py`、`evidence/summaries/e0325-w3gs-ingame-static.txt`），开工基 `7271d848`；仅增补 `docs/evidence/e0256.md`（增补八）与 `docs/evidence/e0310.md`（增补四）；任务记录 `.zcode/plans/battle-prod-order-ev-20261203.md`。**轮号顺延**：开工时台账末轮为 R71（初记 R72），提交前复核 R72／R73／R74 已由 AI2-EV（`ac887e31`）／HIT-EV（`619cbe9e`）／E0318-D（`996a577b`）占用，按纪律顺延 **R75**（证据档标题、两探针文档串、两摘要首行同步改名，探针逻辑零改动）。
- **核心定谳（Q1＝E-0256 未决③）**：`CAbilityQueue::OnEvent@0x6f4075b0` 是**链式减法分派**（非跳表）——`cmp edi,0xd01a1` → 高段 `sub eax,0xd01a2` → `sub eax,0x1f`（`0xd01c1` 臂 `0x6f40770d` 经 `vt+0x360`）→ `sub eax,3`（**`0xd01c4` 臂 `0x6f407706` 直调完成站 `0x6f3f0360`**）；低段 `0x80261→vt+0x35c`。完成站五类落点：**(1)** `CGameState[+0x3e0]==0` → 仅 `0x6f3e4860` UI 收尾；**(2)** 清四槽 `[+0xa4]=0`／`[+0xc8]=-1`／`[+0xc4]=-1`／`[+0x11c]=0`；**(3)** 研究/升级族 `0x6f6ace60` → `0x6f65ef60` 派发 `RESEARCH_FINISH 0x8024a`；**(4)** 训练族 `0x6f66ec30` → `0x6f650cb0` 产出 → 复活臂 `vt+0x180` 或 `0x6f65a140` 落地（`or [+0x64],0x300`）→ `0x6f65fed0` 派发 `TRAIN_FINISH 0x80247`；**(5)** 失败路径保留队列、重启计时器（`0x6f415410`）并 `0x6f4193c0` 重排，**不退款**。退还占位在取消站 `0x6f3dd7e0`（全额 `0x6f23db10`/`0x6f23db50`）。完成建筑/升级走 BuildQueue 域（`0x6f40a700`/`0x6f5873e0`），**升级不走 `CAbilityQueue`**。11 键 `0x80240..0x8024a` 发射站表同构（`push key; mov ecx,owner; call 0x6f0566d0` → `0x6f65d6e0(key)` 广播）。结构勘正：虚表长度 Queue **≥`+0x368`**／BuildQueue 止 `+0x33c`／Research 止 `+0x32c`；新域事实 `+0xc0` 内嵌 **7×12B 计时器容器**（ctor `0x6f3cc1f0`→`0x6f3ca7e0` 写 0x55B，句柄对 `+0xc4+i*12`/`+0xc8+i*12`，`-1`=空）。
- **核心定谳（Q2＝E-0310 增补四）**：6 名 `GetOrder*` 公共骨架＝`0x6f1e5d90` 取当前事件枚举 → `key = 枚举 + 0x80200` → 双键门（玩家级 `0x80227`/`0x80228`、单位级 `0x8024c`/`0x8024d`，**`0x8024c = 0x80227 + 0x25`**）→ 取订单上下文 → 读 `[+0x48]`/`[+0x50]`（点位）或 widget 归一链（`0x6f037350` 标签 `0x2b61676c` ＋ `0x6f2651d0`）→ 失配返 `0x6fbb81d4`（BSS `0.0f`）/`0`；`GetOrderedUnit` 键基 `0x80226`，键表 `0x6f1e3b54`＝`[0,0,0]+[1]×34+[0,0,0]`、跳转表 `0x6f1e3b4c`。5 名技能残余：`AbilityId`（4CC→驻留 id，未命中 0）、`AbilityId2String`（4CC→名串→JASS 串，空 0）、`GetLearnedSkill`/`GetLearnedSkillLevel`（英雄学技双键 `0x8022a`(42)/`0x8024f`(79)＝`+0x25`；玩家级 `+0x44/+0x48`、单位级 `+0x2c/+0x30`）、`UnitModifySkillPoints`（六道门 + 透传 delta 给 `0x6f671b60`；`add eax,-0x41` 后 `cmp 0x19`/`ja` ⇒ 域 **A..Z 共 26 值**）。
- **核心定谳（Q3＝`U-S15`/`U-S16`）**：`CAbilityMove` vt `0x6fa34fd8`、`vt+0x0c=0x6f5e02f0`（OnEvent 双跳表＋特例，域 `0xd0002..0xd0144`／`0xd0161..0xd029d`）；`0xd0174` → 索引 `0x13` → 字节表 `11` → `0x6f5e0460` → `0x6f5e2190`（注销旧订阅 `0x6f0434f0`、`[+0x20]&0x200` 死亡门、三参落位）。节流门 `0x6f115060`＝**纯时间门**（体内零调用零逻辑常量；`T=[0x6f9612ec+idx*4]`＝10、`stored` 在 `[this+idx*4+0x7c]`；调用者仅 `0x6f11339c`/`0x6f113623`）——**`CAbilityMove` 不直调**，即「每帧重算周期」由寻路请求层 `T` 决定，能力层只在收到 `0xd0174` 时重设目标（真字节：`now=T` 放行、`T+1` 节流、`2T` 放行、时基回绕按 `now-T` 重算后仍满周期放行）。多盾扫描 `0x6f46e2a0`（`ret 0xc`）从 **`0x2b`** 升到 **`0x32`**（8 类），`[unit+0x1dc]`/`[unit+0x1e0]` 句柄对 → 盾对象 `vt+0x17c` 取类型比对 → `vt+0x180` 吸收，返非 0 立即 `mov eax,1` 短路；**类型号升序＝优先级降序**，Spell Shield `0x32`（`0x6f4e4b10` = `mov eax,0x32; ret`）为**最后匹配、最低优先级**；消耗不在扫描体，而在 `vt+0x180`＝`0x6f4e4b30` 过三道门（`[own+0x5c]&0x40000000`／`[abil+0x20]&0x200`／`0x6f66e610`）与攻击者 `vt+0x1d8`/`vt+0x1f8` 过滤后于 `0x6f4e4ba5` **调用 `vt+0x378` 恰一次**。
- **探针与验收**：`probe_e0256_e0310_prod_order_static.py` **158/158 PASS**（摘要双跑同 `sha256=d52223e2…71a1dafa`；探针 sha256 `af852684…202fb4e2`）；`probe_e0256_e0310_prod_order_emu.py` **78 向量 / 83 断言全过**（摘要双跑同 `sha256=415b0e45…b2a1e746`；探针 sha256 `2470f95a…1dea63aab`）；均零 REA job、零 `crates/` 修改。
- **口径说明**：`docs/matrix.md` §3.3 的「有臂」计数由桥级探针 `native_coverage_audit_e0211.rs` 硬锁 `(27,5)`／`(32,6)`，纯取证窗不得改写——故 §3.3 两行只更新状态列与备注列的**取证面清零**说明（`5/32`、`6/38` 的 11 名入口 VA／门／偏移／返回值全钉），有臂计数留写码窗按桥级探针回填（先例：R71 AI 族 `124｜0｜124` 保持不动）。
- **下一步**：契约 **PO1**（完成站状态机/事件/退款）、**S14**（订单取值器 6 臂）、**S15**（技能残余 + 移动/盾优先级）就绪，交后续纯消费写码窗；沿留 `U-PO1`（`0x80247`/`0x80248` 与 `CONSTRUCT_FINISH` 的世界侧广播消费者）、`U-PO2`（`+0xc0` 容器字段语义与 `+0x94`/`+0x98` 双计时器分工）、`U-PO3`（`CAbilityResearch` 升级真生效体）、`U-S15-②`（`0xd0161..0xd029d` 其余臂语义）、`U-S16-②/③`（其余 7 类盾名册、攻击者 `vt+0x1d8`/`0x1f8` 业务含义）。

## R76（2026-12-03 P2-W 纯消费写码窗：E-0327 玩家 22/24 ＋ 触发器/条件/事件 32 ＋ 组/点/矩形/区域 25 ＋ 计时器/时间 8 首批契约 P1–P5 全落四族清零）

- **范围与纪律**：纯消费写码窗（零 REA job、零新 E-ID、零 War3.exe 启动/attach；任务记录 `.zcode/plans/battle-player-trig-geom-consume-20261203.md`）。纯消费 `docs/evidence/e0327.md` 首批契约 P1–P5 与对 `E-0245` 两处勘正，严守未决边界 U1–U4；严格隔离并行禁触文件面。
- **核心落码**：
  - `crates/war3/src/world_runtime/player_trig_geom/{mod,player,trigger_event,coroutine,geom_region,timer_unit}.rs`：89 名权威表与 7 组入口 VA SHA-1 锚；P1 障碍系数 `0.001f` 早退与 `[0.01,100]` 钳位、出生点强指、无符号税率 `min(u32,100)` 与 `0x100` 锁门、种族偏好屏蔽 `0x40`、空安全盟友/敌对、25 臂 `GetPlayerScore` 跳表、12 槽独立计数无符号比较 `ForceEnumPlayersCounted`（勘 E-0245 #1）、迷雾掩蔽门（复用 E-0323）；P2 触发器开关/复位/计数/条件动作移除、`CDefeatCondition`（`+dfc`）、13 枚 `GetEvent*`/`GetTrigger*` 精确门控（含 `GetEventDamage{,Source}` 无门控、`GetEventDetectingPlayer` 1.27 恒返 0 bug、聊天内部转发 `0x80260`）；P3 协程休眠与同步帧（`+0x34/+0x38/+0x3c/+0x40` 与 `0xa0063` 同步屏障，对齐 E-0324 D4）；P4 `FirstOfGroup`/`GroupClear`、`MoveLocation`/`DefineStartLocationLoc`/`GetLocationZ`、`GetRectCenter*`、`SetRect*` 钳位折叠 vs `MoveRectTo*` 不钳位、`Region`（`+rag`，`/32+floor` 与矩形 `max+1` 闭区间）、`SetBlightRect`（128 格对齐＋寻路位 `0x20`）；P5 `ResumeTimer`/`TimerGetRemaining`/`TimerGetTimeout`、`UnitApplyTimedLife`（7+1 族 4CC、`SUMMONED(4)`、人口退还防重退、`0xd01c4` 与到期致死）与 `UnitPauseTimedLife`、`SetUnitBlendTime`、`SetUnitTimeScale`、`SetUnitFacingTimed`。
  - `crates/war3/src/script_runtime/player_trig_geom_natives.rs`＋`world_runtime.rs`／`script_runtime.rs`／`tick_exec.rs` 最小接线：87 名新入桥＋2 名 `VolumeGroup*` 复用 `doodad_audio_natives.rs`（E-0324 D5），合 89/89 全通；经 `sync_legacy_*` 钩子与既有 `TimerStart`/`PauseTimer`/`TriggerAdd{Condition,Action}` 保持单一真相。
  - 验收：`crates/war3/tests/battle_player_trig_geom_e0327.rs`（双摘要 LF SHA-256 锚＋7 组 VA SHA-1 复算＋93/93 真字节向量逐项桥级对拍＋89 名空参烟测）、`crates/war3/tests/native_coverage_audit_e0211.rs` 四族清零锁（玩家 57/57、触发器 64/64、几何区域 43/43、计时器 17/17 均 `TableUnsupported=0`；全表有臂 **958/1291**、`common.j` **952/1160**）、`crates/war3/tests/jass_tick_exec_e0211_e0231.rs` 退役已入桥样本 `FirstOfGroup`（改用 `CaptainAtGoal`，同 `f50158f5` 先例）。
- **验证（纯本窗隔离树，聚焦口径，全量未跑）**：`cargo check --workspace --all-targets` `EXIT=0`；13 个 Rust 文件单文件 `rustfmt --edition 2021 --check` 全过；5 聚焦套件 **52/52 全绿**（`battle_player_trig_geom_e0327` 6/6、`native_coverage_audit_e0211` 12/12、`jass_tick_exec_e0211_e0231` 18/18、`battle_state_e0211_e0231` 11/11、`evidence_index_format` 5/5）。
- **沿留边界**：严格保留 `e0327.md` U1–U4（障碍系数单位血量比例回调、得分表累加触发源、荒地视觉过渡与建造联动、联机 `0xa0063` 协议包体）。

## R77（2026-12-03 HERO-ITEM-W 纯消费写码窗：E-0308 增补一/二 H7–H12 ＋ E-0309 增补二/三/四 I7–I19 全落码——英雄族 21/21 清零＋商店/池/过滤核/距离门/顾客选择全链入桥，零新 E-ID、零 REA job）

- **范围与纪律**：纯消费写码窗（零 REA job、零新 E-ID、零 War3.exe 启动/attach），开工基 `c21d28a2`；`tick_exec.rs` **零触碰**——新增状态一律挂进既有 `MiscGameHeroConstants.tables: DomainTables`（`profiles`／`item_db`／`shops`／`rand_words`），执行域 RNG 私有故以显式注入通道供给。任务记录 `.zcode/plans/battle-hero-item-closure-consume-20261203.md`。
- **英雄域 H7–H12**：`hero::proper_name`（`storm_str_copy`＝Storm `#501` 至多 `size−1`＋NUL／`storm_str_cat`＝`#503` 先截 `dst[size−1]`／`read_proper_name` 取模回绕与 `"Default string"`／`ordinal_text` 罗马 2..99＋十进制 100..／`format_proper_name` 空指针 `"The Unknown Hero"` 与缓冲截断／`ProperNameGates` 六门／`allocate_name` 最少使用优先＋`(rand×n)>>32` 随机起点＋顺延、返 `count<<16|r`）；`hero::exp`（五段门序＋全局/两轮范围两表）；`hero::profile`（按 typeId 节点缓存、`Propernames` 字符串列表列、`xp_factor` `cmovb` 夹取与空层 `0.0f`）；`hero::revive`（`altar_revive` 句柄对 `and==-1` 判空＋`revive_slot` 首个空槽/满槽驱逐）；`hero::regen`（`v=base⊕(rate⊗dt)`、`cur'=cur>v?cur:(v>max?max:v)` 单调不减）。桥面 `GetHeroProperName` 入臂＋`hero_proper_name_alloc`——**英雄族 21/21**。
- **物品域 I7–I19**：`item::random`（阈值生成体 `0x6f8806a0` 位型 `0x411ffffe` 对拍、抽取核严格 `>`＋兜底条目 0＋空池不抽随机数、过滤核五谓词含 `-1` 等级门与 `itemType 7/8` 特例＋表序＋`(rand×n)>>32`）；`item::shop`（12 槽上架五步含旧上限→新上限双夹、初始化第 i 项落槽 i、起计时到点、售后软减 1.0、补货事件三路、售卖门七步 `0xdd→0x59→0x58→0x40→验价→can_add`、验价金先木次、购买核先金后木扣减＋满包仍扣/建/售后、`set_item_type_slots` 无符号 `min(n,11)`、全店回调）；`item::init`（七项位掩码含 `uses==0→0x1000`＋`cooldownID`）；`item::inventory` 三谓词；`item::slk::ItemDb` 表序快照。桥面 9 名新臂（原 `PlaceRandomItem`/`ChooseRandomItem*` 三拒臂转实臂）。
- **测试**：`battle_hero_e0308` H7–H11 六组＋桥 e2e 改正向断言（`Default string`→装 `Propernames` 取首名→非英雄 0 槽→字面量缺席结构化拒）；`battle_item_e0309/shopchain.rs` 十一组＋9 名 native 端到端。
- **边界与沿留**：门 ⑤ 种族字节 `[u+0x33]` 在 `UnitRecord` 无字段（零触碰约束）→ `race_byte: Option<u8>` 的 `None`＝未建模（不猜填）；`ItemStats` 两等级键与过滤位甲的列对应属 U-I16 残余（注记在字段文档、宿主可覆写）；槽标志位 1 无置位写方（U-I19）；计时器四原语未逐（U-I15）→ 三字段显式承载。沿留 `U-H2/H4/H5/H7` 与 `U-I15..I19` 未动。
- **验证口径（本窗隔离树，全量实测）**：`docs/EVIDENCE.md` 索引格式 5/5、`battle_hero_e0308` 14/14、`battle_item_e0309` 31/31、`native_coverage_audit_e0211` 11/11（只运行不改，四族清零锁与本窗 9 新臂共存）、库内单测 **793/793**；23 个 Rust 文件单文件 `rustfmt --edition 2021 --check` 全过；`cargo check --workspace --all-targets` 在主树被并行窗在途改写阻塞（`render/frame3d.rs` E0596），本窗文件面于隔离树 `cargo check` 零错——隔离树＝`git archive c21d28a2` 基线＋本窗 23 文件覆盖＋独立 target。单测补正中确认三条模型口径：`RegenStat::step` 的 `v` 每步独立不累积、`range_index(rand,2)` 只看最高位、`ItemStats::from_row` 的数值列必须裸数字（`K2` 而非 `K"2"`）。

## R78（2026-12-03 SPELL-CLOSURE-W 纯消费写码窗：E-0310 增补二 S7–S9 ＋ 增补三 S10–S13 ＋ 增补四 S14–S16 一次性落码——技能族 32/32 与订单族 38/38 双清零，20 条变体 `ArmedReject` 尽消，零新 E-ID、零 REA job）

- **范围与纪律**：纯消费写码窗（零 REA job、零新 E-ID、零 War3.exe 启动/attach），开工基 `7eaab4ab`（PO1 消费提交，`≥ c21d28a2`）；轮号于提交前重核沿用 **R78**（R76＝P2-W、R77＝HERO-ITEM-W 已占）；`tick_exec.rs` **零触碰**——命令栏表、订单/技能事件现场、JASS 串驻留表全部挂进既有 `TickExecCore.spell_orders: OrderTable`（`bar`／`order_event`／`skill_event`／`strings` 四字段），`tick_exec.rs:2298` 的原委派即已覆盖新臂。任务记录 `.zcode/plans/battle-spell-closure-consume-20261203.md`。
- **S7 订单旗标运行期表**（`spell::command_bar`）：`TSHash_Hash4/8@0x6f17a710/760` Jenkins nibble-LUT（键小端、尾零字节截断，`ts_hash4(0xD0012)==0x988BB146`、`&3==2`）；`OrderTypeTable` 桶表 `mask==-1 → 0`＋桶链扩容阈值 13（`U-S17`）＋**首次注册者胜**；`CommandBar` 按钮记录表（`Hash8` 于 `bar+0x160`）与订单类型表（`bar+0x188`）；三外壳 `Reg5_Static`／`Reg7_Static`／`Game_RegisterIfAbsent`／`Game_ReRegister` 转调实参逐位；`KNOWN_FLAG_SITES` 33 站＝事实四终值（attack/attackonce `0x28006`、setrally `0x04008006`、Build 的 CmdCancel `0x04000020`、harvest `4`、entangle `0x8000004`、循环站 `0x100200` 等；`purchase 0xd000b` 未入表＝0）。
- **S8 两核逐位路由**（`spell::issue_core`）：`OrderGates` 五门＋`build_core`；`issue_pt_core` 五支（`F==0` 未注册→门过即下发**返 0**；`F&=0x3ff` 后 `F&2`→`F&4` 取 `COrderTarget` 否则 `COrderPoint`、**返 1**；`(F&2)==0 && F&8`→以 owner 代槽、`COrderPoint`、**返 0**；其余不进门）；`issue_tgt_core` 含「目标门失败且 `F&2` → 降级按目标点走点门」的尾段 `tgt_tail`。
- **S9 20 变体**（`spell::order_variants`）：群组点/目标 **12 员上限**（`0xc`）、群组立即**不设限且仅 `0` 放行**（`0xdc` 在群组即拒）、Build 只认 `0`/`0x45`（`0xdc` 属拒）、群组目标 `flags=1` **零下发**、中立立即 `[player+0x30]` 槽且玩家缺席立即返假、未知名解析 `0 → None`（零调用返假）；桥面原 20 名 `is_unsupported_order_variant` 拒臂**整块删除**转实臂。
- **S10 超距追击**（`spell::chase`）：`0xd0174`/`0xd016b` 派发（超距带 `castRange`、在距偏角 `>0.2 rad` 带 `FLT_MAX` 原地转向）、`0xd015f`/`0xd0160` 恢复、`SpellCastRangeBuffer=250.0`、bit18 `0x40000` 无缝重追 vs 失视野/不可移终止。
- **S11 引导波次**（`spell::channel`）：Phase3 凭 `[+0x94] > 0.001f` 维持 `0xd01bd`；interrupt 清 `0x1000`→`vt+0x388`→SPELL_ENDCAST 并清 bit2/11/30、取消 `[+0xbc]`；`AHbz` 截停保留在途波＋3 空波自停、`AHfs` 打断跳过火圈、`ANcl`/`AUdd`/`AEsf` 分派。
- **S12 效果分发**（`spell::effect`＋`spell::cast` 勘正）：`vt+0x394` 为 **272/272 全继承的 `CanCommitEffect` 提交门**（非效果体），真派发在 `vt+0x3c0` 与 `CAbilitySimpleSpell` 四路 `0x418/41c/420/424/428`（`0x428` 空派发、Spell Shield `0x6f46e2a0` 先行拦截）；`AbilityDataLevel` stride `0x68`、17 核心 4CC 代表簇、HolyBolt/DeathCoil 8 项 3-bit 表与 `0x2000` 亡灵半伤、Ethereal 治疗 1.66。
- **S13 冷却余时与串 id**（`spell::precast`）：`timer_remaining(expire, now) = expire-now`（无计时器 → `0.0f`）、`reset_cooldown_at` 委派、IEEE-754 严格 `rem > 0.01f`（`10.01−10.0 > 0.01` 成立 → 重排）；`OrderId2String` 未命中/空串 → 0，非空串驻留返非零 id（同串同 id），承载为 `OrderTable::intern`（`U-S20`）。
- **S14/S15/S16**（`order_getters`／`skill`／`shield`）：六名订单取值器双键门（`0x80226..28`／`0x8024b..4d`，错配 → `0.0f`/`0`，点读 `[+0x48]/[+0x50]`、目标读 `[+0x44]/[+0x48]` 且 `-1`＝空）；五名技能取值器（双键 `0x8022a`/`0x8024f`＝+0x25、等级域 A..Z 26 值、`UnitModifySkillPoints` 六门＋原样透传 delta）；多盾 `0x2b..0x32` **升序扫描**（首个吸收即短路，Spell Shield `0x32` 最低优先级、`vt+0x378` 恰一次消耗、无蓝 `0x2000000`）与 `0xd0174` 移动目标复位＋`FUN_6f115060` 纯时间门（周期 10、`[this+idx*4+0x7c]`、回卷分支）。
- **测试**：新增 `battle_spell_closure_e0310` **10/10**（哈希位型/33 站终值/扩容/首注册胜、20 变体经桥实跑、追击与引导链、效果核与四路派发、余时与重排、六名+五名取值器、串表、多盾与节流）；`battle_spell_e0310` **8/8**（原 U-S3 具名拒块改正向）；库内 9 个新模块单测随 `--lib`（受并行窗 `item/slk.rs` 测试体在途阻塞，未计入）。
- **验证口径**：`battle_spell_closure_e0310` 10/10、`battle_spell_e0310` 8/8、`evidence_index_format` 5/5、`native_coverage_audit_e0211` **10/12**——两处失败＝**审计锁未更新**（`spell_ability_family_armed_27` 锁 `(27,5)` vs 实测 **`(32,0)`**；`order_family_armed_32` 锁 `(32,6)` vs 实测 **`(38,0)`**；按纪律只运行不改，锁留后续统一更新）；台账快照 `NATIVE_TABLE` 1291＝ArmedOk 930／ArmedReject 46／TableUnsupported 315（并行窗同刻在写，只作快照）。`cargo check --workspace --all-targets` 在主树被并行窗在途改写阻塞（`audio.rs:529` 语法、`E0596 apply_particles_pref`、`tests/tail_win_audio_render_20261203.rs` 16 错），并行面落定后 `cargo check -p war3 --lib` **0 错**、本窗 16 文件零告警、单文件 `rustfmt --check` 全绿。
- **新登未决**：`U-S17`（`TSHashTable` 扩容 `newSize` 公式与桶链阈值语义，只保证「扩容后全量可查」）／`U-S18`（`Game_ReRegister` 记录缺席读空指针）／`U-S19`（`Unit_CanIssue*` 逐能力订单匹配谓词，产品门＝三重禁用门归并）／`U-S20`（能力名↔驻留 id 数值不与原版对拍）／`U-S21`（`UnitModifySkillPoints` 落地体钳制）；沿留 `U-S15-②`／`U-S16-②③` 未动。

## R80（2026-12-03 MISC-UI-FLOW-W 纯消费写码窗 M2-W 首发＋同日续作窗收口：E-0328 非 AI 剩余六族 152/153 native 契约 M1–M5 全落码——六族收官，零新 E-ID、零 REA job；增补一「读盘证伪→真字节 52/52→改实现」）

- **范围与纪律**：纯消费写码窗（零 REA job、零新 E-ID、零 War3.exe 启动/attach），开工基 `5acbe048`（R79 提交）；M2-W 首发窗中断后由同日续作窗接续收口（归属分析→查库→补录循环→写码→文档，全程主目录无 worktree）。任务记录 `.zcode/plans/battle-misc-ui-flow-consume-20261203.md`。
- **落码面**：六族 153 名（选择 10／对话/文本 14〔DialogSetAsync 非 common.j〕／科技升级 4／地图标志·作弊·预载 11／对局流程·存读档 19／其他 95）全量入新桥 `script_runtime::misc_ui_flow_natives` 七模块（select/dialog_cine/world_aux/math_str/tech/flow_save/mod），状态挂 `world_runtime::misc_ui_flow` 七域（selection/dialog_text/world_aux/math_str/tech_upgrade/flow_save/mod）＋`TickExecCore` 桥辅助块（ctx 字段注入、replay/联机门、timed_texts、荒地逐格、tech 计数泛化、`rng_debug_index_word`、`MapHostState.version_supported` 注入口）。既有臂保留 `tick_exec.rs` 原位。
- **跨域单一真相**：地图旗/游戏速度/队伍数/起始位优先级/版本＝`map_host`；已研究等级＝`tech_levels`；消息区＝`timed_texts`（与 `DisplayTimedTextToPlayer` 同存储）；荒地格集与寻路位＝`player_trig_geom`（E-0327）；人口占用＝`unit_attrs` 类型数据；`StringHash` 走 `storm::string_hash_storm_590` 单源。
- **结构化拒改判**（M2-W 首版把 12 名记作空参 ArmedOk，续作窗按「未知不写猜测回退」改判）：空参 141 ArmedOk／7 ArmedReject〔产串三名 I2S/R2S/R2SW 产出串不在字面量表；宿主无存档盘面三名 SaveGameExists/RemoveSaveDirectory/RenameSaveDirectory（路径不安全→原版拒 false 且不触盘）；VersionSupported 表 `0x6fbb80e0` 落 `.data` 未初始化段——PE 原始数据之外、运行期写方未取证、宿主未注入〕／5 TableUnsupported〔ForceEnumAllies/Enemies 枚举体只有地址在档；GetAttacker/GetRescuer/GetConstructedStructure 键集在档、匹配臂取值字段未逐字节〕。审计锁 `misc_ui_flow_e0328_six_families_classification` 按改判重写（原「153 全 ArmedOk」锁作废）。
- **增补一（本窗补录循环，不占新 E-ID、增补挂 E-0328）**：消费中读盘反汇编证伪 M2-W 首版两处软浮点假设——①`DisplayTextToPlayer` 时长实为 SSE 标量链（Storm!#506 取长→`cvtdq2pd`＋无符号修正表→`cvtpd2ps`→`mulss 0.1f`→`addss 3.0f`，IEEE 就近）；②`PreloadEnd` 毫秒实为 `mulss 1000.0f`＋CRT 转整体 `0x6f7712e0`（**`__ftoui3` 语义：界内截断、越界取低 32 位回绕 `1e10→0x540be400`、inf/NaN→0**）。`uc_emu32` 真字节执行台对拍 52/52（FTOUI-01..17/PRE-01..11/TXT-01..13/CORPSE-01..11；判别向量 `0.029f→29`、`3.3f→3300`、len=2/7/14 `…cccd`；`CreateCorpse` 确证走软浮点乘 `FUN_6f0527e0`，90°→`0x3fc90fda`）。CRT BSS 浮点常量九槽静态初始化器定谳（`mov edx,N ; mov ecx,&槽 ; jmp int_to_f32`→值=(float)N；文件镜像为零）。落地：`auto_text_duration` 改 SSE 通道、`PreloadState` 三字段并单一超时槽 `timeout_ms`（`[mgr+0x10]` 三写方读盘同址）、新增 `crt_float_to_u32_bits`、ExecuteFunc null/空名不登记（查名缺失静默）、`corpse_facing_rad` 显式封装软浮点通道。摘要 `evidence/summaries/e0328-supp1-static-asm.txt`（15/15）＋`evidence/summaries/e0328-supp1-sse-crt-emu.txt`（52/52），探针 `evidence/parsers/probe_e0328_supp1_{static,sse_crt_emu}.py` 双跑；SHA-256 双锚入 `E0328_SUPP1_{STATIC,EMU}_SUMMARY_SHA256`。
- **K-4 撤回**：M2-W 的「S2R 8 位尾数勘误」系 IEEE 舍入伪影，撤回——证据档「9 位尾数」为准；S2R 16 向量位级闭合（含 E-0250/E-0247 在档真值十条）。
- **U-M18 RNG 核冲突（阻塞级，登记未决不在本窗改）**：`GetRandomInt/GetRandomReal` 走产品 `JassRng`（E-0253 转录 272 词表、dword 模数 188/200/212/216），但 E-0328 RNG-1..3 step0 与 E-0322 Q6 两份独立真字节均匹配 `render::particle2::StormRng`（61 词表 `0x6f964e48`、字节模数 0xbc/0xd4/0xec/0xf4、索引 b>>2）：seed 0 step0 `0x16be8aa9`（JassRng `0x3eea5665`）、12345→`0xa04d0406`（`0x2565e979`）、`0x7fffffff`→`0x7736e4c0`（`0x1c2e07e3`）、Q6 seed `0x12345678` idx `0x7c746084` 四步链全中。偏差钉测试锁两模型分歧位型；改核牵连全库回归（JASS enum 抽样、粒子域），归专门刀。
- **测试**：新增 `battle_misc_ui_flow_e0328` **30/30**（双摘要 SHA-256 锚、153 名表机械钉与逐条 VA、族/合计 SHA-1〔排序键=名：`Preload` 是 `PreloadEnd` 前缀，按整行排会因 `|`>E 调换——首版即错在此〕、Storm#590 590 向量、S2R 16 位级、R2SW-11、RNG step0 裁决与 U-M18 偏差钉、Asin/Pow 产品近似偏差钉、增补一三通道向量、`VersionSupported` 表越原始数据 PE 钉、荒地纯函数）＋`battle_misc_ui_flow_e0328_bridge` **11/11**（桥级门控/单一真相/结构化拒集合/空参分类）；`native_coverage_audit_e0211` **14/14**（E-0328 锁改判重写）。`cargo check --workspace --all-targets` EXIT=0、本窗零新增告警（余 115 条均其他窗既有）；单文件 rustfmt 全过；删临时探针 `zz_m2w_probe_tmp.rs`。
- **流程偏差自记**：M2-W 首发窗曾用一次 bash heredoc-python 就地补丁临时探针 Rust 文件（ASCII、编译验证）——违「Rust 源一律 Write/Edit 工具」纪律，特此记录，续作窗全程未再犯。
- **新登/沿留未决**：`U-M6` SubString start<0 越界前读安全门／`U-M7` ChooseRandomCreep·NPBuilding 池源（宿主注）／`U-M9` ForceEnum 枚举体／`U-M10` 45 流补料 `0x6f675fe0`／`U-M11` 事件读取三名匹配臂字段／`U-M12` 荒地格映射（**产品近似非原版判式**：`0x6f472320` 实际 fmod 128 对齐＋地形角点记录 `0x6f724e60`＋`[game+0x34]` 网格对象原点缩放；线索入增补一静态摘录 S4）／`U-M13` Asin 核（产品近似＝π/2−acos）／`U-M14` Pow 核（`Pow(9,0.5)` 差 1 ulp 钉）／`U-M15` R2SW 舍入算术与 >1 向量缩放／`U-M16` S2R >3 位小数缩放与 S2I 溢出沿／`U-M18` RNG 核冲突（阻塞）；另：ShowInterface 四态映射、GetWorldBounds 与 TerrainDomain 同一性、SetBlight 判式（并入 U-M12）、运行期串堆、PreloadGenEnd 尾行、战役档案存储、叙述 VA 与机械表出入，均入 e0328.md 消费注记。
## R81（2026-12-03 ITEM2-EV 纯取证窗：E-0309 增补五——物品族余留 33 名 `TableUnsupported` native 全链＋11 个库存内部体升真字节＋`RemoveItemFromStock` 对账＋`U-I15` 计时器四原语与三余体，零码零 job、零新 E-ID）

- **范围与纪律**：纯取证窗（零 `crates/` 行为码、零 REA job、零新 E-ID、零 War3.exe 启动/attach），开工基 `991deb55`（提交前同步至 `4c0cc79f`），任务记录 `.zcode/plans/battle-item2-ev-20261203.md`。33 名目标 native（`ROSTER_SHA1 = d37dd807e03b21bf25aa9484625dfd00bc478473`）在 `Game.dll` `.text` 的 `JassRegisterNative (0x6f7e3710)` 注册站逐项核验 33/33。
- **Q1 库存环（6 名外壳＋11 内部体全升 `uc_emu32` 真字节）**：`UnitAddItem@0x6f1fa610` 先解原持有者并经 `IsLiveAgile@0x6f037810` 调 `Unit_RemoveItem` 再加；`UnitAddItemToSlotById@0x6f1fa7b0` 先于库存门在单位位置 `CreateItem_core`（门败留地面不销毁），过门置 `0x100` 后调 `Unit_AddItemToSlot@0x6f64bf00`（合并 `DataC!=0 && bit11`，`DataC==0` 时 powerup 回落入槽）；`AInv_GetSlot@0x6f53bbf0` 无符号 `jb`（`slot=-1`/`6` 返 `0`）；`AInv_AddToSlot@0x6f524870` **有符号 `jl` 引擎怪癖**（`slot=-1` 放行并覆写 `inv+0x64/+0x68`）＋非幻象发 `Unit_EmitPickup@0x6f65d5c0`（站 `0x6f524a92` 闭 `U-I11` 残余）；`AInv_AddItem`/`AInv_UsePowerup`/`AInv_RemoveItem`/`Unit_AddItem`/`Unit_RemoveItem`/`Unit_RemoveItemFromSlot_core`/`CItem_Activate`（4 槽 `" ,-_\t"` 分词＋powerup 销毁/失败回滚）/`CItem_Detach`（发 `DROP`＋倒序卸＋清 `-1,-1`）全真字节闭合。
- **Q2 使用与掉落（6 名＋`CItem_GetOrder`＋派发边界）**：统一 4 重门；`UnitDropItemPoint`→`0xd0021`（`0x6f1e9140` 放行 `0`/`0xdc`）、`UnitDropItemSlot`（`0 <= slot < inv_size`）→`0xd0022+slot`（`0x6f1e96c0`→E-0310 S8）、`UnitDropItemTarget`→`0xd0021`（`0x6f1e91f0` 目标门败降级点门）；`UnitUseItem{,Point,Target}` 经 `CItem_GetOrder@0x6f63ab40`（`usable 0x200` 门＋`'AAsp'` 检索→`slot+0xd0028`，否则 `0xd0142`）对接 E-0310 S8 三核。
- **Q3 读写族 15 名 ＋ 事件取值 2 名**：全表逐名真字节对拍——`GetItemType(nil)==7`（非 0）、`IsItemSellable` 读 `CItemDB+0x50`（非实例 `+0x20`）、`SetItemDropID`→`[+0xcc]`、`SetItemInvulnerable`→`vt+0xa8(0x6f471a20)` bit3、`SetItemPawnable` bit13、`SetItemPlayer`→`[+0x74]`＋变色门、`SetItemPosition` 先卸活持有者再 `DropAt`、`SetItemUserData`→`[+0x80]`、`SetItemVisible` 持有中 no-op／地面走 `vt+0x80(0x6f63d900)` 与 `vt+0x84(0x6f63b200)`、`GetOrderTargetItem`（`0x80228`/`0x8024d`＋`'item'`＋活 `'+agl'`）、`GetSoldItem`（4 键跳表 `0x8030f/0x80315` 读 `[ctx+0x44/+0x48]`、`0x80320/0x80326` 读 `[ctx+0x38/+0x3c]`）。
- **Q4 枚举 3 名**：`EnumItemsInRect@0x6f1e0230`（掩码 `0x4f70000`、回调 `0x6f1e98b0` 精确 `'item'`＋跳过已持有物品＋Filter 槽 `0xe`／Enum 槽 `0xd` 嵌套压弹）与 `GetEnumItem`/`GetFilterItem`（栈槽 `0xd`/`0xe` 空返 `0`）。
- **Q5 `RemoveItemFromStock` 对账 ＋ `U-I15` 闭合**：`RemoveItemFromStock@0x6f1f2d40` 经 `'Asid'` 调 `0x6f40eaf0` 与 I9 全对账；`CAgentTimer`（`0x6f0437e0/30d0/34f0/3600/3900`）120s 分块（CRT `0x6f002120` 填 `[0x6fbb8324]=120.0f`）＋`0.0001f` 下界闭合；三余体 `Unit_EmitSellItem@0x6f65f2d0`（发 `0x8030f` 四槽＋`0x80320` 三槽，与 `GetSoldItem` 严丝合缝）、`SellItem_OtherEvents@0x6f4063c0`、`Stock_IsFull@0x6f3d3590`（严格 `< 0.001f`，1-ulp `0x3a83126e/6f`）闭合。
- **探针与契约**：`probe_e0309_item2_static.py` **47/47 PASS**（双跑 sha256 `3bb9d15361e89690c0d8972c62940bc240f266bcfd7aef33b9848e4c36c67c84`）＋`probe_e0309_item2_emu.py`（＋`e0309_item2_emu_q345.py`）**136/136 PASS**（双跑 sha256 `6d36f74c2ae018489164837aa6c23dbf4e6bbcb8a56fb16f592ebbcd3398c7a3`）；增补契约 **I20–I24** 就绪交后续纯消费写码窗；新登未决 `U-I20`（`0x6f02f3f0` 四叉树枚举顺序）。

## R82（2026-12-03 AI-DRIVE-W 纯消费写码窗：E-0330 Q2.3 AI 线程驱动路径**直跑部分**接线——`StartMeleeAI／StartCampaignAI` 之后线程不再零调用方；`Run` 返回码处置／`0xd01bf` 排程／重启留显式 Pending，零新 E-ID、零 REA job）



- **范围与纪律**：纯消费写码窗（零 REA job、零新 E-ID、零 War3.exe 启动/attach），收班基线 `1c8edd83`（WARP-BISECT-W，纯文档）。任务记录 `.zcode/plans/battle-ai-drive-20261203.md`（闭合核查①②③、向量覆盖表、空洞 G1–G12）。

- **开工闭合核查（任务书①②③）**：① `0xd01bf` 排程原语产品侧无已证承载——`CAiThread::ScheduleTimer@0x6f892360` 全库无体级证据，投递链只到 deep-emu A04「`0x6f89df90` 把 `0xd01bf` 路由到 `0x6f8953d0`」，`0x6f8a1ac0` 体未取证→Sleep／超限重启留显式 Pending。② op 限额计数口径已有证据化实现（E-0211 J3 §4 派发条数；`stream_vm::dispatch_loop`）。③ `[0x6fbf1854]` 只有读方有向量（B10/C17/W01），写方无证据（勘误候选 G11：在档 `Run` 伪码只切换 `[CAiPlayer+0x29c]`）；产品 `current_slot` 只承载读方语义，`current_ai_slot` 槽 0 兜底无证据（G10）。

- **向量覆盖核查**：natives-emu 78 向量里只有 **A12**（OnTimer 暂停门：`[CAiPlayer+0x1d8] != 0` 含负值→重排 `1.0s` 不执行；`== 0`→Run）碰到线程路径；`CAiThread::Run@0x6f890960` 的返回码分叉（返 2→排 `1.0s`／返 3→按时长排／其他→线程结束）**零真字节向量**——探针把 `Run` 整体钩成替身，只有三条静态锚（`push 0x493e0`／`mov edx,0x6f96fbe0`／`call 0x6f892360`）与伪码。

- **落码面**：新 `world_runtime/ai/drive.rs`（`AiThreadDrive`）——桥臂只登记启动请求（玩家槽＋脚本名经桥内字面量串表解析；运行期串记 `None`→装载必败 `NameUnavailable`），宿主 run／帧泵返回后（native 臂内不可重入第二个 VM）装三文件单元 `{common.j, common.ai, script}`（宿主供给面 `AiScriptUnitSource`；未装即 `ScriptSourceUnavailable`，失败即 `UnitFailed` 不重试）、建每玩家独立 VM、以 `run_init=true, op_limit=300,000` 首跑 `"main"`，VM 返回码原样落线程 `last_exit{code, dispatched}`（名查不中＝5）；运行窗内切/恢复 `[CAiPlayer+0x29c]` 与当前 AI 槽；桥内字面量串表切到本单元、宿主表由调用点恢复。`tick_exec.rs`：`TickExecDomain.ai_drive`＋`drive_ai_threads()`／`ai_thread_timer()`，调用点两处（`run_named_full` 尾、`on_game_tick` 尾），不加 journal op。`entry.rs`：`on_thread_timer` 纯判门自此有调用方、不再漏置当前槽；`Sleep` 臂只记请求时长。`player.rs`／`mod.rs`：`ThreadRunExit`、`runs`／`last_exit`／`sleep_requested`、`script_name`、`start_ai_script(slot, Option<String>)`。

- **显式 Pending（不凭伪码落码）**：`Run` 对任何返回码都不重排、不收尾、不释放槽（`ReturnCodeDisposition::EvidencePending`，G1）；`0xd01bf` 排程与 Sleep／超限重启（G2/G3/G7，续跑体 `FUN_6f7f1970` 未承载）；`code≠0` 线程按码执行（`FUN_6f7e2fa0` 仅伪码，G6）只登记 `CodeRunPending`；VM 挂起返 3——产品 VM 越过 `Sleep` 继续执行（已知偏差）。`run_init=true` 只有在档伪码级依据（G8）。R79 的 `on_vm_return`／`ThreadRunStep`／`waiting`／`sleep_remaining` 保留标「静态读法、未接线」。

- **R79 旧账更正**：`AiWorldState::start_ai_script` 原给首个 AI 玩家分发 VM 代号 0，与「`+0x24c` 0＝未创建」及在档 `StartScript` 伪码 `[+0x24c] != 0 → FUN_6f89dc10(0)` 门相抵；改自 1 起。

- **不实注释改正**：`entry.rs`「由 tick_exec 的 `0xd01bf` 定时事件驱动」、`ai_natives/mod.rs`「与引擎 `GetAiPlayer` 的生效面一致」、`world_runtime/ai/{mod,player}.rs` 与 `world_runtime.rs` 的「`Sleep`/`0xd01bf` 定时重排」——均按实际接线改实。

- **观测（不入锚）**：真档 `{common.j, common.ai, human.ai}`（E-0130 生效表对账）单元可编译（23968 字／1478 符号），`main` 首跑派发满 300,000 条以返回码 2 停并派生 4 个 code 线程——与「产品 VM 不挂起、越过 `Sleep` 空转至预算耗尽」一致。

- **测试**：新增 `battle_ai_drive_e0330` **11/11**（首跑落返回码与上下文恢复／首跑后置到宿主 run 返回后／`StartCampaignAI` 同路／`<init>` 先行／名查不中＝5／超限返 2 且派发＝300,000 不重启／`Sleep` 只记录不置等待态／A12 暂停门正负阻断·归零放行·空槽／`StartThread` 满 6 槽丢弃且 code 线程 Pending 不重复注记／供给面缺席迟到补跑／单元失败不重试）＋`battle_ai_drive_corpus_e0330` **3/3**（A12 锚与「`Run` 体零向量」前提机械钉、双摘要 LF SHA-256、E-0130 生效表对账＝库常量、真档首跑结构不变量）。定向：`battle_ai_e0330` 56/56、`melee_e0278` 11/11、`melee_closure_audit_e0269` 1/1、`native_coverage_audit_e0211` 14/14、`evidence_index_format` 5/5。

- **正式数（隔离树，他窗在途改 `crates/`）**：基准 `1c8edd83`＋本窗文件，独立 `target/`，`testdata` Junction；日志 `.local/battle-ai-drive-20261203/iso_{test,nff,build}.log`。`cargo test --workspace --no-fail-fast` EXIT=101——**359 块 3810 过／1 败／0 忽略**，唯一红＝既有 WARP `menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand`（未裁决，照实留；相对 GREEN-W 基线 `991deb55` 357 块 3796/1 恰 +2 块 +14 例＝本窗两套件，库内单测 886/0）；`./war3rs.ps1 test` 首跑 EXIT=139——`menu_band_order_e0274`（并行起 wgpu 设备，不依赖 `script_runtime`／`world_runtime::ai`）在 10/11 已过时 `STATUS_ACCESS_VIOLATION`，同批 exe 在 no-fail-fast 与复跑（EXIT=101，198 块 2575 过／1 败，首红＝WARP，与基线同形）中均 11/11，未复现，如实登记；`./war3rs.ps1 build` EXIT=0。主目录参考数：`--lib` 887 测 886 过／1 败＝他窗在途 `menuflow::lan::subscreen` 未入库单测；`cargo check --workspace --all-targets` 余 2 错均在他窗在途 `menu_lan_subscreen_e0331.rs`；本窗文件面零错零警、本窗行 rustfmt 零 diff。

- **新登/沿留未决（不投 job，地址＋所需输入/输出在任务记录）**：G1 `Run` 返回码分叉向量／G2 `ScheduleTimer@0x6f892360` 体／G3 `0x6f8a1ac0` 投递目标／G4 `[0x6fbf1854]` 写方／G5 `StartThread` 首跑时点与满槽副作用／G6 `FUN_6f7e2fa0` 五参／G7 VM 挂起返 3 与续跑体／G8 `run_init` 形参／G9 `EvalHeroSkill@0x6f892030`／G10 空上下文 native 行为／G11 e0330.md Q2.3 勘误候选／G12 宿主单元供给面未装（入口面属主按 E-0130 生效序供给后生产路径才有 AI 首跑）。

## R83（2026-12-03→12-04 RNG-EV 纯取证窗：E-0328 U-M18 终裁——`GetRandomInt／GetRandomReal／SetRandomSeed` 真实随机核＝`0x6f964e48` 随机表的**字节偏移**读法；落 E-0253 增补二（闭 E-0328 U-M18／U-M10、E-0253 §12 未决⑥⑦、E-0269 未决⑤），零码零 job、零新 E-ID）

- **范围与纪律**：纯取证窗（零 `crates/` 行为码、零 REA job、零新 E-ID、零 War3.exe 启动/attach），开工基 `dbf39e2f`（落档前同步至 `7b0fc312`）；轮号＝**R83**（R81＝ITEM2-EV 在途、R82＝AI-DRIVE-W 已落）。任务记录 `.zcode/plans/battle-rng-ev-20261203.md`。两通道：零桥 capstone 静态（`evidence/parsers/probe_e0328_um18_rng_static.py` **217/217**）＋`uc_emu32` 真字节执行（`probe_e0328_um18_rng_emu.py` **33/33**，前置 selftest 10/10），摘要各双跑同哈希。
- **Q1 入口**：三 native 都取进程级全局单例 `[0x6fbc5fb0]`（CIpse 会话管理器对象首 8 字节，**非每 VM 一份**；ctor `0x6f103d60` 以 `0x69707365` 初始化）→ `0x6f199400` 单步。`SetRandomSeed@0x6f1f64b0`＝`init(JASS 流, seed)`→步进一次（首抽值另用，不进 `GetRandom*` 序列）→尾跳 `0x6f675fe0(首抽值)` 补 45 条引擎 TLS 流（流 i＝`[[tls(13)+0x10]+0xc]+4+8i`）。
- **Q2 核定谳**：四处表读是 `[reg+0x6f964e48]` 字节位移寻址（无 `*4` 比例，可非对齐——unicorn 读钩子实证）；回绕后计数器＝字节偏移（模 188/212/236/244 B＝47/53/59/61 词）；`mixed=rol1(t[o24])^rol2(t[o16])^rol3(t[o8])^t[o0]`，`new=old+mixed`。**＝产品 `StormRng`／`SpriteRng` 的读法；产品 `JassRng`（E-0253 §7 元素下标读法）对五种子 32 步向量零相同**（rustc `#[path]` 只读直编产品文件对拍）。表＝64 词（核可达 61 词）；E-0269「1088 B＝272 dword」＝随机表 64＋浮点坡道 80＋CRC-32 128 词拼接。错读步＝把 Ghidra `&DAT_6f964e48 + u`（字节偏移）读成 dword 元素下标，再由「≥244 项」推出表长。
- **Q3 初始化**：`0x6f1ae7e0`：`init(seed)={seed, (seed%61)<<2 | (seed%59)<<10 | (seed%53)<<18 | (seed%47)<<26}`（6029 种子真字节全等）；45 流：流 k＝init(L_{k+1}.值)，L₁=init(s)；引擎开局经存根 `0x6f632270` 在 `0x6f280690`（地图旗 0x8000：置位用定值 `'war3'`，否则开局累加器）与 `0x6f280340`（种子取局部 `[ebp-0x1c8]`）重置。
- **Q4 包装**：`GetRandomInt(a,b)`＝`a==b→a`（不步进），否则 `a + ((u64)r × ((|a−b|+1) mod 2³²) >> 32)`，**基址恒为首参**（`GetRandomInt(10,1)`∈[10,19]，非「双序含端点」）；`GetRandomReal(a,b)`：`|*a−*b| < 2.0e-7f`（非 1.6e-7）→返 *a 不步进，否则 `*a + span × soft_add(1|r&0x7fffff, [0x6fbb81d0])`，槽运行期＝**−1.0f**（CRT 初始化器 `0x6f001d80`；文件镜像为零）⇒ 值域 `[*a, *a+span)`；**产品 `soft_add(frac, 0.0)` 为第二处偏差**。引擎软浮点三原语为截断式（对 IEEE 就近舍入不符 2249/2284/10102／20000）；产品 `world_runtime::softfloat` 对 2000 行真字节向量不符 0，可复用。
- **产出**：`docs/evidence/e0253.md` 增补二（归属理由＝错读源头在本档 §7；`e0328.md`／`e0269.md`／`e0309.md` 原文不改）：定谳、五段逐句清单、五种子 32 步向量、包装端点向量、勘误候选 14 行、「换核写码窗」候选池 7 条、新登未决 U-R1..U-R6；摘要 `evidence/summaries/e0328-um18-rng-{static,emu}.txt`＋`e0328-um18-softfloat-vectors.txt`（sha256 见增补二·2）；`docs/EVIDENCE.md` 仅动 E-0253 行。
- **验证**：`evidence_index_format` **5/5**（首链 LNK1104，重试一轮即过；跑在 `7b0fc312` 的 `crates/` 上，盘面 `docs/EVIDENCE.md` 含本行）；产品只读实跑：`jass_rng.rs` 四状态各 8 步＝M1 转录、`softfloat.rs` 2000/2000；运行期/真机验证为零（本机 War3.exe 口径未动）。
- **新登未决**：`U-R1` 开局累加器数据块来源／`U-R2` 地图旗 0x8000 的名／`U-R3` `0x6f30d9c0` 状态指纹的调用方／`U-R4` 其余 34 处 `rng_init` 调用站的种子来源／`U-R5` JASS 流间接取用未穷尽（直取站 11 处）／`U-R6` 运行期验证为零。闭合（经回指）：E-0328 `U-M18`／`U-M10`、E-0253 §12 未决⑥⑦、E-0269 未决⑤、E-0309 U-I18 关系（两发生器不同）。**换核写码窗待开**（候选池见增补二·8；换核牵连全库回归——JASS enum 抽样、`battle_misc_ui_flow_e0328` 的 U-M18 偏差钉须改正向）。

## R84（2026-12-04，REMAIN7-EV 纯取证窗：其余 7 名 TableUnsupported 契约闭合＋Q4 地址冲突终裁）

- **范围与纪律**：纯取证窗（零 `crates/` 行为码、零 REA job、零新 E-ID、零 War3.exe 启动/attach），开工基 `dbbf6c89`；轮号＝**R84**（接 R83 RNG-EV）。任务记录 `.zcode/plans/battle-remain7-ev-20261204.md`。两通道：零桥 capstone 静态（`evidence/parsers/probe_e0328_e0314_remain7_static.py` **175/175**）＋`uc_emu32` 真字节执行（`probe_e0328_e0314_remain7_emu.py` **73/73**，前置 selftest 10/10），摘要各双跑同哈希。
- **Q1 事件读取三名（E-0328 U-M11 闭合，契约 M6）**：
  - `GetAttacker@0x6f1e16b0`（注册站 `0x6f1eaacc`）／`GetRescuer@0x6f1e4630`（`0x6f1eaae0`）：先判槽 4（`0x6f1e5db0`→`0x6f1cf390`）非空门；再读槽 6（`0x6f1e5d90`）`+0x80200`：攻击者匹 `0x80212`（玩家级 `PLAYER_UNIT_ATTACKED`）／`0x8023e`（`+0x2c`，单位级 `UNIT_ATTACKED`），救援者匹 `0x80213`／`0x8023f`（`+0x2c`）；取槽 5（`0x6f1e5d70`→`0x6f1d0a10`，原版不判槽 5 空）调玩家体 `0x6f248390([+0x38/+0x3c])` 或单位体 `0x6f668640([+0x2c/+0x30])`→`((a&b)==-1)` 哨兵判空→`0x6f044150`→`0x6f037350`→`[agl+0x20]==0` 存活门→`0x6f2651d0(unit,0)`；空上下文、事件码不匹、哨兵或失效/死亡 `+agl` 均返 `0`。四座发射站确认（`0x6f65dbb0/0x6f65ed20` 经 `0x6f67b560` 写 `[+0x2c/+0x30]`；`0x6f242980/0x6f2439c0` 经 `0x6f24d000` 写 `[+0x38/+0x3c]`）。
  - `GetConstructedStructure@0x6f1e1d90`（`0x6f1eab58`）：**无槽 4 门**；槽 6 `+0x80200 ∈ {0x8021c, 0x80241}`（`+0x25`）→尾跳 `GetTriggerUnit@0x6f1e5e10`（读槽 0 栈顶，无二次 `+agl` 存活门）；空上下文或不匹返 `0`。
  - 与 E-0269 补记七/八对照：`GetDyingUnit`/`GetConstructingStructure`/`GetCancelledStructure` 均尾跳 `0x6f1e5e10`（非 `0x6f1e4e5f`，列勘误候选）；`GetKillingUnit@0x6f1e2dc0` 共用读体但判槽 5 空而非槽 4 空。
- **Q2 枚举包装两名（E-0328 U-M9 闭合，契约 M7）**：
  - `ForceEnumAllies@0x6f1e0d10`（`0x6f1eb56c`）／`ForceEnumEnemies@0x6f1e0d50`（`0x6f1eb580`）：分别经 `0x6f1cf750`／`0x6f1d03d0` 解析 `whichForce`/`whichPlayer`（**任一为空/无效即早退，不清空原组、不调滤镜**）；`0x6f1cec10` 解析可选 `filter`；调 `0x6f210c20`（mode=1）／`0x6f210cb0`（mode=2）。
  - 内部链：`0x6f210c20/cb0` 检 `'+ply'`、以引用计数暂存 `[force+0x3c]=whichPlayer`→调 `0x6f211290(force, filter, -1, mode)`→释放并清零 `[force+0x3c]=0`。
  - `0x6f211290` 实证要点：清 `[force+0x24]` 位掩码与 `[force+0x40]` 计数；严格升序扫槽 `0..11`（永不含 12..15 中立槽），跳过空指针与 `[cand+0x270]==0`（`EMPTY`，`LEFT=2` 照常参与）；**先压 ctx 槽 8（`GetFilterPlayer`）调 `filter->vt[+0x78]()` 再弹槽 8，之后才判联盟**（非盟友槽也触发滤镜回调）；联盟方向为 **`0x6f1c4fe0(cand_slot, ref_slot)`＝`IsPlayerAlly(cand, whichPlayer)`**（候选者对参考玩家的 `ALLIANCE_PASSIVE` 位，单向结盟时不对称）；mode 1 需真、mode 2 需假；`whichPlayer` 可为 12..15 中立槽。15 组真字节向量全过。
- **Q3 水面两名（E-0314 增补一，契约 T6）**：
  - 写目标均为地形单例 `[0x6fbee158]`（`CTerrain*`，`size=0x22f0`，`ctor=0x6f70be00`）。
  - `SetWaterBaseColor(r,g,b,a)@0x6f1f7d60`（`0x6f1ef16c`）→`0x6f76f890`→`0x6f73d9d0`：各通道**不做 `[0,255]` 钳位**，直接 `& 0xFF`（`movzx reg, al`）打包为 `((a&0xFF)<<24)|((r&0xFF)<<16)|((g&0xFF)<<8)|(b&0xFF)`（`0xAARRGGBB`，小端 `[B,G,R,A]`）写 `[CTerrain+0x324]`；ctor 默认值 `[0x6fb6a508]=0xFFFFFFFF`；下游读方见 E-0300（`FUN_6f72f6e0@0x6f72f71b`、`FUN_6f7425e0@0x6f74267e`）。两通道负结论证为全盘唯一运行期写站。
  - `SetWaterDeforms(val)@0x6f1f7da0`（`0x6f1ef180`）→`0x6f76f8a0`：原样写 32 位 `val`（不做 `!=0→1` 归一化）至 `[CTerrain+0x73c]`；ctor 默认值 `0`；下游门控确认：`FUN_6f72f790@0x6f72f7cb`（`cmp [edi+0x73c], 0; je skip`）控制是否把 `CTerrainDeformation` 高度（`0x6f725ca0(0)`→`0x6f727660`）叠加到水体顶点 Z（点名闭合 E-0300 增补十二的 `[ctx+0x73c]` 语义）。两通道负结论证 `0x6f76c650` 为 0 调用/0 指针引用的孤立死函数，本链为唯一可达运行期写站。
- **Q4 地址冲突终裁**：`crates/war3/src/jass/native_table.rs` 四址全对（`StringHash=0x6f1f8470`、`S2I=0x6f1f33c0`、`ForceEnumAllies=0x6f1e0d10`、`ForceEnumEnemies=0x6f1e0d50`），经主注册块 `0x6f1e9a50`、函数序言 `0xcc+55 8b ec`、IAT（`Storm.dll!#590`／`MSVCR120.dll!atoi`）与 `uc_emu32` 真字节 12/12 确证；`e0328.md` 叙述四址（`0x6f1f8450`/`0x6f1f3390`/`0x6f1e0f40`/`0x6f1e0fc0`）实为函数体中段或未注册助手，列勘误候选（归并入 U-M17）；本窗不改 `native_table.rs`。
- **产出**：`docs/evidence/e0328.md` 增补二（U-M9/U-M11 闭合、契约 M6–M7、Q4 勘误表）＋`docs/evidence/e0314.md` 增补一（契约 T6）；探针 `evidence/parsers/probe_e0328_e0314_remain7_{static,emu}.py`；摘要 `evidence/summaries/e0328-e0314-remain7-{static,emu}.txt`；`docs/EVIDENCE.md` 仅动 E-0314/E-0328 两行；`docs/TRACKS.md` 仅动 TR-BATTLE 对应句。
- **验证**：静态探针 175/175＋真字节探针 73/73 各双跑同哈希；`cargo test --workspace --test evidence_index_format` **5/5 PASS**（零行为代码故按聚焦口径不跑全量）；运行期/真机验证为零。**写码窗待开**：消费契约 M6–M7（`e0328.md` 增补二）与 T6（`e0314.md` 增补一），与物品族 I20–I24 合计将全表 `TableUnsupported` 归零，并按 `e0328.md` 消费注记一退役 `jass_tick_exec_e0211_e0231` 两处样板。

## R85（2026-12-04 RNG-SWAP-W 纯消费写码窗：E-0253 增补二·8 候选池 1–6 落码——产品 `JassRng` 换单源随机表核（`0x6f1ae7e0` 初始化＋`0x6f199400` 字节偏移读法）、JASS 流初态 `init(0x69707365)`、`GetRandomInt／GetRandomReal／SetRandomSeed` 三臂与自指钉对真字节；45 流与开局补料〔第 7 条〕后置，零新 E-ID、零 REA job）

- **范围与纪律**：纯消费写码窗（零 REA job、零新 E-ID、零 `War3.exe` 启动/attach），开工基 `4c0cc79f`（提交前同步至 `dbbf6c89`，其间两笔均纯文档、不触本窗文件）。轮号＝**R85**（R84＝REMAIN7-EV 盘面在途认领、未入库）。任务记录 `.zcode/plans/battle-rng-swap-20261204.md`。先红后绿：重钉后的测试先对旧核跑出值级红（隔离树日志 `red-run.log`）——`battle_misc_ui_flow_e0328_bridge::math_and_string_bridge`（`SetRandomSeed(12345)` 调后值 旧 `0x3039`／真 `0xa04d0406`）、`jass_enum_rng_e0269::rng_step_sequence_bits`（自指状态第 2 步值旧 `0x45b82243`／真 `0x1d8c5687`）、`get_random_int_bridge`（第 2 抽旧 3／真 2）、`get_random_real_bridge`（位型旧 `0x40c6e5ef`／真 `0x4086e5ef`）——换核后全绿。
- **落码面**：`script_runtime/jass_rng.rs` 重写为单一实现——`RNG_TABLE`（64 词；全 256 B sha256 `ab809fa1…129f`）、`TableRng::{from_seed,from_state,next_u32}`（`step_back`＋`table_read` 字节偏移读、可非对齐）、`JassRng::{from_seed,after_set_random_seed,default}`（`Default`＝`init(0x69707365)`，常量 `JASS_STREAM_BOOT_SEED`）；`tick_exec.rs` 缺省态一行（`JassRng::new(0,0)`→`JassRng::default()`）＋`GetRandomInt` 臂（公式不变、span 回绕安全）＋`GetRandomReal` 臂（`soft_add(frac,−1.0)`、门 `2.0e-7`，算术保持 `world_runtime::softfloat`）；`world_runtime::misc_ui_flow::math_str::set_random_seed` 改返调后 JASS 流状态（`init(seed)` 步进一次，首抽另用），桥臂 `script_runtime/misc_ui_flow_natives/math_str.rs` 体不变只改注记。单源化：`render::particle2::StormRng`（`RNG_TABLE_E0322`→`RNG_TABLE[..61]` 常量视图，`new`／`next_u32` 委托）与 `glue::seqreq::SpriteRng`（删本地表字面量，`core: TableRng`）只改引用、公开形状与逻辑不变（`init` 对全部 2³² 种子与旧魔数式穷举对拍不符 0）。
- **文件面外牵连（U-S1，待裁决）**：①`script_runtime/unit_attrs_natives/q5_q6.rs` `PlaceRandomUnit` 阈值折回 `soft_sub(out,total)` 撤除——E-0318 消费注记二 V6 的折回依赖被作废的 `[low+span,low+2·span)` 值域，换核后阈值恒负、多项池恒中首项；现取 `GetRandomReal(0,总权)` 原值 ∈ `[0,总权)`。②`tests/battle_misc_ui_flow_e0328_bridge.rs` 的 `SetRandomSeed(12345)` 调后钉改正向。
- **测试**：新增 `jass_rng_core_e0253` **15/15**（预期值运行期解析 `e0328-um18-rng-emu.txt`／`e0328-um18-softfloat-vectors.txt`，摘要 sha256 锚；表两 sha256、init 五钉〔四取用方〕、五种子 32 步〔四取用方〕、自指 8 步、E3 三非对齐态、E4 批量与长程、E5 十八行逐值、E6 五行 80 位型与退化门、E7 五种子、JASS 流缺省态、软浮点 2000 行、`PlaceRandomUnit` 牵连）；`jass_rng` 模块单测 2。定向：`jass_enum_rng_e0269` 19/19、`battle_misc_ui_flow_e0328` 30/30、`_bridge` 11/11、`menu_particles_e0326` 8/8、`menu_all_screens_seq_e0306` 5/5、`menu_corner_seq_e0306` 7/7、`battle_unit_attrs_e0318` 7/7、`jass_compiler_e0211` 36/36（9 套 138/0）。
- **正式数（隔离树）**：基准 `dbbf6c89`＋本窗文件，独立 `target/`，`testdata` Junction；日志 `.local/rng-swap-20261204/`。`cargo test --workspace --lib` **888 过／0 败**；`cargo check --workspace --all-targets` 0 错（本窗文件面零新增警；`tick_exec.rs:4630` 一条 HEAD 既有）；`--no-run` 第 8 轮收敛；`./war3rs.ps1 test` EXIT=101——199 块 2592 过／1 败／0 忽略，首红＝既有 WARP `menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand`（未裁决，照实留；fail-fast 止于该套件，相对 AI-DRIVE-W 基线 `1c8edd83` 的 198 块 2575/1 恰 +1 块 +17 例＝本窗新套件 15＋模块单测 2）；`cargo test --workspace --no-fail-fast` EXIT=101——**360 块 3827 过／1 败／0 忽略**，唯一红＝同一 WARP（相对 AI-DRIVE-W 基线 359 块 3810/1 恰 +1 块 +17 例，零新红）；`./war3rs.ps1 build` EXIT=0（`Finished release` 1m 31s）。rustfmt：11 件单文件 `--check` 10 件零 diff，`tick_exec.rs` 两处（L2236／L2389）HEAD 既有、未触。
- **新登/沿留未决（不投 job）**：U-S1 文件面外两处待裁决；U-S2 JASS 流原版＝进程级单例 `[0x6fbc5fb0]`、产品按 `TickExecCore` 实例各一份；U-S3 开局补料（`0x6f280690`／`0x6f280340`）后置——U-R1 未证；U-S4 JASS 流其余直取站（称谓池 `0x6f26c8a0`、地形形变 `0x6f770cb2`、`CItemPool::PlaceRandomItem 0x6f222875`、`0x6f1cc1b0`／`0x6f57d920`）与引擎 45 流未承载；U-S5 `PlaceRandomUnit` 总权极小时是否仍步进。沿留 U-R1..U-R6。

## R86（2026-12-04 AIDRIVE-EV 纯取证窗：E-0330 增补二——AI 线程驱动路径证据空洞 G1–G11＋G10 全闭＋驱动路径续接契约；静 39/39＋`uc_emu32` 79/79 双跑同哈希，零码零 job、零新 E-ID）

- **范围与纪律**：纯取证窗（零 `crates/` 行为码、零 REA job、零新 E-ID、零 `War3.exe` 启动/attach），闭合 AI-DRIVE-W（R82，`cd3edf96`）登记的证据空洞 G1–G11（余量含 G10）并交付「驱动路径续接契约」。开工同步至 `4316521e`；轮号＝**R86**（接 R85 RNG-SWAP-W）。任务记录 `.zcode/plans/battle-ai-drive-ev-20261204.md`。两通道：零桥 Capstone 反汇编＋全节扫描（`evidence/parsers/probe_e0330_drive_static.py` **39/39**）＋`uc_emu32` 真字节执行台（`evidence/parsers/probe_e0330_drive_emu.py` **79/79**，前置 `--selftest` 10/10），两份摘要 `evidence/summaries/e0330-drive-{static,emu}.txt` 双跑同哈希（`352ddef0…`／`2d06d0c0…`）。
- **G1–G11＋G10 闭合要点**（全经真字节对拍）：
  - **G1 (`CAiThread::Run@0x6f890960..0x6f890a70`)**：保存/切换/复原 `[0x6fbf1854]` 与 `[CAiPlayer+0x29c]`；`code==0`→`FUN_6f7e2f60("main",0,1,1,300000)`、`code!=0`→`FUN_6f7e2fa0(code,0,0,300000,0,0)`；`eax==2`→`ScheduleTimer(&1.0f@0x6fbb81d8)`、`eax==3`→`ScheduleTimer(&local([thread+0x28]))`、其余码（`1/4/5/7`）均不重排；两通道负证 **`Run` 永不销毁线程、永不清 `[CAiPlayer+0x254+slot*0xc]`**（`D01–D10`, `S1.1–S1.7`）。
  - **G2 (`ScheduleTimer@0x6f892360` → `CAgentTimer` → Timer Family 1 → `OnTimer@0x6f8924a0`)**：挂 `[CAiThread+0x44]`（`CAgentTimer` `0x6f952aa0`，`vt+8=0x6f0430d0`/`vt+0xc=0x6f043b70`）至 **E-0231 定时器族 1（`[[0x6fbb82bc]+0x40]`）**，事件 `0xd01bf`、one-shot；重排取消旧节点（`|=0x10000`）；`dur<=0` 钳至 **`0x38d1b717 (0.0001f)`**；`dur>120.0f` 分段并按软浮点 `fmod@0x6f053df0` 求余（`250.5f mod 120.0f = 0x4128000c ≈ 10.5000114f`）；最终段 `OnExpire` 直调 `target->vt+0xc = CAiThread::OnTimer@0x6f8924a0`（先检世界活跃门 `[0x6fbe4238] && [+0x3e0]!=0` 与 `0xd01bf`，再检暂停门 `[+0x1d8]!=0`→重排 `1.0s`，否则 `Run`；`T01–T07`）。
  - **G3 (`0x6f8a1ac0 → 0x6f8953d0`)**：仅排空 `[CAiPlayer+0x2dc]` 延迟单位单链表，零触碰 `CAiThread/OnTimer/Run/+0x254`；`CAiPlayer` 自身 `0xd01bf` 挂 `[+0x6c]`（`0.001f`），与每线程 `[+0x44]` 完全解耦（`Q01–Q03`）。
  - **G4／G11 (`[0x6fbf1854]` 写方全扫＋Q2.3 勘误终裁)**：全 `.text` 123 处＝仅 6 写站（`0x6f88c180` RAII ctor 0 调内联、`0x6f88c4c0` RAII dtor 仅 2 处 SEH 展开、`Run` 2 站、`EvalHeroSkill` 2 站）＋117 读＋0 取址；全非 `.text` 0 指针。终裁 `e0330.md` Q2.3 关于 `Run` 保存/切换 `[0x6fbf1854]` **在真字节下为真**（在档 Ghidra 伪码系死存储优化省略）；勘误候选＝Q2.3 写 `EvalHeroSkill` 建「临时线程」，实为建/销**临时子 JASS VM**（`0x6f7e2f40/0x6f7e3900`，不建 `CAiThread`）。
  - **G5 (`StartThread@0x6f89dc10`＋`Init@0x6f891030`)**：满 6 槽直接 `ret 4` 零副作用；空槽派生 `0x28a8B` 子 `JassInstance`（`0x6f7eccb0`，共享父代码/全局/`<init>`，独立 `pc`/帧栈）→`Init` **同步直调 `Run`**（`.text` 唯二 `Run` 调用站＝`Init@0x6f8910a8` 与 `OnTimer@0x6f8924f9`），支持栈式嵌套重入（`S01–S04`）。
  - **G6 (`FUN_6f7e2fa0` → `FUN_6f7f2b40`)**：五参＝`p1=args(16B 步长 type==0 止)`、`p2=out_ret`、`p3=op_limit`、`p4=未用`、`p5=force_fresh`；永不跑 `<init>`；`[inst+0x20]!=0 && p5==0` 续跑（用 `p3`）；`ret∈{2,3,4}` 保 `pc`/双帧，其余复原旧 `pc` 并弹双帧（`F01–F05`）。
  - **G7 (`Sleep`＋解释器 `0x15`＋`FUN_6f7f1970`)**：严格写入序＝先 `0x6f7e3b90(&0.0f,0)` 写 TLS5 栈顶 `inst(+0x34=1,+0x38=0,+0x40=0.0f)`，后 `FloatStat::Set@0x6f2298f0` 写 `[thread+0x28]=dur`；解释器入口清 `+0x34/+0x38/+0x3c`、取指先推 `pc+=8`、`0x15` 后 `+0x34→3`/`+0x3c→4`、op 耗尽→`2` 均保下一条 `pc`；`FUN_6f7f1970` 硬编码 `300,000` 从 `[inst+0x20]` 续跑（`P01–P06`）。
  - **G8 (`FUN_6f7e2f60`＋`FUN_6f7f2940`)**：`p3!=0 && [inst+0x20]!=0` 续跑优先走 `FUN_6f7f1970`（跳 `<init>`、硬编码 300,000）；否则 `p2=run_init` 控制跑全部 `[+0x2880]` `<init>`（各 300,000），名查不中返 `5` 且零 `<init>`（`R01–R05`）。
  - **G9 (`EvalHeroSkill@0x6f89db40→0x6f892030`)**：唯一上游 `0x6f88e230@0x6f88e297`；`threads[0]` 或 `[+0x40]` 空返 `0`；严格序＝切 `[0x6fbf1854]=threads[0]`→`SetCurrentHero(hero)`→派生临时 VM→`FUN_6f7e2fa0(&ret,300000)`→销临时 VM→`SetCurrentHero(0)`→复原→返 `ret`（`H01–H04`）。
  - **G10 (124 名空上下文 `[0x6fbf1854]==0`)**：15 无关／20 空守卫 void no-op／7 空守卫返 **`0`**（含 `TownWithMine==0`，非 `-1`）／82 无守卫直解引用崩（抽 8 名零页未映射实跑全陷阱）；**零一例回退槽 0**（`N01–N35`，`SHA1=1c4bb71c…`）。
- **产出与勘误候选**：`docs/evidence/e0330.md` 增补二（含对 R79/R82 的勘误候选 E1–E8 与「驱动路径续接契约」3.1–3.7）；探针 `evidence/parsers/probe_e0330_drive_{static,emu}.py`＋摘要 `evidence/summaries/e0330-drive-{static,emu}.txt`；`docs/EVIDENCE.md` 仅改 E-0330 行；`docs/TRACKS.md` 仅改 TR-BATTLE 己句。
- **验证与沿留**：静 39/39＋真 79/79 双跑同哈希；`cargo test --workspace --test evidence_index_format` 5/5（聚焦口径，零行为码不跑全量）；运行期零执行。沿留＝G12 生产入口供给面装配（归 `world_entry` 属主）、待桥项（12 体 Ghidra raw 归档，不阻塞写码窗）、原增补一沿留 1–6。**下一刀＝驱动路径续接写码窗**（消费 `e0330.md` 增补二续接契约 3.1–3.7＋修正 E1–E8）。


## R87（2026-12-03→12-04 STOPMAP-W 只测窗：melee 停点机械盘点——沿 B8 正式入口把一局 melee 的每个停点收成表〔七源 journal＋非 journal 四源＋AI 状态采样＋语料闭包；读数基线 `ec92a2b0`〕，零 `crates/war3/src/` 改动、零新 E-ID、零 REA job、零 War3.exe 启动）

- **范围与纪律**：只测窗（零 `crates/war3/src/` 改动、不碰 `melee_parity_*` 既有断言、零 REA job、零新 E-ID、零 War3.exe 启动/attach），开工基 `991deb55`，窗口内主目录两次前进后读数基线取 `ec92a2b0`；轮号＝**R87**（R84＝REMAIN7-EV、R86＝AIDRIVE-EV 盘面在途）。任务记录 `.zcode/plans/melee-stopmap-20261203.md`（停点表由生成器产物机械嵌入）。
- **文件面**：新 `crates/war3/tests/melee_stopmap_e0269.rs`＋`crates/war3/tests/stopmap/`（11 模块：入口复刻 36 锚对 B8 源／编号规则体对产品枚举逐变体穷尽＝编译期闭环锁／落盘＋回读核验／三类归类侧表／汇总表／合成条目自检／三文件调用位计数）＋`evidence/parsers/e0269-stopmap-recount.py`（独立重数第二通道）；`docs/evidence/e0269.md` 文末认领块＋消费注记（事实正文零改）。
- **证据（全消费）**：E-0269 §1/§4/§9、E-0278 面⑥、E-0330 Q1.2/Q2.3、E-0328、E-0211 增补K⑥／增补V 未决④、E-0130；桥级台账口径＝`native_coverage_audit_e0211`。
- **读数**（HEAD `ec92a2b0`，Booty Bay／Lost Temple × base／comp，200 帧与 24000 帧同）：base 0 停点行；comp 2 行同在 boot:main——`D-NOTE` Pending `AiScriptUnitSource`（`ScriptSourceUnavailable{slot:1}`，因）＋`A-UNDRIVEN` Pending `StartMeleeAI`（果；线程 `runs=0`／`ops_used=0` 至帧末）。native／命令／Unsupported／结构化拒四类 0 行。归类＝产品侧未接线 2（R82 G12：供给 trait `AiScriptUnitSource` 与消费体在库，`set_source` 全库零生产调用方）、已有证据可落码 0、证据空洞 0、待归类 0。参照：`991deb55`（R82 之前）只见 `A-UNDRIVEN`——同一入口的停点成因随接线方落地而变，盘点读数必须绑定提交。
- **实现错误登记（只登记不修；行号＝`ec92a2b0`）**：① 整数字面量赋给 `real` 未做位型转换（`compiler.rs:1013–1017`／`:1378–1399`／`:1790–1798`；E-0211 增补K⑥；读数＝journal 实数字段位型为小整数 4 键）——证据在库，可写刀；② `PlayerSlotRecord` 派生缺省 `controller=0` 与 `GetPlayerController` 文档缺省 5 不一致（`tick_exec.rs:807–815`／`:4188–4200`，写臂 `:3672–3728`；E-0211 增补V 未决④）——待裁决；③ `world_events.rs:138–149` 两行登记面文案陈旧；④ B8 入口不读 `CompileOutput.unsupported`（观察，现测 0 条）。
- **验证（提交态＝隔离树 `ec92a2b0` 干净源码）**：定向套件 4/4（入口锚／短窗四跑／24000 帧长跑四跑＋双跑 `stops.tsv` 字节全等／规则合成自检）；独立重数短窗、长跑 ALL OK；`cargo check --workspace --all-targets` 0 error；短窗停点哈希在 `dbbf6c89`／`ec92a2b0`／主目录三处逐跑相同。全量 test 未跑（单刀口径）。
- **未决**：AI 供给面接线后的下一批停点未测（证据空洞以 AIDRIVE-EV 增补为准；接上后重跑本套件即得）；单位命令／站路由／分发事件／带戳输入四族规则无实跑条目；实现错误①–④ 待属主裁决。


## R88（2026-12-04 AIG12-W 纯消费写码窗：E-0330 G12 闭合——AI 三文件编译单元供给接入 `game_client` 正式脚本启动链，普通近战电脑玩家实跑 AI `main`；零 REA job、零新 E-ID、零 War3.exe 启动）

- **范围与纪律**：纯消费写码（消费 e0330.md 增补二 §4 G12＋Q1.2、e0130 生效清单、E-0044/E-0098 覆盖序），零 REA job、零新 E-ID、零 War3.exe 启动/attach。开工基 `9eefd89b`（哨兵 clean；二进制哈希核对一致）。任务记录 `.zcode/plans/battle-ai-g12-20261204.md`。主目录他窗在途（`menuflow/{assemble,options_widgets}.rs` 半途编译红）→正式数走隔离树。
- **落码面**：`world_entry.rs` 链级 `ai_script_source`＋`set_ai_script_source`（车道在场即装入执行域；`install_script_lane` 装入/重装自动重绑，重装=旧域 AI VM/注记重置、供给面保留）；`bin/game_client/script_bootstrap.rs` `ChainScriptStore` `RefCell`→`Mutex`（Send+Sync）＋`read_with_trace` trace 读取＋生产供给器 `StoreAiUnitSource`（`ChainAiScriptUnitSource` 别名；严格 `common.j→common.ai→请求脚本名` 序、原名直查后 `scripts\` 回落、空名 `NameUnavailable`/缺文件·非UTF-8·编译失败 `Unavailable`、零硬编码回退）＋`AiUnitAudit`/`AiUnitAuditLog`＋`install_and_boot_config_with_ai`（车道装载遍过→config 前装供给器）；`bin/game_client/main.rs` 接线＋审计行 `SCRIPT-AI-SOURCE`（config 前）/`SCRIPT-AI-UNIT`/`SCRIPT-AI-DRIVE`（既有 SCRIPT-* 钉值不变）。`war3_game.rs` 核明=旧单档 war3.mpq 调试入口（无电脑玩家注入面），不装供给器不改。
- **实测读数（隔离树 HEAD `9eefd89b`＋本窗 4 文件）**：Booty Bay 电脑玩家 human/orc/elf 三种族逐个＋Lost Temple orc+human 双电脑并行，经生产链实跑 AI `main`——`ScriptSourceUnavailable=0`、线程 0 `runs=1`、`last_exit={code:2, dispatched:300000}`（op 预算耗尽=R82 已知偏差原样）＋`CodeRunPending` 子线程 4 条；三文件来源逐字节钉值 common.j=`War3Patch.mpq:166690`（sha256 `9cb04da1…`）、common.ai=`War3Patch.mpq:98429`（`29f51929…`）、`{human,orc,undead,elf}.ai`=`War3x.mpq:{22453,23228,23324,24189}`（E-0130 生效表全对齐，`war3.mpq` 被覆盖份零命中；地图档/`War3Patch` 胜者有用例直证）。失败面（运行期串/空串→`NameUnavailable`；缺名/缺 common.ai/缺 common.j/非UTF-8/语法坏→`Unavailable`）`runs=0` 无回退且不连坐同局有效玩家；生命周期三态（config 前装/重装沿用/迟装即解锁）全覆盖。附注：Booty Bay 主脚本路线选亡灵族在进 `MeleeStartingAI` 前停于既有 `SetBlightLoc` `NativeUnsupported`（E-0278 面⑦，非本窗面）；`undead.ai` 生效编译（`War3x.mpq:23324`，words=23944/symbols=1487）与首跑另经生产供给器专项用例闭合。
- **验证（聚焦口径，全量未跑）**：新套件 `game_client_ai_g12_e0330` **10/10**（首版 7 过 2 败＝用例取道问题〔undead 撞 SetBlightLoc 既有停点、`"ok"+".ai"` 撞字面量 intern 同串〕，改道后全绿，非实现缺陷）；同域回归 10 套件全绿（`game_client_script` 7、`game_client_entry` 7、`battle_ai_drive_e0330` 11、`battle_ai_drive_corpus_e0330` 3、`battle_ai_e0330` 56、`melee_stopmap_e0269` 4、`native_coverage_audit_e0211` 14、`evidence_index_format` 5、`world_entry_script_e0231` 8、`game_client_menu` 11）；`cargo check --workspace --all-targets` exit 0（唯一 warning=HEAD 既有 `melee_world_units_e0253` unused import）；rustfmt 4 文件零 diff。
- **联动**：`docs/evidence/e0330.md` 文末消费注记（G12 销案）；`docs/EVIDENCE.md` E-0330 行开发/增补列；`docs/TRACKS.md` TR-BATTLE 两处；任务记录新建。`melee_stopmap` 停点表随本刀预期改形（comp 两行 Pending 消、改 `CodeRunPending` 类）——重跑长跑并重嵌表归 STOPMAP 复测刀。**下一刀＝驱动路径续接写码窗**（消费 e0330.md 增补二 §3.1–3.7＋E1–E8；续跑/排程/返回码处置归彼窗，本窗零触碰 `drive.rs`/`tick_exec.rs`/`stream_vm.rs` 行为）。


## R89（2026-12-04 AIG12-V 复验窗：E-0330 G12 接线确认＋任务书验收缺口补跑——全量门 363 块 3869/1〔唯一红=菜单 WARP〕＋stopmap 长跑 24000 帧复现 R87 表＋双跑 4/4 字节全等；零码零 job 零新 E-ID 零 War3.exe 启动）

- **范围与纪律**：任务书派工「完成 E-0330 G12」——开工核对当前 main＝`3923ba70` **G12 已由 AIG12-W 闭合落库（R88）**，按 COLLABORATION「他窗规范代提交→核毕干净退场」不重复落码；本窗=纯验证（接线代码核对＋R88 聚焦口径留下的验收缺口：全量 test/build、`melee_stopmap` 长跑）。开工基 `3923ba70`（fetch 后与 origin 一致；哨兵 clean；War3.exe `487622df…`/Game.dll `e04d1716…` 哈希核吻合）。任务记录 `.zcode/plans/ai-g12-verify-20261204.md`。主目录他窗在途编译红（菜单/字体线探针文件）→正式数走隔离树 `.local/ai-g12-verify-20261204/iso`（`git archive 3923ba70`＋testdata Junction＋独立 target；工具链不带点套显式导出）。
- **接线确认（代码核对，零改动）**：`StoreAiUnitSource` 三文件序/原名直查＋`scripts\` 回落/零硬编码回退与 E-0330 Q1.2＋E-0130 契约逐条对上；生产调用点 `main.rs:787`（`install_and_boot_config_with_ai`）＋审计行 `SCRIPT-AI-SOURCE/UNIT/DRIVE` 在位；`world_entry.rs` 链级供给面随车道装入/重装自动重绑。**stopmap 车道未装供给面**（`tests/stopmap/{lane,run}.rs` 零 `set_ai_script_source` 命中）——G12 不传导到该套件。
- **验证（隔离树）**：`cargo check --workspace --all-targets` **EXIT=0**（119 警告行全 HEAD 既有、G12 面零新增）；三套件 `battle_ai_drive_e0330` **11/11**＋`battle_ai_drive_corpus_e0330` **3/3**（锁 `runs==1`）＋`melee_stopmap_e0269` **4/4**；`./war3rs.ps1 test` **EXIT=101**（fail-fast 202 块 2634/1，唯一红=`menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand` part#13 4331≠4446＝菜单台账第 103 轮定因读数逐项同，归菜单线）；`cargo test --workspace --no-fail-fast` **363 块 3869 passed／1 failed／0 ignored**（唯一红=同一 WARP，**零新红**）；`./war3rs.ps1 build` **EXIT=0**（release 冷 3m56s；G12 文件面零警告）。
- **stopmap 长跑（24000 帧，`STOPMAP_FRAMES=24000`，产物 `.local/ai-g12-verify-20261204/stopmap/{long,long-again}/`）**：四跑停点 **0/2/0/2 行**（base 两图 0；comp 两图 2＝`D-NOTE ScriptSourceUnavailable{slot:1}`＋`A-UNDRIVEN StartMeleeAI`，帧 -2 boot:main 采样至 frame:23999 全程 `ops_used==0`）——meta 读数（trigger=216073/216129、tick=516001、世界单位 71/121、game_ms=360000、异常 6、compile_unsupported=1002 声明式）与 R87 长跑表**逐项同**；**双跑确定性 4/4 `stops.tsv` 字节全等**（EXIT=0，250.22s）。
- **R87→R89 停点差异结论**：生产面（`game_client`）R87 两停点已消（`ScriptSourceUnavailable=0`、AI 主线程 `runs=1`、`exit={code:2, dispatched:300000}`＋每玩家 4 条 `CodeRunPending`——R88 读数本轮 corpus 复绿一致）；stopmap 面**表未改形**＝套件车道与生产入口装配面差（非 G12 回归），重嵌表归 STOPMAP 复测刀。
- **接口信息（后续窗口）**：①驱动路径续接写码窗（下一刀）——库 API `WorldEntryChain::set_ai_script_source`（`world_entry.rs:619`）、生产供给器 `ChainAiScriptUnitSource` 已在 config 前装配；真档 `main` 首跑 `exit={code:2, dispatched:300000}`＋`CodeRunPending`，返回码 2 处置/`0xd01bf` 排程/Sleep 续跑待彼窗消费 e0330.md 增补二 §3.1–3.7＋E1–E8。②STOPMAP 复测刀——`AiScriptUnitSource` trait 在库可测试侧实现；生产 `StoreAiUnitSource`/`ScriptStore` 在 bin 模块测试不可引，复测刀须自带约 30 行供给器实现（三文件读取＋`compile_unit`，FUN_6f1f0910 同回落序）或提议上提入库（彼窗裁决）；装上后预期表形＝comp 两行消、改 `CodeRunPending` 类。
- **未决沿留**：WARP part#13 重钉与跨适配器口径（菜单线，第 103 轮未决①②）；Booty Bay 亡灵族 `SetBlightLoc`（E-0278 面⑦）；整数字面量→real（登记①）与 `GetPlayerController` 缺省（登记②）等 STOPMAP 既有登记项不变。**下一刀不变＝驱动路径续接写码窗**。

## R90（2026-12-04 AIDRIVE-CONT-W 纯消费写码窗：E-0330 增补二 §3.1–3.7 消费——AI 线程首跑 → Sleep 挂起 → GameTick 定时唤醒 → 从保存位置续跑全链；零 REA job／零新 E-ID／零 War3.exe 启动）

- **范围与纪律**：任务书派工「消费 E-0330 增补二，完成 AI 线程从首跑到 Sleep 挂起、GameTick 唤醒、续跑链路」。开工基 `3923ba70`（G12 已合入＝R88），执行期 HEAD 前进至 `4cd45434`（R89 AIG12-V 已占 R89），故本窗顺延 **R90**。开写前任务记录 `.zcode/plans/battle-ai-drive-cont-20261204.md` 已写 C1–C12 证据契约＋7 项代码边界＋U-AIC1–U-AIC4 未决登记。主目录他窗在途红（`menuflow/lan.rs` 加 3 字段、`runtime.rs` 未跟上，菜单线 `E0063`）→正式验证数走隔离树 `.local/verifytree`（`git archive 4cd45434`＋本窗 19 文件＋独立 target＋testdata Junction），不建 worktree。
- **落码（19 文件，7 面）**：①`jass/stream.rs` 加 `EXIT_SUSPEND=3`/`EXIT_SYNC_WAIT=4`；②`stream_vm.rs` 加 `VmResumeState{pc,slots,frames}`＋`resume`/`take_state`、`0x15` 臂后消费挂起旗→3、同步等待→4、预算耗尽→2（三者均留一条指令的 pc 与双帧）＋子线程让步点；③`tick_exec.rs` 加 `ai_suspend/ai_sync_wait` 桥接＋`on_game_tick` 尾步进线程定时＋`FireTarget::AiThread` 分派；④新 `world_runtime/ai/timer.rs`（`0xd01bf` 族 1 一次性、旧单作废 `|=0x10000`、`<=0` 钳 `0x38d1b717`、`>120` 分块＋`soft_sub` 余量、世界活跃门＋暂停门 `!=0` 重排 1s）；⑤`drive.rs` 全链 `run_thread`（返回码 2→1.0s／3→`[thread+0x28]`／其余Idle）＋`eval_hero_skill` 临时子 VM 严格序；⑥`ai_natives/{entry,mod,nullctx}.rs` `Sleep` 两步写序＋G10 124 名四类集中分类（**零回退槽 0**）＋`real_arg` 整数字面量按槽型归一（真档 `Sleep(2)` 标 REAL 但 value=2→3e-45 次正规的实证修复）；⑦`player.rs` `AiThread` 加 `vm/sleep_duration/resumes/init_runs/last_disposition`。
- **同域回归（隔离树，退出码 0）**：`battle_ai_drive_e0330` **20/20**（含 H01–H04 三例）、`battle_ai_e0330` **56/56**、`battle_ai_drive_corpus_e0330` **4/4**、`melee_stopmap_e0269` **11/11**、`game_client_ai_g12_e0330` **4/4**——合计 **95/95**。
- **长档 24000 帧（`AIDRIVE_FRAMES=24000`，退出码 0，`finished in 68.02s`）**：Booty Bay `fam1_now=600.000s,fam1_ticks=72000,timers={armed:1508,fires:1503}`、线程 `runs=7,resumes=6,init_runs=1,last_code=3,resume_pc=12112,suspended=true`；Lost Temple `timers={armed:3012,fires:3002}`、两槽各 `runs=7,resumes=6,init_runs=1,last_code=3,resume_pc=12166/12112`。两档（200 帧/24000 帧）停点一致：`Exit 3` 挂起循环内，续跑计数随定时递增，无卡死无 pc 丢失。
- **全量门（隔离树 HEAD 基线＋本窗改动，主目录运行）**：`cargo test --workspace --no-fail-fast` **363 块 3884 passed／3 failed**——三红＝①菜单 `menu_panel_alpha_fix_e0307::warp_*`（菜单线 R103 既有，归菜单）；②他窗 `compiler.rs` 在途「整数字面量→real 折叠」（钉注释 `70662→70658`）引起 `game_client_script` 2 例钉值未跟上（首轮另现 `jass_compiler_e0211` 3 例，他窗中途更新钉值后次轮已消）——隔离树 HEAD 基线复跑该两套件分别 **36/36** 与 **7/7** 绿，证非本窗回归，不触碰。`./war3rs.ps1 build`（release）隔离树尚未跑，主目录因他窗在途红不做基线。`evidence_index_format` 5/5、`native_coverage_audit_e0211` 14/14（R90 按 G10 更新 82 无守卫名 ArmedReject 断言后）均绿。
- **两图 200 帧读数（隔离树 `--nocapture`，退出码 0）**：Booty Bay（槽 1 human.ai）`timers={armed:16,fires:11}`、线程 `runs=2,resumes=1,init_runs=1,last_code=3,resume_pc=12112,suspended=true`；Lost Temple（槽 1 orc.ai／槽 2 human.ai）`timers={armed:33,fires:23}`、两槽各 `runs=2,resumes=1,init_runs=1,last_code=3,resume_pc=12166/12112`。**两张图实际跑到**：AI 主线程停在 `Exit 3`（Sleep 挂起）＋`suspended=true`＋`resume_pc≠0`——已进入「挂起→定时唤醒→自保存 pc 续跑」循环，R82/R88 的 `Exit 2/300000＋CodeRunPending` 死停点消除。下一处真实停点＝`0x6f7e3b90`/英雄技能面等深层行为（U-AIC3 沿留）。
- **未决沿留**：U-AIC1（`0x6f053df0` 软 fmod 体未转录，余量末位差 12 ulp）、U-AIC2（线程定时不入 world_state 存档线）、U-AIC3（EvalHeroSkill 上游英雄回调调用点沿留）、U-AIC4（`0xd01c2` 扫描定时解耦）；WARP part#13（菜单线 R103）若仍红单列归属；完整对局/原版一致性须各自验收记录。

## R91（2026-12-04 JASS-REALINT-W 纯消费写码修正刀：R87 派刀输入 2 落码——real←int 整数字面量三入口位型转换（E-0211 增补K⑥ Set 矩阵 `real←{4 插转换,5}`）；零 REA job、零新 E-ID、零 War3.exe 启动）

- **范围与纪律**：任务书派工「修复普通近战脚本里整数字面量写入 real 后仍保留整数位型」（STOPMAP-W R87 读数异常面：`Family1Armed.due`＝120→1.68e-43、`GroupEnumCollected.radius`＝1500/2000→2.1e-42/2.8e-42、`TimerFire.due`＝120 帧 0 即 fire）。开工二进制哈希核对一致（War3.exe `487622df…`/Game.dll `e04d1716…`）。任务记录 `.zcode/plans/jass-realint-literal-20261204.md`。执行期他窗（R90 AIDRIVE-CONT-W／LAN Q10 窗／STOPMAP-G12-W）先后落库，工作树收敛后 EVIDENCE/TRACKS 直改无卷入。
- **落码面**：`compiler.rs` 新增 `int_to_f32_bits`（FUN_6f053b90 自持同形——`#[path]` 零依赖双编译不能引 `softfloat`）＋`match_int_literal_atom`/`try_match_int_literal_expr`/`parse_rhs_expr`（目标型 KIND_REAL 且右值恰为「整数字面量＋一元负＋纯括号」完整表达式时编译期逐位折叠 `0x0c{b=5,imm=bits}`）＋四写入端口接线（局部初值/set 标量/set 数组元素〔同覆盖 real array=case 10〕/全局 `<init>` 初值）；非字面量右值、二元表达式操作数、integer/real 原生字面量、null 矩阵拒（0x28）零触碰。**有意偏差登记**（K⑥ null 同款）：引擎形负字面量 `0x0c(b=4)+0x25+0x17` 三条→本侧单条 `0x0c(b=5)`，槽态 {kind 5, bits} 逐位等价非逐字节发射对等——Booty/Plunder/Booty-lane 三钉 words 各 −4（69592→69588／70662→70658／45226→45222）＝blizzard.j 两处负整→real，钉值随刀更新（`game_client_script.rs`／`world_entry_script_e0231.rs`）。
- **发射链条核读（raw 复用零新投）**：FUN_6f7ebc30 全文（`e0211k6-c-chain`：case 5|10 右值型 4→FUN_6f7e87b0 替换右值节点；≠4∧≠5→0x28）＋FUN_6f7e9510 NodeCast 发射体＝原位 `0x17{a=reg}`（`e0211k-c-codegen`）＋解释器 case 0x17＝FUN_6f053b90＋槽型置 5（`e0211j-e-interp`）＋FUN_6f053b90 全文（`e0211s-op17`；E-0250/E-0328 I2R 互证）。**勘误候选归归属窗**：K⑥ 摘要 §1「int 形参∧real 实参」与 FUN_6f7eb970 raw 原文（实参型==4∧形参型==5）方向相反。
- **前后读数（两 melee 图有效覆盖份，booty/lt 逐位同）**：六常量（120/1500/2000/30/500/3500）产物全 (5, bits)；`Family1Armed.due` 1.68e-43(bits=120)→**120.0f(0x42f00000)**、`GroupEnumCollected.radius` 2.102e-42/2.803e-42→**1500.0f/2000.0f**（bits 0x44bb8000/0x44fa0000）、count 0→1（booty）/5（lt）。精度界 19 样本（2^24 截断≠IEEE 偶舍、i32±MAX/MIN、四进制、-0→+0.0f）与 `softfloat::int_to_f32` 逐位对拍全过。**合入后 stopmap 对拍预期（交停点窗）**：R87 读数异常 4 键 24 行清零；`TimerFire.due` 帧 0 即 fire 面消失、fire 首现后移至游戏时 120s（≈帧 4800）、长跑 fire 次数 −1；comp 停点行随 R90/R92 改形非本刀面。
- **验证**：`jass_compiler_e0211` **39/39**（新增 3 测：三入口发射序＋运行读回／负字面量与精度边界＋复合表达式保护＋null 拒不变／有效覆盖份语料常量＋对局事件前后）；旧码基线复现＝3 测全红实录（(4,120) vs (5,0x42f00000) 等）；同域回归 **22 套件全绿**（jass 五套 63、game_client_script 7、game_client_entry 7、world_entry_script 8、melee/battle 十套 116、death/region/trigger 16）；`cargo check --workspace --all-targets` 0 error；rustfmt 四文件 clean；`evidence_index_format` 5/5（E-0211 行增补 token 复核）；全量门 `./war3rs.ps1 test` EXIT=101 fail-fast 202 块唯一红=既有菜单 WARP（R89 同款归菜单线）＋`--no-fail-fast` 全量跑证零新红；`./war3rs.ps1 build` **EXIT=0**（release 40.93s）。
- **未决沿留**：①call/return/二元语境的非常量 int→real 隐式转换未落（引擎 NodeCall 插 NodeCast 面；需共享 VM `0x17` 臂＝截断式 i32→f32＋槽型置 5——归 stream_vm/tick_exec/指令格式属主窗，消费注记已交 e0211.md）；②FUN_6f7e87b0 插体未转录（K⑥ §7③ 沿留不变）；③blizzard.j 负整→real 两处源行未逐条指认（words 差额发射层钉死，informational）；④R87 登记②③原样沿留。R87 派刀输入全表：1=AI 供给面（R88/R90 落）、**2=本刀落**、3=GetPlayerController 缺省（待裁决）、4=登记面文案（待文案维护）。

## R92（2026-12-04 STOPMAP-G12-W 测试接线窗：melee 停点套件接入 G12 生产同源 AI 供给路径＋双基线复测重嵌表——R87 派刀输入 1 的测试面收口；零 REA job、零新 E-ID、零 War3.exe 启动、零 `crates/war3/src/` 改动）

- **范围**：R89 交付的接口信息（`AiScriptUnitSource` 测试侧可实现／生产 StoreAiUnitSource 测试不可引）落成测试接线——`stopmap/lane.rs` `#[path]` 引入 `bin/game_client/script_bootstrap.rs`（R88 已验证形），`open()` 在 `install_script_lane` 后、config 前以 `ChainScriptStore`+`StoreAiUnitSource` 装供给器（`install_and_boot_config_with_ai` 同序），审计句柄经 `Opened`/Err 两路带回；主脚本装配保留 B8 复刻（同 E-0130 覆盖序的测试侧形，差异在档）；套件主文件零改动、入口锚 36 行全对上。二进制哈希核对一致（War3.exe `487622df…`/Game.dll `e04d1716…`）。任务记录 `.zcode/plans/stopmap-g12-rewire-20261204.md`。执行期 R90/R91 先后落库，本窗按「先接线提交、合入后同一已提交基线补跑」两段推进。
- **跨窗接缝两处（一行级）**：①`check.rs` family 门补第六值「已实现」（R90 为 ThreadStep 处置行引入的新 family；check.rs 无在途认领）；②`report.rs` A-UNDRIVEN 门改「全程全部线程 runs==0（从未被驱动）」——旧口径「全程 ops_used==0」在 R90 线程记账下失效（ops 每步重置：真跑线程 ops_used 恒 0 而 runs≥1，原门对已驱动 AI 误报且与行内 detail 自相矛盾＝假读数）；select.rs 规则表描述行同步归 R90 窗（任务记录登记未决）。
- **基线一（混合树＝`4cd45434`＋R90 在途＋本刀 `80c935e4`；200 帧四跑）**：base 两图 0 行；comp 两图 16 行全 D-NOTE ThreadStep——`ScriptSourceUnavailable`/`A-UNDRIVEN` 双消；首跑 boot:main code=3（Sleep 挂起 0.1s）→5 挂起＋11 次 GameTick 唤醒续跑；审计 orc.ai 三文件＝E-0130 生效表逐字节命中。重数 ALL OK。
- **基线二（已提交基线＝隔离树 `git archive b9335194`；正式读数）**：套件 4/4＋长跑 exit 0；**R91 对拍预期逐项命中**——读数异常 6 行/跑→0（4 键 24 行清零）、subnormal due 0 行、`due=120.0` 补货定时器首现帧=4799（R87＝帧 0 误 fire）。短窗 comp 与基线一 stops.tsv **逐跑字节全等**（混合在途态＝落库态交叉核对）。长跑 24000：comp 1508/1509 行（全 ThreadStep：5 Suspended＋1503/1504 Resumed code3，AI 全程真跑、0 op_limit）、base 0 行；**双跑确定性 4/4 字节全等**（`101dd500…`/`e3a800d7…`）；重数 short/long/long-again 均 ALL OK。跨基线机械事实：trigger journal 收缩（base 1873→672／comp 683、lt 739）＝R91 消「亚常规 due 当帧误 fire＋反复重排」的下游。
- **共享停点表重嵌**：`.zcode/plans/melee-stopmap-20261203.md` 两对标记（本窗＝R89 指定的 STOPMAP 复测刀；splice 副本在 `.local/stopmap-g12-rewire-20261204/scratch/`，引言行标注重嵌基线；R87 正文为历史记录原样保留）。产物全套＝`.local/stopmap-g12-rewire-20261204/out/`。
- **未决沿留**：①select.rs A-UNDRIVEN 规则描述行仍写「ops_used==0」（归 R90 窗同步）；②comp 长跑 comp 停点行 1508/1509 行全为已实现 ThreadStep 处置读数——是否值得按聚合粒度升「停点」为行为对拍面（而非逐步落表），归停点表属主窗后续裁决；③R87 登记②（GetPlayerController 缺省）/③（登记面文案）原样沿留。R87 派刀输入全表：1=AI 供给面（R88/R90 生产面＋本刀测试面，全收口）、2=R91 落、3/4 沿留。

## R93（2026-12-04 FMODEV 纯取证窗：FUN_6f053df0 位级转录、12ulp 归因与 CAgentTimer 分段契约——U-AIC1 销案；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零 `crates/` 改动）

- **范围**：E-0330 增补三（详见档）——R90 沿留 U-AIC1（「0x6f053df0 软 fmod 体未转录，250.5 mod 120 余量末位差 12 ulp，产品 soft_sub 复算」）全销：①ABI 定谳 `fmod(out=ecx, x=edx, y=栈参)`，72 条直线无环；②五子体逐句转录（0x6f053ff0 表法 rcp：idx=尾数>>13、u32 stride-4 表、`(m<<19)` 链式 32 位插值因子、`base−hi32((base−next)·f)−指数域+0x7e800000`＋下溢清零臂；0x6f053b30 frac=位掩码精确；0x6f052f30 f32→i32 纯位操作截断，无 FPCW 依赖）；③**12ulp 归因＝商偏差 +12.000（rcp 相对差 +5.215e-08×商 2.0875 放大×120）／尾乘截断 0.000**（Fraction 精确闭合）；④CAgentTimer 分段定谳：chunks=`int(dur)` **idiv 有符号整除** int(120)（E-0309 口径精确、E-0330「floor」为正域等价改述）、OnExpire 尾段门 `comiss tail≥0.0f`、整倍数 tail=+0.0→排 `1e-4f` 微段（原版行为）、负 dur<−120 域界（0xFFFF 无符号分块）实测钉。
- **产物**：`evidence/parsers/probe_e0330_fmod.py`（sha256 `f17ef27e…55f9a0`）＋`evidence/summaries/e0330-fmod-vectors.txt`（64/64 PASS，双跑文件同哈希 `3ae192ad…e6e852f`，内容 sha256 `54118730…39ad90fa`）；登记 `docs/evidence/e0330.md` 增补三＋`docs/EVIDENCE.md` E-0330 行增补列＋`docs/TRACKS.md` TR-BATTLE 己句。查库复用 E-0250 事实AV/E-0253 增补二/e0211n §2/E-0309 事实五/E-0328 K-7，跨探针钉 100/2π、−7/2π 与 e0250j Q4c 同值。
- **消费口径**：AI 替换点＝`world_runtime/ai/timer.rs` soft_sub 复算改按模型复算商（复用 RECIP_TABLE）；物品 I24 契约不变（tail 位型按本核）；E-0250/E-0328 无改。未决：NaN/Inf 域外未钉；产品落码归写码窗。

## R94（2026-12-04 REMAIN7-W 纯消费写码窗：E-0328 增补二 M6–M7 ＋ E-0314 增补一 T6 七名入桥——桥级 TableUnsupported 归零（物品 33 名除外）；零 REA job、零新 E-ID、零 War3.exe 启动/attach）

- **范围**：消费 R84 交付的两份契约（`docs/evidence/e0328.md` 增补二 Q1/Q2、`docs/evidence/e0314.md` 增补一 Q3），实现剩余 7 个非物品 native：`GetAttacker`／`GetRescuer`／`GetConstructedStructure`（M6）、`ForceEnumAllies`／`ForceEnumEnemies`（M7）、`SetWaterBaseColor`／`SetWaterDeforms`（T6）。
- **M6 落码**：`TickExecCore` 增 `ctx_event_agent_2c`／`ctx_event_agent_38`（`AgentPtrPair{lo,hi}`，判空 `(lo & hi) == -1`；`[+0x2c]` 单字读面与对低字同源——`GetClickedButton`/`GetResearched` 无改）；读侧键集门 `{0x80212→+0x38, 0x8023e→+0x2c}`／`{0x80213→+0x38, 0x8023f→+0x2c}`，`GetConstructedStructure` 无槽 4 门命中 `{0x8021c, 0x80241}` 读 ctx 槽 0 栈顶；发射端 `tick_exec/events.rs` 增 `emit_unit_interaction`／`emit_unit_construct_finish`（玩家级把交互方写 `+0x38/+0x3c`、单位级写 `+0x2c/+0x30`；建造完成建筑单位＝触发单位），窗口收口清两对。
- **M7 落码**：外壳三步（force 无效直接返回 / player 无效早退不清掩码零 filter / filter 非空按 E-0211 P② 结构化拒）＋核体（清掩码计数、槽 `0..11` 严格升序、`EMPTY` 跳过、先压槽 8 求 filter 再判 `IsPlayerAlly(cand, whichPlayer)` 单向、命中置位＋计数）。
- **T6 落码**：`TerrainGrid.water_base_color`（默认 `0xFFFFFFFF`）／`water_deforms`（默认 0）＋`pack_water_base_color` 无钳位 `AARRGGBB`；桥两臂；渲染读点 `WaterDeformGate`／`update_water_frame_gated`／`draw_water_block_layer_gated`（门 `[+0x73c] != 0 && 活形变数 != 0`，开时逐顶点 `fadd` 采样高度并计采样次数），`DeformManager::corner_height`/`height_at` 承载 `FUN_6f727660` 取样面。
- **验收**：`battle_misc_ui_flow_e0328_bridge` 13/13（新增 Q1 25 向量＋Q2 15 组）、`battle_event_payload_e0328` 2/2（JASS 触发注册→发射端→动作内读回 e2e，交互方取真实单位）、`battle_terrain_widget_e0314` 8/8（新增 T6 门三态与真实形变叠加）、`native_coverage_audit_e0211` 14/14（地形族 12/14→14/14；E-0328 141 ArmedOk/5 TableUnsupported→146/0）、`render_terrain_water_e0300` 7/7、`battle_misc_ui_flow_e0328` 30/30。
- **消费口径**：本窗只动 M6/M7/T6 五名＋两面；`ForceEnumPlayers`（0..16 读法）与物品 I20–I24 不越界；`native_table.rs` 不动（Q4 终裁）。未决沿留 `U-M11-A`（原版不判槽 5 空）、`U-W1`（水面像素面）、新登 `U-W2`（`FUN_6f727660` 多条目叠加口径，非阻塞）。

## R95（2026-12-04 ITEM2-W 纯消费写码窗：E-0309 增补五 I20–I24 物品族余 33 名入桥——E-0211 注册表全表 TableUnsupported 归零；零 REA job、零新 E-ID、零 War3.exe 启动/attach）

- **范围**：消费 R81 交付的契约 I20–I24（`docs/evidence/e0309.md` 增补五），物品族余 33 名 `TableUnsupported` native 全部入实臂：库存环 6／使用与掉落派发 6／读写 15＋事件取值 2／矩形枚举 3／`RemoveItemFromStock` 1（`ROSTER_SHA1 d37dd807…8473`）。
- **落码（Qoder 会话，提交 `02e19595`）**：`script_runtime::item_natives` 33 臂；`world_runtime::item::{inventory,enumerate,restock_timer}`；`hero/tables` 域表三字段（`item_names`／`item_active_abilities`／`item_enum`）；验收 `battle_item_e0309/remain.rs`（真实 native 分派）。旧用例 `hero_pickup_drop_aiab…` 的「非 powerup 入槽不发 PICKUP」预期按增补五事实一（发射站 `0x6f524a92`）改为 PICKUP→DROP 事件序。
- **接管收尾（ZCode 窗，同日；用户令「把 workbuddy 和 qoder 的都开发完进行提交」）**：①`UnitAddItem` 外壳去掉「原持有者≠目标单位」条件——证据外壳只有 `ref != 0 ∧ IsLiveAgile(ref)`，同持有者再入包＝先卸后入首空槽（原实现会往第二个槽重复写同一物品、满包误拒）；新增 `remain::i20_same_holder_readd_strips_first_then_restores`。②rustfmt 清掉本刀引入的 54 处格式差异。③共享审计补全表归零锁 `whole_table_zero_unsupported_and_item_e0309_remain33_armed`（全表零 `TableUnsupported`＋物品族 63/63＋增补五 33 名逐名在册）。④补 `e0309.md` 消费注记三、EVIDENCE E-0309 行、TRACKS 己句与本节。
- **验收（隔离树，HEAD `02e19595`＋接管补记）**：`battle_item_e0309` 40/40（`remain` 9 例）；`--lib world_runtime::item` 58/58；`native_coverage_audit_e0211` 15/15——**E-0211 注册表全表 1291 名＝ArmedOk 1157／ArmedReject 134／TableUnsupported 0**（物品族 63/63；R94 前余 40 名→R94 后 33 名→本节归零）；`evidence_index_format` 5/5；`melee_closure_audit_e0269` 1/1；`cargo check -p war3 --all-targets` 退出码 0。
- **验证口径**：用户令窗口范围验收（「不要跑全部的，多窗在进行开发，只确认当前窗口的」）——全量 `./war3rs.ps1 test`／`build` 未跑，归收班/验收级；本节读数均出自 `.local/` 隔离树（独立 target，不占主目录锁）。
- **未决（移交取证窗）**：`U-I20` 格网遍历序（产品按物品表句柄序枚举）；`restock_timer::split_chunks` 待按 E-0330 增补三位级模型替换（整倍数 `1e-4f` 微段＋软 fmod 尾差 12 ulp），接入点已留；`U-I6`（`vt+0x98` 体，桥固定注入）；`U-I11`（事件 wrapper 填充体，产品只记录键对）；订单载荷 `COrderTarget.obj` 槽；`U-I5`（`CItem_InitFromType`）；`'AAsp'` 类链派生（宿主登记）。

## R96（2026-12-04 FMOD-W 纯消费写码窗：E-0330 增补三消费——`FUN_6f053df0` 软 fmod 核落码＋AI 线程定时器余量（U-AIC1 产品销案）与物品补货计时尾段（I24）换核；零 REA job、零新 E-ID、零 War3.exe 启动/attach）

- **范围**：消费 R93 交付的契约（`docs/evidence/e0330.md` 增补三 §1–§6，摘要 `e0330-fmod-vectors.txt` 内容 sha256 `54118730…39ad90fa`）——`world_runtime/softfloat.rs` 新增 `soft_f32_to_i32`（`FUN_6f052f30` 截断转换，与在库 `motion_angle::fixed_trunc` 同源锁）／`soft_frac`（`FUN_6f053b30`）／`soft_fmod`（`FUN_6f053df0`），复用既有 `soft_rcp`／`RCP_TABLE`／`soft_mul`／`soft_add`／`soft_sub`；`item::restock_timer::split_chunks` 改 `int(dur) idiv int(120.0f)`（取低 16 位字）＋`soft_fmod`；`ai::timer::ThreadTimers` 改 StartCore 分段形（步长两臂 `max(·,1e-4f)`、头部无 dur 钳位）＋OnExpire 尾段门（`tail>=0.0f` 排余段、`tail<0` 直接 fire、整倍数多一段 `0.0001f` 微段）。任务记录 `.zcode/plans/battle-fmod-w-20261204.md`。
- **裁决与对齐**：负 `dur<−120`（T4 域界）选「按原样认知」（商 −1→字 `0xFFFF` 无符号分块；原版不拒绝，显式拒绝会造出原版没有的行为；合同域外不作功能宣称）。同刀按既有证据对齐一项（非任务书点名，收尾报告单列请裁定）：`ai/timer.rs` deadline 由 IEEE `now+segment` 改 `soft_add(now, step)`（增补二 G2⑤／增补三 §4.4——`240+0x4128000c` IEEE 得 `250.50002`、软加得 `250.5`）。
- **旧锚处置（逐处注明依据）**：R90 的 12 ulp 偏差钉 `0x4128_0000`（`battle_ai_drive_e0330.rs` 两处）→机械读摘要 V1 行 `0x4128000c`；`restock_timer.rs` 内联 IEEE fmod 契约测试（`250.5→10.5`）→增补三 §3 核钉；`ai/timer.rs` 模头「已知偏差 U-AIC1」与「`dur<=0` 先钳」读法（增补二 G2④）→增补三 §4.3 修订。
- **验收（主目录直跑，混合树＝HEAD `70213a2f`＋他窗 `script_runtime/compiler*` 在途＋本窗文件；预期值全部机械解析摘要，不手抄）**：红证先取——新套件 `battle_fmod_e0330` 4 红、驱动套件 1 红（均为旧锚）；转绿后同域 **145/145**：`battle_fmod_e0330` 9/9（摘要内容 sha256 锁、Sec V 全谱 72 条位级＋IEEE 不符 27 例同数、T1–T4 到期链、V3 整倍数 20 条微段、E-0309 Q5-TMR 五行、`normalize_facing` 全谱同值）＋`battle_ai_drive_e0330` 21/21（新增 `Sleep(120.0)` 微段端到端）＋`battle_ai_drive_corpus_e0330` 4/4＋`battle_ai_e0330` 56/56＋`battle_item_e0309` 40/40＋`game_client_ai_g12_e0330` 11/11＋`melee_stopmap_e0269` 4/4；`--lib world_runtime::{item,softfloat,ai::timer}` 66/66；`cargo check --workspace --all-targets` exit 0（本窗文件零警告）；单文件 rustfmt 四件 exit 0（驱动套件 HEAD 即非 fmt-clean，未跑）。日志 `.local/fmod-w-20261204/t2-red.txt`／`t4-drive-red.txt`／`t5-focused.txt`／`t6-lib.txt`／`t7-check.txt`。
- **验证口径**：用户 2026-12-04 令聚焦口径——全量 `./war3rs.ps1 test`／`build` 未跑，归 GATE-V；全量基线引 GATE-V 读数（隔离树 `70213a2f`＝365 块 3923/1/0，唯一红＝既有菜单 WARP）。
- **只核不改**：`motion_cluster::normalize_facing`（E-0250 事实AV）与 `soft_fmod` 全谱 72 条逐位相等；E-0328 两位型与 `blight_cell_of` 自洽——增补三 §5「无改」成立，无勘误候选。
- **未决（移交取证窗／后续刀）**：①NaN/Inf 输入域（增补三 §6 未决①）——`ScheduleTimer(NaN/±Inf)` 的 `chunks/tail/步长` 与 `soft_fmod` NaN/Inf 向量未取证，产品不设分支；②中间段重排 deadline 形未单独钉（沿 G2⑤ `soft_add` 插入形）；③`FUN_6f052f30` 三份同体转录与 `CAgentTimer` 核寄居 `item::restock_timer` 的归并候选；④`motion_walk_step.rs` 的 `|hdg|>=2π` 归一化「未转录→保持原值」现可消费 `soft_fmod`（归运动域）；⑤补货 native 尚未接 `AgentTimer::arm`；U-AIC2–U-AIC4 未动。

## R97（2026-12-04→05 BOOLEXPR-EV 纯取证窗：JASS boolexpr／condition 求值链闭合——E-0211 增补Z＋E-0239 未决①–④闭合；零 REA job、零新 E-ID、零 `crates/` 行为码、零 War3.exe 启动/attach）

- **范围**：给「boolexpr 求值写码窗」交可落码契约（Q1–Q6 全答）——`docs/evidence/e0211.md` 文末增补Z（事实面 Z1–Z9＋落码契约 C1–C8＋验收向量＋他机只读探针配方六条＋勘误候选 17 条＋沿留⑧）；`docs/evidence/e0239.md` 文末追加未决①–④闭合与勘误候选。任务记录 `.zcode/plans/battle-boolexpr-ev-20261204.md`（开工基 `70213a2f`，提交基 `4b7ef8a9`）。查库先行：增补M／P／S／w25、E-0239、E-0269 §2–§5、E-0245、E-0318 ③ 引用不重取；全程零桥（capstone 5.0.7 钉值＋`uc_emu32` 真字节）。
- **取证（读数全在两摘要）**：Q1 六类 RTTI（TD→COL→vt；槽7 tag、槽22 名、槽30＝vt+0x78 求值体）全在文件背书节、vt 写站全在已定义区——无「仅运行期可得」类；族闭包两通道相等（RTTI 派生集＝注册站父 tag 树）。Q3 六求值体逐句（And 左空/左假→0 且右不调；Or 左真→1 且右不调；Not 子空→0；两基类恒 1；CFilterFunc 四门不过→1，过门调 VM、状态码 1 取出参原值否则 0）。Q2 折算环 72 条逐句——遍历＝入表序、跨条件全量无短路、`andMode⟺kind∈{2,6}`、空链 `andMode?1:0`。Q4 过滤上下文无专设对象＝VM 槽栈（槽 `vm+0x94+idx*16`；GetFilterUnit 7／Player 8／Destructable 9／Item 0xe）；组枚举回调门序（上限→单位引用→属主→类型→压槽 7→过滤式→入组→弹槽）。Q5 TriggerAddCondition 恒建 tcnd 包装（内层非 `bExp` 族置空）；TriggerEvaluate 压槽 2→聚合器→弹槽、不增计数；TriggerExecute 不评条件；fire 门 kind==0 即返。聚合器七路（kind 3＝¬首次∧变化）64 向量。**P④ 写方闭合**：挂接体 `FUN_6f038110`→CTriggerWar3 槽9 `FUN_6f278b10`→IntMini 槽3 `FUN_6f043d80`，触发器两枚 kind 单元在 CreateTrigger 借出处理器 kind 2 内绑定域对象 q 的表项 0／1；E-0239 未决①（`[0x6fbc5fb0]` 非零写站 0x6f033875＋同对象 +0x10 覆写为 `FUN_6f02f040`）闭。
- **验收**：`evidence/parsers/probe_e0211_boolexpr_static.py` → `evidence/summaries/e0211-boolexpr-static.txt`（§1–§11，PASS=133/FAIL=0，51266 B，sha256 `5279db70dbe4a196a9554e35330fa4a6bf5c536ded842810735e8d7f08efdd27`）；`evidence/parsers/probe_e0211_boolexpr_emu.py` → `evidence/summaries/e0211-boolexpr-emu.txt`（§E0–§E10，PASS=20/FAIL=0，19938 B，sha256 `b211ba2dcb94d975b417c6af7b3a8b289a16415feaa17164600c8d826d35f66f`）；两摘要各 `--write`＋`--check`×2 三跑同哈希。真字节向量：算子 27＋嵌套 80＋基类 6＋折算环 72＋建链 2 检＋聚合器 64＋CFilterFunc 14＋组回调 16＋setter 7＋三体与 fire 序列 10＋挂接链 8。
- **验证口径**：零行为代码——只跑 `cargo test --workspace --test evidence_index_format`（索引行纪律）：HEAD `4b7ef8a9` 上 `test result: ok. 5 passed; 0 failed; 0 ignored`（round 1 rc=0，46.48s；主目录混合树含他窗 `script_runtime/compiler*` 在途改动）；全量 `./war3rs.ps1 test`／`build` 未跑，归收班/验收级。
- **勘误候选（只列不改）**：E-0211 增补S／增补P／w25 七条、E-0269 §3／§4／补记三三条、E-0239 四条、任务书「TriggerExecute 前置条件」一条、产品 `trigger_host.rs` 注释与 API 五条（行号见 e0211.md 增补Z）。本窗自纠三处读数（调码 ECX＝宿主非槽栈对象；CAgent 槽9 恒 0；IntMini 槽3 实参序）如实入档。
- **未决（移交）**：①`+trg` 域对象 q 的装表站与表项 `[+0x78]` 实值＝仅运行期可得（他机只读探针配方六条在 e0211.md 增补Z；E-0269 §4 消费桥仍为分析推断）；②q 缓存粒度（若按类型缓存则全部 CTriggerWar3 共用同一对 kind）；③`FUN_6f1bfac0` 状态码语义；④别类对象 `[reg+0x78]` 43 站；⑤写码窗＝按 C1–C8 落 `trigger_host.rs` 与 `collections.rs` 四处 filter 站（「条件在档＝结构化停」可解除；kind 输入面改类型级单点）。

## R98（2026-12-04→05 UANIM-EV 纯取证窗：单位动画链闭合——态值→序列选择→请求队列→每帧时间推进→一帧采样，E-0332 建档、E-0265 U-B 闭；零 REA job、零 `crates/` 行为码、零 War3.exe 启动/attach）

- **范围**：给「对局实体动画写码窗」交可落码契约（任务书 Q1–Q6 全答）——新建 `docs/evidence/e0332.md`（事实①–⑫＋问句答案＋落码契约 1–9＋验收向量＋闭合口径＋勘误候选 10 条＋未决 8 条）；`e0265.md`／`e0299.md`／`e0302.md` 文末各追加消费注记指向 E-0332（原文不改）；`worldrender-parity-ledger.md` 文末一行互指；`docs/EVIDENCE.md` 新增 E-0332 行＋E-0265／E-0299／E-0302 行增补 token；`docs/TRACKS.md` TR-BATTLE 范围行／状态行／待取证句与 TR-RENDER 范围行。任务记录 `.zcode/plans/battle-unit-anim-ev-20261204.md`（开工基 `6901c9f6`）。查库先行：E-0265 ②／U-B／U-C、E-0299 ⑤、E-0282 G／I／N、E-0302、E-0306 ⑲⑳㉑、E-0318 ④ 引用不重取；目标 `Game.dll` sha256 `e04d1716…0c3a`／`Storm.dll` `f8f519cf…63eb`。全程零桥（capstone 5.0.7 钉值＋`uc_emu32` 真字节）。
- **取证（读数全在三摘要）**：Q1 动画态＝`unit+0x2e0[]` 标签 id 数组（`unit+0x2d8` 计数）＋请求旗，无独立「态值→序列名」表；词表 `[0x6fbed148]` 64 项（惰建，登记体 `FUN_6f6a6f50`），词→标签整串查表不分词（`FUN_6f6a6ef0`），媒体侧分词 `' \t\r\n",;'` 遇首个表外词即止（`FUN_6f18e410`）、JASS 侧只按空格（`FUN_6f1f84b0`）。CUnit 槽 +0x8c `FUN_6f67bb90(tag,旗,mode)`→写主标签→漏斗 `FUN_6f6a0ae0`（取 `[unit+0x28]` 精灵；既非按名也非按索引）→`FUN_6f186590(精灵, ids, (数,旗))`：候选＝序列 id 集⊆请求集（E-0306 ⑲）→旗 0x10 留最大权重／0x20 留最小权重→入请求环（0x1c 步记录；替换／排队、零匹配弹出不改环、返回首候选时长秒）。首绘见序列字 0xfffe ⇒ 初始化体 `FUN_6f183a30` 经 `FUN_6f1a2f40` 按权重 1/2^rarity 抽全局 RNG（单候选也抽）选**媒体序列号**→`FUN_6f12fa70→FUN_6f77a4a0→FUN_6f77b8e0` 写动画对象 +0x58（E-0299 ⑤「态值→kind 表→0x8c 表」读法作废）。引擎侧 38 站调用谱按对象归属重列（单位归属 11 组：建精灵／换模型／出生→站立／死亡・腐朽・消散／两切换回调等）。Q2 推进每对象钟（`[+0x4c]` 上次毫秒＋逐序列时间记录＋全局序列钟数组），单位精灵旗标 0x03440007 走显式时间槽 `[0x6fbe3d70]`（写体 `FUN_6f186d60`）调 `FUN_6f77a1e0`；步长＝相邻两次绘制的槽差（毫秒）、`delta=±trunc(|速率×dt|+0.5f)`；推进核／回绕核／真模体同 E-0302 ④，异在钟源、首帧 delta、速率与队尾推进。Q3 非循环播完＝队深>1 或记录旗 0x400 弹头接后继，否则打滞留标 0x1000000 停末帧直至下一请求；循环回绕＝队深>1 弹头、否则重选重起；全局轨首键≠0 的 818 条全为「GLBS 条目时长 0＋单键轨」。Q4 节点空间规则同菜单（T(−P)·W 由动画对象行走器与三施加体完成），宿主矩阵来源为单位精灵位置／朝向／缩放（带基生产段未执行）。Q5 四 native 共核 `FUN_6f1f7280` 直进请求体、不写标签表；`SetUnitAnimationWithRarity` 分流＝rarity 1→旗 0x20（留最小权重）、其余→0x10（E-0318 ④ 记反）；`AddUnitAnimationProperties` 改标签表后经槽 +0x8c 重发。Q6 验收向量：静 258/258＋语料 29/29（生效单位模型 742 件 5131 条序列）＋真字节 100/100（请求／环／选序 16 抽／推进 53 帧／暂停／掩码／全局钟／JASS native／决策表 6 例／采样 101 轨 18689 次 0 不符、Footman 四族 16 行位型）。
- **验收**：`evidence/parsers/probe_e0332_unitanim_static.py` → `evidence/summaries/e0332-unitanim-static.txt`（S0–S8，258/258，38411 B，sha256 `d385a3ac0deb6cc47a3111c698c1e04f5838576260456c6927da7a15134294e9`）；`probe_e0332_unitanim_corpus.py` → `e0332-unitanim-corpus.txt`（29/29，28214 B，sha256 `8bfeabee25b990a5aa1f18f4dd26205de0bc55742b75306f03b0bfd0a9f9ced7`）；`probe_e0332_unitanim_emu.py` → `e0332-unitanim-emu.txt`（A–I，100/100，27298 B，sha256 `040d72aeacdd54315bd904cae85cc7d78e70cd878420f0bf9084fd2af202bfe9`）；三摘要各 `--write` 双跑同哈希、`--check` 逐字节一致。真实模型＝`war3.mpq` 内 `units\human\footman\footman.mdx`（sha256 `7ee25577…3fc13`）等四件。
- **验证口径**：零行为代码——只跑 `cargo test --workspace --test evidence_index_format`（索引行纪律）：HEAD `6901c9f6`＋本窗文档增量上 `test result: ok. 5 passed; 0 failed; 0 ignored`（5/5，rc=0；主目录混合树含他窗 `script_runtime/compiler*` 在途改动）；全量 `./war3rs.ps1 test`／`build` 未跑，归收班/验收级。
- **勘误候选（只列不改）**：E-0265 事实②实参；E-0299 事实⑤读法；E-0302 事实②③④⑩；E-0318 ④（Rarity 分流反向——产品 `world_runtime/unit_attrs/appearance.rs` 的 `animation_rarity_flag` 第 107–114 行同向反，U2-W 落码，归消费写码窗改码）；E-0264「66 项 DB 字段表」→64 项动画标签词表；E-0306 事实㉑ 队头／环尾（候选，未定谳）。本窗自纠八处读数（e0332.md 坑实录①–⑧）如实入档。
- **未决（移交）**：①保持门 `[精灵+0x6c]` 的单位侧登记方；②精灵旗标 0x4000000 写方与 animProps 装载来源；③kind 8 事件面与两切换回调的速度分量判据；④运行期值（首帧 delta、显式时间槽写站时序、请求时 RNG 状态）；⑤未执行向量（深队列判据、旗 bit12 支、按索引体排队路、CAnim 旗 0x10 保存／恢复）；⑥对局宿主矩阵段与带基；⑦采样容差边缘 2 例；⑧非单位归属站语义。写码窗＝按落码契约 1–8 落码，先落契约 9 的两处修正。

## R99（2026-12-05 BOOLEXPR-W 纯消费写码窗：E-0211 增补Z 落码契约 C1–C8 落码——boolexpr 求值核＋入口衔接＋枚举过滤＋类型级 kind 源；零 REA job、零新 E-ID、零 War3.exe 启动/attach）

- **范围**：消费 R97 交付的契约（`docs/evidence/e0211.md` 增补Z C1–C8；预期值自 `evidence/summaries/e0211-boolexpr-{static,emu}.txt` 与 `e0211-natives.txt`〔E-0253〕机械解析，不手抄）。任务记录 `.zcode/plans/battle-boolexpr-consume-20261205.md`（开工基 `4b94aef2`）。解除「条件在档＝结构化停」的可解除部分与 `collections.rs` 四处非空 filter 拒面；产品侧勘误候选 13–17 落实。
- **落码**：新纯核 `world_runtime/boolexpr/`（`mod.rs`＝`ExprNode` 五变体／`eval_expr`〔vt+0x78 槽 30 求值体：And 左假·Or 左真短路〕／`fold`〔折算环：入表序、AND·OR 累计并行、跨条件全量无短路、`andMode⟺kind∈{2,6}`〕／`aggregate_table`〔聚合器七路表〕／`evaluate`·`execute`·`fire` 三入口／`TriggerKindSource`；`va.rs` 证据锚；`slot.rs` 过滤槽号；`group_enum.rs` 组枚举回调门序）；`script_runtime/trigger_host.rs` 整档改写（对象模型：tcnd 包装恒建且不可再入式、`Condition`／`Filter` 同建叶；类型级 kind 源，`set_eval_kinds` 移除；原生 `TriggerEvaluate`／`TriggerExecute` 计数）；`trigger_events/dispatch.rs`（分发站泛化到 realm）＋`tick_exec/boolexpr_eval.rs`（域层 realm：条件叶同步调码＝`run_core_entry`〔与动作环同一函数＝在库机制，非新协议〕＋槽 2 窗口＋journal `ConditionRun`）＋`tick_exec/events.rs` 五处 fire 站统一经 `TickExecDomain::fire_trigger`；`tick_exec/{runtime,events,journal}.rs` 仅必要接线；`tick_exec/native/collections.rs` 四站；`variable_events.rs` 一处文档注记。
- **重入协议判定（任务书红线项）**：在库 `stream_vm::NativeBridge::take_reentrant_calls`（native 返回后取进入字、返回值丢弃）与子线程通道（只回退出码）皆不足以承载「压槽→调 VM→状态码==1→取出参原值」——VM 外事件 fire 路径以域层 `run_core_entry` 承载并接线；native 臂内路径（桥是 VM 的被调方）保持结构化拒并登记 U1，不自造协议。
- **C8 取值口径**：`TriggerKindSource::MODEL_ANCHOR`＝折算 kind 2／fire 门初值 2（挂接链探针标定向量「表项 0/1＝2/2」〔E10 首向量〕；建模锚只约束折算 kind∈{2,6}、fire 门≠0，实值运行期未取）——与旧产品 CreateTrigger 初值同值，不写配方外取值；`[trg+0x64]` 逐触发器值仍由 E-0327 ③ 使能统计值承载（Enable／DisableTrigger 域，行为不改）。
- **有意偏差（一处）**：内层码空（调码体直接返 1、不写出参＝原版未定义行为面）产品计 0，注记在码（`LeafOutcome::InnerCodeEmpty`）。
- **旧锚处置（逐处注明依据）**：`jass_enum_rng_e0269`（非空 filter 必拒→空过滤式全过，Z6）；`jass_tick_exec_e0211_e0231`（`ForceEnumPlayers(force, 0x50)` 不拒，Z6）；`world_entry_script_e0231`（TriggerExecute 两计数 0→1／1，Z7；条件在档结构化停→Fired＋`eval_passed`＋动作 1 次）；`trigger_journal_e0211_e0231`（journal 带步增 `SetKindSource`／`SetGateStat`）；`stopmap/{select,synthetic}.rs`＋`death_source_e0263`（`ConditionRun` 入 T-ERR／T-EXIT 两规则）；`jass_trigger_e0211`（拒锚 `0x6f1e04c0`）。
- **验收（隔离树＝`git archive 4b94aef2`＋本窗文件，最终文件态；预期值全部机械解析摘要）**：新套件 `battle_boolexpr_e0211` **21/21**（E1–E10 全向量＋产品面 6 测＋证据钉）；同域定向 **20 个二进制 210/210、EXIT=0**；`cargo check --workspace --all-targets` EXIT=0（终态另跑 `cargo check -p war3 --all-targets` EXIT=0，本窗文件零新增告警）；native 覆盖审计前后差**零**（全表 1291＝ArmedOk 1157／ArmedReject 134、`common.j` 面 1160＝1108／52，族表与拒因直方图逐行相同——审计按武装口径计，本刀改变的是求值行为）；melee 停点表四跑停点行 0／16／0／16（D-NOTE=16），各车道 `stops.tsv` 与 `stopmap_aggregate.tsv` 对 HEAD 基线逐字节相同（无新增停点、无需重嵌）。**停点变化只在带条件触发器与带过滤式枚举的路径**。
- **验证口径**：2026-12-05 用户令「多窗口开发不要全量跑」——**全量未跑**（`./war3rs.ps1 test`／`build`、`cargo test --workspace`），归收班/验收级；本节读数均出自 `.local/boolexpr-w/` 隔离树定向套件（独立 target，不占主目录锁）。
- **未决（移交）**：U1 native 臂内同步嵌套 VM 调用（JASS 调 `TriggerEvaluate` 带叶条件、枚举四站含叶过滤式、native 臂内 fire 两站；拒因 `LEAF_NEEDS_VM`，锚 0x6f1e04c0）；U2 `Condition(null)`／`Filter(null)` 空实参路（`FUN_6f266f90` 体＝沿留⑤，产品结构化停不选边）；U3 条件函数执行期条件表增删（原版未定义面，产品循环止）；U4 `TriggerExecute` 动作的 ctx 槽 2 窗口（归 U1 同一协议面）；U5 其余 filter 站拒面未动（`GroupEnumUnitsSelected`／`OfType`／`InRect`／`*Counted` 族、`EnumItemsInRect`、`EnumDestructablesInRect`、`ForceEnumAllies`／`Enemies`）；沿留①–⑧与「仅运行期可得」六条原样沿留（本机禁启动 War3.exe，kind 实值仍归他机只读探针）。

## R100（2026-12-05 UANIM-W 纯消费写码窗：E-0332 落码契约 1–9 落码——单位动画链＝标签词表与两套分词→媒体记录→请求与请求环→选序→序列初始化→每帧推进与队尾→全局钟→采样输入→引擎侧请求方与 JASS 桥映射；零 REA job、零新 E-ID、零 War3.exe 启动/attach）

- **范围**：消费 R98 交付的契约（`docs/evidence/e0332.md` 落码契约 1–8，先落第 9 条两处修正；预期值自 `evidence/summaries/e0332-unitanim-{static,corpus,emu}.txt` 机械解析，不手抄）。任务记录 `.zcode/plans/battle-unit-anim-consume-20261205.md`（开工基 `d09058b6`）。闭合 E-0265 U-B 的产品半边（对局单位动画的选择／推进／采样）；菜单模型路径零行为变化。
- **落码**：新模块 `world_runtime/unit_anim/`（`wordtable.rs`＝64 项词表＋登记体锚、整串大小写不敏感查表、媒体侧 `' \t\r\n",;'` 分词遇表外词即止、JASS 侧只按空格缺省 4；`media.rs`＝每序列记录〔id 集升序／nonLooping／时长毫秒 u32 回绕／时长秒／权重 `1/2^rarity`〕；`ring.rs`＝请求旗常量、记录、候选规则〔事实④，复用 `glue/seqreq.rs` 不改义〕；`clock.rs`＝显式时间推进核 `FUN_6f77a1e0`〔`delta=±trunc(绝对值+0.5f)`、bit0x20／bit3 门〕、回绕核与全局序列钟〔复用 `render/anima_seqclock.rs` 的 `true_mod`／`wrap_core`〕；`mod.rs`＝台架 `UnitAnim`〔标签表／请求环／`draw(g, media, now)` 首绘初始化→推进→队尾→采样输入〕＋`UnitAnimGlobals`〔全局精灵 RNG／随机起步计数槽／OR 掩码〕；`engine.rs`＝单位归属 18 站实参表、槽 +0x8c／+0x90、建精灵／换模型／出生站立〔两路显式选择〕／死亡·腐朽·消散请求体、站立／行走切换回调决策表、精灵事件登记／派发；`jass.rs`＝共核／按索引体／`AddUnitAnimationProperties`／稀有度旗）；`world_runtime/unit_attrs/` 记录面增 `anim_tags`／`anim_props` 与边界事件 `AnimRequest`，`appearance.rs` 五 native 经桥映射落证据定义的请求向量、稀有度极性改 rarity 1→0x20／其余→0x10（`q4.rs` 只换实参）；`render/entity_render.rs` 采样改契约 7〔`snapshot_at` 有状态入口＋无状态 `snapshot` 同口径：`Skeleton::evaluate_in_sequence`＋骨调色板 `T(−P)·W`〕；`glue/seqreq.rs` 仅增 `SpriteRng::from_state`；`render/anima_seqclock.rs`／`render/model3d/animation.rs` 仅注记。
- **旧锚处置（逐处注明依据）**：`battle_unit_attrs_e0318`（稀有度旗 1→`0x20`、0→`0x10`；依据＝E-0332 勘误候选 6／事实⑨／S3 pins 6／D 节四例）；`entity_render_e0235`（合成模型越尾 `11.0`→`6.0`；依据＝契约 7／9 采样改走现行采样核，域内末键→首键为回绕段）。
- **本窗自纠（测试抓出）**：S8.30 `FUN_6f6a6050` 的 +0x90 路实参首版误落「旗＝(x==0)、mode 0」——字节序 `push eax`（mode）在 `push 0`（旗）之前 ⇒ 改 `(4, 0, (x==0))`。
- **有意口径（不猜值）**：保持门按「开」建模（单位侧登记方未取证，未决 1）；精灵旗标 0x4000000／`animProps`／两切换回调的速度分量与 `cur`／装载帧钟与调用方 `now` 皆显式输入；深队列判据按钉值（入队前环尾记录）转录并注明候选未定谳；对局宿主矩阵与带基不落（未决 6——逐实例姿态须另立刀）。
- **验收**：新套件 `battle_unit_anim_e0332` **19/19**（证据身份＋S2.2 词表 64 项＋锚址字节门〔`Game.dll` 在场〕＋B2–B7／D 分词向量＋C10 四模型与两摘要互证＋语料 C2–C8 742 件 5131 条〔MPQ 在场〕＋E1–E9 请求环＋D 节 native 端到端＋F1 16 抽位级＋G1–G13 53 帧逐帧＋H0／H3／H4 十六行位型＋采样输入有状态入口逐位＋S8 18 站字节门与两路＋I0–I2 决策表＋稀有度极性与无状态核）；同域定向 **27 个二进制 216 过／e0307 既有红 1**（提交前主目录与隔离树〔`git archive daf5db8b`＋本窗文件〕各跑 21 个＝188／1 逐套件同数；收班后按任务书「至少含」清单在已提交 HEAD `ca20d90d` 的隔离树补齐 `menu_layer_flipbook_e0303`／`menu_layer_alpha_e0303`／`world_scene_e0249`／`world_scene_e0281`／`world_scene_threemaps_e0282` 与 `melee_stopmap_e0269` 六件全过；红＝`menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand`，重钉待用户裁决、照实留红——失败消息现报「part#9 像素数 2991≠2990」，本窗未触 `frameui`／呈现提交面）；`melee_stopmap_e0269` 4/4＝停点表对套件内嵌基线零变化；隔离树 `cargo check --workspace --all-targets` 零错〔含 `war3-recorder`〕、本窗新增／改动行 clippy 零命中（触及文件内既有告警 6 处为 HEAD 旧代码行）、新增文件与 `render/entity_render.rs` 单文件 `rustfmt --edition 2021 --check` 全过。
- **验证口径**：2026-12-05 用户令「多窗口开发不要全量跑」——**全量未跑**（`./war3rs.ps1 test`／`build`、`cargo test --workspace`），归收班/验收级；读数＝主目录 `target/` 定向套件（最终文件态）＋隔离树复跑一致（主目录终态 `cargo check` 两度被邻窗在途改动挡住：E0432 ×2、E0373／E0599／E0502 ×4，均在他窗文件，不计；日志 `.local/uanim-w-20261205/` 不入库）。
- **审计**：native 覆盖审计零变化（`native_coverage_audit_e0211` 15/15；五名动画 native 自 R64 起已有臂，本刀改的是臂内行为——请求向量入 `AnimRequest` 载荷），新增审计行／结构化拒行 0。
- **勘误候选（只列不改；详 `e0332.md` 消费注记「本窗新观察」11–16）**：事实⑦ 第 3 式 OR 掩码不写回；⑩ 决策表「速率 300／cur 4／[300,0)」行走列 `[5,17]`→`[5]`；D 节 `'Stand - 2'` 请求向量列与规则向量不一致；S8 站压栈前提升址与两路表头。他档原文（E-0265／E-0299／E-0302／E-0318／E-0264／E-0306）不改，沿 R98 清单。
- **未决（移交）**：E-0332 未决①–⑧沿留；产品未接项＝保持门登记方、kind 8 事件面与速度分量判据、首帧 delta／显式时间槽写站时序／请求时 RNG 状态、深队列等未执行向量、对局宿主矩阵与带基、死亡·腐朽·消散四站触发前置（`FUN_6f672d60` 条件未逐）、`AnimRequest` 边界载荷无生产消费方（`UnitAnim` 未挂进对局实体——端到端接线归呈现整合刀）。

## R101（2026-12-05 BOOLEXPR-2 纯消费写码窗：E-0211 增补Z 未接项 U1／U4／U5 消费——native 臂内同步嵌套 VM 调用通道（桥边界续体）＋其余 filter 站；零 REA job、零新 E-ID、零 War3.exe 启动/attach）

- **号位说明**：本窗 A 段首落 `daf5db8b`（15:20）先于 UANIM-W 的 `ca20d90d`（17:00）；台账号位 R100 已由其入库节占用，本窗顺延记 R101，不改他窗已入库节。
- **范围**：两段。A 段（`daf5db8b`）＝U5——任务书十站与同体站（`GroupEnumUnitsSelected`／`ForceEnumAllies`·`Enemies`／`GroupEnumUnitsInRect`·`OfType` 与四 `*Counted` 同体 `apply_counted_enum`／`ForceEnumPlayersCounted`／`EnumItemsInRect`／`EnumDestructablesInRect`）由「非空即拒」改空过滤式全过（增补Z C7／Z6），含叶结构化拒零副作用。B 段＝U1／U4——native 臂内同步嵌套 VM 调用通道。任务记录 `.zcode/plans/battle-boolexpr2-consume-20261205.md`（开工基 `d09058b6`）。
- **重入协议判定（任务书红线项）**：在库 `stream_vm` 0x15 收尾①的重入排空已是「同一 Instance 压边界帧跑单个进入字」（＝证据侧调码体 `FUN_6f1da9a0`→`FUN_6f1bfac0` 的执行形），缺的只是「把运行结果回传给尚未返回的 native」——**在库有可承载形，VM 指令语义零变化**；未触发任务书「无在库可承载形即停下登记」条款。
- **落码**：`stream_vm.rs` 最小面（`NativeBridge` 五缺省方法 `vm_attend`／`take_nested_call`／`resume_nested`／`reentrant_run_begin`／`reentrant_run_end`＋`NestedOutcome`；`run()` 入出口围栏；既有排空循环体抽出 `run_nested_entry`＝唯一嵌套执行面；续体泵 `settle_native` 只挂 0x15 臂 `try_call` 返回后，0x12 臂对 HEAD 零差）；新 `tick_exec/native/nested.rs`（`NestedState`＝帧栈严格嵌套＋已取请求栈〔每层记帧深／批深〕＋重入批栈＋围栏＋ctx 槽 2 窗栈；`ArmRealm::leaf_request`：`code==0`→`LEAF_NULL_CODE`、无 VM 在场→`LEAF_NEEDS_VM`、否则登记请求挂起；`vm_attend(false)` 弃帧＋逆序复原全部窗）；新 `world_runtime/boolexpr/machine.rs`（`ExprMachine`＝`eval_expr` 续体形／`TriggerEvalMachine`＝`evaluate`·`fire` 续体形；`ExprRealm::leaf_request` 缺省＝委派 `eval_leaf`，既有 realm 零改）；站：`trigger_host.rs` `PendingAction{entry, trigger}`＋`native.rs` 臂内 `TriggerEvaluate` 与排空围栏、`collections.rs` `GroupEnumStation`／`ForceEnumStation`＋`filter_in_arm`、`q5_q6.rs`／`select.rs`／`player.rs`／`world_aux.rs` 各站、`item_natives.rs` `ItemEnumStation`／`doodad_audio_natives.rs` `DestructableEnumStation`、`players.rs` `PlayerResultStation`／`game_state.rs` `GameStateWriteStation`＋`trigger_events/dispatch.rs` 拆 `dispatch_pre`／`dispatch_post`（`dispatch_in`＝三段拼接，VM 外 fire 路径逐位不变）＋`variable_events.rs` 命中迭代器。
- **挂起载体**：站返回同一结构化拒因并登记请求，泵取到请求即以续体结局覆盖——无 VM 在场的直调 `try_call` 仍得 U1 拒因，无占位槽可泄漏、无半接状态。
- **有意偏差与披露**：①臂内 fire 的无叶目标同样经续体帧（动作入 0x15 尾嵌套环）——此前臂内 `SetIntegerGameState` 命中触发器的动作被推入宿主 fire 环延后执行，现同步执行（依据＝C6 `fire` 调用内同步跑动作环；在库无测试锚定旧时序）。②`EnumItemsInRect`／`EnumDestructablesInRect` 在 VM 在场时不再登记 `enum_plans` 计划（此前无排空方）。③叶结局口径沿消费注记Z 偏差②。④0x12 臂写监视后的续体泵未落（产品内无 `on_string_array_write` 实现方——按 VM 核最小面不留）。⑤文件面外出入均已披露（任务记录）：`player_trig_geom_natives.rs`／`player.rs`、`misc_ui_flow_natives/{select,world_aux}.rs`、`unit_attrs_natives/q5_q6.rs`、`item_natives.rs`、`doodad_audio_natives.rs`、`world_runtime/boolexpr/`——A 段域或 B 段域内，未碰 UANIM-W 在途文件。
- **旧锚处置（逐处注明依据）**：`battle_boolexpr_e0211/domain::in_arm_leaf_evaluate_runs_leaf_and_execute_skips_conditions`（旧名 `…_is_structured_stop_…`：臂内带叶 `TriggerEvaluate` 由拒转真求值，C2／C6；改注并随行为更名）；A 段三处（`battle_misc_ui_flow_e0328_bridge` 两处、`battle_player_trig_geom_e0327` A9——C7／Z6）。
- **验收（隔离树两基、独立 target；预期值只取在档契约）**：套件 `battle_boolexpr_e0211` **47/47**（R99 21＋U5 5＋求值机 8＋臂内续体 13）；先红后绿逐段（`red-b2` 34 过／2 败→`red-b3` 35／2→`red-b4-toggle` 39／5→`red-b5` 45／2）；同域定向 **47 个二进制 555 过／0 败、EXIT=0**（R99 的 20 个＋触及域 4 套＋VM 核套件全取等 23 套）——`d09058b6`＋本窗文件与换基 `ca20d90d`＋本窗文件**两基同数**〔提交父 `eb79d3ca` 对 `ca20d90d` 仅文档差〕；native 覆盖审计前后差**零**（全表 55 行逐行相同，全表 ArmedOk 1157／ArmedReject 134——武装口径不计行为）；melee 停点表四车道 `stops.tsv` 与 `stopmap_aggregate.tsv` 对基线 **5/5 哈希相同**；`cargo check --workspace --all-targets` 零错、本窗文件零新增告警（首抓三处新告警当场清零）；rustfmt 单文件全过（`stream_vm.rs` 两处 HEAD 既存差异不动）。
- **验证口径**：2026-12-05 用户令「多窗口开发不要全量跑」——**全量未跑**（`./war3rs.ps1 test`／`build`、`cargo test --workspace`），归收班/验收级。**误跑披露**：B4 期间一次驱动脚本漏带 `--test`，在隔离树跑了 `cargo test -p war3 --no-fail-fast` 整 crate（366 二进制 3893 过／3 败——2＝当时在写的 B4 新测、1＝菜单线在册基线红 `menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand`〔part#9 2991≠2990，纯 HEAD 复现〕）；单 crate 非整树门、独立 target 不占主目录锁，仍属违反本令的无意执行。日志 `.local/boolexpr2-w/` 不入库。
- **未决（移交）**：U2 `Condition(null)`／`Filter(null)`（沿留⑤，产品结构化停不选边）；U3 条件执行期条件表增删（原版未定义面）；**B-新①** 枚举中途被枚举集合增删的原版 walker 语义未取证（产品候选＝调用时快照）；**B-新②** `ForceEnumPlayers`（0x6f1e0d90）原生体内「力句柄门先于过滤」门序未逐字节核。**未接**：串线 VariableEvent 写监视整线（产品内无调用方，E-0242 U-VE-3 沿留）；臂内 fire 的源上下文槽 3–6（fire 桶型定源待证）。沿留①–⑧与「仅运行期可得」六条原样沿留。
- **收班对账补跑**：原定向清单漏任务书「VM 核套件全取」中的 `battle_quest_board_e0311` 与触及域 `receive_damage_e0240`／`tick_runtime_e0231`（清单按同名目录 grep 所漏）；提交 `8fc54a9c` 后三套连同经 `tests/common` 间接引用的 16 套在主目录 `target/` 补跑 **19 个二进制 192 过／0 败**（对局台账本节读数以此补齐；其余间接引用套件归全量门）。

## R102（2026-12-05 HUD-EV 纯取证窗：对局 HUD 深层取证班——E-0333 新登（资源值→HUD 文本帧写方链／小地图换算／肖像·信息条／血条线索）；零码、零 REA job、零 War3.exe 启动/attach）

- **号位说明**：E-ID 取 E-0333（建档前核 `git show HEAD:docs/EVIDENCE.md` 索引末行＝E-0332、`docs/evidence/` 无同号未跟踪件）；台账号位 R102 顺延自 R101（提交序列内重核末节）。任务记录 `.zcode/plans/battle-hud-ev-20261205.md`（开工基 `d09058b6`，提交父 `3d2a5939`）。与 UANIM-W／BOOLEXPR-2 文件面零交集（本窗零 `crates/`）。
- **范围（任务书四问，各给可落码分支／仍阻塞分支＋契约＋验收向量）**：Q1 资源值从容器格到 HUD 文本帧的写方全集与四态背板联动；Q2 小地图换算；Q3 肖像与单位信息帧；Q4 血条发射体及与 E-0314 的呈现侧衔接。
- **取证件（六探针→六摘要，`--write` 双跑同 sha256、`--check` 逐字节一致）**：`probe_e0333_hudres_emu` 68/68、`hudres_static` 78/78、`minimap_emu` 12/12、`minimap_static` 21/21、`portrait_emu` 13/13、`portrait_static` 34/34——合计 226/226；通道＝零桥 capstone 5.0.7＋`uc_emu32` 真字节执行对拍（float32 有理数精确建模逐位比对）。
- **Q1 落点**：状态格＝容器+0x40+idx×16；黄金／木材 `/10` 向零截断（`FUN_6f1c3360` 非单调转发）；食物上限 min(供给格,上限格,全局上限钳 [1,300])；维护阈值表十元／档位／文案查表链；四读数站（`CResourceBar+0x124..+0x130` 四文本帧）格式与颜色、OBSERVER 门；发射站 `FUN_6f24a5d0`（CPlayerWar3 vt+0xc）kind→键 0x8026b..0x80270→站分发表、广播体六绑定体、首 tick 布防一次；**两通道负结论＝四文本帧无其他写方、无逐帧累加驱动**；联盟槽 setter／钳制臂／复位与两累加域（引用全集各 3）；四态位→面板帧映射 `FUN_6f0bf4f0`、状态位写方、文本帧状态色、盖悬停。数据面：三 MPQ `UI\MiscData.txt` 无 UpkeepUsage／FoodCeiling／TradingInc* 键；两图 `war3mapMisc.txt` TradingInc*=0、UpkeepUsage=10000×8。
- **Q2 落点**：矩阵乘 `FUN_6f1a8140`／向量变换 `6f0d0c20`／点累加 `6f1ab2d0` 三叶；M(+0x750) 世界→像素＋ping 钳制域、M(+0x72c) (u,v)→世界、视口四角偏移、alpha 脉冲、拖拽事件块、ctor 渐变表 `T[i]=0xff−i`；PingMinimap／PingMinimapEx 原生注册序列引用各 1。**阻塞**＝基矩阵构建（`FUN_6f0d3340`→`6f1a85a0`／`6f1a9110`）与合成段、u／v 产生方、地形图／单位点／视野遮罩绘制管线。
- **Q3 落点**：肖像 SetUnit `FUN_6f3bd260` 门序／去抖／显隐极性（`6f0bf8d0` 隐＝自父链摘除、`6f0bfa70` 显＝挂入）／尾段两帧显隐门／回调挂接；软浮点乘／近似倒数（查表 `0x6f952fc0`）／「安全除」（位型相等⇒1.0f，否则 b·recip(a)——**非 IEEE 除法**，4000 组最大偏差 5 ulp、不等 502 组）；生命比例 `FUN_6f398ff0`＝life·recip(max)；HP 文本色段（0.6／0.3 断点）；Detail 索引 `FUN_6f398dd0`／切换 `6f3b1220`；外观定义查表 `FUN_6f327020`／`6f324cd0`。
- **Q4 落点**：子代理两条负结论被主窗复核推翻——「CGameUI+0x1d8（healthbars 偏好）全镜像零读者」不成立（污点扫描命中写 0x6f0237ca、读 0x6f368fa8／0x6f36c342）；「`FUN_6f6512b0` 静态不可达」不成立（`push` 回调指针＋`FUN_6f661060` 注册为每帧单位回调，0.6 阈值→vt+0xec→玩家扇出）。**世界血条发射体仍未定位**（E-0264 未决①维持）。与 E-0314 衔接＝呈现侧生命读 `vt+0x12c` 与 GetWidgetLife 同槽。
- **收窄追加与勘误候选**：`e0209.md`（沿留①②⑤）、`e0255.md`（映射收口＋候选五条）、`e0264.md`（未决①）；E-0333 勘误候选表 K1–K5（E-0196／E-0213「单调转发」、E-0255 四处、E-0259「小地图尺寸域」语义——dword 下标读法已与 ctor 对拍一致）。他档原文不改，归归属窗裁决。
- **未决（移交，八条）**：世界血条发射体入口清单；`[0x6fb593f4]` 运行期写方；healthbars 二级间接 8 站；小地图基矩阵／绘制管线／事件 u·v 产生方；肖像装载链与调度链；Q1 tooltip 构建体与四把本地化键名；运行期取值配方（只写不执行）；建模边界。
- **验证口径**：六探针 226/226、六摘要双跑同哈希；`cargo test -p war3 --test evidence_index_format` 实跑结果记任务记录。**全量未跑**（2026-12-05 用户令「多窗口开发不要全量跑」——本窗零 `crates/` 触碰）。零 REA job、零 War3.exe 启动／attach。


## R103（2026-12-05 INPUT-EV 纯取证窗：对局输入与命令链取证班——E-0335 新登；零码、零 REA job、零 War3.exe 启动/attach）

- 对局帧类定谳＝CWorldFrameWar3（vt=0x6f98dcd0 57 槽、副 vt +0xb4=0x6f98ddb8、ctor=FUN_6f35efb0、[CGameUI+0x3bc] 直证）；slot10/11/12=FUN_6f3683f0/6f368480/6f3681c0（逐事件世界拾取/状态更新/光标刷新 21 形）；鼠标路由=CLayerInputObserver 槽3 路由器 0x400500c9..cd 五码→当前输入目标 vt+0x3c..4c；门翻转体 0x6f34ebd0（[wf+0x1c0/0x1c4]）。
- 模式族四 vt 全闭（CTargetMode 0x6f98be80/CDragSelectMode 0x6f98beb0/CDragScrollMode 0x6f98bee0/CSignalMode 0x6f98bf10，各 11 槽）；框选链=0x400500c9 按下→CDragSelectMode slot3→FUN_6f373690→FUN_6f379120＋0x1a0068 信号（slot14 FUN_6f367c70 发，带矩形角）→FUN_6f373ac0(CSelectionManager)；FUN_6f379120 E8 恰 7 站六宿主（未决④ 主闭合）。
- CCommandBar vt=0x6f990030（27 槽、唯一覆写 vt[2]=deleting dtor；ctor 真字节对拍过）——增补二沿留半边收窄；点击→订单换算体=子按钮帧挂接仍沿留。
- CSelectionWar3 vt=0x6f974a08（4 槽）＋ctor 布局（双 TSHashTable +0x14/+0xdc）；CUnitSet vt=0x6f970764（4 槽，共基 3 槽）；UI 点单带内层体=选择遍历原语 FUN_6f272150 逐单位回调（正边新证），泵侧注册站沿留；E-0262 勘误候选四条（vt 基/FUN_6f368440 伪影/FUN_6f363020×21 定性/布局行对象归属）。
- 探针 `probe_e0335_input_chain.py` 54 PASS/0 FAIL 双跑同哈希；零 REA job、零 War3.exe、零 crates/；全量未跑（多窗口令，本窗只跑 evidence_index_format）。

## R104（2026-12-05 UANIM-2 纯消费写码窗：E-0332 呈现整合——R100 台架挂进对局实体：`AnimRequest` 边界事件消费站＋逐实例动画状态与每帧推进＋对局实体呈现路的逐实例姿态＋建精灵挂接／出生站立显式入口；零 REA job、零新 E-ID、零 War3.exe 启动/attach）

- **号位说明**：台账号位 R104 顺延自 R103（INPUT-EV，`3b159791`）；追加前重读末节。任务记录 `.zcode/plans/battle-unit-anim-integrate-20261205.md`（开工基 `94438d9a`）。验证两基：基 A＝开工 HEAD `94438d9a`＋本窗文件；基 B＝换基 `e4eac14d`＋本窗文件（收班前 HEAD 中途前移——缺陷窗 `e4eac14d` 带菜单 frameui／menuflow 改动与 `menu_editbox_caret_e0315` 入库，与本窗文件面零交集；换基后核对隔离树＝HEAD＋本窗 9 个改动文件＋4 个新文件、无其他差）。
- **范围**：承接 R100 登记的产品未接项第 6 条半边（呈现侧逐实例姿态）与第 8 条（`AnimRequest` 无生产消费方）。方案先行（任务记录「呈现整合方案」(a)–(e)）：逐实例姿态承载取候选 B「每实例动态顶点缓冲」（否 A 按实例建渲染器〔纹理与管线对象 N 份〕／C 实例属性 GPU 蒙皮〔须改公共渲染路径、失去位级锚〕／D 合并大缓冲〔压实簿记〕）；`now`＝呈现帧入口时间戳 `FrameInput::ts_ms`、装载钟策略 `LoadClock::{AtAttach, Fixed}`；菜单路径 `Model3dRenderer` 公共渲染面零改动——未触发任务书「须改公共渲染路径且波及菜单像素面须先报」条款。
- **落码**：`world_runtime/unit_attrs/mod.rs` `take_anim_requests`（只取走 `AnimRequest` 一族、保序，其余事件族原序留队）；新 `world_runtime/unit_anim/present.rs`（`UnitAnimHost`＝进程一份：`UnitAnimGlobals`＋逐实例 `UnitAnimInstance`＋挂接前请求的有界暂存〔2 步〕；挂接＝建精灵 S8.1–S8.2；`step`＝对账挂接→取用施加→逐实例 `draw(now)`；`birth_stand` 显式选路入口；`request` 通用模型级入口）；`unit_anim/mod.rs` 增只读面 `render_sample_input`；`render/entity_render.rs` `skin_pose`（契约 7 蒙皮核自 `snapshot_ctx` 原样抽出，逐位不变）；新 `render/model3d/instance_pose.rs`（`pose_vertex_bytes`／`draw_pose_instance`／`POSE_VERTEX_STRIDE`；`model3d.rs` 只加两行声明）；`render/frame3d.rs` `PoseRef`／`encode_frame_posed`／`render_frame_posed`（每渲染器实例分两段：无姿态件在前、有姿态件在后；`poses` 空则命令流不变）；`render/world_scene.rs` 增 `draw_instances`／`instance_of`／`model_face`／`renderer_of_model` 访问器＋新 `render/world_scene/pose.rs`（`UnitPoseLayer`＝场景＋GPU 面＋活性集快照＋边界队列→姿态缓冲表，按实体复用、帧戳回收）；`world_entry/drive.rs` 增 `unit_attrs_mut()` 访问器（文件面外，已披露）；`bin/game_client/{windowed,headless}.rs` 仅接线行（headless PRESENTED 行增 `unit_poses=N`）。`script_runtime/**`、`render/anima/**`、`glue/seqreq.rs`、`tests/battle_unit_anim_e0332.rs` 零触碰。
- **本窗自纠（测试抓出）**：c6 首跑红「now=103033 无采样输入」——R100 `sample_input` 读请求环侧序列字，回绕／弹头帧（序列字回置 0xfffe）返回空，直接用于呈现则每次循环回绕丢一帧；G 节 `sw=fffe` 帧行 `idx` 仍为旧序列号（动画对象 `[+0x58]` 态字节）⇒ 增 `render_sample_input`（`AnimClock.seq` 域），登记新观察 17（推断级）。c7 着色开反证臂撤除：`set_scene_shading` 对无法线合成网格 panic（`render/model3d/shading.rs`，既有产品行为），姿态面对着色开渲染器不产姿态字节。
- **有意口径（工程承载声明，不猜值）**：`now` 取呈现帧入口时间戳（引擎显式时间槽 `[0x6fbe3d70]` 写站时序未取证＝未决 4，宿主 API 保持显式输入形）；装载钟缺省 `AtAttach`（首绘 dt=0）；推进序＝句柄升序、不可见实例照常推进（均非引擎时序断言）；挂接前请求有界暂存、媒体缺席／已移除请求取走即弃（≙漏斗 `FUN_6f6a0ae0`）；暂停⇒全局冻结不接（`FUN_6f77a400` 调用方未取证）；实例路对局宿主矩阵段与带基不动（未决 6）。
- **未接／拒接（沿留）**：行走↔站立切换的触发（kind 8 事件面、`cur` 语义——`SwitchInputs` 仍显式输入，不拿产品订单态冒充）；死亡·腐朽·消散四站生命周期调用点（`FUN_6f672d60` 条件未逐）；出生站立两路的运行期选择条件（S8.23／S8.30——只留 `birth_stand` 显式入口，不自动调用）；换模型（场景无换模型路径）；保持门登记方、精灵旗标 0x4000000 与 animProps 装载来源、深队列等未执行向量、首帧 delta；对局宿主矩阵与带基的单位位置／朝向／缩放对拍。**产品侧既有承载登记（非本刀面）**：边界事件队列其余族在 `crates/war3/src/` 内仍零读者零清理方（生产长局只增不减，归账目窗／整合窗）；`WorldModelsGpu` 仅视图格式变化时重建、首帧后装载的模型无渲染器（既有）；隐藏精灵推进语义未取证。
- **验收（隔离树取数；预期值只取在档契约）**：新套件 `battle_unit_anim_integrate_e0332` **12/12**（证据身份＋取用面＋挂接＝建精灵＋媒体同源＋G1–G11 逐帧经宿主请求入口／经脚本 native 两路＋请求次序・暂存・弃件＋出生站立显式入口＋姿态字节逐位＝`snapshot_at`＋逐实例姿态帧字节＝菜单采样核帧＋两段实例序＋Booty Bay 真场景姿态层随活性集）；先红后绿（红＝实现前 35 处编译错）；同域定向两基——基 A **60 个二进制 413 过／e0307 既有红 1**（任务书 27 个点名 ∪ 8 个必跑 ∪ 在库 `menu_*`／`game_client_*` 38 件 ∪ 新套件的并集；对开工 HEAD 纯隔离树基线 59 个 401／1 逐二进制差＝仅新套件）、基 B **61 个二进制 420 过／2 红**（并入新入库的 `menu_editbox_caret_e0315`〔8 过〕；对基 A 逐二进制差＝该件＋`evidence_index_format` 1 例——本窗换基时隔离树非 crates 文件未同步完整的环境红〔索引取自新 HEAD 而 `e0334.md` 详情档未入树〕，补齐后单独复跑 5/5）；红＝`menu_panel_alpha_fix_e0307::warp_top_right_panel_parts_render_nonzero_at_stand` part#9 2991≠2990，照实留红；停点表 `stops.tsv`×4 与 `stopmap_aggregate.tsv` 两基均对纯 HEAD 基线逐字节相同（61 件中差仅墙钟列与输出目录名）；`cargo check --workspace --all-targets` 两基零错；13 个触及文件单文件 `rustfmt --check` 全过、行尾形保持；本窗新增行 clippy 零命中（触及文件内既有告警 3 处为 HEAD 旧代码行）。R100 套件 `battle_unit_anim_e0332` 19/19 逐位不变；审计零变化（零 native 改动）。
- **验证口径**：2026-12-05 用户令「多窗口开发不要全量跑」——**全量未跑**（`./war3rs.ps1 test`／`build`、`cargo test --workspace`），归收班/验收级；日志 `.local/uanim2-20261205/` 不入库。
## R105（2026-12-05 INPUT-EV2 纯取证窗：E-0335 增补——能力类基座 CAbilityButton 与事件臂对拍合同／泵侧注册链〔负结论推翻〕／键布局／拾取·光标内层／选集 ctor 全清单〔勘误候选④ 翻回案〕；零码、零 REA job、零 War3.exe 启动/attach）

- **号位说明**：R105 顺延自 R104（UANIM-2）；收班前已做 **R103 双节去重**（两节逐行相同→删后节；保留节头改「## R103（2026-12-05 INPUT-EV 纯取证窗：对局输入与命令链取证班——E-0335 新登；零码、零 REA job、零 War3.exe 启动/attach）」，节内文字未动）。任务记录 `.zcode/plans/battle-input-ev2-20261205.md`（开工基 `e4eac14d`，收班 HEAD 前移至 `8d5d77ab` 后换基重建 blob）。
- **Q1**：CAbilityButton＝92 能力派生类公共基座（vt=0x6f997a60 210 槽；92 站 C7 06 基写）；事件臂 slot3=0x6f4065e0＝[事件+8] 对拍 [vt+0x308]/[+0x318] 取值器（基实现=0xd0142 哨兵，uc_emu32 过）→+0x330/334→+0x338/33c 基体＝+0x20&0x80 双态锁存＋禁用支 COrderImm(0x6f673200)→0x6f674540 直发；派发合同＝走查体 0x6f056340 写 [事件+8]=节点+0xc 再 call slot3；刷新侧=0x6f358b10→0x6f34ed40（可选/可见门→FindButton→0x6f3afe40 刷按钮）；键事件布局=[+8] 码、[+0x10] 键值（CButtonFrame 槽3 定谳）；CCommandButton vt=0x6f98f6a8 29 槽（vt[12]→[+0x190] rec→0x6f3afe40 路）。
- **Q2（负结论推翻）**：e0335「全镜像 dword 扫零」勘误——四外层体各 2 站全 B8 形；FUN_6f6a05c0＝15 连注册体（0xa0000|0x10..0x1e→执行体，←0x6f1cd125）、FUN_6f6a04e0＝注销体（←0x6f1c2154）；注册=0x6f3119c0 建包装观察者（vt=0x6f986ff4；slot3=0x6f30fee0 thunk：edx=[+0x18]、call [+0x14]，真字节过）；fire 终端=观察者对 vt+0x10；E-0262 SEND_PATHS（0x16..0x1c）对面＝同码接收侧表；命令对象布局 {+0x15 槽、+0x18 旗标、+0x1c 订单 id、+0x28/2c 坐标}。
- **Q3/Q4**：聊天 handler=0x6f3515c0（[+0x15] 槽、[+0x18] 串）；CCommandBar 光标读法 0x6f399560/0x6f3995d0＝句柄对→'lga+'→[obj+0x54]；FUN_6f37a620＝点选拾取谓词（vt+0xe0 投影→dist² 对 [this+0x90/94]→0x6f374a30 排序→0x6f881240/比较器 0x6f373160）；FUN_6f366950＝光标判定前置门（拖拽零尺寸∧y<0.577f→0x6f0a19d0→0x6f3655d0）。
- **Q5（勘误候选④ 翻回案）**：CSelectionWar3 ctor=0x6f26ed70 全字段清单（+0x0c=~&+8 哨兵组、双 TSHashTable +0x14/+0xdc、+0x1b0.. 哨兵组、**+0x1bc..+0x1e0 内嵌 CUnitSet（[+0x1c4]=0x6f970764）**）；CUnitSet 双形态（内嵌＋独立 ctor）；E-0262 事实② 原文维持。
- 探针 `probe_e0335b_input_ev2.py` 58 PASS/0 FAIL 双跑同哈希（`ab72840ce2d3dc30f5b6796c6f4ddc92d80929d21fd20f5e3db6bc94e85cb2ef`）；零 REA job、零 War3.exe、零 crates/；全量未跑（多窗口令，本窗只跑 evidence_index_format）。
- **沿留移交**：①92 派生类 +0x340 覆写体（逐能力动作）与「UI 点击→触发码事件注入站」；②热键字符→按钮触发码换算站＋聊天/消息帧互斥门写方；③slot5 链各模式注册次序与 [0x6fbb9d8c] 常驻目标注册时机；④CUnitSet 独立 ctor 全清单与布局；⑤fire 终端观察者对（this+4/this+0x10）对象的构造方与身份。

## R106（2026-12-05 HUD-W 纯消费写码窗：E-0333 落码契约 H1–H21 落码——资源条读数链·刷新链·联盟槽·四态背板·悬停（A 段 H1–H9）＋小地图换算纯核（B 段 H10–H15）＋肖像·信息条纯核（C 段 H16–H21）；零 REA job、零新 E-ID、零 War3.exe 启动/attach）

- **号位说明**：台账号位 R106 顺延自 R105（INPUT-EV2，`3c8a86f4`）；追加前重读末节——期间 HUD-EV2 纯取证班先落 **R107（`3466dde8`）**，本节按号位插于 R107 节之前（R107 节文字不动）。任务记录 `.zcode/plans/battle-hud-consume-20261205.md`（开工基 `94438d9a`；收班前 HEAD 两次前移——隔离树重归档到 `8d5d77ab`、再重归档到 `ee0e669a` 取数：其间 HUD-EV2 纯文档、M-TEXT2-W `ccf5be0c` 改 `render/frameui`／`font`／`glue`／`menuflow` 面，与本窗文件面零交集）。与 UANIM-2／INPUT-EV2／菜单缺陷窗文件面零交集。
- **范围**：承接 R102（HUD-EV）移交的落码契约 H1–H21 全量消费；三段同窗落码、合为一刀提交（新套件与声明行三段共用）。纯消费零新 job；六探针与六摘要零改动（六摘要 LF 归一 sha256 身份钉进套件）。同日先落的 E-0333 增补（R107）契约 C1–C6 不在本窗任务书内——未消费，见「未接／拒接」。
- **落码**：A 段＝新 `game_hud/resources/{read_chain,food_cap,upkeep,stations,chain,alliance,hover}.rs`＋新 `game_hud/backdrop/{four_state,text_color}.rs`（格读数链／食物上限／维护阈值表·档位·文案查表链〔零键名串〕／四读数站／发射→绑定→分发→刷新与首 tick 布防／联盟槽 setter·钳制臂·复位·清零／状态位写方与四态背板选板／文本帧状态色／盖悬停）；接线 `game_hud/resources.rs`（声明＋K1／K3 产品注记）、`game_hud/backdrop.rs`／`game_hud.rs`（声明行＋旧读法句勘注）、`bin/game_client/session_hud.rs`（腿二门＝OBSERVER 格；腿三判据改本机槽 state 0 原值读＋工程判据，`HudWiringReport` 增 `result_code`、结构化行 `HUD-WIRING` 读数段增 `observer=on|off|n/a` 并增 `result=` 段）。B 段＝新 `game_hud/minimap.rs`（矩阵乘／向量变换／点累加、世界→像素＋ping 钳制、(u,v)→世界、视口四角、alpha 脉冲、拖拽事件块、ctor 渐变表；113 条字节钉）。C 段＝新 `game_hud/portrait.rs`（软浮点三原语原样再导出 `world_runtime::softfloat`、生命比例「安全除」非 IEEE、HP 文本色段、肖像 SetUnit 流程模型、Detail 索引／切换、外观定义查表复用 `attack_tail_slots::FourccUiDefCache`；89 条字节钉＋18 E8 调用站＋28 指令内常量）。`world_runtime/misc_ui_flow/world_aux.rs`（PingMinimap 衔接点）未动。
- **本窗自纠（测试抓出）**：C 段 SetUnit 重装段漏记门取帧 op（存 wrapper 后先 `FUN_6f0a3300(this)`）——h18 调用序测试红后补齐；h16 偏差环不等组数 504≠502——探针 `mx`／`life` 为未收窄双精度、IEEE 参照为有理数精确商单次舍入，按 f32 转录致差，改按探针读法后吻合；测试侧摘要解析锚五处取错 token（锚尾含 `0x`／键内嵌 `FUN_`／static 同名行不唯一）逐处改锚。收班前 HEAD 落同日增补（R107）后，产品码与套件里被其过时化的十处注释（「键名未取证」「`'lga+'` 语义未证」「行选择子上游未证」「tooltip 构建体内部未证」）改成「增补已取证、本窗未消费」——注释与一条断言消息，行为零改动。
- **有意口径（工程承载声明，不猜值）**：H3 红线——行为码零键名字符串（四键位枚举 `TextKey`＋查表闭包；套件源码红线断言）；H16 红线——`life_frac` 无 IEEE `/`；屏上发射阻塞分支零 quad 零帧（小地图绘制管线／肖像装载链与条几何／tooltip 构建体／资源条文本帧承载）；行选择子与两源 A／B、本机槽与观察槽、矩阵与像素界、类型键与模型帧句柄均显式输入；契约句与摘要向量两处张力取向量（档位等值边界、两源合成规则）；结果码腿三投影判据＝工程判据（投影时机未证 E-0209 未决①）。
- **未接／拒接（沿留）**：屏上文本发射（资源条四文本帧承载与格式文本写站 `FUN_6f0c1020` 契约缺）；**E-0333 增补（R107）契约 C1–C6 与勘误候选 K6／K7 本窗未消费**——四把本地化键名与查表两串表（C2；接入须同步改套件源码红线断言）／tooltip 构建体 `FUN_6f3ac2c0` 内部（C1／C3）／小地图基矩阵构建与点击·相机移动体（C4–C5）／肖像装载链与 `'lga+'` 解析体（C6）；仍无证据＝小地图 u／v 产生方・`FUN_6f0d2370`・Draw 调用序执行台・绘制管线语义、肖像文本刷新门与条几何・变体查询体・SetUnit `+0x260` 忙位写方；E-0333 §13 显隐臂／§14 对话框刷新（已证未入契约）；OBSERVER 格 state 11 未入 `session_hud::CONSUMED_STATES`、`tick_exec::verdict_cell` 接线归 E-0255 归属窗；地图侧 `FoodCeiling` 列表／`UpkeepUsage` 解析面缺口与 `economy::food_ceiling` 两模型并存归 economy 归属窗；E-0255 增补A 锚 `AGILE_RESULT_CELL_OFF=0x0` 与状态格公式的张力（产品常量未改，归 E-0255 归属窗）；勘误候选 K1–K5 他档原文未改（处置表见 `e0333.md` 消费注记）。
- **验收（隔离树取数＝`git archive ee0e669a`＋本窗文件；预期值全自六摘要机械解析）**：新套件 `battle_hud_e0333` **28/28**（A 14＋B 7＋C 7；三段各自先红后绿——红＝实现前编译错，C 段另有 h16／h18 断言红）；定向回归——任务书点名 17 件全过（16 件批跑＋`native_coverage_audit_e0211` 单跑）＋grep 差集 3 件（economy_harvest_e0256_e0258／entry_cmdqueue_e0231／world_read_units_e0253）＝20 个二进制 **159 过／0 红**、审计 **15 过**；审计两表前后逐行相同（55 行）且对开工基 `94438d9a` 基线表相同；lib `game_hud::` 19 过；`cargo check --workspace --all-targets` 零错；`evidence_index_format` 对本窗 EVIDENCE.md blob 5/5；17 个触及文件单文件 rustfmt 全净、行尾字节核过，rustdoc 内链与 clippy 在本窗新增行零命中（可选门，不在仓门禁内）；`tests/game_hud_session_e0255.rs` 被推翻锚三处改注后 6/6。
- **验证口径**：2026-12-05 用户令「多窗口开发不要全量跑」——**全量未跑**（`./war3rs.ps1 test`／`build`、`cargo test --workspace`），归收班/验收级；日志 `.local/hud-w-20261205/` 不入库。

## R107（2026-12-05/06 HUD-EV2 纯取证窗：E-0333 增补——未决④⑤⑥收窄：tooltip 构建体与四把维护键名 UPKEEP_NONE/LOW/HIGH/HIGH%d（键值原文＝GlobalStrings.fdf/InfoPanelStrings.fdf，War3Patch 生效档）／小地图基矩阵五项式与合成段乘序（勘误候选 K6）／点击体与相机移动体／肖像装载链九步与 'lga+' 句柄解析域／信息面板五站索引 5/6/3/2/1／选择→脏链 30 源与帧回调表消费＋⑦运行期取值配方；零码、零 REA job、零 War3.exe 启动/attach）

- 号位说明：R107 顺延自 R106（HUD-W）；任务书点名的 R103 双节去重已由 INPUT-EV2（`3c8a86f4`）完成，本窗照实不动。任务记录 `.zcode/plans/battle-hud-ev2-20261205.md`（开工基 `e4eac14d`、落库基 `a9e3daa7`；期间 INPUT-EV2/UANIM-2 收班/HUD-W 等笔与本窗文件面零交集）。
- Q-C：tooltip `FUN_6f3ac2c0` 四盖分派（+0x134/138/13c/140）与三分支格式（"%s %d"/"%s %d%%"/"%s %s%d/%d%s"｜CFFFF0000…|R）＋维护逐档环（min(上限,阈值)＝0/−1/与前一档同值即停；带起点=前一档+1；税率 `FUN_6f02a9e0/6f02aaf0`（UpkeepGoldTax/UpkeepLumberTax 十元缓存）×`[0x6fbb8248]`）＋尾段 `FUN_6f3b3f40` 七栈参（空串⇒NULL 行）；**四把键名＝UPKEEP_NONE/UPKEEP_LOW/UPKEEP_HIGH/UPKEEP_HIGH%d（档−2 构造，回退 UPKEEP_HIGH+" %d"）**，查表＝`FUN_6f090b00` A(`0x6fbb9cd4`，profile 'FrameDef' 域)/B(`0x6fbb9cac`，FrameDef.toc 装载器 `FUN_6f066590`) 回退；广播体另两宿主＝回放观察槽切换体 `FUN_6f356f30` 与 CGameUI+0x3cc 转发 `FUN_6f359b30`；行选择子写方上游＝启动链 `FUN_6f0297d0→6f027fb0→6f029470`（'.w3g' 回放检测→源序号）；观察者路键名＝`FUN_6f24a890`（l10n PLAYER＋" %d" 惰建名）。
- Q-A：基矩阵 `FUN_6f0d3340`＝`FUN_6f1a85a0` 五项式（f）→`FUN_6f1a9110`（基×1/f，基构建体 `FUN_6f1a8330`）；合成段乘序字节级定谳（`M(+0x72c)=M(+0x6e4)×(M(+0x6c0)×M(+0x678))` 等；**K6＝M(+0x798)=S×M(+0x708)**）；点击体（左键→世界点选取＋刷新原语 63 站）与相机移动体（0x10065→PanCameraTo／0x50064→尾跳 6f3a54f0）执行台对拍；事件构造体 `FUN_6f383100/383130` 定位。沿留＝u,v 产生方与派发者、`FUN_6f0d2370` 转录、Draw 调用序执行台。
- Q-B：装载链 `FUN_6f3b2ce0` 九步（mgr→SPN 链→6f33def0→TeamColor(−1)→存入→释放）执行台对拍；**'lga+'＝句柄系统类型标签域**（`FUN_6f037350`＝`[0x6fbe40a8]` 池双表解析，条目 +0x18＝标签槽，七例对拍）；三字段域归属（+0x20 状态域/+0x5c&0x100 抑制域/+0x20≠0 门）；相机通道 6/5 回调（`FUN_6f18ead0(obj,6/5)`）；`FUN_6f3ad030`＝Detail 分派体（五站索引 5/6/3/2/1）；选择→脏链＝`FUN_6f354fc0` 30 源→`FUN_6f352bf0`（帧回调表 0x6f98c418 注册）→`FUN_6f34e780`；图标 Update 各 3 站。沿留＝肖像条几何/变体查询体/+0x260 忙位。
- 探针：`probe_e0333{c,a,b}_*_{static,emu}.py` 六件合计 295/295，摘要双跑同哈希、--check 逐字节一致；E-0333 行增补 token、e0333.md 增补（HUD-EV2）节、TRACKS 三处。
- 验证口径：`evidence_index_format` 主目录直跑（守卫只读 docs/，不受他窗在途 lib 改动影响；首跑增补单段 52 字>50 红→缩 40 字后 5/5 绿，提交前后两态与 HEAD 叠 M-TEXT-2 后共三跑均绿）；**全量未跑**（多窗口令）。零 REA job、零 War3.exe、零 crates/。

## R108（2026-12-05/06 UANIM-EV2 纯取证窗：E-0336 新登＋E-0332 增补——精灵事件机制与单位动画行为触发：kind7+8 派发泵＝每帧 Draw〔触发时机定谳〕／事件对象族与一次性登记·槽1 回写 vs 槽2 不回写／生命周期四站消息条件／出生站立两路／速度门读出域／深队列环尾判据·bit12 换头保队等未决向量定谳／E-0332 观察 11–17 定谳；零码、零 REA job、零 War3.exe 启动/attach）

- **号位说明**：E-ID 取 E-0336（建档前核 `git show HEAD:docs/EVIDENCE.md` 末行＝E-0335、`docs/evidence/` 无同号未跟踪件；同批 HUD-EV2／INPUT-EV2 均未占用预占号）；台账号位 R108 顺延自 R107（追加前重读末节）。任务书点名的 R103 双节去重已由 INPUT-EV2（`3c8a86f4`）先行完成——照实不动。任务记录 `.zcode/plans/battle-unit-anim-ev2-20261205.md`（开工基 `8d5d77ab`）。
- **范围**：承接 E-0332 未决 1／2／3／5／6／8 与消费注记新观察 11–17（R98 交付、R100／R104 两窗消费移交）。查库先行：E-0332 全文、E-0265／E-0299／E-0302／E-0306／E-0318／E-0264／E-0276 引用不重取；E-0333 增补（HUD-EV2）的 'lga+' 句柄域（FUN_6f037350）只引不重取。
- **取证（读数全在 `evidence/summaries/e0332b-unitanim-ev2-emu.txt`，探针 `probe_e0332b_unitanim_ev2_emu.py` 41/41、--write 双跑同 sha256 `be070507…`、--check 一致）**：①事件对象族＝精灵内联 0x20 步结构×9（ctor `FUN_6f180800` 注册表 `[精灵+0x10][kind*4]`：kind0–7 旗字节 0〔kind0=1〕、**kind8←S+0x1b4 旗 2**、cur 初值 −1）；登记 FUN_6f18edb0→ecd0（bit4）、派发 FUN_6f18ea90→e700／FUN_6f18ead0→e5d0（旗&2→槽8 不回写／槽4 经 setter 回写；一次性 bit4 自清）。②**触发泵定谳＝每帧 Draw 的 kind7＋kind8 成对派发**（绘制入口 FUN_6f182300/FUN_6f1820c0 各两分支、菜单路 FUN_6f0a44a0、胶合 FUN_6f2d8110/6f2d8390、FUN_6f76f9b0 倒序；kind0/2/4 走 eab0/ea70 族；kind5 唯一站∈零引用体）。③三宿主登记（FUN_6f653220／CUnit vt+0x1ac＝FUN_6f66c930／vt+0x40＝FUN_6f673c30）＝速度比较习语选 stand_cb（相等）或 walk_cb（不等）＋FUN_6f677d50 kind7 走速查询注册（速度不等→FUN_6f67f270 混合形／等→FUN_6f67f1e0）。④**ucomiss+lahf+test ah,0x44+jp/jnp＝「相等性」判定**（jp＝有序且不等）——跨站点习语定谳。⑤速度门读出域＝FUN_6f03d9f0 位级 +0x02800000＝**原始×32**（[+0xc0] 存储域 ÷32）、有效原始阈 2^−5；分量门 0.15f/0.01f 原始域；FUN_6f64c650＝swim(0x3c) 标签同步；FUN_6f677dd0＝cur 暂写主标签＋旗 0x1000 重发＋复原。⑥生命周期四站＝消息分派体 FUN_6f672d60（选择子表 0x6f67304c×跳转表 0x6f672fe8）：0xD0155→(1,0,1) 无守卫、0xD0158→[0x5c]&0x200 门＋加 flesh＋(2,0,0)＋置 0x400、0xD0159→撤 flesh＋(2,0,0)＋清 0x400 置 0x800、0xD015B→(3,0,1)；发送方＝FUN_6f65ab50 死亡转移体（[0x5c]&0xc00 门）＋vt+0x1ac 复位广播扫射。⑦出生站立两路（FUN_6f66b7b0）＝(0,0x200,1) 返回时长 **≠0→+0x90(4,0,1)／==0→+0x8c(4,0x200,1)**；S8.30 选择量＝DestructableRestoreLife 的 birth 布尔。⑧未决向量全闭：深队列判据＝入队前环尾记录循环性（勘误候选 9 定谳）；**bit12＝换队头内容尾保留／无 bit12＝截深 1（E-0332 fact ④ 括注读反修正）**；按索引体 edx=idx 排队路；CAnim 旗 0x10 保存/恢复两体（[+0x98]→内体，0x80 门）。⑨旗 0x4000000 写方＝FUN_6f2ce650×3/6f2edd80（胶合）＋FUN_6f6a1250（单位域经 CUnit vt+0x80＝FUN_6f67c4d0）；animProps 列名只被访问体引用（+0x100/+0x104 硬编码）——**FUN_6f338420/6f338a20 点名错认更正**（BuffArt/Builds 族）；FUN_6f77a400 零引用＝「暂停⇒全局冻结」通道静态休眠。⑩E-0332 观察 11–17 全定谳（OR 不写回／I1 行 [5]／'Stand - 2' 向量 [4,4,4] 真字节钩捕获／B7 串尾／S8 提升址 pins／回绕帧采样序列域＝动画对象 [+0x58]，R104 render_sample_input 正确）；vt[0x98]／FUN_6f67f170 归属修正／FUN_6f67c4d0 置旗门；Q5 宿主矩阵段钉值＋GEOA 三条入口指针回填 e0264.md；Q6 四站语义钉值级。
- **验收**：探针＋摘要见上；负结论双通道（FUN_6f77a400＝E8/E9＋dword、kind5 唯一站宿主零引用、FUN_6f67f1e0/270 非直调引用恰 2）；`cargo test -p war3 --test evidence_index_format` 5/5（本班增量上）；全量未跑（多窗口令）。
- **未决（移交）**：'lga+' 记录 +0xc0/+0xc4 写方；CUnit vt+0x40/+0x1ac/+0x80 运行期调用节奏（一次性登记再武装）；kind7 出参在带渲染体的消费与 [unit+0x300/0x2f8/0x2fc] 写方；未决 4／7 仅运行期；Q6 余站与 FUN_6f3a77b0 死代码来源；vt 槽 28（保持门）单位侧虚调面。
- **账目**：`docs/evidence/e0336.md` 新建＋`docs/EVIDENCE.md` E-0336 行（计数 334）＋E-0332 行增补 token＋`docs/evidence/e0332.md` 增补（UANIM-EV2）节＋`docs/evidence/e0264.md` 指针段＋`docs/TRACKS.md` 三处（TR-BATTLE ⓪ 挂号／台账末节索引对局行 R108／前沿句 ⓪ 插入）＋本节；零 crates/。
## R109（2026-12-06 ATTRPUB-W 纯消费写码窗：E-0264 增补⑥ 属性提供者发布体落码——门序双体纯核＋kill_unit 死亡退订衔接〔只退订不清值，翻案落产品〕；零 REA job、零新 E-ID、零 War3.exe 启动/attach）

- 落码：`world_runtime/unit_attrs/provider_publish.rs` 新子模块（`publish_life`/`publish_mana` 同构门序核＋`AttrPublishEnv` 四原语 trait〔退订 FUN_6f3c64f0／推送 FUN_6f045670／建节点 FUN_6f03af40・FUN_6f404e60；FUN_6f0454d0 容器表登记归建节点体内未取证〕＋`death_unsubscribe` 衔接）；`mod.rs` 增 UnitAttrRecord +0xb4/+0xd8 句柄字段；`state.rs` kill_unit 只加衔接行。§3 九例机械对拍：死亡位退订＋句柄清零（hp-dead 钉＝发布体自身清零）／生命侧 0x40∧符号位／法力侧上限输入形（FUN_6f03ae60 调用方先读）／句柄非零推送 ECX=句柄值本身／零→建节点存回（8 跑＋形例＝摘要 6＋3；落点 5 退订/1 推送/2 建节点）。
- 产品核对：无「死亡清零」既有行为（值域不在 unit_attrs；death.rs 七步模型无两站；regen.rs 同址异义不改）——零行为改动纯追加；UPRES-W 消费注记三沿留「⑥不在本刀」由本刀闭。
- 验证：`battle_attrpub_e0264` 15/15＋同域定向 15 二进制 195/0〔合计 200/0〕，清单见 e0264.md 消费注记四；`cargo check --workspace --all-targets` 零错；单文件 rustfmt --edition 2021；隔离树＝git archive HEAD＋本窗文件面＋testdata Junction、独立 target；**全量未跑（多窗口令）**。
- 沿留：容器表与句柄解析本体、0x40 位与符号语义命名、法力值 int 原读、悬空句柄、消费方接线（详见 e0264.md 消费注记四）。


## R110（2026-12-06 INPUT-W 纯消费写码窗：E-0335＋INPUT-EV2 增补六件落码——鼠标/键路由分档·世界帧输入态机·模式族与框选信号·能力按钮事件臂与派发合同·命令分发注册链·拾取谓词与光标前置门＋四布局锚；新套件 battle_input_e0335 10/10；零 REA job、零新 E-ID、零 War3.exe 启动/attach）

- **号位说明**：R110 顺延自 R109（ATTRPUB-W，`f240f54c`——本刀开工时台账末节 R108，编码期间 ATTRPUB-W 落库 R109，核号守卫拦截后顺延）；追加前重读末节与核号（R110 零占用才落）。任务记录 `.zcode/plans/battle-input-consume-20261206.md`。
- **范围**：任务书六件（a–f）全落。权威契约＝e0335.md 全文＋INPUT-EV2 增补节；验收向量＝两摘要（54/58 断言，sha256 身份钉）＋两探针源机械解析（15 项 expect 字典／基类八槽族／包装六槽／字节门六处／阈值位型）；raw 复用面＝E-0162 e162a＋E-0244 job b（FUN_6f09b490 体＋helper 族 14 体——臂级逐句转录与目标链裁定）。
- **落码**：新 `game_input/{router_arms,worldframe,modes,ability_button,cmd_dispatch,pickup,layout_anchors}.rs` 七子模块＋`game_input.rs` 挂载与 re-export 行；bin 接线＝零改动（纯核模型，宿主入口归下一刀）；既有套件零改锚。
- **勘误处置**：E-0244 事实③ 三级目标序「80→8c→90」经本班 raw 复用件（job b 四 helper 体逐字）裁定＝嵌套 if 误读，生效序＝80＞90＞8c（E-0335 口径维持；E-0244 归属窗勘正）；glue::mousehit TargetChain 序同波及（菜单线不碰只登记）。
- **验收**（隔离树基 `d968a28c`＋本窗 9 文件、独立 target）：新套件 `battle_input_e0335` **10/10**；lib game_input **49/49**；同域定向回归 **25 套件 228 测试 0 红**（点名 16＋grep 补全 9 逐项勾对）；`cargo check --workspace --all-targets` 零错；rustfmt 单文件；**全量未跑（多窗口令）**。
- **沿留**：92 派生类 +0x340/+0x344 覆写体与注入站／热键字符→触发码换算站与聊天互斥门写方／slot5 链注册序／[0x6fbb9d8c] 时机／fire 终端观察者对构造方／FUN_6f373c00 逐句／FUN_6f366950 深判内层与比较器体／广播臂子链构建写方。
- **账目**：e0335.md 消费注记（INPUT-W）＋EVIDENCE E-0335 行（开发列落码待验＋增补 token）＋TRACKS 三处（TR-BATTLE ⓪／台账末节索引对局行 R109／前沿句 ⓪）＋本节；零 crates/ 外文件。

## R111（2026-12-06 HUD-W2 纯消费写码窗：E-0333 增补（HUD-EV2，R107）落码契约 C1–C6 与勘误候选 K6/K7 消费——tooltip 四盖构建体·维护文案真键名接入（H3 源码红线解除改正面断言）·观察者路玩家名惰建·小地图基矩阵五项式与合成段乘序〔K6〕·点击体/相机移动体·肖像装载链九步与 'lga+' 池双表解析·相机通道回调·选择→脏链；零 REA job、零新 E-ID、零 War3.exe 启动/attach）

- **落码**：新 `game_hud/resources/{tooltip_keys,tooltip}.rs`＋`game_hud/minimap/base_matrix.rs`＋`game_hud/portrait/{load_chain,handle_pool}.rs` 五子模块；接线＝`resources.rs`/`minimap.rs`/`portrait.rs` 声明行与增补取证后的过时注释改注、`upkeep.rs`/`stations.rs` 键名面句改注；`bin/game_client/session_hud.rs` 零改动（屏上帧承载仍缺——无接线点，任务记录披露）。新套件 `tests/battle_hud_e0333b`（12 测：预期值全自增补三摘要＋static §6 语料行＋探针源字面清单机械解析；字节钉＝整函数 58 域 sha256＋引证站 104＋Detail 五 push＋S 乘数 256.0＋33 串逐字节＋UPKEEP_OBSERVING 零命中＋E8/dword 引用普查）；`battle_hud_e0333.rs` 只改被 C2 过时化的红线断言（改「键名恰为 C2 四键族」正面断言，逐处注明依据）与头注。
- **C2 查表序对拍**：`glue::getstr::GetStringTables`（主表 0x6fbb9cd4 优先〔miss/值空〕→回退表 0x6fbb9cac）与增补 A→B 同表同序——只消费不改 glue，套件文本逐值对拍；A/B 串表内容归属＝E-0246 未决②维持（两域显式输入）。**`FUN_6f037350` 负路槽值措辞定谳**：增补「负路槽==−2 ⇒ 0」指汇编 je/jne 极性，行为面两路同向（槽≠−2 ⇒ 0）——47 条钉体本地逐句解码复核，套件加 emu 未覆盖注例。
- **K6 处置**：合成段乘序＝乘序式与操作数链 19 站字节钉（`M(+0x798)=S×M(+0x708)` 勘正面落模型），无执行台向量不造预期值；**C4 有意口径**：`FUN_6f1a8330` 基构建体体未转录＝显式输入，emu §2 整链首元向量在档不复现（登记）。
- **验收**（隔离树基 `62c27715`＋本窗文件、独立 target、testdata junction）：新套件 `battle_hud_e0333b` **12/12**；`battle_hud_e0333` **28/28**（红线改写后）；lib `game_hud::` **19/19**；任务书点名回归 20 套件＋grep 补全逐项勾对、`native_coverage_audit_e0211` 单跑与纯 HEAD 基线表逐行对照、`evidence_index_format`；`cargo check --workspace --all-targets` 零错；rustfmt 单文件＋行尾按字节核。**全量未跑（多窗口令）**。
- **账目**：e0333.md 消费注记二（HUD-W2）＋EVIDENCE E-0333 行开发列＋台账本节＋TRACKS 四处＋matrix 对局 HUD 行；README 对局线无现成句未动（登记）；共享文档自 HEAD blob 重建差量提交，未卷入他窗在途件。
## R112（2026-12-06 BOOLEXPR-EV2 纯取证窗：E-0211 增补Z-2——沿留⑤⑥⑦闭＋沿留③收窄＋消费注记Z U2/U3 与消费注记Z-2 B-新①② 定谳＋臂内 fire 槽3 定源·写监视名查 U-VE-1/U-VE-2·槽8 转调；断电接手第三会话收口；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零 crates/）

- **承接**：增补Z（R97）沿留①–⑧＋消费注记Z（R99）未接 U2/U3＋消费注记Z-2（R101）未决 B-新①②/披露④⑤。通道＝零桥 uc_emu32 真字节执行台（`probe_e0211_boolexpr_ev2_emu.py`，前任两会话在途件 65/69，本会话定谳四败项后收口）。
- **定谳**（详 e0211.md 增补Z-2 各节）：①解析核 code==0 无零特判＝照建非空 CFilterFunc＋空码叶求值＝栈残留继承（U2 定谳，沿留⑤闭）；②折算环＝条件表活走查非快照（臂内头插/删未访/删自身/整表清四向真字节即时生效，U3 定谳，沿留⑦闭）；③力核＝活下标＋逐迭代活读过滤指针、ForForce＝活掩码位、组走查＝调用时快照＋句柄表 −2 活门＋回调 0 断走（B-新①）；④ForceEnumPlayers 门序＝力借用先于过滤借用（B-新② 字节定谳）；⑤分发站压槽 2/4/5/6 不压 3、槽 3 仅激发核与 PEVT 通知压 ⇒ 臂内 fire 目标 GetTriggerPlayer=0（产品审计拒面定源）；⑥比较核六 op 跳表＋双 ε 位型钉值（EQ=|a−b|<2.0000000234e-07、NE=≥0.001 含等）＋INT2F 位型（U-VE-2）；⑦回调B null 无零分支/回调A null 键 miss 零路由零写＋出口 ret 8 等价（U-VE-1 两半边，e0242.md 同步收窄段）；⑧槽8 转调＝FUN_6f043dd0(thiscall ECX=cell) 内层 ECX=out 非 cell（沿留⑥闭）。沿留③收窄（状态臂 1/6/2/0 行为面）不闭；沿留①②④⑧原样。
- **接手定谳四败项**（坑实录详任务记录）：F5.livefilter＝台架 stale mask_obj（set_int 换挂新 IntMini 后旧对象失効；asm 双证模型正确）；F5.livegate＝台架 gcb_n 跨 run 未复位（kill_b 从未执行；−2 门 asm 在 0x6f21117a/0x6f211197）；F6.cmpfloat＝预期算术错（ε1=0.001 已 F0 钉值，1e-4<ε1 ⇒ NE=0 实测正确）；F8.ctx＝模型内层调用形读错（真形＝内层 ECX=out，site hook 活寄存器＋capstone 重解码双证）。
- **产物**：摘要 `evidence/summaries/e0211-boolexpr-ev2-emu.txt`（§F0–§F8，69/69，14 095 B，sha256 `e74380b1…1bd595`，--write 双跑同哈希＋--check 逐字节一致）＋探针入 `evidence/parsers/`（sha256 `e5daa47a…af6d0`）。增补契约 C9–C12（e0211.md 档内续编）＝下一写码窗消费入口（U2/U3 结构化拒解封＋走查形对齐＋臂内 fire 槽面）。
- **验证**：探针裸跑 69/69；evidence_index_format 隔离树（主目录他窗在途件编不过）见任务记录；全量未跑（多窗口令）。
- **账目**：e0211.md 增补Z-2 节＋EVIDENCE E-0211 行增补 token＋e0242.md 文末收窄段＋TRACKS 三处（挂号句/台账末节索引/前沿句首⓪，均自 HEAD blob 重建仅本窗增量）＋台账本节＋任务记录 `.zcode/plans/battle-boolexpr-ev2-20261206.md`；他窗在途件只读不碰。
## R113（2026-12-06 UANIM-3 纯消费写码窗·断电接手：E-0336 ①–⑦ 消费——精灵事件核·每帧泵·切换回调登记宿主与两回调体·生命周期四站消息驱动·出生→站立两路·按定谳修正既有落码＋R100/R104 旧套件机械迁移；新套件 battle_unit_anim_events_e0336 24/24；零 REA job、零新 E-ID、零 War3.exe 启动/attach）

- **承接与号位**：前任（01:03–03:54）断电中断，在途件（unit_anim 七件＋新套件＋任务记录）全数复验后保留——lib 侧与 e0336.md／增补节逐件对得上、实现零翻案；接手窗补完两件未竟：旧套件（battle_unit_anim_e0332／battle_unit_anim_integrate_e0332）对撤收 API（四直呼/BirthStandSecond/SwitchInputs/request 闭包）的机械迁移（`post_message`／`birth_stand(时长选路)`／`host_request` 直取实例，17 错＋18 站逐处注明），新套件首跑 7 缺陷按证据修复（切片越界／旁路=OrderNotify／行文两现取末现／stopped 读反改正面断言〔B7「遇首个表外词即止」〕／硬编码次站三元／probe 读出域÷32＋尾例阈值算术／"save" 串面 Lit::Str）——详任务记录「收班」。节号 R113 顺延自 R112（BOOLEXPR-EV2 `30b0d8e1`——本窗编码期间落库，核号后让号顺延）。
- **落码**：新 `unit_anim/{sprite_event,switch,lifecycle}.rs` 三子模块＋clock/engine/mod/present/ring 改五——(a) 事件核〔ctor 初值/登记/一次性派发·out12 首字〕(b) 每帧泵〔draw 后 kind7→kind8·出参预置〕(c) `arm_switch`〔kind1/4 地址身份＋kind8 习语＋走速注册；块前门由调用方承载〕(d) 两回调〔rate_readout ×32·门 1.0/0.15/0.01·尾段·swim 同步·重发 0x1000〕(e) `post_message` 四站〔守卫 0x200·清 bit0·置 0x400/清 0x400 置 0x800；发送方只落守卫读数〕(f) `birth_stand`〔(0,0x200,1) 取时长·==0⇒+0x8c／≠0⇒+0x90〕(g) 定谳修正〔环尾判据/bit12 保队换头/旗 0x10 三站接线/`ordered_equal`〕；④ vt[0x98]/vt+0x80 只注记与字节门（vt+0x80 体 23 字节序列钉）。勘误候选 K4（初始化体 0x800 并入置序三参＋入口清 0x4000000）**不改行为**；K7（零匹配深队列截尾）只记不入产品。
- **验收**（隔离树基 `7d58a267`＋本窗文件、独立 target、testdata Junction）：新套件 `battle_unit_anim_events_e0336` **24/24**（预期值全自摘要＋附录向量机械解析·字节门 80 pins 真字节对拍；先红后绿——首跑 7 失败逐处按证据修复）；`battle_unit_anim_e0332` 19/19＋`battle_unit_anim_integrate_e0332` 12/12（迁移后）；同域回归 `battle_unit_attrs_e0318` 7/7＋`receive_damage_e0240` 19/19＋`menu_corner_seq_e0306` 7/7＋`evidence_index_format` 5/5（注记增量上）；`cargo check --workspace --all-targets` 零错；单文件 rustfmt；**全量未跑（多窗口令）**。
- **接线点登记**（本窗不接）：死亡链归属窗调 `host.post_message(handle, 0xD0155, &mut flags_5c)`；挂接站 sync 后按 birth 布尔调 `host.birth_stand(handle, true)`；再武装＝`host.arm_switch(handle)`（节奏＝未决2）；`UnitSide` 写方＝`host.side_mut` 每帧接线方写。
- **沿留**：记录域 +0xc0/+0xc4 写方／vt+0x40·+0x1ac·+0x80 运行期节奏／kind7 出参带渲染体消费／Q6 归属站／GEOA 门／`FUN_6f185a40`·`6f185a50` 语义／击杀回调两体／发送方条件树／泵前置门／有序表插入／环容量增长／K4·K7。
- **账目**：e0336.md 文末消费注记（UANIM-3）＋EVIDENCE E-0336 行开发列（PATH=BLOBFILE）＋TRACKS 三处（台账末节索引对局行／TR-BATTLE 索引行／前沿句；PATH=BLOBFILE，盘面他窗在途底稿不碰）＋台账本节（追加前重读 HEAD 末节 R112；先落保号、后到让号）＋任务记录 `.zcode/plans/battle-unit-anim-behavior-20261206.md`（「验证结果」「收班」回填）；e0332.md 零改动。零 REA job、零 War3.exe 启动/attach、零探针与摘要改动。

## R114（2026-12-06 FXENV-EV2 纯取证窗：E-0313 增补 A–F——U2 三半边逐帧行为闭〔TextTag 逐帧老化/淡出/自动销毁核·贴花相位机·闪电几何生成与每帧抖动〕＋dt 步长源与双池架构定谳＋U-8 CGameState ctor 三属性初始值闭＋U-6 光照回调三体读数推进；E7–E11 落码契约＝下一写码窗入口；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零 crates/）

- **承接**：E-0313 未决 U-2（三半边逐帧行为）、U-7（TextTag 屏投影部分）、U-8（ctor 初始值）、U-6（光照回调）；任务书 Q1–Q5。通道＝零桥 capstone＋uc_emu32 真字节执行台（`probe_e0313b_fxenv_ev2_emu.py` 74/74＋`probe_e0313b_fxenv_ev2_static.py` 56/56，双跑同哈希 emu `fe32a30f…`／static `49fd6085…`）。
- **定谳**（详 e0313.md 增补 A–F 节）：①TextTag 推进核 FUN_6f8781e0（0x12 跳过门＝Suspended∪已销毁、隐藏不跳；age+=dt；Permanent alpha 复位 +0x27←+0x28；lifespan≤age 自动销毁＝FUN_6f877060 同体〔bit4 拦截/压空闲/活跃−1/双销安全/不缩槽〕）＋淡出核 FUN_6f878260（age≤fp 不动；A=trunc(base×clamp((lsp−age)/(lsp−fp),0,**0.99f**))）；②dt 源＝CGameUI 帧宿主 FUN_6f368480（vt 0x6f98dcfc）的 [+0x238]（IdleTick 载荷累计，帧尾清零）——与精灵显式时间槽 [0x6fbe3d70] 分域；③**双池**：池₁=CGameState+0x2c8 内嵌（native 15 转接站）、池₂=[FUN_6f770f50()+0x30] 惰建（0x88 B，环境总推进 FUN_6f770670→FUN_6f766c80 每帧推进；全参创建体 FUN_6f876b00）——E-0313 D3「池内嵌」对 pool₂ 不成立（勘正候选）；④贴花相位机 FUN_6f73ec80（门 [rec+0x2c]!=-1＋dt≥2^-8＋tick=trunc(dt×256)；三相位＋切换帧 jmp 不连推 decay；完结 DestroyImage＋img=−1＋复位＋返 0；宿主链 FUN_6f742860→FUN_6f7426d0→[coll+0x14] 复用表；推进体不写 +0x34＝渐变在渲染提交边界）；⑤闪电几何 FUN_6f87a410（n=trunc(len/ASL+2)+1；inv=1/(n−1)；噪声 (−1,1]×NS×len；**专用 RNG 槽 0x6fbf16a0**〔BSS；thunk 后 {0xee721ed6,0x34708874}〕非 JASS 全局流）＋每帧体 FUN_6f87b3b0（TexCoordScale fmod 相位/脏位门/**每帧无条件 0.75×rec+0.25×全局缓冲抖动**）；**Duration 无逐帧消费＝无到期处置**；⑥U-8 闭：ctor FUN_6f262a60 三属性初始值 {base 0, vel −1, eval −1}（TIME_OF_DAY=0.0/is_day=0 与产品零初始化一致）＋写核 FUN_6f03afb0 不回写三槽（diff=旧−新→FUN_6f10e2c0 差报）；⑦U-6 推进：光照回调三体读数（out=(T×[light+0x39c])÷[light+0x398] 软乘软除／[+0x19c] getter／[+0x18c] 快照）。
- **契约**：E7–E11（e0313.md 增补 G 节表）＝下一写码窗消费入口（fx_env 逐帧行为接入：texttag 老化淡出销毁／image_splat 相位推进／lightning 几何生成与抖动／daynight 初始值与写核对齐／光照回调读数）。
- **沿留/新登未决**：U-9（TextTag 屏投影与 vel 积分——帧渲染域 0x6f0caa90→0x6f0cb4a0→0x6f0cb110 与排版 FUN_6f0d7e30 已定位未逐句）；U-10（pool₂ 语义与双池勘正候选）；U-11（贴花渲染渐变采样）；U-12（属性差报消费链 FUN_6f10e2c0 下游）；[light+0x398]/[+0x39c] 装配站（同形偏移 84 站不可区分）；FUN_6f7668e0/6f766ad0 环境子系统归型。
- **验证**：探针裸跑 74/74＋56/56；--write 双跑同哈希＋--check 逐字节一致；evidence_index_format 见任务记录收班节；**全量未跑（多窗口令）**。
- **账目**：e0313.md 增补（FXENV-EV2）节＋EVIDENCE E-0313 行增补段（HEAD blob 重建、仅本行增量）＋TRACKS 四处（索引 TR-BATTLE 行／台账末节索引对局行／TR-BATTLE 前沿句 ⓪／TR-RENDER 前沿行 Q5 一句；HEAD blob 重建）＋台账本节（追加前重读 HEAD 末节 R113；先落保号、后到让号）＋任务记录 `.zcode/plans/battle-fxenv-ev2-20261206.md`；探针两件入 `evidence/parsers/`、摘要两件入 `evidence/summaries/`；诊断脚本留 `.local/fxenv-ev2-20261206/`。零 REA job、零 War3.exe 启动/attach、零 crates/ 改动。


## R115（2026-12-06 INPUT-EV3 纯取证窗：E-0335 增补——沿留八条收口：注入链闭环〔UI 点击命令卡→slot14 解光标类==1→0x1a0065 事件 ctor 0x6f35edb0→wf.slot4 走查〔obj=CGameUI〕→CGameUI slot3=FUN_6f3519c0 使能门→[CGameUI+0x1b4] 转发〔FUN_6f356ac0 唯一写站族〕→模式 0x1a0065 臂→0x6f3a0f50 注入体→FUN_6f34f760 存档栈顶→直调 slot3〕＋三全局写站全集〔9d80 第二写站 FUN_6f09ddf0 条件清·9d8c setter FUN_6f09cf40 slot34/35 通知对·9d88 setter FUN_6f09c9f0〕＋slot5 注册序 E8 恰 12 站＋走查体逐句〔桶游标拼接·命中续走·返回值累积·死节点摘链门＝走查深度计数 byte0==1 仅顶层——0x6f0566c0 inc/0x6f0562d0 dec〕＋qsort 比较器 0x6f373160 全录（等距/NaN→−1 永不返 0）＋FUN_6f3655d0 结构面＋FUN_6f373c00 逐句（'lga+' 门/收集三体/容量两体/预算 0xc 消费点〔pByte==3→预算:=0xc→min→FUN_6f1cb860〕/快照输出）＋0x40040064 广播子链形状〔node{+8=next,+0xc=child}〕＋fire 终端观察者对负结论补强〔CNetData ctor 零 +0xc/+0x18 写站·FUN_6f301c60 哨兵〕＋92 派生类 +0x340/+0x344 普查〔基 no-op 桩＋Spell 族 0x6f3ea1e0/Aura 族 0x6f3e1640/InProgress 族 0x6f405140 三型逐句；0x6f674540 E8 恰 14 站五站∈按下/释放带〕；static 107/107＋emu 22/22 双跑同哈希；零 REA job、零 War3.exe 启动/attach、零 crates/）

- 探针：`evidence/parsers/probe_e0335c_input_ev3_static.py`（107/107）→ `evidence/summaries/e0335c-input-ev3-static.txt`（sha256 `742927e8…`）＋`probe_e0335c_input_ev3_emu.py`（22/22；环形桶合成表＋池钩＋FS 两形 NOP）→ `evidence/summaries/e0335c-input-ev3-emu.txt`（sha256 `c76b641b…`）；双跑同哈希＋--check 一致。
- 落档：`docs/evidence/e0335.md` 文末「增补（INPUT-EV3）」节（沿留八条逐问收窄/闭＋勘误候选二则：FUN_6f3afe40「按钮重绘」措辞、slot6/7 包装 0x6f09c9f0 定性）；EVIDENCE E-0335 行增补 token；TRACKS 三处。
- 沿留移交：栈顶对象身份与触发码 fire 站（Q1 末跳）；热键字符→触发码换算体；FUN_6f3655d0 逐句；fire 终端观察者对安装站（E-0250 沿留① 维持）；广播子链 AddChild 站；pickup 比较器接线＝下一写码窗收口（SortStability 显式输入按比较器真值承载）。
- 全量未跑（多窗口令 2026-12-05）；本窗零 crates/ 触碰，验证＝evidence_index_format（隔离树）。

## R116（2026-12-06 JGAP-EV 纯取证窗：ArmedReject 拒因面八问——Q1 注册链型门 21 站返面（15 xor0＋3 继承＋3 区域族双解析无短路 join xor·门后零写副作用）＋Q2 销毁壳双体逐句＋清动作链核（+0x44 链·rc 释放对·free 实参序 emu）＋CTriggerWar3/CGroup 槽23=共享体直读（E-292 未决②半闭）＋Q3 elapsed 链闭（CAgentTimer vt 0x6f95254c·slot4/6/7 三 getter·软浮点真值修正 0xBD999998）＋Q4 owner 写原语逐站（人口 ±food 位级 emu·0xd01a2 所有权事件键）＋Q5 blight 两体定界（6f473160=6f473110 体内段·6f473110=序列化写体 vt+0x50=SaveGame 环·0x6f473a70 两核共驱＋tile 核体内 7 站）＋Q6 AI guard 三体逐句（6f893810/6f6608c0/6f88e130＋门极性 emu）＋Q8 FUN_6f1da950=门体定性勘正（E8 调用者 7 站）＋尾跳真体 6f2293b0/6f21a330＋VersionSupported 初始化站 FUN_6f029960（阈值表 [1,2]@0x6fb592c8·写门 esi<version·sbb/inc emu 四向量·RoC 全不写/TFT 仅 table[0]=1）；Q7 visitor 查库已闭引不取（产品拒面待消费）；探针 probe_jgap_ev_{static,emu}.py（91/91＋31/31）双摘要双跑同哈希；消费入口＝写码窗八问拒因面落码；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零 crates/）


## R117（2026-12-06 HUD-EV3 纯取证窗：E-0255/E-0333 增补——对局 HUD 屏上发射证据前置：Q1 格式文本写站 FUN_6f0c1020 逐句（CSimpleRender vt 0x6f95ce00；+0x9c 缓冲/+0x94 TextLength 界拷/+0x98 容量/+0xa0 引用释放/尾 6f0bd630(0) 重排队；四 HUD 文本帧＝ResourceBar.fdf String 语句声明，E-0255 旧读「模板 vt 零 FDF 帧名」勘正为按名解析）＋Q2 建帧契约（FUN_6f397b60：四盖 [bar+0x134..0x140] 0x130B CResourceCover 几何 0.01875/0.071875 锚 rel=[bar+0x124+4i] 文本帧、FUN_6f3b4720 四站 (5,6,[bar+0x160])；[bar+0x160]=0x10B 处理器 ctor 0x6f383cf0；FPS [bar+0x148]/mem [bar+0x14c] 0xc4B 色码 0xc0ffff40 锚 y=-0.0625）＋Q3 tooltip 帧本体（CGameUI+0x1cc 惰建 0x188B CToolTipWar3 vt 0x6f98f364；三渲染 +0x128/+0x12c/+0x180＋四成本渲染 +0x130+4i＋四图标 +0x140+4i 名表 ToolTipMana/Gold/Lumber/SupplyIcon；行集链 FUN_6f3b3f40→6f3b3de0→vt+0x6c=6f3bc700——动态配对定谳＝写方旗 +1 槽与跳过路径游标驻留互补、图标 i 严格同渲染 i；定位＝CGameUI+0x1cc 固定锚 slot8↔[CGameUI+0x428] slot8 y=0.1625；处理器 FUN_6f3a7400 四例 emu）＋Q4 小地图相机视口地面多边形 FUN_6f0d2370 转录（门=|h-1.0|<2^-23；近路七种子单位立方方向 v6=v5 复写；远路 t1/t2=∓b/(a±1.0) 两方锥八顶点）＋Q7 肖像条门与几何（FUN_6f3bb8c0 五门连判＋懒建 CPortraitButton.cpp:0x1b1＋缓存对 +0x248/24c 与 +0x250/254＋宽限 0.078125 置空＋HP 色渐变常数族）＋Q8 忙位=装载期 wrapper 指针（写站 0x6f3afd4d∈FUN_6f3afd10 肖像带恰一站；SetUnit 忙门=装载中）＋变体查询 FUN_6f57b710=2 条常量体 mov eax,0x41556e50（标签；真解析 FUN_6f46f440）+E-0255 增补节 Q1 契约与 ResourceBar.fdf 语料（String 四声明+TextLength 8）；探针 probe_e0333d_hud_ev3_{static,emu}.py（197/197＋57/57）双摘要双跑同哈希；消费入口＝写码窗「HUD 屏上发射」（建帧/文本写站/tooltip 帧三类契约齐）；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零 crates/）

- 开工：HEAD 419061ad（收班时 HEAD 前移多笔——6b62b54c INPUT-EV3=R115／06dc832b 账目补丁／1748120c 菜单 R114，均纯文档或菜单面零 crates/，隔离树取数基=收班时 HEAD）；审计直方图复跑（NATIVE_AUDIT_NAMES=1 主树实跑）：全表 1291＝ArmedOk 1157／ArmedReject 134／TableUnsupported 0／NotInTable 0／Panic 0；common.j 1160＝ArmedOk 1108／ArmedReject 52。
- 拒因名单（script_runtime grep）：Q1=注册链①型门拒×19＋注册链门拒×1（TriggerRegisterTimerEvent 专臂）；Q2=DestroyTrigger/TriggerClearActions 各 1＋vt+0x5c×2（RemoveRect/DestroyForce）；Q3=TimerGetElapsed；Q4=SetUnitOwner；Q5=SetBlightLoc；Q6=RecycleGuardPosition；Q8=SaveGameCache/ReloadGameCachesFromDisk/VersionSupported。Q7（GetTournamentScore visitor）=e0278 增补未决②已闭——只引不取。
- 产物：`evidence/parsers/probe_jgap_ev_static.py`（91/91）＋`probe_jgap_ev_emu.py`（31/31）→`evidence/summaries/jgap-ev-static.txt`（sha256 `73eda1d1…`）＋`jgap-ev-emu.txt`（sha256 `3a791cfe…`）；--write 双跑同哈希＋--check 逐字节一致；uc_emu32 --selftest 10/10 开工先过。
- 定谳八条（详五档「增补（JGAP-EV）」节）：①注册链型门 21 名门拒全返 0；②销毁壳/清链核/槽23；③elapsed 链；④owner 写原语；⑤blight 定界；⑥AI guard 三体；⑦门体定性＋尾跳真体；⑧VersionSupported 初始化站。
- 验证：evidence_index_format 隔离树（git archive 收班 HEAD＋本窗六 blob 叠置）5/5；审计套件复跑同值；全量未跑（多窗口令 2026-12-05）。

## R118（2026-12-06 BOOLEXPR-3 纯消费写码窗：E-0211 增补Z-2 C9/C10/C12 消费——空码叶 Condition(null)/Filter(null) 计 0 非停三层接通〔leaf_blocked 撤零码分支/CoreRealm::eval_leaf/ArmRealm::leaf_request——InnerCodeEmpty 即时结局不调 VM〕＋条件表活走查 C10：CondRemoval 删除事件日志＋fold/TriggerEvalMachine 删自身/整表清终止〔折算先于终止；「有后继」变体=契约文本推导非向量〕＋臂内 fire 槽 3 三态 CtxSlot3〔Empty→0＝F6.gettp2／Pushed 沿读／Undetermined 拒禁静默 0〕＋两读方同步〔GetTriggerPlayer/GetWinningPlayer〕＋槽 6 分量目标窗〔ctx_event_key 置本 fire 键——GetTriggerEventId=0xd 钉〕＋域层六 fire 窗 Undetermined 标记＋CMP_INT 0x80106 早退恒真＋INT2F 位型钉〔compare 六 op 对拍相符零改〕；battle_boolexpr_e0211 47→67〔walk 8＋ctxslot 5＋cmpint 7；旧锚三处改注＋jass_enum_rng 一处〕；审计「ctx 槽 3 缺席」拒行消失=改判投影；零 REA job、零新 E-ID、零 War3.exe 启动/attach）

- 开工：HEAD 93328b11（开工时对局台账末节 R116〔JGAP-EV，9498a4de〕；收班时 R117 已被 HUD-EV3〔996be9e1〕占用——先落保号顺延、本窗让号为 R118；实开工至收班 HEAD 自 06dc832b 前移十一笔，均零本窗 crates/ 文件面交集）。
- 落点：e0211.md「消费注记Z-3」节（逐件落点/被改旧行为五项/已取证未消费〔F1.cache/seth/oldkeep——产品无按 code 缓存〕/沿留〔C11=BOOLEXPR-4 待开〕）；EVIDENCE E-0211 行开发列；TRACKS 三处。
- 验证：定向 48 二进制全过 EXIT=0（隔离树 93328b11＋本窗文件、独立 target）；审计基线 1157/134＋1108/52 → 终态 1158/133＋1109/51（拒因直方图恰一行不同=改判投影，族表逐行相同）；cargo check -p war3 --all-targets EXIT=0；rustfmt 全过；全量未跑（多窗口令 2026-12-05）。

## R119（2026-12-06 UANIM-EV3 纯取证窗：E-0336/0247/0333 增补——「单位动画接线」证据前置：Q1 出生→站立触发面全闭〔CUnit vt+0x13c＝FUN_6f671fc0 死亡位取值器〔任务书链式勘正〕；CDestructable/CItem vt+0x13c 同体＝FUN_6f635550 濒死语义〔RTTI TD→COL→vt 直读〕；建单位主链＝FUN_6f65a140 无条件调 vt+0x1ac〔站 0x6f65a3be〕→FUN_6f66c930 单位初始化体〔record→[unit+0x30]、init 块→+0x2f8/2fc/1fc/280bit4、监听槽清零＋22 id 自投〕→尾段 FUN_6f66b7b0(记录,1,1)＝出生→站立〔0x6f66ceb9〕；FUN_6f66b7b0 恰 4 E8 方〔FUN_6f57f7e0 订单表项/FUN_6f653220 订单体 12 方/FUN_6f66c930/FUN_6f673c30〕；vt+0x1ac 另四宿主＝读档重建/选择域重显/观察链广播/镜像 re-init〕＋复生体 FUN_6f6a6050 全式〔恰 2 E8 方＝DestructableRestoreLife native 与 FUN_6f3dbe50〔0xD01DA 链：FUN_6f407770 case→FUN_6f3dbe50→观察对解析→vt+0x130→复生体〕；arg1≠0→+0x8c(0,0,0)→+0x90(4,0,(排除查询==0))、arg1==0→+0x8c(4,(排除查询==0),1)；emu R1/R2〕＋Q4 死亡转移条件树全式〔FUN_6f65ab50 守卫 0xc00/FUN_6f46f040/arg0==0→FUN_6f655ee0/0xD015A/+0x1fc==0x20→0x1000 链/bit4 支跳 arg1 门不投 0xD0155/0xD0157 条件支/0x200 支 0xD0159→0x1000 跳 0xD0158→0xD0154→arg1→0xD0155→arg0==0→FUN_6f6607d0；恰 2 E8 方＝FUN_6f5c8a80(0,0)〔死亡解挂体：记录清 0x400+0xd01a0 解挂+'dayA'〕与 FUN_6f65c480 体中段第二帧块 (1,1)〔「FUN_6f65c390」＝其 0x7a2d 变体哈希段→0xD0153/0xD0178/0xD0144〕；FUN_6f6747f0＝单 id 投递原语〔建事件容器+归因印记+0x30=id〕；24 处理器映射全闭〔u8 选择子表 0x6f67304c×跳转表 0x6f672fe8：0xD0157→6f67e860、0xD0148/0xD014C/0xD01B3 inline、余 20 handler 钉值〕；emu D1–D3 三向量〕＋Q6 K4 真字节定谳〔FUN_6f183a30：入口清精灵旗 0x4000000〔0x6f183a5d〕＋记录旗 0x800 并入〔0x6f183ad1/ad9 or edi,eax 短形〕＋第三参成形 neg/sbb/and 8〔0x6f183b37–3f〕＋记录旗 &=~0xac0 保 0x100；裁定＝第三参 (精灵旗 0x4000000 ∨ 记录旗 0x800)?8:0 且入口清——R100 读法两处不符；emu K1–K3〕＋Q3 UnitSide 写方〔+0x2f8/2fc/1fc/280bit4＝FUN_6f66c930 自 init 块；+0x280 bit5 swim 写方恰 3 体 6 站〔FUN_6f655820/FUN_6f666d50/FUN_6f67a860〕；'lga+' 状态域写核＝FUN_6f03ed40→[记录+0x94]+0x3c 高字节五包装族〔E-0333 增补五指针〕；+0xc0/0xc4 速率域写方＝负结论双通道〔7350 调用方尾窗 eax 基写站 0＋访问族全读体〕沿留运行期〕＋Q5〔FUN_6f139ae0＝可见性剔除测试体＝泵前置门真身；FUN_6f67f510＝36 字节态快照拷贝＝kind4 出参；FUN_6f67f540＝FUN_6f669ca0 建 12 字节载荷＝kind1 出参；FUN_6f185a40/50＝精灵 vt+0x44/+0x48 跳板〔基表槽＝ret4 空桩/恒等矩阵桩〕〕＋Q7〔有序表插入条件 T8 定谳＝旗bit0∨回调≠0〔FUN_6f18ecd0〕＋按浮点降序插入〔FUN_6f18ee20〕；环容量增长支未定位沿留〕＋Q2〔再武装＝三宿主再进入：vt+0x1ac 五站/vt+0x40 disp8 19 站归属未定谳/FUN_6f653220 订单体 12 E8 方〕；探针 probe_e0336c_unitanim_ev3_{static,emu}.py（31/31＋9/9，双跑同哈希、--check 一致）＋摘要两件；零 REA job、零 War3.exe 启动/attach、零 crates/；号位注＝开工核定 R117，班中两次被先落窗占用（R117 HUD-EV3/R118 BOOLEXPR-3）按先落保号顺延至 R119）


## R120（2026-12-06 FXENV-W 纯消费写码窗：E-0313 增补（FXENV-EV2）E7/E8/E10 消费＋E9 生成核半边＋(d) 显式推进入口——fx_env 全环境首个逐帧行为：(a) TextTagPool::advance＝FUN_6f8781e0 全式〔0x12 跳过门 bit2 不跳·age+=dt·Permanent alpha 复位·lifespan≤age 自动销毁＝destroy_text_tag 同体〕＋fade_core＝FUN_6f878260 全式〔!(age>fp) 镜像 comiss jbe 含 NaN·0.99 钳＝[0x6f964d88] 非 1.0·cvttss2si&0xFF〕；(b) advance_ubersplat＝FUN_6f73ec80 全式〔门① image_slot==−1·门② 2^-8 含恰等 NaN 照走＝jae 极性·tick=trunc(dt×256)·三相位顺序判断·切换帧不连推 decay·完结 destroy_image 同体＋img=−1＋+4=0＋返 0〕＋advance_ubersplats＝FUN_6f7426d0〔Vec 下标序遍历·完结下标压 ubersplat_free＝E5 D2 已载同张 LIFO 空闲表〕；(e) LightningManager::geometry_core＝FUN_6f87a410 全式〔len=sqrt(d·d) f64 精度路径·n=trunc(len/ASL+2)+1·inv=1/(n−1)·乘序 d×i 先 ×inv 后·噪声 (−1,1]×NS×len·结合序依契约文字落「先加基向量再原地加噪声」——向量只钉 A=0 对角支·非对角求和序未钉如实注记〕＋专用 RNG segment_rng: Option<TableRng>（复用 jass_rng TableRng 另起实例·seed_segment_rng/set_segment_rng_state/generate_geometry——**不设开局默认**：专用槽 0x6fbf16a0 开局状态与播种站未取证〔§5 0x6f019203 一站未定性；T4 {0xee721ed6,0x34708874}＝T3 同台 18 步末状态残留勘误候选〕未播种返 None〕；(c) E10 行为面零改动——ctor 三属性 {0,−1,−1}（U-8 闭）注释按 E 节改写＋FloatStatAttr::default {1,0,0} 不改＋write_diff 保持 target−cur〔E 节文字「旧−新」与 A1 向量七行全「新−旧」相反＝勘误候选归 E-0313 归属窗〕；(d) FxEnvState::advance_frame(dt)＝帧宿主 FUN_6f368480 中段序〔先 TextTag 再贴花〕——**不接调用点**：dt 源 [CGameUI+0x238] IdleTick 累计、产品累加器 idle_secs_238 已在累加、帧宿主 slot11 中段接线归建模窗；pool₂/闪电/天气逐帧不进本入口；新套件 battle_fx_env_e0313b 8/8〔T1 池两轮 19 检＋fade 六组·T2 V1–V7＋tick 模型组＋完结入复用表·T3 段点 8＋8 点逐位（预期＝探针 Python 模型逐句转录）＋RNG 末状态·T4 ctor 九站机械解析＋A1 方向保持·(d) 入口联动〕；同域回归＋审计两表一致（见任务记录）；E9 每帧体 FUN_6f87b3b0/E11/专用 RNG 开局/帧宿主接线＝未决登记；零 REA job、零新 E-ID、零 War3.exe 启动/attach）

- 开工：HEAD 73f98fc9（任务书派出时点；班中 HEAD 前移多笔——LMCREATE-W R115〔7b4d7cf8＋45d5df36 菜单线〕、BOOLEXPR-3 R118〔7e8a3842〕、UANIM-EV3 R119〔580ca555＋fa182115〕，均零本窗文件面交集；共享文档 blob 按收班时 HEAD 重建）。开工探针定谳：probe_e0313b_fxenv_ev2_emu.py --check 74/74 EXIT=0；旧 probe_e0313_fx_env_emu.py 裸跑 90/90＋LF 归一 sha256 `1483ba5a…`＝在档哈希（盘面 CRLF＝git 检出形）。
- 落点：e0313.md「消费注记二（FXENV-W）」节（逐件落点/未接项/勘误候选/有意口径）；EVIDENCE E-0313 行开发列消费 token；TRACKS 三处；任务记录 `.zcode/plans/battle-fxenv-w-20261206.md`；新套件 `tests/battle_fx_env_e0313b.rs`；`script_runtime/fx_env_natives.rs` 零改动、`script_runtime/jass_rng.rs` 零改动（只调用）、既有套件零改动。
- 新登未决：①E10 差报方向勘误候选（归 E-0313 归属窗，不改证据原文）；②开局 GetTimeOfDayScale 读数未取证（引擎 {0,−1,−1} 经 FUN_6f10d790 求值）；③闪电专用 RNG 开局状态与播种站；④帧宿主接线（advance_frame 无调用点）；⑤E9 每帧体 FUN_6f87b3b0 待 FXENV-EV3 配向量；⑥E11 光照回调三式待配向量；⑦T1 探针池（5 槽合成＋空闲初空）与产品池（100 槽预填 destroyed）级差注记——推进语义不受影响。
- 验证：隔离树（git archive HEAD＋本窗 6 文件、独立 CARGO_TARGET_DIR、testdata Junction）定向：battle_fx_env_e0313b 8/8＋battle_fx_env_e0313（含 fx_env_e0313 子模块）＋native_coverage_audit_e0211＋battle_cache_hashtable_e0319＋cache_hashtable_e0319＋jass_rng_core_e0253＋jass_enum_rng_e0269＋battle_misc_ui_flow_e0328 全绿＋cargo check -p war3 --all-targets EXIT=0；rustfmt 单文件全过；**全量未跑（多窗口令 2026-12-05）**。
## R121（2026-12-06 FXENV-EV3 纯取证窗：消费注记二未决 ①③⑤⑥ 全闭——闪电每帧体执行台向量＋专用 RNG 开局定谳＋光照读式勘误＋贴花复用表四链＋差报方向勘误；零 REA job、零新 E-ID、零 War3.exe）
- 开工：HEAD=fa182115（收班时 HEAD=4bd9b934——班中 FXENV-W 三笔〔e03c698f＋513dba97＋4bd9b934＝R120〕与 MENU-EV3 相继落库；共享 blob 按收班时 HEAD 重建；号位＝追加前重读末节 R120 核定→取 R121）。Game.dll sha256 e04d1716…d0c3a ✓；uc_emu32 --selftest 10/10 开工先过。
- Q1（未决⑤闭＝契约 E9b）：每帧体 FUN_6f87b3b0 全式执行台向量——①fmod 相位＝(double)(f32(dt+phase)) mod (double)TexCoordScale → fstp f32（FUN_6f771fe0 导入 thunk 约定 st1=被除数/st0=除数，0x6f134072 frac 站同形佐证；==0 清 0、NaN 走 fmod、保号可负）；②脏位门 [rec+0x48]＋置脏站普查 12 站（ctor 0x6f879f6f／创建体 FUN_6f87a1f0 ×3／Move FUN_6f87a7f0 ×2／记录方法 setter FUN_6f87b2d0/b250/b1b0 ×3／门读 0x6f87b3fc／清脏 0x6f87b558；**SetColor 不置脏**＝FUN_6f87b1e0 仅写 [+0x38]）；③UV/索引装配全式（缓存键＝UV cap 2n 相等跳装配〔重生成照跑〕；内点 u=(float)edx×inv、v=0/1 交替、字=身份序；首末列 4 对 (0或1,0.5) 常量覆写——**EV2 D 节「v＝1.0f/0.5f 交替」勘误**）；④全局缓冲 [0x6fbf16a8] 惰初始化（[0x6fbf16b4] bit0 门＋FUN_6f77121f(0x6f94dd30) 析构登记壳）＋二次生成＋0.75/0.25 抖动（点 0 锚定）；**dirty 帧缓存命中也先重生成 rec 点**；壳 FUN_6f87b640 逆序 dec 遍历＋旗表跳过；Duration 无逐帧消费维持（读站恰 2 getter，写站=创建/重置）；非对角向量（A≠0，d=(100,100,0)）钉点积求和序/「先基向量后原地加噪声」结合序/**NS×len 噪声幅度**（EV2 D 节维持；NS×dx 系 push 期间偏移翻转误读，向量证伪）。
- Q2（未决③闭）：专用 RNG 槽 0x6fbf16a0 开局 **{0,0}**＝播种站 FUN_6f019200（push 0; mov ecx,槽; call FUN_6f1ae7e0；.rdata 0x6f9509c8 CRT 表注册→静态初始化执行；init(0)={0,0}）；**EV2 T4 geo.rng-slot-value 门值 {0xee721ed6,0x34708874}＝T3 单台复用残留**（emu 复现：init(0x12345678) 步进 18 步末态恰同）；引用普查 4+2 站、非 .text 0；FUN_6f87b910＝CSplatEmitter ctor（内嵌 RNG [esi+0x94] seed0＋导入双 16 位重播种——非闪电槽）；同族六槽清单（0x6fbe3f74/3f94/4044〔'SpRi' seed 0x53705269〕/610c/6dc4/16a0，各 seed 站解码）。
- Q3（未决⑥闭）：光照回调 A 读式勘误＝**out＝([light+0x398]×T)÷[light+0x39c]**（soft_mul(edx=&+0x398,栈=&T)＋soft_div 除数＝遗留 push &[+0x39c]——EV2 F 节与 G 表 E11 行两操作数互换勘误）；FUN_6f362650→FUN_6f3431c0→FUN_6f18e700 **槽号=edx=8**（push 的 3 不选址）；三体真字节向量（L.A1=0x3eaaaaab 等）。
- Q4：贴花复用表 [coll+0x14]（存**槽号**非指针——EV2 C 节「完结记录指针」措辞勘误候选）四链闭：create FUN_6f713ca0 LIFO 尾弹→FUN_6f7290b0 装填失败回推返 −1／destroy FUN_6f736910 无条件压尾（双销别名字节站）／完结 FUN_6f7426d0 压下标；弹出序=LIFO 尾。
- Q5（未决①闭）：差报方向＝**新−旧**（FUN_6f03afb0 尾段 mov edx,[ebp+8]=&v〔v 指针参＝JASS 浮点按引用〕＋push &钳后当前值→soft_sub；FUN_6f10e2c0＝基值+diff 软加→钳 [域+0x80,+0x84]→写 [域+0x78]→FUN_6f10e820 发布）——**EV2 E 节「软减(当前值,v)／旧−新」措辞勘误**（G 表 E10 行同）；A1 七行向量与产品 write_diff 行为正确。
- 沿留：病态输入（ASL≤0/非有限 len）行为；FUN_6f10e820 下游；FUN_6f87a9d0 回调对象体归属；同族 RNG 槽语义归属；注记二②开局 GetTimeOfDayScale 读数。
- 探针/摘要：evidence/parsers/probe_e0313c_fxenv_ev3_{static,emu}.py → evidence/summaries/e0313c-fxenv-ev3-{static,emu}.txt（static 76/76 sha256 283b08db…42d38；emu 37/37 sha256 48405aa1…07502；--write 双跑逐字节一致）＋任务记录 .zcode/plans/battle-fxenv-ev3-20261206.md。
- 验证：隔离树（git archive 4bd9b934＋四 blob 叠置、独立 CARGO_TARGET_DIR、testdata Junction 绝对路径）evidence_index_format **5 passed / 0 failed EXIT=0**（构建期七窗并发 cargo 关班争用拖慢约 20 分钟，结论无涉）；**全量未跑（多窗口令 2026-12-05）**。

## R122（2026-12-06 BOOLEXPR-4 纯消费写码窗：E-0211 增补Z-2 C11 走查形消费——ForForce 活掩码位走查＋组走查快照/活门/断走裁定＋力核活下标 0..11＋cap 活读＋逐候选活读过滤指针＋ForceEnumPlayers 门序；零 REA job、零新 E-ID、零 War3.exe 启动/attach）

- 开工：HEAD=e03c698f（班中前移 4bd9b934／7eb3ede3〔R121〕；共享 blob 按收班时 HEAD 重建；追加前重读末节 R121 核定）。Game.dll sha256 e04d1716…d0c3a 在档口径（零桥零取证不另测）。消费窗零探针（probe_e0211_boolexpr_ev2_emu.py 只读引用未改未跑）。
- (a) ForForce 活掩码（F5.forforce）：`records.rs` ForforcePlan 删 snapshot 字段；`collections.rs` ForForce 臂=登记时点活读只作 journal 计数；`runtime.rs` drive_forforce=每步「大于当前位的最低置位」活读 forces 掩码、清空即止——臂内清位跳过=向量〔走查序 {1,3}·终值 0x0A〕；臂内增位=契约推导非向量（测试名标明；之上即入/之下不复访；0..16 域沿产品既有）。
- (b) 组走查（F5.snap/livegate/break0/cap2）：快照=登记时 members.clone()〔既有同形补钉〕；活门=removed 旗活性复检〔既有同形补钉=引擎句柄表 −2 门承载〕；**break0 裁定=不改行为**——走查核内部「回调返 0 断走」被比较者=回调函数返回值（探针直控桩），原生路径回调恒为跳板 FUN_6f2123d0 恒返 1〔E-0269 体级；非零错误走 FUN_6f7e3900 后仍恒返 1〕⇒ 门不可达；产品走查/跳板同体无对应层 ⇒ 全成员必执行（Err 结局续行=跳板错误形契约推导）；cap2=产品恒 0xffffffff 无 cap 调用方=登记。
- (c) 力核（F5.force/cap/livefilter）：ForceEnumPlayers 臂候选 0..16→0..12（两路；e0328 勘注 cmp edi,0xc jb 严格 0..11＋F5.force PLAYER_GET 12 次）；核入口三清（清掩码/清计数＋'bExp' 校验并持久化 filter 至记录格——e0328 核逐句 #1 写方在档）落两臂（collections.rs＋player.rs Counted）；ForceEnumStation 新 station_filter 覆写=逐候选活读记录格（嵌套同 force 枚举换挂即生效=F5.livefilter 触发面，掩码 0x02 对齐；Alliance 臂门控=world_aux.rs 文件面外无承载、沿帧捕获不变=登记）；Mask 收尾写 force_counts（计数 cell 面=F5.force 计数=3）；cap 收满即断=before() 既有同形补钉（F5.cap 下标只探到 3）。
- (d) 门序（F5.fe1..3）：产品=分类（只读树形不调过滤函数）先于力门——无可观测差异，拒因先后为产品面不改（fe1 过滤零调／fe2 置空全入 0x2A／fe3 同力核 0x2A·pf×3 三向量测试钉）。
- 测试：tests/battle_boolexpr_e0211.rs 增至 80（新子模块 walkform.rs 13 测＋根 #[path] 挂载）；预期值机械解析自 §F5 行＋e0328 核逐句；先红后绿实案=测试自身错三处自纠（{1,3,4} 掩码算术 0x1B→0x1A＋消息串花括号字面量转义漏网两处）。
- 账目：e0211.md 文末「消费注记Z-4（BOOLEXPR-4）」节（逐件落点/break0 裁定/有意口径四条/已取证未消费三条/验证）；EVIDENCE E-0211 行开发列消费 token 一段；TRACKS 三处（前沿行 R122 段头插＋日期括注＋下一刀改 E-0211 线写码面清零／台账末节索引对局行 R122 头插）；共享四文档全走 HEAD blob（PATH=BLOBFILE）；任务记录 .zcode/plans/battle-boolexpr4-consume-20261206.md。
- 验证：隔离树（git archive <TREE_BASE>＋本窗 7 文件、独立 CARGO_TARGET_DIR、testdata Junction）定向 16 套件（任务书「至少含」13＋触及域 e0324/melee 三套）：battle_boolexpr_e0211 80/80＋battle_misc_ui_flow_e0328 30/30＋_bridge 13/13＋battle_player_trig_geom_e0327 6/6＋battle_state_e0211_e0231 11/11＋battle_doodad_audio_e0324 4/4＋jass_tick_exec_e0211_e0231 18/18＋jass_trigger_e0211 5/5＋trigger_events_e0211 11/11＋trigger_journal_e0211_e0231 5/5＋variable_events_e0242 4/4＋jass_enum_rng_e0269 19/19＋melee_closure_audit_e0269 1/1＋melee_stopmap_e0269 4/4＋melee_parity_e2e_b8 4/4＝合计 230/0；native_coverage_audit_e0211 前后两跑一致（纯 <TREE_BASE> 基线 15/15→叠置后 15/15＝本刀零 native 表变动）；cargo check -p war3 --all-targets EXIT=0；rustfmt 单文件 7 件全过；evidence_index_format 隔离树（<TREE_BASE>＋四 blob 置入）5 passed / 0 failed EXIT=0；全量未跑（多窗口令 2026-12-05）。

## R123（2026-12-06 HUD-W3 纯消费写码窗：E-0255/E-0333 增补（HUD-EV3）Q1–Q4 消费——(a) 格式文本写站 FUN_6f0c1020 五步逐句＋CSimpleRender 实体＋(b) 资源条建帧契约＋FPS/mem 两帧与两站接收者落点＋(c) tooltip 帧本体·行集链·终局布局·处理器四门＋(d) 小地图相机视口地面多边形〔转录级、未对拍〕；屏上发射不造帧＝(e) 登记；零 REA job、零新 E-ID、零 War3.exe 启动/attach）

- **承接与号位**：接 HUD-W2（R111）之后、HUD-EV3（R117）证据前置的写码刀；派工时核定末节 R120，班中 R121〔FXENV-EV3〕／R122〔BOOLEXPR-4〕相继先落占用，按先落保号顺延取 R123（追加前重读 HEAD 末节＝R122 核定）；班中 HEAD 多度前移均零本窗文件面交集。
- **落码**：新 `game_hud/simple_render.rs`〔`SimpleRender` 实体（ctor 面＝`FUN_6f0bfb10` 清槽集＋常置值）＋`write_text` 五步逐句（①+0x9c 首字节原地清 0／②+0xa4·+0xa8 无条件清零／③NULL·空串⇒尾段／④TextLength≠0⇒SStrCopy(max=TextLength) NUL 截断界拷·len>容量⇒free＋intern＋容量=len·len≤容量⇒SStrCopy(max=容量+1)／⑤+0xa0 非空⇒释放恰一次＋FUN_6f0bd630(this,0) 每例恰一次；emu §1 V1–V5 全向量）＋set_font/set_colour 字段写方——不接任何调用方〕＋新 `game_hud/resources/build_contract.rs`〔ctor 前置（+0x150=0xc·四清零槽·处理器 0x10B@0xdf→FUN_6f383d10→[bar+0x160]）＋四盖（四帧名 VA＋名·0x130B·FUN_6f383d30·几何 0.01875×0.071875·锚 slot2 rel=文本帧 i id2·绑定 FUN_6f3b4720(5,6)）＋FPS/mem 两帧（+0x144=0·0xc4B→FUN_6f0bfb10(bar,2,1)→+0x148/+0x14c·MasterFont 0.01·高 0.015625·色 0xc0ffff40·锚 x/y 钉值）＋两站接收者落点（FUN_6f3b0bc0→0x148·FUN_6f3b18e0→0x14c）＋BuildOp 建帧序 op 面＋语料钉（FDF 帧面＋四锚槽↔值映射＝语料档 sha16 88a62703a9a8a023 声明序钉定）〕＋新 `game_hud/resources/tooltip_frame.rs`〔`TipFrame`＋construct（ctor op 序：背景 0x34B/渲染1/2/成本·图标循环/渲染3 初值 " "＋宽 0.21 三连/flag≠0⇒子对象 0x160B＋vt+0x64 隐）＋lazy_get（命中路零 ctor／缺席路 ctor＋存 [CGameUI+0x1cc]＋锚 slot8 y=0.1625）＋cover_set（V5）＋prep（清 +0x184）＋row_set/row_core 三步链（行1 NULL⇒全链零记录·prep 恰一次·行3 旗 0x184·行2 旗 0x174〔空⇒旗不动〕·成本 k 旗=+0x164+4k（+1 偏移写方）·包装尾调核 (行1,行2,成本1,成本2,0,0,尾参)——自身成本3 参不转发钉面）＋final_layout（显示环游标驻留动态配对＋图标皮肤序名表·隐环自 shown 起·渲染2/3 重锚·宽 max(测宽,0.20999999344348907)+0.01·高 f32 逐步和＋+0x178=1——V1/V2 位型对拍）＋show_gate/hide_gate＋handle 四门（V6）＋replay_build（tooltip::build 行集经 LineSet 走 row_set 进帧——接构建体不接屏上）〕＋新 `game_hud/minimap/viewport_poly.rs`〔门 |[cam+0x3c]−1.0|<2^-23＋近路七种子表→v0..v5＋v6=v5 复写（0x6f0d27f0 双存）＋种子 G→v7＋远路 t1=−b/(a+1.0)/t2=−b/(a−1.0)（xorps 符号翻转＝neg 位面）八种子→v0..v7；变换核 FUN_6f1abb40＝显式 FnMut 闭包——转录级、未对拍〕；接线＝`hover.rs` 补第三门「惰取空⇒静」（V6）＋`chain.rs` BindOp::FpsText/MemText 补接收者落点字段（0x148/0x14c）＋`data.rs` RESOURCE_BAR_PENDING 第②条改判（写站体已证并落码——格式串不解释原样存储）＋挂载行四处（game_hud.rs/resources.rs/minimap.rs）。
- **验收**（隔离树基 `838eb447`＋本窗 12 文件、独立 CARGO_TARGET_DIR、testdata Junction）：新套件 `battle_hud_e0333c` **16/16**（预期值全自两摘要机械解析；先红后绿＝测试侧六轮自纠〔闭包生命周期/FnMut 调用点/裸花括号格式串/MIN_WIDTH 常数笔误/锚位型对合＋%r 反转义/e8_pins 前缀〕——产品码零改动）；同域回归 19 个二进制 **168/0**＝battle_hud_e0333 28＋e0333b 12＋e0333b_pins 0＋e0333c 16＋evidence_index_format 5＋frameui_e0216 6＋slotquad 2＋texture 9＋game_hud_e0209 8＋render 2＋session_e0255 6＋world 3＋backdrop 5＋hud_slot3 5＋slot3_events 13＋cgameui 3＋hudframes 13＋slot3_runtime 15＋render_world_hud_combined 4；lib `game_hud::` 19/19；`cargo check -p war3 --all-targets` EXIT=0；rustfmt 单文件 12 件全过；换基重验双跑（旧基 513dba97 树新套件 15/16 先行〔余一红＝测试解析器前缀非模型〕→838eb447 基全绿）；**全量未跑（多窗口令 2026-12-05）**。
- **沿留移交**：Q7/Q8 补钉（零钉——HUD-EV4）／FPS·mem 两站正文逐句（56/78 条未转录）／FDF `String` 语句解析（fdf/**）／变换核 FUN_6f1abb40 逐式与 ctx 构建（增补未决③）／增补未决①②④⑤⑥⑦⑧维持；屏上发射窗入口清单＝e0333.md 消费注记三 (e)。
- **账目**：e0333.md 文末「消费注记三（HUD-W3）」＋e0255.md 文末「消费注记三（HUD-W3）」＋EVIDENCE E-0333/E-0255 两行开发列（PATH=BLOBFILE）＋TRACKS 三处（总览行 R123 段头插不吃 ⓪ R121 轮号标签／台账末节索引对局行 R123 头插 R122 降此前／前沿行换轮 R123 段头插 R122 降此前）＋台账本节（PATH=BLOBFILE，基＝收班时 HEAD）＋任务记录 `.zcode/plans/battle-hud-w3-consume-20261206.md` 单文件工作树路径提交。

## R124（2026-12-06 UANIM-W4 纯消费写码窗：对局线「单位动画接线」全落——K4 init_sequence 真字节修法＋建单位→出生→站立主链接线＋死亡转移条件树纯核与死亡站接线＋复生体两路与 0xD01DA 链模型＋UnitSide 初始化写入与 swim 三站＋小件；零 REA job、零 War3.exe 启动/attach、零新 E-ID）

- **(a) K4 修法**：`init_sequence` 按真字节改写（e0336.md 增补（三）站 0x6f183a5d/a62/ad1/ad9/b37–3f/ae4）——入口清精灵旗 0x4000000、残值与记录旗 0x800 并入第三参候选、第三参＝候选≠0?8:0；模头与 `AnimSideEvent::SpriteFlagOr` 文档改判（不再发射；枚举臂保留）；emu K1–K3 位级入测。
- **(b) 出生→站立接线**：CreateUnit 臂登记（native/units.rs）→`UnitAttrState.birth_stand_pending`（并列生命周期请求队列——非 AnimRequest 族）→`UnitAnimHost` 消费（已挂接当场施加／未挂接暂存至首次挂接／媒体缺席弃并计数）→`apply_birth_stand`＝side init 写入＋`request_birth_stand(media, true)`，每单位恰一次。裁定＝创建站 FUN_6f66b7b0 与挂接 build_sprite 是两次独立请求（保守形）；只接 CreateUnit 一跳（其余创建入口 30 方归属＝UANIM-EV4）。
- **(c) 死亡转移**：`lifecycle.rs::death_transition` 纯核全式（e0247.md 增补四；外部调用显式输入/记调用；投递序经既有 post_message——四站之外维持 NotModelled）＋`HANDLER_TABLE` 24 映射＋解析测试；死亡站接线＝`death_process_with_death_transition` 超集包装（`death_process` 既有签名与 execute.rs 调用点零变化；宿主侧切换＝下一窗）。emu D1–D3 位级入测＋死亡站 D3 同形接线测；kill_unit 不同径不动。
- **(d) 复生体**：`engine.rs::request_revive_stand`（门/归一/两路极性 emu R1/R2 位级；非动画调用 ReviveCall 七臂显式输入记录；0x6fbed0f0 未钉只登记）＋`revive_message_dispatch`（0xD01DA case→FUN_6f3dbe50→复生体模型）；复活接线查证＝无证据（revive_hero 不动，登记「复活 native→0xD01DA 投递未取证」）。
- **(e) UnitSide 写方**：`apply_side_init`（三来源字段＋bit4 显式输入）接 (b) 消费站（同属 FUN_6f66c930；创建站现缺省零登记＝init 块/移动记录真值登记空洞）；swim 三站 `SwimWriteStation` 纯站函数（触发时机＝运行期配方，不接调用方）。
- **(f) 小件**：'lga+' 写核 FUN_6f03ed40＝产品无状态字节承载，只登记不落（字节面门在新套件）；有序表插入条件 T8＝`sprite_event.rs::ordered_table_insert_required`（旗 bit0 ∨ 回调在场）；FUN_6f18ee20 降序插入体未钉只登记。
- **验证**（定向口径；全量未跑——多窗口令 2026-12-05）：隔离树（git archive 基点＋本窗文件叠加、独立 target、testdata Junction）新套件 `battle_unit_anim_e0336b` 13/13（两摘要 9 检＋31 检机械解析；byte_gates 站自探针源机械转写）；同域回归 battle_unit_anim_events_e0336／battle_unit_anim_e0332／battle_unit_anim_integrate_e0332／attack_chain_e0257_e0247／death_source_e0263／battle_hero_e0308／battle_attrpub_e0264／battle_unit_attrs_e0318／evidence_index_format 全绿（实跑数字见任务记录）；`cargo check -p war3 --all-targets`（隔离树）EXIT=0。
- **账目**：e0336.md 文末「消费注记二（UANIM-W4）」（含勘误注：增补节标题内嵌 R118 实为 R119）＋e0247.md 文末消费指针＋TRACKS 三处＋EVIDENCE E-0336/E-0247 增补列尾 token＋任务记录 `.zcode/plans/battle-unit-anim-w4-20261206.md`。沿留移交＝30 方归属（UANIM-EV4）／宿主侧死亡站切换／复活 0xD01DA 取证／'lga+' 状态字节承载／swim 触发时机／init 块真值。

## R125（2026-12-06 INPUT-W2 纯消费写码窗：E-0335「增补（INPUT-EV3）」三件消费——(a) 比较器真值收口〔Q4 emu A1–A5：`comparator` 纯核＝a.d²>b.d²→+1 否则一律 −1 永不返 0（等距/NaN 无序/±0.0 等值）；pick_nearest 撤 `partial_cmp().unwrap()`（旧形等距返 Equal·NaN panic 两点相悖）改返 `PickupScan{nearest,nan_unplaced}`＝有限 d² 按 SortStability 显式输入近优先（等距序仍由它定＝维持·qsort 0x6f881240 实现未取证）＋d²=NaN 条目单独成组（输入序保留·落位未取证不冒充排序产物·零 panic 红线）；b=NaN＝指令语义推导不加断言只注记〕＋(b) 键表容器模型〔Q1/Q3 emu B1–B8/C1–C8：平铺「首个同键节点定谳」形退役（dispatch_walk/WalkStep/KeyTableNode{alive,vt} 旧形撤）改 `KeyTable`（环形桶 Vec 承载·walk_depth 深度计数·bucket_keys 桶键数）——register＝0x6f056b10 逐句（桶掩码下标/空桶首插自环形状/桶头后插/四域落位/同 key 换持 retain 新→release 旧〔B8 同 obj 形两序同效·序未单列向量注记〕/+0xc 重写/跳首节点钩；未命中→首节点钩 0x6f0566b0＝word[+2]+1＋byte0==0 才扩容检查触发——**0x6f055fd0 迁移逐句未取证只落触发条件不实现扩容（桶集维持 1 桶＝emu byte[+1]=1 形），登记**）＋walk＝0x6f056340 逐句（**命中不即停——整桶走完**/[事件+8]=node+0xc 注册码改写〔站 0x6f056446〕/slot3＝Slot3Handler 显式回调 (obj,改写码) 虚调用不冒充/返回＝任一 handler 返非零累积/**死节点摘链门＝walk_depth==1 顶层才摘·嵌套只跳过〔C7/C8〕**/游标拆卸段批摘〔引擎＝遭遇站即摘·模型批摘对向量面同效注记〕/深度归 0 扩容检查到达旗〔word[+2] 对比语义＝引擎域未取证只承载「检查到达」〕；非匹配键死节点逐节点死门序＝同门承载·测试名标明衍生形）＋slot5 三形状（Slot5Host::slot5＝0x6f056300〔this+8==0 返 0 形/lock inc→walk→dec/归零 slot0 回调〕·slot4_forward＝0x6f0562e0〔key=[事件+8] 现值·槽 0x14〕·alias_thunk＝0x6f0991f0〔[事件+0xc]=this 戳记〕）＋slot5 注册序 12 站全表常量（SLOT5_REG_E8_STATIONS=12〔E8 恰 12 站＝CButtonFrame/CCheckBox ctor＋CGameUI 六自注册＋wf ctor 四注册〕＋SLOT5_REG_PUSH_STATIONS 11 push 站逐项对拍＋WF_SLOT2_CALL_SITE/CGAMEUI_INIT_HANDLER_PUSH_SITE＋MODE_OBJECTS_IN_REG_CHAIN=false 模式不入链）〕＋(c) 三目标写站 setter 纯核〔新子模块 `game_input/input_targets.rs`＝**静态字节钉级**（无执行台向量·控制流按 Q2 档文与 e0334 未决8 原文转录·注记）：五全局 12 写站清单（CAPTURE/TAKEOVER/ACTIVE/FOCUS/KEY_BROADCAST_WRITE_STATIONS＝(site,body,WriteForm 四形)）＋六 setter 纯核（capture_set 直写 0x6f09c750/capture_cond_clear＝FUN_6f09ddf0 现值==实参才清/takeover_set＝FUN_6f09cf40 实参≠现值才动〔旧 +0x8c→写→新 +0x88＝slot35/34 对〕/active_set＝FUN_6f09cfd0 直写〔E-0244 ⑥ 写站域在档·通知面未在档不造〕/focus_set＝FUN_6f09cee0 target==old no-op〔旧 +0xa0→写→新 +0x9c＝slot40/39·e0334 未决8 引用〕＋focus_cond＝FUN_6f09cf10〔arg≠0 setter(this)·arg==0 全局==this 才清〕/key_broadcast_set＝FUN_6f09c9f0 旧≠实参才动〔旧 +0x74→写→新 +0x70＝slot29/28 对→清缓存 [0x6fbb9e18] 站 0x6f09ca17〕）＝通知对「通知调用序」显式输出（NotifyCall 清单零伪造调用）·cell None≡0 归一；**不接调用方不改读方**（router_arms 生效序 80＞90＞8c／键链 9d7c＞9d98＞9d94＞9d88 显式输入维持）；拆除体 FUN_6f098f50（外调站 0x6f098f5e）/复位体 FUN_6f099040 一带（9d88 清站 0x6f09905b）落锚不接——菜单线 glue/evtchain.rs 拆除四联清承载不动（只读）〕＋勘正两条（FUN_6f3afe40「按钮重绘」→「rec 方法 arg0==0 释 [rec+0x6d4]」两处注释〔ability_button.rs 模块头＋layout_anchors.rs FN_BUTTON_REPAINT 单行——常量名不改避免波及消费方〕；「slot6/7 包装 0x6f09c9f0」开工 grep src 零命中＝无承载面可改只在档）；新套件 `battle_input_e0335b`（S1 摘要身份〔LF 归一哈希钉〕/S2 比较器五向量〔探针 cmp_vector＋摘要 want 双源〕/S3 注册体 B 形/S4 走查体 C 形＋死门衍生形/S5 三形状＋12 站解析/S6 写站 12 项对拍＋setter 静态语义/S7 NaN 分组表示法——预期值全机械解析不手抄）＋既有套件 battle_input_e0335 两处改锚注明依据（S5 走查行/S7 拾取行）＋lib 内嵌测试同步；被改旧行为＝等距判 Equal/遇 NaN panic 撤＋平铺走查「首个命中定谳」撤＋旧 WalkStep/KeyTableNode 形退役；零 REA job、零新 E-ID、零 War3.exe 启动/attach）

- 开工：HEAD fa182115（任务书派出时点；班中 HEAD 前移多笔——FXENV-W R120〔e03c698f＋513dba97＋4bd9b934〕、MENU-EV3〔cdba4aab＋e684273d〕等，均零本窗文件面交集〔game_input 面开工 grep＋收班 `git log fa182115..HEAD -- crates/` 双核零碰撞〕）；共享文档 blob 全按提交时 HEAD 重建；号位＝开工末节 R119→班中 R120（FXENV-W）/R121（FXENV-EV3）/R122（BOOLEXPR-4）/R123（HUD-W3）/R124（UANIM-W4，704161cc）相继先落保号→本窗按提交时刻 HEAD 末节顺延取 R125。
- 落点：e0335.md 文末「增补（2026-12-06 INPUT-W2 纯消费写码窗）」节（三件落点/勘正消费/被改旧行为/已取证未消费/验证）；EVIDENCE E-0335 行开发列消费 token；TRACKS 三处；任务记录 `.zcode/plans/battle-input-w2-consume-20261206.md`；新套件 `tests/battle_input_e0335b.rs`；既有套件 `tests/battle_input_e0335.rs` 两处改锚；lib 内嵌测试同步（pickup/ability_button）；`game_input.rs` 挂载与 re-export（最小改）。
- 沿留移交（登记归 INPUT-W3）：FUN_6f373c00 选择提交原语逐句消费（产品 selection.rs 只落预算点与 0xc 常量——四路主分支/预扫环/'lga+' 门/容量两体/快照输出未落）；注入链与 handler 栈（CGameUI slot3 使能门 [CGameUI+0x1ac]/[0x1b4] 切换体 FUN_6f356ac0/存档栈 0x6f34cd50/栈顶取顶器 FUN_6f34f760/三模式 slot3 分派表/注入体 0x6f3a0f50——末跳〔栈顶对象身份与触发码 fire〕沿留）；Q8 三型 +0x340 覆写体（Spell/Aura/InProgress）。沿留不动：深判 FUN_6f3655d0 结构面/Q6 AddChild 构建站/Q7 观察者对安装站/FUN_6f34ed40 刷新侧链/菜单线 observer_walk（E-0094 域——是否与 0x6f056340 同体不在本档证据内）。
- 验证：隔离树（git archive 4bd9b934＋本窗 7 文件、独立 CARGO_TARGET_DIR、testdata Junction；取数基守卫终核干净＝其后 HEAD 前移均纯文档零 crates/）——新套件＋任务书点名 12 套件定向全绿（数字见任务记录验证节）＋native_coverage_audit_e0211 前后两表一致（本窗零 native 表触碰）＋`cargo check -p war3 --all-targets` EXIT=0（隔离树）＋单文件 rustfmt --edition 2021（game_input.rs CRLF 形按字节核不动）＋evidence_index_format＝另建 7eb3ede3 基树（本窗 7 文件＋四 blob 置入）5 passed/0 failed EXIT=0；**全量未跑（多窗口令 2026-12-05）**。

## R126（2026-12-07 FXENV-W4 纯消费写码窗：E-0313「增补（FXENV-EV3）」E9b/E12 消费——闪电每帧体与壳接入可调用逐帧入口＋专用 RNG 开局{0,0}默认；零 REA job、零新 E-ID、零 War3.exe 启动/attach）

- **(a) E9b 每帧链路**：`LightningManager::advance(dt)`＝壳 `FUN_6f87b640` 逐句（逆序 dec 遍历 count−1→0；旗表跳过＝`!active` 整帧不参与含相位；dt 同值；`advance_order_log` 审计序）→`advance_record`＝每帧体 `FUN_6f87b3b0` 全式：①fmod 相位（`tex_coord_scale==0.0` 清 0＝ucomiss 相等支含 ±0；f32 和→CRT fmod f64 域〔保号可负，NaN 除数走 fmod 支〕→`as f32` 舍入——与 `softfloat::soft_fmod`（FUN_6f053df0 软浮点体）两函数不同路，本处消费 CRT 导入路径）；②脏位门：重生成（生成核→`points` resize 精确配额）＋UV/索引装配（缓存键 `uv.len()`＝引擎 [+0x68] cap〔产品每次装配后 len==cap 故等价〕；内点 v=0.0/1.0、尾段 4 对 (0,0.5)×2/(1.0,0.5)×2、索引字身份序、`verts_b` 零填充不写值；**缓存命中帧重生成照跑**）＋两路汇合清脏；③每帧无条件：`blend_buffer`（＝0x6fbf16a8 全局缓冲，管理器级共享）二次生成（同 RNG 流，每代 3×(n−2) 步）＋混合环 i=1..n−1 点 0 锚定 0.75/0.25 两步 f32。`LightningRecord` 增 points/verts_b/uv/index_words/uv_phase 五字段（+0x4c/+0x58/+0x64/+0x70/+0x7c）。
- **(b) E12 RNG 开局**：`LightningManager` 默认 `segment_rng=Some(from_state(0,0))`（播种站 FUN_6f019200 init(0)＝BSS 零态；**推翻消费注记二「不设开局默认值」口径**）＋e0313b 套件「未播种返 None」段改写为开局 {0,0} 断言（编码洞已被 EV3 B 闭合＝合法更新）。
- **(c) 入口接线**：`FxEnvState::advance_frame` 追加 `lightning.advance(dt)`（环境总推进 FUN_6f770670 内序＝贴花链→闪电尾段 0x6f770705；pool₂/天气与闪电相对序未钉＝EV2 B 列举序不作序证据，登记）；调用点仍零（dt 源 [CGameUI+0x238] IdleTick 归帧宿主建模窗）。
- **(d) 置脏站图/Duration**：既有入口零改动——add(_ex)/move(_ex) 置脏、set_lightning_color 不置脏（套件锁定）；记录 setter 三站（SetA/SetB/AvgSegLen）无产品公开面不落（登记）；Duration(+0x44) advance 零触碰（EV3 A 负结论维持，套件钉位型不变）。
- **消费期新登**：勘误候选＝`e0313c-fxenv-ev3-emu.txt` U.frame1-rng 行注释「两代各 3×(n−2)=9 步」算术笔误（n=10 应 24 步/代；钉值与 48/72 步全链机械一致，检查无涉注释）——归 E-0313 取证归属窗，不改证据原文；病态输入沿留（advance_record 对 None 不猜分支：相位已推、②③不动、脏位保持）；跨记录共享缓冲容量演化未取证（U 向量单记录）。
- **验证**（定向口径；全量未跑——多窗口令 2026-12-05）：隔离树（git archive HEAD=ecc71e74＋本窗文件叠加、独立 CARGO_TARGET_DIR、testdata Junction）：新套件 `battle_fx_env_e0313c` **6/6**（E12 开局/T3 残留 18 步复现/F 五向量〔钉 0x3f4ccccd/0x3e9999a0/NaN/0xbe99999a〕/U 三帧全链逐位〔10 点 blend＋UV 20 对＋索引字 20＋RNG {0xd050bd26,0x78b07c08}→{0x05e9f8ce,0x18641444}＋缓存命中 canary〕/M 逆序旗跳＋dt 位型/置脏站图/Duration 只读/入口联动）；`battle_fx_env_e0313b` **8/8**（E12 段改写后）；同域回归 `battle_fx_env_e0313` **8/8**、`jass_rng_core_e0253` **15/15**、`native_coverage_audit_e0211` **15/15**（零 native 表变动）；`cargo check -p war3 --all-targets` EXIT=0；rustfmt 四文件过；`evidence_index_format` 隔离树（HEAD＋本窗两 blob 叠置）**5/5 EXIT=0**。先红后绿实案＝首轮 e0313c 5/6 红（测试自身把累计审计轨迹断成 is_empty，产品码无涉）修后 6/6。
- **账目**：e0313.md「消费注记三」＋EVIDENCE E-0313 行两 token（BLOBFILE）＋TRACKS TR-BATTLE 行头插 R126 段（BLOBFILE）＋本台账本节＋任务记录 `.zcode/plans/battle-fxenv-w4-consume-20261207.md`。沿留移交＝帧宿主接线（IdleTick dt 源）/pool₂·天气逐帧/E13 贴花弹压半边/E11 光照接线/病态输入/跨记录缓冲演化/SetA·SetB·AvgSegLen setter 三站。

## R127（2026-12-07 FXHOST-W 纯消费写码窗：E-0313「增补（FXENV-EV2）」B 节帧宿主＋E-0231 事实G 消费——正常对局帧链接线 IdleTick 累计消费面（读 +0x238→advance_frame→帧尾清零 0x6f368a51）；零 REA job、零新 E-ID、零 War3.exe 启动/attach）

- **(a) 接线面**：`world_entry/drive.rs` `frame()` 泵步后帧宿主步＝CGameUI 每帧宿主 `FUN_6f368480` 中段序（E-0313 EV2 B 节）：中段读 `[CGameUI+0x238]`（IdleTick 载荷累计——本帧泵步经 tick_runtime dispatch_event→IdleUi.on_idle_tick 写入，事实G FUN_6f361830）→ 车道在则 `fx_env_mut().advance_frame(dt)`（W4 内序 TextTag→贴花→闪电零改动）→ 帧尾清零（`mov [esi+0x238],0` @0x6f368a51 字节钉直写语义、无车道分支）。`FrameDriver` 零改动随链获得（接线在 chain.frame 内）。
- **(b) 门与域**：帧宿主步门＝`host.cgameui_present()`（宿主 vt 派发域；与累加写门同一读数域——事实G CGameUI getter 门同型）；门关帧零累计（dispatch 既有门）零消费（步不达）两侧同眠。+0x23c 累计、精灵显式时钟 [0x6fbe3d70]、世界时钟沿现有入口（U-FH-4 不接线）。
- **(c) 缺证调用边登记（U-FH-1..4，归 E-0313 取证归属窗）**：①FUN_6f368480→FUN_6f770670 实参同源未逐句 byte-pin（按同值承载＝清零在两推进后，若实参确为 +0x238 严格等价）；②帧宿主与泵主循环一帧内相对序未证（产品取泵累计→消费同帧序）；③走时门关/暂停态帧宿主照跑未证（产品=过顶门即跑，门关帧 dt 恒 0）；④+0x23c 帧头取出清零→[+0x390] 与显式时间槽段不接线＝精灵显式时钟域（E-0332 S5），async_secs_23c 维持累加不清、+0x390 无承载。
- **(d) 验收**：新套件 `world_entry_fxhost_e0231_e0313` **6/6**（帧入口驱动：累计进推进〔journal IdleDownstream＋TextTag age/闪电 uv_phase/贴花 tick 位型〕＋帧尾清零／ts 停走帧 dt=0 无重复消费〔逐位不变〕／退出 frame=Err 冻结／无车道清零照跑＋0x23c 留存／门关两侧同眠／FrameDriver 路径同链一致；断言全走实际环境状态与既有报告读数，零 advance_frame 直调）。同域回归（定向口径）：tick_runtime_e0231 **25/25**＋battle_fx_env_e0313c **6/6**＋battle_fx_env_e0313b **8/8**＋battle_fx_env_e0313 **8/8**＋world_entry_e0231 **10/10**＋entry_cmdqueue_e0231 **5/5**＋chain_live_e0231 **10/10**＋world_state_e0212_e0229_e0231 **5/5**＋motion_chain_e0250 **3/3**＋motion_wire_e0250 **6/6**；`cargo check -p war3` EXIT=0（主树；隔离树 git archive HEAD=d2a7b45f＋本窗四文件叠加同数全绿——开工时他窗 render 面短暂编译红＝隔离树保险路径）；rustfmt 四文件过（CRLF 形态保持）。**全量未跑（多窗口令 2026-12-05）**。
- **(e) 账目**：e0313.md「消费注记四」＋e0231.md「消费注记（12-07 FXHOST-W）」＋EVIDENCE E-0231/E-0313 两行各两 token（BLOBFILE）＋TRACKS TR-BATTLE 行头插 R127 段（BLOBFILE）＋本台账本节＋任务记录 `.zcode/plans/world-entry-fxhost-20261207.md`。沿留移交＝U-FH-1..3（帧宿主补证：FUN_6f770670 实参/主循环序/门关照跑）＋U-FH-4（+0x23c 帧头消费段与 [0x6fbe3d70] 归精灵时钟/待机域窗）＋pool₂ TextTag/天气逐帧（另窗）＋E13/E11（各归对应任务）。

## R128（2026-12-07 E11-W 纯消费写码窗：E-0313「增补（FXENV-EV3）」E11（勘后）消费——光照回调三条读数接昼夜光照域可调用边界；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针）

- **开工核对**：War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`／Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a` certutil 实跑与档头一致；查库先行＝EV2 F 节＋EV3 C 节（勘误定谳）＋F 节契约表 E11 行＋emu L.A1–A3/B/C（5 检）＋EV3 static §1/§4（0x6f36ead5/0x6f36eadf 软乘软除站）＋EV2 static §1——命中即引零重复取证。
- **落码**（`crates/war3/src/world_runtime/fx_env/`）：`daynight.rs` 三读数——`read_light_day_blend`＝FUN_6f36ea90 勘后式 `soft_div(soft_mul([light+0x398], T), [light+0x39c])`（复用 softfloat 单源；T＝格 2 `time_of_day` 现有入口）；`read_light_colormap_slot`＝FUN_6f362650 链（[light+0x19c]→[obj+0x34]→槽表 [inner+0x10]→槽 8→[rec+0x1c] 12B；bit4 刷新门＝分派审计臂 vt+4/vt+8、回调体未取证不造重算；obj/host 缺·表越界·槽空显式 None）；`read_light_snapshot`＝FUN_6f36ea70 [light+0x18c] 12B 直拷；`LightDomainState` 新增四装配槽显式输入字段＋两审计字段＋`LightSlotRecord`/`LightSlotHost`/`LightColormapObject` 三型＋九枚偏移/门位常量；`mod.rs` 头注一行。既有 SetDayNightModels/SetSkyModel 槽面（+0x338/+0x33c/+0x354）与读数无交集＝现有入口无可接字段（核查结论入注记五）。
- **验证**：定向四套件主目录实跑＝`battle_fx_env_e0313d` 6/6（新）＋`battle_fx_env_e0313` 8/8＋`battle_fx_env_e0313b` 8/8＋`battle_fx_env_e0313c` 6/6＝28/28（首轮四套件合跑 EXIT=101＝构建期瞬失败未达测试阶段〔多窗并发构建环境〕，复跑 EXIT=0 全绿，日志 `.local/e11w-test-run1.log`）；`cargo check -p war3` EXIT=0＋`--all-targets` EXIT=0；rustfmt 三文件过（daynight.rs/mod.rs CRLF 工作树形保持，字节级核 CRLF==LF 总数）。**全量未跑（多窗口令 2026-12-05）**。
- **账目**：e0313.md「消费注记五」（BLOBFILE 自 HEAD 字节——工作树为陈旧基缺消费注记四尾 39 行，勿用工作树路径）＋EVIDENCE E-0313 行开发/增补两 token（BLOBFILE）＋TRACKS TR-BATTLE 行头插 R128 段（BLOBFILE）＋本台账本节（BLOBFILE）＋任务记录 `.zcode/plans/battle-e11w-lightread-20261207.md`。沿留移交＝三读数消费站接线（帧宿主 FUN_6f184f00／渲染提交）归帧宿主窗/渲染窗；刷新回调体、四装配站、null 路径归 E-0313 取证归属窗。提交号 ca3c252689dc（files changed=8 回读核对＝4 直列＋4 BLOBFILE，零卷入他窗件；committed==blob 四份逐字节全等核过；SKIP-WORKTREE-SYNC 四条＝盘面陈旧基不回写；提交基点 3520e8e2 零他窗交错）。

## R129（2026-12-07 HUD-EV4 纯取证窗：E-0333 增补（HUD-EV4）——Q7 肖像双条全链执行台定谳＋Q8 忙位生命周期与事件臂闭合＋变体消费边界普查；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针）

- 目标与取证件：Game.dll sha256 `e04d1716…` 双探针逐跑断言；`probe_e0333e_hud_ev4_static.py` 194/194＋`probe_e0333e_hud_ev4_emu.py` 110/110，摘要 `e0333e-hud-ev4-{static,emu}.txt` 双跑同哈希（static `3fbe2d52…`、emu `a1e4b11d…`）；零桥 capstone 5.0.7＋uc_emu32（零 REA job）。查库先行命中即引（E-0333 本档四节＋消费注记一二三＋e0333a/b 在档钉＋E-0314/E-0250/E-0264 增补）。
- Q7（详档「增补（HUD-EV4）」节 Q7）：五门独立早退向量 V1a–V1e；懒建 op 面全常量（0xc4B×2、行 0x1b1/0x1bf、底色 0xff23cd00/0xffc3dbff、MasterFont+'PortraitStats'）；**FUN_6f0529d0＝引擎软加（两处非 IEEE 差异登记）**；**FUN_6f053510＝上取整体 ceil（勘误候选 K9——档文「/10」读法作废）**；修饰求和器 FUN_6f46f570（438 条钉）四字段加数接线（vt 预压栈参机制）；缓存先写后比、宽门 0.078125 恰等保留；色段阈等向量（0.6/0.3 常量、0/NaN 红、inf 绿）；**MP 刷新零色写（K8）＋直截断无 ceil（K10）**。
- Q8：清零站 0x6f3924a9 定谳（肖像族域内写/清恰两站＋归属互证）；事件臂 FUN_6f3a0420＝vt+0xc 跳转表五臂（emu S1–S5）；装载编排 FUN_6f3afd10 全链＋触发壳 FUN_6f355ef0；**0x50068 无条件投递＋0x50069 条件＝[ebp+0x14] 有序非零 ∧ [ebp+0x10]>[ebp+0x14]**。
- 变体边界：'PnUA' 落 FUN_6f46f440 默认记录链遍历臂；[变体+0xa8]＝'PnUA' 记录 +0xa8；21 宿主中 11 宿主读 +0xa8（肖像域 6＋其他域 5）逐站钉。CUnit vt 生命槽全镜像唯一。
- 未决移交：FUN_6f46f570 逐字段转录、三臂叶体与重放链、6f7c0480/6f7c0420 体级、'PnUA' +0xa8 语义域；既有未决①②③⑤⑥⑦⑧维持。
- 落码契约 D1/D2 交 HUD-W4 消费窗（portrait.rs 消费点映射：hp_color/hp_text_color 扩阈等、stat_pair 补直截断、set_unit 忙位门补生命周期；新落点＝双条刷新核＋懒建 op 面）。
- 验证：双探针 194/194＋110/110 双跑同哈希；evidence_index_format 隔离树（git archive HEAD＋blob 叠置）5/5 EXIT=0；零 crates/ 触碰。**全量未跑（多窗口令 2026-12-05）**。

## R130（2026-12-07 TIMER-ELAPSED-W 纯消费写码窗：E-0231 增补（JGAP-EV）Q3 消费——TimerGetElapsed elapsed 读数核落 normal native 臂（FUN_6f2148d0 契约：解析门 miss→0.0f；运行支 soft_sub(timeout, soft_sub(due, now))；暂停/未启动支外层软减产品显式 remaining；体内零钳负值保留），结构化拒退役；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针）

- 消费面：`tick_exec::native::timers::timer_elapsed_e0231`（normal native 臂，句柄表＋TimerExtRecord 双门 miss→0.0）；`tick_consumers::timer_get_elapsed_e0231` 退为解析门透传；`TimerExtRecord::remaining/elapsed` 既有零钳位不动（E-0327 D1.2/D1.5 与 TimerGetRemaining/on_timer_pause 消费方沿守）。
- 绑定：now＝族1 会话钟 `family_now()`（vt+0x18 式 `[node+4]−[*(node+0xc)+0x40]`）；运行支 due_time 由 `sync_legacy_timer_start` 写、暂停支 paused_remaining 由 `sync_legacy_timer_pause` 存——既有同步关系复核无新增写点。
- 勘误（本窗登记）：e0231.md JGAP-EV 精度向量位型 0xBD999998 与同句十进制 −0.2999999523162842 及 emu 原始钉 `989999be`（＝0xBE999998）矛盾；按证据真值 0xBE999998 落码与断言（0xBD999998 实为 −0.0750000029）。
- 未决移交（取证窗）：FUN_6f215560 出参深体；原版时间源结构装配（`*(node+0xc)+0x40` 写方）；未启动定时器引擎 remaining 实值（产品以零态记录承载）。
- 验证：`jass_tick_exec_e0211_e0231` 19/19（含新用例 `timer_get_elapsed_reads_elapsed_e0231`：无效句柄 0x00000000／运行 2.75＝0x40300000／暂停 5.75＝0x40B80000／精度 0xBE999998，空参 0）；旧拒用例外其余表内/表外两例保留。**复跑补全（同日他窗落定后，主树实跑）**：`native_coverage_audit_e0211` **15/15**（零 native 表变动）／`tick_runtime_e0231` **25/25**＋同域 `battle_player_trig_geom_e0327` **6/6**／`trigger_journal_e0211_e0231` **5/5**／`evidence_index_format` **5/5**（EVIDENCE 增量后）——合计 75 断言面全绿；期间三度被他窗在途编辑打断（`game_hud/portrait.rs` BarOp/E0308、`portrait/busy.rs` E0533 `BusyOp::LoadChain` 变体改造、`unit_anim/lifecycle.rs` 未用赋值），未用隔离整树构建绕行（用户 12-07 令「只跑当前窗口的修改测试」）。**全量未跑（多窗口令 2026-12-05）**。
## R131（2026-12-07 FXENV-EV4 纯取证窗：E-0313 增补（FXENV-EV4）——光照回调输入装配与帧内消费全链；REA 六 job＋零桥探针 166/166；零 War3.exe、零 attach、零 crates、零新 E-ID）

- **(a) 字段生产者**：[+0x398]=config("Misc","ScaledAnimTime")=60／[+0x39c]=config("Misc","DayHours")=24（值站 FUN_6f35efb0 @0x6f35f624/0x6f35f644＋ctor 零站 @0x6f34a274/0x6f34a27e；参序对照站 FUN_6f26df90；MiscData.txt 真档 sha 430bbacf 双键核过）→回调 A 基线＝2.5×T；[+0x19c] 宿主链＝FUN_6f357810→FUN_6f36d530（域 4 释放＝FUN_6f346ae0 case 4）；[+0x18c..0x194]＝帧宿主每主支帧槽 7 读 12B 直写（0x6f3687ff..0e）＝回调 C 源。
- **(b) 勘误**：光照域＝CGameUI 单例本身（EV2 F 节「[CGameUI+0x3bc] 光照域」作废——+0x3bc＝FUN_6f35efb0 事件管理器）；刷新门＝bit2(0x04)·臂选＝bit1(0x02)（E11 产品常量 0x10/0x04 与 EV3 C 节 bit4/bit2 文字作废；字节 test al,4/al,2）。
- **(c) 注册与记录**：注册恰 6 站（A×3/B×2/C×1，incoming xrefs 全集）；原语 FUN_6f18ecd0（登记即武装 bit2；[rec+0x10/0x14/0x18]=cbfn/ctx/旗 float）；记录＝CSpriteUber_ 内嵌成员 slot0..8↔+0x84..+0x1b4＋vt 五族；结构 +0xd 门（bit0 入列/bit1 臂/bit2 门）＋+0x1c 快照 12B。
- **(d) 刷新三段契约**（注记五未决①闭）：vt+4/vt+8 十体＝tmp 预置现快照→cbfn(ecx=ctx, edx=&tmp, 栈=0)→vt+0xc 提交→`and 0xfb` 清门；刷新回调＝注册的 cb A/B/C 本体。
- **(e) 帧内序 24 站**（探针 §2 字节钉）：inner→槽 7/8 读→天空站（edx=inner）→[+0x18c] 直写→FUN_6f770670(&A,&B,5.0f) 门支→昼站（无零门）→FUN_6f770670(&A,&B,[+0x238])→TextTag→夜站→FUN_6f369370(dt,&inner) 带→[+0x238]=0；**U-FH-1 闭合**＝FUN_6f770670 实参确为 [+0x238]（IdleTick 累计），产品同值承载严格等价；昼/夜/天空三站 edx 全传 inner＝Draw 前通道；Draw 侧 FUN_6f182300 重读槽 7/8。
- **(f) 装载态**：未装载＝昼/夜站无门＋FUN_6f184f00 无空门（静态崩溃面＝前置约定）；首装/重用/卸载四分支字节链（详档 F 节）。
- **(g) 未决移交**：U-13 模型槽 0/1 读侧触发体（装载完成链）＝1 job 级空洞；U-14 FUN_6f133540 体（渲染线）；U-15 帧头段精灵显式时钟域（U-FH-4 沿）；FUN_6f361d00 域语义；脚本侧 +0x39c getter 族未逐。
- **(h) 账目**：e0313.md「增补（FXENV-EV4）」＋EVIDENCE E-0313 行两 token（BLOBFILE 自 HEAD=ec71e74 后基）＋TRACKS TR-BATTLE R131 段（BLOBFILE）＋本节（BLOBFILE）＋任务记录 `.zcode/plans/battle-fxenv-ev4-20261207.md`（工作树直列）。取证件＝probe_e0313d_fxenv_ev4_static.py（166/166，sha 89fbbdd4…）＋摘要双跑同哈希 d29cc7a7…；raw 九件/job 五件入库。提交号 71697251c9b4（files changed=22 回读核对＝4 BLOBFILE＋18 直列，零卷入他窗件；提交基点 b1d8d5de 零他窗交错）；验证＝evidence_index_format 隔离树 5/5 EXIT=0（git archive HEAD=b1d8d5de＋四 blob 叠置、独立 CARGO_TARGET_DIR、testdata Junction，构建 4m06s）；零 crates/ 触碰。全量未跑（多窗口令 2026-12-05）。


## R132（2026-12-07 TRIGCLEAR-W 纯消费写码窗：E-0245 增补（JGAP-EV）Q2 消费——TriggerClearActions 清 `+0x44` 动作链落 normal native 门〔解析门 null/错型静默 void、只清动作链、action_wrappers 按 owner 摘除〕；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针）

- 证据面（查库先行，命中即引）：`0x6f1f90a0` 壳体 11 条＋`FUN_6f278dc0` 逐句（`jgap-ev-static.txt` §Q2）＋`jgap-ev-emu.txt` E5（载荷 rc 1→0 析构恰一次、free 实参序 `(node,0x6fb887e8,-2,0)`、链头清零→循环退出、`[nd+8]=0` 幂等写）；交叉＝`TriggerRemoveAction 0x6f1fa420→0x6f27b7b0`（E-0327 Q3 节点身份摘链）与三联族分立（`8dc0` 动作/`8e90` 条件/`8f70` 事件，e0245 增补）。
- 落码：`trigger_host::clear_trigger_actions`（类型门仅 `TrigObj::Trigger`＋drain `actions` 返回被清进入字）；`TriggerClearActions` 臂由 `TriggerUnsupported` 改 `Ok(void)`；`tick_exec/native.rs` 分派后接 `sync_legacy_clear_actions`（与 AddCondition/AddAction 钩子并列）；`player_trig_geom_natives::sync_legacy_clear_actions` 先类型门再 `retain(owner != t)`——旧 triggeraction 句柄对 `TriggerRemoveAction` 失效，不误删清后同 code 入口的新动作。
- 边界：只清 `+0x44`（条件链/事件注册环/`+0x58/+0x5c/+0x60/+0x74` 全保留）；`TriggerExecute` 调用时快照入 `pending` 的条目不被清链回收（产品现状钉值）。未决 U-2＝执行期清空对已排队动作的时序影响缺证（待证调用站 `0x6f1f90a0`→`0x6f278dc0` 与 `0x6f1f9100`→`0x6f279d30`→`0x6f279d80`，保留现有队列行为）；U-1 `vt[0]` 析构深体（句柄表注销，包装失效语义为产品协议选择）；U-3 `FUN_6f278690` 插入位未逐（沿添加序）；U-4 `FUN_6f1205ce` 节点 free 深体沿留。
- 验证（主目录定向实跑）：`jass_trigger_e0211` **7/7**（新 2 测：宿主层类型门/空链/重复清空/多动作/旁路触发器/只清动作链/队列分立；VM 面旧动作不调度＋清后重注册同入口恰一次）＋`battle_player_trig_geom_e0327` **7/7**（新 1 测：包装同步/旧句柄 no-op/新句柄精确摘除/计数保持）＋`jass_tick_exec_e0211_e0231` **19/19**＋`native_coverage_audit_e0211` **15/15**＋`evidence_index_format` **5/5**；`cargo check -p war3` EXIT=0；rustfmt 五文件 `--check` clean。**全量未跑（多窗口令 2026-12-05）**。
- 账目：`docs/evidence/e0245.md` 消费注记（直列）＋EVIDENCE E-0245 行开发/增补 token（工作树＝HEAD＋单行增量，残差核过）＋TRACKS TR-BATTLE R132 段（同上）＋本节（自 HEAD 字节构造 BLOBFILE——工作树陈旧基缺 R131 段，不用工作树）＋任务记录 `.zcode/plans/battle-trigger-clearactions-e0245-20261207.md`。


## R133（2026-12-07 HUD-W4 纯消费写码窗：E-0333 增补（HUD-EV4）D1/D2 消费——肖像双条刷新核 FUN_6f3bb8c0＋忙位生命周期；实现经代提交 0cae1c8c 入库；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针）

- 证据面（查库先行，命中即引）：E-0333 本档「增补（HUD-EV4）」节 D1/D2＋勘误 K8/K9/K10＋变体消费边界；双摘要 `e0333e-hud-ev4-{emu,static}.txt`（emu 110/110 a1e4b11d…／static 194/194 3fbe2d52…，LF 归一身份钉入套件）；softfloat 查库命中＝`soft_add`（FUN_6f0529d0）与 `soft_f32_to_i32`（FUN_6f052f30）E-0250 在档转录零重转录（emu §1/§3 向量转为其验收钉——inf→0/NaN→0x80000000 域外位形逐式核算一致）；`soft_ceil`（FUN_6f053510，63 条钉）新增入 softfloat 单源（后经 arch R3 下沉 math，转发壳路径保持有效）。
- 落码：`portrait/bars.rs`（`refresh_bars` 五门连判〔门⑤对象＝池解析记录、HP 段位 8＝wrapper——两对象分立按探针 setup_case 实证〕／懒建单块双条 op 面／修饰加数站序对 `BarAddends` 显式输入〔未决①〕／HP ceil 链＋MP 直截断 K10／缓存 `[+0x248..+0x254]` 无条件先写后比＋两对全等短路〔cmp/jne/je 字节距重构与档文契约句一致〕／宽门恰等无序保留／色段阈等·K8 刷新路零色写）＋`portrait/busy.rs`（`load_orchestration` 写站 0x6f3afd4d＋无条件投 0x50068＋条件投 0x50069〔f2 有序非零∧f1>f2〕／`clear_busy` 清零站 0x6f3924a9→取消 0x200/0x21c→清肖像体→尾调／`clear_portrait` busy≠0 早退门／`dispatch_event` 跳转表五臂〔0x50065/66/67 忙门＋余门显式输入＝未决②；0x50068 无忙门；0x50069 取消+0x21c＋FUN_6f3afc70(p,[+0x260],0)；尾调恰一次〕／`load_trigger` ∈{1,3} 分支装载＋偏好 0x21 惰读）＋`portrait.rs`（`Portrait` 增 +0x238..+0x260 域列、`SetUnitEnv` 增 `bars::BarInputs`、`set_unit` RefreshBars 站接 D1 核——解析记录/存活门/位 8/法力上限门同源单取）。
- 边界与沿留：测宽 FUN_6f0c0580/懒建分配回值/编排路径与模型帧查询/事件载荷＝显式输入（不建模渲染域与分配器）；渲染态对＝op 面；`FUN_6f32ff90`/`6f186fc0`/`6f7c0480`/`6f7c0420`/`6f3b3370`/`6f357690`/`6f3afc70` 体级＝op 面（未决③）；`soft_trunc` −inf 位形（未决⑤）与 `soft_ceil` 非规范 NaN 载荷恒等性沿留；屏上零 quad。消费期新观察＝门⑤与位 8 两对象分立＋缓存去抖 cmp/jne/je 字节距重构＋emu O3/O6 两布景。
- 验证（主目录定向实跑）：`battle_hud_e0333d` **18/18**（emu §1–§6 全向量＋static 行钉＋接线生命周期；套件三轮自纠录任务记录）＋`battle_hud_e0333` **28/28**（Portrait/SetUnitEnv/set_unit 机械更新断言零改写）＋`battle_hud_e0333b` **12/12**＋lib `game_hud::` **19/19**＋`cargo check -p war3 --all-targets` 零错＋rustfmt 六件（fmt 后复跑全绿）。lib 全量 3 红＝`fdf::fields::listboxitem_apply`（1d12f15c 既有态、与本窗零交集，0cae1c8c 已记录待菜单线刀修）。**全量未跑（多窗口令 2026-12-05）**。
- 账目：实现＋套件＋任务记录首版＝代提交 `0cae1c8c`（他窗规范代提交，信息完整记录刀面与验证，干净退场不重复提交）；本笔＝e0333.md 消费注记四（直列）＋EVIDENCE E-0333 行开发列 token（BLOBFILE 自 HEAD=c89f28e8 字节构造，锚唯一预验）＋TRACKS TR-BATTLE R133 段（BLOBFILE 同法）＋本节（BLOBFILE 同法）＋任务记录收班节＋六触及文件 rustfmt 格式形（直列，代提交快照先于末轮 fmt）＋evidence_index_format 隔离树。

## R134（2026-12-07 Q8VER-W 纯消费写码窗：E-0319 增补（JGAP-EV）Q8 消费——VersionSupported 表初始化写门落码＋窄会话门输入接线；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针）

- 证据面（查库先行，命中即引）：E-0319 增补（JGAP-EV）Q8 节＋`evidence/summaries/jgap-ev-static.txt` §Q8（写站 0x6f029a37／门序／阈值 [1,2]／循环 0x40·0x20 步界）＋`jgap-ev-emu.txt` E7（写值段直驱四向量＋写门 jae 毒化保持）；E-0328 §5.2 VER-S1（读体 0x6f029ba0，本窗零触碰）；两摘要＋两探针 blob（git show HEAD 正身）SHA-256 与 e0319.md 登记前缀逐一吻合（工作树 CRLF 检出形勿直读哈希）；JGAP-EV＝零桥 capstone＋uc_emu32 窗，无 REA raw。
- 落码：`world_runtime/misc_ui_flow/flow_save.rs`（`VERSION_SUPPORTED_THRESHOLDS=[1,2]`＋`VersionSupportedSlotGates{record_hit,version_string_match}`＋`version_supported_write_value`〔0x6f029a2d cmp+sbb+inc 无符号幂语〕＋`version_supported_slot_write`〔三门序·任一不过返 None＝跳写〕＋`version_supported_table_init`〔循环转录·跳写保留原槽值〕）＋`tick_exec/records.rs`（`MapHostState.version_supported_gates` 窄字段＋version_supported 注记更新）＋`misc_ui_flow_natives/flow_save.rs`（VersionSupported 臂＝显式表优先→无表时会话版本＋门输入齐备则从零表推导→缺失分列结构化拒〔版本缺失／门输入缺失两具名〕）＋mod.rs 头注同步。
- 边界与沿留：记录名表 [0x6fb592d0]／匹配三元 [0x6fb592d8] 静态内容与 FUN_6f1206dc/6f0545c0/6f313340 深体＝JGAP-EV 沿留移交原域→两门建模为宿主显式注入（自动接线所缺字段登记）；VersionGet/VersionCompatible/存读档零触碰（本窗只动 VersionSupported）；会话输入来源核对＝map_host.version 无产品写方、生效时点＝native 分发现读（VersionCompatible 同面），无现成运行模式/初始化条件来源可自动接线→按宿主输入接口交付（地图格式版本/文件后缀/War3x.mpq 不接入不替代）；写值 -1 无符号边界＝转录推论不宣称运行期哨兵行为；共享审计头注拒因叙述（行 819）被 Q8 超越但分类断言零变化→归审计归属窗合入（本窗零触碰审计文件）；台账工作树陈旧基（缺 R133 段）→本节自 HEAD 字节构造 blob。
- 验证（主目录定向实跑）：`battle_misc_ui_flow_e0328` **31/31**（新增 version_supported_init_station_vectors：摘要双锚＋钉值行复读＋E7 四向量＋单门跳写×3＋零表 RoC [0,0]/TFT [1,0]＋毒化保持×2＋无符号边界＋域外 -1/2）＋`battle_misc_ui_flow_e0328_bridge` **14/14**（新增 version_supported_init_bridge：三类结构化拒分列／RoC·TFT 两合法槽布尔回执经正常 native 入口／门输入不过保持零／显式表优先含会话输入缺失仍直读／域外拒；旧拒因断言同步更新）＋`native_coverage_audit_e0211` **15/15**（VersionSupported 保持 ArmedReject 断言零变化）＋`cargo check -p war3` EXIT=0 本窗零警告＋rustfmt 七件 --check clean（fmt 后复跑全绿）。开工时他窗在途（daynight.rs/timers.rs）编译红不涉本窗面，其收敛后本窗全绿。**全量未跑（多窗口令 2026-12-05）**。
- 账目：e0319.md 消费注记一（直列）＋EVIDENCE E-0319 行增补 token（工作树==HEAD 直列核过）＋TRACKS TR-BATTLE R134 段（直列）＋本节（BLOBFILE 自 HEAD 字节构造）＋任务记录 `.zcode/plans/battle-jgap-ev-q8-consume-20261207.md`。
## R135（2026-12-07 JGAP-Q1-W 纯消费写码窗：E-0269 增补（JGAP-EV）Q1 消费——注册链①型门 21 站返面落 native 边界；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针）

- 证据面（查库先行，命中即引）：E-0269 本档「增补（JGAP-EV）」Q1 节＋摘要 `evidence/summaries/jgap-ev-static.txt` §Q1（91/91 双跑同哈希）＋raw `e0211q`（out-20261114140437-…-iw92.json 在库纯消费；本窗开工复验＝`content[].text` JSON 解析 normalized_result 21/21 ok、subject digest `e04d1716…` 与基准同、21 体全含 `FUN_6f1d1410`、VA 集与 REGISTRATION_FAMILY 全对合）＋取证窗任务档 `.zcode/plans/battle-jgap-ev-20261206.md` §定谳 1。
- 落码（`tick_exec/native/timers.rs` 三臂＋`tick_exec/state.rs` accessor）：①TimerEvent 专臂 register Err→journal＋`Ok(handle_slot(0))`；②UnitEvent 专臂 register Err 同改（值域外早返沿守不动）；③通用臂 `Err(TriggerNotResolved)`→journal＋空句柄（UnknownNative/Domain/RegionAbsent 三条沿守）；④GameStateEvent 双登记防御位 TriggerNotResolved→空句柄（OutOfDomain 结构化拒沿守）。返回值映射＝native 边界；底层 registry 门（`trigger_events.rs`/`variable_events.rs` 的 TriggerNotResolved 判定）沿守不改。新只读 accessor `game_state_subscriptions()`＝副作用验收观察面。
- journal VA 订正单源化：TimerEvent/UnitEvent 两专臂旧 `va::FN_SUB_TIMER_EVENT`（订阅体 0x6f25cce0）误锚→REGISTRATION_FAMILY 行 VA（实际入口 0x6f1f9d60/0x6f1fa060）；GameStateEvent 硬编码 0x6f1f9650→`nat.va`；每失败恰一 `RegistrationRejected`。
- 边界：值域门返面沿各自证据契约（e0253 §3 三名 inline cmp/jmp→0 已载，其余 raw 在库同构未逐＝不冒充，统一消费归后续循环）；区域缺席 RegionAbsent→空句柄（E-0267 §6）；UnitEvent 值域外早返静默形与通用臂 Domain 拒 journal+Err 的不一致＝值域门域沿留；GameStateEvent 双登记次序（register_binds 先行成功→gs.register 失败时主表已落一行）＝现行行为沿守。
- 验证（主目录定向实跑）：`trigger_events_e0211` **11/11**＋`trigger_journal_e0211_e0231` **5/5**（GameStateEvent 死句柄断言 Err→空句柄，rejected 计数 3 保持）＋`jass_tick_exec_e0211_e0231` **20/20**（新测 `registration_gate_reject_returns_empty_handle_all_21`：21 名×{零句柄,timer 错型}×值域内枚举→空句柄＋恰一拒边 va=nat.va＋零副作用〔registry/GameState 登记/点火目标〕；区域缺席与非零 region 对照）＋`native_coverage_audit_e0211` **15/15**（Trackable 两名空参 ArmedReject→ArmedOk：35/35 拒绝集空；全表 **1179/112/0/0/0**，拒因直方图零注册链拒因＝注册族 20 名 ArmedReject 清零）＋同域 `battle_doodad_audio_e0324` **4/4**＋`cargo check -p war3` 零错＋五触及文件 rustfmt --check clean。**全量未跑（多窗口令 2026-12-05）**。`evidence_index_format` 4/5＋1 红＝E-0313 增补段 55 字超限（并行光照窗在途增量，非本刀行；本刀 E-0269 新段 37 字合规）。
- 账目：`docs/evidence/e0269.md` 消费注记（直列）＋EVIDENCE E-0269 行增补 token＋TRACKS TR-BATTLE R135 段＋本节（共享三文档 blob 自 HEAD 字节构造——台账盘面为陈旧基缺已入库 R133 节，不用盘面）＋任务记录 `.zcode/plans/battle-jgap-q1-20261207.md`。号位：Q8VER-W 先行认领 R134，本窗让号 R135。


## R136（2026-12-07 EV4-W 纯消费写码窗：E-0313 增补（FXENV-EV4）A–E 消费——门位勘误落码＋槽刷新分派全式＋MiscData 两键装配＋帧宿主光照读序窄接线；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针）

- 证据面（查库先行，命中即引）：E-0313 增补（FXENV-EV4）A–E 节＋摘要 `e0313d-fxenv-ev4-static.txt` §2–§7（166/166，sha d29cc7a7…）；EV3 emu L 节（L.A1 `0x3eaaaaab` 位型）；raw 复读（lightdom5 job）＝vt+4/vt+8 十体伪码；交叉＝E-0336 事实①/Q7＋E-0332（两臂行为差与有序插入条件双源）；开工双二进制 certutil 与档头一致。
- 落码：`daynight.rs`（`SLOT_GATE_REFRESH 0x10→0x04`·`SLOT_GATE_VT8 0x04→0x02` 勘误采纳＋`LIGHT_SLOT_INDEX_SNAPSHOT_SRC=7`＋`LightSlotRecord` 全字段〔cbfn=`LightSlotCallback{DayBlend,ColormapSlot,Snapshot18c}`＝注册 cb 本体/flag/wide_refresh/审计〕＋`read_host_slot`＝`FUN_6f18e700` 全式〔门 bit2 分派；vt+4 臂＝预置→cbfn→提交（4B/12B 按族）→只清门；vt+8 臂＝预置→cbfn→**无提交**；空回调仅清门；非刷新位保留；缺宿主/缺槽 None〕＋`FUN_6f18ecd0` 注册原语两落点〔模型自身槽 0/1＝cb A/B/C 六注册站·ctor 门初值 slot0=1/slot1=0·重用再武装＋装载请求重发；宿主槽面＝`register_host_slot_callback`（槽 7/8 绑定站未取证＝显式输入）〕＋`LightDomainConfig::from_miscdata`（缺节/缺键出参默认 0，push 0 钉；真档 60/24）＋`apply_light_domain_config` 值站形〔运行期调用点未建＝显式入口〕）＋`fx_env/mod.rs`（advance_frame 内序勘正＝⑬环境推进先⑭池₁ TextTag＝EV2 B 中段序勘误，地址序 0x6f368892<0x6f3688ba）＋`world_entry/drive.rs`（帧宿主步 EV4 E ②③⑤⑦＝槽 7 读→槽 8 读→天空站边界→槽 7 二读 12B 写 snapshot_18c；⑧5.0f 门站不接线）。
- 勘误候选/未决登记：EV4 D「vt+4/vt+8 十体＝三段契约」对 vt+8 半边过度概括（raw 伪码 0x6f187610/650/6e0/720 四体无预置无提交＋E-0336 事实①「槽2 调回调后不回写」双源互证）——取证窗 byte-pin 复核候选；`vt+0xc` setter 四体（0x6f184be0/c00/ce0/d30）宽未逐（4B 按 E-0336 承载、12B 按预置宽＝推断登记）；658 槽 0 族 cbfn 空臂不可达不承载；宿主槽 7/8 cbfn 绑定站未取证；U-13/U-14/U-15 沿留；FUN_6f1398e0(&A)/[+0x380] 3.0f 门/[+0x38c] 门写方/FUN_6f0a2300 走查门/⑫⑯模型站/⑳㉒带＝未接线站逐条登记（任务记录 §未决）。
- 验证（隔离树定向实跑＝git archive HEAD＋本窗五码件与两文档叠置、独立 CARGO_TARGET_DIR、testdata Junction）：`battle_fx_env_e0313d` **8/8**＋`world_entry_fxhost_e0231_e0313` **7/7**（新面七＝帧入口读序 log[7,8]＋snapshot_18c 二读 12B＝L.A1 位型＋canary＋IdleTick 推进与帧尾清零保持）＋同域回归 e0313 8/8＋e0313b 8/8＋e0313c 6/6＋world_entry_e0231 10/10＋entry_cmdqueue_e0231 5/5＋tick_runtime_e0231 25/25＋evidence_index_format 5/5；主目录同套件同数全绿（混合树，他窗 tick_exec/misc_ui_flow 在途）；`cargo check -p war3` EXIT=0、`--all-targets` EXIT=0；rustfmt 五触及文件过。**全量未跑（多窗口令 2026-12-05）**。
- 账目：`docs/evidence/e0313.md` 消费注记六（直列——窗初工作树＝HEAD 仅本窗增量）＋EVIDENCE E-0313 行两 token（BLOBFILE 自 HEAD=`10a20a7c` 字节构造，段界分号勘误自纠一笔）＋TRACKS TR-BATTLE R136 段（BLOBFILE 同法）＋本节（BLOBFILE 同法）＋任务记录 `.zcode/plans/battle-fxenv-ev4w-20261207.md`（工作树直列）。号位史＝R134 他窗 Q8VER-W 认领（`5f32dc45`）、本窗让号改 R135；R135 又他窗 JGAP-Q1 先提交（`10a20a7c`）保号，本窗按交接注记新基重放再让号定 R136。收班＝提交 `b15b927c2242`（files changed=10 回读核对＝5 直列码件＋e0313 注记六＋任务记录＋三 BLOBFILE 净增量 9/2/2 行；父基 `e987e755` 仅触其窗任务记录＝blob 基点有效零回退；三共享文档盘面 SKIP-WORKTREE-SYNC 不回写，TRACKS 盘面本窗已同步 HEAD）。**全量未跑（多窗口令 2026-12-05）**。

## R139（2026-12-07 JGAP-Q4-W 纯消费写码窗：E-0269 增补（JGAP-EV）Q4 消费——owner 写原语 FUN_6f67b5b0 逐站落 SetUnitOwner 真臂；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针）

- 证据面（查库先行，命中即引）：E-0269 本档「增补（JGAP-EV）」Q4 节＋补记九包装形状（SetUnitOwner 0x6f1f7870 双解析门→6f67b5b0(槽字节, flag, 1)）＋摘要 `jgap-ev-static.txt` §Q4（asm 逐站 0x6f67b5b0..0x6f67babf＋[PASS] 8 行）＋`jgap-ev-emu.txt` E6（E6a 同主快路零人口调用/owner 保持；E6b 人口对旧 0xfffffffd/新 0x3 位级＋终写 0x22）＋raw e0211q 在库纯消费；上游互链＝E-0327 D4.2 人口原语互证（adjust_player_food_used 面）＋E-0318 flags_64/type_data 面复用。
- 落码（`tick_exec/native/units.rs` SetUnitOwner 臂拒面改真臂＋`owner_transfer_6f67b5b0` 私有转录法＋`OwnerTransferRecord`/`OwnerChangeEvent` 承载型＋`tick_exec.rs` 四域字段＋`state.rs` 八 accessor＋`native.rs` mod pub(crate)）：①同主快路零副作用零登记（emu E6a）；②双解析槽键读面（null 解引用面=包装门保证注记）；③USER 门（读序同 GetPlayerController 缺省 5）；④选区支两门（[unit+0x20] bit0∧[unit+0x5c] bit0x100）；⑤科技树 else-if 两对（bit8/bit0x10@旧主·bit1/bit2@新主，基型）；⑤′型别顶替显式输入（vt+0x368 门沿留）；⑥⑧[player+0x80] food made 掩码格 ±delta＋[player+0x248] 无符号 max 上限维护（产品承载面新增＝显式输入缺省 0）；⑦人口对=adjust_player_food_used（FUN_6f23dac0 面，emu E6b 位级）；⑨本机槽门 local_slot_host28 显式输入（与 map_host.local_slot[+0x2a] 载体分立——张力注记既有，裁决归归属窗）；⑪终写 [unit+0x58]=新槽＋0xd01a2 事件记录六字段承载（vt+0x10 post 派发体沿留）。
- 边界与沿留：深尾段整体（race 门臂 FUN_6f67fa80/0x80000·0x40000 位站门 callee/vt +0xb4·+0x194·+0x1cc 三站/尾链含 [unit+0x5c]&~4 尾写）＝依赖接口沿留（未决①）；⑩选区集值 FUN_6f64d6f0/660 深体未取＝差不可算；行为面扩散观察＝SetUnitOwner 拒→真臂后此类函数不再中途拒停（melee/停点系不在定向清单，全量口径归收班/验收级）。
- 验证（主目录定向实跑，混合树＝E0292-W R138 已入库、HUD-W5/UANIM-EV4 两窗在途）：新套件 `battle_unit_owner_e0269` **10/10**（emu 钉值机械解析＝引号/等号语境 hex token u32 回绕读法）＋同域回归 native_coverage_audit_e0211 **15/15**（空参分类 SetUnitOwner ArmedReject→ArmedOk＝全表 **1183/108/0/0/0**＝R138 班 1182/109 基上 +1/−1）＋battle_unit_attrs_e0318 7/7＋battle_player_trig_geom_e0327 7/7＋melee_closure_audit_e0269 1/1＋jass_trigger_e0211 9/9＋jass_tick_exec_e0211_e0231 20/20＋battle_boolexpr_e0211 80/80＋evidence_index_format 5/5＋`cargo check -p war3` EXIT=0 触及件零警告（units.rs 既有 drop(rec) 死释放警告顺修＝行为等价）＋六触及件 rustfmt --check clean（tick_exec.rs CRLF 恢复）；`--all-targets` 因他窗 HUD-W5 在途件 battle_hud_e0333e.rs 破编译＝非本窗文件零触碰如实登记。**全量未跑（多窗口令 2026-12-05）**。
- 账目：`docs/evidence/e0269.md` 消费注记（直列）＋EVIDENCE E-0269 行 token＋TRACKS TR-BATTLE R139 段＋本节（三共享文档 BLOBFILE 自 HEAD=c6996e92 字节构造）＋任务记录 `.zcode/plans/battle-jgap-q4-owner-20261207.md`。号位史：初认 R138 与 E0292-W 撞，其先提交保号（65ce2bfd），本窗让号 **R139**。

## R138（2026-12-07 E0292-W 纯消费写码窗：E-0292 勘误候选消费——DestroyForce/RemoveRect 延迟关系解除请求登记落码＝槽族六名全齐；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针）

- 证据面（查库先行，命中即引）：E-0292 §③/§④/定谳 1–2/消费契约＋消费注记一/二（Timer·Group·Location 先例形）＋E-0245 §4/§5（两入口调用形状＝解析→vt+0x5c 间接跳）＋E-0245 增补（JGAP-EV）Q2 勘正（「销毁=vt+0x5c」读法勘正为延迟请求登记）；原始输入核验＝raw `out-20261119002324-e0290n-fr-slot23-djx4.json`（本窗 `content[].text` JSON 解析：`read_bytes 0x6f97066c`（CForce vt 0x6f970610+0x5c）与 `read_bytes 0x6f970df0`（CRectWar3 vt 0x6f970d94+0x5c）双读 `bytes_hex=d085036f`＝LE 0x6f0385d0 双成立；open_binary digest=e04d1716…基准同）。
- 落码（六件）：`tick_exec/native/collections.rs` `DestroyForce`/`RemoveRect` 两臂＝键命中（`forces`/`rects` BTreeMap 域）置 `destroy_requested` 一次性旗标（幂等静默），miss（null/未知/跨域句柄）静默 void，**不除名容器/不清成员掩码或边界**（真回收=PrRelation 请求泵=未决①沿留；已请求对象读侧 IsPlayerInForce/GetRect* 照常命中=泵未跑行为）；`records.rs` ForceRecord/RectRecord 增 `destroy_requested` pub 字段；`world_runtime/player_trig_geom/geom_region.rs` `clamp_and_fold_rect` 构造恒 false（引擎核无销毁态语义）＋`move_rect_to` 平移核携旗；`player_trig_geom_natives/geom_region.rs` SetRect/SetRectFromLoc 分派层整记录替换保留旧旗（MoveRectTo/MoveRectToLoc 经携旗核零改）；`misc_ui_flow_natives/world_aux.rs` GetWorldBounds 构造补 false。
- 测试：`jass_tick_exec_e0211_e0231` 断言段改落首调登记/重复幂等/无效句柄三态（null/未知/跨域 rect·filter→force、force·filter→rect）/读侧保持/MoveRectTo·SetRect 旗标保留/RectFromLoc·GetWorldBounds 共用分配入口同形；`battle_boolexpr_e0211/walkform.rs` 拒面发生器 `DestroyForce(ff4)`→`GetTournamentScore(null)`（presentation 臂无条件结构化拒＝锦标赛走查 visitor FUN_6f24d610 体未逐〔E-0278 面③〕，native_table `(Hplayer;)I` 可编译）——「首跳 Err、后继两跳 Ok」覆盖不变；JGAP-Q2-W 收班后工作树交接（domain.rs 完好/nested.rs 残片＝`let src = "\`＋`type trigger` 行被吞致 Rust 源泄漏进 JASS 串编译残片）按其完好 domain.rs 同款意图补全该两行并连同提交（其注释「`DestroyForce` 亦已同形翻面〔Force/Rect 对齐刀〕」＝对本刀显式衔接，两窗独立选型收敛同名）。
- 验证（主目录定向实跑）：`jass_tick_exec_e0211_e0231` **20/20**＋`battle_player_trig_geom_e0327` **7/7**＋`battle_boolexpr_e0211` **80/80**＋`native_coverage_audit_e0211` **15/15** 只跑零改（两分类 ArmedReject→ArmedOk；族锁只锁有臂数不变；全表 **1182/109/0/0/0**＝R137 基 1180/111 上 +2/−2）＋`cargo check -p war3` EXIT=0 触及文件零警告＋触及八码件 rustfmt --edition 2021 clean（CRLF 七件纯行尾核过）。首跑暴露本窗断言期望笔误（SetRect x1=-5 折叠后 min_x=-5 非 -6）当场修正＝期望笔误非产品行为；过程注记＝第一次 boolexpr 套件跑恰逢并行窗在途编辑中途态（nested 读数红＝cbad 仍 DestroyForce 静默形混合态），修复残片后复跑全绿。号位史：初稿拟 R137 与 JGAP-Q2-W 撞，其先提交保号（`8224e7c2`），本窗让号定 R138。**全量未跑（多窗口令 2026-12-05）**。
- 账目：`docs/evidence/e0292.md` 消费注记四（直列，CRLF 追加）＋EVIDENCE E-0292 行两 token＋TRACKS TR-BATTLE R138 段＋本节＋任务记录 `.zcode/plans/battle-force-rect-e0292-consume-20261207.md`（工作树直列）。

## R137（2026-12-07 JGAP-Q2-W 纯消费写码窗：E-0245 增补（JGAP-EV）Q2＋E-0292 定谳消费——DestroyTrigger 延迟关系解除请求登记落码；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针）

- 证据面（查库先行，命中即引）：E-0245 本档「增补（JGAP-EV）」Q2 节（壳体 12 条全录＋清表原语三联分立）＋E-0292 §③/定谳结论（槽23 `0x6f0385d0` 代理桶查→真体 `0x6f10a830` `[桶+0x20]==0` 幂等门→`CSiRequest<VPrRelation>` 登记；真回收=请求泵=未决①）＋摘要 `jgap-ev-static.txt` §Q2／`jgap-ev-emu.txt` E3（null→EAX=0 静默）·E4（真壳→桶查→真体派发 ECX=桶）＋产品先例 DestroyTimer（本档消费注记）/DestroyGroup·RemoveLocation（消费注记二）；原始输入核验＝raw e0290a（`0x6f0385d0` procedure_assembly 10 条逐条对合）／e0290b（`0x6f10a830` 伪码幂等门＋请求写位）`content[].text` JSON 回读、subject digest 两件=e04d1716…（基准同）＋jgap 双探针 fresh 复跑 static 91/91／emu 31/31（`--check` MISMATCH=stdout 末尾统计行伪影，正文逐字节一致）。
- 落码（`trigger_host.rs` 四处＋`collections.rs` 一行注释订正）：`TrigObj::Trigger` 增 `destroy_requested: bool`（运行态会话状态，save/restore 六字段 wire 无旗标槽=不建模持久化）＋`CreateTrigger` 构造站初值 false＋`DestroyTrigger` 臂=触发器类型门（`trigger_of_mut`）null/未知/非触发器（boolexpr、tcnd/triggeraction 包装）静默 void（null 支 `pop ebp; ret` EAX=0 同形）→命中一次性置位（幂等静默，引擎=桶+0x20 已设→解析门 null 观察面一致）＋零表清/零除名/零队列触碰（conditions/actions/六计数/`pending`/`ring` 不动；`TriggerClearActions` 独立路径沿守三联分立）；DestroyForce/RemoveRect 臂注释订正（「与 DestroyTimer/DestroyTrigger 同策」被本刀推翻→E-0292 定谳＋Force/Rect 对齐未消费沿守口径，纯注释零行为）。
- 边界与沿留：真回收=PrRelation 请求泵（E-0292 未决①）不在本刀，交付截至请求登记；已请求触发器 TriggerEvaluate/TriggerExecute/fire 照常命中（泵未跑行为）；Force/Rect 两名对齐（E-0292 勘误候选登记面）沿守；行为面扩散观察=地图脚本 `Unit*_DropItems` 族含 `DestroyTrigger(GetTriggeringTrigger())`（ev-p2-initbase-consume-closure 在档）拒→静默后此类函数不再中途拒停，melee/停点系不在本窗定向清单、全量口径归收班/验收级；既有 8 处 `TrigObj::Trigger` 站全为 `..` 解构=零波及（本窗逐点核）。
- 验证（主目录定向实跑）：`jass_trigger_e0211` **9/9**（旧「体未取」拒绝断言撤销；新增 destroy_trigger_registers_relation_request_once_e0292＝首次登记+幂等重复+条件/动作/计数保持+队列分立、destroy_trigger_invalid_handles_silent_void_e0245_e0292＝null/未知/boolexpr 节点/包装四无效句柄静默+对象零变化）＋`battle_boolexpr_e0211` **80/80**（domain.rs/nested.rs 发生器 DestroyTrigger(null)→DestroyForce(null)：叶计 0/journal Err 行/后续语句停走覆盖不变，断言改「拒:DestroyForce」）＋`jass_tick_exec_e0211_e0231` **20/20**（并行窗 R135 套件共存绿）＋`native_coverage_audit_e0211` **15/15**（空参分类 DestroyTrigger ArmedReject→ArmedOk，全表 **1180/111/0/0/0**＝R135 班 1179/112 基上 +1/−1；族锁只锁有臂数 64/64 不变）＋`cargo check -p war3` EXIT=0 本窗触及零警告＋五触及码件 rustfmt（trigger_host.rs CRLF 恢复后 --check clean）。号位史：初稿误认领 R136 与 FXENV-EV4W 交接冲突，按先提交保号让至 R137（R134/R135/R136 三窗作业期间入库未触本窗五文件）。**全量未跑（多窗口令 2026-12-05）**。
- 账目：`docs/evidence/e0245.md` 消费注记二＋`docs/evidence/e0292.md` 消费注记三（直列，CRLF 追加）＋EVIDENCE E-0245/E-0292 两行四 token（BLOBFILE 自 HEAD=`b15b927c` 字节构造，锚唯一预验）＋TRACKS TR-BATTLE R137 段（BLOBFILE 同法）＋本节（BLOBFILE 同法，盘面陈旧基缺 R134–R136 节不用盘面）＋任务记录 `.zcode/plans/battle-jgap-q2-destroytrigger-20261207.md`（工作树直列）。

## R140（2026-12-07 HUD-W5 纯消费写码窗：E-0333 消费注记三 (e) 屏上发射边界三件消费——game_hud::emission 屏上发射面落码；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针）

- 证据面（查库先行，命中即引零重复取证）：E-0333 本档「消费注记三」(e) 屏上发射边界清单（HUD-W3 R123 登记）＋增补（HUD-EV2，R107）C1–C6（R111 已消费）＋增补（HUD-EV3，R117）Q1–Q3（R123 已消费）；既有单源查库命中＝simple_render 写站/ hover H9 面/ tooltip build＋replay_build＋final_layout/ build_contract 语料钉/ glue::mousehit::rect_contains（E-0244⑤）/ render::frameui::text 字形发射面（E-0111·E-0217·E-0224·E-0234 菜单线）/ fdf::layout::anchor_x·anchor_y（E-0140①·E-0222③——发射面像素算术的对拍 oracle）；语料档 ResourceBar.fdf（sha16 88a62703a9a8a023）本窗新消费面＝三 INHERITS JUSTIFYRIGHT·Upkeep JUSTIFYCENTER＋Width 0.07578125·全四帧无 FontJustificationV ⇒ Top。
- 落码（新 `game_hud::emission`＋接线小改五件）：锚点像素算术＝anchor_point_px/rect_from_point（九宫点 y-down 公式级换算，套件以引擎原语 c 系往返机械对拍）；(e)①＝frame_text_quads/resource_bar_text_quads（四 String 帧语料锚→矩形→字形 quad——Upkeep CENTER＋宽 0.07578125、余 RIGHT、无 Width 帧折行宽无穷）＋fps_mem_text_quads（同族锚 slot0↔bar id2·高 0.015625·色 0xc0ffff40）＋string_frame_rects；(e)②＝cover_rects（盖锚 own slot2↔文本帧 id2·尺寸位型钉×尺度）＋cover_hit_step（rect_contains 闭区间命中→先离旧（码 6）后进新（码 5）经 hover::enter/leave 派发）＋cover_bindings；(e)③＝tip_quads（tip 矩形＝惰取锚 own8↔+0x428 点 8 y=0.1625＋final_layout 宽高·背景单 quad＋纹理解析闭包·渲染1 ctor 锚·渲染2/3 V1/V2/V4 重锚链·显对游标＝cost_flags 同式·图标0 ctor 锚 y=−0.0040234＋边长 0.009375²＋皮肤名表游标·图标 i>0 ctor 锚 own3↔成本[i−1] 点 5＋0.00625·纹理缺席＝missing 记录＋抑制·gaps 缺口登记面）＋TipQuadEnv/TipEmission；build_contract 增语料常量 FDF_JUSTIFY_CENTER_SLOT/FDF_JUSTIFY_V_UNDECLARED；simple_render/tooltip_frame/session_hud 三模块文档接线注记（行为零改动）。
- 边界与沿留：成本渲染 ctor 锚链 slot/rel/id/y＝EV3 摘要未转录→成本渲染矩形＝显式输入（TipQuadEnv::cost_rects；缺席＝结构化缺口）；字形供给/纹理解析/ui_scale/y_scale/资源条宿主矩形＝显式输入；CSimpleRender 侧发射链逐句同一性＝(e) 登记级沿留；槽序非空间序（Upkeep 在 Supply 右侧）＝扫描序首中承载；离开先于进入＝移动序列工程承载未单证；Deliver op 先于处理器门面＝既有 H9 已验收模型序沿守；背景单 quad（ToolTipBorder 九宫分解沿留）；ResourceBar.fdf Texture 语句（CSimpleTexture 族）非 (e)① 清单沿留；绘制序＝ctor 链序承载（槽9 走查序未消费）；±0 不在锚算术对拍建模集；屏上零像素栅格化（quad/纹理记录＝观察面承载，GPU 接线归渲染线消费窗）；session_hud「屏上文本发射无帧域承载」句按落码实况更新（本链仍透数值面、接入归后续窗）。
- 验证（主目录定向实跑；LNK1104 两轮 --no-run 循环收敛）：新套件 `battle_hud_e0333e` **14/14**（身份钉＝EV3 两摘要 LF 归一 sha256 990e88da…/cb76e98f…；锚算术引擎原语往返；语料档直读 sha16 钉＋矩形 oracle；四帧字形几何/色/markup 染色/FPS·mem；盖矩形命中矩阵与命中步进派发；命中→构建体→replay→quad 全链＋V1 宽位型；V1 精确复现宽高位型；V2 成本形高位型＋图标链＋金色；纹理缺席面——预期值全机械解析）＋同域回归＝battle_hud_e0333 28＋e0333b 12＋e0333b_pins 0＋e0333c 16＋e0333d 18＋game_hud_session_e0255 6＋mousehit_e0244 14＋frameui_e0216 6＋frameui_slotquad_e0222 2＋frameui_texture_e0223 9＋game_hud_e0209 8＋game_hud_render_e0209 2＋game_hud_world_e0209 3＋lib game_hud:: 19 全绿＋`cargo check -p war3 --all-targets` EXIT=0（触及零新警告）＋rustfmt 七触及件（CRLF 保持）；`evidence_index_format` 4/5＋1 红＝E-0269 行 token 段 54 字超限（9a57c1f8 JGAP-Q4-W 已入库行，非本刀文件面——R135 先例同法如实登记）。号位史＝开工认领 R138，班中 65ce2bfd（E0292-W）先提交保号 R138、9a57c1f8（JGAP-Q4-W）保号 R139，本窗让号改 R140。**全量未跑（多窗口令 2026-12-05）**。
- 账目：`docs/evidence/e0333.md` 消费注记五（直列，CRLF 追加）＋EVIDENCE E-0333 行开发 token（BLOBFILE 自 HEAD=9a57c1f8 字节构造，锚唯一预验，净增 +78 字节）＋TRACKS TR-BATTLE R140 段（BLOBFILE 同法，净增 +989 字节）＋本节（BLOBFILE 同法）＋任务记录 `.zcode/plans/battle-hud-w5-emission-20261207.md`（工作树直列）。
## R141（2026-12-07 UANIM-EV4 纯取证窗：E-0336 增补（UANIM-EV4）——R124 沿留六面一次铺满（创建入口归属／死亡站链／0xD01DA 证否／'lga+' 读写面／swim 触发形／init 块真值）；零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID）

- 证据面（查库先行，命中即引零重复取证）：E-0336 事实①–⑩＋增补（UANIM-EV3）＋消费注记一二；E-0247 增补三/四（0xd019f 守卫 FUN_6f65c480、死亡转移树、24 处理器）；E-0333 增补五（'lga+' 写核）＋增补（HUD-EV2）（FUN_6f037350 池解析）；E-0308 Q5（ReviveHero 链）；E-0264（造尸 0x502）；E-0250（31 站分带＋创建核头窗）；e0250g-agile-asm（FUN_6f65aea0/FUN_6f638010 块窗）。
- 新取证＝零桥探针 `evidence/parsers/probe_e0336d_uanim_ev4_static.py`（7/7 断言，sha256 `f1c1fa06e868ea35c0299b5648068d41af589a7d090ec6e28f20490cabf1a272`）→摘要 `evidence/summaries/e0336d-unitanim-ev4-static.txt`（58,583 B，sha256 `ed57273aa71c3c2f6a8c37eecea8299a859e11a4decd847316621001935358eb`）；--write 双跑同哈希＋--check 三跑逐字节一致。
- 面①：31 站恰值（E-0250 分带对账）＋线性流验证 18/17 宿主＋prologue 回扫 1；总命题复验＝凡经 FUN_6f65a140 无条件投出生→站立（0x6f65a3be→FUN_6f66c930 尾段 0x6f66ceb9）；已归属＝造尸包装 FUN_6f630f20（push 0x502）＋CArtilleryPlagueToss（RTTI）＋.rdata 表成员 6＋FUN_6f52ce40/FUN_6f5b8ab0；UNRESOLVED 13 站窗形判读在档；**CreateUnit native 反查证否＝注册臂 FUN_6f1deef0（注册器 FUN_6f7e3710，形 `push ctx; mov edx,名串; mov ecx,fn; call`）薄壳链 0x6f1fba70→0x6f154d30→{6f77167f,6f7712e0}／0x6f1d03d0→0x6f1c3200→{6f1c1380,6f268720} 静态 E8 7 层不见 FUN_6f65a140/6f630f20（断言 C9）——E-0249「工厂真身」直链缺证＝勘误候选；e0336 增补（一）「CreateUnit native→FUN_6f630f20@0x6f630f36」勘正＝该站造尸 0x502 形**。产品 R124 CreateUnit 臂登记＝保守近似维持。
- 面②：slot3 分派三层（选择子表 0x6f67304c→跳转表 0x6f672fe8→stub 带 0x6f672e41..0x6f673050，stub 形 `mov ecx,esi; call 处理器; mov eax,1`）五臂复验（0xD019F→0x6f65c480 等＝E-0247 映射全吻合）；FUN_6f656da0（七步体）恰 3 方全＝slot3 处理器（FUN_6f67edd0=0xD0164/FUN_6f67e780=0xD015E/FUN_6f67ead0）；**0xD0164 投遗体＝FUN_6f676f60**（'A'..'Z' 门＋bit30 门→6f6773b0→6f655ee0→6f66b660→0xD015A/0xD0164；上游含 FUN_6f5afde0 死亡广播去重包装 [edi+0x20] bit7 一次性 or 0x80）；FUN_6f65c480 另 2 E8 方＝CAbilityCargoHold/Bunker/EntangleCargo/DevourCargo/MeatCargo 五 vtable 共用 FUN_6f57dac0＋CAbilityDevourCargo FUN_6f5b6ac0（装填前守卫调用）；**引擎死亡时序＝0xd019f 守卫内死亡转移先于 0xD0164 七步＝death_process_with_death_transition 尾行接线勘正候选（宿主侧切换窗注意）**。
- 面③：0xD01DA 触点全集恰 4 常量站（注册方 FUN_6f3ebc50/投递方1 FUN_6f672880 双站/投递方2 FUN_6f65c620）；**投递方上游＝FUN_6f4ab360（CAbilityChaosBase/Chaos/ChaosCargoLoad vtable＝变节族）＋FUN_6f3ec064＋FUN_6f40a7d0（CAbilityInProgress vtable）域**；**ReviveHero 证否**＝CUnit_ReviveHero（0x6f678380）唯一 E8 方＝native 门 FUN_6f1f3300、体内间接 call 恰 4 站（vt+0xec/0x180/0x130×2）无 vt+8 自投形无 0xD01DA 常量；祭坛完成侧 FUN_6f4effe0 零投递站——「复活 native→0xD01DA」证否（R124 查证闭合）；产品 revive_message_dispatch 模型保留、revive_hero 不动获证否支持。
- 面④：'lga+' 访问器族形＝`edx=[ecx+0xc]; ecx=[ecx+8]; call FUN_6f037350`（容器＝[unit+0x164]）；**读方A FUN_6f03ecf0＝状态字节 getter**（[rec+0x94]→byte [域+0x3f]）＋**FUN_6f03ed10＝byte 置值写形**＋**FUN_6f03ed80＝第六包装 (0x40,0x70)**——e0333 增补五漏登三件；ed40/ed10/ecf0/ee00 四体三通道零引用＝容器 vtable 成员形（vt 未定位＝登记）；初始化体调五访问器（区间判据补站 0x6f66ca4e/5b/69/77/0x6f66c98a）；sym0x80 直调 9 方含 FUN_6f67edd0（0xD0164 处理器死亡时置符号位）。
- 面⑤：bit5 位写站全集恰 4（0x6f655db0/0x6f666e92/0x6f666e9b/0x6f67a869）；**FUN_6f67a860＝三独立入口族**（0x6f67a860 条件置/0x6f67a874 清/0x6f67a880 置——e0336 增补（四）「置+清+置」表述勘正）；**FUN_6f666d50 撞名定谳＝两档都对**（E-0254 相机目标点缓存读出与本面 swim 同步支并存＝多段混合体，0x142 处支＝call FUN_6f631570→置/清）；FUN_6f631570＝FUN_6f030eb0 双位查询（位 2∧位 0x40）返 1；FUN_6f655820 唯一进入＝native 臂 0x6f1db100 尾跳（注册串 'ChooseRandomNPBuilding'——语义链存疑登记）。
- 面⑥：FUN_6f66c930 头段参数分配（edi=[ebp+8]=记录、esi=[ebp+0xc]=块）；**勘正：[unit+0x1fc]←块+0x6c（非「移动记录+0x6c」）**；块+0x6c＝FUN_6f65b3c0(记录) 类型表项（FUN_6f65aea0 尾段 0x6f65b00b）；站序全链＝块+0x6c→[unit+0x1fc]→FUN_6f668680 类型查表（0x6f6686c0 64 项选择子全表 dump：id15→2/id31→3）→FUN_6f03f510(容器,N>>1)→[rec+0xa8]→FUN_6f115350＝移动记录+0x88 高 2 位；**块+0x184/0x188 填充站＝零（静态定谳：FUN_6f65a140 [ebp−0x58/−0x54] 精确站零＋FUN_6f65aea0 尾段零＋FUN_6f638010 ctor 只填 +0x14..0x54＋全 .text disp32 写站恰 2 非块路径）＝创建时 [unit+0x2f8/0x2fc] 为帧栈残留拷贝**——产品 apply_side_init 缺省零＝安全近似（消费窗注记）；+0x1fc 面可填真值（FUN_6f65b3c0 返回值＝运行期显式输入）。
- 账目：`docs/evidence/e0336.md` 增补节（工作树 CRLF 直列＋blob LF 自 HEAD=d1c8ceb5 字节构造，锚唯一预验，归一比对一致）＋EVIDENCE E-0336 行增补 token（BLOBFILE 同法）＋TRACKS TR-BATTLE 概要行 R141 段（BLOBFILE 同法）＋本节（BLOBFILE 同法，+12 行）＋任务记录 `.zcode/plans/battle-uanim-ev4-20261207.md`（工作树直列）。零 crates/ 触碰。全量未跑（多窗口令 2026-12-05）。
- 号位史：开工（HEAD=2023ac28）核定对局台账入库末节 R137，本窗认领 R138；班中 HEAD 前移至 d1c8ceb5——R138（E0292-W，65ce2bfd 先提交保号）/R139（JGAP-Q4-W，9a57c1f8）/R140（HUD-W5，d1c8ceb5）三窗相继先落，本窗让号实取 **R141**（追加前重读 HEAD 末节=R140 核定）。

## R142（2026-12-07 HUD-SESSION-W 纯消费写码窗：E-0333 消费注记五沿留接口消费——session_hud 腿二→发射面会话级接入＝emission 八入口接会话帧路径；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针）

- 证据面（查库先行，命中即引）：E-0333 消费注记五沿留⑦（session_hud 腿二→发射面会话级接入＝后续消费窗接口）＋消费注记五显式输入域逐条登记＋消费注记三 (e) 三件入口＋§Q1 四读数站（H4 站文本式 `format_u32`）＋E-0255 三腿链（K3 改判后判据沿守）＋E-0244⑤ rect_contains＋E-0005 ui_scale 缺省；既有源码承载＝game_hud/emission.rs（d1c8ceb5 已验收）＋resources/{build_contract,stations,hover,tooltip_frame,tooltip}＋tests/battle_hud_e0333e（14/14 在库）＋tests/game_hud_session_e0255（6/6 在库）＋bin/game_client/{session_hud,windowed,frame_run}；War3.exe/Game.dll 开工双核过（487622df…/e04d1716…）。
- 落码（bin/game_client/session_hud.rs 发射级＋windowed.rs/frame_run.rs 挂接）：`EmissionInputs`＝发射显式输入域（host_px〔资源条宿主矩形——屏上锚未取证〕/ui_scale/y_scale/provider〔栅格域归 fontraster 门〕/texts/colours/fps·mem 文本〔站正文 56/78 条沿留〕/mouse/cost_rects〔成本 ctor 锚链未转录缺口〕/texture_of/tip〔构建体链承载未接线〕/host_428_px——R140 显式输入面逐字段承接；absent()＝缺席域缺省）＋`SessionEmission`＝quad/op 记录（string_rects/text_quads/fps_quads/cover_rects/hover_ops/cover_hit/tip/gaps＋is_empty）＋`HudSessionLink::emit`＝组合器（ctor 链序承载：①string_frame_rects→cover_rects→②resource_bar_text_quads＋fps_mem_text_quads→③cover_hit_step〔先离后进、槽序首中＝R140 口径沿守〕→④TipQuadEnv 组装→tip_quads；各域段前置全在场才跑、域缺席零记录如实，gaps 只承接已验收入口自身缺口登记面）＋跨帧态挂链（cover_hover 命中序／bind_covers(handler)＝H9 建帧期一次性绑定序／hover_env_mut()＝CGameUI 域持久槽显式供给门）＋`station_texts`＝数值面→texts 组合（腿二 readout 按 H4 站式 format_u32——gold/lumber 在场；UpkeepText 帧2＝维护档文案〔档位域 13/14＋阈值表＋键名接入 C2 未消费〕与 SupplyText 帧3＝食物 "%u/%u"〔states 4/5/6 未入 CONSUMED_STATES 拷出面〕缺席；colours＝调用方显式〔站面色未钉域〕）＋`emission_line`＝HUD-EMISSION 结构化行（变化才打印＝HUD-WIRING 同口径）；挂接＝windowed.rs 逐帧触点＋frame_run.rs finish_run 快照触点（缺省域＝接入点在身、四域未收口如实登记）。
- 有意口径：产品路径缺省缺席域（字形供给/纹理解析/鼠标读数〔winit last_cursor 私有且 game_input/** 归 INPUT-W3 在途窗文件面零触碰〕/宿主矩形屏上锚未收口）＝零发射记录＋行如实，非引擎语义断言；验收向量由套件显式域全供给驱动；离开先于进入/槽序首中/±0＝R140 已登记口径沿守不重裁决；OBSERVER 格 11 显式不猜维持（快照拷出面不含 11——E-0255 归属窗沿留）。
- 验证（隔离树定向实跑）：新套件 `battle_hud_e0333f` **5/5**（identity_pins＋会话级发射全链＋命中环跨帧态＋tip 全链＋缺席域与结构化行；首跑全绿——unused import 一处测试侧自纠）＋同域回归 `battle_hud_e0333` 28＋`e0333b` 12＋`e0333b_pins` 0＋`e0333c` 16＋`e0333d` 18＋`e0333e` 14＋`game_hud_session_e0255` 6＋`mousehit_e0244` 14＋`frameui_e0216` 6＋`frameui_slotquad_e0222` 2＋`frameui_texture_e0223` 9＋`game_hud_e0209` 8＋`game_hud_render_e0209` 2＋`game_hud_world_e0209` 3＋`render_frame3d` 8＋`game_client_entry` 11（bin 子进程面——finish_run 新 HUD-EMISSION 行不断言面零破）＋lib `game_hud::` 19/19 全绿；`cargo check -p war3 --all-targets` EXIT=0（battle_hud_e0333f/windowed/frame_run 零警告；session_hud.rs 新增测试承载面在 e0255 目标 `#[path]` include 未消费下 dead_code＝HEAD 既有 cfg_attr 面同款——e0333f 全消费，如实登记非新形态）；rustfmt 四触及件（session_hud.rs CRLF 保持——rustfmt 翻 LF 后恢复）；主目录 lib 被 INPUT-W3 在途件（game_input/selection_commit.rs SweepState 中间态）挡编译——隔离树 git archive HEAD=3d048bbc＋本窗四文件叠加、独立 target、testdata Junction。全量未跑（多窗口令 2026-12-05）。
- 账目：docs/evidence/e0333.md 消费注记六（直列 CRLF 追加 +7 行）＋EVIDENCE E-0333 行开发 token（BLOBFILE 自 HEAD=3d048bbc 字节构造，锚唯一预验，反向替换核零删改，0 行变化）＋TRACKS TR-BATTLE R142 段（BLOBFILE 同法，0 行变化）＋本节（BLOBFILE 同法，+9 行）＋任务记录 .zcode/plans/battle-hud-session-20261207.md（工作树直列）。号位史＝开工（HEAD=3d048bbc 末节 R141）认领 R142。

## R143（2026-12-07 TRIGCLEAR-EV2 纯取证窗：E-0245 增补（TRIGCLEAR-EV2）——消费注记 TRIGCLEAR-W 未决四件 U-1..U-4 一次定谳；零 REA job、零 crates/、零 War3.exe 启动/attach、零运行期探针、零新 E-ID）

- 证据面（查库先行，命中即引）：本档增补（JGAP-EV）§Q2 清链核 60 条全录＋jgap-ev-static/jgap-ev-emu（E5 free 实参序）＋e0211 行 41/178/180/324/325/487/488/866＋e0211p 行 40＋e0211i 四类 vt 全槽 dump＋e0178 行 47（CAgent slot0 析构链）＋e0053 事实⑧（0x6f1205ce=Storm!#403 free 定谳）＋e0327 Q3＋e0239 行 30（slot7 tag getter）＋e0269 §2/§3/§4（三侵入链表头哨兵/折算环判空形/域对象运行期填充先例）＋ev-p3-arm_master 行 339（FUN_6f278690 伪码 job a9）＋raw 四件（runloop＝6f279d80/6f27a5e0 伪码、f-executor＝6f279d30 伪码、a9-attach2＝6f278690 伪码、triggervts/cagent＝6f278330/6f0218c0 伪码）；开工 sha256 双核过（War3.exe 487622df…／Game.dll e04d1716…）。
- 本窗新产（零桥两通道，双跑同哈希）：静态直读 `probe_trigclear_ev2_static.py` → `trigclear-ev2-static.txt`（30/30 PASS，sha256 `03e57edd…`；S1 桩字节/S2 vt 直读/S3 清链核站/S4 插入站/S5 游标·实参站/S6 D0 全录）；真字节执行对拍 `probe_trigclear_ev2_emu.py`（uc_emu32，39/39 PASS，sha256 `e0c0f2c6…`；T1 插入链形/T2 清链序＋D0 全链/T3 执行序＋rc/T4 跳板真字节嵌套清空/T6 壳级 ECX·param_1 定谳＋计数域）。
- 四件定谳：链形＝{+0x40 头游标(最新)、+0x44 尾游标(最先)、空链 {self,~self}}，节点 {+0 prev,+4 next(负=~self 编码),+8 载荷}，FUN_6f278690 头插 +0x40 端→**执行序与清空序均沿添加序（U-3）**；U-2＝执行环 FUN_6f27a5e0 原地遍历 +0x44 链非快照（ECX=AGILE 借出实例、param_1=trig+0x3c＝T6A+S5 双证勘误候选 e0211「会话+0x3c」读法；执行先于引用 rc++；尾支归还沿留），执行中清空＝同端同序全链摘除＋**正在执行载荷 dec→0 即析构（执行中自析构）**＋迭代器读解链清零 0 尾支退出＋析构后 rc++ 回写＋UAF 边界（Storm 复用未证）登记——产品「队列分立」勘正候选＝引擎无独立队列；U-1＝清链核 call [载荷 vt] 直达 slot0=0x6f0218c0 CAgent 五族共享 D0（槽7→FUN_6f0219f0→域对象槽1＝运行期域静态不可达沿留；emu T2 全链真字节跑通）＋类特异 slot1=FUN_6f278330（[+0x24] 编译函数 rc--→vt 降 CAgent→位0 free＝包装失效语义）；U-4＝FUN_6f1205ce=Storm!#403 free 导入桩（e0053 复验＋S1 字节直读；深体=Storm.dll 域沿留）。
- 勘误候选四则（归 e0211 归属窗，本窗不改旧证原文）：①e0211 行 41/325＋e0211p 行 40「FUN_6f27a5e0(会话+0x3c,…)」→实参=trig+0x3c、ECX=借出实例；②e0211 行 488「[会话+0x60]++」→[trig+0x60] pending 计数；③本档 TRIGCLEAR-W「动作环引用关系无体级证据」→已闭；④产品「清链不回收已入队条目」与引擎形语义差＝安全近似维持注记。
- 边界与沿留：尾支 FUN_6f27b9a0/27a2f0/279950 真体（环引用归还＋节点链回收）；FUN_6f278690 分配失败支（哨兵惰建形，emu 不触发）；D0 域对象槽1 真臂（AGILE 运行期 vtable＝句柄注销面，归运行期 dump）；Storm free 复用行为；e0211i-bridge 888B 与 e0211 行 180 755B 字数差待复核注记。
- 落码契约（交后续纯消费写码窗）：产品 TriggerClearActions 现形保留；执行序沿添加序已一致；「执行中清空」若对齐引擎形需在 tick_exec 动作环引入清空登记→当前环终止＋载荷失效语义（登记接口非本窗）；包装失效语义产品 retain 协议已相容。
- 账目：本档增补（TRIGCLEAR-EV2）节（工作树 CRLF 直列追加）＋EVIDENCE E-0245 行增补 token（BLOBFILE 自 HEAD=`3d048bbc` 字节构造，锚唯一预验，+51 B）＋TRACKS TR-BATTLE 概要行 R143 段（BLOBFILE 同法，+1,423 B）＋本节（BLOBFILE 同法）＋任务记录 `.zcode/plans/battle-trigclear-ev2-20261207.md`（工作树直列）。号位史：开窗初判 R141（HEAD 末节 grep 截断误读）先认 R142，与 HUD-SESSION-W 撞（其已入库保号），本窗让号实取 R143（追加前重读 HEAD 末节=R142 核定）。**全量未跑（多窗口令 2026-12-05）**。
## R144（2026-12-07 TIMER-ELAPSED-EV 纯取证窗：E-0231 增补（TIMER-ELAPSED-EV）——TIMER-ELAPSED-W 未决移交三件定谳（FUN_6f215560 出参深体／时间源装配／未启动真值）；零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID）

- 证据面（查库先行，命中即引零重复取证）：E-0231 增补（JGAP-EV）§Q3（FUN_6f2148d0 全体＋CAgentTimer vt RTTI＋slot4/6/7 读形＋emu E1/E2 位级钉）＋E-0327 D1.1/D1.2/D1.3（CTimerWar3 布局/TimerGetRemaining 被调/ResumeTimer）＋E-0269 补记十（PauseTimer 核 FUN_6f2227f0）＋E-0231 事实J/K＋timerdomain 摘要 §8 勘正（[timer+0x44] 子对象/排程读法）＋e0292（CTimerWar3 vt=0x6f971174＋RTTI 方法学校准「vtable[-1] 不挂 COL」——本窗 COL 直搜零命中即该在档坑，改走 vt 写站 imm32 反查）＋e0269 教训（「静态 0 可能运行期非零」→0x6fbb81d4/0x6fbb8324 走 CRT 初始化 thunk 通道核明写值）。
- 新取证＝零桥双探针：`evidence/parsers/probe_e0231_timerelapsed_ev_static.py`（45 断言）→摘要 `evidence/summaries/e0231-timerelapsed-ev-static.txt`（19,408 B，sha256 `c16eaabe7103b98db0f0d2eac056a65bfcfd3e193b01b2ee4baaf905fffeee94`）＋`probe_e0231_timerelapsed_ev_emu.py`（29 断言，uc_emu32）→`evidence/summaries/e0231-timerelapsed-ev-emu.txt`（3,994 B，sha256 `c609a30eee804b4da7e775337ff102c6edefe5f59747c95b0767bfbc3f5f46f9`）；双跑同哈希＋--check 三跑逐字节一致。
- ①定谳：FUN_6f215560＝CTimerWar3 通用 remaining 读面（thiscall、栈参=&out、ret 4、返 EAX=&out）：运行支（node≠0∧[node+0x12]bit0==0）转发 CAgentTimerExtended vt+0x18（slot6）；暂停/未启动支 *out=[+0x50] 单条 dword 直拷（零算术零钳）。消费面＝TimerGetElapsed 暂停支 [+0x48]−*out（软减）、TimerGetRemaining、PauseTimer 核 [+0x4c] FloatMini vt 槽0(&n,1)。
- ②定谳：时间源结构＝族管理器单例 [0x6fbb82bc]（事实J 族对象；+0x40 当前时刻/+0x44 分层档/+0x48 值源/+0x4c 暂停位/+0x50 序号计数）。**node+0xc 装配写站＝FUN_6f043670@0x6f0436c7**（TimerStart 每调即装配，非创建时）：TimerStart→FUN_6f22c070 步④→FUN_6f0437e0 壳→CAgentTimerExtended vt 槽2 0x6f0430d0（层数=trunc(timeout)/trunc([0x6fbb8324]=120.0f)、序号++、档位读 [+0x44]/[+0x40] 作 due 基准）→FUN_6f043670（node+4=due、+8=timeout、+0xc=族管理器、+0x10=0x20000 在队、+0x14=序号、+0x18=Extended 回调、+0x1c=到期值；自由链/FUN_6f04d150 分配；入堆 this=族+4 内嵌堆容器）。族+0x40 写方＝FUN_6f036e70 双站（0x6f036ee7/0x6f036efb）＋**步进全形 emu 位级定谳：cand=now+dt（FUN_6f0529d0=软定点加核）、值源≤cand→回拨值源+fire+尾写余差 cand−值源；值源>cand→now←cand（FUN_6f035100 尾公共×1）；暂停位门零步进**——事实J/刀11「推进[0x40]=[0x48]」缺 dt 加法与余差尾写＝勘误候选（产品 step_family 消费窗注意）。
- ③定谳：未启动定时器（ctor 0x6f201630 初值面，唯一 vt 写站 0x6f20168e）三读数真值＝TimerGetRemaining [+0x50]=0.0f（0x00000000）/TimerGetTimeout [+0x48]=0.0f/TimerGetElapsed=0.0f−0.0f 软减＝**−0.0f（位型 0x80000000）**——软浮点减 0−0 边界位型＝引擎真值（emu T2 钉死）；产品 TIMER-ELAPSED-W「零态记录承载」＝引擎真值复刻获证（elapsed 位型差登记给消费窗）。[0x6fbb81d4]=0.0f 恒常量三证（BSS＋CRT thunk 0x6f001a30 明写 0＋disp32 写站零）；0x6fbb8324=120.0f（thunk 0x6f002120 mov edx,0x78）＝分层档位。
- 勘误三则（不改旧证原文）：E-0327 D1.2 TimerGetRemaining 被调实 0x6f215560（「0x6f215570」＝体内中段非入口）；JGAP-EV 节 CTimerWar3+0x24＝**CAgentTimerExtended**（vt 0x6f952aa0，RTTI 自证）非 CAgentTimer（word[+0x38]==0 ctor 初装域尾臂直调基表＝JGAP 读形成立面；≠0 分层钟臂沿留）；E-0269 补记十「队列/节点提取」＝出参 remaining 值、返回 &out（PauseTimer 实参=&n 非 node）；＋D1.1「+0x4c/+0x50 统计对象」精确化＝FloatMini 两枚（vt 0x6f96fd80）。
- 关联面：Extended vt 槽3 fire 体（0x6f043b70）@0x6f043c20/25 写 [0x6fb59828]=到期值/[0x6fb59830]=Extended＝「当前到期定时器」全局登记写站（沿留5 关联；FUN_6f1e5d70=会话槽5 读不触——读方沿留）。
- 账目：`docs/evidence/e0231.md` 增补（TIMER-ELAPSED-EV）节（直列 LF，锚唯一预验）＋EVIDENCE E-0231 行开发 token（BLOBFILE 自 HEAD=`187feccc` 字节构造，锚唯一预验，0 行变化）＋TRACKS TR-BATTLE R143 段（BLOBFILE 同法，0 行变化）＋本节（BLOBFILE 同法）＋任务记录 `.zcode/plans/battle-timerelapsed-ev-20261207.md`（工作树直列）。零 crates/ 触碰。
- 号位史：开工（HEAD=`3d048bbc`）核定台账入库末节 R141 认领 R142；班中 HEAD 前移 `187feccc`（R142 HUD-SESSION-W 先落保号）本窗让号 R143；**45c55a44（TRIGCLEAR-EV2 窗）与本窗同一窗口期双让号撞 R143，其先落保号**（本窗 blob 以 187feccc 基构造提交竞速回退其三共享文档增量＝R135 记忆「blob 竞速盲区」复发，修复提交恢复其 E-0245 行/TRACKS 段/台账节并将本窗节改号 **R144**——撞号判据教训=让号复核须以提交瞬时 HEAD 复验而非构造时快照）。
- 沿留＝Extended 分层钟臂（word[+0x38]≠0，120.0f 档位+FUN_6f053b90/527e0/529d0 组合链）位级／FloatMini 类全形／FUN_6f0529d0 软定点加全域标定（双向量浅证）／0x6fb59828/30 读方／Extended slot2 尾订阅段／node+0x1c 语义全形／运行期；消费接口＝FUN_6f215560 暂停支真核落码／TimerGetRemaining 勘误消费／未启动位型面（elapsed=−0.0 登记）／step_family 补 dt 加法+余差尾写（勘误裁决窗）／CAgentTimerExtended·FloatMini 建模精确化。全量未跑（多窗口令 2026-12-05）。

## R145（2026-12-07 JGAP-Q5-W 纯消费写码窗：E-0278 增补（JGAP-EV）§Q6 消费——RecycleGuardPosition 真臂落码＝AI guard 三体站级转录＋消费窗两截断面补录；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针）

- 证据面（查库先行，命中即引）：`evidence/summaries/jgap-ev-static.txt` §Q6 全节（91/91）＋`jgap-ev-emu.txt` E8/E9（31/31）＋`docs/evidence/e0278.md` 增补（JGAP-EV）Q6 面与消费入口＋`docs/evidence/e0330.md` AI 域交叉（AI2-W R79 130 名 `ai_natives` guard_posts 承载与本窗引擎侧 guard 域〔玩家对象域 `[player+0x2d4]`〕分立不混同）＋深体 callee 在库：FUN_6f044150＝句柄活性取体（e0269 补记六；产品先例 motion_supply 同形）、FUN_6f46f440＝find_ability（e0257 §3.3；tick_exec 域 abilities 查重先例）、FUN_6f5c6050(1,0,1,1)＝构造键体未逐（e0253 未决②沿留）、FUN_6f6698f0＝e0333 L171 读面。班前复核 War3.exe `487622df…`／Game.dll `e04d1716…` 与档头一致。
- 补录（消费窗补全，零桥 capstone 直读 Game.dll；诊断脚本 `.local/probe_jgap_q5_tail.py`，读数入 e0278.md 消费注记直列）：摘要 §Q6 两截断面——①FUN_6f6608c0 flag=0 支全档（0x6f660919..0x6f66095e）＝与 flag≠0 支同构镜像，写站 `and [esi+0x20],~2`＋vt+0xc4（≠支 `or 2`＋vt+0xc8；emu E8 置旗支写后=2 位级）；②FUN_6f88e130 尾段（0x6f88e1eb..0x6f88e229）＝ebx≠0→edi=0..0xc 十二槽循环：FUN_6f1c3330 槽→玩家→`[玩家+0x2d4]` 掩码对≠全 1→FUN_6f044150→非 0→FUN_6f635580(unit;guard,1) 广播站（`cmp edi,0xc` 界）。
- 落码（六件）：`tick_exec/native/units.rs` RecycleGuardPosition 拒面→真臂（0x6f1f2980 解析门 null 静默→FUN_6f892d20 三体串接）＋guard_bits 位站常量＋四记录结构（GuardChainRecord〔玩家域掩码对+FUN_6f044150 首取实体＝显式供给〕/GuardRegistrationRecord/GuardFlagsWalkRecord/GuardRefreshRecord——站级登记承载，OwnerTransferRecord「只承载不点火」先例形）＋核函数三件（guard_register_6f893810 逐句门序/guard_flags_walk_6f6608c0 双支走查/guard_refresh_6f88e130 三门序＋主线置位早出口＋eb 支十二槽广播）；`records.rs` UnitRecord 增 `ability_flags_20`（`[能力+0x20]` 成员旗域）；`tick_exec.rs` 八域字段（guard_chains/unit_side_entities/unit_side_subchains/guard_ability_key/vt114_flag10/三登记面）＋四类型 re-export；`state.rs` guard 域 accessor 十一件＋unit_flags_5c/ability_flag_20 读面。
- 边界与沿留：深体 callee 七件（FUN_6f6698f0 单位侧实体查询/6f89ea30·6f8aa520 注册核/6f88ca30 招募核/6f88cb10 刷新核/6f898560 通知核/6f635580 广播核）＝显式输入＋站级登记沿留（任务记录未决①–⑥）；FUN_6f5c6050 键 fourCC＝显式输入缺省 miss（e0253 未决②沿留，不猜）；`[能力+0x3c]` 门＝深体域沿留缺省 0 通过；vt+0x114 bit0x10＝显式输入缺省 false（cheat_flags 先例形）；能力链成员序＝abilities 键序（逐成员独立写站＝集合语义序无关注记）。
- 验证（主目录定向实跑，混合树＝他窗多窗在途）：新套件 `battle_recycle_guard_e0278` **13/13**（emu E8/E9＋补录钉值机械解析——E9a 链空 FUN_6f89ea30 不调∧FUN_6f6698f0 读面分立/E9b 双站/E8 置旗支写后=2/清旗支写后=0/十二槽广播序）＋同域回归 jass_tick_exec_e0211_e0231 **20/20**＋melee_e0278 **11/11**（RecycleGuardPosition 拒面断言按证据翻面退役＝真臂空参静默面）＋melee_closure_audit_e0269 **1/1**＋native_coverage_audit_e0211 **15/15**（ArmedOk=1184/ArmedReject=107＝全表 **1184/107/0/0/0**＝R139 班 1183/108 基上 **+1/−1**＝本刀）＋evidence_index_format **5/5**（blob 置入工作树实跑后还原）＋`cargo check -p war3` EXIT=0 触及件零警告＋六触及件 rustfmt --edition 2021 clean（tick_exec/state/records/melee_e0278 CRLF 纯行尾恢复；units.rs/新套件 LF）＋`cargo check --all-targets` 因他窗 INPUT-W3 在途件 game_input/** 破编译＝非本窗文件零触碰如实登记；LNK1104 风暴（全 workspace --no-run 31→6→5→5 名单滚动＝多窗共享 target 链接竞争）转定向 --no-run 预热两轮收敛（1→0）后定向实跑。**全量未跑（多窗口令 2026-12-05）**。
- 账目：`docs/evidence/e0278.md` 消费注记＋补录节（直列，工作树纯 CRLF 一致）＋EVIDENCE E-0278 行 token＋TRACKS TR-BATTLE 段＋本节（三共享文档 BLOBFILE 自 HEAD=f8bea595 字节构造；提交前 HEAD 复验＝R135 记忆「blob 竞速盲区」闸沿守）＋任务记录 `.zcode/plans/battle-jgap-q5-guard-20261207.md`。号位史：开工（HEAD=3d048bbc 末节 R141）初认 R142，班中 R142（HUD-SESSION 187feccc）/R143（TRIGCLEAR-EV2 45c55a44）/R144（TIMER-ELAPSED-EV f80d4155 提交后 f8bea595 自修撞号改号 R144）三窗相继先落保号，本窗两轮让号实取 **R145**（追加前重读 HEAD=f8bea595 末节=144 核定）。

## R146（2026-12-07 INPUT-W3 纯消费写码窗：E-0335 INPUT-EV3 三件沿留消费——Q5 FUN_6f373c00 逐句＋注入链与 handler 栈闭环＋Q8 三型 +0x340 覆写；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针）

- 证据面（查库先行，命中即引零重复取证）：e0335.md 增补（INPUT-EV3）Q1/Q5/Q8 节＋INPUT-W/W2 两消费注记承载面（selection.rs 预算点/modes.rs 四模式 vt/ability_button.rs 事件臂与 KeyTable/pickup.rs 比较器/input_targets.rs setter）＋dump `evidence/parsers/_dump/e0260/0x6f373c00.c`（465 行全文转录）＋摘要 `e0335c-input-ev3-static.txt`（107 断言，LF 归一 sha256 742927e8…）／`e0335c-input-ev3-emu.txt`（22 断言，LF 归一 sha256 c76b641b…）＋探针源字节门；上游 E-0262/E-0310 增补二/E-0244/E-0108/E-0210/E-0250/E-0328/E-0193a/d 引用维持。
- 落码（新 `game_input/selection_commit.rs`＋`game_input/handler_stack.rs`＋`game_input/ability_override.rs` 三子模块＋`modes.rs` 三模式臂表扩展＋`game_input.rs` 挂载）：①Q5 逐句＝FUN_6f373c00 九步控制流模型（早退/三位有效/预扫环三计数/kind 写序五点〔初写·路1 收尾·路2/3 尾写不看 slot_query·大环形 A 覆写门·零路尾写〕/四路主分支＋大环两遍两形〔==0 形与 ≠0 形遍1/遍2 条件差异逐句〕/零路首成员＋容量保障两体/预算 0xc 消费点〔pByte==3→cmove 预算:=0xc→cmovl min〕/快照四槽输出）；引擎谓词与 TRefCnt＝显式输入（MemberFacts/SlotValidBits/CommitRefs——KeyTableRefs 先例同形）；路2/3 无缓冲写入＝dump 直读如实承载。②注入链闭环＝slot14 0x1a0065 臂逐句（thunk 试转发→result==1→域3 handle 门→事件 ctor 0x6f35edb0 域填充→发送门→wf.slot4 fire 或 0x1a0068 替代）＋CGameUI slot3 使能门与 [0x1b4] 转发＋键分发主臂转发头段＋切换体 FUN_6f356ac0 主干序（恢复 FUN_6f356e50 形由 restore_top 显式驱动——递归深度＝运行期 slot9 读数未证不自动递归）＋存档栈 push_raw/top 两原语＋注入体三臂逐句（0x6f3a0f50 门∈{1,4}→CDragScrollManager ping→取顶器≠0→**栈顶 slot3 直调**＝末跳显式回调——不走路由器不经注册码改写；0x6f3a5da0 同形＋尾恢复；0x6f3a0fa0 键位==1 消费链）＋inject_chain 组合。③Q8＝OVERRIDE_CENSUS 普查（Spell 10 列名〔档面「等」＝未穷尽登记〕＋Aura 4 名全列＋定名余表 12 行〔Harvest 双体/三 Spell 同体 0x6f610f40〕；InProgress 族定性未列名＝表内无行；表短于 210 槽＝ShortTable 分型）＋三型 +0x340 逐句核（基 no-op 尾跳次键取值器体地址＋裸 ret；Spell 门 [+0x314]≠0→尾跳 [+0x378] launch 显式回调＋[+0x348] vs [+0x308] 同码再按路；Aura 单位-事件门→[+0x320]→FUN_6f654740→neg/sbb/and 0xdd 折返＝0xdd/0 位级复算；InProgress 恒 1）＋Spell +0x344 逐句沿留（锚＋首 2B）＋0x6f674540 五直发站常量。modes.rs 臂表＝CDragScroll 四臂〔**档面「五臂」列名恰四＝第五臂未转录登记**〕/CSignal 五臂/CTarget 六臂（字面码 0x10064/0x30064/0x30065 原样）＋dispatch_mode_arm。
- 勘误候选与翻案：**'lga+' 门站＝0x6f373c7f**（档面原文＋探针 bytes_at(0x6F373C7F,7) 实参〔107/107 自检内〕双证）——static 摘要行 L78 标签「0x6f373c7e」为标签笔误（bytes_at 实参为准）；本窗开工曾按摘要行误采 0x6f373c7e，探针字节门解析（拼接形 b"\x81\x78\x0c"+struct.pack）暴露后翻正，归取证窗登记。门族旗域记法歧义（dump int\* 索引 piVar5[0x92]＝字节 +0x248 vs 档面「[unit+0x92]」）＝模型谓词显式输入不落偏移、换算核归取证窗。
- 边界与沿留：末跳（栈顶对象身份与触发码 fire 站）＝e0335 Q1 末沿留维持、模型承载至 slot3 直调显式回调；存档栈容量增长未转录；Spell +0x344 释放对称体逐句；[+0x378] 槽体逐句（e0310 U-S7 维持）；FUN_6f654740 内层；深判 FUN_6f3655d0；slot14 发送门 arg0/esi 寄存器语义；切换体子站体级；热键面键值域分派。
- 验证（主目录定向实跑；班中主目录 lib 曾被他窗在途〔tick_exec 域三窗中间态〕挡编译＝隔离树 git archive HEAD=3d048bbc＋本窗 6 文件、独立 target、testdata Junction 完成全套取数，四窗收班后主目录复跑同口径全绿）：新套件 battle_input_e0335c **10/10**（S1 两摘要 LF 归一 sha256 身份钉＋合计 107/22 计数钉＋S2 Q5 站族恰值〔门族五站/slot 查询六站/容量两体/提交一站＋预算四站族〕与七路行为向量＋S3 注入链站族〔摘要行＋DOC「站 」token 双源〕与三模式臂表 DOC 段切割逐项与端到端闭环＋S4 Q8 锚静态与普查 DOC 逐名与三型覆写核——预期值全机械解析自两摘要＋探针源＋DOC 增补节不手抄）＋同域定向回归 **11 套件 147 测 0 红**（battle_input_e0335 10＋e0335b 9＋game_input_e0094_e0213 23＋input_mouse_click_e0174_e0244 2＋input_route_e0094_e0174_e0117 10＋window_observer_e0133 12＋window_dispatch_e0094 13＋window_pump_e0104 41＋glue_controls_e0108 6＋glue_evtchain_e0101 6＋evidence_index_format 5）＋lib 内嵌 **984/984**（含 game_input:: 66）＋cargo check -p war3 --all-targets EXIT=0 零错误＋rustfmt 六触及件（game_input.rs i/crlf＝CRLF 保持/modes.rs i/lf＝LF 保持〔rustfmt 曾翻 LF 当场按 blob 形还原〕/四新件纯 LF）。班中两窗提交信息登记过本窗在途中间态挡编译（JGAP-Q5-W「ability_override.rs 等 4 错」/HUD-SESSION「selection_commit.rs SweepState 中间态」）＝已修复终态、两窗取数走隔离树未受实际阻塞。**全量未跑（多窗口令 2026-12-05）**。
- 账目：`docs/evidence/e0335.md` 消费注记四（BLOBFILE 自 HEAD=6ed340ac 字节构造、纯 LF 锚唯一预验）＋EVIDENCE E-0335 行开发 token（BLOBFILE 同法，L260 CR 残留行字节不动）＋TRACKS TR-BATTLE R146 段（BLOBFILE 同法，L109 CR 残留行字节不动）＋本节（BLOBFILE 同法，纯 LF）＋任务记录 `.zcode/plans/battle-input-w3-consume-20261207.md`（工作树直列）。
- 号位史：开工（HEAD=3d048bbc 末节 R141）初认 R142；班中 HEAD 前移——R142（HUD-SESSION 187feccc）/R143（TRIGCLEAR-EV2 45c55a44）/R144（TIMER-ELAPSED-EV f80d4155→f8bea595 撞号修复改号）/R145（JGAP-Q5-W 6ed340ac）四窗相继先落保号，本窗让号实取 **R146**（追加前重读 HEAD=6ed340ac 末节=R145 核定）。
## R147（2026-12-07 FXENV-EV5 纯取证窗：E-0313 增补（FXENV-EV5）——帧宿主沿留清账＝U-FH-2/U-FH-3 部分定谳＋U-13 推进＋U-14/U-15 闭＋EV4 十体 byte-pin 复核定谳；零桥 Capstone 纯字节读＋在库 raw 消费；零 REA job、零 crates、零 War3.exe、零新 E-ID）

- 证据面（查库先行，命中即引）：E-0313 全节＋E-0231 事实B/C/D/E/G＋**增补（TIMER-ELAPSED-EV，R144）**（[0x6fbb82bc]＝族管理器单例五字段——本班四轮段 DAT_6fbb82bc 引用按此对齐，+0x6c/+0x70 不在其清单＝写方沿留）＋E-0219 raw `e2219h`（FUN_6f30ff00 5637B 全文在库复读＝B 节 dt 语义定谳源）＋EV4 raw 五件（lightdom/lightdom3/lightdom5 伪码＋callers 表）＋E-0332 S5＋E-0336 事实①＋E-0164/E-0176/E-0206/E-0254/E-0174。班前核对双二进制 sha256 与档头一致；桥状态＝驱动未运行/Ghidra 桥冷/队列 1（按纪律报用户未预热，全程零桥）。
- 取证件：探针 `evidence/parsers/probe_e0313e_fxenv_ev5_static.py`（sha256 `442a7312…b4f17`）→ 摘要 `evidence/summaries/e0313e-fxenv-ev5-static.txt`（**230/230**，`--write` 双跑同哈希 `a5f109af…e8a8`）。
- 六面定谳：**⑥ 十体 byte-pin**＝vt+4 五体三段契约成立（预置→ctx→cbfn→vt+0xc 提交→清门）；vt+8 四体（610/650/6e0/720）＝预置→ctx→cbfn→清门→**无提交**——R136 勘误候选半对半错（「无提交」成立、「无 tmp 预置」证伪＝REA lightdom5 伪码优化掉未消费预置）；E-0336 事实①字节全证；槽 0 特型＝vt+4 5b0 空回调臂 addss 提交不清门、vt+8 770 累加形（cbfn 写 tmp 弃置→addss→清门→提交）＝「vt+8 无提交」例外登记。**⑤ U-15 闭**＝动画帧钟 0x6fb6a7a0（FUN_6f77a3a0/6f77a430）帧头/帧尾「保存→置二值开关→恢复」对；FUN_6f30e320＝二值流逝开关（PLAYING∧(槽==0∨未暂停)→1.0 否则 0.0）；游戏毫秒 FUN_6f30d610＝[env+0x1c70] 六指令全体→显式时间槽 [0x6fbe3d70] 每帧一写＝E-0332 未决4 静态半闭（暂停态精灵动画冻结）；FUN_6f361d00＝地面界框（缓存键末点、出参 {min_y−200,min_x−200,max_x+200,max_y+200}、唯一调用方 0x6f368633）；四轮段＝trunc(钳位习语(bounds−[[0x6fbb82bc]+0x70/0x6c 交替]))→[+0x1e4..0x1f0]（习语位型分支转录核 8 样本过）；+0x39c getter 族勘误候选（FUN_6f34fe30＝他类数组查找体）。**④ U-14 闭**＝FUN_6f133540 0x40 全体（bit4 门→界→映射 −1 哨兵→宿主表→尾跳 FUN_6f04f200，11 站钉）。**③ U-13 推进**＝FUN_6f18ea90 直调恰 22/FUN_6f18e700 直调恰 1（双通道一致）/FUN_6f18ec20 包装恰 33 清单全档；FUN_6f368d60＝帧宿主站④模型槽 1 位置广播（ecx=[CGameUI+0x2f8] 门、edx=1 字节钉）非装载链；线性扫 edx 表两轮互斥不采信——权威表与装载完成链＝待桥 job 沿留。**② U-FH-3 部分定谳**＝泵源侧闭（开跑门 <4 提前 return 零 Idle/AsyncIdle→dt 恒 0 源侧证实；**IdleTick 载荷＝子步累计仅 4/5 态、暂停停发**＝事实D 精度点新钉；AsyncIdle＝墙钟 delta 全态发）；帧宿主侧＝主支门 FUN_6f0a2300 [this+0x108]==0→ret 0、门关帧帧头/帧尾段照跑、主支跳过帧 [+0x238] 不清零（偏差面登记）。**① U-FH-2 部分定谳＋登记**＝CGameUI vt 表首 0x6f98dcd0（**EV2 B「vt=0x6f98dcfc」槽地址勘误候选**；槽 11＝+0x2c）；帧宿主 E8 零调用方＋全镜像 dword 引用恰 1＋vt 值 imm32 零引用（三通道）＝仅虚表派发；主环带序 byte-pin 坐实（事实E）；时钟链＝FUN_6f30e540 三站安装（id 5→0x6f30c8c0(1.0f)/0x18→0x6f30b8c0(1.0f)/0x19→0x6f306fd0(0)）＋FUN_6f30d640 注销孪生＋FUN_6f057a90 布防（锁桶 id&7）＋FUN_6f05d5d0 调度泵（唯一 E8 调用方 0x6f05e0de）；**事实E「时钟泵不在引擎环带体内」勘误候选**＝thunk 经 AUEvtContext 调度登记，泵带归属待 0x6f05e0de 容器；帧宿主派发容器未收敛＝待桥 job。
- 待桥 job 三件（同批登记）：①procedure_references/xrefs FUN_6f368480＋派发容器反编译（`call [reg+0x2c]` 26 站清单在档）；②FUN_6f05d5d0→0x6f05e0de 容器带归属；③U-13 kind 0/1 权威 edx 表＋装载完成链体级。沿留：FUN_6f0a2300 [+0x108] 写方；DAT_6fbb82bc+0x6c/+0x70 写方；CGameUI 直挂 +0x39c getter；钳位习语引擎向量（uc 台）；IdleTick 载荷产品建模核对（消费窗）。
- 验证：探针自检 230/230 EXIT=0＋双跑同哈希；零 crates 触碰（零 cargo 面）；evidence_index_format 提交前 blob 置入工作树实跑见提交节；**全量未跑（多窗口令 2026-12-05）**。
- 账目：`docs/evidence/e0313.md` 增补（FXENV-EV5）节（工作树直列追加，纯 LF，+13,926 B/57 行）＋EVIDENCE E-0313 行增补 token（BLOBFILE 自 HEAD=6ed340ac 字节构造，锚唯一预验，+59 B）＋TRACKS TR-BATTLE 概要行 R147 段（BLOBFILE 同法，+1,067 B）＋本节（BLOBFILE 同法，台账纯 LF）＋任务记录 `.zcode/plans/battle-fxenv-ev5-20261207.md`（工作树直列）。号位史＝开工（HEAD=3d048bbc 末节 R141）认领 R142，班中 R142（HUD-SESSION 187feccc）/R143（TRIGCLEAR-EV2 45c55a44）/R144（TIMER-ELAPSED-EV f80d4155）/R145（JGAP-Q5-W 6ed340ac）/R146（INPUT-W3 977436f3）五窗相继先落保号，本窗两轮让号（第一轮 blob 构造基 6ed340ac 提交前 HEAD 前移＝按「构造基≠提交基」纪律弃用重建），追加前重读 HEAD=977436f3 末节=146 核定实取 **R147**。
## R148（2026-12-07 BOOLEXPR-EV3 续刀纯取证窗：E-0211 增补（Z-3）——增补Z-2 在册沿留铺满定谳＝F4 状态码语义名＋JASS 布尔位型／F7 0x12 通知时位／F8 槽8 带写真体＋FUN_6f0385c0 身份／沿留②④⑧闭·①维持原样；零桥零 job 零码零 War3.exe）

- 取证件＝零桥双探针 `evidence/parsers/probe_e0211_boolexpr_ev3_static.py`（49/49；摘要 `evidence/summaries/e0211-boolexpr-ev3-static.txt` 11,998 B，sha256 `484f5bb3f95d4ab148e52d7cead6f889fd19b73a0f8474c95dd415350f829e9b`）＋`probe_e0211_boolexpr_ev3_emu.py`（14/14；摘要 `e0211-boolexpr-ev3-emu.txt` 3,756 B，sha256 `a215f332fa4b2717e7f49aa1ed3ee0fd2f8cfd4cff7dfc098e00a13ca1a6bc82`）；双跑同哈希＋--check 逐字节一致；零 REA job、零 War3.exe 启动/attach、零 crates/ 触碰。
- F4 定谳（沿留③ 闭）＝FUN_6f1bfac0 全体新读数（op 预算 0x493e0 明写压栈 0x6f1bfb48＋状态臂恰三特判 1/2/6〔销子 VM 置空；2 附 FUN_6f18cb00(0x6f966000="Script function timeout!", 码+1)〕＋其余码原样返＋a5=+tex（0x6f27a1b0）上下文注入臂〔boolexpr 路恒 0〕）；解释器 0x6f7f1a20 出口站全集恰 6＝{1 正常 RETURN@2856, 2 op 耗尽@1c4f〔pc 先推进再 cmp 预算〕, 3 Sleep@282c, 4 sync wait@20a0, 6 未初始化读·压栈@202e〔0x6f7f30c0 槽型字零检查〕, 7 除零@2874}——**无 0 号出口站**（FUN_6f7e2fa0/6f7f2b40 全路直达、FUN_6f7eda50 直索引无零码路）＝emu 注入面产品零建行为；JASS 布尔位型＝0x27 RETURN 臂 `mov eax,[ebx+0x70]; mov [ecx],eax`（0x6f7f284c）＝帧槽 0 值 dword 原样单字透传（emu 真字节码向量 imm 1/0/7 无布尔钳制；超时 rc=2 出参零写）；**「返串槽」勘误＝临时子 VM 缓存槽**（FUN_6f7e2f40=派生子 VM/0x6f7e3900=销 VM，E-0330 G9 对合）。
- F7 定谳（消费注记Z-2 披露⑤ 闭；e0242.md 文末段同步补行）＝0x12 通知同步内联全序（changed 门 0x6f7f1e6d→前置 RELEASE 0x6f7f1e79..ecf→元素写 FUN_6f7ec6e0 0x6f7f1ecf..eda→后置 RETAIN 0x6f7f1eea..f1a→新键名查 0x6f7f1f3e..f63→臂尾 0x6f7f1f63 `jmp 0x6f7f1c3a` 派发环头）＋0x11 写先于名查同形——引擎无延迟队列/续体泵概念，臂内嵌套 VM 执行同步完成；产品 0x12 通知调用点＝VM-attended 边界与 0x15 臂同构（续体泵挂通知调用返回后）。
- F8 定谳（J③ 闭）＝FUN_6f0385c0＝`xor eax,eax;ret 4` 恒零体＝五族基类槽8 缺省（vt+0x20 归属表：CTriggerExecution/Condition/Action/CJassFunc/CAgent 全读同值，增补J1 复验）·CTriggerWar3 唯一覆写 0x6f279450（直调基类取 seq 基恒 0→双站 seq=0/1、EAX=2 恒定）；槽8 带写真体对拍（emu）＝FUN_6f043dd0→REQAPP（FUN_6f0f3030 blob 0x2c 拷贝＋记录 {[+8]=0,[+0x1c]=arg4,[+0x20]=4448}）＋REQFLUSH（{4448,0,1,seq,kind,0×4,−1,−1}）·SLOT8 双站（站 1 模板 [+0xc]=2＋seq=0、站 2 [+0xc]=1＋seq=1、out=0 带零写）；族带写臂全表 kind1/2/3（0x6f043db0/0x6f044440/0x6f044640/0x6f044480/0x6f044680＋FUN_6f0f2810/28a0）；带读侧=q vt 槽10（Z8 在档）·带条目→存档 wire 与 kind 类归属＝存档/上报域消费窗接口（登记）。
- 沿留② 闭＝q 解析核真体三跑对拍：FUN_6f02f040（hash 键=请求对象 tag→[0x6fbb82bc] AGILE 表；hit→FUN_6f03a760／miss→FUN_6f102450）→FUN_6f03a290 根单例 [AGILE+0x34] 惰建（FUN_6f120628(0x20,0x1d,0x6f9528d8)＋FUN_6f04d0a0(0xbc,0x200)）→FUN_6f03a170 自由链 [容器+0x14] pop／FUN_6f04d150(-2,0x6fb7a624)＋vt=0x6f95288c（CAgentBaseAbs）＋新 q {+0xc='+agl',+0x10='+aga'}→FUN_6f03a760 [q+0x10]=[ebx+4] tag 写站·q 经 EAX 返回（FUN_6f03a760 出参写自身帧局部非调用方指针）；emu 三跑＝跑 1 惰建＋新 q、跑 2 同 tag 第二枚 q（**无类型级缓存**）、推回自由链跑 3 复用 q1；FUN_6f03a780 同体孪生——消费注记Z C8「若 q 按类型缓存则全实例共用 kind 对」读法作废（TriggerKindSource 建模面不变）。
- 沿留④ 闭＝54 站字节复扫与 §9 清单逐一相同；重分类 5 站＝事件注册类过滤式求值站（0x6f259f2e∈6f259eb0 UnitInRange/0x6f25a008∈6f259f90 0x80275/0x6f25f612∈6f25f5a0 CUnitEventReg/0x6f25f061∈6f25ef50 PEVT/0x6f25f8ff∈6f25f8b0 CVariableEventReg——接收者=注册期 is-a bExp 门控 boolexpr 过滤式）＝**boolexpr 可达站 11→16**；38 别类逐站域归属＋receiver 源钉值全命中（渲染/迷雾/呈现/HUD 9/攻击/UANIM/死亡/运动/AI 4/会话 4/能力技能 6 等）；0x6f378310/0x6f75cf09 未确认维持。
- 沿留⑧ 闭＝CTriggerWar3 ctor 0x6f277600 引用恰 2（生成器槽0 FUN_6f279f00 唯一活站＋thunk 0x6f27a120 零 rel32 零 imm32 静态死）；生成器槽0 零 rel32 直调（虚调唯一在档站=借出事件处理器 FUN_6f0307e0 kind2）；生成器对象双写站（运行期 ctor 形 FUN_6f277200 vt 写站 0x6f277213＋静态 init 0x6f0083fc→全局 0x6fbe4f44）；挂接体 FUN_6f038110 引用恰 7 站复验——**创建面闭合：一切实例（含内建，若存在）都经借出事件链→生成器 vt 槽0→ctor→挂接同一链**；生成器槽0 间接调用站全集＝静态边界登记。
- 沿留① 维持原样＝仅运行期六条配方在档（kind 实值/共享粒度/q 装表/AGILE 节点/Ipse 指针/VM 状态码实测），本机禁启动归他机运行期窗。
- 落码契约 C13–C16（调码壳全形〔超时叶=0 确定面·返串槽更名〕／0x12 通知＝VM-attended 边界与 0x15 同构／槽8 带写契约〔seq 基恒 0·kind1〕／q 解析核无类型缓存）＋勘误候选四则详见档增补Z-3 节。
- 账目＝docs/evidence/e0211.md 增补（Z-3）节（工作树 CRLF 直列追加，+17,994 B/64 行）＋docs/evidence/e0242.md 文末补行（CRLF 直列，+501 B）＋EVIDENCE E-0211 行增补 token（BLOBFILE 自 HEAD=c2388135 字节构造、锚唯一预验）＋TRACKS TR-BATTLE 概要行 R148 段（BLOBFILE 同法）＋台账 R148 节（BLOBFILE 同法，台账纯 LF）＋任务记录 .zcode/plans/battle-e0211-ev3-20261207.md（工作树直列）；号位史＝开工（HEAD=6ed340ac 末节 R145）初认 R146，班中 R146（INPUT-W3 `977436f3`）/R147（FXENV-EV5 `c2388135`）两窗相继先落保号，本窗让号实取 R148（追加前重读 HEAD=c2388135 末节=147 核定）；他窗在途件（UANIM-W5/HUD-EV5 e0335/JGAP-Q6/JGAP-Q8B）零触碰零卷入；全量未跑（多窗口令 2026-12-05）。
## R149（2026-12-07 HUD-EV5 纯取证窗：E-0333 增补（HUD-EV5）——EV4 未决四件定谳＋EV3 未决①②③⑤⑥⑦⑧复核定谳＋R140 沿留三件闭合＋勘误 K11；零桥 Capstone 纯字节读＋uc_emu32 真字节；零 REA job、零 crates、零 War3.exe、零新 E-ID）

- 证据面（查库先行，命中即引）：E-0333 全档（正文＋增补 HUD-EV2/EV3/EV4＋消费注记一–六）＋EV4 两摘要（438 条钉/58 条钉/86·62 站普查）＋e0333d/e0333e 探针配方复用＋E-0223④（九宫双轨通用形）＋E-0246（A/B 串表）＋E-0264/E-0314（交叉指针）＋EV3 static §7 语料钉（ResourceBar.fdf sha16 `88a62703a9a8a023`）。班前核对双二进制 sha256 与档头一致；桥状态＝驱动未运行/Ghidra 桥冷/队列 2（按纪律报用户未预热，全程零桥）。
- 取证件：探针 `evidence/parsers/probe_e0333f_hud_ev5_static.py`（sha256 `e9c6131e…cb63`，267/267）＋`probe_e0333f_hud_ev5_emu.py`（sha256 `c001fe14…e53a`，76/76，uc_emu32 真字节）→ 摘要 `evidence/summaries/e0333f-hud-ev5-static.txt`（24,028 B，双跑同哈希 `aaecf7d7…5500`）＋`evidence/summaries/e0333f-hud-ev5-emu.txt`（5,505 B，双跑同哈希 `f27590c2…3ea3`）。
- **EV4 未决四件定谳**：①FUN_6f46f570（438 条）逐字段转录＝聚合体 0x5c 布局（ctor FUN_6f37e570 互证）＝5 int 计数（+4/+8/+0x50/+0x54/+0x58 plain 加）＋15 float 统计（+0x10..+0x4c 软加 FUN_6f0529d0）＋三枚「2」（+0x00/+0x0c/+0x18 不入累加）；链走 [unit+0x1dc/0x1e0]→FUN_6f044150、逐记录 FUN_6f37e570 构两本地聚合→vt+0x2d4(rec,&L1,&L2)→同偏移对称累入、下一对 [rec+0x24]/[rec+0x28] 双 −1 终止；emu 全 20 字段位型（单记录恒等＋双记录 f32 逐步舍入 oracle）；消费互证＝bars 修饰加数槽 +0x38/+0x40/+0x3c/+0x44。②0x50065/66 叶体＋FUN_6f3afc70 重放链逐句＝FUN_6f3b5ca0（80 条）五门含 **f==0 等值早退门（ucomiss+lahf+test ah,0x44+jnp——NaN/非零有序落穿，emu 翻转定谳）**＋arg==−1 动画列表臂 {cur,0x26,0xb?} vs FUN_6f186820(帧,0x100)＋f>0 投 0x50067＋[+0x258]=1；FUN_6f3b5e50（39 条）旗门→取消→验证→**FUN_6f3aeeb0 栈参＝wrapper 值传（调用方预增引用转交所有权）**；FUN_6f3afc70（58 条）九步全形（flag 插 0x26、FUN_6f322e40/10 计数循环、FUN_6f186590/6f184f00）。③挂起块族体级＝FUN_6f7c0480（27 条：单槽顶旧、f>[0x6f950d84]=0.0 门、字段 {+8,+0xc,+0x10,+0x14,+0x18}）＋FUN_6f7c0420（13 条：注销＋−1 哨兵）＋FUN_6f7c0500（17 条重臂同字段）＋**FUN_6f7c0560（21 条到期回调：码→全局事件 0x6fb6a964+8、f→+0x10、a4==0 自取消/≠0 重臂、载荷 vt+0xc 派发）**＋FUN_6f7c0290（5 条 ctor vt=0x6fa5d8d4）；事件通路两路定谳（0x50065/66＝UI 事件系兴趣注册 FUN_6f339cf0 代理 0xc0100/0xc0101、0x50067/68/69＝挂起块路，同入分派体 FUN_6f3a0420）；86 站 74 宿主/62 站普查对账吻合。④'PnUA' +0xa8 闭至数据面边界＝常量站恰 4（push 查询/get 体 6f57b710/孪生体 FUN_6f57e900〔.rdata 表站 0x6fa17610 非孤儿〕/查询壳 FUN_6f58c430〔E8 站落 5 字节步距纯 call 带＝线性解码伪宿主 FUN_6f4692b0，真派发方 FUN_6f1c9460 域〕）；记录侧标签零写站＝数据面构造沿留；[r+0xa8] 写站 143＝多类共享偏移。
- **EV3 未决复核定谳**：⑥布防旗写方全集闭合＝disp32=0x144 写站全镜像恰 81/族域恰 7（建帧体=0、帧族 dtor=0、**FUN_6f3b0c80(bar,flag) 唯一动态站〔读 [+0x148]/[+0x14c] 确证接收者；flag==0 ⇒ FPS/mem 双帧写空串〕**、另 4 站＝肖像/信息面板域另类物件）；**FUN_6f3b5fd0 翻转壳（6 条）＝零 E8＋零 dword＝静态孤儿，运行期布防触发面沿留**。③半闭＝FUN_6f1abb40（58 条）逐式执行台＝4×4 列主序 out_r=Σ_c M_f[r+4c]·v_c 行内 ((t0+t1)+t2)+t3 逐积逐加 f32（受控＋50 LCG 位型全等）、ctx 构建四体维持。⑨闭＝INFO/WOOD 首档=0 语料对读一致。⑧部分闭＝FUN_6f3b3f40 11 宿主中成本槽 [+0x58c/90/98] push 恰 3 宿主（6f3ac2c0/6f3ac790/6f3b5010）、写方＝六处通用 ctor 域＝基类通用字段、运行期填充时机沿留。①②⑤⑦维持（⑤=EV4 已闭确认；①新增负结论一通道 call [reg+0x38] 恰 4 站均不在 UI 域）。
- **R140 三件闭合**：成本/icon 锚链结构化补钉（渲染1/渲染2/icon0/icon k>0/**成本渲染[k] (slot3, rel=icon[k], id5, 0.003125, 0)**/子对象六站全量）；FPS 站 FUN_6f3b0bc0（56 条）正文逐句（节流三段 0x6fbe6e4c·0x2710·0xfa／通道 7 计数 FUN_6f0e3510(7)→+2^32 修正 f64 表→÷100.0f→" FPS: %-4.1f" 带 0x40 容量）＋mem 站 FUN_6f3b18e0（78 条）正文逐句（FUN_6f154da0 浮点时刻 2.0f 节流／FUN_6f819184 独占遍历两累加器→×2^-20→"mem (MB): %5.2f/%5.2f"→**写帧实参＝空串——格式化缓冲死值，引擎原版怪癖转录定谳**）；ResourceBar.fdf Texture 语句全形（模板 0.01640625²＋Gold/Lumber/Supply 三实件 TOPLEFT 锚＋UpkeepIcon 注释形）＋ToolTipBorder bg 描述体实例面（FUN_6f0c30a0 ctor＋调用侧覆写 [bg+0x38]=0.01 终值〔ctor 缺省 0.025〕、四角内缩 0x3af9096c=0.0019×4、alpha 0xff、双边名→FUN_6f0b9e10→[tip+0xcc]）接 E-0223④。
- **勘误 K11**：EV3 static 摘要位型行「0xbb83d70a=−0.004023437388241291（图标 0 号锚 y）」＝全镜像 .text imm32 恰 0 站；真实＝0xbb83126f=−0.0040000001899898052（0x6f384af1 原始字节 `c7 44 24 04 6f 12 83 bb`）；EV3 档 §Q3 与消费注记五沿抄同值——产品 emission 图标 0 锚 y 若按 −0.0040234 落值＝消费窗修面。
- 测试侧自纠三处（零产品码，真字节为准）：emu §6 `rig.reset()` 中途清 chain 表自伤；emu §5 oracle 输入未先舍入 f32（`m.wf` 写入即舍入——受控例恰 f32 精确值掩盖）；emu §3 叶体 `test ah,0x44+jnp` 语义初判反（f==0 等值才早退、NaN 落穿）。
- 验证：双探针自检 267/267＋76/76 EXIT=0＋双跑同哈希；零 crates 触碰（零 cargo 面）；evidence_index_format 提交前 blob 置入工作树实跑见提交节；**全量未跑（多窗口令 2026-12-05）**。
- 账目：`docs/evidence/e0333.md` 增补（HUD-EV5）节（工作树直列追加，CRLF 保持，+16,885 B/86 行）＋EVIDENCE E-0333 行增补 token（BLOBFILE 自 HEAD=c2388135 字节构造，锚唯一预验，+92 B）＋TRACKS TR-BATTLE 概要行 R149 段（BLOBFILE 同法，+1,660 B）＋本节（BLOBFILE 同法，台账纯 LF）＋任务记录 `.zcode/plans/battle-hud-ev5-20261207.md`（工作树直列）。号位史＝开工（HEAD=6ed340ac 末节 R145）备认领 R146，班中 977436f3（INPUT-W3）保号 R146、c2388135（FXENV-EV5）保号 R147、5bf55d41（BOOLEXPR-EV3）保号 R148，本窗让号实取 **R149**（提交前重读 HEAD=5bf55d41 末节=R148 核定）。
- 落码契约＝E1 挂起块族／E2 肖像事件臂／E3 修饰求和器（bars BarAddends 内化）／E4 FPS·mem 站（session_hud 文本域接真正文）／E5 变换核（viewport_poly FnMut 换真转录）／E6 tooltip bg·锚链（cost_rects 内化；图标 0 锚 y 修值 −0.004）。沿留＝派发者与 u,v 站／Draw 执行台／ctx 构建四体／布防运行期触发面／成本槽填充时机／'PnUA' 构造数据面／E-0209 沿留③④／运行期取值配方。
## R150（2026-12-07 JGAP-Q8B-W 纯消费写码窗：E-0319 增补（JGAP-EV）§Q8「存读档交界」消费＝R134 VersionSupported 半边的另一半——FUN_6f1da950 门模型落码＋七站 containment 机械对拍＋ReloadGameCachesFromDisk/SaveGameCache 两臂按全体升级＋六站门接线；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针）

- 证据面（查库先行，命中即引零重复取证）：`evidence/summaries/jgap-ev-static.txt` §Q8（LF sha256 `73eda1d1…e0439`＝R134 同锚）＋`docs/evidence/e0319.md` 增补（JGAP-EV）节＋e0211-natives 表（LF sha256 `52d802db…724c`，七站 containment 机械对拍源）＋门两体在档（e0213 batch `FUN_6f30e910`＝[CNetSession+0x2288] tag ∉{'LOOP' 0x4c4f4f50,'NONE' 0x4e4f4e45}→1／e0213 raw k `FUN_6f30e9a0`＝[+0x610]==1）＋E-0278 面①同体全局门＋E-0264d S4.8（+0x610 极性跨域未决 R5 沿守）＋E-0328 存读档族承载面＋E-0231 worldstart（tag 域）。零重复取证、零新 E-ID。
- 落码（`world_runtime/misc_ui_flow/flow_save.rs`＋`script_runtime/cache_hashtable_natives.rs`＋`script_runtime/misc_ui_flow_natives/flow_save.rs`）：①门模型 `disk_io_gate`＝FUN_6f1da950 10 条全体转录（单机门 ≠0 ∨ 录像门 ≠0→false 不可写盘、双零→true）＋七站表 `DISK_IO_GATE_SITES`（站/native 入口对；**SaveGameCache 0x6f1f3790 不在列**＝其体不经共享门、写档核头站自带录像门）；输入＝会话窄输入 multiplayer/replay（M2-W 单一真相不建第二载体）。②Reload 臂按全体升级＝门（站 0x6f1f2c47，+7）先于一切：门不过→`false` **零交界事件**（`pop esi; ret` eax=0 原样）；门过→交界事件＋具名拒（重载核 FUN_6f226c50=FUN_6f21a330(1) 深体 E-0080/E-0092 沿留）——旧拒因文案「读档体 FUN_6f1da950 未展开」随未决⑤定性勘正废止。③SaveGameCache 臂按全体升级＝解析 FUN_6f1cf890 null→`false` 零交界；过解析→交界事件＋具名拒（写档核 FUN_6f2293b0 深体沿留）；空参探针 ArmedReject→ArmedOk。④六站门接线＝LoadGame（+0x1e）/SaveGameExists（+0x17）/RemoveSaveDirectory（+0x17）/RenameSaveDirectory（+0x1b）门置路径检查前（站近入口）、SaveGame 沿 E-0328 门序改走 `disk_io_gate` 单一源、CopySaveGame 盘门居末（站 +0x11b 深于窗/计数门）；门拒语义（B 名返 false／LoadGame void 静默）按 reload 全体同形转录＋`gate_reject` 事件照录。
- 定谳与勘误候选：七站 containment＝站址∈(入口,次入口) 机械对拍成立＝磁盘 I/O 族逐名共享门；**逐站门序（reload 除外）未逐字节＝沿守登记 U-Q8B-1**（reload 全体同形）；E-0328 面「LoadGame 除路径校验外无已证门」＝勘误候选（门站 0x6f1f064e 近入口在档）；tag 域全谱/＋0x610 极性＝E-0213/E-0231/E-0264d R5 跨域沿留（产品窄输入不裁）。
- 验证（隔离树；主目录 lib 班中被他窗在途 menuflow 域中间态挡编译＝`menuflow/runtime.rs` E0061/E0382 归属不明不代修，R146 先例；本窗文件面与各在途窗零重叠零卷入）：battle_cache_hashtable_e0319 新测 `q8b_saveload_gate_stations_and_early_exits`（两摘要 LF sha256 双锚＋门体 10 条逐行转录核＋组合四向量＋七站清单行/natives 表双机械解析＋SaveGameCache 零站钉＋两全体关键行＋早退臂四行为）＋h6 交界事件序不变＋`all_122` 翻面 126 Ok＋bridge 套件门拒臂（replay：LoadGame void/SaveGameExists false/CopySaveGame 盘门居末不计数＋multiplayer：LoadGame——末三事件序钉、save_io 38 事件序钉）＋e0328 主套件零触碰回归＋native_coverage_audit_e0211 E-0319 族锁 121 Ok＋1 拒；rustfmt 六触及件 LF 保持。TEST-RESULTS-TBD。**全量未跑（多窗口令 2026-12-05）**。
- 账目：`docs/evidence/e0319.md` 消费注记二（BLOBFILE 自 HEAD=dda6e66c 字节构造、纯 LF 锚唯一预验）＋EVIDENCE E-0319 行增补 token（BLOBFILE 同法）＋TRACKS TR-BATTLE 概要行 R148 段（BLOBFILE 同法）＋本节（BLOBFILE 同法，台账纯 LF）＋任务记录 `.zcode/plans/battle-jgap-q8b-saveload-20261207.md`（工作树直列）。
- 号位史：开工（HEAD=c2388135 末节 R147）认领 R148；班中 HEAD 两度前移——BOOLEXPR-EV3 续刀窗（5bf55d41）先落保号 R148、HUD-EV5 取证窗（dda6e66c）再落保号 R149，本窗两轮让号实取 **R150**（构造前重读 HEAD=dda6e66c 末节=149 核定；本窗 R148/R149 认领均未落任何提交，让号干净）。
## R151（2026-12-07 UANIM-W5 纯消费写码窗：E-0336 消费注记三——UANIM-EV4 三消费接口一次落齐＝死亡站宿主侧前置(1,1)＋swim 三站形接线＋apply_side_init 填真；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针）

- 证据面（查库先行，命中即引零重复取证）：e0336.md 增补（UANIM-EV4）§(二)宿主侧死亡站链（slot3 三层/stub 形/引擎时序定谳）＋§(五)swim 三站触发形＋§(六)init 块真值＋e0247.md 增补三/四（FUN_6f65ab50 恰 2 E8 方＝FUN_6f5c8a80(0,0) 解挂体与 FUN_6f65c480@0x6f65c51a (1,1)）＋R124 消费注记二（落点与沿留）；上游 E-0333 增补五（FUN_6f037350 池解析指针）引用维持。
- 落码三件：①死亡站（attack_chain/death.rs＋execute.rs）＝death_process_with_death_transition 改置转移前置（ops[0]＝DeathTransitionDispatched；R124 尾行接线＝时序偏差退役——R141 §(二) 0xd019f 守卫 FUN_6f65c480 内转移 FUN_6f65ab50(1,1) 先于 0xD0164→FUN_6f656da0 七步）＋实参换宿主侧 (1,1)（arg1≠0 ⇒ 树尾投 0xD0155、arg0≠0 ⇒ 无 655ee0/6607d0 调用记录；flags_5c 镜像＝死亡前旗域）＋execute_attack 增 death_anim: Option<DeathAnimChannel> 缝隙（derive 收窄 Debug——Clone/PartialEq 全仓零使用方；签名 &→&mut take；None ⇒ death_process 纯七步既有形零变化；生产宿主接线沿留＝attack_execute 无生产调用方模型层）。②swim（unit_anim/switch.rs）＝SwimWriteStation 勘正形五臂（QueryBranch6f666d50{query_nonzero}＝0x142 支〔≠0 or 0x20 站 0x6f666e92／==0 and 0xffffffdf 站 0x6f666e9b——清支掩码不含 bit5〕/CondEntry6f67a860{arg_nonzero}＝cmp [ebp+8],0; je 0x6f67a874 形/ClearEntry6f67a874/SetEntry6f67a880/Clear6f655820 维持；R124「SetThenClear/SetClearSet」读法退役＝表述勘正落形）＋swim_gate_query＝FUN_6f631570 组合（返 1 ⇔ 旗2查询≠0 ∧ 旗0x40查询==0——v3 体 dump 权威）＋swim_readout_write 每读出触发形接线（触发形三形＝读出泵挂 FUN_666d50 36 E8 方/native 臂 0x6f1db100 尾跳 'ChooseRandomNPBuilding' 语义链存疑登记/三入口运行期间接面——生产调用方沿留）。③apply_side_init 填真（switch.rs＋unit_attrs/mod.rs）＝move_rec_6c→block_6c 勘正改名（块+0x6c＝FUN_6f65b3c0(记录) 类型表项——R141 §(六) 勘正「移动记录+0x6c」；CreateUnit 臂 ::default() 零破；缺省零＝登记面近似非真值维持，真值显式输入可填、深体未转录沿留）＋side_type_selector＝FUN_6f668680 全模型（dec/cmp 0x3f/ja→0 门＋64 项 byte 表＋byte→N）＋movement_record_apply_slot＝FUN_6f115350 写形（[rec+0x88]=(old&0x3fffffff)|((slot&0xff)<<30)；slot=N>>1 经 FUN_6f03f510 槽直通——FUN_6f037350 callee 不清栈形；池解析/[rec+0xa8] 承载沿留）。
- 零桥补录（消费窗缺口闭表——R145 今日先例，诊断脚本 .local/uanim-w5-jumptable-read.py 不入仓、零 REA job）：Game.dll（sha256 e04d1716…核实）直读①**跳转表 0x6f6686ac 5 项 {a6,94,9a,a0,a6} ⇒ byte→N＝{0→0,1→6,2→4,3→2,4→0}**——摘要 v3 线性扫「74」＝错位边界伪影（真字节 86 66）；②选择子表 0x6f6686c0 64 项直读与摘要行 1379 全等；③四臂首字节全中。勘误候选（归 E-0336 归属窗复核）：§(五) prose「esi==0 ∧ eax≠0 返 1」与 v3 体 dump **反极性**（dump：test esi;je 出口;test eax;jne 出口;mov eax,1 ⇒ 返 1 ⇔ 位 2 查询≠0 ∧ 位 0x40 查询==0）——本窗按体 dump 落码（手抄让位字节转录先例）。新观察登记（只登记不落）：FUN_6f67a890 位1(0x2) 三入口族/[unit+0x280] bit6 两站（0x6f67c150/0x6f67ef45）/0x6f655da0 异域臂（and [ecx+0x20],0xffffff7f）/FUN_6f676620（站 0x6f66cdc5）/FUN_6f114e90（FUN_6f115350 头段）/注册窗邻串 ChooseRandomCreep/ChooseRandomItem＝坑④邻域形。
- 验证（主目录共享 target 定向实跑；主目录 lib 班中先后被他窗在途件挡编译〔geom_region E0382→他窗三处 E0063〕＝非本窗文件零触碰如实登记）：新套件 battle_unit_anim_e0336c **8/8**（先红后绿——首跑三红逐处按证据修：byte-gate 行址笔误 6f66cdaa→6f66cdac／致死向 draws 0x8000_0000→0xffff_ffff〔e0257 T6 同形 amount 11→Died〕／清支断言期望笔误〔and 0xDF 掩码不含 bit5＝产品按证据正确——R145「期望笔误非产品行为」同类〕）＋同域回归 8 套件 **136 测 0 红**（attack_chain_e0257_e0247 47〔run &mut 直通＋inputs 字面量补 death_anim: None 机械翻面〕/battle_unit_anim_e0332 19/battle_unit_anim_e0336b 13〔station 形·死亡站序·(1,1) 锚翻面＋block_6c 两处〕/battle_unit_anim_events_e0336 24/battle_unit_anim_integrate_e0332 12/battle_unit_attrs_e0318 7/death_source_e0263 6）＋rustfmt 后复跑零漂移＋cargo check -p war3 --all-targets EXIT=0（触及件 1 条 unused_mut＝HEAD 既有 f 只读非本窗——git show HEAD 同位置比对在档）＋rustfmt 八触及件（CRLF 四件 death/present/switch/unit_attrs fmt 后恢复；LF 四件保持）；LNK1104 风暴 --no-run 定向循环 3 轮收敛（101→101→0）；evidence_index_format 隔离树（git archive HEAD＋三 blob 叠置、独立 target、testdata Junction）**5/5 EXIT=0**（三轮弃用重建：第一轮 R148 基 c2388135 提交前 HEAD 前移〔BOOLEXPR-EV3 落 R148〕、第二轮 R149 基 5bf55d41 再前移〔HUD-EV5 落 R149〕、第三轮 R150 基 dda6e66c 再前移〔JGAP-Q8B-W 落 R150〕＝「构造基≠提交基」纪律三度执行）。**全量未跑（多窗口令 2026-12-05）**。
- 账目：`docs/evidence/e0336.md` 消费注记三（工作树直列追加，CRLF，+5,991 B/17 行）＋EVIDENCE E-0336 行开发 token（BLOBFILE 自 HEAD=0ad73cbe 字节构造、锚唯一预验）＋TRACKS TR-BATTLE R151 段（BLOBFILE 同法——行头「⓪ ⓪」双标＝HUD-EV5 插入形沿留至今、零触碰原样保留）＋本节（BLOBFILE 同法，台账纯 LF）＋任务记录 `.zcode/plans/battle-uanim-w5-20261207.md`（工作树直列）。
- 号位史：开工（HEAD=6ed340ac 末节 R145）初认 R146；班中 R146（INPUT-W3 977436f3）/R147（FXENV-EV5 c2388135）/R148（BOOLEXPR-EV3 5bf55d41）/R149（HUD-EV5 dda6e66c）/R150（JGAP-Q8B-W 0ad73cbe）五窗相继先落保号，本窗四轮让号实取 **R151**（追加前重读 HEAD=0ad73cbe 末节=150 核定）。


## R152（2026-12-07 JGAP-Q6-W 纯消费写码窗：E-0278 增补（JGAP-EV）§Q5 消费——blight 地形写方域三件落码＝序列化写体七字段序＋SetBlightLoc 真臂写方核链＋荒地刷写原语全形；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针）

- 证据面（查库先行，命中即引）：`evidence/summaries/jgap-ev-static.txt` §Q5 全节（786..839 行，FUN_6f473110 全 26 条＋FUN_6f473180 唯一 E8 调用者 0x6f472288＋0x6f473a70 调用面）＋`docs/evidence/e0278.md` 增补（JGAP-EV）blight 两体定界＋面⑦＋`docs/evidence/e0327.md` C8.1/U3＋`evidence/summaries/e0328-supp1-static-asm.txt` 三体前段＋SetBlight 本体＋`docs/evidence/e0328.md` U-M12＋`docs/evidence/e0253.md` §6 行 48＋`docs/evidence/e0211.md` slot18 存档序列化＋产品 save/content.rs TRIGGER_SAVE_FIELDS 先例。班前核 War3.exe `487622df…`／Game.dll `e04d1716…` 一致。
- 补录（消费窗补全，零桥 capstone 直读 Game.dll；读数入 e0278.md 消费注记二直列，诊断脚本 .local 不入仓）：SetBlightLoc 本体 0x6f1f3f80 全 32 条（四参 `(Hplayer;Hlocation;RB)V`：player 门 0x6f1d03d0→slot byte `shl dx,cl` movzx 掩码→loc 门 0x6f1d0010→[+0x24/+0x28]→0x6f02f150→edx=radius）＋FUN_6f472160 尾段至 ret 0xc（tile 核调用 0x6f472288＝ecx=[0x6fbe4238]+0x34、栈 add/mask/&{ax,ay,0}/&r'；布防 0x6f02f3c0 七推仅 add≠0；移除支 FUN_6f3f7f90+stat tag 0x6f472bd0/0x6f472bf0；半径对齐恒 +64 形）＋0x6f473a70 全 69 条 ret 0x18（负→0/上界钳 [this+0x60]-1·[this+0x6c]-1 cmovb/flag 分支行循环 6f2332d0·6f2334f0/y0>y1 零行）＋SetBlightRect 本体 0x6f1f4030 全 35 条＋FUN_6f472530（rect 门 0x6f1d0790；四边对齐回写**栈拷贝**＝原 rect 不变异；布防仅 add≠0）＋FUN_6f472320 尾（刷写站 0x6f4724ca、value=mask——jgap §Q5「∈FUN_6f472160」归属勘误候选＝实∈FUN_6f472320，FUN_6f472160 实止 0x6f472310）。
- 落码：save/content.rs（BLIGHT_SAVE_FIELDS 七字段序+blight_domain_save_write+SAVEGAME_PENDING 增行——捕获源/枚举序未证不入五面帧）＋新件 world_runtime/player_trig_geom/blight_core.rs（align_blight_radius/blight_slot_mask/blight_brush_6f473a70/blight_loc_write_6f472160+四记录+VA 常量组）＋geom_region.rs（BlightWriteRecord 增 mask·event_armed·brush_cells+store 两日志+apply_blight_rect 升级）＋natives/geom_region.rs（SetBlightRect 派发传 mask/界）＋tick_exec/native/units.rs（SetBlightLoc 拒面翻真臂）＋misc_ui_flow_natives（blight_bounds pub(crate) 单源扩面）＋mod.rs 挂载。
- 测试＝battle_blight_core_e0278 新套件 9/9（锚行复读/七字段序字节/mask 移位位级〔slot≥16 移出=0·count&31〕/半径对齐独立算术向量〔-64→-0.0f 位型=软加精确抵消符号沿首操作数，emu T2 同族——首跑期望笔误当轮修〕/刷写钳行/双臂行为/常量锚）＋同域回归八套件 98/0＋check --all-targets EXIT=0＋rustfmt 10 件〔melee_e0278 CRLF 保持〕；验证环境=隔离树（首建基 6ed340ac+本窗件 9/9+98/0；让号后 ab47abdc 基重建复验首轮全绿）；audit 翻面 ArmedOk 1185→1186/ArmedReject 106→105（单变量实验：临时还原 HEAD 拒面形实测 1185/106——与 R145 班在档叙事 1184/107 差 +1/−1＝班间翻面未入账目，如实登记）；LNK1104 风暴＝多窗共享盘面竞争循环收敛非本窗归因；全量未跑（多窗口令 2026-12-05）。
- 账目：`docs/evidence/e0278.md` 消费注记二（直列，工作树纯 CRLF 一致）＋EVIDENCE E-0278 行 token（BLOBFILE 自 HEAD=ab47abdc 字节构造、锚唯一预验）＋TRACKS TR-BATTLE R152 段（BLOBFILE 同法——行头插入形沿留）＋本节（BLOBFILE 同法，台账纯 LF）＋任务记录 `.zcode/plans/battle-jgap-q6-blight-20261207.md`（工作树直列）。
- 号位史：开工（HEAD=6ed340ac 末节 R145）初认 R148；验证完成后准备账目时发现 HEAD 已前移 ab47abdc——R146（INPUT-W3 977436f3）/R147（FXENV-EV5 c2388135）/R148（BOOLEXPR-EV3 5bf55d41）/R149（HUD-EV5 dda6e66c）/R150（JGAP-Q8B-W 0ad73cbe）/R151（UANIM-W5 ab47abdc）六窗相继先落保号，本窗初认 R148 被 BOOLEXPR-EV3 占号，让号实取 **R152**（追加前重读 HEAD=ab47abdc 末节=151 核定）；本窗十代码文件 6ed340ac..ab47abdc 零他窗触碰（撞面检查在档）。
- 沿留＝tile 核 FUN_6f473180 体未逐（7 刷写站实参推导/逐格判式）／行填两 callee FUN_6f2332d0·FUN_6f2334f0 体／0x6f1ce680 网格对象原点缩放／blight 域对象七字段语义与序列化环枚举序（SAVEGAME_PENDING）／0x6fbb81e0 值／事件 0x4fb0000+回调 0x6f472880 消费域／U3 视觉过渡与建造联动；消费接口＝tile 核体取证窗（SetBlightLoc 格效果精确化）／行填体取证（雾格 per-cell 值语义）／SetBlight 臂记录升级（同核链站记录）／blight 域存档面捕获源（序列化环窗）／jgap §Q5 归属勘误候选裁决。

## R153（2026-12-07 FXENV-EV6 对局线 FX 环境第六班纯取证窗：E-0313 R147 三件待桥 job 一次清账＝①帧宿主派发容器定谳＋②时钟泵带归属定谳＋③U-13 权威 edx 表与装载完成链闭；共享桥 6 job＋零桥双通道对拍；零 crates、零 War3.exe 启动/attach、零运行期探针、零新 E-ID）

- 证据面（查库先行，命中即引）：EV5 §G 未决 1/2/3 三件（`docs/evidence/e0313.md` 增补（FXENV-EV5））＋在库容器体 16 件（lightdom/lightdom2/lightdom3/job-lrgw/e94a-event/huddyn-f-round4/e0251_b/e92e/e0223b/e0297b/e0177b/e0209-a/e124a/e0213c/deathsource/e0297p/e0274c/e0300p/scene-chain/e2219e/e215c/e146b/e0220d/e0295ak/p0-vtable7/e0234h/e129a/e0234a 族）＋EV4 raw 五件＋EV5 摘要（a5f109af…）。班前核 War3.exe `487622df…`／Game.dll `e04d1716…` 一致。
- 桥纪律遵行：开工判活＝驱动未运行桥冷→报用户→用户裁决本窗预热（--warm pid=18936 桥热队列 0）；队列他窗遗留件零触碰；冷重启首 job 首项 open_binary(Game.dll) 遵守；投 6 job（ev6-resolve/b1/b2/b3/b4/c2）33 件反编译全 ok 零 isError，raw 六件入库 `evidence/raw/out-2026120713{1359,2711,3751,3758,3802,3942}-e0313f-ev6-*.json`＋job 五件 `evidence/jobs/`。
- ①定谳（帧宿主派发容器）：xrefs(0x6f368480)=`["0x6f98dcfc"]` 唯一＋procedure_references(incoming) 19 条全体内（18 跳转＋1 DATA=vt 槽）＋零桥 dword 扫描三通道一致＝**全镜像引用恰 1＝vt 槽本体**；**派发容器＝FUN_6f099210**（UI 控件基类逐帧走查体，157 vt 共享安装槽 9）：站 0x6f099446（`mov ecx,edi` this 语境 `call [edx+0x2c]`）＝自派发槽 11（CGameUI 实例上＝帧宿主 FUN_6f368480；三实参 `(*param_1,param_1[1],param_1+6)` 与 ret 0xc 形吻合）→0x6f099449/452 槽 12/13 自派发序→0x6f09947a `[edi+0x1c]` 子链 `call [eax+0x24]` 槽 9 递归＝UI 树逐帧走查闭环；槽 11（帧宿主）与槽 12（FUN_6f3681c0）均 CGameUI 独占覆写（dword 引用各恰 1）、槽 13 体 156 vt；26 站逐站定性收敛（权威容器 23，启发式失配恰 1=0x6f0ba161→0x6f0ba100）：唯一帧宿主派发站 0x6f099446，余 25 站各类自身 +0x2c 槽（W32\OsTcp.cpp TCP 0x6f164d90、NetProvider.cpp 0x6f851290 族、能力域/AI 域等，20 件容器反编译入档）＝EV5「逐站定性未收敛」闭。
- ②定谳（泵带归属）：0x6f05e0de∈**FUN_6f05df90**＝**EvtSched 带体**（`"EvtSched.cpp"` 源串钉＋Ordinal_401 0x214 上下文＋`"Context: interactive = %u, idleTime = %u"` 格式串＋FUN_6f05b360 布防 1000.0f 周期条目→尾调 FUN_6f05d5d0 跑泵）；FUN_6f05d5d0 callers 恰 `[FUN_6f05df90]`；FUN_6f05df90 caller＝FUN_6f057210＝纯 thunk；FUN_6f057210 callers 恰 5 三域＝boot 0x6f027fb0（`"Warcraft III (build 52240)"` 体，站 `FUN_6f057210(&LAB_6f027700,1,3)`）＋薄包装 0x6f0571e0（`(p,ecx?1:500,0)` 形零 E8 调用方）＋AI 域 0x6f84afc0＋会话域 0x6f8649e0/0x6f875540＝**三域五站共驱同一台泵**；事实E「世界时钟泵不在引擎环带体内」维持成立（主环十三站带序不含 FUN_6f05d5d0）；EV5「thunk 经 AUEvtContext 调度登记」勘正候选落定＝经 EvtSched 调度登记（AUEvtContext 状态泵 FUN_6f05fb10 与 EvtSched 调度泵 FUN_6f05d5d0 是同锁桶族两台泵）。
- ③定谳（U-13 权威表＋装载完成链）：FUN_6f18ec20＝宿主槽读改写核（FUN_6f18ea90(edx 直通)读现值→flags 位0/1/2=x/y/z 保留现值旗逐分量合并→FUN_6f18e850(3,&vec) 写回同槽；栈=(&vec,flags)；edx=槽号全程直通＝站 0x6f18ec45 体内直调站结构证）；直调读核 e700=`[[this+0x10]+edx*4]`→entry+0xd&4 刷新门（挂 EV4 vt+4/vt+8 体）→拷 12B；55 站逐站 edx 权威表（容器锚定同步 disasm 机械抽取＋探针 §6 逐站断言）：直调 21 站＝11×槽7＋10×槽8（EV5「7/8 直钉全数」复验）、包装 33 站＝槽0×5/槽1×16/槽4×5/槽5×1/槽7×3/槽8×3——**EV5 启发式四处 edx 勘误**＝0x6f2bada7→4/0x6f3934f4→1/0x6f2d849b→1/0x6f394093→4（push 0 误读为 edx=0）；槽语义＝7/8 精灵绘制锚点（FUN_6f182300 draw→FUN_6f12f0a0；帧宿主经三胞胎薄包装落 [CGameUI+0x18c..194]）·0 全屏 quad 位（{−1,0.8,−1} 形）·1 Ping/标记位（PingColor/PingAttackColor/PingWaypointColor＋0x28 步长 16 项环）·4/5 控件位尺寸（0x6f094e00 渲染态施加体）；**装载完成链体级＝FUN_6f0956b0 模型设置记录施加体**（rec 旗 &4 刻度/&1 槽7 位写/&2 弧度旋转/[rec+0x2c]==1 槽8 写 else 双 ed50；尾 entry+0xc|=entry+0x10|1 入口旗标记）↔读核 entry+0xd&4 点火＝写侧标旗读侧刷新读写闭环；权威容器 34（0x6f2d8110/0x6f2d8390 双共享）启发式失配恰 4 站（0x6f094dd0/0x6f095680→0x6f094e00/0x6f0956b0 非标序言）＝R131 U-13「1 job 空洞」闭。
- 取证件：零桥探针 `evidence/parsers/probe_e0313f_fxenv_ev6_static.py`（sha256 `ed633d54…0222`）→摘要 `evidence/summaries/e0313f-fxenv-ev6-static.txt`（184/184，8,600 B，双跑同哈希 `b12cb157…0036`）＋桥 raw 六件＋job 五件（上列）；账目＝`docs/evidence/e0313.md` 增补（FXENV-EV6）节（工作树直列追加，纯 LF，+39 行）＋EVIDENCE E-0313 行增补 token（BLOBFILE 自 HEAD=92a6e3e5 字节构造，锚唯一预验）＋TRACKS TR-BATTLE 概要行 R153 段（BLOBFILE 同法）＋本节（BLOBFILE 同法，台账纯 LF）＋任务记录 `.zcode/plans/battle-fxenv-ev6-20261207.md`（工作树直列）。
- 号位史＝开工（HEAD=dda6e66c 末节 R149）初认 R150，班中 R150（JGAP-Q8B-W 0ad73cbe）/R151（UANIM-W5 ab47abdc）/R152（JGAP-Q6-W ab5c6a2e→92a6e3e5 修复复提交）三窗相继先落保号，本窗两轮让号实取 **R153**（追加前重读 HEAD=92a6e3e5 末节=152 核定）；他窗在途件（TIMER-W2 timers 等）零触碰零卷入。
- 沿留＝帧宿主上游根实例槽 9 派发站（`call [reg+0x24]` 普查）／宿主表基址按接收者分立归属／FUN_6f05df90 寄存器实参装载站与 0x6f0571e0 数据引用面／槽 flags≠0 部分写站（6 站寄存器承载未逐）／26 站余 18 站容器业务命名；消费接口＝帧驱动窗接「槽 9 根派发站」取证点／HUD 消费窗接槽语义表（Ping 槽 1/控件槽 4/5）／U-13 消费窗接 ec20 merge-write 契约（flags 位旗）与装载链标旗协议。
## R154（2026-12-07 TIMER-W2 纯消费写码窗：E-0231 增补（TIMER-ELAPSED-EV，R144）消费接口五件落码＝FUN_6f215560 暂停支真核＋TimerGetRemaining 勘误锚＋step_family 全形 emu 钉改＋CAgentTimerExtended/FloatMini 建模精确化＋Extended slot3 fire 全局登记写站；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针）

- 证据面（查库先行，命中即引零重复取证）：`docs/evidence/e0231.md` 增补（TIMER-ELAPSED-EV）节＋双摘要
  `e0231-timerelapsed-ev-static.txt`（sha256 c16eaabe…，45/45）/`e0231-timerelapsed-ev-emu.txt`
  （sha256 c609a30e…，29/29）＋E-0327 D1.1/D1.2/D1.3＋E-0211 Timer native 五体＋E-0269 补记十＋
  事实J/timerdomain §8＋**ε 常量查库命中=E-0250 钉 DAT_6fb59470=0x3556bf95（8.00000009e-07，
  单源复用 motion_values::WALKER_TOL_BITS）**。班前核 War3.exe `487622df…`／Game.dll `e04d1716…` 一致。
- 落码五件：①`timer_elapsed_e0231`（tick_exec/native/timers.rs）＝FUN_6f215560 暂停支真核 doc 钉深体
  （0x6f215584..0x6f21558d 单条 dword 直拷）＋**CreateTimer 产物未 TimerStart 走 ctor 初值面改**
  （[+0x48]=[+0x50]=0.0f（emu T1）→elapsed=soft_sub(0,0)=−0.0f 位型 0x80000000（emu T2）——原
  timer_ext miss 早退 +0.0f＝非引擎形，本窗改）；②TimerGetRemaining 勘误锚＝world_runtime
  player_trig_geom/timer_unit.rs 注记 0x6f215570→**0x6f215560**＋TIMER_GET_REMAINING_NATIVE/CORE
  常量化（natives 表 0x6f1f8f80 对合）；③step 域核（tick_consumers.rs）＝`step_family_with_dt`
  FUN_6f036e70 直模型（暂停门 byte[族+0x4c]&1→零步进零 fire **且 +0x40 不写**〔emu T6a——旧读
  「推进照走」退役〕；cand=soft_add(now_040, dt)〔FUN_6f0529d0 软定点加核〕；值源≤cand→推进支：
  carry=soft_sub(cand,值源)、ε 门冲零后 [0x40]←值源（0x6f036ee7）→fire（阈值=值源）→尾
  [0x40]←余差（0x6f036efb）；值源>cand→空转支：尾 [0x40]←cand、族对 (1,0)（T6b/T6b2/T6c emu
  位级向量全套件钉））＋`step_family` 三参签名保持=差分供给包装（dt=值源刷新差·首步对齐——引擎
  dt 显式参/FUN_6f036e70 调用方与 +0x48 写方均未证＝供给面沿留；显式 dt 走 with_dt＝emu 对拍入口）
  ＋FamilyStepReport 增族对调用观测 (2,1)/(1,0)＋fire 阈值两支同=值源（e0231.md:187 旧读沿守；
  族对弹出成员归属沿留）＋TimerFamilyState 注记勘误（引擎 +0x44=分层档当前时刻非 tick 计数——
  产品观察计数不承载引擎语义）＋TimerDomain 增 last_refresh_048 暂态（wire 面不承载）；
  ④timer_unit.rs＝VA 常量组（CTIMERWAR3_VT 0x6f971174/CAGENT_TIMER_EXTENDED_VT 0x6f952aa0/
  CAGENT_TIMER_BASE_VT 0x6f95254c/FLOATMINI_VT 0x6f96fd80/EXTENDED·BASE SLOT4·SLOT6 GETTER
  0x6f0433f0/3900/33c0/38c0）＋TimerExtRecord 注记精确化（FloatMini 两枚值域映射；running 支
  .max(0.0) 钳位=对拍约定沿守维持）；⑤TickExecCore.expired_timer_registration
  （ExpiredTimerRegistration{expiry_value_01c: Option（node+0x1c 语义全形沿留=显式输入 None）、
  extended_handle}）＝[0x6fb59828]=到期值/[0x6fb59830]=Extended「当前到期定时器」全局登记写站，
  写站=execute_family1_fire 的 FireTarget::Timer 分支（TimerStart 通道专用；触发器/AI 通道不写；
  读方沿留）＋world_state.rs TimerDomain 回填一行（last_refresh 恢复侧 None）。
- 勘误波及面（同域回归期望按证据翻面，逐处引用 emu 钉）：trigger_journal（暂停帧 now_040=0.0
  T6a——旧「推进照走」退役）；tick_runtime（步进核推进支尾=余差 0 冲零位形＋暂停帧不写＋
  **tick_consumers 双编译根补 world_runtime/math 桩**（#[path] 独立根 E0433——math/softfloat.rs
  零 crate 依赖、motion_values 仅 super::softfloat））；save_restore（last_refresh_048 暂态比较
  归一＋锁步后族钟 chasing 形恢复侧对齐支偏移＝登记面，行为面堆/fire/计数全同断言维持）；
  jass_tick_exec periodic 用例到期序按族钟 chasing due 基翻面（t2 注册基=族钟 0.021 非旧 src 面
  ——引擎 TimerStart 注册读族时刻如实）。测试＝jass_tick_exec_e0211_e0231 **23/23**（新三测：
  timer_step_body_full_form_e0231〔T6a/T6b/T6b2/T6c/ε 冲零正零位型/差分供给双向量〕/
  timer_unstarted_bits_and_anchors_e0231〔T2 三读数位级含 −0.0f 0x80000000/T3 4.25 直拷
  0x40880000/勘误锚/常量组〕/expired_timer_registration_write_station_e0231〔写站落档+触发器
  通道不覆写〕；首跑两红＝ctor 初值面缺（+0.0 非引擎形，当轮按 T1/T2 改）＋T3 位型期望笔误
  0x41880000→0x40880000〔emu 摘要 00008840 小端对合〕）＋同域 10 套件 0 红＋lib 内嵌 984/984＋
  cargo check --workspace --all-targets EXIT=0＋rustfmt 十触及件（行尾逐件保持：CRLF 三件
  tick_exec·runtime·trigger_journal、LF 七件；fmt 后 jass/tick_runtime 复跑）。
- 验证环境＝隔离树（git archive HEAD=ab47abdc＋本窗十文件、独立 target、testdata Junction——
  主目录班中他窗在途 HUD-W6 emission 域中间态破 game_client bin＝R142 先例沿守不采信主目录数）；
  LNK1104 风暴＝多窗共享盘面竞争（--no-run 六轮名单滚动＋定向套件重试收敛）非本窗归因；
  **全量未跑（多窗口令 2026-12-05）**。
- 账目：`docs/evidence/e0231.md` 消费注记（工作树直列追加，纯 LF）＋本窗认领块（同档直列）＋
  EVIDENCE E-0231 行开发 token（BLOBFILE 自 HEAD 字节构造、锚唯一预验、行数不变）＋TRACKS
  TR-BATTLE R154 段（BLOBFILE 同法、行头插式沿守）＋本节（BLOBFILE 同法，台账纯 LF）＋任务记录
  `.zcode/plans/battle-timer-w2-20261207.md`（工作树直列）。
- 号位史：开工（HEAD=c2388135 末节 R147）认领 R148 号段——班中 R148（BOOLEXPR-EV3
  5bf55d41）/R149（HUD-EV5 dda6e66c）/R150（JGAP-Q8B-W 0ad73cbe）/R151（UANIM-W5 ab47abdc）/
  R152（JGAP-Q6-W 92a6e3e5）六窗相继先落保号（末窗 FXENV-EV6 1130636d），本窗六轮让号实取 **R154**（追加前重读 HEAD 末节
  核定；Q6 班中登记本窗 tick_consumers/world_state 在途瞬态＝其零触碰纪律如实沿守）。
- 沿留＝引擎 FUN_6f036e70 调用方与 +0x48 写方（dt/值源供给链上游）/族对 FUN_6f035100·FUN_6f034f90
  弹出成员归属（若弹出基=cand 则空转支 fire 晚一个步进增量＝差异面登记）/推进支 handler 执行窗
  读数差（引擎=[+0x40] 值源 vs 产品=步进核返回后尾值≤一个步进增量）/node+0x1c 到期值语义全形/
  [0x6fb59828/30] 读方（GetExpiredTimer 非槽5 通道）/Extended 分层钟臂（word[+0x38]≠0）位级/
  FloatMini 类全形/FUN_6f0529d0 全域标定/恢复侧 last_refresh 暂态偏移（登记面）。

## R155（2026-12-07 Q8B-EV2 对局线纯取证窗：E-0319 增补（Q8B-EV2）＝消费注记二沿留四件清账＝六站门序逐字节＋tag 域全谱＋0x610 极性＋写/重载核深体＋两真体站级；零桥 Capstone＋在库 raw 伪码双通道；零 REA job、零 crates、零 War3.exe 启动/attach、零运行期探针、零新 E-ID）

- 证据面（查库先行，命中即引）：e0319.md 消费注记二 U-Q8B-1..4＋E-0328 §5.2＋E-0213 面②③/增补#2＋E-0231 走查体/增补＋E-0264d R5＋E-0214 三摘要（record-pump/read-chain/container-format）＋E-0219＋E-0092＋E-0313；在库 raw 四体伪码通道全命中（e0213g/e0213k/e0214-f/e0214-d）零重复取证。班前核 War3.exe `487622df…`／Game.dll `e04d1716…` 一致；开工判活＝桥冷未触（本窗零 job 零桥）。
- ①U-Q8B-1 定谳：六站门站 +0x17..+0x1e 近入口，一律门先于路径检查 FUN_6f1e2580；**CopySaveGame＝盘门居首**（R150「+0x11b/盘门居末」双重勘误＝站 0x6f1dba0b−入口 0x6f1db9f0=+0x1b；字节序＝门→事件窗 FUN_6f1e5d90+0x80200→计数门 [+0x3e8]<0x10→FUN_6f1fba20×2→路径检查×2；gate-reject 不计数不变）；SaveGame 内序＝门→串解析→双危险串预检 FUN_6f81915a×2（'..' 0x6f962f38/':' 0x6f9670d0 直读）→重入锁 [+0x3e4] 置 1→路径检查；LoadGame 门 +0x1e 坐实 E-0328「无已证门」勘误候选。
- ②U-Q8B-2 tag 定谳：disp32=0x2288 全谱 13 站全会话带；imm 写值恰 {0x4e4f4e45} 双站（ctor 0x6f301444/teardown 0x6f30d70a 伴 [0x228c]=0）；动态写恰一站（FUN_6f30e610 BNet 带 0x6f30e7ca ebx/eax）；比较域三常量 {0x4e4f4e45/0x4c4f4f50/新录 0x424e4554 "BNET"＝FUN_6f30d990 `cmp tag;jne→0;ret [x+0x228c]` 卫门值取体}；FUN_6f30cd70（11 条）＝FUN_6f30e910（49B）同构孪生；FUN_6f30e2d0 纯 getter＋0x6f30e2eb 恒 NONE 小体；E-0213 增补#2 收口＝NONE 0x4e4f4e45 非 0x454e4f4e，读序装饰以值为准。
- ③U-Q8B-2 极性定谳：+0x610 会话带 imm 写方全谱 {0×5,1×1}（ctor 0x6f3014fc/walk 0x6f309b3c+0x6f309bca/latch 0x6f309c07/复位 0x6f312194）零动态写站⇒值域 {0,1}；槽读法（imul ×0x304 0x6f30ff3a·0x6f311045/发送门 0x6f30f1cd/PlayerLeave 0x6f310380/泵旗门 0x6f30ae66）与布尔读法（FUN_6f30e9a0 29B `cmp [x+0x610],1;sete al`/FUN_6f30e320 ==0→1.0 形）＝同值域两投影；E-0264d R5 ==0/≠0 消费冲突解除（相位不同）；FUN_6f30e9a0 标签收窄「录像门」→「对局会话在局门」；间接寻址域沿留。
- ④U-Q8B-3 定谳：写档核 FUN_6f2293b0 382B/103 条（SEH `sub esp,0x454`＝R150 帧值坐实）三门→五门→路径拼（DAT_6fa6acc0）→FUN_6f2f1980(0x800,1)→ctx+0x64<0x400→`cmp [ebp-0x44c],0x800000;ja`→FUN_6f2f2a50(路径,魔数,0x1b,0x17ab)（6f30e2b0 站 0x6f2294d5 对合）→头写→dtor；**栈参 gamecache 句柄零站未读＝效验 token**（E-0214 未决②闭半＝SaveGameCache 尾跳 0x6f1f37af 触发站）；重载核 FUN_6f21a330 583B/155 条三门→路径拼（'Save\WorldEdit\'/Campaigns.w3v ctx+0x24）→头读 FUN_6f2f2830→param_1 臂（≠0：FUN_6f21ae40(0)+[ctx+0x64]=0）→0x1182 版本门→旧格式重写（FUN_6f214680→FUN_6f206980→FUN_6f2293b0）/新格式（FUN_6f04d490→[ctx+0x64]）两支；容器深域＝E-0214/E-0092 边界引用。
- ⑤U-Q8B-4 定谳：FUN_6f1c3170 42B/15 条＝[host+0x400] 惰建 FUN_6f1c12d0＋建后即 FUN_6f21a330(0)（零参臂）→返槽值；FUN_6f1cf890 310B/112 条＝SEH+FUN_6f1c3200 会话进入→null→0→FUN_6f268380 句柄表→FUN_6f037350 单例→'lga+'(0x2b61676c) tag 门＋[x+0x20] 存活门＋inc [rec+4]（E-0319 §4 校验器同款梯全形，未决①旁证）→TRefCnt 尾三释放→对象/0。
- 验证（聚焦口径）：探针 `evidence/parsers/probe_e0319q8b_ev2_static.py` 自检 **86/86 PASS（0 FAIL）**（sha256 `3a8b3f22…c94ad5`）→摘要 `evidence/summaries/e0319q8b-ev2-static.txt`（71,544 B，sha256 `0dd3b7c4…f27801`）**双跑同哈希＋--check 逐字节一致**；evidence_index_format 预验＝token 段字数预算＋blob 置入工作树实跑（提交前）。零 crates/ 触碰、零 REA job、零 War3.exe 启动/attach、零运行期探针。全量未跑（多窗口令 2026-12-05；纯取证窗无测试面）。
- 账目：`docs/evidence/e0319.md` 增补（Q8B-EV2）节＋`docs/evidence/e0213.md` 增补（勘误收口）节（两档 BLOBFILE 自 HEAD=e094d30d 字节构造、锚唯一预验、纯 LF）＋EVIDENCE E-0319 行增补 token（BLOBFILE 同法）＋TRACKS TR-BATTLE 概要行 R155 段（BLOBFILE 同法）＋本节（BLOBFILE 同法，台账纯 LF）＋任务记录 `.zcode/plans/battle-q8b-ev2-20261207.md`（工作树直列）。
- 号位史：开工（HEAD=0ad73cbe 末节 R150）初认 R151；班中 R151（UANIM-W5 ab47abdc）/R152（JGAP-Q6-W 92a6e3e5）/R153（FXENV-EV6 1130636d）/R154（TIMER-W2 e094d30d）四窗相继先落保号，本窗四轮让号实取 **R155**（追加前重读 HEAD=e094d30d 末节=154 核定；本窗认领未落任何提交，让号干净）；他窗在途件（HUD-W6/UANIM-EV5 等）零触碰零卷入。
- 沿留：重载核旧格式支三体（FUN_6f214680/FUN_6f206980/FUN_6f21ae40）与 FUN_6f1c12d0 惰建体；间接寻址 +0x610 写站；FUN_6f30e610 BNet 动态 tag 运行期值域（他机）；FUN_6f312490/FUN_6f310c80 读站深体；六站门后尾段逐句（全 listing 在摘要）；消费接口＝C17 门序单一源（e0328_bridge「盘门居末」断言待消费窗修正）／C18 tag 三常量表／C19 +0x610 双投影模型／C20 写重载核+两真体全形。

## R156（2026-12-07 HUD-W6 纯消费写码窗：E-0333 增补（HUD-EV5）交付面四件消费＝①K11 勘误修面＋②E6 成本锚链六站内化＋③E4 FPS/mem 站正文接会话＋④ToolTipBorder bg 描述体实例面九宫发射；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针）

- ①K11 修面＝tooltip_frame::ICON0_ANCHOR_Y/_BITS 修真值 −0.0040000001899898052/0xbb83126f（产品此前按 EV3 错值 −0.0040234/0xbb83d70a 落值——错值全镜像 .text imm32 恰 0 站、真值=0x6f384af1 原始字节 c7 44 24 04 6f 12 83 bb，EV3 档 §Q3 与消费注记五沿抄同值＝消费窗修面兑现）；emission.rs/battle_hud_e0333e 注记同步＋位型钉入套件；本窗自纠＝分组十进制字面量 -0.0040_0000_1899_8980_52 抄丢一位 0（e0333e 位型断言红暴露、落 0xbb831273）——隔离 rustc 探针（.local/hudw6-literal-probe）机械对拍翻正为不分组字面量（手抄须机械对拍教训再证）。
- ②E6 内化＝TipFrame::construct 增成本渲染[k] 锚记录 (slot3, rel=icon[k], id5, 0.003125, 0)（ctor 锚链六站全量入单源：渲染1/渲染2/icon0/icon k>0/成本渲染[k]/子对象）；emission::tip_quads 内化 cost_rect[k]=rect_from_point(3, anchor_point_px(5, COST_ANCHOR_X·s, 0, icon_rect[k]), 0, costs[k].height·s)（宽 0=ctor costs[].width=0 承载、格高=RenderCell.height 显式输入字段既有惯例）；TipQuadEnv::cost_rects/EmissionInputs::cost_rects 显式输入退役（R140「成本渲染矩形＝显式输入」结构化缺口就此闭合）、缺口 token cost_render_ctor_anchor_chain_untranscribed 退役（对齐未钉缺口沿守）。
- ③E4 站正文＝新 game_hud::resources::fps_mem：FPS 站 FUN_6f3b0bc0（节流三段＝首调∨Δ>0x2710 空串+记 tick／Δ≥0xfa 正文+记 tick／Δ<0xfa 零写零格式化不记 tick；FUN_6f0e3510(7) 计数→f64 负值+2^32 修正〔f64 表 0x6f9517c0〕→f32→÷100.0f→" FPS: %-4.1f"〔Rust {:<4.1} 同形〕）＋mem 站 FUN_6f3b18e0（浮点 2.0f 节流〔Δ==2.0 落穿同形；节流不记时刻〕＋双 int 累加→+2^32→×2^-20→"mem (MB): %5.2f/%5.2f"〔{:>5.2} 同形〕→**写帧实参恒空串 0x6f950d90＝格式化缓冲死值，mem 正文恒不显示引擎原版怪癖照录**〔MemWrite.formatted_buffer=死值观察面/frame_text 恒 ""〕）；换算核位型钉=emu 7A/7E/7F/7H 四向量（123456→f32 0x449a51ec→升双 1234.56005859375／−5→42949672.0／0x61000→0.37890625·0x40800→0.251953125／−1000000→f64 LE 000000c017feaf40——python 对拍首跑失配=f64 除法伪影、引擎=divss f32 除，Rust f32 链复跑全中）；HudSessionLink 持有 FpsStation/MemStation（跨帧态=[0x6fbe6e4c]/[0x6fbe6588] 模型承载、两站互不共享状态）；EmissionInputs.fps_text/mem_text 显式输入退役换 fps_source/mem_source 运行期源显式输入（FUN_6f154d30/6f0e3510(7)/6f154da0/6f819184 四体未转录=沿留）。
- ④bg 描述体＝TooltipBg（ctor 缺省面=双 sstr 槽 intern〔ToolTipBorder/ToolTipBackground〕＋+0x38 缺省 0.025=0x3ccccccd＋余清零；install_call_site_overrides=基 ctor FUN_6f384770 调用侧覆写终值 +0x2c=0xff/+0x30=1/+0x38=0.01 终值/+0x40..4c=0.0019×4 位型 0x3af9096c——EV3「+0x38=0.01」=覆写后终值两值并存如实）＋TipFrame.bg 实例数据面（construct 装终值形；bg_present=[tip+0xcc] 读面维持）＋emission 背景臂九宫发射（中块=四角内缩矩形 ToolTipBackground＋8 边片 EdgeFile 8 等分条 ToolTipBorder，序=直发轨位门序 BR→TR→BL→TL→B→T→R→L——E-0223④ 已验收入口 backdrop_border_pieces 组装、UV/uv_corners 透传；帧树走查序=E-0216/E-0223 域沿留）；缺口 token tooltip_border_nine_slice_e0223 退役。
- 测试＝battle_hud_e0333f **12/12**（原 5＋新 7：EV5 双摘要 LF sha256 身份钉 aaecf7d7…5500/f27590c2…3ea3＋K11+E6 会话链＋E4 换算核位型＋FPS 节流三段＋mem 怪癖＋E4 会话接线＋bg 实例面——预期值全机械解析自两 EV5 摘要不手抄）＋battle_hud_e0333e **15/15**（K11 断言新增；T7 九宫断言改写/T8 内化链改写/T9 缺席记录改写）＋同域回归 13 套件 115 测 0 红（battle_hud_e0333 28/e0333b 12/e0333b_pins 0/e0333c 16〔bg:None 字面量机械补列〕/e0333d 18/game_hud_session_e0255 6/mousehit_e0244 4/frameui_e0216 6/frameui_slotquad_e0222 2/frameui_texture_e0223 9/game_hud_e0209 8/game_hud_render_e0209 2/game_hud_world_e0209 3）＋render_frame3d 11＋lib game_hud:: 19/19＝全绿；cargo check -p war3 --all-targets EXIT=0（触及件零新警告）；rustfmt 八触及件全过（CRLF 四件恢复保持/LF 四件保持）；LNK1104 --no-run 八轮收敛（他窗共享 target 并发＝逐轮失败名单浮动，本窗套件直跑零阻）。
- 号位史＝开工（HEAD=0ad73cbe，台账末节 R150）备认领 R151；班中 R151（UANIM-W5 ab47abdc）/R152（JGAP-Q6-W 92a6e3e5）/R153（FXENV-EV6 1130636d）/R154（TIMER-W2 e094d30d）/R155（Q8B-EV2 4b3aae5c）五窗相继先落保号，本窗五轮让号实取 R156（构造前重读 HEAD=4b3aae5c 末节=155 核定；本窗认领未落任何提交，让号干净）。
- 有意口径（不猜面）＝成本格高/测宽/字号运行期真值显式输入；mem 时刻槽初值=构造清零面承载（BSS 未钉）；printf 对齐同形承载、0x40 缓冲界模型不裁剪（界外截断面沿留）；内缩四槽语义序未钉=四值相等无观察差；子对象站=ctor 锚面承载无 (e) quad 出口；FUN_6f3b0c80 布防旗体=§F 在档不在模型（运行期触发面沿留）。
- 沿留＝成本格高/测宽/字号运行期真值／FPS·mem 运行期源四体／帧树走查序（槽 9 walk）／mem 时刻槽 BSS 初值／R142 四域收口（字形/纹理/鼠标/宿主矩形屏上锚）／增补（HUD-EV5）未决①–⑧维持；他窗在途件（daynight/tick_exec state/presentation/e0335 等）零触碰零卷入；全量未跑（多窗口令 2026-12-05）。


## R157（2026-12-07 JGAP-Q7-W 纯消费写码窗：E-0278 面③未决②定谳消费＝GetTournamentScore 真臂落码＋boolexpr 拒面发生器第四棒换棒＋audit 翻面；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针）

- 真臂＝presentation.rs `GetTournamentScore`（(Hplayer;)I，0x6f1e5b40）：player 解析门
  （null/域外→0＝GetPlayerStructureCount 先例形）→owner==slot∧非 removed 行走查
  （walker FUN_6f661060＝SEH 通用对象枚举查询〔e0250 沿留⑳〕，走查序引擎未钉〔和可
  交换〕＝产品 BTreeMap 句柄序）→visitor 逐员（raw e0278e 伪码全文转录）：
  `[unit+0x5c]&0x40000000` 跳过门括全累加体→贡献=`FUN_6f66a020()`+`FUN_6f671380()`+
  `max(0,[[unit+0x1f0]+0x8c])`——双 stat 两体查库未入档＝依赖接口显式输入域
  `tournament_unit_stats`（state.rs `tournament_unit_stat_register` 注入，缺行=0，语义
  不猜）；英雄段门（race ∈'A'..'Z'∧[+0x1f0]≠0）产品承载=rec.hero.is_some()（
  is_hero_unit_id 同谓词合流，引擎两门独立第三态面不构形＝注记）＋HeroState.xp
  （E-0308 'AHer' FindAbility 快表锚复用零重证）；SetHeroXP 桥通道复用作 xp 注入。
- 连带翻面＝battle_boolexpr_e0211 三件（walkform/domain/nested）拒面发生器第四棒
  `GetTournamentScore(null)`→`GetTriggerUnit()`（零参、fire 事件源槽缺席＝E-0263 §5
  结构化拒——三调用站均无 fire 窗恒拒；「深体未逐型」耐久候选〔R138 教训口径〕；
  ctx_event_source 写站普查＝events.rs 事件窗＋state.rs 显式注入，timer fire 零触碰），
  「首跳 Err、后继两跳 Ok」覆盖不变；melee_e0278 `structured_rejections_carry_evidence`
  随最后一名锚退役摘除（头注登记退役史全六名：UnitAddItemById/CachePlayerHeroData/
  StartMeleeAI/RecycleGuardPosition/SetBlightLoc/GetTournamentScore）。
- 验证＝隔离树（git archive HEAD=e094d30d＋本窗八件、独立 target、testdata Junction）
  cargo check -p war3 --all-targets EXIT=0（触及件零警告）＋触及六套件 132 测 0 红
  EXIT=0（boolexpr 80＋tournament_score 新套件 3＋tick_exec 23＋native_audit 15＋
  melee_e0278 10＋closure_audit 1）＋audit 翻面 ArmedOk 1186→1187/ArmedReject 105→104
  （--nocapture 实读）＋rustfmt 八触及件幂等、行尾原生保持（CRLF 六/LF 两）；主目录
  班中被他窗在途件 battle_fx_env_e0313d（format string :1254）挡 --all-targets＝零触碰
  不代修（R142/R152 先例）。全量未跑（多窗口令 2026-12-05）。
- 账目＝docs/evidence/e0278.md 消费注记三＋EVIDENCE E-0278 行 token＋TRACKS TR-BATTLE
  R157 概要（行头插式）＋本节（三共享文档 BLOBFILE 自 HEAD=2cc46520 字节构造、锚唯一
  预验、TRACKS 历史 CR 字节字节级保留）＋任务记录
  .zcode/plans/battle-jgap-q7-tournament-20261207.md（工作树直列）。
- 号位史＝开工（HEAD=e094d30d 末节 R154）拟认 R155；班中 R155（Q8B-EV2）/R156
  （HUD-W6 2cc46520）两窗相继先落保号，本窗两轮让号实取 R157（追加前重读 HEAD
  末节=156 核定；撞面检查＝本窗八代码文件 e094d30d..2cc46520 零他窗触碰）。
- 沿留＝FUN_6f66a020/FUN_6f671380 两体（取证窗候选面，语义候选 HP/双 stat 不落码）/
  walker FUN_6f661060 跳表各臂＋成员谓词全形（死亡/隐藏过滤＝e0250 沿留⑳延伸）/负
  英雄分钳位（负 xp 经 JASS 桥不可达＝按可达态验收）/race 门与 [+0x1f0] 门独立性
  第三态面/GetTriggerUnit 发生器缺席面（引擎 ctx 缺席读数＝E-0263 §5 沿留）。

## R158（2026-12-07 FXENV-U13-W 纯消费写码窗：E-0313 增补（FXENV-EV6，R153）消费接口三件落码＝ec20 merge-write 契约＋6f0956b0 装载链施加体全形＋标旗协议写侧模型面＋55 站权威表/四勘误照录；纯消费零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID）

- ①merge-write＝daynight.rs `DayNightState::merge_write_host_slot(index, vec, flags)`＝FUN_6f18ec20 全式：读半边＝FUN_6f18ea90(edx 直通)＝read_host_slot 全式（武装 bit2→分派刷新再取值；resolve raw 体级锚＝local 12B 预置清零→ea90 全写 12B＝产品 Some 全 12B 等价）→合并＝MERGE_FLAG_KEEP_X/Y/Z＝0x1/0x2/0x4（置位=保留现值、位清=取实参分量；伪码三分支序 4→2→1＝逐分量无交互）→写半边＝FUN_6f18e850(3,&vec)（"3"=死栈参同 ea90 习语）＝写侧依赖接口（体未逐＝12B 快照写回承载；e850 自身门/宽/链缓存未取证登记）；缺链/缺槽 None 零效果（沿 U-5）；对勘注记照录＝Ghidra 渲染「第二参」＝栈参 flags 非 edx（0x6f368d60 站伪码第二参 0 vs 字节钉 mov edx,1；站 0x6f18ec45＝体内 ea90 直调站＝edx 直通结构证）。
- ②施加体＝ModelSettingsRecord 八字段（rec+0 旗字节〔b3 raw 伪码旗域在 rec+0 字节新钉〕／rec+4 槽7 vec／rec+0x10 旋转度数／rec+0x14 槽8 vec／rec+0x20·+0x24 双标量／rec+0x28 刻度／rec+0x2c 形态判别）＋`apply_model_settings(rec, entry_index)`＝b3 raw 伪码臂序全形：rec 缺早退→fae0 acquire 不承载→&4 ed50 刻度→&1 merge_write(7, slot7_vec, 0)（站 0x6f095705）→&2 度→弧度 (deg×3.1415927)/180.0（x87 双舍入 vs SSE f32 链未取证＝f32 链显式口径）→[rec+0x2c]==1 merge_write(8, slot8_vec, 0)（站 0x6f095755）else ed50 双标量（序＝先 +0x24 后 +0x20）→尾标旗 mark=1→a2570/f1a0 release 不承载；ModelSettingsApplyReport 审计面；ed50/eba0＝标量依赖接口只记值不造行为、fae0/a2570/f1a0＝引用计数对不承载；FUN_6f094e00 同形（控件施加体槽 4/5 形＋eba0 色）只注记不建模（臂域归控件窗）。
- ②标旗协议＝LightSlotRecord 增 entry_flag_0c（[entry+0xc]）/entry_mask_10（[entry+0x10]）＋mark_entry_flags(mark)＝习语字节形（v=mask|mark→flag_0c|=v 低 8 位、gate|=v 第 2 字节；+0xe/+0xf 读核门域外未承载）＝写侧标旗↔read_host_slot [entry+0xd]&4 读门「装载/设置施加→标旗→下次槽读触发刷新回调」产品闭环（mask=0x400 显式输入演示；引擎 mask 运行期真值未取证）；mark 钉＝施加体 1／0x6f2baa70 同习语 5（在库 huddyn-f-round4 raw）／b1 raw FUN_6f094dd0 助手＝param_1 参数化本体；[entry+0x10] 双读法冲突登记（EV4 C=cbfn vs EV6 D.2=掩码＝表基身份沿留——产品分立承载互不合并互不回写）。
- ③注记＝SLOT_READ_DIRECT_DISTRIBUTION [(7,11),(8,10)]＋MERGE_WRITE_WRAPPER_SLOT_DISTRIBUTION [(0,5),(1,16),(4,5),(5,1),(7,3),(8,3)]（合并 {0:5,1:16,4:5,5:1,7:14,8:13}）＋EV5_HEURISTIC_EDX_ERRATA [("0x6f2bada7",4),("0x6f3934f4",1),("0x6f2d849b",1),("0x6f394093",4)]＋槽语义 doc 注记（0=全屏 quad 位/1=Ping 标记位/4·5=控件位/7·8=精灵绘制锚点读；「kind 0/1＝唯一已知派发通道」收窄为槽族 {0,1,4,5,7,8} 全谱照录）——只注记不建模无臂域。
- 测试＝battle_fx_env_e0313d 扩 12/12（新四测：ev6_c_merge_write_core_flags〔五 flags 位型矩阵＋KEEP 保留源=现值锁定＋武装读分派联动〔cb A 提交后合并＝L.A1 位型保留〕＋缺链 None 零写〕／ev6_c_applier_full_form〔全臂序·分派轨迹 [7,8]=臂序审计＋form 判别两支＋双标量序 (+0x24,+0x20)＋rec=None 早退零效果＋entry 缺 None 臂效果已发生〕／ev6_c_flag_mark_protocol_loop〔字节语义＋OR 幂等＋mask=0x400 闭环〔标旗→下次读分派 1 次门清〕＋mark=1 低字节 bit0 恒置＋mask 高半不落门〕／ev6_c_station_table_and_errata_notes〔EV6 摘要 §4/§6 锚行复读＋分布/勘误/合并分布常量机械断言〕）——首跑 3 红＝测试侧期望笔误（KEEP 保留源序/⑤ 表误含槽 5 记录/mark=1 bit0 恒置漏算）当轮修；同域回归四套件 0 红（e0313 8/e0313b 8/e0313c 6/world_entry_fxhost 7）；fmt 后复跑零漂移；cargo check -p war3 --all-targets EXIT=0 触及件零新警告；rustfmt 两触及件（纯 LF 保持）。
- 验证环境＝主目录共享 target 定向套件直跑（LNK1104 --no-run 六轮不收敛＝失败名单浮动 3/6/4/4/5/3 全非本窗套件＝共享盘面竞争非本窗归因；定向直跑零阻）。
- 消费期新登未决（归取证归属窗）＝①FUN_6f18e850 体未逐（写侧依赖接口：门/宽/链缓存）②ed50/eba0 体未逐③ec20 站隐藏接收者 ecx（施加体表基归属未证＝产品宿主槽表显式承载）④[entry+0x10] 双读法裁决⑤EV6 §C 节内张力（0x6f2bada7∈FUN_6f2baa70 勘误→4 vs §C 槽 0 行例证站＝{−1,0.8,−1} 形写站——勘误候选候选归归属窗复核）⑥旋转臂精度形⑦标旗高半 +0xe/+0xf⑧EV6 §D/§G 原单沿留（根 CGameUI 槽 9 派发站/宿主表基址分立/flags≠0 部分写站 6 站/18 站容器命名）。
- 账目＝docs/evidence/e0313.md 消费注记七（直列追加，纯 LF）＋EVIDENCE E-0313 行开发 token＋TRACKS TR-BATTLE R158 段＋台账 R158 节（三共享文档 BLOBFILE；首笔自 HEAD=2cc46520 字节构造＝陈旧基盲区，恢复提交以 HEAD=f8a70517 为基重建）＋任务记录 .zcode/plans/battle-fxenv-u13w-20261207.md（工作树直列）。
- 号位史＝开工（HEAD=e094d30d 末节 R154）备认领 R155，班中 R155（Q8B-EV2 4b3aae5c）/R156（HUD-W6 2cc46520）两窗先落保号后改认 R157（重读 HEAD=2cc46520 末节=156 核定）；**提交序裁定改 R158**：JGAP-Q7-W b1c497e9 已先落 R157 保号（本窗提交 3760c061 基=b1c497e9、blob 基=2cc46520 陈旧＝误删其节——「blob 竞速盲区」坑先例）；UANIM-EV5 470295b5/f8a70517 后到让号 R159（其自修复误将本窗节标 R157——三方同号由本恢复提交按提交序一次归位：157=JGAP-Q7-W／158=本窗／159=UANIM-EV5，各节正文除号位 token 外字节保真）。全量未跑（多窗口令 2026-12-05）。
- 全量未跑（多窗口令 2026-12-05）。
## R159（2026-12-07 UANIM-EV5 对局线动画域纯取证窗：e0336 增补（UANIM-EV4）沿留＋消费注记三新登记六面一次铺满清账＝①容器无 vt 证否＋②FUN_6f655820 真身＋③三入口静态终态＋④CreateUnit 创建核直连闭合＋⑤0xd019f 十站逐体＋⑥FUN_6f3613d0 链全形；零桥探针双跑同哈希、零 REA job、零 War3.exe 启动/attach、零运行期探针、零 crates/ 触碰、零新 E-ID）

- 证据面（查库先行，命中即引）：e0336.md 增补（UANIM-EV4）六面沿留＋消费注记三（UANIM-W5·R151）新登记观察＋e0336d 摘要（ed57273a…）＋e0333 增补五（'lga+' 写核）与 EV5（packed 假入口坑先例）＋e0247 增补三/四与 0xd019f 键族（FUN_6f5cb650/FUN_6f6b3550/FUN_6f6bbf80·6f6bc120·6f6bc250/FUN_6f6bb960·6f6bb9b0）＋e0332 S8（FUN_6f6b3550 槽 +0xa8）＋e0251（FUN_6f1d03d0 门原语）＋e0328 native 表（ChooseRandomNPBuilding ()I）＋e0262（[CGameUI+0x3bc]=CWorldFrameWar3）＋e0247/e0333/e0257（CUnit vt 0x6fa4a704 三档互证）。班前核 War3.exe `487622df…`／Game.dll `e04d1716…` 一致。
- ①定谳（容器无 vt＝假设证否）：访问器族 19 体全节 dword（.text/.rdata/.data/_RDATA 含非对齐）恰 0＋.text imm32 恰 0；`mov [reg+0x164],imm32`（C7 disp8/disp32）与 `mov [reg+0x164],r32`（89 形）全 .text 恰 0 站＝**容器（[unit+0x164]）无任何静态 vtable 安装**；访问器带 0x6f03ec00..ee60 CC 打包逐体分隔，FUN_6f03ecf0/ed10/ed40/ee00 均 CC 锚定独立体——EV4「四体三通道零引用＝容器 vtable 成员形」**证否**：ed40＝8 方（包装族）、ee00＝FUN_6f66c930@6f66ca69 一方、**ecf0（读方A）/ed10（读写方B）＝静态不可达死码候选**（运行期计算寻址无静态证据不下结论）；容器 init＝FUN_6f03ec80（20B：FUN_6f037350→FUN_6f11d1f0(rec,1)→[rec+0xa8]→FUN_6f114f50；arg≠0⇒[rec+0x88]|=0x800000）。
- ②定谳（FUN_6f655820＝ChooseRandomNPBuilding 实现核）：真体 [0x6f655820,0x6f65592a)（0x10A B，func_end 截断续体 0x6f655903..929）＝全局集合 [0x6fbec47c] 遍历（步长 [0x6fbec474]）→类别门 [u+0x1c0]==7＋旗门 +0x28c≠0∧+0x294==0∧+0x290==0∧+0x298≠0→选择子 bl＝FUN_6f76e610()（call FUN_6f771060;mov al,[eax+0x1d0];ret）→bl≠0：FUN_6f050d00(&[u+0x29c])→FUN_6f8190f4(0x2a 哨)→FUN_6f8190f4(bl 成员)→命中 [u+0x14]（句柄 id）入局表（FUN_6f0e59a0）→FUN_6f675f30(0x22) 计数→随机抽 [表+rand*4]→FUN_6f1205ce(表,0x6fb7b868,-2,0) 释放→**eax=句柄 id 返回**（()I 闭合）；进入面＝E9 恰 1（native 臂 0x6f1db100 `e8/8a c8/e9` 字节钉）＋E8/dword 零——**语义链存疑销案**。勘正＝swim 清站 0x6f655db0∉真体（「体内 0x590」＝0x6f655820+0x590 偏移巧合）；0x6f655da0（and [ecx+0x20],0xffffff7f）/0x6f655db0（bit5 清）/0x6f655dc0（bit1 清）＝三枚 CC 锚定 8B thunk 零调用方（运行期/计算寻址进入）；邻域＝Creep 臂 FUN_6f1db0a0→FUN_6f655520(player,dl)、Item 臂 FUN_6f1db0c0→FUN_6f639b20(7,1,0,0)（三 AI-helper 主带真核；AI 带三同名注册全=0x6f70a0c0 空桩互证）。
- ③定谳（三入口静态终态）：FUN_6f67a860/a874/a880＋位1 族 FUN_6f67a890（体窗：cmp [ebp+8],0; je; or [ecx+0x280],2; ret 4）E8 验证/E9/全节 dword 恰 0＝**无表可归**；CC 图＝a860 锚定、a874 紧随 ret 4（多入口同单元）、a880 单 CC、a890 独立锚定——静态不可达（运行期间接面维持；W5 落码形零变化）。
- ④定谳（CreateUnit 创建核直连闭合）：**func_end 截断伪影**＝FUN_6f1deef0 func_end=0x6f1def0d 恰为 `jne 0x6f1def0d` 目标（非 call-target 非 CC 锚）→真体续段 0x6f1def0d..4f：**站 0x6f1def2e `e8 ed 1f 45 00` E8 直调 FUN_6f630f20**（字节钉）→0x6f630f36→FUN_6f65a140；臂内 FUN_6f1fba70＝计时包装（[0x6fbe43f8] 钩门＋FUN_6f154d30＝IAT jmp thunk [0x6f94e1d8]）＝「薄壳链」成员勘正；FUN_6f630f20 全体 0x3C＝push −1/1/**0x502**→FUN_6f65a140→非零 vt+0x8c(4,0,0) stand→ret 0xc——**0x502＝共享 kind（E-0264「造尸包装」读法勘正）、R141「7 层不见创建核」证否撤销**（e0336c「CreateUnit→FUN_6f630f20」链恢复）；变体漏斗全闭＝0x6f1def50（AtLoc：FUN_6f1d0010→臂）/0x6f1defa0/6f1defd0（ByName：FUN_6f0516f0+FUN_6f1c2870→尾跳）；全链＝门 FUN_6f1d03d0（E-0251）→软浮点 FUN_6f0527e0→[player+0x30] 槽字节→创建→FUN_6f1c3200([0x6fbe4238])→FUN_6f2651d0 句柄。
- ⑤定谳（0xd019f 十站逐体）：订阅六＝FUN_6f5cb480（0xd019f→bucket [esi+0xb4]，handler 0x6fb5939c；续订阅 0xd019c→[esi+0xc8]；CC 锚区 [6f5cb480,6f5cb650) 无 CC）/FUN_6f5cb751（[edi+0x2c]）/FUN_6f67ad90（[esi+0x98]，EV4 在档）/FUN_6f6b3550（[esi+0x64]，CBulletBase 互证）/FUN_6f6bb450（CC run 6f6bb443+13，FUN_6f03aeb0 桶注册原语，bucket [edi+0x24]，tag 0x6fbb81d4）/FUN_6f6bbf80（[esi+0x2c]，EV4 伪锚 6f6bbf8e 勘正）＋接收端 cmp 二＝FUN_6f6bb960（CEffectImage 族 slot3 内 sub cmp→vt+0x9c）/FUN_6f6bb9b0（cmp→vt+0x78）＋FUN_6f6bc120 真体续段（func_end=0x6f6bc18a 截断——流 0x6f6bc17b jne 跨首 ret 续行）/FUN_6f6bc250——**真投递方收窄＝FUN_6f65c480（slot3 stub 0x6f672f83）＋Cargo 族恰 2 E8（FUN_6f57dac0/FUN_6f5b6ac0，EV4 复验）**；'lga+' 记录守卫形新钉＝FUN_6f037350 解析→`cmp [eax+0xc],0x2b61676c; cmove`→[ecx+0x20]==0 门（FUN_6f5cb480/FUN_6f6bc120 共用）。
- ⑥定谳（FUN_6f3613d0 链全形）：CUnit vt（0x6fa4a704 三档互证）**+0xb8＝FUN_6f668da0 `lea eax,[ecx+0x164];ret`（平 ret）＝容器 getter**；**FUN_6f66c930 尾＝`mov esp,ebp;pop ebp;ret` 平 ret（0x6f66db17，caller 不清栈）**→站实参绑定 [esp+4..+0x10] 现场；链＝FUN_6f3584e0（唯一 E8 方；上游恰 2 站 0x6f6a3abe/0x6f6a5b4f）→FUN_6f34f3a0(0,0) 门→**ecx=[obj+0x3bc]**（e0262：CWorldFrameWar3 域）→FUN_6f3613d0(ecx=frame 域,arg=单位)：vt+0xb8 容器→FUN_6f03b720→FUN_6f03d790（'lga+' 记录→FUN_6f10d790/FUN_6f03ebf0→3-float 读出，×32 习语同族）→站 0x6f36140f `call [eax+0x1ac]` 实参字节级＝[esp]=入站 edi（记录槽）、[esp+4]=单位（**块=本体自收割** [unit+0x6c/0x184/0x188]→[unit+0x1fc/0x2f8/0x2fc] 与创建路块同布局）、[esp+8/0xc]=buf[0/4]——**「读档重建形 arg=0xfff」勘正＝0xfff 写 [ebp+8] 入站槽复用局部、站后 0x6f361463 读回 `and 0xfff; or word [esi+0x2c],ax` 订单掩码并入（不进 re-init 实参）**；域语义勘正候选＝帧侧 re-init/重显路（尾 FUN_6f36f950 重显＋上游站窗释放形）；返 0 支＝FUN_6f1bffc0([edi+0x178],…)＋FUN_6f635fa0。
- 取证件：零桥探针 `evidence/parsers/probe_e0336e_uanim_ev5_static.py`（14/14，sha256 `a6f315c9…6821b`）→摘要 `evidence/summaries/e0336e-uanim-ev5-static.txt`（46,725 B，sha256 `712248fa…63b2d`，双跑同哈希＋`--check` 逐字节一致三跑）；账目＝`docs/evidence/e0336.md` 增补（UANIM-EV5）节（工作树直列追加，CRLF 保持，+64 行）＋EVIDENCE E-0336 行增补 token（BLOBFILE 自基 3760c061 字节构造、锚唯一预验；首提交 470295b5 基陈旧顶他窗段＝本修复提交重建）＋TRACKS TR-BATTLE 概要行 R158 段（BLOBFILE 同法，行头插式 newest-first 沿守）＋本节（BLOBFILE 同法，台账纯 LF）＋任务记录 `.zcode/plans/battle-uanim-ev5-20261207.md`（工作树直列）。
- 号位史＝开工（HEAD=1130636d 末节 R153）初认 R154，班中 R154（TIMER-W2 e094d30d）/R155（Q8B-EV2 4b3aae5c）/R156（HUD-W6 2cc46520）三窗相继先落保号，本窗四轮让号实取 **R159**（修复复提交＝首提交 470295b5 blob 基陈旧〔2cc46520〕顶 FXENV-U13-W R157 段、本提交以 3760c061 基重建共稿并改号 R158）（追加前重读基 3760c061 末节=157 核定；认领未落任何提交，让号干净）；他窗在途件（blight-ev2/fxenv-u13w/jgap-q7-tournament 的 crates/tests/e0335 件）零触碰零卷入。
- 沿留＝FUN_6f03ecf0/ed10 运行期进入面（若存在＝计算寻址）＋三 thunk（0x6f655da0/db0/dc0）与 FUN_6f67a860 三入口/位1 族运行期调用方＋FUN_6f34f3a0 单例身份＋FUN_6f3613d0 链入站 edi 链源＋FUN_6f5cb480/6f6bb450/6f5cb751 体域归属＋buf 第 3 float（[ebp-0x14]）消费方＋FUN_6f65a140 内 0x502/1/−1 常量落位（EV4 面⑥沿留面）。消费接口＝ecf0/ed10 死码候选处置归消费窗裁定／FUN_6f630f20 中间层（vt+0x8c(4,0,0) stand）可补产品创建臂／FUN_6f66c930 平 ret＋块自收割形＝恢复/重显路真形（restore 面若接 re-init 按本形）／3-float 读出链＝e0336 ③ 读出域容器侧对拍核。

## R160（2026-12-07 BLIGHT-EV2 对局线纯取证窗：E-0278 增补（BLIGHT-EV2）＝消费注记二沿留八件定谳＝①tile 核 FUN_6f473180 全形三分支＋②行填两 callee u16 OR/AND-0x8000＋③0x6f1ce680 原点/逆缩放＋④CEffectBlight 七字段序列化环写读全同序＋⑤0x6fbb81e0 值定谳＋0x4fb0000 可破坏物访客链＋⑥U3 视觉/建造联动双面＋jgap §Q5 归属勘误双通道归档；零桥探针双跑同哈希＋桥 resolve 一件、零 REA 新 job、零 War3.exe 启动/attach、零运行期探针、零 crates/ 触碰、零新 E-ID）
- ①tile 核 FUN_6f473180 全形＝体 [0x6f473180,0x6f473a0f) 672 条 ret 0x10＝前段软乘组常量（3.0f[0x6fbb81e0]×128.0f=384.0f 原点偏移）＋半径恒 +64 对齐（align_blight_radius 同式幂等复算）＋中心 ±64/128 对齐→0x6f1ce680 格心 (cx,cy)→esi=int(aligned_radius/128) 三分支：esi≤1 单站 2×2（0x6f473983 x:[cx−1,cx]×y:[cy−1,cy]）／esi==2 五站十字环带（0x6f473355 x:[cx−3,cx+2]×y:[cy−1,cy]；0x6f47336e x:[cx−2,cx+1]×y:[cy−2,cy−2]；0x6f473382 x:[cx−2,cx+1]×y:[cy+1,cy+1]；0x6f47339e x:[cx−1,cx]×y:[cy−3,cy−3]；0x6f4733b3 x:[cx−1,cx]×y:[cy+2,cy+2]）／esi≥3 FUN_6f231ea0 行窗表（8B/行 {x0off,x1off}，0x6f1205ce(0x6fb8302c tag) 释放）逐行双行填（x0=[表+ebx]+cx cmovs→0、x1=[表+ebx+4]+cx cmovge→[this+0x60]，FUN_6f2332d0(edi−1,…)＋FUN_6f2332d0(edi,…) 站 0x6f473699/6a7）——flag==0 支镜像 FUN_6f2334f0＋0x6f0304f0 push 0 位清除；三支同步寻路位写 0x6f0304f0(dl=0x20)（esi==2 五站／esi≥3 逐行世界矩形 cell×128±384 软浮点重建）；第 7 站 0x6f473a5a∉体∈FUN_6f473a10（[0x6f473a10,0x6f473a67) 两点→0x6f1ce680×2→0x6f473a70 辅助体，桥 resolve 同判）＝jgap §Q5 粗区间归并勘误＋三通道（E8/dword/E9）零引用死码候选登记。
- ②行填对＝格网 u16 cell：FUN_6f2332d0（61 条 ret 0x10）row_ptr=[this+0x34]+(row<<[this+0x68])×2（[+0x34]=缓冲基/[+0x68]=log2(W)）、x0 负 cmovs→0/x1 钳 [this+0x60]−1、逐 cell `or u16 [ptr], value`（value<<16|value 奇偶双字合并写）；FUN_6f2334f0（54 条）同构逐 cell `and u16 [ptr], 0x8000`＝保留 bit15 清玩家位——E8 调用者各恰 3 站全在 blight 写路径（tile 核双行填对×2＋0x6f473a70 行循环）＝雾格 per-cell 值语义定谳。
- ③0x6f1ce680（61 条 ret 0x10）＝cx=int((x−[this+0x48])×[this+0x70])、cy=int((y−[this+0x44])×[this+0x74])（soft_sub/soft_mul/f→i 三核）＋无分支钳 [0,W−1]×[0,H−1]；格网几何=[+0x34] 缓冲基/+0x44/+0x48 原点/+0x60 W/+0x68 log2(W)/+0x6c H/+0x70/+0x74 逆缩放；E8 调用者 28 站（雾带/blight 三核 0x6f47249c·4b3·735·74c/地形带 0x6f39aa92·aade/natives 0x6f1f4e1b 等）＝共享格网坐标变换原语。
- ④域对象勘正＝CEffectBlight（blight 视觉效果对象，非地形格网）：COL 0x6f9adca4→TD '.?AVCEffectBlight@@' RTTI 锚→vt 实基 0x6f9adca8（jgap §Q5「vt 基 0x6f9adca0＋0x50=槽20」基址偏 8 勘误——写体实挂 vt+0x48；0x6f9adca0=前类 InstanceGenerator<CEffectBlight>（COL 0x6fa906c8）尾槽 0x6f472a90）；ctor FUN_6f471e70 全体＝[+0x24]=CAgent 基 vt 0x6f95254c／+0x3c/+0x44/+0x4c=FloatMini 三子对象（vt 0x6f96fd80 TIMER-W2 互证，初值 0.0f）／+0x40/48/50=f32 三元／+0x54 步数／+0x58 u16 玩家掩码／+0x38 add 旗／+0x5c 区域域；序列化环＝写体 FUN_6f473110（vt+0x48）dword(+0x20)→dword(+0x38)→f32(+0x40/+0x48/+0x50)→dword(+0x54/+0x58)（FUN_6f04e1d0/FUN_6f0527d0），读对偶 FUN_6f472f40（vt+0x4c）序全同（FUN_6f04d4f0×4＋FUN_6f0527b0×3 经 FloatMini vt[0] setter 写入）＝枚举序定谳；ref 走查 FUN_6f472a20（vt+0x44）序 {+0x20,+0x38,+0x3c,+0x44,+0x4c,+0x54,+0x58}（FUN_6f039810/6f03ac00 走查原语 tag 0x6f9527xx/0x6f95294x，FUN_6f1a7bf0 注册核）＝捕获源序——SAVEGAME_PENDING 产品行收口；带内七字段写方普查（37 入口）＝直接写仅 inc [esi+0x54]（FUN_6f472930），余写面=ctor/LOAD 体（在档）。
- ⑤0x6fbb81e0=(float)3 定谳＝CRT BSS 无文件镜像（.data raw 止 0x6fbb8000 负观察）＋初始化器站面（mov edx,0x80/0x40; mov ecx,&槽; jmp int_to_f32 0x6f053b90——0x6fbede70=128.0f/0x6fbede74=64.0f 同判，e0328 item5 先验对合）＋.text 引用 43 站（tile 核站 0x6f4731cf=3.0f×128.0f=384.0f 原点偏移面）；0x4fb0000=可破坏物分类掩码（E-0309 互证）全 .text 恰 4 站＝EnumDestructablesInRect 0x6f1e0140（站 0x6f1e01d9，FUN_6f02f3f0 矩形枚举）＋blight 三核（0x6f47229c/247e/277c，FUN_6f02f3c0 半径查询——E-0269 域归属沿引）；访客链＝布防七推 (&r',0,0x4fb0000,0,0,0x6f472880,mask)＋mask≠0 门→回调 FUN_6f472880（62 条：类 tag vs FUN_6f6a4440()=0x2b773364 经 FUN_6f02fbf0 同判→retain→edx 旗门→FUN_6f6a63f0→释放 ret 1）→FUN_6f6a63f0（12 条：[obj+0x20]&0x100 门→vt+0x98 可破坏物致死槽＋or 0x100→FUN_6f6a6d60(obj,0)）＝blight 圈内可破坏物清除体级；JASS visitor 0x6f1df8d0 同 tag 门＋触发器分发（FUN_6f26b980 id 9/0xc）＝同枚举核双消费面。
- ⑥视觉面＝CEffectBlight 活效果对象全链：工厂 InstanceGenerator<CEffectBlight> 单例 [0x6fbe7988]（静态初始化站 0x6f00b336 `mov [0x6fbe7988],0x6f9adc98`＋COL 0x6f948650；生成器 ctor FUN_6f471e20 alloc 0x6c；create 槽 FUN_6f472c80＝FUN_6f04d150 池分配(0x6fb9276c tag)→FUN_6f471e70 ctor；零 E8＝通用效果注册表虚调派发（FXENV E-0313 域沿留））；四CC 'Xbli' 0x58626c69（vt+0x1c getter FUN_6f472d90＋FUN_6f472d60 同值双体＋chunk-save tag 写站 0x6f4730bd，在库引用恰 3 站）；周期泵＝vt+0x0c 消息门 [arg+8]==0xd01c1→FUN_6f473b10（26 条：FUN_6f043700(&[+0x24],0xd01c1,period…) 重布防，[+0x48]=period f32，min 门 [0x6fb69c44]）＋FUN_6f472930(1)；步进体 FUN_6f472930（65 条）＝arg≠0→inc [+0x54]→r'=f32([+0x54])×[+0x50]→FUN_6f472160(&点(from [+0x5c]),&r',flag=[+0x38]≠0,mask=[+0x58] u16,0) 重驱写核＝blight 扩张动画机制；[+0x30]≠0 支清理检查（0x6fb59398 阈＋FUN_6f0434f0/6f3f7f90/6f02f230 tag 0x6f472ab0）；移除重驱走查＝FUN_6f472bf0（56 条 walk 回调：[+0x38]≠0∧[+0x20]&1 门→FUN_6f03e260 区域命中→FUN_6f472930(0) 重驱＝移除后重叠效果各自重刷）＋FUN_6f472bd0（10 条：[+0x20]&0x200 门→FUN_6f405ed0）；R152「FUN_6f472d60 flag 槽置 1」勘误坐实＝体 `mov eax,0x58626c69; ret` fourCC getter（2 条）。
- ⑥′建造面＝寻路层 bit 0x20 读写闭环：写原语 FUN_6f0304f0（dl=0x20；E-0327 C8.1 在库沿引）；读原语 FUN_6f030e80（17 条：位参 (bit<<24|bit) 打包→FUN_6f030d70 查询核）＝IsPointBlighted 0x6f1e8250 "(RR)B" 薄包装体（9 条；native 表在库对合）；FUN_6f030e80 E8 调用者 16 站中 0x20 位读者恰 4 站＝IsPointBlighted＋0x6f41cb16∈FUN_6f41cac0＋0x6f41da8e（0x6f41 建造域）＋0x6f6a39d4（0x6f6a 单位域）——建造检测消费站锁定（0x6f41 两站深体＝建筑窗消费接口沿留）。
- ⑥b 归属勘误双通道归档＝jgap §Q5「0x6f4724ca∈FUN_6f472160」失准坐实：FUN_6f472160 实止 0x6f472310 ret 0xc（int3 至 0x6f47231f）；0x6f4724ca∈FUN_6f472320 SetBlightPoint 核（[0x6f472320,0x6f47252b) 176 条末 ret 8）；0x6f472765∈FUN_6f472530 SetBlightRect 核（[0x6f472530,0x6f472871) 282 条末 ret 8）——桥 resolve_containing_procedure 权威（ev_cf8bfb34…/ev_a8c97817…）＋零桥 find_entry 同判。
- 取证件＝零桥探针 evidence/parsers/probe_e0278_blight_ev2_static.py（24/24 PASS）→摘要 evidence/summaries/blight-ev2-static.txt（213,613 B，sha256 65051d91478609ff4af309d5b938308cc7498e3d69bee14cdfd359ffedfb34fb）双跑同哈希 --check 一致＋桥 job evidence/jobs/job-e0278n-blight-ev2-contain.json（6 调用 42 ms 零 isError）→raw evidence/raw/out-20261207143025-e0278n-blight-ev2-contain-tl8i.json（sha256 096aa09b3661899fee37145f9d5495406933856684c0df1c7eeb1aed37a94ca7）；查库命中即引＝E-0269/E-0309/E-0327 C8.1·U3·A10/E-0328 U-M12·增补一 item5/TIMER-W2 FloatMini·CAgent 基互证/jgap-ev-static §Q5（零重复取证）；落码契约 C-B1..C-B7（tile 核三分支/行填对/0x6f1ce680/CEffectBlight＋七字段/0x4fb0000 访客链/周期泵步进/0x20 读写对＋IsPointBlighted＋0x6f41 站）交纯消费写码窗，全档 listing=blight-ev2-static.txt（S0/A/B+B2/C/D/E/F/G/N 节）。
- 号位史＝开工（HEAD=e094d30d 末节 R154）备认领 R155，班中 R155（Q8B-EV2 4b3aae5c）/R156（HUD-W6 2cc46520）/R157 三窗连落（UANIM-EV5 470295b5/FXENV-U13-W 3760c061/JGAP-Q7-W b1c497e9 三提交同号 R157＝台账竞速实录；UANIM blob 终态覆掉 Q7-W/FXENV 两窗共享文档行增量＝blob 竞速盲区再现，账面在各自提交不在盘面，本窗不代修），两轮让号改 R160（UANIM-EV5 修复 f8a70517 占 R158、JGAP-Q7-W 修复 fd80977b 占 R159——两班共享文档重放自修；本窗认领未落任何提交＝让号干净，构造前重读 HEAD 末节核定）。
- 沿留＝FUN_6f231ea0 行窗表生成式逐项／0x6f41 两建造消费站深体（FUN_6f41cac0/0x6f41da8e）／效果注册表派发站（FXENV E-0313 域）／FUN_6f473a10 死码候选裁决／esi≥3 支 ±384 世界重建逐项／格网 bit15 业务名／FUN_6f472930 [+0x40] 清理路径 0x6fb59398 阈语义／InstanceGenerator create 槽运行期派发。纯取证窗全量未跑（多窗口令 2026-12-05）。


## R161（2026-12-07 FHDRV-W 纯消费写码窗：E-0313 增补（FXENV-EV6，R153）§A 帧驱动消费接口落码＝走查容器 FUN_6f099210 建模（门序/槽 11/12/13 自派发序/子链槽 9 递归/首走 latch）＋drive.rs 帧宿主步重锚槽 11 自派发语境＋槽语义表注记接入；纯消费零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID）

- 证据面（查库先行，命中即引，零重复取证）：e0313.md 增补（FXENV-EV6，R153）§A/§C/§D＋摘要 `evidence/summaries/e0313f-fxenv-ev6-static.txt`（sha `b12cb157…0036`，184/184）＋在库 raw `evidence/raw/out-20261111025442-e94a-event-up1m.json` items[7]（FUN_6f099210 伪码 5,323 B＝走查体机械锚权威；EV6 §A 查库命中「e94a-event」即此件）＋增补（FXENV-EV5，R147）§A（vt 0x6f98dcd0 表首/槽 11/12/13 全表＋帧宿主可达性三通道负结论）＋§C（帧宿主门 FUN_6f0a2300＝[esi+0x108]；+0x390 站）＋增补（FXENV-EV4）E 节（槽 7/8 读序已落码面）＋E-0231 事实G。班前核 War3.exe `487622df…`／Game.dll `e04d1716…` 一致。
- ①走查容器建模（world_entry.rs 契约型＋world_entry/frame_walk.rs 走查体）：`walk_tree` 门序复读保形＝入口门体运行条件 `(&3)==0∨(&0x20)==0`（e94a 伪码行逐字；跳过＝反德摩根 `&3≠0∧&0x20≠0`）→主门 `&4∧&8`（门关全跳无半跑）→派发复门 `&3==0`（复读）→自派发序槽 11（站 0x6f099446＝`mov ecx,edi; ff 52 2c`，三实参 `(*param_1,param_1[1],param_1+6)`）→槽 12（0x6f099449/44d）→槽 13（0x6f099450/454）→块 dt 递减 `param_1[1]-=DAT_6fbb9e18`（自派发后、子链前，逐级级联）→子链 `for(i=[this+0x1c]; 0<i; i=[i+8])→[i+0xc] 子对象 vt 槽 9` 递归（站 0x6f09947a）→尾 latch `&0x20==0→|=0x20 持久＋槽 30 注册`。取值链 vt+0xb8/0xbc/0xc0＋两侧交换块＋剪裁推弹＝登记形状零状态（体未转录＝依赖接口）。journal=FrameWalkEvent 逐站投影。
- ②帧宿主步重锚（drive.rs）：cgameui_present（根实例在场）门内 `FrameWalkState::run(arm)`——槽 11 臂＝原 FXHOST-W/R136 体原样（[+0x238] 读→光照读序→环境推进→帧尾清零 0x6f368a51）；**清零随臂走**（EV5 §C「清零站只在主支内」＝派发不发生帧不清零；缺省投影下既有行为不变）。上游根实例槽 9 派发站＝EV6 §D.1 **沿留不造**；子控件槽 11/12/13＝类覆写未入档＝仅注册（臂只挂根 CGameUI）。
- 显式输入域与产品约定：根旗域缺省 0x2C（&4|&8|&0x20、&3==0）＝「使已证的每帧槽 11 派发发生」的产品约定投影（引擎旗域 &3/&4/&8 写方沿留，不作引擎值主张）；子链＝显式输入（产品无 UI 树＝空缺省）；DAT_6fbb9e18 与块 dt 种子＝显式输入缺省 0.0（写方沿留）。
- ③槽语义表注记接入（只注记无臂域）：走查派发槽族＝CGameUI vt 0x6f98dcd0（槽 9 基类走查体 157 vt 共享／槽 11 独占恰 1／槽 12 独占恰 1／槽 13 共享 156——EV6 摘要 §7 计数机械锁）；宿主槽族 {0,1,4,5,7,8} 语义表已落 daynight::MERGE_WRITE_WRAPPER_SLOT_DISTRIBUTION 注记（U13-W 注记七），两族「槽」分立不互混。
- 测试＝world_entry_fxhost_e0231_e0313 扩展 13/13（新六面：缺省派发序／入口·主门关双面〔臂不达＝清零不发生、帧内新累计保留〕／复门关＋latch 持久次帧翻入口门关〔0x0F→0x2F〕／派发态首走 latch 一次性〔0x0C→0x2C〕／子链递归＋块 dt 级联 0.015→0.010→0.005＋入口门关子树零下钻／证据机械锚＝EV6 摘要 sha 钉＋§1 站行＋§7 计数行数字机械解析对拍产品常量＋e94a raw items[7] 伪码切片 14 锚行逐字）＋同域回归 world_entry_e0231 5/5／entry_cmdqueue_e0231 10/10／world_entry_script_e0231 8/8＋cargo check -p war3 --all-targets EXIT=0＋rustfmt 五触及件幂等（纯 LF 保持；--no-run 两轮收敛 LNK1104 共享 target 风暴）。全量未跑（多窗口令 2026-12-05）。
- 号位史＝开工（HEAD=fd80977b 末节 R159）备认领 R160，班中 BLIGHT-EV2（4d08cb45）先落保号 R160，本窗让号实取 R161（构造前重读 HEAD=6e84be2a 末节=160 核定；认领未落任何提交＝让号干净）；他窗在途件（boolexpr slot8_band/SAVELD-W2/TIMER-EV2/HUD-EV6 等）零触碰零卷入（班中他窗半成品一度挡 lib 编译一轮＝零触碰待其自愈，实录任务记录）。
- 沿留＝旗域 &3/&4/&8 写方（除尾段 |=0x20）／槽 12/13/46/47/48/30 体／取值链交换块与剪裁推弹语义／DAT_6fbb9e18 写方与块 dt 种子来源／上游根实例槽 9 派发站（EV6 §D.1）／p2→[+0x13c] 存储面与 [+0x390] AsyncIdle 钟产品接线（U-FH-4 沿守）。
## R162（2026-12-07 BOOLEXPR-W6 纯消费写码窗：E-0211 增补Z-3（BOOLEXPR-EV3，R148）落码契约 C13–C16 消费＝调码壳全形·0x12 通知 VM-attended 边界·槽8 带写契约模型·kind 来源勘误注记）

- **认领**：对局线纯消费写码窗（任务记录 `.zcode/plans/battle-boolexpr-w6-20261207.md`；开工 HEAD=6e84be2a 末节 R160 初认 R161，班中 BLIGHT-EV2（4d08cb45）保 R160、FHDRV-W（0f2ce6e9＋自纠 31b9fc78）先落保号 R161，本窗让号实取 R162，提交前重读 HEAD=31b9fc78 末节=161 核定；认领未落任何提交＝让号干净）。账目＝docs/evidence/e0211.md 消费注记Z-5（工作树直列追加，CRLF 保持）＋EVIDENCE E-0211 行开发 token（BLOBFILE 自 HEAD=31b9fc78 字节构造、锚唯一预验、CR 恰 1 守恒）＋TRACKS TR-BATTLE 概要行 R162 段（BLOBFILE 同法、行头插式 newest-first 沿守）＋本节（BLOBFILE 同法、台账纯 LF）。
- **逐件落点**＝（a）C13 调码壳全形：stream_vm.rs 新 `CALL_SHELL_OP_LIMIT=300_000`（0x493e0＝0x6f1bfb48 `push 0x493e0`——G1.oplimit/H1 栈参钉）承载 `run_nested_entry`（臂内嵌套＝FUN_6f7e2fa0 边界帧半体）与 `runtime.rs` `run_core_entry`（域层叶/动作环单条进入字共面）〔数值同 BOOT_OP_LIMIT＝零行为差、调码壳预算语义命名承载〕＋`settle_native`/`run_nested_entry` **临时子 VM 缓存槽**更名注记（0x6f7e2f40 派生/0x6f7e3900 销——E-0330 G9 对合；「返串槽」退役、产品内无旧读法残留）＋产品＝逐调新建实例无缓存槽结构面差异登记（1/2/6 体内销＝drop、0/3/4/7 留槽调用方 eval 尾销面无对位）＋a5=+tex 上下文注入臂登记（boolexpr 调码路恒 0）＋`boolexpr_eval.rs` eval_leaf/`nested.rs` outcome_row 壳注记——超时（rc=2）出参零写＝叶 0 确定面 e2e 钉（ConditionRun 行 `Ok(exit{code:2,return_value:None})`→unwrap_or(0)→leaf 0、eval 不通过）＋布尔位型透传钉（0x6f7f284c＝G1.ret_arm——产品 `return 7`→`return_value=Some(7)` 无钳制、H1.bool_nonstd 对合）＋出口站全集恰 6 无 0 号站注记（G1.exits；产品码 0 面＝结构化失败非引擎返回码）＋状态 2 日志臂「Script function timeout!」＝引擎诊断通道、产品承载＝ConditionRun 行 status=2（无日志通道对位面——登记）。（b）C14 0x12 通知 VM-attended 边界：`notify_string_array_write` 桥调用返回后挂 `settle_native` 续体泵（与 0x15 臂同构——消费注记Z-2 披露⑤「0x12 臂写监视通知后的续体泵未落」就此闭合）＋0x12 臂注释＝引擎同步内联全序（changed 门→前置 RELEASE→元素写→未变化零通知→后置 RETAIN→新键名查→臂尾 jmp 派发环头——G2）＋0x11 写先于名查注记（G2.c11_order；产品 pair A 面无承载＝E-0242 U-VE-3 沿留）——e2e＝桥 on_string_array_write 内挂起嵌套请求→通知返回后泵同步跑完（嵌套函数真执行、结局 `Ran(Ok(rc=1))` 回填、全局副作用可见、请求取尽零残留）＋未变化＝只写零通知（G2.post_skip）＋通知序三行（首写旧元素缺席只后置＝U-VE-1 零通知沿留形/次写＝前置(旧,true)+后置(新,false)）；无挂起请求时泵零代价直返。（c）C15 槽8 带写契约模型：`boolexpr/slot8_band.rs` 新模块＝`slot8_write`（seq 基＝基类槽8 FUN_6f0385c0 **无条件恒零**〔G3.zero_body——Z-2§7「ctx 无句柄对⇒0」条件面收窄退役〕→双站各 `band_write`→EAX=2 恒定；out=None 带零写仍返 2）＋REQAPP 记录（blob 0x2c 拷贝＋改写 {[+8]=0,[+0x1c]=arg4,[+0x20]=4448}、模板 [+0xc] 保留＝站 1=2/站 2=1）＋REQFLUSH 记录（{4448,0,1,seq,kind,0×4,−1,−1}）＋`station_blob`（44B＝16B movdqu 模板＋16B 零＋12B 尾 {0,−1,−1}；两模板仅 +0xc 异——[0x6f975400]/[0x6f9753f0]）＋`record_bytes` 对账面＋族带写臂全表注记（G3.family）；模板头两 dword 未钉＝显式输入（登记不猜）；带读侧（q vt 槽10＝Z8 在档）与 kind 1/2/3 类归属、带条目→存档 wire＝存档/上报域消费窗接口（登记不取）；cell（t+0x48/t+0x64 IntMini）只进 FUN_6f043dd0 且体未读＝产品不建。（d）C16 kind 来源勘误注记：`TriggerKindSource` 文档增 Z-3§4 段＝q 解析核真体三跑**无类型级缓存**（同 tag 两跑两枚 q、自由链推回复用——H3.qcache）⇒消费注记Z C8「按类型缓存则全实例共用 kind 对」前提不成立＝读法作废、产品类型级单点建模保留不变（登记非行为改判——引擎面＝kind 随 q 实例、q 表项值域沿留①）。
- **勘误候选四则产品侧处置**＝①「返串槽」更名（产品无旧读法残留、正向注记）②增补Z §9 43 站收窄 16+38（证据侧、产品无求值站清单＝无消费面不动）③Z-2§7 恒零收窄（slot8_band 常量+注记承载）④C8 类型缓存读法作废（TriggerKindSource 注记）。
- **测试**＝battle_boolexpr_e0211 增至 **93/93**（+13：新子模块 shell.rs 7〔Z-3 双摘要 sha256 钉 484f5bb3…/a215f332…＋op 预算钉＋出口站恰 6＋布尔透传 e2e＋超时叶=0 e2e＋0x12 泵 e2e＋C16 注记钉〕＋slot8.rs 6〔seq 基·EAX 恒定/双站序/out=None 零写/REQAPP·REQFLUSH 字节布局/station_blob 模板〕）；同域六套件 79 测全绿（jass_stream 19/jass_tick_exec 23/jass_vm_exec 7/native_coverage_audit 15/trigger_events 11/variable_events 4）。
- **验证**＝隔离树（git archive 6e84be2a＋本窗 9 文件、独立 target、testdata Junction；rustfmt 终态复同步复跑）：七套件全过 **EXIT=0**；`cargo check -p war3 --all-targets` EXIT=0（触及件零新告警）；rustfmt 九触及件全过幂等（行尾原生保持：CRLF 四件 runtime/boolexpr_eval/nested/根测试、LF 五件 stream_vm/boolexpr mod/slot8_band/shell/slot8）；主目录披露＝班中他窗半成品 blight_core.rs 破 lib 编译挡主目录构建（零触碰按 R142 先例走隔离树）、他窗在途件（units.rs/state.rs/world_entry/flow_save 等）零触碰零卷入；LNK1104 一次＝--no-run 一轮收敛复跑绿；首跑红四测自纠如实（sha 钉误用相对路径/模板异字节断言四误一〔LE 高三字节同 0〕/C14 raw session 全局声明面 VarCell 显式种子〔<init> 不跑〕/arm 未调＋tick 时刻 0.06——实录任务记录）。全量未跑（多窗口令 2026-12-05）。
- **沿留**＝产品内 on_string_array_write 仍无实现方（E-0242 U-VE-3——C14 泵为该线预置、接线零改）；槽8 带读侧（q vt 槽10）/带条目→存档 wire/kind 1/2/3 类归属（存档域消费窗接口）；模板头两 dword（[0x6f975400]/[0x6f9753f0] 头 8 字节）未钉＝显式输入；族臂 kind2/3 REQFLUSH [+8] 面未钉；增补Z-3 沿留维持（沿留①运行期配方/0x6f378310·0x6f75cf09 两未确认站/生成器槽0 间接调用站全集/q 表项值域）。

## R163（2026-12-07 SAVELD-W2 对局线纯消费写码窗：E-0319 增补（Q8B-EV2，R155）C17–C20 四件消费落码＝六站门序单一源（盘门居首翻面／SaveGame 内序空串站＋危险串预检）＋tag 三常量表＋+0x610 值域 {0,1} 双投影＋写档核/重载核/两真体站级决策链＋SaveGameCache 臂核内两门 abort；纯消费零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID）

- 证据面（查库先行，命中即引，零重复取证）：e0319.md 增补（Q8B-EV2，R155）§①–⑤＋摘要 `evidence/summaries/e0319q8b-ev2-static.txt`（LF sha256 `0dd3b7c4b8a1b160ff40a3008b1702609347f005a7e3f5878b0c0735dff27801`，86/86）＋e0328.md §5.2＋e0213.md 增补（勘误收口）＋E-0214/E-0092 边界引用＋在库 raw 第二通道 e0213g/e0213k/e0214-f/e0214-d（零重复取证）。班前核 War3.exe `487622df…`／Game.dll `e04d1716…` 一致。
- ①C17 六站门序单一源（world_runtime/misc_ui_flow/flow_save.rs＋script_runtime/misc_ui_flow_natives/flow_save.rs）：`DISK_IO_GATE_SITES` 扩 4 元组（第 4 列门站偏移 CopySaveGame +0x1b／LoadGame +0x1e／Reload +0x7／Remove/Rename/Save/Exists +0x17/+0x1b/+0x17/+0x17）＋体内序注记单一源；`SAVE_GAME_DANGER_LITERALS` [("..",0x6f962f38),(":",0x6f9670d0)]；臂翻面三件＝SaveGame 空串站（新签 GATE_PARSE_EMPTY＝0x6f1f36fd test／0x6f1f3701 cmp byte，翻面旧「空串安全受理置锁」）→危险串预检（新签 GATE_DANGER，FUN_6f81915a×2＝E-0328 并叙勘正消费——预检非路径检查器）→重入锁→置锁→路径检查（0x6f1f374f 置锁后＝死支沿注，拒集＝预检集故恒过，锁泄漏面不建模）／CopySaveGame 盘门居首＝门→事件窗→计数门→计数站 inc+写回（0x6f1dba49-4a）→路径检查×2（**路径失败也已计数**翻面；gate-reject 不计数不变）／LoadGame 门 +0x1e 坐实注记（E-0328「无已证门」勘误消费）；观察注记＝SaveGameExists 路径检查返回值弃置（0x6f1f380e-14 无 test 直落 FUN_6f156850）＝勘误候选登记不翻臂（归取证窗）。
- ②C18＋C19（flow_save.rs）：`NET_SESSION_TAG_BNET` 0x424e4554 新录＋`NET_SESSION_TAG_DOMAIN` 三常量表（NONE/POOL＝`camstate::STATE_TAG_*` const join 单源）＋`net_session_tag_bnet_info`（FUN_6f30d990 卫门值取体形）＋FUN_6f30cd70 孪生／FUN_6f30e2d0 getter 注记＋`NET_SESSION_LATCH_DOMAIN` [0,1]＋`net_session_in_game_latch`（FUN_6f30e9a0 sete 形布尔投影）；「录像门」→「对局会话在局门」标签收窄全注记同步＝输入建模不变（multiplayer/replay 窄输入＝M2-W 单一真相）；disk_io_gate 极性填真（BNET→门 1；R150 `'LOOP'` 串装饰读法退役）。
- ③C20（flow_save.rs＋cache_hashtable_natives.rs——C20 条文点名现具名拒臂＝任务书四文件外延一文件，工作树无他窗在途）：`CACHE_KERNEL_GATE_CHAIN` 五门站表（前两门已闭合＝会话窄输入、后三门 FUN_6f214220/6f209810/6f215550 体未入档＝显式输入沿留）＋`save_cache_write_kernel_walk`（三门→名串→[ctx+0x64] cmp 0x400 jae→cmp 0x800000 ja→Commit 站集＝路径拼/写体 FUN_6f2f2a50(…,0x1b,0x17ab)/头写/dtor）＋`reload_game_caches_kernel_walk`（门链→OR 链→头读→store 开读→param_1 臂→0x1182 版本门两支）＋`gamecache_ctx_ensure`（惰建臂＋建后零参重载核旗）＋`gamecache_resolve_ladder`（'lga+' tag 门＋存活门布尔投影）＋`CAGENT_TAG_LGA_PLUS` 0x2b61676c；`gc_save_game_cache` 过解析后核内前两门（0x6f2293e2/0x6f2293ef）abort→静默 false 零交界事件（0x6f2293e9/0x6f2293f6 jne→xor eax,eax 形）、过两门→交界事件＋具名拒（第三门起深体＋容器映射域 E-0092/E-0214 沿留）；`gc_reload_game_caches` 行为不变注记全形；`SAVE_GAME_CACHE_GAP`/`RELOAD_CACHES_GAP` 文案全形升级。
- 测试＝battle_misc_ui_flow_e0328 新测 q8b_ev2_gate_order_tag_latch_and_cache_kernels（EV2 摘要 sha 机械钉＋A1/A3/A4/A5/A7 listing 机械解析对拍＝tag 三常量／A4 会话带 imm 写方值域 {0,1}／六站行序 gate<evtwin<countgate<path／门站偏移列／危险串直读／写档核前五 call 序／决策链向量 0x400·0x800001·0x1182——预期值全机械解析自摘要不手抄）＋battle_cache_hashtable_e0319 新测 q8b_ev2_save_cache_kernel_front_gates（EV2 sha 锚＋A6/A7 关键行复读＋核内门 abort 三支＝replay 静默 false 零交界／multiplayer 同／缺省过门交界＋拒含 FUN_6f214220）＋bridge save_load_bridge 翻面（空串站拒不置锁／危险串预检拒／Copy 盘门居首＋路径失败已计数＝1 断言／事件序 38 重排＝SaveGame7）＋同域回归 native_coverage_audit_e0211 15/15（ArmedOk/Reject 计数零变化）＋jass_tick_exec_e0211_e0231 23/23。验证环境＝隔离树（`.local/saveld-w2-iso`＝git archive HEAD=c76bf622＋本窗六件叠加、独立 target、testdata Junction——主目录 lib 班中被他窗在途 blight_core.rs 中间态挡编译＝零触碰待自愈，R152 先例）五套件 94 测 0 红 EXIT=0＋cargo check -p war3 --all-targets EXIT=0（触及件零新警告）＋rustfmt 六触及件（纯 LF 保持）＋LNK1104 --no-run 循环收敛（共享 target 与 iso 重链各一轮）。全量未跑（多窗口令 2026-12-05）。
- 号位史＝开工（HEAD=2cc46520 末节 R156）初认 R157，班中 R157（JGAP-Q7-W b1c497e9，三方撞号恢复链 fd80977b/ec6958ec/ae76b969）／R158（FXENV-U13-W 3760c061→ae76b969 归位）／R159（UANIM-EV5 470295b5→f8a70517）／R160（BLIGHT-EV2 4d08cb45）／R161（FHDRV-W 0f2ce6e9）／R162（BOOLEXPR-W6 ca621b67）七窗相继先落保号，本窗九轮让号实取 R163（构造前重读 HEAD=c76bf622 末节=162 核定；认领未落任何提交＝让号干净）；他窗在途件（blight-w2／boolexpr-w6／timer-ev2／hud-ev6）零触碰零卷入；账目四件 BLOBFILE 自 HEAD=c76bf622 字节构造（锚唯一预验、CR 恰 1 守恒、台账纯 LF）。
- 沿留＝写档核第三门 FUN_6f214220/FUN_6f209810/FUN_6f215550 深体（显式输入沿留）／重载核 OR 链第三支写档核递归值／容器压缩/AsyncFile 深域（E-0092/E-0214 边界引用不重证）／FUN_6f30e610 BNet 动态 tag 运行期值域（他机）／间接寻址 +0x610 写站／CopySaveGame 复制链五体（FUN_6f120634/6f154230/6f156550/6f156430/6f156410）／SaveGame 存档机械三体（FUN_6f1cabf0/6f1c2ef0/6f27be80）／SaveGame 置锁后路径检查死支（锁泄漏面沿注不建模）／SaveGameExists 拒面语义归 FUN_6f156850 深体（勘误候选）。

## R164（2026-12-07 HUD-EV6 对局线纯取证窗：E-0333 增补（HUD-EV6）＝EV5 未决①②③⑤⑥定谳＋E-0209 沿留③④定谳＋消费注记七沿留复核定谳；零桥探针 351/351 双跑同哈希、零 REA job、零 War3.exe 启动/attach、零运行期探针、零 crates/ 触碰、零新 E-ID）

- **① EV5 未决③ 变换 ctx 构建定谳**：FUN_6f0d2370 头段四体序＝expand FUN_6f0d0a80（E-0303 在档）→multiply FUN_6f1ab770（E-0300 增补八在档）→det FUN_6f1ad1e0→inverse FUN_6f1ad3f0(乘积,out,det)→近/远路门（|[cam+0x3c]−1.0| vs 2^-23，EV3 Q4 复验）→17× FUN_6f1abb40（EV5 E5 在档）。四体逐式＝FUN_6f1ad140（34 条）＝9 栈参六项式标量助手（a0·a3·a7−a0·a4·a5+a1·a4·a6−a1·a3·a7+a2·a3·a5−a2·a4·a6，第 9 槽未读，ret 0x24）；FUN_6f1ad1e0（109 条）＝ctx 基 3×3 行列式（同助手三调、尾 fmul+fsubr）；FUN_6f1ac280（371 条）＝伴随（cofactor）16 浮矩阵构建（逐项经助手＋xorps 0x6f95a590 交替符号）；FUN_6f1ad3f0（17 条）＝FUN_6f1ac280(ctx,&local,1.0/k)＋FUN_6f1abac0＝**伴随×1/det＝矩阵求逆**；FUN_6f1abac0（19 条）＝16 浮逐行×标量拷贝（4×movups/mulps）；FUN_6f0d3370（14 条）＝det→逆阵薄壳＝**零 E8＋零 dword＝静态孤儿**（运行期/计算寻址沿留）。查库零重取＝6f0d0a80（E-0303）/6f1ab770（E-0300）/6f1abb40（EV5，sha16 互证）。
- **② EV5 未决② Draw 转录钉升级**（线索级→字节钉转录；执行台化＝专项窗沿留）：FUN_6f3a3120 837 条互证；调用序全钉＝门→恒等阵→vt 槽4→CGameUI→FUN_6f34da20（[CGameUI+0x254] 对象源 getter 2 条）→FUN_6f3431c0（15 条＝光照槽 8 读出 12B 清零→FUN_6f18ea90＝E-0313 读半边同体）→视图-投影复合（6f0e3a00+6f0e3910）→三基向量 FUN_6f0a3d80→FUN_6f0d2370（站 0x6f3a336a）→裁剪保存/恢复族→四段管线（地形图＝FUN_6f197840 getter×2＋FUN_6f0cb480 纹理列表提交＋FUN_6f0cb2c0 渲染记录尾跳 0x6f139800／单位点两遍＝FUN_6f1ab2d0×2／视口贴图／悬停 ping）；设备态原语族接收者＝[0x6fbc5420]；FUN_6f0d2370 全镜像 E8 调用站恰 5＝{0x6f0d2280, 0x6f18fd70, 0x6f368480, 0x6f3739e0, 0x6f3a3120}。
- **③ EV5 未决① 派发链定谳**：按下体 FUN_6f3a2e10（106 条钉；E-0094 事实⑥覆写在档复验）＝基体 FUN_6f09ba20 先行→钮门→门查询 0x10064→FUN_6f34da20/6f343250→**u,v 直读入站事件 [+0x24/0x28]**→M(+0x72c) 内联换算→ClickEvent ctor（FUN_6f383100 8 条）→**vt 槽4 fire 派发**；minimap vt 0x6f99244c 槽族全表钉（slot4=FUN_6f0991f0 4 条尾跳体 evt+0xc=this→**FUN_6f0562e0 中心分发核**；slot14/15/16=按下/释放/拖拽 dword 引用各恰 1；slot17-23=thunk 族）；路由器 FUN_6f3a0920（56 条；注册站 0x6f98bf1c）六码表（0x10064→FUN_6f3a4aa0/0x1a0064→6f3a5df0/0x1a0065→6f3a0fa0/缺省→FUN_6f3a0250/0x40060064→6f3a1f00/0x1a0068→6f3a6ac0）。u,v 归一站＝FUN_6f0a19d0（46 条；E-0244 公式字节钉补 y 侧 +0x12c/+0x134）＝FUN_6f0bd460([+0xb4]) 命中→u=(x−+0x130)/(+0x138−+0x130)、v=(y−+0x12c)/(+0x134−+0x12c)→FUN_6f0a2780 链门→FUN_6f18fd70（163 条；唯一调用方＝6f0a19d0）＝投影/相机复合→FUN_6f0d2370 8 顶点→t·(b−a)+a 边插值世界换算。对局宿主 FUN_6f366950（75 条）→FUN_6f3655d0（1403 条；命令卡/选板总控，唯一调用方＝6f366950）。Button 带＝FUN_6f0bef70→FUN_6f0be360→FUN_6f0a35b0（E-0244 L39 互证）。**负结论双通道**：①call [reg+0x38] disp8 边界级复扫恰 29 站宿主全非 UI 帧域＝**EV5 H①「恰 4 站」计数勘误候选（K14；四址均不在集）实质负结论维持**；②索引化 SIB 间接 call 恰 15 站全为跳表界守卫形＝新二通道。
- **④ EV5 未决⑤ 成本槽定谳**（闭至静态可辨边界）：直写普查（disp32）+0x58c 恰 7/+0x590 恰 7/+0x598 恰 5 站全 imm 初值形（8 宿主含 CMinimap ctor＝EV5 ⑧复验）＋lea 辅助形 +0x58c=0/+0x590=5/+0x598=3 站全非 HUD 域＝**零运行期字段填充站**；值域＝构造域 imm 初值∪块拷贝域（沿留窄边）。**K13 勘误候选＝EV5 H⑧「FUN_6f3ac2c0 push 12」＝FUN_6f3ac790 越界伪锚**（6f3ac2c0 本体零槽行）；真实 push 面＝FUN_6f3ac790/FUN_6f3b5010 各 14 行（含 +0x594 第四槽——EV5 只记三槽）；**接收者＝[button+0x190] CCommandBar**；分派 [bar+0x28]∈{0,1}＝FUN_6f3b3f40 三成本版（EV3 在档）／FUN_6f3aec00（31 条）→**FUN_6f3aea90（111 条新体＝四成本行装载核）**：行1→[tip+0x128]、成本 %d@0x6f952fb0→渲染[k]=[tip+0x130+ebx*4]＋**旗写站全集 +0x164/168/16c/170**（EV3 三成本旗域的四成本版写方原语补全）→vt+0x6c＋FUN_6f771125；callers={6f3ac790,6f3aec00,6f3b5010}。
- **⑤ EV5 未决⑥ 'AUnP' 构造域定谳**：FUN_6f471b90（64 条全解码）＝**FindAbility('AUnP',0,0,1,1)**（E-0308 FindAbility=FUN_6f46f440 互证）＋FUN_6f57b710 常量体→记录 vt+0x1c tag getter→FUN_6f02fbf0 类型门→引用+1→**vt+0x2fc 施加**（e0328 K-6 升格体级）→引用−1 归零析构。类型树＝FUN_6f58c430（6 条查询壳：push 0x6fbea8b4→FUN_6f3f8090＝mov eax,**0x41496e50='AInP'** 父 tag→FUN_6f0308c0(ecx='AUnP',edx='AInP') AGILE 类型节点查询，e0239 在档）；'AInP' .text 站恰 3（0x6f3f8091/0x6f3fce91/0x6f40d72d）。**标签值源＝非 .text 零镜像（.data/.rdata 零 dword）＝经 AGILE 类型节点（运行期建）进入记录**；记录域＝单位能力记录链（FUN_6f044150 调用方 0x6f1d..0x6f1f 带占 ≥8）；'PnUA'/'AUnP' 读法以 dword 0x41556e50 为准（e0333 LE/e0328 BE 并存如实）。构造域＝单位能力记录装载（记录创建原语逐站＝沿留窄边归能力域）。
- **⑥ E-0209 沿留③④定谳**：③种族域＝玩家槽记录 +0x260；写站恰 37（disp32 全集），槽记录接收者＝**FUN_6f1cc390（44 条全解码＝12 槽种族域重算体**：清 0→观察格门 FUN_6f039860([槽+0xf0])→[+0x25c] 状态位（bit5=随机支 [0x6fbc5fb0] RNG E-0269 锚→FUN_6f199400）→查表 0x6f965bd8/bdc（5×8B）→写；**唯一调用方＝FUN_6f1c7fe0 世界启动编排** E-0183 互证）＋FUN_6f354240@0x6f354305 动态写（273 条；6f1c3330 ≥2＝接收者铁证；callers 6＝0x6f353xxx 玩家设置带 4＋FUN_6f1f1ad0+FUN_6f251820）；FUN_6f2ec2b0 排除（零 6f1c3330）。FUN_6f1c58b0＝**CGameWar3（vt 0x6f965d58 6 槽 RTTI .?AVCGameWar3@@）槽5 版本化读带 apply 体**（235 条）：读 edi 流→写 ebx 状态带（版本门 0x177e/0x1182/0x11dc、[+0x32c]=1）→中途 FUN_6f1cc520(this=CGameWar3)（选择器头段钉：movzx [ecx+0x28]→6f1c3330→[+0x260]→跳转表 0x6f1cc570 五臂→0x6f965e98..0x6f965eb8→0x6f3392c0）＋0x1788/0x178a 双事件（Storm!401 0xcB；全局 0x6fbe4224/0x6fbe4368）＋[CGameUI+0x3dc]→FUN_6f3b3020。④皮肤域完整化＝FUN_6f323b70（22 条门壳 0x6fbe5d88 门）＋尾邻 FUN_6f323b90（mov eax,[0x6fbe5c6c] getter 新钉）＋**FUN_6f326230（4 条查询壳＝push ecx(名)→this=0x6fbe5da4 全局→FUN_6f332f60 查询；0x6fbe5da4＝皮肤注册表查询宿主全局本窗新钉）**；callers={6f324120,6f324ad0×2,6f3255d0,6f3392c0}＝**E-0157 §⑧ 勘误候选完整化**（SetActiveSkin＝0x6fbe5da4 宿主查询、命中才提交 0x6fbe5d88）；语义勘正候选（E-0147「以新宿主+名查询」）＝ecx 仅作查询名实参、查询宿主恒 0x6fbe5da4。
- **⑦ 消费注记七沿留复核定谳**：FPS/mem 四体＝FUN_6f154d30 **GetTickCount 毫秒 thunk**（ff25d8e1946f；IAT 0x6f94e1d8——FPS 节流窗 0x2710/0xfa 量纲＝毫秒定谳）＋FUN_6f154d40（26 条 QPC 体 [0x6fbdabe8] 旗→QPC→×[0x6fbdabf0]）；FUN_6f0e3510(n)＝**[device+0x34+4n]**（E-0303 通道1=+0x38 互证；FPS 通道7=+0x50）；FUN_6f819184＝**Storm!Ordinal_482 thunk**（ff25fce5946f——E-0255 概述级升格 IAT 名铁证）；FUN_6f154da0＝E-0271 互证零重取。mem 时刻槽 0x6fbe6588/0x6fbe6e4c ∈ .data raw 未覆盖尾＝**加载值 0**。测宽 FUN_6f0c0580（39 条全解码）＝文本非空有序⇒Storm!Ordinal_506+FUN_6f17fb90 字体重测回写 [+0xa4]。字号＝FUN_6f02a2f0 查询三组链钉（运行期真值维持显式输入）＋资源条侧 fdf Font "MasterFont",0.01。宿主矩形屏上锚＝ResourceBar.fdf 帧级**无 Anchor**（屏上锚确在代码侧＝本窗新证，具体站沿留）。帧树走查序＝E-0216 事实①在档零重取。R142 字形/纹理/鼠标三域＝维持；EV5 未决④/⑧＝维持他机配方。
- **勘误候选 K12/K13/K14**：K12＝本档 §Q4（HUD-EV3 节）「FUN_6f0d2370 sha16 53d3605ae25e7b1e」与 e0333a 在档值 3e13f98337a8dc7b（同 308 条）不一致，本窗实测复现 e0333a 值；K13＝EV5 H⑧「6f3ac2c0 push 12」＝FUN_6f3ac790 越界伪锚（真实＝6f3ac790/6f3b5010 各 14 行含 +0x594）；K14＝EV5 H①「call [reg+0x38] 恰 4 站」＝边界级复扫恰 29 站（四址均不在集），实质负结论维持。归归属窗裁决。
- **落码契约 F1–F5**（交后续纯消费写码窗）：F1 变换 ctx 五体＋FUN_6f0d2370 头段四体序（viewport_poly FnMut 闭包可换真转录）；F2 派发链（vt 槽族表＋槽4 fire→FUN_6f0562e0＋按下体全站＋路由器六码）；F3 成本槽（FUN_6f3aea90 四成本核＋CCommandBar+0x58c/90/94/98）；F4 'AUnP' 施加臂（UnitSetUpgradeProgress 域）；F5 E-0209（FUN_6f1cc390 种族重算＋FUN_6f354240 动态写＋CGameWar3 apply＋0x6fbe5da4 查询宿主）。验收＝e0333g 摘要对应节。
- 取证件＝零桥探针 `evidence/parsers/probe_e0333g_hud_ev6_static.py`（351/351 PASS，sha256 `38134b646acdfa27…bc74e31e`；首跑 342/9 七处当轮修实录）→摘要 `evidence/summaries/e0333g-hud-ev6-static.txt`（39,566 B，sha256 `04083f2ab88f2d58…0e19504`）双跑同哈希＋`--check` 逐字节一致；查库命中即引＝e0333 全档＋e0333a/d/e/f 摘要＋E-0303/E-0300 增补八/E-0271/E-0216/E-0328/E-0239/E-0308/E-0209/E-0183/E-0147/E-0134/E-0124/E-0244/E-0094/E-0255/E-0269（零重复取证）。
- 账目＝`docs/evidence/e0333.md` 增补（HUD-EV6）节（工作树直列追加，CRLF 保持，+78 行）＋EVIDENCE E-0333 行增补 token（BLOBFILE 自 HEAD=c76bf622 字节构造、锚唯一预验、token 段 45 字≤50、+98 B）＋TRACKS TR-BATTLE 概要行 R163 段（BLOBFILE 同法、行头插式 newest-first 沿守、+1,495 B）＋本节（BLOBFILE 同法、台账纯 LF）＋任务记录 `.zcode/plans/battle-hud-ev6-20261207.md`（工作树直列）。
- 号位史＝开工（HEAD=470295b5 末节 R157）初认 R158，班中 R158/R159/R160（BLIGHT-EV2）/R161（FHDRV-W）/R162（BOOLEXPR-W6 ca621b67）/R163（SAVELD-W2 0ebde286）六窗相继先落保号，本窗多轮让号实取 **R164**（追加前重读 HEAD=0ebde286 末节=163 核定；认领未落任何提交，让号干净）。
- 沿留＝Draw 执行台化（837 条 emu 专项窗）／FUN_6f0d3370 孤儿运行期进入面／成本槽块拷贝域与 lea 形非 HUD 域宿主归属（0x6f686430/6f693130/6f699570/6f103d60/6f105930）／'AUnP' 记录创建原语逐站／FUN_6f09ba20 基体→子帧槽14 逐槽调用形／宿主矩形屏上锚代码站／FUN_6f3655d0 深体／K12–K14 归属窗裁决。全量未跑（多窗口令 2026-12-05）。

## R165：2026-12-07 TIMER-EV2 纯取证窗：E-0231 TIMER-W2 沿留九件定谳清账（零 REA job、零 War3.exe 启动/attach、零运行期探针、零 crates/ 触碰、零新 E-ID）

- 判读材料＝零桥探针 evidence/parsers/probe_e0231_timerev2_static.py（14/14 PASS）→摘要
  evidence/summaries/e0231-timerev2-static.txt（73,119 B，sha256
  d7177417f555f5f8ac7ca1b6def6d0b65c8f477c6a0129dd7a3071cb090a6910）＋emu 探针
  probe_e0231_timerev2_emu.py（19/19 PASS）→evidence/summaries/e0231-timerev2-emu.txt（5,512 B，
  sha256 19efa45b1a3e24db887e74b1a6786ecbae02048f408218c35e83207bf74b38ce）双跑同哈希＋--check
  三跑逐字节一致；Game.dll e04d1716… 班前复核吻合；查库命中即引＝TIMER-ELAPSED-EV 节＋TIMER-W2
  消费注记＋E-0211 增补Q＋E-0327 D1＋E-0250 事实O/P/T＋E-0330 fmod＋E-0292（零重复取证）。
- ①调用方链与堆结构：FUN_6f036e70 唯一直调方＝FUN_6f0325c0 微壳（0x6f0325c8 edx=ecx/ecx=[ebp+8]
  透传 ret 4）；微壳 3 站上游＝宿主B FUN_6f02efc0（常规档：[族+0x38]==0 门、edx=[族+0x40]、
  ecx=&dt 入口透传、RNG 0x6fbc5fb0 三件套 +0x14/+0xbc/+0x164）＋宿主A FUN_6f02eef0（分层档：
  [族+0x3c]==0 门、t=*入口、comiss [0x6fbb82d4] 门、while 循环 edx=[族+0x44]/ecx=&0x6fbb82d4 常量
  dt（BSS 零 .text 写站＝运行期值源沿留）、FUN_6f0528b0(t−dt) ja 回环、t<0 退出尾步）——
  **[族+0x40]/[+0x44]＝堆对象指针**（TIMER-ELAPSED-EV C2「分层/常规当前时刻」标量读法精化）：
  FUN_6f031ce0（'ipse' 0x69707365 域注册+RNG 回调注册 FUN_6f1092e0(0x6f0307e0)/FUN_6f1093f0(0x6f02f040)）
  装载两枚 0x54 字节堆对象（池桶 0x182/0x188＋FUN_6f02c790 ctor）＝0x6f031d85 [族+0x40] 堆0
  （[堆0+0x4c]|=0x1000）/0x6f031dc2 [族+0x44] 堆1；堆布局 +0x10=data/+0x20=计数/+0x40 时刻/
  +0x48 值源/+0x4c 暂停/+0x50 序号；族管理器 ctor FUN_6f02cf00（0x8c 块：vt 0x6f95221c+0xc 子对象
  vt 0x6f952208+16 块循环（[族+0x60]＝旗域 bit0 站 0x6f030b22/0x6f030d48、bit6 置站沿留）+0x48
  vector 0x100 预留）＋teardown FUN_6f02f1f0＋单例构造 FUN_6f02fb10；[reg+0x48] 写站族带+族对带窗
  0 枚＝[堆+0x48] 值源静态 disp32 写面零命中（维护链沿留）。
- ②③族对四体：FUN_6f035100(ecx=堆) 收割体＝弹根循环比较基=进入快照＋每弹 [堆+0x40]←被弹节点 due
  （0x6f035130）＋收尾快照恢复（0x6f035147）——emu E3 两节点 fire 窗堆钟=9.5/9.8999996（±1ulp
  弹链位型）尾=恢复 10.0、计数 3→1＝**handler 执行窗堆钟＝精确 due＋收割=临时推进+恢复**；
  FUN_6f0370f0(ecx=node) 通知体＝[node+0x12] bit0 使能→[node+0x18] vt+0xc 槽3 fire→[node+0x10]
  bit16==0→FUN_6f036450 重臂/自由链回收（[block]=旧头/[堆+0x38]=block/[堆+0x3c]--）＝e0211 增补Q
  字节级闭合；FUN_6f036450(堆,node) 周期重臂＝新 due=堆钟+node.timeout（emu E6=19.5=9.5+10.0 位级）
  ＝**周期 due 链=旧 due+timeout 精确累加**（收割语境堆钟=旧 due）；旗 and 0xfffeffff|or 0x20000
  →FUN_6f032650 入堆(this=堆+4)；FUN_6f034f90(堆) 重基体＝data[1..n] node.due←data[0]（0x6f034fbe）
  +[堆+0x44]++（data[0] 值域/sift 链 1ulp 位型 0x6f031fc0 余段沿留）——**②弹出成员归属裁决＝弹出基
  =进入快照（推进支语境=值源/空转支语境=cand）、空转支零 fire＝「fire 晚一步进增量」差异面证否**；
  **③读数差定谳＝引擎 due vs 产品步进核返回尾值（差≤一步进增量＝定谳非登记面）**。
- ④node+0x1c 真链定谳＝键 0x80204：emu E2b 0x6f0430d0 真跑（栈参=源对象/&timeout/键 0x80204/
  periodic/0）——第2参=&键槽→node+0x1c=0x80204（TimerStart 通道事件键，非 timeout/due）；
  分层臂第3参覆写 120.0f 档步长→node+4=due=堆钟+120（档位翻转点非堆钟+timeout）、node+8=120；
  word[+0x14]=word[+0x16]=trunc(timeout)/120=2、[Ext+0x18]=FUN_6f053df0(timeout,120)≈9.99999
  （fmod 12ulp 域）、旗 bit4=0x10＋出口 0x6f043200 or bit0＝0x20001、入堆 this=堆+4——
  ExpiredTimerRegistration.expiry_value_01c=None→键值承载修正候选。
- ⑤0x6fb59828/30 接触站恰 4 枚全 W 零 R（disp32 静态面零读方＝负结论带界）：写站=FUN_6f043ad0
  到期登记原语（[9828]=node->0x1c 键/[9830]=this/引用计数++/旗门/FUN_6f0434f0/再 push 0x6fb59820
  call [族+0xc] vt 槽3＝0x6f032400 堆壳候选——0x6fb59820=事件登记数组基，imm 站 3 枚
  0x6f043b3a/0x6f043cd0/0x6f942b72 伪）＋slot3 fire 体 0x6f043c20/25（E1 复验）；FUN_6f1e5d70
  转录=纯槽5 读不触两槽；0x6f043cac=第二 0x6fb59820 消费者（转录在档体级沿留）。
- ⑥分层钟位级闭：slot4=0x6f0433f0 elapsed=N×120+[Ext+0x18]（三层流水线 6f053b90→6f0527e0→
  6f0529d0；emu 250.0）；slot6=0x6f043900 主臂 remaining=(N−1)×120+(due−堆钟)+[Ext+0x18]
  （emu 280.0 位级闭合——TIMER-ELAPSED-EV 沿留「组合链位级未标定」闭）；word[+0x16] 写站实族=
  0x6f0430d0 注册＋0x6f043b70 fire 体（add si/mov cx=延展实站）＋0x6f055800 族外——
  **E2「FUN_6f043260 重挂延展」勘正候选＝堆内重插原语（新 due=堆钟+第3参，无 +0x16 操作）**。
- ⑦FloatMini 全形：vt 0x6f96fd80 12 槽（槽0=0x6f2298f0=[this+4]←*src 值写原语 ret 8 第二参忽略
  emu E4=4.25；槽1=0x6fa75f88 .rdata 非 .text 如实记；槽3=0x6f209510 scalar dtor；槽4=0x6f043e10
  句柄清理 [this+8/0xc]→FUN_6f037350 'lga+'→FUN_6f10a830→双 0xffffffff；槽5=0x6f043d80 事件表
  查询 [host+0x64]/[host+0x74]→[this+8]=值/[this+4]++）；ctor=0x6f201c40 纯 vt 写；实例宿主面
  字节级 imm 站（CTimerWar3 ctor 两枚/0x6f2016f0 类三枚/0x6f2387b0 两枚/0x6f255xxx 族）＝
  **带事件句柄 float 容器**（+4 值/+8 句柄值/+0xc 域）。
- ⑧FUN_6f0529d0 全域标定（emu E1 14 向量）：常规域=IEEE 同值（5.25+1.0/负序换/大悬殊/2^24+1/
  精确抵消=+0）；**三面非 IEEE＝+0+−0=−0 与 −0+0=+0 序不对称／0.1+0.2=0x3E999999 截断少 1ulp
  （IEEE 9A99999A）／FLT_MAX×2=NaN 0x7FFFFFFF（IEEE=+inf）**——E-0250 事实O「无舍入」add 侧闭合；
  调用方 130 站/73 函数（泛域软加核身份确认）；产品 soft_add 对拍补充向量=三面差异。
- ⑨恢复侧登记面定谳：0x6fbb82bc 接触站 168 枚全谱（写站恰 2＝ctor 0x6f02fb67/teardown 0x6f02f200）；
  存读档带（0x6f1d0000..0x6f300000）零直接 disp32 接触＝负结论——**引擎 LoadGame 族钟不入序列、
  产品 save_restore last_refresh_048 暂态＝产品自建观测面（引擎无对应结构）**＝登记面定谳；
  族钟恢复真链（0 重走/运行期重建）沿留。
- 账目＝docs/evidence/e0231.md 增补（TIMER-EV2）节＋认领块（工作树直列，纯 LF 保持）＋EVIDENCE
  E-0231 行增补 token（BLOBFILE 自 HEAD=4574cfc7 字节构造、锚唯一预验、CR 恰 1 守恒）＋TRACKS
  TR-BATTLE 概要行 R165 段（BLOBFILE 同法、行头插式 newest-first 沿守、CR 恰 1）＋台账 R165 节
  （BLOBFILE 同法、台账纯 LF）＋任务记录 .zcode/plans/battle-timer-ev2-20261207.md（工作树直列）。
- 号位史＝开工（HEAD=fd80977b 末节 R159）初认 R160，班中 R160（BLIGHT-EV2）/R161（FHDRV-W）/
  R162（BOOLEXPR-W6 ca621b67）/R163（SAVELD-W2 0ebde286）/R164（HUD-EV6 4574cfc7）五窗相继先落
  保号，本窗多轮让号实取 **R165**（追加前重读 HEAD=4574cfc7 末节=164 核定；认领未落任何提交，
  让号干净）；他窗在途件（crates/tests/e0313/e0335 等）零触碰零卷入。
- 沿留＝[堆+0x48] 值源维护链（间接寻址域）／[族+0x60] bit6 置站／FUN_6f034f90 data[0] 值域与
  sift 链 1ulp（0x6f031fc0 余段）／slot3 fire 体 0x6f043b70 逐句（转录在档）／0x6f043cac 体级／
  宿主A/B 上游（世界帧驱动侧）／0x6fbb82d4 运行期写方／FloatMini 句柄域宿主链／LoadGame 恢复真链
  （运行期域）／0x6f036d80 四微壳 setter vt 槽归属（零直调零表引用=运行期间接面）。全量未跑
  （多窗口令 2026-12-05，纯取证窗无测试面）。

## R166（2026-12-07 BLIGHT-EV3 对局线纯取证窗：E-0278 增补（BLIGHT-EV3）＝增补（BLIGHT-EV2，R160）沿留八件定谳；零桥探针 17/17 双跑同哈希、零 REA job、零 War3.exe 启动/attach、零运行期探针、零 crates/ 触碰、零新 E-ID）

- **认领**：消费增补（BLIGHT-EV2）沿留八件全量定谳；文件面=docs/evidence/e0278.md＋
  evidence/parsers/probe_e0278_blight_ev3_static.py＋evidence/summaries/blight-ev3-static.txt。
- **①FUN_6f231ea0 行窗表生成式＝库引定谳**：ecx=r/edx=&out{3 dword}；FUN_6f231e40 缓存槽
  （DAT_6fbe47a8 容量/DAT_6fbe47ac 基址，miss→FUN_6f2331d0＝标准 Bresenham 1/8 圆弧
  d=3−2R/dE=6/dSE=10−4R）→镜像 2R+1 行 {dx0,dx1} 8B/行；FUN_6f232c20 扩 Span 数组
  （tag s___AUSpan___6fb8302c＝tile 核释放站同 tag 对合）；中心 Span[r]={−r,+r}（e0323
  K-2④＋e0259 §127）；blight 调用形=ecx=esi(r)/edx=&[ebp-0xa0]（EV2 B 节站
  0x6f4735e4..0x6f473611＋本窗体头 FUN_6f231e40 钉形）。
- **②0x6f41 两建造消费站深体**：FUN_6f41cac0（86 条 ret）＝腐地需求监视体——esi=
  [this+0x30] 单位（null→FUN_6f038ae0）→vt+0xb8 点→期望=[this+0x20] bit7（腐地需求旗）
  vs 实测=FUN_6f030e80(点,0x20,0)（站 0x6f41cb16）∧[unit+0x5c]&0x10==0；相等→静默；
  失配→FUN_6f66ea60→0x2000000/0x4000000 门→blighted 支 FUN_6f3f8360(0,0,1,1) 键→
  FUN_6f46f440→FUN_6f471160→or [this+0x20],0x80→FUN_6f67ceb0／非 blighted 支 and ~0x80→
  FUN_6f67d180。FUN_6f41da10（78 条；0x6f41da8e 宿主）＝能力侧腐地同步体——FUN_6f3f7fb0
  键→FUN_6f46f440→能力缺支 FUN_6f471160 摘除／无能力支 FUN_6f3c5870 建+vt+0x84+
  FUN_6f46dd80 挂通知／双全支点位读 0x20→blighted→[能力+0x20] bit0x80 清＋
  FUN_6f41cac0 重入监视。E8 调用者=FUN_6f41cac0 恰 4 站（0x6f3fb7c7/0x6f40654c/
  0x6f419072/0x6f41daa6）＋FUN_6f41da10 恰 1 站（0x6f64c9f8）＝建造/订单域对账站锁定；
  [unit+0x5c]&0x10 门／FUN_6f3f8360·FUN_6f3f7fb0 能力键构造体＝沿留。
- **③效果注册表派发站归属定谳＝Agile tag 树（E-0211/E-0239 域）非 FXENV E-0313**：
  注册桩 0x6f4730b0（无序言碎片；EV2「含入=FUN_6f473080」＝find_entry 回溯归并形，
  FUN_6f473080 体实止 0x6f4730a4 ret 4）＝push 0x6fbe7988→call 0x6f0219a0（体=mov eax,
  0x2b773361;ret＝父 tag 常量 getter，形同 E-0239 'aga' getter）→mov ecx,'Xbli'→call
  0x6f0308c0（ECX=own tag/EDX=父 tag/栈参=工厂单例＝E-0211 boot 注册形；节点
  {+0x70=域对象,+0x78=父tag}＝E-0239 §2）＝'Xbli' tag 节点域对象=InstanceGenerator
  工厂单例；桩唯一调用者 0x6f4695ee＝E-0333 在档 0x6f469571 起 5 字节步距纯 call 带
  （delta=0x7d=25×5，真派发方=FUN_6f1c9460 域选择子带）＝类注册 boot 带站；EV2
  「chunk-save tag 写站」读法退役；'Xbli' 全 .text imm 恰 3 站复验；0x2b773361 BE='+w3a'
  （业务名未证＝登记面）。
- **④FUN_6f473a10 死码定谳（四通道完备性）**：E8=0/E9=0/.text imm32=0/全文件 imm32=0
  （.data/.rdata 含）＝死码；完备性论据=直接转移仅 E8/E9 rel32 两形、绝对编码全以 imm32
  字面量字节形态在镜像＝全文件扫覆盖；体=[0x6f473a10,0x6f473a67) 38 条 ret 0xc（世界
  两点→0x6f1ce680×2→0x6f473a70——EV2 读法对合）；callee 0x6f473a70 活（E8 9 站）；
  连带=FUN_6f473080（19 条 dispose+FUN_6f04d1f0 池释放形）引用通道同全零＝第二死码候选
  （登记不消费）；残余=运行期改写面不在静态域。
- **⑤esi≥3 支世界重建逐项＝公式全转录＋基面勘正**：±384 常量不在 esi≥3 支（384.0f
  仅 esi==2 十字臂）；基面=FUN_6f76d960(edx=0, ecx=&[ebp-0xb0]) 四界对（体头直通
  FUN_6f724e60 四界 getter 版＝e0298 §326；GetWorldBounds 0x6f1e6910 同源＝e0328；
  CFogOfWarMap +0x44..+0x50 即此 4 dword＝e0259 §40；+0x44/+0x48=(origin_y,origin_x)
  ＝e0323 K-2③）；逐行 rect={y_min=(edi−1)×128+origin_y, x_min=(x0c−1)×128+origin_x,
  y_max=(edi+1)×128+origin_y, x_max=(x1c+1)×128+origin_x}（软积 FUN_6f053b90+FUN_6f0527e0
  ＋软加 FUN_6f0529d0；flag≠0 站 0x6f4736ac..0x6f4737a4／==0 镜像 0x6f47382b..0x6f47391f；
  rect 布局 y-first＝0x6f0304f0 实参序）；单格支=对齐中心±128 不加基面；行填 x1 含式
  双证（钳 W−1＋世界跨 (x1c+1)×128）；双行填同行重刷幂等观察；四界值=地图运行期数据
  （装载期站 0x6f76ebcc 填充＝e0298 §582）＝显式输入域。
- **⑥bit15 位域机制全形＋业务名候选登记**：格网=CFogOfWarMap（e0259 §106 字节链）写表
  [+0x34]；置位=OR 玩家位（1<<(slot&31)，slot≤15；≥16 位移出=0＝R152 位级）＋
  FUN_6f233960 对账写回；清除=FUN_6f2334f0 AND 0x8000 恒保留；读方=FUN_6f233dc0 上传
  mask=u16([+0x3c])|0x8000 进 FUN_6f770710（e0259 §224）＝渲染上传参与位；
  FUN_6f233960 体（157 条）＝对 (+0x30,+0x34) 逐 dword 双 cell 按 [+0x3c] 掩码对账
  0x8000/0x80000000 位写回 +0x34＋[+0x24] bit0 门；同表双生产者勘正候选（e0259 §58）=
  FUN_6f2322b0 噪点 |=0x7fff（bits0-14 随机）确写 [+0x34]＝与玩家位同表共存；业务名
  候选=「腐地纹理渲染上传参与位」；[+0x3c] 掩码业务名未证（本机玩家掩码候选＝登记
  不猜）；bit15 与玩家 15 位同形共用可能＝登记面。
- **⑦0x6fb59398 阈语义定谳**：=(float)0.001（.data raw 镜像 u32=0x3a83126f；体站
  0x6f4729bb）；FUN_6f472930 体=[0x6f472930,0x6f472a0d) 74 条 ret 4（EV2 记 65 条＝
  计数口径差，体末址本窗补录）：FUN_6f03b720(&[+0x5c]) 点→arg≠0→inc [+0x54]→r'=
  f32([+0x54])×[+0x50]→FUN_6f472160(ecx=&点, edx=&r', add=([+0x38]≠0), mask=zx([+0x58]),
  0) 重驱（edx=&radius 形参位钉形）→清理支（[+0x30]≠0）：|r'−[+0x40]|<0.001f
  （and 0x7fffffff+comiss ja）或 r'>[+0x40]（comiss jbe 反门）→FUN_6f0434f0(&[+0x24])
  撤布防＋FUN_6f3f7f90→FUN_6f02f230(tag 0x6f472ab0) 通知＝**扩张动画半径到达/越过目标
  即收尾**；CEffectBlight 三 f32＝[+0x40] 目标半径/[+0x50] 每步增量/[+0x48] 周期
  （+0x54 步数）＝动画模型完整。
- **⑧create 槽运行期派发定谳**：FUN_6f472c80 全文件唯一 imm=vt 0x6f9adc98 slot0 本身
  （file 0x9ad098；E8/E9 全零复验）＝纯虚调面；FUN_6f1012b0 全体 30 条新档（字节干净
  ——E-0211 沿留阻塞面仅 0x6fbc5fb0 写站值）：eax=[0x6fbc5fb0]（BSS 无镜像）→call
  [eax+0x10](edi=调用方前置 edi/edx=0)→借出实例→arg2≠0→[实例 vt+0xc](ebx)；
  [ebp+8]≠0→[实例 vt+0x44](ebx)→ret 实例——借出函数 [mgr+0x10] 体静态不可达
  （0x6fbc5fb0 BSS）＝create 零 E8 成因；生成器 vt slot11=0x6f472d90 'Xbli' getter／
  slot2=0x6f472a90 与 EV2 G 表尾槽对合；E-0245 §33 借出链第四互证＝通道归属 Agile 域；
  BOOLEXPR-W6 R162 沿留「生成器槽0 间接调用站全集」由本窗接喂（零其他静态通道）。
- **落码契约 C-B8..C-B14（交纯消费写码窗）**：C-B8 行窗表生成式（显式输入表承载）；
  C-B9 两建造体站级转录；C-B10 注册/派发通道（借出链显式输入）；C-B11 死码（零消费
  不转录）；C-B12 世界重建公式（y-first＋origin 显式输入）；C-B13 bit15 位域（AND
  0x8000 保留形已在 C-B2）；C-B14 收敛阈值 0.001f＋动画模型。沿留＝[+0x3c]/[unit+
  0x5c]&0x10 业务名／能力键构造体／0x2b773361 业务名／借出函数体／四界值（地图数据）／
  FUN_6f473080 死码候选消费面。
- 取证件＝零桥探针 evidence/parsers/probe_e0278_blight_ev3_static.py（17/17 PASS）→
  摘要 evidence/summaries/blight-ev3-static.txt（120,917 B，sha256
  1398a65c00cb7b4225192daed197f8562c87beab2c77d2f7512baf5895009e7e）双跑同哈希 --check
  一致；查库命中即引＝e0259/e0323/e0328/e0298/e0211 增补S/e0239/e0245/e0178/E-0333
  （零重复取证）。
- 账目＝docs/evidence/e0278.md 增补（BLIGHT-EV3）节（BLOBFILE 自 HEAD 字节构造、纯 LF，
  不含他窗在途段）＋EVIDENCE E-0278 行增补 token（BLOBFILE 同法、锚唯一预验、CR 恰 1
  守恒、token 段≤50 字）＋TRACKS TR-BATTLE 概要行 ⓪ R166 段（BLOBFILE 同法、行头插式
  newest-first 沿守）＋本节（BLOBFILE 同法、台账纯 LF）＋任务记录
  .zcode/plans/battle-blight-ev3-20261207.md（工作树直列）。
- 号位史＝开工（HEAD=31b9fc78 末节 R161）初认 R162，班中 R162（BOOLEXPR-W6 ca621b67）/
  R163（SAVELD-W2 0ebde286）两窗相继先落保号，HUD-EV6 在途让号中，本窗 blob 构造前重读
  HEAD 末节终核取号（认领未落任何提交＝让号干净）；他窗在途件（blight-w2/timer-ev2/
  hud-ev6）零触碰零卷入。
- 沿留＝[+0x3c] u16 掩码业务名（本机玩家掩码候选未证）/[unit+0x5c]&0x10 业务名/能力键
  构造体 FUN_6f3f8360·FUN_6f3f7fb0 深体/0x2b773361（'+w3a'）业务名/借出函数 [mgr+0x10]
  体（0x6fbc5fb0 BSS 运行期）/四界值=地图运行期数据/FUN_6f473080 死码候选消费面/运行期
  改写面（死码固有界）。全量未跑（多窗口令 2026-12-05）。

## R167（2026-12-08 BLIGHT-W3 对局线纯消费写码窗：E-0278 消费注记五＝增补（BLIGHT-EV3，R166）落码契约 C-B8..C-B14 七件消费；零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID）

- **认领**：消费增补（BLIGHT-EV3）落码契约全七件；文件面=world_runtime/
  player_trig_geom/blight_core.rs＋tests/battle_blight_core_e0278.rs 扩展＋
  docs/evidence/e0278.md 消费注记五＋EVIDENCE E-0278 行消费 token＋TRACKS
  TR-BATTLE 段＋本节＋任务记录 .zcode/plans/battle-blight-w3-20261207.md。
- **C-B8 行窗表生成式承载**：生成链常量（FUN_6f231e40 缓存槽/DAT_6fbe47a8
  容量/DAT_6fbe47ac 基址/FUN_6f2331d0 八分弧重建体沿留/FUN_6f232c20 扩 Span/
  调用窗 0x6f4735e4..3611）＋`row_window_table(r,cy,h)`＝EV2 B 节消费形（行
  edi=max(cy−r,0)..min(cy+r,H)、跨度 idx=edi−cy+r）×单源 camera_fog::fog_map
  ::bresenham_circle_spans（FUN_6f2331d0+FUN_6f231ea0 严格镜像＝e0323
  B3.4–B3.6；中心 Span[r]={−r,+r} 含）＝引擎缓存槽纯 memoization 沿留、每调
  生成位等价；row_window=None 显式供给语义保留。
- **C-B9 两建造体站级转录**：`build_blight_monitor_6f41cac0` 七参显式输入→
  BuildBlightMonitorOutcome（silent/gated_out/blighted_support/plain_side/
  ability_removed；臂序 0x6f41cb1b..cb8b 直录：实测=pathing 0x20 读∧0x10 门/
  相等静默/0x4000000 缺 gated_out/blighted 支摘除+or 0x80+FUN_6f67ceb0/plain
  支 and ~0x80+FUN_6f67d180）＋`build_blight_sync_6f41da10` 四臂枚举（
  NoAbilityArg{removed}/AbilityCreated{vt+0x84,FUN_6f46dd80}/
  ClearedAndMonitored{bit0x80 清+FUN_6f41cac0 重入}/Kept）＋常量全表钉（门
  0x10/双门 [0x2000000,0x4000000]/bit0x80/vt 槽 0xb8·0x84/键构造
  FUN_6f3f8360·6f3f7fb0/通知族/调用者面 4+1 站锁定）。
- **C-B10 注册/借出通道显式输入**：BLIGHT_CLASS_REGISTRATION 七域记录（stub
  0x6f4730b0/父 getter 0x6f0219a0/父 tag 0x2b773361/own 'Xbli'/Agile 注册
  0x6f0308c0/工厂 0x6fbe7988/调用者 0x6f4695ee）＋FUN_6f1012b0 核/
  LEND_MANAGER_SLOT 0x6fbc5fb0（BSS 静态不可达＝create 零 E8 成因沿留）/
  GENERATOR_VT 0x6f9adc98；退役读法注记更新（FOURCC_XBLI 0x6f4730bd=注册桩
  mov ecx 站——EV2「chunk-save tag」退役；EV2「含入=FUN_6f473080」＝归并形；
  FXENV 归属→Agile tag 树域定谳）。
- **C-B11 死码零消费**：FN_TWO_POINT_BRUSH_6F473A10 死码定谳注记（四通道全零
  ＋完备性论据；零行为转录）＋FN_GENERATOR_DISPOSE_CANDIDATE_6F473080 第二
  候选登记不消费；callee 0x6f473a70 活 9 站对合（TILE_CORE_BRUSH_SITES 第 7
  站＝死码体内站）。
- **C-B12 世界重建公式**：world_rect_row_6f4736ac y-first 四元组 [y_min,
  x_min,y_max,x_max]（软链 int→f32→×128→+origin 位型；origin=[origin_x,
  origin_y]=+0x48/+0x44 显式输入＝地图运行期数据宿主供给）＋
  world_rect_single_6f473988 对齐中心 ±128 不加基面＋站窗三常量（ADD/CLEAR/
  SINGLE）；±384 勘正面对合（仅 esi==2 十字臂）。
- **C-B13 bit15 位域承载**：对账 FUN_6f233960/上传 FUN_6f233dc0 mask=u16
  ([+0x3c])|0x8000/接收 FUN_6f770710/噪点 FUN_6f2322b0 |=0x7fff 同表双生产者
  勘正候选四常量＋GRID_UPLOAD_MASK_BIT15；业务名候选「腐地纹理渲染上传参与
  位」（三证）登记；清除 AND 0x8000 保留形 C-B2 沿守＋w3 测试复锚；[+0x3c]
  业务名/bit15 玩家位共用可能＝登记面。
- **C-B14 阈值＋动画模型**：EFFECT_STEP_CLEANUP_THRESHOLD=0.001f（u32
  0x3a83126f 钉；槽注记值域定谳）＋effect_step_cleanup_reached 谓词（|d| and
  0x7fffffff；0.001>|d|→收尾；否则 r'>[+0x40]→收尾）＋effect_step_full_
  6f472930 全体流（[+0x30]≠0 gate/到达→FUN_6f0434f0 撤布防+EFFECT_STEP_STAT_
  TAG 通知走查）＋动画模型字段语义四钉（0x40 目标/0x50 步增/0x48 周期/0x54
  步数）＋FN_EFFECT_STEP 74 条/末址 0x6f472a0d 勘正注记＋FN_EFFECT_STEP_BODY_
  END。
- **验证**：battle_blight_core_e0278 25/25（18 既有沿守＋w3_* 七测新增）＋
  同域回归 battle_player_trig_geom_e0327 7/7＋jass_tick_exec_e0211_e0231 23/
  23＋melee_e0278 10/10＋native_coverage_audit_e0211 15/15＋cargo check -p
  war3 --all-targets 0 error＋rustfmt 双件 --check 清（LF 行尾守恒）；聚焦口
  径全量未跑（多窗口令 2026-12-05）。号位史＝开工（HEAD=87d87cb1 末节 R166）
  认领 R167，blob 构造前重读核定未前移；他窗在途件零触碰零卷入。

## R168（2026-12-08 Q8B-EV3 对局线纯取证窗：E-0319 增补（Q8B-EV3）＝增补（Q8B-EV2，R155）沿留五件定谳清账；零桥探针 61/61 双跑同哈希、零 REA job、零 War3.exe 启动/attach、零运行期探针、零 crates/ 触碰、零新 E-ID）

- **①旧格式支三体**＝FUN_6f214680(ctx,name,flag) 76B/37 条 find-or-create（null/空串名→xor eax ret 0；FUN_6f222f30(&ctx+0x3c,name) 查找命中返既有；未命中∧flag≠0（重载核传 1）→`inc [ctx+0x64]`＋FUN_6f120694 串 dup＋FUN_6f220b20(&ctx+0x3c,dup,name,0,0) 建；flag==0 只查不建支＝cmp [ebp+0xc],eax(0) 形）；FUN_6f206980(store,entry) 30B/14 条＝FUN_6f04d490(store,&entry+0x44)＋FUN_6f1fc580(store,&entry+0x1c)（**新格式支同名装载原语复用**＝旧格式条目值域字段 {+0x44,+0x1c}）；FUN_6f21ae40(&ctx+0x3c,arg) 143B/59 条 ret 4 容器清空臂（[容器+0x10]=0＋FUN_6f22e5c0(&容器+4)；桶环 edi<[容器+0x18]、桶数组 [容器+0x1c] stride 0xc：arg==0（重载核传 0）→容器 vt 槽0 调用（栈参=桶计数 push ecx 形）桶级清空委托／arg≠0→条目 unlink 自由链（[node]=[node+4]=0 双零＋邻接重链 [edx]=ecx/[[eax]+4]=[eax+4]））——重载核 0x1182 版本门旧格式支链全形＝查/建→装载→FUN_6f2293b0 重写（EV2 A7 注册窗逐行机械等值复验）；调用者三通道＝FUN_6f214680 E8 38 站（0x6f20–0x6f22 gamecache native 包装域 37＋重载核 0x6f21a4dc）／FUN_6f206980 **E8 恰 1 站 0x6f21a4ed＝重载核独占**／FUN_6f21ae40 E8 5 站（0x6f2038c0/0x6f204aa0/0x6f20bca0/0x6f20fcd0/重载核 0x6f21a4bb）；三者 E9/全节 imm32 零。
- **②FUN_6f1c12d0 惰建体**＝176B/69 条 thiscall(&slot,0,0,0) ret 0xc：FUN_6f214c20→FUN_6f0219f0→[eax+0x70] 取参＋FUN_6f038b20 构 0x30B 局部描述对象（flag＝arg4==2?−2:−1，惰建臂传 0→−1）→**FUN_6f1012b0 借出原语**（E-0245 §33/R166 BLIGHT-EV3 ⑧ 在档同体，命中即引零重证）→借出实例 [obj+0x54] 非零→[vt+0x1c]（vt 槽7，edx=FUN_6f214c20 结果）→FUN_6f02fbf0→非零取该对象为目标（零则 esi=0）→**引用计数换槽**（旧 [ebx]≠新值且非 0→dec [old+4]、零则 [old vt+0] 释放；新值非 0→inc [new+4]）→[ebx]=esi 返 &slot；唯一 E8 调用站 0x6f1c3188＝FUN_6f1c3170 惰建臂专站（E9/imm32 零）——E-0319 §2「惰性建」读法体级闭合（借出→接线→计数存槽三步全形）。
- **③间接寻址 +0x610 写站扫描＝收口（负结论）**＝会话带定义本窗 **0x6f300000..0x6f320000（CNetSession 函数域）**（EV2 A4 代码级 //0x10000==0x6f30 把 0x6f31xxxx 复位站 0x6f312194 划带外＝勘误候选）。通道a imm32 算址域 backward-decode（k≤10 前指令边界验证）解码站 15＝对齐 3＋ghost 12：对齐站＝sub esp,0x610（0x6f0afe23 带外栈帧域）＋add ecx,0x610×2（0x6f8db090/0x6f8db2b7＝0x6f8d 桩区 thunk `mov ecx,[ebp-0x10]; add ecx,0x610; jmp 0x6f3601c0`＝0x6f36 结构域 +0x610 字段 thunk 通道、带外异物）——**会话带对齐算址站＝0**；ghost 12 站全会话带 `mov reg,0x610` 形＝misaligned 双解（直读站 disp32 字节 +1 起解伪站；逐站对齐验证＝局部重同步/宿主 sweep 双判非指令边界）。通道b lea disp32=0x610 六站（EV2 A4 在档全带外）下游 sink 走查＝R/CALL/PUSH 零 W（FUN_6f35ffe0/6f367790×2/6f36cdd0 实参、0x6f364a2c 纯 getter ret 4、0x6f7b9e80 push 实参＝子对象指针传递）。通道c direct disp32=0x610 全谱复读＝**58 站机械等值 EV2 A4 基线**（会话带写站五站集 0x6f3014fc/0x6f309b3c/0x6f309bca/0x6f309c07/0x6f312194 机械等值）。字节层对合＝裸命中 64＝disp 位 58＋imm 解码 15（重叠 7＝misaligned 双解域）＋杂散 3（0x6f0ede1c/0x6f210c7c/0x6f7f4c1f 全带外）。**定谳＝会话带间接寻址（寄存器算址）+0x610 写站＝0（通道a＋通道b 双收口）；+0x610 值域 {0,1} 在间接域闭合维持**（R150 消费注记「门输入极性沿留」至此全闭）；负结论带界＝imm32 单常量域、加减链拆分变形与运行期改写＝固有界。
- **④读站两体**＝FUN_6f312490 47B/14 条 **tag 分派跳板**：eax=[ecx+0x2288]（tag 读站＝本体首指令，EV2 A3 对合）→POOL 0x4c4f4f50/NONE 0x4e4f4e45→尾跳 0x6f310f50（共享体＝EV2 A4 在档 0x6f310f7f `mov ecx,[esi+0x610]` 读站宿主）→**BNET/他 tag→+0x1c78 子对象 vt 槽7（jmp [eax+0x1c]）尾跳**（FUN_6f840b60(ecx=&+0x1c78) 前置）＝会话种类分派——E-0213「发送门溢出处理」标签收窄＝**发送门 FUN_6f30f1b0（站 0x6f30f24c）与时钟泵 FUN_6f30ff00（站 0x6f30ff79）共用的会话种类分派原语**（溢出语义归分派目标＝勘误候选归 E-0213 归属窗复核）。FUN_6f310c80 435B/123 条 ret 0xc **延迟/心跳泵**（thiscall esi=session；args=payload/slot/flag）：slot==0→inc [session+0x1c68]；FUN_6f3086a0(payload,slot)→edx=延迟增量；槽记录 `imul eax,slot,0x304; add eax,session`（**槽算术＝寄存器算址 inline 形**，产出槽记录指针非 +0x610 字段）→[槽rec+0x284]+=edx＋[session+0x225c]-=edx＋EWMA [session+0x2258]=(7×旧+edx)/8（lea×8−sub＋shr 3）→[槽rec+0x2e0] 倒计时钳减→零则 FUN_6f30b460(session,slot,0)；**三 +0x610 读站定性**＝①cmp [esi+0x610],1（0x6f310d69）∧[+0x2270]==0∧[+0x226c]==0→旗1＝latch∧无挂起旗域；②tag∉{POOL,NONE}∧cmp [esi+0x610],0（0x6f310d9c）==0→旗2＝BNET 未 latch（pre-game）；③cmp edi,[esi+0x610]（0x6f310dc9）＝**slot==[+0x610] 本机玩家槽测试**（E-0219 读法体级坐实）→本机槽∧flag≠0→FUN_6f3023c0→FUN_6f304920(&msg,&[session+0x1c64])→FUN_6f840bd0→FUN_6f3041c0 四步消息构造处理链；旗1∨旗2∨eax（[+0xbe4]==1）→FUN_6f3130c0(session) 通知站；调用者＝FUN_6f30a5bc 两站（0x6f30a863/0x6f30a879）；E9/imm32 零。
- **⑤六站门后尾段逐句定性收敛**＝保真机械锁：六站体＋FUN_6f1c3170＋FUN_6f21a330 重derivation 与 EV2 A5/A6/A7 listing 逐行机械等值 8/8（HEAD 下 R155 转录零漂移）。尾向量（call 线性序）全 PASS＝LoadGame [门,6f0516f0,6f1e2580,6f1c9bf0,security]／SaveGameExists [门,security,6f1fba20,6f1e2580,6f156850,security]／Remove [门,security,6f1fba20,6f1e2580,6f156dc0,security]／Rename [门,security,6f1fba20×2,6f1e2580×2,6f156e00,security]／SaveGame [门,6f0516f0,6f81915a×2,6f1e2580,6f1cabf0,6f1c2ef0,6f27be80,security]／Copy [门,6f1e5d90,6f1fba20×2,6f1e2580,6f156850,6f1e2580,6f120634,6f154230,6f156550,6f156430,6f156410,security×2]（双出口各带 security 尾）。门极性双形＝test eax+je（LoadGame/SaveGame/Copy）或 +jne（SaveGameExists/Remove/Rename）＝同语义异编码；拒面＝LoadGame void 直落共享尾（eax=0 残留形）／SaveGameExists 返 0（早退段自带 security 尾）／Remove·Rename·Copy xor eax 返 0／SaveGame 双出口 0x6f1f377e·0x6f1f377d。**路径检查 FUN_6f1e2580 参元组逐站**＝LoadGame (0x104,0,1,0)／SaveGameExists (0x104,0,0,1)／Remove (0x104,1,1,1)／Rename (0x104,1,1,1)+(0x104,1,0,1)／SaveGame (0x104,eax,eax,eax)（eax=0 形）／Copy (0x104,0,0,1)×2＝同一检查器六种旗组合站级差分（旗语义归其深体＝沿留）。**SaveGameExists 路径检查返回值弃置体级坐实**（pathchk→lea ecx,[ebp-0x108]→6f156850 无 test；函数返值＝FUN_6f156850(路径)）＝R163 观察注记升格定谳。**SaveGame 锁泄漏面体级坐实**＝mov [edi+0x3e4],1 置锁后体内零复位站（0x3e4←0 零命中）＝R163「沿注不建模」机械锁。**CopySaveGame 计数语义全形**＝计数站（inc eax+mov [ecx+0x3e8],eax 0x6f1dba49-4a）前拒面恰 3 支（门 je/game-over 窗 jne/计数门 jge＝不计数）＋后拒面恰 5 支（路径检查×2/6f156850/6f156430/6f156410＝已计数）。事件窗查询 FUN_6f1e5d90 全六站唯一存在于 CopySaveGame（add eax,0x80200 双比较 0x80303/0x80300）＝其余五站零事件窗零计数。提交链补充＝Remove FUN_6f156dc0(路径,edx=1)／Rename FUN_6f156e00(&buf1,&buf2)（返值即函数返值）／LoadGame FUN_6f1c9bf0(host,&buf,arg2)（push 1,[ebp+0xc],&buf、ecx=[0x6fbe4238]）。
- 落码契约（交纯消费写码窗）＝**C21** 旧格式支三体站级转录＋调用者站表（FUN_6f214680 find-or-create／FUN_6f206980 store 装载＋entry 字段 {+0x1c,+0x44}／FUN_6f21ae40 容器清空臂）；**C22** 惰建体（借出链引 R166 在档＋vt 槽7 接线＋引用计数换槽模型，flag 形 −1/−2）；**C23** +0x610 间接域收口（值域 {0,1} 间接域闭合维持；会话带定义 0x6f300000..0x6f320000 单源）＋FUN_6f312490 tag 分派跳板（POOL/NONE/BNET 三路）＋FUN_6f310c80 延迟泵三投影（latch 旗/BNET pre-game 旗/本机槽测试）＋EWMA 7/8 与倒计时模型；**C24** 六站尾段定性表（尾向量/参元组/极性/拒面计数性）——产品侧 R163 已落码面按本表核对差异（SaveGameExists 弃置/SaveGame 锁泄漏/Copy 计数五支已计数三件均在 R163 落码注记内，本表为其字节级定谳底）。
- 勘误候选（旧证原文不动，归归属窗复核）＝EV2 prose「会话带 imm 写方全谱 {0×5, 1×1}」→{0×4, 1×1}；EV2 A4 代码级带界 //0x10000==0x6f30 漏 0x6f31xxxx；E-0213「FUN_6f312490 溢出处理」→会话种类分派原语（发送门＋时钟泵共用）。
- 沿留更新＝路径检查 FUN_6f1e2580 参旗语义（第 2/3/4 参逐旗）；FUN_6f22e5c0/6f222f30/6f220b20/6f04d490/6f1fc580/6f120694 容器与装载深体；FUN_6f21ae40 arg≠0 unlink 支宿主与 vt 槽0 委托被调；FUN_6f30b460/6f3130c0/6f3023c0/6f304920/6f840bd0/6f3041c0 泵链被调；FUN_6f214c20/6f0219f0/6f038b20/6f02fbf0 借出链上游；FUN_6f310f50 共享体；FUN_6f30e610 BNet 动态 tag 运行期值域（他机项维持登记）。
- 取证件＝零桥探针 evidence/parsers/probe_e0319q8c_ev3_static.py（61/61 PASS）→摘要 evidence/summaries/e0319q8c-ev3-static.txt（28,715 B，sha256 ae3a6b5415469f4ab739b88011e448ad7d4be4c66c3e18932a2b387185cc20c3）双跑同哈希 --check 三跑一致；查库命中即引＝E-0245 §33/R166 ⑧（FUN_6f1012b0）＋E-0213/E-0328/E-0231/E-0219/E-0214/E-0092（零重复取证）。
- 账目＝docs/evidence/e0319.md 增补（Q8B-EV3）节＋消费认领块（工作树直列追加、纯 LF 保持）＋EVIDENCE E-0319 行增补 token（BLOBFILE 自 HEAD 字节构造、锚唯一预验、CR 恰 1 守恒、token 段 37 字≤50、+90 B）＋TRACKS TR-BATTLE 概要行 ⓪ R168 段（BLOBFILE 同法、行头插式 newest-first 沿守、CR 恰 1 守恒）＋本节（BLOBFILE 同法、台账纯 LF）＋任务记录 .zcode/plans/battle-q8b-ev3-20261207.md（工作树直列）。
- 号位史＝开工（HEAD=87d87cb1 末节 R166）初认 R167，班中 R167（BLIGHT-W3 d9025477）先落保号，本窗让号实取 R168（blob 构造前重读 HEAD=d9025477 末节=167 核定；认领未落任何提交＝让号干净）；他窗在途件（timer-w3/hud-ev7/fhdrv-ev2 的 crates 与共享文档工作树改动）零触碰零卷入。全量未跑（多窗口令 2026-12-05）。
## R169（2026-12-08 TIMER-W3 对局线纯消费写码窗：E-0231 消费注记＝增补（TIMER-EV2，R165）落码契约五件消费＝供给包装对位＋fire 收集实现契约＋分层钟公式四件＋soft_add 三面差异向量＋登记键值承载；零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID）

- **①供给包装对位（契约 1）**＝`tick_consumers` va/模块头注记精化：FUN_6f0325c0 步进微壳锚
  新增（FN_TIMER_STEP_MICRO）；FUN_6f02efc0=宿主B 常规档步进（edx=[族+0x40]=堆0、ecx=&dt
  透传）、FUN_6f02eef0=**宿主A 分层档步进**（ecx=&[0x6fbb82d4] 常量 dt、while 回环——旧读
  「到期批处理」精化）、DAT_FAMILY_LIST_B=常量 dt 源（旧读「族列表头 B」精化）＝TIMER-EV2
  ①字节级注记落档；`step_family` doc 对位＝引擎 dt=调用方显式参（微壳透传），**产品「dt=
  值源刷新差分」＝产品供给规则确认非引擎算子**；TimerFamilyState doc=[族+0x40]/[+0x44] 堆
  对象指针精化（0x54 堆0/堆1——TIMER-ELAPSED-EV ②宿主语义落堆对象非推翻，产品平铺承载
  注记沿守）。
- **②fire 收集实现契约（契约 2）**＝`collect_and_fire` 收割体重构＝FUN_6f035100 全形：
  弹根循环比较基=**进入快照（推进支=值源／空转支=cand）**——TIMER-W2「fire 收集阈值两支
  同=值源」e0231.md:187 旧读退役（TIMER-EV2 ②弹出成员归属定谳：「空转支 fire 晚一步进
  增量」差异面证否）；每弹即时 fire_one＋同循环重装填＝重臂/延展可同收割重弹（引擎 fire
  体回调内重装填同形——分层延展子节点同收割重弹实测落码）；收尾快照恢复＋尾写沿守（收割
  窗内 now_040 不回写）；**泛形周期重臂 due=soft_add(旧 due, node+8)**（emu E6＝19.5=
  9.5+10.0 位级——「threshold+period」旧形退役＝周期 due 链精确累加不漂移）；平局=序号
  沿守（`insert`＝FUN_6f032650 ucomiss+序号 sbb 同形注记）；**handler 执行窗堆钟=被弹
  节点 due**＝runtime `on_game_tick` per-fire now_040 等位＋窗后恢复步进尾值（emu E3＝
  fire 窗堆钟 9.5/9.9、尾=快照 10.0 恢复）——TIMER-W2 ③「读数差定谳」消费闭合（handler
  内 TimerGetElapsed 族钟读数基=精确 due＝位级测试钉 0x3D4CCCCD）；FUN_6f034f90 重基体
  data[0] 值域沿留＝不建模；建模面登记＝handler 内新注册节点不参与同收割重弹（产品收集
  先于执行的架构面沿留注记）。
- **③分层钟公式四件（契约 3）**＝TimerNode.tier 链态（`TimerTierChain`：word[+0x14] 层数基
  ／word[+0x16] 剩余层／[Ext+0x18] 档余量 soft_fmod(timeout,120)／旗 bit4 armed；单源定义
  在 tick_consumers＝#[path] 双编译域可见面）＋**注册装填**＝`timer_start_e0231`
  extended_channel 参：Extended 通道（TimerStart→FUN_6f0430d0）N=soft_f32_to_i32(timeout)/
  120（idiv 形 word 截断）≠0→tier 装填＋**due=soft_add(堆钟,120.0)＝档位翻转点（非堆钟+
  timeout）**＋period(+8)=120.0；N==0→due=soft_add(堆钟,timeout)（0x6f0430d0∈FUN_6f0529d0
  调用方全域＝软加）；触发器通道沿旧面（FUN_6f25cce0 注册算术本窗证据未及＝不猜）＋emu
  E2b 装填等位测试（timeout=250/堆钟=100→due=220、period=120、N=2、mod=fmod 核）＋
  **slot4/slot6 分层公式法**＝TimerExtRecord.slot4_elapsed_layered（N×120.0f+mod＝
  int_to_f32→soft_mul→soft_add 三层流水线；emu E2=250.0 bits 0x437A0000）/
  slot6_remaining_layered（(N−1)×120.0f+(due−堆钟)+mod；emu E2=280.0 bits 0x438C0000；
  word16==0→尾臂基类 due−堆钟沿守＝timer_elapsed_e0231 分层分派）＋**fire 体延展实站**
  ＝fire_one 分层状态机（slot3 0x6f043b70 形）：armed 节点 word[+0x16] add si=0xffff 逐层
  递减→≠0 层间翻转（tier_flip 报告＝无 9828 写无分发无 handler；泛形重臂 due+=120）→
  ==0 末层延展子节点（amount=mod；mod==0→eps 钳 [0x6fb59394] 值域沿留＝产品承载 0.0
  登记面；同 seq 沿承＝target 映射传递注记；引擎 [族+0x50]++ 新 seq＝等位注记）due=
  soft_add(due,amount) 同收割重弹＋旧节点 freed（`or 0x10000` 撤旧→free 形）；延展后实
  fire＝分发面：periodic→word16←word14 重装+bit4+重插 due=堆钟+120（链循环）；非周期→
  FUN_6f0434f0 撤布防 face free；链行为向量测试＝tier 翻转无分发（hits 保持 0）→延展子
  节点同收割重弹→实 fire 恰一次（hits=1）——**FUN_6f043260 堆内重插原语（新 due=堆钟+
  第3参、无 word[+0x16] 操作）勘正候选落码对合**；R144 沿留「word[+0x38]≠0 位级」消费
  对齐＝CTimerWar3+0x38 即 Extended word[+0x14]（TIMER-ELAPSED-EV 勘误二；产品分层字段
  承载）。
- **④soft_add 三面差异向量（契约 4）**＝产品 soft_addsub **零改动**（FUN_6f0529d0 全域
  标定消费核对面：ea==0→return 对侧位型分支天然序不对称／25 位符号有效数窗截断天然
  1ulp／指数进位饱和=NaN 形——三面已复刻）＋测试钉 soft_add_global_faces_e0231（emu E1
  位级：+0+−0=−0／−0+0=+0／−0+−0=−0／0.1+0.2=0x3E999999（IEEE 9A）／FLT_MAX×2=
  0x7FFFFFFF（IEEE +inf）／5.25+1.0=6.25／序换=−2／2.5−2.5=+0.0／1+1e-45 吞噬=1.0）。
- **⑤登记键值承载（契约 5）**＝ExpiredTimerRegistration.expiry_value_01c **Option<f32>→
  Option<u32>=Some(TIMER_SELF_SUBSCRIPTION_KEY_E0231)=0x80204**（emu E2b 真跑位级
  0x00080204＝TimerStart 通道事件键——TIMER-ELAPSED-EV T5「到期值任钉」读法勘正落定
  ＝TIMER-EV2 ④⑤；结构 doc 精化）；写站=execute_family1_fire FireTarget::Timer 分支实
  fire（**档位翻转早退 0x6f043cee 无此写＝tier_flip 抑制**；延展子节点实 fire 正常写）。
- **勘误波及面**（同域期望按证据翻面，逐处引用 emu 钉）：空转支弹出基=cand 使 fire 帧距
  按 chasing 形平移——jass 四测（periodic r2 零 fire/r3 两 fire 序翻转 [t1,t2]/hits 终值
  3→2、timer_start_fires 单发推迟一帧、gate_pause 902 节点帧 0.62→1.2、expired 登记帧
  0.06→0.09）＋trigger_journal 三测（journal_full_chain 到期帧 0.05→0.12、replay 带
  0.06/0.07→0.10〔0.08 帧差 1ulp 未过 H 门＝当轮修实录；A#2 同收割链排空如实钉：堆序
  A→H→A hits 13〕、gate_pause 放行帧 0.5→0.6）＋tick_runtime 两测重臂钉 4.0/2.075→
  3.0/2.0（emu E6 形）；**save_restore 锁步精确升级**＝TIMER-W2「fire 阈值=值源故偏移不
  影响行为」登记面前提被 TIMER-EV2 ②（弹出基=cand）证伪（实测 A 侧 10 fire/B 侧 6 fire
  分裂）→`last_refresh_048` 差分供给暂态随存档承载（TimerFamilyFace 加 Option<f32> byte
  存在旗+float；TimerNodeFace 加 TimerTierFace tier 链态 wire 面——**产品自建观测面非
  引擎字段＝TIMER-EV2 ⑨「引擎 LoadGame 族钟不入序列」定谳沿注**）＝恢复侧 cand 轨迹与
  连续侧全同→族钟偏移「有界 ≤0.2」断言升级为逐位相等（booty 锁步 10/10 fire 全同）。
- **验证（聚焦口径）**：jass_tick_exec_e0211_e0231 **30/30**（23 既有沿守/翻面＋7 新测：
  supply 锚/收割 E3 等位〔含 9.9f 位型 0x411E6666 钉〕/执行窗时钟/周期重臂 E6/空转支基/
  分层钟四件/soft_add 三面）＋同域六套件（trigger_journal 5／tick_runtime 33／save_restore
  8／battle_fmod 9／AI G12 11／worldclock 13）＋lib 内嵌 938/938＝**八组 1047 测 0 红
  EXIT=0**；cargo check -p war3 --all-targets EXIT=0（主目录 HUD-W7 破坏前＋iso 树双跑）；
  rustfmt 十三触及件（三 CRLF 工作树件 runtime.rs／player_trig_geom_natives.rs／
  trigger_journal 测试——格式化后行尾恢复，`git ls-files --eol` 终检 w/ 形不变；fmt 后
  八组复跑同 1047/0）。验证环境＝**隔离树**（`git archive HEAD=428c1f97`＋本窗十三件叠加、
  独立 target、testdata Junction）——主目录班中他窗（HUD-W7 game_hud 中途态）挡共享 lib
  编译（R142/SAVELD-W2 先例）；主目录工作树 docs/evidence/e0231.md 被中途翻 CRLF（内容
  EOL 归一等值＝编辑器伪影非窗写）＝本窗直列追加时以 HEAD 字节基重写修复（纯 LF 保持）。
  开工 HEAD=87d87cb1（台账末节 R166）→班中 BLIGHT-W3 落 R167、Q8B-EV3 落 R168、HEAD
  前移 428c1f97；`git diff 87d87cb1..HEAD -- 本窗文件面`＝空（零他窗牵动）。**全量未跑
  （多窗口令 2026-12-05）**。
- **沿留**＝[堆+0x48] 值源维护链（间接寻址域）／[族+0x60] bit6 置站／FUN_6f034f90
  data[0] 值域与 sift 链 1ulp（0x6f031fc0 余段）／slot3 fire 体 FUN_6f0434f0 撤布防深体／
  0x6f043cac 体级／宿主A/B 上游（世界帧驱动侧供给链）／0x6fbb82d4 运行期写方／FloatMini
  句柄域宿主链／LoadGame 恢复真链（运行期域）／0x6f036d80 四微壳 setter vt 槽归属／
  0x6fb59394 eps 值域（延展 mod==0 钳）；建模面登记＝handler 内新注册节点不参与同收割
  重弹／延展子节点 seq 沿承／触发器通道注册算术沿旧面／恢复侧 resume_timer 分层字段沿守。

## R170（2026-12-08 HUD-W7 对局线纯消费写码窗：E-0333 消费注记八＝增补（HUD-EV6，R164）落码契约 F1–F5 五件消费＝变换 ctx 真转录＋派发链＋四成本核＋'AUnP' 施加臂＋种族域/皮肤域；零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID）

- **目标与范围**：逐件消费 `docs/evidence/e0333.md`「增补（HUD-EV6，R164，4574cfc7）」交付的落码契约 **F1–F5**（五件全量）；此前 EV5→R156（HUD-W6）已消费 K11/E4/E6 面沿守不重做。R164 沿留（Draw 执行台化/孤儿进入面等）＝取证域沿留不属本窗。验收＝e0333g 摘要 §2/§4/§5/§6/§7。
- **证据与转录辅助**：主锚＝e0333.md 增补（HUD-EV6）节＋`evidence/summaries/e0333g-hud-ev6-static.txt`（sha256 04083f2a…0e19504 双跑同哈希）＋probe_e0333g_hud_ev6_static.py；查库命中即引＝e0333 全档（EV3 Q4/EV5 A–H/消费注记七）＋E-0303（FUN_6f0d0a80）＋E-0300 增补八/E-0268（FUN_6f1ab770）＋E-0271/E-0216/E-0328（'AUnP' K-6）＋E-0239/E-0231（AGILE/6f0308c0）＋E-0308（FindAbility）＋E-0209＋E-0183＋E-0147/E-0134/E-0124＋E-0244＋E-0094＋E-0255（零重复取证、零新 job）。转录辅助＝`.local/hud-w7/` 零桥 capstone 直读 Game.dll（sha256 e04d1716… 开工核，纯只读）已登记 E-ID 覆盖的 25 体：条数与登记摘要逐函数对拍全一致（34/109/371/17/19/58/308/14/111/117/82/31/106/56/46/163/75/4/8/8/44/46/235/64/6）；伴随 16 调用元组机械解析器抽取＋棋盘符号断言 16/16＋整数域 adj×M=det·I 精确对拍；近路七种子 16B 直读 xyz 与登记三元组逐表一致（地址=登记 NEAR_SEED_VA）。
- **①F1 变换 ctx（E5/EV5 未决③闭合）**＝`game_hud/minimap/transform_ctx.rs`（新）：六项式助手 `FUN_6f1ad140`＝9 栈参**行主序 3×3 行列式**引擎累加序 f32 逐步（六正负项 (s1s5s6+s0s4s8+s2s3s7)−(s2s4s6+s1s3s8+s0s5s7)；第 9 槽参与运算）；引擎 det `FUN_6f1ad1e0`＝`ctx[0]·m00−ctx[1]·m01−ctx[3]·m02`（缺 `+ctx[2]·m02`/`−ctx[3]·m03` 项＝引擎自身公式照录＝怪癖注记，一般≠真行列式；三组 9 实参铺栈序逐站核＝删第 0 行第 j 列余子式行主序元组）；伴随 `FUN_6f1ac280`＝16 元组机械表（out[k]=(−1)^{r+c}·det3(元组[k])＝经典伴随 adj=cofactorᵀ 线性序；第二栈参透明转发 FUN_6f1abac0＝ret 4 不清栈协议注记）；求逆 `FUN_6f1ad3f0`＝伴随×(1.0/k)；标量拷贝 `FUN_6f1abac0`；expand `FUN_6f0d0a80`＝E-0303 式逐 dword 复核；mul `FUN_6f1ab770`＝E-0300/E-0268 在档行主序左结合（callee 在档不在五体）；核 `FUN_6f1abb40`＝`out_r=Σ_c ctx[r+4c]·v_c`（EV5 H③ 列主序读法逐站复核）；头段四体序 `build_ctx`＝expand(ctx12)→mul(cam,E)→det→inverse（cam=16 浮行主序、`[cam+0x3c]`=[3][3] 与既有门一致）；**种子修面**＝近路七种子 w=1.0（16B 直读）＋远路八种子四分量 (±t1,±t1,−t1,±t1)×4/(±t2,±t2,−t2,±t2)×4（头段 0x6f0d25d6..0x6f0d27eb 逐站构造序）＝**勘误候选 K15②**（EV3 Q4 三元组读法「前四 z=+t1、后四 z=−t2」xyz 取号与 w 槽语义均与 listing 不符；产品旧 `viewport_poly::far_seeds` 三分量面修指针登记、真转录在 `transform_ctx::far_seeds_v4`）；`viewport_poly` 证据洞闭合注记（FnMut 面沿守）。
- **②F2 派发链（EV5 未决①「u,v 产生方」闭合）**＝`game_hud/minimap/dispatch.rs`（新）：vt 0x6f99244c 槽族表（slot4=fire 薄壳 FUN_6f0991f0 `[evt+0xc]=this` 尾跳 FUN_6f0562e0＝named 沿留；slot10/12/13；slot14/15/16 vt-only dword 引用各恰 1；slot17-23 thunk 族；slot11=Update 体址未钉＝显式缺项）；按下体 FUN_6f3a2e10 106 条全站决策链（基体先行→钮门 `[evt+0x14]&[+0x608]`→捕获 `[+0x60c]`→观察者门 0x10064→第二掩码 `[+0x604]`→CGameUI 三连门→u,v 直读 `[evt+0x24]/[evt+0x28]` 经 M(+0x72c) 换算（与既有 `uv_to_world` 三项式逐站一致）→ClickEvent ctor+体四站（+0x1c/+0x20/+0x24 栈残显式）→vt 槽4 fire→返 1 解捕获）；路由器 FUN_6f3a0920 六码表（注册站 0x6f98bf1c；0x10064→6f3a4aa0/0x1a0064→6f3a5df0/0x1a0065→6f3a0fa0/缺省→6f3a0250/0x40060064→6f3a1f00/0x1a0068→6f3a6ac0）；归一化站 FUN_6f0a19d0（自命中门/u,v 式 y 侧 +0x12c/+0x134 新钉消费/链门返值不读注记/ret 0x10）；世界换算 FUN_6f18fd70 163 条全解码＝恒等→投影/相机复合（named 沿留）→FUN_6f0d2370（F1 真转录接入）→双段边插值 `out1=lerp(lerp(v0,v1,v),lerp(v3,v2,v),u)`、`out2=lerp(lerp(v4,v5,v),lerp(v7,v6,v),u)`（(b−a)·t+a f32 三步）；宿主 FUN_6f366950 门链 outcome 模型（宽/高门 ucomiss+lahf 位级＝==0 即拒、无序落穿 y 阈 jae 拒＝outcome 等价注记；y<[0x6f98e000]=0.577；FUN_6f3655d0 1403 条＝沿留边界）。
- **③F3 成本槽（EV5 未决⑤承载＋K13 翻面）**＝`game_hud/resources/command_bar.rs`（新）：接收者 `[button+0x190]` CCommandBar＋成本槽 +0x58c/90/94/98（直写站全 imm 初值形＝构造域承载）；**成本实参序字节级＝(+0x594,+0x58c,+0x590,+0x598)**；四成本核 FUN_6f3aea90 111 条（行1 NULL 全跳仅尾段；旗参≠0⇒vt+0x78；渲染1 [tip+0x128]←行1；逐成本非零⇒"%d" 格式化→渲染 [tip+0x130+4·运行计数]（游标打包）→旗 +0x164/+0x168/+0x16c/+0x170 直写 1、零⇒直写 0；尾调 vt+0x6c＋尾段体 ret 0x1c）；包装 FUN_6f3aec00 31 条（行1 门→自跑 prep→行3 串门 [tip+0x180]/[+0x184]→核旗参恒 0）；bar 分发 FUN_6f3b5010 117 条（双 getter 支 [button+0x1b4]∧[CGameUI+0x1d0]；mode==2 静；mode1 四成本 uber 经包装/普通直调核旗参 1；mode0 三成本既有行集链；尾写 [button+0x188]=2/1＋[tip+0x90]=1＋vt+0x68 显）；**K13 翻面**＝push 面 FUN_6f3ac790（14 行）＋FUN_6f3b5010（14 行含 +0x594）、FUN_6f3ac2c0 本体零槽行（产品无旧读法残留，新面即勘正归属）。
- **④F4 'AUnP'（EV5 未决⑥落码域）**＝`tech_upgrade.rs`：施加臂 FUN_6f471b90 64 条体级（ecx=unit→FindAbility(unit,'AUnP',0,0,1,1)→FUN_6f57b710 期望 tag→记录 vt+0x1c 实 tag→FUN_6f02fbf0 类型门→引用 inc→vt+0x2fc 施加→引用 dec 归零析构 vt+0）；AGILE 类型树＝父 'AInP'（0x41496e50）＋查询壳 FUN_6f58c430（父句柄槽 0x6fbea8b4→FUN_6f0308c0 节点查询）＋'AInP' .text 站恰 3＋'AUnP' 非 .text 镜像=0（标签经类型节点运行期建＝数据面沿留）；K-6 钳位沿守。
- **⑤F5 种族域/皮肤域（E-0209 沿留③④）**＝`player_race.rs`（新，lib 注册）：12 槽种族重算 FUN_6f1cc390 44 条（清 [+0x260]→观察格门 FUN_6f039860([+0xf0])≠0⇒位机 `[+0x25c]=(bits&0x40)|1`（bit0 置/bit6 保留/余位清）→masked=bits&~0x40→bit5 随机支＝(rng>>30)+1∈{1..4}／查表支 0x6f965bd8/bdc 5×8B 命中写值不中保持 0；表内容/RNG＝显式输入）；动态写面 FUN_6f354240@0x6f354305（接收者=槽记录铁证）；选择器 FUN_6f1cc520（[+0x28 u16]→[+0x260]→值−1≤4 跳转表 0x6f1cc570 五臂→皮肤名槽 0x6f965e98/a0/a4/b0/b8（显式输入）→缺省 Human→SetActiveSkin）；slot5 apply FUN_6f1c58b0 235 条站级相位模型（读带 21 项全序（原语族 named 沿留）→体中选择器→CGameUI 观察槽→双事件 0x1788/0x178a（Storm!401 0xcB 惰建、全局 0x6fbe4224/4368、载荷 3/0）→[CGameUI+0x28c]=0→版本门 0x177e/0x1182/0x11dc→[+0x32c]=1）；皮肤域补全＝assetreg.rs §⑧（**0x6fbe5da4 查询宿主全局新钉**＋门壳 FUN_6f323b70/getter FUN_6f323b90＋**E-0147「以新宿主+名」语义勘正翻面**＝ecx 仅作查询名实参、查询宿主恒全局）。
- **勘误候选 K15（两则，归归属窗裁决）**＝①EV6 §A 助手六项式下标串与「第 9 槽未读」与字节 listing 不符（＝9 实参行主序 det3、s8 参与运算）；②EV3 Q4 远路种子三元组读法与 listing 不符（＝四分量、w=±t1/±t2、xyz 取号相反）。
- **有意口径**＝种族键值表/皮肤名指针/RNG/观察格门/两复合产物＝显式输入（.data 运行期域）；det x87 尾单舍入注记沿留；中心分发核/命令卡总控/读带原语族等＝依赖接口沿留；FUN_6f0d3370 静态孤儿＝R164 沿留不落码；cam 窄面 13 元恒等补全承载（全 16 元直供走 build_ctx）。
- **验证**＝新套件 `battle_hud_e0333g` **21/21**（EV6 摘要 LF sha256 身份钉＋§2/§4/§5/§6/§7 机械解析钉＋F1 整数精确对拍＋F2 六码表逐码对拍摘要抽取＋行为向量；首跑 14 过 7 红自纠六则＝测试侧数学/解析修正＋产品 ROUTES 表 0x1a0064 分组误写同修，实录任务记录）＋同域 22 套件全绿 EXIT=0（battle_hud_e0333 28/b 12/b_pins 0/c 16/d 18/e 15/f 12/game_hud_session_e0255 6/battle_misc_ui_flow_e0328 32/assetreg_e0157 6/e0159 11/e0160 8/assetflow_e0157 9/game_hud_e0209 8/mousehit_e0244 4/frameui_e0216 6/slotquad_e0222 2/texture_e0223 9/game_hud_render_e0209 2/world_e0209 3/render_frame3d 11/hudframes_e0209 13）＋lib `game_hud::`/`minimap::` 19/19＋`cargo check -p war3 --all-targets` EXIT=0（触及件零新警告）＋rustfmt 十一触及件幂等（新件 LF、既有 CRLF 三件保持）。LNK1104 三次＝`--no-run` 循环一轮收敛。**全量未跑（多窗口令 2026-12-05）**；fontraster 门内套件未触及（零 font 域改动）。
- **账目**＝docs/evidence/e0333.md 消费注记八＋EVIDENCE E-0333 行开发 token＋TRACKS TR-BATTLE 概要行 ⓪ R170 段＋台账 R170 节（四件共享文档 BLOBFILE 自 HEAD=3668cb06 字节构造、锚唯一预验、CR 恰 1 守恒；工作树共享件零触碰＝他窗在途段保留）＋任务记录 `.zcode/plans/battle-hud-w7-20261207.md`（工作树直列）。号位史＝开工（HEAD=87d87cb1 末节 R166）初认 R167，班中 R167（BLIGHT-W3 d9025477）/R168（Q8B-EV3 e277281a）/R169（TIMER-W3 3668cb06）三窗相继先落保号，本窗让号实取 R170（blob 构造前重读 HEAD=3668cb06 末节=169 核定；认领未落任何提交＝让号干净）；他窗在途件（menuflow/mpq/ai/unit_anim/glue-evtrt/e0333.md 在途段/台账陈旧基）零触碰零卷入。
- **沿留**＝Draw 执行台化 837 条 emu 专项窗／FUN_6f0d3370 孤儿运行期进入面／成本槽块拷贝域与 lea 形非 HUD 域宿主归属／'AUnP' 记录创建原语逐站（能力域取证窗）／FUN_6f09ba20 基体→子帧槽14 逐槽调用形／宿主矩形屏上锚代码站／FUN_6f3655d0 深体／K12–K15 归属窗裁决；种族键值表与皮肤名指针运行期值（显式输入域）；det x87 尾位型差；slot5 apply 读带原语族深体。全量未跑（多窗口令 2026-12-05）。
## R171 FHDRV-EV2 帧驱动沿留六件定谳（E-0313 增补（FHDRV-EV2））

消费注记八（FHDRV-W，R161）沿留六件一次铺满定谳（纯取证零 REA job、零 War3.exe 启动/attach、零运行期探针、零 crates/ 触碰、零新 E-ID；全程零桥 Capstone 纯字节读＋在库 raw/摘要消费）。探针 `evidence/parsers/probe_e0313g_fhdrv_ev2_static.py`（sha256 `10c11da8…5e99eef`）→摘要 `evidence/summaries/e0313g-fhdrv-ev2-static.txt`（97,938 B，494/494，双跑同哈希 `8d44addf…17424`；裸跑 stdout＝文件＋尾空行机械差）。查库命中即引＝e94a raw items[7]（FUN_6f099210 伪码 5,323 B＝走查体机械锚）＋e0216 事实①②＋e0295 事实①③＋e0304 事实㉝㉞㉛㉜＋e0059 事实②＋e0094 事实③＋e0335 Q1＋e0335c Q2＋e0268 §B＋e0233 事实④＋EV5 §A/§C＋EV6 §A/§D/§5/§7（零重复取证）。

- **①走查容器槽体六件**：vt 0x6f98dcd0 槽值＝slot9 FUN_6f099210/slot10 FUN_6f3683f0/slot11 FUN_6f368480/slot12 FUN_6f3681c0/slot13 FUN_6f0a2270/slot30(+0x78)=0x6f09bab0/slot46(+0xb8)=FUN_6f0a20f0/slot47(+0xbc)=FUN_6f0a1f80/slot48(+0xc0)=0x6f09b940——**slot12＝逐帧层发射体**（体 [0x6f3681c0,0x6f3683e8) 552 B）：头段 FUN_6f185450(edx=0)×3 对 [+0x338]/[+0x33c]/[+0x354]（昼/夜/天空模型记录复位）＋[+0x664]/[+0x660]=−1＋[+0x300]≠−1→FUN_6f76f550(edx=1)；21 处 FUN_6f363020 调用站全在体界（E8 全 .text 恰 21），发射序逐站字节＝0（[+0x358]/[+0x354]/[+0x35c] 三门）→1→13→FUN_6f139800 冲刷→19→9→2→3→8→[+0x324≠0]17→14→5→10→[+0x300≠−1:FUN_6f3621e0(1)＋12]→11→冲刷→[+0x300≠−1:FUN_6f3621e0(0)]→4→7→6→20→[edi==0]15→18→21＝**e0268 §B 序逐站证实**（含层 4、发射集不含 0x10——层 16 跳表臂存在但发射序永不推送）；e0335 Q1「slot12＝光标刷新·21 kind 集（含 0x10 缺 4）」＝笔误面勘误；尾段 [+0x664]≠−1→FUN_6f0a2800(eax,eax)＋复位——**slot13＝环境效果还原体**（体 [0x6f0a2270,0x6f0a22aa) 58 B）：[+0x158]>0（回落 [+0x14c]>0）门→FUN_6f0a1480(4)=0→FUN_6f0a2800(this,0,0)＋FUN_6f0a2840(this,0,0)；e0304 事实㉛「尾 0x6f0a22a8」＝返回地址形站级勘误（真站 0x6f0a2298/0x6f0a22a3）——slot46/47＝基体零覆写（e0295 事实③语义维持＋体入档；+0xb0 站＝slot46 0x6f0a222c 整 dword 回存/slot47 0x6f0a1ff2 or bit3＋0x6f0a202f 回存）——**slot48＝xor eax,eax; ret 4 空桩**（e0059 字节坐实；走查翻转臂 vt+0xc0 调用对本类 no-op）——**slot30＝单字节 ret 空桩**（0x6f09ba90/0x6f09baa0/0x6f09bab0/0x6f09bac0 16B 对齐 ret 桩族；走查尾 latch 置位后 call [eax+0x78] 站 0x6f0995f0 对本类空调用＝消费注记八「槽 30 注册」定谳）——bit4(0x10) 写方两 helper＝焦点安装臂（0x6f09bb16 or 0x10＋FUN_6f09c170＝e0059 槽25）／焦点释放臂（0x6f09b991 and 0xef＋FUN_6f09bf80＝槽26）。
- **②旗域 &3/&4/&8 写方**：[reg+disp32 0xb0] 全编码形写站普查 239 站（逐站容器分类在档）；走查族体内恰 4＝walk 体 latch 回存 0x6f0995e8（前置尾窗 0x6f0995d9..0x6f0995f3＝mov eax,[edi+0xb0]; test al,0x20; jne; or eax,0x20; mov [edi+0xb0],eax; call [eax+0x78] 全序）＋slot46 体 0x6f0a222c＋slot47 体 0x6f0a1ff2/0x6f0a202f；位面勘误候选＝e0059「槽46/47 写位2/位3」byte 级相容形（or-bit3＋整 dword 回存；位 2 未见独立 imm 站）、**「槽52/53 写 +0xb0 位0」体界内零站（byte 级未证实）**；门读面维持（入口 (&3)==0∨(&0x20)==0／主门 &4∧&8／复门 &3==0）；绝对面 [单例+0xb0]/[单例+0xc] 直写站＝0。
- **③取值链交换块与剪裁推弹**：交换块三组＝(a) 翻转位 param_1[0xb]（源 in_ECX[3]（+0xc）bit3）＋基 A 全局对 DAT_6fbb9dfc/e00 ↔ 零初局部两站交换（换入 0x6f0992d5/0x6f0992db、还原 0x6f0995ca/0x6f0995d0＝该两全局全镜像恰写站；slot48 空桩下净效果＝保存/还原）；(b) 边界矩形 A（帧数据 [2..5]）↔ 局部双向（slot46 返非零）；(c) 内衬矩形 B（帧数据 [6..9]）↔ 局部双向（slot47 返非零；槽 11 p3＝&帧数据[6]）——子链递归共用同一帧数据＝逐帧矩形自然传播（e0295 事实①对合）。剪裁推弹＝FUN_6f098690（全镜像恰 1 站＝0x6f099342）＋FUN_6f78a1d0（全镜像恰 2 站＝0x6f099377 推/0x6f099541 弹＝对称对）＋FUN_6f0e3980（全 .text 7 站；走查体内 2＝0x6f0993d7 推 (视口四值,1.0−u,1.0−v)/0x6f0995a6 弹 (视口四值,0,1.0f)＝栈装 [esp+0x14]=1.0f/[esp+0x10]=0 字节窗）——弹支非退化门（还原后 [2]<[4]∧≠∧[3]<[5]∧≠）；视口四值 DAT_6fbb9e28..34＝零直写方（BSS/间接域沿留）；FUN_6f098690/6f78a1d0 体＝依赖接口未逐。
- **④DAT_6fbb9e18 写方与块 dt 种子**：写站恰 6＝FUN_6f09be30 0x6f09bf10（movss 每刷新重算）＋五处 mov 0 清零站（0x6f0991da/0x6f09ca17〔渲染根 setter，e0335c 复验〕/0x6f09d352/0x6f09d36a/0x6f09d38c）；步长公式（字节窗 0x6f09be94..0x6f09bf10）＝1.0f〔[0x6f950d8c]〕÷float(帧时差 ms)（int 帧时差 movd→cvtdq2pd→符号修正表 0x6f9517c0→cvtpd2ps→divss；FPS 轨 DAT_6fbb9e1c＝1.0f÷x87 帧时差，ucomiss/lahf/test ah,0x44 NaN-零门）＝e0295「1/时长步减」字节化＝1/帧时差；**种子 DAT_6fbb9e14＝零直写方定谳**（全编码＋16B/qword 覆盖形 disp∈{9e08,9e0c,9e10} 皆 0 站＝BSS 零态）＝帧数据[1] 每刷新拷入 0.0、走查逐级递减为负＝归一化帧内分数（9e14 读站恰 1＝0x6f09be4e；9e18 读站恰 2＝0x6f09be7c＋0x6f099460）。
- **⑤根实例槽 9 派发与被走查实例身份**：call [reg+0x24] 全 .text 普查＝plain 459/sib 0/mod02 0（逐站解码验证＋容器分组全表在档；已知站＝0x6f09bf29 根派发〔FUN_6f09be30，eax=[0x6fbb9d88]，实参 &DAT_6fbb9dcc，e0304 事实㉝ 复钉〕＋0x6f09947a 走查子链；余 457 站＝各类自有 vt+0x24 派发，receiver 静态不可辨＝普查收口面）——**被走查实例身份定谳＝wf＝[DAT_6fbe6350+0x3bc]**：SetDayNightModels 0x6f1f4940 全体＝xor edx,edx; lea ecx,[edx+1]; call FUN_6f34f3a0(1,0)→test eax→**mov esi,[eax+0x3bc]**→FUN_6f0516f0×2→mov ecx,esi→FUN_6f366f10(this=wf,day,night)＝光照域全字段在 wf 上；FUN_6f34f3a0 真身＝创建/清除访问器（ecx=创建旗/edx=清除旗：单例==0∧ecx≠0→SMemAlloc(0x454,名@0x6f98c4f8,line 0x1aaf)→FUN_6f349fa0；edx≠0→单例←0；附带 eax=单例返回）＝EV4 §A「单例 getter」勘误候选——**EV4 §A 两裁决翻案**＝①光照域＝wf〔[CGameUI+0x3bc]〕非单例本体（EV2 F 节原读法恢复）；②「[CGameUI+0x3bc]＝事件监听管理器」让位 e0335「＝CWorldFrameWar3」（wf ctor 三站链 0x6f34a34b→[edi+0x3bc] @0x6f34a35a＋双 vt [this]=0x6f98dcd0/[this+0xb4]=0x6f98ddb8）；消费注记六「光照域归属勘正」相应反转——vt 0x6f98dcd0 全镜像 imm 恰 2 构造站（0x6f35effe∈FUN_6f35efb0/0x6f36031b∈FUN_6f3602f0；他节 0）；FUN_6f3602f0 唯一调用容器 FUN_6f361130 其 E8 调用方＝0＝第二实例构造通道静态不可达候选——渲染根 0x6fbb9d88 写站恰 2（0x6f09905b 条件清∈FUN_6f098f50 体＋0x6f09ca06 真置存∈setter 体同体兼清 9e18）＝e0216 事实②补全两站两体——wf 节点→父链插接站＝沿留（SMemAlloc(0x1c,名@0x6f98deb0) 族恰 4 站＝FUN_6f35efb0 三＋FUN_6f009410 一〔ecx=0x6fbe6394〕；[wf+0x16c] 存站 0x6f35f046；LAYERNODE 池 0x6fbb9e38/0x6fb66300 列表族与 [root+0x1c] 子链桥接体未逐）。
- **⑥p2→[+0x13c] 与 [+0x390] 接线（U-FH-4 定谳）**：走查派发实参字节窗（0x6f09942c..0x6f099446）＝lea eax,[esi+0x18]（p3=&帧数据[6]）→mov edx,[edi]; mov ecx,edi; push eax→sub esp,8; movss [esp+4],xmm0（p2＝[esi+4]=帧数据[1]）→movss xmm0,[esi]; movss [esp],xmm0（p1）→call [edx+0x2c]（p1/p2 值传 float 栈参、p3 指针）；帧宿主卸载 p1=[ebp+8]/p2=[ebp+0xc]/p3=[ebp+0x10]；施加体调用（0x6f368557..0x6f368577）＝movss xmm0,[ebp+0xc]→movss [esp+4],xmm0→movss [esp],xmm1→call FUN_6f0a2300（返 0→xor esi,esi→jmp 0x6f368a60 主支跳过＝EV5 §C 对合）；FUN_6f0a2300 存放＝movups xmm0,[ebp+0xc]→movss [esi+0x13c],xmm0（@0x6f0a2324）＋movdqu [esi+0x12c],xmm0（@0x6f0a2330，p3 16B）＝**链闭合＝帧数据[1]→槽 11 p2→帧宿主→施加体 param_2→[wf+0x13c]**；[+0x390]＝帧头两站维持＋**读站 0x6f36842c 归属勘误＝slot10（体界 [0x6f3683f0,0x6f368480)）非 slot12**（EV5 §C 勘误候选；slot10 全体窗入档＝世界拾取门面）；U-FH-4 定谳＝p2 源＝归一化帧分数非墙钟 dt、[+0x390]＝AsyncIdle 累计钟（帧头累加、slot10 门消费）、显式时间槽写站 0x6f3684f3 维持。
- **勘误/翻案清单（G 节，不改他档原文）**＝EV4 §A 双件翻案／EV5 §C 0x6f36842c 归属 slot10／e0304 事实㉛ 尾站返回地址形／e0335 Q1 slot12 真身＝层发射（kind 集笔误）／e0059 槽52/53 位0 未证实＋槽46/47 相容形／消费注记八 槽 30＝空桩／e0216 事实② 渲染根写方补全两站两体。
- **未决与沿留（H 节）**＝wf 节点→父链插接站（树挂接体）／帧数据[1] 负值域下游消费语义／FUN_6f098690·6f78a1d0 体／视口四值间接写方／FUN_6f3602f0·FUN_6f361130 通道可达性／FUN_6f009410·0x6fbe6394 域／0x6f09d3 清零站群容器体／FUN_6f098c20 帧时差测量体／slot12 内 FUN_6f3621e0·FUN_6f76f550·[+0x664] 槽语义／slot10 全体逐句。
- 验证＝探针 494/494 双跑同哈希；纯取证窗零测试面；全量未跑（多窗口令 2026-12-05）。号位史＝开工（HEAD=87d87cb1 末节 R166）初认 R167，班中暂停后复窗（R167 BLIGHT-W3/R168 Q8B-EV3/R169 TIMER-W3 3668cb0/R170 HUD-W7 bfe7f429 四窗相继先落保号），本窗两轮让号实取 R171（blob 构造前重读 HEAD=bfe7f429 末节=170 核定；认领未落任何提交＝让号干净）；他窗在途件（HUD-EV7 menuflow·game_hud·e0333 面等）零触碰零卷入。
## R172 HUD-EV7 HUD-EV6 沿留八件定谳（E-0333 增补（HUD-EV7）＝①Draw 837 条执行台化②FUN_6f0d3370 孤儿进入面③成本槽 lea 宿主归属④'AUnP' 创建原语逐站⑤基体→槽14 调用形⑥屏上锚⑦FUN_6f3655d0 深体⑧K12–K14 裁决）

- **认领**：本窗消费「增补（HUD-EV6，R164）」未决八件一次铺满（纯取证零 REA job、零 War3.exe 启动/attach、零运行期探针、零 crates/ 触碰、零新 E-ID；REA 桥开工判活＝热、全程未触）。文件面＝docs/evidence/e0333.md 增补（HUD-EV7）节＋probe/summary e0333h-hud-ev7-*。HUD-W7 消费注记八（R170）同驻 e0333.md 各守己段零触碰。
- **②FUN_6f0d3370**＝静态死码候选四通道完备：E8/E9＝0／全镜像 imm32＝0／.text 近基址窗 [0x6f0d3280,0x6f0d3370) imm32＝0／前体 FUN_6f0d3340 ret4 封口＋int3 填充；运行期计算寻址＝固有界（e0278 ④ 判据）。孪生对照＝FUN_6f0d3340 活（E8 恰 3 全在 FUN_6f39a680）。
- **③成本槽 lea 形八站**＝块拷贝域定谳：FUN_6f35efb0＝CWorldFrameWar3 ctor（vt 0x6f98dcd0 写站直证、唯一调用方 CGameUI ctor、+0x590 内嵌子对象链）；FUN_6f686430＝Data.h 0x8fc 类块析构体（四角块族 12B 步距；调用方 FUN_6f688250＝delete 包装）；FUN_6f693130＝命名块存读（'nbmmIcon'/'hideHeroBar'/'hideHeroMinimap'）；FUN_6f699570 薄壳；FUN_6f103d60/FUN_6f105930＝Agile 域内嵌池子对象 ctor；FUN_6f0faac0＝2 条 getter 零引用＝第二静态孤儿候选。定谳＝+0x58c..598 多类共享偏移、五宿主零成本槽语义。
- **④'AUnP' 创建原语逐站**＝①CRT init（.rdata 表 0x6f95002c→FUN_6f010c00：pool ctor 0xb4@0x6fbea8b8＋单例 [0x6fbea8b4]=vt 0x6fa175e4）→②boot 注册（FUN_6f58c430→FUN_6f0308c0 own='AUnP'/parent='AInP'；经 FUN_6f1c9460 137 条纯 call 带←FUN_6f1c1cb0/6f1ce5d0→FUN_6f4692b0→站 0x6f469571）→③工厂＝InstanceGenerator<CAbilityUpgradeInProgress>（RTTI 直证；三槽自取单例）→④create＝slot0→FUN_6f578ad0（池 0x6f04d150＋基 ctor FUN_6f3cb090＋记录 vt 0x6fa175f4＋FloatMini vt 0x6f96fd80@+0xa0＋0.0f@+0xa4＋清 0xa8）；slot1=销毁/slot2=回收；记录 vt slot7=FUN_6f57e900 tag getter（对合 FUN_6f471b90 [vt+0x1c]）；记录 vt 写站恰 2（create 体＋孪生置位体 FUN_6f556240 零 E8）。运行期 create 派发＝生成器虚调面沿留（BLIGHT-EV3 ⑧ 同形）。
- **⑤基体→槽14**＝FUN_6f09ba20＝5 条 slot4 转发 thunk；87 张虚表槽14 共享（CFrame 基 0x6f95a760）；thunk 带三形（纯转发/捕获覆盖 [0x6fbb9d84] cmovne/焦点链体 FUN_6f09b7e0）；覆写形＝基体先行返非零即出。运行期两进入形＝①单帧派发 FUN_6f09b490（282 条事件码泵）→FUN_6f09bb60（38 条：掩码门→捕获帧槽7(1)→焦点链 cmovne→push evt; call [vt+0x38]@0x6f09bbb6）②逐子帧树走查 FUN_6f0b8470→FUN_6f0b7fd0（85 条：[+0x8ac] 子帧数组×[+0x8b4] 计数环 call [child vt+0x38]@0x6f0b8073、返非零断＋焦点转移 [vt+0x60]）＝EV5 H① 树遍历通道闭合。
- **⑥屏上锚**＝负结论三通道（无代码锚站定谳）＋创建链全形：fdf 帧名注册表＝双映射 0x6fbb9d24(20)/0x6fbb9d4c(19)（CGameUI ctor FUN_6f349fa0 站 0x6f34a2f5/0x6f34a314 注册；条目={名,fn,0}×12B；'ResourceBarFrame'→FUN_6f348db0 表2[02]@0x6fb69828）；查找器 FUN_6f090e30/0x6f090e90（miss→缺省表 0x6fb66248 21 型）；实例化 FUN_6f090750→call eax→vt+0xdc；工厂 alloc 0x164→CResourceBar ctor。三通道＝①fdf 全文帧级无 Anchor（Anchor 恰 8 全在子模板）②实例化链零锚调用③锚原语 347 站/146 宿主普查栏体本体零锚站。栏体矩形＝根容器原点缺省面＋宽高；居中机制面＝缺省装载体锚语义沿留；产品宿主矩形＝显式输入维持。
- **⑦FUN_6f3655d0 深体**＝真体 [0x6f3655d0,0x6f36683a) 1191 条（ret 0x14）＋数据尾 212 条伪指令（4 项跳表 0x6f366840＋254B {0,1,3} 查表 0x6f366850、体内读站 0x6f366435→0x6f366439 四路派发）；头段（槽记录/选集容器＋七表惰初始化位族＋三色 0x6fbe6490/94/98）；几何段（sqrt/地面平面/钳）；网格查询族（6f0cacd0×6/6f0cac40×5/6f0caea0×6/6f36a930×3/6f36a9a0×4/迭代器 6f362680×6）＋计数门三＋vt tag getter call edx＋5 间接站＋结果装配 {1,2,3}＋ret 0x14；唯一调用方 FUN_6f366950（非自递归勘正）。**K16 勘误候选（e0335 L175 翻案）**＝「展开式求和环」＝0x03 数据数组伪指令。
- **⑧K12–K14 裁决**＝K12 成立（独立复算 3e13f98337a8dc7b＝e0333a 在档值；e0333d 头行笔误）；K13 成立（本体 0 槽行/3ac790 14 行复算＝越界伪锚确认）；K14 计数成立＋**实质负结论翻案**（29 站全列表在档；CFrame 域 FUN_6f09bb60/6f0b7fd0 恰经 call [reg+0x38] 形——EV6「UI 帧域」界排除 0x6f09 带致界置错）。
- **①Draw 执行台化**（uc_emu32 真字节全函数 30/30）＝全路径端到端 ret；调用序＝实测 73 项全序逐一相等（EV6 §3 钉序全含）；四角片段 12 浮位型精确（v0..3 裁剪环/v4..7 min/max 环、z=−1 直通体事实；模型 ±0.5·差积 12 浮全等）；alpha 脉冲 11 向量位型全等（T=2.0 八向量＋T=1.0 原像三向量＋复位站 0x6f3a3a5b 实证）；通道写站点全表（通道1 三写/通道2 四写含组色 0x6f3a3821 逐非空组）；门矩阵三门早退面实证；**pass1/pass2 真语义定谳（K17 勘误候选＝e0333 §Q2⑤「第二遍…z==0 的点」读法翻案）**＝[+0x2e4] 外置计数数组、点表=[+0x2FC+0x10g] 步距 0x10；pass1 门 [0x6fbe6584]==0→全绘且旗不置（pass2 全跳）／门≠0→绘 z==0 点（jnp→绘边 0x6f3a389e）、z≠0 置旗跳过（0x6f3a3896→0x6f3a3900 点环回边非断环）；旗置→pass2 重走 16 组仅绘 z≠0 点（jnp→跳边 0x6f3a3a13）。七组 fixture 全部实测对拍。
- **落码契约**＝G1 槽14 双进入形／G2 'AUnP' 创建链五站／G3 建帧链＋栏体矩形缺省面／G4 深体结构面／G5 Draw 执行台面（交纯消费写码窗）。
- **取证件**＝零桥探针 evidence/parsers/probe_e0333h_hud_ev7_static.py（202/202；首跑 176/14＋199/3 两轮自纠实录）→摘要 evidence/summaries/e0333h-hud-ev7-static.txt（27,874 B，sha256 b92597f23f07ad5abacec3d21d369a050371d7dfd0358d14312c14cdbeaf96c7）＋probe_e0333h_hud_ev7_emu.py（30/30；首跑 13/15 三轮测量驱动修正实录）→e0333h-hud-ev7-emu.txt（4,141 B，sha256 ebf464413d8369a866bf59aeeca12a313918ed1eec4fd85f19e82dff468f782a）双跑同哈希＋--check 一致；查库命中即引＝e0333 全档＋e0333a/d/e/f/g 摘要＋e0239＋e0211 增补S＋e0278＋e0094＋e0244＋e0335＋e0313 增补（FHDRV-EV2）＋E-0303/E-0300/E-0271/E-0314/E-0250（零重复取证）。号位注记＝K15 已由 HUD-W7（R170）占用，本窗候选顺延 K16/K17。
- **账目**＝docs/evidence/e0333.md 增补（HUD-EV7）节（工作树同步 HEAD 直列追加，纯 LF 保持）＋EVIDENCE E-0333 行增补 token（BLOBFILE 自 HEAD=47cd698c 字节构造、锚唯一预验、CR 守恒、token 段 48 字≤50）＋TRACKS TR-BATTLE 概要行 ⓪ R172 段（BLOBFILE 同法、行头插式 newest-first 沿守、锚「⓪ R171 FHDRV-EV2」唯一预验）＋台账 R172 节（BLOBFILE 同法、台账纯 LF、尾追加）＋任务记录 .zcode/plans/battle-hud-ev7-20261207.md（工作树直列）；号位史＝开工（HEAD=87d87cb1 末节 R166）初认 R167，暂停复窗后 R167（BLIGHT-W3 d9025477）/R168（Q8B-EV3 e277281a）/R169（TIMER-W3 3668cb06）/R170（HUD-W7 bfe7f429）/R171（FHDRV-EV2 47cd698c）五窗相继先落保号，本窗多轮让号实取 R172（blob 构造前重读 HEAD=47cd698c 末节=171 核定；认领未落任何提交＝让号干净）；他窗在途件（HUD-W7 后续/menuflow 等）零触碰零卷入。
- **沿留**＝缺省装载体 0x6fb66248 21 型对无 Anchor 帧锚语义（⑥居中机制面）／深体逐式语义与 254B 查表业务名（消费域窗）／FUN_6f0b8470 触发语境／Draw 尾段 FUN_6f771125 体（E-0255 沿留维持）／FUN_6f0faac0 消费面／'AUnP' 运行期 create 派发（生成器虚调面）／Data.h 0x8fc 类完整身份。全量未跑（多窗口令 2026-12-05）。
## R173 BLIGHT-EV4 消费注记五沿留八件＋GENERATOR_VT 退役读法域定谳（E-0278 增补（BLIGHT-EV4）＝①GEN-VT 生成器 vt 3 槽勘误候选②L1 [unit+0x5c] bit4＝'Acrg' 携带旗③L2 [+0x3c] 本地玩家白掩码④L3 '+w3a' 54 子 tag 全域⑤L4 通知族⑥L5 借出体 FUN_6f02f040⑦L6 四界 provenance⑧L7 FUN_6f473080 死码⑨L8 bit15 共用）

- **认领**：本窗消费「消费注记五（BLIGHT-W3，R167）」沿留八件＋任务书已知面 GENERATOR_VT 0x6f9adc98 退役读法注记域（纯取证零 REA job、零 War3.exe 启动/attach、零运行期探针、零 crates/ 触碰、零新 E-ID）。文件面＝docs/evidence/e0278.md 增补（BLIGHT-EV4）节＋probe/summary blight-ev4-*。
- **取证件**：零桥探针 evidence/parsers/probe_e0278_blight_ev4_static.py（23/23 PASS；首跑 18/22 四 FAIL 当轮自纠如实＝普查首版只扫 disp32 漏实测 disp8 形 F6 46 5C 10／注册桩无 55 8B EC 序言 find_entry 归并改站窗直解码／−1 臂实测 mov eax,0xffff／q vt slot17 实测 0x6f0f3350 包装体）→摘要 evidence/summaries/blight-ev4-static.txt（77,858 B，sha256 f2a206c4176c7cf5db537824a6710ca045379d16577f6b9be14f74f85dbff400）三跑同哈希 --check 一致；库引＝e0259/e0298/e0250/e0211 Z1＋增补Z/e0239 未决①②/e0231/e0253/e0308/E-0017/E-0115/e0257/e0328＋EV2 M 节＋EV3 ③④⑧ 锚——零重复取证。
- **①GEN-VT 定谳（勘误候选登记）**：生成器 vt 0x6f9adc98 实为 3 槽 {slot0 create 0x6f472c80／slot1 0x6f472b80＝destroy（[实例 vt+4] dispose＋FUN_6f472d80 分配器→FUN_6f04d1f0 池归还）／slot2 0x6f472a90＝池管理（FUN_6f04d0f0 tag 0x6fb9276c）}——生成器 COL 场 [0x6f9adc94]=0x6fa906c8／CEffectBlight COL 场 [0x6f9adca4]=0x6fa90670 双侧封界；EV3 摘要「slot3..19」表实为 CEffectBlight vt 区（30 槽 +0x00..+0x77，+0x78=0x6f9add20 类记录=FUN_6f472d70 getter 锚封界；五锚身份对合：+0x0c 消息门 0x6f473050／+0x1c 槽7 tag getter 0x6f472d90／+0x44 ref 走查 0x6f472a20／+0x48 写体 0x6f473110／+0x4c 读对偶 0x6f472f40）＝EV3「slot3..19」归属与 ⑧「slot11」注记勘误候选（旧证原文不改）；'AUnP' 生成器三槽形（R172 ④）跨域同构互证。
- **②L1 bit4＝'Acrg' 携带旗（机制级；SLK 语义名沿留）**：直接内存位操形全谱普查（disp8〔实测形 F6 46 5C 10〕＋disp32；imm 0x10/0xEF/0xFFFFFFEF）＝40 站/36 体——写站恰一对：置位体 FUN_6f4718c0（42 条：or bit0x10→0x6f46bca0 专工厂（E8 唯一调用者=本体）→[记录 vt+0x84] 初始化→FUN_6f46dd80 挂通知→'+agl' 0x2b61676c 门→[ctx+0x14/+0x18]→记录 {+0x6c,+0x70} 缺省双 −1；调用者 2 站 0x6f4fa5eb/0x6f5824d9）；清位体 FUN_6f46e570（8 条：FUN_6f57b380(0,0,1,1)=mov eax,0x41637267 'Acrg'→FUN_6f46f440 FindAbility→FUN_6f471160 摘除→and ~bit0x10；调用者 6 站）＝置/清协议与 'Acrg' 能力挂/摘配对；普查 find_entry 曾归并前体 FUN_6f46e440（体止 0x6f46e55d；真宿主=pack 区入口 FUN_6f46e570 push esi 形前 4B int3——true_host 前扫 CC 界修正，EV3 ③ 同坑再现如实）；键三常量 'Babr'(FUN_6f3f8360=0x42616272)/'Ablr'(FUN_6f3f7fb0=0x41626c72)/'Acrg'(FUN_6f57b380=0x41637267)＝引擎内建标记键（Game.dll 零 ASCII＝非数据驱动）；消费语义＝bit4 置 ⇒ blight 两建体实测臂计 0（FUN_6f030e80≠0∧bit4==0 始计 blighted）；38 测形读站分布（blight 两站/攻击查询 FUN_6f68abb0=e0257 库引/Agile 域两站=e0250g 库引）。
- **③L2 [+0x3c]＝本地玩家白掩码（库引闭合）**：e0259 字段表＋FUN_6f233df0 初始化器复钉（54 条：movzx word [0x6fbe4238+0x28]→call 0x6f1c3330→本机玩家记录；test [map+0x24],1→置位支 0xffff（u16 −1 全开）；观察支 call 0x6f039860(esi+0xf0)→≠0?0xfff（12 玩家域）:mov cl,[esi+0x30]→shl ax,cl）→store u16 [+0x3c]；[+0x3e]=联盟掩码 [player+0x2e0]／[+0x40] OR 累计——EV3「业务名未证」翻面闭合。
- **④L3 '+w3a'＝JASS/native 对象全域父 tag**：0x6f0219a0 体复钉；56 E8 调用站站窗直解码（push imm32@st−5→mov ecx,own→call 0x6f0308c0）完整桩形 54/56；子 tag 全集 54 枚＝'+' 族 28（+evt/+frc/+gam/+grp/+loc/+ord/+ply/+que/+qui/+qum/+rct/+snd/+tac/+tex/+tid/+tml/+tmr/+trg/+w3i/+Epr/+Wue/+Wup/+cst/+dlb/+dlg/+ldb/+mbi/+mdb）＋AI 6（AI-1/AI-U/AIcs/AIgp/AItr/AIts）＋B-Ro/CMsk/Cdet/Csha＋X 效果 6（XErc/XHbz/XIct/XOeq/XOre/Xbli）＋ally/bExp/ddmg/gcch/gccm/ghth/hdlr/scal/tcnd/uref＝脚本对象全域（trigger/timer/quest/sound/rect/loc/group/force/player/effect/boolexpr 全谱）；'w3a' 字面展开无字符串证据＝引擎内部命名登记（父='+aga'＝e0211 Z1 库引）。
- **⑤L4 通知族**：键三件＝常量 getter 2 条体；FUN_6f66ea60＝创建旗查询体（0x10000/0x80/0x8000000 三掩码站在体＝e0250 读法复钉；E8 144＋E9 1＝查询体族主力，e0240 沿留面闭合）；FUN_6f67ceb0=or [unit+0x20],0x40／FUN_6f67d180=and ~0x40 各 2 条共享尾 jmp 0x6f67fc20；FUN_6f3c5870＝'Ablr' 键能力建（66 条 SEH；头段 call 0x6f3f7fb0→call 0x6f0219f0 tag 节点解析＝e0239 同形；唯一调用者=同步体缺支 0x6f41da3c）；FUN_6f46dd80＝挂通知体 260 条（[ability+0x20] bit0x40 门→[vt+0x1e0]…；52 调用者）；FUN_6f471160＝摘除核 204 条（bit8 门→or bit8→订单队列走查…；211 调用者）；FUN_6f46f440=FindAbility 库引 E-0308（复验 937 站）；同步触发面＝宿主 0x6f64c990（E8 2 站 0x6f65362b/0x6f66ce67）：[ability vt+0x368] 门→FUN_6f66ef30 kind 选择器（返 1/2/3）→cmp kind,2→sete dl→FUN_6f41da10(ability,kind==2)→三臂 FUN_6f67ceb0——EV3 BUILD_SYNC_CALL_SITE 宿主面闭合。
- **⑥L5 借出函数 [mgr+0x10]＝FUN_6f02f040（库引闭合＋复钉）**：解析器全体 51 条（[0x6fbc5fb0] Ipse→+0x10 槽缺省 0x6f102450 被覆写装机 0x6f02f040＝e0239 未决①；体=[0x6fbb82bc] AGILE 表→hash [ebx+4] 经 FUN_6f17a710→桶链走查 {+4 hash,+0x18 tag}→miss 0x6f102450/hit FUN_6f03a760→FUN_6f03a170 自由链 pop vt=0x6f95288c q＝[q+0x10]=请求 tag＝e0211 增补Z 逐站复钉）；q vt 0x6f95288c 19 槽——slot17(+0x44)=0x6f0f3350 包装体（[q+0x50] 写→FUN_6f0f2f00→尾 call FUN_6f0f3470 发事件核@0x6f0f337a）＝e0239 未决②读法精化（虚槽宿主＋委托核两层，非勘误）；FUN_6f1012b0 30 条复钉（[mgr+0x10] call→edi=q→EDX≠0 vt+0xc→栈参≠0 vt+0x44→ret q；调用方取实例=[q+0x54]）＝借出链全链闭合；EV3「借出函数体静态不可达」注记翻面（函数体恒在镜像，BSS 装机值属运行期）。
- **⑦L6 四界 provenance 库引闭合**：FUN_6f724e60 全体恰 4× call FUN_6f7203e0（T(n)=128·(n−256)，e0250 同源库引）＋e0298 §326 分派器/§582 装载站——四界值＝地图运行期数据＝显式输入域沿守（产品 MapDomainRect 同源承载 R38/R43）；零新取证需求。
- **⑧L7 FUN_6f473080 死码定谳**：E8/E9/.text imm/全文件 imm 四通道全零（完备性论据同 EV3 ④；vt 表项属全文件 imm 通道＝无虚调入口）＝EV3「第二死码候选」升格定谳；体 19 条复钉（[实例 vt+4] dispose＋FUN_6f04d1f0 池归还＝E-0017/E-0115 库引）；FUN_6f473a10 四通道沿守复验全零；死码两候选 vt 带零出现。消费边界＝零消费零转录。
- **⑨L8 bit15＝玩家 15 位与渲染上传位共用（四站复钉）**：写通路 SetBlightLoc 0x6f1f3f80 u16 位移复钉（mov cl,[player+0x30]→shl dx,cl→movzx＝slot≥16 位移出=0——R152 位级库引）→bits0..15=玩家 0..15；清写 FUN_6f2334f0 AND 0x8000＝玩家 15 腐地不可经清路清除（怪癖登记）；噪点 FUN_6f2322b0 0x7fff 避让；上传 FUN_6f233dc0 mask=u16(+0x3c)|0x8000 强制＝渲染参与位——同槽三证＋避让第四证＝共用定谳；白掩码 0xfff 制下 bit15 仅由上传强制位呈现；FUN_6f770710 渲染消费深体沿留。
- **落码契约 C-B15..C-B23**（交纯消费写码窗）：C-B15 GEN-VT 注记勘正（vt 3 槽表＋CEffectBlight 30 槽身份表）；C-B16 L1 bit4 机制（三键常量表＋置清对站级＋gate bit4==0 形）；C-B17 L2 白掩码三臂式；C-B18 L3 '+w3a' 54 子 tag 表；C-B19 L4 通知族站级（键三件/66ea60 式/ceb0-d180 薄对+共享尾锚/3c5870 头段/46dd80/471160 门/同步宿主+66ef30）；C-B20 L5 借出链闭合注记；C-B21 L6 四界同源注记（零新代码）；C-B22 L7 死码定谳注记；C-B23 L8 bit15 共用常量登记。
- **号位史**＝开工（HEAD=c5520b9f 末节 R172）初认 R173；台账 blob 构造前重读 HEAD 末节终核（R171/R172 均班中他窗落库，认领未落任何提交＝保号）；他窗在途件（TIMER-EV3 crates 与共享文档工作树、HUD 残面）零触碰零卷入。全量未跑（多窗口令 2026-12-05；纯取证零 crates/ 无验证门）。
## R174（2026-12-08 FHDRV-EV3 对局线纯取证窗：E-0313 增补（FHDRV-EV3）＝增补（FHDRV-EV2，R171）§H 沿留十件定谳＝⑩slot10 逐句①wf 树挂接体②帧数据[1] 负值域下游③剪裁推弹三体④视口四值写方⑤第二构造通道⑥FUN_6f009410/0x6fbe6394 域⑦0x6f09d3 域⑧FUN_6f098c20⑨slot12 选圈边界体；零桥探针 14/14 双跑同哈希、零 REA job、零 War3.exe 启动/attach、零运行期探针、零 crates/ 触碰、零新 E-ID）

- **认领**：本窗消费「增补（FHDRV-EV2，R171，提交 47cd698c）」§H 沿留十件一次铺满。文件面＝docs/evidence/e0313.md 增补（FHDRV-EV3）节＋probe/summary e0313h-fhdrv-ev3-*（探针 sha256 19a8d539…63a7f34／摘要 128,305 B 双跑同哈希 558d23f5…7610d10）＋任务记录 battle-fhdrv-ev3-20261208.md。HUD-EV7（R172，c5520b9f）与 BLIGHT-EV4（R173，7b97df4c）相继先落保号，本窗两轮让号实取 R174（首轮共享三文档 blob 自陈旧基 c5520b9f 构造＝2eae6de0 卷入回退 7b97df4c 段落，提交后逐行核捕获，本提交为修复重放）。
- **⑩slot10**＝世界拾取门逐句闭（体 144 B）：五句链＝事件坐标 [evt+0x24/0x28]→FUN_6f0bd460(wf+0xb4 布局子对象,&u_v) 矩形谓词→[wf+0x1c4]==0∧comiss [wf+0x390],[0x6f98dffc] jb 门→FUN_6f36ec40 世界拾取→FUN_6f0a22b0 CFrame 槽10 自测→三查询 OR；门常量字节钉 8fc2f53d＝0.12f（e0335 读法坐实）；FUN_6f36ec40 E8 恰 2＝0x6f368457（slot10 体）＋0x6f36f243∈FUN_6f36f210 ＝缓存坐标世界拾取第二臂（读 9e04/9e0c ca 臂坐标缓存，e0244 点源同域）；[wf+0x1c4] 写方＝门翻转体 FUN_6f34ebd0（0x6f34ec3d，arg0≠0→=1）＋FUN_6f36ec40（0x6f36ef68）＋wf ctor 零初（0x6f35f142）；slot10 派发＝帧树递归分发 0x6f0996e0（e0335 维持）。
- **①树挂接体**＝LAYERNODE 机制图：池实例 0x6fbb9e38（FUN_6f04d150 池分配法）＋分配器 FUN_6f099940（{+0 vt 0x6f95a5b8,+4=0,+8=0,+0xc=0}）＋FUN_6f09b040（第二分配+挂接候选；E8/E9/imm32 全镜像恰 0＝真死码候选）＋FUN_6f098f50＝子对象换挂体（LAYERNODE 构造＋全局登记链 0x6fb66300 头插〔站 0x6f098fe2〕＋旧子 [+4] 引用计数−1→0→vt slot0 析构＋[node+0xc]=新子；E8 唯一 caller 0x6f0a1879∈FUN_6f0a1870）；CFrame 槽54＝FUN_6f0a1870（74 B）＝卸载/清理语义体（FUN_6f098f50＋FUN_6f09ef60([+0x160],[+0x164])＋delete [+0x160]＋清 0）＝R171「槽54 卸载自摘」精化。渲染根类：vt 0x6f95a5c0 全镜像构造站恰 10；ctor 0x6f097050（基构 FUN_6f055c90→vt→[+0xc]/[+0x10]/[+0x18] 零初＋0x6f0970b4 [+0x1c] 写站）＋FUN_6f097b60（EH 形）；vt 槽值补读 slot0=0x6f031fb0/slot6=0x6f09ca30/slot7=0x6f09d000/slot8=0x6f09cf10/slot9=0x6f099210；setter FUN_6f09c9f0（旧≠arg→[旧+0x74] slot29→写 9d88→[新+0x70] slot28→清 9e18）经 slot6=0x6f09ca30（arg0==0∧[9d88]==this→清 0 包装）虚派发安装（E8 零＝vt 面）。walk 子链 [+0x1c] 写方普查＝帧域 [0x6f097000,0x6f0a2000) 恰 13 站全构造器零初（mod=01/02 全形；运行期头插站零；界＝SIB/lea 间接未扫沿留）。wf 三 0x1c 节点＝层记录非 LAYERNODE（SMemAlloc(0x1c,名 0x6f98deb0,行 0xa8f/0xa90/0xa91)→FUN_6f0ca900 {[+0]=arg(1),[+0x10]=0x40}；E8 恰 6＝0x6f0a2c20×1＋wf ctor×3＋FUN_6f39a680×2；存 [wf+0x16c]/[+0x170]/[+0x174]；[+0x170]＝slot12 选圈边界体消费）。
- **⑤析构通道翻案**＝FUN_6f361130（43 B）地址全镜像恰 1＝.rdata 0x6f98dcd4＝wf vt slot1（e0335 模式族 slot1=dtor 族对合）＝vector deleting dtor 包装（call FUN_6f3602f0→arg&1∧this→FUN_6f1205ce(this,0x6f950b70,−1,0) delete→return this）；FUN_6f3602f0（921 B）＝wf 析构核（0x6f36031b＝析构入口置基 vt 编译惯形）——EV2 §E「第二实例构造通道静态不可达候选」翻案＝析构通道（slot1 虚派发静态可达）；EV2「恰 2 构造站」读法勘误＝0x6f35effe 唯一构造站＋0x6f36031b 析构置 vt 站。
- **⑥FUN_6f009410/0x6fbe6394**＝FUN_6f009410（63 B；E8/E9/imm32 全零）＝命名资源获取壳（FUN_6f35e4b0(this=0x6fbe6394,&out,0,名 0x6f98deb0,行 0xf62)；[ebp-4]=0x80；尾 push 0x6f947bf0→FUN_6f77121f＝懒初始化/注册臂候选）；地址＝.rdata 函数表项 0x6f94f514（0x6f0092e0/380/3a0/3c0/3d0/450/560 连排函数表）＝间接派发面；0x6fbe6394＝固定地址单例（读站恰 4＝FUN_6f009410 自站＋0x6f36b0d5/0x6f36b8e7 push＝FUN_6f113230(this,index=[0x6fbe6390]−1,键,&out) 注册表查询＋0x6f947b?? 域第三站）；0x6fbe6390/0x6fbe6394/0x6fbe63b0＝CGameUI 单例指针 0x6fbe6350 邻域注册块。
- **③剪裁推弹三体**＝FUN_6f098690（65 B，E8 恰 1 复钉）＝归一 (u,v) 计算体（门＝ucomiss [0x6fbb9e1c FPS 轨],[0x6f950d84=0.0f〕＋lahf/test ah,0x44/jnp 等值早退；out_u=[this+0x70]·FPS 轨、out_v=([this+0x6c]+[this+0x70])·FPS 轨；早退支保持预置 (0,1)）；FUN_6f78a1d0（71 B 叶体，E8 恰 2 推/弹对称复钉）＝矩形→视口四值换算写方（out[0/2]=rect[0/2]÷0.8f〔0x6f97b49c〕、out[1/3]=rect[1/3]÷0.6f〔0x6f97b498〕）；FUN_6f0e3980（86 B，零 E8）＝设备视口壳（6 浮参栈转发 [0x6fbc5420] 渲染设备单例 vt+0x48，ret 0x18）。
- **④视口四值写方翻案**＝DAT_6fbb9e28..34 写方＝FUN_6f78a1d0 经 edx 指针形参（走查体推支 0x6f099354/弹支 0x6f0994d6 mov edx,0x6fbb9e28 字节复钉 ba289ebb6f×2）；值＝换入后帧数据矩形 A÷0.8f（x）÷0.6f（y）；全形零直写维持（abs＋16B/qword 覆盖形＋byte 形）＝间接写域闭；读站＝走查体自身（推 movss×4＋弹 movss×3＋edx 装载×2）。
- **⑦0x6f09d3 域**＝单体 FUN_6f09d2b0（235 B；域内 55 8b ec 头恰 1）——三 ret 0xc 出口＝同一体三返回路径（EV2「0x6f09d3 域清理体」复数读法精化）；三分支＝[esi+0xc]/[esi+0x10] bit0x40 旗域状态机（or 0x40 置位支/and ~0x40 清位支/门支），每出口 mov dword [0x6fbb9e18],0＝状态迁移清走查块 dt；callees＝FUN_6f09c840/FUN_6f09ca50（子帧链递归体 e0121）/FUN_6f098390/FUN_6f098780/FUN_6f0984e0；调用面＝走查邻体循环站 0x6f0991c6。
- **⑨slot12 选圈边界体**＝FUN_6f3621e0（298 B，E8 恰 2＝slot12 内 0x6f3682fd/0x6f368330 复钉）＝[wf+0x170] 层记录消费体（ecx=[wf+0x170]→FUN_6f0cae90 门→FUN_6f0cae80＝[ecx+0xc] getter；arg≠0 支＝遍历 [wf+0x30c]×0x18 步记录→FUN_6f186fc0；arg==0 支＝FUN_6f1b9690 查找→FUN_6f037350 槽域→'lga+'〔0x2b61676c〕Agile tag 门→[+0x20]==0 门→call [esi vt+0xb4]（slot45）→引用释放）；FUN_6f76f550（15 B）＝FUN_6f771060→FUN_6f73c950 image 转发壳（E8 恰 9＝slot12 头 0x6f368219 FUN_6f76f550(this=[wf+0x300],1)＋FUN_6f3702a0×3＋选圈每帧站 FUN_6f637630＋FUN_6f67b030×3＋FUN_6f6bdbb0）；[+0x664]/[+0x660]＝image handle 槽（−1 哨兵）：mod=02 写站恰 6/9 全为 slot12 头/尾 −1 写＋他类同偏移；16B/movq 覆盖形零站＝发射期置值面零＝wf 类尾支死支候选（界＝SIB/lea 间接）；slot12 尾窗补钉＝[+0x664]≠−1→FUN_6f0a2800(eax,eax)（槽4 矩形查询壳 e0223）＋[+0x660]≠−1→FUN_6f363350(wf,handle,0)（四路跳表 0x6f3633c8，case 触 [+0x354] 天空模型记录槽）＋复位 −1＋尾跳 0x6f3accf0(ecx=wf+0x254)；[wf+0x300]＝image handle 主槽（ctor 零初 0x6f35f237＋FUN_6f36d700 ×2 安装体候选＋他类 24 站）。
- **⑧FUN_6f098c20 翻案**＝walk 全树递归计数体（73 B）：(this,pCounter,dt 浮参透传)——inc [pCounter] 每节点恰一次＋[this+0x1c] 子链递归（自递归站 0x6f098c43）；E8 恰 2＝自递归＋FUN_6f09be30 层回调站 0x6f09beb5（push pCounter＋dt=0.0 初装）——EV2 H.4「帧时差测量体」标签勘误。
- **②负分数下游**＝FUN_6f0a2300 尾窗（0x6f0a231a..0x6f0a234c）：ecx=[+0x140] 先取→movss [esi+0x13c]=p2（分数 0→负）→p3 16B→[+0x12c..13b]→test ecx→FUN_6f190170(arg=[ebp+8]＝p1＝[wf+0x23c] 派生 dt 值)——**遍历带 p1 非负分数**（EV5 §C 「FUN_6f190170(dt)」未辨参勘误）；FUN_6f190170（23 B，E8 恰 1 复钉）＝movss 透传壳→FUN_6f18f030（背景子件遍历 e0216 维持）；[+0x13c] 读站普查恰 106（CFrame/wf 域主读者＝FUN_6f0a27a0〔0x6f0a27dd〕＋0x6f094a00/0x6f094be0；余他类同偏移）；slot46/47 体零 [+0x13c] 读站＝「布局钳制读负分数」负观察。
- **勘误/翻案清单**＝①EV2 §E 第二构造通道→析构通道②EV2 H.4 FUN_6f098c20 标签→全树计数体③EV5 §C FUN_6f190170 实参→p1④R171 槽54→卸载/清理语义体⑤FUN_6f36ec40 callers 字节复钉＋第二臂身份⑥EV2 节点族 4 站精化＝0x6f00941b 非分配站⑦slot12 尾段补钉 [+0x660] 支。
- **沿留**＝SIB/lea 间接的 [+0x1c] 头插与帧域外写站；LAYERNODE vt slot1=0x6fa6e7a0 形态；0x6f94f514 函数表宿主＋FUN_6f77121f 语义；FUN_6f35e4b0 深体；FUN_6f36d700/slot45/FUN_6f363350 四路 case/FUN_6f186fc0/FUN_6f0a27a0 体级；0x6f094a00/0x6f094be0 容器身份；FUN_6f09d2b0 bit0x40 业务名；FUN_6f39a680 容器身份；FUN_6f78a1d0 除数 0.8/0.6 语料出处。
- **验证**＝探针 14/14 双跑同哈希（558d23f5…7610d10）；纯取证窗零测试面；evidence_index_format 主目录实跑绿（读数见任务记录）；全量未跑（多窗口令 2026-12-05）；账目＝e0313.md 增补（FHDRV-EV3）节＋EVIDENCE E-0313 行 token（+38 B）＋TRACKS ⓪ R174 段（BLOBFILE 修复重放自基 7b97df4c 字节构造、锚唯一预验、CR 恰 1 守恒）＋台账本节＋任务记录工作树直列。
## R175（2026-12-08 HUD-W8 对局线纯消费写码窗：E-0333 消费注记九＝增补（HUD-EV7，R172）落码契约 G1–G5 五件消费＝槽14 双进入形＋'AUnP' 创建链五站＋建帧链＋栏体矩形缺省面＋深体结构面＋Draw 执行台面；零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID）

- **认领**：本窗消费「增补（HUD-EV7，R172）」交付面五件全量（纯消费；文件面＝`game_hud/{frame_slot14,aunp_factory,frame_chain,panel_ctrl}.rs`＋`game_hud/minimap/draw.rs`（新）＋`game_hud.rs`/`game_hud/minimap.rs`（mod 注册）＋`tests/battle_hud_e0333h.rs`（新套件）＋`docs/evidence/e0333.md` 消费注记九（直列追加）＋EVIDENCE/TRACKS/台账（BLOBFILE 自 HEAD=1776e9a7 字节构造）＋任务记录 `.zcode/plans/battle-hud-w8-20261208.md`（工作树直列））。R172 沿留三件（'AUnP' 运行期 create 派发生成器虚调面/Data.h 0x8fc 类完整身份/FUN_6f0faac0 消费面）＝取证域沿留未消费。
- **G1**＝`frame_slot14.rs`：槽14 默认体＝slot4 转发 thunk 5 条转录（`jmp [vt+0x10]`；与摘要实测列表逐条对拍）＋.rdata 站 87/CFrame 基表 0x6f95a760/覆写类不在共享集＋thunk 带三形（纯转发/捕获覆盖 0x6fbb9d84 cmovne/焦点链体 FUN_6f09b7e0 28 条）＋覆写形基体先行返非零即出＋运行期两进入形＝①单帧派发计划 [`dispatch_single_plan`]（FUN_6f09b490 事件泵唯一调用站 0x6f09b50d→FUN_6f09bb60 站序：evt 掩码门 [esi+0x14]×[esi+0x18] not/test→捕获帧 [0x6fbb9d8c] 槽7(1) 通知→焦点链 [0x6fbb9d80] 缺省/[0x6fbb9d90] cmovne 优先→push evt; call [vt+0x38]@0x6f09bbb6→恒返 1）②树走查 [`tree_walk`]（FUN_6f0b8470→FUN_6f0b7fd0 站序：预处理 FUN_6f058560→事件拷贝 [ebx+0x8d4]→[ebx+0x168]=1→[ebx+0x8ac] 子帧数组×[ebx+0x8b4] 计数环 call [child vt+0x38]@0x6f0b8073 返非零断→命中写 [ebx+0x16c]＋旧焦点 [vt+0x60]（slot24）通知）。门极性/捕获链参与序＝显式输入沿留（38 条体未全解码）。K14 改写承载＝两形均经 call [reg+0x38] disp8。
- **G2**＝`aunp_factory.rs`：五站链全锚＝①CRT init（FUN_6f010c00/表站 0x6f95002c/池 ctor 0x6f04d0a0(0xb4,0x10)/实例槽 0x6fbea8b8/单例 [0x6fbea8b4]=vt 0x6fa175e4/atexit 0x6f77121f）→②boot 注册（FUN_6f58c430→FUN_6f0308c0 own='AUnP'/parent='AInP'；带 FUN_6f1c9460 137 whole=116 纯 call＋尾跳 0x6f2605c0；callers={FUN_6f1c1cb0,FUN_6f1ce5d0}；子带 FUN_6f4692b0→站 0x6f469571）→③工厂三槽 {create=0x6f575180,destroy=0x6f56c590,recycle=0x6f567770}＋单例 getter FUN_6f57c8a0→④create 体 FUN_6f578ad0（池 0x6f04d150 tag −2/模板串 0x6fba1354/基 ctor FUN_6f3cb090（超基 FUN_6f3cac90/vt 0x6f99c908/FloatMini vt 0x6f96fd80@+0x6c,74,7c）/记录 vt 0x6fa175f4/清 +0x98,+0x9c/FloatMini@+0xa0/[0x6fbb81d4] 0.0f→+0xa4/清 +0xa8）＝[`CREATE_RECORD_FACE`] 位型向量→⑤slot1 池回收 FUN_6f04d1f0/slot2 0x7f 填充形 FUN_6f04d0f0；记录侧＝vt 0x6fa175f4（96 槽）slot7（[vt+0x1c]）=FUN_6f57e900 tag getter（对合施加臂）＋记录 vt 写站恰 2（create 体＋孪生置位体 FUN_6f556240 零 E8）。运行期 create 派发＝生成器虚调面＝R172 沿留（[`create_chain`] 显式注入面）。
- **G3**＝`frame_chain.rs`：双哈希映射注册全锚（CGameUI ctor FUN_6f349fa0 站 0x6f34a2f5/0x6f34a314→FUN_6f090bd0/0x6f090c90→映射 0x6fbb9d24/0x6fbb9d4c；注册体内站 0x6f090c02/0x6f090cc2；查/插 FUN_6f092050/6f091800）＝**表1 0x6fb69720×20（菜单对话框族）＋表2 0x6fb69810×19（对局 UI 族）**、条目 {名,fn,0}×12B 相位锚定＝表基起步进读；已钉条目 'ResourceBarFrame'→FUN_6f348db0@0x6fb69828＋'UpperButtonBarFrame'→FUN_6f348090@0x6fb69820；查找器 FUN_6f090e30/0x6f090e90（命中 [node+0x18]/出参 [node+0x1c]=0；miss→缺省表 0x6fb66230 空/0x6fb66248 21 型）＝[`find_factory`]（条目册显式输入）；实例化 FUN_6f090750（call eax@0x6f09079c→slot55 [vt+0xdc]@0x6f0907c3、失败 [vt+0xd8](1)）＝[`instantiate`]；工厂 FUN_6f348db0（push 0x53/0x164→Storm!401→FUN_6f383c30；file ui/CResourceBar.h）全锚；**栏体矩形缺省面**＝(0,0)＋fdf 宽高 0.33828125×0.0218（[`resource_bar_default_rect`]；宽高与摘要行机械解析对拍）＋屏上锚负结论三通道承载（Anchor 恰 8 全在子模板/实例化链零锚/锚原语 347 站 146 宿主）＋CFrame 基 ctor FUN_6f0b8c00 几何零域 [+0xa0,+0xb4)；**E-0165 旧统读精化注记**＝hudframes::REGISTRY 39 项＝表1+表2 连续承载（`tables_contiguous` 恒等对拍）。
- **G4**＝`panel_ctrl.rs`：真体边界承载＝[0x6f3655d0,0x6f36683a) 1191 条（ret 0x14@0x6f36683a）＋数据尾 212 条伪指令（whole 1403＝4 项跳表 0x6f366840＋254B {0,1,3} 查表 0x6f366850、首六字节 00 03 01 03 01 03 逐字节机械对拍）＝**K16 读法翻案承载**；七表惰初始化位族（[0x6fbe644c] 位 1/2/4→A 族 TSHashTable 0x6fbe642c/50/70（ctor FUN_6f35e510/vt 0x6f98de38/init FUN_6f0caea0/atexit c00/c30/c70）＋位 0x40/0x80/0x100/0x200→B 族 0x6fbe649c/bc/dc/fc（ctor FUN_6f35e570/vt 0x6f98de50/init FUN_6f364ef0/atexit c50/bd0/bb0/b90）＋三色 0x6fbe6490=0xffff0000/6494=0xff00ffff/6498=0xff000040）＝[`lazy_init_plan`]/[`ensure_table`]；网格查询族全表（FUN_6f0cacd0×6/6f0cac40×5/6f0caea0×6/6f36a930×3/6f36a9a0×4/迭代器 FUN_6f362680×6）＋计数门三（0x6fbe6448/646c/648c）＋tag getter call edx＋类型门 FUN_6f02fbf0＋5 间接站＋几何段三原语＋钳常量锚；四路派发＝[`dispatch_arm`]（查表值→跳表臂入口；越界 None）＋[`lookup_value`]（254B 表内容宿主供给显式输入）；结果装配 {1,2,3}＝[`result_a`]/[`result_b`]/[`result_three`] 站级（分支条件显式输入＝逐式语义沿留）＋entry 写 [esi+8]＋唯一调用方 FUN_6f366950（站 0x6f366a3d）。
- **G5**＝`minimap/draw.rs`：门矩阵三门（[+0xb0]&3≠0/[+0x624]==0/[+0x1cc]==0）＝[`gates_open`]＋早退面 {FUN_6f0e44a0,FUN_6f0d0af0,FUN_6f771125}（emu S2/S3/S4 实测列表机械对拍）；**四角片段差积式**＝[`corner_fragments`]（hdx=0.5·(m0·dx+m3·dy)/hdy=0.5·(m1·dx+m4·dy) f32 逐步→[+0x584]/[+0x590]/[+0x59c]/[+0x5a8]）对 emu 实测 12 浮位型逐位相等＋与 H12 [`viewport_corners`] 同值域互证＋z=−1 直通/裁剪环 0x6f3a3382·min max 环 0x6f3a3450 锚；**alpha 脉冲**＝H13 [`alpha_pulse`] 单源对 11 向量位型全等（T=2.0 八＋T=1.0 三，机械解析自 emu §3）＋复位站 0x6f3a3a5b（[`pulse_reset`] t≥2.0→[+0x404]=0；NaN 不触发）；**通道写站点表**＝通道1 三写（底色 0x6f3a36dd/脉冲 0x6f3a37d1/尾段恢复 0x6f3a3fec）/通道2 四写（0xffffffff 0x6f3a36f0/组色 0x6f3a3821（[+0x23c+4g]）/视口贴图 0x6f3a3a99（[`viewport_texture_color`]＝[+0xac] 低字节|0xffffff）/尾段 0x6f3a3ffc）站全锚（注册源＝e0333.md 增补①节——两摘要不载站点表）；**pass1/pass2 真语义（K17 翻案读法落码）**＝[`pass_filter`]（[+0x2e4] 外置计数数组/组点表 [+0x2FC+0x10g] 步距 0x10/16 组；门 0x6fbe6584==0→全绘旗不置 pass2 全跳 0x6f3a3935/门≠0→绘 z==0 点（[`z_eq_zero`]＝ucomiss+lahf+test ah,0x44+jnp 位型 outcome：equal 取/−0.0 equal/NaN 不等）z≠0 置旗跳过（0x6f3a3896→0x6f3a3900 点环回非断环）；旗置→pass2 重走 16 组仅绘 z≠0（跳边 0x6f3a3a13））对 emu §5/§6 五组闸 fixture 实测总数机械解析全对拍＋S1 六次 [`ACCUM_VA`] 调用面；调用序锚＝[`FIRE1_SITE`] 0x6f3a31fe（恒等阵后 CGameUI 取用前）＋OUT_SEQ 73 项机械抽取＋EV6 §3 钉序对拍（见新观察）。
- **消费中的新观察（档内精化注记；E-0333 档原文不改＝归属窗裁决）**：EV7「S1 调用序＝EV6 §3 钉序全含」按实测精化＝S1 fixture（73 项）中 0x6f0cb480 出现**恰 1**，而 EV6 §3 对该目标钉**两次**（0x6f3a3725 地形图＋0x6f3a3fc7 通道2 纹理列表提交）——通道2 提交站 fixture 条件未触发（纹理列表空＝显式输入域）；套件按**目标去重子序列**断言（33/34 逐目标有序全含成立）＋0x6f0cb480 计数恰 1 断言。K16/K17 消费＝产品按翻案读法落码，两候选归归属窗，他档原文零触碰。
- **验证**＝新套件 `battle_hud_e0333h` 14/14（首跑 7 红自纠七则＝括号抽取「实测 [」锚定/末个 ] 收口/引号内逗号切分/T=1.0（原像）行前导浮点取段＋nan 直判/pass fixture z={} 集与「全 z≠0」「闸=0 z 全 0」无列表两形按行内 gate 构造等价组/通道站点表与 K17 行注册源改 e0333.md 增补①节（ROOT 基点）＋复位站在 emu 摘要/EV6 §3 钉序 0x6f0cb480×1 实测精化，实录任务记录）＋同域 14 套件全绿 EXIT=0（battle_hud_e0333 28/e0333b 12/e0333b_pins 0/e0333c 16/e0333d 18/e0333e 15/e0333f 12/e0333g 21/battle_misc_ui_flow_e0328 32/frameui_e0216 6/game_hud_e0209 8/game_hud_session_e0255 6/hudframes_e0209 13/mousehit_e0244 4＝205 测 0 红）＋lib `game_hud::` 19/19＋`minimap::` 1/1＋`cargo check -p war3 --all-targets` EXIT=0（触及件零新警告）＋rustfmt 八触及件幂等（新件 LF；`game_hud.rs` CRLF 被 rustfmt 翻转＝按原行尾机械恢复后复跑绿）；LNK1104 一次＝`--no-run` 循环第 2 轮收敛（共享 target 并发）。**全量未跑（多窗口令 2026-12-05）**；fontraster 门内套件未触及（零 font 域改动）。
- **账目**＝docs/evidence/e0333.md 消费注记九（工作树直列追加，纯 LF 保持）＋EVIDENCE E-0333 行开发 token（BLOBFILE 自 HEAD=1776e9a7 字节构造、锚唯一预验、CR 恰 1 守恒、token 段 25 字≤45）＋TRACKS TR-BATTLE 概要行 ⓪ R175 段（BLOBFILE 同法、行头插式 newest-first 沿守、锚「⓪ R174 FHDRV-EV3」唯一预验、CR 恰 1 守恒）＋台账 R175 节（BLOBFILE 同法、台账纯 LF、尾追加、工作树他窗在途段零触碰＝仅 blob 提交）＋任务记录 `.zcode/plans/battle-hud-w8-20261208.md`（工作树直列）。号位史＝开工（HEAD=c5520b9f 末节 R172）认领 R173，班中 R173（BLIGHT-EV4 7b97df4c）/R174（FHDRV-EV3 1776e9a7，其 blob 竞速盲区经修复重放收口）两窗相继先落保号，本窗让号实取 R175（blob 构造前重读 HEAD=1776e9a7 末节=174 核定；认领未落任何提交＝让号干净）；他窗在途件（TIMER-EV3 待批窗/menuflow/mpq/ai/unit_anim/terrain_cliff_fallback/script_runtime/台账在途段）零触碰零卷入。提交后 `git diff HEAD~1 HEAD` 三共享文档逐行核他窗段落存在性（blob 竞速盲区五例在档——R174 窗本班即发一案并已自纠）。
- **沿留**：'AUnP' 运行期 create 派发生成器虚调面／Data.h 0x8fc 类完整身份／FUN_6f0faac0 消费面（R172 沿留维持）；G1 门极性与捕获链全序（FUN_6f09bb60 38 条体未全解码）／FUN_6f0b8470 上游触发语境；G4 逐式语义与 254B 查表业务名（消费域窗）；G5 尾段 FUN_6f771125 体（E-0255 沿留维持）与逐点坐标→累积变换产品管线（基矩阵显式输入）；缺省装载体 0x6fb66248 21 型锚语义（居中机制面）。全量未跑（多窗口令 2026-12-05）。
## R176（2026-12-08 BLIGHT-W4 对局线纯消费写码窗：E-0278 消费注记六＝增补（BLIGHT-EV4，R173）落码契约 C-B15..C-B23 九件消费；零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID）

- **认领**：消费增补（BLIGHT-EV4）落码契约九件（注记类 C-B15/20/21/22 落产品注记
  不造行为；机制类 C-B16/17/18/19/23 按证据落码）；文件面=world_runtime/
  player_trig_geom/blight_core.rs（BLIGHT-W4 段＋C-B9/C-B10/C-B13 旧登记面勘正
  闭合）＋tests/battle_blight_core_e0278.rs w4_* 六测扩展＋docs/evidence/e0278.md
  消费注记六＋EVIDENCE E-0278 行消费 token＋TRACKS TR-BATTLE 段＋本节＋任务记录
  .zcode/plans/battle-blight-w4-20261208.md。
- **C-B15 GEN-VT 勘正**：GENERATOR_VT_SLOTS 3 槽表＋destroy/池管理两体常量＋COL
  封界四常量＋EFFECT_VT_SLOTS 30 槽全表（套件测试期解析摘要逐值对拍）＋类记录锚
  0x6f9add20；GENERATOR_VT 注记「slot11=FUN_6f472d90」退役＝勘误候选（值所在址
  0x6f9adcc4=CEffectBlight vt+0x1c slot7）；EFFECT_VT_BASE 注记 COL 封界证实。
- **C-B16 bit4 机制**：键三常量＋getter 三体＋CarryFlagProtocol 置清对（置位体
  0x6f4718c0 42 条站级／清位体 0x6f46e570 16 条 push esi 无序言 true_host 修正）
  ＋调用者面恰 2/6 站＋普查 40 站（测38/置1/清1）＋两建体 gate 站（disp8 形）＋
  carry_flag_set_arg_branch＋消费语义四象限（bit4 置→actual=0；expected==
  actual 静默语义对拍）。
- **C-B17 白掩码**：white_mask_6f233df0 三臂（0xffff/0xfff/1<<slot＋shl 16 位
  slot≥16 位移出）＋站五件＋white_mask_alliance_fields 联盟累计；C-B13「[+0x3c]
  业务名未证」翻面闭合＝本地玩家白掩码。
- **C-B18 '+w3a' 54 子 tag 表**：W3A_CHILD_TAGS 机械对拍＋非桩站恰 2＋父链
  '+aga' 0x2b616761/根注册 0x6f021c8f/bExp/hdlr 库引锚；BLIGHT_PARENT_TAG 业务
  名定谳（'w3a' 字面无字符串证据＝引擎内部命名登记）。
- **C-B19 通知族站级**：create_flag_query_6f66ea60 谓词＋薄对/共享尾/callers＋
  建体头段四站＋唯一调用者 0x6f41da3c＋挂通知 bit0x40 门＋摘除核 bit8 门＋订单
  队列走查＋同步宿主 0x6f64c990 面（kind 选择器/三臂/call 表前 10）＝EV3
  BUILD_SYNC_CALL_SITE 宿主闭合；FN_MISMATCH_NOTIFY 升格定谳。
- **C-B20 借出链闭合注记**：FN_LEND_RESOLVER_6F02F040＋缺省 0x6f102450/覆写站
  0x6f031d31＋站四形＋q vt 0x6f95288c 槽17 包装体 0x6f0f3350→委托核 0x6f0f3470
  两层精化＋[q+0x54]＋处理器 0x6f0307e0＝全链闭合；EV3「静态不可达」翻面。
- **C-B21/C-B22 注记**：FN_ANGLE_TO_WORLD_6F7203E0 常量＋四界核恰 4×call 同源
  注记（零新代码）；FUN_6f473080 死码定谳升格注记＋FUN_6f473a10 复验沿守（零
  消费零转录）。
- **C-B23 bit15 共用**：四站常量（写三站 0x6f1f3f92/9a/a1＋清保留 0x6f233528/
  噪点 0x6f232347/上传强制 0x6f233dcb）＋row_fill_clear 玩家 15 清路怪癖注记＋
  blight_slot_mask EV4 复钉注记＋白掩码 0xfff 制下 bit15 仅由上传强制位呈现。
- **沿留**：深 callee 十件（FUN_6f46bca0/FUN_6f037350/FUN_6f17a710/FUN_6f102450·
  6f03a760·6f03a170/FUN_6f0f2fxx/FUN_6f0307e0/FUN_6f044150/FUN_6f039860/
  FUN_6f1c3330/FUN_6f7203e0 体）＋键三件 SLK 语义名（'Babr'/'Ablr'/'Acrg'）＋
  bit15 渲染消费深体 FUN_6f770710。
- **验证**：battle_blight_core_e0278 32/32（w1..w3 沿守 26＋w4 新 6；表类三测
  测试期解析 blight-ev4-static.txt 逐值对拍）＋同域四套件（battle_player_trig_
  geom_e0327 7/7＋native_coverage_audit_e0211 15/15＋jass_tick_exec_e0211_e0231
  30/30＋melee_e0278 10/10）＋cargo check -p war3 绿＋rustfmt 触及双件幂等（LF
  守恒）；聚焦口径，全量未跑（多窗口令 2026-12-05）。
- **号位史**＝开工（HEAD=2eae6de0 末节 R173 撞号版）初认 R174，班中 FHDRV-EV3
  自修 1776e9a7＝R174（BLIGHT-EV4 的 R173 节随之恢复）＋HUD-W8 4b9897d1＝R175
  相继先落保号，本窗两轮让号实取 R176（blob 构造前重读 HEAD=4b9897d1 末节=175
  核定；认领未落任何提交＝让号干净）；他窗在途件（TIMER-EV3/菜单线窗）零触碰
  零卷入。

## R177（2026-12-08 TIMER-EV3 对局线纯取证窗：E-0231 增补（TIMER-EV3）＝TIMER-EV2 沿留九件＋TIMER-W3 新登记沿留定谳＝①[堆+0x48] 值源链双层闭合②[族+0x60] bit6 负结论③FUN_6f034f90 勘误翻案④pop 余段 tie-break 全形⑤fire 体逐句机械锁⑥0x6f043cac 体内站勘正⑦宿主A/B 上游双域闭合⑧0x6fbb82d4 CRT 299.0f⑨FloatMini 共享方法族＋eps=1e-4f 值域；零桥探针 static 40/40＋emu 19/19 双跑同哈希、零 REA job、零 War3.exe 启动/attach、零运行期探针、零 crates/ 触碰、零新 E-ID）

- **判读材料**＝probe_e0231_timerev3_static.py（40 断言）→e0231-timerev3-static.txt（38,289 B，sha256
  a99729d886a442aa327e3f66a7dd9f749e19d7db76582e130f61c6e4676f5388）＋probe_e0231_timerev3_emu.py（19 断言）→
  e0231-timerev3-emu.txt（6,167 B，sha256 164536d5c96c3f01ed4ba742e90f976d96087d68c696188d6ade565ce0c147c2）；
  双跑同哈希＋--check；Game.dll e04d1716… 班前复核吻合。查库命中即引＝E-0327 §①⑤＋E-0310 §⑤＋E-0309 增补五
  ＋e0250g 常量窗＋E-0330 G2＋TIMER-ELAPSED-EV＋E-0253 增补二＋E-0269＋E-0239＋E-0250 事实B（零重复取证）。
- **①值源链双层闭合**＝初装站堆 ctor FUN_6f02c790 0x6f02c836 `[堆+0x48]←*第1参`←FUN_6f031ce0 双站
  push 0x6fbb8268→[0x6fbb8268]←CRT thunk FUN_6f001bf0（edx=0x12c）＝**300.0f**（emu EM7）＋维护=四微壳
  0x6f036da0/db0/dc0/dd0 字节同形 `[容器+0x44]←arg`（=[堆+0x48] 间接形坐实）＋旁族 0x6f036de0/df0/e00/e10
  `[容器+0x40]←*arg`（钟槽指针形）；引用四通道（E8/E9/全档 VA/RVA dword 对齐站）全零＋导出表排除
  （nfuncs=1=0x6f0297d0 带外）＝静态不可达负结论带界＝EV2「0x6f036d80 四微壳 vt 槽归属」销案（非 vt 槽；
  0x6f036d80 本体异族＝EV2 C 组窗起点 spill 勘正）；[reg+0x48] timer 带内恰 3 枚（ctor＋邻对象清零 2）＝
  EV2 扫描窗起点漏 ctor 段勘误候选；堆 vt 0x6f952360/容器 vt 0x6f952358＝新钉。
- **②bit6 负结论**＝[reg+0x60] 写站全集恰 5 枚（ctor mov 0／and ~1／or 1／FUN_6f035f30 mov eax／0x6f036230
  mov 0）＋C6/C7 imm 形零＝bit6 静态置站=0；唯一嫌疑 FUN_6f035f30 eax（Agile 遍历域）。
- **③重基体勘误**＝soft_sub 0x6f0528b0 返 eax=&dst（emu EM1 三向量）→FUN_6f034f90 `mov eax,[eax]` 读回差值＝
  **node.due←soft_sub(due, 值源)**（EMU2 位级：12.5⊗10.0=2.5／9.9⊗10.0=引擎位型／data[0] 哨兵不变／值源不变/
  [堆+0x44]++/count 不变）＝TIMER-EV2「node.due←data[0]」读法翻案；data[0] 三原语零写零读＝分配遗留槽＝
  「data[0] 值域」沿留消解（TIMER-W3 余项闭合）。
- **④pop 余段 tie-break 全形**＝`test ah,0x44+jnp`＝MSVC 浮点**相等**判别惯式→相等臂序号 sbb/neg（右<左选右）/
  不等臂 comiss+seta（左>右选右）＝**due 最小堆＋due 相等才序号（u32）tie**；浮点算术零站＝sift 纯指针搬移
  due 位型零漂移（EV2「±1ulp 弹链」=f32(9.9) 表示位型勘误候选）；返 eax=被弹旧根；sift-up FUN_6f032650 同构
  （emu EM3 三向量：1ulp 0x3F800001 分序零漂移／相等 seq7 升根／stop 不换）。
- **⑤fire 体逐句机械锁**＝0x6f043b70 重推导 134 行与 EV2 在档 133 行前缀全等零漂移（在档=0x190 窗截尾伪影，
  截去 0x6f043cff ret 4）；键站全复核。
- **⑥0x6f043cac 体内站勘正**＝func_start CC-walk 对 0x6f043cab=8b cc（mov ecx,esp modrm）伪命中——
  0x6f043cac=fire 体体内 `mov ecx,esp; mov [ecx],eax`＝FUN_6f043670 栈槽建造站；零 E8/E9 直入＝EV2 D 组
  窗起点（体内）勘正非独立函数。
- **⑦宿主A/B 上游双域闭合**＝宿主B/A 各 E8 恰 4 站零 E9＝事件链 2 站（0x6f34d433 GameTick 桩 add ecx,0x14
  载荷透传／0x6f34d413 AsyncIdle [esi+0x258] 门&载荷副本）＋**显式配对步进三站**（FUN_6f1c1f20 会话编排
  0x6f1c207d/87 同体先 FUN_6f3551a0(0) 注销／FUN_6f2813ce 装载核域／FUN_6f2c3160 装载核入口——四指令交替
  mov ecx,0x6fb593bc(0.1f)+call 宿主B+mov ecx+call 宿主A）＝会话/装载边界恒 dt 双族步进；注册键 0x6f3551a0
  三通道钉值复核全合。
- **⑧0x6fbb82d4 CRT 闭合**＝BSS＋写方 FUN_6f001e20（edx=0x12b）＝**299.0f**（emu EM6）＝宿主A 分层档块 dt；
  disp32 接触恰 2 站全 R＋imm32 恰 7 站＝EV2 零 disp32 写站维持；宿主A 299 分块循环/尾步进全形（emu EM8
  t=600＝微壳恰 3 调 &0x6fbb82d4×2＋栈局部 &t=2.0×1）。
- **⑨FloatMini 宿主链**＝slot4/5/6/7 微体＋slot5 事件表查询形（宿主 +0x74 u32 门／+0x64 表／[edx+0x14]／
  [edx+0x18]／[this+4]++）；零 E8＝vt 间接面；slot4 唯一间接宿主=0x6f044500 jmp thunk（自身零 E8）；vt 嵌入
  slot4 15／slot5 19 站全 .rdata（CAgentTimer vt 0x6f95254c 族）＝共享方法族；FUN_6f037350=双域句柄表解析
  （全局 **0x6fbe40a8 新钉**，−2 有效哨）；FUN_6f10a830 唯一调用方=slot4 本体；{+0x64,+0x74} 双读函数恰 4 枚
  （slot5 宿主身份=沿留）。
- **eps 值域定谳**＝0x6fb59394=1e-4f（raw 17b7d138 字节钉；E-0310/E-0309/e0250g 三档查库命中）；钳域 10 站
  全 R／4 函数（0x6f042fc0／0x6f0430d0 双钳臂四站／0x6f043260／0x6f043b70）；FUN_6f043260=amount=max(amount,
  eps)（emu EM5 三向量 0.0／5e-5→1e-4f、2.0 不动）＋fire 体 EM4b 端到端（末层 mod==0→延展 amount=1e-4f）＝
  TIMER-W3「产品承载 0.0 登记面」勘正钉；0x6f0431a1=StartCore 体内中段伪站勘正（eps 域实为 4 函数 10 站）。
- **fire 体四臂行为面**＝EMU4（A tier-flip 零副作用／B mod==0→1e-4f 延展＋离队旗落真节点／C 直发周期→120
  重装＋9828/30 写站＋引用计数净零＋不触 one-shot／D mod<0→直发+清零 one-shot FUN_6f0434f0）。
- **落码契约 F1–F6**＝F1 重基真读法（due←soft_sub(due,值源)+tick++，EV2 旧读退役）／F2 堆序真语义（due 相等
  才序号 tie＋位型零漂移＋pop 返旧根）／F3 值源链（初装 300.0f＋四微壳间接面=显式输入域登记）／F4 宿主A 299
  分块（299.0f 常量+显式 t）＋宿主上游双域（0.1f 恒 dt 步进注记）／F5 eps=1e-4f 翻面（产品 mod==0 承载 0.0
  勘正）／F6 fire 四臂行为面（产品 execute_family1_fire 对拍输入）——交纯消费写码窗。
- **验证**＝双探针实跑 static 40/40＋emu 19/19、两摘要 --write 双跑同 sha256＋--check 一致；纯取证窗零
  crates/；evidence_index_format 主目录实跑绿；全量未跑（多窗口令 2026-12-05）。
- **账目**＝docs/evidence/e0231.md 认领＋增补（TIMER-EV3）两节（工作树直列追加，纯 LF 保持）＋EVIDENCE
  E-0231 行增补 token（BLOBFILE 自 HEAD 字节构造、token 段 ≤50 字）＋TRACKS TR-BATTLE 概要行 ⓪ R177 段
  （BLOBFILE 同法、行头插式 newest-first 沿守、锚「⓪ R176 BLIGHT-W4」唯一预验）＋台账 R177 节（BLOBFILE
  同法、台账纯 LF、尾追加）＋任务记录 .zcode/plans/battle-timer-ev3-20261208.md（工作树直列）。
- **号位史**＝开工（HEAD=c5520b9f 末节 R172）初认 R173，班中 R173（BLIGHT-EV4）／R174（FHDRV-EV3）／
  R175（HUD-W8）／R176（BLIGHT-W4）四窗相继先落保号，本窗多轮让号实取 R177（blob 构造前重读 HEAD=1baae3dd
  末节=176 核定；认领未落任何提交＝让号干净）；他窗在途件零触碰零卷入。
- **沿留**＝slot5 宿主对象身份（{+0x64,+0x74} 双读函数集恰 4 枚在档）／FUN_6f035f30 eax（[族+0x60] bit6
  唯一嫌疑＝Agile 遍历域）／0x6f044500 jmp thunk 上游消费面／0x6fbe40a8 句柄表写方域／LoadGame 族钟恢复
  真链（他机登记维持）／四微壳运行期实际调用者（静态零引用固有界）。
## R178（2026-12-08 HUD-EV8 对局线纯取证窗：E-0333 增补（HUD-EV8）＝消费注记九（HUD-W8，R175）沿留五件定谳＝①槽14 门极性与捕获链全序②FUN_6f0b8470 上游触发语境③G4 逐式语义与 254B 查表 index 源④G5 尾段 FUN_6f771125 定谳与点坐标管线⑤缺省装载体 21 型锚语义负结论；零桥探针 115/115 双跑同哈希、伪码 11/11、零 REA 取证 job、零 War3.exe 启动/attach、零运行期探针、零 crates/ 触碰、零新 E-ID）

- **认领**：本窗消费「消费注记九（HUD-W8，R175）」沿留五件一次铺满。文件面＝docs/evidence/e0333.md 增补（HUD-EV8）节＋probe/summary e0333i-hud-ev8-static（探针 115/115，摘要 18,745 B 双跑同哈希 `7cfe1049…09c3769`）＋任务记录 battle-hud-ev8-20261208.md。号位史＝开工（HEAD=4b9897d1 末节 R175）初认 R176；班中 R176（BLIGHT-W4）/R177（TIMER-EV3 14e5c483）相继先落库，blob 构造前重读 HEAD=14e5c483 末节=177 核定，让号实取 R178。
- **①槽14**＝FUN_6f09bb60 38 条全解码（钉 295c286635a44736 维持）：门极性＝〔evt+0x18〕&~〔evt+0x14〕≠0 ⇒ 早退返 1（钮态位全在兴趣掩码内才派发）；捕获通知三重门（F90==0∧钮态≠0∧F8C≠0）→F8C slot7(1)＋通知后 F90 重读；目标选择全序＝F80〔0x6fbb9d80〕＞F90〔0x6fbb9d90〕＞F8C〔0x6fbb9d8c〕（cmovne F90 优先、缺省 F8C）；push evt; call [vt+0x38]；恒返 1。
- **②树走查触发域**＝FUN_6f0ba100（52 条 `push esi;mov esi,ecx` 形＝55 8b ec 回扫盲区坑；零 E8＋52 张 .rdata 虚表共享 vt 槽体）→[+0x8c] 4 位层循环→FUN_6f0b8470（79 条；池节点 [this+0x18c+12·idx] 插装＋失效旗×5＋[parent+0x168] 门）→FUN_6f0b7fd0 树走查→尾 vt slot11；0x6f0ba0f0＝13 字节 thunk（[ecx+0x90]=1→jmp slot26）＝事件泵 FUN_6f09b490（单帧派发域）之外的第二触发面。
- **③G4**＝254B 查表 index＝selector−2（[esp+0x4c]=param_3[7]&0x3ff；add −2＋ja 0xfe 界）；有效表 255B（0x6f366850..0x6f36694E，末字节 0x02＝EV7 extent 修）；跳表序 {cls0=0x6f366494 FUN_6f2760d0 臂, cls1=0x6f366440 FUN_6f2762b0 臂（0xdd→落 cls0 重试）, cls2=0x6f3664e5 FUN_6f276210+6f276170 两段臂, cls3=0x6f36656e 无查询}；selector 2→cls0、4/6→cls1、0x100→cls2、余→cls3；臂头尾 FUN_6f359d40/6f358930＝[CGameUI+0x288]+1/−1；A 族三表＝NTempest::CPriorityQ<SpriteHit>、B 族四表＝CPriorityQ<SpriteHitWar3>（Ghidra 模板名直证）；几何段两支（固定距点／地面射线交点＋地图界 ±64 钳＋地面 Z）；网格查询族计数门 {1,2} 排水／复位重查询；结果装配 {1,2,3}＋result==1 ⇒ cursor_info[2]=entry。
- **④尾段翻案**＝FUN_6f771125＝VC /GS `__security_check_cookie`（4 条：cmp ecx,cookie 0xbb40e64e@[0x6fb6a774]; repz ret; jmp 0x6f771c63 `__report_gsfailure` int 0x29；rel 站 17320）＝E-0255「Draw 尾段」翻案＝编译器 epilogue 非管线；点坐标管线＝两累积站（0x6f3a38e5/0x6f3a39fb）3×movdqu 装状态块 [ebp-0x170]（基矩阵区 [ebp-0x1a0/190/180]，头段 movups 初装；M(+0x750) 读站 3 同域）→FUN_6f1ab2d0(ecx=状态块, 栈参=[ebp-0xfc])。
- **⑤装载体负结论**＝0x6fb66248 21 条目统一两步形（Storm!401 分配＋单 ctor；19 枚 ctor；entry[0]=4 条 thunk→0x6f0a9560）；全 21 体零锚原语（0x6f0bd8a0）零尺寸原语＝缺省装载体无锚语义；「顶中居中」机制面＝装载体外沿留收窄；0x6fb66230＝finder① 缺省表非全零（EV7「空表」读法修＝K18）。
- **落码契约 H1–H6**（槽14 门与捕获链修面／树走查触发链注记／254B 表 selector−2 界与四臂全表／cookie 核非功能注记／点管线基矩阵承载／装载体负结论注记）交纯消费写码窗。勘误候选 K18（0x6fb66230 非全零＋254B→255B extent）。沿留＝[ebp-0x1a0..] 头段装载源逐站／FUN_6f0ba100 52 虚表逐类与槽位／四查询体逐式／254B 业务名（字符串域）／「顶中居中」机制面／FUN_6f0a9560 体级等（全列在 e0333.md 增补节）。
- **验证**＝探针实跑 115/115；摘要双跑同哈希＋--check 一致；evidence_index_format 主目录实跑全绿（读数见任务记录）；全量未跑（多窗口令 2026-12-05；纯取证零 crates/ 无验证门）。
## R179（2026-12-08 Q8B-EV4 对局线纯取证窗：E-0319 增补（Q8B-EV4）＝增补（Q8B-EV3，R168）沿留六组
  定谳＝①路径检查器 FUN_6f1e2580 参旗语义②容器与装载六件③FUN_6f21ae40 arg≠0 unlink 宿主与 vt 槽0
  委托④泵链被调六件⑤借出链上游四件⑥FUN_6f310f50 共享体；BNet 动态 tag 运行期值域他机项维持登记；
  零桥探针 58/58 双跑同哈希、零 REA job、零 War3.exe 启动/attach、零运行期探针、零 crates/、零新 E-ID）
- **①路径检查器 FUN_6f1e2580 参旗语义**＝473B/132 条 cdecl ret 0x10：ecx=源路径/edx=目的缓冲，
  栈参 p1=容量/p2=[ebp+0xc] 尾反斜杠旗/p3=[ebp+0x14] 规范化对象源旗/p4=[ebp+0x10] 存在性检查旗；
  体序＝null/空串拒→危险串自检两道（FUN_6f81915a ":" 0x6f9670d0→".." 0x6f962f38，检查器本体自含
  ＝EV2 A5「危险串属 SaveGame 预检非检查器」并叙再勘候选）→strncpy 0x104→FUN_6f1e77e0 相对路径
  补基门（==0 支取 [CGameState+0x30]+0x24 串为基经 FUN_6f154050/6f1fb720/6f1205d4 拼前缀）→
  FUN_6f2a2070 规范化→p2 补 `\\`→FUN_6f153f60/6f12063a 装规范化对象→p3 选终拷源→p4 存在性双形
  （FUN_6f156550 尾反斜杠形/FUN_6f156850，neg/sbb/inc 布尔）；六站参元组旗语义重解读（LoadGame
  (0,1,0)/Exists·Copy (0,0,1)/Remove·Rename#1 (1,1,1)/Rename#2 (1,0,1)/SaveGame (0,0,0)＝存在性归
  FUN_6f1cabf0 链）。
- **②容器与装载六件**＝FUN_6f22e5c0 67B 槽回收循环（slot{+0 node,+4 enc_next}）／FUN_6f222f30 268B
  find-by-name（[容器+0x24]==-1 未建表哨兵→Storm!#590 hash→mask→[容器+0x1c] 桶数组 idx*12+8 链头→
  node+4==hash∧FUN_6f120682(#509) 比对 [node+0x18]）／FUN_6f220b20 174B record 建+名（FUN_6f21c100
  哈希插入→[node+4]=hash→[node+0x18]=intern 0xacf）／FUN_6f04d490 48B store 读 u32 出参形（E-0210
  job-f 引）／FUN_6f1fc580 234B 计数前缀条目装载（count>0xffff0 毒化 [store+0x14]=limit+1；FUN_6f04dcb0
  读名→FUN_6f221180 find-or-create→FUN_6f206b10 payload）／FUN_6f120694 6B 导入桩 jmp [0x6f94e6c0]
  ＝Storm!#590（E-0304/E-0149 引）＝**Q8C ①「串 dup」勘误候选**（FUN_6f220b20 元组=(hash,name,0,0)）；
  共同调用者面＝FUN_6f1fbe80（EV2 A7 新格式支装载体）双消费 6f220b20/6f1fc580。
- **③FUN_6f21ae40 宿主与委托**＝容器类 vt **0x6f96ffbc**（[vt-4]=COL 0x6fa762c4，四槽 slot0=
  FUN_6f21b460/slot1=FUN_6f21b860/slot2=FUN_6f2082a0/slot3=FUN_6f20fcd0）；五调用站实参表＝
  FUN_6f2038c0 push 1（vt 写站 reset/dtor 形）／FUN_6f204aa0 push 0／FUN_6f20bca0 8B 纯包装 push 0／
  FUN_6f20fcd0 55B reset 体（=vt slot3 方法，[esi+0x24]=-1 哨兵）push 1／重载核 push 0——arg≠0
  unlink 支宿主=FUN_6f2038c0＋FUN_6f20fcd0；vt 槽0 委托被调=**FUN_6f21b460**（35B：节点自身 vt
  slot0(0) 递归→FUN_6f1205ce(node,0x6fb834b4,-2,0) 池归还；E8/E9=0、imm32 恰 vt 表项＝纯虚派发面）。
- **④泵链被调六件**＝FUN_6f30b460 177B SaveComplete 站逐句（[rec+0x2e4]≠0→FUN_6f312740(rec+8,4)
  PLAYING＋[rec+0x2dd]=0xff→清 2e0/2e4→事件域{名 0x6f986ac4/键 0x40090096/slot/参数/旧旗}→
  FUN_6f30ada0；callers={FUN_6f30f0c8,FUN_6f310c80}）／FUN_6f3023c0 145B CTurnsSyncStore 构造（双 vt
  0x6f973210→**0x6f986848**＋FUN_6f8409a0）／FUN_6f304920 14B 写 dword 薄转发（push [edx]→
  FUN_6f04e1d0）／FUN_6f840bd0 100B 冲刷发送（**实测 [this] vt+0x24 槽**＝E-0231「[this+0x2b4]→vt+0x44」
  勘误候选；头占位 +5；载荷>0x60 断言 Ordinal_465(0x57)；FUN_6f04efb0(0xe)→FUN_6f851e20）／
  FUN_6f3041c0 131B 析构两段（0x6f973210→0x6f95211c，[+0xc]≠-1 条件清理）／FUN_6f3130c0＝E-0219
  增补二 asm 全解在档命中即引（关键站钉 0x17ab/6f3131a0/6f025d00/6f3071d0/+0x1c64）。
- **⑤借出链上游四件**＝FUN_6f214c20 6B tag getter `mov eax,0x6763636d;ret`＝**'gccm'**（BE 读序对合
  'Acrg'→0x41637267；callers={6f1b93b0,6f1bdc80,6f1c12d0×3}）；FUN_6f0219f0/FUN_6f02fbf0＝E-0239/
  E-0215 在档命中即引（本窗身份钉 [0x6fbb82bc]/FUN_6f17a710/0x2b616761/尾跳 6f02fc20）；**FUN_6f038b20
  96B 体级补全**（+agl 栈上下文 {+0='lga+' 0x2b61676c,+4=tag,+0xc=FUN_6f038a60 结果,+0x10=域对象,
  +0x24/+0x28=-1}）＝FUN_6f1c12d0 惰建链体级闭合。
- **⑥FUN_6f310f50**＝498B/110 条提供者 0x1f 回灌逐句（双预算门 [rec+0x2ec]/[esi+0x13d0（slot0 形
  sete→imul 0x3fc 偏移）/0xfd4；vt+0x24 读出→游标门 [esi+0x2244]→FUN_6f30c560 归一槽→差量装记录→
  vt+0x1c 槽7 通知→FUN_6f30ba60(session,0x1f,&rec,mode 2)；E-0231 读法对拍全符；**唯一入口=E9 尾跳
  0x6f3124ba∈FUN_6f312490**）。
- 落码契约 C25–C30 交纯消费写码窗；勘误候选两则（Q8C「串 dup」/E-0231「vt+0x44」）旧证原文不动。
- 取证件＝零桥探针 evidence/parsers/probe_e0319q8d_ev4_static.py（58/58 PASS；首跑 48/50 两红自纠
  ＝哨兵扫描换 vt 锚定猎取（C7 41 24 形独站 0x6f212490 非 容器 ctor／活 vt 站扫描定位 0x6f96ffbc）＋
  FUN_6f0219f0 钉值改 AGILE 表站／arg 提取器内存 dst 跳过与回走序首修正实录）→摘要
  evidence/summaries/e0319q8d-ev4-static.txt（48,903 B，sha256
  f6500c300c07c52bb4055ef8977b74468976c509862f0d8cb6a809a10f3acab6，--check 三跑一致）；EV2
  0dd3b7c4…f27801/Q8C ae3a6b54…cc20c3 盘面复验一致（B0 机械钉）；查库命中即引＝E-0319 本档四节＋
  E-0328/E-0231 事实F3·F4·H＋e0231-tickdownstream＋E-0219 增补二＋E-0210 读原语族＋E-0304/E-0149＋
  E-0239/E-0215/E-0211 增补Z/E-0245 §33/R166（零重复取证）。
- 验证＝探针 58/58＋摘要三跑同哈希；零 crates/ 触碰、零 REA job、零 War3.exe 启动/attach、零运行期
  探针。全量未跑（多窗口令 2026-12-05）。任务记录＝.zcode/plans/battle-q8b-ev4-20261208.md。
- 号位史＝开工（HEAD=4b9897d1 末节 R175）初认 R176，班中 BLIGHT-W4 1baae3dd＝R176（09:59）＋
  TIMER-EV3 6233232e＝R177（10:17）＋HUD-EV8 2b9cb03a＝R178（10:23）三相相继先落保号，本窗三轮
  让号实取 R179（blob 构造前重读 HEAD=2b9cb03a 末节=178 核定；认领未落任何提交＝让号干净）；
  他窗在途件（FHDRV-EV3 写码窗）零触碰零卷入。

## R180（2026-12-08 BLIGHT-EV5 对局线纯取证窗：E-0278 增补（BLIGHT-EV5）＝消费注记六（BLIGHT-W4，R176）沿留清账＝深 callee 十件体级定谳＋键三件数据面语义名＋FUN_6f770710 壳翻面；零桥探针 27/27＋8/8 双跑同哈希、零 REA job、零 War3.exe 启动/attach、零运行期探针、零 crates/ 触碰、零新 E-ID）

- **沿留十件体级清账**：①FUN_6f46bca0（68 条）＝'Acrg' 键借出工厂（键 getter→注册节点→
  **[节点+0x70] 生成器复钉@0x6f46bce3**→FUN_6f038b20 槽域→FUN_6f1012b0(槽域,1,(1,−1))→
  [q+0x54]→vt slot7 tag→FUN_6f02fbf0 is-derived('Acrg')→q 计数 inc/dec 对→返实例/0；E8 恰 1
  ＝0x6f4718cb）②FUN_6f037350（47 条，E8=1064/E9=8）＝双表句柄解析体（[0x6fbe40a8]；bit31
  选表 主[+0xc]/[+0x1c]｜修订[+0x2c]/[+0x3c] and 0x7fffffff；条目 stride 8；DELETED=−2 哨兵；
  tag 校验 [对象+0x18]==EDX cmove 双尾——e0211 L380 语义级读法体级化）③④⑤slot17 包装 callee
  三件＝FUN_6f0f2f00（11 条 尾跳壳：首栈参非零 +0x108→FUN_6f0f2e50 事件表遍历体跳表
  0x6f0f2ee8 6 路〔深体沿留〕；E8 恰 1＝0x6f0f336a）＋FUN_6f0f2f20/0x6f0f2f30（各 2 条＝q
  {+0xc '+agl',+0x10 '+aga'} 槽 getter；E8=2/1 站）＋slot17 包装参数面精化（{+0xc,+0x10} 读取面）
  ⑥FUN_6f770710 定谳＝薄转发壳 12 条 ret 0xc（5 参透传→FUN_6f771060 ctx getter→FUN_6f73f140；
  E8 恰 1＝0x6f233de1 上传体内）＝「bit15 渲染消费深体」归属翻面：真消费体=FUN_6f73f140
  （e0259 §224 链在档承载，零新取证需求）。
- **P 九件在档复钉（引不重取）**：FUN_6f17a710（31 条种子/LUT 复钉）／FUN_6f044150（11 条
  walker 复钉）／FUN_6f1c3330（6 条访问器＋**归并形精化勘误候选＝e0165 L41 switch 读法不成立：
  真体止 0x6f1c333e＋int3 填充＋后继独立体 0x6f1c3340；switch 体归属沿留不追**）／
  FUN_6f039860（5 条 exact）／FUN_6f7203e0（16 条＋**软加核 FUN_6f0529d0 站新增@0x6f7203fb**）
  ／q 域三件（FUN_6f03a170 54 条自由链/vt/初装全形＋FUN_6f03a760 16 条 [q+0x10] tag 写＋
  FUN_6f102450 211 条十六分支全表机械提取＝16 支键对 fda/nga/orp×6/dom×4/sil×4→0x6f0fb440..
  0x6f0fb7a0＋缺省 xor eax,eax）／FUN_6f0307e0 41 条三支定谳（**kind 臂序勘误候选 K1＝e0211
  L895「kind 1 尾跳 0x6f0307ff」实为 kind3 臂**；kind1→FUN_6f02f0e0＝实例回收臂头段（哨兵
  [0x6fb5973c]=0x40190064/[0x6fb59744]=实例→卸挂接→dec 计数析构；深体沿留）＋kind2 创建臂
  ✓e0239＋kind3 尾跳挂接）＋FUN_6f03aa50 复钉＝[q+0x54] 写站。
- **键三件数据面语义名定谳**：四 MPQ 名面 23 effective 件全解码零 err（阳性对照 'Babr' 三命中
  ＝通道有效）——'Babr'＝AbilityBuffData.slk row Y104（alias/code=Babr、comments=
  'AuraBlightRegen        '、sort=unit、race=undead）＋UndeadAbilityFunc.txt [Babr]
  （Buffart=BTNRegenerationAura.blp）＋UndeadAbilityStrings.txt [Babr]（Bufftip=荒芜光环
  〔UTF-8〕）＝**不死族荒芜光环 buff 数据面在档**（EV4「三键非数据驱动串」对 'Babr' 精化＝
  引擎零 ASCII 属实但语义为 4CC 常量引用标准数据键非内建私键）；'Ablr'/'Acrg' 名面零命中＝
  负结论带界（23 effective 件）；变体 'ACrg'（0x41437267）语境注记＝AbilityData.slk row Y446
  code=ANrf 'Rain of Fire (creep,greater)'——与引擎键 'Acrg'（0x41637267）不同 4CC 不得混同。
- **落码契约 C-B24..C-B29 交纯消费写码窗**（G1 工厂站级/G2 句柄表体级/G3 包装三件＋slot17
  参数面/G4 壳定谳注记/P 复钉注记九件含两勘误候选/键三件数据面定谳注记）。
- **验证**＝两探针 27/27＋8/8 全绿；摘要 blight-ev5-static.txt（41,722 B）＋blight-ev5-slk.txt
  （11,668 B）各双跑同哈希 --check 一致；evidence_index_format 落盘后主目录实跑；聚焦口径，
  全量未跑（多窗口令 2026-12-05；纯取证零 crates/ 无验证门）。号位史＝开工（HEAD=1baae3dd
  末节 R176）初认 R177，班中 TIMER-EV3（6233232e）/HUD-EV8/Q8B-EV4（cd425e6c＋ffdf0751 号
  勘正）相继先落保号 R177/R178/R179，本窗 blob 构造前重读 HEAD=ffdf0751 末节=179 核定让号
  实取 R180；共享四文档 BLOBFILE 自 HEAD 字节构造（锚唯一预验＋CR 守恒）；他窗在途件零触碰
  零卷入。

## R181（2026-12-08 HUD-W9 对局线纯消费写码窗：E-0333 增补（HUD-EV8，R178，2b9cb03a）落码契约 H1–H6 六件全量消费＝槽14 门极性/捕获链全序＋树走查触发语境＋selector−2 界与四臂全表＋cookie 核非功能注记＋点管线基矩阵承载＋装载体负结论；零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID；K18 候选 EV7 原文归归属窗零触碰）

- **H1**＝`game_hud/frame_slot14.rs` `dispatch_single_plan` 修面：新增 [`mask_gate_open`]（钮态位全在兴趣掩码内才派发＝站 0x6f09bb67..71 not/test/jne 门）＋捕获通知三重门（F90==0 ∧ 钮态≠0 ∧ F8C≠0 ⇒ F8C slot7(1) 站 0x6f09bb90）＋通知后 F90 重读参与目标选择（focus_priority_post 显式输入）＋目标序翻正 **F80>F90>F8C**（W8 沿留「参与序」闭合；W8 旧读法 F90 优先与 R178 定谳相反＝本窗翻正）＋三帧全空无派发＋恒返 1。
- **H2**＝同文件触发语境常量段＋[`tree_walk`] 注记：FUN_6f0ba100（52 条/序言 56 8b f1/52 虚表共享 vt 派发槽体/零 E8）两门→4 位层循环→登记体唯一调用站 0x6f0ba158→尾槽 slot11＋0x6f0ba0f0 thunk→slot26；定谳承载＝触发域帧更新槽非事件泵 FUN_6f09b490。
- **H3**＝`game_hud/panel_ctrl.rs`：selector−2 界（站 0x6f36641a/41e/427 ja 0xfe）＋[`arm_value_for_selector`] 全表机械闭合（2→0、4/6→1、0x100→2、余→3；直方图 {3:251,1:2,0:1,2:1} 非 3 值恰钉位四枚）＋LOOKUP_TABLE_RANGE 修 **255B**（末字节 0x02@0x6f36694E）＋四臂语义常量＋[`cls1_failure_route`] 两分支（0xdd 置旗落穿 cls0 重试/selector==4 缺省；谓词全形沿留）＋成功路（队列按旗 0x6fbe64bc/649c/24B SpriteHitWar3/FUN_6f363400/环回 0x6f366160）＋臂计数包裹（FUN_6f359d40/6f358930＝CGameUI+0x288 ±1）＋结果装配补站（0x6f366812/0x6f366817/entry 写站 0x6f366823）。
- **H4**＝`game_hud/minimap/draw.rs`：早退面 [`EARLY_EXIT_FUNCTIONAL_CALLS`] 功能项恰 2＋cookie 核段（全局 0x6fb6a774/值 0xbb40e64e/四条全解码/慢路 0x6f771c63 int 0x29/站 17320 编译器级/形例站 0x6f01a237）＝FUN_6f771125 编译器 epilogue 非管线步骤承载（E-0255「Draw 尾段」翻案）；emu S2/S3/S4 observed 三项常量维持。
- **H5**＝同文件：[`ACCUM_SITES`]×2（pass1 0x6f3a38e5/pass2 0x6f3a39fb）＋点暂存站＋装配站（pass1 五站/pass2 两站）＋基矩阵区初装三站＋M(+0x750) 读站三（M_PING_OFF 同槽单源）＋[`assemble_point_block`]（首 12 dword＝48B movdqu 装载域；尾 4 dword 显式输入）＋[`point_pipeline`]（pass_filter 日志逐点重装配→ACCUM 累加）。
- **H6**＝`game_hud/frame_chain.rs`：DEFAULT_TABLE_EMPTY_VA 更名 DEFAULT_TABLE_FINDER1_VA（非全零）＋FINDER1_DEFAULT_TABLE_NONZERO 六钉＋DEFAULT_LOADER_ENTRIES 21 条目表＋DEFAULT_LOADER_CTORS 21→ctor 表（[00]=[13]/[02]=[03]）＋entry0 thunk（0x6f08edd4→0x6f0a9560）＋SIZE_PRIMITIVE_VAS＋DEFAULT_LOADER_NO_ANCHOR_NOTE＝无锚语义负结论；「顶中居中」机制面收窄＝装载体外（父挂接/走查域）。
- **套件**＝`battle_hud_e0333h` 扩展 6 测（ev8 身份钉 sha 7cfe1049…＋H1 行为向量＋H2/H3/H4/H6 站钉机械解析＋H5 装配/管线向量）＋旧 G1 向量按修面签名更新。首跑 18/3 红自纠三则＝h1 门开判定位算错（bit8⊂掩码＝门开）/h5 逐点重装配 acc 基语义/h6「同目」对象＝条目表非 ctor 表（实录任务记录）。
- **验证**＝定向 `cargo test --workspace --test battle_hud_e0333h`＝**21/21 EXIT=0**＋同域 8 套件 **122 测全绿 EXIT=0**（28/12/0/16/18/15/12/21；首跑 LNK1104 一次＝--no-run 预热复跑收敛）＋rustfmt 五触及件幂等 LF 保持；`cargo check -p war3 --all-targets` EXIT=101＝他窗在途件挡（netsession KEY_SAVE_COMPLETE 等＝Q8B-W3 save 面，不代修）；lib 单测同因未跑；**全量未跑（多窗口令 2026-12-05）**。
- **账目**＝e0333.md 消费注记十（工作树直列追加，纯 LF 保持）＋EVIDENCE E-0333 行 dev token（BLOBFILE 自 HEAD=f60a0b63 字节构造、锚唯一预验、CR 守恒、token 段 33 字≤50）＋TRACKS TR-BATTLE ⓪ R181 段（BLOBFILE 同法、行头插式 newest-first、锚「P2  ⓪ R180 BLIGHT-EV5」唯一预验、CR 守恒）＋台账 R181 节（BLOBFILE 同法、尾追加、纯 LF 0=0）＋任务记录 .zcode/plans/battle-hud-w9-20261208.md（工作树直列）。
- **号位史**＝开工（任务书基=cd425e6c 末节 R179）初认 R180；班中 BLIGHT-EV5（92f154f8＋f60a0b63）先落保号 R180（开工核 TRACKS/台账即见＝让号干净），本窗实取 R181；blob 构造前重读 HEAD=f60a0b63 末节=180 核定。他窗在途件（TIMER-W4 timers·tick 测试三件/menuflow·rustfmt 扫尾十余件/Q8B-W3 save 面）零触碰零卷入。
- **沿留**＝捕获通知体对 F90 改写值（宿主显式供给）/FUN_6f0b8580 层循环体逐式/52 张宿主虚表逐类身份/cls1 失败谓词全形/G4 逐式深体/基矩阵区头段装载源逐站（EV8 沿留清单维持）。时限注记＝本班 11:00 停止令：六件码面 11:00 前就绪、验证与账目紧随闭合无缺项（逾时约 20 分如实登记）。

## R182（2026-12-08 Q8B-W3 对局线纯消费写码窗：E-0319 增补（Q8B-EV4，R179，cd425e6c）落码契约 C25–C30 六件全量消费＝C25 路径检查器参旗语义＋C26 容器与装载六件＋C27 容器 vt 与清空五站＋C28 泵链被调六件＋C29 借出链上游＋C30 提供者回灌；零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID；勘误候选两则（Q8C「串 dup」／E-0231「vt+0x44」）旧证原文不动归归属窗零触碰）

- **落码面**＝`world_runtime/misc_ui_flow/flow_save.rs` +202 行（C25 `PathCheckFlags` 四栈参旗＋`PATH_CHECK_CAP` 0x104＋`PATH_CHECK_DANGER_ORDER` 自检两道体序先 ":"(0x6f9670d0) 后 ".."(0x6f962f38)＝EV4 定谳承载〔EV2 A5 再勘候选归归属窗〕＋`PATH_CHECK_SITE_FLAGS` 六站参元组（LoadGame (0,1,0)／Exists·Copy (0,0,1)／Remove·Rename#1 (1,1,1)／Rename#2 (1,0,1)／Save (0,0,0)）＋`path_check_walk` 体序十站决策〔null/空串拒→危险串→strncpy→补基门宿主显式输入→规范化→p2 补 \→装对象→p3 选源→p4 双形→eax=1〕＋`existence_probe_select` 双形选择 p2≠0→FUN_6f156550／p2==0→FUN_6f156850＋`ExistenceUnresolved` 沿留形不猜；C29 'gccm' 0x6763636d＋`borrow_chain` 钉组〔AGILE 0x6fbb82bc/FUN_6f0219f0/6f17a710/node+0x70/6f038b20/6f038a60/借出 6f1012b0/is-derived 0x2b616761+尾跳 6f02fc20〕＋`agl_context_layout` {+0='lga+',+4=tag,+0xc=FUN_6f038a60 结果,+0x10=域对象,+0x24/+0x28=-1}＋`borrow_chain_walk`）＋`world_runtime/cache_hashtable/container.rs` 新子模块（C26 布局 {+0x1c 桶,+0x24 mask=-1}／record {+4 hash,+0x18 intern}／FUN_6f120694=jmp[0x6f94e6c0] Storm!#590〔Q8C 勘误候选归归属窗〕／intern 507=0xacf＋释放＋比对 509／`find_by_name_walk` FUN_6f222f30 门序／`count_load_walk` FUN_6f1fc580 毒化形 count>0xffff0→[store+0x14]=limit+1＋越界门／FUN_6f04d490／`record_create_intern`／`slot_recycle_walk` FUN_6f22e5c0；C27 vt 0x6f96ffbc/COL 0x6fa762c4/姊妹 0x6f96ffd0/四槽 {6f21b460/6f21b860/6f2082a0/6f20fcd0}/五站实参表〔arg≠0={6f2038f8,6f20fcd5}／arg==0={6f204ae7,6f20bca2,重载核 6f21a4bb}〕/`container_clear_walk`/池归还 0x6fb834b4·-2·0）＋`world_runtime/cache_hashtable/turnsync.rs` 新子模块（C28 SaveComplete 事件域七字段〔事件名 0x6f986ac4 新录／键 0x40090096 与 netsession::va::KEY_SAVE_COMPLETE 同源锁〕/`CTOR_STEPS` 双 vt {0x6f973210→0x6f986848}/零初域/头占位/`FN_WRITE_DWORD_THIN` 薄转发 push[edx]→6f04e1d0/`flush_send_walk` vt+0x24 实测〔E-0231「vt+0x44」勘误候选归归属窗〕头占位+5/零载荷早退/>0x60 断言 0x57/`dtor_two_phase_walk` 两段 {0x6f973210→0x6f95211c}/FUN_6f3130c0 站钉；C30 FUN_6f310f50 唯一入口 E9 0x6f3124ba∈FUN_6f312490/refill_offsets {0x2ec/0x13d0/0xfd4/0x3fc/0x1c78/0x2244}/`provider_refill_walk` 四门决策/`refill_slot_budget_offset` sete→imul 差别门/0x1f 记录 mode 2 FUN_6f30ba60 装链/record 构造族钉 vt 0x6f95211c）＋mod.rs 注册＋re-export；native 桥臂零改动＝危险串拒面一致。
- **验收**＝battle_cache_hashtable_e0319 扩 4 测＋battle_misc_ui_flow_e0328 扩 2 测：三套件 14/34/14 全绿 EXIT=0（bridge 14/14 同域回归）；首跑 33/1 红＝C25 测试向量 p3 旗配对错位自纠；cargo check -p war3 EXIT=0 新件零警告；rustfmt 六触及件幂等全 LF 保持；LNK1104 风暴＝全量 --no-run 五轮不收敛（他窗无关名单波动）→收窄本窗三目标一轮收敛。聚焦口径，全量未跑（多窗口令 2026-12-05）。
- **号位史**＝开工（HEAD=ffdf0751 末节 R179）初认 R180，班中 BLIGHT-EV5（92f154f8+f60a0b63）＝R180＋HUD-W9（f4f78e7d）＝R181 相继先落保号，本窗让号实取 R182（blob 构造前重读 HEAD=f4f78e7d 末节=181 核定；认领未落任何提交＝让号干净）；他窗在途件（TIMER-W4/menuflow 扫尾等）零触碰零卷入。
- **沿留**＝FUN_6f156550/6f156850 存在性对偶深体（p4 臂宿主显式输入承载）/路径规范化链五体（6f1e77e0/6f1c2ec0/6f2a2070/6f154050/6f1fb720）/FUN_6f21c100/6f221180/6f206b10 深体逐句/record 载荷 +0x1c/+0x44 与 FUN_6f1fbe80 逐句/FUN_6f30f0c8/FUN_6f2082a0/FUN_6f21b860 体级/FUN_6f3023c0 终 vt 0x6f986848 类身份与 [0x6f973210]/[0x6f973214]/[0x6f952120] 原语体级/AGILE 未命中支/BNet 动态 tag 运行期值域（他机）。

## R183（2026-12-08 TIMER-W4 对局线纯消费写码窗：E-0231 消费注记二十一＝增补（TIMER-EV3，R177）落码契约 F1–F6 六件消费＝F1 重基真读法＋F2 堆序真语义＋F3 值源链＋F4 宿主A 299 分块＋F5 eps=1e-4f 翻面＋F6 fire 臂D 新落与四臂对拍；零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID；软减核位型分歧未决登记）

- **落码面**＝`crates/war3/src/tick_consumers.rs`＋`tests/jass_tick_exec_e0211_e0231.rs`（扩展 5 测）＋`tests/tick_runtime_e0231.rs`／`tests/trigger_journal_e0211_e0231.rs`（暂停帧 tick 断言翻面）。F1＝tick_count_044 翻面（旧「每步进 +1 含暂停帧／引擎步进体无此累加」勘误退役——EM2 位级重基体 [堆+0x44]++ 100→101＋T6 pair2＝推进支恰 1/空转 0/暂停 0；产品 ++ 移至推进支收割后＝0x6f036ef1 窗）＋rebase_family 显式输入面（堆全节点 due←soft_sub(due,值源)＋tick++；EMU2 12.5⊗10.0=0x40200000 位级；主链挂接沿留＝收割后 due 相对化下一轮比较域证据空洞）＋data[0] 哨兵消解注记（产品从未承载＝零翻面）——F2＝heap_less/heap_pop 读法核对已合（f32 != →IEEE 相等＝ucomiss 相等臂同域；swap 零漂移；stop；返旧根）＝EM3 三向量对拍（0x3F800001 位型保持/seq7 tie 先/8.0 stop 留位）零行为改动——F3＝va 锚（CRT 0x6f001bf0→[0x6fbb8268]=300.0f EM7/四微壳 0x6f036da0..dd0 [容器+0x44]←arg 间接寻址形/钟槽旁族 0x6f036de0..e10/堆 ctor 0x6f02c790）＋VALUE_SOURCE_INIT_BITS＋step_family 供给注记（值源=显式输入域非引擎写方建模）——F4＝CRT 0x6f001e20→[0x6fbb82d4]=299.0f EM6＋FN_TIMER_EXPIRY_BATCH 注记 299 分块全形＋EM8 块序 [299,299,2.0] 显式域对拍（产品无宿主A 消费位不建行为面）＋SESSION_EDGE_DT_BITS=0.1f（0x6fb593bc 三站配对步进注记）——F5＝TIMER_REARM_EPS_BITS=0x38D1B717＋fire_one 末层 amount=max(mod,1e-4f)（旧「mod==0→0.0 登记面」翻面退役；EM5 三向量＋EM4b new_due=soft_add(0,eps)=0x38D1B717 端到端）——F6＝臂D 新落（末层 mod<0 jb 直发＋清零 one-shot 撤布防→free；word16 EMU4d 未报=None 不猜）＋execute_arms_registration 真通道（TimerStart timeout=240/120：帧1 臂A 翻转零登记→帧2 链2 末层延展→帧3 child2 直发+链1 延展+child1 重弹 fires=3＝ExpiredTimerRegistration{0x80204,Extended} 写站；FireExecRecord 无 tier 面＝due 序列承载弹序）。
- **验证**＝jass_tick_exec_e0211_e0231 **35/35**（30 沿守＋新 5：rebase_true_read/heap_order_true_semantics/eps_and_fire_arms/value_source_and_block_dt/execute_arms_registration）＋同域四套件 0 红（tick_runtime 33〔暂停帧断言翻面〕/trigger_journal 5〔同〕/save_restore 8/fmod 9）＋cargo check -p war3 --all-targets EXIT=0＋rustfmt 触及四件幂等（trigger_journal w/crlf fmt 后 CRLF 机械恢复）。三红自纠实录＝臂B child 同收割重弹（引擎同形收割循环重装填）/EM5 阈值域错置改 src=60/cand=60/execute 帧序两次 --nocapture 实证重推（帧3 fires=3＋actions 全 0＝entry=0 handler 缺席面写站先行）。**消费期发现（未决登记）**＝软减核位型分歧：EMU1/EMU2 在档 soft_sub(9.9,10.0)=0xBDCCCCCD 与产品 E-0250 C3 截断式转录=0xBDCCCD00 差 ~51 ulp（对阶截断窗域；12.5−10.0 同指数域两通道一致 0x40200000 无分歧）——产品读法=软核单源对合，0x6f0528b0 与 E-0250 转录逐字节对拍归取证窗。LNK1104 风暴 12 轮（他窗构建竞争）＝--no-run 循环；聚焦口径，全量未跑（多窗口令 2026-12-05）。
- **号位史**＝开工（HEAD=6233232e PKG-R123；对局台账 HEAD blob=14e5c483 末节 R177）认领 R178，班中 HUD-EV8（R178 取证）/Q8B-EV4（R179 取证）/BLIGHT-EV5（R180 取证）/HUD-W9（R181 消费）/Q8B-W3（R182 消费）五窗相继先落保号，本窗认领未落任何提交＝让号干净，blob 构造前重读 HEAD=e6a0be12 末节=182 核定实取 R183；他窗在途件（glue/evtrt/timers.rs、menuflow 全家、mpq、render、ai、unit_anim）零触碰零卷入。
- **沿留**＝软减核 0x6f0528b0 位型分歧逐字节对拍（E-0250 转录 vs emu 真字节，9.9−10.0 域 ~51ulp）；主链重基平移挂接（下一轮比较域自洽）；臂D word[+0x16] 写面（EMU4d 未报）；soft_fmod 整除域（240⊗120）精度单测；TIMER-EV3 沿留五件维持（slot5 宿主身份/FUN_6f035f30 eax/0x6f044500 thunk 上游/0x6fbe40a8 写方域/LoadGame 他机/四微壳运行期调用者）。

## R184（2026-12-08 BLIGHT-W5 对局线纯消费写码窗：E-0278 消费注记七＝增补（BLIGHT-EV5，R180，92f154f8）落码契约 C-B24..C-B29 六件消费；零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID）

- **认领**：消费增补（BLIGHT-EV5）落码契约六件（C-B24 'Acrg' 工厂站级／C-B25
  句柄表对拍／C-B26 slot17 参数面与包装序／C-B27 bit15 转发归属／C-B28 P 复钉
  与勘误候选／C-B29 键三件数据面）；文件面=world_runtime/player_trig_geom/
  blight_core.rs（BLIGHT-W5 段＋`FN_UPLOAD_SINK_6F770710` 与
  `GRID_UPLOAD_MASK_BIT15` 旧注记 C-B27 翻面同步）＋tests/battle_blight_core_e0278.rs w5_* 六测
  扩展＋docs/evidence/e0278.md 消费注记七＋EVIDENCE E-0278 行增补 token＋
  TRACKS TR-BATTLE 段＋本节＋任务记录
  .zcode/plans/battle-blight-w5-20261208.md。开工基线 HEAD=5b6c6a39
  （2026-12-08 本地 main）；共用句柄层与 JASS 分派层继续归其归属窗。
- **C-B24 工厂站级**：`ACRG_FACTORY_BODY`(0x6f46bca0,0x6f46bd64)＋68 条＋E8
  恰 1 站 0x6f4718cb；`ACRG_FACTORY_CHAIN` 十八字段（键 getter 两站／节点解析
  0x6f0219f0／**[节点+0x70] 生成器 push 站 0x6f46bce3**／槽域 0x6f038b20／借出
  0x6f1012b0 edx=1 栈参 (1,−1)／实例槽 0x54／vt slot7 0x1c／is-derived
  0x6f02fbf0／引用计数 +4 inc-dec 站）；`acrg_factory_instance_6f46bca0` 返值
  判定（tag 门＋inc/dec 净不变＋refs==0 析构＋tag 不符/无实例返 0 不触计数）。
- **C-B25 句柄表对拍**：`HANDLE_*` 十六常量（单例 0x6fbe40a8／主表 0xc+0x1c／
  修订表 0x2c+0x3c／stride 8／对象 +4／−2 哨兵〔等值才进命中路径〕／tag +0x18／
  bit31 与 0x7fffffff）＋体 47 条 E8=1064 E9=8＋命中双尾 cmove 站；**对拍口径**
  ＝共用句柄层 game_hud::portrait::handle_pool 单源八项逐值一致＋行为对拍十一例
  （期望按登记位形在测试内独立推导后比对 hp::resolve）；产品不新建句柄层。
- **C-B26 slot17 参数面**：三 callee 体界（0x6f0f2f20 `[ecx+0xc]`／0x6f0f2f30
  `[ecx+0x10]`／0x6f0f2f00 11 条 ret 8 尾跳 0x6f0f2e50）＋跳表 0x6f0f2ee8 六路
  ＋包装四站序＋`SLOT17_PARAM_TAG_SLOTS`{0xc,0x10}＝**q 初装 `Q_INIT_TAGS` 同族
  tag 对**（+agl/+aga）；`slot17_wrapper_6f0f3350` 返调用序（存 [q+0x50]→非零
  派发栈参 (实例,0)→尾委托 [param+0x10]）＋`slot17_dispatch_6f0f2f00` 零直回／
  非零 +0x108。
- **C-B27 bit15 转发归属**：`FN_UPLOAD_SINK_6F770710` 注记翻面（旧「深体／沿留」
  退役）＝壳 12 条 ret 0xc、5 参透传→0x6f771060→0x6f73f140；唯一 E8 站
  0x6f233de1（上传体）；零新行为代码，深体链 e0259 §224 承载。
- **C-B28 P 复钉＋勘误候选**：哈希（31 条／双种子／LUT 0x6f964420 两读站；产品
  算法单源 attack_tail_slots::hash_4cc，LUT 址与 16 项对拍）／槽访问器（6 条
  `[ecx+idx*4+0x58]`、真体止 0x6f1c333e、int3 2B、后继 0x6f1c3340＝**e0165 L41
  归并形精化勘误候选**）／T 原语（or 0x11e00→shl 0xe→软加核 0x6f0529d0 站新增
  ＋常量 cell 0x6fbede8c 沿留）／十六分支 `IPSE_BRANCH_TABLE` 16 项机械对拍＋
  `ipse_target_6f102450` 查表面＋缺省臂 0x6f102668／q 域三件（分配 54 条／hit
  tag 写／处理器三臂）／**K1 勘误候选**＝e0211 L895「kind 1 尾跳 0x6f0307ff」
  实为 kind3 臂（首支 kind1→0x6f030831 call 0x6f02f0e0）／kind1 回收臂哨兵
  0x40190064 与双槽＋卸挂接站 0x6f02f12e（深体沿留）。
- **C-B29 键数据面**：'Babr'＝AbilityBuffData Y104（AuraBlightRegen/unit/undead）
  ＋UndeadAbilityFunc [Babr]（Spelldetail/Buffart/Targetart/Targetattach）＋
  Strings（Bufftip=荒芜光环）＝**不死族荒芜光环 buff**；'Ablr'/'Acrg' 零命中＝
  有效负结论且**检索界保留**（过滤器 ability|buff|worldeditstrings ∧ effective
  23 件名面，清单入 `ABILITY_KEY_SCAN_MEMBERS` 与摘要逐项对拍；阳性对照 'Babr'
  三命中）＋'ACrg' 0x41437267≠'Acrg' 0x41637267＝不同 4CC（ANrf／火焰雨）；
  **打包形注记**＝三键按 getter imm 原值（BE）登记，与十六分支 LE 打包不同族。
- **沿留**：FUN_6f0f2e50 事件表遍历深体六路／FUN_6f02f0e0 kind1 深体／T 原语
  常量 cell 0x6fbede8c 值＋软加核 0x6f0529d0 深体／FUN_6f1c3330 归并 switch 体
  归属（沿留不追）／共用句柄层与 JASS 分派层下游 callee 体（归属窗）／
  'Ablr'/'Acrg' 引擎侧语义名（负结论不外推）。
- **验证**：battle_blight_core_e0278 **38/38**（w1..w4 沿守 32＋w5 新 6；十六分支
  表与 23 成员名面测试期解析 ev5 双摘要逐值对拍）＋同域 battle_player_trig_geom_
  e0327 7/7＋melee_e0278 10/10＋evidence_index_format 5/5＋cargo check -p war3
  --lib 绿（21 warning 全为他窗在途件既有面，本窗零新警告）＋rustfmt 触及双件
  幂等（纯 LF 守恒 0 CRLF）；聚焦口径，全量未跑（多窗口令 2026-12-05）。
- **号位史**＝开工 HEAD=5b6c6a39（对局台账末节 R183 TIMER-W4），本窗认领 R184
  并直接落库（blob 构造前重读 HEAD 与末节核定）；他窗在途件零触碰零卷入。

## R185（2026-12-08 FHDRV-W2 对局线纯消费写码窗：E-0313 消费注记九＝增补（FHDRV-EV2，R171）§C/§D/§F＋增补（FHDRV-EV3，R174）§E/§F/§I/§J 消费落码——world_entry CPU 帧走查合同；零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID）

- **认领**：消费 FHDRV-EV2/EV3 落码契约（帧数据块字段分置／交换块与回存／剪裁
  推弹数值与站序／槽 11 三实参绑定与帧宿主落账）；文件面＝world_entry.rs 契约型
  （`FrameWalkBlock`／`Slot11Params`／`ClipTimeSources`／`FrameHostFrameData`＋
  视口除数常量）＋world_entry/frame_walk.rs 走查体重写（`walk_tree`／`clip_band`／
  `viewport_quad`）＋world_entry/drive.rs 槽 11 臂签名＋tests/
  world_entry_fxhost_e0231_e0313.rs 扩五面＋docs/evidence/e0313.md 消费注记九＋
  EVIDENCE E-0313 行开发 token＋TRACKS TR-BATTLE 段＋本节＋任务记录
  .zcode/plans/battle-fhdrv-w2-20261208.md。开工基线 HEAD=666dcaab
  （2026-12-08 本地 main；对局台账末节 R184 BLIGHT-W5）；game_input／render
  frame_splat／选圈池／GPU 出帧／计时堆／存读档归其他窗口零触碰。
- **帧数据块字段分置**：`FrameWalkBlock`＝dt_p1（[0] 派生 dt）／fraction_p2
  （[1] 归一化分数）／rect_a（[2..6] 帧序 `[y0,x0,y1,x1]`）／rect_b（[6..10]）／
  flip_2c（[0xb] 翻转）；递减减数＝`dt_consumed_6fbb9e18` 分离字段（DAT_6fbb9e18
  写方沿留）；`FrameWalkState` 块种子改由 `block.fraction_p2` 显式承接（旧
  `block_dt_seed` 退役＝p1/p2 不再混同）。
- **交换块与回存**：翻转支＝slot48 桩（0x6f09b940 `xor eax,eax; ret 4`）零初
  →基 A 全局 DAT_6fbb9dfc/e00 换出 [0,0]（站 0x6f0992d5/db）、尾换回（0x6f0995ca/
  d0）＋[0xb]=saved；矩形 A 支换入→剪裁推栈（三 call 站 0x6f099342→0x6f099377→
  0x6f0993d7）；矩形 B 支换入；子链递归（站 0x6f09947a，同块共享）后逆序回存
  B（0x6f0994d6 邻域）→A＋视口重算＋非退化门弹栈（0x6f0994d6/541/5a6，门
  `[2]<=[4]∧[4]≠[2]∧[3]<=[5]∧[5]≠[3]`）→翻转→首走 latch（0x6f0995e8/5f0）。
- **剪裁推弹数值与站序**：`clip_band`＝FUN_6f098690 全式（u=[+0x70]·fps、
  v=([+0x6c]+[+0x70])·fps；FPS 轨恰 0.0 等值早退保调用方预置 (0.0,1.0)〔门零
  0x6f950d84＋jnp 0x6f0986cd〕，NaN 落体）；`viewport_quad`＝FUN_6f78a1d0 体钉
  （out0/out2÷0.8f@0x6f97b49c、out1/out3÷0.6f@0x6f97b498；staging
  `[p1[3],p1[2],p1[5],p1[4]]`→内存序 9e28/9e2c/9e30/9e34）；推参
  (vp0,vp2,vp1,vp3,1−v,1−u)、弹参 (…,0,1.0)（FUN_6f0e3980 设备壳 vt+0x48）。
- **槽 11 三实参绑定＋帧宿主落账**：派发复门 `&3==0` 后快照 `(*param_1,
  param_1[1], param_1+6)`（站 0x6f099427..446）＝`Slot11Params{dt_p1,
  fraction_p2, rect_b_p3}`；根臂（CGameUI 帧宿主）内落账
  `fraction_13c←p2`（0x6f0a2324）、`inner_rect_12c←p3`（0x6f0a2330 movdqu）、
  `traversal_p1←p1`（遍历实参 p1 非负分数，EV3 §J）；子控件派发不改写宿主落账；
  槽 12/13 事件沿守（体未转录零臂）。
- **勘误登记**（不改他档原文）：FUN_6f098c20＝walk 全树递归计数体（`inc [edi]`
  逐节点＋子链递归＋dt 透传，**非帧时差测量**，EV2 H.4 标签勘误）；wf 析构通道
  FUN_6f361130（vt 0x6f98dcd0 slot1 vector deleting dtor 包装）／FUN_6f3602f0
  （wf 析构核；0x6f36031b 为析构置基 vt）＝调用场景未闭，只登记不接臂。
- **沿留**：上游根实例槽 9 派发站（EV6 §D.1 不造；产品 cgameui_present 门内直入）／
  p1 派生 dtime 帧宿内来源 [+0x23c]（U-FH-4 邻域，显式输入）／负分数消费者
  FUN_6f0a27a0 族（只落 [+0x13c] 写入事实）／0.8·0.6 异除数几何理据／槽 46/47/48
  callee 体（`boundary_rect`/`inner_rect`/`flip_bit_c` 显式输入）／析构通道调用场景。
- **验证**：world_entry_fxhost_e0231_e0313 **18/18**（新五面：十三嵌套交换/回存
  全 journal＋终态块/翻转/基 A 逐值／十四兄弟帧分数传播 [0.02,d1,d2] 终 d2−0.005／
  十五剪裁预置早退（fps 0 保 (0,1)）与数值站序（fps 25 u/v 公式值）／十六退化矩形
  抑弹留推／十七帧宿主 p2/p3/p1 落账＋B 回存）＋同域 world_entry_e0231 10/10＋
  battle_fx_env_e0313d 12/12＋cargo check -p war3 --lib EXIT=0＋rustfmt 触及四件
  `--check` EXIT=0（纯 LF 保持）。聚焦口径，全量未跑（多窗口令 2026-12-05）。
- **号位史**＝开工 HEAD=666dcaab（对局台账末节 R184 BLIGHT-W5），本窗认领 R185
  并直接落库（blob 构造前重读 HEAD 与末节核定）；他窗在途件（menu minimap 线
  glue/menuflow/render 十余件 M 态）零触碰零卷入。

## R186（2026-12-08 INPUT-W4 对局线纯消费写码窗：E-0313 消费注记十＝增补（FHDRV-EV3，R174）§A＋E-0335 Q3 消费落码——CWorldFrameWar3 slot10＝FUN_6f3683f0 世界拾取单次分派契约；零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID）

- **认领**：slot10 站级契约（窗口 0x6f3683f0–0x6f368478）单次分派落码；文件面＝
  game_input/worldframe.rs（`WorldPickupPoint`／`WorldPickupRectGate`／
  `WorldPickupStep`／`WorldPickupOutcome`＋`world_pickup_dispatch`＋
  `cframe_slot10_rect_self_test`）＋game_input/layout_anchors.rs（尾壳 VA＋
  0xb4/0x54/0x24/0x28 域锚）＋game_input.rs re-export＋tests/
  battle_input_e0335.rs S9 段＋docs/evidence/e0313.md 消费注记十＋
  docs/evidence/e0335.md 消费注记五＋EVIDENCE 两行开发 token＋TRACKS TR-BATTLE
  段＋本节＋任务记录 .zcode/plans/battle-input-slot10-20261208.md。开工基线
  HEAD=3768c1bf（菜单台账末节 R126）；world_entry／CGameUI 注入链／选圈贴地／
  FUN_6f36ec40 深体归其他窗口零触碰。
- **返回值顺序（钉住）**：①首个矩形查询进 EDI（0x6f368428 `mov edi,eax`）；
  ②门放行后 0x6f36845c `mov edi,eax` 把 FUN_6f36ec40 返值**整寄存器覆盖**到
  EDI；③末段 FUN_6f0a22b0 非零时 0x6f368468 `mov ecx,1`＋0x6f36846d
  `cmovne edi,ecx` 置 1；④0x6f368470 `mov eax,edi`／`ret 4`。
- **「三查询 OR」勘误**（不改他档原文）：E-0313 §A「L5 返回 edi（三查询 OR）」与
  FHDRV-EV3 摘要 §1 同述不合字节——窗口内零 `or` 写回。净效果恰为
  `pickup≠0 ∨ rect_hit`，成因是 L4 与 L2 判同一矩形谓词（同 `[wf+0xb4]`、同点，
  L4 非零 ⇔ L2 非零），非三查询求并；**门开放且拾取返 0 覆盖首个矩形命中**为
  真实中间态，产品以 `edi_after_pickup` 保留、`tail_rect_result` 承载 L4 值、
  `steps` 记站序（门关时无 Pickup 站）。
- **门与矩形面**：门＝`[wf+0x1c4]≠0 ∨ [wf+0x390]≥0.12f`（`comiss`＋`jb`：
  严格小于才跳、等值放行；**NaN 无序 CF=1 故 `jb` 取跳**＝跳过拾取，与 `>=` 在
  NaN 下同为假）；矩形＝`[+0x54]` 有效标志（E-0297 事实㉓「已求值且与屏有交」）
  ＋`[+0x48,+0x50]×[+0x44,+0x4c]` 闭区间（复用 glue::mousehit 单源）。
- **显式界限**：FUN_6f36ec40 深体（含 `[wf+0x1c4]` 第三写站 0x6f36ef68）与缓存
  坐标第二臂 FUN_6f36f210＝回调/不接；FUN_6f0a22b0 深体其余门位未转录＝回调，
  缺省只承载已证「同点同矩形再判」；帧树递归分发 0x6f0996e0 不造（沿 R185 口径）。
- **验证**：battle_input_e0335 **16/16**（S9 五面：窗口字节与返回序／强放行·
  0.12f 上下等值·NaN／门关跳过拾取／闭区间与 +0x54／覆盖回填与尾强制 1）＋
  battle_input_e0335b **9/9**＋battle_input_e0335c **10/10**＋cargo check -p war3
  --lib EXIT=0（21 warning 全为他窗在途件既有面）＋rustfmt 触及四件 `--check`
  EXIT=0（worldframe.rs/layout_anchors.rs/test 纯 LF 保持；game_input.rs 既有
  CRLF 未动）。聚焦口径，全量未跑（多窗口令 2026-12-05）。
- **号位史**＝开工 HEAD=3768c1bf（菜单台账末节 R126），本窗认领 R186 直接落库；
  他窗在途件（render/selection_circle、terrain_cliff_fallback、world_runtime/
  unit_anim、script_runtime 等 M 态）零触碰零卷入。

## R187（2026-12-08 UANIM-W6 对局线纯消费写码窗：E-0336 增补（UANIM-EV5，R158）面④ 消费落码——创建漏斗两入口同源＋新单位独立站立请求 vt[0x8c](4,0,0)；零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID）

- **认领**：EV5 面④（e0336.md 行 270–276）＝CreateUnit 臂续段直连 0x502 包装→共享建单位体→初始化体尾段
  出生→站立；包装成功后的独立 stand 请求为新消费面。文件面＝`world_runtime/unit_anim/engine.rs`（`creation`
  子模块常量/站表＋`create_station`）＋`unit_anim/lifecycle.rs`（`birth_stand_chain` 抽体，签名零变）＋
  `unit_anim/present.rs`（`apply_birth_stand` 改调 `create_station`）＋`unit_anim/mod.rs`（模头消费行）＋
  `script_runtime/tick_exec/native/units.rs`（两入口单点 `mark_creation_station`）＋`tests/
  battle_unit_anim_e0336b.rs`（(b2) 三测＋(b) 锚改）＋`docs/evidence/e0336.md` 消费注记四＋EVIDENCE E-0336
  增补 token＋TRACKS 段＋本节＋任务记录 `.zcode/plans/battle-uanim-w6-20261208.md`。
- **漏斗与站点（钉住）**：arm `FUN_6f1deef0` 真体续段（`func_end=0x6f1def0d` 恰为首个 `jne` 目标＝ret 截断
  伪影）站 **0x6f1def2e** `e8 ed 1f 45 00`→`FUN_6f630f20`；包装 `push -1; push 1; push 0x502`（站 0x6f630f28）
  →共享体 **0x6f630f36**；共享体站 0x6f65a3be 无条件 `call [vt+0x1ac]`→初始化体 `FUN_6f66c930` 尾段
  **0x6f66ceb9**（出生→站立(记录,1,1)）。AtLoc `FUN_6f1def50`：`FUN_6f1d0010` 定位→null 早退（0x6f1def62
  `jne 0x6f1def68`）→解包尾调 arm（E-0253 §3）⇒ 两入口同漏斗、同请求集。
- **独立站立请求**：包装体成功支 0x6f630f41–55＝`mov edx,[esi]; mov ecx,esi; push 0; push 0; push 4;
  mov edx,[edx+0x8c]; call edx; fstp st(0)`（站 0x6f630f45/47/49/4b/51/53）⇒ `vt[0x8c](4,0,0)`
  （tag stand／旗 0／mode 0），时长丢弃；空支 0x6f630f3f `je 0x6f630f57` ⇒ 失败不投、返 0。
- **0x502 勘正落地**：共享创建 kind（CreateUnit 与 CreateCorpse 同经此包装）——`creation::CREATE_KIND_SHARED`
  与 `attack_chain::chain_va::CORPSE_KIND` 同值以测试期值断言锁同源，造尸域命名不改。
- **三处站点不合并**：`build_sprite`（建精灵体 S8.1–S8.2）／`request_birth_stand`（`FUN_6f66b7b0` 其余 E8 方
  直呼，无尾站）／`create_station`（0x502 包装）。登记载荷语义＝「经 0x502 包装的创建站」，不推广到共享体
  其余 30 方（生产/召唤完成/造尸/读档重建等无尾站）。
- **零请求面**：`h==0`（共享体返 0／null 玩家门 `FUN_6f1d03d0`／null 位置 `FUN_6f1d0010`）⇒ 不登记、零新增请求。
- **交接引用（零行为）**：面⑤ 0xd019f 十站分类（真投递方 `FUN_6f65c480` slot3 stub＋Cargo 族两 E8 直呼；
  余八站＝订阅/接收端）归死亡链与宿主侧窗；面⑥ `FUN_6f3613d0` re-init 链全形与「arg=0xfff」勘正
  （0xfff 不进实参、站后订单掩码并入）归存读档/重显窗。存读档与帧走查不在本窗。
- **验证**：`battle_unit_anim_e0336b` **16/16**（新 3＝ev5_creation_funnel_pins／creation_station_emits_
  trailing_stand／native_create_entries_register_creation_station；锚改 1＝创建站两站→三站）；先红后绿双证
  （撤尾站 ⇒ 三站锚红 left [(140,0,512,1),(144,4,0,1)]；撤 AtLoc 登记 ⇒ 同源登记断言红）；同域回归
  `battle_unit_anim_events_e0336` 24/24、`battle_unit_anim_e0336c` 8/8、`battle_unit_anim_e0332` 19/19、
  `battle_unit_anim_integrate_e0332` 12/12、`melee_world_units_e0253` 3/3、`attack_chain_e0257_e0247` 47/47、
  `battle_unit_attrs_e0318` 7/7、`death_source_e0263` 6/6；`cargo check -p war3 --lib` EXIT=0。聚焦口径，
  全量未跑（多窗口令 2026-12-05）。
- **沿留**：①ByName 两臂（0x6f1defa0/0x6f1defd0，名→id `FUN_6f0516f0`+`FUN_6f1c2870`）产品入口在
  `unit_attrs_natives/q5_q6.rs`（非本窗文件范围），请求集同本窗、接线归其归属窗；②共享体其余 30 方无尾站；
  ③`FUN_6f1c3200`/`FUN_6f2651d0` 句柄注册深体与 `FUN_6f0527e0` 朝向归一；④创建后首帧环可见态
  （尾站替换路截队至深 1、环头＝stand）静态推论，运行期需他机配方；⑤init 块真值维持缺省零登记。
- **号位史**＝开工 HEAD=9f212a0c（对局台账末节 R185）认领 R186；班中 INPUT-W4（R186，68f94b2a）先落，
  本窗**让号顺延 R187**（blob 构造前重读 HEAD 与末节核定）；他窗在途件（render/selection_circle、
  terrain_cliff_fallback、worldrender 任务记录等 M 态）零触碰零卷入。

## R188（2026-12-08 INPUT-FHDRV-EV 对局线纯取证窗：INPUT-W4（R186，消费注记十）沿留六件清账——E-0313 增补（FHDRV-EV4）；零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID）

- **认领**：消费注记十沿留六件（拾取内层深体／缓存坐标第二臂／CFrame 槽10 其余门位／CGameUI 注入链／帧树递归分发 0x6f0996e0／选圈贴地与 world_entry 帧走查）。查库先行命中即引：FUN_6f36ec40 7,660B 伪码 dump（`_dump/e0260/0x6f36ec40.c`）、FUN_6f36f210 327B dump、FUN_6f0a22b0 伪码全文（e0244 job k raw results[0]）＋e0059/e0297/e0304/e0170/e0335/e0335c/e0264 增补系；④⑤无在库体＝真空洞投本班零桥探针。
- **①拾取内层 FUN_6f36ec40**（体界 [0x6f36ec40,0x6f36f203) 1,475B）：门序＝锁域 [wf+0x168]≠0 早返 1→FUN_6f35ef40 锁 init→CGameUI 双门（`mov eax,[0x6fbe4238]` A1 站 0x6f36eca1＋`cmp [eax+0x3e0],0` 0x6f36ecb5）返 0→访问器 FUN_6f34f3a0(1,0)＋hover/tip FUN_6f368d60；四模式使能链（FUN_6f350bb0×4）＋光标类计算（0x31→0x35→|0x80→位折叠→默认 0x20000）＋FUN_6f366950 站 0x6f36ef0d（实参 (this,u,v,&光标信息8d,mode==0,0)）；三分支＋**[wf+0x1c4] 读站 0x6f36ef25（恰 1）＋清零写站 0x6f36ef68（`mov dword [esi+0x1c4],0`）＝门翻转体唯一写 1、本体消费后清 0**；事件发射＝FUN_6f1fdaa0→push 0x1a0066→ctor B→u/v 零哨兵分支 ctor A/C/D→**wf slot4 fire `call [eax+0x10]`×4**；TRefCnt 释放族 dec+dtor 各×8。
- **事件 ctor 族（新）**：FUN_6f35ee00＝定 tag 0x1a0067（0x6f35ee09）、FUN_6f35eea0＝tag 参 `[ebp+8]→[ecx+8]`、FUN_6f35ef60＝定 tag 0x1a006a（0x6f35ef69）；事件对象布局 [+4]=0/[+8]=tag/[+0xc]=0/[+0x14]=0；tag imm 普查（0x1a0064..0x1a0068 全站表）在档摘要。
- **②第二臂 FUN_6f36f210**（60B 全录）：`movq [0x6fbb9e04]` 装 {x,y}→**[0x6fbb9e0c] 死载存 [ebp-4] 不入参**→call FUN_6f36ec40（0x6f36f243，ecx 穿透）→ret；E8 caller 唯一＝0x6f372611∈**真身 FUN_6f372590**（142B 无 55 8b ec 序言；访问器门 0x6f372597→读 [eax+0x3c8] CCommandBar＋[+0x3bc] wf→imm 0x1a0066×2＋0x1a0067×2→尾 call 第二臂；真身 E8 callers=0＋.rdata×1 表驱动）。heur back_prologue 对 0x6f372560 误归属＝勘误候选。
- **③CFrame 槽10 FUN_6f0a22b0**（67B 全录）：+0x108 门（0x6f0a22b6）==0→xor eax;ret 4→坐标 [p1+0x24/0x28]→`add ecx,0xb4`（0x6f0a22ca imm32 形）→FUN_6f0bd460（0x6f0a22e8）→ret 4；与 e0244 raw 伪码/e0059 槽10 行/e0297 S5 三源对合（双门同字段两道）。
- **④⑤分发体 FUN_6f0996e0**（体界 [0x6f0996e0,0x6f09987a) 410B；ret 4）：门 `test byte [this+0xb0],3`（0x6f099710）互斥→翻转位 ([this+0xc]>>3)&1；翻转位=1 自测块＝slot48（0x6f099780）→slot10①（0x6f09978b）→slot46（0x6f0997b0）→局部变换对象 [ebp-0x44]=vt 0x6f956574（0x6f099741）坐标归一（`x'=max([事件+0x24]−原点,0)−尺寸`、y' 同形，comiss+ja 钳 0）；子链＝容器头 [this+0x18]→**自递归站 0x6f099824**（实参 `cmove` 择变换对象/原事件）；尾自测 slot10②（0x6f09984f 恒原事件）→返命中帧/0。
- **注入链闭合（FUN_6f09be30 尾窗全录，体界 [0x6f09be30,0x6f09bf7b)）**：根槽9 walk（0x6f09bf29，e0304 ㉝ 复钉）→**push 0x6fb66308（鼠标事件镜像域头＝新锚，站 0x6f09bf36）→call FUN_6f0996e0（0x6f09bf3b）**→返 0＝旧 [0x6fbb9d8c] slot35 停用通知（0x6f09bf65）＋清零（0x6f09bf6b）；命中帧≠接管者→**FUN_6f09cf40（0x6f09bf4e）切 [0x6fbb9d8c]**＝slot10 世界拾取每帧驱动链闭合（INPUT-W4 U-FH-2 上游半边）；头窗＝帧率门 [0x6fb662e4]（0x6f09be34）/帧数据[0] 写（0x6f09be46）/帧数据[1] 种子读 [9e14]→[9dd0]（0x6f09be4e/56＝EV2 §D 拷入站字节坐实）。
- **⑥归口（表驱动定谳）**：FUN_6f637730/6f637630 E8 callers=0＋.text imm=0；.rdata 恰各 3 站＝三张类分派表固定槽 slot96(+384)/slot104(+416)：表尾名串 **"CSelectable"**（[0x6fa4a118,0x6fa4a2c4) 107 项）／**"ItemShadowFile"**（[0x6fa4a2ec,0x6fa4a4a4) 110 项）／**"CDestructable"**（[0x6fa4ffbc,0x6fa50170) 109 项）——贴地每帧站＝可选中族分派表成员，表读取方沿留（选圈/世界渲染归属窗）；world_entry 帧走查驱动＝FUN_6f09be30（R185 上游锚补全）；贴地机制本体（GEAR ImageWalkableZOffset→FUN_6f76f520/540）e0264 已档零重复。
- **勘误候选（3，不改他档原文）**：①EV2 §B「bit4 写方含 0x6f0996e0 派发体」＝0x6f0998e0/0x6f099900 实为独立小包装（int3 界 16B/17B：or/and [ecx+0xb0]＋call FUN_6f09c170/bf80；E8 callers 29/1）；②EV2 §A 第二臂 9e0c 读法精化＝死载不入参＋caller heur 误归属＝真身 FUN_6f372590；③e0335 Q3 ca 臂镜像基址补全＝0x6fb66308。
- **验证**：零桥探针 `probe_e0313i_fhdrv_ev4_static.py`（sha256 `096181f53ee90b9b2e86c17ab9cc0d82026360081f76665390b992f679692b54`）→摘要 `evidence/summaries/e0313i-fhdrv-ev4-static.txt` **54/54**（35,001B，双跑同哈希 `82f2de75219c1bcac1a0fb2dddec921ad58b2b3ababee8ef1db8fa0403271829`）；evidence_index_format 提交前另跑；纯取证窗零 crates/（全量不适用）。桥冷（驱动未运行）＝全程零桥（EV2/EV3 同例），未预热。命名注记＝任务书示 e0313e 前缀位已被 fxenv-ev5 占用，按系列顺延 e0313i（g/h＝fhdrv ev2/ev3）。
- **沿留**：①接口表读取方（slot96/104 逐帧驱动体）②FUN_6f372590 读取方与 hover 事件序、ctor D（FUN_6f210b30）体级、泛用 ctor 0x6f35edb0 唯一站宿主③vt 0x6f956574 类身份与 slot46/48 深④0x6fb66308 镜像域全字段（+0x4..+0x30）⑤FUN_6f36ec40 result==1/2/else 业务名（dump 转录级）。
- **账目**：`docs/evidence/e0313.md` 增补（FHDRV-EV4）节（工作树直列追加，纯 LF 保持）＋EVIDENCE E-0313 行增补 token＋TRACKS TR-BATTLE ⓪ R188 段＋本节（三共享档 BLOBFILE 自 HEAD=bc312b36 字节构造、CR 守恒）＋任务记录 `.zcode/plans/battle-input-fhdrv-ev-20261208.md`。号位史＝开工 HEAD=bc312b36（台账末节 R187＝UANIM-W6），认领 **R188**；他窗在途件（menuflow/render/EVIDENCE·TRACKS 工作树 M 态等）零触碰零卷入。

## R189（2026-12-08 Q8B-EV5 对局线纯取证窗：E-0319 增补（Q8B-EV5）＝增补（Q8B-EV4，R179）沿留八组清账定谳；零桥探针 52/52 双跑同哈希、零 REA job、零 War3.exe 启动/attach、零运行期探针、零 crates/ 触碰、零新 E-ID）

- **认领与号位**：开工 `HEAD=9814dcdb`（末节 R187），班中 `INPUT-FHDRV-EV`（`f2d0c8ea`）先落保号 R188，本窗按先落保号/后到让号顺延认领 **R189**。任务＝将 `docs/evidence/e0319.md` 增补（Q8B-EV4，R179）沿留清单八组全量取证定谳（BNet 动态 tag 运行期值域他机项维持登记除外），交付落码契约 **C31–C38**。
- **取证件**：零桥探针 `evidence/parsers/probe_e0319q8e_ev5_static.py`（sha256 `44dc80e2…b4dd`，**52/52 PASS**；首跑 51/52 抓出 `0x6f12063a` 实为 `Storm!#503` 非 `#502` 自纠）→摘要 `evidence/summaries/e0319q8e-ev5-static.txt`（44,923 B / 1,059 行纯 LF，sha256 `722f9c9e…b3e6`，`--check` 两跑逐字节一致）。查库命中即引＝E-0319 本档四节＋E-0316＋E-0320 ①＋E-0317＋E-0214 `e0214-rtti-vtables.txt`＋E-0219（零重复取证）。
- **核心定谳八组**：
  - ①**G1 SaveComplete 另一 caller 伪锚勘误→`FUN_6f30f040`**：EV4 `0x6f30f0c8` 落在 `0x6f30f0c5`（`8b 9f cc 02 00 00`）内部 +3B，真体 `FUN_6f30f040`（215B/72 条）经 `FUN_6f30c230`（bit7 分表查项）标记成员 `[+0x40]=1`/`[+0x44]=ok_flag`，遍历双指针表全员回复后调 `FUN_6f30b460(session, slot, all_ok)`；E8 恰 2 站（`FUN_6f251800` 包处理器 / `FUN_6f310380` 掉线传 0）。附加勘误：`0x6f986ac4` 实为 `.?AVCNetEventSaveComplete@@` vtable（`COL=0x6fa82e98`），非事件名字符串。
  - ②**G2 容器 RTTI＋slot2/slot1**：`vt 0x6f96ffbc` = `TSHashTable<CampaignDataReg, HASHKEY_STRIPACKED>`，姊妹 `vt 0x6f96ffd0` = `CGameCacheManager`；`slot2=FUN_6f2082a0`（43B scalar deleting dtor）；`slot1=FUN_6f21b860`（221B `NewNode`：Storm!#401 分配 `0x48`B `CampaignDataReg` `vt 0x6f96fe8c`＋`FUN_6f1ff520` 构造内嵌 `TSHashTable<MissionDataReg>` `vt 0x6f96fe78`＋置 `[+0x44]=0`＋桶头插）。
  - ③**G3 深体与自动扩容门**：`FUN_6f21c100`（`FUN_6f219b90` 首建 4 桶 `mask=3`＋`FUN_6f21fca0` 压力衰减 3/链长 >13 触发倍增重哈希，上限 `mask=0x1fff` 8192 桶）；`FUN_6f221180`/`FUN_6f21c880`（`MissionDataReg` 特化）；`FUN_6f206b10`（`FUN_6f2f20e0` `[store+0x238] >= 0x1778` 版本门控制 String 计数与子表）。
  - ④**G4 `+0x1c`/`+0x44` 与 `FUN_6f1fbe80`（补闭未决⑧）**：`CampaignDataReg+0x1c` = `MissionDataReg` 表、`+0x44` = `mission_count`（`FUN_6f214ff0` 递增）；`MissionDataReg`（`0xf8`B，ctor `FUN_6f201e80`）五型独立子表 RTTI 全闭（Int/Real/Bool/Unit/String），E-0319 未决⑧销案；`FUN_6f1fbe80`（270B）与写侧 `FUN_6f1fd040`（198B）毒化上限 `0xffff0` 与 16 位计数循环镜像对合。
  - ⑤**G5 存在性对偶**：`FUN_6f156550`（目录：`test al,0x10; je->0`）与 `FUN_6f156850`（非目录文件：`test al,0x10; jne->0`）32B 严格对偶，共用 `FUN_6f156c60` → `KERNEL32.dll!GetFileAttributesA`（IAT `0x6f94e194`），印证 E-0316 并记 E-0219「薄会话门」为勘误候选。
  - ⑥**G6 路径规范化链五体**：`FUN_6f1e77e0`（`[CGameState+0x30]+0x34` bit3 门，0 进 `CustomSaves`）、`FUN_6f1c2ec0`/`FUN_6f1cb4e0`（`DAT_6fbe4240` 覆盖路径源）、`FUN_6f154050`（`Storm!#572` 裸文件名）、`FUN_6f1fb720`（`Storm!#506` 原地剥扩展）、`FUN_6f2a2070`（Save 三分支，对合 E-0320 ①）＋11 枚 Storm IAT 桩核验。
  - ⑦**G7 `CTurnsSyncStore` 继承链**：`vt 0x6f986848` = `Net::CTurnsSyncStore` → `CDataStoreCache<1460>`（`0x6f973210`）→ `CDataStore`（`0x6f95211c`），11 虚槽仅覆写 `slot4=FUN_6f306cd0` 与 `slot7=FUN_6f311ee0`。
  - ⑧**G8 初始化与清理原语三体**：`[0x6f973210]=FUN_6f2522a0`（内联 `+0x18`/`0x5b4`）、`[0x6f973214]=FUN_6f2521a0`（非内联堆释放＋清 buf/cap）、`[0x6f952120]=FUN_6f04de90`（`cap!=0` 释放＋全清三字段，两段析构无二次释放闭环）。
- **交付与沿留**：落码契约 **C31–C38** 入 `docs/evidence/e0319.md`；勘误候选三则旧证原文不动归归属窗复核；`FUN_6f30e610` BNet 动态 tag 运行期值域（他机项）维持登记。
- **账目与验证**：`docs/evidence/e0319.md` 增补（Q8B-EV5）与认领节（纯 LF）＋`EVIDENCE.md`/`TRACKS.md`/本台账三件全 BLOBFILE 自 `HEAD=f2d0c8ea` 字节构造＋任务记录 `.zcode/plans/battle-q8b-ev5-20261208.md`；探针 **52/52 PASS**、摘要双跑同哈希、`evidence_index_format` 规则预验与实跑全绿；全量未跑（多窗口令 2026-12-05）。

## R190（2026-12-08 UANIM-EV6 对局线纯取证窗：E-0336 增补（UANIM-EV6）＝R187（UANIM-W6）沿留五面清账定谳；零桥静态 18/18＋真字节 10/10 双跑同哈希、零 REA job、零 War3.exe 启动/attach、零运行期探针、零 crates/ 触碰、零新 E-ID）

- **认领**：清账 `docs/evidence/e0336.md` 消费注记四（R187）五项沿留并交付落码契约 C-EV6-1..C-EV6-5；文件面＝`evidence/parsers/probe_e0336e_uanim_ev6_{static,emu}.py`＋`evidence/summaries/e0336e-uanim-ev6-{static,emu}.txt`＋`docs/evidence/e0336.md` 增补（UANIM-EV6）＋共享三文档 BLOBFILE（`EVIDENCE.md`/`TRACKS.md`/本台账）＋任务记录 `.zcode/plans/battle-uanim-ev6-20261208.md`。共享 REA 桥冷已报用户、全程未预热未投 job。
- **① ByName 接线（C-EV6-1，交叉 E-0251/E-0253 §3/E-0318）**：`CreateUnitAtLocByName`=`0x6f1defa0`（站 `0x6f1defc4` `89450c5de983ffffff` 覆 `[ebp+0xc]` 尾跳 `0x6f1def50`）、`CreateUnitByName`=`0x6f1defd0`（站 `0x6f1deff4` `89450c5de9f3feffff` 覆 `[ebp+0xc]` 尾跳 `0x6f1deef0`）——**勘正 EV5 摘要行 594/607 两标签互反与 `jne` 截断**。`FUN_6f1c2870` 名查失败返 `-1`⇒两臂先于 `loc`/`player` 门直接返 `0`。产品 `q5_q6.rs:861-894` 现漏 `mark_creation_station(h)` 且 `AtLocByName` 先判 `loc` 后判 `typed_unit_id`⇒后续消费窗升 `mark_creation_station` 为 `pub(crate)` 接入两臂并调正门序。
- **② `FUN_6f630f20` 全 5 站＋共享体 30 方普查（C-EV6-2）**：`FUN_6f630f20`（唯一带无条件 `vt[0x8c](4,0,0)` 的 0x502 包装）全镜像恰 5 E8 / 0 E9 / 0 dw：`CreateUnit`（漏斗 4 名）、`CreateBlightedGoldmine`×2（`'ngol'`@`0x6f1dd93d` 隐藏＋`'ugol'`@`0x6f1dd965`）、`CreateCorpse`（`0x6f1ddab0@0x6f1ddaeb`，**顺勘 `e0328.md` 行 90 记 `0x6f1dd9e0` 笔误**）、`PlaceRandomUnit`（`0x6f222910@0x6f2229ef`）——**勘正 R187 沿留把后三者归入无尾站集合的读法**；真直调 `FUN_6f65a140` 的 JASS 创建 native 为 `RestoreUnit`（`0x6f227d92`）。共享体全 31 站 CFG 定界 **31/31（0 UNRESOLVED）**（修复 `[20]` 指令内 `0xCC` 伪切分→`CAbilityElementalFury::vt+0x428`，18 站归 RTTI）；其余 30 站 **0 站带无条件 `(4,0,0)`**，唯二异形后继=`[10] FUN_6f52ce40`（`'Aegm'` 条件 `(4,0,1)`）与 `[22] CAbilityExhume`（腐朽 `(2,0x200,1)`），余 28 站（含 `[01]`/`[25]` 全一跳上游）零动画。
- **③ 句柄注册深体与朝向链（C-EV6-3，交叉 E-0211V/E-0318 V5/E-0250 增补三·六·八）**：`FUN_6f2651d0(obj, param_2)` 句柄基 `0x100000`、空闲栈 LIFO、幂等查不增 `[slot+0]` 不覆 `[slot+8]`、挂 `0x80267` 监听；`FUN_6f26c6a0@0x6f26c6c8` 检 `[slot+8]≠0` 才调 `vt[+0x5c]`（单位传 0、计时器传 1；E1 4/4 真字节）。**勘正 R187 表述**：`FUN_6f0527e0(&rad,&deg,0x6fb5943c)` 实为 `soft_mul(deg, 0x3c8efa35)` 度→弧换算非归一；**真实朝向归一在下游 `FUN_6f10c720`**（`FUN_6f634ef0`→`FUN_6f03d5c0`→`CPoPosCl::vt+0x4c`）：`|x|≥2π` 调 `FUN_6f053df0` (`soft_fmod`)、`x<0` 调 `FUN_6f0529d0` (`soft_add(+2π)`) 写 `[P+0x8c]` 再由 `FUN_6f11d440` 对齐 `[P+0xc8]`（E2 13+4 点 0 ULP，含 `+2π→0x35490fdb`／`-2π→0x40c90fdb` 软倒数表微段特性）。
- **④ 首帧环可见态静态闭环（C-EV6-4）**：`FUN_6f66c930@0x6f66ca86`→`FUN_6f634ef0`→`FUN_6f6a0d80` 当场建精灵（S8.1/S8.2）→`0x6f66ceb9` 出生站立→后段及 `FUN_6f65a140` 尾段零动画调用→`FUN_6f630f20@0x6f630f51` 无条件 `vt[0x8c](4,0,0)` 截队至深 1 `[stand]`。E3 真字节双组对照：经包装组首帧 `FUN_6f183a30` 选中 `stand(4)`、直调无尾站组选中 `birth(0)`。运行期观察（首帧前外部介入与 E-0332 未决 4）维持登记归他机。
- **⑤ `init 块` 真值终裁（C-EV6-5，推翻 R141 EV4 定谳）**：EV4 仅扫 `mov` 漏检 `FUN_6f65aea0` 处 `0x6f65b0ad`/`0x6f65b0bc` x87 **`fstp [ebx+0x184]/[ebx+0x188]`**，故「帧栈残留拷贝」定谳作废。五列完整 SLK 链闭环：`block_6c`=`units\UnitData` `"movetp"`（`FUN_6f65b3c0`）、`f2f8`=`units\unitUI` `"walk"`（`FUN_6f680d40`）、`f2fc`=`units\unitUI` `"run"`（`FUN_6f6786e0`）、`f280_bit4`=`units\unitUI` `"scaleBull"`（`FUN_6f679fd0`）；附证 K5 门 `[block+0x68]`=`units\UnitBalance` `"spd"`（`FUN_6f64d5f0`）；仅类型表 miss 回退 0/0.0f（E4 零替身真字节验证）。后续消费窗应以对象库 SLK 实值取代缺省零登记。
- **验证**：`probe_e0336e_uanim_ev6_static.py` **18/18 PASS**（`e0336e-uanim-ev6-static.txt` 49,562 B，双跑同 sha256 `50ff93f7…ce6e`）；`probe_e0336e_uanim_ev6_emu.py` **10/10 PASS**（`e0336e-uanim-ev6-emu.txt` 4,552 B，双跑同 sha256 `90a3f6a1…caa7`）；`evidence_index_format` **5/5**。全量未跑（纯取证窗零 `crates/` 触碰；多窗口令 2026-12-05）。
- **号位史**＝开工 HEAD=`a21ecf06`/`9814dcdb`（末节 R187）预认领 R188；班中 INPUT-FHDRV-EV（`f2d0c8ea`）先落 R188、Q8B-EV5（`6869918a`）先落 R189（以及世界渲染 SPLAT-W4 `14feb542` 动世界渲染台账不动本台账）⇒ 本窗两让顺延 **R190**，共享三文档按最新 HEAD=`14feb542` 构造 BLOBFILE；他窗在途件（`render/terrain_cliff_fallback/index_body.rs` 等）零触碰零卷入。

## R191（2026-12-08 TIMER-EV4 对局线纯取证窗：E-0231 增补（TIMER-EV4）＝TIMER-EV3（R177）沿留五件＋TIMER-W4（R183）新登记沿留三件清账定谳；零桥探针 17/17＋13/13 双跑同哈希、零 REA job、零 War3.exe 启动/attach、零运行期探针、零 crates/ 触碰、零新 E-ID）

- **号位史**＝开工 HEAD=9814dcdb（对局台账末节 R187 区段）认领 R188；班中 INPUT-FHDRV-EV（R188）／Q8B-EV5（R189）／UANIM-EV6（R190）相继先落保号（应用重启恢复后重读 HEAD=0efdd359 末节=190 核定），本窗认领未落任何提交＝让号干净实取 R191。
- **定谳八件**（全文见 e0231.md 增补（TIMER-EV4）节；摘要双件双跑同哈希 static 05db7992…c9e769a7／emu 46b2dd2b…464b9491）：
  1. slot5 宿主身份三连勘误定谳：FloatMini vt 0x6f96fd80 仅 1 方法槽（[+4]=紧邻 Integer 虚表 RTTI COL 0x6fa75f88——EV2/EV3 12 槽读法翻案）；0x6f043d80＝CAgentField 体系 19 类 slot3（全 RTTI 定名；参数序勘正 [ebp+8]=idx/[ebp+0xc]=host）；宿主真身＝NIpse::CRlAgent（0x6f952834）/CAgentBaseAbs（0x6f95288c）内嵌 +0x58 CDynTable<T*>（+0x64 data/+0x74 count；slot17 0x6f0f3350→0x6f0f2e50 六路事件遍历→0x6f0f2630→0x6f0f2f90 push_back）；EV3 四函数勘正（0x6f043d70 CC-walk 归并伪影／0x6f043e90=CRlAgent 槽查询／0x6f045c50·0x6f045d60=RangeListener stride 0xc 12B 条目表）。
  2. FUN_6f035f30 eax 销案：三站（0x6f03604b/0x6f030b22/0x6f030d48）基址=[0x6fbc5fb0] CIpse +0x60=Relation 队列暂停旗（+0x14 块+0x4c，同族 +0xb4/+0x108/+0x15c/+0x1b0）；AGILE_DATA +0x58/+0x5c/+0x60=TSGrowableArray<AgileAgentQuery*>（FUN_6f035660(0x10) 分配 16 枚 vt 0x6f9521ec）——bit6 假说翻案销案。
  3. 0x6f044500 上游闭合：FUN_6f0444e0 尾跳站（体界 0x6f0444e0..0x6f044506）；FUN_6f0444e0=CListener 族 slot2（4 虚表 RTTI）＋RangeListener::slot2 唯一 E8（0x6f045cc5）；emu EM5b 端到端（0x6f039540→0x6f043e10→0x6f10a830→复位）＝上沿静态可达。
  4. 0x6fbe40a8 写方域闭合：.reloc 196 站 195R+1W（0x6f02d620∈FUN_6f02d4d0 ctor）；装载链 FUN_6f031ce0→FUN_6f033890（tempest_thread.h:0x66）→FUN_6f02d4d0；0x6fbe40a4 拥有者槽 4 写站（0x6f0325b1/0x6f03390f/0x6f036194/0x6f036d94）＋FUN_6f02e3c0 析构。
  5. 四微壳静态收尾：.reloc 434,027 项全扫零命中（阳性 0x6f043d80=19/0x6f043e10=15/0x6f0444e0=4）＝CSiDispatch 四族死模板成员（六通道全零）。
  6. W4-1 软减销案：21 定向＋500 随机＝521/521 零分歧；9.9−10.0 真字节 LE 00cdccbd=u32 0xBDCCCD00（TIMER-EV3 §③ L1126 抄错 0xBDCCCCCD 勘误，旧证原文不动）；NLZ 0x6f052b50=bsr 逐指令。
  7. W4-2 主链重基定谳：[堆+0x48]=300.0f 固定纪元回绕周期；推进支两段收割夹重基全序（收割①基=值源→FUN_6f034f90 due 全平移+[+0x44]++→[+0x40]=carry→收割②基=carry）；EM2 双帧端到端（周期 2.5≤dt 7.0 同帧双发、跨纪元 remaining=soft_sub(5,2)=3 守恒、ε 冲零门 5e-7→+0.0、空转支单收割）。
  8. W4-3 臂D+fmod：非周期终态 word16=0/ext+0x10=0x10/ext+0xc=0/owner 7→6 净−1（FUN_6f0434f0 真跑零 hook）；周期重装 word16←word14＋670 amount=120.0f；臂D 唯一入口=负超时≤−120（StartCore idiv+movzx 零扩展，−130 实证 w14=w16=0xFFFF＋mod=0xC1200005）；soft_fmod 整除域 k·120 全 +0.0f、正域 k·120±8ulp 170 点零负。
- **落码契约**（交纯消费写码窗）：G1 主链纪元重基挂接（两段收割夹 rebase_family＋第二趟 collect_and_fire(carry)，EM2 对拍；tick_count_044 语义标签精化＝纪元跨越计数）／G2 臂D word16 终态钉（非周期=0／周期=word14 重装）／G3 软减零分歧对拍销案（21+500 向量）／G4 fmod 整除域位钉／G5 登记面五件零行为（CAgentField 体系／0x6f0444e0／0x6fbe40a8/a4／四微壳／NLZ）。
- **验证**：双探针实跑 static 17/17＋emu 13/13；两摘要 --write 双跑同 sha256＋--check 三跑一致；evidence_index_format 见任务记录；零 crates/ 触碰。全量未跑（多窗口令 2026-12-05）。

## R192（2026-12-08 Q8B-W4 对局线纯消费写码窗：E-0319 增补（Q8B-EV5，R189，6869918a）落码契约 C31–C38 八件全量消费；新子模块 misc_ui_flow/save_path.rs＋cache_hashtable/campaign_store.rs；聚焦验证 121 测全绿；零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID）

- **认领与号位**：开工 `HEAD=6869918a`（末节 R189＝Q8B-EV5），班中 UANIM-EV6（R190）与 TIMER-EV4（R191，`243df282`）先落保号，本窗顺延认领 **R192**（blob 构造前重读 HEAD=`243df282` 末节=R191 核定；认领未落任何提交＝让号干净）。任务＝消费 `docs/evidence/e0319.md` 增补（Q8B-EV5）交付的落码契约 **C31–C38** 八件全量；勘误候选旧证原文不动归归属窗复核。
- **落码面**（纯消费零 REA job、零 War3.exe 启动/attach、零运行期探针；超千行非表文件按纪律拆子模块）：
  - **C31（SaveComplete 聚合门）** `world_runtime/cache_hashtable/turnsync.rs`：`FUN_6f30f040`（215B/72 条 `ret 4`；勘正 EV4 伪锚 `0x6f30f0c8`＝`0x6f30f0c5` 指令内部 +3B）双指针表全员聚合模型 `savecomplete_aggregate_step`＋`FUN_6f30c230`（54B/23 条）bit7 分表查项 `savecomplete_bit7_lookup`＋两触发源 `FUN_6f251800`（包处理器恒返 1）／`FUN_6f310380`（掉线 `ok_flag=0`）＋`0x6f986ac4` = `.?AVCNetEventSaveComplete@@` vtable 订正（`COL=0x6fa82e98`, `slots=[0x6f031fb0, 0x6f3068e0]`；`SAVE_COMPLETE_EVENT_NAME_VA` 留兼容别名指向同址）。
  - **C32（容器 RTTI 与 slot1/slot2）** `container.rs`：`vt 0x6f96ffbc`=`TSHashTable<CampaignDataReg, HASHKEY_STRIPACKED>`／姊妹 `vt 0x6f96ffd0`=`CGameCacheManager` 5 级单继承／`vt 0x6f96fe8c`=`CampaignDataReg` `0x48`B／`vt 0x6f96fe78`=`TSHashTable<MissionDataReg>` 4 槽＋`slot2=FUN_6f2082a0` scalar deleting dtor＋`slot1=FUN_6f21b860` NewNode（`extra+0x48`/`flags|8`＋`FUN_6f1ff520` 内嵌表构造＋桶头插）。
  - **C33（哈希表扩容与 `MissionDataReg` 装载门）** `container.rs`＋新子模块 `campaign_store.rs`：`FUN_6f21c100`/`FUN_6f21c880` 首建 4 桶（`mask=3`）＋`FUN_6f21fca0` 压力衰减 3/链长遍历 >13 触发倍增（上限 `0x1fff`=8192 桶止扩且不改压力）＋`FUN_6f206b10` 版本门 `FUN_6f2f20e0` `[store+0x238]>=0x1778`（6008）控制 String 计数与子表。
  - **C34（三层缓存布局与新格式读写镜像，同步补闭未决⑧）** `campaign_store.rs`＋`save/content.rs` `prim_va` 单源补齐＋`gamecache.rs` 头注更新：`CampaignDataReg{+0x1c Mission 表, +0x44 mission_count}`（`FUN_6f214ff0` 递增）＋`MissionDataReg`（`0xf8`B，ctor `FUN_6f201e80`，stride `0x2c`）五型独立子表 `MISSION_SUBTABLES`＋`FUN_6f1fbe80`/`FUN_6f1fd040` 镜像（先越界后毒化 `0xffff0`、`movzx eax, bx` 16 位计数门、`cmova` 越界名置空、标量四型 wire 往返；Unit 深体 `FUN_6f1fcc80`/`FUN_6f206d10` 维持显式 `UnitPayloadUnexpanded`）。
  - **C35＋C36（存在性对偶＋路径规范化链五体）** 新子模块 `world_runtime/misc_ui_flow/save_path.rs`（`misc_ui_flow/mod.rs` 注册、`flow_save.rs` 再导出并升级 `path_check_walk`）＋`script_runtime/misc_ui_flow_natives/flow_save.rs` 闭环注记：`FUN_6f156550`（目录）／`FUN_6f156850`（非目录文件）经 `FUN_6f156c60`→`KERNEL32.dll!GetFileAttributesA`（IAT `0x6f94e194`）**消除 Q8B-W3 `ExistenceUnresolved` 沿留占位**；`FUN_6f1e77e0` bit3 门＋`FUN_6f1c2ec0`/`FUN_6f1cb4e0` `DAT_6fbe4240` 覆盖源＋`FUN_6f154050` basename＋`FUN_6f1fb720` 剥扩展＋`FUN_6f2a2070` Save 三分支＋11 枚 Storm IAT 桩**消除 `relative_base` 占位**（未展开 `FUN_6f153f60` 基础工作目录前缀经 `PathNormContext::work_dir_prefix` 显式输入沿留）。
  - **C37＋C38（`CTurnsSyncStore` 继承链＋内联缓存初始化与两段无重释析构）** `turnsync.rs`：`Net::CTurnsSyncStore`→`CDataStoreCache<1460>`→`CDataStore` 3×11 虚表（仅覆写 `slot4=FUN_6f306cd0`／`slot7=FUN_6f311ee0`，`slot9=FUN_6f04dc30` 继承对合 EV4）＋`FUN_6f2522a0`（内联 `+0x18`/`0x5b4`）＋`FUN_6f2521a0`（非内联堆释放＋清 buf/cap 不写 pos）＋`FUN_6f04de90`（`cap!=0` 释放＋全清三字段）两段无重释闭环。
- **验证**（聚焦口径，全量未跑〔多窗口令 2026-12-05〕；日志 `.local/q8b-w4-20261208/`）：`battle_cache_hashtable_e0319` **18/18**（原 14＋新 4，机械钉 `e0319q8e-ev5-static.txt` sha256 `722f9c9e…b3e6` 与 52/52 自检行，机械解析 G4 五表行与 G7 三张 11 槽虚表）、`battle_misc_ui_flow_e0328` **35/35**（原 34＋新 1，机械解析 G6 11 枚 Storm IAT 桩＋5 枚格式串，C25 升级同步验证）、`battle_misc_ui_flow_e0328_bridge` **14/14**、`save_restore_p2` **8/8**、`save_complete_loop_e0231_e0213` **3/3**、`evidence_index_format` **5/5**、`--lib cache_hashtable` **36/36**、`--lib save_path` **2/2**、`cargo check -p war3` EXIT=0（触及件零警告）、12 份触及 Rust 文件单文件 `rustfmt --edition 2021 --check` 全过且纯 LF 保持。
- **沿留**：`FUN_6f30e610` BNet 动态 tag 运行期值域（他机）、`FUN_6f1fcc80`/`FUN_6f206d10` Unit 载荷深体、`FUN_6f153f60` 基础工作目录前缀与勘误候选旧证原文不动均维持登记。
- **账目**：`docs/evidence/e0319.md` 消费认领＋消费注记五（纯 LF）＋`EVIDENCE.md` E-0319 行开发/增补 token＋`TRACKS.md` TR-BATTLE ⓪ 换轮 R192＋本台账本节（三共享档全 BLOBFILE 自 HEAD=`243df282` 构造、CR 守恒）＋任务记录 `.zcode/plans/battle-q8b-w4-20261208.md`；他窗在途件零触碰零卷入。

## R193（2026-12-08 HUD-EV9 对局线纯取证窗：E-0333 增补（HUD-EV9）＝EV7 沿留三件＋EV8/W9 沿留逐条定谳＋K18 归属窗裁决；零桥探针 41/41 双跑同哈希、零 REA job、零 War3.exe 启动/attach、零运行期探针、零 crates/ 触碰、零新 E-ID）

- **号位史**＝开工 HEAD=243df282（末节 R191）预认领 R192；班中 Q8B-W4（34c3b9dd）先落保号 R192，本窗让号干净实取 **R193**。
- **① EV7 沿留三件定谳**：`FUN_6f0faac0`（2 条 `lea eax,[ecx+0x598]; ret`）前体 `c3`+10×`cc` 封口＋全镜像 E8/E9/dword/`.reloc`/近基址窗全零＝六通道静态孤儿/死码；`'AUnP'` 运行期 create 派发交叉 E-0278 BLIGHT-EV3 ⑧ / `FUN_6f02f040`（读 `[0x6fbb82bc]` 哈希表节点 `[node+0x70]`→`vt[0]` 虚调）；`Data.h` `0x8fc` 类＝`FUN_6f66b840`→ctor `FUN_6f682b00`→vt `0x6fa4dcfc` RTTI **`.?AVCUnitDatabase@@`**（全局 `[0x6fbec280]`＋四张单位 SLK 表）。
- **② EV8/W9 沿留逐条定谳**：Draw `[ebp-0x1a0..]` 头段六次 `movaps xmm0,[0x6f95ac20]`（`(1.0,0.0,0.0,0.0)`）初始化，随后三处 `lea ecx,[ebp-0x1a0]` 交 `FUN_6f0e3970`；`FUN_6f0ba100` 52 张宿主虚表 **52/52 全部 RTTI 定名**（`CSimpleFrame` 体系）且 **52/52 统一 `slot26`（`+0x68`）**；`FUN_6f0b8580`（40 条，`ret 0xc`，`CSimpleTop.cpp:0x8e`）定位 `[+0x874+layer*24]` 分配 8B `{frame,sub_layer}` 经 `FUN_6f0b7670` 入队、原空调 `FUN_6f0b74c0(layer)` 激活；G4 四查询体同构遍历壳（`0x6f2760d0→0x6f680620`/`0x6f2762b0→0x6f680830`/`0x6f276210→0x6f680780`/`0x6f276170→0x6f6806d0`）＋`cls1` 失败谓词全形（仅 `selector==6 ∧ result==0xdd` 落穿 `cls0`）；调用方 `FUN_6f090750`/`6f0907f0` 直传 `[ebx+0x2c]` 本体无界检查；`FUN_6f76d940` 8 条拷 `[terrain+0xc4]` 16B 世界边界；查库命中 `FUN_6f76fab0`/`6f76e630`（E-0327）、`FUN_6f0920d0`（E-0193）、`FUN_6f0a9560`（E-0224）。
- **③ K18 归属窗裁决**：两项均成立（`0x6fb66230[0..7]` 6 项非零且 `[6][7]` 与 `0x6fb66248[0][1]` 同目；查表 `0x6f366850..0x6f36694E` 有效 255B 末字节 `0x02`）。
- **交付与验证**：落码契约 I1–I4 入 `docs/evidence/e0333.md`；`probe_e0333j_hud_ev9_static.py` **41/41 PASS**（`e0333j-hud-ev9-static.txt` 7,645 B 双跑同 sha256 `882f1cd9…15725658`）；`evidence_index_format` 绿；全量未跑（多窗口令 2026-12-05）。

## R194（2026-12-08 BLIGHT-EV6 对局线纯取证窗：E-0278 增补（BLIGHT-EV6）＝消费注记七（BLIGHT-W5，R184，666dcaab）六项沿留全量定谳；零桥 static 25/25＋slk 7/7＋emu 7/7 双跑同哈希、零 REA job、零 War3.exe 启动/attach、零运行期探针、零 crates/ 触碰、零新 E-ID）

- **认领与号位**：开工 `HEAD=72e9fe03`（末节 R191＝TIMER-EV4）暂认 R192；班中 Q8B-W4（`34c3b9dd`）先落保号 R192、HUD-EV9（`5fe048a8`）先落保号 R193，本窗构造 BLOBFILE 前重读 HEAD 两轮让号实取 **R194**。任务＝将 `docs/evidence/e0278.md` 消费注记七（BLIGHT-W5，R184，L1248-1252）六项沿留全量取证定谳，交付落码契约 **C-B30..C-B35**。
- **取证件（全部双跑 `--check` 逐字节一致）**：
  - 静态探针 `evidence/parsers/probe_e0278_blight_ev6_static.py`（sha256 `71e92618…7d02`，**25/25 PASS**）→摘要 `evidence/summaries/blight-ev6-static.txt`（25,405 B，sha256 `b8bac9f3…36b6a`）。
  - 全 MPQ 探针 `evidence/parsers/probe_e0278_blight_ev6_slk.py`（sha256 `5b1bbe92…c0d0`，**7/7 PASS**）→摘要 `evidence/summaries/blight-ev6-slk.txt`（3,741 B，sha256 `4622a269…2fb`）。
  - 真字节执行台探针 `evidence/parsers/probe_e0278_blight_ev6_emu.py`（sha256 `de995ec8…6aa0`，**7/7 PASS**）→摘要 `evidence/summaries/blight-ev6-emu.txt`（1,954 B，sha256 `82b281fb…4fc`）。
  - 查库命中即引（零重复取证）：`e0250.md` L660（`0x6fbede8c`）、`e0231.md` TIMER-EV2 ⑧＋TIMER-EV4 ①④⑥（`FUN_6f0529d0`／`0x6fbe40a8` 写方域／`NIpse::CRlAgent` 宿主）、`e0165.md` L41＋`e0165-raw-bridge.txt` L215·L290、`e0211.md` 增补Z/Z-2、`e0239.md`。
- **六项定谳核心**：
  - ①**G1 `FUN_6f0f2e50` 六路事件遍历深体（互馈 R191 沿留）**：60 条全体（59 指令＋尾 nop；E8=0／E9 唯一 `0x6f0f2f13`∈`FUN_6f0f2f00`）＋跳表 `0x6f0f2ee8` 6 臂全录——`case 0` `FUN_6f0f2630`（53 条，子借出＋`0x6f0f2f90` 追加）、`case 1` `FUN_6f0f2500`（60 条，4 路跳表 `0x6f0f25b8`→`&this+{0x78,0x88,0x98,0xa8}`→`FUN_6f10a8d0` list1 挂链）、`case 2` `FUN_6f0f2740`（14 条→`FUN_6f0f2d90` 双链摘除）、`case 3` `FUN_6f0f27d0`（24 条，`op==2/3`→`0x6f0f31e0/31b0`→`FUN_6f10a920` list2 挂链）、`case 4` `FUN_6f0f2900`（14 条→`FUN_6f0f3a50` 摘 list2）、`case 5` `FUN_6f0f2880`（13 条，直写 `[sub+0x48]=val`）；附版本过滤孪生体 `FUN_6f0f3220`（shell `0x6f0f3300`←`0x6f0f3320`）；emu E3 真字节闭合。
  - ②**G2 `FUN_6f02f0e0` kind1 实例回收臂深体**：38 条全体（E8 唯一 `0x6f030836`∈`FUN_6f0307e0` kind1 臂）九步拆除链；静态对象 `0x6fb59734` RTTI=`.?AVCAgentDestroyEvent@@`（vt `0x6f952270`；`[0x6fb5973c]=0x40190064`/`[0x6fb59744]=inst` 唯一写站均属本体）→`vt+0x10`（`CEffectBlight`: `0x6f0562e0`）→`vt+0x34`（`CEffectBlight`: `0x6f472bb0→0x6f0434f0(&esi+0x24)` 撤钟）→`0x6f038510`/`0x6f056240` 清双观察表→`0x6f038110(0)` 卸挂接→TRefCnt 析构→`0x6f03aa50(q,0)` 清槽；勘正 EV2 L491：`0x6f95254c` RTTI 实为 `.?AVCAgentTimer@@`；emu E2 三情景全闭合。
  - ③**G3 `0x6fbede8c`＋`FUN_6f0529d0`（库引复钉＋全域 512 点对拍）**：复钉写站 thunk `0x6f017d60`（3 条）＋`_initterm` `[0x6f95086c]`；emu E1 实得 `[0x6fbede8c]=0xC7C00000 (-98304.0f)` 且 `FUN_6f7203e0` 全域 `n=0..511` **512/512 点 0 ULP 等于 `128*(n-256)`**；`FUN_6f0529d0` 库引 `e0231` ⑧/⑥闭合。
  - ④**G4 `FUN_6f1c3330` 归并 switch 归属裁决**：`switch(*(槽+0x25c)&0xffffffbf)` 实属调用方 `FUN_6f2bd430`（`CLoading::slot55`）`0x6f2bd89f..0x6f2bd8ec`（8 项跳表 `0x6f2bd9d8`，五种族串 `"Human"`/`"Orc"`/`"NightElf"`/`"Undead"`/`"Default"` 喂 `FUN_6f324ad0("LoadingMeleeBackground", race)`）——**撤回澄清 EV5 归并形误判**，同时登记 `e0165 L41`「全空块」实勘误候选；`FUN_6f1c3330`（6 条）＋`CC CC`＋独立 `FUN_6f1c3340`（7 条，E8=5）复钉。
  - ⑤**G5 共用句柄层与 Ipse 16 分支下游**：共用句柄层 `0x6fbe40a8` 引 R191 TIMER-EV4 ④闭合；`FUN_6f102450` 16 目标（`0x6f0fb440..0x6f0fb7a0`）全为 22 条同构模板、**16/16 产出类 MSVC RTTI 全闭合**（`NIpse::CRlAgentDef`/`CRlAgent`/`CPoReal`/`CPoPos`/`CPoFlag`/`CPoLink` 全族）；`FUN_6f0f3470`（22 条→`0x6f107f80([0x6fbc5fb0],2,&triple,[ebp+8])`）体级闭合。
  - ⑥**G6 `'Ablr'`/`'Acrg'`/`'Babr'` 引擎语义名＋全 MPQ 扩扫**：Agile 注册桩→工厂单例→MSVC RTTI 铁证全闭——`'Ablr'`=`.?AVCAbilityBlightRegen@@`（荒地回血，父 `'abil'`）、`'Acrg'`=`.?AVCAbilityCargo@@`（载具货物，父 `'abil'`，`[unit+0x5c] bit4` 正名 **`IS_IN_CARGO`**，13 项宿主类虚槽 RTTI 全钉）、`'Babr'`=`.?AVCBuffAuraBlightRegen@@`（父 `'BAUR'`）；四 MPQ 534 去重/521 解码（`.slk`/`.txt`/`.j`/`.ai` 100% 解码）确认 `'Babr'` 4 档命中（新增 `Units\AbilityData.slk` Y181 `'Aabr'` 雕像光环 `BuffID1='Babr'`），`'Ablr'`/`'Acrg'` 全语料 0 命中＝引擎内建子类定谳。
- **交付与沿留**：落码契约 **C-B30..C-B35** 入 `docs/evidence/e0278.md`；三项跨档勘误/精化候选（旧证原文不动）登记在档；Ipse 底层事件队列核 `0x6f107f80`/`0x6f10ad60`/`0x6f10ace0`/`0x6f10ade0`/`0x6f0f3510` 及 16 代理类成员体归 Ipse 底层归属窗；四 MPQ 跳过之 13 件 `EXPLODE_DELEGATED` `.fdf`/`.ini` 仅作带界声明。
- **账目与验证**：`docs/evidence/e0278.md` 增补（BLIGHT-EV6）节（纯 LF）＋`EVIDENCE.md`/`TRACKS.md`/本台账三件全 BLOBFILE 自 `HEAD=5fe048a8` 字节构造（CR 守恒、单锚唯一预验）＋任务记录 `.zcode/plans/battle-blight-ev6-20261208.md`；三探针 **25/25＋7/7＋7/7** 双跑同哈希、`evidence_index_format` 5/5 全绿；全量未跑（多窗口令 2026-12-05；纯取证窗零 `crates/` 触碰）。

## R195（2026-12-08 INPUT-FHDRV-EV2 对局线纯取证窗：E-0313 增补（INPUT-FHDRV-EV2）＝FHDRV-EV4（R188，f2d0c8ea）§G 沿留五件清账定谳；零桥探针 95/95 双跑同哈希、零 REA job、零 War3.exe 启动/attach、零运行期探针、零 crates/ 触碰、零新 E-ID）

- **开工与号位史**：开工 HEAD=`243df282`（台账末节 R191＝TIMER-EV4）初预认 R192；班中 Q8B-W4（R192）／HUD-EV9（R193）／BLIGHT-EV6（R194）相继先落保号至 `76130f5b`，按先落保号/后到让号顺延干净实取 **R195**。目标 `War3.exe`（`487622df…5e0f2`）与 `Game.dll`（`e04d1716…0c3a`）哈希核对一致；REA 桥开工判活为冷（驱动未运行、队列 9），已报用户未预热，全程走零桥 Capstone＋在库伪码对拍。
- **探针与摘要**：`evidence/parsers/probe_e0313j_fhdrv_ev2_static.py`（sha256 `c7f6ffc0…0568`）→ `evidence/summaries/e0313j-fhdrv-ev2-static.txt`（**95/95 PASS**，19,203 B，双跑同 sha256 `c992dfde…0804`，`--check` 逐字节一致）；查库复用 E-0313/E-0335/E-0333（含 spool `out-20261208015015-decomp-p3t0.json`）/E-0324/E-0262/E-0264/E-0250/E-0309/E-0336/E-0244/E-0059/E-0295/E-0216。
- **五项定谳与勘误**：
  - ①**slot96/104 逐帧驱动与归属边界**：三表实为 `CSelectable`(`0x6fa4a118`)/`CItem`(`0x6fa4a2ec`，勘正 `"ItemShadowFile"` 为表末 `@0x6fa4a4a4` 邻接串)/`CDestructable`(`0x6fa4ffbc`) 主 vtable，`CUnit`(`0x6fa4a704`) 覆写 `slot96=0x6f67a920`/`slot104=0x6f680050`。全 `.text` `slot104(+0x1a0)` 10 站分拣：3 站 `slot96` 自调、3 站每帧同步（`FUN_6f370920` Unit/`FUN_6f36f950` Destr/`FUN_6f370160` Item）全部汇入 `FUN_6f368e90`（五路 4CC 分拣 `'+w3d'`/`'+w3u'`/`'item'`/`'+EIP'`/`'+wgh'`），全镜像唯一 E8=`0x6f36884c` ∈ **`CWorldFrameWar3::slot11` (`FUN_6f368480`)**——定谳归**世界渲染/选圈窗**，非 `slot10` 输入域；余 4 站为 D3D8 COM（3）＋`CAbility`（1）。`slot96(+0x180)` 41 站＝39 站 10 参 `SetPosition`＋2 站异类。
  - ②**`FUN_6f372590`／hover 序／`FUN_6f210b30`／`0x6f35edb0`**：`FUN_6f372590`＝`CSelectMode::slot9` 激活回调（对称 `slot10=0x6f373400` 注销）；四事件 RTTI 闭合（`0x1a0065`=`CGhostSpriteClickEvent`、`0x1a0066`=`CSpriteTrackEvent`、`0x1a0067`=`CGhostSpriteTrackEvent`、`0x1a006a`=`CTrackableTrackEvent`）；三模式 `slot3` 跳表闭合；**勘正 `FUN_6f210b30` 非“事件 ctor D”**，实为 `CTrackable::OnTrack` 转发器（入场门→`0x80208` `EVENT_GAME_TRACKABLE_TRACK`→`slot4 fire`，另唯一调用方 `CTrackable::slot3` `0x6f2226f0`）；`0x6f35edb0` 全镜像 E8 唯一站=`0x6f367f6e` ∈ `CWorldFrameWar3::slot14`。
  - ③**`vt 0x6f956574` 与 `slot46`/`slot48`**：`0x6f956574`＝`.?AVCMouseEvent@@`（2 槽；勘正 R188 `0x3f000000`=`0.5f` 非 `1.0f`）；`FUN_6f097310` 清零 48B、`FUN_6f097f10`＝`CMouseEvent::operator=`；157 张 CFrame 族 vtable 中 `slot46` 恰 4 种（`0x6f0a20f0` 154 张＋`CLayer` 恒 0＋2 尾跳基体），`slot48` 恰 2 种（空桩 156 张＋唯一实装 `CScrollFrame::slot48` `0x6f0a3d00` 读 `[+0x168/+0x16c]` 滚动偏移）。
  - ④**`0x6fb66308` 镜像域全字段**：52 B（13 dword）静态 `CMouseEvent`，CRT atexit `0x6f943b00`；唯一写方＝`FUN_6f09bc10`（`ca` 臂整拷 `+0x04..+0x30`，`c8/c9/cb/cc/cd` 零写）；唯一读传址＝`FUN_6f09be30` `@0x6f09bf36`；经 `FUN_6f058560`＋`FUN_6f78a2d0` (`0.8f`/`0.6f`) 钉齐 13 字段。
  - ⑤**`FUN_6f36ec40` `result==1/2/else` 业务名（重磅翻案）**：`FUN_6f3655d0` 尾段字节钉定值域严格 `(0, 1, 2)`（无 `3`，附 E-0333 HUD-EV7 勘误候选）；`result==1`=`SpriteHit`、`result==2`=`TerrainHit`、`else/0`=`NoHit`（推翻 E-0335/R188「命令卡按钮/世界拖选」标签）；`[ebp+8]/[ebp+0xc]` 为编译器栈槽复用存 `FUN_6f1fdaa0('+wgh')`/`FUN_6f1d5020('+trk')` 动态类型转换（推翻 R188「u/v 零哨兵」），三路分流 `0x1a0067`/`0x1a006a→0x80208`/`0x1a0066`。
- **交付与账目**：落码契约 **C-EV2-1..C-EV2-5** 与 5 项勘误候选入 `docs/evidence/e0313.md` 增补（INPUT-FHDRV-EV2）节（纯 LF）；三共享档 BLOBFILE 自 `76130f5b` 字节构造；任务记录 `.zcode/plans/battle-input-fhdrv-ev2-20261208.md`；验证＝探针 95/95 双跑同哈希＋`evidence_index_format` 5/5；全量未跑（纯取证窗零 `crates/`；多窗口令 2026-12-05）。

## R196（2026-12-08 INPUT-W5 对局线纯消费写码窗：E-0313 增补 INPUT-FHDRV-EV2 契约 C-EV2-1..C-EV2-5 全量消费；新子模块 `game_input/{world_pick.rs,mouse_event.rs}`＋`modes.rs` 三模式对称注册＋`layout_anchors.rs` 边界登记＋`battle_input_fhdrv_e0313.rs` 4/4；零 `render/` 触碰、零 REA job、零 War3.exe）

- **目标与证据**：纯消费 E-0313 增补 `INPUT-FHDRV-EV2`（R195，`9813d88d`；摘要 `e0313j-fhdrv-ev2-static.txt` 95/95，LF sha256 `c992dfde…0804`）落码契约 C-EV2-2..C-EV2-5 及 C-EV2-1 边界登记；任务记录 `.zcode/plans/battle-input-w5-20261208.md`。
- **实现范围**：
  1. **C-EV2-2**（`crates/war3/src/game_input/world_pick.rs`）：`FUN_6f3655d0` 尾段严格 `{NoHit(0), SpriteHit(1), TerrainHit(2)}` 装配；`FUN_6f36ec40` 三分支业务名翻案＋`[wf+0x1c4]` 静默清旧门＋三路实体分流（`'+wgh'`→`0x1a0067`、`'+trk'`→`enter` 时 `0x1a006a`→`CTrackable::OnTrack` (`FUN_6f210b30`)→`0x80208`、`Sprite`→`0x1a0066`），先离场后入场；四事件类 RTTI 锚与 `0x6f35edb0` 唯一站宿主（`0x6f367f6e`∈`slot14`）；`FUN_6f36c240` 清旧 hover 并发离场 `0x1a0066` 纯核；同步勘正 `handler_stack.rs`/`modes.rs` 旧标签注释。
  2. **C-EV2-3**（`crates/war3/src/game_input/modes.rs`）：`CSelectMode`/`CTargetMode`/`CBuildMode` 对称注册注销模型（`HoverModeLifecycle`）与三张 `slot3` 跳表锚。
  3. **C-EV2-4 & C-EV2-5**（`crates/war3/src/game_input/mouse_event.rs`）：`CMouseEvent`（`vt=0x6f956574`，52 B = 13 dword，初值 `event_id=-1, ui_x=ui_y=0.5f=0x3f000000` 勘正 R188 `1.0f`）、`FUN_6f097310` 清零、`FUN_6f097f10` `operator=`、`0x6f943b00` atexit；`slot46`（157 类 4 种）/`slot48`（157 类 2 种，仅 `CScrollFrame` `0x6f0a3d00` 实装）；`0x6fb66308` 镜像域仅 `ca` 移动臂（`FUN_6f09bc10`）写 `+0x04..+0x30`（`c8/c9/cb/cc/cd` 零写），`FUN_6f09be30` 帧尾传 `&0x6fb66308`；`FUN_6f78a2d0` OS→UI 固定乘 `(0.8f, 0.6f)`。
  4. **C-EV2-1**（`crates/war3/src/game_input/layout_anchors.rs`）：`world_render_boundary` 划界注记与 `CSelectable`/`CItem`/`CDestructable`/`CUnit` 主 vtable 锚，零 `render/` 触碰。
- **验证**：`rustfmt --edition 2021 --check` 零差；`cargo check -p war3 --lib` 零错；`cargo test -p war3 --lib game_input::` 74/74；`battle_input_fhdrv_e0313` 4/4；`battle_input_e0335b` 9/9；`battle_input_e0335c` 10/10；`game_input_e0094_e0213` 23/23；`input_mouse_click_e0174_e0244` 2/2；`battle_input_e0335` 15/16、`world_entry_fxhost_e0231_e0313` 17/18（各 1 挂为 HEAD 既有摘要 CRLF 哈希钉，非本窗改动）；`evidence_index_format` 对本窗 `EVIDENCE.md.blob` 实跑 5/5 EXIT=0；全量未跑（多窗口令 2026-12-05）。
- **沿留**：沿 E-0313 增补 INPUT-FHDRV-EV2 §H 三项（六枚模式 hover 消费体内部行为 / `FUN_6f368e90` 另三路与 `CUnit::slot104` 尾段归世界渲染窗 / `CMouseEvent` 五枚透传字段归窗口输入窗）。

## R197（2026-12-08 BLIGHT-W6 对局线纯消费写码窗：消费 E-0278 增补 BLIGHT-EV6〔R194，`bffc3558`〕落码契约 C-B30..C-B35 六件；同级子模块 `blight_core/ev6_contracts.rs`；`battle_blight_core_e0278` 45/45＋同域四套件全绿；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉推断）

- **开工与号位史**：开工基点 `HEAD=3f9e7d0a`（末节 R195＝INPUT-FHDRV-EV2）；班中 `INPUT-W5`（`ff98e8b8`/`ced392e1`）先落保号 R196，提交前重读 `HEAD=ced392e1` 核定顺延干净实取 **R197**。目标二进制核对一致（`War3.exe` `487622df…5e0f2`／`Game.dll` `e04d1716…0c3a`）。按 `docs/PROJECT.md` 将新增代码拆入同级子模块 `crates/war3/src/world_runtime/player_trig_geom/blight_core/ev6_contracts.rs`，在 `blight_core.rs` 挂接 `pub mod ev6_contracts; pub use ev6_contracts::*;` 并同步清零 C-B30/31/32/33/35 旧沿留注记（零触碰 `player_trig_geom/mod.rs` 及兄弟模块）。
- **六项契约交付（C-B30..C-B35）**：
  - ①**C-B30（G1 `FUN_6f0f2e50` 六路事件遍历＋孪生体）**：登记跳表 `0x6f0f2ee8`、六臂规格（53/60/14/24/14/13 条）、case1 四路跳表 `0x6f0f25b8`→`&this+{0x78,0x88,0x98,0xa8}`、下层 7 子体与版本过滤孪生体 `FUN_6f0f3220`（73 条，case2=`0x6f0f32c1` 跳过）；纯函数 `event_walk_6f0f2e50`／`event_dispatch_6f0f2f00` 机械对拍 `blight-ev6-emu.txt` E3（`arg0=0` 早退零写；`arg0=def` 仅 entry0 case5 写 `sub1[+0x48]=0x13572468`，kind=6 与 idx=5 均安全跳过）及 list1/list2 双链挂摘对称模型。
  - ②**C-B31（G2 `FUN_6f02f0e0` kind1 九步拆除链）**：登记 `CAgentDestroyEvent` 静态对象 `0x6fb59734`（vt `0x6f952270`，唯一写站 imm32 `0x6f02f0fb`/`0x6f02f107`）、九步顺序表、下游 4 体及 `CEffectBlight` slot4 (`0x6f0562e0`)／slot13 (`0x6f472bb0→0x6f0434f0` 撤 `+0x24` vt `0x6f95254c` `.?AVCAgentTimer@@`，同步补记勘正 BLIGHT-EV2 L491)；纯函数 `kind1_recycle_6f02f0e0` 机械对拍 emu E2 三情景（CaseA `refs=1→0` 触 dtor／CaseB `refs=2→1` 跳 dtor 仍卸挂接清 `[q+0x54]=0`／CaseC `[q+0x54]==0` 早退零副作用）。
  - ③**C-B32（G3 T 原语常量闭合）**：登记 `ANGLE_WORLD_CONST_VALUE = -98304.0f`（`0xC7C00000`，thunk `0x6f017d60`／`_initterm` `[0x6f95086c]`／双 imm 站，库引 `e0250 L660`）与 `angle_to_world_6f7203e0(n)`（**复用 `crate::math::softfloat::soft_add` 单源**），机械对拍 emu E1 常量位型＋8 锚点＋全域 `n=0..=511` **512/512 点 0 ULP**，清零 C-B28 中 `0x6fbede8c` 与 `0x6f0529d0` 沿留注记。
  - ④**C-B33（G4 `FUN_6f1c3330` 澄清注记，零新行为代码）**：更新 `FN_SLOT_RECORD_ACCESSOR_6F1C3330` 注记＝撤回 EV5 归并形误判、标明 switch 实属 `FUN_6f2bd430`（`CLoading::slot55`，`0x6f2bd89f..0x6f2bd8ec`，跳表 `0x6f2bd9d8` 五种族串→`LoadingMeleeBackground`）并记 `e0165 L41`「全空块」实勘误候选，锚点对拍 G4。
  - ⑤**C-B34（G5 Ipse 16 代理类 RTTI＋`FUN_6f0f3470`＋共用句柄层引用）**：登记 `IPSE_PROXY_CLASSES` 16 项 RTTI 表（机械解析 G5 并与 `IPSE_BRANCH_TABLE` 1:1 逐项对拍）＋`FUN_6f0f3470` 22 条站表与 `lend_event_triple_6f0f3470`＋共用句柄层引用 R191 TIMER-EV4 ④（复用 `game_hud::portrait::handle_pool` 单源，不复制）。
  - ⑥**C-B35（G6 `'Ablr'`/`'Acrg'`/`'Babr'` 引擎语义名闭合）**：登记三件 Agile 注册桩/工厂单例/实例 vt/MSVC RTTI（`CAbilityBlightRegen`/`CAbilityCargo`/`CBuffAuraBlightRegen`）＋`[unit+0x5c] bit4` 正名 `UNIT_FLAG_IS_IN_CARGO` 及 13 项宿主类虚槽锚（13/13 机械对拍）＋`Units\AbilityData.slk` Y181 `'Aabr'`→`'Babr'`＋521/534 全 MPQ 负结论带界，清零 C-B16/C-B29 语义名沿留注记。
- **验证（独立缓存 `CARGO_TARGET_DIR=.local/blightw6-20261208/target`＋`CARGO_NET_OFFLINE=true`；主目录因另并行窗在途草稿 `mapload/wts.rs`·`render/splat_draw.rs` 暂挡 lib 编译按纪律不代修，于干净 `git archive HEAD`＋本窗叠层验证树实跑）**：`battle_blight_core_e0278` **45/45**（沿守 38＋`w6_*` 新 7，含三摘要 LF sha256 实算钉 `b8bac9f3…36b6a`/`4622a269…2fb`/`82b281fb…4fc`）＋`melee_e0278` **10/10**＋`battle_recycle_guard_e0278` **13/13**＋`battle_tournament_score_e0278` **3/3**＋`evidence_index_format`（对本窗 `EVIDENCE.md.blob` 实跑）**5/5**＋`cargo check -p war3 --lib` EXIT=0（本窗三件零警告）＋单文件 `rustfmt --edition 2021 --check` 三件全绿；**全量未跑（多窗口令 2026-12-05）**。
- **账目与沿留**：`docs/evidence/e0278.md` 消费注记八（纯 LF）＋任务记录 `.zcode/plans/battle-blight-w6-20261208.md`＋`EVIDENCE.md`/`TRACKS.md`/本台账三共享档自 `HEAD=ced392e1` 字节构造 BLOBFILE；沿留＝`FUN_6f107f80`/`FUN_6f10ad60`/`FUN_6f10ace0`/`FUN_6f10ade0`/`FUN_6f0f3510` 与 Ipse 16 代理类内部成员（归 Ipse 底层归属窗）及四 MPQ 跳过之 13 件 `EXPLODE_DELEGATED` `.fdf`/`.ini`（纯带界声明）。

## R198（2026-12-08 TIMER-W5 对局线纯消费写码窗：消费 E-0231 增补 TIMER-EV4〔R191，`243df282`〕落码契约 G1–G5 五件；拆目录模块 `tick_consumers/{mod,anchors,battle}.rs`；指定 6 套件 112/112＋邻接 4 套件 35/35 合计 147/147 全绿；零 REA job、零 War3.exe 启动/attach、零运行期探针、零新 E-ID）

- **开工与号位史**：开工 `HEAD=3f9e7d0a`（末节 R195＝INPUT-FHDRV-EV2）初预认 R196；班中 `INPUT-W5`（`ced392e1`）先落保号 R196、`BLIGHT-W6`（`8b7d1fd4`）先落保号 R197，本窗两让顺延干净实取 **R198**（三共享档 BLOBFILE 均自最新 `HEAD=8b7d1fd4` 字节构造）。目标 `Game.dll` 哈希 `e04d1716…0c3a` 与两份在档摘要 LF 归一 SHA-256（`e0231-timerev4-static.txt` `05db7992…c9e769a7` 17/17、`e0231-timerev4-emu.txt` `46b2dd2b…464b9491` 13/13）由测试机械钉锁。
- **落码五件（`tick_consumers.rs` 超 1400 行按 `docs/PROJECT.md` 迁为目录模块 `tick_consumers/{mod,anchors,battle}.rs`，全量 `pub use` 零 API 变更；软浮点切至 `crate::math::softfloat` 单源）**：
  - **G1（主链 300s 纪元重基两段收割挂接）**：`TimerDomain::step_family_with_dt` 推进支补齐 `FUN_6f036e70` 六步全序——①`carry = soft_sub(cand, src_048)`＋ε 门（`WALKER_TOL_BITS=0x3556bf95` 冲 `+0.0f`）→②`now_040 = src_048`→③收割① `collect_and_fire(family, src_048)`→④正式挂接 `rebase_family(family, src_048)`（剩余节点 `due ← soft_sub(due, src_048)`＋`tick_count_044 += 1`，`tick_count_044` 语义标签精化为**纪元跨越计数**）→⑤`now_040 = carry`→⑥第二趟 `collect_and_fire(family, carry)` 合并 `fired`；`FireReport` 增 `epoch_044: u32`；空转支保持单收割。位级对拍 **EM2a/b/c** 双帧全序（周期 2.5≤dt 7.0 跨纪元同帧双发、N4 `soft_sub(5.0,2.0)=3.0` 守恒、帧 2 空转支尾钟 6.0、EM2c `carry=5e-7<8e-7→+0.0f`）。
  - **G2（臂D `word[+0x16]` 终态位钉）**：`fire_one` 分层臂D（`armed_bit4=true`、`remaining 1→0`、`mod_018<0`）直达 `0x6f043c20` 分发面，升格 `tier_remaining_016`（旧 TIMER-W4 F6 `None` 占位退役）——非周期终态 `Some(0)`（`FUN_6f0434f0` 零触 word16/bit4、owner 净 −1）、周期终态 `Some(chain.base_014)`（bit4 回置、`amount=120.0f`〔`0x42F00000`〕重插）；非分层臂D（`bit4=0`，含 `tier=None` 与 `armed_bit4=false` 非周期）word16 全程零触保持 `None`。位级对拍 **EM4a/b**。
  - **G3（软减 521 向量零分歧销案）**：测试内以 `war3::math::softfloat::soft_sub`（`soft_addsub`）机械复跑 EM1 21 组定向＋500 组 CPython MT19937 固定种子（`0x20261208`）随机向量＝**521/521 零分歧**，位钉 `9.9 - 10.0 = 0xBDCCCD00`（LE `00cdccbd`），去旧注记「~51 ulp 位型分歧归取证域」，记录 TIMER-EV3 §③ L1126 抄错 `0xBDCCCCCD` 勘误（旧证原文不动）。
  - **G4（`soft_fmod` 整除域与负超时位钉）**：`timer_start_e0231` 分层门对齐 `0x6f043133..0x6f043153`（`idiv 120`→16 位截断 `u16`→`movzx`→`!=0`）；对拍 **EM3a/b/c**——`k·120` 14 点全精确 `+0.0f`、正域 `k·120±8ulp` 170 点零负、负超时 `-130.0 → w14=w16=0xFFFF, bit4=1, mod=0xC1200005` 且末层直入臂D。
  - **G5（登记面五件零行为）**：落 `tick_consumers/anchors.rs` 纯常量与头注（CAgentField 体系不建模不建行为面）——FloatMini 仅 1 槽勘正＋`0x6f043d80` 19 类 `slot3`＋`NIpse::CRlAgent` `+0x58` `CDynTable`（含 B1/B2 翻案）／`0x6f0444e0` CListener `slot2` 清理链（EM5b 静态可达）／`0x6fbe40a8`·`0x6fbe40a4` 双槽写方域／八微壳 `.reloc`（434,027 项）六通道全零死模板定性／NLZ `FUN_6f052b50`＝`bsr` 逐指令对合。
  - **波及旧断言核改**：`tick_runtime_e0231.rs`（2 处＋双编译 `#[path]` 改指 `tick_consumers/mod.rs`）、`trigger_journal_e0211_e0231.rs`（2 处）、`jass_tick_exec_e0211_e0231.rs`（7 处），全部逐处核对并附 G1/G2/G3 证据注记。
- **验证（独立缓存 `.local/timerw5-20261208/target`＋`CARGO_NET_OFFLINE=true`＋`git archive HEAD` 干净快照覆盖本窗 6 件〔避让并轨窗 `MENU-FONT-W` 盘面中间态〕；全量未跑〔多窗口令 2026-12-05〕）**：`jass_tick_exec_e0211_e0231` **40/40**（35 沿守＋新 5）、`tick_runtime_e0231` **33/33**、`trigger_journal_e0211_e0231` **5/5**、`worldclock_e0231` **13/13**、`chain_live_e0231` **10/10**、`battle_state_e0211_e0231` **11/11**（指定 6 套件 **112/112**），加跑邻接 4 套件 `battle_fmod_e0330` **9/9**、`save_restore_p2` **8/8**、`world_entry_e0231` **10/10**、`world_entry_script_e0231` **8/8**（合计 **147/147**）；`cargo check -p war3 --lib` EXIT=0（本窗 3 件零警告）；6 件触及 Rust 文件单文件 `rustfmt --edition 2021 --check` 全过；`evidence_index_format` 对本窗 `EVIDENCE.md.blob` 实跑 **5/5** EXIT=0。
- **沿留**：跨调用 `[堆+0x48]` 值源写方运行期域、CRlAgent 六路事件深体（R194 互馈推进）、RangeListener 内部范围对象族、ProjectilePosition `slot3`、AGILE_DATA 16 枚查询对象、Ipse 队列暂停旗调用方（交叉 E-0213）、LoadGame 族钟恢复真链（维持他机登记不取）。
- **账目**：`docs/evidence/e0231.md` 消费注记二十二（纯 LF）＋`EVIDENCE.md`/`TRACKS.md`/本台账三共享档 BLOBFILE 自 `HEAD=8b7d1fd4` 字节构造（CR 守恒、单锚唯一预验）＋任务记录 `.zcode/plans/battle-timer-w5-20261208.md`；他窗在途件零触碰零卷入。

## R199（2026-12-08 UANIM-W7 对局线纯消费写码窗：消费 E-0336 增补 UANIM-EV6〔R190〕落码契约 C-EV6-1..C-EV6-5 五件；新子模块 unit_anim/{creation_chain,init_slk}.rs；定向 10 套件 122/122＋evidence_index_format 5/5 全绿；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉推断）

- **开工与号位史**：开工 `HEAD=3f9e7d0a`（末节 R195＝INPUT-FHDRV-EV2）；班中 `INPUT-W5`（`ff98e8b8`/`ced392e1`，R196）、`BLIGHT-W6`（`8b7d1fd4`，R197）与 `TIMER-W5`（`c6cd8dfa`，R198）先落，本窗三让顺延干净实取 **R199**（任务记录原记 R198 系 TIMER-W5 落库前所写，收班时更正；本刀收班提交由并行协调窗按任务记录代跑）。目标二进制核对一致（`War3.exe` `487622df…5e0f2`／`Game.dll` `e04d1716…0c3a`）；验收摘要 `e0336e-uanim-ev6-static.txt`（18/18，LF sha256 `50ff93f7…ce6e`）与 `e0336e-uanim-ev6-emu.txt`（10/10，`90a3f6a1…caa7`）由测试机械钉锁。
- **落码五件（`world_runtime/unit_anim/**` 本窗专属面）**：
  - **C-EV6-1（ByName 接线＋门序勘正）**：`units.rs` 将 `TickExecCore::mark_creation_station(h)` 升 `pub(crate)`；`q5_q6.rs` 为 `CreateUnitByName`（`0x6f1defd0`）与 `CreateUnitAtLocByName`（`0x6f1defa0`）接入同一创建站登记，并将 `CreateUnitAtLocByName` 的 `typed_unit_id` 门前置到 `locations.get` 之前（按汇编串→id 先于 loc/player 门，失败返 0、零动画请求）；`engine.rs::creation` 补全尾跳站常量并勘正 EV5 摘要行 594/606 标签互反。
  - **C-EV6-2（5 站补全与无尾站分流）**：`PlaceRandomUnit`（`FUN_6f222910@0x6f2229ef`）与 `CreateBlightedGoldmine`（`FUN_6f1dd900@0x6f1dd93d/0x6f1dd965`）接入 `mark_creation_station(h)`；`RestoreUnit`（直调 `FUN_6f65a140` 无尾站）确不入 `create_station`，`present.rs` 新增 `BirthStandKind::DirectNoTrailingStand`/`DirectBirthStandPending`/`UnitAnimHost::mark_direct_birth_stand`（仅 `request_birth_stand(&media, true)`，不发射 `(SLOT_8C,4,0,0)`）；登记 `WRAPPER_6F630F20_SITES` 5 站、`CreateCorpse`（`0x6f1ddab0`，归死亡/造尸域；顺勘 e0328 L90）与 `FUN_6f65a140` 全 31 站定界（含唯二异形后继 `'Aegm'`/`CAbilityExhume`）。
  - **C-EV6-3（句柄注册深体＋真实朝向归一）**：新子模块 `creation_chain.rs`——`deg_to_rad_6f0527e0`（`soft_mul(deg, 0x3c8efa35)`）、`normalize_facing_6f10c720`（`|x|>=2π` 走 `soft_fmod(x, 0x40c90fdb)`、`0.0 > x` 走 `soft_add`，精确复现 `comiss+jb`/`comiss+jbe` 对 NaN/`-0.0`/`±2π` 跳过语义）与 `FacingState::set_facing_6f03d5c0`（`FUN_6f03d5c0`→`6f11d8c0`→`6f11d440` 视觉对齐），全部复用单源 `crate::math::softfloat`（`q5_q6.rs` 同步改直引），0 ULP 对拍 E2-1（13 点）/E2-2（4 边界）；`HandleTable6f2651d0` 建模 `FUN_6f2651d0`/`6f2662e0`/`6f26c6a0`（基 `0x100000`、四门控、同对象幂等不增 ref 不覆 `auto_destroy` 不重挂 `0x80267`、空闲栈 LIFO 先清旧计数再 inc、`release_dec` 归零按 `auto_destroy` 决定是否调 `vt+0x5c`——单位 `false`/计时器 `true`），对拍 E1 四组。
  - **C-EV6-4（首帧环可见态双组闭环）**：单核 `UnitAnim` 与宿主 `UnitAnimHost` 双组对拍 E3——经尾站组（`create_station`）终态深 1 `[(0,4,[4])]`/`seq_word=0xfffe` 首帧 `draw` 选 `stand(4)`；直调组（`DirectBirthStandPending`）保持深 2 `[(0x200,0,[0]),(0,4,[4])]`/`0xfffe` 首帧选 `birth(0)`。
  - **C-EV6-5（init 块真实 SLK 链取代零缺省）**：新子模块 `init_slk.rs`——`UnitInitRecord`/`UnitInitTable` 复用单源 `objdb::UnitObjDb`、`motion_pathfind::movetp_mapping`（`FUN_6f667c10`）与 `attack_tail_slots::hash_4cc`（`FUN_6f17a710`），从 `UnitData.slk`（movetp）、`UnitUI.slk`（walk/run/scaleBull）与 `UnitBalance.slk`（K5 门 spd）构造 `UnitBirthStandPending`/`SideInitSources`/`DirectBirthStandPending`（仅 `unit_id` 未命中类型表退 `0`/`0.0f`），退役 R124/R141「缺省零」「帧栈残留」近似；`UnitAnimHost::set_init_table`/`register_unit_type` 与 `TickExecCore::mark_creation_station_from_init_table` 接入消费，对拍 E4（`hfoo`/`nmrl`/`zzzz` 逐位）＋真 `testdata/` `UnitObjDb` 语料。
- **被改旧行为**：`CreateUnitAtLocByName` 门序 `loc→name` 改 `name→loc→player`（匹配 `0x6f1defa0` 汇编）；`CreateUnitByName`/`CreateUnitAtLocByName`/`PlaceRandomUnit`/`CreateBlightedGoldmine` 新增创建站登记（此前零登记）；同域回归零变化。
- **验证（独立缓存 `CARGO_TARGET_DIR=.local/uanimw7-20261208/target`＋`CARGO_NET_OFFLINE=true`，`git -c core.autocrlf=false archive HEAD` 干净快照树叠加本窗 9 件＋testdata 联接；主目录因他窗在途草稿 `mapload/wts.rs`·`render/splat_draw.rs` 暂挡 lib 编译按纪律不代修；全量未跑——多窗口令 2026-12-05）**：`cargo check -p war3 --lib` EXIT=0（本窗文件零错零告警）；`rustfmt --edition 2021 --check` 全 9 文件 EXIT=0；`battle_unit_anim_e0336d` **8/8**（零 `SKIP_ENV`，含真 `Game.dll` 字节门与真 `UnitObjDb` SLK 核对）；同域回归 `battle_unit_anim_e0336b` **16/16**、`battle_unit_anim_e0336c` **8/8**、`battle_unit_anim_events_e0336` **24/24**、`battle_unit_anim_e0332` **19/19**、`battle_unit_anim_integrate_e0332` **12/12**、`battle_unit_attrs_e0318` **7/7**、`melee_world_units_e0253` **3/3**、`melee_e0278` **10/10**、`jass_rng_core_e0253` **15/15**（总计 **122/122**）；`evidence_index_format` 对本窗 `EVIDENCE.md` BLOBFILE 实跑 **5/5** EXIT=0（收班代跑窗对最终 blob 复跑确认）。
- **沿留**：①首帧环可见态运行期观察（`CreateUnit` 至首绘间外部事件与 E-0332 未决 4 首帧 delta，归他机运行期配方）；②`CreateBlightedGoldmine` 产品侧 `'ngol'`/`'ugol'` 双体（归 E-0253 域消费窗）；③`CreateCorpse` 经包装后立即转尸体（归死亡/造尸域）；④`'Aegm'` 条件 `(4,0,1)` 与 `CAbilityExhume` `(2,0x200,1)`（归对应技能域）；⑤`UnitAttrState`（不在本窗文件面）直调无尾站并行队列字段与 `TickExecCore` 直接持有 `UnitInitTable` 接线（当前经 `set_init_table`/`mark_direct_birth_stand`/`mark_creation_station_from_init_table` 承载）。
- **账目**：`docs/evidence/e0336.md` 消费注记五（纯 LF 与原档一致）＋任务记录 `.zcode/plans/battle-uanim-w7-20261208.md`（轮号行收班更正 R198→R199）＋`EVIDENCE.md`/`TRACKS.md`/本台账三共享档 BLOBFILE 自 `HEAD=c6cd8dfa` 字节构造；他窗在途件零触碰零卷入。
## R200（2026-12-09 HUD-W10 对局线纯消费写码窗：消费 E-0333 增补（HUD-EV9，R193，`5fe048a8`）落码契约 I1–I4 四件全量；`battle_hud_e0333h` 扩展 26/26＋同域 8 套件 122/122＋lib `game_hud::` 19/19＋`minimap::` 2/2 全绿；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针）

- **开工与号位史**：开工 `HEAD=6b7b5b01`（末节 R199＝UANIM-W7）认领 **R200**（提交前重读 HEAD 末节=R199 核定；认领未落任何提交）。目标 Game.dll sha256 `e04d1716…0c3a` 核对一致；验收摘要 `evidence/summaries/e0333j-hud-ev9-static.txt`（41/41，LF sha256 `882f1cd9…15725658`）开工盘面复核同哈希。任务记录 `.zcode/plans/battle-hud-w10-20261208.md`。
- **I1（frame_slot14.rs）**：层队列登记模型＝`FUN_6f0b8580` 40 条 ret 0xc（源串 `CSimpleTop.cpp`@0x6f95c874；与既有 `TRIGGER_SLOT_LAYER_BODY_VA` 同体单源）＋层槽算式 `top+0x874+layer*24`（站 0x6f0b8596；`layer_register` 产物 slot_offset/slot_va 两面）＋`sub_layer==-1` 转托 `[frame+0x84]`＋旧计数 `[slot+0x10]` 原空激活 `FUN_6f0b74c0(layer)`（站 0x6f0b85dc）＋8B 节点 `{frame,sub_layer}` 经 `FUN_6f0b7670`（站 0x6f0b85cf）入队＋`SIMPLE_FRAME_SLOT26_VTS` 52 表全量（slot_va/vt/rtti；套件机械解析摘要 §5 清单逐项对拍＋slot26=vt+0x68 全表恒等）＝EV8 期「层循环体逐式与 52 张虚表逐类身份」沿留闭合；节点链遍历/出队消费侧＝沿留。
- **I2（panel_ctrl.rs）**：`cls1_failure_route` 谓词全形修面＝总函数化（Option 撤除；`Cls1FailRoute` 更名 `Cls1Route` 增 `Success` 臂）——`result==0`→成功路（0x6f366575）；selector==4（0x6f366476）判先于 `result!=0xdd`（0x6f366481）→cls3 缺省；仅 `selector==6 ∧ result==0xdd`→旗 [esp+0x38]=1（0x6f36648c）落穿 cls0；谓词区间 0x6f366463..0x6f366494＋装配尾段 0x6f3667f7..0x6f36683a 复验区间。旧读法三误随修面翻转（(4,0xdd) 曾误归重试/(6,0) 曾误归重试/(6,非0dd) 曾误返 None；旧 h3 向量同步更新）。＋四查询壳 `QUERY_SHELLS`（0x6f2760d0→0x6f680620/0x6f2762b0→0x6f680830/0x6f276210→0x6f680780/0x6f276170→0x6f6806d0；套件对拍 S7.1–S7.4 序列含计数体恒等）＋壳结构（[+0x1f4]/[node+8]/缺省 0xdd=RETRY_RESULT 同值注记）＋K18② 登记注记（零行为）。
- **I3（minimap/draw.rs）**：恒等初值面＝`0x6f95ac20=(1,0,0,0)`＋movaps 六站（0x6f3a315b/316f/317d/318b/3199/31a7；套件按 `::` 后逗号表机械对拍）＋`basis_identity_init` 六槽序 0x170/0x160/0x150/0x1a0/0x190/0x180 全恒等行＋`lea ecx,[ebp-0x1a0]` 三站（0x6f3a3228 邻 movss/0x6f3a34aa·0x6f3a3aa9 邻 call）交 `FUN_6f0e3970`（体级逐式＝沿留）；与 H5 movups×3 共存注记＝恒等先于真矩阵装载（站址交错 318b→3192→3199→31a0→31a7→31ae），真矩阵源＝显式输入维持。
- **I4（零行为登记面）**：frame_chain.rs＝`Data.h` 0x8fc 类完整身份（FUN_6f66b840 alloc 0x8fc@0x6f66b880/源串 0x6f966118→ctor FUN_6f682b00@0x6f66b89f→vt 0x6fa4dcfc@0x6f682b15 RTTI `.?AVCUnitDatabase@@`→全局槽 [0x6fbec280]@0x6f66b8c4→四张单位 SLK 表）＋`FUN_6f0faac0` 死码面（两条体 `lea eax,[ecx+0x598];ret`＋前体封口字节＋五通道零＋近基址窗）＋K18① 注记；aunp_factory.rs＝'AUnP' create 派发定谳承载（slot0 零独立直调站＝0＋Agile 表根 0x6fbb82bc＋派发体 FUN_6f02f040 读站 0x6f02f04e＋节点域 +0x70＋分派虚槽 vt[0] 与 GENERATOR_SLOTS 同源；模块文档沿留改定谳；tick_consumers::anchors 同 VA=DAT_TIMER_MANAGER 跨域同根注释互见不改他文件）；panel_ctrl.rs＝K18② 注记（LOOKUP_TABLE_RANGE 255B 承载维持）。
- **验证（主目录共享 target 定向实跑）**：`cargo test --workspace --test battle_hud_e0333h`＝**26/26 EXIT=0**（四则自纠＝E0277 `&u32==u32` 解引用、slot(3) 算式 0x874+72=0x8BC 笔误、S4.2 行首 `[PASS]` 干扰 bracket 抽取改 `::` 切分、§5 前缀吃值 HashMap 缺键改首 token 直取；实录任务记录）＋同域 8 套件全绿 EXIT=0（e0333 28/b 12/b_pins 0/c 16/d 18/e 15/f 12/g 21＝122 测）＋lib `game_hud::` 19/19＋`minimap::` 2/2＋`cargo check -p war3 --all-targets` EXIT=0（触及件零新警告）＋rustfmt 六触及件幂等（LF 保持）；LNK1104 零次。**全量未跑（多窗口令 2026-12-05）**；fontraster 门内零触及。
- **账目**：`docs/evidence/e0333.md` 消费注记十一（直列追加、纯 LF）＋`EVIDENCE.md` E-0333 行开发 token＋`TRACKS.md` TR-BATTLE 行 R200＋本节（三共享档 BLOBFILE 自 HEAD=`6b7b5b01` 字节构造；EVIDENCE/TRACKS blob CRLF、台账 blob LF）＋任务记录。
- **沿留（维持）**：层队列节点链遍历/出队消费体；`FUN_6f0e3970` 写入体逐式；基矩阵 movups×3 真矩阵源（显式输入）；内层四目标 `FUN_6f680620/6f680830/6f680780/6f6806d0` 业务深体与 cursor_info[8..10]（归单位/命令域）；「顶中居中」父挂接/走查域机制面；255B 表无字符串证据（机制名维持）。
## R201（2026-12-09 INPUT-FHDRV-W 对局线纯消费写码窗：消费 E-0313 增补（INPUT-FHDRV-EV2，R195，`9813d88d`）落码契约 C-EV2-1..C-EV2-5 五件全量——世界入口帧宿主面；新子模块 world_entry/{scene_sync,hover,mouse_dispatch}.rs；`world_entry_fxhost_e0231_e0313` 23/23＋同域 5 套件全绿；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉推断）

- **开工与号位史**：开工 `HEAD=6b7b5b01`（末节 R199＝UANIM-W7）预认 **R200**；班中 HUD-W10（`c797e10b`）先落 R200 保号，本窗按「先落保号/后到让号」顺延干净实取 **R201**（提交前重读 HEAD 末节=R200 核定）。目标二进制核对一致（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`）；验收摘要 `evidence/summaries/e0313j-fhdrv-ev2-static.txt`（95/95，LF sha256 `c992dfde…0804`）开工盘面复核全 LF 同哈希。任务记录 `.zcode/plans/battle-input-fhdrv-w-20261208.md`。
- **任务书收编事故（如实登记）**：本窗任务书（原 2026-12-08 第一批派工书文本，预认 R196）被并行协调窗（MENU-EV10，`da3518a2`）判为 INPUT-W5 重复派工「收编留底不再执行」并覆写本窗早间任务记录。本窗系用户 2026-12-09 直接派工、文件面＝world_entry 帧宿主面，与 INPUT-W5（R196，game_input 数据模型面）分立不重复：纯核单一源全部引 game_input 既有件零复制；协调窗提交中亦确认本窗 world_entry 码面为「他窗在途件……零触碰零卷入」。本窗收班时恢复任务记录为真实任务记录并置顶执行注记说明原委。
- **两窗分面声明**：INPUT-W5（R196）＝C-EV2-2..5 纯核数据模型＋C-EV2-1 边界登记（game_input/{world_pick,mouse_event,modes,layout_anchors}.rs）；本窗＝五契约的帧宿主承载/接线/走查体/日志（world_entry/**），`game_input/**` 零触碰零改动。
- **落码五件（world_entry/** 本窗专属面）**：
  - **C-EV2-1**（scene_sync.rs）：`SceneBatchSyncState`＝六待刷队列 [wf+0x5a4..+0x5f8]（已证三路 Unit/Destr/Item：getter/4CC/迭代站/wrapper/同步体/slot104 站全锚）＋收集期/帧内两域日志＋显式入队/旁路 API；`run_batch` 引擎序迭代（Unit @0x6f3691db→Destr @0x6f3691fe→Item @0x6f36924e）→slot104 派发边界日志（圈槽域单一源=layout_anchors::world_render_boundary：CUnit 三圈槽 [+0x44/+0x278/+0x48]／共享双圈槽 [+0x44/+0x48]）→循环完毕清零；残沿三路（0x5d4/0x5e4/0x5f4→0x6f361f80/0x6f366ac0/0x6f364d40）只计数不派发＝§H.2 世界渲染窗沿留；旁路三链（0x6f358580/0x6f3584e0/0x6f358520）即时派发不入队；drive.rs slot11 臂内站序接线（灯槽写 0x6f3687ff..0e 之后、环境推进 0x6f368892 之前＝@0x6f36884c 地址序）；slot104 体内部＝render/selection_circle（SELREFRESH-W R143 面，零触碰）。
  - **C-EV2-2**（hover.rs）：`WorldFrameHoverState` 链承载（[wf+0x240/0x244]+[wf+0x1c4]）＝`world_pick_hover_step`/`world_hover_clear` 纯核单一源包装＋发射/投递逐条日志（0x1a0066/0x1a0067→当前注册模式 slot3 handler 锚；0x1a006a→CTrackable::slot3 接收锚 vt 0x6f971318）；六枚消费体内部行为＝§H.1 沿留只记 handler 锚不模拟。
  - **C-EV2-3**（hover.rs）：`hover_install_default_select_mode`（CGameUI ctor 0x6f34b6af/ca 站转录＝显式装配动作）＋`mode_activate/deactivate` 对称注册注销包装（HOVER_MODE_REGISTRATIONS/HoverModeLifecycle 单一源）＋`[wf+0x1c4]` 同址双投影接线（lifecycle.wf_f1c4⇔hover.gate_f1c4）；CSelectMode 激活尾序（注册→门零支清旧→FUN_6f36f210 重拾取）逐行日志。
  - **C-EV2-4**（mouse_dispatch.rs）：`mouse_hit_walk`＝FUN_6f0996e0 站级转录（FHDRV-EV4 §D；全伪码不在库＝站级在档）——门 `test byte [edi+0xb0],3`（0x6f099710）/翻转位 ebx/局部变换对象（CMouseEvent::new_default 单一源，0.5f 勘正位型）/翻转支自测块（slot48 0x6f099780→slot10 站① 0x6f09978b 原事件→FUN_6f097310→slot46 0x6f0997b0→FUN_6f097f10→坐标归一钳 0 0x6f0997c7..7fd）/子链 cmove 实参（0x6f099813/自递归 0x6f099824）/尾自测（bit1 0x6f09983e／翻转跳过／站② 0x6f09984f 恒原事件）；`FrameWalkNode` 扩 `no_self_hit`（[edi+0xc] bit1，e0334 emu 对照在档）与 `scroll_offset`（slot48 出参，Slot48Kind 单一源）两显式输入域，既有 18 测零改动。
  - **C-EV2-5**（mouse_dispatch.rs＋drive.rs）：`FrameTailMouseState`＝镜像域（MouseEventMirror 单一源）＋接管者 `[0x6fbb9d8c]`（命中帧路径承载）＋FUN_6f09be30 尾窗站级转录（0x6f09bf36 push→0x6f09bf3b call→返值 test→0x6f09bf44 同/异→FUN_6f09cf40 setter 0x6f09bf4e 通知对 slot35/34 日志零伪造调用／else 支 0x6f09bf65+0x6f09bf6b 清零）；frame() 在走查（根槽 9）后 cgameui_present 门内接尾窗派发＝FHDRV-EV4 §E「0x6f09bf29 之后的 hit-test 分发臂」上游锚补全；头窗（帧率门/帧数据/种子拷）不造＝沿留（EV6 §D.1 产品直接入体先例）；点测谓词＝显式输入安装面（缺省恒 miss，slot10 逐节点体未转录）。
- **验证（主目录共享 target 定向实跑）**：`world_entry_fxhost_e0231_e0313` **23/23**（18 沿守＋5 新增＝面十八 e0313j 摘要机械锚钉〔LF sha256 钉 `c992dfde…0804`＋§1..§5 逐行机械解析〕/面十九 C-EV2-1 批同步序·清零·残沿·旁路/面二十 C-EV2-2·3 hover 状态机·模式对称/面廿一 C-EV2-4 帧树分发变换·自测·门/面廿二 C-EV2-5 镜像臂·接管者切换接线；格式化后复跑 EXIT=0）；同域回归 `battle_input_e0335` **16/16**、`battle_input_fhdrv_e0313` **4/4**、`game_client_entry` **8/8**、`world_entry_e0231` **10/10**、`world_entry_script_e0231` **8/8**（EXIT=0）；lib `world_entry::` **2/2**；`cargo check -p war3 --all-targets` EXIT=0 零错；触及件单文件 `rustfmt --edition 2021 --check` 七件全过（fxhost 套件 rustfmt 翻 LF 后按行尾守卫配方恢复 CRLF 工作树原态）。**全量未跑（多窗口令 2026-12-05）**。班中他窗在途件两度暂破 lib 编译（menuflow/options_widgets.rs unclosed delimiter）＝按纪律不代修不归因，愈合后复跑全绿。
- **沿留**：沿 §H 三项＋本窗新登四项（FUN_6f0996e0 站①未命中分支落点与子容器寻址精化〔伪码不在库〕／FUN_6f09be30 头窗产品承载＝呈现线域／slot46 出参矩形序位置推定注记／[wf+0x1c4] 三模型分立投影接线注记）。
- **账目**：`docs/evidence/e0313.md` 消费注记十二（工作树直列追加，CRLF 均匀，提交归一 LF）＋`EVIDENCE.md` E-0313 行两处 token＋`TRACKS.md` TR-BATTLE 链头 R201 段＋本节（三共享档 BLOBFILE 自 HEAD=`da3518a2` 字节构造；EVIDENCE/TRACKS blob CRLF、台账 blob LF，CR 守恒＋单锚唯一预验）＋任务记录。他窗在途件（menuflow/**、e0337 取证、e0315/e0334、menu-parity-ledger 盘面编辑）零触碰零卷入。
## R202（2026-12-09 E-0311-W 对局线纯消费写码窗：E-0311 契约 Q1–Q6 沿守升级——查库定谳该面已全量消费（Q1–Q6＝R50 Q2-W `f5eab4d2`；增补一 Q7＝R75 UNIT-QB-K1-W `1d757dbb`），本窗＝75 入桥审计复核＋增补一 U-QB-2/3/5/6 注释时效回写四处（零行为变更）；`battle_quest_board_e0311` 13/13＋`native_coverage_audit_e0211` 15/15＋`jass_tick_exec_e0211_e0231` 40/40＋`cargo check -p war3 --all-targets` EXIT=0；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针）

- **开工与号位史**：开工 `HEAD=6862b740`（末节 R201＝INPUT-FHDRV-W）认领 **R202**（提交前重读 HEAD 末节核定）。目标二进制核对一致（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`）。任务记录 `.zcode/plans/battle-e0311-w-20261208.md`。
- **查库与重复消费识别**：e0311.md 消费注记一（R50）与 UNIT-QB-K1-W 消费注记（R75）在档——Q1–Q6＋Q7 已全量落码入桥；按任务令「已入桥面沿守升级、未入桥面全量落码」转沿守审计＋时效升级，不重复消费、不认领既有轮（先落保号纪律）。
- **审计定谳**：静态摘要 §7 归档表 75 行名集 × `quest_board_natives.rs` 分发臂名集字节归一后全等（首轮 comm 双向假差异＝grep 输出 CR 行尾伪影）；套件双锁 `static_summary_75_natives_match_registry`（§7×注册表名/签名/fn VA 逐行互证＋分类 31/41/3）／`bridge_all_75_natives_positive`（三族流程正向 75 名集全等）＋审计套件 `quest_leaderboard_multiboard_family_armed_75` ok；Q1–Q6＋Q7 契约项逐项对 `quest.rs`/`leaderboard.rs`/`multiboard.rs`/`mod.rs`/桥核对一致。
- **沿守升级四处（唯一码面增量，零行为）**：增补一（R68）收口的 U-QB-2/3/5/6 此前未回写代码注释——本窗回写：`leaderboard.rs`（`+0x3c`＝U-QB-6 ctor 只初始化 +0x20/+0x24/+0x2c/+0x30；队色＝U-QB-2 读取体 `0x6f324c90`→`&table[slot]`＝`[0x6fbe6194]+slot*4`；`strncmp_sign`＝U-QB-3 比较器 `0x6f3b54a0` 硬编码 `push 0x7fffffff` 全长比较）；`mod.rs`（`team_colors` 字段注同 U-QB-2）；`multiboard.rs`（U-QB-5 缩行上界确读 `[mb+0x1b0]`＋无符号 `jae`/`jb`，产品同源读 `row_count_field`）；`quest_board_natives.rs`（模块头队色行＋`TEAM_COLOR` 拒因文本改「全局表源未接线（已入档）」，保留「队色」字样对齐 `bridge_flows.rs` 断言）。沿留面核验不动（U-QB-1/7/9/11/12、U-Q2/Q4、串域结构化拒）。
- **审计观察（不改码，e0311.md 消费注记二登记）**：`IsLeaderboardDisplayed` 原版读帧可见位（`[lb+0xb0]&3==0`），产品读代理 `+0x28` displayed——产品模型中 displayed 为帧可见性唯一写方，headless 语义等价；帧可见位面归 HUD 渲染层（U-QB-12 带界）。
- **验证（主目录共享 target 定向实跑；全量未跑——多窗口令 2026-12-05）**：`cargo check -p war3 --all-targets` EXIT=0（触及四件零告警）；`battle_quest_board_e0311` **13/13** EXIT=0（96 向量机械对拍＋摘要行二次对拍＋Q7 锁＋桥级 6 测）；`native_coverage_audit_e0211` **15/15** EXIT=0；`jass_tick_exec_e0211_e0231` **40/40** EXIT=0；触及四件 `rustfmt --edition 2021 --check` 全过（LF 保持）。日志 `.local/battle-e0311-w/`。
- **账目**：`docs/evidence/e0311.md` 消费注记二（直列追加、纯 LF）＋`EVIDENCE.md` E-0311 行尾增补 token＋`TRACKS.md` TR-BATTLE 链头 R202 段＋本节（三共享档 BLOBFILE 自 `HEAD=6862b740` 字节构造；EVIDENCE/TRACKS blob CRLF、台账 blob LF，CR 守恒＋单锚唯一预验）＋任务记录。他窗在途件（menuflow/**、e0337 取证件、e0334、battle-parity-ledger 盘面在途编辑）零触碰零卷入。
## R203（2026-12-09 FHDRV-W2 沿留清账纯取证窗：消费注记九（FHDRV-W2，R185，`9f212a0c`）未决①–⑥六件定谳＋落码契约 C-EV5-1..6 交消费窗；零桥 Capstone 纯字节读 40/40 双跑同哈希；零 REA job、零新 E-ID、零 crates/、零 War3.exe 启动/attach、零运行期探针）

- **开工与号位史**：开工 `HEAD=a13bff23`（末节 R202＝E-0311-W）认领 **R203**（班中菜单轮不动对局台账＝号位成立；提交后核父=e629b4fd＋末节序列 R201→R202→R203 核定）。目标二进制核对一致（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`）；探针 `evidence/parsers/probe_e0313k_fhdrv_ev4_static.py`（sha256 `26aa2498…eebd8c`）→摘要 `evidence/summaries/e0313k-fhdrv-ev4-static.txt`（**40/40**，80,519 B，双跑同哈希 `131000aa0792beee513bd8fe509483f37dc90cdc5016ea4815bf00a95476beeb`）。桥热（判活 pid=23736 队列 0）全程零桥零 job。**命名史**：任务书示号 FHDRV-EV4 已被 R188 增补节占用（先落保号），本窗撞号让号顺延取 FHDRV-EV5（e0313.md 增补节标号；fhdrv 班序＝EV2 R171／EV3 R174／EV4 R188／INPUT-FHDRV-EV2 R195／本班第六）；探针/摘要前缀沿任务书字面 e0313k-fhdrv-ev4-*。任务记录 `.zcode/plans/battle-fhdrv-ev4-20261209.md`。
- **②[+0x23c] 写方链闭合（U-FH-4 邻域写方空洞闭）**：写方＝FUN_6f3617d0（85 B 累加存入体，0x6f3617f5 存入站：`[+0x23c]+=dt`／`[+0x384]+=dt`／`comiss [0x6f95fe7c]=3.0f` 溢出门→FUN_6f36ffb0(ecx=wf, word[CGameUI+0x28])＋`[+0x384]=0`）；唯一 E8 caller＝FUN_6f34d3d0（83 B，站 0x6f34d3f8）＝**AsyncIdleTick(0x40090094) 事件 handler**（dt=载荷+0x14＝墙钟 delta，EV5 §B 对合；ecx=[eax+0x3bc]=wf 装载）；注册体 FUN_6f355190＝FUN_6f30ed20 三连装（0x40090092→FUN_6f34d430 GameTick 14B 纯转发／0x40090093→FUN_6f34d440／0x40090094→FUN_6f34d3d0）＋对称注销 FUN_6f30f9a0；**姊妹 FUN_6f361830（28 B）＝[+0x238]+=dt**，caller＝IdleTick handler FUN_6f34d440（62 B，站 0x6f34d463；尾 FUN_6f175cf0()==1→FUN_6f175d00）＝**⑬站 [wf+0x238]（环境总推进 dt）写方随闭**；写覆盖扫描全 .text 恰 147 站（4B/8B/16B/2B/1B 形，逐站容器权威线性解码），wf 域真写方判别＝同触 wf 专属 +0x384 唯一命中；排除注记＝FUN_6f352800 [esi+0x230..0x23c]＝CGameUI 四指针槽惰建（SMemAlloc 0x28B line 0x373）非 dt 槽。
- **③FUN_6f0a27a0 族消费语义（负分数死参定谳）**：FUN_6f0a27a0（89 B，站 0x6f0a27dd 复钉）＝`[+0x108]` 门（slot10/e0297 S5 同门）→局部 {布局原点 [ecx+0xf8/0xfc]＋基 A 对 DAT_6fbb9dfc/e00}→FUN_6f190000(ecx=this+0x12c 内衬矩形存款基址, edx=&局部, 栈=[+0x13c] 负分数)；E8 callers 恰 2（0x6f0a83f1/0x6f0a9e24）；.rdata 零引用。FUN_6f190000（352 B）＝渲染变换体：矩形 [wf+0x12c] 中点×0.5f（[0x6f950d88]=`3f000000` 钉）居中化→FUN_6f0d30f0(±500.0f z 盒 `43fa0000/c3fa0000`)→恒等行 [0x6f95ac20]=(1,0,0,0) 三载→FUN_6f1add40({1,1,−1})→FUN_6f0e3940→平移局部（原点+基A−中点）→FUN_6f1ab2d0→尾 FUN_6f0e3970（R200 I3 同体）——**负分数栈参 [ebp+8] 全体访问站恰 0＝读入即弃（死参）＝EV3 §J「是否参与渲染插值」闭＝不参与**；施加+消费组合壳 FUN_6f0a83c0（FUN_6f0a2300 门开 eax≠0 才 FUN_6f0a27a0→FUN_6f0a8930→FUN_6f0a8da0；E8=0、.rdata 唯一站 0x6f95af54 表基沿留）；邻域读者 0x6f094a00/0x6f094be0＝分数真传 FUN_6f0bb1e0/0x6f0c2f90（深体沿留）。
- **④0.8/0.6 异除数几何（互逆常数对定谳）**：常数钉 .rdata [0x6f97b498]=`3f19999a`(0.6f)/[0x6f97b49c]=`3f4ccccd`(0.8f)（±0x18 邻域浮点常数表＝静态字面量，无分辨率推导写站）；FUN_6f78a2d0 全体（49 B）＝(ecx=&out_x, edx=&out_y, 栈=(os_x,os_y))，out×(0.8, 0.6)（零指针双门；E8 callers 恰 14＝FUN_6f058560/6f0587a0 CMouseEvent ctor 族源 [os_pkt+0x14/0x18]＋0x6f17f 输入域六站等）；与 FUN_6f78a1d0（EV3 §E ÷0.8/÷0.6→视口四值）＝**互逆对**＝UI 布局空间↔os/设备空间固定逐轴比例（比值 4:3）；0.8f 第三用法＝EV6 §C 槽 0「UI 全屏 quad {−1,0.8,−1} 形写站」旁证（imm 全镜像 21 站/.text 6）；**os_pkt 坐标上游定义归窗口输入窗**（INPUT-FHDRV-EV2 §H.3 维持）；设备 vt+0x48 slot18 再处理沿留（设备单例 [0x6fbc5420] 写站 0x6f0e2fbf∈ctor 0x6f0e2f70 已钉）；产品 `VIEWPORT_RECT_X/Y_DIVISOR` 钉值维持合法（理据升级＝固定逐轴互逆常数）。
- **⑤槽 46/47/48 callee 体逐件转录**：slot48 0x6f09b940=`33c0c20400` 空桩/slot30=`c3cc` 复钉；**勘误候选＝CScrollFrame::slot48 0x6f0a3d00 体长 32 B**（e0313j §3 记 30 B 与自载区间 [0x6f0a3d00,0x6f0a3d20)=0x20 不合）；slot46 FUN_6f0a20f0（374 B，e0313g §5 全录在库＋本窗行为定谳）三支：bit3 清＋bit0 清→ret 0／bit3 清＋bit0 置→直通委托内嵌布局对象 vt slot4＋旗域 **bit2(0x4)**=有效性写／bit3 置→子查询∪rectB 四分量 max 合并（e94a 行 45 edi=帧数据块）→有效性门→**rectA (y0,x0) 偏移尾**（[帧数据[2]/[3]] 加四角）；slot47 FUN_6f0a1f80（192 B）两支：bit3 清＝同形旗域 **bit3(0x8)**=有效性写／bit3 置＝**尺寸形转换** (0,0,w,h)（xorps [0x6f95a590]=`00000080×4` 16B 符号掩码钉；or bit3 置位站 0x6f0a1ff2 复钉）；e94a 取值链行 45/46/47/109 机械锚（套件钉）；W2 显式输入承载升级＝boundary_rect 合成形／inner_rect 尺寸形／flip_bit_c=[+0xc] bit3。
- **⑥析构通道五通道负结论（任务书「FUN_6f0a2300 门内析构支」假设证否）**：FUN_6f0a2300 全体（185 B）＝`[+0x108]` 门→p2→[+0x13c]（0x6f0a2324）→p3 16B→[+0x12c]（0x6f0a2330）→[+0x140]≠0→FUN_6f190170(p1)→[+0x158]/[+0x14c] 门→FUN_6f0a1480(4) 查询==0→环境还原四联（FUN_6f0a2aa0/6f0a2ae0/6f0a1400/6f0a1440）——**体内零析构通道触点**；**E8 callers 恰 16＝共享施加体**（帧宿主 0x6f368577＝其一、施加+消费壳 0x6f0a83e1＝另一）；**this=wf 勘误落定**（帧宿主站 0x6f368550 `mov ecx,esi`＋帧宿主头 0x6f3684ad `mov esi,ecx` 双字节钉——EV5 §C「thiscall ecx=CGameUI」勘误；[+0x108]/[+0x13c]/[+0x12c]/[+0x140]/[+0x158]/[+0x14c]/[+0x380] 全＝wf 字段；窗内 0x6f368548/55f=`[wf+0x380]+=dt23c` 内联累加补钉）；五通道＝①FUN_6f361130 E8/imm 零②FUN_6f3602f0 仅包装自站 0x6f361136③CGameUI 析构核 FUN_6f34bd40（1316 B）字节域 0x3bc disp 零④CGameUI slot1 dtor 0x6f34cbc0（43 B）自身零触发⑤全 .text `call [reg+4]` 恰 2477 站×回窗 0x40B wf 装载/[0x6fbb9d88] 读配对唯一命中 0x6f3c4162 **误报证否**（接收者=[esi+0x190]；真触点=0x6f3c4128/2b/31 FUN_6f34f3a0(1,0)→wf 装载→`[wf+0x250]=0`）＝**wf 析构通道显式静态触发站零（带界）；触发场景＝运行期/数据引用面沿留**；FUN_6f3602f0 析构核 921 B 体级转录沿留。
- **①根派发站归属与证据面**：注册/驱动链全闭合＝FUN_6f09a430（总装 51 B；E8 caller 恰 1＝0x6f02840e∈0x6f0280e0 glue 初始化带）→站 0x6f09a435/36 `push 0x6f09be30`（`68`+`30be096f` 钉；imm 全镜像恰 1）→FUN_6f1759d0(0x3f800000=层优先级 1.0f, 0, FUN_6f09be30, &DAT_6fbb9e20)＝CILayer 层插入→**FUN_6f09be30＝帧率刷新回调**（帧率门 [0x6fb662e4]＋根派发 0x6f09bf29 `call [eax+0x24]`（eax=[0x6fbb9d88]）＋hit-test 分发 0x6f09bf3b）＝**归属定谳：站主=FUN_6f09be30 层回调、根实例=become-root 全局 [0x6fbb9d88]**；**[0x6fbb9d88]=become-root 全局语义**（写站恰 2；setter FUN_6f09c9f0＝新根≠现根→旧≠0 `call [旧 vt+0x74]` slot29 停用→写→新≠0 `call [新 vt+0x70]` slot28 激活→清 9e18；E8 caller 恰 1＝slot6 包装 0x6f09ca30＝挂接必经 slot6(+0x18) 虚派发）；wf 可为根字节面（slot6 同包装＋slot28/29=0x6f09b7c0/0x6f09b890 两 vt 同值；CGameUI 自身 vt=0x6f98c3ec 非 slot6 形）；根实例身份两模型账面（根=wf 直挂说：构造唯一性＋slot11/12 引用恰 1＋活链；根=渲染根+子链说：EV3 §B 桥接未逐）——挂接站三候选体（CGameUI ctor 6120B/create 访问器/wf 装配体 2766B）`call [reg+0x18]` 零站＋156 wf 装载站×call [reg+0x18] 回窗配对零＝**静态未定位带界沿留**；HLAYER ctx 0x6fbb9e20 imm 恰 2（注册站＋0x6f09d538）层运行面沿留；产品 cgameui_present 直入维持（EV6 §D.1 先例）。
- **验证（纯取证窗）**：探针 40/40 自检 PASS 双跑同哈希（`131000aa…beeb`）；零 REA job（桥热未用）、零 crates/、零 War3.exe 启动/attach、零运行期探针、零行为代码；全量未跑（多窗口令 2026-12-05）；`evidence_index_format` 对本窗 EVIDENCE.md BLOBFILE 实跑 5/5 EXIT=0。运行日志 `.local/e0313k-run*.txt`。
- **账目**：`docs/evidence/e0313.md` 增补节（FHDRV-EV5，让号说明在节头）＋认领块登记＋落码契约 C-EV5-1..6＋`EVIDENCE.md` E-0313 行增补 token＋`TRACKS.md` TR-BATTLE 链头 R203 段＋本节（三共享档 BLOBFILE 自提交时 HEAD=e629b4fd 字节构造——班中菜单窗连落 138–143 轮，构造脚本运行时读当前 HEAD＝竞速正确形；EVIDENCE/TRACKS blob CRLF、台账 blob LF，CR 守恒＋单锚唯一预验；提交核父=e629b4fd、三文档 diff 仅本窗三增量、他窗行全保留）＋任务记录。他窗在途件（battle-parity-ledger 盘面在途编辑、e0334、misc_ui.rs、providers.rs）零触碰零卷入。

## R204（2026-12-09 FHDRV-W3 对局线纯消费写码窗：消费 E-0313 增补（FHDRV-EV5，R203，`cbb4fc3f`）落码契约 C-EV5-1..6 六件全量——帧宿主 dtime 链式承载＋五档面注记升级；触及套件 27/27＋同域 7 套件 56 测全绿；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉推断）

- **开工与号位史**：开工 `HEAD=cbb4fc3f`（末节 R203＝FHDRV-W2）认领 **R204**（提交前重读 HEAD 台账末节复核＝先落保号/后到让号；班中他窗连落三笔 d19977f6〔BLIGHT-W6 重复派工识别〕/f98a1340〔FHDRV-W2 R203 基点误述勘误〕/b36d780e〔MENU-E0337-W〕，台账末节仍 R203＝号位成立；**e0313.md 工作树被 f98a1340 提交操作重写为 CRLF 检出形，本窗未提交的注记十三追加被清＝本窗 blob 通道兜底重建，零他窗字节卷入**）。目标二进制核对一致（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`）。任务书示文件面 `world_runtime/world_entry/**` 前缀＝笔误，实际模块根 `crates/war3/src/world_entry/`（INPUT-FHDRV-W R201 同面），任务记录如实登记。证据契约六件先行落档（验收输入/预期）；查库命中即引零重复取证（FHDRV-EV5 十节＋e0313k 摘要 §1–§6＋EV2 §F 字节窗＋EV3 §H＋INPUT-FHDRV-EV2 承载基＋E-0231 事实G）。任务记录 `.zcode/plans/battle-fhdrv-w3-20261209.md`。
- **C-EV5-1（②写方链→链式承载）**：帧头取出清零接线（0x6f3684af 取出→dt23c／0x6f3684ce 清零——frame_walk.rs 根槽 11 派发站内随帧宿主体走；门关帧累加器保留＝与 [+0x238] 帧尾清零随臂走同族口径）；施加体 p1＝dt23c（EV2 §F 字节窗 `movss [esp],xmm1`＝[wf+0x23c] 派生——**非槽 11 p1**〔param_1[0]＝block.dt_p1 显式输入沿守〕）＝`FrameHostFrameData.traversal_p1` 值源改链式；deposit 侧 tick_consumers::IdleUi 既有模型面零改动（on_async_idle/on_idle_tick＝FUN_6f3617d0/FUN_6f361830 形字节级对合）；U-FH-4 闭（套件面一/面四/entry_cmdqueue hud_face 断言随闭翻面＝证据洞闭合合法更新，消费注记三 E12 先例）；沿留登记＝[wf+0x390] 累计钟（0x6f3684d8）/[wf+0x380]/[+0x388] 帧宿主侧 3 秒门域/⑤⑫⑳㉒ 站 dt23c 站参不建模。
- **C-EV5-2（③死参修面）**：`FrameHostFrameData.fraction_13c` 档面＝负分数读入即弃（FUN_6f190000 死栈参·渲染变换承载·零算术参与＝EV3 §J 闭）；traversal 承载只记录不建模；FUN_6f0a83c0 门序注记（产品零消费臂）。
- **C-EV5-3（④常数）**：`VIEWPORT_RECT_X/Y_DIVISOR` 注释升级（固定逐轴互逆常数·.rdata [0x6f97b498/9c] 字面量·比值 4:3）；套件对拍 `game_input::mouse_event::scale_os_to_ui` 常数位型（SCALE_X/Y_BITS＝0x3f4ccccd/0x3f19999a＝§3a 钉）＋零指针双门＝ABI 面注记（game_input/** 零触碰）。
- **C-EV5-4（⑤转录）**：`FrameWalkNode` 三显式输入档面升级（boundary_rect＝slot46 合成形〔∪rectB max 合并＋rectA (y0,x0) 偏移·旗域 bit2〕／inner_rect＝slot47 尺寸形 (0,0,w,h)〔走查体矩形 B 支注释同步〕／flip_bit_c 同控 46/47 行为支）；WALK_FLAG_GATE_A/B 补有效性写同位注记（旗域常量面不扩＝零有效性写臂域）。
- **C-EV5-5（⑥析构通道）**：带界负结论注记（五通道；FUN_6f0a2300 零析构触点＋E8 callers 恰 16＝共享施加体非帧宿主私体·this=wf 勘误落定）＋`FrameHostFrameData` 档头共享施加体形。
- **C-EV5-6（①归属）**：walk 入口注记升级（注册链 FUN_6f09a430→FUN_6f1759d0 CILayer→FUN_6f09be30 帧率刷新回调→根槽 9 站 0x6f09bf29；根实例=become-root 全局 [0x6fbb9d88]；挂接站 slot6 虚派发静态未定位＝两模型账面沿留）＋`FrameWalkBlock` p1/p2 写方定谳补钉（FUN_6f09be30 层回调站 0x6f09be4a/0x6f09be5a＝摘要 §3d 写站恰 2）。
- **验证（主目录共享 target 定向实跑）**：`cargo test --workspace --test world_entry_fxhost_e0231_e0313` **27/27 EXIT=0**（23 既有＋4 新增＝面十八链式承载逐帧取走不重不漏／面十九门关帧保留＋恢复派发追溯取走 0.09／面二十 deposit 3 秒溢出臂〔8×0.4→3.2>3.0 回调+复位，再 8 帧二次〕／面廿一 e0313k 机械锚〔EV5_SUMMARY_SHA `131000aa…beeb`＋§1/§3c/§4/§5 锚行〕＋scale_os_to_ui 对拍；首跑全绿）；同域 7 套件全绿 EXIT=0（world_entry_e0231 10＋world_entry_script_e0231 8＋battle_fx_env_e0313d 12＋battle_fx_env_e0313b 8＋frame_driver_e0231 9＋battle_input_fhdrv_e0313 4＋entry_cmdqueue_e0231 5〔hud_face 断言随链闭翻面〕）；`cargo check -p war3 --all-targets` EXIT=0（触及件零新警告）；触及件单文件 rustfmt 幂等（world_entry.rs/fxhost 套件/entry_cmdqueue rustfmt 后按行尾守卫配方恢复 CRLF）。**全量未跑（多窗口令 2026-12-05）**。
- **账目**：`docs/evidence/e0313.md` 消费注记十三（直列追加、HEAD blob 纯 LF＋增量纯 LF）＋`EVIDENCE.md` E-0313 行开发 token＋`TRACKS.md` TR-BATTLE 概览行 ⓪ 链头 R204 段＋台账本节；任务记录 `.zcode/plans/battle-fhdrv-w3-20261209.md`。e0313.md/台账＝BLOBFILE 自提交时 HEAD=`b36d780e` 字节构造（两档 HEAD blob 纯 LF＋增量纯 LF 零 CR；工作树在途面零卷入：e0313.md 工作树=他窗重写检出形、台账 stale 盘面 M＝用户裁决保持件）；EVIDENCE/TRACKS＝工作树直改（开工时与 HEAD 同基零他窗 hunks；班中他窗 b36d780e 落库后复核＝工作树仍==当前 HEAD＋本窗纯增量〔EVIDENCE CR 394/394、TRACKS CR 262/262 守恒；strip-token 逐字节==HEAD 双验〕，与他窗 E-0337 行/菜单行零同行冲突）。

## R205（2026-12-09 HEROMISC-W 对局线纯消费写码窗：消费 E-0308 Q2/H2＋E-0337 MENU-E0337-EV2 ②＋E-0211 J3＋E-0229 doo 覆盖序节——英雄常量供给接入本地对局世界启动；新套件 battle_hero_misc_e0308 5/5＋验收 4 套件全绿＋bin 结构化行实拍；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **开工与号位史**：开工 `HEAD=b511928e`（末节 R204＝FHDRV-W3）认领 **R205**（提交前重读 HEAD 台账末节复核）；哈希核对 War3.exe `487622dfee…`／Game.dll `e04d1716…` 双匹配；工作树他窗在途件（menu-chat-fonts 系 5 码面＋计划）零触碰零卷入。
- **时序接线（消费既有证据逐站复核）**：引擎序＝装载核期 config（FUN_6f1e99f0@0x6f1c61fb，E-0211 J3）→ begin_world（FUN_6f1c5bb0 十三段，E-0231 事实A）→ 挂载 FUN_6f68b6d0→FUN_6f02a5a0（开 [0x6fb59308]=Units\MiscGame.txt→FUN_6f022420 域填充＝FUN_6f6d7d60 实开 war3mapMisc.txt(+4)→FUN_6f02adb0 XP 表构建，E-0337-EV2 ② A 段 27 断言）→（FUN_6f1c7fe0 体内）main（FUN_6f1ef710@e0063 调用点 0x28505b，E-0229 doo 覆盖序节钉挂载∈[begin_world, main]）；产品序＝装载核期读档→begin_world 后 main 前安装（窗内精序未逐站 pin＝沿留①）。
- **落码四件**：①`hero_natives.rs` 尾 `TickExecCore::install_hero_misc`（常量与 XP 表同份输入生成并一起安装；既有 DomainTables〔物品/商店/专名/物品枚举/RNG 字〕原位保留＝只换常量标量域，E-0308 增补二承载面不随安装丢失；tick_exec 两 Default 值保留为车道缺省承载）＋`hero_misc_constants()` 读面；②`world_entry/script.rs` `install_hero_misc_constants`（车道缺席=None 结构化拒）；③`script_bootstrap.rs` `HeroMiscTexts`+`load_hero_misc_texts`（基础档=EffectChain 生效链首命中；覆盖档=`ChainScriptStore::read_map_file` 地图档域专属〔E-0337-EV2 ②挂载域〕；INI 文本 from_utf8_lossy＝键值 ASCII 域机械等价解释面）；④`main.rs` 世界启动站接线＋结构化行（HERO-MISC-BASE/HERO-MISC-OVERRIDE/HERO-MISC installed/HERO-MISC-LANE-MISSING）——`--map` 与菜单 Play 两路径共用同一站。
- **验证（主目录共享 target 定向实跑）**：新套件 `battle_hero_misc_e0308` **5/5**（m1 安装档身份 6145B/sha256 钉值/真档解析==V2 缺省表＋Booty Bay/Plunder Isle 覆盖档负事实；m2 合成 HM3W+MPQ 地图域单键 NeedHeroXP=150 递推表 [150,450,850,1350,1950,2650,3450,4350,5350,5350]＋未覆盖字段继承；m3 正常脚本主链 main 期 SetHeroLevel(u,3)→GetHeroXP native 差值 500→450；m4 重装整表重建旧键失效＋DomainTables 注入面跨安装保留＋新链重开不渗漏＋车道缺席 None；m5 损坏覆盖档零覆盖效果＋无覆盖档地图＋非 HM3W 错误面＋base 缺缺席省承载〔--nocapture 复跑零 SKIP_ENV=语料在档实跑〕）；验收套件 `battle_hero_e0308` **14/14**＋`world_entry_script_e0231` **8/8**＋`game_client_script` **11/11**（render，bin 级 Plunder Isle 子进程）＋`game_client_ai_g12_e0330` **7/7**（render，AI 供给器回归）；`cargo check -p war3 --features render --bin game_client` EXIT=0；触及件单文件 rustfmt 幂等（script_bootstrap.rs CRLF 检出形保持）；bin 结构化行实拍＝HERO-MISC-BASE source=War3Patch.mpq bytes=6145 lossy=false→HERO-MISC-OVERRIDE absent→WORLD-STARTED→HERO-MISC installed …need[0]=200 grant_hero[0]=100 grant_normal[0]=25→SCRIPT-MAIN ok code=1（站序=读档→begin_world→安装→main）。全量未跑（多窗口令 2026-12-05）。
- **勘误候选（机械锚=本窗 m1 断言）**：e0308.md 头部行内 MiscGame.txt sha256 `2228cf869991178c…` 与探针摘要 e0308-hero-static.txt §4 `2228cf869991d6ec…` 不一致——语料实算钉摘要值全绿，头部行=转录笔误候选，归属窗核定。
- **账目**：`docs/evidence/e0308.md` 消费注记三（直列追加、HEAD blob 纯 LF＋增量纯 LF）＋`EVIDENCE.md` E-0308 行开发 token＋`TRACKS.md` TR-BATTLE 概览行 ⓪ 链头 R205 段＋台账本节（BLOBFILE 自提交时 HEAD LF 字节构造）；任务记录 `.zcode/plans/battle-hero-misc-20261209.md`。
- **沿留未决（本窗新登记）**：①挂载在 [begin_world, main] 窗内精序未逐站 pin；②战役域 war3campaignMisc.txt（E-0337-EV2 +8）未消费（范围限普通地图）；③产品读档时点=装载核期 vs 引擎开档=挂载体内（数据面等价）；④war3mapMisc.txt 在安装 MPQ 的引擎可见性面未证（产品只读地图档域）；⑤HeroExpRange/GlobalExperience 等 U-H2 沿留键不在 parse 面（照旧）。

## R206（2026-12-09 HEROMISC-W2 对局线纯消费裁决窗：裁决消费注记三沿留②＝战役域 war3campaignMisc.txt 供给——不落码（产品战役流不可达∧战役流证据不闭合∧语料零真档样本），沿留维持改述为带触发条件沿留；纯文档四件；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 crates/ 触碰）

- **开工与号位史**：开工 `HEAD=50d1b728`（末节 R205＝HEROMISC-W）认领 **R206**（任务书示号 R207＝「R206 已被占则顺延」预号；开工实读台账末节 R205、全库零 R206/R207 字样，先落保号；提交前重读 HEAD 台账末节核定）。目标二进制核对一致（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`）；开工工作树干净零他窗在途件。任务记录 `.zcode/plans/battle-heromisc-w2-20261209.md`。
- **裁决＝不落码（禁止为落码而落码）**：沿留②「战役域 `war3campaignMisc.txt` 未消费」维持，改述为带触发条件沿留。三条任一即不落、本窗三条全中：①产品战役流不可达——`.w3n` 在装载单源门 `game_session::LoadSession::run` 即 `Unsupported`（`--map`／菜单 Play 同门；Skirmish Play 为唯一交接写站，屏 6→7 战役路由只切屏；`game_session_e0212`／`game_host_chain_e0212_e0209` 回归锁在位）；②战役流证据不闭合——任务发射链→`.w3n` 嵌套开档→任务图装载→世界启动时文件链组成无体级证据（E-0212 A3-10／E-0123 屏 7 case 表各止一层），`war3campaignMisc.txt` 战役流取档真身与链位未钉；③语料零真档样本（见下）。
- **查库命中（零重复取证，e0308.md 裁决注记首记为文）**：挂载链 E-0337-EV2 ② raw 逐体复核一致（`FUN_6f022420` 先 `[+8]` 后 `[+4]`；`FUN_6f0222d0`→`FUN_6f6d7d60` 实开、失败释放返 0）；**键级查询序＝地图域(+4)→战役域(+8)→基础配置**（`FUN_6f02a380`／`6f02a4b0`／`6f02a420`→`FUN_6f022250`〔先 +4 后 +8 探测〕→`FUN_6f022080`／`6f0220f0` 同序取值；域探测 `FUN_6f6d5df0`＝`FUN_6f18b190(键,0)≠0`；域 int 取值 `FUN_6f6cf080`＝域文档上的 `FUN_6f18aff0`，与回落支同原语；E-0134 ⑤ 对合）；开档原语基础档／+4／+8 同形（`FUN_6f18b1d0`→`FUN_6f1899f0`，第三参 0；E-0026）。
- **语料读数（本地诊断，未入证据库＝W2-④）**：`war3campaignMisc.txt` 按名哈希查安装四档、档内唯一 `.w3n`（War3x.mpq `DemoCampaign.w3n`）、内置战役关卡图容器 100（`Maps\Campaign\` War3Patch.mpq 56＋war3.mpq 44）、磁盘 DotA v6.83d——**全 MISSING**（正控 `Units\MiscGame.txt`＝War3Patch.mpq 6145B §4 钉值、`DemoCampaign.w3n` 内 `war3campaign.w3f` 303B 命中）＝基准语料 +8 域恒空、无真档验收向量；读体 `probe_e0130_mpq_effective.Arch`，探针双跑同哈希（`8657383a…c4f9`），脚本与输出留 `.local/battle-heromisc-w2/`。**附带读数**（+4 地图域真档样本，交后续写码窗 W2-⑤）：TFT 兽族战役 12 图（`Maps\Campaign\OrcX*.w3x`）档内 `war3mapMisc.txt` 72/92B（`MaxHeroLevel=15`／`HeroFactorXP=80,70,60,50`／`PawnItemRate=0.25`）＋DotA 档内 1758B（`MaxHeroLevel=25`／`NeedHeroXP` 24 值等）。
- **触发条件与未决**：T1 战役流入产品且链证据闭合／T2 出现 +8 域非空的可达真档样本且开档原语 0 支打开域钉死，任一成立另开写码窗；W2-① 战役流取档链（归战役面取证窗）／W2-② float 域取值体 `FUN_6f0221d0` 不在库＋两探测/取值调用 ECX 绑定 asm 级未钉／W2-③ `FUN_6f048c10` 打开域（E-0026 未决）／W2-④ 语料读数入证据库登记／W2-⑤ 真档验收样本交后续写码窗。注释时效候选（归 `game_session` 归属窗）：`.w3n` 拒因文本「E-0212 未决⑩未取证」过时（索引行已记未决⑩由 E-0229 续窗闭、`glue/w3f.rs` 已转录）。
- **验证（纯文档）**：`cargo test --workspace --test evidence_index_format` **5 passed; 0 failed** EXIT=0（sentinel clean 前置；本窗 `docs/EVIDENCE.md` 零触碰，读数对当时主目录工作树形）；`cargo check -p war3 --all-targets` **EXIT=101**＝6 error 全在 `menuflow/lan.rs`（`ChatFaceHandles` 未定义／`chat_lines` 字段缺）——他窗 menu-chat 在途件（班中现身 `crates/war3/src/menuflow/lan.rs`、`glue/mod.rs`、`font/{markup,misc_ui}.rs` M 与 `glue/textarea*` ??；`ChatFaceHandles` 仅存在于在途件、HEAD 零此符号且 `chat_lines` 字段 HEAD 自洽定义），lib 本体零 error（28 warnings 既有基线）；本窗零 `crates/` 触碰＝无可检 Rust 触及面，不代修他窗件（提交清单零 `crates/` 件），提交态绿读数待他窗收口后主目录重跑。日志 `.local/battle-heromisc-w2/{test-evidence_index_format,check-war3-all-targets}.txt`。全量未跑（多窗口令 2026-12-05）。
- **账目**：`docs/evidence/e0308.md` 认领行＋裁决注记（BLOBFILE 自提交时 HEAD 纯 LF 字节构造）＋台账本节（同）＋`docs/TRACKS.md` TR-BATTLE 概览行链头 R206（BLOBFILE，CRLF 守恒）＋任务记录（新文件）；`docs/EVIDENCE.md` 不动（纯裁决无新消费边）；他窗在途面零触碰零卷入；全量未跑（多窗口令 2026-12-05）。

## R207（2026-12-09 UNIT-CREATE-W 对局线消费裁决窗：裁决并消费 R199〔UANIM-W7〕沿留②③——② `CreateBlightedGoldmine` 双体＝已落码（每次调用并存两体：隐藏中立被动 'ngol' 基座＋返回调用者槽 'ugol'；新子模块 `tick_exec/native/blight_goldmine.rs`＋新套件 `battle_blight_goldmine_e0253_e0278` 3/3＋同域回归合计 23 套件 325/325 全绿）；③ `CreateCorpse` 经包装后立即转尸体＝裁决不落（叶子面空洞，纯登记）；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **开工与号位史**：开工 `HEAD=50d1b728`（末节 R205＝HEROMISC-W）暂认任务书示号 **R208**；提交前重读 HEAD 台账末节核定＝R206（HEROMISC-W2 先落保号取 R206、其示号 R207 已弃），R207 全库零认领 ⇒ 按「先落保号、后到让号」实取 **R207**（任务书示号 R208＝预号；构造 blob 时再读末节，若已前移则让号顺延）。目标二进制核对一致（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`）；`git fetch` 代理路由 TLS 断开、直连 `ls-remote` 探通（远端＝开窗 HEAD）。班中主目录现身他窗在途件（菜单线 font/menuflow/glue 码面＋`docs/EVIDENCE.md`/e0300/e0325）——零触碰零卷入，共享档全走 `PATH=BLOBFILE`。任务记录 `.zcode/plans/battle-unit-create-w-20261209.md`。
- **查库（零重复取证）**：`docs/evidence/` 全文 grep 命中在档——②＝E-0253 §3（Ghidra 结构）＋E-0278 面⑦（`read_bytes 0x6f1dd900 288B`，`ev_43e3db40…`）＋E-0336 增补（UANIM-EV6）面② F2-2＋E-0318 V5（`vt+0x84` 隐藏支）＋melee71 闭包摘要 `BlightGoldMineForPlayerBJ`；③＝E-0264 面⑤＋job g 伪码 `ev_4c68d334…`＋deathsource i 伪码 `ev_49cf5aa6…`。库内 288B 与盘上 Game.dll 同址字节只读比对一致后解码（零桥、零 job）。
- **裁决②（E-0253 消费注记四，契约 C-GM-1..8）**：双体语义可按既有证据落码——每次调用**并存两体**（非按条件二选一）：站① `0x6f1dd93d` 建槽 `0xf` 的 `'ngol'` 基座并 `vt[0x84]` 隐藏，站② `0x6f1dd965` 建调用者槽 `'ugol'`，**返回 `'ugol'` 句柄**（基座不注册 JASS 句柄）。任务书括注「活金矿/废金矿两 id」读法不成立；本 native 体内 9 个 E8 目标无一属 blight 域。产品旧臂（E-0278 R2 消费注记）只建调用者槽单体 `'ngol'` 并返回＝类型与返回体两处偏差。
- **落码**：①新子模块 `crates/war3/src/script_runtime/tick_exec/native/blight_goldmine.rs`（`units.rs` 已满 1000 行）＝`create_blighted_goldmine_6f1dd900` 逐站转录＋9 站 E8 站表＋站址常量，类型/槽常量单源取 `world_runtime::ai::{FOURCC_GOLD_MINE,FOURCC_HAUNTED_GOLD_MINE}` 与 `world_runtime::harvest::PLAYER_NEUTRAL_PASSIVE`；②`native/units.rs` 臂改委托、`native.rs` 挂模、`tick_exec.rs` 再导出测试面常量；③`records.rs` `UnitRecord.haunted_mine_base`（仅闹鬼矿行有值＝基座单位键的配对登记）；④隐藏走 `unit_attrs::appearance::show_unit(_, 基座, false)` 单源，两体各入 `mark_creation_station`。**显式不落（C-GM-7）**：能力键链 `FUN_6f4b88a0(0,0,1,1)`→`FUN_6f46f440(ecx=闹鬼矿)`≠0→`FUN_6f4c7090(rec, 基座)`（键 fourCC＝E-0278 未决④、三体未逐）。
- **被改旧行为**：`CreateBlightedGoldmine` 返回行由调用者槽 `'ngol'` 改为 `'ugol'`，新增隐藏的中立被动 `'ngol'` 基座行（世界单位集与落世界账本每调用各 +1）；两体均入创建站登记。旧钉值随证翻面：`melee_e0278::goldmine_factory_and_target_order`（返回行 `'ngol'`→`'ugol'`＋基座行）。
- **裁决③（E-0264 裁决注记）＝不落**：顶层投递序在库伪码闭合（`FUN_6f1ddab0`：包装→`FUN_6f676f60(0,0)`→`0xd015a`→flesh 位门 `0xd0159`＋嵌套门 `0xd0158`→`FUN_6f6607d0`→句柄；门极性两档读法由伪码定谳），叶子面空洞——`0xd015a` 处理器 `FUN_6f67eac0` 无体、`0xd0164` 全执行在新建单位上的效果未登记、`FUN_6f6607d0`/`FUN_6f675070(0)` 仅标签级、`[unit+0x5c]` flesh 位初值源列（init 块 `[block+0x19c]`）未登记、英雄门偏移两档相抵（勘误候选）。只接创建站不建覆写会使尸体停在站立态 ⇒ 零行为码；缺口清单交下一取证窗。
- **验证（主目录共享 target 定向实跑；全量未跑——多窗口令 2026-12-05）**：`cargo test --workspace --test battle_blight_goldmine_e0253_e0278`＝**3 passed; 0 failed**（首跑两红＝测试件自身缺陷〔raw 为缩进排版 JSON／rel32 解码漏加站内偏移〕，修测试件后绿；Game.dll 同址字节门实跑零 SKIP）；同域 23 套件（新套件＋`melee_e0278` 10＋`battle_blight_core_e0278` 45＋`battle_unit_anim_e0336d/b/c` 8/16/8＋`battle_unit_anim_events_e0336` 24＋`battle_unit_anim_e0332` 19＋`battle_unit_anim_integrate_e0332` 12＋`battle_unit_attrs_e0318` 7＋`melee_world_units_e0253` 3＋`world_read_units_e0253` 5＋`world_formation_melee_e0253` 4＋`world_entry_script_e0231` 8＋`melee_closure_audit_e0269` 1＋`native_coverage_audit_e0211` 15＋`economy_harvest_e0256_e0258` 17＋`battle_prod_attack_gather_r75` 4＋`units_doo_e0241` 12＋`battle_misc_ui_flow_e0328`/`_bridge` 35/14＋`game_hud_e0209` 8＋`attack_chain_e0257_e0247` 47）**325 passed; 0 failed** EXIT=0（仅 war3 一件 Compiling）；变异自证三项（撤隐藏／撤配对／回退旧单体）皆在预期断言处红、源码逐字节复原；`cargo check -p war3 --lib`／`--all-targets` EXIT=0（本窗文件零告警）；触及七件 `rustfmt --edition 2021 --check` 零差异（CRLF 检出形件走保行尾补丁、未直接跑 rustfmt 改写）；`evidence_index_format` 对本窗 EVIDENCE blob 实跑 **5/5**。
- **账目**：`docs/evidence/e0253.md` 认领块＋消费注记四（②）＋`docs/evidence/e0264.md` 认领块＋裁决注记（③）＋`docs/evidence/e0278.md`／`e0336.md` 指针节＋`docs/EVIDENCE.md` E-0253/E-0264/E-0278/E-0336 四行开发列 token＋`docs/TRACKS.md` TR-BATTLE 概览行 ⓪ 链头 R207 段＋本节＋任务记录；EVIDENCE/TRACKS/台账/e0278/e0336 五共享档 `PATH=BLOBFILE` 自提交时 HEAD 字节构造（EVIDENCE/TRACKS blob CRLF，余 LF；CR 守恒＋单锚唯一预验）；他窗在途件零触碰零卷入。
- **沿留**：①E-0278 未决④＋`FUN_6f4b88a0`/`FUN_6f46f440(ecx=闹鬼矿)`/`FUN_6f4c7090` 三体（闹鬼矿↔基座挂接与闹鬼矿侧资源量读写面）；②隐藏基座在枚举族的可见性（E-0253 未决③枚举核）；③`CreateCorpse` 转尸体叶子面五项（E-0264 裁决注记缺口清单）归死亡/造尸域取证窗；④`UnitRecord.face` 度域原值 vs 引擎弧度（`create_unit_world` 全域约定，非本刀）；⑤勘误候选两则（E-0253 §3/§11「缺省朝向」读法、E-0264 面⑤英雄门偏移 `+0xcc` vs `+0x33`）归归属窗。


## R209（2026-12-09 UNIT-ATTR-AEGM-W 对局线消费裁决窗：消费 R199（UANIM-W7，e0336.md 消费注记五）沿留④⑤——④裁决不落（带触发条件沿留）、⑤直调无尾站并行队列＋UnitInitTable 持有接线落码（契约 C-AS-1..7）；新套件 battle_unit_anim_e0336e 8/8＋同域 16 套件全绿；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **认领与号位**：开窗 `HEAD=1b9a9202`（末节 R206＝HEROMISC-W2），任务书示号 R209（R206/R207/R208 已落号则顺延）；班中 `2d851152`（菜单线他轨）与 `821af5c1`（UNIT-CREATE-W 落 **R207**——e0336.md 落消费注记六＝沿留②③指针，本窗顺位改登记**消费注记七**）先落；提交前重读末节核定（台账与 e0336.md 工作树 M＝陈旧基删除形〔缺 R207/R208 增量旧检出〕零触碰，增量全走 BLOBFILE 自提交时 HEAD 字节构造）。目标二进制双匹配（`War3.exe` `487622df…`／`Game.dll` `e04d1716…0c3a`）。
- **④ 裁决不落**（三判据任一即不落、全中）：证据不闭合（F2-7 仅调用站三实参字节钉＋CFG 定界，两效应体无全函数转录——EV4 仅体头窗 ≤14 ins）∧产品零承载（'Aegm' 仅 E-0258 采集域纯核零生产调用·CAbilityExhume 无实例域·spell 域仅订单词条）∧域路由维持（「归对应技能域」成立）；沿留改述带触发条件沿留（T1 技能域取证窗效应体级＋条件判定源＋Exhume 消息序键链；T2 技能实例域承载落地）；无勘误候选（沿留原句参数与 F2-7 字节钉逐参一致）。详见 e0336.md 消费注记七。
- **⑤ 接线落码**（契约 C-AS-1..7 先行定稿于任务记录；查库实况＝`mark_direct_birth_stand(_for_type)`/`set_init_table`/`register_unit_type`/`mark_creation_station_from_init_table` 全仓零生产调用方，生产车道两半均未承载）：C-AS-1 `UnitAttrState.direct_birth_stand_pending` 并行队列（载荷同形、句柄升序取走即清）；C-AS-4 `TickExecCore.unit_init_table` 直接持有＋`install_unit_init_table`/`unit_init_table()`；C-AS-5 `mark_creation_station` 载荷 SLK 真值填充（未命中 F5-3 退零；**表未装退缺省零**＝现状守恒）——包装路径全站点单点生效；C-AS-2 新 `mark_direct_birth_station`＝`RestoreUnit` 臂（q5_q6.rs）登记直调队列严禁混用；C-AS-3 `UnitAnimHost::take_requests` 直调队列三路消费（E3-2 深 2 首帧 birth(0)）；C-AS-6 `WorldEntryChain::install_unit_init_table` 链级供给＋`install_script_lane` 自动绑定＋`assemble_prelude` 同站供给（`ai_script_source` G12 同形；`.w3u` 覆写按 init_slk 契约留上层）；触及八源件＋一新套件。
- **验证（主目录共享 target 定向；全量未跑〔多窗口令 2026-12-05〕）**：`battle_unit_anim_e0336e` **8/8**（两跑同数；0 SKIP_ENV——真语料 UnitObjDb 与链级供给用例实跑）＋同域回归 **16 套件全绿**＝battle_unit_anim_e0336d 8＋e0336b 16＋e0336c 8＋events 24＋e0332 19＋integrate 12＋unit_attrs_e0318 7＋motion_wire_e0250 6＋world_entry_script_e0231 8＋world_entry_e0231 10＋world_entry_fxhost 27＋battle_hero_misc_e0308 5＋battle_blight_goldmine_e0253_e0278 3＋melee_world_units_e0253 3＋melee_e0278 10＋jass_rng_core_e0253 15（合计 181/181；e0336d/events/attrs 三件首轮 LNK1104＝多窗构建风暴，`--no-run` 配方循环重试收敛后全绿）＋`cargo check -p war3 --all-targets` EXIT=0（0 error；触及面零新告警）＋触及九件 `rustfmt --edition 2021 --check` 全过。
- **账目**：e0336.md 消费注记七（BLOBFILE 自 HEAD 纯 LF）＋`EVIDENCE.md` E-0336 行开发列 token＋`TRACKS.md` TR-BATTLE 链头 R209 段（两件工作树干净＝直改直暂存，CR 守恒 394/262）＋台账本节（BLOBFILE）＋任务记录 `.zcode/plans/battle-unit-attr-aegm-w-20261209.md`；他窗在途件（menuflow/glue/font/e0325/e0300/e0278 盘面）零触碰零卷入。

## R210（2026-12-09 HUD-EV10 对局线纯取证窗：E-0333 增补（HUD-EV10）＝消费注记十一（HUD-W10，R200）沿留五面定谳＝①层队列容器/有序插入/出队②激活＝调度布防与 id↔键③八回调遍历消费体④FUN_6f0e3970 写入体链＋Draw 基矩阵真源（K19/K20）⑤顶右锚定（顶中假设证否）＋255B 无字符串复核（K21）；零桥探针 static 221/221＋emu 43/43 双跑同哈希；零 REA job、零 War3.exe 启动/attach、零运行期探针、零 crates/ 触碰、零新 E-ID）

- **开工与号位史**：开工 `HEAD=50d1b728`（末节 R205＝HEROMISC-W）按任务书认领 R206＋增补标号 HUD-EV10（E-0333 档内 EV 班序第十，全库未占用）；班中 R206（HEROMISC-W2）／R207（UNIT-CREATE-W）／R209（UNIT-ATTR-AEGM-W）三窗相继先落保号（R208 弃号），本窗让号实取 **R210**（提交前重读 `HEAD=6454df43` 末节＝R209 核定）。目标二进制核对一致（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`）；REA 桥冷（驱动未运行、队列 1）已报用户全程零触碰。任务记录 `.zcode/plans/battle-hud-ev10-20261209.md`。
- **①层队列容器/登记/有序插入/出队**：CSimpleTop ctor FUN_6f0b6a00 尾站四层槽 eh 向量构造（FUN_6f771ab4，first=top+0x874、size 0x18、count 4）＝层槽 24B 六域 {+0 块容量/+4 提交/+8 数据指针/+0xc 粒度/+0x10 计数/+0x14 预留}；层数组池名 `.PAVFRAMEPRIORITY@@`（0x6fb7d550）；全局 top 槽 [0x6fbba0d0]；ctor 清捕获帧 [top+0x16c]／拖拽帧 [top+0x170]＋置层4汇总旗 [top+0x870]=1。入队 FUN_6f0b7670（76 条）＝**无序降序稳定插入**（排序键 node+4、新键>现存键即定位其前、相等保登记序——手推「升序」被执行台 1751 步推翻）＋扩容 +8／粒度 FUN_6f0b70e0（≥0x40 封顶并写回粒度域；域非零整函数不被调）／块容量 roundup→FUN_6f0b8280 Storm!405 重分配。出队 FUN_6f0b8a80（60 条）＝线性查首匹配→FUN_6f0b86a0 移位删除（57 条，缩容步 −8 对称）→Storm!403 'delete'→捕获帧 [top+0x16c] slot24 通知＋清零→末节点 FUN_6f0b73b0 注销层；未登记/空层零副作用；E8 站指令级恰 3。
- **②激活＝调度布防与 id↔键**：激活 FUN_6f0b74c0（91 条四臂跳表 0x6f0b75f0）／注销 FUN_6f0b73b0（83 条，跳表 0x6f0b74b0）对偶；布防八站＝层0 id1/0x6f0b79a0、层1 id8/0x6f0b7a50＋id9/0x6f0b7bd0＋id0xa/0x6f0b7b10、层2 id0xc/0x6f0b7fd0＋id0xb/0x6f0b7f40＋id0xe/0x6f0b80d0、层3 id0x10/0x6f0b8160（布防 FUN_6f057a90(id,cb,top,1.0f)／对偶 FUN_6f058060(id,cb,top,−1)）；**调度 id↔事件键全表**＝十三安装器 0x6f0590c0..0x6f059480 指令级复读（E-0164/E-0170⑤ 键域在档、id 列本窗新增：1→0x40060067/0x1b→0x40060068/8→0x40060064/0xa→0x40060065/9→0x40060066/0xb→0x400500c8/0xf→0x400500cc/0xc→0x400500ca/0xd→0x400500cb/0xe→0x400500c9/0x10→0x400500cd/2→0x40040065/0x1c→0x40040064）；层布防八 id 键全等；层 4＝汇总臂（[top+0x870] 旗）。布防 E8 站指令级激活 13／注销 13、dword 零引用。
- **③遍历消费体与帧侧**：八回调＝层0 FUN_6f0b79a0（62 条）slot16＋CCharEvent 合成事件键 0x40060067；层1 三回调 FUN_6f0b7a50/7b10/7bd0（各 65 条）slot17/18/19＋CKeyEvent 0x40060064/65/66；层3 FUN_6f0b8160（56 条）slot22＋CMouseEvent 拷贝（FUN_6f058560 0x34B：+8 键改写、+0x10..+0x20 源头 5 dword、+0x24/+0x28＝源坐标经 FUN_6f78a2d0 ×(0.8,0.6)〔E-0313 FHDRV-EV5④ 同体〕）键 0x400500cd；层2 FUN_6f0b7fd0（85 条）树走查布防侧＝源事件 36B 存档 [top+0x8d4]/[top+0x168]=1/捕获帧换座（旧帧 slot24→清/写→新帧 slot23）；FUN_6f0b7f40/80d0（各 48 条）拖拽臂门 [top+0x170]；八回调 sete 返 !handled＋首非零断链＋空层返 1。帧侧进/离层 FUN_6f0b95d0/9570＋**slot26=FUN_6f0ba100／slot25=FUN_6f0b96b0 成对**（52 张 RTTI 虚表 [vt+0x64]/[vt+0x68]；slot25 E8 零站）＋CSimpleFrame 关停体 0x6f0b8f30；**K21**＝EV8②「0x6f0ba0f0 13 字节」实测 15 字节＋1CC。
- **④FUN_6f0e3970 写入体链＋K20**：13B thunk＝push ecx/mov ecx,[0x6fbc5420]/call [eax+0x50]＝设备单例槽 20 基 A setter（E-0254/E-0268/E-0304 在档链字节互证：FUN_6f0f11b0→FUN_6f0e71a0 3×movdqu 平拷 12 浮→ctx+0x13c＋脏旗 [ctx+0xbe0]=1）；读体对偶 FUN_6f0e3a00→FUN_6f0e7340（基 A 读 48B）／FUN_6f0e3910→FUN_6f0e70a0（投影影子读 64B）＋影子写 FUN_6f0e7100；槽 19 体 FUN_6f0f1100＝影子脏检（等→零上载/不等→写影子＋FUN_6f0f1010 恰 1）；执行台 E6.1–E6.9 端到端含捕获-恢复往返逐位。**K20**＝E-0295「基 A 包装全库 16 站」漏计 Draw FUN_6f3a3120×4（0x6f3a34b0/38f0/3a06/3aaf）＝指令级全镜像恰 20 站 12 宿主（procedure_callers 在档 11 宿主同漏＝假阴性通道实证）。
- **⑤Draw 基矩阵真源（K19）**：头段 movaps/movups 六对＝恒等初值 (1,0,0,0) 存储半（带内 xmm0 仅由该常量装入）；真矩阵源＝0x6f3a3228 lea ecx,[ebp-0x1a0] 直达 0x6f3a32ba call FUN_6f0e3a00 读设备基 A（0x6f3a32bf/32c5 读投影影子→[ebp-0x280]）；相机链 FUN_6f0a2780（0x6f3a32fc）在两读后；恢复 0x6f3a34a5/34aa/34b0；逐点状态块 pass1 0x6f3a38bf/38ea→38e5/38f0、pass2 39d5/3a00→39fb/3a06；EV8④/注记十一 I3「显式输入」读法翻案＝基矩阵承载设备当前基 A/投影影子。
- **⑥顶右锚定（顶中假设证否）**：锚原语 FUN_6f0bd8a0（43 条 ret 0x18；347 站指令级全验证，EV7⑥ 计数复钉）六栈参＋CFramePointRelative（vt 0x6f95d470；ctor FUN_6f0ca670）＝字节索引表 0x6f0ca7ac=012012012（X 列）/0x6f0ca8ac=000111222（Y 行）→三臂（左 c1/中 ×0.5〔0x6f950d88〕/右 c3；上 c2/中/下 c0）＋偏移×尺度＋翻转旗符号掩码归一＝**九点表 0=上左…8=下右**（emu E5.1 52 向量位型对拍；越界 id→缺省 [0x6fbba120]）；父挂接 FUN_6f0bd750＝锚0/8 偏移(0,0) 填满＋布局链 0x6fb6641c/0x6fb66420→FUN_6f0bd6b0→FUN_6f0bd280 逐帧九锚环递归；CGameUI ctor（FUN_6f349fa0，源串 CGameUI.cpp）锚表 19 站逐站提取＝SimpleConsole 以名建（名经 FUN_6f324ad0）存 [CGameUI+0x428]→FUN_6f0bd750 填满；**ResourceBarFrame 0x6f34ac5f FUN_6f090a60（父=SimpleConsole）存 [CGameUI+0x3cc]→0x6f34ac85 FUN_6f0bd8a0(锚2, CGameUI+0xb4, 锚2, 0,0,1)＝锚2(上右)↔自身帧锚2 (0,0) 立即布局**（UpperButtonBarFrame 同 2↔2）＝**栏体屏上锚＝右上角钉定由父域 ctor 代码施加**（非缺省装载体 EV8⑤ 负结论复验、非栏体自身 EV7⑥ 三通道复验）——EV7⑥/EV8⑤/EV9「父挂接/走查域」沿留闭合；CinematicPanel FUN_6f0909c0 存 [CGameUI+0x400]。
- **⑦255B 无字符串复核成立**：查表 0x6f366850..0x6f36694e 直方图 {0:1,1:2,2:1,3:251}＋末字节 0x02→CC→下函数序言；全镜像 dword 引用各恰 1（体内两读站）＋.reloc HIGHLOW 槽同；宿主 FUN_6f3655d0 真体 1191 条 155 绝对地址中数据区 29 个零可打印串——机制名「选择子→查询臂映射表」维持。
- **落码契约 C-EV10-1..6**：C-EV10-1 层槽六域/降序稳定插入/扩缩容粒度（frame_slot14.rs）；C-EV10-2 出队全链＋布防八站＋id↔键映射＋汇总旗；C-EV10-3 八回调遍历消费体；C-EV10-4 minimap/draw.rs 基矩阵修面（真源读设备基 A/投影影子；K19/K20 随窗翻面）；C-EV10-5 宿主矩形登记面（锚算式承载升级口）；C-EV10-6 panel_ctrl.rs 255B 零行为登记。
- **验证（纯取证窗）**：静态探针 221/221（probe sha256 b7e038c7…8a6f6；摘要 34,996 B sha256 0d8f242e…571a）＋执行台探针 43/43（probe sha256 56fa9162…fff3f1；摘要 7,456 B sha256 3bc46517…996a）双跑同哈希＋--check 逐字节一致；坑实录七则（手推升序被 1751 步推翻／cookie 替身须透传 eax／unicorn 同址自改码 TB 缓存换址规避／模型输入须 f32 舍入／32 位 disp32 绝对址／回扫入口判据补被引用形／capstone 操作数空格形）；evidence_index_format 读数见任务记录；**全量未跑（多窗口令 2026-12-05）**。
- **账目**：docs/evidence/e0333.md 增补（HUD-EV10）节（直列追加纯 LF）＋EVIDENCE.md E-0333 行增补 token＋TRACKS.md TR-BATTLE 链头 R210 段＋本节（三共享档 BLOBFILE 自提交时 HEAD 字节构造；EVIDENCE/TRACKS blob CRLF 守恒、台账 blob LF）＋任务记录。他窗在途件（e0253/e0264/e0278/e0308/e0336 盘面、菜单线各件）零触碰零卷入。
- **沿留（移交）**：布防八调度 id（1/8/9/0xa/0xb/0xc/0xe/0x10）业务名；帧侧进出层 8 宿主（0x6f0bb2a0 等）业务语义；FUN_6f0b8980 摘子对象体级；[0x6fbba120] 运行期初值（镜像 0.0）；cursor_info[8..10] 与内层四目标深体（EV9 维持）；cls1 重试域深体（EV8③ 维持）。

## R211（2026-12-09 HUD-EV10-W 对局线纯消费写码窗：消费 R210（HUD-EV10，cb05b337）契约 C-EV10-1..6 六件全量落码（消费注记十二）＝C-EV10-1 层槽六域/入队无序降序稳定/扩缩容粒度＋C-EV10-2 出队全链/布防八站/调度 id↔事件键全表/层4汇总旗＋C-EV10-3 八回调遍历/树走查捕获帧记帐精化/K21 15字节翻面＋C-EV10-4 minimap draw 基矩阵真源读设备（K19/K20 翻面）＋C-EV10-5 frame_chain 顶右锚定证否「顶中」（九点表/三臂/父挂接/布局链/锚站 0x6f34ac85）＋C-EV10-6 panel_ctrl 255B 无字符串零行为登记；新套件 battle_hud_e0333k 11/11＋同域 24 套件 295/0（隔离树）；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **认领与号位**：开窗 `HEAD=b2c393d7`（末节 R210）认领 **R211**（开工实读 R211 全库零认领）；班中 `3750d922`（世界渲染线他轨纯文档）先落＝本窗文件面零冲突；提交前重读台账末节核定（台账工作树 M＝陈旧基删除形〔缺 R207/R209/R210 增量旧检出〕零触碰，本节增量走 BLOBFILE 自提交时 HEAD 字节构造）。目标二进制核对一致（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`）。任务记录 `.zcode/plans/battle-hud-ev10-w-20261209.md`。
- **查库与消费（零重复取证）**：主证＝e0333.md 增补（HUD-EV10）节＋`evidence/summaries/e0333k-hud-ev10-static.txt`（221/221，LF sha256 `0d8f242e…571a`）＋`evidence/summaries/e0333k-hud-ev10-emu.txt`（43/43，LF sha256 `3bc46517…996a`）＝套件身份钉；查库命中即引＝E-0254/E-0268/E-0295/E-0304（设备槽 19/20/21 链在档字节互证）／E-0164/E-0170⑤（十三安装器键域在档、id 列 EV10 新增）／E-0313 FHDRV-EV5④（0.8f=0x3f4ccccd／0.6f=0x3f19999a 互逆常数位型）／E-0264（锚原语 347 站基数）／EV7⑥/EV8⑤/EV9 沿留原文零触碰。
- **落码（契约指面四件＋既有套件一处随证翻面）**：C-EV10-1/2/3＝`frame_slot14.rs`（+636 行）＝层槽六域 [`LAYER_SLOT_DOMAINS`]＋CSimpleTop/槽 ctor·dtor·eh 迭代器·全局 top 槽·池名钉＋[`LayerSlotState`]（enqueue 无序降序稳定＋扩容带预留 +8/粒度域零缺省算式写回/块容量 roundup/越块容量才重分配；remove_at 缩容 −8 对称）＋[`SimpleTopState`]/[`layer_dequeue`] 出队全链（查首匹配→移除→'delete'→捕获帧 slot24 通知＋清零→旧计数==1 注销）＋[`layer_activate`]/[`layer_deactivate`]（层 4 汇总旗三语义）＋[`LAYER_ARM_STATIONS`]/[`LAYER_ARM_STATION_SITES`] 八站表＋[`SCHEDULER_INSTALLERS`] 十三元＋[`scheduler_key_for_id`]＋[`LAYER_CALLBACKS`] 八回调规范＋[`synth_char_event`]/[`synth_key_event`]/[`mouse_copy_event`]（**头域重建读法**：dest+0x10..+0x24＝源头 5 dword 平移、+0x24/+0x28＝源 +0x14/+0x18 ×(0.8f,0.6f)、+0x2c/+0x30＝源 +0x1c/+0x20——E4.8 显示载荷机械推导，非全块平拷）＋[`layer_traverse`]/[`capture_arm_step`]/[`drag_release_step`]＋[`tree_walk`] 捕获帧记帐精化（E4.9–E4.11：同帧零通知/命中≠旧双通知 slot24+slot23/未命中旧通知后清零）＋帧侧 [`frame_enter_layer`]/[`frame_leave_layer`]＋slot25/26 成对/关停体/K21 15 字节 thunk＋[`ATTACH_TOP_BODY_INSTR_E0333K`] 两读并存注记（EV9 52/EV10 34＝回扫边界判据差异，勘误候选归归属窗）。C-EV10-4＝`minimap/draw.rs`＝K19 翻面（模块注记/`basis_identity_init` 注记/[`BASIS_TRUE_SOURCE`]）＋[`BASIS_IDENTITY_PAIRS`] 六对存储半＋真源站 0x6f3a3228/32ba/32c5＋相机链门/链后两读/地面多边形＋捕获-恢复三站＋逐点状态块 pass1/pass2 补站＋设备链钉（单例 0x6fbc5420/虚表槽 19·20·21/ctx +0x13c/+0xfc/+0xbe0/四核/四 thunk）＋K20 [`BASIS_WRITE_ALL_IMAGE_SITES`] 20 站 12 宿主＋读 thunk 13/11 站表＋写/读 thunk 字节钉；产品 ACCUM_SITES/点管线零行为变化（S5.22 与既有站点全等）。C-EV10-5＝`frame_chain.rs`＝九点表（[`ANCHOR_NAMES`]/[`ANCHOR_INDEX_X`]=012012012/[`ANCHOR_INDEX_Y`]=000111222）＋三臂解析 [`anchor_point`]（中臂 0.5 系数 0x6f950d88/翻转符号掩码 0x6f95a590 归一/越界 None＝缺省槽 0x6fbba120 宿主显式输入域；x87 臂 80 位单舍入＝位型权威 emu E5.1 在档、产品 f32 逐站形沿留显式）＋CFramePointRelative 类族/ctor/四槽＋父挂接 [`PARENT_ATTACH_VA`] 填满＋布局链头 0x6fb6641c/计数 0x6fb66420/冲刷/逐帧体＋以名建帧＋CGameUI ctor 槽位四件＋锚表 19 站/父挂接 5 站计数＋[`RESOURCE_BAR_ANCHOR_SITE`]=0x6f34ac85 锚2↔锚2 (0,0) 立即布局＝**「顶中居中」假设证否**；产品宿主矩形显式输入域维持（消费接口不变）；「顶中」模型勘正三处＝模块注记/`resource_bar_default_rect` 注记/`DEFAULT_LOADER_NO_ANCHOR_NOTE` 文本。C-EV10-6＝`panel_ctrl.rs`＝[`EV10_STRING_FREE_NOTE`]＋表/跳表 dword 引用站 0x6f366435/0x6f36643c＋下函数序言站 0x6f366950＋宿主数据区引用 29（零 ≥4 可打印串＝机制名「选择子→查询臂映射表」维持）＋模块头 254B→255B extent 字样勘正；零行为。新套件 `tests/battle_hud_e0333k.rs` 11 测。
- **验证（隔离树定向实跑；全量未跑——多窗口令 2026-12-05）**：主目录 lib 被他窗 menu 在途件破译（`fdf/slot55/loading_band.rs` E0433 `ready_route`×2／`menuflow/runtime.rs` E0004 BandEvent 三变体）＝按多窗纪律不代修，走 `git archive HEAD`＋本窗五件叠加独立 target 隔离树（`.local/iso-hud-ev10-w/`，testdata Junction）；新套件 `battle_hud_e0333k` **11/11 EXIT=0**（三跑实录九自纠＝测试件解析/fixture 缺陷非产品：S1.10 载荷切分/E1.1 缺省粒度封顶读法/E2.1 激活一次事件三站/E4.1 dump 0x1C 前缀/E4.5 dump 取 :: 载荷/K21 dump 含 CC/E5 前缀函数化/S5.2 括号载荷三元组步进/E1.3 尾五键存储序/E2.5 末节点重放序）＋同域回归 **24 套件 295/0**＝e0333 28＋b 12＋b_pins 0＋c 16＋d 18＋e 15＋f 12＋g 21＋h 26＋k 11＋frame_driver_e0231＋framedef_e0065/e0073/e0079/e0103＋frametype_e0030＋frameui_e0216/slotquad_e0222/texture_e0223＋hudframes_cgameui_e0193/e0209/slot3_runtime_e0209＋battle_misc_ui_flow_e0328/bridge（首跑 e0333h `h6_loader_negative_conclusion` 1 红＝H6 注记「顶中＝沿留」旧断言被本窗 C-EV10-5 定谳翻面，旧向量按证更新后绿；余 23 套件首跑即 269/0；一轮 LNK1104 `--no-run` 收敛实录）＋`cargo check -p war3 --all-targets` EXIT=0（触及面零新告警）＋触及六件 `rustfmt --edition 2021 --check` 全过（frame_slot14.rs CRLF 检出形翻 LF 后按行尾守卫恢复 CRLF 复验）；evidence_index_format 对本窗 EVIDENCE blob 实跑 **5/5**。日志 `.local/hud-ev10-w-logs/`。
- **账目**：docs/evidence/e0333.md 消费注记十二（工作树直列追加纯 LF、开工即登认领、提交前复核无他窗增量）＋EVIDENCE.md E-0333 行增补列 token（BLOBFILE 自提交时 HEAD CRLF 守恒、单锚唯一预验）＋TRACKS.md TR-BATTLE 链头 R211 段（同）＋本节（BLOBFILE 自提交时 HEAD 纯 LF）＋任务记录；他窗在途件（menuflow/glue/fdf slot55 系盘面、evidence/parsers/e0325f*、menu/worldrender 台账）零触碰零卷入。
- **沿留（移交）**：层槽「提交」域界内细化（粒度非整除预留带/缩容抖动窗＝emu E1 未钉边显式注记）；FUN_6f0ba100 体条数两读并存（EV9 52/EV10 34）；[0x6fbba120] 运行期初值（镜像 0.0）；锚算式 x87 80 位单舍入臂位型（emu E5.1 权威、产品 f32 逐站形沿留）；鼠标拷贝 +0x34 尾段与 0x34B 全块位型（E4.8 emu 权威）；布防八调度 id（1/8/9/0xa/0xb/0xc/0xe/0x10）业务名/帧侧进出层 8 宿主业务语义/FUN_6f0b8980 摘子体级/cursor_info[8..10] 与内层四目标深体/FUN_6f3655d0 cls1 重试域深体（EV10 移交清单维持）。

## R212（2026-12-09 FHDRV-EV6 对局线纯取证窗：消费注记十三（FHDRV-W3，R204）沿留三簇定谳＝①挂接站 slot6 虚派发（wrapper 语义定谳＋499/77 全量站枚举＋模式族排除＋纯虚表面＝静态未定位升级带界）／②帧宿主 3 秒门域五槽逐站（wf 装配 +0x388=1 初态／⑥严格>3.0f 置旗／⑧5.0f 定步／⑱复位三连／+0x38c setter FUN_6f346440／+0x388 setter 族＝死码+事件臂 FUN_6f266d70）／③⑤⑫⑳㉒ 站 dt23c 站参定谳升级承载注记（⑳三臂新钉＋⑰参形补钉）；落码契约 C-EV6-1..3；零桥 Capstone 130/130 双跑同哈希；零 REA job、零新 E-ID、零 crates/、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **开工与号位**：开工 `HEAD=c4882237`（末节 R211）预认 **R212**（开工实读全库零认领；提交前重读台账末节核定）。目标二进制核对一致（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`）。REA 桥冷（判活＝驱动未运行/队列 7）已报用户，全程零桥零 job。任务记录 `.zcode/plans/battle-fhdrv-ev6-20261209.md`。
- **①挂接站（slot6 虚派发静态定位）**：wrapper FUN_6f09ca30 32B 全体＋**语义定谳**（arg≠0→become-root(this)；arg==0→现根==this 清根、否则无操作——EV5 §F 读法字节全证＋补半边）；setter FUN_6f09c9f0 51B 全序（唯一写站 0x6f09ca06＋slot28/29 通知对＋清 9e18；E8 callers 恰 1＝wrapper 站 0x6f09ca47）；引用面**纯虚表**（E8/E9/.text imm/他节 dword 全 0；.rdata 恰 157 站＝130 站槽位 6＋27 站 COL 回溯未达；wf vt 与渲染根 vt slot6 同值双钉）；全 .text `call [reg+0x18]` 恰 **499**／`jmp [reg+0x18]` 恰 **77** 站（mod01/02+SIB 全形 capstone 权威解码），接收者三分类＝[x+0x3bc] wf 装载配对 **0**／[0x6fbb9d88] 根读配对 **0**（EV5 §6e 负结论升级为全量枚举形）／[x+0x1b4] 模式族域 8 站（E-0335 Q1 五容器 7 锚站全数在类＝模式族 slot6「查询」排除）——**挂接站静态未定位（带界维持），负结论升级；两模型账面维持**。
- **②帧宿主 3 秒门域五槽**：初态面＝CGameUI ctor（+0x380/388/38c/390=0、**+0x384=0x6f95254c CAgentTimer vt 常量形**）／wf 装配体（五槽零初但**+0x388=1 装配即置旗**、+0x394=+inf）；帧头链（[+0x390] 累加写 0x6f3684d8／[+0x380] 累加写 0x6f36855f，随 dt23c 取出清零后同源累加）；**⑥置旗臂＝严格 >3.0f**（comiss [0x6f95fe7c]=`40400000`＋jbe 极性，0x6f3687cb..dc→[+0x388]=1）；**⑧定步臂**＝[+0x38c]≠0→FUN_6f770670(&A,&B,**5.0f**=`40a00000`)（0x6f368837）；**⑩消费臂**＝FUN_6f368e90（[+0x388] 臂门 0x6f368eeb／[+0x38c] 门 0x6f369044＋**清零站 0x6f369123**）；**⑱复位三连**＝[+0x388] 门→388/380/**384** 三清（0x6f368930/3a/44）；**+0x38c 置位方＝FUN_6f346440 384B**（软浮和链→comiss [0x6fbb8288] 阈→wf 置请求 0x6f3465b0；E8 callers 恰 6）；**+0x388 setter 族**＝FUN_6f3593f0 10B **死码**（全镜像零引用）＋FUN_6f359470 46B（创建→FUN_6f3938c0([CGameUI+0x3c0])→wf 置旗；caller 恰 1＝0x6f266dfa∈FUN_6f266d70＝CEvent vt 0x6f952160 事件体尾）；五槽 disp32 覆盖窗全扫描站点清单锁死（含拾取内层 +0x390 清零站 0x6f36ed71 新钉／FUN_6f34bd40 析构核 +0x380·384 读面／0x6f359220 组 back_prologue 粗归注记）；**deposit 侧对拍**＝FUN_6f3617d0 jbe 严格>3.0 字节级同构于产品 `IdleUi.period_accum_384`+`THREE_SEC_THRESHOLD`（零改动）。
- **③站参定谳（升级承载注记）**：暂存链 [ebp-0x78]=dt23c（0x6f3684c9）；⑤⑫⑯站参钉＋**FUN_6f184f00 29B 壳体全录**（vt+0xc 透传、栈 (dt,inner,flag) 重排）；**⑰三体参形补钉**；**⑳三臂新钉**（环臂/[+0x3ac]bit1 臂/[+0x58c] 臂→FUN_6f0caa90 栈参 (精灵,dt23c,inner,0)；EV4 §E 只录环臂）；㉒ FUN_6f369370(wf,(dt23c,&inner))＋FUN_6f0a2aa0/2ae0 栈参 (0,0,dt23c)；⑬⑭站参=[+0x238] 分野再钉；slot10 节流门 0.12f 复钉——「⑤⑫⑳㉒ 站参不建模」升级为**定谳承载注记**（消费臂可按透传形与三臂门序转录）。
- **验证（纯取证窗；全量未跑——多窗口令 2026-12-05）**：零桥探针 `probe_e0313l_fhdrv_ev6_static.py`（sha256 `0f720184…2d133`）→摘要 `e0313l-fhdrv-ev6-static.txt` **130/130** PASS、双跑同哈希 `31878a55…c67b2`（14,080 B）；零 REA job、零 crates/、零 War3.exe、零运行期探针、零视觉判读；evidence_index_format 对本窗 EVIDENCE blob 实跑 5/5（隔离树）见任务记录。
- **账目**：`docs/evidence/e0313.md` 增补节（FHDRV-EV6，认领块同窗登记）＋`docs/EVIDENCE.md` E-0313 行增补 token＋`docs/TRACKS.md` TR-BATTLE 链头 R212 段＋本节（四共享档 BLOBFILE 自提交时 HEAD 字节构造；台账工作树 M＝陈旧基〔缺 R207–R211〕零触碰）＋任务记录；他窗在途件（menuflow/glue/fdf slot55 系盘面、evidence/parsers/e0325f*、menu/audio/worldrender 台账）零触碰零卷入。
- **沿留（移交）**：挂接站运行期值（[0x6fbb9d88] 身份＝只读探针域归他机）；FUN_6f346440 的 [0x6fbb8288] 运行期阈与软浮六 callee 体级＋五 caller 容器；FUN_6f3938c0／FUN_6f266d70 上游衔接；FUN_6f369370 体级；⑰三 callee 体级；⑳新两臂实参域 [wf+0x588]/[wf+0x58c]/[wf+0x3ac] bit1 业务名；jmp 形 77 站逐站容器分类；lea 间接界外（EV3 §B 口径）。

## R213（2026-12-09 FHDECAL-W 对局线纯消费写码窗：消费 E-0313 增补（FXENV-EV3，R121）D 节＋F 节契约表 E13＝贴花复用表 [coll+0x14] 四链全量核对——①create LIFO 尾弹／②装填失败回推返 −1／③destroy 无条件压尾（双销别名怪癖）三链既有承载对合、④完结压下标遍历方向按 E-0300 在库证据翻面为逆序；新套件 battle_fx_env_e0313e 7/7＋同域 11 套件 146/0（隔离树 12 套件 151/0）；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **认领与号位**：任务书示基 `1530da20`、令「顺延取号、先落保号」；开工实读 HEAD=`3b2f62f9`（FHDRV-EV6 已落、取走 R212）＝台账末节 R212、R213 全库零认领 ⇒ 认领 **R213**；班中 HEAD 前移 `2ba847be`→`063c7af4`（audio／plat／menu-e0165／CHAT-HIST2 四窗先落，均他轨）→`356cb31a`（FHHOST-W 先落：该窗读到本窗在途认领〔任务记录自述 R213／注记十四〕后顺延实取 **R214**／消费注记**十五**＝「先落保号、后到让号」，其台账节与认领块明文登记）＝号位 R213 成立，**本节按号位插于 R212 与 R214 之间**；提交前重读 HEAD 台账末节核定。盘面对局台账＝陈旧基删除形零触碰，本节走 BLOBFILE 自提交时 HEAD 字节构造。目标二进制核对一致（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`）。任务书前提勘正：任务书写「e0313.md 为 FHDRV-EV6 在途 M 件」，开工实读已提交、盘面相对 HEAD 零他窗增量（CRLF 检出形）。任务记录 `.zcode/plans/battle-fhdecal-w-20261209.md`。
- **查库与开工定谳（零重复取证）**：主证＝e0313.md 增补（FXENV-EV3）D／F 节＋`e0313c-fxenv-ev3-static.txt` §1 五函数首指令字节门／§7 八钉（76/76，LF sha256 `283b08db…2d38`）；行为向量＝原班 `e0313-fx-env-emu.txt` D2（90/90，sha256 `1483ba5a…5aa1b`；探针 `section_d_ubr` 三检）；④ 方向权威＝E-0300 增补十五 §A.1「逆序 count-1..0」＋增补十六 C8（`e0300-splat-host-ev-static.txt` 67/67，sha256 `b1b8ca3e…1a86`）；在库 raw＝`out-20261117142610-job-w3f8.json`（`FUN_6f713ca0`／`FUN_6f713250` 伪码）＋`out-20261117091705-e0264-i-corpse-shadow-kv8g.json`（`FUN_6f76f020`）；渲染侧同引擎体既有消费＝`render/ubersplat_mgr.rs`（SPLAT-W5，逆序＋旧槽释放在位）。在档探针复跑＝EV3 static `--check` 76/76、EV3 emu `--check` 37/37、原班 emu 裸跑 90/90 同哈希。查库坑一则＝本机 `grep` 为 ugrep 包装函数，对 `docs/evidence/*.md` 多文件返回假阴性零命中，改 `command grep` 复核。
- **逐链定谳（产品 `fx_env/image_splat.rs` vs 证据）**：①`create_ubersplat`＝`ubersplat_free.pop()` 尾弹（0x6f713d37 `mov eax,[eax]`／0x6f713d7c 计数 −1）、空表新槽 `idx=[coll+8]++`、SLK 行缺失触表前返 −1（0x6f76d82d）＝对合；②装填失败槽号回推表尾（0x6f713e1d）＋`or eax,-1`＝对合；③`h==−1` 直返（0x6f76f020）／`cmp ebx,[esi+8]; jae` 无操作（0x6f73691a）／`FUN_6f736350` 释放后无条件压尾（0x6f73696d）＝对合；④压当前下标（0x6f742769）对合，**遍历方向不符＝修**：引擎 `mov ebx,[esi+8]`@0x6f7426db→`dec ebx`@0x6f7426ea→…→`test ebx,ebx; jne`@0x6f74276e 回环至 0x6f7426e7＝逆序，产品自 R120（EV2 E8）起为正向下标序（消费注记二「Vec 下标序遍历即等价」只对单条完结成立）。可观察差＝同帧多条完结的压尾序相反→其后 CreateUbersplat 句柄序相反。任务书「④已落面不改」前提＝其形与证据一致，核对不成立处按「证据档优先于任务书」修正并以此窗套件钉死。
- **落码**：`image_splat.rs` 仅 `advance_ubersplats` 一处行为改动（`for idx in (0..len).rev()`）；①②③ 行为零改动，补站注记（`ubersplat_free` 字段＝复用表存槽号非指针；create／destroy 文档注记带站址）；新套件 `tests/battle_fx_env_e0313e.rs` 七测（证据身份／§1＋§7 字节站机械解析／①②③④四链／native 入口链）；`tests/battle_fx_env_e0313b.rs` e8 宿主链注记按证翻面（断言不变）。
- **验证（全量未跑——多窗口令 2026-12-05）**：**正式读数＝隔离树**（`git -c core.autocrlf=false archive HEAD=063c7af4`＋本窗文件叠加、独立 CARGO_TARGET_DIR、testdata Junction、冷编 2m15s／96 单元、零 LNK1104）**12 套件 151/0 EXIT=0**＝battle_fx_env_e0313 8／b 8／c 6／d 12／e 7（新套件）＋world_entry_fxhost_e0231_e0313 27＋render_splat_gpu_e0300 5／render_splat_w_e0300 21／render_frame3d 13／battle_upres_e0264 24／native_coverage_audit_e0211 15／evidence_index_format 5；同树 `cargo check -p war3 --all-targets` EXIT=0（1m27s、零 error、触及面零新告警）。主目录共享 target 定向实跑（参考数，含他窗在途态）＝新套件 7/7＋同域 11 套件 146/0＋check EXIT=0。**变异自证**＝遍历改回正向时 `e13_c4_completion_pushes_index_reverse` 红（`[0,1,3,4]`≠`[0,4,3,1]`），恢复后绿；首跑编译红一自纠＝测试件漏 `use NativeBridge`，产品无涉；主目录一轮 LNK1104〔e0313e exe〕`--no-run` 收敛。触及三件 `rustfmt --edition 2021 --check` 全过（两 CRLF 检出件 CR 守恒）。lib 单测：ubersplat／fx_env 面无 in-file 测试（`image_splat.rs`／`fx_env/mod.rs` 零 `#[cfg(test)]`），未另跑 `--lib`。日志 `.local/fhdecal-w/`。
- **账目**：`docs/evidence/e0313.md` 认领块（插于 FHDRV-EV6 与 FHHOST-W 两条之间）＋消费注记十四（按号序插于其消费注记十五之前；BLOBFILE 自提交时 HEAD 纯 LF）＋`EVIDENCE.md` E-0313 行开发／增补两 token（HEAD 纯 CRLF 守恒）＋`TRACKS.md` TR-BATTLE 链头 R213 段（插于 FHHOST-W 段与 R212 段之间；其段首「⓪」标记落位的既有形态零触碰）＋本节（BLOBFILE 纯 LF，插于 R214 节之前）＋任务记录；对局台账末节索引行盘面停在 R125＝既有陈旧面，沿对局线先例不动、归文档账目窗；他窗在途件（glue/evtrt·maplist·teamsetup、menuflow/lan/**、evidence/{e0278,e0279,e0326,e0336}.md、menu／worldrender 台账）零触碰零卷入。
- **沿留（移交）**：U-E13-1 弹槽重装旧槽释放未成文（`0x6f7290bd→FUN_6f732ba0`；fx_env 侧未落，零桥两站可闭）；U-E13-2 装填失败出口记录态（不可经 native 观察）；U-E13-3 fx_env 推进核无同帧级联＋EV2 C「jmp 跳过 decay 判断」机理勘误候选（E-0300 增补十五 §A＋E3b 在库，补正走 EV2 C 勘误登记→消费窗）——详见 e0313.md 消费注记十四。

## R214（2026-12-09 FHHOST-W 对局线纯消费写码窗：消费 E-0313 增补（FHDRV-EV6，R212，`3b2f62f9`）契约 C-EV6-1..3 三件全量（消费注记十五）＝C1 帧宿主 3 秒门域四槽承载接线（新子模块 world_entry/frame_host_gate.rs：FrameHostGateState 四槽＋journal＋锚常量＋§2i 站点表；frame_walk.rs 帧头 [+0x390]→[+0x380] 双累加＋⑱ 复位三连〔含 deposit +0x384〕随根槽 11 派发走；drive.rs 臂闭包第三参＝⑥ 置旗〔严格>3.0f〕/⑧ 5.0f 定步臂〔贴花链+闪电体直调·池₁ 不入〕/⑩ 旗读门+请求消费清零；slot10 节流读者门谓词单源引 game_input::world_pickup_gate；deposit 侧 IdleUi 同形零改动）＋C2 站参承载注记升级（档面：dt23c 暂存链全站参值源·FUN_6f184f00 透传形·⑳ 三臂门序）＋C3 挂接站注记升级登记面（attach_site 锚子模块 12 钉＋499/77/157=130+27 枚举常量＋wrapper 语义定谳，不接线）；新套件 world_entry_frame_host_gate_e0313 13/13＋变异自证 6/6 杀伤＋fxhost 27/27（面二十前置随证闭合）＋同域 10 套件全绿；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **开工与号位史**：开工 `HEAD=3b2f62f9`（台账末节 R212＝FHDRV-EV6 本窗取证据面）预认 R213；班中 `a280b7b6`/`2ba847be`/`063c7af4` 三笔他窗先落（菜单 R156/平台轨/菜单 R157，均不触对局台账）；FHDECAL-W（贴花复用表消费窗）落盘在途且任务记录自述认领 **R213**＋消费注记十四＝本窗顺延实取 **R214**＋消费注记**十五**（先落保号/后到让号，提交前重读台账末节核定）。哈希核对 War3.exe `487622dfee…`／Game.dll `e04d1716…` 双匹配；基线 fxhost 27/27 改前实跑绿（`.local/fhhost-w/test_baseline_fxhost.log`）。
- **C-EV6-1 落码**（唯一行为面）：新子模块 `frame_host_gate.rs`＝`FrameHostGateState{wf_380_acc,wf_388_flag,wf_38c_req,wf_390_async_clock}`＋`assembled()` 装配初态（+0x388=1）＋帧内 journal＋`anchors`（VA/字节钉 52+4 条/位型常量/置位方两体锚）＋`SLOT_SITE_SCAN`（§2i 26 行）；接线＝frame_walk.rs 根槽 11 派发站内帧头双累加（`head_advance_clock_390`→`head_advance_acc_380`，施加体尾段落账前）＋⑱ `reset_triple_if_flagged`（臂体返回后、㉔ 前；含 `IdleUi.period_accum_384=0`＝0x6f368944）；drive.rs 臂闭包第三参＝⑥ `flag_arm`（槽读序后⑦前）＋⑧ `fixed_step_arm`（门读+计数，推进体＝`image_splat.advance_ubersplats(5.0f)`+`lightning.advance(5.0f)` 直调——advance_frame 单一源不动，池₁ TextTag=⑭ 独立站不入）＋⑩ `batch_sync_arms`（run_batch 前）；`slot10_throttle_open`＝引 `game_input::worldframe::world_pickup_gate` 单源；deposit 侧 `tick_consumers::IdleUi` 零改动（核形锁定由新套件面十一直调既有公开面对拍）。
- **C-EV6-2/C-EV6-3**：traversal_p1 档面站参承载注记升级＋drive.rs 臂体站序注记（⑳ 三臂门序/⑰ 参形）；frame_walk.rs `attach_site` 锚子模块（wrapper/setter/唯一写站/499+77/157=130+27/模式族 8/双 vt slot6＋12 字节钉）＋模块头 ④ 升级全量站枚举形带界＋wrapper 语义定谳；`FrameWalkState` 档面同步；零臂域变化。
- **验收**：新套件 `world_entry_frame_host_gate_e0313` **13/13**（面一机械锚＝e0313l 摘要 sha 钉＋三组字节钉全集↔锚常量＋§2i 26 行全等＋机器解码↔位钉＋非钉行逐字；面二~十一纯核/链级向量〔极性十二位型/置位链十向量/同形对拍/链级 e2e 装配旗首帧→稳态过阈→第二周期〕；面十二~十三链级；期望值＝摘要字节站机械解析＋IEEE 整数域判别，绝不取实现输出）；**变异自证 6/6**（⑥ 极性/⑱ 清 384/装配旗/置位链极性/⑩ 清请求/390 累加，六突变全红+原字节 sha 复原）；fxhost **27/27**（面二十前置 `wf_388_flag=0` 显式清旗＝装配旗首帧 ⑱ 清 deposit 累加器的随证闭合）；同域回归 10 套件全绿 EXIT=0（world_entry 10/script 8/frame_driver 9/entry_cmdqueue 5/input_fhdrv 4/tick_runtime 33/game_client_entry 8/fx_env b 8/c 6/d 12）；`cargo check -p war3 --all-targets` EXIT=0；触及件 rustfmt 幂等（CRLF 件走 LF 副本 --check；fxhost 套件格式化后恢复 CRLF 检出形）；`evidence_index_format` 5/5（工作树实跑）；日志 `.local/fhhost-w/`。全量未跑（多窗口令 2026-12-05）。
- **账目**：`docs/evidence/e0313.md` 认领块尾追加＋消费注记十五节（blob 自提交时 HEAD 字节构造；该档工作树 M＝FHDECAL-W 在途增量零触碰零卷入）＋`docs/EVIDENCE.md` E-0313 行开发 token＋`docs/TRACKS.md` TR-BATTLE 链头 R214 段＋本节（三共享档 BLOBFILE；EVIDENCE/TRACKS 纯 CRLF blob CR 守恒＋单锚唯一预验；e0313/台账纯 LF blob）＋任务记录 `.zcode/plans/battle-fhhost-w-20261209.md`（工作树直列）；他窗在途件（fhdecal 系 image_splat.rs/battle_fx_env_e0313{b,e}.rs、menuflow/glue 系、menu/audio/worldrender 台账、e0264/e0278/e0279/e0326/e0336.md）零触碰零卷入。
- **沿留（移交）**：沿 FHDRV-EV6 §E 五项＋消费期新登六项（详见消费注记十五）；产品未建模面登记＝⑤⑫⑯⑰⑳㉒ 消费臂（渲染提交/带体域）、slot10 wf 类分派（输入拾取域）、[+0x330] 调用门、⑧ FUN_6f76ef80(&X,8) 与 (&A,&B) 消费体、主支门 [wf+0x108] 写方（门开投影沿 EV5 §C 先例）。
## R215（2026-12-10 FHRES-EV 对局线纯取证窗：E-0313 残沿留四件清账＝①生成核病态输入引擎侧对照／②FUN_6f87a9d0 回调对象归属／③BSS 专用 RNG 六槽语义归属／④E10 差报接收链下游；开窗 HEAD=`4bd69c59`，R215 认领零冲突）

- **范围与查库**：消费注记三（R121）移交四件一次铺满；查库命中即引（零重复取证）＝E-0306/E-0332（0x6fbe4044 'SpRi' 选序）、E-0324/E-0280（0x6fbe610c 音频）、E-0221（FUN_6f154d30=GetTickCount IAT thunk）、E-0253/E-0322（RNG 核/钉值）、E-0295/E-0254/E-0333k（条带体在档面）、E-0240/E-0314（差报链形状）、e0328 摘要（rng_init 34 站）；EV2 D/EV3 A/B/E 正常路径在档面不重复。
- **探针**：`evidence/parsers/probe_e0313m_fhres_ev_static.py`（sha256 `3c4b4890…67b6`）→`evidence/summaries/e0313m-fhres-ev-static.txt`（**102/102**，26,837 B，双跑同哈希 `ff48de48…9480`）；`evidence/parsers/probe_e0313m_fhres_ev_emu.py`（sha256 `950694c1…c596`）→`evidence/summaries/e0313m-fhres-ev-emu.txt`（**42/42**，4,912 B，双跑同哈希 `60835e0c…7d44`）；执行台口径＝截断助手异常报告站 0x6f7714b6 按 EV3 先例 skip(7)＋Storm realloc/alloc 日志包装＋请求 >0x7F000000 记 refused 返 NULL＋零页映射注记（NULL 写向量两态分记）。桥冷（驱动未运行、队列 12）已报用户，全程零桥未预热。
- **①定谳**：生成核除法零守卫（0x6f87a480 `divss` ASL→+2.0f→截断助手；守卫站普查 0）；截断助手 inf/NaN 支返 EAX=0（0x6f771475）⇒ n=1；resize FUN_6f0d3620 语义（有符号等值门／零释放三清／grow 助手 12n 回绕请求／无符号填充门）；n 类别矩阵＝A 类 n==1（ASL=0／非有限 len／负比）→pts[0] 被 B 覆写＋无界中段环（出口 i==n−1=0 不可达；emu 281 步 RNG≥93 整轮截停仍在环＋配额外 canary 变字）＝越界写推进域；B 类 n≤0→零释放 [NULL] 首存＋pts[n−1] 野写 0xfffffff4 崩（V4）／12n 回绕 0xffffffe8 巨请求双拒绝后填充环零写崩（V5）；C 类 n≥2 正常在档（V0 基线复钉）。病态入口面＝生成核 caller 恰两站（每帧重生成 0x6f87b40c＋缓冲二次生成 0x6f87b5a6），创建体不直调→首帧即入崩溃域；每帧 UV/blend cap∈{0,1} 路径静态不可达＝负结论带界。产品对账＝`lightning.rs` None 为显式口径非引擎复刻（引擎三类病态全走崩溃域无 None 等价物；产品行为零改动）。
- **②定谳**：FUN_6f87a9d0 体范围 [0x6f87a9d0,0x6f87b0f9)＝**闪电记录条带渲染提交体**——回调分派 [rec+0x84]/[rec+0x88]→端点写回→[rec+0x48]=1 脏位回置（EV3 普查剔除站 0x6f87aa42 勘正归类）→[0x6fbf16e8] 门（.text 7 站全在体内＝条带体独占）→恒等基 A/B 装卸（0x6f87abb7/b0d9 槽21 wrapper＋abc1/b0e3 基A thunk＋0x6f87b0ef `call FUN_6f0e3950`（edx=0x6fbf177c）第三恒等站）；E8 恰一站 0x6f87b120∈**FUN_6f87b100 条带绘制壳**（[mgr+4] 逆序＋[mgr+0x28] 旗表＋[mgr+8] 逐条，与每帧壳 FUN_6f87b640 同族）；回调装配体 FUN_6f87b200（索引式 [tbl+arg×4]→[rec+0x84/0x88]）←0x6f76f5af∈FUN_6f76f5a0（柄壳族）／FUN_6f87b230（记录级拷 {callback,ctx} 对）0 直呼。
- **③定谳**：六槽归属表（逐槽 .text imm32 全扫＋非 .text 全 0＋宿主 padding+序言定界＋一跳上游）＝0x6fbf16a0 闪电（恰 4 站复核）；0x6fbe4044 'SpRi'＝媒体·动画选序（FUN_6f1a2f40←0x6f18 声音媒体带，E-0306/E-0332 对合）；0x6fbe610c＝音频域（pitch 0x6f324be8/FUN_6f3324d0/FUN_6f332830/FUN_6f33b540 7 站含预载/UI/地图页带/CUnit 域表驱动站；再播种宿主 FUN_6f339df0←glue 带 0x6f0281ac，站窗转录 GetTickCount→rng_init @0x6f339e8e）；0x6fbe3f74＝随机数支撑库内部流（FUN_6f1985f0/6f198cf0/6f1993d0 族）；0x6fbe3f94＝实例渲染·特效带变差流（←0x6f745840 带站）；0x6fbe6dc4＝帧带流（←FUN_6f34f3a0 EV2 在档面）。产品 `segment_rng` 独立性注释域词对上。
- **④定谳**：FUN_6f10e820 体 160B＝域旗 bit0 门（[域+0x4f]）→**44B 载荷 {常量 0x5e70726f/0x6072656c/0x60726c64, 域指针, 旧 bits, 新 bits, 0,0,0, −1,−1}**→三参门（定向 `[[edx]+0x20]` vs 域链 FUN_6f10d800）；监听链 [域+0x64] 逐节点 {+4 next,+8 obj}→vt+0x20；姊妹体 0x6f10d830（+0x30 内包装）／0x6f10d860（[域+0x54] 链）＝0 直呼；emu L1–L4（44B 逐位钉＋旗门零派发＋定向独走＋内包装通道）；发布方普查＝FUN_6f10e2c0/FUN_6f10e4b0 恰两站＋旁路三宿主（FUN_6f10d590/0x6f10e750/0x6f11dea0）；E-0240「36B」量纲差＝勘误候选登记归其归属窗。
- **账目**：`docs/evidence/e0313.md` 认领块尾追加＋增补（FHRES-EV）节（blob 自提交时 HEAD 字节构造）＋`docs/EVIDENCE.md` E-0313 行开发 token＋`docs/TRACKS.md` TR-BATTLE 链头 215 段＋本节（共享档 BLOBFILE；EVIDENCE/TRACKS CRLF CR 守恒＋单锚唯一预验；e0313/台账 LF blob）＋任务记录 `.zcode/plans/battle-fhres-ev-20261210.md`（工作树直列）＋探针/摘要四件（parsers/summaries git 管理）。
- **沿留（移交）**：条带绘制壳 FUN_6f87b100 驱动宿主（表/虚候选）；条带体绘制序列 callee 消费（世界渲染窗）；RNG 支撑库/特效带/帧带三处业务名一步；0x6f6737f2 与 FUN_6f87b230 表/虚候选；旁路发布三宿主业务归；真机崩溃表现归真机/harness 域（执行台崩溃域＝带界模型）。
- **验证**：全量未跑（多窗口令 2026-12-05；本窗零 crates/ 触及面）；`evidence_index_format` 5/5（blob 叠加工作树实跑，见任务记录）；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读/OCR；他窗在途件（audio-ev4 系 e0279/parsers、worldrender hpbar+pre2dt 系、e0264 台账、render/particle2 等）零触碰零卷入。
## R216（2026-12-10 FHRES-W 对局线纯消费注记窗：消费 E-0313 增补（FHRES-EV，R215，`9523c11e`）F 节契约表四件＝E9c 病态输入口径／E12b 六 RNG 槽归属／E13b 条带提交体登记／E10b 44B 差报载荷＋监听链登记；开窗 HEAD=`fde613f8`，R216 认领零冲突；纯注释零行为改动、零 REA job、零新 E-ID、零 War3.exe）

- **开工与号位**：实读 HEAD=`fde613f8`（＝派发参考 HEAD；台账末节 R215、取证提交 `9523c11e` 已在库），`git log` 无同契约消费提交、全库零 R216 认领 ⇒ 认领 **R216**；工作树他窗在途（载图窗 `game_session.rs`/`loadingpump.rs`/`loadchain.rs` 系＋菜单窗 `menuflow` 系＋`glue/mod.rs`）零触碰零卷入；目标哈希核符（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…d0c3a`），本机零启动零 attach。
- **查库与消费（零重复取证）**：主证＝`docs/evidence/e0313.md` 增补（FHRES-EV）§A–§F＋`evidence/summaries/e0313m-fhres-ev-static.txt`（102/102）／`…-emu.txt`（42/42）；命中即引 E-0306/E-0332（'SpRi' 选序）、E-0324/E-0280/E-0221（音频 0x6fbe610c）、E-0295/E-0254/E-0333k（条带体恒等站）、E-0240（差报量纲勘误候选）；证据缺口未现场取证。
- **E9c（唯一产品文件触及面＝注释）**：`lightning.rs` 四处成文＝模块头 E9c 条＋`geometry_core` 病态段＋`advance_record` 病态段＋两处行内注记。引擎侧按 V0–V5 分三类：**A 类 n==1**（V1 ASL=0／V2 NaN／V3 +inf）＝`pts[0]` 被 B 覆写＋中段环出口 `cmp i,(n−1)=0` 永不成立＝无界环越界写推进；**B 类 n≤0**（V4 trunc=−1／V5 trunc=−3）＝零释放 `[NULL]` 首存＋野写 0xfffffff4 崩 @0x6f87a500／12n 回绕双拒后填充环零写崩 @0x6f0d36ce＝崩溃域；**C 类 n≥2**＝正常（V0 基线）。产品保护面明示＝`n<2` 返 `None` 为**显式口径非引擎复刻**（引擎无 None 等价物）；点数公式/RNG 步进/`n<2` 分支零改动（diff 非注释行零变更）。
- **E12b（注释引用面）**：`segment_rng` 字段注释＋模块头六槽归属＝`0x6fbf16a0` 闪电专用（4 站）／`0x6fbe4044` 'SpRi' 媒体·动画选序（2 站）／`0x6fbe610c` 音频域（7 站＋GetTickCount 再播种 0x6f339e8e）／`0x6fbe3f74` 支撑库内部流（7 站）／`0x6fbe3f94` 实例渲染·特效带变差流（2 站）／`0x6fbe6dc4` 帧带流（2 站）；原「精灵选序」句确指 0x6fbe4044 槽；`Some(from_state(0,0))` 默认与两覆盖口零改动。
- **E13b／E10b（档面登记，产品不建模）**：条带渲染提交体 `FUN_6f87a9d0`（回调分派 [rec+0x84]/[rec+0x88]→端点写回→`[rec+0x48]=1` 脏位回置→[0x6fbf16e8] 门→恒等基 A/B 装卸含 0x6f87b0ef 第三恒等站）＋管理器壳 `FUN_6f87b100`＋装配体 `FUN_6f87b200`(caller 0x6f76f5af)/`FUN_6f87b230`；44B 载荷 11 dword＋域旗 bit0 门＋三参门＋`[域+0x64]` 监听链＋姊妹体 0x6f10d830/d860＋发布方两站。产品边界：`advance` 壳仍为每帧体 `FUN_6f87b640`（E9b），条带提交侧不建模；无差报消费链＝缺席口径维持。
- **消费期登记（勘误候选）**：static §4.1 括注「共 11 dword = 40 B」与 44B 不符（40 B＝写域跨度记法），以 §D 与 emu `l1.payload` 44 B 逐位钉为准；摘要为哈希锚定件，只登记不改字节。
- **验证**（定向实跑，日志 `.local/fhres-w/`）：`battle_fx_env_e0313` 8/8＋`battle_fx_env_e0313b` 8/8＋`battle_fx_env_e0313c` 6/6＋`world_entry_frame_host_gate_e0313` 13/13＋`world_entry_fxhost_e0231_e0313` 27/27（EXIT=0）；`cargo check -p war3 --lib` EXIT=0（lib 29 warning 为在库既有、本窗纯注释零新增）；`evidence_index_format` 6/6（EVIDENCE blob 叠加工作树实跑，跑后工作树 sha 复原一致）；`lightning.rs` rustfmt 幂等（CRLF 件走 LF 副本 --check）；**全量未跑（多窗口令 2026-12-05）**。执行面限制如实登记：本机**工作区路径下二进制执行被策略拒绝**（`ERROR_ACCESS_DENIED`，exit 5；workspace 内 `.local` 同拒，系统临时目录可执行）⇒ 五套件与索引套件走「`--no-run` 后复制到临时目录执行」通道，非测试逻辑失败；主目录 `cargo test -p war3 --lib` 另被他窗在途件 `glue/textarea/scrollbar.rs` E0433（test-only）阻断，按多窗纪律不代修。
- **账目**：`docs/evidence/e0313.md` 认领块尾追加＋消费注记十六（插于增补 FHRES-EV §F 之后、索引行迁移节之前）＋迁移节续迁一条（`FHHOST-W C-EV6-1..3 三件消费·注记十五（12-09）`，索引开发列 100→95 字合规）＋`docs/EVIDENCE.md` E-0313 行开发 token（index-row 单行替换，基提交 `fde613f8` 绑定，CR 守恒 395）＋`docs/TRACKS.md` TR-BATTLE 链头 216 段（CR 守恒 260）＋本节（三共享档 BLOBFILE；e0313/台账 LF）＋任务记录 `.zcode/plans/battle-fhres-w-20261210.md`。
- **沿留（移交）**：条带体绘制 callee 消费（世界渲染窗）／`FUN_6f87b100` 驱动宿主（表/虚候选）／旁路发布三宿主业务归／RNG 支撑库·特效带·帧带三处业务名（E12b 不越证命名）／病态输入真机崩溃表现（真机·harness 域）／E-0240 36B↔44B 勘误归其归属窗。

## R217（2026-12-10 FHSTRIP-EV 对局线纯取证窗：E-0313 沿留清账（FHRES-W R216 移交面）＝①FUN_6f87b100 驱动宿主静态定谳〔E8-only 普查盲区勘正：E9 尾跳链全闭〕／②条带体绘制 callee 静态面转录〔谱勘正+3＋GL 负结论带界；世界渲染窗消费边界只登记〕／③E-0240 36B↔44B 勘误归属裁决与登记（归 E-0240 档面，不改字节）；认领时点基=会话起始快照 HEAD `a13cd89b`〔未当窗实跑 git log，记法由补记勘正〕，实落提交父基=`0c7b8b20`〔窗内他窗落 937108e2/9325e06e/d19d0622/a481eac1/69e42b4d/0c7b8b20 六笔，CAS 无冲突；共享档 diff 两基下均恰只含本窗增量〕）

- **开工与号位**：实读 HEAD=`a13cd89b`（台账末节 R216 已落 `20d1a27d`），全库零 R217 认领 ⇒ 认领 **R217**；目标哈希核符（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…d0c3a`）；工作树他窗在途（`menu_resolution_*` 两未跟踪测试件）零触碰零卷入；本机零启动零 attach。
- **查库与取证（零重复取证；零 REA job、零 emu、零运行期探针）**：新增主证＝零桥 Capstone 探针 `evidence/parsers/probe_e0313n_fhstrip_ev_static.py`（sha256 `eb2668fb…f1be`）→摘要 `evidence/summaries/e0313n-fhstrip-ev-static.txt`（**71/71**，15,272 B，双跑同哈希 `8b13b2c8…7a4d`）；命中即引 EV6 行 509/568/569＋EV3 A/FXENV-EV2＋E-0295/E-0254＋e0313m §2.7＋E-0011＋E-0240。**勘正两则**：①R215「FUN_6f87b100 E8 caller＝0」＝E8-only 普查盲区（E9 尾跳站 0x6f766817 在档未见）；②e0313m §2.7 条带体 callee 谱 15 unique→18 unique（尾段 0x6f0e3520/0x6f0e3670/0x6f0e36c0 缺登）。
- **①定谳（驱动链全闭）**：UI 控件走查体 FUN_6f099210 自派发 wf vt 槽 12（EV6 在档 re-pin 0x6f099449/44d）＝CGameUI 覆写环境臂 FUN_6f3681c0（绝对引用恰 1＝0x6f98dd00；体界 [0x6f3681c0,0x6f3683f0)；prologue 日夜模型守卫 FUN_6f185450→FUN_6f1331d0 三站；21 op 序列 op0x14 恰一站 0x6f368368）→外层开关 FUN_6f363020（21 case＝15 直转发＋6 特形体）case20→内层开关 FUN_6f76f060（17 case）case15→薄包装 FUN_6f766810（call getter FUN_6f766760 惰建〔FUN_6f770f50→[0x6fbee150+0x34]]→E9 尾跳）→FUN_6f87b100→FUN_6f87a9d0；六锚全镜像绝对引用全 0＝条带通零 vtable/函数表成员；表/虚候选收束＝条带通道骑 wf vt 槽 12 下行；每帧支（0x6f770705→FUN_6f766820→b640）对合在档；外层尾域表外体 0x6f363289/0x6f36329b 可达性沿留。
- **②登记（世界渲染窗消费锚；不越权定谳）**：条带体有序直接 call 25 站＋去重谱 18 unique＋一跳分类（0x6f0e3xxx 状态带／0x6f1aa530·0x6f1ab2d0 SSE 顶点数学叶体／0x6f771f7a＝MSVCR120!_libm_sse2_sqrt_precise 唯一导入触点）；绘制带 ≤3 跳 GL IAT 零命中＝条带体直呼闭包内无 GL 提交面（负结论带界）＝GL/顶点数组词汇归设备带（E-0254 FUN_6f0f0f30 面）＝世界渲染窗沿留。
- **③勘误（归属裁决＝E-0240 归属窗收口，本窗执行登记）**：E-0240「36B 差报分发」＝转录层伪影（K 班 raw 无字节数声明；其自身 11 字段枚举＝44B；R215 emu L1 44B 逐位钉）→勘误登记落 `docs/evidence/e0240.md` 勘误登记节（纯追加不改原文字节）；e0313m §4.1「共 11 dword = 40 B」算术滑差同窗收口（摘要字节不动）；「36B＝消费侧读取域」假设关闭，监听者实现体读取域沿留维持；消费面 44B 口径维持。
- **账目**：`docs/evidence/e0313.md` 认领块尾追加＋增补（FHSTRIP-EV）§A–§E（插于消费注记十六之后、索引行迁移节之前；LF）＋`docs/evidence/e0240.md` 勘误登记节（LF 纯追加）＋探针/摘要两件（parsers/summaries git 管理）＋本节＋任务记录 `.zcode/plans/battle-fhstrip-ev-20261210.md`。共享索引 EVIDENCE.md/TRACKS.md 不在本窗文件域＝E-0313/E-0240 增补 token 归收班/归属窗（dev-damage-native-e0240 白名单先例）；evidence_index_format 未触发（索引零触碰）。
- **沿留（移交）**：外层表外体可达性／双层开关 case 业务名（内 17＋外 21＋特形体族＋getter 单例 [0x6fbee158]）／环境臂 20 op 业务面／条带状态核下游与 GL 汇合点（世界渲染窗）／监听者实现体读取域（E-0240 未决①域）。

## R218（2026-12-10 BATTLE-CONTRACT-W 对局线消费裁决窗：任务书四批候选契约对账定谳＝全部已被消费〔K-1→R75 UNIT-QB-K1-W／I7–I9·I13–I19→R77 HERO-ITEM-W／S7–S9·S10–S13·S14–S16→R78 SPELL-CLOSURE-W／H7·H8–H12→R77／PO1→R75 PROD-ATK-GATH-W〕；沿 R202 先例降级「对账定谳＋审计复核＋注释时效回写」零行为改动窗＝e0310/e0309/e0308/e0247 四档各追加对账裁决节＋消费面符号实态审计＋14 定向套件实跑 284/284 全绿；零 REA job、零新 E-ID、零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **开工与号位**：开工时 HEAD=`0588e3bf`（台账末节 R217 在库），窗内他窗先落 `fb8a7586`（FHSTRIP-EV R217 记录面勘正）；落号前重核台账尾仍 R217 ⇒ 认领 **R218**；目标哈希核符（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…d0c3a`）；`window_stage.py sentinel --fix`＝clean；工作树他窗在途（MENU-SCROLLBTN-W＝glue/textarea 系＋menuflow/lan/chat_area＋menu_chat_scrollbar_*；render/frameui editbox/text 系）零触碰零卷入。
- **对账清单（任务书四批逐契约＝全数「已消费→跳过」，零落码）**：①R65 B10-EV＝K-1（e0247 消费注记四＝R75 UNIT-QB-K1-W 全清单落码）＋S7–S9（e0310 认领块 R78）＋I7–I9（e0309 消费注记二 R77）＋H7（e0308 消费注记二 R77）；②R70 S3-EV＝S10–S13（R78 合流件）；③R73 HIT-EV＝I13–I17（R77；I18＝U-I18 非契约）＋H8–H12（R77）；④R75＝PO1（e0256 消费注记四＝R75 PROD-ATK-GATH-W 同日全量消费）＋S14/S15〔含 S16〕（R78）——**无一「就绪未消费」**，按任务书「已消费的跳过」处置；写码窗沿台账 R202 同型先例（E-0311-W：目标已全量消费→审计复核＋注释时效回写零行为变更）降级消费裁决窗。
- **审计复核（当前 HEAD 符号实态，逐批 grep 命中）**：K-1＝`entity_store/battle.rs`（entity_store 目录化后落位）`DEATH_GATE_LIFE=0x3ECC_CCCD`／`DEATH_GATE_EPS=0x3BA3_D70A`／`DEATH_GATE_BAND_UPPER=0x3ECF_5C29`／`death_band_fire`／四参 `death_gate_e0247`＋`trigger_events.rs` 同值双落码＋`receive_damage.rs` 委托门与 `armed=old>DEATH_GATE_BAND_UPPER` 前提；S 系＝`spell/{command_bar,issue_core,order_variants,chase,channel,effect,order_getters,skill,shield}.rs` 九模块（两核/订单旗标链/六键门取值器/多盾扫描）；I 系＝`item/{random,shop,slk}.rs`（`rand_threshold`/`sale_range_gate`/`service_mask`/`pick_buyer`/`get_buyer`/`base_init`/`count_47c`）；H 系＝`hero/{proper_name,exp,profile,revive,regen}.rs`；PO1＝`production_queue/complete_station.rs` OnEvent 链式减法分派。
- **定向套件实测（14 套件 284/284 全绿；本机 target 拒执行走 `.local/run_test_temp.sh` 通道，退出码全 0）**：K-1 回归＝death_source_e0263 6/6＋battle_state_e0211_e0231 11/11＋jass_tick_exec_e0211_e0231 40/40＋receive_damage_e0240 19/19；消费套件＝battle_spell_closure_e0310 10/10＋battle_spell_e0310 8/8＋battle_item_e0309 40/40＋battle_hero_e0308 14/14＋battle_prod_attack_gather_r75 4/4；同域＝battle_boolexpr_e0211 93/93＋battle_input_e0335 16/16＋battle_input_e0335b 9/9＋battle_input_e0335c 10/10＋battle_doodad_audio_e0324 4/4；构建＝`cargo test -p war3 --features render,fontraster` 14 测试件 `--no-run` EXIT=0。
- **账目**：`docs/evidence/{e0310,e0309,e0308,e0247}.md` 各追加「对账裁决（R218）」节（纯追加 5 行/档＝节头＋空行＋3 行正文；行尾按各档原形态：e0310/e0247 纯 CRLF、e0309/e0308 纯 LF；e0247 档另记 entity_store 目录化行号失准注记）＋本节＋任务记录 `.zcode/plans/battle-contract-w-20261210.md`。EVIDENCE.md/TRACKS.md/docs/tracks/tr-battle.md 不在本窗文件域（零开发列变化＝零落码；索引 token 归收班窗）；evidence_index_format 未触发（共享索引零触碰）。
- **沿留（移交）**：任务书候选面无落码沿留；四批取证未决维持（U-S7..U-S13／U-I15..I19／U-H2·H4·H5·H7／E-0247 ⑦⑧⑨／U-PO1..PO3）；E-0333 HUD 屏上发射 C1–C6（R107 增补）不属本窗候选清单＝未对账未认领，留后续对局窗。全量未跑（多窗口令 2026-12-05）。

## R219（2026-12-10 WSIM-EV 对局线纯取证窗·开窗认领：E-0231 未决①残面＝世界模拟本体订阅面——①订阅原语 FUN_6f0437e0 callers 全表＋通道分类（JASS TimerStart/ResumeTimer vs 引擎内建订阅者）／②族2/3 派发槽 vt+0x48 实现类全镜像普查（RTTI+purecall 门）／③族4 FUN_6f0fa7b0 业务一跳（tag 双值分派 callee＋节点 extra）／④族1 载体 [0x6fbb82fc] 写站＋目标身份×FUN_6f103d60 五队列构造对合；零桥 capstone 静态通道、零 REA job（如需重伪码再评估热桥）、零 crates/ 行为码、零 War3.exe、零运行期探针）

- **开工与号位**：实读 HEAD=`1f70609b`（台账末节 R218）；目标哈希核符（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…d0c3a`）；全库 grep 零 R219 认领、E-0231 班次零 WSIM 占用 ⇒ 认领 **R219**＋增补标号 **WSIM-EV**（E-0231 档内增补班序新号）；sentinel clean；工作树他窗在途（SPLAT-W5b 后续＝render/frameui 系＋worldrender 台账；MENU 系＝glue/textarea）零触碰零卷入。
- **查库先行（命中即引）**：E-0231 班十六..二十五摘要＋E-0250 增补五/六（CSiRequest<CPrBehavior,J>/派发对/vt+0x48 协议/重插臂/驱动归属/CBhPoProjectile 全链）＋E-0253（Ipse 会话创建链）＋E-0327（ResumeTimer 重订通道）＋E-0267（PrMaps 注册侧沿留）＋E-0211 勘误段（[0x6fbc5fb0]+0x10 借出通路）；本窗只攻上列四未档件。任务书=`.zcode/plans/battle-wsimsub-ev-20261210.md`。
- **定谳（四件全闭；详 `docs/evidence/e0231.md` 增补（WSIM-EV）§WS1–WS5）**：①订阅面 23 站全表＋宿主域四分类（JASS/触发器 timer 通道〔在库互证〕＋商店域 0xd01c1×6 站〔E-0309 互证〕＋buff 域 0xd01c1/0xd01c4/0xd01e2×5 站〔E-0327 D4.3 同体互证〕＋AI 域 0xd01bf〔E-0330 G2 逐字节互证〕）＋结构性定谳＝订阅容器全部是宿主内嵌 CAgentTimer 族对象（JASS timer 容器=`CAgentTimerExtended`@0x6f952aa0 槽2=0x6f0430d0 落 `[0x6fbb82bc]+0x44`≈族1 域）；②vt+0x48 实现者恰两类＝`CBhPoBehavior`（0x6f102770 新锚）＋`CBhPoProjectile`（0x6f120440 E-0250 互证），基表 +0x44=purecall，单位侧无 +0x48＝不占 Behavior 队列；③**族4=`Ipse/PrMaps Optimizer/Queue`**（五构造站 ECX 偏移 {+0x14,+0x68,+0xbc,+0x110,+0x164}＋push 名串直读；班十九「族1=Relation／族4=Behavior (l)」名序↔偏移序错位＝勘误候选坐实；班二十原语模板归属本身正确）＋族↔走查↔fire 全链对合（门体逐条重钉＋AsyncIdle 泵 {0x68,0x110}＝E-0250 C7 同）；族4 业务一跳＝FUN_6f0fa7b0 86 条全转录＝**按平铺 id 实体句柄链 LRU/代数巡检**（代数对 +0x38/+0x3c、LRU 三槽 +0xac/+0xb0/+0xb4、退役面=实体 vt 槽+0x10 虚调；E-0267 注册侧互链）；④族1 载体＝外部指针槽 0x6fbb82fc（disp32 全镜像恰 4 站皆取址读：init 带 1＋弹道带 3；**写站=寄存器形＝沿留**）。
- **账目**：`docs/evidence/e0231.md` 认领块＋增补（WSIM-EV）§WS1–WS5＋索引行迁移两 token（TIMER-EV2/TIMER-W3——增补列整格超 160 按瘦身纪律迁档）＋`docs/EVIDENCE.md` E-0231 行增补 token「WSIM-EV＝订阅面四定谳＋族4=PrMaps 勘误候选（12-10）」（索引增补列整格校验 ALL PASS 336 行，复验脚本 `.local/e0338-acc/check_index_format.py`）＋`docs/tracks/tr-battle.md` 前沿行按本节重写（原 R125 行换新）＋探针/摘要两件（parsers/summaries git 管理）＋本节＋任务书回填。共享档工作树基=HEAD（无他窗增量卷入；直改非 BLOBFILE）。
- **沿留（移交）**：①族1 载体对象身份与写方（寄存器形写站全谱——disp32 扫描不可达面）；②CAgentTimer plain 族容器槽2 订阅体逐类（ability/buff 节点 callback 载体与落族）；③CBhPoBehavior slot18 体 0x6f102770 与其 comp 创建链；④`?$CSiDispatch@VCAgentTimer@@K@@` vtable 0x6f952360 完整槽表；⑤族4 巡检×E-0267 rect→空间写接缝；⑥0x6fbb82fc 寄存器形全谱。零 crates/ 触碰＝零开发列变化（EVIDENCE 开发列未动）；全量未跑（多窗口令 2026-12-05）。

## R220（2026-12-10 WSIM-EV2 对局线纯取证窗·开窗认领：R219 沿留三件续攻＝①族1 载体写方 0x6fbb82fc 寄存器形污点扫描／②CAgentTimer 族槽2 订阅体逐类（ability/buff 节点落族定谳）／③CBhPoBehavior slot18 体 0x6f102770＋comp ctor 0x6f0fbc20 创建链；顺手＝FUN_6f0fa680 入口形＋0x6f952360 槽表；零桥 capstone 静态、零 REA job、零 crates/ 行为码、零 War3.exe、零运行期探针）

- **开工与号位**：实读 HEAD=`41e1bec4`（台账末节 R219＝本窗前刀 WSIM-EV 已收）；目标哈希核符（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…d0c3a`）；全库 grep 零 R220 认领、零 WSIM-EV2 占用 ⇒ 认领 **R220**＋增补标号 **WSIM-EV2**；sentinel clean；同窗第二班（R219 收刀即续，用户「继续」令＝自转到底口径）。
- **查库先行（命中即引）**：R219 全产物（WS1–WS5）＋班十六..二十＋E-0250 增补五/六＋E-0330 G2＋E-0327 D4.3；任务书=`.zcode/plans/battle-wsimsub2-ev-20261210.md`。
- **定谳（三件全闭；详 `docs/evidence/e0231.md` 增补（WSIM-EV2）§WS6–WS8）**：①**族1 载体＝`Agile/Timer Dispatch/Queue`**（0x54B＝族步长之半，Agile.cpp:0x182 分配）@[mgr+0x40]＋其 (l) 伴队 `Queue (l)`@[mgr+0x44]（Agile.cpp:0x188），写站＝`FUN_6f031ce0` 两站（0x6f031d85/0x6f031dc2，edi=mgr 由 mgr ctor `FUN_6f02cf00` 站 0x6f02cfbd ECX 继承实锤）；102 宿主污点域零写站＋E-0250g 在库 132 行写站表零 +0x040/+0x044 双负互证；逃逸三站共喂 `FUN_6f03e790`（&slot=传参读面非写方，198 条全文入摘要）。②**CAgentTimer（0x6f95254c）/Extended（0x6f952aa0）双类订阅体全读 mgr+0x44/+0x40＝全落 Agile/Timer Dispatch 对（族1 域）**——WS1 诸 JASS/timer/AI 通道落族实锤；ability/buff/商店容器非 CAgentTimer 命名类＝容器身份沿留。③**CBhPoBehavior slot18=单条 `ret 4` 空桩**（族2/3 真体仅弹道 comp）＋ctor 零直接站零指针字（惰建面沿留）；**族4 分发器全形＝一次性变更旗（走查后位图清零）×组<<5|位平铺 id＋代回绕守卫**，0x6f0fa7b0 直调@0x6f0fa6e8（**勘自产：R219 §D3「零直接 call 站」＝产物范围截断伪影**）。`CSiDispatch<CAgentTimer,K>` 槽表（§D2）在档。
- **账目**：`docs/evidence/e0231.md` 认领块＋增补（WSIM-EV2）§WS6–WS8＋索引行迁移三 token（TIMER-EV3/EV4 及前批——增补列整格超 160 续迁）＋`docs/EVIDENCE.md` E-0231 行增补 token「WSIM-EV2＝族1=Agile/TimerDispatch 定谳＋族4 巡检全形（12-10）」（索引格式门 ALL PASS 336 行）＋`docs/tracks/tr-battle.md` 前沿行 R219→R220 重写＋探针/摘要两件＋本节＋任务书回填。**记账如实**：本窗认领提交 `b7fc6e8e` 误复用 R219 认领信息文件（内容与 R220 面不符），文件域本身正确（台账/e0231/任务书三件），信息错位由此节更正。共享档工作树基=HEAD（直改非 BLOBFILE）。
- **沿留（移交）**：①ability/buff/商店容器类身份与槽2 订阅体（落族2/3 与否——owner 类 ctor vtable 装填面）；②`[mgr+0x44]` Agile/Timer Dispatch (l) 的走查宿主；③CBhPoBehavior comp 惰建包装器面；④FUN_6f03e790 198 条业务判读（弹道域通用订阅面假设待裁）；⑤`?$CSiDispatch@VCAgentTimer@@K@@`（0x6f952360）slot2 越表读数 0x69542f65 真实槽边界。零 crates/ 触碰＝零开发列变化；全量未跑（多窗口令 2026-12-05）。

## R221（2026-12-10 WSIM-EV3 对局线纯取证窗·开窗认领：R220 沿留①②④⑤＝①容器类身份（CAgentTimerEvent@0x6f952acc 槽2 路由＋vtable 立即数写站→ability/buff/商店容器裁断）②mgr+0x44 走查宿主（四中继/步进族 callers 容器源分类）③FUN_6f03e790 判读素材（订阅面/实参形态）④0x6f952360 真实槽边界；零桥 capstone、零 REA job、零 crates/ 行为码、零 War3.exe、零运行期探针）

- **开工与号位**：实读 HEAD=`a1e31157`（台账末节 R220）；目标哈希核符；全库 grep 零 R221 认领、零 WSIM-EV3 占用 ⇒ 认领 **R221**＋增补标号 **WSIM-EV3**；sentinel clean；同窗第三班（用户「继续」令自转到底口径）。
- **查库先行（命中即引）**：R219/R220 全产物（WS1–WS8）＋班十六..二十＋E-0250 增补五/六＋E-0253＋E-0330 G2；任务书=`.zcode/plans/battle-wsimsub3-ev-20261210.md`。
- **定谳（详 `docs/evidence/e0231.md` 增补（WSIM-EV3）§WS9–WS11）**：①**容器嵌入图闭网**＝plain CAgentTimer（0x6f95254c）vtable 装填站 25（Agile/timer 核 2＋音效 3＋ability 带 3＋ability 邻接 5＋buff/unit 带 12＋AI 3，偏移全表入摘要）＋Extended（0x6f952aa0）2（JASS timer 独立对象＋AI +0x44）；×R220 WS7 路由＝**WS1 全部 23 站落族闭死：全部键控订阅走族1 Agile/Timer Dispatch 域**；CAgentTimerEvent=2 槽表＋表尾 `AgentRef.cpp` 行内名串（非 0437e0 容器）。②**走查宿主全景**＝GameTick 门体四主队＋AsyncIdle 泵三 (l) 队（族1(l)=mgr+0x44 双趟＋族2(l)/族3(l)）＋重建体 FUN_6f035f30 冲刷族2(l)/族3(l)（各双趟）——七队列×走查宿主全景表成立。③**FUN_6f03e790=运动域请求执行体**（订阅面假设证否：21 call 全路径带＋0x6f118440 移动订单入口；零订阅原语零实参存站；&mgr+0x40=解引用读面）。④0x6f952360 表仅 1 槽（'Agl' 名串字节）＝R219 slot2 越表噪声实锤（沿留⑤闭）。
- **账目**：`docs/evidence/e0231.md` 认领块＋增补（WSIM-EV3）§WS9–WS11＋`docs/EVIDENCE.md` E-0231 行增补 token「WSIM-EV3＝容器嵌入图闭网＋走查全景（12-10）」（整格 154 未超限零迁移；索引格式门 ALL PASS 336 行）＋`docs/tracks/tr-battle.md` 前沿行 R220→R221 重写＋探针/摘要两件＋本节＋任务书回填。共享档工作树基=HEAD（直改非 BLOBFILE）。
- **沿留（移交，三小件）**：①CAgentTimerEvent（AgentRef.cpp，2 槽）精确角色；②FUN_6f03e790 内 &mgr+0x40 读面精确用途；③CAgentTimerEvent vtable 寄存器中转装填形（C7 零站）。**世界模拟本体订阅面主体证据面完整**（七队列×订阅者×走查宿主）＝写码窗消费入口（world_events GAME_TICK 表＋tick_consumers 族映射按 WS10 全景重排＋R219 勘误候选回写）。零 crates/ 触碰＝零开发列变化；全量未跑（多窗口令 2026-12-05）。

## R222（2026-12-10 WSIM-W 对局线纯消费写码窗：WSIM-EV（R219）＋WSIM-EV2（R220）＋WSIM-EV3（R221）三窗定谳消费落码＝C1 tick_consumers 族映射 WS3 全链表重排（FamilyCallback 勘误终局＋WS3_FIRE_CHAIN 族2/3 fire 消歧＋五队列构造站表＋WS6 族1 写方四件〔写站 FUN_6f031ce0 0x6f031d85/dc2＋队列名对 0x6f952364/384/3a0/3c4＋0x54B〕＋WS10_QUEUE_WALK_HOSTS 七队列×走查宿主全景）＋C2 新 world_sim_sub::subscription（WS1 23 站登记表＋域四分类 JASS10/商店6/buff6/AI1＋CSI_DISPATCH_VTABLES 四行〔第四行 WS11 越表噪声判读〕＋CAgentTimer 族 vtable 7 张＋落族路由 plain 0x6f042fc6/Extended 0x6f0430d0＋装填站 25/2）＋C3 新 world_sim_sub::dispatch48（普查 3,680/3,191/1,068 机械复数＋谱系恰两类＋WS8 CBhPoBehavior slot18=ret 4 空桩＋comp ctor 对 0x6f0fbc20 零站/0x6f0fbc40 两站）＋C4 新 world_sim_sub::prmaps_patrol（族4 fire 业务链全形逐指令转录＝分发器 FUN_6f0fa680 50 条〔回绕守卫/组环×位图/id=组<<5|位/走查后清零一次性旗〕＋巡检体 FUN_6f0fa7b0 86 条〔xor 链摘链/LRU 对/陈代挂起重验〕＋复检体 FUN_6f0fa210 16 条〔三分支结局枚举〕）；注释时效回写六处零行为（tick_exec 系三件/world_entities/ai::timer/tick_consumers 注记）；`battle_wsimsub_e0231` 28/28（三摘要+三探针 sha256 钉值＋站表集合对拍＋§C 机械复数＋V1–V8+D1–D5 位级向量）＋同域 10 套件 178/0＋cargo check lib EXIT=0＋rustfmt 幂等＋行尾守恒；先存红移交 battle_ai_drive_e0330 两红（AI Sleep 分段唤醒时序——TIMER-W3 R169 波及面未回跑；班中他窗在途 ai/drive.rs 系格式级改动同域在途，根源归属归 AI/TIMER 域窗裁决）；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **开工与号位**：实读 HEAD=`df915a36`（台账末节=R220 在途认领）；目标哈希核符（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…d0c3a`）；开工备号 R221，班中 WSIM-EV2（R220）/WSIM-EV3（R221）相继落库（WS6–WS11 入档），本窗实取 **R222** 并将 WS6–WS11 定谳即时并入消费面（R219 沿留①–⑤全闭）；sentinel clean；共享档工作树基=各窗已收口 HEAD（e0231.md/tr-battle.md/台账 diff 均恰只含本窗增量）。
- **验证**：定向＋同域清单与先存红归属判定详见 `docs/evidence/e0231.md` 消费注记（WSIM-W）节＋任务记录 `.zcode/plans/wsim-w-20261210.md`。
- **移交**：world_events GAME_TICK 表按 WS10 七队列全景产品侧重排＋族2/3 派发与族4 fire 执行域接线＝整合窗面；余留沿留＝CAgentTimerEvent 精确角色／FUN_6f03e790 读面精确用途／CAgentTimerEvent vtable 中转装填形／CBhPoBehavior comp 惰建包装器（均低优）。全量未跑（多窗口令 2026-12-05）。

## R223（2026-12-10 CAM-EV 对局线纯取证窗：E-0323 增补 CAM-EV＝未决①负时长补间帧步进定谳＋未决④噪声/旋转逐帧积分定谳——补间引擎全链（FUN_6f341600→FUN_6f03af40 16B 节点 vt 0x6f952910→FUN_6f0454d0→桶键 "dom^mcr`"→容器 [0x6fbc5fb0] 双槽 +0x14/+0x68）＋求值核 FUN_6f1095f0 惰性评估（Q(live−from)+deq(keyΔ)×rate；rate 负＝反向步进非立断；|dur|<2e-7→FLT_MAX 哨兵）＋CCameraWar3::Tick=FUN_6f342020（噪声 θ=gen+0x1ec+0x58／mag=gen+0x284+0x58 双走值发生器［纯 SSE 二次式 0.5·c2·pos²+c1·pos+base＋寿命 snap］；应用 x+=mag·cos(θ)/y+=mag·sin(θ)/z+=mag·min(sin,cos)/vertOnly z+=mag；旋转模式=FUN_6f1a93f0 Z 轴轴角矩阵列主序合成 target=center+Rz(angle[+0x4ac])×offset，Rz(90°) 几何不变式 (30,−40,0)→(40,30,0)）；勘正＝0x6f77212e=_libm_sse2_cos_precise/0x6f771fb6=_libm_sse2_sin_precise（IAT 实证，旧 sin/cos 记法作废）＋载体三族虚表（float 0x6f96fd60/angle 0x6f98b2ec→0x6f98b2cc/Vec3 0x6f98b2ec）14+3 站钉死；探针 probe_e0323_camtw_static 68/68＋probe_e0323_camtw_emu 28/28 双跑同哈希（摘要 8e83a4f6…/9341ae36…）；执行台新边界＝此 unicorn 通道 x87 值流不可用（fld1+fstp 回读 0.0）→重定目标 RNG 序列沿留、CRT ceil thunk 仿真内存重定向为导入边界替身；零 REA job、零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **开工与号位**：实读台账末节=R222 已落库（`8610e139`；任务书原记「R222 在途未落」已过时）→ 实取 **R223**；基线哈希核符（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…d0c3a`）；查库命中即引=E-0213 伪码面＋E-0264 ⑥ 同工厂面＋ADR-0018；FUN_6f341600/6f03af40/6f0454d0/6f880720 体级零桥补全。
- **验证**：两探针 --write/--check 双跑同哈希（详见 `docs/evidence/e0323.md` 增补 CAM-EV 节＋任务记录 `.zcode/plans/cam-ev-20261210.md`）；evidence_index_format 未跑（EVIDENCE.md 索引零改动，不在本窗文件域）。
- **移交**：沿留四小件＝主 tick 遍历序（0x6f11exxx 同步族逐站＋复位体 FUN_6f109f60 触发时序）／噪声重定目标 RNG 序列真字节（待 x87 通道或他机）／FUN_6f10e690 [esi+0x1c] 子对象解析族／FUN_6f02fcf0 (handle,4CC) 记录流与 tween 增量的 WSIM 桥接；消费移交＝camera.rs 补间门按增补⑴⑸补全（负时长反向步进＋惰性求值公式＋FLT_MAX 哨兵）、Tick 侧⑻–⑾按需接线。全量未跑（多窗口令 2026-12-05）。

## R224（2026-12-10 AI-REDRESS-W 对局线先存红裁决登记窗：WSIM-W（R222 8610e139）移交两笔裁决＝battle_ai_drive_e0330 19/21 两红根源定谳＋world_runtime/ai 三件工作树 M 归属（零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 crates/ 触碰——三件 M 裁决对象非修改对象）

- **开工与号位**：实读台账末节=R223 已落库（CAM-EV）→ 实取 **R224**；基线哈希核符（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…d0c3a` certutil 实跑）；哨兵 clean；e0330 认领块全为已收口窗＝AI 域现役无认领。
- **两红复现与定位**：隔离通道复现 19 passed; 2 failed EXIT=101 与移交逐位同；红1 `long_sleep_splits…:718 remaining_chunks 1≠0`＝250.5s 链第 2 段到期 tick(240) 计划未推进；红2 `integer_multiple_sleep…:774 runs 1≠2`＝120.0s 整倍数链微段到期 tick(120.0001) 未唤醒；两红同签名＝handler 窗重排节点下一 tick 永不到期。隔离性证＝单段 Sleep 唤醒/corpus 真档单段链（4/4）/同域 battle_ai_e0330 56/56／battle_fmod_e0330 9/9／game_client_ai_g12_e0330 11/11 全绿——红面恰隔离在「handler 窗重排→第二次到期」一缝。
- **根源裁决**（静态机形 git 锚＋断言值对合，详 `docs/evidence/e0330.md` 先存红裁决节）：族钟推进支尾写 carry（新纪元相对域）×AI 重排节点绝对域 due（handler 在 step_family 返回后执行＝TIMER-W3 落定「收集先于执行」建模分歧）×空转支弹出基=cand（TIMER-W3 勘正，TIMER-EV2 ② 引擎真值）三者相撞——**TIMER-W3 `3668cb06`（R169）＝引入红那笔**；W2 `e094d30d`（空转支阈值=值源绝对域沿守）与 12-04 基线（族钟恒=值源）均与 AI 套件兼容；W4/W5 `e11bd46c`/`c6cd8dfa` rebase 落地只平移 in-step 节点＝红维持至 HEAD；WSIM-W ai/timer.rs 纯注释零行为面。裁决＝两红归 **TIMER 域窗**；非 AI 域缺陷（AI 重排 due=soft_add(旧due,seg) 恰为引擎 E6 形，AI 侧零可修点）；非无主 M；引擎真值下缝不存在（handler 同收割内执行→重排被重基平移＝「同收割可重弹」emu 形）。
- **三件 M 归属**：nullctx 折行／mod `pub use` 字母序／drive 四 hunk 长链合并，合计 18+/27− 零语义 token；工作树 rustfmt --check EXIT=0／HEAD 版 EXIT=1＝2021 归一方向；mtime 三件同秒 12-10 20:22:05、ai 域其余四件 HEAD 已幂等＝一批 ai/ scoped 归一扫；引入窗不明（WSIM-W 20:26 提交零卷入且明记他窗在途，各窗提交信息均记 ai 系零触碰）＝登记**可收编**，本窗零触碰零提交。
- **窄修裁定＝登记移交不修**：根源证据定案✓／非他窗在途语义件✓，但证据正确形无唯一窄修落点（候选 A＝handler 移回收割内＝翻 W3 登记分歧且 jass_tick_exec/tick_runtime/save_restore/trigger_journal pinned 面全线重验；候选 B＝handler 窗纪元平移补偿＝须 per-fire 元数据或产品自建纪元基观测面，wrap 场景 offset≠src_048）＝两形都改 TIMER 域 pinned 机器，移交 TIMER 域窗或 WSIM 已登记世界模拟整合窗面一并消化；修复验收＝两红转绿＋TIMER 域 pinned 套件定向全绿。
- **验证**（定向；全量未跑〔多窗口令 2026-12-05〕）＝battle_ai_drive_e0330 19/2 复现读数＋AI 域同域四套件 80/0（ai 56/corpus 4/fmod 9/g12 11）＋cargo check -p war3 --lib EXIT=0（30 告警既有面）；触及件=纯文档三件零 rustfmt 面；行尾守恒（e0330.md 纯 LF 525→567＝git stat 42 insertions 追加、台账纯 LF 3962→3972 追加、任务记录纯 LF 新件 110 行）。
- **账目**＝docs/evidence/e0330.md 先存红裁决节（①复现定位②根源裁决链③M 归属④窄修裁定，纯 LF 追加）＋台账 R224 节＋任务记录 `.zcode/plans/ai-redress-w-20261210.md`；EVIDENCE.md/TRACKS.md/tr-battle.md 不在本窗文件域（索引 token 与前沿行归收班窗，R168/R174/R175 先例）；工作树他窗在途件（editbox.rs/native_ledger.rs/ai 三件 M/loadchain-accept×2/menu-lobby-textx）零触碰零卷入。


## R225（2026-12-10 CAM-W 对局线纯消费写码窗：E-0323 增补 CAM-EV（R223 61da56c1）未决①④定谳消费落码＝①set_field 补间门按事实⑴补全（|dur|<0.001 立即门 V3／dur<0 进补间且 rate=Δ/dur 真字节除法反号=反向步进非立断 V1 −3350.0／dur 原值透传无 abs 无钳／角字段 quirk FUN_6f3426a0 施于两侧操作数＋FUN_6f11fe70 最短弧〔e0213-camera.txt FUN_6f345760 伪码 1632 行起数据流定谳：quirk 施于 cur/tgt 各自非差值；域 2/3/4/5 弧路径 quirk 被 11fe70 内部严格回卷掩没=数学等价照录、域 9 直差路径可观测〕；advance 终止门收窄 dur>0——旧门 elapsed≥duration 对负时长立断与 V1 相抵按勘正修正，反向步进直推存续）＋②新 camstate::tween_registry 转录档（tween_offsets 域偏移/键立即数表〔容器 0x6fbc5fb0/桶 +0x14+0x68/桶键 dom^mcr`/'+agl' 门 0x2b61676c〕＋求值核 tween_eval=Q(live−from)+deq(keyΔ)×rate〔软乘/软加走 math/softfloat 单源=FUN_6f0527e0/6f0529d0 家族位级转录；Q=FUN_6f0528b0 恒等域转录（W1–W6 钉值 60/100/150/0；一般律 UNPROVEN）、deq=FUN_6f053b90 钉值域 deq(1000)=1000.0；eps 1e-4 钳 0.0f；键差整数相等直退〕＋读侧 tween_attr_read=×scale+bias 软浮点+钳〔W6 150.0；钳序未逐站钉标准 clamp 承载〕＋W2/W3 镜像对拍 out(+50)+out(−50)=2×term1=120.0＋桶选择 select_bucket=raw 符号位判读〔−0.0 亦负桶〕＋FLT_MAX 哨兵门 tween_store_duration=|dur|<2e-7→0x7f7fffff〔缺省链指针读法定谳：FUN_6f03af40 a2/a3=&rate/&dur 指针传参→[0x6fb59730] 指针单元→[0x6fb59478]=FLT_MAX 解引用闭合〕＋旋转积分面 axis_angle_matrix_seed_z〔Tick 内联种子轴 (0,0,1) flag≠0 免归一；R7 前八位真字节钉值+m8=1.0 绕 Z 形补全注记〕×rotate_offset_compose 列主序 3x3〔结合序 (m0·ox+m3·oy)+m6·oz；R5 (1040,2030,0) 精确＋R6 (40,30) 几何不变式——中心加法吞没亚 ulp 残差=f32 精确断言依据〕）＋FieldTween 增 rate 建参捕获字段（FUN_6f345760 尾站 FUN_6f341600(field,dur,Δ/dur) 第三实参）＋A3.4 角写面回卷消费（immediate 角域写经 FUN_6f045720 [0,2π)——e0213-camera.txt 1412 行 degrees 旗=1 全表定谳；camera_state_e0213 default_table_gear_families 旧钉 1650°→rad 未回卷按证据超期更正 210°≡1650° mod 360°，套件内注记超期缘由）；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **开工与号位**：开窗 HEAD=`3897af93`、收刀 HEAD=`7ee5a337`（班中 PKG-W14 出包窗先落）；基准哈希动前 certutil 实测核符（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…d0c3a`）；台账末节开窗实读=R223（CAM-EV 已落库）备号 R224，班中 AI-REDRESS-W 先落 R224 ⇒ 按实读顺延实取 **R225**（任务书备号被落号顺延口径）；sentinel clean。
- **查库命中即引**：E-0323 增补 CAM-EV ⑴–⑾＋E-0323 原窗 A3 系（A3.1–A3.6/K-3②）＋E-0213 伪码面（e0213-camera.txt FUN_6f345760 全尸 1632–1798 行＝quirk 施用位/域 9 直差/尾站除法定谳源）＋E-0250 增补三（math/softfloat 软浮点单源）＋E-0264 ⑥（FUN_6f03af40/6f0454d0 同工厂面）＋CONVENTIONS §1 公共原语两命中（softfloat 单源/evidence 引用格式）；零新 REA job、零新 E-ID。
- **产品落点**：`crates/war3/src/camstate/tween_registry.rs`（新 324 行转录档：§1 域偏移/立即数表＋§2 角度回卷族〔wrap_angle_0_2pi/wrap_angle_quirk_6f3426a0/shortest_arc_diff_6f11fe70/tween_angle_delta——与 world_runtime/camera_fog 同锚双转录注记=契约层不反向依赖运行期，两套件同向量域互洽〕＋§3 FLT_MAX 哨兵门＋§4 注册表槽/attr/求值核/读侧＋§5 旋转积分面）＋`camstate/camera.rs`（set_field 补间门重写＋advance 终止门收窄＋FieldTween 增 rate＋档头 CAM-EV 消费注记）＋`camstate.rs`（tween_registry 接线）。
- **验证**（定向；全量未跑〔多窗口令 2026-12-05〕）：`battle_camtw_e0323` 19/19 首跑绿（证据身份四 sha256 钉+PASS 计数+T4/T5/T6 钉值行复读＋B1 V1–V5 位级/容差向量〔容差 2e-4=emu 同款〕＋负时长反向步进存续＋W1–W6 真字节＋镜像对拍＋eps 钳＋哨兵门边界＋wrap 三函数/quirk bug 面/域 9 quirk 可观测＋R7 钉值/R5/R6 f32 精确）＋同域四套件 60/0（camstate_e0213 16／camera_state_e0213 15〔含 A3.4 钉更正〕／battle_camera_fog_e0323 6〔同锚互洽〕／game_input_e0094_e0213 23）＋cargo check -p war3 --lib EXIT=0（30 告警既有面、零 camstate 新警）＋触及五件 rustfmt 幂等＋行尾守恒（五件纯 LF 守恒、tr-battle.md 纯 CRLF 56/56 行内替换）。班中如实：首跑 camera_state_e0213 17/21——funnel 两红=TEMP 根直写 code 5（在档 360 防护环境面非本刀回归），TMP/TEMP 重定向 .local/tmp-cam-w 清红（AUDIO-W4/W5 同配方）；default_table_gear_families 一红=本刀 A3.4 消费暴露旧钉超期（更正见上）。
- **缺席面（登记不猜）**：FUN_6f0528b0 量化核一般律（站级 xor/and/双移位钉值在档、位级转录未逐——f32 入参恒等域承载）/FUN_6f053b90 去量化一般律（量子未钉）/eps 边界等号支/读侧钳序/FUN_6f1a93f0 一般轴与 flag==0 归一支（T9 只钉门+sqrt 站）/引擎三角位级对齐（_libm_sse2_*_precise 双精度内核 vs 产品 std trig ≤1 ulp——R5/R6 验收容差覆盖）/推进体 FUN_6f11f280 逐帧 delta 溯源＋主 tick 遍历序＋复位体触发时序＝CAM-EV 沿留 ㊀（tween_registry 注册表面与 GameCamera 运动学模型**未接线**——整合待 ㊀ 清账，登记面非缺陷）/噪声重定目标 RNG 序列真字节（㊁）/FUN_6f10e690 子对象解析族（㊂）/FUN_6f02fcf0 记录流 WSIM 桥接（㊃）/未决②③原口径。
- **账目**：台账 R225 节（LF 追加）＋任务记录 `.zcode/plans/cam-w-20261210.md`＋docs/tracks/tr-battle.md 前沿行整行手术（R223→R225，R224 中位注记，CRLF 56/56 守恒）＋camera_state_e0213.rs A3.4 钉更正（同域回归修正，超期缘由注记在案）；EVIDENCE.md/TRACKS.md 不在本窗文件域（E-0323 消费 token 与台账末节指针归收班窗，R222/R223/R224 先例）；他窗在途件（menuflow 五件+focus2_tests/menu-lobby-textx/editbox.rs/ai 三件/e0294 探针+摘要/loadchain-accept×2）零触碰零卷入；零 dist/.local 出包面、零 menu_resolution_*、零 evidence/ 触碰。

## R226（2026-12-10 CAM-EV2 对局线纯取证窗：E-0323 增补 CAM-EV2＝未决② .mdx 过场相机轨迹定谳＋未决③ 战役按钮落盘键格式定谳——②装载链 FUN_6f345f40（建精灵 FUN_6f1850d0/模型管理器 FUN_6f18e390/FUN_6f185810 取相机对象→+0x34→FUN_6f0a2570 [CGameUI+0x140] 活动相机槽→场景变换三原语 FUN_6f18ed50/ec20/eb60→模式机 FUN_6f347330）＋槽协议（注册核 FUN_6f18ecd0 record{+0xd|=4,+0x10 cb,+0x14 ctx,+0x18 优先级 movss}/优先级链 FUN_6f18ee20/[容器+0x1c] 头＋槽包装号全表 ec00=1/ebe0=2/ecb0=3/eb80=4/eb40=5/edb0=5/ed70=6＋读 e700(3)=12B/e670(4)=36B 矩阵缓存 +0x1c＋写 e850/e7f0/e7c0＋掩码混合 ec20）＋常态/电影提供者注册（6f346850：Tick=FUN_6f342020 槽3＋6f02f430 字段载体×6＋6f341ea0 FARZ 近门＋6f341f10 源噪声(-1.0f)＋mode2 臂 6f344d80；6f346730：清站×10＋6f341d10 槽3＋6f341c70 槽4）＋位置回调 6f341d10（锁门 +0x44→6f666d50/6f03b720→6f03d790 tween 目标 NaN 门/6f341a70 边界投影/+0x1cc zoffset 支/6f03b630 写回）＋朝向回调 6f341c70（锁支读单位精灵 6f18ea30/回退拷 cam+0x60..0x80）＋插值/时间轴引 E-0302/E-0332 采样族（E8 普查复钉 22/11/2 互证）；③JASS 门 0x6f1e1ea0/0x6f1f4920→FUN_6f1fb9a0 门链（FUN_6f770780=[6fbee150+4]≠0/FUN_6f154050 路径取主干/FUN_6f214220 DAT_6fbe44bc 单例/FUN_6f20e230 节对象取建"%s_%s"内存键）＋键名构造 FUN_6f22f780→jmp[IAT 0x6f94e5c4]=Storm.dll!#578＝有界 vsprintf（dst/fmt 双 NULL 断言 tag 0x57→内部 0x1503a3f0→[0x15057720] 全局门→IAT[0x15041298]=MSVCR120!_vsnprintf 回落）＝**键"Button%02d"**＋读 FUN_6f214d40/写 FUN_6f22b620（节名 FUN_6f229760="%s%06d"@"Version"+[obj+0xc8]→PROFILE [obj+0xcc]→FUN_6f18aff0/6f18b2d0→值解析 FUN_6f18ac30（0x27 引号四字符/strtol）→落盘 FUN_6f229530（版本戳 FUN_6f22ee10 节"Mojo"键"Jojo"/GetDiskFreeSpaceExA 门/FUN_6f214990 路径 "%s\\%s"+剥扩展+".w3p"/thunk_FUN_6f189c80 序列化或空间不足弹窗）＝**每自定义战役×每档案一 <w3n 主干>.w3p：节 Version%06d＋键 Button%02d＋[Mojo][Jojo] 版本戳**；E-0329 "%s_%s" 重新定性＝内存存储键非 INI 节名＝消费侧勘正候选移交）；探针 probe_e0323_cam_ev2_static 91/91＋probe_e0323_cam_ev2_emu 16/16 双跑同哈希（摘要 e9551e92…/2a371e1c…）；执行台新边界＝Storm.dll 真本体并入台架（0x15000000 直映）＋Storm IAT 槽替身注入（_vsnprintf python 等价）；零 REA job 之外零桥九批（b1..b9 job→raw 落 evidence/raw）；零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **开工与号位**：实读 HEAD=`448287c5`（台账末节 R224=CAM-EV 已落库；任务书原记 R225＝GAME-TICK-W 在途与实况不符）→ 班中 `5de23325` 落库＝FONT-W3＋**R225（CAM-W，E-0323 ①④消费窗）入台账** ⇒ 本窗 **R226** 恰成实顺（无跳号）；基线哈希核符（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…d0c3a`＋Storm.dll `f8f519cf…e63eb` certutil 实跑）；sentinel 开工时 clean；工作树他窗在途件（camstate 系/editbox/ai 系/font 系/loadchain-accept×2/menu-lobby-textx）零触碰零卷入。
- **查库先行（命中即引）**：E-0235（CAMS 刀2/刀5＋场景相机）、E-0329（Campaigns.w3p＋%s_%s）、E-0122 SP4ROWS-EV（ProfileInternal 域）、E-0302/E-0332（采样族/时间推进）、CAM-EV（槽载体/替身先例）、E-0254（视图域）；在库体级消费＝FUN_6f345f40（e0313f-ev6-b2）/FUN_6f185810（e0274c）/FUN_6f1850d0（e0295ai）。空洞九批共享桥 job（`job-e0323-cam-ev2-b1..b9.json`，open_binary(Game.dll) 首项＋batch_decompile/asm/callers/references）→ raw `out-20261210152816..153812` 全落 `evidence/raw/`；桥全程热、队列零排队、零冷启动。
- **验证**（定向；全量未跑〔多窗口令 2026-12-05〕）：probe_e0323_cam_ev2_static **91/91**（--write/--check 双跑同哈希 `e9551e92…bc8e1fee`，10,088 B）＋probe_e0323_cam_ev2_emu **16/16**（双跑同哈希 `2a371e1c…28f183f`，1,487 B；护栏 FreeVirtualMemory≥10GB 实测）＋零 crates/ 触碰＝零 cargo 面＋行尾守恒（e0323.md 纯 LF 177→211 行、台账纯 LF 追加、任务记录/探针/摘要纯 LF）＋evidence_index_format 未跑（EVIDENCE.md 索引零触碰，不在本窗文件域）。
- **账目**＝`docs/evidence/e0323.md` 增补 CAM-EV2 节（事实 ⑴–⑸＋沿留/移交；纯 LF 追加 +34 行）＋本节＋任务记录 `.zcode/plans/cam-ev2-20261210.md`＋探针两件（parsers/summaries git 管理）＋job 九件（`evidence/jobs/`）。共享索引 EVIDENCE.md/TRACKS.md/tr-battle.md 不在本窗文件域＝增补 token 与前沿行归收班窗（R168/R174/R175/R224 先例）。
- **沿留（移交）**：②㊀ 场景对象侧逐帧 CAMS 轨迹采样写入体（模型动画系统求值站）／②㊁ 模式 1 视图消费归属（场景相机 vs CCameraWar3 槽缓存，FUN_6f37be80 ECX 归属）／②㊂ 槽 6 标量 100.0f 业务名／②㊃ 6f341f10 派生噪声域 +0x414/+0x37c 与原生域 +0x244/+0x2dc 对帐／③㊀ [obj+0xc8] 版本号回填站／③㊁ FUN_6f154010/6f20af20 体级／③㊂ .w3v 与 .w3p 键空间关系；**勘正候选**＝E-0329 `%s_%s` 定性（内存存储键，非 INI 节名）归消费窗裁决。全量未跑（多窗口令 2026-12-05）。

## R227（2026-12-11 AI-FMT-W 对局线格式收编小刀：AI-REDRESS-W（R224 0dccc5d9）裁决「ai 三件工作树 M＝纯格式归一＝登记可收编」执行收编＝world_runtime/ai/{drive.rs,mod.rs,nullctx.rs} 18+/27− 格式归一入 HEAD（零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **开工与号位**：实读台账末节=R225（CAM-W 已落库）＋**R226（CAM-EV2 班中先写、在途未落库）**→ 按先落保号、后到让号规则（parallel-development-prompts 定案）**让出 R226、实取 R227**；收编提交 `df19d4d01e75` 消息内 R226 token＝落库时点所记（当时 R226 在途未现于台账盘面），账实差一位在本节注记闭合；基线哈希核符（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…d0c3a` certutil 实跑）；哨兵 clean。
- **收编前复核**＝与 R224 裁决逐位对合：git diff 逐件通读零语义 token（nullctx `matches!` 折行／mod `pub use` 字母序／drive 四 hunk 长链合并·签名折行·双空行清理）；mtime 三件同秒 12-10 20:22:05 未变＝裁决后零他窗触碰；工作树 rustfmt --edition 2021 --check EXIT=0（2021 canonical）；ai/ 全域九件核全＝M 三件工作树形 canonical＋其余六件（timer/player/tactical/economy/captain/table）HEAD 形 canonical＝三件唯一残面在全目录成立；三件盘面与 HEAD blob 均纯 LF＝零行尾翻转。
- **回归**（定向；全量未跑〔多窗口令 2026-12-05〕；`.local/run_test_temp.sh` 隔离通道实际输出）＝battle_ai_e0330 56 passed; 0 failed EXIT=0＋battle_fmod_e0330 9/0 EXIT=0＋game_client_ai_g12_e0330 11/0 EXIT=0；battle_ai_drive_e0330 **21 passed; 0 failed**＝R224 基线 19/2 两 TIMER 红已转绿（R224 裁决两红归 TIMER 域窗，GAME-TICK-W 在途修复面〔tick_exec 系/tick_consumers 系 M〕编译在内）——归因机械证＝**主树翻形 A/B**（同一工作树仅翻本刀三件形态：`git show HEAD:` 写入 HEAD 形→复测→还原 M 形→复测，两臂他窗在途面相同；隔离树方案〔git archive HEAD＋仅叠三件＋独立 target＋testdata junction〕因 freetype-sys cc-rs 在深路径新目录构建失败弃用＝环境性如实记录）：HEAD 形臂 drive **21/0**、ai 56/0、fmod 9/0、g12 11/0＝M 形臂读数**逐位全等**＝①格式件零行为变化机械证（两臂 A/B，`.local/ai-fmt-w/ab.log`＋`ab_suite_*.log`）②19/2→21/0 漂移与本刀三件无关、全归 GAME-TICK-W 在途 TIMER 修复（R224 的 19/2 属彼时树态）。首跑三套件 BUILD-FAIL＝共享 target 与 GAME-TICK-W 在途编辑竞态（tick_exec.rs:688 E0063 中途态后自愈收敛）如实记录，收敛后复跑读数为准。
- **账目**＝收编提交 `df19d4d01e750e27fa5650d50a89363628c5a5d1`（仅三件，18+/27−）＋本节（BLOBFILE＝HEAD blob＋仅本刀增量构造，CAM-EV2 在途 R226 节零卷入）＋任务记录 `.zcode/plans/ai-fmt-w-20261210.md`；EVIDENCE.md/TRACKS.md/tr-battle.md 不在本窗文件域（索引 token 归收班窗，R168/R174/R175 先例）；工作树他窗在途件（tick_exec 系/tick_consumers 系/tick_runtime/world_events/world_sim_sub 系/menuflow 系/editbox/docs evidence 系 M）零触碰零卷入。
## R228（2026-12-11 GAME-TICK-W 对局线整合消费写码窗：WSIM-W（R222 8610e139）缺席登记的整合窗面消费＋班中补令（AI-REDRESS-W R224 0dccc5d9）TIMER 两红修复纳入＝①world_events GAME_TICK 表按 WS10 七队列全景重排（world-simulation-body 行 chain 重写带四主队身份/WS3_FIRE_CHAIN 有序表/四族 fire 执行位/300.0f 纪元周期/(l) 三队与重建冲刷走查宿主＋新 seven_queue_panorama 七行=WS10_QUEUE_WALK_HOSTS const join 零复制×产品承载/执行位/完备性三列——缺的三 (l) 队与重建冲刷=缺席登记 Pending、族1/族4=Closed；ASYNC_IDLE idle-observers 行 (l) 全景注记）＋②族2/3 派发执行位接线（FamilyDispatchLane/FamilyDispatchShape/family_dispatch_lane 三表 const join；FireExecRecord 增 lane/patrol；TimerFire 边+FamilyDispatch 边逐字段 VA/队列身份；vt48 体=委托登记零伪造——单源 motion_dispatch、comp 队列状态在 motion chain）＋③族4 fire 真执行（TickExecCore.prmaps_patrol/prmaps_entities 进 on_game_tick——dispatch_dirty_tiles 每 fire 一趟、走查后位图清零=一次性变更旗、同 tick 后续族4 fire=空趟 WS8 形；journal 三边 FamilyDispatch/Family4Patrol/Family4PatrolRejected（拒=位图保持=该批未消费）；显式输入面 prmaps_mark_dirty_tile——E-0267 注册侧写方沿留）＋④subscription PRODUCT_RETENTION_FACES 四件取舍登记（CAgentTimerEvent 2 槽表=不建模记录对象〔JASS timer 面=TimerObject+TimerExtRecord 承载已足〕/寄存器中转装填形=不建模/FUN_6f03e790 读面=不建模〔WS11 运动域判定〕/CBhPoBehavior 惰建=不建模〔WS8 负结论〕）；【补令·候选 A＋供给修正＝TIMER 两红修复】选形按引擎真值：候选 A=族1 handler 收割窗内执行（TIMER-EV2②「收割体在 fire 体回调内即时重装填——同收割可重弹」；TimerDomain::step_family_with_exec 单源重构 step_family_impl、step_family/step_family_with_dt 委托零行为变化；tick_exec on_game_tick 活核/活堆/会话域 mem::take 换入临时域、每弹回调执行 execute_family1_fire、返回即换出状态零漂移；per-fire 堆钟等位 emu E3 窗内=fire.due 窗后还原；W3「收集先于执行」分歧翻案=R224 明令授权）＋供给修正=步进值源改纪元周期常量 EPOCH_WRAP_PERIOD=300.0f（TIMER-EV4 G1 [堆+0x48] 固定 300.0f——位型 join VALUE_SOURCE_INIT_BITS）、dt=now−上次读数（GameTick 载荷同域秒差分）⇒ 推进支只在真跨 300.0f 纪元时走、子 300 场景=空转支纯推进（TIMER-EV2② 空转支弹出基=cand 沿守）族钟/dues 恒绝对域零重基（旧「值源=推进读数」供给首 tick 恒等式 src<=cand 判成推进支=重基逐 tick 平移族钟至相对域×AI 重排绝对域 due〔soft_add(family_now,step) E-0330 G2⑤〕×空转支 cand 基=R224 三因子根源；fire 时刻子 300 与旧供给逐点等价、差异仅在真跨纪元帧=引擎形）；两红机械推演逐 tick 入任务记录（red1 帧3 plan.due=soft_add(240,10.5000114)=250.5 断言/末段 fire runs=2；red2 微段 120.0001）；wrap 场景 handler 窗重排引擎真值形（EMU EM2 对拍）=沿留照登【补令止】；锚更新三件（jass_tick_exec timer_fire_window 窗后锚 soft_add(0,dt)→soft_add(0.03,dt)／timer_ev3 child due soft_add(120,eps)→soft_add(240,eps)——旧供给相对域→引擎真值绝对域，场景机制断言全沿守；trigger_journal kind() 补三臂=新 op 编译面加法）；注释时效回写 ScriptTickSummary.other_family_fires（形状车道 supply 未动零差异）；新测试 battle_wsimsub_e0231 G 节九件（g1 表重排/panorama join／g2 ASYNC 注记／g3 lane join／g4 族2/3 边+零伪造／g5 族4 一次性旗／g5b 结构化拒旗保持／g6 取舍四件／g7 候选 A 收割窗三支对拍〔同收割重弹原值+重基平移 soft_sub(due,src)+空转支重弹〕／g8 纪元周期位型 join）；验证（定向；全量未跑〔多窗口令 2026-12-05〕；TMP/TEMP 重定向 .local/gametick-w-tmp=在档 TEMP 根写拦截配方）＝补令验收 battle_ai_drive_e0330 21/21（两红转绿）＋TIMER pinned 四套件 jass_tick_exec 40/tick_runtime 33/save_restore_p2 8/trigger_journal 5 全绿＋battle_wsimsub_e0231 37/37（28+9）＋同域 10 套件全绿（battle_state 11/world_entry 10/motion_truth 19/motion_wire 6/motion_mapdomain 11/fxhost 27/frame_host_gate 13）＋扩展安全集全绿（entry_cmdqueue 5/runtime_assembly 4/world_entry_script 8/input_stamped_tickread 11/worldclock 13/worldstart 10/evidence_index_format 6）＋cargo check -p war3 --lib EXIT=0（30 告警全既有）＋触及 13 件 rustfmt 幂等（tick_exec/runtime 曾被翻 LF 按行尾守卫配方还原纯 CRLF --check 复核过如实记录）＋行尾守恒逐件计数复核；号位史=任务书预期 R225 错开、实读 R225 CAM-W 已落库顺延预取 R226；CAM-EV2（2301aa1d）先落保号 R226、AI-FMT-W 续 R227——本窗让号改 **R228**（撞号让号存证=任务记录 game-tick-w-20261210.md 尾节；主提交 266cebde 消息内「对局台账 R226」自称系让号前误记、以本节与本让号提交为准）；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读；沿留移交=三 (l) 队产品承载缺席登记/重建冲刷执行域/族2/3 vt48 真体 comp 入队链（WS8 惰建面）/E-0267 注册侧写方（显式输入面已开）/wrap handler 窗 EM2 对拍/TimerCreate 非JASS 四带宿主对象域/勘正候选归 E-0250 域窗=motion_chain drive.rs 注记 walker 0x6f036fb0 应为 0x6f036f10（WS3 消歧前旧读法，注释级，本窗零触碰 motion 文件）/tick_runtime 形状车道 supply 旧 wrapper 未动（零可观察差异）；任务记录 .zcode/plans/game-tick-w-20261210.md；e0231.md 消费注记=R222 WSIM-W 先例；工作树他窗在途件（menuflow/mouse.rs/editbox.rs/focus4_tests.rs）零触碰零卷入；共享索引 EVIDENCE.md/TRACKS.md/tr-battle.md 归收班窗（R168/R174/R175/R224 先例）

## R229（2026-12-11 CAMPAIGN-W 战役域纯消费写码窗：E-0323 增补 CAM-EV2（R226 2301aa1d）未决②③定谳消费）＝①未决③战役按钮落盘键格式落 glue/campaign 系（`%s_%s` 重新定性为内存存储键〔DAT_6fbe44bc CampaignProfiles 哈希键→节对象，CAM-EV2 ⑸ 勘正；E-0329 Q2「查/建哈希表项」原文同源；键第二分量 FUN_6f154010 沿留㊁按 E-0329 w3n_stem 建模语义对合，签名行为不动只改定性〕＋键空间常量/构造器（Button%02d〔emu V1 六向量 0/1/7/42/99/100→Button00/01/07/42/99/100〕／Version%06d（非负机械语义；负版本=Storm!578=_vsnprintf 规范 0-flag 承载注记）／[Mojo][Jojo] 版本戳／独立 `<档案目录>\<w3n 主干>.w3p`〔FUN_6f214990〕）＋节对象/存储单例/上下文门（[0x6fbee150]+4 旗写方未钉显式置位承载）＋Get/SetCustomCampaignButtonVisible 门序（无上下文 Get 返 false/Set 静默）＋读写核（strtol base 0 支落码：十/0x 十六/0 八进制；引号四字符打包支字节序未钉结构化拒绝）＋落盘门链模型（版本戳 FUN_6f22ee10→空间门 FUN_6f156870 不足返 PROFILE_NEEDDISKSPACE→路径建→序列化落盘；弹窗面不 headless）；campaign_profile.rs 的 %s_%s 按节名写读 Campaigns.w3p 面＝E-0329 C1 已验收契约保留产品承载＋勘正注记指向 CAM-EV2 ⑸/沿留㊂）——②未决② .mdx 过场相机轨迹落 camstate/cinematic.rs 新档（槽协议记录机〔每槽一 record 直译＋活跃 provider 末注册胜＋链审计序＝同槽多站池/链结构未钉注记；包装号全表 ec00=1/ebe0=2/ecb0=3/eb80=4/eb40=5/edb0=5/ed70=6〕＋模式机 FUN_6f347330（等值早退／1→电影注册／0,2→旧场景对象释放+0x34=+0x40+常态注册／其他值写回无注册臂审计；尾站活动槽重申=审计计数）＋常态/电影提供者注册站表（常态槽3=Tick 优先级0+源噪声站优先级 −1.0f=0xbf800000、槽6=载体×6 disp +0x174/+0xfc/+0x12c/+0x144/+0x18c/+0x15c+FARZ 近门 farz<nearz+0.01→nearz+0.01；电影=清站3+7→FUN_6f341d10 槽3+FUN_6f341c70 槽4）＋回调体真体（位置=emu V3 解锁支 [100,200,312.5]＋x/y +0.0 零偏置逐位＋FUN_6f03b630 写捕获＋幂等＋锁定支偏移 +0x50..+0x58 仅锁定支施加＋[cam+0x1cc]=1 pan-z 支结构化 Pending None 不写回；朝向=emu V2 回退支 cam+0x60..0x80 36B 逐字节透传两向量〔单位矩阵/Rz90°〕＋锁定支单位精灵槽4 读注入形状）＋SetCinematicCamera 装载链模型 FUN_6f345f40（站序审计位七站/失败支释放精灵/CGameUI+0x140 活动槽交换/槽6 标量 100.0f=0x42c80000〔业务名=沿留㊂照录〕/槽3 掩码混合写 mask=0 全替换/槽4 通道同源〔FUN_6f1a9320 体未逐字钉＝tween_registry 种子轴借用 UNPROVEN，测试只断通道不断矩阵值〕/模式机 1）＋CAMS 形状锚（E-0235 刀5 引用：pos@+0x50/target@+0x98/KCTR/KTTR/KCRL/KCVS））；缺席登记＝沿留㊀（场景对象侧逐帧轨迹采样站未钉不落码）/㊁（视图归属 E-0254 FUN_6f37be80 ECX 未对帐）/㊂/㊃（②）＋㊀（[obj+0xc8] 版本写方）/㊁（FUN_6f154010/FUN_6f20af20 体级）/㊂（.w3v/.w3p 键空间关系）（③）——源码红线断言锁死在源；验证（定向；全量未跑〔多窗口令 2026-12-05〕；.local/run_test_temp.sh 隔离通道实际输出）＝新套件 battle_campaign_cam_e0323 **12 passed; 0 failed**（rustfmt 后复跑仍绿）＋同域五套件 battle_camtw_e0323 19/19＋camera_state_e0213 15/15＋camstate_e0213 16/16＋menu_sp_closure_e0329 6/6＋battle_camera_fog_e0323 6/6（合计 74/0）＋lib 单测 campaign_profile 2/2＋cargo check -p war3 --lib EXIT=0（唯一 warning=prmaps_patrol.rs erefs 未用＝R228 落库既有他窗域，本窗新增零 warning）＋触及五件 rustfmt --check 幂等全 OK＋行尾守恒逐件复核（campaign.rs 纯 CRLF 796/campaign_profile.rs 纯 CRLF 573〔rustfmt 翻 LF 已按行尾守卫配方复原 CRLF 后 --check 复核〕/camstate.rs 纯 LF 254/cinematic.rs 纯 LF 630/套件纯 LF 776）；班中如实记录＝首跑 BUILD-FAIL 与他窗在途件 lightning_strip.rs:1448 中途态相撞（SPLAT-STRIP-W4 355 行在途编辑与本窗零交集）——按多窗纪律不改他窗文件救编译，收敛后复跑读数为准（R227 先例）＋测试红两笔机械修正（parse_profile_value("0x1F") 十六进制扫描谓词 is_ascii_digit 在 F 截断返 1 非 31→按 radix 分谓词 hexdigit+to_digit 修正；摘要钉值行断言子串「call 6f1897b0」与原文「调 FUN_6f1897b0」不符→按摘要原文修正＝自检红先核自己钉值实例）；号位史＝任务书原记「班中至 R227 已落」实读台账末节 R228（GAME-TICK-W 266cebde）已落库，顺延取本号 R229；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读；文件域＝glue/campaign.rs/campaign_profile.rs/camstate.rs/camstate/cinematic.rs 新档/tests/battle_campaign_cam_e0323.rs 新套件＋台账本节＋任务记录 .zcode/plans/campaign-w-20261210.md；零触碰 camera_fog 系（不在任务书文件域）/world_events/tick_exec/tick_consumers（GAME-TICK-W 已落）/menuflow/render 系（他窗在途）/evidence/ 证据档/dist/.local 入仓面/menu_resolution_*；工作树他窗在途件（cornerseq/maplist/editbox＋三份外部窗任务记录）零触碰零卷入
## R230（2026-12-11 WSIM-EV4 对局线纯取证窗：GAME-TICK-W（R228 bfe68294）沿留移交面清账——三 (l) 队队体级＋重建冲刷执行域＋comp 入队链＋E-0267 注册侧写方＋勘正候选核；REA 六批 job（a/b/c/d/e/f/h＋g 槽读，桥冷首 job 首项 open_binary(Game.dll)，共享 spool）→raw 落 evidence/raw；零桥 capstone 面外；零 crates/ 行为码、零 War3.exe 启动/attach、零运行期探针、零视觉判读）：①WS12 三 (l) 队队体级（沿留①闭合）＝泵 FUN_6f02eef0 全形（门 [DAT_6fbb82bc+0x3c]==0→纪元钟切量子循环 while(0x6fbb82d4<dt) 三壳逐轮走查传 &0x6fbb82d4→尾段门 DAT_6fbb81d4<=dt 三壳单轮走查传 &dt；WS10 双趟=泵内两调用段；callers=[FUN_6f1c1f20 会话编排/281330/2c3160 装载核/34d3d0 AsyncIdle handler]）＋三中继壳=ECX 透传微壳（0x6f0325c0→walker 6f036e70 族1/0x6f032600→6f036fb0 族2/0x6f0325e0→6f036f10 族3——事实W 对合）＋walker 三族体级 52 条同构（机械对拍三体逐字节相等）：暂停位门 [族+0x4c]bit0→FUN_6f0529d0 软加→推进支门 [族+0x48]<=cand（真跨纪元才走＝R226 供给修正引擎形直接印证）→推进支 [族+0x40]←[族+0x48] 值源快照+弹环+重臂族→尾钟=cand+无条件弹环＋|值源|<DAT_6fb59470 保护支 DAT_6fbb81d4＋弹环/重臂对（族1=6f035100/6f034f90 族2=6f0351a0/6f035010 族3=6f035150/6f034fd0）＋弹环三族体级（while(count>1∧堆首due≤钟)：堆弹核→钟←节点due→清bit17→fire→重读count；尾钟恢复快照）＋堆弹核 FUN_6f0321e0 全形（1 基堆 count@[队列+0x1c]+FUN_6f035ba0 计数减+sift-down due 相等才序号 tie-break）＋重插臂 FUN_6f0364c0/0f036530（due'=软加(t')→flags=(~0x10000)|0x20000→sift-up 6f032700/0327b0——事实W 逐项对合）；②WS13 重建冲刷执行域定谳（沿留②闭合）＝重建体 FUN_6f035f30 全形（param_1==0 全量支 RTTI 三类型名重注册 AGILE_TYPE_RELATIONSHIP/DESCENDANTS/DATA／else 支遍历 [mgr+0x18] 链清 [节点+0x6c]（vt+0x10 调）＋每 8 节点或 63ms GetTickCount 喂回调→FUN_6f107dc0→五趟对冲刷：清族2 主/伴位旗 [+0x60]/[+0xb4]→族2 壳(&DAT_6fb593cc)→族2 弹环 ×2＋清族3 主/伴位旗 [+0x108]/[+0x15c]→族3 壳→族3 弹环 ×2＋族1 两队堆级释放（[mgr+0x40]/[+0x44]→6f035100 弹环+6f0353d0+vt 槽0(1)；族1 零 (l) 壳走查）→Ipse mgr 销毁（FUN_6f105930+Ordinal_403 delete）+DAT_6fbc5fb0/DAT_6fbe40a4=0→[mgr+0x34] delete→尾 FUN_6f031ce0 写站（else 支）／AgileAgentQuery 数组清理+memset（全量支））＋冲刷序修正 WS10 记法（双趟=每族主队槽+伴队槽各一趟；Ipse mgr 四位旗偏移律=队列槽偏移+0x4c=bit0 位旗）＋冲刷时机 callers=[0x6f02e180/FUN_6f02fcf0 会话切换体（在档）/0x6f030ac0]（前两者沿留）；③WS14 族2/3 vt48 comp 入队链（沿留③闭合）＝CBhPoBehavior ctor 0x6f0fbc20 纯 vtable 写＋xrefs=[] 全谱零引用（与 WS8 ret4 空桩两负互证闭网＝空桩 comp 从不实例化）＋CBhPoProjectile ctor 0x6f0fbc40 字段初装全形（0x58/0x5c/0x60/0x74/0x78=DAT_6fbb81d4 读值——事实V「零元」记法转录差异）＋comp 节点池分配站两枚（FUN_6f0fd450：池 +0x14 空闲链空→FUN_6f04d150(0,RTTI 名,−2)→就地 0x6f0fbc40 构造/非空弹头复用；节点填 param 对+tag 双 dword 0x3e202062/0x3e70726a；池计数 +0x18/+0x1c；FUN_6f101380 同形带参变体返回 node+4——与条目池 FUN_6f0fa290 同模板）＋订阅句柄获取底座 FUN_6f037ca0 全形（出参清零→目标 vt+0x1c 虚调→FUN_6f02fbf0 门→引用计数对→写回；callers=[FUN_6f043700/0x6f0437e0 TimerStart 自订阅]）＋入队链闭合（池站分配→条目构造→选队 FUN_6f1064a0 bit31 选槽（事实W）→入堆）；④E-0267b 未决③注册侧写方闭合＝RegionAddRect/ClearRect native 体（region 句柄 FUN_6f1d12d0→ECX/rect 句柄 FUN_6f1d0790→拷 [rect+0x24..0x30] 四 float→FUN_6f042b10(&RECT,1/0)）→FUN_6f042b10（读 [region+0x20] 句柄＋mgr=DAT_6fbb82bc +0x6c/0x70 基准 cell 四读+clamp 公式组原式登记→FUN_6f041c60 出参格区间→FUN_6f0fa0c0 逐格）→FUN_6f041c60（世界→格域四读+右/下边+1=「max+1 闭区间」对合）→FUN_6f0fa0c0（空间 mgr 视窗钳制+双循环 FUN_6f0fa140 flag 0x1000000=enter 位）＋句柄写站闭合（CreateRegion 0x6f1de660→FUN_6f1012b0(1)→vt+0x1c→vt+0x60(slot24)=FUN_6f042790：FUN_6f037350() 'lga+' 对象解析 [obj+0xc]==0x2b61676c 门→FUN_6f108280→FUN_6f0f96d0('lga+',0)→[region+0x20]=句柄；工厂 puVar2[8]=0 初值坐实）＋释放镜像补门序（slot13 析构→FUN_6f0fa240 [条目+0x40]&0x10000000 清才格清除→摘链→复检）＋网格句柄=条目对象本体（CSiRequest<CProximityMap> 池 FUN_6f0fa290 与 comp 池同模板）；⑤WS15 勘正候选核（沿留⑤——零 crates/ 触碰）＝drive.rs 三处注记现态实读（world_entry/drive.rs:688 行走链时钟（FUN_6f036fb0）／world_runtime.rs:114 motion_exec 档 walker 6f036fb0+派发门 6f037140 内部混搭坐实旧读法／world_runtime.rs:187 motion_walk 档 walker FUN_6f036fb0）＋机械依据（事实W 选队=类型#1＋事实V 运动 comp=CBhPoProjectile→运动域=族3 walker=0x6f036f10；WS12 复钉）＝勘正候选坐实归 E-0250 域写码窗消费改注（e0250.md 消费注记八登记）。探针 probe_e0231ws12_static（摘要 sha256=2b3ee3b2…）＋probe_e0267b_region_static（sha256=2086cbd1…）双跑同哈希；验证（定向；全量未跑〔多窗口令〕）＝两探针 --write/--check 双跑同哈希全绿（纯取证窗零测试面）；行尾守恒（e0231 纯 CRLF 1566→1602／e0250 纯 LF 1349→1353／e0267 纯 CRLF 158→164／台账纯 LF 3998→4007／任务记录纯 LF 新件）；号位史=开工实读台账末节 R228（GAME-TICK-W 已落库）顺延预取 R229；CAMPAIGN-W（班中先落库）已保号 R229——本窗让号改 R230（先落保号惯例，R228 让号先例）；登记面=docs/evidence/e0231.md（认领块+增补 WS12–WS15）＋docs/evidence/e0250.md（消费注记八）＋docs/evidence/e0267.md（增补 b）＋evidence/raw/ 六件＋evidence/parsers/ 两探针＋evidence/summaries/ 两摘要＋台账本节＋docs/tracks/tr-battle.md 前沿行＋任务记录 .zcode/plans/wsim-ev4-20261210.md；沿留移交=重建体 callers 0x6f02e180/0x6f030ac0 体未开／FUN_6f042b10 clamp 公式组逐位展开（mgr+0x6c/0x70 基准 cell 语义——手抄公式须机械对拍纪律适用）／FUN_6f0f96d0/0x6f108280 体未开／comp 池 tag 双 dword 消费面／重臂族 6f034f90/034fd0/035010 体未逐／订阅底座 vt+0x1c 槽逐类实现／三 (l) 队产品承载建模＝写码窗消费面（缺席登记 Pending 维持）；文件域=证据档三件+raw/parsers/summaries+台账+tr-battle+任务记录；零 crates/、零 menuflow、零 camstate/font/glue、零 e0323/e0313/e0294 系、零 dist/.local 入仓面（探针工作区 .local/wsim-ev4/ 不入仓）、零 menu_resolution_*、零两份 loadchain-accept 任务记录；EVIDENCE.md/TRACKS.md 索引 token 归收班窗（R168/R174/R224 先例）

## R231（2026-12-11 WSIM-W2 对局线纯消费写码窗：WSIM-EV4（R230 dab3b9c7）WS12/WS13/WS14/E-0267b 定谳可落码面消费＋WS15 勘正执行（②站应用＋①③站相抵登记，详 e0250.md 消费注记九）＝①三 (l) 队产品承载建模（R228 缺席登记 Pending 消解）＝新 world_sim_sub/async_idle.rs（泵 FUN_6f02eef0 全形转录：门 [DAT_6fbb82bc+0x3c]==0→纪元钟切量子循环 while([0x6fbb82d4]<dt) 三壳逐轮走查（序 0x6f0325c0→0x6f032600→0x6f0325e0；壳 dt 实参=走查当时钟值——&0x6fbb82d4 透传形）→FUN_6f0528b0 读回=供给位（体未开沿留，推进量 None=结构化 Pending 止轮量子尾段同停）→尾段门 DAT_6fbb81d4(+0.0f cell)<=dt 三壳单轮传 &dt 主域；WS12_LANE_BODIES 三 (l) 队身份表（族1(l)=AGILE+0x44/族2(l)=Ipse+0x68/族3(l)=Ipse+0x110＋壳/walker/弹环/重臂对）＋堆弹核 FUN_6f0321e0/重插臂 6f0364c0·6f036530/软加 6f0529d0/容差 DAT_6fb59470 锚；走查力学=tick_consumers::TimerDomain 单源步进核复用（WS12 walker 三族 52 条同构＝零新步进实现；「推进支门 [族+0x48]<=cand 真跨纪元才走」＝R226 供给修正引擎形直接印证落档；门/暂停/值源/推进量=显式供给面——伴队 [队+0x48] 值未直钉沿留；内容注册面沿留＝无运行期生产方接线）；②重建冲刷执行域（R228 缺席登记消解）＝新 world_sim_sub/rebuild_flush.rs（REBUILD_FLUSH_PASSES 四趟站表=位旗清站（队槽+0x4c 律：0x60/0xb4/0x108/0x15c 对 0x14/0x68/0xbc/0x110）→走查壳→弹环（族2 两趟族2 体/族3 两趟族3 体；族1 走查壳 0x6f0325c0 零在趟表）＋族1 两队堆级释放（不走查壳：TimerDomain::ring_drain_at_local_clock 新堆级弹环=自身钟收割同源核＋FUN_6f0353d0 登记站＋堆销毁）＋Ipse mgr 销毁支（五队残余清空；族4 不在五趟对=不动沿留）＋callers=[0x6f02e180/0x6f02fcf0 会话切换体/0x6f030ac0]；冲刷 dt=&DAT_6fb593cc 固定 cell=供给位；[mgr+0x18] 链清/RTTI 重注册=登记面不建模）；③WS14 comp 入队链消费取舍＝登记面沿留（CBhPoBehavior xrefs 零引用对/comp 池 tag 双 dword 0x3e202062,0x3e70726a 消费面/订阅底座 FUN_6f037ca0——与 R226 PRODUCT_RETENTION_FACES 取舍一致零新建模）；④E-0267b 七站消费＝geom_region.rs RegionWriteChainStations 十四锚（RegionAddRect 0x6f1f2a00/ClearRect 0x6f1f2ab0/CreateRegion 0x6f1de660→句柄解析 6f1d12d0/6f1d0790→空间写核 6f042b10→格域 6f041c60→格网 6f0fa0c0/逐格 6f0fa140＋slot24 0x6f952a60=9027046f→6f042790/工厂 6f0426b0＋释放镜像 6f0425c0/6f0fa240〔门 [条目+0x40]&0x10000000〕＋CELL_FLAG_ENTER 0x1000000/FOURCC_LGA）＋RegionRectWriteRecord 写链审计（region_rect_log：add 趟旗 0x1000000/clear 趟 0＋视窗钳制标记＋触及数——格效果零变化 C7 契约面沿守；region_grid_bounds 档注升级=[mgr+0x54..0x60] 视窗钳制面对合；**clamp 公式组 0xfd000000/0xfd800000 原式登记未逐位展开＝沿留不转录**〔mgr+0x6c/0x70 基准 cell 语义未钉——手抄公式须机械对拍纪律适用〕；CProximityMap 条目对象=不建模登记面；blight 系现值核对=E-0267b 无 blight 相干面零改动）；⑤WS15 勘正执行＝②站 world_runtime.rs:114 walker tuple（6f036fb0/0351a0/035010→6f036f10/035150/034fd0——WS12 复钉+WS15 内部混搭判读）＋同因 comp 链站（motion_exec.rs/motion_chain.rs/motion_chain/drive.rs walker 钉→6f036f10＋motion_exec/queue.rs lane 身份注记〔实现转录基=增补三 6f036fb0 lane 模板 52 条同构〕）——**①③站（drive.rs:688/world_runtime.rs:187/motion_walk 系行走链时钟）勘正候选 0x6f036f10 与 E-0250 在档事实W#2（walker 6f036fb0↔mgr+0x14/+0x68）/事实AG（时钟头 mgr+0x14）/事实AH（C18 再锚定读时钟头 +0x40/+0x44）相抵**：行走链时钟=时钟头 lane（provider 锚帧同步 FUN_6f10d7e0 读 mgr+0x14/+0x68 钟），WS15 依据（事实W#1 comp 选队/事实V comp 类型）只覆盖 comp 派发域（mgr+0xbc/+0x110 族3）——不盲改＝①③站保留 6f036fb0 钉＋双 lane 注记落位（motion_walk.rs 时钟节/world_runtime.rs motion_walk 档/drive.rs:688）＋相抵登记未裁（e0250.md 消费注记九；裁决路径=取证窗核 FUN_6f10d7e0→FUN_6f108da0→walker 写站链或 E-0250 域窗复核）；泛注＝TIMER_FAMILY_PAIRS 行序注记补记（行序=TIMER-EV4 摘要步进核行序 walker 地址升序=族1/族3/族2/族4——行1=族3（035150/034fd0）/行2=族2（0351a0/035010），WS12 复钉；测试 h1 锁 join）＋world_events 七队列全景 (l) 三行/重建冲刷行承载位升级=async_idle/rebuild_flush（缺席登记消解；内容注册面与执行域接线仍 Pending 维持不伪造内容侧）＋GAME_TICK/ASYNC_IDLE 链文案联动；套件 battle_wsimsub_e0231 37→**44/44**（新 H 节七件：h0 双摘要 sha256 钉〔2b3ee3b2…dbc272/2086cbd1…48bd10 LF 归一双跑同哈希〕＋h1 lane 身份 const join＋h2 泵结构三支〔门关零走查/推进供给缺席 Pending 止轮/量子轮序+尾段〕＋h3 跨纪元推进支位级〔收割① epoch_044=0→重基计数+1→carry→收割②；pair 计数 (2,1)/(1,0)〕＋h4 冲刷五趟序＋h5 E-0267b 锚/审计〔96×64→12 格闭区间/add 旗/clear 旗/窗钳 2×2〕＋h6 勘正源码红线〔②站 tuple 在位＋旧 tuple 已消＋comp 链新钉＋①③站钉保留+注记指针〕）＋g1 断言联动（pano[1]/[3] 缺席登记→async_idle 承载位）；验证（定向；全量未跑〔多窗口令 2026-12-05〕；.local/run_test_temp.sh 隔离通道实际输出）＝battle_wsimsub_e0231 44/44＋同域 25 套件全绿（tick 系 tick_runtime 33/jass_tick_exec 40/trigger_journal 5/save_restore_p2 8/battle_state 11；world_entry 系 world_entry 10/entry_cmdqueue 5/world_entry_script 8/frame_host_gate 13/fxhost 27；motion 系 motion_truth 19/wire 6/mapdomain 11/walk 8/pathfind 9/chain 3/g_e0284 10/pathclose 19；geom 系 player_trig_geom 7/region_fire 5/blight_core 45；扩展安全 worldclock 13/worldstart 10/runtime_assembly 4/input_stamped_tickread 11/evidence_index_format 6）＋cargo check -p war3 --lib EXIT=0（1 告警=prmaps_patrol.rs erefs＝R228 落库既有件非本窗面）；班中修正实录＝H 节首跑三红＋复跑一红全为测试钉值自检（h1 match 漏 lane0 臂/h2 量子轮1·2 漏推 dt_arg=300→cand≥值源=推进支/h5 窗钳半开区间 2×2 误写 2×3/sanity 行拿重臂比对弹环笔误）——逐笔机械修正后全绿（自检红先核自己钉值先例）＋首跑 BUILD-FAIL 一笔（E0063 两处初值漏 gate_mgr_3c_open/E0425 漏导入/E0603 RectRecord 路径）当场修；rustfmt 触及 15 件幂等（rustfmt 后 44/44+check 复跑仍绿）＋行尾守恒逐件复核（CRLF 件 tick_consumers/mod 1058·anchors 450·world_runtime.rs 548 守恒；LF 件守恒；e0231 纯 CRLF 1602→1610/e0250 纯 LF 1353→1359/e0267 纯 CRLF 164→170 追加守恒）；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读；沿留移交＝泵量子推进站 FUN_6f0528b0 体/伴队值源 [队+0x48] 直钉/clamp 公式组逐位展开（mgr+0x6c/0x70 基准 cell）/FUN_6f0f96d0·FUN_6f108280 体/重建体 callers 0x6f02e180·0x6f030ac0 体/(l) 队内容注册面（什么订阅落伴队）与执行域接线（pump 模型未接 tick_runtime AsyncIdle 钩——内容侧 Pending 维持）/族4 冲刷侧处置/WS15 ①③站相抵裁决；任务记录 .zcode/plans/wsim-w2-20261211.md；文件域=world_sim_sub 两新件+mod.rs+tick_consumers 两件+world_runtime.rs+motion 六件+world_entry/drive.rs+geom_region.rs+world_events.rs+套件+证据档三件消费注记+台账本节+任务记录；他窗在途件（menuflow cornerseq/maplist/editbox＝外部菜单窗）零触碰零卷入；共享索引 EVIDENCE.md/TRACKS.md/tr-battle.md 归收班窗（R168/R174/R224/R230 先例）
## R232（2026-12-11 WSIM-EV5 对局线纯取证窗：WSIM-EV4（R230 dab3b9c7）沿留移交五面清账——div32 位门正名＋重建冲刷双宿主＋'lga+' 解析链六体＋tag 桩表＋重臂族同构；REA 七批 job（a/b/c/d/e/f/g；桥热免 open_binary，共享 spool rea-job.mjs）→raw 七件落 evidence/raw；零桥 capstone（桩表/重臂同构）；零 crates/ 行为码、零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准哈希动前 certutil 实跑一致 War3.exe 487622df…/Game.dll e04d1716…）：①WS16 FUN_6f042b10 rect→格域链 asm 级（E-0267b/WS13 沿留①）＝「clamp 公式组」**正名＝浮点位域除 32（指数减 5）＋下溢归零门**（E-0327 C7.4 分支形对合、本链无分支形；站 [0x6f042b3c,0x6f042b4e]）——四边 soft_sub FUN_6f0528b0（ecx=&dst,edx=&rect 边,栈=&mgr 域，TIMER-EV3 EM1 ABI 在档）＝rect 栈参 {+0 minY,+4 minX,+8 maxY,+0xc maxX}−**[mgr+0x6c]/[+0x70] X/Y 交替**（装载序 6c,70,6c,70 站 0x6f042b20/55/83/b0）→FUN_6f041c60（ECX=[entry+0x2c] 空间 mgr）每轴 floor(6f053a90)+trunc(6f052f30)→out={minY,minX,maxY+1,maxX+1}（**+1 站 0x6f041cbd/0x6f041cca＝C7.4/C7.5 站址精确对合**）→FUN_6f0fa0c0（flag=NEG/SBB/AND 0x1000000 站 0x6f042bfa..c01）；**mgr+0x6c/0x70 语义定谳＝地图矩形左下角世界坐标（格域换算基）**＝E-0250G Z1/§2.5/§2.6 命中即引（UAGILE_DATA 四角 Booty Bay −12544/−6400/12032/5888、写方恰两处 FUN_6f02f680 六站直写逃逸 0、provider [0,767]×[0,383]）零重证＋**IsPointInRegion 容器勘正候选（归 E-0327 域窗）**＝包装 FUN_6f1e8270（句柄解析 6f1d12d0→null 返 0→push y/x）CALL **0x6f042830**（旧记法 0x6f042840＝FUN_6f042830 SEH prologue 内部站 0x6f042840=PUSH EAX 伪影；容器体同款两轮门＋floor/trunc×2＋FUN_6f0f9550，emu 站 0x6f042879 精确重现、C7.1–C7.3 emu 结论不受影响）＋**逆变换互证** FUN_6f03d790（exp+5 门 `(-(exp!=0)&0x2800000)+v` ×32→软加 6f0529d0 mgr+0x70/0x6c→z=DAT_6fbb81d4＝E-0314 emu 对合＝maplocal×32+origin=world）＋**机械对拍 38 向量＋6 链锚**（probe S1；期望值全取自在档锚：门==f32/32 位型全域、bits<0x03000000 保守归零域〔±0/denormal/exp<6，0x03000000 边界=精确 2^−126〕、**±Inf/NaN 指数减 5 位型＝引擎真实退化形 Inf→0x7d000000/NaN 0x7fc00000→0x7d400000 消费窗不得当浮点除法建模**、逆门 exp≠0==×32、链锚 C7.4 3×2＋Booty Bay 0/768/384/767/383 全过＝edge−origin 操作数序反证）——②WS17 重建冲刷双宿主（沿留②）＝**FUN_6f02e180=AGILE_DATA 析构体**（138B：置 vftable→**FUN_6f035f30(0,0) 全量支**→[mgr+0x18]/[mgr+0x14] 两数组 Ordinal_403(RTTI 名 s___PAVAgileAgentQuery___6fb7a8c0/s___E_6fb7a8b4,−2) 释放→尾 6f02de50；callers=[0x6f02ec70=标量删除析构器，其 callers=[]＝vt 槽虚调零直接站]）＋**FUN_6f030ac0=增量冲刷壳**（21B：DAT_6fbb82bc!=0 门→**FUN_6f035f30(1,in_ECX) else 支**，ECX 透传回调上下文；callers=[FUN_6f1c1f20 会话编排拆除段——e0213 在档伪码 vt+0xd0 后序]）；**param_1 分派语义补全 0=全量/1=增量**（WS13 两支由两宿主调用形直接印证；第三宿主 FUN_6f02fcf0 在档不变；WS13「AgileAgentQuery 清理」由析构体两 Ordinal_403 站承载坐实）——③WS18 'lga+' 解析链六体（沿留③）＝FUN_6f037350=**DAT_6fbe40a8 双表句柄解析器全形**（{+0xc 正表,+0x1c 容量}/{+0x2c 负表,+0x3c 容量}，负句柄 bit31 清后索引，stride8 {哨兵,对象}，哨兵 −2/越界返 0，门 [obj+0x18]==EDX 类型校验——WS13 调用侧 [obj+0xc]=='lga+' 门=解析后再验）＋FUN_6f108280=[ECX+0x238] getter（4B；**callers 恰五站＝Agile 地图矩形写方 0x6f02f680〔E-0250G 写方读 [obj+0x238] 新边〕/slot24 站 0x6f042790/区域槽重排体 0x6f047290/0x6f10b490 代理 init〔双条目 +0x94/+0x98〕/跨格检测站 0x6f11c150〔E-0267 §4〕**）＋FUN_6f0f96d0=FUN_6f0f9680 包装＋**[entry+0x40]|=0x10000000**（可通知旗获取侧置位↔E-0267 检测站门旗/FUN_6f0fa240 释放侧检清闭环；callers=[0x6f042790,0x6f047290]）＋FUN_6f0f9680=CSiRequest 模板装填（+0x1c..+0x28=−1 rect 哨兵×4〔「条目 rect this+0x1c」对合〕/+0x2c=空间 mgr〔WS16 EBX 读站来源坐实〕/+0x30='lga+' 对象/+0x34..0x40=0）+池 FUN_6f0f8610(1)；callers=[6f0f96d0,6f10b490]）＋FUN_6f047290=**区域槽重排体**（callers=[0x6f046870,0x6f6360d0]/xrefs=[0x6f046930,0x6f63633c]：'lga+' 门→旧槽全走查 FUN_6f0fa240 释放镜像→扩容 FUN_6f046aa0 对齐+FUN_6f046f10→逐槽空/越界 FUN_6f0f96d0 重取→[条目+0x34]=(mask&0xffffff)|高字节|0x1000000）——④WS19 tag 键对消费面（沿留④；普查主体 E-0250G L9502–9518 命中即引 3+3 站＋非执行节零出现）＋**0x6f1004c0 定谳＝行为描述键对 setter 桩表成员（非函数）**＝[0x6f100400,0x6f100600) 窗 int3 分隔 **21 枚 15B 微桩**（c7 41 0c imm32/c7 41 10 imm32/c3，ECX=描述记录 +0xc/+0x10=键对）；0x6f1004c0 桩字节=c7410c 6220203e c74110 6a72703e c3；同表键族 'am^'/'ap^l'/'ac^l'/'ys^l'/'sil^'+'lcf`'/'dom^'+'mpf`'/'pro^'+'glf`' 等，伴键 0x6066636c/0x606c6b6c/0x6070696c＝E-0267 §4 标签白名单成员；resolve_containing_procedure=not_in_procedure（桩非函数；E-0250G census「fn=0x6f1004c0」勘正候选归 E-0250G 域窗＝应记桩非函数）——⑤WS20 重臂族四体（沿留⑤；TIMER-EV3 ④ 软减语义在档引）＝FUN_6f034f90（族1 已档）/6f034fd0（族3）/6f035010（族2）/6f035050（族4）**capstone 30 条指令流（含 ret）逐条相等 ISOMORPHIC_ALL=True**（体内跳转归一/call 保留解析目标）＋**唯一 call 同指 FUN_6f0528b0（软减）同位点**；体形四体全同＝count=[堆+0x20]>1 门→遍历 data[1..count)（[堆+0x10] 表 stride4）→node.due@[节点+4]←soft_sub(due,[堆+0x48] 值源)→尾 [堆+0x44]++（TIMER-EV3 EM2 位级 12.5→2.5/100→101 在档；data[0] 遗留槽零读零写在档）；语义=纪元跨后旧绝对域 due 整体减值源（300.0f）平移进新纪元域（TIMER-EV4 G1/R226 对合）。探针 evidence/parsers/probe_e0231ws16_static.py 214/214→摘要 evidence/summaries/e0231-ws16-static.txt 双跑同哈希 sha256=7f9477df0ee2aab3c020e893dc83a800ecb47e3091a9f84b4b4e22d116a39229（--write/--check CHECK OK；纯 LF）；机械对拍独立脚本 .local/wsim-ev5/clamp_mech.py 49/49＋rearm_iso.py ISOMORPHIC_ALL=True（本地工作区不入仓）。班中实录＝探针首跑 6+1 红全机械修正（桩第二 mov 编码 c74110 笔误/c3 位置/ret 计数口径/S0 错误响应跳过/asm3 归只 0x6f042830＋阈值域与 NaN/Inf 期望域精化＝机械对拍反推精化非实现产物）＋job C 一 call 按设计失败（procedure_callers 0x6f1004c0 invalid_request＝桩非函数的 job 层佐证）＋job E resolve_containing_procedure=not_in_procedure 定谳；查库先行命中三面（①E-0327 C7.4/C7.5＋E-0250G Z1/§2.5/§2.6＋E-0314 逆变换；④E-0250G 普查＋FUN_6f0fb380 体级链）零重证。号位史＝开工实读台账末节 R230（WSIM-EV4 dab3b9c7 已落库）顺延预取 R231；**班中 WSIM-W2（41ce2c17 对局线纯消费写码窗）先落库保号 R231——本窗让号改 R232**（先落保号惯例，R228/R230 让号先例；e0231/e0267/e0250/tr-battle 四处自引已联动改 R232，WSIM-W2 三档消费注记零交集核毕〔其消费 WS12/WS13＋WS15 勘正执行＝async_idle.rs/rebuild_flush.rs 新档，与本窗 WS16–WS20 面无重叠〕）。登记面＝docs/evidence/e0231.md（认领块＋增补 WS16–WS20，纯 CRLF）＋docs/evidence/e0267.md（增补 c，纯 CRLF）＋docs/evidence/e0250.md（对账注记，纯 LF）＋evidence/raw/ 七件＋evidence/jobs/ 七件（ws16-a…g）＋evidence/parsers/ 探针＋evidence/summaries/ 摘要＋台账本节（纯 LF 追加）＋docs/tracks/tr-battle.md 前沿行两处（L7 本窗行＋L48 前沿行 R225→R232 重写）＋任务记录 .zcode/plans/wsim-ev5-20261211.md；沿留移交＝FUN_6f0f8610/FUN_6f046aa0/6f046f10/0x6f046870/0x6f6360d0/FUN_6f10b490 体未开＋桩表 0x6f100600 以远续表＋R230 沿留原样（订阅底座 vt+0x1c 槽逐类/增量支喂回调逐站/FUN_6f0fa140 逐格写位级）＋消费面＝region 域产品接线（格域换算链＋句柄闭环）归写码窗、E-0250 域 walker 勘正消费维持（WSIM-W2 注记八已部分应用＋相抵登记在其档）；文件域如上＋EVIDENCE.md/TRACKS.md 索引 token 归收班窗（R168/R174/R224/R230 先例）；全量未跑（多窗口令 2026-12-05）
　　**R232 补令裁决（同班顺手核，WSIM-W2 R231 移交①③站相抵）**＝WS15 勘正候选只适用②站（motion_exec comp 派发域，WSIM-W2 已落 6f036f10/035150/034fd0）；**①站（drive.rs:688 行走链时钟）③站（world_runtime.rs:187 motion_walk）维持 FUN_6f036fb0 不勘正**——分界定谳：时钟头 lane（mgr+0x14/+0x68，行走链锚域）＝类型#2 walker 0x6f036fb0 域，请求队列 lane（mgr+0xbc/+0x110，comp 域）＝类型#1 walker 0x6f036f10 域（E-0250 事实W 类型表 L454–459＋构造布局 L461/事实AG L844 两类 lane 对象分立＋walker 写站链 FUN_6f10d7e0→FUN_6f108e40→FUN_6f108da0→head+0x40/+0x44〔增补 L481〕＋lane ABI 三方同构〔+0x48=300.0f〕四重独立对合，全在档零新 job）；候选过度扩展成因＝comp 选队位形 [comp+0x14] 与 provider 选队位形 [prov+0x14] 同位形异对象域混同；登记=e0250.md 消费注记十（①③站注记尾句「相抵＝登记」消解，注释级收口归消费窗）；零 crates/、零新 E-ID。

## R233（2026-12-11 WSIM-W3 对局线纯消费写码窗：WSIM-EV5（R232 4c1abb09）WS16–WS20 定谳可落码面消费——WS16 正名落注＋38 向量机械对拍＋WS17 双宿主分派＋WS18 链六体登记面＋WS19 桩表登记面＋WS20 旁证锚升级＋勘正候选核转两件；纯消费零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准哈希动前 certutil 实跑一致 War3.exe 487622df…/Game.dll e04d1716…）：①WS16（geom_region.rs）＝「clamp 公式组」正名落注（模块档沿留句升级＋ST_DIV32_GATE_BLOCK=0x6f042b3c 站窗起点/FN_EDGE_SOFT_SUB=0x6f0528b0/MGR_SINGLETON_SLOT=0x6fbb82bc/ORIGIN_SLOT_X/Y=0x6c/0x70＝地图矩形左下角世界坐标格域换算基定谳落注/CLAMP_CONST_A·B 正名注记）＋量化体注记按 FUN_6f042830 记（E-0327 旧记法 0x6f042840=SEH prologue 内部站——勘正候选核转 e0327.md 档尾）；产品量化面零行为改动（单源 flush_div32 位型逐位已在库——三副本〔flush_div32=geom_region P4 消费承载/clamp_bits=E-0284 G1 FUN_6f773bf0 直录/WS16 inline 站〕同位型各注其址、有意不合并）；**38 向量＋6 链锚机械对拍**＝套件 I1 节（期望=测试内独立 f32 除法/位钉不经产品代码：20 valid 门==f32/32 位型＋6 下溢归零域＋±0/0x03000000 边界/±Inf 0x7d000000·0xfd000000/NaN 0x7d400000 位钉〔不得当浮点除法建模〕＋mul32 逆门 grow_exp5 6+1〔E-0314 位型已在库〕＋C7.4 3×2＋Booty Bay 0/768/384/767/383 经产品 region_rect_cell_bounds/world_to_region_cell）＋clamp_bits 双承载位型恒等 join——②WS17（rebuild_flush.rs）＝双宿主站常量 FN_AGILE_DATA_DTOR=0x6f02e180（138B 全量支宿主）/FN_SCALAR_DELETING_DTOR=0x6f02ec70（vt 槽虚调零直接站）/FN_INCREMENTAL_FLUSH_SHELL=0x6f030ac0（21B 增量支宿主）/FN_SESSION_ORCHESTRATION_HOST=0x6f1c1f20＋REBUILD_PARAM_FULL=0/REBUILD_PARAM_INCREMENTAL=1 分派常量＋析构体 RTTI 释放名两 token＋REBUILD_FLUSH_CALLERS 注记升级「双宿主体已开」；冲刷执行域零改动——③WS18（geom_region.rs＋blight_core.rs）＝新 LgaResolveChainStations 链六体登记面（FN_HANDLE_RESOLVE=0x6f037350＋HANDLE_TABLE_SINGLETON=0x6fbe40a8 与 blight_core C-B25 同体同址零复制 const join/FN_SPACE_MGR_GETTER=0x6f108280＋GETTER_CALLERS 恰五站〔写方 0x6f02f680/slot24 0x6f042790=RegionWriteChainStations 同址/重排体 0x6f047290/代理 init 0x6f10b490/检测站 0x6f11c150=region_detect::FN_DETECT_STATION 同址〕/FN_NOTIFY_ACQUIRE=0x6f0f96d0＋NOTIFY_FLAG=0x10000000 闭环↔FN_SPACE_RELEASE 检清↔region_detect::obj_flags::NOTIFIABLE 同旗域 join/FN_CSI_REQUEST_FILL=0x6f0f9680＋池 0x6f0f8610＋rect −1 哨兵槽律 0x1c..0x28·mgr 0x2c·lga 0x30/FN_SLOT_REBUILD=0x6f047290＋callers 两站＋[条目+0x34] flag 律）＋FN_SPACE_RELEASE/FN_SLOT24_HANDLE_WRITE 档注升级（体已开/闭环落注）＋blight_core C-B25 注记＝WS18 全形对合现值核对逐项一致零改动；产品区域格效果零变化（BTreeSet 契约面沿守；句柄表/CSiRequest/条目对象=引擎容器域不建模登记面与 R231 CProximityMap 取舍一致）——④WS19（dispatch48.rs）＝桩表登记面（窗 [0x6f100400,0x6f100600)/21 枚/15B/STUB_0X6F1004C0_BYTES 15 字节钉逐位两 mov [ecx+K],imm32+ret/主键 TAG_KEY_PRIMARY=0x3e202062('b  >')/伴键 TAG_KEY_SECONDARY=0x3e70726a('jrp>')/键槽 [0xc,0x10]——**桩表成员非函数**登记；E-0250G census 候选=WSIM-EV5 R232 已核转 e0250.md 对账注记〔归 E-0250G 域窗〕本窗零重复）——⑤WS20（tick_consumers/anchors.rs）＝TIMER_FAMILY_PAIRS 注记 WS20 段（四体重臂列 ISOMORPHIC_ALL=True＋唯一 call 同指 FUN_6f0528b0 软减同位点＋体形四体全同 count 门/data[1..count) 遍历/due←soft_sub(due,[堆+0x48] 值源)/尾 [堆+0x44]++＋纪元平移语义＝**R226 EPOCH_WRAP_PERIOD 供给修正旁证锚升级**；表值零改动 g8 位钉 join 维持）。勘正候选核转两件＝E-0327 尾跳记法（本窗核转 e0327.md 档尾「勘正候选核转」节登记，候选待归属窗裁决、原行不改）/E-0250G census fn=0x6f1004c0（R232 已核转）。套件 battle_wsimsub_e0231 **44→50/50**（新 I 节六件：i0 双钉值＋摘要 9 token＋详情档 9 token/i1 38 向量＋6 链锚＋落注红线/i2 WS17 站值＋RTTI 名＋红线/i3 WS18 三向 const join＋五站＋槽律/i4 WS19 桩字节逐位解码＋字面 ('b  >','jrp>')/i5 WS20 族表恰四体＋红线；一次通过零红＋rustfmt 后复跑仍绿）＋同域 25 套件全绿（tick 系 tick_runtime 33/jass_tick_exec 40/trigger_journal 5/save_restore_p2 8/battle_state 11；world_entry 系 world_entry 10/entry_cmdqueue 5/world_entry_script 8/frame_host_gate 13/fxhost 27；motion 系 motion_truth 19/wire 6/mapdomain 11/walk 8/pathfind 9/chain 3/g_e0284 10/pathclose 19；geom 系 battle_player_trig_geom_e0327 7/region_fire 5/battle_blight_core_e0278 45；扩展安全 worldclock 13/worldstart 10/runtime_assembly 4/input_stamped_tickread 11/evidence_index_format 6——.local/run_test_temp.sh 隔离通道实际输出）＋cargo check -p war3 --lib EXIT=0（1 告警=prmaps_patrol.rs erefs＝R228 落库既有件非本窗面；班中一笔本窗新常量小写 x 命名告警当场改大写 X 后归零）；rustfmt 触及 6 件幂等＋行尾守恒逐件复核（LF 件 geom_region 537→674/rebuild_flush 153→194/dispatch48 87→124/套件 1901→2324 守恒追加；CRLF 件 blight_core 2256→2263/anchors 450→461 守恒）；查库先行零重证三面（位门单源承载 flush_div32/clamp_bits/grow_exp5 在库/E-0250G Z1＋E-0250 事实AA 原点域同源/blight_core C-B25 体级单源）；号位=开工实读台账末节 R232（WSIM-EV5 4c1abb09 已落库）顺延实取 R233；账目=docs/evidence/e0231.md 消费注记二（纯 CRLF 1662→1675）＋docs/evidence/e0327.md 勘正候选核转（纯 LF 176→182）＋docs/evidence/e0267.md 消费注记三（纯 CRLF 178→185）＋台账本节（纯 LF 追加；HEAD 基 blob 提交）＋任务记录 .zcode/plans/wsim-w3-20261211.md；他窗在途件零触碰零卷入（menuflow/render/fdf/font M＋e0339 系新件＝外部菜单窗；e0250.md 消费注记十＋台账 R232 补令裁决行 M＝WSIM-EV5 窗在途——台账本窗增量走 HEAD 基 blob 仅含 R233 节；EVIDENCE.md M＝收班窗）；共享索引 EVIDENCE.md/TRACKS.md/tr-battle.md 归收班窗（R168/R174/R224/R230/R232 先例）；沿留移交＝R232 原样（FUN_6f0f8610/FUN_6f046aa0/6f046f10/0x6f046870/0x6f6360d0/FUN_6f10b490 体未开＋桩表 0x6f100600 以远续表）＋R231 沿留原样（泵量子推进站 FUN_6f0528b0 体/伴队值源 [队+0x48] 直钉/(l) 队内容注册面与执行域接线）＋两勘正候选归属窗裁决（E-0327 归属窗/E-0250G 域窗）；全量未跑（多窗口令 2026-12-05）

## R234（2026-12-11 WSIM-EV6 对局线纯取证窗：WSIM-EV5（R232 4c1abb09）/WSIM-W3（R233 1bb812e9）沿留移交面清账——WS21 六体转录＋WS22 桩表续表收口＋WS23 软减体级与取舍＋WS24 ④链 readers 全景；REA 四批 job（h/i/j/k，桥热免 open_binary，共享 spool rea-job.mjs）→raw 四件落 evidence/raw；零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准哈希动前 certutil 实跑一致 War3.exe 487622df…/Game.dll e04d1716…；哨兵 clean）：①WS21 六体＝FUN_6f0f8610 池取原语（ret 0x4；ECX 出参/EDX ctx 透传/栈臂门，站 0x6f0f861b/0f861d/0f8624/0f8636/0f863c；池内层 FUN_6f0f92c0=**CIpse mgr+0x5d8**；FUN_6f0f8fe0 freelist [池+0x14] 弹出/FUN_6f04d150 新建 CPmRegion@NIpse＋FUN_6f0f8930 挂链＋借出/在用计数＋**对象默认特征字 obj+0x10='amp^'(0x5e706d61)/obj+0x14='rmp^'(0x5e706d72)**＝E-0250G 工厂 ('amp^','rmp^') 双键对臂（站 0x6f10210c）闭环；WS19 'b  >'/'jrp>'（FUN_6f0fd450）另一池键族分立）＋FUN_6f046aa0=**[1,64] 钳 po2 地板**（n>63→64/剥最低位循环/n==0→1；非上进）＋FUN_6f046f10=**CPmRegion* 槽数组重分配**（容器 {+0 容量,+4 计数,+8 指针,+0xc 内联单槽}；Ordinal_405 重分配/401 新建/403 释放；RTTI s__PAVCPmRegion_NIpse___6fb7b008 在钉＝区域槽表对象类定谳）＋FUN_6f046870=区域槽容器初始化体（尺寸对拷 +0x10/+0x14；po2 上进补差；memset 清槽；**param_5==0 门→FUN_6f047290 补挂**＝WS18 callers 反向承载坐实）＋FUN_6f6360d0=**CWidget 位置/区域宿主**（体内 "CWidget.cpp":0x215 分配串＝widget 侧宿主类属；param_2 字段推进链 +0x1c≠−99999.0 门等；懒建 in_ECX[0xd]==0 门→FUN_6f046870(3 槽 {0xc2,0x10,0xc})；重排按 [iVar5+100]&1 分支 FUN_6f047290(3:{0xc2,0x10,8}｜4:{0xc2,0x10,8,4})；移动尾 **WS16 位门第二实例**＝soft_sub(DAT_6fbb82bc+0x6c/0x70)→div32 门→trunc（站 0x6f636396/0x6f6363cf＋0x6f63619d）→**FUN_6f02f3f0(0,0,FUN_6f636960,&rect) 区域查询回调＝E-0267 域第二查询面入口**→e0267 增补 d 核转）＋FUN_6f10b490=CPoPos vt+0x0c 复位体 asm 级（FUN_6f10d6a0 锚同步前置；哨兵/零六写 e0250 L1032 现值核对一致零改动＋新面 [prov+0x88]=[[FUN_6f10bcc0(prov)]] 站 0x6f10b4ce/dd＋**请求描述符 {8 dword 零块,+0x20=0,+0x24=bit31?0xfffffffe:0xffffffff（TEST [prov+0x14]→CMOVNZ 站 0x6f10b4f7/0504）,+0x28=−1}**＋FUN_6f108190(ECX=**DAT_6fbc5fb0**)→FUN_6f0f9680→[prov+0x94] 站 0x6f10b535/FUN_6f108280=[CIpse+0x238]→FUN_6f0f9680→[prov+0x98] 站 0x6f10b551＋**仅第二条目 [条目+0x34]|=0x1000000（enter 位族旗，站 0x6f10b55a）**＝双请求面挂 CIpse 域）——②WS22 桩表续表收口＝续窗 [0x6f100600,0x6f100a00) 机械解码：**3 枚同键双写桩**（('amp^')²@0x6f100600/('nga^')²@0x6f100610/('fda^')²@0x6f100620——k1==k2 新形态，窗一 21 枚全异键对；'^'(0x5e) 尾主键族，E-0267 §4 标签伴键 0x60 尾族零新增）＝**桩表全域 [0x6f100400,0x6f100630) 共 24 枚收口**；表后 [0x6f100630,0x6f100670)=4 行 c20400cc 填充（ret 4 编码但 ABI 与 c3 尾不合＝形态未定名登记不造）；**0x6f100670 起＝CPoPos 系 vtable 槽 unlink 函数族**（0x40 步进×14 全体＋0x6f1009f0 截窗头；62B 同构体头 56578bf1e8＋尾 8b47148901ff4f18894f145f5ec3 字节钉、仅 e8 目标互异；在库锚 0x6f100970=CPoPos vt+0x04）＝桩表面收口——③WS23 软减体级＝FUN_6f0528b0/6f0529d0 **同算法族两独立体**（非字面共享体；产品 soft_addsub「共核」读法勘正候选注释级归消费窗；共享骨架＝符号幅值 2×尾数合成＋指数差移位 <−0xb7fffff/>0xb7fffff 早退＋FUN_6f052b50 规格化；**零捷径不对称**：sub=a 零域→−b 直取〔0−0=−0 位型 TIMER-EV3 emu 对合〕/b 零域→a，add=a 零域→b/b 零域→a）＋**callers 全普查 1358 站**（0x6f02e6de..0x6f8abae0；泵/GameTick 站 0x6f02ef61/WS16 四边站 0x6f042b31/b5f/b8d/bba＋容器 0x6f042869/898＋CWidget 站全落册＝「泵量子推进站」角色名体级闭合）＋**div32 内联族普查**＝'05000080fd' 首页 100 站未穷尽（search_bytes cursor 续跑）＝**WS16 位门普遍内联形**（产品 flush_div32/clamp_bits/E-0327 分支形同族认知升级；全域逐站不投＝面外）；**沿留取舍＝[队+0x48]=300.0f 直钉写站不放**（值/ABI 三方同构在档；写站归 CIpse 构造域〔0x6f105930=析构体在库、构造域未开〕）——④WS24 ④链全景＝**同位形坐实第三重**（FUN_6f1064a0 体级 `in_ECX+0xbc`/bit31→`in_ECX+0x110` ↔ FUN_6f108da0 e0250e 在档 `ecx+0x14`/`ecx+0x68`；同 test [arg+0x14] bit31、同 ECX=mgr 基址）＋**readers 全景域封闭**（FUN_6f108da0 恰 9 站全 prov lane 域＝0x6f108de0 选域+FUN_6f1095f0 合成臂/0x6f108e10/0x6f108e40〔唯一 caller=0x6f10d7e0 坐实〕/0x6f109e40 排队体〔旧条目 |=0x10000→钳 eps→[lane+0x50]++→soft_add→FUN_6f10aa60→[prov+0x1c]〕/0x6f109ef0 撤销体〔旗 0x40000→FUN_6f10afe0/0x20000→FUN_6f10af80〕/0x6f10a480 重建体/0x6f10a830 第二槽排队体/0x6f11eb30+0x6f11f280 +0xbc 槽域变体；FUN_6f1064a0 恰 8 站全 comp 队列域＝0x6f1064c0 选队+FUN_6f109560 合成臂↔prov 同构/0x6f1064f0 快照喂入 [q+0x40]/[q+0x44]↔FUN_6f108e40 镜像/0x6f106520/0x6f11df40 排队体〔FUN_6f11e410↔FUN_6f10aa60〕/0x6f11e260 重建体〔FUN_6f11e1d0〕/0x6f11dfc0/0x6f11fba0/0x6f120130 在档）——**9∩8=∅＝R232 消费注记十「同位形异对象」域分界 readers 级闭合**；五对镜像逐对同构（选域/快照出参/快照喂插入/插入原语/排队-撤销-重建三臂；撤销旗 0x10000 条目+0x10 两侧一致）；FUN_6f10d7e0 callers 恰三（0x6f10cb20/0x6f10d6a0/0x6f10ea90）＝e0250 L481 调用站宿主定谳；bit31 写方＝e0250e 在档残余维持未取。探针 evidence/parsers/probe_e0231ev6_static.py 205/205→摘要 evidence/summaries/e0231-ev6-static.txt 双跑同哈希 sha256=592402b748abff65500ecfa650d49558fa9b7937b5ea0228c4fb475919bdf31d（--write 后复跑 exit 0；纯 LF）；班中实录＝探针首跑 3 红全机械修正（unlink 体尾偏移差一：+0x31→+0x30、体长 63→62B＝自身钉值核）后全绿＋e0250 增补九一笔地址笔误（0f11f280→0x6f11f280）当场修。查库先行命中零重证＝E-0250G 普查（0x6f6360d0 两读站/FUN_6f10b490 vt+0x0c/工厂臂 0x6f10210c）＋e0250 L1032/L1060（哨兵六写）＋e0250e-bodies-asm（④链四体 asm）＋e0250 L305/tailchain L42（FUN_6f106520 快照+callers）＋TIMER-EV3（软减 emu/站）。号位＝开工实读台账末节 R233（WSIM-W3 1bb812e9 已落库）顺延实取 R234。登记面＝docs/evidence/e0231.md（认领块＋增补 WS21–WS24，纯 CRLF 1675→1720）＋docs/evidence/e0250.md（增补九，纯 LF 1377→1385）＋docs/evidence/e0267.md（增补 d，纯 CRLF 185→191）＋evidence/jobs/ 四件（ws16h-ev6a-bodies/ws16i-ev6b-stubext/ws16j-ev6c-anchorpan/ws16k-ev6d-panorama）＋evidence/raw/ 四件（out-20261211041347/041352/041355/041724）＋evidence/parsers/＋evidence/summaries/ 各一件＋docs/tracks/tr-battle.md（已取证行插入＋前沿行重写，纯 CRLF 57→58）＋台账本节（纯 LF 追加）＋任务记录 .zcode/plans/wsim-ev6-20261211.md；EVIDENCE.md/TRACKS.md 索引 token 归收班窗（R168/R174/R224/R230/R232 先例；索引表未动 evidence_index_format 无需跑）；沿留移交＝池内层 FUN_6f0f8930/FUN_6f04d150/FUN_6f108190 体＋CPmRegion vt+0x0c 逐类＋CWidget 槽参 {0xc2,0x10,…} 语义名＋FUN_6f636960/FUN_6f02f3f0 体（E-0267 域第二查询面）＋div32 族全域逐站（面外登记）＋[队+0x48] 直钉写站（CIpse 构造域）＋bit31 写方（e0250e 在档残余）＋R230/R232 沿留原样（订阅底座 vt+0x1c 逐类/增量支喂回调逐站/FUN_6f0fa140 逐格写位级）＋两勘正候选归属窗裁决维持（E-0327 尾跳/E-0250G census）；消费面＝池默认键对/请求描述符 bit31 域/双请求面（登记面不建模维持 R231 取舍）＋div32 族认知升级（产品 flush_div32 单源沿守）＋软减「共核」头注勘正候选（算法同构体分立，注释级归产品消费窗）；他窗在途件（cornerseq/maplist/layout/walk/widgets/e0223/e0315/e0339 系 M＝外部菜单窗）零触碰零卷入；全量未跑（多窗口令 2026-12-05）

## R235（2026-12-11 REGION-EVENT-W 对局线纯消费写码窗：region 域产品接线——E-0267 §4 检测站双道记录→enter/leave 事件→trigger 执行域全形接线；纯消费零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准哈希 sha256sum 实跑一致 War3.exe 487622df…/Game.dll e04d1716…；哨兵 clean；开工 HEAD 28c58cf4）

- **开工与号位**：台账末节实读＝R234（WSIM-EV6 已落库）→ 顺延实取 **R235**；任务书指定 HEAD `28c58cf4` 与实读一致；TR-BATTLE 前沿行「❷ 下一消费入口＝region 域产品接线（写码窗）」即本刀。
- **缺口实读（接线前）**：三件各自成文但互不连线——①检测链报告记录**不带派发接收方与 region 目标**（`DetectRecord` 仅 `{orp^,ucp`,tag,comp}`，而 §4 的虚调接收方在调用点 `[entry+0x30]`）；②`region_dispatch` 需调用方另行供给 region；③`emit_region_event` 全库零生产调用方（仅测试）＋火面缺两窗（槽 6 `ctx_event_key`、槽 4 `[evtReg+0x34]`→`GetTriggeringRegion`）。
- **消费落点**：新件 `script_runtime/tick_exec/region_wire.rs`＝`TickExecDomain::wire_region_detect`（逐记录四门链：槽8 白名单 `FUN_6f03a3b0`→槽6 路由 `FUN_6f042c20`→派发体 `FUN_6f0425e0/2630`→火面 `emit_region_event`；**道序＝引擎序 leave 道先、enter 道后**；四门失败＝`RegionWireSkip` 显式跳过不伪造）＋`region_detect_step`（检测站＋接线单入口，对应原版位置更新路径上的同一次同步链）＋五类型导出；`region_detect.rs`＝`DetectRecord.host`（调用点接收方，非记录字段）＋`ProximityMap::{bind_region,unbind_region,host_region}`（`[host+0x54]` 目标面＝未决⑥ 显式绑定，`region=0`＝空句柄面对合 §6 缺席即返）；`tick_exec/events.rs::emit_region_event`＝补槽 6 压窗（与死亡/物品/交互族同形）＋槽 4 压窗（`triggering_region`/`event_reg_present`＝E-0327 B9.1 读回源），两窗收口还原。
- **沿留边界**：provider 链门 `[comp+0xc]→[[+0x30]]≠0` 体未逐句→`RegionWireGates::provider_chain_bound` 显式；filter 门评价体（E-0211 增补P② 结构化停域）→`filter_eval` 显式；新格坐标量化体未档（E-0269 未决④邻域）→`new_cell` 仍为调用方显式输入（**本刀不自行量化**）；运动层分派逐边序（E-0250 沿留⑦）不改；白名单 15 tag 中 13 个无路由臂→`Routeless` 显式跳过。
- **验证**（定向；全量未跑〔多窗口令 2026-12-05〕）＝`region_event_wire_e0267` **5/5**（道序 leave→enter 与 `trace=21`／`GetTriggerUnit`、`GetTriggeringRegion=0x77` 读回／journal 四边序／四门跳过／一次跨格多 region 逐记录不串／首格 enter-only 与多格去重零道／中止报告零事件）＋`region_detect` 单测 **7/7**（新增接收方与绑定面一测）＋同域 `region_fire_e0267` 5/5、`battle_wsimsub_e0231` 50/50、`battle_player_trig_geom_e0327` 7/7 全绿；`cargo check -p war3 --lib` 零错。**既有红（非本窗）**＝`death_source_e0263` 编译错（`TriggerJournalOp` 三新变体 `FamilyDispatch`/`Family4Patrol`/`Family4PatrolRejected` 未覆盖——R228 GAME-TICK-W 遗留，`journal.rs`/该套件本窗零改动 `git diff HEAD` 皆空）；跑测期他窗在途件 `save/content.rs`（LMLOAD-SAVEDGAME-W）致 features 组合 lib 短暂不可编，如实记档。
- **账目**＝`docs/evidence/e0267.md` 消费注记四（纯追加）＋`docs/EVIDENCE.md` E-0267 开发列一处 token 更新（`已落码（检测链+火面+检测→事件接线）`）＋台账本节＋任务记录 `.zcode/plans/region-event-w-20261211.md`；`docs/TRACKS.md`/`docs/tracks/tr-battle.md` 前沿行归收班窗（R224/R227/R231/R234 先例）；他窗在途件（`save/content.rs`/`menuflow.rs`/`huffman/distributions.rs`/`render/lightning_strip.rs`/`fx_env/lightning.rs`/`glue/*`/`game_session/loadchain.rs`/`bin/game_client/main.rs`/`tests/*` 大批 M／`README.md`／`war3rs.ps1/sh`／`pack-gameclient-20261211.md`）零触碰零卷入。
## R236（2026-12-11 WSIM-W4 对局线纯消费写码窗：WSIM-EV6（R234 0c3f5cf3）WS21–WS24 定谳可落码面消费——①WS21 六体登记面/扩容对建模（新件 world_sim_sub/region_pool.rs）＋②WS22 桩表全域收口＋③WS23 软减体级取舍登记＋④WS24 readers 全景域封闭登记；纯消费零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准哈希动前 certutil 实跑一致 War3.exe 487622df…/Game.dll e04d1716…；哨兵 clean；开工 HEAD 13c3a7d5）

- **开工与号位**：台账末节实读＝R235（REGION-EVENT-W 58feda35 已落库）→ 顺延实取 **R236**；TR-BATTLE「已取证（battle R234…）」行即本刀输入面。查库对账＝WS21–WS24 无既有消费注记（档内仅 R233 消费注记二＝WS16–WS20）；R235 消费面（E-0267 region 接线）与本刀不重叠。查库命中即引零重证：E-0250G 工厂臂站 0x6f10210c/e0250 L1032 哨兵六写/e0250e-bodies-asm 9 条/blight_core C-B25/camstate tween_registry FUN_6f108da0 位形/motion_exec FUN_6f10d7e0 仿射写尾——注释级/const join 零复制。
- **消费落点（四面）**：①WS21＝新件 `crates/war3/src/world_runtime/world_sim_sub/region_pool.rs`——建模＝FUN_6f046aa0 [1,64] po2 地板（slot_capacity_po2_floor：n>63→64/剥最低位循环/n==0→1）＋FUN_6f046870 补差段（slot_capacity_align：raw 伪码 `(uVar1−param_3%uVar1)+param_3` 上进圆整）；登记面＝池取原语 FUN_6f0f8610（ret 0x4 ABI/站序五站/池上下文 FUN_6f0f92c0＝CIpse mgr+0x5d8/弹出 freelist+0x14/新建 FUN_6f04d150 CPmRegion@NIpse RTTI/挂链沿留站/借出在用计数/**默认特征字 obj+0x10='amp^'/obj+0x14='rmp^'＝E-0250G 工厂双键对臂闭环**）＋FUN_6f046f10 槽表（容器四槽布局/元素 RTTI/Ordinal_405/401/403）＋FUN_6f046870 容器初始化体（尺寸对拷 +0x10/+0x14；param_5==0 门→FUN_6f047290 补挂＝geom_region FN_SLOT_REBUILD 同址 join）＋FUN_6f6360d0 CWidget 位置/区域宿主（"CWidget.cpp":0x215/懒建 in_ECX[0xd]==0→3 槽 {0xc2,0x10,0xc}/重排 [iVar5+100]&1→{0xc2,0x10,8}｜{0xc2,0x10,8,4}〔槽参语义名沿留〕/−99999.0 门/**移动尾＝WS16 位门第二实例**（trunc 站对 0x6f636396/0x6f6363cf＋param_4 臂 0x6f63619d）→FUN_6f02f3f0(0,0,FUN_6f636960,&rect)＝E-0267 域第二查询面入口）＋FUN_6f10b490 CPoPos vt+0x0c 复位体（锚同步前置 0x6f10d6a0/prov+0x88 站对/请求描述符 {+0x20=0,+0x24=bit31?0xfffffffe:0xffffffff,+0x28=−1} 站对 0x6f10b4f7/0504/双请求 [prov+0x94]@0x6f10b535＋[CIpse+0x238]→[prov+0x98]@0x6f10b551/仅第二条目 |=0x1000000@0x6f10b55a/尾站 0x6f10b56a；描述符=引擎容器域不建模维持 R231 取舍）。②WS22＝dispatch48.rs WS22 节（全域窗 [0x6f100400,0x6f100630) 24 枚＝窗一 21 维持＋续窗 3；三同键双写桩 ('amp^')²/('nga^')²/('fda^')² 键值钉；'amp^'＝池默认特征字同 dword join、≠WS19 comp 池键＝两池键族分立 assert；表后填充 4×16B c20400cc 形态未定名登记不造；unlink 族 0x40 步进×14 头尾字节钉＋**体长 62B＝探针断言，摘要描述行「63B」＝消息串残留勘误候选**〔j2 双面同钉存证〕；0x6f1009f0 截窗头＝CPoPosCl vt+0x04 在库锚）。③WS23＝async_idle.rs WS23 节（FN_EPOCH_READBACK 注升级＝软减体级闭合/泵站 0x6f02ef61 在册；census 1358/0x6f02e6de..0x6f8abae0；**产品单源 soft_sub(0,0)=−0.0 位型 0x80000000 对拍绿**＝共核建模合法维持；div32 普遍内联 PAGE1=100 面外登记；REARM_SRC_048_DIRECT_PIN_NOT_RELEASED 取舍红线〔[队+0x48]=300.0f 直钉不放/写站归 CIpse 构造域〕；softfloat 头注「共核」勘误候选注释级登记＝math/ 非本窗文件域只登记不改）。④WS24＝geom_region.rs ProvCompReaderDomains（prov 选域 0x6f108da0 恰 9 站表＋comp 选队 0x6f1064a0 恰 8 站表〔摘要 S4 逐站序〕＋domains_disjoint 谓词＝9∩8=∅＋四显式镜像对＋出参形面〔第五对未钉逐站伙伴不造〕＋锚同步宿主 0x6f10d7e0 callers 恰三＋插入原语对/撤销旗 0x10000/钳 eps/快照喂入槽＋**队槽 const join＝prov 0x14/0x68、comp 0xbc/0x110＝rebuild_flush REBUILD_FLUSH_PASSES 槽位行测试锁**）；LgaResolveChainStations 三站注升级「体已开（WS21/R234）」。
- **验证**（定向；全量未跑〔多窗口令 2026-12-05〕；直跑＋.local/run_test_temp.sh 隔离通道实际输出——直跑 TEMP 根写盘 code 5 六套件＝2026-12-10 环境既知非代码红，隔离通道复跑全绿）＝`battle_wsimsub_e0231` **50→55/55**（J 节 j0 摘要/详情档双面 token＋双钉值/j1 WS21 六体＋扩容对独立对拍＋WS18 join/j2 WS22 收口＋62B/63B 双面存证/j3 WS23 零捷径位型产品对拍＋census＋取舍红线/j4 WS24 逐站序＋域封闭复数＋队槽 join；rustfmt 归一后复跑仍绿）＋同域 28 套件全绿（tick 系直跑＝tick_runtime 33/jass_tick_exec 40/trigger_journal 5/battle_state 11/battle_fx_env_e0313c 6；隔离＝world_entry 10/entry_cmdqueue 5/world_entry_script 8/frame_host_gate 13/fxhost 27/save_restore_p2 8＋motion_truth 19/wire 6/mapdomain 11/walk 8/pathfind 9/chain 3/g_e0284 10/pathclose 19＋battle_player_trig_geom_e0327 7/region_fire 5/region_event_wire_e0267 5/battle_blight_core_e0278 45＋worldclock 13/worldstart 10/runtime_assembly 4/input_stamped_tickread 11/evidence_index_format 6——合计 29 套件 412 测 0 红）；`cargo check -p war3 --lib` EXIT=0（1 告警＝prmaps_patrol erefs＝R228 既有件）；rustfmt 触及 6 件幂等＋行尾守恒逐件复核（六件全 i/lf w/lf）。班中两笔工艺红（heredoc 长追加截尾→Write 落盘＋python 原子拼接；bash 反引号命令替换吞 doc 锚→Edit 复原）既知坑族配方内收敛零残留。
- **账目**＝`docs/evidence/e0231.md` 消费注记三（纯追加，BLOBFILE 通道：HEAD blob＋本窗增量，blob==工作树 modulo EOL 核符）＋台账本节＋任务记录 `.zcode/plans/wsim-w4-20261211.md`；`docs/TRACKS.md`/`docs/tracks/tr-battle.md` 前沿行归收班窗（R224/R227/R231/R234 先例）；EVIDENCE.md 索引 token 归收班窗。他窗在途件（`bin/game_client/main.rs`/`game_session/load.rs`/`script_runtime/compiler.rs`/`compiler/stmt.rs`/`tests/game_session_e0212.rs`/`tests/jass_compiler_e0211.rs` M＝用户窗、`render/lightning_strip.rs`/`fx_env/lightning.rs`/`render_splat_strip_e0313.rs`＝世界渲染窗、`EVIDENCE.md`＝收班窗、tmp_dota_* 两探针＝用户窗未跟踪）零触碰零卷入。沿留移交＝池内层 FUN_6f0f8930/FUN_6f04d150/FUN_6f108190 体＋CPmRegion vt+0x0c 逐类＋CWidget 槽参语义名＋FUN_6f636960/FUN_6f02f3f0 体（E-0267 域）＋div32 族全域逐站（面外）＋[队+0x48] 直钉写站（CIpse 构造域）＋bit31 写方（e0250e 在档残余）＋softfloat 头注勘误候选归属窗＋R230/R232 沿留原样。
## R237（2026-12-11 WSIM-EV7 对局线纯取证窗：任务书①②对账定谳（R232/R233 已全量消费——零重复落码）＋R232/R234/R236 沿留移交池内层面清账——四体闭环＋CPmRegion vtable/句柄绑定闭环＋[CIpse+0x234] 读方族定性＋「挂链」记法勘正＋任务②产品承载只读审计；REA 四批 job（l/m/n/o；桥热免 open_binary，共享 spool rea-job.mjs）→raw 四件落 evidence/raw；零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准哈希动前 sha256sum 实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a；哨兵 clean）：①对账定谳（「任务书范围可能已被并行窗消费」纪律执行）＝任务书①（clamp 公式组逐位展开＋python f32 独立预推机械对拍＋mgr+0x6c/0x70 基准 cell 三方同源对合——触发点＝R231 geom_region.rs「原式登记未逐位展开＝沿留不转录〔手抄公式须机械对拍纪律〕」）**已被 R232 WS16（六指令位门逐位展开 `ECX=(v+0xfd000000)→XOR→EAX=(v+0xfd800000)→SAR 0x1f→NOT→AND` 站 [0x6f042b3c,0x6f042b4e]＋probe S1 38 向量＋6 链锚，期望值全取自在档锚）＋R233 消费注记二①（E-0250G Z1／E-0250 增补五事实AA／motion_convert 原点域三方同源显式登记＋套件 I1 独立 f32 位钉 38 向量不经产品代码）全量消费——零重复落码**；R231 触发点已消（geom_region.rs CLAMP_CONST_A/B 正名注记＋ST_DIV32_GATE_BLOCK 站窗常量在库，原式沿留句已由 R233 升级删除）；任务书②＝本窗只读审计执行：quantize_region_axis＝soft_sub→flush_div32→floor_bits→trunc_from_bits＝WS16 四站链逐站同形＋flush_div32（motion_cluster 单源）位型精确（wrapping_sub 0x03000000→借位翻号冲零→+0xFD800000＝e0250 勘误21 精确表述对合）＋X↔+0x6c/Y↔+0x70 配对＝I1 Booty Bay 锚在库＋max+1＝saturating_add(1) 承载（引擎站 0x6f041cbd/0x6f041cca）＝**零差确认**；**审计注记＝i32::MAX 格界极端角形差（trunc 出 0x7FFFFFFF 后 +1：引擎 `LEA ECX,[EDI+1]`/`INC ECX` 32 位回绕→0x80000000，产品 `saturating_add(1)` 钳制于 i32::MAX；实图不可达域；引擎侧软取整越界行为未取证沿留 E-0250 软取整域——缺口候选注释级归消费窗裁决，本窗零 crates/）**——②WS25 池内层（R232/R234/R236 沿留移交清账）＝FUN_6f0f8930＝**CPmRegion@NIpse 池对象构造体**（86B [0x6f0f8930,0x6f0f8986)；12 dword 存储＝vt@[+0x0]=NIpse::CPmRegion::vftable(0x6f960008，站 0x6f0f895c)＋+0x04..+0x10 清零＋+0x14/+0x18=−1 哨兵（站 0x6f0f894e/0x6f0f8955）＋+0x1c..+0x28 清零＋+0x34=0；**+0x2c/+0x30 两槽构造不清**＝与 FUN_6f0f8fe0 +0x8/+0xc 零清并读观察登记；**勘正候选＝WS21/R236「FUN_6f0f8930 挂链」系 caller 侧误读——本体系构造体非挂链体**；callers 恰二＝FUN_6f0f8fe0 借出新建支＋FUN_6f0fa2d0）＋FUN_6f0fa2d0＝**池取原语简形兄弟体**（72B [0x6f0fa2d0,0x6f0fa318)；freelist [池+0x14] 弹出/空则 FUN_6f04d150([EBP+8],s___AVCPmRegion_NIpse___6fb7e7f0,−2)→FUN_6f0f8930 构造→[池+0x18]++；**返回=分配基+0x4＝对象指针＝E-0115「节点+0 复用为空闲链域」对合**；失败哨兵 −4（0xfffffffc）→返 0；无特征字写无虚调＝FUN_6f0f8fe0 无附加变体；**callers=[]/xrefs=[]＝零引用孤儿体**〔疑遗留构建变体，零运行期进站证据〕）＋FUN_6f04d150＝**E-0017/E-0055/E-0115 在档命中即引零重证**（CDataAllocator::Allocate 全形＝Ordinal_401(count*size+4,tag,"CDataAllocator.cpp",0x98)＋空闲链/扩容＋可选 memset；池标签分配原语全库同族）——R232/R236 沿留「分配器体未开」实为查库缺口非证据空洞（菜单域早档在库，WSIM 域窗未做跨域 join，本窗补记）＋FUN_6f108190＝**[ECX+0x234] getter**（7B [0x6f108190,0x6f108197)；与 FUN_6f108280=[+0x238] 相邻槽对；**callers 恰 11＝[0x6f03f9c0..0x6f0413e0] 十函数族＋0x6f10b490＝Agile 空间查询域定性**：FUN_6f03f9c0 查询对象创建支〔DAT_6fbb82bc+0x5c/0x64/0x60 数组管理＋Ordinal_403(s__PAVAgileAgentQuery___6fb7a8c0,−2)〕/FUN_6f0413e0 查询矩形量化支〔in_ECX 四 float min/max 选择→soft_sub×4 mgr+0x6c/0x70 交替→div32 位门×4＝'05000080fd' 内联族在册成员〔R234 普遍内联形〕→FUN_6f052f30 trunc×4〕；全域逐体不投＝面外〔同 R234 div32 族取舍〕）——③**CPmRegion vftable@0x6f960008（COL@0x6fa70ccc）八槽落钉**＝[0x6f0faaa0/0x6f0f9eb0/0x6f0f8f20/0x6f0f90e0/0x6f0f9210/0x6f03a750/0x6f03a830/0x6f03a970]＋**vt+0x0c＝FUN_6f0f90e0＝9B 纯尾跳 thunk**（PUSH EBP/MOV EBP,ESP/POP EBP/JMP→FUN_6f1a76f0；E-0269 native 包装同款壳形）＝池臂虚调目标单类定谳（池 RTTI=CPmRegion@NIpse 单类，R232/R236「vt+0x0c 逐类」收口为此一槽）＋**FUN_6f1a76f0＝句柄绑定体**（153B [0x6f1a76f0,0x6f1a7789)；callers 恰 12＝句柄绑定共享体，池臂 thunk 为其一进站；ECX=绑对象/栈参=描述符；**[obj+0x14]=句柄槽/[obj+0x18]=序号槽**；描述符 **+0x24 请求键三分支**＝−2→FUN_6f1ae1c0(对象,1,−1)＋FUN_6f1a79b0 复登记支／−1→FUN_6f1ae1c0(对象,0,−1) 新句柄支／实值→FUN_6f1ae1c0(对象,0,h) 指定句柄支＋[描述符+0x28]≠−1→[obj+0x18]=[+0x28] 序号复用；零描述符/−1 键支尾＝序数计数器分配 DAT_6fbe40a8+0x50 正域/+0x54 负域递增＝句柄表单例新面槽）＝**WS21 FUN_6f10b490 请求描述符 {+0x24=bit31?0xfffffffe:0xffffffff,+0x28=−1} 语义闭环（描述符正是本绑定体的请求键域——WS21「引擎容器域不建模」登记面的消费语义面就此闭合）**——④工厂臂字节级（E-0250G 分派臂站 0x6f10210c 字节在钉）＝`CMP EAX,0x5e706d61('amp^')`(0x6f1020f6)→`JNE`(0x6f1020fb)→`CMP [ECX+4],0x5e706d72('rmp^')`(0x6f1020fd)→`JNE`(0x6f102104)→`PUSH EDX`（臂值透传，0x6f102106）→`MOV EDX,ECX`（上下文=描述对象，0x6f102107）→`LEA ECX,[EBP-4]`（出参槽，0x6f102109）→`CALL FUN_6f0f8610`（0x6f10210c，rel32=−0x9b01 探针独立解码对合）＝键对命中即取池对象并以调用方 EDX 为臂（臂≠0→vt+0x0c 句柄绑定）＝E-0250G 工厂双键对臂 WS21 闭环的字节级补钉。任务书③余量裁决＝全留（CWidget 槽参语义名＝CWidget 布局域／FUN_6f636960·FUN_6f02f3f0 体＝E-0267 域窗归属〔R235 已接区域接线〕／div32 族全域逐站＝R234 面外维持／[队+0x48] 直钉写站＝CIpse 构造域维持／bit31 写方＝e0250e 在档残余／订阅底座 vt+0x1c 逐类＋增量支喂回调逐站＋FUN_6f0fa140 逐格写位级＝R230 域沿留原样／桩表表后填充 4×16B＝R236 登记不造维持／softfloat 头注「共核」勘误候选＝归属窗）。探针 evidence/parsers/probe_e0231ev7_static.py **90/90**→摘要 evidence/summaries/e0231-ev7-static.txt 双跑同哈希 sha256=29646bd834a9d39e9a84ae61ab5c2af147be241fed74b620cbc39f3f478d457a（--write/--check CHECK OK；纯 LF）；班中实录＝首跑 2 红全自身钉值笔误（store_count 过滤器口径/vt 槽 4..7 手抄转置错）——以机械解码为准修正后全绿（自检红先核自己钉值先例）。查库先行命中零重证＝E-0017/E-0055/E-0115（FUN_6f04d150 全形）＋E-0115（节点+0 空闲链域）＋E-0269（纯尾跳壳形）＋R234（div32 内联族普遍形）＋R232/R233（WS16/消费注记二①）。号位＝开工实读台账末节 R236（WSIM-W4 926de675 已落库）顺延实取 R237；任务书号位预警「末节应 R233」已过时（班中 R234/R235/R236 已落库）＝对账核转纪律命中后转实取证面。登记面＝docs/evidence/e0231.md（认领块＋增补 WS25＋对账定谳＋沿留，纯 CRLF 1730→1758）＋evidence/raw/ 四件（out-20261211111221/111342/111436/111521）＋evidence/jobs/ 四件（ws16l-ev7a-poolinner/ws16m-ev7b-poolvt/ws16n-ev7c-vt0c-return/ws16o-ev7d-tailtarget）＋evidence/parsers/＋evidence/summaries/ 各一件＋docs/tracks/tr-battle.md（已取证行插入＋前沿行 R234→R237 重写，纯 CRLF 58→59）＋台账本节（纯 LF 追加）＋任务记录 .zcode/plans/wsim-ev7-20261211.md；EVIDENCE.md/TRACKS.md 索引 token 归收班窗（R168/R174/R224/R230/R232 先例；索引表未动 evidence_index_format 无需跑）；沿留移交＝FUN_6f1ae1c0（句柄分配原语）/FUN_6f1a79b0（−2 键复登记支）体（句柄域＝E-0267/E-0250G 交界）＋CPmRegion vt 余七槽体＋读方族十函数全域逐体（面外）＋[CIpse+0x234] 槽业务名＋池释放侧 freelist 回插体（FUN_6f0fa240 在档、回插站域未下钻）＋i32::MAX 格界极端角（消费窗裁决）＋R230/R232/R234 沿留原样；他窗在途件（bin/game_client/main.rs/game_session/load.rs/script_runtime/compiler 系/tests 三件＝用户窗、render/lightning 系＝世界渲染窗、EVIDENCE.md＝收班窗）零触碰零卷入；全量未跑（多窗口令 2026-12-05）
## R238（2026-12-11 WSIM-W5 对局线纯消费写码窗：WSIM-EV7（R237 6cbd2d76）WS25 定谳可落码面消费——①池内层登记面（新件 world_sim_sub/region_pool_inner.rs：CPmRegion@NIpse 构造体正名〔「挂链」勘正〕/池取简形孤儿体/分配器在档 join/[CIpse+0x234] getter 读方族/CPmRegion vftable 八槽·vt+0x0c thunk·句柄绑定体/工厂臂字节级）＋②i32::MAX 格界极端角注释级裁决（geom_region——分歧操作数位级不可达，行为零改动）＋③(l) 队内容注册面与执行域接线＝证据不闭合登记未决项零落码；纯消费零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准哈希动前 sha256sum 实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a；哨兵 clean；开工 HEAD 351d8467）

- **开工与号位**：台账末节实读＝R237（WSIM-EV7 6cbd2d76 已落库）→ 顺延实取 **R238**；TR-BATTLE「已取证（battle R237…）」行即本刀输入面。查库对账＝`docs/evidence/e0231.md` WS25（L1733–1758）**无既有消费注记**（档内消费注记止于三＝WSIM-W4 R236 WS21–WS24）＝正常消费写码窗（非 R218/R202 降级）；任务书避雷清单所列拆分窗在途件已于开工前落库（4e18558b/c14f99c8/26e21a33），与本刀零交集。任务书两处口径勘正（现读为准）＝落点实径 `world_runtime/world_sim_sub/`（任务书写 `src/world_sim_sub/`）与 `world_runtime/player_trig_geom/geom_region.rs`（任务书写「render/ 下」）；e0231.md/tr-battle.md「纯 CRLF」＝autocrlf 检出形口径（HEAD blob 纯 LF）。查库命中即引零重证：E-0017/E-0055/E-0115/E-0133（FUN_6f04d150＝CDataAllocator::Allocate 族）、E-0211 增补Z（FUN_6f03a170 同模板池取体——blight_core 在档 const join）、E-0269 §11（FUN_6f052f30 asm 全录）、E-0267（条目池 FUN_6f0fa290 标签）、WS18（CSiRequest 模板装填槽）。
- **消费落点（三面）**：①WS25＝新件 `crates/war3/src/world_runtime/world_sim_sub/region_pool_inner.rs`（纯登记面，引擎容器域不建模维持 R231/R233 取舍；独立成件不把 region_pool.rs 推过 500 行带）——建模＝零（W4 建模两函数 slot_capacity_po2_floor/slot_capacity_align 不受勘正影响，零改动）；登记面＝FUN_6f0f8930 **CPmRegion@NIpse 池对象构造体**（86B；vt@[+0x0]=0x6f960008 站 0x6f0f895c；−1 哨兵槽 +0x14/+0x18 站对 0x6f0f894e/0x6f0f8955；零清 9 槽逐站；+0x2c/+0x30 不清；12 存储；callers 恰二）——**「挂链」勘正按勘正落地**（R236 旧常量 `FN_POOL_LINK` 正名 `FN_POOL_OBJECT_CTOR`，const 重命名零行为）＋FUN_6f0fa2d0 池取简形兄弟体（72B；站表全钉；孤儿判据 callers/xrefs 双空）＋FUN_6f04d150 在档 join（CDataAllocator.cpp／行 0x98／count*size+4／tag −2＋同模板池取体族 join）＋FUN_6f108190＝[CIpse+0x234] getter（7B 两行全等；callers 恰 11 逐站序；读方族代表双体 0x6f03f9c0/0x6f0413e0＝Agile 空间查询域；R236 旧常量 `FN_REQUEST_MGR_RESOLVE` 正名 `FN_MGR_SLOT234_GETTER`，region_pool.rs 留 `PROXY_RESET_MGR234_GETTER` const join）＋CPmRegion vftable 八槽（COL 槽 0x6f960004→0x6fa70ccc）＋vt+0x0c＝FUN_6f0f90e0 纯尾跳 thunk（9B 四站）→FUN_6f1a76f0 句柄绑定体（153B；RET 0x4 恰四站／句柄分配调用恰三站／复登记单站；callers 恰 12 含池臂 thunk）＝WS21 复位体请求描述符 {+0x24,+0x28} 消费语义闭环（槽偏与键值 const join）＋工厂臂字节级（read_bytes 40B @0x6f1020ec 站表：CMP／JNE／CMP／JNE／PUSH EDX／MOV EDX,ECX／LEA／CALL rel32 −39681→0x6f0f8610，两 JNE 同指 0x6f102118）；`region_pool.rs` 注记升级（池弹出体／池新建＝分配器 join／工厂臂站／复位体描述符闭环／双请求面 getter 相邻槽对）。②i32::MAX 格界极端角**注释级裁决**（`geom_region.rs` region_rect_cell_bounds 落注，行为零改动）——引擎站 0x6f041cbd/0x6f041cca LEA [EDI+1]/INC 回绕 vs 产品 saturating_add(1) 钳制；**消费窗机械复核＝分歧操作数 0x7FFFFFFF 位级不可达**：上游 trunc_from_bits＝FUN_6f052f30 移位形（E-0269 asm 全录）像集不含 0x7FFFFFFF（移位≥1 支输出恒为 2^移位 倍数／移位=0 支 |m|<2^24／2^31 以下正侧最大输出 0x7FFFFF80）⇒ saturating_add(1) ≡ wrapping_add(1) 于本路径全体 f32 输入、钳制臂＝死臂；R237 注记「实图不可达域」收窄为「位级不可达」（勘正候选归取证窗）；沿留维持＝|v|≥2^31 溢出档 FUN_6f052f30 引擎向量未取证（R237 沿留）。③(l) 队内容注册面与执行域接线＝不落码（在档「非静态可闭面维持」＝证据不闭合，登记未决项）。**raw 对读补记候选三条**（归取证窗裁决）：(a) FUN_6f0fa2d0 分配失败支经站 0x6f0fa2f4 JZ 落共用尾 0x6f0fa30c——INC [池+0x18] 照走后返 0（ws16n asm＋伪码双证）；(b) FUN_6f1a79b0 单站 0x6f1a7720 双进站（−2 键支直落＋实值键支 [+0x28]==−1 经 0x6f1a773d 回跳；ws16o 双证）；(c) 读方族代表双体经 FUN_6f041860→FUN_6f041c60（＝区域写链 FN_WORLD_TO_CELL_BOUNDS 同址）出格区间写 [q+0x24..+0x30]。观察登记两笔（const join，语义归取证窗）：构造体 −1 哨兵槽 +0x14/+0x18＝句柄绑定体句柄槽/序号槽同槽；构造不清槽 +0x2c/+0x30＝WS18 CSiRequest 模板直写槽同偏。
- **验证**（定向；全量未跑〔多窗口令 2026-12-05〕；直跑＋`.local/run_test_temp.sh` 隔离通道实际输出）＝`battle_wsimsub_e0231` **55→62/62**（K 节 k0–k6 七件：k0 摘要/探针/raw 四件 sha256 钉＋token／k1 构造体 raw asm 逐行机械解码〔站/槽/值〕＋写集算术闭包＋callers 列表＋正名红线／k2 简形体站表＋孤儿双验＋失败支共用尾＋分配器四档 token＋同模板 join／k3 getter 两行全等＋callers 11 逐站序＋代表体伪码 token／k4 vftable·COL 小端解码＋thunk 四行＋绑定体站表＋callers 12＋描述符闭环 join／k5 工厂臂 40B 独立解码／k6 i32::MAX 裁决类分割穷举〔512 类×8197 采样产品核≡测试内独立参照＋端点精确核〕＋产品承载实值＋落注红线；班中自检红四笔全属测试件自身钉值——k0 摘要 token 抄全串〔摘要行＝探针 stn[:34] 截断形〕／k2 伪码 token 漏强转／k6 参照 u64 左移溢出／k6 div32 前像手算漏尾数进位——逐笔核自己钉值修正后全绿，产品面零改）＋同域回归 **27 套件 351 测 0 红**（直跑 11 套 193 测＝tick_runtime 33/jass_tick_exec 40/trigger_journal 5/battle_state 11/battle_player_trig_geom_e0327 7/region_fire_e0267 5/region_event_wire_e0267 5/battle_blight_core_e0278 45/worldclock 13/worldstart 10/motion_truth 19；隔离通道与重试 16 套 158 测＝runtime_assembly 4/input_stamped_tickread 11/motion_chain 3/battle_fx_env_e0313c 6/world_entry 10/entry_cmdqueue 5/world_entry_script 8/world_entry_frame_host_gate 13/world_entry_fxhost 27/save_restore_p2 8/motion_wire 6/motion_mapdomain 11/motion_walk 8/motion_pathfind 9/motion_g_e0284 10/motion_pathclose 19——三套直跑红＝临时容器写盘 code 5 环境既知、一套 LNK1104 重试即过，均非代码红）＋**在库先存红一件（非本窗）**＝`evidence_index_format` 5/1：E-0313 增补列单段 51 字超 50（`SPLAT-STRIP-EV7 前驱体·安装体·42槽·slot3归属·407B·4CC（12-11）`，提交 218ceacb 落库件，归世界渲染线/收班窗；本窗零触碰 EVIDENCE.md）；`cargo check -p war3 --lib` EXIT=0（1 告警＝prmaps_patrol.rs erefs＝R228 既有件；测试目标 21 告警全既有件、本窗新增 0）；rustfmt 触及 5 件幂等（`--config skip_children=true` 逐件，二跑 --check 零变）＋行尾守恒（五件全纯 LF）。本机旁证（不入库）＝`.local/wsim-w5/scan_trunc_image.py` 全 2^32 位模式穷举（输出 0x7FFFFFFF 0 个、饱和≠回绕 0 个）。
- **账目**＝`docs/evidence/e0231.md` 消费注记四（HEAD blob＋增量，BLOBFILE 通道）＋台账本节＋`docs/tracks/tr-battle.md` 前沿行 R237→R238（任务书明许）＋任务记录 `.zcode/plans/wsim-w5-20261211.md`；EVIDENCE.md 索引 token 归收班窗。他窗在途件（`audio/category.rs`／`glue/teamsetup.rs`／`menuflow/lan/teamsetup_ui*` 及未跟踪测试件）零触碰零卷入。沿留移交＝raw 对读补记候选三条与观察两笔（取证窗裁决）＋FUN_6f1ae1c0/FUN_6f1a79b0 体＋CPmRegion vt 余七槽＋读方族十函数全域逐体（面外）＋[CIpse+0x234] 业务名＋池释放侧 freelist 回插体＋两池类属对合＋溢出档 FUN_6f052f30 引擎向量＋(l) 队内容注册面与执行域接线（非静态可闭维持）＋R230/R232/R234 沿留原样。

## R239（2026-12-11 WSIM-EV8 对局线纯取证窗：WSIM-W5（R238 0ca10451）移交面清账——raw 对读补记候选三条升级定谳＋(l) 队注册面→执行域接线扩面取证＋落码闭合判定（不闭合维持、缺口收窄单族逐站面）；REA 五批 job→raw 五件；零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **对账**：开工实读台账末节 R238（WSIM-W5 0ca10451 刚落库）→顺延实取 R239；基准哈希动前 certutil 实跑一致（War3.exe 487622df…5e0f2／Game.dll e04d1716…0c3a）；EV7 四件既有 raw 哈希核对一致（ws16l 0942a82a…／ws16m a936a098…／ws16n c8e3e108…／ws16o a79a783f…）；查库命中即引零重证＝e0250 事实W（四类型全景/条目布局/C6 vt48 全式）/事实V/X、e0211 P①（族1 执行链全通）、dispatch48（comp 两类）、WS24（readers 17 站）、R65（软乘 0x6f0527e0）、E-0267（CSiRequest<CProximityMap> 池）、e0330（AI 域 0x6f043670 经族1 堆）。
- **WS26 三候选裁决（W5 补记候选→事实行）**：ⓐFUN_6f0fa2d0 分配失败支经站 0x6f0fa2f4 JZ 落共用尾 0x6f0fa30c——**三条出口（新建成功 0x2fb／freelist 弹出 fall-through／失败支）全递增 [池+0x18]＝池取请求总次数（不分成败）**；ⓑFUN_6f1a79b0 单站 0x6f1a7720 双进站＝−2 键支顺序直落＋实值键支 [描述符+0x28]==−1 经 0x6f1a773d JZ 0x6f1a771e 回跳，序号≠−1 走第三出口（[obj+0x18] 直写、跳过复登记）＝「序号槽无描述符指定时复登记」两支同形；ⓒ**FUN_6f041860＝四分量逐元素软乘原语**（120B；RET 0x4＝ECX 出参/EDX=a[]/栈=b[]；四站软乘 0x6f0527e0）——callers 恰 16＝**读方族十函数 10/10 全汇聚**＋prov/comp 域 6 站＝汇聚原语非分发站。
- **WS27 接线扩面（任务②）**：fire 三门 68B×3 等长 asm（族1 CALL [EAX+0xc]=vt 槽3／族2/3 CALL [EAX+0x48]=vt 槽18；对象槽 [entry+0x18]；三旗续订门逐位＝[entry+0x12] 低半取反判＋[entry+0x10] bit0 周期＋[entry+0x12] 高半取反判；出队=池 free 回插＝[队列+0x38] 头／[队列+0x3c] 计数−−／节点基=entry−4）＋**callers 封闭各恰 1=本族弹环**；堆级注册面封闭＝sift-up 三族核 callers 各恰 3（族1 **0x6f032650 新钉** 161B=[0x6f036450 重插臂/0x6f036490 新站/0x6f043670 AI 域在档 join]；族2/3 各=重插臂＋首入堆包装＋插入原语；首入堆包装 FUN_6f036500/0x6f036570＝写 due 键＋旗形 0x20000＋sift-up、callers 双空）；**prov 域条目类定谳＝CSiRequest<CPrRelation>**（FUN_6f10aa60 127B asm：池标签 PUSH 0x6fb7f040／[entry+0x18]=调用方栈0＝对象指针槽装填站／RET 0x14）＝三池模板族分立（CPrRelation／CProximityMap〔E-0267〕／CPrBehavior〔e0250〕）；执行域回注闭环 asm 级＝FUN_6f120440→FUN_6f11f9d0 prestep→FUN_6f1203a0（[comp+0x20]==0→FUN_6f11df40(零元 cell,**0x706a7e65**='e~jp' 小端独立解码)）；prov 排队体四要素（撤旗 0x10000／选域／[域+0x50]++／**[prov+0x4e] bit0→[entry+0x10]|=1 周期旗置位**＝fire 门第一旗对接）；候选排除＝0x6f10a010＝CSiDispatch<CProximityMap> s18 容器 dump 体（"[PrTg]/[PrRe]"）非执行域。
- **任务②落码闭合判定＝不闭合（维持 R231/W2 Pending），缺口收窄单族逐站面**：族1（CTriggerWar3 分发站→动作环，e0211 P①）／comp（dispatch48 两类＋FUN_6f120440 全式）／族4（直调 0x6f0fa680）执行域在档闭合＋本窗体级补钉；唯 prov 域（族2）[entry+0x18] 对象类谱系未逐＝prov 排队体九生产方（0x6f044dc0/0x6f045040 两跨界站＋0x6f10ad60/0x6f10c440/0x6f10c5b0/0x6f10d240/0x6f10db90/0x6f10e380/0x6f10e450 七站）逐站实参对象类＋0x6f036490 体（缺口2）归下一取证窗铺。
- **验证**：探针 evidence/parsers/probe_e0231ev8_static.py **56/56**（A 三候选复核／B fire 三门＋FUN_6f041860／C 注册面普查／D 新站定性／E dump 排除／F asm 钉值）→摘要 evidence/summaries/e0231-ev8-static.txt 双跑同哈希 sha256=a917803311b270b29f17c7da21bbcd275cf7e10eacae10593e9ce80fd36a5012（--write/--check CHECK OK）；班中自检红 1 笔＝D6 jz3 钉值写 TEST 行地址（核自己钉值修正）；全量未跑（多窗口令 2026-12-05）；纯取证零 crates 故 cargo check 不适用。raw 五件＝evidence/raw/out-2026121113{0422-fire-a-ph4h／0441-registry-b-x4ie／0739-registry2-c-clbr／0921-provobj-d-8itb／1118-provobj2-e-slpl}.json（sha256＝74d4671c…／c94b436d…／bc34828e…／f85595d1…／3cfd74c0…）；job 定义五件＝evidence/jobs/wsimev8-lanes-{fire-a／registry-b／registry2-c／provobj-d／provobj2-e}.json。
- **登记面**：e0231.md 增补 WS26/WS27＋沿留（本窗追加）；EVIDENCE.md 索引行未动（索引 token 归收班窗，R186/R189 先例；本窗文件域未授权该档）；tr-battle.md 前沿行更新；任务记录 .zcode/plans/wsim-ev8-20261211.md。零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 worktree；他窗在途件（e0313u 系＝SPLAT-STRIP-EV8 并行取证窗、glue/menuflow 系 M 件＝MENU-FOCUS8-W 等）零触碰零卷入。

## R240（2026-12-11 WSIM-EV8B 对局线纯取证窗（重开双窗增量窗）：WSIM-EV8 前窗 sess_315a61e6 暂停令待停但实际续跑先落 R239（60816c92 WS26/WS27 五 raw＋探针 56/56）后，本窗按「已清账降级＋增量登记」收口 R239 两缺口——缺口1 prov 排队体九生产方全谱定性＋缺口2 0x6f036490 孤儿体＋读方族汇聚普査收口（6f041c60 callers 恰19 前10=族全函／6f041940 族私有尾站）＋候选 b 体级勘正（FUN_6f1a79b0=序号补配体／FUN_6f1ae1c0=句柄分配原语两域表负域 OR 0x80000000 铸位）＋bit31 立即形写方双形全域零命中（判读候选升级=句柄域符号位）＋绑定体 callers 恰12 复钉＋任务②落码闭合判定升级=机制层静态闭合可达；REA 四批 job（ws16p/q/r/s，共享 spool rea-job.mjs 桥热免 open_binary）→raw 四件落 evidence/raw＋在库 R230/R237 raw 对读（ws16n/o/c-region）；对已清账项（候选 a/c 站级、fire 链）降级为双跑互证零重复取证；零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准哈希动前 sha256sum 实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a）

- **开工与号位/双窗对账**：任务书快照＝R238（WSIM-W5）；开工实读台账末节 R238 → 备号 R239；班中前窗五批 job（21:04-21:11）与本窗三批（21:12-21:17）同面并行落盘（前窗探针/摘要 21:16 出现在本窗会话内＝暂停令未生效活窗），前窗先落库 **R239（60816c92）** → 本窗实取 **R240**；本窗四 raw（ws16p/q/r/s）与前窗五 raw 互补（fire/callers 独立重复＝双跑互证；本窗独有＝①b 两体级＋①c 族私有尾站＋bit31 双形零＋注册宿主定性）；哨兵 clean；目标哈希核符。
- **缺口1 收口（R239 移交）**：prov 排队体九生产方逐站 decompile（ws16r 三＋ws16s 六）＝阈值分裂孪生对 6f10c440/6f10e450（DAT_6fb59478 门→mgr 内嵌静态道 0x6fbc5fcc/0x6fbc5fd4＝0x6fbc5fb0+0x1c/+0x24 算术对合＋旧条目周期旗置/清站）／包装 API 6f045040／'agl' 订阅宿主 6f044dc0（0x2b61676c 门＋vt+0x1c 底座→&DAT_6fb593bc）／刷新扇出 6f10ad60（0x200000 窗＋'beg^' 三键臂）／写 due 重排 6f10c5b0／'rel^' 键对臂孪生对 6f10d240/6f10db90（'beg^'→重排＋'sig^'→[域+0x78] 位合并＋计数清零→撤销体 6f109ef0）／距离监视 6f10e380（|soft_sub([obj+0x7c],零元)|≥DAT_6fb59470＋符号门＋钳 DAT_6fbb81e4）；九站全 (目标,0) 即时重排形、条目类=CSiRequest<CPrRelation>（R239 K1 对合）、[entry+0x18]=prov 道对象全谱。
- **缺口2 收口（R239 移交）**：0x6f036490＝族1 重插臂显式 due 孪生体（[p+4]=*param_2＋旗形 bit16 清/17 置＋0x6f032650 sift-up）；callers=[]＝零直接引用站（孤儿形，FUN_6f0fa2d0 同款判读）。
- **增量定谳**：①候选 b 体级勘正＝FUN_6f1a79b0 54B 序号补配体（句柄符号位选臂 +0x54/+0x50 计数器后置递增；R239 WS26ⓑ「复登记」读法勘正候选归消费窗注释级）＋FUN_6f1ae1c0 句柄分配原语（内嵌两域表 正{+0x40,+0x48}/负{+0x20,+0x44,+0x4c}；key=−1 自动 arg2 选域；负域返回 OR 0x80000000 站 0x6f1ae1e9/0x6f1ae222；−2 键支=负域自动句柄与 WS24 描述符律对合）；②候选 c 普查收口＝callers(6f041c60) 恰19（R230 c-region 复钉）前10恰族全函＋FUN_6f041940=族私有尾站（callers 恰=FAMILY10；rect 合法门→6f041e30→[0x6f041d60]）＋代表体管线序全形；③bit31 立即形双形全域零命中（OR 七形＋MOV 七形 .text 9,752,576B）＝铸位源=6f1ae1c0 OR 句柄符号位＋ctor −1 哨兵——判读候选升级=句柄域符号位（e0250 对账注记 R240 对接）；④绑定体 callers 恰12 复钉＋CBhPoProjectile vt+0x0c=0x6f11f730（复位域非绑定体）。
- **判定升级**：R239「不闭合（缺口1+缺口2）」→两缺口全收口→任务②「队内容注册面→执行域」接线＝**机制层静态闭合可达**（注册面九生产方＋选域句柄符号位链＋R239 注册面封闭＋执行域在档闭合）；余留=命名面（静态道业务名/'rel^''beg^''sig^' 键语义名归 E-0267 §4 域）不阻塞落码。
- **验证**（定向；全量未跑〔多窗口令 2026-12-05〕）：探针 evidence/parsers/probe_e0231ev8b_static.py **82/82**（§A raw 身份／§B 候选 a 双跑互证／§C 候选 b 站级+体级／§D 汇普收口／§E fire 链反向互证／§F 注册面 callers+宿主／§G bit31 双形零 14 式＋.text 覆盖证明／§H 缺口收口九站+孤儿／§I raw 钉值）→摘要 evidence/summaries/e0231-ev8b-static.txt --write/--check 双跑同哈希 sha256=d6b6ae0623e77549a712f63457d74b72ab828d5fac02fda7734a9d10987a5e97（纯 LF）；班中自检红 3 笔全自身钉值笔误（伪码括号/虚调行/无右括号三形）修正后全绿；前窗探针 probe_e0231ev8_static.py --check 复跑 CHECK OK（56/56）零触碰其产出。
- **账目**：docs/evidence/e0231.md 增补 WS28＋沿留（LF 追加）＋docs/evidence/e0250.md 对账注记（bit31 收窄，LF 追加）＋本节＋docs/tracks/tr-battle.md 前沿行 R239→R240＋已取证行（CRLF 守恒）＋任务记录 .zcode/plans/wsim-ev8b-20261211.md＋新件 evidence/jobs/ws16{p,q,r,s}-ev8*.json 四＋evidence/raw/out-2026121113{1253,1258,1655,2553}-ws16*.json 四＋探针/摘要两件；EVIDENCE.md 索引行未动＝索引 token 归收班窗（R186/R189/R224 先例）；并行窗在途件（splatstrip 系 crates M＋e0313 系＝世界渲染线；glue/menuflow 系＝菜单线）零触碰零卷入。沿留移交＝命名面三件＋臂内小体九件＋0x6f043670 与 6f036490 孤儿关系＋6f041e30/0x6f041d60 内层（本档 WS28 沿留节）。
## R241（2026-12-11 WSIM-W6 对局线纯消费写码窗：WSIM-EV8（R239 60816c92）WS26/WS27 定谳消费＋WSIM-EV8B（R240 63f2004b）增量消费——①三候选定谳落注（region_pool_inner.rs 注记升级＋R240 体级勘正「归消费窗注释级」落定）＋②(l) 队内容注册面→执行域接线落码（新件 world_sim_sub/request_queue.rs——R240 判定升级「机制层静态闭合可达」机制层闭合项消费）＋③任务书残件对账＝核转 EV8B 零重复；纯消费零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准哈希动前 certutil 实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a；哨兵 clean；开工 HEAD 60816c92）
---

---
- **开工对账/双窗核转**：任务书快照＝台账末节 R239；开工实读末节 R239 → 备号 R240；班中并行取证窗 WSIM-EV8B 落 R240（63f2004b，其四批 job ws16p/q/r/s＝任务书③所指「EV8 收班残件」真身）→ 本窗实取 R241；任务③按「范围已被并行窗消费」纪律核转＝本窗对四 raw 独立对读与 R240 登记面逐面双跑互证零重复登记；其行文「ws16s 2d107720」勘误候选（探针 §I PIN=7181c7ca 为准）归其窗；origin/main 合入 6b7f5a4a 哈希核符。
- **①落注**（region_pool_inner.rs）：候选块「raw 对读补记候选→定谳」升级（R239 WS26 三条＋R240 增量）＝ⓐ计数语义定谳（三出口全递增＝池取请求总次数不分成败）＋ⓑ序号补配体体级勘正落定（54B 八站表 b3/ba/c3/c9/cd/d8/db/e1＋正支计数写站 0x6f1a79de raw 在钉注记不增删站表；「序号计数器分配非表再登记」＝R240 归消费窗注释级本窗落定；常量名锚调用点语义）＋FN_HANDLE_ALLOC 体级新面（两域表/铸位站/内原语对/callers 恰一）＋ⓒFN_QUERY_SOFTMUL 120B（callers 恰 16＝族 10＋旁站 6）/QUERY_CELL_BOUNDS_CALLER_COUNT=19 全族直调/FN_QUERY_FAMILY_TAIL_GATE（族私有尾站）＋QUERY_FAMILY_TEN；沿留细一级＝内原语对与查询下发内层两级。
- **②落码**（新件 request_queue.rs＋mod.rs 挂接）：R239「不闭合」→R240「机制层静态闭合可达·命名面不阻塞」按定谳落码——条目/池槽布局（motion_dispatch E-0250 单源 join 零复制；word[+0x12]=旗高半算术位形）＋三族 fire 门站表（WS3_FIRE_CHAIN/WS12_LANE_BODIES/async_idle 同址 join 测试锁＋ws16q 弹环 callees 三族 pop core）＋fire 门三旗决策/池 free 尾段行为核（68B asm 机械转录；u32 回绕域同引擎 DEC）＋首入堆包装旗形（0xfffeffff/0x20000）＋族1 孤儿孪生体（FUN_6f036490 43B callers=[]）＋prov 九生产方注册形表＋阈值分裂门（IEEE ≤；NaN 沿留）＋排队体/插入原语/池模板/comp 镜像普查站面；执行域 join＝族1 CTriggerWar3 分发站（trigger_events）/族3 槽18 两类（dispatch48/motion_dispatch）/族4 直调（prmaps_patrol）；vt+0x0c=0x6f11f730 三源互证（ws16r read_bytes 小端独立解码＝dispatch48 VFT+0xc 槽址＝motion_dispatch COMP_VT_0C_RESET）；不承载＝命名面/臂内小体/tick 路钩接（文件域外）/运行期生产方（供给面显式同 async_idle 口径）。
- **验证**（定向；全量未跑〔多窗口令 2026-12-05〕）：battle_wsimsub_e0231 62→**76/76**（L 节 L0–L13；班中自检红 5 笔全自身钉值笔误修正后绿）＋同域 **26 套件 416 测 0 红**（隔离通道实际输出——target/ 内新链 exe 执行/写盘 code 5＋LNK1104 风暴＝环境既知非代码红）＋evidence_index_format 5/1＝在库先存红（E-0313 增补列 51 字超 50，R238 已录，归世界渲染线/收班窗）＋cargo check -p war3 --lib EXIT=0 零新告警＋--lib world_sim_sub 1/1＋rustfmt 四件幂等＋行尾守恒（触及件 LF；tr-battle CRLF 61/61）。
- **账目**：e0231.md 消费注记五（LF 追加档尾）＋台账 R241 节（LF 追加）＋tr-battle.md 前沿行 R240→R241 整行手术（CRLF 守恒；R240 已取证行已由 EV8B 落位不重复插）＋任务记录 `.zcode/plans/wsim-w6-20261211.md`；EVIDENCE.md 索引 token 归收班窗（R186/R189/R224 先例）；零 War3.exe 启动/attach、零视觉判读、零 worktree；他窗在途件（plan-sess_30216a08 未跟踪件等）零触碰零卷入；沿留移交＝消费注记五所列命名面/小体/钩接各件＋R239/R240 沿留原样。

## R242（2026-12-12 WSIM-EV9 对局线纯取证窗：WSIM-W6（R241 ee3d641b）沿留移交面清账——①臂内小体九件逐体取证＋②内层两件 FUN_6f041e30/0x6f041d60＋③0x6f043670 与 0x6f036490 孤儿关系定性＋④交叉站 0x6f11eb30·0x6f11f280 语义＋⑤句柄域内原语对 0x6f1ae160/0x6f1ae240 体级＋⑥命名面域界标注（归属 E-0267 §4 域不越界）；REA 四批 job（ws16t/u/v/w，共享 spool rea-job.mjs 桥热免 open_binary）→raw 四件落 evidence/raw＋在库 R240 ws16s 对读（6f036490 孪生对拍源零重证）；查库先行命中即引＝E-0240/E-0245/E-0247/E-0248/E-0308/E-0323/e0278/e0330/e0310 摘要零重证；零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准哈希动前 sha256sum 实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a）
---

---

- **①臂内九体**＝getter 三体字节全等（FUN_6f10d4a0/6f10e1d0/6f10e1c0 各 4B `MOV EAX,[ECX+0x40];RET`＝TARGET 槽 getter 三独立实例〔[obj+0x40]=臂1 目标域＝E-0247/crossnotify 对合〕；同形异址＝E-0250 软减族判读第三实例）＋FUN_6f10d5d0 整数差报发射体体级（132B；值变化门 param_1==[this+0x78] 站 0x6f10d5e6／报体满写窗 0x2C：+0='orp^'／+4='glf`'／+8='clf`'〔'`' 尾族＝E-0267 §4 同域〕／+0xc=this／+0x10=旧值／+0x14..0x20 零 MOVDQU／+0x24,+0x28=−1；直投 target->vt+0x20 站 0x6f10d628／走查 FUN_6f10d800 站 0x6f10d63f＝E-0240 join；E-0247/E-0248/E-0255 命中对合＋E-0247「36B 差报」记法勘正候选＝满写窗 0x2C；callers 恰4=[0x6f039900（E-0255 在档）,0x6f039940 int 写原语孪生新站,0x6f10d240 'gis^' 臂,0x6f10d670 新站]）＋FUN_6f10e2c0 float 写终端体级（98B；**新面=头部 FUN_6f10ea90 收敛提交前置** 站 0x6f10e2c8；软加核 0x6f0529d0＋钳 [+0x80,+0x84]（NaN 域=两 COMISS 均不命中写软加原值）＋FUN_6f10e820(&现值,&旧值,0) 差报尾站＝E-0240 join；E-0240/E-0248/E-0308 命中对合；callers 恰3=[0x6f03afb0（E-0248 在档）,0x6f03b0f0,0x6f10db90]）＋**FUN_6f10ea90＝live 值收敛提交体（新体）**（FUN_6f10d790 live 读→0x6f0527e0 软乘 rate→0x6f0529d0 软加→钳→[+0x78]→尾调 FUN_6f10d7e0＝E-0323 ⑹ 提交面 join 坐实＝WS24 d7e0 三 caller 之一；与 e9e0 头三站同算法形＝同族第三实例）＋FUN_6f10e9e0 量化体体级（175B；域门 COMISS 对 [下界,上界]→**NaN 入参 CF=1→出域支** *param_1=[0x6fbb81d0] BSS 槽（e0250 L328 零镜像留界同款）；软减 FUN_6f0528b0 站 0x6f10ea55 EDX=param_2 原值指针＋双栈推 &[+0x7c]/&[EBP+0xc]＝操作数序候选登记机械对拍前不定谳；尾 FUN_6f052af0 规格化；callers 恰1=[0x6f10e380]＝WS28 ⑧ 对合）＋'ler^'² 差报三分投（FUN_6f10af00 116B 自投体 this->vt+0x20 无空门 RET 0x8／FUN_6f10ace0 118B 臂2 [this+0x30] 空门 RET 0xc／FUN_6f10ade0 118B 臂1 [this+0x40]＝crossnotify「[[watcher+0x40]]->vt+0x20」精确对合＋**报+0x10=1**；**E-0247「+0xc=1/0」勘正候选＝1/0 位实在报+0x10（af00/ace0=0、ade0=1）、报+0xc=this 指针（ace0/ade0）**归 E-0247 域窗；callers=挂接原语对 6f10a920/a8d0＋e0278 摘链对 6f10af80/afe0＋刷新扇出 6f10ad60＋**新旁站对 0x6f10ac50/0x6f10ae60 三臂共有**）
- **②内层两件**＝FUN_6f041e30 视窗夹取→合法 rect 门→世代戳递增→逐格下发体（178B；四分量夹取 [域+0x54..0x60]＝E-0267b FUN_6f0fa0c0 同四槽；严格合法门 min_x<max_x∧min_y<max_y；**[域+0xb4]++＝E-0267b mgr+0xb4 双代标同源**；**写穿 [[in_ECX+0x20]+0x38]=世代＝E-0267 §4 [entry+0x38] 哨兵/世代域**；双循环逐格 FUN_6f041d60(域,[域+0x3c]×row+col,世代)；callees 恰[0x6f041d60]／callers 恰[0x6f041940] 族链封闭）＋FUN_6f041d60 逐格链走查＋世代推进＋漏报检体（200B；槽头表 [域+0x28]+idx×4 &0xffffff＝E-0267 §5 同布局／链基 [域+0x78] stride8＝§5 同布局／**高字节旗 0x2000000 墓碑跳过／0x1000000 enter 位＝§4 同旗域**；世代门 [条目+0x38]∉{本格世代,本代世代,−1}；**enter 位支＝FUN_6f041a60() 掩码合成 & [请求+0x44] | ([条目+0x40]>>0x1c)&1 可通知旗 bit28 ==0→FUN_6f041af0(&{条目,0},1) 漏报上报**→[条目+0x38]=世代；非 enter 支→本格世代；callees 恰[0x6f041a60,0x6f041af0]）＋新站对＝FUN_6f041a60 关注掩码合成体（[ECX+0x3f] nibble→0x10000<<n＋bit17→低 nibble 移位＋[+0x34]bit26/25→0x10000000/0x4000000 取反＋bit7→0x1000000 取反）＋FUN_6f041af0 stride8 追加表原语（容器 {+0xc,+0x14,+0x18,+0x1c}；FUN_6f1a7430 扩容；尾 FUN_6f041f40）
- **③孤儿关系定谳＝同族孪生对、非同体**：FUN_6f043670＝族1 堆首入包装体（127B；freelist [queue+0x38]／计数 [queue+0x3c]＝WS27 池槽形；**CSiRequest&lt;CAgentTimer,K&gt; 池标签 s___AV__CSiRequest_VCAgentTimer__K_6fb7a8e0＝池模板谱系+1 第四族**〔已知三族＝CProximityMap/CPrRelation/CPrBehavior〕；条目装填 {+0=0,+4=due=*param_4,+8=param_3,+0xc=queue,+0x10=0x20000 旗,+0x14=param_5,+0x18=param_1,+0x1c=*param_2}→FUN_6f032650 族1 sift-up→返条目；**callers 恰5=[0x6f042fc0,0x6f0430d0(StartCore),0x6f043260(排余段),0x6f0432c0,0x6f043b70(OnExpire)]＝e0330 G2 join（三站在档＋两新站）**）vs 0x6f036490＝显式 due 重插变体（在库 R240 ws16s 复钉零重证：43B；[param_1+4]=*param_2＋旗形 (flags&0xfffeffff)|0x20000＋FUN_6f032650；callers=[]）＝**0x20000 旗形+sift-up 同族两支；6f036490=零直接引用遗留构建变体候选第三实例**（FUN_6f0fa2d0 判读同款；与 WS27 三族重插臂平行＝族1 第四 sift-up 消费站无生产方挂接）
- **④交叉站**＝FUN_6f11f280 E-0323 增补⑹属性动画推进体在档命中即引零重证（选桶→entry+0x40 软加 delta→脏旗 0x10000→inc [entry+0x50]→FUN_6f10aa60 观察者登记）＋**FUN_6f11eb30＝prov 道 +0xbc 槽域重排队体体级新**（363B [0x6f11eb30,0x6f11ec9a]；callers=[]＝**纯虚槽进入形——E-0323「期刊化族」定位在档→非孤儿判定**〔与 6f036490 遗留候选区分〕；头部 FUN_6f10b7c0 锚同步（FUN_6f10d700＋7 连软加＋FUN_6f1a78c0×2→**[prov+0x94]/[+0x98] 双请求槽第二写站**＝WS21 复位体同槽族）→**九槽链式软加 [prov+0xc0..0xe0] stride4**（FUN_6f0527b0 头链 9 连＋尾段 2 连＝11 站）→FUN_6f04d4f0 计数读→drain 循环（FUN_6f1a78c0 逐项句柄解析→**FUN_6f11ee80 追加至 [prov+0x9c] provider 行为数组头容器**＝e0250 L743 命中 join）→选桶 FUN_6f108da0（ECX=[0x6fbc5fb0] mgr 单例，站 0x6f11ec00/07）→五连出参读→FUN_6f10aa60 重排队（站 0x6f11ec6a）→**周期旗 [条目+0x10]|=1 门**（站 0x6f11ec6f/75）→**[prov+0xbc]=条目**（站 0x6f11ec79；零支清零 0x6f11ec8a）＝WS24「+0xbc 槽域变体」写站坐实；RET 0x4）
- **⑤句柄原语对**＝FUN_6f1ae160 指定 key 占位写原语（86B；容量门 [域+0x1c]≤key→FUN_6f1080b0(&{−1,0},key−容量+1) 扩容→**[数据+key×8]=0xfffffffe 哨兵占位／[+4]=param_1 对象**→计数++→返 key）＋FUN_6f1ae240 空闲链游标自动分配原语（103B；游标==−1→FUN_6f1080b0(&{−2,0},1) 尾扩 1 槽返旧容量=新槽号；否则游标槽 [数据+游标×8]：**游标推进 *param_3=*slot（空闲链 next）＋slot[1]=对象＋slot[0]=−2 占位**→计数++→返游标；**callers 双双恰 [0x6f1ae1c0]＝分配原语私有**＝R240 对合）＋FUN_6f1080b0 句柄表 stride8 扩容填充原语新体（尾 FUN_6f1092a0＝与 FUN_6f041af0 同形族）
- **⑥命名面域界标注（归属 E-0267 §4 域不越界）**＝三键 LE 串形机械转写 **0x5e72656c='ler^'／0x5e736967='gis^'／0x5e626567='geb^'**——WS28 ⑥⑦「'rel^'/'beg^'/'sig^'」记法勘正候选＝dword 值序读法（e0310 摘要在档注释「tag 'ler^'」「tag 'gis^'」独立互证）；三键∈'^'(0x5e) 尾键族（WS22 桩表同族）**非 E-0267 §4 白名单 15 键成员**；E-0247 36B 差报 tag 'ler^'×2 同四cc join；语义名不取
- 探针 evidence/parsers/probe_e0231ev9_static.py **159/159**→摘要 evidence/summaries/e0231-ev9-static.txt 双跑同哈希 sha256=d2f37fcff9a1e63679725c1e49e8effd3f7b2eecfc6aa34289276f84161225a5（--write/--check CHECK OK；纯 LF）；班中自检红 12 笔全自身钉值笔误（B1 expect 第二行误用入口址〔RET 在体尾址+3〕／B2 TEST-JZ 站号写反／B2 +4 报头串手写倒序＝机械转写 'glf`'／C2/D1 join 针与档文不全等／asm-info 索引错位）——核自己钉值修正后全绿；raw 五件 PIN 行见探针 §0（ws16t out-20261211224031-ev9a-arms-x8h5／ws16u out-20261211224036-ev9b-inner-tjhe／ws16v out-20261211224040-ev9c-handle-xstn-kine／ws16w out-20261211224622-ev9d-asm-face-i7tz／在库 ws16s）
- 账目＝e0231.md 增补 WS29（LF 追加档尾 1826→1853 行）＋台账 R242 节（LF 追加）＋tr-battle.md 已取证行 R242 插入（CRLF 62 守恒；班中 Bash 内联反引号命令替换吃字一次＝fix 脚本修复核验零残留）＋任务记录 `.zcode/plans/wsim-ev9-20261212.md`；EVIDENCE.md 索引 token 归收班窗（R186/R189/R224 先例）；全量未跑（多窗口令 2026-12-05；纯取证窗零 crates 故 cargo check 不适用）；零 War3.exe 启动/attach、零视觉判读、零 worktree；他窗在途件（ERRATA-W 系 docs/evidence/e0108.md/e0325.md/EVIDENCE.md/tr-glue.md M＋plan-sess_30216a08 未跟踪件）零触碰零卷入；沿留移交＝WS29 沿留所列（0x6f039940 int 写原语孪生／0x6f10d670 新站／三臂共有双站 0x6f10ac50·0x6f10ae60／0x6f10dc00·0x6f10dff0／6f11eb30 param_1 对象身份／FUN_6f10d700／FUN_6f04d4c0·6f04d4f0 读原语族／软减四操作数形机械对拍／CAgentTimer 新站对 0x6f042fc0·0x6f0432c0／表拷贝尾站对 FUN_6f041f40·6f1092a0／FUN_6f1a7430 在档面未核／FUN_6f041a60 掩码语义名）＋R239/R240 沿留原样
## R243（2026-12-12 WSIM-W7 对局线纯消费写码窗：WSIM-EV9（R242 4754a829）WS29 增补面定谳消费——①臂内九件体级注记升级（request_queue.rs 新节「WS29 prov 臂内九件体级登记面」）＋②内层两件注记＋③句柄原语对注记（region_pool_inner.rs 体级收口）＋④勘误注记三件（e0247.md 勘误注记一＝「36B 差报」→满写窗 0x2C＋「+0xc=1/0」位位勘正；e0231.md 勘误注记一＝WS28 ⑥⑦三键 LE 值序读法 'ler^'/'gis^'/'geb^'）＋⑤R242 沿留新面登记不取证归下一取证窗；纯消费零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准哈希动前 sha256sum 实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a）
---

- **开工与号位**：台账末节实读＝R242（WSIM-EV9 4754a829 已落库）→顺延实取 **R243**；防重复对账＝R241 消费注记五「不承载＝沿留」面（臂内小体九件/内层两件/孤儿关系/交叉站/句柄原语对）本窗全额承接零重复（WS29 增补面未被任何消费窗触碰）；查库先行命中即引＝E-0231 WS29/R242＋E-0267 §4/§5（布局对合句）＋E-0323 ⑸⑹（读链/提交体 join）＋E-0240/E-0245/E-0247/E-0248/E-0250/E-0255/e0330 G2/e0310 摘要零重证。
- **消费落点**：①request_queue.rs 新节＝getter 三体字节全等（PROV_TARGET_GETTER_TRIPLE=[6f10d4a0,6f10e1d0,6f10e1c0] 4B MOV EAX,[ECX+0x40];RET＋读槽 0x40＋返回站三）＋整数差报发射体（FN_PROV_INT_EMITTER=6f10d5d0 132B＋值变化门/报头/直投/走查站＋**报体满写窗 PROV_REPORT_WINDOW_BYTES=0x2C**＋callers 恰4）＋float 写终端（FN_PROV_FLOAT_SETTER=6f10e2c0 98B 五站＋callers 恰3）＋live 值收敛提交体（FN_PROV_LIVE_COMMIT=6f10ea90＋尾调 PROV_LIVE_COMMIT_TAIL=6f10d7e0＝E-0323 ⑹ join＝同族第三实例）＋量化体（FN_PROV_QUANTIZER=6f10e9e0 175B＋出域支 [0x6fbb81d0]＋软减站＝操作数序候选登记不定谳＋callers 恰1）＋'ler^'² 三分投三体（af00 116B/ace0 118B/ade0 118B＋1/0 位站三＝报+0x10 0/0/1＋报+0xc=this 站对＋报基址 LEA 站三 `LEA EDX,[EBP-0x30]`＝满写窗机械锚＋三 callers 全表＋三臂共有旁站对 [0x6f10ac50,0x6f10ae60]）＋⑧孤儿关系定谳落注（FN_INSERT_WRAPPER_F1_ORPHAN 注＝同族孪生对非同体；6f043670=族1 堆首入包装＋CSiRequest&lt;CAgentTimer,K&gt; 第四池模板族＋callers 恰5＝e0330 G2 join；6f036490=重插变体遗留候选第三实例）＋⑨交叉站定谳落注（PROV_INSERT_CALLERS 注＝0x6f11f280 E-0323 ⑹ 命中即引；0x6f11eb30=prov 道 +0xbc 重排队体 363B 纯虚槽进入形非孤儿＋[prov+0xbc] 写站坐实）＋生产方表三键 LE 勘正落注（'ler^'/'geb^'/'gis^'，hex 不变）；②③region_pool_inner.rs＝FN_QUERY_DISPATCH_INNER 升体级（178B 视窗四槽 [域+0x54..0x60]=E-0267b 同四槽/世代戳 [域+0xb4]/写穿 [[in_ECX+0x20]+0x38]=世代＝E-0267 §4 同域）＋新 FN_QUERY_CELL_WALK（200B 槽头表 [域+0x28]/链基 [域+0x78] stride8＝E-0267 §5 同布局/墓碑 0x2000000/enter 位 0x1000000/漏报检）＋新 FN_QUERY_INTEREST_MASK/FN_QUERY_REPORT_APPEND＋FN_HANDLE_ALLOC_PROBE/AUTO 升体级（86B 指定 key 占位写/103B 空闲链游标自动分配；callers 恰 [0x6f1ae1c0] 私有）＋新 FN_HANDLE_TABLE_GROW（尾 FUN_6f1092a0＝表拷贝尾站对同形族）＋档头沿留两体未逐项划销（保形保留「R240 起沿留细一级」历史标记）；mod.rs 档头两模块行同步。
- **④勘误三件**（注释级零行为改动；勘误体例＝勘误条目＋勘误依据＋生效范围）：e0247.md 勘误注记一＝(a) 增补二「36B 差报」→三臂报体满写窗 0x2C（+0..+0x28 十一 dword；raw ws16w asm 全列表逐站机械解码——报基址 `LEA EDX,[EBP-0x30]`；d5d0 报体同 0x2C）＋(b)「+0xc=1/0」→1/0 位实在报+0x10（af00/ace0=0、ade0=1）、报+0xc=this 指针（ace0/ade0 写 ECX）；生效范围仅该句记法/位位读法，vt+0x20=差报接收槽/TARGET 槽/旗 0x2000/0x1000 主结论不变＋受影响产品注释清单两处（receive_damage.rs L48 附近/journal.rs L24 附近「36B 差报」——本窗零触碰归其域窗）；e0231.md 勘误注记一＝WS28 ⑥⑦三键记法 'rel^'/'beg^'/'sig^'→LE 值序读法 'ler^'/'gis^'/'geb^'（0x5e72656c/0x5e736967/0x5e626567，e0310 摘要独立互证；域界标注不变）。
- **⑤R242 沿留新面登记（不取证归下一取证窗）**：0x6f039940 int 写原语孪生/FUN_6f10d670 新站/三臂共有双站 0x6f10ac50·0x6f10ae60/FUN_6f10dc00·0x6f10dff0/软减四操作数形机械对拍/CAgentTimer 新站对 0x6f042fc0·0x6f0432c0/表拷贝尾站对 FUN_6f041f40·6f1092a0/FUN_6f1a7430 在档面未核/FUN_6f041a60 掩码语义名与 0x10000<<n 键域归属/FUN_6f11eb30 param_1 对象身份/FUN_6f10d700——request_queue.rs/region_pool_inner.rs 档头沿留节已登记。
- **验证**（定向；全量未跑〔多窗口令 2026-12-05〕）＝`battle_wsimsub_e0231` 76→**83/83**（M 节 m0–m6 七测全绿；班中自检红四笔全自身笔误——导入三重名 E0252/站址 parse 十进制形/this_slot 臂序索引错位/m6 旧记法残留检查过狠改行级勘正注判定——核自己修正后绿）＋同域 **26 件 423 测 0 红**（25 件经 `.local/wsim-w7/run_batch_iso.py` 深 TEMP 隔离通道 418 过＋entry_cmdqueue_e0231 单走 5/5）＋`cargo check -p war3 --lib` EXIT=0 零新警＋`--lib world_sim_sub` 1/1＋rustfmt 触及件二跑收敛幂等＋行尾守恒（触及件纯 LF；e0231 LF 1853→1870；e0247 CRLF 263→271；tr-battle CRLF 62 守恒）。
- **账目**＝e0231.md 消费注记六＋勘误注记一（LF 追加档尾 1853→1870 行＋验证行回填）＋e0247.md 勘误注记一（纯 CRLF 追加 263→271 行）＋台账本节（LF 追加）＋tr-battle.md 已消费行 R243 插入（CRLF 守恒）＋任务记录 `.zcode/plans/wsim-w7-20261212.md`（新件）；EVIDENCE.md 索引 token 归收班窗（R186/R189/R224/R242 先例）；他窗在途件（render 域 lightning_strip*/fx_env lightning/script_runtime tick_exec 系/world_runtime ai/menu_options_widgets 系＝用户窗 12dc7972 域；plan-sess_30216a08 未跟踪件）零触碰零卷入；沿留＝⑤清单＋R239/R240/R242 沿留原样。

## R244（2026-12-12 WSIM-EV10 对局线纯取证窗：W7（R243 dcd1beba）⑤注「R242 沿留新面登记不取证归下一取证窗」登记面七项清账——①0x6f039940 直写孪生＋0x6f10d670 XOR 翻转双微体＋②三臂旁站双体 0x6f10ac50·0x6f10ae60＋③0x6f10dc00 在档即引·0x6f10dff0＋df50/e9a0 两新体＋④软减四操作数形 emu 机械定谳＋⑤0x6f042fc0 在档即引·0x6f0432c0＋上游 6f043530＋⑥表尾站对字节全等·6f1a7430 体级核验＋⑦6f041a60 掩码合成全形 emu 直跑验证；REA 五批 job（ws17a–e，共享 spool rea-job.mjs 桥热免 open_binary）→raw 五件落 evidence/raw＋在库 R242 ws16w 对读（e9e0 尾链切片钉值源）＋emu 执行台 probe_e0231ev10_emu.py（共享台 uc_emu32.py 在仓件）；查库先行命中即引＝E-0169/E-0235/E-0240/E-0247/E-0250/E-0253/E-0254/E-0255/E-0267/E-0278/E-0310/E-0330/timerev3 摘要零重证；W7 勘误落定面（三键 LE/E-0247 记法两件）引用零重复；零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准哈希动前 sha256sum 实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a）
---

---

- **开工与号位**：任务书快照＝R242（WSIM-EV9）；开工实读台账末节 R242 → 备号 R243；班中 WSIM-W7 消费窗落库 **R243（dcd1beba）**→本窗顺延实取 **R244**；其⑤注「R242 沿留新面登记不取证归下一取证窗」＝本窗任务书①–⑦全谱逐项对合零漂移（0x6f039940/6f10d670/三臂双站/dc00·dff0/软减四操作数形/CAgentTimer 对/表尾站对/6f1a7430/6f041a60 掩码）＋两项任务书外（6f11eb30 param_1 对象身份/FUN_6f10d700）按沿留原样未动；W7 勘误落定面（本档勘误注记一三键 LE＋e0247.md 勘误注记一 36B→0x2C·+0xc→+0x10）引用零重复（本窗 le4 助手同式独立复验）；哨兵 clean。
- **任务①双微体**＝0x6f039940 24B＝`[ECX+0x78]` 直写原语（EDX=旧值→EAX=[EBP+0x8] 新值→直写→d5d0(旧值,0)→RET 0x4）＝**6f039900 同形异径孪生**（E-0255 L159 对合：6f039900 经 6f037350 句柄解析后写 [resolved+0x78]，6f039940=已解析对象直写省解析）；0x6f10d670 24B＝`[ECX+0x78]` XOR 翻转原语（旧值→^=栈参→d5d0→RET 0x4）；**双体 callers=[]＋REA xrefs=[]＋零桥 E8/E9 站=0＋dword 指针字=0＝零引用站＝遗留构建变体候选**（FUN_6f0fa2d0/6f036490 判读同款；与 6f11eb30 纯虚槽进入形区分＝后者有 E-0323 期刊化族宿主定位）。
- **任务②三臂旁站双体**＝0x6f10ac50 141B＝'gis^'(0x5e736967) 三臂通知分发体（当前项门 vt+0x10 虚调→置 bit23→旗门 bit10/8/9→af00/ace0/ade0 三臂投 'gis^'×[entry+0x1c]→撤销门 6f109ef0→清 bit23；进入形＝**1 直调站 0x6f11f510＋21 vtable 槽值**〔REA xrefs 恰 22；E-0250e 在档七槽全中＋十五新槽＝广泛虚槽非孤儿〕）；0x6f10ae60 121B＝'dne^'(0x5e656e64＝'^' 尾键族第四键新面) 三臂通知分发体（双目标空门→bit22 反相门→置 bit22→旗门 bit5/4/6→ade0/ace0/af00→bit20 撤销门→清 bit22；进入形＝**e0278 摘链对私有**〔callers=af80/afe0，体内站 afc7/b027〕）。
- **任务③dc00·dff0**＝0x6f10dc00＝FloatListener_OnChange 在档命中即引零重证（E-0247 事实三＋e0310 摘要 172B sha256=d71afea3…7458）；0x6f10dff0 134B＝ThresholdLis 收敛候选提交体（e1d0 getter→空门/[target+0x4f]bit0 门→撤销→d790 live 读→软乘 [target+0x7c]→软加 [target+0x78]→钳 [target+0x80,+0x84]→尾投 df50＝**头三站同算法形第四实例**；callers=[0x6f10e5b0,0x6f10e660] 两新站沿留）＋两新体＝FUN_6f10df50 147B＝'sil^'(0x5e6c6973)/'ltr`'(0x6072746c)×2 差报条件发射体（e9a0 阈值判定→0→距离监视 6f10e380〔R240 在档〕→1→撤销＋报 0x28 窗→[this+0x30]->vt+0x20 直投；callers=[dc00,dff0] 共享发射体）＋FUN_6f10e9a0 49B＝|value−零元|<[mgr+0x28] 阈值谓词（软减标准三参形＋abs 位＋SETA；[0x6fbc5fd8]=mgr+0x28 槽 vs R240 DAT_6fb59470 双阈值源并存沿留）；**'sil^'/'ltr`' 标签对＝E-0278 L1360 在档→NIpse::CPoReThresholdLis（0x6f960724）＝ThresholdLis provider 域 join**（E-0247 FloatListener 命名同域互证）。
- **任务④软减四操作数形机械定谳**（emu 执行台 probe_e0231ev10_emu.py 23/23；WS29 ⑤候选销案）：sub FUN_6f0528b0 ABI＝`(ECX=&dst,EDX=&minuend,栈arg1=&subtrahend)→*dst=*a−*b`（E-0250 L301 算法＋E-0267/E-0253/E-0310 三源 ABI 在档机械复核一致；RET 0x4 只清 1 参）；div FUN_6f052af0 ABI＝`(ECX=&dst,EDX=&num,栈arg1=&den)→*dst=*a/*b`（相等→1.0f 快路经 rcp 6f053ff0+mul 6f0527e0；RET 0x4）＝**除法原语（E-0254「除 af0」对合）＝WS29 ⑤「规格化」记法勘正候选成立**；e9e0 尾链 0x6f10ea45..0x6f10ea64 真字节切片＝**「双栈推」＝两连三参调用共享双推的栈参链接形非四参 ABI**：sub(v, clamp) 后残先推参 &[+0x7c] 恰成 div 分母→`(v−clamp)/rate`；**量化体语义定谳＝*out=(v−clamp(base+rate·live))/rate**。
- **任务⑤CAgentTimer 对**＝0x6f042fc0＝CTimerWar3 vt+0x08 ScheduleImpl 在档命中即引零重证（E-0310＋timerev3 J2）；0x6f0432c0 137B＝6f043670 堆首入包装上壳（6f04d4f0×4 读链＋6f0527b0 链 2 站喂值→5 参栈装填→6f043670(ECX=队)→周期旗 [EAX+0x10]|=1；槽律 {+0x18/+0x1c/+8/+4/+0x14} 逐槽对合）＋**新上游 FUN_6f043530 86B＝clock_sel 分派上壳**（mgr=[0x6fbb82bc]→6f037be0 前置沿留→读 [this+0x10] bit2 门分派 [mgr+0x44]/[mgr+0x40]＝E-0310 同槽对合→6f0432c0→[holder+0xc]=条目；callers 三站沿留）；**FUN_6f0527b0＝E-0250 L663「读档写穿」在档＝WS29 ⑨「九槽链式软加」记法勘正候选成立**。
- **任务⑥表尾站对＋6f1a7430**＝FUN_6f041f40≡FUN_6f1092a0 **59B 字节全等**（read_bytes hex 118 字符全等含 RET 0xc）＝stride8 **重复填充**原语两独立实例（源双 dword 不推进重复填 [data+idx×8] 区段；E-0235「重复填 n 份」join＝WS29 ⑦⑩「拷贝」记法勘正候选成立；callers 各恰一私有）；FUN_6f1a7430 158B＝**两尺寸域前保留区扩容原语**（{+4 块柄,+8 总元数,+0xc 数据基=块柄+前保留,+0x10 容量}；零尺寸支 6f1205ce 释放／首分配支 6f120628／重分配支 6f12062e＝**Ghidra「Ordinal_401/403/405」实指三站**〔6f120628=E-0235 在档 join〕；param_2==0→6f1a75c0 清零回调；RET 0x8；callers 恰 39＋同域 callee 六站在列）；三档在档 callee 命中全对合（E-0211/E-0235/E-0278）。
- **任务⑦掩码合成全形**（FUN_6f041a60 113B；callers=[6f041d60] 私有；**emu 直跑真字节 5 向量机械验证 23/23 内**）：`掩码 = (0x10000<<(byte[+0x3f]高nib&7))｜((高nib==1)<<低nib)｜(bit26[+0x34]?0x10000000:0x20000000)｜(bit25[+0x34]?0x4000000:0x8000000)｜(bit7[+0x3f]?0x1000000:0x2000000)`——三个二选一位选择支方向 emu 定谳（bit26==1→可通知旗 0x10000000／bit7==1→enter 位 0x1000000）；**域界标注（E-0267 §4 邻域不越界）**：[请求+0x44] 被测域/byte[+0x3f] 选择器域/[+0x34] 旗 dword（WS18 槽律在档）与三选择支业务语义名归属 E-0267 §4 域——本窗只落机械式与旗位 join。
- **探针与验证**（定向；全量未跑〔多窗口令 2026-12-05；纯取证窗零 crates 故 cargo check 不适用〕）：static 探针 evidence/parsers/probe_e0231ev10_static.py **129/129**＋emu 探针 evidence/parsers/probe_e0231ev10_emu.py **23/23**（A 原语直调 7＋B e9e0 尾链 10＋DLL 哈希 1＋C 掩码合成直跑 5）→摘要 evidence/summaries/e0231-ev10-static.txt --write/--check 双跑同哈希 sha256=b2bcdaa31add4e3a05c7e99211ffa1efb1dec030f6b452bc9f7310cd581f23a4（纯 LF）；班中自检红 11 笔全自身钉值（info ranges end 含尾字节读法 2／callers 39 误数 40／grep token 反引号缺 2／m.call args C 序接线 2／掩码向量常数手算错 4〔emu 当场抓获〕）修正后全绿。
- **账目**：docs/evidence/e0231.md 增补 WS30＋沿留（LF 追加档尾 1870→1898 行）＋本节（LF 追加）＋docs/tracks/tr-battle.md R244 已取证 bullet 插入＋前沿行 R243→R244（CRLF 守恒）＋任务记录 .zcode/plans/wsim-ev10-20261212.md＋evidence/jobs/ 五件＋evidence/raw/ 五件＋evidence/parsers/ 两件＋evidence/summaries/ 一件；EVIDENCE.md 索引 token 归收班窗（R186/R189/R224/R242 先例）；他窗在途件（receive_damage 三件 M＝E-0240 域他窗在途；plan-sess_30216a08 未跟踪件）零触碰零卷入；沿留移交＝0x6f10e5b0/0x6f10e660/0x6f11f510/0x6f037be0/0x6f043590·0x6f3c4e30·0x6f4c0c90/6f1a7410·6f1a73f0·6f1a75c0 七组体未逐＋mgr+0x28 阈值槽语义名＋三选择支业务语义名（E-0267 §4 域界）＋R242/W7 ⑤注余项（6f11eb30 param_1 对象身份/FUN_6f10d700）＋R239/R240 沿留原样。

## R245（2026-12-12 WSIM-W8 对局线纯消费写码窗：WSIM-EV10（R244 7cff4e84）WS30 增补面定谳消费——①双微体两件（0x6f039940 直写孪生三站／0x6f10d670 XOR 翻转＝零引用站遗留构建变体候选；PROV_INT_EMITTER_CALLERS 注升级）＋②三臂旁站双体（ac50 'gis^' 141B＝22 xrefs 广泛虚槽非孤儿／ae60 'dne^' 121B 第四键新面 e0278 摘链对私有；PROV_LER_DISPATCH_SHARED_CALLERS 注升级）＋③ThresholdLis 域四体（dc00 在档即引／dff0 134B 收敛候选提交体＝头三站同算法形第四实例／df50 147B 'sil^'/'ltr`' 发射体＝CPoReThresholdLis(0x6f960724) join／e9a0 49B 阈值谓词＝mgr+0x28 槽；双阈值源并存语义名沿留）＋④软减/除 ABI emu 定谳落注（FN_SOFT_SUB 6f0528b0＝(ECX=&dst,EDX=&minuend,栈arg1=&subtrahend)；FN_SOFT_DIV 6f052af0＝除法原语相等→1.0f 快路；PROV_QUANTIZER_TAIL_CHAIN＝栈参链接形非四参 ABI；量化语义定谳 *out=(v−clamp(base+rate·live))/rate——WS29 ⑤销案执行）＋⑤CAgentTimer 调度上壳对（6f042fc0 在档即引／6f0432c0 137B 堆首入上壳／6f043530 86B clock_sel 分派上壳＝E-0310 同槽对合；6f0527b0 读档写穿勘正落 PROV_INSERT_CALLERS 注）＋⑥表尾站对/扩容原语体级（6f041f40≡6f1092a0 59B 字节全等孪生＝stride8 重复填充原语两独立实例 STRIDE8_FILL_HEX_59 钉值；6f1a7430 158B 前保留区扩容原语；Ghidra Ordinal_401/403/405 实指销案）＋⑦掩码合成全形（6f041a60 113B 三选择支方向 emu 定谳＋转录 fn query_interest_mask——N 节对拍 emu C 组 VECT2 五向量机械解析全对）；消费期发现勘误注记二四件（(a) 6f052af0 除法非规格化／(b) 表尾站重复填充非拷贝／(c) 6f0527b0 读档写穿非链式软加／(d) df50 报体满写窗实为 0x2C＝+0x20=0/+0x24=−1/+0x28=−1——raw ws17c 站 0x6f10df95/9c/a3 机械解码，WS30 ⑥ 句读法即时勘正）；纯消费零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准哈希动前 sha256sum 实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a）
- **验证**（定向；全量未跑〔多窗口令 2026-12-05〕）＝battle_wsimsub_e0231 83→91/91（N 节八测全绿＋m2 消息/m6 token 勘正同步）＋同域对局套件 0 红＋cargo check -p war3 --lib EXIT=0＋rustfmt 触及件二跑收敛幂等＋行尾守恒（触及件纯 LF；台账 LF 追加 4098→4103；tr-battle 前沿行 CRLF 1:1 整行替换 64 守恒）；查库先行命中即引＝E-0247/E-0250/E-0254/E-0235/E-0278/E-0310/E-0330/timerev3 零重证。
- **账目**＝e0231.md 消费注记七＋勘误注记二（LF 追加 1898→1920 行）＋本节＋tr-battle.md 前沿行＋任务记录 .zcode/plans/wsim-w8-20261212.md（新件）；EVIDENCE.md/TRACKS.md 索引 token 归收班窗；他窗在途件（AUDIO-W6 域 audio.rs/sm_console.rs/tick_exec state.rs/native_ledger.rs、MENU-EV20 域、PROBE-E0247-W 域、plan-sess_30216a08）零触碰零卷入。
- **沿留移交（R245 起）**＝0x6f10e5b0/0x6f10e660（dff0 双上游）／0x6f11f510（ac50 直调宿主）／0x6f037be0（6f043530 前置）／0x6f043590·0x6f3c4e30·0x6f4c0c90（6f043530 三上游）／6f1a7410·6f1a73f0·6f1a75c0（6f1a7430 三助体）体未逐＋FUN_6f04d4c0/6f04d4f0 出参读原语族（WS29 沿留原样）＋mgr+0x28 阈值槽语义名与 DAT_6fb59470 双阈值源关系（E-0250/E-0247 域）＋三选择支业务语义名与 [请求+0x44] 键域归属（E-0267 §4 域界）＋6f11eb30 param_1 对象身份·FUN_6f10d700（W7 ⑤注余项原样）＋R239/R240 沿留原样＋tick 路钩接（tick_consumers 域外）。

## R246（2026-12-12 WSIM-EV11 对局线纯取证窗：WSIM-W8（R245 6f2e3abc）沿留移交节全谱清账——①体未逐 13 件（prov 域 e5b0/e660/6f11f510/6f10d700＋出参读原语对 d4c0·d4f0／调度域 6f037be0/6f043590/6f3c4e30/6f4c0c90／grow 助体 6f1a7410·6f1a73f0·6f1a75c0＋尾跳内层 6f1a74d0）＋②mgr+0x28 与 DAT_6fb59470 双阈值源定谳＋③6f11eb30 param_1=CPoPosBh@NIpse vt+0x28·FUN_6f10d700=CRlProperty vt+0x28·6f11f510=CPoPosBh vt+0x48＋④R239/R240 沿留抽核闭合（六汇聚旁站体 ws18e＋CSiRequest 四池模板类属对合 e0002）；REA 五批 job（ws18a–e，共享 spool rea-job.mjs 桥热免 open_binary）→raw 五件落 evidence/raw＋在库 ws16v/ws17c/ws17d/ws17e/e0002/e0250e/e0250h 对读零重证；查库先行命中即引＝E-0247（L180 FloatListener 字段表 eps/L/dir 全链）／E-0250（L663 读档写穿·L307/L328/L482 常量窗·镜像五对 a480）／E-0323（⑹ 属性动画推进 6f11f280）／WS9（CAgentTimer vt 装填站 6f042e10）／timerelapsed（B6/B7 Extended vt 表）／e0310（ScheduleImpl）／E-0169 等；零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准哈希动前 certutil 实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a）
---

- **开工与号位**：任务书快照＝台账末节 R245（逐项对合零漂移：沿留移交节 13 件体/双阈值源/6f11eb30·6f10d700 余项/R239·R240 原样）；开工实读末节 R245→顺延实取 R246；查库先行＝13 体在库（ws17 系 raw＋e0250e/e0250h/e0231-wsimsub 系）仅引用无体＝真空洞确认，唯 6f11f510/6f11eb30/6f10d700 三件 vtable 槽值行（e0250e L540/548·L347）在库先行收身份面（体面仍空）→五批 job 补体；基准哈希动前 certutil 实跑一致；哨兵 clean。
- **①prov 域**＝FUN_6f10e5b0 24B＝[lis+0x54] 直写＋flag 门→dff0 条件提交（RET 0x8）／FUN_6f10e660 26B＝[lis+0x50] 解引用写＋同款（RET 0x8）——**写槽与 E-0247 L180 字段表 join（dir=[lis+0x54]/L=[lis+0x50]）＝dff0 双上游语义面坐实**；FUN_6f11f510 32B＝ac50 'gis^' 分发体 CPoPosBh vt+0x48 薄宿主（CMP arg,[ECX+0xbc] 同条目门→6f11ea40 快路→否则 arg 重装尾跳 JMP 0x6f10ac50＝WS30 ②「1 直调站」本体）；FUN_6f10d700 62B＝CRlProperty 域四组域同步体（头站 a480〔WS24 镜像五对之一〕→a580×2（dest+0x50/+0x60）→527b0 写穿（+0x70）→尾 JMP 6f04d4f0（arg=dest+0x74）；e0250e L891–892 在档两行对合零重证）；**出参读原语对 6f04d4c0≡6f04d4f0＝双双 48B 20 站、read_bytes 44/48 字节全等仅 byte12 CALL rel32 异（同指 6f04d310）＝同目标孪生双独立实例**（语义＝游标 dword 出参读：6f04d310(需 4) 可用门→*out=游标 dword→游标 +4→失败支 out 不动软缺省→返 reader this；WS29 ⑨「五连出参读/计数读」记法升级）。
- **②调度域＋vt slot9 新钉**＝6f037be0 103B＝'agl' 门句柄槽同步体（6f04d490 双 dword 读×2→6f037350 句柄解析→CMP [EAX+0xc],0x2b61676c 门→'agl'→6f0380b0(dest,[EAX+0x54]) 安装；否则旧槽引用释放 DEC+vt+0＋[EDI]=0；返 ESI）；6f043590 54B＝**CAgentTimerExtended vt slot9 装载体**（首站 CALL 6f043530 基类 slot9→6f04d420 word 读 ×2（+0x14/+0x16）→527b0 写穿（+0x18）；Extended 表 0x6f952aa0 slot9=0x6f043590 timerelapsed B6 join）＝**slot9 族＝装载/恢复族**；6f3c4e30 197B/6f4c0c90 277B＝**vt slot9 固定槽虚调进入形非直调**（栈临时 CAgentTimer vt 0x6f95254c＋CALL [0x6f952570]＋CALL 6f042e10 析构；零直调 6f043530 负断言）——ws17c callers(6f043530) 三站构成＝1 直调（6f043590）＋2 vt 槽虚调（6f3c4e30/6f4c0c90）；6f4c0c90 流装载体细节（6f0527b0 写穿→[EDI+0xf0] vt+0→6f473de0→6f2f20e0 vs 0x179f 门×2→[EDI+0x30] 空则 6f038ae0 owner 回退→[EDI+0x20] bit9 0x200 置/清站对）；**6f042e10 101B＝CAgentTimer 栈临时对象析构体非 thunk**（vt 重盖 95254c→CALL 6f0434f0 清理→[+0x8] 引用释放→基表 95214c 重盖）＝WS9 装填站宿主体级正名；**CAgentTimer vt 0x6f95254c 12 dword 解码：slot9=[0x6f952570]=0x6f043530 新钉**（slot0=6f031fb0/slot2=6f042fc0 ScheduleImpl/slot4·6=6f0433c0·6f0438c0 三源 join）。
- **③grow 助体族**＝6f1a7410 6B getter=0x174（元素步长 372B）＋6f1a73f0 6B getter=0x6f964dfc（.rdata 型常量）——ws17e 6f1a7430 调用序站级对合（7410 站对 7450/481＋73f0 站对 7458/489＝{前保留 elems(8/0),步长,型常量} 栈装填链）；6f1a75c0 81B memset 小数快路壳（CMP 0x10 门→(count−1)≤0xe 跳表 0x6f1a7614→1..15 展开字节站→≥16 尾跳 6f1a74d0）；6f1a74d0 123B 通用 memset（NEG/AND 0x3 对齐→4×byte 展宽→CALL 6f1a7550 dword 循环内层新站）＝WS30 ⑥「三助体」全闭。
- **④交叉站**＝6f11ea40 35B＝6f11f510 同条目快路体（CALL 6f11f530＋CALL 6f11e850 两新站门→非零→PUSH &this[0xc0]＋CALL 6f11f280＝E-0323 ⑹ 属性动画推进在档即引）。
- **⑤六汇聚旁站体（R239/R240 沿留闭合）**＝provider 参数形三体（RET 0xc；[ebp+0x10]→[+0x68] seed）：6f108780 216B 格域标记写体（053b90×4 rect 四角→6f041860→6f1081d0 格窗重标新站→stride8 [域+0x28] 格域 [cell+6]=CL 写）／6f1096d0 343B 标记清零＋四通道静态表体（[cell+7]=0→6f109830×4 新站：固定表 0x6fb66dd8/ddc/de0/de4 偏移 0/2/4/6）／6f109bc0 325B 参数化体（6f109910×4 新站：更新源=param_2）；[+0x94] 链形三体（seed [self+0x94]→[+0x2c]→[+0x68]）：6f10bfc0 314B RET 0x8 prov 请求域装载体（[self+0x40]/[+0x44] 装→d790 live＋6f03ebf0 新站→软加×2/软减×2→6f041860→旧域释放 6f035c60 新站→6f041c60 格区间→MOVDQU [self+0x24]＋[self+0x34]＝WS21 描述符同款窗写域）／6f10cc20 183B RET 0x8 prov 域差汇聚派发体（尾 6f0faed0 新站）／6f11d0b0 318B RET 0x10 comp 形孪生（附加域 +0x50=word/+0x52=byte）——**六体共享骨架 seed→6f041860 汇聚→6f041c60 格区间＝WS26ⓒ「汇聚原语非分发站」体级坐实；读方族十函数＝6f03f9c0..6f0413e0 连号段与六旁站分立两面确认**。
- **⑥双阈值源定谳（任务②）**＝e9a0 寻址机械复核（ws17d 在库）：**eps 绝对寻址 MOVSS XMM0,[0x6fbc5fd8]（站 0x6f10e9b2）＋比较基址 [ECX+0x50]（站 0x6f10e9a6）＋528b0 软减＋abs 位＋SETA（站 0x6f10e9ca）**；定谳＝(a) **[0x6fbc5fd8]＝E-0247 L180 在档 eps 槽（0.005f；静态初始化器 0x6f003450/"0.005"@0x6f9612c0→软 atof 0x6f053bf0→0x3ba3d70a；盘面 BSS 零 read_bytes 实证）；「mgr+0x28」＝0x6fbc5fb0+0x28 同址算术读法两读不冲突、语义名在档＝eps**；(b) **DAT_6fb59470＝常量池另一源 ε=0x3556bf95≈8e-7**（read_bytes hex 95bf5635…＋e0250 L482「8e-7」/L307/L328＋e0231 L845/L1349「ε 门」互证；消费＝walker 冲零＋e380 距离监视 ≥ 臂）＝**两槽两源两谓词非同一槽双读**；(c) 记法勘正候选两件＝e0250.md L307「2.13e-6」与 tailchain 摘要 L48/L102「≈2.133e-6」浮点换算笔误（位级 7.9965e-7；e0250.md 对账注记已追加登记零触碰，摘要件 sha 锁不改）＋**WS30 ③「零元」域内正名候选＝[lis+0x50]＝E-0247 字段 L（阈值）**（e9a0=|value−L|<eps 邻域判定）。
- **⑦类属 join（任务③）**＝6f11eb30＝**CPoPosBh@NIpse vt+0x28**（e0250e L540 钉值行∈段 [0x6f9609d4,0x6f960a34) RTTI .?AVCPoPosBh@NIpse@@＋e0250h 紧凑表互证；callers=[] ws16v 机械复钉＝纯虚槽进入形宿主类坐实）；6f11f510＝CPoPosBh vt+0x48（e0250e L548）；6f10d700＝**CRlProperty@NIpse vt+0x28**（e0250e L347∈段 [0x6f96050c,0x6f960558)）——W7 ⑤注余项全闭。
- **⑧四池模板类属对合（任务④）**＝e0002 RTTI 全表：四族 CSiRequest（CAgentTimer@@K／CProximityMap@NIpse@@K／CPrRelation@NIpse@@J／CPrBehavior@NIpse@@J）各带 NTempest 伴生三件套 CPriorityQ/CDynTable/CMemBlockT（12/12）＝池模板 sibling 全对合；**键型 mangling 分立＝CAgentTimer·CProximityMap=K（无符号）／CPrRelation·CPrBehavior=J（有符号）**＝R240「两池模板对合」闭合（扩四族）。
- **验证**（定向；全量未跑〔多窗口令 2026-12-05；纯取证窗零 crates 故 cargo check 不适用〕）：探针 evidence/parsers/probe_e0231ev11_static.py **134/134**→摘要 evidence/summaries/e0231-ev11-static.txt --write/--check 双跑同哈希 sha256=e115d62cd0d38caa36a3eb4ac9ca12765be445e908834b2cc16d923d736bb98e（纯 LF）；班中自检红 7 笔全自身钉值/过滤笔误（B2 未剥站址行＋JZ 目标未规一化／D5 CALL 站 74be 误钉 74bc／E2 表前缀 6fb66dd 截漏 de0/de4＋[cell+7] 值形 0x0／E3 PUSH 0x4 站 cbf 误钉 cc1／G1 SETA 站 e9ca 误钉 e9cd／I5 伴生模式漏 `?$` 前缀）核自己修正后全绿＋同义反复检查 1 笔写入即自纠删除；raw 五件 PIN＝ws18a 6a46c4fb…5853909／ws18b e422ad6f…1f5cce0／ws18c 26d0754e…a876c7／ws18d 6d49f7bf…5fc35b／ws18e e0a7bddf…24bfe。
- **账目**＝docs/evidence/e0231.md 增补 WS31＋沿留（LF 追加 1920→1944 行）＋docs/evidence/e0250.md 对账注记（LF 追加 1391→1398 行）＋本节（LF 追加）＋docs/tracks/tr-battle.md 前沿行 R245→R246（CRLF 1:1 整行替换守恒）＋任务记录 .zcode/plans/wsim-ev11-20261212.md（新件纯 LF）＋evidence/jobs/ 五件＋evidence/raw/ 五件＋evidence/parsers/ 一件＋evidence/summaries/ 一件；EVIDENCE.md/TRACKS.md 索引 token 归收班窗（R186/R189/R224/R242 先例）；他窗在途件（audio.rs/loadchain.rs/loadingpump.rs/render walk·mod/tick_exec state.rs/audio_sm_console M 件＝他窗活跃域、plan-sess_30216a08 未跟踪件）零触碰零卷入。
- **沿留移交（R246 起）**＝六旁站新站调用形不逐体（6f053b90/6f1081d0/6f109830/6f109910/6f03ebf0/6f035c60/6f0faed0/6f04d490/6f04d420/6f0380b0/6f11f530/6f11e850/6f0434f0/6f1a7550）；6f3c4e30/6f4c0c90 宿主类属与 [EBX+8]/[EDI+0xf0]/[EBP+0x8] 对象类未逐；e5b0/e660 自身 callers 未取；6f10d700 头站 a480 实参对象类未逐；三选择支业务语义名与 [请求+0x44] 键域（E-0267 §4 域界）沿留；两取反旗语义名沿留；e0250 域两件记法勘正候选受影响行归其域窗；CPmRegion vt 余七槽/读方族十函数全域逐体/[CIpse+0x234] 业务名/池释放侧 freelist 回插体/溢出档 FUN_6f052f30 引擎向量（R239/R240 原样）；R230/R232/R234/R237/R238 沿留原样＋tick 路钩接（tick_consumers 域外）。
## R247（2026-12-12 BATTLE-NATIVE-EV 对局线纯取证窗：任务书①缺口清单定谳＝native 名字级缺口已清零（audit 实跑 1291/1291 全臂、TableUnsupported=0、ArmedReject=101 全在档有因〔82=AI 空上下文 E-0330＋19 结构化拒〕、matrix §3.3 全族 N｜N｜0）→按 tr-battle 待取证①首要残余面选批＝E-0257 增补六沿留②③续刀）

- **缺口清单与选批**（任务书①②）：定向跑 native_coverage_audit_e0211（exe 拷用户 Temp 通道）15/15＝名字级缺口＝0（R63/R71 已收官非 AI＋AI 族）；剩余对局线证据缺口＝深度级五项（待取证①攻击域 152 写站去噪＋0xa9/0xaa 命名／②运动线他机 2 项＋静态可选〔WSIM 邻接域避撞不选〕／③Queue 槽 0x2100001／④E-0261 N1..N9、E-0332 运行期项〔他机〕、E-0254 投影①／⑤E-0219 u10）；本窗取①（非 WSIM 域、批量 152 站→85 宿主逐体合规）＝**E-0340 新档**（取号前全库 grep 零命中，顺延 E-0339）。
- **执行面**：REA 共享 spool 桥热串行十 job 零 isError 零切目标（e0340a..d resolve 4×35＋e0340e..h 伪码 4×21/22＋e0340i 孤儿窗＋e0340j 孤儿属主）＋补充三 job（e0340k 152 站 ±20B 窗／e0340l 18 宿主 callers+info／e0340m 6 已知宿主体＋2 caller 体／e0340n 3 宿主 callers）＋零桥 Capstone 站级解码 152/152＋PE 字节双扫（E8/E9 rel32 全 .text＋绝对 dword 全映像）；raw 十四件＋jobs 十四件入 evidence/。
- **事实①盘点与双通道互证**＝四 pattern 39/31/47/35=152 唯一站（e0257r raw 重取；原 raw procedure 字段 147 有宿主/5 null）→resolve 复钉 135 归函（85 唯一宿主）＋5 孤儿站＝**双通道 135/135 全等零冲突**（12 已知站沿增补六不重投）；67/85 宿主在库命中。
- **事实②FP8 编码巧合新类**＝`c7 /0` disp8 形 5 站（`mov [reg+0x48/0x4c],2` 字节列 48 02 00 00=disp8+imm 低 3B 被 pattern 误中，非 +0x248/0x24c 写：0x6f2007ff/0x6f73eb0f/0x6f73ecee/0x6f7ccd47/0x6f82b36f）＝机械剔除；66 前缀字写形 3 站（0x6f85 w3gs 域）＝真访问他结构。
- **事实③④分类八类**（152=2+13+1+10+51+65+5+5）：A1 已定谳 CUnit=2（6f66c930 初始化器在档互证）；A2 强候选=13（**6f67c110 条件 setter `if([+0x24c]!=p1)写`＝与 6f6693e0 vt+0x114 读链构成生产链两侧**，callers 单位域五站＋6f64e810×4〔新站 0x6f64f276/8a＋callers 6f669910/6f66b840〕＋6f66f310×2 vt 形＋6f643580×2〔零块 0x240..0x258＋callers 6f663810/6f665640＋e0264d 在档〕＋6f682b00×4〔零对＋0x244=-1 哨兵邻站＋callers 6f63f140/6f66b840〕）；A3=1（6f653220 体调 setter＋callers 混域＋0x2f8/2fc float 邻域，基 ebx 未逐句）；位串域真站合计 16 站远少于增补六 12 站宿主级 resolve 暗示覆盖。
- **事实⑤勘正（5/12 翻 player 域）**＝单调 max 形六宿主同款 `FUN_6f662900 计数→FUN_6f039860 stat 读→FUN_6f039900 stat 写→旧<新写 [P+0x248]`、P=FUN_6f1c3330 返值=CPlayerWar3*（6f526530 体级直证）——增补六「CUnit 核区精选 12 站」中 0x6f677fb3/0x6f67b727/0x6f652d66/0x6f656e82（死亡处理器减臂 [+0x64]&0x800 门）/0x6f65a4f0（落地增臂）五站体级翻为 **CPlayerWar3+0x248 峰值字段**（业务名 UNPROVEN 归其域窗）＝宿主级归函不证明写槽对象语义；CUnit 侧留 7 站；新增 player 域站 0x6f526631/0x6f526b97/0x6f40a9c9（后者 callers 6f40a7d0 BuildQueue 完成域＋订单域四站）。
- **事实⑥孤儿三岛**＝chunk1 0x6f29f620/62a（[ecx+0x24c]/[+0x248]=0→add ecx,0x250→jmp 0x6f7c0420 通用释放助体〔E8/E9 入站 71 站〕＝≤0x250 子结构析构残片；**入站双扫 0/0 死码岛**）＋chunk2 0x6f6c0cea/cf4（[+0x248..0x254] 四清+ret；双扫 0/0 死码岛）＝遗留构建变体候选（R244 双微体判读同形）＋**island3 0x6f3580a1 活岛**（xor/call 0x6f34f3a0/test/push 1/[eax+0x248]=0/call 0x6f34e720/ret；入站=FUN_6f3532c0 体内 mov ecx,0x6f358090 回调指针装载恰 1 处＝menu 域对象 init，剔除非位串）。
- **事实⑦D1o 正证据要点**＝事件态 0x6f262a60/0x6f269860 写 [+0x24c]=0x80268 事件键（E-0242 键域）＋ability 域四宿主（6f4747f0 指针交替块 init／6f56fcb0 九 dword 连域清零＋bit9 清／6f48a960 块 init 0xa＋callers 14 站全 ability 域／6f582020 world-flow vt store 序）＋HUD/camera/timer/terrain/session/w3gs/AI/loadchain/render/script/screen 逐宿主注记（判定表 30 宿主 51 站）。
- **事实⑧0xa9/0xaa 命名面**＝E-0309 报错码体 0x6f3dcee0 族（0xdd/0x52/0x8d/0xa2/0xaa/0x72/0x13/0xd9/0x8c）join＝同族命令错误码空间＋caller 体 FUN_6f4a15f0 返 0xcf 同命名空间佐证；fact D 判读候选升格登记（0xa9=p1 空/[p1+0x20]&1/非 'item'；0xaa=AInv 找不到或 item 不在栏；商店链 0xaa 谓词 [unit+0x20]&1 同测试形＝码值族内按站点实例化）；文案映射 UNPROVEN 沿留。
- **验证**（定向；全量未跑〔多窗口令 2026-12-05；纯取证零 crates 故 cargo check 不适用〕）：probe_e0340.py **65/65 PASS**→摘要 evidence/summaries/e0340-atk-writers-denoise-static.txt（215 行纯 LF）--write/--check 双跑同哈希 sha256=c0bd6e43f4bc07f0b503b4e10d14acaa6eaa25b13f722fb63810abeb26983926；audit 套件 15/15（现势读数）＋native_coverage_audit 在档审计清单与 docs/evidence 消费面对账（缺口清单见任务记录）；行尾守恒＝本节 LF 原子追加＋tr-battle CRLF 守恒（65/0 bare）1:1 整行插入/替换；基准哈希动前 sha256sum 实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a；开工台账末节实读 R246＝顺延 R247、哨兵 clean；他窗在途件（render walk·mod／tick_exec state.rs／game_session_pause_play M 件＋audio-ev7 系未跟踪件＋plan-sess_30216a08）零触碰零卷入。
- **账目**＝docs/evidence/e0340.md（新件纯 LF）＋本节（LF 原子追加）＋docs/tracks/tr-battle.md（R247 已取证行插入＋前沿行 R246→R247 CRLF 1:1 替换）＋evidence/jobs/ 十四件＋evidence/raw/ 十四件＋evidence/parsers/probe_e0340.py＋evidence/summaries/ 一件＋任务记录 .zcode/plans/battle-native-ev-20261212.md（新件纯 LF）；EVIDENCE.md/TRACKS.md 索引 token 归收班窗（R186/R189/R224/R242 先例；E-0340 拟议索引行在 e0340.md 文末＋任务记录）。
- **沿留移交（R247 起）**＝A3 6f653220 基 ebx 逐句／D2 层 65 站逐句深读精化／A2 四宿主（6f64e810/6f66f310/6f643580/6f682b00）写站语义名／0xa9/0xaa 文案映射（错误文案消费表）／0x80268 事件键与 CPlayerWar3+0x248 峰值字段业务名（各归其域窗）／island3 menu 域对象模型（6f3532c0 回调链，归菜单线）／待取证②运动线他机 2 项＋静态可选项、③Queue 槽 0x2100001、④E-0261 N1..N9・E-0332 运行期项〔他机〕・E-0254 投影①、⑤E-0219 u10（本窗未动原样）。


## R248（2026-12-12 WSIM-EV12 对局线纯取证窗·班中改号（初取 R247 与 BATTLE-NATIVE-EV 34723405 并行同号，其先落库＝本窗顺延改号 R248；台账取号错开注记）：R246 沿留移交节逐项清账——①六旁站 14 件体级分层闭账（在库引用四件零重证＋ws19a 新取证十件）＋a480 装载头段＋②两宿主类属定谳＋三流对象类＋e5b0/e660 自身 callers＋a480 实参对象类＋③「两取反旗」写读闭环定谳（R239/R240 记法勘正＝一旗两测）＋④e0250 记法勘误裁定落档＋⑤E-0267 §4 域界沿守；REA 三批 job（ws19a/b/c，共享 spool rea-job.mjs 桥热免 open_binary，driver pid 23144）→raw 三件落 evidence/raw＋在库 ws16q/ws18a-b/wsimsub/e0210/e0211/e0229/e0257/e0269/e0313/e0314/e0319/e0254/e0336/e0264 档面 join 零重证；零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准哈希动前 sha256sum 实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a）
---

- **开工与号位**：任务书快照＝台账末节 R246（沿留移交节逐项对合零漂移：六旁站 14 件/两宿主类属/e5b0·e660 callers/a480 实参对象类/三选择支域界/两取反旗/e0250 勘正候选/R239·R240 原样）；开工实读末节 R246→顺延实取 R247；**班中 BATTLE-NATIVE-EV（34723405）同号先落库＝按现读顺延改号 R248（取号错开注记）**；查库先行＝14 件逐件 grep docs/evidence＋evidence/summaries 分层——四件在库引用（6f053b90＝E-0211 L456/L1169＋E-0257 L71＋E-0269 L62 三源 int→float；6f04d420/6f04d490＝E-0210 L51 job-f 读原语定案＋E-0229 L266/E-0319 L222 用例；6f03ebf0＝E-0314 L74 pos(v)={base+vel·v} emu 36 对象逐位＋E-0250 L235 事实B＋e0231 L1626 逆变换互证）＋真空洞十件投 job；基准哈希动前 sha256sum 实跑一致；哨兵 clean。
- **①新取证十件体级（ws19a）**＝6f1081d0 122B＝格窗重标（4×053a90→052f30 换算→cell 窗 {rect+0,+4,+8+1,+0xc+1} max 边+1）/6f109830 212B＝四邻键探测＋通道双位旗写（[mgr+0x24c] 容器 0f5b30×4 邻探；败数 1..3→[dest+4] 通道域清 0xC0000000>>CL 置 0x80000000>>CL；全败→0x40000000>>CL＝**[dest+4] bits(31,30)/(29,28)/(27,26)/(25,24)×CL 0/2/4/6＝WS31 ⑤固定表偏移写方体级**）/6f109910 402B＝同尾写·格域直查变体（cell=[+0x28]+(W·y+x)·8；[cell+4]<<CL&0xC0000000==0x80000000 强返／==0x40000000 计败／[cell+6]≠0 强返；计数 4→0x40000000>>CL）＝**830/910 对尾写同款探测源分立（键容器 vs cell 数组）**/6f035c60 92B＝条目数组区间移除（{+0xc 基 stride8,+0x1c 计数}；memmove IAT [0x6f94e46c]）＝「旧域释放」体级/6f0faed0 342B＝域视窗矩形变更扫（新旧全等直返；并集差分 6f1b6dd0×2 各≤4 子矩形→6f0fa0c0(this,rect,flag) 旧旗 0/新旗 0x1000000→MOVDQU [this+0x1c]=new；**6f0fa0c0/6f1b6dd0 内部＝E-0267 §4 域界内只登记调用形**）/6f0380b0 89B＝引用句柄槽安装原语（obj→vt slot7→6f02fbf0 适配门→旧槽 DEC+vt slot0 释放→新槽 INC [+0x4]；E-0254/E-0336「绑引用」join）/6f0434f0 59B＋6f11f530 28B＝取消旗写方两变体（详③）/6f11e850 496B＝朝向查询体（软浮点角度链＋'orp^'(0x5e70726f) 查询记录＝gis^/dne^ 尾^ fourCC 族新钉＋[this+0xa8] vt slot8 查询循环＋6f11e680 提交＋[this+0xd4/d8] 写回）/6f1a7550 72B＝memset 内层 dword 循环（WS31 ③ 对合闭合）＋**a480 6f10a480 108B＝域对象流装载头段**（dest+0x44 float/+0x48·4c dword/子容器 +0x24·34 a4f0×2/全局 mgr [0x6fbc5fb0]＋6f108da0→a3f0×2→dest+0x1c·20；callers 11 站 d700∈中＝WS24 镜像族同列；L1708 prov lane 全景 join）。
- **②宿主类属＋对象类（ws19b/c＋在库双钉）**＝**6f4c0c90＝InstanceGenerator\<CBuffCripple\> vt+0x4c（slot19）**（wsimsub §C census vft=0x6f9cfa98＋ws19b xref 0x6f9cfae4=0x6f9cfa98+0x4c **算术互证双钉**；唯一 caller 0x6f5cea60；体级＝6f5132b0 基装载先呼〔ThunderClap 同 slot 姊妹 census join〕→[EDI+0xf0] 组件 vt slot0→473de0→2f20e0 vs **0x179f=6047 版本门**（E-0319 0x1778=6008 同族新值）→CAgentTimer 栈临时 slot9→owner 6f038ae0 回退→[EDI+0x20] bit9 |=/清）；**6f3c4e30＝非槽方法＝共享版本括号分派帮助体**（39 站 callers 跨 0x6f40/0x6f4c0x/0x6f4fxfd/0x6f5132b0/0x6f541x/0x6f582x/0x6f5cdx 族＋xrefs 41 站全 .text 无 vtable 项＋census 无行＝「宿主类属」问题消解；体级＝6f2f20e0(this)=[store+0x238] 版本 getter（E-0319 L222 7B 在档）×2 vs [rec+0/+4]：v<lo 返/lo≤v≤hi→[rec+8]->vt slot9(this)/v>hi→CAgentTimer 装载）；**三流对象类**＝[EBP+0x8]＝流 reader/store（E-0210 读原语族宿主＋E-0319 NetGameStore 族；RTTI 名沿留）/[EBX+8]＝括号记录 handler 对象（类属沿留）/[EDI+0xf0]＝generator 内嵌组件（类属沿留）；**a480 实参对象类**＝dest=this=域对象（d700 语境=CRlProperty@NIpse 实例自证）＋src=流 reader——**6f10d700＝CRlProperty::LoadFieldsFromStream(reader) 形定谳**（ws18a asm：ESI=[EBP+0x8]=reader 传 a580/527b0/d4f0 的 ECX 位；尾 MOV ECX,EAX=527b0 返 reader JMP 6f04d4f0）；**e5b0/e660 自身 callers＝单一共享 0x6f045060**（ws19c 46B＝双旗装载体：6f037350 句柄解析→e5b0(lis,v,flag=0) dir 延迟写→e660(lis,v,flag=1) L 提交写＝E-0247 dir/L join 闭环）。
- **③取消旗写读闭环（任务③定谳；ws16q asm＋Ghidra 伪码双通道＋ws19a 写方＋ws19b 普查）**＝**「两取反旗」实为一旗两测**——fire 三门（族1=6f0370f0/族2=6f037190/族3=6f037140 同构）：前门 MOVZX word [+0x12]→NOT→TEST AL,1→JZ free（**bit16==1→不派发直接 free**）；派发后 MOV dword [+0x10]→TEST bit0（周期旗）→**SHR 0x10→NOT→TEST＝同一 bit16 派发后复检**（回调执行期置位→取消续订）；**R239/R240「低半/高半 bit0 两取反旗」记法勘正＝旗总数 2 非 3（勘误注记三 (b)）**；**bit16 语义名落定＝条目取消旗（cancel）**——写方＝6f0434f0（[entry+0x10] |= 0x10000 幂等门 TEST byte [+0x12],1＋断链＋关联对象释放 DEC+vt slot0＋[this+0x10]&=0xfffffff9；E-0264 V5/E-0313 s13 注销 join＝CAgentTimer 族 cancel 正名）＋6f11f530（+0xbc 薄变体）＋**普查族 18 站**（OR dword [reg+0x10],0x10000 两 ModRM 形全 .text：14+4＝434f0/43b70×2/43a70/0f9220/109e40 排队体〔L1708 在档 join〕/109ef0 撤销体/109f90×2/11df40/11dfc0/11e040/11e060/11f280〔L1708「+0x12 字节&1 门」同旗读方〕/11f530/0fb170/10abb0/11e4b0）；word/byte 小形 14 式全零＝写方独占 dword OR imm32；R240 产品面 ENTRY_FLAG_SUPPRESS join 对合。
- **④e0250 记法勘误裁定（任务④闭合）**＝勘正成立落档（e0250.md 勘误注记节追加：L307「2.13e-6」与 tailchain 摘要 L48「≈2.13e-6」/L102「≈2.133e-6」→应读 ≈8e-7（0x3556bf95 位级 7.9965e-7）；正文行与摘要件 sha 锁 9bfb7005…061 不动原文，注记为裁决记录）；**⑤E-0267 §4 域界沿守（任务⑤）**＝三选择支业务语义名/[请求+0x44] 键域维持沿留原样＋6f0fa0c0/6f1b6dd0 内部不展开。
- **验证**（定向；全量未跑〔多窗口令 2026-12-05；纯取证窗零 crates 故 cargo check 不适用〕）：探针 evidence/parsers/probe_e0231ev12_static.py **64/64**（首跑全绿零自检红——PIN 全机械提取非手抄）→摘要 evidence/summaries/e0231-ev12-static.txt --write/--check 双跑同哈希 sha256=df69b27fbf6501788fd644aa40237680508d5e5eca3b7677d95254bc6de97e58（纯 LF）；raw 三件 sha256 PIN＝ws19a a26b239a…2a70e／ws19b b6b0cdf5…8c44／ws19c 80a5c079…3e696；在库对读件 PIN＝ws16q fc911637…f91214。
- **账目**＝docs/evidence/e0231.md 增补 WS32＋沿留＋勘误注记三（LF 追加 1945→1972 行）＋docs/evidence/e0250.md 勘误注记（LF 追加 1399→1402 行）＋本节（LF 追加）＋docs/tracks/tr-battle.md R248 已取证行插入＋前沿行 R247（前窗 BATTLE-NATIVE-EV）→R248（CRLF 栈顶插入＋1:1 整行替换守恒）＋任务记录 .zcode/plans/wsim-ev12-20261212.md（新件纯 LF）＋evidence/jobs/ 三件＋evidence/raw/ 三件＋evidence/parsers/ 一件＋evidence/summaries/ 一件；EVIDENCE.md/TRACKS.md 索引 token 归收班窗（R186/R189/R224/R242 先例）；他窗在途件（render walk·mod／tick_exec state.rs M 件＋audio-ev7 系未跟踪件＋plan-sess_30216a08 未跟踪件）零触碰零卷入。
- **沿留移交（R248 起）**＝6f3c4e30 括号记录 handler 对象类（[rec+0x8] vt slot9）——39 caller 构造面未走；6f4c0c90 [EDI+0xf0] generator 内嵌组件子对象类（vt slot0）与 [EDI+0x30] owner 回退对象类；流 reader/store 类 RTTI 名（功能性识别在档：E-0210 宿主＋6f2f20e0=[store+0x238]＋E-0319 族）；取消旗写方普查 18 站中 12 体未逐体（6f043b70/6f043a70/6f0f9220/6f109f90/6f11df40/6f11dfc0/6f11e040/6f11e060/6f11f280/6f0fb170/6f10abb0/6f11e4b0——站级在册；6f109e40/6f109ef0 在档 L1708 join）；6f11f280 内 OR 0x10000 站语义（E-0323 ⑹ 域）；6f11e850 内层（'orp^' 记录域两 dword/6f11e680 提交体/6f11fe70/[this+0xd4·d8] 写回消费方/常量窗三槽 0x6fb59468·0x6fbb81d4·0x6fb5945c 语义名）；6f045060 上游 callers；6f053a90 软浮点伴站；dff0 条件提交体（R246 原样）；三选择支业务语义名与 [请求+0x44] 键域（E-0267 §4 域界，原样）；CPmRegion vt 余七槽/读方族十函数全域逐体/[CIpse+0x234] 业务名/池释放侧 freelist 回插体/溢出档 FUN_6f052f30 引擎向量（R239/R240 原样）；R230/R232/R234/R237/R238 沿留原样＋tick 路钩接（tick_consumers 域外）。
## R249（2026-12-12 WSIM-W9 对局线纯消费写码窗：WSIM-EV12（5a1d3915，R248）增补面＋WS31（R246）沿留未消费面消费——①fire 门「两取反旗」→两旗三测勘正落注＋取消旗（cancel）语义名落定＋普查 18 站产品表＋②dff0 双上游两体＋6f045060 双旗装载体＋CPoPosBh 薄宿主/快路体＋CRlProperty::LoadFieldsFromStream＋a480 装载头段＋出参读原语对＋③调度域四体（agl 门句柄槽同步体/Extended vt slot9 装载体/栈临时析构体/引用句柄槽安装原语）＋CAgentTimer vt slot9 新钉＋类属双钉（InstanceGenerator<CBuffCripple> vt+0x4c 算术互证/非槽共享版本括号分派帮助体 39 callers）＋④六汇聚旁站六体＋WS32 调用链新站十件落 region_pool_inner（格域四通道更新对/区间移除/视窗矩形变更扫域界沿守）＋grow 助体闭合＋memset 内层＋⑤阈值双源定谳落注＋e0250 ≈8e-7 勘误对齐＋「零元」→L 槽正名候选注；纯消费零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准哈希动前 sha256sum 实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a）
---

- **开工与号位**：任务书快照＝台账末节 R248（WSIM-EV12 5a1d3915）；开工实读末节 R248 零漂移＝零转窗顺延实取 **R249**；查库先行＝WS31/WS32 全谱在库（e0231.md L1926–L1972＋e0250.md L1400–L1402）零新取证面；e0231/e0250 消费注记盘点＝本档注记止于七（W8 R245）＝正常消费窗非 R218/R202 降级；哨兵 clean（开工 HEAD 810c5b45 AUDIO-REG-FIX-W 后）；班中并行 menu 窗在途件破 lib 编译（menuflow/window.rs 系 M 件他窗域零触碰）＝验证按隔离树配方执行（git archive HEAD＋叠加本刀触及件＋独立 target）。
- **消费落点（行为零改动＝注记/登记面级）**：①request_queue.rs＝fire 门四注（`fire_gate_decision`/`FireGateOutcome`/`FIRE_GATE_WORD_GATE_OFFSET`/`ENTRY_FLAG_SUPPRESS`）按勘误注记三 (b) 重写＝旗总数 2 非 3＋SHR 0x10 后门与前门同指 bit16（一旗两测）＋bit16 语义名＝条目取消旗（写方 [`FN_PROV_CANCEL_PRIMITIVE`](0x6f0434f0 59B 幂等门/置旗 0x10000/断链/引用释放/清 bit1·bit2)＋[`FN_PROV_CANCEL_THIN`](0x6f11f530 28B)＋`PROV_CANCEL_FLAG_CENSUS` 18 站产品表＝ws19b 两 ModRM 形 14+4 逐位对合）＋FN_PROV_ENQUEUE/COMP_ENQUEUE_ZERO_CELL/COMP_MIRROR_SIBLING 普查成员站 join；②WS31/WS32 新登记面节（request_queue.rs）＝e5b0/e660 dir·L 写变体（E-0247 L180 槽 join）＋6f045060 双旗装载体（dir flag=0 延迟写/L flag=1 提交写）＋6f11f510 CPoPosBh vt+0x48 薄宿主＋6f11ea40 快路体＋6f10d700 CRlProperty::LoadFieldsFromStream（CRlProperty@NIpse vt+0x28）＋6f10a480 装载头段（callers 11 站）＋d4c0/d4f0 出参对＋6f037be0 'agl' 门句柄槽同步体＋6f0380b0 引用句柄槽安装原语＋6f043590 Extended vt slot9 装载体＋6f042e10 栈临时析构体＋CAgentTimer vt slot9 新钉（[0x6f952570]=0x6f043530）＋6f4c0c90＝InstanceGenerator<CBuffCripple> vt+0x4c（vft 0x6f9cfa98＋xref 0x6f9cfae4=vft+0x4c 算术互证）＋6f3c4e30＝非槽共享版本括号分派帮助体（39 callers/xrefs 41 全 .text）＋PROV_INSERT_CALLERS 注 param_1 身份＝CPoPosBh@NIpse（WS31 ⑦）＋THRESHOLD_LIS_LIVE_COMMIT_CALLERS 注升级＋CAGENT_TIMER_CLOCK_SEL_SHELL_CALLERS 注升级＝1 直调＋2 slot9 虚调＋阈值谓词注＝两槽两源两谓词（eps=[0x6fbc5fd8]=0.005f vs ε=DAT_6fb59470≈8e-7，e0250.md 勘误注记对齐）＋「零元」→L 槽正名候选注；③region_pool_inner.rs＝QUERY_SOFTMUL_CROSS_STATIONS 注升级（六体体级 WS31 ⑤）＋新登记面节＝六体常量（6f108780/6f1096d0/6f109bc0/6f10bfc0/6f10cc20/6f11d0b0）＋WS32 ① 调用链（6f1081d0 格窗重标/6f109830·6f109910 格域四通道更新对＋双位域位形常量＋固定表 0x6fb66dd8..de4/6f035c60 区间移除 memmove IAT/6f0faed0 视窗矩形变更扫＝E-0267 §4 域界只登记调用形）＋6f053b90 int→float 方向勘正（勘误注记三 (a)）＋6f03ebf0 pos(v) join＋grow 助体闭合（6f1a7410=0x174/6f1a73f0=0x6f964dfc/6f1a75c0 快路壳注升级/6f1a74d0/6f1a7550 内层）；④mod.rs＝「三旗决策」记法对齐＋WS31/WS32 消费索引行；⑤R248 沿留新面登记不取证（6f3c4e30 handler 对象类/6f4c0c90 子对象类/流 reader RTTI/取消旗 12 体/6f11e850 内层/6f045060 上游 callers/6f053a90 伴站/dff0 条件提交体/三选择支域界）——沿留清单落注归下一取证窗。
- **验证**（定向；全量未跑〔多窗口令 2026-12-05〕）＝`battle_wsimsub_e0231` 91→**100/100**（O 节 o0–o8 九测：o0 摘要/探针/raw 钉值全链＋o1 取消旗写读闭环（census 18 站逐位＋word/byte 14 式全零＋一旗两测位算）＋o2 dff0 双上游/双旗装载体＋o3 CPoPosBh/装载链/a480 callers 11 站＋o4 类属三验（slot19 算术互证/xrefs 41 全 .text/vtable dword 零命中）＋o5 六旁站 ws18e 站级＋o6 调用链 ws19a 站级＋四通道位形位算＋o7 朝向查询/grow/memset＋o8 勘误+消费注记+台账+前沿 token＋旧读法残留四检查；隔离树跑＝git archive 810c5b45＋叠加本刀触及件＋独立 target）＋`cargo check -p war3 --lib` 隔离树 EXIT=0＋rustfmt 触及件幂等＋行尾守恒＝e0231.md 纯 LF 1972→1985（+13/0）＋台账 LF 追加＋tr-battle 纯 CRLF 整行替换守恒＋触及 rs 件纯 LF。
- **账目**＝docs/evidence/e0231.md（消费注记八；LF 尾追加 1972→1985 行）＋本节（LF 追加）＋docs/tracks/tr-battle.md（R249 已取证行插入＋前沿行 R248→R249 CRLF 1:1 整行替换守恒）＋crates/war3/src/world_runtime/world_sim_sub/{mod.rs,request_queue.rs,region_pool_inner.rs}＋crates/war3/tests/battle_wsimsub_e0231.rs（O 节 7515 行）＋任务记录 .zcode/plans/wsim-w9-20261212.md（新件 LF）；零 evidence/jobs·raw·parsers·summaries 新件（纯消费窗零 REA job）；EVIDENCE.md/TRACKS.md 索引 token 归收班窗（R186/R189/R224/R242 先例）；他窗在途件（render walk·mod/tick_exec state.rs/menuflow 系 M 件＋plan-sess/poltest/zone-probe/e0340 系未跟踪件）零触碰零卷入。
- **沿留移交（R249 起）**＝R248 沿留全谱原样接转（R248 节沿留移交行）：6f3c4e30 括号记录 handler 对象类（39 caller 构造面未走）＋6f4c0c90 [EDI+0xf0] generator 内嵌组件子对象类与 [EDI+0x30] owner 回退对象类＋流 reader/store 类 RTTI 名＋取消旗写方普查 12 体未逐体（6f043b70/6f043a70/6f0f9220/6f109f90/6f11df40/6f11dfc0/6f11e040/6f11e060/6f11f280/6f0fb170/6f10abb0/6f11e4b0——站级在册；6f109e40/6f109ef0 在档 L1708 join）＋6f11f280 内 OR 0x10000 站语义（E-0323 ⑹ 域）＋6f11e850 内层（'orp^' 记录域两 dword/6f11e680 提交体/6f11fe70/[this+0xd4·0xd8] 写回消费方/常量窗三槽 0x6fb59468·0x6fbb81d4·0x6fb5945c 语义名）＋6f045060 上游 callers＋6f053a90 软浮点伴站＋dff0 条件提交体（R246 原样）＋三选择支业务语义名与 [请求+0x44] 键域（E-0267 §4 域界，原样）＋CPmRegion vt 余七槽/读方族十函数全域逐体/[CIpse+0x234] 业务名/池释放侧 freelist 回插体/溢出档 FUN_6f052f30 引擎向量（R239/R240 原样）＋R230/R232/R234/R237/R238 沿留原样＋tick 路钩接（tick_consumers 域外）。

## R250（2026-12-12 E-0340EV2 对局线纯取证窗·班中改号（初取 R249 与 WSIM-W9 消费窗并行同号，其先落库＝本窗顺延改号 R250；台账取号错开注记）：E-0340 增补二＝位串域定名＋morph 链＋峰值链＋0xa9/0xaa 消费链＋D2 41 宿主命名类批注＋0x80268 join——零桥 REA 八 job e0340p..w＋在库 raw 复验探针 84/84）
---

- **开工与号位**：任务书快照＝台账末节 R247（E-0340EV2 任务书）；开工实读末节 R248（WSIM-EV12 已落库）＝顺延实取 R249；班中 WSIM-W9 消费窗先落库 R249＝按现读改号 **R250**（取号错开注记在节与认领行）；War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a 动前 sha256sum 实跑一致；哨兵 clean；查库先行七处在库命中零重证（e0242 键域/e0247·0248 stat 链/e0257 fact C·D·E/e0309 报错码/e0333 格选址）＋在库 raw 复用（R247 e0340e..h/m 全量伪码 85 宿主零重投）。
- **①位串域定名（最大勘正面）**＝**CUnit+0x248＝单位分类位和**（12 词位表 0x6fb69e98：giant0x1/undead0x2/summoned0x4/mechanical0x8/peon0x10/sapper0x20/townhall0x40/ancient0x80/neutral0x100/ward0x200/standon0x400/tauren0x800；FUN_6f666c10 位 OR→record+0x1c8→morph 经 FUN_6f65aea0 struct+0x5c 拷贝；E-0309 &0x200＝ward 店拒/E-0257 bit3·5·7＝mechanical·sapper·ancient 三重 join）＋**CUnit+0x24c＝targType&0x1e**（record+0x1b4；FUN_6f67c110 条件 setter 拷贝）；Balance 记录 +0x380 复合型别词串双遍解析（12 词位 OR＋分类器表A 0x6fb6a278 五类词 fourCC→记录五槽 {c1 armor→+0x24c,c2 artillery→+0x254,c3 melee→+0x248,c4 ranged→+0x250,c5 caster→+0x258}＋token 表 +0x238/23c）；**A1/A2 宿主翻正**＝6f643580=CUnit ctor/6f64e810=记录装载体/6f682b00=CUnitDatabase ctor/6f66f310=存档流装载体（CSaveGame.h；0x80234..0x80258=0x400；版本门 0x1784）——A2「强候选 13 站」收窄为正证据 {ctor2＋存档2＋morph1}。
- **②A3 morph 定谳**＝FUN_6f653220＝CUnit 类型替换实现体（param_1==[CUnit+0x30] 门；FUN_6f652c80 旧类型 supply 调整；AUAbilReplaceInfo 能力替换清单＋'AInv' 快表重查；hero 型门 fourCC 高字节∈['A','Z']；+0x2f8/2fc float 相等门选回调精名沿留）；**callers 12 站全 ability/order 域**（0x6f4e2c00 代表站体级 [this+0xdc]&[+0xd8] 门）。
- **③峰值链定谳（任务⑤）**＝stat 读核 FUN_6f039860 asm 5 式（[ECX+8]/[ECX+0xc]→6f037350→[resolved+0x78]）；**+0x248 臂格＝P+0x80 供给格**（SUB EDI,-0x80；delta=FUN_6f662900=记录[0x18]）→**CPlayerWar3+0x248＝食物供给历史峰值**；**+0x24c 臂格＝P+0x90 食物占用格**（FUN_6f23dac0 asm LEA ECX,[EBX+0x90]×3；delta=FUN_6f662960=记录[0x17]）→**CPlayerWar3+0x24c＝食物占用历史峰值**；E-0333 ①②格 join＋**E-0247「赏金」label 勘误候选**（归其窗）；CPlayerWar3 ctor 6f2387b0 零 init 峰值域。
- **④0xa9/0xaa 消费链（负观察闭合）**＝归一体 FUN_6f4e69f0（cmp 0xa9@0x6f4e6a0d/0xaa@0x6f4e6a14 同宿主；白名单 {0,0x96,0xa2,0xa9,0xaa,0x36}→0x73 兜底；零 E8 caller 沿留）＋三 caller 全静默（6f3d80b0 前置门 abort/6f419eb0→FUN_6f41d400 选择槽剔除/6f3dfda0）；'Not enough' 零命中＝文案表未取得（W3 不变）。
- **⑤D2 41 宿主全批正证据域注记**＝0x6f0a/0b（CListBoxItem 引用计数槽/双击防抖 GetTickCount→+0x248<300ms/CEditBox 布尔自 float）＋0x6f23/24（CPlayerWar3 ctor/峰值体/存档流）＋0x6f28-2c（CMapPreferenceBox/CTimerTextFrame/计时器 setter·复位/流读装载带×6＋失败全释放/CBattleNetChatPanel/CMainMenu/CScoreScreen/屏构建 PlayGameButton·CancelButton/渲染清理对）＋0x6f34-36（CGameUI ctor·dtor/6f353280·6f3532c0 定时器句柄槽 4.0f 配对＝island3 语境补全/CWorldFrameWar3）；宿主实例命名沿留。
- **⑥0x80268 join（纯 join 零新取证）**＝6f262a60=CGameState ctor（+0x244 内嵌 CGameVarChangedEvent，[域+0x24c]=0x80268 键预置）＋6f269860=VM 串数组写回调B（E-0242 事实1/3）——D1o 事件态对象域闭合。
- **验证**（定向；全量未跑〔多窗口令 2026-12-05；纯取证窗零 crates 故 cargo check 不适用〕）：探针 evidence/parsers/probe_e0340ev2.py **84/84 PASS**（断言全机械取自 raw；班中自检红 6 笔全自身笔误修正后绿）→摘要 evidence/summaries/e0340ev2-attack-domain-close-static.txt --write/--check 双跑同哈希 **sha256=64cbb5bf999fc6fe1bb0df168b8091fc4afc1ae5f05b9e0c06c1da07e0f34f97**＋行尾守恒＝e0340.md 纯 LF 91→160 行（CR=0）/本节 LF 追加/tr-battle.md 纯 CRLF 整行操作；零 crates 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。
- **账目**＝docs/evidence/e0340.md（增补二；LF 追加 91→160 行）＋本节（LF 追加）＋docs/tracks/tr-battle.md（R250 已取证行插入＋前沿行 R249→R250 CRLF 1:1 整行替换）＋evidence/jobs|raw 各八件（e0340p..w）＋evidence/parsers/probe_e0340ev2.py＋evidence/summaries/ 一件＋任务记录 .zcode/plans/e0340ev2-20261212.md（新件）；EVIDENCE.md/TRACKS.md 索引 token 不在本窗文件域（归收班窗 R186/R189/R224/R242 先例）。
- **沿留移交（R250 起）**＝记录五 token 槽（+0x248..+0x258 fourCC）消费方＋Balance +0x380 列名（SLK 头）＋0x2f8/0x2fc 精名＋6f4e69f0 虚槽定位与 0x73 消费方＋0xa9/0xaa→文案静态表（负观察后无新线索；可见反馈候选＝命令卡闪烁/音效）＋'standon' 词形位级复验＋D2 宿主级对象实例命名＋morph 12 caller 逐体（代表站 6f4e2c00 在档）＋FUN_6f65aea0 getter 族逐体＋R247/R248/R249 沿留原样接转。
## R251（2026-12-12 WSIM-W10 对局线纯消费写码窗：消费 059ed7d1（E-0340EV2，R250）E-0340 增补二攻击域定谳面——①位串域定名落 unit_attrs（12 词位表常量＋targType 掩码＋头注五槽面）＋②morph 链登记面（morph_chain_va 六锚）＋③峰值链落 economy 头注（CPlayerWar3+0x248 供给峰值定名未承载登记/+0x24c 占用峰值升级）＋④A2 宿主翻正登记面（unit_lifecycle_va 五锚）＋0xa9/0xaa 负观察闭合注＋赏金 label 勘误候选交叉注（attack_chain/death＋e0247.md 勘误注记二三段式）＋⑤R250 沿留登记不取证；纯消费零 REA job、零新 E-ID、零行为改动、零 War3.exe 启动/attach、零运行期探针、零视觉判读；基准哈希动前 sha256sum 实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a）
---

- **开工与号位**：任务书快照＝R250；开工实读台账末节 R250（E-0340EV2 已落库，消费记录盘点零重复）＝顺延实取 **R251**（无同号碰撞零转窗）；War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a 动前 sha256sum 实跑一致；哨兵 clean；查库先行＝e0340.md 增补二现文＋evidence/summaries/e0340ev2-attack-domain-close-static.txt（sha256 64cbb5bf…34f97 复算一致）＋probe_e0340ev2.py（sha256 ff651cee…89262）＋e0247.md 现文＋raw e0340q 体级复读（FUN_6f662900 伪码：DAT_6fbec48c+(DAT_6fbec494&hash)*0xc 桶走查＋FUN_6f17a710() 哈希与 in_ECX 双键比对命中返 node[0x18]——体级机制与「赏金」label 分立，勘误对象＝业务名非机制）；零 REA job、零新 E-ID。
- **①位串域定名落注**＝`unit_attrs/predicates.rs` 新登记 `CLASS_WORD_BIT_TABLE_6FB69E98`（12 词位 {词,位} 0x1..0x800 全表＝giant0x1/undead0x2/summoned0x4/mechanical0x8/peon0x10/sapper0x20/townhall0x40/ancient0x80/neutral0x100/ward0x200/standon0x400/tauren0x800＋E-0309 ward 店拒/E-0257 fact E bit3·5·7 join 注＋与 0x6f966448 九型掩码表子集关系在注）＋`TARGTYPE_LOAD_MASK_0X1E`（targType&0x1e；record+0x1b4→FUN_6f67c110 条件 setter 链在注）＋`unit_attrs/mod.rs` 档头消费段（CUnit+0x248＝分类位和/CUnit+0x24c＝targType&0x1e 定名＋Balance 记录 +0x380 复合型别词串五 token 槽 {c1 armor→rec+0x24c,c2 artillery→+0x254,c3 melee→+0x248,c4 ranged→+0x250,c5 caster→+0x258}＝W1' 记录侧不并入 CUnit 建模消费方沿留）。
- **②morph 链登记面**＝`unit_attrs/mod.rs` 新 `morph_chain_va` 六锚（FUN_6f653220 体级九步序〔门 param_1==[CUnit+0x30] 直退→读旧 byte[+0x248]{bit0x10→6f67ff30(1)/bit0x40→6f680380(1)}→6f652c80 旧类型 supply 调整→6f65aea0 记录装载体→逐域拷贝（+0x248←struct+0x5c/+0x24c←6f67c110(struct+0x78)＝targType&0x1e/+0x2f8·0x2fc 两 float 相等门选回调精名沿留）→AUAbilReplaceInfo 能力替换清单＋'AInv' 快表重查→hero 型门〔fourCC 高字节∈['A','Z'] 0x1a 窗〕→选择/声音/HUD 刷新→6f1c3330([单例+0x28])→[P+0x34] 门→新 byte[+0x248]&0x40→6f680380(0)〕＋6f652c80＝MORPH_OLD_TYPE_SUPPLY_ADJUST＋6f65aea0＝MORPH_RECORD_STRUCT_LOADER＋6f67c110＝TARGTYPE_CONDITIONAL_SETTER＋6f53b6f0＝AINV_QUICKTABLE_FOURCC＋代表站 6f4e2c00＝MORPH_CALLER_REPRESENTATIVE〔[this+0xdc]&[+0xd8] 门∧[unit+0x5c]&0x100==0〕）＋`unit_anim/switch.rs` SWITCH_HOSTS 注升级（宿主记法维持）。
- **③峰值链落注**＝`economy.rs` 档头 E-0340EV2 ③ 段（stat 读核 FUN_6f039860(ECX=&格)＝6f037350([格+8],[格+0xc]) 解析→[resolved+0x78]＋写核 6f039900 同径＋6f10d5d0(旧,0) 变更通知；**CPlayerWar3+0x248＝食物供给历史峰值**〔+0x248 臂 5 宿主：ECX=P+0x80 供给格（E-0333 ② join）/delta=FUN_6f662900=record[0x18]＝FOOD_MADE_TAIL；死亡 bit0x800 门 stat−=/落地·增臂 stat+=/转移 FUN_6f67b5b0 三臂 −旧/+新；峰值 max 形减臂同形〕〔**未承载登记**——供给格 +0x80 未建模，承载刀与 E-0333 资源链合读＝W2'〕；**CPlayerWar3+0x24c＝食物占用历史峰值**〔FUN_6f23dac0(ECX=P,delta) asm LEA ECX,[P+0x90]×3＝占用格（E-0333 ① join）/delta=FUN_6f662960=record[0x17]＝FOOD_USED_TAIL；既有 food_peak 字段定名升级；死亡 bit0x200 门 FUN_6f23dac0(−FUN_6f662960())〕；计数器双源=objdb 记录相邻双字 [0x17]/[0x18]（record+0x5c/+0x60）；ctor 6f2387b0=[0x88..0x96] 连续零 init；callers 12 站）；food_delta/food_peak doc 同步（「返回新 RAW 值」勘正）。
- **④A2 宿主翻正＋0xa9/0xaa 负观察**＝`unit_attrs/mod.rs` 新 `unit_lifecycle_va` 五锚（FUN_6f643580=CUnit ctor〔CSelectable→CUnit vftable；[0x92]/[0x93]=0 出生零 init＋[0x94]/[0x95]=−1 哨兵对〕/FUN_6f64e810=objdb 单位类型记录装载体〔SLK 四源门 {4=Balance,3=Weapons,2=Abilities,1=UI}；**对象=记录非 CUnit 实例——A2 翻正**〕/FUN_6f682b00=CUnitDatabase ctor〔RTTI 直名；[0x91]=−1 哨兵〕/FUN_6f66f310=CUnit 存档流装载体〔CSaveGame.h 路径串×2；+0x248/+0x24c 流读 in_ECX[0x92]/[0x93]；stat keys 0x80234..0x80258 置 0x400＋版本门 0x1784 加载 0x80319..0x80328〕/FUN_6f66c930=初始化器〔A1 原样〕——位串生产链＝出生零 init→记录拷贝→存档读回；A2「强候选 13 站」收窄为正证据 {ctor 2＋存档流 2＋morph 1}）＋`attack_gate_hosts.rs` attack_query 判读注升级＝0xa9/0xaa 消费链负观察闭合（产出码∈白名单 {0,0x96,0xa2,0xa9,0xaa,0x36} 经归一体 FUN_6f4e69f0 直通其余→0x73 兜底〔cmp eax,0xa9@0x6f4e6a0d/cmp eax,0xaa@0x6f4e6a14 同宿主；零 E8 caller＝虚槽进入/未挂接沿留〕＋三 caller 全静默消费〔6f3d80b0 前置门 abort/6f419eb0→FUN_6f41d400 选择槽遍历剔除（非文案路）/6f3dfda0 薄壳族〕＋'Not enough' 全档零命中＝码→文案静态表未取得〔UNPROVEN 沿留；可见反馈候选＝命令卡闪烁/音效〕——判读标签维持注释级，行为面＝R30 asm 转录不变〔W3〕）。
- **勘误候选交叉注（行为零改动）**＝`attack_chain.rs::FN_BOUNTY_READ`/`attack_chain/death.rs::{bounty_gold,BountyAwarded}` 三处注释级 label 勘误候选交叉注（FUN_6f662900＝record[0x18] 供给量读/读方格＝P+0x80 供给格——「赏金」语义候选不成立）＋`docs/evidence/e0247.md` 勘误注记二（三段式＝勘误条目＋勘误依据＋生效范围；勘误对象＝「单位赏金」业务名 label——体级机制描述「DAT_6fbec48c/0xc 步长桶」与记录 [0x18] 读法并容〔哈希读→node[0x18]〕；归 E-0247 归属窗裁定，字段重命名归后续该域消费窗；CRLF 280→286）＋`docs/evidence/e0340.md` 消费注记一（LF 160→171）。
- **⑤R250 沿留新面登记不取证（零触碰接转）**＝记录五 token 槽（+0x248..+0x258 fourCC）消费方/Balance +0x380 列名（SLK 头）/0x2f8·0x2fc 精名/6f4e69f0 虚槽定位与 0x73 消费方/0xa9·0xaa→文案静态表/'standon' 词形位级复验/D2 宿主级对象实例命名/morph 12 caller 逐体（代表站 6f4e2c00 在档）/FUN_6f65aea0 getter 族逐体＋R247/R248/R249 沿留原样接转；⑥0x80268=CGameState ctor 事件键 join（6f262a60/6f269860）＝e0242 域载体（tick_runtime.rs/world_events.rs/script_runtime 系）不在本窗文件域＝登记沿留归其域窗。
- **验证**（定向；全量未跑〔多窗口令 2026-12-05〕）＝隔离树配方（git -c core.autocrlf=false archive 10f4727d＋叠加触及十件＋独立 target）：`cargo check -p war3 --lib` **EXIT=0**（Finished 1m29s）＋新套件 `battle_slot248_e0340ev2` **6/6**（S0 证据钉值/token 面〔摘要+probe 双 sha256 机械复算＋§1-§6 token＋e0247 勘误注记二 token〕/S1 12 词位表+targType 掩码+0x6f966448 子集互证/S2 五 token 槽+分类器表A 词码/S3 morph+lifecycle VA 锚 11 枚/S4 峰值 VA join〔FOOD_MADE_TAIL/FOOD_USED_TAIL/FOOD_DELTA_COMMIT/FN_BOUNTY_READ 四钉〕+Ledger max 形五向量+economy 红线/S5 产品登记面红线〔mod.rs/predicates.rs/gate_hosts/e0340 消费注记一〕）＋同域六套件 **102 测 0 红**（attack_chain_e0257_e0247 47/47＋attack_gate_e0257 16/16＋attack_tail_e0257r32 11/11＋battle_unit_attrs_e0318 7/7＋economy_harvest_e0256_e0258 17/17＋battle_prod_attack_gather_r75 4/4）＋lib 内嵌 economy:: **10/10**＋rustfmt 触及八件 --check 收敛（测试件 --write 后 --check 幂等）＋行尾守恒（mod.rs/switch.rs/death.rs 纯 CRLF；predicates.rs/economy.rs/attack_chain.rs/attack_gate_hosts.rs/测试件纯 LF；e0340.md LF 160→171；e0247.md CRLF 280→286；台账 LF 追加；tr-battle.md CRLF 69→70 整行操作）＝班中自检红 5 笔全自身笔误（format 占位 {词,位} 未转义/any 闭包 m 未解引用/s4·s5 token 跨行断词与词串不匹×3）核自己修正后全绿。
- **账目**＝crates/war3/src/world_runtime/{unit_attrs/mod.rs,unit_attrs/predicates.rs,unit_anim/switch.rs,economy.rs,attack_chain.rs,attack_chain/death.rs,attack_gate_hosts.rs}（注记/登记面级零行为）＋crates/war3/tests/battle_slot248_e0340ev2.rs（新件）＋docs/evidence/e0340.md（消费注记一）＋docs/evidence/e0247.md（勘误注记二）＋本节＋docs/tracks/tr-battle.md（前沿行 1:1 重写＋R251 已落码行插入）＋任务记录 .zcode/plans/wsim-w10-20261212.md（新件）＋.local/wsim-w10/ 工具脚本与隔离树（不入仓）；EVIDENCE.md/TRACKS.md 索引 token 归收班窗（R186/R189/R224/R242 先例；evidence_index_format 未跑＝索引表零触碰）；他窗在途件（menuflow 系＋bin/game_client 系＋render walk·mod＋tick_exec state.rs M 件＋plan-sess/poltest/e0340 系未跟踪件）零触碰零卷入；本节所引行号为 2026-12-12 快照随编辑漂移以符号名检索为准。
## R252（2026-12-12 E-0340EV3 对局线纯取证窗：E-0340 增补三＝morph callers 逐体＋getter 族逐体＋五槽读方普查＋+0x380 列名 join＋0x2f8/0x2fc 精名＋0xa9/0xaa 虚槽定位 CAbilitySoulTrap slot251＋E-0247 勘误收口＋standon 位级——零桥 REA 九 job e0340x/y/z/aa/ab/ac/ad/ae/af/ag＋零桥 SLK 语料探针；R250 沿留全谱七项闭合）
---

- **开工与号位**：任务书快照＝R251；开工实读台账末节 R251（零漂移）＝顺延实取 **R252**（无同号碰撞零转窗）；War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a 动前 sha256sum 实跑一致；哨兵 clean（开工 HEAD=6b375c82）；查库先行九处在库命中零重证（e0340p/q/s/t/u/v/w raw＋e0340e/g 宿主伪码 6f64e810/6f653220 全体＋e0340v 表A/xrefs/分隔串＋E-0257 增补七＋E-0247 勘误注记二＋E-0309/E-0333）；零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读。
- **①morph callers 12 站逐体**＝11 体逐体（job e0340x batch_decompile×2）＋代表站 6f4e2c00 在库：全 12 站 flagword 实参形逐体在档 {0x522 基形/0x101/0x102/0x1040/0x1022/0x503|0x20/0xb00|0x522}＋float 距离门实参（6f589c70 |dx−f|<0.05）；**两大体 0x6f624090（279 行）/0x6f62e960（241 行）＝AUAbilReplaceInfo 能力替换宿主**（FUN_6f46f440 'AInv' 快表重查 ×8/×6）；共享旁站 FUN_6f038ae0/6f358980/6f668890/6f40a980＋record getter 族 6f64d530/580/d430。
- **②getter 族 68 体逐体**＝job e0340y 34+34：全族定性＝**objdb 哈希查表包装体**（FUN_6f17a710 键哈希〔asm 键形=ECX=&对象 id〕＋DAT_6fbec48c/(DAT_6fbec494&hash)*0xc 桶走查＋node[0]==hash∧node[5]==in_ECX 双键——与 FUN_6f662900 同形族）；形态计数 62 哈希形＋6 非查表；25 体 node 偏移映射（+0x270/+0x174/+0x218/+0x98/+0x224/+0x1c4/+0x1a8/+0x1f4/+0x1ec/+0x178/+0x1e8/+0x17c/+0x22c/+0x228/+0x230/**+0x21C/+0x220**/+0x170/+0x09c 等）；struct 填充 map＝struct+0x5c←6f652be0(rec+0x1c8)〔在库〕/+0x78←6f65b440(rec+0x1b4)〔在库〕/**+0x184←6f680d40(node+0x21C)/+0x188←6f6786e0(node+0x220)**。
- **③五槽读方普查**＝读形 `8b ?? 48/4c/50/54/58 02 00 00` 五 pattern 524 站（job e0340z）→±20B 窗（job e0340ae）＋capstone 双阶解码 **524/524 全 TRUE_READ**（读形零 FP8 巧合）→provider 归属 **502 站/221 宿主**＋22 站 not_in_procedure（job e0340ag resolve 全数复钉＝数据带/孤儿岛候选）；**fourCC 负观察＝mele/armo/arti/rang/cast 全镜像 .text 零命中**（94 hit 全 .rdata 串）＝五槽无 fourCC 立即数比较消费者；**五槽读 getter 族**＝同哈希查表形 {6f6760d0(+0x250)/6f652b80(+0x258)/6f64cae0(+0x24c)/6f64cb40(+0x254)/6f6716b0(+0x248)}＋6f666cd0=薄委托 6f323570＋**6f667900=直接复合门 ([+0x254]&[+0x250])==0xffffffff→0**；callers 汇合＝**6f3b71a0 消费三 getter**＋6f3aa8e0/6f3b6b70/6f3d7dc0/6f3d7e50/6f3d7ee0/6f526530/6f57dac0；同偏移跨对象域分域沿守（lesson 61；在库 join：6f6693e0=CUnit vt+0x114/峰值域五宿主/6f6bd110 发射编排）。
- **④+0x380 列名 join**＝机制链 asm 体级：6f699500(this=record)=`LEA [ECX+0x380]`→6f68f870／6f68a5f0=`LEA [ECX+0x1ac]`→同 6f68f870；装载体 asm 两调用站同 row ref（[EBP-0x2c]；FUN_6f690fd0 源索引体级 1=UI/2=Abilities/3=Weapons/4=Balance）＝**同列值双拷 record+0x1AC/+0x380**；6f666c10 12 词遍输入=6f68a5f0 返回（0x6f64f2bd-bf ECX 链）＝**12 词位遍与五槽遍同源列**；6f68f870＝SLK 行继承递归解算体（父行链 6f68f0a0→递归→6f6995b0/6f690d20）。语料面（零桥 probe_e0340ev3_slk 9/9）：**UnitBalance.slk X7 'type' 列＝唯一分类复合串列候选级闭合**（18 相异值全普查：'_' x507 占位/'Mechanical' x165/'Mechanical,neutral' x31/…；复合 cell 63；12 词位词 10-11/12；**B 词=0＝标准语料下五槽全零候选**）；表B 词语料载体＝UpgradeData X3 'class'＋UnitWeapons X23 'weapTp1'（artillery）跨表分立；comment(s) 列=注释噪声。**勘正候选（对增补二①）＝分隔串两串分立**：12 词位/targType/blighted 遍=0x6fa4ad60=" ,-\t"（4B `20 2c 2d 09`；xrefs 恰 3 站）／五槽+abilList 遍=0x6f9b7c08=" ,-_\t"（5B 含下划线；xrefs 18 站广布）——增补二①「分隔符 0x6fa4ad60」对五槽遍不成立；resolver 内列身份深链未展开＝未决尾。blighted 词表 0x6fb69f80 七项 {blighted 0x20/unbuildable 0x08/unflyable 0x04/unwalkable 0x02/unamph 0x80/unfloat 0x40/'_' 0x00}＝移动阻挡分类词面（归 E-0259/E-0278 注记）。
- **⑤0x2f8/0x2fc 精名**＝asm 门站 0x6f6541ce MOVSS [EBX+0x2f8]→0x6f6541db UCOMISS [EBX+0x2fc]→LAHF/TEST AH,0x44/**JNP 0x6f654207＝相等臂 PUSH 6f64c6a0**（直落 0x6f6541f4 PUSH 6f64c780＝不等臂）→FUN_6f18edb0 回调包装；回调体＝6f64c6a0 阈值 0.15/1.0→vt+0x8c(5,0x40,1)/(4,0,1) 状态回调／6f64c780 阈值 0.01/1.0＋与 [in_ECX+0xbf]/[0xbe] 二次比较→6f64c440(0x11)/6f6776c0(0x11)；写站＝morph 步④ 0x6f65351d/0x6f65352a←[EBP-0x2c]/[EBP-0x28]＝**struct+0x184/+0x188**（struct 基=EBP-0x1B0）←node+0x21C/+0x220←装载体 puVar7[0x87]/[0x88]=FUN_6f699710/6f6979e0（UI row；包裹体→[ECX+0x47c]/[ECX+0x488]→FUN_6f68f350 UI 列解算体）；两 float 业务列名＝未决（unitUI float 列候选 blend 0.15/scale/maxPitch/maxRoll 等在 SLK 摘要）。
- **⑥0xa9/0xaa 复查＋虚槽定位**＝FUN_6f4e69f0 xrefs 恰 1 站 0x6f9dfb50（e0340v 在库）＝**CAbilitySoulTrap vtable slot 251（vt+0x3EC）**（表基 0x9df764 回走 252 槽／基-4=COL 0x6fa9f270 sig=0／COL+0xC=TD 0x6fb98640／**TD+8='.?AVCAbilitySoulTrap@@'**／表尾名串 'CAbilitySoulTrap' 互证＝RTTI 双通道）；**vt+0x3EC 虚分派站普查=45 站**（ff ?? ec 03 00 00，0x6f3d..0x6f61 广布）＝归一体虚槽消费面站表；0xa9/0xaa 文案映射**第三轮复查零新线索＝闭账维持 UNPROVEN**（可见反馈候选=命令卡闪烁/音效；行为面=R30 asm 转录不变）。
- **⑦E-0247 勘误注记二收口复核**＝产品三处注释级交叉注**已全部消化**（静态探针 S7b-d 机械锚：attack_chain.rs FN_BOUNTY_READ／death.rs bounty_gold／death.rs BountyAwarded＝「E-0340EV2 ③ label 勘误候选」+record[0x18]+P+0x80 供给格+CPlayerWar3+0x248 峰值 join 全在注）；候选状态维持「归 E-0247 归属窗裁定」；e0247.md 本窗零触碰。**＋'standon' 词形位级复验闭合**＝0x6fa4ad50='standon'（7B NUL 尾，e0340w raw）＋语料 type 列 'standon' x3 小写形双源一致。
- **验证**（定向；全量未跑〔多窗口令 2026-12-05；纯取证零 crates 故 cargo check 不适用〕）＝零桥语料探针 probe_e0340ev3_slk.py **9/9**（3 笔自身笔误修正：docstring raw/split 整串分隔符 bug→re 字符集/C3d 口径）→摘要双跑同哈希 **c93c1489…961f**；静态探针 probe_e0340ev3_static.py **65/65**（4 笔自身笔误修正：xrefs/raw job 归属引用×3/S3f 6f666cd0 薄委托计数）→摘要双跑同哈希 **5d1aed59…ccbb**；行尾守恒（e0340.md LF 171→245 追加；台账 LF 追加；tr-battle CRLF 整行；任务记录 LF 新件）；git diff --numstat 增量方向核验。
- **账目**＝docs/evidence/e0340.md（增补三）＋evidence/jobs/{e0340x-ev3-morph,e0340y-ev3-getters,e0340z-ev3-5slot,e0340aa-ev3-colcopy,e0340ab-ev3-colpin,e0340ac-ev3-close,e0340ad-ev3-vtcall,e0340ae-ev3-rwindows,e0340af-ev3-slotgetters,e0340ag-ev3-nullresolve}.json＋evidence/raw/out-2026121204*-e0340[xyzaaabacad]*.json 与 out-2026121205*-e0340[aeafag]*.json（十件，sha256 前缀钉于静态探针 R0）＋evidence/parsers/{probe_e0340ev3_slk.py,probe_e0340ev3_static.py}＋evidence/summaries/{e0340ev3-slk-column-join.txt,e0340ev3-attack-domain-leftovers-static.txt}＋本节＋docs/tracks/tr-battle.md（前沿行整行插入）＋任务记录 .zcode/plans/e0340ev3-20261212.md（新件）＋.local/e0340ev3/ 工具脚本（不入仓）；EVIDENCE.md/TRACKS.md 索引 token 归收班窗（R186/R189/R224/R242 先例）；他窗在途件（render walk·mod/tick_exec state.rs M 件＋plan-sess 未跟踪件等）零触碰零卷入；沿留＝增补三沿留七条（resolver 列身份深链/五槽 221 宿主逐域/morph flagword 位语义/文案表三轮零线索闭账/6f667900 缺省语义/blighted 位语义归域/D2 实例命名）＋R247/R248/R249 沿留原样接转。
## R253（2026-12-12 BATTLE-STATIC-EV 对局线纯取证窗·班中改号（初取 R252 与 E-0340EV3 并行同号，其先落库＝本窗顺延改号 R253；台账取号错开注记）：对局线静态可选沿留清账——BATTLE-NATIVE-EV R247 沿留移交②③④⑤静态可取证项按 tr-battle 待取证行现读逐项三择一＝②运动线静态可选项四件（E-0250 增补九）＋③Queue 槽 0x2100001 定谳（E-0256 增补九）＋④E-0254 投影①对账（已闭零重证）＋E-0261 N1..N9 静态面清账注记＋⑤E-0219 u10 收口（E-0219 增补三）；27 REA job（bstat-a..h＋g2/g3/h2/b2..b10/c2..c7/f2，共享 spool rea-job.mjs 桥热免 open_binary，driver pid 36660）→raw 27 件落 evidence/raw 全零 isError；零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台；基准哈希动前 sha256sum 实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a；哨兵 clean；开工台账末节实读 R251＝快照一致；班中 E-0340EV3 先落库 R252＝本窗撞号顺延实取 R253）：
②E-0250 增补九＝**FUN_6f11a030/6f11a0e0 体级闭**（166B/57B：diff=target−prev 软减×2→|diff|²=x²+y² mul×2/add/sqrt→COMISS [0x6fbb81d4] 门→FUN_6f1b6f70 角度门→[K+0x70]=朝向+无条件 [K+0x80]|=0x10000；a0e0=调 030→[K+0x54/58]←target→TEST bit0x200 未置→FUN_6f116d00(K) 新站旁证；callers 030={6f11a0e0,6f11a5a0}/0e0={FUN_6f115ef0}/f00={自递归,6f118500}；.data 静态初值 d4=0x3fa3faf7/d8=0xf181f53f〔静态≠1.0＝1.0 系初始化站运行期写入，两态分立〕）＋**足迹刷写列缺口**（放置链负观察=vt+0xd8 FUN_6f635de0→vt+0xdc FUN_6f661d60 覆写→CWidget 基实现 FUN_6f633ec0 565B 全链零格写形〔FUN_6f03be10/FUN_6f03baf0/FUN_6f211780 装载+延迟环+架吸附无刷写〕；CPathingFootprint vtable 0x6f970be8 仅两槽 {FUN_6f031fb0 转发/FUN_6f208ad0 析构}=薄包装负观察；overlay 机械新证面=entry 8B{next24|tag8,obj32}/[grid+0x78] 表/[grid+0xb4] 世代戳/obj 域 +0x30·+0x34 bit24·+0x38·+0x40 界＋五原语新钉 FUN_6f0f4fb0 逐格查找/FUN_6f0f6e70 占格点查询/FUN_6f0f6e00 薄包装〔caller 6f0f6e20 零引用沿留〕/FUN_6f0f4ef0 矩形占用校验〔caller=FUN_6f112a60 运动带分派上壳 DAT_6fbc5fe8 跳表〕/FUN_6f0f4cb0 扩容 append〔FUN_6f1a7430 R244 join；callers={6f0f4830,6f0f4ca0,6f0f5230}〕；**0x01-tag 插入站未定位=沿留**，解锁=FUN_6f0f4830/6f0f4ca0 体级+FUN_6f112a60 callers 上溯；imul 0x300 恒量普查零=宽运行期读根因）＋**行走链门控边界精化**（FUN_6f1071d0 219B 全体=[+0x538] 帧计数 0x400 回绕→6f113a60→[+0x38c] 链 6f118970 逐节点→[+0x3b8] 链〔+0x7c 门→6f11a940〕→[+0x3b8] 链 6f1188a0 逐节点=行走带批量站每帧全链走查形→[+0x440] 链 6f11cd10→[+0x53c] 半帧计数→[+0x51c] 链 6f11ca40〔E-0261 事实A5 join〕；体内零批门；上游 6f030850=纯 thunk→FUN_6f26b620 帧泵壳〔6f30e9a0 检+[0x6fbe4fd0] 门→6f27d450〕＝批门不在三层，解锁=帧泵层上溯）＋doo 同链维持 E-0241 未决①不变。
③E-0256 增补九＝FUN_6f41bd40=6B「B8 01 00 21 00 C3」恒量体×唯一引用=槽 xrefs {0x6f9a9910}×imm32 0x2100001 五形（B8/3D/81F8/05/2D）全域（.text 0x6f001000..0x6f890000）零命中×callers(恒量体/6f3ff8a0)=[]×桩 0x6f39c950 xrefs=[]＝**值语义静态到顶**（业务名不可静态取，增补七「语义未证如实承载」维持）；三槽 PE 直读对合增补七（Queue 0x6f9a9910→0x6f41bd40/BuildQueue 0x6f9aa094→0x6f4002d0/Research 0x6f9aa41c→0x6f3dcb10）＝**增补七括注=槽地址非 vt 基址记法勘误候选一**（Queue vt 基=0x6f9a95e4 等）；**消费面勘误候选二（对增补五「0x6f39c954 唯一真站」）**＝`FF ?? 2C 03 00 00` 全带 51 站 capstone 逐站甄别＝真 call [reg+0x32c] 站 42（全寄存器形；含桩站 not_in_proc/morph 体 FUN_6f653220 站 0x6f6538c2/FUN_6f525420 等；增补五只搜 [eax+0x32c] 单形）＋伪影 9（push/inc [reg+0x32c] 字节族：0x6f1c24ac=push [edi+0x32c]/0x6f7afa36=inc）；事件锚=FUN_6f406410（0xd01c1→vt+0x32c(param) 返值透传＋槽表 [ECX+0xc6+i*7] vt+0x18 逐槽+DAT_6fbb81d4 门）/FUN_6f406900（0xd0166→vt+0x32c() 返值丢弃；邻臂 0xd0144→vt+0x314/0xd01c4→FUN_6f3ddcc0）＝Queue 恒返非零×Research「0=放行/0xdd/8/9=错误码」约定并存，返值消费在泵上游未逐＝沿留解锁锚；完成③余量不受影响（增补八已闭面不变）。
④E-0254 投影①＝对账已闭零重证（WRES-EV 2026-12-06 §1 FUN_6f0d31d0+FUN_6f190210+CGameUI 每帧总装在档；E-0332 未决①③④⑥运行期项=他机维持零触碰）；**E-0261 沿留 N1..N9 清账注记**＝N1 列缺口收窄（重算族谱五体：FUN_6f112230 121B 门序→6f1122b0 前视 B〔FUN_6f113380=本窗 tag census 命中体/FUN_6f0f6ec0 卸挂+FUN_6f0f4d50 挂载对〕→FUN_6f112460 157B 推进核〔**[comp+0x78]=FUN_6f114230 返值写站 0x6f1124ed**；callers={1122b0,112660,1137c0}〕→FUN_6f114230 262B 裁剪〔+0x60 阵逆走累距 UCOMISS [0x6fbc5fdc] NaN 门+COMISS [0x6fbc66fc] 累计阈〕→FUN_6f112660 重算触发〔[+0x74]=0xffffffff 复位站 0x6f1126da〕；**[comp+0x40] 指针域写站未定位**＝解锁 disp8 `89 4? 40` 普查带 0x6f110000..0x6f120000+114340 callers 上溯）＋N2 闭（FUN_6f115480 416B 逐指令 140 条全转录：步长=[0x6fbb81d8]→距离≤步长返 1→新点=pos+dir×step→跨格 floor/int 判定→FUN_6f114090 方向位→MOVSX [0x6fbc5fe8] 跳表 0x6f115620 四探针 {6f0f5ba0/6f0f5d90/6f0f60d0/6f0f6420}→acc+=[6fbb81d8]；算术全走软浮点六原语族＝「ABI 内联形」疑问收口）＋N3 列缺口收窄（+0x3f8 dword 读 9 站/6 宿主+写 3 站+movss 0/0 非浮点负观察；派发对 FUN_6f10cc20/cce0 callers 恰三共享 {6f10c290,6f10cb20,6f10cbf0}=挤开候选宿主）＋N4 列缺口收窄·候选翻正（FUN_6f668680=序码→布点旗跳表映射体〔字节表 0x6f6686c0 64B 值域 0..4→旗 {0,2,4,6}〕零 record+0x98 读形；+0x98 带内候选恰两站 {FUN_6f65acc0,FUN_6f686030}）＋N5 大体闭合（四入口体+上游 6f030850 thunk→6f26b620 帧泵壳；FUN_6f116110 callers=[] 虚槽承载候选；真帧泵层沿留同②门控锚）＋N6 维持（家族级负观察在档）＋N7 维持（恒等=运行期）＋N8 维持+静态初值补强（PE 读路径锚 [0x6fb593cc]=0.2f 对合勘正30）＋N9 列缺口收窄（钳制对 callers=10 宿主全表：0x6f69 UI 五宿主 {6f69c1b0 1655B/76 块·6f69c830 1557B/76 块独带订单 id {0xd0003,0xd000d}·6f69d360 1442B/51·6f69d910 1435B/50·6f69e240 1315B/57}=同骨架五变体族〔共享 {6f771125,6f7732d0,6f773530,6f773630,6f69b4d0,6f69bc60,6f69f500,自递归}+异构 resolver {6f67e540,6f67e640,6f67e290,6f67e3a0,6f673990}〕；非 0x6f69=6f21ced0/6f21d0a0/6f21d200〔CMoveReq 带，6f21d200←0x6f1e6e80 JASS GroupPointOrder 邻域〕/FUN_6f5dd3d0 零直调=订单回调/FUN_6f8a5f40 编队带 {6f8a65c0,6f8a76c0}；15 站业务名留锚 raw bstat-f2）。
⑤E-0219 增补三＝**u10 闭**（FUN_6f3048c0=13B [56 52 8B F1 E8→FUN_6f04d4f0 89 F0 5E C3]=(ECX=流游标,EDX=&dword 槽) 直调 E-0261 出参读原语对同目标孪生后返游标；caller 恰一=FUN_6f3098d0（typed 分派 5074B/309 块）站恰二 {0x6f30a932,0x6f30a9c7} 零桥 capstone 逐字节〔两臂同形 lea edx,[ebp-0x1fc 系]+lea ecx,[ebp-0x214] 本地流游标→call→FUN_6f02e300 清→公共尾 0x6f30aa8d；dword 槽预载 edi〕＝**读目标定谳=98d0 本地 typed-record 流游标非固定 env 地址**，「env 运行期域」旧记法勘误候选成立；cursor ctor 站=FUN_6f3098d0 前段逐句沿留非阻塞）；任务书「E-0211 u10」指针勘误＝u10 归 E-0219（E-0211 为 JASS 域无 u10）。
验证（定向；全量未跑〔多窗口令 2026-12-05；纯取证窗零 crates 触碰故 cargo 不适用〕）＝零桥探针 evidence/parsers/probe_bstat_ev_static.py（sha256 d42a137c44c8e9c73e4ad0e9c66f926acee1e46d257e0c468a2b2179bf8bf281）145/145 PASS→摘要 evidence/summaries/bstat-ev-20261212.txt（sha256 677fd613f25d6db7da5136215f65b27298b6c1d6e8a6a9f673c2abe20653d1b0）--write/--check 双跑逐字节同哈希（G0 digest+G1 raw 账本 27+S1/S2 u10 体字节与双站解码+S3 编队偏移锚+PE 路径锚+S4 足迹负观察/overlay 机械/S5 恒量体/槽值三钉/imm32 零/51 站甄别 42+9/事件泵+S6 N1 族谱/1071d0 链泵+零批门/6f26b620 壳+S7 N2 逐指令+S8 census 全表+跳表字节表 PE 直读+S9 N9 宿主表+订单 id 锚；班中实录＝首跑 6 红全自身笔误〔体头 8B F1 形误记 89 CE/解码窗 5B 截断/b2-b10 raw 索引混用/imm32 字段名 match_count→matches/真站分类 42 非 12 目测误判/open binary-mode newline〕修正后全绿〔自检红先核自己钉值先例〕）；登记守恒＝git diff --numstat＝e0219 18/0·e0250 62/0·e0256 22/0·e0261 42/0 纯追加＋tr-battle 2/2 整行替换＝零异常删除＋行尾守恒（e0219 纯 CRLF 追加 18 行、e0250/e0256/e0261 纯 LF 追加、tr-battle 纯 CRLF 两行锚替换、台账纯 LF 追加＝补丁脚本断言通道）。
登记面＝docs/evidence/e0219.md（增补三，纯 CRLF 追加 233→251）＋docs/evidence/e0250.md（增补九，纯 LF 追加 1402→1464）＋docs/evidence/e0256.md（增补九，纯 LF 追加 656→678）＋docs/evidence/e0261.md（沿留清账注记，纯 LF 追加 133→175）＋docs/tracks/tr-battle.md（已取证 R253 行插入＋待取证行五处 R253 清账注记＋前沿行 R251→R253 重写含撞号注记，纯 CRLF 71→73）＋evidence/jobs/bstat-*.json 27 件＋evidence/raw/out-20261212*bstat*.json 27 件＋evidence/parsers/probe_bstat_ev_static.py＋evidence/summaries/bstat-ev-20261212.txt＋本节（纯 LF 追加）＋本节（R253 节，接 E-0340EV3 R252 节后）＋任务记录 .zcode/plans/bstat-ev-20261212.md（新件 LF）；EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰（本窗纯取证零新 E-ID＝四档增补挂既有 E-0219/E-0250/E-0256/E-0261 行）。沿留移交＝本窗新四锚（0x2100001 泵上游返值消费链逐体／足迹刷写 0x01 插入站 FUN_6f0f4830·6f0f4ca0 体级＋FUN_6f112a60 callers 上溯／帧泵层批门 FUN_6f26b620 callers 上溯／N9 五宿主 15 站业务名）＋N1 [comp+0x40] 写形普查锚＋N3 九读站三写站逐站甄别＋N4 两候选站甄别＋FUN_6f116d00/FUN_6f20de00/FUN_6f6e20 新站旁证＋u10 cursor ctor 站（FUN_6f3098d0 前段）＋R247/R248/R249/R251 沿留原样接转；他窗在途件（EVIDENCE.md/TRACKS.md M 索引窗域／render walk·mod、tick_exec state.rs M 件／menuflow 系、countdown.rs、evidence e0340 系 jobs raw 未跟踪件＝COUNTDOWN-W、E-0340EV3 域）零触碰零卷入；任务书允许清单「e0211.md」勘误＝实际登记面为上列四档（u10 归 E-0219、②③归 E-0250/E-0256）＋e0254/e0332 零触碰（对账面无新证）。


## R254（2026-12-12 WSIM-W11 对局线双面消费窗：消费 1b99b3ef（E-0340EV3，R252）E-0340 增补三攻击域定谳＋消费 ca7592fe（BATTLE-STATIC-EV，R253）四增补定谳——面A①分隔串两串分立勘误注记一（增补二①旧句升格定谳）＋②五槽读方普查落 unit_attrs/predicates 登记面＋③getter 族 68 体定性登记面节＋④morph 链精名沿留维持＝面B⑤E-0250 增补九落 motion 域登记面注记（编队偏移双体闭/足迹刷写列缺口沿留/行走链批门精化）＋⑥E-0256 增补九落 queue 域登记面（0x2100001 静态到顶＋勘误候选一/二对齐）＋⑦E-0219 增补三 u10 勘误注记落档（产品零触碰）＋⑧E-0261 清账注记对齐（N4 翻正落 formation_band；N2/N9 登记不取证）＋⑨R252/R253 沿留新面登记不取证归下一取证窗；纯消费零 REA job、零新 E-ID、零行为改动、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台）
---

- **开工与号位**：任务书快照＝R253；开工实读台账末节 R253（BATTLE-STATIC-EV 已落库）＝顺延实取 **R254**（无同号碰撞零转窗）；War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a 动前 sha256sum 实跑一致；哨兵 clean；查库先行＝五证据档现文实读（e0340.md 增补三＋e0250.md 增补九＋e0256.md 增补九＋e0219.md 增补三＋e0261.md 清账注记）＋消费记录盘点（五档均无 WSIM-W11 消费注记＝零重复消费）＋产品登记面现文核对六件（unit_attrs/mod.rs 头注 EV2 节／predicates.rs 两常量注／motion_cluster.rs 边界节／motion_walk.rs 链序图与承载边界／formation_band.rs FN_FORMATION_FLAG 注／production_queue/mod.rs vt+0x32c 节）＝零重复取证零重复消费。
- **面A①勘误注记一（e0340.md，LF 追加）**＝分隔串两串分立定谳升格（对增补二①「分隔符 0x6fa4ad60」旧句）：12 词位/targType/blighted 遍=`0x6fa4ad60" ,-\t"`（4B；xrefs 恰 3 站）vs 五槽/abilList 遍=`0x6f9b7c08" ,-_\t"`（5B 含下划线 0x5f；xrefs 18 站广布）——勘误体例三段式（条目＋依据＋生效范围；增补二①原文不动只正名读法）；域界标注（+0x1AC/+0x380 同列双拷、表A/表B 词集、`'_'` 占位跳过门）不变；resolver 内列身份深链未决维持。
- **面A②③④产品登记面对齐（注记级零行为）**＝`unit_attrs/mod.rs` 头注新 E-0340EV3 增补三消费节（CRLF 插入；rustfmt --check 全绿）：②五槽读方普查（读形五 pattern 524 站全 TRUE_READ＋221 宿主同偏移跨域沿守＝不把 502 站宿主直当五槽消费者（W5 契约面）＋fourCC 五值 .text 零命中负观察＋五 getter 族五钉 {6f6760d0(+0x250)/6f652b80(+0x258)/6f64cae0(+0x24c)/6f64cb40(+0x254)/6f6716b0(+0x248)}＋FUN_6f667900 直接复合门 `([+0x254]&[+0x250])==0xffffffff→0`）；③getter 族 68 体定性（objdb 哈希查表包装体族：FUN_6f17a710 键哈希→桶走查→node[0]==hash∧node[5]==id 双键；62 哈希形＋6 非查表；25 体 node 偏移映射 node[N]=record+4N——morph struct 填充 +0x184←FUN_6f680d40(node+0x21C)/+0x188←FUN_6f6786e0(node+0x220)）；④morph 精名沿留维持（0x2f8/0x2fc＝morph 步⑦ selection/动画域回调对：UCOMISS 相等门→FUN_6f64c6a0〔0.15/1.0〕/不等臂 FUN_6f64c780〔0.01/1.0＋二次比较〕；源链 node+0x21C/+0x220→struct+0x184/+0x188→写站 0x6f65351d/0x6f65352a；unitUI 侧列名 resolver 深链未决）；`predicates.rs` CLASS_WORD_BIT_TABLE_6FB69E98 注加分隔串两串分立对齐句（三行）。
- **面B⑤motion 域落注（e0250.md 消费注记十一，LF 追加）**＝`motion_cluster.rs` 边界注记对齐（原「编队方向 FUN_6f11a030 体不在库」更新为体级已闭入注：166B diff 链〔软减×2→|diff|²→COMISS [0x6fbb81d4] 门→角度门 6f1b6f70→[K+0x70] 朝向＋[K+0x80]|=0x10000 脏旗〕＋57B 瞄点回写〔[K+0x54/0x58]←target＋bit0x200 门→6f116d00〕；承载仍不建模＝领队位礼让身份登记未决维持）＋阈值静态两态分立入注（[0x6fbb81d4]=0x3fa3faf7/[0x6fbb81d8]=0xf181f53f≠运行期 1.0＝N8 他机维持）；`motion_walk.rs` 承载边界新增帧泵链序精化注（FUN_6f1071d0=219B 全体链序〔[+0x538] 帧计数 0x400 回绕→6f113a60→[+0x38c] 链 6f118970→[+0x3b8] 链 6f11a940 门→[+0x3b8] 链 6f1188a0 行走带批量站→[+0x440] 链 6f11cd10→[+0x53c] 半帧计数→[+0x51c] 链 6f11ca40〕＋**体内零批门**＝产品 pump_due_batches 每帧一发等价性判定锚上移真帧泵层（FUN_6f030850 thunk→FUN_6f26b620 帧泵壳；解锁=FUN_6f26b620 callers 上溯＝沿留登记不取证））；足迹刷写列缺口＝沿留登记不取证（motion_footprint.rs 增补八 C29 落码面不扩面；0x01-tag 插入站解锁=FUN_6f0f4830/6f0f4ca0 体级＋FUN_6f112a60 callers 上溯）。
- **面B⑥queue 域落注（e0256.md 消费注记五，LF 追加）**＝`production_queue/mod.rs` VT32C_QUEUE_RET 注增补九对合节：值语义静态到顶（imm32 0x2100001 五形 B8/3D/81F8/05/2D 全域零命中＝无比较消费方＋callers(FUN_6f41bd40)=[]＋桩 0x6f39c950 xrefs=[]＋xrefs={0x6f9a9910 槽唯一}＝零运行期写方 vtable 镜像常量；解锁=泵上游返值消费链逐体或运行期观测＝沿留）＋勘误候选二落注（`FF ?? 2C 03 00 00` 全带 51 站甄别＝真 call [reg+0x32c] 站 42＋伪影 9；本桩站 0x6f39c954 属 not_in_proc 标注、桩体在档不变＝FN_VT32C_THUNK 注维持）＋事件锚（FUN_6f406410 0xd01c1 返值透传/FUN_6f406900 0xd0166 返值丢弃＝Queue 恒返非零×Research 0/0xdd/8/9 约定并存、消费在泵上游）＋勘误候选一记法对齐（槽字面地址=槽数据位置非 vt 基址；vt 基 Queue=0x6f9a95e4/BuildQueue=0x6f9a9d68/Research=0x6f9aa0f0；产品 vt+0x32c 偏移记法不冲突零触碰）。
- **面B⑦u10 勘误注记落档（e0219.md，CRLF 追加 251→257）**＝读目标定谳升格（对 0x22 schema 节「dword 读，env 运行期域」与增补二「6f3048c0 dword 读目标=env 运行期域」两处旧记法）：读目标＝调用方传入流游标对象（98d0 栈上本地 typed-record 流游标）——依据＝增补三体级（FUN_6f3048c0 13B 直调 6f04d4f0＋caller FUN_6f3098d0 站恰二 {0x6f30a932,0x6f30a9c7} 两臂 `lea edx,[ebp-0x1fc]`/`lea ecx,[ebp-0x214]` 本地流游标）；生效范围＝两处旧句原文不动＋bac0 流宿主 env+0x628/0x62c 游标对（u5）与其余 env+ 域记法不受影响＋产品侧 6f3048c0 零引用（grep 实证）＝零触碰只落档；u10 沿留余 cursor ctor 站（FUN_6f3098d0 前段）原样接转。
- **面B⑧E-0261 清账对齐（e0261.md 消费注记二，LF 追加 175→184）**＝`formation_band.rs` FN_FORMATION_FLAG 注 N4 翻正落地（原「formation 字段 +0x98 消费候选=沿留 N4」勘正＝FUN_6f668680 序码→布点旗跳表映射体〔ECX 0..0x3f→字节表 0x6f6686c0 64B 值域 0..4〔表值 1/2/3→旗 6/4/2，0/4→旗 0〕→跳表 0x6f6686ac；零 record+0x98 读形〕；值=宿主域供给承载不变＋+0x98 带内 dword 读候选两站 {FUN_6f65acc0, FUN_6f686030} 留锚＝沿留）＋N2 闭（FUN_6f115480 140 条全转录；产品步进承载 C18..C21 契约不变零受影响句）＋N9 宿主全表登记（产品零受影响承载面）＝均登记不取证。
- **⑨沿留登记不取证归下一取证窗**＝面A 增补三沿留七条（resolver 列身份深链/五槽 502 站 221 宿主逐域/morph flagword 位语义与两大体逐句/0xa9-0xaa 文案表三轮零线索/FUN_6f667900 缺省语义与 FUN_6f044150 尾调/blighted 词表位语义归 E-0259-E-0278/D2 宿主实例命名）＋W4..W7 契约余量；面B＝0x01-tag 插入站＋真帧泵层批门（FUN_6f26b620 callers 上溯）＋0x2100001 泵上游返值消费链逐体＋N1 [comp+0x40] 写形普查＋N3 九读站三写站逐站甄别＋N4 两候选站甄别＋N9 15 站业务名＋u10 cursor ctor 站＋doo 同链 E-0241 未决①＋R247/R248/R249/R251/R252 沿留原样接转。
- **验证**（定向；全量未跑〔多窗口令 2026-12-05〕）＝隔离树配方（git -c core.autocrlf=false archive ca7592fe＋叠加触及六件 .rs＋独立 target .local/wsim-w11-20261212/target）：`cargo check -p war3 --lib` **EXIT=0**（Finished 1m44s）＋触及域定向套件八件全绿（%TEMP%\wsim-w11-20261212\ 拷 exe 通道 cwd=隔离树根：battle_slot248_e0340ev2 6/6＋world_formation_melee_e0253 4/4＋battle_prod_attack_gather_r75 4/4＋economy_harvest_e0256_e0258 17/17＋motion_walk_e0250 8/8＋motion_chain_e0250 3/3＋motion_pathclose_e0250 19/19＋battle_unit_attrs_e0318 7/7＝68/68 零环境缺席红）＋lib 内嵌 production_queue 单测 8/8（war3 lib 测试件 filter=production_queue；1118 filtered out）＋rustfmt 触及六件 --check 幂等全绿（班中一笔自身笔误：unit_attrs/mod.rs 插入节尾多一空行致 rustfmt --check 红＝单 CRLF 删补修正后绿）＋行尾守恒（六件 .rs：mod.rs 纯 CRLF 1032/余五件纯 LF；五证据档：e0340 LF 245→259/e0250 LF 1464→1474/e0256 LF 678→688/e0219 CRLF 251→257/e0261 LF 175→184；tr-battle CRLF 72→73；台账 LF 追加）＝补丁脚本断言通道（append_evidence.py/insert_unit_attrs.py/insert_trbattle.py/append_ledger.py 留 .local/wsim-w11-20261212/ 不入仓）。
- **账目**＝crates/war3/src/world_runtime/{unit_attrs/mod.rs（25/0 纯插入）,unit_attrs/predicates.rs（3/0）,motion_cluster.rs（9/3）,motion_walk.rs（8/0）,formation_band.rs（5/1）,production_queue/mod.rs（12/0）}＝numstat 实读零异常删除＋docs/evidence/{e0340.md 14/0,e0250.md 10/0,e0256.md 10/0,e0219.md 6/0,e0261.md 9/0}纯追加＋docs/tracks/tr-battle.md（前沿行 R254 插入 1/0）＋本节（LF 追加）＋任务记录 .zcode/plans/wsim-w11-20261212.md（新件 LF）＋.local/wsim-w11-20261212/（补丁与隔离树，不入仓）；EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰；他窗在途件（render walk·mod/tick_exec state.rs M 件＋班中现身 menuflow countdown 系 M 件〔E-0341EV2 域〕＋e0341ev2 系未跟踪证据件＋pkg-fix/plan-sess 未跟踪件）零触碰零卷入。

## R255（2026-12-12 WORLD-BLANK-W 定因窗·用户报「进入游戏主界面什么内容都没有显示出来」：定因=CinematicPanel ctor 期未隐藏（在库证据消费）＋落码 ctor 隐藏承载＋六套件基线勘正＋debug 离屏实跑对照；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零视觉判读——帧面=纯数值像素统计）

- **开工核**：动前 sha256sum 实跑一致（War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`）＋查库先行命中即引（E-0193 事实B 伪码 raw `e0193a-cgameui-frames` 复读＋E-0177 极性定谳＋E-0223 CornerSize 勘误＋E-0183① 皮肤映射＋E-0323 C1/C5 相机球坐标＋E-0254 WRES-EV 透视/look-at——后两族=世界面沿留引用未消费）。复现链：现发布包离屏驱动 LAN→创建→DotA→开始游戏（`drive_dota.py`，窗口 y=-30000 离屏巡视＋PrintWindow 800×600 BGRX 截帧，非视觉判读=数值统计）——交接正常（PHASE-HANDOFF menu->world/WINDOW-REUSED/exit=0），世界相位帧非黑像素 60350/480000 colors=1546（行带聚合：全部落在 y14..19×x0..639 与 y488..599 两带）。
- **定因①（坐实）**：CGameUI ctor（FUN_6f349fa0，E-0193 事实B）按名建 CinematicPanel（站 0x6f34b3aa）后体序内**随即 vt+0xd0 隐藏**（站 0x6f34b3f0；字节链 `B9 18 B6 98 6F`/`E8 11 56 D4 FF`→0x6f0909c0/`89 87 00 04 00 00`/`8B 8F 00 04 00 00 8B 01 FF 90 D0 00 00 00`；建→隐线性解码 17 条零分支；ctor 体 vt+0xd0 恰 1 vt+0xd4 恰 0）——产品此前把它当首帧常驻发射（FIRST_FRAME_EMISSION 四帧之一，18 quad 全=该面板两套黑边九宫，黑底盖满全屏）＝用户报障的 HUD 侧定因。显示触发源（过场模式族）未取证=沿留。
- **落码**：`hudframes::CGAMEUI_CTOR_HIDE`（权威表 CtorFrameHide{slot 0x100/CinematicPanel/0x6f34b3f0}）＋`game_hud::FIRST_FRAME_CTOR_HIDDEN`（∩FIRST_FRAME_EMISSION 投影）＋bind 期 `apply_ctor_hidden_visibility`（arena flags_c 位0=与结果屏同一承载）＋`FirstFrameStats::ctor_hidden`/summary `ctor-hidden=` 字段＋显式输入面 `apply_cinematic_visibility`（vt+0xd4/vt+0xd0 极性，产品路径零调用点）。工具链=零桥探针 `probe_hud_cinepanel_ctorhide.py`（--write/--check 双跑 IDENTICAL）→摘要 `hud-cinepanel-ctorhide.txt`（14/14 PASS，sha256 `5bab3712…25c3c`）。
- **基线勘正（E-0223 CornerSize 后再勘正）**：首帧 WaitWorld=0 quad/0 纹理；显式显示态=18 quads/4 裸名皮肤解析（九宫结构与 E-0183① 链验收改显式显示态驱动）；Ending=9（0+GameResultBackdrop）。六套件同步全绿：game_hud_e0209 8/8、game_hud_render_e0209 2/2、game_hud_world_e0209 3/3、game_hud_session_e0255 6/6（BASELINE 18→0/ENDING 27→9/显式显示 18）、battle_hud_e0333f 12/12（BASELINE→0）、hud_cinepanel_ctorhide_e0193_e0177 3/3（新件：字节锚+摘要身份钉+行为面）；lib game_hud 模块 20/20（新互证测 ctor_hidden_set_matches_ctor_hide_table）。验证口径=定向（全量未跑〔多窗口令 2026-12-05〕）；rustfmt --check 十二件幂等＋CRLF 守卫（game_hud.rs/context.rs/session_e0255 纯 CRLF 保持；rustfmt 归 LF 后字节级回写）。
- **实跑对照**：debug game_client（`cargo build -p war3 --bin game_client --features "render win32"` 单次增量 1m40s，非 release/出包）离屏复走同一驱动：世界首帧 nonblack **465175**/480000 colors=40098（修复前 60350/1546；after-00..08 五秒窗全满屏世界帧）；after-09 黑屏（30 非黑）=预算尾段会话已走既有 BackToGlue 退出链（日志 exited=true/GATE-CLOSED 属既有相位行为非本刀回归）；SUMMARY hud_quads 18→0 如实反映新基线；live_violations=0。PLAYABILITY playable=false 维持（不宣称可玩红线）。
- **世界面沿留（本窗未动，查库分列）**：①对局相机承载全链在库未接线——E-0323 C1/C5（CCameraWar3 球坐标 eye/target 导出=world_runtime camera_fog CameraState 已实现）×E-0254 WRES-EV §1（FUN_6f0d31d0 透视/FUN_6f0d2ad0 look-at/FUN_6f368480→FUN_6f346980 每帧总装）×camstate 域值——world_build 现状=地形顶视正交验证面矩阵（GeosetRasterView 16px/格）＋模型层 CAMS[0]/fallback（SCENE-ENTITIES camera=fallback）＝**可写刀候选（相机域接线）**；②控制台皮肤（war3skins ConsoleTexture*）未实现=ConsoleUI/ResourceBar/UpperButtonBar 0 quad（既有沿留）；③惰建 34 帧（FUN_6f1c2a90 编排）与世界启动门（E-0231 F3 站，GATE-CLOSED 显式注入纪律）既有沿留；④CinematicPanel 显示触发源（过场模式族）待取证。
- **账目**：crates/war3/src/{hudframes/cgameui.rs,game_hud.rs,game_hud/{bind,context,first_frame,tests}.rs}＋crates/war3/tests/{game_hud_e0209,game_hud_render_e0209,game_hud_world_e0209,game_hud_session_e0255,battle_hud_e0333f,hud_cinepanel_ctorhide_e0193_e0177(新)}.rs＋evidence/parsers/probe_hud_cinepanel_ctorhide.py(新)＋evidence/summaries/hud-cinepanel-ctorhide.txt(新)＋docs/evidence/{e0193.md 31/0,e0209.md 23/0}纯追加＋docs/tracks/tr-battle.md（前沿行 R255 插入 1/0）＋本节（LF 追加）＋任务记录 .zcode/plans/world-blank-w-20261212.md（新件 LF）＋.local/world-blank-20261212/（驱动与帧统计脚本/帧样本，不入仓）；EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰；他窗在途件（bsev13/e0341ev23 系未跟踪件、render walk·mod/tick_exec state.rs 等他窗 M 件）零触碰零卷入。班中事故两笔（自检即修）：e0209 两处路径字面量单反斜杠（Git Bash 引号 heredoc 半化反斜杠——Write 落脚本文件修复，记忆配方再证）＋e0209.md 追加双重 CRLF（append 对已 CRLF 原文再 replace）→按 HEAD blob 真身+纯 LF 增量重建（numstat 23/0 纯追加）。

## R256（2026-12-12 WSIM-EV13 对局线纯取证窗·班中改号（初取 R255 与 WORLD-BLANK-W 并行同号，其先落库 54b4ca05＝本窗顺延改号 R256；台账取号错开注记）：对局线沿留续取证窗清账——②足迹 0x01-tag 插入站（E-0250 增补十）＋③真帧泵层批门 CAgentTimer 0.03f 驱动链（E-0250 增补十）＋④vt+0x32c 泵上游消费链 45 站全谱（E-0256 增补十）＋①E-0340 绑定表全形/五槽列名定谳/morph flagword 位表（E-0340 增补四）＋⑤E-0261 N1/N3/N4/N9 四项闭（清账注记三）＋⑥u10 cursor ctor=CDataStore（E-0219 增补四）＋⑦R248/R249 取消旗 12 体逐句闭＋E-0250 事实K 沿留⑬收口（订单名↔id 注册表 348 对）＋事实K 勘误；REA 17 job（bsev13-a..q，共享 spool rea-job.mjs 桥热免 open_binary）→raw 17 件落 evidence/raw 全零 isError＋零桥 capstone 普查（vt+0x32c 45 站/取消旗 18 站/E8 直调 349 站）；零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台；基准哈希动前 sha256sum 实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a；哨兵 clean；开工台账末节实读 R254＝快照一致；班中 WORLD-BLANK-W 先落库 R255＝本窗撞号顺延实取 R256）：

- **开工与号位**：任务书快照 R254；开工实读台账末节 R254＝顺延实取 R255；班中 WORLD-BLANK-W 定因消费窗先落库 R255（54b4ca05）＝本窗按并行窗改号配方顺延改号 **R256**（四处注记：台账本节/tr-battle 前沿行/任务记录/五证据档节头）；查库先行命中即引＝E-0231（WS6 队列名串/宿主 A/B/fire 链/FUN_6f037350 双表句柄/FUN_6f34d430 键 0x40090092）/E-0213（面③ 0x8026a 记法·勘误候选归其窗）/E-0254（L80 记法·勘误候选归其窗）/E-0313（跳表形先例）/E-0254f/t（FUN_6f652c80 asm 在库）/E-0340aa/E-0261 事实AG（CLrPath +0x34 对象模型）/bstat-e（N3 站址）/bstat-f2（N9 宿主）/crossnotify-j（FUN_6f65acc0）/E-0250（事实K/事实V/事实AG/事实AJ/增补六/增补九）/E-0262（事实④+沿留①注册面锚/E-0335 Q2）/E-0335（注册链 0x6f30ed60→0x6f30ed20→0x6f3119c0＋E8 宿主 0x6f1cd125/0x6f1c2154）/E-0310（同表 348 对互证/COrderPoint ctor/Issue 族）/E-0333（G4 四查询体推入原语面）/E-0229（名表 41=collision/66 名表）/E-0240（BSS 零镜像口径）/E-0193/E-0209 等。
- **②（E-0250 增补十）足迹插入站**：网格类=NIpse::CProximityMap；插入三体 FUN_6f0fa140(197B,RET 0x10)/FUN_6f0f9a40(145B tag1)/FUN_6f0f9ff0(204B tag2)；包装六体＋tag 产者 `-(param!=0)&0x1000000`（FUN_6f046c80/6f046d80）；callers 全表；勘误增补九②＝FUN_6f0f4ca0 零引用尾跳桩/FUN_6f0f4cb0 通用 4B append/FUN_6f1a7430=句柄缓冲 (re)allocator（站 0x6f1a74a6 别名写站）。
- **③（E-0250 增补十）真帧泵层批门**：FUN_6f26b620←唯一 FUN_6f26b550（CGameState vt 0x6f974908 slot3）case 0x8026a；分派=字节索引表 0x6f26b5f0[16]+跳表 0x6f26b5d4[6]；0x8026a=CGameState+0x294 内嵌 CAgentTimer 周期键（vftable 写站 0x6f262c8f；slot2=FUN_6f042fc0/slot3=FUN_6f043ad0）；周期=DAT_6fbb82c4=0.03f（CRT thunk 0x6f001e00←"0.03"@0x6f952320；静态初值≠0.03f 分立）；ScheduleImpl 钳 1e-4f/序号/节点建；fire 链 FUN_6f035100→FUN_6f0370f0（vt[3] 返值忽略）→slot3 造事件；姊妹 0x80269=+0x280 周期 0.4f（软除 float(4)/float(10)）；启停宿主 FUN_6f1c7fe0/FUN_6f1c1f20；E-0231 join＝GameTick 驱动 Timer Dispatch 收割内 0.03s 节奏＝产品 motion_due_batch 等价性判定锚；跨域勘误候选三件（E-0213/E-0254 归属窗）。
- **④（E-0256 增补十）vt+0x32c 消费链**：全 .text 真 call [reg+0x32c] 站 census=45（capstone 甄别）；消费形四类 Z28/P5/D4/V8；类面五槽直读（Queue=FUN_6f41bd40 `mov eax,0x2100001; ret` 6B；BuildQueue=返 0；Research=0/0xdd/8/9；BaseSell/HarvestBase 槽定时器派发）；事件锚 FUN_6f406410（0xd01c1 透传）/FUN_6f406900（0xd0166 丢弃）；代表宿主 FUN_6f3a9d20（vt[0x32c](0)!=0→拒支）；Queue 恒返非零＝恒走「拒」静态到顶维持。
- **①（E-0340 增补四）绑定表全形**：FUN_6f693130 1451 行 asm；CALL 0x6f689500 161 站；首绑定反转形 +0x38=unitID；134 对机械提取（formation/type/upgrades/preventPlace/requirePlace/collision/walk/run 等九钉）；绑定原语 FUN_6f689500（cell+0 名串/cell+4 列键）；单例=CUnitCustomData；resolver 链 FUN_6f68ec90→FUN_6f6995b0→父行递归→tagged 缺省；装载体 FUN_6f64e810 五槽输入='upgrades' 列/'type' 喂 12 词遍；勘误增补二①/三④定谳升格；morph flagword 位表（0x1 型A/0x2 型B/0x20/0x40/0x100/0x400/0x1000）；沿留⑤ FUN_6f667900 结构闭（复合门+FUN_6f044150 尾调）业务名维持未证。
- **⑤（E-0261 清账注记三）N1/N3/N4/N9 闭**：N1=别名写站 FUN_6f1a7430@0x6f1a74a6（disp8 直写零命中负观察）+FUN_6f114670 0xC 步 reserve 体；N3=九读三写全他域逐站表（CGameUI+0x3f8/子帧/内嵌对象/getter thunk；零 record+0x3f8 消费；「6 宿主」计数勘正=7 函数 8 站+1）；N4=两候选站甄别（FUN_6f65acc0=vt+0x18 声效注册族/FUN_6f686030=CDestructableDatabase dtor；零 formation 值消费）；N9=15 站=五订单宿主×3 钳制臂＋UI 注册带 0xa0010..0xa001e 全表（分派串五钉/推入原语面/smart-getitem/0xd0009/0xd000a）＋E-0262 沿留①挂接面收口。
- **⑥（E-0219 增补四）u10 cursor ctor 收口**：cursor=[ebp-0x214] 栈对象=CDataStore（vtable 0x6f95211c 无 RTTI；CDataStore.h:0x10a 断言串定名）；ctor FUN_6f02d2d0 22B（vtable/buf/pos/end=-1/len）/dtor FUN_6f02e300 11B（slot1 release）；两臂站表 {0x6f30a91d,0x6f30a9b2}→{0x6f30a932,0x6f30a9c7}→{0x6f30a941,0x6f30a9d6}；邻体 FUN_6f02d300。
- **⑦（R248/R249 沿留抽核）取消旗 12 体逐句闭**：取消旗=节点 [t+0x10] bit16；全 .text `or [X+0x10],0x10000` census=18 站/16 体——12 体本窗闭（布尔 setter 孪生×4/槽清取消×3/重排取消×4〔含 FUN_6f043b70 周期重臂体 2 站〕/复合停走 FUN_6f109f90）＋余 4 站=在档体 {FUN_6f0434f0（E-0231）/FUN_6f109e40·6f109ef0（R248 L1708）/FUN_6f11f510（R246 ③ CPoPosBh vt+0x48）}＝普查全归因。
- **E-0250 事实K 沿留⑬收口＋勘误**：FUN_6f46a570=348 对注册（PUSH 名/PUSH id/CALL 0x6f1c9820）；直调 census=349（+smart 单独注册站 0x6f1c8047∈FUN_6f1c7fe0，[0x6fa4a614]=0xd0003）；OrderTypeReg TD 0x6fb8de38；勘误＝patrol=0xd0016/holdposition=0xd0019/AImove=0xd0014（原注两行倒置）；未名 id 清单在档。
- **沿留移交（R257 起）**＝0x1b/0x1c vt 槽（0x1d0/0x1d4/0x13c/0xfc）业务名＋未名订单 id {0xd0005..0xd000b/0xd000e/0xd0013/0xd0015/0xd0017/0xd0018/0xd0020/0xd0022..0xd002e/0xd0030/0xd0033/0xd003b..0xd0046/0xd0009/0xd000a} 业务名（部分=引擎内部 id 静态可能不可名）＋0x11..0x15 五宿主 wire 载荷逐字段（产品无网络栈不承载）＋FUN_6f6a04e0/6f6a05c0 注册宿主两端会话体逐句＋E-0250 增补十③跨域勘误候选三件裁定（E-0213/E-0254 归属窗）＋morph flagword 两大体逐句（FUN_6f653220 全形/FUN_6f652c80 食物链余项）＋resolver 内列身份深链维持＋E-0219 u10 消费窗 cursor 对象类型定名下钻余项＋R247/R248/R249/R251/R252 沿留原样接转。
- **验证**（定向；全量未跑〔多窗口令 2026-12-05；纯取证零 crates 故 cargo 不适用〕）＝探针 evidence/parsers/probe_wsim_ev13_static.py 131 断言 PASS/0 FAIL（首跑 7 红全改本窗钉值＝raw 索引错位/S2 静态初值≠运行期装填值两态分立/S4 首绑定 LEA-PUSH 反转形/S7 哨兵 0xffffffff 记法——自检红先核自己钉值先例）＋摘要 evidence/summaries/bsev13-20261212.txt --write/--check 双跑同哈希 sha256=`ff24f7b424854ae93a7ec735f166a652948a1b561d323f2ceafc6c2e573614ed`＋零桥 capstone 普查三组（45/18/349）＋行尾守恒（e0250/e0256/e0261/e0340/台账纯 LF 追加；e0219 纯 CRLF 追加；tr-battle 纯 CRLF 插入）。
- **账目**＝docs/evidence/{e0250.md 增补十,e0256.md 增补十,e0261.md 清账注记三,e0340.md 增补四,e0219.md 增补四}纯追加＋evidence/jobs/bsev13-a..q（17 件）＋evidence/raw/out-20261212*bsev13-*（17 件）＋evidence/parsers/probe_wsim_ev13_static.py＋evidence/summaries/bsev13-20261212.txt＋docs/tracks/tr-battle.md（前沿行 R256 插入）＋本节（LF 追加）＋任务记录 .zcode/plans/wsim-ev13-20261212.md（新件 LF）＋.local/wsim-ev13-20261212/（工具与补丁，不入仓）；EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰；他窗在途件（game_hud 系/bsev13 外未跟踪件/pkg-fix/plan-sess 等）零触碰零卷入。

## R256（2026-12-12 CAM-W 世界相机接线刀（接 WORLD-BLANK-W R255 同班续刀·用户令「继续修复」）：消费 E-0323 C1/C5/A 系默认表＋E-0254 WRES-EV §1＋E-0295 事实⑭⑮⑲——域值→呈现相机投影接线（WORLD-BLANK 沿留①）；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零视觉判读）

- **开工核**：基线=本班 54b4ca05（R255）；Game.dll/War3.exe sha256 沿班前核验（零二进制接触）。查库先行命中即引（E-0323 C1/C5 球坐标 eye/target〔产品 CameraState::eye_position 已实现且 battle_camera_fog_e0323 对拍锁〕×E-0254 WRES-EV §1 FUN_6f0d31d0 透视/FUN_6f0d2ad0 look-at×E-0295 事实⑭⑮⑲ 相机记录布局/up 公式/菜单相机 ẑ 等价——依赖方向核实：render→world_runtime 已有先例〔lightning_strip/pose〕，反向边禁＝SceneCamera 合成落 bin 侧）。
- **落码**：①`bin/game_client/game_camera.rs`（合成单一源 from_state：SceneCamera{eye=eye_position()/at=target_position()/fov=get_field(3)/near=get_field(7)/far=get_field(1)}×`ndc_z_unit_range∘(perspective_e0295×look_at_d3d_z_up)`＝bg_camera_mvp_e0295 同式单一源升级〔菜单+世界两域同式〕；承载声明=up ẑ〔E-0295 未决④+E-0323 沿留㊁〕/域值当前值投影〔补间回写 CAM-EV 移交面沿留〕/边界钳制未接线〔A6.4〕）＋②`world_entry::camera_state()` 读面（车道缺席=None 不猜）＋③`WorldModelsGpu::override_camera`（模型层 view_proj+粒子相机对帧级显式覆盖）＋④windowed 每帧接线（CAMERA-GAME 结构化行变化才打印；aspect=实际视口）＋地形层 `TerrainGeosetGpu::write_view_proj` 逐帧重写（构造期=顶视正交验证面）＋⑤headless 末帧同接（确定性口径）。
- **验证（定向；全量未跑〔多窗口令〕）**：`game_camera_render_e0323` 3/3（默认域值投影钉值+同式恒等+视轴方向性〔at 投影 NDC 中心/clip.w=distance〕/SetCameraField 立即支行为面〔distance 3000→eye 变投影变/fov 度入弧出 90°〕/链级读面〔车道缺席 None→安装后同一实例〕）＋同域零回归（battle_camera_fog_e0323 6/6〔eye/target 公式域〕+render_camview_e0254 3/3+world_scene_e0249 5/5+world_scene_e0281 4/4）＋cargo check lib/bin 零警告＋rustfmt 触及七件幂等＋行尾守恒（world_entry/world_scene 纯 CRLF 保持；bin 件/测试 LF）。
- **实跑对照**：debug game_client 离屏复走 LAN→创建→DotA→开始游戏：`CAMERA-GAME attached=1 fov=1.221731 near=100.000 far=5000.000 eye=(0.000,-922.668,1367.912) target=(0.000,0.000,0.000) aspect=1.3333`（域值=Reset 0 档表投影逐值对合：dist 1650/aoa 304°/rot 90°）＋世界帧对 R255 跑逐像素 diff 31.09%（视角从顶视验证面切到对局透视位姿生效；两视角满屏地纹理致满格统计同形——diff 面=判别承载）；after-09 黑屏=预算尾段既有 BackToGlue 退出链非回归；PLAYABILITY playable=false 红线维持。
- **沿留移交**：①up 一般式源域（E-0295 未决④）与世界视图消费归属（E-0323 CAM-EV2 沿留㊁）＝待取证（roll≠0 位姿差异）；②补间到期回写/逐帧步进（CAM-EV 未决①④ 消费移交面）＝可写刀候选（SetCameraField 补间支当前不落 fields）；③相机边界钳制（FUN_6f341a70 边界投影+地形采样 A6.4）＝可写刀候选；④控制台皮肤/惰建 34 帧/世界启动门/CinematicPanel 显示触发源＝R255 沿留原样。
- **账目**：crates/war3/src/bin/game_client/{game_camera.rs 新件,main.rs 1/0,windowed.rs 41/0〔numstat 复核〕,headless.rs 35/0}＋crates/war3/src/world_entry.rs（camera_state 读面）＋crates/war3/src/render/world_scene.rs（override_camera）＋crates/war3/tests/game_camera_render_e0323.rs 新件＋docs/evidence/e0323.md（消费注记三 34/0 纯追加）＋docs/tracks/tr-battle.md（前沿行 R256 插入 1/0）＋本节（LF 追加）＋任务记录 .zcode/plans/cam-w-20261212.md（新件 LF）＋.local/world-blank-20261212/（驱动与帧统计脚本续用，不入仓）；EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰；他窗在途件（menuflow M 件＋bsev13 系未跟踪件）零触碰零卷入。


## R257（2026-12-12 WSIM-W12 对局线纯消费写码窗：消费 beb1f6be＋bd97f7b8（WSIM-EV13，R256）五档定谳面落 world_sim_sub/motion 域承载——②足迹插入站＋③CAgentTimer 0.03f 批门链＋④vt+0x32c census 45＋①绑定表全形＋⑤N1/N3/N4/N9＋⑥u10 cursor 纯登记＋⑦取消旗 12 体闭＋订单注册表 348 对常量勘正（行为面＝证据闭合项）；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台；班中撞号注记＝CAM-W 窗以 R256 落库（335b4fe8）与 WSIM-EV13 R256 双节并存，本窗顺延实取 R257 取号错开〔双 R256 改号归 CAM-W/收班窗裁定〕）：

- **开工与号位**：任务书快照 R256；开工实读台账末节 R256（WSIM-EV13 已落库）＝顺延 R257；班中 SPLAT-STRIP-W12（c6a80dff）/CAM-W（335b4fe8）两笔落库，diff --name-only 77428d61..335b4fe8 对本窗域（world_runtime＋五证据档＋两测试件）零交集实读＝隔离树验证基线有效；War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a 动前 sha256sum 实跑一致；哨兵 clean（开工 HEAD 77428d61）；查库先行＝五证据档增补现文实读（e0250 增补十/e0256 增补十/e0261 清账注记三/e0340 增补四/e0219 增补四）＋消费记录盘点（五档均无 WSIM-W12 消费注记）＝零重复消费零重复取证。
- **①足迹插入站（EV13 ②）**：`motion_footprint.rs` 边界节新增＝足迹刷写目标网格定谳 NIpse::CProximityMap（ctor FUN_6f0f89e0 字段面 +0x28/+0x3c/+0x40/+0x54..0x60/+0x6c/+0x98/+0xac..+0xb8）＋插入站三体 FUN_6f0fa140(197B)/FUN_6f0f9a40(145B tag=1)/FUN_6f0f9ff0(204B tag=2)＋包装六体＋tag 产者 FUN_6f046c80/6f046d80＝`-(param!=0)&0x1000000`＋勘误增补九②对齐（FUN_6f0f4ca0 零引用尾跳桩/FUN_6f0f4cb0=4B 通用 append/FUN_6f1a7430=句柄缓冲 (re)allocator〔站 0x6f1a74a6 别名写站〕）；产品仍只承载足迹对象本体与吸附＝登记面沿留。
- **②批门链（EV13 ③）＋vt+0x32c（EV13 ④）＋绑定表（EV13 ①）**：`motion_walk.rs` 帧泵链序节解锁项收账（FUN_6f26b620←唯一 caller FUN_6f26b550＝CGameState vt 0x6f974908 slot3 事件分派器 case 0x8026a 臂；0x8026a=CGameState+0x294 内嵌 CAgentTimer 周期键〔vftable 写站 0x6f262c8f；订阅/注销对 FUN_6f26de60/FUN_6f0434f0〕；DAT_6fbb82c4=0.03f CRT thunk 0x6f001e00 唯一写方·静态初值两态分立；fire 链 FUN_6f035100→FUN_6f0370f0→slot3 FUN_6f043ad0；姊妹 0x80269=+0x280 周期 0.4f；启停宿主 FUN_6f1c7fe0/FUN_6f1c1f20）＝**行走链泵在 GameTick 驱动 Timer Dispatch 收割内 0.03s 游戏时节奏＝产品 pump_due_batches 每帧一发等价性判定锚成立**；`request_queue.rs` 新交叉注 GAME_STATE_TIMER_KEY_8026A（单源详注=motion_walk.rs）；`production_queue/mod.rs` VT32C_QUEUE_RET 注解锁收账（census 45＝带内 42+带外 3；消费形四类 Z28/P5/D4/V8；类面五槽 Queue/BuildQueue/Research/BaseSell/HarvestBase；事件锚两体补全＋子类 slot3 覆写三体＋Agile fire 返值死值；代表宿主 FUN_6f3a9d20 同构 FUN_6f3ad030）＝Queue 恒返 0x2100001 恒走拒支静态到顶维持；`unit_attrs/mod.rs` 头注增补四消费节（绑定总表 FUN_6f693130 全形 161 站＝134 规则对+武器段 27/首绑定反转形 +0x38=unitID/绑定原语 FUN_6f689500/单例=CUnitCustomData/resolver 链/定谳列名 134 对；勘误升格 +0x380='upgrades' 列/'type'=+0x1ac/+0x1AC·+0x380 非同列双拷；增补三⑤⑥闭账 walk/run/preventPlace/requirePlace；morph flagword 位表 0x1/0x2/0x20/0x40/0x100/0x400/0x1000 收账）。**跨域勘误候选三件 (a)(b)(c) 登记＝E-0213/E-0254 归属窗裁定**——产品旧读在档 grep 实证（camstate.rs EVT_PAN_TICK〔0x8026a「平移 tick 事件键」〕/game_input.rs 面③「0x8026a 载荷 DAT_6fbb82c4 float 对」链注）＝本窗零触碰（0x8026a 臂体行走链泵+镜头平移消费双面并容＝行为读法不冲突、身份/槽值读法归裁定）。
- **③N1/N3/N4/N9（EV13 ⑤）**：`motion_pathfind/waypoint.rs` WaypointPath 档注 N1 已闭节（CLrPath 数组 A data 指针写站＝别名形 FUN_6f1a7430@0x6f1a74a6＋带内 disp8 `89 4? 40` 直写零命中负观察＋0xC 步 reserve/append 通用体 FUN_6f114670〔callers 39〕＋同偏移跨对象警记；产品 Vec 承载零行为面）＋`formation_band.rs` 沿留行升级已闭账（N3 九读站三写站全他域＝零 record+0x3f8 'collision' 槽消费；N4 两候选站甄别＝FUN_6f65acc0 vt+0x18 声效注册族/FUN_6f686030 CDestructableDatabase dtor＝零 'formation' 值消费，落 FN_FORMATION_FLAG 注；N9 15 站＝UI 五订单宿主×3 钳制臂＋UI 分派注册带 0xa0010..0xa001e 收口〔E-0262 沿留①收口〕）。
- **④u10 cursor（EV13 ⑥）**：产品侧 grep 实证 FUN_6f3048c0/FUN_6f02d2d0/FUN_6f02e300 全库零引用＝零承载面纯登记（e0219.md 消费注记一；CDataStore vtable 0x6f95211c/ctor 22B/dtor 11B/两臂站表）；跨域登记＝world_events.rs FN_EVENT_SWITCH（FUN_6f3098d0 case 0x1e/0x1f 链注）为 cursor 内层新证面宿主，注记对齐归 E-0242 域窗（本窗零触碰）。
- **⑤取消旗 12 体＋订单注册表（EV13 ⑦）**：`request_queue.rs` PROV_CANCEL_FLAG_CENSUS 注升级（12 体逐句闭＝布尔 setter 孪生×4/槽清取消×3/重排取消×4〔含 FUN_6f043b70 周期重臂体 2 站〕/复合停走 FUN_6f109f90＋余 4 站在档体 {FUN_6f0434f0/FUN_6f109e40·6f109ef0/FUN_6f11f510}＝18 站全归因）；**订单 id 常量勘正（行为面＝证据闭合项：注册表 348 对机械提取＋E-0310 同表互证＋spell::orders「停单 0xd0004」在档同形）**＝`unit_orders.rs` {ORDER_STOP 0xd0005→**0xd0004**〔死亡门支；旧「stop=0xd0005 恒受理」名↔id 张力裁定〕/ORDER_HOLD 0xd0016→**0xd0019**〔勘误升格〕/新增 ORDER_BUILTIN_ACCEPT=0xd0005·ORDER_PATROL=0xd0016·ORDER_SMART=0xd0003·ORDER_ATTACK=0xd000f·ORDER_ATTACK_ONCE=0xd0011 注册表钉；push_immediate_order 两支随 id 定谳换位＝asm 行为带值集不变；内嵌新钉测 order_registry_names_e0250k_ev13 九钉全对＋位形测更新〔holdposition∈立即集∧∉点集/patrol∈点集〕}＋`formation_band.rs` 改名（值集 asm 不变）{ORDER_PATROL(0xd0014)→ORDER_AI_MOVE〔0xd0014=AImove 勘误升格〕/ORDER_SMART(0xd000f)→ORDER_ATTACK〔attack=0xd000f；旧 smart 标注勘正〕}＝布点链门 {0xd0012,0xd0014}={move,AImove} 注对齐＋测试面注释对齐（tests/unit_cmdexec_e0250.rs 2/2、tests/order_validation_e0261.rs 7/7、motion_chain/intake.rs 8/6、motion_chain/tests.rs 1/1）。
- **⑥R256 沿留移交原样接转（登记不取证）**＝0x1b/0x1c vt 槽（0x1d0/0x1d4/0x13c/0xfc）业务名＋未名订单 id 清单业务名＋0x11..0x15 五宿主 wire 载荷逐字段＋FUN_6f6a04e0/6f6a05c0 注册宿主两端会话体逐句＋跨域勘误候选三件裁定（E-0213/E-0254 归属窗）＋morph flagword 两大体逐句＋resolver 内列身份深链＋E-0219 u10 cursor 下钻余项＋R247/R248/R249/R251/R252 沿留原样；新增本窗沿留＝订单 id 常量跨模块双处定义（unit_orders/formation_band）单源化欠账（CONVENTIONS §5 归属窗顺手消化候选）。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**＝隔离树配方（git -c core.autocrlf=false archive 77428d61＋叠加触及十三件 .rs＋独立 target .local/wsim-w12-20261212/target＋testdata Junction 补语料；exe 拷 %TEMP%\wsim-w12-20261212\ 通道 cwd=隔离树根；测试件实位 build/war3/*/out/＝记忆坑位再证）：`cargo check -p war3 --lib` **EXIT=0**（Finished 57.31s）＋触及套件八件全绿＝unit_cmdexec_e0250 6/6＋order_validation_e0261 4/4＋motion_walk_e0250 8/8＋motion_chain_e0250 3/3＋motion_pathclose_e0250 19/19＋world_formation_melee_e0253 4/4＋battle_wsimsub_e0231 100/100＋battle_unit_attrs_e0318 7/7＝**151/151**（motion_chain/world_formation 首跑 6 红＝隔离树缺 war3.mpq/War3x.mpq 环境缺席〔CARGO_MANIFEST_DIR 编译期钉 iso 树〕，Junction 补齐后全绿零代码红）＋lib 单测两滤 unit_orders **4/4**（1124 filtered；含新注册表钉测）/production_queue **8/8**（1120 filtered）＋rustfmt 触及十三件 --write→--check 幂等 EXIT=0（ORDER_AI_MOVE 改名两行超宽 rustfmt 重排＝预期形）＋行尾守恒（unit_attrs/mod.rs i/lf w/crlf 保持＝blob LF；e0219.md 纯 CRLF 271 行；余触及件纯 LF；五证据档追加零旧句改动）。
- **账目**＝crates/war3/src/world_runtime/{motion_footprint.rs 11/0,motion_walk.rs 20/1,production_queue/mod.rs 23/8,unit_attrs/mod.rs 26/0,formation_band.rs 92/31〔含 rustfmt 重排〕,unit_orders.rs 83/21,motion_chain/intake.rs 8/6,motion_chain/tests.rs 1/1,world_sim_sub/request_queue.rs 20/5,world_sim_sub/mod.rs 5/1,motion_pathfind/waypoint.rs 8/0}＋crates/war3/tests/{unit_cmdexec_e0250.rs 2/2,order_validation_e0261.rs 7/7}＝numstat 实读零异常删除＋docs/evidence/{e0250.md 8/0→复核修正跨域句后 1498 行,e0256.md 6/0,e0261.md 7/0,e0340.md 6/0,e0219.md 7/0}纯追加＋docs/tracks/tr-battle.md（前沿行 R259 插入 1/0）＋本节（LF 追加）＋任务记录 .zcode/plans/wsim-w12-20261212.md（新件 LF）＋.local/wsim-w12-20261212/（隔离树与通道，不入仓）；EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰；他窗在途件（wsimev14 系未跟踪取证件＝在途取证窗域、render/game_client 班中已落库件零交集）零触碰零卷入。

## R258（2026-12-12 WSIM-EV14 对局线纯取证窗·**转对账增量窗**（班中撞号注记：任务书快照 R253；开工实读台账末节 R254 顺延预取 R255——班中 WORLD-BLANK-W 先落库 R255（54b4ca05）/WSIM-EV13 先落库 R256（beb1f6be＋raw bd97f7b8）/**本窗任务书全谱①..⑤恰被 WSIM-EV13 同窗清账**/WSIM-W12 先落库 R257（3793a768 消费）＝本窗按并行窗改号配方顺延实取 R258＋任务书范围已被并行窗消费转对账纪律（零重复登记零重复落码））：对账甄别＋增量登记——①..⑤ 重复面引用即闭（EV13 R256 增补十/增补四/清账注记三/增补四为权威闭账面，本窗 22 REA job 独立 raw 逐面对合零勘正）＋增量五面（e0250 增补十一：FUN_6f116d00 体级闭/FUN_6f118e20·6f117a40 体入库/FUN_6f0f6e20 双空/N1 站表对合含一处本窗初读勘正/帧泵 case 表＋27d450·27d6e0 长度钉；e0256 增补十一：级联上壳三体 FUN_6f406c70·6f406a00·6f4068b0＝链顶 vt 槽承载＋外层 vt COL→TD InstanceGenerator 双通道对合＋407cd0/f90 体级细节；e0340 增补五：D2 实例命名选批＝CPlayerWar3 工厂对 FUN_6f246760/6f247b90 池柄形＋FUN_6f34bd40 翻正 CGameUI 析构体＋FUN_6f68f870 callers 35 封闭＋对增补四「活实例命名=运行期事实」收窄注记；e0261 对账注记：N3/N4/N9 独立复验 join 声明；e0219 增补五：u10 disp32 六站全表机械复验＝EV13 三段站表逐站吻合＋reader 臂分立 CDataStore@ebp-0x1f4 前段 ctor 字节钉）；零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台；基准哈希动前 sha256sum 实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a；哨兵 clean（开工 HEAD 6fb2ccf4））
---

- **开工与号位**：任务书快照 R253；开工实读台账末节 R254（WSIM-W11 已落库）＝顺延预取 R255；哈希动前 sha256sum 实跑一致；哨兵 clean；查库先行＝五证据档现文实读（时点在 EV13/W12 落库前＝增补三/增补九/清账注记/勘误注记现文）＋tr-battle 待取证行实读。**班中转对账**＝本窗 17 REA job（wsimev14-a..j）落盘后回读台账撞号重读发现 R255/R256/R257 三节先落库＝EV13 任务书同谱清账（②足迹插入站 FUN_6f0fa140/6f0f9a40/6f0f9ff0＋tag 产者／③CAgentTimer 0.03f 驱动链 0x8026a＝CGameState+0x294 内嵌周期键／④vt+0x32c census 45＋消费形四类 Z28/P5/D4/V8／①绑定表 134 对＋morph 位表＋FUN_6f667900 结构闭／⑤N1 别名写站 FUN_6f1a7430@0x6f1a74a6＋N3 全他域＋N4 两站甄别＋N9 15 站注册带／⑥u10 cursor=CDataStore ctor FUN_6f02d2d0／⑦取消旗 12 体＋订单注册表 348 对）＝按纪律转对账增量窗：追加 round2/3/4 微批（wsimev14-k..s/rt 五 job＋四单 call）只取增量面，重复面零重登记。
- **对账甄别总表（本窗 raw ↔ EV13 档面）**：②FUN_6f0f4830 体级（搜索缓存 append 门 [ECX+0x1c]<0x20＋EDX 对象 [+0x10]=='ucp`' 0x60706375）/FUN_6f0f4ca0 纯尾跳 thunk＝EV13 增补十②勘误增补九②「零引用尾跳桩/通用 append」同形 join；`81 ?? 00 00 00 01` 14 站 8B 机械解码＝8 站 `81 /7 cmp reg,0x1000000`＋6 站未对齐伪影＝**零 OR-写形**（cmp 族＝格描述体高字节 8 位面掩码比较站，增补十格模型 join）＝0x01-tag 插入站静态未定位与 EV13 定位 FUN_6f0f9a40/6f0f9ff0 不矛盾（census 带只盖 0x6f0f..0x6f12 查询侧）＝EV13 增补十②权威维持。③FUN_6f26b550 case 全表/0x8026a 臂/CGameState vt＝EV13 增补十③ join。④FUN_6f406410/6f406900 透传/丢弃臂＝EV13 增补十事件锚两体 join。①morph flagword 位表/绑定表/resolver 链/FUN_6f667900+FUN_6f044150 结构＝EV13 增补四 join。⑤N3 十三体/N4 两站/N9 五宿主＝EV13 清账注记三 join。⑥u10 站表＝EV13 增补四 join。⑦文案表三轮闭账维持核＝在库负观察引用零新证（R247/R250/R252 三轮 UNPROVEN 维持）。
- **增量面（本窗登记，详见五档增补十一/五/五/对账注记/增补五）**：见 e0250 增补十一（FUN_6f116d00 297B 体级＝布点簇 16 槽方向批量重算＋FUN_6f118e20 414B/6f117a40 709B 体入库＋FUN_6f0f6e20 双空＋N1 四站甄别表〔FUN_6f113aa0 读档体域初读勘正从增补十定名〕＋FUN_6f27d450 278B/10 块·FUN_6f27d6e0 683B/45 块长度钉）；e0256 增补十一（级联上壳三体＝链顶 InstanceGenerator 族 vt 槽 {0x6f9ac248/0x6f99dc3c/0x6f99df94} 承载·返值级级透传零比较到顶与增补十 Z/P/D/V 类面并容＋外层 vt COL{0x6fa8ff50→TD 0x6fb9242c/0x6fa8bb08→TD 0x6fb90868}='.?AV?$InstanceGenerator@VCAbilit…' 与增补十内层子对象命名 CAbilityBaseSell/HarvestBase 双通道对合＋FUN_6f407cd0 退款/售卖门与 FUN_6f407f90 产出/落地 0x502/'Aneu' GetBuyer 链体级）；e0340 增补五（CPlayerWar3 ctor 正体 FUN_6f2387b0＋工厂对 FUN_6f246760/6f247b90＝FUN_6f04d150('.?AVCPlayerWar3@@'@0x6fb84d18,−2) 池柄形＝实例创建面静态可视对增补四「活实例=运行期事实」收窄＋FUN_6f34bd40 翻正 CGameUI 析构体〔caller FUN_6f34cbc0 scalar wrapper〕＋FUN_6f68f870 callers 恰 35 全带封闭）；e0261 对账注记（N3/N4/N9 独立复验 join 声明零勘正）；e0219 增补五（[ebp-0x214] disp32 恰 6 站全表＝每臂 ctor/读/dtor 三 lea ×2 与 EV13 站表逐站吻合＋站 2 机械复验＋reader 臂分立 CDataStore@ebp-0x1f4 前段 ctor 字节钉〔vt 0x6f95211c 直写＋五字段〕＝u10 游标与 reader 流两独立栈对象）。
- **验证**（定向；全量未跑〔多窗口令 2026-12-05；纯取证零 crates 故 cargo 不适用〕）＝探针 evidence/parsers/probe_wsim14ev_static.py（sha256 4417ce6548432205eb3e389585109da2e03f387b016b18b21942012498bec692）**225 断言 PASS 红 0**（班中三笔自身钉值修正：G4 ctor 字节偏移 0x33/0x3d/0x47＋ctore 10B 编码/G3 字节 pattern ASCII-vs-hex/G6 体源 raw_str vs items_of——自检红先核自己钉值先例）→摘要 evidence/summaries/wsim14ev-20261212.txt --write/--check 双跑同哈希 **sha256=adbf07e985c073b4bed5c8d824d97a343a487f187b1e867306f377495a800e8a**；行尾守恒（e0340/e0250/e0256/e0261 纯 LF 追加、e0219 纯 CRLF 追加、台账纯 LF 追加、tr-battle 按盘面现态纯 LF 插入〔W12 已归一 LF，本窗零旧句改动〕）。
- **账目**＝docs/evidence/{e0340.md 增补五,e0250.md 增补十一,e0256.md 增补十一,e0261.md 对账注记,e0219.md 增补五}纯追加＋evidence/jobs/wsimev14-{a-resolver,b-667900def,c-queueup,d-fpinsert,e-pump,f-n1census,g-n3bodies,h-n4two,i-u10ctor,j-splice,k-pump2,l-qup2,m-fpinsert2,n-n1stn,o-d2inst,p-round3,q-round4}.json（17 件）＋evidence/raw/out-20261212{0848..0914}*wsimev14-*（17 件）＋单 call raw 五件 {out-20261212090417-job-9b0h,out-20261212090449-job-3kty,out-20261212091040-job-u355,out-20261212091306-job-62nx,out-20261212091415-job-a1rd}.json＋evidence/parsers/probe_wsim14ev_static.py＋evidence/summaries/wsim14ev-20261212.txt＋本节（LF 追加）＋docs/tracks/tr-battle.md（已取证 R258 行插入＋前沿行 R253→R258 重写〔L68 三轮陈旧面顺带刷新，W12 已落库面不动〕）＋任务记录 .zcode/plans/wsim14ev-20261212.md（新件 LF）＋.local/wsim14ev/（dump/show/补丁脚本，不入仓）；EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰；他窗在途件（crates world_entry/camera_fog/formation_band/spell orders M 件＋menu-parity-ledger M 件＝他窗域）零触碰零卷入。
- **沿留移交（R259 起）**＝EV13 R256 沿留全谱原样（0x1b/0x1c vt 槽业务名/未名订单 id 业务名/五宿主 wire 载荷/注册宿主两端会话体/跨域勘误候选三件裁定/morph 两大体逐句〔FUN_6f653220 全形/FUN_6f652c80 食物链余项〕/resolver 内列身份深链余项＝列名→列索引映射数据=运行期 SLK 头已档〔本窗机制面闭合注记在 e0340 增补五域界〕/u10 消费窗 cursor 定名下钻余项）＋R247/R248/R249/R251/R252 沿留原样＋本窗新余量＝FUN_6f116d00 布点锚点业务名（静态不可取维持）＋0x6f34 带 CGameUI ctor 宿主另寻＋e0340 增补五 D2 池柄形余项（池对象释放侧/槽数组宿主）。


## R259（2026-12-12 CAM-TWEEN 相机补间推进刀（CAM-W R256 同班续刀·「继续跑」令）·**班中撞号改号注记**：初取 R257 与 WSIM-W12 并行同号，其先落库（3793a768）＝本窗顺延；实读末节 R258（WSIM-EV14，ca64916b）已落库 ⇒ 取 **R259** 取号错开——CAM-TWEEN 相机补间推进刀（CAM-W R256 同班续刀·「继续跑」令）：消费 E-0323 CAM-EV ⑴⑹ 消费移交面——补间推进体与到达终止；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零视觉判读）

- **开工核**：基线=335b4fe8（R256）；查库先行命中即引（CAM-EV ⑴ 真字节 V1–V5〔rate=Δ/dur/负时长反号/最短弧〕×⑹ 推进与终止面〔FUN_6f11f280 软加 delta＋复位体+提交体对〕×⑶ FLT_MAX 哨兵门）。班中主树被他窗在途件破编译（formation_band.rs/spell/orders.rs M 件 ORDER_* 双定义）——按多窗纪律不改他人文件救编译，check/套件/构建全走**隔离树**（git archive HEAD＋叠加本刀六件＋独立 CARGO_TARGET_DIR；记忆配方再证）。
- **落码**：①`camera_fog/camera.rs`＝CameraFieldTween 增 `elapsed` 域＋`step_tweens(dt)` 推进体（逐补间 elapsed 累计＋fields+=rate·dt 一次 f32 舍入＋角字段写侧回卷 A3.3＋全字段钳位＋elapsed≥|dur| 到达清；dt≤0/NaN 零推进；档注=钳位施加层差异/终止快照差异/FLT_MAX 哨兵不可达〔立即门先行截断——直建通道滚轮 FUN_6f341600 未消费〕/立即门与活跃补间互斥=既有 canceled_fields 记录面承载，四项沿留声明）＋②`world_entry::camera_step_dt`（车道缺席 false 如实）＋③bin windowed 每帧喂本帧入口 ts−上帧 ts／headless 固定 25ms（沿留㊀ delta 帧位=显式输入非引擎语义断言）。
- **验证（定向；全量未跑〔多窗口令〕）**：`camera_tween_step_e0323` **5/5**（正时长到达+到达后零扰动／负时长反向 V1〔rate −3350.0 位级＋反向+钳位〔100〕＋dur 未到不清〕／角度最短弧 V2〔rate=shortest_arc_diff/dur 反号＋1s 推进量=rate＋写侧回卷〕／立即门记录面承载〔canceled_fields 含 0＋旧 tween 仍在按 rate 续推〕／链级供给面〔缺席 false→在场 true〕）＋`battle_camera_fog_e0323` **6/6**（三处字面量机械补 elapsed:0.0 零语义变）＋`game_camera_render_e0323` **3/3** 零回归；rustfmt 触及件幂等＋行尾守恒（world_entry 纯 CRLF 保持，余 LF）＋班中自检红两笔均自己钉值错（V2 期望值用直差非最短弧／「立即支取消补间」臆断与既有记录面承载不符——改测试不改产品，纪律再证）。
- **实跑对照**：隔离树 debug 构建离屏复走 LAN→创建→DotA→开始游戏：CAMERA-GAME 行仍 1 行（域值稳定＝DotA 脚本未建补间——通道由套件锁、现状零扰动如实）＋世界帧满屏同前＋exit=0；PLAYABILITY playable=false 红线维持。
- **沿留移交**：①主 tick 遍历序/delta 帧位（CAM-EV 沿留㊀）与终止时序细节＝待取证；②钳位施加层与提交快照层差异＝沿留（本域=推进后钳）；③FLT_MAX 哨兵直建通道（滚轮 zoom FUN_6f341600，ADR-0018）＝可写刀候选；④噪声发生器/旋转积分 ⑻–⑾＝按需接线（Tick 侧）；⑤R256 沿留（up 源域/视图消费归属/边界钳制）与 R255 沿留原样。
- **账目**：crates/war3/src/world_runtime/camera_fog/camera.rs＋crates/war3/src/world_entry.rs＋crates/war3/src/bin/game_client/{windowed.rs,headless.rs}＋crates/war3/tests/{battle_camera_fog_e0323.rs 3 处字面量补齐,camera_tween_step_e0323.rs 新件}＋docs/evidence/e0323.md（消费注记四 24/0 纯追加）＋docs/tracks/tr-battle.md（前沿行 R259 插入 1/0）＋本节（LF 追加）＋任务记录 .zcode/plans/cam-tween-w-20261212.md（新件 LF）＋.local/cam-tween-iso/（隔离树，不入仓）；EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰；他窗在途件（menuflow M 件＋formation_band/spell orders M 件＝本刀编译破坏源＋bsev13 系未跟踪件）零触碰零卷入。
## R260（2026-12-12 WSIM-W13 对局线纯消费写码窗：消费 ca64916b（WSIM-EV14，R258）增量五面落 world_sim_sub/motion/queue/unit-player 域承载——①布点簇体级闭＋体入库解除＋N1 复验 join＋②帧泵 case 全表臂体＋级联上壳三体＋③CPlayerWar3 工厂对＋④N3/N4/N9 join 对齐＋⑤u10 六站复验零触碰登记（行为零改动＝登记面注记升级）；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台；班中撞号注记＝任务书快照 R258 开工预取 R259，收班前重读发现并行窗 CAM-TWEEN 先落库 R259（cam-tween-w 增量，本窗改号时点未提交→班中已落库 d45257e0）＝按并行窗改号配方顺延实取 R260 错开）：

- **开工与号位**：任务书快照 R258；开工实读台账末节 R258（WSIM-EV14 已落库）＝一致零转窗；班中撞号改号 R260（见节头注记）；War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a 动前 sha256sum 实跑一致；哨兵 clean（开工 HEAD ca64916b）；查库先行＝五证据档增补现文实读（e0250/e0256 增补十一、e0340 增补五、e0261 对账注记、e0219 增补五）＋消费记录盘点（五档现末＝消费注记十二/六/四/三/一，均无 WSIM-W13 注记）＝零重复消费零重复取证。
- **①布点簇/体入库（EV14 e0250 增补十一）**：`motion_cluster.rs` 边界节升级＝「领队选取 FUN_6f118e20／礼让判定 FUN_6f117a40 体不在库」登记未决解除→「体已入库」（414B/14 块＋709B/20 块，伪码＋asm 落 raw wsimev14-j；领队位与礼让身份仍不建模〔逐句转录留按需下钻〕维持）＋57B 瞄点回写站「bit0x200 未置→FUN_6f116d00」补体级闭注（297B/9 块布点簇 16 槽方向批量重算＝[K+0x38]==1 早支双缺省写＋FUN_6f115a50×16→FUN_6f1192d0/6f1199c0→逐槽 FUN_6f116e30＋[K+0x80]bit0x20 门选锚 DAT_6fbc6724/6fbc6730＋软减 FUN_6f0528b0 合成＋尾 FUN_6f116560；caller 恰一 FUN_6f11a0e0＝增补九①臂形对合升格；布点锚点业务名静态不可取维持沿留）；`motion_pathfind/waypoint.rs` N1 节 join 段追加（R258 独立 raw 复验＝`89 ?? 40` disp32 带恰 4 站 complete＋SIB 八形零＝3 真写＋1 伪影 0x6f11b43a 绝对形；FUN_6f113aa0 站＝CAgentTimer 槽阵读档体域定名维持／FUN_6f11a120＝64B 点对写清体 caller 恰一 FUN_6f11a250／FUN_6f11d0b0＝移单请求对象读法维持＝N1 定谳 FUN_6f1a7430@0x6f1a74a6 零勘正）；FUN_6f0f6e20 双空再证＝产品全库零引用（grep 实证）零承载面纯登记。
- **②帧泵 case 全表＋级联上壳（EV14 e0250 增补十一帧泵面＋e0256 增补十一）**：`motion_walk.rs` 帧泵链序节臂体补全＝case 全表 {0x80262→FUN_6f2676d0(2)＋FUN_6f03afb0/0x80263→FUN_6f266020/0x80267→FUN_6f26b3f0/0x80269→FUN_6f26b600/0x8026a→FUN_6f26b620/0x80271→FUN_6f26b540}＋分支体长度钉 FUN_6f27d450=278B/10 块·FUN_6f27d6e0=683B/45 块（增补十③「CMP [0x6fbe4fd0],0 门」两体尺寸首钉；FUN_6f26b620 39B/5 块双区间对合）；request_queue.rs GAME_STATE_TIMER_KEY_8026A 交叉注「详注单源=motion_walk.rs」纪律保持零触碰；`production_queue/mod.rs` VT32C_QUEUE_RET 注级联上壳三体段追加＝FUN_6f406c70/6f406a00/6f4068b0「壳臂返 1＋缺省透传」形·vt 槽 {0x6f9ac248/0x6f99dc3c/0x6f99df94} 承载＝增补十消费形 P 透传类宿主壳（Z/P/D/V 计数不变）＋外层 vt COL{0x6fa8ff50→TD 0x6fb9242c/0x6fa8bb08→TD 0x6fb90868}='.?AV?$InstanceGenerator@VCAbilit…' 与内层 +0x10 子对象命名 CAbilityBaseSell/HarvestBase 双通道对合（0x6f9ab18c 两读法不冲突）＋FUN_6f407cd0（退款/售卖距离门/收物门）/FUN_6f407f90（产出→落地 0x502→退款三连→'Aneu'→GetBuyer）体级补钉＝Queue 恒返 0x2100001 静态到顶结论不变。
- **③CPlayerWar3 工厂对（EV14 e0340 增补五）**：`economy.rs` 计数器双源节 ctor 句升级＝正体 1025B（CAgent→CPlayerWar3 二段 vt 初始化＋"CPlayerWar3.cpp":0x3c＋[0x88..0x96] 连续零 init＝峰值域出生）＋工厂对 FUN_6f246760/6f247b90＝FUN_6f04d150(0|param,'.?AVCPlayerWar3@@'@0x6fb84d18,−2) 池分配→ctor→返柄＝实例创建面静态可视（创建面/池身份/槽参静态可证；活实例运行期槽位归属维持运行期事实＝「活实例命名=运行期事实」收窄注维持）；FUN_6f34bd40＝CGameUI 析构体翻正＝产品行为承载零引用（唯一在档 mention＝world_entry/frame_host_gate.rs 读站清单登记面〔他窗域零触碰〕）＝纯登记；FUN_6f68f870 callers 恰 35 全带封闭＝产品全库零引用纯登记；D2 池柄形余项（池对象释放侧/槽数组宿主）沿留移交。
- **④N3/N4/N9 join 对齐（EV14 e0261 对账注记）**：`formation_band.rs` N3/N4/N9 已闭账节 join 段追加＝CMoveReq 构造行号逐宿主表 c1b0/c830/d360/d910/e240＋ctor 计数 {3,2,2,3,2}＋枚举回调对 {共享 FUN_6f69b4d0＋逐宿主五异}＝清账注记三分派串钉补全表；「全他域零消费」结论句零受影响维持＝纯对齐声明。
- **⑤u10 六站复验（EV14 e0219 增补五）**：产品侧 FUN_6f3048c0 全库零引用再证（R257 消费注记一同口径）＝六站表/reader 臂分立 CDataStore@ebp-0x1f4 ctor 字节钉纯登记不落码＝零触碰登记；跨域登记维持＝FUN_6f3098d0 在档引用 world_events.rs FN_EVENT_SWITCH 归 E-0242 域窗零触碰。
- **验证**（定向；全量未跑〔多窗口令 2026-12-05〕）＝隔离树配方（git -c core.autocrlf=false archive ca64916b＋叠加触及六件 .rs＋独立 target .local/wsim-w13-20261212/target＋testdata Junction；exe 拷 %TEMP% 通道 cwd=隔离树根）：cargo check -p war3 --lib EXIT=0 零告警（Finished 1m20s）；触及域定向套件四件全绿＝motion_walk_e0250 8/8＋motion_pathclose_e0250 19/19＋world_formation_melee_e0253 4/4＋battle_wsimsub_e0231 100/100；lib 定向两滤＝production_queue 8/8＋formation_band 8/8（各 1120 filtered out）＝147/147；rustfmt 触及六件 --check 幂等 EXIT=0；行尾守恒＝触及六件 i/lf w/lf 保持、五证据档追加零旧句改动（git diff --numstat＝e0250 +7/0、e0256 +5/0、e0261 +5/0、e0340 +6/0、e0219 +5/0 纯追加）。
- **账目**＝crates/war3/src/world_runtime/{motion_cluster.rs,motion_pathfind/waypoint.rs,motion_walk.rs,production_queue/mod.rs,economy.rs,formation_band.rs}（登记面注记升级零行为）＋docs/evidence/{e0250.md 消费注记十三,e0256.md 消费注记七,e0261.md 消费注记五,e0340.md 消费注记四,e0219.md 消费注记二}纯追加＋本节（LF 追加；班中 CAM-TWEEN R259 节已先落库 d45257e0＝本节对 HEAD 纯 +11/0 直提交零卷入，BLOBFILE 通道因基点前移不再需要）＋任务记录 .zcode/plans/wsim-w13-20261212.md（新件 LF）；tr-battle 台账行/EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰；他窗在途件（e0323.md/cam-tween-w-20261212.md M·?? 件＋camera_fog/bin/headless/windowed/world_entry/menuflow 系）零触碰零卷入。
- **沿留移交（R261 起）**＝R258 沿留全谱原样接转（EV13 R256 沿留全谱＋R247/R248/R249/R251/R252＋FUN_6f116d00 布点锚点业务名静态不可取＋0x6f34 带 CGameUI ctor 宿主另寻＋D2 池柄形余项＝池对象释放侧/槽数组宿主）＋EV14 R258 本窗消费面沿留原样（FUN_6f118e20/6f117a40 逐句转录按需下钻；morph 两大体逐句；resolver 深链；u10 cursor 定名下钻）＋本窗零新增未决。

## R260（2026-12-12 CAM-NOISE 噪声/旋转纯函数核刀（CAM-TWEEN R259 同班续刀·「继续跑」令）：消费 E-0323 CAM-EV ⑻–⑾——噪声走值核/应用公式/旋转合成；零 REA job、零新 E-ID、零 War3.exe 启动/attach、零视觉判读）

- **开工核**：基线=d45257e0（R259）；查库先行＝CAM-EV ⑻–⑾ 真字节（⑼ 走值核静态转录+独立模型 N2–N4 逐位／⑽ 应用公式 R1/R4＋IAT 三角定名勘正／⑾ 轴角矩阵+Tick 内联合成 R5–R7）＋执行台摘要 28/28（e0323-camtw-emu.txt）＋执行台脚本参数机械转录（seed_walk/R1 基线/R5 center·offset）。**滚轮 zoom 直建通道裁决＝不落码**：ADR-0018 自设硬门「OnWheel 体三数（每格步长/距离限值/AoA 联动）落实现刀前补此证据」——动态探针本机禁令不可行、静态续探成本高＝登记待取证（取证窗面）。
- **落码**：`camera_fog/noise.rs` 新件＝NoiseGenerator 走值态＋step()（thunk 真门=旗==0∧countdown>0→倒计时支，其余一律 walk 支〔N4 步 4 countdown 到 0 当步自动转 walk——班中自检红＝初版以 walk 旗为唯一门，改真门后全绿〕；walk 支=FUN_6f880ee0 逐 op 一次 f32 舍入＋寿命 −1＋≤0 当步 snap 目标）＋noise_offset（⑽ R1/R4 公式＋vertOnly 分支）＋axis_angle_z_matrix/rotate_compose（⑾ R5/R6/R7）。mod.rs 挂模块。**纯函数核边界＝Tick 接线沿留**（输出管线坐标/committed target 重导出链产品承接位=下一步；eye 侧应用段未取；重定目标 ⑿ RNG=沿留㊁——gen 状态=显式输入；旋转角 +0x4ac 积分源未消费＝角显式输入）。
- **验证（定向；全量未跑〔多窗口令〕）**：`camera_noise_e0323` **6/6**（N2 六步逐位独立模型＋摘要前三步 2.75/5.0/7.75／N3 snap 77.0 位级＋snap 后保持／N4 倒计时序列／R1 公式面三值／R4 vertOnly 668.5／R5 合成+R6 不变式+R7 有界）＋同域零回归（tween/fog/camw 前刀已绿零触及）＋rustfmt 三件幂等＋行尾守恒（全 LF）。班中自检红＝N4 门逻辑（walk 旗单门→thunk 真门双条件），改实现不改钉值。
- **沿留移交**：①Tick 接线（噪声偏移输出管线 esi 承载位+eye 侧应用段取证）＝待取证+可写刀候选；②重定目标状态机 ⑿ RNG 真字节（沿留㊁）；③旋转角积分源（+0x4ac 写方）＝待取证；④滚轮 zoom OnWheel 三数（ADR-0018 残留）＝待取证（他机动态探针路线已写明）；⑤R259/R256/R255 沿留原样。
- **账目**：crates/war3/src/world_runtime/camera_fog/{noise.rs 新件,mod.rs 1/0}＋crates/war3/tests/camera_noise_e0323.rs 新件＋docs/evidence/e0323.md（消费注记五 纯追加）＋docs/tracks/tr-battle.md（前沿行 R260 插入 1/0）＋本节（LF 追加）＋任务记录 .zcode/plans/cam-noise-w-20261212.md（新件 LF）＋.local/cam-tween-iso-2/（隔离树，不入仓）；EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰；他窗在途件零触碰零卷入。

## R261（2026-12-12 WSIM-EV15 对局线沿留续取证窗：清 R258/R254/R256/R247..R255 沿留选批——e0340 增补六＋e0250 增补十二；REA 五 job ev15-a..e＋零桥 PE 直读＋在库 join；探针 103/103 双跑同哈希 sha256=a7d6a123…063da；零 crates 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台）

- **开工核**：基线 a914b86f（W10）；动前 sha256sum 实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a；哨兵 clean；台账末节实读 R260＝任务书快照一致零转窗（R261 顺延取号，R260 沿留移交「R261 起」在档）。五档现文核读：R258 增补五/十一、R256 增补十/清账注记三、R252 增补三沿留七条、e0219 增补五——重复面零重证。
- **闭账面（e0340.md 增补六）**＝①resolver 深链收尾 FUN_6f68ca80 72B 体级闭（列键=FUN_6f6cbb20 五 dword 描述符槽 1，机制链到顶）②FUN_6f667900 复合门消费域定谳＝CBuffAuraBlightRegen/RegenLife/RegenMana（vt slot158×3）＋CAbilityCargoHold/Bunker 系（vt slot195）＋FUN_6f526530 CAbility morph 复位臂（体级＝增补四 flagword 位表同族移位形交叉钉 [ability+0x20] 四位 {0x400/0x800/0x1000/0x2000}→同 callee 集）＝门 this=CAbility/CBuff 光环系（+0x250/+0x254 能力域槽非 record 非 CPlayerWar3）＋FUN_6f67b290 92B 门返值消费体（xrefs 15 站）③五槽 getter 消费宿主三体=CInfoPanelUnitDetail/IconArmor/IconDamage 全 vt slot27＝HUD 面板域④morph 两大体 raw 在库（e0340x R252）降格声明⑤增补三沿留七条三择一收账（闭/选批闭/闭/维持 UNPROVEN/结构闭+域闭/跨域沿守/运行期维持）⑥R258 三项：FUN_6f116d00 锚点维持核升级（CRT atof thunk "5.5" 双锚同源+新读体 FUN_6f11ac10 34B bit0x20 门+xrefs 全表五站对；业务名静态不可取维持）/CGameUI ctor 查库 join 闭（FUN_6f349fa0=E-0193 事实③+e0261 清账注记三双源在档＝R258 未扫 e0193 查库欠账形态）/D2 池柄闭（CPlayerWar3 vt=0x6f9716f4 ctor 字节钉→dtor FUN_6f23a7d0 596B；类描述符 0x6f9716c8..ec={PDB 串 "le\IntegerListener.h",create 6f246760,destroy 6f241b90,prewarm 6f23f6b0}＝槽数组宿主定谳＝描述符间接零直调；池释放侧=FUN_6f241b90→FUN_6f04d1f0 池归还 E-0115 join；FUN_6f23f6b0 池预建 FUN_6f04d0f0）。
- **闭账面（e0250.md 增补十二）**＝①足迹刷写列 callers 全表转录闭账（bsev13-i/j 零新 job：一级三体 callers/二级七体+宿主域＝订单带 0x6f1f 对〔6f1f29a0/2a50 32B〕+CWidget 位置域 0x6f63 对〔6f633340/35410 50B〕+视窗扫 6f0faed0+流装载 6f0f9930 四域封闭；零引用两体 6f042680/6f046d80）②FUN_6f0f4830 callers 恰一 FUN_6f0f5230＝缓存 append 臂闭③FUN_6f112a60 callers 两跳上溯闭（6f1126f0 134B←6f11b180 55B 壳←6f03bad0 22B thunk←9 站队列/能力带；6f1139e0 99B←6f1123b0 R253 在档）④布点锚点 join（详注单源=e0340 增补六⑦）⑤R256/R258 沿留 join 声明。
- **核现文零触碰声明**＝④泵上游返值消费链/E-0256 census 45+级联上壳＝增补十/十一已闭，本窗核现文零新闭账零勘正（e0256.md 零触碰）；⑤u10 cursor ctor=CDataStore＝增补四/五已闭（e0219.md 零触碰）；N1/N3/N4/N9＝清账注记三+R258 对账注记已闭（e0261.md 零触碰）。
- **验证（定向；全量未跑〔多窗口令〕；纯取证零 crates 故 cargo 不适用）**＝probe_wsim_ev15_static.py 103/103 PASS（班中六笔自身钉值修正：S2c/S6c imm 偏移 61/S6d+S6e thunk 带偏移/S6f "2.5"/S6g "le\IntegerListener.h"）＋摘要 ev15-20261212.txt --write/--check 双跑同哈希 sha256=a7d6a12395849fa028f71eddc0a3964075dcb5231fd4e13beaa010ac38d063da；行尾守恒（四档 i/lf w/lf 纯 LF 追加零旧句改动）。
- **账目**＝docs/evidence/e0340.md 增补六＋docs/evidence/e0250.md 增补十二＋evidence/{jobs/ev15-a-core.json+ev15-b-chained.json+ev15-c-dtor.json+ev15-d-dtor2.json+ev15-e-hosts.json, parsers/probe_wsim_ev15_static.py, raw/out-20261212100640-ev15-a-core-lnr9.json+out-20261212100815-ev15-b-chained-69s5.json+out-20261212100924-ev15-c-dtor-ufnt.json+out-20261212101012-ev15-d-dtor2-rirl.json+out-20261212101043-ev15-e-hosts-yfcj.json, summaries/ev15-20261212.txt}＋docs/tracks/tr-battle.md 前沿行 R261＋本节＋任务记录 .zcode/plans/wsim-ev15-20261212.md（新件 LF）；EVIDENCE.md/TRACKS.md 索引 token 归收班窗；他窗在途件（menuflow 系 M 件等）零触碰零卷入。
- **沿留移交（R262 起）**＝FUN_6f6cbb20 体逐句／五槽 502 站逐站类名批注余量／FUN_6f57dac0 余三张 vtable 承载类（0x6f9f81ac/0x6fa1bdd0/0x6fa4117c COL 邻域零命中）/morph 两大体逐句转录（raw 在库按需）/0xa9-0xaa 文案表（三轮零线索，须新通道）/blighted 词表（E-0259/E-0278 域）/D2 活实例运行期面/R258 沿留原样（FUN_6f118e20/6f117a40 逐句按需/u10 定名下钻余项）＋R260 沿留原样（Tick 接线/⑿ RNG 真字节/旋转角积分源/OnWheel 三数）。

## R262（2026-12-12 WSIM-W14 对局线纯消费写码窗：消费 13ded9f5（WSIM-EV15，R261）定谳面落 motion 域承载——足迹域解锁锚全兑现（刷写列四域＋FUN_6f0f4830 臂闭＋FUN_6f112a60 上溯闭）落 motion_footprint.rs＋布点锚点值面定谳 join 落 motion_cluster.rs（详注单源=e0340 增补六⑦）＋批门/census/N1-N9/u10 四面核现文零触碰 join；零 REA job、零新 E-ID、零行为改动、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台）

- **开工核**：基线 847896a3（W11）；动前 sha256sum 实跑一致 War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a；哨兵 clean；台账末节实读 R261＝任务书快照一致零转窗顺延实取 R262；工作树未跟踪件（cam-finish-brief/e0313w-splatstrip-ev10-a/job-cam-ev3-b1 等）均他窗在途零触碰。查库先行＝EV15 五档现文核读＋产品侧 R257/R259 落注面读点实证（五处在库命中零重证）。
- **新面消费（EV15 增补十二①②③④＋e0340 增补六⑦ motion 域面）**：motion_footprint.rs 边界节＝足迹域解锁锚三件全闭落注（①刷写列 callers 全表四域封闭〔订单带 0x6f1f 对/CWidget 位置域 0x6f63 对/视窗扫 6f0faed0＝WS32 join/流装载 6f0f9930；零引用 6f042680/6f046d80〕②FUN_6f0f4830 callers 恰一 FUN_6f0f5230＝缓存 append 臂·FUN_6f0f4ca0 零引用尾跳桩维持③FUN_6f112a60 两跳上溯 6f1126f0←6f11b180 55B 壳←6f03bad0 22B thunk←9 站队列/能力带·6f1139e0←6f1123b0＝占位/占用校验服务间接消费·产品零承载面〔order_validation.rs 亦零引用〕）＋0x01-tag 插入站 census 对齐注（产品只承载足迹本体与吸附＝插入/刷写站不转录登记面沿留维持）；motion_cluster.rs 边界节＝布点锚点值面定谳（DAT_6fbc6724/6fbc6730＝atof("5.5") 双锚同源 5.5f 默认 CRT thunk 装填链＋FUN_6f11ac10 34B [K+0x80]&0x20 门选锚 accessor＋xrefs 各五站＋.data 静态≠运行期两态分立；布点锚点业务名静态不可取维持）。
- **核现文四面零触碰 join**：批门 FUN_6f26b620（增补十③已闭·motion_walk.rs R257/R259 落注面维持）/0x2100001 泵上游链（e0256 增补十/十一已闭·production_queue VT32C_QUEUE_RET 注维持）/N1/N3/N4/N9（e0261 清账注记三已闭·formation_band+waypoint 落注面维持）/u10 cursor=CDataStore（e0219 增补四/五已闭·产品零承载面 grep 三再证）＝EV15 台账零触碰声明核读一致，各档本窗只落 join 声明消费注记（e0250 十四/e0340 五/e0256 八/e0261 六/e0219 三〔CRLF 保形〕）。
- **非本窗域登记接转**＝e0340 增补六①–⑥面（resolver 深链/复合门消费域/morph 复位臂体级/CInfoPanel 宿主/morph raw 降格/沿留收账）＋⑦余两面（CGameUI ctor join/D2 池柄闭）＝unit_attrs/ability/HUD/economy 域承载面，非本窗允许域＝登记不消费接转归属域窗（e0340.md 消费注记五）。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**＝隔离树配方（archive 847896a3＋叠触及件＋独立 target＋testdata Junction）cargo check -p war3 --lib EXIT=0（1m16s）＋触及三套件 motion_pathclose_e0250 19/19·battle_wsimsub_e0231 100/100·battle_fmod_e0330 9/9 零回归（测试 exe 拷 %LOCALAPPDATA%\Temp\wsim-w14-iso-20261212\ 实跑）＋rustfmt 触及两件 --check 幂等＋行尾守恒（触及 rs 两件 i/lf w/lf 保持·numstat cluster 12/1＝注记升级替换形自身锚行/footprint 28/0 纯追加·五档纯追加零删除·台账/tr-battle 纯 LF）。
- **沿留移交（R263 起）**＝FUN_6f6cbb20 体逐句／五槽 502 站逐站类名批注余量／FUN_6f57dac0 余三张 vtable 承载类（0x6f9f81ac/0x6fa1bdd0/0x6fa4117c）/morph 两大体 FUN_6f624090/6f62e960 逐句转录（raw 在库按需）/FUN_6f118e20/6f117a40 逐句按需（R258 原样）/0xa9-0xaa 文案表（三轮零线索须新通道）/blighted 词表（E-0259/E-0278 域）/D2 活实例运行期面＋e0340 ①–⑥域面归属域窗消费沿留＋R260 沿留原样（Tick 接线/⑿ RNG 真字节/旋转角积分源/OnWheel 三数）。
- **账目**＝crates/war3/src/world_runtime/motion_footprint.rs（doc 注记追加）＋motion_cluster.rs（doc 注记追加）＋docs/evidence/{e0250.md 消费注记十四,e0340.md 消费注记五,e0256.md 消费注记八,e0261.md 消费注记六,e0219.md 消费注记三}＋docs/tracks/tr-battle.md 前沿行 R262 插入＋本节＋任务记录 .zcode/plans/wsim-w14-20261212.md（新件 LF）＝补丁块留 .local/wsim-w14/ 不入仓＝隔离树 .local/wsim-w14-iso*/ 不入仓；EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰；他窗在途件零触碰零卷入。

## R263（2026-12-12 CAM-EV3 相机链收尾·阶段一取证窗（CAM-FINISH 任务书两阶段之一；班中双撞号注记：初取 R261＝WSIM-EV15 先落库 13ded9f5，重读 R262＝WSIM-W14 在途在档＝实取 R263）：八面证据洞铺齐——零桥 Capstone＋共享桥一 job＋语料直读；零 crates 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **开工核**：HEAD a914b86f（班中并行窗推进，触及面零交集）；双哈希 certutil 一致（War3.exe `487622df…5e0f2`/Game.dll `e04d1716…0c3a`）；哨兵 clean；桥热队列 0。
- **定谳**（详 e0323.md 增补 CAM-EV3 节＋e0193/e0209 增补）：①FUN_6f37be80=框选投影器翻正＋世界带无专用视基构造体（两 save/reset/restore 壳 6f378850/6f3accf0）＋Tick 尾槽3 提交壳 FUN_6f346130（沿留㊁收窄＝场景相机同步方新沿留）；②FUN_6f18f9d0 记录眼球位公式（at−d·forward，a0/a6 域=E-0295⑲ 同域钉死）；③SetCameraRotateMode 全链闭（JASS 注册→0x6f1f4290→FUN_6f345c80 中心+偏移+角清零+补间节点挂 [cam+0x4c0]；+0x4ac 带内值写站=0⇒推进唯一路径=属性动画 tick；模式 2 读出体 FUN_6f344d80=[cam+0x4bc]+wrap角）；④FUN_6f341f10 eye 侧噪声闭（使能门+0x31c/gen3+gen4/θ=[+0x37c] mag=[+0x414]＝沿留㊃闭原生域同源/z=min 对称）；⑤FUN_6f341a70 真体闭（两段列主序仿射+四界钳制 x:0x4d0/4d8 y:0x4cc/4d4+3×3 九点地形高度加权均值，权重带+0x570..590/格步全局 0x6fa5390c/采样器 6f76fab0 x87 st0，callers 恰 7）；⑥CinematicPanel vt+0xd4 施加方三通道负结论＝静态不可达（留他机动态探针/帧树走查刀）；⑦控制台皮肤=帧定义声明侧定谳（ConsoleUI.fdf 9 Texture 面全声明 sha16 76a3208e…，DecorateFileNames 裸名链；E-0209②收窄＝无 Backdrop 面≠无 Texture 面）；⑧滚轮链字节钉死（WM_MOUSEWHEEL→/120→焦点视图 vt+0x44@0x6f1515fd；视图+0x10=类型域）但战略视图类 vftable 未定位＝三数留他机动态探针（ADR-0018 硬门维持不落码）。
- **验证（定向；全量未跑〔多窗口令 2026-12-05；纯取证零 crates 故 cargo 不适用〕）**：probe_cam_ev3_static.py **86/86** PASS＝`--write/--check` 双跑同哈希 `32642f1e…97a1fc`（8,115 B 纯 LF）；行尾守恒（e0323/e0193 纯 LF 追加零删除、e0209 worktree CRLF 形按入库 i/lf 归一）。
- **沿留移交（R264 起）**：新沿留㊀–㊅（场景相机对象载荷每帧同步方／滚轮三数〔他机动态探针〕／视图管理器注册链+战略视图 vftable／[cam+0x4bc] 活值语义／FUN_6f341f10 头支 [cam+0x4c] 门语义／边界投影权重带+格步当前值=运行期事实）＋CAM-EV/CAM-EV2 既有沿留（⑿ RNG 词流等）原样。
- **账目**＝docs/evidence/{e0323.md 增补 CAM-EV3 节＋号位订正,e0193.md 增补⑥三通道负结论,e0209.md 增补⑦语料定谳+②收窄+契约}＋evidence/{jobs/job-cam-ev3-b1.json,parsers/probe_cam_ev3_static.py,summaries/cam-ev3-static.txt,raw/out-20261212101949-cam-ev3-b1-umh3.json}＋docs/tracks/tr-battle.md（前沿行 R263 插入，HEAD blob 构造）＋本节（HEAD blob 追加）＋任务记录 .zcode/plans/cam-ev3-20261212.md（新件 LF）＝补丁与侦察脚本留 .local/cam-ev3/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班或下一登记窗（W11 已预注「CAM-EV3 在途件 token 归其收班或下一登记窗」）＝他窗在途件（WSIM-W14 系 M 件：motion_cluster/motion_footprint/e0219/e0250/e0256/e0261/e0340/台账 R262 节）零触碰零卷入。

## R264（2026-12-12 CAM-TICK-W 相机 tick 接线刀＋边界钳制刀（CAM-FINISH 阶段二刀①③；刀② up 承载注记随刀 doc 面〔CAM-FINISH-W 并行窗承 camera_record 建模核〕；开工实读末节 R263＝本班阶段一 CAM-EV3 窗先落库，顺延取号）：CAM-EV3 ①③④⑤ 定谳面消费——零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **落码**：`camera_fog/camera.rs`＝`CameraBoundary` 四界显式输入新类型＋`CameraRotateModeState` 定谳重构（sweep_rad→rate_rad_per_sec＋elapsed/angle_rad/target_offset/eye_offset 捕获域）＋`CameraState` 增 target/source 噪声 gen 走值态（gen1..gen4；seed=显式输入、零态=零位移）与 boundary 域＋`step_rotate`（+0x4ac 软加不回卷、读面回卷）/`step_noise`（使能门内各推一步＝FUN_6f341f10 体级结构）＋渲染读面三件（tick_target=rotate 合成→四界钳制；render_target=＋target 噪声偏移；render_eye=球坐标导出＋source 偏移——基线每帧重导出非累积 R4 注记）＋`set_rotate_mode` 按定谳重构（捕获双偏移/角清零/rate+duration）。`camera_fog/noise.rs`＝ZERO 零态常量。`world_entry.rs`＝camera_step_dt 扩为相机 tick（tweens→rotate→noise）。`bin/game_client/game_camera.rs`＝from_state 切渲染读面＋承载声明更新（up=ẑ 维持〔CAM-EV3 ① 同步方沿留〕）。
- **沿留登记（档注逐条）**：钳层=读面施加（原版=提交站 0x6f3421ee/FUN_6f37c520）；eye 轨道合成应用站未逐句；⑿ RNG 词流；边界仿射两段+九点 z 采样（结构在档、系数/权重/格步=显式输入）；rotate 到达判定帧位=沿留㊀同族；GetCameraTarget/EyePosition natives 仍读原域值面（slot 缓存语义接转=沿留）。
- **验证（定向；全量未跑〔多窗口令〕）**：`camera_tick_e0323` **6/6**（新件；期望=独立模型复算——首跑二红均自检钉值〔f32 减法回收≠加法结合/cos(π/2) 尾差/捕获断言 target 假设〕改测试不改产品）＋同域回归四件 **battle_camera_fog_e0323 6/6〔rotate 断言按定谳重构：rate_rad_per_sec/角清零/捕获偏移=(44,55,66)−center〕·camera_tween_step_e0323 5/5·camera_noise_e0323 6/6·game_camera_render_e0323 3/3**（exe 拷 %LOCALAPPDATA%\Temp\cam-tick-20261212\ 通道）＋`cargo check -p war3 --lib`/`--bin game_client --features "render win32"` EXIT=0 零警告＋触及六件 rustfmt 幂等＋行尾守恒（六件 LF；world_entry.rs 纯 CRLF 保持）。
- **账目**＝crates/war3/src/world_runtime/camera_fog/{camera.rs,noise.rs}＋crates/war3/src/world_entry.rs＋crates/war3/src/bin/game_client/game_camera.rs＋crates/war3/tests/{camera_tick_e0323.rs 新件,battle_camera_fog_e0323.rs 断言重构}＋docs/tracks/tr-battle.md（前沿行 R264 插入＋R262/R263 次序修正——R263 提交时 WSIM-W14 R262 先落库致插入点位低一位）＋本节（HEAD blob 追加）＋任务记录 .zcode/plans/cam-tick-w-20261212.md（新件 LF）＝他窗在途件（CAM-FINISH-W：camera_record.rs/mod.rs 挂载/camera_record_eye_e0323；AUDIO-W12：splatkeys 系/audio-asset-ledger/e0279/tr-audio；EV16 系 job 件）零触碰零卷入＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰。
- **沿留移交（R265 起）**＝CAM-EV3 新沿留㊀–㊅＋本刀档注沿留（钳层/eye 轨道合成/natives 语义接转）＋刀④ 控制台 Texture 面＝本窗续刀另提交。
## R265（2026-12-12 CAM-FINISH-W 号位订正＋账目节补登笔〔本窗=R264 初取·CAM-TICK c6439b99 同号先落库＝改号 R265〕；零 REA job 零新 E-ID 零 crates 触碰 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台）

- **班中双撞号与覆写实录（改号主因）**：本窗开工实读台账末节 R263 顺延初取 R264；并行 CAM-TICK 窗同读 R263 同取 R264——其提交 **c6439b99 先落库**（台账 R264 节＋tr-battle R264 前沿行＝HEAD blob 构造＋检出覆写本窗工作树**未落库**插入）＝按「先落库保号、后到让号」本窗改号 **R265**；本窗提交 0778694d（先于 c6439b99 落码五件：camera_record.rs/mod.rs/camera_record_eye_e0323/e0323 消费注记六/任务记录）文内与 docs 内「R264」字样＝**指本节（号位订正归档）**；本窗原拟 R264 台账节/tr-battle 前沿行因覆写＝EOL-SKIP 未达库＝本节补登·前沿行 R265 本笔插入。
- **双窗分刀互认（在档互证）**：CAM-TICK c6439b99 文内明记「CAM-FINISH-W 并行窗承 camera_record 建模核零触碰」＝刀② up 源域公式承载归本窗〔本窗 0778694d 已落：camera_fog/camera_record.rs FUN_6f18f9d0 eye＋E-0295 事实⑲ up 纯函数核＋camera_record_eye_e0323 5/5〕；刀①③（tick 接线＋边界钳制）＝其 R264 节承载；刀② JASS native 承载=已提交既有面 camera_fog_natives.rs（两窗零改动互证）。两窗交付面零交集零重复落码。
- **号位影响面清单**：e0323.md 消费注记六（「台账 R264 节」处本笔订正为 R265＋注记）；.zcode/plans/cam-finish-w-20261212.md 任务记录（班中订注节追加）；tr-battle 前沿行 R265 本笔插入（其 R264 行原样零触碰）；本节。CAM-TICK R264 节/前沿行/任务记录零触碰。
- **验证**：纯文档笔零 crates＝行尾守恒（台账/tr-battle CRLF 盘面整行插入·e0323 纯 LF·任务记录 LF）；numstat 纯追加/锚点订正零删除。
- **沿留移交**：CAM-EV3 沿留㊀–㊅＋CAM-EV/CAM-EV2 既有沿留原样（与 R264 节移交一致·双窗同源不冲突）；CAM-TICK 刀④ 控制台 Texture 面发射＝其续刀另提交（其文内预告）。


## R266（2026-12-12 WSIM-EV16 对局线沿留续取证窗〔班中双撞号：初取 R264＝CAM-TICK c6439b99/CAM-FINISH 补登 97c07340 先后落库 R264/R265＝按「先落库保号、后到让号」改号 R266〕：清 R262 沿留移交选批——e0340 增补七＋e0250 增补十三；REA 九 job ev16-a..i（raw 9 件 559 调零 isError）＋零桥 join（e0340x/t/g/z＋wsimev14-j＋ev15-b）；探针 probe_wsim_ev16_static.py 253/253 双跑同哈希 sha256=8320a75b…0dfa4；零 crates 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台）

- **开工核**：基线 b17c9243（W14）；动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`/Game.dll `e04d1716…0c3a`；哨兵 clean；台账末节实读 R263（CAM-EV3 1448161d）＝任务书快照 R262 已被 R263/R264 前窗消费，顺延取号 R264（班中 AUDIO-EV10 87d12d4f 音频线落库，触及面零交集零触碰；收班前重读＝CAM-TICK c6439b99/CAM-FINISH 补登 97c07340 先后落库 R264/R265＝按「先落库保号、后到让号」改号 **R266**）。e0340 增补六/e0250 增补十二沿留现文核读＝R262 移交清单未被清账（R263 为相机域窗零涉本批）＝按批执行。
- **闭账面（e0340.md 增补七）**＝①FUN_6f6cbb20 体逐句全形（Storm 列名→列描述符查找原语 1121B/51 块 asm 逐句：帧 0x1040/键构造 FUN_6f6e8110 "%c_%s_%d_%d" P/D 门/缓存层 FUN_6f6de850 [ctx+0x24] mask+[ctx+0x1c] 桶+node 双键/"name" 特判 0x6f98acf8→vt+0x30/前缀表 0x6fa50e18..48 12 项 ID 类列名族 {unitID,unitUIID,unitBalanceID,unitAbilID,unitWeapID,itemID,alias×2,DestructableID,DoodID,upgradeid}→vt+0x2c/全表扫描路 FUN_6f6dd650×6f6cabe0×6f6cb3b0+跳表 0x6f6cbf84 组映射 {1..5→0,6→1,7→4,8→5,9→2,10→3,11→6}/列降序环 FUN_6f6caed0 显示名 getter（'lxam'→"Requirescount" 特判+数组下标后缀）+FUN_6f6cae10 canonical 名（维数后缀钳 4）/节点构造 FUN_6f6d4d20 {hash,keystr@+0x14,表柄@+0x18,序号@+0x1c,计数@+0x20}）＋callers 全表勘正增补六①记法＝xrefs 61 站归 7 宿主 {FUN_6f68c9f0 57B/FUN_6f68ca30 69B 孪生壳/FUN_6f68ca80 72B 在档/FUN_6f691d60 4354B×37 站/FUN_6f6944f0 2234B×19 站 两重绑定表/FUN_6f6c4ea0 402B/FUN_6f6cb680 255B}②五槽 502 站 vtable 进入层全批＝221 宿主 xrefs 分型 {纯 vtable 34/纯直调 181/空引用 6}+64 槽窗回走 59+5 兄弟表反推基 0x6f95bcbc+28 基 COL/TD 地址键全链（27 主表 off0+CPeonBar 0x6f992cd4 次表 off0x124）＝**34 宿主/84 站类名全批**（28 类表在档：五输入框类共享族 CEditBox/CGlueEditBoxWar3/CSlashChatBox/CBattleNetChatEditBox/CChatEditBox 五表同槽五宿主 {6f0afbe0@+0x2c/6f0afac0@+0x3c/6f0af490@+0x60/6f0afc90@+0xf0/6f0b0a70@+0x108}/CUnit 主表 0x6fa4a704 新钉（+0x114=FUN_6f6693e0＝E-0257 fact E 维持+表基坐实；+0x120=FUN_6f67dc40 新钉）/CBuffItemIllusion 0x6fa44004 +0x364=FUN_6f61fbe0/CAbilityNightElfBuild +0x340/348=FUN_6f526a70/6f526530（增补六③ 复位臂类承载收窄）/CAbilityAttack +0x38/3c/300/CCompAI +0x60=FUN_6f6bd110 发射编排虚槽面/CCameraWar3+CGGameUI+CWorldFrameWar3+CChatEditBox+CPeonBar+CMainMenu 等 UI/屏类各槽在档）+6 空引用死码候选 {6f1e7810,6f0ae110,6f6c3440,6f6c4d60,6f0b02e0,6f355730} xrefs+imm32 双扫全零③FUN_6f57dac0 slot195 五表定谳＝xrefs 恰 5 槽 {0x6f9b588c,0x6f9c77b8,0x6f9f81ac,0x6fa1bdd0,0x6fa4117c}＝**CAbilityCargoHold(0x6f9b5580)/CAbilityBunker(0x6f9c74ac)/CAbilityEntangleCargo(0x6f9f7ea0)/CAbilityDevourCargo(0x6fa1bac4)/CAbilityMeatCargo(0x6fa40e70) 五 cargo 族主表 slot195**（R261② 两已知类名维持+三新类补全；Entangle 表尾邻接名串块 5 串互证；CAbilityAttack 表 slot195=FUN_6f478ce0 负对照）④morph 全形＝FUN_6f652c80 体 asm 逐句（增补四位表复核全成立+三精化：FUN_6f1c3330 两参形 [0x6fbe4238] 全局单例 ECX/四食物支源分立撤销臂新类型id vs 计账臂旧CUnit/减增两臂均带 [P+0x248] 峰值 max）+FUN_6f653220 全形转录（伪码 763 行 26 步全形：SEH 体/类型门直退/记录装载/旧型 0x10·0x40 施加/玩家名门/FUN_6f652c80/预刷新/[0x81..84] 换装/布点旗 join/hero 门 0x41..0x74/struct→CUnit 拷贝带 {+0x92 分类位和,+0xbe/+0xbf 两 float,+0x24c=FUN_6f67c110}/[+0x5c] 旗字六位/AUAbilReplaceInfo 块+attack-type getter FUN_6f668e40 switch 五臂/选区两轮/屏计数门 FUN_6f76e3d0≥6000/param_8 双臂快表安装 vs 数组构建 tag s___AUAbilReplaceInfo___6fb9b81c/0x2f8·0x2fc 尾门 UCOMISS 相等臂 6f64c6a0 不等臂 6f64c780/玩家峰值域 [P+0x34]≠0→FUN_6f274330(1)/新型 0x40 收尾）+两大体结构面（FUN_6f624090 46f440×8 零循环+FUN_6f653220(0x1022)+FUN_6f652c40 第三供给变体；FUN_6f62e960 ×6+FUN_6f044150 五槽门尾调 join+独有 FUN_6f62cac0/6f669be0/6f5de9c0；共享骨架七体）⑥0xa9/0xaa 文案表维持 UNPROVEN（第四轮零新线索；新通道=运行期/harness 归他机）⑦blighted 域界标注（七项词表+两列身份 preventPlace/requirePlace 已由增补四/五闭＝E-0259/E-0278 域界登记不越界）⑧R250 沿留「记录五 token 槽消费方」收账＝getter callers 7 宿主全具名消费域闭。
- **闭账面（e0250.md 增补十三）**＝任务⑤ FUN_6f118e20/6f117a40 逐句转录（raw 在库 wsimev14-j 零新 job）：FUN_6f118e20 414B/14 块＝布点簇邻近目标选择体（[ECX+0x80]&0x200 短路门/计数 [+0x38]/表基 [+0x28]+0x14 stride 0x2c/FUN_6f10d790+三分量链/项旗 [entry+0xa8]+0x88&0x200000 双最值索引道偏好置位道；伪码 local_8 赋值缺口注记＝asm 复核沿留）；FUN_6f117a40 709B/20 块＝布点簇 0x200000 旗批量置位体（FUN_6f115a50 头/正序分量环 afStack_78/FUN_6f11a720 中段/逆序环 [entry+0x28]&0x10000 门/nibble ([entry+0x14]+0xd8>>0xc)&0xf 优先级/0x200000 置位）；两体与 FUN_6f116d00 同族＝0x6f117-0x118 布点簇三体；域界＝布点簇项旗域 lesson 61 沿守。
- **班中实录**＝TD 名索引配对串位一轮（ev16-f raw 顺序＝字典插入序非 col 排序；改地址键重推全链，raw 字节双证＝TD 0x6fba4d0c=CAbilityDevourCargo 等 28 名全对齐）＝R261②/E-0257 fact E 双双维持（0x6f9b5580=CAbilityCargoHold/0x6f9c74ac=CAbilityBunker/0x6fa4a704=CUnit 主表）＝本窗勘正候选撤回记录在档（探针 S2i/S2j/S2i2 维持断言）；探针班中九笔自身钉值修正（占位 digest 六笔/串位/S1s NUL/S1u dup/S2k/S3i/S3d）全自检面非事实面。
- **验证（定向；全量未跑〔多窗口令 2026-12-05；纯取证零 crates 故 cargo 不适用〕）**＝probe_wsim_ev16_static.py 253/253 PASS＋摘要 evidence/summaries/ev16-20261212.txt（257 行纯 LF）--write/--check 双跑同哈希 sha256=8320a75bb3b3767a193fd9128ce0ecf8f5336e872bb4b92cc43dd7f14be0dfa4；行尾守恒（e0340.md 纯 LF 313→342 零删除/e0250.md 纯 LF 1536→1545 零删除/台账纯 CRLF 追加/tr-battle 纯 CRLF 整行替换/探针+摘要+任务记录纯 LF 新件）。
- **账目**＝docs/evidence/e0340.md 增补七（29 行纯 LF 追加）＋docs/evidence/e0250.md 增补十三（9 行纯 LF 追加）＋evidence/{jobs/ev16-a-cbb20.json…ev16-i-consumers.json 九件, raw/out-20261212105821-ev16-a-cbb20-kqb9.json…out-20261212110920-ev16-i-consumers-l7o6.json 九件, parsers/probe_wsim_ev16_static.py, summaries/ev16-20261212.txt}＋docs/tracks/tr-battle.md 前沿行 R264 插入＋本节＋任务记录 .zcode/plans/wsim-ev16-20261212.md（新件 LF）＝补丁脚本与工作件留 .local/wsim-ev16/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗（e0340 增补列拟议 token「增补七 R264」在档）＝他窗在途件（CAM-FINISH camera.rs M 件等）零触碰零卷入。
- **沿留移交（R267 起）**＝五槽直调 181 宿主的类/域注记（band+callers 层逐宿主）／FUN_6f691d60（4354B 37 站）/FUN_6f6944f0（2234B 19 站）两大绑定表列名全表转录（绑定对机械提取同 FUN_6f693130 配方）／FUN_6f652c40（第三供给变体）体级／FUN_6f667900 尾调 FUN_6f044150 的 FUN_6f62e960 语境精名／CUnit 主表 0x6fa4a704 全槽普查／CBuffItemIllusion-CUnit 继承关系（+0x364 共享实现面）／FUN_6f118e20 local_8 asm 复核/FUN_6f117a40 FUN_6f11a720 中段逐句/布点簇项旗位业务名／0xa9/0xaa 运行期文案面（他机）／blighted 消费面（E-0259/E-0278 域）／D2 活实例运行期面／R260 相机域沿留原样（R263 CAM-EV3 移交清单为准）。
## R267（2026-12-12 CAM-EV4 相机域沿留续取证窗〔班中撞号：开工实读台账末节 R265 顺延初取 R266＝WSIM-EV16 61dcd7ed 先落库 R266＝按「先落库保号、后到让号」改号 R267〕；清 CAM-TICK R264/CAM-FINISH R265 沿留移交＋CAM-EV3 新沿留㊀–㊅ 静态选批＋CAM-EV/CAM-EV2 既有沿留抽核；REA 两 job cam-ev4-b1/b2＋零桥字节普查 151/151；零 crates 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台）

- **开工对账**：动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`/Game.dll `e04d1716…0c3a`/Storm.dll `f8f519cf…`＋哨兵 clean（开工 HEAD 97c07340）＋台账末节实读 R265（本窗初取 R266；班中重读＝R266 已被 WSIM-EV16 61dcd7ed 落库＝改号 R267 取号错开）＋e0323.md CAM-EV3/消费注记六现文核＝沿留未被消费（R264/R265 均写码窗）零重复对账。查库先行全数在档引用（E-0213/E-0264/E-0295/E-0292/E-0231/CAM-EV2 ⑴–⑹/CAM-EV ⑹⑻–⑿/e0323-camera-fog-static natives 链/e0211 站 1008–1015/E-0193 事实A）。
- **REA job**：`cam-ev4-b1.json`→`out-20261212112649-cam-ev4-b1-lf8s.json`（batch_decompile×20〔FUN_6f342020/6f341950/6f3428e0/6f343460/6f3437d0/6f340990/6f345e70/6f03af40/6f0458a0/6f045880/6f199400/6f1ae7e0/6f18ecd0/6f342d80/6f13f240/6f77c560/6f0956b0/6f341d10/6f346ff0/6f33fdd0〕＋procedure_callers×10＋procedure_info×4，16 call 全 ok）；`cam-ev4-b2.json`→`out-20261212113228-cam-ev4-b2-atcc.json`（batch_decompile×18〔FloatModifier 族 6f03abc0/6f043e10/6f043d80＋载体 6f340f40/6f340fa0/6f0457d0/6f03f380＋补间 6f11f280/6f109f60/6f10d790/6f03adf0/6f045760＋注册 6f346850/6f346730/6f1260c0/6f344ca0/6f18fae0/6f8784f0〕＋callers×2＋resolve_containing_procedure(0x6f342dbe)＝FUN_6f342db0，5 call 全 ok）。
- **八面定谳**：①钳层＝提交站施加定谳（FUN_6f342020 provider 体序：旋转合成[+0x4ac]→FUN_6f341a70@0x6f3421ee→pan-z 分支→+0x1a4 stat→target 噪声→FUN_6f346130 提交壳〔＝HLISTENER [cam+0x3c] slot 0 掩码写，CAM-EV3 ①「槽 3 提交壳」勘正〕→mode≠2 平滑尾〔守卫 0x6fbe634c→模板 [0x6f951eb4..ec4]=1000.0/0.8/0.15/10.0/1.5f→[0x6fb69704..714]→dist²≤1000² 混合 out=new·f+old·(1−f)〕；FUN_6f341d10 mode1 同构复核；产品 tick 面施加＝同站同序销案）。②⑥natives＝HCAMERA [cam+0x34] slot 7/8 读定谳（FUN_6f343150 edx=7/FUN_6f3431c0·0x6f342890 edx=8——CAM-EV3 ⑵「槽 3 缓存读」勘正；FUN_6f18e700 读核 record.vt+4/+8 分派；FUN_6f18ecd0 EDX=slot 定谳＝CAM-EV2 ⑶「包装号 push imm=slot」勘正）；注册站 slot 表字节级（FUN_6f346850={8:FUN_6f342020(0.0f),7:FUN_6f341f10(−1.0f),6:rotation 换臂〔mode2→FUN_6f344d80｜否则 +0x15c〕,2:FARZ 门,0/1/3/4/5:AOA/距离/NEARZ/FOV/ROLL 载体}；FUN_6f346730 清 [cam+0x40] slots0..8＋[cam+0x5c]{1:FUN_6f341d10,4:FUN_6f341c70}）；mode0/2 [cam+0x34]==[cam+0x40]⇒natives 活分派 provider 本体（读副作用=全链+提交+平滑）；mode1=mdx 槽缓存；产品「natives 读原域值」=接线缺口登记（行为对齐归写码窗）。③RNG 词流＝算法级闭环（FUN_6f199400 字节级：回卷 {−4/+0xbc(188),−12/+0xd4(212),−24/+0xec(236),−28/+0xf4(244)}＝Ghidra 伪码 184/200/212/216 勘正作废、词=rol1(b3')⊕rol2(b2')⊕rol3(b1')⊕b0'、dword 表 0x6f964e48 64dword 在档；FUN_6f1ae7e0 seed＝byte0=(seed%0x3d)·4/byte1=(seed%0x3b)·4/byte2=(seed%0x35)·4/byte3=(seed+(seed/0x2f)·0x11)·2^26〔magic 0x22b63cbf/0x4325c53f/0x3521cfb3/0xae4c415d〕；gen 推进=(seed,表) 纯状态确定函数＝产品 seed 显式态承载算法级闭合，真字节=执行级沿留收窄）。④边界＝静态初值勘正（[0x6fa53908]=2/[0x6fa5390c]=500.0f 落 .rdata＝「运行期事实」降格静态定谳；权重缺省=[2,3,2,3,2,3,2,3,2]＝.rdata 常量族 0x6fa53910/14/18=2.0/3.0/2.0〔ctor 恒等被 FUN_6f343460 复位覆盖〕；×z 臂 +0x530/53c/548 零字节引用=z≡0 编译消去；FUN_6f341a70 定长转录 [0x6f341a70,0x6f341c64) ret 8＋中段 ret 后续跑实证；FUN_6f343460 翻正=缺省复位器〔距离 1650/FOV 70°/farz 5000/nearz 100/AOA 90°＋HCAMERA 0x170B/HLISTENER 0x70B 惰建 +0x34=+0x40 同源＋mode0+FUN_6f346850；callers={0x6f349fa0,0x6f355730}〕）。⑤rotate 到期＝结构级定谳（节点=FloatModifier〔FUN_6f03af40 体级：0x6f120628(0x10,"FloatProp.cpp",0x77)＋{vt 0x6f952910,ref,−1,−1}＋FUN_6f0454d0 入表＝e0264 沿留闭〕；到期门=FUN_6f11f280 `comiss [entry+0x04]` jae 停推＋脏旗 0x10000＋最小步 [0x6fb59394]＋inc [entry+0x50]＋FUN_6f10aa60；复位体 FUN_6f109f60={0.0f,−1,0}；句柄释放 FUN_6f346ff0（DAT_6fbe40a8/tag−2/代际 entry+0x18==handle[3]→vt+8→清 0）；载体对象=TRefCnt 系〔ctor 0x6f98b2cc/0x6f98b2ec·dtor 0x6f340990 换装 0x6f95214c；vtable 首槽=析构对＝本窗修正「vt+4 计算成员」假读〕；主 tick 遍历根序帧位=沿留收窄）。⑦㊀记录同步=方向定谳（HCAMERA slot7/8 喂入三站：FUN_6f77c560 mdx 轨迹施加〔CAM-EV2 ⑦㊀ 闭；标量门 FUN_6f77a940→vec3 FUN_6f77d3d0×2→slot7/8/6；caller FUN_6f77c2f0 stride 0xdc 阵列评估〕＋FUN_6f13f240 阵列重建〔[world+0x4548]/[camobj+0x50]→slot7/[camobj+0x98]→slot8；caller FUN_6f1260c0 设置管线→FUN_6f1261d0〕＋FUN_6f0956b0 attach〔E-0295 join〕；CCameraWar3→记录域反向每帧同步=零静态写站＝单向喂入定谳）。⑦㊃㊄=闭（+0x4bc=进模式 ROTATION 快照〔FUN_6f345c80 尾读 +0x15c→写 0x6f345e45〕；+0x4ac 累积/+0x15c ROTATION stat 分立三域；[cam+0x4c] 写站=FUN_6f345e70 arg4〔SetCameraTargetController 实现：+0x44 TRef 交换+偏移 Vec3+0x48/0x4c=arg3/4；callers={0x6f1f41b0,0x6f1f42f0} JASS＋{FUN_6f344420,6f344ca0,6f346440}；FUN_6f344ca0=复位站〕）。⑧CAM-EV ㊃ 记录流抽核＝vt+0xc 装载臂 FUN_6f043d80＋快照/装载 walker（FUN_6f341950/FUN_6f3428e0）静态 callers=0＝触达未决不裁；CAM-EV2 ⑦㊀=FUN_6f77c560 闭；CAM-EV3 ⑤「运行期事实」降格静态定谳。
- **验证（定向；全量未跑〔多窗口令 2026-12-05；纯取证零 crates 故 cargo 不适用〕）**：`probe_cam_ev4_static.py` **151/151 PASS**（--write/--check 双跑 IDENTICAL，摘要 `evidence/summaries/cam-ev4-static.txt` 9,644B sha256=`eb5070b8…f5352f2`）＋两 job raw 全 call 非空非 isError＋行尾守恒（e0323.md 纯 LF 保持 bareCR=0·台账纯 CRLF 追加·tr-battle 纯 CRLF 整行插入·探针/摘要/任务记录纯 LF）。
- **账目**＝docs/evidence/e0323.md（增补 CAM-EV4 节，锚插「索引行迁移（W10 迁段）」节前）＋evidence/{jobs/cam-ev4-b1.json,cam-ev4-b2.json,raw/out-20261212112649-cam-ev4-b1-lf8s.json,out-20261212113228-cam-ev4-b2-atcc.json,parsers/probe_cam_ev4_static.py,summaries/cam-ev4-static.txt}＋docs/tracks/tr-battle.md 前沿行 R267 插入＋.zcode/plans/battle-parity-ledger.md R267 节＋.zcode/plans/cam-ev4-20261212.md（任务记录新件 LF）＝补丁脚本与 dump 工作件留 .local/cam-ev4/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗（E-0323 增补列拟议 token「增补 CAM-EV4 R267」在档）＝他窗在途件（P3-GLUE-W e0270/e0271/tr-glue、fdf/cframe＋game_hud＋frameui 控制台皮肤续刀 M 件、cam-finish-brief 未跟踪件）零触碰零卷入。
- **沿留移交（R268 起）**＝主 tick 遍历根序/补间精确帧位（CAM-EV ㊀ 收窄维持）／滚轮三数（他机动态，ADR-0018 维持）／视图管理器注册链＋战略视图 vftable 槽 17 体（UI/输入域窗领，E-0193 事实A 工厂表=候选域指针）／FUN_6f341950/FUN_6f3428e0 运行期触达面（静态 callers=0，vtable 间接候选，不裁死码）／平滑尾公式形逐句（常量面在档）／RNG 词流真字节逐位（他机执行级）／natives 读副作用运行期时序（执行级）／CAM-EV 沿留㊂（FUN_6f10e690 子对象解析族）㊃ 余额原样／CAM-EV2 ⑦㊁ 视图消费归属余额原样（CAM-EV3 ① 翻正在档）。

## R268（2026-12-12 CAM-CONSOLE 控制台 Texture 面发射刀（CAM-FINISH 阶段二刀④；刀⑤滚轮/CinematicPanel 证据未闭合不落码〔ADR-0018 硬门＋CAM-EV3 ⑥ 三通道负结论〕；开工实读前沿 R267〔CAM-EV4〕顺延取号）：CAM-EV3 ⑦ 语料定谳消费——控制台基线 quad 0→12；零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读〔帧面=SUMMARY 数值〕）

- **落码**：①emission 层 CSimpleTexture 语句面（`walk::emit_texture_face`：File 三读器〔frameui::texture_face_file〕＋TexCoord UV 窗＋AlphaMode 模式字节〔E-0085：DISABLE=0/ALPHAKEY=1/BLEND=2/ADD=3〕＋E-0223② 调制色；`texture_index_mode` 带模式入表、texture_modes 同下标对齐）与背板路互斥（Texture 帧≠背板路防双发）；②匿名元素帧解析通道＝`FrameBody::def_node` 装载链回填（DefNode 增 tree_id〔Layer 折叠 None〕＋build_child/build_from_defs 回填）＋`node_of_frame` def_node 回退（无名 Texture 面 name 查不可达=原 0-quad 根因）；③Anchor 单点语句（`Anchor A,x,y` 三值文法〔E-0009 Frame/Layer/Texture 域〕＝同槽父锚 from=to=A、relative=父帧〔FUN_6f0bd8a0 六参原语形对合：[this+8+slot×4] 槽表/显式 relative/脏旗——CAM-EV3 窗零桥体转录；FDF loader 侧调用站未逐句=登记推断面〕；tree.rs 树构建期解析入 LayoutInputs::anchor_points〔faces 槽表 token 法〕→solver 消费）；④值侧名字完成（first_frame 变体检索前置 `.blp` 补名——E-0223⑤ FUN_6f0c11e0 端锚；Console 族皮肤值无扩展名语料形 vs EscMenu 族自带）；⑤bg_resolver 并 File 读。基面机械：DefNode 字面量 37 站补 tree_id: None（机械脚本 v2 锚定 fdf_kind 行；首版花括号扫描脚本对字符串内大括号失衡已回滚重做）。
- **新基线（再勘正）**：WaitWorld 首帧 hud_quads 0→**12**（ConsoleUI 9 面 ALPHAKEY＋ResourceBarFrame 3 图标；UpperButtonBar 0＝SIMPLEBUTTON NormalTexture 面机制沿留；CinematicPanel ctor 隐藏照旧）；纹理 7 裸名全经 E-0183① 链解析。六套件基线逐站重钉（game_hud_e0209 8/8／hud_cinepanel_ctorhide 3/3／game_hud_render 2/2／game_hud_world 3/3／game_hud_session 6/6／battle_hud_e0333f 12/12）＋新套件 `hud_console_tex_e0209` 4/4（语料 sha16 直读＋走查发射面）＋树消费回归八套件（ctrlrt_kbdnav 19/input_route 10/menu_all_screens 5/screenmgr_closure 8/screenmgr_ext 11/screenmgr_loading 6/slot55_loading_band 17/slot55_loading 11）全绿。
- **验证（定向；全量未跑〔多窗口令〕）**：debug game_client 离屏实跑对照（drive_dota 配方，离屏 y=-30000＋PrintWindow 800×600）：SUMMARY **hud_quads=12 hud_textures=7**（修复前 0/0）＋PLAYABILITY playable=false 红线维持＋exit=budget 预算尾正常退出链＝cargo check -p war3 --lib/--bin game_client --features "render win32" EXIT=0＋rustfmt 触及件幂等＋行尾守恒（触及件 LF/CRLF 各守原形零混合）＝班中基点注记＝他窗三笔先后落库（CAM-FINISH-W R265 号位订正节／WSIM-EV16 R266／CAM-EV4 R267）触及面零交集。
- **预存破编译登记（他窗域欠账不代修）**：`jass_vm_exec_e0211`（variable_events_e0242）12dc7972 串堆迁 core 以来 NativeBridge 新增 intern_string/runtime_string_text/VmSession.strings 迁移未同步＝BRIDGE-FIX-W2 同类欠账（本窗 --tests 全目标 check 被其阻断，触及套件逐一定向验证）。
- **账目**＝crates/war3/src/{dialog/face.rs,fdf/{cframe.rs,cframe/build.rs,cframe/tests.rs,slot55/loading_band.rs,slot55/tests.rs,tree.rs},game_hud.rs,game_hud/{bind.rs,first_frame.rs},glue/{evtrt/tests.rs,screenmgr/tests.rs},render/{frameui.rs,frameui/layout.rs,frameui/walk.rs}}＋crates/war3/tests/{hud_console_tex_e0209.rs 新件,game_hud_e0209.rs,battle_hud_e0333f.rs,game_hud_render_e0209.rs,game_hud_session_e0255.rs,game_hud_world_e0209.rs,hud_cinepanel_ctorhide_e0193_e0177.rs,ctrlrt_kbdnav_e0094.rs,input_route_e0094_e0174_e0117.rs,menu_all_screens_seq_e0306.rs,screenmgr_closure_e0008.rs,screenmgr_ext_e0008.rs,screenmgr_loading_e0008.rs,slot55_loading_band_e0287d.rs,slot55_loading_e0165.rs 基线勘正/literal 补齐}＋docs/evidence/e0209.md（消费注记 CAM-CONSOLE）＋docs/tracks/tr-battle.md（前沿行 R268 插入，HEAD blob 构造）＋本节（HEAD blob 追加）＋任务记录 .zcode/plans/cam-console-w-20261212.md（新件 LF）＝补丁与探针脚本留 .local/cam-ev3/（probe_skins.py/dump_console_fdf.py/patch_*.py/fix_defnode_v2.py 等）不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝他窗在途件零触碰零卷入。
- **沿留移交（R269 起）**＝SIMPLEBUTTON NormalTexture/Pushed/Disabled 状态面机制＋String 面（CSimpleRender 字形）发射与 HUD pass 集成＋skin 域门显式输入面（玩家种族→[种族] 节）＋Anchor 语句 loader 侧调用站＋滚轮三数（他机动态探针）＋CAM-EV3 沿留㊀–㊅原样。
## R269（2026-12-12 WSIM-W15 对局线纯消费写码窗〔班中撞号注记：初取 R268＝CAM-CONSOLE e9df2f93 同号先落库＝按「先落库保号、后到让号」改号 R269；开工台账末节实读 R267＝CAM-EV4，任务书快照 R266＝本窗消费对象 EV16 未被消费零转窗〕：消费 61dcd7ed（WSIM-EV16 R266）定谳面落 objdb/unit_attrs 承载面注记——①FUN_6f6cbb20 全形＋②五槽 vtable 进入层全批＋③slot195 五 cargo 族＋④morph 全形＋⑤两大体结构面＋⑥沿留登记不取证；零 REA job、零新 E-ID、零行为改动、零 War3.exe 启动/attach、零运行期探针、零视觉判读）

- **开工对账**：动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`/Game.dll `e04d1716…0c3a`；哨兵 clean（开工 HEAD 4076afb9；班中并行窗落库 e9df2f93 CAM-CONSOLE R268 触及面零交集零触碰）。查库先行零重证＝e0340 增补七＋e0250 增补十三现文＋ev16-a..i raw 九件在库＋增补四消费注记三/增补六消费注记五（产品面落注形态先例）。
- **①objdb.rs**：FUN_6f6cbb20 全形落模块头注增补七消费节（帧 0x1040/键构造 FUN_6f6e8110 "%c_%s_%d_%d" P(0x50)/D(0x44) 门 this/缓存层 FUN_6f6de850 双键 node[0]==hash∧Ordinal_509＋out5 {+4 表柄,+8 计数,+0xc 序号}/miss 路 "name" 特判 0x6f98acf8→vt+0x30＋前缀表 0x6fa50e18..0x6fa50e48 12 项 ID 类列名族 {NULL,unitID,unitUIID,unitBalanceID,unitAbilID,unitWeapID,itemID,alias×2,DestructableID,DoodID,upgradeid}→vt+0x2c/全表扫描路三体 6f6dd650×6f6cabe0×6f6cb3b0＋跳表 0x6f6cbf84[型−1] 组映射 {1..5→0,6→1,7→4,8→5,9→2,10→3,11→6,余→−1}/列降序环显示名 getter 'lxam'0x6d61786c→Ordinal_501 "Requirescount"＋state+8 下标后缀/canonical 名 state+0xc 维数>4 钳 4/缓存节点 FUN_6f6d4d20 五字段 {+0 hash,+0x14 键串,+0x18 表柄,+0x1c 序号,+0x20 计数}）＝objdb 承载语义分界注（引擎显示名/canonical 折算层不复制＝消费面）；**增补六①「绑定表（仅 FUN_6f68ca80 一 caller）」记法勘正落注**＝callers 61 站归 7 宿主 {FUN_6f68c9f0 57B/FUN_6f68ca30 69B 孪生壳/FUN_6f68ca80 72B/FUN_6f691d60 4354B 37 站/FUN_6f6944f0 2234B 19 站 两重绑定表/FUN_6f6c4ea0 402B/FUN_6f6cb680 255B}。
- **②unit_attrs 登记面对齐**：predicates.rs `CUNIT_VTABLE_BASE_6FA4A704` 新钉常量（+0x114=FUN_6f6693e0＝E-0257 fact E 维持+表基坐实/+0x120=FUN_6f67dc40 新钉）＋宿主批注要点与 6 空引用死码候选 {6f1e7810,6f0ae110,6f6c3440,6f6c4d60,6f0b02e0,6f355730}（xrefs+imm32 双扫全零）全表落注；mod.rs 头注增补七消费节⑥＝34 宿主/84 站类名全批＋28 基 COL/TD 链（27 主表 off0＋CPeonBar 0x6f992cd4 次表 off0x124）＋221 宿主 xrefs 分型 {纯 vtable 34/纯直调 181/空引用 6}＋五输入框类共享族五表同槽五宿主（0x6f0afbe0@+0x2c/0x6f0afac0@+0x3c/0x6f0af490@+0x60/0x6f0afc90@+0xf0/0x6f0b0a70@+0x108）＋181 直调沿留。
- **③mod.rs 头注⑦**：FUN_6f57dac0 slot195 五 cargo 族（五主表各 +0x30C：CAbilityCargoHold 0x6f9b5580/CAbilityBunker 0x6f9c74ac/CAbilityEntangleCargo 0x6f9f7ea0/CAbilityDevourCargo 0x6fa1bac4/CAbilityMeatCargo 0x6fa40e70）＋Entangle 表尾邻接名串块三通道互证＋邻接模板机制表 {InstanceGenerator<CBuffHeal>/<CAbilityMeatDrop>/TInstanceAllocator<CAbilityFireBolt>}＋CAbilityAttack 表 +0x30C=FUN_6f478ce0 负对照；五槽 getter 消费域闭＝7 宿主全具名收账（增补三③五体+R261②④+本窗③）。
- **④morph_chain_va 全形精化（attack/unit 域承载面；attack_chain.rs 零触碰＝morph 承载件单源维持）**：FUN_6f652c80 两参形精化（`FUN_6f1c3330(ECX=[0x6fbe4238] 全局单例, 栈=vt+0xec() 返值)`＝增补四单参记法精化）＋参形 (flag=[EBP+8],新类型id=[EBP+0xc],旧CUnit=[EBP+0x10])+RET 0xc＋八臂位序（0x40 跳过型态迁移/①0x8→6f23e630 清 0x9/②0x10→6f249350 清 0x12/③0x1→6f24d520 置 0x9/④0x2→6f23ddd0 置 0x12/0x1000 跳食物/⑤0x800 撤计使用 6f662900(新id) NEG→[P+0x248] max+pend 0xc00/⑥0x100 计占用 6f662960(旧CUnit)→6f23dac0+pend 0x300/⑦0x200 撤计占用 6f662960(新id) NEG/⑧0x400 计使用 6f662900(旧CUnit)→[P+0x248] max+pend 0xc00）＋**四食物支源分立＝撤销臂取新类型 id、计账臂取旧 CUnit（对称记账）**＋减增两臂均带 [P+0x248] 峰值 max 复核（economy 档头「减臂同形」字节级复核成立注）；FUN_6f653220 全形精化（SEH 体 handler 0x6f927c37/类型门 param_1==[CUnit+0x30] 直退/装载失败退/旧型 0x10·0x40 施加/玩家名门释放臂/AUAbilReplaceInfo 块 'AInv' 快表重查+attack-type getter FUN_6f668e40 switch 六臂 {1→6f63e490,2→6f63ea40,3→6f63ed80,4→6f63e8a0,0xb→6f63e700,默认→6f63e7d0}/选区两轮/屏计数门 FUN_6f76e3d0()≥6000 跳 hero 视觉/param_8 双臂快表安装 vs 数组构建 Ordinal_403 tag s___AUAbilReplaceInfo___6fb9b81c/0x2f8·0x2fc 尾门 UCOMISS 相等臂 FUN_6f64c6a0 不等臂 FUN_6f64c780+6f677d50/struct 拷贝三新域 {+0x92←分类位和,+0xbe/+0xbf←两 float,+0x24c=FUN_6f67c110}/玩家峰值域 [P+0x34]≠0→FUN_6f274330(1) 步⑧复核）。
- **⑤morph_chain_va 两大体常量**：MORPH_LARGE_BODY_6F624090（'AInv' 快查 ×8 直线展开零循环+653220(0x1022)×1+652c40+6f0434f0 取消旗 join）/MORPH_LARGE_BODY_6F62E960（×6+653220(0x1022)×1+652c40+**6f044150 五槽缺省复合门尾调 join**+独有 {6f62cac0,6f669be0,6f5de9c0}）/MORPH_THIRD_SUPPLY_VARIANT(6f652c40)＋共享骨架七体 {6f61ba80,6f61bd40,6f4b8810,6f4b8c50,6f4b8990,6f4b8cf0}＋FUN_6f58a070 代表站旗 0x1040 形档注（`[ability+0x20]|=0x200→[unit+0x5c]&=0xfbffffff→[ability+0x20]&0x100 门→FUN_6f653220([unit+0xa8],0x1040,1,…)`）。
- **⑥R266 沿留新面登记不取证（归下一取证窗）**：五槽直调 181 宿主类/域注记（band+callers 层逐宿主）/FUN_6f691d60（4354B 37 站）与 FUN_6f6944f0（2234B 19 站）两绑定表列名全表转录（绑定对机械提取同 FUN_6f693130 配方）/FUN_6f652c40 体级/FUN_6f044150 的 6f62e960 语境精名/CUnit 主表 0x6fa4a704 全槽普查（slot114/120 之外）/CBuffItemIllusion-CUnit 继承面（+0x364 共享实现）/FUN_6f118e20 local_8 asm 复核/FUN_6f11a720 中段逐句/布点簇项旗业务名/0xa9-0xaa 运行期文案面（他机）/blighted 消费面（E-0259/E-0278 域）/D2 活实例运行期面——本窗零取证零触碰。
- **e0250 增补十三面消费裁定**：布点簇三体（FUN_6f116d00 增补十一/FUN_6f118e20/FUN_6f117a40）产品承载面＝motion 域（motion_cluster.rs 系）非本窗允许文件域＝登记不消费接转归属域窗（增补十三域界注记「motion 域承载面消费归其域窗按需下钻」原样沿守，三体转录在档即消费-ready）；0x6f05 带三分量链 FUN_6f0527e0/6f0529d0/6f0528b0＝objdb 哈希查表包装族同号段的分量取值路径（非查表语义）同址族记法沿守。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**：隔离树配方两轮（首轮基 4076afb9；班中 CAM-CONSOLE e9df2f93 落库后按现 HEAD 重建 iso2 复跑＝触及件与其零交集）＝cargo check -p war3 --lib EXIT=0 零警告（1m12s）＋触及同域五套件 28 测 0 红（objdb_e0229 4/4＋objdb_record_replace_e0229 5/5＋object_merge_e0229 7/7＋battle_unit_attrs_e0318 7/7＋game_session_objdata_e0229 5/5；测试 exe 拷 %LOCALAPPDATA%\Temp\wsim-w15-20261212\ 实跑；两轮 exe 内容哈希目录一致＝编译确定性）＋rustfmt 触及三件 --edition 2021 --check 幂等 CLEAN＋行尾守恒（objdb.rs/predicates.rs 纯 LF bareCR=0 保持/mod.rs 盘面 CRLF＝autocrlf 检出形 blob LF 保持/e0340.md 纯 LF 342→354·e0250.md 纯 LF 1545→1552 追加零删除/台账纯 CRLF 4363→追加/tr-battle 纯 CRLF 整行插入）。
- **账目**＝crates/war3/src/{objdb.rs,world_runtime/unit_attrs/{mod.rs,predicates.rs}}＋docs/evidence/{e0340.md 消费注记六,e0250.md 消费注记十五}＋docs/tracks/tr-battle.md（前沿行 R269 整行插入）＋.zcode/plans/battle-parity-ledger.md（R269 节追加）＋.zcode/plans/wsim-w15-20261212.md（任务记录新件 LF）＝补丁脚本与隔离树留 .local/wsim-w15-*/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝沿留移交（R270 起）＝⑥清单十二项原样（静态取证归下一取证窗；0xa9/0xaa 运行期文案面与 D2 活实例运行期面归他机；布点簇三体 motion 域承载面归其域窗）＝他窗在途件（P3-GLUE-W e0270/e0271/tr-glue）零触碰零卷入。
## R270（2026-12-12 WSIM-EV17 对局线沿留续取证窗〔班中取号错开注记：任务书快照 R266＝台账现读 R268（CAM-CONSOLE）；WSIM-W15 消费窗在途在档 R269（工作树 M 件 objdb/unit_attrs 系＋e0340/e0250 消费注记节未落库）＝按在途占号先例本窗取 R270〕：清 61dcd7ed R266 沿留移交选批＋tr-battle 前沿行重写欠账收口；REA 十一 job ev17-a/b/c/d/e1/e2/f/g/h/i/j（raw 11 件零 isError）＋零桥复演（ev16-b/e0340z/wsimev14-b）；探针 probe_wsim_ev17_static.py 78/78 双跑同哈希 sha256=21df4e88…f9a10；零 crates 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台）

- **开工核**：基线 e9df2f93（CAM-CONSOLE）；动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`/Game.dll `e04d1716…0c3a`/Storm.dll `f8f519cf…`；哨兵 clean；台账末节实读 R268＝任务书快照 R266 已被 R267/R268 前窗消费，WSIM-W15 在途占 R269＝顺延取 **R270**。查库先行＝R266 沿留移交六面现文核读未被消费（W15 消费注记六⑥「登记不取证归下一取证窗」与本窗任务书一致）＝按批执行零重复取证；并行同域纪律＝e0340/e0250/tr-battle/台账/TRACKS 五档 blob 以 HEAD 重造＋本窗增量（PATH=BLOBFILE），W15 未落库注记零卷入。
- **闭账面（e0340.md 增补八）**＝①直调 181 宿主域归属（48 带 census 钉值＋15 族域归类＋callers 层大宿主入引用站数与跨域服务旗）②两绑定表全表（FUN_6f691d60=CDestructableDatabase 37 列组 0x2／FUN_6f6944f0=CUpgradeDatabase 15+effect1..4 列组 0x6；COL/TD/vtable 基/唯一引用/毗邻串全链；53 名串解码在档）③FUN_6f652c40 体级（56B 三步 setter；callers 37）④CUnit 主表普查（118 槽/472B extent 机械钉；邻表 InstanceGenerator<CDetectedData>；CHD 8 基梯全名；118 槽全 resolve；钉值维持；+0x364 槽不存在负证）⑦两笔定谳（BII-CUnit 非派生兄弟·共享尾 4 基·14 原语槽共享面勘正；FUN_6f044150=解析-空门-取值缺省访问器精名·在库 join）。⑤布点簇面单源=e0250 增补十四（local_8 缺口闭＝[−0x8] 未置位道索引槽勘正＋返回置位道优先 asm 级；FUN_6f11a720=并行三数组距离键升序选择排序体全形；项旗业务名静态不可取维持）。
- **任务⑥ tr-battle 前沿行重写欠账收口**＝docs/TRACKS.md TR-BATTLE 总览行前沿 cell 重写（「现读仍 R258」→「现读 R270＝WSIM-EV17」，单 cell 替换保 CRLF）＋tr-battle.md 前沿行 R270 整行插入＝欠账闭（f7abb09f 移交对象本窗兑现）。
- **班中实录**＝探针九笔自身钉值修正（get_cm/asm_lines/rb 传 cm 映射三处结构性修正＋S1d「站数→入引用站数」语义勘正＋S3e NUL 数＋S3f resolve 名路径＋S5a 两地址与 COMISS 实参＋S5d 换位站精确形＝全自检面非事实面）；REA raw 11 件全零 isError；TD/BCD 追链三轮（ev17-g/h/i/j）全零返工。
- **验证（定向；全量未跑〔多窗口令 2026-12-05；纯取证零 crates 故 cargo 不适用〕）**＝probe_wsim_ev17_static.py 78/78 PASS＋摘要 evidence/summaries/ev17-20261212.txt --write/--check 双跑同哈希 sha256=`21df4e88853a1c4bccafe0b5af5f581c94c99d5cd6d4a8d24c63c384021f9a10`＋行尾守恒（e0340/e0250 纯 LF 追加零删除·tr-battle/台账 blob LF 整行插入·TRACKS blob 纯 CRLF 单 cell 替换·探针/摘要/任务记录纯 LF 新件）。
- **账目**＝docs/evidence/e0340.md 增补八＋docs/evidence/e0250.md 增补十四＋evidence/{jobs/ev17-*.json 11 件, raw/out-2026121212275x..12331x-ev17-*.json 11 件, parsers/probe_wsim_ev17_static.py, summaries/ev17-20261212.txt}＋docs/tracks/tr-battle.md 前沿行 R270 插入＋docs/TRACKS.md TR-BATTLE 总览行前沿 cell 重写＋本节＋.zcode/plans/wsim-ev17-20261212.md（任务记录新件 LF）＝补丁脚本与工作件留 .local/wsim-ev17/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗（e0340 增补列拟议 token「增补八 R270」在档）＝他窗在途件（WSIM-W15 objdb/unit_attrs M 件＋e0340/e0250 消费注记节）零触碰零卷入。
- **沿留移交（R271 起）**＝五槽直调 181 宿主逐宿主体级注记（band+callers 层已闭，逐函数体级沿留）／CUnit 118 槽逐槽业务名（resolve 名面在档，槽语义批注归消费窗按需）／FUN_6f676600（652c40 刷新臂）与 FUN_6f17bdf0（getter 柄构造体）体级／InstanceGenerator<CDetectedData>/<CUpgradeEffect> 两邻表全槽普查／0xa9/0xaa 运行期文案面（他机）／blighted 消费面（E-0259/E-0278 域）／D2 活实例运行期面／布点簇项旗业务名（静态到顶维持）／R260 相机域沿留原样（R263 CAM-EV3 移交清单为准）／TRACKS.md 台账末节索引 3 行（归收班窗）。

- **订正注记（R270 收班后即时笔）**＝tr-battle.md 前沿行序错一行订正：本窗 R270 行原锚「R268 行前」插行，而 WSIM-W15 ab359d98 已先落库 R269 行于 R268 之前＝序成 R269→R270→R268（前沿序错）；本笔移位 R270 行至 R269 行之前＝前沿序恢复新→旧 {R270,R269,R268,…}；docs/TRACKS.md TR-BATTLE 总览行 cell「前沿行现读 R270」经此订正后为真；e0340/e0250/台账序（追加面）本就线性正确零订正；零取证零 crates 零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台。

## R271（2026-12-12 WSIM-W16 对局线纯消费写码窗〔开工台账末节实读 R270＝任务书快照一致零撞号；班中发现台账/tr-battle 盘面为 EV17 BLOBFILE 提交陈旧基（缺 R270 节/前沿行＝纯删除差 12+1 行）＝git checkout HEAD 回写恢复后再追加，blob 真身零改动〕：消费 3127bd16（WSIM-EV17 R270）增补八/增补十四定谳面落 objdb/unit_attrs/motion 域承载注记；纯消费零 REA job、零新 E-ID、零行为改动、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台）

- **开工对账**：动前 sha256sum 实跑一致 War3.exe `487622df…5e0f2`/Game.dll `e04d1716…0c3a`；哨兵 clean（开工 HEAD cf88db85）；台账末节实读 R270＝消费对象增补八未被消费零转窗；增补八（e0340）/增补十四（e0250）现文核读＝查库先行零重复取证；班中盘面陈旧基伪影修复（checkout 回写，blob 零改动）。
- **①直调 181 宿主域归属落 unit_attrs 登记面**＝mod.rs 头注增补八消费节⑧（48 带 census 钉值全表＋15 族域归类＋内聚宿主 vs 跨域服务宿主两族分立＋大宿主入引用站数九钉）＋predicates.rs CUNIT_VTABLE_BASE_6FA4A704 档注对齐行＝增补七⑥「181 直调宿主类/域注记＝沿留」收账；逐宿主名面＝R270 沿留移交原样不展开（band+callers 层已闭）。
- **②两绑定表列名全表转录落 objdb.rs**＝头注增补八消费节：FUN_6f691d60=CDestructableDatabase::绑定建造体（COL 0x6fac7424/TD/vtable 基 0x6fa4e5c8/唯一引用 0x6fa4e5d0/毗邻串互证）37 直线站组 0x2 全表 37 列 {+0x10 DestructableID..+0x130 Name} 逐列落注＋FUN_6f6944f0=CUpgradeDatabase::绑定建造体（COL 0x6fac7474/vtable 基 0x6fa4e600/毗邻 "Units\UpgradeData"）15 直线站组 0x6 {upgradeid..global}＋尾环 effect1..4＋第三邻表 InstanceGenerator<CUpgradeEffect>＋绑定原语对（getter 柄 0x6f17bdf0/解析 FUN_6f6cbb20，8B 步进）落注＝增补七①「7 宿主面」两建造体身份收账；53 名串解码单源=ev17-f raw 零重复转录。
- **③FUN_6f652c40 体级落 morph_chain_va**＝MORPH_THIRD_SUPPLY_VARIANT 档注「体级逐句＝沿留移交」改体级定谳（56B 三步 setter/载体 vt+0(value,1) 内容重建/FUN_6f676600 刷新臂/xrefs 39·callers 37 ability-morph 带 18 带）＝「第三供给变体」定谳收窄＝单字段载体置值+刷新体。
- **④CUnit 主表 118 槽普查落 unit_attrs**＝mod.rs 消费节⑨＋predicates 档注（COL 0x6fac2c58/extent 472B 机械钉/邻表 InstanceGenerator<CDetectedData>/CHD numBases=8 继承梯全名/118 槽全 resolve 零未决/+0x364 槽不存在负证）；逐槽业务名＝沿留原样。
- **⑤两笔定谳落 unit_attrs**＝mod.rs 消费节⑩⑪（BII 非 CUnit 派生勘正＝12 基梯兄弟/尾 4 基 BCD 地址恒等/+0x364=BII 独有槽·100 独有尾槽/共享面=14 原语槽；FUN_6f044150=记录解析 0x20 空门 +0x54 缺省取值体＝解析-空门-取值缺省访问器·增补四⑦「业务名维持未证」收窄）＋MORPH_LARGE_BODY_6F62E960 档注精名改写。
- **⑥布点簇面单源落 motion 域承载**＝motion_cluster.rs 边界注（增补十四两笔：FUN_6f118e20 local_8=[−0x8] 未置位道最优索引槽勘正＋FUN_6f11a720 并行三数组距离键升序选择排序体全形·索引 0=最小距离对合 117a40 逆序消费环＋项旗业务名静态不可取维持）＝W15「布点簇三体 motion 域承载面接转归属域窗」裁定兑现；e0250 消费注记十六登记。
- **⑦R270 沿留新面登记不取证**（原样沿守）＝五槽直调 181 宿主逐宿主体级注记/CUnit 118 槽逐槽业务名/FUN_6f676600·FUN_6f17bdf0 体级/InstanceGenerator<CDetectedData>·<CUpgradeEffect> 两邻表全槽普查/布点簇项旗业务名（静态到顶）/0xa9-0xaa 运行期文案面（他机）/blighted 消费面（E-0259/E-0278 域）/D2 活实例运行期面。
- **验证（定向；全量未跑〔多窗口令 2026-12-05〕）**＝隔离树（基 cf88db85 archive＋叠加触及四件＋testdata junction）cargo check -p war3 --lib EXIT=0 零警告（1m35s）＋触及同域七套件 50 测 0 红（objdb_e0229 4/4＋objdb_record_replace_e0229 5/5＋object_merge_e0229 7/7＋battle_unit_attrs_e0318 7/7＋game_session_objdata_e0229 5/5＋motion_pathclose_e0250 19/19＋motion_chain_e0250 3/3；exe 拷 /tmp/wsim-w16-20261212/ 实跑）＝班中首跑两型环境红自愈：语料缺席四套红（生效链四档全缺/缺基准语料＝iso 无 testdata）junction 后复跑全绿＋freetype-sys 构建红（--features render,fontraster 触发构建脚本 target 路径拦截＝在档硬约束；七套件零 render 引用核过）去特性重建即过＝两型均环境配方非代码红＋rustfmt 触及四件 --edition 2021 --check 幂等 CLEAN＋行尾守恒（objdb.rs/predicates.rs/motion_cluster.rs 纯 LF CR=0 保持/mod.rs 盘面 uniform CRLF 1243/1243＝autocrlf 检出形 blob LF 保持/e0340 纯 LF 373→385 追加零删除/e0250 纯 LF 1561→1566 追加零删除/台账 i/lf w/crlf 追加/tr-battle i/lf w/crlf 整行插入）。
- **账目**＝crates/war3/src/objdb.rs＋world_runtime/unit_attrs/{mod.rs,predicates.rs}＋world_runtime/motion_cluster.rs＋docs/evidence/{e0340.md 消费注记七,e0250.md 消费注记十六}＋docs/tracks/tr-battle.md 前沿行 R271＋本节＋.zcode/plans/wsim-w16-20261212.md（任务记录新件 LF）＝补丁脚本与隔离树留 .local/wsim-w16/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗＝他窗在途件（script_runtime compiler 系四 M 件/cam-finish-brief 未跟踪件）零触碰零卷入。
- **沿留移交（R272 起）**＝R270 沿留清单原样顺延（五槽直调 181 宿主逐宿主体级注记/CUnit 118 槽逐槽业务名/FUN_6f676600 与 FUN_6f17bdf0 体级/两邻表全槽普查/布点簇项旗业务名〔静态到顶〕/0xa9-0xaa 他机/blighted 消费面/D2 活实例运行期面）＋R260 相机域沿留原样（R263 CAM-EV3 移交清单为准）＋TRACKS.md 台账末节索引 3 行（归收班窗）。

## R272（2026-12-12 WSIM-EV18 对局线沿留续取证窗（开工台账末节实读 R271＝任务书快照一致零撞号）：R271 沿留移交选批清账——①FUN_6f676600=thunk_FUN_6f359920 定谳＋真身体级＋②FUN_6f17bdf0 getter 柄构造体全形＋③两邻表全槽普查（68 槽零未决＋本体表 TD join）＋④181 宿主选批四零覆盖体级＋⑤CUnit 118 槽 resolve 名面转录（在库 join 零重证）＋⑥引用即闭面登记；REA 七 job ev18-a/a2/a3/b1/b2/b3/c（raw 7 件）＋在库 join ev17-c/e1；探针 47/47 双跑同哈希 4920dca2…000bf4；零 crates 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台）：

- **开工与号位**：任务书快照 R272；开工实读台账末节 R271（WSIM-W16 已落库 ce3c519d）＝一致零转窗；War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a 动前 sha256sum 实跑一致；哨兵 clean（开工 HEAD ce3c519d）；桥热 pid 36660 队列 0（ev25 系四 raw 先落库零插队零清队）；查库先行＝R271 沿留九项现文核读＋FUN_6f676600/FUN_6f17bdf0 在 docs/evidence 全文零命中（空洞才取证）＝按批执行零重复取证；并行窗在途（CAM 窗/compiler 系/render W14 系/menu EV25 系/audio EV11 系/INDEX-W12 补登）零触碰零卷入。
- **①刷新臂闭账（e0340 增补九①）**：FUN_6f676600 四件 invalid_request＝thunk 分类拒绝；resolve＝thunk_target=0x6f359920 体 5B；字节 `E9 1B 33 CE FF` rel32 复算 0x6f359920 位级吻合；thunk 引用层 xrefs 70 站（新钉，与增补八③ 652c40 xrefs 39/callers 37 两层级分立）；真身 FUN_6f359920（0x6f35 屏带）26B/3 块两步薄刷新壳＝取目标 FUN_6f34f3a0（实参全零）→空门→施加 FUN_6f355060（this 作栈参）；真身直调恰一站 0x6f512c00；增补八③「刷新臂体级未开＝沿留」本窗收账。
- **②getter 柄构造体全形（e0340 增补九②）**：FUN_6f17bdf0 137B/6 块 SEH+cookie 五步＝查缓存 FUN_6f17d6b0（容器 [this+0x10]，键=EDX 名串）→未命中 intern FUN_6f04d150("HDBFIELD"@0x6f96452c，E-0017 系在档原语)→初始化 FUN_6f17ab70(节点,this,-1)→挂接 FUN_6f04f1c0(节点,"HDBFIELD")；callers 21 站含两绑定表宿主 6f691d60/6944f0＝增补八②绑定原语对互证。
- **③两邻表全槽普查（e0340 增补九③）**：IG<CDetectedData> COL 0x6fac2f2c 三槽 {6f662f20,6f65b5f0,6f655f90}/CDetectedData 本体 COL 0x6fac2ed4（TD '.?AVCDetectedData@@'@0x6fbadc30/pCHD 0x6fac2ee8）30 槽 [0x6fa4a8f0,0x6fa4a968)/IG<CUpgradeEffect> COL 0x6fac751c（TD 0x6fbb0bd8 新钉）三槽 {6f68d240,6f68bfc0,6f68b180}/CUpgradeEffect 本体 COL 0x6fac74c4（TD '.?AVCUpgradeEffect@@'@0x6fbb03a0）32 槽 [0x6fa4e634,0x6fa4e6b4)＝68 槽去重 48 地址全 resolve 零未决；IG/T 本体表对邻接布局定谳（COL 指针作头基-4 交替）；同区五表 TD join 面（CSharedVisionData 系/CUnitRefList 系/TSHashTable/TAllocatorHashTable）登记不展开。
- **④181 宿主选批（e0340 增补九④）**：四零覆盖宿主体级全闭＝FUN_6f60d860（0x6f60 带 694B/39 块经济采集链：6f61e5a0 门→CGameState[0x6fbe4238]+0x28 word 对比→0x49 键直发臂 6f3589e0/四参 6f61be20(1,0,1,1)→6f46f440）＋FUN_6f6c0b50（0x6f6c 带 362B/1 块 MOVDQU 记录快照拷贝原语）＋FUN_6f6d82c0（0x6f6d 带 1603B/60 块 0x25c 步长批量处理大宿主）＋FUN_6f6df3d0（0x6f6d 带 141B/12 块 0x25c 步长双串域释放体：+0x250/+0xb0 经 6f1205ce，串锚 0x6fbb2d08/6fbb2ce4 新钉）；余量 177 宿主沿留。
- **⑤CUnit 118 槽 resolve 名面转录（e0340 增补九⑤）**：ev17-e1 122 calls＝118 唯一地址零 notfound（4 重复查询）；×ev17-c dump 118 槽 join＝118/118 全 resolve 名面单源落档（摘要 §S6）；+0x114/+0x120 钉值维持；与 CDetectedData 本体同实现交集 ≥14 槽＝0x6f02-05 原语带共享族三表复证；业务名批注仍归消费窗按需。
- **⑥引用即闭面（零重证零触碰）**：布点簇项旗业务名静态到顶维持（e0250 消费注记十六现文引用，归 motion 域窗；e0250 增补十五登记）／0xa9-0xaa 他机／blighted E-0259/E-0278 域窗／D2 他机／R260 相机域沿留原样（R263 CAM-EV3 移交清单，CAM 窗在途接转）。
- **验证（定向；全量未跑〔多窗口令 2026-12-05；纯取证零 crates 故 cargo 不适用〕）**＝probe_wsim_ev18_static.py 47/47 PASS（班中九笔自身钉值/读法修正＝ANY_LEN 漏项/TD 名读源/S1d 语义钉/asm 大写形/S4j 分 dump 锚/S6a 118 唯一键＝全自检面非事实面）＋摘要 evidence/summaries/ev18-20261212.txt --write/--check 双跑同哈希 sha256=4920dca24d2500dbfef4d32611b9df033365c4dbe2b3d4dcbbe6177da1000bf4＋行尾守恒（e0340 纯 LF 117652→130409 追加零删除/e0250 纯 LF 329202→330982 追加零删除/台账 uniform CRLF 4409→4425 追加/tr-battle uniform CRLF 整行插入/探针+摘要+任务记录纯 LF 新件）。
- **账目**＝docs/evidence/{e0340.md 增补九,e0250.md 增补十五}＋evidence/{jobs/ev18-*.json 7 件,raw/out-20261212131*3*-ev18-*.json 7 件,parsers/probe_wsim_ev18_static.py,summaries/ev18-20261212.txt}＋docs/tracks/tr-battle.md 前沿行 R272＋本节＋.zcode/plans/wsim-ev18-20261212.md（任务记录新件 LF）＝补丁脚本与工作件留 .local/wsim-ev18/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗（INDEX-W12 窗在补登，本窗零触碰）＝他窗在途件零触碰零卷入。
- **沿留移交（R273 起）**＝五槽直调 181 宿主逐宿主体级注记余量（177 宿主，四零覆盖已闭，选批按带铺）／CUnit 118 槽逐槽业务名（resolve 名面已落档，槽语义批注归消费窗按需）／FUN_6f34f3a0·FUN_6f355060·FUN_6f17d6b0·FUN_6f17ab70 体级按需／同区五表本体表槽普查（消费窗按需）／布点簇项旗业务名（静态到顶维持，归 motion 域窗）／0xa9-0xaa 运行期文案面（他机）／blighted 消费面（E-0259/E-0278 域）／D2 活实例运行期面（他机）／R260 相机域沿留原样（R263 CAM-EV3 移交清单为准）／TRACKS.md 台账末节索引 3 行（归收班窗）。
## R273（2026-12-12 WSIM-W17 对局线纯消费写码窗〔开工台账末节实读 R272＝任务书快照一致零撞号〕：消费 7c81745d（WSIM-EV18 R272）增补九/增补十五定谳面落 objdb/unit_attrs/morph 域承载注记；纯消费零 REA job、零新 E-ID、零行为改动、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台）：

- **开工与号位**：任务书快照 R273；开工实读台账末节 R272（WSIM-EV18 已落库 7c81745d）＝一致零转窗；War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a 动前 certutil 实跑一致；哨兵 clean（开工 HEAD 7c81745d）；查库先行＝增补九/增补十五现文核读后落注零重复取证；并行窗在途（CAM 窗 terrain/windowed/world_build＋cam-finish-brief、compiler 系四 M 件、splatkeys.rs 他窗在途）零触碰零卷入。
- **落注分域**＝①652c40 刷新臂体级收账落 morph_chain_va（REFRESH_ARM_THUNK_6F676600/REFRESH_ARM_BODY_6F359920 两钉值档注新增＋MORPH_THIRD_SUPPLY_VARIANT 末站括注更新＝FUN_6f676600=thunk_FUN_6f359920 5B E9 rel32 复算吻合＋真身 FUN_6f359920 26B 两步薄刷新壳取目标-空门-施加＋直调恰一站 0x6f512c00 vs thunk 70 站两通道分立＝增补八③「刷新臂体级沿留」收账）＋②getter 柄构造体全形落 objdb.rs 头注增补九消费节③（137B/6 块五步＝查缓存 6f17d6b0→intern 6f04d150("HDBFIELD")→初始化 6f17ab70→挂接 6f04f1c0；callers 21 站含两绑定表宿主＝增补八②机制互证；W15/W16「getter 柄→[基+off]」机制面闭）＋③两邻表全槽普查落 unit_attrs/mod.rs 头注⑫（IG<CDetectedData>3＋本体 30/IG<CUpgradeEffect>3＋本体 32＝68 槽去重 48 地址全 resolve 零未决＋本体表 TD join 定谳＋IG/T 对邻接布局 COL 指针作头基-4 交替＋同区五表 TD join 面登记不展开＝本体表槽普查归消费窗按需）＋④四零覆盖宿主域归属落 mod.rs 头注⑬（6f60d860 694B 经济采集链 CGameState+0x28 对比 A1-EV 互证/6f6c0b50 362B MOVDQU 快照拷贝/6f6d82c0 1603B 0x25c 批量大宿主/6f6df3d0 141B 双串域释放＋串锚 0x6fbb2d08/6fbb2ce4 随落；0x6f60-6d 带＝morph-economy-objdb 族域＝增补八⑧归类同域）＋⑤118 槽 resolve 名面落 predicates.rs 档注增补九段＋mod.rs 头注⑭（118/118 全 resolve 名面单源摘要 §S6 对齐＋钉值 +0x114/+0x120 维持＋首槽 +0x0=FUN_6f0218c0 0x6f02-05 共享族三表复证＋逐槽业务名批注仍按需）＋⑥e0250 增补十五引用即闭面对账确认（R271 消费注记十六已在 motion_cluster.rs 边界注兑现＝本窗零新落注零触碰 motion 域件）。
- **验证**＝隔离树（7c81745d archive＋叠加触及三件＋testdata junction）cargo check -p war3 --lib EXIT=0 零警告＋触及同域七套件 50 测 0 红（objdb_e0229 4/4＋objdb_record_replace_e0229 5/5＋object_merge_e0229 7/7＋battle_unit_attrs_e0318 7/7＋game_session_objdata_e0229 5/5＋motion_pathclose_e0250 19/19＋motion_chain_e0250 3/3；exe 拷 .local/wsim-w17/exes/ 实跑 cwd=iso 根；班中首跑八红＝TEMP 根写盘环境红〔在档护栏，rust 进程 TEMP 根直写 code 5〕TMP 指深子目录复跑全绿＝自愈定性非回归；motion_chain_e0250 测试件 drop(st) 一条构建警告＝HEAD 在档非本窗引入）＋cargo test -p war3 --lib 1128/1128＋rustfmt 触及三件 --edition 2021 --check 幂等 CLEAN＋行尾守恒（objdb.rs 纯 LF 754→772/predicates.rs 纯 LF 440→450/mod.rs uniform CRLF 1243→1296 检出形 blob LF/e0340 纯 LF 追加零删除/e0250 纯 LF 追加零删除/台账 uniform CRLF 追加/tr-battle uniform CRLF 整行插入）＝全量未跑（多窗口令 2026-12-05）。
- **账目**＝crates/war3/src/objdb.rs＋crates/war3/src/world_runtime/unit_attrs/{mod.rs,predicates.rs}＋docs/evidence/{e0340.md 消费注记八,e0250.md 消费注记十七}＋docs/tracks/tr-battle.md 前沿行 R273＋本节＋.zcode/plans/wsim-w17-20261212.md（任务记录新件 LF）＝补丁脚本与隔离树留 .local/wsim-w17/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗＝他窗在途件零触碰零卷入。
- **沿留移交（R274 起）**＝R272 沿留清单原样顺延（五槽直调 181 宿主逐宿主体级注记余量 177 宿主〔选批按带铺〕／CUnit 118 槽逐槽业务名批注〔resolve 名面已落档，消费窗按需〕／FUN_6f34f3a0·FUN_6f355060·FUN_6f17d6b0·FUN_6f17ab70 体级按需／同区五表本体表槽普查〔消费窗按需〕／布点簇项旗业务名〔静态到顶，归 motion 域窗〕／0xa9-0xaa 运行期文案面〔他机〕／blighted 消费面〔E-0259/E-0278 域〕／D2 活实例运行期面〔他机〕／R260 相机域沿留原样〔R263 CAM-EV3 移交清单为准，CAM 窗在途〕）＋TRACKS.md 台账末节索引 3 行（归收班窗）。

## R276（2026-12-12 WORLD-STAY-W 世界呈现面取证定位刀〔号位订正 R269→R276＝初取 R269 被 WSIM-W15 ab359d98 同号先落库先占＝按「先落库保号、后到让号」让号；开工实读前沿 R268＝CAM-CONSOLE e9df2f93 本班顺延〕：用户面「进入对局看不到地图」根因定位——零 REA job、零行为改动入库〔SCENE-TERRAIN-ORIGIN 诊断行〕、零 War3.exe 启动/attach、零运行期探针、零视觉判读〔数值统计〕）

- **退链误读勘正**：`chain_phase=Exited`＝`finish_run` 预算尾主动 ExitToMenu 正常路径——世界相位驻留 150s（presented 5467 帧）无问题；GATE-CLOSED=no-open-gate＝显式注入纪律非故障；连带勘正 R255/R256「世界首帧非黑满屏」读数实为**装载屏帧**（465175 逐位一致；地形帧从未在驱动呈现）。
- **决定性二分四探针**（离屏读回计数，非黑/4194304）：face 数据（Rgba）＝满格 ✓／Bgra 同 face 手工 pass＝满格 ✓／live ground GPU 手工 pass＝满格 ✓／**ground+overlay 叠画＝256 px——overlay 叠画把整图盖黑＝根因定谳**。相机对域正确（SCENE-TERRAIN-ORIGIN 新诊断行：tail10 f32=(-8192,-8192)＝地形世界矩形居中，target=(0,0,0)＝图中央 ✓）。
- **诊断行落码（入库）**：world_build.rs SCENE-TERRAIN-ORIGIN 行（tail10 bits/f32/世界矩形；tail10 语义=w3e.rs 注册 UNPROVEN 数值化在案）——headless/map 双驱动实跑一致。临时探针（write_view_proj 二分/TERRAIN-ONLY 首帧/RF-OFFSCREEN/BGRA/LIVE）全部回滚，windowed.rs/terrain.rs 回 HEAD 形；脚本留 .local/cam-ev3/ 不入仓。
- **根因清单（overlay 黑覆四候选，下一 face 逐项）**：①canvas 装配数据面（payload→层画布填充）②桶纹理数组上电 ③blend 语义（opaque vs alpha-key/混合）④wpm 子网格→覆盖字节域映射（E-0298 收口面复核；E-0333 (e) 沿留清单权威）。修复后地形可见→再接相机全貌验证面（本窗已证 target 对域正确）。
- **验证（定向；全量未跑〔多窗口令〕）**：cargo build/check -p war3 --bin game_client --features "render win32" EXIT=0（ORIGIN 行零行为）＋离屏/在线驱动六跑读数在案（.local/cam-console-20261212/drive*/）＋rustfmt 不涉及（单 print 行）＋行尾守恒（world_build.rs i/lf w/lf 保持）＝预存破编译登记照旧（jass_vm_exec_e0211 12dc7972 欠账）＝班中他窗在途件零触碰零卷入。
- **账目**＝crates/war3/src/bin/game_client/world_build.rs（SCENE-TERRAIN-ORIGIN 诊断行 17/0）＋docs/tracks/tr-battle.md（前沿行 R269 插入〔号位订正笔改号 R276〕，HEAD blob 构造）＋本节（HEAD blob 追加）＋任务记录 .zcode/plans/world-stay-w-20261212.md（新件 LF）＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰＝他窗在途件零触碰零卷入。
## R274（2026-12-12 WSIM-EV19 对局线沿留续取证窗〔开工台账末节实读 R273＝任务书快照一致零撞号〕：R273 沿留移交选批清账——①FUN_6f34f3a0=CGameUI 单例访问器＋FUN_6f355060 施加体体级（刷新臂链收尾）＋②FUN_6f17d6b0 哈希桶缓存查＋FUN_6f17ab70 HDATABASE 节点初始化体级（getter 柄链收尾）＋③同区五表本体表槽普查（45 槽全 resolve＋CSVD 30 槽勘正＋表间串池边界定谳）＋④181 直调宿主续批 0x6f2c/0x6f2d 两邻带 11 宿主体级（BNET/NETERROR 键面）＋⑤R260 相机域接转核对（登记不取证）；REA 五 job ev19-a/b/c/d/e raw 5 件 112 调用零 isError＋零桥 PE 直读双通道；探针 probe_wsim_ev19_static.py «NN»/«NN» 双跑同哈希 «SHA»；零 crates 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台）：

- **开工与号位**：任务书快照 R274；开工实读台账末节 R273（WSIM-W17 5c3da052 已落库）＝一致零转窗；War3.exe 487622df…5e0f2/Game.dll e04d1716…0c3a 动前 certutil 实跑一致；哨兵 clean（开工 HEAD 5c3da052）；桥热 pid 36660 队列 0（ev26 系 raw 已落库零插队零清队）；查库先行＝四函数（6f34f3a0/6f355060/6f17d6b0/6f17ab70）docs/evidence 全文仅「体级未开＝沿留按需」引用＝空洞确认；同区五表仅 TD 名 join 钉值（EV18 S4j）＝普查空洞确认；181 宿主清单在库 raw 本地派生（e0340z×ev16-b 复演 524 站/221 宿主/直调 181 零 job）；并行窗在途（CAM 窗 world_build＋compiler 系四 M 件/audio 系/menu EV26 系 raw）零触碰零卷入。
- **①刷新臂链收账（e0340 增补十①）**：FUN_6f34f3a0 134B/6 块＝CGameUI 单例访问器（[0x6fbe6350] 单例槽＝E-0193 事实③ join；无实例且 ECX≠0 走 0x454 分配 0x6f120628（"CGameUI.cpp":0x1aaf PE 钉）→CGameUI ctor 0x6f349fa0 直连＝R258 闭账注再坐实；尾段 EDX≠0 CMOVNZ 销毁清位支）；callers 424 站/27 带 {0x6f35:119,0x6f3a:46,0x6f39:34,0x6f1f:33,…}＝全局访问器；FUN_6f355060 30B/3 块＝施加体（0x6f350c90 空门→0x6f355050 尾调；callers 恰 1＝0x6f359920 独占）＝增补九①两沿留钉收账。
- **②getter 柄链收账（e0340 增补十②）**：FUN_6f17d6b0 139B/11 块＝哈希桶缓存查（[+0x24]==-1 空门／0x6f120694 串哈希／桶表 [this+0x1c] 12B 步进链头／节点 +0x8 哈希 +0x1c 名指针／0x6f12070c 串等 fallback）；FUN_6f17ab70 142B/1 块＝HDATABASE 节点初始化（六域清零／[this]=0x6f9644c0 静态描述符行 {0x6f17b6c0,0x6f17cd70,0x6f0e1cf0}／0x6f04f1c0(arg1,"HDATABASE")→[+0x20]／[+0x24]=arg2 空标记与查体空门对合）；域名池三域钉 0x6f9644cc "HDATABASE"/0x6f96452c "HDBFIELD"/0x6f964538 "HDBENTRY" 12B 间距＝EV18② HDBFIELD 同族三分；callers 9/7 全 0x6f17 构造族内聚＝增补九②沿留收账。
- **③同区五表普查收账（e0340 增补十③）**：IG<SVD> COL 0x6fac302c 3 槽／CSharedVisionData COL 0x6fac2fd4 **30 槽**／IG<CURL> COL 0x6fac30d4 3 槽／TSHashTable COL 0x6fac32c4 4 槽／TAllocatorHashTable COL 0x6fac330c 4 槽＝45 槽全 text；43 唯一地址 resolve 43/43 零未决零 thunk；CSVD 槽数勘正（初读 41＝类名串池 "CUnit\0CDetectedData\0CSharedVisionData\0" dword 误计，REA 124B 读第 31 dword=0x696e5543 串首双通道钉 30）＋表间边界可为类名串池非 COL 站（IG<CURL> 三槽后直邻串池）＝extent 机械钉逐 dword 判 text/串读法精化；CSVD 30 槽含 BII/CUnit 共享 14 原语槽全族＋0x6f02 带延展六枚；TSHT/TALLOCHT 4 槽逐位配对尾槽 0x6f65c230 共用；顺带 IG<CUnit> 3 槽 [0x6fa4a6f4,0x6fa4a700) COL 0x6fac2e2c 枚举＝EV18③「同区五表登记不展开」收账。
- **④181 宿主续批（e0340 增补十④）**：选批＝零覆盖 grep 配方＋按带铺面邻带成批＝0x6f2c 6 宿主 {6f2c8810,6f2c8880,6f2c8e90,6f2c9100,6f2ca410,6f2cf640}＋0x6f2d 5 宿主 {6f2dc8f0,6f2dd750,6f2de020,6f2de550,6f2de5f0} 全部体级（四串槽清空／帐户错误键三键选择 NETERROR_NEWPASSWORDMISM·NEWUSERNAMEPASS·NEWPASSWORDTOOS／状态文案 27 案跳转表／主代串落位／双列清支／十一对槽→0x6f09cca0 刷新通知分派／6f2dc8f0→6f2de020＋6f2dd750→6f2de5f0→6f2dc8f0 尾调链／枚举回灌／串→byte 装载；BNET_STD/NETERROR 键面串锚坐实＝EV17 band「能力/世界 UI」归类 body 级精化）＝余量 166 宿主。
- **⑤R260 相机域接转核对（登记不取证，CAM 窗域零触碰）**＝移交清单四项 {Tick 接线 R264 闭／⑿ RNG 真字节 R267③ 词流闭环闭／旋转角积分源 R267⑤ 三域分立闭／OnWheel 三数 CAM-FINISH-W「wheel 零造」登记待取证维持}＝核对收账。
- **班中实录**＝CSVD 槽数 41→30 与 IG<CURL> extent 255→3 两笔自检红全自身读法面（串池 dword 误计同因）＝零事实面返工；ev19-e raw 首投漏 cp 已补入 evidence/raw；班中四笔他窗落库（095b1f99 AUDIO-W13／6905cca9 INDEX-W15 索引 token／1dfcad64 WORLD-STAY-W battle 台账 R269〔其窗开工实读前沿 R268 陈旧基＝R269 号与 WSIM-W15 已落库 R269 撞号，其窗账不代改〕／30297768 MENU-EV26）＝tr-battle/台账两共享档按落位后 HEAD blob 重造＋本窗增量（WORLD-STAY 增量保全零删除，e0340/e0250 两件 diff 纯追加零删除未动）。
- **验证（定向；全量未跑〔多窗口令 2026-12-05；纯取证零 crates 故 cargo 不适用〕）**＝probe_wsim_ev19_static.py «NN»/«NN» PASS＋摘要 evidence/summaries/ev19-20261212.txt --write/--check 双跑同哈希 sha256=`«SHA»`＋行尾守恒（e0340/e0250 纯 LF 追加零删除／tr-battle uniform CRLF 整行插入 R274 行在 R273 行前＝新→旧序／台账 uniform CRLF 追加／探针+摘要+任务记录纯 LF 新件）。
- **账目**＝docs/evidence/{e0340.md 增补十,e0250.md 增补十六}＋evidence/{jobs/ev19-*.json 5 件,raw/out-2026121213*59*+14*ev19-*.json 5 件,parsers/probe_wsim_ev19_static.py,summaries/ev19-20261212.txt}＋docs/tracks/tr-battle.md 前沿行 R274＋本节＋.zcode/plans/wsim-ev19-20261212.md（任务记录新件 LF）＝补丁脚本与工作件留 .local/wsim-ev19/ 不入仓＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗＝沿留移交（R275 起）＝181 宿主余量 166 宿主〔选批按带铺继续〕＋CUnit 118 槽逐槽业务名批注＋同区五表逐槽业务名批注（resolve 名面均已在档，消费窗按需）＋FUN_6f17 构造族兄弟十一站体级按需＋布点簇项旗业务名〔静态到顶，归 motion 域窗〕＋0xa9-0xaa〔他机〕＋blighted〔E-0259/E-0278 域〕＋D2 活实例〔他机〕＋R260 相机域 OnWheel 三数〔登记待取证，CAM 窗域〕＋TRACKS.md 台账末节索引 3 行〔归收班窗〕＝他窗在途件零触碰零卷入。

## R270（2026-12-12 CAM-CONSOLE-GATE-W overlay 呈现门控刀（开工实读前沿 R269＝WORLD-STAY-W 1dfcad64 本班顺延；零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读）——R269 根因定谳消费＝诊断纯色覆盖层退出对局呈现；地形黑屏集成面深化定位在案）

- **落码**：①`windowed.rs` 呈现门控——全桶 PureColor=诊断验证面计划（`o.plan.is_pure_color_diagnostic()`）时 overlay_gpu 不构建/不附（诊断纯色路径显示不入对局呈现；TileSlot 真纹理档在场时随其接入）；②`plan.rs` `is_pure_color_diagnostic()`（全桶 PureColor 判据）＝③`terrain.rs` `GeosetFaceCpu.view` pub(super)（诊断遗留保留形）。
- **深化读数（门控后）**：活环帧仍 61370（黑地形）＝**overlay 非唯一黑覆，地形 pass 在 frame3d 活环编码中零可见碎片，而同 GPU 手工 pass 满图**——集成面问题精确定位（非 overlay 单因）；DEBUG-VP 机械对拍（view_proj 16 浮点＋靶点/角点/地形 z clip·NDC 手算）＝相机矩阵数学正确嫌疑排除。
- **验证（定向；全量未跑〔多窗口令〕）**：cargo build/check EXIT=0＋rustfmt 幂等＋行尾守恒＋离屏驱动实跑读数在案（.local/cam-console-20261212/drive5/）＝预存破编译登记照旧（jass_vm_exec_e0211 12dc7972 欠账）＝他窗在途件零触碰零卷入。
- **账目**＝crates/war3/src/bin/game_client/windowed.rs（呈现门控 18/0）＋crates/war3/src/render/terrain_overlay/plan.rs（is_pure_color_diagnostic 8/0）＋docs/tracks/tr-battle.md（前沿行 R270 插入，HEAD blob 构造）＋本节（HEAD blob 追加）＋任务记录 .zcode/plans/cam-console-gate-w-20261212.md（新件 LF）＝EVIDENCE.md/TRACKS.md 索引 token 归收班窗＝他窗在途件零触碰零卷入。
- **沿留移交（R271 起）**＝①**地形黑屏集成面＝最高优先**（frame3d pass1 活环编码零可见碎片 vs 同 GPU 手工 pass 满图；GPU 抓帧取证定位零碎片 pass）②overlay 真纹理档（未决②）③String 面发射＋④CAM-EV3 沿留㊀–㊅＋SIMPLEBUTTON 状态面原样。

- **订正注记（R276 号位订正笔，R265 0778694d／cf88db85 WSIM-EV17 先例格式）**＝WORLD-STAY-W 1dfcad64 以 R269 号位落库（本账 WORLD-STAY-W 节＋tr-battle 前沿行）撞 WSIM-W15 ab359d98 先落库 R269＝按「先落库保号、后到让号」本笔将其台账节（节头＋账目行号位）与 tr-battle 前沿行改号 R276（R275 让 WSIM-W18 在途在档＝任务书预判）；tr-battle 前沿序 R270(GATE)→R274→R276→R273＝WORLD-STAY-W 行落库时序本在 R273 后 R274 前＝原位改号零移位（cf88db85 序错移位案不适用）；docs/TRACKS.md TR-BATTLE 前沿 cell 同步核改为真读（补 R274/R270 两笔系 EV19/GATE 落库时让收班窗的欠行）；WSIM-W15 R269 节/前沿行零触碰＝保号方原样；**班中发现新撞号 R270＝CAM-CONSOLE-GATE-W 03d65323（本账尾节 R270＋前沿行）撞 WSIM-EV17 cf88db85 先落库 R270＝按「撞号在其窗账不代改」（WSIM-EV19 R274 先例口径）本笔只登记归其窗/后续订正笔，其节内与前沿行「R269 根因消费」指称随本订正易歧亦归其订正一并核**；号位订正零节内事实面改写；零 REA job 零新 E-ID 零 crates 触碰 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台；台账/tr-battle 盘面现 M＝CAM-GATE-W BLOBFILE 提交陈旧基残留（numstat 0/8、0/1＝HEAD 有盘面缺）＝本笔 blob 自 HEAD 构造不落盘。
