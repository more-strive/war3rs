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
