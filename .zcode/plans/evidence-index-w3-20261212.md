# EVIDENCE-INDEX-W3 任务记录（2026-12-12）

## 目标

EVIDENCE 索引补登窗（纯登记面）：diff 欠行补登＋E-0325 增补格迁段＋docs/TRACKS.md 台账末节指针同步；零 REA job、零新 E-ID、零 crates/ 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 开工对账

- 基准哈希动前 sha256sum 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`（certutil 引号形）。
- `python -I scripts/window_stage.py sentinel --fix`＝SENTINEL: clean；开工 HEAD `1eb2fcc2`（BRIDGE-FIX-W2 已收班落库）。
- 在途窗未收班刀零预登：WSIM-EV11（ws18* jobs/raw 未跟踪在途）、RUSTFMT-RESTORE-W（walk.rs/render·mod 等在途 M）。**班中 HEAD 前移一笔：PREFS-BAND-W 收班落库（311f6c1b，菜单台账 R200，登记 e0287.md 消费注记四）**＝该笔按「已收班」转欠行补登（增量编辑，见下），其余在途维持零预登；311f6c1b 经 `git show --name-only` 核对零触及 docs/EVIDENCE.md/docs/TRACKS.md/docs/evidence/e0325.md＝本窗三共档编辑基线未动（其账目亦明示 EVIDENCE/TRACKS 不在其文件域）。

## 欠行清单（盘面 diff 实际为准；任务书所列仅起点）

对账方法＝近窗提交逐笔 `git show --name-only` 对 `docs/evidence/*.md` 触及清点，再逐行对照 docs/EVIDENCE.md 索引现状；逐档尾部节头 grep 复核（e0231/e0247/e0240/e0277/e0279/e0287/e0313/e0325）：

| 线 | 行 | 欠行（来源提交） | 处置 |
|---|---|---|---|
| 对局 | E-0231 | R243 WSIM-W7（dcd1beba：消费注记六＋勘误注记一 WS28 三键 LE）、R244 WSIM-EV10（7cff4e84：WS30 增补）、R245 WSIM-W8（6f2e3abc：消费注记七＋勘误注记二四件） | 开发列 `WSIM-W/W2–W6` 扩 `W2–W8`（99→99）；增补列补 W7 勘误注记一／EV10 WS30／W8 勘误注记二三 token（159→149） |
| 对局 | E-0247 | WSIM-W7 勘误注记一（36B→满写窗 0x2C）＋PROBE-E0247-W 对拍注记一（7b88e99f） | 补二 token（159→155） |
| 对局 | E-0240 | PROBE-E0247-W 勘误登记二（7b88e99f） | 补一 token（65→92） |
| 菜单 | E-0277 | R198 MENU-EV19（1023bbee：增补事实⑧⑨＋消费终核）＋R199 MENU-EV20（e14153d3：增补三） | 补二 token（33→81） |
| 菜单 | E-0287 | MENU-EV19 消费终核＋MENU-EV20 增补 E＝事实⑳㉑㉒；**班中增量：PREFS-BAND-W（311f6c1b R200）消费注记四** | 补二 token（128→157，零压缩不带日期保余量）；开发列补消费 token（65→91） |
| 音频 | E-0279 | 轮 20 AUDIO-EV6（7eafe16d：增补⑱）＋轮 21 AUDIO-W6（c9cf43e5：消费注记七） | 开发列 W5R 扩 W6＋dev0 去「落码」二字保整格（98→99）；增补列补 EV6 token（157→132） |
| 渲染 | E-0313 | **零欠**（开发列注记廿五／增补列 EV8 与 w44 第 73 轮盘面同步；e0313.md 注记廿五 grep 在档） | 不动 |
| 菜单 | E-0108 | **零欠**（ERRATA-W 勘误（12-11）token INDEX-W2 已登） | 不动 |

零索引影响提交复核：bdb56b76（AUDIO-W6 即落即勘，仅 .zcode）、2059a382/1eb2fcc2（BRIDGE-FIX-W/W2，零 docs/evidence）、ERRATA-BATTLE-W 16cedc0a（e0247.md 注释消化 bullet 落在勘误注记一节内＝随该节 token 覆盖，裁定不另立 token）。

## 迁段明细（E-0325）

- 增补列整格 160 整零余量（INDEX-W2 预警）→ 最旧段「让号E-0323→E-0325」迁出至 `docs/evidence/e0325.md` 新节「## 索引行迁移（2026-12-12 EVIDENCE-INDEX-W3 迁段）」（防丢差量照录＋指回档头「任务与开工核」让号全录 bullet——该事实正文原本就在档）；迁后增补列 144 字。零事实改动。
- 新节置文件尾追加（该档逐窗尾追加惯例），不动 2026-12-10 既有迁移节（节头「迁移节不续写」遵行）。

## 压缩纪律说明（超限行处置裁定）

E-0231/E-0247/E-0279 增补列已 157–159 近顶格，补 token 必超 160 上限；本刀允许触碰面不含三行详情档（无法走「迁入详情档『索引行迁移』节」正道），故按 2026-12-10 索引瘦身二同款纪律**就地压缩**：被压旧段改写为「E-ID+增补号/窗口码」裸 token（日期一并去除），事实与日期正文全在详情档对应增补/勘误节（token 即指针），零事实损失；新欠行 token 带日期。被压旧段原文可由本提交父版（`1eb2fcc2` 的 docs/EVIDENCE.md）与本提交 diff 全文回取。E-0287 未超限＝零压缩。

## TRACKS.md 同步（台账末节索引三行，其余未动）

- 菜单行 R197→**R200**（先写 R199，班中 PREFS-BAND-W 落库后增量改指 R200＝PREFS-BAND-W 写码窗行，R199 MENU-EV20 取证随注）。
- 对局行 R242→R245（WSIM-W8；含 R244 WSIM-EV10 WS30 一句）。
- 音频行 轮 19→轮 21（AUDIO-W6；含轮 20 AUDIO-EV6 一句）。
- 世界渲染行第 73 轮＝台账真身末节一致，未动。

## 验证结果

- `cargo test -p war3 --test evidence_index_format`：**6/6 全绿 EXIT=0 两轮**（首轮七行补登后；次轮 R200 增量补记后；`--no-run` 后 exe 拷用户 Temp 执行〔本机 target 内禁执行测试 exe〕；exe 构建时间 2026-12-12 09:05，cwd=项目根读编辑后 docs/EVIDENCE.md）。
- 行尾守恒双查（python 字节普查，编辑前后各一遍）：docs/EVIDENCE.md 纯 CRLF 396 行/0 bare LF；docs/TRACKS.md 纯 CRLF 78 行/0 bare LF；docs/evidence/e0325.md 纯 LF 1134→1139 行/0 CRLF。三档形与编辑前一致，仅行内增量。
- `git diff --stat`：docs/EVIDENCE.md 7+/7−（七行；E-0287 开发列增量与其增补列补 token 同行＝diff 计一行）、docs/TRACKS.md 3+/3−、docs/evidence/e0325.md 5+/0−＝触及面精确无卷入。
- 编辑通道＝python 字节级手术脚本（`.local/evidence-index-w3/apply_evidence.py`、`apply_e0325_tracks.py`，新旧串逐一 assert 基线，dry-run 测长全 OK 后 --apply；工具脚本留 .local 不入仓）——规避 Edit 工具整文件行尾归一风险（EVIDENCE.md 纯 CRLF blob 异类）。
- 全量未跑（多窗口令 2026-12-05）。

## 账目

docs/EVIDENCE.md（七行补登＋E-0325 迁段）、docs/evidence/e0325.md（迁移节承接追加 5 行）、docs/TRACKS.md（三行指针）、本记录新件（纯 LF）；`.local/evidence-index-w3/` 两脚本（本地产物不入仓）。他窗在途件（WSIM-EV11 ws18 系、PREFS-BAND-W loading_band 系、RUSTFMT-RESTORE-W 在途 M 件、plan-sess_30216a08）零触碰零卷入。
