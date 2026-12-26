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


> 早期区段（R31..R642 轮次节及区段内附节）已归档至 `battle-parity-ledger-archive.md`（2026-12-21 拆分；逐行字节原样搬迁）。
## R643（2026-12-21）BATTLE-VTDOM4-EV 取证窗续做＝battle 台账 R643＝R642 节沿留移交①兑现＝0x6f3251f0 own-body 逐句展开（ebx/edi/esi provenance／0x6f68ea50 返值对象身份／0x6f697ea0 写域 [0x21c] 业务面／同模板双 thunk 站谱）＝e0335 取证增补 VTDOM4-EV（取证窗续做·域词窗世系接替窗续棒〔R640/R641/R642 同世系续做·业务语义面 UNPROVEN 负证如实登记不猜〕·GLM-5.3-Flash·R643 现读零占用核；零桥 capstone＋PE 直读 零新 REA job〔查库先行＝python os.walk 全库字节检索五族＝身份域词承档全命中（E-0229 六 getter→CCustom*Data 全表「FUN_6f68ea50→+0x40→(4)+CAbilityCustomData」直名承＋AbilityDB 惰性 getter 既档＋hudbd 查询链「五 CCustomData 域（ea50/eae0/ec90/ec00/ed20，各配 FUN_6f697ea0 迭代复位）→FUN_6f321030 格式回落」同序承＋R635/R633 census 既钉）；空洞成立＝own-body 逐句叙事全库零在档（R632 仅 extent+census 级）＋provenance 三装载站零在档；join 基准＝R632/R635/R633 PIN 机读提取零手抄＝骨架引用即闭零重证〕零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates；全量未跑〔多窗口令〕）＝**面①＝own-body 全 SEQ 131 条 live==R632 PIN 逐位恒等＋五段叙事**（段A 序言三参寄存器装载/段B 域查前置 0x6f323b90/段C 域查命中臂 0x6f022250+0x6f022160+GS check/段D miss 回环 0x6f021fb0+二查/段E 五 getter 回退链）＝**面②＝provenance 定谳＝ebx=[ebp+0x10]@0x6f325204·esi=[ebp+8]@0x6f325208·edi=[ebp+0xc]@0x6f32520c**（callee-save push+mov 直装形）＝R642 caller 实参谱源站解出＝上游入站 census E8 恰 2 站 {0x6f323f0d∈0x6f323f00·0x6f3264c1∈0x6f326450}＝R632 PIN 既钉＝**面③＝0x6f68ea50＝CAbilityCustomData getter（E-0229 直名承·extent 142B/48 ret+cc(2) sha 1219bf73… 本刀首钉）＋五 getter 回退链同序承**（hudbd 五 CCustomData 域同序＝ea50/eae0/ec90/ec00/ed20 五站机读＋0x6f321030 格式回落站 0x6f325333＋0x6f18b190 尾查站 0x6f32534e）＝**面④＝0x6f697ea0 迭代复位 setter（hudbd 域词承·census E8 恰 10 站全落查询域带·本站 0x6f325292）＋写链 [[CAbilityCustomData+0xc]+0x21c]←[arg]＋+0x21c 业务语义 UNPROVEN 负证（全树 CCustom*Data×0x21c 同行仅本世系机读）＋同模板双 thunk 站谱＝0x6f696500 五站复用全∈R633 census 20 站＋0x6f690ac0 唯一站（R635）＋尾跳靶 0x6f6de490/0x6f6d0740 既档 join**＝**验证＝探针 evidence/parsers/probe_e0335_vtdom4_ev.py 24/24 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑同哈希 sha256 506e8994dcaf514c9df9f57599680753afec841d0f0e508f6be9278e6bdd8943（摘要 evidence/summaries/e0335-vtdom4-ev.txt 6711B 纯 LF·探针 sha256 5cf2c4fa7e67d493c85478b0d645681ad501209646fce7c096a98e0ab61bbc16 26848B·PIN 全机械读数注入零手抄·生成期检查侧红四笔全检查侧修正零机器读数改动）＝docs/EVIDENCE.md 触及加跑 evidence_index_format（读数见任务记录）＝对账＝续棒令受理＝开工 fetch HEAD==origin/main==ebe183a43（本窗 R642 落库笔）＝直连重试一次成＝**班中基点连环前移** {61963e7ba（RENDER-FUNCDOM2-EV render R301）→7f4c393d（AUDIO-BITNAME-EV audio 轮 136）系·E-0291 行同档异行·本面四档零触碰机械核}＝与本面零行为交集＝blob 四笔自落位前一刻 HEAD 现读重建·显式 --base〔形态⑰⑱〕＝班中复验 R643/VTDOM4/件名谱在其落库新 HEAD 仍零占用＝台账末节现读 R642＝「## R643」台账/tr-battle 前沿行/e0335 增补名 VTDOM4-EV/EVIDENCE token/git log 五处零占用＝件名谱 vtdom4 零占用＝Game.dll sha256 e04d1716…0c3a 动前实跑一致＝sentinel clean＝盘面他窗在途件（sdbhost20 系 M/q2sub 残留/audio plans 残留/render stormtarg2 系 ??/push_err.txt）零触碰零卷入＝crates 零触碰＝账目＝docs/evidence/e0335.md（增补 VTDOM4-EV·BLOBFILE 自落位前一刻 HEAD blob 纯 LF 尾追加·显式 --base·VTDOM3/VTDOM2/VTDOM 节在基零触碰）＋.zcode/plans/battle-parity-ledger.md（R643 节·同款·R642 节在基零触碰）＋docs/tracks/tr-battle.md（前沿 R643 置顶·动态锚第一条前沿行〔R642 行〕1:1 前插·行数 454→455·未触区逐行字节恒等断言内置）＋docs/EVIDENCE.md（E-0335 行增补列尾 token「；VTDOM4（R643）」＝格 154→167 超 160＝**迁段瘦身一笔「；VTDOM2（R641）」整段迁详情档**（承载＝e0335 VTDOM2-EV 节头＋台账 R641 节头在档机械核·迁段先例）＋尾 token「；VTDOM4（R643）」＝格 154→154±〔脚本实测回填〕·段全≤50·行基=HEAD blob（ebe183a43）·index-row 子命令构造（old-row 恰一匹配）·混合行尾档行级字节替换·该行 CRLF 终止保留·CR 总数守恒·恰一行差恰一格差断言）＋evidence/parsers/probe_e0335_vtdom4_ev.py＋evidence/summaries/e0335-vtdom4-ev.txt 两新件（PATH=blobfile 等号形）＋任务记录 .zcode/plans/battle-vtdom4-ev-20261221.md（工作树形）＝crates 其余零触碰＝工作件留 .local/vtdom-ev-r640/（recon4·facts4·gen_probe4·扫描·日志·blob×4）不入仓＝沿留移交（R644 起·按需域窗）＝①0x6f022160/0x6f022250/0x6f021fb0/0x6f323b90/0x6f18b190 域查族 own-body＝域窗沿留②0x6f3251f0 入站两宿主 0x6f323f00/0x6f326450 三栈参实源＝上游 own-body 域窗沿留③0x6fa53174 fmt 三槽位业务名与拼名产物业务语义＝UNPROVEN 承（另刀）④两体运行期入口通道他机承原样⑤R636②「0x6f120688/0x6f120694 extent 钉」承原样＝**R642 节沿留移交①「0x6f3251f0 own-body 逐句展开」就此闭合（全 SEQ 131 逐位恒等＋provenance/身份/迭代复位/双 thunk 四面机读定谳·落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R643 节「R642 节沿留移交①就此闭合」句核落库＝提交后收班
## R644（2026-12-21）BATTLE-VTDOM5-EV 取证窗续做＝battle 台账 R644＝R643 节沿留①兑现＝域查族五体 own-body（0x6f022160/0x6f022250/0x6f021fb0/0x6f323b90/0x6f18b190）＋余力②入站两宿主三栈参实源（0x6f323f00/0x6f326450·登记不展开）＝e0335 取证增补 VTDOM5-EV（取证窗续做·域词窗世系接替窗续棒〔R640–R643 同世系续做·业务语义面 UNPROVEN 负证如实登记不猜〕·GLM-5.3-Flash·R644 现读零占用核；零桥 capstone＋PE 直读 零新 REA job〔查库先行＝python os.walk 全库字节检索八族＝跨线既档 join 全命中（0x6f022250/0x6f022160＝E-0294 R462 reglookup extent 补钉跨线既档＋0x6f323b90＝E-0333 ④ getter＋0x6f18b190＝E-0134/E-0308 薄壳语境＋0x6f021fb0＝E-0264/E-0337 管理器叙事＋两宿主＝R628/e0310 closure/e0246 既钉＝骨架引用即闭零重证）；空洞成立＝0x6f021fb0/0x6f323b90/0x6f18b190 extent 数值零在档＋own-body 逐句零在档＋provenance 零在档；**真界勘注＝022250/022160 naive walk 缝合假界（67B/28·99B/50＝R605 同谱）＝真界以 E-0294 为准**〕零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates；全量未跑〔多窗口令〕）＝**面①＝0x6f022250/0x6f022160＝E-0294 R462 跨线真界既档 join**（真界 live join＝38B/16 ret 8@0x6f022273 sha 7f3f163b…＋52B/26 ret 0xc@0x6f022191 sha f1b13620…＝域词承档＋缝合假界勘注＝naive walk 67B/28·99B/50 越界缝合形登记不翻原文＋调用形约定 stdcall 零清栈承）＝**面②＝0x6f021fb0 管理器取用体 extent 本刀首钉**（90B/33 ret+cc(6) sha e495286f…）＋全 SEQ 33 条逐句空洞展开（TLS 0xd→[+0x10]+0x4c＝E-0337 CMiscCustom 单例槽逐位合＋Storm!#401 alloc tag 0x6f950d40 行 0x74＋FUN_6f021df0 ctor＝E-0264 叙事逐位合）＝**面③＝0x6f323b90＝CustomSkin 域门读体 getter**（6B/2 sha 7f940efc… 本刀首钉·E-0333 ④既档逐位合）＋**census E8 恰 1 {0x6f325215}＝唯一 caller＝0x6f3251f0 本刀新面**＝**面④＝0x6f18b190＝文件系统句柄查询薄壳**（9B/4 jmp+cc(7) sha 93fed690… 本刀首钉·尾跳靶 0x6f1897b0 live 机读承 E-0308）＋census E8 28 站跨域高频＝**面⑤＝余力②两宿主三栈参实源站级**（0x6f323f00＝自身三栈参直传形 sha 6b7c13c8… R628 零漂移·0x6f326450＝ProfileMgr_FindRecord sha e97e17f7… e0310 零漂移＝{esi,edi,[ebp-0x88]} 寄存器+栈槽形·登记不展开）＝**验证＝探针 evidence/parsers/probe_e0335_vtdom5_ev.py 28/28 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑同哈希 sha256 4470bd41a4b67e11d6ffc1b0f43bee6126526c26aa75b6ed549d846d45769a1a（摘要 evidence/summaries/e0335-vtdom5-ev.txt 6371B 纯 LF·探针 sha256 b606d3f1e900867f69656a1da2abd66fdca217ab42af3552a85da690fe1db320 21817B·PIN 全机械读数注入零手抄·生成期检查侧红六笔全检查侧修正零机器读数改动）＝docs/EVIDENCE.md 触及加跑 evidence_index_format（读数见任务记录）＝对账＝续棒令受理＝开工 fetch HEAD==origin/main==50550ed43（audio 订正笔）＝班中基点前移一笔 {ee81d29a4（AUDIO-NEGCLOSE-EV audio 轮 137＝E-0291 行同档异行·本面四档零触碰机械核）}＝与本面零行为交集＝blob 四笔自落位前一刻 HEAD 现读重建·显式 --base〔形态⑰⑱〕＝台账末节现读 R643＝「## R644」台账/tr-battle 前沿行/e0335 增补名 VTDOM5-EV/EVIDENCE token/git log 五处零占用＝件名谱 vtdom5 零占用＝Game.dll sha256 e04d1716…0c3a 动前实跑一致＝sentinel clean＝盘面他窗在途件零触碰零卷入＝crates 零触碰＝账目＝docs/evidence/e0335.md（增补 VTDOM5-EV·BLOBFILE 自落位前一刻 HEAD blob 纯 LF 尾追加·显式 --base）＋.zcode/plans/battle-parity-ledger.md（R644 节·同款）＋docs/tracks/tr-battle.md（前沿 R644 置顶·动态锚第一条前沿行〔R643 行〕1:1 前插·行数 455→456·未触区逐行字节恒等断言内置）＋docs/EVIDENCE.md（E-0335 行增补列＝**50550ed43 订正笔连带回滚本窗 R643 行态勘正笔**（VTDOM4 token 缺·VTDOM2 复回＝victim-rollback·本刀行编辑自复原）＋**迁段瘦身两笔「；VTDOM（R640）」「；VTDOM2（R641）」整段迁详情档**（承载＝e0335 VTDOM-EV/VTDOM2-EV 节头＋台账 R640/R641 节头在档机械核·迁段先例）＋VTDOM4（R643）复位＋尾 token「；VTDOM5（R644）」＝格 154→155≤160〔脚本实测回填〕·段全≤50·行基=落位前一刻 HEAD blob·index-row 子命令构造（old-row 恰一匹配）·混合行尾档行级字节替换·该行 CRLF 终止保留·CR 总数守恒·恰一行差恰一格差断言）＋evidence/parsers/probe_e0335_vtdom5_ev.py＋evidence/summaries/e0335-vtdom5-ev.txt 两新件（PATH=blobfile 等号形）＋任务记录 .zcode/plans/battle-vtdom5-ev-20261221.md（工作树形）＝crates 其余零触碰＝工作件留 .local/vtdom-ev-r640/（recon5·facts5·gen_probe5·扫描·日志·blob×4）不入仓＝沿留移交（R645 起·按需域窗）＝①0x6f022160/0x6f022250 全 caller 谱逐宿主域归属＝e0294 R442③ 85 站全谱域窗合并办（menu 线挂账承）②0x6f021fb0/0x6f323b90/0x6f18b190 全 caller 谱域归属＝域窗沿留③0x6f323f00/0x6f326450 own-body 逐句＝域窗沿留④0x6fa53174 fmt 三槽位业务名＝UNPROVEN 承（另刀）⑤两体运行期入口通道他机承原样⑥R636②「0x6f120688/0x6f120694 extent 钉」承原样＝**R643 节沿留①「域查族五体 own-body」就此闭合（两体跨线真界 join＋三体 extent 首钉＋逐句空洞展开＋两宿主实源站级·落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R644 节「R643 节沿留①就此闭合」句核落库＝提交后收班
## R645（2026-12-21）BATTLE-VTDOM6-EV 取证窗续做＝battle 台账 R645＝R644 节沿留②③打包＝②0x6f021fb0/0x6f323b90/0x6f18b190 全 caller 谱域归属＋③0x6f323f00/0x6f326450 own-body 逐句＝e0335 取证增补 VTDOM6-EV（取证窗续做·域词窗世系接替窗续棒〔R640–R644 同世系续做·业务语义面 UNPROVEN 负证如实登记不猜〕·GLM-5.3-Flash·R645 现读零占用核；①0x6f022160/0x6f022250 全 caller 谱＝menu 线域窗（e0294 R442③ 85 站全谱域窗合并办挂账承）不自取；零桥 capstone＋PE 直读 零新 REA job〔查库先行＝python os.walk＋git grep 逐宿主归容＝②caller 谱既档 join 全命中（0x6f021fb0 16 站 15 宿主＝在档 0x6f02a2f0/0x6f02a380/0x6f02a420/0x6f02a4b0/0x6f325090/0x6f3251f0＋E-0334『16 宿主族』同带／0x6f18b190 28 站 11 宿主＝在档 0x6f6d5df0/0x6f6d0c80/0x6f2b0110/0x6f3251f0＋e0152/e0159/e0160/e0270/e0322 命中宿主／0x6f323b90 唯一站＝VTDOM4 承零新）；空洞成立＝0x6f323f00 own-body 逐句零在档（R628 仅 extent 级）＝空洞展开＋0x6f326450＝e0310 closure SEQ 既档 join；join 基准＝R644 VTDOM5-EV PIN＋R628/R632/R643 PIN＋E-0300/e0310 closure 既档＝骨架引用即闭零重证〕零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates；全量未跑〔多窗口令〕）＝**面②＝三体全 caller 谱域归属**＝0x6f021fb0 16 站 15 宿主（在档 0x6f02a2f0/0x6f02a380/0x6f02a420/0x6f02a4b0/0x6f325090/0x6f3251f0＋E-0334 16 宿主族同带＋零在档 7 宿主 extent 首钉登记不展开＋0x6f02a9e0 地址 grep 零命中＝E-0333 叙事既档与地址 grep 错位如实登记）＝0x6f18b190 28 站 11 宿主（在档 0x6f6d5df0/0x6f6d0c80/0x6f2b0110/0x6f3251f0＋e0152/e0159/e0160/e0270/e0322 命中＋零在档 3 宿主）＝0x6f323b90 唯一站＝VTDOM4 承零新＝**面③＝0x6f323f00 own-body 逐句＝名串数字性检查器（空洞展开）**＝五段叙事＝段A 序言三参直传转发（VTDOM5 面⑤承）/段B 空门/段C 测长 call 0x6f1206e2＝Storm!506（E-0300 既档 join）/段D 数字性环（逐字节 0x30-0x39 判·非数字→movsx 返首字节）/段E 全数字汇合 call 0x6f12074e（R632 既钉 thunk）＝业务语义 UNPROVEN 负证＝**面③＝0x6f326450＝ProfileMgr_FindRecord（e0310 closure SEQ 既档 join·全 SEQ 49 条逐位恒等）**＝出站 callee 恰 4 枚 {Storm!578/0x6f325090/0x6f3251f0/GS check}＝e0246 承机械合＝**验证＝探针 evidence/parsers/probe_e0335_vtdom6_ev.py 23/23 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑同哈希 sha256 e180ed3e12d42cb93ee2e4791c95518e407dba7fccd7eb4f3d06d61990ffe147（摘要 evidence/summaries/e0335-vtdom6-ev.txt 5368B 纯 LF·探针 sha256 a553c538be1416a6a6084212093083f72ca57d9ac3fbe1cd287b0cafb61d5431 24231B·PIN 全机械读数注入零手抄·生成期检查侧红一笔全检查侧修正零机器读数改动）＝docs/EVIDENCE.md 触及加跑 evidence_index_format（读数见任务记录）＝对账＝续棒令受理＝开工 fetch 代理 TLS eof 瞬态＝直连重试一次成（R273 先例）HEAD==origin/main==cd604aed7（本窗 R644 落库笔）＝班中基点前移一笔 {128f697ae（RENDER-FUNCDOM3-EV render R302＝E-0291 行同档异行·本面四档零触碰机械核）}＝与本面零行为交集＝blob 四笔自落位前一刻 HEAD 现读重建·显式 --base〔形态⑰⑱〕＝台账末节现读 R644＝「## R645」台账/tr-battle 前沿行/e0335 增补名 VTDOM6-EV/EVIDENCE token/git log 五处零占用＝件名谱 vtdom6 零占用＝Game.dll sha256 e04d1716…0c3a 动前实跑一致＝sentinel clean＝盘面他窗在途件零触碰零卷入＝crates 零触碰＝账目＝docs/evidence/e0335.md（增补 VTDOM6-EV·BLOBFILE 自落位前一刻 HEAD blob 纯 LF 尾追加·显式 --base）＋.zcode/plans/battle-parity-ledger.md（R645 节·同款）＋docs/tracks/tr-battle.md（前沿 R645 置顶·动态锚第一条前沿行〔R644 行〕1:1 前插·行数 456→457·未触区逐行字节恒等断言内置）＋docs/EVIDENCE.md（E-0335 行增补列＝**迁段瘦身一笔「；VTNEG2（R639）」整段迁详情档**（承载＝e0335 VTNEG2-EV 节头＋台账 R639 节头在档机械核·迁段先例）＋尾 token「；VTDOM6（R645）」＝格 155→155 净零〔脚本实测回填〕·段全≤50·行基=落位前一刻 HEAD blob·index-row 子命令构造（old-row 恰一匹配）·混合行尾档行级字节替换·该行 CRLF 终止保留·CR 总数守恒·恰一行差恰一格差断言）＋evidence/parsers/probe_e0335_vtdom6_ev.py＋evidence/summaries/e0335-vtdom6-ev.txt 两新件（PATH=blobfile 等号形）＋任务记录 .zcode/plans/battle-vtdom6-ev-20261221.md（工作树形）＝crates 其余零触碰＝工作件留 .local/vtdom-ev-r640/（recon6·facts6·gen_probe6·扫描·日志·blob×4）不入仓＝沿留移交（R646 起·按需域窗）＝①0x6f021fb0/0x6f18b190 零在档宿主 10 件 own-body 逐句＝域窗沿留②0x6f022160/0x6f022250 全 caller 谱逐宿主域归属＝e0294 R442③ 85 站全谱域窗合并办（menu 线挂账承不自取）③0x6fa53174 fmt 三槽位业务名＝UNPROVEN 承（另刀）④两体运行期入口通道他机承原样⑤R636②「0x6f120688/0x6f120694 extent 钉」承原样＝**R644 节沿留②③就此闭合（②三体 census 逐宿主归容＋③两 own-body 逐句/既档 join·落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R645 节「R644 节沿留②③就此闭合」句核落库＝提交后收班
## R646（2026-12-21）BATTLE-VTDOM7-EV 取证窗续做＝battle 台账 R646＝R645 节沿留①兑现＝零在档宿主 10 件 own-body 分批铺面＝e0335 取证增补 VTDOM7-EV（取证窗续做·域词窗世系接替窗续棒〔R640–R645 同世系续做·业务语义面 UNPROVEN 负证如实登记不猜〕·GLM-5.3-Flash·R646 现读零占用核；零桥 capstone＋PE 直读 零新 REA job〔查库先行＝git grep 逐件＝10 件 in-archive＝仅 e0335.md 本世系登记＝own-body extent/逐句全库零在档＝空洞成立本刀展开；join 基准＝R645/R643/R635/R628 PIN＋E-0334/E-0134/E-0191 既档＝骨架引用即闭零重证〕零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates；全量未跑〔多窗口令〕）＝**面①＝全 10 件 extent/census/出站 callee 谱首钉（live==PIN 全字段分批登记基）**＝{0x6f029e10 57B/21·0x6f02a160 142B/60·0x6f02aaf0 272B/82 seamless·0x6f02ac00 357B/103·0x6f02b2a0 129B/62·0x6f324d80 363B/125·0x6f324f20 363B/125·0x6f214a20 154B/55·0x6f2b0070 152B/63·0x6f7022b0 106B/40}＝**分批方案如实写明：本刀铺面＝全 10 件 extent/census/出站谱首钉＋小体逐句＋中体段级叙事＋大件 4 件登记不展开（域窗沿留）**＝**面②＝小体逐句展开＝0x6f029e10 57B/21 全 SEQ**（零 call 纯叶体·业务语义 UNPROVEN）＝**面③＝中体段级叙事＝关键站切片机读**＝0x6f02a160 142B/60 CustomSkin 优先域 int 取值变体（0x6f04efb0→0x6f021fb0→0x6f022250→0x6f022080→0x6f18b1a0→0x6f18aff0＝E-0337 双源叙事同族承）/0x6f02b2a0 129B/62 同族变体二（→0x6f022450 取值＝hudbd 查询链语境承）/0x6f214a20 154B/55 节读宿主一（GS×3＋0x6f18b190 站 0x6f214aa5＝E-0191 承）/0x6f2b0070 152B/63 节读宿主二（0x6f18b190 站 0x6f2b00c4＋0x6f120682 strnicmp＝E-0302 承）/0x6f7022b0 106B/40（0x6f701dd0×3 三连形）＝业务语义 UNPROVEN 负证＝**面④＝大件 4 件登记不展开（域窗沿留）＋同构对勘注**＝0x6f324d80/0x6f324f20 363B/125×2 同构五 getter 回退链变体对（差 {022010↔022080}×{690a80↔690aa0}×{18b030↔18aff0}＝取值/查/偏好读配对差异）＝R635 setter census 十站承 join（0x6f324e00/0x6f324fa0）＝0x6f02aaf0 272B/82＋0x6f02ac00 357B/103 int 取值变体对＝**四件登记不展开如实写明（extent/census/出站谱本刀已 PIN 承载）**＝**验证＝探针 evidence/parsers/probe_e0335_vtdom7_ev.py 29/29 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑同哈希 sha256 95648de7b707924fcfb50d8a6e6e18bceb49ee947ebeba91a95f7f38504cf61e（摘要 evidence/summaries/e0335-vtdom7-ev.txt 4847B 纯 LF·探针 sha256 028c28507bc88dff6cb16e5ba2a0c045e4e05aa48168aed968775d27cad3831b 22434B·PIN 全机械读数注入零手抄·生成期检查侧红两笔全检查侧修正零机器读数改动）＝docs/EVIDENCE.md 触及加跑 evidence_index_format（读数见任务记录）＝对账＝续棒令受理＝开工 fetch 代理 TLS eof 瞬态＝HEAD==origin/main==bb83f8fc1（本窗 R645 落库笔）＝直连重试网络瞬态如实登记＝台账末节现读 R645＝「## R646」台账/tr-battle 前沿行/e0335 增补名 VTDOM7-EV/EVIDENCE token/git log 五处零占用＝件名谱 vtdom7 零占用＝Game.dll sha256 e04d1716…0c3a 动前实跑一致＝sentinel clean＝盘面他窗在途件零触碰零卷入＝crates 零触碰＝账目＝docs/evidence/e0335.md（增补 VTDOM7-EV·BLOBFILE 自落位前一刻 HEAD blob 纯 LF 尾追加·显式 --base）＋.zcode/plans/battle-parity-ledger.md（R646 节·同款）＋docs/tracks/tr-battle.md（前沿 R646 置顶·动态锚第一条前沿行〔R645 行〕1:1 前插·行数 457→458·未触区逐行字节恒等断言内置）＋docs/EVIDENCE.md（E-0335 行增补列＝迁段瘦身一笔「；VTDOM3（R642）」整段迁详情档（承载＝e0335 VTDOM3-EV 节头＋台账 R642 节头在档机械核·迁段先例）＋尾 token「；VTDOM7（R646）」＝格 155→155 净零〔脚本实测回填〕·段全≤50·行基=落位前一刻 HEAD blob·index-row 子命令构造（old-row 恰一匹配）·混合行尾档行级字节替换·该行 CRLF 终止保留·CR 总数守恒·恰一行差恰一格差断言）＋evidence/parsers/probe_e0335_vtdom7_ev.py＋evidence/summaries/e0335-vtdom7-ev.txt 两新件（PATH=blobfile 等号形）＋任务记录 .zcode/plans/battle-vtdom7-ev-20261221.md（工作树形）＝crates 其余零触碰＝工作件留 .local/vtdom-ev-r640/（recon7·facts7·gen_probe7·日志·blob×4）不入仓＝沿留移交（R647 起·按需域窗）＝①大件 4 件 own-body 逐句＝域窗沿留②中体 5 件逐句全录＝域窗沿留③0x6f022160/0x6f022250 全 caller 谱＝menu 线挂账承不自取④0x6fa53174 fmt 三槽位业务名＝UNPROVEN 承（另刀）⑤两体运行期入口通道他机承原样⑥R636②「0x6f120688/0x6f120694 extent 钉」承原样＝**R645 节沿留①「零在档宿主 10 件 own-body」就此闭合（全 10 件 extent/census/出站谱首钉＋小体逐句＋中体段级＋大件登记不展开如实写明·落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R646 节「R645 节沿留①就此闭合」句核落库＝提交后收班
## R647（2026-12-21）BATTLE-VTDOM8-EV 取证窗续做＝battle 台账 R647＝R646 节沿留①②打包＝中体 5 件逐句全录＋大件 4 件 own-body 逐句＝e0335 取证增补 VTDOM8-EV（取证窗续做·域词窗世系接替窗续棒〔R640–R646 同世系续做·业务语义面 UNPROVEN 负证如实登记不猜〕·GLM-5.3-Flash·R647 现读零占用核；零桥 capstone＋PE 直读 零新 REA job〔查库先行＝9 体全 SEQ 逐位零在档空洞成立（R646 仅 extent/census/出站谱 PIN 级·逐句叙事零在档）；join 基准＝R646 VTDOM7-EV PIN＋E-0334＋E-0134/E-0191＋E-0223/E-0264/E-0333/E-0337＋e0310 closure＝骨架引用即闭零重证〕零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零 crates；全量未跑〔多窗口令〕）＝**面①＝中体 5 件全 SEQ live==PIN 逐位恒等**＝280 条全录（60+62+55+63+40）＝extent 零漂移 join R646 PIN＝**面②＝大件 4 件全 SEQ live==PIN 逐位恒等**＝435 条全录（82+103+125+125）＝extent 零漂移 join R646 PIN＝**面③＝中体逐件叙事**＝0x6f02a160 CustomSkin 优先域 int 取值变体（022080 取值·0x6f18b1a0/0x6f18aff0 偏好读·双出口）/0x6f02b2a0 同族取值变体二 022450 形（hudbd 查询链承）/0x6f214a20 重试环域读体（0x6f18b190 站 0x6f214aa5·0x6f96fc38 节键名串·GS×3·E-0191 承）/0x6f2b0070 strnicmp 批量匹配计数器（0x6f18b190 站 0x6f2b00c4＋0x6f120682 Storm!509＝E-0302 承·命中返 edi）/0x6f7022b0 三连 float 读取写入器（0x6f701dd0×3·movss 三写·ret 8）＝各业务语义 UNPROVEN＝**面④＝大件逐件叙事**＝0x6f02aaf0 float[10] 表读出器（0221d0 十元环→[0x6fbb8160]·miss→BSS 缺省拷·E-0333 同族承）/0x6f02ac00 int[10] 表读出器（022080 十元环→[0x6fb59310]·miss→BSS 五对拷 [0x6f951e40..50]）/0x6f324d80 五 getter 回退链变体一（022010/690a80/18b030 差异对·R635 census 承）/0x6f324f20 同构变体二（022080/690aa0/18aff0 反形）＝各业务语义 UNPROVEN＝**验证＝探针 evidence/parsers/probe_e0335_vtdom8_ev.py 23/23 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑同哈希 sha256 e0b267ca63e467cdfdb5ef710377b861b0788041ff0a5e98fac0f6c5dc1f7fad（摘要 evidence/summaries/e0335-vtdom8-ev.txt 7988B 纯 LF·探针 sha256 c6b4f1449d0e99fdc71908e78e2fe675a2e424452c352f0e08a31ac92c168516 57358B·PIN 全机械读数注入零手抄·生成期检查侧红零笔）＝docs/EVIDENCE.md 触及加跑 evidence_index_format（读数见任务记录）＝对账＝续棒令受理＝开工 fetch HEAD==origin/main==a34fe8373（本窗 R646 落库笔）＝台账末节现读 R646＝「## R647」台账/tr-battle 前沿行/e0335 增补名 VTDOM8-EV/EVIDENCE token/git log 五处零占用＝件名谱 vtdom8 零占用＝Game.dll sha256 e04d1716…0c3a 动前实跑一致＝sentinel clean＝盘面他窗在途件零触碰零卷入＝crates 零触碰＝账目＝docs/evidence/e0335.md（增补 VTDOM8-EV·BLOBFILE 自落位前一刻 HEAD blob 纯 LF 尾追加·显式 --base）＋.zcode/plans/battle-parity-ledger.md（R647 节·同款）＋docs/tracks/tr-battle.md（前沿 R647 置顶·动态锚第一条前沿行〔R646 行〕1:1 前插·行数 458→459·未触区逐行字节恒等断言内置）＋docs/EVIDENCE.md（E-0335 行增补列＝**迁段瘦身一笔「；VTDOM4（R643）」整段迁详情档**（承载＝e0335 VTDOM4-EV 节头＋台账 R643 节头在档机械核·迁段先例）＋尾 token「；VTDOM8（R647）」＝格 155→155 净零〔脚本实测回填〕·段全≤50·行基=落位前一刻 HEAD blob·index-row 子命令构造（old-row 恰一匹配）·混合行尾档行级字节替换·该行 CRLF 终止保留·CR 总数守恒·恰一行差恰一格差断言）＋evidence/parsers/probe_e0335_vtdom8_ev.py＋evidence/summaries/e0335-vtdom8-ev.txt 两新件（PATH=blobfile 等号形）＋任务记录 .zcode/plans/battle-vtdom8-ev-20261221.md（工作树形）＝crates 其余零触碰＝工作件留 .local/vtdom-ev-r640/（recon7·facts7·gen_probe8·日志·blob×4）不入仓＝沿留移交（R648 起·按需域窗）＝①中体/大件业务语义＝UNPROVEN 承（另刀）②0x6f022160/0x6f022250 全 caller 谱＝menu 线挂账承不自取③两体运行期入口通道他机承原样④R636②「0x6f120688/0x6f120694 extent 钉」承原样＝**R646 节沿留①②就此闭合（中体 5 件 280 条全录＋大件 4 件 435 条全录＝715 条逐位恒等·落档不落码）**·本刀落库即收班不自任接续〔落库即补位制〕＝调度检索锚：本刀按提交哈希（本提交）或台账 R647 节「R646 节沿留①②就此闭合」句核落库＝提交后收班
## R649（2026-12-21）CONSOLE-LAYOUT-W 写码窗＝battle 台账 R649＝对局底部控制台整体布局×阵营皮肤审计/接线（任务书直派·GLM-5.3-Flash·R649 现读零占用核〔R647 沿留指针「R648 起」预占避让＝R613/R616 先例〕；纯消费零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零新 E-ID；全量未跑〔多窗口令〕）＝**面①＝审计定谳**＝控制台九面/UV/ALPHAKEY/拼接（CAM-EV3 ⑦ 语料面）×双皮肤〔近卫槽 1→NightElf/天灾槽 7→Undead〕×四分辨率机械对拍全合＋ResourceBar 三图标/命令栏矩形（S6.56 站 0x6f34aba0 锚 8↔SimpleConsole 锚 8 (−0.007375, 0.002)）/小地图 NormBox（§A2 位型）/空选遮盖（增补 2026-12-17 ctor 位型 bd830 绝对点锚 (0.6,0)·0.128×0.175·UV (0.31640625,0,1,1)·BLEND 2）/UpperButtonBar 四钮全复核＝**面②＝勘误候选①**＝e0333 C-EV10-5 叙事「UpperButtonBarFrame 同 2↔2」转写偏差＝机读站表 S6.56 站 0x6f34acbd＝锚 0(上左)↔锚 0(上左) (0,0)（寄存器流 ecx=eax＝S6.49 存 [CGameUI+0x3d0] 同一 eax）＝原文不改勘正落 e0333 勘误候选节＝**面③＝落码三件**＝selection.rs INFO_BAR_* 位型常量＋info_bar_rect 单源（E-0264 ctor 补读·参序注记沿守）＋first_frame Detail 子树走查宿主从整屏改 CInfoBar 矩形＋translate_to_host 回屏系（八个 Detail 槽帧=ctor 按名建齐 SetAllPoints 填 CInfoBar＝E-0333 §L144·修复「单位信息区域内容位置」缺口）＋upper_button_draw 走查宿主=框证据矩形 0.34×0.022＋屏分轴定标（行为逐位同值·基座语义校正）＝**面④＝新套件 hud_console_layout_e0209_e0333 5/5**（九面 dst/UV/ALPHAKEY/接缝/顶缝×双皮肤×四分辨率＋三图标分轴宽高＋命令栏/信息栏/小地图箱位型＋四钮上左锚＋遮盖双皮肤＋信息栏常量与 Detail 结构面）＋同域八套 62/62＋bin game_client 15/15（DotA 双世界测试 check_console nightelf/undead 在内）＋cargo check -p war3 --all-targets 绿＋rustfmt 四件 CLEAN＝账目＝crates/war3/src/game_hud/{selection,first_frame,upper_button_draw}.rs（工作树形）＋crates/war3/tests/hud_console_layout_e0209_e0333.rs（新件·工作树形）＋docs/evidence/e0333.md（消费注记二十六＋勘误候选节·BLOBFILE 自落位前一刻 HEAD blob 纯 LF 尾追加·显式 --base）＋docs/evidence/e0264.md（消费注记十四·同款 CRLF）＋docs/EVIDENCE.md（E-0333/E-0264 两行开发列+增补列尾 token·index-row 子命令 old-row 恰一匹配·混合行尾档行级字节替换·CR 总数守恒·恰一行差恰两格差断言·格长脚本实测回填）＋docs/tracks/tr-battle.md（前沿 R649 置顶·动态锚第一条前沿行〔R647 行〕1:1 前插·未触区逐行字节恒等断言内置）＋.zcode/plans/battle-parity-ledger.md（R649 节·LF 尾追加）＋任务记录 .zcode/plans/battle-console-skin-w-20261221.md（工作树形）＝盘面他窗在途件（README.md M＝他窗）零触碰零卷入＝沿留 R650 起（信息图标帧父域几何〔S6.56 槽宿主身份〕/遮盖初显画层序/肖像外观/Detail 文本屏上发射＝font 线；R647 沿留承原样）＝**控制台布局×皮肤审计接线就此闭合**＝调度检索锚：台账 R649 节「控制台布局×皮肤审计接线就此闭合」句核落库＝提交后收班
## R650（2026-12-21）SELINFO-PORTRAIT-W 写码窗＝battle 台账 R650＝选中单位信息显示与肖像系统消费落码（对局台账）（任务书直派·纯消费零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台 零新 E-ID；全量未跑〔多窗口令〕）**＝**面①＝对象数据字段面**＝`objdb::UnitObjDb::load_effective`（六带逐档地图覆盖＝`unitui_for_map` 先例〔E-0323 OPENING-A B〕推广）＋`field_with_profile`（MetaData 驱动通用查询·Profile 虚带=txt 串表查取）＋新 `objinfo.rs` `UnitObjFields`（fourCC 键形＝MetaData by_id LE〔与 UnitRecord 大端互反＝两域键形不同在档事实〕＋`uaen` attackBits 型 Str 词法宽容读＋DotA 串值对称引号剥离〔ini 惯例承载·引擎语义深证沿留〕）＝**面②＝运行期属性面**＝`world_state::UnitRuntimeFace`（invulnerable=E-0318 U4/hero=E-0308 `get_hero_{str,agi,int}` 总值）＋快照 `selected_unit_attrs`/`selected_obj_fields`（`selected_unit_vitals` 同窗供域先例）＝**面③＝选中分类升级**＝`classify` isbldg→Building（n008/ncop 真档 isbldg=1 本窗读数）＋`portrait_view` Building 类激活（D1 五门无单位类门机器事实）＝**面④＝发射面**＝`game_hud/selection_info.rs`（SimpleInfoPanel.fdf 生效档〔war3.mpq 15,508B〕模板字号/色机械读数钉＋`portrait_bar_rects_for`=`bars::LAZY_*` 位型单源＋`render::frameui::resolve_frame_rect_px_xy` 真布局解算器单源名帧锚点）＋bin 接线（install_sell_tables 合入 `*Strings.txt` 地图覆写安装〔[Hmbr] "Lord of Olympus"/[n008] "Intelligence (Sentinel - 1)"/[ncop] "Circle of Power" 真档读数〕＋`load_effective`/`set_unit_obj_db` 供给＋`selection_info_quads`＝Detail 名帧文本（Title 模板）＋肖像双条文本〔`"%u / %u"` 读数/色=D1 投影单源·宽门=条宽超阈置空同 D1·字号=`[FontHeights] PortraitStats`（UI\MiscUI.txt 真档 0.011）〕＝产品等价发射〔`command_cell_quads` 先例同型·Detail 文本帧槽写方未证不冒充〕）＝**验证＝新套件 battle_hud_selinfo_e0333 13/13**（期望全自语料直读＋位型独立推导：n008/ncop/Hmbr/hfoo 行值钉＋UnknownObject 门＋分类/视图投影/发射计划/双条几何位型两分辨率＋dota_lane 台架世界面贯通〔脚本选表→ncop 字段面/名/Building 类〕）＋同域 11 套件全绿（hud_selection_state_e0333 3/battle_hud_e0333 30/e0333b 12/e0333d 18/e0333g 21/e0333m 16/e0333n 9/objdb_e0229 4/hud_console_layout 5/game_hud_e0209 8/game_hud_render_e0209 2/normbox_r469 8）＋bin game_client 22/22＋lib check fontraster 绿＋rustfmt 清（bin 测试目标曾在途破编译＝INTERACT-W 收口后补跑全绿）＝**沿留**＝肖像模型外观（portraitModelPath 值源零在档·本窗全档扫描实证·R649③继承）/Icon 行屏上发射（R649①继承·UnitInfoView 数据面就绪）/类别与描述词面/无敌屏上表达/XP 绑定/TRIGSTR（e0229 维持）＝账目＝crates/war3/src/{lib,objdb,objinfo,world_state,world_entry,world_entry/script,game_hud,game_hud/data,game_hud/selection,game_hud/selection_info,render/frameui/walk}.rs＋bin game_client/{windowed,world_build,command_card}.rs（后两件 PATH=blobfile 自 HEAD+仅本窗增量——同窗 INTERACT-W 在途增量零卷入）＋tests/battle_hud_selinfo_e0333.rs＋docs/evidence/e0333.md（消费注记二十七·LF 尾追加）＋docs/EVIDENCE.md（E-0333 行开发列迁 CMD-EMIT3-W 段〔承载注记二十五在档〕＋尾加 SELINFO-W消费（R650）/增补列尾加注记二十七（12-21）·恰一行差两格差）＋docs/tracks/tr-battle.md（前沿 R650 置顶 1:1 前插）＋battle-parity-ledger.md（R650 节·LF 尾追加）＋任务记录 selinfo-portrait-w-20261221.md＝调度检索锚：台账 R650 节「选中信息面消费落码就此收口」句核落库＝提交后收班
## R651（2026-12-21）DOTA-CMDBAR-INTERACT-W 写码窗＝对局右下角命令面板/酒馆选英雄交互链（任务书直派·纯消费零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读；全量未跑〔多窗口令〕）＝①价格/库存表：新 `cmd_prices.rs` 读 `Units\UnitBalance.slk`（goldcost/lumbercost/fused/stockMax/stockRegen/stockStart→txt 键域），地图包在档＝整档替换（`unitui_for_map` 先例 E-0323 OPENING-A B；DotA 稀疏全量档 `Hmbr` 仅 `goldcost=250`→(250,0)，不与安装档 100 木价合并），`install_costs` 并入 `chain.txt_tables` 与 `unit_cost_from_table` 对齐；②可负担门：`purchase.rs` `affordability_sell_gate`（E-0256 增补十一 `FUN_6f3dc780`：显示量＝存储/10、金先于木、金不足 8 木不足 9 否则 0）＋`WorldEntryChain::purchase_for_entity_gated`（实体→句柄→售表门→价表读价→本地槽资源门→既有 `execute_purchase`；单位库存门未证不设）；③tooltip：新 `cmd_tooltip.rs` 六档 `*UnitStrings/*UnitFunc` 安装＋地图包覆盖、`war3map.wts`、`UI\MiscUI.txt` [FontHeights] 三行 0.011、`TipFrame::construct/row_set` 构建（行1 Name→Tip→id／行2 条件或异于标题的 Tip／行3 Ubertip/Description；费用格 [金,木,0]；show_flag=1）；④窗口接线：`windowed.rs` 点击/热键共用 `run_command_purchase`→`purchase_for_entity_gated`（`CMDBAR-BUY ... source=click|hotkey ... gate_code=`），悬停经 `command_button_at`+绑定记录→`build_tip_frame`→`EmissionInputs.tip` 发射（`CMD-TIP state=show|absent|clear`）；`main.rs`/`world_build.rs` 装数据并日志 `CMD-COSTS`/`CMD-TIP-DATA`；⑤验证：新套件 `tests/dota_cmdbar_interact_r650.rs` 9/9（12 售出英雄 250 金 0 木/stock 1,6,15、Hmbr/n008 文本与帧格、字号 0.011、halt Hotkey=A、金 249 拒码 8、木不足码 9、边界达价 Completed 扣款产出归买家）＋回归 `cmdbar_sell_art_r532` 3/3、`dota_purchase_e0256_e0328` 4/4＋bin check 绿；沿留：单位侧库存门/引擎取价读源/tooltip 行字段绑定与第三四成本格/购买后自动选中/技能物品栏交互面（详 `.zcode/plans/dota-cmdbar-interact-20261221.md`）＝提交后收班
## R654（2026-12-22）SELINFO-PORTRAIT-FACE-W 写码窗＝选中单位肖像内容域运行期接线/双条条带发射消费落码（任务书直派·纯消费零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零新 E-ID；全量未跑〔多窗口令〕；号位：R651/R652/R653 占〔R653=CONSOLE-FINAL-AUDIT-W 46c39c246 班中先落库〕＝改取 R654）＝**肖像内容域运行期接线就此收口**＝①SetUnit 门序运行期：新 `game_hud/portrait_face.rs` `SetUnitRuntime`——选集同步沿（apply_world→sync_selection_state）逐次驱动既有 `portrait::set_unit`（E-0333 Q3① H18 门序模型原样：忙位→标签 'lga+'→[对象+0x20]→隐位清肖像→变体键缺席=缺省 [wrapper+0x30]→去抖对→重装支→AssignObject→RefreshBars→尾段 HP/MP 条帧显隐门→出口引用配平）；wrapper 代理引用承载＝同 wrapper 重入入口 +1（holding=肖像持有折算）＋出口 −1 ＋换对象旧代理归零析构（忙位例 2→1/析构例 1→0 探针形）＋重入刷新显式输入域（类型键/旗标域——引擎 wrapper 活对象现行字段被现读）。②双条条带发射：`strip_specs`+`HudRuntime::append_portrait_bar_strips`——D1 懒建底色（HP 0xff23cd00/MP 0xffc3dbff）×LAZY_* 几何单源（portrait_bar_rects_for）＝固定长底色条块 quad（刷新路无条宽写站=D1 static §3 站级普查，机器事实）；显隐=读数存在门（HP=derive_hp Some；MP=上限门>0 同 derive_mp——ncop manaN=−1000000 真档⇒隐）；载体=SOLID_WHITE_TEX_KEY+SOLID_FILL_BLEND_MODE（LMCREATE-W 先例）＋bin HudTextureCache::refresh 内建支（1×1 不透明白载荷——缺档降级透明档不适用于载体）；bin 接线序=命令卡图标后/cache.refresh 前（纹理下标与载荷表同序对齐）/selection_info_quads 前（文本层叠条块上）。③肖像模型外观缺口定谳面：portraitModelPath 值源零在档复核（.local/selinfo 提取带 UnitUI/UnitData/UnitMetaData grep portrait 零命中=R650 扫描复核）⇒装载链路径 0 全静（C6）=模型帧空；单位肖像初始装载源（非 SetUnit 通道）未取证＋相机通道 5/6 回调体线索级＝3D 肖像渲染沿留（零模型内容发射零静态头像替代——任务令）。验证＝新套件 battle_hud_portrait_face_r654 12/12（门序六支纯模型：重装支序/去抖零 Path-Load/换对象析构/忙位调用序空+引用 2→1/隐位 Clear/解析空早退+析构形；条带位型几何独立推导 800×600 与 1280×720＋底色位型字面＋类缺席零条＋读数缺席同源门；DrawList 级：ncop 形显式快照恰一枚 HP 条带〔矩形/载体键/混合档/色拆形〕＋A→B 切换沿旧代理析构＋清零沿零条带；dota_lane 真档链：能量圈 ncop 脚本选表→Building 类→名 Circle of Power/模型路径 buildings 内 CircleOfPower 真档→HP 读数缺席如实〔车道无状态记录〕/MP 门隐〔负上限〕→SetUnit 装载链全静＋尾段显隐门）＋同域回归 e0333 系 30/12/18/21/16/9＋selinfo 13＋hud_selection_state 3〔TMP 子目录配方〕＋e0209 8+2＋objdb_e0229 4＋bin game_client 24/24＋cargo check -p war3 --lib 绿＋触及件 rustfmt CLEAN＝--all-targets 红两处均他窗在途（preview_runtime DefNode tree_id=菜单域在途稿；hud_console_layout 新测=CONSOLE-FINAL-AUDIT-W 在途稿·其文件不代跑不代修）。沿留＝肖像模型 3D 外观（初始装载源+相机回调体 own-body+肖像区视口域＝取证窗）/图标行屏上发射（R649① 继承）/车道 vitals 供给（ncop 无状态记录=HP 读数缺席）/SimpleClassValue·描述·无敌·XP·TRIGSTR（R650③⑤⑥/e0229 维持）＝详 .zcode/plans/selinfo-portrait-face-20261222.md＝提交后收班
## R655（2026-12-22）CMD-CARD-W 写码窗＝对局台账 R655＝通用命令卡生成及显示系统消费落码（任务书直派·GLM-5.3-Flash·纯消费零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零新 E-ID 零 unicorn/执行台；全量未跑〔多窗口令〕；号位：R655 现读零占用核〔git log --all --grep=R655 零命中＋tr-battle 前沿行/台账末节现读 R654 顶〕）＝**通用命令卡生成及显示系统消费落码就此收口**＝**面①＝能力对象数据面**＝新件 `crates/war3/src/objability.rs`＝`AbilityObjDb::load_effective`（安装生效链 `Units\AbilityData.slk` 828,693B/804 行键＋**地图包 alias 键覆盖带**〔DotA 包自嵌 1,247,984B/4,374 行；行在档=行胜出·缺行回落安装带——真档负证：包内 `AHtc` 无 X1 alias 行（`K"AHtc"` 全为 X2 code 引用）而 DotA 英雄 heroAbilList 恒用标准 AHtc id，整档替换语义下 AHtc 面全失＝负证；AHtb 双档行值互异（安装 3 级/Cost1=75/Cool1=9 vs 地图 4 级/140/8）＝行级覆写正证；行内格级 merge vs 行级替换真值序沿留〕＋`Units\AbilityMetaData.slk` 恒安装生效链〔包无该档＝真档缺席读数·与 UnitMetaData 同形〕）＋`standard_field`/`standard_field_level`（MetaData `amcs`→Cost1../`acdn`→Cool1../`atar`→targs1.. 级后缀列＝95 列真档列名）＋`profile_field`（Profile txt＋MetaData index **引号感知逗号拆分**〔真档 Ubertip 值含引号内逗号＝机械事实〕＋alias→code 节回落〔声明序·真值沿留〕）＋`load_ability_profile`（Func/Strings 八族 Common→Campaign→Item→Human→Orc→NightElf→Undead→Neutral 安装链＋地图包覆盖档后表覆写·16 档真档在档读数）＋`card_fields`（`aart`/`abpx`/`abpy`/`ahky`/`atp1`/`aub1`/`anam`/`aord`/`alev`/`amcs`/`acdn`/`atar` 十二字段域＝AbilityMetaData 真档映射机械读数）＝**面②＝命令卡计划面**＝新件 `crates/war3/src/game_hud/cmdbar_cards.rs`＝`plan_generic_cells` 纯函数（能力源序 uabi→heroAbilList→运行期新增〔E-0310 S2 头插容器投影〕；`showable()` 门＝`aart` 在∧Buttonpos 4×3 域内〔MetaData abpx maxVal=3/abpy maxVal=2＝ctor 12 格同形〕；学习门＝heroAbilList 项运行期等级>0〔E-0308 未学不上卡〕；隐藏位门＝`flags_20` bit5；**销售占格恒胜**〔任务令五·occupied 先放〕；同格首者胜〔`OrderTypeTable` 首次注册者胜同形承载〕；订单 id＝`aord`→`ORDER_TABLE` 348 条单源；订单形状＝`KNOWN_FLAG_SITES` 真字节旗标 bit1(0x2=POINT) 单源——`Some(true)`=点单 0x11/`Some(false)`=立即 0x10/未注册=`None` 结构化不派发〔vt+0x308 取值器域＝U-S7 沿留〕）＝**面③＝运行期投影**＝`world_state.rs` `UnitAbilityFace{id,level,hidden}`＋`unit_abilities_face`（spell_abilities 活记录现算·`script_units_face` 同窗口径）＋快照 `selected_unit_abilities`（`selected_unit_vitals` 同窗供域先例）＋`world_entry` 链 `set_ability_db`/`ability_db`/`set_ability_profile`/`ability_profile` 供给面＝**面④＝bin 接线**＝`command_card.rs::bind` 通用化（销售格先行＋通用计划·**无销售能力不再早退**——能量圈/普通单位/英雄/建筑通用；返回 (bound, plan)）＋`append_icons` 计划条目图标（能力 `aart`/销售 `Art`·缺=DefaultButton 兜底链沿守 B4k）＋`install_ability_tables` 装载行＋`windowed.rs` 计划分发（Sell→既有购买链沿守；Ability→`run_command_ability`：点单武装待目标态→世界左键取点下发〔`mat4_inverse`+`camstate::unproject_ground`＝**显式产品推导非引擎转录**·引擎 unproject 核 FUN_6f3747f0/frustum 通道沿留〕·立即直发 `UnitOrder::Basic`〔0x10·订单 id 域 [+0x1c]＝E-0335 命令对象布局在档〕·形状未证=结构化不派发行；换选核符失效＝pending_order 携武装实体）＋热键计划分发（能力 `ahky` 直对/销售沿 cmd_tooltip 链〔E-0335 热键→12 卡槽热键域比对语义的产品面〕）＋`cmd_tooltip.rs` 能力面（`CommandTipData.ability_profile` 八族并档＋`ability_tip_text`〔Name/Tip 级 0/Ubertip 级 0/Hotkey·TRIGSTR 展开沿守〕＋`build_ability_tip_frame` 帧形同源·费用格=零〔能力法力成本行绑定体未转录＝沿留〕）＝**DotA 真档验收（能量圈任务令主形）**＝ncop abilList 真档 **9 能力**（地图包 `Units\UnitAbilities.slk` ncop 行 `A14J,Asud,A0K5,A14C,A14D,A0HU,A0HX,A04R,Avul`——**首探针勘正**＝初始误读安装带提取件单格得 `Avul` 单值·地图包行真档复读勘正）→按钮域**五钮上卡**（Profile 真档：A14D Pickup Items=BTNLoad (0,2)·A14C Drop Items=BTNUnLoad (1,2)·A0K5 Disassemble=BTNEngineeringUpgrade (2,2)·A0HU Leaver Freeze=BTNPendantOfMana (3,1)·A0HX Leaver Unfreeze=BTNPendantOfEnergy (3,2)；Hotkey A/D/B/Z/U；订单 creepdevour=0xD0117/creepanimatedead=0xD0116/charm=0xD0265/thunderbolt=0xD007F/thunderclap=0xD0080）＋无按钮域四项零钮（A14J CoP Mana Degen/Asud Sell Units〔有 Art 无 Buttonpos〕/A04R Marker/Avul Invulnerable）＋**dota_lane 世界链六钮**（＋脚本运行期新增 A141 市区固守 Glyph=BTNGlyph (3,0)/Hotkey F/Order coldarrows=0xD0114＝**RuntimeAdded 源贯通**〔脚本动态添加能力〕）；酒馆 n008 售表 12 项恒胜（售表占满十二格→通用段零钮＝任务令五）＋通用段数据面单钮 Ane2 Select Unit (0,0)（无销售占格时·真档）；**内置命令如实**＝move/stop/hold/attack/patrol 按钮面＝引擎常量域（Common/种族能力 txt 全带无 Art/Buttonpos 节＝真档缺席读数）零伪造登记沿留＝**验证**＝新套件 `crates/war3/tests/dota_cmdbar_cards_r655.rs` **10/10**（覆盖带语义〔AHtb 双档互异/AHtc 安装回落/A06M 覆盖带胜/Adef targs 级列·dims 行列语义钉〕＋按钮域真值钉〔Adef/AHtc/Avul/AInv/AIat〕＋订单 id/形状钉〔KNOWN_FLAG_SITES 单源〕＋Ubertip 级拆＋hfoo Adef 单钮＋ncop 五钮真集＋Hmbr 学习门/四钮格位 8/9/10/11/热键 T/C/None/V〔AHav=V DotA 覆写真档〕/订单 0xD007F/0xD0080/None/0xD0076/销售占格恒胜＋运行期新增 AIbk blink=0xD022D＋dota_lane 能量圈六钮世界链＋酒馆售表恒胜·Ane2 数据面）＋同域回归**十五套件 126/126 全绿**（cmdbar_sell_art_r532 3/dota_cmdbar_interact_r650 9/battle_hud_selinfo_e0333 13/hud_selection_state_e0333 3/objdb_e0229 4/world_state_e0212_e0229_e0231 5/battle_hud_e0333 30/e0333m 16/e0333n 9/cmdbar_assembly_r467 4/emit_chain_r517 5/emit_core_r519 5/emit3_r525 4/portrait_face_r654 12/hud_console_layout 5〔TMP 子目录配方〕）＋isolated-target check 绿（主 target LNK1104＝rust-analyzer-proc-macro-srv 锁 document_features.dll＝环境类阻塞如实·isolated CARGO_TARGET_DIR 配方）＋rustfmt 触及件 CLEAN＋game_hud.rs（CRLF 档）/world_build.rs 行尾保真字节手术复原重插〔rustfmt 全树递归事故＝foreign 13 件 checkout 复原·本窗件保留〕＝账目＝crates/war3/src/{lib,objdb,objability,game_hud,game_hud/cmdbar_cards,world_state,world_entry,world_entry/script}.rs＋bin game_client/{command_card,windowed,world_build,cmd_tooltip}.rs＋tests/dota_cmdbar_cards_r655.rs＋docs/evidence/e0333.md（消费注记二十九·LF 尾追加）＋docs/EVIDENCE.md（E-0333 行开发列迁 CONSOLE-LAYOUT-W 段〔承载注记二十六在档〕＋尾加 CMD-CARD-W消费（R655）/增补列尾加注记二十九（12-22）·恰一行差两格差·CR 总数守恒）＋docs/tracks/tr-battle.md（前沿 R655 置顶·动态锚第一条前沿行〔R654 行〕1:1 前插）＋battle-parity-ledger.md（R655 节·LF 尾追加）＋任务记录 dota-cmdbar-cards-20261222.md（工作树形）＝他窗在途件（menu_sale.rs+dota-menu-sale-20261222.md 未跟踪）零触碰零卷入＝**沿留**＝①订单形状未注册族（DotA 英雄技能 0xD0080 等＝vt+0x308 取值器域·U-S7 沿留——取证后即通派发）②内置命令按钮面（move/stop/hold/attack/patrol/build/学习面板/取消＝订单 id/旗标已入库〔KNOWN_FLAG_SITES〕·按钮 Art/位置/热键＝引擎常量域取证〔按钮内容写边四消费体 own-body/RegisterButtons 站 a7 串域〕）③能力枚举主链真值序（R423 沿留①承·本面数据面等价承载）④Profile 多档叠加真值装载序＋alias→code 回落序⑤能力域 war3map.w3a 修改面（E-0310 装载链域）⑥技能菜单/物品栏交互/目标单位型订单（0x12–0x15）/目标选择光标域＝登记沿留不落＝调度检索锚：台账 R655 节「通用命令卡生成及显示系统消费落码就此收口」句核落库＝提交后收班
## R656（2026-12-22）MINIMAP-CONTENT-W 写码窗＝小地图动态内容供给消费落码（任务书直派·纯消费零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零新 E-ID 零 unicorn/执行台；全量未跑〔多窗口令〕；号位：R655 占〔CMD-CARD-W 87556423c 先落库〕＝改取 R656；套件件名沿改号前快照 r655 不改＝㉙ 同例）＝**小地图动态内容供给就此收口**＝①单源迁出＝`render::team_colors::script_unit_team_index`（自 world_scene 私有式迁出——E-0318 U6 显式色优先→E-0264 增补④ `FUN_6f324c90` no-game 臂 owner 推导；world_scene 改单行委托行为逐位同值）＝②内容供给模型＝新件 `game_hud/minimap/content.rs`：组点 16 组计数域（E-0333 Draw `[+0x2e4]`/组色 `+0x23c+4g` 同域投影）＋中立域（E-0327 owner≥0xc）＋英雄/建筑标记位（E-0308 记录域/objdb isbldg 缓存）＋可见性门（**E-0259 事实④ `FUN_6f76d270` 记录 bit0 语义**：雾关臂 FogDisabled/查询 `FUN_6f1c3010==4` Visible/否则 Hidden{state}/网格缺席 GridAbsent——查询单源 `FogOfWarGrid::query_world_state` B4.1）＋视口覆盖框（`viewport_coverage`＝`transform_ctx::poly_vertices` 8 角点 min/max＝Draw 消费面；**实跑勘正两笔**＝矩阵约定走引擎域原像〔perspective_e0295 D3D z 域 m33=1 近路门；GL 适配形 m33=0 远路角点爆量＝域失配〕＋框=近远两深平面角点并集远平面主导〔首版「远距覆盖更宽」期望误设：同 far 两框宽近同 5118.19 实测；Draw 地图域裁剪环＝语义沿留〕）＋地图信号（`WorldEntryChain::minimap_ping_ring`＝`PingMinimap`/`Ex` 16 槽环现读·缺省色未证=None 结构化缺席）＝③链级读面＝`world_entry.rs` 四只读面（`minimap_fog_state_at`/`minimap_fog_grid`/`minimap_ping_ring`/`script_hero_handles`）＝④bin 组装＝新件 `bin/game_client/minimap_content.rs`（组色表懒装载＝语料 `ReplaceableTextures\TeamColor\TeamColor%02u.blp` 16 档中心像素解码〔E-0264 面③ 语料钉值路径；`[+0x23c]` 引擎写方未证＝显式输入承载不冒充采样链；任一失败=整体缺席结构化记录〕＋isbldg 缓存解析＋真实世界状态→ContentPlan→变化才打印 `MINIMAP-CONTENT` 行）＋`windowed.rs` 帧接线（append_map 块后·16 行增量）＝**矩阵供给缺口维持（R652 需求①③复核确认零在档）**＝`FUN_6f1a8330` 体未转录/三 ctx 突变站未读/`+0x168..+0x174` 来源未证⇒`M(+0x750)`/`M(+0x72c)` 运行时结构性缺席——**屏上像素发射结构化不发射**（不造估算比例映射；`matrix_supply_present=false`＋行 `matrix=absent` 如实；数据面就绪·映射闭合后注入即落像素）＝**验证**＝新套件 `tests/hud_minimap_content_r656.rs`（t01 色索引单源向量/t02 中立域/t03-t04 可见性门 fixture〔零写缺省真值=MASKED 实跑勘正〕/t05 组色语料 16 档机械解码/t06 真实 DotA 车道〔dota_lane 台架真脚本 config+main+SPO 首波 30 单位读数〕/t07 覆盖框几何 fixture/t08 计划组装审计）＋同域回归六套件全绿（render_team_color_e0279 25/world_scene_owner_team_e0264 2/click_r351 5/normbox_r469 8/runtime_r652 6/e0333b 12）＋lib/bin check 绿〔两 warning 均他窗在途件 world_build/cmd_tooltip 非本窗面；LNK1104 收敛配方＝陈旧 proc-macro dll 定点删除换新链〕＋触及件 rustfmt CLEAN＝**沿留**＝矩阵真实供给（R652 需求原样）/车道迷雾写核零生产写方（`FUN_6f233e90` 未接线＝零写网格全体 Hidden 如实·接上即自动出点模型零改动）/`[+0x23c]` 引擎写方/点几何与 pass2 非地面分类/迷雾罩层雾色域九键语义/小地图功能按钮/真车道英雄行（main/SPO 期无英雄创建=真图读数）＝详 `.zcode/plans/minimap-content-20261222.md`＝调度检索锚：台账 R656 节「小地图动态内容供给就此收口」句核落库＝提交后收班
## R657（2026-12-23）HUDVP-AUDIT-W 审计窗＝对局 HUD 与世界视口验收收口审计（任务书直派·纯审计零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零新 E-ID 零行为码改动；全量未跑〔多窗口令〕；号位 R657 现读零占用核）＝**对局 HUD 与世界视口验收收口审计就此闭合**＝①锚链位型复算＝S6.56 站表 wf(+0x3bc) 两锚站 0x6f34a762/0x6f34a78c x 偏移均 0.0 ⇒ 横向全幅（UI [0,0.8]→归一 [0,1]）·纵向 0.13/0.6..0.58/0.6；`world_viewport()`（anchor_point＋WF_ANCHOR_Y_BITS/0xbca3d70a＋UI_SPACE_W/H＋viewport_quad）×`viewport_station` 逐边 cvtt 截断（E-0268 H）复算五尺寸＝800×600→y[20,471)/720→[24,565)/768→[26,602)/1080→[36,847)/1440→[48,1129) 逐项相符＝②视口不漂移＝encode_impl 地形（含水）/世界模型（含粒子）/叠层 GPU 三 pass 同矩形·清屏与 HUD 与独立模型全幅·`index_count==0` ModelEmpty 拒与叠层空提交不进 GPU pass 两契约在位＝③拾取同域＝local_cursor/client_view_proj/pick_script_unit_at/unproject_ground 单链三调用点同形＝**任务书向量差审计（不改）**＝「800×600 世界横向 x=200 宽 400」与站表矛盾＝裁定为 viewport_station 半屏像素化单元向量（x1=0.25..0.75→px 200 宽 400）误作世界帧范围＝改横向裁剪即无证据伪造＝零码改动＝**验证（定向；全量未跑〔多窗口令〕）**＝cargo check -p war3 --lib/--bin game_client 绿（12 条既有告警）＋定向十九套件 154 测 0 红（viewport_station 3/render_frame3d 14〔含 WARP 四皮肤逐行世界帧测试〕/hud_console_layout 6/hud_console_tex 5/click_r351 5/normbox_r469 8/runtime_r652 6/content_r656 8/world_pick 3/mouse_pan 6/game_hud_e0209 8/e0333 30/e0333b 12/selstate 3/selinfo 13/portrait_face_r654 12/e0333m 16/e0333n 9/bin game_camera 1）＋headless 60 帧短跑（--headless --open-gate --frames 60 --datadir testdata/WarcraftIIIFrozenThrone --map "testdata/DotA v6.83d.w3x"）＝exit 0·aspect=1.7738·presented=1·live_violations=0·exit=budget-frames＝**跨窗移交（不代修）**＝bin world_build::dota_menu_play_submits_twelve_taverns_to_the_scene 红（command_card.rs:293 `assert_eq!(bound,0)` 实 6）＝R655 CMD-CARD-W 87556423c `bind` 通用化后开局快照即绑六格·其验证清单未重跑 bin 测试＝归 CMD-CARD-W 域裁决＝**验收层级**＝ACCEPTANCE「对局 HUD」L1 格改「部分（基础 HUD＋世界视口 L1 定向绿〔12-23 R657 审计窗〕；其余 HUD 面 L1 未全跑〔多窗令〕）」·L2/L3/L4/C6 缺失＝裁决维持「未通过」不宣称原版一致性通过＝详 `.zcode/plans/hudvp-audit-20261223.md`＋docs/evidence/e0333.md 消费注记三十二＋docs/evidence/e0268.md 世界视口消费对账节＝调度检索锚：台账 R657 节「对局 HUD 与世界视口验收收口审计就此闭合」句核落库＝提交后收班
## R658（2026-12-23）P2-SALE-CLOSE-W 写码窗＝英雄创建·酒馆售卖·购买·命令卡 P2 子面收口（任务书直派·纯消费零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零新 E-ID 零生产行为码改动；全量未跑〔多窗口令〕；取号 R658 现读台账末节 R657 零占用）＝**P2 子面从「局部实现已落码」推进到「L1 定向绿·可独立验收」**＝①收口审计四链（e0256 消费注记十三/e0308 消费注记四/e0333 消费注记）＝英雄创建→HUD 投影（`setup.rs`→`from_setup`→`create_unit_world`→`selected_unit_attrs`）·酒馆销售→购买→资源门→库存→选中→订单执行（`cmd_sale::submit`→`purchase_for_entity_gated`→`execute_purchase` 站序→`post_sale_sell_stock`→`emit_sell_unit` 0x8030d→DotA 三触发器真求值）·命令卡价格/热键/tooltip/费用格/购买后刷新（`cmd_prices`→`unit_cost_from_table`→`build_tip_frame`→`bind` 重绑）·三入口同一生产路径（windowed 点击/热键同走 `cmd_sale::submit`；headless 测试同链；域层 harness 同漏斗）＝②测试两件（仅 tests/ 两文件）＝`dota_sale_entry_e0256` 8→10（`repeat_purchase_has_no_dedup_or_stock_gate_in_purchase_core`＝足价重复提交两次各走完整站序·扣款恰 2×单价·库存 1→0→−1·售罄旗保持〔PostSale 只置不清〕·armed 不重臂；`add_unit_to_stock_restores_sold_out_slot_for_next_sale`＝售罄槽原生桥再上架·清售罄位/cancel/`|1−1|<2e-7` 不重臂·恢复后再购照常）＋`dota_buy_hero_e0328` 265 行旧「选集为空」期望勘正（缺口 C 时代旧期望·R529 2026-12-18 创建期可选旗供给后 main `ClearSelection`+`SelectUnitAdd` 已入本地槽选表＝`dota_initial_selection_e0328` 翻面钉值·改钉 `selection_from_script`+逐帧恒等＝出售处理不自动选中·套件 7/1ign 翻绿）＝③L1 定向 16 套件 0 红（sale_entry 10/buy_hero 7·1ign/hero_setup 2/purchase 4/gold_branch 2/sale_hero_hud 1/interact_r650 11/cards_r655 10/sell_art 3/tavern_select 5/initial_selection 4/tavern_world 4·1ign/lane_spawn 3/castshop 5·1ign/firstattack 5·1ign/killsettle 4/deathflag 4＋bin cmd_tooltip 5/cmd_prices 4/menu_sale 1/stock_defaults 1）＋`cargo check -p war3 --lib --bin game_client` 绿（既有 warning）＋headless 双槽（`--headless --frames 60 --datadir testdata/WarcraftIIIFrozenThrone --map "testdata/DotA v6.83d.w3x"`）exit=0×2（`HERO-SETUP rows=185`·`HERO-MISC installed max_hero_level=25`·`GATE-CLOSED` 如实不伪造）＝④沿留如实不建模四项＝单位侧库存预检门（购买核 0x6f407f90 无库存站＝dump 转录面·按钮使能域证据未登记）／补货计时器到点自动回填循环（计时器原语本体未转录＝U-I15）／开局酒馆库存初始化体（`Sellunits`→`+0xCC` 灌槽引擎站未登记）／引擎购买后自动选中新英雄（未证＝现状钉值）＝**跨窗移交（不代修）**＝bin `dota_menu_play_submits_twelve_taverns_to_the_scene` 红（R655 谱系·R657 已移交·world_build.rs 并行窗在途档 file 级暂存会卷入其 WIP）＋bin `top_hud_dota_play` 红（`GATE-FAILED station=f3-record-stream`＝并行窗在途 world_build.rs 门站改写 WIP·诊断串仅存 WIP〔HEAD=f3-chain〕·stash 实证非本刀引入）＝**子面终态声明＝L1 定向绿·L2/L3/L4 未跑·裁决维持未通过（ACCEPTANCE 口径）**＝任务记录 `.zcode/plans/dota-p2-sale-hero-close-20261223.md`；下一刀＝酒馆按钮使能/售罄禁用域取证（「库存不足」L0 前置）／补货计时器原语与到点回填（U-I15）／开局库存初始化体／QP1 登记链收口（`0x6f0427f0` 展开）
## R659（2026-12-23）P2-SALE-CLOSE2-W 同窗续刀＝酒馆售表生产登记面全量钉值（纯测试零生产行为码改动 零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零新 E-ID；全量未跑〔多窗口令〕；取号 R659 现读台账末节 R658 零占用；班中基点前移 18eda89d8→59497c291＝并行窗 worldstart 收口落库·零共享档交集）＝**收口窗广度缺口补面**＝R658 报告「酒馆销售绑定」面 `dota_menu_sale_from_cursor` 只对拍首馆首记录·余十一馆生产登记内容无钉值＋headless 读数 `SELL-TABLE bands=18 sections_registered=38` 显示登记面覆盖超十二馆（地图另含非酒馆 Sellunits 单位）＝新套件 `dota_tavern_sell_tables_e0323`（2/2）＝①`register_sell_tables_matches_e0323_twelve_taverns`＝生产登记面 `WorldEntryChain::register_sell_tables`（DOTA-CMDBAR2-W 单一源）在真实车道登记后十二酒馆逐馆 `sell_ability_for_entity` 售表逐项等于 E-0323 OPENING-A 事实 B 摘要清单（馆 id 与清单自摘要逐行解析不硬编码；TAVERN 十二行 --nocapture 读数与摘要逐字相等）＋重登记幂等（覆盖形表不变·登记数 38 恒等）＝②`circle_of_power_has_no_sell_table_and_purchase_is_none`＝能量圈 `ncop` 无 `Sellunits` 行不登记售表·`purchase_for_entity` 返 None＝**边界如实**＝非酒馆 Sellunits 单位 26 笔登记不在 E-0323 权威面内不猜不钉（套件头登记）＋装载序只合并 Func 半边（`Sellunits` 载体；Strings/Art 面归 bin 站声明与 r532/menu_sale 活性行为面）＝同域回归 sale_entry 10/10·menu_sale 1/1·rustfmt 过＝任务记录 `.zcode/plans/dota-p2-sale-hero-close-20261223.md`「追加」节；下一刀沿 R658（按钮使能域取证/U-I15 补货计时器/开局库存初始化体/QP1 登记链）
## R660（2026-12-23）P2-CARD-W 写码窗＝开局命令卡与十二酒馆换选回归（任务书直派·纯消费零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零新 E-ID；全量未跑〔多窗口令〕；号位 R660 现读台账末节 R659 零占用核）＝**R657/R658 跨窗移交裁决就此收口**＝bin `world_build::dota_menu_play_submits_twelve_taverns_to_the_scene` 开局断言红（command_card.rs check_tavern_cards `assert_eq!(bound,0)` 实 6）定谳＝**旧断言失效·非绑定污染**＝①链路跟读＝world_build 开局快照→selected_face（selection 首实体→script_units 行）→bind（销售格先行·ncop 无 Sellunits 跳过→plan_generic_cells 通用计划）→HudRuntime::bind_command_cells（先清十二格再绑＝FUN_6f38f300 契约·空选返 0）＝六格来自通用计划真档读数＝②真档独立复核（本窗探针 .local/p2-card-w/probe_ncop_cells.py 复用 probe_e0130_mpq_effective.Arch·地图包＝生效档）＝ncop abilList 九能力 `A14J,Asud,A0K5,A14C,A14D,A0HU,A0HX,A04R,Avul`（「只有 Avul」旧注＝安装带提取件单格误读·R655 已勘正·本窗修 bind 注释）＋按钮域六钮全地图包 Campaign 档（安装带零冲突）＝A141 BTNGlyph (3,0) F coldarrows 0xD0114（RuntimeAdded＝脚本运行期新增）＋A0HU BTNPendantOfMana (3,1) Z thunderbolt 0xD007F＋A14D BTNLoad (0,2) A creepdevour 0xD0117＋A14C BTNUnLoad (1,2) D creepanimatedead 0xD0116＋A0K5 BTNEngineeringUpgrade (2,2) B charm 0xD0265＋A0HX BTNPendantOfEnergy (3,2) U thunderclap 0xD0080（五者 UnitAbilList）＋A14J/A04R/Avul 仅 Name、Asud 仅 Art 无按钮位＝零钮＋订单 id＝ORDER_TABLE E-0310 单源＝③check_tavern_cards 勘正＝开局面两合法入口态分支钉值（非把 0 改 6 了事）＝①无选择态（menu_sale.rs:62 清选入口＝任务「无选择」状态）bound=0/plan 空/绑定命中全 None②开局选中态（world_build 快照）＝obj_id=ncop＋六钮逐格（格/id/源/订单/热键/aart 全钉·期望全自语料直读非实现输出）＋图标发射 6/6 真图标（alpha 非零尺寸>1）＋格中心命中＝格号＋未覆盖格零绑定＝④逐馆增残格检查＝售表未覆盖格 bindings+hits 全 None（12 馆 112 条目逐馆既有对拍沿守；旧格清理＋通用空余格零钮真档读数＝酒馆 Ane2 (0,0) 恒被售表格 0 占用、Asud 无按钮位、Avul 无图标）＋清选尾增 selection_view 残绑定/残命中检查＝**验证**＝bin 全目标 **29/29**（含主测 1/1＋menu_sale 双槽 1/1＋top_hud_dota_play 1/1〔R658 报红面随 59497c291 worldstart 收口翻绿·R657 移交面闭合〕）＋定向套件 dota_cmdbar_cards_r655 10/10·dota_cmdbar_interact_r650 11/11·dota_tavern_sell_tables_e0323 2/2·dota_initial_selection_e0328 4/4·cmdbar_sell_art_r532 3/3＋cargo check -p war3 --lib/--bin game_client 绿（既有 warning）＋触及件 rustfmt CLEAN＝**环境注记**＝cmdbar_sell_art_r532 临时容器写盘 code 5＝TEMP 正斜杠形触发·反斜杠形（R658 配方 `D:\...`）即绿＝环境类非行为如实登记＝**账目**＝crates/war3/src/bin/game_client/command_card.rs（单件·check_tavern_cards 勘正＋bind 注释勘正）＋.zcode/plans/p2-card-w.md（任务记录）＋docs/evidence/e0333.md（消费注记三十三·LF 尾追加）＋docs/tracks/tr-battle.md（R660 流水行前插＋前沿行替换）＋本台账（R660 节·LF 尾追加）＝**沿留**＝能力枚举主链真值序（R423①）/内置命令按钮面（引擎常量域）/订单形状未注册族（U-S7）承原样·非酒馆 Sellunits 26 笔登记维持不猜不钉（R659 套件头边界）＝下一刀沿 R659（按钮使能域取证/U-I15 补货计时器/开局库存初始化体/QP1 登记链）＝调度检索锚：台账 R660 节「开局命令卡与十二酒馆换选回归就此收口」句核落库＝提交后收班
## R661（2026-12-23）P2-SCRIPT-W 测试修复窗＝world_entry_script_e0231 两例前存失败独立裁决与修复（任务书直派·纯测试零生产行为码改动 零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零新 E-ID；全量未跑〔多窗口令〕；号位 R661 现读台账末节 R660 零占用核＝git log --all/tr-battle/证据档三处 R661 零命中）＝natural-map-start-chain-20261223 未决项6「world_entry_script_e0231 两前存失败的归属窗口处理」就此闭合＝**例1 `script_selection_reaches_hud_from_the_correct_store_and_player`（EntityId 2147483648 vs 0）定谳＝测试仍锚「跨仓同号」旧构造×产品 ID 域分离**＝26a5e633b（2026-12-17 DOTA-TAVERN-MENU-RETURN-W）引入 `EntityStore::for_script_units()`（id_base=1<<31·index_of 统一换算＝脚本单位与地图预放置实例共用场景选集而不相交产品 ID＝**正确产品面不回退**·任务书禁为造同号恢复冲突）＝84722c835 选集同步刀所写测试靠两仓双 0 基撞号构造「跨仓误取可见性」被分离结构性失效＝改锚三件＝①域钉值（first=1<<31＝for_script_units 基+局部序号 0/second=(1<<31)+1/other=0＝普通仓 0 基/assert_ne 同局部序号异实体）②HUD 查找次序双向钉（`game_hud::world_data` 解析序＝宿主数值 ID 入口先查前置 doo 仓→miss 落脚本活性集·`selection_from_script` 只查脚本：克隆快照 selection=[other] 走 placed 路径得 u901/unit=None/vitals=None·脚本域 id 带同一 decoy 落脚本路径得 u001/Some(first)/vitals 在场＝任何按局部序号误投影进普通仓的跨仓误取必命中 u901〔owner 0/handle 101〕被抓）③换选差分改走真实两域实体（diff removed=[other]/added=[first.entity]＝placed 域 0→脚本域 1<<31 真换选）＝**第二潜面浮出＝加选拒断言「拒绝加选保留宿主选集」（原测试首败未及此行·collision 时代全绿面）＝R525（b9db7b9b2 2026-12-21）创建期可选旗供给 `flags_20|=2`（产品显式缺省承载·R529 定谳④勘正＝引擎创建链尾站 FUN_6f6608c0(unit,1) 零写站 no-op＝「缺省 0 被拒」面退役）**＝拒负例改经 SetSelectable 产品面（`set_unit_selectable(second,false)`）显式承载·拒后恢复+slot0 错玩家注入（select_unit(0,…)）×choose_first×计时回调换选×生命更新 selected_vitals_changed×RemoveUnit 清选×清选负例×终局槽位断言（selected_units(0)==[second.handle]/selected_units(1) 空＝ClearSelection 只清本地玩家槽）全保＝**例2 `bin_script_lane_double_run`（words 45222→观测 46870）定谳＝252e43467（2026-12-17「接通悬崖主体、HUD 上栏与 JASS 实参转换」）K⑥ 实参位扩面漏更本测试钉**＝该窗已更新 game_client_script.rs 同源钉（69588→71758=+1085×2/70658→72986=+1164×2）漏 world_entry_script_e0231（symbols=2241/notes=670 不变＝函数/记录面零变化）＝words 变更来源穷举（b93351948..HEAD 触及编译器仅 3 笔）：e48f76ebf alloc 256 位图耗尽结构化拒（本语料编译成功＝未触字数中性）＋顶层 constant function 跳过（语料出现数=0 探针机械数）/dc74e6b8f 拆三子模块纯搬家/252e43467 唯一发射变更＝**全账 46870=45222+2×826−2×2**＝探针（临时件 crates/war3/tests/p2sw_words_probe.rs·跑后已删）复刻 bin 精确语料（`boot::load_script_unit(war3.mpq+BootyBay.w3m)` 同一装载核·chain_hash=0x7f53602d 同 §6 冒烟钉＝语料身份未变·common=113,082/blizzard=296,643/map=21,075 字节）双编译器 `#[path]` 对拍（现编译器 vs `git show b93351948:` 提取件）：旧编译器同语料现编译=45222（基直证）·旧 0x17 计数=0·新 46870·操作码直方图差**仅两族**＝0x17: 0→826（实参位 NodeCast FUN_6f7e9510 每条 2 字=+1652）＋0x25: 94→92（两处负整字面量 real 实参走 K⑥ `parse_rhs_expr(Some(KIND_REAL))` 折叠：旧形 0x0c(b=4)+0x25 两条→单条 0x0c(b=5) 每处−2 字=−4·首个分歧指令下标 5588＝0x0c b4→b5 直观印证）＝断言链绿（直方图差恰两族＋0x17 增量恰 826＋0x25 减量恰 2＋总账恒等 45222+1652−4=46870）＝**验证**＝`cargo test -p war3 --test world_entry_script_e0231` **10/10**（0 failed/0 ignored·含两修复例＋8 例零回归）＋world_entry_e0231 10/10＋chain_live_e0231 10/10＋game_client_script 7/7（生效链 71758/Plunder 72986 同源钉全绿）＋jass_compiler_e0211 43/43（WAR3_REQUIRE_DOTA_CORPUS=1）＋`cargo check -p war3 --test world_entry_script_e0231` 零错误＋rustfmt --edition 2021 触及单件 CLEAN＝环境注记＝TEMP=TMP 反斜杠形子目录 `D:\code\GameCode\war3rs\.local\p2-script-w\tmp`（正斜杠/根目录形 code 5 沿守）＝**账目**＝crates/war3/tests/world_entry_script_e0231.rs（单件·两例修复·产品文件全零触碰）＋.zcode/plans/p2-script-w.md（任务记录新件）＋docs/tracks/tr-battle.md（R661 流水行前插＋前沿行 1:1 替换）＋本台账（R661 节·LF 尾追加）＝EVIDENCE.md/e0 档零触碰（纯消费零新取证）＝**沿留**＝0x25 折叠面（负整字面量 real 实参 parse_rhs_expr 折叠）未单独立证（本窗直方图差＋分歧指令机械对拍承载·逐指令级对账归 252e43467/编译器属主窗）＋例1 例2 若后续证据推翻 R529 定谳④或域分离则随面重锚＋natural-map-start-chain 其余未决 5 项沿留原样＝下一入口沿本档前沿行（酒馆按钮使能域取证/小地图矩阵三路取证）＝调度检索锚：台账 R661 节「两例前存失败独立裁决与修复就此闭合」句核落库＝提交后收班

## R662（2026-12-24）DOTA-GAME-READY-E0342 纯取证窗＝本地对局开跑记录/走时门/槽写方（任务书直派·纯取证零写码零 crates 改动·REA 9 job 20+ 调用全收·零 War3.exe 启动/attach·零视觉判读·全量未跑〔多窗口令〕；号位 R662 现读占用核＝tr-battle/证据档/台账 R662 零命中）

- **目标**：追清本地对局如何从装载完成到首个 GameTick 并持续推进；范围＝0x1c GameReady 生产者/入队/分发与 0x4009007e/7f 因果、GameTick 注册与首触发/时钟三域/定时器门、槽位与 [player+0x270] 写方。
- **证据**：新登记 **E-0342**（部分证据）＝`docs/evidence/e0342.md`；摘要 `evidence/summaries/e0342-record-slots-gates.txt`（sha256 `61aa1165d7aefe8e1548bd3d7112c2c870ea5b7ffb6bdd4a2b315cff88587af8`，19,218 B，`--write`/`--check` 双跑同哈希）；解析 `evidence/parsers/probe_e0342_record_slots_gates.py`；raw 9 件（`out-20261224085402-…` … `out-20261224101711-…`，sha256 逐件在详情档）；job 9 件（`evidence/jobs/e0342*.json`）。在库复核 raw 5 件（`out-20261118181212-e0219g-pump-…`、`out-20261210083615-e0338c-…`、`out-20261116084011/084121/084210-e0231n*`）。
- **要点**：①分发：`FUN_6f30ade0` 尾 `FUN_6f307980→FUN_6f3098d0→FUN_6f307880`；`FUN_6f3098d0` case 0x1c 站 `0x6f30a43e..a46c` 构造调用 `FUN_6f2f7850`（栈 `0x4009007f` + `CNetEventGameReady` vftable + cb `FUN_6f310900` + 类键串 `0x6f987550`）；`FUN_6f2f7850→FUN_6f30ada0` 双接口；`FUN_6f310900` kind==1 → `FUN_6f312740(4)`，`FUN_6f310990` kind==1 → `FUN_6f312740(3)`；`FUN_6f30ff00` 走时门 `[env+0x278]<4` 退。②入队（接收侧）：`FUN_6f30bac0` 门 `[env+0x614]∈{2,3}`＋游标 `[env+0x628]/[env+0x62c]` 逐块 `[type][len u16][payload]`，0x1c→`FUN_6f2fdc90→FUN_6f30ba60→FUN_6f30b940`（`FUN_6f30fbb0` 装 `+0x8/+0xc/+0x14/+0x15` 的 0x18 节点）→`FUN_6f30b920→FUN_6f30ce40→FUN_6f30ceb0` 环形链+计数；0x1e/0x1f 信用补 `[env+0x225c]+=len`；`FUN_6f310f20`= `ade0(1)`→`bac0`→`ade0(1)`。③时钟：`FUN_6f3551a0` 注册/注销三键（callback `0x40090092/93/94`→`0x6f34d430/440/3d0`），callers＝`6f1c1f20`/`6f1c2a10`/`6f284b10`/`6f284c60`；`FUN_6f02efc0` 门 `[DAT_6fbb82bc+0x38]==0`，`FUN_6f02eef0` 门 `[+0x3c]==0`；`FUN_6f036e70/6f036fb0/6f036f10` 步进读 `[tim+0x4c]&1`/`[tim+0x48]`/`[tim+0x40]`；`FUN_6f02c790` 堆 ctor 写 `[+0x48]=*arg`、`[+0x40]=DAT_6fbb81d4`；首 GameTick 条件＝状态≥4 ∧ 预算 `[env+0x2250]≥0x19` ∧ 补给返回 1；三类时间域（帧 `param_1`/游戏 `[env+0x1c70]`/脚本定时器 `[族+0x48]` 与 `[+0x40]`）。④槽写方：`FUN_6f282510`（9B 记录读→`[+0x270]=0/1/2`、`+0x268/+0x26c/+0x264/+0x25c`）、`FUN_6f1ca1e0`（4 槽 `+0x268=4/+0x270=1` 初装）、`FUN_6f1c7fe0` 尾非活跃槽→2、`FUN_6f284b10/6f284c60` LEAVE→2、`FUN_6f2831b0` 步进 1→2；读面 `GetPlayerSlotState 0x6f1e3fe0`（引 E-0245）。
- **未决/阻塞**：①本地直进/菜单 Play 的 0x1c 记录最终写站（`[env+0x614]` 置 2/3 写方·流缓冲 `[env+0x628/0x62c]` 写方）未定位——`.text` 中 `push 0x1c` 相关仅 `0x6f30bd6d ∈ FUN_6f30bac0` 一处，产品仍默认停 `WorldInitialized`；②`[DAT_6fbb82bc+0x38/+0x3c]` 与 `DAT_6fbb81d4` 族钟写方未钉；③`[player+0x270]=2` 业务名 LEFT/AI 与 `FUN_6f1c9bb0` 写 `[+0x278]=-1` 跨结构域；④`FUN_6f306fd0/6f30b8c0` 静态 callers=[] 承载站；⑤本地单机无 0x1c 结论与 E-0231/0338 一致未变。
- **验证**：`python -I evidence/parsers/probe_e0342_record_slots_gates.py --write` → `WROTE ... sha256=61aa1165…af8`；再 `--check` → `CHECK OK` 同哈希；`python -I scripts/window_stage.py sentinel --fix` → clean；本班不跑全量测试/构建（多窗口令·纯文档+证据）。
- **账目**：`docs/evidence/e0342.md`（新）＋`evidence/raw/` 9 新件＋`evidence/jobs/` 9 新件＋`evidence/parsers/probe_e0342_record_slots_gates.py`＋`evidence/summaries/e0342-record-slots-gates.txt`＋`docs/EVIDENCE.md`（339→340 行+计数）＋`docs/tracks/tr-battle.md`（R662 流水行前插＋范围行＋前沿行）＋本台账 R662 节＋任务记录 `.zcode/plans/dota-game-ready-e0342-20261224.md`。

## R663（2026-12-25）DOTA-GAME-READY-E0342B 续取证窗＝本地两路入口启动/就绪/走时运行期实证＋定时器门域＋槽状态（任务书直派·纯取证零写码零 crates·REA 4 job 全收＋运行期只读采样 4 跑·零视觉判读·全量未跑〔多窗口令〕；号位 R663 现读占用核＝tr-battle/证据档/台账 R663 零命中）

- **目标**：闭合原版 1.27.0.52240 从菜单 Play 与直接进图到 PLAYING、首个 GameTick、持续走时与脚本定时器回调的生产端契约；逐项核对 0x10/0x1b/0x1c、0x40090081↔6f2847f0↔6f1c2330、0x4009007e/7f、6f3551a0 四站极性、env+0x614 与 6f30bac0 流门、0x6f310f20/6f310c80/6f310f50 信用环、TimerDomain、槽状态写方与 CGameWar3 玩家对象实测。
- **证据**：E-0342 增补 B（`docs/evidence/e0342.md` 增补 B 节，24,087 B 追加）；`docs/EVIDENCE.md` E-0342 行增补列 token「＋E-0342B续取证」；解析 `evidence/parsers/probe_e0342b_start_path_gates.py`（--write/--check 双跑同哈希 `17c9c780af514211960cac2bd1cc125d53f5906ae5a0b792bf1e8d99b2de73d8`，95,912 B）→ `evidence/summaries/e0342b-start-path-gates.txt`；REA raw 4 件（`out-20261225044840-job_e0342j_localpath-6n5j.json` sha `3e0cb7d9…d991`、`out-20261225051246-job_e0342k_sched-u45d.json` `23c49d50…0805`、`out-20261225052018-job_e0342l_more-ig3i.json` `fc3f52b0…423e`、`out-20261225053858-job_e0342m_net-nbnk.json` `4582cef5…0327`）；job 4 件（`evidence/jobs/e0342j-local-path-loadfile-ready.json` 等）；运行期 `evidence/experiments/e0342b-rt-menuplay-summary.md` ＋ 3 gz（`e0342b-rt-menuplay-playing-samples.json.gz`/`transition.jsonl.gz`/`dense.jsonl.gz`）；轨道 `docs/tracks/tr-battle.md` 前沿行 1:1 替换＋流水行前插；本台账 R663 节；任务记录 `.zcode/plans/dota-game-ready-e0342b-20261225.md`。
- **运行期口径**：AGENTS.md 2026-11-13 15:58 用户令——隔离副本 `.local/e0342b/inst`（War3.exe/Game.dll 哈希对合、移除 version.dll+dz_w3_plugin.dll）、`-window -opengl`、窗口 y=-30000 全程离屏、只读原语（Toolhelp/OpenProcess(VM_READ|QUERY)/ReadProcessMemory/PostMessage）、零注入/零写/零挂起、外部 taskkill 收进程；探针源码留 `.local/e0342b/` 不入仓。主目录 testdata 未动。
- **核心读数**：①真实 DotA 菜单 Play（槽 0）4 跑：`env+0x278` Skirmish=1→装载屏=3→关屏瞬间=4(PLAYING)；`env+0x614` 全程=0（24k+ 样本）、`env+0x610`=0、`tag=POOL(0x4c4f4f50)`；PLAYING 后 `env+0x1c70` ~1000ms/s 增、`0x2250` 1..24 巡、`0x2258`≈103、`0x225c` 94..110；`[mgr+0x38]=[mgr+0x3c]=0`（门开）；`DAT_6fbb82d4`=0x43958000(299.0f)；队列只捕 type 31(0x1f, len2/45) 与 26/27(0x1a/0x1b len4)，未捕 type 28(0x1c)。②`6f3551a0` 四站 asm 极性：`6f284b10/6f284c60` 前 `mov ecx,1`=注册支；`6f1c1f20/6f1c2a10` 前 `xor ecx,ecx`=注销支。③`6f2848d0` 成功尾注册 `0x4009007f→6f284c60`，失败尾 `6f30e9c0(slot)` abort。④`CGameWar3=[0x6fbe4238]` +0x54=16、+0x58 16 槽玩家对象（+0x264 色 0..11、+0x268 控制器 0/5、+0x270 0/1、+0x278 0/1）与 CNetSession 记录 `[env+8+slot*0x304+0x270]`（=0x278 偏移）同偏移异宿主。
- **未决（收窄）**：①0x1c 本地生产者：0x614 流路证否（本地恒 0），3→4 触发者只剩 `6f310900`（0x1c 回调）；1–2ms 队头未捕 0x1c，下一采证点＝SPACE 关屏瞬间 <100µs 队头轮询或 `6f30b8c0/6f306fd0` 调度 payload 定址；②`[mgr+0x38/+0x3c]` 写方（运行期=0 门开已测；静态只读站）；③`DAT_6fbb81d4` 与族 `[+0x48]` 推进方；④`[player+0x270]=2` 业务名；⑤`6f306fd0/6f30b8c0` 间接承载（注册站 6f30e540 装 5/0x18/0x19→6f30c8c0/6f30b8c0/6f306fd0，拆除站 6f30d640 同三槽；payload 类型未定）；⑥新增 `-loadfile` 运行期同表未采；⑦新增 `env+0x58` 非玩家表误读边界登记。
- **验证**：`cargo test -p war3 --test evidence_index_format` 6/6 passed（0 failed）；probe `--check` 同哈希；全量未跑（多窗口令）；零 REA isError 待补（4 job 21/21/17/20 调用，0 isError，1 条 `procedure_callers` invalid_request 已重投）；未启动安装源 War3.exe（仅隔离副本）、未 attach 安装源进程、零视觉判读、未建 worktree、未改行为代码。

## R664（2026-12-25）DOTA-GAME-READY-E0342C 续取证窗＝EvtSched 事件订阅/时间源/管理器门写方静态闭合＋三路入口运行期同表（任务书直派·纯取证零写码零 crates·REA 1 job 20/21 收齐〔procedure_assembly/procedure_callers 0x6f30c8c0 invalid_request=未定义区已零桥反汇编补齐〕·运行期隔离副本只读采样 3 路＋定时器堆节点 50 样本·零视觉判读·全量未跑〔多窗口令〕；号位 R664 现读占用核＝git log --all/tr-battle/证据档/台账 R664 零命中）

- **目标**：闭合原版 1.27.0.52240 本地对局从 Skirmish Play / `-loadfile` 到 PLAYING 的持续走时生产端：EvtSched 时钟回调安装/泵/事件槽、`env+0x278` 状态写方之外的走时门写方（`mgr+0x38/+0x3c`、`mgr+0x40/+0x44` 堆、`DAT_6fbb81d4` 值源、族 `+0x48` 首到期/重臂/回调序），以及 DotA/melee/`-loadfile` 三路运行期对照。
- **证据**：E-0342 增补 C（`docs/evidence/e0342.md` 增补 C 节）；`evidence/parsers/probe_e0342c_evtsched_runtime.py`（v1，`--write`/`--check` 双跑同哈希）→ `evidence/summaries/e0342c-evtsched-runtime.txt`；REA raw `evidence/raw/out-20261225090355-job_e0342r_evtsched-owsx.json`（sha `98e522567689ec7e12607228b2a2222090906b97e7fbf00da800cf1eb7a41d4a`）＋job `evidence/jobs/e0342r-evtsched-producers.json`；运行期 `evidence/experiments/e0342c-rt-menuplay-dota.jsonl.gz`（`d8dadca5…aeb`）／`e0342c-rt-menuplay-melee.jsonl.gz`（`29bd2e9b…3a1`）／`e0342c-rt-loadfile-melee.jsonl.gz`（`cdf44ff6…746`）／`e0342c-rt-timernodes.jsonl.gz`（定时器堆节点 50 样本，sha256 8401bce3be0540dbddd4e8253200ac9e1a2663e0cd1544c1d74a2b53db4c8841）。
- **核心读数**：①`6f057a90`（EvtSched 订阅注册壳）→`6f05b360` 节点 `{+8 fn,+0xc arg,+0x10 f32}`；`6f30e540` 三连注册 `(5,0x6f30c8c0,1.0f)/(0x18,0x6f30b8c0,1.0f)/(0x19,0x6f306fd0,0)`，`6f30d640` 三连拆除；`6f05d5d0`（EvtSched 泵）→唯一调用容器 `6f05df90`→`6f057210`→`6f027fb0` 启动体；`6f05ae90` 事件槽派发 EDX=槽 0..0x1c（21 站全表）。②时钟 thunk `0x6f30c8c0` → `6f154d40`（`[0x6fbdabec]` 非 0 走 QPC×`[0x6fbdabf0]`，否则 `GetTickCount`）→`6f30ff00`。③`mgr+0x38/+0x3c` 写方＝`6f030b10`（清）／`6f030d30`（置）／`6f030ae0`（清 3c）；`mgr+0x40/+0x44`＝两枚 0x54 堆对象（`6f02c790` ctor：`+0x40=now/+0x48=300.0f/+0x4c bit12`）；`6f031ce0` 初装。④运行期三路（DotA 菜单 Play／melee 菜单 Play／`-loadfile` 直进）均为 `env+0x278` 0→1→3→4、`env+0x614/0x610=0`、`tag=POOL`、`mgr+0x38/0x3c=0`、`DAT_6fbb81d4=0`；PLAYING 后 `env+0x1c70` 约 1000 游戏 ms/秒、`env+0x2250` 1..32、`0x225c` 信用 0..125、`env+0x2258` EMA；`heap+0x40` 与 `heap+0x48=300.0f` 现场值持续推进、`heap+0x44` 纪元计数=0；定时器堆节点 `due/timeout/flags(+0x10)/seq(+0x14)/cb(+0x18)` 实测（0.02/0.03/0.1/0.5/2.935 等周期，`0x20001/0x30000` 旗，同节点跨样本 due 递增＝周期重臂）。⑤`0x1c` 队列记录：三路 PLAYING 后队头只见 type 31(0x1f) 与偶发 26/27(0x1a/0x1b)，仍未捕 type 28(0x1c)。未决：`0x1c` 入队者仍未定；`player+0x270=2` 名未定；`-loadfile` 状态直接 1→3→4 同表；`mgr+0x40/+0x44` 写方在运行期实测 `+0x44` 恒 0（待更细采点）。
- **验证**：parser `--write`/`--check` 双跑同哈希；`cargo test -p war3 --test evidence_index_format`；全量未跑（多窗口令）；运行期只读原语＋隔离副本＋窗口离屏（AGENTS.md 2026-11-13 15:58 用户令）；未启动安装源 War3.exe、未 attach 安装源进程、零视觉判读。

## R665（2026-12-26）DOTA-GAME-READY-E0342S 续取证窗＝E-0342 未决①–⑤收口（0x1c 生产端全链＋EvtSched payload 定型＋门写站可达性＋heap1 节点归属＋0x270/0x278 域）（任务书直派·纯取证零写码零 crates·REA 1 job 30 项〔5 叶子体 invalid_input 已零桥 capstone 补齐〕·运行期隔离副本只读采样 1 跑 8 样本·零视觉判读·全量未跑〔多窗口令〕；号位 R665 现读占用核＝git log --all/tr-battle/证据档/台账 R665 零命中）

- **目标**：按进度建议聚焦 P2 对局收口，逐项闭合 E-0342 增补 C 所列五条未决（①0x1c 入队者；②`mgr+0x3c` 置 1 站；③`heap1` melee/DotA 差异；④`[player+0x270]=2` 业务名与 `6f1c9bb0` 0x278 域；⑤`6f30b8c0/6f306fd0` 入队 payload 类型）。
- **证据**：E-0342 增补 D（`docs/evidence/e0342.md` 增补 D 节）；`docs/EVIDENCE.md` E-0342 行开发/增补 token 更新；`evidence/parsers/probe_e0342s_open_items.py`（v1，`--write`/`--check` 双跑同哈希 `10587f0341e36c67de44bda279030b30dc37eac00ec2b7f00066893383aa816a`，23,022 B）→ `evidence/summaries/e0342s-open-items-closure.txt`；REA job `evidence/jobs/e0342s-ready-producer-closure.json`（sha `dbf678eb…83f2`）+ raw `evidence/raw/out-20261226031739-e0342s-ready-producer-closure-bvth.json`（sha `3b6fa1c1…229d`）；运行期 `evidence/experiments/e0342s-rt-heap1-melee.jsonl.gz`（sha `fe2842de…d66e`）；任务记录 `.zcode/plans/dota-game-ready-e0342s-20261226.md`；轨道 `docs/tracks/tr-battle.md` 流水行前插＋前沿行替换。
- **核心读数**：①**0x1c 生产链闭**（未决①）：`FUN_6f850780` 为唯一 0x1c thunk（`push 0x1c`→`6f84c9a0`），唯一 caller=`6f859e60`（全员装载检查：遍历 `[client+0x11c]` 玩家链，全 `[rec+0x80]&1` 置位才 `6f850780(1)`+`6f85c620(client,7)`；callers `6f860d70`/`6f8620e0` NetClient 层）；`6f84c9a0`→`6f850ab0`（slot 0x18）→`6f0578d0`（线程事件投递）→`6f05b2b0`（队列项 +0xc=slot、+0x10=payload）→`6f05b1e0`/`6f05ae90`→`6f30b8c0`→`6f30b940(type=0x1c)`。非 `env+0x614` 流路；此前 1–2ms 采样未捕 type 28＝采样窗问题。②**payload 型**（未决⑤）：0x14B `{+0 tick(6f154d30), +4 type/arg, +8 data, +0xc len, +0x10 alloc}`（CDataStore vt+0x28 取值）；slot 0x18 `+4`=arg1（0x1c builder 唯一）；slot 0x19 `+4`=ECX，回调映射 `char+0x40`；两回调 `6f30b940(...,1)`，NONE tag 走丢弃。③**门写站**（未决②）：`6f030ae0/b10/d00/d30` 四叶体（`6f030d00` 置 `mgr+0x3c=1`+`mgr+0x44` 堆 +0x4c bit0、`[0x6fbc5fb0]+0xb4/+0x15c`；`6f030d30` 对称 +0x38）在 `.text` 全分支引用=0、全镜像 u32 引用=0 → 构建内死函数，不可达；ctor 清 0，两门恒 0 与运行期一致；增补 C2「`6f030ae0` 清 mgr+0x40 堆」笔误候选（实为 mgr+0x44 堆）。④**heap1**（未决③）：运行期 melee 8 样本 `c20=5` 实为 1-based 数组 4 活节点（due=timeout=2.935s、flags `0x30000×3/0x20000×1`、seq 3..6、同 owner 0x15021228，RTTI `.?AVCAgentTimerExtended@@`，前 3s 到期）；DotA c20=0 → melee 启动一次性 CAgentTimerExtended 定时器场景差异，非门/主时钟缺陷。⑤**0x270/0x278**（未决④）：`+0x270=GetPlayerSlotState`，2=`PLAYER_SLOT_STATE_LEFT`（common.j；AI 在 +0x268 控制器域；观察者/非参与槽复用 2）；`+0x278`=玩家在 `CGameWar3+0xa0` 的 16B 分桶数组下标（`6f1bf6b0` 归桶/`6f1c9bb0` 摘桶/`6f1c3390` 读），与 0x270 同宿主异字段、与 CNetSession 记录 `env+8+slot*0x304+0x270` 同偏移异宿主。未决①–⑤全闭；沿留：5 叶子体 REA invalid_input 以零桥 capstone 补证、未单点捕获 0x1c 运行期确认（静态唯一链已闭）。
- **验证**：`probe_e0342s_open_items.py --write/--check` 同哈希；`cargo test -p war3 --test evidence_index_format`（6 passed，0 failed）；全量未跑（多窗口令）；运行期只读原语＋隔离副本（`.local/e0342d/inst_melee`，窗口移出显示器）＋探针源码留外部工作区 `.local/e0342e/`；未访问安装源、零写内存/注入、零视觉判读。

## R666（2026-12-26）DOTA-GAME-READY-E0342T 续取证窗＝E-0342 剩余未决项收口（增补 B ③⑦ 闭＋增补 D ⑥ 五叶体覆盖缺口闭、0x1c 运行期单点捕获负观察）（纯取证零生产行为码零 crates 改动·REA 2 job 30 调用全收·运行期只读高频探针 2 轮·零视觉判读·全量未跑〔多窗口令〕；号位 R666 现读占用核＝git log --all/tr-battle/证据档/台账 R666 零命中）

- **目标**：处理 E-0342 剩余项——增补 B 未决③（`DAT_6fbb81d4` 钟与族 `[+0x48]` 推进方）、未决⑦（`6f1c3330` 宿主 CGameWar3 vs env+8）、增补 D 剩余⑥（五叶体 REA invalid_input、0x1c 运行期单点捕获）。
- **证据**：E-0342 增补 E（`docs/evidence/e0342.md` 增补 E 节）；`docs/EVIDENCE.md` E-0342 行增补 token「增补E（12-26）」＋开发列「增补E（R666）③⑦闭」；REA job `evidence/jobs/e0342t-remaining.json`/`e0342t-host.json`＋raw `evidence/raw/out-20261226034624-e0342t-remaining-95u1.json`/`out-20261226034657-e0342t-host-85no.json`；运行期 `evidence/experiments/e0342t-rt-record-queue-probe.jsonl.gz`/`e0342t-rt-ctx-probe.jsonl.gz`；解析器/摘要 `evidence/parsers/probe_e0342t_open_items.py`→`evidence/summaries/e0342t-open-items-closure.txt`（双跑同哈希 `11016999…47ea`）。
- **核心读数**：①**增补 B 未决③ 更正闭**：`0x6fb593bc`=0.1f（`cdcccc3d`）、`0x6fb59470`=eps（`95bf5635`）、`0x6fbb81d4`=BSS 0.0f、`0x6fbb82d4`=CRT 静态初始化 `6f001e20(edx=0x12b=299,ecx=0x6fbb82d4)→jmp 6f053b90` 写入 299.0f；皆只读常量池，无写指令、无「全局钟推进方」。`6f02c790` ctor：timer+0x40=0.0f、+0x48=`*param_1`（周期阈值）；步体 `6f036e70` 等按 caller delta 累加 +0x40，跨 +0x48 相减＋eps 吸附；`6f02efc0` callers（6f1c1f20/6f281330/6f2c3160）传 0.1f 定步；`6f02eef0` 接收 caller delta（6f34d3d0 传 `[edi+0x14]` 副本）以 299f 分块切分。②**增补 B 未决⑦ 闭**：`6f1c3330(ecx=obj,slot)=[obj+0x58+slot*4]`；wrapper `6f1c3390` callers 五处；`6f1e4160` 内 `6f1e4175 MOV ECX,[0x6fbe4238]`→`6f1e417c CALL 6f1c3390`；宿主=CGameWar3 全局 `[0x6fbe4238]`（6f2813e6/6f2c325e 写入；`6f1ca1e0` 初始化 +0x98/+0xa0 同形），非 env+8。③**增补 D 剩余⑥**：五叶体 `resolve_containing_procedure`=`not_in_procedure`、`inspect_native_instruction`=`undecodable`、`read_bytes` 完整（根因=Ghidra 过程表未纳入；capstone 字节复核）；运行期高频探针两轮（记录队列 619,200 轮/状态 2→0→1→3→4/类型集 `(1,1)(26,1)(27,1)(31,2)(31,1)` 无 28；ctx 快照 301,114 轮/3,771 指针跟随/hits=0）未捕获 0x1c，属非阻塞沿留（静态唯一链已闭）。
- **验证**：`python -I evidence/parsers/probe_e0342t_open_items.py --write/--check` 同哈希；`cargo test -p war3 --test evidence_index_format`（6 passed/0 failed）；全量未跑（多窗口令）；运行期只读原语＋隔离副本 `.local/e0342d/inst_dota`＋窗口全程离屏＋探针源码留外部工作区 `.local/e0342e/`；未访问安装源、零写内存/注入、零视觉判读。

## R667（2026-12-26）DOTA-GAME-READY-E0342U 续取证窗＝E-0342 最后沿留（0x1c 运行期事件队列项单点捕获）补闭（增补 F，纯取证零生产行为码零 crates 改动·运行期只读高频残块探针 2 轮独立捕获·零视觉判读·全量未跑〔多窗口令〕；号位 R667 现读占用核＝git log --all/tr-battle/证据档/台账 R667 零命中）

- **目标**：处理 E-0342 增补 E 的唯一沿留——0x1c(GameReady) 运行期单点捕获（两轮 19–21µs 头域轮询漏捕）。
- **方法**：`6f0578d0` 事件项（槽 0x18/payload+4=0x1c）同帧弹出窗口极短；改用只读轮询 EvtSched ctx 头域（`ctx+0x1bc/+0x1c0`）发现事件池块后，**直接轮询已知池块残块**（弹出释放后块内容保留至下次同池分配覆盖；块+0xc=slot、+0x10=tick、+0x14=type、+0x18=data、+0x1c=len、+0x20=alloc）。外部探针 `.local/e0342e/rt_fast_1c.py`（不入仓）；单线程节流维护 SPACE/离屏；隔离副本 `.local/e0342d/inst_dota`；窗口模式+全程离屏；只读原语零注入/零写/零挂起；收进程外部 taskkill。
- **证据**：`evidence/experiments/e0342u-rt-fast-1c-run1.jsonl.gz`（1,497,632 轮/16.32s）、`e0342u-rt-fast-1c-run2.jsonl.gz`（562,690 轮/5.51s）；解析器/摘要 `evidence/parsers/probe_e0342u_runtime_capture.py`→`evidence/summaries/e0342u-runtime-capture-1c.txt`（双跑同哈希 `a5427f7f…3c973a`）；`docs/evidence/e0342.md` 增补 F；`docs/EVIDENCE.md` E-0342 行增补 token「增补F（12-26）」＋开发列「增补F⑥闭」；tr-battle R667/前沿；任务记录 W3。
- **核心读数**：run1 t=16.17279 残块首捕 `slot=0x18 type=0x1c tick=97871093 len=4 alloc=0x100`（链字段变化期间 3 次重读仍 type=0x1c，16.17279/16.18266/16.21482；同 tick 前序队列项 slot=0x18 type=0x18），state 3 t=2.40658 < 捕获 < state 4 t=16.32199（Δ=0.1492s）；run2 t=4.91928 单捕同型 `slot=0x18 type=0x1c tick=97907531 len=4 alloc=0x100`（`data_hex=00000128` 原值观察，不用于语义外推），state 3 t=2.20609 < 捕获 < state 4 t=5.01403（Δ=0.0948s）。两轮独立捕获证实运行期以 **EvtSched 槽 0x18/type 0x1c/len=4** 投递并紧随 state 3→4，与增补 D 静态唯一链一致、非 0x614 流；增补 D 剩余⑥ 最后沿留补闭，E-0342 无剩余未决/沿留。跨窗移交＝零。
- **验证**：`python -I evidence/parsers/probe_e0342u_runtime_capture.py --write/--check` 同哈希；`cargo test -p war3 --test evidence_index_format`（6 passed/0 failed）；全量未跑（多窗口令）；零视觉判读；未访问安装源、零写内存/注入。

## R668（2026-12-26）DOTA-GAME-READY-E0343 纯取证窗＝0x10 GameCreate／0x1b GameStart 上游输入两路矩阵（任务书直派·纯静态库内复读零新 REA job 零 crates 改动零运行期探针零视觉判读·全量未跑〔多窗口令〕；号位 R668 现读占用核＝git log --all/tr-battle/证据档/台账 R668 零命中）
- **目标**：取证 CNetEventGameCreate(0x10)/CNetEventGameStart(0x1b) 在菜单 Play 与 `-loadfile` 两路的上游输入、producer、描述符字段、状态迁移与首次消费时点，交付可逐项验证的两路矩阵；0x1c 只引 E-0342 D1/F 作下游边界。
- **方法**：只读 `evidence/raw/` 既有 raw（`6f3098d0`/`6f30d7a0`/`6f3107d0`/`6f310990`/`6f312740`/`6f311d30`/`6f3128d0`/`6f312930`/`6f306e60`/`6f2f3000`/`6f2f6f50`/`6f2f7a40`/`6f30ada0`/`6f30b8c0`/`6f30b940`/`6f850810`/`6f84cb60`/`6f8504b0`/`6f84c1c0`/`6f860100`/`6f85b2e0`/`6f85b740`/`6f85f790`/`6f850ab0`/`6f0578d0`/`6f05b2b0`/`6f05ae90`/`6f30e540`/`6f30d640` asm/`6f2bd430`/`6f30f560`/`6f30eda0`/`6f311ae0` 等 42 址）＋`e0342t-rt-record-queue-probe.jsonl.gz` 机械解码；零新 REA job、零原版启动、零 probe。
- **证据**：`docs/evidence/e0342.md` 增补 H；`docs/EVIDENCE.md` E-0342 行（标题改「0x10/0x1b/0x1c上游输入」＋开发列增补H token＋增补列 token）；`evidence/parsers/probe_e0343_upstream_matrix.py`（v1）→`evidence/summaries/e0343-upstream-matrix.txt`（30,381 B，`--write`/`--check` 双跑同哈希 `54433337dd19f259ad7e6423ff2d43d90db8aa03f18416be9c53ee4360551194`，全部谓词 True，含逐 raw sha256 清单）；tr-battle R668 流水行；任务记录 `.zcode/plans/e0343-upstream-matrix-20261226.md`。
- **核心读数**：①0x10 本地两路等效＝FAKE 站直调 `FUN_6f30d7a0(0)`（state==0 门→`+0x288/+0x28c=1`、ECX 0x2e dword→`+0x13c`、`6f306e60(1,EDX)→+0x2dc=0x80`、`SetGameState(2)`），本地无 0x10 记录；0x10 记录分发（段A 门 `[env+slot*0x304+0x278]<1`→`6f83e290`/latch `0x100`→段B `6f2f6f50` 类键 0x40090073→`6f3107d0` kind==1→`+0x288/+0x28c/+0x13c/+0x2dc`＋`SetGameState(1)`）归网络/回放面，上游 `6f8504b0`←`{6f85b2e0,6f85b740,6f85f790}`→`6f84c1c0(0x10)`（体缺）。②0x1b 上游链：`6f860100`（cb2 op 0x0b 收包）→`6f850810(1)`→`6f84cb60(0x1b,&1)`（体缺）→`6f850ab0`(EvtSched 槽 0x18, payload 4B kind=1)→`6f0578d0`→`6f05b2b0`→`6f05ae90`→`6f30b8c0`→`6f30b940`→`[env+0xf40]`→`6f30ade0`→`6f3098d0` case 0x1b（段A state==1 门：`6f3128d0(1)`＋TempReplay `6f2f3000`；段B `6f2f7a40` 类键 0x4009007e→`6f310990` kind==1→`6f3121c0`＋`SetGameState(3)`）；运行期捕 type 27 len=4 flag=1 state=1 @t=10.34979，state 3@11.28853。③`0x4009007e` 通知通道（槽55 `6f2bd430` 尾→`6f30eda0(0x4009007e,[env+0x610])`→`6f311ae0`→`[sess+0x10] vt[2]`→通道表 `6f2848d0` 启动体）与 0x1b 记录同键异通道；菜单 Play 有、`-loadfile` 静态无直引。④运行期 `2(9.2514)→0(9.3153)→type1(9.31734)→1(9.36091)→3→4`，type 1 记录回调=0 不写态；未捕 type 16/21；不误挂写方。⑤固定注入：0x10 诊断记录可撤/降级（本地走 FAKE）；0x1b 记录注入不可替换仍等来源；`ChainJoin.net_b=7`/描述符零填充无原值来源；0x1c `game_ready_record()` 源已定可接。
- **未决**：H-1 本地 `2→0→1` 的 1 写方（候选仅 `6f3107d0`/`6f310870` 回调）；H-2 本地触发 `6f860100` 的入包来源（loopback/本地派发）；H-3 `-loadfile` 是否经槽55 发 0x4009007e；H-4 `6f84cb60`/`6f84c1c0` 体缺（待取证窗投 REA job）＋`local_98&0x100` 置位源；H-5 请求描述符 0x2e dword/EDX 字段原值（`6f283540` 请求面）。
- **验证**：`python -I evidence/parsers/probe_e0343_upstream_matrix.py --write`/`--check` 双跑同哈希（上）；`cargo test -p war3 --test evidence_index_format`（见任务记录实际输出；全量未跑〔多窗口令〕）；未访问安装源、零写内存/注入、零 War3.exe 启动。
