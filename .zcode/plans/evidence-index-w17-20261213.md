# 任务记录：INDEX-W17 EVIDENCE.md/TRACKS.md 索引 token 积量补登窗（2026-12-13）

## 目标
清 INDEX-W16（dd4d9b60）之后新落库各窗移交的索引 token 欠行积量；只动 `docs/EVIDENCE.md`/`docs/TRACKS.md` 两文件（＋本任务记录）。纯索引面：零 REA job、零新 E-ID、零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 证据 ID 与依赖（查库先行·零重复取证）
消费既有登记，零新取证：
- `ce98604f`＝AUDIO-EV13 取证窗（音频台账轮 34）：e0279.md 增补㉔①–⑤（写方缺省支站级/同名交互/语料普查/模型向量族 D1–D6）。
- `80dbe7f6`＝MENU-EV27 取证窗（菜单台账 R215）：e0341.md 增补 EV7（事实㊱–㊸＋勘误裁定三/四）。
- `85533752`＝WSIM-W19 消费窗（battle 台账 R280）：e0340.md 消费注记十＋e0250.md 消费注记十九。
- `ac374a31`＝AUDIO-W15 消费窗（音频台账轮 35）：e0279.md 消费注记十六。
- `e624b551`＝MENU-W16 消费窗（菜单台账 R216）：e0341.md 消费注记六（任务书未预见，班中新增落库，按「现读为准」并入）。
- `912f2926`＝CAM-PANO-W 验证窗（battle 台账 R281）：零 e-doc 写零新 E-ID（消费 E-0323 既有面）＝零 EVIDENCE 欠行，只欠 TRACKS 台账指针。

## 开工对账
- 动前 certutil 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`。
- 哨兵 clean；开工 HEAD＝`912f2926`（CAM-PANO-W R281）。
- 任务书快照 HEAD＝ac374a31，班中在其后已落库 e624b551（MENU-W16）与 912f2926（CAM-PANO-W）两笔＝欠行集较任务书扩容，按「现读为准」并入。
- 台账末节现读：menu R216／battle R281／audio 轮 35＝本窗纯索引不取台账号，零撞号。
- 盘面在途件：`?? .zcode/plans/cam-finish-brief-20261212.md`（CAM 窗未跟踪件）＝域外零触碰。
- 基 blob 哈希核对：EVIDENCE.md `6f4780b3…`／TRACKS.md `4eb420d6…`＝与 INDEX-W16 落库记录一致＝两档自上索引窗后零他窗触碰。

## 实现范围（欠行集定谳）
### EVIDENCE.md（4 行 6 处）
- E-0250 开发列：「WSIM-W11–W18 消费（注记十一–十八）」→「WSIM-W11–W19 消费（注记十一–十九）」（等宽零增量）。
- E-0279 开发列：「AUDIO-W7-W14消费注记八-十五」→「AUDIO-W7-W15消费注记八-十六」（等宽零增量）；增补列：「AUDIO-EV12增补㉓（12-12）」→「AUDIO-EV12–13增补㉓-㉔（12-12）」（连续逐一映射＝EV12=㉓/EV13=㉔；整格 142→147＝追加形会 163 超限故压段，AUDIO-EV4–EV8 带内先例同形）。
- E-0340 开发列：「WSIM-W11–W18 消费（注记二–九）」→「WSIM-W11–W19 消费（注记二–十）」（等宽零增量）。
- E-0341 开发列：追加「；MENU-W16 消费注记六」（86→98）；增补列：追加「；EV7＝事实㊱-㊸（12-12）」（72→86，逐 EV 独段先例同形）。

### TRACKS.md（4 行 6 处）
- TR-BATTLE 总览行前沿 cell：R279→R281（R280 WSIM-W19／R279 CAM-RIDE-W／R278 WSIM-EV20／R277 CAM-CONSOLE-GATE-W〔订正 R270→R277〕／R276 WORLD-STAY-W〔订正，原误登 R269〕／R275 WSIM-W18 随注；订正注记防回退保留，R274/R273 老化出窗）。
- 台账末节菜单行：R214→R216 节文（MENU-W16 移交兑现；R215 MENU-EV27／R214 MENU-W15 随注）。
- 台账末节对局行：末节 R279→R281 节文·副末节 R275→R280 平移（CAM-PANO-W/WSIM-W19 移交兑现；R279 CAM-RIDE-W／R278 WSIM-EV20 随注）。
- 台账末节音频行：末节 轮33→轮35 节文·副末节 轮32→轮34 平移（AUDIO-W15/AUDIO-EV13 移交兑现；轮 33 AUDIO-W14 随注）。
- 世界渲染行（第 80/81 轮）零新轮＝零改动。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05；纯文档零行为〕）
- 补丁守卫全绿：旧串全档唯一命中 12/12；改动行外逐字节==HEAD；行数/CR 数守恒（EVIDENCE 398 行 CR=398、TRACKS 77 行 CR=77 不变）；改动行恰 EVIDENCE[281,310,370,371]/TRACKS[45,53,54,56]；blob 自 HEAD `912f2926` 逐行行尾继承（PATH=BLOBFILE）。
- 格宽断言全过：E-0250 开发 69/100·增补 127/160；E-0279 开发 82/100·增补 145/160；E-0340 开发 58/100·增补 129/160；E-0341 开发 99/100·增补 87/160；改动段最长 25/50。
- `cargo test --workspace --test evidence_index_format`＝**6/6 全绿 EXIT=0**（主树直跑；日志 `.local/index-w17/test-guard.log`）。
- 双跑同哈希：evidence `f71ce389b5e6ebc6552316f74a56d5d9e5b6bff8f2520f5cb6cbc4660391fabd`／tracks `8a8a41896dc665ed60563e808a13ce2a28859675b258218ee878fd1ad586633e`（两跑逐字节一致）。
- 提交后 `git show --stat` 核清单恰 3 件＝docs/EVIDENCE.md＋docs/TRACKS.md＋本记录。

## 未决项/沿留移交
- E-0209/E-0221 整格余量紧张（INDEX-W15 沿留维持）：下窗触及时按 EVIDENCE.md「登记格式」索引行迁移节路线处理（涉 evidence 档写权宜与域窗联袂）。
- tr-battle.md「前沿与下一入口」行滞留 R258（对局写码窗只 prepend 流水行未回写该行）：本窗总览行现读口径＝顶部流水行（R281）不受影响；登记不代修，归对局窗顺手面/收班窗裁定。
- 台账末节菜单行「轨道前沿见 docs/tracks/tr-prefs.md」指针与 tr-glue.md 现载第 216 轮前沿的归属出入：待核清单既有 #2 同族（菜单线跨 tr-glue/prefs 归属），本窗不裁决不改。
- WSIM-EV21 取证窗（e0340/e0250 增补）与后续轮 token 归下一索引窗（R217/R282/轮 36 起）。

## 账目
- `docs/EVIDENCE.md`（4 行 6 处，纯 CRLF 保形）
- `docs/TRACKS.md`（4 行 6 处，纯 CRLF 保形）
- `.zcode/plans/evidence-index-w17-20261213.md`（本记录，新件 LF）
- 补丁脚本/blob/日志留 `.local/index-w17/` 不入仓。
