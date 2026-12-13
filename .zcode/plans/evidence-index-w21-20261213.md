# INDEX-W21 EVIDENCE.md/TRACKS.md 索引 token 小积量补登窗（2026-12-13）

## 目标
清 INDEX-W20（e20d2514）之后新落库各窗移交的索引 token 欠行积量；只动 docs/EVIDENCE.md／docs/TRACKS.md 两文件（＋本任务记录），零其他触碰。

## 开工对账
- fetch 后 HEAD＝92ab9412（WSIM-W25 R309 消费窗），比任务书 snapshot（e20d2514 时点）新一笔＝恰为本窗欠行来源窗。哨兵 `sentinel --fix`＝clean。
- 欠行穷尽＝`git log e20d2514..HEAD --name-only -- docs/evidence/`（W5/W13 纪律，禁截断）：仅 92ab9412 一笔触两档＝docs/evidence/e0340.md（消费注记十六）＋docs/evidence/e0250.md（消费注记二十五）。
- 简报积量线索第 2 条（R223–R231/R288–R307/第83–87轮若有漏）逐行核销＝W20 sweep（acc176f9..84c29d89）已全登：e0223 sup「RENDER-EV-84a/85/86/87增补四节（12-13）」／e0341 dev「MENU-W12–W23 消费注记二–十三」＋sup「EV12–EV14＝…（12-13）」／e0340 sup「增补十四–十八 WSIM-EV24–28（12-13）」／e0250 sup「增补十八–二十四 WSIM-EV21/22/24–28（12-13）」均与详情档节名逐一比对在位＝零漏零补。两档「拟议索引行」节 token（增补六–二十二 系）全为现行压缩区间段已覆盖的历史拟议＝零新欠。
- **班中增量（收班窗自己的增量欠行＝W3 ①/W15 ④/W6 ① 先例）**：作业期 HEAD 前移＝0ae43380 MENU-EV35（e0341.md 增补 EV15＋menu 台账 R231＋tr-glue ⓪231）落库；`git diff 92ab9412 0ae43380 -- docs/EVIDENCE.md docs/TRACKS.md`＝空＋两档 blob 哈希双侧一致（EVIDENCE a4593252…／TRACKS a6783e2e…）＝前移窗零触两索引档＝本窗编辑基线仍有效、blob 换基点重造（patch2）；其提交信息明注「EVIDENCE.md/TRACKS.md 索引 token 归收班窗零触碰」＝点名本窗登记必须纳入＝E-0341 增补列 EV15 token＋TRACKS L53 菜单行末节格 R231 滚动两项并入。
- 台账真身现读（HEAD 0ae43380）：battle 台账末节 R309（WSIM-W25 消费）／次新节 R308（CAM-OVLWriters-W 号位订正笔，节位按落库时序在 R302 行之下）；menu 台账末节 R231（MENU-EV35）；render 台账末节 w44 第87轮（RENDER-EV-87，`###` 层级核读）／次新 第86轮＝L55 现值一致零滚动。tr-battle 顶部流水行现读＝R309（W17 ③ 口径）；tr-glue ⓪231（其窗自更新＝轨道档自更新行零欠＝W15 ⑤）。
- 哈希核验：War3.exe＝487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2／Game.dll＝e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（certutil 实跑一致）。

## 证据 ID／资源依赖（零 REA job 零新 E-ID）
只消费在档：E-0250（e0250.md 消费注记二十五节名核读＝WSIM-W25 R309）、E-0340（e0340.md 消费注记十六节名核读＝同窗同账）、E-0341（e0341.md 增补 EV15 节名核读＝事实E15-①..⑤，MENU-EV35 R231）、battle 台账 R308/R309 节现文＋menu 台账 R231 节现文＋tr-battle 顶部流水行现读＋docs/TRACKS.md L45/L53/L54/L55/L56 现文＋crates/war3/tests/evidence_index_format.rs（格式锁源码逐字符复刻六测）＋区间扩 pairing 断言（e0250 W11→注记十一…W25→注记二十五 15 员逐一为真；e0340 W11→注记二…W25→注记十六 15 员逐一为真＝W16 ① 判据；E-0341 EV12–EV15 连续＋事实段序对逐一＝W16 ① 判据）。

## 实现范围
- docs/EVIDENCE.md 三行：
  1. E-0250 开发列「WSIM-W11–W24 消费（注记十一–二十四）」→「WSIM-W11–W25 消费（注记十一–二十五）」（24→25／二十四→二十五 同字数＝格长零增量；dev 70→70）。
  2. E-0340 开发列「WSIM-W11–W24 消费（注记二–十五）」→「WSIM-W11–W25 消费（注记二–十六）」（十五→十六 同字数；dev 59→59）。
  3. E-0341 增补列末段并形「EV12–EV14＝事实E12①-⑥/E13①-④/E14①-④（12-13）」→「EV12–EV15＝事实E12①-⑥/E13①-④/E14①-④/E15①-⑤（12-13）」（EV12–EV15 连续＋事实段序对逐一映射为真＝W16 ① 判据；单段 39→46≤50、整格 143→150≤160）。
- docs/TRACKS.md 三行：
  1. L45 TR-BATTLE 总览行前沿 cell：前沿行现读 R307＝WSIM-EV28 → R309＝WSIM-W25；随注链滚动 R308 CAM-OVLWriters-W 订正笔／R307 WSIM-EV28／R306 WSIM-W24／R305 CAM-OVLEMPTY-W／R304 CAM-PLACEMENT-W（旧 R303/R302 随注老化出窗；tr-battle 顶部流水行现读＝W17 ③ 口径）。
  2. L54 对局台账行 cell2/cell3 滚动：R307/R306 → R309/R308。W20 ② 裁决沿用＝多轮连落禁逐字滚动、副末节取真次新轮（R308＝订正笔节，节位核位在 R302 行之下）新写摘要；两 cell 摘要自台账节现文＋92ab9412 提交信息转写。
  3. L53 菜单台账行末节格（cell3）滚动：R230 → R231（班中增量；摘要自 menu 台账 R231 节现文＋0ae43380 提交信息转写）。
- audio（轮35/34）／render（第87/86轮）行零新节零触碰；TR-GLUE/TR-RENDER 总览行前沿 cell 无内联轮号零触碰；L53 cell5「tr-prefs.md」指针疑位＝W19 ④ 既有登记不裁决。
- 格长核算：E-0250 dev 70/100、E-0340 dev 59/100、E-0341 dev 46/100 sup 150/160（单段/整格全部合规；脚本全表复刻六测断言含半角括号闭集＝W7 ①）。

## 未决项
- E-0298 增补格 159/160 贴顶（W19 ⑤ 预警维持）：下窗触该行须迁档路线。E-0223 dev 96/100 sup 113/160；E-0325 sup 154/E-0279 sup 153 预警维持（本窗未触）。
- 在途 RENDER-EV-88（ev88 probe+summary 未落库）token 归其收班窗不预登；MENU-EV35 已落库已并入（见开工对账）。
- sweep 冻结＝本窗提交时 HEAD（基 0ae43380＋本笔）；其后落库窗 token 归下一登记窗。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）
- 补丁脚本两批断言式（.local/index-w21/{patch.py,patch2.py}，六测复刻内置）：
  - patch.py dry-run 一次全绿（E-0250 dev 70→70／E-0340 dev 59→59／L45 cell4 154→159 字／L54 cell2 939→939、cell3 400→400 字；六测复刻 PASS rows=339；CR/行数守恒）；--apply 后 --check 首跑红一轮＝脚本 --check 模式误跑 apply 前基点断言（自身模式逻辑缺陷，非数据）＝修正后 PASS——「自检红先核自己钉值」先例。
  - 班中 0ae43380 落库检出后 patch2.py 换基点重建：dry-run 一次全绿（E-0341 sup 末段 39→46 字／L53 cell3 613→658 字；六测复刻 PASS；round-1 在位断言 PASS＝盘面 vs HEAD 恰 2+2 行差异）→ --apply＋--check PASS。
- `cargo test --workspace --test evidence_index_format` **两轮均 6/6 绿 EXIT=0**（round-1 后一轮＋round-2 后终轮；日志 .local/index-w21/{test-suite.log,test-suite2.log}；两轮均 0 Compiling＝docs 不入 cargo 指纹、exe 直跑读现盘＝W4 ④ 读数有效先例）。
- 行尾守恒：两档 i/crlf w/crlf 纯 CRLF；HEAD blob→新 blob CR 计数不变（398/77）、行数不变（399/399 与 78/78 split 元素数）；字节数 EVIDENCE 122780→122791（+11）／TRACKS 21695→21078（-617）；盘面==blob 字节相等（cmp EV-EQ/TR-EQ）。
- git diff --numstat＝EVIDENCE.md 3/3＋TRACKS.md 3/3（round-1 两行＋round-2 各一行）；哨兵 clean；HEAD 全程锚 0ae43380。

## 账目
docs/EVIDENCE.md（3 行）＋docs/TRACKS.md（3 行）＋.zcode/plans/evidence-index-w21-20261213.md（本件）。补丁脚本/blob 工作件留 .local/index-w21/ 不入仓。台账两本/tr-*.md/docs/evidence/ 各档零触碰（读即引）。他窗在途件（ev43-a..h 未跟踪 evidence 件＝并行取证域、ev88/ev35 系 raw/summaries 已随 0ae43380 落库部分零触碰、cam-finish-brief/ev30-c 计划件＝CAM 域）零触碰零卷入。零 REA job 零新 E-ID 零 crates/ 触碰 零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台。
