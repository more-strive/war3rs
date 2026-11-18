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

### R1（2026-11-18）B1 残 25 名·体级取证班（E-0278 认领）

- 查库：25 名逐名 grep docs/evidence/ 全文（分布见上）；e0253/e0266 命中者标契约级。
- 认领：E-0278（EVIDENCE 工作尾注记，先提交占号）。
- job：`evidence/jobs/job-e0278a-melee25.json`——procedure_pseudo_code ×23（16 handler+StartMeleeAI+3 callee+Dialog 邻带三件上下文）+ read_bytes 邻带锚。
- （进行中）

## 事故与坑（本窗累积）

- w23/w24 均为并行窗在途（w23=菜单 drawpass、w24=audio-asset ledger）；本窗=w25。
- 误 cp 到 w24/.cargo/config.toml 一次——实害为零（内容与 HEAD 等价，仅 eol 噪声）；教训：多窗路径操作先验归属。
- .cargo/config.toml 为入库文件，独立 target-dir 用 Edit 合并进既有 `[build]` 表（勿 printf 追加——TOML 重复表定义炸 cargo）。
