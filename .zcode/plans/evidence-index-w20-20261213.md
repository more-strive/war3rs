# INDEX-W20 EVIDENCE.md/TRACKS.md 索引 token 积量补登窗（2026-12-13）

## 目标
清 INDEX-W19（acc176f9）之后新落库各窗移交的索引 token 欠行积量；只动 EVIDENCE.md/TRACKS.md 两文件（＋本任务记录），零其他触碰。

## 开工对账
- fetch 后 HEAD＝84c29d89（WSIM-EV28 R307），比任务书 snapshot（b3c8fa1e 时点）新四笔：7765add1 RENDER-EV-87／99f75b6f MENU-W23／f4aa6635 已在 snapshot 内／84c29d89 WSIM-EV28。任务书「在途窗（WSIM-EV28/RENDER-EV-87/MENU-W23）未落库 token 不预登」三项均已落库＝按 W6 ① 全部转已收班即纳入。
- 欠行穷尽＝`git log acc176f9..HEAD --name-only -- docs/evidence/`（W5/W13 纪律，禁 head 截断）：14 笔触四档。e0223×4（84a/85/86/87）、e0341×5（MENU-W21/EV33/W22/EV34/W23）、e0340×5＋e0250×5（WSIM-EV26/W23/EV27/W24/EV28）。
- 零档边不登五笔＝49d17aa7 CAM-OVLWriters-W（R300→R308）、5ac8fdcb CAM-OVLGATE2-W（R302）、2d85e989 CAM-PLACEMENT-W（R304）、80c8d8d4 CAM-OVLEMPTY-W（R305）——四窗账目均零 docs/evidence/ 档边（crates/台账/tr-*/任务记录域）；b3c8fa1e 订正笔＝台账域。任务书积量线索第 1 条所列「R304＝CAM-PLACEMENT-W＋R305＝CAM-OVLEMPTY-W」实况零档边＝核销不登（W12 ② 先例：简报所列欠行以盘面为准）。
- 台账真身现读：battle 台账末节 R307（WSIM-EV28）／副末节 R306（WSIM-W24）；menu 台账末节 R230（MENU-W23）；render 台账（worldrender-parity-ledger.md）末节 w44 第87轮（RENDER-EV-87）／副末节 第86轮（RENDER-EV-86）。tr-battle/tr-glue/tr-render 顶部流水行现读核前沿号（R307 现值＝b3c8fa1e 订正后，防回退）。

## 证据 ID／资源依赖（零 REA job 零新 E-ID）
只消费在档：E-0223（e0223.md 增补四节节名核读）、E-0250（e0250.md 增补二十二/二十三/二十四＋消费注记二十三/二十四）、E-0340（e0340.md 增补十六/十七/十八＋消费注记十四/十五）、E-0341（e0341.md 消费注记十一/十二/十三＋增补 EV13/EV14 节名与事实段核读）＋battle/menu/worldrender 三台账 R306/R307/R230/第86/87轮节现文＋docs/TRACKS.md L35/38/45/53/54/55 现文＋docs/evidence/_index-slim 两迁移档引用的登记格式纪律＋crates/war3/tests/evidence_index_format.rs（格式锁源码逐字符复刻）。

## 实现范围
- docs/EVIDENCE.md 四行：
  1. E-0223 增补列追加「RENDER-EV-84a/85/86/87增补四节（12-13）」（置于余见档前；79→113）。
  2. E-0250 开发列「WSIM-W11–W22 消费（注记十一–二十二）」→「WSIM-W11–W24 消费（注记十一–二十四）」；增补列末段并形「增补十八–二十四 WSIM-EV21/22/24–28（12-13）」（缺席成员 EV23 保留清单形＝W18 ④ 先例；155 维持）。
  3. E-0340 开发列「…注记二–十三」→「WSIM-W11–W24 消费（注记二–十五）」；增补列末段并形「增补十四–十八 WSIM-EV24–28（12-13）」（两侧连续逐一映射为真＝W16 ① 判据；150 维持）。
  4. E-0341 开发列三段并一「MENU-W12–W23 消费注记二–十三」（60→46）；增补列 EV4–EV7 去日期裸 token 化（日期在档节头＝零损失＝W17 ⑤；行内 EV7「（12-12）」与档头 2026-12-13 不符＝顺带去错日期）＋末段并形「EV12–EV14＝事实E12①-⑥/E13①-④/E14①-④（12-13）」（152→143；直加将 171>160＝格内压缩唯一合规＝W13 ②）。
- docs/TRACKS.md 四行：
  1. L45 TR-BATTLE 总览行前沿 cell：前沿行现读 R307＝WSIM-EV28；R306 WSIM-W24／R305 CAM-OVLEMPTY-W／R304 CAM-PLACEMENT-W／R303 WSIM-EV27／R302 CAM-OVLGATE2-W 随注（tr-battle 顶部流水行现读＝W17 ③ 口径）。
  2. L54 对局台账行 cell2/cell3 滚动：R299/R298 → R307/R306（新轮摘要自台账节现文转写；旧 cell 随注链老化出窗）。
  3. L55 渲染台账行 cell2/cell3 滚动：第83轮/第82轮 → 第87轮/第86轮。裁决注记：W19 逐字滚动 shortcut 不适用本窗——84a–87 四轮班中连落，若逐字滚旧末节（第83轮）入副末节格则副末节隔四轮失真；按 W17 ④「副末节＝次新轮节文」语义取真次新轮（第86轮）新写摘要，转写风险以脚本断言＋台账现文比对兜住。
  4. L53 菜单台账行末节格（cell3）：R225 → R230。
  audio/启动链行零新节零触碰；TR-GLUE/TR-RENDER 总览行前沿 cell 无内联轮号零触碰；L53 cell5「轨道前沿见 tr-prefs.md」指针疑位＝W19 ④ 既有登记不裁决。
- 格长核算：四行增补/开发格全部 ≤160/≤100、单段 ≤50/≤45（脚本全表复刻六测断言）；E-0298 sup 159/160 贴顶本窗未触（预警移交下窗）；E-0223 dev 96/100 sup 113/160；E-0341 dev 46/100 sup 143/160；E-0250 70/155；E-0340 59/150。

## 未决项
- E-0298 增补格 159/160 贴顶（W19 ⑤ 预警维持）：下窗触该行须迁档路线（找有档域写权窗联袂或收班窗扩权）。
- TRACKS L53 cell5「tr-prefs.md」指针与 tr-glue 现载前沿归属出入＝前窗既有登记，归轨道归属窗裁决。
- e0341 档 L460 EV7 节头日期 2026-12-13 而旧索引行内曾书（12-12）＝本窗以去日期消化；档面节头为准无档边改动。
- sweep 冻结＝本窗提交时 HEAD（基 84c29d89＋本笔）；其后落库窗 token 归下一登记窗。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）
- python 补丁脚本 .local/index-w20/patch.py 内置断言：dry-run 四轮迭代（GBK 控制台假红一轮／cell 空格垫一轮／heredoc 反斜杠半化静默不中一轮／前导竖线丢失一轮＝全自身笔误，按「自检红先核自己钉值」修正）后 --apply；EVIDENCE 全表复刻 evidence_index_format 六测（表连续＋头计数 339 行一致/行序升序/标题56/状态→枚举/日期/开发整格100单段45/增补整格160单段50/链接格式）PASS；TRACKS 行数 78 不变＋改动行 7-cell 结构＋CR 守恒 PASS。
- `cargo test --workspace --test evidence_index_format` **6/6 绿 EXIT=0**（1m45s，仅 Compiling war3 增量无整树重编；日志 .local/index-w20/test-suite.log）；既有旧 exe 直跑预检 5/5 同绿（W4 ④ 读数有效先例）。
- 行尾守恒：两档 i/crlf w/crlf 纯 CRLF；HEAD blob→新 blob CR 计数不变（399/398 与 78/77）；行数 399/399 与 78/78 不变。
- BLOBFILE 预检：worktree==blob 字节相等（122780/21695B）；`git cat-file blob HEAD:` 对拍＝两档各恰 4 行替换、removed==added==4、零他行触碰。
- 哨兵 clean；提交用 window_stage commit（`路径=blob文件` 形）＋git show --stat 核清单。

## 账目
docs/EVIDENCE.md（4 行）＋docs/TRACKS.md（4 行）＋.zcode/plans/evidence-index-w20-20261213.md（本件）。补丁脚本/blob 工作件留 .local/index-w20/ 不入仓。台账两本/tr-*.md/docs/evidence/ 四档零触碰（读即引）。他窗在途件（world_runtime 四件 M＝battle 消费窗；menu-ev35/ev42-a 未跟踪件＝取证窗在途；e0250/e0340 M）零触碰零卷入。零 War3.exe 启动/attach 零运行期探针 零视觉判读。
