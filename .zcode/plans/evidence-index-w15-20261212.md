# INDEX-W15 EVIDENCE.md/TRACKS.md 索引 token 积量补登窗（2026-12-12）

## 目标
清自 INDEX-W13（3e5cf661）之后新落库各窗移交的索引 token 欠行积量；只动 docs/EVIDENCE.md 与 docs/TRACKS.md（＋本任务记录），零其他触碰。纯索引面：零 REA job、零新 E-ID、零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 开工对账
- 动前 certutil 实跑一致：War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`／Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`（testdata\WarcraftIIIFrozenThrone\ 下）。
- 哨兵 clean；开工 HEAD `5c3da052`（WSIM-W17，与任务书引用一致）。
- **班中 HEAD 前移一笔**：`095b1f99`（AUDIO-W13 音频台账轮 31）并行落库，其索引 token 同归收班窗（提交信息明记「EVIDENCE.md/TRACKS.md 索引 token 归收班窗」）→ 欠行集由三笔扩四笔；两 HEAD 间 EVIDENCE.md/TRACKS.md blob 哈希核验一致（`5fbeeda2…`/`f53eaeb0…`，AUDIO-W13 零触碰索引两档），blob 构造基点换绑 095b1f99。
- .zcode/plans/ 无 evidence-index-w14/w15 记录文件占用，任务书名 INDEX-W15 保号落库（W14 号空缺未见落库痕，按任务书名实取 W15）。

## 欠行集定谳（逐档现读 vs 索引现行比对）
INDEX-W13 之后落库恰四笔：`f6433f64`（MENU-EV25 R212）、`7c81745d`（WSIM-EV18 R272）、`5c3da052`（WSIM-W17 R273）、`095b1f99`（AUDIO-W13 轮 31）。

前序核漏（防重复补登，均已由 INDEX-W13 登记，本窗跳过）：
- R269/R270/R271＝E-0340 增补六–八 WSIM-EV15–17／E-0250 增补十–十四 WSIM-EV13–17／TRACKS TR-BATTLE 总览前沿 cell R271——在档。
- E-0313 SPLAT-STRIP-W12–W14 消费·注记廿六–廿八＋SPLAT-STRIP-EV9–11——在档（含 bf256a2f 第79轮，INDEX-W13 班中并入欠行集时登记）。
- E-0221 增补 AUDIO-EV11（轮 30）＋TRACKS 世界渲染行第79轮/音频行轮 30——在档。
- MENU-EV25 的 tr-glue.md 前沿行 ⓪212 前置＋待取证⑨闭账行、WSIM-EV18/W17 的 tr-battle.md 前沿行 R272/R273、AUDIO-W13 的 tr-audio.md 两行锚替换——轨道档各窗自更新已落，轨道档非本窗文件域零触碰。

## 实现范围（实际改动清单）
### docs/EVIDENCE.md（4 行 7 处替换；blob 自 HEAD 出发逐行行尾继承，PATH=BLOBFILE 提交）
- **E-0250**（3 处）：开发列「增补六落码待验；增补七落码待验；增补八落码待验」三段并「增补六–八落码待验」（成员映射逐一为真）＋「WSIM-W11–W16 消费（注记十一–十六）」扩「WSIM-W11–W17 消费（注记十一–十七）」；增补列尾部追加「；增补十五 WSIM-EV18（12-12）」（拟议行 e0250.md:1573）。
- **E-0279**（1 处）：开发列「AUDIO-W7-W12消费注记八-十三」扩「AUDIO-W7-W13消费注记八-十四」（W7→八…W13→十四 逐一映射；等宽零增量；e0279.md 消费注记十四＝095b1f99 落档，无拟议行按现行区间压缩惯例扩）。
- **E-0340**（2 处）：开发列格内微缩腾位＋区间压缩＝卸「登记面级 」「详见档；」冗词＋「WSIM-W11/W12 消费（注记二/三）」与「WSIM-W13–W16 消费（注记四–七）」并「WSIM-W11–W17 消费（注记二–八）」（W10→注记一…W17→注记八 逐一映射为真；INDEX-W13 格内微缩先例，token 指航值保全·详情档原文零改动）；增补列尾部追加「；增补九 WSIM-EV18（12-12）」（拟议行 e0340.md:410）。
- **E-0341**（1 处）：增补列尾部追加「；EV5＝事实㉑-㉗（12-12）」（E-0341 增补 EV5＝MENU-EV25 R212；e0341.md 无拟议行，按现行 EV 增补 token 格式补）。

### docs/TRACKS.md（4 行；同 blob 法构造）
- TR-BATTLE 总览行前沿 cell：「前沿行现读 R271＝WSIM-W16 消费窗；R270 WSIM-EV17／R269 WSIM-W15 随注」→「前沿行现读 R273＝WSIM-W17 消费窗；R272 WSIM-EV18／R271 WSIM-W16 随注」。
- 台账末节索引菜单行：末节 R211（MENU-W14）→R212（MENU-EV25）节文（MENU-EV25 台账移交兑现；R211 文卸除，浓缩要点入新末节随注「R211 MENU-W14 随注」）。
- 台账末节索引对局行：末节 R271（WSIM-W16）→R273（WSIM-W17）节文；副末节 R265（CAM-FINISH-W）→R271 文平移（WSIM-W17 台账移交「TRACKS.md 台账末节索引 3 行」兑现）。
- 台账末节索引音频行：末节轮 30（AUDIO-EV11）→轮 31（AUDIO-W13）节文；副末节轮 29→轮 30 文平移（AUDIO-W13 移交兑现）。

## 证据 ID 与依赖
- 消费既有登记（零新 E-ID 零重证）：E-0340 增补九＋消费注记八（e0340.md 在档）、E-0250 增补十五＋消费注记十七（e0250.md 在档）、E-0341 增补 EV5（e0341.md 在档）、E-0279 消费注记十四（e0279.md 在档）。
- 轮号与账面来源：battle 台账 R272/R273 节、menu 台账 R212 节、audio 台账轮 31 节（均在档实读）。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）
- 构造脚本 `.local/index-w15/build_blobs.py`：自 HEAD blob 出发逐行行尾继承，7＋4 处替换全部唯一命中断言；**双跑同哈希** evidence blob `d6a8c0834530e0933129dbb11e2d2a67337fb71955d7ba962c07df8174bafc7b`／tracks blob `2d65a3fb43edfc29a586bfb84a30682e44dcc2200faccdeeb50da04b0e4a417f`。
- 改后格长三重断言全过（脚本内）：E-0250 dev 69/100·sup 149/160；E-0279 dev 82/100·sup 119/160；E-0340 dev 58/100·sup 149/160；E-0341 dev 69/100·sup 53/160；单段最长 24（≤45/50）。
- `cargo test --workspace --test evidence_index_format`＝**6/6 全绿 EXIT=0**（主树直跑两轮：格改前预检一轮、终版一轮；Compiling war3 一次＝他窗在途件未破编译；日志 .local/index-w15/test_eif2.log）。
- 行尾守恒（`.local/index-w15/eol_check.py` 独立核验）：EVIDENCE 398 行/TRACKS 77 行行数不变；改动行行尾后缀逐一继承（EVIDENCE [280,309,369,370]、TRACKS [44,52,53,55]）；新旧 blob 全表纯 CRLF（CR=LF=CRLF 对，零裸 CR/LF 零翻动）；`git ls-files --eol` 两档 i/crlf w/crlf 维持。
- `git show --stat` 核清单：恰 3 件（EVIDENCE.md/TRACKS.md/本任务记录）。
- **全量未跑（多窗口令 2026-12-05）**：纯索引面零 crates 触碰，cargo 仅跑 evidence_index_format 定向套件。

## 未决项
- 无索引面未决。EVIDENCE.md 文件头注释仍写「EVIDENCE.md HEAD blob 行尾三态混合」——当前两 blob 实测均纯 CRLF（INDEX-W15 实读），该注释属 window_stage.py 文件头描述非索引内容，零触碰留档；后续索引窗如遇混合 blob 按 PATH=BLOBFILE 逐行继承配方执行即可。
- E-0209/E-0221 整格余量紧张（INDEX-W13 移交：E-0209 96/100·154/160、E-0221 39/100·158/160 后又落 AUDIO-W13 相关 token 于 E-0221？——本窗核读 E-0221 现行 153→158 字（INDEX-W13 改后），AUDIO-W13 零新增补段故本窗零触碰；下窗再补 token 大概率触发迁移节路线，涉 evidence 档写权宜域窗联袂。

## 他窗在途件零触碰零卷入
compiler 系四 M 件、audio 系 splatkeys.rs＋audio_splatkeys_e0279.rs（AUDIO-W13 已落库后仍留盘面改动＝后续窗域）、world_build.rs/terrain/windowed＋cam-finish-brief（CAM 窗域）、evidence/{jobs,raw}/ev26-*＋e0341.md/tr-glue.md（MENU-EV26 在途）、e0340.md/e0250.md/tr-battle.md/battle 台账（WSIM-EV19 取证窗在途）——本窗全零触碰。
