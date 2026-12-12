# EVIDENCE-INDEX-W8 任务记录（2026-12-12，纯登记面收班窗）

## 目标

欠行补登（续 EVIDENCE-INDEX-W7 2fd1f718 基线）：diff 欠行清单→按登记格式两级格式与字数纪律补登
docs/EVIDENCE.md 索引 token→docs/TRACKS.md 总览指针行同步→回归锁 evidence_index_format 实跑全绿。
零 REA job、零新 E-ID、零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。

## 基线核验与开工对账

- 哈希动前 sha256sum 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`。
- 哨兵 clean（开工 HEAD `6b375c82`＝MENU-EV22 已收班，计入欠行范围）。
- diff 基线 `2fd1f718..HEAD`（W7 收敛点其后）收敛为两窗两档（`git diff --numstat` 实跑）：
  - `70911b30` AUDIO-W11（音频台账轮 27）：e0279.md +10（消费注记十二）；
  - `6b375c82` MENU-EV22（菜单台账 R203）：e0341.md +76（新档）。
  - docs/tracks/{tr-audio,tr-glue}.md 前沿行已由各窗自记＝本窗零触碰；crates/ 零触碰
    （AUDIO-W11 的 splatkeys.rs/套件属其窗行为件，索引消费 token 归本窗）。
- **任务书「已知欠 menu 线〔…＋e0271 增补…〕」陈旧项校正**：e0271.md 不在 diff 内＝W7 已登记其
  DOTA-START-W 消费注记三；MENU-EV22 对 e0271 仅查库复引（增补 `FUN_6f154da0` 兄弟体、事实①
  清扫环同族名）＝引用非新增档面，零重复登记。
- **任务书「e0253 未决⑫ 收口」实况核正**：收口记录在 e0341.md 事实⑤两处显式标注（`FUN_6f21a770`
  CreateTimerDialog 绑定核＝AGILE→`[dialog+0x28/0x2c]`；`FUN_6f3b44c0` TimerDialogSetTitle UI 写方＝
  度量对→折行 0.1f→`FUN_6f0aa130` SetText），非 e0253.md 追加段（e0253.md 零 diff）＝按 E-0253 行
  既有跨档 token 先例（`E-0328 U-M18/U-M10、E-0269 未决⑤闭`）落增补列引用 token「E-0341闭合⑫」
  （e0253.md L196 ⑫=timer/timerdialog 解析器体＋timerdialog UI 域〔FUN_6f21a770/6f3b44c0〕＝收口域对应）。
- battle 线核余量＝零：R251 已由 W7 补登（E-0340 开发列＋E-0247 增补列）；battle-parity-ledger 末节
  现读仍 R251、其后无新节；E-0340EV3 未收班零台账节＝零预登。
- TRACKS 指针以台账真身现读为准：menu-parity-ledger 末节 R203、audio-asset-ledger 末节轮 27、
  battle-parity-ledger 末节 R251（逐节头实读）。
- 在途未收班刀（E-0340EV3／LOADCHAIN-EV3／P3-GLUE-W／COUNTDOWN-W 等；盘面 render walk·mod／
  tick_exec state.rs M 件＋plan-sess 未跟踪件）token 勿预登＝本窗零触碰零卷入。

## 欠行清单与补登（一次写对）

docs/EVIDENCE.md 头计数一行＋两行整行替换＋一行插入（近顶处置＝裸 token 压缩，压缩内容均在详情档可溯）：

| 行 | E-ID | 列 | 改动 | 格读数 |
|---|---|---|---|---|
| 27 | （头） | — | `## 证据索引（338 条）`→`339 条`（E-0341 新行同步计数） | — |
| 284 | E-0253 | 增补 | ＋`E-0341闭合⑫`（6b375c82 R203；跨档 token＝本行既有先例同形） | 增补 148→158/160 |
| 310 | E-0279 | 开发 | ＋AUDIO-W11 消费 token（轮 27 消费注记十二＝splatkeys 删同名早退段＋query 名门双门＋套件 V6–V10 五测 15→20）；压缩＝`AUDIO-W7/W8/W9/W10消费注记八-十一`→`AUDIO-W7-W11消费注记八-十二`（CAT-W/W5R 在 e0279.md 在档可溯＝grep 实测 CAT-W 1 hit／W5R 5 hits） | 开发 89→82/100 |
| 371（插） | E-0341 | 新行 | `对局开始倒计时 UI 面`（标题=详情档冒号前主名 12 字）／部分证据／未开发（纯取证零 crates）／2026-12-12／增补空／[e0341.md](evidence/e0341.md)；ID 升序紧随 E-0340 | 开发 3/100；增补 0/160 |

E-0231／E-0247／E-0271／E-0338／E-0340 等其余格零触碰（无新档面增补）。EVIDENCE.md 行数 397→398。

docs/TRACKS.md 两行整行替换：

| 行 | 改动 |
|---|---|
| 53 | 菜单台账末节 R202→R203（MENU-EV22 一句话＝台账真身 R203 节回填，含 E-0341 定谳四件＋TimerDialog 收口；R202 DOTA-START-W 随注） |
| 56 | 音频台账末节 轮26→轮27（AUDIO-W11 一句话＝真身轮 27 节回填；轮 26 AUDIO-EV9 随注） |

对局台账行 L54 与 TR-BATTLE 总览行 L45 括注已 R251＝核余量零触碰。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05；纯登记窗零 crates 触碰故 cargo check 不适用〕）

- 补丁脚本 `.local/evidence-index-w8-20261212/patch_index_w8.py`（断言式：旧子串全档唯一命中＋
  EVIDENCE.md 纯 CRLF 保形＋evidence_index_format.rs 同款规则预检〔表结构连续/头计数/ID 升序/
  标题 56/状态枚举/单段 45·50/整格 100·160/链接在档〕，基线 338 行先全绿再补）。
- 班中自检红 2 笔全自身脚本笔误，修正后 DRY-RUN PASS：
  1. 分列器把 UTF-8 **字节偏移**当 Python str **字符偏移**切片（Rust 版 `&line[start..i]` 为字节
     切片语义）→E-0001 首行分列错位假红「状态非枚举」＝改 bytes 域切分逐段 decode 修正；
  2. 内联 `python -c` 反斜杠被 shell 剥离 SyntaxError＝落脚本文件执行（在档坑族）。
- `--apply` 落盘＝`git diff --numstat`＝EVIDENCE.md 4/3（头计数＋两行整行替换＋一插行）＋
  TRACKS.md 2/2（纯整行替换）。
- HEAD/WT 逐行字节比对（verify_w8.py，difflib bytes 通道）：差异行恰 EVIDENCE.md
  [27, 284, 310, 插 371]／TRACKS.md [53, 56]，零其他行变动。
- 行尾守恒双查（脚本断言＋独立 python 复核）：EVIDENCE.md 398 CRLF/bare_LF=0/lone_CR=0、
  TRACKS.md 77 CRLF/bare_LF=0/lone_CR=0（CRLF 固有 trailing-whitespace 旗走守卫⑤直通保形）。
- 回归锁实跑＝`cargo test -p war3 --test evidence_index_format --no-run` EXIT=0（增量 0.40s；
  工具链 D:/c-migrated 口径），exe 拷 `%TEMP%\evidence-index-w8\` 执行 cwd=项目根＝
  **6/6 全绿 0 failed（0.01s）**。
- 补后格读数（脚本 precheck 输出）：E-0253 开发 100（前置满格非本窗改动）／增补 158·
  E-0279 开发 82/增补 151·E-0341 开发 3/增补 0——全在限。

## 账目

- `docs/EVIDENCE.md`（头计数＋两行整行替换＋一行插入）＋`docs/TRACKS.md`（两行整行替换）＋
  任务记录 `.zcode/plans/evidence-index-w8-20261212.md`（新件 LF）。
- 补丁/复核脚本留 `.local/evidence-index-w8-20261212/`（不入仓，W5/W6/W7 同配方）。
- 提交＝`scripts/window_stage.py commit`，按任务圈定三件；他窗在途件零卷入。

## 未决/沿留

- 零新增未决。
- 近顶预警（下一轮增补归属窗先按瘦身纪律迁段或裸 token 压缩）：E-0231 增补 159/160（W6 预警维持，
  本窗未触碰）、E-0247 增补 155/160、E-0279 增补 151/160、E-0338 开发 91/100（四条 W7 预警维持）＋
  **本窗新增：E-0253 增补 158/160（＋10）且开发列已满格 100/100（前置满格非本窗改动）**。
- sweep 收敛于 HEAD=`6b375c82`；其后再落库窗 token 归下一登记窗。
