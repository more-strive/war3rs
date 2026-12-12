# INDEX-W13 EVIDENCE.md/TRACKS.md 索引 token 积量补登窗（任务记录）

## 改号注记（任务书名 INDEX-W12）
任务书名 INDEX-W12，开工对账发现 `.zcode/plans/evidence-index-w12-20261212.md` 已在档（f7abb09f，19:30 落库）＝同号已被前窗消费。本窗按「先落库保号」顺延取 **W13**；任务书所列积量（线索防漂移）以工作树/HEAD 现文逐项对账，欠的补、已登的跳过。

## 目标
清收班窗移交的索引 token 欠行积量：只动 docs/EVIDENCE.md 与 docs/TRACKS.md（＋本任务记录），零其他触碰。

## 开工对账
- 动前 sha256sum 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`（testdata/WarcraftIIIFrozenThrone/）。
- 哨兵 clean（开工 HEAD 09d91ac1）。
- 班中 HEAD 两度前移（并行窗先落库，均并入欠行集重建）：09d91ac1 → **ce3c519d**（WSIM-W16 R271 消费窗，e0340 消费注记七＋e0250 消费注记十六＋tr-battle 前沿 R271）→ **bf256a2f**（SPLAT-STRIP-W14 第 79 轮消费窗，e0313 消费注记廿八）。blob 以落位前一刻 HEAD（bf256a2f）重造＋`--base` CAS 绑定。
- 他窗在途件零触碰零卷入：battle WSIM-EV18（ev18 系 jobs）、menu E-0341EV5（probe_e0341ev5_residues.py）、CAM 窗（windowed/world_build/terrain/cam-finish-brief）、compiler 窗（script_runtime/compiler 系）。

## 欠行对账定谳（查证路径＝各 evidence 档拟议/移交注记 vs 索引现行）
欠（10 行编辑集，EVIDENCE.md 6 行＋TRACKS.md 4 行）：
1. E-0340（e0340.md:372 拟议「增补八 R270」）：增补列补增补八＝EV17；开发列补 WSIM-W15 注记六（ab359d98）＋WSIM-W16 注记七（ce3c519d）。
2. E-0250：增补列补增补十四＝EV17（3127bd16）；开发列注记区间十一–十四→十一–十六（ab359d98＋ce3c519d）。
3. E-0313：增补列补 SPLAT-STRIP-EV11（e9a833ad）；开发列补 SPLAT-STRIP-W14 消费·注记廿八（bf256a2f）。
4. E-0221：增补列补「增补 AUDIO-EV11（轮 30）」（09d91ac1 拟议 token 原文，audio-asset-ledger.md:317 同文）。
5. E-0323：增补列补 CAM-EV4 增补（4076afb9 写 e0323.md 增补 CAM-EV4 节）。
6. E-0209：开发列补 CAM-CONSOLE 消费（e9df2f93 写 e0209.md 消费注记）＝**新发现欠行**（任务书未列）。
7. TRACKS.md TR-BATTLE 总览行前沿 cell：R270→R271（tr-battle.md 顶部落码行现读 R271）。
8. TRACKS.md 台账末节索引 3 行（cf88db85/ce3c519d 两度移交）：对局行 R265→R271、世界渲染行 第77轮→第79轮、音频行 轮 29→轮 30。
已登零欠（核实跳过防重复）：E-0341（MENU-W14 注记四＋EV2–EV4 全登）；E-0279（AUDIO-EV10 增补㉒＋AUDIO-W12 勘误注记二＋消费注记八–十三区间全登＝轮 29 AUDIO-W12 消费注记十三**在 e0279 非 e0221**，E-0221 无该欠行）；E-0313 开发列 W13 注记廿七原已登；E-0323 开发列 CAM-W/TWEEN/NOISE/FINISH 注记三–六原已登；CAM-TICK（c6439b99）/CAM-CONSOLE 主体（e9df2f93）零 evidence 档触碰＝零 E-ID token；BRIDGE-FIX-W3（d2e795d1）零 E-ID；P3-GLUE-W（e0270/e0271）**未落库**＝零欠行。

## 实现范围（列字数纪律归收班窗裁定的格内处理）
- EVIDENCE.md blob 三态混合＝走 PATH=BLOBFILE（自 `git show HEAD:docs/EVIDENCE.md` 出发逐行 CR 后缀继承）；TRACKS.md blob 纯 CRLF 同法。构造脚本 `.local/index-w12/build_blobs.py`：每个替换子串唯一命中断言＋其余行逐字节零接触断言＋改后按 evidence_index_format 同口径复核列字数。
- 整格已满行的处理（迁移节涉 evidence 详情档＝任务书「零其他触碰」排除，改格内微缩/区间压缩保 token 指航值，详情档原文零改动）：
  - E-0209 开发列（99/100）：落码待验卸「（详见档）」、动态层刀「结果状态显隐+动态发射」→「显隐+发射」、变体层「层4b 按钮」→「4b」、纹理解锁刀卸「机制」＝腾位补「CAM-CONSOLE 消费」。
  - E-0221 增补列（153/160）：消费注记段卸与开发列重复的「落码」及「数值」、勘误②段卸「勘误窗」、STORM-EV 段「record读方」→「读方」＝腾位补「增补 AUDIO-EV11（轮 30）」。
  - E-0340/E-0250/E-0313 开发/增补列：同族段区间压缩（WSIM-W13–W16 注记四–七／增补六–八 WSIM-EV15–17／WSIM-W11–W16 注记十一–十六／增补十–十四 WSIM-EV13–17／SPLAT-STRIP-EV9–11／SPLAT-STRIP-W12–W14 注记廿六–廿八——区间内各成员映射逐一为真）。
- 改后整格：E-0209 96/100·154/160；E-0221 39/100·158/160；E-0250 83/100·127/160；E-0313 76/100·124/160；E-0323 97/100·154/160；E-0340 90/100·128/160。

## 证据 ID／资源依赖
零 REA job、零新 E-ID、零 raw；消费对象＝f7abb09f 之后落库十窗的移交注记（e0340/e0250/e0313/e0221/e0323/e0209 各档＋audio-asset/battle/worldrender 三台账）；零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台、零 crates 触碰。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）
- `cargo test --workspace --test evidence_index_format`：**主树红＝非本窗面**（bin game_client 编译破＝CAM 窗在途件 windowed.rs/world_build.rs E0597，他窗域欠账不代修）；按 CAM-EV4/W14 同日先例走隔离树配方（`git -c core.autocrlf=false archive bf256a2f`＋叠加两 docs＋testdata Junction＋独立 target）：**6/6 EXIT=0**（`.local/index-w12/test-iso.log`）。
- 行尾守恒：EVIDENCE.md blob 三态混合逐行 CR 继承（非改动行逐字节断言全等）；TRACKS.md blob 纯 CRLF（77 行 77 CR）守恒；两文件工作树按已提交 blob 回填。
- 提交走 window_stage `--base bf256a2f` CAS；`git show --stat` 核清单＝EVIDENCE.md/TRACKS.md/任务记录三件零卷入。

## 未决项
- f7abb09f（前 INDEX-W12 窗）移交的 tr-battle.md 前沿行重写欠账已由 3127bd16 任务⑥清偿（cf88db85 订正行序）；本窗已把总览行 cell 推至 R271 现读。
- tr-battle.md:82「前沿与下一入口（battle 台账 R258）」系旧轮残迹（每轮前沿已迁顶部落码/已取证行）；W4 先例口径＝非活矛盾，本窗零触碰，归属对局线窗按需处置。
- 后续窗口（WSIM-EV18/menu E-0341EV5/CAM/compiler/render 第 80 轮等）落库后新欠行归下一索引窗；E-0209/E-0221 整格余量分别 4/2 字＝下窗若再补 token 大概率触发迁移节路线（届时须触 evidence 档，宜由具备档域写权的域窗或收班窗联袂处理）。
