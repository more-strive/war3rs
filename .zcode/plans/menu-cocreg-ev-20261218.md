# MENU-COCREG-EV 任务记录（2026-12-18·menu 台账 R474·MENU-KEYNAME-EV 会话第 1 次续棒）

## 目标（续棒面路由现读定谳）
续棒令面路由现读：R473 沿留逐件核→R473① 子件各归其域（R472① FDF 解析域域避让/R472② 被 MENU-DLGBTN-EV 认领/R472③ 装载上下文域/R472⑤⑥ 他域）＋R473②（R471③ FUN_6f0566d0 查询域）＝E-0192 事实⑤已闭＋E-0177 五体定案＝不复取＋R473③ 写码域不自取＋R473④ 已闭＝**顺延取 R472④/R470②「ac090/ac0d0 callers 簇宿主归属」（续棒令 fallback 明示·E-0246/E-0167 域）**。纯取证零码（零桥 capstone＋PE 直读·零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台）。

## 对账
- 前棒＝2b869125（R473·R471①②复钉对账核转）＝本棒开工 HEAD=e5329cc3＝班中前移 33b8de76（BATTLE-GUARDREF-W R538·battle 域零交集）·台账末节现读 R473 零前移。
- **批号让号**＝E-0246 增补批 j 已被 MENU-DLGBTN-EV 先认领（其盘面探针 probe_e246j_dlgbtn_corpus_ev.py 书面认领「批 j」·R472② Dialog*Button 语料普查面）＝本窗取**批 k**。
- 基线哈希 Game.dll e04d1716…0c3a 动前实跑一致（探针内置断言）。

## 证据 ID
E-0246（本刀增补批 k 落档）·E-0177 五体定案·批 h 事实①②·E-0315 §Q5（COC spawner join）·E-0102（QuickReplayConfirmDialog s3 同体 join）·E-0277（模态创建体 join）·E-0215（BuildServer 断言串类身份锚）·E-0162⑤（BattleNetPatchDialog join）·e0278⑤（ScriptDialog 显示链点名 join）·e0209（ScriptDialog evt 域 join）·e0089（CGameOverMenu vt 勘误 join）·E-0167④（指示器域 join）。零新 REA job。

## 资源/REA 依赖
- Game.dll testdata 真字节。
- 复用 evidence/parsers/probe_e0250e_cells.py（Img 定界/func_end_off/锚点回溯·importlib 同目录装载·先例 probe_e0250e_bodies.py）。
- .local/menu-keyname-ev/ 工作件（recon3/4/run_j/run_k 日志）不入仓。

## 实现范围
- **caller census**：FUN_6f0ac090（0x17 确认回发注册包装·[0x6f0ac090,0x6f0ac0c1) 0x31B 批 h join）E8 恰 16 站；FUN_6f0ac0d0（0x18 同构孪生 0x31B）E8 恰 12 站；E9/imm32/数据 dword 引用全零＝纯直调形。
- **宿主归属**：28 站→16 宿主全归属（锚点回溯＋extent 区间包含断言）·逐站三压参窗口机械解码 [p3 旗=1, p2 handler, p1 载荷码] 全表钉值（全站旗=1＝零注销站）。
- **身份定谳**：15 宿主按名建帧名串全定谳（mov ecx,名键→FUN_6f0909c0 工厂）＝OptionsConfirmDialog/QuickReplayConfirmDialog/QuickReplayDialog/BattleNetConnectDialog/BattleNetCustomFilterDialog/BattleNetHelpDialog/BattleNetIconSelectDialog/BattleNetClanInviteDialog/BattleNetTeamInviteDialog/BattleNetScheduledGame/BattleNetPatchDialog/AllianceDialog/GameResultDialog/SuspendDialog/UnresponsiveDialog；PDB 编译单元串七（CBattleNetChatPanel/ClanPane/TeamPanel/Chatroom/CMainMenu×3）；RTTI 两（CAllianceMode vft 0x6f98f038/CGameOverMenu vft 0x6f990d20·e0089 勘误 join 闭合）；载荷对全表（0x17/0x18·0xa/0xb·8/9·0x20·0xa/0xb·0x1c/0x1c·5/6·6/7·5/6·2/3·0x21·0xf0102/0xf0101·0/1·1/0·0·0）。
- **R470②/R472④ 就此闭合**（五点名宿主＋带七宿主全命中＋新增八）。
- 落档：e0246.md 增补批 k＋台账 R474 节＋tr-glue 前沿 R474 置顶。crates/ 零触碰·索引 token 零触碰。

## 未决项
- ScriptDialog 显示链深体四件（0x6f357250/0x6f34d020/0x6f3553e0/0x6f3b1c30）＝e0278⑤ 原样（glue 域窗）。
- 各对话框装配带逐对话框 handler 域＝各屏域窗按需。
- CBattleNet 面板带七装配体类身份 RTTI 精化＝E-0215 域窗（本刀 PDB 串已直锚编译单元）。
- R472①③⑤⑥/R471③④ 沿留原样。

## 验证结果
- probe_e246k_cocreg_ev.py **130/130 PASS**；双跑同哈希 **dec3fbb768315955ca66dfe45ab49a55575e8ccca7ea69d2d8e26e3fa38d3938**（摘要 11444B 纯 LF·run1==run2 stdout 全等）。
- 自检红两笔全自身面修正（机器读数为准）：S1 体界断言 VA/文件偏移两域混淆；名键扫描初版错找 FUN_6f09ef40（按名建帧工厂＝FUN_6f0909c0）漏 BattleNetCustomFilterDialog——重扫全 16 宿主补全名串表。
- cargo 门不适用（索引 token 零触碰＝evidence_index_format 不适用）；全量未跑（多窗口令）。

## 共享档增量
docs/evidence/e0246.md（增补·批 k 节）＋.zcode/plans/menu-parity-ledger.md（R474 节）＋docs/tracks/tr-glue.md（前沿 R474 置顶前插）——BLOBFILE 自 33b8de76 HEAD blob 构造（纯 LF 逐档核对·节间无空行形态对合）·显式 --base·提交前重 fetch。
