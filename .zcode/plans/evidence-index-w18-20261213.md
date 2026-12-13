# 任务记录：EVIDENCE-INDEX-W18 索引积量补登窗（2026-12-13）

## 目标
清 INDEX-W17（c95bf980）之后新落库各窗移交的 EVIDENCE.md/TRACKS.md 索引 token 欠行积量。只动 docs/EVIDENCE.md＋docs/TRACKS.md＋本任务记录；台账/tr-*.md 零触碰。零 REA job、零新 E-ID、零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 开工对账
- 动前 certutil 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`。
- 开工 HEAD＝`a7b60bab`（CAM-TEAMFACE-W battle R293；任务书快照后新落库一笔）；**班中 HEAD 前移两笔**＝①`9433bd2c`（MENU-EV31 菜单台账 R223，10:57 落库，其提交信息明注「EVIDENCE.md/TRACKS.md 索引 token 归收班窗」＝按前窗配方点名本窗纳入＝EV11 增补并入欠行集）②`58d4dacc`（CAM-CLASSARG-W battle R295，11:09 落库＝**零 evidence 档边零 token**，但 tr-battle 顶部流水行现读 R295＝本窗 TRACKS 对局两 cell 出生即旧＝按 W3①/W4① 同窗内重写两跳）；两笔 `git diff -- 两索引档/docs/evidence/` 均空＝编辑基线有效，blob 换基点 58d4dacc 重造。
- 区间 a7b60bab..58d4dacc 恰两笔；任务书在途注记 WSIM-EV25 的 M 件（battle 台账/tr-battle）班中已撤出盘面＝其 token 未落库不预登，归其收班窗。
- **job 名前缀撞名辨析注记**：`ev31-a-class/ev31-b-asm/ev31-c-tables` 系 **CAM-CLASSARG-W（58d4dacc）** 的 job 产物（其任务书明注「REA ev31-a/b/c 三 job」），与菜单线 MENU-EV31（9433bd2c，ev31-a-bodies/ev31-b-callees）跨线撞前缀＝按提交归属辨析，与任务书「ev29 系 raw 归属两窗混用＝按档内归属注记辨析」同族警示。
- 在途未落库件零预登零触碰：ev30-c-template.json＋cam-finish-brief（CAM 窗域未跟踪件）。
- **sweep 冻结＝本窗提交时 HEAD；其后落库窗 token 归下一登记窗。**

## 欠行判定链（账目行→档节名→索引 grep；穷尽 `git diff c95bf980..HEAD -- docs/evidence/`）
触碰档恰五件：e0250/e0340/e0341/e0325/e0279。逐笔：

| 提交 | 窗/轮 | 档节 | 欠 token |
|---|---|---|---|
| b5c82d79 | WSIM-EV21 battle R282 | e0250 增补十八＋e0340 增补十二 | EV21 |
| a0813064 | WSIM-W20 battle R283 | e0250/e0340 消费注记二十/十一 | W20 dev |
| 12eb1ef1 | CAM-TILEWH-W battle R285 | 零档边 | 不登（acc0b428 ② 配方） |
| 03282b29 | MENU-EV28 menu R217 | e0341 增补 EV8 | EV8 |
| 0b7b0c41 | MENU-W17 menu R218 | e0341 消费注记七 | W17 dev |
| 8caf71e3 | 撞号订正笔 | 零新 E-ID | 不登 |
| e1828148 | MENU-EV29 menu R219 | e0341 增补 EV9＋勘误裁定六 | EV9 |
| 36510868 | WSIM-EV22 battle R284 | e0250 增补十九＋e0340 增补十三 | EV22 |
| b6070e9d | CAM-TILEWH2-W battle R286 | 零档边 | 不登 |
| daf4bbf8 | CAM-TILEWH3-W battle R287 | e0279 增补㉕（档内归属注记＝世界渲染线 CAM-TILEWH3-W；tr-battle 流水行同名；提交题头 CAM-REPLKEY-W 系命名漂移＝按档内归属注记辨析取 CAM-TILEWH3-W） | ㉕ |
| fe31feba | MENU-W18 menu R220 | e0341 消费注记八＋e0325 同裁注记 | W18 dev＋E-0325 增补 |
| 48947773 | WSIM-EV23 battle R288 | e0279 增补㉖ | ㉖ |
| 96322bef | CAM-TREEFIX-W battle R289 | 零档边（其消费记录由 REPLKEY-FIX-W 消费注记九承载） | 不登 |
| ee1378e9 | MENU-EV30 menu R221 | e0341 增补 EV10 | EV10 |
| 8a61b44d | REPLKEY-FIX-W render 第82轮 | e0279 消费注记九 | dev |
| 38e8e7ab | CAM-OVLSRC-W battle R290 | 零档边（定谳面由 d8645f74 消费注记十二承载） | 不登 |
| fa3b3dff | MENU-W19 menu R222 | e0341 消费注记九 | W19 dev |
| 57d1b5ec | WSIM-EV24 battle R291 | e0340 增补十四＋e0250 增补二十 | EV24 |
| 86d12cbd | CAM-OVLFIX-W battle R294 | 零档边 | 不登 |
| d8645f74 | WSIM-W21 battle R292 | e0340/e0250 消费注记十二/二十一 | W21 dev |
| 50adfc1e | 撞号订正笔 R294 | 零新 E-ID | 不登 |
| a7b60bab | CAM-TEAMFACE-W battle R293 | 零档边 | 不登 |
| 9433bd2c | MENU-EV31 menu R223 | e0341 增补 EV11＋勘误候选八/九 | EV11 |
| 58d4dacc | CAM-CLASSARG-W battle R295 | 零档边（tr-battle/台账承载；ev31-a/b/c 三 job 系其产物） | 不登（TRACKS 对局两 cell 同窗内重写两跳至 R295 读法） |

## 实现范围（补登内容）
### docs/EVIDENCE.md（5 行，零新行零计数变化＝339 维持）
- E-0250：dev 尾段「WSIM-W11–W19 消费（注记十一–十九）」→「WSIM-W11–W21 消费（注记十一–二十一）」（W20→二十/W21→二十一逐一真映射）；sup 尾段 de-date「增补十–十七 WSIM-EV13–20（12-12）」→「增补十–十七 WSIM-EV13–20」＋加段「增补十八–二十 WSIM-EV21/22/24（12-13）」（W12④ 窗列表×段区间配对形；EV23 缺席因其增补㉖落 e0279＝逐一映射仍真）。
- E-0340：dev 尾段同法扩「WSIM-W11–W21 消费（注记二–十二）」；sup 三段并一「增补四–十一 WSIM-EV13–20（12-12）」＋加两段「增补十二–十三 WSIM-EV21–22」「增补十四 WSIM-EV24（12-13）」。
- E-0341：dev 六段压一「MENU-W12–W19 消费注记二–九」（W12→二…W19→九逐一真映射；原 99/100 溢出压力解除＝45/100）；sup 加一段「EV8–EV11＝事实E8①-⑧/E9①-⑦/E10①-⑦/E11①-⑥（12-13）」。
- E-0325：sup 段 de-date「增补七–十二＝MENU-EV13–18（12-10/11）」→裸形（日期在 e0325.md 节头 2026-12-10/11＝零损失）＋加段「MENU-W18同裁注记（12-13）」。
- E-0279：dev 微缩「落码待验（音频偏好门控）」→「落码待验（偏好门控）」（W13② 卸冗词）＋尾加「REPLKEY-FIX-W消费注记九」；sup 「AUDIO-EV9增补㉑；AUDIO-EV10增补㉒」并「AUDIO-EV9–10增补㉑-㉒」（逐一真映射）＋尾段并形「AUDIO-EV12–13/CAM-TILEWH3-W/WSIM-EV23增补㉓-㉖」（去日期；㉓=EV12/㉔=EV13/㉕=CAM-TILEWH3-W/㉖=WSIM-EV23 逐一真）。

### docs/TRACKS.md（4 行）
- TR-BATTLE 总览行前沿 cell：读 tr-battle.md HEAD 顶部流水行＝**R295（CAM-CLASSARG-W）**（旧读 R281；班中两跳 R293→R295 同窗内重写）；随注列 R293 CAM-TEAMFACE-W／R292 WSIM-W21／R294 CAM-OVLFIX〔号位订正 R291→R294〕／R291 WSIM-EV24／R290 CAM-OVLSRC-W，12-13。
- 台账末节索引：菜单行末节 R216→**R223（MENU-EV31）**（R222 MENU-W19/R221 MENU-EV30/R220 MENU-W18 降随注）；对局行末节/副末节 R281/R280→**R295 CAM-CLASSARG-W／R293 CAM-TEAMFACE-W**；世界渲染行末节/副末节 第81/80轮→**第82轮 REPLKEY-FIX-W／第81轮 SPLAT-STRIP-W15**；音频行零新节零触碰。

## 未决项（移交下一登记窗）
- 近顶格预警（本窗后现读）：E-0325 sup ≈155/160、E-0279 sup ≈153/160、E-0250 sup ≈151/160——下窗再补 token 大概率须迁档路线（找有档域写权窗联袂）或续格内压缩。
- WSIM-EV25（对局线取证，在途 M 件班中已撤＝落库态未知）未落库＝token 归下一窗；CAM 窗域未跟踪件（ev30-c-template/cam-finish-brief）零卷入。
- sweep 冻结＝本窗提交时 HEAD；其后落库窗 token 归下一登记窗。

## 资源/REA 依赖
零 REA job；只消费 git log/diff 与 docs/evidence/ 档面节名（判定链第二环），五档新节名逐一经 `git diff c95bf980..HEAD`/`git show` 机械提取。

## 验证结果
- python 预检逐字符复刻 Rust 锁（split_unescaped_pipes 字节域/split_top_segments 括号集＋`；。`深度 0/六测）dry-run 即绿＋token 溯源断言 24 组全绿；改动行断言＝EVIDENCE.md 恰 5／TRACKS.md 恰 4。
- `cargo test --workspace --test evidence_index_format` ＝ **6/6 passed, EXIT=0**（56.06s；Compiling war3 一笔＝共享 target 常态增量，非全量门）。
- 行尾守恒：两档 blob 纯 CRLF（398/398＋77/77 行）重造自 HEAD `9433bd2c`；worktree 与 blob 同字节（提交后 status 应空）。
- 格长现读：E-0250 dev 70/sup 151；E-0340 dev 59/sup 144；E-0341 dev 45/sup 131；E-0325 sup 154；E-0279 dev 99/sup 153（均在上限内）。
- `git show --stat` 清单恰 {docs/EVIDENCE.md, docs/TRACKS.md, 本记录}（收尾核）。
- 全量未跑（多窗口令 2026-12-05）。
