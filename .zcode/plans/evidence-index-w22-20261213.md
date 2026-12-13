# 任务记录：INDEX-W22 EVIDENCE.md/TRACKS.md 索引 token 积量补登窗（2026-12-13）

## 目标
清 INDEX-W21（6f735a67）之后新落库四笔移交的索引 token 欠行积量。只动 docs/EVIDENCE.md、docs/TRACKS.md 两文件＋本任务记录。

## 开工对账
- fetch 后 HEAD＝b531f2b0（MENU-W24）；origin/main 同点零分歧。
- 任务书预判件存在性全核：f4aa6635（WSIM-W24 R306，12-13 15:26）、80c8d8d4（CAM-OVLEMPTY R305）、5ac8fdcb（CAM-OVLGATE2 R302）、订正笔链 89cf9daa/f17bb2b8/b3c8fa1e 全在且均落库于 W21 作业期（班中前移）＝W21 提交信息已证核销（L45 滚 R309、L54 滚 R309/R308、L53 滚 R231）＝简报积量线索 1 的 battle 线存量全部核销，真欠严格限定在 6f735a67 之后。
- `git log 6f735a67..HEAD --name-only -- docs/evidence/ docs/tracks/` 穷尽（无截断）＝四笔：
  - b531f2b0 MENU-W24 → e0341.md 消费注记十四＋tr-glue（菜单台账 R232 节落库）
  - 205ead72 RENDER-EV-89-C → e0223.md 消费注记八＋tr-render（render 台账第 89 轮节落库）
  - e0202be1 RENDER-EV-88 → e0223.md 增补节（第 88 轮）＋tr-render
  - 8d71f054 CAM-PATHTEX-W → 仅 tr-battle（零 docs/evidence 档边＝零 E-ID token；W20 ⑤ 核销口径）＋battle 台账 R306 节尾插
- 在途窗（WSIM-EV29/RENDER-EV-90-C/MENU-EV36）未落库＝零预登（任务书口径维持）。
- git status 归属不明未跟踪件（cam-finish-brief/ev30-c 系＝CAM 域）零触碰零卷入。

## 欠行集与落法（7 处手术）
EVIDENCE.md（2 行 3 处）：
1. E-0341 dev cell 等宽区间扩：「MENU-W12–W23 消费注记二–十三」→「MENU-W12–W24 消费注记二–十四」（W15 ① 同字数零增量；逐一映射 W12→二…W24→十四＝真，节名「消费注记十四（MENU-W24…菜单台账 R232」在档 e0341.md L1101 核实）。
2. E-0223 dev cell 95/100（原 96/100 加段必超＝格内微缩 W13 ② 同法）：卸「（详见档）」「（293324c）」「（12-11）」三导航词（提交号 293324c 与日期均在 e0223.md 节头 L124/L226 在档＝零信息损失）＋尾加「RENDER-EV-89-C消费注记八」（节名 e0223.md L530 核实）＝96→95/100。
3. E-0223 sup cell：「RENDER-EV-84a/85/86/87增补四节（12-13）」→「…/87/88增补五节（12-13）」（EV-88 增补节 e0223.md L474 核实＝第五节）＝113→116/160。

TRACKS.md（3 行 4 处）：
4. L45 TR-BATTLE 总览行 cell4 前沿注记：前沿值零变（tr-battle 顶部流水行最顶仍 L7＝R309 WSIM-W25，CAM-PATHTEX R306<R309 不改前沿）＝仅「R306 WSIM-W24」→「R306 双节 WSIM-W24/CAM-PATHTEX-W」保真（锚定串含 L45 特有尾「随注，12-13」）。
5. L53 菜单台账行 cell3：R231 摘要 → R232 摘要新写（menu 台账末节真身 L3635 `## R232（2026-12-13）MENU-W24 E-0341EV15 定谳面消费窗`）；随注链 R231/R230/R229。
6. L55 render 台账行 cell2：第87轮摘要 → 第89轮摘要新写（RENDER-EV-89-C 消费窗；render 台账末节真身 L1748）；随注链 第88/87/86/85轮。
7. L55 cell3：第86轮摘要 → 第88轮摘要新写（多轮连落 W20 ② 禁逐字滚动＝真次新轮节文新写，render 台账 L1739）；随注链 第87/86/85轮。
- L54 对局台账行两 cell 零变：R309/R308 维持（CAM-PATHTEX R306<R308＝按轮号语义 W21 ⑤ 不动）；cell2 尾随注「R306 WSIM-W24」同改双节注记保真（锚定串含 L54 特有尾「随注）」）。
- L53 cell5「轨道前沿见 tr-prefs.md」指针张力＝W17 ④ 待核清单同族＝登记窗不裁决零触碰。
- 索引头计数行零新 E-ID 不动。

## 证据 ID 与资源依赖
- 零 REA job 零新 E-ID（纯文档窗）；消费既有详情档节名核读：e0341.md L1101、e0223.md L474/L530。
- 台账真身读法（W21 ③ # 层级全查）：menu 台账 R232 节（L3635）、render 台账第 88 轮（L1739 `### `）＋第 89 轮（L1748 `### `）。
- tr-battle L7 顶部流水行（R309＝WSIM-W25）＝前沿读数权威。

## 实现范围
- 补丁脚本 `.local/index-w22/patch.py`（断言式：old 串唯一命中＋EVIDENCE 行格长三重锁 dev≤100/sup≤160/段≤45/50＋CR 计数守恒＋行数不变；--check/--apply/--blob/--blobtr 四模式）。
- blob 双侧同构核验：ev-base/tr-base（HEAD blob）→ 新 blob；盘面==新 blob 逐字节 True（EVIDENCE 122787B＝9413c80a…、TRACKS 22582B＝de75e49c…）＝W16 ② 盘面先写新字节＋BLOBFILE 提交形态。

## 验证结果
- dry-run：全断言过（首版 L45 old 串命中 2 次＝自检拦住＝L54 cell2 尾随注同串，拆双锚定串后过；「自检红先核自己钉值」先例）。
- apply 后复跑 --check 报红＝脚本自身模式缺陷（--check 复用手术 old 串，apply 后必 0 命中）＝W21 ④ 同款如实记录，权威验证走套件。
- cargo test --workspace --test evidence_index_format：6/6 ok EXIT=0（Compiling war3 一笔增量 40.30s＝他窗在途件未破编译）。
- 行尾守恒：EVIDENCE CR 398=LF 398 行 398；TRACKS CR 77=LF 77 行 77；两档均纯 CRLF 均匀零删行。
- blob 形核：HEAD 两 blob 均**纯 CRLF**（ev-base CR 398/tr-base CR 77）＝W8 ⑤ 记忆「EVIDENCE.md＋TRACKS.md 两 blob 均纯 CRLF」再证（公共纪律段「EVIDENCE/TRACKS 纯 LF」旧口径与此相抵＝以实测为准，配方记忆本窗已按 W8 ⑤ 读）。
- 全量未跑（多窗口令 2026-12-05）＝定向套件＋行尾守恒口径。

## 未决项
- E-0298 sup 159/160 贴顶预警维持（W19 ⑤＝下窗触该行须迁档路线）；E-0223 dev 95/100 sup 116/160（本窗后）；E-0341 dev 46/100 sup 150/160；E-0325 154/E-0279 153/E-0250 sup 155/E-0340 sup 150 预警维持。
- L53 cell5 tr-prefs 指针张力维持不裁决（W17 ④）。
- sweep 冻结＝本窗提交时 HEAD，其后落库窗 token 归下一登记窗。

## 账目
- docs/EVIDENCE.md（2 行 3 处）＋docs/TRACKS.md（3 行 4 处）＋本任务记录（LF）。
- 补丁脚本/blob 工作件留 .local/index-w22/ 不入仓。
- 他窗在途件零触碰零卷入。
