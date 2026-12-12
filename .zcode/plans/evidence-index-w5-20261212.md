# EVIDENCE-INDEX-W5 索引欠行补登窗（2026-12-12，纯登记面）

## 目标

续 INDEX-W4（f625f7b3）基线的 docs/EVIDENCE.md 欠行补登＋docs/TRACKS.md 总览指针行同步。零 REA job、零新 E-ID、零 crates/ 触碰、零视觉判读、零 War3.exe 启动/attach/运行期探针。

## 开工对账（现读为准）

- 哈希动前 sha256sum 实跑一致：War3.exe `487622df…5e0f2`、Game.dll `e04d1716…0c3a`。
- 哨兵 clean（`python -I scripts/window_stage.py sentinel --fix`）；开工 HEAD `afedef6d`。
- `git fetch origin` 成功；本地 main 领先 origin/main（behind=0），无外来新基。
- 任务书「已知欠」两处陈旧、按盘面 diff 实际校正：
  - battle R247 E-0340 新档行——W4（f625f7b3）班中收班增量已插表尾（含索引头计数 337→338 与三处违例修正），本窗无需再动；
  - audio 轮 23 AUDIO-EV8 增补⑳ token——W4 ⑹已补登，本窗无需再动。
- 实际欠行＝`git diff --stat f625f7b3..HEAD -- docs/evidence/` 穷尽四件零索引 token：e0231.md（+28＝WS32＋勘误注记三）、e0250.md（+4＝勘误注记 ε 定谳）、e0277.md（+12＝增补注事实⑧⑨体级指针）、e0287.md（+74＝增补 F 事实㉓–㉗）。

## 补登清单（EVIDENCE.md 4 行改写，行数不变 397→397）

1. E-0231 增补列＋`WSIM-EV12勘误注记三；WSIM-EV12 WS32＝旁站闭账·一旗两测（12-12）`；同格 WSIM-EV11 WS31 段收裸 token（其描述「沿留全谱清账·双阈值源定谳」日期事实在 e0231.md 各节头，W4 同配方）。格 133→157。
2. E-0250 增补列＋`WSIM-EV12 勘误注记＝ε 记法定谳（12-12）`；WSIM-EV11 对账注记段收裸 token。格 135→156。
3. E-0277 增补列＋`MENU-EV21 增补注＝⑧⑨体级指针（12-12）`；MENU-EV19/MENU-EV20 两段收裸 token。格 90→103。
4. E-0287 增补列＋`MENU-EV21 增补F`；同格 E-0287D 消费注记／E-0287EV2 九沿留清账／沿留③④收口 三段去日期裸 token 化（日期在 e0287.md L213/L273/L558 节头，零信息损失）——直加即 171 超 160 上限，按 2026-12-10 瘦身二纪律压缩后 157→151。

## TRACKS.md 指针同步（3 行改写，行数不变 77→77）

- L45 TR-BATTLE 总览行前沿括注：「已按台账 R246 重写＝WSIM-EV11」→「已按台账 R248 重写＝WSIM-EV12」（tr-battle.md 前沿行现读已由 WSIM-EV12 按 R248 重写，盘面核验在档）。
- L53 菜单台账行：末节 R200（PREFS-BAND-W）→ R201（MENU-EV21）一句话现状；指针 `tr-glue.md`→`tr-prefs.md`（前沿行现读＝MENU-EV21 按 R201 重写 tr-prefs.md 前沿行；R200 原指针 tr-glue 与其 tr-prefs 消费窗归属不符，随本行一并矫正）。
- L54 对局台账行：末节 R247（BATTLE-NATIVE-EV）→ R248（WSIM-EV12）一句话现状（班中改号随注）。
- 音频行（轮 23）/世界渲染行（w44 第73轮）核验＝台账真身同节零改动，不动。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- 补丁脚本 `.local/evidence-index-w5-20261212/patch_index_w5.py`（不入仓）：七处旧串全文唯一命中断言→内置回归锁同源自检（标题/状态枚举/日期/单段≤45·50/整格≤100·160/链接/计数/行序全表 338 行复算）→CRLF 守恒断言；dry-run 首跑抓红 1 笔＝E-0287 直加 171 超 160（本窗预估偏差），按先例压缩后复跑 DRY-RUN PASS，`--apply` 落盘。
- `git diff --numstat`＝EVIDENCE.md 4/4、TRACKS.md 3/3（纯改写零增删行，方向正确）。
- 行尾守恒双查：脚本内断言＋独立 python 复核＝EVIDENCE.md 397 CRLF/bare_LF=0/lone_CR=0、TRACKS.md 77 CRLF/bare_LF=0/lone_CR=0；`git ls-files --eol`＝i/crlf w/crlf 双档。`git diff --check` 的 trailing whitespace 旗＝CRLF 文件固有形（W4 同形，window_stage 守卫⑤直通保形）。
- 回归锁实跑：`cargo test -p war3 --test evidence_index_format --no-run` EXIT=0（target\debug\build\war3/d508931288dd7489\out\）；exe 拷用户 Temp 子目录 `%TEMP%\evidence-index-w5\`、cwd=项目根执行＝**6/6 全绿**（0 failed）。

## 账目

- `docs/EVIDENCE.md`（4 行增补列补登＋压缩）；`docs/TRACKS.md`（3 行指针同步）；本任务记录（新件）。
- EVIDENCE.md/TRACKS.md 均为纯 CRLF blob，走 window_stage 守卫⑤直通保形提交。
- 补丁脚本与提交信息档留 `.local/evidence-index-w5-20261212/`（外部工作区不入仓，W1 acc0b428/W2 6d962076/W3 c4c38fca/W4 f625f7b3 同配方）。

## 未决项（登记归归属窗，本窗零触碰）

- **E-0338 未决 6「闭合」覆盖面复核候选**：e0287.md 增补 F 事实㉗（L763）声称「E-0338 未决 6 闭合」，但 E-0338 未决项第 6 条（e0338.md L187）点名两宿主 `FUN_6f281770`/`FUN_6f2d8500` 体级——事实㉗只逐句了 `FUN_6f2d8500`（Play 钮 handler），`FUN_6f281770` 在 e0287.md 全文零逐句。MENU-EV21 台账/提交信息/tr-prefs 前沿行均沿用「未决 6 全闭合」表述。本窗按盘面 diff 不给 E-0338 加跨档收口 token（其本档未动；跨档收口 token 先例 E-0068「未决收口注记=E-0146」须原档承载）；「闭合」覆盖面裁决归 E-0338/E-0287 归属窗。
- E-0287 增补格压缩后 151/160、E-0231 157/160、E-0250 156/160——三者近顶，下一轮增补须先按瘦身纪律迁段（归各归属窗/下一登记窗）。
- 在途窗（WSIM-W9/AUDIO-W8/E-0340EV2）未收班刀零预登；其落库欠行归下一补登窗。

## 他窗在途件零触碰零卷入

render walk.rs/mod.rs、tick_exec state.rs（M 件）、plan-sess_30216a08 会话件、poltest-d9f2a.ps1、zone-probe-c.ps1（未跟踪）＝并行窗活跃域，本窗零触碰零卷入。
