# 任务记录：INDEX-W16 EVIDENCE.md/TRACKS.md 索引 token 积量补登窗（2026-12-12）

## 目标
清 INDEX-W15（6905cca9）之后新落库各窗移交的 EVIDENCE.md/TRACKS.md 索引 token 欠行积量。只动 `docs/EVIDENCE.md`/`docs/TRACKS.md` 两文件＋本任务记录，零其他触碰；零 REA job 零新 E-ID 零 crates/ 触碰；零 War3.exe 启动/attach；零视觉判读；全量未跑（多窗口令 2026-12-05）。

## 开工对账
- 动前 certutil 实跑一致：War3.exe 487622df…5e0f2／Game.dll e04d1716…0c3a。
- 开工 HEAD＝3107e7f0（CAM-RIDE-W R279）；哨兵 clean。
- 任务书快照 HEAD 0a2f4bc4 之后班中并行落库两笔（ac7b8016 WSIM-EV20 R278、3107e7f0 CAM-RIDE-W R279）＝欠行集较任务书扩容，按「现读为准」并入。
- 行尾基线实测：两档 `git ls-files --eol`＝i/crlf w/crlf；HEAD blob CR 数＝EVIDENCE 398/398 行、TRACKS 77/77 行＝blob 纯 CRLF（与 2026-12-11 ERRATA-W 记忆口径一致，未按「blob=LF」旧惯性）。

## 欠行集定谳（3e5cf661→HEAD 逐笔核）
INDEX-W15（6905cca9）后落库 13 笔，移交索引 token 的欠行：
- 30297768 MENU-EV26＝E-0341 增补 EV6（事实㉘–㉟）→ EVIDENCE e0341 增补列欠。
- 7a77ce1a WSIM-EV19 R274＝e0340 增补十＋e0250 增补十六 → 两行增补列欠。
- a7a0cab3 AUDIO-EV12 轮32＝e0279 增补㉓ → E-0279 增补列欠。
- 65b4803b SPLAT-STRIP-EV12 第80轮＝e0313 增补 → E-0313 增补列欠。
- 0ce7ec2f MENU-W15 R214＝e0341 消费注记五 → E-0341 开发列欠。
- f4d574ab AUDIO-W14 轮33＝e0279 消费注记十五 → E-0279 开发列欠。
- d4800dae SPLAT-STRIP-W15 第81轮＝e0313 消费注记廿九 → E-0313 开发列欠。
- 7eeba42e WSIM-W18 R275＝e0340 消费注记九＋e0250 消费注记十八 → 两行开发列欠。
- ac7b8016 WSIM-EV20 R278＝e0340 增补十一＋e0250 增补十七 → 两行增补列欠（班中落库并入）。
- 1dfcad64 WORLD-STAY-W／03d65323 CAM-CONSOLE-GATE-W／b5947635／0a2f4bc4 两订正笔／3107e7f0 CAM-RIDE-W＝零新 E-ID 零 evidence 档新节＝只欠 TRACKS.md 台账末节索引/总览行同步。
- 在途不预登：MENU-EV27（ev27 系未跟踪件在途）、AUDIO-EV13（轮 34 未落库）。

## 实现范围
- docs/EVIDENCE.md（5 行 10 处）：
  - E-0250：开发列「WSIM-W11–W17 消费（注记十一–十七）」扩「WSIM-W11–W18 消费（注记十一–十八）」；增补列追加「增补十六–十七 WSIM-EV19–20（12-12）」。
  - E-0279：开发列「AUDIO-W7-W13消费注记八-十四」扩「AUDIO-W7-W14消费注记八-十五」；增补列追加「AUDIO-EV12增补㉓（12-12）」。
  - E-0313：开发列「SPLAT-STRIP-W12–W14 消费·注记廿六–廿八」扩「SPLAT-STRIP-W12–W15 消费·注记廿六–廿九」；增补列「SPLAT-STRIP-EV9–11（12-12）」扩「SPLAT-STRIP-EV9–12（12-12）」。
  - E-0340：开发列「WSIM-W11–W17 消费（注记二–八）」扩「WSIM-W11–W18 消费（注记二–九）」；增补列追加「增补十–十一 WSIM-EV19–20（12-12）」。
  - E-0341：开发列追加「MENU-W15 消费注记五」；增补列追加「EV6＝事实㉘-㉟（12-12）」。
- docs/TRACKS.md（5 行）：
  - TR-BATTLE 总览行前沿 cell：R275→R279（R278 WSIM-EV20／R277 CAM-GATE〔订正 R270→R277〕／R276 WORLD-STAY〔订正，原误登 R269〕／R275 W18／R273 W17 随注）＝核值防回退＋新轮同步。
  - 台账末节索引四行：菜单 R212→R214（MENU-W15；R213/R212 随注）；对局 R273→R279 末节＋副末节 R271→R275（R278/R277/R276/R274 随注）；世界渲染 第79轮→第81轮（SPLAT-STRIP-W15）＋副末节 第77轮→第80轮（EV12）；音频 轮31→轮33（AUDIO-W14）＋副末节 轮30→轮32（AUDIO-EV12）。
- 构造方式：blob 自 HEAD（3107e7f0）两档现 blob 出发逐行行尾继承（纯 CRLF 保持），替换全唯一命中断言；worktree 同步回写同一字节；提交走 `window_stage.py commit PATH=BLOBFILE`。

## 证据 ID / 依赖
- 零新 REA job 零新 E-ID。引用在档详情档现文：e0340.md 增补十/增补十一/消费注记九、e0250.md 增补十六/增补十七/消费注记十八、e0341.md 增补 EV6/消费注记五、e0313.md 增补（SPLAT-STRIP-EV12）/消费注记廿九、e0279.md 增补㉓/消费注记十五；四本台账末节现文（menu R213/R214、battle R278/R279、worldrender 第80/81轮、audio 轮32/33）；tr-battle/tr-glue/tr-render/tr-audio 前沿行现文。
- 详情档零触碰（e0340/e0250/e0341 域＝WSIM-EV20/MENU-EV27 已落库/在途面；e0279＝AUDIO-EV13 在途读可写不可——本窗只读未写）。

## 验证结果（定向；全量未跑——多窗口令 2026-12-05）
- 构造脚本双跑同哈希（自 HEAD 基点重放）；见提交信息实测哈希。
- 格长断言：改动行开发列整格≤100／增补列整格≤160／单段≤45/50 全过；evidence_index_format 套件实跑结果见提交信息。
- 行尾守恒：两档行数 398/77 不变；改动行行尾逐一继承；新旧 blob 全表纯 CRLF 零裸 CR/LF。
- git show --stat 核清单恰 3 件（EVIDENCE.md/TRACKS.md/本任务记录）。

## 未决项
- E-0209/E-0221 整格余量紧张＝下窗再补 token 大概率触发「索引行迁移」节路线（INDEX-W15 已登记，沿留）。
- MENU-EV27（R215）/AUDIO-EV13（轮 34）落库后 token 归下一索引窗。
- TRACKS.md 台账末节索引对其余轨道 token（TR-SHELL/STORM/FDF/WIN/PREFS/SAVE/NET/HARNESS 未覆盖轨道）＝无新轮零欠。
